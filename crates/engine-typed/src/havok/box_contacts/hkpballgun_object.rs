use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const QUEUE: u32 = 0x50;

const RELEASE_REFERENCE: u32 = 0x00c9_05b0;

fn notify_listeners_backwards(e: &mut Engine, this: u32, slot: u32, body: u32) {
    let mut index = e.mem.i32(this + LISTENER_COUNT).wrapping_sub(1);
    while index >= 0 {
        let array = e.mem.u32(this + LISTENERS);
        let listener = e.mem.u32(array + (index as u32).wrapping_mul(4));
        e.vcall(listener, slot, &args![body]);
        index = index.wrapping_sub(1);
    }
}

fn queue_pop_front(e: &mut Engine, queue: u32) -> u32 {
    let head = e.mem.u32(queue + 8);
    let data = e.mem.u32(queue);
    let body = e.mem.u32(data + head * 4);
    let head = head.wrapping_add(1);
    e.mem.set_u32(queue + 8, head);
    if head == e.mem.u32(queue + 4) {
        e.mem.set_u32(queue + 8, 0);
    }
    let count = e.mem.u32(queue + 0x10).wrapping_sub(1);
    e.mem.set_u32(queue + 0x10, count);
    body
}

const LISTENERS: u32 = 0x14;

const LISTENER_COUNT: u32 = 0x18;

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
