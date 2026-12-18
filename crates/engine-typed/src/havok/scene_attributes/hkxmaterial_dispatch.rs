use crate::havok::collision_builders::hkpbroadphaseviewer_dispatch::allocator as router_allocator;
use crate::havok::scene_attributes::hkvisualdebugger_link::clear_array;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MATERIAL_VTABLE: u32 = 0x010e_33dc;

pub(in crate::havok) fn release_field(e: &mut Engine, field: u32) {
    let object = e.mem.u32(field);
    if object != 0 {
        e.call(REMOVE_REFERENCE, &args![object]);
    }
    e.mem.set_u32(field, 0);
}

pub(in crate::havok) fn release_references(e: &mut Engine, data: u32, count: i32) {
    let mut index = 0i32;
    while index < count {
        let slot = data.wrapping_add((index as u32).wrapping_mul(4));
        let object = e.mem.u32(slot);
        if object != 0 {
            e.call(REMOVE_REFERENCE, &args![object]);
        }
        e.mem.set_u32(slot, 0);
        index += 1;
    }
}

const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

// Typed from 00e3f110
pub fn hkx_material_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, MATERIAL_VTABLE);
    release_field(e, base + 0x7c);
    let allocator = router_allocator(e);
    let count = e.mem.i32(base + 0x74);
    let data = e.mem.u32(base + 0x70);
    release_references(e, data, count);
    clear_array(e, allocator, base + 0x70, base + 0x74, base + 0x78, 4);
    let allocator = router_allocator(e);
    let count = e.mem.i32(base + 0x1c);
    let mut entry = e.mem.u32(base + 0x18);
    let mut left = count;
    while left > 0 {
        release_field(e, entry);
        entry = entry.wrapping_add(0xc);
        left -= 1;
    }
    clear_array(e, allocator, base + 0x18, base + 0x1c, base + 0x20, 12);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(base + 0x14))
    );
    typed_call!(
        FAMILY,
        0x00e3_eaa0,
        crate::havok::vehicle_meshes::hkx_attribute_holder_destructor(e, this)
    );
}
