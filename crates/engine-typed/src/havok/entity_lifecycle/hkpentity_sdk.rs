use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ENTITY_ISLAND: u32 = 0xcc;

const DEACTIVATION_COUNTER_LIMIT: u32 = 0x0104_da48;

const ENTITY_WORLD: u32 = 0x08;

const ENTITY_EXTENDED_LISTENERS: u32 = 0x214;

fn small_array_add(e: &mut Engine, array: u32, value: u32) {
    let size = u32::from(e.mem.u16(array + 4));
    if size != 0 {
        let data = e.mem.u32(array);
        for index in 0..size {
            if e.mem.u32(data + index * 4) == 0 {
                e.mem.set_u32(data + index * 4, value);
                return;
            }
        }
    }
    if e.mem.u16(array + 4) == e.mem.u16(array + 6) & 0x3fff {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_6cb0,
            crate::havok::entity_simulation::update_offset(
                e,
                crate::word_as(array),
                crate::word_as(4u32)
            )
        );
    }
    let size = u32::from(e.mem.u16(array + 4));
    let data = e.mem.u32(array);
    e.mem.set_u32(data + size * 4, value);
    let size = e.mem.u16(array + 4);
    e.mem.set_u16(array + 4, size.wrapping_add(1));
}

fn extended_listeners(e: &mut Engine, entity: u32) -> u32 {
    if e.mem.u32(entity + ENTITY_EXTENDED_LISTENERS) == 0 {
        let allocator = router_allocator(e);
        let block = e.vcall(allocator, 4, &args![0x10u32]).u32();
        if block != 0 {
            e.mem.set_u32(block, 0);
            e.mem.set_u16(block + 4, 0);
            e.mem.set_u16(block + 6, 0x8000);
            e.mem.set_u32(block + 8, 0);
            e.mem.set_u16(block + 0xc, 0);
            e.mem.set_u16(block + 0xe, 0x8000);
        }
        e.mem.set_u32(entity + ENTITY_EXTENDED_LISTENERS, block);
    }
    e.mem.u32(entity + ENTITY_EXTENDED_LISTENERS)
}

fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

// Typed from 00c9bff0
pub fn hkp_entity_is_active(e: &mut Engine, this: Ptr, result: Ptr) -> Ptr {
    let island = e.mem.u32(this.addr() + ENTITY_ISLAND);
    let state = if island == 0 {
        0
    } else {
        (e.mem.u8(island + 0x26) >> 2) & 3
    };
    e.mem.set_u8(result.addr(), state);
    result
}

// Typed from 00c9c240
pub fn hkp_entity_deactivate(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let island = e.mem.u32(me + ENTITY_ISLAND);
    if island == 0 || (e.mem.u8(island + 0x26) >> 2) & 3 == 0 {
        return;
    }
    if e.mem.u8(island + 0x25) & 0xf != 0 {
        let world = e.mem.u32(me + ENTITY_WORLD);
        let saved = e.mem.u32(world + 0xb4);
        e.mem.set_u32(world + 0xb4, 0);
        let island = e.mem.u32(me + ENTITY_ISLAND);
        let flags = e.mem.u8(island + 0x25);
        e.mem.set_u8(island + 0x25, flags & 0xf3);
        let island = e.mem.u32(me + ENTITY_ISLAND);
        let flags = e.mem.u8(island + 0x25);
        e.mem.set_u8(island + 0x25, (flags & 0xfd) | 1);
        let island = e.mem.u32(me + ENTITY_ISLAND);
        let world = e.mem.u32(me + ENTITY_WORLD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_6e70,
            crate::havok::world_simulation::split_island_groups(
                e,
                crate::word_as(world),
                crate::word_as(island)
            )
        );
        let world = e.mem.u32(me + ENTITY_WORLD);
        e.mem.set_u32(world + 0xb4, saved);
    }
    let island = e.mem.u32(me + ENTITY_ISLAND);
    if e.mem.i32(island + 0x4c) > 0 {
        let limit = x87_quiet(e.mem.f32(DEACTIVATION_COUNTER_LIMIT));
        let mut slot = e.mem.u32(island + 0x48);
        let mut index = 0;
        loop {
            let entity = e.mem.u32(slot);
            e.mem.set_f32(entity + 0x1dc, limit);
            index += 1;
            e.mem.set_f32(entity + 0x1ec, limit);
            slot += 4;
            if index >= e.mem.i32(island + 0x4c) {
                break;
            }
        }
    }
    let world = e.mem.u32(me + ENTITY_WORLD);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_5420,
        crate::havok::world_simulation::mark_island_inactive(
            e,
            crate::word_as(world),
            crate::word_as(island)
        )
    );
}

// Typed from 00c9c540
pub fn listener_arrays_reuse_null_entries_and_grow_when_full(
    e: &mut Engine,
    this: Ptr,
    listener: u32,
) {
    small_array_add(e, this.addr() + 0x200, listener);
}

// Typed from 00c9c5b0
pub fn listener_add_makes_the_block_and_reuses_null_entries(
    e: &mut Engine,
    this: Ptr,
    listener: u32,
) {
    let block = extended_listeners(e, this.addr());
    let array = block + 8;
    let size = u32::from(e.mem.u16(block + 0xc));
    if size > 0 {
        let data = e.mem.u32(array);
        let mut index = 0u32;
        loop {
            if e.mem.u32(data + index * 4) == 0 {
                e.mem.set_u32(data + index * 4, listener);
                return;
            }
            index += 1;
            if index >= u32::from(e.mem.u16(array + 4)) {
                break;
            }
        }
    }
    let capacity = e.mem.u16(array + 6) & 0x3fff;
    if u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]) == capacity {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_6cb0,
            crate::havok::entity_simulation::update_offset(
                e,
                crate::word_as(array),
                crate::word_as(4u32)
            )
        );
    }
    let count = u32::from(e.mem.u16(array + 4));
    let data = e.mem.u32(array);
    e.mem.set_u32(data + count * 4, listener);
    e.mem.set_u16(
        array + 4,
        (u16::from_le_bytes([count.to_le_bytes()[0], count.to_le_bytes()[1]])).wrapping_add(1),
    );
}

// Typed from 00c9c670
pub fn listener_remove_writes_before_the_data_when_absent(
    e: &mut Engine,
    this: Ptr,
    listener: u32,
) {
    let block = extended_listeners(e, this.addr());
    let array = block + 8;
    let count = u32::from(e.mem.u16(block + 0xc));
    let data = e.mem.u32(array);
    for index in 0..count {
        if e.mem.u32(data + index * 4) == listener {
            e.mem.set_u32(data + index * 4, 0);
            return;
        }
    }
    e.mem.set_u32(data.wrapping_sub(4), 0);
}
