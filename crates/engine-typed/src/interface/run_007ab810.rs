use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `Font::ConvertCharacter` (`00a122b0`, `cdecl`, one word: the character's address).
const CONVERT_CHARACTER: u32 = 0x00a1_22b0;
/// `005bd5b0` (no words): the font manager; `005bd5c0` (`thiscall`, one word): its font of
/// that index.
const FONT_MANAGER_005BD5B0: u32 = 0x005b_d5b0;
const GET_FONT_005BD5C0: u32 = 0x005b_d5c0;
/// `0.0` (`double`, `01012060`).
const ZERO: u32 = 0x0101_2060;

/// Whether the glyph of `character` in font `index` has zero width: `Some(true)` when its
/// float +0x14c (glyphs of 0x38 bytes at the font's +0x38) equals 0.0 (`01012060`; `FCOMP`,
/// `TEST AH,0x44`, `JNP`), `Some(false)` when not, `None` without the font or its glyphs.
fn zero_width(e: &mut Engine, index: u32, character: u8) -> Option<bool> {
    let manager = typed_call!(
        crate::scripts::FAMILY,
        0x005b_d5b0,
        crate::scripts::fields::tesscriptfunctions_read_debug_line_array(e)
    )
    .into_ret()
    .u32();
    let font = typed_call!(
        crate::scripts::FAMILY,
        0x005b_d5c0,
        crate::scripts::components::tesscriptfunctions_get_stride(
            e,
            crate::word_as(manager),
            crate::word_as(index)
        )
    )
    .into_ret()
    .u32();
    if font == 0 || e.mem.u32(font + 0x38) == 0 {
        return None;
    }
    let glyphs = e.mem.u32(font + 0x38);
    let width = e.mem.u32(
        glyphs
            .wrapping_add(u32::from(character) * 0x38)
            .wrapping_add(0x14c),
    );
    let width = x87_load32(width);
    let zero = e.mem.f64(ZERO);
    Some(width == zero)
}

// Typed from 007ab820
/// The player name check (unnamed in the engine map; `PlayerNameEntryMenu`'s constructor
/// passes it to the text entry; `cdecl`, one word: the name). For each character until the
/// end, or until one is found bad: the character is converted (`Font::ConvertCharacter`);
/// `\` and `~` are bad; for fonts 0 and 6 (`005bd5c0`), when the font has glyphs, a glyph of
/// zero width makes it bad, any other character but a space counts as visible. True (`AL`)
/// when a visible character was seen and none was bad; a null name is false.
pub fn fn_007ab820(e: &mut Engine, name: u32) -> bool {
    let mut visible = false;
    let mut bad = false;
    let mut cursor = name;
    e.with_stack(4, |e, slot| {
        while cursor != 0 && !bad && e.mem.i8(cursor) != 0 {
            let character = e.mem.u8(cursor);
            e.mem.set_u8(slot.addr(), character);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_22b0,
                crate::dispatch::font::convert_quote(e, crate::word_as(slot))
            );
            let character = e.mem.u8(slot.addr());
            bad = character == 0x5c || character == 0x7e;
            for index in [0u32, 6] {
                match zero_width(e, index, character) {
                    Some(true) => bad = true,
                    Some(false) => visible = visible || character != 0x20,
                    None => {}
                }
            }
            cursor = cursor.wrapping_add(1);
        }
    });
    visible && !bad
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x007a_b820, fn_007ab820(u32) -> bool)]
}
