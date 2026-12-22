//! Combat procedure move update: path creation, cover search, arrival and hiding.

use engine_core::x87::x87_step;
use engine_core::{args, entry, typed::leaf, typed_call, x87::x87_store32, AbiFn, Engine, Ptr};

const DESTINATION: u32 = 0x14;
const CURRENT_DESTINATION: u32 = 0x24;
const HIDING_TIMER: u32 = 0x40;
const LOOK_AT_POSITION: u32 = 0x48;
const LOOK_AT_Z: u32 = 0x50;
const COVERED_MOVE_SEARCH_TIMER: u32 = 0x64;
const CHECK_COVER_TIMER: u32 = 0x6C;
const CHECK_DESTINATION_TIMER: u32 = 0x74;
const INITIAL_DESTINATION_CHECK_DELAY: u32 = 0x011c_e9c0;
const COVERED_REPATH_DISTANCE: u32 = 0x011c_f7b8;
const REPATH_DISTANCE: u32 = 0x011c_e494;
const LOW_PROCESS_REPATH_DISTANCE: u32 = 0x011c_e654;
const DESTINATION_SIGHT_RANGE: u32 = 0x011c_f2a0;
const DESTINATION_CHECK_INTERVAL: u32 = 0x011c_fad4;
const SLOT_TYPE: u32 = 0x10;
const SLOT_HAS_PROCESS: u32 = 0x100;
const SLOT_POSITION: u32 = 0x1f4;
const COVER_MODE_BYTE: u32 = 0x011a_5bfc;
const KIND_TABLE: u32 = 0x011a_5652;
const HALF: u32 = 0x0101_6248;
const TWO: u32 = 0x0101_62c0;
const QUARTER: u32 = 0x0101_622c;
const ONE_DOUBLE: u32 = 0x0101_2070;
const SEARCH_RANGE_FIRST: u32 = 0x0102_31a0;
const SEARCH_RANGE: u32 = 0x0103_2adc;
const MAX_SEARCH_LENGTH: u32 = 0x0109_1bf8;
const MAX_COVER_DISTANCE_SQUARED: u32 = 0x0109_1c00;
const UPDATE_FRAME: u32 = 0x1c0;

fn copy_location(e: &mut Engine, from: u32, to: u32) {
    for i in 0..4 {
        let word = e.mem.u32(from + i * 4);
        e.mem.set_u32(to + i * 4, word);
    }
}

fn setting_float(e: &mut Engine, setting: u32) -> f32 {
    let address = super::components::component_setting_value_address(e, setting);
    f32::from_bits(e.mem.u32(address))
}

fn start_timer(e: &mut Engine, timer: u32, delay: f32) {
    typed_call!(
        super::FAMILY,
        0x008d_7f40,
        super::methods::highprocess_update_clock(e, crate::word_as(timer), crate::word_as(delay))
    );
}

fn kind_flag(e: &Engine, table: u32, kind: i32) -> u8 {
    e.mem.u8(table.wrapping_add((kind as u32).wrapping_mul(8)))
}

struct MoveFrame {
    this: Ptr,
    ebp: u32,
    attacker: u32,
    process_type: u32,
    target: u32,
    combat_state: u32,
}

impl MoveFrame {
    fn at(&self) -> u32 {
        self.this.addr()
    }

    fn local(&self, below: u32) -> u32 {
        self.ebp - below
    }
}

fn update_initializing(e: &mut Engine, f: &MoveFrame) {
    let t = f.at();
    copy_location(e, t + DESTINATION, t + CURRENT_DESTINATION);
    e.mem.set_u32(f.at() + 0x10, 1);
    if typed_call!(super::FAMILY, 0x009d_7c80, super::combat_groups::create_path(e, crate::word_as(f.this)); inline)
        && e.mem.i32(f.at() + 0x3c) == 0xf
    {
        let delay = setting_float(e, INITIAL_DESTINATION_CHECK_DELAY);
        start_timer(e, t + CHECK_DESTINATION_TIMER, delay);
    }
}

