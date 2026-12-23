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

// Typed from 00903180
/// `HighProcess::AddPostAnimationAction`: adds to the actions run once the animation ends.
pub fn high_process_add_post_animation_action(
    e: &mut Engine,
    this: Ptr<HighProcess>,
    actions: u32,
) {
    let current = e.get(this, HighProcess::ePostAnimActon);
    e.set(this, HighProcess::ePostAnimActon, current | actions);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x0090_3180,
        high_process_add_post_animation_action(Ptr<HighProcess>, u32)
    )]
}
