//! `NiPSysRotationModifier`'s functions other than its `Update` and `Initialize` (already native):
//! its RTTI, member copy, creation function, clone, post-link step, equality, stream load and save,
//! and viewer strings.
//!
//! **Floats.** Copies and comparisons only: a copied float is quieted through the x87
//! (`FLD`/`FSTP`), written here as the bit operation; equality is the exe's `FUCOMPP`, so a NaN is
//! unequal.

use super::shared::{push_viewer_string, stream_read, stream_write};
use super::{NiPSysData, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `NiPSysRotationModifier` (Xbox PDB) fields, floats as their bits: the initial rotation speed
/// (+0x18), its variation (+0x1c), the initial rotation angle (+0x20), its variation (+0x24), the
/// initial axis (+0x28, three words), the random-axis flag (+0x34) and the random-speed-sign flag
/// (+0x35).
const SPEED: u32 = 0x18;
const SPEED_VAR: u32 = 0x1c;
const ANGLE: u32 = 0x20;
const ANGLE_VAR: u32 = 0x24;
const AXIS: u32 = 0x28;
const RANDOM_AXIS: u32 = 0x34;
const RANDOM_SIGN: u32 = 0x35;
/// `NiPSysModifier`'s target (+0x10).
const MODIFIER_TARGET: u32 = 0x10;
/// A particle system's model data (+0xb8).
const SYSTEM_DATA: u32 = 0xb8;
/// The class's vtable, its `NiRTTI` record and the default axis (`011a946c`, three floats).
const VTABLE: u32 = 0x010b_daec;
const RTTI: u32 = 0x0120_2528;
const DEFAULT_AXIS: u32 = 0x011a_946c;
/// `NiGetViewerString` (`00a7d330`) and its float (`00a7d550`) and bool (`00a7d370`)
/// overloads, `NiPoint3::GetViewerString` (`00a59af0`), and the names.
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
const NI_GET_VIEWER_STRING_BOOL: u32 = 0x00a7_d370;
const POINT_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
const NAME_SPEED: u32 = 0x010b_dc30;
const NAME_SPEED_VARIATION: u32 = 0x010b_dc0c;
const NAME_RANDOM_SIGN: u32 = 0x010b_dbf4;
const NAME_ANGLE: u32 = 0x010b_dbdc;
const NAME_ANGLE_VARIATION: u32 = 0x010b_dbb8;
const NAME_RANDOM_AXIS: u32 = 0x010b_dba4;
const NAME_AXIS: u32 = 0x010b_db94;
/// The first file version storing the speed variation, angle, its variation and the random-sign
/// flag (`0x1400_0002`).
const VERSION_ROTATION_FIELDS: u32 = 0x1400_0002;
/// `NiStream`'s file version (+0xd8).
const STREAM_VERSION: u32 = 0xd8;

/// The constructor the creation function and the clone inline after the modifier constructor: the
/// vtable, the speeds and angles zero, the default axis, a random initial axis and no random speed
/// sign.
fn construct_fields(e: &mut Engine, object: Ptr) {
    let zero = 0.0f32.to_bits();
    e.mem.set_u32(object.addr() + SPEED, zero);
    e.mem.set_u32(object.addr(), VTABLE);
    e.mem.set_u32(object.addr() + SPEED_VAR, zero);
    e.mem.set_u32(object.addr() + ANGLE, zero);
    e.mem.set_u32(object.addr() + ANGLE_VAR, zero);
    for word in 0..3 {
        let value = e.global::<u32>(DEFAULT_AXIS + 4 * word);
        e.mem.set_u32(object.addr() + AXIS + 4 * word, value);
    }
    e.mem.set_u8(object.addr() + RANDOM_AXIS, 1);
    e.mem.set_u8(object.addr() + RANDOM_SIGN, 0);
}

// Typed from 00c206a0
/// `NiPSysRotationModifier::GetRTTI`: the class's `NiRTTI` record.
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c205e0
/// The `NiPSysRotationModifier` member copy into `dest` (`thiscall`, `RET 8`): the modifier member
/// copy, then the speed and its variation, the random-sign flag, the angle and its variation, the
/// random-axis flag and the axis (by word); each float quieted.
pub fn copy_members(e: &mut Engine, this: Ptr, dest: Ptr, process: Ptr) {
    engine_core::typed_call!(
        super::FAMILY,
        0x00c3_1780,
        super::modifier_base::copy_members(
            e,
            Ptr::new(this.addr()),
            Ptr::new(dest.addr()),
            process
        )
    );
    let copy_float = |e: &mut Engine, field: u32| {
        let value = super::data::quiet(e.mem.u32(this.addr() + field));
        e.mem.set_u32(dest.addr() + field, value);
    };
    copy_float(e, SPEED);
    copy_float(e, SPEED_VAR);
    let sign = e.mem.u8(this.addr() + RANDOM_SIGN);
    e.mem.set_u8(dest.addr() + RANDOM_SIGN, sign);
    copy_float(e, ANGLE);
    copy_float(e, ANGLE_VAR);
    let axis = e.mem.u8(this.addr() + RANDOM_AXIS);
    e.mem.set_u8(dest.addr() + RANDOM_AXIS, axis);
    for word in 0..3 {
        let value = e.mem.u32(this.addr() + AXIS + 4 * word);
        e.mem.set_u32(dest.addr() + AXIS + 4 * word, value);
    }
}

// Typed from 00c20640
/// The `NiPSysRotationModifier` creation function: a 0x38-byte object from the Ni allocator
/// (null when it fails), the modifier constructor and the class's fields; null when the
/// allocation fails.
pub fn factory(e: &mut Engine) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x38u32)
    );
    if block == 0 {
        return Ptr::NULL;
    }
    let object = Ptr::new(block);
    engine_core::typed_call!(
        super::FAMILY,
        0x00c3_1720,
        super::modifier_base::construct(e, Ptr::new(object))
    );
    construct_fields(e, object);
    object
}

