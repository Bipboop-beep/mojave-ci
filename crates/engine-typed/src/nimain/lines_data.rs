//! `NiLinesData`: equality, RTTI, deleting destructor, streaming and viewer strings
//! (`00a8a730`..`00a8a9b0`).

use super::geometry_data;
use super::helpers::{
    append_slot_viewer_text, ni_alloc, ni_free, ni_sized_delete, stream_io_one, VIEWER_STRING_NAME,
    VIEWER_STRING_POINTER,
};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiLinesData` RTTI, vtable, size, field offsets and viewer label.
const LINES_DATA_RTTI: u32 = 0x011f_5b88;
const LINES_DATA_VTABLE: u32 = 0x0109_f23c;
const LINES_DATA_SIZE: u32 = 0x44;
const FIELD_VERTEX_COUNT: u32 = 0x08;
const FIELD_FLAGS: u32 = 0x40;
const LABEL_FLAGS: u32 = 0x0109_f2e0;

// Typed from 00a8a730
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        super::FAMILY,
        0x00a6_7840,
        geometry_data::is_equal(e, this, other)
    ) {
        return false;
    }
    let mine = e.mem.u32(this.addr() + FIELD_FLAGS);
    let theirs = e.mem.u32(other.addr() + FIELD_FLAGS);
    if (mine != 0) != (theirs != 0) {
        return false;
    }
    if mine != 0 {
        let count = e.mem.u16(this.addr() + FIELD_VERTEX_COUNT);
        let mut index = 0u16;
        while index < count {
            let at = u32::from(index);
            if e.mem.u8(mine.wrapping_add(at)) != e.mem.u8(theirs.wrapping_add(at)) {
                return false;
            }
            index = index.wrapping_add(1);
        }
    }
    true
}

// Typed from 00a8a7b0
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(LINES_DATA_RTTI)
}

// Typed from 00a8a7c0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let array = e.mem.u32(this.addr() + FIELD_FLAGS);
    e.mem.set_u32(this.addr(), LINES_DATA_VTABLE);
    ni_free(e, array);
    typed_call!(
        crate::geometry::FAMILY,
        0x00a6_7c70,
        crate::geometry::lifecycle::destruct(e, this)
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), LINES_DATA_SIZE);
    }
    this
}

// Typed from 00a8a800
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::geometry::FAMILY,
        0x00a6_7ea0,
        crate::geometry::lifecycle::load_binary(e, this, stream)
    );
    let count = u32::from(e.mem.u16(this.addr() + FIELD_VERTEX_COUNT));
    let array = ni_alloc(e, count);
    let count = u32::from(e.mem.u16(this.addr() + FIELD_VERTEX_COUNT));
    e.mem.set_u32(this.addr() + FIELD_FLAGS, array);
    e.with_stack(4, |e, size| {
        stream_io_one(e, stream, false, array, count, size.addr(), 1);
    });
}

// Typed from 00a8a850
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::geometry::FAMILY,
        0x00a6_8520,
        crate::geometry::lifecycle::save_binary(e, this, stream)
    );
    let count = u32::from(e.mem.u16(this.addr() + FIELD_VERTEX_COUNT));
    let array = e.mem.u32(this.addr() + FIELD_FLAGS);
    e.with_stack(4, |e, size| {
        stream_io_one(e, stream, true, array, count, size.addr(), 1);
    });
}

// Typed from 00a8a890
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a6_88b0,
        geometry_data::get_viewer_strings(e, this, strings)
    );
    e.with_stack(4, |e, slot| {
        let s = slot.addr();
        let name = e.global::<u32>(LINES_DATA_RTTI);
        let text = e.call(VIEWER_STRING_NAME, &args![name]).u32();
        append_slot_viewer_text(e, strings, s, text);
        let array = e.mem.u32(this.addr() + FIELD_FLAGS);
        let text = e
            .call(VIEWER_STRING_POINTER, &args![LABEL_FLAGS, array])
            .u32();
        append_slot_viewer_text(e, strings, s, text);
    });
}

// Typed from 00a8a9a0
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a6_77e0,
        geometry_data::link_object(e, this, stream)
    );
}

// Typed from 00a8a9b0
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    typed_call!(
        super::FAMILY,
        0x00a6_6f50,
        geometry_data::register_streamables(e, this, stream)
    )
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a8_a730, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a8_a7b0, get_rtti() -> Ptr),
        entry!(0x00a8_a7c0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a8_a800, load_binary(Ptr, Ptr)),
        entry!(0x00a8_a850, save_binary(Ptr, Ptr)),
        entry!(0x00a8_a890, get_viewer_strings(Ptr, Ptr)),
        entry!(0x00a8_a9a0, link_object(Ptr, Ptr)),
        entry!(0x00a8_a9b0, register_streamables(Ptr, Ptr) -> bool),
    ]
}
