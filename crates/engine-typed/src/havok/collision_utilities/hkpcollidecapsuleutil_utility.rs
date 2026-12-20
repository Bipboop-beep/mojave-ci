use super::hkpcollidecapsuleutil_callback::cross;
use super::hkpcollidecapsuleutil_callback::load;
use super::hkpcollidecapsuleutil_callback::store;
use crate::havok::keyframe::mul;
use crate::havok::keyframe::sub;
use engine_core::prelude::*;
use engine_core::x87::{x87_load32, x87_mul, x87_store32};

fn splat(value: f32) -> Vec4 {
    [value; 4]
}

type Vec4 = [f32; 4];

// Typed from 00cd6120
pub fn the_triangle_helper_makes_the_normal_and_the_transposed_matrix(
    e: &mut Engine,
    matrix: Ptr,
    normal: Ptr,
    triangle: Ptr,
    scales: Ptr,
) {
    let (matrix, normal, triangle, scales) =
        (matrix.addr(), normal.addr(), triangle.addr(), scales.addr());
    let first = load(e, triangle);
    let second = load(e, triangle + 0x10);
    let third = load(e, triangle + 0x20);
    let edge_second_third = sub(third, second);
    let edge_first_second = sub(second, first);
    let edge_third_first = sub(first, third);
    let factor = e.mem.f32(scales + 0xc);
    let cross_normal = mul(cross(edge_second_third, edge_third_first), splat(factor));
    store(e, normal, cross_normal);
    let along_first = mul(splat(e.mem.f32(scales)), edge_second_third);
    let along_second = mul(splat(e.mem.f32(scales + 4)), edge_third_first);
    let along_third = mul(splat(e.mem.f32(scales + 8)), edge_first_second);
    store(e, matrix, cross(along_first, cross_normal));
    store(e, matrix + 0x10, cross(along_second, cross_normal));
    store(e, matrix + 0x20, cross(along_third, cross_normal));
    for (high, low) in [(0x10u32, 4u32), (0x20, 8), (0x24, 0x18)] {
        let from_low = x87_quiet_bits(e.mem.u32(matrix + low));
        let from_high = x87_quiet_bits(e.mem.u32(matrix + high));
        e.mem.set_u32(matrix + high, from_low);
        e.mem.set_u32(matrix + low, from_high);
    }
    for (lane, offset) in [0xcu32, 0x1c, 0x2c].into_iter().enumerate() {
        let word = x87_quiet_bits(
            e.mem
                .u32(normal + 4 * u32::try_from(lane).expect("index fits in a game word")),
        );
        e.mem.set_u32(matrix + offset, word);
    }
    store(e, matrix + 0x30, [0.0; 4]);
    let scale = x87_load32(e.mem.u32(scales + 0x10));
    let reversed = -x87_load32(e.mem.u32(scales));
    e.mem
        .set_u32(matrix + 0x30, x87_store32(x87_mul(scale, reversed)));
}
