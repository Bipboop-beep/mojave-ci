//! `NiAmbientLight`: RTTI, streaming forwarding thunks, deleting destructor, cloning and
//! viewer strings.

use super::helpers::{append_viewer_class_name, ni_new, ni_sized_delete};
use super::light;
use engine_core::ptr::Ptr;
use engine_core::{entry, typed_call, AbiFn, Engine};

/// `NiAmbientLight` RTTI, vtable and size.
const NI_AMBIENT_LIGHT_RTTI: u32 = 0x011f_5f6c;
const NI_AMBIENT_LIGHT_VTABLE: u32 = 0x010a_12cc;
const NI_AMBIENT_LIGHT_SIZE: u32 = 0xf0;
const AMBIENT_FLAG_OFFSET: u32 = 0x9d;

// Typed from 00a9b330
pub fn create_object(e: &mut Engine) -> Ptr {
    let block = ni_new(e, NI_AMBIENT_LIGHT_SIZE);
    if block != 0 {
        typed_call!(
            super::FAMILY,
            0x00a7_1f60,
            light::construct(e, Ptr::new(block))
        );
        e.mem.set_u32(block, NI_AMBIENT_LIGHT_VTABLE);
        e.mem.set_u8(block + AMBIENT_FLAG_OFFSET, 0);
    }
    Ptr::new(block)
}

// Typed from 00a9b390
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_AMBIENT_LIGHT_RTTI)
}

// Typed from 00a75c00
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_2080,
        light::load_binary(e, this, stream)
    );
}

// Typed from 00a75c10
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    typed_call!(
        super::FAMILY,
        0x00a9_0010,
        light::register_streamables(e, this, stream)
    )
}

// Typed from 00a9b360
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_1f50,
        light::link_object(e, this, stream)
    );
}

// Typed from 00a9b370
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_20f0,
        light::save_binary(e, this, stream)
    );
}

// Typed from 00a9b380
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    typed_call!(super::FAMILY, 0x00a7_2160, light::is_equal(e, this, other))
}

// Typed from 00a9b3a0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00a7_2010, light::destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), NI_AMBIENT_LIGHT_SIZE);
    }
    this
}

// Typed from 00a9b3d0
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let clone = ni_new(e, NI_AMBIENT_LIGHT_SIZE);
    if clone != 0 {
        typed_call!(
            super::FAMILY,
            0x00a7_1f60,
            light::construct(e, Ptr::new(clone))
        );
        e.mem.set_u32(clone, NI_AMBIENT_LIGHT_VTABLE);
        e.mem.set_u8(clone + AMBIENT_FLAG_OFFSET, 0);
    }
    typed_call!(
        crate::geometry::FAMILY,
        0x00a7_1ec0,
        crate::geometry::nimain_objects::light_copy_members(e, this, Ptr::new(clone), cloning)
    );
    Ptr::new(clone)
}

// Typed from 00a9b430
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_21e0,
        light::get_viewer_strings(e, this, strings)
    );
    append_viewer_class_name(e, NI_AMBIENT_LIGHT_RTTI, strings);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_b330, create_object() -> Ptr),
        entry!(0x00a9_b390, get_rtti() -> Ptr),
        entry!(0x00a7_5c00, load_binary(Ptr, Ptr)),
        entry!(0x00a7_5c10, register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a9_b360, link_object(Ptr, Ptr)),
        entry!(0x00a9_b370, save_binary(Ptr, Ptr)),
        entry!(0x00a9_b380, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a9_b3a0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a9_b3d0, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a9_b430, get_viewer_strings(Ptr, Ptr)),
    ]
}
