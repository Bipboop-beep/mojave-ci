use engine_core::prelude::*;
use engine_core::x87::x87_step;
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

/// The global holding the `PlayerCharacter` pointer.
const PLAYER_POINTER: u32 = 0x011d_ea3c;
/// The frame-time timer object whose `0084d030` returns the elapsed time.
const FRAME_TIMER: u32 = 0x011f_6394;

// Virtual slots of `HighProcess` (Xbox PDB names).
const SLOT_SET_EXTRA_HEAD_TRACK: u32 = 0x628;
const SLOT_GET_PACKAGE_THAT_IS_RUNNING: u32 = 0x27c;
const SLOT_GET_RUN_ONCE_PACKAGE: u32 = 0x20c;
const SLOT_GET_CURRENT_PACKAGE: u32 = 0x22c;
const SLOT_ADD_TO_PROCEDURE_INDEX_RUNNING: u32 = 0x288;
const SLOT_END_MOVE_MESSAGE: u32 = 0x294;
const SLOT_GET_TARGET: u32 = 0x128;
const SLOT_SETUP_SPECIAL_IDLE: u32 = 0x44;
const SLOT_SET_END_IDLES_PLAYED: u32 = 0x590;
const SLOT_ADD_POST_ANIMATION_ACTION: u32 = 0x614;
const SLOT_FINISH_SETUP_SPECIAL_IDLE: u32 = 0x70c;
const SLOT_SET_FORCE_ROTATE: u32 = 0x684;
const SLOT_SET_GREETING_FLAG: u32 = 0x310;
const SLOT_SET_LAST_GREETED: u32 = 0x488;
const SLOT_SET_DOING_SAY_TO: u32 = 0x88;
/// Returns the actor's `Animation` (a null result: no animation yet).
const ACTOR_SLOT_ANIMATION: u32 = 0x1e4;
/// Returns a small state number; the idle and package code accept 0, 4 and 9.
const ACTOR_SLOT_STATE: u32 = 0x214;
const ACTOR_SLOT_IS_ACTOR: u32 = 0x100;
const ACTOR_SLOT_IS_MOBILE_OBJECT: u32 = 0xfc;
const ACTOR_SLOT_POSITION: u32 = 0x1f4;
const ACTOR_SLOT_PAUSED_A: u32 = 0x230;
const ACTOR_SLOT_PAUSED_B: u32 = 0x234;

/// `Actor` state accepted by the idle and package code: the value of
/// [`ACTOR_SLOT_STATE`] is 0, 4 or 9.
fn actor_state(e: &mut Engine, actor: u32) -> u32 {
    e.vcall(actor, ACTOR_SLOT_STATE, &args![]).u32()
}

fn player_pointer(e: &Engine) -> u32 {
    e.global::<u32>(PLAYER_POINTER)
}

// Typed from 008daa20
/// `HighProcess::CalculateMoveMode` (Xbox PDB): returns the move mode word
/// for `actor`. 0 when `00437bf0` or `00437bd0` hold; 0x201 when the actor's
/// forced-run byte `+0x124` is set (`008d8220`), the running package passes `0067a480`
/// or `00493bb0` holds; otherwise 0x201 when `run_flag`, 0x101 when
/// `walk_flag`, else it compares the three distances: with bit 0x200 of the
/// actor's move mode set, 0x101 only if `walk_limit > distance`, else 0x201;
/// without it 0x201 only if `distance > run_limit`, else 0x101 (unordered
/// values give 0x201 and 0x101 respectively, as the x87 flags do).
#[allow(clippy::too_many_arguments)]
pub fn high_process_calculate_move_mode(
    e: &mut Engine,
    this: Ptr<HighProcess>,
    actor: Ptr,
    distance: f32,
    walk_limit: f32,
    run_limit: f32,
    run_flag: u8,
    walk_flag: u8,
) -> u32 {
    typed_call!(
        crate::ai::FAMILY,
        0x0088_46e0,
        crate::ai::actor_frame::mover_flags(e, crate::word_as(actor))
    );
    let package = e
        .vcall(this.addr(), SLOT_GET_PACKAGE_THAT_IS_RUNNING, &args![])
        .u32();
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_7bf0,
        crate::cell_refs::methods::extradataobjects_test_reference_kind_2(e, crate::word_as(actor))
    )
    .into_ret()
    .bool()
        || typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_7bd0,
            crate::cell_refs::methods::extradataobjects_test_reference_kind(
                e,
                crate::word_as(actor)
            )
        )
        .into_ret()
        .bool()
    {
        return 0;
    }
    // 008daa6f: JIP's G62 (a fix) replaces the three run tests: the seam answers the move mode
    // to return, or 0 to go on (words: the actor, the running package). One load while JIP is
    // not installed.
    let jip = if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        e.site(0x008d_aa6f, &[actor.addr(), package])
    } else {
        None
    };
    match jip {
        Some(0) => {}
        Some(mode) => return mode,
        None => {
            if typed_call!(
                crate::ai::FAMILY,
                0x008d_8220,
                crate::ai::fields::middle_high_process_is_current_weapon_grenade(
                    e,
                    crate::word_as(actor)
                )
            )
            .into_ret()
            .bool()
                || (package != 0
                    && typed_call!(
                        crate::forms::FAMILY,
                        0x0067_a480,
                        crate::forms::package_flags::pack_flag_2000(e, crate::word_as(package))
                    )
                    .into_ret()
                    .bool())
                || typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0049_3bb0,
                    crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))
                )
                .into_ret()
                .bool()
            {
                return 0x201;
            }
        }
    }
    if run_flag != 0 {
        return 0x201;
    }
    if walk_flag != 0 {
        return 0x101;
    }
    let mode = typed_call!(
        crate::ai::FAMILY,
        0x0088_46e0,
        crate::ai::actor_frame::mover_flags(e, crate::word_as(actor))
    )
    .into_ret()
    .u32();
    if mode & 0x200 != 0 {
        if walk_limit > distance {
            0x101
        } else {
            0x201
        }
    } else if run_limit < distance {
        0x201
    } else {
        0x101
    }
}

