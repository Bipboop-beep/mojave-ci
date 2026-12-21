use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `BSSoundHandle` (Xbox PDB), 0x0C bytes: the id of the playing sound,
    /// whether success is assumed, and the assumed state.
    pub struct BSSoundHandle: 0x0C {
        /// `iSoundID` (Xbox PDB); `0xFFFFFFFF` for no sound.
        0x00 iSoundID: u32,
        /// `bAssumeSuccess` (Xbox PDB).
        0x04 bAssumeSuccess: u8,
        /// `eState` (Xbox PDB), `BSSoundHandle::ASSUMED_STATE`.
        0x08 eState: u32,
    }
}

layout! {
    /// `ExtraRadiation` (Xbox PDB), 0x10 bytes.
    pub struct ExtraRadiation: 0x10 {
        /// `fRadiation` (Xbox PDB).
        0x0C fRadiation: f32,
    }
}

layout! {
    /// `ExtraRadius` (Xbox PDB), 0x10 bytes.
    pub struct ExtraRadius: 0x10 {
        /// `fRadius` (Xbox PDB).
        0x0C fRadius: f32,
    }
}

layout! {
    /// `ExtraActivateLoopSound` (Xbox PDB), type `0x87`, 0x18 bytes.
    pub struct ExtraActivateLoopSound: 0x18 {
        /// `pHandle` (Xbox PDB): the `BSSoundHandle` held by value.
        0x0C pHandle: Inline<BSSoundHandle>,
    }
}

/// `BSExtraData::~BSExtraData` (the base destructor body).
const BS_EXTRA_DATA_DESTRUCT: u32 = 0x0040_ecb0;
/// `__RTDynamicCast(object, vfDelta, sourceType, targetType, isReference)`.
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// `RTTI Type Descriptor` of `BSExtraData`, the source type of the
/// `dynamic_cast`s in the `Compare` methods.
const BS_EXTRA_DATA_TYPE: u32 = 0x0118_3b2c;
/// `BSExtraData::Compare` (Xbox PDB; `this`, other).
const BS_EXTRA_DATA_COMPARE: u32 = 0x0040_f700;
/// `BSSoundHandle`'s destructor (it does nothing; `this` is the handle).
const SOUND_HANDLE_DESTRUCT: u32 = 0x0048_3710;
const EXTRA_ACTIVATE_LOOP_SOUND_VTABLE: u32 = 0x0101_5f18;

/// `RTTI Type Descriptor`s of the classes whose `Compare` casts `other`.
const EXTRA_RADIUS_TYPE: u32 = 0x0118_43a8;
const EXTRA_RADIATION_TYPE: u32 = 0x0118_43c4;

/// The address of the payload word at +0xc.
fn payload<T>(this: Ptr<T>) -> Ptr {
    Ptr::new(this.addr() + 0xc)
}

/// The destructor body of those classes: the vtable is stored again when
/// `vtable` is given, the handle's destructor (`00483710`) runs, then the base
/// destructor.
fn destroy_sound_holder(e: &mut Engine, this: Ptr, vtable: Option<u32>) {
    if let Some(vtable) = vtable {
        e.mem.set_u32(this.addr(), vtable);
    }
    typed_call!(crate::dispatch::FAMILY, 0x0048_3710, crate::dispatch::refs::nothing_1(e, crate::word_as(payload(this))));
    typed_call!(crate::cell_refs::FAMILY, 0x0040_ecb0, crate::cell_refs::extra_list::extra_data_drop(e, crate::word_as(this)));
}

// Typed from 00436720
/// `ExtraActivateLoopSound`'s destructor body (the engine map has no name for
/// it): resets the vtable, destroys the handle, runs the base destructor.
pub fn fn_00436720(e: &mut Engine, this: Ptr<ExtraActivateLoopSound>) {
    destroy_sound_holder(e, this.cast(), Some(EXTRA_ACTIVATE_LOOP_SOUND_VTABLE));
}

/// The start of the `Compare`s below: casts `other` to the class with the RTTI
/// descriptor `target_type`, then asks `BSExtraData::Compare`. `None` means the
/// answer is already true.
fn compare_start(e: &mut Engine, this: Ptr, other: Ptr, target_type: u32) -> Option<Ptr> {
    let cast: Ptr = typed_call!(crate::crt::FAMILY, 0x00ec_43fb, crate::crt::rtti::rt_dyn_cast(e, crate::word_as(other), crate::word_as(0u32), crate::word_as(BS_EXTRA_DATA_TYPE), crate::word_as(target_type), crate::word_as(0u32))).into_ret().ptr();
    if cast.is_null() {
        return None;
    }
    if typed_call!(crate::cell_refs::FAMILY, 0x0040_f700, crate::cell_refs::extra_list::extra_compare(e, crate::word_as(this), crate::word_as(other))).into_ret().bool() {
        return None;
    }
    Some(cast)
}

/// `Compare` of the classes whose payload is one `float` at +0xc.
fn compare_float_payload(e: &mut Engine, this: Ptr, other: Ptr, target_type: u32) -> bool {
    let Some(cast) = compare_start(e, this, other, target_type) else {
        return true;
    };
    // `FUCOMPP`: differing or unordered (NaN) floats count as different.
    f32::from_bits(e.mem.u32(this.addr() + 0xc)) != f32::from_bits(e.mem.u32(cast.addr() + 0xc))
}

// Typed from 00436bd0
/// `ExtraRadius::Compare` (Xbox PDB): true when `other` is not an
/// `ExtraRadius`, when `BSExtraData::Compare` says so, or when `fRadius`
/// differs.
pub fn extra_radius_compare(e: &mut Engine, this: Ptr<ExtraRadius>, other: Ptr) -> bool {
    compare_float_payload(e, this.cast(), other, EXTRA_RADIUS_TYPE)
}

// Typed from 00436c40
/// `ExtraRadiation::Compare` (Xbox PDB): true when `other` is not an
/// `ExtraRadiation`, when `BSExtraData::Compare` says so, or when
/// `fRadiation` differs.
pub fn extra_radiation_compare(e: &mut Engine, this: Ptr<ExtraRadiation>, other: Ptr) -> bool {
    compare_float_payload(e, this.cast(), other, EXTRA_RADIATION_TYPE)
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0043_6720, fn_00436720(Ptr<ExtraActivateLoopSound>)),
        entry!(0x0043_6bd0, extra_radius_compare(Ptr<ExtraRadius>, Ptr) -> bool),
        entry!(0x0043_6c40, extra_radiation_compare(Ptr<ExtraRadiation>, Ptr) -> bool),
    ]
}
