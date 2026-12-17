use crate::havok::animation_tracks::cross;
use crate::havok::box_contacts::hkpballgun_geometry::load_vec;
use crate::havok::box_contacts::hkpballgun_geometry::store_vec;
use crate::havok::mesh_geometry::normalised;
use engine_core::prelude::*;
pub(in crate::havok) fn beside(axis: Vec4) -> Vec4 {
    let [x, y, z] = [0, 1, 2].map(|lane| x87_quiet(axis[lane]).abs());
    let (index_a, index_b, smaller) = if x > y { (0, 1, y) } else { (1, 0, x) };
    let index_c = if smaller > z { index_b } else { 2 };
    let mut v = [0.0f32; 4];
    v[index_a] = x87_quiet(axis[index_c]);
    v[index_c] = -x87_quiet(axis[index_a]);
    v
}

type Vec4 = [f32; 4];

// Typed from 00cbe400
pub fn hkp_hinge_constraint_data_set_in_body_space(
    e: &mut Engine,
    this: Ptr,
    pivot_a: Ptr,
    pivot_b: Ptr,
    axis_a: Ptr,
    axis_b: Ptr,
) {
    let me = this.addr();
    let pivot = load_vec(e, pivot_a.addr());
    store_vec(e, me + 0x50, pivot);
    let pivot = load_vec(e, pivot_b.addr());
    store_vec(e, me + 0x90, pivot);
    for (row, axis) in [(0x20, axis_a), (0x60, axis_b)] {
        let first = normalised(e, load_vec(e, axis.addr()));
        store_vec(e, me + row, first);
        let second = normalised(e, beside(first));
        store_vec(e, me + row + 0x10, second);
        store_vec(e, me + row + 0x20, cross(first, second));
    }
}
