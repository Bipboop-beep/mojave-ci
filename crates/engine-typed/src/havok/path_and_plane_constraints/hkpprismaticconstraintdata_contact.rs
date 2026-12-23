use engine_core::prelude::*;
const PIVOT_A: u32 = 0x50;

const PIVOT_B: u32 = 0x90;

const ROTATION_A: u32 = 0x20;

const ROTATION_B: u32 = 0x60;

use crate::havok::linear_casting::hkplimitedhingeconstraintdata_scene::cross_yzx_sse;

fn normalised_sse(e: &Engine, v: Vec4) -> Vec4 {
    use engine_core::sse::{add as add_lanes, mulps};
    let squares = mulps(v, v);
    let factor = inverse_length(e, add_lanes(squares[2], add_lanes(squares[1], squares[0])));
    mulps([factor; 4], v)
}

type Vec4 = [f32; 4];

use crate::havok::ragdoll::inverse_length;

// Typed from 00d4fba0
#[allow(clippy::too_many_arguments)] // Preserve the upstream calling convention.
pub fn prismatic_set_in_body_space(
    e: &mut Engine,
    this: Ptr,
    pivot_a: u32,
    pivot_b: u32,
    axis_a: u32,
    axis_b: u32,
    second_a: u32,
    second_b: u32,
) {
    let data = this.addr();
    let pivot = load_vec(e, pivot_a);
    store_vec(e, data + PIVOT_A, pivot);
    let pivot = load_vec(e, pivot_b);
    store_vec(e, data + PIVOT_B, pivot);
    // The SSE NaN rules throughout; body A's cross product has the second vector's shuffles
    // as the `MULPS` destinations, body B's the first vector's.
    for (rows, axis, second, a_first) in [
        (data + ROTATION_A, axis_a, second_a, false),
        (data + ROTATION_B, axis_b, second_b, true),
    ] {
        let vector = load_vec(e, axis);
        store_vec(e, rows, normalised_sse(e, vector));
        let vector = load_vec(e, second);
        store_vec(e, rows + 0x10, vector);
        let vector = load_vec(e, rows + 0x10);
        store_vec(e, rows + 0x10, normalised_sse(e, vector));
        let first = load_vec(e, rows);
        let second = load_vec(e, rows + 0x10);
        store_vec(e, rows + 0x20, cross_yzx_sse(first, second, a_first));
    }
}

use crate::havok::box_contacts::hkpballgun_geometry::load_vec;

use crate::havok::box_contacts::hkpballgun_geometry::store_vec;
