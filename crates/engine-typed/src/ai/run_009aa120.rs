use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The value-name tables `fn_009aa1b0` indexes (one word per value).
const VALUE_NAMES_011A5700: u32 = 0x011a_5700;
const VALUE_NAMES_0118A8A8: u32 = 0x0118_a8a8;
const VALUE_NAMES_011A5768: u32 = 0x011a_5768;
/// `"True"` (`0x0108e9c4`) and `"False"` (`0x0108e9bc`).
const TEXT_TRUE: u32 = 0x0108_e9c4;
const TEXT_FALSE: u32 = 0x0108_e9bc;

// Typed from 009aa1b0
/// Unnamed in the engine map (`cdecl`, two words): the name of `value` for a state of
/// `kind`. The compiler's switch on `kind - 1` (byte map `009aa230`, `0 0 3 3 3 3 3 3 3 1
/// 1 1 0 3 3 3 3 2`, unsigned): kinds 1, 2 and 13 read the table at `0x011a5700`, kinds
/// 10 to 12 the one at `0x0118a8a8`, kind 18 the one at `0x011a5768` (no bounds check);
/// every other kind gives `"True"` for a non-zero value and `"False"` for 0.
pub fn fn_009aa1b0(e: &mut Engine, kind: u32, value: u32) -> u32 {
    let table = match kind.wrapping_sub(1) {
        0 | 1 | 12 => Some(VALUE_NAMES_011A5700),
        9..=11 => Some(VALUE_NAMES_0118A8A8),
        17 => Some(VALUE_NAMES_011A5768),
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
