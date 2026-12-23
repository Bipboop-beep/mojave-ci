use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The value-name tables `fn_009aa1b0` indexes (one word per value).
const MOVE_TEXTS: u32 = 0x011a_5700;
const WEAPON_TEXTS: u32 = 0x0118_a8a8;
const LAST_VALUE_TEXTS: u32 = 0x011a_5768;
/// `"True"` (`0x0108e9c4`) and `"False"` (`0x0108e9bc`).
const TEXT_TRUE: u32 = 0x0108_e9c4;
const TEXT_FALSE: u32 = 0x0108_e9bc;

// Typed from 009aa1b0
/// Unnamed in the engine map: the name of `value` for a state of `kind`.
pub fn fn_009aa1b0(e: &mut Engine, kind: u32, value: u32) -> u32 {
    let table = match kind.wrapping_sub(1) {
        0 | 1 | 12 => Some(MOVE_TEXTS),
        9..=11 => Some(WEAPON_TEXTS),
        17 => Some(LAST_VALUE_TEXTS),
        _ => None,
    };
    match table {
        Some(table) => e.mem.u32(value.wrapping_mul(4).wrapping_add(table)),
        None if value != 0 => TEXT_TRUE,
        None => TEXT_FALSE,
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x009a_a1b0, fn_009aa1b0(u32, u32) -> u32)]
}
