use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const ONE_AS_DOUBLE: u32 = 0x0101_2070;

fn float_to_x87(value: f32) -> f64 {
    let bits = x87_quiet_bits(value.to_bits());
    if f32::from_bits(bits).is_nan() {
        let sign = u64::from(bits >> 31) << 63;
        f64::from_bits(sign | 0x7ff0_0000_0000_0000 | (u64::from(bits & 0x007f_ffff) << 29))
    } else {
        f64::from(value)
    }
}

fn x87_to_float(value: f64) -> f32 {
    if value.is_nan() {
        let bits = value.to_bits();
        let sign = u32::from(bits >> 63 != 0) << 31;
        f32::from_bits(
            sign | 0x7f80_0000
                | 0x0040_0000
                | (u32::from_le_bytes((bits >> 29).to_le_bytes()[..4].try_into().unwrap())
                    & 0x007f_ffff),
        )
    } else {
        crate::native::to_float(value)
    }
}

const HALF_FLOAT: u32 = 0x0101_6248;

const THREE_FLOAT: u32 = 0x0101_7718;

const ZERO_FLOAT: u32 = 0x0101_1d78;

fn normalised(v: Vec4, zero: f32, half: f32, three: f32) -> Vec4 {
    let inverse = refined_inverse_length(sum3(mul4(v, v)), zero, half, three);
    mul4([inverse; 4], v)
}

fn load_vec4(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}

type Vec4 = [f32; 4];

fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}

fn refined_inverse_length(squared: f32, zero: f32, half: f32, three: f32) -> f32 {
    let estimate = rsqrt_estimate(squared);
    let step = three - (squared * estimate) * estimate;
    let value = (half * estimate) * step;
    if squared == zero {
        0.0
    } else {
        value
    }
}

fn rotate_c9(v: Vec4) -> Vec4 {
    shufps(v, v, 0xc9)
}

fn shufps(dst: Vec4, src: Vec4, imm: u32) -> Vec4 {
    [
        dst[(imm & 3) as usize],
        dst[((imm >> 2) & 3) as usize],
        src[((imm >> 4) & 3) as usize],
        src[((imm >> 6) & 3) as usize],
    ]
}

fn rotate_d2(v: Vec4) -> Vec4 {
    shufps(v, v, 0xd2)
}

fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
    for (i, lane) in v.into_iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            lane.to_bits(),
        );
    }
}

fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] - b[i])
}

fn sum3(v: Vec4) -> f32 {
    let low = v[1] + v[0];
    v[2] + low
}

// Typed from 00d5ad90
pub fn near_unit_coordinate(e: &mut Engine, vector: u32, epsilon: f32) -> bool {
    let absolute = |offset: u32| float_to_x87(e.mem.f32(vector + offset)).abs();
    let z = absolute(8);
    let y = absolute(4);
    let x = absolute(0);
    // An unordered comparison keeps the left operand, as does a tie.
    let xy = if y < x { x } else { y };
    let largest = if xy < z { z } else { xy };
    let difference = x87_to_float(largest - e.mem.f64(ONE_AS_DOUBLE));
    float_to_x87(epsilon) > float_to_x87(difference).abs()
}

// Typed from 00d5b0c0
pub fn oriented_half_volume(
    e: &mut Engine,
    rows: u32,
    stride: u32,
    vertices: u32,
    count: u32,
) -> f32 {
    let r0 = load_vec4(e, rows);
    let r1 = load_vec4(e, rows + 0x10);
    let zero = e.mem.f32(ZERO_FLOAT);
    let half = e.mem.f32(HALF_FLOAT);
    let three = e.mem.f32(THREE_FLOAT);
    let n0 = normalised(r0, zero, half, three);
    let dot = x87_quiet(sum3(mul4(r1, r0)));
    let reduced = sub4(r1, mul4([dot; 4], r0));
    let n1 = normalised(reduced, zero, half, three);
    let r1_again = load_vec4(e, rows + 0x10);
    let cross = sub4(
        mul4(rotate_d2(r1_again), rotate_c9(r0)),
        mul4(rotate_c9(r1_again), rotate_d2(r0)),
    );
    let n2 = normalised(cross, zero, half, three);
    e.with_stack(0x50, |e, frame| {
        let basis = frame.addr();
        let half_extents = basis + 0x30;
        let centre = basis + 0x40;
        store_vec4(e, basis, n0);
        store_vec4(e, basis + 0x10, n1);
        store_vec4(e, basis + 0x20, n2);
        // The three rows are not touched between the stores and the call (in the exe, the
        // half extents and the centre are the words the code left at its locals).
        typed_call!(
            FAMILY,
            0x00d5_ae60,
            crate::havok::mesh_geometry::box_in_basis(
                e,
                vertices,
                basis,
                count,
                stride,
                half_extents,
                centre
            )
        );
        let extent = |offset: u32| float_to_x87(e.mem.f32(half_extents + offset));
        x87_quiet(x87_to_float(extent(4) * extent(0) * extent(8)))
    })
}
