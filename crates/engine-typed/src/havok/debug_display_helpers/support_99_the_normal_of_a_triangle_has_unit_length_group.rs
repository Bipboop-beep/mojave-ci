use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn inverse_length(e: &Engine, squared: f32) -> f32 {
    let zero = f32::from_bits(e.mem.u32(ZERO));
    let half = f32::from_bits(e.mem.u32(HALF));
    let three = f32::from_bits(e.mem.u32(THREE));
    refined_inverse_length(squared, zero, half, three)
}

const HALF: u32 = 0x0101_6248;

const THREE: u32 = 0x0101_7718;

const ZERO: u32 = 0x0101_1d78;

use crate::havok::gsk_contacts::hkpgsk_dispatch::ld as load_vec4;

type Vec4 = [f32; 4];

fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}

use crate::havok::mesh_geometry::refined_inverse_length;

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

use crate::havok::mesh_geometry::compare_flags;

use crate::havok::debug_display_helpers::support_99_a_difference_exactly_at_the_limit_counts_as_different_vector::test_parity_even;

use crate::havok::debug_display_helpers::support_99_hk_server_debug_display_handler_add_geometry_instance_movement::with_aligned_frame;

// Typed from 00ddd6f0
pub fn matching_corners_are_noted_and_new_ones_appended(
    e: &mut Engine,
    base: u32,
    other: u32,
    index: i32,
    out_vectors: u32,
    out_indices: u32,
) -> u32 {
    for (slot, step) in [0i32, 1, 2].into_iter().enumerate() {
        let number = index.wrapping_add(step).wrapping_rem(3);
        let from = base.wrapping_add((number as u32).wrapping_shl(4));
        for lane in 0..4 {
            let word = e.mem.u32(from + 4 * lane);
            e.mem.set_u32(
                out_vectors
                    + 0x10 * u32::try_from(slot).expect("index fits in a game word")
                    + 4 * lane,
                word,
            );
        }
    }
    let mut count = 3u32;
    let mut cursor = out_vectors + 0x30;
    let mut at = other;
    for number in 0..3u32 {
        let vector = load_vec4(e, at);
        let mut matched = false;
        for slot in 0..2u32 {
            let output = load_vec4(e, out_vectors + 0x10 * slot);
            let difference = sub4(output, vector);
            let squared = sum3(mul4(difference, difference));
            let flags = compare_flags(0.0, x87_m32(squared.to_bits()));
            if !test_parity_even(flags, 0x44) {
                e.mem.set_u32(out_indices + 4 * slot, number);
                matched = true;
                break;
            }
        }
        if !matched {
            count += 1;
            store_vec4(e, cursor, vector);
            cursor += 0x10;
        }
        at += 0x10;
    }
    count
}

// Typed from 00ddd7e0
pub fn the_angle_comes_from_the_atan_approximation_of_the_two_dot_products(
    e: &mut Engine,
    points: u32,
    out_a: u32,
    out_b: u32,
) -> f64 {
    // The exe aligns ESP, then `SUB ESP,0x28` and two pushes: a 0x30-byte frame, the two normals
    // at +0x10 and +0x20 (00ddd7ee, 00ddd801).
    with_aligned_frame(e, 0x30, |e, frame| {
        let p0 = points;
        let p1 = points + 0x10;
        let first = frame + 0x10;
        let second = frame + 0x20;
        typed_call!(
            FAMILY,
            0x00dd_d620,
            crate::havok::vector_geometry::normalise_edge_cross_product(
                e,
                p0,
                p1,
                points + 0x20,
                first
            )
        );
        typed_call!(
            FAMILY,
            0x00dd_d620,
            crate::havok::vector_geometry::normalise_edge_cross_product(
                e,
                p1,
                p0,
                points + 0x30,
                second
            )
        );
        let from = load_vec4(e, p0);
        let to = load_vec4(e, p1);
        let edge = sub4(to, from);
        let squared = sum3(mul4(edge, edge));
        let factor = inverse_length(e, squared);
        let along = mul4([factor; 4], edge);
        let n1 = load_vec4(e, first);
        let cross = sub4(
            mul4(rotate_d2(n1), rotate_c9(along)),
            mul4(rotate_c9(n1), rotate_d2(along)),
        );
        let n2 = load_vec4(e, second);
        let projected = sum3(mul4(cross, n2));
        e.mem.set_u32(out_a, x87_quiet(projected).to_bits());
        let dot = sum3(mul4(n2, n1));
        e.mem.set_u32(out_b, x87_quiet(dot).to_bits());
        let stored = x87_quiet_bits(e.mem.u32(out_a));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_ff80, crate::havok::matrix_and_memory_ops::hkmathtypes_computation::hk_math_atan2f_approximation(e,crate::word_as(stored),crate::word_as(x87_quiet_bits(dot.to_bits()))); registers stored, x87_quiet_bits(dot.to_bits()))
        .f64()
    })
}
