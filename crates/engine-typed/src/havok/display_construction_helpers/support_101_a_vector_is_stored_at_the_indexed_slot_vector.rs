use engine_core::prelude::*;

use crate::havok::display_construction_helpers::support_101_a_block_step_runs_the_helpers_in_order_and_clamps_six_floats_scene::movaps;

use crate::havok::display_construction_helpers::support_101_a_block_step_runs_the_helpers_in_order_and_clamps_six_floats_scene::store_xmm;

// Typed from 00df30f0
pub fn a_vector_is_stored_at_the_indexed_slot(e: &mut Engine, vector: Ptr, index: u32, base: Ptr) {
    let value = movaps(e, vector.addr());
    store_xmm(e, base.addr().wrapping_add(index << 4), value);
}
