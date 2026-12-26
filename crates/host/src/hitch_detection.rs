//! Decide whether a frame duration is a hitch or a change of pace and whether to admit a line
//! at the supplied session time. The caller reads the clock and game state, chooses the history
//! and writes the log.

use std::collections::VecDeque;

/// A frame shorter than this is never a hitch (ms).
pub const FLOOR_MS: f64 = 8.0;
/// The floor where the typical frame is under [`FAST_MS`] (above 250 fps: a small interior): a
/// 6 ms frame there is a jump of three frames or more, which a fast screen shows.
pub const FAST_FLOOR_MS: f64 = 6.0;
pub const FAST_MS: f64 = 4.0;
/// A hitch at least this long is called big (ms).
pub const BIG_MS: f64 = 16.0;
/// The frames the typical frame is the median of.
pub const WINDOW: usize = 128;
/// How often the median is worked out again (frames).
const MEDIAN_EVERY: u32 = 16;
/// The frames needed before any is judged.
const WARM: usize = 16;
/// At most this many lines in any [`BURST_SECS`] seconds.
pub const BURST: usize = 20;
pub const BURST_SECS: f64 = 10.0;

/// The recent frames a lasting change of rate is told by, and how many of them past the
/// threshold make one.
const RECENT: usize = 8;
const LASTING: usize = 4;

/// What a frame is, against the typical frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Verdict {
    /// Not a hitch (or not judged yet).
    Normal,
    /// A hitch: the typical frame before it.
    Hitch(f64),
    /// [`LASTING`] of the last [`RECENT`] frames were past the threshold: not single jumps but a
    /// new rate (a new scene after a load, the window losing focus, a slow stretch). The typical
    /// frame starts again from the recent frames: (the typical frame before, the new one).
    Slowed(f64, f64),
}

/// The typical frame and the hitch test.
#[derive(Clone)]
pub struct Detector {
    ring: Vec<f64>,
    at: usize,
    median: f64,
    since: u32,
    /// The last [`RECENT`] frames and whether each was past the threshold.
    recent: VecDeque<(f64, bool)>,
}

impl Default for Detector {
    fn default() -> Detector {
        Detector {
            ring: Vec::with_capacity(WINDOW),
            at: 0,
            median: 0.0,
            since: MEDIAN_EVERY,
            recent: VecDeque::with_capacity(RECENT + 1),
        }
    }
}

impl Detector {
    /// A frame of `ms` that was not a loading screen: whether it is a hitch against the typical
    /// frame before it (or the start of a new rate), then it joins the frames the median is taken
    /// over.
    pub fn frame(&mut self, ms: f64) -> Verdict {
        let over = self.ring.len() >= WARM && ms >= floor(self.median) && ms >= 2.0 * self.median;
        self.recent.push_back((ms, over));
        if self.recent.len() > RECENT {
            self.recent.pop_front();
        }
        if over && self.recent.iter().filter(|r| r.1).count() >= LASTING {
            let before = self.median;
            self.ring = self.recent.iter().map(|r| r.0).collect();
            self.recent.clear();
            self.at = 0;
            self.since = 0;
            self.median = median(&self.ring);
            return Verdict::Slowed(before, self.median);
        }
        let verdict = if over {
            Verdict::Hitch(self.median)
        } else {
            Verdict::Normal
        };
        if self.ring.len() < WINDOW {
            self.ring.push(ms);
        } else {
            self.ring[self.at] = ms;
            self.at = (self.at + 1) % WINDOW;
        }
        self.since += 1;
        if self.since >= MEDIAN_EVERY || self.ring.len() <= WARM {
            self.since = 0;
            self.median = median(&self.ring);
        }
        verdict
    }

    /// The typical frame now (ms; 0 before any frame).
    pub fn typical(&self) -> f64 {
        self.median
    }
}

/// The shortest hitch where the typical frame is `median` ms.
fn floor(median: f64) -> f64 {
    if median < FAST_MS {
        FAST_FLOOR_MS
    } else {
        FLOOR_MS
    }
}

