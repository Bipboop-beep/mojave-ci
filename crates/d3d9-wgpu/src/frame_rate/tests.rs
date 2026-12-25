//! Tests for `frame_rate`.

use super::*;

fn ms(v: u64) -> Duration {
    Duration::from_millis(v)
}

fn text(m: &Meter) -> Option<(String, String)> {
    m.readout()
        .0
        .map(lines)
        .map(|[a, b]| (a.as_str().to_string(), b.as_str().to_string()))
}

/// Nothing until the first quarter second is over; then the average over the last two
/// periods and the slowest frame over the last four, as text.
#[test]
fn the_average_and_the_slowest_frame_from_fixed_frame_times() {
    let mut m = Meter::default();
    for _ in 0..24 {
        m.frame(ms(10));
    }
    assert_eq!(text(&m), None, "the first period is not over");
    m.frame(ms(10));
    assert_eq!(text(&m), Some(("100 fps".into(), "max 10.0 ms".into())));
    // A 40 ms stutter among 10 ms frames: the average barely moves, the slowest shows it.
    m.frame(ms(40));
    for _ in 0..22 {
        m.frame(ms(10));
    }
    // The second period ends at 250 ms (22 frames; the last 10 ms frame starts the third):
    // 47 frames in 500 ms.
    assert_eq!(text(&m), Some(("94 fps".into(), "max 40.0 ms".into())));
    // Two more periods of 10 ms frames: the stutter has left the average, not the slowest.
    for _ in 0..50 {
        m.frame(ms(10));
    }
    assert_eq!(text(&m), Some(("100 fps".into(), "max 40.0 ms".into())));
    // A third: still within the last four periods (the last second).
    for _ in 0..25 {
        m.frame(ms(10));
    }
    assert_eq!(text(&m), Some(("100 fps".into(), "max 40.0 ms".into())));
    // A fourth: the stutter's period is the fifth back, out of the last second.
    for _ in 0..25 {
        m.frame(ms(10));
    }
    assert_eq!(text(&m), Some(("100 fps".into(), "max 10.0 ms".into())));
}

/// Whole frames a second rounded to the nearest, the slowest frame to a tenth of a ms.
#[test]
fn the_numbers_are_rounded_to_whole_frames_and_tenths_of_a_millisecond() {
    let mut m = Meter::default();
    // 6.944 ms frames (144 a second): 37 of them make 256.9 ms.
    for _ in 0..37 {
        m.frame(Duration::from_micros(6_944));
    }
    assert_eq!(text(&m), Some(("144 fps".into(), "max 6.9 ms".into())));
    let mut m = Meter::default();
    // 16.65 ms frames: 16 of them in 266.4 ms, 60.06 a second, show 60; the frame 16.7
    // (16.65 rounds up).
    for _ in 0..16 {
        m.frame(Duration::from_micros(16_650));
    }
    assert_eq!(text(&m), Some(("60 fps".into(), "max 16.7 ms".into())));
    // A long hitch: one frame of 1.5 s.
    let mut m = Meter::default();
    m.frame(ms(1500));
    assert_eq!(text(&m), Some(("1 fps".into(), "max 1500.0 ms".into())));
    let [a, b] = lines(Readout {
        fps: 99_999,
        slowest_tenths_ms: 99_999,
    });
    assert_eq!((a.as_str(), b.as_str()), ("99999 fps", "max 9999.9 ms"));
}

/// The meter takes its frames from the presents' times; a reset forgets the time since the
/// last one (the counter was off), and every readout has a new generation.
#[test]
fn presents_make_frames_and_a_reset_forgets_the_gap() {
    let mut m = Meter::default();
    let t0 = Instant::now();
    for i in 0..=25u64 {
        m.presented(t0 + ms(10 * i));
    }
    let (r, g) = m.readout();
    assert_eq!(r.map(|r| r.fps), Some(100));
    m.reset();
    assert_eq!(m.readout(), (None, g + 1));
    // The first present after the reset only starts the clock: the 10 s gap is no frame.
    for i in 0..=25u64 {
        m.presented(t0 + Duration::from_secs(10) + ms(20 * i));
    }
    let (r, g2) = m.readout();
    assert_eq!(
        r,
        Some(Readout {
            fps: 50,
            slowest_tenths_ms: 200
        })
    );
    assert!(g2 > g + 1);
}

