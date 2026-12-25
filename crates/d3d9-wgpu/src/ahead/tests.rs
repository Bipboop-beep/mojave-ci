//! Tests for `ahead`.

use super::*;
use std::sync::atomic::{AtomicU32, Ordering};

/// Every job pushed is done once on the threads and its result handed out once; a key
/// pushed again while pending is not queued twice.
#[test]
fn every_job_is_done_once() {
    let runs = Arc::new(AtomicU32::new(0));
    let mut q: Queue<u32, u32> = Queue::new(3, "test");
    for k in 0..50 {
        let runs = runs.clone();
        assert!(q.push(
            k,
            Box::new(move || {
                runs.fetch_add(1, Ordering::Relaxed);
                k * 2
            })
        ));
    }
    assert!(!q.push(7, Box::new(|| 0)), "7 is pending");
    let mut got = q.wait_all();
    got.sort_unstable();
    assert_eq!(got, (0..50).map(|k| (k, k * 2)).collect::<Vec<_>>());
    assert_eq!(runs.load(Ordering::Relaxed), 50);
    assert!(!q.has(&7));
    assert!(matches!(q.take(&7), Taken::None));
}

/// Every job no thread has started is taken back at once, each once, the one a thread is
/// doing left to it.
#[test]
fn every_job_no_thread_started_is_taken_back() {
    let gate = gate();
    let started = Arc::new(AtomicU32::new(0));
    let mut q: Queue<u32, u32> = Queue::new(1, "test");
    let (g, s) = (gate.clone(), started.clone());
    q.push(
        1,
        Box::new(move || {
            s.store(1, Ordering::SeqCst);
            wait_at(&g);
            10
        }),
    );
    for k in 2..6 {
        q.push(k, Box::new(move || k * 10));
    }
    while started.load(Ordering::SeqCst) == 0 {
        std::thread::yield_now();
    }
    let mut back: Vec<(u32, u32)> = q
        .take_all_queued()
        .into_iter()
        .map(|(k, job)| (k, job()))
        .collect();
    back.sort_unstable();
    assert_eq!(back, vec![(2, 20), (3, 30), (4, 40), (5, 50)]);
    assert_eq!(q.pending(), 1, "job 1 still with its thread");
    assert!(q.take_all_queued().is_empty());
    open(&gate);
    assert_eq!(q.wait_all(), vec![(1, 10)]);
}

/// A gate a job waits at until it is opened.
type Gate = Arc<(Mutex<bool>, Condvar)>;

fn gate() -> Gate {
    Arc::new((Mutex::new(false), Condvar::new()))
}

fn wait_at(g: &Gate) {
    let (open, cv) = &**g;
    let mut o = open.lock().unwrap();
    while !*o {
        o = cv.wait(o).unwrap();
    }
}

fn open(g: &Gate) {
    let (open, cv) = &**g;
    *open.lock().unwrap() = true;
    cv.notify_all();
}

/// `f` of the queue on a helper thread, the queue handed back: a call that waits for a job
/// held at a gate, or for a result that was lost, fails the test after 10 s instead of
/// hanging it.
fn in_time<T: Send + 'static>(
    q: Queue<u32, u32>,
    what: &str,
    f: fn(&mut Queue<u32, u32>) -> T,
) -> (Queue<u32, u32>, T) {
    let (send, back) = mpsc::channel();
    std::thread::spawn(move || {
        let mut q = q;
        let r = f(&mut q);
        let _ = send.send((q, r));
    });
    back.recv_timeout(std::time::Duration::from_secs(10))
        .unwrap_or_else(|_| panic!("{what}: still waiting after 10 s"))
}

/// A result that comes in while `take` waits for another key is kept: `has` still names
/// it, and `take` of its key and `finished` hand it out later, once each. And `take` waits
/// for its own job alone: job 1's result comes while job 4 is still held.
#[test]
fn results_that_come_while_take_waits_are_kept_for_later() {
    let (a, b) = (gate(), gate());
    let started = Arc::new(AtomicU32::new(0));
    let mut q: Queue<u32, u32> = Queue::new(2, "test");
    // One thread does job 1 (held at gate A); the other 2, 5, then 3 (which opens gate A),
    // then 4 (held at gate B).
    let (a1, s1) = (a.clone(), started.clone());
    q.push(
        1,
        Box::new(move || {
            s1.store(1, Ordering::SeqCst);
            wait_at(&a1);
            10
        }),
    );
    q.push(2, Box::new(|| 20));
    q.push(5, Box::new(|| 50));
    let a3 = a.clone();
    q.push(
        3,
        Box::new(move || {
            open(&a3);
            30
        }),
    );
    let b4 = b.clone();
    q.push(
        4,
        Box::new(move || {
            wait_at(&b4);
            40
        }),
    );
    // Job 1 has left the queue: `take` waits for it rather than taking it back.
    while started.load(Ordering::SeqCst) == 0 {
        std::thread::yield_now();
    }
    let (q, one) = in_time(q, "take(&1) with job 4 held", |q| match q.take(&1) {
        Taken::Done(r) => Some(r),
        _ => None,
    });
    // Job 4 goes on now, so a failed check below drops the queue (which waits for its
    // threads) without waiting for gate B.
    open(&b);
    assert_eq!(one, Some(10));
    assert!(q.has(&2), "job 2's result is kept");
    let (mut q, two) = in_time(q, "take(&2) of a kept result", |q| match q.take(&2) {
        Taken::Done(r) => Some(r),
        _ => None,
    });
    assert_eq!(two, Some(20));
    let mut rest = q.finished();
    assert!(rest.contains(&(5, 50)), "job 5's kept result: {rest:?}");
    let (mut q, all) = in_time(q, "wait_all", Queue::wait_all);
    rest.extend(all);
    rest.extend(q.finished());
    rest.sort_unstable();
    assert_eq!(rest, vec![(3, 30), (4, 40), (5, 50)], "each once");
    assert_eq!(q.pending(), 0);
}

