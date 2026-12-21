use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d68fc0
pub fn init_adds_each_world_of_the_context_to_the_viewer_before_it(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    let context = e.mem.u32(this.wrapping_add(0x1c));
    if context == 0 || e.mem.i32(context + 0x70) <= 0 {
        return;
    }
    let mut index = 0u32;
    loop {
        let context = e.mem.u32(this.wrapping_add(0x1c));
        let data = e.mem.u32(context + 0x6c);
        let world = e.mem.u32(data + index * 4);
        typed_call!(FAMILY,0x00d6_8e60, crate::havok::axis_selection_helpers::support_96_add_world_registers_listeners_keeps_a_record_and_announces_every_entity_dispatch::add_world_registers_listeners_keeps_a_record_and_announces_every_entity(e, Ptr::<()>::new(this.wrapping_sub(8)), world));
        let context = e.mem.u32(this.wrapping_add(0x1c));
        index = index.wrapping_add(1);
        if (index as i32) >= e.mem.i32(context + 0x70) {
            break;
        }
    }
}
