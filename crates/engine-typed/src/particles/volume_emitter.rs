//! `NiPSysVolumeEmitter`'s functions other than its `ComputeInitialPositionAndVelocity` (already
//! native): its deleting destructor and RTTI, its stream load and save, its link step, its clone
//! hook, its equality, its 17-word constructor and its viewer strings.
//!
//! **Floats.** The constructor only re-stores its float words through the x87 (`FLD`/`FSTP`), so a
//! signalling NaN is quieted; written here as the bit operation.

use super::shared::push_viewer_string;
use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// `NiPSysEmitter`'s `m_pkTarget` is `NiPSysModifier`'s +0x10; this class's `m_pkEmitterObj` is
/// +0x54.
const EMITTER_OBJECT: u32 = 0x54;
/// An `NiAVObject`'s `m_kName` (+8, the fixed string's handle).
const OBJECT_NAME: u32 = 0x08;
/// The class's vtable and `NiRTTI` record.
const VTABLE: u32 = 0x010c_0a8c;
const RTTI: u32 = 0x0120_27d8;
/// The order the constructor passes on in place of its second word.
const EMITTER_ORDER: u32 = 0x3e8;
/// `NiStream::GetObjectFromLinkID` (`00a63430`), `00a645b0` (which reads a link id into the
/// stream's list) and the cloning process's map lookup (`00a53c30`).
const GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const READ_LINK_ID: u32 = 0x00a6_45b0;
/// The stream's `SaveLinkID` slot (+0x30).
const SAVE_LINK_ID_SLOT: u32 = 0x30;
/// The destructor body (`00c31750`) and the sized delete (`00aa1460`).
/// `NiGetViewerString` (`00a7d330`) and its text overload (`00a7d5e0`), and "Emitter Object".
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
const EMITTER_OBJECT_NAME: u32 = 0x010b_d7e0;

// Typed from 00c31af0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x00c2_1f00,
        super::objects::emitter_constructor(e, this)
    );
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base.wrapping_add(EMITTER_OBJECT), 0);
    this
}

// Typed from 00c31b10
pub fn copy_members(e: &mut Engine, this: Ptr, dest: Ptr, process: Ptr) {
    engine_core::typed_call!(
        super::FAMILY,
        0x00c2_1f60,
        super::objects::emitter_copy_members(e, this, dest, process)
    );
}

// Typed from 00c31c70
/// `NiPSysVolumeEmitter::_scalar_deleting_destructor_`: the destructor body, then, with bit 0 of
/// `flags`, the sized delete of 0x58 bytes. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x00c3_1750,
        super::modifier_base::destruct(e, Ptr::new(this.addr()))
    );
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), 0x58u32)
        );
    }
    this
}

// Typed from 00c31bc0
/// `NiPSysVolumeEmitter::GetRTTI`: the class's `NiRTTI` record.
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c31b20
/// `NiPSysVolumeEmitter::LoadBinary`: the emitter part, then a link id (the emitter object).
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        super::FAMILY,
        0x00c2_23b0,
        super::emitter_base::load_binary(e, this, stream)
    );
    e.call(READ_LINK_ID, &args![stream]);
}

// Typed from 00c31b40
/// `NiPSysVolumeEmitter::LinkObject`: the modifier link step (through its jump), then the linked
/// object becomes the emitter object.
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        super::FAMILY,
        0x00c2_d6d0,
        super::bound_update::link_object(e, this, stream)
    );
    let object = e.call(GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
    e.mem.set_u32(this.addr() + EMITTER_OBJECT, object);
}

// Typed from 00c31c90
/// `NiPSysVolumeEmitter::ProcessClone`: the modifier's `ProcessClone`, then the clone of `this`
/// from the process's map (into a stack word cleared first); with an emitter object, the clone's
/// emitter object is the object's clone when the map has one (the lookup answers true), else the
/// same object.
pub fn process_clone(e: &mut Engine, this: Ptr, process: Ptr) {
    engine_core::typed_call!(
        super::FAMILY,
        0x00c3_17e0,
        super::modifier_base::process_clone(e, Ptr::new(this.addr()), process)
    );
    e.with_stack(4, |e, slot| {
        let map = e.mem.u32(process.addr());
        e.mem.set_u32(slot.addr(), 0);
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x00a5_3c30,
            crate::animation::sequence_map::pointer_map_get_at(e, Ptr::new(map), this.addr(), slot)
        );
        let clone: Ptr = Ptr::new(e.mem.u32(slot.addr()));
        let object = e.mem.u32(this.addr() + EMITTER_OBJECT);
        if object == 0 {
            return;
        }
        let map = e.mem.u32(process.addr());
        if engine_core::typed_call!(
            crate::animation::FAMILY,
            0x00a5_3c30,
            crate::animation::sequence_map::pointer_map_get_at(e, Ptr::new(map), object, slot)
        ) {
            let object_clone = e.mem.u32(slot.addr());
            e.mem.set_u32(clone.addr() + EMITTER_OBJECT, object_clone);
            return;
        }
        let object = e.mem.u32(this.addr() + EMITTER_OBJECT);
        e.mem.set_u32(clone.addr() + EMITTER_OBJECT, object);
    });
}

