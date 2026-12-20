use crate::havok::collision_builders::hkpbroadphaseviewer_dispatch::allocator as router_allocator;
use crate::havok::scene_attributes::hkvisualdebugger_link::clear_array;
use crate::havok::scene_attributes::hkxmaterial_dispatch::release_field;
use crate::havok::scene_attributes::hkxmaterial_dispatch::release_references;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const NODE_VTABLE: u32 = 0x010e_311c;

fn release_field_then_destroy_string(e: &mut Engine, reference_field: u32, string_field: u32) {
    release_field(e, reference_field);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(string_field))
    );
}

// Typed from 00e3ed80
pub fn hkx_node_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, NODE_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(base + 0x40))
    );
    let allocator = router_allocator(e);
    let count = e.mem.i32(base + 0x38);
    let mut entry = e.mem.u32(base + 0x34).wrapping_add(4);
    let mut left = count;
    while left > 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0c00,
            crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(entry))
        );
        entry = entry.wrapping_add(8);
        left -= 1;
    }
    clear_array(e, allocator, base + 0x34, base + 0x38, base + 0x3c, 8);
    let allocator = router_allocator(e);
    let count = e.mem.i32(base + 0x2c);
    let data = e.mem.u32(base + 0x28);
    release_references(e, data, count);
    clear_array(e, allocator, base + 0x28, base + 0x2c, base + 0x30, 4);
    let allocator = router_allocator(e);
    clear_array(e, allocator, base + 0x1c, base + 0x20, base + 0x24, 64);
    release_field_then_destroy_string(e, base + 0x18, base + 0x14);
    typed_call!(
        FAMILY,
        0x00e3_eaa0,
        crate::havok::vehicle_meshes::hkx_attribute_holder_destructor(e, this)
    );
}
