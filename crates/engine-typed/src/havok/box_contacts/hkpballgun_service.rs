use super::hkpballgun_geometry::notify_listeners_backwards;
use super::hkpballgun_geometry::queue_pop_front;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BALL_GUN_VTABLE: u32 = 0x010e_c174;

const QUEUE: u32 = 0x50;

const RELEASE_REFERENCE: u32 = 0x00c9_05b0;

pub(in crate::havok) fn deallocate(e: &mut Engine, block: u32, size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.vcall(allocator, 8, &args![block, size]);
}

// Typed from 00e47020
pub fn hkp_ball_gun_destruct(e: &mut Engine, this: Ptr) {
    let gun = this.addr();
    e.mem.set_u32(gun, BALL_GUN_VTABLE);
    e.with_stack(4, |e, out| loop {
        let queue = e.mem.u32(gun + QUEUE);
        if e.mem.u32(queue + 0x10) == 0 {
            break;
        }
        let body = queue_pop_front(e, queue);
        notify_listeners_backwards(e, gun, 0x10, body);
        let world = e.mem.u32(body + 8);
        if world != 0 {
            typed_call!(
                FAMILY,
                0x00c9_1620,
                crate::havok::hkpworld_i::remove_entity(e, Ptr::new(world), out, Ptr::new(body))
            );
        }
        e.call(RELEASE_REFERENCE, &args![body]);
    });
    let queue = e.mem.u32(gun + QUEUE);
    if queue != 0 {
        typed_call!(
            FAMILY,
            0x00e4_7390,
            crate::havok::components::queue_release_storage(e, Ptr::new(queue))
        );
        deallocate(e, queue, 0x14);
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00e4_66e0, crate::havok::extended_mesh_and_constraints::hkpfirstpersongun_scene::hkp_first_person_gun_destructor(e,crate::word_as(this)));
}
