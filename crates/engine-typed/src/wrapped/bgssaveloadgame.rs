use engine_core::prelude::*;

#[allow(unused_imports)]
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

/// The player character pointer.
pub(crate) const PLAYER: u32 = 0x011d_ea3c;
/// The `TES` world object pointer.
pub(crate) const WORLD: u32 = 0x011d_ea10;
/// Pointer to the I/O manager.
pub(crate) const IO_MANAGER: u32 = 0x0120_2d98;

// Virtual slots (byte offsets) the translations use. The names are the Xbox
// PDB's; the three marked "not confirmed" sit at offsets where the PDB's
// slot has another name or signature, so only the use is described.
/// `BGSLoadGameBuffer` slot 4, `GetForm` (Xbox PDB): the form the buffer loads.
const BUFFER_SLOT_GET_FORM: u32 = 0x04;
/// `BGSLoadGameBuffer` slot 8, `GetReference` (Xbox PDB).
const BUFFER_SLOT_GET_REFERENCE: u32 = 0x08;
/// `TESForm::InitLoadGame` (Xbox PDB) and `FinishLoadGame` (Xbox PDB): the two
/// steps of the unload pass, each called with a load buffer.
const FORM_SLOT_INIT_LOAD_GAME: u32 = 0x64;
const FORM_SLOT_FINISH_LOAD_GAME: u32 = 0x84;
/// `TESForm::IsActor` (Xbox PDB).
const FORM_SLOT_IS_ACTOR: u32 = 0x100;
/// Reference slot `0x244` (not confirmed: the Xbox PDB lists
/// `MovetoMiddleLow` on the player here), called without arguments.
const REFERENCE_SLOT_RELEASE: u32 = 0x244;

/// A temporary `BGSChangeFlags` holding `value`, as the game builds one on
/// its stack to pass it by value: `008c71b0(temp, value)`. Returns the word.
pub(crate) fn change_flags(e: &mut Engine, value: u32) -> u32 {
    e.with_stack(4, |e, temp| {
        typed_call!(
            crate::dispatch::FAMILY,
            0x008c_71b0,
            crate::dispatch::refs::store_word(e, crate::word_as(temp), crate::word_as(value))
        );
        e.mem.u32(temp.addr())
    })
}

