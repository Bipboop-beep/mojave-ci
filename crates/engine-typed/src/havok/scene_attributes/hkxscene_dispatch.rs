use crate::havok::collision_builders::hkpbroadphaseviewer_dispatch::allocator as router_allocator;
use crate::havok::scene_attributes::hkvisualdebugger_link::clear_array;
use crate::havok::scene_attributes::hkxmaterial_dispatch::release_field;
use crate::havok::scene_attributes::hkxmaterial_dispatch::release_references;
use engine_core::prelude::*;
const BASE_VTABLE: u32 = 0x0102_e388;

const SCENE_VTABLE: u32 = 0x010e_99d8;

// Typed from 00e4a750
pub fn hkx_scene_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, SCENE_VTABLE);
    for array in (0..8u32).rev() {
        let at = base + 0x18 + 0xc * array;
        let allocator = router_allocator(e);
        let count = e.mem.i32(at + 4);
        let data = e.mem.u32(at);
        release_references(e, data, count);
        clear_array(e, allocator, at, at + 4, at + 8, 4);
    }
    release_field(e, base + 0x14);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(base + 0xc))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(base + 8))
    );
    e.mem.set_u32(base, BASE_VTABLE);
}