/// A window that took no frame (minimised) or was away (Alt-Tab): the time until the next
/// present is not shown as a slow frame; a slow frame the game itself gave still is.
#[test]
fn time_away_is_no_frame_but_a_slow_frame_is() {
    let t0 = Instant::now();
    let run = |away: bool| {
        let mut m = Meter::default();
        let mut t = t0;
        for _ in 0..=10 {
            m.presented(t);
            t += ms(10);
        }
        // 8 s without a frame, then 10 ms frames until a period ends.
        if away {
            m.no_frame();
        }
        t += Duration::from_secs(8);
        for _ in 0..=30 {
            m.presented(t);
            t += ms(10);
        }
        m.readout().0.map(|r| r.slowest_tenths_ms)
    };
    assert_eq!(run(true), Some(100), "away: the slowest is a 10 ms frame");
    assert_eq!(
        run(false),
        Some(80_100),
        "a stall the player saw shows in full"
    );
}

/// F11 toggles once per press: its repeats while held and its release change nothing, and
/// every F11 message is taken (the game never sees it); other keys pass and change nothing.
#[test]
fn f11_toggles_once_per_press_and_never_reaches_the_game() {
    let _switch = crate::scene_light::SWITCH_TESTS
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    show(false);
    let (down, up, sys_down) = (0x100, 0x101, 0x104);
    let repeat = 1 << 30;
    // No wgpu device on the game's window (the real Direct3D 9 draws): F11 is the game's.
    set_window_device(false);
    assert!(!window_key(down, KEY, 0x0057_0001, false));
    assert!(!window_key(
        up,
        KEY,
        0x0057_0001 | repeat | (1 << 31),
        false
    ));
    assert!(!shown(), "no counter to show");
    set_window_device(true);
    assert!(window_key(down, KEY, 0x0057_0001, false));
    assert!(shown());
    for _ in 0..20 {
        assert!(window_key(down, KEY, 0x0057_0001 | repeat, false));
    }
    assert!(shown(), "held: no flutter");
    assert!(window_key(up, KEY, 0x0057_0001 | repeat | (1 << 31), false));
    assert!(shown(), "the release changes nothing");
    assert!(window_key(sys_down, KEY, 0x0057_0001, false));
    assert!(!shown(), "pressed again (with Alt too): off");
    // F12 (the report), F10, Escape and a character pass, and change nothing.
    for vk in [0x7b, 0x79, 0x1b, 0x41] {
        assert!(!window_key(down, vk, 0x0001_0001, false));
        assert!(!window_key(down, vk, 0x0001_0001, true), "with Shift too");
    }
    // Not a key message.
    assert!(!window_key(0x102, KEY, 0, false));
    assert!(!shown());
    // Another window layer's F11 (by its own key codes): the same rules.
    assert!(key(true, false, false));
    assert!(shown());
    assert!(key(true, true, false) && key(false, true, false));
    assert!(shown(), "held and let go: still on");
    assert!(key(true, false, false));
    assert!(!shown());
    // Shift+F11 while the new lighting cannot be switched (the real Direct3D 9, a test run):
    // the counter's, as F11.
    crate::scene_light::forbid_switch();
    assert!(key(true, false, true));
    assert!(shown());
    assert!(key(true, false, true));
    assert!(!shown());
    set_window_device(false);
    assert!(!key(true, false, false));
    assert!(!shown(), "no wgpu device: the game's key");
}

/// Shift+F11 switches the new lighting while it can be switched (its first press only), the
/// counter untouched; plain F11 is still the counter's; with no wgpu device on the game's
/// window both are the game's and nothing changes.
#[test]
fn shift_f11_switches_the_new_lighting() {
    use crate::scene_light::{allow_switch, forbid_switch, wanted, Parts};
    let _switch = crate::scene_light::SWITCH_TESTS
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let (down, up) = (0x100, 0x101);
    let repeat = 1 << 30;
    show(false);
    set_window_device(true);
    allow_switch(Parts::default());
    assert!(window_key(down, KEY, 0x0057_0001, true));
    assert_eq!(wanted(), Parts::ALL, "from the original's look: all of it");
    assert!(!shown(), "the counter is not touched");
    for _ in 0..5 {
        assert!(window_key(down, KEY, 0x0057_0001 | repeat, true));
    }
    assert!(window_key(up, KEY, 0x0057_0001 | repeat | (1 << 31), true));
    assert_eq!(wanted(), Parts::ALL, "held and let go: one switch");
    // Through another window layer's keys: the next part.
    assert!(key(true, false, true));
    assert_eq!(wanted(), Parts::ALL.next());
    // Plain F11 is the counter's.
    assert!(key(true, false, false));
    assert!(shown());
    assert_eq!(wanted(), Parts::ALL.next());
    assert!(key(true, false, false));
    assert!(!shown());
    // No wgpu device: the game's key, nothing switched.
    set_window_device(false);
    assert!(!key(true, false, true));
    assert_eq!(wanted(), Parts::ALL.next());
    forbid_switch();
}

