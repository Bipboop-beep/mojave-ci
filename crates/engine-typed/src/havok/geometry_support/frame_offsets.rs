use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

fn frames(e: &Engine, world: u32, body: u32) -> (u32, u32) {
    let bodies = e.mem.u32(world.wrapping_add(0x38));
    let count = e.mem.u32(world.wrapping_add(0x3c));
    let last = e
        .mem
        .u32(bodies.wrapping_add(count.wrapping_mul(4)).wrapping_sub(4));
    (object_frame(e, last), object_frame(e, body))
}

fn object_frame(e: &Engine, object: u32) -> u32 {
    let base = object.wrapping_add(0x10);
    if e.mem.u8(base.wrapping_add(0x18)) == 1 {
        let offset = i32::from(e.mem.i8(base.wrapping_add(0x10)));
        (offset as u32).wrapping_add(base)
    } else {
        0
    }
}

// Typed from 00e5b3a0
pub fn frames_follow_the_flag_and_the_signed_offset(
    e: &mut Engine,
    world: u32,
    body: u32,
    position: u32,
) {
    let object = e.mem.u32(world.wrapping_add(0xc));
    let (last_frame, body_frame) = frames(e, world, body);
    e.with_stack(0x20, |e, vectors| {
        let first = vectors.addr();
        let second = first.wrapping_add(0x10);
        typed_call!(
            FAMILY,
            0x00c7_f690,
            crate::havok::vector_geometry::set_transformed_inverse_pos(
                e,
                Ptr::new(first),
                Ptr::new(last_frame.wrapping_add(0xf0)),
                Ptr::new(position)
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f690,
            crate::havok::vector_geometry::set_transformed_inverse_pos(
                e,
                Ptr::new(second),
                Ptr::new(body_frame.wrapping_add(0xf0)),
                Ptr::new(position)
            )
        );
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d5_3d30, crate::havok::box_contacts::hkpballsocketchaindata_dispatch::push_pair_copies_both_vectors_after_the_last_element(e,crate::word_as(object),crate::word_as(first),crate::word_as(second)));
    });
    typed_call!(FAMILY,0x00dd_04d0, crate::havok::constraint_tools::hkpconstraintchaininstance_sdk::adding_an_entity_also_fills_a_free_base_slot_while_the_chain_is_short(e, Ptr::new(world), Ptr::new(body)));
}

// Typed from 00e5b440
pub fn the_extended_version_also_combines_the_frames(
    e: &mut Engine,
    world: u32,
    body: u32,
    position: u32,
    first: u32,
    second: u32,
    third: u32,
) {
    let object = e.mem.u32(world.wrapping_add(0xc));
    let (last_frame, body_frame) = frames(e, world, body);
    e.with_stack(0x30, |e, vectors| {
        let first_vector = vectors.addr();
        let second_vector = first_vector.wrapping_add(0x10);
        let third_vector = first_vector.wrapping_add(0x20);
        typed_call!(
            FAMILY,
            0x00c7_f690,
            crate::havok::vector_geometry::set_transformed_inverse_pos(
                e,
                Ptr::new(first_vector),
                Ptr::new(last_frame.wrapping_add(0xf0)),
                Ptr::new(position)
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f690,
            crate::havok::vector_geometry::set_transformed_inverse_pos(
                e,
                Ptr::new(second_vector),
                Ptr::new(body_frame.wrapping_add(0xf0)),
                Ptr::new(position)
            )
        );
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x00c7_4ac0,
            crate::animation::bhk_blend::relative_rotation(
                e,
                crate::word_as(third_vector),
                crate::word_as(body_frame.wrapping_add(0x160)),
                crate::word_as(last_frame.wrapping_add(0x160))
            )
        );
        typed_call!(
            FAMILY,
            0x00e3_b850,
            crate::havok::geometry_vectors::hkppoweredchaindata_update_array_reserve_more(
                e,
                Ptr::new(object),
                first_vector,
                second_vector,
                third_vector,
                first,
                second,
                third
            )
        );
    });
    typed_call!(FAMILY,0x00dd_04d0, crate::havok::constraint_tools::hkpconstraintchaininstance_sdk::adding_an_entity_also_fills_a_free_base_slot_while_the_chain_is_short(e, Ptr::new(world), Ptr::new(body)));
}
