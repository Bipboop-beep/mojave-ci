use crate::havok::simple_contacts::hkpsimpleshapephantom_dispatch::item_address;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d1f230
pub fn hkp_simple_shape_phantom_is_overlapping_collidable_added(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    collidable: u32,
) -> Ptr {
    let base = this.addr();
    let size = e.mem.i32(base + 0x164);
    let table = e.mem.u32(base + 0x160);
    let found = (0..size).any(|index| e.mem.u32(item_address(table, index)) == collidable);
    e.mem.set_u8(result.addr(), u8::from(found));
    result
}

// Typed from 00d1f5a0
pub fn hkp_simple_shape_phantom_remove_overlapping_collidable(
    e: &mut Engine,
    this: Ptr,
    collidable: u32,
) {
    let base = this.addr();
    if e.mem.u32(collidable) == 0 {
        return;
    }
    let table = e.mem.u32(base + 0x160);
    let mut index = e.mem.i32(base + 0x164).wrapping_sub(1);
    let mut found = false;
    while index >= 0 {
        if e.mem.u32(item_address(table, index)) == collidable {
            found = true;
            break;
        }
        index = index.wrapping_sub(1);
    }
    let flag = (collidable & 0xffff_ff00) | u32::from(found);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_9520,
        crate::havok::phantom::hkp_phantom_fire_collidable_removed(
            e,
            crate::word_as(this),
            crate::word_as(collidable),
            crate::word_as(flag)
        ); words this, collidable, flag
    );
    if !found {
        return;
    }
    let size = e.mem.u32(base + 0x164).wrapping_sub(1);
    e.mem.set_u32(base + 0x164, size);
    if size as i32 != index {
        let table = e.mem.u32(base + 0x160);
        let last = e.mem.u32(item_address(table, size as i32));
        e.mem.set_u32(item_address(table, index), last);
    }
    e.mem.set_u8(base + 0x16c, 1);
}

// Typed from 00d1f690
pub fn hkp_simple_shape_phantom_add_overlapping_collidable(
    e: &mut Engine,
    this: Ptr,
    collidable: u32,
) {
    let base = this.addr();
    if e.mem.u32(collidable) == 0 {
        return;
    }
    if engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_94c0, crate::havok::phantom::hkp_phantom_fire_collidable_added(e,crate::word_as(this),crate::word_as(collidable)); registers this, collidable)
        .u32()
        != 0
    {
        return;
    }
    let array = base + 0x160;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), collidable);
    e.mem.set_u8(base + 0x16c, 1);
}
