use crate::havok::box_contacts::hkpboxboxagent_collection::rounded;
use crate::havok::constraint_tools::hkpconstraintutils_link::lane_sum;
use crate::havok::data_objects::lanes_op;
use crate::havok::data_objects::load_lanes;
use engine_core::prelude::*;
const FACTOR_HALF: u32 = 0x0101_1588;

const FACTOR_PAIR_TWO: u32 = 0x0101_ff98;

const FACTOR_THREE_INNER: u32 = 0x010e_a5c0;

const FACTOR_THREE_OUTER: u32 = 0x0109_9ee0;

const SPLIT_LANE_FILL: u32 = 0x0101_1d78;

fn add_lanes(a: f32, b: f32) -> f32 {
    a + b
}

fn floor(e: &mut Engine, value: f32) -> f32 {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_fd80, crate::havok::matrix_and_memory_ops::hkmathtypes_streaming::hk_math_hk_floor(e,crate::word_as(value)); registers value).f32()
}

fn floor_to_int_argument(value: f64) -> u32 {
    crate::native::to_float(value).to_bits()
}

fn mul(a: f32, b: f32) -> f32 {
    a * b
}

// Typed from 00e07880
pub fn hkp_mopp_default_assembler_find_planes(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    info: Ptr,
    second_out: Ptr,
    first_out: Ptr,
) {
    let (this, node, info) = (this.addr(), node.addr(), info.addr());
    let extents = e.mem.u32(node + 0x60);
    let mut nonzero = 0u32;
    let mut negative = 0i32;
    let mut last = 0u32;
    for lane in 0..3u32 {
        let value = f64::from(x87_quiet(e.mem.f32(extents + 4 * lane)));
        if value == 0.0 {
            continue;
        }
        nonzero += 1;
        last = lane;
        if value < 0.0 {
            negative += 1;
        }
    }
    let first_bound = f64::from(x87_quiet(e.mem.f32(node + 0x64)));
    let second_bound = f64::from(x87_quiet(e.mem.f32(node + 0x68)));
    if nonzero == 1 {
        let scale = f64::from(x87_quiet(e.mem.f32(this + 0x3c)));
        let origin = f64::from(e.mem.f32(this + 0x30 + 4 * last));
        let product = crate::native::to_float(rounded(rounded(first_bound - origin) * scale));
        let floored = floor(e, product);
        let first = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_fef0, crate::havok::matrix_and_memory_ops::hkmathtypes_computation::hk_math_hk_float_to_int(e,crate::word_as(floored)); registers floored).i32();
        let scale = f64::from(x87_quiet(e.mem.f32(this + 0x3c)));
        let product = crate::native::to_float(rounded(rounded(second_bound - origin) * scale));
        let floored = floor(e, product);
        let second = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_fef0, crate::havok::matrix_and_memory_ops::hkmathtypes_computation::hk_math_hk_float_to_int(e,crate::word_as(floored)); registers floored).i32();
        let base = e.mem.i32(info + 0x28 + 4 * last);
        let shift = e.mem.u32(info + 0x24);
        let high = second
            .wrapping_sub(base)
            .wrapping_shr(shift)
            .wrapping_add(1);
        let low = first.wrapping_sub(base).wrapping_shr(shift);
        e.mem.set_i32(first_out.addr(), low.clamp(0, 0xff));
        e.mem.set_i32(second_out.addr(), high.clamp(0, 0xff));
        return;
    }
    let scale = f64::from(x87_quiet(e.mem.f32(this + 0x3c)));
    let inverse = crate::native::to_float(rounded(1.0 / scale));
    let fill = e.mem.u32(SPLIT_LANE_FILL);
    let origin = load_lanes(e, this + 0x30);
    let base = [
        (e.mem.i32(info + 0x28) as f32).to_bits(),
        (e.mem.i32(info + 0x2c) as f32).to_bits(),
        (e.mem.i32(info + 0x30) as f32).to_bits(),
        fill,
    ];
    let shift = e.mem.u32(info + 0x24);
    let extent_lanes = load_lanes(e, extents);
    let scaled = lanes_op(base, [inverse.to_bits(); 4], mul);
    let moved = lanes_op(scaled, origin, add_lanes);
    let products = lanes_op(moved, extent_lanes, mul);
    let sum = f64::from(x87_quiet(f32::from_bits(lane_sum(products))));
    let power = f64::from(1i32.wrapping_shl(shift) as f32);
    let first_scaled = rounded(rounded(rounded(first_bound - sum) * scale) / power);
    let second_scaled = rounded(rounded(rounded(second_bound - sum) * scale) / power);
    let (outer, inner) = match nonzero {
        2 => (e.mem.f64(FACTOR_HALF), e.mem.f64(FACTOR_PAIR_TWO)),
        3 => (e.mem.f64(FACTOR_THREE_OUTER), e.mem.f64(FACTOR_THREE_INNER)),
        _ => (1.0, 1.0),
    };
    let mut first_value = rounded(first_scaled * inner);
    let mut second_value = rounded(second_scaled * inner);
    if negative != 0 {
        let offset = f64::from(negative.wrapping_mul(0xff));
        first_value = rounded(first_value + offset);
        second_value = rounded(second_value + offset);
    }
    let low_argument = floor_to_int_argument(rounded(first_value * outer));
    let low = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_fe20, crate::havok::matrix_and_memory_ops::hkmathtypes_computation::hk_math_hk_floor_to_int(e,crate::word_as(f32::from_bits(low_argument))); registers f32::from_bits(low_argument))
        .i32();
    let high_argument = floor_to_int_argument(rounded(outer * second_value));
    let high = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_fe20, crate::havok::matrix_and_memory_ops::hkmathtypes_computation::hk_math_hk_floor_to_int(e,crate::word_as(f32::from_bits(high_argument))); registers f32::from_bits(high_argument))
        .i32()
        .wrapping_add(1);
    e.mem.set_i32(first_out.addr(), low.clamp(0, 0xff));
    e.mem.set_i32(second_out.addr(), high.clamp(0, 0xff));
}
