//! Combat decisions, movement and debug output for the melee attack procedure.

use super::combat_procedures::{combat_state, controller, position};
use super::{
    actor_frame, actor_p3, actor_pathing, actor_steps, combat_procedures, combat_utilities, fields,
    lifecycle, methods, operations, FAMILY,
};
use crate::{
    ai_queries, animation, cell_refs, crt, forms, game_update, interface, pathing, scene, scripts,
};
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed::leaf, typed_call, AbiFn, Engine, Ptr};

fn attacker(e: &mut Engine, procedure: Ptr) -> u32 {
    typed_call!(
        FAMILY,
        0x0099_6de0,
        operations::combat_procedure_get_attacker(e, procedure)
    )
}

fn style(e: &mut Engine, procedure: Ptr) -> Ptr {
    let owner = controller(e, procedure);
    Ptr::new(typed_call!(
        FAMILY,
        0x0098_0070,
        fields::combatcontroller_read_u32_at_f4(e, owner)
    ))
}

// Typed from 009cf420
/// Check the signed overall score before consulting the directional chances.
/// Unrecognized actions only need the overall score.
pub fn allows_power_attack(e: &mut Engine, procedure: Ptr, action: u32) -> bool {
    attacker(e, procedure);
    let initial = style(e, procedure);
    let score = typed_call!(
        cell_refs::FAMILY,
        0x0055_24b0,
        cell_refs::fields::tesobjectcell_read_u8_at_8c(e, initial)
    ) as i8;
    if f64::from(score).partial_cmp(&e.global::<f64>(0x0101_2060))
        != Some(std::cmp::Ordering::Greater)
    {
        return false;
    }
    let rules = style(e, procedure);
    if !typed_call!(
        FAMILY,
        0x0099_28c0,
        methods::combatmanager_get_step(e, rules, 1u32)
    ) || !(0x5c..=0x60).contains(&action)
    {
        return true;
    }
    let current = style(e, procedure);
    let chance = match action {
        0x5c => typed_call!(
            interface::FAMILY,
            0x0073_cb80,
            interface::caravan_menu::fn_0073cb80(e, current)
        ),
        0x5d => typed_call!(
            forms::FAMILY,
            0x0050_5c00,
            forms::fields::read_u8_at_99(e, current)
        ),
        0x5e => typed_call!(
            forms::FAMILY,
            0x0050_5c20,
            forms::fields::read_u8_at_9a(e, current)
        ),
        0x5f => typed_call!(
            pathing::FAMILY,
            0x006a_9560,
            pathing::search_variants::allow_incomplete_path(e, current)
        ),
        _ => typed_call!(
            FAMILY,
            0x009e_8670,
            fields::detailedactorpathhandler_read_u8_at_9c(e, current)
        ),
    };
    (chance as i8) > 0
}

// Blocking

fn target(e: &mut Engine, p: Ptr) -> u32 {
    typed_call!(
        FAMILY,
        0x0099_6e00,
        operations::combat_procedure_get_target(e, p)
    )
}

fn blocking_state(e: &mut Engine, p: Ptr) -> bool {
    typed_call!(scene::FAMILY, 0x0082_5c00, scene::frame::word_at_14(e, p)) == 1
}

fn animation_of(e: &mut Engine, p: Ptr) -> Ptr {
    let actor = attacker(e, p);
    Ptr::new(e.vcall(actor, 0x1e4, &[]).u32())
}

fn block_sequence(e: &mut Engine, p: Ptr) -> Ptr {
    let animation = animation_of(e, p);
    typed_call!(
        animation::FAMILY,
        0x0049_1040,
        animation::anim_object::current_sequence_of_group(e, animation, 2u32)
    )
}

fn sequence_busy(e: &mut Engine, p: Ptr) -> bool {
    // Each animation callback may replace the actor or its sequence.
    if animation_of(e, p).addr() == 0 || block_sequence(e, p).addr() == 0 {
        return false;
    }
    let current = block_sequence(e, p);
    typed_call!(
        FAMILY,
        0x0080_41a0,
        actor_frame::generic_location(e, current)
    ) != 1
}

fn blocked(e: &mut Engine, actor: Ptr) -> bool {
    typed_call!(FAMILY, 0x0089_4d60, actor_steps::is_blocking(e, actor))
}

fn unblock(e: &mut Engine, actor: Ptr) {
    typed_call!(FAMILY, 0x0089_4cc0, actor_steps::set_block(e, actor, 0u8));
}

fn decide_again(e: &mut Engine, p: Ptr) {
    typed_call!(
        FAMILY,
        0x009c_f6d0,
        lifecycle::combatprocedureattackmelee_initialize_e_combat_state(e, p, 3u32)
    );
}

fn controller_blocks(e: &mut Engine, owner: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x0098_1900,
        lifecycle::combatcontroller_query_p_combat_state(e, owner)
    ) != 0
}

fn action(e: &mut Engine, actor: Ptr) -> i32 {
    typed_call!(FAMILY, 0x008a_7570, actor_steps::anim_action(e, actor))
}

fn target_busy(e: &mut Engine, actor: Ptr) -> bool {
    e.vcall(actor.addr(), 0x234, &[]).bool()
        || e.vcall(actor.addr(), 0x230, &[]).bool()
        || typed_call!(
            cell_refs::FAMILY,
            0x0043_7bd0,
            cell_refs::methods::extradataobjects_test_reference_kind(e, actor)
        )
        || typed_call!(
            cell_refs::FAMILY,
            0x0057_9670,
            cell_refs::methods::tesobjectrefr_get_offset_3(e, actor)
        )
        || typed_call!(
            cell_refs::FAMILY,
            0x0043_7bf0,
            cell_refs::methods::extradataobjects_test_reference_kind_2(e, actor)
        )
}

fn distances(e: &mut Engine, p: Ptr) -> (f32, f32) {
    let facing = typed_call!(
        FAMILY,
        0x009c_fd20,
        combat_procedures::get_facing_target_distance(e, p); inline
    );
    let reach = typed_call!(
        FAMILY,
        0x009c_e560,
        combat_procedures::get_current_attack_reach(e, p); inline
    );
    (facing, reach)
}

fn should_release(e: &mut Engine, p: Ptr, actor: Ptr, enemy: Ptr) -> bool {
    if enemy.addr() == 0 {
        return true;
    }
    let attacking = typed_call!(FAMILY, 0x0089_4900, actor_steps::is_attacking(e, enemy));
    let swinging = action(e, enemy) == 4;
    let defended = e.vcall(enemy.addr(), 0x428, &[]).u32() != 0 && {
        let owner = Ptr::new(e.vcall(enemy.addr(), 0x428, &[]).u32());
        controller_blocks(e, owner)
    };
    let (facing, reach) = distances(e, p);
    let busy = target_busy(e, enemy);
    if x87_load32(reach.to_bits()) < x87_load32(facing.to_bits()) || busy || swinging || defended {
        return true;
    }
    let draw = typed_call!(
        forms::FAMILY,
        0x0048_7f50,
        forms::leveled_list::random_number(e)
    );
    (draw % 100 < 5 && !attacking) || !blocked(e, actor)
}

// Typed from 009cd150
/// Release both the actor and controller block when the target stops posing a threat.
pub fn reconsider_block(e: &mut Engine, p: Ptr) {
    if sequence_busy(e, p) {
        return;
    }
    let actor = Ptr::new(attacker(e, p));
    let enemy = Ptr::new(target(e, p));
    let owner = controller(e, p);
    if !controller_blocks(e, owner) && !blocking_state(e, p) {
        return;
    }
    if !should_release(e, p, actor, enemy) {
        return;
    }
    if blocked(e, actor) {
        unblock(e, actor);
    }
    let owner = controller(e, p);
    typed_call!(
        FAMILY,
        0x0098_18e0,
        lifecycle::combatcontroller_invoke_p_combat_state_4(e, owner, 0u8)
    );
    if blocking_state(e, p) {
        decide_again(e, p);
    }
}

// Typed from 009ccfb0
/// A broken item ends a block. Recoil also runs the next combat state immediately.
pub fn update_block(e: &mut Engine, p: Ptr) {
    if !blocking_state(e, p) {
        return;
    }
    let actor = attacker(e, p);
    let enemy = target(e, p);
    if !blocked(e, Ptr::new(actor)) {
        decide_again(e, p);
    }
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    let item = e.vcall(process, 0x148, &[]).u32();
    if item == 0 {
        return;
    }
    let busy = sequence_busy(e, p);
    let health = typed_call!(
        forms::FAMILY,
        0x004b_cdb0,
        forms::component_queries::item_change_get_item_health(e, Ptr::new(item), false)
    );
    let broken = x87_load32(health.to_bits()) <= e.global::<f64>(0x0101_2060);
    if broken && !busy {
        unblock(e, Ptr::new(actor));
        decide_again(e, p);
        return;
    }
    let recoil = enemy != 0 && action(e, Ptr::new(enemy)) == 8;
    if busy {
        return;
    }
    if recoil {
        unblock(e, Ptr::new(actor));
        decide_again(e, p);
        typed_call!(
            FAMILY,
            0x009c_f570,
            combat_procedures::combatprocedureattackmelee_invoke_get_target(e, p); inline
        );
    } else {
        typed_call!(FAMILY, 0x009c_d150, reconsider_block(e, p); inline);
    }
}

// Debug text

const EMPTY: u32 = 0x0101_1584;

fn timer_values(e: &mut Engine, timer: Ptr) -> (f64, f64) {
    let duration = typed_call!(
        pathing::FAMILY,
        0x006b_9130,
        pathing::search::second_float(e, timer.cast())
    );
    let elapsed = typed_call!(
        cell_refs::FAMILY,
        0x0043_5e00,
        cell_refs::reference_updates::extradataobjects_query(e, timer)
    );
    (f64::from(elapsed), duration)
}

fn timer_label(e: &mut Engine, buffer: u32, timer: Ptr, movement: Option<u32>) {
    let (elapsed, duration) = timer_values(e, timer);
    let words = if let Some(flags) = movement {
        let direction = match (flags & 15).trailing_zeros() {
            0 => 0x0109_0e78u32,
            1 => 0x0109_0e6c,
            2 => 0x0109_0e64,
            3 => 0x0109_0e5c,
            _ => EMPTY,
        };
        args![buffer, 100u32, 0x0109_0e4cu32, direction, elapsed, duration]
    } else {
        args![buffer, 100u32, 0x0109_0e40u32, elapsed, duration]
    };
    e.call(0x0040_6d00, &words);
}

