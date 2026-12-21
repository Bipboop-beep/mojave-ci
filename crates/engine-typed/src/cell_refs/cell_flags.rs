use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};


// Typed from 005548a0
/// cdecl `(kind)`: true for the form type bytes `0x3a` to `0x40`, `0x42`,
/// `0x43` and `0x69` (a jump table). The names of those types are not
/// confirmed from the exe.
pub fn fn_005548a0(_e: &mut Engine, kind: u8) -> bool {
    matches!(kind, 0x3a..=0x40 | 0x42 | 0x43 | 0x69)
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0055_48a0, fn_005548a0(u8) -> bool),
    ]
}
