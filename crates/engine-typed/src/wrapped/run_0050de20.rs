use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 0050de20
/// Updates a light, with a reference to its node that lasts for the call.
pub fn fn_0050de20(e: &mut Engine, this: Ptr, holder: u32, extra: u32) -> bool {
    let pointer = e.with_stack(4, |e, slot| {
        typed_call!(
            crate::scene::FAMILY,
            0x0055_9a40,
            crate::scene::helpers::pointer_copy(e, crate::word_as(slot), crate::word_as(holder))
        );
        e.mem.u32(slot.addr())
    });
    typed_call!(
        crate::forms::FAMILY,
        0x0050_de60,
        crate::forms::run_0050de20::fn_0050de60(
            e,
            crate::word_as(this),
            crate::word_as(pointer),
            crate::word_as(holder.wrapping_add(4)),
            crate::word_as(extra)
        )
    )
    .into_ret()
    .bool()
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0050_de20, fn_0050de20(Ptr, u32, u32) -> bool)]
}
