use crate::havok::physics_context::hkpphantom_dispatch::remove_word_at;
use engine_core::prelude::*;

// Typed from 00d07c10
pub fn remove_listener_shifts_the_rest_down(e: &mut Engine, this: Ptr, listener: u32) {
    let array = this.addr() + 0x98;
    let count = e.mem.i32(array + 4);
    let data = e.mem.u32(array);
    let mut index = -1;
    for candidate in 0..count.max(0) {
        if e.mem.u32(data + candidate as u32 * 4) == listener {
            index = candidate;
            break;
        }
    }
    remove_word_at(e, array, index);
}

// Typed from 00d07c80
pub fn hkp_phantom_remove_phantom_overlap_listener(e: &mut Engine, this: Ptr, listener: u32) {
    let array = this.addr() + 0x8c;
    let count = e.mem.i32(array + 4);
    let data = e.mem.u32(array);
    let mut index = -1;
    for candidate in 0..count.max(0) {
        if e.mem.u32(data + candidate as u32 * 4) == listener {
            index = candidate;
            break;
        }
    }
    remove_word_at(e, array, index);
}
