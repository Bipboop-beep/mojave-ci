use super::hkpballsocketchaindata_chain_jacobian::load_vec;
use super::hkpboxboxcollisiondetection_box_axes::cmpltps;
use super::hkpboxboxcollisiondetection_box_axes::movmskps;
use engine_core::prelude::*;

// Typed from 00db1d90
#[allow(clippy::too_many_arguments)] // The registered ABI takes nine arguments.
pub fn runs_the_helper_for_the_four_side_combinations(
    e: &mut Engine,
    this: Ptr,
    manifold: Ptr,
    axis_a: u32,
    axis_b: u32,
    selector_a: u32,
    selector_b: u32,
    vector_a: Ptr,
    vector_b: Ptr,
    threshold: f32,
) {
    let mut a = load_vec(e, vector_a.addr());
    let mut b = load_vec(e, vector_b.addr());
    a[axis_a as usize] = 1.0;
    b[axis_b as usize] = 1.0;
    let negative_a = movmskps(cmpltps(a, [0.0; 4]));
    let negative_b = movmskps(cmpltps(b, [0.0; 4]));
    let first = (((negative_a.to_le_bytes()[0]) | 0xf8) << 4) | axis_a.to_le_bytes()[0];
    let second = (((!negative_b).to_le_bytes()[0] & 7) << 4).wrapping_add(axis_b.to_le_bytes()[0]);
    let side = |selector: u32| {
        if selector == 0 {
            0
        } else {
            u32::from(selector != 1) + 1
        }
    };
    let flip_a = (1u32 << (side(selector_a) + 4)).to_le_bytes()[0];
    let flip_b = (1u32 << (side(selector_b) + 4)).to_le_bytes()[0];
    let threshold = x87_quiet(threshold);
    e.with_stack(4, |e, entry| {
        let entry = entry.addr();
        e.mem.set_u32(entry, 0);
        e.mem.set_u8(entry, first);
        e.mem.set_u8(entry + 1, second);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00db_1990, crate::havok::box_contacts::hkpboxboxcollisiondetection_box_axes::add_additional_edge_helper(e,crate::word_as(this),crate::word_as(manifold),crate::word_as(entry),crate::word_as(threshold)));
        let flipped = e.mem.u8(entry) ^ flip_a;
        e.mem.set_u8(entry, flipped);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00db_1990, crate::havok::box_contacts::hkpboxboxcollisiondetection_box_axes::add_additional_edge_helper(e,crate::word_as(this),crate::word_as(manifold),crate::word_as(entry),crate::word_as(threshold)));
        let flipped = e.mem.u8(entry + 1) ^ flip_b;
        e.mem.set_u8(entry + 1, flipped);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00db_1990, crate::havok::box_contacts::hkpboxboxcollisiondetection_box_axes::add_additional_edge_helper(e,crate::word_as(this),crate::word_as(manifold),crate::word_as(entry),crate::word_as(threshold)));
        let flipped = e.mem.u8(entry) ^ flip_a;
        e.mem.set_u8(entry, flipped);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00db_1990, crate::havok::box_contacts::hkpboxboxcollisiondetection_box_axes::add_additional_edge_helper(e,crate::word_as(this),crate::word_as(manifold),crate::word_as(entry),crate::word_as(threshold)));
    });
}