fn attack_label(action: u32) -> u32 {
    match action {
        0x1a => 0x0109_0cb8,
        0x20 => 0x0109_0cb0,
        0x5c => 0x0109_0e20,
        0x5d => 0x0109_0e10,
        0x5e => 0x0109_0e04,
        0x5f => 0x0109_0df8,
        0x60 => 0x0109_0dec,
        _ => EMPTY,
    }
}

fn movement_label(e: &mut Engine, limits: Ptr, mask: u16) -> u32 {
    if typed_call!(
        FAMILY,
        0x009c_dde0,
        super::records::get_combat_movement_restrictions_s_restricted_moves(e, limits, mask)
    ) {
        0x0101_7b68
    } else {
        0x0101_7b64
    }
}

// Typed from 009cf700
/// Write maneuver, combat and movement information to the debug text sink.
/// Printing may change the state, so read each name just before emitting it.
pub fn display_melee_state(e: &mut Engine, p: Ptr, text: u32, x: u32, y: u32) {
    e.with_stack(0x80, |e, frame| {
        let buffer = frame.addr() + 8;
        let actor = Ptr::new(attacker(e, p));
        let flags = typed_call!(FAMILY, 0x0088_46e0, actor_frame::mover_flags(e, actor));
        let empty = e.mem.u8(EMPTY);
        e.mem.set_u8(buffer, empty);
        typed_call!(
            crt::FAMILY,
            0x00ec_61c0,
            crt::mem::memset(e, buffer + 1, 0u32, 99u32)
        );
        match e.mem.u32(p.addr() + 0x10) {
            1 => timer_label(e, buffer, p.byte_add(0x28), None),
            2 => timer_label(e, buffer, p.byte_add(0x28), Some(flags)),
            _ => e.mem.set_u8(buffer, 0),
        }
        let maneuver = e.mem.u32(p.addr() + 0x10);
        let name = e
            .mem
            .u32(0x011a_5aa4u32.wrapping_add(maneuver.wrapping_mul(4)));
        e.vcall(text, 0x14, &args![x, y, 0x0109_0e30u32, name, buffer]);
        match e.mem.u32(p.addr() + 0x14) {
            0 => {
                let label = Ptr::new(attack_label(e.mem.u32(p.addr() + 0x1c)));
                typed_call!(
                    crt::FAMILY,
                    0x0040_6d30,
                    crt::game_wrappers::strcpy_s(e, Ptr::new(buffer), 100u32, label)
                );
            }
            2 => timer_label(e, buffer, p.byte_add(0x20), None),
            _ => e.mem.set_u8(buffer, 0),
        }
        let timer = p.byte_add(0x48);
        if typed_call!(
            FAMILY,
            0x0097_fa50,
            super::process_actions::combatcontroller_get_step(e, timer)
        ) {
            let (elapsed, duration) = timer_values(e, timer);
            e.vcall(text, 0x14, &args![x, y, 0x0109_0dc8u32, elapsed, duration]);
        }
        let state = e.mem.u32(p.addr() + 0x14);
        let name = e
            .mem
            .u32(0x011a_5ab8u32.wrapping_add(state.wrapping_mul(4)));
        e.vcall(text, 0x14, &args![x, y, 0x0109_0db8u32, name, buffer]);
        let limits = p.byte_add(0x64);
        if typed_call!(
            forms::FAMILY,
            0x004a_8ae0,
            forms::actor_base_data::fatigue(e, limits.addr())
        ) != 0
            && !typed_call!(
                FAMILY,
                0x008b_3bd0,
                super::actor_update::is_pathing(e, actor)
            )
        {
            let [back, forward, right, left] =
                [2, 1, 8, 4].map(|mask| movement_label(e, limits, mask));
            e.vcall(
                text,
                0x14,
                &args![x, y, 0x0109_0d8cu32, left, right, forward, back],
            );
        }
        if typed_call!(FAMILY, 0x0093_73f0, super::movement::byte_at_0(e, limits)) != 0 {
            e.vcall(text, 0x14, &args![x, y, 0x0109_0d70u32]);
        }
    });
}

// Movement goals

fn setting(e: &mut Engine, id: u32) -> u32 {
    let value = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, id)
    );
    e.mem.u32(value)
}

struct MeleePath {
    actor: Ptr,
    enemy: Ptr,
    request: Ptr,
    location: Ptr,
}

impl MeleePath {
    fn build(&self, e: &mut Engine, goal: Ptr, cell: u32, world: u32, radius: f32, avoid: u32) {
        let actor = self.actor;
        let request = self.request.addr();
        let point = goal.addr();
        typed_call!(
            FAMILY,
            0x008b_3880,
            actor_pathing::build_request(e, actor, request, point, cell, world, radius, avoid)
        );
    }

    fn via_enemy(&self, e: &mut Engine, procedure: Ptr) {
        let mut radius = f32::from_bits(x87_quiet_bits(e.mem.u32(0x0101_7b78)));
        let owner = controller(e, procedure);
        let state = typed_call!(
            cell_refs::FAMILY,
            0x0058_6150,
            cell_refs::records::get_tes_world_space_p_music_type(e, owner)
        );
        if typed_call!(FAMILY, 0x0097_f2f0, fields::read_u8_at_70(e, state)) != 0 {
            let reach = typed_call!(
                FAMILY,
                0x009c_e560,
                combat_procedures::get_current_attack_reach(e, procedure); inline
            );
            radius = typed_call!(
                FAMILY,
                0x009a_6830,
                combat_utilities::facing::compute_face_target_distance(
                    e, self.actor, self.enemy, reach
                )
            );
        }
        let world = typed_call!(
            cell_refs::FAMILY,
            0x0057_5d70,
            cell_refs::reference_streams::tes_object_refr_get_world_space(e, self.enemy)
        );
        let cell = typed_call!(
            ai_queries::FAMILY,
            0x008d_6f30,
            ai_queries::queries::word_at_40(e, self.enemy.addr())
        );
        let goal = position(e, self.enemy);
        self.build(e, goal, cell, world, radius, 0);
    }

    fn via_point(&self, e: &mut Engine, holder: Ptr, node: Ptr, out: Ptr) {
        let block = typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, 24u32));
        let array = if block == 0 {
            0
        } else {
            typed_call!(
                pathing::FAMILY,
                0x006e_3850,
                pathing::requests::avoid_array_derived_new(e, Ptr::new(block))
            )
            .addr()
        };
        typed_call!(
            pathing::FAMILY,
            0x006b_37b0,
            pathing::smoother_pov::holder_new(e, holder, array)
        );
        let cost = f32::from_bits(setting(e, 0x011c_f120));
        let radius = f32::from_bits(setting(e, 0x011c_f4e0));
        let enemy_point = position(e, self.enemy);
        let obstacle = typed_call!(
            pathing::FAMILY,
            0x0069_15d0,
            pathing::navmesh::avoid_node_base_new(e, node.cast(), enemy_point, radius, cost)
        );
        let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder.addr()));
        typed_call!(
            FAMILY,
            0x0090_5450,
            super::process_tasks::bs_simple_array_pathing_avoid_node_add(
                e,
                Ptr::new(list),
                obstacle.cast()
            )
        );
        let avoid = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder.addr()));
        let distance = f32::from_bits(x87_quiet_bits(e.mem.u32(0x0101_712c)));
        let world = typed_call!(
            pathing::FAMILY,
            0x0044_1110,
            pathing::location::world_space(e, self.location.cast())
        );
        let cell = typed_call!(
            pathing::FAMILY,
            0x006d_d4f0,
            pathing::location::cell(e, self.location.cast())
        );
        let goal = typed_call!(
            scripts::FAMILY,
            0x005c_3420,
            scripts::quest_commands::copy_position_words(e, self.location, out)
        );
        self.build(e, goal, cell, world, distance, avoid);
        typed_call!(
            pathing::FAMILY,
            0x006b_37e0,
            pathing::smoother_pov::holder_drop(e, holder)
        );
    }
}

// Typed from 009ce5b0
/// Prefer the requested point when it is valid and visible. Otherwise move toward
/// the target itself, using the combat state's desired facing distance.
pub fn path_to_melee_point(e: &mut Engine, p: Ptr, point: u32) {
    e.with_stack(0x140, |e, frame| {
        let path = MeleePath {
            actor: Ptr::new(attacker(e, p)),
            enemy: Ptr::new(target(e, p)),
            request: frame.byte_add(0x54),
            location: frame.byte_add(0x108),
        };
        typed_call!(
            pathing::FAMILY,
            0x006e_2420,
            pathing::requests::request_construct(e, path.request)
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x006d_ce10,
            crate::pathing::location::new_at_reference(
                e,
                crate::word_as(path.location),
                crate::word_as(point),
                crate::word_as(path.actor)
            )
        );
        let radius = typed_call!(FAMILY, 0x008b_e1b0, super::actor_p6b::radius(e, path.actor));
        let valid = typed_call!(
            crate::pathing::FAMILY,
            0x006d_ed70,
            crate::pathing::location::is_valid_location(
                e,
                crate::word_as(path.location),
                crate::word_as(radius)
            )
        );
        if valid && {
            let at = position(e, path.enemy);
            typed_call!(
                FAMILY,
                0x009a_7940,
                combat_utilities::los::calculate_los(
                    e,
                    path.actor,
                    path.enemy,
                    Ptr::new(point),
                    at,
                    0u32,
                    30u32
                )
            )
        } {
            path.via_point(
                e,
                frame.byte_add(0x4c),
                frame.byte_add(0x1c),
                frame.byte_add(0x10),
            );
        } else {
            path.via_enemy(e, p);
        }
        typed_call!(
            FAMILY,
            0x008b_3630,
            actor_pathing::set_pathfinding_goal(e, path.actor, path.request.addr())
        );
        typed_call!(
            forms::FAMILY,
            0x004f_f7e0,
            forms::fields::write_save_game_vtable(e, path.location)
        );
        typed_call!(
            pathing::FAMILY,
            0x006e_2620,
            pathing::requests::request_dtor(e, path.request)
        );
    });
}

// Dodging and spacing

fn expired(e: &mut Engine, timer: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x008d_7f80,
        super::process_actions::highprocess_test_clock(e, timer)
    )
}

fn end_maneuver(e: &mut Engine, p: Ptr) {
    typed_call!(
        FAMILY,
        0x009c_d410,
        operations::combatprocedureattackmelee_invoke(e, p)
    );
}

