use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use std::cmp::Ordering;
const PIVOT_A: u32 = 0x50;

const PIVOT_B: u32 = 0x90;

const ROTATION_A: u32 = 0x20;

const ROTATION_B: u32 = 0x60;

fn columns(rows: [Vec4; 3]) -> [Vec4; 3] {
    let low = unpcklps(rows[0], rows[1]);
    let high = unpckhps(rows[0], rows[1]);
    let first = movlhps(low, rows[2]);
    let second = shufps(movhlps(first, low), rows[2], 0xd4);
    let third = shufps(high, rows[2], 0xe4);
    [first, second, third]
}

use crate::havok::ragdoll::combine_columns;

use crate::havok::path_and_plane_constraints::hkppointtopathconstraintdata_callback::cross_yzx;

use crate::havok::command_and_memory_ops::hkdisplaycone_dispatch::normalised;

type Vec4 = [f32; 4];

fn movhlps(a: Vec4, b: Vec4) -> Vec4 {
    [b[2], b[3], a[2], a[3]]
}

fn movlhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0], a[1], b[0], b[1]]
}

use crate::havok::contacts::shufps;

fn unpckhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[2], b[2], a[3], b[3]]
}

fn unpcklps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0], b[0], a[1], b[1]]
}

// Typed from 00d4f8f0
pub fn world_space_setup_builds_a_basis_from_the_axis(
    e: &mut Engine,
    this: Ptr,
    transform_a: u32,
    transform_b: u32,
    pivot: u32,
    axis: u32,
) {
    let data = this.addr();
    let axis_vector = load_vec(e, axis);
    let unit = normalised(e, axis_vector);
    let quiet: [f32; 3] = [0, 1, 2].map(|lane| x87_quiet(unit[lane]));
    let magnitude = quiet.map(f32::abs);
    let greater = |a: f32, b: f32| a.partial_cmp(&b) == Some(Ordering::Greater);
    // Equal and unordered values count as "not greater" in both comparisons.
    let (smallest, minimum_index, other) = if greater(magnitude[0], magnitude[1]) {
        (magnitude[1], 1usize, 0usize)
    } else {
        (magnitude[0], 0usize, 1usize)
    };
    let chosen = if greater(smallest, magnitude[2]) {
        minimum_index
    } else {
        2
    };
    let mut perpendicular = [0.0f32; 4];
    perpendicular[other] = quiet[chosen];
    perpendicular[chosen] = -quiet[other];
    let perpendicular = normalised(e, perpendicular);
    let third = cross_yzx(unit, perpendicular);
    let basis = [unit, perpendicular, third];
    for (matrix, target) in [(transform_a, ROTATION_A), (transform_b, ROTATION_B)] {
        let rows = [
            load_vec(e, matrix),
            load_vec(e, matrix + 0x10),
            load_vec(e, matrix + 0x20),
        ];
        let table = columns(rows);
        for (index, vector) in basis.into_iter().enumerate() {
            store_vec(
                e,
                data + target + 0x10 * u32::try_from(index).expect("index fits in a game word"),
                combine_columns(&table, vector),
            );
        }
    }
    typed_call!(
        FAMILY,
        0x00c7_f690,
        crate::havok::vector_geometry::set_transformed_inverse_pos(
            e,
            Ptr::new(data + PIVOT_A),
            Ptr::new(transform_a),
            Ptr::new(pivot)
        )
    );
    typed_call!(
        FAMILY,
        0x00c7_f690,
        crate::havok::vector_geometry::set_transformed_inverse_pos(
            e,
            Ptr::new(data + PIVOT_B),
            Ptr::new(transform_b),
            Ptr::new(pivot)
        )
    );
}

use crate::havok::box_contacts::hkpballgun_geometry::load_vec;

use crate::havok::box_contacts::hkpballgun_geometry::store_vec;