// Typed from 008dab40
/// `HighProcess::SetupSpecialIdle` (Xbox PDB): starts the special idle `idle`
/// (or picks one) on `actor`; true when one was started. The actor must be an
/// actor with an animation, in state 0, 4 or 9, not paused, without a package
/// flagged in bit 24 (`fn_008dade0`); when no idle is given, or `check_conditions`
/// is set and the idle's conditions (`00436aa0` + `00680c30`, evaluated for
/// the actor and the process' target) fail or the actor may not use it
/// (`008b2010`), one is chosen by the idle manager (`00600950`) when the
/// animation allows it and the actor has no anim action or `play_type` is 2.
/// It needs the animation to be done playing (`004985f0`), an idle given,
/// the actor to be the player or `start_anyway`. The idle goes to
/// `pIdleToPlay` with `play_type`; the player's is played at once with
/// `finish_now` (virtual `+0x70c`), any other actor queues the
/// post-animation action 0x10 (virtual `+0x614`).
#[allow(clippy::too_many_arguments)]
pub fn high_process_setup_special_idle(
    e: &mut Engine,
    this: Ptr<HighProcess>,
    actor: Ptr,
    idle: Ptr,
    play_type: i32,
    finish_now: u8,
    start_anyway: u8,
    check_conditions: u8,
) -> bool {
    let process = this.addr();
    let a = actor.addr();
    let mut idle = idle.addr();
    let mut target = 0u32;
    let animation = e.vcall(a, ACTOR_SLOT_ANIMATION, &args![]).u32();
    if e.vcall(a, ACTOR_SLOT_IS_ACTOR, &args![]).bool() {
        target = a;
    }
    if target == 0 || animation == 0 {
        return false;
    }
    if target == player_pointer(e)
        && typed_call!(
            leaf::FAMILY,
            0x0044_ddc0,
            leaf::word_at_8(e, 0x011f_2250u32)
        )
        .into_ret()
        .i32()
            == 4
    {
        return false;
    }
    let state = actor_state(e, target);
    if state != 0 && state != 4 && state != 9 {
        return false;
    }
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_7bf0,
        crate::cell_refs::methods::extradataobjects_test_reference_kind_2(
            e,
            crate::word_as(target)
        )
    )
    .into_ret()
    .bool()
        && idle == 0
    {
        return false;
    }
    if e.vcall(target, ACTOR_SLOT_PAUSED_B, &args![]).bool()
        || e.vcall(target, ACTOR_SLOT_PAUSED_A, &args![]).bool()
    {
        return false;
    }
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x0093_44a0,
        crate::ai_queries::queries::current_package(e, crate::word_as(target))
    )
    .into_ret()
    .u32()
        != 0
    {
        let package = typed_call!(
            crate::ai_queries::FAMILY,
            0x0093_44a0,
            crate::ai_queries::queries::current_package(e, crate::word_as(target))
        )
        .into_ret()
        .u32();
        if typed_call!(
            crate::ai::FAMILY,
            0x008d_ade0,
            crate::ai::fields::highprocess_test_bit_24_at_1c(
                e,
                crate::word_as(Ptr::<()>::new(package))
            )
        )
        .into_ret()
        .bool()
        {
            return false;
        }
    }
    let done_playing = typed_call!(
        crate::animation::FAMILY,
        0x0049_85f0,
        crate::animation::special::special_idle_done_playing(e, crate::word_as(animation))
    )
    .into_ret()
    .bool();
    if !(done_playing || idle != 0 || player_pointer(e) == target || start_anyway != 0) {
        return false;
    }
    if check_conditions != 0
        && idle != 0
        && typed_call!(
            crate::dispatch::FAMILY,
            0x0043_6aa0,
            crate::dispatch::refs::position(e, crate::word_as(idle))
        )
        .addr()
            != 0
    {
        let subject = e.vcall(process, SLOT_GET_TARGET, &args![]).u32();
        let conditions = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_6aa0,
            crate::dispatch::refs::position(e, crate::word_as(idle))
        )
        .addr();
        if !typed_call!(
            crate::scripts::FAMILY,
            0x0068_0c30,
            crate::scripts::condition::condition_is_true(
                e,
                crate::word_as(conditions),
                crate::word_as(target),
                crate::word_as(subject)
            )
        )
        .into_ret()
        .bool()
        {
            idle = 0;
        }
    }
    if idle != 0
        && !typed_call!(
            crate::ai::FAMILY,
            0x008b_2010,
            crate::ai::actor_update::can_use_idle(e, crate::word_as(target), crate::word_as(idle))
        )
        .into_ret()
        .bool()
    {
        idle = 0;
    }
    if idle == 0
        && !typed_call!(
            crate::animation::FAMILY,
            0x0049_8f80,
            crate::animation::special::special_idle_working_ov3(e, crate::word_as(animation))
        )
        .into_ret()
        .bool()
        && (typed_call!(
            crate::ai::FAMILY,
            0x008a_7570,
            crate::ai::actor_steps::anim_action(e, crate::word_as(target))
        )
        .into_ret()
        .i32()
            == -1
            || play_type == 2)
    {
        let subject = e.vcall(process, SLOT_GET_TARGET, &args![]).u32();
        let manager = e.global::<u32>(0x011c_b6a0);
        idle = typed_call!(
            crate::forms::FAMILY,
            0x0060_0950,
            crate::forms::idle_manager::idle_to_play(
                e,
                crate::word_as(manager),
                crate::word_as(actor),
                crate::word_as(subject)
            )
        )
        .into_ret()
        .u32();
    }
    if idle == 0
        || typed_call!(
            crate::animation::FAMILY,
            0x0049_8d30,
            crate::animation::special::special_idle_working(
                e,
                crate::word_as(animation),
                crate::word_as(idle)
            )
        )
        .into_ret()
        .bool()
    {
        return false;
    }
    e.set(this, HighProcess::pIdleToPlay, Ptr::<()>::new(idle));
    e.set(this, HighProcess::eSpecialIdleType, play_type as u32);
    e.vcall(process, SLOT_SET_END_IDLES_PLAYED, &args![0u32]);
    if target == player_pointer(e) {
        if finish_now != 0 {
            let player = player_pointer(e);
            e.vcall(process, SLOT_FINISH_SETUP_SPECIAL_IDLE, &args![player]);
        }
        e.set(this, HighProcess::pIdleToPlay, Ptr::NULL);
    } else {
        e.vcall(process, SLOT_ADD_POST_ANIMATION_ACTION, &args![0x10u32]);
    }
    true
}
/// `Actor` virtual `+0x284` (meaning unconfirmed): says a dialogue response;
/// takes twelve words and returns the delay in `ST0`.
const ACTOR_SLOT_SAY: u32 = 0x284;
const SLOT_CLEAR_ACTION_HEAD_TRACK: u32 = 0x644;

