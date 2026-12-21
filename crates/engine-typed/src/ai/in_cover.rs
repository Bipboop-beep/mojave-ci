//! CombatProcedureBeInCover. Reassess safety before advancing the active movement,
//! waiting, firing or holding phase.
use super::combat_procedures::{
    combat_state as state_of, controller as owner, fail, move_mode, position,
};
use super::{
    actor_ammo, actor_p2_speed, actor_pathing, actor_update, combat_decisions, combat_procedures,
    combat_utilities::{copy_point, sectors},
    components, fields, lifecycle, methods, operations, process_actions, FAMILY,
};
use crate::{ai_queries, cell_refs, dispatch, forms, pathing};
use engine_core::{
    args, entry, typed_call,
    x87::{x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32},
    AbiFn, Engine, Ptr,
};

struct Cover {
    p: Ptr,
    actor: Ptr,
    target: Ptr,
    state: Ptr,
    group: Ptr,
    frame: Ptr,
    mode: u32,
}
fn location(e: &Engine, p: Ptr) -> Ptr {
    Ptr::new(e.mem.u32(p.addr() + 0x14))
}
fn crouching(e: &mut Engine, p: Ptr) -> bool {
    let c = owner(e, p);
    typed_call!(
        FAMILY,
        0x0099_8a30,
        fields::combatstate_read_u8_at_d4(e, c.addr())
    ) != 0
}
fn drop_request(e: &mut Engine, request: Ptr) {
    typed_call!(
        pathing::FAMILY,
        0x006e_2620,
        pathing::requests::request_dtor(e, request)
    );
}
fn distance_squared(e: &mut Engine, a: Ptr, b: Ptr, out: Ptr) -> f64 {
    typed_call!(
        pathing::FAMILY,
        0x0043_9ef0,
        pathing::point::subtract(e, a.cast(), out.cast(), b.cast())
    );
    f64::from(typed_call!(
        pathing::FAMILY,
        0x004a_7290,
        pathing::point::length_squared(e, out.cast())
    ))
}
impl Cover {
    fn local(&self, below: u32) -> Ptr {
        self.frame.byte_add(0x3a0 - below)
    }
    fn phase(&self, e: &Engine) -> u32 {
        e.mem.u32(self.p.addr() + 16)
    }
    fn change(&self, e: &mut Engine, state: u32) {
        e.mem.set_u32(self.p.addr() + 16, state);
    }
    fn look(&self, e: &mut Engine, at: Ptr, priority: u8) {
        typed_call!(
            FAMILY,
            0x0099_6e60,
            operations::combat_procedure_set_look_at_target(e, self.p, at, priority)
        );
    }
    fn clear_look(&self, e: &mut Engine) {
        typed_call!(
            FAMILY,
            0x0099_6ea0,
            operations::combat_procedure_clear_look_at_target(e, self.p)
        );
    }
    fn rotating(&self, e: &mut Engine) -> bool {
        let cover = location(e, self.p);
        typed_call!(
            FAMILY,
            0x009d_3390,
            methods::combatprocedurebeincover_test_cover_test_2_be0(e, cover.addr())
        )
    }
    fn lose_cover(&self, e: &mut Engine, mark: u8, reason: u32) {
        typed_call!(
            FAMILY,
            0x009a_03d0,
            combat_decisions::combat_state_clear_cover_location(e, self.state.cast(), mark)
        );
        fail(e, self.p, reason);
    }
    fn running(&self, e: &mut Engine, off: u32) -> bool {
        typed_call!(
            FAMILY,
            0x0097_fa50,
            process_actions::combatcontroller_get_step(e, self.p.byte_add(off))
        )
    }
    fn expired(&self, e: &mut Engine, off: u32) -> bool {
        components::component_timer_expired(e, self.p.addr() + off)
    }
    fn start(&self, e: &mut Engine, off: u32, value: u32) {
        components::component_timer_start(e, self.p.addr() + off, value);
    }
    fn start_two(&self, e: &mut Engine, off: u32) {
        let two = x87_quiet_bits(e.mem.u32(0x0101_62c0));
        self.start(e, off, two);
    }
    fn style_timer(&self, e: &mut Engine, off: u32) {
        let owner = owner(e, self.p);
        let style = typed_call!(
            FAMILY,
            0x0098_0070,
            fields::combatcontroller_read_u32_at_f4(e, owner)
        );
        let delay = match off {
            0x3c => {
                typed_call!(
                    FAMILY,
                    0x009d_32e0,
                    combat_procedures::combatprocedurebeincover_query_argument(e, style); inline
                )
            }
            0x44 => {
                typed_call!(
                    FAMILY,
                    0x009d_3310,
                    combat_procedures::combatprocedurebeincover_query_argument_2(e, style); inline
                )
            }
            _ => {
                typed_call!(
                    FAMILY,
                    0x009d_3340,
                    combat_procedures::combatprocedurebeincover_query_argument_3(e, style); inline
                )
            }
        };
        self.start(e, off, x87_store32(delay));
    }
    fn visible(&self, e: &mut Engine) -> bool {
        typed_call!(
            FAMILY,
            0x0097_fb20,
            fields::combatcontroller_read_u8_at_71(e, self.state)
        ) != 0
    }
    fn group_sees(&self, e: &mut Engine) -> bool {
        typed_call!(
            FAMILY,
            0x0098_91a0,
            operations::combatgroup_query_c_member_los_count(e, self.group, self.target)
        ) != 0
    }
    // A new hold must last at least until the next safety check.
    fn reassess(&self, e: &mut Engine) -> bool {
        if !self.running(e, 0x54) {
            self.start(e, 0x54, 1f32.to_bits());
            return false;
        }
        if !self.expired(e, 0x54) {
            return false;
        }
        self.start(e, 0x54, 1f32.to_bits());
        if self.phase(e) == 0 {
            return true;
        }
        if self.visible(e) {
            let cover = location(e, self.p);
            let safe = engine_core::typed_call!(
                super::FAMILY,
                0x0099_ccd0,
                super::combat_decisions::cover_safe(
                    e,
                    crate::word_as(self.state),
                    crate::word_as(cover.byte_add(0x14)),
                    crate::word_as(self.p.byte_add(0x18)),
                    crate::word_as(self.target),
                    1
                )
            );
            if !safe && self.phase(e) != 7 {
                typed_call!(
                    FAMILY,
                    0x008b_3ab0,
                    actor_pathing::stop_moving(e, self.actor)
                );
                self.clear_look(e);
                self.change(e, 7);
                self.start_two(e, 0x5c);
                return false;
            }
        } else {
            let target = self.local(0x40);
            let pos = position(e, self.target);
            copy_point(e, pos.addr(), target.addr());
            let at = self.local(0x34);
            let cover = location(e, self.p);
            copy_point(e, cover.addr() + 8, at.addr());
            if distance_squared(e, target, at, self.local(0x4c)) > e.mem.f64(0x0108_cb08)
                && self.group_sees(e)
            {
                let cover = location(e, self.p);
                typed_call!(
                    cell_refs::FAMILY,
                    0x0054_07b0,
                    cell_refs::fields::tesland_write_u8(e, cover, 1u8)
                );
            }
        }
        true
    }
    fn path(&self, e: &mut Engine, request: Ptr, offset: u32, reason: u32) -> bool {
        typed_call!(
            pathing::FAMILY,
            0x006e_2420,
            pathing::requests::request_construct(e, request)
        );
        let world = typed_call!(
            cell_refs::FAMILY,
            0x0057_5d70,
            cell_refs::reference_streams::tes_object_refr_get_world_space(e, self.actor)
        );
        let cell = typed_call!(
            ai_queries::FAMILY,
            0x008d_6f30,
            ai_queries::queries::word_at_40(e, self.actor.addr())
        );
        typed_call!(
            FAMILY,
            0x008b_3880,
            actor_pathing::build_request(
                e,
                self.actor,
                request.addr(),
                self.p.addr() + offset,
                cell,
                world,
                0f32,
                0u32
            )
        );
        let accepted = typed_call!(
            FAMILY,
            0x008b_3630,
            actor_pathing::set_pathfinding_goal(e, self.actor, request.addr())
        );
        if !accepted {
            fail(e, self.p, reason);
            drop_request(e, request);
        }
        accepted
    }
    fn initialize(&self, e: &mut Engine) {
        let cover = location(e, self.p);
        e.mem.set_u8(cover.addr() + 0x74, 0);
        let controller = owner(e, self.p);
        typed_call!(
            FAMILY,
            0x009a_9370,
            sectors::combat_utilities_calculate_cover_positions(
                e,
                controller,
                cover,
                self.p.byte_add(0x18),
                self.p.byte_add(0x24)
            )
        );
        copy_point(e, self.p.addr() + 0x24, self.p.addr() + 0x30);
        let height = if crouching(e, self.p) {
            typed_call!(
                FAMILY,
                0x0088_54d0,
                actor_p2_speed::sneak_height(e, self.actor, false)
            )
        } else {
            typed_call!(FAMILY, 0x0088_53a0, actor_update::height(e, self.actor))
        };
        let z = self.p.addr() + 0x38;
        let raised = x87_add(
            x87_mul(f64::from(height), e.mem.f64(0x0101_de30)),
            x87_m32(e.mem.u32(z)),
        );
        e.mem.set_u32(z, x87_store32(raised));
        let request = self.local(0x104);
        if !self.path(e, request, 0x18, TEXT_CANNOT_SETUP_COVER_POSITION) {
            return;
        }
        self.change(e, 6);
        if self.rotating(e) {
            self.look(e, self.p.byte_add(0x30), 3);
        }
        move_mode(e, self.p, 3);
        drop_request(e, request);
    }
    fn back(&self, e: &mut Engine, request: Ptr) {
        if self.path(e, request, 0x18, TEXT_CANNOT_SETUP_BACK_TO_COVER) {
            move_mode(e, self.p, self.mode);
            self.change(e, 5);
            drop_request(e, request);
        }
    }
    fn moving(&self, e: &mut Engine, phase: u32) {
        if typed_call!(
            FAMILY,
            0x008b_3b90,
            actor_pathing::is_pathing_failed(e, self.actor)
        ) != 0
        {
            let valid = typed_call!(
                FAMILY,
                0x008b_3960,
                actor_pathing::is_path_valid(e, self.actor)
            ) != 0;
            let reason = match (phase, valid) {
                (2, true) => TEXT_PATHING_FAILED_OUT,
                (2, false) => TEXT_PATH_BUILDING_FAILED_OUT,
                (5, true) => TEXT_PATHING_FAILED_IN,
                (5, false) => TEXT_PATH_BUILDING_FAILED_IN,
                (_, true) => TEXT_PATHING_FAILED_IN_AND_ROTATING,
                (_, false) => TEXT_PATH_BUILDING_FAILED_IN_AND_ROTATE,
            };
            fail(e, self.p, reason);
        } else if typed_call!(
            FAMILY,
            0x008b_3bb0,
            actor_pathing::is_pathing_complete(e, self.actor)
        ) != 0
        {
            if phase == 2 {
                self.change(e, 3);
                self.clear_look(e);
                self.style_timer(e, 0x44);
            } else {
                self.change(e, 1);
                if phase == 5 {
                    self.clear_look(e);
                }
                move_mode(e, self.p, 2);
                self.style_timer(e, 0x3c);
            }
        } else if phase == 5 {
            let pos = position(e, self.actor);
            let squared = distance_squared(e, pos, self.p.byte_add(0x18), self.local(0x364));
            if squared < e.mem.f64(0x0101_ecb8) {
                self.change(e, 6);
                if self.rotating(e) {
                    self.look(e, self.p.byte_add(0x30), 3);
                }
                move_mode(e, self.p, 1);
            }
        }
    }
    fn reloading(&self, e: &mut Engine) -> bool {
        typed_call!(
            FAMILY,
            0x008a_8870,
            actor_ammo::is_reload_action(e, self.actor)
        )
    }
    fn low_clip(&self, e: &mut Engine, setting: u32) -> bool {
        let clip = typed_call!(
            FAMILY,
            0x008a_88f0,
            actor_ammo::ammo_clip_percent(e, self.actor)
        );
        let addr = components::component_setting_value_address(e, setting);
        x87_load32(e.mem.u32(addr)) > f64::from(clip)
    }
    fn stamp(&self, e: &mut Engine, out: Ptr) -> Ptr {
        typed_call!(
            FAMILY,
            0x0097_fb40,
            lifecycle::combatcontroller_initialize_field_9c(e, self.state, out)
        )
    }
    fn behind(&self, e: &mut Engine) {
        if self.reloading(e) {
            return;
        }
        let stamp = self.stamp(e, self.local(0x34c));
        if f64::from(combat_procedures::component_time_stamp_age(e, stamp)) > e.mem.f64(0x0101_1588)
            && self.low_clip(e, 0x011c_e320)
        {
            typed_call!(FAMILY, 0x008a_8840, actor_ammo::queue_reload(e, self.actor));
            return;
        }
        if !self.expired(e, 0x3c) {
            return;
        }
        let request = self.local(0x1b4);
        if !self.path(e, request, 0x24, TEXT_CANNOT_SETUP_FIRE_POSITION) {
            return;
        }
        if self.rotating(e) {
            self.clear_look(e);
        }
        let point = e
            .vcall(self.target.addr(), 0x194, &args![self.local(0x358)])
            .u32();
        self.look(e, Ptr::new(point), 1);
        self.change(e, 2);
        move_mode(e, self.p, self.mode);
        drop_request(e, request);
    }
    fn waiting(&self, e: &mut Engine) {
        let stamp = self.local(0x1b8);
        self.stamp(e, stamp);
        let seen = super::combat_procedures::timer_start_time(e, stamp);
        if super::combat_procedures::timer_start_time(e, self.p.byte_add(0x3c)) < seen {
            self.change(e, 4);
            self.style_timer(e, 0x4c);
            typed_call!(
                forms::FAMILY,
                0x0091_0b10,
                forms::entry_conditions::tes_weight_form_initialize_data_component(
                    e,
                    self.p.byte_add(0x64)
                )
            );
        } else if self.expired(e, 0x44) {
            self.lose_cover(e, 0, TEXT_WAITED_WITHOUT_FIRING);
            return;
        } else if f64::from(combat_procedures::component_time_stamp_age(
            e,
            self.p.byte_add(0x44),
        )) > e.mem.f64(0x0101_1590)
            && !self.visible(e)
            && self.group_sees(e)
        {
            self.lose_cover(e, 0, TEXT_WAITED_GROUP_HAS_LOS);
            return;
        }
        if typed_call!(
            FAMILY,
            0x008b_3c90,
            actor_pathing::stop_movement_next_update(e, self.state)
        ) != 0
        {
            if !self.running(e, 0x64) {
                self.start_two(e, 0x64);
            } else if self.expired(e, 0x64) {
                self.lose_cover(e, 1, TEXT_WAITED_BUT_BLOCKED);
            }
        }
    }
    fn hold(&self, e: &mut Engine) {
        if self.expired(e, 0x5c) {
            self.lose_cover(e, 0, TEXT_TARGET_HAS_LOS);
            return;
        }
        let timer = self.p.byte_add(0x5c);
        let elapsed = combat_procedures::component_time_stamp_age(e, timer);
        if x87_div(
            super::combat_procedures::timer_duration(e, timer),
            e.mem.f64(0x0101_db80),
        ) < f64::from(elapsed)
        {
            let target = self.local(0x33c);
            let actor = self.local(0x330);
            let pos = position(e, self.target);
            copy_point(e, pos.addr(), target.addr());
            let pos = position(e, self.actor);
            copy_point(e, pos.addr(), actor.addr());
            if distance_squared(e, actor, target, self.local(0x348)) < e.mem.f64(0x0109_1138) {
                self.lose_cover(e, 0, TEXT_TARGET_HAS_LOS);
            }
        }
    }
}

