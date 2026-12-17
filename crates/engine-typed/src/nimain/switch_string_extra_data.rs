//! `NiSwitchStringExtraData`: equality, RTTI, lifecycle, cloning, streaming and viewer strings
//! (`00a93680`..`00a93a60`).

use super::extra_data;
use super::helpers::{
    append_slot_viewer_text, cstr_equal, ni_alloc, ni_free, ni_new, ni_sized_delete,
    store_viewer_string_inline, stream_io_stack, VIEWER_STRING_INT, VIEWER_STRING_NAME,
    VIEWER_STRING_TEXT, VIEWER_STRING_UNSIGNED,
};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiSwitchStringExtraData` vtable, RTTI, size and field offsets.
const SWITCH_STRING_VTABLE: u32 = 0x0109_ff64;
const SWITCH_STRING_RTTI: u32 = 0x011f_5eac;
const SWITCH_STRING_SIZE: u32 = 0x18;
const FIELD_SIZE: u32 = 0x0c;
const FIELD_VALUES: u32 = 0x10;
const FIELD_INDEX: u32 = 0x14;
const INVALID_INDEX: u32 = u32::MAX;
const WORD_BYTES: u32 = 4;

/// Unconverted `NiStream` C-string transfer helpers and viewer-string labels.
const STREAM_SAVE_STRING: u32 = 0x00a6_4160;
const STREAM_LOAD_C_STRING: u32 = 0x00a6_4ce0;
const TEXT_SIZE: u32 = 0x0109_df4c;
const TEXT_VALUE: u32 = 0x010a_0004;
const TEXT_INDEX: u32 = 0x0109_fff8;

/// Initializes a freshly allocated `NiSwitchStringExtraData` block in place.
fn init_empty(e: &mut Engine, object: u32) {
    typed_call!(
        super::FAMILY,
        0x00a7_b2e0,
        extra_data::construct(e, Ptr::new(object))
    );
    e.mem.set_u32(object, SWITCH_STRING_VTABLE);
    e.mem.set_u32(object.wrapping_add(FIELD_VALUES), 0);
    e.mem.set_u32(object.wrapping_add(FIELD_SIZE), 0);
    e.mem
        .set_u32(object.wrapping_add(FIELD_INDEX), INVALID_INDEX);
}

// Typed from 00a93680
/// `NiSwitchStringExtraData::IsEqual`: compares size, active index, array presence and each string entry.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if other.is_null() {
        return false;
    }
    let (mine, theirs) = (this.addr(), other.addr());
    let size = e.mem.u32(mine.wrapping_add(FIELD_SIZE));
    if size != e.mem.u32(theirs.wrapping_add(FIELD_SIZE))
        || e.mem.u32(mine.wrapping_add(FIELD_INDEX)) != e.mem.u32(theirs.wrapping_add(FIELD_INDEX))
    {
        return false;
    }
    let values = e.mem.u32(mine.wrapping_add(FIELD_VALUES));
    let other_values = e.mem.u32(theirs.wrapping_add(FIELD_VALUES));
    if (values != 0) != (other_values != 0) {
        return false;
    }
    if values != 0 {
        for i in 0..size {
            let a = e.mem.u32(values.wrapping_add(i.wrapping_mul(4)));
            let b = e.mem.u32(
                e.mem
                    .u32(theirs.wrapping_add(FIELD_VALUES))
                    .wrapping_add(i.wrapping_mul(4)),
            );
            if a != 0 {
                if b == 0 || !cstr_equal(e, a, b) {
                    return false;
                }
            } else if b != 0 {
                return false;
            }
        }
    }
    true
}

// Typed from 00a93740
/// `NiSwitchStringExtraData::GetRTTI`.
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(SWITCH_STRING_RTTI)
}

// Typed from 00a93750
/// `NiSwitchStringExtraData` destructor body: frees each string, frees the pointer array and runs `NiExtraData` destructor.
pub fn destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, SWITCH_STRING_VTABLE);
    let mut i = 0u32;
    while i < e.mem.u32(base.wrapping_add(FIELD_SIZE)) {
        let text = e.mem.u32(
            e.mem
                .u32(base.wrapping_add(FIELD_VALUES))
                .wrapping_add(i.wrapping_mul(4)),
        );
        ni_free(e, text);
        i = i.wrapping_add(1);
    }
    let values = e.mem.u32(base.wrapping_add(FIELD_VALUES));
    ni_free(e, values);
    e.mem.set_u32(base.wrapping_add(FIELD_VALUES), 0);
    typed_call!(super::FAMILY, 0x00a7_b300, extra_data::destruct(e, this));
}

// Typed from 00a937a0
/// `NiSwitchStringExtraData` member copy: copies `NiExtraData` base, validates index in `[0, size)`, deep-copies each string.
pub fn copy_members(e: &mut Engine, this: Ptr, dest: Ptr, cloning: u32) {
    typed_call!(
        super::FAMILY,
        0x00a7_b330,
        extra_data::copy_members(e, this, dest, cloning)
    );
    let (source, target) = (this.addr(), dest.addr());
    if e.mem.u32(source.wrapping_add(FIELD_VALUES)) == 0
        || e.mem.u32(source.wrapping_add(FIELD_SIZE)) == 0
    {
        e.mem.set_u32(target.wrapping_add(FIELD_VALUES), 0);
        e.mem.set_u32(target.wrapping_add(FIELD_SIZE), 0);
        return;
    }
    let size = e.mem.u32(source.wrapping_add(FIELD_SIZE));
    e.mem.set_u32(target.wrapping_add(FIELD_SIZE), size);
    let index = e.mem.u32(source.wrapping_add(FIELD_INDEX)) as i32;
    if index > -1 && index < e.mem.u32(source.wrapping_add(FIELD_SIZE)) as i32 {
        e.mem
            .set_u32(target.wrapping_add(FIELD_INDEX), index as u32);
    } else {
        e.mem
            .set_u32(target.wrapping_add(FIELD_INDEX), INVALID_INDEX);
    }
    let size = e.mem.u32(source.wrapping_add(FIELD_SIZE));
    let array = ni_alloc(e, size.wrapping_mul(4));
    e.mem.set_u32(target.wrapping_add(FIELD_VALUES), array);
    let mut i = 0u32;
    while i < e.mem.u32(source.wrapping_add(FIELD_SIZE)) {
        let text = e.mem.u32(
            e.mem
                .u32(source.wrapping_add(FIELD_VALUES))
                .wrapping_add(i.wrapping_mul(4)),
        );
        if text == 0 {
            let values = e.mem.u32(target.wrapping_add(FIELD_VALUES));
            e.mem.set_u32(values.wrapping_add(i.wrapping_mul(4)), 0);
        } else {
            let bytes = u32::try_from(e.mem.cstr(text).len())
                .unwrap_or(u32::MAX)
                .wrapping_add(1);
            let copy = ni_alloc(e, bytes);
            let values = e.mem.u32(target.wrapping_add(FIELD_VALUES));
            e.mem.set_u32(values.wrapping_add(i.wrapping_mul(4)), copy);
            let src_text = e.mem.u32(
                e.mem
                    .u32(source.wrapping_add(FIELD_VALUES))
                    .wrapping_add(i.wrapping_mul(4)),
            );
            let dst_copy = e.mem.u32(
                e.mem
                    .u32(target.wrapping_add(FIELD_VALUES))
                    .wrapping_add(i.wrapping_mul(4)),
            );
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_65a6,
                crate::crt::string_b::strcpy_s(e, Ptr::new(dst_copy), bytes, Ptr::new(src_text))
            );
        }
        i = i.wrapping_add(1);
    }
}

// Typed from 00a93870
/// `NiSwitchStringExtraData` stream creator (`CreateObject`): allocates and initializes a 0x18-byte instance.
pub fn create_object(e: &mut Engine) -> Ptr {
    let object = ni_new(e, SWITCH_STRING_SIZE);
    if object == 0 {
        return Ptr::NULL;
    }
    init_empty(e, object);
    Ptr::new(object)
}

// Typed from 00a938b0
/// `NiSwitchStringExtraData` scalar deleting destructor: runs `destruct` and frees 0x18 bytes if bit 0 is set.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00a9_3750, destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), SWITCH_STRING_SIZE);
    }
    this
}

// Typed from 00a938d0
/// `NiSwitchStringExtraData::CreateClone`: allocates 0x18 bytes, initializes when non-null, and runs `copy_members`.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let object = ni_new(e, SWITCH_STRING_SIZE);
    if object != 0 {
        init_empty(e, object);
    }
    typed_call!(
        super::FAMILY,
        0x00a9_37a0,
        copy_members(e, this, Ptr::new(object), cloning)
    );
    Ptr::new(object)
}

// Typed from 00a93930
/// `NiSwitchStringExtraData::LoadBinary`: loads base, string count, string entries and active index.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_b4a0,
        extra_data::load_binary(e, this, stream)
    );
    let base = this.addr();
    stream_io_stack(e, stream, false, base.wrapping_add(FIELD_SIZE), WORD_BYTES);
    let size = e.mem.u32(base.wrapping_add(FIELD_SIZE));
    if size == 0 {
        e.mem.set_u32(base.wrapping_add(FIELD_VALUES), 0);
    } else {
        let array = ni_alloc(e, size.wrapping_mul(4));
        e.mem.set_u32(base.wrapping_add(FIELD_VALUES), array);
        let mut i = 0u32;
        while i < e.mem.u32(base.wrapping_add(FIELD_SIZE)) {
            let slot = e
                .mem
                .u32(base.wrapping_add(FIELD_VALUES))
                .wrapping_add(i.wrapping_mul(4));
            e.call(STREAM_LOAD_C_STRING, &args![stream, slot]);
            i = i.wrapping_add(1);
        }
    }
    stream_io_stack(e, stream, false, base.wrapping_add(FIELD_INDEX), WORD_BYTES);
}

// Typed from 00a939d0
/// `NiSwitchStringExtraData::SaveBinary`: saves base, string count, string entries and active index.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_b2c0,
        extra_data::save_binary(e, this, stream)
    );
    let base = this.addr();
    stream_io_stack(e, stream, true, base.wrapping_add(FIELD_SIZE), WORD_BYTES);
    let mut i = 0u32;
    while i < e.mem.u32(base.wrapping_add(FIELD_SIZE)) {
        let text = e.mem.u32(
            e.mem
                .u32(base.wrapping_add(FIELD_VALUES))
                .wrapping_add(i.wrapping_mul(4)),
        );
        e.call(STREAM_SAVE_STRING, &args![stream, text]);
        i = i.wrapping_add(1);
    }
    stream_io_stack(e, stream, true, base.wrapping_add(FIELD_INDEX), WORD_BYTES);
}

// Typed from 00a93a60
/// `NiSwitchStringExtraData::GetViewerStrings`: appends base strings, class name, size, each string and index.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_b580,
        extra_data::get_viewer_strings(e, this, strings)
    );
    let base = this.addr();
    e.with_stack(4, |e, slot| {
        let class_name = e.global::<u32>(SWITCH_STRING_RTTI);
        let text = e.call(VIEWER_STRING_NAME, &args![class_name]).u32();
        append_slot_viewer_text(e, strings, slot.addr(), text);
        let size = e.mem.u32(base.wrapping_add(FIELD_SIZE));
        let text = e
            .call(VIEWER_STRING_UNSIGNED, &args![TEXT_SIZE, size])
            .u32();
        append_slot_viewer_text(e, strings, slot.addr(), text);
    });
    let mut i = 0u32;
    while i < e.mem.u32(base.wrapping_add(FIELD_SIZE)) {
        let value = e.mem.u32(
            e.mem
                .u32(base.wrapping_add(FIELD_VALUES))
                .wrapping_add(i.wrapping_mul(4)),
        );
        let text = e.call(VIEWER_STRING_TEXT, &args![TEXT_VALUE, value]).u32();
        store_viewer_string_inline(e, strings.addr(), text);
        i = i.wrapping_add(1);
    }
    let index = e.mem.u32(base.wrapping_add(FIELD_INDEX));
    let text = e.call(VIEWER_STRING_INT, &args![TEXT_INDEX, index]).u32();
    store_viewer_string_inline(e, strings.addr(), text);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_3680, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a9_3740, get_rtti() -> Ptr),
        entry!(0x00a9_3750, destruct(Ptr)),
        entry!(0x00a9_37a0, copy_members(Ptr, Ptr, u32)),
        entry!(0x00a9_3870, create_object() -> Ptr),
        entry!(0x00a9_38b0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a9_38d0, create_clone(Ptr, u32) -> Ptr),
        entry!(0x00a9_3930, load_binary(Ptr, Ptr)),
        entry!(0x00a9_39d0, save_binary(Ptr, Ptr)),
        entry!(0x00a9_3a60, get_viewer_strings(Ptr, Ptr)),
    ]
}
