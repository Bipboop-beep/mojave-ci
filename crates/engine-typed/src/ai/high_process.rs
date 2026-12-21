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

/// `HighProcess` constructor callees.
/// The base constructor (`MiddleHighProcess`, `00913fe0`), the list
/// constructor `BSSimpleList::BSSimpleList` (`0096a2d0`, returns its
/// object), `operator new(size)` (`00401000`) and `NiPoint3`'s default
/// constructor (`006815c0`).
const BASE_CONSTRUCTOR: u32 = 0x0091_3fe0;
/// `__ehvec_ctor(array, element size, count, constructor, destructor)`
/// (`00ec782f`, cdecl).
const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;
/// Element constructors and destructors the array constructors are given:
/// `BSSoundHandle` (`0041a250`, `00483710`), `NiPointer<AnimIdle>`
/// (`006694e0`, `0045cec0`) and `NiPointer<KFModel>` (`008d98c0`,
/// `0044b030`).
const SOUND_HANDLE_CONSTRUCTOR: u32 = 0x0041_a250;
const SOUND_HANDLE_DESTRUCTOR: u32 = 0x0048_3710;
const ANIM_IDLE_POINTER_CONSTRUCTOR: u32 = 0x0066_94e0;
const ANIM_IDLE_POINTER_DESTRUCTOR: u32 = 0x0045_cec0;
const KF_MODEL_POINTER_CONSTRUCTOR: u32 = 0x008d_98c0;
const KF_MODEL_POINTER_DESTRUCTOR: u32 = 0x0044_b030;
/// The `HighProcess` vtable.
const HIGH_PROCESS_VTABLE: u32 = 0x0108_7864;
/// Game settings the constructor draws its two random timers from (the
/// first and second argument of `GetRandomBetween` for `fIdleChatterTimer`;
/// the same for `fCheckToTalkTimer`), and the one the clear-talk-to-list
/// timer starts at.
const IDLE_CHATTER_FIRST: u32 = 0x011c_d008;
const IDLE_CHATTER_SECOND: u32 = 0x011c_d18c;
const CHECK_TO_TALK_FIRST: u32 = 0x011c_d328;
const CHECK_TO_TALK_SECOND: u32 = 0x011c_d038;
const CLEAR_TALK_TO_LIST: u32 = 0x011c_dcd8;
/// Globals the constructor copies: the three words of the default weapon
/// position (`NiPoint3`), the breath timer, the two head-track / take-back
/// timers (one `float`), and the running detection counter.
const DEFAULT_WEAPON_POSITION: u32 = 0x011f_426c;
const DEFAULT_BREATH_TIMER: u32 = 0x0101_7868;
const DEFAULT_HEAD_TRACK_TIMER: u32 = 0x0101_2054;
const DETECTION_COUNTER: u32 = 0x011e_01e0;

/// `HighProcess::fHeadTrackTargetTimer` and the arrays of head-tracking
/// targets: `TESObjectREFR*[6]` at +0x3f8 and `bool[6]` flags at +0x410.
const HEAD_TRACKING_TARGETS: u32 = 0x3f8;
const HEAD_TRACKING_TARGET_FLAGS: u32 = 0x410;
/// `fHeadTrackTargetTimer` (+0x418).
const HEAD_TRACK_TARGET_TIMER: u32 = 0x418;

