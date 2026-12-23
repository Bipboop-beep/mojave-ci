use super::quaternion_group::{ensure_scale, float_round_trip, rounded, store_float};
use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
use engine_core::x87::x87_step;
const ACOS_LIMIT_FLOAT: u32 = 0x0101_2068;
const ACOS_OF_MINUS_ONE_FLOAT: u32 = 0x0102_b3c8;
const ANGLE_UNIT_DOUBLE: u32 = 0x0101_ff40;
const HALF_DOUBLE: u32 = 0x0101_1588;
const HALF_FLOAT: u32 = 0x0101_6248;
const POLAR_ANGLE_STEPS_DOUBLE: u32 = 0x010e_c938;
const POLAR_RADIUS_STEPS_DOUBLE: u32 = 0x010e_c940;
const THREE_FLOAT: u32 = 0x0101_7718;
const ZERO_FLOAT: u32 = 0x0101_1d78;
fn absolute_values(e: &Engine, bits: [u32; 4]) -> [u32; 4] {
    let mut result = bits;
    for (lane, value) in result.iter_mut().enumerate() {
        *value &= e
            .mem
            .u32(ABS_MASK + 4 * u32::try_from(lane).expect("index fits in a game word"));
    }
    result
}
fn fistp_truncate_low(value: f64) -> u32 {
    if value.is_nan() || value.abs() >= 9_223_372_036_854_775_808.0 {
        0
    } else {
        u32::from_le_bytes(
            engine_core::x87::fistp_chop64(value).to_le_bytes()[..4]
                .try_into()
                .unwrap(),
        )
    }
}

fn is_negative(bits: u32) -> bool {
    f32::from_bits(bits) < 0.0
}
fn read_quaternion(e: &Engine, quat: Ptr) -> [u32; 4] {
    [0, 4, 8, 12].map(|offset| e.mem.u32(quat.addr() + offset))
}
const ABS_MASK: u32 = 0x0101_7d10;
const STATIC_40: (u32, u32) = (0x0126_ef94, 0x0126_ef90);
const STEPS_2047_DOUBLE: u32 = 0x010e_c948;

fn largest_component(abs: [u32; 4]) -> usize {
    let value = |index: usize| f32::from_bits(abs[index]);
    let mut largest = 0;
    if value(0) < value(1) {
        largest = 1;
    }
    if value(largest) < value(2) {
        largest = 2;
    }
    if value(largest) < value(3) {
        largest = 3;
    }
    largest
}
fn quantize_remaining(e: &mut Engine, bits: [u32; 4], largest: usize, scale: u32) -> [i32; 3] {
    let scale_value = x87_load32(e.mem.u32(scale));
    let mut index = usize::from(largest == 0);
    let first = rounded(x87_load32(bits[index]) * scale_value);
    let first = engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e,first); registers first).i32();
    index += 1;
    index += usize::from(index == largest);
    let second = rounded(x87_load32(bits[index]) * scale_value);
    let second = engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e,second); registers second).i32();
    index += 1;
    index += usize::from(index == largest);
    let third = rounded(scale_value * x87_m32(bits[index]));
    let third = engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e,third); registers third).i32();
    [first, second, third]
}
const STATIC_48: (u32, u32) = (0x0126_ef9c, 0x0126_ef98);
const STEPS_16383_DOUBLE: u32 = 0x010e_c950;
// Typed from 00e52320
pub fn pack_32_writes_the_sign_bits_alone_when_xyz_are_zero(e: &mut Engine, quat: Ptr, out: Ptr) {
    let bits = read_quaternion(e, quat);
    let sign = |lane: usize| u32::from(is_negative(bits[lane]));
    let sign_bits = ((((((sign(3) * 2) | sign(2)) * 2) | sign(1)) * 2) | sign(0)) << 0x1c;
    e.mem.set_u32(out.addr(), 0);
    e.mem.set_u32(out.addr(), sign_bits);
    let abs_bits = absolute_values(e, bits);
    let abs = abs_bits.map(f32::from_bits);
    if abs[0] == 0.0 && abs[1] == 0.0 && abs[2] == 0.0 {
        return;
    }
    let zero = e.mem.f32(ZERO_FLOAT);
    let three = e.mem.f32(THREE_FLOAT);
    let half = e.mem.f32(HALF_FLOAT);
    let squares = abs.map(|value| value * value);
    let sum = squares[2] + (squares[1] + squares[0]);
    let estimate = rsqrt_estimate(sum);
    let refined = (half * estimate) * (three - (sum * estimate) * estimate);
    let inverse = if sum == zero { 0.0 } else { refined };
    let normalized = abs.map(|value| inverse * value);

    // The angle from z: `|z'| < limit` goes through acos, and so does a NaN (e52488..e52493).
    let z = x87_load32(normalized[2].to_bits());
    let abs_z = x87_load32(store_float(z.abs()));
    let limit = f64::from(e.mem.f32(ACOS_LIMIT_FLOAT));
    let angle = if !(abs_z)
        .partial_cmp(&(limit))
        .is_some_and(|order| order.is_ge())
    {
        float_round_trip(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_a1d0, crate::crt::math_a::ci_acos(e,z); registers z).f64())
    } else if z > 0.0 {
        0.0
    } else {
        f64::from(e.mem.f32(ACOS_OF_MINUS_ONE_FLOAT))
    };
    let angle_unit = e.mem.f64(ANGLE_UNIT_DOUBLE);
    let half_double = e.mem.f64(HALF_DOUBLE);
    let radius_steps = e.mem.f64(POLAR_RADIUS_STEPS_DOUBLE);
    let doubled = rounded(angle + angle);
    let radius = rounded(
        rounded(rounded((x87_step(doubled) / angle_unit).value()) * radius_steps) + half_double,
    );
    let first = engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e,radius); registers radius).i32();
    let y = x87_quiet(normalized[1]);
    let x = x87_quiet(normalized[0]);
    let azimuth = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_ff80, crate::havok::matrix_and_memory_ops::hkmathtypes_computation::hk_math_atan2f_approximation(e,crate::word_as(y),crate::word_as(x)); registers y, x).f64();
    let first_twice = first.wrapping_add(first);
    let ratio = rounded(
        rounded(
            rounded(rounded((x87_step(azimuth) + azimuth).value()) / angle_unit)
                * f64::from(first_twice),
        ) + half_double,
    );
    let second = engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e,ratio); registers ratio).i32();
    let w_bits = x87_quiet_bits(abs_bits[3]);
    let one_minus_w = float_round_trip(rounded((x87_step(1.0) - x87_load32(w_bits)).value()));
    let first_squared = first.wrapping_mul(first);
    let low_bits = u32::from_ne_bytes(second.wrapping_add(first_squared).to_ne_bytes());
    let root = float_round_trip(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6040, crate::crt::math::ci_sqrt(e,one_minus_w); registers one_minus_w).f64());
    let scaled = rounded(
        rounded((x87_step(root) * e.mem.f64(POLAR_ANGLE_STEPS_DOUBLE)).value()) + half_double,
    );
    let high_bits = fistp_truncate_low(scaled);
    let stored = e.mem.u32(out.addr());
    e.mem
        .set_u32(out.addr(), stored | (high_bits << 0x12 | low_bits));
}

