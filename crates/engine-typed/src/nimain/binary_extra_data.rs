//! `NiBinaryExtraData`: factory, cloning, equality, binary load/save, streamables thunk
//! and viewer strings.

use super::extra_data;
use super::helpers::{
    append_slot_viewer_text, ni_alloc, ni_new, stream_io_one, VIEWER_STRING_NAME,
    VIEWER_STRING_UNSIGNED,
};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiBinaryExtraData` vtable, size, RTTI and field offsets.
const BINARY_EXTRA_DATA_VTABLE: u32 = 0x0102_e394;
const BINARY_EXTRA_DATA_SIZE: u32 = 0x14;
const BINARY_EXTRA_DATA_RTTI_NAME: u32 = 0x011f_4ab8;
const NAME_SIZE: u32 = 0x0109_df4c;
const DATA_PTR: u32 = 0x0c;
const DATA_SIZE: u32 = 0x10;

// Typed from 00a89ae0
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    typed_call!(
        super::FAMILY,
        0x00a7_b290,
        extra_data::register_streamables(e, this, stream)
    )
}

// Typed from 00a7f870
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if other.is_null() {
        return false;
    }
    let mut size = e.mem.u32(this.addr() + DATA_SIZE);
    if size != e.mem.u32(other.addr() + DATA_SIZE) {
        return false;
    }
    let mut theirs = e.mem.u32(other.addr() + DATA_PTR);
    let mut ours = e.mem.u32(this.addr() + DATA_PTR);
    while size >= 4 {
        if e.mem.u32(ours) != e.mem.u32(theirs) {
            return false;
        }
        size -= 4;
        theirs = theirs.wrapping_add(4);
        ours = ours.wrapping_add(4);
    }
    for index in 0..size {
        if e.mem.u8(theirs.wrapping_add(index)) != e.mem.u8(ours.wrapping_add(index)) {
            return false;
        }
    }
    true
}

// Typed from 00a7f8e0
pub fn create_object(e: &mut Engine) -> Ptr {
    let block = ni_new(e, BINARY_EXTRA_DATA_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        super::FAMILY,
        0x00a7_b2e0,
        extra_data::construct(e, Ptr::new(block))
    );
    e.mem.set_u32(block, BINARY_EXTRA_DATA_VTABLE);
    e.mem.set_u32(block + DATA_SIZE, 0);
    e.mem.set_u32(block + DATA_PTR, 0);
    Ptr::new(block)
}

// Typed from 00a7f920
pub fn create_clone(e: &mut Engine, this: Ptr, cloning_process: Ptr) -> Ptr {
    let clone = typed_call!(super::FAMILY, 0x00a7_f8e0, create_object(e)).addr();
    typed_call!(
        super::FAMILY,
        0x00a7_b330,
        extra_data::copy_members(e, this, Ptr::new(clone), cloning_process.addr())
    );
    let size = e.mem.u32(this.addr() + DATA_SIZE);
    if size == 0 {
        e.mem.set_u32(clone.wrapping_add(DATA_SIZE), 0);
        e.mem.set_u32(clone.wrapping_add(DATA_PTR), 0);
        return Ptr::new(clone);
    }
    let bytes = ni_alloc(e, size);
    e.mem.set_u32(clone.wrapping_add(DATA_PTR), bytes);
    let size = e.mem.u32(this.addr() + DATA_SIZE);
    let source = e.mem.u32(this.addr() + DATA_PTR);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(e, bytes, source, size)
    );
    let size = e.mem.u32(this.addr() + DATA_SIZE);
    e.mem.set_u32(clone.wrapping_add(DATA_SIZE), size);
    Ptr::new(clone)
}

// Typed from 00a7f9a0
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_b4a0,
        extra_data::load_binary(e, this, stream)
    );
    e.with_stack(4, |e, count| {
        let size_at = this.addr() + DATA_SIZE;
        stream_io_one(e, stream, false, size_at, 4, count.addr(), 4);
        let size = e.mem.u32(size_at);
        if size == 0 {
            return;
        }
        let bytes = ni_alloc(e, size);
        let size = e.mem.u32(size_at);
        e.mem.set_u32(this.addr() + DATA_PTR, bytes);
        stream_io_one(e, stream, false, bytes, size, count.addr(), 1);
    });
}

// Typed from 00a7fa20
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_b2c0,
        extra_data::save_binary(e, this, stream)
    );
    e.with_stack(4, |e, count| {
        let size_at = this.addr() + DATA_SIZE;
        stream_io_one(e, stream, true, size_at, 4, count.addr(), 4);
        let size = e.mem.u32(size_at);
        if size == 0 {
            return;
        }
        let bytes = e.mem.u32(this.addr() + DATA_PTR);
        stream_io_one(e, stream, true, bytes, size, count.addr(), 1);
    });
}

// Typed from 00a7fa90
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_b580,
        extra_data::get_viewer_strings(e, this, strings)
    );
    e.with_stack(4, |e, slot| {
        let class_name = e.global::<u32>(BINARY_EXTRA_DATA_RTTI_NAME);
        let text = e.call(VIEWER_STRING_NAME, &args![class_name]).u32();
        append_slot_viewer_text(e, strings, slot.addr(), text);
        let size = e.mem.u32(this.addr() + DATA_SIZE);
        let text = e
            .call(VIEWER_STRING_UNSIGNED, &args![NAME_SIZE, size])
            .u32();
        append_slot_viewer_text(e, strings, slot.addr(), text);
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a8_9ae0, register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a7_f870, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a7_f8e0, create_object() -> Ptr),
        entry!(0x00a7_f920, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a7_f9a0, load_binary(Ptr, Ptr)),
        entry!(0x00a7_fa20, save_binary(Ptr, Ptr)),
        entry!(0x00a7_fa90, get_viewer_strings(Ptr, Ptr)),
    ]
}
