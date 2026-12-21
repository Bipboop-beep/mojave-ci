use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 004da3f0
/// Loads a counted array from the save.
pub fn fn_004da3f0(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let buffer = e.global::<u32>(0x011d_e45c);
    typed_call!(
        crate::forms::FAMILY,
        0x0085_79e0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
            e,
            crate::word_as(buffer),
            crate::word_as(base),
            crate::word_as(1u32)
        )
    );
    let count = u32::from(e.mem.u8(base));
    let size = count.checked_mul(0x1c).unwrap_or(u32::MAX);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .into_ret()
    .u32();
    let entries = if block == 0 {
        0
    } else {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1050,
            crate::dispatch::math::construct_array(
                e,
                crate::word_as(block),
                crate::word_as(0x1cu32),
                crate::word_as(count),
                crate::word_as(0x0055_a400u32)
            )
        );
        block
    };
    e.mem.set_u32(base + 0x4, entries);
    let bytes = u32::from(e.mem.u8(base)).wrapping_mul(0x1c);
    let entries = e.mem.u32(base + 0x4);
    let buffer = e.global::<u32>(0x011d_e45c);
    typed_call!(
        crate::forms::FAMILY,
        0x0085_79e0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
            e,
            crate::word_as(buffer),
            crate::word_as(entries),
            crate::word_as(bytes)
        )
    );
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x004d_a3f0, fn_004da3f0(Ptr))]
}
