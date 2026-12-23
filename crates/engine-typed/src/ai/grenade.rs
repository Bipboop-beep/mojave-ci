//! Combat grenade targeting and blast safety.
use super::{
    combat_groups,
    combat_utilities::{copy_point, los, PointArg},
    fields, operations, FAMILY,
};
use crate::{cell_refs, forms, interface};
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed::leaf, typed_call, AbiFn, Engine, Ptr};

fn thrower(e: &mut Engine, p: Ptr) -> Ptr {
    Ptr::new(typed_call!(
        FAMILY,
        0x0099_6de0,
        operations::combat_procedure_get_attacker(e, p)
    ))
}
fn victim(e: &mut Engine, p: Ptr) -> Ptr {
    Ptr::new(typed_call!(
        FAMILY,
        0x0099_6e00,
        operations::combat_procedure_get_target(e, p)
    ))
}
fn weapon(e: &mut Engine, p: Ptr) -> u32 {
    let owner = e.mem.u32(p.byte_add(4).addr());
    typed_call!(
        interface::FAMILY,
        0x0070_31c0,
        interface::interface_cpp::fn_007031c0(e, owner)
    )
}
fn projectile_for(e: &mut Engine, weapon: u32, actor: Ptr) -> Ptr {
    e.call(0x0052_5a90, &args![weapon, actor]).ptr()
}
fn safe_landing(
    e: &mut Engine,
    p: Ptr,
    projectile: Ptr,
    explosion: Ptr,
    enemy: Ptr,
    origin: PointArg,
) -> bool {
    e.with_stack(12, |e, landing| {
        let at = landing.addr();
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, at));
        if e.mem.u8(p.byte_add(0x14).addr()) != 0 {
            copy_point(e, p.byte_add(0x18).addr(), at);
        } else {
            copy_point(e, p.byte_add(0x24).addr(), at);
            let position = e.vcall(enemy.addr(), 0x1f4, &[]).u32();
            let height = x87_quiet_bits(e.mem.u32(position.wrapping_add(8)));
            e.mem.set_u32(at + 8, height);
        }
        let high = e.mem.u8(p.byte_add(0x30).addr());
        let destination = PointArg::load(e, at);
        let time = typed_call!(
            FAMILY,
            0x009a_7e00,
            los::compute_projectile_time(
                e,
                projectile,
                origin,
                destination,
                crate::word_as(high),
                0.0f32
            ); words
            projectile,
            origin,
            destination,
            high,
            0.0f32
        );
        typed_call!(
            FAMILY,
            0x009c_b380,
            combat_groups::combat_procedure_attack_grenade_check_explosion(
                e,
                p,
                explosion,
                landing,
                engine_core::x87::x87_quiet(time)
            ); inline
        )
    })
}

// Typed from 009cb460
pub fn grenade_aim(e: &mut Engine, p: Ptr, out: Ptr, from: Ptr) -> bool {
    let actor = thrower(e, p);
    let enemy = victim(e, p);
    let selected = weapon(e, p);
    let projectile = projectile_for(e, selected, actor);
    let explosion = Ptr::new(typed_call!(
        forms::FAMILY,
        0x004f_d3c0,
        forms::fields::read_u32_at_84(e, projectile)
    ));
    let arc = f32::from_bits(x87_quiet_bits(e.mem.u32(0x0101_2054)));
    let origin = PointArg::load(e, from.addr());
    let fixed = p.byte_add(0x14).addr();
    let high = p.byte_add(0x30);
    let aim = p.byte_add(0x24);
    let mut ok = if e.mem.u8(fixed) != 0 {
        let point = PointArg::load(e, p.byte_add(0x18).addr());
        let zero = PointArg::load(e, 0x011f_426c);
        typed_call!(
            FAMILY,
            0x009a_7670,
            los::check_projectile_arc_ov2(
                e, actor, enemy, projectile, origin, point, zero, high, aim, arc
            )
        )
    } else {
        let current = projectile_for(e, selected, actor);
        let target = victim(e, p);
        let attacker = thrower(e, p);
        typed_call!(
            FAMILY,
            0x009a_7580,
            los::check_projectile_arc(e, attacker, target, current, from, high, aim, arc)
        )
    };
    if ok {
        copy_point(e, aim.addr(), out.addr());
        if !explosion.is_null() {
            let origin = PointArg::load(e, from.addr());
            ok = safe_landing(e, p, projectile, explosion, enemy, origin);
        }
    }
    if !ok && e.mem.u8(fixed) != 0 {
        let owner = Ptr::new(e.mem.u32(p.byte_add(4).addr()));
        let state = typed_call!(
            cell_refs::FAMILY,
            0x0058_6150,
            cell_refs::records::get_tes_world_space_p_music_type(e, owner)
        );
        typed_call!(
            FAMILY,
            0x009c_b440,
            fields::combatprocedureattackgrenade_write_u8_at_73(e, state, 1u8)
        );
        typed_call!(
            FAMILY,
            0x009c_aae0,
            fields::combatprocedureactivateobject_write_u32_at_8(e, p)
        );
    }
    ok
}
fn clear_aim(e: &mut Engine, p: Ptr) {
    typed_call!(
        FAMILY,
        0x0099_6ea0,
        operations::combat_procedure_clear_look_at_target(e, p)
    );
    e.mem.set_u32(p.byte_add(0x10).addr(), 0);
}

