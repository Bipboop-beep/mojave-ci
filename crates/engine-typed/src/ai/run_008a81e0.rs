use engine_core::prelude::*;
use engine_core::types::BSSimpleList;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `Actor` (Xbox PDB), `0x1b4` bytes on PC (the PDB's `0x1c4` minus the `0x10`
    /// bytes of `TESForm` the PC build lacks). Offsets are the PC ones; only
    /// the fields the translations use are listed.
    pub struct Actor: 0x1b4 {
        /// `pCurrentProcess` (Xbox PDB): `BaseProcess *`.
        0x68 pCurrentProcess: Ptr,
        /// `fUpdateTargetTimer` (Xbox PDB), randomised by the initializer.
        0x74 fUpdateTargetTimer: f32,
        /// `bIgnoreChangeAnimationCall` (Xbox PDB), cleared by the initializer.
        0x7E bIgnoreChangeAnimationCall: u8,
        /// `pRagdollController` (Xbox PDB): `bhkRagdollController *`.
        0xAC pRagdollController: Ptr,
        /// `pPenetrationDetection` (Xbox PDB): `bhkRagdollPenetrationUtil *`.
        0xB0 pPenetrationDetection: Ptr,
        /// `ePersuasionEmotion` (Xbox PDB).
        0xB4 ePersuasionEmotion: u32,
        /// `fEmotionValue` (Xbox PDB).
        0xB8 fEmotionValue: f32,
        /// `bProcessMe` (Xbox PDB).
        0xBC bProcessMe: bool,
        /// `pMyKiller` (Xbox PDB).
        0xC0 pMyKiller: Ptr,
        /// `bMurderAlarm` (Xbox PDB).
        0xC4 bMurderAlarm: bool,
        /// `fCheckMyDeadBodyTimer` (Xbox PDB).
        0xC8 fCheckMyDeadBodyTimer: f32,
        /// `fDeadBodyAlarm` (Xbox PDB).
        0xCC fDeadBodyAlarm: f32,
        /// `bBlockPostAnim` (Xbox PDB).
        0xF0 bBlockPostAnim: bool,
        /// `bReloadTargetQueued` (Xbox PDB).
        0xF1 bReloadTargetQueued: bool,
        /// `DispModifierList` (Xbox PDB `+0x10c`): `BSSimpleList<DispositionModifier *>`,
        /// the list head embedded in the actor.
        0xFC DispModifierList: Inline<BSSimpleList>,
        /// `bInCombat` (Xbox PDB).
        0x104 bInCombat: bool,
        /// `eLifeState` (Xbox PDB).
        0x108 eLifeState: u32,
        /// `eCriticalStage` (Xbox PDB).
        0x10C eCriticalStage: u32,
        /// `eQueuedattack` (Xbox PDB).
        0x110 eQueuedattack: u32,
        /// `fLastUpdate` (Xbox PDB).
        0x114 fLastUpdate: f32,
        /// `bDeadFlag` (Xbox PDB).
        0x118 bDeadFlag: bool,
        /// `iVisFlags` (Xbox PDB).
        0x11C iVisFlags: u32,
        /// `iLastSeenTime` (Xbox PDB).
        0x120 iLastSeenTime: u32,
        /// `bForceRun` (Xbox PDB).
        0x124 bForceRun: bool,
        /// `bForceSneak` (Xbox PDB).
        0x125 bForceSneak: bool,
        /// `bForceUpdateQuestTarget` (Xbox PDB).
        0x126 bForceUpdateQuestTarget: bool,
        /// `bSearchingInCombat` (Xbox PDB).
        0x127 bSearchingInCombat: bool,
        /// `pCurrentCombatTarget` (Xbox PDB).
        0x128 pCurrentCombatTarget: Ptr,
        /// `pCurrentCombatTargetArray` (Xbox PDB).
        0x12C pCurrentCombatTargetArray: Ptr,
        /// `pCurrentCombatMemberArray` (Xbox PDB).
        0x130 pCurrentCombatMemberArray: Ptr,
        /// `bAttackOnNextTheft` (Xbox PDB).
        0x134 bAttackOnNextTheft: bool,
        /// `iThiefCrimeStamp` (Xbox PDB).
        0x138 iThiefCrimeStamp: u32,
        /// `iMinorCrimes` (Xbox PDB).
        0x13C iMinorCrimes: u32,
        /// `iMajorCrimes` (Xbox PDB).
        0x140 iMajorCrimes: u32,
        /// `bIgnoreCrime` (Xbox PDB).
        0x144 bIgnoreCrime: bool,
        /// `bEVPBuffered` (Xbox PDB).
        0x145 bEVPBuffered: bool,
        /// `bResetAI` (Xbox PDB).
        0x146 bResetAI: bool,
        /// `pTemplateActorBase` (Xbox PDB).
        0x148 pTemplateActorBase: Ptr,
        /// `bInWater` (Xbox PDB).
        0x14C bInWater: bool,
        /// `bSwimming` (Xbox PDB).
        0x14D bSwimming: bool,
        /// `bUpdateLighting` (Xbox PDB).
        0x14E bUpdateLighting: bool,
        /// `iActionValue` (Xbox PDB).
        0x150 iActionValue: u32,
        /// `fTimeronAction` (Xbox PDB).
        0x154 fTimeronAction: f32,
        /// `fHeadTrackTimer` (Xbox PDB).
        0x158 fHeadTrackTimer: f32,
        /// `bWasInFrustum` (Xbox PDB).
        0x15C bWasInFrustum: bool,
        /// `bShouldRotateToTrack` (Xbox PDB).
        0x15D bShouldRotateToTrack: bool,
        /// `fEditorLocZRot` (Xbox PDB).
        0x16C fEditorLocZRot: f32,
        /// `pEditorLocForm` (Xbox PDB).
        0x170 pEditorLocForm: Ptr,
        /// `bSetOnDeath` (Xbox PDB).
        0x174 bSetOnDeath: bool,
        /// `bContainerReset` (Xbox PDB).
        0x175 bContainerReset: bool,
        /// `bFootIKInRange` (Xbox PDB).
        0x18C bFootIKInRange: bool,
        /// `bPlayerTeammate` (Xbox PDB).
        0x18D bPlayerTeammate: bool,
        /// `bLightingUpdatedNonMoving` (Xbox PDB).
        0x18E bLightingUpdatedNonMoving: bool,
        /// `pActorMover` (Xbox PDB).
        0x190 pActorMover: Ptr,
        /// `pLastHitData` (Xbox PDB).
        0x194 pLastHitData: Ptr,
        /// `pInitialPackage` (Xbox PDB).
        0x198 pInitialPackage: Ptr,
        /// `pContinuousBeamPersistant` (Xbox PDB).
        0x1A0 pContinuousBeamPersistant: Ptr,
        /// `iEmotion` (Xbox PDB).
        0x1A4 iEmotion: u32,
        /// `iEmotionValue` (Xbox PDB).
        0x1A8 iEmotionValue: u32,
        /// `cCurrentSitSleepState` (Xbox PDB).
        0x1AC cCurrentSitSleepState: u32,
        /// `bTurretBehavior` (Xbox PDB).
        0x1B0 bTurretBehavior: u8,
        /// `bForceHitReaction` (Xbox PDB).
        0x1B1 bForceHitReaction: bool,
    }
}

