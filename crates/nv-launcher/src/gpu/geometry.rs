//! Fit picture dimensions to the window and translate hits between coordinate systems.

/// The scale a picture of `picture`'s size is drawn at in `target`: the largest that fits, or
/// the largest whole one when that is at least nine tenths as large (its pixels stay sharp).
fn scale(picture: (u32, u32), target: (u32, u32)) -> f32 {
    let s = (target.0 as f32 / picture.0 as f32).min(target.1 as f32 / picture.1 as f32);
    let whole = s.floor();
    if whole >= 1.0 && whole >= s * 0.9 {
        whole
    } else {
        s
    }
}

/// Where a picture of `picture`'s size goes in `target`, centred, at [`scale`]'s size.
#[cfg(test)]
pub fn fit(picture: (u32, u32), target: (u32, u32)) -> (u32, u32, u32, u32) {
    let s = scale(picture, target);
    let (w, h) = (
        ((picture.0 as f32 * s) as u32).min(target.0),
        ((picture.1 as f32 * s) as u32).min(target.1),
    );
    ((target.0 - w) / 2, (target.1 - h) / 2, w, h)
}

/// How the terminal's 4:3 screen (`screen`, its size in its own units) stands in a window of
/// `window` pixels: at the scale `fit` gives it, centred, with black bars beside it (a wide
/// window) or above and below it (a tall one). The picture drawn is the window's own shape at
/// that scale, the screen in its middle, so what belongs to the window (its buttons) goes in the
/// window's corner; on neither side larger than `most` (the device's largest texture).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Framing {
    /// The picture's size, in the screen's units: the screen's own at the least.
    pub picture: (u32, u32),
    /// Where the screen's top-left corner is on the picture.
    pub screen_at: (i32, i32),
    /// Where the picture goes in the window: x, y, width and height, in pixels.
    pub rect: (u32, u32, u32, u32),
}

/// [`Framing`] for `screen` in `window`, the picture at most `most` on a side.
pub fn framing(screen: (u32, u32), window: (u32, u32), most: u32) -> Framing {
    let s = scale(screen, window);
    let side = |window: u32, own: u32| {
        if s > 0.0 {
            ((window as f32 / s) as u32).clamp(own, most.max(own))
        } else {
            own
        }
    };
    let picture = (side(window.0, screen.0), side(window.1, screen.1));
    let (w, h) = (
        ((picture.0 as f32 * s) as u32).min(window.0),
        ((picture.1 as f32 * s) as u32).min(window.1),
    );
    Framing {
        picture,
        screen_at: (
            ((picture.0 - screen.0) / 2) as i32,
            ((picture.1 - screen.1) / 2) as i32,
        ),
        rect: ((window.0 - w) / 2, (window.1 - h) / 2, w, h),
    }
}

impl Framing {
    /// The window position `pos` (pixels) in the picture's units; None in a window too small to
    /// show it.
    pub fn in_picture(&self, pos: (f64, f64)) -> Option<(f64, f64)> {
        let (x, y, w, h) = self.rect;
        if w == 0 || h == 0 {
            return None;
        }
        Some((
            (pos.0 - x as f64) * self.picture.0 as f64 / w as f64,
            (pos.1 - y as f64) * self.picture.1 as f64 / h as f64,
        ))
    }

    /// The window position `pos` in the screen's own units ([`Framing::in_picture`], less where
    /// the screen stands on the picture).
    pub fn in_screen(&self, pos: (f64, f64)) -> Option<(f64, f64)> {
        let (px, py) = self.in_picture(pos)?;
        Some((px - self.screen_at.0 as f64, py - self.screen_at.1 as f64))
    }

    /// The window rectangle (x, y, width, height, in pixels) of the picture's area `a` (in its
    /// units: the window's buttons).
    #[cfg(test)]
    pub fn area_in_window(&self, a: (i32, i32, u32, u32)) -> (f64, f64, f64, f64) {
        let (x, y, w, h) = self.rect;
        let (sx, sy) = (
            w as f64 / self.picture.0 as f64,
            h as f64 / self.picture.1 as f64,
        );
        (
            x as f64 + a.0 as f64 * sx,
            y as f64 + a.1 as f64 * sy,
            a.2 as f64 * sx,
            a.3 as f64 * sy,
        )
    }

