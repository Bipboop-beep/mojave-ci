use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn pool_release_blocks(e: &mut Engine, pool: u32, block_size: u32) {
    let mut index = 0;
    while index < e.mem.i32(pool + 4) {
        let data = e.mem.u32(pool);
        let block = e.mem.u32(data + 4 * index as u32);
        let allocator = memory_allocator(e);
        e.vcall(allocator, 8, &args![block, block_size]);
        index += 1;
    }
    e.mem.set_u32(pool + 4, 0);
    e.mem.set_u32(pool + POOL_HEAD, 0);
    e.mem.set_u32(pool + POOL_COUNT, 0);
}

const POOL_COUNT: u32 = 0x10;

const POOL_HEAD: u32 = 0x0c;

fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

fn pool_destroy(e: &mut Engine, pool: u32, block_size: u32) {
    let mut index = 0;
    while index < e.mem.i32(pool + 4) {
        let data = e.mem.u32(pool);
        let block = e.mem.u32(data + 4 * index as u32);
        let allocator = memory_allocator(e);
        e.vcall(allocator, 8, &args![block, block_size]);
        index += 1;
    }
    e.mem.set_u32(pool + 4, 0);
    let allocator = memory_allocator(e);
    e.mem.set_u32(pool + 4, 0);
    array_free_storage(e, allocator, pool, 4);
    e.mem.set_u32(pool + 8, 0x8000_0000);
    e.mem.set_u32(pool, 0);
}

fn array_free_storage(e: &mut Engine, allocator: u32, array: u32, element_bytes: u32) {
    let capacity = e.mem.u32(array + 8);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(element_bytes);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}

// Typed from 00e234e0
pub fn releases_the_blocks_of_a_0xa08_pool(e: &mut Engine, this: Ptr) {
    pool_release_blocks(e, this.addr(), 0xa08);
}

// Typed from 00e23860
pub fn destroys_a_0xa08_pool(e: &mut Engine, this: Ptr) {
    pool_destroy(e, this.addr(), 0xa08);
}

// Typed from 00e239c0
pub fn releases_the_blocks_of_a_0x288_pool(e: &mut Engine, this: Ptr) {
    pool_release_blocks(e, this.addr(), 0x288);
}

// Typed from 00e23a10
pub fn releases_the_blocks_of_a_0x488_pool(e: &mut Engine, this: Ptr) {
    pool_release_blocks(e, this.addr(), 0x488);
}

// Typed from 00e23c70
pub fn destroys_a_0x388_pool(e: &mut Engine, this: Ptr) {
    pool_destroy(e, this.addr(), 0x388);
}

// Typed from 00e23cf0
pub fn destroys_a_0x288_pool(e: &mut Engine, this: Ptr) {
    pool_destroy(e, this.addr(), 0x288);
}

// Typed from 00e23d70
pub fn destroys_a_0x488_pool(e: &mut Engine, this: Ptr) {
    pool_destroy(e, this.addr(), 0x488);
}
