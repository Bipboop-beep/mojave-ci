//! Serialization of the global and final sections of a save file.
use super::record_loaders::location_id;
use super::save_maps::temporary;
use super::{components, models, operations, record_streams, save_maps::scoped, FAMILY};
use crate::crt::low_word;
use crate::{ai, ai_queries, cell_refs, dispatch, game_update, interface, multibound, save, sky};
use engine_core::{prelude::*, typed::leaf};
const PROCESS_LISTS: u32 = 0x011e_0e80;

// Typed from 00858600
pub fn create_buffer(e: &mut Engine, game: Ptr, size: u32) -> Ptr {
    scoped(e, 0x103a, |e| {
        let block = models::allocate(e, size);
        let field = game.addr().wrapping_add(0x14);
        e.mem.set_u32(field, block);
        if block == 0 {
            typed_call!(leaf::FAMILY,0x0040_fbe0,leaf::nothing(e);words 0x0108_0750u32);
        }
        Ptr::new(e.mem.u32(field))
    })
}

fn write(e: &mut Engine, game: Ptr, file: Ptr, bytes: &[u8]) {
    let size = low_word(bytes.len() as u64);
    temporary(e, size, |e, cell| {
        e.mem.write(cell.addr(), bytes);
        typed_call!(
            FAMILY,
            0x0085_7b50,
            components::tessaveloadgame_update_file_write(e, game, file, cell, size)
        );
    });
}
fn track(e: &mut Engine, game: Ptr, size: u32, label: u32) {
    let stats = Ptr::new(e.mem.u32(game.addr().wrapping_add(0x44)));
    if !stats.is_null() {
        typed_call!(FAMILY,0x0085_58a0,record_streams::save_stats_add_extra_stat(e,stats,size,Ptr::new(label));inline);
    }
}
pub(super) fn buffered(
    e: &mut Engine,
    game: Ptr,
    file: Ptr,
    size: u32,
    write_payload: impl FnOnce(&mut Engine),
) {
    let buffer = typed_call!(FAMILY, 0x0085_8600, create_buffer(e, game, size));
    write_payload(e);
    typed_call!(
        FAMILY,
        0x0085_86a0,
        operations::tes_save_load_game_write_file(e, game, file, buffer, size)
    );
    typed_call!(
        FAMILY,
        0x0085_8700,
        components::tessaveloadgame_clear(e, game, buffer)
    );
}
fn section(
    e: &mut Engine,
    game: Ptr,
    file: Ptr,
    size: u16,
    label: u32,
    write_payload: impl FnOnce(&mut Engine),
) {
    write(e, game, file, &size.to_le_bytes());
    if size != 0 {
        track(e, game, u32::from(size), label);
        buffered(e, game, file, u32::from(size), write_payload);
    }
}

// Typed from 00858570
pub fn save_effects(e: &mut Engine, game: Ptr, file: Ptr) {
    let size = typed_call!(
        ai::FAMILY,
        0x0097_55b0,
        ai::process_lists::fn_009755b0(e, Ptr::new(PROCESS_LISTS))
    );
    // Unlike the global sections the final section has a full 32-bit length.
    write(e, game, file, &size.to_le_bytes());
    if size != 0 {
        track(e, game, size, 0x0108_073c);
        buffered(e, game, file, size, |e| {
            typed_call!(
                ai::FAMILY,
                0x0097_56c0,
                ai::process_lists::processlists_save_temp_effects_list(e, Ptr::new(PROCESS_LISTS))
            );
        });
    }
}

// Typed from 00858480
pub fn save_variables(e: &mut Engine, game: Ptr, file: Ptr) {
    let handler: u32 = e.global(0x011c_3f2c);
    let mut node = typed_call!(
        FAMILY,
        0x0046_1190,
        super::unplaced_members::member_e8(e, handler)
    );
    let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(node))
    ))
    .u16();
    let size = u32::from(count.wrapping_mul(8).wrapping_add(2));
    buffered(e, game, file, size, |e| {
        temporary(e, 8, |e, cell| {
            e.mem.set_u16(cell.addr(), count);
            typed_call!(
                FAMILY,
                0x0085_79b0,
                operations::tessaveloadgame_invoke_memcpy(e, game, cell, 2u32)
            );
            while node != 0 {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let variable = e.mem.u32(slot);
                if variable != 0 {
                    let id = location_id(e, variable);
                    let value = engine_core::typed_call!(crate::multibound::FAMILY, 0x0052_6ac0, crate::multibound::bsmultiboundcapsule::fn_00526ac0(e, crate::word_as(variable)); registers variable).f32();
                    e.mem.set_u32(cell.addr(), id);
                    typed_call!(FAMILY,0x0085_7a10,record_streams::tes_save_load_game_save_numeric_id(e,game,cell,4u32);inline);
                    e.mem.set_f32(cell.addr() + 4, value);
                    typed_call!(
                        FAMILY,
                        0x0085_79b0,
                        operations::tessaveloadgame_invoke_memcpy(e, game, cell.byte_add(4), 4u32)
                    );
                }
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
        })
    });
    track(e, game, size, 0x0107_f540);
}
fn player_location(e: &mut Engine, game: Ptr, file: Ptr) {
    let player: u32 = e.global(0x011d_ea3c);
    let world = typed_call!(
        cell_refs::FAMILY,
        0x0057_5d70,
        cell_refs::reference_streams::tes_object_refr_get_world_space(e, Ptr::new(player))
    );
    let parent = typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, player)
    );
    let location = if world != 0 {
        location_id(e, world)
    } else if parent != 0 {
        location_id(e, parent)
    } else {
        typed_call!(leaf::FAMILY,0x0040_fbe0,leaf::nothing(e);words 0x0108_0704u32);
        0
    };
    let position = typed_call!(
        dispatch::FAMILY,
        0x0043_6aa0,
        dispatch::refs::position(e, Ptr::new(player))
    );
    let xyz = e.mem.bytes(position.addr(), 12);
    write(e, game, file, &location.to_le_bytes());
    write(e, game, file, &xyz);
}

