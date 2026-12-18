use super::shared::load_vec;
use super::shared::store_vec;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00e5c370
pub fn insert_shifts_the_tail_by_32_byte_elements(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    index: i32,
    remove: i32,
    items: u32,
    insert: i32,
) {
    let this = this.addr();
    let size = e.mem.i32(this.wrapping_add(4));
    let new_size = size.wrapping_sub(remove).wrapping_add(insert);
    let tail = size.wrapping_sub(index).wrapping_sub(remove);
    let capacity = (e.mem.u32(this.wrapping_add(8)) & 0x3fff_ffff) as i32;
    if capacity < new_size {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if new_size < doubled {
            doubled
        } else {
            new_size
        };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(this),
                wanted,
                0x20u32 as i32
            )
        );
    }
    let data = e.mem.u32(this);
    let source = (remove.wrapping_add(index) as u32)
        .wrapping_shl(5)
        .wrapping_add(data);
    let destination = (index.wrapping_add(insert) as u32)
        .wrapping_shl(5)
        .wrapping_add(data);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_cc70,
        crate::havok::collision_agents::hk_mem_util_mem_move(
            e,
            crate::word_as(destination),
            crate::word_as(source),
            crate::word_as((tail as u32).wrapping_shl(5))
        )
    );
    let mut cursor = (index as u32).wrapping_shl(5).wrapping_add(e.mem.u32(this));
    for element in 0..insert.max(0) as u32 {
        if cursor != 0 {
            let from = items.wrapping_add(32 * element);
            let low = load_vec(e, from);
            store_vec(e, cursor, low);
            let high = load_vec(e, from.wrapping_add(0x10));
            store_vec(e, cursor.wrapping_add(0x10), high);
        }
        cursor = cursor.wrapping_add(32);
    }
    e.mem.set_i32(this.wrapping_add(4), new_size);
}
