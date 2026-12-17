use super::shared::release_array;
use super::shared::REMOVE_REFERENCE;

use engine_core::prelude::*;

// Typed from 00e3a360
pub fn releases_the_objects_and_the_array(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, 0x010e_00dc);
    if (e.mem.u32(base + 0x14) as i32) > 0 {
        let mut index: i32 = 0;
        loop {
            let data = e.mem.u32(base + 0x10);
            let object = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
            e.call(REMOVE_REFERENCE, &args![object]);
            index = index.wrapping_add(1);
            if index >= e.mem.u32(base + 0x14) as i32 {
                break;
            }
        }
    }
    release_array(e, base + 0x10, 4);
    e.mem.set_u32(base, 0x0102_e388);
}

// Typed from 00e3a3d0
pub fn releases_the_leading_pointers(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let count = e.mem.u32(base + 0xc) as i32;
    e.mem.set_u32(base, 0x010e_04ac);
    if count > 0 {
        let mut offset: u32 = 0;
        let mut remaining = count;
        loop {
            let data = e.mem.u32(base + 8);
            let object = e.mem.u32(data.wrapping_add(offset));
            e.call(REMOVE_REFERENCE, &args![object]);
            offset = offset.wrapping_add(0x50);
            remaining = remaining.wrapping_sub(1);
            if remaining == 0 {
                break;
            }
        }
    }
    release_array(e, base + 8, 0x50);
    e.mem.set_u32(base, 0x0102_e388);
}

// Typed from 00e3ad80
pub fn releases_everything_in_order(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, 0x010e_0654);
    if (e.mem.u32(base + 0xc) as i32) > 0 {
        let mut index: i32 = 0;
        loop {
            let data = e.mem.u32(base + 8);
            let object = e
                .mem
                .u32(data.wrapping_add((index as u32).wrapping_mul(12)) + 8);
            if object != 0 {
                e.call(REMOVE_REFERENCE, &args![object]);
            }
            index = index.wrapping_add(1);
            if index >= e.mem.u32(base + 0xc) as i32 {
                break;
            }
        }
    }
    if (e.mem.u32(base + 0x24) as i32) > 0 {
        let mut index: i32 = 0;
        loop {
            let data = e.mem.u32(base + 0x20);
            let object = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
            e.call(REMOVE_REFERENCE, &args![object]);
            index = index.wrapping_add(1);
            if index >= e.mem.u32(base + 0x24) as i32 {
                break;
            }
        }
    }
    release_array(e, base + 0x20, 4);
    release_array(e, base + 0x14, 8);
    release_array(e, base + 8, 12);
    e.mem.set_u32(base, 0x0102_e388);
}
