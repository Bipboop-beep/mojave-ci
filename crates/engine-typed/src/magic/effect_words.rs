use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};


// Typed from 0040dee0
/// Unnamed in the engine map (cdecl, one word): the word at `011c3538`,
/// `011c353c`, `011c3540`, `011c3544`, `011c3548` or `011c354c` for `index`
/// 0 to 5 (unsigned; the switch's jump table), 0 for any other.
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
    vec![
        entry!(0x0040_dee0, fn_0040dee0(u32) -> u32),
    ]
}