/// The values `ProcessGreet` shares between its blocks.
struct Greet {
    /// The process (`this`).
    process: u32,
    /// The actor the process belongs to (first argument).
    actor: u32,
    /// The topic (second argument; the continued greeting replaces it).
    topic: u32,
    /// Fifth argument: stored in `bStop`.
    stop: u8,
    /// Sixth argument: with a greeting topic held, keep it instead of
    /// creating a new dialogue item (only honoured when no lip data waits).
    reuse_held_topic: u8,
    /// Seventh argument: this is a say-to greeting.
    say_to: u8,
    /// Starts 1; 0 when the current package is a script
    /// package (`005f36f0`) or the run-once package is of type 0x1a.
    can_greet: u8,
    /// `00493bb0` of the actor.
    creature_like: bool,
    /// The dialog target (`004fd380`, else `pDialogTarget`).
    dialog: u32,
}

/// Greet timer at `011cd450` in the game settings.
const GREET_TIMER_SETTING: u32 = 0x011c_d450;
/// Sound completion callbacks `ProcessGreet` gives the sound handle.
const SOUND_CALLBACK_SAY_TO: u32 = 0x0093_6a20;
const SOUND_CALLBACK_PLAIN: u32 = 0x0093_5cc0;

/// Copies the greet timer setting (`011cd450`) into `fGreetingTimer`
/// (+0x330).
fn greet_reset_greeting_timer(e: &mut Engine, process: u32) {
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(GREET_TIMER_SETTING))
    )
    .into_ret()
    .u32();
    let value = e.mem.f32(setting);
    e.mem.set_f32(process + 0x330, value);
}

/// The last greeted actor of the dialog target's process becomes `actor`
/// (virtual `+0x488`) when the target is not an `00440da0` one.
fn greet_notify_dialog_target(e: &mut Engine, g: &Greet) {
    if g.dialog != 0 && !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, g.dialog)) {
        let target_process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, g.dialog));
        e.vcall(target_process, SLOT_SET_LAST_GREETED, &args![g.actor]);
    }
}

/// Starts the special idles for the greeting's response `response`: the
/// actor's (type word `009611e0`) and the dialog target's (`00441110`).
fn greet_play_idles(e: &mut Engine, g: &Greet, response: u32) {
    let animation = e.vcall(g.actor, ACTOR_SLOT_ANIMATION, &args![]).u32();
    if animation != 0 {
        let idle = typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(response))
        )
        .into_ret()
        .u32();
        if idle != 0 {
            e.vcall(
                g.process,
                SLOT_SETUP_SPECIAL_IDLE,
                &args![g.actor, idle, 3u32, 0u32, 1u32, 1u32],
            );
        }
    }
    if g.dialog != 0
        && g.dialog != g.actor
        && (e
            .vcall(g.dialog, ACTOR_SLOT_IS_MOBILE_OBJECT, &args![])
            .bool()
            || e.vcall(g.dialog, ACTOR_SLOT_IS_ACTOR, &args![]).bool())
    {
        let idle = typed_call!(
            crate::pathing::FAMILY,
            0x0044_1110,
            crate::pathing::location::world_space(e, crate::word_as(response))
        )
        .into_ret()
        .u32();
        if idle != 0 {
            let target_process =
                typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, g.dialog));
            e.vcall(
                target_process,
                SLOT_SETUP_SPECIAL_IDLE,
                &args![g.dialog, idle, 3u32, 0u32, 1u32, 1u32],
            );
        }
    }
}

/// Starts the voice file of the response (`00933150` into a temporary sound
/// handle that is assigned to the process' handle at +0x314, `00418900`).
fn greet_start_voice(e: &mut Engine, g: &Greet, response: u32) {
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, response));
    let name = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
    e.with_stack(0x10, |e, handle| {
        let started = typed_call!(
            crate::ai::FAMILY,
            0x0093_3150,
            crate::ai::mobile_object::play_sound_id(
                e,
                crate::word_as(g.actor),
                crate::word_as(handle),
                crate::word_as(name),
                crate::word_as(0u32),
                crate::word_as(0x4000_0102u32),
                crate::word_as(1u32)
            )
        )
        .addr();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8900,
            crate::extra_data::access::sound_handle_copy(
                e,
                crate::word_as(g.process + 0x314),
                crate::word_as(started)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );
    });
}

/// Sets the completion callback of the process' sound handle (`+0x314`) to
/// `callback` with the actor's name word (`0084e3a0`).
fn greet_set_sound_callback(e: &mut Engine, g: &Greet, callback: u32) {
    let name = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, g.actor));
    typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8e60,
        crate::bs_audio::handle::set_completion_callback(
            e,
            crate::word_as(g.process + 0x314),
            crate::word_as(callback),
            crate::word_as(name)
        )
    );
}

/// The calls the first greeting, the next response and the running greeting
/// make to say the response: the actor's virtual `+0x284` with thirteen words;
/// returns the delay it gives (an `f32`). `word_11` is the eleventh word: 1 for
/// the first greeting and the next response (`008dc3bc` / `008dd383` push 1),
/// 0 for the running greeting (`008dca31` pushes 0).
fn greet_speak(e: &mut Engine, g: &Greet, response: u32, word_11: u32) -> f32 {
    let idle = typed_call!(
        crate::pathing::FAMILY,
        0x0044_1110,
        crate::pathing::location::world_space(e, crate::word_as(response))
    )
    .into_ret()
    .u32();
    let kind = typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(response))
    )
    .into_ret()
    .u32();
    let node = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, response));
    let magic = typed_call!(
        crate::magic::FAMILY,
        0x0040_48e0,
        crate::magic::methods::effectitem_query_offset(e, crate::word_as(node))
    )
    .into_ret()
    .u32();
    let name = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, response));
    let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, response));
    // 008dc409 / 008dca7e / 008dd3d0: `00460140` takes no stack word (plain RET);
    // the pushed process + 0x314 is the second word of the actor's +0x284
    // (`008a20d0`, RET 0x34).
    let holder = typed_call!(
        crate::dispatch::FAMILY,
        0x0046_0140,
        crate::dispatch::refs::at_10(e, crate::word_as(response))
    )
    .addr();
    let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
    e.vcall(
        g.actor,
        ACTOR_SLOT_SAY,
        &args![
            held,
            g.process + 0x314,
            count,
            name,
            magic,
            kind,
            idle,
            g.dialog,
            1u32,
            0u32,
            // 008dc3bc / 008dd383 push 1 here, 008dca31 pushes 0.
            word_11,
            1u32,
            g.can_greet as u32
        ],
    )
    .f32()
}

