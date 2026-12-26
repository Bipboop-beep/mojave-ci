//! Place, hit-test and paint both window buttons in picture coordinates.

use super::{Area, Canvas, Look, WIDTH};

/// The window's own buttons (it has no title bar), in the screen's top-right corner on every
/// screen, the intro's too: minimise, then exit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Minimise,
    Exit,
}

impl Button {
    /// The sign it shows in the terminal's font: the usual ones.
    pub fn sign(self) -> &'static str {
        match self {
            Button::Minimise => "_",
            Button::Exit => "X",
        }
    }
}

/// The buttons' boxes (x, y, width, height) on a picture `width` wide (the screen's own
/// [`WIDTH`] in a 4:3 window; a wider window's picture is wider, `crate::gpu::Framing`): squares
/// a line high plus 10 (at most 45), 5 apart, 10 from the picture's top and right edges, so in
/// the window's corner, above the header (its first line starts at 60).
pub fn buttons(look: &Look, width: u32) -> [(Button, Area); 2] {
    let side = (look.font.line_height() + 10).min(45);
    let exit = width as i32 - 10 - side as i32;
    [
        (Button::Minimise, (exit - 5 - side as i32, 10, side, side)),
        (Button::Exit, (exit, 10, side, side)),
    ]
}

/// The button whose box holds the point `p` of a picture `width` wide (in the screen's units),
/// if any.
pub fn button_at(look: &Look, width: u32, p: (f64, f64)) -> Option<Button> {
    buttons(look, width)
        .into_iter()
        .find(|&(_, (x, y, w, h))| {
            p.0 >= x as f64
                && p.0 < (x + w as i32) as f64
                && p.1 >= y as f64
                && p.1 < (y + h as i32) as f64
        })
        .map(|(b, _)| b)
}

/// The buttons drawn over the picture (its top-right corner): each sign in the text's colour, the
/// ink of "X" centred in its box (so "_" sits low, as a minimise sign does); the one under the
/// mouse (`hover`) as the list's highlighted row is, its box filled at brightness 128 and alpha
/// 224, its sign in (0, 5, 0).
pub fn draw_buttons(c: &mut Canvas, look: &Look, hover: Option<Button>) {
    let (dx, dy) = sign_offset(look);
    for (b, (x, y, w, h)) in buttons(look, c.width) {
        let colour = if hover == Some(b) {
            c.fill(x, y, w, h, look.at(128.0, 224.0));
            [0.0, 5.0 / 255.0, 0.0, 1.0]
        } else {
            look.at(255.0, 255.0)
        };
        look.font.draw(c, x + dx, y + dy, b.sign(), colour);
    }
}

/// Where a sign's pen goes in its box: the ink of "X" (drawn once on its own) centred in it.
fn sign_offset(look: &Look) -> (i32, i32) {
    let side = buttons(look, WIDTH)[0].1 .2 as i32;
    let (w, h) = (look.font.width("X").max(1), look.font.line_height().max(1));
    let mut c = Canvas::new(w, h);
    look.font.draw(&mut c, 0, 0, "X", [1.0; 4]);
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    for y in 0..h {
        for x in 0..w {
            if c.pixels[((y * w + x) * 4) as usize] > 0 {
                (x0, y0) = (x0.min(x), y0.min(y));
                (x1, y1) = (x1.max(x + 1), y1.max(y + 1));
            }
        }
    }
    if x0 >= x1 {
        return ((side - w as i32) / 2, (side - h as i32) / 2);
    }
    ((side - (x0 + x1) as i32) / 2, (side - (y0 + y1) as i32) / 2)
}

#[cfg(test)]
mod tests {
    use super::super::HEIGHT;
    use super::{button_at, buttons, draw_buttons, Area, Button, Canvas, Look, WIDTH};

