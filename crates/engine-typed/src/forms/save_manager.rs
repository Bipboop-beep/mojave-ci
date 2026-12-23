//! Lifetime of the save/load manager and its owned maps and lists.
use super::{
    actor_base_data::node_item,
    component_queries,
    inventory_stacks::delete_object,
    lifecycle,
    models::{allocate, free},
    operations,
    tesform::list_node_empty,
    FAMILY,
};
use crate::{ai, crt, dispatch, scene};
use engine_core::prelude::*;

const MOVED: u32 = 0x24;
const CREATED: u32 = 0x2c;
const DEFERRED_DELETE: u32 = 0x34;
const DEFERRED_PACKAGE: u32 = 0x3c;
const QUEUED: u32 = 0x68;
const SAVES: u32 = 0x70;
const NUMERIC_IDS: u32 = 0x78;
const WORLD_IDS: u32 = 0x7c;
const RECENT: u32 = 0x1c4;
const BUFFER_MAPS: [u32; 4] = [0x58, 0x5c, 0x60, 0x64];

fn init_list(e: &mut Engine, list: Ptr) {
    typed_call!(
        ai::FAMILY,
        0x0096_a2d0,
        ai::playercharacter_p4::fn_0096a2d0(e, list)
    );
}

fn init_ids(e: &mut Engine, field: u32, capacity: u32, growth: u32) {
    let block = allocate(e, 0x18);
    let array = if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(
            FAMILY,
            0x0086_35a0,
            operations::tessaveloadgame_construct_6(e, Ptr::new(block), capacity, growth)
        )
    };
    e.mem.set_u32(field, array.addr());
    // The original seeds index zero even when allocation failed.
    e.with_stack(4, |e, zero| {
        e.mem.set_u32(zero.addr(), 0);
        let array = Ptr::new(e.mem.u32(field));
        typed_call!(
            dispatch::FAMILY,
            0x0086_4240,
            dispatch::operations::set_at_grow_query_array_set_at(e, array, 0u32, zero)
        );
    });
}

fn init_maps(e: &mut Engine, game: u32) {
    for offset in [0, 8, 12, 16, 0x58, 0x5c, 0x60, 0x64] {
        let block = Ptr::new(allocate(e, 16));
        let map = if block.is_null() {
            Ptr::NULL
        } else {
            match offset {
                0 => typed_call!(
                    FAMILY,
                    0x0085_4ea0,
                    lifecycle::changes_map_construct(e, block)
                ),
                8 => typed_call!(
                    FAMILY,
                    0x0085_52b0,
                    lifecycle::tessaveloadgame_construct(e, block)
                ),
                12 | 16 => typed_call!(
                    FAMILY,
                    0x0085_53e0,
                    lifecycle::tessaveloadgame_construct_2(e, block)
                ),
                _ => typed_call!(
                    FAMILY,
                    0x0085_5550,
                    lifecycle::tessaveloadgame_construct_3(e, block)
                ),
            }
        };
        e.mem.set_u32(game + offset, map.addr());
    }
}

