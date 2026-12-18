use crate::havok::collision_builders::hkpbroadphaseviewer_dispatch::allocator as router_allocator;
use crate::havok::scene_attributes::hkvisualdebugger_link::clear_array;
use crate::havok::scene_attributes::hkxmaterial_dispatch::release_references;
use engine_core::prelude::*;
const BASE_VTABLE: u32 = 0x0102_e388;

// Typed from 00e4ae90
pub fn the_references_are_released_and_the_array_given_back(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let allocator = router_allocator(e);
    let count = e.mem.i32(base + 0xc);
    let data = e.mem.u32(base + 8);
    release_references(e, data, count);
    clear_array(e, allocator, base + 8, base + 0xc, base + 0x10, 4);
    e.mem.set_u32(base, BASE_VTABLE);
}