    /// The window's buttons draw their signs inside their boxes in the text's colour, and only
    /// the one under the mouse gets the list's highlight box (its sign then dark).
    #[test]
    fn the_buttons_show_the_highlight_under_the_mouse() {
        let look = Look::plain();
        let at = |c: &Canvas, x: i32, y: i32| {
            let i = ((y as u32 * c.width + x as u32) * 4) as usize;
            [c.pixels[i], c.pixels[i + 1], c.pixels[i + 2]]
        };
        let lit = |c: &Canvas, (x, y, w, h): Area| {
            (y..y + h as i32)
                .flat_map(|yy| (x..x + w as i32).map(move |xx| (xx, yy)))
                .filter(|&(xx, yy)| at(c, xx, yy) != [0, 0, 0])
                .count()
        };
        let mut plain = Canvas::new(WIDTH, HEIGHT);
        draw_buttons(&mut plain, &look, None);
        let boxes = buttons(&look, WIDTH);
        let inside: usize = boxes.iter().map(|&(_, b)| lit(&plain, b)).sum();
        assert!(
            boxes.iter().all(|&(_, b)| lit(&plain, b) > 20),
            "each sign drawn"
        );
        assert_eq!(
            lit(&plain, (0, 0, WIDTH, HEIGHT)),
            inside,
            "nothing outside the boxes"
        );
        let text = look.at(255.0, 255.0).map(|v| (v * 255.0).round() as u8);
        for (_, (x, y, w, h)) in boxes {
            let sign: Vec<_> = (y..y + h as i32)
                .flat_map(|yy| (x..x + w as i32).map(move |xx| (xx, yy)))
                .map(|(xx, yy)| at(&plain, xx, yy))
                .filter(|p| *p != [0, 0, 0])
                .collect();
            assert!(sign.contains(&[text[0], text[1], text[2]]), "{sign:?}");
        }
        let mut hovered = Canvas::new(WIDTH, HEIGHT);
        draw_buttons(&mut hovered, &look, Some(Button::Exit));
        let fill = {
            let mut c = Canvas::new(1, 1);
            c.fill(0, 0, 1, 1, look.at(128.0, 224.0));
            at(&c, 0, 0)
        };
        let (_, (ex, ey, ew, eh)) = boxes[1];
        let (_, (mx, my, _, _)) = boxes[0];
        assert_eq!(boxes[1].0, Button::Exit);
        assert_eq!(at(&hovered, ex + 1, ey + 1), fill);
        assert_eq!(at(&hovered, ex + ew as i32 - 2, ey + eh as i32 - 2), fill);
        assert_eq!(at(&hovered, mx + 1, my + 1), [0, 0, 0]);
        // The highlighted sign is dark on the box: no text-coloured pixel left in it.
        let exit_pixels: Vec<_> = (ey..ey + eh as i32)
            .flat_map(|yy| (ex..ex + ew as i32).map(move |xx| (xx, yy)))
            .map(|(xx, yy)| at(&hovered, xx, yy))
            .collect();
        assert!(!exit_pixels.contains(&[text[0], text[1], text[2]]));
        assert!(
            exit_pixels.iter().any(|p| *p != fill),
            "the sign shows on the box"
        );
    }

    #[test]
    fn plain_buttons_include_their_origins_but_exclude_far_edges() {
        let look = Look::plain();
        assert_eq!(
            buttons(&look, 960),
            [
                (Button::Minimise, (865, 10, 40, 40)),
                (Button::Exit, (910, 10, 40, 40))
            ]
        );
        assert_eq!(Button::Minimise.sign(), "_");
        assert_eq!(Button::Exit.sign(), "X");
        let hit = |x, y| button_at(&look, 960, (x, y));
        assert_eq!(hit(865.0, 10.0), Some(Button::Minimise));
        assert_eq!(hit(910.0, 10.0), Some(Button::Exit));
        assert_eq!(hit(905.0, 10.0), None);
        assert_eq!(hit(950.0, 10.0), None);
        assert_eq!(hit(910.0, 50.0), None);
        let image = |button| {
            let mut canvas = Canvas::new(960, 60);
            draw_buttons(&mut canvas, &look, Some(button));
            canvas.pixels
        };
        let left = image(Button::Minimise);
        let right = image(Button::Exit);
        let at = |x: usize| (9600 + x) * 4;
        assert_ne!(left, right);
        assert_eq!(&left[at(865)..at(865) + 4], &right[at(910)..at(910) + 4]);
        assert_eq!(&left[at(910)..at(910) + 4], &right[at(865)..at(865) + 4]);
    }
}