// Typed from 00856380
pub fn construct(e: &mut Engine, game: Ptr) -> Ptr {
    let base = game.addr();
    for offset in [4, 8, 12, 0x14, 0x18] {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_u8(base + 0x1c, 0);
    e.mem.set_u32(base + 0x20, 0);
    for offset in [MOVED, CREATED, DEFERRED_DELETE, DEFERRED_PACKAGE] {
        init_list(e, game.byte_add(offset));
    }
    for offset in [0x44, 0x50, 0x54] {
        e.mem.set_u32(base + offset, 0);
    }
    init_list(e, game.byte_add(QUEUED));
    e.mem.set_u32(base + SAVES, 0);
    e.mem.set_u8(base + 0x74, 0);
    e.mem.set_u8(base + 0x75, 0);
    e.mem.set_u8(base + 0x81, 1);
    for offset in [0x84, 0x88, 0x8c, 0x90, 0x94, 0xa8] {
        e.mem.set_u32(base + offset, 0);
    }
    for offset in 0xac..0xb0 {
        e.mem.set_u8(base + offset, 0);
    }
    e.mem.set_u32(base + 0xb0, 0);
    e.mem.set_u32(base + RECENT, 0);
    e.with_stack(4, |e, guard| {
        typed_call!(
            scene::FAMILY,
            0x0040_4eb0,
            scene::helpers::scope_enter(e, guard, 0x11u32, 1u8, 0x0108_04c8u32, 0x35fu32)
        );
        e.set_global(0x011d_e45c, base);
        init_maps(e, base);
        init_ids(e, base + NUMERIC_IDS, 100, 50);
        init_ids(e, base + WORLD_IDS, 5, 1);
        typed_call!(
            crt::FAMILY,
            0x0040_3d30,
            crt::mem::memset_wrapper(e, game.byte_add(0x98), 0i32, 16u32)
        );
        typed_call!(
            FAMILY,
            0x0086_20f0,
            lifecycle::tessaveloadgame_initialize_m_c_major_version(e, game)
        );
        typed_call!(
            FAMILY,
            0x0085_6850,
            lifecycle::set_m_c_minor_version(e, game)
        );
        typed_call!(
            scene::FAMILY,
            0x0040_4ee0,
            scene::helpers::scope_leave(e, guard)
        );
    });
    game
}

fn clear_saves(e: &mut Engine, field: u32) {
    if e.mem.u32(field) == 0 {
        return;
    }
    while !list_node_empty(e, e.mem.u32(field)) {
        let item = node_item(e, e.mem.u32(field));
        let removed = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), item);
            let list = Ptr::new(e.mem.u32(field));
            typed_call!(
                ai::FAMILY,
                0x0090_5330,
                ai::combat_behavior::remove_list_item_by_pointer(e, list, slot)
            );
            e.mem.u32(slot.addr())
        });
        delete_object(e, removed);
    }
    let list = Ptr::new(e.mem.u32(field));
    if !list.is_null() {
        typed_call!(
            scene::FAMILY,
            0x0047_02f0,
            scene::containers::list_delete(e, list, 1u32)
        );
    }
}

// Typed from 00856870
pub fn destroy(e: &mut Engine, game: Ptr) {
    let base = game.addr();
    for offset in [0, 8, 12, 16] {
        let map = e.mem.u32(base + offset);
        delete_object(e, map);
    }
    let indices = e.mem.u32(base + 0x50);
    if indices != 0 {
        free(e, indices);
    }
    for offset in BUFFER_MAPS {
        let map = e.mem.u32(base + offset);
        delete_object(e, map);
    }
    for offset in [NUMERIC_IDS, WORLD_IDS] {
        let array = Ptr::new(e.mem.u32(base + offset));
        if !array.is_null() {
            typed_call!(
                FAMILY,
                0x0086_3db0,
                component_queries::tessaveloadgame_release(e, array)
            );
            let remaining = e.mem.u32(base + offset);
            delete_object(e, remaining);
        }
    }
    let recent = e.mem.u32(base + RECENT);
    if recent != 0 {
        free(e, recent);
    }
    clear_saves(e, base + SAVES);
    for offset in [MOVED, CREATED] {
        typed_call!(
            scene::FAMILY,
            0x0047_0470,
            scene::containers::list_clear(e, game.byte_add(offset))
        );
    }
    for offset in [QUEUED, DEFERRED_PACKAGE, DEFERRED_DELETE, CREATED, MOVED] {
        typed_call!(
            scene::FAMILY,
            0x0046_ffb0,
            scene::containers::list_destruct(e, game.byte_add(offset))
        );
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0085_6380,construct(Ptr)->Ptr),
        entry!(0x0085_6870, destroy(Ptr)),
    ]
}