// Typed from 00e52590
pub fn pack_40_makes_the_12_bit_fields_by_hand(e: &mut Engine, quat: Ptr, out: Ptr) {
    ensure_scale(e, STATIC_40, STEPS_2047_DOUBLE, false);
    let bits = read_quaternion(e, quat);
    let abs_bits = absolute_values(e, bits);
    let largest = largest_component(abs_bits);
    let quantized = quantize_remaining(e, bits, largest, STATIC_40.1);
    let field = quantized.map(|value| {
        (u16::from_le_bytes([value.to_le_bytes()[0], value.to_le_bytes()[1]])).wrapping_add(0x7ff)
    });
    let out = out.addr();
    e.mem.set_u8(out, (field[0]).to_le_bytes()[0]);
    e.mem.set_u8(
        out + 1,
        ((field[0] >> 8) as u8) | ((field[1]).to_le_bytes()[0].wrapping_shl(4)),
    );
    e.mem.set_u8(out + 2, (field[1] >> 4).to_le_bytes()[0]);
    e.mem.set_u8(out + 3, (field[2]).to_le_bytes()[0]);
    let sign = u8::from(is_negative(bits[largest]));
    e.mem.set_u8(
        out + 4,
        ((sign * 4) | largest.to_le_bytes()[0]).wrapping_shl(4) | (field[2] >> 8) as u8,
    );
}

// Typed from 00e526f0
pub fn pack_48_makes_the_15_bit_fields_by_hand(e: &mut Engine, quat: Ptr, out: Ptr) {
    ensure_scale(e, STATIC_48, STEPS_16383_DOUBLE, false);
    let bits = read_quaternion(e, quat);
    let abs_bits = absolute_values(e, bits);
    let largest = largest_component(abs_bits);
    let quantized = quantize_remaining(e, bits, largest, STATIC_48.1);
    let field = quantized.map(|value| {
        (u16::from_le_bytes([value.to_le_bytes()[0], value.to_le_bytes()[1]])).wrapping_add(0x3fff)
    });
    let out = out.addr();
    e.mem.set_u16(
        out,
        ((u16::from_le_bytes([largest.to_le_bytes()[0], largest.to_le_bytes()[1]])) << 15)
            | field[0],
    );
    e.mem.set_u16(
        out + 2,
        ((u16::from_le_bytes([largest.to_le_bytes()[0], largest.to_le_bytes()[1]]) & 0xfffe) << 14)
            | field[1],
    );
    let sign = u16::from(is_negative(bits[largest]));
    e.mem.set_u16(out + 4, (sign << 15) | field[2]);
}

