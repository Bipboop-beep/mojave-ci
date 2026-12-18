//! `NiPSysCylinderEmitter` lifecycle, cloning, streaming, equality and viewer strings, plus
//! `NiPSysVolumeEmitter::SetEmitterObj` (`gamebryo-044`: 9 functions).

use super::shared::{
    modifier_scalar_deleting_destructor, push_viewer_class_name, push_viewer_string, stream_read,
    stream_write,
};
use super::{volume_emitter, FAMILY};
use crate::nimain::helpers::{ni_new, viewer_f32_bits};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_m32, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

/// `NiPSysCylinderEmitter` RTTI record, vtable, size and field offsets.
const RTTI: u32 = 0x0120_2508;
const VTABLE: u32 = 0x010b_d8b4;
const OBJECT_SIZE: u32 = 0x60;
const EMITTER_OBJ: u32 = 0x54;
const EMITTER_RADIUS: u32 = 0x58;
const EMITTER_HEIGHT: u32 = 0x5c;

/// Unconverted volume-emitter base helpers.
const VOLUME_EMITTER_CONSTRUCTOR: u32 = 0x00c3_1af0;
const EMITTER_COPY_MEMBERS_THUNK: u32 = 0x00c3_1b10;

/// Viewer-string labels `"Radius"` and `"Height"`.
const LABEL_RADIUS: u32 = 0x0101_5a9c;
const LABEL_HEIGHT: u32 = 0x0109_dc84;

fn construct(e: &mut Engine) -> Ptr {
    let block = ni_new(e, OBJECT_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    let object = Ptr::new(block);
    e.call(VOLUME_EMITTER_CONSTRUCTOR, &args![object]);
    let zero = 0.0f32.to_bits();
    e.mem.set_u32(block + EMITTER_RADIUS, zero);
    e.mem.set_u32(block, VTABLE);
    e.mem.set_u32(block + EMITTER_HEIGHT, zero);
    object
}

// Typed from 00c1f9e0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        FAMILY,
        0x00c3_1b80,
        volume_emitter::is_equal(e, this, other)
    ) {
        return false;
    }
    let ours = x87_m32(e.mem.u32(this.addr() + EMITTER_RADIUS));
    let theirs = x87_m32(e.mem.u32(other.addr() + EMITTER_RADIUS));
    if theirs != ours {
        return false;
    }
    let ours = x87_m32(e.mem.u32(this.addr() + EMITTER_HEIGHT));
    let theirs = x87_m32(e.mem.u32(other.addr() + EMITTER_HEIGHT));
    theirs == ours
}

// Typed from 00c1fa30
pub fn set_emitter_obj(e: &mut Engine, this: Ptr, object: u32) {
    e.mem.set_u32(this.addr() + EMITTER_OBJ, object);
}

// Typed from 00c1fa40
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c1fba0
pub fn create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let clone = construct(e);
    e.call(EMITTER_COPY_MEMBERS_THUNK, &args![this, clone, process]);
    for off in [EMITTER_RADIUS, EMITTER_HEIGHT] {
        let value = x87_quiet_bits(e.mem.u32(this.addr() + off));
        e.mem.set_u32(clone.addr() + off, value);
    }
    clone
}

// Typed from 00c1fbf0
pub fn factory(e: &mut Engine) -> Ptr {
    construct(e)
}

// Typed from 00c1fc20
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    modifier_scalar_deleting_destructor(e, this, flags, OBJECT_SIZE)
}

// Typed from 00c1fc40
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1b20,
        volume_emitter::load_binary(e, this, stream)
    );
    e.with_stack(4, |e, slot| {
        for off in [EMITTER_RADIUS, EMITTER_HEIGHT] {
            stream_read(e, stream.addr(), this.addr() + off, 4, 4, slot.addr());
        }
    });
}

// Typed from 00c1fca0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1b60,
        volume_emitter::save_binary(e, this, stream)
    );
    e.with_stack(4, |e, slot| {
        for off in [EMITTER_RADIUS, EMITTER_HEIGHT] {
            stream_write(e, stream.addr(), this.addr() + off, 4, slot.addr());
        }
    });
}

// Typed from 00c1fd00
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1db0,
        volume_emitter::get_viewer_strings(e, this, strings)
    );
    push_viewer_class_name(e, strings, RTTI);
    for (label, off) in [
        (LABEL_RADIUS, EMITTER_RADIUS),
        (LABEL_HEIGHT, EMITTER_HEIGHT),
    ] {
        let bits = x87_quiet_bits(e.mem.u32(this.addr() + off));
        let text = viewer_f32_bits(e, label, bits);
        push_viewer_string(e, strings, text);
    }
}
