use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00cd2a50
pub fn hkp_world_object_remove_property(e: &mut Engine, this: Ptr, out: Ptr, key: u32) {
    let me = this.addr();
    let count = e.mem.i32(me + 0x7c);
    if count > 0 {
        let array = e.mem.u32(me + 0x78);
        let mut index = 0i32;
        let mut element = array;
        loop {
            if e.mem.u32(element) == key {
                let offset = (index as u32) << 4;
                let first_value = e.mem.u32(array.wrapping_add(offset) + 8);
                let second_value = e.mem.u32(array.wrapping_add(offset) + 0xc);
                let new_count = e.mem.u32(me + 0x7c).wrapping_sub(1);
                e.mem.set_u32(me + 0x7c, new_count);
                let bytes = new_count.wrapping_sub(index as u32) << 4;
                let base = e.mem.u32(me + 0x78);
                let mut target = offset.wrapping_add(base);
                if (bytes as i32) > 0 {
                    let mut left = (bytes.wrapping_sub(1) >> 3) + 1;
                    while left != 0 {
                        let low = e.mem.u32(target + 0x10);
                        e.mem.set_u32(target, low);
                        let high = e.mem.u32(target + 0x14);
                        e.mem.set_u32(target + 4, high);
                        target += 8;
                        left -= 1;
                    }
                }
                e.mem.set_u32(out.addr(), first_value);
                e.mem.set_u32(out.addr() + 4, second_value);
                return;
            }
            index += 1;
            element += 0x10;
            if index >= count {
                break;
            }
        }
    }
    e.mem.set_u32(out.addr(), 0);
    e.mem.set_u32(out.addr() + 4, 0);
}

// Typed from 00cd2be0
pub fn hkp_world_object_add_property(e: &mut Engine, this: Ptr, key: u32, first: u32, second: u32) {
    let me = this.addr();
    let count = e.mem.i32(me + 0x7c);
    if count > 0 {
        let mut element = e.mem.u32(me + 0x78);
        let mut index = 0i32;
        loop {
            if e.mem.u32(element) == key {
                return;
            }
            index += 1;
            element += 0x10;
            if index >= count {
                break;
            }
        }
    }
    let array = me + 0x78;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                0x10u32 as i32
            )
        );
    }
    let used = e.mem.u32(array + 4);
    let entry = (used << 4).wrapping_add(e.mem.u32(array));
    e.mem.set_u32(array + 4, used + 1);
    e.mem.set_u32(entry + 8, first);
    e.mem.set_u32(entry + 0xc, second);
    e.mem.set_u32(entry, key);
}
