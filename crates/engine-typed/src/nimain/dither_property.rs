//! `NiDitherProperty`: RTTI, factory, cloning, binary load and viewer strings.

use super::helpers::{
    append_slot_bool_viewer, append_slot_viewer_text, ni_new, stream_io_one, VIEWER_STRING_NAME,
};
use super::{object_net, property};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiDitherProperty` vtable, size, RTTI record and field offset.
const DITHER_PROPERTY_VTABLE: u32 = 0x010a_0f6c;
const DITHER_PROPERTY_SIZE: u32 = 0x1c;
const DITHER_PROPERTY_RTTI: u32 = 0x011f_5f48;
const FIELD_FLAGS: u32 = 0x18;

/// `NiStream` offsets and version gate.
const STREAM_FILE_VERSION: u32 = 0xd8;
const STREAM_PROPERTY_FLAGS: u32 = 0x288;
const OWN_FLAGS_VERSION: u32 = 0x0a00_0102;

/// Viewer-string label.
const TEXT_M_B_DITHER: u32 = 0x010a_1000;

/// Allocates and initializes an `NiDitherProperty` with zero flags, or null on OOM.
fn new_dither_property(e: &mut Engine) -> u32 {
    let block = ni_new(e, DITHER_PROPERTY_SIZE);
    if block == 0 {
        return 0;
    }
    typed_call!(
        super::FAMILY,
        0x00a5_c200,
        object_net::construct(e, Ptr::new(block))
    );
    e.mem.set_u32(block, DITHER_PROPERTY_VTABLE);
    e.mem.set_u16(block + FIELD_FLAGS, 0);
    block
}

// Typed from 00a95190
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_d7f0,
        property::load_binary(e, this, stream)
    );
    if e.mem.u32(stream.addr().wrapping_add(STREAM_FILE_VERSION)) < OWN_FLAGS_VERSION {
        let flags = e.mem.u16(stream.addr().wrapping_add(STREAM_PROPERTY_FLAGS)) & 1;
        e.mem.set_u16(this.addr().wrapping_add(FIELD_FLAGS), flags);
        return;
    }
    e.with_stack(4, |e, size_slot| {
        stream_io_one(
            e,
            stream,
            false,
            this.addr().wrapping_add(FIELD_FLAGS),
            2,
            size_slot.addr(),
            2,
        );
    });
}

// Typed from 00a9a5e0
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(DITHER_PROPERTY_RTTI)
}

// Typed from 00a9a5f0
pub fn create_clone(e: &mut Engine, this: Ptr, cloning_process: Ptr) -> Ptr {
    let clone = new_dither_property(e);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a5_d7a0,
        crate::dispatch::forward::forward_29(e, this, Ptr::new(clone), cloning_process)
    );
    let flags = e.mem.u16(this.addr() + FIELD_FLAGS);
    e.mem.set_u16(clone.wrapping_add(FIELD_FLAGS), flags);
    Ptr::new(clone)
}

// Typed from 00a9a640
pub fn create_object(e: &mut Engine) -> Ptr {
    Ptr::new(new_dither_property(e))
}

// Typed from 00a9a670
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_d850,
        property::get_viewer_strings(e, this, strings)
    );
    e.with_stack(4, |e, slot| {
        let class_name = e.global::<u32>(DITHER_PROPERTY_RTTI);
        let text = e.call(VIEWER_STRING_NAME, &args![class_name]).u32();
        append_slot_viewer_text(e, strings, slot.addr(), text);
        let dither = e.mem.u8(this.addr() + FIELD_FLAGS) & 1;
        append_slot_bool_viewer(e, strings, slot.addr(), TEXT_M_B_DITHER, dither);
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_5190, load_binary(Ptr, Ptr)),
        entry!(0x00a9_a5e0, get_rtti() -> Ptr),
        entry!(0x00a9_a5f0, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a9_a640, create_object() -> Ptr),
        entry!(0x00a9_a670, get_viewer_strings(Ptr, Ptr)),
    ]
}