/// The quads: a plate in the top-right corner, then each character right-aligned on its line,
/// a space drawn as nothing; all inside the window.
#[test]
fn the_readout_sits_in_the_top_right_corner() {
    let mut out = [[0.0; QUAD_FLOATS]; MAX_QUADS];
    let l = lines(Readout {
        fps: 144,
        slowest_tenths_ms: 93,
    });
    let n = layout(&l, (1920, 1080), (12, 24), &mut out);
    // "144 fps" has 6 drawn characters, "max 9.3 ms" 8.
    assert_eq!(n, 1 + 6 + 8);
    let px = |q: &[f32; QUAD_FLOATS]| {
        (
            ((q[0] + 1.0) / 2.0 * 1920.0).round(),
            ((1.0 - q[1] - q[3]) / 2.0 * 1080.0).round(),
            (q[2] / 2.0 * 1920.0).round(),
            (q[3] / 2.0 * 1080.0).round(),
        )
    };
    // The plate: 10 characters wide plus 8 pixels each side, 12 pixels from the edges.
    assert_eq!(
        px(&out[0]),
        (1920.0 - 12.0 - 120.0 - 16.0, 12.0, 136.0, 64.0)
    );
    assert!(out[0][4] < 0.0, "the plate takes no glyph");
    // The last character of each line ends 8 pixels inside the plate's right edge.
    assert_eq!(px(&out[6]), (1920.0 - 20.0 - 12.0, 20.0, 12.0, 24.0));
    assert_eq!(px(&out[14]), (1920.0 - 20.0 - 12.0, 44.0, 12.0, 24.0));
    // The 's' of "fps" is the strip's 14th glyph.
    let count = GLYPHS.len() as f32;
    assert_eq!(out[6][4], 13.0 / count);
    assert_eq!(glyph_height(1080), 24);
    assert_eq!(glyph_height(480), 14);
    assert_eq!(glyph_height(2160), 48);
}

/// A note shows until its time is up, and not from then on.
#[test]
fn a_note_shows_until_its_time_is_up() {
    let now = std::time::Instant::now();
    let until = now + NOTE_TIME;
    assert!(note_shows(until, now));
    assert!(note_shows(until, until - Duration::from_millis(1)));
    assert!(!note_shows(until, until));
    assert!(!note_shows(until, until + Duration::from_secs(1)));
}

/// The note's plate and text sit in the top-right corner, right-aligned with the counter's
/// plate: in its place while the counter is hidden, a padding under it while it shows; the
/// text inside the plate at its own size, the plate dark and taking no texture.
#[test]
fn the_note_sits_under_the_counter() {
    let px = |q: &[f32; QUAD_FLOATS]| {
        (
            ((q[0] + 1.0) / 2.0 * 1920.0).round(),
            ((1.0 - q[1] - q[3]) / 2.0 * 1080.0).round(),
            (q[2] / 2.0 * 1920.0).round(),
            (q[3] / 2.0 * 1080.0).round(),
        )
    };
    // Glyphs 24 high at 1080 lines: a padding of 8, a margin of 12 (the counter's).
    let alone = note_layout((300, 24), (1920, 1080), 24, false);
    assert_eq!(
        px(&alone[0]),
        (1920.0 - 12.0 - 300.0 - 16.0, 12.0, 316.0, 40.0)
    );
    assert_eq!(px(&alone[1]), (1920.0 - 20.0 - 300.0, 20.0, 300.0, 24.0));
    assert!(alone[0][4] < 0.0, "the plate takes no texture");
    assert_eq!(alone[1][4..8], [0.0, 0.0, 1.0, 1.0], "the whole text image");
    // Under the counter's plate (12 down, 64 high: two lines and their padding), a padding
    // between them.
    let below = note_layout((300, 24), (1920, 1080), 24, true);
    assert_eq!(px(&below[0]).1, 12.0 + 64.0 + 8.0);
    assert_eq!(px(&below[0]).0, px(&alone[0]).0);
    assert_eq!(px(&below[1]).1, px(&below[0]).1 + 8.0);
}
