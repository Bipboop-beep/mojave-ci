//! `NiBooleanExtraData` (`gamebryo-024`, 8 functions):
//! RTTI, creation, cloning, equality, binary streaming, viewer strings, and teardown.

use super::helpers::{
    append_slot_viewer_text, ni_new, ni_sized_delete, stream_io_one, viewer_class_name,
};
use super::{extra_data, viewer_strings};
use engine_core::ptr::Ptr;
use engine_core::{entry, typed_call, AbiFn, Engine};

const NI_BOOLEAN_EXTRA_DATA_RTTI: u32 = 0x011f_5f5c;
const NI_BOOLEAN_EXTRA_DATA_VTABLE: u32 = 0x010a_112c;
const NI_BOOLEAN_EXTRA_DATA_SIZE: u32 = 0x10;
const FIELD_VALUE: u32 = 0x0c;
const LABEL_VALUE: u32 = 0x010a_11c0;

fn new_boolean_extra_data(e: &mut Engine) -> u32 {
    let block = ni_new(e, NI_BOOLEAN_EXTRA_DATA_SIZE);
    if block == 0 {
        return 0;
    }
    typed_call!(
        super::FAMILY,
        0x00a7_b2e0,
        extra_data::construct(e, Ptr::new(block))
    );
    e.mem.set_u32(block, NI_BOOLEAN_EXTRA_DATA_VTABLE);
    e.mem.set_u8(block + FIELD_VALUE, 0);
    block
}

// Typed from 00a9af10
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if other.is_null() {
        return false;
    }
    e.mem.u8(this.addr() + FIELD_VALUE) == e.mem.u8(other.addr() + FIELD_VALUE)
}

// Typed from 00a9af30
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_BOOLEAN_EXTRA_DATA_RTTI)
}

// Typed from 00a9af40
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let clone = new_boolean_extra_data(e);
    typed_call!(
        super::FAMILY,
        0x00a7_b330,
        extra_data::copy_members(e, this, Ptr::new(clone), cloning.addr())
    );
    let value = e.mem.u8(this.addr() + FIELD_VALUE);
    e.mem.set_u8(clone.wrapping_add(FIELD_VALUE), value);
    Ptr::new(clone)
}

// Typed from 00a9af90
pub fn create_object(e: &mut Engine) -> Ptr {
    Ptr::new(new_boolean_extra_data(e))
}

// Typed from 00a9afc0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), NI_BOOLEAN_EXTRA_DATA_VTABLE);
    typed_call!(super::FAMILY, 0x00a7_b300, extra_data::destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), NI_BOOLEAN_EXTRA_DATA_SIZE);
    }
    this
}

// Typed from 00a9aff0
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_b4a0,
        extra_data::load_binary(e, this, stream)
    );
    e.with_stack(8, |e, locals| {
        let count = locals.addr();
        let slot = locals.addr() + 4;
        e.mem.set_u32(slot, stream.addr());
        stream_io_one(e, stream, false, slot, 1, count, 1);
        let value = e.mem.u8(slot) != 0;
        e.mem.set_u8(this.addr() + FIELD_VALUE, u8::from(value));
    });
}

// Typed from 00a9b040
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_b2c0,
        extra_data::save_binary(e, this, stream)
    );
    e.with_stack(8, |e, locals| {
        let count = locals.addr();
        let slot = locals.addr() + 4;
        e.mem.set_u32(slot, stream.addr());
        let value = e.mem.u8(this.addr() + FIELD_VALUE);
        e.mem.set_u8(slot, value);
        stream_io_one(e, stream, true, slot, 1, count, 1);
    });
}

// Typed from 00a9b090
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_b580,
        extra_data::get_viewer_strings(e, this, strings)
    );
    e.with_stack(4, |e, slot| {
        let class_name = e.global::<u32>(NI_BOOLEAN_EXTRA_DATA_RTTI);
        let text = viewer_class_name(e, Ptr::new(class_name));
        append_slot_viewer_text(e, strings, slot.addr(), text);
        let value = u32::from(e.mem.u8(this.addr() + FIELD_VALUE));
        let text = typed_call!(
            super::FAMILY,
            0x00a7_d370,
            viewer_strings::bool_value(e, Ptr::new(LABEL_VALUE), crate::word_as(value));
            words LABEL_VALUE, value
        )
        .addr();
        append_slot_viewer_text(e, strings, slot.addr(), text);
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_af10, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a9_af30, get_rtti() -> Ptr),
        entry!(0x00a9_af40, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a9_af90, create_object() -> Ptr),
        entry!(0x00a9_afc0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a9_aff0, load_binary(Ptr, Ptr)),
        entry!(0x00a9_b040, save_binary(Ptr, Ptr)),
        entry!(0x00a9_b090, get_viewer_strings(Ptr, Ptr)),
    ]
}
