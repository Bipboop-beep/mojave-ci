use engine_core::prelude::*;
// Typed from 00c747d0
pub fn update_ragdoll_state(e: &mut Engine, this: u32, flag: u32) {
    let old = e.mem.u8(this + 0x222);
    let new = if e.mem.u8(this + 0x43) != 0 {
        old
    } else if e.mem.u8(this + 0x220) != 0 && flag.to_le_bytes()[0] != 0 {
        1
    } else {
        0
    };
    e.mem.set_u8(this + 0x222, new);
    if old != 0 && new == 0 {
        e.mem.set_u8(this + 0x223, 1);
    }
}
