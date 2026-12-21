//! Engage target procedure update: holding, dodging, approaching and optimal movement.

use super::combat_coordination::constant_bits;
use engine_core::{
    args, entry,
    typed::leaf,
    typed_call,
    x87::{x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32},
    AbiFn, Engine, Ptr,
};

const HOLDING_TIMER: u32 = 0x20;
const DODGE_LOS_TIMER: u32 = 0x28;
const DODGE_START_LOCATION: u32 = 0x34;
const DESTINATION: u32 = 0x40;
const TARGET_OPTIMAL_WORLD_LOCATION: u32 = 0x50;
const PATHING_FAILED_TIMESTAMP: u32 = 0x60;
const FIND_BEST_DODGE_LOCATION: u32 = 0x0099_e190;
const STATE_CHECK_LOCATION: u32 = 0x009a_0260;
const SLOT_POSITION: u32 = 0x1f4;
const SLOT_HAS_MOVE_ANIM: u32 = 0x408;
const RANDOM_CHANCE: u32 = 0x004d_ff00;
const HUNDREDTH_FLOAT: u32 = 0x0101_3ea4;
const TENTH_FLOAT: u32 = 0x0101_e2bc;
const QUARTER_FLOAT: u32 = 0x0101_622c;
const HALF_FLOAT: u32 = 0x0101_6248;
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
const TWO_FLOAT: u32 = 0x0101_62c0;
const FIVE_FLOAT: u32 = 0x0101_712c;
const SIXTEEN_FLOAT: u32 = 0x0101_e57c;
const TWENTY_FOUR_FLOAT: u32 = 0x0104_e0e8;
const SIXTY_FOUR_FLOAT: u32 = 0x0101_e6ec;
const HUNDRED_TWENTY_EIGHT_FLOAT: u32 = 0x0101_e704;
const HUNDRED_NINETY_TWO_FLOAT: u32 = 0x0105_36b8;
const TWO_HUNDRED_FIFTY_SIX_FLOAT: u32 = 0x0103_2adc;
const THREE_HUNDRED_EIGHTY_FOUR_FLOAT: u32 = 0x0105_0b98;
const HALF_DOUBLE: u32 = 0x0101_1588;
const ONE_DOUBLE: u32 = 0x0101_2070;
const TWO_HUNDRED_FIFTY_SIX_DOUBLE: u32 = 0x0102_31d8;
const NEAR_DISTANCE_SQUARED_DOUBLE: u32 = 0x0108_e058;
const APPROACH_DISTANCE_SQUARED_DOUBLE: u32 = 0x0109_1138;
const TEXT_PATH_BUILDING_FAILED_CLOSE: u32 = 0x0109_1558;
const TEXT_PATHING_FAILED_CLOSE: u32 = 0x0109_1590;
const TEXT_PATH_BUILDING_FAILED_FAR: u32 = 0x0109_15c8;
const TEXT_PATHING_FAILED_FAR: u32 = 0x0109_1600;
const TEXT_PATH_BUILDING_FAILED_APPROACH: u32 = 0x0109_1634;
const TEXT_PATHING_FAILED_APPROACH: u32 = 0x0109_165c;
const TEXT_PATH_BUILDING_FAILED_TARGET: u32 = 0x0109_1684;
const TEXT_PATHING_FAILED_TARGET: u32 = 0x0109_16ac;
const TEXT_PATH_BUILDING_FAILED_DODGE: u32 = 0x0109_16d4;
const TEXT_PATHING_FAILED_DODGE: u32 = 0x0109_16f4;
const TEXT_CANNOT_SETUP_TARGET_PATH: u32 = 0x0109_1714;
const TEXT_CANNOT_SETUP_DODGE_PATH: u32 = 0x0109_173c;

fn controller_of(e: &Engine, this: Ptr) -> u32 {
    super::combat_procedures::controller(e, this).addr()
}

fn copy_words(e: &mut Engine, from: u32, to: u32, words: u32) {
    for i in 0..words {
        let word = e.mem.u32(from + i * 4);
        e.mem.set_u32(to + i * 4, word);
    }
}

fn random_between(e: &mut Engine, low: u32, high: u32) -> u32 {
    let high = constant_bits(e, high);
    let low = constant_bits(e, low);
    x87_store32(f64::from(typed_call!(
        crate::forms::FAMILY,
        0x0047_6b70,
        crate::forms::operations::random_float(e, crate::word_as(low), crate::word_as(high))
    )))
}

fn build_request(e: &mut Engine, attacker: u32, request: u32, goal: u32, radius: u32) {
    typed_call!(
        crate::pathing::FAMILY,
        0x006e_2420,
        crate::pathing::requests::request_construct(e, crate::word_as(request))
    );
    let worldspace = typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(attacker)
        )
    );
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, attacker)
    );
    typed_call!(
        super::FAMILY,
        0x008b_3880,
        super::actor_pathing::build_request(
            e,
            crate::word_as(attacker),
            request,
            goal,
            cell,
            crate::word_as(worldspace),
            crate::word_as(radius),
            crate::word_as(0u32)
        )
    );
}

