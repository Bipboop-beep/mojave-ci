use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `HighProcess` (Xbox PDB), size 0x46c: every field its constructor
    /// sets (PC offsets equal the PDB's).
    pub struct HighProcess: 0x46c {
        /// `iHourPackageEvaluated` (`MiddleLowProcess`).
        0x0b4 iHourPackageEvaluated: i32,
        /// `pDetectedActorList`: `BSSimpleList<DetectionState *>*`.
        0x25c pDetectedActorList: Ptr,
        /// `pActorsWhoDetectMeList`.
        0x260 pActorsWhoDetectMeList: Ptr,
        /// `pLastSpokeToList`: `BSSimpleList<Actor *>*`.
        0x264 pLastSpokeToList: Ptr,
        /// `pThreadDetectList`.
        0x268 pThreadDetectList: Ptr,
        /// `pTempActorsWhoDetectMeList`.
        0x26c pTempActorsWhoDetectMeList: Ptr,
        /// `bEvaluateDetection`.
        0x270 bEvaluateDetection: u8,
        /// `fDetectListTimer`.
        0x294 fDetectListTimer: f32,
        /// `fIdleChatterTimer`.
        0x298 fIdleChatterTimer: f32,
        /// `bSayGoodByePlayer`.
        0x29c bSayGoodByePlayer: u8,
        /// `bProcessGreetSayTo`.
        0x29d bProcessGreetSayTo: u8,
        /// `fClearTalkToListTimer`.
        0x2a0 fClearTalkToListTimer: f32,
        /// `plastDetected`.
        0x2a4 plastDetected: Ptr,
        /// `fTalkTimer`.
        0x2a8 fTalkTimer: f32,
        /// `pPathLookAtTarget`.
        0x2ac pPathLookAtTarget: Ptr,
        /// `fMaxAlpha`.
        0x2b0 fMaxAlpha: f32,
        /// `fPackageEvalTimer`.
        0x2b4 fPackageEvalTimer: f32,
        /// `fUseItemTimer`.
        0x2b8 fUseItemTimer: f32,
        /// `fHoldAttackTimer`.
        0x2bc fHoldAttackTimer: f32,
        /// `sShotsFired`.
        0x2c0 sShotsFired: i16,
        /// `sShotsToFire`.
        0x2c2 sShotsToFire: i16,
        /// `sBurstsFired`.
        0x2c4 sBurstsFired: i16,
        /// `bCheckDeadTalk`.
        0x2c6 bCheckDeadTalk: u8,
        /// `bSkippedUpdate`.
        0x2c7 bSkippedUpdate: u8,
        /// `fCheckToTalkTimer`.
        0x2c8 fCheckToTalkTimer: f32,
        /// `pNode`: `NiNode*`.
        0x2cc pNode: Ptr,
        /// `fDelayTimer`.
        0x2d0 fDelayTimer: f32,
        /// `fDistanceMoved`.
        0x2d4 fDistanceMoved: f32,
        /// `fTurnTime`.
        0x2d8 fTurnTime: f32,
        /// `cLastTurnDir`.
        0x2dc cLastTurnDir: u8,
        /// `fEvaluateAcquireTimer`.
        0x2e0 fEvaluateAcquireTimer: f32,
        /// `pBoneLOD`.
        0x2e4 pBoneLOD: Ptr,
        /// `iLastBoneLOD`.
        0x2e8 iLastBoneLOD: u32,
        /// `sAnimAction`.
        0x2ec sAnimAction: i16,
        /// `pAnimSeq`.
        0x2f0 pAnimSeq: Ptr,
        /// `bAutomaticFireAtLeastOne`.
        0x2f4 bAutomaticFireAtLeastOne: u8,
        /// `fDetectionTimer`.
        0x2f8 fDetectionTimer: f32,
        /// `iLastDetection`.
        0x2fc iLastDetection: i16,
        /// `pGreetActor`.
        0x30c pGreetActor: Ptr,
        /// `fSoundDelay`.
        0x310 fSoundDelay: f32,
        /// `bGreetingFlag`.
        0x32c bGreetingFlag: u8,
        /// `fGreetingTimer`.
        0x330 fGreetingTimer: f32,
        /// `fIdleTimer`.
        0x334 fIdleTimer: f32,
        /// `fDetectGreetTimer`.
        0x338 fDetectGreetTimer: f32,
        /// `fBreathTimer`.
        0x33c fBreathTimer: f32,
        /// `bHeadTrack`.
        0x340 bHeadTrack: u8,
        /// `fVoiceTimer`.
        0x344 fVoiceTimer: f32,
        /// `bLipQuequed`.
        0x348 bLipQuequed: u8,
        /// `bWeaponAlertDrawn`.
        0x349 bWeaponAlertDrawn: u8,
        /// `fAwarePlayerTimer`.
        0x34c fAwarePlayerTimer: f32,
        /// `pIdleToPlay`.
        0x350 pIdleToPlay: Ptr,
        /// `bDialoguewithPlayer`.
        0x364 bDialoguewithPlayer: u8,
        /// `pGreetTopic`.
        0x368 pGreetTopic: Ptr,
        /// `pDialogTarget`.
        0x370 pDialogTarget: Ptr,
        /// `bContinuingPackageforPC`.
        0x374 bContinuingPackageforPC: u8,
        /// `bActivateAnim`.
        0x375 bActivateAnim: u8,
        /// `fScriptPackageEndTime`.
        0x378 fScriptPackageEndTime: f32,
        /// `fHealthBarAlphaValue`.
        0x37c fHealthBarAlphaValue: f32,
        /// `fActorHealthPercentage`.
        0x384 fActorHealthPercentage: f32,
        /// `fHealthBarEmittanceValue`.
        0x388 fHealthBarEmittanceValue: f32,
        /// `iNumberGuardsPersuing`.
        0x39c iNumberGuardsPersuing: u32,
        /// `bStop`.
        0x3a0 bStop: u8,
        /// `fReEquipArmorTimer`.
        0x3a4 fReEquipArmorTimer: f32,
        /// `bUnequippedArmorToSwim`.
        0x3a8 bUnequippedArmorToSwim: u8,
        /// `iHasHealingSpell`.
        0x3ac iHasHealingSpell: u32,
        /// `iHasHealingPotion`.
        0x3b0 iHasHealingPotion: u32,
        /// `pLeveledSpellList`.
        0x3b4 pLeveledSpellList: Ptr,
        /// `cLastTurn`.
        0x3b8 cLastTurn: u8,
        /// `bCurrentlyReanimating`.
        0x3b9 bCurrentlyReanimating: u8,
        /// `fDetectionModifer`.
        0x3bc fDetectionModifer: f32,
        /// `fDetectionModifierTimer`.
        0x3c0 fDetectionModifierTimer: f32,
        /// `fLightLevel`.
        0x3c4 fLightLevel: f32,
        /// `fLightLevelTimer`.
        0x3c8 fLightLevelTimer: f32,
        /// `pLipSynicAnim`.
        0x3cc pLipSynicAnim: Ptr,
        /// `bWaitingForLipFile`.
        0x3d0 bWaitingForLipFile: u8,
        /// `bLipFileFailed`.
        0x3d1 bLipFileFailed: u8,
        /// `pCurrentMuzzleFlash`.
        0x3d4 pCurrentMuzzleFlash: Ptr,
        /// `iDetectionCounter`.
        0x3d8 iDetectionCounter: u32,
        /// `pActorsGeneratedDetectionEvent`.
        0x3dc pActorsGeneratedDetectionEvent: Ptr,
        /// `bFinishingCombatPackage`.
        0x3e0 bFinishingCombatPackage: u8,
        /// `m_pSayToDialogueTopic`.
        0x3e4 m_pSayToDialogueTopic: Ptr,
        /// `eFadeState`.
        0x3e8 eFadeState: u32,
        /// `fFadeAlpha`.
        0x3ec fFadeAlpha: f32,
        /// `pTeleportFadeRef`.
        0x3f0 pTeleportFadeRef: Ptr,
        /// `pMoveToFadeStruct`.
        0x3f4 pMoveToFadeStruct: Ptr,
        /// `pLastTarget`.
        0x41c pLastTarget: Ptr,
        /// `bForceRotate`.
        0x420 bForceRotate: u8,
        /// `ePostAnimActon`.
        0x424 ePostAnimActon: u32,
        /// `pActorValueCache`.
        0x428 pActorValueCache: Ptr,
        /// `fCachedActorHeight`.
        0x42c fCachedActorHeight: f32,
        /// `eSpecialIdleType`.
        0x430 eSpecialIdleType: u32,
        /// `fHighestRadiation`.
        0x440 fHighestRadiation: f32,
        /// `fRadiationTimer`.
        0x43c fRadiationTimer: f32,
        /// `bPlantedExplosive`.
        0x444 bPlantedExplosive: u8,
        /// `bNeedTalkPlayer`.
        0x445 bNeedTalkPlayer: u8,
        /// `fTakeBackTimer`.
        0x448 fTakeBackTimer: f32,
        /// `pListOfAvoidAreas`.
        0x44c pListOfAvoidAreas: Ptr,
        /// `fAvoidWaitTimer`.
        0x450 fAvoidWaitTimer: f32,
        /// `pSubtitleVoice`.
        0x454 pSubtitleVoice: Ptr,
        /// `bHiding`.
        0x458 bHiding: u8,
        /// `bIsDoingSayTo`.
        0x459 bIsDoingSayTo: u8,
    }
}

