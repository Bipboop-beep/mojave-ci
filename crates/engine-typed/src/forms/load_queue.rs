//! Two-phase initialization of forms and actors after loading a save.
use super::{
    actor_base_data::{node_item, node_next},
    ammunition::cast_form,
    door_travel::parent,
    initial_data::reference_world,
    load_location::loading,
    models::free,
    record_loaders::location_id,
    save_maps::temporary,
    save_writer::measuring,
    FAMILY,
};
use crate::{ai, cell_refs, dispatch, game_update, havok, save, scene};
use engine_core::{prelude::*, typed::leaf};
const PLAYER: u32 = 0x011d_ea3c;
const TES: u32 = 0x011d_ea10;
const IO_MANAGER: u32 = 0x0120_2d98;
fn pause_io(e: &mut Engine) {
    let manager = Ptr::new(e.global(IO_MANAGER));
    typed_call!(
        save::FAMILY,
        0x0084_95b0,
        save::game::fn_008495b0(e, manager)
    );
}
fn exterior_world(e: &mut Engine) -> u32 {
    typed_call!(
        cell_refs::FAMILY,
        0x0045_1010,
        cell_refs::methods::tes_read_global_exterior_world(e)
    )
}
fn active_world(e: &mut Engine) -> u32 {
    let tes = Ptr::new(e.global(TES));
    let current =
        |e: &mut Engine| typed_call!(ai::FAMILY, 0x005f_36f0, ai::movement::word_at_34(e, tes));
    if current(e) == 0 {
        return 0;
    }
    let cell = current(e);
    typed_call!(
        game_update::FAMILY,
        0x0045_43c0,
        game_update::cell_frame::cell_havok_world(e, cell)
    )
}
fn world_lock(e: &mut Engine, world: u32, acquire: bool) {
    if acquire {
        typed_call!(
            havok::FAMILY,
            0x00c6_6300,
            havok::lifecycle::bhk_world_increment_batch_add(e, Ptr::new(world))
        );
    } else {
        typed_call!(
            havok::FAMILY,
            0x00c6_b540,
            havok::entity_simulation::update_call(e, Ptr::new(world), 0u32)
        );
    }
}
fn flush_worlds(e: &mut Engine, queue_player: bool) {
    let world = active_world(e);
    if world != 0 {
        world_lock(e, world, true);
    }
    if exterior_world(e) != 0 {
        let other = exterior_world(e);
        world_lock(e, other, true);
    }
    if queue_player {
        let tes = Ptr::new(e.global(TES));
        typed_call!(
            cell_refs::FAMILY,
            0x0045_9920,
            cell_refs::tes_p2::fn_00459920(e, tes)
        );
        let player = Ptr::new(e.global(PLAYER));
        if typed_call!(
            ai::FAMILY,
            0x0095_0bb0,
            ai::actor_update::player_3d(e, player, 0u8)
        ) == 0
        {
            let player: u32 = e.global(PLAYER);
            let loader: u32 = e.global(0x011c_3b3c);
            typed_call!(
                cell_refs::FAMILY,
                0x0044_4850,
                cell_refs::queue::queue_reference(e, loader, player, 0u32, 0u8)
            );
        }
    }
    let manager: u32 = e.global(IO_MANAGER);
    engine_core::typed_call!(
        crate::io_tasks::FAMILY,
        0x0045_6520,
        crate::io_tasks::io_manager_load_queued_priority(e, crate::word_as(manager))
    );
    if queue_player {
        pause_io(e);
    }
    if world != 0 {
        world_lock(e, world, false);
    }
    if exterior_world(e) != 0 {
        let other = exterior_world(e);
        world_lock(e, other, false);
    }
}
fn reset_camera(e: &mut Engine) {
    let player: u32 = e.global(PLAYER);
    let position = e.vcall(player, 0x1f4, &args![]).u32();
    let [x, y, z] = [0, 4, 8].map(|offset| e.mem.u32(position + offset));
    typed_call!(
        cell_refs::FAMILY,
        0x0045_1590,
        cell_refs::fields::tes_write_grid_flag_2(e, 0u8)
    );
    let [a, b, c] = [0, 4, 8].map(|offset| e.mem.u32(0x011a_9478 + offset));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0057_d0a0,
        crate::forms::grass_points::fn_0057d0a0(
            e,
            crate::word_as(x),
            crate::word_as(y),
            crate::word_as(z),
            crate::word_as(a),
            crate::word_as(b),
            crate::word_as(c),
            crate::word_as(1.0f32)
        )
    );
    typed_call!(
        cell_refs::FAMILY,
        0x0045_1590,
        cell_refs::fields::tes_write_grid_flag_2(e, 1u8)
    );
}
fn unplaced(e: &mut Engine, actor: u32) -> bool {
    parent(e, actor) == 0 && reference_world(e, actor) == 0
}
fn place_actor(e: &mut Engine, actor: u32) {
    let default = typed_call!(FAMILY, 0x0048_39c0, super::tesform::form_by_id(e, 0u32));
    let cell = cast_form(e, default, 0x0118_3fb4);
    if cell == 0 {
        typed_call!(
            FAMILY,
            0x0048_4af0,
            super::tesform::set_disabled(e, actor, true)
        );
        return;
    }
    temporary(e, 24, |e, position| {
        let rotation = position.byte_add(12);
        let bytes = e.mem.bytes(0x011f_426c, 12);
        e.mem.write(position.addr(), &bytes);
        e.mem.write(rotation.addr(), &bytes);
        typed_call!(
            cell_refs::FAMILY,
            0x0054_cfd0,
            cell_refs::scene_effects::tes_object_cell_get_coc_placement_info(
                e,
                Ptr::new(cell),
                position,
                rotation
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5830,
            crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
                e,
                crate::word_as(actor),
                crate::word_as(position)
            )
        );
        let [x, y, z] = [0, 4, 8].map(|offset| e.mem.u32(rotation.addr() + offset));
        typed_call!(
            cell_refs::FAMILY,
            0x0057_5700,
            cell_refs::components::tesobjectrefr_angle(e, Ptr::new(actor), x, y, z)
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_3800,
            crate::cell_refs::object_refr_p4::tes_object_refr_move_ref_to_new_space(
                e,
                crate::word_as(actor),
                crate::word_as(cell),
                crate::word_as(0u32)
            )
        );
    });
}
fn place_pending(e: &mut Engine, game: Ptr, list: Ptr) {
    let mut node = list.addr();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let actor = node_item(e, node);
        typed_call!(
            ai::FAMILY,
            0x0089_3340,
            ai::actor_p3::actor_init_package_locations(e, Ptr::new(actor), 0u8)
        );
        let changes = Ptr::new(e.mem.u32(game.addr()));
        typed_call!(FAMILY,0x0085_5010,super::record_streams::change_data_initialize(e,changes,Ptr::new(actor),2u32);inline);
        if unplaced(e, actor) {
            place_actor(e, actor);
        }
        node = node_next(e, node);
    }
    typed_call!(
        scene::FAMILY,
        0x0047_0470,
        scene::containers::list_clear(e, list)
    );
}
fn init_hook(e: &mut Engine, form: u32, item: Ptr, slot: u32) {
    let flags = e.mem.u32(item.addr() + 4);
    let old = e.mem.u32(item.addr() + 8);
    e.vcall(form, slot, &args![flags, old]);
}
struct Pending {
    game: Ptr,
    array: Ptr,
    list: Ptr,
    slot: Ptr,
    supplied: bool,
}
impl Pending {
    fn visit_forms(&self, e: &mut Engine, begin: bool) {
        if self.array.is_null() {
            return;
        }
        let count = location_id(e, self.array.addr());
        for index in 0..count {
            let slot = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, self.array, index)
            );
            let item = e.mem.u32(slot);
            if item == 0 || (begin && e.mem.u32(item) == e.global::<u32>(PLAYER)) {
                continue;
            }
            let version = e.mem.u8(item + 12);
            typed_call!(
                FAMILY,
                0x0086_1ee0,
                super::record_streams::tessaveloadgame_update_log_error(e, self.game, version)
            );
            let form = e.mem.u32(item);
            init_hook(e, form, Ptr::new(item), if begin { 0x68 } else { 0x6c });
            if begin && self.supplied {
                let form = e.mem.u32(item);
                let actor = cast_form(e, form, 0x0118_46d4);
                e.mem.set_u32(self.slot.addr(), actor);
                if actor != 0 && unplaced(e, actor) {
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x005a_e3d0,
                        crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                            e,
                            crate::word_as(self.list),
                            crate::word_as(self.slot)
                        )
                    );
                }
            }
            typed_call!(
                FAMILY,
                0x0085_6850,
                super::lifecycle::set_m_c_minor_version(e, self.game)
            );
            if !begin {
                free(e, item);
            }
        }
    }
}
fn clear_queue(e: &mut Engine, game: Ptr) {
    let array = e.mem.u32(game.addr() + 32);
    if array != 0 {
        typed_call!(
            FAMILY,
            0x0086_3db0,
            super::component_queries::tessaveloadgame_release(e, Ptr::new(array))
        );
        let remaining = e.mem.u32(game.addr() + 32);
        if remaining != 0 {
            e.vcall(remaining, 0, &args![1u32]);
        }
        e.mem.set_u32(game.addr() + 32, 0);
    }
}
// Typed from 00858af0
pub fn finish_load(e: &mut Engine, game: Ptr, array: Ptr, location: Ptr, reload: bool) {
    if !measuring(e, game) {
        return;
    }
    loading(e, game, 1);
    if reload {
        pause_io(e);
    }
    let supplied = !array.is_null();
    let array = if supplied {
        array
    } else {
        Ptr::new(e.mem.u32(game.addr() + 32))
    };
    if !location.is_null() {
        let player: u32 = e.global(PLAYER);
        init_hook(e, player, location, 0x68);
    }
    temporary(e, 8, |e, list| {
        typed_call!(
            ai::FAMILY,
            0x0096_a2d0,
            ai::playercharacter_p4::fn_0096a2d0(e, list)
        );
        temporary(e, 4, |e, slot| {
            let pending = Pending {
                game,
                array,
                list,
                slot,
                supplied,
            };
            pending.visit_forms(e, true);
            if supplied {
                place_pending(e, game, list);
            }
            if reload {
                flush_worlds(e, true);
                reset_camera(e);
            }
            if !location.is_null() {
                let player: u32 = e.global(PLAYER);
                if parent(e, player) != 0 {
                    let player: u32 = e.global(PLAYER);
                    typed_call!(
                        dispatch::FAMILY,
                        0x0048_3710,
                        dispatch::refs::nothing_1(e, player)
                    );
                }
                let player: u32 = e.global(PLAYER);
                init_hook(e, player, location, 0x6c);
            }
            pending.visit_forms(e, false);
            clear_queue(e, game);
            if reload {
                flush_worlds(e, false);
            }
            loading(e, game, 0);
            typed_call!(
                scene::FAMILY,
                0x0046_ffb0,
                scene::containers::list_destruct(e, list)
            );
        });
    });
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0085_8af0, finish_load(Ptr, Ptr, Ptr, bool))]
}
