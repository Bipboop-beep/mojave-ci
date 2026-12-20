//! Ownership and removal rules for the save game's change and reference maps.
use super::actor_base_data::{node_item, node_next};
use super::{
    components, methods, models::free, operations, record_streams, shared_queries, FAMILY,
};
use crate::{ai, draw, pathing, scene};
use engine_core::{prelude::*, typed::leaf};

/// The translation allocates these cells on the guest heap. Their addresses are visible to callees.
pub(super) fn temporary<R>(
    e: &mut Engine,
    size: u32,
    work: impl FnOnce(&mut Engine, Ptr) -> R,
) -> R {
    let block = e.mem.alloc(size);
    let result = work(e, Ptr::new(block));
    e.mem.free(block);
    result
}

fn unavailable(e: &mut Engine) -> bool {
    let game: u32 = e.global(0x011d_e45c);
    typed_call!(
        draw::FAMILY,
        0x0047_c850,
        draw::shapes::answers_false(e, game)
    )
}

fn delete_change(e: &mut Engine, change: Ptr) {
    typed_call!(
        FAMILY,
        0x0085_4fe0,
        components::tessaveloadgame_destruct_2(e, change, 1)
    );
}

fn remove_change(e: &mut Engine, map: Ptr, key: u32, change: Ptr) {
    typed_call!(
        ai::FAMILY,
        0x0040_5430,
        ai::combat_threat_map::remove_at(e, map, key)
    );
    delete_change(e, change);
}

// Typed from 00855150
pub fn clear_flags(e: &mut Engine, map: Ptr, form: Ptr, flags: u32) -> bool {
    if unavailable(e) {
        return false;
    }
    let change = typed_call!(
        FAMILY,
        0x0085_5130,
        operations::change_data_query(e, map, form)
    );
    if change.is_null() {
        return false;
    }
    typed_call!(
        FAMILY,
        0x0085_4e70,
        methods::tessaveloadgame_remove_flags(e, change, flags)
    );
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, change)) == 0 {
        let key = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
        remove_change(e, map, key, change);
    }
    true
}

// Typed from 00855220
pub fn remove_by_key(e: &mut Engine, map: Ptr, key: u32, force: u8) -> bool {
    if unavailable(e) {
        return false;
    }
    let change = typed_call!(FAMILY,0x0085_5100,record_streams::change_data_query_map_get_at(e,map,key);inline);
    if change.is_null() {
        return false;
    }
    // A prebuilt save buffer protects the entry unless removal was forced.
    if e.mem.u32(change.addr().wrapping_add(4)) == 0 || force != 0 {
        remove_change(e, map, key, change);
    }
    true
}

// The iterator writes the next position, key and value into adjacent stack slots.
pub(super) fn visit_entries(
    e: &mut Engine,
    map: Ptr,
    mut visit: impl FnMut(&mut Engine, u32, Ptr),
) {
    let cells = e.mem.alloc(12);
    let first = typed_call!(scene::FAMILY, 0x004b_9ba0, scene::maths::map_first(e, map));
    e.mem.set_u32(cells, first);
    while e.mem.u32(cells) != 0 {
        e.mem.set_u32(cells + 4, 0);
        e.mem.set_u32(cells + 8, 0);
        typed_call!(
            pathing::FAMILY,
            0x006b_7f20,
            pathing::navmesh_info_map::map_step(
                e,
                map,
                Ptr::new(cells),
                Ptr::new(cells + 4),
                Ptr::new(cells + 8)
            )
        );
        let value = Ptr::new(e.mem.u32(cells + 8));
        let key = e.mem.u32(cells + 4);
        visit(e, key, value);
    }
    e.mem.free(cells);
}

fn drain(e: &mut Engine, map: Ptr, release_value: fn(&mut Engine, Ptr)) {
    visit_entries(e, map, |e, _, value| {
        if !value.is_null() {
            release_value(e, value);
        }
    });
    typed_call!(FAMILY, 0x0043_8af0, shared_queries::clear_buckets(e, map));
}

// Typed from 00854f60
pub fn clear_changes(e: &mut Engine, map: Ptr) {
    drain(e, map, delete_change);
}

pub(super) fn delete_list(e: &mut Engine, list: Ptr) {
    typed_call!(
        scene::FAMILY,
        0x0047_0470,
        scene::containers::list_clear(e, list)
    );
    if list.is_null() {
        return;
    }
    typed_call!(
        scene::FAMILY,
        0x0047_02f0,
        scene::containers::list_delete(e, list, 1)
    );
}

// Typed from 00855310
pub fn destroy_interior(e: &mut Engine, map: Ptr) {
    e.mem.set_u32(map.addr(), 0x0108_0514);
    drain(e, map, delete_list);
    typed_call!(
        FAMILY,
        0x0086_3740,
        record_streams::tessaveloadgame_destruct_3(e, map)
    );
}

// Typed from 00855440
pub fn destroy_exterior(e: &mut Engine, map: Ptr) {
    e.mem.set_u32(map.addr(), 0x0108_0534);
    drain(e, map, |e, list| {
        // Only exterior lists own the individual reference records.
        let mut node = list.addr();
        while node != 0 {
            let record = node_item(e, node);
            if record != 0 {
                free(e, record);
            }
            node = node_next(e, node);
        }
        delete_list(e, list);
    });
    typed_call!(
        FAMILY,
        0x0086_3860,
        record_streams::tessaveloadgame_destruct_5(e, map)
    );
}

// Typed from 008555b0
pub fn destroy_buffers(e: &mut Engine, map: Ptr) {
    e.mem.set_u32(map.addr(), 0x0108_0554);
    drain(e, map, |e, buffer| free(e, buffer.addr()));
    typed_call!(
        FAMILY,
        0x0086_3960,
        record_streams::tessaveloadgame_destruct_7(e, map)
    );
}

