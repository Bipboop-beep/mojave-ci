//! CombatProcedureEngageTarget diagnostics.
use super::{combat_behavior, operations, process_actions, FAMILY};
use crate::{cell_refs, pathing};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

// Typed from 009d5410
pub fn display(e: &mut Engine, p: Ptr, printer: u32, x: u32, y: u32) {
    let target = typed_call!(
        FAMILY,
        0x0099_6e00,
        operations::combat_procedure_get_target(e, p)
    );
    let line = |e: &mut Engine, text: u32| {
        e.vcall(printer, 0x14, &args![x, y, text]);
    };
    let timer = |e: &mut Engine, text: u32, at: Ptr| {
        let duration = typed_call!(
            pathing::FAMILY,
            0x006b_9130,
            pathing::search::second_float(e, at.cast())
        );
        let since = f64::from(super::combat_procedures::component_time_stamp_age(e, at));
        e.vcall(printer, 0x14, &args![x, y, text, since, duration]);
    };
    e.with_stack(0x20, |e, locations| {
        let state = e.mem.u32(p.addr() + 0x10);
        match state {
            0 => line(e, TEXT_INITIALIZING),
            1 | 2 => {
                let (text, format) = if state == 1 {
                    (TEXT_HOLDING, TEXT_HOLDING_TIMER)
                } else {
                    (TEXT_CROUCHING, TEXT_CROUCHING_TIMER)
                };
                line(e, text);
                timer(e, format, p.byte_add(0x20));
            }
            3 | 4 => {
                let (text, location) = if state == 3 {
                    (TEXT_MOVING_OPTIMAL_CLOSE, locations.byte_add(0x10))
                } else {
                    (TEXT_MOVING_OPTIMAL_FAR, locations)
                };
                line(e, text);
                let high = engine_core::x87::x87_load32(e.mem.u32(p.addr() + 0x18));
                let low = engine_core::x87::x87_load32(e.mem.u32(p.addr() + 0x14));
                e.vcall(printer, 0x14, &args![x, y, TEXT_RANGE, low, high]);
                if target != 0 {
                    typed_call!(
                        cell_refs::FAMILY,
                        0x0057_5650,
                        cell_refs::operations::tes_object_refr_get_world_location(
                            e,
                            Ptr::new(target),
                            location
                        )
                    );
                    let limit = e.mem.f64(0x0102_31d8);
                    let moved = f64::from(engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x00527a80,
                        crate::forms::forms_016::bgs_world_location_get_distance(
                            e,
                            crate::word_as(location),
                            crate::word_as(p.byte_add(0x50))
                        )
                    ));
                    e.vcall(
                        printer,
                        0x14,
                        &args![x, y, TEXT_TARGET_MOVEMENT, moved, limit],
                    );
                }
            }
            5 => line(e, TEXT_APPROACHING_TARGET),
            6 => line(e, TEXT_DODGING_FORWARD_BACKWARD),
            7 => {
                line(e, TEXT_DODGING_LEFT_RIGHT);
                let at = p.byte_add(0x28);
                if e.mem.u8(p.addr() + 0x30) != 0
                    && typed_call!(
                        FAMILY,
                        0x0097_fa50,
                        process_actions::combatcontroller_get_step(e, at)
                    )
                {
                    timer(e, TEXT_LOST_LOS_TIMER, at);
                }
            }
            8 => line(e, TEXT_MOVING_TO_TARGET),
            _ => {}
        }
    });
    let stamp = p.byte_add(0x60);
    if f64::from(super::combat_procedures::component_time_stamp_age(e, stamp))
        < e.mem.f64(0x0102_0998)
    {
        let format = match e.mem.i8(p.addr() + 0x33) {
            -1 => TEXT_OPTIMAL_MOVEMENT_FAILED,
            -2 => TEXT_OPTIMAL_LOS_FAILED,
            _ => TEXT_OPTIMAL_BUILD_FAILED,
        };
        let limit = e.mem.f64(0x0102_0998);
        let value = typed_call!(
            FAMILY,
            0x0097_fa90,
            combat_behavior::combatcontroller_query_elapsed_limit(e, stamp)
        );
        e.vcall(printer, 0x14, &args![x, y, format, f64::from(value), limit]);
    }
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x009d_5410, display(Ptr, u32, u32, u32))]
}
const TEXT_INITIALIZING: u32 = 0x0109_0b68;
const TEXT_OPTIMAL_BUILD_FAILED: u32 = 0x0109_1760;
const TEXT_OPTIMAL_LOS_FAILED: u32 = 0x0109_1794;
const TEXT_OPTIMAL_MOVEMENT_FAILED: u32 = 0x0109_17cc;
const TEXT_LOST_LOS_TIMER: u32 = 0x0109_1808;
const TEXT_DODGING_LEFT_RIGHT: u32 = 0x0109_1834;
const TEXT_DODGING_FORWARD_BACKWARD: u32 = 0x0109_1848;
const TEXT_MOVING_TO_TARGET: u32 = 0x0109_1864;
const TEXT_APPROACHING_TARGET: u32 = 0x0109_1878;
const TEXT_MOVING_OPTIMAL_FAR: u32 = 0x0109_188c;
const TEXT_TARGET_MOVEMENT: u32 = 0x0109_18a0;
const TEXT_RANGE: u32 = 0x0109_18c4;
const TEXT_MOVING_OPTIMAL_CLOSE: u32 = 0x0109_18d8;
const TEXT_CROUCHING_TIMER: u32 = 0x0109_18f0;
const TEXT_CROUCHING: u32 = 0x0109_1910;
const TEXT_HOLDING_TIMER: u32 = 0x0109_191c;
const TEXT_HOLDING: u32 = 0x0109_1938;
