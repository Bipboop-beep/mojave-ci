use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 008d54e0
/// The size `fn_008d5510` saves: 1 + 4 (16-bit); the stack word (`RET 4`)
/// is not read.
pub fn fn_008d54e0(_e: &mut Engine, _this: u32, _unused_1: u32) -> u16 {
    1 + 4
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x008d_54e0, fn_008d54e0(u32, u32) -> u16)]
}
