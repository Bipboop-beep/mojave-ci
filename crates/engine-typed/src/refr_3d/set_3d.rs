use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine, Ptr};

use super::detach::fn_0056fcb0;
use super::equip::tes_object_refr_remove_weapon;
use super::Frame;
use super::{
    base_form, extra_list, form_type, get_3d, is_actor, model_loader, with_frame, CANCEL_REFERENCE,
    FAMILY, GET_SCALE, GLOBAL_LOADING_OBJECT, GLOBAL_PLAYER, GLOBAL_PORTAL_MARKER_BASE,
    GLOBAL_ROOM_MARKER_BASE, GLOBAL_SAVE_LOAD, GLOBAL_TES, NODE_PARENT, NODE_UPDATE,
    OBJECT_PROCESS_LISTS, UPDATE_DATA_CONSTRUCTOR,
};

// Typed from 005702e0
pub fn tes_object_refr_set_3d(e: &mut Engine, this: Ptr, new_node: u32, log_unload: bool) {
    let me = this.addr();
    if get_3d(e, me) == new_node {
        if new_node == 0 {
            let loader = model_loader(e);
            e.call(CANCEL_REFERENCE, &args![loader, me]);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_9ac0,
                crate::cell_refs::scene_effects::play_door_sound(
                    e,
                    crate::word_as(me),
                    crate::word_as(0u32)
                )
            );
        }
        return;
    }
    if new_node != 0 {
        engine_core::hitch::one(engine_core::hitch::Count::Refs3dAttached);
    }
    let current = get_3d(e, me);
    if current != 0 {
        let current = get_3d(e, me);
        if e.call(NODE_PARENT, &args![current]).u32() == 0 {
            let loader = model_loader(e);
            e.call(CANCEL_REFERENCE, &args![loader, me]);
        }
    }
    // TESObjectREFR::pLoadedData (Xbox PDB) +0x64, LOADED_REF_DATA's 3D at +0x14
    let loaded = e.mem.u32(me + 0x64);
    if loaded != 0
        && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, loaded + 0x14)) != 0
        && new_node == 0
        && is_actor(e, me)
        && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, me)) != 0
        && (engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai::FAMILY,
            0x0093_1850,
            crate::ai::mobile_object::current_process_type(e, crate::word_as(me))
        ))
        .u32() as i32)
            <= 1
    {
        if log_unload {
            let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, loaded + 0x14));
            let name = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_3f40,
                crate::extra_data::records::plane_center(e, crate::word_as(node))
            );
            let name = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b1b0,
                crate::dispatch::forward::modelloader_forward(e, crate::word_as(name))
            );
            e.call(0x005b_5e40, &args![0x0103_0df8u32, name]);
        }
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, me));
        e.vcall(process, 0x79c, &args![0u32]);
        e.vcall(process, 0x794, &args![0u32]);
        e.vcall(process, 0x7a4, &args![0u32]);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0092_b7f0,
            crate::ai::actor_state::middlehighprocess_clear(e, crate::word_as(process))
        );
    }
    let loaded = e.mem.u32(me + 0x64);
    if loaded != 0 {
        e.mem.set_u32(loaded + 4, 0);
    }
    let extra = extra_list(e, me);
    let primitive = e.call(super::GET_PRIMITIVE, &args![extra]).u32();
    if new_node == 0 && primitive != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004a_4c50,
            crate::forms::file_records::ni_pointer_invoke_ni_pointer_assign(
                e,
                crate::word_as(primitive)
            )
        );
    }
    if new_node == 0 {
        typed_call!(FAMILY, 0x0056_fcb0, fn_0056fcb0(e, this));
    }
    with_frame(e, |e, f| {
        let data = typed_call!(
            crate::scene::FAMILY,
            0x0089_1170,
            crate::scene::frame::member_at_20(e, crate::word_as(me))
        );
        // OBJ_REFR::Location (Xbox PDB) +0x10 of the data
        super::copy_words(e, f.at(-0x4c), data + 0x10, 3);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, f.at(-0x3c)));
        let mut scale = e.call(GET_SCALE, &args![me]).f32();
        let mut parent = 0u32;
        let mut actor = 0u32;
        if is_actor(e, me) {
            actor = me;
        }
        if get_3d(e, me) != 0 && new_node != 0 {
            let base = e.mem.u32(me + 0x20);
            if base != 0 && form_type(e, base) == 0x25 {
                return;
            }
        }
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_2370,
            crate::cell_refs::fields::tes_test_bit_24_at_8(e, crate::word_as(me))
        ) {
            let extra = extra_list(e, me);
            let health = f64::from(typed_call!(
                crate::extra_data::FAMILY,
                0x0041_b6b0,
                crate::extra_data::setters::object_health(e, crate::word_as(extra))
            ));
            if health != e.global::<f64>(0x0101_2060) {
                if get_3d(e, me) != 0 && new_node == 0 {
                    let base = base_form(e, me);
                    let destruction = { let arg0 = base; engine_core::typed_call!(crate::forms::FAMILY, 0x0047_5400, crate::forms::impact_records::bgs_destructible_object_form_get_destruction_form(e, crate::word_as(arg0)); registers arg0) }.u32();
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_78a0,
                        crate::forms::methods::bgsdestructibleobjectform_invoke_queued_file_assign(
                            e,
                            crate::word_as(destruction)
                        )
                    );
                } else if new_node != 0 && get_3d(e, me) == 0 {
                    let first = base_form(e, me);
                    let second = base_form(e, me);
                    let destruction = { let arg0 = second; engine_core::typed_call!(crate::forms::FAMILY, 0x0047_5400, crate::forms::impact_records::bgs_destructible_object_form_get_destruction_form(e, crate::word_as(arg0)); registers arg0) }.u32();
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_7780, crate::forms::record_streams::bgs_destructible_object_form_preload_replacement_models(e, crate::word_as(destruction), crate::word_as(first)));
                }
            }
        }
        let old = f.at(-0x18);
        let current = get_3d(e, me);
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(e, crate::word_as(old), crate::word_as(current))
        );
        let old_node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
        if old_node == 0 {
            if new_node == 0 {
                let loader = model_loader(e);
                e.call(CANCEL_REFERENCE, &args![loader, me]);
            }
        } else {
            let old_node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
            parent = e.call(NODE_PARENT, &args![old_node]).u32();
            if parent != 0 {
                let base = e.mem.u32(me + 0x20);
                let leave_attached = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_77c0,
                    crate::game_update::changes::form_temporary(e, crate::word_as(me))
                ) && base != 0
                    && form_type(e, base) == 0x25;
                if !leave_attached {
                    if typed_call!(
                        crate::ai::FAMILY,
                        0x008c_7aa0,
                        crate::ai::actor_update::thread_is_special(e)
                    ) {
                        let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
                        let manager = typed_call!(
                            crate::ai::FAMILY,
                            0x0045_37b0,
                            crate::ai::actor_update::current_object(e)
                        );
                        typed_call!(
                            crate::task_queue::FAMILY,
                            0x0087_ac60,
                            crate::task_queue::interface::fn_0087ac60(
                                e,
                                crate::word_as(manager),
                                crate::word_as(node)
                            )
                        );
                    } else {
                        let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
                        e.vcall(parent, 0xe8, &args![node]);
                    }
                }
                // the transform of the node being replaced
                let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
                let translate = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_c490,
                    crate::cell_refs::fields::modelloader_member_address_at_58(
                        e,
                        crate::word_as(node)
                    )
                )
                .addr();
                super::copy_words(e, f.at(-0x4c), translate, 3);
                let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
                let rotate = typed_call!(
                    crate::pathing::FAMILY,
                    0x006a_9540,
                    crate::pathing::search::at_34(e, crate::word_as(node))
                );
                super::copy_words(e, f.at(-0x3c), rotate, 9);
                let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
                scale = typed_call!(
                    crate::ai::FAMILY,
                    0x009c_dae0,
                    crate::ai::fields::combatprocedureattackmelee_read_f32_at_64(
                        e,
                        crate::word_as(node)
                    )
                );
            }
            let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
            let scene = typed_call!(
                crate::multibound::FAMILY,
                0x0045_0b80,
                crate::multibound::getters::shadow_scene_node(e, 0u32)
            );
            typed_call!(
                crate::scene_node::FAMILY,
                0x00b5_b1c0,
                crate::scene_node::lists::remove_object(
                    e,
                    crate::word_as(scene),
                    crate::word_as(node)
                )
            );
            if e.vcall(me, 0xfc, &args![]).bool() {
                let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
                let scene = typed_call!(
                    crate::multibound::FAMILY,
                    0x0045_0b80,
                    crate::multibound::getters::shadow_scene_node(e, 0u32)
                );
                typed_call!(
                    crate::scene_node::FAMILY,
                    0x00b5_edf0,
                    crate::scene_node::lists::queue_removal_of_scene(
                        e,
                        crate::word_as(scene),
                        crate::word_as(node)
                    )
                );
            }
            if new_node == 0 {
                unload_old_3d(e, f, me, actor, old);
            }
            let cell = e.mem.u32(me + 0x40);
            if cell == 0 || !typed_call!(super::FAMILY, 0x0057_0ec0, fn_00570ec0(e, Ptr::new(cell)))
            {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0097_49b0,
                    crate::ai::process_lists::fn_009749b0(
                        e,
                        crate::word_as(OBJECT_PROCESS_LISTS),
                        crate::word_as(me)
                    )
                );
                let count = typed_call!(super::FAMILY, 0x0057_0f60, fn_00570f60(e));
                if (count as i32) > 0 {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x008c_ddd0,
                        crate::ai::attached_arrows::delete_attached(e, crate::word_as(me), true)
                    );
                }
            }
            if actor == 0 || actor == e.global::<u32>(GLOBAL_PLAYER) {
                let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
                engine_core::typed_call!(
                    crate::garbage::FAMILY,
                    0x00c4_5830,
                    crate::garbage::deferred::enqueue(e, crate::word_as(node))
                );
            } else {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                if process != 0
                    && (typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) as i32)
                        <= 1
                {
                    e.vcall(process, 0x4fc, &args![0u32]);
                }
                let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
                engine_core::typed_call!(
                    crate::garbage::FAMILY,
                    0x0086_8660,
                    crate::garbage::collect::garbage_collector_add_ov5(e, crate::word_as(node))
                );
            }
            const HELD_BY_LOADER: u32 = 4;
            let held_by_loader = typed_call!(
                crate::game_update::FAMILY,
                0x0045_23e0,
                crate::game_update::tes_cells::reference_has_flags(e, me, HELD_BY_LOADER)
            );
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(old),
                    engine_core::Ptr::new(0)
                )
            );
            typed_call!(super::FAMILY, 0x0057_0f70, fn_00570f70(e, this, 0));
            let base = e.mem.u32(me + 0x20);
            if new_node == 0 && base != 0 {
                if typed_call!(
                    crate::forms::FAMILY,
                    0x0056_51e0,
                    crate::forms::fallout_shared::form_flag_80000(e, crate::word_as(me))
                ) {
                    let loader = model_loader(e);
                    e.call(CANCEL_REFERENCE, &args![loader, me]);
                } else if !held_by_loader {
                    let base = e.mem.u32(me + 0x20);
                    e.vcall(base, 0x150, &args![me]);
                }
            }
        }
        if new_node == 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_9ac0,
                crate::cell_refs::scene_effects::play_door_sound(
                    e,
                    crate::word_as(me),
                    crate::word_as(0u32)
                )
            );
        }
        typed_call!(super::FAMILY, 0x0057_0f70, fn_00570f70(e, this, new_node));
        if new_node != 0 && parent != 0 {
            typed_call!(
                crate::animation::FAMILY,
                0x0044_0460,
                crate::animation::bone::set_translate(
                    e,
                    crate::word_as(new_node),
                    crate::word_as(f.at(-0x4c))
                )
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_fa80,
                crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                    e,
                    crate::word_as(new_node),
                    crate::word_as(f.at(-0x3c))
                )
            );
            typed_call!(
                crate::animation::FAMILY,
                0x0044_0490,
                crate::animation::bone::set_scale(
                    e,
                    crate::word_as(new_node),
                    crate::word_as(scale)
                )
            );
            e.vcall(parent, 0xdc, &args![new_node, 1u32]);
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_bd00,
                crate::havok::shape_resources::bhk_ni_collision_object_reset_sim(
                    e,
                    Ptr::new(new_node),
                    1
                )
            );
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_a040,
                crate::scene::properties::update_properties(e, crate::word_as(new_node))
            );
            e.call(
                UPDATE_DATA_CONSTRUCTOR,
                &args![f.at(-0x88), 0.0f32, 0u32, 0u32],
            );
            e.call(NODE_UPDATE, &args![new_node, f.at(-0x88)]);
        }
        let base = e.mem.u32(me + 0x20);
        if new_node != 0 && base != 0 && form_type(e, base) != 0x25 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_c7d0,
                crate::cell_refs::refr_members::set_fade_node_reference(
                    e,
                    crate::word_as(new_node),
                    crate::word_as(me)
                )
            );
        }
        let save_load = e.global::<u32>(GLOBAL_SAVE_LOAD);
        if !typed_call!(
            crate::draw::FAMILY,
            0x0047_c850,
            crate::draw::shapes::answers_false(e, crate::word_as(save_load))
        ) && new_node == 0
            && engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8e50,
                crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
                    e,
                    crate::word_as(me)
                )
            ) != 0
        {
            // the teleport data of the reference and the cell it leads to
            let teleport = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8e50,
                crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
                    e,
                    crate::word_as(me)
                )
            );
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_a2b0,
                crate::cell_refs::methods::door_teleport_data_get_teleport_cell(
                    e,
                    crate::word_as(teleport)
                )
            ) != 0
            {
                let teleport = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_8e50,
                    crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
                        e,
                        crate::word_as(me)
                    )
                );
                let cell = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_a2b0,
                    crate::cell_refs::methods::door_teleport_data_get_teleport_cell(
                        e,
                        crate::word_as(teleport)
                    )
                );
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_1480,
                    crate::cell_refs::cell_members::set_lowest_process_to_middle_low(
                        e,
                        crate::word_as(cell),
                        0u8
                    )
                );
            }
        }
        if e.vcall(me, 0x15c, &args![]).bool() {
            let manager = typed_call!(
                crate::pathing::FAMILY,
                0x006c_0720,
                crate::pathing::obstacle_manager::instance(e)
            )
            .addr();
            if new_node != 0 {
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006c_0c30,
                    crate::pathing::obstacle_ops::add_obstacle_for_reference(
                        e,
                        crate::word_as(manager),
                        crate::word_as(me)
                    )
                );
            } else {
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006c_0c80,
                    crate::pathing::obstacle_ops::remove_obstacle_for_reference(
                        e,
                        crate::word_as(manager),
                        crate::word_as(me)
                    )
                );
            }
        }
        if new_node == 0 && base_form(e, me) != 0 {
            let base = base_form(e, me);
            if form_type(e, base) == 0x1c {
                let manager = typed_call!(
                    crate::pathing::FAMILY,
                    0x006c_0720,
                    crate::pathing::obstacle_manager::instance(e)
                )
                .addr();
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006c_1060,
                    crate::pathing::obstacle_ops::door_gone(
                        e,
                        crate::word_as(manager),
                        crate::word_as(me)
                    )
                );
            }
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(old))
        );
    });
}

