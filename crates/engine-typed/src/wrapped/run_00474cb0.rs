use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The byte global that keeps [`fn_00474cb0`] from entering itself again
/// while the virtual call it makes runs.
const NAME_LENGTH_GUARD: u32 = 0x011c_40c8;

// Typed from 00474cb0
/// The length of the form's name, 0 when it asks for its own name again.
pub fn fn_00474cb0(e: &mut Engine, this: Ptr) -> u32 {
    if e.global::<u8>(NAME_LENGTH_GUARD) != 0 {
        return 0;
    }
    e.set_global::<u8>(NAME_LENGTH_GUARD, 1);
    let text = e.vcall(this.addr(), 0x130, &[]).u32();
    e.set_global::<u8>(NAME_LENGTH_GUARD, 0);
    if text == 0 {
        0
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x0044_a670,
            crate::forms::debug_string::text_length(e, crate::word_as(text))
        )
        .into_ret()
        .u32()
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0047_4cb0, fn_00474cb0(Ptr) -> u32)]
}
