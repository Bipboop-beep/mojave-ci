//! `NiVertexColorProperty`: equality, enum viewer strings, cloning, factory, binary load and
//! viewer-string output.

use super::helpers::{
    append_slot_viewer_text, format_viewer_string, low_u16, ni_new, stream_io_one,
    viewer_class_name,
};
use super::layout::NiObjectNET;
use super::{object, object_net, property};
use engine_core::ptr::Ptr;
use engine_core::{entry, typed_call, AbiFn, Engine};

/// `NiVertexColorProperty` size, vtable, default flags and RTTI name pointer.
const VERTEX_COLOR_PROPERTY_SIZE: u32 = 0x1c;
const VERTEX_COLOR_PROPERTY_VTABLE: u32 = 0x0109_b72c;
const DEFAULT_FLAGS: u16 = 0x0008;
const VERTEX_COLOR_PROPERTY_RTTI_NAME: u32 = 0x011f_4430;

/// Field offsets on `NiVertexColorProperty` and `NiStream`.
const CONTROLLERS_OFFSET: u32 = 0x0c;
const FLAGS_OFFSET: u32 = 0x18;
const STREAM_VERSION_OFFSET: u32 = 0xd8;
const STREAM_LEGACY_FLAGS_OFFSET: u32 = 0x288;

/// File-version thresholds for `NiVertexColorProperty::LoadBinary`.
const VERSION_FLAGS_FIELD: u32 = 0x0a00_0102;
const VERSION_PACKED_MODES: u32 = 0x1401_0002;

/// Flag masks and shifts for source mode (bits 4-5) and lighting mode (bit 3).
const SOURCE_MODE_MASK: u8 = 0x30;
const LIGHTING_MODE_MASK: u8 = 0x08;
const SOURCE_MODE_CLEAR_MASK: u16 = 0xffcf;
const LIGHTING_MODE_CLEAR_MASK: u16 = 0xfff7;
const LEGACY_FLAGS_MASK: u16 = 0x0007;

/// Viewer-string format addresses and buffer padding (`0x1a` bytes beyond `strlen(name)`).
const ENUM_VIEWER_PADDING: u32 = 0x1a;
const FORMAT_UNKNOWN: u32 = 0x0109_b2ec;
const FORMAT_SOURCE_IGNORE: u32 = 0x0109_b6c0;
const FORMAT_SOURCE_EMISSIVE: u32 = 0x0109_b6d4;
const FORMAT_SOURCE_AMB_DIFF: u32 = 0x0109_b6ec;
const FORMAT_LIGHTING_E: u32 = 0x0109_b704;
const FORMAT_LIGHTING_E_A_D: u32 = 0x0109_b714;
const NAME_SOURCE_MODE: u32 = 0x0109_b7d0;
const NAME_LIGHTING_MODE: u32 = 0x0109_b7c0;

fn allocate_vertex_color_property(e: &mut Engine) -> u32 {
    let block = ni_new(e, VERTEX_COLOR_PROPERTY_SIZE);
    if block == 0 {
        return 0;
    }
    typed_call!(
        super::FAMILY,
        0x00a5_c200,
        object_net::construct(e, Ptr::<NiObjectNET>::new(block))
    );
    e.mem.set_u32(block, VERTEX_COLOR_PROPERTY_VTABLE);
    e.mem.set_u16(block + FLAGS_OFFSET, DEFAULT_FLAGS);
    block
}

// Typed from 00a5f090
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let base_equal = typed_call!(
        crate::animation::FAMILY,
        0x00a6_2140,
        crate::animation::forwarding::ni_sequence_stream_helper_is_equal(e, this, other)
    );
    if !base_equal {
        return false;
    }
    let differ = e.mem.u8(other.addr() + FLAGS_OFFSET) ^ e.mem.u8(this.addr() + FLAGS_OFFSET);
    if differ & SOURCE_MODE_MASK != 0 {
        return false;
    }
    differ & LIGHTING_MODE_MASK == 0
}