fn stop_motion(e: &mut Engine, p: Ptr) {
    typed_call!(FAMILY, 0x009c_fc60, operations::stop_moving(e, p));
}

fn force_mode(e: &mut Engine, actor: Ptr, mode: u32) {
    typed_call!(
        FAMILY,
        0x008b_3a20,
        actor_pathing::force_move_mode(e, actor, mode)
    );
}

fn minimum_distance(e: &mut Engine) -> f64 {
    x87_load32(setting(e, 0x011c_eb98))
}

fn out_of_range(e: &mut Engine, p: Ptr, facing: f32, reach: f32) -> bool {
    typed_call!(
        FAMILY,
        0x009c_f030,
        combat_procedures::outside_attack_range(e, p, facing, reach, 0u32); inline
    )
}

fn back_away(e: &mut Engine, p: Ptr) {
    typed_call!(
        FAMILY,
        0x009c_e190,
        operations::combatprocedureattackmelee_invoke_set_move_mode(e, p)
    );
}

/// A sideways dodge can add or remove a forward component. A purely forward
/// dodge stops at the minimum distance, including equality, once its timer expires.
fn continue_dodge(e: &mut Engine, p: Ptr, actor: Ptr, mode: u32) -> bool {
    let (facing, reach) = distances(e, p);
    let distance = x87_load32(facing.to_bits());
    if mode & 12 != 0 {
        if x87_load32(reach.to_bits()) < distance {
            if !out_of_range(e, p, facing, reach) {
                force_mode(e, actor, mode | 1);
            } else if expired(e, p.byte_add(0x30)) {
                stop_motion(e, p);
                back_away(e, p);
                return false;
            }
        } else if minimum_distance(e) > distance && mode & 1 != 0 {
            force_mode(e, actor, mode & !1);
        }
    } else if mode & 1 != 0 && minimum_distance(e) >= distance && expired(e, p.byte_add(0x30)) {
        stop_motion(e, p);
        end_maneuver(e, p);
        return false;
    }
    true
}

fn maneuver_state(e: &mut Engine, p: Ptr) -> u32 {
    typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, p)
    )
}

// Typed from 009cdb00
/// Update the dodge using the initial move flags even when a state change
/// or a movement callback has since changed them.
pub fn update_dodge(e: &mut Engine, p: Ptr) {
    if maneuver_state(e, p) != 2 {
        return;
    }
    if expired(e, p.byte_add(0x28)) {
        end_maneuver(e, p);
        typed_call!(
            FAMILY,
            0x009c_fc00,
            operations::combatprocedureattackmelee_invoke_get_attacker(e, p)
        );
        return;
    }
    let actor = Ptr::new(attacker(e, p));
    let enemy = target(e, p);
    let mode = typed_call!(FAMILY, 0x0088_46e0, actor_frame::mover_flags(e, actor));
    if !typed_call!(
        game_update::FAMILY,
        0x0049_38e0,
        game_update::readers::is_moving(e, actor.addr())
    ) {
        end_maneuver(e, p);
        return;
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, p.addr())
    );
    typed_call!(
        FAMILY,
        0x009c_fc90,
        super::combat_behavior::check_movement_restrictions_distance(e, p); inline
    );
    let winding_up = enemy != 0 && action(e, Ptr::new(enemy)) == 2;
    if winding_up && typed_call!(scene::FAMILY, 0x0082_5c00, scene::frame::word_at_14(e, p)) == 2 {
        decide_again(e, p);
        typed_call!(
            FAMILY,
            0x009c_f570,
            combat_procedures::combatprocedureattackmelee_invoke_get_target(e, p); inline
        );
    }
    if !typed_call!(
        FAMILY,
        0x009c_dde0,
        super::records::get_combat_movement_restrictions_s_restricted_moves(
            e,
            p.byte_add(0x64),
            crt::low_half(mode)
        )
    ) {
        stop_motion(e, p);
        if typed_call!(
            scripts::FAMILY,
            0x005b_6f70,
            scripts::fields::tesscriptfunctions_read_verbose_messages(e)
        ) != 0
        {
            let name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
            );
            e.call(0x0070_3c00, &args![0x0109_0cc0u32, name]);
        }
        end_maneuver(e, p);
        return;
    }
    if !continue_dodge(e, p, actor, mode) {
        return;
    }
    if winding_up {
        let draw = typed_call!(
            forms::FAMILY,
            0x0048_7f50,
            forms::leveled_list::random_number(e)
        ) % 100;
        if mode & 0x100 != 0
            && !controller_blocks(e, controller(e, p))
            && x87_load32(setting(e, 0x011c_e380)) < f64::from(draw)
        {
            force_mode(e, actor, (mode | 0x200) & !0x100);
        }
    } else if mode & 0x200 != 0 {
        force_mode(e, actor, (mode | 0x100) & !0x200);
    }
    let manager = Ptr::new(e.mem.u32(0x011f_1708));
    let owner = controller(e, p).addr();
    typed_call!(
        FAMILY,
        0x0098_3970,
        operations::combat_dialogue_manager_start_dialogue(e, manager, owner, 2u32, 0u32, 0u8)
    );
}

fn start_timer(e: &mut Engine, timer: Ptr, duration: f32) {
    typed_call!(
        FAMILY,
        0x008d_7f40,
        methods::highprocess_update_clock(e, timer, duration)
    );
}

fn set_maneuver(e: &mut Engine, p: Ptr, state: u32) {
    typed_call!(
        FAMILY,
        0x009c_f660,
        operations::combatprocedureattackmelee_update_empty_hook(e, p, state)
    );
}

fn between(e: &mut Engine, low: f32, high: f32) -> f32 {
    typed_call!(
        forms::FAMILY,
        0x0064_65f0,
        forms::impact_records::combat_formulas_get_random_between(e, low, high)
    )
}

fn dodge_score(e: &mut Engine, p: Ptr, actor: Ptr, enemy: Ptr, idle: bool) -> f64 {
    let fatigue = typed_call!(
        FAMILY,
        0x0089_3530,
        actor_p3::actor_get_fatigue_percentage(e, actor.cast())
    );
    let speed = typed_call!(
        FAMILY,
        0x0088_4dc0,
        super::actor_p2_speed::walk_speed(e, actor)
    );
    let skill = crt::signed(crt::low_word(typed_call!(
        crt::FAMILY,
        0x00ec_62c0,
        crt::math::ftol2_sse(e, speed)
    )));
    let rules = style(e, p);
    let base = typed_call!(
        forms::FAMILY,
        0x0064_4990,
        forms::impact_records::dodge_score(e, rules, skill, fatigue, idle)
    );
    // Each modifier was stored into the single-precision local before the next test.
    let mut score = base.to_bits();
    if x87_load32(score) < e.mem.f64(0x0101_2060) {
        score = 0;
    }
    if e.mem.u8(p.addr() + 0x50) != 0 {
        score = x87_store32(x87_add(x87_load32(score), e.mem.f64(0x0104_f2f0)));
    }
    if typed_call!(scene::FAMILY, 0x0082_5c00, scene::frame::word_at_14(e, p)) == 2 {
        score = x87_store32(x87_add(x87_load32(score), e.mem.f64(0x0102_0758)));
    }
    if enemy.addr() != e.mem.u32(0x011d_ea3c)
        && typed_call!(
            ai_queries::FAMILY,
            0x0049_3bb0,
            ai_queries::queries::byte_at_104(e, enemy.addr())
        ) == 0
    {
        score = x87_store32(x87_sub(x87_load32(score), e.mem.f64(0x0101_7a40)));
    }
    if typed_call!(
        crate::dispatch::FAMILY,
        0x005a_2030,
        crate::dispatch::refs::byte_14d(e, actor)
    ) != 0
    {
        return 0.0;
    }
    x87_load32(score)
}

fn dodge_window(e: &mut Engine, p: Ptr, direction: u16) -> (u32, f32) {
    let (group, high, low) = match direction & 15 {
        2 => {
            let rules = style(e, p);
            let high = typed_call!(
                forms::FAMILY,
                0x0051_b860,
                forms::fallout_shared::float_70(e, rules.addr())
            );
            let rules = style(e, p);
            let low = typed_call!(
                FAMILY,
                0x009a_7c40,
                combat_utilities::los::float_at_6c(e, rules)
            );
            (4, high, low)
        }
        side @ (4 | 8) => {
            typed_call!(
                FAMILY,
                0x009c_fbd0,
                operations::combatprocedureattackmelee_test_movement_restrictions(e, p, side)
            );
            let rules = style(e, p);
            let high = typed_call!(
                FAMILY,
                0x009c_dac0,
                fields::combatprocedureattackmelee_read_f32_at_60(e, rules)
            );
            let rules = style(e, p);
            let low = typed_call!(
                crate::sky::FAMILY,
                0x0063_9b20,
                crate::sky::precipitation::float_at_5c(e, rules)
            );
            (if side == 4 { 5 } else { 6 }, high, low)
        }
        _ => {
            let rules = style(e, p);
            let high = typed_call!(
                pathing::FAMILY,
                0x0069_ef80,
                pathing::search::request_radius(e, rules)
            );
            let rules = style(e, p);
            let low = typed_call!(
                FAMILY,
                0x009c_dae0,
                fields::combatprocedureattackmelee_read_f32_at_64(e, rules)
            );
            (3, f32::from_bits(x87_store32(high)), low)
        }
    };
    (group, between(e, low, high))
}

