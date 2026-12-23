use crate::havok::box_contacts::hkpboxboxagent_collection::rounded;
use crate::havok::sdk::add4 as lanes_add;
use crate::havok::sdk::mul4 as lanes_mul;
use crate::havok::sdk::sub4 as lanes_sub;
use crate::havok::strings_and_transforms::hkswepttransformutil_dispatch::load_lanes;
use crate::havok::strings_and_transforms::hkswepttransformutil_dispatch::rotated_by_columns;
use crate::havok::strings_and_transforms::hkswepttransformutil_dispatch::store_lanes;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
use engine_core::x87::x87_step;
pub(in crate::havok) fn interpolate(e: &mut Engine, swept: u32, t_bits: u32, out: u32) {
    let ones = load_lanes(e, ONES_F32X4);
    let rotation0 = load_lanes(e, swept + 0x20);
    let rotation1 = load_lanes(e, swept + 0x30);
    let sum = lanes_add(rotation1, rotation0);
    let scale = refinement(e, square_sum(sum));
    let scaled = lanes_mul(splat(scale), sum);
    let t = x87_load32(t_bits);
    let half = x87_load32(e.global::<f32>(HALF_F32).to_bits());
    let doubled = rounded((x87_step(t) + t).value());
    let blended = if t < half {
        let u = f32::from_bits(store_float(doubled));
        let first = lanes_mul(lanes_sub(ones, splat(u)), rotation0);
        let second = lanes_mul(splat(u), scaled);
        lanes_add(first, second)
    } else {
        let one: f64 = e.global(ONE_F64);
        let u = f32::from_bits(store_float(rounded((x87_step(doubled) - one).value())));
        let first = lanes_mul(lanes_sub(ones, splat(u)), scaled);
        let second = lanes_mul(splat(u), rotation1);
        lanes_add(first, second)
    };
    let rotation = normalize(e, blended);
    e.with_stack(0x10, |e, quaternion| {
        store_lanes(e, quaternion.addr(), rotation);
        typed_call!(
            FAMILY,
            0x00cb_2d90,
            crate::havok::maths::rotation_from_quaternion(e, Ptr::new(out), quaternion)
        );
    });
    let weight = splat(f32::from_bits(t_bits));
    let first = lanes_mul(lanes_sub(ones, weight), load_lanes(e, swept));
    let second = lanes_mul(load_lanes(e, swept + 0x10), weight);
    store_lanes(e, out + 0x30, lanes_add(first, second));
    let centre = load_lanes(e, swept + 0x40);
    let rotated = rotated_by_columns(e, out, centre);
    let translation = load_lanes(e, out + 0x30);
    store_lanes(e, out + 0x30, lanes_sub(translation, rotated));
}

const HALF_F32: u32 = 0x0101_6248;

const ONES_F32X4: u32 = 0x010e_c7f0;

const ONE_F64: u32 = 0x0101_2070;

pub(in crate::havok) fn normalize(e: &Engine, v: Lanes) -> Lanes {
    let zero: f32 = e.global(ZERO_F32);
    let three: f32 = e.global(THREE_F32);
    let half: f32 = e.global(HALF_F32);
    let length_squared = square_sum(v);
    let r = rsqrt_estimate(length_squared);
    let mut scale = (half * r) * (three - (length_squared * r) * r);
    if length_squared == zero {
        scale = 0.0;
    }
    std::array::from_fn(|lane| scale * v[lane])
}

pub(in crate::havok) fn refinement(e: &Engine, length_squared: f32) -> f32 {
    let eighth: f64 = e.global(EIGHTH_F64);
    let three_quarters: f64 = e.global(THREE_QUARTERS_F64);
    let half: f64 = e.global(HALF_F64);
    let three_halves: f64 = e.global(THREE_HALVES_F64);
    let l = x87_load32(length_squared.to_bits());
    let a_bits = store_float(rounded(
        three_quarters - rounded((x87_step(eighth) * l).value()),
    ));
    let a = x87_load32(a_bits);
    let m = rounded(rounded(rounded((x87_step(l) * half).value()) * a) * a);
    f32::from_bits(store_float(rounded(
        rounded((x87_step(three_halves) - m).value()) * a,
    )))
}

fn splat(value: f32) -> Lanes {
    [value; 4]
}