// Typed from 00858030
pub fn save_global_data(e: &mut Engine, game: Ptr, file: Ptr) {
    let handler = Ptr::new(e.global(0x011c_3f2c));
    let size = typed_call!(
        save::FAMILY,
        0x0084_c580,
        save::global_data::fn_0084c580(e, handler)
    );
    write(e, game, file, &size.to_le_bytes());
    let tes: u32 = e.global(0x011d_ea10);
    let world = typed_call!(
        multibound::FAMILY,
        0x004f_d3e0,
        multibound::getters::world_space(e, Ptr::new(tes))
    );
    let id = location_id(e, world);
    write(e, game, file, &id.to_le_bytes());
    let first = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_bb30,
        crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(e, crate::word_as(tes))
    );
    let second = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, tes));
    write(e, game, file, &first.to_le_bytes());
    write(e, game, file, &second.to_le_bytes());
    player_location(e, game, file);
    typed_call!(FAMILY, 0x0085_8480, save_variables(e, game, file));

    let size = typed_call!(
        cell_refs::FAMILY,
        0x0045_9100,
        cell_refs::tes_p2::fn_00459100(e, Ptr::new(tes))
    );
    section(e, game, file, size, 0x0108_06f8, |e| {
        typed_call!(
            cell_refs::FAMILY,
            0x0045_9230,
            cell_refs::tes_p2::tes_save_game(e, Ptr::new(tes))
        );
    });
    let size = typed_call!(
        ai::FAMILY,
        0x0097_5450,
        ai::process_lists::fn_00975450(e, Ptr::new(PROCESS_LISTS))
    );
    section(e, game, file, size, 0x0108_06e4, |e| {
        typed_call!(
            ai::FAMILY,
            0x0097_54f0,
            ai::process_lists::processlists_save_game(e, Ptr::new(PROCESS_LISTS))
        );
    });
    let sky = typed_call!(
        game_update::FAMILY,
        0x0046_dd00,
        game_update::cell_frame::sky_instance(e)
    );
    let size = typed_call!(sky::FAMILY, 0x0063_e940, sky::state::record_size(e, sky));
    section(e, game, file, size, 0x0108_06d8, |e| {
        let sky = typed_call!(
            game_update::FAMILY,
            0x0046_dd00,
            game_update::cell_frame::sky_instance(e)
        );
        typed_call!(sky::FAMILY, 0x0063_e9f0, sky::state::save_legacy(e, sky));
    });
    // The base-object section starts with a reserved length. The reticle is always empty.
    write(e, game, file, &0u32.to_le_bytes());
    typed_call!(
        FAMILY,
        0x0086_1820,
        super::save_created::write_created(e, game, file)
    );
    write(e, game, file, &0u16.to_le_bytes());
    let size = typed_call!(
        interface::FAMILY,
        0x0070_65c0,
        interface::interface_cpp_p2::fn_007065c0(e)
    );
    section(e, game, file, size, 0x0107_ca80, |e| {
        typed_call!(
            interface::FAMILY,
            0x0070_6610,
            interface::interface_cpp_p2::interface_save_game(e)
        );
    });
    let size = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_12b0,
        crate::forms::unplaced_a_004::region_save_size(e)
    );
    section(e, game, file, size, 0x0108_06c4, |e| {
        typed_call!(FAMILY, 0x004f_1300, super::region::save_region_game(e));
    });
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0085_8030, save_global_data(Ptr, Ptr)),
        entry!(0x0085_8480, save_variables(Ptr, Ptr)),
        entry!(0x0085_8570, save_effects(Ptr, Ptr)),
        entry!(0x0085_8600,create_buffer(Ptr,u32)->Ptr),
    ]
}