fn build_request_to_location(
    e: &mut Engine,
    attacker: u32,
    request: u32,
    location: u32,
    radius: u32,
) {
    typed_call!(
        crate::pathing::FAMILY,
        0x006e_2420,
        crate::pathing::requests::request_construct(e, crate::word_as(request))
    );
    let space = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, location));
    let point = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, location));
    typed_call!(
        super::FAMILY,
        0x008b_38d0,
        super::actor_pathing::build_request_ov2(
            e,
            crate::word_as(attacker),
            request,
            point,
            space,
            crate::word_as(radius),
            crate::word_as(0u32)
        )
    );
}

fn hold_or_crouch(e: &mut Engine, this: Ptr) {
    let crouch = typed_call!(super::FAMILY, 0x009d_4f50, super::combat_behavior::combatprocedureengagetarget_test_controller_byte_d4(e, crate::word_as(this)); inline)
        && {
            let half = constant_bits(e, HALF_FLOAT);
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x004d_ff00,
                crate::scene::unplaced_a_004::random_chance(e, crate::word_as(half))
            )
        };
    if crouch {
        typed_call!(
            super::FAMILY,
            0x0099_6e20,
            super::operations::combat_procedure_set_move_mode(
                e,
                crate::word_as(this),
                crate::word_as(2u32)
            )
        );
        e.mem.set_u32(this.addr() + 0x10, 2);
    } else {
        e.mem.set_u32(this.addr() + 0x10, 1);
    }
}