/// The median of `values` (the upper of the two middle ones for an even count; 0 for none).
fn median(values: &[f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let mut v = values.to_vec();
    let mid = v.len() / 2;
    let (_, m, _) = v.select_nth_unstable_by(mid, f64::total_cmp);
    *m
}

/// At most [`BURST`] lines in any [`BURST_SECS`], a big frame ([`BIG_MS`] or more) always: the
/// times of the last lines written, the lines left out since the last written one, and how many
/// were left out in the session.
#[derive(Default)]
pub struct Cap {
    written: VecDeque<f64>,
    left_out: u64,
    /// The longest frame left out since the last line written (ms).
    longest: f64,
    pub left_out_in_all: u64,
}

impl Cap {
    /// Whether a line for a frame of `ms` at `secs` (session seconds) is written: `Some((n,
    /// longest))` with the lines left out before it and the longest of them (ms). A big frame is
    /// always written.
    pub fn admit(&mut self, secs: f64, ms: f64) -> Option<(u64, f64)> {
        while self
            .written
            .front()
            .is_some_and(|&t| secs - t >= BURST_SECS)
        {
            self.written.pop_front();
        }
        if self.written.len() >= BURST && ms < BIG_MS {
            self.left_out += 1;
            self.left_out_in_all += 1;
            self.longest = self.longest.max(ms);
            return None;
        }
        self.written.push_back(secs);
        Some((
            std::mem::take(&mut self.left_out),
            std::mem::take(&mut self.longest),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Verdict::{Hitch, Normal};

    fn warm(d: &mut Detector, ms: f64, n: usize) {
        for _ in 0..n {
            assert_eq!(d.frame(ms), Normal);
        }
    }

    /// A frame of twice the typical one and at least 8 ms (6 ms under a 4 ms typical frame) is a
    /// hitch; one just under either is not; the first frames (no typical frame yet) are never
    /// judged.
    #[test]
    fn a_hitch_is_twice_the_typical_frame_and_at_least_8_ms() {
        let mut d = Detector::default();
        assert_eq!(d.frame(100.0), Normal, "nothing judged before the warm-up");
        let mut d = Detector::default();
        warm(&mut d, 5.0, 40);
        assert_eq!(d.typical(), 5.0);
        assert_eq!(d.frame(9.9), Normal, "under twice the typical");
        assert_eq!(d.frame(10.0), Hitch(5.0));
        let mut d = Detector::default();
        warm(&mut d, 3.4, 40);
        assert_eq!(d.frame(6.7), Normal, "under twice the typical");
        assert_eq!(d.frame(6.8), Hitch(3.4));
        let mut d = Detector::default();
        warm(&mut d, 2.5, 40);
        assert_eq!(d.frame(5.9), Normal, "under the fast floor");
        assert_eq!(d.frame(6.0), Hitch(2.5));
        let mut d = Detector::default();
        warm(&mut d, 3.9, 40);
        assert_eq!(
            d.frame(7.9),
            Hitch(3.9),
            "a typical frame under 4 ms: the 6 ms floor"
        );
        let mut d = Detector::default();
        warm(&mut d, 4.0, 40);
        assert_eq!(d.frame(7.9), Normal, "4 ms and over: the 8 ms floor");
        assert_eq!(d.frame(8.0), Hitch(4.0));
        let mut d = Detector::default();
        warm(&mut d, 12.0, 40);
        assert_eq!(d.frame(23.9), Normal);
        assert_eq!(d.frame(24.0), Hitch(12.0));
    }

    /// The typical frame follows the last 128 frames (the median, so single long frames do not move
    /// it), and is worked out again every 16 frames.
    #[test]
    fn the_typical_frame_is_the_median_of_the_last_128() {
        let mut d = Detector::default();
        warm(&mut d, 5.0, 128);
        for _ in 0..10 {
            assert_eq!(
                d.frame(60.0),
                Hitch(5.0),
                "single long frames, each a hitch"
            );
            warm(&mut d, 5.0, 9);
        }
        assert_eq!(d.typical(), 5.0, "they do not move it");
        for _ in 0..128 {
            d.frame(9.0);
        }
        assert_eq!(d.typical(), 9.0, "the window moved on");
        assert_eq!(d.frame(17.9), Normal);
        assert_eq!(d.frame(18.0), Hitch(9.0));
        assert_eq!(median(&[3.0, 1.0, 2.0, 10.0]), 3.0);
        assert_eq!(median(&[]), 0.0);
    }

    /// A lasting change of rate (an 8 ms interior, then a 20 ms exterior; an alt-tab) is a few
    /// hitches and then a new typical frame, not a hitch every frame until the window moves on.
    #[test]
    fn a_lasting_change_of_rate_is_a_few_lines_then_a_new_typical_frame() {
        let mut d = Detector::default();
        warm(&mut d, 5.0, 200);
        let verdicts: Vec<Verdict> = (0..200).map(|_| d.frame(20.0)).collect();
        let hitches = verdicts.iter().filter(|v| matches!(v, Hitch(_))).count();
        assert_eq!(hitches, LASTING - 1, "{verdicts:?}");
        assert_eq!(verdicts[LASTING - 1], Verdict::Slowed(5.0, 20.0));
        assert!(verdicts[LASTING..].iter().all(|v| *v == Normal));
        assert_eq!(d.typical(), 20.0);
        // Judged again on the new rate: a jump from 20 ms is a hitch.
        assert_eq!(d.frame(45.0), Hitch(20.0));
        // Back to 5 ms: faster frames are never hitches.
        let verdicts: Vec<Verdict> = (0..200).map(|_| d.frame(5.0)).collect();
        assert!(verdicts.iter().all(|v| *v == Normal));
        assert_eq!(d.typical(), 5.0);
        // A stutter now and then (one in eight frames) stays a hitch each time.
        for _ in 0..20 {
            assert_eq!(d.frame(30.0), Hitch(5.0));
            warm(&mut d, 5.0, 7);
        }
    }

    /// At most 20 lines in any 10 s; the first line after a burst says how many were left out and
    /// the longest of them; a big frame (16 ms or more) is always written, even after a full
    /// window.
    #[test]
    fn the_cap_writes_20_lines_in_10_s_and_every_big_frame() {
        let mut c = Cap::default();
        for i in 0..20 {
            assert_eq!(c.admit(i as f64 * 0.1, 9.0), Some((0, 0.0)));
        }
        assert_eq!(c.admit(2.0, 9.5), None);
        assert_eq!(c.admit(5.0, 12.0), None);
        // A 300 ms freeze after the window is full: written, with the two left out before it.
        assert_eq!(c.admit(5.5, 300.0), Some((2, 12.0)));
        assert_eq!(c.admit(6.0, 15.9), None);
        assert_eq!(c.admit(6.1, 16.0), Some((1, 15.9)));
        // 10 s after the first lines they leave the window: small ones fit again.
        assert_eq!(c.admit(11.0, 9.0), Some((0, 0.0)));
        assert_eq!(c.left_out_in_all, 3);
    }

    #[test]
    fn the_oldest_of_128_frames_still_breaks_a_tie() {
        let mut d = Detector::default();
        warm(&mut d, 9.0, 64);
        warm(&mut d, 5.0, 64);
        assert_eq!(d.typical(), 9.0);
        warm(&mut d, 5.0, 16);
        assert_eq!(d.typical(), 5.0);
    }

    #[test]
    fn after_warmup_the_median_changes_only_on_the_sixteenth_frame() {
        let mut d = Detector::default();
        warm(&mut d, 5.0, 12);
        warm(&mut d, 9.0, 4);
        warm(&mut d, 9.0, 15);
        assert_eq!(d.typical(), 5.0);
        warm(&mut d, 9.0, 1);
        assert_eq!(d.typical(), 9.0);
    }

    #[test]
    fn four_slow_frames_spanning_eight_start_a_new_rate() {
        let mut d = Detector::default();
        warm(&mut d, 5.0, 16);
        assert_eq!(d.frame(20.0), Hitch(5.0));
        warm(&mut d, 5.0, 4);
        assert_eq!(d.frame(20.0), Hitch(5.0));
        assert_eq!(d.frame(20.0), Hitch(5.0));
        assert_eq!(d.frame(20.0), Verdict::Slowed(5.0, 20.0));
    }

    #[test]
    fn a_new_rate_restarts_eviction_at_the_oldest_recent_frame() {
        let mut d = Detector::default();
        warm(&mut d, 5.0, 141);
        for _ in 0..3 {
            assert_eq!(d.frame(20.0), Hitch(5.0));
        }
        assert_eq!(d.frame(20.0), Verdict::Slowed(5.0, 20.0));
        // The new history starts with four 5s and four 20s. Fill it to 62 fives.
        warm(&mut d, 5.0, 58);
        warm(&mut d, 9.0, 62);
        assert_eq!(d.typical(), 9.0);
        // Replacing the first 16 entries removes all four 20s, leaving 66 fives.
        warm(&mut d, 5.0, 16);
        assert_eq!(d.typical(), 5.0);
    }

    #[test]
    fn a_big_frame_uses_a_slot_until_exactly_ten_seconds() {
        let mut cap = Cap::default();
        assert_eq!(cap.admit(0.0, 16.0), Some((0, 0.0)));
        for _ in 0..19 {
            assert_eq!(cap.admit(1.0, 9.0), Some((0, 0.0)));
        }
        assert_eq!(cap.admit(9.999, 9.0), None);
        assert_eq!(cap.admit(10.0, 9.0), Some((1, 9.0)));
    }
}
