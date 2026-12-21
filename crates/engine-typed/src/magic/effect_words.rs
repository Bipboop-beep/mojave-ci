use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 0040dee0
/// Unnamed in the engine map.
pub fn fn_0040dee0(e: &mut Engine, index: u32) -> u32 {
    let global = match index {
        0 => 0x011c_3538,
        1 => 0x011c_353c,
        2 => 0x011c_3540,
        3 => 0x011c_3544,
        4 => 0x011c_3548,
        5 => 0x011c_354c,
        _ => return 0,
    };
    e.mem.u32(global)
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0040_dee0, fn_0040dee0(u32) -> u32)]
}
