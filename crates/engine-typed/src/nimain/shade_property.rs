//! `NiShadeProperty` (`gamebryo-033`, 2 functions): clone creation and viewer strings.

use super::helpers::{append_slot_viewer_text, ni_new, viewer_class_name};
use super::{object_net, property, viewer_strings};
use engine_core::ptr::Ptr;
use engine_core::{entry, typed_call, AbiFn, Engine};

const NI_SHADE_PROPERTY_VTABLE: u32 = 0x0109_e274;
const NI_SHADE_PROPERTY_SIZE: u32 = 0x20;
const FIELD_FLAGS: u32 = 0x18;
const FIELD_SHADER_PROPERTY_TYPE: u32 = 0x1c;
const SHADE_PROPERTY_RTTI_NAME: u32 = 0x011f_5ae0;
const LABEL_SMOOTH: u32 = 0x0109_e308;

// Typed from 00a81480
pub fn create_clone(e: &mut Engine, this: Ptr, cloning_process: Ptr) -> Ptr {
    let block = ni_new(e, NI_SHADE_PROPERTY_SIZE);
    let clone = if block == 0 {
        0
    } else {
        typed_call!(
            super::FAMILY,
            0x00a5_c200,
            object_net::construct(e, Ptr::new(block))
        );
        e.mem.set_u32(block, NI_SHADE_PROPERTY_VTABLE);
        e.mem.set_u32(block + FIELD_SHADER_PROPERTY_TYPE, u32::MAX);
        e.mem.set_u16(block + FIELD_FLAGS, 1);
        block
    };
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a5_d7a0,
        crate::dispatch::forward::forward_29(e, this, Ptr::new(clone), cloning_process)
    );
    let flags = e.mem.u16(this.addr() + FIELD_FLAGS);
    e.mem.set_u16(clone.wrapping_add(FIELD_FLAGS), flags);
    Ptr::new(clone)
}

// Typed from 00a81600
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_d850,
        property::get_viewer_strings(e, this, strings)
    );
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let class_name = e.global::<u32>(SHADE_PROPERTY_RTTI_NAME);
        let text = viewer_class_name(e, Ptr::new(class_name));
        append_slot_viewer_text(e, strings, slot, text);

        // Exe writes the bool into the low byte of the reused string-pointer stack slot.
        let smooth = e.mem.u8(this.addr() + FIELD_FLAGS) & 1;
        e.mem.set_u8(slot, smooth);
        let word = e.mem.u32(slot);
        let text = typed_call!(
            super::FAMILY,
            0x00a7_d370,
            viewer_strings::bool_value(e, Ptr::new(LABEL_SMOOTH), crate::word_as(word));
            words LABEL_SMOOTH, word
        )
        .addr();
        append_slot_viewer_text(e, strings, slot, text);
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a8_1480, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a8_1600, get_viewer_strings(Ptr, Ptr)),
    ]
}
