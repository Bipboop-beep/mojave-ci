//! BSShader: shader flags.
use engine_core::prelude::*;

// Typed from 00b5aa00
pub fn pack(e: &mut Engine, this: Ptr) -> u32 {
    let mut bits = u32::from(e.mem.u8(this.addr().wrapping_add(0xe9)) == 0);
    for offset in [0xe8u32, 0xe7, 0xe6] {
        bits = bits.wrapping_add(bits) | u32::from(e.mem.u8(this.addr().wrapping_add(offset)) == 0);
    }
    bits
}
