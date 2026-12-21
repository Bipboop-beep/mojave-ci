use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 00618660
/// `TESTopic`'s vtable slot 0x130 (`GetEditorID` in the Xbox PDB's
/// `TESForm` vtable): the text of the editor ID string at +0x40
/// (`00559450`, called again for the result), or the empty string at
/// `01011584` when that is null.
pub fn fn_00618660(e: &mut Engine, this: Ptr) -> u32 {
    let text = this.addr() + 0x40;
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text)) == 0 {
        0x0101_1584
    } else {
        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text))
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0061_8660, fn_00618660(Ptr) -> u32)]
}
