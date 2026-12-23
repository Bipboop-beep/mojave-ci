//! `NiStringsExtraData`: equality, RTTI, lifecycle, cloning, stream IO and viewer strings.

use super::extra_data;
use super::helpers::{
    append_slot_viewer_text, cstr_equal, ni_alloc, ni_free, ni_new, ni_sized_delete,
    store_viewer_string_inline, stream_io_stack, viewer_class_name, viewer_str, viewer_u32,
};
use engine_core::ptr::Ptr;
use engine_core::{entry, typed_call, AbiFn, Engine};

/// `NiStringsExtraData` RTTI record, vtable, size and field offsets.
const STRINGS_EXTRA_DATA_RTTI: u32 = 0x011f_5ebc;
const STRINGS_EXTRA_DATA_VTABLE: u32 = 0x010a_0134;
const STRINGS_EXTRA_DATA_SIZE: u32 = 0x14;
const FIELD_SIZE: u32 = 0x0c;
const FIELD_VALUES: u32 = 0x10;

/// Viewer-string labels `"m_uiSize"` and `"m_ppcValue[i]"`.
const LABEL_SIZE: u32 = 0x0109_df4c;
const LABEL_VALUE: u32 = 0x010a_0004;

// Typed from 00a94760
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if other.is_null() {
        return false;
    }
    let size = e.mem.u32(this.addr() + FIELD_SIZE);
    if size != e.mem.u32(other.addr() + FIELD_SIZE) {
        return false;
    }
    let values = e.mem.u32(this.addr() + FIELD_VALUES);
    if values != 0 {
        if e.mem.u32(other.addr() + FIELD_VALUES) == 0 {
            return false;
        }
    } else if e.mem.u32(other.addr() + FIELD_VALUES) != 0 {
        return false;
    }
    if values != 0 {
        for i in 0..size {
            let mine = e.mem.u32(values + i * 4);
            let theirs = e.mem.u32(e.mem.u32(other.addr() + FIELD_VALUES) + i * 4);
            if mine != 0 {
                if theirs == 0 {
                    return false;
                }
            } else {
                if theirs != 0 {
                    return false;
                }
                continue;
            }
            if !cstr_equal(e, mine, theirs) {
                return false;
            }
        }
    }
    true
}

// Typed from 00a94820
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(STRINGS_EXTRA_DATA_RTTI)
}

// Typed from 00a94830
pub fn destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, STRINGS_EXTRA_DATA_VTABLE);
    let mut i = 0u32;
    while i < e.mem.u32(base + FIELD_SIZE) {
        let text = e.mem.u32(e.mem.u32(base + FIELD_VALUES) + i * 4);
        ni_free(e, text);
        i += 1;
    }
    let values = e.mem.u32(base + FIELD_VALUES);
    ni_free(e, values);
    e.mem.set_u32(base + FIELD_VALUES, 0);
    typed_call!(super::FAMILY, 0x00a7_b300, extra_data::destruct(e, this));
}

// Typed from 00a94880
pub fn copy_members(e: &mut Engine, this: Ptr, dest: Ptr, cloning: u32) {
    typed_call!(
        super::FAMILY,
        0x00a7_b330,
        extra_data::copy_members(e, this, dest, cloning)
    );
    let (source, target) = (this.addr(), dest.addr());
    if e.mem.u32(source + FIELD_VALUES) == 0 || e.mem.u32(source + FIELD_SIZE) == 0 {
        e.mem.set_u32(target + FIELD_VALUES, 0);
        e.mem.set_u32(target + FIELD_SIZE, 0);
        return;
    }
    let size = e.mem.u32(source + FIELD_SIZE);
    e.mem.set_u32(target + FIELD_SIZE, size);
    let size = e.mem.u32(source + FIELD_SIZE);
    let array = ni_alloc(e, size.wrapping_mul(4));
    e.mem.set_u32(target + FIELD_VALUES, array);
    let mut i = 0u32;
    while i < e.mem.u32(source + FIELD_SIZE) {
        let text = e.mem.u32(e.mem.u32(source + FIELD_VALUES) + i * 4);
        if text == 0 {
            let values = e.mem.u32(target + FIELD_VALUES);
            e.mem.set_u32(values + i * 4, 0);
        } else {
            let bytes = u32::try_from(e.mem.cstr(text).len())
                .unwrap_or(u32::MAX)
                .wrapping_add(1);
            let copy = ni_alloc(e, bytes);
            let values = e.mem.u32(target + FIELD_VALUES);
            e.mem.set_u32(values + i * 4, copy);
            let text = e.mem.u32(e.mem.u32(source + FIELD_VALUES) + i * 4);
            let copy = e.mem.u32(e.mem.u32(target + FIELD_VALUES) + i * 4);
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_65a6,
                crate::crt::string_b::strcpy_s(e, Ptr::new(copy), bytes, Ptr::new(text))
            );
        }
        i += 1;
    }
}

