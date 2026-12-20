//! BSShader: scissor state.
use engine_core::prelude::*;

const SLOT_SCISSOR_TEST: u32 = 0x011f_fce8;

// Typed from 00b984f0
pub fn enable(e: &mut Engine, enable: u8, lock: i32) {
    let index = e.mem.u32(SLOT_SCISSOR_TEST);
    let slot = 0x011f_f9d8u32.wrapping_add(index.wrapping_mul(4));
    if e.mem.u32(slot) == 0 {
        let renderer = e.mem.u32(0x011f_9508);
        let state = e.mem.u32(renderer.wrapping_add(0x8b8));
        e.vcall(state, 0x68, &args![0xaeu32, u32::from(enable), 0u32, 0u32]);
    }
    let count = e
        .mem
        .u32(slot)
        .wrapping_add(u32::from_ne_bytes(lock.to_ne_bytes()));
    e.mem.set_u32(slot, count);
}
