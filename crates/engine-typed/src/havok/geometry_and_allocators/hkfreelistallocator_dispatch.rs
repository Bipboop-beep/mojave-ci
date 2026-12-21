use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const FREE_LIST_SIZE: u32 = 0x34;

const POOL_NEXT: u32 = 0x238;

const LARGE_BLOCK_ALLOCATOR: u32 = 0x28;

const LIST_COUNT: u32 = 0x234;

const LIST_OF_LISTS: u32 = 0x190;

const POOL_END: u32 = 0x23c;

// Typed from 00d60020
pub fn a_new_size_appends_a_list_and_a_known_size_gives_it_back(
    e: &mut Engine,
    this: Ptr,
    element_size: u32,
    alignment: u32,
    block_size: u32,
) -> u32 {
    let base = this.addr();
    let next = e.mem.u32(base + POOL_NEXT);
    if next >= e.mem.u32(base + POOL_END) {
        panic!("FalloutNV.exe executes INT3 at 00d60034: the pool of free lists is used up");
    }
    let new_list = next;
    e.mem
        .set_u32(base + POOL_NEXT, new_list.wrapping_add(FREE_LIST_SIZE));
    if new_list != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dd_7650,
            crate::havok::operations::hkfreelist_construct_2(
                e,
                crate::word_as(new_list),
                crate::word_as(element_size),
                crate::word_as(alignment),
                crate::word_as(block_size),
                crate::word_as(base + LARGE_BLOCK_ALLOCATOR)
            )
        );
    }
    let count = e.mem.u32(base + LIST_COUNT) as i32;
    let rounded = e.mem.u32(new_list + 4);
    let mut index = 0u32;
    while (index as i32) < count {
        let list = e.mem.u32(base + LIST_OF_LISTS + index * 4);
        if e.mem.u32(list + 4) == rounded {
            typed_call!(
                FAMILY,
                0x00d5_fc70,
                crate::havok::methods::hkfreelistallocator_update_free_list_clear(
                    e,
                    Ptr::new(base),
                    new_list
                )
            );
            return e.mem.u32(base + LIST_OF_LISTS + index * 4);
        }
        index += 1;
    }
    e.mem.set_u32(
        base + LIST_OF_LISTS + (count as u32).wrapping_mul(4),
        new_list,
    );
    let stored = e.mem.u32(base + LIST_COUNT);
    e.mem.set_u32(base + LIST_COUNT, stored.wrapping_add(1));
    new_list
}
