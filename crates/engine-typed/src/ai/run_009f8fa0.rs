use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `memmove` (`00ec7230`, engine map; cdecl: destination, source, size).
const MEMMOVE: u32 = 0x00ec_7230;
/// The size of a `SpectatorThreatInfo` (Xbox PDB, 0x34 bytes).
const THREAT_SIZE: u32 = 0x34;

// Typed from 009f8fa0
/// Unnamed in the engine map (the `BSSimpleArray<SpectatorThreatInfo,1024>`
/// item move; `thiscall`, `RET 0xC`): moves `count` 0x34-byte threats from
/// `source` to `destination` one by one (`memmove` of 0x34 bytes): forward
/// when the destination is below the source, backward (the index compared
/// signed) when above, nothing when they are equal or `count` is 0.
pub fn fn_009f8fa0(e: &mut Engine, _this: Ptr, destination: Ptr, source: Ptr, count: u32) {
    if count == 0 {
        return;
    }
    let (to, from) = (destination.addr(), source.addr());
    let at = |base: u32, index: u32| index.wrapping_mul(THREAT_SIZE).wrapping_add(base);
    if to < from {
        let mut index = 0u32;
        while index < count {
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_7230,
                crate::crt::mem::memmove(
                    e,
                    crate::word_as(at(to, index)),
                    crate::word_as(at(from, index)),
                    crate::word_as(THREAT_SIZE)
                )
            );
            index = index.wrapping_add(1);
        }
    } else if to > from {
        let mut index = count.wrapping_sub(1) as i32;
        while index >= 0 {
            let i = index as u32;
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_7230,
                crate::crt::mem::memmove(
                    e,
                    crate::word_as(at(to, i)),
                    crate::word_as(at(from, i)),
                    crate::word_as(THREAT_SIZE)
                )
            );
            index = index.wrapping_sub(1);
        }
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x009f_8fa0, fn_009f8fa0(Ptr, Ptr, Ptr, u32))]
}
