use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const NO_STORAGE: u32 = 0x8000_0000;

const SUBPART_SIZE: u32 = 0x38;

const ZERO_VECTOR: u32 = 0x0126_7e30;

// Typed from 00dcd1b0
pub fn mode_six_frees_the_welding_array(e: &mut Engine, this: u32, mode: u32) {
    e.mem.set_u8(this + 0x4c, mode.to_le_bytes()[0]);
    if mode == 6 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity_word = e.mem.u32(this + 0x48);
        e.mem.set_u32(this + 0x44, 0);
        if (capacity_word as i32) >= 0 {
            let storage = e.mem.u32(this + 0x40);
            e.vcall(
                allocator,
                0x10,
                &args![storage, (capacity_word & 0x3fff_ffff) * 2],
            );
        }
        e.mem.set_u32(this + 0x40, 0);
        e.mem.set_u32(this + 0x48, NO_STORAGE);
        return;
    }
    let mut total = 0i32;
    if e.mem.i32(this + 0x38) > 0 {
        let mut offset = 0u32;
        let mut index = 0i32;
        loop {
            let subparts = e.mem.u32(this + 0x34);
            e.mem.set_u32(
                offset.wrapping_add(subparts).wrapping_add(0x34),
                total as u32,
            );
            let subparts = e.mem.u32(this + 0x34);
            total = total.wrapping_add(e.mem.i32(offset.wrapping_add(subparts).wrapping_add(0x1c)));
            index += 1;
            offset = offset.wrapping_add(SUBPART_SIZE);
            if index >= e.mem.i32(this + 0x38) {
                break;
            }
        }
    }
    let welding = this + 0x40;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = (e.mem.u32(welding + 8) & 0x3fff_ffff) as i32;
    if capacity < total {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(welding),
                total,
                2u32 as i32
            )
        );
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = (e.mem.u32(welding + 8) & 0x3fff_ffff) as i32;
    if capacity < total {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if total < doubled { doubled } else { total };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(welding),
                wanted,
                2u32 as i32
            )
        );
    }
    e.mem.set_u32(welding + 4, total as u32);
}

// Typed from 00dcd270
pub fn a_subpart_is_appended_with_room_made_when_full(e: &mut Engine, this: u32, subpart: u32) {
    let array = this + 0x34;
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
                SUBPART_SIZE as i32
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    let slot = data.wrapping_add(size.wrapping_mul(SUBPART_SIZE));
    if slot != 0 {
        e.mem.set_u8(slot + 0x11, 1);
        e.mem.set_u32(slot + 0x24, 0);
        e.mem.set_u32(slot + 0x2c, 0);
        e.mem.set_u32(slot + 0x30, 1);
        e.mem.set_u32(slot + 0x28, 0);
        e.mem.set_u32(slot + 0x20, 0);
        e.mem.set_u32(slot + 0x34, 0xffff_ffff);
        e.mem.set_u32(slot + 0x18, 0);
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    let slot = data.wrapping_add(size.wrapping_mul(SUBPART_SIZE));
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    for word in 0..0xe {
        let value = e.mem.u32(subpart + 4 * word);
        e.mem.set_u32(slot + 4 * word, value);
    }
    if e.mem.u32(slot + 0x20) == 0 {
        e.mem.set_u32(slot + 0x30, 1);
        e.mem.set_u32(slot + 0x28, ZERO_VECTOR);
        e.mem.set_u32(slot + 0x20, ZERO_VECTOR);
    }
}

// Typed from 00dcd410
pub fn a_material_is_read_as_a_byte_or_a_halfword(e: &mut Engine, this: u32, key: u32) -> u32 {
    let bits = e.mem.u32(this + 0x30);
    let subparts = e.mem.u32(this + 0x34);
    let subpart = key >> (0x20u32.wrapping_sub(bits) & 31);
    let element = subparts.wrapping_add(subpart.wrapping_mul(SUBPART_SIZE));
    let data = e.mem.u32(element + 0x20);
    if data == 0 {
        return 0xffff_ffff;
    }
    let triangle = (0xffff_ffffu32 >> (bits & 31)) & key;
    let at = triangle
        .wrapping_mul(e.mem.u32(element + 0x24))
        .wrapping_add(data);
    if e.mem.u8(element + 0x11) == 1 {
        u32::from(e.mem.u8(at))
    } else {
        u32::from(e.mem.u16(at))
    }
}