// Typed from 00c20980
/// `NiPSysRotationModifier::CreateClone`: a 0x38-byte object constructed as the creation function
/// does, then the member copy into it; when the allocation fails the member copy still runs, into a
/// null `dest`, and 0 comes back.
pub fn create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x38u32)
    );
    if block == 0 {
        typed_call!(
            FAMILY,
            0x00c2_05e0,
            copy_members(e, this, Ptr::NULL, process)
        );
        return Ptr::NULL;
    }
    let clone = Ptr::new(block);
    engine_core::typed_call!(
        super::FAMILY,
        0x00c3_1720,
        super::modifier_base::construct(e, Ptr::new(clone))
    );
    construct_fields(e, clone);
    typed_call!(FAMILY, 0x00c2_05e0, copy_members(e, this, clone, process));
    clone
}

// Typed from 00c20a00
/// `NiPSysRotationModifier::PostLinkObject`: the base post-link step; for files before 20.0.0.2,
/// when the target system's data has rotation speeds, every active particle's speed becomes the
/// initial speed (the data and its count re-read through the target each time round).
pub fn post_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, crate::word_as(this), crate::word_as(stream))
    );
    if e.mem.u32(stream.addr() + STREAM_VERSION) >= VERSION_ROTATION_FIELDS {
        return;
    }
    let system_data = |e: &Engine| {
        let target = e.mem.u32(this.addr() + MODIFIER_TARGET);
        e.mem.u32(target.wrapping_add(SYSTEM_DATA))
    };
    let data = system_data(e);
    let speeds = e
        .mem
        .u32(data.wrapping_add(NiPSysData::m_pfRotationSpeeds.off));
    if speeds == 0 {
        return;
    }
    let mut i: u16 = 0;
    if i >= e.mem.u16(data.wrapping_add(NiPSysData::m_usActive.off)) {
        return;
    }
    loop {
        let speed = super::data::quiet(e.mem.u32(this.addr() + SPEED));
        e.mem.set_u32(speeds + 4 * u32::from(i), speed);
        i = i.wrapping_add(1);
        let data = system_data(e);
        if i >= e.mem.u16(data.wrapping_add(NiPSysData::m_usActive.off)) {
            break;
        }
    }
}

// Typed from 00c20a60
/// `NiPSysRotationModifier::IsEqual`: the modifier comparison, then the speed, its variation
/// (floats, NaN unequal), the random-sign byte, the angle, its variation, the random-axis byte,
/// and last the axes (the other's axis compared with this one's, which must answer 0).
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !engine_core::typed_call!(
        super::FAMILY,
        0x00c3_1830,
        super::modifier_base::is_equal(e, Ptr::new(this.addr()), Ptr::new(other.addr()))
    ) {
        return false;
    }
    let float_equal =
        |e: &Engine, off: u32| e.mem.f32(other.addr() + off) == e.mem.f32(this.addr() + off);
    if !float_equal(e, SPEED)
        || !float_equal(e, SPEED_VAR)
        || e.mem.u8(other.addr() + RANDOM_SIGN) != e.mem.u8(this.addr() + RANDOM_SIGN)
        || !float_equal(e, ANGLE)
        || !float_equal(e, ANGLE_VAR)
        || e.mem.u8(other.addr() + RANDOM_AXIS) != e.mem.u8(this.addr() + RANDOM_AXIS)
    {
        return false;
    }
    !typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9090,
        crate::cell_refs::operations::multi_bound_marker_data_differs(
            e,
            crate::word_as(other.addr() + AXIS),
            crate::word_as(this.addr() + AXIS)
        )
    )
}

