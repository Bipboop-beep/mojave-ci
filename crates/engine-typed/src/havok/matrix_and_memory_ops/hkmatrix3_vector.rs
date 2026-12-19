use crate::havok::matrix_and_memory_ops::hkmatrix3_sdk::addps;
use engine_core::prelude::*;

fn load_columns(e: &Engine, addr: u32) -> [Lanes; 3] {
    [
        load_lanes(e, addr),
        load_lanes(e, addr + 0x10),
        load_lanes(e, addr + 0x20),
    ]
}

use crate::havok::collision_utilities::hkpconstraintatom_contact::load_lanes;

fn movhlps(dst: Lanes, src: Lanes) -> Lanes {
    [src[2], src[3], dst[2], dst[3]]
}

fn movlhps(dst: Lanes, src: Lanes) -> Lanes {
    [dst[0], dst[1], src[0], src[1]]
}

use crate::havok::matrix_and_memory_ops::hkmatrix3_dispatch::mulps;

use crate::havok::matrix_and_memory_ops::hkmatrix3_dispatch::shufps;

fn splat(v: Lanes, lane: usize) -> Lanes {
    [v[lane]; 4]
}

use crate::havok::convex_geometry::hkpconvexshape_sdk::store_lanes;

fn unpckhps(dst: Lanes, src: Lanes) -> Lanes {
    [dst[2], src[2], dst[3], src[3]]
}

fn unpcklps(dst: Lanes, src: Lanes) -> Lanes {
    [dst[0], src[0], dst[1], src[1]]
}

type Lanes = [f32; 4];

// Typed from 00cd4bf0
pub fn matrix_transpose_times_matrix(e: &mut Engine, this: Ptr, a: Ptr, b: Ptr) {
    let [first, second, third] = load_columns(e, a.addr());
    let low = unpcklps(first, second);
    let high = unpckhps(first, second);
    let row_x = movlhps(low, third);
    let row_y = shufps(movhlps(row_x, low), third, 0xd4);
    let row_z = shufps(high, third, 0xe4);
    for column in 0..3u32 {
        let v = load_lanes(e, b.addr() + 0x10 * column);
        let from_x = mulps(splat(v, 0), row_x);
        let from_y = mulps(splat(v, 1), row_y);
        let from_z = mulps(splat(v, 2), row_z);
        let result = addps(addps(from_y, from_x), from_z);
        store_lanes(e, this.addr() + 0x10 * column, result);
    }
}