fn update_queued_request(e: &mut Engine, f: &MoveFrame) -> bool {
    let t = f.at();
    let queued_address = t + 0x58;
    if e.mem.u32(queued_address) == 0
        || (typed_call!(
            super::FAMILY,
            0x008b_3bf0,
            super::actor_pathing::is_waiting_on_path(e, crate::word_as(f.attacker))
        ) != 0)
    {
        return false;
    }
    let request = e.mem.u32(queued_address);
    if e.vcall(request, SLOT_TYPE, &args![]).u32() == 8
        && (typed_call!(
            super::FAMILY,
            0x009d_7c60,
            super::fields::read_u8_at_e1(e, crate::word_as(request))
        ) != 0)
    {
        let word = typed_call!(
            crate::dispatch::FAMILY,
            0x004f_8960,
            crate::dispatch::refs::word_108(e, crate::word_as(request))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x009d_7c00,
            crate::dispatch::forward::combat_state_forward_to_member_state_copy_record(
                e,
                crate::word_as(f.combat_state),
                crate::word_as(word)
            )
        );
        let stored = typed_call!(
            crate::pathing::FAMILY,
            0x0068_efb0,
            crate::pathing::navmesh::info(e, crate::word_as(request))
        );
        typed_call!(
            super::FAMILY,
            0x009a_03a0,
            super::operations::combatstate_clear_2(
                e,
                crate::word_as(f.combat_state),
                crate::word_as(stored)
            )
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x006d_3100,
            crate::pathing::pathfind_cover::set_cover_location(
                e,
                crate::word_as(request),
                crate::word_as(0u32)
            )
        );
        if stored == 0 {
            copy_location(e, t + DESTINATION, t + CURRENT_DESTINATION);
        } else {
            let space = typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5ca0,
                crate::cell_refs::components::tes_object_refr_get_space(
                    e,
                    crate::word_as(f.attacker)
                )
            );
            let point = (typed_call!(
                crate::sky::FAMILY,
                0x0063_77e0,
                crate::sky::precipitation::member_at_c8(e, crate::word_as(request))
            ))
            .addr();
            typed_call!(
                super::FAMILY,
                0x0098_9010,
                super::combat_groups::bgs_world_location_set_location(
                    e,
                    crate::word_as(t + CURRENT_DESTINATION),
                    crate::word_as(point),
                    crate::word_as(space)
                )
            );
            if typed_call!(
                super::FAMILY,
                0x009d_7c40,
                super::lifecycle::combat_state_query_state_check_location(
                    e,
                    crate::word_as(f.combat_state)
                )
            )
            .to_ne_bytes()[0]
                == 0
            {
                typed_call!(
                    crate::scene::FAMILY,
                    0x0066_b0d0,
                    crate::scene::helpers::pointer_assign(
                        e,
                        crate::word_as(queued_address),
                        crate::word_as(0u32)
                    )
                );
                copy_location(e, t + DESTINATION, t + CURRENT_DESTINATION);
                e.mem.set_u32(f.at() + 0x10, 1);
                typed_call!(super::FAMILY, 0x009d_7c80, super::combat_groups::create_path(e, crate::word_as(f.this)); inline);
                return true;
            }
            e.mem.set_u32(f.at() + 0x10, 2);
            e.mem.set_u8(f.at() + 0x54, u8::from(true));
            let spot = f.local(0x38);
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, spot));
            let cover = typed_call!(
                super::FAMILY,
                0x0097_fb60,
                super::fields::combatcontroller_read_u32_at_e8(e, crate::word_as(f.combat_state))
            );
            let controller: Ptr = Ptr::new(e.mem.u32(f.at() + 0x4));
            typed_call!(
                super::FAMILY,
                0x009a_9370,
                super::combat_utilities::sectors::combat_utilities_calculate_cover_positions(
                    e,
                    crate::word_as(controller.addr()),
                    crate::word_as(cover),
                    crate::word_as(spot),
                    crate::word_as(t + LOOK_AT_POSITION)
                )
            );
            add_firing_z_offset(e, f);
            let delay = e.global::<f32>(HALF);
            start_timer(e, t + CHECK_COVER_TIMER, delay);
        }
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(queued_address),
            crate::word_as(0u32)
        )
    );
    false
}

fn add_firing_z_offset(e: &mut Engine, f: &MoveFrame) {
    let t = f.at();
    let offset = f64::from(typed_call!(
        super::FAMILY,
        0x009a_8460,
        super::combat_utilities::projection::get_target_firing_z_offset(
            e,
            crate::word_as(f.attacker),
            crate::word_as(2u32),
            crate::word_as(0u32)
        )
    ));
    let z = f64::from(e.mem.f32(t + LOOK_AT_Z));
    e.mem.set_f32(
        t + LOOK_AT_Z,
        f32::from_bits(x87_store32((x87_step(offset) + z).value())),
    );
}

