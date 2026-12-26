//! Build the pixel font from bitmap rows and choose glyphs for unsupported characters.

use super::bitmap_font;

/// The port's own 5 by 7 glyphs (`bitmap_font`) in a taller cell, 6 by 10: two rows under the
/// line, so the letters that reach below it (g, j, p, q, y) are drawn with their tails there
/// instead of squeezed above the line, where they read as 9, r and ?. Each glyph is 9 rows, top
/// first, bit 4 the leftmost column; printable ASCII, anything else the box.
pub struct PixelGlyphs([[u8; 9]; 96]);

/// The cell: one column and one row of space beside the 5 by 9 glyph.
pub(super) const PIXEL_CELL: (u32, u32) = (6, 10);

/// The letters drawn again with their tails below the line (rows 7 and 8).
const DESCENDERS: [(char, [u8; 9]); 5] = [
    (
        'g',
        [
            0, 0, 0b01111, 0b10001, 0b10001, 0b10001, 0b01111, 0b00001, 0b01110,
        ],
    ),
    (
        'j',
        [
            0b00010, 0, 0b00110, 0b00010, 0b00010, 0b00010, 0b00010, 0b10010, 0b01100,
        ],
    ),
    (
        'p',
        [
            0, 0, 0b11110, 0b10001, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000,
        ],
    ),
    (
        'q',
        [
            0, 0, 0b01111, 0b10001, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001,
        ],
    ),
    (
        'y',
        [
            0, 0, 0b10001, 0b10001, 0b10001, 0b10001, 0b01111, 0b00001, 0b01110,
        ],
    ),
];

impl PixelGlyphs {
    /// The port's glyphs, read back from its own drawing at size 1, with [`DESCENDERS`].
    pub(super) fn new() -> PixelGlyphs {
        let mut table = [[0u8; 9]; 96];
        for (i, rows) in table.iter_mut().enumerate() {
            // 0x20..=0x7e, then the box (any character outside them) at 95.
            let c = if i < 95 {
                char::from(0x20 + i as u8)
            } else {
                '\u{80}'
            };
            let (w, _, px) = bitmap_font::raster(&c.to_string(), 1);
            for (y, row) in rows.iter_mut().take(7).enumerate() {
                for x in 0..5u32 {
                    if px[((y as u32 * w + x) * 4 + 3) as usize] != 0 {
                        *row |= 1 << (4 - x);
                    }
                }
            }
        }
        for (c, rows) in DESCENDERS {
            table[c as usize - 0x20] = rows;
        }
        PixelGlyphs(table)
    }

    pub(super) fn glyph(&self, c: char) -> &[u8; 9] {
        let c = if c == '\t' { ' ' } else { c };
        match u32::from(c) {
            n @ 0x20..=0x7e => &self.0[(n - 0x20) as usize],
            _ => &self.0[95],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Canvas, Font};
    use super::PixelGlyphs;

    /// The letters with tails draw them below the line (rows 7 and 8); the others keep the
    /// port's glyph as it is, with those two rows empty.
    #[test]
    fn descenders_go_below_the_line() {
        let g = PixelGlyphs::new();
        for c in ['g', 'j', 'p', 'q', 'y'] {
            let rows = g.glyph(c);
            assert!(rows[7] != 0 && rows[8] != 0, "{c}: {rows:?}");
            assert_eq!(rows[0] | rows[1], if c == 'j' { 0b00010 } else { 0 }, "{c}");
        }
        assert_eq!(
            *g.glyph('1'),
            [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110, 0, 0]
        );
        for c in ['a', 'x', 'A', ',', '?'] {
            assert_eq!(g.glyph(c)[7] | g.glyph(c)[8], 0, "{c}");
        }
        // Outside printable ASCII: the box.
        assert_eq!(g.glyph('\u{e9}')[0], 0b11111);
    }

    #[test]
    fn tab_tilde_and_del_have_fixed_rows_and_metrics() {
        let glyphs = PixelGlyphs::new();
        assert_eq!(*glyphs.glyph('\t'), [0; 9]);
        assert_eq!(*glyphs.glyph('~'), [0, 0, 8, 21, 2, 0, 0, 0, 0]);
        assert_eq!(*glyphs.glyph('\x7f'), [31, 17, 17, 17, 17, 17, 31, 0, 0]);
        let font = Font::pixel();
        assert_eq!(font.advance('x'), 18.0);
        assert_eq!(font.line_height(), 30);
        let mut image = Canvas::new(90, 30);
        assert_eq!(font.draw(&mut image, 0, 0, "gjpqy", [1.0; 4]), 5);
        for (col, rows) in [
            [0, 0, 15, 17, 17, 17, 15, 1, 14],
            [2, 0, 6, 2, 2, 2, 2, 18, 12],
            [0, 0, 30, 17, 17, 17, 30, 16, 16],
            [0, 0, 15, 17, 17, 17, 15, 1, 1],
            [0, 0, 17, 17, 17, 17, 15, 1, 14],
        ]
        .iter()
        .enumerate()
        {
            for (row, bits) in rows.iter().enumerate() {
                for x in 0..5 {
                    let at = (row * 3 * 90 + col * 18 + x * 3) * 4;
                    assert_eq!(
                        image.pixels[at],
                        if bits & (1 << (4 - x)) != 0 { 255 } else { 0 }
                    );
                }
            }
        }
    }
}
