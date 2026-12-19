use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use std::cmp::Ordering;
type Vec4 = [f32; 4];

const BASIS: u32 = 0x60;

const NORMAL_ROW: u32 = 0xa2;

const PIVOT_A: u32 = 0x50;

const PIVOT_B: u32 = 0x90;

fn complete_basis(e: &mut Engine, data: u32, index: u32) -> u32 {
    let normal = data + BASIS + 0x10 * index;
    let quiet: [f32; 3] = [0, 1, 2].map(|lane| x87_quiet(e.mem.f32(normal + 4 * lane)));
    let magnitude = quiet.map(f32::abs);
    let greater = |a: f32, b: f32| a.partial_cmp(&b) == Some(Ordering::Greater);
    let (smallest, mut chosen, other) = if greater(magnitude[0], magnitude[1]) {
        (magnitude[1], 1usize, 0usize)
    } else {
        (magnitude[0], 0usize, 1usize)
    };

    if !greater(smallest, magnitude[2]) {
        chosen = 2;
    }
    let row = data + BASIS + 0x10 * ((index + 1) % 3);
    let mut perpendicular = [0.0f32; 4];
    perpendicular[other] = quiet[chosen];
    perpendicular[chosen] = -quiet[other];
    store_vec(e, row, perpendicular);
    let inverse = inverse_length(
        e,
        sum3(zip_with(perpendicular, perpendicular, |a, b| a * b)),
    );
    let unit = zip_with([inverse; 4], perpendicular, |a, b| a * b);
    store_vec(e, row, unit);
    let normal_vector = load_vec(e, normal);
    let unit = load_vec(e, row);
    store_vec(
        e,
        data + BASIS + 0x10 * ((index + 2) % 3),
        cross_yzx(normal_vector, unit),
    );
    index.div_ceil(3)
}

fn reset_rotation(e: &mut Engine, data: u32) {
    for row in 0..3 {
        store_vec(e, data + ROTATION + 0x10 * row, [0.0; 4]);
        e.mem.set_f32(data + ROTATION + 0x10 * row + 4 * row, 1.0);
    }
}

const ROTATION: u32 = 0x20;

use crate::havok::path_and_plane_constraints::hkppointtopathconstraintdata_callback::cross_yzx;

use crate::havok::ragdoll::inverse_length;

// Typed from 00d847c0
pub fn world_space_variant_transforms_the_pivot_twice_and_rotates_the_normal(
    e: &mut Engine,
    this: Ptr,
    transform_a: u32,
    transform_b: u32,
    pivot: u32,
    normal: u32,
) -> u32 {
    let data = this.addr();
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
    reset_rotation(e, data);
    let index = u32::from(e.mem.u8(data + NORMAL_ROW));
    typed_call!(
        FAMILY,
        0x004b_4ab0,
        crate::havok::maths::rows_times_vector(
            e,
            Ptr::new(data + BASIS + 0x10 * index),
            Ptr::new(transform_b),
            Ptr::new(normal)
        )
    );
    complete_basis(e, data, index)
}

use crate::havok::box_contacts::hkpballgun_geometry::load_vec;

use crate::havok::box_contacts::hkpballgun_geometry::store_vec;

use crate::havok::bv_tree_agent3::zip_with;

fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
