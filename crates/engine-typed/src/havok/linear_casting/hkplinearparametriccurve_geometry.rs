use super::hkplinearparametriccurve_computation::count;
use super::hkplinearparametriccurve_computation::load;
use super::hkplinearparametriccurve_computation::store;
use super::HkpLinearParametricCurve;
use crate::havok::capsule_shape::inverse_length;
use crate::havok::sdk::add4 as add_lanes;
use crate::havok::sdk::mul4 as mul;
use crate::havok::sdk::sub4 as sub;
use engine_core::prelude::*;
const HALF_DOUBLE: u32 = 0x0101_1588;

fn blend_tangent(e: &mut Engine, result: Ptr, d: Lanes, weight: f32) {
    let inverse = inverse_length(e, sum_xyz(mul(d, d)));
    let ones = load(e, ONES);
    let unit = mul(splat(inverse), d);
    let current = load(e, result.addr());
    let blended = add_lanes(
        mul(unit, splat(weight)),
        mul(sub(ones, splat(weight)), current),
    );
    let inverse = inverse_length(e, sum_xyz(mul(blended, blended)));
    store(e, result.addr(), mul(splat(inverse), blended));
}

pub(super) fn float_to_int(e: &mut Engine, value: f32) -> i32 {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_fef0, crate::havok::matrix_and_memory_ops::hkmathtypes_computation::hk_math_hk_float_to_int(e,crate::word_as(x87_quiet(value))); registers x87_quiet(value)).i32()
}

pub(super) fn point(e: &Engine, this: Ptr<HkpLinearParametricCurve>, index: i32) -> Lanes {
    load(e, point_address(e, this, index))
}

fn splat(value: f32) -> Lanes {
    [value; 4]
}

fn sum_xyz(v: Lanes) -> f32 {
    v[2] + (v[1] + v[0])
}

type Lanes = [f32; 4];

const ONES: u32 = 0x010e_c7f0;

pub(super) fn point_address(e: &Engine, this: Ptr<HkpLinearParametricCurve>, index: i32) -> u32 {
    e.mem
        .u32(this.addr() + 0x20)
        .wrapping_add((index as u32).wrapping_shl(4))
}

// Typed from 00e478d0
pub fn hkp_linear_parametric_curve_get_tangent(
    e: &mut Engine,
    this: Ptr<HkpLinearParametricCurve>,
    parameter: f32,
    result: Ptr,
) {
    let width = x87_load32(e.mem.u32(this.addr() + 8));
    let inverse_width = x87_load32(x87_store32(x87_div(1.0, width)));
    let mut i = float_to_int(e, parameter);
    let total = count(e, this);
    let mut j = i.wrapping_add(1);
    if j < total {
        if i < 0 {
            i = 0;
            j = 1;
        }
    } else {
        j = total.wrapping_sub(1);
        i = j.wrapping_sub(1);
    }
    let param = x87_load32(parameter.to_bits());
    let fraction = x87_load32(x87_store32(x87_sub(param, i as f64)));
    let d = sub(point(e, this, j), point(e, this, i));
    let inverse = inverse_length(e, sum_xyz(mul(d, d)));
    store(e, result.addr(), mul(splat(inverse), d));
    let half: f64 = e.global(HALF_DOUBLE);
    if width > fraction && i > 0 {
        let distance = x87_sub(width, fraction);
        let weight = f32::from_bits(x87_store32(x87_mul(x87_mul(distance, half), inverse_width)));
        j = j.wrapping_sub(1);
        i = i.wrapping_sub(1);
        let d = sub(point(e, this, j), point(e, this, i));
        blend_tangent(e, result, d, weight);
    }
    let behind = x87_load32(x87_store32(x87_sub(j as f64, param)));
    if behind < width && !(j >= count(e, this).wrapping_sub(1)) {
        let distance = x87_sub(width, behind);
        let weight = f32::from_bits(x87_store32(x87_mul(x87_mul(distance, half), inverse_width)));
        let d = sub(
            point(e, this, j.wrapping_add(1)),
            point(e, this, i.wrapping_add(1)),
        );
        blend_tangent(e, result, d, weight);
    }
}
