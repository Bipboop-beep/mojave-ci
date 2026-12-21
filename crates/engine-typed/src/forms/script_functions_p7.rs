use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 005d8a70
/// `thiscall`: `this + 0x2c`, the list embedded in a topic.
pub fn fn_005d8a70(_e: &mut Engine, this: u32) -> u32 {
    this + 0x2c
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x005d_8a70, fn_005d8a70(u32) -> u32)]
}
