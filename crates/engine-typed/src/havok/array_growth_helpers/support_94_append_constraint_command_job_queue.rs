use engine_core::prelude::*;
use crate::havok::array_growth_helpers::support_94_a_full_array_is_grown_through_the_array_routine_first_scene::add_costs;

use crate::havok::array_growth_helpers::support_94_a_full_array_is_grown_through_the_array_routine_first_scene::push_command_pair;

use crate::havok::array_growth_helpers::support_94_a_full_array_is_grown_through_the_array_routine_first_scene::push_scheme_vector;

use crate::havok::array_growth_helpers::support_94_a_full_array_is_grown_through_the_array_routine_first_scene::scheme_of;

use crate::havok::array_growth_helpers::support_94_a_full_array_is_grown_through_the_array_routine_first_scene::vector_with_fill;

// Typed from 00d521b0
pub fn append_constraint_command(e: &mut Engine, this: Ptr, kind: u8, x: f32, y: f32) -> u32 {
    push_command_pair(e, this, 0x10, u32::from(kind));
    let lanes = vector_with_fill(e, x.to_bits(), y.to_bits());
    let old = push_scheme_vector(e, this, lanes);
    let scheme = scheme_of(e, this);
    add_costs(e, scheme, 0x40, 1, 1);
    old
}