// Typed from 00a94930
pub fn create_object(e: &mut Engine) -> Ptr {
    let object = ni_new(e, STRINGS_EXTRA_DATA_SIZE);
    if object == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        super::FAMILY,
        0x00a7_b2e0,
        extra_data::construct(e, Ptr::new(object))
    );
    e.mem.set_u32(object, STRINGS_EXTRA_DATA_VTABLE);
    e.mem.set_u32(object + FIELD_VALUES, 0);
    e.mem.set_u32(object + FIELD_SIZE, 0);
    Ptr::new(object)
}

// Typed from 00a94970
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00a9_4830, destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), STRINGS_EXTRA_DATA_SIZE);
    }
    this
}

// Typed from 00a94990
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let object = ni_new(e, STRINGS_EXTRA_DATA_SIZE);
    if object == 0 {
        typed_call!(
            super::FAMILY,
            0x00a9_4880,
            copy_members(e, this, Ptr::NULL, cloning)
        );
        return Ptr::NULL;
    }
    typed_call!(
        super::FAMILY,
        0x00a7_b2e0,
        extra_data::construct(e, Ptr::new(object))
    );
    e.mem.set_u32(object, STRINGS_EXTRA_DATA_VTABLE);
    e.mem.set_u32(object + FIELD_VALUES, 0);
    e.mem.set_u32(object + FIELD_SIZE, 0);
    typed_call!(
        super::FAMILY,
        0x00a9_4880,
        copy_members(e, this, Ptr::new(object), cloning)
    );
    Ptr::new(object)
}

// Typed from 00a949f0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_b2c0,
        extra_data::save_binary(e, this, stream)
    );
    stream_io_stack(e, stream, true, this.addr() + FIELD_SIZE, 4);
    let mut i = 0u32;
    while i < e.mem.u32(this.addr() + FIELD_SIZE) {
        let text = e.mem.u32(e.mem.u32(this.addr() + FIELD_VALUES) + i * 4);
        typed_call!(
            super::FAMILY,
            0x00a6_4160,
            super::stream::save_c_string(e, stream.cast(), text)
        );
        i += 1;
    }
}

// Typed from 00a94a50
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_b4a0,
        extra_data::load_binary(e, this, stream)
    );
    let base = this.addr();
    stream_io_stack(e, stream, false, base + FIELD_SIZE, 4);
    let size = e.mem.u32(base + FIELD_SIZE);
    if size == 0 {
        e.mem.set_u32(base + FIELD_VALUES, 0);
        return;
    }
    let array = ni_alloc(e, size.wrapping_mul(4));
    e.mem.set_u32(base + FIELD_VALUES, array);
    let mut i = 0u32;
    while i < e.mem.u32(base + FIELD_SIZE) {
        let values = e.mem.u32(base + FIELD_VALUES);
        e.mem.set_u32(values + i * 4, 0);
        let slot = e.mem.u32(base + FIELD_VALUES) + i * 4;
        typed_call!(
            super::FAMILY,
            0x00a6_4ce0,
            super::stream::load_c_string(e, stream.cast(), Ptr::new(slot))
        );
        i += 1;
    }
}

// Typed from 00a94ae0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_b580,
        extra_data::get_viewer_strings(e, this, strings)
    );
    e.with_stack(4, |e, slot| {
        let class_name = e.global::<u32>(STRINGS_EXTRA_DATA_RTTI);
        let text = viewer_class_name(e, Ptr::new(class_name));
        append_slot_viewer_text(e, strings, slot.addr(), text);
        let size = e.mem.u32(this.addr() + FIELD_SIZE);
        let text = viewer_u32(e, LABEL_SIZE, size);
        append_slot_viewer_text(e, strings, slot.addr(), text);
    });
    let mut i = 0u32;
    while i < e.mem.u32(this.addr() + FIELD_SIZE) {
        let value = e.mem.u32(e.mem.u32(this.addr() + FIELD_VALUES) + i * 4);
        let text = viewer_str(e, LABEL_VALUE, Ptr::new(value));
        store_viewer_string_inline(e, strings.addr(), text);
        i += 1;
    }
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_4760, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a9_4820, get_rtti() -> Ptr),
        entry!(0x00a9_4830, destruct(Ptr)),
        entry!(0x00a9_4880, copy_members(Ptr, Ptr, u32)),
        entry!(0x00a9_4930, create_object() -> Ptr),
        entry!(0x00a9_4970, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a9_4990, create_clone(Ptr, u32) -> Ptr),
        entry!(0x00a9_49f0, save_binary(Ptr, Ptr)),
        entry!(0x00a9_4a50, load_binary(Ptr, Ptr)),
        entry!(0x00a9_4ae0, get_viewer_strings(Ptr, Ptr)),
    ]
}
