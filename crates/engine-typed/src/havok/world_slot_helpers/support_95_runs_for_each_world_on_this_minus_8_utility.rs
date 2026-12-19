use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d647b0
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
        typed_call!(FAMILY,0x00d6_4650, crate::havok::world_slot_helpers::support_95_keeps_a_record_and_replays_every_entity_scene::keeps_a_record_and_replays_every_entity(e, Ptr::<()>::new(at.wrapping_sub(8)), Ptr::new(world)));
        container = e.mem.u32(at.wrapping_add(0x1c));
        index = index.wrapping_add(1);
        if (index as i32) >= e.mem.i32(container.wrapping_add(0x70)) {
            break;
        }
    }
}
