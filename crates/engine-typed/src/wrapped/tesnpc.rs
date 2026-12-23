use engine_core::prelude::*;
use engine_core::types::*;

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `TESNPC` (Xbox PDB), `0x20c` bytes on PC. Offsets are the PC ones (see
    /// the module notes); only the fields the translations use are listed.
    pub struct TESNPC: 0x20c {
        /// `TESForm::cFormType` (Xbox PDB): `0x2a` for an NPC.
        0x04 cFormType: u8,
        /// `TESForm::iFormFlags` (Xbox PDB).
        0x08 iFormFlags: u32,
        /// `TESForm::iFormID` (Xbox PDB).
        0x0C iFormID: u32,
        /// `TESActorBaseData::actorData.iActorBaseFlags` (Xbox PDB), PC
        /// `+0x34`: the `TESActorBaseData` component starts at `+0x30`.
        0x34 iActorBaseFlags: u32,
        /// `TESHealthForm::iHealth` (Xbox PDB); the component starts at `+0xb0`.
        0xB4 iHealth: u32,
        /// `TESRaceForm::pFormRace` (Xbox PDB); the component starts at `+0x10c`.
        0x110 pFormRace: Ptr,
        /// `data` (Xbox PDB, `NPC_DATA`, `0x1c` bytes: `cSkill[14]`, then
        /// `cOffset[14]`).
        0x114 data: Inline<NpcData>,
        /// `pCl` (Xbox PDB): the NPC's `TESClass *` (a form id until `InitItem`
        /// resolves it).
        0x130 pCl: Ptr,
        /// `RaceFaceOffsetCoord` (Xbox PDB): four `0x20`-byte matrices on PC.
        0x134 RaceFaceOffsetCoord: Inline<FaceGenCoord>,
        /// `pAlternateFaceOffsetCoord` (Xbox PDB).
        0x1B4 pAlternateFaceOffsetCoord: Ptr,
        /// `pHair` (Xbox PDB): `TESHair *`.
        0x1B8 pHair: Ptr,
        /// `fHairLength` (Xbox PDB).
        0x1BC fHairLength: f32,
        /// `pEyeColor` (Xbox PDB): `TESEyes *`.
        0x1C0 pEyeColor: Ptr,
        /// `spHeadBiped` (Xbox PDB): `NiPointer<BSFaceGenNiNode>`.
        0x1C4 spHeadBiped: Ptr,
        /// `spHeadSkinned` (Xbox PDB): `NiPointer<BSFaceGenNiNode>`.
        0x1C8 spHeadSkinned: Ptr,
        /// `spBodyModTexture` (Xbox PDB): `NiPointer<NiTexture>`.
        0x1CC spBodyModTexture: Ptr,
        /// `sLastRaceFaceNum` (Xbox PDB).
        0x1D0 sLastRaceFaceNum: u16,
        /// `pCombatStyle` (Xbox PDB): `TESCombatStyle *` (a form id until
        /// `InitItem` resolves it).
        0x1D4 pCombatStyle: Ptr,
        /// `iHairColor` (Xbox PDB).
        0x1D8 iHairColor: u32,
        /// `listHeadParts` (Xbox PDB): `BSSimpleList<BGSHeadPart *>`.
        0x1DC listHeadParts: Inline<BSSimpleList>,
        /// `eBloodImpactMaterial` (Xbox PDB).
        0x1E4 eBloodImpactMaterial: u32,
        /// `iFileOffset` (Xbox PDB).
        0x1E8 iFileOffset: u32,
        /// `pOriginalRace` (Xbox PDB): `TESRace *`.
        0x1EC pOriginalRace: Ptr,
        /// `pFaceNPC` (Xbox PDB): `TESNPC *`.
        0x1F0 pFaceNPC: Ptr,
        /// `fHeight` (Xbox PDB).
        0x1F4 fHeight: f32,
        /// `fWeight` (Xbox PDB).
        0x1F8 fWeight: f32,
        /// `FaceGenUndoStates` (Xbox PDB): `NiTPrimitiveArray<FaceGenUndo *>`.
        0x1FC FaceGenUndoStates: Inline<NiTArray>,
    }
}

