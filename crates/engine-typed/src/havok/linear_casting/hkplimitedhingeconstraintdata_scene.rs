use crate::havok::animation_tracks::cross;
use crate::havok::box_contacts::hkpballgun_geometry::load_vec;
use crate::havok::box_contacts::hkpballgun_geometry::store_vec;
use crate::havok::contacts::shufps;
use crate::havok::gsk_contacts::hkphingeconstraintdata_scene::beside;
use crate::havok::gsk_contacts::hkphingeconstraintdata_utility::rotate_rows;
use crate::havok::mesh_geometry::normalised;
use crate::havok::ragdoll::inverse_length;
use engine_core::prelude::*;

type Vec4 = [f32; 4];

pub(in crate::havok) fn normalised_sse(e: &Engine, v: Vec4) -> Vec4 {
    use engine_core::sse::{add, mulps};
    let squares = mulps(v, v);
    let factor = inverse_length(e, add(squares[2], add(squares[1], squares[0])));
    mulps([factor; 4], v)
}

pub(in crate::havok) fn cross_yzx_sse(a: Vec4, b: Vec4, a_first: bool) -> Vec4 {
    use engine_core::sse::{mulps, subps};
    let (a_yzx, a_zxy) = (shufps(a, a, 0xc9), shufps(a, a, 0xd2));
    let (b_yzx, b_zxy) = (shufps(b, b, 0xc9), shufps(b, b, 0xd2));
    if a_first {
        subps(mulps(a_yzx, b_zxy), mulps(a_zxy, b_yzx))
    } else {
        subps(mulps(b_zxy, a_yzx), mulps(b_yzx, a_zxy))
    }
}

// Typed from 00cb8b60
pub fn hkp_limited_hinge_constraint_data_set_in_world_space(
    e: &mut Engine,
    this: Ptr,
    transform_a: Ptr,
    transform_b: Ptr,
    pivot: Ptr,
    axis: Ptr,
) {
    let first = normalised(e, load_vec(e, axis.addr()));
    let second = normalised(e, beside(first));
    let third = cross(first, second);
    e.with_stack(0x30, |e, frame| {
        let rows = [0, 0x10, 0x20].map(|row| frame.addr() + row);
        for (at, row) in rows.into_iter().zip([first, second, third]) {
            store_vec(e, at, row);
        }
        rotate_rows(e, this.addr(), [transform_a, transform_b], pivot, rows);
    });
}

// Typed from 00cb8da0
#[allow(clippy::too_many_arguments)] // Preserve the original call signature.
pub fn hkp_limited_hinge_constraint_data_set_in_body_space(
    e: &mut Engine,
    this: Ptr,
    pivot_a: Ptr,
    pivot_b: Ptr,
    axis_a: Ptr,
    axis_b: Ptr,
    perpendicular_a: Ptr,
    perpendicular_b: Ptr,
) {
    let me = this.addr();
    for (row, axis, perpendicular, pivot_at, pivot) in [
        (0x20, axis_a, perpendicular_a, 0x50, pivot_a),
        (0x60, axis_b, perpendicular_b, 0x90, pivot_b),
    ] {
        // The SSE NaN rules: `MULPS` with the first vector's shuffles as the destinations.
        let first = normalised_sse(e, load_vec(e, axis.addr()));
        store_vec(e, me + row, first);
        let second = normalised_sse(e, load_vec(e, perpendicular.addr()));
        store_vec(e, me + row + 0x10, second);
        store_vec(e, me + row + 0x20, cross_yzx_sse(first, second, true));
        let point = load_vec(e, pivot.addr());
        store_vec(e, me + pivot_at, point);
    }
}
