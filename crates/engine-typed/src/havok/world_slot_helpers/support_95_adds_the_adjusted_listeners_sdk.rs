use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d67bf0
pub fn calls_slot_4_per_world_and_stops_when_the_container_goes(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    let mut container = e.mem.u32(at.wrapping_add(0x1c));
    let mut index = 0i32;
    while container != 0 && index < e.mem.i32(container.wrapping_add(0x70)) {
        let worlds = e.mem.u32(container.wrapping_add(0x6c));
        let world = e
            .mem
            .u32(worlds.wrapping_add((index as u32).wrapping_mul(4)));
        e.vcall(at.wrapping_add(0x18), 4, &args![world]);
        container = e.mem.u32(at.wrapping_add(0x1c));
        index = index.wrapping_add(1);
    }
}

// Typed from 00d67c30
pub fn counts_known_entities_and_registers_new_ones(e: &mut Engine, this: Ptr, event: Ptr) {
    let at = this.addr();
    if e.mem.i32(event.addr().wrapping_add(0x10)) > 0 {
        return;
    }
    let map = at.wrapping_add(0xc);
    let mut cursor = event.addr().wrapping_add(4);
    for _ in 0..2 {
        let key = e.mem.u32(cursor);
        let index = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_18f0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_find_key(e,crate::word_as(map),crate::word_as(key)); registers map, key).i32();
        if index > e.mem.i32(at.wrapping_add(0x14)) {
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router.wrapping_add(0x10));
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_1870,
                crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(
                    e,
                    crate::word_as(map),
                    crate::word_as(allocator),
                    crate::word_as(key),
                    crate::word_as(0x0100_0001u32)
                )
            );
            let listener = if at.wrapping_sub(0x28) != 0 {
                at.wrapping_add(8)
            } else {
                0
            };
            typed_call!(
                FAMILY,
                0x00c9_c5b0,
                crate::havok::entity_lifecycle::hkpentity_sdk::listener_add_makes_the_block_and_reuses_null_entries(
                    e,
                    Ptr::new(key),
                    listener
                )
            );
        } else {
            let data = e.mem.u32(map);
            let slot = data
                .wrapping_add((index as u32).wrapping_mul(8))
                .wrapping_add(4);
            let word = e.mem.u32(slot);
            let high = (word >> 0x18).wrapping_add(1).min(0xff);
            let low = (word & 0x00ff_ffff).wrapping_add(1).min(0x00ff_ffff);
            e.mem.set_u32(slot, (high << 0x18) | low);
        }
        cursor = cursor.wrapping_add(4);
    }
}
