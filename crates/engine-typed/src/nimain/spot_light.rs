//! `NiSpotLight`: RTTI, stream linking/registration/IO, equality, construction, cloning,
//! deleting destructor and viewer strings (`UpdateWorldData` lives in `scene`).

use super::helpers::{
    append_viewer_class_name, append_viewer_text, copy_words, ni_new, ni_sized_delete,
    stream_io_stack, viewer_f32_bits,
};
use super::{ambient_light, light, point3, point_light};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits, x87_store32};
use engine_core::{entry, typed_call, AbiFn, Engine};

/// `NiSpotLight` RTTI record, vtable, size and field offsets.
const SPOT_LIGHT_RTTI: u32 = 0x011f_5ec4;
const SPOT_LIGHT_VTABLE: u32 = 0x010a_01cc;
const SPOT_LIGHT_SIZE: u32 = 0x114;
const FIELD_TYPE_TAG: u32 = 0x9d;
const FIELD_WORLD_DIR: u32 = 0xfc;
const FIELD_OUTER_SPOT_ANGLE: u32 = 0x108;
const FIELD_INNER_SPOT_ANGLE: u32 = 0x10c;
const FIELD_SPOT_EXPONENT: u32 = 0x110;
const SPOT_LIGHT_TYPE_TAG: u8 = 4;

/// `NiStream` file version offset and inner-angle version gate (20.2.0.5).
const STREAM_VERSION: u32 = 0xd8;
const VERSION_20_2_0_5: u32 = 0x1402_0005;

/// Viewer-string labels.
const LABEL_WORLD_DIR: u32 = 0x0109_cce0;
const LABEL_OUTER_SPOT_ANGLE: u32 = 0x010a_02cc;
const LABEL_INNER_SPOT_ANGLE: u32 = 0x010a_02b8;
const LABEL_SPOT_EXPONENT: u32 = 0x010a_02a8;

// Typed from 00a94c00
pub fn copy_members(e: &mut Engine, this: Ptr, clone: Ptr, cloning: Ptr) {
    typed_call!(
        crate::geometry::FAMILY,
        0x00a7_d6a0,
        crate::geometry::nimain_objects::point_light_copy_members(e, this, clone, cloning)
    );
    let (from, to) = (this.addr(), clone.addr());
    copy_words(
        e,
        to.wrapping_add(FIELD_WORLD_DIR),
        from + FIELD_WORLD_DIR,
        3,
    );
    for offset in [
        FIELD_OUTER_SPOT_ANGLE,
        FIELD_INNER_SPOT_ANGLE,
        FIELD_SPOT_EXPONENT,
    ] {
        let bits = x87_quiet_bits(e.mem.u32(from + offset));
        e.mem.set_u32(to.wrapping_add(offset), bits);
    }
}

// Typed from 00a94c60
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a9_b360,
        ambient_light::link_object(e, this, stream)
    );
}

// Typed from 00a94c70
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> u8 {
    u8::from(typed_call!(
        super::FAMILY,
        0x00a7_5c10,
        ambient_light::register_streamables(e, this, stream)
    ))
}

// Typed from 00a94c80
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        super::FAMILY,
        0x00a7_d730,
        point_light::is_equal(e, Ptr::new(this.addr()), Ptr::new(other.addr()))
    ) {
        return false;
    }
    for offset in [
        FIELD_OUTER_SPOT_ANGLE,
        FIELD_SPOT_EXPONENT,
        FIELD_INNER_SPOT_ANGLE,
    ] {
        let mine = x87_load32(e.mem.u32(this.addr() + offset));
        let theirs = x87_load32(e.mem.u32(other.addr() + offset));
        if theirs != mine {
            return false;
        }
    }
    true
}

