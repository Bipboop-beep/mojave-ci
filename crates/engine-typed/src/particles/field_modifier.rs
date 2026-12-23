//! `NiPSysFieldModifier` base methods (`gamebryo-048`: 2 functions, `gamebryo-045`: 6 functions).

use super::shared::{
    modifier_scalar_deleting_destructor, push_viewer_class_name, push_viewer_string,
    same_optional_object, stream_read, stream_write,
};
use super::{modifier_base, FAMILY};
use crate::nimain::helpers::{viewer_bool_raw, viewer_f32_bits, viewer_str};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_mul, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// `NiPSysFieldModifier` vtable, RTTI, object size and field offsets.
const VTABLE: u32 = 0x010c_0b5c;
const RTTI: u32 = 0x0120_27e0;
const OBJECT_SIZE: u32 = 0x30;
const FIELD_OBJECT: u32 = 0x18;
const MAGNITUDE: u32 = 0x1c;
const ATTENUATION: u32 = 0x20;
const USE_MAX_DISTANCE: u32 = 0x24;
const MAX_DISTANCE: u32 = 0x28;
const MAX_DISTANCE_SQR: u32 = 0x2c;

/// `NiObjectNET::m_kName` (+8), `NiStream::ReadLinkID` and `SaveLinkID` vtable slot.
const OBJECT_NAME: u32 = 0x08;
const SLOT_SAVE_LINK_ID: u32 = 0x30;

/// Viewer string labels and fallback `"None"` text.
const LABEL_FIELD_OBJECT: u32 = 0x010c_0c24;
const LABEL_MAGNITUDE: u32 = 0x0106_2590;
const LABEL_ATTENUATION: u32 = 0x010a_1574;
const LABEL_USE_MAX_DISTANCE: u32 = 0x010c_0c10;
const LABEL_MAX_DISTANCE: u32 = 0x010c_0c00;
const TEXT_NONE: u32 = 0x0102_909c;

// Typed from 00c31ff0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        FAMILY,
        0x00c3_1720,
        modifier_base::construct(e, this.cast())
    );
    let base = this.addr();
    let zero = 0.0f32.to_bits();
    e.mem.set_u32(base.wrapping_add(MAGNITUDE), zero);
    e.mem.set_u32(base.wrapping_add(ATTENUATION), zero);
    e.mem.set_u32(base.wrapping_add(FIELD_OBJECT), 0);
    e.mem.set_u32(base.wrapping_add(MAX_DISTANCE), zero);
    e.mem.set_u8(base.wrapping_add(USE_MAX_DISTANCE), 0);
    e.mem.set_u32(base.wrapping_add(MAX_DISTANCE_SQR), zero);
    e.mem.set_u32(base, VTABLE);
    this
}

// Typed from 00c32020
pub fn copy_members(e: &mut Engine, this: Ptr, clone: Ptr, process: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1780,
        modifier_base::copy_members(e, this.cast(), clone.cast(), process)
    );
    let (from, to) = (this.addr(), clone.addr());
    let field_object = e.mem.u32(from.wrapping_add(FIELD_OBJECT));
    e.mem.set_u32(to.wrapping_add(FIELD_OBJECT), field_object);
    for off in [MAGNITUDE, ATTENUATION] {
        let value = x87_quiet_bits(e.mem.u32(from.wrapping_add(off)));
        e.mem.set_u32(to.wrapping_add(off), value);
    }
    let flag = e.mem.u8(from.wrapping_add(USE_MAX_DISTANCE));
    e.mem.set_u8(to.wrapping_add(USE_MAX_DISTANCE), flag);
    for off in [MAX_DISTANCE, MAX_DISTANCE_SQR] {
        let value = x87_quiet_bits(e.mem.u32(from.wrapping_add(off)));
        e.mem.set_u32(to.wrapping_add(off), value);
    }
}

// Typed from 00c320f0
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c32100
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    modifier_scalar_deleting_destructor(e, this, flags, OBJECT_SIZE)
}

