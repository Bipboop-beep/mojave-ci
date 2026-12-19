use crate::havok::collision_builders::hkpbroadphaseviewer_dispatch::allocator;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

use crate::havok::mopp_compilation::hkpmousespringaction_collection::assign_words;

// Typed from 00cbb790
pub fn hkp_mouse_spring_action_clone(
    e: &mut Engine,
    this: Ptr,
    first_array: Ptr,
    second_array: Ptr,
) -> u32 {
    let base = this.addr();
    if e.mem.u32(first_array.addr() + 4) != 1 || e.mem.u32(second_array.addr() + 4) != 0 {
        return 0;
    }
    let block_allocator = allocator(e);
    let block = e.vcall(block_allocator, 4, &args![0x60u32]).u32();
    e.mem.set_u16(block + 4, 0x60);
    let elements = e.mem.u32(first_array.addr());
    let entity = e.mem.u32(elements);
    let copy = typed_call!(
        FAMILY,
        0x00cb_b4e0,
        crate::havok::world_shapes::hkp_mouse_spring_action_hkp_mouse_spring_action(
            e,
            Ptr::new(block),
            entity
        )
    )
    .addr();
    for offset in (0..0x20).step_by(4) {
        let word = e.mem.u32(base + 0x20 + offset);
        e.mem.set_u32(copy + 0x20 + offset, word);
    }
    for offset in [0x40, 0x44, 0x48, 0x4c] {
        let bits = x87_quiet_bits(e.mem.u32(base + offset));
        e.mem.set_u32(copy + offset, bits);
    }
    let user_data = e.mem.u32(base + 0x10);
    e.mem.set_u32(copy + 0x10, user_data);
    let hit = e.mem.u32(base + 0x50);
    e.mem.set_u32(copy + 0x50, hit);
    let array_allocator = allocator(e);
    let count = e.mem.i32(base + 0x58);
    let source = e.mem.u32(base + 0x54);
    assign_words(e, copy, array_allocator, count, source);
    copy
}
