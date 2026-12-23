//! The processor's time stamp counter, which the game's profiling reads (`RDTSC`): the host's clock in nanoseconds
//! stands in for it. A test holds it still ([`hold`]), so that two runs of a function record the same times.

use std::cell::Cell;

thread_local! {
    /// The next time a held clock gives.
    static HELD: Cell<Option<u64>> = const { Cell::new(None) };
}

/// The time stamp counter.
pub fn time_stamp() -> u64 {
    if let Some(now) = HELD.get() {
        HELD.set(Some(now.wrapping_add(0x3e9)));
        return now;
    }
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos() as u64)
}

/// The counter's low word: what `EAX` holds after `RDTSC`.
pub fn time_stamp_low() -> u32 {
    time_stamp() as u32
}

/// Until the guard goes, this thread's reads give times that start at the same one and go on by the same step.
#[must_use]
pub fn hold() -> Held {
    Held(HELD.replace(Some(0x1234_5678_9abc)))
}

/// What [`hold`] gives.
pub struct Held(Option<u64>);

impl Drop for Held {
    fn drop(&mut self) {
        HELD.set(self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_clock_gives_every_run_the_same_times() {
        let run = || {
            let _held = hold();
            [time_stamp(), time_stamp(), u64::from(time_stamp_low())]
        };
        let times = run();
        assert_eq!(times, run());
        assert!(times[0] < times[1]);
        assert!(time_stamp() > times[1], "the host's clock is back");
    }
}