pub(in crate::havok) fn square_sum(v: Lanes) -> f32 {
    let s = lanes_mul(v, v);
    let first = [s[2] + s[0], s[3] + s[1]];
    first[1] + first[0]
}

const EIGHTH_F64: u32 = 0x0109_24a8;

const HALF_F64: u32 = 0x0101_1588;

type Lanes = [f32; 4];

const THREE_F32: u32 = 0x0101_7718;

const THREE_HALVES_F64: u32 = 0x0101_6ff0;

const THREE_QUARTERS_F64: u32 = 0x0101_de30;

const ZERO_F32: u32 = 0x0101_1d78;

const EPSILON_F32: u32 = 0x0104_da4c;

// Typed from 00cf1510
pub fn hk_swept_transform_util_lerp2(e: &mut Engine, swept: Ptr, time: f32, out: Ptr) {
    let start = e.mem.u32(swept.addr() + 0xc);
    let inverse_step = e.mem.u32(swept.addr() + 0x1c);
    let t = rounded(rounded(x87_load32(time.to_bits()) - x87_m32(start)) * x87_m32(inverse_step));
    interpolate(e, swept.addr(), store_float(t), out.addr());
}

// Typed from 00cf1b10
pub fn hk_swept_transform_util_back_step_motion_state(
    e: &mut Engine,
    time: f32,
    motion_state: Ptr,
) {
    let state = motion_state.addr();
    let start = e.mem.u32(state + 0x4c);
    let inverse_step = e.mem.u32(state + 0x5c);
    let raw = rounded(
        rounded((x87_step(x87_load32(time.to_bits())) - x87_m32(start)).value())
            * x87_m32(inverse_step),
    );
    let raw_stored = x87_load32(store_float(raw));
    let epsilon = x87_load32(e.global::<f32>(EPSILON_F32).to_bits());
    let chosen = if raw_stored > epsilon {
        raw_stored
    } else {
        epsilon
    };
    let t_bits = store_float(chosen);
    let t = x87_load32(t_bits);

    let ones = load_lanes(e, ONES_F32X4);
    let rotation0 = load_lanes(e, state + 0x60);
    let rotation1 = load_lanes(e, state + 0x70);
    let sum = lanes_add(rotation1, rotation0);
    let scale = refinement(e, square_sum(sum));
    let scaled = lanes_mul(splat(scale), sum);
    let half = x87_load32(e.global::<f32>(HALF_F32).to_bits());
    let doubled = rounded((x87_step(t) + t).value());
    let blended = if t < half {
        let u = f32::from_bits(store_float(doubled));
        let first = lanes_mul(lanes_sub(ones, splat(u)), rotation0);
        let second = lanes_mul(scaled, splat(u));
        lanes_add(first, second)
    } else {
        let one: f64 = e.global(ONE_F64);
        let u = f32::from_bits(store_float(rounded((x87_step(doubled) - one).value())));
        let first = lanes_mul(lanes_sub(ones, splat(u)), scaled);
        let second = lanes_mul(splat(u), rotation1);
        lanes_add(first, second)
    };
    let rotation = normalize(e, blended);
    store_lanes(e, state + 0x70, rotation);

    let old_inverse_step = x87_quiet_bits(e.mem.u32(state + 0x5c));
    let divided = rounded((x87_step(x87_m32(old_inverse_step)) / t).value());
    let weight = splat(f32::from_bits(t_bits));
    let centre0 = load_lanes(e, state + 0x40);
    let centre1 = load_lanes(e, state + 0x50);
    let blended_centre = lanes_add(
        lanes_mul(lanes_sub(ones, weight), centre0),
        lanes_mul(centre1, weight),
    );
    store_lanes(e, state + 0x50, blended_centre);
    e.mem.set_u32(state + 0x5c, store_float(divided));
    let velocity = load_lanes(e, state + 0x90);
    store_lanes(e, state + 0x90, lanes_mul(weight, velocity));
    typed_call!(
        FAMILY,
        0x00cb_2d90,
        crate::havok::maths::rotation_from_quaternion(e, motion_state, Ptr::new(state + 0x70))
    );
    let centre_in_object_space = load_lanes(e, state + 0x80);
    let rotated = rotated_by_columns(e, state, centre_in_object_space);
    let centre = load_lanes(e, state + 0x50);
    store_lanes(e, state + 0x30, lanes_sub(centre, rotated));
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