// Typed from 00c31b60
/// `NiPSysVolumeEmitter::SaveBinary`: the emitter part, then the emitter object's link id (the
/// stream's slot +0x30).
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        super::FAMILY,
        0x00c2_2530,
        super::emitter_base::save_binary(e, this, stream)
    );
    let object = e.mem.u32(this.addr() + EMITTER_OBJECT);
    e.vcall(stream.addr(), SAVE_LINK_ID_SLOT, &args![object]);
}

// Typed from 00c31b80
/// `NiPSysVolumeEmitter::IsEqual`: the emitter comparison, then both emitter objects null or both
/// set (the objects themselves are not compared).
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !engine_core::typed_call!(
        super::FAMILY,
        0x00c2_26a0,
        super::emitter_base::is_equal(e, this, other)
    ) {
        return false;
    }
    let mine = e.mem.u32(this.addr() + EMITTER_OBJECT);
    let theirs = e.mem.u32(other.addr() + EMITTER_OBJECT);
    (mine != 0) == (theirs != 0)
}

// Typed from 00c31bd0
/// The `NiPSysVolumeEmitter` constructor (`thiscall`, `RET 0x40`: the name, the emitter object,
/// speed, speed variation, declination, its variation, planar angle, its variation, the initial
/// colour's four words, radius, radius variation, life span and its variation). The emitter
/// constructor gets the name, the order 1000 in place of the emitter object, the float words
/// quieted and the colour words as they are; then the vtable and the emitter object are set.
/// Answers `this`.
#[allow(clippy::too_many_arguments)]
pub fn constructor(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    emitter_object: u32,
    speed: u32,
    speed_variation: u32,
    declination: u32,
    declination_variation: u32,
    planar_angle: u32,
    planar_angle_variation: u32,
    red: u32,
    green: u32,
    blue: u32,
    alpha: u32,
    radius: u32,
    radius_variation: u32,
    life_span: u32,
    life_span_variation: u32,
) -> Ptr {
    let q = super::data::quiet;
    engine_core::typed_call!(
        super::FAMILY,
        0x00c2_1fe0,
        super::emitter_base::construct_with_settings(
            e,
            this,
            name,
            EMITTER_ORDER,
            f32::from_bits(q(speed)),
            f32::from_bits(q(speed_variation)),
            f32::from_bits(q(declination)),
            f32::from_bits(q(declination_variation)),
            f32::from_bits(q(planar_angle)),
            f32::from_bits(q(planar_angle_variation)),
            red,
            green,
            blue,
            alpha,
            f32::from_bits(q(radius)),
            f32::from_bits(q(radius_variation)),
            f32::from_bits(q(life_span)),
            f32::from_bits(q(life_span_variation))
        )
    );
    e.mem.set_u32(this.addr(), VTABLE);
    e.mem.set_u32(this.addr() + EMITTER_OBJECT, emitter_object);
    this
}

// Typed from 00c31db0
/// `NiPSysVolumeEmitter::GetViewerStrings`: the emitter strings, the class name and, with an
/// emitter object, "Emitter Object" with the object's name (its fixed string at +8).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    engine_core::typed_call!(
        super::FAMILY,
        0x00c2_2780,
        super::emitter_base::get_viewer_strings(e, this, strings)
    );
    let class_name = e.global::<u32>(RTTI);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, NI_GET_VIEWER_STRING, crate::nimain::viewer_strings::class_name(e, crate::word_as(class_name)); registers class_name).u32();
    push_viewer_string(e, strings, text);
    let object = e.mem.u32(this.addr() + EMITTER_OBJECT);
    if object != 0 {
        let name = e.mem.u32(object + OBJECT_NAME);
        let text = e
            .call(NI_GET_VIEWER_STRING_TEXT, &args![EMITTER_OBJECT_NAME, name])
            .u32();
        push_viewer_string(e, strings, text);
    }
}
