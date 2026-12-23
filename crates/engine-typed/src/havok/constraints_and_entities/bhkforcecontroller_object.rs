use crate::havok::constraints_and_entities::bhkforcecontroller_agent::create_controller;
use engine_core::prelude::*;

// Typed from 00cb96c0
pub fn bhk_force_controller_create_clone(e: &mut Engine, this: Ptr, context: u32) -> u32 {
    let clone = create_controller(e);
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_cfe0, crate::nimain::time_controller::copy_members(e, crate::word_as(this), crate::word_as(clone), crate::word_as(context)); words this, clone, context);
    for lane in 0..4 {
        let word = e.mem.u32(this.addr() + 0x40 + 4 * lane);
        e.mem.set_u32(clone + 0x40 + 4 * lane, word);
    }
    let time = x87_quiet_bits(e.mem.u32(this.addr() + 0x50));
    e.mem.set_u32(clone + 0x50, time);
    clone
}
