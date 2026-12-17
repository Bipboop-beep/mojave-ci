//! `NiFloatExtraData`: RTTI, factory, cloning, equality, deleting destructor, binary I/O
//! and viewer strings.

use super::extra_data;
use super::helpers::{
    append_viewer_class_name, append_viewer_text, ni_new, ni_sized_delete, stream_io_one,
    VIEWER_STRING_FLOAT,
};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiFloatExtraData` vtable, size, RTTI record and field offset.
const FLOAT_EXTRA_DATA_VTABLE: u32 = 0x010a_0ec4;
const FLOAT_EXTRA_DATA_SIZE: u32 = 0x10;
const FLOAT_EXTRA_DATA_RTTI: u32 = 0x011f_5f40;
const FIELD_VALUE: u32 = 0x0c;
const TEXT_M_F_VALUE: u32 = 0x010a_0f58;

/// Allocates and initializes a zero-valued `NiFloatExtraData`, or null on OOM.
fn new_float_extra_data(e: &mut Engine) -> u32 {
    let block = ni_new(e, FLOAT_EXTRA_DATA_SIZE);
    if block == 0 {
        return 0;
    }
    typed_call!(
        super::FAMILY,
        0x00a7_b2e0,
        extra_data::construct(e, Ptr::new(block))
    );
    e.mem.set_u32(block + FIELD_VALUE, x87_store32(0.0));
    e.mem.set_u32(block, FLOAT_EXTRA_DATA_VTABLE);
    block
}

// Typed from 00a99d30
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_b4a0,
        extra_data::load_binary(e, this, stream)
    );
    e.with_stack(4, |e, count| {
        stream_io_one(
            e,
            stream,
            false,
            this.addr() + FIELD_VALUE,
            4,
            count.addr(),
            4,
        );
    });
}

// Typed from 00a9a3f0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if other.is_null() {
        return false;
    }
    let mine = x87_load32(e.mem.u32(this.addr() + FIELD_VALUE));
    let theirs = x87_load32(e.mem.u32(other.addr() + FIELD_VALUE));
    theirs == mine
}

// Typed from 00a9a420
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(FLOAT_EXTRA_DATA_RTTI)
}

// Typed from 00a9a430
pub fn create_clone(e: &mut Engine, this: Ptr, cloning_process: Ptr) -> Ptr {
    let clone = new_float_extra_data(e);
    typed_call!(
        super::FAMILY,
        0x00a7_b330,
        extra_data::copy_members(e, this, Ptr::new(clone), cloning_process.addr())
    );
    let value = x87_store32(x87_load32(e.mem.u32(this.addr() + FIELD_VALUE)));
    e.mem.set_u32(clone.wrapping_add(FIELD_VALUE), value);
    Ptr::new(clone)
}

// Typed from 00a9a480
pub fn create_object(e: &mut Engine) -> Ptr {
    Ptr::new(new_float_extra_data(e))
}

// Typed from 00a9a4b0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), FLOAT_EXTRA_DATA_VTABLE);
    typed_call!(super::FAMILY, 0x00a7_b300, extra_data::destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), FLOAT_EXTRA_DATA_SIZE);
    }
    this
}

// Typed from 00a9a4e0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_b2c0,
        extra_data::save_binary(e, this, stream)
    );
    e.with_stack(4, |e, count| {
        stream_io_one(
            e,
            stream,
            true,
            this.addr() + FIELD_VALUE,
            4,
            count.addr(),
            4,
        );
    });
}

// Typed from 00a9a520
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_b580,
        extra_data::get_viewer_strings(e, this, strings)
    );
    append_viewer_class_name(e, FLOAT_EXTRA_DATA_RTTI, strings);
    let value = x87_quiet_bits(e.mem.u32(this.addr() + FIELD_VALUE));
    let text = e
        .call(VIEWER_STRING_FLOAT, &args![TEXT_M_F_VALUE, value])
        .u32();
    append_viewer_text(e, strings, text);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_9d30, load_binary(Ptr, Ptr)),
        entry!(0x00a9_a3f0, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a9_a420, get_rtti() -> Ptr),
        entry!(0x00a9_a430, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a9_a480, create_object() -> Ptr),
        entry!(0x00a9_a4b0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a9_a4e0, save_binary(Ptr, Ptr)),
        entry!(0x00a9_a520, get_viewer_strings(Ptr, Ptr)),
    ]
}
