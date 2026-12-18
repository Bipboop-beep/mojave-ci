use crate::havok::collision_builders::hkpbroadphaseviewer_dispatch::allocator as router_allocator;
use crate::havok::scene_attributes::hkvisualdebugger_link::clear_array;
use crate::havok::scene_attributes::hkxmaterial_dispatch::release_field;
use crate::havok::scene_attributes::hkxmaterial_dispatch::release_references;
use engine_core::prelude::*;
const BASE_VTABLE: u32 = 0x0102_e388;

// Typed from 00e01f70
pub fn both_arrays_and_both_references_are_released_in_order(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let allocator = router_allocator(e);
    let count = e.mem.i32(base + 0x20);
    let data = e.mem.u32(base + 0x1c);
    release_references(e, data, count);
    clear_array(e, allocator, base + 0x1c, base + 0x20, base + 0x24, 4);
    release_field(e, base + 0x18);
    let allocator = router_allocator(e);
    let count = e.mem.i32(base + 0x10);
    let data = e.mem.u32(base + 0xc);
    release_references(e, data, count);
    clear_array(e, allocator, base + 0xc, base + 0x10, base + 0x14, 4);
    release_field(e, base + 8);
    e.mem.set_u32(base, BASE_VTABLE);
}
