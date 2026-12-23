//! `NiMaterialResource`: variable getter, destructor body and scalar deleting destructor.

use super::helpers::{
    name_release, ni_sized_delete, INTERLOCKED_DECREMENT, NI_REF_OBJECT_VTABLE, REF_OBJECT_COUNT,
};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiMaterialResource` field offsets and size.
const NI_MATERIAL_RESOURCE_SIZE: u32 = 0x2c;
const VARIABLE_OFFSET: u32 = 0x14;

// Typed from 00eea510
pub fn get_variable(_e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(this.addr().wrapping_add(VARIABLE_OFFSET))
}

// Typed from 00eea5e0
pub fn destruct(e: &mut Engine, this: Ptr) {
    let resource = this.addr();
    for offset in [0x18u32, 0x14, 0x10, 0xc, 8] {
        let handle = e.mem.u32(resource + offset);
        name_release(e, handle);
    }
    e.mem.set_u32(resource, NI_REF_OBJECT_VTABLE);
    e.call(INTERLOCKED_DECREMENT, &args![REF_OBJECT_COUNT]);
}

// Typed from 00eea750
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00ee_a5e0, destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), NI_MATERIAL_RESOURCE_SIZE);
    }
    this
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ee_a510, get_variable(Ptr) -> Ptr),
        entry!(0x00ee_a5e0, destruct(Ptr)),
        entry!(0x00ee_a750, scalar_deleting_destructor(Ptr, u32) -> Ptr),
    ]
}
