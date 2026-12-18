use super::continuous_impact_havok::copy_vector;
use super::hkpconstraintutils_dispatch::store_lanes;
use crate::havok::box_contacts::hkpboxboxagent_collection::rounded;
use crate::havok::data_objects::lanes_op;
use crate::havok::data_objects::load_lanes;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

fn add_lanes(a: f32, b: f32) -> f32 {
    a + b
}

fn mul(a: f32, b: f32) -> f32 {
    a * b
}

fn transpose_rows(rows: [Lanes; 3]) -> [Lanes; 3] {
    let [row0, row1, row2] = rows;
    [
        [row0[0], row1[0], row2[0], row2[1]],
        [row0[1], row1[1], row2[1], row2[3]],
        [row0[2], row1[2], row2[2], row2[3]],
    ]
}

type Lanes = [u32; 4];

// Typed from 00db4b50
pub fn collide_init_matrices(e: &mut Engine, state: Ptr, fraction: u32, out: Ptr) {
    let state = state.addr();
    let out = out.addr();
    let times = e.mem.u32(state + 0x40);
    let first_body = e.mem.u32(state);
    let span_value = rounded(x87_load32(e.mem.u32(times + 8)) * x87_load32(fraction));
    let span = x87_quiet_bits(store_float(span_value));
    let start = x87_quiet_bits(e.mem.u32(times));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_1710, crate::havok::strings_and_transforms::hkswepttransformutil_manifold::hk_swept_transform_util_lerp2_ha(e,crate::word_as(first_body + 0x40),crate::word_as(start),crate::word_as(span),crate::word_as(out)));
    let second_body = e.mem.u32(state + 4);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_1710, crate::havok::strings_and_transforms::hkswepttransformutil_manifold::hk_swept_transform_util_lerp2_ha(e,crate::word_as(second_body + 0x40),crate::word_as(start),crate::word_as(span),crate::word_as(out + 0x40)));
    typed_call!(
        FAMILY,
        0x00cb_22f0,
        crate::havok::maths::set_mul_inverse_mul(
            e,
            Ptr::new(out + 0x80),
            Ptr::new(out),
            Ptr::new(out + 0x40)
        )
    );
    typed_call!(
        FAMILY,
        0x00c7_f700,
        crate::havok::maths::set_rotated_dir(
            e,
            Ptr::new(out + 0xc0),
            Ptr::new(out + 0x80),
            Ptr::new(state + 0x20)
        )
    );
    typed_call!(
        FAMILY,
        0x00c7_f640,
        crate::havok::maths::set_transformed_pos(
            e,
            Ptr::new(out + 0xd0),
            Ptr::new(out + 0x80),
            Ptr::new(state + 0x30)
        )
    );
    let offset = x87_quiet_bits(e.mem.u32(state + 0x14)) ^ 0x8000_0000;
    e.mem.set_u32(out + 0xcc, offset);
    let first_body = e.mem.u32(state);
    copy_vector(e, first_body + 0x80, out + 0x110);

    // The three rows transposed into columns.
    let rows = [0, 0x10, 0x20].map(|row| load_lanes(e, out + row));
    let columns = transpose_rows(rows);
    for row in 0..2 {
        let v = load_lanes(e, state + 0x60 + 0x10 * row);
        let spread = |lane: usize| [v[lane]; 4];
        let from_y = lanes_op(spread(1), columns[1], mul);
        let from_x = lanes_op(spread(0), columns[0], mul);
        let sum = lanes_op(from_y, from_x, add_lanes);
        let from_z = lanes_op(spread(2), columns[2], mul);
        store_lanes(e, out + 0xf0 + 0x10 * row, lanes_op(sum, from_z, add_lanes));
    }
    let second_body = e.mem.u32(state + 4);
    typed_call!(
        FAMILY,
        0x00c7_f640,
        crate::havok::maths::set_transformed_pos(
            e,
            Ptr::new(out + 0x120),
            Ptr::new(out + 0x80),
            Ptr::new(second_body + 0x80)
        )
    );
    typed_call!(
        FAMILY,
        0x004b_4ab0,
        crate::havok::maths::rows_times_vector(
            e,
            Ptr::new(out + 0xe0),
            Ptr::new(out),
            Ptr::new(state + 0x50)
        )
    );
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
