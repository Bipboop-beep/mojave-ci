//! `NiDirectionalLight`: constructor, RTTI, deleting destructor, factory, cloning and
//! viewer strings (`UpdateWorldData` at `00a75cb0` lives in `scene::classes`).

use super::helpers::{append_viewer_class_name, ni_new, ni_sized_delete};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_store32;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiDirectionalLight` vtable, size, RTTI record and field offsets.
const DIRECTIONAL_LIGHT_VTABLE: u32 = 0x0109_d7b4;
const DIRECTIONAL_LIGHT_SIZE: u32 = 0xfc;
const DIRECTIONAL_LIGHT_RTTI: u32 = 0x011f_4a68;
const FIELD_EFFECT_TYPE: u32 = 0x9d;
const EFFECT_TYPE_DIRECTIONAL_LIGHT: u8 = 3;
const FIELD_WORLD_DIR: u32 = 0xf0;

/// `NiLight` callees not yet native (converted in `gamebryo-027`).
const LIGHT_CONSTRUCT: u32 = 0x00a7_1f60;
const LIGHT_DESTRUCT: u32 = 0x00a7_2010;
const LIGHT_GET_VIEWER_STRINGS: u32 = 0x00a7_21e0;

/// Allocates and constructs an `NiDirectionalLight`, or null on OOM.
fn new_directional_light(e: &mut Engine) -> u32 {
    let block = ni_new(e, DIRECTIONAL_LIGHT_SIZE);
    if block == 0 {
        return 0;
    }
    typed_call!(super::FAMILY, 0x00a7_5c20, construct(e, Ptr::new(block))).addr()
}

// Typed from 00a75c20
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(LIGHT_CONSTRUCT, &args![this]);
    let base = this.addr();
    e.mem.set_u32(base, DIRECTIONAL_LIGHT_VTABLE);
    e.mem
        .set_u32(base.wrapping_add(FIELD_WORLD_DIR), x87_store32(1.0));
    e.mem.set_u8(
        base.wrapping_add(FIELD_EFFECT_TYPE),
        EFFECT_TYPE_DIRECTIONAL_LIGHT,
    );
    e.mem
        .set_u32(base.wrapping_add(FIELD_WORLD_DIR + 4), x87_store32(0.0));
    e.mem
        .set_u32(base.wrapping_add(FIELD_WORLD_DIR + 8), x87_store32(0.0));
    this
}

// Typed from 00a75c70
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(DIRECTIONAL_LIGHT_RTTI)
}

// Typed from 00a75c80
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(LIGHT_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), DIRECTIONAL_LIGHT_SIZE);
    }
    this
}

// Typed from 00a75cf0
pub fn create_clone(e: &mut Engine, this: Ptr, cloning_process: Ptr) -> Ptr {
    let clone = new_directional_light(e);
    typed_call!(
        crate::geometry::FAMILY,
        0x00a7_1ec0,
        crate::geometry::nimain_objects::light_copy_members(
            e,
            this,
            Ptr::new(clone),
            cloning_process
        )
    );
    for offset in [FIELD_WORLD_DIR, FIELD_WORLD_DIR + 4, FIELD_WORLD_DIR + 8] {
        let word = e.mem.u32(this.addr() + offset);
        e.mem.set_u32(clone.wrapping_add(offset), word);
    }
    Ptr::new(clone)
}

// Typed from 00a75d50
pub fn create_object(e: &mut Engine) -> Ptr {
    Ptr::new(new_directional_light(e))
}

// Typed from 00a75d70
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(LIGHT_GET_VIEWER_STRINGS, &args![this, strings]);
    append_viewer_class_name(e, DIRECTIONAL_LIGHT_RTTI, strings);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a7_5c20, construct(Ptr) -> Ptr),
        entry!(0x00a7_5c70, get_rtti() -> Ptr),
        entry!(0x00a7_5c80, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a7_5cf0, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a7_5d50, create_object() -> Ptr),
        entry!(0x00a7_5d70, get_viewer_strings(Ptr, Ptr)),
    ]
}