layout! {
    /// One face-gen coordinate: four `0x20`-byte matrices (`FR2MatrixVTC`).
    pub struct FaceGenCoord: 0x80 {
        0x00 matrices: u8,
    }
}

layout! {
    /// `NPC_DATA` (Xbox PDB), `0x1c` bytes.
    pub struct NpcData: 0x1c {
        /// `cSkill` (Xbox PDB): 14 bytes.
        0x00 cSkill: u8,
        /// `cOffset` (Xbox PDB): 14 bytes.
        0x0E cOffset: u8,
    }
}
/// The pointer to the game object at `011ddf38` (`004623f0(flag)` sets a
/// flag on it and returns the previous one).
const FLAG_OBJECT: u32 = 0x011d_df38;

// Typed from 006047c0
/// Takes everything off an actor and puts on what the NPC form wears.
pub fn fn_006047c0(
    e: &mut Engine,
    this: Ptr<TESNPC>,
    actor: Ptr,
    _unused_1: u32,
    equip_weapon: bool,
    _unused_2: u32,
    keep_flag: bool,
) {
    if e.hook_users(engine_core::extend::Hook::LockEquipment) != 0
        && e.site(0x0060_47c0, &[this.addr(), actor.addr()]).is_some()
    {
        return;
    }
    let mut saved_flag: u8 = 1;
    if !keep_flag {
        let flag_object = e.global::<u32>(FLAG_OBJECT);
        saved_flag = typed_call!(
            crate::forms::FAMILY,
            0x0046_23f0,
            crate::forms::inventory_updates::tesdatahandler_clear(
                e,
                crate::word_as(flag_object),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u8();
    }
    if e.vcall(actor.addr(), 0x100, &args![]).bool() {
        typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_1b50,
            crate::refr_3d::equip::tes_object_refr_remove_weapon(e, crate::word_as(actor))
        );
    }
    let inventory = typed_call!(
        crate::forms::FAMILY,
        0x004b_f220,
        crate::forms::component_queries::inventory_changes_get_inventory_changes(
            e,
            crate::word_as(actor)
        )
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::forms::FAMILY,
        0x004b_fe50,
        crate::forms::inventory_stacks::inventory_changes_remove_all_objects_worn(
            e,
            crate::word_as(inventory),
            crate::word_as(1u32),
            crate::word_as(actor)
        )
    );

    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        e.vcall(process, 0x168, &args![0u32]);
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        e.vcall(process, 0x16c, &args![0u32]);
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        e.vcall(process, 0x164, &args![0u32]);
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        e.vcall(process, 0x160, &args![0u32, 0u32, 0u32]);
    }

    let mut biped_model: u32 = 0;
    for slot in 0..0x14u32 {
        let item = typed_call!(
            crate::forms::FAMILY,
            0x004c_8220,
            crate::forms::actor_inventory::best_slot_armor(
                e,
                crate::word_as(inventory),
                crate::word_as(this),
                crate::word_as(slot),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .u32();
        if item == 0 {
            continue;
        }
        let mut equip = true;
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
        let covered = (biped_model != 0
            && typed_call!(
                crate::forms::FAMILY,
                0x0048_0af0,
                crate::forms::biped::fills_slot(
                    e,
                    crate::word_as(biped_model),
                    crate::word_as(slot),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .bool())
            || typed_call!(
                crate::forms::FAMILY,
                0x0057_5400,
                crate::forms::unplaced_a_005::inventory::ref_is_wearing_object(
                    e,
                    crate::word_as(actor),
                    crate::word_as(form)
                )
            )
            .into_ret()
            .bool();
        if !covered {
            let first_word = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
            let extra = if first_word != 0 {
                let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
                let itself = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, held));
                e.mem.u32(itself)
            } else {
                0
            };
            if slot == 2 {
                biped_model = typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_43fb,
                    crate::crt::rtti::rt_dyn_cast(
                        e,
                        crate::word_as(form),
                        crate::word_as(0u32),
                        crate::word_as(0x0118_3108u32),
                        crate::word_as(0x0118_3978u32),
                        crate::word_as(0u32)
                    )
                )
                .into_ret()
                .u32();
            } else {
                let model = typed_call!(
                    crate::forms::FAMILY,
                    0x0048_0db0,
                    crate::forms::biped::model_of(e, crate::word_as(form))
                )
                .addr();
                if typed_call!(
                    crate::forms::FAMILY,
                    0x0048_0af0,
                    crate::forms::biped::fills_slot(
                        e,
                        crate::word_as(model),
                        crate::word_as(2u32),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                )
                .into_ret()
                .bool()
                {
                    equip = false;
                }
            }
            if equip {
                e.vcall(actor.addr(), 0x184, &args![form, 1u32, extra, 0u32]);
            }
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_59e0,
            crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                e,
                crate::word_as(item),
                crate::word_as(1u32)
            )
        );
    }

    if equip_weapon && !e.vcall(actor.addr(), 0x22c, &args![0u32]).bool() {
        e.with_stack(4, |e, scale| {
            e.mem.set_f32(scale.addr(), 0.0);
            let weapon = typed_call!(
                crate::forms::FAMILY,
                0x004c_7400,
                crate::forms::actor_inventory::best_weapon(
                    e,
                    crate::word_as(inventory),
                    crate::word_as(this),
                    crate::word_as(scale),
                    crate::word_as(6u32),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .u32();
            if weapon == 0 {
                return;
            }
            let mut free_item = true;
            let weapon_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, weapon));
            if !typed_call!(
                crate::forms::FAMILY,
                0x0057_5400,
                crate::forms::unplaced_a_005::inventory::ref_is_wearing_object(
                    e,
                    crate::word_as(actor),
                    crate::word_as(weapon_form)
                )
            )
            .into_ret()
            .bool()
            {
                let mut extra = 0;
                if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, weapon)) != 0 {
                    let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, weapon));
                    let itself = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, held));
                    extra = e.mem.u32(itself);
                    free_item = false;
                }
                let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, weapon));
                let equipped_form =
                    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, weapon));
                typed_call!(
                    crate::ai::FAMILY,
                    0x0088_c830,
                    crate::ai::actor_p2_equip::equip_object(
                        e,
                        crate::word_as(actor),
                        crate::word_as(equipped_form),
                        crate::word_as(count),
                        crate::word_as(extra),
                        crate::word_as(1u32),
                        crate::word_as(0u32),
                        crate::word_as(1u32)
                    )
                );
                if free_item {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_59e0,
                        crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                            e,
                            crate::word_as(weapon),
                            crate::word_as(1u32)
                        )
                    );
                }
            } else if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
                let weapon_form =
                    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, weapon));
                if weapon_form
                    != typed_call!(
                        crate::ai::FAMILY,
                        0x008a_1710,
                        crate::ai::actor_update::current_weapon(e, crate::word_as(actor))
                    )
                    .into_ret()
                    .u32()
                {
                    let process =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                    let extra = e.vcall(actor.addr(), 0x1d0, &args![]).u32();
                    e.vcall(process, 0x160, &args![weapon, extra, 0u32]);
                }
            }
        });
    }

    if !keep_flag {
        let flag_object = e.global::<u32>(FLAG_OBJECT);
        typed_call!(
            crate::forms::FAMILY,
            0x0046_23f0,
            crate::forms::inventory_updates::tesdatahandler_clear(
                e,
                crate::word_as(flag_object),
                crate::word_as(saved_flag as u32)
            )
        );
    }
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x008c_26e0,
            crate::ai::actor_magic::cast_permanent_magic(
                e,
                crate::word_as(actor),
                crate::word_as(1u32)
            )
        );
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x0060_47c0,
        fn_006047c0(Ptr<TESNPC>, Ptr, u32, bool, u32, bool)
    )]
}