fn start_dodge(e: &mut Engine, p: Ptr, actor: Ptr, idle: bool, ranged: bool) {
    let ready = action(e, actor) == 2;
    let (facing, reach) = distances(e, p);
    let restrictions = typed_call!(
        forms::FAMILY,
        0x004a_8ae0,
        forms::actor_base_data::fatigue(e, p.addr() + 0x64)
    );
    let rules = style(e, p);
    let ally = e.mem.u8(p.addr() + 0x50);
    let direction = e
        .call(
            0x0064_4a70,
            &args![
                rules,
                ready,
                idle,
                facing,
                reach,
                ally,
                ranged,
                restrictions
            ],
        )
        .u16();
    if direction == 0 || animation_of(e, p).is_null() {
        return;
    }
    let (group, duration) = dodge_window(e, p, direction);
    let current = Ptr::new(attacker(e, p));
    let animation = typed_call!(
        FAMILY,
        0x0089_7910,
        actor_p3::actor_get_anim_group(e, current, group, 0u32, 0u8, Ptr::NULL)
    );
    if typed_call!(
        animation::FAMILY,
        0x005f_2440,
        animation::anim_group::type_of(e, animation)
    ) != group
    {
        if typed_call!(
            scripts::FAMILY,
            0x005b_6f70,
            scripts::fields::tesscriptfunctions_read_verbose_messages(e)
        ) != 0
        {
            let label = if direction & 4 != 0 {
                0x0109_0cb8u32
            } else if direction & 8 != 0 {
                0x0109_0cb0
            } else if direction & 1 != 0 {
                0x0109_0ca4
            } else {
                0x0109_0c9c
            };
            let name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
            );
            e.call(0x0070_3c00, &args![0x0109_0c60u32, name, label]);
        }
        return;
    }
    let length = typed_call!(
        FAMILY,
        0x0089_7b50,
        actor_p3::actor_get_anim_group_duration(e, actor.cast(), group)
    );
    let duration = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, length, duration)
    );
    let walk = idle && x87_load32(setting(e, 0x011c_e380)) < 0.0;
    force_mode(
        e,
        actor,
        u32::from(direction) | if walk { 0x200 } else { 0x100 },
    );
    start_timer(e, p.byte_add(0x28), duration);
    start_timer(e, p.byte_add(0x30), length);
    set_maneuver(e, p, 2);
}

// Typed from 009cd5e0
/// Roll once for a dodge. Only a failed roll can start a hold, and a hold
/// already in progress keeps its original deadline.
pub fn choose_maneuver(e: &mut Engine, p: Ptr) {
    let actor = Ptr::new(attacker(e, p));
    let enemy = Ptr::new(target(e, p));
    if enemy.is_null() {
        return;
    }
    let idle = action(e, enemy) == 2;
    let ranged = typed_call!(
        FAMILY,
        0x009a_96c0,
        combat_utilities::sectors::combat_utilities_is_actor_using_ranged(e, enemy)
    );
    let chance = dodge_score(e, p, actor, enemy, idle);
    let roll = typed_call!(
        forms::FAMILY,
        0x0048_7f50,
        forms::leveled_list::random_number(e)
    ) % 100;
    if chance >= f64::from(roll) {
        start_dodge(e, p, actor, idle, ranged);
    } else if maneuver_state(e, p) != 1 {
        let rules = style(e, p);
        let high = typed_call!(
            pathing::FAMILY,
            0x006a_78f0,
            pathing::navmesh_search::center_radius(e, rules)
        );
        let rules = style(e, p);
        let low = typed_call!(
            FAMILY,
            0x009b_0bd0,
            fields::explosion_read_f32_at_74(e, rules)
        );
        let duration = between(e, low, high);
        start_timer(e, p.byte_add(0x28), duration);
        stop_motion(e, p);
        set_maneuver(e, p, 1);
    }
}

// Typed from 009cd430
/// Choose the next maneuver while stationary. Re-read the controller after
/// the hit-cone checks, which may have changed the blocking decision.
pub fn choose_spacing(e: &mut Engine, p: Ptr) {
    if maneuver_state(e, p) != 0 {
        return;
    }
    let actor = Ptr::new(attacker(e, p));
    let enemy = Ptr::new(target(e, p));
    let (facing, reach) = distances(e, p);
    if typed_call!(
        FAMILY,
        0x009c_efd0,
        combat_procedures::combatprocedureattackmelee_test_get_attacker(e, p, facing, reach, 0u32); inline
    ) {
        let owner = controller(e, p);
        if typed_call!(FAMILY, 0x0097_f2d0, lifecycle::query_field_9c(e, owner)) == 0
            && typed_call!(
                FAMILY,
                0x009a_6ae0,
                combat_utilities::facing::is_target_in_hit_cone(e, actor, enemy, Ptr::NULL)
            )
        {
            back_away(e, p);
            return;
        }
    }
    let owner = controller(e, p);
    if controller_blocks(e, owner) || blocking_state(e, p) {
        typed_call!(FAMILY, 0x009c_d150, reconsider_block(e, p); inline);
    } else if out_of_range(e, p, facing, reach) {
        let gap = x87_sub(
            x87_load32(facing.to_bits()),
            engine_core::x87::x87_m32(reach.to_bits()),
        );
        if minimum_distance(e) < gap
            || typed_call!(
                FAMILY,
                0x009c_fd70,
                combat_procedures::is_target_moving_away(e, p); inline
            )
        {
            back_away(e, p);
        } else {
            typed_call!(
                FAMILY,
                0x009c_df00,
                super::combat_groups::combatprocedureattackmelee_invoke_get_attacker(e, p); inline
            );
        }
    } else {
        typed_call!(FAMILY, 0x009c_d5e0, choose_maneuver(e, p); inline);
    }
}

// Advancing

fn engaged(e: &mut Engine, p: Ptr) -> bool {
    let owner = controller(e, p);
    typed_call!(FAMILY, 0x0097_f2d0, lifecycle::query_field_9c(e, owner)) != 0
}

fn within_reach(e: &mut Engine, p: Ptr, facing: f32, reach: f32) -> bool {
    typed_call!(
        FAMILY,
        0x009c_efd0,
        combat_procedures::combatprocedureattackmelee_test_get_attacker(e, p, facing, reach, 0u32); inline
    )
}

fn refresh_goal(e: &mut Engine, p: Ptr, actor: Ptr, enemy: Ptr, reach: f32) {
    e.with_stack(0x30, |e, point| {
        let goal = point.addr() + 12;
        let difference = point.addr() + 24;
        let current = typed_call!(
            FAMILY,
            0x009c_e560,
            combat_procedures::get_current_attack_reach(e, p); inline
        );
        let at = position(e, enemy);
        typed_call!(
            FAMILY,
            0x009a_68b0,
            combat_utilities::facing::compute_face_target_location(
                e, point, actor, enemy, at, current
            )
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, goal));
        if typed_call!(
            FAMILY,
            0x008b_3bf0,
            actor_pathing::is_waiting_on_path(e, actor)
        ) != 0
        {
            return;
        }
        if typed_call!(
            FAMILY,
            0x008b_3c70,
            actor_pathing::stop_movement_next_update_of_actor(e, actor)
        ) == 0
            && super::combat_behavior::component_goal_within_reach(
                e,
                p,
                actor.addr(),
                enemy.addr(),
                reach,
                goal,
                difference,
            )
        {
            return;
        }
        typed_call!(
            FAMILY,
            0x009c_e5b0,
            path_to_melee_point(e, p, point.addr()); inline
        );
    });
}

fn try_normal_attack(e: &mut Engine, p: Ptr, actor: Ptr, enemy: Ptr) {
    if !typed_call!(
        FAMILY,
        0x009a_6ae0,
        combat_utilities::facing::is_target_in_hit_cone(e, actor, enemy, Ptr::NULL)
    ) {
        return;
    }
    let owner = controller(e, p).addr();
    typed_call!(
        interface::FAMILY,
        0x0070_31c0,
        interface::interface_cpp::fn_007031c0(e, owner)
    );
    let roll = typed_call!(
        forms::FAMILY,
        0x0048_7f50,
        forms::leveled_list::random_number(e)
    ) % 100;
    let chance = x87_load32(setting(e, 0x011c_f27c));
    let percent = engine_core::x87::x87_mul(chance, e.mem.f64(0x0101_7a40));
    let integer = typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, percent));
    let limit = crt::low_word(integer);
    if roll < limit {
        let attack = animation_attack(e, actor);
        typed_call!(
            FAMILY,
            0x009c_ce70,
            operations::start_attack(e, p, attack, 0u32)
        );
    }
}

// Typed from 009ce1d0
/// Follow a retreating target. Recheck engagement after a failed range test,
/// and use the original process for the normal attack eligibility test.
pub fn update_advance(e: &mut Engine, p: Ptr) {
    if maneuver_state(e, p) != 4 {
        return;
    }
    let actor = Ptr::new(attacker(e, p));
    let enemy = Ptr::new(target(e, p));
    let (facing, reach) = distances(e, p);
    let retreating = typed_call!(
        FAMILY,
        0x009c_fd70,
        combat_procedures::is_target_moving_away(e, p); inline
    );
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor.addr()));
    if (out_of_range(e, p, facing, reach) && engaged(e, p)) || !engaged(e, p) {
        refresh_goal(e, p, actor, enemy, reach);
    }
    if typed_call!(
        FAMILY,
        0x008b_3bb0,
        actor_pathing::is_pathing_complete(e, actor)
    )
    .to_le_bytes()[0]
        != 0
    {
        if !retreating {
            end_maneuver(e, p);
        }
        return;
    }
    if blocked(e, actor) {
        unblock(e, actor);
        return;
    }
    if within_reach(e, p, facing, reach) && engaged(e, p) {
        if retreating && {
            let minimum = minimum_distance(e);
            x87_load32(facing.to_bits()) < x87_add(minimum, minimum)
        } {
            typed_call!(
                FAMILY,
                0x009c_df00,
                super::combat_groups::combatprocedureattackmelee_invoke_get_attacker(e, p); inline
            );
        } else {
            end_maneuver(e, p);
        }
        return;
    }
    let state = typed_call!(scene::FAMILY, 0x0082_5c00, scene::frame::word_at_14(e, p));
    if state != 0
        && {
            let r = x87_load32(reach.to_bits());
            let twice = f32::from_bits(x87_store32(x87_add(r, r)));
            within_reach(e, p, facing, twice)
        }
        && engaged(e, p)
        && e.vcall(actor.addr(), 0x218, &[]).bool()
        && process != 0
        && e.vcall(process, 0x3f8, &[]).bool()
    {
        try_normal_attack(e, p, actor, enemy);
    } else if e.mem.u32(p.addr() + 0x14) != 0 {
        typed_call!(
            FAMILY,
            0x009c_f090,
            attempt_power_attack(e, p, facing, reach); inline
        );
    }
}

// Power attack selection

fn style_weight(e: &mut Engine, rules: Ptr, group: u32) -> u8 {
    typed_call!(
        forms::FAMILY,
        0x0050_5b80,
        forms::inventory_updates::query_step(e, rules, group)
    )
}

fn weighted_style(e: &mut Engine, rules: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x0099_28c0,
        methods::combatmanager_get_step(e, rules, 1u32)
    )
}

fn random_index(e: &mut Engine, count: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x0094_4460,
        operations::playercharacter_query_in_order(e, 0i32, count as i32)
    ) as u32
}

