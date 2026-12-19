use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn notify_phantoms(e: &mut Engine, listener: u32, world: u32, slot: u32) {
    if e.mem.i32(world.wrapping_add(0x114)) <= 0 {
        return;
    }
    let mut index = 0u32;
    loop {
        let list = e.mem.u32(world.wrapping_add(0x110));
        let phantom = e.mem.u32(list.wrapping_add(index.wrapping_mul(4)));
        e.vcall(listener, slot, &args![phantom]);
        index = index.wrapping_add(1);
        if (index as i32) >= e.mem.i32(world.wrapping_add(0x114)) {
            break;
        }
    }
}

// Typed from 00d66250
pub fn removes_the_listeners_and_notifies_slot_8(e: &mut Engine, this: Ptr, world: Ptr) {
    let at = this.addr();
    let world = world.addr();
    let first = if at != 0 { at.wrapping_add(0x28) } else { 0 };
    typed_call!(
        FAMILY,
        0x00c9_17f0,
        crate::havok::hkpworld_a::null_phantom_listener(e, Ptr::new(world), first)
    );
    let second = if at != 0 { at.wrapping_add(0x2c) } else { 0 };
    typed_call!(
        FAMILY,
        0x00c9_18e0,
        crate::havok::hkpworld_b::remove_world_post_simulation_listener(e, Ptr::new(world), second)
    );
    notify_phantoms(e, at.wrapping_add(0x28), world, 8);
}

// Typed from 00d662c0
pub fn adds_the_listeners_and_notifies_slot_4(e: &mut Engine, this: Ptr, world: Ptr) {
    let at = this.addr();
    let world = world.addr();
    let first = if at != 0 { at.wrapping_add(0x28) } else { 0 };
    typed_call!(
        FAMILY,
        0x00c9_3860,
        crate::havok::hkpworld_b::push_phantom_listener(e, Ptr::new(world), first)
    );
    let second = if at != 0 { at.wrapping_add(0x2c) } else { 0 };
    typed_call!(
        FAMILY,
        0x00c9_3920,
        crate::havok::hkpworld_b::add_world_post_simulation_listener(e, Ptr::new(world), second)
    );
    notify_phantoms(e, at.wrapping_add(0x28), world, 4);
}