fn update_path_failed(e: &mut Engine, f: &MoveFrame) {
    let t = f.at();
    if !(typed_call!(
        super::FAMILY,
        0x008b_3960,
        super::actor_pathing::is_path_valid(e, crate::word_as(f.attacker))
    ) != 0)
    {
        if e.mem.u32(f.at() + 0x10) == 2 {
            let cover = typed_call!(
                super::FAMILY,
                0x0097_fb60,
                super::fields::combatcontroller_read_u32_at_e8(e, crate::word_as(f.combat_state))
            );
            if cover != 0 {
                let id = e.mem.u32(cover + 0x68);
                typed_call!(
                    super::FAMILY,
                    0x009a_0d00,
                    super::combat_behavior::combat_state_add_unreachable_cover_location(
                        e,
                        crate::word_as(f.combat_state),
                        crate::word_as(id)
                    )
                );
                typed_call!(
                    super::FAMILY,
                    0x009a_0470,
                    super::combat_decisions::combat_state_clear_secondary_cover_location(
                        e,
                        crate::word_as(f.combat_state),
                        crate::word_as(0u32)
                    )
                );
            }
        } else {
            let kind = e.mem.i32(f.at() + 0x3c);

            match kind {
                0 | 1 | 7 | 8 => {
                    let mask = 1u32 << (u32::from_ne_bytes(kind.to_ne_bytes()) & 31);
                    typed_call!(
                        super::FAMILY,
                        0x009c_c490,
                        super::methods::combatprocedureattackmelee_set_offset(
                            e,
                            crate::word_as(f.combat_state),
                            crate::word_as(mask)
                        )
                    );
                }
                3 => {
                    typed_call!(
                        super::FAMILY,
                        0x009d_4f30,
                        super::fields::combatprocedureengagetarget_write_u8_at_188(
                            e,
                            crate::word_as(f.combat_state)
                        )
                    );
                }
                _ => {}
            }
            let last = typed_call!(
                super::FAMILY,
                0x0097_b050,
                super::fields::combatactions_read_u32_at_e4(e, crate::word_as(f.combat_state))
            );
            if last != 0 && e.mem.i32(last + 4) == kind {
                let id = e.mem.u32(last + 0x68);
                typed_call!(
                    super::FAMILY,
                    0x009a_0d00,
                    super::combat_behavior::combat_state_add_unreachable_cover_location(
                        e,
                        crate::word_as(f.combat_state),
                        crate::word_as(id)
                    )
                );
                typed_call!(
                    super::FAMILY,
                    0x009a_03d0,
                    super::combat_decisions::combat_state_clear_cover_location(
                        e,
                        crate::word_as(f.combat_state),
                        crate::word_as(0u32)
                    )
                );
            }
        }
        typed_call!(
            super::FAMILY,
            0x009a_0ec0,
            super::combat_behavior::combat_state_add_unreachable_location(
                e,
                crate::word_as(f.combat_state),
                crate::word_as(t + CURRENT_DESTINATION)
            )
        );
        typed_call!(
            super::FAMILY,
            0x009a_0680,
            super::lifecycle::combatstate_update_operator_delete(e, crate::word_as(f.combat_state))
        );
        if e.mem.i32(f.at() + 0x3c) == 1 && e.mem.u32(f.at() + 0x10) != 2 {
            let first = typed_call!(
                leaf::FAMILY,
                0x0068_15c0,
                leaf::same_word(e, t + DESTINATION)
            );
            let second = typed_call!(
                leaf::FAMILY,
                0x0068_15c0,
                leaf::same_word(e, t + CURRENT_DESTINATION)
            );
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_9090,
                crate::cell_refs::operations::multi_bound_marker_data_differs(
                    e,
                    crate::word_as(second),
                    crate::word_as(first)
                )
            ) {
                typed_call!(
                    super::FAMILY,
                    0x009a_0ec0,
                    super::combat_behavior::combat_state_add_unreachable_location(
                        e,
                        crate::word_as(f.combat_state),
                        crate::word_as(t + DESTINATION)
                    )
                );
            }
        }
    }
    let message = if (typed_call!(
        super::FAMILY,
        0x008b_3960,
        super::actor_pathing::is_path_valid(e, crate::word_as(f.attacker))
    ) != 0)
    {
        MESSAGE_PATHING_FAILED
    } else {
        MESSAGE_PATH_BUILDING_FAILED
    };
    typed_call!(
        super::FAMILY,
        0x009c_aac0,
        super::lifecycle::combatprocedureactivateobject_initialize_field_c(
            e,
            crate::word_as(t),
            crate::word_as(message)
        )
    );
}

const MESSAGE_PATHING_FAILED: u32 = 0x0109_1c54;

const MESSAGE_PATH_BUILDING_FAILED: u32 = 0x0109_1c30;

const MESSAGE_TARGET_GONE: u32 = 0x0109_1c08;

