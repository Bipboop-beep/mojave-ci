//! Decide whether a frame counts as a hitch. [`Judge`] is given a frame's length and what it
//! showed: it leaves out loading screens and loads, keeps a history each for play and menus, and
//! asks that history's [`Detector`] whether the frame was a hitch or a change of pace. [`Cap`]
//! decides whether a line is admitted at the supplied session time. The caller reads the clock, the
//! counters and the game's screen, and writes the log.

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

/// A frame that showed more than this many presents showed the loading screen's frames (a normal
/// frame shows one).
pub const LOADING_PRESENTS: u32 = 2;

/// Whether a frame is judged, and whether it is the first after a load: a frame that ends on a
/// loading screen, in which a game was loaded (`loads`; from a menu no loading screen is up), or in
/// which the loading screen's own frames were shown (`presents` above [`LOADING_PRESENTS`]: a
/// `coc`, a door or fast travel loads inside one of main's frames while the loading screen draws)
/// is not judged nor counted in the median; the first frame after one (`was_loading`) is.
pub fn judge(loading_screen: bool, loads: u64, presents: u32, was_loading: bool) -> (bool, bool) {
    let loading = loading_screen || loads > 0 || presents > LOADING_PRESENTS;
    (!loading, was_loading && !loading)
}

/// What one of main's frames showed, as the hitch log tells it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shown {
    /// The frame ends on the game's own loading screen (`uncap::screen`).
    pub loading_screen: bool,
    /// It ends in a menu (the console, the Pip-Boy, a dialogue, the main menu).
    pub menu: bool,
    /// Games loaded in it.
    pub loads: u64,
    /// Presents submitted in it.
    pub presents: u32,
}

/// The hitch test of a run's frames, play and menus apart: the pure part of
/// `hitch_log::HitchLog::record`.
#[derive(Clone, Default)]
pub struct Judge {
    play: Detector,
    menu: Detector,
    was_loading: bool,
    was_menu: bool,
}

/// What [`Judge::frame`] tells of a judged frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Judged {
    pub verdict: Verdict,
    pub after_load: bool,
    pub menu: bool,
}

