use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 00525a90
/// What the current ammunition's own pointer names, or this object's pointer at `+0x118` without one.
pub fn fn_00525a90(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let first = e.call(0x0052_5980, &args![this, source]).u32();
    if first != 0 {
        let second = typed_call!(
            crate::ai::FAMILY,
            0x008d_80e0,
            crate::ai::operations::dialogue_package_get_target_of_conversation(
                e,
                crate::word_as(first)
            )
        )
        .addr();
        if second != 0 {
            return Ptr::new(second);
        }
    }
    Ptr::new(e.mem.u32(this.addr() + 0x118))
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0052_5a90, fn_00525a90(Ptr, Ptr) -> Ptr)]
}
