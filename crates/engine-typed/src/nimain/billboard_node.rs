//! `NiBillboardNode`: remaining streaming, factory, cloning, equality and viewer strings.

use super::helpers::{
    append_slot_viewer_text, enum_viewer_string, ni_new, stream_io_one, VIEWER_STRING_NAME,
};
use super::node;
use crate::geometry::low_half;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiBillboardNode` size, vtable, RTTI and field offsets.
const BILLBOARD_NODE_SIZE: u32 = 0xb4;
const BILLBOARD_NODE_VTABLE: u32 = 0x0102_bf44;
const BILLBOARD_NODE_RTTI: u32 = 0x011f_4aa0;
const FLAGS_OFFSET: u32 = 0xac;
const SAVED_TIME_OFFSET: u32 = 0xb0;
const DEFAULT_BILLBOARD_FLAGS: u16 = 9;
const LABEL_MODE: u32 = 0x0109_debc;

/// `NiStream` offsets and version thresholds.
const STREAM_VERSION: u32 = 0xd8;
const STREAM_LEGACY_FLAGS: u32 = 0x284;
const VERSION_SHIFTED_FLAGS: u32 = 0x0402_0003;
const VERSION_FLAGS_IN_SUBCLASS: u32 = 0x0a00_0102;

fn construct_default(e: &mut Engine, block: u32) {
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_ecb0,
        crate::scene::node::node_new(e, Ptr::new(block), 0)
    );
    e.mem.set_u32(block.wrapping_add(SAVED_TIME_OFFSET), 0);
    e.mem
        .set_u16(block.wrapping_add(FLAGS_OFFSET), DEFAULT_BILLBOARD_FLAGS);
    e.mem.set_u32(block, BILLBOARD_NODE_VTABLE);
}

// Typed from 00a93c40
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    typed_call!(
        super::FAMILY,
        0x00a5_e5b0,
        node::register_streamables(e, this, stream.addr())
    )
}

// Typed from 00a9a730
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_e9d0,
        node::link_object(e, this, stream.addr())
    );
}

// Typed from 00a7e770
pub fn create_object(e: &mut Engine) -> Ptr {
    let block = ni_new(e, BILLBOARD_NODE_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    construct_default(e, block);
    Ptr::new(block)
}

// Typed from 00a7e710
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let block = ni_new(e, BILLBOARD_NODE_SIZE);
    if block != 0 {
        construct_default(e, block);
    }
    typed_call!(
        super::FAMILY,
        0x00a5_dc80,
        node::copy_members(e, this, block, cloning)
    );
    let flags = e.mem.u16(this.addr() + FLAGS_OFFSET);
    e.mem.set_u16(block.wrapping_add(FLAGS_OFFSET), flags);
    Ptr::new(block)
}

// Typed from 00a7e7b0
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_dd40,
        node::load_binary(e, this, stream.addr())
    );
    let flags_at = this.addr().wrapping_add(FLAGS_OFFSET);
    let version = e.mem.u32(stream.addr().wrapping_add(STREAM_VERSION));
    if version < VERSION_FLAGS_IN_SUBCLASS {
        let mut flags = u32::from(e.mem.u16(stream.addr().wrapping_add(STREAM_LEGACY_FLAGS)));
        e.mem.set_u16(flags_at, low_half(flags));
        if version < VERSION_SHIFTED_FLAGS {
            flags = ((flags & 0xe000) << 1) | (flags & 0x1fff);
            e.mem.set_u16(flags_at, low_half(flags));
        }
        let shifted = e.mem.u16(flags_at) >> 6;
        e.mem.set_u16(flags_at, shifted);
    } else {
        e.with_stack(4, |e, size| {
            stream_io_one(e, stream, false, flags_at, 2, size.addr(), 2);
        });
    }
    let flags = e.mem.u16(flags_at) | 8;
    e.mem.set_u16(flags_at, flags);
}

// Typed from 00a7db30
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        super::FAMILY,
        0x00a5_e600,
        node::is_equal(e, this, other.addr())
    ) {
        return false;
    }
    (e.mem.u8(other.addr() + FLAGS_OFFSET) ^ e.mem.u8(this.addr() + FLAGS_OFFSET)) & 7 == 0
}

// Typed from 00a7db60
pub fn get_viewer_string(e: &mut Engine, name: Ptr, mode: u32) -> Ptr {
    let format = match mode {
        0 => Some(0x0109_de98),
        1 => Some(0x0109_de80),
        2 => Some(0x0109_de68),
        3 => Some(0x0109_de50),
        4 => Some(0x0109_de38),
        5 => Some(0x0109_de20),
        _ => None,
    };
    enum_viewer_string(e, name, format)
}

// Typed from 00a7e850
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_e880,
        node::save_binary(e, this, stream.addr())
    );
    e.with_stack(4, |e, count| {
        stream_io_one(
            e,
            stream,
            true,
            this.addr() + FLAGS_OFFSET,
            2,
            count.addr(),
            2,
        );
    });
}

// Typed from 00a7e890
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_ea70,
        node::get_viewer_strings(e, this, strings.addr())
    );
    e.with_stack(4, |e, slot| {
        let class_name = e.global::<u32>(BILLBOARD_NODE_RTTI);
        let text = e.call(VIEWER_STRING_NAME, &args![class_name]).u32();
        append_slot_viewer_text(e, strings, slot.addr(), text);
        let mode = u32::from(e.mem.u16(this.addr() + FLAGS_OFFSET)) & 7;
        let text = typed_call!(
            super::FAMILY,
            0x00a7_db60,
            get_viewer_string(e, Ptr::new(LABEL_MODE), mode)
        );
        append_slot_viewer_text(e, strings, slot.addr(), text.addr());
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_3c40, register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a9_a730, link_object(Ptr, Ptr)),
        entry!(0x00a7_e770, create_object() -> Ptr),
        entry!(0x00a7_e710, create_clone(Ptr, u32) -> Ptr),
        entry!(0x00a7_e7b0, load_binary(Ptr, Ptr)),
        entry!(0x00a7_db30, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a7_db60, get_viewer_string(Ptr, u32) -> Ptr),
        entry!(0x00a7_e850, save_binary(Ptr, Ptr)),
        entry!(0x00a7_e890, get_viewer_strings(Ptr, Ptr)),
    ]
}
