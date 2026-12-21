use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// The text edit menu. Tile pointers: +0x28 receives the starting text
    /// and shows the editor text, +0x2c has a game setting as its text and
    /// takes the text check's answer, +0x30 receives the prompt. The PC
    /// allocation size is not read from a constructor, 0x5c is the end of the
    /// last field.
    pub struct TextEditMenu: 0x5c {
        /// The function (cdecl, one argument: the editor's text) that says
        /// whether the text is acceptable; the result is the target trait
        /// of the tile at +0x2c. Null for none. Not in the Xbox PDB.
        0x58 pTextCheck: u32,
    }
}

/// The `BSStringT` that receives the accepted text (its `c_str` getter is
/// `007ab810`).
const ENTERED_TEXT: u32 = 0x011d_aed8;
/// The editor's text (its `BSStringT` at +0 returns the characters).
const EDITOR_TEXT: u32 = 0x0045_8b50;
/// Sets a `BSStringT` from characters (string object, characters, length).
const STRING_ASSIGN: u32 = 0x0040_37f0;

/// Offset of the embedded text editor.
const EDITOR: u32 = 0x34;

/// The seam at the click handler's start (JIP LN NVSE's `TextInputClose`).
const JIP_TEXT_INPUT_CLOSE: u32 = 0x007e_66a0;

// Typed from 007e66a0
/// Click handler (a virtual slot, `+0xc`): button 1 stores the editor's
/// text in the global string at `011daed8` and closes the menu. The second
/// word (the clicked tile, substituted from the first three tiles when 0)
/// is not used afterwards.
///
/// `0x7E66A0` (JIP LN NVSE's `TextInputClose`, a jump at this function's
/// start while JIP's text input menu is open): the seam is asked first with
/// the menu, the button and the tile, and an answer replaces the whole
/// function. While the hook has no user: one load.
pub fn fn_007e66a0(e: &mut Engine, this: Ptr<TextEditMenu>, button: i32, tile: u32) {
    if e.hook_users(engine_core::extend::Hook::TextInputClose) != 0
        && e.site(JIP_TEXT_INPUT_CLOSE, &[this.addr(), button as u32, tile])
            .is_some()
    {
        return;
    }
    if button == 1 {
        let text = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8b50,
            crate::cell_refs::tes_p2::fn_00458b50(e, crate::word_as(this.addr() + EDITOR))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(ENTERED_TEXT),
                crate::word_as(text),
                crate::word_as(0u32)
            )
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007e_65b0,
            crate::interface::operations::initialize_globals(e)
        );
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x007e_66a0,
        fn_007e66a0(Ptr<TextEditMenu>, i32, u32)
    )]
}