// Typed from 008492b0
/// Ends a load: finishes each loaded form, unloads the references marked for it and empties the buffers.
pub fn fn_008492b0(e: &mut Engine, this: Ptr<BGSSaveLoadGame>, full: bool) {
    let array = this.byte_add(0x24);
    typed_call!(
        crate::save::FAMILY,
        0x0084_9540,
        crate::save::game::fn_00849540(e, crate::word_as(this), crate::word_as(true))
    );
    if full {
        // 008492cb: the I/O manager word is loaded here, after `00849540`.
        let io_manager = e.global::<u32>(IO_MANAGER);
        typed_call!(
            crate::save::FAMILY,
            0x0084_95b0,
            crate::save::game::fn_008495b0(e, crate::word_as(Ptr::<()>::new(io_manager)))
        );
    }
    let mut index = 0u32;
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array)) {
        let element = typed_call!(
            crate::pathing::FAMILY,
            0x006a_7ad0,
            crate::pathing::search::element(e, crate::word_as(array), crate::word_as(index))
        )
        .into_ret()
        .u32();
        let buffer = e.mem.u32(element);
        if buffer != 0 {
            let form = e.vcall(buffer, BUFFER_SLOT_GET_FORM, &args![]).u32();
            if form != 0 {
                e.vcall(form, FORM_SLOT_INIT_LOAD_GAME, &args![buffer]);
            }
        }
        index += 1;
    }
    if full {
        // 00849343..00849364 / 008493a0: each global word (`TES`, the I/O
        // manager, the player) is loaded at its call, after the forms'
        // `InitLoadGame` calls above.
        let world = e.global::<u32>(WORLD);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_9920,
            crate::cell_refs::tes_p2::fn_00459920(e, crate::word_as(world))
        );
        let io_manager = e.global::<u32>(IO_MANAGER);
        typed_call!(
            crate::io_tasks::FAMILY,
            0x00c3_e340,
            crate::io_tasks::fn_00c3e340(e, crate::word_as(io_manager))
        );
        let io_manager = e.global::<u32>(IO_MANAGER);
        typed_call!(
            crate::io_tasks::FAMILY,
            0x0045_6520,
            crate::io_tasks::io_manager_load_queued_priority(e, crate::word_as(io_manager))
        );
        let player = e.global::<u32>(PLAYER);
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        )
        .into_ret()
        .u32();
        let physics = if cell != 0 {
            typed_call!(
                crate::game_update::FAMILY,
                0x0045_43c0,
                crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
            )
            .into_ret()
            .u32()
        } else {
            0
        };
        if physics != 0 {
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_a870,
                crate::havok::world_queries::bhk_world_deactivate_all_islands(
                    e,
                    crate::word_as(physics)
                )
            );
        }
        let world = e.global::<u32>(WORLD);
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_cda0,
            crate::game_update::tes_settings::visit_loaded_cells(e, crate::word_as(world))
        );
    }
    let sub_buffers = e.get(this, BGSSaveLoadGame::pQueuedSubBuffersMap);
    typed_call!(
        crate::save::FAMILY,
        0x0086_5360,
        crate::save::load_game_sub_buffer::fn_00865360(e, crate::word_as(sub_buffers))
    );
    let mut index = 0u32;
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array)) {
        let element = typed_call!(
            crate::pathing::FAMILY,
            0x006a_7ad0,
            crate::pathing::search::element(e, crate::word_as(array), crate::word_as(index))
        )
        .into_ret()
        .u32();
        let buffer = e.mem.u32(element);
        if buffer != 0 {
            let form = e.vcall(buffer, BUFFER_SLOT_GET_FORM, &args![]).u32();
            if form != 0 {
                e.vcall(form, FORM_SLOT_FINISH_LOAD_GAME, &args![buffer]);
                if typed_call!(
                    crate::save::FAMILY,
                    0x0084_9590,
                    crate::save::game::fn_00849590(e, crate::word_as(Ptr::<()>::new(buffer)))
                )
                .into_ret()
                .bool()
                {
                    let reference = e.vcall(buffer, BUFFER_SLOT_GET_REFERENCE, &args![]).u32();
                    let flags = change_flags(e, 8);
                    typed_call!(
                        crate::game_update::FAMILY,
                        0x0084_a690,
                        crate::game_update::changes::add_change(
                            e,
                            crate::word_as(this),
                            crate::word_as(reference),
                            crate::word_as(flags),
                            crate::word_as(1u32)
                        )
                    );
                    if e.vcall(reference, FORM_SLOT_IS_ACTOR, &args![]).bool()
                        && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, reference))
                            != 0
                    {
                        e.vcall(reference, REFERENCE_SLOT_RELEASE, &args![]);
                    }
                    typed_call!(
                        crate::save::FAMILY,
                        0x0084_9730,
                        crate::save::game::bgssaveloadgame_unload_form(
                            e,
                            crate::word_as(this),
                            crate::word_as(Ptr::<()>::new(reference)),
                            crate::word_as(true)
                        )
                    );
                    let cell = typed_call!(
                        crate::ai_queries::FAMILY,
                        0x008d_6f30,
                        crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
                    )
                    .into_ret()
                    .u32();
                    if cell != 0 {
                        typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0054_ca90,
                            crate::cell_refs::scene_effects::tes_object_cell_remove_reference(
                                e,
                                crate::word_as(cell),
                                crate::word_as(reference)
                            )
                        );
                    }
                    typed_call!(
                        crate::garbage::FAMILY,
                        0x0086_7f90,
                        crate::garbage::collect::garbage_collector_add(
                            e,
                            crate::word_as(reference)
                        )
                    );
                }
                typed_call!(
                    crate::forms::FAMILY,
                    0x0046_a010,
                    crate::forms::methods::tesdatahandler_clear_offset(
                        e,
                        crate::word_as(form),
                        crate::word_as(0u32)
                    )
                );
            }
            typed_call!(
                crate::magic::FAMILY,
                0x0081_db60,
                crate::magic::projectiles::load_game_buffer_delete(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(1u32)
                )
            );
        }
        index += 1;
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, crate::word_as(array), crate::word_as(1u32))
    );
    let changed_id_map = e.get(this, BGSSaveLoadGame::pChangedFormIDMap);
    typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(changed_id_map))
    );
    typed_call!(
        crate::save::FAMILY,
        0x0084_9540,
        crate::save::game::fn_00849540(e, crate::word_as(this), crate::word_as(false))
    );
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0084_92b0, fn_008492b0(Ptr<BGSSaveLoadGame>, bool))]
}
