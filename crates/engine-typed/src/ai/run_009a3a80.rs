use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `memmove` (`00ec7230`, `cdecl`: destination, source, size).
const MEMMOVE: u32 = 0x00ec_7230;

// Typed from 009a3b20
/// Unnamed in the engine map (`thiscall`, `RET 0xc`; `this` is stored but never read): moves
/// `count` 0x14-byte elements from `source` to `destination` one element at a time (`memmove`
/// of 0x14 bytes each): forwards from the first element when `destination` is below
/// `source`, backwards from the last one when it is above, nothing when they are equal or
/// `count` is 0.
pub fn fn_009a3b20(e: &mut Engine, _this: Ptr, destination: u32, source: u32, count: u32) {
    if count == 0 {
        return;
    }
    if destination < source {
        let mut index = 0u32;
        while index < count {
            let offset = index.wrapping_mul(0x14);
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_7230,
                crate::crt::mem::memmove(
                    e,
                    crate::word_as(offset.wrapping_add(destination)),
                    crate::word_as(offset.wrapping_add(source)),
                    crate::word_as(0x14u32)
                )
            );
            index = index.wrapping_add(1);
        }
    } else if destination > source {
        let mut index = count.wrapping_sub(1);
        while index as i32 >= 0 {
            let offset = index.wrapping_mul(0x14);
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_7230,
                crate::crt::mem::memmove(
                    e,
                    crate::word_as(offset.wrapping_add(destination)),
                    crate::word_as(offset.wrapping_add(source)),
                    crate::word_as(0x14u32)
                )
            );
            index = index.wrapping_sub(1);
        }
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x009a_3b20, fn_009a3b20(Ptr, u32, u32, u32))]
}
