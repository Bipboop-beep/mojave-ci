use engine_core::prelude::*;
// Typed from 00cbf1e0
pub fn hk_memory_allocator_block_alloc_batch(
    e: &mut Engine,
    this: Ptr,
    blocks: Ptr,
    count: i32,
    bytes: u32,
) {
    let mut index = 0i32;
    if count > 0 {
        loop {
            let block = e.vcall(this.addr(), 4, &args![bytes]).u32();
            e.mem.set_u32(
                blocks.addr().wrapping_add((index as u32).wrapping_mul(4)),
                block,
            );
            index += 1;
            if index >= count {
                break;
            }
        }
    }
}

// Typed from 00cbf220
pub fn hk_memory_allocator_block_free_batch(
    e: &mut Engine,
    this: Ptr,
    blocks: Ptr,
    count: i32,
    bytes: u32,
) {
    let mut index = 0i32;
    if count > 0 {
        loop {
            let block = e
                .mem
                .u32(blocks.addr().wrapping_add((index as u32).wrapping_mul(4)));
            if block != 0 {
                e.vcall(this.addr(), 8, &args![block, bytes]);
            }
            index += 1;
            if index >= count {
                break;
            }
        }
    }
}
