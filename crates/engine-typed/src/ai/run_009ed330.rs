use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 009ed350
/// Unnamed in the engine map (`thiscall`, `RET 4`): copies the `BackUpPackage`'s point at
/// `+0x80` (three words) to `out` and returns `out`.
pub fn fn_009ed350(e: &mut Engine, this: Ptr, out: u32) -> u32 {
    let words = e.mem.bytes(this.addr() + 0x80, 0xc);
    e.mem.write(out, &words);
    out
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x009e_d350, fn_009ed350(Ptr, u32) -> u32)]
}