/// The part of `Set3D` that runs when the 3D is being unloaded and the
/// reference had a 3D.
fn unload_old_3d(e: &mut Engine, f: &Frame, me: u32, actor: u32, old: u32) {
    let mut owner_has_flag = false;
    let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
    let owner = e.vcall(node, 0x10, &args![]).u32();
    if owner != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_c7d0,
            crate::cell_refs::refr_members::set_fade_node_reference(e, crate::word_as(owner), 0u32)
        );
        owner_has_flag = typed_call!(super::FAMILY, 0x0057_0ee0, fn_00570ee0(e, Ptr::new(owner)));
    }
    let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
    if typed_call!(super::FAMILY, 0x0057_0ea0, fn_00570ea0(e, Ptr::new(node))) {
        let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
        let name = e.vcall(node, 0xc, &args![]).u32();
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_8250,
            crate::cell_refs::scene_effects::visit_valid_nodes(e, crate::word_as(name))
        ));
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8480,
        crate::cell_refs::object_refr_p2::fn_00568480(e, crate::word_as(me))
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009c_9e90,
        crate::ai::vats::fn_009c9e90(e, crate::word_as(0x011f_2250u32), crate::word_as(me))
    );
    if !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, me)) {
        let loading = e.global::<u32>(GLOBAL_LOADING_OBJECT);
        if typed_call!(
            crate::game_update::FAMILY,
            0x0057_0f00,
            crate::game_update::changes::game_recording(e, crate::word_as(loading))
        ) {
            let change = change_flags(e, 4);
            if typed_call!(
                crate::save::FAMILY,
                0x0084_a6d0,
                crate::save::game::bgssaveloadgame_get_change(
                    e,
                    crate::word_as(loading),
                    crate::word_as(me),
                    crate::word_as(change)
                )
            ) {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0044_dee0,
                    crate::forms::fields::construct_zero_word(e, crate::word_as(f.at(-0x64)))
                );
                typed_call!(
                    crate::save::FAMILY,
                    0x0086_5020,
                    crate::save::load_game_sub_buffer::fn_00865020(
                        e,
                        crate::word_as(f.at(-0x64)),
                        crate::word_as(me)
                    )
                );
                let buffer =
                    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, f.at(-0x64)));
                let extra = super::extra_list(e, me);
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_2ac0,
                    crate::extra_data::followers::set_saved_havok_data(
                        e,
                        crate::word_as(extra),
                        crate::word_as(buffer)
                    )
                );
            }
            let change = change_flags(e, 0x1000_0000);
            if typed_call!(
                crate::save::FAMILY,
                0x0084_a6d0,
                crate::save::game::bgssaveloadgame_get_change(
                    e,
                    crate::word_as(loading),
                    crate::word_as(me),
                    crate::word_as(change)
                )
            ) {
                let mut has_animation = false;
                if !super::is_actor(e, me) {
                    has_animation = typed_call!(crate::cell_refs::FAMILY, 0x0056_3530, crate::cell_refs::reference_updates::tesobjectrefr_test_extra_get_last_sequence(e, crate::word_as(me)));
                }
                if has_animation {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0044_dee0,
                        crate::forms::fields::construct_zero_word(e, crate::word_as(f.at(-0x6c)))
                    );
                    typed_call!(
                        crate::save::FAMILY,
                        0x0086_4f20,
                        crate::save::load_game_sub_buffer::fn_00864f20(
                            e,
                            crate::word_as(f.at(-0x6c)),
                            crate::word_as(me)
                        )
                    );
                    let buffer =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, f.at(-0x6c)));
                    let extra = super::extra_list(e, me);
                    typed_call!(
                        crate::extra_data::FAMILY,
                        0x0042_2940,
                        crate::extra_data::followers::set_saved_animation(
                            e,
                            crate::word_as(extra),
                            crate::word_as(buffer)
                        )
                    );
                } else {
                    e.vcall(me, 0x4c, &args![0x1000_0000u32]);
                }
            }
        }
    }
    // KillLight and SetAnimation
    typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_2a50,
        crate::refr_3d::queries::tes_object_refr_kill_light(e, crate::word_as(me), 0u8)
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_2e50,
        crate::cell_refs::reference_queries::tes_object_refr_set_animation(
            e,
            crate::word_as(me),
            crate::word_as(0u32)
        )
    );
    if actor != 0 {
        typed_call!(
            FAMILY,
            0x0057_1b50,
            tes_object_refr_remove_weapon(e, Ptr::new(me))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_34f0,
            crate::dispatch::refs::nothing_2(e, crate::word_as(me), 0u32)
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(me))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(me))
        );
    }
    e.vcall(me, 0x1f0, &args![0u32]);
    let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
    let name = e.vcall(node, 0xc, &args![]).u32();
    let has_addon_flags = typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_84b0,
        crate::cell_refs::methods::tes_object_refr_has_addon_flags(e, crate::word_as(name))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_c880,
        crate::cell_refs::refr_members::set_loaded_flags(
            e,
            crate::word_as(me),
            2u32,
            crate::word_as(u32::from(has_addon_flags))
        )
    );
    if has_addon_flags {
        let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, old));
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_8300,
            crate::cell_refs::scene_effects::tes_object_refr_remove_addon_nodes(
                e,
                crate::word_as(node)
            )
        ));
    }
    if actor != 0 {
        let controller = typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, crate::word_as(actor))
        );
        if controller != 0 {
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_d7a0,
                crate::havok::character_controller::bhk_character_controller_set_ni_object(
                    e,
                    crate::word_as(controller),
                    0u32
                )
            );
        }
        if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            e.vcall(process, 0x5f4, &args![0u32]);
        }
        // Actor +0xac: an owned object deleted with its deleting destructor
        let owned = e.mem.u32(actor + 0xac);
        if owned != 0 {
            e.vcall(owned, 0, &args![1u32]);
            e.mem.set_u32(actor + 0xac, 0);
        }
        // Actor +0xb0: bhkRagdollPenetrationUtil::Clear's owner
        let ragdoll = e.mem.u32(actor + 0xb0);
        if ragdoll != 0 {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_20e0, crate::havok::rigid_body_serialization::bhkragdollpenetrationutil_link::bhk_ragdoll_penetration_util_clear(e,crate::word_as(ragdoll)));
        }
    }
    if owner_has_flag || e.vcall(me, 0x224, &args![]).bool() || e.vcall(me, 0xfc, &args![]).bool() {
        let node = super::node_of(e, me);
        let audio = typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        typed_call!(
            crate::audio::FAMILY,
            0x00ad_8570,
            crate::audio::bsaudio::bs_audio_stop_moving_sounds(
                e,
                crate::word_as(audio),
                crate::word_as(node),
                0.0f32,
                0u32
            )
        );
    }
    typed_call!(crate::cell_refs::FAMILY, 0x0057_a3c0, crate::cell_refs::operations::tes_object_refr_update_addon_node_sounds(e, crate::word_as(me), 1u8); words me, 1u32);
}

