//! `TaskQueueInterface::TaskUnpackFunc` (`0087b990`): runs one task other threads queued for the main
//! thread.

use engine_core::prelude::*;
use engine_core::{args, entry, typed_call, AbiFn};

/// The dispatcher calls the original vector constructor; do not substitute
/// stores because its return and memory effects belong to another unit.
fn unpack_vector(e: &mut Engine, task: Ptr, output: Ptr) {
    let x = x87_quiet(e.mem.f32(task.addr() + 8));
    let y = x87_quiet(e.mem.f32(task.addr() + 12));
    let z = x87_quiet(e.mem.f32(task.addr() + 16));
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, output, x, y, z)
    );
}

fn unpack_script_task(e: &mut Engine, task: Ptr) {
    let object = typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(e.mem.u32(task.addr() + 8)))
    )
    .into_ret()
    .u32();
    if object == 0 {
        return;
    }
    match e.mem.u32(task.addr() + 4) {
        0x1007 | 0x1009 => {
            let axis = e.mem.u8(task.addr() + 12);
            let value = x87_quiet(e.mem.f32(task.addr() + 16));
            if e.mem.u32(task.addr() + 4) == 0x1007 {
                typed_call!(
                    crate::scripts::FAMILY,
                    0x005c_0740,
                    crate::scripts::streams::script_set_pos_base(
                        e,
                        crate::word_as(object),
                        crate::word_as(axis),
                        crate::word_as(value)
                    )
                );
            } else {
                typed_call!(
                    crate::scripts::FAMILY,
                    0x005c_0b10,
                    crate::scripts::quest_commands::script_set_angle_base(
                        e,
                        crate::word_as(object),
                        crate::word_as(axis),
                        crate::word_as(value)
                    )
                );
            }
        }
        0x113c | 0x1156 | 0x116c => {
            let value = x87_quiet(e.mem.f32(task.addr() + 12));
            match e.mem.u32(task.addr() + 4) {
                0x113c => {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x005c_1c10,
                        crate::cell_refs::methods::tes_object_refr_set_scale(
                            e,
                            crate::word_as(object),
                            crate::word_as(value)
                        )
                    );
                }
                0x1156 => {
                    typed_call!(
                        crate::scripts::FAMILY,
                        0x005d_3c20,
                        crate::scripts::commands::fn_005d3c20(
                            e,
                            crate::word_as(object),
                            crate::word_as(value)
                        )
                    );
                }
                _ => {
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x005d_4c20,
                        crate::dispatch::forward::tesscriptfunctions_call_slot_144(
                            e,
                            crate::word_as(object),
                            crate::word_as(value)
                        )
                    );
                }
            }
        }
        0x109e | 0x124f => {
            let target = typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(e.mem.u32(task.addr() + 12)))
            )
            .into_ret()
            .u32();
            let x = x87_quiet(e.mem.f32(task.addr() + 16));
            let y = x87_quiet(e.mem.f32(task.addr() + 20));
            let z = x87_quiet(e.mem.f32(task.addr() + 24));
            let fade = u32::from(e.mem.u32(task.addr() + 4) == 0x124f);
            let use_fade = e.vcall(object, 0x100, &[]).u8() != 0
                && object != e.global::<u32>(0x011dea3c)
                && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, object)) != 0
                && typed_call!(
                    crate::ai::FAMILY,
                    0x0093_1850,
                    crate::ai::mobile_object::current_process_type(e, crate::word_as(object))
                )
                .into_ret()
                .u32()
                    == 0
                && e.vcall(object, 0x420, &[]).f64() > e.global::<f64>(0x01012060)
                && (fade as f64) > e.global::<f64>(0x01012060);
            if use_fade {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, object));
                typed_call!(
                    crate::ai::FAMILY,
                    0x008f_e9e0,
                    crate::ai::process_actions::high_process_fade_out_and_move(
                        e,
                        crate::word_as(process),
                        crate::word_as(object),
                        crate::word_as(target),
                        crate::word_as(x),
                        crate::word_as(y),
                        crate::word_as(z)
                    )
                );
            } else {
                typed_call!(
                    crate::scripts::FAMILY,
                    0x005c_cb20,
                    crate::scripts::commands::c::script_move_to_function_base(
                        e,
                        crate::word_as(object),
                        crate::word_as(target),
                        crate::word_as(x),
                        crate::word_as(y),
                        crate::word_as(z)
                    )
                );
            }
        }
        0x11df => {
            let target = typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(e.mem.u32(task.addr() + 12)))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::scripts::FAMILY,
                0x005d_9bc0,
                crate::scripts::quest_commands::blend_face(
                    e,
                    crate::word_as(object),
                    crate::word_as(target),
                    crate::word_as(e.mem.u32(task.addr() + 16))
                )
            );
        }
        _ => {}
    }
}

