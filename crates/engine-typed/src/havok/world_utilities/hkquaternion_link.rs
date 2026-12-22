use crate::havok::box_contacts::hkpboxboxagent_collection::rounded;
use crate::havok::collision_builders::hkpbuildjacobianfromatoms_link::m64 as double_at;
use crate::havok::constraint_tools::hkpcontactpointviewer_link::x87_constant as quiet_float_at;
use crate::havok::mesh_pools::add_ps;
use crate::havok::mesh_pools::mul_ps;
use crate::havok::mesh_pools::sub_ps;
use crate::havok::strings_and_transforms::hkswepttransform_vector::load_vec;
use crate::havok::strings_and_transforms::hkswepttransform_vector::refined_rsqrt;
use crate::havok::strings_and_transforms::hkswepttransform_vector::shufps;
use crate::havok::strings_and_transforms::hkswepttransform_vector::store_vec;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::x87_step;

const DOUBLE_HALF: u32 = 0x0101_1588;

const DOUBLE_ONE: u32 = 0x0101_2070;

type Vec4 = [f32; 4];

fn perpendicular(e: &Engine, vector: u32) -> [u32; 4] {
    let lane = |index: u32| x87_quiet_bits(e.mem.u32(vector + 4 * index));
    let absolute = |index: u32| f32::from_bits(lane(index) & 0x7fff_ffff);
    let (a0, a1, a2) = (absolute(0), absolute(1), absolute(2));
    let (low, high, smallest) = if a0 > a1 { (0, 1, a1) } else { (1, 0, a0) };
    let second = if smallest > a2 { high } else { 2 };
    let mut result = [0u32; 4];
    result[low] = lane(u32::try_from(second).expect("index fits in a game word"));
    result[second] = lane(u32::try_from(low).expect("index fits in a game word")) ^ 0x8000_0000;
    result
}

fn sum_three(x: Vec4) -> f32 {
    x[2] + (x[1] + x[0])
}

const FLOAT_PI: u32 = 0x0102_b3c8;

const REMOVE_LOWER_LIMIT: u32 = 0x010c_8760;

const REMOVE_UPPER_LIMIT: u32 = 0x0101_6978;

const VECTOR_IDENTITY: u32 = 0x010c_71b0;

const VECTOR_MINUS_HALF: u32 = 0x010c_71e0;

// Typed from 00cb2550
pub fn quaternion_from_rotation(e: &mut Engine, rotation: Ptr, dest: Ptr) {
    let m = |e: &Engine, index: u32| e.mem.u32(rotation.addr() + 4 * index);
    let one = double_at(e, DOUBLE_ONE);
    let half = double_at(e, DOUBLE_HALF);
    let trace = store_float(rounded(
        rounded((x87_step(x87_load32(m(e, 0))) + x87_m32(m(e, 5))).value()) + x87_m32(m(e, 10)),
    ));
    let result = if f32::from_bits(trace) > 0.0 {
        let s = store_float(rounded(x87_load32(trace) + one));
        let w = store_float(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6040, crate::crt::math::ci_sqrt(e, x87_load32(s)); registers x87_load32(s)).f64());
        let inv = store_float(rounded(half / x87_load32(w)));
        let lane = |first: u32, second: u32| {
            store_float(rounded(
                rounded((x87_step(x87_load32(first)) - x87_m32(second)).value()) * x87_load32(inv),
            ))
        };
        [
            lane(m(e, 6), m(e, 9)),
            lane(m(e, 8), m(e, 2)),
            lane(m(e, 1), m(e, 4)),
            store_float(rounded(half * x87_load32(w))),
        ]
    } else {
        let next = [1usize, 2, 0];
        let mut i = usize::from(f32::from_bits(m(e, 0)) < f32::from_bits(m(e, 5)));
        if f32::from_bits(m(
            e,
            5 * u32::try_from(i).expect("index fits in a game word"),
        )) < f32::from_bits(m(e, 10))
        {
            i = 2;
        }
        let j = next[i];
        let k = next[j];
        let (i, j, k) = (
            u32::try_from(i).expect("index fits in a game word"),
            u32::try_from(j).expect("index fits in a game word"),
            u32::try_from(k).expect("index fits in a game word"),
        );
        let sum = rounded((x87_step(x87_load32(m(e, 5 * k))) + x87_m32(m(e, 5 * j))).value());
        let s = store_float(rounded(rounded(x87_load32(m(e, 5 * i)) - sum) + one));
        let w = store_float(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6040, crate::crt::math::ci_sqrt(e, x87_load32(s)); registers x87_load32(s)).f64());
        let inv = store_float(rounded(half / x87_load32(w)));
        let mut lanes = [0u32; 4];
        lanes[usize::try_from(i).expect("axis fits in an index")] =
            store_float(rounded(half * x87_load32(w)));
        lanes[3] = store_float(rounded(
            rounded((x87_step(x87_load32(m(e, k + 4 * j))) - x87_m32(m(e, j + 4 * k))).value())
                * x87_load32(inv),
        ));
        lanes[usize::try_from(j).expect("axis fits in an index")] = store_float(rounded(
            rounded((x87_step(x87_load32(m(e, i + 4 * j))) + x87_m32(m(e, j + 4 * i))).value())
                * x87_load32(inv),
        ));
        lanes[usize::try_from(k).expect("axis fits in an index")] = store_float(rounded(
            rounded((x87_step(x87_load32(m(e, i + 4 * k))) + x87_m32(m(e, k + 4 * i))).value())
                * x87_load32(inv),
        ));
        lanes
    };
    for (lane, bits) in result.into_iter().enumerate() {
        e.mem.set_u32(
            dest.addr() + 4 * u32::try_from(lane).expect("index fits in a game word"),
            bits,
        );
    }
}