// Typed from 009d25b0
pub fn update(e: &mut Engine, p: Ptr) {
    let state = state_of(e, p);
    let cover = location(e, p);
    if !typed_call!(
        FAMILY,
        0x009a_0600,
        methods::combat_state_is_cover_location_valid(e, state, cover.addr())
    ) {
        fail(e, p, TEXT_COVER_LOCATION_GONE);
        return;
    }
    e.with_stack(0x3a0, |e, frame| {
        let actor = Ptr::new(typed_call!(
            FAMILY,
            0x0099_6de0,
            operations::combat_procedure_get_attacker(e, p)
        ));
        let target = Ptr::new(typed_call!(
            FAMILY,
            0x0099_6e00,
            operations::combat_procedure_get_target(e, p)
        ));
        let state = state_of(e, p);
        let controller = owner(e, p);
        let group = Ptr::new(typed_call!(
            forms::FAMILY,
            0x004f_b070,
            forms::bgs_explosion::word_at_80(e, controller)
        ));
        let cover = location(e, p);
        let low = typed_call!(
            dispatch::FAMILY,
            0x009d_3370,
            dispatch::forward::combatprocedurebeincover_forward_to_member(e, cover)
        );
        let crouch = crouching(e, p);
        let mode = if low && crouch { 2 } else { 1 };
        let task = Cover {
            p,
            actor,
            target,
            state,
            group,
            frame,
            mode,
        };
        let resume = task.reassess(e);
        match task.phase(e) {
            0 => task.initialize(e),
            1 => task.behind(e),
            phase @ (2 | 5 | 6) => task.moving(e, phase),
            3 => task.waiting(e),
            4 if task.low_clip(e, 0x011c_fa34) || task.reloading(e) || task.expired(e, 0x4c) => {
                task.back(e, task.local(0x26c))
            }
            7 if resume => task.back(e, task.local(0x324)),
            7 => task.hold(e),
            _ => {}
        }
    });
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x009d_25b0, update(Ptr))]
}
const TEXT_TARGET_HAS_LOS: u32 = 0x0109_1140;
const TEXT_PATH_BUILDING_FAILED_IN_AND_ROTATE: u32 = 0x0109_1164;
const TEXT_PATHING_FAILED_IN_AND_ROTATING: u32 = 0x0109_1190;
const TEXT_PATH_BUILDING_FAILED_IN: u32 = 0x0109_11bc;
const TEXT_PATHING_FAILED_IN: u32 = 0x0109_11dc;
const TEXT_CANNOT_SETUP_BACK_TO_COVER: u32 = 0x0109_11fc;
const TEXT_WAITED_BUT_BLOCKED: u32 = 0x0109_1230;
const TEXT_WAITED_GROUP_HAS_LOS: u32 = 0x0109_1254;
const TEXT_WAITED_WITHOUT_FIRING: u32 = 0x0109_128c;
const TEXT_PATH_BUILDING_FAILED_OUT: u32 = 0x0109_12b0;
const TEXT_PATHING_FAILED_OUT: u32 = 0x0109_12d4;
const TEXT_CANNOT_SETUP_FIRE_POSITION: u32 = 0x0109_12f4;
const TEXT_CANNOT_SETUP_COVER_POSITION: u32 = 0x0109_1318;
const TEXT_COVER_LOCATION_GONE: u32 = 0x0109_133c;
