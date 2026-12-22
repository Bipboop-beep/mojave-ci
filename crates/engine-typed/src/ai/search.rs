//! Search movement, door transitions and line-of-sight requests.
use engine_core::{
    args, entry,
    typed::leaf,
    typed_call,
    x87::{x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub},
    AbiFn, Engine, Ptr,
};
const SEARCH_STATE: u32 = 0x10;
const SEARCH_CHECK_DESTINATION_TIMER: u32 = 0x14;
const SEARCH_LOOKING_TIMER: u32 = 0x1c;
const SEARCH_CHECK_DOOR_TIMER: u32 = 0x24;
const SEARCH_INVESTIGATE_LOCATION: u32 = 0x2c;
const SEARCH_DOOR: u32 = 0x3c;
const SEARCH_UPDATE_FRAME: u32 = 0x5e8;
const ONE_HUNDRED_TWENTY_EIGHT: u32 = 0x0101_e704;
const FIVE_HUNDRED_TWELVE: u32 = 0x0102_31a0;
const TWO_FLOAT: u32 = 0x0101_62c0;
const THREE_FLOAT: u32 = 0x0101_7718;
const THIRTY_DOUBLE: u32 = 0x0101_db88;
const PI_DOUBLE: u32 = 0x0101_ff40;
const ONE_DOUBLE: u32 = 0x0101_2070;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const NEAR_CENTER_DOUBLE: u32 = 0x0106_cd60;
const NO_PATH_TO_INVESTIGATE: u32 = 0x0109_1f18;
const NO_PATH_TO_DOOR: u32 = 0x0109_1ef4;
const NO_PATH_TO_CENTER: u32 = 0x0109_1ed0;
const NO_LOS_PATH: u32 = 0x0109_1eb0;
const MOVING_FAILED: u32 = 0x0109_1c54;
const BUILDING_FAILED: u32 = 0x0109_1c30;
const MOVING_TO_DOOR_FAILED: u32 = 0x0109_1e84;
const BUILDING_TO_DOOR_FAILED: u32 = 0x0109_1e60;
const NO_PATH_THROUGH_DOOR: u32 = 0x0109_1e38;
const SEARCHING_FAILED: u32 = 0x0109_1e18;
const BUILDING_SEARCH_FAILED: u32 = 0x0109_1df8;

struct Search {
    this: Ptr,
    attacker: u32,
    process_type: u32,
    group: u32,
    grid: u32,
    state: u32,
    frame: Ptr,
}
impl Search {
    // Stack offsets in this procedure are measured down from the end of the frame.
    fn local(&self, k: u32) -> u32 {
        self.frame.byte_add(SEARCH_UPDATE_FRAME - k).addr()
    }
    fn field(&self, off: u32) -> u32 {
        self.this.addr() + off
    }
    fn start(&self, e: &mut Engine, off: u32, delay: u32) {
        super::components::component_timer_start(e, self.field(off), delay);
    }
    fn start_with_setting(&self, e: &mut Engine, off: u32, setting: u32) {
        let value = super::components::component_setting_value_address(e, setting);
        let delay = x87_quiet_bits(e.mem.u32(value));
        self.start(e, off, delay);
    }
    fn set_state(&self, e: &mut Engine, state: u32) {
        e.mem.set_u32(self.field(SEARCH_STATE), state);
    }
    fn look_around(&self, e: &mut Engine) {
        self.set_state(e, 6);
        self.start(e, SEARCH_LOOKING_TIMER, 1.0f32.to_bits());
    }
    fn fail(&self, e: &mut Engine, text: u32) {
        super::combat_procedures::fail(e, self.this, text);
    }
    fn request_goal(
        &self,
        e: &mut Engine,
        k: u32,
        point: u32,
        space: u32,
        radius: u32,
        before_goal: impl FnOnce(&mut Engine, u32),
    ) -> bool {
        let request = self.local(k);
        typed_call!(
            super::FAMILY,
            0x008b_38d0,
            super::actor_pathing::build_request_ov2(
                e,
                crate::word_as(self.attacker),
                request,
                point,
                space,
                crate::word_as(radius),
                0u32
            )
        );
        before_goal(e, request);
        typed_call!(
            super::FAMILY,
            0x008b_3630,
            super::actor_pathing::set_pathfinding_goal(e, crate::word_as(self.attacker), request)
        )
    }
}
// Typed from 009d8d40
pub fn update(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let attacker = typed_call!(
        super::FAMILY,
        0x0099_6de0,
        super::operations::combat_procedure_get_attacker(e, this)
    );
    typed_call!(
        super::FAMILY,
        0x0099_6e00,
        super::operations::combat_procedure_get_target(e, this)
    );
    let process_type = u32::from_ne_bytes(
        typed_call!(
            super::FAMILY,
            0x0093_1850,
            super::mobile_object::current_process_type(e, crate::word_as(attacker))
        )
        .to_ne_bytes(),
    );
    let controller = e.mem.u32(me + 4);
    let group = typed_call!(
        crate::forms::FAMILY,
        0x004f_b070,
        crate::forms::bgs_explosion::word_at_80(e, crate::word_as(controller))
    );
    let grid = typed_call!(
        crate::dispatch::FAMILY,
        0x009d_9f20,
        crate::dispatch::methods::address_of_offset(e, crate::word_as(group))
    );
    let controller = e.mem.u32(me + 4);
    let state = typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(controller))
    )
    .addr();
    e.with_stack(SEARCH_UPDATE_FRAME, |e, frame| {
        let search = Search {
            this,
            attacker,
            process_type,
            group,
            grid,
            state,
            frame,
        };
        match e.mem.u32(me + SEARCH_STATE) {
            0 => search.begin(e),
            1 | 8 => search.moving(e),
            2 => search.to_door(e),
            3 => search.line_of_sight(e),
            4 => search.face_door(e),
            phase @ 5..=7 => search.finish_looking(e, phase),
            _ => {}
        }
    });
}

