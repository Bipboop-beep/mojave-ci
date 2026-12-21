use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

use crate::havok::convex_hulls::array_push_word;

fn pool_new_block(
    e: &mut Engine,
    pool: u32,
    size: u32,
    last_item: u32,
    stride: u32,
    head_offset: u32,
    count_offset: u32,
) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![size]).u32();
    let mut previous = 0;
    let mut at = block.wrapping_add(last_item);
    let mut head = 0;
    for _ in 0..32 {
        e.mem.set_u32(at, previous);
        head = at;
        previous = at;
        at = at.wrapping_sub(stride);
    }
    e.mem.set_u32(block + count_offset, 0);
    e.mem.set_u32(block + head_offset, head);
    array_push_word(e, pool, block);
    let count = e.mem.i32(pool + 4);
    if count > 1 {
        let data = e.mem.u32(pool);
        let last = e.mem.u32(data.wrapping_add(4 * (count - 1) as u32));
        let first = e.mem.u32(data);
        e.mem.set_u32(data, last);
        let count = e.mem.i32(pool + 4);
        let data = e.mem.u32(pool);
        e.mem
            .set_u32(data.wrapping_add(4 * (count - 1) as u32), first);
    }
    block
}

// Typed from 00d7c2a0
pub fn hk_geometry_processing_pool_allocator_vertex_allocate_new_pool(
    e: &mut Engine,
    this: Ptr,
) -> u32 {
    pool_new_block(e, this.addr(), 0x808, 0x7c0, 0x40, 0x800, 0x804)
}

// Typed from 00d7c340
pub fn hk_geometry_processing_pool_allocator_triangle_allocate_new_pool(
    e: &mut Engine,
    this: Ptr,
) -> u32 {
    pool_new_block(e, this.addr(), 0x908, 0x8b8, 0x48, 0x900, 0x904)
}
