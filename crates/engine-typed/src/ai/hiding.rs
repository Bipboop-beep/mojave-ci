//! Hide from a target, travelling to cover first when needed.
use super::combat_procedures::{combat_state, controller, fail, move_mode};
use super::{
    actor_pathing, combat_decisions,
    combat_utilities::{copy_point, projection, sectors},
    components, fields, lifecycle, methods, operations, FAMILY,
};
use crate::{ai_queries, cell_refs, facegen, game_update, interface, magic, pathing};
use engine_core::{
    args, entry, typed_call,
    x87::{x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32},
    AbiFn, Engine, Ptr,
};

struct Hiding {
    p: Ptr,
    actor: Ptr,
    target: Ptr,
    state: Ptr,
    frame: Ptr,
}
fn location(e: &mut Engine, who: Ptr, out: Ptr) -> Ptr {
    typed_call!(
        cell_refs::FAMILY,
        0x0057_5650,
        cell_refs::operations::tes_object_refr_get_world_location(e, who, out)
    )
}
fn target_limit(e: &mut Engine) -> u32 {
    typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, 0x011c_fde4u32)
    )
}
impl Hiding {
    fn finish(&self, e: &mut Engine) {
        typed_call!(
            FAMILY,
            0x009c_aae0,
            fields::combatprocedureactivateobject_write_u32_at_8(e, self.p)
        );
    }
    fn give_up(&self, e: &mut Engine) {
        let state = combat_state(e, self.p);
        typed_call!(
            FAMILY,
            0x009a_03d0,
            combat_decisions::combat_state_clear_cover_location(e, state.cast(), 1u8)
        );
        typed_call!(
            facegen::FAMILY,
            0x0097_ce70,
            facegen::ninode::set_apply_rot_to_parent(e, self.state, 0u8)
        );
        self.finish(e);
    }
    fn hide(&self, e: &mut Engine, look: bool) {
        let seconds = x87_quiet_bits(e.mem.u32(self.p.addr() + 0x14));
        components::component_timer_start(e, self.p.addr() + 0x18, seconds);
        if look {
            typed_call!(
                FAMILY,
                0x0099_6e60,
                operations::combat_procedure_set_look_at_target(
                    e,
                    self.p,
                    self.p.byte_add(0x2c),
                    3u8
                )
            );
        }
        move_mode(e, self.p, 2);
        e.mem.set_u32(self.p.addr() + 16, 2);
    }
    fn plan(&self, e: &mut Engine) {
        let slot = self.p.addr() + 0x38;
        let cover = e.mem.u32(slot);
        let valid = typed_call!(
            FAMILY,
            0x009a_0600,
            methods::combat_state_is_cover_location_valid(e, self.state, cover)
        );
        let hide = self.p.byte_add(0x20);
        let look = self.p.byte_add(0x2c);
        if valid {
            let cover = e.mem.u32(slot);
            e.mem.set_u8(cover + 0x74, 1);
            let owner = controller(e, self.p);
            typed_call!(
                FAMILY,
                0x009a_9370,
                sectors::combat_utilities_calculate_cover_positions(
                    e,
                    owner,
                    Ptr::new(cover),
                    hide,
                    look
                )
            );
            let who = if self.target.is_null() {
                self.actor
            } else {
                self.target
            };
            let offset = typed_call!(
                FAMILY,
                0x009a_8460,
                projection::get_target_firing_z_offset(e, who, 2u32, false)
            );
            let height = x87_add(f64::from(offset), x87_m32(e.mem.u32(look.addr() + 8)));
            e.mem.set_u32(look.addr() + 8, x87_store32(height));
        } else {
            let pos = e.vcall(self.actor.addr(), 0x1f4, &[]).u32();
            copy_point(e, pos, hide.addr());
            if !self.target.is_null() {
                let from = typed_call!(
                    FAMILY,
                    0x009a_8600,
                    projection::get_target_firing_location(
                        e,
                        self.frame.byte_add(0x2c),
                        self.target,
                        2u32
                    )
                );
                copy_point(e, from.addr(), look.addr());
            }
        }
        let delta = self.frame.byte_add(0x118);
        let pos = e.vcall(self.actor.addr(), 0x1f4, &[]).u32();
        typed_call!(
            pathing::FAMILY,
            0x0043_9ef0,
            pathing::point::subtract(e, Ptr::new(pos), delta.cast(), hide.cast())
        );
        if valid
            && f64::from(typed_call!(
                pathing::FAMILY,
                0x004a_7290,
                pathing::point::length_squared(e, delta.cast())
            )) > e.mem.f64(0x0109_1b28)
        {
            self.travel(e, hide);
        } else {
            self.hide(e, !self.target.is_null());
        }
    }
    fn travel(&self, e: &mut Engine, hide: Ptr) {
        move_mode(e, self.p, 3);
        let request = self.frame.byte_add(0x64);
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
                hide.addr(),
                cell,
                world,
                0f32,
                0u32
            )
        );
        let heading = f32::from_bits(x87_store32(
            e.vcall(self.actor.addr(), 0x2bc, &args![0u32]).f64(),
        ));
        typed_call!(
            pathing::FAMILY,
            0x006e_2bb0,
            pathing::requests::set_initial_heading(e, request, heading)
        );
        if typed_call!(
            FAMILY,
            0x008b_3630,
            actor_pathing::set_pathfinding_goal(e, self.actor, request.addr())
        ) {
            e.mem.set_u32(self.p.addr() + 16, 1);
        } else {
            fail(e, self.p, 0x0109_1b00);
        }
        typed_call!(
            pathing::FAMILY,
            0x006e_2620,
            pathing::requests::request_dtor(e, request)
        );
    }
    fn moving(&self, e: &mut Engine) {
        move_mode(e, self.p, 3);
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
            fail(e, self.p, if valid { 0x0109_1ad0 } else { 0x0109_1aa8 });
        } else if typed_call!(
            FAMILY,
            0x008b_3bb0,
            actor_pathing::is_pathing_complete(e, self.actor)
        ) != 0
        {
            self.hide(e, true);
        }
    }
    fn waiting(&self, e: &mut Engine) {
        let timer = self.p.byte_add(0x18);
        if components::component_timer_expired(e, timer.addr()) {
            if e.mem.u8(self.p.addr() + 0x3d) != 0 {
                typed_call!(
                    FAMILY,
                    0x009a_03d0,
                    combat_decisions::combat_state_clear_cover_location(e, self.state.cast(), 0u8)
                );
            }
            self.finish(e);
            return;
        }
        let start = super::combat_procedures::timer_start_time(e, timer);
        let settled = x87_load32(x87_store32(x87_add(start, e.mem.f64(0x0101_2070))));
        let now = typed_call!(
            cell_refs::FAMILY,
            0x0043_5dd0,
            cell_refs::fields::extradataobjects_read_hit_clock(e)
        );
        if settled.partial_cmp(&f64::from(now)) != Some(std::cmp::Ordering::Less) {
            return;
        }
        let record = typed_call!(
            interface::FAMILY,
            0x0070_58c0,
            interface::interface_cpp::fn_007058c0(e, self.state.addr())
        );
        if record != 0 && e.mem.u8(record) == 1 {
            let here = location(e, self.actor, self.frame.byte_add(0x1c));
            let distance = f64::from(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x00527a40,
                crate::forms::forms_016::bgs_world_location_get_distance_squared(
                    e,
                    crate::word_as(record + 8),
                    crate::word_as(here)
                )
            ));
            if distance < e.mem.f64(0x0101_7a10) {
                return;
            }
        }
        if typed_call!(
            FAMILY,
            0x0097_fb20,
            fields::combatcontroller_read_u8_at_71(e, self.state)
        ) != 0
        {
            if e.mem.u8(self.p.addr() + 0x3c) == 0 {
                self.give_up(e);
                return;
            }
            if !self.target.is_null() {
                let from = self.frame.byte_add(0x38);
                let to = self.frame.byte_add(0x48);
                location(e, self.actor, from);
                location(e, self.target, to);
                let distance = f64::from(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x00527a40,
                    crate::forms::forms_016::bgs_world_location_get_distance_squared(
                        e,
                        crate::word_as(from),
                        crate::word_as(to)
                    )
                ));
                let a = target_limit(e);
                let b = target_limit(e);
                if x87_mul(x87_load32(e.mem.u32(a)), x87_m32(e.mem.u32(b))) > distance {
                    self.give_up(e);
                    return;
                }
            }
        }
        let stamp = typed_call!(
            FAMILY,
            0x009d_6730,
            lifecycle::combatprocedurehidefromtarget_get_field_a0(
                e,
                self.state.addr(),
                self.frame.addr() + 0x18
            )
        );
        if settled < super::combat_procedures::timer_start_time(e, Ptr::new(stamp)) {
            self.give_up(e);
        }
    }
}

// Typed from 009d6140
pub fn update(e: &mut Engine, p: Ptr) {
    e.with_stack(0x140, |e, frame| {
        let owner = controller(e, p);
        let actor = Ptr::new(typed_call!(
            FAMILY,
            0x0097_ae90,
            fields::combatactions_read_u32_at_bc(e, owner)
        ));
        let owner = controller(e, p);
        let target = Ptr::new(typed_call!(
            magic::FAMILY,
            0x0040_30b0,
            magic::alchemy_item::addiction_item(e, owner.cast())
        ));
        let state = combat_state(e, p);
        let task = Hiding {
            p,
            actor,
            target,
            state,
            frame,
        };
        match e.mem.u32(p.addr() + 16) {
            0 => task.plan(e),
            1 => task.moving(e),
            2 => task.waiting(e),
            _ => {}
        }
    });
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x009d_6140, update(Ptr))]
}
