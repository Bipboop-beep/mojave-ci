use engine_core::prelude::*;

const LENGTH_LIMIT: u32 = 0x010d_33d0;

fn add4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] + b[i])
}

type Vec4 = [f32; 4];

use crate::havok::mesh_geometry::compare_flags;

use crate::havok::gsk_contacts::hkpgsk_dispatch::ld as load_vec4;

fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}

fn rotate_c9(v: Vec4) -> Vec4 {
    shufps(v, v, 0xc9)
}

use crate::havok::mesh_geometry::geometry_shufps as shufps;

fn rotate_d2(v: Vec4) -> Vec4 {
    shufps(v, v, 0xd2)
}

use crate::havok::geometry_support::shared::store_vec4;

fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] - b[i])
}

fn sum3(v: Vec4) -> f32 {
    let low = v[1] + v[0];
    v[2] + low
}

// Typed from 00dcfec0
pub fn run(e: &mut Engine, a: u32, b: u32, c: u32, d: u32, out_axis: u32, out_angle: u32) {
    let vb = load_vec4(e, b);
    let va = load_vec4(e, a);
    let sum = add4(va, vb);
    let length = sum3(mul4(sum, sum)).sqrt();
    let limit = e.mem.f64(LENGTH_LIMIT);
    let flags = compare_flags(x87_load32(length.to_bits()), limit);
    let axis: Vec4 = if flags & 0x41 == 0 {
        let inverse = f32::from_bits(store_float(rounded(1.0 / x87_load32(length.to_bits()))));
        mul4([inverse; 4], sum)
    } else {
        vb
    };
    let vd = load_vec4(e, d);
    let rotated_axis = (rotate_c9(axis), rotate_d2(axis));
    let first = mul4(rotate_c9(vd), rotated_axis.1);
    let u = sub4(mul4(rotate_d2(vd), rotated_axis.0), first);
    let second = mul4(rotate_d2(u), rotated_axis.0);
    let third = mul4(rotate_c9(u), rotated_axis.1);
    let vc = load_vec4(e, c);
    let v = sub4(third, second);
    let along_u = sum3(mul4(vc, u));
    let along_v = sum3(mul4(vc, v));
    let first_argument = x87_quiet_bits(along_u.to_bits());
    let second_argument = x87_quiet_bits(along_v.to_bits());
    let angle = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_ff80, crate::havok::matrix_and_memory_ops::hkmathtypes_computation::hk_math_atan2f_approximation(e,crate::word_as(first_argument),crate::word_as(second_argument)); registers first_argument, second_argument)
        .f64();
    e.mem.set_u32(out_angle, store_float(angle));
    store_vec4(e, out_axis, axis);
}

use crate::havok::box_contacts::hkpboxboxagent_collection::rounded;

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