/// A `BGSChangeFlags`-style by-value change mask.
fn change_flags(e: &mut Engine, value: u32) -> u32 {
    e.with_stack(4, |e, slot| {
        typed_call!(
            crate::dispatch::FAMILY,
            0x008c_71b0,
            crate::dispatch::refs::store_word(e, crate::word_as(slot), crate::word_as(value))
        );
        e.mem.u32(slot.addr())
    })
}

// Typed from 00570ea0
pub fn fn_00570ea0(e: &mut Engine, this: Ptr) -> bool {
    typed_call!(
        leaf::FAMILY,
        0x0045_6630,
        leaf::flags_at_30_any(e, this, 0x2_0000u32)
    )
}

// Typed from 00570ec0
pub fn fn_00570ec0(e: &mut Engine, this: Ptr) -> bool {
    u32::from(typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0fd0,
        crate::cell_refs::fields::tes_read_u8_at_26(e, crate::word_as(this))
    )) == 1
}

// Typed from 00570ee0
pub fn fn_00570ee0(e: &mut Engine, this: Ptr) -> bool {
    typed_call!(super::FAMILY, 0x0057_0ea0, fn_00570ea0(e, this))
}

// Typed from 00570f60
pub fn fn_00570f60(e: &mut Engine) -> u32 {
    e.global::<u32>(0x011d_fc98)
}