/// Slot +0x504 of the actor's process: the record it keeps about another
/// actor (two words: the actor, 0), or null.
const SLOT_PROCESS_RECORD_FOR: u32 = 0x504;
/// Default when there is no process or no record.
const NO_LEVEL: u32 = 0xffff_ff9c;

fn process_record(e: &mut Engine, this: Ptr<Actor>, other: Ptr) -> Option<u32> {
    let process = e.get(this, Actor::pCurrentProcess);
    if process.is_null() {
        return None;
    }
    let record = e
        .vcall(process.addr(), SLOT_PROCESS_RECORD_FOR, &args![other, 0u32])
        .u32();
    Some(record)
}

// Typed from 008a81e0
/// The word at +4 of the process's record about `other` (process slot
/// +0x504), 0 without a process or a record.
pub fn fn_008a81e0(e: &mut Engine, this: Ptr<Actor>, other: Ptr) -> u32 {
    match process_record(e, this, other) {
        Some(record) if record != 0 => e.mem.u32(record + 4),
        _ => 0,
    }
}

// Typed from 008a8230
/// The word at +8 of the process's record about `other` (process slot
/// +0x504), -100 without a process or a record.
pub fn fn_008a8230(e: &mut Engine, this: Ptr<Actor>, other: Ptr) -> u32 {
    match process_record(e, this, other) {
        Some(record) if record != 0 => e.mem.u32(record + 8),
        _ => NO_LEVEL,
    }
}

// Typed from 008a8290
/// Writes the point `(0, 0, fEditorLocZRot)` (built by `NiPoint3`'s
/// constructor in a local) to `result` and returns `result`.
pub fn fn_008a8290(e: &mut Engine, this: Ptr<Actor>, result: Ptr) -> Ptr {
    let z = x87_quiet_bits(e.get(this, Actor::fEditorLocZRot).to_bits());
    e.with_stack(12, |e, point| {
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, point, 0u32, 0u32, z)
        );
        for i in 0..3 {
            let word = e.mem.u32(point.addr() + 4 * i);
            e.mem.set_u32(result.addr() + 4 * i, word);
        }
    });
    result
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x008a_81e0, fn_008a81e0(Ptr<Actor>, Ptr) -> u32),
        entry!(0x008a_8230, fn_008a8230(Ptr<Actor>, Ptr) -> u32),
        entry!(0x008a_8290, fn_008a8290(Ptr<Actor>, Ptr) -> Ptr),
    ]
}