/// While a caller waits on the threads (`take` of a job a thread is doing, `wait_all`), they
/// run at normal priority; below it again after.
#[cfg(windows)]
#[test]
fn the_threads_a_caller_waits_on_run_at_normal_priority() {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentThread() -> isize;
        fn GetThreadPriority(thread: isize) -> i32;
    }
    fn now() -> i32 {
        // SAFETY: the calling thread's pseudo handle.
        unsafe { GetThreadPriority(GetCurrentThread()) }
    }
    // A job that waits (10 s at most) until its thread runs at normal priority, and gives
    // the priority it ends with.
    fn until_normal() -> i32 {
        let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while now() != 0 && std::time::Instant::now() < end {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        now()
    }
    let started = Arc::new(AtomicU32::new(0));
    let mut q: Queue<u32, i32> = Queue::new(1, "test");
    let s = started.clone();
    q.push(
        1,
        Box::new(move || {
            s.store(1, Ordering::SeqCst);
            until_normal()
        }),
    );
    while started.load(Ordering::SeqCst) == 0 {
        std::thread::yield_now();
    }
    assert!(matches!(q.take(&1), Taken::Done(0)), "boosted for take");
    q.push(2, Box::new(now));
    let mut got = Vec::new();
    while got.is_empty() {
        got = q.finished();
        std::thread::yield_now();
    }
    assert_eq!(got, vec![(2, -1)], "below normal after");
    q.push(3, Box::new(until_normal));
    assert_eq!(q.wait_all(), vec![(3, 0)], "boosted for wait_all");
}

/// A job still queued (its one thread busy) is taken back for the caller to do; one a thread
/// is doing is waited for alone, and a result that comes in meanwhile is kept for later.
#[test]
fn a_needed_job_is_taken_back_or_waited_for_alone() {
    let gate = Arc::new((Mutex::new(false), Condvar::new()));
    let mut q: Queue<u32, u32> = Queue::new(1, "test");
    // Job 1 holds the one thread until the gate opens.
    let g = gate.clone();
    q.push(
        1,
        Box::new(move || {
            let (open, cv) = &*g;
            let mut o = open.lock().unwrap();
            while !*o {
                o = cv.wait(o).unwrap();
            }
            10
        }),
    );
    q.push(2, Box::new(|| 20));
    q.push(3, Box::new(|| 30));
    // Job 3 has not started (the thread is in job 1): taken back.
    match q.take(&3) {
        Taken::Job(job) => assert_eq!(job(), 30),
        _ => panic!("job 3 should come back"),
    }
    assert!(!q.has(&3));
    // Open the gate from another thread a little later; job 1 is then waited for alone
    // (job 2, done after it, is handed out by `finished`).
    let g = gate.clone();
    let opener = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(50));
        let (open, cv) = &*g;
        *open.lock().unwrap() = true;
        cv.notify_all();
    });
    // Job 1 is running on the thread now (or about to): not in the queue.
    while lock(&q.shared.queued).jobs.iter().any(|(k, _)| *k == 1) {
        std::thread::yield_now();
    }
    match q.take(&1) {
        Taken::Done(r) => assert_eq!(r, 10),
        _ => panic!("job 1's result"),
    }
    opener.join().unwrap();
    assert_eq!(q.wait_all(), vec![(2, 20)]);
}

/// A job that panics on a thread gives no result: its key is no longer pending and a taker
/// gets nothing (and makes its own); the thread goes on with the next job.
#[test]
fn a_job_that_panics_gives_no_result() {
    let mut q: Queue<u32, u32> = Queue::new(1, "test");
    q.push(
        1,
        Box::new(|| panic!("a job's panic (expected by the test)")),
    );
    q.push(2, Box::new(|| 2));
    let got = q.wait_all();
    assert_eq!(got, vec![(2, 2)]);
    assert!(!q.has(&1));
}

/// Dropping the queue ends its threads promptly, with jobs left in it.
#[test]
fn dropping_the_queue_ends_its_threads() {
    let mut q: Queue<u32, u32> = Queue::new(2, "test");
    for k in 0..100 {
        q.push(
            k,
            Box::new(move || {
                std::thread::sleep(std::time::Duration::from_millis(1));
                k
            }),
        );
    }
    let t = std::time::Instant::now();
    drop(q);
    assert!(t.elapsed() < std::time::Duration::from_secs(1));
}
