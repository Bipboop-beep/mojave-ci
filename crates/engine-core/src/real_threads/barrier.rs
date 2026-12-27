//! Stop guest threads before returning deferred pages and retired buffers.

use super::*;

impl World {
    /// This OS thread runs game code from now on (counted for the barrier); waits while a barrier
    /// is on.
    pub(super) fn enter_guest(&self) {
        loop {
            if self.stop.load(Ordering::SeqCst) {
                let mut g = guard(&self.barrier);
                while self.stop.load(Ordering::SeqCst) {
                    g = wait(&self.barrier_moved, g);
                }
            }
            self.running.fetch_add(1, Ordering::SeqCst);
            if !self.stop.load(Ordering::SeqCst) {
                break;
            }
            self.running.fetch_sub(1, Ordering::SeqCst);
            let _g = guard(&self.barrier);
            self.barrier_moved.notify_all();
        }
        COUNTED.with(|c| c.set(true));
    }

    /// This OS thread stops running game code (a wait, a sleep, its end); answers whether it was
    /// counted (the host's own thread never is).
    pub(super) fn leave_guest(&self) -> bool {
        release_direct(self);
        if !COUNTED.with(|c| c.replace(false)) {
            return false;
        }
        self.running.fetch_sub(1, Ordering::SeqCst);
        if self.stop.load(Ordering::SeqCst) {
            let _g = guard(&self.barrier);
            self.barrier_moved.notify_all();
        }
        true
    }

    /// A point where a game thread may stop for a barrier: platform calls, interlocked
    /// operations, waits and sleeps. One load when no barrier is on.
    #[inline]
    pub(super) fn safe_point(&self) {
        if self.stop.load(Ordering::Relaxed) && self.leave_guest() {
            self.enter_guest();
        }
    }

    /// Runs `f` while every game thread is stopped at a safe point or waiting (none running game
    /// code). Called by the host between frames (main is waiting then), holding the kernel lock
    /// (so no thread stopped here holds it).
    pub fn barrier<R>(&self, f: impl FnOnce() -> R) -> R {
        let was = self.leave_guest();
        let mut g = guard(&self.barrier);
        self.stop.store(true, Ordering::SeqCst);
        while self.running.load(Ordering::SeqCst) > 0 {
            g = wait_for(&self.barrier_moved, g, Duration::from_millis(1));
        }
        let r = f();
        self.stop.store(false, Ordering::SeqCst);
        self.barrier_moved.notify_all();
        drop(g);
        if was {
            self.enter_guest();
        }
        r
    }
}

impl Ctx {
    /// Main's frame ended (`thread_host::finish_main_frame`, on the host's thread): the host takes
    /// the kernel lock while it has the engine, and hands deferred pages back at a barrier when
    /// enough wait, and the moved families' freed buffers with them
    /// ([`crate::typed::moved::Buffers::reclaim`]: no thread may be inside a buffer access). Answers
    /// a game thread's stop, if one stopped.
    pub(crate) fn frame_ended(
        &self,
        mem: &mut crate::Mem,
        moved: Option<&'static crate::typed::moved::Moved>,
        clock_us: u64,
    ) -> Option<String> {
        let w = self.world;
        w.kernel.lock(w);
        if let Some(s) = lock_stats() {
            s.frame_ended(clock_us);
        }
        let buffers =
            moved.filter(|m| m.buffers.retired_bytes() >= crate::typed::moved::RECLAIM_AT);
        if mem.deferred_pages() >= HAND_BACK_AT || buffers.is_some() {
            let started =
                (lock_stats().is_some() || crate::hitch::on()).then(std::time::Instant::now);
            w.barrier(|| {
                mem.hand_back_deferred();
                if let Some(m) = buffers {
                    m.buffers.reclaim();
                }
            });
            if let Some(t) = started {
                let d = t.elapsed();
                if let Some(s) = lock_stats() {
                    s.barrier.add(d);
                }
                // The hitch log: the hand-back at the frame's end, with every game thread stopped.
                crate::hitch::add(
                    crate::hitch::Count::HandBackNs,
                    d.as_nanos().min(u128::from(u64::MAX)) as u64,
                );
            }
        }
        guard(&w.stopped).clone()
    }
}

#[cfg(test)]
mod tests;