layout! {
    /// `AvoidAreaStruct` (Xbox PDB), 0x34 bytes: an entry of
    /// `HighProcess::pListOfAvoidAreas`. The first 0x24 bytes are a
    /// `PathingAvoidNode`.
    pub struct AvoidAreaStruct: 0x34 {
        /// `fTimeExpire` (Xbox PDB).
        0x24 fTimeExpire: f32,
        /// `pRadiationMarker` (Xbox PDB): `TESObjectSTAT*`.
        0x28 pRadiationMarker: Ptr,
        /// `afRadiationLevel` (Xbox PDB).
        0x2c afRadiationLevel: f32,
        /// `pRefObj` (Xbox PDB): `TESObjectREFR*`.
        0x30 pRefObj: Ptr,
    }
}

fn set_targeted(e: &mut Engine, reference: u32) {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_4db0,
        crate::cell_refs::refr_lifecycle::set_targeted(
            e,
            crate::word_as(reference),
            crate::word_as(1u32)
        )
    );
}

// Typed from 009042a0
/// `HighProcess::AddAvoidPathingArea` (Xbox PDB): adds an avoid area for
/// `reference` to `pListOfAvoidAreas` (+0x44c), creating the list when the
/// process has none. The area is a `PathingAvoidNode` built by `006915d0`
/// from the position, `radius` and `radiation_level` (its cost), then
/// `fTimeExpire`, `pRadiationMarker`, `afRadiationLevel` and `pRefObj` are
/// set and `reference` is marked targeted. When the process's
/// `fHighestRadiation` is not positive, asks `actor` to start an avoid
/// package (`008982c0`), with `time_expire` as its time unless that is
/// `f32::MAX` or the actor is pathing (`008b3bd0`), then 0.
#[allow(clippy::too_many_arguments)]
pub fn high_process_add_avoid_pathing_area(
    e: &mut Engine,
    this: Ptr<HighProcess>,
    actor: Ptr,
    position_x: f32,
    position_y: f32,
    position_z: f32,
    radius: f32,
    time_expire: f32,
    radiation_level: f32,
    reference: Ptr,
    radiation_marker: Ptr,
) {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x34u32))
    )
    .into_ret()
    .u32();
    let area: Ptr<AvoidAreaStruct> = if block != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x008f_db90,
            crate::ai::lifecycle::highprocess_construct(e, crate::word_as(block))
        )
        .into_ret()
        .ptr()
    } else {
        Ptr::NULL
    };
    // The node is built into a temporary and copied over the area's first
    // nine words.
    let node_words: Vec<u32> = e.with_stack(0x30, |e, scratch| {
        let point = scratch;
        e.mem.set_f32(point.addr(), position_x);
        e.mem.set_f32(point.addr() + 4, position_y);
        e.mem.set_f32(point.addr() + 8, position_z);
        let temporary = scratch.byte_add(0xc);
        let built = typed_call!(
            crate::pathing::FAMILY,
            0x0069_15d0,
            crate::pathing::navmesh::avoid_node_base_new(
                e,
                crate::word_as(temporary),
                crate::word_as(point),
                crate::word_as(radius),
                crate::word_as(radiation_level)
            )
        )
        .addr();
        (0..9).map(|i| e.mem.u32(built + 4 * i)).collect()
    });
    for (i, word) in node_words.iter().enumerate() {
        e.mem.set_u32(area.addr() + 4 * i as u32, *word);
    }
    e.set(area, AvoidAreaStruct::afRadiationLevel, radiation_level);
    e.set(area, AvoidAreaStruct::fTimeExpire, time_expire);
    e.set(area, AvoidAreaStruct::pRadiationMarker, radiation_marker);
    e.set(area, AvoidAreaStruct::pRefObj, reference);
    set_targeted(e, reference.addr());
    if e.get(this, HighProcess::pListOfAvoidAreas).is_null() {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(8u32))
        )
        .into_ret()
        .u32();
        let list: Ptr = if block != 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x0096_a2d0,
                crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(block))
            )
            .into_ret()
            .ptr()
        } else {
            Ptr::NULL
        };
        e.set(this, HighProcess::pListOfAvoidAreas, list);
    }
    let list = e.get(this, HighProcess::pListOfAvoidAreas);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), area.addr());
        typed_call!(
            crate::forms::FAMILY,
            0x005a_e3d0,
            crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                e,
                crate::word_as(list),
                crate::word_as(slot)
            )
        );
    });
    if typed_call!(
        crate::ai::FAMILY,
        0x0090_4430,
        crate::ai::records::get_high_process_f_highest_radiation(e, crate::word_as(this))
    )
    .into_ret()
    .f32()
        <= 0.0
    {
        let mut delay = 0.0f32;
        if time_expire != f32::MAX
            && !typed_call!(
                crate::ai::FAMILY,
                0x008b_3bd0,
                crate::ai::actor_update::is_pathing(e, crate::word_as(actor))
            )
            .into_ret()
            .bool()
        {
            delay = time_expire;
        }
        typed_call!(
            crate::ai::FAMILY,
            0x0089_82c0,
            crate::ai::actor_p3::actor_initiate_avoid_package(
                e,
                crate::word_as(actor),
                crate::word_as(reference),
                crate::word_as(delay)
            )
        );
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x0090_42a0,
        high_process_add_avoid_pathing_area(
            Ptr<HighProcess>,
            Ptr,
            f32,
            f32,
            f32,
            f32,
            f32,
            f32,
            Ptr,
            Ptr,
        )
    )]
}
