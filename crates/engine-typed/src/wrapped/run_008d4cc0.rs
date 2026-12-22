use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The `float` constant -1.0 the code loads from the exe's data.
const MINUS_ONE: u32 = 0x0101_2054;

// Typed from 008d4e80
/// Forgets the character's cached armour rating and threshold.
pub fn fn_008d4e80(e: &mut Engine, this: Ptr) {
    let minus_one: f32 = e.global(MINUS_ONE);
    e.mem.set_f32(this.addr() + 0x1b8, minus_one);
    e.mem.set_f32(this.addr() + 0x1bc, minus_one);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x008d_4e80, fn_008d4e80(Ptr))]
}