fn owner(e: &Engine, p: Ptr) -> Ptr {
    Ptr::new(e.mem.u32(p.byte_add(4).addr()))
}

fn announce(e: &mut Engine, p: Ptr, sub: u32, flag: u8) {
    let manager = Ptr::new(e.mem.u32(0x011f_1708));
    let controller = owner(e, p).addr();
    typed_call!(
        FAMILY,
        0x0098_3970,
        operations::combat_dialogue_manager_start_dialogue(e, manager, controller, 2u32, sub, flag)
    );
}

fn in_range(e: &mut Engine, p: Ptr, actor: Ptr, selected: u32, frame: Ptr) -> bool {
    let point = typed_call!(
        FAMILY,
        0x009c_b6e0,
        super::combat_behavior::combat_procedure_attack_grenade_calculate_targeted_point(
            e, p, frame
        ); inline
    );
    let aim = p.byte_add(0x24);
    copy_point(e, point.addr(), aim.addr());
    let ranges = frame.byte_add(12);
    for off in [0, 4, 8] {
        e.mem.set_u32(ranges.addr() + off, 0);
    }
    let controller = owner(e, p);
    typed_call!(
        FAMILY,
        0x009a_9180,
        super::combat_utilities::sectors::combat_utilities_compute_optimal_weapon_ranges(
            e,
            controller,
            Ptr::new(selected),
            ranges,
            ranges.byte_add(4),
            ranges.byte_add(8)
        )
    );
    let position = e.vcall(actor.addr(), 0x1f4, &[]).u32();
    let delta = frame.byte_add(24);
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(e, aim.cast(), delta.cast(), Ptr::new(position))
    );
    let distance = typed_call!(
        crate::pathing::FAMILY,
        0x0059_5c80,
        crate::pathing::point::length_xy_squared(e, delta.cast())
    );
    let max = e.mem.u32(ranges.addr() + 8);
    use engine_core::x87::{x87_load32, x87_m32, x87_mul};
    if x87_mul(x87_load32(max), x87_m32(max)) < f64::from(distance) {
        clear_aim(e, p);
        return false;
    }
    if typed_call!(
        cell_refs::FAMILY,
        0x0043_9090,
        cell_refs::operations::multi_bound_marker_data_differs(e, aim, Ptr::new(0x011f_426c))
    ) {
        typed_call!(
            FAMILY,
            0x0099_6e60,
            operations::combat_procedure_set_look_at_target(e, p, aim, 4u8)
        );
    }
    true
}

