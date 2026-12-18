//! `NiFogProperty`: default instance lifecycle, constructor, factory, cloning, equality,
//! binary I/O and viewer strings.

use super::helpers::{
    append_slot_bool_viewer, append_slot_viewer_text, assign_ref_counted, format_viewer_string,
    ni_new, release_ref, stream_io_one,
};
use super::{color, object, object_net, property};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiFogProperty` vtable, size, RTTI record and globals.
const FOG_PROPERTY_VTABLE: u32 = 0x010a_0e0c;
const FOG_PROPERTY_SIZE: u32 = 0x2c;
const FOG_PROPERTY_RTTI: u32 = 0x011f_5f34;
const FOG_DEFAULT_SLOT: u32 = 0x011f_5f3c;
const FOG_DEFAULT_COLOR: u32 = 0x011f_4998;

/// `NiFogProperty` field offsets and flag masks.
const FIELD_CONTROLLERS: u32 = 0x0c;
const FIELD_FLAGS: u32 = 0x18;
const FIELD_DEPTH: u32 = 0x1c;
const FIELD_COLOR: u32 = 0x20;
const ENABLE_BIT: u8 = 1;
const FUNCTION_MASK_BYTE: u8 = 6;
const KEEP_NON_FUNCTION_MASK: u16 = 0xfff9;
const LOW_THREE_BITS: u32 = 7;

/// `NiStream` offsets and version thresholds.
const STREAM_FILE_VERSION: u32 = 0xd8;
const STREAM_PROPERTY_FLAGS: u32 = 0x288;
const NEW_FLAGS_VERSION: u32 = 0x0500_0016;
const OWN_FLAGS_VERSION: u32 = 0x0a00_0102;

/// Viewer-string format strings, labels and allocation margin.
const FORMAT_Z_LINEAR: u32 = 0x010a_0dc4;
const FORMAT_RANGE_SQ: u32 = 0x010a_0dd8;
const FORMAT_VERTEX_ALPHA: u32 = 0x010a_0dec;
const VIEWER_STRING_EXTRA_BYTES: u32 = 0x14;
const TEXT_ENABLE: u32 = 0x0104_153c;
const TEXT_DEPTH: u32 = 0x010a_0eb4;
const TEXT_FUNCTION: u32 = 0x010a_0ea8;
const TEXT_COLOR: u32 = 0x010a_0ea0;

/// Initializes an `NiFogProperty` in place: `NiObjectNET` base, vtable, default flags,
/// depth 1.0 and default color from `FOG_DEFAULT_COLOR`.
fn init_fog_property(e: &mut Engine, object: u32) {
    typed_call!(
        super::FAMILY,
        0x00a5_c200,
        object_net::construct(e, Ptr::new(object))
    );
    e.mem.set_u32(object, FOG_PROPERTY_VTABLE);
    for offset in [0u32, 4, 8] {
        e.mem
            .set_u32(object + FIELD_COLOR + offset, 0.0f32.to_bits());
    }
    e.mem.set_u16(object + FIELD_FLAGS, 0);
    e.mem.set_u32(object + FIELD_DEPTH, 1.0f32.to_bits());
    for offset in [0u32, 4, 8] {
        let word = e.mem.u32(FOG_DEFAULT_COLOR + offset);
        e.mem.set_u32(object + FIELD_COLOR + offset, word);
    }
}

// Typed from 00a99e00
pub fn copy_members(e: &mut Engine, this: Ptr, clone: Ptr, cloning_process: Ptr) {
    let source = this.addr();
    let target = clone.addr();
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a5_d7a0,
        crate::dispatch::forward::forward_29(e, this, clone, cloning_process)
    );
    let flags = e.mem.u16(source + FIELD_FLAGS);
    e.mem.set_u16(target + FIELD_FLAGS, flags);
    let depth = x87_quiet_bits(e.mem.u32(source + FIELD_DEPTH));
    e.mem.set_u32(target + FIELD_DEPTH, depth);
    for offset in [0u32, 4, 8] {
        let word = e.mem.u32(source + FIELD_COLOR + offset);
        e.mem.set_u32(target + FIELD_COLOR + offset, word);
    }
}

// Typed from 00a99e50
pub fn get_viewer_string(e: &mut Engine, name: Ptr, function: u32) -> Ptr {
    let format = match function {
        0 => Some(FORMAT_Z_LINEAR),
        1 => Some(FORMAT_RANGE_SQ),
        2 => Some(FORMAT_VERTEX_ALPHA),
        _ => None,
    };
    format_viewer_string(e, name, VIEWER_STRING_EXTRA_BYTES, format)
}

// Typed from 00a99ed0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    init_fog_property(e, this.addr());
    this
}

// Typed from 00a99f60
pub fn create_clone(e: &mut Engine, this: Ptr, cloning_process: Ptr) -> Ptr {
    let base = this.addr();
    if e.mem.u32(base + FIELD_CONTROLLERS) == 0 {
        typed_call!(
            super::FAMILY,
            0x00a5_d450,
            object::copy_members(e, this, this, cloning_process)
        );
        return this;
    }
    let block = ni_new(e, FOG_PROPERTY_SIZE);
    let clone = if block == 0 {
        0
    } else {
        typed_call!(super::FAMILY, 0x00a9_9ed0, construct(e, Ptr::new(block))).addr()
    };
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a5_d7a0,
        crate::dispatch::forward::forward_29(e, this, Ptr::new(clone), cloning_process)
    );
    let flags = e.mem.u16(base + FIELD_FLAGS);
    e.mem.set_u16(clone.wrapping_add(FIELD_FLAGS), flags);
    let depth = x87_quiet_bits(e.mem.u32(base + FIELD_DEPTH));
    e.mem.set_u32(clone.wrapping_add(FIELD_DEPTH), depth);
    for offset in [0u32, 4, 8] {
        let word = e.mem.u32(base + FIELD_COLOR + offset);
        e.mem
            .set_u32(clone.wrapping_add(FIELD_COLOR + offset), word);
    }
    Ptr::new(clone)
}

// Typed from 00a99fd0
pub fn create_object(e: &mut Engine) -> Ptr {
    let block = ni_new(e, FOG_PROPERTY_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    init_fog_property(e, block);
    Ptr::new(block)
}

// Typed from 00a9a030
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        crate::animation::FAMILY,
        0x00a6_2140,
        crate::animation::forwarding::ni_sequence_stream_helper_is_equal(e, this, other)
    ) {
        return false;
    }
    let mine = e.mem.u8(this.addr() + FIELD_FLAGS);
    if (mine ^ e.mem.u8(other.addr().wrapping_add(FIELD_FLAGS))) & ENABLE_BIT != 0 {
        return false;
    }
    let a = x87_load32(e.mem.u32(this.addr() + FIELD_DEPTH));
    let b = x87_load32(e.mem.u32(other.addr().wrapping_add(FIELD_DEPTH)));
    if b != a {
        return false;
    }
    let mine = e.mem.u8(this.addr() + FIELD_FLAGS);
    if (mine ^ e.mem.u8(other.addr().wrapping_add(FIELD_FLAGS))) & FUNCTION_MASK_BYTE != 0 {
        return false;
    }
    !typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9090,
        crate::cell_refs::operations::multi_bound_marker_data_differs(
            e,
            Ptr::new(this.addr() + FIELD_COLOR),
            Ptr::new(other.addr().wrapping_add(FIELD_COLOR))
        )
    )
}

// Typed from 00a9a090
pub fn init_default(e: &mut Engine) {
    let block = ni_new(e, FOG_PROPERTY_SIZE);
    let default = if block == 0 {
        0
    } else {
        init_fog_property(e, block);
        block
    };
    assign_ref_counted(e, FOG_DEFAULT_SLOT, default);
}

// Typed from 00a9a120
pub fn shutdown_default(e: &mut Engine) {
    let default = e.mem.u32(FOG_DEFAULT_SLOT);
    if default != 0 {
        release_ref(e, default);
        e.mem.set_u32(FOG_DEFAULT_SLOT, 0);
    }
}

// Typed from 00a9a150
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_d7f0,
        property::load_binary(e, this, stream)
    );
    let base = this.addr();
    e.with_stack(4, |e, size_slot| {
        let version = e.mem.u32(stream.addr().wrapping_add(STREAM_FILE_VERSION));
        if version < OWN_FLAGS_VERSION {
            let flags = u32::from(e.mem.u16(stream.addr().wrapping_add(STREAM_PROPERTY_FLAGS)));
            e.mem.set_u16(base + FIELD_FLAGS, flags as u16);
            if e.mem.u32(stream.addr().wrapping_add(STREAM_FILE_VERSION)) < NEW_FLAGS_VERSION {
                let enable = (flags >> 1) & 1;
                let function = (flags >> 3) & 3;
                e.mem.set_u16(base + FIELD_FLAGS, 0);
                e.mem.set_u16(base + FIELD_FLAGS, enable as u16);
                let kept = e.mem.u16(base + FIELD_FLAGS) & KEEP_NON_FUNCTION_MASK;
                e.mem
                    .set_u16(base + FIELD_FLAGS, kept | (function * 2) as u16);
            } else {
                e.mem
                    .set_u16(base + FIELD_FLAGS, (flags & LOW_THREE_BITS) as u16);
            }
        } else {
            stream_io_one(e, stream, false, base + FIELD_FLAGS, 2, size_slot.addr(), 2);
        }
        stream_io_one(e, stream, false, base + FIELD_DEPTH, 4, size_slot.addr(), 4);
    });
    typed_call!(
        super::FAMILY,
        0x00a5_9be0,
        color::color_load_binary(e, Ptr::new(base + FIELD_COLOR), stream)
    );
}

// Typed from 00a9a230
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::animation::FAMILY,
        0x00a5_d7b0,
        crate::animation::forwarding::ni_sequence_stream_helper_save_binary(e, this, stream)
    );
    let base = this.addr();
    e.with_stack(4, |e, size_slot| {
        stream_io_one(e, stream, true, base + FIELD_FLAGS, 2, size_slot.addr(), 2);
        stream_io_one(e, stream, true, base + FIELD_DEPTH, 4, size_slot.addr(), 4);
    });
    typed_call!(
        super::FAMILY,
        0x00a6_9780,
        color::color_save_binary(e, Ptr::new(base + FIELD_COLOR), stream)
    );
}

// Typed from 00a9a2a0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_d850,
        property::get_viewer_strings(e, this, strings)
    );
    let base = this.addr();
    e.with_stack(4, |e, slot| {
        let class_name = e.global::<u32>(FOG_PROPERTY_RTTI);
        let text = super::helpers::viewer_class_name(e, Ptr::new(class_name));
        append_slot_viewer_text(e, strings, slot.addr(), text);
        let enable = e.mem.u8(base + FIELD_FLAGS) & ENABLE_BIT;
        append_slot_bool_viewer(e, strings, slot.addr(), TEXT_ENABLE, enable);
        let depth = x87_quiet_bits(e.mem.u32(base + FIELD_DEPTH));
        let text = super::helpers::viewer_f32_bits(e, TEXT_DEPTH, depth);
        append_slot_viewer_text(e, strings, slot.addr(), text);
        let function = (u32::from(e.mem.u16(base + FIELD_FLAGS)) >> 1) & 3;
        let text = typed_call!(
            super::FAMILY,
            0x00a9_9e50,
            get_viewer_string(e, Ptr::new(TEXT_FUNCTION), function)
        )
        .addr();
        append_slot_viewer_text(e, strings, slot.addr(), text);
        let text = typed_call!(
            super::FAMILY,
            0x00a6_96c0,
            color::color_get_viewer_string(e, Ptr::new(base + FIELD_COLOR), Ptr::new(TEXT_COLOR))
        )
        .addr();
        append_slot_viewer_text(e, strings, slot.addr(), text);
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_9e00, copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00a9_9e50, get_viewer_string(Ptr, u32) -> Ptr),
        entry!(0x00a9_9ed0, construct(Ptr) -> Ptr),
        entry!(0x00a9_9f60, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a9_9fd0, create_object() -> Ptr),
        entry!(0x00a9_a030, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a9_a090, init_default()),
        entry!(0x00a9_a120, shutdown_default()),
        entry!(0x00a9_a150, load_binary(Ptr, Ptr)),
        entry!(0x00a9_a230, save_binary(Ptr, Ptr)),
        entry!(0x00a9_a2a0, get_viewer_strings(Ptr, Ptr)),
    ]
}