fn grenade(e: &mut Engine, p: Ptr) -> bool {
    let owner = controller(e, p);
    typed_call!(
        FAMILY,
        0x008d_8220,
        fields::middle_high_process_is_current_weapon_grenade(e, owner)
    ) != 0
}

struct PowerRange {
    scale: u32,
    reach: u32,
    facing: u32,
    speed: u32,
    velocity: u32,
    can_extend: bool,
    threshold: f64,
}

impl PowerRange {
    fn candidate(&self, e: &mut Engine, p: Ptr, rules: Ptr, index: u32) -> bool {
        let owner = controller(e, p).addr();
        let delta = typed_call!(
            FAMILY,
            0x009c_ef70,
            super::components::combatprocedureattackmelee_get_stride(e, owner, index)
        );
        let distance = x87_load32(delta.to_bits());
        if distance > self.threshold && !self.can_extend {
            return false;
        }
        let scaled = f32::from_bits(x87_store32(x87_mul(distance, x87_m32(self.scale))));
        let range = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_4010,
            crate::draw_f::helpers::float_max(e, scaled, f32::from_bits(self.reach))
        );
        let owner = controller(e, p).addr();
        let time = typed_call!(
            FAMILY,
            0x009c_ef90,
            super::components::combatprocedureattackmelee_get_stride_2(e, owner, index)
        );
        let weight = x87_load32(time.to_bits());
        if weight < e.mem.f64(0x0101_2060)
            || (weighted_style(e, rules) && style_weight(e, rules, index + 0x5c) == 0)
        {
            return false;
        }
        let travel = x87_div(x87_mul(weight, x87_m32(self.velocity)), x87_m32(self.speed));
        let approach = x87_load32(x87_store32(x87_add(travel, x87_m32(self.facing))));
        let limit = x87_load32(range.to_bits());
        limit >= approach
            && (x87_load32(self.reach) >= distance
                || approach > x87_mul(limit, e.mem.f64(0x0109_0d68)))
    }
}

/// Keep the candidate table in the guest frame. The final validation call
/// receives a point in the same frame and may observe its neighboring words.
struct PowerOptions {
    flags: u32,
    ids: u32,
    weights: u32,
    count: u32,
}

impl PowerOptions {
    fn group(&self, e: &Engine, index: u32) -> u32 {
        e.mem.u32(self.ids.wrapping_add(index.wrapping_mul(4)))
    }
    fn preferred(&self, e: &mut Engine, actor: Ptr, facing: f32, reach: f32) -> u32 {
        let distance = x87_load32(facing.to_bits());
        let index = if e.mem.u8(self.flags + 2) != 0 && minimum_distance(e) > distance {
            2
        } else if e.mem.u8(self.flags + 1) != 0
            && x87_mul(x87_load32(reach.to_bits()), e.mem.f64(0x0102_1798)) < distance
        {
            1
        } else {
            let moves = typed_call!(FAMILY, 0x0088_46e0, actor_frame::mover_flags(e, actor));
            if e.mem.u8(self.flags + 3) != 0 && moves & 4 != 0 {
                3
            } else if e.mem.u8(self.flags + 4) != 0 && moves & 8 != 0 {
                4
            } else if e.mem.u8(self.flags) != 0 {
                0
            } else {
                return 0xff;
            }
        };
        e.mem.u32(0x011a_5ac8 + index * 4)
    }
    fn weighted(&self, e: &mut Engine, rules: Ptr) -> u32 {
        for group in 0x5c..=0x60 {
            let weight = style_weight(e, rules, group);
            e.mem.set_u8(self.weights + group, weight);
        }
        let weight = |e: &Engine, group: u32| u32::from(e.mem.u8(self.weights.wrapping_add(group)));
        let total: u32 = (0..self.count).map(|i| weight(e, self.group(e, i))).sum();
        if total == 0 {
            return 0xff;
        }
        let draw = random_index(e, total);
        let mut sum = 0;
        for i in 0..self.count {
            let group = self.group(e, i);
            sum += weight(e, group);
            // The original comparison includes the upper endpoint.
            if draw <= sum {
                return group;
            }
        }
        0xff
    }
}

fn report_power_choice(e: &mut Engine, p: Ptr, actor: Ptr, attack: u32, point: Ptr) {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point.addr()));
    let owner = controller(e, p);
    if !typed_call!(
        FAMILY,
        0x0098_00e0,
        super::components::combatcontroller_test_in_order(e, owner, attack, point)
    ) {
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, actor.addr()));
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
        );
        e.call(0x005b_5e40, &args![0x0109_0d24u32, name, id, attack]);
    }
    if typed_call!(
        scripts::FAMILY,
        0x005b_6f70,
        scripts::fields::tesscriptfunctions_read_verbose_messages(e)
    ) != 0
    {
        let label = match attack {
            0x5c => 0x0109_0d1cu32,
            0x5d => 0x0109_0d14,
            0x5e => 0x0109_0d08,
            0x5f => 0x0109_0cb8,
            0x60 => 0x0109_0cb0,
            _ => 0x0109_0d04,
        };
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
        );
        e.call(0x0070_3c00, &args![0x0109_0ce4u32, name, label]);
    }
}

// Typed from 009ce870
/// Filter the five power attacks by predicted distance, then resolve ties
/// using the weapon, movement direction and combat style.
pub fn select_power_attack(
    e: &mut Engine,
    p: Ptr,
    facing: f32,
    reach: f32,
    _attacking: u32,
    _swinging: u32,
    _advance: u32,
) -> u32 {
    e.with_stack(0x100, |e, frame| {
        let mut options = PowerOptions {
            flags: frame.addr() + 0xdc,
            ids: frame.addr() + 0xc8,
            weights: frame.addr() + 0x10,
            count: 0,
        };
        typed_call!(
            crt::FAMILY,
            0x0040_3d30,
            crt::mem::memset_wrapper(e, Ptr::new(options.flags), 0i32, 5u32)
        );
        let actor = Ptr::new(attacker(e, p));
        let rules = style(e, p);
        let owner = controller(e, p);
        if typed_call!(
            FAMILY,
            0x0098_1970,
            operations::combat_controller_is_switching_weapons(e, owner)
        ) {
            return 0xff;
        }
        let owner = controller(e, p).addr();
        if !typed_call!(
            FAMILY,
            0x009c_efb0,
            fields::combatprocedureattackmelee_read_u8_at_f9(e, owner)
        ) {
            let owner = controller(e, p);
            typed_call!(
                FAMILY,
                0x0097_ff60,
                super::combat_behavior::combat_controller_determine_power_attack_deltas(e, owner)
            );
        }
        let distant = grenade(e, p) && !within_reach(e, p, facing, reach);
        let scale = if distant {
            typed_call!(
                pathing::FAMILY,
                0x006d_2c20,
                pathing::pathfind_accessors::min_distance(e, rules)
            )
        } else {
            1.0
        };
        let animation = Ptr::new(e.vcall(actor.addr(), 0x1e4, &[]).u32());
        let speed = typed_call!(
            forms::FAMILY,
            0x0050_8070,
            forms::fields::read_f32_at_110(e, animation)
        );
        let speed = if x87_load32(speed.to_bits()) <= e.mem.f64(0x0101_2060) {
            1.0
        } else {
            speed
        };
        let velocity = typed_call!(
            FAMILY,
            0x009c_fe90,
            combat_procedures::get_moving_target_velocity(e, p); inline
        );
        let velocity = x87_store32(velocity);
        let scaled = x87_store32(x87_mul(
            x87_load32(reach.to_bits()),
            x87_m32(scale.to_bits()),
        ));
        let can_extend = [0x1du32, 0x1e]
            .into_iter()
            .all(|id| e.vcall(actor.addr() + 0xa4, 0xc, &args![id]).f64() > e.mem.f64(0x0101_2060));
        let range = PowerRange {
            scale: scale.to_bits(),
            reach: scaled,
            facing: facing.to_bits(),
            speed: speed.to_bits(),
            velocity,
            can_extend,
            threshold: e.mem.f64(0x0101_2070),
        };
        for index in 0..5 {
            if range.candidate(e, p, rules, index) {
                e.mem.set_u32(options.ids + options.count * 4, index + 0x5c);
                options.count += 1;
                e.mem.set_u8(options.flags + index, 1);
            }
        }
        if options.count == 0 {
            return 0xff;
        }
        for i in options.count..5 {
            e.mem.set_u32(options.ids + i * 4, 0xff);
        }
        let mut attack = if options.count == 1 {
            options.group(e, 0)
        } else if distant && !weighted_style(e, rules) {
            let index = random_index(e, options.count);
            options.group(e, index)
        } else {
            0xff
        };
        if attack == 0xff && !weighted_style(e, rules) {
            attack = options.preferred(e, actor, facing, reach);
        }
        if attack == 0xff {
            attack = options.weighted(e, rules);
        }
        report_power_choice(e, p, actor, attack, frame.byte_add(0xb8));
        attack
    })
}

// Attacks during an advance

fn animation_is_power(e: &mut Engine, actor: Ptr) -> bool {
    if e.vcall(actor.addr(), 0x1e4, &[]).u32() == 0 {
        return false;
    }
    let anim = e.vcall(actor.addr(), 0x1e4, &[]).u32();
    let group = typed_call!(
        crate::extra_data::FAMILY,
        0x0043_01b0,
        crate::extra_data::objects::sequence_word(e, anim, 4i32)
    );
    typed_call!(
        animation::FAMILY,
        0x005f_2670,
        animation::anim_group::category_6(e, group)
    )
}

fn can_attempt_power(e: &mut Engine, p: Ptr, actor: Ptr, enemy: Ptr) -> bool {
    let elapsed = typed_call!(
        cell_refs::FAMILY,
        0x0043_5e00,
        cell_refs::reference_updates::extradataobjects_query(e, p.byte_add(0x60))
    );
    if f64::from(elapsed) < e.mem.f64(0x0101_2070) || !grenade(e, p) {
        return false;
    }
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor.addr()));
    if !e.vcall(process, 0x3f8, &[]).bool() || animation_is_power(e, actor) {
        return false;
    }
    if e.vcall(actor.addr(), 0x218, &[]).bool()
        && typed_call!(
            crate::dispatch::FAMILY,
            0x005a_2030,
            crate::dispatch::refs::byte_14d(e, actor)
        ) != 0
    {
        return false;
    }
    engaged(e, p)
        && typed_call!(
            FAMILY,
            0x009a_6ae0,
            combat_utilities::facing::is_target_in_hit_cone(e, actor, enemy, Ptr::NULL)
        )
}

