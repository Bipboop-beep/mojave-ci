//! Thread ownership shared by the sun-pipeline builders and asynchronous cache writers.

#[derive(Default)]
pub(crate) struct Threads(Vec<std::thread::JoinHandle<()>>);

impl Threads {
    pub(crate) fn push(&mut self, thread: std::thread::JoinHandle<()>) {
        self.0.retain(|t| !t.is_finished());
        self.0.push(thread);
    }

    pub(crate) fn join(&mut self) {
        for thread in self.0.drain(..) {
            let _ = thread.join();
        }
    }
}

impl Drop for Threads {
    fn drop(&mut self) {
        self.join();
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;

    pub(crate) const LIMIT: Duration = Duration::from_secs(10);

    pub(crate) struct Witness(pub(crate) mpsc::Sender<std::thread::ThreadId>);

    impl Drop for Witness {
        fn drop(&mut self) {
            let _ = self.0.send(std::thread::current().id());
        }
    }

    fn dropping_threads_waits(join_explicitly: bool) {
        let (started, running) = mpsc::channel();
        let (release, gate) = mpsc::channel();
        let (finished, work_done) = mpsc::channel();
        let (released, resource) = mpsc::channel();
        let mut threads = Threads::default();
        threads.push(std::thread::spawn(move || {
            started.send(()).unwrap();
            gate.recv_timeout(LIMIT).unwrap();
            finished.send(()).unwrap();
        }));
        running.recv_timeout(LIMIT).unwrap();
        let (dropping, entered) = mpsc::channel();
        let (done, dropped) = mpsc::channel();
        let dropper = std::thread::spawn(move || {
            // Device and PipelineCacheFile retain their own handles until after the join.
            let held = Witness(released);
            dropping.send(()).unwrap();
            if join_explicitly {
                threads.join();
            }
            drop(threads);
            assert_eq!(work_done.try_recv(), Ok(()));
            drop(held);
            done.send(std::thread::current().id()).unwrap();
        });
        entered.recv_timeout(LIMIT).unwrap();
        let waiting = matches!(
            dropped.recv_timeout(Duration::from_millis(50)),
            Err(mpsc::RecvTimeoutError::Timeout)
        );
        let held = matches!(resource.try_recv(), Err(mpsc::TryRecvError::Empty));
        // Always release the job before asserting, including when a join regresses.
        let _ = release.send(());
        let joined_on = dropped.recv_timeout(LIMIT);
        let joined = dropper.join();
        assert!(waiting && held);
        joined.unwrap();
        assert_eq!(resource.recv_timeout(LIMIT).unwrap(), joined_on.unwrap());
    }

    #[test]
    fn sun_threads_join_before_the_device_releases_its_handles() {
        dropping_threads_waits(true);
    }

    #[test]
    fn cache_writers_join_before_the_cache_releases_its_handles() {
        dropping_threads_waits(false);
    }
}
