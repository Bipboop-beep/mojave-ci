//! `NiIntegersExtraData`: equality, cloning and viewer strings (`00a998e0`, `00a999b0`, `00a99b20`).

use super::extra_data;
use super::helpers::{
    append_viewer_class_name, append_viewer_text, ni_alloc, ni_free, ni_new,
    store_viewer_string_inline, viewer_i32_word, viewer_u32,
};
use engine_core::ptr::Ptr;
use engine_core::{entry, typed_call, AbiFn, Engine};

/// `NiIntegersExtraData` vtable, size, RTTI, field offsets and viewer labels.
const INTEGERS_EXTRA_DATA_VTABLE: u32 = 0x010a_0c7c;
const INTEGERS_EXTRA_DATA_SIZE: u32 = 0x14;
const INTEGERS_EXTRA_DATA_RTTI: u32 = 0x011f_5f24;
const FIELD_SIZE: u32 = 0x0c;
const FIELD_VALUES: u32 = 0x10;
const LABEL_SIZE: u32 = 0x0109_df4c;
const LABEL_VALUE_ITEM: u32 = 0x010a_0d10;

// Typed from 00a99800
pub fn set_array(e: &mut Engine, this: Ptr, count: u32, values: Ptr) {
    let base = this.addr();
    let old = e.mem.u32(base + FIELD_VALUES);
    ni_free(e, old);
    if values.is_null() || count == 0 {
        e.mem.set_u32(base + FIELD_SIZE, 0);
        e.mem.set_u32(base + FIELD_VALUES, 0);
        return;
    }
    e.mem.set_u32(base + FIELD_SIZE, count);
    let array = ni_alloc(e, count.wrapping_mul(4));
    e.mem.set_u32(base + FIELD_VALUES, array);
    for i in 0..count {
        let value = e.mem.u32(values.addr().wrapping_add(4 * i));
        let array = e.mem.u32(base + FIELD_VALUES);
        e.mem.set_u32(array.wrapping_add(4 * i), value);
    }
}

// Typed from 00a99870
pub fn copy_members(e: &mut Engine, this: Ptr, clone: Ptr, cloning_process: Ptr) {
    let base = this.addr();
    let target = clone.addr();
    typed_call!(
        super::FAMILY,
        0x00a7_b330,
        extra_data::copy_members(e, this, clone, cloning_process.addr())
    );
    if e.mem.u32(base + FIELD_VALUES) == 0 || e.mem.u32(base + FIELD_SIZE) == 0 {
        e.mem.set_u32(target + FIELD_VALUES, 0);
        e.mem.set_u32(target + FIELD_SIZE, 0);
        return;
    }
    let count = e.mem.u32(base + FIELD_SIZE);
    e.mem.set_u32(target + FIELD_SIZE, count);
    let size = e.mem.u32(base + FIELD_SIZE).wrapping_mul(4);
    let array = ni_alloc(e, size);
    e.mem.set_u32(target + FIELD_VALUES, array);
    let mut i = 0u32;
    while i < e.mem.u32(base + FIELD_SIZE) {
        let value = e
            .mem
            .u32(e.mem.u32(base + FIELD_VALUES).wrapping_add(4 * i));
        let array = e.mem.u32(target + FIELD_VALUES);
        e.mem.set_u32(array.wrapping_add(4 * i), value);
        i += 1;
    }
}

// Typed from 00a998e0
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
        let a = e.mem.u32(mine.wrapping_add(4 * index));
        if a != e.mem.u32(theirs.wrapping_add(4 * index)) {
            return false;
        }
    }
    true
}

// Typed from 00a999b0
pub fn create_clone(e: &mut Engine, this: Ptr, cloning_process: Ptr) -> Ptr {
    let clone = ni_new(e, INTEGERS_EXTRA_DATA_SIZE);
    if clone != 0 {
        typed_call!(
            super::FAMILY,
            0x00a7_b2e0,
            extra_data::construct(e, Ptr::new(clone))
        );
        e.mem.set_u32(clone, INTEGERS_EXTRA_DATA_VTABLE);
        e.mem.set_u32(clone + FIELD_VALUES, 0);
        e.mem.set_u32(clone + FIELD_SIZE, 0);
    }
    typed_call!(
        super::FAMILY,
        0x00a9_9870,
        copy_members(e, this, Ptr::new(clone), cloning_process)
    );
    Ptr::new(clone)
}

// Typed from 00a99b20
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_b580,
        extra_data::get_viewer_strings(e, this, strings)
    );
    append_viewer_class_name(e, INTEGERS_EXTRA_DATA_RTTI, strings);
    let count = e.mem.u32(this.addr() + FIELD_SIZE);
    let text = viewer_u32(e, LABEL_SIZE, count);
    append_viewer_text(e, strings, text);
    let mut index = 0u32;
    while index < e.mem.u32(this.addr() + FIELD_SIZE) {
        let values = e.mem.u32(this.addr() + FIELD_VALUES);
        let value = e.mem.u32(values.wrapping_add(4 * index));
        let text = viewer_i32_word(e, LABEL_VALUE_ITEM, value);
        store_viewer_string_inline(e, strings.addr(), text);
        index += 1;
    }
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_9800, set_array(Ptr, u32, Ptr)),
        entry!(0x00a9_9870, copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00a9_98e0, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a9_99b0, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a9_9b20, get_viewer_strings(Ptr, Ptr)),
    ]
}