/// `00543c30` of the response and `008a5cf0` of the actor with it.
fn greet_mark_response(e: &mut Engine, g: &Greet, response: u32) {
    let flag = typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_3c30,
        crate::cell_refs::records::get_tes_object_cell_c_cell_flags(e, crate::word_as(response))
    )
    .into_ret()
    .u8();
    typed_call!(
        crate::ai::FAMILY,
        0x008a_5cf0,
        crate::ai::actor_alert::set_use_emotion(
            e,
            crate::word_as(g.actor),
            crate::word_as(flag as u32)
        )
    );
}

/// The block that tells the engine nobody answers: with a say-to greeting the
/// action flag is set (`005ac750`), a current package of type 0xf that
/// `00672710` accepts is completed (virtual `+0x118`, then index +3), the
/// greeting timer is reset and the greeting flag is cleared.
fn greet_no_response(e: &mut Engine, g: &Greet) {
    let t = g.process;
    if g.say_to != 0 {
        let extra = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(g.actor)
            )
        )
        .into_ret()
        .u32();
        e.call(0x005a_c750, &args![g.topic, extra, 0x40000u32]);
    }
    let package = e.vcall(t, SLOT_GET_CURRENT_PACKAGE, &args![]).u32();
    if package != 0
        && typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(package))
        )
        .into_ret()
        .u32()
            == 0xf
        && typed_call!(
            crate::forms::FAMILY,
            0x0067_2710,
            crate::forms::package::dialogue_say_to(e, crate::word_as(package))
        )
        .into_ret()
        .bool()
    {
        e.vcall(t, 0x118, &args![1u32]);
        e.vcall(
            t,
            SLOT_ADD_TO_PROCEDURE_INDEX_RUNNING,
            &args![g.actor, 3u32],
        );
    }
    greet_reset_greeting_timer(e, t);
    e.vcall(t, SLOT_SET_GREETING_FLAG, &args![0u32]);
}

/// The end of the new-topic branches: the greeting timer is reset from the
/// settings, the dialog target becomes the action head-track target and, when
/// the actor's state is 0 and `008a40e0` accepts the target, the process is
/// told to force-rotate.
fn greet_tail(e: &mut Engine, g: &Greet) {
    let t = g.process;
    if g.dialog != 0 {
        greet_reset_greeting_timer(e, t);
    }
    e.vcall(t, SLOT_SET_EXTRA_HEAD_TRACK, &args![g.dialog]);
    if actor_state(e, g.actor) == 0
        && g.dialog != 0
        && typed_call!(
            crate::ai::FAMILY,
            0x008a_40e0,
            crate::ai::actor_p3::fn_008a40e0(e, crate::word_as(g.actor), crate::word_as(g.dialog))
        )
        .into_ret()
        .bool()
    {
        e.vcall(t, SLOT_SET_FORCE_ROTATE, &args![1u32]);
    }
}

/// The first-greeting and continued-greeting response code (`008dc0d4..` and
/// `008dd0dc..`): `response` is the current response. Starts the idles and
/// the voice when the response has a form (`007af430`) and the actor
/// has a voice file waiting (`+0x7f`), says it, and releases the say-to topic
/// data. `counter_mark` selects the continued greeting's mark word
/// (`008dd860` of the actor, plus 1) instead of the plain 1.
fn greet_respond(e: &mut Engine, g: &Greet, response: u32, counter_mark: bool) {
    let t = g.process;
    let a = g.actor;
    // Actor::bSoundFileDone (Xbox PDB +0x8f) +0x7f
    let mut waiting = true;
    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, response)) != 0
        && e.mem.u8(a + 0x7f) != 0
    {
        greet_play_idles(e, g, response);
        greet_start_voice(e, g, response);
        if g.say_to != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_ad20,
                crate::cell_refs::components::tesobjectrefr_set_say_to_topic(
                    e,
                    crate::word_as(g.actor),
                    crate::word_as(g.topic)
                )
            );
            let current = e.mem.u32(t + 0x3e4);
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, current));
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_ace0,
                crate::cell_refs::components::tesobjectrefr_set_say_to_topic_info(
                    e,
                    crate::word_as(g.actor),
                    crate::word_as(id)
                )
            );
            let mark = if counter_mark {
                typed_call!(
                    crate::ai::FAMILY,
                    0x008d_d860,
                    crate::ai::lifecycle::query_plus_44(e, crate::word_as(g.actor))
                )
                .into_ret()
                .u32()
                .wrapping_add(1)
            } else {
                1
            };
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_ad60,
                crate::cell_refs::components::tesobjectrefr_invoke_extra_set_say_to_other(
                    e,
                    crate::word_as(g.actor),
                    crate::word_as(mark)
                )
            );
            greet_set_sound_callback(e, g, SOUND_CALLBACK_SAY_TO);
            e.mem.set_u8(t + 0x29d, 0);
        } else {
            greet_set_sound_callback(e, g, SOUND_CALLBACK_PLAIN);
        }
        e.mem.set_u8(a + 0x7f, 0);
        waiting = false;
    }
    if e.mem.u8(t + 0x3a0) != 0 && !g.creature_like {
        e.vcall(t, SLOT_END_MOVE_MESSAGE, &args![g.actor]);
    }
    if waiting && e.mem.u8(a + 0x7f) != 0 {
        greet_mark_response(e, g, response);
        // 008dc3bc / 008dd383: the eleventh word is 1.
        let delay = greet_speak(e, g, response, 1);
        e.mem.set_f32(t + 0x310, delay);
        e.mem.set_u8(t + 0x32c, 1);
        if e.mem.u8(t + 0x29d) != 0 && e.mem.u8(t + 0x3d0) == 0 {
            greet_set_sound_callback(e, g, SOUND_CALLBACK_SAY_TO);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_ad20,
                crate::cell_refs::components::tesobjectrefr_set_say_to_topic(
                    e,
                    crate::word_as(g.actor),
                    crate::word_as(g.topic)
                )
            );
            let current = e.mem.u32(t + 0x3e4);
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, current));
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_ace0,
                crate::cell_refs::components::tesobjectrefr_set_say_to_topic_info(
                    e,
                    crate::word_as(g.actor),
                    crate::word_as(id)
                )
            );
            let mark = if counter_mark {
                typed_call!(
                    crate::ai::FAMILY,
                    0x008d_d860,
                    crate::ai::lifecycle::query_plus_44(e, crate::word_as(g.actor))
                )
                .into_ret()
                .u32()
                .wrapping_add(1)
            } else {
                1
            };
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_ad60,
                crate::cell_refs::components::tesobjectrefr_invoke_extra_set_say_to_other(
                    e,
                    crate::word_as(g.actor),
                    crate::word_as(mark)
                )
            );
            e.mem.set_u8(t + 0x29d, 0);
            e.mem.set_u8(a + 0x80, 0);
        }
    }
    let held = e.mem.u32(t + 0x368);
    if held != 0 && e.mem.u8(t + 0x3d0) == 0 {
        typed_call!(
            crate::interface::FAMILY,
            0x0083_c850,
            crate::interface::dialogue_item::dialogue_item_run_result(
                e,
                crate::word_as(held),
                crate::word_as(0u32)
            )
        );
    }
}

