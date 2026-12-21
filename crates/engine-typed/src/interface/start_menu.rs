use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};


// Typed from 007cc5f0
/// Whether menu class `class` is one of the 20 classes the start menu hides
/// when it opens over them (the compiler's byte-table switch over
/// `0x3f0..=0x43c`).
pub fn fn_007cc5f0(_e: &mut Engine, class: u32) -> bool {
    matches!(
        class,
        0x3f0
            | 0x3f1
            | 0x3f4
            | 0x3f6
            | 0x3f8
            | 0x403
            | 0x417
            | 0x418
            | 0x41b
            | 0x41d
            | 0x420
            | 0x423
            | 0x433
            | 0x434
            | 0x435
            | 0x438
            | 0x439
            | 0x43a
            | 0x43b
            | 0x43c
    )
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x007c_c5f0, fn_007cc5f0(u32) -> bool),
    ]
}
