//! Work done ahead on a few threads below normal priority ([`Queue`]): the shader modules the
//! device makes when the game creates its shaders, before any draw needs them (FAST-LINK step
//! 1A). A job waits in the queue under its key. A draw that needs one before a thread got to it
//! takes it back and does it itself; one a thread is doing is waited for, alone. Nothing is
//! dropped while the queue lives: every job pushed is done once, by a thread or by the caller
//! that took it back, and its result handed out once.

use std::collections::{HashSet, VecDeque};
use std::hash::Hash;
use std::sync::{mpsc, Arc, Condvar, Mutex};

/// A job: done once, on a worker thread or on the thread that takes it back.
pub(crate) type Job<R> = Box<dyn FnOnce() -> R + Send>;

/// What [`Queue::take`] found for a key.
pub(crate) enum Taken<R> {
    /// The job was still queued: taken back, for the caller to do now.
    Job(Job<R>),
    /// A thread did it (or was doing it, and the caller waited for that one alone).
    Done(R),
    /// Not pushed, or its result already handed out; or its job panicked on a thread.
    None,
}

struct Shared<K, R> {
    queued: Mutex<Queued<K, R>>,
    work: Condvar,
    /// The threads at normal priority, not below it ([`Queue::boost`]).
    boosted: std::sync::atomic::AtomicBool,
}

struct Queued<K, R> {
    jobs: VecDeque<(K, Job<R>)>,
    stop: bool,
    /// No job started while set ([`Queue::hold`]; tests).
    held: bool,
}

/// Jobs by key, done on worker threads in the order pushed.
pub(crate) struct Queue<K, R> {
    shared: Arc<Shared<K, R>>,
    results: mpsc::Receiver<(K, Option<R>)>,
    /// Results received while waiting for another key, handed out by [`Queue::finished`].
    early: Vec<(K, Option<R>)>,
    /// Every key pushed whose result has not been handed out.
    pending: HashSet<K>,
    threads: Vec<std::thread::JoinHandle<()>>,
}

impl<K, R> Queue<K, R>
where
    K: Eq + Hash + Clone + Send + 'static,
    R: Send + 'static,
{
    /// A queue with `threads` worker threads (at least one), below normal priority, named
    /// `name`.
    pub(crate) fn new(threads: usize, name: &str) -> Queue<K, R> {
        let shared = Arc::new(Shared {
            queued: Mutex::new(Queued {
                jobs: VecDeque::new(),
                stop: false,
                held: false,
            }),
            work: Condvar::new(),
            boosted: std::sync::atomic::AtomicBool::new(false),
        });
        let (send, results) = mpsc::channel();
        let threads = (0..threads.max(1))
            .filter_map(|_| {
                let shared = shared.clone();
                let send = send.clone();
                std::thread::Builder::new()
                    .name(name.to_string())
                    .spawn(move || {
                        qos::thread_started();
                        work(&shared, &send)
                    })
                    .ok()
            })
            .collect();
        Queue {
            shared,
            results,
            early: Vec::new(),
            pending: HashSet::new(),
            threads,
        }
    }

    /// Queues `job` under `key`, unless a job of that key is pending; whether it was queued.
    pub(crate) fn push(&mut self, key: K, job: Job<R>) -> bool {
        if self.threads.is_empty() || !self.pending.insert(key.clone()) {
            return false;
        }
        lock(&self.shared.queued).jobs.push_back((key, job));
        self.shared.work.notify_one();
        true
    }

    /// Whether a job of `key` was pushed and its result not handed out yet.
    pub(crate) fn has(&self, key: &K) -> bool {
        self.pending.contains(key)
    }

    /// How many jobs were pushed whose results are not handed out yet.
    pub(crate) fn pending(&self) -> usize {
        self.pending.len()
    }

    /// The job of `key` for the caller to do now, if no thread has started it; else its result,
    /// waiting for that job alone if a thread is still doing it (results that come in meanwhile
    /// are kept for [`Queue::finished`]).
    pub(crate) fn take(&mut self, key: &K) -> Taken<R> {
        if !self.pending.contains(key) {
            return Taken::None;
        }
        if let Some(job) = self.take_queued(key) {
            return Taken::Job(job);
        }
        let result = match self.early.iter().position(|(k, _)| k == key) {
            Some(i) => self.early.swap_remove(i).1,
            None => {
                self.boost(true);
                let r = loop {
                    match self.results.recv() {
                        Ok((k, r)) if &k == key => break r,
                        Ok(other) => self.early.push(other),
                        // Every thread gone: no result will come.
                        Err(_) => break None,
                    }
                };
                self.boost(false);
                r
            }
        };
        self.pending.remove(key);
        result.map_or(Taken::None, Taken::Done)
    }

    /// No thread starts a job while `on` (the jobs a thread is doing go on); then they go on
    /// (tests: a caller that needs a job no thread has started takes it back).
    pub(crate) fn hold(&self, on: bool) {
        lock(&self.shared.queued).held = on;
        if !on {
            self.shared.work.notify_all();
        }
    }

    /// The job of `key` if no thread has started it, taken back for the caller to do; else
    /// none, without waiting (a thread's job stays with it).
    pub(crate) fn take_queued(&mut self, key: &K) -> Option<Job<R>> {
        let mut q = lock(&self.shared.queued);
        let i = q.jobs.iter().position(|(k, _)| k == key)?;
        let (_, job) = q.jobs.remove(i)?;
        drop(q);
        self.pending.remove(key);
        Some(job)
    }

    /// Every job no thread has started, taken back for the caller to do (the game's start does
    /// them on every core).
    pub(crate) fn take_all_queued(&mut self) -> Vec<(K, Job<R>)> {
        let jobs: Vec<(K, Job<R>)> = lock(&self.shared.queued).jobs.drain(..).collect();
        for (k, _) in &jobs {
            self.pending.remove(k);
        }
        jobs
    }

    /// The results done so far, without waiting (a job that panicked on a thread gives none).
    pub(crate) fn finished(&mut self) -> Vec<(K, R)> {
        let mut out = Vec::new();
        let early = std::mem::take(&mut self.early);
        for (k, r) in early.into_iter().chain(self.results.try_iter()) {
            self.pending.remove(&k);
            if let Some(r) = r {
                out.push((k, r));
            }
        }
        out
    }

    /// Every result, waiting until no job is pending.
    pub(crate) fn wait_all(&mut self) -> Vec<(K, R)> {
        let mut out = self.finished();
        if self.pending.is_empty() {
            return out;
        }
        self.boost(true);
        while !self.pending.is_empty() {
            match self.results.recv() {
                Ok((k, r)) => {
                    self.pending.remove(&k);
                    if let Some(r) = r {
                        out.push((k, r));
                    }
                }
                Err(_) => break,
            }
        }
        self.boost(false);
        out
    }

    /// The threads at normal priority while a caller waits on them (`true`), or back below it:
    /// a waiting caller (a draw, the game's start) is not held to their low priority. A thread
    /// doing a job changes at once; one waiting for a job, from its next.
    pub(crate) fn boost(&self, on: bool) {
        self.shared
            .boosted
            .store(on, std::sync::atomic::Ordering::Relaxed);
        #[cfg(windows)]
        for t in &self.threads {
            use std::os::windows::io::AsRawHandle;
            set_priority(Some(t.as_raw_handle() as isize), on);
        }
    }

    /// Each thread's priority now (`THREAD_PRIORITY_*`: 0 normal, -1 below normal; tests).
    #[cfg(windows)]
    pub(crate) fn priorities(&self) -> Vec<i32> {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetThreadPriority(thread: isize) -> i32;
        }
        use std::os::windows::io::AsRawHandle;
        self.threads
            .iter()
            // SAFETY: a handle of a thread the queue holds (joined only when it is dropped).
            .map(|t| unsafe { GetThreadPriority(t.as_raw_handle() as isize) })
            .collect()
    }
}

