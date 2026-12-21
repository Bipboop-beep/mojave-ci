//! References awaiting restoration in interior cells and exterior grids.
use super::{
    actor_base_data::{node_item, node_next},
    models::free,
    record_loaders::location_id,
    save_maps::{delete_list, temporary},
    FAMILY,
};
use crate::{ai, cell_refs, dispatch, draw, game_update, scene, sky};
use engine_core::{prelude::*, typed::leaf};

fn map_key(e: &mut Engine, game: Ptr, cell: u32, interior: bool) -> (Ptr, u32) {
    let owner = if interior {
        cell
    } else {
        typed_call!(
            cell_refs::FAMILY,
            0x0054_ddd0,
            cell_refs::cell_members::world_space(e, cell)
        )
    };
    let id = location_id(e, owner);
    let offset = if interior { 8 } else { 12 };
    (Ptr::new(e.mem.u32(game.byte_add(offset).addr())), id)
}
fn restore_id(e: &mut Engine, game: Ptr, id: u32) {
    typed_call!(
        FAMILY,
        0x0085_98d0,
        super::operations::tessaveloadgame_invoke_log_error(e, game, id)
    );
}
fn restore_exterior(e: &mut Engine, game: Ptr, cell: u32, list: u32) -> bool {
    let x = typed_call!(
        game_update::FAMILY,
        0x0054_4c30,
        game_update::frame::cell_grid_x(e, cell)
    );
    let y = typed_call!(
        game_update::FAMILY,
        0x0054_4c60,
        game_update::frame::cell_grid_y(e, cell)
    );
    temporary(e, 4, |e, slot| {
        let mut loaded = false;
        let mut previous = 0;
        let mut node = list;
        while node != 0 {
            let item = node_item(e, node);
            e.mem.set_u32(slot.addr(), item);
            if item != 0 && e.mem.i32(item + 4) == x && e.mem.i32(item + 8) == y {
                let id = e.mem.u32(item);
                restore_id(e, game, id);
                loaded = true;
                if previous == 0 {
                    // Removing the head copies its successor into the same node.
                    typed_call!(
                        sky::FAMILY,
                        0x0063_f7b0,
                        sky::runs::pop_first_node(e, Ptr::new(node))
                    );
                } else {
                    typed_call!(
                        ai::FAMILY,
                        0x0090_5330,
                        ai::combat_behavior::remove_list_item_by_pointer(
                            e,
                            Ptr::new(previous),
                            slot
                        )
                    );
                    node = node_next(e, previous);
                }
                free(e, item);
            } else {
                previous = node;
                node = node_next(e, node);
            }
        }
        loaded
    })
}
// Typed from 00859690
pub fn restore_cell(e: &mut Engine, game: Ptr, cell: Ptr) -> bool {
    if !typed_call!(
        draw::FAMILY,
        0x0047_c850,
        draw::shapes::answers_false(e, game.addr())
    ) {
        return false;
    }
    let mut loaded = typed_call!(FAMILY,0x0085_8730,super::component_queries::tessaveloadgame_test_section_enter(e,game,cell);inline);
    temporary(e, 4, |e, out| {
        let interior = typed_call!(
            game_update::FAMILY,
            0x0042_5fd0,
            game_update::frame::cell_is_interior(e, cell.addr())
        );
        let (map, id) = map_key(e, game, cell.addr(), interior);
        if typed_call!(
            dispatch::FAMILY,
            0x0085_3130,
            dispatch::refs::map_lookup(e, map, id, out.cast())
        ) == 0
        {
            return loaded;
        }
        let list = e.mem.u32(out.addr());
        if interior {
            let mut node = list;
            while node != 0 {
                let id = node_item(e, node);
                if id != 0 {
                    restore_id(e, game, id);
                    loaded = true;
                }
                node = node_next(e, node);
            }
        } else {
            loaded |= restore_exterior(e, game, cell.addr(), list);
            if !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
                return loaded;
            }
        }
        let (map, id) = map_key(e, game, cell.addr(), interior);
        typed_call!(
            ai::FAMILY,
            0x0040_5430,
            ai::combat_threat_map::remove_at(e, map, id)
        );
        if interior {
            delete_list(e, Ptr::new(list));
        } else if list != 0 {
            typed_call!(
                scene::FAMILY,
                0x0047_02f0,
                scene::containers::list_delete(e, Ptr::new(list), 1)
            );
        }
        loaded
    })
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0085_9690,restore_cell(Ptr,Ptr)->bool)]
}