// Typed from 00570f70
pub fn fn_00570f70(e: &mut Engine, this: Ptr, node: u32) {
    let me = this.addr();
    if e.vcall(me, 0x15c, &args![]).bool() {
        let manager = typed_call!(
            crate::pathing::FAMILY,
            0x006c_0720,
            crate::pathing::obstacle_manager::instance(e)
        )
        .addr();
        if node != 0 {
            typed_call!(
                crate::pathing::FAMILY,
                0x006c_0c30,
                crate::pathing::obstacle_ops::add_obstacle_for_reference(
                    e,
                    crate::word_as(manager),
                    crate::word_as(me)
                )
            );
        } else {
            typed_call!(
                crate::pathing::FAMILY,
                0x006c_0c80,
                crate::pathing::obstacle_ops::remove_obstacle_for_reference(
                    e,
                    crate::word_as(manager),
                    crate::word_as(me)
                )
            );
        }
    }
    if node == 0 && base_form(e, me) != 0 {
        let base = base_form(e, me);
        if form_type(e, base) == 0x1c {
            let manager = typed_call!(
                crate::pathing::FAMILY,
                0x006c_0720,
                crate::pathing::obstacle_manager::instance(e)
            )
            .addr();
            typed_call!(
                crate::pathing::FAMILY,
                0x006c_1060,
                crate::pathing::obstacle_ops::door_gone(
                    e,
                    crate::word_as(manager),
                    crate::word_as(me)
                )
            );
        }
    }
    if node == 0 && base_form(e, me) == e.global::<u32>(GLOBAL_ROOM_MARKER_BASE) {
        let extra = extra_list(e, me);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_0f00,
            crate::extra_data::rooms::set_room(e, crate::word_as(extra), 0u32)
        );
    } else if node == 0 && base_form(e, me) == e.global::<u32>(GLOBAL_PORTAL_MARKER_BASE) {
        let extra = extra_list(e, me);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_0e00,
            crate::extra_data::rooms::set_portal(e, crate::word_as(extra), 0u32)
        );
    }
    if typed_call!(
        crate::ai::FAMILY,
        0x008c_7aa0,
        crate::ai::actor_update::thread_is_special(e)
    ) {
        let queue = typed_call!(
            crate::ai::FAMILY,
            0x0045_37b0,
            crate::ai::actor_update::current_object(e)
        );
        typed_call!(
            crate::task_queue::FAMILY,
            0x0087_b2b0,
            crate::task_queue::interface::fn_0087b2b0(e, crate::word_as(queue), crate::word_as(me))
        );
    } else {
        e.vcall(me, 0x1c0, &args![]);
    }
    typed_call!(
        super::FAMILY,
        0x0057_1080,
        tes_object_refr_set_3d_very_simple(e, this, node)
    );
}