/// Ends the movement of the actor (`0087faa0`) when the running package's
/// current procedure maps to 1 in the procedure table (`011a3ff0`).
fn greet_end_movement_if_needed(e: &mut Engine, g: &Greet, package: u32) {
    if !g.creature_like && package != 0 {
        let kind = typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(package))
        )
        .into_ret()
        .u32();
        let procedure = e.vcall(g.process, 0x280, &args![]).u32();
        let table = e.mem.u32(0x011a_3ff0 + kind.wrapping_mul(4));
        if e.mem.u32(table.wrapping_add(procedure.wrapping_mul(4))) == 1 {
            typed_call!(
                crate::ai::FAMILY,
                0x0087_faa0,
                crate::ai::actor_core_values::end_movement(e, crate::word_as(g.actor))
            );
        }
    }
}

/// The keep-the-running-greeting branch of `ProcessGreet` (`008dc642..`): a
/// greeting topic is held (`pGreetTopic`) and either the caller keeps it
/// running or a voice file waits. Returns through `done` the "greeting is
/// finished" flag.
fn greet_continue_running(e: &mut Engine, g: &Greet, done: &mut bool) {
    let t = g.process;
    let a = g.actor;
    typed_call!(
        crate::ai::FAMILY,
        0x0093_4250,
        crate::ai::mobile_object_dialogue::stop_current_dialogue(e, crate::word_as(g.actor))
    );
    if g.reuse_held_topic == 0 {
        if e.mem.u32(t + 0x368) != 0 {
            let held = e.mem.u32(t + 0x368);
            if held != 0 {
                typed_call!(
                    crate::scripts::FAMILY,
                    0x005c_90d0,
                    crate::scripts::dialogue::dialogue_item_scalar_deleting_destructor(
                        e,
                        crate::word_as(held),
                        crate::word_as(1u32)
                    )
                );
            }
            e.mem.set_u32(t + 0x368, 0);
            e.mem.set_u32(t + 0x454, 0);
        }
        let item = typed_call!(
            crate::forms::FAMILY,
            0x0061_b320,
            crate::forms::record_values::tes_topic_create_dialogue_item(
                e,
                crate::word_as(g.topic),
                crate::word_as(g.actor),
                crate::word_as(g.dialog),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .u32();
        e.mem.set_u32(t + 0x3e4, item);
        if e.mem.u32(t + 0x3e4) != 0 {
            let item = e.mem.u32(t + 0x3e4);
            typed_call!(
                crate::interface::FAMILY,
                0x0083_c7b0,
                crate::interface::dialogue_item::dialogue_item_first_response(
                    e,
                    crate::word_as(item)
                )
            );
            e.mem.set_u32(t + 0x368, item);
            e.mem.set_u32(t + 0x454, item);
        } else {
            greet_no_response(e, g);
        }
    } else {
        let held = e.mem.u32(t + 0x368);
        e.mem.set_u32(t + 0x3e4, held);
    }
    if e.mem.u32(t + 0x368) != 0 {
        let held = e.mem.u32(t + 0x368);
        typed_call!(
            crate::interface::FAMILY,
            0x0083_c850,
            crate::interface::dialogue_item::dialogue_item_run_result(
                e,
                crate::word_as(held),
                crate::word_as(0u32)
            )
        );
    }
    if e.mem.u32(t + 0x3e4) == 0 {
        if g.say_to != 0 {
            let extra = typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(g.actor)
                )
            )
            .into_ret()
            .u32();
            e.call(0x005a_c750, &args![g.topic, extra, 0x40000u32]);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_ad20,
                crate::cell_refs::components::tesobjectrefr_set_say_to_topic(
                    e,
                    crate::word_as(g.actor),
                    crate::word_as(0u32)
                )
            );
            let extra = typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(g.actor)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_edb0,
                crate::extra_data::more_setters::remove_say_to(e, crate::word_as(extra))
            );
            e.vcall(t, SLOT_SET_DOING_SAY_TO, &args![0u32]);
        }
        return;
    }
    greet_notify_dialog_target(e, g);
    let item = e.mem.u32(t + 0x3e4);
    let response = typed_call!(
        crate::interface::FAMILY,
        0x0083_c820,
        crate::interface::dialogue_item::dialogue_item_get_current_response(
            e,
            crate::word_as(item)
        )
    )
    .into_ret()
    .u32();
    if response == 0 {
        return;
    }
    let mut waiting = true;
    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, response)) != 0
        && e.mem.u8(a + 0x7f) != 0
    {
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, response));
        let name = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
        e.with_stack(0x10, |e, handle| {
            typed_call!(
                crate::ai::FAMILY,
                0x0093_3150,
                crate::ai::mobile_object::play_sound_id(
                    e,
                    crate::word_as(g.actor),
                    crate::word_as(handle),
                    crate::word_as(name),
                    crate::word_as(0u32),
                    crate::word_as(0x4000_0102u32),
                    crate::word_as(1u32)
                )
            );
            // BSAudioManager::QInstance (Xbox PDB); the result is unused.
            e.call(0x00ad_9060, &args![]);
            if g.say_to != 0 {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_ad20,
                    crate::cell_refs::components::tesobjectrefr_set_say_to_topic(
                        e,
                        crate::word_as(g.actor),
                        crate::word_as(g.topic)
                    )
                );
                let current = e.mem.u32(t + 0x3e4);
                let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, current));
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_ace0,
                    crate::cell_refs::components::tesobjectrefr_set_say_to_topic_info(
                        e,
                        crate::word_as(g.actor),
                        crate::word_as(id)
                    )
                );
                let mark = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, response));
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_ad60,
                    crate::cell_refs::components::tesobjectrefr_invoke_extra_set_say_to_other(
                        e,
                        crate::word_as(g.actor),
                        crate::word_as(mark)
                    )
                );
                greet_set_sound_callback(e, g, SOUND_CALLBACK_SAY_TO);
                e.mem.set_u8(t + 0x29d, 0);
            } else {
                greet_set_sound_callback(e, g, SOUND_CALLBACK_PLAIN);
            }
            e.mem.set_u8(a + 0x7f, 0);
            waiting = false;
            let extra = typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(g.actor)
                )
            )
            .into_ret()
            .u32();
            e.call(0x005a_c750, &args![g.topic, extra, 0x40000u32]);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_ad20,
                crate::cell_refs::components::tesobjectrefr_set_say_to_topic(
                    e,
                    crate::word_as(g.actor),
                    crate::word_as(0u32)
                )
            );
            let extra = typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(g.actor)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_edb0,
                crate::extra_data::more_setters::remove_say_to(e, crate::word_as(extra))
            );
            e.vcall(t, SLOT_SET_DOING_SAY_TO, &args![0u32]);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
            );
        });
    }
    greet_mark_response(e, g, response);
    if waiting && e.mem.u8(a + 0x7f) != 0 {
        // 008dca31: the running greeting pushes 0 as the eleventh word.
        let delay = greet_speak(e, g, response, 0);
        e.mem.set_f32(t + 0x310, delay);
        if e.mem.u8(t + 0x29d) != 0 {
            // A `NiPointer` read whose result the code does not use.
            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x314));
            greet_set_sound_callback(e, g, SOUND_CALLBACK_SAY_TO);
            let current = e.mem.u32(t + 0x3e4);
            let procedure = typed_call!(
                crate::facegen::FAMILY,
                0x0044_edb0,
                crate::facegen::keyframe::word_at_10(e, crate::word_as(current))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_ad20,
                crate::cell_refs::components::tesobjectrefr_set_say_to_topic(
                    e,
                    crate::word_as(g.actor),
                    crate::word_as(procedure)
                )
            );
            let current = e.mem.u32(t + 0x3e4);
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, current));
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_ace0,
                crate::cell_refs::components::tesobjectrefr_set_say_to_topic_info(
                    e,
                    crate::word_as(g.actor),
                    crate::word_as(id)
                )
            );
            let mark = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, response));
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_ad60,
                crate::cell_refs::components::tesobjectrefr_invoke_extra_set_say_to_other(
                    e,
                    crate::word_as(g.actor),
                    crate::word_as(mark)
                )
            );
            e.mem.set_u8(t + 0x29d, 0);
            e.mem.set_u8(a + 0x80, 0);
        }
    }
    if g.can_greet != 0 {
        e.vcall(
            t,
            SLOT_SETUP_SPECIAL_IDLE,
            &args![g.actor, 0u32, 2u32, 1u32, 0u32, 1u32],
        );
    }
    let timer = e.mem.f32(t + 0x310);
    if f64::from(timer) > e.global::<f64>(0x0101_2060) || timer.is_nan() {
        if e.mem.u8(t + 0x3a0) != 0 && !g.creature_like {
            e.vcall(t, SLOT_END_MOVE_MESSAGE, &args![g.actor]);
        }
        e.mem.set_u8(t + 0x32c, 1);
    } else {
        *done = true;
    }
    let package = e.vcall(t, SLOT_GET_PACKAGE_THAT_IS_RUNNING, &args![]).u32();
    greet_end_movement_if_needed(e, g, package);
    e.vcall(t, SLOT_SET_EXTRA_HEAD_TRACK, &args![g.dialog]);
    if actor_state(e, g.actor) == 0
        && g.dialog != 0
        && typed_call!(
            crate::ai::FAMILY,
            0x008a_40e0,
            crate::ai::actor_p3::fn_008a40e0(e, crate::word_as(g.actor), crate::word_as(g.dialog))
        )
        .into_ret()
        .bool()
    {
        e.vcall(t, SLOT_SET_FORCE_ROTATE, &args![1u32]);
    }
    let frame = typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(FRAME_TIMER))
    )
    .into_ret()
    .f64();
    let delay = e.mem.f32(t + 0x310);
    e.mem
        .set_f32(t + 0x310, (x87_step(f64::from(delay)) - frame).single());
    if g.dialog != 0 {
        greet_reset_greeting_timer(e, t);
    }
}

