//! `NiIntegerExtraData`: cloning and viewer strings (`00a99c80`, `00a99d70`).

use super::extra_data;
use super::helpers::{append_viewer_class_name, append_viewer_text, ni_new, VIEWER_STRING_INT};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiIntegerExtraData` vtable, size, RTTI, field offset and viewer label.
const INTEGER_EXTRA_DATA_VTABLE: u32 = 0x010a_0d24;
const INTEGER_EXTRA_DATA_SIZE: u32 = 0x10;
const INTEGER_EXTRA_DATA_RTTI: u32 = 0x011f_5f2c;
const FIELD_VALUE: u32 = 0x0c;
const LABEL_VALUE: u32 = 0x010a_0db8;

// Typed from 00a99c80
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let clone = ni_new(e, INTEGER_EXTRA_DATA_SIZE);
    if clone != 0 {
        typed_call!(
            super::FAMILY,
            0x00a7_b2e0,
            extra_data::construct(e, Ptr::new(clone))
        );
        e.mem.set_u32(clone, INTEGER_EXTRA_DATA_VTABLE);
        e.mem.set_u32(clone + FIELD_VALUE, 0);
    }
    typed_call!(
        super::FAMILY,
        0x00a7_b330,
        extra_data::copy_members(e, this, Ptr::new(clone), cloning.addr())
    );
    let value = e.mem.u32(this.addr() + FIELD_VALUE);
    e.mem.set_u32(clone.wrapping_add(FIELD_VALUE), value);
    Ptr::new(clone)
}

// Typed from 00a99d70
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_b580,
        extra_data::get_viewer_strings(e, this, strings)
    );
    append_viewer_class_name(e, INTEGER_EXTRA_DATA_RTTI, strings);
    let value = e.mem.u32(this.addr() + FIELD_VALUE);
    let text = e.call(VIEWER_STRING_INT, &args![LABEL_VALUE, value]).u32();
    append_viewer_text(e, strings, text);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_9c80, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a9_9d70, get_viewer_strings(Ptr, Ptr)),
    ]
}
