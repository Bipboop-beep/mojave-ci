use engine_core::prelude::*;
const ACTIONS: u32 = 0x20;

const BODIES: u32 = 0x08;

const CONSTRAINTS: u32 = 0x14;

const PHANTOMS: u32 = 0x2c;

fn release_elements(e: &mut Engine, array: u32, count: i32) {
    for index in 0..count {
        let slot = e
            .mem
            .u32(array)
            .wrapping_add((index as u32).wrapping_mul(4));
        let item = e.mem.u32(slot);
        if item != 0 {
            e.call(REMOVE_REFERENCE, &args![item]);
        }
    }
}

const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

// Typed from 00d06090
pub fn physics_system_remove_all(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    let count = e.mem.i32(this + 0xc);
    release_elements(e, this + BODIES, count);
    let count = e.mem.i32(this + 0x30);
    e.mem.set_u32(this + 0xc, 0);
    release_elements(e, this + PHANTOMS, count);
    let count = e.mem.i32(this + 0x18);
    e.mem.set_u32(this + 0x30, 0);
    release_elements(e, this + CONSTRAINTS, count);
    let count = e.mem.i32(this + 0x24);
    e.mem.set_u32(this + 0x18, 0);
    release_elements(e, this + ACTIONS, count);
    e.mem.set_u32(this + 0x24, 0);
}
