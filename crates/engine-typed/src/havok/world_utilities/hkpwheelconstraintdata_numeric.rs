use crate::havok::box_contacts::hkpballgun_geometry::load_vec;
use crate::havok::box_contacts::hkpballgun_geometry::store_vec;
use crate::havok::capsule_triangle_agent::copy_vec;
use crate::havok::collision_builders::hkpbuildjacobianfromatoms_sweep::store_bits;
use crate::havok::mesh_pools::sub_ps as subps;
use crate::havok::runtime_helpers::support_90_line_triangle_intersection_contact::cross;
use crate::havok::world_utilities::hkpwheelconstraintdata_group::normalise_into;
use crate::havok::world_utilities::hkpwheelconstraintdata_group::set_identity_basis;
use crate::havok::world_utilities::hkpwheelconstraintdata_group::write_perpendicular;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

fn normalise_constants(e: &Engine) -> [f32; 3] {
    [
        e.mem.f32(ZERO_F32),
        e.mem.f32(THREE_F32),
        e.mem.f32(HALF_F32),
    ]
}

const HALF_F32: u32 = 0x0101_6248;

const THREE_F32: u32 = 0x0101_7718;

const ZERO_F32: u32 = 0x0101_1d78;

// Typed from 00d4e5c0
#[allow(clippy::too_many_arguments)]
pub fn sets_up_the_world_space_data(
    e: &mut Engine,
    this: Ptr,
    transform_a: u32,
    transform_b: u32,
    pivot: u32,
    first: u32,
    axle: u32,
    second: u32,
) {
    let t = this.addr();
    let constants = normalise_constants(e);
    e.with_stack(0x40, |e, frame| {
        let f = frame.addr();
        let (first_local, second_local, scratch) = (f, f + 0x10, f + 0x20);
        normalise_into(e, constants, first, first_local);
        normalise_into(e, constants, second, second_local);
        for (output, transform) in [(t + 0x50, transform_a), (t + 0x90, transform_b)] {
            let moved = subps(load_vec(e, pivot), load_vec(e, transform + 0x30));
            store_vec(e, scratch, moved);
            typed_call!(
                FAMILY,
                0x004b_4ab0,
                crate::havok::maths::rows_times_vector(
                    e,
                    Ptr::new(output),
                    Ptr::new(transform),
                    Ptr::new(scratch)
                )
            );
        }
        set_identity_basis(e, t + 0x20);
        store_bits(e, scratch, [0; 4]);
        typed_call!(
            FAMILY,
            0x004b_4ab0,
            crate::havok::maths::rows_times_vector(
                e,
                Ptr::new(t + 0x60),
                Ptr::new(transform_b),
                Ptr::new(axle)
            )
        );
        write_perpendicular(e, t + 0x60, t + 0x70);
        normalise_into(e, constants, t + 0x70, t + 0x70);
        let perpendicular_cross = cross(load_vec(e, t + 0x60), load_vec(e, t + 0x70));
        store_vec(e, t + 0x80, perpendicular_cross);
        typed_call!(
            FAMILY,
            0x004b_4ab0,
            crate::havok::maths::rows_times_vector(
                e,
                Ptr::new(t + 0xd0),
                Ptr::new(transform_a),
                Ptr::new(first_local)
            )
        );
        typed_call!(
            FAMILY,
            0x004b_4ab0,
            crate::havok::maths::rows_times_vector(
                e,
                Ptr::new(t + 0x100),
                Ptr::new(transform_b),
                Ptr::new(first_local)
            )
        );
        copy_vec(e, t + 0x100, t + 0x140);
        typed_call!(
            FAMILY,
            0x004b_4ab0,
            crate::havok::maths::rows_times_vector(
                e,
                Ptr::new(t + 0xe0),
                Ptr::new(transform_a),
                Ptr::new(second_local)
            )
        );
        typed_call!(
            FAMILY,
            0x004b_4ab0,
            crate::havok::maths::rows_times_vector(
                e,
                Ptr::new(t + 0x110),
                Ptr::new(transform_b),
                Ptr::new(second_local)
            )
        );
        copy_vec(e, t + 0x110, t + 0x150);
        let upper = cross(load_vec(e, t + 0xd0), load_vec(e, t + 0xe0));
        store_vec(e, t + 0xf0, upper);
        let lower = cross(load_vec(e, t + 0x100), load_vec(e, t + 0x110));
        store_vec(e, t + 0x120, lower);
    });
}