/// The new-greeting branch (`008dbfeb..`): creates the dialogue item of the
/// topic (`0061b320`), keeps it as `pGreetTopic` / `pSubtitleVoice` /
/// `m_pSayToDialogueTopic`, and says its first response.
fn greet_new_greeting(e: &mut Engine, g: &Greet) {
    let t = g.process;
    let item = typed_call!(
        crate::forms::FAMILY,
        0x0061_b320,
        crate::forms::record_values::tes_topic_create_dialogue_item(
            e,
            crate::word_as(g.topic),
            crate::word_as(g.actor),
            crate::word_as(g.dialog),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(1u32)
        )
    )
    .into_ret()
    .u32();
    e.mem.set_u32(t + 0x3e4, item);
    if e.mem.u32(t + 0x368) != 0 {
        let held = e.mem.u32(t + 0x368);
        if held != 0 {
            typed_call!(
                crate::scripts::FAMILY,
                0x005c_90d0,
                crate::scripts::dialogue::dialogue_item_scalar_deleting_destructor(
                    e,
                    crate::word_as(held),
                    crate::word_as(1u32)
                )
            );
        }
        e.mem.set_u32(t + 0x454, 0);
        e.mem.set_u32(t + 0x368, 0);
    }
    let item = e.mem.u32(t + 0x3e4);
    e.mem.set_u32(t + 0x368, item);
    let item = e.mem.u32(t + 0x3e4);
    e.mem.set_u32(t + 0x454, item);
    e.mem.set_u32(t + 0x370, g.dialog);
    if e.mem.u32(t + 0x3e4) == 0 {
        greet_no_response(e, g);
        return;
    }
    greet_notify_dialog_target(e, g);
    let item = e.mem.u32(t + 0x3e4);
    typed_call!(
        crate::interface::FAMILY,
        0x0083_c7b0,
        crate::interface::dialogue_item::dialogue_item_first_response(e, crate::word_as(item))
    );
    let item = e.mem.u32(t + 0x3e4);
    let response = typed_call!(
        crate::interface::FAMILY,
        0x0083_c820,
        crate::interface::dialogue_item::dialogue_item_get_current_response(
            e,
            crate::word_as(item)
        )
    )
    .into_ret()
    .u32();
    if response != 0 {
        greet_respond(e, g, response, false);
    }
    greet_tail(e, g);
}

/// Package types (in the order the code tests them) that stop the idle branch of
/// `ProcessGreet` from turning the actor towards the dialog target.
const GREET_PACKAGE_TYPES_THAT_KEEP_FACING: [u32; 9] = [6, 2, 1, 7, 0xd, 8, 0x10, 3, 0xc];