// Typed from 00a5f0d0
pub fn source_mode_viewer_string(e: &mut Engine, name: Ptr, mode: u32) -> Ptr {
    let format = match mode {
        0 => FORMAT_SOURCE_IGNORE,
        1 => FORMAT_SOURCE_EMISSIVE,
        2 => FORMAT_SOURCE_AMB_DIFF,
        _ => FORMAT_UNKNOWN,
    };
    format_viewer_string(e, name, ENUM_VIEWER_PADDING, Some(format))
}

// Typed from 00a5f160
pub fn lighting_mode_viewer_string(e: &mut Engine, name: Ptr, mode: u32) -> Ptr {
    let format = match mode {
        0 => FORMAT_LIGHTING_E,
        1 => FORMAT_LIGHTING_E_A_D,
        _ => FORMAT_UNKNOWN,
    };
    format_viewer_string(e, name, ENUM_VIEWER_PADDING, Some(format))
}

// Typed from 00a5f210
pub fn create_clone(e: &mut Engine, this: Ptr, cloning_process: Ptr) -> Ptr {
    if e.mem.u32(this.addr() + CONTROLLERS_OFFSET) == 0 {
        typed_call!(
            super::FAMILY,
            0x00a5_d450,
            object::copy_members(e, this, this, cloning_process)
        );
        return this;
    }
    let clone = allocate_vertex_color_property(e);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a5_d7a0,
        crate::dispatch::forward::forward_29(e, this, Ptr::new(clone), cloning_process)
    );
    let flags = e.mem.u16(this.addr() + FLAGS_OFFSET);
    e.mem.set_u16(clone.wrapping_add(FLAGS_OFFSET), flags);
    Ptr::new(clone)
}

// Typed from 00a5f280
pub fn create_object(e: &mut Engine) -> Ptr {
    Ptr::new(allocate_vertex_color_property(e))
}

// Typed from 00a5f2b0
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
        if e.mem.u32(stream.addr() + STREAM_VERSION_OFFSET) < VERSION_PACKED_MODES {
            stream_io_one(e, stream, false, word, 4, count, 4);
            let source = low_u16(e.mem.u32(word) << 4);
            let flags = (e.mem.u16(flags_at) & SOURCE_MODE_CLEAR_MASK) | source;
            e.mem.set_u16(flags_at, flags);
            stream_io_one(e, stream, false, word, 4, count, 4);
            let lighting = low_u16(e.mem.u32(word).wrapping_mul(8));
            let flags = (e.mem.u16(flags_at) & LIGHTING_MODE_CLEAR_MASK) | lighting;
            e.mem.set_u16(flags_at, flags);
        }
    });
}

// Typed from 00a5f3a0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_d850,
        property::get_viewer_strings(e, this, strings)
    );
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let class_name = e.global::<u32>(VERTEX_COLOR_PROPERTY_RTTI_NAME);
        let text = viewer_class_name(e, Ptr::new(class_name));
        append_slot_viewer_text(e, strings, slot, text);

        let flags = u32::from(e.mem.u16(this.addr() + FLAGS_OFFSET));
        let text = typed_call!(
            super::FAMILY,
            0x00a5_f0d0,
            source_mode_viewer_string(e, Ptr::new(NAME_SOURCE_MODE), (flags >> 4) & 3)
        )
        .addr();
        append_slot_viewer_text(e, strings, slot, text);

        let flags = u32::from(e.mem.u16(this.addr() + FLAGS_OFFSET));
        let text = typed_call!(
            super::FAMILY,
            0x00a5_f160,
            lighting_mode_viewer_string(e, Ptr::new(NAME_LIGHTING_MODE), (flags >> 3) & 1)
        )
        .addr();
        append_slot_viewer_text(e, strings, slot, text);
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a5_f090, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a5_f0d0, source_mode_viewer_string(Ptr, u32) -> Ptr),
        entry!(0x00a5_f160, lighting_mode_viewer_string(Ptr, u32) -> Ptr),
        entry!(0x00a5_f210, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a5_f280, create_object() -> Ptr),
        entry!(0x00a5_f2b0, load_binary(Ptr, Ptr)),
        entry!(0x00a5_f3a0, get_viewer_strings(Ptr, Ptr)),
    ]
}
