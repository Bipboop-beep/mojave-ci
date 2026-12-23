//! Ranged attack control, target selection and firing checks.
use super::{
    combat_procedures,
    combat_utilities::{copy_point, PointArg},
};
use engine_core::{
    args, entry,
    typed::leaf,
    typed_call,
    x87::{x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub},
    AbiFn, Engine, Ptr,
};
fn direction_attack(direction: i8) -> Option<u32> {
    match direction {
        0x33..=0x38 => Some(0x26 + u32::from(direction.to_le_bytes()[0] - 0x33) * 6),
        0x6c => Some(0x1a),
        _ => None,
    }
}
fn setting_bits(e: &mut Engine, setting: u32) -> u32 {
    let address = super::components::component_setting_value_address(e, setting);
    e.mem.u32(address)
}
fn point_words(e: &Engine, at: u32) -> [u32; 3] {
    PointArg::load(e, at).0
}
const TARGETED_POINT: u32 = 0x14;
const EXPLOSIVE_PROJECTILE_BLOCKED_TIMER: u32 = 0x20;
const FIRING_TIMER: u32 = 0x28;
const COOLDOWN_TIMER: u32 = 0x30;
const FIRE_DELAY_TIMER: u32 = 0x38;
const SUPPRESSIVE_FIRE_TIMER: u32 = 0x40;
const COMBAT_MANAGER: u32 = 0x011f_1958;
const DIALOGUE_MANAGER: u32 = 0x011f_1708;
const SLOT_TEST_3F8: u32 = 0x3f8;
const SLOT_FIRE_KIND: u32 = 0x3e4;
const SLOT_TEST_438: u32 = 0x438;
const SLOT_SET_43C: u32 = 0x43c;
const SLOT_ANIMATION: u32 = 0x1e4;
const SLOT_POSITION: u32 = 0x1f4;
const SLOT_HAS_PROCESS: u32 = 0x100;
const SLOT_TEST_22C: u32 = 0x22c;
const SLOT_SEQUENCE_ANIMATION: u32 = 0x10;
const SETTING_AUTOMATIC_WEAPON_BURST_FIRE_TIME: u32 = 0x011c_eef0;
const SETTING_AUTOMATIC_WEAPON_BURST_COOLDOWN_TIME: u32 = 0x011c_f21c;
const SETTING_COMBAT_IRON_SIGHTS_DISTANCE: u32 = 0x011c_ebf8;
const SETTING_COMBAT_FIRING_ARC_STATIONARY_TURN_MULT: u32 = 0x011c_fb84;
const SETTING_EXPLOSIVE_PROJECTILE_BLOCKED_WAIT_TIME: u32 = 0x011c_f8ec;
const TWO_FLOAT: u32 = 0x0101_62c0;
const TWO_PI_FLOAT: u32 = 0x0101_ff50;
const LARGEST_FLOAT: u32 = 0x0109_0e90;
const HALF_DOUBLE: u32 = 0x0101_1588;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const RADIANS_PER_DEGREE_DOUBLE: u32 = 0x0102_3128;
const DEFAULT_POINT: u32 = 0x011f_426c;
const TEXT_MISSING_WEAPON: u32 = 0x0109_0a00;
const TEXT_OUTSIDE_FOV: u32 = 0x0109_0f18;
// Typed from 009d0a30
pub fn update(e: &mut Engine, this: Ptr) {
    const FRAME: u32 = 0x150;
    let t = this.addr();
    e.with_stack(FRAME, |e, base| {
        let ebp = base.addr() + FRAME;
        let targeted = ebp - 0x34;
        let attacker = typed_call!(super::FAMILY,0x0099_6de0,super::operations::combat_procedure_get_attacker(e, crate::word_as(t)));
        let target = typed_call!(super::FAMILY,0x0099_6e00,super::operations::combat_procedure_get_target(e, crate::word_as(t)));
        let combat_state = combat_procedures::combat_state(e,this).addr();
        let controller = combat_procedures::controller(e,this).addr();
        let group = typed_call!(crate::forms::FAMILY,0x004f_b070,crate::forms::bgs_explosion::word_at_80(e, crate::word_as(controller)));
        let controller = combat_procedures::controller(e,this).addr();
        let weapon = typed_call!(crate::interface::FAMILY,0x0070_31c0,crate::interface::interface_cpp::fn_007031c0(e, controller));
        let animation = e.vcall(attacker, SLOT_ANIMATION, &args![]).u32();
        if weapon == 0
            || animation == 0
            || e.call(0x0052_5a90, &args![weapon, attacker]).u32() == 0
        {
            typed_call!(super::FAMILY,0x009c_aac0,super::lifecycle::combatprocedureactivateobject_initialize_field_c(e, crate::word_as(t), TEXT_MISSING_WEAPON));
            return;
        }
        let controller = combat_procedures::controller(e,this).addr();
        let style = typed_call!(super::FAMILY,0x0098_0070,super::fields::combatcontroller_read_u32_at_f4(e, crate::word_as(controller)));
        let field_of_view = x87_store32(f64::from(typed_call!(crate::sky::FAMILY,0x0063_9aa0,crate::sky::precipitation::float_at_48(e, crate::word_as(style)))));
        if x87_load32(field_of_view) > e.global::<f64>(ZERO_DOUBLE) && target != 0 {
            let two_pi = x87_quiet_bits(e.global::<u32>(TWO_PI_FLOAT));
            let radians = x87_store32(x87_mul(
                x87_load32(field_of_view),
                e.global::<f64>(RADIANS_PER_DEGREE_DOUBLE),
            ));
            let position = e.vcall(target, SLOT_POSITION, &args![]).u32();
            if !typed_call!(super::FAMILY,0x009a_6d70,super::combat_utilities::facing::is_target_within_firing_arc(e, crate::word_as(attacker), crate::word_as(position), crate::word_as(radians), crate::word_as(two_pi)))
            {
                typed_call!(super::FAMILY,0x009c_aac0,super::lifecycle::combatprocedureactivateobject_initialize_field_c(e, crate::word_as(t), TEXT_OUTSIDE_FOV));
                return;
            }
        }
        let projectile = e.call(0x0052_5a90, &args![weapon, attacker]).u32();
        let automatic = u8::from(typed_call!(crate::forms::FAMILY,0x0052_4b40,crate::forms::operations::tesobjectweap_address_of_data(e, crate::word_as(weapon))));
        let bursts = automatic != 0 || engine_core::typed_call!(crate::forms::FAMILY, 0x0064_5c80, crate::forms::unplaced_a_009::weapon_has_flag_0x200(e, crate::word_as(weapon)));
        let mut too_close = false;
        typed_call!(super::FAMILY,0x009d_1c90,super::combat_behavior::calculate_targeted_point(e, crate::word_as(this), crate::word_as(Ptr::<()>::new(targeted)), 0u32); inline);
        let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, attacker));
        let mut can_fire = e.vcall(object, SLOT_TEST_3F8, &args![]).bool()
            || typed_call!(super::FAMILY,0x0089_4900,super::actor_steps::is_attacking(e, crate::word_as(attacker)));
        let controller = combat_procedures::controller(e,this).addr();
        if typed_call!(super::FAMILY,0x0098_1970,super::operations::combat_controller_is_switching_weapons(e, crate::word_as(controller))) {
            can_fire = false;
        }
        if e.mem.u32(t+16) != 0 && !can_fire {
            typed_call!(super::FAMILY,0x009d_1c30,super::operations::stop_firing(e, crate::word_as(this)));
            e.mem.set_u32(t+16, 0);
        }
        if can_fire {
            let minimum = ebp - 0x84;
            let optimal = ebp - 0x80;
            let maximum = ebp - 0x7c;
            let point = ebp - 0x90;
            let difference = ebp - 0x74;
            for local in [minimum, optimal, maximum] {
                e.mem.set_u32(local, 0.0f32.to_bits());
            }
            let controller = combat_procedures::controller(e,this).addr();
            typed_call!(super::FAMILY,0x009a_9180,super::combat_utilities::sectors::combat_utilities_compute_optimal_weapon_ranges(e, crate::word_as(controller), crate::word_as(weapon), crate::word_as(minimum), crate::word_as(optimal), crate::word_as(maximum)));
            copy_point(e, targeted, point);
            if target != 0 {
                let position = e.vcall(target, SLOT_POSITION, &args![]).u32();
                let z = x87_quiet_bits(e.mem.u32(position + 8));
                e.mem.set_u32(point + 8, z);
            }
            let position = e.vcall(attacker, SLOT_POSITION, &args![]).u32();
            typed_call!(crate::pathing::FAMILY,0x0043_9ef0,crate::pathing::point::subtract(e, crate::word_as(point), crate::word_as(difference), crate::word_as(position)));
            let squared = x87_store32(f64::from(typed_call!(crate::pathing::FAMILY,0x004a_7290,crate::pathing::point::length_squared(e, crate::word_as(difference)))));
            let far = e.mem.u32(maximum);
            if x87_load32(squared) > x87_mul(x87_load32(far), x87_m32(far)) {
                can_fire = false;
            }
            let near = e.mem.u32(minimum);
            if x87_load32(squared) < x87_mul(x87_load32(near), x87_m32(near)) {
                too_close = true;
            }
        }
        if typed_call!(super::FAMILY,0x0097_fb20,super::fields::combatcontroller_read_u8_at_71(e, crate::word_as(combat_state))).to_le_bytes()[0] != 0 {
            copy_point(e, targeted, t + TARGETED_POINT);
        }
        if typed_call!(super::FAMILY,0x0097_fb20,super::fields::combatcontroller_read_u8_at_71(e, crate::word_as(combat_state))).to_le_bytes()[0] != 0
            && engine_core::typed_call!(crate::ai::FAMILY, 0x0097_ee90, crate::ai::run_0097ee60::fn_0097ee90(e, crate::word_as(combat_state)))
            && can_fire
        {
            match e.mem.u32(t+16) {
                1 => {
                    if bursts {
                        if !typed_call!(super::FAMILY,0x0097_fa50,super::process_actions::combatcontroller_get_step(e, crate::word_as(t + FIRING_TIMER))) {
                            let stamp = typed_call!(super::FAMILY,0x009d_1b70,super::lifecycle::combatprocedureattackranged_get_field_a4(e, combat_state, ebp - 0xfc));
                            let last = typed_call!(crate::pathing::FAMILY,0x006a_7f50,crate::pathing::search::first_float(e, crate::word_as(stamp)));
                            let never = -x87_load32(e.global::<u32>(LARGEST_FLOAT));
                            if never != last {
                                let mut burst = x87_quiet_bits(setting_bits(
                                    e,
                                    SETTING_AUTOMATIC_WEAPON_BURST_FIRE_TIME,
                                ));
                                let group = typed_call!(crate::extra_data::FAMILY,0x0043_01b0,crate::extra_data::objects::sequence_word(e, animation, crate::word_as(4u32)));
                                let kind = typed_call!(crate::animation::FAMILY,0x005f_2440,crate::animation::anim_group::type_of(e, crate::word_as(u32::from(group))));
                                if kind == 0x50
                                    || typed_call!(crate::animation::FAMILY,0x005f_2440,crate::animation::anim_group::type_of(e, crate::word_as(u32::from(group))))
                                        == 0x56
                                {
                                    let out = ebp - 0x9c;
                                    let map = typed_call!(crate::animation::FAMILY,0x0049_7280,crate::animation::idle_save::sequence_map_of(e, crate::word_as(animation))).addr();
                                    if typed_call!(crate::animation::FAMILY,0x0049_c390,crate::animation::sequence_map::get_at(e, crate::word_as(map), crate::word_as(u32::from(group)), crate::word_as(out)))
                                    {
                                        let sequence = e.mem.u32(out);
                                        let inner = e
                                            .vcall(
                                                sequence,
                                                SLOT_SEQUENCE_ANIMATION,
                                                &args![u32::MAX],
                                            )
                                            .u32();
                                        let anim_group =
                                            typed_call!(crate::animation::FAMILY,0x0048_f7f0,crate::animation::anim_object::sequence_group(e, crate::word_as(inner))).addr();
                                        let start = x87_store32(
                                            f64::from(typed_call!(crate::animation::FAMILY,0x005f_3780,crate::animation::anim_group::time_at(e, crate::word_as(anim_group), 0u32))),
                                        );
                                        let end = x87_store32(
                                            f64::from(typed_call!(crate::animation::FAMILY,0x005f_3780,crate::animation::anim_group::time_at(e, crate::word_as(anim_group), 1u32))),
                                        );
                                        burst = x87_store32(x87_add(
                                            x87_sub(x87_load32(end), x87_m32(start)),
                                            x87_m32(burst),
                                        ));
                                    }
                                }
                                typed_call!(super::FAMILY,0x008d_7f40,super::methods::highprocess_update_clock(e, crate::word_as(t + FIRING_TIMER), crate::word_as(burst)));
                            }
                        }
                        if typed_call!(super::FAMILY,0x0097_fa50,super::process_actions::combatcontroller_get_step(e, crate::word_as(t + FIRING_TIMER)))
                            && typed_call!(super::FAMILY,0x008d_7f80,super::process_actions::highprocess_test_clock(e, crate::word_as(t + FIRING_TIMER)))
                        {
                            typed_call!(super::FAMILY,0x009d_1c30,super::operations::stop_firing(e, crate::word_as(this)));
                            let cooldown =
                                setting_bits(e, SETTING_AUTOMATIC_WEAPON_BURST_COOLDOWN_TIME);
                            typed_call!(super::FAMILY,0x008d_7f40,super::methods::highprocess_update_clock(e, crate::word_as(t + COOLDOWN_TIMER), crate::word_as(x87_quiet_bits(cooldown))));
                            e.mem.set_u32(t+16, 2);
                        }
                    }
                }
                2 => {
                    if typed_call!(super::FAMILY,0x008d_7f80,super::process_actions::highprocess_test_clock(e, crate::word_as(t + COOLDOWN_TIMER))) {
                        typed_call!(super::FAMILY,0x009d_1b90,super::combat_procedures::combatprocedureattackranged_update_timestamp_set(e, combat_state); inline);
                        typed_call!(super::FAMILY,0x009d_1bc0,super::operations::combatprocedureattackranged_invoke_controller_actor(e, crate::word_as(this), crate::word_as(automatic)));
                        e.mem.set_u32(t+16, 1);
                    }
                }
                _ => {
                    typed_call!(crate::forms::FAMILY,0x0091_0b10,crate::forms::entry_conditions::tes_weight_form_initialize_data_component(e, crate::word_as(t + SUPPRESSIVE_FIRE_TIMER)));
                    typed_call!(super::FAMILY,0x009d_1bc0,super::operations::combatprocedureattackranged_invoke_controller_actor(e, crate::word_as(this), crate::word_as(automatic)));
                    e.mem.set_u32(t+16, 1);
                }
            }
        } else {
            match e.mem.u32(t+16) {
                0 => {
                    if can_fire
                        && !typed_call!(super::FAMILY,0x008d_7f80,super::process_actions::highprocess_test_clock(e, crate::word_as(t + SUPPRESSIVE_FIRE_TIMER)))
                    {
                        typed_call!(super::FAMILY,0x009d_1bc0,super::operations::combatprocedureattackranged_invoke_controller_actor(e, crate::word_as(this), crate::word_as(automatic)));
                        e.mem.set_u32(t+16, 3);
                    }
                }
                1 => {
                    typed_call!(super::FAMILY,0x009d_1bc0,super::operations::combatprocedureattackranged_invoke_controller_actor(e, crate::word_as(this), crate::word_as(automatic)));
                    e.mem.set_u32(t+16, 3);
                    let two = x87_quiet_bits(e.global::<u32>(TWO_FLOAT));
                    typed_call!(super::FAMILY,0x008d_7f40,super::methods::highprocess_update_clock(e, crate::word_as(t + SUPPRESSIVE_FIRE_TIMER), crate::word_as(two)));
                }
                2 => {
                    if typed_call!(super::FAMILY,0x008d_7f80,super::process_actions::highprocess_test_clock(e, crate::word_as(t + COOLDOWN_TIMER))) {
                        typed_call!(super::FAMILY,0x009d_1bc0,super::operations::combatprocedureattackranged_invoke_controller_actor(e, crate::word_as(this), crate::word_as(automatic)));
                        e.mem.set_u32(t+16, 3);
                        let two = x87_quiet_bits(e.global::<u32>(TWO_FLOAT));
                        typed_call!(super::FAMILY,0x008d_7f40,super::methods::highprocess_update_clock(e, crate::word_as(t + SUPPRESSIVE_FIRE_TIMER), crate::word_as(two)));
                    }
                }
                3 => {
                    if typed_call!(super::FAMILY,0x008d_7f80,super::process_actions::highprocess_test_clock(e, crate::word_as(t + SUPPRESSIVE_FIRE_TIMER)))
                    {
                        typed_call!(super::FAMILY,0x009d_1c30,super::operations::stop_firing(e, crate::word_as(this)));
                        e.mem.set_u32(t+16, 0);
                    }
                }
                _ => {}
            }
        }
        // 009d10f3: JIP's G91 (a fix) replaces this cooldown test with one in real
        // milliseconds; the seam answers its byte (words: the combat state). One load while
        // JIP is not installed.
        if target != 0 && {
            let jip = if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
                e.site(0x009d_10f3, &[combat_state])
            } else {
                None
            };
            match jip {
                Some(ready) => ready & 0xff != 0,
                None => engine_core::typed_call!(crate::ai::FAMILY, 0x0097_ee90, crate::ai::run_0097ee60::fn_0097ee90(e, crate::word_as(combat_state))),
            }
        } {
            let manager = e.global::<u32>(DIALOGUE_MANAGER);
            let controller = combat_procedures::controller(e,this).addr();
            typed_call!(super::FAMILY,0x0098_3970,super::operations::combat_dialogue_manager_start_dialogue(e, crate::word_as(manager), controller, 2u32, 0u32, crate::word_as(0u32)));
        }
        let mut iron_sights = false;
        if target != 0 {
            let distance = setting_bits(e, SETTING_COMBAT_IRON_SIGHTS_DISTANCE);
            let scale = f64::from(typed_call!(super::FAMILY,0x008f_7710,super::fields::middle_high_process_get_alpha_mult(e, crate::word_as(weapon))));
            let limit = x87_store32(x87_mul(scale, x87_m32(distance)));
            let difference = ebp - 0xb4;
            let target_position = e.vcall(target, SLOT_POSITION, &args![]).u32();
            let attacker_position = e.vcall(attacker, SLOT_POSITION, &args![]).u32();
            typed_call!(crate::pathing::FAMILY,0x0043_9ef0,crate::pathing::point::subtract(e, crate::word_as(attacker_position), crate::word_as(difference), crate::word_as(target_position)));
            let squared = f64::from(typed_call!(crate::pathing::FAMILY,0x004a_7290,crate::pathing::point::length_squared(e, crate::word_as(difference))));
            if x87_mul(x87_load32(limit), x87_m32(limit)) < squared {
                iron_sights = true;
            }
        }
        let controller = combat_procedures::controller(e,this).addr();
        typed_call!(super::FAMILY,0x009d_09f0,super::fields::combatprocedureattackranged_write_u8_at_c6(e, controller, crate::word_as(u8::from(iron_sights))));
        if f64::from(typed_call!(super::FAMILY,0x009d_1b10,super::methods::combatprocedureattackranged_get_step(e, weapon)))
            > e.global::<f64>(ZERO_DOUBLE)
        {
            let mut arc = x87_store32(x87_mul(
                f64::from(typed_call!(super::FAMILY,0x009d_1b10,super::methods::combatprocedureattackranged_get_step(e, weapon))),
                e.global::<f64>(RADIANS_PER_DEGREE_DOUBLE),
            ));
            if !typed_call!(super::FAMILY,0x008b_3bd0,super::actor_update::is_pathing(e, crate::word_as(attacker))) {
                let multiplier = setting_bits(e, SETTING_COMBAT_FIRING_ARC_STATIONARY_TURN_MULT);
                arc = x87_store32(x87_mul(x87_load32(arc), x87_m32(multiplier)));
            }
            let within = typed_call!(crate::cell_refs::FAMILY,0x0043_9090,crate::cell_refs::operations::multi_bound_marker_data_differs(e, crate::word_as(t + TARGETED_POINT), crate::word_as(DEFAULT_POINT)))
                && {
                    let largest = x87_quiet_bits(e.global::<u32>(LARGEST_FLOAT));
                    typed_call!(super::FAMILY,0x009a_6d70,super::combat_utilities::facing::is_target_within_firing_arc(e, crate::word_as(attacker), crate::word_as(t + TARGETED_POINT), crate::word_as(arc), crate::word_as(largest)))
                };
            let controller = combat_procedures::controller(e,this).addr();
            typed_call!(super::FAMILY,0x009d_0a10,super::fields::combatprocedureattackranged_write_u8_at_142(e, controller, crate::word_as(if within { 4 } else { 0 })));
        }
        if e.mem.u32(t+16) == 0 {
            let look = target != 0
                && !(typed_call!(super::FAMILY,0x008b_3c10,super::actor_pathing::waiting_for_path(e, crate::word_as(combat_state))).to_le_bytes()[0] != 0)
                && (typed_call!(super::FAMILY,0x0097_fb20,super::fields::combatcontroller_read_u8_at_71(e, crate::word_as(combat_state))).to_le_bytes()[0] != 0
                    || (typed_call!(super::FAMILY,0x0099_8980,super::combat_procedures::combatstate_test_time_stamp_elapsed(e, crate::word_as(combat_state)))
                        && engine_core::typed_call!(crate::ai::FAMILY, 0x0097_ee90, crate::ai::run_0097ee60::fn_0097ee90(e, crate::word_as(combat_state)))));
            if look {
                if typed_call!(crate::cell_refs::FAMILY,0x0043_9090,crate::cell_refs::operations::multi_bound_marker_data_differs(e, crate::word_as(t + TARGETED_POINT), crate::word_as(DEFAULT_POINT)))
                    || typed_call!(super::FAMILY,0x0099_abc0,super::combat_procedures::combat_state_get_last_seen_target_firing_location(e, crate::word_as(combat_state), crate::word_as(t + TARGETED_POINT)))
                {
                    typed_call!(super::FAMILY,0x0099_6e60,super::operations::combat_procedure_set_look_at_target(e, crate::word_as(t), crate::word_as(t + TARGETED_POINT), crate::word_as(2u32)));
                } else {
                    typed_call!(super::FAMILY,0x0099_6ea0,super::operations::combat_procedure_clear_look_at_target(e, crate::word_as(t)));
                }
            } else {
                typed_call!(super::FAMILY,0x0099_6ea0,super::operations::combat_procedure_clear_look_at_target(e, crate::word_as(t)));
            }
            return;
        }
        if engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_90c0, crate::cell_refs::multiboundmarkerdata::multi_bound_marker_data_extents_equal(e, crate::word_as(t + TARGETED_POINT), crate::word_as(DEFAULT_POINT)))
        {
            copy_point(e, targeted, t + TARGETED_POINT);
        }
        if typed_call!(crate::cell_refs::FAMILY,0x0043_9090,crate::cell_refs::operations::multi_bound_marker_data_differs(e, crate::word_as(t + TARGETED_POINT), crate::word_as(DEFAULT_POINT)))
        {
            typed_call!(super::FAMILY,0x0099_6e60,super::operations::combat_procedure_set_look_at_target(e, crate::word_as(t), crate::word_as(t + TARGETED_POINT), crate::word_as(4u32)));
        }
        if e.mem.u32(t+16) == 2 {
            return;
        }
        if !typed_call!(super::FAMILY,0x009d_1de0,super::combat_procedures::aim_at_target(e, crate::word_as(this)); inline) && !too_close {
            return;
        }
        if !typed_call!(super::FAMILY,0x008d_7f80,super::process_actions::highprocess_test_clock(e, crate::word_as(t + FIRE_DELAY_TIMER))) {
            return;
        }
        let mut fire = false;
        let mut ready = true;
        if automatic != 0 {
            let mut animation_ok = true;
            let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, attacker));
            ready = e.vcall(object, SLOT_TEST_438, &args![attacker]).bool();
            let group = typed_call!(crate::extra_data::FAMILY,0x0043_01b0,crate::extra_data::objects::sequence_word(e, animation, crate::word_as(4u32)));
            if typed_call!(crate::animation::FAMILY,0x005f_25d0,crate::animation::anim_group::category_9(e, crate::word_as(u32::from(group)))) {
                let state = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::interface::FAMILY, 0x0070_f490, crate::interface::interface_manager::fn_0070f490(e, crate::word_as(animation), crate::word_as(4u32)))).i32();
                if !(1..2).contains(&state) {
                    animation_ok = false;
                }
            }
            if animation_ok && ready {
                fire = true;
            }
        } else {
            let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, attacker));
            let kind = e.vcall(object, SLOT_FIRE_KIND, &args![]).i32();
            if kind == -1
                || (kind == 4 && engine_core::typed_call!(crate::interface::FAMILY, 0x0070_f490, crate::interface::interface_manager::fn_0070f490(e, crate::word_as(animation), crate::word_as(4u32))) == 3)
            {
                fire = true;
            }
        }
        if !fire {
            return;
        }
        let hit_point = ebp - 0x14;
        let hit_reference = ebp - 0x3c;
        let fraction = ebp - 0x64;
        let firing = ebp - 0x54;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, hit_point));
        e.mem.set_u32(hit_reference, 0);
        e.mem.set_u32(ebp - 0x38, 0);
        e.mem.set_u32(fraction, 0.0f32.to_bits());
        typed_call!(super::FAMILY,0x009a_82b0,super::combat_utilities::projection::get_back_projected_attacker_firing_location(e, crate::word_as(firing), crate::word_as(attacker)));
        let [fx, fy, fz] = point_words(e, firing);
        let [tx, ty, tz] = point_words(e, targeted);