struct Opponent {
    actor: Ptr,
    attacking: bool,
    swinging: bool,
    recoiling: bool,
    blocked: bool,
}

fn raw_attack_score(e: &mut Engine, p: Ptr, actor: Ptr, enemy: &Opponent) -> f32 {
    let unconscious = e.vcall(enemy.actor.addr(), 0x230, &[]).u8();
    let owner = controller(e, p).addr();
    let unarmed = typed_call!(
        interface::FAMILY,
        0x0070_31c0,
        interface::interface_cpp::fn_007031c0(e, owner)
    ) == 0;
    let value = typed_call!(
        forms::FAMILY,
        0x0066_ef20,
        forms::actorvalue::actor_value_owner_get_clamped_actor_value(e, actor.addr() + 0xa4, 11u32)
    ) as u32;
    let owner = controller(e, p);
    let skill = typed_call!(
        FAMILY,
        0x0097_fc70,
        super::process_actions::combat_controller_creature_attack_value(e, owner)
    );
    let rules = style(e, p);
    typed_call!(
        forms::FAMILY,
        0x0064_4680,
        forms::entry_conditions::combatformulas_query_combat_style_attack_hand_bonus(
            e,
            rules,
            skill,
            value,
            enemy.attacking,
            unarmed,
            enemy.recoiling,
            crate::word_as(unconscious),
            enemy.blocked
        ); words
        rules,
        skill,
        value,
        enemy.attacking,
        unarmed,
        enemy.recoiling,
        unconscious,
        enemy.blocked
    )
}

fn raw_block_score(e: &mut Engine, p: Ptr, enemy: &Opponent) -> f32 {
    let rules = style(e, p);
    typed_call!(
        forms::FAMILY,
        0x0064_4580,
        forms::entry_conditions::combatformulas_query_combat_style_block_skill_mult(
            e,
            rules,
            50i32,
            50u32,
            false,
            enemy.attacking
        )
    )
}

fn attack_beats_defense(e: &mut Engine, p: Ptr, actor: Ptr, enemy: &Opponent) -> bool {
    let attack = raw_attack_score(e, p, actor, enemy);
    let block = raw_block_score(e, p, enemy);
    let minimum = f32::from_bits(setting(e, 0x011c_ea38));
    let score = x87_load32(attack.to_bits());
    let sum = x87_add(score, x87_m32(block.to_bits()));
    let rest = f32::from_bits(x87_store32(x87_sub(e.mem.f64(0x0101_7a40), sum)));
    let hold = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, rest, minimum)
    );
    score > x87_load32(block.to_bits()) && score > x87_load32(hold.to_bits())
}

// Typed from 009cf090
/// Try a power attack while advancing. Only a failed line-of-sight check
/// restarts the one-second cooldown.
pub fn attempt_power_attack(e: &mut Engine, p: Ptr, facing: f32, reach: f32) {
    if typed_call!(scene::FAMILY, 0x0082_5c00, scene::frame::word_at_14(e, p)) != 3 {
        return;
    }
    let actor = Ptr::new(attacker(e, p));
    let target = Ptr::new(target(e, p));
    if target.is_null() || !can_attempt_power(e, p, actor, target) {
        return;
    }
    let current = action(e, target);
    let enemy = Opponent {
        actor: target,
        attacking: typed_call!(FAMILY, 0x0089_4900, actor_steps::is_attacking(e, target)),
        swinging: current == 4,
        recoiling: matches!(current, 8 | 10),
        blocked: blocked(e, target),
    };
    let attack = typed_call!(
        FAMILY,
        0x009c_e870,
        select_power_attack(
            e,
            p,
            facing,
            reach,
            u32::from(enemy.attacking),
            u32::from(enemy.swinging),
            1u32
        ); inline
    );
    if attack == 0xff
        || !typed_call!(
            FAMILY,
            0x009c_f420,
            allows_power_attack(e, p, attack); inline
        )
    {
        return;
    }
    let roll = typed_call!(
        forms::FAMILY,
        0x0048_7f50,
        forms::leveled_list::random_number(e)
    ) % 100;
    let rules = style(e, p).addr();
    let chance = typed_call!(
        FAMILY,
        0x009c_f400,
        methods::combatprocedureattackmelee_get_offset(e, rules)
    );
    if roll as i32 >= i32::from(chance) || !attack_beats_defense(e, p, actor, &enemy) {
        return;
    }
    let to = position(e, target);
    let from = position(e, actor);
    if typed_call!(
        FAMILY,
        0x009a_7940,
        combat_utilities::los::calculate_los(e, actor, target, from, to, 0u32, 30u32)
    ) {
        typed_call!(
            FAMILY,
            0x009c_ce70,
            operations::start_attack(e, p, attack, 0u32)
        );
        set_maneuver(e, p, 0);
    } else {
        e.with_stack(4, |e, stamp| {
            let now = typed_call!(
                cell_refs::FAMILY,
                0x0043_5dd0,
                cell_refs::fields::extradataobjects_read_hit_clock(e)
            );
            typed_call!(
                cell_refs::FAMILY,
                0x0043_5de0,
                cell_refs::methods::extradataobjects_construct(e, stamp, now)
            );
            let bits = e.mem.u32(stamp.addr());
            e.mem.set_u32(p.addr() + 0x60, bits);
        });
    }
}

// Starting and chaining attacks

fn animation_attack(e: &mut Engine, actor: Ptr) -> u32 {
    let group = Ptr::new(e.mem.u32(0x011a_8244));
    let anim = Ptr::new(e.vcall(actor.addr(), 0x1e4, &[]).u32());
    let choice = typed_call!(
        animation::FAMILY,
        0x0049_5f50,
        animation::anim_object::text_key_after(e, anim, 1i32, group, Ptr::NULL)
    );
    if choice == 0x6c {
        0x1a
    } else {
        0x20
    }
}

fn shout_chance(e: &mut Engine, p: Ptr, actor: Ptr, enemy: Ptr, recoiling: bool) -> u8 {
    if e.vcall(actor.addr(), 0x218, &[]).bool()
        && typed_call!(
            crate::dispatch::FAMILY,
            0x005a_2030,
            crate::dispatch::refs::byte_14d(e, actor)
        ) != 0
    {
        return 0;
    }
    let down = e.vcall(enemy.addr(), 0x230, &[]).u8();
    let fatigue = typed_call!(
        FAMILY,
        0x0089_3530,
        actor_p3::actor_get_fatigue_percentage(e, actor.cast())
    );
    let rules = style(e, p);
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_4810,
        crate::forms::combat_formulas::power_attack_roll(
            e,
            crate::word_as(rules),
            crate::word_as(fatigue),
            crate::word_as(recoiling),
            crate::word_as(down),
            crate::word_as(0u32)
        )
    ))
    .u8()
}

fn step_reach(e: &mut Engine, p: Ptr, reach: f32) -> f32 {
    if maneuver_state(e, p) != 4 {
        return reach;
    }
    let step = setting(e, 0x011c_eea8);
    let mut adjusted = x87_store32(x87_add(x87_load32(reach.to_bits()), x87_m32(step)));
    let draw = typed_call!(
        forms::FAMILY,
        0x0048_7f50,
        forms::leveled_list::random_number(e)
    );
    if draw % 100 < 2 {
        adjusted = x87_store32(x87_add(x87_load32(adjusted), e.mem.f64(0x0101_7a40)));
    }
    f32::from_bits(adjusted)
}

// Typed from 009ccb20
/// Select a starting attack or a follow-up. The follow-up flag is cleared
/// even without a target, but the shout byte is only set for a live target.
#[allow(clippy::too_many_arguments)]
pub fn pick_attack(
    e: &mut Engine,
    p: Ptr,
    attacking: bool,
    facing: f32,
    reach: f32,
    enemy_attacking: bool,
    swinging: bool,
    recoiling: bool,
    shout: Ptr,
    power: Ptr,
) -> u32 {
    let actor = Ptr::new(attacker(e, p));
    let enemy = Ptr::new(target(e, p));
    e.mem.set_u8(power.addr(), 0);
    let owner = controller(e, p).addr();
    let weapon = typed_call!(
        interface::FAMILY,
        0x0070_31c0,
        interface::interface_cpp::fn_007031c0(e, owner)
    );
    if enemy.is_null() {
        return 0xff;
    }
    let chance = shout_chance(e, p, actor, enemy, recoiling);
    e.mem.set_u8(shout.addr(), chance);
    let reach = step_reach(e, p, reach);
    let close = within_reach(e, p, facing, reach);
    if attacking {
        let animation = e.vcall(actor.addr(), 0x1e4, &[]).u32();
        if engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_f490,
            crate::interface::interface_manager::fn_0070f490(
                e,
                crate::word_as(animation),
                crate::word_as(4u32)
            )
        ) != 3
        {
            return 0xff;
        }
    }
    if e.mem.u8(shout.addr()) != 0 {
        let chosen = typed_call!(
            FAMILY,
            0x009c_e870,
            select_power_attack(
                e,
                p,
                facing,
                reach,
                u32::from(enemy_attacking),
                u32::from(swinging),
                0u32
            ); inline
        );
        if chosen != 0xff {
            return chosen;
        }
    }
    if !close {
        return 0xff;
    }
    if !attacking {
        if weapon != 0 {
            let group = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0051_f5f0,
                crate::forms::unplaced_a_005::weapons::byte_at_11d(e, crate::word_as(weapon))
            );
            if group != 0xff {
                return group;
            }
        }
        return animation_attack(e, actor);
    }
    let anim = animation_of(e, p);
    let direction = typed_call!(
        animation::FAMILY,
        0x0049_5e40,
        animation::anim_object::text_key_after_a(e, anim, Ptr::NULL)
    );
    let chosen = match direction {
        0x33..=0x38 => 0x26 + 6 * u32::from(direction - 0x33),
        0x6c => 0x1a,
        _ if weapon != 0
            && engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0051_f5f0,
                crate::forms::unplaced_a_005::weapons::byte_at_11d(e, crate::word_as(weapon))
            ) != 0xff =>
        {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0051_f5f0,
                crate::forms::unplaced_a_005::weapons::byte_at_11d(e, crate::word_as(weapon))
            )
        }
        _ => 0x20,
    };
    e.mem.set_u8(power.addr(), 1);
    chosen
}

// Combat decisions

