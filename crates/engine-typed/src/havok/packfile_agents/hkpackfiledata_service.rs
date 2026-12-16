use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0102_e388;

const NOT_OWNED: u32 = 0x8000_0000;

const PACKFILE_DATA_VTABLE: u32 = 0x010e_a51c;

const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

fn free_owned(e: &mut Engine, allocator: u32, data: u32, capacity_word: u32, element: u32) {
    if capacity_word & NOT_OWNED == 0 {
        let bytes = (capacity_word & CAPACITY_MASK).wrapping_mul(element);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}

fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

const CAPACITY_MASK: u32 = 0x3fff_ffff;

// Typed from 00e057c0
pub fn hkp_packfile_data_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, PACKFILE_DATA_VTABLE);
    typed_call!(
        FAMILY,
        0x00e0_5370,
        crate::havok::packfile_agents::hkpackfiledata_dispatch::hkp_packfile_data_call_destructors(
            e, this
        )
    );
    let mut index = 0u32;
    if e.mem.i32(base + 0x38) > 0 {
        loop {
            let array = e.mem.u32(base + 0x34);
            let pointer = e.mem.u32(array.wrapping_add(index.wrapping_mul(4)));
            let allocator = router_allocator(e);
            typed_call!(
                FAMILY,
                0x00c8_56c0,
                crate::havok::world_shapes::hk_memory_router_easy_free(e, allocator, pointer)
            );
            index += 1;
            if index as i32 >= e.mem.i32(base + 0x38) {
                break;
            }
        }
    }
    let mut index = 0u32;
    let mut offset = 0u32;
    if e.mem.i32(base + 0x44) > 0 {
        loop {
            let chunks = e.mem.u32(base + 0x40);
            let size = e.mem.u32(chunks.wrapping_add(offset) + 4);
            let pointer = e.mem.u32(chunks.wrapping_add(offset));
            let allocator = router_allocator(e);
            e.vcall(allocator, 8, &args![pointer, size]);
            index += 1;
            offset = offset.wrapping_add(0xc);
            if index as i32 >= e.mem.i32(base + 0x44) {
                break;
            }
        }
    }
    let name = e.mem.u32(base + 0xc);
    let allocator = router_allocator(e);
    typed_call!(
        FAMILY,
        0x00c8_56c0,
        crate::havok::world_shapes::hk_memory_router_easy_free(e, allocator, name)
    );
    // Imports, exports, chunks and pointers: data, size and capacity word fields and the
    // element size.
    for (data, size, capacity, element) in [
        (0x58, 0x5c, 0x60, 8),
        (0x4c, 0x50, 0x54, 8),
        (0x40, 0x44, 0x48, 12),
        (0x34, 0x38, 0x3c, 4),
    ] {
        let allocator = router_allocator(e);
        let capacity_word = e.mem.u32(base + capacity);
        e.mem.set_u32(base + size, 0);
        let array = e.mem.u32(base + data);
        free_owned(e, allocator, array, capacity_word, element);
        e.mem.set_u32(base + data, 0);
        e.mem.set_u32(base + capacity, NOT_OWNED);
    }
    let referenced = e.mem.u32(base + 0x2c);
    if referenced != 0 {
        e.call(REMOVE_REFERENCE, &args![referenced]);
    }
    e.mem.set_u32(base + 0x2c, 0);
    typed_call!(
        FAMILY,
        0x00d8_77d0,
        crate::havok::components::hk_cached_hash_map_dtor(e, Ptr::new(base + 0x1c))
    );
    let allocator = router_allocator(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1a90,
        crate::havok::operations::hk_map_base_u32_clear_and_deallocate(
            e,
            crate::word_as(base + 0x10),
            crate::word_as(allocator)
        )
    );
    engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words base + 0x10);
    e.mem.set_u32(base, BASE_VTABLE);
}