fn update_follow_target(e: &mut Engine, f: &MoveFrame) -> bool {
    let t = f.at();
    let mut retarget = false;
    let target_ref: Ptr = Ptr::new(e.mem.u32(f.at() + 0x38));
    if !target_ref.is_null() {
        let mut target_process = 0u32;
        if e.vcall(target_ref.addr(), SLOT_HAS_PROCESS, &args![])
            .bool()
        {
            target_process = crate::word_as(typed_call!(
                super::FAMILY,
                0x0093_1850,
                super::mobile_object::current_process_type(e, crate::word_as(target_ref.addr()))
            ));
        }
        let place = f.local(0x50);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5650,
            crate::cell_refs::operations::tes_object_refr_get_world_location(
                e,
                crate::word_as(target_ref.addr()),
                crate::word_as(place)
            )
        );
        let limit = if f.process_type == 0 && target_process == 0 {
            if e.mem.u32(f.at() + 0x10) == 2 {
                f64::from(squared_setting(e, COVERED_REPATH_DISTANCE))
            } else {
                f64::from(squared_setting(e, REPATH_DISTANCE))
            }
        } else {
            f64::from(squared_setting(e, LOW_PROCESS_REPATH_DISTANCE))
        };
        let distance = f64::from(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x00527a40,
            crate::forms::forms_016::bgs_world_location_get_distance_squared(
                e,
                crate::word_as(place),
                crate::word_as(t + DESTINATION)
            )
        ));

        if limit < distance {
            copy_location(e, place, t + DESTINATION);
            retarget = true;
        }
    }
    if e.mem.u32(f.at() + 0x10) == 2
        && typed_call!(
            super::FAMILY,
            0x008d_7f80,
            super::process_actions::highprocess_test_clock(
                e,
                crate::word_as(t + CHECK_COVER_TIMER)
            )
        )
    {
        if !retarget
            && f.target != 0
            && engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0097_ee90,
                crate::ai::run_0097ee60::fn_0097ee90(e, crate::word_as(f.combat_state))
            )
        {
            let cover = typed_call!(
                super::FAMILY,
                0x0097_fb60,
                super::fields::combatcontroller_read_u32_at_e8(e, crate::word_as(f.combat_state))
            );
            if cover == 0 {
                retarget = true;
            } else {
                let target_place = f.local(0x70);
                let attacker_place = f.local(0x80);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5650,
                    crate::cell_refs::operations::tes_object_refr_get_world_location(
                        e,
                        crate::word_as(f.target),
                        crate::word_as(target_place)
                    )
                );
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5650,
                    crate::cell_refs::operations::tes_object_refr_get_world_location(
                        e,
                        crate::word_as(f.attacker),
                        crate::word_as(attacker_place)
                    )
                );
                let distance = f64::from(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x00527a40,
                    crate::forms::forms_016::bgs_world_location_get_distance_squared(
                        e,
                        crate::word_as(attacker_place),
                        crate::word_as(target_place)
                    )
                ));
                if distance < e.global::<f64>(MAX_COVER_DISTANCE_SQUARED) {
                    let position = e.vcall(f.target, SLOT_POSITION, &args![]).u32();
                    let point = (typed_call!(
                        crate::scripts::FAMILY,
                        0x005c_3420,
                        crate::scripts::quest_commands::copy_position_words(
                            e,
                            crate::word_as(cover + 0x14),
                            crate::word_as(f.local(0x174))
                        )
                    ))
                    .addr();
                    if !typed_call!(
                        crate::pathing::FAMILY,
                        0x0069_6540,
                        crate::pathing::navmesh_util_grid::segments_intersect_2d(
                            e,
                            crate::word_as(point),
                            crate::word_as(position),
                            crate::word_as(cover + 0x3c),
                            crate::word_as(cover + 0x48)
                        )
                    ) {
                        retarget = true;
                    } else {
                        let location = typed_call!(
                            leaf::FAMILY,
                            0x0068_15c0,
                            leaf::same_word(e, t + CURRENT_DESTINATION)
                        );
                        if !engine_core::typed_call!(
                            super::FAMILY,
                            0x0099_ccd0,
                            super::combat_decisions::cover_safe(
                                e,
                                crate::word_as(f.combat_state),
                                crate::word_as(cover + 0x14),
                                crate::word_as(location),
                                crate::word_as(f.target),
                                0
                            )
                        ) {
                            retarget = true;
                        }
                    }
                }
            }
        }
        let delay = e.global::<f32>(HALF);
        start_timer(e, t + CHECK_COVER_TIMER, delay);
    }
    retarget
}

fn squared_setting(e: &mut Engine, setting: u32) -> f32 {
    let first = setting_float(e, setting);
    let second = setting_float(e, setting);
    f32::from_bits(x87_store32(
        (x87_step(f64::from(first)) * f64::from(second)).value(),
    ))
}

