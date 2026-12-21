use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};


// Typed from 008d9360
/// `HighProcess::AttackCallback` (Xbox PDB name from the map): adds its argument to the signed
/// 16-bit counter `sShotsFired` at +0x2c0 (sign-extended read, low half stored back).
pub fn high_process_attack_callback(e: &mut Engine, this: Ptr, count: i32) {
    let fired = e.mem.u16(this.addr() + 0x2c0) as i16 as i32;
    e.mem
        .set_u16(this.addr() + 0x2c0, fired.wrapping_add(count) as u16);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x008d_9360, high_process_attack_callback(Ptr, i32)),
    ]
}
