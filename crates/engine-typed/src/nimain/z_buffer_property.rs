//! `NiZBufferProperty`: equality, cloning, binary load and viewer strings.

use super::helpers::{
    append_slot_bool_viewer, append_slot_viewer_text, low_u16, ni_new, stream_io_one,
    viewer_class_name, viewer_str,
};
use super::layout::NiObjectNET;
use super::{object, object_net, property};
use engine_core::ptr::Ptr;
use engine_core::{entry, typed_call, AbiFn, Engine};

/// `NiZBufferProperty` size, vtable, default flags and RTTI name pointer.
const ZBUFFER_PROPERTY_SIZE: u32 = 0x1c;
const ZBUFFER_PROPERTY_VTABLE: u32 = 0x0109_b7fc;
const DEFAULT_FLAGS: u16 = 0x000f;
const ZBUFFER_PROPERTY_RTTI_NAME: u32 = 0x011f_443c;

/// Field offsets on `NiZBufferProperty` and `NiStream`.
const CONTROLLERS_OFFSET: u32 = 0x0c;
const FLAGS_OFFSET: u32 = 0x18;
const STREAM_VERSION_OFFSET: u32 = 0xd8;
const STREAM_LEGACY_FLAGS_OFFSET: u32 = 0x288;

/// File-version thresholds for `NiZBufferProperty::LoadBinary`.
const VERSION_TEST_FUNC_START: u32 = 0x0401_0005;
const VERSION_FLAGS_FIELD: u32 = 0x0a00_0102;
const VERSION_PACKED_TEST_FUNC: u32 = 0x1401_0002;

/// Flag bit masks.
const ZTEST_MASK: u8 = 0x01;
const TEST_FUNC_MASK: u8 = 0x3c;
const LEGACY_FLAGS_MASK: u16 = 0x0003;
const TEST_FUNC_CLEAR_MASK: u16 = 0xffc3;

/// Stack frame layout in `GetViewerStrings`: 8-word name table (+0), return-address slot (+0x20),
/// reused argument slot (+0x24), and 6 caller stack words above it.
const VIEWER_FRAME_SIZE: u32 = 0x40;
const VIEWER_ARG_SLOT_OFFSET: u32 = 0x24;

/// Viewer-string label addresses and the 8 test-function enum names.
const NAME_Z_TEST: u32 = 0x0109_b920;
const NAME_Z_WRITE: u32 = 0x0109_b914;
const NAME_TEST_FUNCTION: u32 = 0x0109_b890;
const TEST_FUNCTION_NAMES: [u32; 8] = [
    0x0109_b908,
    0x0109_b8fc,
    0x0109_b8f0,
    0x0109_b8e0,
    0x0109_b8d0,
    0x0109_b8c0,
    0x0109_b8ac,
    0x0109_b8a0,
];

// Typed from 00a5f480
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let base_equal = typed_call!(
        crate::animation::FAMILY,
        0x00a6_2140,
        crate::animation::forwarding::ni_sequence_stream_helper_is_equal(e, this, other)
    );
    if !base_equal {
        return false;
    }
    if (e.mem.u8(other.addr() + FLAGS_OFFSET) ^ e.mem.u8(this.addr() + FLAGS_OFFSET)) & ZTEST_MASK
        != 0
    {
        return false;
    }
    let other_flags = e.mem.u8(other.addr() + FLAGS_OFFSET);
    let flags = e.mem.u8(this.addr() + FLAGS_OFFSET);
    if ((other_flags >> 1) ^ (flags >> 1)) & 1 != 0 {
        return false;
    }
    (other_flags ^ flags) & TEST_FUNC_MASK == 0
}

