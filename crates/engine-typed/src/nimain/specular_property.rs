//! `NiSpecularProperty`: RTTI, cloning and viewer strings.

use super::helpers::{append_slot_bool_viewer, append_slot_viewer_text, ni_new, viewer_class_name};
use super::{object_net, property};
use engine_core::ptr::Ptr;
use engine_core::{entry, typed_call, AbiFn, Engine};

/// `NiSpecularProperty` RTTI record, vtable, allocation size and flags offset.
const SPECULAR_PROPERTY_RTTI: u32 = 0x011f_5ecc;
const SPECULAR_PROPERTY_VTABLE: u32 = 0x010a_02e4;
const SPECULAR_PROPERTY_SIZE: u32 = 0x1c;
const FIELD_FLAGS: u32 = 0x18;

/// Viewer-string label `"m_bSpec"`.
const LABEL_SPEC: u32 = 0x010a_0378;

// Typed from 00a950d0
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(SPECULAR_PROPERTY_RTTI)
}

// Typed from 00a95110
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let block = ni_new(e, SPECULAR_PROPERTY_SIZE);
    let clone = if block != 0 {
        typed_call!(
            super::FAMILY,
            0x00a5_c200,
            object_net::construct(e, Ptr::new(block))
        );
        e.mem.set_u32(block, SPECULAR_PROPERTY_VTABLE);
        e.mem.set_u16(block + FIELD_FLAGS, 0);
        block
    } else {
        0
    };
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a5_d7a0,
        crate::dispatch::forward::forward_29(e, this, Ptr::new(clone), cloning)
    );
    let flags = e.mem.u16(this.addr() + FIELD_FLAGS);
    e.mem.set_u16(clone.wrapping_add(FIELD_FLAGS), flags);
    Ptr::new(clone)
}

// Typed from 00a95160
pub fn create_object(e: &mut Engine) -> Ptr {
    let block = ni_new(e, SPECULAR_PROPERTY_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        super::FAMILY,
        0x00a5_c200,
        object_net::construct(e, Ptr::new(block))
    );
    e.mem.set_u16(block + FIELD_FLAGS, 0);
    e.mem.set_u32(block, SPECULAR_PROPERTY_VTABLE);
    Ptr::new(block)
}

// Typed from 00a951f0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_d850,
        property::get_viewer_strings(e, this, strings)
    );
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let class_name = e.global::<u32>(SPECULAR_PROPERTY_RTTI);
        let text = viewer_class_name(e, Ptr::new(class_name));
        append_slot_viewer_text(e, strings, slot, text);
        let spec = e.mem.u8(this.addr() + FIELD_FLAGS) & 1;
        append_slot_bool_viewer(e, strings, slot, LABEL_SPEC, spec);
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_50d0, get_rtti() -> Ptr),
        entry!(0x00a9_5110, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a9_5160, create_object() -> Ptr),
        entry!(0x00a9_51f0, get_viewer_strings(Ptr, Ptr)),
    ]
}
