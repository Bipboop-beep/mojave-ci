use super::HkDebugDisplay;
use engine_core::prelude::*;

const SLOT_DISPLAY_LINE: u32 = 0x24;

use crate::havok::bv_tree_agent3::zip_with;

// Typed from 00c98820
pub fn the_offset_line_draws_from_the_start_to_the_sum_without_the_lock(
    e: &mut Engine,
    this: Ptr<HkDebugDisplay>,
    start: u32,
    offset: u32,
    colour: u32,
    id_a: u32,
    id_b: u32,
) {
    e.with_stack(0x40, |e, block| {
        let sum_at = (block.addr() + 0xf) & !0xf;
        let sum = zip_with(load_vec(e, start), load_vec(e, offset), |a, b| a + b);
        store_vec(e, sum_at, sum);
        let mut index = 0i32;
        while e.get(this, HkDebugDisplay::handlerCount) > index {
            let handlers = e.get(this, HkDebugDisplay::handlers).addr();
            let handler = e
                .mem
                .u32(handlers.wrapping_add((index as u32).wrapping_mul(4)));
            e.vcall(
                handler,
                SLOT_DISPLAY_LINE,
                &args![start, sum_at, colour, id_a, id_b],
            );
            index = index.wrapping_add(1);
        }
    });
}

use crate::havok::box_contacts::hkpballgun_geometry::load_vec;

use crate::havok::box_contacts::hkpballgun_geometry::store_vec;
