use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The slot `00ee820a` jumps through.
const IMPORT_SLOT: u32 = 0x00fd_f398;

// Typed from 00ee820a
/// Import thunk for the slot `00fdf398` (`XInputSetState`). stdcall (the callee pops its words): the 2 stack word(s) go unchanged to the import and its result comes back. Argument count from the caller at 00a25859 (two pushes, no stack cleanup).
pub fn fn_00ee820a(e: &mut Engine, word_0: u32, word_1: Ptr) -> u32 {
    e.call(IMPORT_SLOT, &args![word_0, word_1]).u32()
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x00ee_820a, fn_00ee820a(u32, Ptr) -> u32)]
}