/// The idle branch (`008dcd28..`): no new topic and nothing in the lip file
/// queue. Counts the greeting delay down (or marks the greeting finished when
/// it ran out) and keeps the actor facing the dialog target.
fn greet_idle(e: &mut Engine, g: &Greet, done: &mut bool) {
    let t = g.process;
    let a = g.actor;
    let timer = e.mem.f32(t + 0x310);
    if f64::from(timer) > e.global::<f64>(0x0101_2060) {
        let frame = typed_call!(
            crate::scripts::FAMILY,
            0x0084_d030,
            crate::scripts::run::float_at_c(e, crate::word_as(FRAME_TIMER))
        )
        .into_ret()
        .f64();
        let timer = e.mem.f32(t + 0x310);
        e.mem
            .set_f32(t + 0x310, (x87_step(f64::from(timer)) - frame).single());
    } else {
        *done = true;
    }
    if g.dialog == 0 {
        return;
    }
    let package = e.vcall(t, SLOT_GET_PACKAGE_THAT_IS_RUNNING, &args![]).u32();
    greet_end_movement_if_needed(e, g, package);
    // A process that is forced to rotate (virtual `+0x688`) always turns;
    // otherwise `stop` must be set and the actor must be free to turn: not a
    // creature, in state 0, not pathing, and not running a package of one of
    // the types in [`GREET_PACKAGE_TYPES_THAT_KEEP_FACING`].
    let rotate = e.vcall(t, 0x688, &args![]).bool()
        || !(g.stop == 0
            || !typed_call!(
                crate::ai::FAMILY,
                0x008a_40e0,
                crate::ai::actor_p3::fn_008a40e0(e, crate::word_as(a), crate::word_as(0u32))
            )
            .into_ret()
            .bool()
            || g.creature_like
            || actor_state(e, a) != 0
            || typed_call!(
                crate::ai::FAMILY,
                0x008a_3b30,
                crate::ai::actor_p3::fn_008a3b30(e, crate::word_as(a))
            )
            .into_ret()
            .bool()
            || typed_call!(
                crate::ai::FAMILY,
                0x008b_3bd0,
                crate::ai::actor_update::is_pathing(e, crate::word_as(a))
            )
            .into_ret()
            .bool()
            || (package != 0
                && GREET_PACKAGE_TYPES_THAT_KEEP_FACING.iter().any(|&kind| {
                    typed_call!(
                        crate::ai_queries::FAMILY,
                        0x0041_ca90,
                        crate::ai_queries::queries::package_type(e, crate::word_as(package))
                    )
                    .into_ret()
                    .u32()
                        == kind
                })));
    if rotate
        && typed_call!(
            crate::ai::FAMILY,
            0x008a_40e0,
            crate::ai::actor_p3::fn_008a40e0(e, crate::word_as(a), crate::word_as(0u32))
        )
        .into_ret()
        .bool()
    {
        e.vcall(t, SLOT_SET_EXTRA_HEAD_TRACK, &args![g.dialog]);
        // 008dcf79: the actor's +0x1f4 (`008ae4c0`, plain RET) takes no stack word; the
        // pushed 0 is the last word of `008bb520` (RET 0x10), after the position.
        let position = e.vcall(g.dialog, ACTOR_SLOT_POSITION, &args![]).u32();
        let x = e.mem.u32(position);
        let y = e.mem.u32(position + 4);
        let z = e.mem.u32(position + 8);
        typed_call!(
            crate::ai::FAMILY,
            0x008b_b520,
            crate::ai::actor_p6::rotate_towards(
                e,
                crate::word_as(g.actor),
                crate::word_as(x),
                crate::word_as(y),
                crate::word_as(z),
                crate::word_as(0u32)
            )
        );
    }
}

/// The finished-greeting branch (`008dcfd5..`): moves on to the next response
/// of the held dialogue item (`0083c7e0`) and says it, or when there is none
/// clears the greeting (`008dd623..`).
fn greet_next_response(e: &mut Engine, g: &mut Greet) {
    let t = g.process;
    let a = g.actor;
    let item = e.mem.u32(t + 0x3e4);
    if item == 0
        || !typed_call!(
            crate::interface::FAMILY,
            0x0083_c7e0,
            crate::interface::dialogue_item::dialogue_item_next_response(e, crate::word_as(item))
        )
        .into_ret()
        .bool()
    {
        // 008dd623: nothing left to say.
        e.mem.set_u32(t + 0x3e4, 0);
        if e.mem.u32(t + 0x368) != 0 {
            let held = e.mem.u32(t + 0x368);
            if held != 0 {
                typed_call!(
                    crate::scripts::FAMILY,
                    0x005c_90d0,
                    crate::scripts::dialogue::dialogue_item_scalar_deleting_destructor(
                        e,
                        crate::word_as(held),
                        crate::word_as(1u32)
                    )
                );
            }
        }
        e.mem.set_u32(t + 0x368, 0);
        e.mem.set_u32(t + 0x370, 0);
        e.vcall(t, 0x494, &args![0u32]);
        e.mem.set_u8(t + 0x3a0, 0);
        e.mem.set_u8(t + 0x32c, 0);
        let package = e.vcall(t, SLOT_GET_PACKAGE_THAT_IS_RUNNING, &args![]).u32();
        if package != 0
            && typed_call!(
                crate::ai_queries::FAMILY,
                0x0041_ca90,
                crate::ai_queries::queries::package_type(e, crate::word_as(package))
            )
            .into_ret()
            .u32()
                == 0xf
            && e.mem.u32(t + 0x40) == player_pointer(e)
            && typed_call!(
                crate::forms::FAMILY,
                0x0067_2710,
                crate::forms::package::dialogue_say_to(e, crate::word_as(package))
            )
            .into_ret()
            .bool()
        {
            e.vcall(
                t,
                SLOT_ADD_TO_PROCEDURE_INDEX_RUNNING,
                &args![g.actor, 3u32],
            );
        }
        let player = player_pointer(e);
        typed_call!(
            crate::game_update::FAMILY,
            0x0095_3ce0,
            crate::game_update::player_steps::reset_greet(e, crate::word_as(player))
        );
        let talker = typed_call!(
            crate::ai::FAMILY,
            0x008a_2ed0,
            crate::ai::actor_p3::fn_008a2ed0(e, crate::word_as(g.actor))
        )
        .into_ret()
        .u32();
        let mut talker_actor = 0u32;
        if talker != 0 && e.vcall(talker, ACTOR_SLOT_IS_ACTOR, &args![]).bool() {
            talker_actor = talker;
        }
        if talker_actor != 0
            && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, talker_actor)) != 0
            && talker_actor != player_pointer(e)
        {
            let target_process =
                typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, talker_actor));
            e.vcall(target_process, SLOT_SET_LAST_GREETED, &args![0u32]);
            let target_process =
                typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, talker_actor));
            e.vcall(target_process, SLOT_CLEAR_ACTION_HEAD_TRACK, &args![1u32]);
        }
        e.vcall(t, SLOT_CLEAR_ACTION_HEAD_TRACK, &args![1u32]);
        return;
    }
    let item = e.mem.u32(t + 0x3e4);
    let response = typed_call!(
        crate::interface::FAMILY,
        0x0083_c820,
        crate::interface::dialogue_item::dialogue_item_get_current_response(
            e,
            crate::word_as(item)
        )
    )
    .into_ret()
    .u32();
    if response == 0 {
        return;
    }
    let held = e.mem.u32(t + 0x3e4);
    e.mem.set_u32(t + 0x368, held);
    let held = e.mem.u32(t + 0x3e4);
    e.mem.set_u32(t + 0x454, held);
    e.mem.set_u32(t + 0x370, g.dialog);
    e.mem.set_u8(t + 0x29d, 1);
    let item = e.mem.u32(t + 0x3e4);
    g.topic = typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(item))
    )
    .into_ret()
    .u32();
    if e.mem.u32(t + 0x3e4) == 0 {
        // 008dd551: no item (not reachable in practice).
        greet_no_response(e, g);
        return;
    }
    greet_notify_dialog_target(e, g);
    greet_respond(e, g, response, true);
    // 008dd4cf: the head-track tail without the force-rotate test's
    // `dialog` guard on the timer.
    greet_tail(e, g);
    let _ = a;
}