    /// The window rectangle of the screen's own area `a` (in its units: its rows).
    #[cfg(test)]
    pub fn screen_area_in_window(&self, a: (i32, i32, u32, u32)) -> (f64, f64, f64, f64) {
        self.area_in_window((a.0 + self.screen_at.0, a.1 + self.screen_at.1, a.2, a.3))
    }
}

#[cfg(test)]
mod tests {
    use super::{fit, framing};

    /// The picture keeps its shape, centred; a size close to a whole multiple takes the multiple.
    #[test]
    fn the_picture_keeps_its_shape() {
        assert_eq!(fit((960, 720), (960, 720)), (0, 0, 960, 720));
        assert_eq!(fit((960, 720), (1920, 1440)), (0, 0, 1920, 1440));
        assert_eq!(fit((960, 720), (2000, 1440)), (40, 0, 1920, 1440));
        let (_, y, w, h) = fit((960, 720), (800, 800));
        assert!(
            (799..=800).contains(&w) && (599..=600).contains(&h),
            "{w}x{h}"
        );
        assert!((100..=101).contains(&y));
    }

    /// In a 4:3 window the picture is the screen itself, as before; in a wider or taller one it
    /// is the window's shape, the screen whole in its middle at the same scale as `fit`'s, so
    /// the picture fills the window (to a pixel) and the screen goes where `fit` puts it. The
    /// device's largest texture caps the picture, centred then.
    #[test]
    fn the_picture_takes_the_windows_shape_around_the_screen() {
        let screen = (960, 720);
        let f = framing(screen, (960, 720), 8192);
        assert_eq!(f.picture, screen);
        assert_eq!((f.screen_at, f.rect), ((0, 0), (0, 0, 960, 720)));
        assert_eq!(framing(screen, (1920, 1440), 8192).picture, screen);
        for (window, picture, at) in [
            ((3440, 1440), (1720, 720), (380, 0)),
            ((5120, 1440), (2560, 720), (800, 0)),
            ((2560, 1080), (1706, 720), (373, 0)),
            ((1280, 720), (1280, 720), (160, 0)),
            ((1080, 1920), (960, 1706), (0, 493)),
            ((2000, 1440), (1000, 720), (20, 0)),
        ] {
            let f = framing(screen, window, 8192);
            assert_eq!((f.picture, f.screen_at), (picture, at), "{window:?}");
            let (x, y, w, h) = f.rect;
            assert!(x <= 1 && y <= 1, "{window:?} {:?}", f.rect);
            assert!(
                window.0 - w <= 2 && window.1 - h <= 2,
                "{window:?} {:?}",
                f.rect
            );
            // The screen where `fit` puts it, to a pixel.
            let (fx, fy, fw, fh) = fit(screen, window);
            let (sx, sy, sw, sh) = f.screen_area_in_window((0, 0, screen.0, screen.1));
            assert!((sx - fx as f64).abs() <= 1.0 && (sy - fy as f64).abs() <= 1.0);
            assert!((sw - fw as f64).abs() <= 1.0 && (sh - fh as f64).abs() <= 1.0);
            // Window positions come back to the screen's units.
            let (px, py) = f.in_screen((sx + sw / 2.0, sy + sh / 2.0)).unwrap();
            assert!((px - 480.0).abs() < 1.0 && (py - 360.0).abs() < 1.0);
        }
        let capped = framing(screen, (5120, 1440), 2048);
        assert_eq!((capped.picture, capped.screen_at), ((2048, 720), (544, 0)));
        assert_eq!(capped.rect, (512, 0, 4096, 1440));
        assert_eq!(framing(screen, (0, 0), 8192).rect, (0, 0, 0, 0));
        assert_eq!(framing(screen, (0, 0), 8192).in_picture((1.0, 1.0)), None);
    }

    #[test]
    fn a_whole_scale_at_nine_tenths_still_snaps() {
        assert_eq!(fit((90, 90), (100, 100)), (5, 5, 90, 90));
        assert_eq!(fit((90, 90), (101, 101)), (0, 0, 101, 101));
        for size in [100, 101] {
            let f = framing((90, 90), (size, size), 90);
            let centre = f64::from(size) / 2.0;
            assert_eq!(f.in_screen((centre, centre)), Some((45.0, 45.0)));
        }
    }
}