// Typed from 008d7510
/// `HighProcess::HighProcess` (Xbox PDB): the constructor. Runs the
/// `MiddleHighProcess` constructor, installs the vtable, constructs the
/// embedded lists, arrays and `NiPointer`s, allocates the five detection
/// lists, draws two random timers from game settings and sets every field
/// to its starting value; the detection counter global is read, incremented,
/// and the process's own share is that value modulo 12. C++ exception
/// unwinding (the `try` states that destroy the sub-objects) is not
/// translated. Returns `this`.
pub fn high_process_high_process(e: &mut Engine, this: Ptr<HighProcess>) -> Ptr<HighProcess> {
    let base = this.addr();
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0091_3fe0,
        crate::ai::middle_high_process::fn_00913fe0(e, crate::word_as(this))
    );
    e.mem.set_u32(base, HIGH_PROCESS_VTABLE);
    // The four `StartCombatStates` lists: AggroList, GroupsToHelpList,
    // TargetToAddList, SpectatorList.
    for offset in [0x274u32, 0x27c, 0x284, 0x28c] {
        typed_call!(
            crate::ai::FAMILY,
            0x0096_a2d0,
            crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + offset))
        );
    }
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base + 0x300));
    e.call(
        VECTOR_CONSTRUCT,
        &args![
            base + 0x314,
            0x0cu32,
            2u32,
            SOUND_HANDLE_CONSTRUCTOR,
            SOUND_HANDLE_DESTRUCTOR
        ],
    );
    e.call(
        VECTOR_CONSTRUCT,
        &args![
            base + 0x354,
            4u32,
            2u32,
            ANIM_IDLE_POINTER_CONSTRUCTOR,
            ANIM_IDLE_POINTER_DESTRUCTOR
        ],
    );
    e.call(
        VECTOR_CONSTRUCT,
        &args![
            base + 0x35c,
            4u32,
            2u32,
            KF_MODEL_POINTER_CONSTRUCTOR,
            KF_MODEL_POINTER_DESTRUCTOR
        ],
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + 0x380),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + 0x38c))
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + 0x394))
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + 0x434),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + 0x45c),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + 0x460),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::pathing::FAMILY,
        0x006e_bf60,
        crate::pathing::path_holders::holder_new(
            e,
            crate::word_as(base + 0x464),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::pathing::FAMILY,
        0x006e_bf60,
        crate::pathing::path_holders::holder_new(
            e,
            crate::word_as(base + 0x468),
            crate::word_as(0u32)
        )
    );

    e.set(this, HighProcess::iHourPackageEvaluated, -1);
    e.set(this, HighProcess::pNode, Ptr::NULL);
    e.set(this, HighProcess::fDelayTimer, 0.0);
    e.set(this, HighProcess::fDistanceMoved, 0.0);
    e.set(this, HighProcess::fPackageEvalTimer, 0.0);
    e.set(this, HighProcess::fDetectionTimer, 0.0);
    e.set(this, HighProcess::fDetectListTimer, 0.0);
    e.set(this, HighProcess::iLastDetection, -1);
    e.set(this, HighProcess::plastDetected, Ptr::NULL);
    e.set(this, HighProcess::pBoneLOD, Ptr::NULL);
    e.set(this, HighProcess::iLastBoneLOD, 0xffff_fffe);
    e.set(this, HighProcess::sAnimAction, -1);
    e.set(this, HighProcess::pAnimSeq, Ptr::NULL);
    e.set(this, HighProcess::bAutomaticFireAtLeastOne, 0);
    e.set(this, HighProcess::pGreetActor, Ptr::NULL);
    e.set(this, HighProcess::bCheckDeadTalk, 0);
    e.set(this, HighProcess::bPlantedExplosive, 0);
    // `WeaponLastPos` (+0x300) is a copy of three words of a global.
    for word in 0..3 {
        let v = e.mem.u32(DEFAULT_WEAPON_POSITION + 4 * word);
        e.mem.set_u32(base + 0x300 + 4 * word, v);
    }
    e.set(this, HighProcess::fSoundDelay, 0.0);
    e.set(this, HighProcess::bGreetingFlag, 0);
    e.set(this, HighProcess::fGreetingTimer, 0.0);
    e.set(this, HighProcess::bHeadTrack, 1);
    e.set(this, HighProcess::bWeaponAlertDrawn, 0);
    e.set(this, HighProcess::pGreetTopic, Ptr::NULL);
    e.set(this, HighProcess::fIdleTimer, 1.0);
    e.set(this, HighProcess::bDialoguewithPlayer, 0);
    e.set(this, HighProcess::bContinuingPackageforPC, 0);
    e.set(this, HighProcess::fAwarePlayerTimer, 0.0);
    e.set(this, HighProcess::fDetectGreetTimer, 0.0);
    e.set(this, HighProcess::fEvaluateAcquireTimer, 0.0);
    e.set(this, HighProcess::fHoldAttackTimer, 0.0);
    e.set(this, HighProcess::fUseItemTimer, 0.0);
    e.set(this, HighProcess::sShotsFired, 0);
    e.set(this, HighProcess::sShotsToFire, -1);
    e.set(this, HighProcess::sBurstsFired, 0);
    // The five detection lists (8-byte lists allocated on the heap).
    for field in [
        HighProcess::pDetectedActorList,
        HighProcess::pLastSpokeToList,
        HighProcess::pThreadDetectList,
        HighProcess::pActorsWhoDetectMeList,
        HighProcess::pTempActorsWhoDetectMeList,
    ] {
        let list = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(8u32))
        )
        .into_ret()
        .ptr::<()>();
        let list = if list.is_null() {
            list
        } else {
            typed_call!(
                crate::ai::FAMILY,
                0x0096_a2d0,
                crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(list))
            )
            .into_ret()
            .ptr::<()>()
        };
        e.set(this, field, list);
    }
    let breath = e.global::<f32>(DEFAULT_BREATH_TIMER);
    e.set(this, HighProcess::fBreathTimer, breath);
    e.set(this, HighProcess::fTalkTimer, 0.0);
    e.set(this, HighProcess::fTurnTime, 0.0);
    e.set(this, HighProcess::fVoiceTimer, 0.0);
    e.set(this, HighProcess::cLastTurnDir, 0);
    e.set(this, HighProcess::eFadeState, 1);
    e.set(this, HighProcess::fFadeAlpha, 0.0);
    e.set(this, HighProcess::fMaxAlpha, 1.0);
    e.set(this, HighProcess::pTeleportFadeRef, Ptr::NULL);
    e.set(this, HighProcess::pMoveToFadeStruct, Ptr::NULL);
    e.set(this, HighProcess::bActivateAnim, 0);
    e.set(this, HighProcess::fScriptPackageEndTime, 0.0);
    // The two random timers: `GetRandomBetween(low setting, high setting)`.
    let timer = random_between_settings(e, IDLE_CHATTER_FIRST, IDLE_CHATTER_SECOND);
    e.set(this, HighProcess::fIdleChatterTimer, timer);
    let timer = random_between_settings(e, CHECK_TO_TALK_FIRST, CHECK_TO_TALK_SECOND);
    e.set(this, HighProcess::fCheckToTalkTimer, timer);
    e.set(this, HighProcess::fHealthBarAlphaValue, 0.0);
    e.set(this, HighProcess::fActorHealthPercentage, 1.0);
    e.set(this, HighProcess::fHealthBarEmittanceValue, 0.0);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + 0x380),
            crate::word_as(0u32)
        )
    );
    e.set(this, HighProcess::iNumberGuardsPersuing, 0);
    e.set(this, HighProcess::bStop, 0);
    e.set(this, HighProcess::fReEquipArmorTimer, 0.0);
    e.set(this, HighProcess::bUnequippedArmorToSwim, 0);
    e.set(this, HighProcess::iHasHealingSpell, 0xffff_ffff);
    e.set(this, HighProcess::iHasHealingPotion, 0xffff_ffff);
    e.set(this, HighProcess::pLeveledSpellList, Ptr::NULL);
    e.set(this, HighProcess::cLastTurn, 0);
    e.set(this, HighProcess::bCurrentlyReanimating, 0);
    for i in 0..6 {
        e.mem.set_u32(base + HEAD_TRACKING_TARGETS + 4 * i, 0);
        e.mem.set_u8(base + HEAD_TRACKING_TARGET_FLAGS + i, 0);
    }
    e.set(this, HighProcess::pLastTarget, Ptr::NULL);
    e.set(this, HighProcess::bForceRotate, 0);
    e.set(this, HighProcess::fDetectionModifer, 0.0);
    e.set(this, HighProcess::fDetectionModifierTimer, 0.0);
    e.set(this, HighProcess::bSayGoodByePlayer, 0);
    e.set(this, HighProcess::pLipSynicAnim, Ptr::NULL);
    e.set(this, HighProcess::bWaitingForLipFile, 0);
    e.set(this, HighProcess::pDialogTarget, Ptr::NULL);
    e.set(this, HighProcess::bSkippedUpdate, 0);
    e.set(this, HighProcess::bLipFileFailed, 0);
    e.set(this, HighProcess::pCurrentMuzzleFlash, Ptr::NULL);
    e.set(this, HighProcess::ePostAnimActon, 0);
    e.set(this, HighProcess::fRadiationTimer, 0.0);
    e.set(this, HighProcess::fCachedActorHeight, 0.0);
    e.set(this, HighProcess::fHighestRadiation, 0.0);
    e.set(this, HighProcess::pActorValueCache, Ptr::NULL);
    e.set(this, HighProcess::pIdleToPlay, Ptr::NULL);
    e.set(this, HighProcess::eSpecialIdleType, 2);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + 0x354),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + 0x358),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_b070,
        crate::cell_refs::operations::modelloader_initialize(
            e,
            crate::word_as(base + 0x35c),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_b070,
        crate::cell_refs::operations::modelloader_initialize(
            e,
            crate::word_as(base + 0x360),
            crate::word_as(0u32)
        )
    );
    let head_track = e.global::<f32>(DEFAULT_HEAD_TRACK_TIMER);
    e.mem.set_f32(base + HEAD_TRACK_TARGET_TIMER, head_track);
    e.set(this, HighProcess::pDialogTarget, Ptr::NULL);
    e.set(this, HighProcess::bEvaluateDetection, 0);
    e.set(this, HighProcess::bProcessGreetSayTo, 0);
    e.set(this, HighProcess::bLipQuequed, 0);
    e.set(this, HighProcess::fLightLevel, 0.0);
    e.set(this, HighProcess::fLightLevelTimer, 0.0);
    e.set(this, HighProcess::bNeedTalkPlayer, 0);
    e.set(this, HighProcess::fTakeBackTimer, head_track);
    // The detection counter: this process takes the current value and the
    // global advances; the share is the value modulo 12.
    let counter = e.global::<u32>(DETECTION_COUNTER);
    e.set(this, HighProcess::iDetectionCounter, counter);
    e.set_global(DETECTION_COUNTER, counter.wrapping_add(1));
    e.set(this, HighProcess::iDetectionCounter, counter % 12);
    e.set(this, HighProcess::pActorsGeneratedDetectionEvent, Ptr::NULL);
    e.set(this, HighProcess::bHiding, 0);
    e.set(this, HighProcess::pListOfAvoidAreas, Ptr::NULL);
    e.set(this, HighProcess::fAvoidWaitTimer, 0.0);
    e.set(this, HighProcess::bFinishingCombatPackage, 0);
    typed_call!(
        crate::forms::FAMILY,
        0x0061_cc40,
        crate::forms::records::set_tes_response_p_next(
            e,
            crate::word_as(this),
            crate::word_as(0u32)
        )
    );
    e.set(this, HighProcess::bIsDoingSayTo, 0);
    e.set(this, HighProcess::pSubtitleVoice, Ptr::NULL);
    e.set(this, HighProcess::pPathLookAtTarget, Ptr::NULL);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + 0x434),
            crate::word_as(0u32)
        )
    );
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(CLEAR_TALK_TO_LIST))
    )
    .into_ret()
    .u32();
    let clear_talk_to = e.mem.f32(setting);
    e.set(this, HighProcess::fClearTalkToListTimer, clear_talk_to);
    e.set(this, HighProcess::m_pSayToDialogueTopic, Ptr::NULL);
    this
}

/// `GetRandomBetween(*first, *second)` of two game settings, as the
/// constructor calls it: the second setting is read first, then the first,
/// then the call.
fn random_between_settings(e: &mut Engine, first: u32, second: u32) -> f32 {
    let second_pointer = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(second))
    )
    .into_ret()
    .u32();
    let second_value = e.mem.f32(second_pointer);
    let first_pointer = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(first))
    )
    .into_ret()
    .u32();
    let first_value = e.mem.f32(first_pointer);
    typed_call!(
        crate::forms::FAMILY,
        0x0064_65f0,
        crate::forms::impact_records::combat_formulas_get_random_between(
            e,
            crate::word_as(first_value),
            crate::word_as(second_value)
        )
    )
    .into_ret()
    .f32()
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x008d_7510,
        high_process_high_process(Ptr<HighProcess>) -> Ptr<HighProcess>
    )]
}