// Typed from 00a5f510
pub fn create_clone(e: &mut Engine, this: Ptr, cloning_process: Ptr) -> Ptr {
    if e.mem.u32(this.addr() + CONTROLLERS_OFFSET) == 0 {
        typed_call!(
            super::FAMILY,
            0x00a5_d450,
            object::copy_members(e, this, this, cloning_process)
        );
        return this;
    }
    let block = ni_new(e, ZBUFFER_PROPERTY_SIZE);
    let clone = if block == 0 {
        0
    } else {
        typed_call!(
            super::FAMILY,
            0x00a5_c200,
            object_net::construct(e, Ptr::<NiObjectNET>::new(block))
        );
        e.mem.set_u32(block, ZBUFFER_PROPERTY_VTABLE);
        e.mem.set_u16(block + FLAGS_OFFSET, DEFAULT_FLAGS);
        block
    };
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a5_d7a0,
        crate::dispatch::forward::forward_29(e, this, Ptr::new(clone), cloning_process)
    );
    let flags = e.mem.u16(this.addr() + FLAGS_OFFSET);
    e.mem.set_u16(clone.wrapping_add(FLAGS_OFFSET), flags);
    Ptr::new(clone)
}

// Typed from 00a5f580
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_d7f0,
        property::load_binary(e, this, stream)
    );
    let flags_at = this.addr() + FLAGS_OFFSET;
    e.with_stack(8, |e, frame| {
        let word = frame.addr();
        let count = frame.addr() + 4;
        e.mem.set_u32(word, this.addr());
        if e.mem.u32(stream.addr() + STREAM_VERSION_OFFSET) < VERSION_FLAGS_FIELD {
            let flags = e.mem.u16(stream.addr() + STREAM_LEGACY_FLAGS_OFFSET) & LEGACY_FLAGS_MASK;
            e.mem.set_u16(flags_at, flags);
        } else {
            stream_io_one(e, stream, false, flags_at, 2, count, 2);
        }
        let version = e.mem.u32(stream.addr() + STREAM_VERSION_OFFSET);
        if (VERSION_TEST_FUNC_START..VERSION_PACKED_TEST_FUNC).contains(&version) {
            stream_io_one(e, stream, false, word, 4, count, 4);
            let function = low_u16(e.mem.u32(word).wrapping_mul(4));
            let flags = (e.mem.u16(flags_at) & TEST_FUNC_CLEAR_MASK) | function;
            e.mem.set_u16(flags_at, flags);
        }
    });
}

// Typed from 00a5f640
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_d850,
        property::get_viewer_strings(e, this, strings)
    );
    // Test function is 4 bits while the stack table has 8 entries; indices 8..15 read above
    // the table into the return-address, argument and caller stack words.
    e.with_stack(VIEWER_FRAME_SIZE, |e, frame| {
        let table = frame.addr();
        let slot = table + VIEWER_ARG_SLOT_OFFSET;
        e.mem.set_u32(slot, strings.addr());
        let class_name = e.global::<u32>(ZBUFFER_PROPERTY_RTTI_NAME);
        let text = viewer_class_name(e, Ptr::new(class_name));
        append_slot_viewer_text(e, strings, slot, text);

        let flags = e.mem.u8(this.addr() + FLAGS_OFFSET);
        append_slot_bool_viewer(e, strings, slot, NAME_Z_TEST, flags & ZTEST_MASK);

        let flags = e.mem.u8(this.addr() + FLAGS_OFFSET);
        append_slot_bool_viewer(e, strings, slot, NAME_Z_WRITE, (flags >> 1) & 1);

        let index = (u32::from(e.mem.u16(this.addr() + FLAGS_OFFSET)) >> 2) & 0xf;
        for (i, &name) in TEST_FUNCTION_NAMES.iter().enumerate() {
            let offset = u32::try_from(i).unwrap_or(0).wrapping_mul(4);
            e.mem.set_u32(table + offset, name);
        }
        let function_name = e.mem.u32(table + index.wrapping_mul(4));
        let text = viewer_str(e, NAME_TEST_FUNCTION, Ptr::new(function_name));
        append_slot_viewer_text(e, strings, slot, text);
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a5_f480, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a5_f510, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a5_f580, load_binary(Ptr, Ptr)),
        entry!(0x00a5_f640, get_viewer_strings(Ptr, Ptr)),
    ]
}
