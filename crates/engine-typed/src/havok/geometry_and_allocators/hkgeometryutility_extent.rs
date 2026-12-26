use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ONE_AS_DOUBLE: u32 = 0x0101_2070;

use crate::havok::vector_geometry::float_to_x87;

use crate::havok::geometry_and_allocators::hkgeometryprocessing_triangle::x87_to_float;

const HALF_FLOAT: u32 = 0x0101_6248;

const THREE_FLOAT: u32 = 0x0101_7718;

const ZERO_FLOAT: u32 = 0x0101_1d78;

fn normalised(v: Vec4, zero: f32, half: f32, three: f32) -> Vec4 {
    let inverse = refined_inverse_length(sum3(mul4(v, v)), zero, half, three);
    mul4([inverse; 4], v)
}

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

use crate::havok::maths::sum3;

// Typed from 00d5ad90
pub fn near_unit_coordinate(e: &mut Engine, vector: u32, epsilon: f32) -> bool {
    let absolute = |offset: u32| float_to_x87(e.mem.f32(vector + offset)).abs();
    let z = absolute(8);
    let y = absolute(4);
    let x = absolute(0);
    // An unordered comparison keeps the left operand, as does a tie.
    let xy = if y < x { x } else { y };
    let largest = if xy < z { z } else { xy };
    let difference =
        x87_to_float((engine_core::x87::x87_step(largest) - e.mem.f64(ONE_AS_DOUBLE)).value());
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
        x87_quiet(x87_to_float(
            (engine_core::x87::x87_step(extent(4)) * extent(0) * extent(8)).value(),
        ))
    })
}