// Typed from 00e52a70
pub fn unpack_32_builds_the_polar_form_and_applies_the_signs(
    e: &mut Engine,
    packed: Ptr,
    out: Ptr,
) {
    let word = e.mem.u32(packed.addr());
    let hi = (word >> 0x12) & 0x3ff;
    let lo = word & 0x3_ffff;
    let radius =
        rounded((x87_step(f64::from(hi as i32)) / e.mem.f64(POLAR_ANGLE_STEPS_DOUBLE)).value());
    let w_bits = store_float(rounded(1.0 - rounded(radius * radius)));
    let root = float_round_trip(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6040, crate::crt::math::ci_sqrt(e,f64::from(lo as i32)); registers f64::from(lo as i32)).f64());
    let k = engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e,root); registers root).i32();
    let k_float = f64::from(k as f32);
    let t = rounded((x87_step(k_float) / e.mem.f64(POLAR_RADIUS_STEPS_DOUBLE)).value());
    let half_t = rounded((x87_step(t) * e.mem.f64(HALF_DOUBLE)).value());
    let half_t_pi = rounded((x87_step(half_t) * e.mem.f64(ANGLE_UNIT_DOUBLE)).value());
    let a_bits = store_float(half_t_pi);
    let two_k_bits = store_float(rounded((x87_step(k_float) + k_float).value()));
    let two_k = x87_load32(two_k_bits);
    let b_bits = if two_k == 0.0 {
        0.0f32.to_bits()
    } else {
        let difference = i32::from_ne_bytes(
            lo.wrapping_sub(u32::from_ne_bytes(k.wrapping_mul(k).to_ne_bytes()))
                .to_ne_bytes(),
        );
        let ratio = rounded((x87_step(f64::from(difference)) / two_k).value());
        let half_ratio = rounded((x87_step(e.mem.f64(HALF_DOUBLE)) * ratio).value());
        store_float(rounded(
            (x87_step(e.mem.f64(ANGLE_UNIT_DOUBLE)) * half_ratio).value(),
        ))
    };
    let w = x87_load32(w_bits);
    let remainder = float_round_trip(rounded(1.0 - rounded((x87_step(w) * w).value())));
    let s_bits = store_float(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6040, crate::crt::math::ci_sqrt(e,remainder); registers remainder).f64());

    let sin_a = store_float(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_a0a0, crate::crt::trig::ci_sin(e,x87_load32(a_bits)); registers x87_load32(a_bits)).f64());
    let cos_b = store_float(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_9f70, crate::crt::trig::ci_cos(e,x87_load32(b_bits)); registers x87_load32(b_bits)).f64());
    let step = store_float(rounded(
        (x87_step(x87_load32(cos_b)) * x87_m32(sin_a)).value(),
    ));
    let x_bits = store_float(rounded(
        (x87_step(x87_load32(step)) * x87_m32(s_bits)).value(),
    ));
    let sin_b = store_float(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_a0a0, crate::crt::trig::ci_sin(e,x87_load32(b_bits)); registers x87_load32(b_bits)).f64());
    let step = store_float(rounded(
        (x87_step(x87_load32(sin_b)) * x87_m32(sin_a)).value(),
    ));
    let y_bits = store_float(rounded(
        (x87_step(x87_load32(step)) * x87_m32(s_bits)).value(),
    ));
    let cos_a = store_float(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_9f70, crate::crt::trig::ci_cos(e,x87_load32(a_bits)); registers x87_load32(a_bits)).f64());
    let z_bits = store_float(rounded(
        (x87_step(x87_load32(cos_a)) * x87_m32(s_bits)).value(),
    ));
    let out = out.addr();
    e.mem.set_u32(out, x_bits);
    e.mem.set_u32(out + 4, y_bits);
    e.mem.set_u32(out + 8, z_bits);
    e.mem.set_u32(out + 12, w_bits);
    let negate = |bits: u32| (-f32::from_bits(bits)).to_bits();
    if e.mem.u32(packed.addr()) & 0x1000_0000 != 0 {
        e.mem.set_u32(out, negate(x_bits));
    }
    if e.mem.u32(packed.addr()) & 0x2000_0000 != 0 {
        e.mem.set_u32(out + 4, negate(y_bits));
    }
    if e.mem.u32(packed.addr()) & 0x4000_0000 != 0 {
        e.mem.set_u32(out + 8, negate(z_bits));
    }
    if e.mem.u32(packed.addr()) & 0x8000_0000 != 0 {
        e.mem.set_u32(out + 12, negate(w_bits));
    }
}