fn update_cover_search(e: &mut Engine, f: &MoveFrame) -> bool {
    let t = f.at();
    let mut range = e.global::<f32>(SEARCH_RANGE);
    let node = i32::from_ne_bytes(
        typed_call!(
            super::FAMILY,
            0x008b_3980,
            super::actor_pathing::current_path_node(e, crate::word_as(f.attacker))
        )
        .to_ne_bytes(),
    );
    if e.mem.i32(f.at() + 0x60) == -1 {
        range = e.global::<f32>(SEARCH_RANGE_FIRST);
    }
    if node == e.mem.i32(f.at() + 0x60)
        && !typed_call!(
            super::FAMILY,
            0x008d_7f80,
            super::process_actions::highprocess_test_clock(
                e,
                crate::word_as(t + COVERED_MOVE_SEARCH_TIMER)
            )
        )
    {
        return false;
    }
    e.mem.set_i32(f.at() + 0x60, node);
    let delay = e.global::<f32>(TWO);
    start_timer(e, t + COVERED_MOVE_SEARCH_TIMER, delay);
    let avoid = f.local(0x90);
    let current = f.local(0xb0);
    let next = f.local(0xa4);
    let step = f.local(0xbc);
    let sum = f.local(0x180);
    let search = f.local(0x114);
    let cover_point = f.local(0x124);
    typed_call!(
        crate::pathing::FAMILY,
        0x006b_37b0,
        crate::pathing::smoother_pov::holder_new(e, crate::word_as(avoid), crate::word_as(0u32))
    );
    let mut avoid_created = false;
    let position = e.vcall(f.attacker, SLOT_POSITION, &args![]).u32();
    for i in 0..3 {
        let word = e.mem.u32(position + i * 4);
        e.mem.set_u32(current + i * 4, word);
    }
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, next));
    let mut total = 0.0f32;
    let mut done = false;
    let mut node = node;
    loop {
        if done
            || !(typed_call!(
                super::FAMILY,
                0x008b_39a0,
                super::actor_pathing::path_node_location(
                    e,
                    crate::word_as(f.attacker),
                    crate::word_as(u32::from_ne_bytes((node + 1).to_ne_bytes())),
                    crate::word_as(next)
                )
            ) != 0)
        {
            break;
        }
        node += 1;
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(next),
                crate::word_as(step),
                crate::word_as(current)
            )
        );
        let length = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_7910,
            crate::cell_refs::tes::ni_point3_unitize_get_length(e, crate::word_as(step))
        );
        let maximum = e.global::<f64>(MAX_SEARCH_LENGTH);

        if (x87_step(f64::from(total)) + f64::from(length)).value() > maximum {
            let remaining =
                f32::from_bits(x87_store32((x87_step(maximum) - f64::from(total)).value()));
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9180,
                crate::pathing::point::scale_by(e, crate::word_as(step), crate::word_as(remaining))
            );
            let result = (typed_call!(
                crate::pathing::FAMILY,
                0x0043_9e90,
                crate::pathing::point::add(
                    e,
                    crate::word_as(current),
                    crate::word_as(sum),
                    crate::word_as(step)
                )
            ))
            .addr();
            for i in 0..3 {
                let word = e.mem.u32(result + i * 4);
                e.mem.set_u32(next + i * 4, word);
            }
            done = true;
        }
        total = f32::from_bits(x87_store32(
            (x87_step(f64::from(total)) + f64::from(length)).value(),
        ));
        for i in 0..3 {
            let word = e.mem.u32(next + i * 4);
            e.mem.set_u32(current + i * 4, word);
        }
        if !avoid_created {
            typed_call!(super::FAMILY, 0x009d_82e0, super::move_ai::build_avoidance(e, crate::word_as(f.this), crate::word_as(avoid)); inline);
        }
        avoid_created = true;
        typed_call!(
            crate::pathing::FAMILY,
            0x006d_3200,
            crate::pathing::pathfind_cover_objects::cover_location_new(e, crate::word_as(search))
        );
        let array = e.mem.u32(avoid);
        let kind = e.mem.i32(f.at() + 0x3c);
        let found = typed_call!(
            super::FAMILY,
            0x0099_e060,
            super::actor_state::pathing_cover_location_test_operator_new(
                e,
                crate::word_as(f.combat_state),
                crate::word_as(search),
                crate::word_as(next),
                crate::word_as(u32::from_ne_bytes(kind.to_ne_bytes())),
                crate::word_as(range),
                crate::word_as(array)
            )
        );
        if found {
            e.mem.set_u8(f.at() + 0x54, u8::from(true));
            typed_call!(
                super::FAMILY,
                0x009d_7c20,
                super::lifecycle::combat_state_reserve_cover_location(
                    e,
                    crate::word_as(f.combat_state)
                )
            );
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, cover_point));
            let cover = typed_call!(
                super::FAMILY,
                0x0097_fb60,
                super::fields::combatcontroller_read_u32_at_e8(e, crate::word_as(f.combat_state))
            );
            let controller: Ptr = Ptr::new(e.mem.u32(f.at() + 0x4));
            typed_call!(
                super::FAMILY,
                0x009a_9370,
                super::combat_utilities::sectors::combat_utilities_calculate_cover_positions(
                    e,
                    crate::word_as(controller.addr()),
                    crate::word_as(cover),
                    crate::word_as(cover_point),
                    crate::word_as(t + LOOK_AT_POSITION)
                )
            );
            add_firing_z_offset(e, f);
            e.mem.set_u32(f.at() + 0x10, 2);
            let space = typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5ca0,
                crate::cell_refs::components::tes_object_refr_get_space(
                    e,
                    crate::word_as(f.attacker)
                )
            );
            typed_call!(
                super::FAMILY,
                0x0098_9010,
                super::combat_groups::bgs_world_location_set_location(
                    e,
                    crate::word_as(t + CURRENT_DESTINATION),
                    crate::word_as(cover_point),
                    crate::word_as(space)
                )
            );
            if !typed_call!(super::FAMILY, 0x009d_7c80, super::combat_groups::create_path(e, crate::word_as(f.this)); inline)
            {
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006d_32c0,
                    crate::pathing::pathfind_cover_objects::cover_location_destruct(
                        e,
                        crate::word_as(search)
                    )
                );
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006b_37e0,
                    crate::pathing::smoother_pov::holder_drop(e, crate::word_as(avoid))
                );
                return true;
            }
            let delay = e.global::<f32>(HALF);
            start_timer(e, t + CHECK_COVER_TIMER, delay);
            typed_call!(
                crate::pathing::FAMILY,
                0x006d_32c0,
                crate::pathing::pathfind_cover_objects::cover_location_destruct(
                    e,
                    crate::word_as(search)
                )
            );
            break;
        }
        typed_call!(
            crate::pathing::FAMILY,
            0x006d_32c0,
            crate::pathing::pathfind_cover_objects::cover_location_destruct(
                e,
                crate::word_as(search)
            )
        );
    }
    typed_call!(
        crate::pathing::FAMILY,
        0x006b_37e0,
        crate::pathing::smoother_pov::holder_drop(e, crate::word_as(avoid))
    );
    false
}

