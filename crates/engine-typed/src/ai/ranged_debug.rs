//! Attack state, target and weapon arc diagnostics.
use super::{
    actor_update,
    combat_utilities::{projection, PointArg},
    methods, mobile_object_dialogue, operations, process_actions, FAMILY,
};
use crate::{cell_refs, forms, game_update, interface, pathing};
use engine_core::{
    args, entry, typed_call,
    x87::{x87_load32, x87_m32, x87_mul, x87_store32},
    AbiFn, Engine, Ptr,
};

struct Printer {
    object: u32,
    x: u32,
    y: u32,
}
impl Printer {
    fn line(&self, e: &mut Engine, text: u32) {
        e.vcall(self.object, 0x14, &args![self.x, self.y, text]);
    }
    fn point(&self, e: &mut Engine, text: u32, at: Ptr) {
        let [x, y, z] = PointArg::load(e, at.addr()).0.map(x87_load32);
        e.vcall(self.object, 0x14, &args![self.x, self.y, text, x, y, z]);
    }
    fn timer(&self, e: &mut Engine, text: u32, at: Ptr) {
        let duration = typed_call!(
            pathing::FAMILY,
            0x006b_9130,
            pathing::search::second_float(e, at.cast())
        );
        let elapsed = super::combat_procedures::component_time_stamp_age(e, at);
        e.vcall(
            self.object,
            0x14,
            &args![self.x, self.y, text, f64::from(elapsed), duration],
        );
    }
    fn running_timer(&self, e: &mut Engine, text: u32, at: Ptr) {
        if typed_call!(
            FAMILY,
            0x0097_fa50,
            process_actions::combatcontroller_get_step(e, at)
        ) {
            self.timer(e, text, at);
        }
    }
    fn arc(&self, e: &mut Engine, actor: Ptr, point: Ptr, weapon: u32) {
        let arc = typed_call!(
            FAMILY,
            0x009d_1b10,
            methods::combatprocedureattackranged_get_step(e, weapon)
        );
        if f64::from(arc).partial_cmp(&e.mem.f64(0x0101_2060)) != Some(std::cmp::Ordering::Greater)
        {
            return;
        }
        e.with_stack(16, |e, angles| {
            let target = PointArg::load(e, point.addr());
            typed_call!(
                FAMILY,
                0x009a_88e0,
                projection::get_angle_to_projected_point(e, angles, actor, target)
            );
            let heading = typed_call!(
                FAMILY,
                0x0093_6da0,
                mobile_object_dialogue::actual_heading(e, actor)
            );
            let yaw = angles.addr() + 8;
            let angle = e.mem.f32(yaw);
            let clamped = typed_call!(
                forms::FAMILY,
                0x004b_1480,
                forms::inventory_updates::clamp_angle(e, angle)
            );
            e.mem.set_f32(yaw, clamped);
            let direction = angles.byte_add(12);
            e.mem.set_f32(direction.addr(), 0.);
            let difference = typed_call!(
                forms::FAMILY,
                0x004b_15e0,
                forms::component_queries::globalfunc_get_half_turn(e, heading, clamped, direction)
            );
            let off = typed_call!(
                pathing::FAMILY,
                0x0040_8840,
                pathing::point::abs(e, difference)
            );
            let mut arc = typed_call!(
                FAMILY,
                0x009d_1b10,
                methods::combatprocedureattackranged_get_step(e, weapon)
            )
            .to_bits();
            let format = if typed_call!(FAMILY, 0x008b_3bd0, actor_update::is_pathing(e, actor)) {
                TEXT_ARC_MOVING
            } else {
                let multiplier = typed_call!(
                    game_update::FAMILY,
                    0x0040_3e20,
                    game_update::readers::setting_float(e, 0x011c_fb84u32)
                );
                arc = x87_store32(x87_mul(x87_load32(arc), x87_m32(e.mem.u32(multiplier))));
                TEXT_ARC_STATIONARY
            };
            let off = x87_load32(off.to_bits());
            let degrees = x87_mul(engine_core::x87::x87_add(off, off), e.mem.f64(0x0102_f248));
            e.vcall(
                self.object,
                0x14,
                &args![self.x, self.y, format, degrees, x87_load32(arc)],
            );
        });
    }
}

// Typed from 009d1e80
pub fn display(e: &mut Engine, p: Ptr, object: u32, x: u32, y: u32) {
    let printer = Printer { object, x, y };
    let actor = typed_call!(
        FAMILY,
        0x0099_6de0,
        operations::combat_procedure_get_attacker(e, p)
    );
    let point = p.byte_add(0x14);
    let state = e.mem.u32(p.addr() + 0x10);
    match state {
        0 => printer.line(e, TEXT_IDLE),
        1 | 3 => {
            if state == 1 {
                printer.line(e, TEXT_FIRING);
                printer.running_timer(e, TEXT_FIRING_TIMER, p.byte_add(0x28));
                if typed_call!(
                    FAMILY,
                    0x0099_6e00,
                    operations::combat_procedure_get_target(e, p)
                ) != 0
                {
                    printer.point(e, TEXT_TARGET_LOCATION, point);
                }
            } else {
                printer.line(e, TEXT_SUPPRESSIVE_FIRE);
                printer.point(e, TEXT_SUPPRESSION_LOCATION, point);
                printer.timer(e, TEXT_SUPPRESSIVE_FIRE_TIMER, p.byte_add(0x40));
            }
            let delay = p.byte_add(0x38);
            if !typed_call!(
                FAMILY,
                0x008d_7f80,
                process_actions::highprocess_test_clock(e, delay)
            ) {
                printer.timer(e, TEXT_FIRING_DELAY_TIMER, delay);
            }
        }
        2 => {
            printer.line(e, TEXT_COOLDOWN);
            printer.timer(e, TEXT_COOLDOWN_TIMER, p.byte_add(0x30));
        }
        _ => {}
    }
    printer.running_timer(e, TEXT_EXPLOSIVE_BLOCKED_TIMER, p.byte_add(0x20));
    let controller = e.mem.u32(p.addr() + 4);
    let weapon = typed_call!(
        interface::FAMILY,
        0x0070_31c0,
        interface::interface_cpp::fn_007031c0(e, controller)
    );
    if typed_call!(
        cell_refs::FAMILY,
        0x0043_9090,
        cell_refs::operations::multi_bound_marker_data_differs(e, point, Ptr::new(0x011f_426c))
    ) && weapon != 0
    {
        printer.arc(e, Ptr::new(actor), point, weapon);
    }
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x009d_1e80, display(Ptr, u32, u32, u32))]
}
const TEXT_EXPLOSIVE_BLOCKED_TIMER: u32 = 0x0109_0a38;
const TEXT_ARC_MOVING: u32 = 0x0109_0f44;
const TEXT_ARC_STATIONARY: u32 = 0x0109_0f78;
const TEXT_SUPPRESSIVE_FIRE_TIMER: u32 = 0x0109_0fb0;
const TEXT_SUPPRESSION_LOCATION: u32 = 0x0109_0fd4;
const TEXT_SUPPRESSIVE_FIRE: u32 = 0x0109_1000;
const TEXT_COOLDOWN_TIMER: u32 = 0x0109_1014;
const TEXT_COOLDOWN: u32 = 0x0109_1030;
const TEXT_FIRING_DELAY_TIMER: u32 = 0x0109_103c;
const TEXT_TARGET_LOCATION: u32 = 0x0109_105c;
const TEXT_FIRING_TIMER: u32 = 0x0109_1084;
const TEXT_FIRING: u32 = 0x0109_10a0;
const TEXT_IDLE: u32 = 0x0101_c42c;