// Typed from 00a94ce0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        crate::geometry::FAMILY,
        0x00a7_d670,
        crate::geometry::nimain_objects::point_light_construct(e, this)
    );
    let one = x87_store32(1.0);
    let zero = x87_store32(0.0);
    e.mem.set_u32(base, SPOT_LIGHT_VTABLE);
    e.mem.set_u32(base + FIELD_WORLD_DIR, one);
    e.mem.set_u8(base + FIELD_TYPE_TAG, SPOT_LIGHT_TYPE_TAG);
    e.mem.set_u32(base + FIELD_SPOT_EXPONENT, one);
    e.mem.set_u32(base + FIELD_WORLD_DIR + 4, zero);
    e.mem.set_u32(base + FIELD_WORLD_DIR + 8, zero);
    e.mem.set_u32(base + FIELD_OUTER_SPOT_ANGLE, zero);
    e.mem.set_u32(base + FIELD_INNER_SPOT_ANGLE, zero);
    this
}

// Typed from 00a94d50
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(SPOT_LIGHT_RTTI)
}

// Typed from 00a94d60
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00a7_2010, light::destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), SPOT_LIGHT_SIZE);
    }
    this
}

// Typed from 00a94dd0
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let block = ni_new(e, SPOT_LIGHT_SIZE);
    let clone = if block != 0 {
        typed_call!(super::FAMILY, 0x00a9_4ce0, construct(e, Ptr::new(block)))
    } else {
        Ptr::NULL
    };
    typed_call!(
        super::FAMILY,
        0x00a9_4c00,
        copy_members(e, this, clone, cloning)
    );
    clone
}

// Typed from 00a94e20
pub fn create_object(e: &mut Engine) -> Ptr {
    let block = ni_new(e, SPOT_LIGHT_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(super::FAMILY, 0x00a9_4ce0, construct(e, Ptr::new(block)))
}

// Typed from 00a94e40
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a7_d840,
        point_light::load_binary(e, Ptr::new(base), stream)
    );
    stream_io_stack(e, stream, false, base + FIELD_OUTER_SPOT_ANGLE, 4);
    if e.mem.u32(stream.addr() + STREAM_VERSION) >= VERSION_20_2_0_5 {
        stream_io_stack(e, stream, false, base + FIELD_INNER_SPOT_ANGLE, 4);
    }
    stream_io_stack(e, stream, false, base + FIELD_SPOT_EXPONENT, 4);
}

// Typed from 00a94ee0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a7_d8d0,
        point_light::save_binary(e, Ptr::new(base), stream)
    );
    for offset in [
        FIELD_OUTER_SPOT_ANGLE,
        FIELD_INNER_SPOT_ANGLE,
        FIELD_SPOT_EXPONENT,
    ] {
        stream_io_stack(e, stream, true, base + offset, 4);
    }
}

// Typed from 00a94f70
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a7_d960,
        point_light::get_viewer_strings(e, Ptr::new(base), strings)
    );
    append_viewer_class_name(e, SPOT_LIGHT_RTTI, strings);
    let dir_text = typed_call!(
        super::FAMILY,
        0x00a5_9af0,
        point3::get_viewer_string(
            e,
            Ptr::new(base + FIELD_WORLD_DIR),
            Ptr::new(LABEL_WORLD_DIR)
        )
    )
    .addr();
    append_viewer_text(e, strings, dir_text);
    for (label, offset) in [
        (LABEL_OUTER_SPOT_ANGLE, FIELD_OUTER_SPOT_ANGLE),
        (LABEL_INNER_SPOT_ANGLE, FIELD_INNER_SPOT_ANGLE),
        (LABEL_SPOT_EXPONENT, FIELD_SPOT_EXPONENT),
    ] {
        let bits = x87_quiet_bits(e.mem.u32(base + offset));
        let text = viewer_f32_bits(e, label, bits);
        append_viewer_text(e, strings, text);
    }
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_4c00, copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00a9_4c60, link_object(Ptr, Ptr)),
        entry!(0x00a9_4c70, register_streamables(Ptr, Ptr) -> u8),
        entry!(0x00a9_4c80, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a9_4ce0, construct(Ptr) -> Ptr),
        entry!(0x00a9_4d50, get_rtti() -> Ptr),
        entry!(0x00a9_4d60, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a9_4dd0, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a9_4e20, create_object() -> Ptr),
        entry!(0x00a9_4e40, load_binary(Ptr, Ptr)),
        entry!(0x00a9_4ee0, save_binary(Ptr, Ptr)),
        entry!(0x00a9_4f70, get_viewer_strings(Ptr, Ptr)),
    ]
}
