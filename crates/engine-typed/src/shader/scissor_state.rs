//! BSShader: scissor state.
use engine_core::prelude::*;

const SLOT_SCISSOR_TEST_011FFCE8: u32 = 0x011f_fce8;

// Typed from 00b984f0
pub fn enable(e: &mut Engine, enable: u8, lock: i32) {
    use crate::units::bsshader::bsrenderstate_xenon::{add_lock, lock_slot, send_unless_locked};
    let slot = lock_slot(e, SLOT_SCISSOR_TEST_011FFCE8);
    send_unless_locked(e, slot, 0xae, |_| u32::from(enable));
    add_lock(e, slot, lock);
}
