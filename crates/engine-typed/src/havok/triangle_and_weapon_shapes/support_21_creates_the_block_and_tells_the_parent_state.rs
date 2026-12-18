use crate::havok::actions::enter_scope;
use crate::havok::constraints_and_entities::bhkforcecontroller_agent::aligned_allocate;
use engine_core::prelude::*;

const BLOCK_SIZE: u32 = 0x70;

// Typed from 00cc2a00
pub fn creates_the_block_and_tells_the_parent(e: &mut Engine, this: u32, created: u32) -> u32 {
    let (word, saved) = enter_scope(e);
    let missing = e.mem.u32(this + 0xc) == 0;
    e.mem.set_u8(created, u8::from(missing));
    if missing {
        let block = aligned_allocate(e, BLOCK_SIZE);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_e0b0,
            crate::cell_refs::operations::tesobjectrefr_query_offset(e, crate::word_as(block))
        );
        e.mem.set_u32(this + 0xc, block);
        if e.mem.u32(this + 8) != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_ecb0,
                crate::havok::entity_simulation::bhkshapephantom_invoke_world_object_copy_cinfo(
                    e,
                    crate::word_as(this),
                    crate::word_as(block)
                )
            );
        }
    }
    let answer = e.mem.u32(this + 0xc);
    e.mem.set_u32(word, saved);
    answer
}
