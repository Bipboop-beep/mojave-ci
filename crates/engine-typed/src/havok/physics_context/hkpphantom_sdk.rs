use engine_core::prelude::*;
fn remove_word_at(e: &mut Engine, array: u32, index: i32) {
    let size = e.mem.i32(array + 4).wrapping_sub(1);
    e.mem.set_i32(array + 4, size);
    let bytes = size.wrapping_sub(index).wrapping_mul(4);
    let mut slot = e
        .mem
        .u32(array)
        .wrapping_add((index as u32).wrapping_mul(4));
    if bytes > 0 {
        let words = ((bytes - 1) as u32 >> 2) + 1;
        for _ in 0..words {
            let next = e.mem.u32(slot.wrapping_add(4));
            e.mem.set_u32(slot, next);
            slot = slot.wrapping_add(4);
        }
    }
}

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
