use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const TAKE_DOWN_WORLD_RECORD: u32 = 0x00d6_5750;

use crate::havok::world_slot_helpers::support_95_keeps_a_record_and_replays_every_entity_scene::remove_record;

// Typed from 00d65f70
pub fn runs_for_each_world_on_this_minus_8(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    let mut container = e.mem.u32(at.wrapping_add(0x1c));
    if container == 0 || e.mem.i32(container.wrapping_add(0x70)) <= 0 {
        return;
    }
    let mut index = 0u32;
    loop {
        let worlds = e.mem.u32(container.wrapping_add(0x6c));
        let world = e.mem.u32(worlds.wrapping_add(index.wrapping_mul(4)));
        typed_call!(FAMILY,0x00d6_5970, crate::havok::contact_storage::hkpshapedisplayviewer_utility::registration_registers_the_listeners_and_announces_the_bodies(e, Ptr::new(at.wrapping_sub(8)), Ptr::new(world)));
        container = e.mem.u32(at.wrapping_add(0x1c));
        index = index.wrapping_add(1);
        if (index as i32) >= e.mem.i32(container.wrapping_add(0x70)) {
            break;
        }
    }
}

// Typed from 00d65fc0
pub fn takes_a_record_down_through(e: &mut Engine, this: Ptr, index: i32) {
    remove_record(e, this, index, TAKE_DOWN_WORLD_RECORD);
}
