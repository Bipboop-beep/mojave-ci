//! Facial animation names indexed by script commands.

use engine_core::{entry, AbiFn, Engine};

// Typed from 005dd830
pub fn expression_name(e: &mut Engine, index: i32) -> u32 {
    const EXPRESSION_NAME_TABLE: u32 = 0x0119_b41c;
    const STRIDE: u32 = 4;
    e.mem.u32(
        EXPRESSION_NAME_TABLE
            .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE)),
    )
}

// Typed from 005dd840
pub fn modifier_name(e: &mut Engine, index: i32) -> u32 {
    const MODIFIER_NAME_TABLE: u32 = 0x0119_b458;
    const STRIDE: u32 = 4;
    e.mem.u32(
        MODIFIER_NAME_TABLE
            .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE)),
    )
}

// Typed from 005dd850
pub fn phoneme_name(e: &mut Engine, index: i32) -> u32 {
    const PHONEME_NAME_TABLE: u32 = 0x0119_b4a0;
    const STRIDE: u32 = 4;
    e.mem.u32(
        PHONEME_NAME_TABLE
            .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE)),
    )
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005d_d830, expression_name(i32) -> u32),
        entry!(0x005d_d840, modifier_name(i32) -> u32),
        entry!(0x005d_d850, phoneme_name(i32) -> u32),
    ]
}
