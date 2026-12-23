use engine_core::prelude::*;

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 00493800
/// The animation's float at `+0xd0` added to the sequence's, rounded to a `float`.
pub fn fn_00493800(e: &mut Engine, animation: Ptr, sequence: Ptr) -> f64 {
    let seconds = typed_call!(
        crate::sky::FAMILY,
        0x0063_9aa0,
        crate::sky::precipitation::float_at_48(e, crate::word_as(sequence))
    )
    .into_ret()
    .f64();
    let offset = e.mem.u32(animation.addr().wrapping_add(0xd0));
    x87_load32(x87_store32(x87_add(seconds, x87_m32(offset))))
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0049_3800, fn_00493800(Ptr, Ptr) -> f64)]
}