impl<K, R> Drop for Queue<K, R> {
    /// The jobs not started are dropped; the threads finish the ones they are doing and end.
    fn drop(&mut self) {
        {
            let mut q = lock(&self.shared.queued);
            q.stop = true;
            q.jobs.clear();
        }
        self.shared.work.notify_all();
        for t in self.threads.drain(..) {
            let _ = t.join();
        }
    }
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// A worker thread: jobs in the order pushed until the queue stops. A job that panics gives
/// no result (its key's taker then makes its own).
fn work<K, R>(shared: &Shared<K, R>, send: &mpsc::Sender<(K, Option<R>)>) {
    lower_priority();
    let mut normal = false;
    loop {
        let (key, job) = {
            let mut q = lock(&shared.queued);
            loop {
                if q.stop {
                    return;
                }
                if !q.held {
                    if let Some(next) = q.jobs.pop_front() {
                        break next;
                    }
                }
                q = shared.work.wait(q).unwrap_or_else(|e| e.into_inner());
            }
        };
        let boosted = shared.boosted.load(std::sync::atomic::Ordering::Relaxed);
        if boosted != normal {
            set_priority(None, boosted);
            normal = boosted;
        }
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(job)).ok();
        if send.send((key, result)).is_err() {
            return;
        }
    }
}

/// The calling thread below normal priority, so the game's own threads keep theirs.
pub(crate) fn lower_priority() {
    set_priority(None, false);
}

/// A thread at normal priority (`normal`) or below it: the thread of `handle`, or the calling
/// thread.
fn set_priority(handle: Option<isize>, normal: bool) {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetCurrentThread() -> isize;
            fn SetThreadPriority(thread: isize, priority: i32) -> i32;
        }
        // `THREAD_PRIORITY_NORMAL` and `THREAD_PRIORITY_BELOW_NORMAL`.
        let value = if normal { 0 } else { -1 };
        // SAFETY: a handle of a thread the queue holds (joined only when it is dropped) or the
        // calling thread's pseudo handle, and a documented priority value.
        unsafe {
            let thread = match handle {
                Some(h) => h,
                None => GetCurrentThread(),
            };
            SetThreadPriority(thread, value);
        }
    }
    #[cfg(not(windows))]
    let _ = (handle, normal);
}

#[cfg(test)]
mod tests;