// Typed from 0087b990
/// `TaskQueueInterface::TaskUnpackFunc`: does the task its tag names. Tag 0xc runs on into 0xd;
/// 0x2b does nothing but for JIP LN NVSE's seam.
#[allow(clippy::too_many_lines)]
pub fn task_queue_interface_task_unpack_func(e: &mut Engine, task: Ptr) {
    let tag = e.mem.u32(task.addr());
    match tag {
        0 => {
            let value = x87_quiet(e.mem.f32(task.addr() + 4)) as f64;
            e.call(0x005b5e40, &args![0x01084064u32, value]);
        }
        1 => {
            e.call(
                0x005b5e40,
                &args![0x0108405cu32, e.mem.u32(task.addr() + 4)],
            );
        }
        2 => {
            let object = e.mem.u32(task.addr() + 4);
            e.with_stack(12, |e, vector| {
                unpack_vector(e, task, vector);
                typed_call!(
                    crate::shader::FAMILY,
                    0x00b5_53d0,
                    crate::shader::manager::set_emittance_recurse(
                        e,
                        crate::word_as(object),
                        crate::word_as(vector)
                    )
                );
            });
        }
        3 => {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_2390,
                crate::cell_refs::cell_walks::sync_actor_nodes_to_havok(
                    e,
                    crate::word_as(e.mem.u32(task.addr() + 4))
                )
            );
        }
        4 => {
            // The physics results applied to the scene graph (queued by `TES`'s update, `00453550`, through
            // `0087aa90`). The hitch log times its three steps (`engine_core::stage_time::havok_sync`: a clock read
            // at each, none with the log off or on another thread); the counts are the ones the code reads anyway.
            let mut timed = engine_core::stage_time::havok_sync();
            let mut actors = 0;
            if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, 0x011df244u32)) != 0 {
                let count =
                    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, 0x011df244u32));
                actors = count;
                e.with_stack(16, |e, descriptor| {
                    typed_call!(
                        crate::task_queue::FAMILY,
                        0x0087_cf10,
                        crate::task_queue::interface::fn_0087cf10(
                            e,
                            crate::word_as(descriptor),
                            crate::word_as(0x0087cfb0u32),
                            crate::word_as(0x011df244u32),
                            crate::word_as(count)
                        )
                    );
                    typed_call!(
                        crate::task_queue::FAMILY,
                        0x00c4_4c90,
                        crate::task_queue::parallel::split(
                            e,
                            crate::word_as(e.global::<u32>(0x01202df4)),
                            crate::word_as(descriptor)
                        )
                    );
                });
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0084_54f0,
                    crate::dispatch::refs::array_clear(
                        e,
                        crate::word_as(0x011df244u32),
                        crate::word_as(0u32)
                    )
                );
            }
            timed.actors(actors);
            let mut nodes = 0;
            if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, 0x011df1c4u32)) != 0 {
                e.with_stack(36, |e, array| {
                    typed_call!(
                        crate::task_queue::FAMILY,
                        0x0087_d1b0,
                        crate::task_queue::arrays::scrap_array_construct(e, crate::word_as(array))
                    );
                    typed_call!(
                        crate::task_queue::FAMILY,
                        0x0087_d030,
                        crate::task_queue::interface::fn_0087d030(e, crate::word_as(array))
                    );
                    let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array));
                    nodes = count;
                    let descriptor: Ptr = Ptr::new(array.addr() + 20);
                    typed_call!(
                        crate::task_queue::FAMILY,
                        0x0087_cf10,
                        crate::task_queue::interface::fn_0087cf10(
                            e,
                            crate::word_as(descriptor),
                            crate::word_as(0x0087cf50u32),
                            crate::word_as(array.addr()),
                            crate::word_as(count)
                        )
                    );
                    typed_call!(
                        crate::task_queue::FAMILY,
                        0x00c4_4c90,
                        crate::task_queue::parallel::split(
                            e,
                            crate::word_as(e.global::<u32>(0x01202df4)),
                            crate::word_as(descriptor)
                        )
                    );
                    typed_call!(
                        crate::task_queue::FAMILY,
                        0x0087_d230,
                        crate::task_queue::arrays::scrap_array_destruct(e, crate::word_as(array))
                    );
                });
            }
            timed.nodes(nodes);
            let gate = typed_call!(
                crate::game_update::FAMILY,
                0x0040_8d60,
                crate::game_update::readers::setting_byte(e, crate::word_as(0x011df1b8u32))
            )
            .into_ret()
            .u32();
            if e.mem.u8(gate) == 0 {
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_3900,
                    crate::game_update::tes_helpers::node_updates(
                        e,
                        crate::word_as(e.global::<u32>(0x011dea10))
                    )
                );
            }
            timed.end();
        }
        5 => {
            let object = e.mem.u32(task.addr() + 4);
            let was_zero = typed_call!(
                crate::task_queue::FAMILY,
                0x0087_ce50,
                crate::task_queue::interface::fn_0087ce50(
                    e,
                    crate::word_as(Ptr::<()>::new(object))
                )
            )
            .into_ret()
            .f64()
                == e.global::<f64>(0x01012060);
            typed_call!(
                crate::scene::FAMILY,
                0x0055_26f0,
                crate::scene::queue::update_geometries(e, crate::word_as(object))
            );
            if was_zero
                && typed_call!(
                    crate::task_queue::FAMILY,
                    0x0087_ce50,
                    crate::task_queue::interface::fn_0087ce50(
                        e,
                        crate::word_as(Ptr::<()>::new(object))
                    )
                )
                .into_ret()
                .f64()
                    > e.global::<f64>(0x01012060)
            {
                let reference = typed_call!(
                    crate::scene::FAMILY,
                    0x0056_f930,
                    crate::scene::helpers::reference_for_3d(e, crate::word_as(object))
                )
                .into_ret()
                .u32();
                let cell = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_7070,
                    crate::cell_refs::tes::tes_get_current_cell(
                        e,
                        crate::word_as(e.global::<u32>(0x011dea10))
                    )
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_a070,
                    crate::cell_refs::cell_updates::fn_0054a070(
                        e,
                        crate::word_as(cell),
                        crate::word_as(reference),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                );
            }
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1970,
                crate::dispatch::refs::release(e, crate::word_as(object))
            );
        }
        6 | 0x2f => {
            let object = e.mem.u32(task.addr() + 4);
            if tag == 6 {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_2790,
                    crate::cell_refs::cell_state::tes_object_cell_update_morph_controllers_only(
                        e,
                        crate::word_as(object)
                    )
                );
            } else {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_b0c0,
                    crate::cell_refs::methods::biped_anim_run_biped_3d_detach(
                        e,
                        crate::word_as(object)
                    )
                );
            }
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1970,
                crate::dispatch::refs::release(e, crate::word_as(object))
            );
        }
        7 => {
            let child = e.mem.u32(task.addr() + 4);
            let parent = e.mem.u32(task.addr() + 8);
            let attach = e.mem.u8(task.addr() + 12);
            let properties = e.mem.u8(task.addr() + 16);
            e.vcall(parent, 0xdc, &args![child, attach]);
            e.vcall(child, 0xd0, &[]);
            if properties != 0 {
                typed_call!(
                    crate::scene::FAMILY,
                    0x00a5_a040,
                    crate::scene::properties::update_properties(e, crate::word_as(child))
                );
            }
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1970,
                crate::dispatch::refs::release(e, crate::word_as(child))
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1970,
                crate::dispatch::refs::release(e, crate::word_as(parent))
            );
        }
        8 => {
            let object = e.mem.u32(task.addr() + 4);
            let parent = typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(object))
            )
            .into_ret()
            .u32();
            if parent != 0 {
                e.vcall(parent, 0xe8, &args![object]);
            }
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1970,
                crate::dispatch::refs::release(e, crate::word_as(object))
            );
        }
        9 => {
            let object = e.mem.u32(task.addr() + 4);
            let scene = typed_call!(
                crate::multibound::FAMILY,
                0x0045_0b80,
                crate::multibound::getters::shadow_scene_node(
                    e,
                    crate::word_as(e.mem.u32(task.addr() + 8))
                )
            )
            .into_ret()
            .u32();
            if scene != 0 {
                typed_call!(
                    crate::scene_node::FAMILY,
                    0x00b5_b1c0,
                    crate::scene_node::lists::remove_object(
                        e,
                        crate::word_as(scene),
                        crate::word_as(object)
                    )
                );
            }
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1970,
                crate::dispatch::refs::release(e, crate::word_as(object))
            );
        }
        10 => {
            let object = e.mem.u32(task.addr() + 4);
            e.with_stack(12, |e, update| {
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0043_d410,
                    crate::game_update::frame::update_data_new(
                        e,
                        crate::word_as(update),
                        crate::word_as(0.0f32),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                );
                typed_call!(
                    crate::scene::FAMILY,
                    0x00a5_9c60,
                    crate::scene::walk::update(e, crate::word_as(object), crate::word_as(update))
                );
            });
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1970,
                crate::dispatch::refs::release(e, crate::word_as(object))
            );
        }
        11 => {
            let actor = e.mem.u32(task.addr() + 4);
            let data = e.mem.u32(task.addr() + 8);
            let value = x87_quiet(e.mem.f32(data + 0x14));
            typed_call!(
                crate::ai::FAMILY,
                0x0088_e8d0,
                crate::ai::actor_p2_hit::hit_effects(
                    e,
                    crate::word_as(actor),
                    crate::word_as(value),
                    crate::word_as(data)
                )
            );
            if e.mem.u32(data) != 0 {
                let value = x87_quiet(e.mem.f32(data + 0x14));
                typed_call!(
                    crate::ai::FAMILY,
                    0x0088_fb00,
                    crate::ai::actor_p2_trap::weapon_hit_effects(
                        e,
                        crate::word_as(e.mem.u32(data)),
                        crate::word_as(value),
                        crate::word_as(data),
                        crate::word_as(actor)
                    )
                );
            }
            typed_call!(
                crate::task_queue::FAMILY,
                0x0087_cea0,
                crate::task_queue::interface::fn_0087cea0(e, crate::word_as(Ptr::<()>::new(data)))
            );
        }
        12 | 13 => {
            if tag == 12 {
                let object = e.mem.u32(task.addr() + 4);
                if e.vcall(object, 0x220, &[]).u8() != 0 {
                    e.vcall(object, 0x304, &[]);
                }
            }
            let object = e.mem.u32(task.addr() + 4);
            let value = x87_quiet(e.mem.f32(task.addr() + 8));
            let flag = e.mem.u8(task.addr() + 12);
            let collection: Ptr = typed_call!(
                crate::task_queue::FAMILY,
                0x0087_ce70,
                crate::task_queue::interface::fn_0087ce70(e)
            )
            .into_ret()
            .ptr();
            let iterator = typed_call!(
                crate::scene::FAMILY,
                0x004b_9ba0,
                crate::scene::maths::map_first(e, crate::word_as(collection))
            )
            .into_ret()
            .u32();
            e.with_stack(12, |e, state| {
                e.mem.set_u32(state.addr(), iterator);
                e.mem.set_u32(state.addr() + 4, 0);
                let mut found = false;
                while e.mem.u32(state.addr()) != 0 && !found {
                    e.mem.set_u32(state.addr() + 8, 0);
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x006b_7f20,
                        crate::pathing::navmesh_info_map::map_step(
                            e,
                            crate::word_as(collection),
                            crate::word_as(state),
                            crate::word_as(state.addr() + 8),
                            crate::word_as(state.addr() + 4)
                        )
                    );
                    found = e.mem.u32(state.addr() + 8) == object;
                }
                if found {
                    if e.vcall(object, 0x100, &[]).u8() != 0 {
                        e.vcall(object, 0x338, &args![value, 0.0f32, 0u32]);
                    } else {
                        e.vcall(object, 0x144, &args![value, flag]);
                    }
                }
            });
        }
        14 => {
            let actor = e.mem.u32(task.addr() + 4);
            let value_ptr = e.mem.u32(task.addr() + 8);
            let value = x87_quiet(e.mem.f32(value_ptr));
            typed_call!(
                crate::ai::FAMILY,
                0x0089_d900,
                crate::ai::actor_p3::actor_kill(
                    e,
                    crate::word_as(actor),
                    crate::word_as(e.mem.u32(actor + 0xc0)),
                    crate::word_as(value)
                )
            );
            let dismember = e.mem.u32(task.addr() + 12);
            if dismember != 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x008b_51b0,
                    crate::ai::actor_dismember::script_dismember(
                        e,
                        crate::word_as(actor),
                        crate::word_as(e.mem.u32(dismember + 4)),
                        crate::word_as(e.mem.u32(dismember)),
                        crate::word_as(e.mem.u32(dismember + 8))
                    )
                );
                typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_1030,
                    crate::draw_f::memory::operator_delete(e, crate::word_as(dismember))
                );
            }
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(value_ptr))
            );
        }
        15 => {
            typed_call!(
                crate::ai::FAMILY,
                0x0089_9200,
                crate::ai::actor_p3::fn_00899200(
                    e,
                    crate::word_as(e.mem.u32(task.addr() + 4)),
                    crate::word_as(e.mem.u8(task.addr() + 8)),
                    crate::word_as(e.mem.u8(task.addr() + 12))
                )
            );
        }
        16 => {
            let actor = e.mem.u32(task.addr() + 4);
            e.with_stack(12, |e, vector| {
                unpack_vector(e, task, vector);
                let force = x87_quiet(e.mem.f32(task.addr() + 20));
                if actor != 0
                    && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0
                {
                    let process =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                    e.vcall(
                        process,
                        0x418,
                        &args![
                            actor,
                            e.mem.u32(vector.addr()),
                            e.mem.u32(vector.addr() + 4),
                            e.mem.u32(vector.addr() + 8),
                            force
                        ],
                    );
                }
            });
        }
        17 => {
            let actor = e.mem.u32(task.addr() + 4);
            let data = e.mem.u32(task.addr() + 8);
            if actor != 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0089_a760,
                    crate::ai::actor_p3::actor_hit_me(
                        e,
                        crate::word_as(actor),
                        crate::word_as(data),
                        crate::word_as(0u32)
                    )
                );
            }
            typed_call!(
                crate::task_queue::FAMILY,
                0x0087_cea0,
                crate::task_queue::interface::fn_0087cea0(e, crate::word_as(Ptr::<()>::new(data)))
            );
        }
        18 => {
            let object = e.mem.u32(task.addr() + 4);
            if object != 0 {
                let effect = typed_call!(
                    crate::magic::FAMILY,
                    0x0081_b8e0,
                    crate::magic::magichiteffect::magic_hit_effect_instantiate_hit_effects(
                        e,
                        crate::word_as(object)
                    )
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::task_queue::FAMILY,
                    0x0087_ce80,
                    crate::task_queue::interface::fn_0087ce80(
                        e,
                        crate::word_as(Ptr::<()>::new(object)),
                        crate::word_as(effect)
                    )
                );
            }
        }
        19 => {
            let object = e.mem.u32(task.addr() + 4);
            if object != 0 {
                let reference = typed_call!(
                    crate::scene::FAMILY,
                    0x0056_f930,
                    crate::scene::helpers::reference_for_3d(e, crate::word_as(object))
                )
                .into_ret()
                .u32();
                let biped = if reference != 0 {
                    typed_call!(
                        crate::ai_queries::FAMILY,
                        0x008d_6f30,
                        crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
                    )
                    .into_ret()
                    .u32()
                } else {
                    0
                };
                let node = if biped != 0 {
                    typed_call!(
                        crate::game_update::FAMILY,
                        0x0045_43c0,
                        crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(biped))
                    )
                    .into_ret()
                    .u32()
                } else {
                    0
                };
                if node != 0 {
                    e.vcall(node, 0xd0, &args![object, 1u32, 1u32, 0u32, 0u32]);
                }
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_1970,
                    crate::dispatch::refs::release(e, crate::word_as(object))
                );
            }
        }
        20 => {
            let object = e.mem.u32(task.addr() + 4);
            if object != 0 {
                typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_a270,
                    crate::havok::display_streams::bhk_world_activate(
                        e,
                        crate::word_as(object),
                        crate::word_as(1u32),
                        crate::word_as(1u32),
                        crate::word_as(0u32)
                    )
                );
                typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_9ee0,
                    crate::havok::display_streams::bhk_world_remove_objects(
                        e,
                        crate::word_as(object),
                        crate::word_as(1u32),
                        crate::word_as(0u32)
                    )
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_1970,
                    crate::dispatch::refs::release(e, crate::word_as(object))
                );
            }
        }
        21 => {
            typed_call!(
                crate::refr_3d::FAMILY,
                0x0057_1760,
                crate::refr_3d::equip::fn_00571760(
                    e,
                    crate::word_as(e.mem.u32(task.addr() + 4)),
                    crate::word_as(e.mem.u32(task.addr() + 8))
                )
            );
        }
        22 => {
            let actor = e.mem.u32(task.addr() + 4);
            let weapon = e.mem.u32(task.addr() + 8);
            if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                if e.vcall(process, 0x148, &[]).u32() != 0 {
                    let process =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                    let entry = e.vcall(process, 0x148, &[]).u32();
                    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry)) == weapon {
                        typed_call!(
                            crate::refr_3d::FAMILY,
                            0x0057_1b50,
                            crate::refr_3d::equip::tes_object_refr_remove_weapon(
                                e,
                                crate::word_as(actor)
                            )
                        );
                        if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
                            let process =
                                typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                            e.vcall(process, 0x160, &args![0u32, 0u32, 0u32]);
                        }
                    }
                }
            }
        }
        23 => {
            e.vcall(e.mem.u32(task.addr() + 4), 0x1cc, &args![0u32, 0u32]);
        }
        24 => {
            typed_call!(
                crate::ai::FAMILY,
                0x008b_52a0,
                crate::ai::actor_limbs::limb_piece(
                    e,
                    crate::word_as(e.mem.u32(task.addr() + 4)),
                    crate::word_as(e.mem.u32(task.addr() + 8)),
                    crate::word_as(e.mem.u32(task.addr() + 12)),
                    crate::word_as(e.mem.u8(task.addr() + 12)),
                    crate::word_as(e.mem.u8(task.addr() + 16)),
                    crate::word_as(1u32),
                    crate::word_as(0u32)
                )
            );
        }
        25 | 26 => {
            let object = e.mem.u32(task.addr() + 4);
            let group = e.mem.u32(task.addr() + 8);
            let value = x87_quiet(e.mem.f32(task.addr() + 12));
            let water = typed_call!(
                crate::multibound::FAMILY,
                0x0070_ec90,
                crate::multibound::getters::word_at_64(
                    e,
                    crate::word_as(e.global::<u32>(0x011dea10))
                )
            )
            .into_ret()
            .u32();
            if tag == 25 {
                typed_call!(crate::cell_refs::FAMILY, 0x004e_5c80, crate::cell_refs::reference_queries::tes_water_system_add_tes_object_to_water_group(e, crate::word_as(water), crate::word_as(object), crate::word_as(group), crate::word_as(value)));
            } else {
                typed_call!(crate::cell_refs::FAMILY, 0x004e_5df0, crate::cell_refs::operations::tes_water_system_remove_tes_object_from_water_group(e, crate::word_as(water), crate::word_as(object), crate::word_as(group), crate::word_as(value)));
            }
        }
        27 | 28 => {
            let object = e.mem.u32(task.addr() + 4);
            let manager = typed_call!(
                crate::pathing::FAMILY,
                0x006c_0720,
                crate::pathing::obstacle_manager::instance(e)
            )
            .into_ret()
            .u32();
            if tag == 27 {
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006c_0dc0,
                    crate::pathing::obstacle_ops::door_opened(
                        e,
                        crate::word_as(manager),
                        crate::word_as(object)
                    )
                );
            } else {
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006c_0f10,
                    crate::pathing::obstacle_ops::on_door_close(
                        e,
                        crate::word_as(manager),
                        crate::word_as(object)
                    )
                );
            }
        }
        29 | 39 | 40 => {
            let object = e.mem.u32(task.addr() + 4);
            if object != 0 {
                match tag {
                    29 => {
                        typed_call!(
                            crate::ai::FAMILY,
                            0x008d_3fa0,
                            crate::ai::character::reset_3d(e, crate::word_as(object))
                        );
                    }
                    39 => {
                        typed_call!(
                            crate::ai::FAMILY,
                            0x008a_1a70,
                            crate::ai::actor_p3::actor_apply_critical_stage(
                                e,
                                crate::word_as(object)
                            )
                        );
                    }
                    _ => {
                        typed_call!(
                            crate::ai::FAMILY,
                            0x0088_7d00,
                            crate::ai::actor_p2_frame::reset_loaded_animations(
                                e,
                                crate::word_as(object)
                            )
                        );
                    }
                }
            }
        }
        30 | 38 => {
            let object = e.mem.u32(task.addr() + 4);
            let first = e.mem.u8(task.addr() + 8);
            let second = e.mem.u8(task.addr() + 12);
            if object != 0 {
                if tag == 30 {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_aec0,
                        crate::forms::bgsopencloseform::bgs_open_close_form_set_open_state(
                            e,
                            crate::word_as(object),
                            crate::word_as(first),
                            crate::word_as(second)
                        )
                    );
                } else {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x008a_7d50,
                        crate::ai::actor_ammo::trigger_pain(
                            e,
                            crate::word_as(object),
                            crate::word_as(first),
                            crate::word_as(second)
                        )
                    );
                }
            }
        }
        31 => unpack_script_task(e, task),
        32 => {
            typed_call!(
                crate::forms::FAMILY,
                0x0052_3150,
                crate::forms::weapon::fn_00523150(
                    e,
                    crate::word_as(e.mem.u32(task.addr() + 4)),
                    crate::word_as(e.mem.u32(task.addr() + 8))
                )
            );
        }
        33 => {
            let object = e.mem.u32(task.addr() + 4);
            e.with_stack(12, |e, vector| {
                unpack_vector(e, task, vector);
                if object != 0 {
                    e.vcall(object, 0x2a8, &args![vector]);
                }
            });
        }
        34 => {
            let object = e.mem.u32(task.addr() + 4);
            let motion = e.mem.u32(task.addr() + 8);
            if object != 0 {
                typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_a350,
                    crate::havok::display_streams::bhk_world_set_motion(
                        e,
                        crate::word_as(object),
                        crate::word_as(motion),
                        crate::word_as(1u32),
                        crate::word_as(0u32),
                        crate::word_as(1u32)
                    )
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_1970,
                    crate::dispatch::refs::release(e, crate::word_as(object))
                );
            }
        }
        35 => {
            let object = e.mem.u32(task.addr() + 4);
            let flag = e.mem.u8(task.addr() + 8);
            if object != 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x008a_5f20,
                    crate::ai::actor_alert::set_havok_weapon_mode(
                        e,
                        crate::word_as(object),
                        crate::word_as(flag)
                    )
                );
            }
        }
        36 | 37 => {
            let value = x87_quiet(e.mem.f32(task.addr() + 4));
            e.with_stack(12, |e, vector| {
                unpack_vector(e, task, vector);
                let x = e.mem.u32(vector.addr());
                let y = e.mem.u32(vector.addr() + 4);
                let z = e.mem.u32(vector.addr() + 8);
                if tag == 36 {
                    typed_call!(
                        crate::env::FAMILY,
                        0x0062_eb50,
                        crate::env::water_listener::play_splash_effects(
                            e,
                            crate::word_as(value),
                            crate::word_as(x),
                            crate::word_as(y),
                            crate::word_as(z)
                        )
                    );
                } else {
                    let water = typed_call!(
                        crate::multibound::FAMILY,
                        0x0070_ec90,
                        crate::multibound::getters::word_at_64(
                            e,
                            crate::word_as(e.global::<u32>(0x011dea10))
                        )
                    )
                    .into_ret()
                    .u32();
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004e_8510,
                        crate::cell_refs::water::tes_water_system_add_ripple(
                            e,
                            crate::word_as(water),
                            crate::word_as(x),
                            crate::word_as(y),
                            crate::word_as(z),
                            crate::word_as(value)
                        )
                    );
                }
            });
        }
        41 => {
            e.vcall(e.mem.u32(task.addr() + 4), 0x1fc, &args![0u32]);
        }
        // JIP LN NVSE's DoQueuedCmdCallHook (`InitJIPHooks`: `SafeWrite32(0x87CE34, ..)`, the jump
        // table's entry for tag 0x2B, which the exe leaves to the default: nothing): JIP's queued
        // command call (`QueuedCmdCall`). A seam while JIP is installed; nothing otherwise, as in
        // the exe.
        43 => {
            if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
                e.site(0x0087_ce34, &[task.addr()]);
            }
        }
        42 => {
            let object = typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(e.mem.u32(task.addr() + 4)))
            )
            .into_ret()
            .u32();
            if object != 0 && e.vcall(object, 0xf0, &[]).u8() != 0 {
                e.vcall(object, 0x1c0, &[]);
            }
        }
        44 => {
            let actor = e.mem.u32(task.addr() + 4);
            let controller = typed_call!(
                crate::ai::FAMILY,
                0x0093_06d0,
                crate::ai::mobile_object::char_controller(e, crate::word_as(actor))
            )
            .into_ret()
            .u32();
            if controller != 0 {
                let position = e.vcall(actor, 0x1f4, &[]).u32();
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_20e0,
                    crate::cell_refs::object_refr::bhk_character_controller_set_position(
                        e,
                        crate::word_as(controller),
                        crate::word_as(position)
                    )
                );
                let delta = typed_call!(
                    crate::scene::FAMILY,
                    0x0045_8b20,
                    crate::scene::frame::zero_vector(e)
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::magic::FAMILY,
                    0x0080_fb00,
                    crate::magic::magic_ball_projectile::fn_0080fb00(
                        e,
                        crate::word_as(controller),
                        crate::word_as(delta)
                    )
                );
                typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_10f0,
                    crate::scripts::fields::tesscriptfunctions_read_f32_at_544(
                        e,
                        crate::word_as(controller)
                    )
                );
                typed_call!(
                    crate::task_queue::FAMILY,
                    0x0087_cee0,
                    crate::task_queue::interface::fn_0087cee0(
                        e,
                        crate::word_as(Ptr::<()>::new(controller))
                    )
                );
                typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_e030,
                    crate::havok::character_controller::fn_00c6e030(e, crate::word_as(controller))
                );
            }
        }
        45 => {
            e.vcall(e.mem.u32(task.addr() + 4), 0x1c4, &[]);
        }
        46 => {
            let object = e.mem.u32(task.addr() + 4);
            if object != 0 {
                e.vcall(object, 0, &args![1u32]);
            }
        }
        48 => {
            typed_call!(
                crate::ai::FAMILY,
                0x0089_2460,
                crate::ai::actor_p3::actor_remove_picked_up_object_from_world(
                    e,
                    crate::word_as(e.mem.u32(task.addr() + 4)),
                    crate::word_as(e.mem.u8(task.addr() + 8))
                )
            );
        }
        49 => {
            let object = e.mem.u32(task.addr() + 4);
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_9fc0,
                crate::havok::display_streams::bhk_world_adjust_force_add_count(
                    e,
                    crate::word_as(object),
                    crate::word_as(e.mem.u8(task.addr() + 8)),
                    crate::word_as(e.mem.u8(task.addr() + 12)),
                    crate::word_as(e.mem.u8(task.addr() + 16))
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1970,
                crate::dispatch::refs::release(e, crate::word_as(object))
            );
        }
        _ => {}
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x0087_b990,
        task_queue_interface_task_unpack_func(Ptr)
    )]
}
