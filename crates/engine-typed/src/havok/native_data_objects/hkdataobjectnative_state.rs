use super::HkDataArrayNative;
use super::HkDataClassNative;
use super::HkDataObjectNative;
use crate::havok::native_data_objects::hkdataobjectnative_dispatch::class_has_vtable;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00dbb940
pub fn hk_data_class_native_get_parent(e: &mut Engine, this: Ptr<HkDataClassNative>) -> u32 {
    let class = e.get(this, HkDataClassNative::class).addr();
    let parent = typed_call!(
        FAMILY,
        0x00d4_6d50,
        crate::havok::fields::hk_class_get_parent(e, Ptr::new(class))
    );
    if parent == 0 {
        return 0;
    }
    let world = e.get(this, HkDataClassNative::world).addr();
    let world_vtable = e.mem.u32(world);
    let name = typed_call!(
        FAMILY,
        0x00d4_6d40,
        crate::havok::fields::hk_class_get_name(e, Ptr::new(parent))
    );
    let find_class = e.mem.u32(world_vtable + 0x24);
    e.call(find_class, &args![world, name]).u32()
}

// Typed from 00dbba50
pub fn hk_data_object_native_get_handle(
    e: &mut Engine,
    this: Ptr<HkDataObjectNative>,
    out: Ptr,
) -> Ptr {
    let object = e.get(this, HkDataObjectNative::object).addr();
    let class = e.get(this, HkDataObjectNative::class).addr();
    e.mem.set_u32(out.addr(), object);
    let has_vtable = class_has_vtable(e, class);
    e.mem
        .set_u32(out.addr() + 4, if has_vtable { 0 } else { class });
    out
}

// Typed from 00dbba80
pub fn hk_data_object_native_get_class(e: &mut Engine, this: Ptr<HkDataObjectNative>) -> u32 {
    let class = e.get(this, HkDataObjectNative::class).addr();
    if class == 0 {
        return 0;
    }
    let world = e.get(this, HkDataObjectNative::world).addr();
    let world_vtable = e.mem.u32(world);
    let name = typed_call!(
        FAMILY,
        0x00d4_6d40,
        crate::havok::fields::hk_class_get_name(e, Ptr::new(class))
    );
    let find_class = e.mem.u32(world_vtable + 0x24);
    e.call(find_class, &args![world, name]).u32()
}

// Typed from 00dbbc20
pub fn hk_data_array_native_get_class(e: &mut Engine, this: Ptr<HkDataArrayNative>) -> u32 {
    let class = e.get(this, HkDataArrayNative::class).addr();
    if class == 0 {
        return 0;
    }
    let world = e.get(this, HkDataArrayNative::world).addr();
    let world_vtable = e.mem.u32(world);
    let name = typed_call!(
        FAMILY,
        0x00d4_6d40,
        crate::havok::fields::hk_class_get_name(e, Ptr::new(class))
    );
    let find_class = e.mem.u32(world_vtable + 0x24);
    e.call(find_class, &args![world, name]).u32()
}
