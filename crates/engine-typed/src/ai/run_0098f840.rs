use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `memmove` (`00ec7230`, cdecl `(destination, source, size)`).
const MEMMOVE: u32 = 0x00ec_7230;
/// The size of the array's entries.
const ENTRY_SIZE: u32 = 0x68;

// Typed from 0098f960
/// Moves `count` 0x68-byte entries from `source` to `destination`
/// (`memmove` per entry, `RET 0xC`): front to back when the destination is
/// lower, back to front when it is higher, nothing when they are the same
/// or `count` is 0. The back-to-front index is signed, as in the exe.
pub fn fn_0098f960(e: &mut Engine, _this: Ptr, destination: u32, source: u32, count: u32) {
    if count == 0 {
        return;
    }
    let entry = |base: u32, index: u32| index.wrapping_mul(ENTRY_SIZE).wrapping_add(base);
    if destination < source {
        let mut index = 0u32;
        while index < count {
            let to = entry(destination, index);
            let from = entry(source, index);
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_7230,
                crate::crt::mem::memmove(
                    e,
                    crate::word_as(to),
                    crate::word_as(from),
                    crate::word_as(ENTRY_SIZE)
                )
            );
            index += 1;
        }
    } else if destination > source {
        let mut index = count.wrapping_sub(1) as i32;
        while index >= 0 {
            let to = entry(destination, index as u32);
            let from = entry(source, index as u32);
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_7230,
                crate::crt::mem::memmove(
                    e,
                    crate::word_as(to),
                    crate::word_as(from),
                    crate::word_as(ENTRY_SIZE)
                )
            );
            index -= 1;
        }
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0098_f960, fn_0098f960(Ptr, u32, u32, u32))]
}
