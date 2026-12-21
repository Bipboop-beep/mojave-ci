use crate::havok::collision_utilities::hkpconstraintatom_contact::load_lanes;
use engine_core::prelude::*;

use crate::havok::matrix_and_memory_ops::hkmatrix3_dispatch::mulps;

fn splat(v: Lanes, lane: usize) -> Lanes {
    [v[lane]; 4]
}

use crate::havok::convex_geometry::hkpconvexshape_sdk::store_lanes;

type Lanes = [f32; 4];

pub(in crate::havok) fn addps(dst: Lanes, src: Lanes) -> Lanes {
    engine_core::sse::addps(dst, src)
}

// Typed from 00cd4c70
pub fn columns_scaled_by_lane_zero_of_a_vector(e: &mut Engine, this: Ptr, scale: Ptr) {
    for column in 0..3u32 {
        let factor = splat(load_lanes(e, scale.addr()), 0);
        let mine = load_lanes(e, this.addr() + 0x10 * column);
        store_lanes(e, this.addr() + 0x10 * column, mulps(factor, mine));
    }
}

// Typed from 00cd4d40
pub fn hk_matrix3_set_mul(e: &mut Engine, this: Ptr, scale: Ptr, b: Ptr) {
    for column in 0..3u32 {
        let factor = splat(load_lanes(e, scale.addr()), 0);
        let theirs = load_lanes(e, b.addr() + 0x10 * column);
        store_lanes(e, this.addr() + 0x10 * column, mulps(factor, theirs));
    }
}

// Typed from 00cd4d90
pub fn add_mul_adds_the_scaled_columns(e: &mut Engine, this: Ptr, scale: Ptr, b: Ptr) {
    for column in 0..3u32 {
        let factor = splat(load_lanes(e, scale.addr()), 0);
        let theirs = load_lanes(e, b.addr() + 0x10 * column);
        let mine = load_lanes(e, this.addr() + 0x10 * column);
        store_lanes(
            e,
            this.addr() + 0x10 * column,
            addps(mulps(factor, theirs), mine),
        );
    }
}

// Typed from 00cd5140
pub fn hk_matrix3_add(e: &mut Engine, this: Ptr, other: Ptr) {
    for column in 0..3u32 {
        let mine = load_lanes(e, this.addr() + 0x10 * column);
        let theirs = load_lanes(e, other.addr() + 0x10 * column);
        store_lanes(e, this.addr() + 0x10 * column, addps(theirs, mine));
    }
}
