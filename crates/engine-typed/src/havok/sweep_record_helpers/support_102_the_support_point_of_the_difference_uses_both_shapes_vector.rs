use engine_core::prelude::*;
type Vec4 = [f32; 4];

use crate::havok::mesh_support::transpose_vertex_pairs::negated;

// Typed from 00df9b50
pub fn the_support_point_of_the_difference_uses_both_shapes(
    e: &mut Engine,
    this: Ptr,
    vec: Ptr,
    out: Ptr,
) {
    let t = this.addr();
    let shape_a = e.mem.u32(t + 0x54);
    e.vcall(shape_a, 0x38, &args![vec, out.addr() + 0x10]);
    let backwards = negated(e, load_vec(e, vec.addr()));
    let c0 = load_vec(e, t);
    let c1 = load_vec(e, t + 0x10);
    let c2 = load_vec(e, t + 0x20);
    let c3 = load_vec(e, t + 0x30);
    let row_x = [c0[0], c1[0], c2[0], c2[1]];
    let row_y = [c0[1], c1[1], c2[1], c2[3]];
    let row_z = [c0[2], c1[2], c2[2], c2[3]];
    let turned: Vec4 = std::array::from_fn(|lane| {
        (backwards[1] * row_y[lane] + backwards[0] * row_x[lane]) + backwards[2] * row_z[lane]
    });
    let shape_b = e.mem.u32(t + 0x58);
    e.with_stack(0x10, |e, tmp| {
        store_vec(e, tmp.addr(), turned);
        e.vcall(shape_b, 0x38, &args![tmp, out.addr() + 0x20]);
    });
    let b = load_vec(e, out.addr() + 0x20);
    let moved: Vec4 = std::array::from_fn(|lane| {
        (b[1] * c1[lane] + b[0] * c0[lane]) + (b[2] * c2[lane] + c3[lane])
    });
    let a = load_vec(e, out.addr() + 0x10);
    store_vec(e, out.addr(), zip_with(a, moved, |x, y| x - y));
}

use crate::havok::box_contacts::hkpballgun_geometry::store_vec;

use crate::havok::box_contacts::hkpballgun_geometry::load_vec;

use crate::havok::bv_tree_agent3::zip_with;