// Typed from 008dbe30
/// `HighProcess::ProcessGreet` (Xbox PDB): the greeting step of a package
/// (called with the actor, the topic to say or null, an unused word, `stop`
/// stored in `bStop`, `reuse_held_topic` and `say_to`). Does nothing more once a
/// lip file is being waited for (`bWaitingForLipFile`). With a topic, a
/// queued lip animation or a failed lip file it starts or continues the
/// dialogue item: `greet_continue_running` when a greeting topic is held
/// (`pGreetTopic`) and `reuse_held_topic` is 0 or lip data waits (it replaces
/// the held item with a new one unless `reuse_held_topic` is set),
/// `greet_new_greeting` otherwise; with none of them it counts the delay down
/// (`greet_idle`). When the delay ran out and the voice has finished
/// (`BSSoundHandle::IsPlaying`) it moves to the next response or clears the
/// greeting. Ends with `0057bd60(actor, 0)` except when it left at the
/// lip-file test. C++ exception states are not translated.
#[allow(clippy::too_many_arguments)]
pub fn high_process_process_greet(
    e: &mut Engine,
    this: Ptr<HighProcess>,
    actor: Ptr,
    topic: Ptr,
    _unused_3: u32,
    stop: u8,
    reuse_held_topic: u8,
    say_to: u8,
) {
    let t = this.addr();
    let a = actor.addr();
    let mut done = false;
    e.mem.set_u8(t + 0x3a0, stop);
    let mut g = Greet {
        process: t,
        actor: a,
        topic: topic.addr(),
        stop,
        reuse_held_topic,
        say_to,
        can_greet: 1,
        creature_like: false,
        dialog: 0,
    };
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x0049_3bb0,
        crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))
    )
    .into_ret()
    .bool()
    {
        g.creature_like = true;
    }
    if say_to != 0 {
        e.mem.set_u8(t + 0x459, 1);
    }
    let current = e.vcall(t, SLOT_GET_CURRENT_PACKAGE, &args![]).u32();
    if current != 0
        && typed_call!(
            crate::ai::FAMILY,
            0x005f_36f0,
            crate::ai::movement::word_at_34(e, crate::word_as(current))
        )
        .into_ret()
        .u32()
            != 0
    {
        g.can_greet = 0;
    }
    g.dialog = typed_call!(
        crate::cell_refs::FAMILY,
        0x004f_d380,
        crate::cell_refs::records::tes_world_space_get_parent_world_simple(
            e,
            crate::word_as(actor)
        )
    )
    .addr();
    if e.vcall(t, SLOT_GET_RUN_ONCE_PACKAGE, &args![]).u32() != 0 {
        let run_once = e.vcall(t, SLOT_GET_RUN_ONCE_PACKAGE, &args![]).u32();
        if typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(run_once))
        )
        .into_ret()
        .u32()
            == 0x1a
        {
            g.can_greet = 0;
        }
    }
    if say_to != 0 {
        e.mem.set_u8(t + 0x29d, 1);
    }
    if g.dialog == 0 {
        g.dialog = e.mem.u32(t + 0x370);
    }
    if g.dialog != 0 {
        let player = player_pointer(e);
        typed_call!(
            crate::ai::FAMILY,
            0x008d_d880,
            crate::ai::fields::player_character_write_u8_at_6cc(
                e,
                crate::word_as(Ptr::<()>::new(player))
            )
        );
    }
    if e.mem.u8(t + 0x3d0) != 0 {
        return;
    }
    let new_topic = g.topic != 0
        || (e.mem.u8(t + 0x3d0) == 0 && e.mem.u32(t + 0x3cc) != 0)
        || e.mem.u8(t + 0x3d1) != 0;
    if new_topic {
        if e.mem.u32(t + 0x368) != 0
            && (reuse_held_topic == 0 || e.mem.u32(t + 0x3cc) != 0 || e.mem.u8(t + 0x3d1) != 0)
        {
            greet_continue_running(e, &g, &mut done);
        } else {
            greet_new_greeting(e, &g);
        }
    } else {
        greet_idle(e, &g, &mut done);
    }
    if done
        && e.mem.u8(t + 0x3d0) == 0
        && !typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8930,
            crate::bs_audio::handle::is_playing(e, crate::word_as(t + 0x314))
        )
        .into_ret()
        .bool()
    {
        greet_next_response(e, &mut g);
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_bd60,
        crate::cell_refs::fields::tesobjectrefr_write_u32_at_70(
            e,
            crate::word_as(actor),
            crate::word_as(0u32)
        )
    );
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x008d_aa20,
            high_process_calculate_move_mode(Ptr<HighProcess>, Ptr, f32, f32, f32, u8, u8) -> u32
        ),
        entry!(
            0x008d_ab40,
            high_process_setup_special_idle(Ptr<HighProcess>, Ptr, Ptr, i32, u8, u8, u8) -> bool
        ),
        entry!(
            0x008d_be30,
            high_process_process_greet(Ptr<HighProcess>, Ptr, Ptr, u32, u8, u8, u8)
        ),
    ]
}
