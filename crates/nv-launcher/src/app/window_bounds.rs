//! Choose the initial window size and position from monitor, work area and frame dimensions.

use crate::screen;

/// How much of the monitor's height the first window may take: on Windows 80%, leaving room for
/// its title bar and the taskbar; elsewhere 88%.
pub const HEIGHT_SHARE: f64 = if cfg!(windows) { 0.80 } else { 0.88 };

/// The first window's size, in the monitor's logical units: the terminal's 4:3 shape at most
/// 960 by 720, and no more than [`HEIGHT_SHARE`] of the monitor's height and 90% of its width (a
/// scaled laptop screen is often under 800 high), so the prompt at the bottom shows.
pub fn first_size(monitor: Option<(f64, f64)>) -> (f64, f64) {
    let (w, h) = (f64::from(screen::WIDTH), f64::from(screen::HEIGHT));
    let Some((mw, mh)) = monitor.filter(|&(mw, mh)| mw > 0.0 && mh > 0.0) else {
        return (w, h);
    };
    let height = h.min(mh * HEIGHT_SHARE).min(mw * 0.9 * 3.0 / 4.0);
    ((height * 4.0 / 3.0).floor(), height.floor())
}

/// The smallest the window may be made, in the monitor's logical units: half the terminal's
/// size, but never more than the first size (`first`, [`first_size`]), so a monitor that says it
/// is very small in logical units (a scale factor larger than its height allows, as a monitor
/// reporting a wrong size in millimetres can give on X11) never gets a window taller or wider
/// than itself, its bottom rows off the screen.
pub fn least_size(first: (f64, f64)) -> (f64, f64) {
    (
        (f64::from(screen::WIDTH) / 2.0).min(first.0),
        (f64::from(screen::HEIGHT) / 2.0).min(first.1),
    )
}

/// Where a window of `size` stands centred on a monitor at `origin` of `monitor`'s size (all in
/// the same pixels).
pub fn centred(origin: (i32, i32), monitor: (u32, u32), size: (u32, u32)) -> (i32, i32) {
    let half = |m: u32, s: u32| (i64::from(m) - i64::from(s)).max(0) as i32 / 2;
    (
        origin.0 + half(monitor.0, size.0),
        origin.1 + half(monitor.1, size.1),
    )
}

/// The first window inside a monitor's work area `work` (x, y, width, height, without the taskbar,
/// in physical pixels): its inner size `inner` made smaller (its 4:3 shape kept) until it fits
/// with its frame `frame` (the title bar and borders), and its OUTER rectangle centred there.
/// Returns the inner size and the outer rectangle's position.
pub fn fit_in(
    work: (i32, i32, u32, u32),
    frame: (u32, u32),
    inner: (u32, u32),
) -> ((u32, u32), (i32, i32)) {
    let room = (
        work.2.saturating_sub(frame.0).max(1),
        work.3.saturating_sub(frame.1).max(1),
    );
    let (mut w, mut h) = inner;
    if h > room.1 {
        (w, h) = (room.1 * 4 / 3, room.1);
    }
    if w > room.0 {
        (w, h) = (room.0, room.0 * 3 / 4);
    }
    let at = centred(
        (work.0, work.1),
        (work.2, work.3),
        (w + frame.0, h + frame.1),
    );
    ((w, h), at)
}

#[cfg(test)]
mod tests {
    use super::{centred, first_size, fit_in, least_size, HEIGHT_SHARE};

    /// The first window keeps the terminal's 4:3 shape, at most 960 by 720, and fits a small or
    /// scaled screen with room to spare.
    #[test]
    fn the_first_window_fits_the_screen() {
        assert_eq!(first_size(None), (960.0, 720.0));
        assert_eq!(first_size(Some((2560.0, 1440.0))), (960.0, 720.0));
        // A 1920x1080 laptop at 150%: 1280 by 720 logical.
        let (w, h) = first_size(Some((1280.0, 720.0)));
        assert!(
            h <= 720.0 * HEIGHT_SHARE && (w / h - 4.0 / 3.0).abs() < 0.01,
            "{w}x{h}"
        );
        // Windows leaves room for the title bar and the taskbar.
        let expect = if cfg!(windows) {
            (768.0, 576.0)
        } else {
            (844.0, 633.0)
        };
        assert_eq!(first_size(Some((1280.0, 720.0))), expect);
        // A narrow screen: the width decides.
        let (w, h) = first_size(Some((800.0, 1280.0)));
        assert!(
            w <= 800.0 * 0.9 && (w / h - 4.0 / 3.0).abs() < 0.01,
            "{w}x{h}"
        );
        // Ultrawide screens (21:9, 32:9): the height decides, never the width; the window is
        // the terminal's 4:3, never the monitor's shape.
        for monitor in [(3440.0, 1440.0), (5120.0, 1440.0), (2560.0, 1080.0)] {
            assert_eq!(first_size(Some(monitor)), (960.0, 720.0), "{monitor:?}");
        }
        // The smallest window: half the terminal, never more than the first window, even on a
        // monitor whose logical size is far too small (a wrong scale factor).
        assert_eq!(least_size((960.0, 720.0)), (480.0, 360.0));
        for monitor in [(242.0, 101.0), (640.0, 360.0), (1280.0, 720.0)] {
            let first = first_size(Some(monitor));
            let least = least_size(first);
            assert!(least.0 <= first.0 && least.1 <= first.1, "{monitor:?}");
            assert!(first.1 <= monitor.1 && first.0 <= monitor.0, "{monitor:?}");
        }
        // Centred on its monitor, a second monitor's origin included; never left of it.
        assert_eq!(centred((0, 0), (1920, 1080), (960, 720)), (480, 180));
        assert_eq!(centred((1920, -200), (1280, 1024), (960, 720)), (2080, -48));
        assert_eq!(centred((0, 0), (800, 600), (960, 720)), (0, 0));
    }

    /// The whole window, frame included, inside the work area: a 1080p screen at 150% (work area
    /// 1032 high above a 48-pixel taskbar, a 59-pixel title bar) keeps its bottom above the
    /// taskbar, the outer rectangle centred in the work area; a window that fits keeps its size.
    #[test]
    fn the_whole_window_fits_the_work_area() {
        let ((w, h), (x, y)) = fit_in((0, 0, 1920, 1032), (16, 59), (1440, 1080));
        assert_eq!((w, h), (1297, 973));
        assert!(y >= 0 && y as u32 + h + 59 <= 1032, "{y} {h}");
        assert_eq!(x, (1920 - (w as i32 + 16)) / 2);
        assert_eq!(
            fit_in((0, 0, 1920, 1032), (16, 39), (960, 720)),
            ((960, 720), (472, 136))
        );
        // A work area that does not start at 0 (a taskbar at the top, a second monitor).
        assert_eq!(
            fit_in((1920, 40, 1280, 984), (0, 0), (960, 720)),
            ((960, 720), (2080, 172))
        );
        // Narrow: the width limits it, the shape kept.
        assert_eq!(
            fit_in((0, 0, 800, 1200), (0, 0), (960, 720)),
            ((800, 600), (0, 300))
        );
    }

    #[test]
    fn an_invalid_monitor_and_an_odd_work_area_use_whole_pixels() {
        assert_eq!(first_size(Some((0.0, 900.0))), (960.0, 720.0));
        assert_eq!(
            fit_in((-101, 5, 101, 81), (2, 4), (160, 120)),
            ((99, 74), (-101, 6))
        );
    }
}
