use super::hkpballgun_geometry::notify_listeners_backwards;
use super::hkpballgun_geometry::queue_pop_front;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const QUEUE: u32 = 0x50;

const RELEASE_REFERENCE: u32 = 0x00c9_05b0;

// Typed from 00e46ea0
pub fn hkp_ball_gun_reset(e: &mut Engine, this: Ptr, world: u32) {
    let this = this.addr();
    // The exe passes the address of its own argument slot as the result slot.
    e.with_stack(4, |e, out| loop {
        let queue = e.mem.u32(this + QUEUE);
        if e.mem.u32(queue + 0x10) == 0 {
            break;
        }
        let body = queue_pop_front(e, queue);
        notify_listeners_backwards(e, this, 0x10, body);
        if e.mem.u32(body + 8) == world {
            typed_call!(
                FAMILY,
                0x00c9_1620,
                crate::havok::hkpworld_i::remove_entity(e, Ptr::new(world), out, Ptr::new(body))
            );
        }
        e.call(RELEASE_REFERENCE, &args![body]);
    });
}
