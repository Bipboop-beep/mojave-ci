use super::hkphingeconstraintdata_scene::beside;
use crate::havok::animation_tracks::cross;
use crate::havok::box_contacts::hkpballgun_geometry::load_vec;
use crate::havok::box_contacts::hkpballsocketchaindata_chain_jacobian::store_vec;
use crate::havok::mesh_geometry::normalised;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

pub(in crate::havok) fn rotate_rows(
    e: &mut Engine,
    this: u32,
    transforms: [Ptr; 2],
    pivot: Ptr,
    rows: [u32; 3],
) {
    for (offset, transform) in [(0x20, transforms[0]), (0x60, transforms[1])] {
        for (n, row) in rows.into_iter().enumerate() {
            let target =
                this + offset + 0x10 * u32::try_from(n).expect("index fits in a game word");
            typed_call!(
                FAMILY,
                0x004b_4ab0,
                crate::havok::maths::rows_times_vector(
                    e,
                    Ptr::new(target),
                    transform,
                    Ptr::new(row)
                )
            );
        }
        typed_call!(
            FAMILY,
            0x00c7_f690,
            crate::havok::vector_geometry::set_transformed_inverse_pos(
                e,
                Ptr::new(this + offset + 0x30),
                transform,
                pivot
            )
        );
    }
}

// Typed from 00cbe240
pub fn the_unnamed_setter_rotates_the_axis_and_the_two_built(
    e: &mut Engine,
    this: Ptr,
    transform_a: Ptr,
    transform_b: Ptr,
    pivot: Ptr,
    axis: Ptr,
) {
    let me = this.addr();
    let axis_vec = load_vec(e, axis.addr());
    let second = normalised(e, beside(axis_vec));
    let third = cross(axis_vec, second);
    // The two vectors live in the frame (`esp + 0x20` and `esp + 0x30`).
    e.with_stack(0x20, |e, frame| {
        let second_at = frame.addr();
        let third_at = frame.addr() + 0x10;
        store_vec(e, second_at, second);
        store_vec(e, third_at, third);
        rotate_rows(
            e,
            me,
            [transform_a, transform_b],
            pivot,
            [axis.addr(), second_at, third_at],
        );
    });
}