// Typed from 00cb2a50
pub fn hk_quaternion_remove_axis_component(e: &mut Engine, this: Ptr, axis: Ptr) {
    let q = load_vec(e, this.addr());
    let a = load_vec(e, axis.addr());
    let dot = sum_three(mul_ps(a, q));
    let cross_q = shufps(q, q, 0xc9);
    let shifted_q = shufps(q, q, 0xd2);
    let w = [q[3]; 4];
    let cross_a = shufps(a, a, 0xc9);
    let shifted_a = shufps(a, a, 0xd2);
    let from_shifted = mul_ps(shifted_q, cross_a);
    let cross = mul_ps(sub_ps(mul_ps(cross_q, shifted_a), from_shifted), w);
    let w_squared = add_ps(mul_ps(w, w), load_vec(e, VECTOR_MINUS_HALF));
    let along = mul_ps([dot; 4], q);
    let across = add_ps(mul_ps(w_squared, a), along);
    let half_rotated = add_ps(cross, across);
    let rotated = add_ps(half_rotated, half_rotated);
    let dp = sum_three(mul_ps(a, rotated));
    let dp_value = x87_load32(dp.to_bits());
    if rounded((x87_step(dp_value) - 1.0).value()) > double_at(e, REMOVE_LOWER_LIMIT) {
        let identity = load_vec(e, VECTOR_IDENTITY);
        store_vec(e, this.addr(), identity);
        return;
    }
    if rounded((x87_step(1.0) + dp_value).value()) < double_at(e, REMOVE_UPPER_LIMIT) {
        let axis_bits = perpendicular(e, axis.addr());
        let angle = quiet_float_at(e, FLOAT_PI);
        e.with_stack(0x10, |e, buffer| {
            for (lane, bits) in axis_bits.into_iter().enumerate() {
                e.mem.set_u32(
                    buffer.addr() + 4 * u32::try_from(lane).expect("index fits in a game word"),
                    bits,
                );
            }
            typed_call!(
                FAMILY,
                0x00cb_2450,
                crate::havok::world::set_axis_angle(e, this, buffer, f32::from_bits(angle))
            );
        });
        return;
    }
    let vector = sub_ps(
        mul_ps(shufps(rotated, rotated, 0xd2), cross_a),
        mul_ps(shufps(rotated, rotated, 0xc9), shifted_a),
    );
    let scale = refined_rsqrt(e, sum_three(mul_ps(vector, vector)));
    let normal = mul_ps([scale; 4], vector);
    let angle = store_float(f64::from(typed_call!(
        FAMILY,
        0x00c7_4a70,
        crate::havok::maths::acos(e, f32::from_bits(x87_quiet_bits(dp.to_bits())))
    )));
    e.with_stack(0x10, |e, buffer| {
        store_vec(e, buffer.addr(), normal);
        typed_call!(
            FAMILY,
            0x00cb_2450,
            crate::havok::world::set_axis_angle(e, this, buffer, f32::from_bits(angle))
        );
    });
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