// Typed from 00855730
pub fn destroy_stats(e: &mut Engine, stats: Ptr) {
    let map = Ptr::new(e.mem.u32(stats.addr()));
    temporary(e, 12, |e, pos| {
        let first = typed_call!(scene::FAMILY, 0x004b_9ba0, scene::maths::map_first(e, map));
        e.mem.set_u32(pos.addr(), first);
        while e.mem.u32(pos.addr()) != 0 {
            typed_call!(
                FAMILY,
                0x0086_3bc0,
                super::component_queries::tessaveloadgame_initialize_offset(
                    e,
                    map,
                    pos,
                    pos.byte_add(4),
                    pos.byte_add(8)
                )
            );
            let list = e.mem.u32(pos.addr() + 8);
            let mut node = list;
            while node != 0 {
                let header = node_item(e, node);
                node = node_next(e, node);
                if header != 0 {
                    free(e, header);
                }
            }
            if list != 0 {
                delete_list(e, Ptr::new(list));
            }
        }
    });
    let map = e.mem.u32(stats.addr());
    if map != 0 {
        e.vcall(map, 0, &args![1u32]);
    }
    let extras = stats.addr().wrapping_add(4);
    let mut node = e.mem.u32(extras);
    if node == 0 {
        return;
    }
    while node != 0 {
        let stat = node_item(e, node);
        if stat != 0 {
            let description = e.mem.u32(stat.wrapping_add(4));
            free(e, description);
            free(e, stat);
        }
        node = node_next(e, node);
    }
    let list = Ptr::new(e.mem.u32(extras));
    delete_list(e, list);
}

pub(super) fn scoped<R>(e: &mut Engine, line: u32, work: impl FnOnce(&mut Engine) -> R) -> R {
    scoped_kind(e, 0x11, line, work)
}
pub(super) fn scoped_kind<R>(
    e: &mut Engine,
    kind: u32,
    line: u32,
    work: impl FnOnce(&mut Engine) -> R,
) -> R {
    temporary(e, 4, |e, scope| {
        typed_call!(
            scene::FAMILY,
            0x0040_4eb0,
            scene::helpers::scope_enter(e, scope, kind, 1u8, 0x0108_04c8u32, line)
        );
        let result = work(e);
        typed_call!(
            scene::FAMILY,
            0x0040_4ee0,
            scene::helpers::scope_leave(e, scope)
        );
        result
    })
}

// Typed from 00855970
pub fn record_size(e: &mut Engine, stats: Ptr, header: Ptr, size: u16) {
    scoped(e, 0x276, |e| {
        temporary(e, 12, |e, copy| {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, copy));
            // The serialized header packs a 32-bit flag field at byte five.
            let flags = e.mem.u32(header.addr().wrapping_add(5));
            let id = e.mem.u32(header.addr());
            let kind = e.mem.u8(header.addr().wrapping_add(4));
            let version = e.mem.u8(header.addr().wrapping_add(9));
            e.mem.set_u32(copy.addr() + 5, flags);
            e.mem.set_u32(copy.addr(), id);
            e.mem.set_u8(copy.addr() + 4, kind);
            e.mem.set_u8(copy.addr() + 9, version);
            e.mem.set_u16(copy.addr() + 10, size);
            typed_call!(FAMILY, 0x0085_5a20, add_header(e, stats, copy));
        })
    });
}

fn header_list(e: &mut Engine, map: Ptr, kind: u8) -> u32 {
    temporary(e, 4, |e, cell| {
        if !typed_call!(
            FAMILY,
            0x0086_3b40,
            super::record_values::tessaveloadgame_get_slot(e, map, kind, cell)
        ) {
            let block = super::models::allocate(e, 8);
            let list = if block == 0 {
                0
            } else {
                typed_call!(
                    ai::FAMILY,
                    0x0096_a2d0,
                    ai::playercharacter_p4::fn_0096a2d0(e, Ptr::new(block))
                )
                .addr()
            };
            e.mem.set_u32(cell.addr(), list);
            typed_call!(
                FAMILY,
                0x0086_3a60,
                super::record_values::tessaveloadgame_initialize_slot(e, map, kind, list)
            );
        }
        e.mem.u32(cell.addr())
    })
}

// Typed from 00855a20
pub fn add_header(e: &mut Engine, stats: Ptr, header: Ptr) {
    scoped(e, 0x286, |e| {
        let block = super::models::allocate(e, 12);
        let item = if block != 0 {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, block))
        } else {
            0
        };
        super::object::copy_three_words(e, header.addr(), item);
        let kind = e.mem.u8(item.wrapping_add(4));
        let map = Ptr::new(e.mem.u32(stats.addr()));
        let list = header_list(e, map, kind);
        typed_call!(
            crate::magic::FAMILY,
            0x007a_7eb0,
            crate::magic::active_effect::bs_simple_list_active_effect_insert(
                e,
                Ptr::new(list),
                item,
                0x0085_5b60u32
            )
        );
    });
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0085_5730, destroy_stats(Ptr)),
        entry!(0x0085_5970, record_size(Ptr, Ptr, u16)),
        entry!(0x0085_5a20, add_header(Ptr, Ptr)),
        entry!(0x0085_4f60, clear_changes(Ptr)),
        entry!(0x0085_5150,clear_flags(Ptr,Ptr,u32)->bool),
        entry!(0x0085_5220,remove_by_key(Ptr,u32,u8)->bool),
        entry!(0x0085_5310, destroy_interior(Ptr)),
        entry!(0x0085_5440, destroy_exterior(Ptr)),
        entry!(0x0085_55b0, destroy_buffers(Ptr)),
    ]
}