struct CombatDecision {
    procedure: Ptr,
    actor: Ptr,
    enemy: Opponent,
    facing: f32,
    reach: f32,
    animation: Ptr,
    attacking: bool,
    locked: bool,
    recoiling: bool,
    target_active: bool,
}

impl CombatDecision {
    fn weights(&self, e: &mut Engine) -> (f32, f32, f32) {
        let p = self.procedure;
        let mut attack = raw_attack_score(e, p, self.actor, &self.enemy).to_bits();
        let elapsed = e.with_stack(4, |e, stamp| {
            let state = combat_state(e, p);
            let copy = typed_call!(
                FAMILY,
                0x0097_fb40,
                lifecycle::combatcontroller_initialize_field_9c(e, state, stamp)
            );
            typed_call!(
                cell_refs::FAMILY,
                0x0043_5e00,
                cell_refs::reference_updates::extradataobjects_query(e, copy)
            )
        });
        let hundred = e.mem.f64(0x0101_7a40);
        if f64::from(elapsed) > e.mem.f64(0x0102_0998)
            && x87_load32(attack) != e.mem.f64(0x0101_2060)
        {
            attack = x87_store32(x87_add(x87_load32(attack), hundred));
        }
        let enemy = self.enemy.actor;
        if !self.target_active && enemy.addr() != e.mem.u32(0x011d_ea3c) {
            attack = x87_store32(x87_add(x87_load32(attack), hundred));
        }
        let mut block = raw_block_score(e, p, &self.enemy).to_bits();
        let busy = target_busy(e, enemy);
        let weapon = typed_call!(
            FAMILY,
            0x008a_1710,
            super::actor_update::current_weapon(e, enemy)
        );
        if busy
            || typed_call!(
                FAMILY,
                0x008a_16d0,
                actor_p3::actor_is_weapon_drawn(e, enemy.cast())
            ) == 0
            || (weapon != 0
                && typed_call!(
                    forms::FAMILY,
                    0x004c_0c30,
                    forms::component_queries::inventorychanges_get_weapon_type(e, Ptr::new(weapon))
                ))
        {
            block = 0;
        }
        let ready = (self.attacking && x87_load32(attack) > e.mem.f64(0x0101_2060)) || {
            let actor = attacker(e, p);
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            e.vcall(process, 0x3f8, &[]).bool()
        };
        if !ready || !engaged(e, p) {
            attack = 0;
            if !engaged(e, p) {
                block = 0;
            }
        }
        if self.locked || maneuver_state(e, p) == 4 || self.recoiling {
            block = 0;
        }
        if !typed_call!(
            animation::FAMILY,
            0x0049_4710,
            animation::anim_object::group_loaded(e, self.animation, 0xaau16)
        ) {
            block = 0;
        }
        let floor = f32::from_bits(setting(e, 0x011c_ea38));
        let residual = f32::from_bits(x87_store32(x87_sub(
            hundred,
            x87_add(x87_load32(attack), x87_m32(block)),
        )));
        let hold = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_4010,
            crate::draw_f::helpers::float_max(e, residual, floor)
        );
        let hold = if self.locked || e.mem.u32(p.addr() + 0x18) == 2 {
            0.0
        } else {
            hold
        };
        (f32::from_bits(attack), f32::from_bits(block), hold)
    }

    fn attack(&self, e: &mut Engine) {
        let p = self.procedure;
        if controller_blocks(e, controller(e, p)) {
            unblock(e, self.actor);
            if blocking_state(e, p) {
                decide_again(e, p);
            }
        }
        e.with_stack(8, |e, shout| {
            let power = shout.byte_add(4);
            let attack = typed_call!(
                FAMILY,
                0x009c_cb20,
                pick_attack(
                    e,
                    p,
                    self.attacking,
                    self.facing,
                    self.reach,
                    self.enemy.attacking,
                    self.enemy.swinging,
                    self.enemy.recoiling,
                    shout,
                    power
                ); inline
            );
            if attack == 0xff {
                return;
            }
            let current = target(e, p);
            if e.vcall(current, 0x1d0, &[]).u32() == 0 {
                return;
            }
            let manager = Ptr::new(e.mem.u32(0x011f_1708));
            let owner = controller(e, p).addr();
            let topic = u32::from(e.mem.u8(shout.addr()) != 0);
            typed_call!(
                FAMILY,
                0x0098_3970,
                operations::combat_dialogue_manager_start_dialogue(
                    e, manager, owner, 2u32, topic, 0u8
                )
            );
            let follow = u32::from(e.mem.u8(power.addr()));
            typed_call!(
                FAMILY,
                0x009c_ce70,
                operations::start_attack(e, p, attack, follow)
            );
        });
    }

    fn resolve(&self, e: &mut Engine) {
        let p = self.procedure;
        let (attack, block, hold) = self.weights(e);
        let attack = x87_load32(attack.to_bits());
        let attack_and_block = x87_add(attack, x87_m32(block.to_bits()));
        let total = x87_add(attack_and_block, x87_m32(hold.to_bits()));
        let integer = typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, total));
        let weight = crt::signed(crt::low_word(integer));
        let range = if weight > 0 {
            crt::unsigned(weight)
        } else {
            100
        };
        let random = typed_call!(
            forms::FAMILY,
            0x0048_7f50,
            forms::leveled_list::random_number(e)
        );
        let draw = x87_load32(x87_store32(f64::from(random % range)));
        if attack > draw {
            self.attack(e);
        } else if x87_load32(block.to_bits()) > e.mem.f64(0x0101_2060) && draw < attack_and_block {
            typed_call!(
                FAMILY,
                0x0089_4cc0,
                actor_steps::set_block(e, self.actor, 1u8)
            );
            typed_call!(
                FAMILY,
                0x009c_f6d0,
                lifecycle::combatprocedureattackmelee_initialize_e_combat_state(e, p, 1u32)
            );
        } else if e.mem.u32(p.addr() + 0x18) != 2 {
            typed_call!(
                FAMILY,
                0x009c_f6d0,
                lifecycle::combatprocedureattackmelee_initialize_e_combat_state(e, p, 2u32)
            );
            let rules = style(e, p);
            let high = typed_call!(
                FAMILY,
                0x0081_2870,
                fields::low_process_get_essential_down_timer(e, rules)
            );
            let rules = style(e, p);
            let low = typed_call!(
                forms::FAMILY,
                0x0045_65f0,
                forms::unplaced_members::float_a0(e, rules.addr())
            );
            let delay = between(e, low, high);
            start_timer(e, p.byte_add(0x20), delay);
        }
    }
}

// Typed from 009cc510
/// Sample the current animations before checking reach. The selected action
/// uses those observations even if the scoring callbacks change the actors.
pub fn decide_combat(e: &mut Engine, p: Ptr) {
    let actor = Ptr::new(attacker(e, p));
    let target = Ptr::new(target(e, p));
    if typed_call!(scene::FAMILY, 0x0082_5c00, scene::frame::word_at_14(e, p)) != 3
        || target.is_null()
    {
        return;
    }
    let owner = controller(e, p);
    if typed_call!(
        FAMILY,
        0x0098_1970,
        operations::combat_controller_is_switching_weapons(e, owner)
    ) {
        return;
    }
    e.mem.set_u32(p.addr() + 0x1c, 0xff);
    let (facing, reach) = distances(e, p);
    let animation = e.vcall(actor.addr(), 0x1e4, &[]).u32();
    let current = action(e, actor);
    let other = action(e, target);
    let group = typed_call!(
        crate::extra_data::FAMILY,
        0x0043_01b0,
        crate::extra_data::objects::sequence_word(e, animation, 4i32)
    );
    let attacking = typed_call!(
        animation::FAMILY,
        0x005f_2540,
        animation::anim_group::is_attack(e, group)
    );
    let can_chain = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_f490,
        crate::interface::interface_manager::fn_0070f490(
            e,
            crate::word_as(animation),
            crate::word_as(4u32)
        )
    ) == 3;
    let enemy_attacking = typed_call!(FAMILY, 0x0089_4900, actor_steps::is_attacking(e, target));
    let target_active = typed_call!(
        ai_queries::FAMILY,
        0x0049_3bb0,
        ai_queries::queries::byte_at_104(e, target.addr())
    ) != 0;
    let enemy = Opponent {
        actor: target,
        attacking: enemy_attacking,
        swinging: other == 4,
        recoiling: matches!(other, 8 | 10),
        blocked: blocked(e, target),
    };
    if within_reach(e, p, facing, reach) {
        CombatDecision {
            procedure: p,
            actor,
            enemy,
            facing,
            reach,
            animation: Ptr::new(animation),
            attacking,
            locked: attacking && !can_chain,
            recoiling: matches!(current, 8 | 10),
            target_active,
        }
        .resolve(e);
    }
}

// Procedure update

fn valid_path(e: &mut Engine, actor: Ptr) -> bool {
    typed_call!(FAMILY, 0x008b_3960, actor_pathing::is_path_valid(e, actor)).to_le_bytes()[0] != 0
}

fn track_path(e: &mut Engine, p: Ptr, actor: Ptr, enemy: Ptr) {
    let timer = p.byte_add(0x48);
    if maneuver_state(e, p) == 3 || maneuver_state(e, p) == 4 {
        let failed = typed_call!(
            FAMILY,
            0x008b_3b90,
            actor_pathing::is_pathing_failed(e, actor)
        )
        .to_le_bytes()[0]
            != 0;
        if failed && !valid_path(e, actor) {
            if !typed_call!(
                FAMILY,
                0x0097_fa50,
                super::process_actions::combatcontroller_get_step(e, timer)
            ) {
                let delay = f32::from_bits(x87_quiet_bits(e.mem.u32(0x0101_62c0)));
                start_timer(e, timer, delay);
            } else if expired(e, timer) {
                let state = combat_state(e, p);
                typed_call!(
                    FAMILY,
                    0x009c_c490,
                    methods::combatprocedureattackmelee_set_offset(e, state.addr(), 2u32)
                );
                e.with_stack(16, |e, out| {
                    let location = typed_call!(
                        cell_refs::FAMILY,
                        0x0057_5650,
                        cell_refs::operations::tes_object_refr_get_world_location(e, enemy, out)
                    );
                    let state = combat_state(e, p);
                    typed_call!(
                        FAMILY,
                        0x009a_0ec0,
                        super::combat_behavior::combat_state_add_unreachable_location(
                            e,
                            state,
                            location.addr()
                        )
                    );
                });
                typed_call!(
                    FAMILY,
                    0x009c_aac0,
                    lifecycle::combatprocedureactivateobject_initialize_field_c(
                        e,
                        p,
                        0x0109_0c48u32
                    )
                );
            }
            return;
        }
        // A second validity query can observe a path change made by the first.
        if !valid_path(e, actor) {
            return;
        }
    }
    typed_call!(
        forms::FAMILY,
        0x0091_0b10,
        forms::entry_conditions::tes_weight_form_initialize_data_component(e, timer)
    );
}

