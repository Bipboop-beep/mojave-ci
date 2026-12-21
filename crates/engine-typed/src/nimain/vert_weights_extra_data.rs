//! `NiVertWeightsExtraData`: RTTI, equality, cloning, factory, deleting destructor, legacy
//! binary load and viewer strings.

use super::extra_data;
use super::helpers::{append_viewer_class_name, ni_new, ni_sized_delete, stream_io_one};
use engine_core::ptr::Ptr;
use engine_core::{entry, typed_call, AbiFn, Engine};

/// `NiVertWeightsExtraData` vtable, RTTI record and size.
const VERT_WEIGHTS_VTABLE: u32 = 0x0109_ee9c;
const VERT_WEIGHTS_RTTI: u32 = 0x011f_5b78;
const VERT_WEIGHTS_SIZE: u32 = 0x0c;

/// `NiStream` version offset and threshold below which legacy weights are drained.
const STREAM_VERSION_OFFSET: u32 = 0xd8;
const VERSION_WEIGHTS_REMOVED: u32 = 0x0500_0010;
const LOAD_FRAME_SIZE: u32 = 0x10;
const LOAD_WEIGHT_OFFSET: u32 = 0x04;
const LOAD_ARG_OFFSET: u32 = 0x0c;

fn allocate_vert_weights(e: &mut Engine) -> u32 {
    let block = ni_new(e, VERT_WEIGHTS_SIZE);
    if block != 0 {
        typed_call!(
            super::FAMILY,
            0x00a7_b2e0,
            extra_data::construct(e, Ptr::new(block))
        );
        e.mem.set_u32(block, VERT_WEIGHTS_VTABLE);
    }
    block
}

// Typed from 00a89b00
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> u32 {
    let answer = typed_call!(
        super::FAMILY,
        0x00a7_b3d0,
        extra_data::is_equal(e, this, other); registers this, other
    );
    (answer.u32() & 0xffff_ff00) | u32::from(answer.bool())
}

// Typed from 00a89b20
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(VERT_WEIGHTS_RTTI)
}

// Typed from 00a89b30
pub fn create_clone(e: &mut Engine, this: Ptr, cloning_process: Ptr) -> Ptr {
    let block = allocate_vert_weights(e);
    typed_call!(
        super::FAMILY,
        0x00a7_b330,
        extra_data::copy_members(e, this, Ptr::new(block), cloning_process.addr())
    );
    Ptr::new(block)
}

// Typed from 00a89b80
pub fn create_object(e: &mut Engine) -> Ptr {
    Ptr::new(allocate_vert_weights(e))
}

// Typed from 00a89bb0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), VERT_WEIGHTS_VTABLE);
    typed_call!(super::FAMILY, 0x00a7_b300, extra_data::destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), VERT_WEIGHTS_SIZE);
    }
    this
}

// Typed from 00a89be0
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    if e.mem.u32(stream.addr() + STREAM_VERSION_OFFSET) >= VERSION_WEIGHTS_REMOVED {
        return;
    }
    typed_call!(
        super::FAMILY,
        0x00a7_b4a0,
        extra_data::load_binary(e, this, stream)
    );
    e.with_stack(LOAD_FRAME_SIZE, |e, frame| {
        let size = frame.addr();
        let weight = frame.addr() + LOAD_WEIGHT_OFFSET;
        let argument = frame.addr() + LOAD_ARG_OFFSET;
        e.mem.set_u32(argument, stream.addr());
        stream_io_one(e, stream, false, argument, 4, size, 4);
        let mut i = 0u32;
        while i < e.mem.u32(argument) {
            stream_io_one(e, stream, false, weight, 4, size, 4);
            i = i.wrapping_add(1);
        }
    });
}

// Typed from 00a89c70
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_b580,
        extra_data::get_viewer_strings(e, this, strings)
    );
    append_viewer_class_name(e, VERT_WEIGHTS_RTTI, strings);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a8_9b00, is_equal(Ptr, Ptr) -> u32),
        entry!(0x00a8_9b20, get_rtti() -> Ptr),
        entry!(0x00a8_9b30, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a8_9b80, create_object() -> Ptr),
        entry!(0x00a8_9bb0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a8_9be0, load_binary(Ptr, Ptr)),
        entry!(0x00a8_9c70, get_viewer_strings(Ptr, Ptr)),
    ]
}
