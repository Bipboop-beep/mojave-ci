//! Combat evasion. Start a flee request, then monitor its path until arrival or failure.
use super::combat_procedures::{controller, fail};
use super::{
    actor_life_state, actor_p6, actor_pathing, combat_procedures, combat_threat_map, fields, group,
    lifecycle, operations, FAMILY,
};
use crate::{cell_refs, dispatch, extra_data, forms, game_update, pathing, scene};
use engine_core::{
    args, entry,
    typed::leaf,
    typed_call,
    x87::{x87_quiet_bits, x87_store32},
    AbiFn, Engine, Ptr,
};

fn roster(e: &mut Engine, p: Ptr) -> Ptr {
    let owner = controller(e, p);
    Ptr::new(typed_call!(
        forms::FAMILY,
        0x004f_b070,
        forms::bgs_explosion::word_at_80(e, owner)
    ))
}
fn clear_goal(e: &mut Engine, request: Ptr) {
    typed_call!(
        dispatch::FAMILY,
        0x008d_f000,
        dispatch::forward::highprocess_forward_to_member(e, request)
    );
}
fn avoid(e: &mut Engine, p: Ptr, actor: Ptr, request: Ptr, base: Ptr, position: Ptr) -> Ptr {
    match e.mem.i32(p.addr() + 0x14) {
        10 | 12 => {
            let setting = typed_call!(
                game_update::FAMILY,
                0x0040_3e20,
                game_update::readers::setting_float(e, 0x011c_ea80u32)
            );
            let distance = x87_quiet_bits(e.mem.u32(setting));
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0050_7610,
                crate::forms::unplaced_a_004::set_float_b0(
                    e,
                    crate::word_as(request),
                    crate::word_as(distance)
                )
            );
            clear_goal(e, request);
            let group = roster(e, p);
            typed_call!(
                FAMILY,
                0x0098_95a0,
                group::avoid_nearby(e, group, actor, Ptr::NULL)
            )
        }
        14 => {
            let manager = Ptr::new(e.mem.u32(0x011f_1708));
            let owner = controller(e, p);
            typed_call!(
                FAMILY,
                0x0098_3970,
                operations::combat_dialogue_manager_start_dialogue(
                    e,
                    manager,
                    owner.addr(),
                    2u32,
                    5u32,
                    1u8
                )
            );
            let distance = x87_quiet_bits(e.mem.u32(0x0101_e704));
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0050_7610,
                crate::forms::unplaced_a_004::set_float_b0(
                    e,
                    crate::word_as(request),
                    crate::word_as(distance)
                )
            );
            let goal = base.byte_add(0x44);
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, goal.addr()));
            if typed_call!(
                FAMILY,
                0x008b_3840,
                actor_pathing::current_pathfinding_goal(e, actor, goal.addr())
            ) != 0
            {
                let location = base.byte_add(0x1c);
                let made = typed_call!(
                    crate::pathing::FAMILY,
                    0x006d_ce10,
                    crate::pathing::location::new_at_reference(
                        e,
                        crate::word_as(location),
                        crate::word_as(goal),
                        crate::word_as(actor)
                    )
                )
                .addr();
                typed_call!(
                    pathing::FAMILY,
                    0x006d_1bc0,
                    pathing::pathfind_accessors::set_embedded_location(e, request, Ptr::new(made))
                );
                typed_call!(
                    forms::FAMILY,
                    0x004f_f7e0,
                    forms::fields::write_save_game_vtable(e, location)
                );
            } else {
                clear_goal(e, request);
            }
            let timeout = f32::from_bits(x87_quiet_bits(e.mem.u32(0x0101_2054)));
            let manager = Ptr::new(e.mem.u32(0x011f_1958));
            let map = typed_call!(
                scene::FAMILY,
                0x0082_5c00,
                scene::frame::word_at_14(e, manager)
            );
            let nodes = typed_call!(
                FAMILY,
                0x009a_57a0,
                combat_threat_map::avoid_nodes(e, Ptr::new(map), position, actor, timeout)
            );
            let radius = f32::from_bits(x87_quiet_bits(e.mem.u32(0x0105_0b98)));
            let group = roster(e, p);
            typed_call!(
                FAMILY,
                0x0098_92a0,
                group::avoid_route(e, group, actor, position, radius, nodes, Ptr::NULL)
            )
        }
        _ => Ptr::NULL,
    }
}
fn begin(e: &mut Engine, p: Ptr, actor: Ptr, base: Ptr) {
    let position = base.byte_add(0x50);
    let request = base.byte_add(0x5c);
    let from = e.vcall(actor.addr(), 0x1f4, &[]).u32();
    super::combat_utilities::copy_point(e, from, position.addr());
    typed_call!(
        pathing::FAMILY,
        0x006e_5390,
        pathing::requests::flee_new(e, request.cast())
    );
    typed_call!(
        pathing::FAMILY,
        0x006e_29f0,
        pathing::requests::fill_from_actor(e, request, actor.addr())
    );
    let heading = f32::from_bits(x87_store32(
        e.vcall(actor.addr(), 0x2bc, &args![0u32]).f64(),
    ));
    typed_call!(
        pathing::FAMILY,
        0x006e_2bb0,
        pathing::requests::set_initial_heading(e, request, heading)
    );
    if e.vcall(actor.addr(), 0x21c, &[]).bool() {
        let object = typed_call!(
            extra_data::FAMILY,
            0x0041_81e0,
            extra_data::access::save_form(e, actor.addr())
        );
        let flag = e.vcall(object + 0x30, 0x28, &[]).u8();
        typed_call!(
            pathing::FAMILY,
            0x006e_2b50,
            pathing::requests::set_cant_open_doors(e, request, flag)
        );
    }
    let nodes = avoid(e, p, actor, request, base, position);
    typed_call!(
        pathing::FAMILY,
        0x006d_61e0,
        pathing::pathfind_cover_objects::set_avoid_node_array(e, request, nodes.addr())
    );
    typed_call!(
        FAMILY,
        0x008a_d8f0,
        actor_life_state::set_byte_9b(e, request, 1u8)
    );
    if typed_call!(
        FAMILY,
        0x008b_b630,
        actor_p6::set_pathfinding_flee(e, actor, request.addr())
    ) == 0
    {
        fail(e, p, 0x0109_1a08);
    } else {
        e.mem.set_u32(p.addr() + 0x10, 1);
        typed_call!(
            FAMILY,
            0x0099_6e20,
            operations::combat_procedure_set_move_mode(e, p, 3u32)
        );
    }
    typed_call!(
        pathing::FAMILY,
        0x006d_ad70,
        pathing::pathfind_solvers_a::request_base_destruct(e, request)
    );
}
fn valid(e: &mut Engine, actor: Ptr) -> bool {
    typed_call!(FAMILY, 0x008b_3960, actor_pathing::is_path_valid(e, actor)) != 0
}
// Typed from 009d5b90
pub fn update(e: &mut Engine, p: Ptr) {
    e.with_stack(0x130, |e, base| {
        let actor = Ptr::new(typed_call!(
            FAMILY,
            0x0099_6de0,
            operations::combat_procedure_get_attacker(e, p)
        ));
        let owner = controller(e, p);
        let state = typed_call!(
            cell_refs::FAMILY,
            0x0058_6150,
            cell_refs::records::get_tes_world_space_p_music_type(e, owner)
        );
        match e.mem.u32(p.addr() + 16) {
            0 => begin(e, p, actor, base),
            1 => {
                if typed_call!(
                    FAMILY,
                    0x008b_3b90,
                    actor_pathing::is_pathing_failed(e, actor)
                ) != 0
                {
                    if !valid(e, actor) && e.mem.u32(p.addr() + 0x14) == 12 {
                        typed_call!(
                            FAMILY,
                            0x009a_1280,
                            combat_procedures::combat_state_boost_confidence(e, state, 0u8)
                        );
                    }
                    typed_call!(
                        FAMILY,
                        0x009a_0680,
                        lifecycle::combatstate_update_operator_delete(e, state)
                    );
                    let reason = if valid(e, actor) {
                        0x0109_19e8
                    } else {
                        0x0109_19c8
                    };
                    fail(e, p, reason);
                } else if typed_call!(
                    FAMILY,
                    0x008b_3bb0,
                    actor_pathing::is_pathing_complete(e, actor)
                ) != 0
                {
                    let kind = e.mem.u32(p.addr() + 0x14);
                    let location = typed_call!(
                        cell_refs::FAMILY,
                        0x0057_5650,
                        cell_refs::operations::tes_object_refr_get_world_location(
                            e,
                            actor,
                            base.byte_add(12)
                        )
                    );
                    typed_call!(
                        FAMILY,
                        0x0099_aa10,
                        operations::combatstate_invoke_controller_group(
                            e,
                            state,
                            location.addr(),
                            kind
                        )
                    );
                    typed_call!(
                        FAMILY,
                        0x009c_aae0,
                        fields::combatprocedureactivateobject_write_u32_at_8(e, p)
                    );
                }
            }
            _ => {}
        }
    });
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x009d_5b90, update(Ptr))]
}
