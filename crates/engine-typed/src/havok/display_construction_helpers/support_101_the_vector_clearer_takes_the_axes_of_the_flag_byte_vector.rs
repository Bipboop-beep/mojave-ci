use engine_core::prelude::*;
use crate::havok::display_construction_helpers::support_101_a_block_step_runs_the_helpers_in_order_and_clamps_six_floats_scene::store_xmm;

// Typed from 00df07c0
pub fn the_vector_clearer_takes_the_axes_of_the_flag_byte(e: &mut Engine, flags: Ptr, block: Ptr) {
    if e.mem.u8(flags.addr()) == 0 {
        return;
    }
    let mut shift = 0u32;
    let mut cursor = block.addr().wrapping_add(0x90);
    while shift < 6 {
        let byte = e.mem.u8(flags.addr());
        if (byte >> shift) & 3 != 0 {
            store_xmm(e, cursor.wrapping_sub(0x60), [0.0; 4]);
            store_xmm(e, cursor, [0.0; 4]);
        }
        shift += 2;
        cursor = cursor.wrapping_add(0x10);
    }
}
