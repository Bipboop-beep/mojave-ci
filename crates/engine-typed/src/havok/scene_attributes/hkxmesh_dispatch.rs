use crate::havok::collision_builders::hkpbroadphaseviewer_dispatch::allocator as router_allocator;
use crate::havok::scene_attributes::hkvisualdebugger_link::clear_array;
use crate::havok::scene_attributes::hkxmaterial_dispatch::release_references;
use engine_core::prelude::*;
const BASE_VTABLE: u32 = 0x0102_e388;

const MESH_VTABLE: u32 = 0x010e_c1dc;

// Typed from 00e4ad10
pub fn the_two_reference_arrays_are_cleared_in_order(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, MESH_VTABLE);
    let allocator = router_allocator(e);
    let count = e.mem.i32(base + 0x18);
    let data = e.mem.u32(base + 0x14);
    release_references(e, data, count);
    clear_array(e, allocator, base + 0x14, base + 0x18, base + 0x1c, 4);
    let allocator = router_allocator(e);
    let count = e.mem.i32(base + 0xc);
    let data = e.mem.u32(base + 8);
    release_references(e, data, count);
    clear_array(e, allocator, base + 8, base + 0xc, base + 0x10, 4);
    e.mem.set_u32(base, BASE_VTABLE);
}
