use crate::havok::box_contacts::hkpballgun_geometry::store_vec;
use crate::havok::capsule_triangle_agent::copy_vec;
use engine_core::prelude::*;
const INERTIA: u32 = 0x20;

const MASS: u32 = 4;

fn scale_rows(e: &mut Engine, matrix: u32, factor: f32) {
    e.with_stack(0x10, |e, vector| {
        store_vec(e, vector.addr(), [factor, 0.0, 0.0, 0.0]);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_4c70, crate::havok::matrix_and_memory_ops::hkmatrix3_sdk::columns_scaled_by_lane_zero_of_a_vector(e,crate::word_as(Ptr::<()>::new(matrix)),crate::word_as(vector)));
    });
}

// Typed from 00cebdf0
pub fn rows_are_copied_and_scaled_by_the_mass_ratio(
    e: &mut Engine,
    source: Ptr,
    mass: f32,
    destination: Ptr,
) {
    let (s, base) = (source.addr(), destination.addr() + 0x50);
    let scale = f32::from_bits(x87_store32(x87_div(
        x87_load32(mass.to_bits()),
        x87_m32(e.mem.u32(s + 4)),
    )));
    e.mem.set_f32(base + 0x40, x87_quiet(mass));
    for (from, to) in [(0x10, 0x30), (0x20, 0), (0x30, 0x10), (0x40, 0x20)] {
        copy_vec(e, s + from, base + to);
    }
    scale_rows(e, base, scale);
}

// Typed from 00cebfd0
pub fn scaling_a_record_scales_its_mass_and_rows(e: &mut Engine, props: Ptr, scale: f32) {
    let p = props.addr();
    e.mem.set_u32(
        p + MASS,
        x87_mul_store32(scale.to_bits(), e.mem.u32(p + MASS)),
    );
    scale_rows(e, p + INERTIA, scale);
}

// Typed from 00cecc90
pub fn a_record_is_given_a_new_mass_and_its_rows(e: &mut Engine, this: Ptr, mass: f32) {
    let t = this.addr();
    let quiet = x87_quiet_bits(mass.to_bits());
    let scale = f32::from_bits(x87_store32(x87_div(
        x87_load32(mass.to_bits()),
        x87_m32(e.mem.u32(t + MASS)),
    )));
    e.mem.set_u32(t + MASS, quiet);
    scale_rows(e, t + INERTIA, scale);
}