// Typed from 009d3b80
pub fn update(e: &mut Engine, this: Ptr) {
    const FRAME: u32 = 0x570;
    let t = this.addr();
    e.with_stack(FRAME, |e, base| {
        let ebp = base.addr() + FRAME;
        let attacker = typed_call!(super::FAMILY, 0x0099_6de0, super::operations::combat_procedure_get_attacker(e, crate::word_as(t)));
        let target = typed_call!(super::FAMILY, 0x0099_6e00, super::operations::combat_procedure_get_target(e, crate::word_as(t)));
        let controller = controller_of(e, this);
        let combat_state = (typed_call!(crate::cell_refs::FAMILY, 0x0058_6150, crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(controller)))).addr();
        if target == 0 {
            return;
        }
        let last_seen = ebp - 0x58;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, last_seen));
        if typed_call!(super::FAMILY, 0x0099_abc0, super::combat_procedures::combat_state_get_last_seen_target_firing_location(e, crate::word_as(combat_state), crate::word_as(last_seen)))
        {
            typed_call!(super::FAMILY, 0x0099_6e60, super::operations::combat_procedure_set_look_at_target(e, crate::word_as(t), crate::word_as(last_seen), crate::word_as(1u32)));
        }
        let controller = controller_of(e, this);
        if !(typed_call!(crate::facegen::FAMILY, 0x009a_0240, crate::facegen::ninode::get_fixed_normals(e, crate::word_as(controller))) != 0) {
            e.mem.set_u32(this.addr() + 0x10, 1);
            return;
        }
        let old_min = x87_quiet_bits(e.mem.u32(t + 0x14));
        let old_max = x87_quiet_bits(e.mem.u32(t + 0x18));
        let controller = controller_of(e, this);
        let weapon = typed_call!(crate::interface::FAMILY, 0x0070_31c0, crate::interface::interface_cpp::fn_007031c0(e, controller));
        let controller = controller_of(e, this);
        typed_call!(super::FAMILY, 0x009a_9180, super::combat_utilities::sectors::combat_utilities_compute_optimal_weapon_ranges(e, crate::word_as(controller), crate::word_as(weapon), crate::word_as(t + 0x14), crate::word_as(t + 0x18), crate::word_as(t + 0x1c)));

        let ranges_changed = x87_load32(old_min) != x87_load32(e.mem.u32(t + 0x14))
            || x87_load32(old_max) != x87_load32(e.mem.u32(t + 0x18));
        let target_location = ebp - 0x2c;
        let attacker_location = ebp - 0x44;
        typed_call!(crate::cell_refs::FAMILY, 0x0057_5650, crate::cell_refs::operations::tes_object_refr_get_world_location(e, crate::word_as(target), crate::word_as(target_location)));
        typed_call!(crate::cell_refs::FAMILY, 0x0057_5650, crate::cell_refs::operations::tes_object_refr_get_world_location(e, crate::word_as(attacker), crate::word_as(attacker_location)));
        let squared = x87_store32(
            f64::from(engine_core::typed_call!(crate::forms::FAMILY, 0x00527a40, crate::forms::forms_016::bgs_world_location_get_distance_squared(e, crate::word_as(attacker_location), crate::word_as(target_location)))),
        );
        let squared_of = |e: &Engine, offset: u32| {
            let range = e.mem.u32(t + offset);
            x87_mul(x87_load32(range), x87_m32(range))
        };
        let beyond_max = x87_load32(squared) > squared_of(e, 0x18);
        let within_min = x87_load32(squared) < squared_of(e, 0x14);
        let beyond_absolute = x87_load32(squared) > squared_of(e, 0x1c);
        match e.mem.u32(this.addr() + 0x10) {
            0 => {
                let wait = random_between(e, TENTH_FLOAT, HALF_FLOAT);
                typed_call!(super::FAMILY, 0x008d_7f40, super::methods::highprocess_update_clock(e, crate::word_as(t + HOLDING_TIMER), crate::word_as(wait)));
                e.mem.set_u32(this.addr() + 0x10, 1);
            }
            1 | 2 => {

                let stamp = (typed_call!(super::FAMILY, 0x0097_fb00, super::lifecycle::combatcontroller_initialize_field_98(e, crate::word_as(combat_state), crate::word_as(ebp - 0x520)))).addr();
                let since = f64::from(typed_call!(crate::cell_refs::FAMILY, 0x0043_5e00, crate::cell_refs::reference_updates::extradataobjects_query(e, crate::word_as(stamp))));
                if since > e.global::<f64>(HALF_DOUBLE)
                    && x87_load32(squared) < e.global::<f64>(APPROACH_DISTANCE_SQUARED_DOUBLE)
                    && typed_call!(super::FAMILY, 0x009a_02a0, super::combat_behavior::combat_state_check_movement(e, crate::word_as(combat_state), crate::word_as(target_location), crate::word_as(1u32), crate::word_as(0u32)))
                {
                    let request = ebp - 0x10c;
                    let minus_one = constant_bits(e, MINUS_ONE_FLOAT);
                    build_request_to_location(e, attacker, request, target_location, minus_one);
                    if typed_call!(super::FAMILY, 0x008b_3630, super::actor_pathing::set_pathfinding_goal(e, crate::word_as(attacker), request))
                    {
                        copy_words(e, target_location, t + DESTINATION, 4);
                        typed_call!(super::FAMILY, 0x0099_6e20, super::operations::combat_procedure_set_move_mode(e, crate::word_as(t), crate::word_as(1u32)));
                        e.mem.set_u32(this.addr() + 0x10, 5);
                        typed_call!(crate::pathing::FAMILY, 0x006e_2620, crate::pathing::requests::request_dtor(e, crate::word_as(request)));
                        return;
                    }
                    typed_call!(crate::pathing::FAMILY, 0x006e_2620, crate::pathing::requests::request_dtor(e, crate::word_as(request)));
                }

                if e.mem.u8(this.addr() + 0x32) != 0 {
                    let elapsed = f64::from(typed_call!(crate::cell_refs::FAMILY, 0x0043_5e00, crate::cell_refs::reference_updates::extradataobjects_query(e, crate::word_as(t + HOLDING_TIMER))));
                    if elapsed < e.global::<f64>(HALF_DOUBLE) {
                        if !(typed_call!(super::FAMILY, 0x0097_fb20, super::fields::combatcontroller_read_u8_at_71(e, crate::word_as(combat_state))) != 0) {
                            e.mem.set_u8(this.addr() + 0x31, u8::from(true,
                            ));
                            e.mem.set_u8(this.addr() + 0x32, u8::from(false,
                            ));
                        }
                    } else {
                        e.mem.set_u8(this.addr() + 0x32, u8::from(false,
                        ));
                    }
                }
                if (e.mem.u8(this.addr() + 0x31) != 0)
                    && (typed_call!(super::FAMILY, 0x008d_7f80, super::process_actions::highprocess_test_clock(e, crate::word_as(t + HOLDING_TIMER)))
                        || f64::from(typed_call!(crate::cell_refs::FAMILY, 0x0043_5e00, crate::cell_refs::reference_updates::extradataobjects_query(e, crate::word_as(t + HOLDING_TIMER))))
                            > e.global::<f64>(ONE_DOUBLE))
                {
                    e.mem.set_u8(this.addr() + 0x32, u8::from(false,
                    ));
                    e.mem.set_u8(this.addr() + 0x31, u8::from(false,
                    ));

                    let seen = typed_call!(super::FAMILY, 0x0097_fb20, super::fields::combatcontroller_read_u8_at_71(e, crate::word_as(combat_state)));
                    e.mem.set_u8(t + 0x30, seen);
                    typed_call!(crate::forms::FAMILY, 0x0091_0b10, crate::forms::entry_conditions::tes_weight_form_initialize_data_component(e, crate::word_as(t + DODGE_LOS_TIMER)));
                    let request = ebp - 0x1bc;
                    build_request(e, attacker, request, t + DODGE_START_LOCATION, 0);
                    if typed_call!(super::FAMILY, 0x008b_3630, super::actor_pathing::set_pathfinding_goal(e, crate::word_as(attacker), request))
                    {
                        typed_call!(super::FAMILY, 0x0099_6e20, super::operations::combat_procedure_set_move_mode(e, crate::word_as(t), crate::word_as(1u32)));
                        e.mem.set_u32(this.addr() + 0x10, 7);
                        typed_call!(crate::pathing::FAMILY, 0x006e_2620, crate::pathing::requests::request_dtor(e, crate::word_as(request)));
                        return;
                    }
                    typed_call!(crate::pathing::FAMILY, 0x006e_2620, crate::pathing::requests::request_dtor(e, crate::word_as(request)));
                }

                if beyond_max || within_min {
                    let mut limit = constant_bits(e, TWO_FLOAT);
                    if beyond_max && beyond_absolute {
                        limit = constant_bits(e, TENTH_FLOAT);
                    }


                    let due = typed_call!(super::FAMILY, 0x008d_7f80, super::process_actions::highprocess_test_clock(e, crate::word_as(t + HOLDING_TIMER)))
                        || x87_load32(limit)
                            < f64::from(typed_call!(crate::cell_refs::FAMILY, 0x0043_5e00, crate::cell_refs::reference_updates::extradataobjects_query(e, crate::word_as(t + HOLDING_TIMER))));
                    if due {
                        if typed_call!(super::FAMILY, 0x009d_5000, super::optimal::create(e, crate::word_as(this), crate::word_as(u32::from(beyond_absolute))); inline)
                        {
                            let state = if beyond_max { 3 } else { 4 };
                            e.mem.set_u32(this.addr() + 0x10, state);
                            return;
                        }
                        if !beyond_absolute {
                            let location = ebp - 0x1e4;
                            typed_call!(super::FAMILY, 0x0097_ee20, super::methods::bgs_world_location_initialize(e, crate::word_as(location)));
                            let distance = random_between(
                                e,
                                HUNDRED_TWENTY_EIGHT_FLOAT,
                                TWO_HUNDRED_FIFTY_SIX_FLOAT,
                            );
                            let side = constant_bits(e, TWENTY_FOUR_FLOAT);
                            let kind = if beyond_max { 4u32 } else { 8 };
                            if engine_core::typed_call!(crate::ai::FAMILY, 0x0099_e190, crate::ai::combatstate::combat_state_find_best_dodge_location(e, crate::word_as(combat_state), crate::word_as(location), crate::word_as(kind), crate::word_as(0u32), crate::word_as(distance), crate::word_as(side)))
                            {
                                let request = ebp - 0x2a4;
                                if !dodge_path(
                                    e,
                                    this,
                                    attacker,
                                    request,
                                    location,
                                    ebp - 0x1f0,
                                    distance,
                                ) {
                                    return;
                                }
                                typed_call!(super::FAMILY, 0x0099_6e20, super::operations::combat_procedure_set_move_mode(e, crate::word_as(t), crate::word_as(1u32)));
                                e.mem.set_u32(this.addr() + 0x10, 6);
                                typed_call!(crate::pathing::FAMILY, 0x006e_2620, crate::pathing::requests::request_dtor(e, crate::word_as(request)));
                                return;
                            }
                        } else if typed_call!(super::FAMILY, 0x009a_02a0, super::combat_behavior::combat_state_check_movement(e, crate::word_as(combat_state), crate::word_as(target_location), crate::word_as(1u32), crate::word_as(0u32)))
                        {
                            let request = ebp - 0x354;
                            let radius = constant_bits(e, HUNDRED_TWENTY_EIGHT_FLOAT);
                            build_request_to_location(
                                e,
                                attacker,
                                request,
                                target_location,
                                radius,
                            );
                            if !typed_call!(super::FAMILY, 0x008b_3630, super::actor_pathing::set_pathfinding_goal(e, crate::word_as(attacker), request))
                            {
                                typed_call!(super::FAMILY, 0x009c_aac0, super::lifecycle::combatprocedureactivateobject_initialize_field_c(e, crate::word_as(t), crate::word_as(TEXT_CANNOT_SETUP_TARGET_PATH)));
                                typed_call!(crate::pathing::FAMILY, 0x006e_2620, crate::pathing::requests::request_dtor(e, crate::word_as(request)));
                                return;
                            }
                            copy_words(e, target_location, t + DESTINATION, 4);
                            typed_call!(super::FAMILY, 0x0099_6e20, super::operations::combat_procedure_set_move_mode(e, crate::word_as(t), crate::word_as(3u32)));
                            e.mem.set_u32(this.addr() + 0x10, 8);
                            typed_call!(crate::pathing::FAMILY, 0x006e_2620, crate::pathing::requests::request_dtor(e, crate::word_as(request)));
                            return;
                        } else {
                            let cell = ebp - 0x368;
                            let world = ebp - 0x364;
                            let point = ebp - 0x360;
                            e.mem.set_u32(cell, 0);
                            e.mem.set_u32(world, 0);
                            typed_call!(crate::forms::FAMILY, 0x0052_7990, crate::forms::inventory_updates::bgs_world_location_get_cell_or_world(e, crate::word_as(target_location), crate::word_as(cell), crate::word_as(world)));
                            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
                            let from = typed_call!(
                                leaf::FAMILY,
                                0x0068_15c0,
                                leaf::same_word(e, target_location)
                            );
                            let world_word = e.mem.u32(world);
                            let cell_word = e.mem.u32(cell);
                            let found = typed_call!(crate::pathing::FAMILY, 0x006d_6f80, crate::pathing::pathfind_solvers_c::find_closest_point_on_navmesh(e, crate::word_as(world_word), crate::word_as(cell_word), crate::word_as(from), crate::word_as(point)))
                                && {
                                    let space = typed_call!(
                                        leaf::FAMILY,
                                        0x0084_e3a0,
                                        leaf::word_at_c(e, target_location)
                                    );
                                    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::dispatch::FAMILY, 0x009a_0260, crate::dispatch::unplaced_b_g2::combat_state_check_movement_point(e, crate::word_as(combat_state), crate::word_as(point), crate::word_as(space), crate::word_as(1u32), crate::word_as(0u32)))).bool()
                                };
                            if found {
                                let request = ebp - 0x41c;
                                typed_call!(crate::pathing::FAMILY, 0x006e_2420, crate::pathing::requests::request_construct(e, crate::word_as(request)));
                                let radius = constant_bits(e, HUNDRED_TWENTY_EIGHT_FLOAT);
                                let cell_word = e.mem.u32(cell);
                                let world_word = e.mem.u32(world);
                                typed_call!(super::FAMILY, 0x008b_3880, super::actor_pathing::build_request(e, crate::word_as(attacker), request, point, crate::word_as(cell_word), crate::word_as(world_word), crate::word_as(radius), crate::word_as(0u32)));
                                if !typed_call!(super::FAMILY, 0x008b_3630, super::actor_pathing::set_pathfinding_goal(e, crate::word_as(attacker), request))
                                {
                                    typed_call!(super::FAMILY, 0x009c_aac0, super::lifecycle::combatprocedureactivateobject_initialize_field_c(e, crate::word_as(t), crate::word_as(TEXT_CANNOT_SETUP_TARGET_PATH)));
                                    typed_call!(crate::pathing::FAMILY, 0x006e_2620, crate::pathing::requests::request_dtor(e, crate::word_as(request)));
                                    return;
                                }
                                typed_call!(super::FAMILY, 0x0098_ddd0, super::combat_behavior::combatgroup_initialize(e, crate::word_as(t + DESTINATION), crate::word_as(point)));
                                let space = typed_call!(
                                    leaf::FAMILY,
                                    0x0084_e3a0,
                                    leaf::word_at_c(e, target_location)
                                );
                                typed_call!(crate::magic::FAMILY, 0x0041_fd00, crate::magic::fields::non_actor_magic_caster_set_current_spell(e, crate::word_as(t + DESTINATION), space));
                                typed_call!(super::FAMILY, 0x0099_6e20, super::operations::combat_procedure_set_move_mode(e, crate::word_as(t), crate::word_as(3u32)));
                                e.mem.set_u32(this.addr() + 0x10, 8);
                                typed_call!(crate::pathing::FAMILY, 0x006e_2620, crate::pathing::requests::request_dtor(e, crate::word_as(request)));
                                return;
                            }
                        }
                    }
                }

                if !typed_call!(super::FAMILY, 0x008d_7f80, super::process_actions::highprocess_test_clock(e, crate::word_as(t + HOLDING_TIMER))) {
                    return;
                }
                let mut sideways = true;
                let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, attacker));
                if !e.vcall(object, SLOT_HAS_MOVE_ANIM, &args![5u32]).bool() || {
                    let object =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, attacker));
                    !e.vcall(object, SLOT_HAS_MOVE_ANIM, &args![6u32]).bool()
                } {
                    sideways = false;
                }
                if sideways && {
                    let quarter = constant_bits(e, QUARTER_FLOAT);
                    !engine_core::typed_call!(crate::scene::FAMILY, 0x004d_ff00, crate::scene::unplaced_a_004::random_chance(e, crate::word_as(quarter)))
                } {

                    let seen = typed_call!(super::FAMILY, 0x0097_fb20, super::fields::combatcontroller_read_u8_at_71(e, crate::word_as(combat_state)));
                    e.mem.set_u8(t + 0x30, seen);
                    let distance = if seen != 0 {
                        random_between(
                            e,
                            HUNDRED_TWENTY_EIGHT_FLOAT,
                            THREE_HUNDRED_EIGHTY_FOUR_FLOAT,
                        )
                    } else {
                        random_between(e, SIXTY_FOUR_FLOAT, HUNDRED_NINETY_TWO_FLOAT)
                    };
                    typed_call!(crate::forms::FAMILY, 0x0091_0b10, crate::forms::entry_conditions::tes_weight_form_initialize_data_component(e, crate::word_as(t + DODGE_LOS_TIMER)));
                    let location = ebp - 0x440;
                    typed_call!(super::FAMILY, 0x0097_ee20, super::methods::bgs_world_location_initialize(e, crate::word_as(location)));
                    let side = constant_bits(e, TWENTY_FOUR_FLOAT);
                    if engine_core::typed_call!(crate::ai::FAMILY, 0x0099_e190, crate::ai::combatstate::combat_state_find_best_dodge_location(e, crate::word_as(combat_state), crate::word_as(location), crate::word_as(3u32), crate::word_as(0u32), crate::word_as(distance), crate::word_as(side)))
                    {
                        let request = ebp - 0x504;
                        if !dodge_path(e, this, attacker, request, location, ebp - 0x450, distance)
                        {
                            return;
                        }
                        e.mem.set_u8(this.addr() + 0x32, u8::from(true,
                        ));
                        let position = e.vcall(attacker, SLOT_POSITION, &args![]).u32();
                        copy_words(e, position, t + DODGE_START_LOCATION, 3);
                        typed_call!(super::FAMILY, 0x0099_6e20, super::operations::combat_procedure_set_move_mode(e, crate::word_as(t), crate::word_as(1u32)));
                        e.mem.set_u32(this.addr() + 0x10, 7);
                        typed_call!(crate::pathing::FAMILY, 0x006e_2620, crate::pathing::requests::request_dtor(e, crate::word_as(request)));
                        return;
                    }
                }
                if typed_call!(super::FAMILY, 0x009d_4f50, super::combat_behavior::combatprocedureengagetarget_test_controller_byte_d4(e, crate::word_as(this)); inline) {
                    if typed_call!(crate::game_update::FAMILY, 0x0049_97b0, crate::game_update::readers::is_walking(e, attacker)) {
                        let half = constant_bits(e, HALF_FLOAT);
                        if engine_core::typed_call!(crate::scene::FAMILY, 0x004d_ff00, crate::scene::unplaced_a_004::random_chance(e, crate::word_as(half))) {
                            e.mem.set_u32(this.addr() + 0x10, 2);
                        } else {
                            typed_call!(super::FAMILY, 0x0099_6e40, super::operations::combat_procedure_clear_move_mode(e, crate::word_as(t)));
                            e.mem.set_u32(this.addr() + 0x10, 1);
                        }
                    } else {
                        typed_call!(super::FAMILY, 0x0099_6e20, super::operations::combat_procedure_set_move_mode(e, crate::word_as(t), crate::word_as(2u32)));
                        e.mem.set_u32(this.addr() + 0x10, 2);
                    }
                } else {
                    e.mem.set_u32(this.addr() + 0x10, 1);
                }
                let wait = random_between(e, TWO_FLOAT, FIVE_FLOAT);
                typed_call!(super::FAMILY, 0x008d_7f40, super::methods::highprocess_update_clock(e, crate::word_as(t + HOLDING_TIMER), crate::word_as(wait)));
            }
            6 | 7 => {
                e.mem.set_u8(this.addr() + 0x31, u8::from(false,
                ));
                if (typed_call!(super::FAMILY, 0x008b_3b90, super::actor_pathing::is_pathing_failed(e, crate::word_as(attacker))) != 0) {
                    if !(typed_call!(super::FAMILY, 0x008b_3960, super::actor_pathing::is_path_valid(e, crate::word_as(attacker))) != 0) {
                        typed_call!(super::FAMILY, 0x009d_4f30, super::fields::combatprocedureengagetarget_write_u8_at_188(e, combat_state));
                    }
                    let reason = if (typed_call!(super::FAMILY, 0x008b_3960, super::actor_pathing::is_path_valid(e, crate::word_as(attacker))) != 0) {
                        TEXT_PATHING_FAILED_DODGE
                    } else {
                        TEXT_PATH_BUILDING_FAILED_DODGE
                    };
                    typed_call!(super::FAMILY, 0x009c_aac0, super::lifecycle::combatprocedureactivateobject_initialize_field_c(e, crate::word_as(t), crate::word_as(reason)));
                    return;
                }
                if e.mem.u32(this.addr() + 0x10) == 7 {
                    if !typed_call!(super::FAMILY, 0x0097_fa50, super::process_actions::combatcontroller_get_step(e, crate::word_as(t + DODGE_LOS_TIMER))) {
                        if (e.mem.u8(this.addr() + 0x30) != 0)
                            && !(typed_call!(super::FAMILY, 0x0097_fb20, super::fields::combatcontroller_read_u8_at_71(e, crate::word_as(combat_state))) != 0)
                        {
                            let half = constant_bits(e, HALF_FLOAT);
                            typed_call!(super::FAMILY, 0x008d_7f40, super::methods::highprocess_update_clock(e, crate::word_as(t + DODGE_LOS_TIMER), crate::word_as(half)));
                        }
                    } else if typed_call!(super::FAMILY, 0x008d_7f80, super::process_actions::highprocess_test_clock(e, crate::word_as(t + DODGE_LOS_TIMER))) {
                        typed_call!(super::FAMILY, 0x008b_3ab0, super::actor_pathing::stop_moving(e, crate::word_as(attacker)));
                        e.mem.set_u8(this.addr() + 0x30, u8::from(false,
                        ));
                        typed_call!(crate::forms::FAMILY, 0x0091_0b10, crate::forms::entry_conditions::tes_weight_form_initialize_data_component(e, crate::word_as(t + DODGE_LOS_TIMER)));
                    }
                }
                if (typed_call!(super::FAMILY, 0x008b_3bb0, super::actor_pathing::is_pathing_complete(e, crate::word_as(attacker))) != 0) {
                    hold_or_crouch(e, this);
                    let wait = random_between(e, TWO_FLOAT, FIVE_FLOAT);
                    typed_call!(super::FAMILY, 0x008d_7f40, super::methods::highprocess_update_clock(e, crate::word_as(t + HOLDING_TIMER), crate::word_as(wait)));
                }
            }
            3 | 4 | 5 | 8 => {
                e.mem.set_u8(this.addr() + 0x31, u8::from(false,
                ));
                let mut stop = false;
                let mut force = false;
                if (typed_call!(super::FAMILY, 0x008b_3b90, super::actor_pathing::is_pathing_failed(e, crate::word_as(attacker))) != 0) {
                    if !(typed_call!(super::FAMILY, 0x008b_3960, super::actor_pathing::is_path_valid(e, crate::word_as(attacker))) != 0) {
                        let state = e.mem.u32(this.addr() + 0x10);
                        if state == 4 || state == 3 {
                            stamp_pathing_failed(e, this, ebp - 0x524);
                            stop = true;
                        } else {
                            typed_call!(super::FAMILY, 0x009a_0ec0, super::combat_behavior::combat_state_add_unreachable_location(e, crate::word_as(combat_state), crate::word_as(t + DESTINATION)));
                            if e.mem.u32(this.addr() + 0x10) == 8 {
                                stop = true;
                            }
                        }
                    }
                    if !stop {


                        let reasons = match e.mem.u32(this.addr() + 0x10) {
                            3 => Some((TEXT_PATHING_FAILED_FAR, TEXT_PATH_BUILDING_FAILED_FAR)),
                            4 => Some((TEXT_PATHING_FAILED_CLOSE, TEXT_PATH_BUILDING_FAILED_CLOSE)),
                            5 => Some((
                                TEXT_PATHING_FAILED_APPROACH,
                                TEXT_PATH_BUILDING_FAILED_APPROACH,
                            )),
                            8 => {
                                Some((TEXT_PATHING_FAILED_TARGET, TEXT_PATH_BUILDING_FAILED_TARGET))
                            }
                            _ => None,
                        };
                        if let Some((valid, invalid)) = reasons {
                            let reason = if (typed_call!(super::FAMILY, 0x008b_3960, super::actor_pathing::is_path_valid(e, crate::word_as(attacker))) != 0) {
                                valid
                            } else {
                                invalid
                            };
                            typed_call!(super::FAMILY, 0x009c_aac0, super::lifecycle::combatprocedureactivateobject_initialize_field_c(e, crate::word_as(t), crate::word_as(reason)));
                        }
                        return;
                    }
                }
                if !stop {
                    match e.mem.u32(this.addr() + 0x10) {
                        3 => stop = x87_load32(squared) < squared_of(e, 0x14),
                        mode @ (5 | 8) => {
                            let ready = typed_call!(super::FAMILY, 0x0097_fb20, super::fields::combatcontroller_read_u8_at_71(e, crate::word_as(combat_state)));
                            stop |= ready != 0 && (mode == 5 || !beyond_absolute);
                        }
                        _ => {}
                    }
                }
                let state = e.mem.u32(this.addr() + 0x10);
                if state == 3 || state == 4 {
                    if !stop
                        && e.mem.i8(this.addr() + 0x33) == 0
                        && !(typed_call!(super::FAMILY, 0x008b_3bf0, super::actor_pathing::is_waiting_on_path(e, crate::word_as(attacker))) != 0)
                    {
                        e.mem.set_i8(this.addr() + 0x33, 1);
                        let goal = ebp - 0x514;
                        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, goal));
                        if (typed_call!(super::FAMILY, 0x008b_3840, super::actor_pathing::current_pathfinding_goal(e, crate::word_as(attacker), goal)) != 0)
                        {
                            let space = typed_call!(
                                leaf::FAMILY,
                                0x0084_e3a0,
                                leaf::word_at_c(e, attacker_location)
                            );
                            if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::dispatch::FAMILY, 0x009a_0260, crate::dispatch::unplaced_b_g2::combat_state_check_movement_point(e, crate::word_as(combat_state), crate::word_as(goal), crate::word_as(space), crate::word_as(0u32), crate::word_as(0u32)))).bool()
                            {
                                e.mem.set_i8(this.addr() + 0x33, -1);
                            } else {
                                let position = e.vcall(target, SLOT_POSITION, &args![]).u32();
                                if !typed_call!(super::FAMILY, 0x009a_7940, super::combat_utilities::los::calculate_los(e, crate::word_as(attacker), crate::word_as(target), crate::word_as(goal), crate::word_as(position), crate::word_as(0u32), crate::word_as(u32::MAX)))
                                {
                                    e.mem.set_i8(this.addr() + 0x33, -2,
                                    );
                                }
                            }
                            if e.mem.i8(this.addr() + 0x33) < 0 {
                                stop = true;
                                force = true;
                                stamp_pathing_failed(e, this, ebp - 0x528);
                            }
                        }
                    }
                    if !stop {
                        let moved = x87_store32(
                            f64::from(engine_core::typed_call!(crate::forms::FAMILY, 0x00527a40, crate::forms::forms_016::bgs_world_location_get_distance_squared(e, crate::word_as(target_location), crate::word_as(t + TARGET_OPTIMAL_WORLD_LOCATION)))),
                        );
                        if (ranges_changed
                            || x87_load32(moved) > e.global::<f64>(NEAR_DISTANCE_SQUARED_DOUBLE))
                            && typed_call!(super::FAMILY, 0x009d_5000, super::optimal::create(e, crate::word_as(this), crate::word_as(u32::from(beyond_absolute))); inline)
                        {
                            return;
                        }
                    }
                }
                if stop {
                    if force {
                        typed_call!(super::FAMILY, 0x008b_3ad0, super::actor_pathing::force_stop_moving(e, crate::word_as(attacker)));
                    } else {
                        typed_call!(super::FAMILY, 0x008b_3ab0, super::actor_pathing::stop_moving(e, crate::word_as(attacker)));
                    }
                }
                if (typed_call!(super::FAMILY, 0x008b_3bb0, super::actor_pathing::is_pathing_complete(e, crate::word_as(attacker))) != 0) || stop {
                    hold_or_crouch(e, this);
                    let mut wait = random_between(e, TWO_FLOAT, FIVE_FLOAT);
                    if ranges_changed {
                        wait = constant_bits(e, HUNDREDTH_FLOAT);
                    }
                    typed_call!(super::FAMILY, 0x008d_7f40, super::methods::highprocess_update_clock(e, crate::word_as(t + HOLDING_TIMER), crate::word_as(wait)));
                }
            }
            _ => {}
        }
    });
}

