use crate::havok::collision_utilities::hkpconstraintatom_contact::load_lanes;
use engine_core::prelude::*;

use crate::havok::convex_geometry::hkpconvexshape_sdk::store_lanes;

use crate::havok::matrix_and_memory_ops::hkmatrix3_dispatch::subps;

// Typed from 00cd5180
pub fn hk_matrix3_sub(e: &mut Engine, this: Ptr, other: Ptr) {
    for column in 0..3u32 {
        let theirs = load_lanes(e, other.addr() + 0x10 * column);
        let mine = load_lanes(e, this.addr() + 0x10 * column);
        store_lanes(e, this.addr() + 0x10 * column, subps(mine, theirs));
    }
}