// Typed from 00c32060
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        FAMILY,
        0x00c3_1830,
        modifier_base::is_equal(e, this.cast(), other.cast())
    ) {
        return false;
    }
    let (a, b) = (this.addr(), other.addr());
    let mine = e.mem.u32(a.wrapping_add(FIELD_OBJECT));
    let theirs = e.mem.u32(b.wrapping_add(FIELD_OBJECT));
    if !same_optional_object(e, mine, theirs) {
        return false;
    }
    let same_float = |off: u32| {
        x87_load32(e.mem.u32(b.wrapping_add(off))) == x87_load32(e.mem.u32(a.wrapping_add(off)))
    };
    same_float(MAGNITUDE)
        && same_float(ATTENUATION)
        && e.mem.u8(b.wrapping_add(USE_MAX_DISTANCE)) == e.mem.u8(a.wrapping_add(USE_MAX_DISTANCE))
        && same_float(MAX_DISTANCE)
}

// Typed from 00c32120
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let (base, s) = (this.addr(), stream.addr());
    typed_call!(
        FAMILY,
        0x00c3_18b0,
        modifier_base::load_binary(e, this.cast(), stream)
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_45b0,
        crate::nimain::stream::read_link_id(e, Ptr::new(s))
    );
    e.with_stack(8, |e, frame| {
        let local = frame.addr();
        let argument_slot = local.wrapping_add(4);
        e.mem.set_u32(argument_slot, s);
        stream_read(e, s, base.wrapping_add(MAGNITUDE), 4, 4, local);
        stream_read(e, s, base.wrapping_add(ATTENUATION), 4, 4, local);
        stream_read(e, s, argument_slot, 1, 1, local);
        let flag = u8::from(e.mem.u8(argument_slot) != 0);
        e.mem.set_u8(base.wrapping_add(USE_MAX_DISTANCE), flag);
        stream_read(e, s, base.wrapping_add(MAX_DISTANCE), 4, 4, local);
    });
    let distance = x87_load32(e.mem.u32(base.wrapping_add(MAX_DISTANCE)));
    e.mem.set_u32(
        base.wrapping_add(MAX_DISTANCE_SQR),
        x87_store32(x87_mul(distance, distance)),
    );
}

// Typed from 00c321f0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let (base, s) = (this.addr(), stream.addr());
    typed_call!(
        FAMILY,
        0x00c3_1950,
        modifier_base::save_binary(e, this.cast(), stream)
    );
    let object = e.mem.u32(base.wrapping_add(FIELD_OBJECT));
    e.vcall(s, SLOT_SAVE_LINK_ID, &args![object]);
    e.with_stack(8, |e, frame| {
        let local = frame.addr();
        let argument_slot = local.wrapping_add(4);
        e.mem.set_u32(argument_slot, s);
        stream_write(e, s, base.wrapping_add(MAGNITUDE), 4, local);
        stream_write(e, s, base.wrapping_add(ATTENUATION), 4, local);
        let flag = e.mem.u8(base.wrapping_add(USE_MAX_DISTANCE));
        e.mem.set_u8(argument_slot, flag);
        stream_write(e, s, argument_slot, 1, local);
        stream_write(e, s, base.wrapping_add(MAX_DISTANCE), 4, local);
    });
}

// Typed from 00c322b0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_19e0,
        modifier_base::get_viewer_strings(e, this.cast(), strings)
    );
    push_viewer_class_name(e, strings, RTTI);
    let base = this.addr();
    let object = e.mem.u32(base.wrapping_add(FIELD_OBJECT));
    let name = if object == 0 {
        TEXT_NONE
    } else {
        e.mem.u32(object.wrapping_add(OBJECT_NAME))
    };
    let text = viewer_str(e, LABEL_FIELD_OBJECT, Ptr::new(name));
    push_viewer_string(e, strings, text);
    for (off, label) in [
        (MAGNITUDE, LABEL_MAGNITUDE),
        (ATTENUATION, LABEL_ATTENUATION),
    ] {
        let bits = x87_quiet_bits(e.mem.u32(base.wrapping_add(off)));
        let text = viewer_f32_bits(e, label, bits);
        push_viewer_string(e, strings, text);
    }
    let use_max = e.mem.u8(base.wrapping_add(USE_MAX_DISTANCE));
    let text = viewer_bool_raw(e, LABEL_USE_MAX_DISTANCE, use_max);
    push_viewer_string(e, strings, text);
    let max_distance = x87_quiet_bits(e.mem.u32(base.wrapping_add(MAX_DISTANCE)));
    let text = viewer_f32_bits(e, LABEL_MAX_DISTANCE, max_distance);
    push_viewer_string(e, strings, text);
}
