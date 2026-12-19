use crate::havok::capsule_triangle_agent::copy_vec;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

use crate::havok::mesh_support::transpose_vertex_pairs::negated;

type Vec4 = [f32; 4];

// Typed from 00df9c40
pub fn appending_a_point_fills_the_three_arrays(e: &mut Engine, this: Ptr, vecs: Ptr) {
    let t = this.addr();
    let index = e.mem.u32(t + 0x6c);
    let offset = index << 4;
    let w = e.mem.u32(t + 0x68);
    copy_vec(e, vecs.addr(), w.wrapping_add(offset));
    let a = e.mem.u32(t + 0x60);
    copy_vec(e, vecs.addr() + 0x10, a.wrapping_add(offset));
    let b = e.mem.u32(t + 0x64);
    copy_vec(e, vecs.addr() + 0x20, b.wrapping_add(offset));
    e.mem.set_u32(t + 0x6c, index.wrapping_add(1));
}

// Typed from 00df9ef0
pub fn the_better_of_two_directions_is_kept(
    e: &mut Engine,
    this: Ptr,
    a: Ptr,
    b: Ptr,
    c: Ptr,
    d: Ptr,
) {
    // The word at +0x30 of the local record is never written by the callee
    // (`00df9b50` writes only +0, +0x10 and +0x20), so the exe copies a stack
    // word it never initialised into `c + 0x30` (at `00df9fa3`/`00df9fba`);
    // zeros stand in for it. Nothing reads it: the only caller (`00df9fe0`, three call
    // sites) hands `c` on to `00df9c40`, which copies only the first three
    // vectors, and `00df9fe0` has no other access to those records' +0x30 words.
    e.with_stack(0x60, |e, frame| {
        let negative = frame.addr();
        let first = frame.addr() + 0x10;
        let backwards = negated(e, load_vec(e, a.addr()));
        store_vec(e, negative, backwards);
        typed_call!(FAMILY,0x00df_9b50, crate::havok::sweep_record_helpers::support_102_the_support_point_of_the_difference_uses_both_shapes_vector::the_support_point_of_the_difference_uses_both_shapes(e, this, a, Ptr::new(first)));
        typed_call!(FAMILY,0x00df_9b50, crate::havok::sweep_record_helpers::support_102_the_support_point_of_the_difference_uses_both_shapes_vector::the_support_point_of_the_difference_uses_both_shapes(e, this, Ptr::new(negative), c));
        let reference = load_vec(e, b.addr());
        let direction = load_vec(e, a.addr());
        let first_result = load_vec(e, first);
        let first_distance = sum3(zip_with(
            zip_with(first_result, reference, |x, y| x - y),
            direction,
            |x, y| x * y,
        ));
        let second_result = load_vec(e, c.addr());
        let second_direction = load_vec(e, negative);
        let second_distance = sum3(zip_with(
            zip_with(second_result, reference, |x, y| x - y),
            second_direction,
            |x, y| x * y,
        ));
        if second_distance <= first_distance {
            for vec in 0..3 {
                copy_vec(e, first + 0x10 * vec, c.addr() + 0x10 * vec);
            }
            let word = e.mem.u32(first + 0x30);
            e.mem.set_u32(c.addr() + 0x30, word);
            e.mem.set_f32(d.addr(), x87_quiet(first_distance));
        } else {
            e.mem.set_f32(d.addr(), x87_quiet(second_distance));
        }
    });
}

use crate::havok::box_contacts::hkpballgun_geometry::load_vec;

use crate::havok::box_contacts::hkpballgun_geometry::store_vec;

use crate::havok::bv_tree_agent3::zip_with;

fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
