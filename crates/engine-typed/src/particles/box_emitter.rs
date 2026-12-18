//! `NiPSysBoxEmitter` lifecycle, cloning, streaming, equality and viewer strings (`gamebryo-042`:
//! 11 functions; `ComputeVolumeInitialPositionAndVelocity` is already native in `emitters.rs`).

use super::shared::{
    modifier_scalar_deleting_destructor, push_viewer_class_name, push_viewer_string, stream_read,
    stream_write,
};
use super::{air_field, volume_emitter, FAMILY};
use crate::nimain::helpers::{ni_new, viewer_f32_bits};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_m32, x87_quiet_bits};
use engine_core::{typed_call, Engine};

/// `NiPSysBoxEmitter` vtable, size, RTTI record and field offsets.
const VTABLE: u32 = 0x010b_da2c;
const OBJECT_SIZE: u32 = 0x64;
const RTTI: u32 = 0x0120_2518;
const WIDTH: u32 = 0x58;
const HEIGHT: u32 = 0x5c;
const DEPTH: u32 = 0x60;

/// Viewer-string labels `"Width"`, `"Height"`, `"Depth"`.
const LABEL_WIDTH: u32 = 0x0109_dc8c;
const LABEL_HEIGHT: u32 = 0x0109_dc84;
const LABEL_DEPTH: u32 = 0x010a_0eb4;

fn construct_box_emitter(e: &mut Engine, block: u32) -> Ptr {
    let this = Ptr::new(block);
    typed_call!(FAMILY, 0x00c3_1af0, volume_emitter::construct(e, this));
    e.mem.set_u32(block.wrapping_add(WIDTH), 0);
    e.mem.set_u32(block, VTABLE);
    e.mem.set_u32(block.wrapping_add(HEIGHT), 0);
    e.mem.set_u32(block.wrapping_add(DEPTH), 0);
    this
}

// Typed from 00c1fdd0
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x00c2_f4f0,
        air_field::register_streamables(e, this, stream)
    )
}

// Typed from 00c20150
pub fn process_clone(e: &mut Engine, this: Ptr, process: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1c90,
        volume_emitter::process_clone(e, this, process)
    );
}

// Typed from 00c20160
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1b40,
        volume_emitter::link_object(e, this, stream)
    );
}

// Typed from 00c201c0
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c20170
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        FAMILY,
        0x00c3_1b80,
        volume_emitter::is_equal(e, this, other)
    ) {
        return false;
    }
    for off in [WIDTH, HEIGHT, DEPTH] {
        let ours = x87_m32(e.mem.u32(this.addr().wrapping_add(off)));
        let theirs = x87_m32(e.mem.u32(other.addr().wrapping_add(off)));
        if theirs != ours {
            return false;
        }
    }
    true
}

// Typed from 00c202f0
pub fn create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let block = ni_new(e, OBJECT_SIZE);
    let clone = if block == 0 {
        Ptr::NULL
    } else {
        construct_box_emitter(e, block)
    };
    typed_call!(
        FAMILY,
        0x00c3_1b10,
        volume_emitter::copy_members(e, this, clone, process)
    );
    for off in [WIDTH, HEIGHT, DEPTH] {
        let value = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(off)));
        e.mem.set_u32(clone.addr().wrapping_add(off), value);
    }
    clone
}

// Typed from 00c20350
pub fn factory(e: &mut Engine) -> Ptr {
    let block = ni_new(e, OBJECT_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    construct_box_emitter(e, block)
}

// Typed from 00c20390
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    modifier_scalar_deleting_destructor(e, this, flags, OBJECT_SIZE)
}

// Typed from 00c203b0
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1b20,
        volume_emitter::load_binary(e, this, stream)
    );
    e.with_stack(4, |e, count| {
        e.mem.set_u32(count.addr(), stream.addr());
        for off in [WIDTH, HEIGHT, DEPTH] {
            stream_read(
                e,
                stream.addr(),
                this.addr().wrapping_add(off),
                4,
                4,
                count.addr(),
            );
        }
    });
}

// Typed from 00c20440
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1b60,
        volume_emitter::save_binary(e, this, stream)
    );
    e.with_stack(4, |e, slot| {
        for off in [WIDTH, HEIGHT, DEPTH] {
            stream_write(
                e,
                stream.addr(),
                this.addr().wrapping_add(off),
                4,
                slot.addr(),
            );
        }
    });
}

// Typed from 00c204d0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1db0,
        volume_emitter::get_viewer_strings(e, this, strings)
    );
    push_viewer_class_name(e, strings, RTTI);
    for (label, off) in [
        (LABEL_WIDTH, WIDTH),
        (LABEL_HEIGHT, HEIGHT),
        (LABEL_DEPTH, DEPTH),
    ] {
        let bits = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(off)));
        let text = viewer_f32_bits(e, label, bits);
        push_viewer_string(e, strings, text);
    }
}