// Typed from 00c20ae0
/// `NiPSysRotationModifier::LoadBinary`: the modifier's `LoadBinary`, the initial speed; from file
/// version 20.0.0.2 the speed variation, the angle, its variation and the random-sign flag (a byte
/// read into the stream argument's stack word); then the random-axis flag (a byte read into byte 3
/// of a local) and the axis (`NiColor::LoadBinary` on it). The component-size words are the exe's:
/// the argument's stack word for the speed and the two flags, a local for the rest.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        super::FAMILY,
        0x00c3_18b0,
        super::modifier_base::load_binary(e, Ptr::new(this.addr()), stream)
    );
    let s = stream.addr();
    e.with_stack(0x10, |e, frame| {
        let low_local = frame.addr();
        let size_local = frame.addr() + 4;
        let argument_slot = frame.addr() + 0xc;
        e.mem.set_u32(argument_slot, s);
        stream_read(e, s, this.addr() + SPEED, 4, 4, argument_slot);
        if e.mem.u32(s + STREAM_VERSION) >= VERSION_ROTATION_FIELDS {
            for field in [SPEED_VAR, ANGLE, ANGLE_VAR] {
                stream_read(e, s, this.addr() + field, 4, 4, size_local);
            }
            stream_read(e, s, argument_slot, 1, 1, size_local);
            let sign = u8::from(e.mem.u8(argument_slot) != 0);
            e.mem.set_u8(this.addr() + RANDOM_SIGN, sign);
        }
        stream_read(e, s, low_local + 3, 1, 1, argument_slot);
        let random_axis = u8::from(e.mem.u8(low_local + 3) != 0);
        e.mem.set_u8(this.addr() + RANDOM_AXIS, random_axis);
    });
    {
        let arg0 = this.addr() + AXIS;
        let arg1 = s;
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_9be0, crate::nimain::color::color_load_binary(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
    };
}

// Typed from 00c20c00
/// `NiPSysRotationModifier::SaveBinary`: the modifier part, then the speed, its variation, the
/// angle and its variation (four bytes each, the count word in the argument slot), the random-sign
/// byte and the random-axis byte (one byte each, copied into the low byte of the argument slot, the
/// count in the local word), then the axis (`NiColor::SaveBinary`).
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        super::FAMILY,
        0x00c3_1950,
        super::modifier_base::save_binary(e, Ptr::new(this.addr()), stream)
    );
    e.with_stack(8, |e, frame| {
        let local = frame.addr();
        let slot = frame.addr() + 4;
        e.mem.set_u32(slot, stream.addr());
        for field in [SPEED, SPEED_VAR, ANGLE, ANGLE_VAR] {
            stream_write(e, stream.addr(), this.addr() + field, 4, slot);
        }
        for field in [RANDOM_SIGN, RANDOM_AXIS] {
            let byte = e.mem.u8(this.addr() + field);
            e.mem.set_u8(slot, byte);
            stream_write(e, stream.addr(), slot, 1, local);
        }
    });
    {
        let arg0 = this.addr() + AXIS;
        let arg1 = stream;
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_9780, crate::nimain::color::color_save_binary(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
    };
}

// Typed from 00c20d00
/// `NiPSysRotationModifier::GetViewerStrings`: the modifier strings, then the class name, the
/// speed, its variation, the random-sign flag, the angle, its variation, the random-axis flag
/// (floats quieted, flags zero-extended) and the axis, each appended.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    engine_core::typed_call!(
        super::FAMILY,
        0x00c3_19e0,
        super::modifier_base::get_viewer_strings(e, Ptr::new(this.addr()), strings)
    );
    let class_name = e.global::<u32>(RTTI);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, NI_GET_VIEWER_STRING, crate::nimain::viewer_strings::class_name(e, crate::word_as(class_name)); registers class_name).u32();
    push_viewer_string(e, strings, text);
    let float_string = |e: &mut Engine, name: u32, value: u32| {
        let value = super::data::quiet(value);
        engine_core::typed_call!(crate::nimain::FAMILY, NI_GET_VIEWER_STRING_FLOAT, crate::nimain::viewer_strings::f32_value(e, crate::word_as(name), crate::word_as(value)); registers name, value)
            .u32()
    };
    let bool_string = |e: &mut Engine, name: u32, value: u8| {
        engine_core::typed_call!(crate::nimain::FAMILY, NI_GET_VIEWER_STRING_BOOL, crate::nimain::viewer_strings::bool_value(e, crate::word_as(name), crate::word_as(u32::from(value))); registers name, u32::from(value))
            .u32()
    };
    for (name, field) in [(NAME_SPEED, SPEED), (NAME_SPEED_VARIATION, SPEED_VAR)] {
        let value = e.mem.u32(this.addr() + field);
        let text = float_string(e, name, value);
        push_viewer_string(e, strings, text);
    }
    let value = e.mem.u8(this.addr() + RANDOM_SIGN);
    let text = bool_string(e, NAME_RANDOM_SIGN, value);
    push_viewer_string(e, strings, text);
    for (name, field) in [(NAME_ANGLE, ANGLE), (NAME_ANGLE_VARIATION, ANGLE_VAR)] {
        let value = e.mem.u32(this.addr() + field);
        let text = float_string(e, name, value);
        push_viewer_string(e, strings, text);
    }
    let value = e.mem.u8(this.addr() + RANDOM_AXIS);
    let text = bool_string(e, NAME_RANDOM_AXIS, value);
    push_viewer_string(e, strings, text);
    let text = e
        .call(
            POINT_GET_VIEWER_STRING,
            &args![this.addr() + AXIS, NAME_AXIS],
        )
        .u32();
    push_viewer_string(e, strings, text);
}