fn stamp_pathing_failed(e: &mut Engine, this: Ptr, stamp: u32) {
    let now = f64::from(typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_5dd0,
        crate::cell_refs::fields::extradataobjects_read_hit_clock(e)
    ));
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_5de0,
        crate::cell_refs::methods::extradataobjects_construct(
            e,
            crate::word_as(stamp),
            crate::word_as(x87_store32(now))
        )
    );
    let value = e.mem.u32(stamp);
    e.mem.set_u32(this.addr() + PATHING_FAILED_TIMESTAMP, value);
}

fn dodge_path(
    e: &mut Engine,
    this: Ptr,
    attacker: u32,
    request: u32,
    location: u32,
    goal: u32,
    distance: u32,
) -> bool {
    typed_call!(
        crate::pathing::FAMILY,
        0x006e_2420,
        crate::pathing::requests::request_construct(e, crate::word_as(request))
    );
    let sixteen = constant_bits(e, SIXTEEN_FLOAT);
    let worldspace = typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(attacker)
        )
    );
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, attacker)
    );
    let point = (typed_call!(
        super::FAMILY,
        0x0097_b940,
        super::methods::combatactions_get(e, crate::word_as(location))
    ))
    .addr();
    typed_call!(
        super::FAMILY,
        0x008b_3880,
        super::actor_pathing::build_request(
            e,
            crate::word_as(attacker),
            request,
            point,
            cell,
            crate::word_as(worldspace),
            crate::word_as(sixteen),
            crate::word_as(0u32)
        )
    );
    let request_location = (typed_call!(
        crate::animation::FAMILY,
        0x0048_d150,
        crate::animation::transform::rotate_of(e, crate::word_as(request))
    ))
    .addr();
    typed_call!(
        crate::scripts::FAMILY,
        0x005c_3420,
        crate::scripts::quest_commands::copy_position_words(
            e,
            crate::word_as(request_location),
            crate::word_as(goal)
        )
    );
    let radius = x87_store32(x87_add(
        x87_load32(distance),
        e.global::<f64>(TWO_HUNDRED_FIFTY_SIX_DOUBLE),
    ));
    typed_call!(
        crate::pathing::FAMILY,
        0x006e_2980,
        crate::pathing::requests::set_center(
            e,
            crate::word_as(request),
            goal,
            crate::word_as(radius)
        )
    );
    if !typed_call!(
        super::FAMILY,
        0x008b_3630,
        super::actor_pathing::set_pathfinding_goal(e, crate::word_as(attacker), request)
    ) {
        typed_call!(
            super::FAMILY,
            0x009c_aac0,
            super::lifecycle::combatprocedureactivateobject_initialize_field_c(
                e,
                crate::word_as(this),
                crate::word_as(TEXT_CANNOT_SETUP_DODGE_PATH)
            )
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x006e_2620,
            crate::pathing::requests::request_dtor(e, crate::word_as(request))
        );
        return false;
    }
    true
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x009d_3b80, update(Ptr))]
}