// Typed from 00571080
pub fn tes_object_refr_set_3d_very_simple(e: &mut Engine, this: Ptr, node: u32) {
    if node != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_c180,
            crate::cell_refs::scene_effects::tes_object_refr_create_loaded_data(
                e,
                crate::word_as(this)
            )
        );
        // The seam at this call (`0x00571090`, ADR-0016): the script extender's OnRefSet3D.
        e.site(0x0057_1090, &[this.addr()]);
        // TESObjectREFR::pLoadedData (Xbox PDB) +0x64
        let loaded = e.mem.u32(this.addr() + 0x64);
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(loaded + 0x14),
                crate::word_as(node)
            )
        );
    } else {
        // The seam at this call (`0x005710AC`, ADR-0016): the script extender's OnRefUnset3D.
        e.site(0x0057_10ac, &[this.addr()]);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_c300,
            crate::cell_refs::scene_effects::delete_loaded_data(e, crate::word_as(this))
        );
    }
}

// Typed from 005710c0
pub fn fn_005710c0(e: &mut Engine, this: Ptr) -> bool {
    let me = this.addr();
    let base = e.mem.u32(me + 0x20);
    let biped = e.vcall(me, 0x1e8, &args![]).u32();
    let mut done = false;
    let animation = e.vcall(me, 0x1e4, &args![]).u32();
    if animation != 0 {
        typed_call!(
            crate::animation::FAMILY,
            0x0049_6280,
            crate::animation::anim_object::reset_accum_root(e, crate::word_as(animation))
        );
    }
    let node = get_3d(e, me);
    match form_type(e, base) {
        0x2a => {
            if biped != 0 {
                engine_core::typed_call!(crate::forms::FAMILY, 0x0060_5d70, crate::forms::actor_inventory::tesnpc_replace_ref_model(e, crate::word_as(base), crate::word_as(me)); registers base, me);
            }
            done = true;
        }
        0x2b => {
            if node != 0 {
                attach_creature_models(e, me, base, node);
            }
            done = true;
        }
        _ => {}
    }
    if !done {
        let base = e.mem.u32(me + 0x20);
        done = e.vcall(base, 0x160, &args![]).bool();
    }
    done
}

