use crate::havok::collision_builders::hkpbroadphaseviewer_dispatch::allocator as router_allocator;
use crate::havok::scene_attributes::hkvisualdebugger_link::clear_array;
use crate::havok::scene_attributes::hkxmaterial_dispatch::release_references;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00e01d40
pub fn hkx_node_selection_set_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(base + 0x20))
    );
    let allocator = router_allocator(e);
    let count = e.mem.i32(base + 0x18);
    let data = e.mem.u32(base + 0x14);
    release_references(e, data, count);
    clear_array(e, allocator, base + 0x14, base + 0x18, base + 0x1c, 4);
    typed_call!(
        FAMILY,
        0x00e3_eaa0,
        crate::havok::vehicle_meshes::hkx_attribute_holder_destructor(e, this)
    );
}
