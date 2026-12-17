use super::hkpconstraintchainutil_conversion::report;
use super::hkpconstraintutils_dispatch::store_lanes;
use super::hkpconstraintutils_link::lane_sum;
use crate::havok::box_contacts::hkpboxboxagent_collection::rounded;
use crate::havok::data_objects::lanes_op;
use crate::havok::data_objects::load_lanes;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const PIVOT_TOLERANCE: u32 = 0x0109_59f4;

const VECTOR_ONES: u32 = 0x010e_c7f0;

fn add_lanes(a: f32, b: f32) -> f32 {
    a + b
}

fn mul(a: f32, b: f32) -> f32 {
    a * b
}

fn sub(a: f32, b: f32) -> f32 {
    a - b
}

const REPORT_FILE: u32 = 0x010e_ca10;

// Typed from 00e5af80
pub fn check_and_fix_constraint(
    e: &mut Engine,
    out: Ptr,
    constraint: Ptr,
    max_distance: u32,
    blend: u32,
) -> Ptr {
    e.with_stack(0x60, |e, frame| {
        let pivot_a = frame.addr() + 0x20;
        let pivot_b = frame.addr() + 0x30;
        let world_b = frame.addr() + 0x40;
        let world_a = frame.addr() + 0x50;
        let new_position = frame.addr() + 0x10;
        if typed_call!(
            FAMILY,
            0x00e5_ad40,
            crate::havok::constraint_tools::hkpconstraintutils_dispatch::get_constraint_pivots(
                e,
                constraint,
                Ptr::new(pivot_a),
                Ptr::new(pivot_b)
            )
        ) != 0
        {
            e.mem.set_u8(out.addr(), 0);
            return;
        }
        let tolerance = x87_load32(e.mem.u32(PIVOT_TOLERANCE));
        let squares = lanes_op(load_lanes(e, pivot_a), load_lanes(e, pivot_a), mul);
        let length = f32::from_bits(lane_sum(squares));
        if tolerance < f64::from(length) {
            report(e, 0x010e_cab0, 0xabba_5dff, REPORT_FILE, 0x11d);
        }
        let body_b = e.mem.u32(constraint.addr() + 0x18);
        let body_a = e.mem.u32(constraint.addr() + 0x14);
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(world_b),
                Ptr::new(body_b + 0xf0),
                Ptr::new(pivot_b)
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(world_a),
                Ptr::new(body_a + 0xf0),
                Ptr::new(pivot_a)
            )
        );
        let limit = x87_load32(max_distance);
        let apart = lanes_op(load_lanes(e, world_b), load_lanes(e, world_a), sub);
        let squares = lanes_op(apart, apart, mul);
        let distance = f64::from(f32::from_bits(lane_sum(squares)));
        if rounded(limit * limit) < distance {
            let blend = [blend; 4];
            let ones = load_lanes(e, VECTOR_ONES);
            let weighted = lanes_op(lanes_op(ones, blend, sub), load_lanes(e, world_b), mul);
            let other = lanes_op(load_lanes(e, body_b + 0x120), blend, mul);
            store_lanes(e, new_position, lanes_op(weighted, other, add_lanes));
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00ca_8800,
                crate::havok::rigid_body::rigid_body_set_position(
                    e,
                    crate::word_as(body_a),
                    crate::word_as(new_position)
                )
            );
            typed_call!(
                FAMILY,
                0x0056_16d0,
                crate::havok::keyframe::rigid_set_linear_velocity(
                    e,
                    Ptr::new(body_a),
                    Ptr::new(body_b + 0x1b0)
                )
            );
            typed_call!(
                FAMILY,
                0x0056_1800,
                crate::havok::keyframe::rigid_set_angular_velocity(
                    e,
                    Ptr::new(body_a),
                    Ptr::new(body_b + 0x1c0)
                )
            );
            e.mem.set_u8(out.addr(), 1);
        } else {
            e.mem.set_u8(out.addr(), 0);
        }
    });
    out
}