/// The creature branch of `fn_005710c0`: attaches the model of each package to `node`.
fn attach_creature_models(e: &mut Engine, me: u32, base: u32, node: u32) {
    if is_actor(e, me) {
        let package = typed_call!(
            crate::ai_queries::FAMILY,
            0x0093_44a0,
            crate::ai_queries::queries::current_package(e, crate::word_as(me))
        );
        if package != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_1b00,
                crate::cell_refs::fields::modelloader_test_bit_21_at_1c(e, crate::word_as(package))
            );
        }
    }
    typed_call!(
        crate::forms::FAMILY,
        0x005f_a0a0,
        crate::forms::methods::tes_creature_init_worn(e, crate::word_as(base), crate::word_as(me))
    );
    let mut list = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, base + 0x114)
    );
    while list != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
        with_frame(e, |e, f| {
            let path = typed_call!(
                super::FAMILY,
                0x0057_15d0,
                tes_object_refr_get_model(e, Ptr::new(me))
            );
            let buffer = f.at(-0x14c);
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(buffer),
                    0x104u32,
                    crate::word_as(path)
                )
            );
            let slash = typed_call!(
                crate::dispatch::FAMILY,
                0x0040_ab30,
                crate::dispatch::forward::magicitem_forward_crt_strrchr(
                    e,
                    crate::word_as(buffer),
                    0x5cu32
                )
            )
            .addr();
            let file = super::node_item(e, list);
            let room = 0x104u32
                .wrapping_sub(slash.wrapping_sub(buffer))
                .wrapping_sub(1);
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(slash + 1),
                    crate::word_as(room),
                    crate::word_as(file)
                )
            );
            let loader = model_loader(e);
            let model = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_7080,
                crate::cell_refs::model_requests::model_loader_load_file(
                    e,
                    crate::word_as(loader),
                    crate::word_as(buffer),
                    crate::word_as(3u32),
                    crate::word_as(1u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            ; words loader, buffer, 3u32, 1u32, 0u32, 0u32, 0u32))
            .u32();
            if model != 0 {
                let cloning = f.at(-0x180);
                let scale = e.call(GET_SCALE, &args![me]).f32();
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_d050,
                    crate::cell_refs::operations::bipedanim_query_argument(
                        e,
                        crate::word_as(cloning),
                        crate::word_as(scale)
                    )
                );
                let holder = f.at(-0x15c);
                typed_call!(
                    crate::animation::FAMILY,
                    0x0063_3c90,
                    crate::animation::queued::pointer_init(
                        e,
                        crate::word_as(holder),
                        engine_core::Ptr::new(0)
                    )
                );
                let cloned = if { let arg0 = model; engine_core::typed_call!(crate::forms::FAMILY, 0x004b_5bf0, crate::forms::impact_records::has_morpher_controller(e, crate::word_as(arg0)); registers arg0) }.bool() {
                    let tes = e.global::<u32>(GLOBAL_TES);
                    let copy = typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0045_7ba0,
                        crate::cell_refs::tes_p2::tes_create_deep_copy_same_textures(
                            e,
                            crate::word_as(tes),
                            crate::word_as(model),
                            crate::word_as(cloning)
                        )
                    )
                    .addr();
                    typed_call!(
                        crate::scene::FAMILY,
                        0x0066_b0d0,
                        crate::scene::helpers::pointer_assign(
                            e,
                            crate::word_as(holder),
                            crate::word_as(copy)
                        )
                    );
                    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder))
                } else {
                    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d2c0, crate::nimain::object::clone_with_process(e, crate::word_as(model), crate::word_as(cloning)); registers model, cloning).u32()
                };
                let skinned = typed_call!(
                    crate::animation::FAMILY,
                    0x0049_10d0,
                    crate::animation::anim_object::find_skinned_node(e, crate::word_as(cloned))
                );
                let name = typed_call!(super::FAMILY, 0x0057_1550, fn_00571550(e));
                let found = typed_call!(
                    super::FAMILY,
                    0x0057_1530,
                    fn_00571530(e, Ptr::new(me), node, name)
                );
                if skinned && found != 0 {
                    let fixed = f.at(-0x188);
                    let key = typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0043_8170,
                        crate::cell_refs::methods::fixed_string_construct(
                            e,
                            crate::word_as(fixed),
                            0x0101_f724u32
                        )
                    )
                    .addr();
                    let child = e.vcall(found, 0x9c, &args![key]).u32();
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0043_81b0,
                        crate::cell_refs::operations::fixed_string_destruct(
                            e,
                            crate::word_as(fixed)
                        )
                    );
                    if child != 0 {
                        e.vcall(child, 0xdc, &args![cloned, 1u32]);
                    } else {
                        let parent = e.call(NODE_PARENT, &args![found]).u32();
                        e.vcall(parent, 0xdc, &args![cloned, 1u32]);
                    }
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004a_de40,
                        crate::cell_refs::biped_anim::biped_anim_attach_to_skeleton(
                            e,
                            crate::word_as(node),
                            crate::word_as(cloned),
                            crate::word_as(0u32),
                            crate::word_as(1u32)
                        )
                    );
                } else {
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004a_e250,
                        crate::cell_refs::biped_anim::biped_anim_attach_to_parent(
                            e,
                            crate::word_as(node),
                            crate::word_as(cloned),
                            crate::word_as(0u32),
                            crate::word_as(0u32),
                            crate::word_as(0xffff_ffffu32),
                            crate::word_as(0u32)
                        )
                    );
                }
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_cec0,
                    crate::dispatch::refs::release_held(e, crate::word_as(holder))
                );
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_d270,
                    crate::cell_refs::operations::ni_cloning_process_destructor(
                        e,
                        crate::word_as(cloning)
                    )
                );
            }
        });
        list = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list));
    }
}

