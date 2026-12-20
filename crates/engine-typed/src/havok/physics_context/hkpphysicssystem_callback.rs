use engine_core::prelude::*;
const BODIES: u32 = 0x08;

fn array_remove(e: &mut Engine, array: u32, index: i32) {
    let item = element(e, array, index);
    e.call(REMOVE_REFERENCE, &args![item]);
    let last = e.mem.i32(array + 4).wrapping_sub(1);
    e.mem.set_i32(array + 4, last);
    if last != index {
        let data = e.mem.u32(array);
        let moved = e.mem.u32(data.wrapping_add((last as u32).wrapping_mul(4)));
        e.mem
            .set_u32(data.wrapping_add((index as u32).wrapping_mul(4)), moved);
    }
}

const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

pub(in crate::havok) fn element(e: &Engine, array: u32, index: i32) -> u32 {
    let data = e.mem.u32(array);
    e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)))
}

const CONSTRAINTS: u32 = 0x14;

const ACTIONS: u32 = 0x20;

// Typed from 00d06130
pub fn physics_system_remove_rigid_body(e: &mut Engine, this: Ptr, index: i32) {
    array_remove(e, this.addr() + BODIES, index);
}

// Typed from 00d061b0
pub fn physics_system_remove_constraint(e: &mut Engine, this: Ptr, index: i32) {
    array_remove(e, this.addr() + CONSTRAINTS, index);
}

// Typed from 00d061f0
pub fn physics_system_remove_action(e: &mut Engine, this: Ptr, index: i32) {
    array_remove(e, this.addr() + ACTIONS, index);
}
