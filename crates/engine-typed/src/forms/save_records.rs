//! Plugin names in the save stream and cells created after loading.
use super::{
    actor_base_data::{node_item, node_next},
    models::free,
    save_maps::temporary,
    save_writer::{position, stats_ptr, write_bytes},
    FAMILY,
};
use crate::crt::low_byte;
use crate::{ai, dispatch, scene};
use engine_core::prelude::*;

// Typed from 0085b240
pub fn write_plugins(e: &mut Engine, game: Ptr, file: Ptr) {
    let handler = Ptr::new(e.global(0x011c_3f2c));
    let count = low_byte(
        typed_call!(
            ai::FAMILY,
            0x0051_f550,
            ai::fields::middle_high_process_get_head_node(e, handler)
        )
        .addr(),
    );
    let start = if stats_ptr(e, game).is_null() {
        0
    } else {
        position(e, file)
    };
    temporary(e, 2, |e, cells| {
        e.mem.set_u8(cells.addr(), count);
        write_bytes(e, game, file, cells, 1);
        for index in 0..count {
            let plugin = typed_call!(
                FAMILY,
                0x0046_5010,
                super::component_queries::tes_data_handler_get_compiled_file(
                    e,
                    handler,
                    i32::from(index)
                )
            );
            let name = typed_call!(
                scene::FAMILY,
                0x0089_1170,
                scene::frame::member_at_20(e, plugin)
            );
            let length = low_byte(typed_call!(
                FAMILY,
                0x0044_a670,
                super::debug_string::text_length(e, name)
            ));
            e.mem.set_u8(cells.addr() + 1, length);
            write_bytes(e, game, file, cells.byte_add(1), 1);
            write_bytes(e, game, file, Ptr::new(name), u32::from(length));
        }
        let stats = stats_ptr(e, game);
        if !stats.is_null() {
            let bytes = position(e, file).wrapping_sub(start);
            typed_call!(FAMILY,0x0085_58a0,super::record_streams::save_stats_add_extra_stat(e,stats,bytes,Ptr::new(0x0108_0c8c));inline);
        }
    });
}

// Typed from 00861640
pub fn take_exterior_id(e: &mut Engine, game: Ptr, world: u32, x: i32, y: i32) -> u32 {
    let map = Ptr::new(e.mem.u32(game.addr().wrapping_add(0x10)));
    if map.is_null() {
        return 0;
    }
    let (found, list) = temporary(e, 4, |e, out| {
        let found = typed_call!(
            dispatch::FAMILY,
            0x0085_3130,
            dispatch::refs::map_lookup(e, map, world, out.cast())
        );
        (found, e.mem.u32(out.addr()))
    });
    if found == 0 {
        return 0;
    }
    let mut node = list;
    while node != 0 {
        let record = node_item(e, node);
        if record != 0
            && crate::crt::signed(e.mem.u32(record.wrapping_add(4))) == x
            && crate::crt::signed(e.mem.u32(record.wrapping_add(8))) == y
        {
            let id = e.mem.u32(record);
            temporary(e, 4, |e, cell| {
                e.mem.set_u32(cell.addr(), record);
                typed_call!(
                    ai::FAMILY,
                    0x0090_5330,
                    ai::combat_behavior::remove_list_item_by_pointer(e, Ptr::new(list), cell)
                );
            });
            free(e, record);
            return id;
        }
        node = node_next(e, node);
    }
    0
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0085_b240, write_plugins(Ptr, Ptr)),
        entry!(0x0086_1640,take_exterior_id(Ptr,u32,i32,i32)->u32),
    ]
}
