use engine_core::prelude::*;
type Vec4 = [f32; 4];

pub(in crate::havok) fn axis_sums(e: &Engine, data: u32, index: u32) -> (f32, f32) {
    let a = table_entry(e, TABLE_A, index);
    let b = table_entry(e, TABLE_B, index);
    let axis = load_vec(e, slot(data, a, 5));
    let sum_b = sum3(mul(load_vec(e, slot(data, b, 8)), axis));
    let sum_a = sum3(mul(load_vec(e, slot(data, a, 8)), axis));
    (sum_b, sum_a)
}

const TABLE_A: u32 = 0x011b_5a90;

const TABLE_B: u32 = 0x011b_5a94;

pub(in crate::havok) fn slot(base: u32, index: u32, bias: u32) -> u32 {
    base.wrapping_add(index.wrapping_add(bias) << 4)
}

pub(in crate::havok) fn table_entry(e: &Engine, base: u32, index: u32) -> u32 {
    e.mem.u32(base.wrapping_add(index.wrapping_mul(4)))
}

use crate::havok::gsk_contacts::hkpgskagentutil_contact_queries::load_vec;

fn sum3(lanes: Vec4) -> f32 {
    lanes[2] + (lanes[1] + lanes[0])
}

// Typed from 00d50450
pub fn passes_the_two_axis_sums_to_the_arc_tangent(e: &mut Engine, base: Ptr, index: u32) -> f64 {
    let (first, second) = axis_sums(e, base.addr(), index);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_ff80, crate::havok::matrix_and_memory_ops::hkmathtypes_computation::hk_math_atan2f_approximation(e,crate::word_as(first.to_bits()),crate::word_as(second.to_bits())); registers first.to_bits(), second.to_bits())
        .f64()
}

use crate::havok::bv_tree_agent3::zip_with;

fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
