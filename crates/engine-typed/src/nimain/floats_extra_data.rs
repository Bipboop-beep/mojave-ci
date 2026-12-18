//! `NiFloatsExtraData`: value accessors, RTTI, factory, cloning, equality, deleting
//! destructor, binary save and viewer strings.

use super::extra_data;
use super::helpers::{
    append_viewer_class_name, append_viewer_text, ni_alloc, ni_free, ni_new, ni_sized_delete,
    store_viewer_string_inline, stream_io_one, VIEWER_STRING_FLOAT, VIEWER_STRING_UNSIGNED,
};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiFloatsExtraData` vtable, size, RTTI record and field offsets.
const FLOATS_EXTRA_DATA_VTABLE: u32 = 0x0109_ec0c;
const FLOATS_EXTRA_DATA_SIZE: u32 = 0x14;
const FLOATS_EXTRA_DATA_RTTI: u32 = 0x011f_5b60;
const FIELD_SIZE: u32 = 0x0c;
const FIELD_VALUES: u32 = 0x10;
const FLOAT_STRIDE: u32 = 4;

/// Viewer-string labels.
const TEXT_M_UI_SIZE: u32 = 0x0109_df4c;
const TEXT_M_PF_VALUE_I: u32 = 0x0109_eca0;

/// Allocates and initializes an empty `NiFloatsExtraData`, or null on OOM.
fn new_floats_extra_data(e: &mut Engine) -> u32 {
    let block = ni_new(e, FLOATS_EXTRA_DATA_SIZE);
    if block == 0 {
        return 0;
    }
    typed_call!(
        super::FAMILY,
        0x00a7_b2e0,
        extra_data::construct(e, Ptr::new(block))
    );
    e.mem.set_u32(block, FLOATS_EXTRA_DATA_VTABLE);
    e.mem.set_u32(block + FIELD_VALUES, 0);
    e.mem.set_u32(block + FIELD_SIZE, 0);
    block
}

// Typed from 00a89000
pub fn set_value(e: &mut Engine, this: Ptr, index: u32, value: f32) -> bool {
    if index >= e.mem.u32(this.addr() + FIELD_SIZE) {
        return false;
    }
    let values = e.mem.u32(this.addr() + FIELD_VALUES);
    e.mem.set_u32(
        values.wrapping_add(index.wrapping_mul(FLOAT_STRIDE)),
        x87_quiet_bits(value.to_bits()),
    );
    true
}

// Typed from 00a89020
pub fn get_value(e: &mut Engine, this: Ptr, index: u32) -> f32 {
    if index >= e.mem.u32(this.addr() + FIELD_SIZE) {
        return 0.0;
    }
    let values = e.mem.u32(this.addr() + FIELD_VALUES);
    f32::from_bits(x87_quiet_bits(
        e.mem
            .u32(values.wrapping_add(index.wrapping_mul(FLOAT_STRIDE))),
    ))
}

// Typed from 00a89040
pub fn copy_members(e: &mut Engine, this: Ptr, clone: Ptr, cloning_process: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_b330,
        extra_data::copy_members(e, this, clone, cloning_process.addr())
    );
    let base = this.addr();
    let dest = clone.addr();
    if e.mem.u32(base + FIELD_VALUES) == 0 || e.mem.u32(base + FIELD_SIZE) == 0 {
        e.mem.set_u32(dest.wrapping_add(FIELD_VALUES), 0);
        e.mem.set_u32(dest.wrapping_add(FIELD_SIZE), 0);
        return;
    }
    let count = e.mem.u32(base + FIELD_SIZE);
    e.mem.set_u32(dest.wrapping_add(FIELD_SIZE), count);
    let bytes = e.mem.u32(base + FIELD_SIZE).wrapping_mul(FLOAT_STRIDE);
    let values = ni_alloc(e, bytes);
    e.mem.set_u32(dest.wrapping_add(FIELD_VALUES), values);
    let mut index = 0u32;
    while index < e.mem.u32(base + FIELD_SIZE) {
        let from = e
            .mem
            .u32(base + FIELD_VALUES)
            .wrapping_add(FLOAT_STRIDE.wrapping_mul(index));
        let value = x87_quiet_bits(e.mem.u32(from));
        let to = e
            .mem
            .u32(dest.wrapping_add(FIELD_VALUES))
            .wrapping_add(FLOAT_STRIDE.wrapping_mul(index));
        e.mem.set_u32(to, value);
        index += 1;
    }
}

// Typed from 00a890b0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if other.is_null() {
        return false;
    }
    let count = e.mem.u32(this.addr() + FIELD_SIZE);
    if count != e.mem.u32(other.addr() + FIELD_SIZE) {
        return false;
    }
    let mine = e.mem.u32(this.addr() + FIELD_VALUES);
    let theirs = e.mem.u32(other.addr() + FIELD_VALUES);
    if mine != 0 {
        if theirs == 0 {
            return false;
        }
    } else {
        return theirs == 0;
    }
    for index in 0..count {
        let offset = FLOAT_STRIDE.wrapping_mul(index);
        let a = x87_load32(e.mem.u32(mine.wrapping_add(offset)));
        let b = x87_load32(e.mem.u32(theirs.wrapping_add(offset)));
        if b != a {
            return false;
        }
    }
    true
}

// Typed from 00a89120
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(FLOATS_EXTRA_DATA_RTTI)
}

// Typed from 00a89130
pub fn create_clone(e: &mut Engine, this: Ptr, cloning_process: Ptr) -> Ptr {
    let clone = new_floats_extra_data(e);
    typed_call!(
        super::FAMILY,
        0x00a8_9040,
        copy_members(e, this, Ptr::new(clone), cloning_process)
    );
    Ptr::new(clone)
}

// Typed from 00a89190
pub fn create_object(e: &mut Engine) -> Ptr {
    Ptr::new(new_floats_extra_data(e))
}

// Typed from 00a891d0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let values = e.mem.u32(this.addr() + FIELD_VALUES);
    e.mem.set_u32(this.addr(), FLOATS_EXTRA_DATA_VTABLE);
    ni_free(e, values);
    e.mem.set_u32(this.addr() + FIELD_VALUES, 0);
    typed_call!(super::FAMILY, 0x00a7_b300, extra_data::destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), FLOATS_EXTRA_DATA_SIZE);
    }
    this
}

// Typed from 00a89210
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_b2c0,
        extra_data::save_binary(e, this, stream)
    );
    let base = this.addr();
    e.with_stack(4, |e, count| {
        stream_io_one(e, stream, true, base + FIELD_SIZE, 4, count.addr(), 4);
        let bytes = e.mem.u32(base + FIELD_SIZE).wrapping_mul(FLOAT_STRIDE);
        let values = e.mem.u32(base + FIELD_VALUES);
        stream_io_one(e, stream, true, values, bytes, count.addr(), 4);
    });
}

// Typed from 00a89280
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_b580,
        extra_data::get_viewer_strings(e, this, strings)
    );
    append_viewer_class_name(e, FLOATS_EXTRA_DATA_RTTI, strings);
    let count = e.mem.u32(this.addr() + FIELD_SIZE);
    let text = e
        .call(VIEWER_STRING_UNSIGNED, &args![TEXT_M_UI_SIZE, count])
        .u32();
    append_viewer_text(e, strings, text);
    let mut index = 0u32;
    while index < e.mem.u32(this.addr() + FIELD_SIZE) {
        let values = e.mem.u32(this.addr() + FIELD_VALUES);
        let value = x87_quiet_bits(
            e.mem
                .u32(values.wrapping_add(FLOAT_STRIDE.wrapping_mul(index))),
        );
        let text = e
            .call(VIEWER_STRING_FLOAT, &args![TEXT_M_PF_VALUE_I, value])
            .u32();
        store_viewer_string_inline(e, strings.addr(), text);
        index += 1;
    }
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a8_9000, set_value(Ptr, u32, f32) -> bool),
        entry!(0x00a8_9020, get_value(Ptr, u32) -> f32),
        entry!(0x00a8_9040, copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00a8_90b0, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a8_9120, get_rtti() -> Ptr),
        entry!(0x00a8_9130, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a8_9190, create_object() -> Ptr),
        entry!(0x00a8_91d0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a8_9210, save_binary(Ptr, Ptr)),
        entry!(0x00a8_9280, get_viewer_strings(Ptr, Ptr)),
    ]
}