impl Search {
    fn fade(&self, e: &mut Engine) -> f64 {
        f64::from(typed_call!(
            super::FAMILY,
            0x008b_cda0,
            super::actor_p6b::fade_value(e, Ptr::new(self.attacker))
        ))
    }
    fn face_door(&self, e: &mut Engine) {
        if self.fade(e) <= e.mem.f64(ZERO_DOUBLE) {
            let door = e.mem.u32(self.field(SEARCH_DOOR));
            if door != 0 {
                let source=typed_call!(crate::cell_refs::FAMILY,0x0056_9000,crate::cell_refs::reference_streams::tes_object_refr_get_linked_door_teleport_rotation(e,Ptr::new(door)));
                let rotation = self.local(0x560);
                super::combat_utilities::copy_point(e, source, rotation);
                let angle = f32::from_bits(x87_quiet_bits(e.mem.u32(rotation + 8)));
                let heading = typed_call!(
                    crate::forms::FAMILY,
                    0x004b_1480,
                    crate::forms::inventory_updates::clamp_angle(e, angle)
                );
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_57d0,
                    crate::cell_refs::components::z_angle(e, Ptr::new(self.attacker), heading)
                );
            }
            self.set_state(e, 5);
        }
    }
    fn still_outside(&self, e: &mut Engine) -> bool {
        let group = Ptr::new(self.group);
        let timer = typed_call!(
            crate::dispatch::FAMILY,
            0x009d_9f40,
            crate::dispatch::scene::part_e0(e, group)
        );
        let area_start = super::combat_procedures::timer_start_time(e, timer);
        let look_start =
            super::combat_procedures::timer_start_time(e, self.this.byte_add(SEARCH_LOOKING_TIMER));
        if look_start.partial_cmp(&area_start) != Some(std::cmp::Ordering::Greater) {
            return false;
        }
        let out = Ptr::new(self.local(0x5b8));
        let location = typed_call!(
            super::FAMILY,
            0x009d_9f60,
            super::combat_groups::combatproceduresearch_initialize_offset(e, group, out); inline
        );
        let space = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, location));
        space
            != typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5ca0,
                crate::cell_refs::components::tes_object_refr_get_space(e, Ptr::new(self.attacker))
            )
    }
    fn finish_looking(&self, e: &mut Engine, phase: u32) {
        if phase == 7 && self.still_outside(e) {
            return;
        }
        if !super::components::component_timer_expired(e, self.field(SEARCH_LOOKING_TIMER)) {
            return;
        }
        if phase == 5 && self.fade(e) < e.mem.f64(ONE_DOUBLE) {
            typed_call!(
                super::FAMILY,
                0x008b_cd20,
                super::actor_p6b::fade_in(e, Ptr::new(self.attacker))
            );
        }
        self.set_state(e, 0);
    }
    // Prefer a search location, then a door, then the search center.
    fn begin(&self, e: &mut Engine) {
        let this = self.this;
        let attacker = self.attacker;
        let group = self.group;
        if self.process_type == 0 {
            let controller = e.mem.u32(self.field(4));
            if typed_call!(
                crate::dispatch::FAMILY,
                0x009d_9f00,
                crate::dispatch::lifecycle::get_field_144(e, crate::word_as(controller))
            ) == 4
            {
                self.set_state(e, 7);
                let delay = x87_quiet_bits(e.mem.u32(TWO_FLOAT));
                self.start(e, SEARCH_LOOKING_TIMER, delay);
                return;
            }
        }
        e.mem.set_u32(self.field(SEARCH_DOOR), 0);
        if typed_call!(
            super::FAMILY,
            0x0097_ef30,
            super::methods::get_offset_3(e, crate::word_as(group))
        )
        .to_le_bytes()[0]
            == 0
        {
            return;
        }
        let location = typed_call!(
            super::FAMILY,
            0x0098_bc00,
            super::combat_coordination::combat_group_find_search_location(
                e,
                crate::word_as(group),
                crate::word_as(attacker),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        )
        .addr();
        let far_enough = location != 0 && {
            let distance = f64::from(typed_call!(
                super::FAMILY,
                0x0098_5bb0,
                super::combat_procedures::combatgroup_query_time_stamp_age(
                    e,
                    crate::word_as(location)
                )
            ));
            let limit: f64 = e.global(THIRTY_DOUBLE);
            distance > limit
        };
        if far_enough {
            typed_call!(
                crate::pathing::FAMILY,
                0x006e_2420,
                crate::pathing::requests::request_construct(e, crate::word_as(self.local(0xdc)))
            );
            let radius = x87_quiet_bits(e.mem.u32(ONE_HUNDRED_TWENTY_EIGHT));
            let space = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, location));
            let point = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, location));
            let accepted = self.request_goal(e, 0xdc, point, space, radius, |e, request| {
                typed_call!(
                    super::FAMILY,
                    0x008e_7c50,
                    super::fields::pathing_request_write_u8_at_9c(
                        e,
                        crate::word_as(request),
                        crate::word_as(0u32)
                    )
                );
            });
            if !accepted {
                self.fail(e, NO_PATH_TO_INVESTIGATE);
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006e_2620,
                    crate::pathing::requests::request_dtor(e, crate::word_as(self.local(0xdc)))
                );
                return;
            }
            self.set_state(e, 1);
            self.start_with_setting(e, SEARCH_CHECK_DESTINATION_TIMER, 0x011c_e9c0);
            for k in 0..4u32 {
                let word = e.mem.u32(location + 4 * k);
                e.mem
                    .set_u32(self.field(SEARCH_INVESTIGATE_LOCATION) + 4 * k, word);
            }
            typed_call!(
                crate::pathing::FAMILY,
                0x006e_2620,
                crate::pathing::requests::request_dtor(e, crate::word_as(self.local(0xdc)))
            );
            typed_call!(
                super::FAMILY,
                0x0099_6e20,
                super::operations::combat_procedure_set_move_mode(e, this, 1u32)
            );
            return;
        }
        let setting = if self.process_type == 0 {
            0x011c_f938
        } else {
            0x011c_ef5c
        };
        let value = super::components::component_setting_value_address(e, setting);
        let range = x87_quiet_bits(e.mem.u32(value));
        let door = typed_call!(
            super::FAMILY,
            0x0098_c3d0,
            super::combat_coordination::combat_group_find_search_door(
                e,
                crate::word_as(group),
                crate::word_as(attacker),
                crate::word_as(range),
                crate::word_as(1u32)
            )
        )
        .addr();
        if door != 0 {
            typed_call!(
                crate::pathing::FAMILY,
                0x006e_2420,
                crate::pathing::requests::request_construct(e, crate::word_as(self.local(0x19c)))
            );
            let space = typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5ca0,
                crate::cell_refs::components::tes_object_refr_get_space(e, crate::word_as(door))
            );
            let point = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8fa0,
                crate::cell_refs::operations::tes_object_refr_get_linked_door_teleport_position(
                    e,
                    crate::word_as(door)
                )
            );
            let accepted = self.request_goal(e, 0x19c, point, space, 0, |e, request| {
            let source = typed_call!(crate::cell_refs::FAMILY,0x0056_9000,crate::cell_refs::reference_streams::tes_object_refr_get_linked_door_teleport_rotation(e, crate::word_as(door)));
            let rotation = self.local(0xec);
            for k in 0..3u32 {
                let word = e.mem.u32(source + 4 * k);
                e.mem.set_u32(rotation + 4 * k, word);
            }
            let pi: f64 = e.global(PI_DOUBLE);
            let back = x87_store32(x87_sub(x87_load32(e.mem.u32(rotation + 8)), pi));
            let heading = f64::from(typed_call!(crate::forms::FAMILY,0x004b_1480,crate::forms::inventory_updates::clamp_angle(e, crate::word_as(x87_quiet_bits(back)))));
            typed_call!(super::FAMILY,0x008e_7c20,super::methods::pathing_request_initialize_offset(e, crate::word_as(request), crate::word_as(x87_store32(heading))));
        });
            if !accepted {
                self.fail(e, NO_PATH_TO_DOOR);
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006e_2620,
                    crate::pathing::requests::request_dtor(e, crate::word_as(self.local(0x19c)))
                );
                return;
            }
            self.set_state(e, 2);
            e.mem.set_u32(self.field(SEARCH_DOOR), door);
            typed_call!(
                super::FAMILY,
                0x0098_c750,
                super::operations::combatgroup_update_offset_2(e, crate::word_as(group), door)
            );
            typed_call!(
                crate::pathing::FAMILY,
                0x006e_2620,
                crate::pathing::requests::request_dtor(e, crate::word_as(self.local(0x19c)))
            );
            typed_call!(
                super::FAMILY,
                0x0099_6e20,
                super::operations::combat_procedure_set_move_mode(e, this, 1u32)
            );
            return;
        }
        let center = typed_call!(
            super::FAMILY,
            0x009d_9f60,
            super::combat_groups::combatproceduresearch_initialize_offset(
                e,
                crate::word_as(group),
                crate::word_as(self.local(0x1ac))
            ); inline
        )
        .addr();
        if self.grid != 0 {
            let space = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, center));
            if space
                == typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5ca0,
                    crate::cell_refs::components::tes_object_refr_get_space(
                        e,
                        crate::word_as(attacker)
                    )
                )
            {
                self.with_line_of_sight(e, location);
                return;
            }
        }
        let own = self.local(0x1bc);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5650,
            crate::cell_refs::operations::tes_object_refr_get_world_location(
                e,
                crate::word_as(attacker),
                crate::word_as(own)
            )
        );
        let squared = f64::from(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x00527a40,
            crate::forms::forms_016::bgs_world_location_get_distance_squared(
                e,
                crate::word_as(own),
                crate::word_as(center)
            )
        ));
        let near: f64 = e.global(NEAR_CENTER_DOUBLE);
        if squared <= near || squared.is_nan() {
            self.look_around(e);
        } else {
            let request = self.local(0x26c);
            typed_call!(
                crate::pathing::FAMILY,
                0x006e_2420,
                crate::pathing::requests::request_construct(e, crate::word_as(request))
            );
            if typed_call!(
                super::FAMILY,
                0x009a_02a0,
                super::combat_behavior::combat_state_check_movement(
                    e,
                    crate::word_as(self.state),
                    center,
                    crate::word_as(1u32),
                    crate::word_as(0u32)
                )
            ) {
                let radius = x87_quiet_bits(e.mem.u32(ONE_HUNDRED_TWENTY_EIGHT));
                let space = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, center));
                let point = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, center));
                if !self.request_goal(e, 0x26c, point, space, radius, |_, _| {}) {
                    self.fail(e, NO_PATH_TO_CENTER);
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x006e_2620,
                        crate::pathing::requests::request_dtor(e, crate::word_as(request))
                    );
                    return;
                }
                for k in 0..4u32 {
                    let word = e.mem.u32(center + 4 * k);
                    e.mem
                        .set_u32(self.field(SEARCH_INVESTIGATE_LOCATION) + 4 * k, word);
                }
                self.set_state(e, 8);
            }
            typed_call!(
                crate::pathing::FAMILY,
                0x006e_2620,
                crate::pathing::requests::request_dtor(e, crate::word_as(request))
            );
        }
        typed_call!(
            super::FAMILY,
            0x0099_6e20,
            super::operations::combat_procedure_set_move_mode(e, this, 1u32)
        );
    }

    // Build the line-of-sight request after choosing a search center.
    fn with_line_of_sight(&self, e: &mut Engine, location: u32) {
        let this = self.this;
        let attacker = self.attacker;
        let group = self.group;
        let holder = typed_call!(
            super::FAMILY,
            0x009d_8d20,
            super::fields::combatproceduresearch_read_u32_at_ec(e, crate::word_as(group))
        );
        if holder != 0 && holder != attacker {
            return;
        }
        let request = self.local(0x35c);
        typed_call!(
            crate::pathing::FAMILY,
            0x006e_57e0,
            crate::pathing::los_request::new(e, crate::word_as(request))
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x006e_29f0,
            crate::pathing::requests::fill_from_actor(e, crate::word_as(request), attacker)
        );
        if e.vcall(attacker, 0x21c, &args![]).bool() {
            let extra = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, attacker)
            ) + 0x30;
            let value = e.vcall(extra, 0x28, &args![]).u8();
            typed_call!(
                crate::pathing::FAMILY,
                0x006e_2b50,
                crate::pathing::requests::set_cant_open_doors(
                    e,
                    crate::word_as(request),
                    crate::word_as(u32::from(value))
                )
            );
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x008d_f000,
            crate::dispatch::forward::highprocess_forward_to_member(e, crate::word_as(request))
        );
        let pointer = self.local(0x564);
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(pointer),
                crate::word_as(self.grid)
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009d_9ec0,
            crate::dispatch::unplaced_b_g2::assign_pointer_b0(
                e,
                crate::word_as(request),
                crate::word_as(pointer)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(pointer))
        );
        let target = typed_call!(
            crate::interface::FAMILY,
            0x0070_58c0,
            crate::interface::interface_cpp::fn_007058c0(e, self.state)
        );
        if target != 0 && matches!(e.mem.u8(target), 1..=3) {
            let distance = f64::from(typed_call!(
                super::FAMILY,
                0x009a_0b00,
                super::operations::combat_state_get_location_target_distance(
                    e,
                    crate::word_as(self.state)
                )
            ));
            let point = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, target + 8));
            let (x, y, z) = (e.mem.u32(point), e.mem.u32(point + 4), e.mem.u32(point + 8));
            typed_call!(
                crate::pathing::FAMILY,
                0x006e_5a40,
                crate::pathing::los_request::set_search_center(
                    e,
                    crate::word_as(request),
                    x,
                    y,
                    z,
                    crate::word_as(x87_store32(distance))
                )
            );
        }
        if location != 0 {
            let space = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, location));
            if space
                == typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5ca0,
                    crate::cell_refs::components::tes_object_refr_get_space(
                        e,
                        crate::word_as(attacker)
                    )
                )
            {
                let point = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, location));
                let goal = self.local(0x58c);
                let goal = typed_call!(
                    crate::pathing::FAMILY,
                    0x006d_ce10,
                    crate::pathing::location::new_at_reference(
                        e,
                        crate::word_as(goal),
                        crate::word_as(point),
                        crate::word_as(attacker)
                    )
                )
                .addr();
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006d_1bc0,
                    crate::pathing::pathfind_accessors::set_embedded_location(
                        e,
                        crate::word_as(request),
                        crate::word_as(goal)
                    )
                );
                typed_call!(
                    crate::forms::FAMILY,
                    0x004f_f7e0,
                    crate::forms::fields::write_save_game_vtable(
                        e,
                        crate::word_as(self.local(0x58c))
                    )
                );
            }
        }
        let range = x87_quiet_bits(e.mem.u32(FIVE_HUNDRED_TWELVE));
        typed_call!(
            crate::pathing::FAMILY,
            0x006e_4340,
            crate::pathing::cover_request::set_max_height_change(
                e,
                crate::word_as(request),
                crate::word_as(range)
            )
        );
        typed_call!(
            super::FAMILY,
            0x008a_d8f0,
            super::actor_life_state::set_byte_9b(e, crate::word_as(request), crate::word_as(0u32))
        );
        let ignored = self.local(0x27c);
        typed_call!(
            crate::scene::FAMILY,
            0x0049_f1c0,
            crate::scene::containers::point_array_new(e, crate::word_as(ignored))
        );
        if typed_call!(
            super::FAMILY,
            0x0098_c7b0,
            super::combat_roster::search_ignore_locations(
                e,
                crate::word_as(group),
                crate::word_as(attacker),
                crate::word_as(ignored)
            )
        ) {
            typed_call!(
                crate::pathing::FAMILY,
                0x009d_9ee0,
                crate::pathing::teleport::copy_to_9d9ee0(
                    e,
                    crate::word_as(request),
                    crate::word_as(ignored)
                )
            );
        }
        if typed_call!(
            super::FAMILY,
            0x008b_b630,
            super::actor_p6::set_pathfinding_flee(e, crate::word_as(attacker), request)
        )
        .to_le_bytes()[0]
            == 0
        {
            self.fail(e, NO_LOS_PATH);
            typed_call!(
                crate::scene::FAMILY,
                0x0049_f1f0,
                crate::scene::containers::point_array_destruct(e, crate::word_as(ignored))
            );
            typed_call!(
                crate::pathing::FAMILY,
                0x006e_58d0,
                crate::pathing::los_request::destructor(e, crate::word_as(request))
            );
            return;
        }
        typed_call!(
            super::FAMILY,
            0x009d_8d00,
            super::fields::combatproceduresearch_write_u32_at_ec(
                e,
                crate::word_as(group),
                attacker
            )
        );
        self.start_with_setting(e, SEARCH_CHECK_DESTINATION_TIMER, 0x011c_ecc4);
        self.set_state(e, 3);
        self.start_with_setting(e, SEARCH_CHECK_DOOR_TIMER, 0x011c_e8f4);
        typed_call!(
            crate::scene::FAMILY,
            0x0049_f1f0,
            crate::scene::containers::point_array_destruct(e, crate::word_as(ignored))
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x006e_58d0,
            crate::pathing::los_request::destructor(e, crate::word_as(request))
        );
        typed_call!(
            super::FAMILY,
            0x0099_6e20,
            super::operations::combat_procedure_set_move_mode(e, this, 1u32)
        );
    }
    fn moving(&self, e: &mut Engine) {
        let attacker = self.attacker;
        if typed_call!(
            super::FAMILY,
            0x008b_3b90,
            super::actor_pathing::is_pathing_failed(e, crate::word_as(attacker))
        )
        .to_le_bytes()[0]
            != 0
        {
            if typed_call!(
                super::FAMILY,
                0x008b_3960,
                super::actor_pathing::is_path_valid(e, crate::word_as(attacker))
            )
            .to_le_bytes()[0]
                == 0
            {
                typed_call!(
                    super::FAMILY,
                    0x009a_0ec0,
                    super::combat_behavior::combat_state_add_unreachable_location(
                        e,
                        crate::word_as(self.state),
                        self.field(SEARCH_INVESTIGATE_LOCATION)
                    )
                );
            }
            let text = if typed_call!(
                super::FAMILY,
                0x008b_3960,
                super::actor_pathing::is_path_valid(e, crate::word_as(attacker))
            )
            .to_le_bytes()[0]
                != 0
            {
                MOVING_FAILED
            } else {
                BUILDING_FAILED
            };
            self.fail(e, text);
            return;
        }
        let mut seen = false;
        if e.mem.u32(self.field(SEARCH_STATE)) == 1
            && typed_call!(
                super::FAMILY,
                0x008d_7f80,
                super::process_actions::highprocess_test_clock(
                    e,
                    crate::word_as(self.field(SEARCH_CHECK_DESTINATION_TIMER))
                )
            )
        {
            let own = self.local(0x374);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5650,
                crate::cell_refs::operations::tes_object_refr_get_world_location(
                    e,
                    crate::word_as(attacker),
                    crate::word_as(own)
                )
            );
            let squared = f64::from(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x00527a40,
                crate::forms::forms_016::bgs_world_location_get_distance_squared(
                    e,
                    crate::word_as(own),
                    crate::word_as(self.field(SEARCH_INVESTIGATE_LOCATION))
                )
            ));
            let first = super::components::component_setting_value_address(e, 0x011c_f2a0u32);
            let second = super::components::component_setting_value_address(e, 0x011c_f2a0u32);
            let range = x87_mul(x87_load32(e.mem.u32(first)), x87_m32(e.mem.u32(second)));
            if range > squared {
                let location = self.local(0x39c);
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006d_d220,
                    crate::pathing::location::new_from_world_location(
                        e,
                        crate::word_as(location),
                        crate::word_as(self.field(SEARCH_INVESTIGATE_LOCATION))
                    )
                );
                let point = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, own));
                if typed_call!(
                    crate::pathing::FAMILY,
                    0x006d_7490,
                    crate::pathing::pathfind_misc::check_line_of_sight(
                        e,
                        crate::word_as(location),
                        crate::word_as(point),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                ) {
                    seen = true;
                }
                typed_call!(
                    crate::forms::FAMILY,
                    0x004f_f7e0,
                    crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
                );
            }
            self.start_with_setting(e, SEARCH_CHECK_DESTINATION_TIMER, 0x011c_fad4);
        }
        if seen
            || typed_call!(
                super::FAMILY,
                0x008b_3bb0,
                super::actor_pathing::is_pathing_complete(e, crate::word_as(attacker))
            )
            .to_le_bytes()[0]
                != 0
        {
            if seen {
                typed_call!(
                    super::FAMILY,
                    0x008b_3ab0,
                    super::actor_pathing::stop_moving(e, crate::word_as(attacker))
                );
            }
            typed_call!(
                super::FAMILY,
                0x0098_bd70,
                super::group::visit_search_locations(
                    e,
                    crate::word_as(self.group),
                    crate::word_as(self.field(SEARCH_INVESTIGATE_LOCATION))
                )
            );
            self.look_around(e);
        }
    }
    fn to_door(&self, e: &mut Engine) {
        let attacker = self.attacker;
        if typed_call!(
            super::FAMILY,
            0x008b_3b90,
            super::actor_pathing::is_pathing_failed(e, crate::word_as(attacker))
        )
        .to_le_bytes()[0]
            != 0
        {
            if typed_call!(
                super::FAMILY,
                0x008b_3960,
                super::actor_pathing::is_path_valid(e, crate::word_as(attacker))
            )
            .to_le_bytes()[0]
                == 0
                && e.mem.u32(self.field(SEARCH_DOOR)) != 0
            {
                let door = e.mem.u32(self.field(SEARCH_DOOR));
                let location = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5650,
                    crate::cell_refs::operations::tes_object_refr_get_world_location(
                        e,
                        crate::word_as(door),
                        crate::word_as(self.local(0x59c))
                    )
                )
                .addr();
                typed_call!(
                    super::FAMILY,
                    0x009a_0ec0,
                    super::combat_behavior::combat_state_add_unreachable_location(
                        e,
                        crate::word_as(self.state),
                        location
                    )
                );
                let door = e.mem.u32(self.field(SEARCH_DOOR));
                typed_call!(
                    super::FAMILY,
                    0x0098_c710,
                    super::operations::combat_group_failed_to_investigate_search_door(
                        e,
                        crate::word_as(self.group),
                        door
                    )
                );
            }
            let text = if typed_call!(
                super::FAMILY,
                0x008b_3960,
                super::actor_pathing::is_path_valid(e, crate::word_as(attacker))
            )
            .to_le_bytes()[0]
                != 0
            {
                MOVING_TO_DOOR_FAILED
            } else {
                BUILDING_TO_DOOR_FAILED
            };
            self.fail(e, text);
            return;
        }
        if typed_call!(
            super::FAMILY,
            0x008b_3bb0,
            super::actor_pathing::is_pathing_complete(e, crate::word_as(attacker))
        )
        .to_le_bytes()[0]
            == 0
        {
            return;
        }
        if e.mem.u32(self.field(SEARCH_DOOR)) == 0 {
            self.look_around(e);
            return;
        }
        let door = e.mem.u32(self.field(SEARCH_DOOR));
        typed_call!(
            super::FAMILY,
            0x0098_c6e0,
            super::operations::combatgroup_update_offset(e, crate::word_as(self.group), door)
        );
        if self.process_type == 0 {
            typed_call!(
                super::FAMILY,
                0x008b_cd60,
                super::actor_p6b::fade_out(e, crate::word_as(attacker))
            );
            self.set_state(e, 4);
            let delay = x87_quiet_bits(e.mem.u32(THREE_FLOAT));
            self.start(e, SEARCH_LOOKING_TIMER, delay);
        } else {
            let request = self.local(0x454);
            typed_call!(
                crate::pathing::FAMILY,
                0x006e_2420,
                crate::pathing::requests::request_construct(e, crate::word_as(request))
            );
            let door = e.mem.u32(self.field(SEARCH_DOOR));
            let teleport = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8e50,
                crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
                    e,
                    crate::word_as(door)
                )
            );
            if teleport == 0 {
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006e_2620,
                    crate::pathing::requests::request_dtor(e, crate::word_as(request))
                );
                return;
            }
            let space = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_a3f0,
                crate::cell_refs::methods::teleportdata_get_space(e, crate::word_as(teleport))
            );
            let point = engine_core::typed_call!(
                engine_core::typed::shared::FAMILY,
                0x0071_7e50,
                engine_core::typed::shared::address_plus_4(e, teleport)
            );
            if !self.request_goal(e, 0x454, point, space, 0, |_, _| {}) {
                self.fail(e, NO_PATH_THROUGH_DOOR);
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006e_2620,
                    crate::pathing::requests::request_dtor(e, crate::word_as(request))
                );
                return;
            }
            self.set_state(e, 2);
            typed_call!(
                crate::pathing::FAMILY,
                0x006e_2620,
                crate::pathing::requests::request_dtor(e, crate::word_as(request))
            );
        }
        e.mem.set_u32(self.field(SEARCH_DOOR), 0);
    }
    fn line_of_sight(&self, e: &mut Engine) {
        let attacker = self.attacker;
        let group = self.group;
        if typed_call!(
            super::FAMILY,
            0x008b_3b90,
            super::actor_pathing::is_pathing_failed(e, crate::word_as(attacker))
        )
        .to_le_bytes()[0]
            != 0
        {
            if typed_call!(
                super::FAMILY,
                0x008b_3960,
                super::actor_pathing::is_path_valid(e, crate::word_as(attacker))
            )
            .to_le_bytes()[0]
                == 0
            {
                let failed = typed_call!(
                    super::FAMILY,
                    0x008b_39d0,
                    super::actor_pathing::failed_path_destination(e, crate::word_as(attacker))
                );
                if failed != 0 && self.grid != 0 {
                    e.call(0x006d_d6f0, &args![failed, 0u32]);
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x006e_0bc0,
                        crate::pathing::los_grid::location_update(
                            e,
                            crate::word_as(self.grid),
                            crate::word_as(failed),
                            crate::word_as(1u32)
                        )
                    );
                    typed_call!(
                        super::FAMILY,
                        0x0091_5d20,
                        super::fields::middle_high_process_set_want_weapon_drawn(
                            e,
                            crate::word_as(group),
                            crate::word_as(1u32)
                        )
                    );
                }
            }
            let text = if typed_call!(
                super::FAMILY,
                0x008b_3960,
                super::actor_pathing::is_path_valid(e, crate::word_as(attacker))
            )
            .to_le_bytes()[0]
                != 0
            {
                SEARCHING_FAILED
            } else {
                BUILDING_SEARCH_FAILED
            };
            self.fail(e, text);
            return;
        }
        if typed_call!(
            super::FAMILY,
            0x008d_7f80,
            super::process_actions::highprocess_test_clock(
                e,
                crate::word_as(self.field(SEARCH_CHECK_DOOR_TIMER))
            )
        ) && self.process_type == 0
        {
            self.start_with_setting(e, SEARCH_CHECK_DOOR_TIMER, 0x011c_e8f4);
            let value = super::components::component_setting_value_address(e, 0x011c_e0f0u32);
            let range = x87_quiet_bits(e.mem.u32(value));
            let door = typed_call!(
                super::FAMILY,
                0x0098_c3d0,
                super::combat_coordination::combat_group_find_search_door(
                    e,
                    crate::word_as(group),
                    crate::word_as(attacker),
                    crate::word_as(range),
                    crate::word_as(1u32)
                )
            )
            .addr();
            if door != 0 {
                let request = self.local(0x514);
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006e_2420,
                    crate::pathing::requests::request_construct(e, crate::word_as(request))
                );
                let space = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5ca0,
                    crate::cell_refs::components::tes_object_refr_get_space(
                        e,
                        crate::word_as(door)
                    )
                );
                let point = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_8fa0,
                    crate::cell_refs::operations::tes_object_refr_get_linked_door_teleport_position(
                        e,
                        crate::word_as(door)
                    )
                );
                if self.request_goal(e, 0x514, point, space, 0, |_, _| {}) {
                    self.set_state(e, 2);
                    e.mem.set_u32(self.field(SEARCH_DOOR), door);
                    typed_call!(
                        super::FAMILY,
                        0x0098_c750,
                        super::operations::combatgroup_update_offset_2(
                            e,
                            crate::word_as(group),
                            door
                        )
                    );
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x006e_2620,
                        crate::pathing::requests::request_dtor(e, crate::word_as(request))
                    );
                    return;
                }
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006e_2620,
                    crate::pathing::requests::request_dtor(e, crate::word_as(request))
                );
            }
        }
        let mut arrived = false;
        if self.grid != 0
            && typed_call!(
                super::FAMILY,
                0x008d_7f80,
                super::process_actions::highprocess_test_clock(
                    e,
                    crate::word_as(self.field(SEARCH_CHECK_DESTINATION_TIMER))
                )
            )
        {
            let location = self.local(0x53c);
            typed_call!(
                crate::pathing::FAMILY,
                0x006d_cbb0,
                crate::pathing::location::new(e, crate::word_as(location))
            );
            if typed_call!(
                super::FAMILY,
                0x008b_3860,
                super::actor_pathing::path_end_location(e, crate::word_as(attacker), location)
            )
            .to_le_bytes()[0]
                != 0
            {
                let point = typed_call!(
                    crate::scripts::FAMILY,
                    0x005c_3420,
                    crate::scripts::quest_commands::copy_position_words(
                        e,
                        crate::word_as(location),
                        crate::word_as(self.local(0x5a8))
                    )
                )
                .addr();
                let position = e.vcall(attacker, 0x1f4, &args![]).u32();
                let offset = self.local(0x548);
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9ef0,
                    crate::pathing::point::subtract(
                        e,
                        crate::word_as(position),
                        crate::word_as(offset),
                        crate::word_as(point)
                    )
                );
                let squared = x87_store32(f64::from(typed_call!(
                    crate::pathing::FAMILY,
                    0x004a_7290,
                    crate::pathing::point::length_squared(e, crate::word_as(offset))
                )));
                let first = super::components::component_setting_value_address(e, 0x011c_f3c0u32);
                let second = super::components::component_setting_value_address(e, 0x011c_f3c0u32);
                let range = x87_mul(x87_load32(e.mem.u32(first)), x87_m32(e.mem.u32(second)));
                if x87_load32(squared) < range {
                    e.call(0x006d_d6f0, &args![location, 0u32]);
                    if typed_call!(
                        crate::pathing::FAMILY,
                        0x006d_d6a0,
                        crate::pathing::location::has_triangle(e, crate::word_as(location))
                    ) && typed_call!(
                        crate::pathing::FAMILY,
                        0x006e_0b50,
                        crate::pathing::los_grid::location_test(
                            e,
                            crate::word_as(self.grid),
                            crate::word_as(location)
                        )
                    )
                    .to_le_bytes()[0]
                        != 0
                    {
                        arrived = true;
                        let mesh = self.local(0x550);
                        typed_call!(
                            crate::extra_data::FAMILY,
                            0x0042_fb00,
                            crate::extra_data::arrays::navmesh_ptr_null(e, mesh)
                        );
                        if typed_call!(
                            crate::pathing::FAMILY,
                            0x006d_d610,
                            crate::pathing::location::mesh(
                                e,
                                crate::word_as(location),
                                crate::word_as(mesh)
                            )
                        ) {
                            let triangle = u32::from(typed_call!(
                                crate::pathing::FAMILY,
                                0x006d_f760,
                                crate::pathing::mark_set::index_getter_f760(
                                    e,
                                    crate::word_as(location)
                                )
                            ));
                            let navmesh =
                                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, mesh));
                            let kind = i8::from_ne_bytes([typed_call!(
                                crate::pathing::FAMILY,
                                0x006d_8910,
                                crate::pathing::pathfind_cover_objects::linked_edge_count(
                                    e,
                                    crate::word_as(navmesh),
                                    crate::word_as(triangle)
                                )
                            )]);
                            let too_far = |e: &mut Engine, setting: u32| {
                                let first =
                                    super::components::component_setting_value_address(e, setting);
                                let second =
                                    super::components::component_setting_value_address(e, setting);
                                let range = x87_mul(
                                    x87_load32(e.mem.u32(first)),
                                    x87_m32(e.mem.u32(second)),
                                );
                                x87_load32(squared) > range
                            };
                            if (kind == 1 && too_far(e, 0x011c_eb68))
                                || (kind == 2 && too_far(e, 0x011c_f2e0))
                            {
                                arrived = false;
                            }
                        }
                        if arrived {
                            typed_call!(
                                super::FAMILY,
                                0x008b_3ab0,
                                super::actor_pathing::stop_moving(e, crate::word_as(attacker))
                            );
                        }
                        typed_call!(
                            crate::extra_data::FAMILY,
                            0x0042_fa40,
                            crate::extra_data::arrays::navmesh_ptr_drop(e, mesh)
                        );
                    }
                }
            }
            self.start_with_setting(e, SEARCH_CHECK_DESTINATION_TIMER, 0x011c_ecc4);
            typed_call!(
                crate::forms::FAMILY,
                0x004f_f7e0,
                crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
            );
        }
        if arrived
            || typed_call!(
                super::FAMILY,
                0x008b_3bb0,
                super::actor_pathing::is_pathing_complete(e, crate::word_as(attacker))
            )
            .to_le_bytes()[0]
                != 0
        {
            self.look_around(e);
        }
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x009d_8d40, update(Ptr))]
}
