use crate::havok::runtime_helpers::support_90_a_missing_modifier_is_made_and_filled_on_either_side_2_forward::set_vector_pair;
use engine_core::prelude::*;

// Typed from 00cdf850
pub fn an_existing_modifier_is_updated_in_place(
    e: &mut Engine,
    first_object: u32,
    side: u32,
    _unused_2: u32,
    second_object: u32,
    first_vector: Ptr,
    second_vector: Ptr,
) {
    set_vector_pair(
        e,
        0x18,
        first_object,
        side,
        second_object,
        first_vector.addr(),
        second_vector.addr(),
    );
}
