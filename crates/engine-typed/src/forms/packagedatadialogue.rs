use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `TESDialoguePackageData` (Xbox PDB), 0x20 bytes; the PC offsets are
    /// the same.
    pub struct TESDialoguePackageData: 0x20 {
        /// `fFov` (Xbox PDB).
        0x04 fFov: f32,
        /// `ptopic` (Xbox PDB): `TESTopic *`.
        0x08 ptopic: Ptr,
        /// `pTargetLocation` (Xbox PDB): `PackageLocation *`.
        0x0C pTargetLocation: Ptr,
        /// `bNOHeadtracking` (Xbox PDB).
        0x10 bNOHeadtracking: u8,
        /// `bDoNotControlTarget` (Xbox PDB).
        0x11 bDoNotControlTarget: u8,
        /// `bSpeakerMoveTalk` (Xbox PDB).
        0x12 bSpeakerMoveTalk: u8,
        /// `fDistanceStartTalking` (Xbox PDB).
        0x14 fDistanceStartTalking: f32,
        /// `bSayTo` (Xbox PDB).
        0x18 bSayTo: u8,
        /// `eTriggerType` (Xbox PDB): `PDIAL_TRIGGER_TYPE`.
        0x1C eTriggerType: u32,
    }
}

/// `operator new` (cdecl, size).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `__RTDynamicCast(object, 0, source type, target type, 0)`.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// `PackageLocation::PackageLocation` (Xbox PDB), thiscall.
const PACKAGE_LOCATION_CONSTRUCT: u32 = 0x0067_f030;
/// `PackageLocation::LoadGame` (Xbox PDB): `this`, load buffer.
const PACKAGE_LOCATION_LOAD_GAME: u32 = 0x0067_fbe0;
/// The form lookup by ID used before `dynamic_cast` (cdecl, form ID).
const LOOKUP_FORM: u32 = 0x0048_39c0;
/// `BGSLoadGameBuffer` raw read: `this`, destination, size.
const LOAD_RAW: u32 = 0x0086_4980;
/// `BGSLoadGameBuffer::LoadFormID` (Xbox PDB): the form ID read.
const LOAD_FORM_ID: u32 = 0x0086_48a0;
/// The type descriptors for the topic lookup (source `TESForm`, target the
/// topic class).
const TYPE_FORM: u32 = 0x0118_3028;
const TYPE_TOPIC: u32 = 0x0118_4720;
/// Size of a `PackageLocation`.
const PACKAGE_LOCATION_SIZE: u32 = 0x0c;

/// A topic pointer from a form ID: the form lookup, then `dynamic_cast` from
/// `TESForm` to the topic class.
fn topic_from_form_id(e: &mut Engine, form_id: u32) -> Ptr {
    let form = typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            crate::word_as(0),
            crate::word_as(TYPE_FORM),
            crate::word_as(TYPE_TOPIC),
            crate::word_as(0)
        )
    )
    .into_ret()
    .ptr()
}

/// A new `PackageLocation` (allocation, then the constructor when the
/// allocation succeeded).
fn new_package_location(e: &mut Engine) -> Ptr {
    let block: Ptr = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(PACKAGE_LOCATION_SIZE))
    )
    .into_ret()
    .ptr();
    if block.is_null() {
        Ptr::NULL
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x0067_f030,
            crate::forms::lifecycle::package_location_package_location(e, crate::word_as(block))
        )
        .into_ret()
        .ptr()
    }
}

/// The (offset, size) pairs `SaveGame` and `LoadGame` transfer raw, in order.
const GAME_FIELDS: [(u32, u32); 7] = [
    (0x04, 4),
    (0x10, 1),
    (0x11, 1),
    (0x12, 1),
    (0x14, 4),
    (0x18, 1),
    (0x1c, 4),
];

// Typed from 0067b7d0
/// `TESDialoguePackageData::LoadGame` (Xbox PDB): reads what `SaveGame`
/// wrote. The topic is the form lookup of the loaded ID cast to the topic
/// class; a new `PackageLocation` is built and loaded when the flag byte is
/// set (an old one is not freed).
pub fn tes_dialogue_package_data_load_game(
    e: &mut Engine,
    this: Ptr<TESDialoguePackageData>,
    buffer: Ptr,
) {
    let base = this.addr();
    for (offset, size) in GAME_FIELDS {
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(base + offset),
                crate::word_as(size)
            )
        );
    }
    let form_id = typed_call!(
        crate::save::FAMILY,
        0x0086_48a0,
        crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer))
    )
    .into_ret()
    .u32();
    let topic = topic_from_form_id(e, form_id);
    e.set(this, TESDialoguePackageData::ptopic, topic);
    let has_location = e.with_stack(1, |e, flag| {
        e.mem.set_u8(flag.addr(), 0);
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(flag),
                crate::word_as(1)
            )
        );
        e.mem.u8(flag.addr())
    });
    if has_location != 0 {
        let location = new_package_location(e);
        e.set(this, TESDialoguePackageData::pTargetLocation, location);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_fbe0,
            crate::forms::location_save::load_game(
                e,
                crate::word_as(location),
                crate::word_as(buffer)
            )
        );
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x0067_b7d0,
        tes_dialogue_package_data_load_game(Ptr<TESDialoguePackageData>, Ptr)
    )]
}
