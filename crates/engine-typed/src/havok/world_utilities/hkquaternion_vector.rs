use crate::havok::box_contacts::hkpboxboxagent_collection::rounded;
use crate::havok::collision_builders::hkpbuildjacobianfromatoms_link::m64 as double_at;
use crate::havok::constraint_tools::hkpcontactpointviewer_link::x87_constant as quiet_float_at;
use crate::havok::mesh_pools::add_ps;
use crate::havok::mesh_pools::mul_ps;
use crate::havok::strings_and_transforms::hkswepttransform_vector::load_vec;
use crate::havok::strings_and_transforms::hkswepttransform_vector::refined_rsqrt;
use crate::havok::strings_and_transforms::hkswepttransform_vector::store_vec;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::x87_step;

const DOUBLE_ONE: u32 = 0x0101_2070;

const IS_OK_LENGTH_TOLERANCE: u32 = 0x0101_7d00;

fn sum_four(x: Vec4) -> f32 {
    (x[3] + x[1]) + (x[2] + x[0])
}

type Vec4 = [f32; 4];

const FLOAT_MINUS_ONE: u32 = 0x0101_2054;

const SLERP_THRESHOLD: u32 = 0x010c_8758;

fn normalized(e: &Engine, v: Vec4) -> Vec4 {
    let scale = refined_rsqrt(e, sum_four(mul_ps(v, v)));
    mul_ps([scale; 4], v)
}

// Typed from 00cb24c0
pub fn accepts_unit_quaternions_only(e: &mut Engine, this: Ptr, result: Ptr) -> Ptr {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_f500, crate::havok::operations::hkvector4_query_argument_2(e, crate::word_as(this), crate::word_as(result)); words this, result);
    let lanes = load_vec(e, this.addr());
    let length_squared = sum_four(mul_ps(lanes, lanes));
    let difference = store_float(rounded(
        x87_load32(length_squared.to_bits()) - double_at(e, DOUBLE_ONE),
    ));
    // `FABS` on the reloaded float, stored back as a float.
    let magnitude = f32::from_bits(x87_quiet_bits(difference) & 0x7fff_ffff);
    let within = magnitude < e.mem.f32(IS_OK_LENGTH_TOLERANCE);
    let ok = e.mem.u8(result.addr()) != 0 && within;
    e.mem.set_u8(result.addr(), u8::from(ok));
    result
}

// Typed from 00cb2850
pub fn hk_quaternion_set_slerp(e: &mut Engine, this: Ptr, from: Ptr, to: Ptr, t: f32) {
    let t_bits = t.to_bits();
    let q1 = load_vec(e, from.addr());
    let q2 = load_vec(e, to.addr());
    let dot = sum_four(mul_ps(q2, q1));
    let mut work = x87_quiet_bits(dot.to_bits());
    let mut sign = 1.0f32.to_bits();
    if dot < 0.0 {
        work = x87_quiet_bits(dot.to_bits()) ^ 0x8000_0000;
        sign = quiet_float_at(e, FLOAT_MINUS_ONE);
    }
    let blended = if f64::from(f32::from_bits(work)) < double_at(e, SLERP_THRESHOLD) {
        let theta = store_float(f64::from(typed_call!(
            FAMILY,
            0x00c7_4a70,
            crate::havok::maths::acos(e, f32::from_bits(x87_quiet_bits(work)))
        )));
        let work_value = x87_load32(work);
        let sin_squared = store_float(rounded(
            1.0 - rounded((x87_step(work_value) * work_value).value()),
        ));
        let sine = store_float(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6040, crate::crt::math::ci_sqrt(e, x87_load32(sin_squared)); registers x87_load32(sin_squared)).f64());
        let inverse = store_float(rounded((x87_step(1.0) / x87_load32(sine)).value()));
        let scaled = store_float(rounded(
            (x87_step(x87_load32(theta)) * x87_m32(t_bits)).value(),
        ));
        let rest = store_float(rounded(
            (x87_step(x87_load32(theta)) - x87_m32(scaled)).value(),
        ));
        let sine_rest = store_float(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_a0a0, crate::crt::trig::ci_sin(e, x87_load32(rest)); registers x87_load32(rest)).f64());
        let first = store_float(rounded(
            (x87_step(x87_load32(sine_rest)) * x87_m32(inverse)).value(),
        ));
        let sine_scaled = store_float(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_a0a0, crate::crt::trig::ci_sin(e, x87_load32(scaled)); registers x87_load32(scaled)).f64());
        let second_unsigned = store_float(rounded(
            (x87_step(x87_load32(sine_scaled)) * x87_m32(inverse)).value(),
        ));
        let second = store_float(rounded(
            (x87_step(x87_load32(second_unsigned)) * x87_m32(sign)).value(),
        ));
        add_ps(
            mul_ps([f32::from_bits(second); 4], q2),
            mul_ps([f32::from_bits(first); 4], q1),
        )
    } else {
        let one_minus_t = store_float(rounded((x87_step(1.0) - x87_load32(t_bits)).value()));
        let signed_t = store_float(rounded(
            (x87_step(x87_load32(t_bits)) * x87_m32(sign)).value(),
        ));
        add_ps(
            mul_ps([f32::from_bits(signed_t); 4], q2),
            mul_ps([f32::from_bits(one_minus_t); 4], q1),
        )
    };
    let result = normalized(e, blended);
    store_vec(e, this.addr(), result);
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
