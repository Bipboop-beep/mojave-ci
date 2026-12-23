//! `NiStringExtraData`: RTTI, factory, stream IO, cloning, equality, destructor and viewer strings.

use super::extra_data;
use super::helpers::{
    append_viewer_class_name, append_viewer_text, assign_fixed_string, empty_fixed_string,
    name_release, ni_new, ni_sized_delete, viewer_str,
};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiStringExtraData` RTTI record, vtable, size and fixed-string field offset.
const STRING_EXTRA_DATA_RTTI: u32 = 0x011f_4a38;
const STRING_EXTRA_DATA_VTABLE: u32 = 0x0109_d39c;
const STRING_EXTRA_DATA_SIZE: u32 = 0x10;
const FIELD_STRING: u32 = 0x0c;

/// `NiStream` version offset, fixed-string version threshold, virtual slot and helpers.
const STREAM_VERSION: u32 = 0xd8;
const FIXED_STRING_VERSION: u32 = 0x1401_0001;
const STREAM_REGISTER_FIXED_STRING_SLOT: u32 = 0x20;

/// Viewer-string label `"m_kString"`.
const LABEL_STRING: u32 = 0x0109_d430;

// Typed from 00a741d0
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !typed_call!(
        super::FAMILY,
        0x00a7_b290,
        extra_data::register_streamables(e, this, stream)
    ) {
        return false;
    }
    e.vcall(
        stream.addr(),
        STREAM_REGISTER_FIXED_STRING_SLOT,
        &args![this.addr() + FIELD_STRING],
    );
    true
}

// Typed from 00a74200
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_b2c0,
        extra_data::save_binary(e, this, stream)
    );
    typed_call!(
        super::FAMILY,
        0x00a6_41f0,
        super::stream::save_fixed_string(e, stream.cast(), Ptr::new(this.addr() + FIELD_STRING))
    );
}

// Typed from 00a74220
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(STRING_EXTRA_DATA_RTTI)
}

// Typed from 00a74230
pub fn create_object(e: &mut Engine) -> Ptr {
    let block = ni_new(e, STRING_EXTRA_DATA_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        super::FAMILY,
        0x00a7_b2e0,
        extra_data::construct(e, Ptr::new(block))
    );
    e.mem.set_u32(block, STRING_EXTRA_DATA_VTABLE);
    let empty = empty_fixed_string(e);
    e.mem.set_u32(block + FIELD_STRING, empty);
    Ptr::new(block)
}

// Typed from 00a74260
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_b4a0,
        extra_data::load_binary(e, this, stream)
    );
    let string_slot = this.addr().wrapping_add(FIELD_STRING);
    if e.mem.u32(stream.addr() + STREAM_VERSION) < FIXED_STRING_VERSION {
        typed_call!(
            super::FAMILY,
            0x00a6_4ea0,
            super::stream::load_c_string_as_fixed_string(e, stream.cast(), Ptr::new(string_slot))
        );
    } else {
        typed_call!(
            super::FAMILY,
            0x00a6_4df0,
            super::stream::load_fixed_string(e, stream.cast(), Ptr::new(string_slot))
        );
    }
}

// Typed from 00a742a0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if other.is_null() {
        return false;
    }
    e.mem.u32(this.addr() + FIELD_STRING) == e.mem.u32(other.addr() + FIELD_STRING)
}

// Typed from 00a742c0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), STRING_EXTRA_DATA_VTABLE);
    let string = e.mem.u32(this.addr() + FIELD_STRING);
    name_release(e, string);
    typed_call!(super::FAMILY, 0x00a7_b300, extra_data::destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), STRING_EXTRA_DATA_SIZE);
    }
    this
}

// Typed from 00a74300
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    // Exe inlines allocation and base construction rather than calling 00a74230.
    let block = ni_new(e, STRING_EXTRA_DATA_SIZE);
    let clone = if block == 0 {
        0
    } else {
        typed_call!(
            super::FAMILY,
            0x00a7_b2e0,
            extra_data::construct(e, Ptr::new(block))
        );
        e.mem.set_u32(block, STRING_EXTRA_DATA_VTABLE);
        let empty = empty_fixed_string(e);
        e.mem.set_u32(block + FIELD_STRING, empty);
        block
    };
    typed_call!(
        super::FAMILY,
        0x00a7_b330,
        extra_data::copy_members(e, this, Ptr::new(clone), cloning)
    );
    let string = e.mem.u32(this.addr() + FIELD_STRING);
    assign_fixed_string(e, clone.wrapping_add(FIELD_STRING), string);
    Ptr::new(clone)
}

// Typed from 00a74380
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_b580,
        extra_data::get_viewer_strings(e, this, strings)
    );
    append_viewer_class_name(e, STRING_EXTRA_DATA_RTTI, strings);
    let string = e.mem.u32(this.addr() + FIELD_STRING);
    let text = viewer_str(e, LABEL_STRING, Ptr::new(string));
    append_viewer_text(e, strings, text);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a7_41d0, register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a7_4200, save_binary(Ptr, Ptr)),
        entry!(0x00a7_4220, get_rtti() -> Ptr),
        entry!(0x00a7_4230, create_object() -> Ptr),
        entry!(0x00a7_4260, load_binary(Ptr, Ptr)),
        entry!(0x00a7_42a0, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a7_42c0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a7_4300, create_clone(Ptr, u32) -> Ptr),
        entry!(0x00a7_4380, get_viewer_strings(Ptr, Ptr)),
    ]
}
