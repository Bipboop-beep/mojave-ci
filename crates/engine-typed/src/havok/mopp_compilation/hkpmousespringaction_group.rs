use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

fn assign_words(e: &mut Engine, action: u32, allocator: u32, count: i32, source: u32) {
    let flags = e.mem.u32(action + 0x5c);
    let capacity = (flags & 0x3fff_ffff) as i32;
    if capacity < count {
        if (flags as i32) >= 0 {
            let data = e.mem.u32(action + 0x54);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity as u32).wrapping_mul(4)],
            );
        }
        e.with_stack(4, |e, request| {
            e.mem.set_i32(request.addr(), count.wrapping_mul(4));
            let block = e.vcall(allocator, 0xc, &args![request]).u32();
            e.mem.set_u32(action + 0x54, block);
            let granted = e.mem.i32(request.addr());
            e.mem.set_i32(
                action + 0x5c,
                granted.wrapping_add((granted >> 31) & 3) >> 2,
            );
        });
    }
    let data = e.mem.u32(action + 0x54);
    e.mem.set_i32(action + 0x58, count);
    for index in 0..count.max(0) as u32 {
        let word = e.mem.u32(source + 4 * index);
        e.mem.set_u32(data + 4 * index, word);
    }
}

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