fn update_arrival(e: &mut Engine, f: &MoveFrame) {
    let t = f.at();
    let mut in_sight = false;
    if e.mem.i32(f.at() + 0x3c) == 0xf
        && typed_call!(
            super::FAMILY,
            0x008d_7f80,
            super::process_actions::highprocess_test_clock(
                e,
                crate::word_as(t + CHECK_DESTINATION_TIMER)
            )
        )
    {
        let place = f.local(0x134);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5650,
            crate::cell_refs::operations::tes_object_refr_get_world_location(
                e,
                crate::word_as(f.attacker),
                crate::word_as(place)
            )
        );
        let distance = f64::from(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x00527a40,
            crate::forms::forms_016::bgs_world_location_get_distance_squared(
                e,
                crate::word_as(place),
                crate::word_as(t + DESTINATION)
            )
        ));
        let first = setting_float(e, DESTINATION_SIGHT_RANGE);
        let second = setting_float(e, DESTINATION_SIGHT_RANGE);

        if ((x87_step(f64::from(first)) * f64::from(second)).value()) > distance {
            let pathing = f.local(0x15c);
            typed_call!(
                crate::pathing::FAMILY,
                0x006d_d220,
                crate::pathing::location::new_from_world_location(
                    e,
                    crate::word_as(pathing),
                    crate::word_as(t + DESTINATION)
                )
            );
            let location = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, place));
            if typed_call!(
                crate::pathing::FAMILY,
                0x006d_7490,
                crate::pathing::pathfind_misc::check_line_of_sight(
                    e,
                    crate::word_as(pathing),
                    crate::word_as(location),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            ) {
                in_sight = true;
            }
            typed_call!(
                crate::forms::FAMILY,
                0x004f_f7e0,
                crate::forms::fields::write_save_game_vtable(e, crate::word_as(pathing))
            );
        }
        let delay = setting_float(e, DESTINATION_CHECK_INTERVAL);
        start_timer(e, t + CHECK_DESTINATION_TIMER, delay);
    }
    if in_sight {
        typed_call!(
            super::FAMILY,
            0x008b_3ab0,
            super::actor_pathing::stop_moving(e, crate::word_as(f.attacker))
        );
    }
    if in_sight
        || (typed_call!(
            super::FAMILY,
            0x008b_3bb0,
            super::actor_pathing::is_pathing_complete(e, crate::word_as(f.attacker))
        ) != 0)
    {
        if e.mem.u32(f.at() + 0x10) == 2 {
            e.mem.set_u32(f.at() + 0x10, 3);
            let delay = typed_call!(
                super::FAMILY,
                0x009d_8440,
                super::methods::combatproceduremove_get_i_location(e, crate::word_as(f.this))
            );
            start_timer(e, t + HIDING_TIMER, delay);
            let delay = e.global::<f32>(QUARTER);
            start_timer(e, t + CHECK_COVER_TIMER, delay);
            typed_call!(
                super::FAMILY,
                0x0099_6e60,
                super::operations::combat_procedure_set_look_at_target(
                    e,
                    crate::word_as(t),
                    crate::word_as(t + LOOK_AT_POSITION),
                    crate::word_as(3u32)
                )
            );
            typed_call!(
                super::FAMILY,
                0x0099_6e20,
                super::operations::combat_procedure_set_move_mode(
                    e,
                    crate::word_as(t),
                    crate::word_as(2u32)
                )
            );
        } else {
            let kind = e.mem.i32(f.at() + 0x3c);
            typed_call!(
                super::FAMILY,
                0x0099_aa10,
                super::operations::combatstate_invoke_controller_group(
                    e,
                    crate::word_as(f.combat_state),
                    crate::word_as(t + DESTINATION),
                    crate::word_as(u32::from_ne_bytes(kind.to_ne_bytes()))
                )
            );
            typed_call!(
                super::FAMILY,
                0x009c_aae0,
                super::fields::combatprocedureactivateobject_write_u32_at_8(e, crate::word_as(t))
            );
        }
    }
}