// Typed from 00571530
pub fn fn_00571530(e: &mut Engine, _this: Ptr, root: u32, name: u32) -> u32 {
    engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00c4_b470,
        crate::geometry::utilities::lookup_handle(
            e,
            crate::word_as(root),
            crate::word_as(name),
            crate::word_as(1u32)
        );
        words root, name, 1u32
    )
    .addr()
}

// Typed from 00571550
pub fn fn_00571550(e: &mut Engine) -> u32 {
    e.global::<u32>(0x011c_61a4)
}

// Typed from 00571560
pub fn tes_object_refr_clear_interpolators(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let animation = e.vcall(me, 0x1e4, &args![]).u32();
    if animation == 0 {
        return;
    }
    typed_call!(
        crate::animation::FAMILY,
        0x0049_8910,
        crate::animation::special::special_idle_free(e, crate::word_as(animation), 1u8, 0u8)
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0049_6080,
        crate::animation::anim_object::clear_group(
            e,
            crate::word_as(animation),
            crate::word_as(0x14u32),
            0.0f32
        )
    );
    let manager = typed_call!(
        crate::animation::FAMILY,
        0x0049_6940,
        crate::animation::helpers::manager_of(e, crate::word_as(animation))
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0048_fef0,
        crate::animation::anim_object::deactivate_all(e, crate::word_as(manager), 0.0f32)
    );
    let controllers = typed_call!(
        crate::scene::FAMILY,
        0x0055_85e0,
        crate::scene::frame::held_at_8(e, crate::word_as(animation))
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0049_9160,
        crate::animation::clear::clear_controllers_interpolators(e, crate::word_as(controllers))
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0049_9080,
        crate::animation::clear::clear_blend_interps(e, crate::word_as(animation))
    );
}

