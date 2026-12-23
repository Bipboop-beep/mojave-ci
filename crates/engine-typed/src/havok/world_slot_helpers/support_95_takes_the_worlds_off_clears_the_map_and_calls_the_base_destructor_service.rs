use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const ENTITY_LISTENER_BASE_VTABLE: u32 = 0x0102_f13c;

const POST_SIMULATION_LISTENER_BASE_VTABLE: u32 = 0x010c_cf7c;

const THIRD_LISTENER_BASE_VTABLE: u32 = 0x0104_dd7c;

const VTABLE_FILTER: u32 = 0x010d_1e3c;

const VTABLE_FIRST_LISTENER: u32 = 0x010d_1e1c;

const VTABLE_PROCESS: u32 = 0x010d_1e4c;

const VTABLE_SECOND_LISTENER: u32 = 0x010d_1e0c;

const VTABLE_THIRD_LISTENER: u32 = 0x010d_1df0;

const VTABLE_VIEWER: u32 = 0x010d_1e6c;

// Typed from 00d67fa0
pub fn takes_the_worlds_off_clears_the_map_and_calls_the_base_destructor(
    e: &mut Engine,
    this: Ptr,
) -> u32 {
    let at = this.addr();
    let sub_object = at.wrapping_add(0x20);
    e.mem.set_u32(at, VTABLE_VIEWER);
    e.mem.set_u32(at.wrapping_add(8), VTABLE_PROCESS);
    e.mem.set_u32(sub_object, VTABLE_FILTER);
    e.mem.set_u32(at.wrapping_add(0x28), VTABLE_FIRST_LISTENER);
    e.mem.set_u32(at.wrapping_add(0x2c), VTABLE_SECOND_LISTENER);
    e.mem.set_u32(at.wrapping_add(0x30), VTABLE_THIRD_LISTENER);
    let mut index = 0i32;
    let mut container = e.mem.u32(at.wrapping_add(0x24));
    while container != 0 && index < e.mem.i32(container.wrapping_add(0x70)) {
        let worlds = e.mem.u32(container.wrapping_add(0x6c));
        let world = e
            .mem
            .u32(worlds.wrapping_add((index as u32).wrapping_mul(4)));
        typed_call!(FAMILY,0x00d6_7e30, crate::havok::world_slot_helpers::support_95_removes_the_entities_of_the_world_from_the_map_dispatch::removes_the_entities_of_the_world_from_the_map(e, Ptr::new(sub_object), Ptr::new(world)));
        index = index.wrapping_add(1);
        container = e.mem.u32(at.wrapping_add(0x24));
    }
    let map = at.wrapping_add(0x34);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1a90,
        crate::havok::operations::hk_map_base_u32_clear_and_deallocate(
            e,
            crate::word_as(map),
            crate::word_as(allocator)
        )
    );
    engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words map);
    e.mem
        .set_u32(at.wrapping_add(0x30), ENTITY_LISTENER_BASE_VTABLE);
    e.mem
        .set_u32(at.wrapping_add(0x2c), POST_SIMULATION_LISTENER_BASE_VTABLE);
    e.mem
        .set_u32(at.wrapping_add(0x28), THIRD_LISTENER_BASE_VTABLE);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_cc60, crate::havok::methods::hkpworldviewerbase_destruct(e,crate::word_as(this)); registers this).u32()
}
