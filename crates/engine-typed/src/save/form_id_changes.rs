//! `BGSSaveLoadGame::AddChangedFormID` (`0084aa30`).

use engine_core::prelude::*;
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `BGSSaveLoadGame` (Xbox PDB), 0x24C bytes: the object that writes and
    /// reads the save body.
    pub struct BGSSaveLoadGame: 0x24C {
        /// `pChangesMap` (Xbox PDB): `BGSSaveLoadChangesMap*`.
        0x000 pChangesMap: Ptr,
        /// `pOldChangesMap` (Xbox PDB): `BGSSaveLoadChangesMap*`.
        0x004 pOldChangesMap: Ptr,
        /// `pFormIDMap` (Xbox PDB): `BGSSaveLoadFormIDMap*`.
        0x008 pFormIDMap: Ptr,
        /// `pWorldspaceFormIDMap` (Xbox PDB): `BGSSaveLoadFormIDMap*`.
        0x00C pWorldspaceFormIDMap: Ptr,
        /// `pReferencesMap` (Xbox PDB): `BGSSaveLoadReferencesMap*`.
        0x010 pReferencesMap: Ptr,
        /// `pQueuedSubBuffersMap` (Xbox PDB).
        0x014 pQueuedSubBuffersMap: Ptr,
        /// `pChangedFormIDMap` (Xbox PDB): `NiTMap<unsigned int,unsigned int>*`.
        0x018 pChangedFormIDMap: Ptr,
        /// `pHistory` (Xbox PDB): `BGSSaveLoadHistory*`.
        0x01C pHistory: Ptr,
        /// `pReconstructForms` (Xbox PDB):
        /// `BGSReconstructFormsInAllFilesMap*`.
        0x020 pReconstructForms: Ptr,
        /// `FormBufferArray` (Xbox PDB): `BSSimpleArray<BGSLoadFormBuffer *,1024>`
        /// (0x10 bytes, embedded).
        0x024 FormBufferArray: Inline<engine_core::types::BSSimpleArray>,
        /// `QueuedInitPackageLocationsActorMap` (Xbox PDB):
        /// `NiTMap<unsigned int,Actor *>` (0x10 bytes, embedded).
        0x034 QueuedInitPackageLocationsActorMap: Inline<()>,
        /// `cFileIndexArray` (Xbox PDB): `u8[255]`, the save's plugin index to
        /// the loaded plugin index (0xff when the plugin is missing).
        0x044 cFileIndexArray: u8,
        /// `cReverseFileIndexArray` (Xbox PDB): `u8[255]`, loaded index to
        /// save index.
        0x143 cReverseFileIndexArray: u8,
        /// `iGlobalFlags` (Xbox PDB). Bit 0 is set and cleared by
        /// `007d6bd0`, bit 1 (2) is set while a load runs (`0042ce10` tests
        /// it), bit 2 (4) by `00847d00` while a save runs, bit 3 (8) while
        /// the unload pass runs, bit 7 (0x80) is tested by `00848cf0`.
        0x244 iGlobalFlags: u32,
        /// `cCurrentMinorVersion` (Xbox PDB): the minor version of the save
        /// being loaded (0xff when none).
        0x248 cCurrentMinorVersion: u8,
    }
}

/// `SaveGameWarning(format, ...)` (cdecl).
pub(crate) const SAVE_GAME_WARNING: u32 = 0x0084_5cc0;
/// `"FORMS: Trying to set new form ID %08X for old form ID %08X, but already in
/// map with value %08X"`.
pub(crate) const CHANGED_ID_CONFLICT_WARNING: u32 = 0x0107_f338;

// Typed from 0084aa30
/// `BGSSaveLoadGame::AddChangedFormID`: maps an old id to a new one, with a warning when it
/// replaces another.
pub fn bgssaveloadgame_add_changed_form_id(
    e: &mut Engine,
    this: Ptr<BGSSaveLoadGame>,
    old_id: u32,
    new_id: u32,
) {
    let map = e.get(this, BGSSaveLoadGame::pChangedFormIDMap);
    e.with_stack(4, |e, slot| {
        if typed_call!(
            crate::dispatch::FAMILY,
            0x0085_3130,
            crate::dispatch::refs::map_lookup(
                e,
                crate::word_as(map),
                crate::word_as(old_id),
                crate::word_as(slot)
            )
        )
        .into_ret()
        .bool()
        {
            let existing = e.mem.u32(slot.addr());
            e.call(
                SAVE_GAME_WARNING,
                &args![CHANGED_ID_CONFLICT_WARNING, new_id, old_id, existing],
            );
        }
    });
    let map = e.get(this, BGSSaveLoadGame::pChangedFormIDMap);
    typed_call!(
        crate::save::FAMILY,
        0x0084_4700,
        crate::save::refs::set_at(
            e,
            crate::word_as(map),
            crate::word_as(old_id),
            crate::word_as(new_id)
        )
    );
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x0084_aa30,
        bgssaveloadgame_add_changed_form_id(Ptr<BGSSaveLoadGame>, u32, u32)
    )]
}