// Typed from 005715d0
pub fn tes_object_refr_get_model(e: &mut Engine, this: Ptr) -> u32 {
    let model = typed_call!(
        super::FAMILY,
        0x0057_1630,
        tes_object_refr_get_tes_model(e, this)
    );
    if model == 0 {
        return 0;
    }
    e.vcall(model, 0x14, &args![]).u32()
}

// Typed from 00571600
pub fn tes_object_refr_get_model_bound_size(e: &mut Engine, this: Ptr) -> f32 {
    if base_form(e, this.addr()) == 0 {
        return 0.0;
    }
    let base = base_form(e, this.addr());
    typed_call!(
        crate::forms::FAMILY,
        0x0050_ebf0,
        crate::forms::object::bound_size(e, crate::word_as(base))
    )
}

// Typed from 00571630
pub fn tes_object_refr_get_tes_model(e: &mut Engine, this: Ptr) -> u32 {
    let me = this.addr();
    let extra = extra_list(e, me);
    let mut model = typed_call!(
        crate::extra_data::FAMILY,
        0x0042_e250,
        crate::extra_data::more_setters::model_swap(e, crate::word_as(extra))
    );
    if model == 0 && base_form(e, me) != 0 {
        let base = base_form(e, me);
        if form_type(e, base) == 0x28 {
            let weapon = base_form(e, me);
            let extra = extra_list(e, me);
            if (typed_call!(
                crate::extra_data::FAMILY,
                0x0042_e560,
                crate::extra_data::more_setters::weapon_mod_flags(e, crate::word_as(extra))
            ) != 0)
            {
                let extra = extra_list(e, me);
                let flags = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_e560,
                    crate::extra_data::more_setters::weapon_mod_flags(e, crate::word_as(extra))
                );
                model = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0052_2df0,
                    crate::forms::impact_records::select_model_for_mods(
                        e,
                        crate::word_as(weapon),
                        crate::word_as(u32::from(flags)),
                        crate::word_as(0u32)
                    )
                ; words weapon, u32::from(flags), 0u32))
                .u32();
            } else {
                model = { let arg0 = weapon; engine_core::typed_call!(crate::forms::FAMILY, 0x0052_2d80, crate::forms::impact_records::world_model_path(e, crate::word_as(arg0)); registers arg0) }.u32();
            }
        } else {
            let base = base_form(e, me);
            model = e
                .call(
                    0x00ec_43fb,
                    &args![base, 0u32, 0x0118_3108u32, 0x0118_31e8u32, 0u32],
                )
                .u32();
        }
    }
    if model == 0 {
        let base = base_form(e, me);
        let biped_form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_0db0,
            crate::forms::biped::model_of(e, crate::word_as(base))
        )
        .addr();
        if biped_form != 0 {
            let mut sex = 0u32;
            let owner = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_7790,
                crate::cell_refs::refr_ownership::owner(e, crate::word_as(me))
            );
            if owner != 0 && form_type(e, owner) == 0x2a {
                sex = engine_core::abi::RetVal::into_ret(typed_call!(
                    crate::forms::FAMILY,
                    0x005f_0cc0,
                    crate::forms::actor_base::get_sex(e, crate::word_as(owner))
                ))
                .u32();
            }
            model = typed_call!(
                crate::forms::FAMILY,
                0x0048_1110,
                crate::forms::components::tes_biped_model_form_get_world_tes_model_ov2(
                    e,
                    crate::word_as(biped_form),
                    crate::word_as(sex)
                )
            );
        }
    }
    model
}
