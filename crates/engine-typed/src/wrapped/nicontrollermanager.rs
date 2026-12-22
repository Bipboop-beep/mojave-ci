use engine_core::prelude::*;
use engine_core::types::NiTArray;

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `NiTPrimitiveSet<unsigned int>` (Xbox PDB), 0xC bytes (no vtable).
    pub struct NiTPrimitiveSet: 0x0C {
        /// `m_pBase` (Xbox PDB).
        0x00 m_pBase: u32,
        /// `m_uiAlloced` (Xbox PDB): capacity.
        0x04 m_uiAlloced: u32,
        /// `m_uiUsed` (Xbox PDB).
        0x08 m_uiUsed: u32,
    }
}

layout! {
    /// `NiControllerManager` (Xbox PDB), 0x7c bytes on PC as on the Xbox: an
    /// `NiTimeController` (0x34 bytes), the sequences, the active ones, the
    /// name map, the animation-note listener, the cumulative flag, the temporary
    /// blend sequences and the object palette.
    pub struct NiControllerManager: 0x7c {
        /// `NiTimeController::m_uFlags` (Xbox PDB).
        0x08 m_uFlags: u16,
        /// `NiTimeController::m_pkTarget` (Xbox PDB).
        0x2C m_pkTarget: Ptr,
        /// `m_kSequenceArray` (Xbox PDB): `NiTObjectArray<NiPointer<NiControllerSequence>>`.
        0x34 m_kSequenceArray: Inline<NiTArray>,
        /// `m_kActiveSequences` (Xbox PDB): `NiTPrimitiveSet<NiControllerSequence *>`.
        0x44 m_kActiveSequences: Inline<NiTPrimitiveSet>,
        /// `m_kStringMap` (Xbox PDB): `NiTStringPointerMap<NiControllerSequence *>`.
        0x50 m_kStringMap: Inline<NiTStringPointerMap>,
        /// `pListener` (Xbox PDB): `BSAnimNoteListener *`.
        0x64 pListener: Ptr,
        /// `m_bCumulative` (Xbox PDB).
        0x68 m_bCumulative: u8,
        /// `m_kTempBlendSeqs` (Xbox PDB): `NiTObjectSet<NiPointer<NiControllerSequence>>`.
        0x6C m_kTempBlendSeqs: Inline<NiTPrimitiveSet>,
        /// `m_spObjectPalette` (Xbox PDB): `NiPointer<NiAVObjectPalette>`.
        0x78 m_spObjectPalette: Ptr,
    }
}

layout! {
    /// `NiTStringPointerMap<NiControllerSequence *>` (Xbox PDB), 0x14 bytes: an
    /// `NiTMapBase` (vtable, bucket count, bucket array, item count) and the copy flag.
    pub struct NiTStringPointerMap: 0x14 {
        /// `m_uiHashSize` (Xbox PDB).
        0x04 m_uiHashSize: u32,
        /// `m_ppkHashTable` (Xbox PDB).
        0x08 m_ppkHashTable: Ptr,
        /// `m_kAllocator.m_uiCount` (Xbox PDB).
        0x0C m_uiCount: u32,
        /// `m_bCopy` (Xbox PDB): whether the map owns copies of its key strings.
        0x10 m_bCopy: bool,
    }
}

const SEQUENCE_ACTIVATE: u32 = 0x00a3_4f20;
const SLOT_DEACTIVATE: u32 = 0x8c;

// Typed from 00a2e280
/// Fades from an active sequence to an inactive one. False when either is in the wrong state.
#[allow(clippy::too_many_arguments)]
pub fn fn_00a2e280(
    e: &mut Engine,
    _this: Ptr,
    source: Ptr,
    destination: Ptr,
    first_float: f32,
    first_word: u32,
    second_word: u32,
    second_float: f32,
    other_sequence: Ptr,
) -> u8 {
    if e.mem.u32(source.addr() + 0x44) == 0 {
        return 0;
    }
    if e.mem.u32(destination.addr() + 0x44) != 0 {
        return 0;
    }
    e.vcall(
        source.addr(),
        SLOT_DEACTIVATE,
        &args![x87_quiet(first_float), 0u32],
    );
    e.call(
        SEQUENCE_ACTIVATE,
        &args![
            destination,
            first_word,
            second_word,
            x87_quiet(second_float),
            x87_quiet(first_float),
            other_sequence,
            0u32
        ],
    )
    .u8()
}

// Typed from 00a2f800
/// Blends an inactive sequence in through a temporary one. False when it is not inactive.
pub fn fn_00a2f800(
    e: &mut Engine,
    this: Ptr<NiControllerManager>,
    sequence: Ptr,
    first_float: f32,
    second_float: f32,
    third_word: u32,
    extra: u32,
) -> u8 {
    if e.mem.u32(sequence.addr() + 0x44) != 0 {
        return 0;
    }
    let temp = typed_call!(
        crate::animation::FAMILY,
        0x00a2_f170,
        crate::animation::controller_manager::get_temp_blend_sequence(
            e,
            crate::word_as(this),
            crate::word_as(sequence),
            crate::word_as(extra)
        )
    )
    .into_ret()
    .ptr::<()>();
    typed_call!(
        crate::animation::FAMILY,
        0x00a3_50d0,
        crate::animation::controller_sequence::fn_00a350d0(
            e,
            crate::word_as(temp),
            crate::word_as(sequence),
            crate::word_as(x87_quiet(second_float)),
            crate::word_as(x87_quiet(first_float)),
            crate::word_as(third_word),
            crate::word_as(1.0f32),
            crate::word_as(1.0f32),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u8()
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a2_e280, fn_00a2e280(Ptr, Ptr, Ptr, f32, u32, u32, f32, Ptr) -> u8),
        entry!(
            0x00a2_f800,
            fn_00a2f800(Ptr<NiControllerManager>, Ptr, f32, f32, u32, u32) -> u8
        ),
    ]
}