fn update_moving(e: &mut Engine, f: &MoveFrame) {
    let t = f.at();
    if update_queued_request(e, f) {
        return;
    }
    if (typed_call!(
        super::FAMILY,
        0x008b_3b90,
        super::actor_pathing::is_pathing_failed(e, crate::word_as(f.attacker))
    ) != 0)
    {
        update_path_failed(e, f);
        return;
    }
    let target_ref: Ptr = Ptr::new(e.mem.u32(f.at() + 0x38));
    if !target_ref.is_null()
        && (typed_call!(
            leaf::FAMILY,
            0x0044_0da0,
            leaf::form_flag_800(e, target_ref.addr())
        ) || typed_call!(
            leaf::FAMILY,
            0x0044_0d80,
            leaf::form_flag_20(e, target_ref.addr())
        ))
    {
        typed_call!(
            super::FAMILY,
            0x009c_aac0,
            super::lifecycle::combatprocedureactivateobject_initialize_field_c(
                e,
                crate::word_as(t),
                crate::word_as(MESSAGE_TARGET_GONE)
            )
        );
        return;
    }
    if update_follow_target(e, f) {
        if e.mem.u32(f.at() + 0x10) == 2 {
            typed_call!(
                super::FAMILY,
                0x009d_6c80,
                super::lifecycle::combat_state_unreserve_cover_location(
                    e,
                    crate::word_as(f.combat_state)
                )
            );
            typed_call!(
                super::FAMILY,
                0x009a_0470,
                super::combat_decisions::combat_state_clear_secondary_cover_location(
                    e,
                    crate::word_as(f.combat_state),
                    crate::word_as(0u32)
                )
            );
            e.mem.set_u8(f.at() + 0x54, u8::from(false));
        }
        copy_location(e, t + DESTINATION, t + CURRENT_DESTINATION);
        e.mem.set_u32(f.at() + 0x10, 1);
        typed_call!(super::FAMILY, 0x009d_7c80, super::combat_groups::create_path(e, crate::word_as(f.this)); inline);
        return;
    }
    let kind = e.mem.i32(f.at() + 0x3c);
    if e.mem.u8(COVER_MODE_BYTE) == 0
        && e.mem.u32(f.at() + 0x10) == 1
        && !(typed_call!(
            super::FAMILY,
            0x008b_3bf0,
            super::actor_pathing::is_waiting_on_path(e, crate::word_as(f.attacker))
        ) != 0)
        && f.process_type == 0
        && kind_flag(e, KIND_TABLE, kind) != 0
        && typed_call!(super::FAMILY, 0x009d_7bd0, super::move_ai::movement_flag(e, crate::word_as(f.combat_state), crate::word_as(1u32)); inline)
        && update_cover_search(e, f)
    {
        return;
    }
    update_arrival(e, f);
}