// Typed from 009cafe0
pub fn update_grenade(e: &mut Engine, p: Ptr) {
    let actor = thrower(e, p);
    let enemy = victim(e, p);
    let controller = owner(e, p);
    let state = typed_call!(
        cell_refs::FAMILY,
        0x0058_6150,
        cell_refs::records::get_tes_world_space_p_music_type(e, controller)
    );
    let selected = weapon(e, p);
    let animation = e.vcall(actor.addr(), 0x1e4, &[]).u32();
    if selected == 0 || animation == 0 || projectile_for(e, selected, actor).is_null() {
        typed_call!(
            FAMILY,
            0x009c_aac0,
            super::lifecycle::combatprocedureactivateobject_initialize_field_c(
                e,
                p,
                0x0109_0a00u32
            )
        );
        return;
    }
    let attacking = p.byte_add(16).addr();
    let fixed = p.byte_add(20).addr();
    if typed_call!(
        FAMILY,
        0x0089_4900,
        super::actor_steps::is_attacking(e, actor)
    ) {
        e.mem.set_u32(attacking, 1);
    } else if typed_call!(
        FAMILY,
        0x008a_7570,
        super::actor_steps::anim_action(e, actor)
    ) == -1
    {
        e.mem.set_u32(attacking, 0);
    }
    if e.mem.u8(fixed) == 0 && e.mem.u32(attacking) == 0 {
        e.mem.set_u8(p.byte_add(0x30).addr(), 0);
    }
    if !engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_ee90,
        crate::ai::run_0097ee60::fn_0097ee90(e, crate::word_as(state))
    ) || typed_call!(
        FAMILY,
        0x008b_3c10,
        super::actor_pathing::waiting_for_path(e, state)
    ) != 0
    {
        if e.mem.u32(attacking) != 0 {
            clear_aim(e, p);
        }
        return;
    }
    announce(e, p, 0, 0);
    e.with_stack(0x30, |e, frame| {
        if !in_range(e, p, actor, selected, frame) {
            return;
        }
        if e.mem.u32(attacking) == 1
            && (typed_call!(
                FAMILY,
                0x008a_7570,
                super::actor_steps::anim_action(e, actor)
            ) != 4
                || engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0070_f490,
                    crate::interface::interface_manager::fn_0070f490(
                        e,
                        crate::word_as(animation),
                        crate::word_as(4u32)
                    )
                ))
                .i32()
                    > 2)
        {
            return;
        }
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor.addr()));
        if !e.vcall(process, 0x3f8, &[]).bool() {
            return;
        }
        let controller = owner(e, p);
        if typed_call!(
            FAMILY,
            0x0098_1970,
            operations::combat_controller_is_switching_weapons(e, controller)
        ) {
            return;
        }
        let projectile = projectile_for(e, selected, actor);
        let explosion = Ptr::new(typed_call!(
            forms::FAMILY,
            0x004f_d3c0,
            forms::fields::read_u32_at_84(e, projectile)
        ));
        if !explosion.is_null() {
            let at = if e.mem.u8(fixed) != 0 {
                p.byte_add(24).addr()
            } else {
                e.vcall(enemy.addr(), 0x1f4, &[]).u32()
            };
            let landing = frame.byte_add(0x24);
            copy_point(e, at, landing.addr());
            if !typed_call!(
                FAMILY,
                0x009c_b380,
                combat_groups::combat_procedure_attack_grenade_check_explosion(
                    e, p, explosion, landing, 0.0f32
                ); inline
            ) {
                return;
            }
        }
        let projectile = projectile_for(e, selected, actor);
        if e.mem.u8(fixed) == 0 {
            let arc = f32::from_bits(x87_quiet_bits(e.mem.u32(0x0101_2054)));
            if !typed_call!(
                FAMILY,
                0x009a_7580,
                los::check_projectile_arc(
                    e,
                    actor,
                    enemy,
                    projectile,
                    Ptr::NULL,
                    p.byte_add(0x30),
                    p.byte_add(0x24),
                    arc
                )
            ) {
                return;
            }
        }
        if !explosion.is_null() {
            typed_call!(
                cell_refs::FAMILY,
                0x0044_2a80,
                cell_refs::fields::modelloader_write_u32_at_78(e, state, 0u32)
            );
            typed_call!(
                forms::FAMILY,
                0x0091_0b10,
                forms::entry_conditions::tes_weight_form_initialize_data_component(
                    e,
                    p.byte_add(0x34)
                )
            );
        }
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor.addr()));
        e.vcall(process, 0x43c, &args![1u32]);
        typed_call!(
            FAMILY,
            0x0089_35f0,
            super::actor_p3::actor_queue_attack(e, actor.cast(), 0x72u32)
        );
        e.mem.set_u32(attacking, 1);
        if !explosion.is_null()
            && typed_call!(
                FAMILY,
                0x009a_9720,
                super::combat_utilities::sectors::combat_utilities_is_dangerous_explosion(
                    e, explosion
                )
            )
        {
            announce(e, p, 4, 1);
        }
    });
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x009c_afe0, update_grenade(Ptr)),
        entry!(0x009c_b460,grenade_aim(Ptr,Ptr,Ptr)->bool),
    ]
}