let hit=typed_call!(super::FAMILY,0x009a_6e90,super::combat_utilities::los::calculate_projectile_los(e,Ptr::new(attacker),Ptr::new(projectile),0f32,PointArg([fx,fy,fz]),PointArg([tx,ty,tz]),Ptr::new(hit_point),Ptr::new(hit_reference),Ptr::new(fraction)));
        if hit {
            let mut clear = false;
            let blocker = e.mem.u32(hit_reference);
            match e.mem.u32(t+16) {
                1 => {
                    if blocker != 0 && e.vcall(blocker, SLOT_HAS_PROCESS, &args![]).bool() {
                        e.mem.set_u32(ebp - 0x38, blocker);
                        let target = typed_call!(super::FAMILY,0x0099_6e00,super::operations::combat_procedure_get_target(e, crate::word_as(t)));
                        if blocker == target
                            || typed_call!(super::FAMILY,0x0098_65b0,super::operations::combat_group_is_target(e, crate::word_as(group), crate::word_as(blocker)))
                        {
                            clear = true;
                        }
                    }
                    if !clear {
                        let explosion = typed_call!(crate::forms::FAMILY,0x004f_d3c0,crate::forms::fields::read_u32_at_84(e, crate::word_as(projectile)));
                        if explosion != 0 {
                            let difference = ebp - 0xd8;
                            typed_call!(crate::pathing::FAMILY,0x0043_9ef0,crate::pathing::point::subtract(e, crate::word_as(hit_point), crate::word_as(difference), crate::word_as(targeted)));
                            let distance =
                                x87_store32(f64::from(typed_call!(crate::pathing::FAMILY,0x0045_7990,crate::pathing::point::length(e, crate::word_as(difference)))));
                            let radius = f64::from(typed_call!(crate::forms::FAMILY,0x0047_7900,crate::forms::inventory_updates::bgs_explosion_get_radius_bs_units(e, crate::word_as(explosion))));
                            if x87_load32(distance) <= radius {
                                clear = true;
                            }
                        }
                    }
                }
                3 => {
                    let blocker_has_process =
                        blocker != 0 && e.vcall(blocker, SLOT_HAS_PROCESS, &args![]).bool();
                    if !blocker_has_process {
                        if x87_load32(e.mem.u32(fraction)) > e.global::<f64>(HALF_DOUBLE) {
                            clear = true;
                        }
                    } else if blocker != 0
                        && e.vcall(blocker, SLOT_HAS_PROCESS, &args![]).bool()
                        && !e.vcall(blocker, SLOT_TEST_22C, &args![0u32]).bool()
                        && typed_call!(super::FAMILY,0x0098_65b0,super::operations::combat_group_is_target(e, crate::word_as(group), crate::word_as(blocker)))
                    {
                        clear = true;
                    }
                    if !clear {
                        e.mem.set_u32(t+16, 0);
                        typed_call!(super::FAMILY,0x009d_1c30,super::operations::stop_firing(e, crate::word_as(this)));
                        typed_call!(crate::forms::FAMILY,0x0091_0b10,crate::forms::entry_conditions::tes_weight_form_initialize_data_component(e, crate::word_as(t + SUPPRESSIVE_FIRE_TIMER)));
                        return;
                    }
                }
                _ => {}
            }
            if clear {
                let state = combat_procedures::combat_state(e,this).addr();
                typed_call!(super::FAMILY,0x0097_cd10,super::fields::combatactions_write_u8_at_72(e, crate::word_as(state), crate::word_as(0u32)));
            } else {
                let state = combat_procedures::combat_state(e,this).addr();
                if !(typed_call!(super::FAMILY,0x008b_3c90,super::actor_pathing::stop_movement_next_update(e, crate::word_as(state))).to_le_bytes()[0] != 0) {
                    let state = combat_procedures::combat_state(e,this).addr();
                    typed_call!(super::FAMILY,0x0097_cd10,super::fields::combatactions_write_u8_at_72(e, crate::word_as(state), crate::word_as(1u32)));
                }
                return;
            }
        }
        let explosion = typed_call!(crate::forms::FAMILY,0x004f_d3c0,crate::forms::fields::read_u32_at_84(e, crate::word_as(projectile)));
        if explosion != 0 {
            let aim = ebp - 0xe8;
            if hit {
                copy_point(e, hit_point, aim);
            } else {
                copy_point(e, t + TARGETED_POINT, aim);
            }
            let [fx, fy, fz] = point_words(e, firing);
            let [ax, ay, az] = point_words(e, aim);
            let time = x87_store32(
f64::from(typed_call!(super::FAMILY,0x009a_7e00,super::combat_utilities::los::compute_projectile_time(e,Ptr::new(projectile),PointArg([fx,fy,fz]),PointArg([ax,ay,az]),false,0f32))),
            );
            let manager = e.global::<u32>(COMBAT_MANAGER);
            if typed_call!(super::FAMILY,0x0099_2720,super::combat_decisions::check_explosion(e, crate::word_as(manager), crate::word_as(attacker), crate::word_as(explosion), crate::word_as(aim), crate::word_as(time)))
            {
                let state = combat_procedures::combat_state(e,this).addr();
                typed_call!(crate::cell_refs::FAMILY,0x0044_2a80,crate::cell_refs::fields::modelloader_write_u32_at_78(e, crate::word_as(state), 0u32));
                typed_call!(crate::forms::FAMILY,0x0091_0b10,crate::forms::entry_conditions::tes_weight_form_initialize_data_component(e, crate::word_as(t + EXPLOSIVE_PROJECTILE_BLOCKED_TIMER)));
            } else {
                fire = false;
                if !typed_call!(super::FAMILY,0x0097_fa50,super::process_actions::combatcontroller_get_step(e, crate::word_as(t + EXPLOSIVE_PROJECTILE_BLOCKED_TIMER)))
                {
                    let wait = setting_bits(e, SETTING_EXPLOSIVE_PROJECTILE_BLOCKED_WAIT_TIME);
                    typed_call!(super::FAMILY,0x008d_7f40,super::methods::highprocess_update_clock(e, crate::word_as(t + EXPLOSIVE_PROJECTILE_BLOCKED_TIMER), crate::word_as(x87_quiet_bits(wait))));
                } else if typed_call!(super::FAMILY,0x008d_7f80,super::process_actions::highprocess_test_clock(e, crate::word_as(t + EXPLOSIVE_PROJECTILE_BLOCKED_TIMER)))
                {
                    let state = combat_procedures::combat_state(e,this).addr();
                    typed_call!(crate::cell_refs::FAMILY,0x0044_2a80,crate::cell_refs::fields::modelloader_write_u32_at_78(e, crate::word_as(state), explosion));
                }
            }
        }
        if !fire {
            return;
        }
        let direction = i8::from_ne_bytes([typed_call!(crate::animation::FAMILY,0x0049_5e40,crate::animation::anim_object::text_key_after_a(e, crate::word_as(animation), crate::word_as(0u32)))]);
        let attack = match direction_attack(direction) {
            Some(attack) => attack,
            None => {
                if weapon != 0 && engine_core::typed_call!(crate::forms::FAMILY, 0x0051_f5f0, crate::forms::unplaced_a_005::weapons::byte_at_11d(e, crate::word_as(weapon))) != 0xff {
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0051_f5f0, crate::forms::unplaced_a_005::weapons::byte_at_11d(e, crate::word_as(weapon)))
                } else {
                    0x20
                }
            }
        };
        let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, attacker));
        e.vcall(object, SLOT_SET_43C, &args![u32::from(ready)]);
        if typed_call!(super::FAMILY,0x0089_35f0,super::actor_p3::actor_queue_attack(e, crate::word_as(attacker), attack)) && automatic == 0 {
            let low_scale = f64::from(typed_call!(super::FAMILY,0x0064_5c40,super::fields::middle_high_process_get_script_refraction_power(e, crate::word_as(weapon))));
            let controller = combat_procedures::controller(e,this).addr();
            let style = typed_call!(super::FAMILY,0x0098_0070,super::fields::combatcontroller_read_u32_at_f4(e, crate::word_as(controller)));
            let low = x87_store32(x87_mul(
                f64::from(typed_call!(super::FAMILY,0x009d_1b30,super::methods::combatprocedureattackranged_get_step_2(e, style))),
                low_scale,
            ));
            let high_scale = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0064_5c60, crate::forms::unplaced_a_009::weapon_refraction_a(e, crate::word_as(weapon)))).f64();
            let controller = combat_procedures::controller(e,this).addr();
            let style = typed_call!(super::FAMILY,0x0098_0070,super::fields::combatcontroller_read_u32_at_f4(e, crate::word_as(controller)));
            let high = x87_store32(x87_mul(
                f64::from(
                    typed_call!(super::FAMILY,0x009d_1b50,super::methods::combatprocedureattackranged_get_step_3(e, crate::word_as(Ptr::<()>::new(style)))),
                ),
                high_scale,
            ));
            let delay = f64::from(typed_call!(crate::forms::FAMILY,0x0047_6b70,crate::forms::operations::random_float(e, crate::word_as(low), crate::word_as(high))));
            typed_call!(super::FAMILY,0x008d_7f40,super::methods::highprocess_update_clock(e, crate::word_as(t + FIRE_DELAY_TIMER), crate::word_as(x87_store32(delay))));
        }
        if explosion != 0 && typed_call!(super::FAMILY,0x009a_9720,super::combat_utilities::sectors::combat_utilities_is_dangerous_explosion(e, crate::word_as(explosion))) {
            let manager = e.global::<u32>(DIALOGUE_MANAGER);
            let controller = combat_procedures::controller(e,this).addr();
            typed_call!(super::FAMILY,0x0098_3970,super::operations::combat_dialogue_manager_start_dialogue(e, crate::word_as(manager), controller, 2u32, 4u32, crate::word_as(1u32)));
        }
    });
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x009d_0a30, update(Ptr))]
}