fn update_hiding(e: &mut Engine, f: &MoveFrame) {
    let t = f.at();
    let mut leave = false;
    let cover = typed_call!(
        super::FAMILY,
        0x0097_fb60,
        super::fields::combatcontroller_read_u32_at_e8(e, crate::word_as(f.combat_state))
    );
    if typed_call!(
        super::FAMILY,
        0x008d_7f80,
        super::process_actions::highprocess_test_clock(e, crate::word_as(t + HIDING_TIMER))
    ) || cover == 0
    {
        leave = true;
    } else if f.target != 0 {
        let started = typed_call!(
            crate::pathing::FAMILY,
            0x006a_7f50,
            crate::pathing::search::first_float(e, crate::word_as(t + HIDING_TIMER))
        );
        let limit = f32::from_bits(x87_store32(
            (x87_step(started) + e.global::<f64>(ONE_DOUBLE)).value(),
        ));
        let now = f64::from(typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5dd0,
            crate::cell_refs::fields::extradataobjects_read_hit_clock(e)
        ));

        if f64::from(limit) < now {
            if (typed_call!(
                super::FAMILY,
                0x0097_f2f0,
                super::fields::read_u8_at_70(e, crate::word_as(f.combat_state))
            ) != 0)
            {
                leave = true;
            } else {
                let copy = f.local(0x184);
                let stamp = typed_call!(
                    super::FAMILY,
                    0x009d_6730,
                    super::lifecycle::combatprocedurehidefromtarget_get_field_a0(
                        e,
                        crate::word_as(f.combat_state),
                        crate::word_as(copy)
                    )
                );
                let other = typed_call!(
                    crate::pathing::FAMILY,
                    0x006a_7f50,
                    crate::pathing::search::first_float(e, crate::word_as(stamp))
                );
                if f64::from(limit) < other {
                    leave = true;
                }
            }
        }
        if !leave
            && engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0097_ee90,
                crate::ai::run_0097ee60::fn_0097ee90(e, crate::word_as(f.combat_state))
            )
            && typed_call!(
                super::FAMILY,
                0x008d_7f80,
                super::process_actions::highprocess_test_clock(
                    e,
                    crate::word_as(t + CHECK_COVER_TIMER)
                )
            )
        {
            let location = typed_call!(
                leaf::FAMILY,
                0x0068_15c0,
                leaf::same_word(e, t + CURRENT_DESTINATION)
            );
            if !engine_core::typed_call!(
                super::FAMILY,
                0x0099_ccd0,
                super::combat_decisions::cover_safe(
                    e,
                    crate::word_as(f.combat_state),
                    crate::word_as(cover + 0x14),
                    crate::word_as(location),
                    crate::word_as(f.target),
                    1
                )
            ) {
                leave = true;
            }
            let delay = e.global::<f32>(QUARTER);
            start_timer(e, t + CHECK_COVER_TIMER, delay);
        }
    }
    if leave {
        e.mem.set_u32(f.at() + 0x10, 0);
        typed_call!(
            super::FAMILY,
            0x009d_6c80,
            super::lifecycle::combat_state_unreserve_cover_location(
                e,
                crate::word_as(f.combat_state)
            )
        );
        e.mem.set_u8(f.at() + 0x54, u8::from(false));
        typed_call!(
            super::FAMILY,
            0x009a_0470,
            super::combat_decisions::combat_state_clear_secondary_cover_location(
                e,
                crate::word_as(f.combat_state),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            super::FAMILY,
            0x0099_6ea0,
            super::operations::combat_procedure_clear_look_at_target(e, crate::word_as(t))
        );
    }
}

// Typed from 009d6ca0
pub fn update(e: &mut Engine, this: Ptr) {
    let attacker = typed_call!(
        super::FAMILY,
        0x0099_6de0,
        super::operations::combat_procedure_get_attacker(e, crate::word_as(this.addr()))
    );
    let process_type = crate::word_as(typed_call!(
        super::FAMILY,
        0x0093_1850,
        super::mobile_object::current_process_type(e, crate::word_as(attacker))
    ));
    let target = typed_call!(
        super::FAMILY,
        0x0099_6e00,
        super::operations::combat_procedure_get_target(e, crate::word_as(this.addr()))
    );
    let controller: Ptr = Ptr::new(e.mem.u32(this.addr() + 0x4));
    let combat_state = (typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(
            e,
            crate::word_as(controller.addr())
        )
    ))
    .addr();
    let state = e.mem.u32(this.addr() + 0x10);
    e.with_stack(UPDATE_FRAME, |e, base| {
        let frame = MoveFrame {
            this,
            ebp: base.addr() + UPDATE_FRAME,
            attacker,
            process_type,
            target,
            combat_state,
        };
        match state {
            0 => update_initializing(e, &frame),
            1 | 2 => update_moving(e, &frame),
            3 => update_hiding(e, &frame),
            _ => {}
        }
    });
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x009d_6ca0, update(Ptr))]
}