fn should_look(e: &mut Engine, p: Ptr, actor: Ptr) -> bool {
    if e.mem.u32(p.addr() + 0x14) != 3 || e.mem.u32(p.addr() + 0x10) == 3 {
        return true;
    }
    let (facing, reach) = distances(e, p);
    let gap = x87_sub(x87_load32(facing.to_bits()), x87_m32(reach.to_bits()));
    let distance = setting(e, 0x011c_f84c);
    let scale = typed_call!(
        cell_refs::FAMILY,
        0x0056_7400,
        cell_refs::refr_ownership::scale(e, actor.addr())
    );
    let scaled = x87_mul(f64::from(scale), x87_m32(distance));
    x87_mul(scaled, e.mem.f64(0x0108_d6e8)) > gap
}

// Typed from 009cc240
/// Run the combat state before choosing the maneuver. Both can change the
/// procedure, while the path and gaze still refer to the original pair.
pub fn update_melee(e: &mut Engine, p: Ptr) {
    let actor = Ptr::new(attacker(e, p));
    let enemy = Ptr::new(target(e, p));
    let unset = x87_quiet_bits(e.mem.u32(0x0101_2054));
    e.mem.set_u32(p.addr() + 0x5c, unset);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, 0x011f_24e4u32)
    );
    let owner = controller(e, p).addr();
    typed_call!(
        FAMILY,
        0x009d_0610,
        super::combat_groups::combat_movement_restrictions_update_timer_expired(
            e,
            p.byte_add(0x64),
            owner
        ); inline
    );
    typed_call!(
        FAMILY,
        0x009c_f570,
        combat_procedures::combatprocedureattackmelee_invoke_get_target(e, p); inline
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, p.addr())
    );
    track_path(e, p, actor, enemy);
    match maneuver_state(e, p) {
        0 => {
            typed_call!(FAMILY, 0x009c_d430, choose_spacing(e, p); inline);
        }
        1 => {
            typed_call!(
                FAMILY,
                0x009c_de10,
                combat_procedures::combatprocedureattackmelee_invoke_word_at_10(e, p); inline
            );
        }
        2 => {
            typed_call!(FAMILY, 0x009c_db00, update_dodge(e, p); inline);
        }
        3 => {
            typed_call!(
                FAMILY,
                0x009c_df80,
                super::combat_behavior::combatprocedureattackmelee_invoke_word_at_10(e, p); inline
            );
        }
        4 => {
            typed_call!(FAMILY, 0x009c_e1d0, update_advance(e, p); inline);
        }
        _ => {}
    }
    if should_look(e, p, actor) {
        e.with_stack(12, |e, point| {
            typed_call!(
                FAMILY,
                0x009a_8600,
                combat_utilities::projection::get_target_firing_location(e, point, enemy, 2u32)
            );
            typed_call!(
                FAMILY,
                0x0099_6e60,
                operations::combat_procedure_set_look_at_target(e, p, point, 4u8)
            );
        });
    } else {
        typed_call!(
            FAMILY,
            0x0099_6ea0,
            operations::combat_procedure_clear_look_at_target(e, p)
        );
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, 0x011f_24e4u32)
    );
}

// Movement restrictions

fn capped_extent(e: &mut Engine, value: f32) -> f32 {
    let max = f32::from_bits(x87_quiet_bits(e.mem.u32(0x0101_e6ec)));
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_ebd0,
        crate::draw_f::helpers::float_min(e, value, max)
    )
}

fn movement_extents(e: &mut Engine, actor: Ptr) -> (f32, f32) {
    let mut width = typed_call!(FAMILY, 0x008b_e280, super::actor_p6b::width(e, actor));
    if x87_load32(width.to_bits()) == e.mem.f64(0x0101_2060) {
        width = f32::from_bits(x87_quiet_bits(e.mem.u32(0x0101_e340)));
    }
    let mut length = typed_call!(FAMILY, 0x008b_e350, super::actor_p6b::length(e, actor));
    if x87_load32(length.to_bits()) == e.mem.f64(0x0101_2060) {
        length = width;
    }
    let ratio = x87_load32(x87_store32(x87_div(
        x87_load32(width.to_bits()),
        x87_m32(length.to_bits()),
    )));
    if ratio > e.mem.f64(0x0101_1588) && ratio < e.mem.f64(0x0101_1590) {
        width = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_4010,
            crate::draw_f::helpers::float_max(e, width, length)
        );
        length = width;
    }
    (capped_extent(e, width), capped_extent(e, length))
}

fn copy_xyz(e: &mut Engine, to: u32, from: u32) {
    for offset in [0, 4, 8] {
        let bits = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, bits);
    }
}

fn moved_too_little(e: &mut Engine, actor: Ptr, last: Ptr, delta: Ptr) -> bool {
    let current = position(e, actor);
    typed_call!(
        pathing::FAMILY,
        0x0043_9ef0,
        pathing::point::subtract(e, last.cast(), delta.cast(), current.cast())
    );
    let distance = typed_call!(
        pathing::FAMILY,
        0x0045_7990,
        pathing::point::length(e, delta.cast())
    );
    x87_load32(setting(e, 0x011c_f968)) > f64::from(distance)
}

// Typed from 009cff90
/// Check one local direction per update. A return of four skips the rest
/// of the cycle while the actor is pathing or has barely moved.
pub fn probe_movement(e: &mut Engine, limits: Ptr, actor: u32, direction: u32) -> u32 {
    let base = limits.addr();
    if e.mem.u8(base + 1) == 0 {
        for (offset, group) in [(10, 5u32), (11, 6), (12, 3), (13, 4)] {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            let present = e.vcall(process, 0x408, &args![group]).u8();
            e.mem.set_u8(base + offset, present);
        }
        e.mem.set_u8(base + 1, 1);
    }
    let who = Ptr::new(actor);
    if e.mem.u8(base) == 0
        && typed_call!(FAMILY, 0x008b_3bd0, super::actor_update::is_pathing(e, who))
    {
        return 4;
    }
    e.with_stack(0x100, |e, frame| {
        let last = limits.byte_add(0x10);
        if e.mem.u8(base) == 0
            && direction == 0
            && moved_too_little(e, who, last, frame.byte_add(0xc0))
        {
            return 4;
        }
        let current = position(e, who);
        copy_xyz(e, last.addr(), current.addr());
        let matrix = frame.byte_add(0xdc);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix.addr()));
        let heading = e.vcall(actor, 0x2bc, &args![0u32]).f64();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0c90,
            crate::cell_refs::bgsdecalmanager::fn_004a0c90(
                e,
                crate::word_as(matrix),
                crate::word_as(x87_store32(heading))
            )
        );
        let (width, length) = movement_extents(e, who);
        let moves = typed_call!(FAMILY, 0x0088_46e0, actor_frame::mover_flags(e, who));
        // Back, forward, left, right. The frame keeps a separate point and two
        // temporaries for each direction, which the path query sees by address.
        let (mask, animation) = match direction {
            0 => (2u16, 13),
            1 => (1, 12),
            2 => (4, 10),
            3 => (8, 11),
            _ => return 1,
        };
        let lateral = direction >= 2;
        let size = if lateral { width } else { length }.to_bits();
        let negative = direction & 1 == 0;
        let offset = if negative {
            x87_store32(-x87_load32(size))
        } else {
            size
        };
        let (x, y) = if lateral {
            (offset, 0u32)
        } else {
            (0u32, offset)
        };
        let point = frame.byte_add(0xb4 - 12 * direction);
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, point.addr(), x, y, 0u32)
        );
        if moves & u32::from(mask) != 0 {
            let component = point.addr() + if lateral { 0 } else { 4 };
            let initial = x87_load32(e.mem.u32(component));
            let doubled = if negative {
                x87_sub(initial, x87_m32(size))
            } else {
                x87_add(initial, x87_m32(size))
            };
            e.mem.set_u32(component, x87_store32(doubled));
        }
        let rotated = frame.byte_add(0x84 - 24 * direction);
        let summed = frame.byte_add(0x78 - 24 * direction);
        let delta = typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4500,
            crate::dispatch::math::rotate(e, matrix.cast(), rotated.cast(), point.cast())
        );
        let world = typed_call!(
            pathing::FAMILY,
            0x0043_9e90,
            pathing::point::add(e, delta.cast(), summed.cast(), last.cast())
        );
        copy_xyz(e, point.addr(), world.addr());
        let clear = e.mem.u8(base + animation) != 0
            && typed_call!(
                FAMILY,
                0x009d_0590,
                super::combat_groups::combatprocedureattackmelee_test_pathing_location_from_actor(
                    e,
                    limits,
                    actor,
                    point.addr()
                ); inline
            );
        typed_call!(
            FAMILY,
            0x009d_0530,
            methods::combatprocedureattackmelee_clear_s_restricted_moves(e, limits, mask, clear)
        );
        1
    })
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x009c_c240, update_melee(Ptr)),
        entry!(0x009c_c510, decide_combat(Ptr)),
        entry!(0x009c_cb20,pick_attack(Ptr,bool,f32,f32,bool,bool,bool,Ptr,Ptr)->u32),
        entry!(0x009c_cfb0, update_block(Ptr)),
        entry!(0x009c_d150, reconsider_block(Ptr)),
        entry!(0x009c_d430, choose_spacing(Ptr)),
        entry!(0x009c_d5e0, choose_maneuver(Ptr)),
        entry!(0x009c_db00, update_dodge(Ptr)),
        entry!(0x009c_e1d0, update_advance(Ptr)),
        entry!(0x009c_e5b0, path_to_melee_point(Ptr, u32)),
        entry!(0x009c_e870,select_power_attack(Ptr,f32,f32,u32,u32,u32)->u32),
        entry!(0x009c_f090, attempt_power_attack(Ptr, f32, f32)),
        entry!(0x009c_f420,allows_power_attack(Ptr,u32)->bool),
        entry!(0x009c_f700, display_melee_state(Ptr, u32, u32, u32)),
        entry!(0x009c_ff90, probe_movement(Ptr, u32, u32) -> u32),
    ]
}