impl Judge {
    /// A frame of `ms` (none for the run's first) that showed `shown`: none when it is not judged
    /// (a loading screen or a load in it, the run's first frame). A frame is judged against the
    /// kind the frame before it showed, so the frame that opens a menu is judged against play and
    /// the frames after it against the menu's.
    pub fn frame(&mut self, ms: Option<f64>, shown: Shown) -> Option<Judged> {
        let (judged, after_load) = judge(
            shown.loading_screen,
            shown.loads,
            shown.presents,
            self.was_loading,
        );
        self.was_loading = !judged;
        let ms = ms.filter(|_| judged)?;
        let was_menu = std::mem::replace(&mut self.was_menu, shown.menu);
        let detector = if was_menu {
            &mut self.menu
        } else {
            &mut self.play
        };
        Some(Judged {
            verdict: detector.frame(ms),
            after_load,
            menu: shown.menu,
        })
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

    fn shown(menu: bool) -> Shown {
        Shown {
            loading_screen: false,
            menu,
            loads: 0,
            presents: 1,
        }
    }

    /// The menu/play split and the loads, as `HitchLog::record` drives them.
    #[test]
    fn play_menus_and_loads_are_judged_apart() {
        let mut j = Judge::default();
        assert_eq!(j.frame(None, shown(false)), None, "the run's first frame");
        let verdict = |r: Option<Judged>| r.map(|r| r.verdict);
        for _ in 0..100 {
            assert_eq!(verdict(j.frame(Some(5.0), shown(false))), Some(Normal));
        }
        // The frame that opens a menu is judged against play.
        assert_eq!(verdict(j.frame(Some(30.0), shown(true))), Some(Hitch(5.0)));
        // The menu at 120 fps, then a 12 ms and a 30 ms menu frame: judged against the menu.
        for _ in 0..100 {
            assert_eq!(verdict(j.frame(Some(8.3), shown(true))), Some(Normal));
        }
        assert_eq!(verdict(j.frame(Some(12.0), shown(true))), Some(Normal));
        assert_eq!(verdict(j.frame(Some(30.0), shown(true))), Some(Hitch(8.3)));
        // Back to play: the frame that closes the menu is the menu's, the next ones play's.
        assert_eq!(verdict(j.frame(Some(5.0), shown(false))), Some(Normal));
        assert_eq!(verdict(j.frame(Some(10.0), shown(false))), Some(Hitch(5.0)));
        // A load (the loading screen's frames inside a frame, a loading screen, a game loaded): not
        // judged, and neither typical frame moves; the frame after it is judged and marked.
        let loading = Shown {
            presents: 14,
            ..shown(false)
        };
        assert_eq!(j.frame(Some(1500.0), loading), None);
        let screen = Shown {
            loading_screen: true,
            ..shown(false)
        };
        assert_eq!(j.frame(Some(900.0), screen), None);
        let after = j.frame(Some(30.0), shown(false)).expect("judged");
        assert_eq!((after.verdict, after.after_load), (Hitch(5.0), true));
        let next = j.frame(Some(5.0), shown(false)).expect("judged");
        assert!(!next.after_load);
        let load = Shown {
            loads: 1,
            ..shown(true)
        };
        assert_eq!(
            j.frame(Some(2000.0), load),
            None,
            "a game loaded from a menu"
        );
        assert!(j.frame(Some(5.0), shown(false)).expect("judged").after_load);
    }

    /// A loading screen or a load in the frame is not judged; the next frame is, as the first after
    /// a load.
    #[test]
    fn loads_are_not_judged_and_the_frame_after_one_is() {
        assert_eq!(judge(false, 0, 1, false), (true, false));
        assert_eq!(judge(true, 0, 1, false), (false, false));
        assert_eq!(
            judge(false, 1, 1, false),
            (false, false),
            "a load from a menu"
        );
        assert_eq!(
            judge(false, 0, 2, false),
            (true, false),
            "two presents: not yet a loading screen"
        );
        assert_eq!(
            judge(false, 0, 14, false),
            (false, false),
            "a coc: the loading screen's frames"
        );
        assert_eq!(judge(false, 0, 1, true), (true, true));
        assert_eq!(judge(true, 0, 1, true), (false, false));
    }

    /// One present is a normal frame, two are not yet a loading screen, three are.
    #[test]
    fn exactly_three_presents_are_a_loading_screen() {
        let mut j = Judge::default();
        let presents = |presents| Shown {
            presents,
            ..shown(false)
        };
        assert!(j.frame(Some(5.0), presents(2)).is_some());
        assert_eq!(j.frame(Some(5.0), presents(3)), None);
        let after = j.frame(Some(5.0), presents(1)).unwrap();
        assert!(after.after_load && !after.menu);
    }

    /// A frame that is not judged shows its menu to nobody: the next one is judged against the kind
    /// of the last judged frame. A menu frame says so itself.
    #[test]
    fn an_unjudged_menu_frame_leaves_the_history_of_the_next_alone() {
        let mut j = Judge::default();
        for _ in 0..32 {
            j.frame(Some(5.0), shown(false));
        }
        let load = Shown {
            loads: 1,
            ..shown(true)
        };
        assert_eq!(j.frame(Some(900.0), load), None);
        // Against play's 5 ms; the menu has no typical frame yet and would call it normal.
        let judged = j.frame(Some(20.0), shown(true)).unwrap();
        assert_eq!(
            judged,
            Judged {
                verdict: Hitch(5.0),
                after_load: true,
                menu: true,
            }
        );
        assert_eq!(j.frame(Some(20.0), shown(true)).unwrap().verdict, Normal);
    }

    /// The run's first frame has no length. On a loading screen it still marks the first judged one
    /// after it.
    #[test]
    fn a_run_that_starts_on_a_loading_screen_marks_its_first_judged_frame() {
        let mut j = Judge::default();
        let screen = Shown {
            loading_screen: true,
            ..shown(false)
        };
        assert_eq!(j.frame(None, screen), None);
        assert!(j.frame(Some(5.0), shown(false)).unwrap().after_load);
        let mut j = Judge::default();
        assert_eq!(j.frame(None, shown(false)), None);
        assert!(!j.frame(Some(5.0), shown(false)).unwrap().after_load);
    }
}
