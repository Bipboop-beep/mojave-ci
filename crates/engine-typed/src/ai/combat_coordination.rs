//! Group searches, planner state and actor package updates.
use super::actor_p3::copy_vector as sandbox_copy_point;
use super::actor_package::field;
use super::components::component_setting_value_address as setting_value_address;
use super::process_tasks::component_setting_float as float_setting;
use crate::ai::combat_behavior::component_game_time_bits as game_time_bits;
use crate::ai::combat_procedures::component_time_stamp as time_stamp;
use crate::ai::combat_roster::copy_location;
use crate::ai::combat_roster::copy_point;
use crate::native::to_float;
use engine_core::prelude::*;
use engine_core::types::{BSSimpleArray, NiPoint3};
use engine_core::x87::x87_step;
use std::cmp::Ordering;

fn timer_milliseconds(seconds: f64, thousand: f64) -> u32 {
    let scaled = x87_mul(seconds, thousand);
    let [lo, mid_low, mid_high, hi, ..] = engine_core::x87::fistp_chop64(scaled).to_le_bytes();
    u32::from_le_bytes([lo, mid_low, mid_high, hi])
}
layout! {
/// `CombatTimer` (Xbox PDB, `LowProcess::fCombatDelayTimer`): the time
/// the timer was started and its delay.
pub struct CombatTimer: 0x8 {
    /// The game time at the start.
    0x00 fStartTime: f32,
    /// The delay.
    0x04 fDelay: f32,
}}
layout! {


    pub struct CombatController: 0x188 {

        0x80 pCombatGroup: Ptr,

        0x84 pActionProcedure: Ptr,

        0x88 pMovementProcedure: Ptr,


        0x8c BackgroundProcedures: Inline<BSSimpleArray>,

        0x9c pCombatState: Ptr,

        0xa0 pCombatPlan: Ptr,

        0xa4 pCombatPlannerData: Ptr,

        0xa8 pCurrentAction: Ptr,

        0xac pCurrentGoal: Ptr,

        0xb0 iCurrentActionValue: i32,

        0xb4 PlanTimer: Inline<CombatTimer>,

        0xbc pAttacker: Ptr,

        0xc0 pTarget: Ptr,

        0xc4 bForceCombat: bool,

        0xc5 bUpdatedDetection: bool,

        0xc6 cUseIronSights: i8,

        0xc7 bForceSneak: bool,

        0xc8 iMoveMode: u32,

        0xcc fAttackerHeight: f32,

        0xd0 fAttackerSneakHeight: f32,

        0xd4 bAttackerCanSneak: u8,

        0xd5 bAttackerCanMove: bool,

        0xd8 fWalkSpeedMult: f32,

        0xdc fRunSpeedMult: f32,

        0xe0 fCombatPosition: f32,


        0xe4 bFirstUpdate: bool,

        0xe8 spDebugGeometry: Ptr,

        0xec spCellDebugGeometry: Ptr,

        0xf0 pCurrentWeapon: Ptr,

        0xf4 pCurrentCombatStyle: Ptr,

        0xf8 bDestructing: bool,

        0xf9 bDeterminedPowerAttackDeltas: bool,

        0xfc fPowerAttackRanges: f32,

        0x110 fPowerAttackHitTimes: f32,

        0x124 bHasForwardAttacks: bool,

        0x125 bStopCombat: bool,

        0x126 bStoppingCombat: bool,

        0x128 LookAtTarget: Inline<NiPoint3>,

        0x140 cLookAtTargetPriority: u8,

        0x142 cIgnoreLookAtTarget: u8,

        0x144 eLowState: u32,

        0x148 fLowMovementDelta: f32,

        0x14c FailedCombatProcedures: u32,
    }
}
layout! {

    pub struct CombatGroupData: 0x38 {

        0x00 pCombatGroup: Ptr<CombatGroup>,

        0x14 fMemberHealthPercentage: f32,
    }
}
layout! {



    pub struct CombatTarget: 0x68 {

        0x00 pActor: Ptr,

        0x04 iDetectionLevel: i32,

        0x48 sLastSearchNoticed: u16,

        0x4a sAttackerCount: u16,

        0x4c fLastSeenTimeStamp: f32,

        0x50 fLastDetectedTimeStamp: f32,

        0x54 fDetectionLevelUpdateTimeStamp: f32,

        0x58 fLastNoticedTimeStamp: f32,

        0x5c fDetectionEventTimeStamp: f32,

        0x60 fLastAttackedMemberTimeStamp: f32,

        0x64 cMemberLOSCount: u8,

        0x65 cMember360LOSCount: u8,
    }


    pub struct CombatMember: 0x14 {

        0x00 pActor: Ptr,

        0x04 iGroupStrategyAssignment: u32,

        0x08 fDamagePerSecond: f32,

        0x0c fCombatStrength: f32,

        0x10 pCluster: Ptr,
    }



    pub struct CombatSearchLocation: 0x1c {

        0x10 fTimeStamp: f32,

        0x14 iTargetID: u32,

        0x18 fScore: f32,
    }





    pub struct CombatGroup: 0x15c {

        0x00 iGroupNum: u32,

        0x04 iGroupID: u32,

        0x28 pGroupStrategy: Ptr,

        0x2c bStrategyForced: bool,

        0x40 iLastGroupStrategyChosenIndex: u32,

        0x44 fLastGroupStrategyChosenTimeStamp: f32,

        0xc0 fMemberCombatStrength: f32,

        0xc4 fAverageMemberDamagePerSecond: f32,

        0xc8 fTargetCombatStrength: f32,

        0xcc fAverageTargetCombatStrength: f32,

        0xd0 iSearchCount: u32,

        0xd4 spPathingLOSGridMap: Ptr,

        0xe8 fSearchStartedTimeStamp: f32,

        0xec pSearchingMember: Ptr,

        0x10c fSearchRadius: f32,

        0x130 spSearchDebugGeometry: Ptr,

        0x134 bUpdateSearchDebugGeometry: bool,

        0x148 iInitializedMemberCount: u32,

        0x14c iFleeingMemberCount: u32,

        0x150 iNonFleeingMemberCount: u32,

        0x154 cCombatMusicState: i8,

        0x158 spDebugGeometry: Ptr,
    }
}
layout! {
    /// `CombatState` (Xbox PDB), 0x22c bytes; PC offsets as in the PDB.
    pub struct CombatState: 0x22c {
        /// `bBlocking` (Xbox PDB).
        0x000 bBlocking: bool,
        /// `iLocationUnreachable` (Xbox PDB).
        0x004 iLocationUnreachable: i32,
        /// `fThreatRatio` (Xbox PDB).
        0x008 fThreatRatio: f32,
        /// `pCombatWeapons` (Xbox PDB): six `TESObjectWEAP*`.
        0x00c pCombatWeapons: u32,
        /// `EmbeddedWeaponsArray` (Xbox PDB):
        /// `BSSimpleArray<TESObjectWEAP *, 1024>`.
        0x024 EmbeddedWeaponsArray: Inline<BSSimpleArray>,
        /// `pCurrentEmbeddedWeapon` (Xbox PDB).
        0x034 pCurrentEmbeddedWeapon: u32,
        /// `iHasCombatWeapon` (Xbox PDB): one bit per weapon type.
        0x038 iHasCombatWeapon: u32,
        /// `fCombatWeaponsDPS` (Xbox PDB): seven floats.
        0x03c fCombatWeaponsDPS: f32,
        /// The seventh entry of `fCombatWeaponsDPS` (+0x54).
        0x054 fUnarmedDPS: f32,
        /// `fMaxCombatWeaponDPS` (Xbox PDB).
        0x058 fMaxCombatWeaponDPS: f32,
        /// `fMaxRangedWeaponDPS` (Xbox PDB).
        0x05c fMaxRangedWeaponDPS: f32,
        /// `fMaxModifiedCombatWeaponDPS` (Xbox PDB).
        0x060 fMaxModifiedCombatWeaponDPS: f32,
        /// `fDisarmedDPS` (Xbox PDB).
        0x064 fDisarmedDPS: f32,
        /// `fBetterWeaponOutOfRangeDistance` (Xbox PDB).
        0x068 fBetterWeaponOutOfRangeDistance: f32,
        /// `iTargetDetectionLevel` (Xbox PDB).
        0x06c iTargetDetectionLevel: i32,
        /// `bTargetLineOfSight` (Xbox PDB).
        0x070 bTargetLineOfSight: u8,
        /// `bTarget360LineOfSight` (Xbox PDB).
        0x071 bTarget360LineOfSight: u8,
        /// `bTargetBlocked` (Xbox PDB).
        0x072 bTargetBlocked: u8,
        /// `cTargetFlushed` (Xbox PDB).
        0x073 cTargetFlushed: i8,
        /// `bTargetSpaceDifferent` (Xbox PDB).
        0x074 bTargetSpaceDifferent: u8,
        /// `bHasHandToHandEquip` (Xbox PDB).
        0x075 bHasHandToHandEquip: u8,
        /// `bGrenadeThrowHighArc` (Xbox PDB).
        0x076 bGrenadeThrowHighArc: u8,
        /// `bInventoryDirty` (Xbox PDB).
        0x077 bInventoryDirty: u8,
        /// `pExplosiveProjectileBlocked` (Xbox PDB): `BGSExplosion*`.
        0x078 pExplosiveProjectileBlocked: u32,
        /// `eTargetSegmentInView` (Xbox PDB).
        0x07c eTargetSegmentInView: u32,
        /// `fThreatScore` (Xbox PDB).
        0x080 fThreatScore: f32,
        /// `LastSeenTargetLocation` (Xbox PDB): an `NiPoint3`.
        0x084 LastSeenTargetLocation: Inline<NiPoint3>,
        /// `iCombatPermissions` (Xbox PDB).
        0x090 iCombatPermissions: u32,
        /// `fLastTargetDetectedTimeStamp` (Xbox PDB): a `CombatTimeStamp`.
        0x094 fLastTargetDetectedTimeStamp: u32,
        /// `fLastTarget360LineOfSightTimeStamp` (Xbox PDB).
        0x098 fLastTarget360LineOfSightTimeStamp: u32,
        /// `fLastAttackTimeStamp` (Xbox PDB).
        0x09c fLastAttackTimeStamp: u32,
        /// `fLastDamagedByAttackerTimeStamp` (Xbox PDB).
        0x0a0 fLastDamagedByAttackerTimeStamp: u32,
        /// `fFiringStartedTimeStamp` (Xbox PDB).
        0x0a4 fFiringStartedTimeStamp: u32,
        /// `AttackDialogueTimer` (Xbox PDB): a `CombatTimer`.
        0x0a8 AttackDialogueTimer: Inline<CombatTimer>,
        /// `fThreatsConsideredTimeStamp` (Xbox PDB).
        0x0c0 fThreatsConsideredTimeStamp: u32,
        /// `pLocationTarget` (Xbox PDB): `CombatLocationTarget*`.
        0x0c4 pLocationTarget: u32,
        /// `cStartingConfidence` (Xbox PDB).
        0x0c8 cStartingConfidence: u8,
        /// `cCurrentConfidence` (Xbox PDB).
        0x0c9 cCurrentConfidence: u8,
        /// `fConfidenceModifier` (Xbox PDB).
        0x0cc fConfidenceModifier: f32,
        /// `fCombatStrength` (Xbox PDB).
        0x0d0 fCombatStrength: f32,
        /// `fDamagePerSecond` (Xbox PDB).
        0x0d4 fDamagePerSecond: f32,
        /// `cFleeState` (Xbox PDB).
        0x0d8 cFleeState: u8,
        /// `iLastFleeDoor` (Xbox PDB).
        0x0dc iLastFleeDoor: u32,
        /// `fLastFleeDoorTimeStamp` (Xbox PDB).
        0x0e0 fLastFleeDoorTimeStamp: u32,
        /// `pCoverLocation` (Xbox PDB): `CombatCoverLocation*`.
        0x0e4 pCoverLocation: u32,
        /// `pSecondaryCoverLocation` (Xbox PDB).
        0x0e8 pSecondaryCoverLocation: u32,
        /// `CoverSearchInfo` (Xbox PDB): a `CombatCoverSearchInfo`.
        0x0ec CoverSearchInfo: Inline<CombatCoverSearchInfo>,
        /// `SecondaryCoverSearchInfo` (Xbox PDB).
        0x128 SecondaryCoverSearchInfo: Inline<CombatCoverSearchInfo>,
        /// `UnreachableCoverLocations` (Xbox PDB).
        0x164 UnreachableCoverLocations: Inline<BSSimpleArray>,
        /// `UnreachableLocations` (Xbox PDB).
        0x174 UnreachableLocations: Inline<BSSimpleArray>,
        /// `fLastDodgeSearch` (Xbox PDB).
        0x184 fLastDodgeSearch: u32,
        /// `cLastDodgeDirection` (Xbox PDB).
        0x188 cLastDodgeDirection: u8,
        /// `pCombatLocation` (Xbox PDB): `CombatLocation*`.
        0x18c pCombatLocation: u32,
        /// `pCombatItems` (Xbox PDB): five `CombatItem*`.
        0x190 pCombatItems: u32,
        /// `pUsableCombatItems` (Xbox PDB): two `TESBoundObject*`.
        0x1a4 pUsableCombatItems: u32,
        /// `UsableCombatItemTimers` (Xbox PDB): two `CombatTimer`s.
        0x1ac UsableCombatItemTimers: Inline<CombatTimer>,
        /// `iHasCombatItem` (Xbox PDB).
        0x1bc iHasCombatItem: u32,
        /// `pLastTarget` (Xbox PDB): `Actor*`.
        0x1c0 pLastTarget: u32,
        /// `pCombatController` (Xbox PDB).
        0x1c4 pCombatController: u32,
        /// `bInitializing` (Xbox PDB).
        0x1c8 bInitializing: u8,
        /// `TargetUnreachableTimer` (Xbox PDB).
        0x1cc TargetUnreachableTimer: Inline<CombatTimer>,
        /// `FindBetterWeaponTimer` (Xbox PDB).
        0x1d4 FindBetterWeaponTimer: Inline<CombatTimer>,
        /// `ExplosiveProjectileBlockedTimer` (Xbox PDB).
        0x1dc ExplosiveProjectileBlockedTimer: Inline<CombatTimer>,
        /// `CombatPermissionsTimer5sec` (Xbox PDB).
        0x1e4 CombatPermissionsTimer5sec: Inline<CombatTimer>,
        /// `CombatPermissionsTimer10sec` (Xbox PDB).
        0x1ec CombatPermissionsTimer10sec: Inline<CombatTimer>,
        /// `GuardSneakTimer` (Xbox PDB).
        0x1f4 GuardSneakTimer: Inline<CombatTimer>,
        /// `DynamicCoverLostTimer` (Xbox PDB).
        0x1fc DynamicCoverLostTimer: Inline<CombatTimer>,
        /// `CombatStrengthUpdateTimer` (Xbox PDB).
        0x204 CombatStrengthUpdateTimer: Inline<CombatTimer>,
        /// `ThreatRatioUpdateTimer` (Xbox PDB).
        0x20c ThreatRatioUpdateTimer: Inline<CombatTimer>,
        /// `EmbeddedWeaponUpdateTimer` (Xbox PDB).
        0x214 EmbeddedWeaponUpdateTimer: Inline<CombatTimer>,
        /// `UpdateInventoryTimer` (Xbox PDB).
        0x21c UpdateInventoryTimer: Inline<CombatTimer>,
        /// `spPathCheckQueue` (Xbox PDB): `NiPointer<ActorPathingMessageQueue>`.
        0x224 spPathCheckQueue: u32,
        /// `iQueuedPathCheck` (Xbox PDB).
        0x228 iQueuedPathCheck: i32,
    }
    /// `CombatCoverSearchInfo` (Xbox PDB), 0x3c bytes.
    pub struct CombatCoverSearchInfo: 0x3c {
        /// `TargetLocation` (Xbox PDB): an `NiPoint3`.
        0x00 TargetLocation: Inline<NiPoint3>,
        /// `Center` (Xbox PDB): an `NiPoint3`.
        0x0c Center: Inline<NiPoint3>,
        /// `fRadius` (Xbox PDB).
        0x18 fRadius: f32,
        /// `fTimeStamp` (Xbox PDB): a `CombatTimeStamp`.
        0x1c fTimeStamp: u32,
        /// `CoverLocations` (Xbox PDB):
        /// `BSSimpleArray<PathingCoverLocation, 1024>`.
        0x20 CoverLocations: Inline<BSSimpleArray>,
        /// `iPreviousCoverLocationKey` (Xbox PDB).
        0x30 iPreviousCoverLocationKey: u32,
        /// `ePreviousCoverState` (Xbox PDB).
        0x34 ePreviousCoverState: u32,
        /// `bUsedLastSeenLocation` (Xbox PDB).
        0x38 bUsedLastSeenLocation: u8,
    }
    /// `CombatLocation` (Xbox PDB), 0x20 bytes: a `BGSWorldLocation`
    /// (point and space) then the reference, type, radius and flags.
    pub struct CombatLocation: 0x20 {
        /// `WorldLoc` (Xbox PDB): a `BGSWorldLocation` (16 bytes).
        0x00 WorldLoc: u32,
        /// `pRef` (Xbox PDB): `TESObjectREFR*`.
        0x10 pRef: u32,
        /// `iLocation` (Xbox PDB).
        0x14 iLocation: i32,
        /// `fRadius` (Xbox PDB).
        0x18 fRadius: f32,
        /// `iFlags` (Xbox PDB).
        0x1c iFlags: u32,
    }
    /// `CombatLocationTarget` (Xbox PDB), 0x20 bytes.
    pub struct CombatLocationTarget: 0x20 {
        /// `cType` (Xbox PDB).
        0x00 cType: u8,
        /// `bNearTarget` (Xbox PDB).
        0x01 bNearTarget: u8,
        /// `pRef` (Xbox PDB): `TESObjectREFR*`.
        0x04 pRef: u32,
        /// `WorldLoc` (Xbox PDB): a `BGSWorldLocation` (16 bytes).
        0x08 WorldLoc: u32,
        /// `fMinDistance` (Xbox PDB).
        0x18 fMinDistance: f32,
        /// `fMaxDistance` (Xbox PDB).
        0x1c fMaxDistance: f32,
    }
}
layout! {

    pub struct Crime: 0x3c {

        0x00 iRefCount: u32,

        0x04 ecrime: u32,

        0x08 pcrimetarget: u32,

        0x0C pcriminal: u32,

        0x10 breported: u8,

        0x14 pObjectStolen: u32,

        0x18 inumberstolen: u32,

        0x24 pOwnership: u32,

        0x28 iCrimeNumber: u32,

        0x30 iCrimeStamp: u32,

        0x34 fCrimeTimeStamp: u32,

        0x38 pListofEnemyFactions: u32,
    }
}
layout! {

    pub struct MobileObjectMessage: 0x0C {


        0x00 eMsgType: u32,

        0x04 uiCount: u32,

        0x08 pMob: Ptr,
    }



    pub struct MobileObjectTaskletData: 0x38 {

        0x04 bYielding: bool,

        0x18 pmoblist: Ptr,

        0x30 uiHighActorCount: u32,

        0x34 eType: u32,
    }


    pub struct DetectionTaskData: 0x40 {
        0x18 pmoblist: Ptr,
        0x30 uiHighActorCount: u32,
        0x34 eType: u32,

        0x38 fNumber: f32,

        0x3C iUpdated: i32,
    }


    pub struct AnimationTaskData: 0x38 {
        0x18 pmoblist: Ptr,
        0x30 uiHighActorCount: u32,
        0x34 eType: u32,
    }


    pub struct ActorUpdateTaskData: 0x3C {
        0x18 pmoblist: Ptr,
        0x30 uiHighActorCount: u32,
        0x34 eType: u32,

        0x38 iUpdated: i32,
    }



    pub struct PackageUpdateTaskData: 0x44 {
        0x18 pmoblist: Ptr,
        0x30 uiHighActorCount: u32,
        0x34 eType: u32,

        0x3C iPackageUpdated: i32,

        0x40 iActorsProcessed: i32,
    }


    pub struct ActorsScriptTaskData: 0x40 {
        0x18 pmoblist: Ptr,
        0x30 uiHighActorCount: u32,
        0x34 eType: u32,

        0x3C iScriptsRun: i32,
    }



    pub struct MovementTaskData: 0x3C {
        0x18 pmoblist: Ptr,
        0x30 uiHighActorCount: u32,
        0x34 eType: u32,

        0x38 iUpdated: i32,
    }
}
impl CombatGroup {
    pub const TARGET_ARRAY: u32 = 0x08;

    pub const MEMBER_ARRAY: u32 = 0x18;

    pub const CHOOSE_STRATEGY_TIMER: u32 = 0x30;
    pub const UPDATE_STRATEGY_TIMER: u32 = 0x38;

    pub const AVOID_THREAT_DIALOGUE_TIMER: u32 = 0x48;
    pub const COMBAT_STRENGTH_TIMER: u32 = 0x50;

    pub const DETECTION_DIALOGUE_TIMERS: u32 = 0x58;

    pub const TARGET_UPDATE_TIMER: u32 = 0xa8;
    pub const CLUSTER_UPDATE_TIMER: u32 = 0xb0;
    pub const COMBAT_MUSIC_UPDATE_TIMER: u32 = 0xb8;

    pub const SEARCH_UPDATE_TIMER: u32 = 0xd8;
    pub const SEARCH_AREA_UPDATE_TIMER: u32 = 0xe0;

    pub const SEARCH_CENTER: u32 = 0xf0;

    pub const SEARCH_FOCAL_POINT: u32 = 0x100;

    pub const SEARCH_LOCATIONS: u32 = 0x110;

    pub const SEARCH_TELEPORT_DOORS: u32 = 0x120;

    pub const CLUSTER_ARRAY: u32 = 0x138;
}
impl CombatTarget {
    pub const LAST_NOTICED_LOCATION: u32 = 0x08;

    pub const LAST_DETECTED_LOCATION: u32 = 0x18;

    pub const LAST_SEEN_LOCATION: u32 = 0x28;

    pub const LAST_ATTACKED_MEMBER_LOCATION: u32 = 0x38;
}
const ACTIVITY: u32 = 0x58;
const ACTIVITY_DURATION: u32 = 0x54;
const ACTIVITY_START_DAY: u32 = 0x4c;
const ACTIVITY_START_HOUR: u32 = 0x50;
const ACTOR_GET_ANIM_GROUP: u32 = 0x0089_7910;
const ACTOR_LIST_OWNER: u32 = 0x011c_95c8;
const ACTOR_PACKAGES_ACTIVE: u32 = 0x011f_1220;
const ACTOR_PROCESS_ME: u32 = 0xbc;
const ALARM_ACTOR_TYPE: u32 = 0x0118_46d4;
const ALARM_PACKAGE_VTABLE: u32 = 0x0109_2bdc;
const ALARM_SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const ALARM_TES_BOUND_OBJECT_TYPE: u32 = 0x0118_3108;
const ALARM_TES_FORM_TYPE: u32 = 0x0118_3028;
const ALARM_TES_OBJECT_REFR_TYPE: u32 = 0x0118_41cc;
const ANIM_MAP_GET_AT: u32 = 0x0049_c390;
const ARRAY_BUFFER: u32 = 0x04;
const ARRAY_VTABLE: u32 = 0x0109_3614;
const AVOID_LIST: u32 = 0x98;
const BAD_HEADER_END_FORMAT: u32 = 0x0101_56a8;
const BAD_HEADER_FORMAT: u32 = 0x0101_5718;
const BED: u32 = 0x37;
const BLOCK_HEADER: u32 = 0x424c_4f4b;
const BLOCK_TAG: u32 = 0x424c_4f4b;
const BLOCK_TOO_BIG: u32 = 0x0101_5318;
const CALENDAR: u32 = 0x011d_e7b8;
const CAST_FROM_FORM: u32 = 0x0118_3028;
const CAST_TO_REFERENCE: u32 = 0x0118_41cc;
const CHAIR: u32 = 0x36;
const CHOICE_SIZE: u32 = 0x10;
const CLEANUP_OWNER: u32 = 0x011c_3f2c;
const CLUSTER_DELAY: u32 = 0x011a_4d30;
const CLUSTER_DISABLE: u32 = 0x011a_4d34;
const CLUSTER_RADIUS: u32 = 0x011a_4d2c;
const COMBAT_MODE: u32 = 0x81;
const COMBAT_PLAN_TITLE: u32 = 0x0108_dc00;
const COMBAT_STATE_CHECK_MOVEMENT: u32 = 0x009a_02a0;
const COST_FORMAT: u32 = 0x0108_dc28;
const COST_LIMIT: u32 = 0x0108_dbf0;
const CRIMES: u32 = 0x80;
const CRIME_AGE_SETTING: u32 = 0x011c_d39c;
const CURRENT_TARGET_MARKER: u32 = 0x40;
const CURRENT_TARGET_OBJECT: u32 = 0x3c;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const DEBUG_PRINT: u32 = 0x005b_5e40;
const DEFAULT_TOTAL_TIME: u32 = 0x0104_e0e8;
const DELAY_CAP: u32 = 0x0101_712c;
const DIALOGUE_MANAGER: u32 = 0x011f_1708;
const ENCOUNTER_ZONE_SWITCH: u32 = 0x011f_1840;
const EVALUATE_POINT: u32 = 0x80;
const FADER_MANAGER: u32 = 0x011d_8804;
const FIND_CLOSEST_POINT_ON_NAVMESH: u32 = 0x006d_6f80;
const FIVE_DOUBLE: u32 = 0x0102_0998;
const FLEE_FRAME: u32 = 0x138;
const FLEE_PACKAGE_VTABLE: u32 = 0x0109_31e4;
const FLEE_PLAYER: u32 = 0x011d_ea3c;
const FLEE_POINT: u32 = 0x84;
const FLEE_SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const FLEE_SOURCE_FILE: u32 = 0x0109_3344;
const FLEE_SUCCEEDED: u32 = 0x94;
const FLEE_TIMER: u32 = 0x90;
const FLEE_ZERO_POINT: u32 = 0x011f_426c;
const FOOD: u32 = 0x35;
const FOUR_DOUBLE: u32 = 0x0101_db80;
const GUARD_RESPOND: u32 = 0x2c;
const HALF_FLOAT: u32 = 0x0101_6248;
const HOURS_PER_DAY: u32 = 0x0103_56d8;
const HUNDRED: u32 = 0x0101_6410;
const HUNDRED_TWENTY_DOUBLE: u32 = 0x0107_18b8;
const IDLE_MARKERS: u32 = 0x38;
const INITIAL_WORLD_STATE: u32 = 0x0108_dc14;
const KNOWN_ACTORS: u32 = 0x1c;
const KNOWS_TARGET: u32 = 0xa8;
const LAST_TIME_CHANGED: u32 = 0x14;
const LISTS_CRIME_ALARM_ACTORS: u32 = 0x0097_19e0;
const LISTS_CRIME_INDEX: u32 = 0x0097_2740;
const LISTS_FACTION_CHECK: u32 = 0x0097_22e0;
const LIST_ADD: u32 = 0x005a_e3d0;
const LIST_CONTAINS: u32 = 0x005f_65d0;
const LIST_REMOVE: u32 = 0x0090_5330;
const LOADED_REFERENCES: u32 = 0x011c_95c8;
const LOCATION: u32 = 0x10;
const LOCATION_TARGET_DISTANCE_SETTING: u32 = 0x011c_f0d8;
const LOS_LOCATION_FRAME: u32 = 0x68;
const LOS_SEARCH_LIMIT: u32 = 0x0108_e060;
const MARK_KNOWN: u32 = 0x0108_019c;
const MARK_NONE: u32 = 0x0101_1584;
const MAX_FLOAT: u32 = 0x0108_d540;
const MEMBER_AT: u32 = 0x006d_ad90;
const MINUS_ONE: u32 = 0x0101_2054;
const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
const MOVE_MODE_1_WALK_MULT: u32 = 0x0101_6088;
const MOVE_MODE_4_RUN_MULT: u32 = 0x0103_20e4;
const MOVE_MODE_FLAGS: u32 = 0x011a_4884;
const NEXT_TIME_TO_CHANGE_LOCATIONS: u32 = 0x1c;
const NEXT_TIME_TO_SCAN_WORLD: u32 = 0x30;
const NINETY: u32 = 0x0102_49d8;
const NINE_TENTHS_DOUBLE: u32 = 0x0106_b9e8;
const NODE_FORMAT: u32 = 0x0108_dc54;
const NODE_SET_ITEM: u32 = 0x0072_6c60;
const ONE_DOUBLE: u32 = 0x0101_2070;
const ONE_MILLION_FLOAT: u32 = 0x0108_cb00;
const OUT_OF_RANGE_DIVISOR_DOUBLE: u32 = 0x0102_f078;
const OVERRUN_END_FORMAT: u32 = 0x0101_54a0;
const OVERRUN_FORMAT: u32 = 0x0101_5588;
const PACKAGE_GET_LOCATION_CELL: u32 = 0x0067_5c20;
const PACKAGE_GET_LOCATION_COORD: u32 = 0x0067_5de0;
const PACKAGE_LOCATION_GET_LOC_REFERENCE: u32 = 0x0067_f390;
const PACKAGE_LOCATION_GET_LOC_TYPE: u32 = 0x0067_8ca0;
const PACKAGE_LOCATION_RADIUS: u32 = 0x0067_6280;
const PATHING_LOCATION_RESOLVE: u32 = 0x006d_d6f0;
const PATH_CHECK_FRAME: u32 = 0x80;
const PATH_PROGRESS_LIMIT: u32 = 0x0106_d508;
const PICKUP_FRAME: u32 = 0x1a0;
const PICKUP_SEARCH_OBJECT: u32 = 0x011f_1a60;
const PICKUP_TARGET_NEAR_DOUBLE: u32 = 0x0108_cb08;
const PLANNER_TITLE: u32 = 0x0108_dc0c;
const PLAYER: u32 = 0x011d_ea3c;
const DEFAULT_ACTIVITY_POINT: u32 = 0x011f_426c;
const POOL_NODE_SIZE: u32 = 0x10;
const POTENTIAL_TARGETS: u32 = 0x20;
const PREV_TARGET_CHANGED_TIME_STAMP: u32 = 0x48;
const PREV_TARGET_OBJECT: u32 = 0x44;
const PRINT: u32 = 0x005b_5e40;
const PRINT_TEXT: u32 = 0x0040_6d00;
const PROCEDURE: u32 = 0x08;
const PROCEDURES_FOR_ACTIVITIES: u32 = 0x011a_5f3c;
const PROCEDURE_DURATION: u32 = 0x0c;
const PROCEDURE_WEIGHT: u32 = 0x5c;
const PROCESS_LISTS: u32 = 0x011e_0e80;
const REFERENCE_GET_MODEL_BOUND_SIZE: u32 = 0x0057_1600;
const REF_FLEE_TO: u32 = 0xa4;
const RESTORE_AMOUNT: u32 = 0x0101_62c0;
const SANDBOX_CALENDAR: u32 = 0x011d_e7b8;
const SANDBOX_FLOAT_MAX: u32 = 0x0101_6970;
const SANDBOX_MINUS_ONE: u32 = 0x0101_2054;
const SANDBOX_PLAYER: u32 = 0x011d_ea3c;
const SANDBOX_SETTING_INT: u32 = 0x0043_d4d0;
const SANDBOX_ZERO: u32 = 0x0101_2060;
const SAVE_DEBUG_SETTING: u32 = 0x011d_e4e8;
const SAVE_END_FORMAT: u32 = 0x0101_536c;
const SAVE_FORMAT: u32 = 0x0101_53a0;
const SAVE_LOGGING_SETTING: u32 = 0x011d_e4e8;
const SCAN_CALLBACK: u32 = 0x009f_5070;
const SCORE: u32 = 0x0064_7b70;
const SCRAP_ALIGNMENT: u32 = 0x010a_2720;
const SCRAP_ALLOCATE: u32 = 0x00aa_54a0;
const SEARCH_AREA_MARGIN: u32 = 0x0102_e430;
const SEARCH_AREA_MOVE_LIMIT: u32 = 0x0101_7a10;
const SEARCH_LOCATION_ELEMENT: u32 = 0x0098_ebc0;
const SEND_MESSAGE: u32 = 0x00fd_f28c;
const NEARBY_DETECTION_SETTING: u32 = 0x011c_cf94;
const DETECTION_LEVEL_SETTING: u32 = 0x011d_13c8;
const SETTING_DEFAULT_DISTANCE: u32 = 0x011c_de98;
const SETTING_DIALOGUE_RANGE: u32 = 0x011c_cf38;
const SETTING_FLOAT: u32 = 0x0040_3e20;
const SETTING_NO_DETECTION: u32 = 0x011d_fc70;
const SETTING_NO_MOVEMENT: u32 = 0x011d_fb88;
const SETTING_PREVIOUS_TARGET_SECONDS: u32 = 0x011c_db3c;
const SETTING_RADIUS: u32 = 0x011c_d3f0;
const SETTING_SCAN_DELAY_A: u32 = 0x011c_df60;
const SETTING_SCAN_DELAY_B: u32 = 0x011c_d0a4;
const SETTING_SPLIT_UPDATE: u32 = 0x011c_3ea4;
const SETTING_THREADED: u32 = 0x011d_fb68;
const SHOULD_PICK_NEW_PROCEDURE: u32 = 0x34;
const SHOW_WINDOW: u32 = 0x00fd_f288;
const SIXTY_FOUR: u32 = 0x0101_e6ec;
const SIZE_END_FORMAT: u32 = 0x0101_2c78;
const SIZE_FORMAT: u32 = 0x0101_2cb0;
const SOURCE_FILE: u32 = 0x0109_2b94;
const SPECIAL_BASE_A: u32 = 0x011c_a248;
const SPECIAL_BASE_B: u32 = 0x011c_a244;
const START_FORMAT: u32 = 0x0108_dc44;
const STATE: u32 = 0x04;
const STATE_COMBAT_MANAGER: u32 = 0x011f_1958;
const STATE_MAX_FLOAT: u32 = 0x0108_df70;
const STATE_MINUS_ONE: u32 = 0x0101_2054;
const STATE_ZERO_DOUBLE: u32 = 0x0101_2060;
const STRATEGY_DELAY: u32 = 0x0101_712c;
const TARGET_AT: u32 = 0x0096_a2b0;
const TASKS_OBJECT: u32 = 0x011d_e45c;
const TASKS_PLAYER_CHARACTER: u32 = 0x011d_ea3c;
const TASKS_PROCESS_LISTS: u32 = 0x011e_0e80;
const TASKS_ZERO: u32 = 0x0101_2060;
const TASK_RING: u32 = 0x011d_fb98;
const TASK_SCALE_OBJECT: u32 = 0x011f_6394;
const TELEPORT_DOOR: u32 = 0xa0;
const TES_FACTION_TYPE: u32 = 0x0118_4704;
const THOUSAND: u32 = 0x0101_7b70;
const THREAD_MANAGER: u32 = 0x011d_fc24;
const THREE_DOUBLE: u32 = 0x0102_1928;
const TIMER: u32 = 0x011f_6394;
const TIME_STAMP_AGE: u32 = 0x0043_5e00;
const TOTAL_TIME: u32 = 0x18;
const TREE_INSERT_ITEM: u32 = 0x1100;
const TREE_ITEM_MASK: u32 = 0x27;
const TREE_LAST: u32 = 0xffff_0002;
const TREE_ROOT: u32 = 0xffff_0000;
const TWENTY: u32 = 0x0101_7868;
const TWENTY_DOUBLE: u32 = 0x0102_fc70;
const TWO_AND_QUARTER_DOUBLE: u32 = 0x0108_d6e8;
const TWO_FLOAT: u32 = 0x0101_62c0;
const TYPE_ACTOR: u32 = 0x0118_46d4;
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
const UNDERRUN_END_FORMAT: u32 = 0x0101_5440;
const UNDERRUN_FORMAT: u32 = 0x0101_5500;
const UPDATE_WINDOW: u32 = 0x00fd_f284;
const USE_HORSE: u32 = 0xa9;
const VSLOT_IS_ACTOR: u32 = 0x100;
const WORLD_LOCATION_GET_CELL_OR_WORLD: u32 = 0x0052_7990;
const WORLD_STATE_IS_TRUE: u32 = 0x009a_adc0;
const ZERO_POINT: u32 = 0x011f_426c;

struct PickupSearch {
    state_attacker: u32,
    own: u32,
    melee: u8,
    threshold: u32,
    near: u32,
    far: u32,
    best_value: u32,
    best_distance: u32,
    best: u32,
    best_form: u32,
    container: u32,
    container_ammo: u32,
}
fn activity_end(e: &mut Engine, base: u32) -> (u32, u32) {
    let mut day = e.mem.u32(base + ACTIVITY_START_DAY);
    let start = x87_load32(e.mem.u32(base + ACTIVITY_START_HOUR));
    let mut end = x87_store32(x87_add(start, x87_m32(e.mem.u32(base + ACTIVITY_DURATION))));
    let hours_per_day: f64 = e.global(HOURS_PER_DAY);

    while x87_load32(end) >= hours_per_day {
        end = x87_store32(x87_sub(x87_load32(end), hours_per_day));
        day = day.wrapping_add(1);
    }
    (day, end)
}

fn actor_at(e: &mut Engine, index: u32) -> u32 {
    let list = actor_list(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0096_8670,
        crate::dispatch::refs::array_item(e, crate::word_as(list), crate::word_as(index))
    )
}

fn actor_count(e: &mut Engine) -> u32 {
    let list = actor_list(e);
    engine_core::typed_call!(
        crate::process::FAMILY,
        0x005b_e5c0,
        crate::process::array::level_tail(e, crate::word_as(list), 0u32)
    )
}

fn actor_list(e: &mut Engine) -> u32 {
    engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, TASKS_PROCESS_LISTS)
    )
}

fn add_choice(e: &mut Engine, data: u32, target: u32, procedure: u32) {
    e.with_stack(CHOICE_SIZE, |e, item| {
        let item = e
            .call(
                0x009f_3800,
                &engine_core::args![item, Ptr::<()>::new(target), procedure, 1u32],
            )
            .ptr();
        typed_call!(crate::ai::FAMILY, 0x009f_6340, crate::ai::combat_coordination::add_array_choice(e, Ptr::new(data + POTENTIAL_TARGETS), item); inline);
    });
}

fn array_count<T>(e: &mut Engine, array: Ptr<T>) -> u32 {
    if array.addr() == 0 {
        0
    } else {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
    }
}

fn build_path(e: &mut Engine, this: Ptr<CombatState>, request: u32) {
    e.with_stack(8, |e, slots| {
        let request_slot = slots.addr();
        let queue_slot = slots.addr() + 4;
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_bf30,
            crate::pathing::path_holders::holder_copy(
                e,
                crate::word_as(queue_slot),
                crate::word_as(member(this, 0x224))
            )
        );
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(request_slot),
                crate::word_as(request)
            )
        );
        let manager = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_d0b0,
            crate::forms::actor_base_data::path_manager_instance(e)
        );
        let request_word = e.mem.u32(request_slot);
        let queue_word = e.mem.u32(queue_slot);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_b9d0,
            crate::pathing::manager_tasks::fn_006eb9d0(
                e,
                crate::word_as(manager),
                crate::word_as(request_word),
                crate::word_as(queue_word),
                crate::word_as(1u32)
            )
        );
    });
}

fn calendar_stamp(e: &mut Engine) -> u32 {
    let month = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_7d20,
        crate::save::calendar::calendar_get_month(e, crate::word_as(CALENDAR))
    ))
    .u32()
        << 9;
    let day = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0086_7d60,
        super::middle_low_process::calendar_day(e, crate::word_as(CALENDAR))
    ))
    .u8() as i8 as i32 as u32;
    let year = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_7c60,
        crate::save::calendar::fn_00867c60(e, crate::word_as(CALENDAR))
    ))
    .u32()
        << 13;
    month | day | year
}

fn cast(e: &mut Engine, form: u32, target: u32) -> u32 {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(ALARM_TES_FORM_TYPE),
            crate::word_as(target),
            0u32
        )
    )
}

fn cast_loaded(e: &mut Engine, id: u32, to: u32) -> u32 {
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(to),
            0u32
        )
    )
}

fn centre_from_locations(e: &mut Engine, this: Ptr<CombatGroup>, locations: u32, radii: Ptr) {
    let centre_field = this.byte_add(CombatGroup::SEARCH_CENTER);
    let focal_field = this.byte_add(CombatGroup::SEARCH_FOCAL_POINT);
    let mut best_score = -e.global::<f32>(MAX_FLOAT);
    if locations <= 1 {
        let location = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_8770,
            crate::ai::run_00988750::fn_00988770(e, crate::word_as(this), crate::word_as(0u32))
        ))
        .ptr::<CombatSearchLocation>();
        let _ = {
            let parameters = args![location];
            e.inline_helper().call(0x0098_5bb0, &parameters).f32()
        };
        copy_location(e, centre_field, location.cast());
        let point = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, location));
        copy_point(e, focal_field, point);
        {
            let parameters = args![this, location.cast::<()>(), radii, radii.byte_add(4)];
            e.inline_helper().call(0x0098_b070, &parameters);
        };
        let smaller = e.mem.f32(radii.addr());
        e.set(this, CombatGroup::fSearchRadius, smaller);
        return;
    }
    let mut best_index = 0u32;
    for index in 0..locations {
        let location = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_8770,
            crate::ai::run_00988750::fn_00988770(e, crate::word_as(this), crate::word_as(index))
        ))
        .ptr::<CombatSearchLocation>();
        let score = {
            let parameters = args![location];
            e.inline_helper().call(0x0098_5bb0, &parameters).f32()
        };
        if best_score < score {
            best_score = score;
            best_index = index;
        }
    }
    let best = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0098_8770,
        crate::ai::run_00988750::fn_00988770(e, crate::word_as(this), crate::word_as(best_index))
    ))
    .ptr::<CombatSearchLocation>();
    e.with_stack(0x10, |e, centre| {
        copy_point(e, centre, ZERO_POINT);
        let mut total = 0.0f32;
        {
            let parameters = args![this, best.cast::<()>(), radii, radii.byte_add(4)];
            e.inline_helper().call(0x0098_b070, &parameters);
        };
        let larger = e.mem.f32(radii.addr() + 4);
        let larger_squared = (x87_step(larger as f64) * larger as f64).value();
        for index in 0..locations {
            let location = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0098_8770,
                crate::ai::run_00988750::fn_00988770(
                    e,
                    crate::word_as(this),
                    crate::word_as(index)
                )
            ))
            .ptr::<CombatSearchLocation>();
            let squared = f64::from(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x00527a40,
                crate::forms::forms_016::bgs_world_location_get_distance_squared(
                    e,
                    crate::word_as(best),
                    crate::word_as(location)
                )
            ));
            if larger_squared < squared {
                continue;
            }
            let score = {
                let parameters = args![location];
                e.inline_helper().call(0x0098_5bb0, &parameters).f32()
            };
            e.with_stack(0xc, |e, scaled| {
                let point = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, location));
                let result = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_bb20,
                    crate::dispatch::math::times(
                        e,
                        crate::word_as(point),
                        crate::word_as(scaled),
                        crate::word_as(score)
                    )
                )
                .addr();
                engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x0063_c8a0,
                    crate::pathing::point::add_to(
                        e,
                        crate::word_as(centre),
                        crate::word_as(result)
                    )
                );
            });
            total = to_float(f64::from(total) + f64::from(score));
        }
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_41c0,
            crate::animation::anim_object::vector_scale_inverse(
                e,
                crate::word_as(centre),
                crate::word_as(total)
            )
        );
        let space = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, best));
        {
            let parameters = args![centre_field, centre, space];
            e.inline_helper().call(0x0098_9010, &parameters);
        };
    });
    let point = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, best));
    copy_point(e, focal_field, point);
    let mut farthest = 0.0f32;
    let larger = e.mem.f32(radii.addr() + 4);
    let larger_squared = (x87_step(larger as f64) * larger as f64).value();
    for index in 0..locations {
        let location = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_8770,
            crate::ai::run_00988750::fn_00988770(e, crate::word_as(this), crate::word_as(index))
        ))
        .ptr::<CombatSearchLocation>();
        if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, location))
            != typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, centre_field))
        {
            continue;
        }
        let squared = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x00527a40,
            crate::forms::forms_016::bgs_world_location_get_distance_squared(
                e,
                crate::word_as(centre_field),
                crate::word_as(location)
            )
        );
        if farthest < squared {
            farthest = squared;
            if farthest as f64 > larger_squared {
                break;
            }
        }
    }
    finish_radius(e, this, farthest, radii);
}

fn centre_from_members(e: &mut Engine, this: Ptr<CombatGroup>, radii: Ptr) {
    let centre_field = this.byte_add(CombatGroup::SEARCH_CENTER);
    let focal_field = this.byte_add(CombatGroup::SEARCH_FOCAL_POINT);
    let members = engine_core::typed_call!(
        super::FAMILY,
        0x0099_0890,
        super::methods::bs_simple_array_get_offset(e, crate::word_as(this))
    );
    if members <= 1 {
        let actor = engine_core::typed_call!(
            super::FAMILY,
            0x0090_3600,
            super::methods::highprocess_query_offset(e, crate::word_as(this), 0u32)
        );
        e.with_stack(0x10, |e, location| {
            let world = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5650,
                crate::cell_refs::operations::tes_object_refr_get_world_location(
                    e,
                    crate::word_as(actor),
                    crate::word_as(location)
                )
            ))
            .ptr::<()>();
            copy_location(e, centre_field, world);
        });
        let point = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, centre_field));
        copy_point(e, focal_field, point);
        {
            let parameters = args![this, centre_field, radii, radii.byte_add(4)];
            e.inline_helper().call(0x0098_b070, &parameters);
        };
        let smaller = e.mem.f32(radii.addr());
        e.set(this, CombatGroup::fSearchRadius, smaller);
        return;
    }
    let mut best_type = 4i32;
    let mut best_actor = 0u32;
    for index in 0..members {
        let actor = engine_core::typed_call!(
            super::FAMILY,
            0x0090_3600,
            super::methods::highprocess_query_offset(
                e,
                crate::word_as(this),
                crate::word_as(index)
            )
        );
        let process_type = engine_core::typed_call!(
            super::FAMILY,
            0x0093_1850,
            super::mobile_object::current_process_type(e, crate::word_as(actor))
        );
        if process_type < best_type {
            best_type = process_type;
            best_actor = actor;
        }
    }
    e.with_stack(0x20, |e, frame| {
        let best_location = frame;
        let location = frame.byte_add(0x10);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5650,
            crate::cell_refs::operations::tes_object_refr_get_world_location(
                e,
                crate::word_as(best_actor),
                crate::word_as(best_location)
            )
        );
        e.with_stack(0x10, |e, centre| {
            copy_point(e, centre, ZERO_POINT);
            let mut inside = 0u32;
            {
                let parameters = args![this, best_location, radii, radii.byte_add(4)];
                e.inline_helper().call(0x0098_b070, &parameters);
            };
            let larger = e.mem.f32(radii.addr() + 4);
            let larger_squared = (x87_step(larger as f64) * larger as f64).value();
            for index in 0..members {
                let actor = engine_core::typed_call!(
                    super::FAMILY,
                    0x0090_3600,
                    super::methods::highprocess_query_offset(
                        e,
                        crate::word_as(this),
                        crate::word_as(index)
                    )
                );
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5650,
                    crate::cell_refs::operations::tes_object_refr_get_world_location(
                        e,
                        crate::word_as(actor),
                        crate::word_as(location)
                    )
                );
                let squared = f64::from(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x00527a40,
                    crate::forms::forms_016::bgs_world_location_get_distance_squared(
                        e,
                        crate::word_as(best_location),
                        crate::word_as(location)
                    )
                ));
                if larger_squared < squared {
                    continue;
                }
                let point = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, location));
                engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x0063_c8a0,
                    crate::pathing::point::add_to(e, crate::word_as(centre), crate::word_as(point))
                );
                inside += 1;
            }
            engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0049_41c0,
                crate::animation::anim_object::vector_scale_inverse(
                    e,
                    crate::word_as(centre),
                    inside as f32
                )
            );
            let space = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, best_location));
            {
                let parameters = args![centre_field, centre, space];
                e.inline_helper().call(0x0098_9010, &parameters);
            };
        });
        let point = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, best_location));
        copy_point(e, focal_field, point);
        let mut farthest = 0.0f32;
        let larger = e.mem.f32(radii.addr() + 4);
        let larger_squared = (x87_step(larger as f64) * larger as f64).value();
        for index in 0..members {
            let actor = engine_core::typed_call!(
                super::FAMILY,
                0x0090_3600,
                super::methods::highprocess_query_offset(
                    e,
                    crate::word_as(this),
                    crate::word_as(index)
                )
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5650,
                crate::cell_refs::operations::tes_object_refr_get_world_location(
                    e,
                    crate::word_as(actor),
                    crate::word_as(location)
                )
            );
            if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, location))
                != typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, centre_field))
            {
                continue;
            }
            let squared = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x00527a40,
                crate::forms::forms_016::bgs_world_location_get_distance_squared(
                    e,
                    crate::word_as(centre_field),
                    crate::word_as(location)
                )
            );
            if farthest < squared {
                farthest = squared;
                if farthest as f64 > larger_squared {
                    break;
                }
            }
        }
        finish_radius(e, this, farthest, radii);
    });
}

fn check_load_block(e: &mut Engine, start: u32, length: u16) {
    let manager = flee_save_load_game(e);
    let now = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(manager))
    );
    let manager = flee_save_load_game(e);
    let record = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_d3c0,
        crate::forms::fields::read_u32_at_84(e, crate::word_as(manager))
    );
    let end = u32::from(length).wrapping_add(start);
    if record != 0 {
        let id = e.mem.u32(record);
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        );
        let (format, amount) = if now > end {
            (0x0101_5588u32, now.wrapping_sub(end))
        } else if now < end {
            (0x0101_5500, end.wrapping_sub(now))
        } else {
            return;
        };
        let flags = e.mem.u32(record.wrapping_add(5));
        let version = u32::from(e.mem.u8(record.wrapping_add(9)));
        let name = e.vcall(form, 0x130, &args![]).u32();
        let id = e.mem.u32(record);
        e.call(
            PRINT,
            &args![
                format,
                amount,
                FLEE_SOURCE_FILE,
                0x29au32,
                id,
                name,
                version,
                flags
            ],
        );
    } else {
        let (format, amount) = if now > end {
            (0x0101_54a0u32, now.wrapping_sub(end))
        } else if now < end {
            (0x0101_5440, end.wrapping_sub(now))
        } else {
            return;
        };
        let manager = flee_save_load_game(e);
        let version = u32::from(engine_core::typed_call!(
            super::FAMILY,
            0x008d_f040,
            super::fields::highprocess_read_u8_at_80(e, crate::word_as(manager))
        ));
        e.call(
            PRINT,
            &args![format, amount, FLEE_SOURCE_FILE, 0x29au32, version],
        );
    }
}

fn consider_pickup(
    e: &mut Engine,
    this: Ptr<CombatState>,
    search: &mut PickupSearch,
    frame: Ptr,
    reference_slot: u32,
    item_slot: u32,
) {
    let local = |k: u32| frame.addr() + PICKUP_FRAME - k;
    let reference = e.mem.u32(reference_slot);
    let item = e.mem.u32(item_slot);
    let health = if item != 0 {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_cdb0,
            crate::forms::component_queries::item_change_get_item_health(
                e,
                crate::word_as(item),
                crate::word_as(0u32)
            )
        ; words item, 0u32))
        .f64()
    } else {
        let extra = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(reference)
            )
        );
        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_86f0, crate::extra_data::access::health(e, crate::word_as(extra)); registers extra).f64()
    };
    let health = x87_quiet_bits(x87_store32(health));
    let reference = e.mem.u32(reference_slot);
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_7ba0,
        crate::forms::fields::test_bit_23_at_8(e, crate::word_as(reference))
    ) {
        return;
    }
    let zero: f64 = e.global(STATE_ZERO_DOUBLE);
    if x87_load32(health) == zero {
        return;
    }
    let item = e.mem.u32(item_slot);
    let form = if item != 0 {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item))
    } else {
        let reference = e.mem.u32(reference_slot);
        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference))
    };
    let mut fraction = 1.0f32.to_bits();
    let minus_one: f64 = e.global(MINUS_ONE_DOUBLE);
    if x87_load32(health) != minus_one {
        let full = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_73d0,
            crate::forms::methods::tes_health_form_get_form_health(e, crate::word_as(form))
        );
        fraction = x87_store32(x87_div(x87_m32(health), f64::from(full)));
    }
    let controller = state_controller(e, this);
    let source = engine_core::typed_call!(
        super::FAMILY,
        0x0098_0070,
        super::fields::combatcontroller_read_u32_at_f4(e, crate::word_as(controller))
    );
    let mut dps = x87_store32(
        {
            let arg0 = search.state_attacker;
            let arg1 = x87_quiet_bits(fraction);
            engine_core::typed_call!(crate::forms::FAMILY, 0x0064_6060, crate::forms::impact_records::combat_rating(e, crate::word_as(arg0), crate::word_as(form), crate::word_as(arg1), crate::word_as(source), crate::word_as(0u32), crate::word_as(0u32)); registers arg0, form, arg1, source, 0u32, 0u32)
        }
        .f64(),
    );
    if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0064_50c0,
        crate::game_update::readers::is_melee(e, crate::word_as(form))
    ) {
        let bonus = setting_value_address(e, 0x011c_f0c8);
        dps = x87_store32(x87_mul(x87_load32(dps), x87_m32(e.mem.u32(bonus))));
    }
    if x87_load32(search.threshold) >= x87_load32(dps) {
        return;
    }
    if search.melee != 0
        && !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004c_0c30,
            crate::forms::component_queries::inventorychanges_get_weapon_type(
                e,
                crate::word_as(form)
            )
        ))
        .bool()
    {
        return;
    }
    if !e
        .call(0x008b_c9d0, &args![search.state_attacker, form, 0u32])
        .bool()
    {
        return;
    }
    let reach_squared = if x87_load32(search.threshold) <= zero {
        x87_store32(x87_mul(x87_load32(search.far), x87_m32(search.far)))
    } else {
        let ratio = x87_store32(x87_div(x87_load32(dps), x87_m32(search.threshold)));
        let cap = setting_bits(e, 0x011c_e7fc);
        let ratio = x87_store32(
            engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_ebd0, crate::draw_f::helpers::float_min(e, crate::word_as(x87_quiet_bits(ratio)), crate::word_as(cap)); registers x87_quiet_bits(ratio), cap)
                .f64(),
        );
        let one: f64 = e.global(ONE_DOUBLE);
        let numerator = x87_sub(x87_load32(ratio), one);
        let cap = setting_value_address(e, 0x011c_e7fc);
        let denominator = x87_sub(x87_load32(e.mem.u32(cap)), one);
        let t = x87_store32(x87_div(numerator, denominator));
        let reach = x87_store32(x87_add(
            x87_mul(
                x87_sub(x87_load32(search.far), x87_m32(search.near)),
                x87_m32(t),
            ),
            x87_m32(search.near),
        ));
        x87_store32(x87_mul(x87_load32(reach), x87_m32(reach)))
    };
    let reference = e.mem.u32(reference_slot);
    let theirs = local(0xe4);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5650,
        crate::cell_refs::operations::tes_object_refr_get_world_location(
            e,
            crate::word_as(reference),
            crate::word_as(theirs)
        )
    );
    let mut distance = x87_store32(f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x00527a40,
        crate::forms::forms_016::bgs_world_location_get_distance_squared(
            e,
            crate::word_as(theirs),
            crate::word_as(search.own)
        )
    )));
    if x87_load32(reach_squared) <= x87_load32(distance) {
        return;
    }
    if !{
        let parameters = args![this, theirs, 1, 0];
        e.inline_helper().call(0x009a_02a0, &parameters).bool()
    } {
        return;
    }
    let reference = e.mem.u32(reference_slot);
    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference)) != 0 {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(base)); registers base).u32() == 0x1b
            && typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference)) != 0
        {
            if engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_9160, crate::cell_refs::components::tes_object_refr_get_lock(e, crate::word_as(reference))) != 0 {
                let lock = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_9160, crate::cell_refs::components::tes_object_refr_get_lock(e, crate::word_as(reference)));
                if engine_core::typed_call!(crate::forms::FAMILY, 0x0050_21a0, crate::forms::unplaced_a_004::flag_bit_0_at_8(e, crate::word_as(lock))) {
                    return;
                }
            }
            if engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_7790, crate::cell_refs::refr_ownership::owner(e, crate::word_as(reference))) != 0
                && !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_85e0, crate::cell_refs::scene_effects::tes_object_refr_is_an_owner(e, crate::word_as(reference), crate::word_as(search.state_attacker), crate::word_as(1u32)); registers reference, search.state_attacker, 1u32)).bool()
            {
                return;
            }
        }
    }
    let mut container = 0u32;
    let mut has_ammo = 1u8;
    let ammo = e
        .call(0x0052_5980, &args![form, search.state_attacker])
        .u32();
    if ammo != 0 {
        has_ammo = 0;
        if e.mem.u32(item_slot) == 0 {
            let reference = e.mem.u32(reference_slot);
            let extra = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(reference)
                )
            );
            if engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_eb40,
                crate::extra_data::more_setters::ammo(e, crate::word_as(extra))
            ) != 0
            {
                has_ammo = 1;
            }
        }
        if has_ammo == 0
            && engine_core::typed_call!(
                super::FAMILY,
                0x0057_5610,
                super::actor_core::item_count_in_container(
                    e,
                    crate::word_as(search.state_attacker),
                    crate::word_as(ammo)
                )
            ) != 0
        {
            has_ammo = 1;
        }
        if has_ammo == 0 && e.mem.u32(item_slot) != 0 {
            let reference = e.mem.u32(reference_slot);
            if engine_core::typed_call!(
                super::FAMILY,
                0x0057_5610,
                super::actor_core::item_count_in_container(
                    e,
                    crate::word_as(reference),
                    crate::word_as(ammo)
                )
            ) != 0
            {
                has_ammo = 1;
                container = e.mem.u32(reference_slot);
            }
        }
        if has_ammo == 0 {
            let mut nearest = constant_bits(e, STATE_MAX_FLOAT);
            let reference = e.mem.u32(reference_slot);
            let source = e.vcall(reference, 0x1f4, &args![]).u32();
            crate::dispatch::copy_words(e, source, local(0x10c), 3);
            let iterator = local(0x150);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0052_72d0,
                crate::dispatch::loaded_refs::iterator_new_for_form(
                    e,
                    crate::word_as(iterator),
                    crate::word_as(ammo),
                    crate::word_as(search.state_attacker)
                )
            );
            let other_slot = local(0x114);
            let other_item = local(0x118);
            e.mem.set_u32(other_slot, 0);
            e.mem.set_u32(other_item, 0);
            let references: u32 = e.global(LOADED_REFERENCES);
            while e
                .call(
                    0x0052_73c0,
                    &args![references, iterator, other_slot, other_item, 3u32],
                )
                .bool()
            {
                let other = e.mem.u32(other_slot);
                let place = local(0x164);
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5650,
                    crate::cell_refs::operations::tes_object_refr_get_world_location(
                        e,
                        crate::word_as(other),
                        crate::word_as(place)
                    )
                );
                let first = f64::from(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x00527a40,
                    crate::forms::forms_016::bgs_world_location_get_distance_squared(
                        e,
                        crate::word_as(place),
                        crate::word_as(search.own)
                    )
                ));
                let second = f64::from(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x00527a40,
                    crate::forms::forms_016::bgs_world_location_get_distance_squared(
                        e,
                        crate::word_as(place),
                        crate::word_as(theirs)
                    )
                ));
                let sum = x87_store32(x87_add(second, first));
                if x87_load32(reach_squared) < x87_load32(sum) {
                    continue;
                }
                if x87_load32(nearest) < x87_load32(sum) {
                    continue;
                }
                if !{
                    let parameters = args![this, place, 1, 0];
                    e.inline_helper().call(0x009a_02a0, &parameters).bool()
                } {
                    continue;
                }
                container = e.mem.u32(other_slot);
                nearest = x87_quiet_bits(sum);
                distance = x87_quiet_bits(sum);
                has_ammo = 1;
            }
            engine_core::typed_call!(
                super::FAMILY,
                0x0093_e510,
                super::lifecycle::playercharacter_invoke_field_1c(e, crate::word_as(iterator))
            );
        }
    }
    if has_ammo == 0 {
        return;
    }
    let root = engine_core::typed_call!(crate::pathing::FAMILY, 0x0045_79e0, crate::pathing::point::root_of(e, crate::word_as(x87_quiet_bits(distance))); registers x87_quiet_bits(distance)).f64();
    let floor = constant_bits(e, SIXTY_FOUR);
    let range = x87_store32(engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(x87_store32(root)), crate::word_as(floor)); registers x87_store32(root), floor).f64());
    let weight: f64 = e.global(OUT_OF_RANGE_DIVISOR_DOUBLE);
    let value = x87_store32(x87_div(x87_mul(x87_load32(dps), weight), x87_m32(range)));
    let better = if x87_load32(search.best_value) < x87_load32(value) {
        true
    } else {
        x87_load32(search.best_value) == x87_load32(value)
            && x87_load32(search.best_distance) > x87_load32(distance)
    };
    if better {
        search.best_value = x87_quiet_bits(value);
        search.best_distance = x87_quiet_bits(distance);
        search.best = e.mem.u32(reference_slot);
        search.best_form = if search.best != 0 { form } else { 0 };
        search.container = container;
        search.container_ammo = if container != 0 { ammo } else { 0 };
    }
}

pub(crate) fn constant_bits(e: &Engine, addr: u32) -> u32 {
    x87_quiet_bits(e.global::<u32>(addr))
}

fn detect_against_player(e: &mut Engine, actor: Ptr, distance: f32, delay: f32) {
    e.vcall(actor.addr(), 0x2b0, &args![delay]);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    if !e.vcall(process, 0x70, &args![actor]).bool() {
        return;
    }

    e.with_stack(8, |e, locals| {
        let flag_a = locals.addr();
        let flag_b = locals.addr() + 1;
        let attack_state = locals.addr() + 4;
        e.mem.set_u8(flag_a, 0);
        let sneaking = engine_core::typed_call!(crate::ai_queries::FAMILY, 0x0049_3bb0, crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor)));
        e.mem.set_u8(flag_b, 0);
        let player = player_character(e);
        let level = e
            .call(
                0x008a_0d10,
                &args![player, 1u32, actor, flag_a, sneaking, 0u32, 0u32, flag_b],
            )
            .i32();
        let mut hostile = false;
        e.mem.set_u32(attack_state, 0);

        let player = player_character(e);
        if engine_core::typed_call!(crate::ai::FAMILY,0x008b_06d0,crate::ai::actor_reactions::should_attack_actor(e,crate::word_as(actor),crate::word_as(player),false,crate::word_as(attack_state),false))
            || {
                let player = player_character(e);
                engine_core::typed_call!(super::FAMILY, 0x008b_c700, super::actor_p6b::in_combat_with_actor(e, crate::word_as(actor), crate::word_as(player)))
            }
        {
            hostile = true;
        } else if e.mem.u32(attack_state) <= 1 {
            let extra = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_81e0, crate::extra_data::access::save_form(e, crate::word_as(actor))) + 0x90;
            if (engine_core::typed_call!(crate::interface::FAMILY, 0x0070_5cf0, crate::interface::interface_cpp_p2::fn_00705cf0(e, crate::word_as(extra))) != 0) {
                let extra = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_81e0, crate::extra_data::access::save_form(e, crate::word_as(actor))) + 0x90;
                if engine_core::typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(extra))) != 0 {
                    hostile = true;
                }
            }
        }
        let near_setting = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3e20, crate::game_update::readers::setting_float(e, crate::word_as(NEARBY_DETECTION_SETTING)));
        if e.mem.f32(near_setting) > distance {
            engine_core::typed_call!(super::FAMILY, 0x0096_e3c0, super::process_lists::insert_close_to_player(e, crate::word_as(TASKS_PROCESS_LISTS), crate::word_as(actor)));
        }
        let level_setting = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3e20, crate::game_update::readers::setting_float(e, crate::word_as(DETECTION_LEVEL_SETTING)));
        let player = player_character(e);
        if e.mem.f32(level_setting) as f64 <= level as f64 {
            engine_core::typed_call!(super::FAMILY, 0x0096_6f20, super::playercharacter_p3::fn_00966f20(e, crate::word_as(player), crate::word_as(actor), crate::word_as(hostile), 0u8); words player, actor, hostile, 0u32);
        } else if e.mem.u8(flag_b) != 0 || e.mem.u8(flag_a) != 0 {
            engine_core::typed_call!(super::FAMILY, 0x0096_6f20, super::playercharacter_p3::fn_00966f20(e, crate::word_as(player), crate::word_as(actor), crate::word_as(hostile), 1u8); words player, actor, hostile, 1u32);
        } else {
            engine_core::typed_call!(super::FAMILY, 0x0096_7350, super::playercharacter_p3::player_character_remove_perceived_actor(e, crate::word_as(player), crate::word_as(actor)));
        }
    });
}

fn feed_members_to_grid(e: &mut Engine, this: Ptr<CombatGroup>) {
    let grid_slot = this.byte_add(CombatGroup::spPathingLOSGridMap.off);
    let members = engine_core::typed_call!(
        super::FAMILY,
        0x0099_0890,
        super::methods::bs_simple_array_get_offset(e, crate::word_as(this))
    );
    e.with_stack(0x14, |e, locations| {
        engine_core::typed_call!(crate::ai::FAMILY, 0x0098_f5f0, crate::ai::combat_groups::combatgroup_construct(e, crate::word_as(locations), crate::word_as(members), crate::word_as(0u32), crate::word_as(0u32)));
        e.with_stack(0x14, |e, angles| {
            engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_b680, crate::pathing::path_arrays::scrap_float_array_new(e, crate::word_as(angles), crate::word_as(members), 0u32, 0u32));
            for index in 0..members {
                let actor = engine_core::typed_call!(super::FAMILY, 0x0090_3600, super::methods::highprocess_query_offset(e, crate::word_as(this), crate::word_as(index)));
                let space = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5ca0, crate::cell_refs::components::tes_object_refr_get_space(e, crate::word_as(actor)));
                let centre_space = typed_call!(
                    leaf::FAMILY,
                    0x0084_e3a0,
                    leaf::word_at_c(e, this.byte_add(CombatGroup::SEARCH_CENTER))
                );
                if space != centre_space {
                    continue;
                }
                e.with_stack(0x28, |e, location| {
                    engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_cd70, crate::pathing::location::new_from_reference(e, crate::word_as(location), crate::word_as(actor)));
                    if engine_core::typed_call!(super::FAMILY, 0x0098_ad70, super::methods::combatgroup_get_offset(e, crate::word_as(location))) {
                        engine_core::typed_call!(crate::pathing::FAMILY, 0x006c_f1b0, crate::pathing::pathbuilder::location_array_add(e, crate::word_as(locations), crate::word_as(location)));
                        let heading = e.vcall(actor, 0x2bc, &args![0u32]).f32();
                        let clamped = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_1480, crate::forms::inventory_updates::clamp_angle(e, crate::word_as(heading)))).f32();
                        e.with_stack(4, |e, value| {
                            e.mem.set_f32(value.addr(), clamped);
                            engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_c320, crate::pathing::arrays::push_float(e, crate::word_as(angles), crate::word_as(value)));
                        });
                    }
                    engine_core::typed_call!(crate::forms::FAMILY, 0x004f_f7e0, crate::forms::fields::write_save_game_vtable(e, crate::word_as(location)));
                });
            }
            if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, locations)) != 0 {
                let grid = ni_pointer_get(e, grid_slot);
                let before = engine_core::typed_call!(super::FAMILY, 0x004a_7bd0, super::records::virtual_actor_path_handler_get_distance_traveled(e, crate::word_as(grid)));
                engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_7ca0, crate::pathing::pathfind::refresh_los_grid_map(e, crate::word_as(grid_slot), crate::word_as(locations), crate::word_as(angles)));
                let grid = ni_pointer_get(e, grid_slot);
                let after = engine_core::typed_call!(super::FAMILY, 0x004a_7bd0, super::records::virtual_actor_path_handler_get_distance_traveled(e, crate::word_as(grid)); registers grid).f64();
                if before as f64 != after {
                    e.set(this, CombatGroup::bUpdateSearchDebugGeometry, true);
                }
            }
            engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_b740, crate::pathing::path_arrays::scrap_float_array_drop(e, crate::word_as(angles)));
        });
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006f_2bb0,
            crate::pathing::unplaced_a_012::location_scrap_array_dtor(e, crate::word_as(locations))
        );
    });
}

fn finish_block(e: &mut Engine, length_at: u32, line: u32) {
    if !uses_blocks(e) {
        return;
    }
    let now = write_position(e);
    if now > length_at.wrapping_add(0xffff) {
        e.call(DEBUG_PRINT, &args![BLOCK_TOO_BIG, SOURCE_FILE, line]);
    }
    e.mem
        .set_u16(length_at, crate::word_as(now.wrapping_sub(length_at)));
}

fn finish_radius(e: &mut Engine, this: Ptr<CombatGroup>, farthest: f32, radii: Ptr) {
    let smaller = e.mem.f32(radii.addr());
    let larger = e.mem.f32(radii.addr() + 4);
    if farthest as f64 > (x87_step(larger as f64) * larger as f64).value() {
        e.set(this, CombatGroup::fSearchRadius, larger);
        return;
    }
    let root = engine_core::typed_call!(crate::pathing::FAMILY, 0x0045_79e0, crate::pathing::point::root_of(e, crate::word_as(farthest)); registers farthest).f64();
    let padding = float_setting(e, 0x011c_e7b0);
    let radius = (x87_step(f64::from(padding)) + root).single();
    e.set(this, CombatGroup::fSearchRadius, radius);
    let radius = e.get(this, CombatGroup::fSearchRadius);
    let limited = engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_ebd0,
        crate::draw_f::helpers::float_min(e, crate::word_as(radius), crate::word_as(larger))
    );
    e.set(this, CombatGroup::fSearchRadius, limited);
    let radius = e.get(this, CombatGroup::fSearchRadius);
    let raised = engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, crate::word_as(radius), crate::word_as(smaller))
    );
    e.set(this, CombatGroup::fSearchRadius, raised);
}

fn flagged_cell(e: &mut Engine, reference: u32) -> u32 {
    let cell = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
    );
    if cell != 0
        && !engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0042_5fd0,
            crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
        )
    {
        return 0;
    }
    cell
}

fn flee_save_load_game(e: &Engine) -> u32 {
    e.global::<u32>(FLEE_SAVE_LOAD_GAME)
}

fn flee_through_door(
    e: &mut Engine,
    this: Ptr<CombatState>,
    state_attacker: u32,
    out: Ptr<CombatLocation>,
    kind: u32,
    frame: Ptr,
) -> bool {
    let local = |k: u32| frame.addr() + FLEE_FRAME - k;
    let extra = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(state_attacker))
    );
    if !engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_e200,
        crate::cell_refs::methods::tesobjectrefr_test_argument(e, crate::word_as(extra + 0x30))
    ) {
        return false;
    }
    if e.vcall(state_attacker, 0x21c, &args![]).bool()
        && e.vcall(extra + 0x30, 0x28, &args![]).bool()
    {
        return false;
    }
    if kind == 10 {
        return false;
    }
    if e.get(this, CombatState::cFleeState) == 0 {
        let chance = setting_bits(e, 0x011c_f294);
        if engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004d_ff00,
            crate::scene::unplaced_a_004::random_chance(e, crate::word_as(chance))
        ) {
            let now = game_time_bits(e);
            let stamp = local(0xf0);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_5de0,
                crate::cell_refs::methods::extradataobjects_construct(
                    e,
                    crate::word_as(stamp),
                    crate::word_as(now)
                )
            );
            let stamp = e.mem.u32(stamp);
            e.set(this, CombatState::fLastFleeDoorTimeStamp, stamp);
        }
    }
    let age = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_5e00,
        crate::cell_refs::reference_updates::extradataobjects_query(
            e,
            crate::word_as(member(this, 0xe0))
        )
    ))
    .f64();
    let delay = setting_value(e, 0x011c_ead4);
    if f64::from(x87_quiet(delay)).partial_cmp(&age) != Some(Ordering::Less) {
        return false;
    }
    let mut door = 0u32;
    let position = local(0x84);
    let source = e.vcall(state_attacker, 0x1f4, &args![]).u32();
    crate::dispatch::copy_words(e, source, position, 3);
    let radius = setting_bits(e, 0x011c_f234);
    let mut nearest = x87_store32(x87_mul(x87_load32(radius), x87_m32(radius)));
    let doors = local(0x98);
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_04c0,
        crate::scripts::operations::tesscriptfunctions_construct_6(e, crate::word_as(doors))
    );
    let space = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5ca0,
        crate::cell_refs::components::tes_object_refr_get_space(e, crate::word_as(state_attacker))
    );
    if engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006d_9350,
        crate::pathing::pathfind_solvers_b::query_cell_form(
            e,
            crate::word_as(space),
            crate::word_as(position),
            crate::word_as(radius),
            crate::word_as(doors)
        )
    ) != 0
    {
        let mut index = 0u32;
        while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, doors)) {
            let element = engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006a_7ad0,
                crate::pathing::search::element(e, crate::word_as(doors), crate::word_as(index))
            );
            let candidate = e.mem.u32(element);
            index += 1;
            if engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_7b90,
                crate::cell_refs::fields::extradataobjects_test_u32_at_8(
                    e,
                    crate::word_as(candidate)
                )
            ) {
                continue;
            }
            let last = e.get(this, CombatState::iLastFleeDoor);
            if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, candidate)) == last {
                continue;
            }
            let teleport = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8e50,
                crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
                    e,
                    crate::word_as(candidate)
                )
            ))
            .u32();
            let linked = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, teleport));
            let last = e.get(this, CombatState::iLastFleeDoor);
            if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, linked)) == last
                || engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_7b90,
                    crate::cell_refs::fields::extradataobjects_test_u32_at_8(
                        e,
                        crate::word_as(linked)
                    )
                )
            {
                continue;
            }
            let switch = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_8d60,
                crate::game_update::readers::setting_byte(e, crate::word_as(ENCOUNTER_ZONE_SWITCH))
            );
            if e.mem.u8(switch) != 0 {
                let mut theirs = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7d20,
                    crate::cell_refs::refr_ownership::encounter_zone(e, crate::word_as(linked))
                );
                let mut ours = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7d20,
                    crate::cell_refs::refr_ownership::encounter_zone(
                        e,
                        crate::word_as(state_attacker)
                    )
                );
                if theirs == 0 {
                    theirs = engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0054_6a90,
                        crate::cell_refs::fields::tesobjectcell_read_owner_excluded_form(e)
                    );
                }
                if ours == 0 {
                    ours = engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0054_6a90,
                        crate::cell_refs::fields::tesobjectcell_read_owner_excluded_form(e)
                    );
                }
                if theirs != ours {
                    continue;
                }
            }
            let door_location = local(0xc8);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5650,
                crate::cell_refs::operations::tes_object_refr_get_world_location(
                    e,
                    crate::word_as(candidate),
                    crate::word_as(door_location)
                )
            );
            if !{
                let parameters = args![this, door_location, 1, 0];
                e.inline_helper().call(0x009a_02a0, &parameters).bool()
            } {
                continue;
            }
            let destination = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_a390,
                crate::cell_refs::operations::door_teleport_data_get_teleport_world_location(
                    e,
                    crate::word_as(teleport),
                    crate::word_as(local(0x100))
                )
            )
            .addr();
            if !{
                let parameters = args![this, destination, 1, 1];
                e.inline_helper().call(0x009a_02a0, &parameters).bool()
            } {
                continue;
            }
            let near = setting_bits(e, 0x011c_e2f0);
            let controller = state_controller(e, this);
            let group = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004f_b070,
                crate::forms::bgs_explosion::word_at_80(e, crate::word_as(controller))
            );
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0098_9700,
                crate::ai::combat_behavior::combat_group_find_target_near_location(
                    e,
                    crate::word_as(group),
                    crate::word_as(door_location),
                    crate::word_as(near),
                    crate::word_as(0u32)
                )
            ; words group, door_location, near, 0u32))
            .u32()
                != 0
            {
                continue;
            }
            let door_position = local(0xd8);
            let source = e.vcall(candidate, 0x1f4, &args![]).u32();
            crate::dispatch::copy_words(e, source, door_position, 3);
            let offset = local(0xac);
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(door_position),
                    crate::word_as(offset),
                    crate::word_as(position)
                )
            );
            let squared = x87_store32(engine_core::typed_call!(crate::pathing::FAMILY, 0x004a_7290, crate::pathing::point::length_squared(e, crate::word_as(offset)); registers offset).f64());
            if x87_load32(nearest) > x87_load32(squared) {
                nearest = x87_quiet_bits(squared);
                door = candidate;
            }
        }
    }
    if door != 0 {
        let teleport = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8e50,
            crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
                e,
                crate::word_as(door)
            )
        ))
        .u32();
        let mut space = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_a320,
            crate::cell_refs::reference_updates::door_teleport_data_get_teleport_world_space(
                e,
                crate::word_as(teleport)
            )
        ))
        .u32();
        if space == 0 {
            space = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_a2b0,
                crate::cell_refs::methods::door_teleport_data_get_teleport_cell(
                    e,
                    crate::word_as(teleport)
                )
            );
        }
        let point = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, teleport)
        );
        engine_core::typed_call!(
            super::FAMILY,
            0x0099_b8b0,
            super::lifecycle::combatstate_set_location(
                e,
                crate::word_as(out),
                crate::word_as(point),
                crate::word_as(space)
            )
        );
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005e_04f0,
            crate::scripts::operations::bs_simple_array_destruct(e, crate::word_as(doors))
        );
        return true;
    }
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_04f0,
        crate::scripts::operations::bs_simple_array_destruct(e, crate::word_as(doors))
    );
    false
}

fn insert_tree_item(e: &mut Engine, window: u32, insert: u32) -> u32 {
    e.call(SEND_MESSAGE, &args![window, TREE_INSERT_ITEM, 0u32, insert])
        .u32()
}

pub(super) fn int_setting(e: &mut Engine, setting: u32) -> u32 {
    let value = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(setting))
    );
    e.mem.u32(value)
}

fn is_actor(e: &mut Engine, mob: Ptr) -> bool {
    e.vcall(mob.addr(), VSLOT_IS_ACTOR, &[]).bool()
}

fn leave_crime_list(e: &mut Engine, actor: u32, crime: u32) {
    let extra = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(actor))
    );
    let list = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_cf00,
        crate::extra_data::packages::player_crime_list(e, crate::word_as(extra))
    );
    if list != 0 {
        e.with_stack(4, |e, item| {
            e.mem.set_u32(item.addr(), crime);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_5330,
                crate::ai::combat_behavior::remove_list_item_by_pointer(
                    e,
                    crate::word_as(list),
                    crate::word_as(item)
                )
            );
        });
    }
}

fn load_cast(e: &mut Engine, buffer: u32, target: u32) -> u32 {
    let id = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48a0,
        crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer))
    );
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    );
    cast(e, form, target)
}

pub(crate) fn location_target(e: &Engine, this: Ptr<CombatState>) -> Ptr<CombatLocationTarget> {
    Ptr::new(e.get(this, CombatState::pLocationTarget))
}

pub(super) fn logged_form(e: &mut Engine, record: u32) -> (u32, u32, u32, u32) {
    let id = e.mem.u32(record);
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    );
    let name = e.vcall(form, 0x130, &args![]).u32();
    let id = e.mem.u32(record);
    let version = u32::from(e.mem.u8(record.wrapping_add(9)));
    let flags = e.mem.u32(record.wrapping_add(5));
    (id, name, version, flags)
}

fn logging(e: &mut Engine) -> bool {
    let value = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(SAVE_LOGGING_SETTING))
    );
    e.mem.u8(value) != 0
}

fn may_use(e: &mut Engine, reference: u32, actor: u32) -> bool {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7790,
        crate::cell_refs::refr_ownership::owner(e, crate::word_as(reference))
    ) == 0
        || engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_85e0, crate::cell_refs::scene_effects::tes_object_refr_is_an_owner(e, crate::word_as(reference), crate::word_as(actor), crate::word_as(1u32)); registers reference, actor, 1u32)
            .bool()
}

pub(crate) fn member(this: Ptr<CombatState>, off: u32) -> u32 {
    this.addr().wrapping_add(off)
}

fn new_list(e: &mut Engine) -> u32 {
    let list = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 8u32)
    )
    .addr();
    if list == 0 {
        0
    } else {
        engine_core::typed_call!(
            super::FAMILY,
            0x0096_a2d0,
            super::playercharacter_p4::fn_0096a2d0(e, crate::word_as(list))
        )
        .addr()
    }
}

pub(super) fn new_location_target(
    e: &mut Engine,
    this: Ptr<CombatState>,
    kind: u8,
    reference: u32,
) {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x20u32)
    )
    .addr();
    let target = if block != 0 {
        engine_core::typed_call!(
            super::FAMILY,
            0x009a_08d0,
            super::lifecycle::combat_location_target_construct(
                e,
                crate::word_as(Ptr::<()>::new(block))
            )
        )
        .addr()
    } else {
        0
    };
    e.set(this, CombatState::pLocationTarget, target);
    e.set(location_target(e, this), CombatLocationTarget::cType, kind);
    e.set(
        location_target(e, this),
        CombatLocationTarget::pRef,
        reference,
    );
}

fn new_pathing_request(e: &mut Engine) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xb0u32)
    );
    if block != 0 {
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_2420,
            crate::pathing::requests::request_construct(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    }
}

fn ni_pointer_get(e: &mut Engine, slot: Ptr) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

fn node_item(e: &mut Engine, node: u32) -> Option<u32> {
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    if e.mem.u32(slot) == 0 {
        return None;
    }
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    Some(e.mem.u32(slot))
}

fn now(e: &mut Engine) -> u32 {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(TIMER))
    )
}

fn player_character(e: &Engine) -> Ptr {
    Ptr::new(e.global::<u32>(TASKS_PLAYER_CHARACTER))
}

fn pool_lock(e: &mut Engine, pool: Ptr) {
    let lock = pool.addr() + 4;
    while engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b460,
        crate::dispatch::refs::compare_exchange(
            e,
            crate::word_as(lock),
            crate::word_as(0u32),
            crate::word_as(1u32)
        )
    ))
    .u32()
        != 0
    {}
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e));
}

fn pool_unlock(e: &mut Engine, pool: Ptr) {
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b460,
        crate::dispatch::refs::compare_exchange(
            e,
            crate::word_as(pool.addr() + 4),
            crate::word_as(1u32),
            crate::word_as(0u32)
        )
    );
}

fn push_count_message(e: &mut Engine, tasklet: Ptr, count: u32) {
    e.with_stack(12, |e, item| {
        engine_core::typed_call!(
            super::FAMILY,
            0x008c_9a20,
            super::lifecycle::task_queue_item_new(e, crate::word_as(item), crate::word_as(count))
        );
        {
            let parameters = args![tasklet, item];
            e.inline_helper().call(0x008c_a010, &parameters);
        };
    });
}

fn push_mob_message(e: &mut Engine, tasklet: Ptr, index: u32) {
    let actor = actor_at(e, index);
    e.with_stack(12, |e, item| {
        engine_core::typed_call!(
            super::FAMILY,
            0x008c_9a50,
            super::lifecycle::task_queue_item_existing(
                e,
                crate::word_as(item),
                crate::word_as(actor)
            )
        );
        {
            let parameters = args![tasklet, item];
            e.inline_helper().call(0x008c_a010, &parameters);
        };
    });
}

fn read(e: &mut Engine, pointer: u32, size: u32) {
    let game = save_load_game(e);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_79e0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
            e,
            crate::word_as(game),
            crate::word_as(pointer),
            crate::word_as(size)
        )
    );
}

fn rebuild_search_grid(e: &mut Engine, this: Ptr<CombatGroup>) {
    let centre = this.byte_add(CombatGroup::SEARCH_CENTER);
    let grid_slot = this.byte_add(CombatGroup::spPathingLOSGridMap.off);
    e.with_stack(0x20, |e, frame| {
        e.mem.set_u32(frame.addr(), 0);
        e.mem.set_u32(frame.addr() + 4, 0);
        if !e
            .call(
                WORLD_LOCATION_GET_CELL_OR_WORLD,
                &args![centre, frame.byte_add(4), frame],
            )
            .bool()
        {
            return;
        }
        let point = frame.byte_add(8);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
        let first = e.mem.u32(frame.addr());
        let second = e.mem.u32(frame.addr() + 4);
        let focal = this.byte_add(CombatGroup::SEARCH_FOCAL_POINT);
        if !e
            .call(
                FIND_CLOSEST_POINT_ON_NAVMESH,
                &args![first, second, focal, point],
            )
            .bool()
        {
            return;
        }
        e.with_stack(0x28, |e, location| {
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006d_cee0,
                crate::pathing::location::new_at(
                    e,
                    crate::word_as(location),
                    crate::word_as(point),
                    crate::word_as(second),
                    crate::word_as(first)
                )
            );
            if e.call(PATHING_LOCATION_RESOLVE, &args![location, 0u32])
                .bool()
            {
                let centre_point =
                    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, centre));
                engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x006f_4ed0,
                    crate::pathing::virtual_node::copy_point_to_location(
                        e,
                        crate::word_as(location),
                        crate::word_as(centre_point)
                    )
                );
                if ni_pointer_get(e, grid_slot) == 0 {
                    let memory = engine_core::typed_call!(
                        crate::crt::FAMILY,
                        0x00aa_13e0,
                        crate::crt::ni_file::allocate(e, 0x54u32)
                    );
                    let grid = if memory != 0 {
                        engine_core::typed_call!(
                            crate::pathing::FAMILY,
                            0x006e_01d0,
                            crate::pathing::los_grid::grid_map_ctor(e, crate::word_as(memory))
                        )
                        .addr()
                    } else {
                        0
                    };
                    engine_core::typed_call!(
                        crate::scene::FAMILY,
                        0x0066_b0d0,
                        crate::scene::helpers::pointer_assign(
                            e,
                            crate::word_as(grid_slot),
                            crate::word_as(grid)
                        )
                    );
                }
                let radius = e.get(this, CombatGroup::fSearchRadius);
                let grid = ni_pointer_get(e, grid_slot);
                engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x006e_0320,
                    crate::pathing::los_grid::set_up(
                        e,
                        crate::word_as(grid),
                        crate::word_as(location),
                        crate::word_as(radius)
                    )
                );
                let setting = float_setting(e, 0x011c_f42c);
                let grid: Ptr = Ptr::new(ni_pointer_get(e, grid_slot));
                engine_core::typed_call!(
                    super::FAMILY,
                    0x0098_adb0,
                    super::fields::combatgroup_write_f32_at_48(
                        e,
                        crate::word_as(grid),
                        crate::word_as(setting)
                    )
                );
                e.set(this, CombatGroup::bUpdateSearchDebugGeometry, true);
            }
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004f_f7e0,
                crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
            );
        });
    });
}

fn reconcile_followers(e: &mut Engine, mob: Ptr, actor: Ptr, player: Ptr) {
    let extra = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(mob))
    );
    let owner = if extra != 0 {
        let extra = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(mob))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0042_2700,
            crate::dispatch::extra::followers(e, crate::word_as(extra))
        )
        .addr()
    } else {
        0
    };
    if owner == 0 {
        return;
    }
    let first_list = new_list(e);
    let second_list = new_list(e);

    let mut node = e.mem.u32(owner + 0xc);
    while node != 0 {
        let item_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(item_slot) == 0 {
            break;
        }
        let item_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5820,
            crate::ai::actor_state::list_append(
                e,
                crate::word_as(second_list),
                crate::word_as(item_slot)
            )
        );
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }

    let mut node = second_list;
    while node != 0 {
        let item_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(item_slot) == 0 {
            break;
        }
        let item_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(item_slot);
        if item != 0
            && item != player.addr()
            && !engine_core::typed_call!(
                super::FAMILY,
                0x008b_c860,
                super::actor_p6b::could_be_following(
                    e,
                    crate::word_as(item),
                    crate::word_as(actor)
                )
            )
        {
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), item);
                crate::forms::unplaced_a_005::prepend(e, first_list, slot);
            });
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }

    let mut node = first_list;
    while node != 0 {
        let item_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(item_slot) == 0 {
            break;
        }
        let item_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(item_slot);
        let extra = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(mob))
        );
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_2690,
            crate::extra_data::followers::remove_follower(
                e,
                crate::word_as(extra),
                crate::word_as(item)
            )
        );
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }

    for list in [first_list, second_list] {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(list))
        );
        if list != 0 {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0047_02f0,
                crate::scene::containers::list_delete(e, crate::word_as(list), 1u32)
            );
        }
    }
    let owner_list = e.mem.u32(owner + 0xc);
    if typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, owner_list)
    ) {
        let extra = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(mob))
        );
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_2720,
            crate::extra_data::followers::remove_follower_extra(e, crate::word_as(extra))
        );
    }
}

fn report_written(e: &mut Engine, amount: u32, line: u32, with_record: u32, plain: u32) {
    let game = save_load_game(e);
    let record = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(game))
    );
    if record != 0 {
        let id = e.mem.u32(record);
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        );
        let flags = e.mem.u32(record + 5);
        let name = e.vcall(form, 0x130, &[]).u32();
        let id = e.mem.u32(record);
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words with_record, amount, id, name, flags, line, SOURCE_FILE);
    } else {
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words plain, amount, line, SOURCE_FILE);
    }
}

fn resolve(e: &mut Engine, id: u32, target: u32) -> u32 {
    if id == 0 {
        return 0;
    }
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    );
    cast(e, form, target)
}

fn resolve_reference(e: &mut Engine, id: u32) -> u32 {
    if id == 0 {
        return 0;
    }
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(CAST_FROM_FORM),
            crate::word_as(CAST_TO_REFERENCE),
            0u32
        )
    )
}

fn save_debug(e: &mut Engine) -> bool {
    let value = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(SAVE_DEBUG_SETTING))
    );
    e.mem.u8(value) != 0
}

fn save_field<T>(e: &mut Engine, buffer: Ptr, base: Ptr<T>, offset: u32, size: u32) {
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(base.byte_add(offset)),
            crate::word_as(size),
            0u32
        )
    );
}

fn save_load_game(e: &mut Engine) -> u32 {
    e.global(ALARM_SAVE_LOAD_GAME)
}

fn save_numeric_id(e: &mut Engine, id: u32) {
    let game = save_load_game(e);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), id);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0085_7a10, crate::forms::record_streams::tes_save_load_game_save_numeric_id(e, crate::word_as(game), crate::word_as(slot), crate::word_as(4u32)); registers game, slot, 4u32);
    });
}

fn save_timer(e: &mut Engine, buffer: Ptr, this: Ptr<CombatGroup>, offset: u32) {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5eb0,
        crate::ai::combat_procedures::combat_timer_save_game(
            e,
            crate::word_as(this.byte_add(offset)),
            crate::word_as(buffer)
        )
    );
}

fn scrap_new(e: &mut Engine, planner: u32, size: u32) -> u32 {
    let alignment = e.mem.u32(SCRAP_ALIGNMENT);
    let block = e
        .call(
            SCRAP_ALLOCATE,
            &args![planner.wrapping_add(0x20b8), size, alignment],
        )
        .u32();
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_6da0,
        crate::pathing::placement_new::placement_new(
            e,
            crate::word_as(size),
            crate::word_as(block)
        )
    )
}

fn search_centre(
    e: &mut Engine,
    base: u32,
    actor: Ptr,
    position: u32,
    cell_by_package: bool,
) -> (u32, u32, u32) {
    let radius_address = setting(e, SETTING_FLOAT, SETTING_RADIUS);
    let mut radius = x87_quiet_bits(e.mem.u32(radius_address));
    let mut cell = 0;
    if !cell_by_package {
        cell = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
        );
    }
    let actor_position = e.vcall(actor.addr(), 0x1f4, &args![]).u32();
    sandbox_copy_point(e, actor_position, position);
    if cell_by_package {
        cell = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
        );
    }
    let package = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x0093_44a0,
        crate::ai_queries::queries::current_package(e, crate::word_as(actor))
    );
    if package != 0 {
        e.with_stack(12, |e, result| {
            let coord = e
                .call(PACKAGE_GET_LOCATION_COORD, &args![package, result, actor])
                .u32();
            sandbox_copy_point(e, coord, position);
        });
        if cell_by_package {
            cell = e
                .call(PACKAGE_GET_LOCATION_CELL, &args![package, actor])
                .u32();
        }
        let package_radius = e
            .call(PACKAGE_LOCATION_RADIUS, &args![package, actor])
            .i32();
        radius = if package_radius > 0 {
            x87_store32(f64::from(package_radius))
        } else {
            x87_quiet_bits(radius)
        };
        radius = x87_quiet_bits(radius);
    }
    let location = e.mem.u32(base + LOCATION);
    if location != 0 {
        let location_position = e.vcall(location, 0x1f4, &args![]).u32();
        sandbox_copy_point(e, location_position, position);
        cell = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(location))
        );
    }
    (cell, radius, package)
}

fn sees_target(e: &mut Engine, this: Ptr<CombatState>, member: u32) -> bool {
    let controller = e.vcall(member, 0x428, &args![]).u32();
    if controller != 0 {
        let state = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_6150,
            crate::cell_refs::records::get_tes_world_space_p_music_type(
                e,
                crate::word_as(controller)
            )
        )
        .addr();
        let parameters = args![Ptr::<()>::new(state)];
        if e.inline_helper().call(0x0099_8980, &parameters).bool() {
            return true;
        }
    }
    let target = target(e, this);
    (engine_core::typed_call!(
        super::FAMILY,
        0x0088_c600,
        super::actor_p2_sight::has_360_line_of_sight(
            e,
            crate::word_as(member),
            crate::word_as(target)
        )
    ) != 0)
}

fn set_flee_radius(e: &mut Engine, out: Ptr<CombatLocation>, reference: u32, state_attacker: u32) {
    let theirs = engine_core::typed_call!(super::FAMILY, 0x008b_e1b0, super::actor_p6b::radius(e, crate::word_as(reference)); registers reference).f64();
    let ours = engine_core::typed_call!(super::FAMILY, 0x008b_e1b0, super::actor_p6b::radius(e, crate::word_as(state_attacker)); registers state_attacker).f64();
    let sum = x87_add(ours, theirs);
    let margin = setting_value_address(e, 0x011c_f144);
    let radius = x87_store32(x87_add(x87_load32(e.mem.u32(margin)), sum));
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_9a50,
        crate::magic::magic_fog_projectile::fn_00819a50(
            e,
            crate::word_as(out),
            crate::word_as(x87_quiet_bits(radius))
        )
    );
}

fn set_location_target_distances(
    e: &mut Engine,
    this: Ptr<CombatState>,
    minimum: f32,
    maximum: f32,
) {
    let setting = setting_bits(e, LOCATION_TARGET_DISTANCE_SETTING);
    let value = engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(x87_quiet_bits(minimum.to_bits())), crate::word_as(setting)); registers x87_quiet_bits(minimum.to_bits()), setting)
        .f64();
    let target = location_target(e, this);
    e.set(
        target,
        CombatLocationTarget::fMinDistance,
        f32::from_bits(x87_store32(value)),
    );
    let setting = setting_bits(e, LOCATION_TARGET_DISTANCE_SETTING);
    let value = engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(x87_quiet_bits(maximum.to_bits())), crate::word_as(setting)); registers x87_quiet_bits(maximum.to_bits()), setting)
        .f64();
    let target = location_target(e, this);
    e.set(
        target,
        CombatLocationTarget::fMaxDistance,
        f32::from_bits(x87_store32(value)),
    );
}

fn setting(e: &mut Engine, getter: u32, setting: u32) -> u32 {
    e.call(getter, &args![setting]).u32()
}

pub(crate) fn setting_bits(e: &mut Engine, setting: u32) -> u32 {
    let value = setting_value_address(e, setting);
    x87_quiet_bits(e.mem.u32(value))
}

fn setting_byte(e: &mut Engine, setting: u32) -> u8 {
    let data = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(setting))
    );
    e.mem.u8(data)
}

pub(crate) fn setting_value(e: &mut Engine, setting: u32) -> f32 {
    let value = setting_value_address(e, setting);
    e.mem.f32(value)
}

fn start_block(e: &mut Engine, length: u32) -> u32 {
    if !uses_blocks(e) {
        return 0;
    }
    e.with_stack(4, |e, tag| {
        e.mem.set_u32(tag.addr(), BLOCK_TAG);
        write(e, tag.addr(), 4);
    });
    let position = write_position(e);
    write(e, length, 2);
    position
}

fn start_change_time(e: &mut Engine, base: u32) -> bool {
    let location = e.mem.u32(base + LOCATION);
    if engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(location)
        )
    ) == 0
    {
        return false;
    }
    let location = e.mem.u32(base + LOCATION);
    let list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(location)
        )
    );
    if engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_e410,
        crate::extra_data::links::linked_ref(e, crate::word_as(list))
    ) == 0
    {
        return false;
    }
    e.mem.set_u32(base + NEXT_TIME_TO_CHANGE_LOCATIONS, 0);
    let location = e.mem.u32(base + LOCATION);
    let list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(location)
        )
    );
    let extra = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_fe90,
        crate::extra_data::rooms::patrol_ref_data(e, crate::word_as(list))
    );
    if extra == 0 {
        return true;
    }
    let start = now(e);
    let seconds = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_7f50,
        crate::pathing::search::first_float(e, crate::word_as(extra))
    );
    let thousand: f64 = e.global(THOUSAND);
    let milliseconds = timer_milliseconds(seconds, thousand);
    e.mem.set_u32(
        base + NEXT_TIME_TO_CHANGE_LOCATIONS,
        start.wrapping_add(milliseconds),
    );
    true
}

pub(super) fn state_attacker(e: &mut Engine, this: Ptr<CombatState>) -> u32 {
    let controller = state_controller(e, this);
    engine_core::typed_call!(
        super::FAMILY,
        0x0097_ae90,
        super::fields::combatactions_read_u32_at_bc(e, crate::word_as(controller))
    )
}

pub(crate) fn state_controller(e: &Engine, this: Ptr<CombatState>) -> u32 {
    e.get(this, CombatState::pCombatController)
}

pub(super) fn target(e: &mut Engine, this: Ptr<CombatState>) -> u32 {
    let controller = state_controller(e, this);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_30b0,
        crate::magic::alchemy_item::addiction_item(e, crate::word_as(controller))
    )
}

fn tasks_setting_value(e: &mut Engine, setting: u32) -> i32 {
    let data = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(setting))
    );
    e.mem.i32(data)
}

fn uses_blocks(e: &mut Engine) -> bool {
    let game = save_load_game(e);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0086_2110, crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(e, crate::word_as(game)); registers game).bool()
}

fn with_word(e: &mut Engine, function: u32, list: u32, word: u32) -> Ret {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), word);
        if function == LIST_ADD {
            crate::forms::unplaced_a_005::prepend(e, list, slot);
            Ret::default()
        } else {
            e.call(function, &args![list, slot])
        }
    })
}

fn write(e: &mut Engine, pointer: u32, size: u32) {
    let game = save_load_game(e);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_79b0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy(
            e,
            crate::word_as(game),
            crate::word_as(pointer),
            crate::word_as(size)
        )
    );
}

fn write_position(e: &mut Engine) -> u32 {
    let game = save_load_game(e);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(game))
    )
}

// Typed from 008c84c0
pub fn detection_task_data_handle_mob_message(
    e: &mut Engine,
    this: Ptr<DetectionTaskData>,
    mob: Ptr,
) {
    let count = e.get(this, DetectionTaskData::uiHighActorCount);
    let scale = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, Ptr::new(TASK_SCALE_OBJECT))
    ))
    .f32();
    let mut delay = to_float(f64::from(scale) * f64::from(count));
    let delay_cap: f32 = e.global(DELAY_CAP);
    delay = engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_ebd0,
        crate::draw_f::helpers::float_min(e, crate::word_as(delay), crate::word_as(delay_cap))
    );
    delay = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_6b70,
        crate::forms::operations::random_float(e, 0.0f32, crate::word_as(delay))
    );

    if mob.is_null() || !is_actor(e, mob) {
        return;
    }
    let actor = mob;
    if e.mem.u8(actor.addr() + ACTOR_PROCESS_ME) != 0 {
        let extra_data = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(actor))
        ) + 0x30;
        if !e.vcall(extra_data, 0x20, &[]).bool() {
            let player = player_character(e);
            let distance = engine_core::typed_call!(crate::refr_3d::FAMILY, 0x0057_23b0, crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(e, crate::word_as(actor), crate::word_as(player), 0u8, 0u8); words actor, player, 0u32, 0u32);
            let task_controller = e.global::<u32>(TASKS_OBJECT);
            if actor != player_character(e)
                && !engine_core::typed_call!(
                    crate::draw::FAMILY,
                    0x0047_c850,
                    crate::draw::shapes::answers_false(e, crate::word_as(task_controller))
                )
            {
                let zero: f64 = e.global(TASKS_ZERO);

                let value = e.vcall(actor.addr(), 0x2b4, &[]).f64();
                let mut idle = value.partial_cmp(&zero) != Some(std::cmp::Ordering::Less);
                idle = idle
                    || engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0043_7bd0,
                        crate::cell_refs::methods::extradataobjects_test_reference_kind(
                            e,
                            crate::word_as(actor)
                        )
                    );
                idle = idle || e.vcall(actor.addr(), 0x22c, &args![0u32]).bool();
                if idle {
                    if e.vcall(actor.addr(), 0x2b4, &[]).f64() < zero {
                        let player = player_character(e);
                        engine_core::typed_call!(
                            super::FAMILY,
                            0x0096_7350,
                            super::playercharacter_p3::player_character_remove_perceived_actor(
                                e,
                                crate::word_as(player),
                                crate::word_as(actor)
                            )
                        );
                    }
                    e.vcall(actor.addr(), 0x2b8, &[]);
                } else {
                    let fader = e.global::<u32>(FADER_MANAGER);
                    let alpha = engine_core::typed_call!(crate::interface::FAMILY,0x0070_14e0,crate::interface::faders::alpha(e,engine_core::Ptr::new(fader),1i32); registers fader, 1u32).f64();
                    if alpha <= zero {
                        detect_against_player(e, actor, distance, delay);
                    }
                }
            }
        }
    }
    let updated = e.get(this, DetectionTaskData::iUpdated);
    e.set(this, DetectionTaskData::iUpdated, updated.wrapping_add(1));
}

// Typed from 008c8be0
pub fn package_update_task_data_handle_mob_message(
    e: &mut Engine,
    this: Ptr<PackageUpdateTaskData>,
    mob: Ptr,
) {
    if mob.is_null()
        || typed_call!(leaf::FAMILY, 0x0057_6d30, leaf::form_flag_200000(e, mob))
        || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, mob))
        || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, mob))
        || typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, mob)) == 0
        || engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            super::FAMILY,
            0x0093_1850,
            super::mobile_object::current_process_type(e, crate::word_as(mob))
        ))
        .u32()
            != 0
    {
        return;
    }
    let mut actor = Ptr::NULL;
    let mut not_handed_over = true;
    if is_actor(e, mob) {
        actor = mob;
    }
    if !actor.is_null() && e.mem.u8(actor.addr() + ACTOR_PROCESS_ME) == 0 {
        return;
    }
    if !actor.is_null()
        && engine_core::typed_call!(
            super::FAMILY,
            0x008b_0520,
            super::process_lists::package_check_due(e, crate::word_as(actor))
        )
    {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        e.vcall(process, 0x24, &args![actor, 0u32]);
        not_handed_over = false;
        let n = e.get(this, PackageUpdateTaskData::iActorsProcessed);
        e.set(
            this,
            PackageUpdateTaskData::iActorsProcessed,
            n.wrapping_add(1),
        );
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        engine_core::typed_call!(super::FAMILY, 0x008c_8fd0, super::process_lists::set_package_step(e, crate::word_as(process), 1u8); words process, 1u32);
    } else {
        e.vcall(mob.addr(), 0x25c, &args![0.0f32]);
        let n = e.get(this, PackageUpdateTaskData::iPackageUpdated);
        e.set(
            this,
            PackageUpdateTaskData::iPackageUpdated,
            n.wrapping_add(1),
        );
    }

    let player = player_character(e);
    if !actor.is_null()
        && engine_core::typed_call!(
            super::FAMILY,
            0x0094_df60,
            super::movement::is_sleeping_or_resting(e, crate::word_as(player))
        )
    {
        let amount: f32 = e.global(RESTORE_AMOUNT);
        engine_core::typed_call!(
            super::FAMILY,
            0x0088_b510,
            super::actor_update::restore_health(e, crate::word_as(actor), crate::word_as(amount))
        );
        engine_core::typed_call!(
            super::FAMILY,
            0x0088_b5a0,
            super::actor_update::restore_fatigue(e, crate::word_as(actor), crate::word_as(amount))
        );
    }

    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0093_1850,
        super::mobile_object::current_process_type(e, crate::word_as(mob))
    ))
    .u32()
        != 0
    {
        e.set(this, PackageUpdateTaskData::pmoblist, Ptr::NULL);
    }

    if not_handed_over {
        reconcile_followers(e, mob, actor, player);
    }
}

// Typed from 008c9220
pub fn movement_task_data_handle_mob_message(
    e: &mut Engine,
    this: Ptr<MovementTaskData>,
    mob: Ptr,
) {
    if mob.is_null() || !is_actor(e, mob) {
        if e.vcall(mob.addr(), 0x224, &[]).bool() {
            engine_core::typed_call!(
                super::FAMILY,
                0x009b_ec10,
                super::projectile::fn_009bec10(e, crate::word_as(mob), 0.0f32)
            );
        } else if e.vcall(mob.addr(), 0x220, &[]).bool() {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x009a_e580,
                crate::ai::combat_procedures::explosion_update_record(
                    e,
                    crate::word_as(mob),
                    crate::word_as(0.0f32)
                )
            );
        }
    } else if e.mem.u8(mob.addr() + ACTOR_PROCESS_ME) != 0 {
        let player = player_character(e);
        let sleeping = engine_core::typed_call!(super::FAMILY, 0x0094_df60, super::movement::is_sleeping_or_resting(e, crate::word_as(player)); registers player).u8();
        e.vcall(mob.addr(), 0x348, &args![0.0f32, sleeping]);
    }
    let updated = e.get(this, MovementTaskData::iUpdated);
    e.set(this, MovementTaskData::iUpdated, updated.wrapping_add(1));
}

// Typed from 008c9330
pub fn ai_task_manager_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_82a0,
        super::operations::aitaskmanager_construct(
            e,
            crate::word_as(this.cast::<()>()),
            crate::word_as(this.addr() + 0x174)
        )
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_8830,
        super::operations::aitaskmanager_construct_2(
            e,
            crate::word_as(Ptr::<()>::new(this.addr() + 0x40)),
            crate::word_as(this.addr() + 0x174)
        )
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_8ae0,
        super::operations::aitaskmanager_construct_4(
            e,
            crate::word_as(Ptr::<()>::new(this.addr() + 0x78)),
            crate::word_as(this.addr() + 0x174)
        )
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_89a0,
        super::operations::aitaskmanager_construct_3(
            e,
            crate::word_as(Ptr::<()>::new(this.addr() + 0xbc)),
            crate::word_as(this.addr() + 0x174)
        )
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_9020,
        super::operations::aitaskmanager_construct_5(
            e,
            crate::word_as(Ptr::<()>::new(this.addr() + 0xf8)),
            crate::word_as(this.addr() + 0x174)
        )
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_9170,
        super::operations::movement_task_data_constructor(
            e,
            crate::word_as(Ptr::<()>::new(this.addr() + 0x138)),
            crate::word_as(this.addr() + 0x174)
        )
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_a680,
        super::operations::ai_task_message_pool_constructor(e, crate::word_as(this.addr() + 0x174))
    );
    e.mem.set_u8(this.addr() + 0x10180, 0);
    this
}

// Typed from 008c94e0
pub fn ai_task_manager_process(e: &mut Engine, this: Ptr) {
    if e.mem.u8(0x011a_34e7) != 0 {
        if setting_byte(e, SETTING_THREADED) != 0 {
            for processor in [1, 3, 5] {
                {
                    let parameters = args![Ptr::<()>::new(THREAD_MANAGER), processor];
                    e.inline_helper().call(0x008c_9ae0, &parameters);
                };
            }
        }
        e.mem.set_u8(0x011a_34e7, 0);
    }
    if e.mem.u8(ACTOR_PACKAGES_ACTIVE) != 0 && actor_count(e) > 0 {
        let count = actor_count(e);
        let detection = this;
        let animation = Ptr::new(this.addr() + 0x40);
        let package = Ptr::new(this.addr() + 0x78);
        let actor_update = Ptr::new(this.addr() + 0xbc);
        let script = Ptr::new(this.addr() + 0xf8);
        let movement = Ptr::new(this.addr() + 0x138);

        if setting_byte(e, SETTING_NO_DETECTION) == 0 {
            push_count_message(e, detection, count);
        }
        push_count_message(e, package, count);
        if tasks_setting_value(e, SETTING_SPLIT_UPDATE) == 1 {
            push_count_message(e, actor_update, count);
            push_count_message(e, animation, count);
        }
        push_count_message(e, script, count);
        if setting_byte(e, SETTING_NO_MOVEMENT) == 0 {
            push_count_message(e, movement, count);
        }

        let mut index = 0u32;
        loop {
            if setting_byte(e, SETTING_NO_DETECTION) == 0 {
                push_mob_message(e, detection, index);
            }
            push_mob_message(e, package, index);
            if tasks_setting_value(e, SETTING_SPLIT_UPDATE) == 1 {
                push_mob_message(e, actor_update, index);
                push_mob_message(e, animation, index);
            }
            push_mob_message(e, script, index);
            if setting_byte(e, SETTING_NO_MOVEMENT) == 0 {
                push_mob_message(e, movement, index);
            }
            index = index.wrapping_add(1);
            if index >= actor_count(e) {
                break;
            }
        }

        if setting_byte(e, SETTING_NO_DETECTION) == 0 {
            {
                let parameters = args![detection];
                e.inline_helper().call(0x008c_a040, &parameters);
            };
        }
        {
            let parameters = args![package];
            e.inline_helper().call(0x008c_a040, &parameters);
        };
        if tasks_setting_value(e, SETTING_SPLIT_UPDATE) == 1 {
            {
                let parameters = args![animation];
                e.inline_helper().call(0x008c_a040, &parameters);
            };
            {
                let parameters = args![actor_update];
                e.inline_helper().call(0x008c_a040, &parameters);
            };
        }
        {
            let parameters = args![script];
            e.inline_helper().call(0x008c_a040, &parameters);
        };
        if setting_byte(e, SETTING_NO_MOVEMENT) == 0 {
            {
                let parameters = args![movement];
                e.inline_helper().call(0x008c_a040, &parameters);
            };
        }

        if setting_byte(e, SETTING_THREADED) != 0 {
            let ring: Ptr = Ptr::new(TASK_RING);
            if tasks_setting_value(e, SETTING_SPLIT_UPDATE) == 1 {
                {
                    let parameters = args![ring, actor_update.addr()];
                    e.inline_helper().call(0x008c_9a80, &parameters);
                };
            }
            {
                let parameters = args![ring, package.addr()];
                e.inline_helper().call(0x008c_9a80, &parameters);
            };
            {
                let parameters = args![ring, script.addr()];
                e.inline_helper().call(0x008c_9a80, &parameters);
            };
            if setting_byte(e, SETTING_NO_DETECTION) == 0 {
                {
                    let parameters = args![ring, detection.addr()];
                    e.inline_helper().call(0x008c_9a80, &parameters);
                };
            }
            if setting_byte(e, SETTING_NO_MOVEMENT) == 0 {
                {
                    let parameters = args![ring, movement.addr()];
                    e.inline_helper().call(0x008c_9a80, &parameters);
                };
                {
                    let parameters = args![ring, animation.addr()];
                    e.inline_helper().call(0x008c_9a80, &parameters);
                };
            }
            {
                let parameters = args![Ptr::<()>::new(THREAD_MANAGER)];
                e.inline_helper().call(0x008c_9f70, &parameters);
            };
            {
                let parameters = args![Ptr::<()>::new(THREAD_MANAGER)];
                e.inline_helper().call(0x008c_9fd0, &parameters);
            };
        } else {
            if setting_byte(e, SETTING_NO_DETECTION) == 0 {
                {
                    let parameters = args![detection.cast::<()>(), 0];
                    e.inline_helper().call(0x008c_8240, &parameters);
                };
            }
            {
                let parameters = args![package.cast::<()>(), 0];
                e.inline_helper().call(0x008c_8240, &parameters);
            };
            {
                let parameters = args![script.cast::<()>(), 0];
                e.inline_helper().call(0x008c_8240, &parameters);
            };
            if tasks_setting_value(e, SETTING_SPLIT_UPDATE) == 1 {
                {
                    let parameters = args![animation.cast::<()>(), 0];
                    e.inline_helper().call(0x008c_8240, &parameters);
                };
                {
                    let parameters = args![actor_update.cast::<()>(), 0];
                    e.inline_helper().call(0x008c_8240, &parameters);
                };
            }
            if setting_byte(e, SETTING_NO_MOVEMENT) == 0 {
                {
                    let parameters = args![movement.cast::<()>(), 0];
                    e.inline_helper().call(0x008c_8240, &parameters);
                };
            }
        }
    }
    if tasks_setting_value(e, SETTING_SPLIT_UPDATE) == 1 {
        let value = tasks_setting_value(e, 0x011d_10d4) as u32;
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_34c0,
            crate::interface::interface_cpp::fn_007034c0(e, crate::word_as(value))
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_3490,
            crate::interface::interface_cpp::fn_00703490(e)
        );
    }
}

// Typed from 008c9c70
pub fn ai_task_thread_thread_proc(e: &mut Engine, this: Ptr) -> u32 {
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_9d70,
        super::methods::ai_task_thread_on_startup(e, crate::word_as(this))
    );
    loop {
        e.call(0x0044_24e0, &args![this.addr() + 0x30]);
        if e.mem.u8(this.addr() + 0x48) != 0 {
            break;
        }
        loop {
            let tasklet = {
                let parameters = args![Ptr::<()>::new(0x011d_fb98)];
                e.inline_helper().call(0x008c_9cf0, &parameters).u32()
            };
            if tasklet == 0 {
                break;
            }
            let end_arg = e.mem.u32(this.addr() + 0x4c);
            {
                let parameters = args![Ptr::<()>::new(tasklet), end_arg];
                e.inline_helper().call(0x008c_8240, &parameters);
            };
        }
        e.call(0x0044_2550, &args![this.addr() + 0x3c]);
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_9e40,
        super::methods::ai_task_thread_on_shutdown(e, crate::word_as(this))
    );
    0
}

// Typed from 008ca070
pub fn ai_task_manager_process_parallel(e: &mut Engine, this: Ptr) {
    if tasks_setting_value(e, SETTING_SPLIT_UPDATE) != 1 {
        return;
    }
    if setting_byte(e, SETTING_NO_DETECTION) == 0 && setting_byte(e, SETTING_NO_MOVEMENT) == 0 {
        return;
    }
    if e.mem.u8(ACTOR_PACKAGES_ACTIVE) == 0 || actor_count(e) == 0 {
        return;
    }
    let count = actor_count(e);
    let detection = this;
    let movement = Ptr::new(this.addr() + 0x138);
    if setting_byte(e, SETTING_NO_DETECTION) != 0 {
        push_count_message(e, detection, count);
    }
    if setting_byte(e, SETTING_NO_MOVEMENT) != 0 {
        push_count_message(e, movement, count);
    }
    let mut index = 0u32;
    while index < count {
        if setting_byte(e, SETTING_NO_DETECTION) != 0 {
            push_mob_message(e, detection, index);
        }
        if setting_byte(e, SETTING_NO_MOVEMENT) != 0 {
            push_mob_message(e, movement, index);
        }
        index += 1;
    }
    if setting_byte(e, SETTING_NO_DETECTION) != 0 {
        {
            let parameters = args![detection];
            e.inline_helper().call(0x008c_a040, &parameters);
        };
    }
    if setting_byte(e, SETTING_NO_MOVEMENT) != 0 {
        {
            let parameters = args![movement];
            e.inline_helper().call(0x008c_a040, &parameters);
        };
    }
    if setting_byte(e, SETTING_THREADED) != 0 {
        let ring: Ptr = Ptr::new(TASK_RING);
        if setting_byte(e, SETTING_NO_DETECTION) != 0 {
            {
                let parameters = args![ring, detection.addr()];
                e.inline_helper().call(0x008c_9a80, &parameters);
            };
        }
        if setting_byte(e, SETTING_NO_MOVEMENT) != 0 {
            {
                let parameters = args![ring, movement.addr()];
                e.inline_helper().call(0x008c_9a80, &parameters);
            };
        }
        {
            let parameters = args![Ptr::<()>::new(THREAD_MANAGER), 2];
            e.inline_helper().call(0x008c_a2e0, &parameters);
        };
        e.mem.set_u8(this.addr() + 0x10180, 1);
    } else {
        if setting_byte(e, SETTING_NO_DETECTION) != 0 {
            {
                let parameters = args![detection.cast::<()>(), 0];
                e.inline_helper().call(0x008c_8240, &parameters);
            };
        }
        if setting_byte(e, SETTING_NO_MOVEMENT) != 0 {
            {
                let parameters = args![movement.cast::<()>(), 0];
                e.inline_helper().call(0x008c_8240, &parameters);
            };
        }
    }
}

// Typed from 008ca300
pub fn ai_task_manager_clear_parallel_flag(e: &mut Engine, this: Ptr) {
    if e.mem.u8(this.addr() + 0x10180) != 0 {
        {
            let parameters = args![Ptr::<()>::new(0x011d_fc24), 2];
            e.inline_helper().call(0x008c_a330, &parameters);
        };
        e.mem.set_u8(this.addr() + 0x10180, 0);
    }
}

// Typed from 008ca5a0
pub fn common_ll_message_queue_try_push(e: &mut Engine, this: Ptr, value: Ptr) -> bool {
    let pool = e.mem.u32(this.addr() + 8);
    if pool == 0 {
        return false;
    }
    e.with_stack(8, |e, out| {
        if !engine_core::typed_call!(
            super::FAMILY,
            0x008c_a7c0,
            super::operations::message_pool_allocate(
                e,
                crate::word_as(pool),
                crate::word_as(out),
                crate::word_as(value)
            )
        ) {
            return false;
        }
        let node = e.mem.u32(out.addr());
        if e.mem.u32(this.addr() + 0x0c) == 0 {
            e.mem.set_u32(this.addr() + 0x10, this.addr() + 0x0c);
        }
        let tail_link = e.mem.u32(this.addr() + 0x10);
        e.mem.set_u32(tail_link, node);
        e.mem.set_u32(node + 0x0c, 0);
        e.mem.set_u32(this.addr() + 0x10, node + 0x0c);
        true
    })
}

// Typed from 008ca830
pub fn message_pool_link_nodes(e: &mut Engine, this: Ptr, count: u32, array: Ptr) {
    e.mem.set_u32(this.addr() + 8, array.addr());
    pool_lock(e, this);
    let mut node = array.addr();
    let mut index = 0u32;
    while index < count.wrapping_sub(1) {
        e.mem
            .set_u32(node + 0x0c, node.wrapping_add(POOL_NODE_SIZE));
        index += 1;
        node = node.wrapping_add(POOL_NODE_SIZE);
    }
    e.mem.set_u32(node + 0x0c, 0);
    pool_unlock(e, this);
}

// Typed from 0097fd80
pub fn scale_attack_movement(e: &mut Engine, actor: Ptr, action: u32, out: Ptr<NiPoint3>) -> bool {
    if actor.is_null() {
        return false;
    }
    for i in 0..3 {
        let word = e.mem.u32(DEFAULT_ACTIVITY_POINT + 4 * i);
        e.mem.set_u32(out.addr() + 4 * i, word);
    }
    let group = e
        .call(
            ACTOR_GET_ANIM_GROUP,
            &args![actor, action, 0u32, 0u32, 0u32],
        )
        .u16();
    if !engine_core::typed_call!(crate::animation::FAMILY, 0x005f_2670, crate::animation::anim_group::category_6(e, crate::word_as(group as u32)); words group as u32)
    {
        return false;
    }
    let owner = e.vcall(actor.addr(), 0x1e4, &[]).u32();

    e.with_stack(0x28, |e, locals| {
        let sequence_slot = locals;
        let base = locals.byte_add(4);
        let scaled = locals.byte_add(0x10);
        let result = locals.byte_add(0x1c);
        let map = engine_core::typed_call!(crate::animation::FAMILY, 0x0049_7280, crate::animation::idle_save::sequence_map_of(e, crate::word_as(owner))).addr();
        if !e
            .call(ANIM_MAP_GET_AT, &args![map, group as u32, sequence_slot])
            .bool()
        {
            return false;
        }
        let sequence = e.mem.u32(sequence_slot.addr());
        let sequence_group = e.vcall(sequence, 0x10, &args![u32::MAX]).u32();
        let anim_group = engine_core::typed_call!(crate::animation::FAMILY, 0x0048_f7f0, crate::animation::anim_object::sequence_group(e, crate::word_as(sequence_group))).addr();
        let end = engine_core::typed_call!(crate::animation::FAMILY, 0x005f_3780, crate::animation::anim_group::time_at(e, crate::word_as(anim_group), 2u32); registers anim_group, 2u32).f64();
        let start = engine_core::typed_call!(crate::animation::FAMILY, 0x005f_3780, crate::animation::anim_group::time_at(e, crate::word_as(anim_group), 0u32); registers anim_group, 0u32).f64();
        let duration = (x87_step(end) - start).single();
        let vector = engine_core::typed_call!(crate::animation::FAMILY, 0x005f_4c90, crate::animation::anim_group::speed(e, crate::word_as(anim_group), crate::word_as(base))).addr();
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_bb20, crate::dispatch::math::times(e, crate::word_as(vector), crate::word_as(scaled), crate::word_as(x87_quiet(duration))));
        let scale = to_float(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_7400, crate::cell_refs::refr_ownership::scale(e, crate::word_as(actor)); registers actor).f64());
        let product = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_bb20, crate::dispatch::math::times(e, crate::word_as(scaled), crate::word_as(result), crate::word_as(scale))).addr();
        for i in 0..3 {
            let word = e.mem.u32(product + 4 * i);
            e.mem.set_u32(out.addr() + 4 * i, word);
        }
        true
    })
}

// Typed from 0097feb0
pub fn attack_hit_time(e: &mut Engine, actor: Ptr, action: u32) -> f32 {
    let group = e
        .call(
            ACTOR_GET_ANIM_GROUP,
            &args![actor, action, 0u32, 0u32, 0u32],
        )
        .u16();
    if engine_core::typed_call!(crate::animation::FAMILY, 0x005f_2670, crate::animation::anim_group::category_6(e, crate::word_as(group as u32)); words group as u32)
    {
        let owner = e.vcall(actor.addr(), 0x1e4, &[]).u32();
        let time = e.with_stack(4, |e, sequence_slot| {
            let map = engine_core::typed_call!(crate::animation::FAMILY, 0x0049_7280, crate::animation::idle_save::sequence_map_of(e, crate::word_as(owner))).addr();
            if !e
                .call(ANIM_MAP_GET_AT, &args![map, group as u32, sequence_slot])
                .bool()
            {
                return None;
            }
            let sequence = e.mem.u32(sequence_slot.addr());
            let sequence_group = e.vcall(sequence, 0x10, &args![u32::MAX]).u32();
            let anim_group = engine_core::typed_call!(crate::animation::FAMILY, 0x0048_f7f0, crate::animation::anim_object::sequence_group(e, crate::word_as(sequence_group))).addr();
            let hit = engine_core::typed_call!(crate::animation::FAMILY, 0x005f_3780, crate::animation::anim_group::time_at(e, crate::word_as(anim_group), 1u32); registers anim_group, 1u32).f64();
            let start = engine_core::typed_call!(crate::animation::FAMILY, 0x005f_3780, crate::animation::anim_group::time_at(e, crate::word_as(anim_group), 0u32); registers anim_group, 0u32).f64();
            Some((x87_step(hit) - start).single())
        });
        if let Some(time) = time {
            return time;
        }
    }
    x87_quiet(e.global(MINUS_ONE))
}

// Typed from 00980090
pub fn forward_attack_distance(e: &mut Engine, this: Ptr<CombatController>, action: u32) -> f32 {
    e.with_stack(0x0c, |e, point| {
        for i in 0..3 {
            let word = e.mem.u32(DEFAULT_ACTIVITY_POINT + 4 * i);
            e.mem.set_u32(point.addr() + 4 * i, word);
        }
        if engine_core::typed_call!(
            super::FAMILY,
            0x0098_00e0,
            super::components::combatcontroller_test_in_order(
                e,
                crate::word_as(this),
                crate::word_as(action),
                crate::word_as(point.cast::<()>())
            )
        ) {
            x87_quiet(e.mem.f32(point.addr() + 4))
        } else {
            0.0
        }
    })
}

// Typed from 00981570
pub fn combat_controller_set_move_mode(e: &mut Engine, this: Ptr<CombatController>, mode: u32) {
    let flags = e
        .mem
        .u32(MOVE_MODE_FLAGS.wrapping_add(mode.wrapping_mul(4)));
    e.set(this, CombatController::fWalkSpeedMult, 1.0);
    e.set(this, CombatController::fRunSpeedMult, 1.0);
    let attacker = e.get(this, CombatController::pAttacker);
    engine_core::typed_call!(
        super::FAMILY,
        0x0088_4f80,
        super::actor_p2_speed::clear_cached_speeds(e, crate::word_as(attacker))
    );
    if mode == 1 {
        let mult = x87_quiet(e.global(MOVE_MODE_1_WALK_MULT));
        e.set(this, CombatController::fWalkSpeedMult, mult);
    } else if mode == 4 {
        let mult = x87_quiet(e.global(MOVE_MODE_4_RUN_MULT));
        e.set(this, CombatController::fRunSpeedMult, mult);
    }
    {
        let parameters = args![this, flags];
        e.inline_helper().call(0x0098_15f0, &parameters);
    };
}

// Typed from 009816d0
pub fn combat_controller_set_look_at_target(
    e: &mut Engine,
    this: Ptr<CombatController>,
    index: u8,
    point: Ptr<NiPoint3>,
    priority: u8,
) {
    let slot = this
        .addr()
        .wrapping_add(index as u32 * 0x0c)
        .wrapping_add(0x128);
    for word in 0..3 {
        let value = e.mem.u32(point.addr().wrapping_add(word * 4));
        e.mem.set_u32(slot.wrapping_add(word * 4), value);
    }
    e.mem.set_u8(
        this.addr().wrapping_add(index as u32).wrapping_add(0x140),
        priority,
    );
}

// Typed from 0098a580
pub fn update_group_search(e: &mut Engine, this: Ptr<CombatGroup>) {
    if e.get(this, CombatGroup::iInitializedMemberCount) != 0 {
        let count = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005a_4320,
            crate::scripts::conditions_p2::fn_005a4320(e, crate::word_as(this))
        );
        let ready = count == 0
            || e.get(this, CombatGroup::iFleeingMemberCount)
                >= e.get(this, CombatGroup::iInitializedMemberCount);
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            super::FAMILY,
            0x0097_ef30,
            super::methods::get_offset_3(e, crate::word_as(this))
        ))
        .bool()
        {
            if ready {
                {
                    let parameters = args![this];
                    e.inline_helper().call(0x0098_bae0, &parameters);
                };
            } else {
                for index in 0..count {
                    let target = {
                        let parameters = args![this, index];
                        e.inline_helper()
                            .call(0x0098_71c0, &parameters)
                            .ptr::<CombatTarget>()
                    };
                    let age = e
                        .call(
                            TIME_STAMP_AGE,
                            &args![target.byte_add(CombatTarget::fLastDetectedTimeStamp.off)],
                        )
                        .f64();
                    let limit = float_setting(e, 0x011c_e9b4);
                    if limit as f64 > age {
                        {
                            let parameters = args![this];
                            e.inline_helper().call(0x0098_bae0, &parameters);
                        };
                        break;
                    }
                }
            }
        } else if !ready {
            let mut old_enough = 0u32;
            let mut attacked = 0u32;
            for index in 0..count {
                let target = {
                    let parameters = args![this, index];
                    e.inline_helper()
                        .call(0x0098_71c0, &parameters)
                        .ptr::<CombatTarget>()
                };
                let age = e
                    .call(
                        TIME_STAMP_AGE,
                        &args![target.byte_add(CombatTarget::fLastDetectedTimeStamp.off)],
                    )
                    .f64();
                let limit = float_setting(e, 0x011c_e528);
                if limit as f64 <= age {
                    old_enough += 1;
                }
                if e.get(target, CombatTarget::sAttackerCount) != 0 {
                    attacked += 1;
                }
            }
            if attacked != 0 && old_enough == count {
                typed_call!(crate::ai::FAMILY, 0x0098_add0, crate::ai::combat_coordination::begin_group_search(e, this); inline);
            }
        }
    }
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0097_ef30,
        super::methods::get_offset_3(e, crate::word_as(this))
    ))
    .bool()
    {
        return;
    }
    let member = e.get(this, CombatGroup::pSearchingMember);
    if !member.is_null()
        && (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            super::FAMILY,
            0x008b_3b90,
            super::actor_pathing::is_pathing_failed(e, crate::word_as(member))
        ))
        .bool()
            || !(engine_core::typed_call!(
                super::FAMILY,
                0x008b_3bf0,
                super::actor_pathing::is_waiting_on_path(e, crate::word_as(member))
            ) != 0))
    {
        e.set(this, CombatGroup::pSearchingMember, Ptr::NULL);
    }
    let search_timer = this.byte_add(CombatGroup::SEARCH_UPDATE_TIMER);
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_7f80,
        crate::ai::process_actions::highprocess_test_clock(e, crate::word_as(search_timer))
    ))
    .bool()
    {
        return;
    }
    let grid_slot = this.byte_add(CombatGroup::spPathingLOSGridMap.off);
    if ni_pointer_get(e, grid_slot) != 0 {
        let grid = ni_pointer_get(e, grid_slot);
        let travelled = engine_core::typed_call!(super::FAMILY, 0x004a_7bd0, super::records::virtual_actor_path_handler_get_distance_traveled(e, crate::word_as(grid)); registers grid).f64();
        let limit: f64 = e.global(PATH_PROGRESS_LIMIT);
        if travelled > limit {
            let grid = ni_pointer_get(e, grid_slot);
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006e_05b0,
                crate::pathing::los_grid::reset(e, crate::word_as(grid))
            );
            let searches = e.get(this, CombatGroup::iSearchCount);
            e.set(this, CombatGroup::iSearchCount, searches.wrapping_add(1));
            engine_core::typed_call!(
                super::FAMILY,
                0x0097_f220,
                super::methods::set_float_minus_one(
                    e,
                    crate::word_as(this.byte_add(CombatGroup::SEARCH_AREA_UPDATE_TIMER))
                )
            );
        }
    }
    let mut area_moved = false;
    let area_timer = this.byte_add(CombatGroup::SEARCH_AREA_UPDATE_TIMER);
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_7f80,
        crate::ai::process_actions::highprocess_test_clock(e, crate::word_as(area_timer))
    ))
    .bool()
    {
        area_moved = typed_call!(crate::ai::FAMILY, 0x0098_afb0, crate::ai::combat_coordination::combat_group_update_search_area(e, this); inline);
        let delay = float_setting(e, 0x011c_f870);
        engine_core::typed_call!(
            super::FAMILY,
            0x008d_7f40,
            super::methods::highprocess_update_clock(
                e,
                crate::word_as(area_timer),
                crate::word_as(delay)
            )
        );
    }
    let centre = this.byte_add(CombatGroup::SEARCH_CENTER);
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_7a00,
        crate::forms::operations::bgs_world_location_is_location_loaded(e, crate::word_as(centre))
    ) {
        if ni_pointer_get(e, grid_slot) == 0 || area_moved {
            rebuild_search_grid(e, this);
        }
    } else if ni_pointer_get(e, grid_slot) != 0 {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(grid_slot),
                engine_core::Ptr::new(0)
            )
        );
    }
    if ni_pointer_get(e, grid_slot) != 0 {
        feed_members_to_grid(e, this);
    }
    let delay = float_setting(e, 0x011c_e43c);
    engine_core::typed_call!(
        super::FAMILY,
        0x008d_7f40,
        super::methods::highprocess_update_clock(
            e,
            crate::word_as(search_timer),
            crate::word_as(delay)
        )
    );
    let members = engine_core::typed_call!(
        super::FAMILY,
        0x0099_0890,
        super::methods::bs_simple_array_get_offset(e, crate::word_as(this))
    );
    let chosen_index = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0094_4460,
        super::operations::playercharacter_query_in_order(
            e,
            crate::word_as(0u32),
            crate::word_as(members)
        )
    ))
    .u32();
    let chosen = engine_core::typed_call!(
        super::FAMILY,
        0x0090_3600,
        super::methods::highprocess_query_offset(
            e,
            crate::word_as(this),
            crate::word_as(chosen_index)
        )
    );
    let target = e.vcall(chosen, 0x42c, &args![]).u32();
    if chosen == e.global::<u32>(PLAYER) || target == 0 {
        return;
    }
    let entry: Ptr = e
        .call(
            0x0098_65d0,
            &engine_core::args![this, Ptr::<()>::new(target)],
        )
        .ptr();
    let manager = e.global::<u32>(DIALOGUE_MANAGER);
    let mut seen = false;
    if !entry.is_null() {
        let stamp = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_7f50,
            crate::pathing::search::first_float(
                e,
                crate::word_as(entry.byte_add(CombatTarget::fLastDetectedTimeStamp.off))
            )
        ))
        .f32();
        seen = stamp != -e.global::<f32>(MAX_FLOAT);
    }
    engine_core::typed_call!(super::FAMILY,0x0098_39b0,super::dialogue::start_line(e,crate::word_as(manager),crate::word_as(chosen),crate::word_as(target),crate::word_as(4u32),crate::word_as(seen as u32),crate::word_as(0u32),crate::word_as(0u32)); words manager, chosen, target, 4u32, seen as u32, 0u32, 0u32);
}

// Typed from 0098add0
pub fn begin_group_search(e: &mut Engine, this: Ptr<CombatGroup>) {
    let targets = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005a_4320,
        crate::scripts::conditions_p2::fn_005a4320(e, crate::word_as(this))
    );
    typed_call!(
        super::FAMILY, 0x0098_c0d0,
        super::group::rebuild_locations(e, this.cast()); inline
    );
    typed_call!(crate::ai::FAMILY, 0x0098_b100, crate::ai::combat_coordination::search_location_center(e, this); inline);
    typed_call!(
        super::FAMILY, 0x0098_b8c0,
        super::group::build_doors(e, this.cast()); inline
    );
    e.set(this, CombatGroup::iSearchCount, 1);
    let half: f32 = e.global(HALF_FLOAT);
    engine_core::typed_call!(
        super::FAMILY,
        0x008d_7f40,
        super::methods::highprocess_update_clock(
            e,
            crate::word_as(this.byte_add(CombatGroup::SEARCH_UPDATE_TIMER)),
            crate::word_as(half)
        )
    );
    let area_delay = float_setting(e, 0x011c_f870);
    engine_core::typed_call!(
        super::FAMILY,
        0x008d_7f40,
        super::methods::highprocess_update_clock(
            e,
            crate::word_as(this.byte_add(CombatGroup::SEARCH_AREA_UPDATE_TIMER)),
            crate::word_as(area_delay)
        )
    );
    e.with_stack(0x20, |e, locals| {
        let newest = locals;
        let newest_actor = locals.byte_add(4);
        let second_newest = locals.byte_add(8);
        let second_actor = locals.byte_add(0xc);
        let scratch = locals.byte_add(0x10);
        let now = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5dd0,
            crate::cell_refs::fields::extradataobjects_read_hit_clock(e)
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5de0,
            crate::cell_refs::methods::extradataobjects_construct(
                e,
                crate::word_as(scratch),
                crate::word_as(now)
            )
        );
        let started = e.mem.f32(scratch.addr());
        e.set(this, CombatGroup::fSearchStartedTimeStamp, started);
        let lowest = -e.global::<f32>(MAX_FLOAT);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5de0,
            crate::cell_refs::methods::extradataobjects_construct(
                e,
                crate::word_as(newest),
                crate::word_as(lowest)
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5de0,
            crate::cell_refs::methods::extradataobjects_construct(
                e,
                crate::word_as(second_newest),
                crate::word_as(lowest)
            )
        );
        e.mem.set_u32(newest_actor.addr(), 0);
        e.mem.set_u32(second_actor.addr(), 0);
        for index in 0..targets {
            let target = {
                let parameters = args![this, index];
                e.inline_helper()
                    .call(0x0098_71c0, &parameters)
                    .ptr::<CombatTarget>()
            };
            e.set(target, CombatTarget::sLastSearchNoticed, 0);
            let detected_at = target.byte_add(CombatTarget::fLastDetectedTimeStamp.off);
            let noticed_at = target.byte_add(CombatTarget::fLastNoticedTimeStamp.off);
            let detected = time_stamp(e, detected_at) as f64;
            if (time_stamp(e, newest) as f64) < detected {
                let bits = e.mem.u32(detected_at.addr());
                e.mem.set_u32(newest.addr(), bits);
                let actor = e.mem.u32(target.addr());
                e.mem.set_u32(newest_actor.addr(), actor);
            } else {
                let noticed = time_stamp(e, noticed_at) as f64;
                if (time_stamp(e, second_newest) as f64) < noticed {
                    let bits = e.mem.u32(noticed_at.addr());
                    e.mem.set_u32(second_newest.addr(), bits);
                    let actor = e.mem.u32(target.addr());
                    e.mem.set_u32(second_actor.addr(), actor);
                }
            }
        }
    });
    for timer in [
        CombatGroup::DETECTION_DIALOGUE_TIMERS,
        CombatGroup::DETECTION_DIALOGUE_TIMERS + 8,
    ] {
        let high = float_setting(e, 0x011c_e35c);
        let low = float_setting(e, 0x011c_f24c);
        let delay = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_6b70,
            crate::forms::operations::random_float(e, crate::word_as(low), crate::word_as(high))
        );
        engine_core::typed_call!(
            super::FAMILY,
            0x008d_7f40,
            super::methods::highprocess_update_clock(
                e,
                crate::word_as(this.byte_add(timer)),
                crate::word_as(delay)
            )
        );
    }
}

// Typed from 0098afb0
pub fn combat_group_update_search_area(e: &mut Engine, this: Ptr<CombatGroup>) -> bool {
    typed_call!(
        super::FAMILY, 0x0098_c0d0,
        super::group::rebuild_locations(e, this.cast()); inline
    );
    e.with_stack(0x10, |e, old_centre| {
        copy_location(e, old_centre, this.byte_add(CombatGroup::SEARCH_CENTER));
        let old_radius = e.get(this, CombatGroup::fSearchRadius);
        typed_call!(crate::ai::FAMILY, 0x0098_b100, crate::ai::combat_coordination::search_location_center(e, this); inline);
        let new_radius = e.get(this, CombatGroup::fSearchRadius) as f64;
        let margin: f64 = e.global(SEARCH_AREA_MARGIN);
        let old = old_radius as f64;
        let mut moved = false;
        if old > (x87_step(new_radius) + margin).value() || old < (x87_step(new_radius) - margin).value() {
            moved = true;
        } else {
            let squared = f64::from(engine_core::typed_call!(crate::forms::FAMILY, 0x00527a40, crate::forms::forms_016::bgs_world_location_get_distance_squared(e, crate::word_as(old_centre), crate::word_as(this.byte_add(CombatGroup::SEARCH_CENTER)))));
            let limit: f64 = e.global(SEARCH_AREA_MOVE_LIMIT);
            if squared > limit {
                moved = true;
            }
        }
        if moved {
            typed_call!(
            super::FAMILY, 0x0098_b8c0,
            super::group::build_doors(e, this.cast()); inline
        );
        }
        moved
    })
}

// Typed from 0098b100
pub fn search_location_center(e: &mut Engine, this: Ptr<CombatGroup>) {
    e.with_stack(8, |e, radii| {
        e.mem.set_f32(radii.addr(), 0.0);
        e.mem.set_f32(radii.addr() + 4, 0.0);
        let locations = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_8750,
            crate::ai::run_00988750::fn_00988750(e, crate::word_as(this))
        );
        if locations != 0 {
            centre_from_locations(e, this, locations, radii);
        } else if typed_call!(
            leaf::FAMILY,
            0x0084_e3a0,
            leaf::word_at_c(e, this.byte_add(CombatGroup::SEARCH_CENTER))
        ) == 0
        {
            centre_from_members(e, this, radii);
        }
    });
}

// Typed from 0098bc00
pub fn combat_group_find_search_location(
    e: &mut Engine,
    this: Ptr<CombatGroup>,
    actor: Ptr,
    minimum: u8,
    reference: Ptr,
) -> Ptr {
    let process = e.vcall(actor.addr(), 0x428, &args![]).u32();
    e.with_stack(0x10, |e, location| {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5650,
            crate::cell_refs::operations::tes_object_refr_get_world_location(
                e,
                crate::word_as(actor),
                crate::word_as(location)
            )
        );
        let mut best_index = u32::MAX;
        let mut best = 0.0f32;
        let count = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_8750,
            crate::ai::run_00988750::fn_00988750(e, crate::word_as(this))
        );
        for index in 0..count {
            let entry = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0098_8770,
                crate::ai::run_00988750::fn_00988770(
                    e,
                    crate::word_as(this),
                    crate::word_as(index)
                )
            ))
            .ptr::<CombatSearchLocation>();
            let score = {
                let parameters = args![entry];
                e.inline_helper().call(0x0098_5bb0, &parameters).f32()
            };
            let mut bonus = 0.0f32;
            if !reference.is_null()
                && typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, entry))
                    == typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference))
            {
                let reference_point =
                    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, reference));
                let entry_point = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, entry));
                if engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_90c0,
                    crate::cell_refs::multiboundmarkerdata::multi_bound_marker_data_extents_equal(
                        e,
                        crate::word_as(entry_point),
                        crate::word_as(reference_point)
                    )
                ) {
                    let five: f64 = e.global(FIVE_DOUBLE);
                    bonus = (x87_step(f64::from(bonus)) + five).single();
                }
            }
            if minimum as f64 > (x87_step(score as f64) + bonus as f64).value() {
                continue;
            }

            let _ = {
                let parameters = args![entry, location];
                e.inline_helper().call(0x0098_5b40, &parameters).f32()
            };
            if best > score {
                continue;
            }
            if process != 0 {
                let state = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0058_6150,
                    crate::cell_refs::records::get_tes_world_space_p_music_type(
                        e,
                        crate::word_as(process)
                    )
                )
                .addr();
                if !e
                    .call(
                        COMBAT_STATE_CHECK_MOVEMENT,
                        &args![state, entry, 1u32, 0u32],
                    )
                    .bool()
                {
                    continue;
                }
            }
            best_index = index;
            best = score;
        }
        if best_index == u32::MAX {
            Ptr::NULL
        } else {
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0098_8770,
                crate::ai::run_00988750::fn_00988770(
                    e,
                    crate::word_as(this),
                    crate::word_as(best_index)
                )
            ))
            .ptr()
        }
    })
}

// Typed from 0098c3d0
pub fn combat_group_find_search_door(
    e: &mut Engine,
    this: Ptr<CombatGroup>,
    actor: Ptr,
    radius: f32,
    check_space: u8,
) -> Ptr {
    if e.vcall(actor.addr(), 0x21c, &args![]).bool() {
        let extra = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(actor))
        );
        if e.vcall(extra + 0x30, 0x28, &args![]).bool() {
            return Ptr::NULL;
        }
    }
    let process = e.vcall(actor.addr(), 0x428, &args![]).u32();
    let doors = this.byte_add(CombatGroup::SEARCH_TELEPORT_DOORS);
    e.with_stack(0x20, |e, frame| {
        let actor_location = frame;
        let door_location = frame.byte_add(0x10);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5650, crate::cell_refs::operations::tes_object_refr_get_world_location(e, crate::word_as(actor), crate::word_as(actor_location)));
        let mut found = 0u32;
        let mut best = to_float(f64::from(radius) * f64::from(radius));
        let mut index = 0u32;
        while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, doors)) {
            let door = engine_core::typed_call!(crate::pathing::FAMILY, 0x006a_7af0, crate::pathing::navmesh::entry_12_of(e, crate::word_as(doors), crate::word_as(index)));
            index += 1;
            let reference = e.mem.u32(door);
            if reference == 0 || e.mem.u32(door + 4) == 0 {
                continue;
            }
            let attempts = e.mem.u8(door + 8) as u32;
            let limit = int_setting(e, 0x011c_fc98);
            if attempts > limit || e.mem.u8(door + 0xa) != 0 || e.mem.u8(door + 9) != 0 {
                continue;
            }
            let teleport = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_8e50, crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(e, crate::word_as(reference)))).u32();
            if teleport == 0 {
                continue;
            }
            if check_space != 0 {
                let can_exist = e.with_stack(0x10, |e, space_location| {
                    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_a390, crate::cell_refs::operations::door_teleport_data_get_teleport_world_location(e, crate::word_as(teleport), crate::word_as(space_location)));
                    engine_core::typed_call!(super::FAMILY, 0x009a_96f0, super::combat_utilities::sectors::combat_utilities_can_actor_exist_in_space(e, crate::word_as(actor), crate::word_as(space_location)))
                });
                if !can_exist {
                    continue;
                }
            }
            let reference = e.mem.u32(door);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5650, crate::cell_refs::operations::tes_object_refr_get_world_location(e, crate::word_as(reference), crate::word_as(door_location)));
            if process != 0 {
                let state = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_6150, crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(process))).addr();
                if !e
                    .call(
                        COMBAT_STATE_CHECK_MOVEMENT,
                        &args![state, door_location, 1u32, 0u32],
                    )
                    .bool()
                {
                    continue;
                }
            }
            let squared = engine_core::typed_call!(crate::forms::FAMILY, 0x00527a40, crate::forms::forms_016::bgs_world_location_get_distance_squared(e, crate::word_as(actor_location), crate::word_as(door_location)));
            if best > squared {
                found = e.mem.u32(door);
                best = squared;
            }
        }
        Ptr::new(found)
    })
}

// Typed from 0098cd50
pub fn nearest_other_member(
    e: &mut Engine,
    this: Ptr<CombatGroup>,
    actor: Ptr,
    preferred: Ptr,
    radius: f32,
) -> Ptr {
    let mut best = to_float(f64::from(radius) * f64::from(radius));
    let mut found = 0u32;
    let position_ptr = e.vcall(actor.addr(), 0x1f4, &args![]).u32();
    e.with_stack(0x20, |e, frame| {
        let position = frame;
        let difference = frame.byte_add(0x10);
        copy_point(e, position, position_ptr);
        let members = engine_core::typed_call!(
            super::FAMILY,
            0x0099_0890,
            super::methods::bs_simple_array_get_offset(e, crate::word_as(this))
        );
        for index in 0..members {
            let other = engine_core::typed_call!(
                super::FAMILY,
                0x0090_3600,
                super::methods::highprocess_query_offset(
                    e,
                    crate::word_as(this),
                    crate::word_as(index)
                )
            );
            if other == actor.addr() {
                continue;
            }
            let other_position = e.vcall(other, 0x1f4, &args![]).u32();
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(other_position),
                    crate::word_as(difference),
                    crate::word_as(position)
                )
            );
            let mut squared = engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x004a_7290,
                crate::pathing::point::length_squared(e, crate::word_as(difference))
            );
            if other == preferred.addr() {
                let divisor: f64 = e.global(TWO_AND_QUARTER_DOUBLE);
                squared = (x87_step(f64::from(squared)) / divisor).single();
            }
            if best > squared {
                best = squared;
                found = other;
            }
        }
    });
    if found != 0 {
        let process = e.vcall(found, 0x428, &args![]).u32();
        if process != 0 {
            let state = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_6150,
                crate::cell_refs::records::get_tes_world_space_p_music_type(
                    e,
                    crate::word_as(process)
                )
            )
            .addr();
            let goal = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_58c0,
                crate::interface::interface_cpp::fn_007058c0(e, crate::word_as(state))
            );
            if goal != 0 && e.mem.u32(goal + 4) == actor.addr() {
                found = 0;
            }
        }
    }
    Ptr::new(found)
}

// Typed from 0098d030
pub fn drop_invalid_targets(e: &mut Engine, this: Ptr<CombatGroup>) {
    let mut targets = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005a_4320,
        crate::scripts::conditions_p2::fn_005a4320(e, crate::word_as(this))
    );
    if targets == 0 {
        return;
    }
    e.with_stack(4, |e, stamp| {
        let lowest = -e.global::<f32>(MAX_FLOAT);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5de0,
            crate::cell_refs::methods::extradataobjects_construct(
                e,
                crate::word_as(stamp),
                crate::word_as(lowest)
            )
        );
    });
    let mut index = 0u32;
    while index < targets {
        let target = engine_core::typed_call!(
            super::FAMILY,
            0x0098_71c0,
            super::combat_roster::target_at(e, this.cast(), index)
        )
        .cast::<CombatTarget>();
        if engine_core::typed_call!(
            super::FAMILY, 0x0098_7220,
            super::group::should_drop(e, this, target); inline
        ) {
            if targets == 1 {
                let radius: f32 = e.global(ONE_MILLION_FLOAT);
                let actor = e.get(target, CombatTarget::pActor);
                let mut speaker = engine_core::typed_call!(
                    super::FAMILY,
                    0x0098_9970,
                    super::combat_groups::combatgroup_query_get_world_location_2(
                        e,
                        this.cast(),
                        actor.cast(),
                        radius
                    )
                );
                if speaker.is_null() {
                    let player: Ptr = Ptr::new(e.global::<u32>(PLAYER));
                    speaker = engine_core::typed_call!(
                        super::FAMILY,
                        0x0098_9970,
                        super::combat_groups::combatgroup_query_get_world_location_2(
                            e,
                            this.cast(),
                            player,
                            radius
                        )
                    );
                }
                if !speaker.is_null() && {
                    let actor = e.get(target, CombatTarget::pActor);
                    !e.vcall(actor.addr(), 0x22c, &args![0u32]).bool()
                } {
                    let stamp = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x006a_7f50,
                        crate::pathing::search::first_float(
                            e,
                            crate::word_as(
                                target.byte_add(CombatTarget::fLastDetectedTimeStamp.off)
                            )
                        )
                    ))
                    .f32();
                    let kind = if stamp == -e.global::<f32>(MAX_FLOAT) {
                        5u32
                    } else {
                        8u32
                    };
                    let actor = e.get(target, CombatTarget::pActor);
                    let manager = e.global::<u32>(DIALOGUE_MANAGER);
                    engine_core::typed_call!(super::FAMILY,0x0098_39b0,super::dialogue::start_line(e,crate::word_as(manager),crate::word_as(speaker),crate::word_as(actor),crate::word_as(4u32),crate::word_as(kind),crate::word_as(1u32),crate::word_as(0u32)); words manager, speaker, actor, 4u32, kind, 1u32, 0u32);
                }
            }
            engine_core::typed_call!(
                super::FAMILY,
                0x0098_6560,
                super::combat_roster::remove_target_at(e, this.cast(), index)
            );
            index = index.wrapping_sub(1);
            targets = targets.wrapping_sub(1);
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 0098d1a0
pub fn run_group_strategy(e: &mut Engine, this: Ptr<CombatGroup>) {
    let choose_timer = this.byte_add(CombatGroup::CHOOSE_STRATEGY_TIMER);
    let update_timer = this.byte_add(CombatGroup::UPDATE_STRATEGY_TIMER);
    if engine_core::typed_call!(
        super::FAMILY,
        0x0099_0890,
        super::methods::bs_simple_array_get_offset(e, crate::word_as(this))
    ) <= 1
    {
        e.set(this, CombatGroup::pGroupStrategy, Ptr::NULL);
        e.set(this, CombatGroup::bStrategyForced, false);
        engine_core::typed_call!(
            super::FAMILY,
            0x008d_7f40,
            super::methods::highprocess_update_clock(e, crate::word_as(choose_timer), 0.0f32)
        );
        return;
    }
    if !e.get(this, CombatGroup::bStrategyForced)
        && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_7f80,
            crate::ai::process_actions::highprocess_test_clock(e, crate::word_as(choose_timer))
        ))
        .bool()
    {
        let strategy = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0099_00f0,
            crate::ai::combat_group_strategy::fn_009900f0(e, crate::word_as(this))
        ))
        .ptr::<()>();
        e.set(this, CombatGroup::pGroupStrategy, strategy);
        let delay: f32 = e.global(STRATEGY_DELAY);
        engine_core::typed_call!(
            super::FAMILY,
            0x008d_7f40,
            super::methods::highprocess_update_clock(
                e,
                crate::word_as(choose_timer),
                crate::word_as(delay)
            )
        );
        if !e.get(this, CombatGroup::pGroupStrategy).is_null() {
            let strategy = e.get(this, CombatGroup::pGroupStrategy);
            let index = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, strategy));
            e.set(this, CombatGroup::iLastGroupStrategyChosenIndex, index);
            e.with_stack(4, |e, stamp| {
                let now = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_5dd0,
                    crate::cell_refs::fields::extradataobjects_read_hit_clock(e)
                );
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_5de0,
                    crate::cell_refs::methods::extradataobjects_construct(
                        e,
                        crate::word_as(stamp),
                        crate::word_as(now)
                    )
                );
                let value = e.mem.f32(stamp.addr());
                e.set(this, CombatGroup::fLastGroupStrategyChosenTimeStamp, value);
            });
        }
    }
    if !e.get(this, CombatGroup::pGroupStrategy).is_null()
        && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_7f80,
            crate::ai::process_actions::highprocess_test_clock(e, crate::word_as(update_timer))
        ))
        .bool()
    {
        let strategy = e.get(this, CombatGroup::pGroupStrategy);
        if !e.vcall(strategy.addr(), 8, &args![this]).bool() {
            e.set(this, CombatGroup::pGroupStrategy, Ptr::NULL);
            e.set(this, CombatGroup::bStrategyForced, false);
        }
        engine_core::typed_call!(
            super::FAMILY,
            0x008d_7f40,
            super::methods::highprocess_update_clock(e, crate::word_as(update_timer), 1.0f32)
        );
    }
}

// Typed from 0098d2c0
pub fn cluster_group_members(e: &mut Engine, this: Ptr<CombatGroup>) {
    if e.mem.u8(CLUSTER_DISABLE) != 0 {
        return;
    }
    typed_call!(crate::ai::FAMILY, 0x0098_dc40, crate::ai::combat_coordination::refresh_cluster_centers(e, this); inline);
    let timer = this.byte_add(CombatGroup::CLUSTER_UPDATE_TIMER);
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_7f80,
        crate::ai::process_actions::highprocess_test_clock(e, crate::word_as(timer))
    ))
    .bool()
    {
        return;
    }
    let delay: f32 = e.global(CLUSTER_DELAY);
    engine_core::typed_call!(
        super::FAMILY,
        0x008d_7f40,
        super::methods::highprocess_update_clock(e, crate::word_as(timer), crate::word_as(delay))
    );
    let radius: f32 = e.global(CLUSTER_RADIUS);
    let radius_squared = (x87_step(radius as f64) * radius as f64).value();
    let four: f64 = e.global(FOUR_DOUBLE);
    let clusters = this.byte_add(CombatGroup::CLUSTER_ARRAY);
    let members = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0099_0890,
        super::methods::bs_simple_array_get_offset(e, crate::word_as(this))
    ))
    .i32();
    let members = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_8f20,
        crate::forms::methods::object_get_2(e, crate::word_as(members), crate::word_as(0x3fu32))
    ))
    .u32();

    e.with_stack(0x4700, |e, frame| {
        let matrix = frame.byte_add(0x600);
        let scratch_location = frame.byte_add(0x4600);
        let new_cluster = frame.byte_add(0x4610);
        let scratch_point = frame.byte_add(0x4620);
        let record = |index: u32| frame.byte_add(index.wrapping_mul(0x18));

        let cluster_of = |e: &Engine, index: u32| {
            let member = e.mem.u32(record(index).addr());
            e.mem.u32(member + CombatMember::pCluster.off)
        };
        let set_cluster = |e: &mut Engine, index: u32, cluster: u32| {
            let member = e.mem.u32(record(index).addr());
            e.mem.set_u32(member + CombatMember::pCluster.off, cluster);
        };
        let nearest_of = |e: &Engine, index: i32| {
            e.mem.i8(record(index as u32).addr().wrapping_add(0x14)) as i32
        };
        let cell = |row: u32, column: u32| matrix.addr() + row * 0x100 + column * 4;
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1050,
            crate::dispatch::math::construct_array(
                e,
                crate::word_as(frame),
                0x18u32,
                crate::word_as(0x40u32),
                0x0098_dc20u32
            )
        );
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(frame),
                crate::word_as(0u32),
                0x600u32
            )
        );
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(matrix),
                crate::word_as(0u32),
                0x4000u32
            )
        );
        for index in 0..members {
            let member = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0098_8790,
                crate::ai::run_00988750::fn_00988790(
                    e,
                    crate::word_as(this),
                    crate::word_as(index)
                )
            );
            e.mem.set_u32(record(index).addr(), member);
            let actor = e.mem.u32(member);
            let world = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5650,
                crate::cell_refs::operations::tes_object_refr_get_world_location(
                    e,
                    crate::word_as(actor),
                    crate::word_as(scratch_location)
                )
            ))
            .ptr::<()>();
            copy_location(e, record(index).byte_add(4), world);
            e.mem.set_u8(record(index).addr() + 0x14, 0xff);
            let cluster = cluster_of(e, index);
            if cluster != 0 {
                let squared = f64::from(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x00527a40,
                    crate::forms::forms_016::bgs_world_location_get_distance_squared(
                        e,
                        crate::word_as(cluster),
                        crate::word_as(record(index).byte_add(4))
                    )
                ));
                if (x87_step(radius_squared) * four).value() < squared {
                    let count = e.mem.u32(cluster + 0x10);
                    e.mem.set_u32(cluster + 0x10, count.wrapping_sub(1));
                    set_cluster(e, index, 0);
                }
            }
        }

        let mut index = 0u32;
        while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, clusters)) {
            let slot = engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006a_7ad0,
                crate::pathing::search::element(e, crate::word_as(clusters), crate::word_as(index))
            );
            let cluster = e.mem.u32(slot);
            if e.mem.u32(cluster + 0x10) == 0 {
                engine_core::typed_call!(
                    super::FAMILY,
                    0x009a_4320,
                    super::methods::bs_simple_array_body_part_move_items(
                        e,
                        crate::word_as(clusters),
                        crate::word_as(index),
                        1u32
                    )
                );
                engine_core::typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_1030,
                    crate::draw_f::memory::operator_delete(e, crate::word_as(cluster))
                );
                index = index.wrapping_sub(1);
            }
            index = index.wrapping_add(1);
        }

        for row in 0..members {
            if cluster_of(e, row) != 0 {
                continue;
            }
            let mut best = e.global::<f32>(MAX_FLOAT);
            let mut best_column = 0u8;
            for column in 0..members {
                if row == column {
                    continue;
                }
                if e.mem.f32(cell(row, column)) == 0.0 {
                    let squared = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x00527a40,
                        crate::forms::forms_016::bgs_world_location_get_distance_squared(
                            e,
                            crate::word_as(record(row).byte_add(4)),
                            crate::word_as(record(column).byte_add(4))
                        )
                    );
                    e.mem.set_f32(cell(row, column), squared);
                    e.mem.set_f32(cell(column, row), squared);
                }
                let squared = e.mem.f32(cell(row, column));
                if best > squared {
                    best_column = crate::word_as(column);
                    best = squared;
                }
            }
            e.mem.set_u8(record(row).addr() + 0x14, best_column);
        }

        for first in 0..members {
            if cluster_of(e, first) != 0 {
                continue;
            }
            let second = nearest_of(e, first as i32);
            if nearest_of(e, second) != i32::from(crate::word_as::<i8>(first)) {
                continue;
            }
            let memory = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, 0x14u32)
            )
            .addr();
            let cluster = if memory != 0 {
                engine_core::typed_call!(
                    super::FAMILY,
                    0x0098_dc00,
                    super::lifecycle::combatgroup_construct(
                        e,
                        crate::word_as(Ptr::<()>::new(memory))
                    )
                )
                .addr()
            } else {
                0
            };
            e.mem.set_u32(new_cluster.addr(), cluster);
            engine_core::typed_call!(
                super::FAMILY,
                0x007c_b2e0,
                super::components::hitdata_update_array_reserve_slot(
                    e,
                    crate::word_as(clusters),
                    crate::word_as(new_cluster)
                )
            );
            let cluster = e.mem.u32(new_cluster.addr());
            set_cluster(e, first, cluster);
            set_cluster(e, second as u32, cluster);
            let first_point = typed_call!(
                leaf::FAMILY,
                0x0068_15c0,
                leaf::same_word(e, record(second as u32).byte_add(4))
            );
            let second_point = typed_call!(
                leaf::FAMILY,
                0x0068_15c0,
                leaf::same_word(e, record(first).byte_add(4))
            );
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0043_9e90,
                crate::pathing::point::add(
                    e,
                    crate::word_as(second_point),
                    crate::word_as(scratch_point),
                    crate::word_as(first_point)
                )
            );
            let two: f32 = e.global(TWO_FLOAT);
            engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0049_41c0,
                crate::animation::anim_object::vector_scale_inverse(
                    e,
                    crate::word_as(scratch_point),
                    crate::word_as(two)
                )
            );
            let space = typed_call!(
                leaf::FAMILY,
                0x0084_e3a0,
                leaf::word_at_c(e, record(first).byte_add(4))
            );
            {
                let parameters = args![Ptr::<()>::new(cluster), scratch_point, space];
                e.inline_helper().call(0x0098_9010, &parameters);
            };
        }

        let mut first_index = 0u32;
        while first_index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, clusters)) {
            let slot = engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006a_7ad0,
                crate::pathing::search::element(
                    e,
                    crate::word_as(clusters),
                    crate::word_as(first_index)
                )
            );
            let kept = e.mem.u32(slot);
            let mut other_index = first_index + 1;
            while other_index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, clusters))
            {
                let slot = engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x006a_7ad0,
                    crate::pathing::search::element(
                        e,
                        crate::word_as(clusters),
                        crate::word_as(other_index)
                    )
                );
                let other = e.mem.u32(slot);
                let squared = f64::from(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x00527a40,
                    crate::forms::forms_016::bgs_world_location_get_distance_squared(
                        e,
                        crate::word_as(kept),
                        crate::word_as(other)
                    )
                ));
                if radius_squared > squared {
                    for member_index in 0..members {
                        if cluster_of(e, member_index) == other {
                            set_cluster(e, member_index, kept);
                        }
                    }
                    engine_core::typed_call!(
                        crate::draw_f::FAMILY,
                        0x0040_1030,
                        crate::draw_f::memory::operator_delete(e, crate::word_as(other))
                    );
                    engine_core::typed_call!(
                        super::FAMILY,
                        0x009a_4320,
                        super::methods::bs_simple_array_body_part_move_items(
                            e,
                            crate::word_as(clusters),
                            crate::word_as(other_index),
                            1u32
                        )
                    );
                    other_index = other_index.wrapping_sub(1);
                }
                other_index = other_index.wrapping_add(1);
            }
            first_index += 1;
        }

        for index in 0..members {
            if cluster_of(e, index) != 0 {
                continue;
            }
            let mut found = 0u32;
            let mut chain = nearest_of(e, index as i32);
            while found == 0 {
                found = cluster_of(e, chain as u32);
                chain = nearest_of(e, chain);
            }
            let squared = f64::from(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x00527a40,
                crate::forms::forms_016::bgs_world_location_get_distance_squared(
                    e,
                    crate::word_as(record(index).byte_add(4)),
                    crate::word_as(found)
                )
            ));
            if radius_squared > squared {
                set_cluster(e, index, found);
                chain = nearest_of(e, index as i32);
                while cluster_of(e, chain as u32) == 0 {
                    set_cluster(e, chain as u32, found);
                    chain = nearest_of(e, chain);
                }
            }
        }
    });
    typed_call!(crate::ai::FAMILY, 0x0098_dc40, crate::ai::combat_coordination::refresh_cluster_centers(e, this); inline);
}

// Typed from 0098dc40
pub fn refresh_cluster_centers(e: &mut Engine, this: Ptr<CombatGroup>) {
    let clusters = this.byte_add(CombatGroup::CLUSTER_ARRAY);
    let mut index = 0u32;
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, clusters)) {
        let slot = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_7ad0,
            crate::pathing::search::element(e, crate::word_as(clusters), crate::word_as(index))
        );
        let cluster = e.mem.u32(slot);
        {
            let parameters = args![Ptr::<()>::new(cluster), Ptr::<()>::new(ZERO_POINT)];
            e.inline_helper().call(0x0098_ddd0, &parameters);
        };
        e.mem.set_u32(cluster + 0x10, 0);
        index += 1;
    }
    let members = engine_core::typed_call!(
        super::FAMILY,
        0x0099_0890,
        super::methods::bs_simple_array_get_offset(e, crate::word_as(this))
    );
    for member_index in 0..members {
        let member = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_8790,
            crate::ai::run_00988750::fn_00988790(
                e,
                crate::word_as(this),
                crate::word_as(member_index)
            )
        ))
        .ptr::<CombatMember>();
        let cluster = e.get(member, CombatMember::pCluster);
        if cluster.is_null() {
            continue;
        }
        e.with_stack(0xc, |e, sum| {
            let centre = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, cluster));
            copy_point(e, sum, centre);
            let actor = e.get(member, CombatMember::pActor);
            let position = e.vcall(actor.addr(), 0x1f4, &args![]).u32();
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0063_c8a0,
                crate::pathing::point::add_to(e, crate::word_as(sum), crate::word_as(position))
            );
            {
                let parameters = args![cluster, sum];
                e.inline_helper().call(0x0098_ddd0, &parameters);
            };
        });
        let count = e.mem.u32(cluster.addr() + 0x10);
        e.mem.set_u32(cluster.addr() + 0x10, count.wrapping_add(1));
    }
    let mut index = 0u32;
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, clusters)) {
        let slot = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_7ad0,
            crate::pathing::search::element(e, crate::word_as(clusters), crate::word_as(index))
        );
        let cluster = e.mem.u32(slot);
        e.with_stack(0xc, |e, centre| {
            let point = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, cluster));
            copy_point(e, centre, point);
            let count = e.mem.u32(cluster + 0x10);
            engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0049_41c0,
                crate::animation::anim_object::vector_scale_inverse(
                    e,
                    crate::word_as(centre),
                    count as f32
                )
            );
            {
                let parameters = args![Ptr::<()>::new(cluster), centre];
                e.inline_helper().call(0x0098_ddd0, &parameters);
            };
        });
        index += 1;
    }
}

// Typed from 0098de90
pub fn combat_group_save_game(e: &mut Engine, this: Ptr<CombatGroup>, buffer: Ptr) {
    let clusters = this.byte_add(CombatGroup::CLUSTER_ARRAY);
    let count = array_count(e, clusters);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5f60,
        crate::save::savegame_buffer::save_variable_sized_value(
            e,
            crate::word_as(buffer),
            crate::word_as(count)
        )
    );
    for index in 0..count {
        let slot = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_7ad0,
            crate::pathing::search::element(e, crate::word_as(clusters), crate::word_as(index))
        );
        let cluster = e.mem.u32(slot);
        engine_core::typed_call!(
            super::FAMILY,
            0x0098_5ae0,
            super::lifecycle::combatgroup_call_member_save_bytes(
                e,
                crate::word_as(Ptr::<()>::new(cluster)),
                crate::word_as(buffer),
                this.addr()
            )
        );
    }
    let targets = this.byte_add(CombatGroup::TARGET_ARRAY);
    let count = array_count(e, targets);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5f60,
        crate::save::savegame_buffer::save_variable_sized_value(
            e,
            crate::word_as(buffer),
            crate::word_as(count)
        )
    );
    for index in 0..count {
        let target = e
            .call(TARGET_AT, &args![targets, index])
            .ptr::<CombatTarget>();
        {
            let parameters = args![target, buffer, this.addr()];
            e.inline_helper().call(0x0098_56e0, &parameters);
        };
    }
    let members = this.byte_add(CombatGroup::MEMBER_ARRAY);
    let count = array_count(e, members);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5f60,
        crate::save::savegame_buffer::save_variable_sized_value(
            e,
            crate::word_as(buffer),
            crate::word_as(count)
        )
    );
    for index in 0..count {
        let member = e
            .call(MEMBER_AT, &args![members, index])
            .ptr::<CombatMember>();
        {
            let parameters = args![member, buffer, this];
            e.inline_helper().call(0x0098_59c0, &parameters);
        };
    }
    let strategy = e.get(this, CombatGroup::pGroupStrategy);
    let index = if strategy.is_null() {
        u32::MAX
    } else {
        typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, strategy))
    };
    e.with_stack(4, |e, byte| {
        e.mem.set_u8(byte.addr(), crate::word_as(index));
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(byte),
                1u32,
                0u32
            )
        );
    });
    save_field(e, buffer, this, CombatGroup::bStrategyForced.off, 1);
    save_timer(e, buffer, this, CombatGroup::CHOOSE_STRATEGY_TIMER);
    save_timer(e, buffer, this, CombatGroup::UPDATE_STRATEGY_TIMER);
    save_field(
        e,
        buffer,
        this,
        CombatGroup::iLastGroupStrategyChosenIndex.off,
        4,
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5f90,
        crate::ai::combat_procedures::combat_time_stamp_save_game(
            e,
            crate::word_as(this.byte_add(CombatGroup::fLastGroupStrategyChosenTimeStamp.off)),
            crate::word_as(buffer)
        )
    );
    save_timer(e, buffer, this, CombatGroup::AVOID_THREAT_DIALOGUE_TIMER);
    save_timer(e, buffer, this, CombatGroup::CLUSTER_UPDATE_TIMER);
    save_timer(e, buffer, this, CombatGroup::TARGET_UPDATE_TIMER);
    for timer in 0..10u32 {
        save_timer(
            e,
            buffer,
            this,
            CombatGroup::DETECTION_DIALOGUE_TIMERS + timer * 8,
        );
    }
    save_field(e, buffer, this, CombatGroup::iSearchCount.off, 4);
    if e.get(this, CombatGroup::iSearchCount) != 0 {
        let member = e.get(this, CombatGroup::pSearchingMember);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5df0,
            crate::save::refs::save_form_id(
                e,
                crate::word_as(buffer),
                crate::word_as(member),
                0u32
            )
        );
        save_field(e, buffer, this, CombatGroup::SEARCH_FOCAL_POINT, 0xc);
        save_timer(e, buffer, this, CombatGroup::SEARCH_UPDATE_TIMER);
        save_timer(e, buffer, this, CombatGroup::SEARCH_AREA_UPDATE_TIMER);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_5f90,
            crate::ai::combat_procedures::combat_time_stamp_save_game(
                e,
                crate::word_as(this.byte_add(CombatGroup::fSearchStartedTimeStamp.off)),
                crate::word_as(buffer)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_7b70,
            crate::forms::lifecycle::bgs_world_location_save_game(
                e,
                crate::word_as(this.byte_add(CombatGroup::SEARCH_CENTER)),
                crate::word_as(buffer)
            )
        );
        save_field(e, buffer, this, CombatGroup::fSearchRadius.off, 4);
        let locations = this.byte_add(CombatGroup::SEARCH_LOCATIONS);
        let count = array_count(e, locations);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5f60,
            crate::save::savegame_buffer::save_variable_sized_value(
                e,
                crate::word_as(buffer),
                crate::word_as(count)
            )
        );
        for index in 0..count {
            let entry = e
                .call(SEARCH_LOCATION_ELEMENT, &args![locations, index])
                .ptr::<CombatSearchLocation>();
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0052_7b70,
                crate::forms::lifecycle::bgs_world_location_save_game(
                    e,
                    crate::word_as(entry),
                    crate::word_as(buffer)
                )
            );
            save_field(e, buffer, entry, CombatSearchLocation::fScore.off, 4);
            let target_id = e.get(entry, CombatSearchLocation::iTargetID);
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_5db0,
                crate::save::refs::save_numeric_form_id(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(target_id),
                    0u32
                )
            );
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x009a_5f90,
                crate::ai::combat_procedures::combat_time_stamp_save_game(
                    e,
                    crate::word_as(entry.byte_add(CombatSearchLocation::fTimeStamp.off)),
                    crate::word_as(buffer)
                )
            );
        }
        let doors = this.byte_add(CombatGroup::SEARCH_TELEPORT_DOORS);
        let count = array_count(e, doors);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5f60,
            crate::save::savegame_buffer::save_variable_sized_value(
                e,
                crate::word_as(buffer),
                crate::word_as(count)
            )
        );
        for index in 0..count {
            let door = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006a_7af0,
                crate::pathing::navmesh::entry_12_of(
                    e,
                    crate::word_as(doors),
                    crate::word_as(index)
                )
            ))
            .ptr::<()>();
            let reference = e.mem.u32(door.addr());
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_5df0,
                crate::save::refs::save_form_id(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(reference),
                    0u32
                )
            );
            let linked = e.mem.u32(door.addr() + 4);
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_5df0,
                crate::save::refs::save_form_id(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(linked),
                    0u32
                )
            );
            for offset in [8u32, 9, 0xa] {
                engine_core::typed_call!(
                    crate::save::FAMILY,
                    0x0086_5e50,
                    crate::save::savegame_buffer::save_bytes(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(door.byte_add(offset)),
                        1u32,
                        0u32
                    )
                );
            }
        }
        let grid_slot = this.byte_add(CombatGroup::spPathingLOSGridMap.off);
        let has_grid = ni_pointer_get(e, grid_slot) != 0;
        e.with_stack(4, |e, flag| {
            e.mem.set_u8(flag.addr(), has_grid as u8);
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_5e50,
                crate::save::savegame_buffer::save_bytes(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(flag),
                    1u32,
                    0u32
                )
            );
        });
        if has_grid {
            let grid = ni_pointer_get(e, grid_slot);
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006e_0c40,
                crate::pathing::los_grid::grid_map_save_game(
                    e,
                    crate::word_as(grid),
                    crate::word_as(buffer)
                )
            );
        }
    }
    save_timer(e, buffer, this, CombatGroup::COMBAT_STRENGTH_TIMER);
    save_field(e, buffer, this, CombatGroup::fMemberCombatStrength.off, 4);
    save_field(
        e,
        buffer,
        this,
        CombatGroup::fAverageMemberDamagePerSecond.off,
        4,
    );
    save_field(e, buffer, this, CombatGroup::fTargetCombatStrength.off, 4);
    save_field(
        e,
        buffer,
        this,
        CombatGroup::fAverageTargetCombatStrength.off,
        4,
    );
    save_timer(e, buffer, this, CombatGroup::COMBAT_MUSIC_UPDATE_TIMER);
    save_field(e, buffer, this, CombatGroup::cCombatMusicState.off, 1);
}

// Typed from 009950c0
pub fn combat_planner_get_node_connections(e: &mut Engine, this: Ptr, node: Ptr, out: Ptr) -> bool {
    let me = this.addr();
    let n = node.addr();
    let base_cost = x87_quiet_bits(e.mem.u32(n));
    let at_root = engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(node))
    ) == 0;
    if at_root {
        engine_core::typed_call!(crate::ai::FAMILY, 0x0084_b5c0, crate::ai::process_tasks::bs_simple_array_set_reserved_size(e, crate::word_as(out), crate::word_as(0x10u32)); registers out, 0x10u32);
    }

    e.with_stack(0xc, |e, frame| {
        let f = frame.addr();
        let mut i = 0u32;
        loop {
            let state = e.mem.u32(n.wrapping_add(8));
            if i >= e.mem.u32(state.wrapping_add(0xdc)) {
                return true;
            }
            let goal = e
                .mem
                .u32(state.wrapping_add(i.wrapping_mul(8)).wrapping_add(0x5c));
            let kind = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, goal));
            let mut list = {let parameters=args![kind]; e.inline_helper().call(0x0099_57f0,&parameters).u32()};
            let mut connected = false;
            while list != 0 {
                let Some(step) = node_item(e, list) else {
                    break;
                };
                if !engine_core::typed_call!(super::FAMILY, 0x0099_4250, super::methods::get_offset_5(e, crate::word_as(step), 1u32)) || at_root {
                    'step: {




                        let excluded =
                            if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
                                e.site(0x0099_51b3, &[me, step])
                            } else {
                                None
                            };
                        let applies = match excluded {
                            Some(answer) => crate::word_as::<u8>(answer) != 0,
                            None => {
                                crate::word_as::<u8>(engine_core::typed_call!(super::FAMILY, 0x0099_57c0, super::methods::combatplanner_query_offset(e, crate::word_as(Ptr::<()>::new(step)), crate::word_as(Ptr::<()>::new(goal))))) != 0
                            }
                        };
                        let mut value =
                            typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, goal));
                        if engine_core::typed_call!(crate::ai::FAMILY, 0x0099_4830, crate::ai::run_009942d0::fn_00994830(e, crate::word_as(value))) {
                            let state = e.mem.u32(n.wrapping_add(8));
                            value = engine_core::typed_call!(super::FAMILY,0x0098_4470,super::factories::indexed_state(e,Ptr::new(state),value));
                        }
                        engine_core::typed_call!(super::FAMILY, 0x0099_5760, super::fields::combatplanner_set_minus_one(e, crate::word_as(Ptr::<()>::new(f))));
                        let holder = e.mem.u32(me.wrapping_add(0x2058));
                        let object = engine_core::typed_call!(crate::forms::FAMILY, 0x005e_3fc0, crate::forms::run_005e::impact_set_id(e, crate::word_as(holder)));
                        engine_core::typed_call!(super::FAMILY, 0x006e_cd40, super::fields::write_u32_at_4(e, crate::word_as(object), crate::word_as(f)));
                        if !applies {
                            break 'step;
                        }
                        let holder = e.mem.u32(me.wrapping_add(0x2058));
                        if !e
                            .vcall(step, 0, &args![holder, me.wrapping_add(0x205c), value])
                            .bool()
                        {
                            break 'step;
                        }
                        let holder = e.mem.u32(me.wrapping_add(0x2058));
                        let cost = e.vcall(step, 0xc, &args![holder, value]).f64();
                        let mut cost = x87_store32(cost);
                        let limit = x87_load32(e.mem.u32(COST_LIMIT));
                        if limit.partial_cmp(&x87_load32(cost)) != Some(Ordering::Greater) {
                            break 'step;
                        }
                        let block = scrap_new(e, me, 0xe4);
                        let world = if block != 0 {
                            engine_core::typed_call!(super::FAMILY, 0x0099_4e60, super::lifecycle::initialize(e, crate::word_as(block), crate::word_as(me.wrapping_add(0x205c)))).addr()
                        } else {
                            0
                        };
                        e.mem.set_u32(f + 4, world);
                        for first_list in [true,false] {
let mut effects=if first_list {
 engine_core::typed_call!(crate::scene::FAMILY,0x007d_6bb0,crate::scene::frame::member_at_14(e,crate::word_as(step))).addr()
} else {
 engine_core::typed_call!(crate::magic::FAMILY,0x0040_9140,crate::magic::enchantment_item::plus_1c(e,crate::word_as(step)))
};
                            while effects != 0 {
                                let Some(effect) = node_item(e, effects) else {
                                    break;
                                };
                                let world = e.mem.u32(f + 4);
                                let raw = typed_call!(
                                    leaf::FAMILY,
                                    0x0072_6070,
                                    leaf::word_at_4(e, effect)
                                );
                                let mapped = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(super::FAMILY, 0x0099_47f0, super::components::query_resolve_value(e, crate::word_as(world), crate::word_as(raw), crate::word_as(value)))).u32();
                                let effect_kind = typed_call!(
                                    leaf::FAMILY,
                                    0x0055_9450,
                                    leaf::word_at_0(e, effect)
                                );
                                engine_core::typed_call!(crate::ai::FAMILY, 0x009a_ae10, crate::ai::actor_state::invoke_state_value(e, crate::word_as(world), crate::word_as(effect_kind), crate::word_as(mapped)));
                                effects = engine_core::typed_call!(crate::env::FAMILY, 0x0062_d990, crate::env::trap::next_trigger(e, crate::word_as(effects)));
                            }
                        }
                        let mut j = 0u32;
                        loop {
                            let state = e.mem.u32(n.wrapping_add(8));
                            if j >= e.mem.u32(state.wrapping_add(0xdc)) {
                                break;
                            }
                            let pair = state.wrapping_add(j.wrapping_mul(8));
                            let other = e.mem.u32(pair.wrapping_add(0x5c));
                            let world = e.mem.u32(f + 4);
                            let raw =
                                typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, other));
                            let mapped = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(super::FAMILY, 0x0099_47f0, super::components::query_resolve_value(e, crate::word_as(world), crate::word_as(raw), crate::word_as(value)))).u32();
                            let other_kind =
                                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, other));
                            if !e
                                .call(WORLD_STATE_IS_TRUE, &args![world, other_kind, mapped])
                                .bool()
                            {
                                let block = scrap_new(e, me, 8);
                                let condition = if block != 0 {
                                    let other_kind = typed_call!(
                                        leaf::FAMILY,
                                        0x0055_9450,
                                        leaf::word_at_0(e, other)
                                    );
                                    engine_core::typed_call!(crate::animation::FAMILY, 0x004b_0680, crate::animation::anim_note_receiver::construct_type(e, crate::word_as(block), crate::word_as(other_kind), crate::word_as(mapped))).addr()
                                } else {
                                    0
                                };
                                let state = e.mem.u32(n.wrapping_add(8));
                                let pair = state.wrapping_add(j.wrapping_mul(8));
                                let extra = e.mem.u32(pair.wrapping_add(0x60));
                                let world = e.mem.u32(f + 4);
                                engine_core::typed_call!(super::FAMILY, 0x0099_4ea0, super::components::initialize_offset(e, crate::word_as(world), crate::word_as(condition), crate::word_as(extra)));
                            }
                            j = j.wrapping_add(1);
                        }
                        let mut needs = engine_core::typed_call!(crate::animation::FAMILY, 0x0048_d150, crate::animation::transform::rotate_of(e, crate::word_as(step))).addr();
                        while needs != 0 {
                            let Some(need) = node_item(e, needs) else {
                                break;
                            };
                            let world = e.mem.u32(f + 4);
                            let raw =
                                typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, need));
                            let mapped = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(super::FAMILY, 0x0099_47f0, super::components::query_resolve_value(e, crate::word_as(world), crate::word_as(raw), crate::word_as(value)))).u32();
                            let need_kind =
                                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, need));
                            if !e
                                .call(WORLD_STATE_IS_TRUE, &args![world, need_kind, mapped])
                                .bool()
                            {
                                let block = scrap_new(e, me, 8);
                                let condition = if block != 0 {
                                    let need_kind = typed_call!(
                                        leaf::FAMILY,
                                        0x0055_9450,
                                        leaf::word_at_0(e, need)
                                    );
                                    engine_core::typed_call!(crate::animation::FAMILY, 0x004b_0680, crate::animation::anim_note_receiver::construct_type(e, crate::word_as(block), crate::word_as(need_kind), crate::word_as(mapped))).addr()
                                } else {
                                    0
                                };
                                let world = e.mem.u32(f + 4);
                                engine_core::typed_call!(super::FAMILY, 0x0099_4ea0, super::components::initialize_offset(e, crate::word_as(world), crate::word_as(condition), crate::word_as(world)));
                            }
                            needs = engine_core::typed_call!(crate::env::FAMILY, 0x0062_d990, crate::env::trap::next_trigger(e, crate::word_as(needs)));
                        }
                        cost = x87_store32(x87_add(x87_load32(cost), x87_m32(base_cost)));
                        connected = true;
                        let key = engine_core::typed_call!(super::FAMILY, 0x0099_50a0, super::operations::query(e, crate::word_as(this), crate::word_as(f + 4)));
                        let status = e
                            .call(0x006b_8fe0, &args![this, key, x87_quiet_bits(cost), f + 8])
                            .u32();
                        match status {
                            0 => {
                                let entry = e.mem.u32(f + 8);
                                let world = e.mem.u32(f + 4);
                                e.mem.set_u32(entry.wrapping_add(8), world);
                                let entry = e.mem.u32(f + 8);
                                e.mem.set_u32(entry.wrapping_add(4), x87_store32(0.0));
                            }
                            1 => {}
                            _ => break 'step,
                        }
                        let block = scrap_new(e, me, 0x10);
                        let link = if block != 0 {
                            let state = e.mem.u32(n.wrapping_add(8));
                            let pair = state.wrapping_add(i.wrapping_mul(8));
                            let extra = e.mem.u32(pair.wrapping_add(0x60));
                            engine_core::typed_call!(super::FAMILY, 0x0099_5780, super::lifecycle::combatplanner_construct(e, crate::word_as(Ptr::<()>::new(block)), crate::word_as(step), crate::word_as(value), crate::word_as(extra))).addr()
                        } else {
                            0
                        };
                        let word = e.mem.u32(f);
                        e.mem.set_u32(link.wrapping_add(0xc), word);
                        let entry = e.mem.u32(f + 8);
                        e.mem.set_u32(entry.wrapping_add(0xc), link);
                        engine_core::typed_call!(super::FAMILY, 0x007c_b2e0, super::components::hitdata_update_array_reserve_slot(e, crate::word_as(out), crate::word_as(f + 8)));
                    }
                }
                list = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list));
            }
            if !connected {
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(out), 0u8); words out, 0u32);
                return false;
            }
            i = i.wrapping_add(1);
        }
    })
}

// Typed from 00995aa0
pub fn display_planner_state(e: &mut Engine, this: Ptr) {
    let me = this.addr();

    e.with_stack(0xb5c, |e, frame| {
        let tv = frame.addr();
        let text = tv + 0x30;
        let step_text = tv + 0xa58;
        e.mem.set_u32(tv + 4, TREE_LAST);
        e.mem.set_u32(tv + 8, TREE_ITEM_MASK);
        let mut root = 0u32;
        let planner: Ptr = Ptr::new(e.mem.u32(me.wrapping_add(0x30)));
        let mut node = engine_core::typed_call!(super::FAMILY, 0x0099_62d0, super::fields::combatplanner_read_u32_at_2050(e, crate::word_as(planner)));
        while node != 0 {
            if engine_core::typed_call!(crate::facegen::FAMILY, 0x0044_edb0, crate::facegen::keyframe::word_at_10(e, crate::word_as(node))) == 0 {
                root = node;
                break;
            }
            node = engine_core::typed_call!(crate::facegen::FAMILY, 0x0044_edb0, crate::facegen::keyframe::word_at_10(e, crate::word_as(node)));
        }
        let planner: Ptr = Ptr::new(e.mem.u32(me.wrapping_add(0x30)));
        let world = engine_core::typed_call!(super::FAMILY, 0x0099_5db0, super::fields::combatplanner_member_address_at_205c(e, crate::word_as(planner)));
        let window = me.wrapping_add(0xc);
        let top = |e: &mut Engine, title: u32, param: u32| {
            e.mem.set_u32(tv, TREE_ROOT);
            let label = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(title)); words title; unused 0u32);
            e.mem.set_u32(tv + 0x18, label);
            e.mem.set_u32(tv + 0x20, 0);
            e.mem.set_u32(tv + 0x24, 0);
            e.mem.set_u32(tv + 0x2c, param);
            let hwnd = e.mem.u32(window);
            insert_tree_item(e, hwnd, tv)
        };
        let states = top(e, INITIAL_WORLD_STATE, 0);
        for i in 0..0x14u32 {
            e.mem.set_u32(tv, states);
            engine_core::typed_call!(crate::ai::FAMILY, 0x009a_ae70, crate::ai::run_009aae10::fn_009aae70(e, crate::word_as(world), crate::word_as(text), crate::word_as(0xa28u32), crate::word_as(i)));
            let label = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(text)); words text; unused 0u32);
            e.mem.set_u32(tv + 0x18, label);
            let hwnd = e.mem.u32(window);
            insert_tree_item(e, hwnd, tv);
        }
        if e.mem.u32(me.wrapping_add(0x34)) != 0 {
            let plan_item = top(e, COMBAT_PLAN_TITLE, 0);
            let mut i = 0u32;
            loop {
                let plan = e.mem.u32(me.wrapping_add(0x34));
                if i >= typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, plan)) {
                    break;
                }
                let plan: Ptr = Ptr::new(e.mem.u32(me.wrapping_add(0x34)));
                let step = engine_core::typed_call!(super::FAMILY, 0x0099_48b0, super::components::combatplanner_get_stride(e, crate::word_as(plan), crate::word_as(i)));
                if step != 0 {
                    let plan: Ptr = Ptr::new(e.mem.u32(me.wrapping_add(0x34)));
                    let data = engine_core::typed_call!(super::FAMILY, 0x0099_48d0, super::components::combatplanner_get_stride_2(e, crate::word_as(plan), crate::word_as(i)));
                    e.mem.set_u32(tv, plan_item);
                    e.vcall(step, 0x10, &args![step_text, 0x104u32, data]);
                    let label = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(step_text)); words step_text; unused 0u32);
                    e.mem.set_u32(tv + 0x18, label);
                    let hwnd = e.mem.u32(window);
                    insert_tree_item(e, hwnd, tv);
                }
                i = i.wrapping_add(1);
            }
        }
        if root != 0 {
            let item = top(e, PLANNER_TITLE, root);
            e.mem.set_u32(me.wrapping_add(0x10), item);
            let item = e.mem.u32(me.wrapping_add(0x10));
            typed_call!(crate::ai::FAMILY, 0x0099_5ef0, crate::ai::combat_coordination::display_search_tree(e, this, item, Ptr::new(root)); inline);
            let hwnd = e.mem.u32(me.wrapping_add(8));
            e.call(SHOW_WINDOW, &args![hwnd, 10u32]);
            let hwnd = e.mem.u32(me.wrapping_add(8));
            e.call(UPDATE_WINDOW, &args![hwnd]);
        }
    });
}

// Typed from 00995dd0
pub fn collect_child_nodes(e: &mut Engine, this: Ptr, node: u32, out: Ptr) {
    let planner = e.mem.u32(this.addr().wrapping_add(0x30));
    let map = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x007d_6bb0,
        crate::scene::frame::member_at_14(e, crate::word_as(planner))
    )
    .addr();

    e.with_stack(0xc, |e, frame| {
        let f = frame.addr();
        let first = typed_call!(crate::ai::FAMILY, 0x0099_6320, crate::ai::combat_coordination::node_map_first_entry(e, Ptr::new(map)); inline);
        e.mem.set_u32(f, first);
        while e.mem.u32(f) != 0 {
            {let parameters=args![Ptr::<()>::new(map),
                Ptr::<()>::new(f),
                Ptr::<()>::new(f + 4),
                Ptr::<()>::new(f + 8)]; e.inline_helper().call(0x0099_6370,&parameters).bool()};
            let entry = e.mem.u32(f + 8);
            if engine_core::typed_call!(crate::facegen::FAMILY, 0x0044_edb0, crate::facegen::keyframe::word_at_10(e, crate::word_as(entry))) == node {
                engine_core::typed_call!(super::FAMILY, 0x007c_b2e0, super::components::hitdata_update_array_reserve_slot(e, crate::word_as(out), crate::word_as(f + 8)));
            }
        }
    });
}

// Typed from 00995e30
pub fn count_descendants(e: &mut Engine, this: Ptr, node: u32) -> u32 {
    e.with_stack(0x10, |e, children| {
        engine_core::typed_call!(super::FAMILY, 0x0099_66c0, super::lifecycle::combatplanner_construct_2(e, crate::word_as(children), 0x10u32, 0u32));
        typed_call!(crate::ai::FAMILY, 0x0099_5dd0, crate::ai::combat_coordination::collect_child_nodes(e, this, node, children); inline);
        let mut count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, children));
        let mut i = 0u32;
        while i < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, children)) {
            let slot = engine_core::typed_call!(crate::pathing::FAMILY, 0x006a_7ad0, crate::pathing::search::element(e, crate::word_as(children), crate::word_as(i)));
            let child = e.mem.u32(slot);
            count = typed_call!(crate::ai::FAMILY, 0x0099_5e30, crate::ai::combat_coordination::count_descendants(e, this, child); inline).wrapping_add(count);
            i = i.wrapping_add(1);
        }
        engine_core::typed_call!(super::FAMILY, 0x0099_66f0, super::lifecycle::bs_simple_array_destruct_7(e, crate::word_as(children)));
        count
    })
}

// Typed from 00995ef0
pub fn display_search_tree(e: &mut Engine, this: Ptr, parent: u32, node: Ptr) {
    let me = this.addr();

    e.with_stack(0x248, |e, frame| {
        let tv = frame.addr();
        let text = tv + 0x30;
        let name = tv + 0x134;
        let children = Ptr::new(tv + 0x238);
        e.mem.set_u32(tv + 4, TREE_LAST);
        e.mem.set_u32(tv + 8, TREE_ITEM_MASK);
        e.mem.set_u32(tv, parent);
        e.mem.set_u32(tv + 0x2c, node.addr());
        let count = typed_call!(crate::ai::FAMILY, 0x0099_5e30, crate::ai::combat_coordination::count_descendants(e, this, node.addr()); inline);
        if engine_core::typed_call!(crate::facegen::FAMILY, 0x0044_edb0, crate::facegen::keyframe::word_at_10(e, crate::word_as(node))) != 0 {
            let cost = engine_core::typed_call!(crate::pathing::FAMILY, 0x006a_7f50, crate::pathing::search::first_float(e, crate::word_as(node)));
            let up = engine_core::typed_call!(crate::facegen::FAMILY, 0x0044_edb0, crate::facegen::keyframe::word_at_10(e, crate::word_as(node)));
            let up_cost = engine_core::typed_call!(crate::pathing::FAMILY, 0x006a_7f50, crate::pathing::search::first_float(e, crate::word_as(up)));
            let step_cost = x87_store32(x87_sub(cost, up_cost));
            let holder = engine_core::typed_call!(crate::animation::FAMILY, 0x0048_d150, crate::animation::transform::rotate_of(e, crate::word_as(node))).addr();
            let holder = e.mem.u32(holder);
            let object = e.mem.u32(holder);
            let data = e.mem.u32(holder.wrapping_add(8));
            e.vcall(object, 0x10, &args![name, 0x104u32, data]);
            let key = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_3f40, crate::extra_data::records::plane_center(e, crate::word_as(node)));
            let known_nodes: Ptr = Ptr::new(e.mem.u32(me.wrapping_add(0x38)));
            let mark = if e
                .call(0x0099_62f0, &engine_core::args![known_nodes, key])
                .bool()
            {
                MARK_KNOWN
            } else {
                MARK_NONE
            };
            e.call(
                PRINT_TEXT,
                &args![
                    text,
                    0x104u32,
                    NODE_FORMAT,
                    name,
                    count,
                    x87_load32(step_cost),
                    mark
                ],
            );
        } else {
            e.call(PRINT_TEXT, &args![text, 0x104u32, START_FORMAT, count]);
        }
        let window = me.wrapping_add(0xc);
        let label = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(text)); words text; unused 0u32);
        e.mem.set_u32(tv + 0x18, label);
        e.mem.set_u32(tv + 0x20, 3);
        e.mem.set_u32(tv + 0x24, 3);
        let hwnd = e.mem.u32(window);
        let item = insert_tree_item(e, hwnd, tv);
        e.mem.set_u32(tv, item);
        e.mem.set_u32(tv + 0x2c, 0);
        let state = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_3f40, crate::extra_data::records::plane_center(e, crate::word_as(node)));
        let state = e.mem.u32(state);
        let state_key = engine_core::typed_call!(crate::ai::FAMILY, 0x0099_4a90, crate::ai::run_009948f0::fn_00994a90(e, crate::word_as(state)));
        let cost = engine_core::typed_call!(crate::pathing::FAMILY, 0x006a_7f50, crate::pathing::search::first_float(e, crate::word_as(node)));
        e.call(
            PRINT_TEXT,
            &args![text, 0x104u32, COST_FORMAT, cost, state_key],
        );
        let label = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(text)); words text; unused 0u32);
        e.mem.set_u32(tv + 0x18, label);
        e.mem.set_u32(tv + 0x20, 5);
        e.mem.set_u32(tv + 0x24, 5);
        let node_item = e.mem.u32(tv);
        let hwnd = e.mem.u32(window);
        let item = insert_tree_item(e, hwnd, tv);
        e.mem.set_u32(tv, item);
        let state = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_3f40, crate::extra_data::records::plane_center(e, crate::word_as(node)));
        let state = e.mem.u32(state);
        let goals = e.mem.u32(state.wrapping_add(0xdc));
        let mut i = 0u32;
        while i < goals {
            let goal = e
                .mem
                .u32(state.wrapping_add(i.wrapping_mul(8)).wrapping_add(0x5c));
            if goal != 0 {
                engine_core::typed_call!(super::FAMILY, 0x009a_a150, super::components::invoke_format_into(e, crate::word_as(goal), crate::word_as(text), 0x104u32, 0xffff_ffffu32));
                let label = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(text)); words text; unused 0u32);
                e.mem.set_u32(tv + 0x18, label);
                e.mem.set_u32(tv + 0x20, 6);
                e.mem.set_u32(tv + 0x24, 6);
                let hwnd = e.mem.u32(window);
                insert_tree_item(e, hwnd, tv);
            }
            i = i.wrapping_add(1);
        }
        engine_core::typed_call!(super::FAMILY, 0x0099_66c0, super::lifecycle::combatplanner_construct_2(e, crate::word_as(children), 0x10u32, 0u32));
        typed_call!(crate::ai::FAMILY, 0x0099_5dd0, crate::ai::combat_coordination::collect_child_nodes(e, this, node.addr(), children); inline);
        let mut j = 0u32;
        while j < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, children)) {
            let slot = engine_core::typed_call!(crate::pathing::FAMILY, 0x006a_7ad0, crate::pathing::search::element(e, crate::word_as(children), crate::word_as(j)));
            let child = e.mem.u32(slot);
            typed_call!(crate::ai::FAMILY, 0x0099_5ef0, crate::ai::combat_coordination::display_search_tree(e, this, node_item, Ptr::new(child)); inline);
            j = j.wrapping_add(1);
        }
        engine_core::typed_call!(super::FAMILY, 0x0099_66f0, super::lifecycle::bs_simple_array_destruct_7(e, crate::word_as(children)));
    });
}

// Typed from 00996320
pub fn node_map_first_entry(e: &mut Engine, this: Ptr) -> u32 {
    for i in 0..0x7f7u32 {
        let entry = e.mem.u32(this.addr().wrapping_add(4 * i));
        if entry != 0 {
            return entry;
        }
    }
    0
}

// Typed from 00996420
pub fn build_action_plan(
    e: &mut Engine,
    this: Ptr,
    nodes: Ptr,
    links: Ptr,
    use_best: bool,
) -> bool {
    let me = this.addr();
    let manager = engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00b0_0a00,
        crate::archives::tasklets::q_instance(e)
    );
    let word = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fc90,
        crate::dispatch::refs::current_thread(e)
    );
    let flag = e.vcall(manager, 0xc, &args![word]).u8();
    e.mem.set_u8(me.wrapping_add(0x2054), flag);
    let found = typed_call!(crate::ai::FAMILY, 0x0099_6860, crate::ai::combat_coordination::search_for_goal(e, this); inline);
    let (answer, node) = if found != 0 {
        (true, found)
    } else if use_best {
        (false, e.mem.u32(me.wrapping_add(0x2048)))
    } else {
        (false, 0)
    };
    if node != 0 {
        typed_call!(crate::ai::FAMILY, 0x0099_6ae0, crate::ai::combat_coordination::unpack_node_chain(e, this, node, nodes, links); inline);
    }
    answer
}

// Typed from 00996840
pub fn clear_plan_hash(_e: &mut Engine, _this: Ptr, key: u32) -> u32 {
    key % 0x7f7
}

// Typed from 00996860
pub fn search_for_goal(e: &mut Engine, this: Ptr) -> u32 {
    let me = this.addr();
    let current = me.wrapping_add(0x204c);
    let best = me.wrapping_add(0x2048);
    let open = me.wrapping_add(0x1ff4);
    e.with_stack(0x14, |e, connections| {
        engine_core::typed_call!(super::FAMILY, 0x0099_6c00, super::components::combatplanner_construct_3(e, crate::word_as(connections)));
        let mut previous = e.mem.u32(current);
        let taken = {let parameters=args![Ptr::<()>::new(open)]; e.inline_helper().call(0x0099_6ce0,&parameters).u32()};
        e.mem.set_u32(current, taken);
        if e.mem.u32(current) == 0 {
            engine_core::typed_call!(super::FAMILY, 0x0099_6c80, super::components::bs_simple_array_destruct_3(e, crate::word_as(connections)));
            return 0;
        }
        let node = e.mem.u32(current);
        e.mem.set_u32(best, node);
        let mut steps = 0u32;
        while e.mem.u32(current) != 0 {
            let node = e.mem.u32(current);
            if e.vcall(me, 8, &args![node]).bool() {
                let node = e.mem.u32(current);
                e.mem.set_u32(best, node);
                let node = e.mem.u32(current);
                engine_core::typed_call!(super::FAMILY, 0x0099_6c80, super::components::bs_simple_array_destruct_3(e, crate::word_as(connections)));
                return node;
            }
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(connections), 0u8); words connections, 0u32);
            let node = e.mem.u32(current);
            e.vcall(me, 4, &args![node, connections]);
            let mut i = 0u32;
            while i < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, connections)) {
                let slot = typed_call!(
                    leaf::FAMILY,
                    0x0087_7a30,
                    leaf::array_element(e, connections, i)
                );
                let next = e.mem.u32(slot);
                engine_core::typed_call!(crate::pathing::FAMILY, 0x006b_9540, crate::pathing::info_search::queue_remove(e, crate::word_as(open), crate::word_as(next)));
                let node = e.mem.u32(current);
                if e.mem.u32(node.wrapping_add(0x10)) == next {
                    engine_core::typed_call!(super::FAMILY, 0x0099_6c80, super::components::bs_simple_array_destruct_3(e, crate::word_as(connections)));
                    return 0;
                }
                let node = e.mem.u32(current);
                e.mem.set_u32(next.wrapping_add(0x10), node);
                engine_core::typed_call!(crate::pathing::FAMILY, 0x006b_94a0, crate::pathing::info_search::queue_insert(e, crate::word_as(open), crate::word_as(next)));
                let next_cost = engine_core::typed_call!(crate::pathing::FAMILY, 0x006b_9130, crate::pathing::search::second_float(e, crate::word_as(next)));
                let leader = e.mem.u32(best);
                let best_cost = engine_core::typed_call!(crate::pathing::FAMILY, 0x006b_9130, crate::pathing::search::second_float(e, crate::word_as(leader)));
                if best_cost > next_cost {
                    e.mem.set_u32(best, next);
                }
                i = i.wrapping_add(1);
            }
            if e.mem.u8(me.wrapping_add(0x2054)) != 0 {
                steps = steps.wrapping_add(1);
                if steps == 0x32 {
                    steps = 0;
                    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_fca0, crate::dispatch::forward::forward_sleep_import(e, 0u32));
                }
            }
            previous = e.mem.u32(current);
            let taken = {let parameters=args![Ptr::<()>::new(open)]; e.inline_helper().call(0x0099_6ce0,&parameters).u32()};
            e.mem.set_u32(current, taken);
        }
        e.mem.set_u32(current, previous);
        engine_core::typed_call!(super::FAMILY, 0x0099_6c80, super::components::bs_simple_array_destruct_3(e, crate::word_as(connections)));
        0
    })
}

// Typed from 00996ae0
pub fn unpack_node_chain(e: &mut Engine, _this: Ptr, node: u32, nodes: Ptr, links: Ptr) -> bool {
    if node == 0 {
        return false;
    }
    let mut count = 0u32;
    let mut walk = node;
    while walk != 0 {
        count = count.wrapping_add(1);
        walk = e.mem.u32(walk + 0x10);
    }
    engine_core::typed_call!(crate::ai::FAMILY, 0x006f_2290, crate::ai::process_tasks::bs_simple_array_tes_object_weap_set_size(e, crate::word_as(nodes), crate::word_as(count), crate::word_as(1u32)); registers nodes, count, 1u32);
    engine_core::typed_call!(crate::ai::FAMILY, 0x006f_2290, crate::ai::process_tasks::bs_simple_array_tes_object_weap_set_size(e, crate::word_as(links), crate::word_as(count.wrapping_sub(1)), crate::word_as(1u32)); registers links, count.wrapping_sub(1), 1u32);
    let mut walk = node;
    let mut index = count.wrapping_sub(1) as i32;
    while walk != 0 {
        let slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, nodes, index as u32)
        );
        let value = e.mem.u32(walk + 8);
        e.mem.set_u32(slot, value);
        if index > 0 {
            let slot = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, links, index.wrapping_sub(1) as u32)
            );
            let value = e.mem.u32(walk + 0xc);
            e.mem.set_u32(slot, value);
        }
        walk = e.mem.u32(walk + 0x10);
        index = index.wrapping_sub(1);
    }
    true
}

// Typed from 0099ebe0
pub fn combat_state_find_best_flee_location(
    e: &mut Engine,
    this: Ptr<CombatState>,
    cover_location: u32,
    out: Ptr<CombatLocation>,
    kind: u32,
) -> bool {
    e.with_stack(FLEE_FRAME, |e, frame| {
        let local = |k: u32| frame.addr() + FLEE_FRAME - k;
        let state_attacker = state_attacker(e, this);
        let target = target(e, this);
        let own = local(0x24);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5650, crate::cell_refs::operations::tes_object_refr_get_world_location(e, crate::word_as(state_attacker), crate::word_as(own)));
        if target != 0 {
            let theirs = local(0x40);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5650, crate::cell_refs::operations::tes_object_refr_get_world_location(e, crate::word_as(target), crate::word_as(theirs)));
            let mut best = 0u32;
            let first = setting_value_address(e, 0x011c_f020);
            let second = setting_value_address(e, 0x011c_f020);
            let mut limit = x87_store32(x87_mul(
                x87_load32(e.mem.u32(first)),
                x87_m32(e.mem.u32(second)),
            ));
            let owner: u32 = e.global(ACTOR_LIST_OWNER);
            let list = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_1110, crate::forms::unplaced_members::member_78(e, crate::word_as(owner)));
            let position = local(0x2c);
            let first_position = engine_core::typed_call!(crate::scene::FAMILY, 0x004b_9ba0, crate::scene::maths::map_first(e, crate::word_as(list)));
            e.mem.set_u32(position, first_position);
            while e.mem.u32(position) != 0 {
                let key = local(0x70);
                let value = local(0x50);
                e.mem.set_u32(key, 0);
                e.mem.set_u32(value, 0);
                engine_core::typed_call!(crate::pathing::FAMILY, 0x006b_7f20, crate::pathing::navmesh_info_map::map_step(e, crate::word_as(list), crate::word_as(position), crate::word_as(key), crate::word_as(value)));
                let actor = e.mem.u32(value);
                if engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_7b90, crate::cell_refs::fields::extradataobjects_test_u32_at_8(e, crate::word_as(actor)))
                    || !e.vcall(actor, 0x100, &args![]).bool()
                    || e.vcall(actor, 0x22c, &args![0u32]).bool()
                    || actor == state_attacker
                    || actor == target
                {
                    continue;
                }
                let theirs_now = local(0x68);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5650, crate::cell_refs::operations::tes_object_refr_get_world_location(e, crate::word_as(actor), crate::word_as(theirs_now)));
                let to_ally = x87_store32(f64::from(engine_core::typed_call!(crate::forms::FAMILY, 0x00527a40, crate::forms::forms_016::bgs_world_location_get_distance_squared(e, crate::word_as(own), crate::word_as(theirs_now)))));
                let first = setting_value_address(e, 0x011c_e040);
                let second = setting_value_address(e, 0x011c_e040);
                let nearest = x87_mul(x87_load32(e.mem.u32(first)), x87_m32(e.mem.u32(second)));
                if x87_load32(to_ally) < nearest || x87_load32(limit) < x87_load32(to_ally) {
                    continue;
                }
                let target_to_ally =
                    x87_store32(f64::from(engine_core::typed_call!(crate::forms::FAMILY, 0x00527a40, crate::forms::forms_016::bgs_world_location_get_distance_squared(e, crate::word_as(theirs), crate::word_as(theirs_now)))));
                let target_to_us = x87_store32(f64::from(engine_core::typed_call!(crate::forms::FAMILY, 0x00527a40, crate::forms::forms_016::bgs_world_location_get_distance_squared(e, crate::word_as(theirs), crate::word_as(own)))));
                if x87_load32(target_to_ally) < x87_load32(target_to_us) {
                    continue;
                }
                if !{let parameters=args![this, theirs_now, 1, 0]; e.inline_helper().call(0x009a_02a0,&parameters).bool()} {
                    continue;
                }
                if engine_core::typed_call!(crate::ai_queries::FAMILY, 0x008a_6650, crate::ai_queries::queries::is_fleeing(e, crate::word_as(actor), 0u8); words actor, 0u32) {
                    continue;
                }
                let scratch = local(0x6c);
                if !engine_core::typed_call!(super::FAMILY, 0x008b_06d0, super::actor_reactions::should_attack_actor(e, crate::word_as(actor), crate::word_as(target), false, crate::word_as(scratch), false); words actor, target, 0u32, scratch, 0u32)
                {
                    let manager: u32 = e.global(STATE_COMBAT_MANAGER);
                    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::ai::FAMILY, 0x0099_2530, crate::ai::combat_groups::combat_manager_get_want_to_help_group(e, crate::word_as(manager), crate::word_as(actor), crate::word_as(state_attacker)))).bool() {
                        continue;
                    }
                }
                if engine_core::typed_call!(super::FAMILY, 0x008b_06d0, super::actor_reactions::should_attack_actor(e, crate::word_as(actor), crate::word_as(state_attacker), false, crate::word_as(scratch), false); words actor, state_attacker, 0u32, scratch, 0u32)
                {
                    continue;
                }
                best = actor;
                limit = x87_quiet_bits(to_ally);
            }
            if best != 0 {
                {let parameters=args![out, best]; e.inline_helper().call(0x0099_7400,&parameters);};
                set_flee_radius(e, out, best, state_attacker);
                return true;
            }
        }
        if flee_through_door(e, this, state_attacker, out, kind, frame) {
            return true;
        }
        if cover_location != 0
            && {let parameters=args![this,
                0,
                this.at(CombatState::CoverSearchInfo),
                cover_location,
                out.addr(),
                kind]; e.inline_helper().call(0x0099_b8e0,&parameters).bool()}
        {
            return true;
        }
        let location_target = e.get(this, CombatState::pLocationTarget);
        if location_target != 0 && e.mem.u8(location_target) == 1 {
            let reference = e.mem.u32(e.get(this, CombatState::pLocationTarget) + 4);
            if reference != 0 {
                let reference = e.mem.u32(e.get(this, CombatState::pLocationTarget) + 4);
                {let parameters=args![out, reference]; e.inline_helper().call(0x0099_7400,&parameters);};
                let reference = e.mem.u32(e.get(this, CombatState::pLocationTarget) + 4);
                if e.vcall(reference, 0x100, &args![]).bool() {
                    set_flee_radius(e, out, reference, state_attacker);
                }
            } else {
                let world = e.get(this, CombatState::pLocationTarget) + 8;
                engine_core::typed_call!(crate::ai::FAMILY, 0x0097_ee60, crate::ai::process_tasks::get_count(e, crate::word_as(out), crate::word_as(world)); registers out, world);
            }
            return true;
        }
        engine_core::typed_call!(super::FAMILY, 0x0099_b540, super::methods::combatstate_clear_i_flags(e, crate::word_as(out), 1u32, crate::word_as(1u8)); words out, 1u32, 1u8);
        true
    })
}

// Typed from 0099f480
pub fn combat_state_find_los_location(
    e: &mut Engine,
    this: Ptr<CombatState>,
    out: Ptr<CombatLocation>,
    _unused_2: u32,
) -> bool {
    let controller = state_controller(e, this);
    let group = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_b070,
        crate::forms::bgs_explosion::word_at_80(e, crate::word_as(controller))
    );
    let current = e.get(out, CombatLocation::pRef);
    if current != 0 && e.vcall(current, 0x100, &args![]).bool() {
        let current = e.get(out, CombatLocation::pRef);
        if engine_core::typed_call!(
            super::FAMILY,
            0x0098_6a80,
            super::operations::combat_group_is_member(
                e,
                crate::word_as(group),
                crate::word_as(current)
            )
        ) && sees_target(e, this, current)
        {
            return true;
        }
    }
    e.with_stack(LOS_LOCATION_FRAME, |e, frame| {
        let local = |k: u32| frame.addr() + LOS_LOCATION_FRAME - k;
        let state_attacker = state_attacker(e, this);
        let own = local(0x20);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5650,
            crate::cell_refs::operations::tes_object_refr_get_world_location(
                e,
                crate::word_as(state_attacker),
                crate::word_as(own)
            )
        );
        let mut best = 0u32;
        let mut nearest = constant_bits(e, LOS_SEARCH_LIMIT);
        let count = engine_core::typed_call!(
            super::FAMILY,
            0x0099_0890,
            super::methods::bs_simple_array_get_offset(e, crate::word_as(group))
        );
        let mut index = 0u32;
        while index < count {
            let member = engine_core::typed_call!(
                super::FAMILY,
                0x0090_3600,
                super::methods::highprocess_query_offset(
                    e,
                    crate::word_as(group),
                    crate::word_as(index)
                )
            );
            index += 1;
            if member == state_attacker || !sees_target(e, this, member) {
                continue;
            }
            let theirs = local(0x48);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5650,
                crate::cell_refs::operations::tes_object_refr_get_world_location(
                    e,
                    crate::word_as(member),
                    crate::word_as(theirs)
                )
            );
            let squared = x87_store32(f64::from(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x00527a40,
                crate::forms::forms_016::bgs_world_location_get_distance_squared(
                    e,
                    crate::word_as(theirs),
                    crate::word_as(own)
                )
            )));
            if x87_load32(nearest) <= x87_load32(squared) {
                continue;
            }
            if !{
                let parameters = args![this, theirs, 1, 0];
                e.inline_helper().call(0x009a_02a0, &parameters).bool()
            } {
                continue;
            }
            best = member;
            nearest = x87_quiet_bits(squared);
        }
        if best == 0 {
            return false;
        }
        {
            let parameters = args![out, best];
            e.inline_helper().call(0x0099_7400, &parameters);
        };
        set_flee_radius(e, out, best, state_attacker);
        true
    })
}

// Typed from 0099f6d0
pub fn record_better_equipment(e: &mut Engine, this: Ptr<CombatState>) -> bool {
    let state_attacker = state_attacker(e, this);
    let target = target(e, this);
    let controller = state_controller(e, this);
    if !(engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x009a_0240,
        crate::facegen::ninode::get_fixed_normals(e, crate::word_as(controller))
    ) != 0)
    {
        return false;
    }
    if e.get(this, CombatState::pCurrentEmbeddedWeapon) != 0
        || typed_call!(
            leaf::FAMILY,
            0x0044_ddc0,
            leaf::word_at_8(e, member(this, 0x24))
        ) != 0
    {
        return false;
    }
    if e.vcall(state_attacker, 0x21c, &args![]).bool() {
        let extra = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(state_attacker))
        );
        if engine_core::typed_call!(
            super::FAMILY,
            0x005f_9b50,
            super::fields::middle_high_process_get_commanding_actor(e, crate::word_as(extra))
        )
        .addr()
            == 0
        {
            return false;
        }
    }
    let process = typed_call!(
        leaf::FAMILY,
        0x008d_8520,
        leaf::word_at_68(e, state_attacker)
    );
    let entry = e.vcall(process, 0x148, &args![]).u32();
    if entry != 0 && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry)) != 0 {
        let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
        let list = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        if e.mem.u32(list) != 0 {
            let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
            let list = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
            let extra = e.mem.u32(list);
            if e.call(0x0041_8b10, &args![extra]).bool() {
                return false;
            }
        }
    }
    e.with_stack(PICKUP_FRAME, |e, frame| {
        let local = |k: u32| frame.addr() + PICKUP_FRAME - k;
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0048_3710, crate::dispatch::refs::nothing_1(e, crate::word_as(PICKUP_SEARCH_OBJECT)));
        let own = local(0x88);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5650, crate::cell_refs::operations::tes_object_refr_get_world_location(e, crate::word_as(state_attacker), crate::word_as(own)));
        let controller = state_controller(e, this);
        let weapon = engine_core::typed_call!(crate::interface::FAMILY, 0x0070_31c0, crate::interface::interface_cpp::fn_007031c0(e, crate::word_as(controller)));
        let melee = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0097_fd40, crate::dispatch::forward::combatcontroller_forward(e, crate::word_as(this)); registers this).u8();
        let base = if melee != 0 {
            x87_quiet_bits(e.get(this, CombatState::fMaxRangedWeaponDPS).to_bits())
        } else {
            x87_quiet_bits(e.get(this, CombatState::fMaxCombatWeaponDPS).to_bits())
        };
        let factor = setting_value_address(e, 0x011c_fb6c);
        let mut threshold = x87_store32(x87_mul(
            x87_add(x87_load32(e.mem.u32(factor)), 1.0),
            x87_m32(base),
        ));
        let mut scale = 1.0f32.to_bits();
        let best_dps = e.get(this, CombatState::fMaxCombatWeaponDPS).to_bits();
        let disarmed = e.get(this, CombatState::fDisarmedDPS).to_bits();
        if x87_load32(best_dps) < x87_load32(disarmed) {
            scale = setting_bits(e, 0x011c_fa10);
            let disarmed = x87_quiet_bits(e.get(this, CombatState::fDisarmedDPS).to_bits());
            threshold = x87_store32(
                engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_ebd0, crate::draw_f::helpers::float_min(e, crate::word_as(x87_quiet_bits(threshold)), crate::word_as(disarmed)); registers x87_quiet_bits(threshold), disarmed)
                    .f64(),
            );
        }
        if melee != 0 {
            scale = setting_bits(e, 0x011c_f908);
        }
        let (mut near, mut far);
        if melee != 0 || (weapon != 0 && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x004c_0c30, crate::forms::component_queries::inventorychanges_get_weapon_type(e, crate::word_as(weapon)))).bool()) {
            near = setting_bits(e, 0x011c_fb44);
            far = setting_bits(e, 0x011c_ef08);
        } else {
            if weapon == 0 {
                near = setting_bits(e, 0x011c_ee9c);
                far = setting_bits(e, 0x011c_ec4c);
            } else {
                near = setting_bits(e, 0x011c_f320);
                far = setting_bits(e, 0x011c_e460);
            }
            let mut target_near = false;
            if target != 0 {
                let theirs = local(0xb8);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5650, crate::cell_refs::operations::tes_object_refr_get_world_location(e, crate::word_as(target), crate::word_as(theirs)));
                let squared = f64::from(engine_core::typed_call!(crate::forms::FAMILY, 0x00527a40, crate::forms::forms_016::bgs_world_location_get_distance_squared(e, crate::word_as(own), crate::word_as(theirs))));
                let limit: f64 = e.global(PICKUP_TARGET_NEAR_DOUBLE);
                if squared < limit {
                    target_near = true;
                }
            }
            let zero: f64 = e.global(STATE_ZERO_DOUBLE);
            let ranged = e.get(this, CombatState::fMaxRangedWeaponDPS).to_bits();
            let overall = e.get(this, CombatState::fMaxCombatWeaponDPS).to_bits();
            if !target_near && x87_load32(ranged) > zero && x87_load32(overall) > zero {
                let ranged = e.get(this, CombatState::fMaxRangedWeaponDPS).to_bits();
                let overall = e.get(this, CombatState::fMaxCombatWeaponDPS).to_bits();
                let ratio = x87_store32(x87_div(x87_load32(ranged), x87_m32(overall)));
                let minimum = setting_value(e, 0x011c_e260);
                if f64::from(x87_quiet(minimum)) < x87_load32(ratio) {
                    let widest = setting_value(e, 0x011c_ef08);
                    if x87_load32(far) < f64::from(x87_quiet(widest)) {
                        let widest = setting_value_address(e, 0x011c_ef08);
                        far = x87_store32(x87_add(
                            x87_mul(
                                x87_sub(x87_load32(e.mem.u32(widest)), x87_m32(far)),
                                x87_m32(ratio),
                            ),
                            x87_m32(far),
                        ));
                    }
                }
            }
        }
        near = x87_store32(x87_mul(x87_load32(near), x87_m32(scale)));
        far = x87_store32(x87_mul(x87_load32(far), x87_m32(scale)));
        let mut search = PickupSearch {
            state_attacker,
            own,
            melee,
            threshold,
            near,
            far,
            best_value: 0,
            best_distance: constant_bits(e, STATE_MAX_FLOAT),
            best: 0,
            best_form: 0,
            container: 0,
            container_ammo: 0,
        };
        let iterator = local(0x58);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0052_71f0, crate::dispatch::loaded_refs::iterator_new(e, crate::word_as(iterator), 0x28u32, crate::word_as(state_attacker)));
        let reference_slot = local(0x98);
        let item_slot = local(0x74);
        e.mem.set_u32(reference_slot, 0);
        e.mem.set_u32(item_slot, 0);
        let references: u32 = e.global(LOADED_REFERENCES);
        while e
            .call(
                0x0052_73c0,
                &args![references, iterator, reference_slot, item_slot, 3u32],
            )
            .bool()
        {
            consider_pickup(e, this, &mut search, frame, reference_slot, item_slot);
        }
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0048_3710, crate::dispatch::refs::nothing_1(e, crate::word_as(PICKUP_SEARCH_OBJECT)));
        let found = search.best != 0;
        if found {
            engine_core::typed_call!(crate::ai::FAMILY, 0x009a_06c0, crate::ai::combat_decisions::combat_state_set_combat_item(e, crate::word_as(this), crate::word_as(3), crate::word_as(search.container), crate::word_as(search.container_ammo)); inline);
            engine_core::typed_call!(crate::ai::FAMILY, 0x009a_06c0, crate::ai::combat_decisions::combat_state_set_combat_item(e, crate::word_as(this), crate::word_as(4), crate::word_as(search.best), crate::word_as(search.best_form)); inline);
        }
        engine_core::typed_call!(super::FAMILY, 0x0093_e510, super::lifecycle::playercharacter_invoke_field_1c(e, crate::word_as(iterator)));
        found
    })
}

// Typed from 009a0910
pub fn set_location_target(
    e: &mut Engine,
    this: Ptr<CombatState>,
    world_location: u32,
    kind: u8,
    minimum: f32,
    maximum: f32,
) {
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_0a40,
        super::lifecycle::combatstate_update_operator_delete_2(e, crate::word_as(this))
    );
    new_location_target(e, this, kind, 0);
    let to = location_target(e, this).addr() + 8;
    crate::dispatch::copy_words(e, world_location, to, 4);
    set_location_target_distances(e, this, minimum, maximum);
}

// Typed from 009a0b30
pub fn target_location_distances(e: &mut Engine, this: Ptr<CombatState>) -> f32 {
    let value = if e.get(this, CombatState::pLocationTarget) != 0 {
        let minimum = e
            .get(location_target(e, this), CombatLocationTarget::fMinDistance)
            .to_bits();
        let factor: f64 = e.global(NINE_TENTHS_DOUBLE);
        x87_mul(x87_load32(minimum), factor)
    } else {
        0.0
    };
    f32::from_bits(x87_store32(value))
}

// Typed from 009a1060
pub fn combat_state_update_threat_ratio(e: &mut Engine, this: Ptr<CombatState>) {
    let state_attacker = state_attacker(e, this);
    if e.get(this, CombatState::cFleeState) == 1 {
        return;
    }
    let hundred = constant_bits(e, HUNDRED);
    e.set(this, CombatState::fThreatRatio, f32::from_bits(hundred));
    let since = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_5e00,
        crate::cell_refs::reference_updates::extradataobjects_query(
            e,
            crate::word_as(member(this, 0xa0))
        )
    ))
    .f64();
    let limit: f64 = e.global(HUNDRED_TWENTY_DOUBLE);
    if since.partial_cmp(&limit) != Some(Ordering::Less) {
        return;
    }
    let level = e
        .vcall(state_attacker.wrapping_add(0xa4), 0xc, &args![0u32])
        .f64();
    let three: f64 = e.global(THREE_DOUBLE);
    if level == three {
        return;
    }
    let controller = state_controller(e, this);
    let group = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_b070,
        crate::forms::bgs_explosion::word_at_80(e, crate::word_as(controller))
    );
    let threat = x87_store32(
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_cb30,
            crate::ai::combat_procedures::combatgroup_query_member_count_2(
                e,
                crate::word_as(group),
                crate::word_as(state_attacker)
            )
        ))
        .f64(),
    );
    let strength = e
        .call(0x009a_1260, &engine_core::args![Ptr::<()>::new(group)])
        .f32()
        .to_bits();
    let zero: f64 = e.global(STATE_ZERO_DOUBLE);
    if x87_load32(threat) >= zero && x87_load32(strength) > zero {
        let ratio = x87_store32(x87_div(x87_load32(threat), x87_m32(strength)));
        e.set(this, CombatState::fThreatRatio, f32::from_bits(ratio));
        let ratio = e.get(this, CombatState::fThreatRatio).to_bits();
        if x87_load32(ratio) > zero {
            let controller = state_controller(e, this);
            let source = engine_core::typed_call!(
                super::FAMILY,
                0x0098_0070,
                super::fields::combatcontroller_read_u32_at_f4(e, crate::word_as(controller))
            );
            if crate::word_as::<u8>(engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x009a_1240,
                crate::dispatch::forward::combatstate_forward_4(e, crate::word_as(source))
            )) != 0
            {
                let other = x87_store32(
                    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0098_cc20,
                        crate::ai::combat_procedures::combatgroup_query_member_count_3(
                            e,
                            crate::word_as(group),
                            crate::word_as(state_attacker)
                        )
                    ))
                    .f64(),
                );
                let divisor = x87_store32(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_36e0, crate::cell_refs::tes::fn_004536e0(e, crate::word_as(group)); registers group).f64());
                if x87_load32(other) >= zero && x87_load32(divisor) > zero {
                    let scaled = e
                        .call(0x008a_cbe0, &args![state_attacker, x87_quiet_bits(other)])
                        .f64();
                    let scaled = x87_store32(scaled);
                    let candidate = x87_store32(x87_div(x87_load32(scaled), x87_m32(divisor)));
                    let current = e.get(this, CombatState::fThreatRatio).to_bits();
                    if x87_load32(current) > x87_load32(candidate) {
                        e.set(
                            this,
                            CombatState::fThreatRatio,
                            f32::from_bits(x87_quiet_bits(candidate)),
                        );
                    }
                }
            }
        }
    }
    if e.get(this, CombatState::cFleeState) == 2 && e.get(this, CombatState::cCurrentConfidence) < 4
    {
        let distance = setting_bits(e, 0x011c_e08c);
        let found = e.with_stack(0x10, |e, world| {
            let location = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5650,
                crate::cell_refs::operations::tes_object_refr_get_world_location(
                    e,
                    crate::word_as(state_attacker),
                    crate::word_as(world)
                )
            )
            .addr();
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0098_9700,
                crate::ai::combat_behavior::combat_group_find_target_near_location(
                    e,
                    crate::word_as(group),
                    crate::word_as(location),
                    crate::word_as(distance),
                    crate::word_as(1u32)
                )
            ; words group, location, distance, 1u32))
            .u32()
        });
        if found != 0 {
            {
                let parameters = args![this, 1];
                e.inline_helper().call(0x009a_1280, &parameters);
            };
        }
    }
}

// Typed from 009a1400
pub fn queue_path_checks(e: &mut Engine, this: Ptr<CombatState>, kind: u32) -> bool {
    let state_attacker = state_attacker(e, this);
    let target = target(e, this);
    if target == 0 {
        return false;
    }
    let queue = member(this, 0x224);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, queue)) == 0 {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x1cu32)
        );
        let created = if block != 0 {
            engine_core::typed_call!(
                super::FAMILY,
                0x008d_f900,
                super::lifecycle::ni_ref_object_construct(e, crate::word_as(block))
            )
            .addr()
        } else {
            0
        };
        engine_core::typed_call!(
            super::FAMILY,
            0x0090_57d0,
            super::methods::highprocess_initialize_2(
                e,
                crate::word_as(queue),
                crate::word_as(created)
            )
        );
    }
    match kind {
        0 => {
            let request = new_pathing_request(e);
            e.with_stack(0x10, |e, world| {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5650,
                    crate::cell_refs::operations::tes_object_refr_get_world_location(
                        e,
                        crate::word_as(target),
                        crate::word_as(world)
                    )
                );
                let minus_one = constant_bits(e, STATE_MINUS_ONE);
                let space = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, world));
                let point = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, world));
                engine_core::typed_call!(
                    super::FAMILY,
                    0x008b_38d0,
                    super::actor_pathing::build_request_ov2(
                        e,
                        crate::word_as(state_attacker),
                        crate::word_as(request),
                        crate::word_as(point),
                        crate::word_as(space),
                        crate::word_as(minus_one),
                        0u32
                    )
                );
            });
            build_path(e, this, request);
        }
        1 => {
            let valid = e.with_stack(PATH_CHECK_FRAME, |e, frame| {
                let local = |k: u32| frame.addr() + PATH_CHECK_FRAME - k;
                let face = local(0x48);
                let location = local(0x3c);
                let minus_one = constant_bits(e, STATE_MINUS_ONE);
                let position = e.vcall(target, 0x1f4, &args![]).u32();
                engine_core::typed_call!(super::FAMILY, 0x009a_68b0, super::combat_utilities::facing::compute_face_target_location(e, crate::word_as(face), crate::word_as(state_attacker), crate::word_as(target), crate::word_as(position), crate::word_as(minus_one)));
                engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_ce10, crate::pathing::location::new_at_reference(e, crate::word_as(location), crate::word_as(face), crate::word_as(state_attacker)));
                let radius = x87_store32(engine_core::typed_call!(super::FAMILY, 0x008b_e1b0, super::actor_p6b::radius(e, crate::word_as(state_attacker)); registers state_attacker).f64());
                if !engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_ed70, crate::pathing::location::is_valid_location(e, crate::word_as(location), crate::word_as(radius))) {
                    engine_core::typed_call!(crate::forms::FAMILY, 0x004f_f7e0, crate::forms::fields::write_save_game_vtable(e, crate::word_as(location)));
                    return false;
                }
                let request = new_pathing_request(e);
                let minus_one = constant_bits(e, STATE_MINUS_ONE);
                let space = engine_core::typed_call!(crate::pathing::FAMILY, 0x0044_1110, crate::pathing::location::world_space(e, crate::word_as(location)));
                let cell = engine_core::typed_call!(super::FAMILY, 0x0096_11e0, super::actor_frame::word_at_18(e, crate::word_as(location)));
                let point = {
                    let arg0 = local(0x80);
                    engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_3420, crate::scripts::quest_commands::copy_position_words(e, crate::word_as(location), crate::word_as(arg0)); registers location, arg0)
                }.u32();
                engine_core::typed_call!(super::FAMILY, 0x008b_3880, super::actor_pathing::build_request(e, crate::word_as(state_attacker), crate::word_as(request), crate::word_as(point), crate::word_as(cell), crate::word_as(space), crate::word_as(minus_one), 0u32));
                build_path(e, this, request);
                engine_core::typed_call!(crate::forms::FAMILY, 0x004f_f7e0, crate::forms::fields::write_save_game_vtable(e, crate::word_as(location)));
                true
            });
            if !valid {
                return false;
            }
        }
        _ => {}
    }
    e.set(this, CombatState::iQueuedPathCheck, kind as i32);
    true
}

// Typed from 009eb620
pub fn initialize_crime(e: &mut Engine, this: Ptr) -> u32 {
    let counter = this.addr() + 0x103b8;
    let value = e.mem.u32(counter);
    e.mem.set_u32(counter, value.wrapping_add(1));
    value
}

// Typed from 009eb660
pub fn crime_destructor(e: &mut Engine, this: Ptr<Crime>) {
    let base = this.addr();
    let owner: u32 = e.global(CLEANUP_OWNER);
    if owner != 0
        && !(engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_26e0,
            crate::extra_data::followers::clearing_data(e, crate::word_as(owner))
        ) != 0)
    {
        typed_call!(crate::ai::FAMILY, 0x009e_ba30, crate::ai::combat_coordination::crime_clear_actor_know_list(e, this); inline);
        engine_core::typed_call!(
            super::FAMILY,
            0x0097_26e0,
            super::process_lists::remove_crime_from_kind_list(
                e,
                crate::word_as(PROCESS_LISTS),
                crate::word_as(base)
            )
        );
        let target = e.get(this, Crime::pcrimetarget);
        if target != 0 {
            let extra = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(target)
                )
            );
            if engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_cf00,
                crate::extra_data::packages::player_crime_list(e, crate::word_as(extra))
            ) != 0
            {
                let target = e.get(this, Crime::pcrimetarget);
                let extra = engine_core::typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_43c0,
                    crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                        e,
                        crate::word_as(target)
                    )
                );
                let list = engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_cf00,
                    crate::extra_data::packages::player_crime_list(e, crate::word_as(extra))
                );
                with_word(e, LIST_REMOVE, list, base);
            }
        }
        let mut node = e.get(this, Crime::pListofEnemyFactions);
        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let faction = e.mem.u32(slot);
            if !e
                .call(LISTS_FACTION_CHECK, &args![PROCESS_LISTS, faction, base])
                .bool()
            {
                engine_core::typed_call!(crate::forms::FAMILY, 0x0047_eb90, crate::forms::actor_data_factions::set_flag_10(e, crate::word_as(faction), 0u8); words faction, 0u32);
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        let holder = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, base));
        if holder != 0 && e.vcall(holder, 0x100, &[]).bool() {
            leave_crime_list(e, holder, base);
        }
        let node = e
            .call(LISTS_CRIME_ALARM_ACTORS, &args![PROCESS_LISTS, base, 1u32])
            .u32();
        if node != 0 {
            // 009719e0 with remove=1 always returns null (00971b78..00971b7f).
            // Preserve the unreachable backedge at 009eb826 without inventing cursor advancement.
            loop {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let actor = e.mem.u32(slot);
                if engine_core::typed_call!(
                    super::FAMILY,
                    0x008a_61b0,
                    super::actor_alert::is_alarmed(e, crate::word_as(actor))
                ) {
                    engine_core::typed_call!(super::FAMILY, 0x0088_1680, super::actor_core_packages::end_interrupt_package(e, crate::word_as(actor), false); words actor, 0u32);
                }
                leave_crime_list(e, actor, base);
            }
        }
    }
    let factions = e.get(this, Crime::pListofEnemyFactions);
    if factions != 0 {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(factions))
        );
        let factions = e.get(this, Crime::pListofEnemyFactions);
        if factions != 0 {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0047_02f0,
                crate::scene::containers::list_delete(e, crate::word_as(factions), 1u32)
            );
        }
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(base + KNOWN_ACTORS))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(base + KNOWN_ACTORS))
    );
}

// Typed from 009eb8a0
pub fn crime_should_crime_be_removed(e: &mut Engine, this: Ptr<Crime>) -> bool {
    let now = calendar_stamp(e);
    let age = now.wrapping_sub(e.get(this, Crime::iCrimeStamp)) as i32;
    let limit = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(CRIME_AGE_SETTING))
    );
    if age >= e.mem.i32(limit) {
        return true;
    }
    if (e.get(this, Crime::iRefCount) as i32) < 1 {
        return true;
    }
    let mut node = this.addr().wrapping_add(KNOWN_ACTORS);
    if node == 0 || typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        return true;
    }
    let mut all = true;
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 || !all {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let actor = e.mem.u32(slot);
        if !e.vcall(actor, 0x22c, &args![0u32]).bool() {
            all = false;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    all
}

// Typed from 009eb9a0
pub fn crime_knows_actor(e: &mut Engine, this: Ptr<Crime>, actor: u32) -> bool {
    with_word(e, LIST_CONTAINS, this.addr() + KNOWN_ACTORS, actor).bool()
}

// Typed from 009eba00
pub fn forget_crime_actor(e: &mut Engine, this: Ptr<Crime>, actor: u32) {
    with_word(e, LIST_REMOVE, this.addr() + KNOWN_ACTORS, actor);
    let count = e.get(this, Crime::iRefCount).wrapping_sub(1);
    e.set(this, Crime::iRefCount, count);
}

// Typed from 009eba30
pub fn crime_clear_actor_know_list(e: &mut Engine, this: Ptr<Crime>) {
    let base = this.addr();
    let mut node = base.wrapping_add(KNOWN_ACTORS);
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let actor = e.mem.u32(slot);
        leave_crime_list(e, actor, base);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    e.set(this, Crime::iRefCount, 0);
}

// Typed from 009ebae0
pub fn ensure_enemy_faction_list(e: &mut Engine, this: Ptr<Crime>, faction: u32) {
    if e.get(this, Crime::pListofEnemyFactions) == 0 {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 8u32)
        )
        .addr();
        let list = if block != 0 {
            engine_core::typed_call!(
                super::FAMILY,
                0x0096_a2d0,
                super::playercharacter_p4::fn_0096a2d0(e, crate::word_as(block))
            )
            .addr()
        } else {
            0
        };
        e.set(this, Crime::pListofEnemyFactions, list);
    }
    let list = e.get(this, Crime::pListofEnemyFactions);
    with_word(e, LIST_ADD, list, faction);
}

// Typed from 009ebb80
pub fn crime_save_size(e: &mut Engine, this: Ptr<Crime>) -> u16 {
    let mut size = 0u16;
    let start = size;
    if uses_blocks(e) {
        size = size.wrapping_add(4);
        size = size.wrapping_add(2);
    }
    size = size.wrapping_add(0x10);
    size = size.wrapping_add(0x10);
    let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(this.addr() + KNOWN_ACTORS))
    ))
    .u32();
    size = crate::word_as(
        u32::from(size)
            .wrapping_add(count.wrapping_mul(4))
            .wrapping_add(2),
    );
    if save_debug(e) {
        let amount = i32::from(size).wrapping_sub(i32::from(start)) as u32;
        report_written(e, amount, 0xf5, SIZE_FORMAT, SIZE_END_FORMAT);
    }
    size
}

// Typed from 009ebca0
pub fn save_crime(e: &mut Engine, this: Ptr<Crime>) {
    let base = this.addr();
    e.with_stack(8, |e, words| {
        let length = words.addr();
        let count = length + 4;
        let mut start = write_position(e);
        if save_debug(e) {
            start = write_position(e);
        }
        let length_at = start_block(e, length);
        write(e, base + 0x10, 1);
        write(e, base + GUARD_RESPOND, 1);
        write(e, base + 4, 4);
        write(e, base + 0x18, 4);
        write(e, base + 0x28, 4);
        for field in [0x08, 0x0c, 0x14, 0x24] {
            let form = e.mem.u32(base + field);
            let id = if form != 0 {
                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
            } else {
                0
            };
            save_numeric_id(e, id);
        }
        e.mem.set_u16(count, 0);
        let count_at = write_position(e);
        write(e, count, 2);
        let mut node = base.wrapping_add(KNOWN_ACTORS);
        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let actor = e.mem.u32(slot);
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, actor));
            save_numeric_id(e, id);
            let counted = e.mem.u16(count).wrapping_add(1);
            e.mem.set_u16(count, counted);
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        let counted = e.mem.u16(count);
        e.mem.set_u16(count_at, counted);
        if save_debug(e) {
            let end = write_position(e);
            report_written(
                e,
                end.wrapping_sub(start),
                0x12d,
                SAVE_FORMAT,
                SAVE_END_FORMAT,
            );
        }
        finish_block(e, length_at, 0x12d);
    });
}

// Typed from 009ebfe0
pub fn crime_save_game(e: &mut Engine, this: Ptr<Crime>, buffer: u32) {
    let base = this.addr();
    for (offset, size) in [
        (0x00, 4u32),
        (0x04, 4),
        (0x10, 1),
        (0x18, 4),
        (0x28, 4),
        (GUARD_RESPOND, 1),
        (0x30, 4),
    ] {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(base + offset),
                crate::word_as(size),
                0u32
            )
        );
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5f90,
        crate::ai::combat_procedures::combat_time_stamp_save_game(
            e,
            crate::word_as(base + 0x34),
            crate::word_as(buffer)
        )
    );
    for field in [0x08, 0x0c, 0x14, 0x24] {
        let form = e.mem.u32(base + field);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5df0,
            crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(form), 0u32)
        );
    }
    let mut count = 0u32;
    let mark = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5f20,
        crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
    );
    let mut node = base.wrapping_add(KNOWN_ACTORS);
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let actor = e.mem.u32(slot);
        if actor != 0 {
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_5df0,
                crate::save::refs::save_form_id(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(actor),
                    0u32
                )
            );
            count = count.wrapping_add(1);
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5ff0,
        crate::save::savegame_buffer::finish_variable_value(
            e,
            crate::word_as(buffer),
            crate::word_as(count),
            crate::word_as(mark)
        )
    );
    let mut count = 0u32;
    let mark = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5f20,
        crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
    );
    let mut node = e.get(this, Crime::pListofEnemyFactions);
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let faction = e.mem.u32(slot);
        if faction != 0 {
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_5df0,
                crate::save::refs::save_form_id(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(faction),
                    0u32
                )
            );
            count = count.wrapping_add(1);
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5ff0,
        crate::save::savegame_buffer::finish_variable_value(
            e,
            crate::word_as(buffer),
            crate::word_as(count),
            crate::word_as(mark)
        )
    );
}

// Typed from 009ec1a0
pub fn crime_load_game(e: &mut Engine, this: Ptr<Crime>, buffer: u32) {
    let base = this.addr();
    for (offset, size) in [
        (0x00, 4u32),
        (0x04, 4),
        (0x10, 1),
        (0x18, 4),
        (0x28, 4),
        (GUARD_RESPOND, 1),
        (0x30, 4),
    ] {
        engine_core::typed_call!(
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
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5ff0,
        crate::ai::combat_procedures::combat_time_stamp_load_game(
            e,
            crate::word_as(base + 0x34),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(base + 8)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(base + 0xc)
        )
    );
    let stolen = load_cast(e, buffer, ALARM_TES_BOUND_OBJECT_TYPE);
    e.set(this, Crime::pObjectStolen, stolen);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(base + 0x24)
        )
    );
    let count = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4a60,
        crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
    );
    for _ in 0..count {
        e.with_stack(4, |e, slot| {
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_48e0,
                crate::save::load_game_buffer::load_form_id_into(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(slot)
                )
            );
            crate::forms::unplaced_a_005::prepend(e, base + KNOWN_ACTORS, slot);
        });
    }
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 8u32)
    )
    .addr();
    let list = if block != 0 {
        engine_core::typed_call!(
            super::FAMILY,
            0x0096_a2d0,
            super::playercharacter_p4::fn_0096a2d0(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    e.set(this, Crime::pListofEnemyFactions, list);
    let count = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4a60,
        crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
    );
    for _ in 0..count {
        let faction = load_cast(e, buffer, TES_FACTION_TYPE);
        if faction != 0 {
            let list = e.get(this, Crime::pListofEnemyFactions);
            with_word(e, LIST_ADD, list, faction);
        }
    }
    let list = e.get(this, Crime::pListofEnemyFactions);
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
    if e.mem.u32(slot) == 0 {
        let list = e.get(this, Crime::pListofEnemyFactions);
        if list != 0 {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0047_02f0,
                crate::scene::containers::list_delete(e, crate::word_as(list), 1u32)
            );
        }
        e.set(this, Crime::pListofEnemyFactions, 0);
    }
}

// Typed from 009ec400
pub fn resolve_crime_references(e: &mut Engine, this: Ptr<Crime>, _unused_1: u32) {
    let target = e.get(this, Crime::pcrimetarget);
    let target = resolve(e, target, ALARM_TES_OBJECT_REFR_TYPE);
    e.set(this, Crime::pcrimetarget, target);
    let criminal = e.get(this, Crime::pcriminal);
    let criminal = resolve(e, criminal, ALARM_ACTOR_TYPE);
    e.set(this, Crime::pcriminal, criminal);
    let ownership = e.get(this, Crime::pOwnership);
    let ownership = if ownership != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(ownership))
        )
    } else {
        0
    };
    e.set(this, Crime::pOwnership, ownership);
    let mut node = this.addr().wrapping_add(KNOWN_ACTORS);
    let mut previous = 0u32;
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let id = e.mem.u32(slot);
        let mut remove = false;
        if id != 0 {
            let actor = resolve(e, id, ALARM_ACTOR_TYPE);
            if actor != 0 {
                with_word(e, NODE_SET_ITEM, node, actor);
            } else {
                remove = true;
            }
        } else {
            remove = true;
        }
        if remove {
            if previous != 0 {
                let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5330,
                    crate::ai::combat_behavior::remove_list_item_by_pointer(
                        e,
                        crate::word_as(previous),
                        crate::word_as(item)
                    )
                );
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, previous));
            } else {
                engine_core::typed_call!(
                    crate::sky::FAMILY,
                    0x0063_f7b0,
                    crate::sky::runs::pop_first_node(e, crate::word_as(node))
                );
            }
        } else {
            previous = node;
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    }
    let target = e.get(this, Crime::pcrimetarget);
    if target != 0 {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_4db0, crate::cell_refs::refr_lifecycle::set_targeted(e, crate::word_as(target), 1u8); words target, 1u32);
    }
}

// Typed from 009ec670
pub fn create_alarm_package(e: &mut Engine, this: Ptr, crime: u32) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_07c0,
        crate::forms::package::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), ALARM_PACKAGE_VTABLE);
    engine_core::typed_call!(
        super::FAMILY,
        0x0096_a2d0,
        super::playercharacter_p4::fn_0096a2d0(e, crate::word_as(this.addr() + CRIMES))
    );
    if crime != 0 {
        with_word(e, LIST_ADD, this.addr() + CRIMES, crime);
    }
    this
}

// Typed from 009ec810
pub fn alarm_package_is_crime_in_list(e: &mut Engine, this: Ptr, crime: u32) -> bool {
    with_word(e, LIST_CONTAINS, this.addr() + CRIMES, crime).bool()
}

// Typed from 009ec830
pub fn append_alarm_crime(e: &mut Engine, this: Ptr, crime: u32) {
    with_word(e, LIST_ADD, this.addr() + CRIMES, crime);
}

// Typed from 009ec850
pub fn alarm_package_remove_crime(e: &mut Engine, this: Ptr, crime: u32, actor: u32) {
    with_word(e, LIST_REMOVE, this.addr() + CRIMES, crime);
    if typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, this.addr() + CRIMES)
    ) {
        engine_core::typed_call!(super::FAMILY, 0x0088_1680, super::actor_core_packages::end_interrupt_package(e, crate::word_as(actor), false); words actor, 0u32);
    }
}

// Typed from 009ec890
pub fn alarm_save_size(e: &mut Engine, this: Ptr) -> u16 {
    let package = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_8fd0,
        crate::forms::package_save::save_size(e, crate::word_as(this))
    );
    let mut size = package;
    let start = size;
    if uses_blocks(e) {
        size = size.wrapping_add(4);
        size = size.wrapping_add(2);
    }
    if save_debug(e) {
        let amount = i32::from(size).wrapping_sub(i32::from(start)) as u32;
        report_written(e, amount, 0x1eb, SIZE_FORMAT, SIZE_END_FORMAT);
    }
    size
}

// Typed from 009ec990
pub fn save_alarm_package(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_9120,
        crate::forms::package_save::save_old(e, crate::word_as(this))
    );
    e.with_stack(0xc, |e, words| {
        let length = words.addr();
        let count = length + 4;
        let entry = length + 8;
        let mut start = write_position(e);
        if save_debug(e) {
            start = write_position(e);
        }
        let length_at = start_block(e, length);
        e.mem.set_u16(count, 0);
        let count_at = write_position(e);
        write(e, count, 2);

        let mut node = 0u32;
        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let crime = e.mem.u32(slot);
            let crime_type = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, crime))
                .into_ret()
                .u8();
            e.mem.set_u8(entry, crime_type);
            write(e, entry, 1);
            let index = e
                .call(
                    LISTS_CRIME_INDEX,
                    &args![PROCESS_LISTS, crime_type as i8 as i32, crime],
                )
                .u16();
            e.mem.set_u16(entry + 2, index);
            write(e, entry + 2, 2);
            let counted = e.mem.u16(count).wrapping_add(1);
            e.mem.set_u16(count, counted);
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        let counted = e.mem.u16(count);
        e.mem.set_u16(count_at, counted);
        if save_debug(e) {
            let end = write_position(e);
            report_written(
                e,
                end.wrapping_sub(start),
                0x20e,
                SAVE_FORMAT,
                SAVE_END_FORMAT,
            );
        }
        finish_block(e, length_at, 0x20e);
    });
}

// Typed from 009ecbe0
pub fn alarm_package_load_game(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_9340,
        crate::forms::package_save::load_old(e, crate::word_as(this))
    );
    e.with_stack(0x10, |e, words| {
        let length = words.addr();
        let tag = length + 4;
        let count = length + 8;
        let entry = length + 0xc;
        e.mem.set_u16(length, 0);
        let mut start = 0u32;
        if uses_blocks(e) {
            read(e, tag, 4);
            if e.mem.u32(tag) != BLOCK_TAG {
                let game = save_load_game(e);
                let record = engine_core::typed_call!(crate::forms::FAMILY, 0x004f_d3c0, crate::forms::fields::read_u32_at_84(e, crate::word_as(game)));
                if record != 0 {
                    let id = e.mem.u32(record);
                    let form = engine_core::typed_call!(crate::forms::FAMILY, 0x0048_39c0, crate::forms::tesform::form_by_id(e, crate::word_as(id)));
                    let flags = e.mem.u32(record + 5);
                    let kind = u32::from(e.mem.u8(record + 9));
                    let name = e.vcall(form, 0x130, &[]).u32();
                    let id = e.mem.u32(record);
                    e.call(
                        DEBUG_PRINT,
                        &args![
                            BAD_HEADER_FORMAT,
                            SOURCE_FILE,
                            0x216u32,
                            id,
                            name,
                            kind,
                            flags
                        ],
                    );
                } else {
                    let game = save_load_game(e);
                    let byte = u32::from(engine_core::typed_call!(super::FAMILY, 0x008d_f040, super::fields::highprocess_read_u8_at_80(e, crate::word_as(game))));
                    e.call(
                        DEBUG_PRINT,
                        &args![BAD_HEADER_END_FORMAT, SOURCE_FILE, 0x216u32, byte],
                    );
                }
            }
            start = write_position(e);
            read(e, length, 2);
        }
        engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4d00, crate::forms::tesform::load_game_data_old(e, crate::word_as(this), crate::word_as(count), 2u32));
        let mut index = 0i32;
        while index < i32::from(e.mem.u16(count)) {
            read(e, entry, 1);
            read(e, entry + 2, 2);
            let crime_type = e.mem.u8(entry) as i8 as i32;
            let crime_index = u32::from(e.mem.u16(entry + 2));
            engine_core::typed_call!(super::FAMILY, 0x0097_27c0, super::process_lists::get_crime_by_index(e, crate::word_as(PROCESS_LISTS), crate::word_as(crime_type), crate::word_as(crime_index)); words PROCESS_LISTS, crime_type, crime_index);
            index += 1;
        }
        if !uses_blocks(e) {
            return;
        }
        let now = write_position(e);
        let game = save_load_game(e);
        let record = engine_core::typed_call!(crate::forms::FAMILY, 0x004f_d3c0, crate::forms::fields::read_u32_at_84(e, crate::word_as(game)));
        let end = u32::from(e.mem.u16(length)).wrapping_add(start);
        if record != 0 {
            let id = e.mem.u32(record);
            let form = engine_core::typed_call!(crate::forms::FAMILY, 0x0048_39c0, crate::forms::tesform::form_by_id(e, crate::word_as(id)));
            let (format, amount) = if now > end {
                (OVERRUN_FORMAT, now.wrapping_sub(end))
            } else if now < end {
                (UNDERRUN_FORMAT, end.wrapping_sub(now))
            } else {
                return;
            };
            let flags = e.mem.u32(record + 5);
            let kind = u32::from(e.mem.u8(record + 9));
            let name = e.vcall(form, 0x130, &[]).u32();
            let id = e.mem.u32(record);
            e.call(
                DEBUG_PRINT,
                &args![format, amount, SOURCE_FILE, 0x22au32, id, name, kind, flags],
            );
        } else if now > end {
            let byte = u32::from(engine_core::typed_call!(super::FAMILY, 0x008d_f040, super::fields::highprocess_read_u8_at_80(e, crate::word_as(game))));
            let amount = now.wrapping_sub(end);
            e.call(
                DEBUG_PRINT,
                &args![OVERRUN_END_FORMAT, amount, SOURCE_FILE, 0x22au32, byte],
            );
        } else if now < end {
            let byte = u32::from(engine_core::typed_call!(super::FAMILY, 0x008d_f040, super::fields::highprocess_read_u8_at_80(e, crate::word_as(game))));
            let amount = end.wrapping_sub(now);
            e.call(
                DEBUG_PRINT,
                &args![UNDERRUN_END_FORMAT, amount, SOURCE_FILE, 0x22au32, byte],
            );
        }
    });
}

// Typed from 009f0e00
pub fn flee_package_flee_package(
    e: &mut Engine,
    this: Ptr,
    reference: u32,
    cell: u32,
    location: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_07c0,
        crate::forms::package::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), FLEE_PACKAGE_VTABLE);
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, field(this, FLEE_POINT))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0096_a2d0,
        super::playercharacter_p4::fn_0096a2d0(e, crate::word_as(field(this, AVOID_LIST)))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_0fc0,
        crate::forms::package::set_pack_type(e, crate::word_as(this), crate::word_as(0x16u32))
    );
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082_6b40, crate::magic::components::reanimateeffect_set(e, crate::word_as(this), true); words this, 1u32);
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082_6b90, crate::magic::components::reanimateeffect_set_2(e, crate::word_as(this), true); words this, 1u32);
    e.mem.set_u8(field(this, EVALUATE_POINT), 1);
    if reference != 0 {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0xcu32)
        )
        .addr();
        let place = if block != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0067_f030,
                crate::forms::lifecycle::package_location_package_location(
                    e,
                    crate::word_as(block)
                )
            )
            .addr()
        } else {
            0
        };
        if cell == 0 && location == 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0067_f3c0,
                crate::forms::lifecycle::package_location_set_loc_reference(
                    e,
                    crate::word_as(place),
                    crate::word_as(reference)
                )
            );
            e.mem.set_u8(field(this, EVALUATE_POINT), 1);
        } else {
            if location != 0 {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0067_f3c0,
                    crate::forms::lifecycle::package_location_set_loc_reference(
                        e,
                        crate::word_as(place),
                        crate::word_as(location)
                    )
                );
            } else if cell != 0 {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0067_f410,
                    crate::forms::lifecycle::package_location_set_loc_cell(
                        e,
                        crate::word_as(place),
                        crate::word_as(cell)
                    )
                );
            }
            e.mem.set_u8(field(this, EVALUATE_POINT), 0);
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_1d30,
            crate::forms::package::set_location(e, crate::word_as(this), crate::word_as(place))
        );
        if place != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0067_0b30,
                crate::forms::destroy::package_location_destructor(e, crate::word_as(place), 1u32)
            );
        }
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x10u32)
        )
        .addr();
        let target = if block != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0067_ff70,
                crate::forms::package_target::construct(e, crate::word_as(block))
            )
        } else {
            0
        };
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_2fc0,
            crate::forms::package::set_target(e, crate::word_as(this), crate::word_as(target))
        );
        if target != 0 {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007b_3fa0,
                crate::interface::methods::trivial_deleting_destructor(
                    e,
                    crate::word_as(target),
                    1u32
                )
            );
        }
        engine_core::typed_call!(
            super::FAMILY,
            0x0098_4f60,
            super::fields::write_u32_at_18(e, crate::word_as(this), 0x13u32)
        );
        let target = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, this));
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0068_00b0,
            crate::forms::package_target::set_targ_type(e, crate::word_as(target), 0u32)
        );
        let target = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, this));
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0068_0110,
            crate::forms::package_target::set_targ_reference(
                e,
                crate::word_as(target),
                crate::word_as(reference)
            )
        );
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0067_4d70, crate::forms::package::set_is_created(e, crate::word_as(this), 1u8); words this, 1u32);
    for word in 0..3 {
        let value = e.mem.u32(FLEE_ZERO_POINT + 4 * word);
        e.mem.set_u32(field(this, FLEE_POINT) + 4 * word, value);
    }
    let timer = x87_quiet_bits(e.global::<u32>(0x0101_2054));
    e.mem.set_u32(field(this, FLEE_TIMER), timer);
    e.mem.set_u8(field(this, FLEE_SUCCEEDED), 0);
    e.mem.set_u32(field(this, TELEPORT_DOOR), 0);
    e.mem.set_u32(field(this, REF_FLEE_TO), 0);
    e.mem.set_u8(field(this, KNOWS_TARGET), 0);
    e.mem.set_u8(field(this, USE_HORSE), 0);
    e.mem.set_u8(field(this, COMBAT_MODE), 1);
    this
}

// Typed from 009f1210
pub fn flee_package_get_closest_avoided_ref(e: &mut Engine, this: Ptr, reference: u32) -> u32 {
    if e.mem.u8(field(this, EVALUATE_POINT)) == 0
        || !engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_53d0,
            crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(reference))
        )
    {
        return 0;
    }
    let mut node = field(this, AVOID_LIST);
    let mut best = x87_quiet_bits(e.global::<u32>(0x0101_6970));
    let mut closest = 0;
    while node != 0 {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(item) == 0 {
            break;
        }
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let candidate = e.mem.u32(item);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        let distance = x87_store32(
            engine_core::typed_call!(crate::refr_3d::FAMILY, 0x0057_23b0, crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(e, crate::word_as(candidate), crate::word_as(reference), 0u8, 0u8); registers candidate, reference, 0u32, 0u32)
                .f64(),
        );
        let gone = typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, candidate))
            || e.vcall(candidate, 0x22c, &args![0u32]).bool();
        if gone {
            {
                let parameters = args![this, candidate];
                e.inline_helper().call(0x009f_1350, &parameters);
            };
            node = field(this, AVOID_LIST);
        } else if x87_load32(distance) < x87_load32(best) {
            best = x87_quiet_bits(distance);
            closest = candidate;
        }
    }
    closest
}

// Typed from 009f1440
pub fn add_avoidance_sphere(e: &mut Engine, this: Ptr) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x18u32)
    );
    let array = if block != 0 {
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_3850,
            crate::pathing::requests::avoid_array_derived_new(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    let base_radius = if typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, this)) != 0 {
        let target = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, this));
        let value = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, target))
            .into_ret()
            .i32();
        x87_store32(f64::from(value))
    } else {
        x87_quiet_bits(e.global::<u32>(0x0102_31a0))
    };
    let base_radius = x87_quiet_bits(base_radius);
    let floor = x87_quiet_bits(e.global::<u32>(0x0103_2adc));
    let radius = x87_store32(
        engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(x87_quiet_bits(base_radius)), crate::word_as(floor)); registers x87_quiet_bits(base_radius), floor)
            .f64(),
    );
    e.with_stack(0x58, |e, frame| {
        let ebp = frame.addr() + 0x58;
        let mut node = field(this, AVOID_LIST);
        while node != 0 {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let reference = e.mem.u32(item);
            let skip = reference == 0
                || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, reference))
                || e.vcall(reference, 0x22c, &args![0u32]).bool();
            if !skip {
                let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array));
                engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_3ad0, crate::pathing::requests::avoid_array_set_size(e, crate::word_as(array), crate::word_as(count.wrapping_add(1)), 1u8); words array, count.wrapping_add(1), 1u32);
                let hundred = x87_quiet_bits(e.global::<u32>(0x0101_6410));
                let square = x87_store32(x87_mul(x87_load32(radius), x87_m32(radius)));
                let height = x87_store32(
                    engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(x87_quiet_bits(square)), crate::word_as(hundred)); registers x87_quiet_bits(square), hundred)
                        .f64(),
                );
                let point = e.vcall(reference, 0x1f4, &args![]).u32();
                let sphere = e
                    .call(
                        0x0069_15d0,
                        &args![
                            ebp - 0x50,
                            point,
                            x87_quiet_bits(radius),
                            x87_quiet_bits(height)
                        ],
                    )
                    .u32();
                let slot = engine_core::typed_call!(crate::pathing::FAMILY, 0x006a_1400, crate::pathing::pov_search::element_24_forward(e, crate::word_as(array), crate::word_as(count)));

                for word in 0..9 {
                    let value = e.mem.u32(sphere.wrapping_add(4 * word));
                    e.mem.set_u32(slot.wrapping_add(4 * word), value);
                }
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    });
    array
}

// Typed from 009f1830
pub fn prune_avoidance_spheres(e: &mut Engine, this: Ptr, combat: u32) {
    let mut node = field(this, AVOID_LIST);
    let setting = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, 0x011c_d348u32)
    );
    let limit = x87_quiet_bits(e.mem.u32(setting));
    while node != 0 {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(item) == 0 {
            break;
        }
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let reference = e.mem.u32(item);
        let actor = if e.vcall(reference, 0x100, &args![]).bool() {
            reference
        } else {
            0
        };
        let mut drop = e.vcall(reference, 0x22c, &args![0u32]).bool()
            || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, reference));
        if !drop && actor != 0 && e.mem.u8(field(this, COMBAT_MODE)) != 0 {
            if (engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x0049_3bb0,
                crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))
            ) != 0)
                || actor == e.global::<u32>(FLEE_PLAYER)
            {
                drop = if combat == 0 {
                    false
                } else {
                    let now = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_5dd0, crate::cell_refs::fields::extradataobjects_read_hit_clock(e); registers ).f64();
                    let seen = e.vcall(combat, 0x20, &args![actor, 0u32]).f64();
                    let since = x87_sub(now, seen);

                    x87_load32(limit) < since
                };
            } else {
                drop = true;
            }
        }
        if drop {
            engine_core::typed_call!(
                crate::sky::FAMILY,
                0x0063_f7b0,
                crate::sky::runs::pop_first_node(e, crate::word_as(node))
            );
            node = field(this, AVOID_LIST);
        } else {
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    }
}

// Typed from 009f19f0
pub fn avoidance_save_size(e: &mut Engine, this: Ptr) -> u16 {
    let mut size = 0u16;
    size = size.wrapping_add(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_8fd0,
        crate::forms::package_save::save_size(e, crate::word_as(this))
    ));
    let start = size;
    let manager = flee_save_load_game(e);
    if engine_core::typed_call!(crate::forms::FAMILY, 0x0086_2110, crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(e, crate::word_as(manager)); registers manager).bool() {
        size = size.wrapping_add(4);
        size = size.wrapping_add(2);
    }
    let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(field(this, AVOID_LIST)))
    ))
    .u32();
    size = crate::word_as(
        u32::from(size)
            .wrapping_add(count.wrapping_mul(4))
            .wrapping_add(2),
    );
    for step in [4u16, 4, 1, 1, 1, 4, 0xc, 1, 1] {
        size = size.wrapping_add(step);
    }
    if logging(e) {
        let difference = (i32::from(size) - i32::from(start)) as u32;
        let manager = flee_save_load_game(e);
        let record = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x004f_d3e0,
            crate::multibound::getters::world_space(e, crate::word_as(manager))
        );
        if record != 0 {
            let (id, name, _, flags) = logged_form(e, record);
            typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words 0x0101_2cb0u32, difference, id, name, flags, 0x237u32, FLEE_SOURCE_FILE);
        } else {
            typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words 0x0101_2c78u32, difference, 0x237u32, FLEE_SOURCE_FILE);
        }
    }
    size
}

// Typed from 009f1b70
pub fn save_avoidance(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_9120,
        crate::forms::package_save::save_old(e, crate::word_as(this))
    );
    e.with_stack(0x48, |e, frame| {
        let ebp = frame.addr() + 0x48;
        let length = ebp - 0xc;
        e.mem.set_u16(length, 0);
        let mut block = 0u32;
        let manager = flee_save_load_game(e);
        let mut start = engine_core::typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(manager)));
        if logging(e) {
            let manager = flee_save_load_game(e);
            start = engine_core::typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(manager)));
        }
        let manager = flee_save_load_game(e);
        if engine_core::typed_call!(crate::forms::FAMILY, 0x0086_2110, crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(e, crate::word_as(manager)); registers manager).bool() {
            let header = ebp - 0x24;
            e.mem.set_u32(header, BLOCK_HEADER);
            let manager = flee_save_load_game(e);
            engine_core::typed_call!(crate::forms::FAMILY, 0x0085_79b0, crate::forms::operations::tessaveloadgame_invoke_memcpy(e, crate::word_as(manager), crate::word_as(header), 4u32));
            let manager = flee_save_load_game(e);
            block = engine_core::typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(manager)));
            let manager = flee_save_load_game(e);
            engine_core::typed_call!(crate::forms::FAMILY, 0x0085_79b0, crate::forms::operations::tessaveloadgame_invoke_memcpy(e, crate::word_as(manager), crate::word_as(length), 2u32));
        }
        let count = ebp - 0x20;
        e.mem.set_u16(count, 0);
        let manager = flee_save_load_game(e);
        let count_at = engine_core::typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(manager)));
        let manager = flee_save_load_game(e);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0085_79b0, crate::forms::operations::tessaveloadgame_invoke_memcpy(e, crate::word_as(manager), crate::word_as(count), 2u32));
        let mut node = field(this, AVOID_LIST);
        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let reference = e.mem.u32(item);
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
            let slot = ebp - 0x28;
            e.mem.set_u32(slot, id);
            engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4d20, crate::forms::tesform::save_numeric_id(e, crate::word_as(this), crate::word_as(slot), 4u32));
            let counted = e.mem.u16(count).wrapping_add(1);
            e.mem.set_u16(count, counted);
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        let counted = e.mem.u16(count);
        e.mem.set_u16(count_at, counted);
        for (offset, slot) in [(REF_FLEE_TO, ebp - 0x14), (TELEPORT_DOOR, ebp - 0x18)] {
            e.mem.set_u32(slot, 0);
            let form = e.mem.u32(field(this, offset));
            if form != 0 {
                let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
                e.mem.set_u32(slot, id);
            }
            engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4d20, crate::forms::tesform::save_numeric_id(e, crate::word_as(this), crate::word_as(slot), 4u32));
        }
        for (offset, size) in [
            (COMBAT_MODE, 1u32),
            (KNOWS_TARGET, 1),
            (FLEE_SUCCEEDED, 1),
            (FLEE_TIMER, 4),
            (FLEE_POINT, 0xc),
            (EVALUATE_POINT, 1),
            (USE_HORSE, 1),
        ] {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ce0, crate::forms::tesform::save_game_data_old(e, crate::word_as(this), crate::word_as(field(this, offset)), crate::word_as(size)));
        }
        if logging(e) {
            let manager = flee_save_load_game(e);
            let now = engine_core::typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(manager)));
            let manager = flee_save_load_game(e);
            let record = engine_core::typed_call!(crate::multibound::FAMILY, 0x004f_d3e0, crate::multibound::getters::world_space(e, crate::word_as(manager)));
            let difference = now.wrapping_sub(start);
            if record != 0 {
                let (id, name, _, flags) = logged_form(e, record);
                typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words 0x0101_53a0u32, difference, id, name, flags, 0x26au32, FLEE_SOURCE_FILE);
            } else {
                typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words 0x0101_536cu32, difference, 0x26au32, FLEE_SOURCE_FILE);
            }
        }
        let manager = flee_save_load_game(e);
        if engine_core::typed_call!(crate::forms::FAMILY, 0x0086_2110, crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(e, crate::word_as(manager)); registers manager).bool() {
            let manager = flee_save_load_game(e);
            let now = engine_core::typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(manager)));
            if now > block.wrapping_add(0xffff) {
                e.call(PRINT, &args![0x0101_5318u32, FLEE_SOURCE_FILE, 0x26au32]);
            }
            e.mem.set_u16(block, crate::word_as(now.wrapping_sub(block)));
        }
    });
}

// Typed from 009f1e80
pub fn flee_package_load_game(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_9340,
        crate::forms::package_save::load_old(e, crate::word_as(this))
    );
    e.with_stack(0x40, |e, frame| {
        let ebp = frame.addr() + 0x40;
        let length = ebp - 8;
        e.mem.set_u16(length, 0);
        let mut start = 0u32;
        let manager = flee_save_load_game(e);
        if engine_core::typed_call!(crate::forms::FAMILY, 0x0086_2110, crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(e, crate::word_as(manager)); registers manager).bool() {
            let header = ebp - 0x1c;
            let manager = flee_save_load_game(e);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0085_79e0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                    e,
                    crate::word_as(manager),
                    crate::word_as(header),
                    4u32
                )
            );
            if e.mem.u32(header) != BLOCK_HEADER {
                let manager = flee_save_load_game(e);
                let record = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004f_d3c0,
                    crate::forms::fields::read_u32_at_84(e, crate::word_as(manager))
                );
                if record != 0 {
                    let (_, name, version, flags) = logged_form(e, record);
                    let id = e.mem.u32(record);
                    e.call(
                        PRINT,
                        &args![
                            0x0101_5718u32,
                            FLEE_SOURCE_FILE,
                            0x272u32,
                            id,
                            name,
                            version,
                            flags
                        ],
                    );
                } else {
                    let manager = flee_save_load_game(e);
                    let version = u32::from(engine_core::typed_call!(
                        super::FAMILY,
                        0x008d_f040,
                        super::fields::highprocess_read_u8_at_80(e, crate::word_as(manager))
                    ));
                    e.call(
                        PRINT,
                        &args![0x0101_56a8u32, FLEE_SOURCE_FILE, 0x272u32, version],
                    );
                }
            }
            let manager = flee_save_load_game(e);
            start = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(manager))
            );
            let manager = flee_save_load_game(e);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0085_79e0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                    e,
                    crate::word_as(manager),
                    crate::word_as(length),
                    2u32
                )
            );
        }
        let count = ebp - 0x18;
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4d00,
            crate::forms::tesform::load_game_data_old(
                e,
                crate::word_as(this),
                crate::word_as(count),
                2u32
            )
        );
        let mut index = 0i32;
        while index < i32::from(e.mem.u16(count)) {
            let read = ebp - 0x2c;
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4d40,
                crate::forms::tesform::load_numeric_id(
                    e,
                    crate::word_as(this),
                    crate::word_as(read),
                    4u32
                )
            );
            let id = e.mem.u32(read);
            let slot = ebp - 0x3c;
            e.mem.set_u32(slot, id);
            crate::forms::unplaced_a_005::prepend(e, field(this, AVOID_LIST), slot);
            index += 1;
        }
        for (slot, offset) in [(ebp - 0x10, REF_FLEE_TO), (ebp - 0x14, TELEPORT_DOOR)] {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4d40,
                crate::forms::tesform::load_numeric_id(
                    e,
                    crate::word_as(this),
                    crate::word_as(slot),
                    4u32
                )
            );
            let id = e.mem.u32(slot);
            e.mem.set_u32(field(this, offset), id);
        }
        for (offset, size) in [
            (COMBAT_MODE, 1u32),
            (KNOWS_TARGET, 1),
            (FLEE_SUCCEEDED, 1),
            (FLEE_TIMER, 4),
            (FLEE_POINT, 0xc),
            (EVALUATE_POINT, 1),
        ] {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4d00,
                crate::forms::tesform::load_game_data_old(
                    e,
                    crate::word_as(this),
                    crate::word_as(field(this, offset)),
                    crate::word_as(size)
                )
            );
        }
        let manager = flee_save_load_game(e);
        if engine_core::typed_call!(
            super::FAMILY,
            0x008d_f040,
            super::fields::highprocess_read_u8_at_80(e, crate::word_as(manager))
        ) >= 0x71
        {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4d00,
                crate::forms::tesform::load_game_data_old(
                    e,
                    crate::word_as(this),
                    crate::word_as(field(this, USE_HORSE)),
                    1u32
                )
            );
        }
        let manager = flee_save_load_game(e);
        if engine_core::typed_call!(crate::forms::FAMILY, 0x0086_2110, crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(e, crate::word_as(manager)); registers manager).bool() {
            let length = e.mem.u16(length);
            check_load_block(e, start, length);
        }
    });
}

// Typed from 009f2220
pub fn resolve_avoidance(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_96c0,
        crate::forms::package_save::after_load(e, crate::word_as(this))
    );
    e.with_stack(0x20, |e, frame| {
        let ebp = frame.addr() + 0x20;
        let mut node = field(this, AVOID_LIST);
        let mut previous = 0u32;
        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let id = e.mem.u32(item);
            let resolved = ebp - 0x14;
            e.mem.set_u32(resolved, id);
            if id != 0 {
                let reference = cast_loaded(e, id, TYPE_TES_OBJECT_REFR);
                e.mem.set_u32(resolved, reference);
            }
            if e.mem.u32(resolved) == 0 {
                if previous == 0 {
                    engine_core::typed_call!(
                        crate::sky::FAMILY,
                        0x0063_f7b0,
                        crate::sky::runs::pop_first_node(e, crate::word_as(node))
                    );
                } else {
                    let value = ebp - 0x1c;
                    e.mem.set_u32(value, id);
                    engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0090_5330,
                        crate::ai::combat_behavior::remove_list_item_by_pointer(
                            e,
                            crate::word_as(previous),
                            crate::word_as(value)
                        )
                    );
                    node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, previous));
                }
            } else {
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0072_6c60,
                    crate::interface::small_units::fn_00726c60(
                        e,
                        crate::word_as(node),
                        crate::word_as(resolved)
                    )
                );
                previous = node;
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
        }
    });
    let flee_to = e.mem.u32(field(this, REF_FLEE_TO));
    if flee_to != 0 {
        let actor = cast_loaded(e, flee_to, TYPE_ACTOR);
        e.mem.set_u32(field(this, REF_FLEE_TO), actor);
    }
    let door = e.mem.u32(field(this, TELEPORT_DOOR));
    if door != 0 {
        let reference = cast_loaded(e, door, TYPE_TES_OBJECT_REFR);
        e.mem.set_u32(field(this, TELEPORT_DOOR), reference);
    }
}

// Typed from 009f2380
pub fn flee_package_save_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_97c0,
        crate::forms::package_save::save_game(e, crate::word_as(this), crate::word_as(buffer))
    );
    for (offset, size) in [
        (EVALUATE_POINT, 1u32),
        (COMBAT_MODE, 1),
        (FLEE_POINT, 0xc),
        (FLEE_TIMER, 4),
        (FLEE_SUCCEEDED, 1),
        (KNOWS_TARGET, 1),
        (USE_HORSE, 1),
    ] {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(field(this, offset)),
                crate::word_as(size),
                0u32
            )
        );
    }
    for offset in [TELEPORT_DOOR, REF_FLEE_TO] {
        let form = e.mem.u32(field(this, offset));
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5df0,
            crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(form), 0u32)
        );
    }
    let mut count = 0u32;
    let block = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5f20,
        crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
    );
    let mut node = field(this, AVOID_LIST);
    while node != 0 {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let reference = e.mem.u32(item);
        if reference != 0 {
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_5df0,
                crate::save::refs::save_form_id(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(reference),
                    0u32
                )
            );
            count = count.wrapping_add(1);
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5ff0,
        crate::save::savegame_buffer::finish_variable_value(
            e,
            crate::word_as(buffer),
            crate::word_as(count),
            crate::word_as(block)
        )
    );
}

// Typed from 009f3af0
pub fn resolve_sandbox_location(e: &mut Engine, this: Ptr, actor: Ptr, location: Ptr) {
    let base = this.addr();
    let kind = e
        .call(PACKAGE_LOCATION_GET_LOC_TYPE, &args![location])
        .u32();
    match kind {
        0 => {
            let reference = e
                .call(PACKAGE_LOCATION_GET_LOC_REFERENCE, &args![location])
                .u32();
            e.mem.set_u32(base + LOCATION, reference);
        }
        4 | 5 => {
            let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            if object != 0 {
                let reference = e.vcall(object, 0x514, &args![]).u32();
                e.mem.set_u32(base + LOCATION, reference);
            }
        }
        6 => {
            let reference = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_9b80,
                crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link_c(
                    e,
                    crate::word_as(actor)
                )
            ))
            .u32();
            e.mem.set_u32(base + LOCATION, reference);
        }
        _ => e.mem.set_u32(base + LOCATION, 0),
    }
    let reference = e.mem.u32(base + LOCATION);
    if reference == 0 {
        return;
    }
    let list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    );
    if engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_e410,
        crate::extra_data::links::linked_ref(e, crate::word_as(list))
    ) == 0
    {
        return;
    }
    e.mem.set_u32(base + NEXT_TIME_TO_CHANGE_LOCATIONS, 0);
    let reference = e.mem.u32(base + LOCATION);
    let list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    );
    let extra = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_fe90,
        crate::extra_data::rooms::patrol_ref_data(e, crate::word_as(list))
    );
    if extra == 0 {
        return;
    }
    let start = now(e);
    let seconds = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_7f50,
        crate::pathing::search::first_float(e, crate::word_as(extra))
    );
    let thousand: f64 = e.global(THOUSAND);
    let milliseconds = timer_milliseconds(seconds, thousand);
    e.mem.set_u32(
        base + NEXT_TIME_TO_CHANGE_LOCATIONS,
        start.wrapping_add(milliseconds),
    );
}

// Typed from 009f3c90
pub fn activity_has_ended(e: &mut Engine, this: Ptr, ended: Ptr) -> bool {
    let base = this.addr();
    let day = engine_core::typed_call!(
        super::FAMILY,
        0x0096_11e0,
        super::actor_frame::word_at_18(e, crate::word_as(SANDBOX_CALENDAR))
    );
    let hour = engine_core::typed_call!(crate::save::FAMILY, 0x0086_7da0, crate::save::calendar::calendar_get_hour(e, crate::word_as(SANDBOX_CALENDAR)); registers SANDBOX_CALENDAR).f64();
    let hour = x87_store32(hour);
    let mut flag = 0u8;
    if e.mem.u32(base + ACTIVITY) == 0xffff_ffff {
        return true;
    }
    let (end_day, end) = activity_end(e, base);
    if day == end_day {
        let end = x87_load32(end);
        let hour = x87_load32(hour);
        if end > hour {
            return false;
        }
        flag = 1;
    } else if day < end_day {
        return false;
    }
    if !ended.is_null() {
        e.mem.set_u8(ended.addr(), flag);
    }
    true
}

// Typed from 009f3d50
pub fn is_inside_activity(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    let day = engine_core::typed_call!(
        super::FAMILY,
        0x0096_11e0,
        super::actor_frame::word_at_18(e, crate::word_as(SANDBOX_CALENDAR))
    );
    let hour = engine_core::typed_call!(crate::save::FAMILY, 0x0086_7da0, crate::save::calendar::calendar_get_hour(e, crate::word_as(SANDBOX_CALENDAR)); registers SANDBOX_CALENDAR).f64();
    let hour = x87_load32(x87_store32(hour));
    if e.mem.u32(base + ACTIVITY) == 0xffff_ffff {
        return true;
    }
    let (end_day, end) = activity_end(e, base);
    if day < e.mem.u32(base + ACTIVITY_START_DAY) || day > end_day {
        return false;
    }
    if day == e.mem.u32(base + ACTIVITY_START_DAY) {
        let start = x87_load32(e.mem.u32(base + ACTIVITY_START_HOUR));

        if start > hour {
            return false;
        }
    }
    if day == end_day {
        let end = x87_load32(end);

        if end <= hour {
            return false;
        }
    }
    true
}

// Typed from 009f3e80
pub fn select_next_activity(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let picked = e.with_stack(9, |e, slots| {
        let ended = Ptr::new(slots.addr() + 8);
        if !typed_call!(crate::ai::FAMILY, 0x009f_3c90, crate::ai::combat_coordination::activity_has_ended(e, this, ended); inline) {
            return None;
        }
        let day = engine_core::typed_call!(super::FAMILY, 0x0096_11e0, super::actor_frame::word_at_18(e, crate::word_as(SANDBOX_CALENDAR)));
        let hour = engine_core::typed_call!(crate::save::FAMILY, 0x0086_7da0, crate::save::calendar::calendar_get_hour(e, crate::word_as(SANDBOX_CALENDAR)); registers SANDBOX_CALENDAR).f64();
        let hour = x87_store32(hour);
        let max = x87_quiet_bits(e.mem.u32(SANDBOX_FLOAT_MAX));
        let mut best_wait = max;
        let mut best_start = max;
        let mut best_duration = max;
        e.mem.set_u32(slots.addr(), max);
        e.mem.set_u32(slots.addr() + 4, max);
        let mut best_activity = 0xffff_fffeu32;
        let mut best_day = 0u32;
        let mut found = false;
        let hours_per_day: f64 = e.global(HOURS_PER_DAY);
        let zero: f64 = e.global(SANDBOX_ZERO);
        let mut activity = 0i32;
        while activity < 4 {
            let start_slot = slots.addr();
            let duration_slot = slots.addr() + 4;
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0064_3540,
                crate::forms::unplaced_a_009::pick_range_table_values(
                    e,
                    crate::word_as(activity),
                    crate::word_as(start_slot),
                    crate::word_as(duration_slot)
                )
            );
            let start = e.mem.u32(start_slot);
            let duration = e.mem.u32(duration_slot);
            let end = x87_add(x87_load32(start), x87_m32(duration));


            let next_day = x87_load32(hour) >= end;
            if e.mem.u8(ended.addr()) != 0
                && !next_day
                && activity as u32 == e.mem.u32(base + ACTIVITY)
            {
                activity += 1;
                continue;
            }
            let begin = if next_day {
                x87_add(x87_load32(start), hours_per_day)
            } else {
                x87_load32(start)
            };
            let begin = x87_store32(begin);
            let wait = x87_store32(x87_sub(x87_load32(begin), x87_m32(hour)));

            let immediate = x87_load32(wait) <= zero;

            if immediate || x87_load32(best_wait) > x87_load32(wait) {
                best_wait = wait;
                best_activity = activity as u32;
                best_start = x87_quiet_bits(start);
                best_day = if next_day { day.wrapping_add(1) } else { day };
                best_duration = x87_quiet_bits(duration);
                found = true;
                if immediate {
                    break;
                }
            }
            activity += 1;
        }
        found.then_some((best_activity, best_start, best_day, best_duration))
    });
    if let Some((activity, start, day, duration)) = picked {
        e.mem.set_u32(base + ACTIVITY, activity);
        e.mem.set_u32(base + ACTIVITY_START_HOUR, start);
        e.mem.set_u32(base + ACTIVITY_START_DAY, day);
        e.mem.set_u32(base + ACTIVITY_DURATION, duration);
    }
}

// Typed from 009f43c0
pub fn sand_box_actor_package_data_should_pick_new_procedure(
    e: &mut Engine,
    this: Ptr,
    actor: Ptr,
) -> bool {
    let base = this.addr();
    let package = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x0093_44a0,
        crate::ai_queries::queries::current_package(e, crate::word_as(actor))
    );
    if package != 0 {
        let package: Ptr = Ptr::new(package);
        let mut changed = false;
        if e.mem.u8(base + BED) != 0
            && !engine_core::typed_call!(
                super::FAMILY,
                0x009f_4600,
                super::operations::sandboxpackage_get_bool(e, crate::word_as(package))
            )
        {
            e.mem.set_u8(base + BED, 0);
            changed = true;
        }
        if e.mem.u8(base + FOOD) != 0
            && !engine_core::typed_call!(
                super::FAMILY,
                0x009f_45e0,
                super::operations::sandboxpackage_get_offset(e, crate::word_as(package))
            )
        {
            e.mem.set_u8(base + FOOD, 0);
            changed = true;
        }
        if e.mem.u8(base + CHAIR) != 0
            && !engine_core::typed_call!(
                super::FAMILY,
                0x009f_4620,
                super::operations::sandboxpackage_get_bool_2(e, crate::word_as(package))
            )
        {
            e.mem.set_u8(base + CHAIR, 0);
            changed = true;
        }
        if changed {
            let time = now(e);
            e.mem.set_u32(base + NEXT_TIME_TO_SCAN_WORLD, time);
            return true;
        }
    }
    if e.mem.u32(base + LOCATION) != 0
        && e.mem.u32(base + PROCEDURE) != 4
        && e.mem.u32(base + NEXT_TIME_TO_CHANGE_LOCATIONS) != 0xffff_ffff
    {
        let time = now(e);
        if time > e.mem.u32(base + NEXT_TIME_TO_CHANGE_LOCATIONS) {
            return true;
        }
    }
    if !{
        let parameters = args![this, actor, true];
        e.inline_helper().call(0x009f_4300, &parameters).bool()
    } {
        return false;
    }
    if e.mem.u8(base + SHOULD_PICK_NEW_PROCEDURE) != 0 {
        return true;
    }
    if e.mem.u32(base + PROCEDURE) == 0xffff_ffff {
        return true;
    }
    let zero: f64 = e.global(SANDBOX_ZERO);
    let duration = x87_load32(e.mem.u32(base + PROCEDURE_DURATION));

    if duration <= zero {
        return true;
    }
    let total = x87_load32(e.mem.u32(base + TOTAL_TIME));

    if total == zero {
        return true;
    }
    if e.mem.u32(base + STATE) != 3 && e.mem.u32(base + CURRENT_TARGET_OBJECT) != 0 {
        let marker = u32::from(e.mem.u8(base + CURRENT_TARGET_MARKER));
        let object = e.mem.u32(base + CURRENT_TARGET_OBJECT);
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7f80,
            crate::cell_refs::object_refr_p2::tes_object_refr_get_marker_used(
                e,
                crate::word_as(object),
                crate::word_as(marker),
                crate::word_as(1u32)
            )
        ))
        .bool()
        {
            return true;
        }
    }
    if typed_call!(crate::ai::FAMILY, 0x009f_3c90, crate::ai::combat_coordination::activity_has_ended(e, this, Ptr::NULL); inline)
    {
        return true;
    }
    if typed_call!(crate::ai::FAMILY, 0x009f_3d50, crate::ai::combat_coordination::is_inside_activity(e, this); inline)
        && {
            let parameters = args![this];
            e.inline_helper().call(0x009f_3e20, &parameters).u8()
        } != 0
    {
        let activity = e.mem.u32(base + ACTIVITY);
        let wanted = e
            .mem
            .u32(PROCEDURES_FOR_ACTIVITIES.wrapping_add(activity.wrapping_mul(4)));
        return e.mem.u32(base + PROCEDURE) != wanted;
    }
    let hour = engine_core::typed_call!(crate::save::FAMILY, 0x0086_7da0, crate::save::calendar::calendar_get_hour(e, crate::word_as(SANDBOX_CALENDAR)); registers SANDBOX_CALENDAR).f64();
    let hour = f32::from_bits(x87_store32(hour));
    let last = f32::from_bits(x87_quiet_bits(e.mem.u32(base + LAST_TIME_CHANGED)));
    let passed = {
        let parameters = args![this, last, hour];
        e.inline_helper().call(0x009f_41f0, &parameters).f32()
    };
    let passed = x87_load32(x87_store32(f64::from(passed)));
    let duration = x87_load32(e.mem.u32(base + PROCEDURE_DURATION));

    duration < passed
}

// Typed from 009f4700
pub fn choose_scored_procedure(e: &mut Engine, this: Ptr, actor: Ptr, package: Ptr) {
    let base = this.addr();
    e.mem.set_u8(base + SHOULD_PICK_NEW_PROCEDURE, 0);
    typed_call!(crate::ai::FAMILY, 0x009f_3e80, crate::ai::combat_coordination::select_next_activity(e, this); inline);
    let zero: f64 = e.global(SANDBOX_ZERO);
    if x87_load32(e.mem.u32(base + TOTAL_TIME)) == zero {
        if !package.is_null()
            && engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_d8a0,
                crate::extra_data::packages::package_time_stamp(e, crate::word_as(package))
            ) != 0
        {
            let list = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_d8a0,
                crate::extra_data::packages::package_time_stamp(e, crate::word_as(package))
            );
            let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list))
                .into_ret()
                .i32();
            e.mem
                .set_u32(base + TOTAL_TIME, x87_store32(f64::from(count)));
        }
        if x87_load32(e.mem.u32(base + TOTAL_TIME)) == zero {
            let value = x87_quiet_bits(e.mem.u32(DEFAULT_TOTAL_TIME));
            e.mem.set_u32(base + TOTAL_TIME, value);
        }
    }
    let current = e.mem.u32(base + CURRENT_TARGET_OBJECT);
    if current != 0 && e.mem.u32(base + PREV_TARGET_OBJECT) != current {
        let time = now(e);
        let seconds = setting(e, SANDBOX_SETTING_INT, SETTING_PREVIOUS_TARGET_SECONDS);
        let seconds = e.mem.u32(seconds);
        e.mem.set_u32(
            base + PREV_TARGET_CHANGED_TIME_STAMP,
            time.wrapping_add(seconds.wrapping_mul(1000)),
        );
        let current = e.mem.u32(base + CURRENT_TARGET_OBJECT);
        e.mem.set_u32(base + PREV_TARGET_OBJECT, current);
    }
    if e.mem.u32(base + PREV_TARGET_OBJECT) != 0 {
        let time = now(e);
        if time > e.mem.u32(base + PREV_TARGET_CHANGED_TIME_STAMP) {
            e.mem.set_u32(base + PREV_TARGET_OBJECT, 0);
        }
    }
    if e.mem.u32(base + CURRENT_TARGET_OBJECT) != 0 {
        let marker = u32::from(e.mem.u8(base + CURRENT_TARGET_MARKER));
        let object = e.mem.u32(base + CURRENT_TARGET_OBJECT);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8150,
            crate::cell_refs::reference_streams::tes_object_refr_set_marker_reserved(
                e,
                crate::word_as(object),
                crate::word_as(marker),
                crate::word_as(0u32)
            )
        ; words object, marker, 0u32);
    }
    e.mem.set_u32(base + CURRENT_TARGET_OBJECT, 0);
    e.mem.set_u8(base + CURRENT_TARGET_MARKER, 0x7f);
    e.mem.set_u32(base + PROCEDURE, 0xffff_ffff);
    e.mem.set_f32(base + PROCEDURE_DURATION, 0.0);
    let time = now(e);
    if time >= e.mem.u32(base + NEXT_TIME_TO_SCAN_WORLD) {
        engine_core::typed_call!(
            super::FAMILY,
            0x009f_4060,
            super::methods::sandboxpackage_update_data_handler_test(e, crate::word_as(this))
        );
        typed_call!(crate::ai::FAMILY, 0x009f_54d0, crate::ai::combat_coordination::sand_box_actor_package_data_scan_world(e, this, actor); inline);
        let time = now(e);
        let first = setting(e, SANDBOX_SETTING_INT, SETTING_SCAN_DELAY_A);
        let first = e.mem.u32(first).wrapping_mul(1000);
        let second = setting(e, SANDBOX_SETTING_INT, SETTING_SCAN_DELAY_B);
        let second = e.mem.u32(second).wrapping_mul(1000);
        let delay = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            super::FAMILY,
            0x0094_4460,
            super::operations::playercharacter_query_in_order(
                e,
                crate::word_as(second),
                crate::word_as(first)
            )
        ))
        .u32();
        e.mem
            .set_u32(base + NEXT_TIME_TO_SCAN_WORLD, time.wrapping_add(delay));
    }
    let in_activity = typed_call!(crate::ai::FAMILY, 0x009f_3d50, crate::ai::combat_coordination::is_inside_activity(e, this); inline)
        && {
            let parameters = args![this];
            e.inline_helper().call(0x009f_3e20, &parameters).u8()
        } != 0;
    let mut weights = [0i32; 6];
    if in_activity {
        let activity = e.mem.u32(base + ACTIVITY);
        let procedure = e
            .mem
            .u32(PROCEDURES_FOR_ACTIVITIES.wrapping_add(activity.wrapping_mul(4)));

        weights[procedure as usize] = 10;
    } else {
        for (i, weight) in (0u32..).zip(weights.iter_mut()) {
            *weight = i32::from(e.mem.u8(base + PROCEDURE_WEIGHT + i));
        }
        weights[1] = 0;
        if e.mem.u8(base + FOOD) != 0 {
            weights[2] = weights[2].wrapping_add(0x14);
        }
        if e.mem.u8(base + CHAIR) == 0 {
            weights[2] = weights[2].wrapping_sub(0xf);
        }
        if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
            let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            let value = e.vcall(object, 0xb8, &args![]).f64();

            if value > zero {
                weights[5] = 0;
            }
        }
    }
    let mut total = 0i32;
    let targets: Ptr = Ptr::new(base + POTENTIAL_TARGETS);
    let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, targets))
        .into_ret()
        .i32();

    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    e.with_stack(0x24, |e, locals| {
        let position = locals.addr();
        let difference = locals.addr() + 0xc;
        let attack = locals.addr() + 0x18;
        let (cell, radius, _) = search_centre(e, base, actor, position, true);
        let world = if cell != 0 {
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_ddd0, crate::cell_refs::cell_members::world_space(e, crate::word_as(cell)))
        } else {
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5d70, crate::cell_refs::reference_streams::tes_object_refr_get_world_space(e, crate::word_as(actor)))).u32()
        };
        let range = setting(e, SETTING_FLOAT, SETTING_DIALOGUE_RANGE);
        let far = x87_store32(x87_add(x87_load32(radius), x87_m32(e.mem.u32(range))));
        let near_squared = x87_store32(x87_mul(x87_load32(radius), x87_m32(radius)));
        let far_squared = x87_store32(x87_mul(x87_load32(far), x87_m32(far)));
        let mut index = 0i32;
        while index < count {
            let choice: Ptr = e
                .call(0x009f_6190, &engine_core::args![targets, index as u32])
                .ptr();
            index += 1;
            let base_score = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, choice))
                .into_ret()
                .i32();
            let procedure = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, choice));
            let weight = weights[procedure as usize];
            let score = e
                .call(
                    SCORE,
                    &args![base_score.wrapping_mul(weight), 0u32],
                )
                .u32();
            engine_core::typed_call!(crate::ai_queries::FAMILY, 0x0093_44a0, crate::ai_queries::queries::current_package(e, crate::word_as(actor)));
            let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, choice));
            if target != 0 {
                if target == e.mem.u32(base + PREV_TARGET_OBJECT) {
                    engine_core::typed_call!(crate::magic::FAMILY, 0x0041_fd00, crate::magic::fields::non_actor_magic_caster_set_current_spell(e, crate::word_as(choice), 0u32));
                    continue;
                }
                let mut flagged = false;
                let target_cell = engine_core::typed_call!(crate::ai_queries::FAMILY, 0x008d_6f30, crate::ai_queries::queries::word_at_40(e, crate::word_as(target)));
                if cell != 0
                    && target_cell != 0
                    && (engine_core::typed_call!(crate::game_update::FAMILY, 0x0042_5fd0, crate::game_update::frame::cell_is_interior(e, crate::word_as(cell)))
                        || engine_core::typed_call!(crate::game_update::FAMILY, 0x0042_5fd0, crate::game_update::frame::cell_is_interior(e, crate::word_as(target_cell))))
                {
                    flagged = true;
                    if cell != target_cell {
                        continue;
                    }
                }
                if !flagged {
                    let target_world = if target_cell != 0 {
                        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_ddd0, crate::cell_refs::cell_members::world_space(e, crate::word_as(target_cell)))
                    } else {
                        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5d70, crate::cell_refs::reference_streams::tes_object_refr_get_world_space(e, crate::word_as(target)))).u32()
                    };
                    if world != target_world {
                        continue;
                    }
                }
                let dialogue =
                    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, choice)) == 5;
                let limit = if dialogue { far_squared } else { near_squared };
                let limit = x87_quiet_bits(x87_quiet_bits(limit));
                let target_position = e.vcall(target, 0x1f4, &args![]).u32();
                let vector = engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(target_position), crate::word_as(difference), crate::word_as(position))).addr();
                let squared = engine_core::typed_call!(crate::pathing::FAMILY, 0x004a_7290, crate::pathing::point::length_squared(e, crate::word_as(vector)); registers vector).f64();


                if x87_load32(limit) < squared {
                    engine_core::typed_call!(crate::magic::FAMILY, 0x0041_fd00, crate::magic::fields::non_actor_magic_caster_set_current_spell(e, crate::word_as(choice), 0u32));
                    continue;
                }
                if !engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_8260, crate::cell_refs::object_refr_p2::tes_object_refr_has_free_marker(e, crate::word_as(target), crate::word_as(0u32)))
                {
                    engine_core::typed_call!(crate::magic::FAMILY, 0x0041_fd00, crate::magic::fields::non_actor_magic_caster_set_current_spell(e, crate::word_as(choice), 0u32));
                    continue;
                }
                if dialogue {
                    let refused = if typed_call!(
                        leaf::FAMILY,
                        0x008d_8520,
                        leaf::word_at_68(e, actor)
                    ) == 0
                    {
                        true
                    } else {
                        let object =
                            typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                        !e.vcall(object, 0x204, &args![actor, target]).bool()
                    };
                    if refused {
                        engine_core::typed_call!(crate::magic::FAMILY, 0x0041_fd00, crate::magic::fields::non_actor_magic_caster_set_current_spell(e, crate::word_as(choice), 0u32));
                        continue;
                    }
                    e.mem.set_u32(attack, 0);
                    let hostile = engine_core::typed_call!(super::FAMILY, 0x008b_06d0, super::actor_reactions::should_attack_actor(e, crate::word_as(actor), crate::word_as(target), false, crate::word_as(attack), false); words actor, target, 0u32, attack, 0u32)
                        || engine_core::typed_call!(super::FAMILY, 0x008b_06d0, super::actor_reactions::should_attack_actor(e, crate::word_as(target), crate::word_as(actor), false, crate::word_as(attack), false); words target, actor, 0u32, attack, 0u32);
                    if hostile {
                        engine_core::typed_call!(crate::magic::FAMILY, 0x0041_fd00, crate::magic::fields::non_actor_magic_caster_set_current_spell(e, crate::word_as(choice), 0u32));
                        continue;
                    }
                }
            }
            engine_core::typed_call!(crate::magic::FAMILY, 0x0041_fd00, crate::magic::fields::non_actor_magic_caster_set_current_spell(e, crate::word_as(choice), crate::word_as(score)));
            total = total.wrapping_add(score as i32);
        }
    });
    if total > 0 {
        let draw =
            engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_adb8, crate::crt::math::rand(e));
        let mut remaining = draw.wrapping_rem(total);
        let mut index = 0i32;
        while index < count {
            let choice: Ptr = e
                .call(0x009f_6190, &engine_core::args![targets, index as u32])
                .ptr();
            let score = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, choice))
                .into_ret()
                .i32();
            remaining = remaining.wrapping_sub(score);
            if remaining < 0 {
                break;
            }
            index += 1;
        }
        e.with_stack(CHOICE_SIZE, |e, chosen| {
            let choice: Ptr = e
                .call(0x009f_6190, &engine_core::args![targets, index as u32])
                .ptr();
            for word in 0..4 {
                let value = e.mem.u32(choice.addr() + 4 * word);
                e.mem.set_u32(chosen.addr() + 4 * word, value);
            }
            let procedure = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, chosen));
            e.mem.set_u32(base + PROCEDURE, procedure);
            let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, chosen));
            e.mem.set_u32(base + CURRENT_TARGET_OBJECT, target);
        });
        let marker = if e.mem.u32(base + CURRENT_TARGET_OBJECT) != 0 {
            let object = e.mem.u32(base + CURRENT_TARGET_OBJECT);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_82c0,
                crate::cell_refs::object_refr_p2::tes_object_refr_get_first_free_marker_index(
                    e,
                    crate::word_as(object),
                    crate::word_as(0u32)
                )
            )
        } else {
            -1
        };
        let marker = if marker < 0 {
            0
        } else {
            crate::word_as(marker)
        };
        e.mem.set_u8(base + CURRENT_TARGET_MARKER, marker);
        let value = engine_core::typed_call!(
            super::FAMILY,
            0x0087_f990,
            super::actor_core_values::base_byte_90(e, crate::word_as(actor))
        );
        let procedure = e.mem.u32(base + PROCEDURE);
        let duration = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0064_35c0,
            crate::forms::unplaced_a_009::calculate_spread_amount(
                e,
                crate::word_as(value),
                crate::word_as(procedure)
            )
        );
        e.mem.set_u32(base + PROCEDURE_DURATION, duration.to_bits());
        for i in 0..6 {
            let weight = e.mem.u8(base + PROCEDURE_WEIGHT + i);
            let weight = if u32::from(weight) < 0xff {
                weight + 1
            } else {
                weight
            };
            e.mem.set_u8(base + PROCEDURE_WEIGHT + i, weight);
        }
        let procedure = e.mem.u32(base + PROCEDURE);
        e.mem.set_u8(
            base.wrapping_add(procedure).wrapping_add(PROCEDURE_WEIGHT),
            1,
        );
        if e.mem.u32(base + CURRENT_TARGET_OBJECT) != 0 {
            let marker = u32::from(e.mem.u8(base + CURRENT_TARGET_MARKER));
            let object = e.mem.u32(base + CURRENT_TARGET_OBJECT);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8150,
                crate::cell_refs::reference_streams::tes_object_refr_set_marker_reserved(
                    e,
                    crate::word_as(object),
                    crate::word_as(marker),
                    crate::word_as(1u32)
                )
            ; words object, marker, 1u32);
        }
    } else {
        e.mem.set_u32(base + PROCEDURE, 0xffff_ffff);
        e.mem.set_f32(base + PROCEDURE_DURATION, 0.0);
        e.mem.set_u32(base + CURRENT_TARGET_OBJECT, 0);
        e.mem.set_u8(base + CURRENT_TARGET_MARKER, 0x7f);
    }
    let hour = engine_core::typed_call!(crate::save::FAMILY, 0x0086_7da0, crate::save::calendar::calendar_get_hour(e, crate::word_as(SANDBOX_CALENDAR)); registers SANDBOX_CALENDAR).f64();
    e.mem.set_u32(base + LAST_TIME_CHANGED, x87_store32(hour));
}

// Typed from 009f5070
pub fn scan_activity_reference(e: &mut Engine, reference: Ptr, functor: Ptr) -> bool {
    let reference = reference.addr();
    let data = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, functor));
    let actor = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, functor));
    if data == 0 {
        return false;
    }
    if actor == 0 || typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor)) == 0 {
        return false;
    }

    if reference == 0 {
        return false;
    }

    let jip = if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        e.site(0x009f_50c4, &[reference])
    } else {
        None
    };
    let skip = match jip {
        Some(skip) => skip & 0xff != 0,
        None => {
            typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, reference))
                || engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_77c0,
                    crate::game_update::changes::form_temporary(e, crate::word_as(reference))
                )
                || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, reference))
        }
    };
    if skip {
        return false;
    }
    if e.vcall(actor, 0x1a0, &args![0u32]).bool()
        && !engine_core::typed_call!(
            super::FAMILY,
            0x0088_59e0,
            super::actor_p2_speed::may_use_reference(
                e,
                crate::word_as(actor),
                crate::word_as(reference)
            )
        )
    {
        return false;
    }
    let package = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x0093_44a0,
        crate::ai_queries::queries::current_package(e, crate::word_as(actor))
    );
    if package == 0 {
        return false;
    }
    let package: Ptr = Ptr::new(package);
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_b500,
        crate::cell_refs::components::tesobjectrefr_test_in_order_2(e, crate::word_as(reference))
    ) {
        return false;
    }
    let base_form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    let kind = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(base_form)); registers base_form).u32();
    match kind.wrapping_sub(0x1d) {
        0x13 => {
            if engine_core::typed_call!(
                super::FAMILY,
                0x009f_54b0,
                super::operations::sandboxpackage_get_bool_3(e, crate::word_as(package))
            ) && may_use(e, reference, actor)
            {
                let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
                let collection = form + 0x30;
                engine_core::typed_call!(
                    super::FAMILY,
                    0x0092_b440,
                    super::methods::middlehighprocess_get_offset(e, crate::word_as(collection))
                );
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_9e80,
                    crate::forms::bgs_idle_collection::flags_bit_0(e, crate::word_as(collection))
                );
                if engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_9fb0,
                    crate::forms::bgs_idle_collection::any_idle_usable(
                        e,
                        crate::word_as(collection),
                        crate::word_as(actor),
                        crate::word_as(reference)
                    )
                ) {
                    add_choice(e, data, reference, 4);
                }
            }
        }

        0x0d | 0x0e => {
            if engine_core::typed_call!(
                super::FAMILY,
                0x0090_1c50,
                super::fields::package_bit_2_at_24_clear(e, crate::word_as(package))
            ) && e.vcall(reference, 0x100, &args![]).bool()
                && reference != e.global::<u32>(SANDBOX_PLAYER)
                && reference != actor
            {
                add_choice(e, data, reference, 5);
            }
        }

        0x0a => {
            let model = e.vcall(reference, 0x1d0, &args![]).u32();
            if model == 0 {
                return false;
            }
            let marker = engine_core::typed_call!(crate::scene::FAMILY, 0x00c5_4400, crate::scene::bsfurnituremarker::bs_furniture_marker_find(e,crate::word_as(model)); registers model).u32();
            if marker == 0 {
                return false;
            }
            if engine_core::typed_call!(crate::forms::FAMILY, 0x0050_9490, crate::forms::lifecycle::tesfurniture_query_forward(e, crate::word_as(marker)); registers marker).u32() == 0 {
                return false;
            }
            let furniture = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
            if engine_core::typed_call!(
                super::FAMILY,
                0x009f_4600,
                super::operations::sandboxpackage_get_bool(e, crate::word_as(package))
            ) && engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0050_9420,
                crate::forms::records::tes_furniture_can_sleep_on(e, crate::word_as(furniture))
            ) && may_use(e, reference, actor)
            {
                add_choice(e, data, reference, 1);
                e.mem.set_u8(data + BED, 1);
            } else if (engine_core::typed_call!(
                super::FAMILY,
                0x009f_4620,
                super::operations::sandboxpackage_get_bool_2(e, crate::word_as(package))
            ) && engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0050_93f0,
                crate::forms::records::tes_furniture_can_sit_on(e, crate::word_as(furniture))
            ) && may_use(e, reference, actor))
                || (engine_core::typed_call!(
                    super::FAMILY,
                    0x009f_4620,
                    super::operations::sandboxpackage_get_bool_2(e, crate::word_as(package))
                ) && !engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0050_93f0,
                    crate::forms::records::tes_furniture_can_sit_on(e, crate::word_as(furniture))
                ) && !engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0050_9420,
                    crate::forms::records::tes_furniture_can_sleep_on(e, crate::word_as(furniture))
                ) && may_use(e, reference, actor))
            {
                add_choice(e, data, reference, 0);
                e.mem.set_u8(data + CHAIR, 1);
            }
        }

        0x00 | 0x12
            if engine_core::typed_call!(
                super::FAMILY,
                0x009f_45e0,
                super::operations::sandboxpackage_get_offset(e, crate::word_as(package))
            ) && may_use(e, reference, actor) =>
        {
            add_choice(e, data, reference, 2);
            e.mem.set_u8(data + FOOD, 1);
        }
        _ => {}
    }
    false
}

// Typed from 009f54d0
pub fn sand_box_actor_package_data_scan_world(e: &mut Engine, this: Ptr, actor: Ptr) {
    let base = this.addr();
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(base + POTENTIAL_TARGETS), 1u8); words base + POTENTIAL_TARGETS, 1u32);
    e.mem.set_u8(base + BED, 0);
    e.mem.set_u8(base + CHAIR, 0);
    e.mem.set_u8(base + FOOD, 0);
    let package = e.with_stack(0x14, |e, locals| {
        let position = locals.addr();
        let functor = locals.addr() + 0xc;
        let (cell, radius, package) = search_centre(e, base, actor, position, false);
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x004b_0680,
            crate::animation::anim_note_receiver::construct_type(
                e,
                crate::word_as(functor),
                crate::word_as(actor),
                crate::word_as(this)
            )
        );
        let handler = e.global::<u32>(DATA_HANDLER);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_f280,
            crate::forms::components::tes_data_handler_enum_references_close_to_point(
                e,
                crate::word_as(handler),
                crate::word_as(cell),
                crate::word_as(position),
                crate::word_as(radius),
                crate::word_as(position),
                crate::word_as(radius),
                crate::word_as(SCAN_CALLBACK),
                crate::word_as(functor)
            )
        );
        package
    });
    let package: Ptr = Ptr::new(package);
    if engine_core::typed_call!(
        super::FAMILY,
        0x009f_45e0,
        super::operations::sandboxpackage_get_offset(e, crate::word_as(package))
    ) {
        let food = engine_core::typed_call!(
            super::FAMILY,
            0x0089_1d30,
            super::actor_p2_items::best_food_item(e, crate::word_as(actor))
        );
        if food != 0 && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, food)) != 0 {
            add_choice(e, base, 0, 2);
            e.mem.set_u8(base + FOOD, 1);
        }
    }
    if engine_core::typed_call!(
        super::FAMILY,
        0x009f_5690,
        super::operations::sandboxpackage_get_bool_4(e, crate::word_as(package))
    ) {
        add_choice(e, base, 0, 3);
    }
}

// Typed from 009f56b0
pub fn move_to_sandbox_location(e: &mut Engine, this: Ptr, actor: Ptr, distance: f32) -> bool {
    let base = this.addr();
    if actor.is_null() {
        return false;
    }
    let mut mover = 0u32;
    if e.vcall(actor.addr(), 0x100, &args![]).bool() {
        mover = actor.addr();
    }
    if e.mem.u32(base + LOCATION) == 0 {
        if mover != 0 {
            let package = engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x0093_44a0,
                crate::ai_queries::queries::current_package(e, crate::word_as(mover))
            );
            if package != 0 {
                let minus_one = x87_quiet_bits(e.mem.u32(SANDBOX_MINUS_ONE));
                return e
                    .vcall(package, 0x13c, &args![mover, 0u32, minus_one, 0u32])
                    .bool();
            }
        }
        return false;
    }
    let location = e.mem.u32(base + LOCATION);
    let location_world = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(location)
        )
    ))
    .u32();
    let location_cell = flagged_cell(e, location);
    let actor_world = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(actor)
        )
    ))
    .u32();
    let actor_cell = flagged_cell(e, actor.addr());
    let same = if actor_cell != 0 || location_cell != 0 {
        actor_cell == location_cell
    } else {
        actor_world == location_world
    };
    if !same {
        return false;
    }
    let zero: f64 = e.global(SANDBOX_ZERO);
    let mut distance = x87_quiet_bits(distance.to_bits());
    let mut fixed = false;
    let location = e.mem.u32(base + LOCATION);
    let position = e.vcall(location, 0x1f4, &args![]).u32();

    if x87_load32(distance) == zero {
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, location));
        let special_a = e.global::<u32>(SPECIAL_BASE_A);
        let special_b = e.global::<u32>(SPECIAL_BASE_B);
        if form == special_a
            || typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, location)) == special_b
        {
            distance = x87_quiet_bits(e.mem.u32(TWENTY));
        } else if e.vcall(location, 0x100, &args![]).bool() {
            if e.vcall(location, 0x214, &args![]).u32() == 9 {
                distance = x87_quiet_bits(e.mem.u32(NINETY));
                fixed = true;
            } else {
                let size = e
                    .call(REFERENCE_GET_MODEL_BOUND_SIZE, &args![location])
                    .f64();
                let twenty: f64 = e.global(TWENTY_DOUBLE);
                distance = x87_store32(x87_add(size, twenty));
            }
        } else {
            let mut extra = x87_quiet_bits(e.mem.u32(TWENTY));
            let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, location));
            let kind = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32();
            if matches!(kind.wrapping_sub(0x15), 0 | 6 | 11 | 12) {
                extra = 0;
            }
            let size = e
                .call(REFERENCE_GET_MODEL_BOUND_SIZE, &args![location])
                .f64();
            distance = x87_store32(x87_add(size, x87_m32(extra)));

            if x87_load32(distance) < zero {
                distance = 0;
            }
        }
    }
    if x87_load32(distance) == zero {
        let value = setting(e, SANDBOX_SETTING_INT, SETTING_DEFAULT_DISTANCE);
        distance = x87_store32(f64::from(e.mem.i32(value)));
    }
    let moved = e
        .vcall(
            actor.addr(),
            0x2cc,
            &args![position, x87_quiet_bits(distance), u32::from(!fixed), 1u32],
        )
        .bool();
    if !moved {
        return false;
    }

    if e.mem.u32(base + NEXT_TIME_TO_CHANGE_LOCATIONS) == 0xffff_ffff && start_change_time(e, base)
    {
        let procedure = e.mem.i32(base + PROCEDURE);
        if procedure > -1 && procedure < 6 {
            let value = engine_core::typed_call!(
                super::FAMILY,
                0x0087_f990,
                super::actor_core_values::base_byte_90(e, crate::word_as(mover))
            );
            let duration = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0064_35c0,
                crate::forms::unplaced_a_009::calculate_spread_amount(
                    e,
                    crate::word_as(value),
                    crate::word_as(procedure)
                )
            );
            e.mem.set_u32(base + PROCEDURE_DURATION, duration.to_bits());
        }
    }
    true
}

// Typed from 009f5a60
pub fn sand_box_actor_package_data_save_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    let base = this.addr();
    let fields: [(u32, u32); 14] = [
        (STATE, 4),
        (PROCEDURE, 4),
        (PROCEDURE_DURATION, 4),
        (LAST_TIME_CHANGED, 4),
        (TOTAL_TIME, 4),
        (NEXT_TIME_TO_CHANGE_LOCATIONS, 4),
        (PROCEDURE_DURATION, 4),
        (NEXT_TIME_TO_SCAN_WORLD, 4),
        (SHOULD_PICK_NEW_PROCEDURE, 1),
        (FOOD, 1),
        (CHAIR, 1),
        (BED, 1),
        (IDLE_MARKERS, 4),
        (CURRENT_TARGET_MARKER, 1),
    ];
    for (offset, size) in fields {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(base + offset),
                crate::word_as(size),
                0u32
            )
        );
    }
    let time = now(e);
    let since = time.wrapping_sub(e.mem.u32(base + PREV_TARGET_CHANGED_TIME_STAMP));
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), since);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(slot),
                4u32,
                0u32
            )
        );
    });
    let fields: [(u32, u32); 5] = [
        (ACTIVITY_START_DAY, 4),
        (ACTIVITY_START_HOUR, 4),
        (ACTIVITY_DURATION, 4),
        (ACTIVITY, 4),
        (PROCEDURE_WEIGHT, 6),
    ];
    for (offset, size) in fields {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(base + offset),
                crate::word_as(size),
                0u32
            )
        );
    }
    for offset in [LOCATION, CURRENT_TARGET_OBJECT, PREV_TARGET_OBJECT] {
        let form = e.mem.u32(base + offset);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5df0,
            crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(form), 0u32)
        );
    }
    let targets = base.wrapping_add(POTENTIAL_TARGETS);
    let count = if targets != 0 {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, targets))
    } else {
        0
    };
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5f60,
        crate::save::savegame_buffer::save_variable_sized_value(
            e,
            crate::word_as(buffer),
            crate::word_as(count)
        )
    );
    let mut index = 0u32;
    while index < count {
        let choice: Ptr = e
            .call(
                0x009f_6190,
                &engine_core::args![Ptr::<()>::new(targets), index],
            )
            .ptr();
        {
            let parameters = args![choice, buffer];
            e.inline_helper().call(0x009f_3850, &parameters);
        };
        index += 1;
    }
}

// Typed from 009f5ca0
pub fn sand_box_actor_package_data_load_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    let base = this.addr();
    let fields: [(u32, u32); 14] = [
        (STATE, 4),
        (PROCEDURE, 4),
        (PROCEDURE_DURATION, 4),
        (LAST_TIME_CHANGED, 4),
        (TOTAL_TIME, 4),
        (NEXT_TIME_TO_CHANGE_LOCATIONS, 4),
        (PROCEDURE_DURATION, 4),
        (NEXT_TIME_TO_SCAN_WORLD, 4),
        (SHOULD_PICK_NEW_PROCEDURE, 1),
        (FOOD, 1),
        (CHAIR, 1),
        (BED, 1),
        (IDLE_MARKERS, 4),
        (CURRENT_TARGET_MARKER, 1),
    ];
    for (offset, size) in fields {
        engine_core::typed_call!(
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
    let since = e.with_stack(4, |e, slot| {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(slot),
                4u32
            )
        );
        e.mem.u32(slot.addr())
    });
    let time = now(e);
    e.mem.set_u32(
        base + PREV_TARGET_CHANGED_TIME_STAMP,
        time.wrapping_sub(since),
    );
    let fields: [(u32, u32); 5] = [
        (ACTIVITY_START_DAY, 4),
        (ACTIVITY_START_HOUR, 4),
        (ACTIVITY_DURATION, 4),
        (ACTIVITY, 4),
        (PROCEDURE_WEIGHT, 6),
    ];
    for (offset, size) in fields {
        engine_core::typed_call!(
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
    for offset in [LOCATION, CURRENT_TARGET_OBJECT, PREV_TARGET_OBJECT] {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_48e0,
            crate::save::load_game_buffer::load_form_id_into(
                e,
                crate::word_as(buffer),
                crate::word_as(base + offset)
            )
        );
    }
    let count = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4a60,
        crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
    );
    let targets: Ptr = Ptr::new(base + POTENTIAL_TARGETS);
    {
        let parameters = args![targets, count, 1];
        e.inline_helper().call(0x009f_6200, &parameters);
    };
    let mut index = 0u32;
    while index < count {
        let choice: Ptr = e
            .call(0x009f_6190, &engine_core::args![targets, index])
            .ptr();
        {
            let parameters = args![choice, buffer];
            e.inline_helper().call(0x009f_38b0, &parameters);
        };
        index = index.wrapping_add(1);
    }
}

// Typed from 009f5ea0
pub fn sand_box_actor_package_data_init_load_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    let base = this.addr();
    let id = e.mem.u32(base + LOCATION);
    let location = resolve_reference(e, id);
    e.mem.set_u32(base + LOCATION, location);
    let id = e.mem.u32(base + CURRENT_TARGET_OBJECT);
    let current = resolve_reference(e, id);
    e.mem.set_u32(base + CURRENT_TARGET_OBJECT, current);
    if e.mem.u32(base + CURRENT_TARGET_OBJECT) != 0 {
        let target = e.mem.u32(base + CURRENT_TARGET_OBJECT);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_4db0, crate::cell_refs::refr_lifecycle::set_targeted(e, crate::word_as(target), 1u8); words target, 1u32);
    }
    let id = e.mem.u32(base + PREV_TARGET_OBJECT);
    let previous = resolve_reference(e, id);
    e.mem.set_u32(base + PREV_TARGET_OBJECT, previous);
    if e.mem.u32(base + PREV_TARGET_OBJECT) != 0 {
        let target = e.mem.u32(base + PREV_TARGET_OBJECT);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_4db0, crate::cell_refs::refr_lifecycle::set_targeted(e, crate::word_as(target), 1u8); words target, 1u32);
    }
    let targets: Ptr = Ptr::new(base + POTENTIAL_TARGETS);
    let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, targets));
    let mut index = 0u32;
    while index < count {
        let choice: Ptr = e
            .call(0x009f_6190, &engine_core::args![targets, index])
            .ptr();
        engine_core::typed_call!(
            super::FAMILY,
            0x009a_4f40,
            super::combat_threat_map::threat_resolve_form(
                e,
                crate::word_as(choice),
                crate::word_as(buffer)
            )
        );
        index = index.wrapping_add(1);
    }
    let mut count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, targets)) as i32;
    let mut index: i32 = 0;
    let mut dropped = false;
    while index < count {
        let choice: Ptr = e
            .call(0x009f_6190, &engine_core::args![targets, index as u32])
            .ptr();
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, choice)) == 0 {
            let procedure = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, choice));
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0092_a980,
                crate::ai::combat_behavior::middlehighprocess_get_first(
                    e,
                    crate::word_as(procedure)
                )
            ))
            .u8()
                != 0
            {
                engine_core::typed_call!(
                    super::FAMILY,
                    0x009f_63a0,
                    super::methods::sandboxpackage_update_move_count(
                        e,
                        crate::word_as(targets),
                        index as u32,
                        1u32
                    )
                );
                count = count.wrapping_sub(1);
                dropped = true;
                continue;
            }
        }
        index = index.wrapping_add(1);
    }
    if e.mem.u32(base + CURRENT_TARGET_OBJECT) != 0 {
        let target = e.mem.u32(base + CURRENT_TARGET_OBJECT);
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8260,
            crate::cell_refs::object_refr_p2::tes_object_refr_has_free_marker(
                e,
                crate::word_as(target),
                crate::word_as(0u32)
            )
        ))
        .u8()
            != 0
        {
            let marker = u32::from(e.mem.u8(base + CURRENT_TARGET_MARKER));
            let target = e.mem.u32(base + CURRENT_TARGET_OBJECT);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8150,
                crate::cell_refs::reference_streams::tes_object_refr_set_marker_reserved(
                    e,
                    crate::word_as(target),
                    crate::word_as(marker),
                    crate::word_as(1u32)
                )
            ; words target, marker, 1u32);
        } else {
            dropped = true;
        }
    }
    if dropped || e.mem.u32(base + CURRENT_TARGET_OBJECT) == 0 {
        e.mem.set_u32(base + PROCEDURE, 0xffff_ffff);
        e.mem.set_u32(base + PROCEDURE_DURATION, x87_store32(0.0));
        e.mem.set_u32(base + CURRENT_TARGET_OBJECT, 0);
        e.mem.set_u8(base + CURRENT_TARGET_MARKER, 0x7f);
        e.mem.set_u8(base + SHOULD_PICK_NEW_PROCEDURE, 1);
        e.mem.set_u32(base + NEXT_TIME_TO_SCAN_WORLD, 0);
    }
    if e.mem.u32(base + LOCATION) == 0 || e.mem.u32(base + NEXT_TIME_TO_CHANGE_LOCATIONS) != 0 {
        return;
    }
    e.mem
        .set_u32(base + NEXT_TIME_TO_CHANGE_LOCATIONS, 0xffff_ffff);
    let location = e.mem.u32(base + LOCATION);
    let list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(location)
        )
    );
    if engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_e410,
        crate::extra_data::links::linked_ref(e, crate::word_as(list))
    ) == 0
    {
        return;
    }
    e.mem.set_u32(base + NEXT_TIME_TO_CHANGE_LOCATIONS, 0);
    let location = e.mem.u32(base + LOCATION);
    let list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(location)
        )
    );
    let extra = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_fe90,
        crate::extra_data::rooms::patrol_ref_data(e, crate::word_as(list))
    );
    if extra == 0 {
        return;
    }
    let start = now(e);
    let seconds = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_7f50,
        crate::pathing::search::first_float(e, crate::word_as(extra))
    );
    let thousand: f64 = e.global(THOUSAND);
    let milliseconds = timer_milliseconds(seconds, thousand);
    e.mem.set_u32(
        base + NEXT_TIME_TO_CHANGE_LOCATIONS,
        start.wrapping_add(milliseconds),
    );
}

// Typed from 009f61b0
pub fn construct_choice_array(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(
        super::FAMILY,
        0x009f_65f0,
        super::components::sandboxpackage_update_choice_array_construct_items(
            e,
            crate::word_as(this),
            0u32,
            0u32
        )
    );
    this
}

// Typed from 009f6340
pub fn add_array_choice(e: &mut Engine, this: Ptr, item: Ptr) -> u32 {
    let base = this.addr();
    let index = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006f_31f0,
        crate::pathing::search::array_push(e, crate::word_as(this))
    );
    let slot = (index << 4).wrapping_add(e.mem.u32(base + ARRAY_BUFFER));
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009f_6460,
        crate::ai::combat_groups::construct_5(
            e,
            crate::word_as(this),
            crate::word_as(slot),
            crate::word_as(1u32)
        )
    );
    let slot = e.mem.u32(base + ARRAY_BUFFER).wrapping_add(index << 4);
    for word in 0..4 {
        let value = e.mem.u32(item.addr() + 4 * word);
        e.mem.set_u32(slot + 4 * word, value);
    }
    index
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x008c_84c0,
            detection_task_data_handle_mob_message(Ptr<DetectionTaskData>, Ptr)
        ),
        entry!(
            0x008c_8be0,
            package_update_task_data_handle_mob_message(Ptr<PackageUpdateTaskData>, Ptr)
        ),
        entry!(
            0x008c_9220,
            movement_task_data_handle_mob_message(Ptr<MovementTaskData>, Ptr)
        ),
        entry!(0x008c_9330, ai_task_manager_constructor(Ptr) -> Ptr),
        entry!(0x008c_94e0, ai_task_manager_process(Ptr)),
        entry!(0x008c_9c70, ai_task_thread_thread_proc(Ptr) -> u32),
        entry!(0x008c_a070, ai_task_manager_process_parallel(Ptr)),
        entry!(0x008c_a300, ai_task_manager_clear_parallel_flag(Ptr)),
        entry!(0x008c_a5a0, common_ll_message_queue_try_push(Ptr, Ptr) -> bool),
        entry!(0x008c_a830, message_pool_link_nodes(Ptr, u32, Ptr)),
        entry!(
            0x0097_fd80,
            scale_attack_movement(Ptr, u32, Ptr<NiPoint3>) -> bool
        ),
        entry!(0x0097_feb0, attack_hit_time(Ptr, u32) -> f32),
        entry!(
            0x0098_0090,
            forward_attack_distance(Ptr<CombatController>, u32) -> f32
        ),
        entry!(
            0x0098_1570,
            combat_controller_set_move_mode(Ptr<CombatController>, u32)
        ),
        entry!(
            0x0098_16d0,
            combat_controller_set_look_at_target(Ptr<CombatController>, u8, Ptr<NiPoint3>, u8)
        ),
        entry!(0x0098_a580, update_group_search(Ptr<CombatGroup>)),
        entry!(0x0098_add0, begin_group_search(Ptr<CombatGroup>)),
        entry!(
            0x0098_afb0,
            combat_group_update_search_area(Ptr<CombatGroup>) -> bool
        ),
        entry!(0x0098_b100, search_location_center(Ptr<CombatGroup>)),
        entry!(
            0x0098_bc00,
            combat_group_find_search_location(Ptr<CombatGroup>, Ptr, u8, Ptr) -> Ptr
        ),
        entry!(
            0x0098_c3d0,
            combat_group_find_search_door(Ptr<CombatGroup>, Ptr, f32, u8) -> Ptr
        ),
        entry!(
            0x0098_cd50,
            nearest_other_member(Ptr<CombatGroup>, Ptr, Ptr, f32) -> Ptr
        ),
        entry!(0x0098_d030, drop_invalid_targets(Ptr<CombatGroup>)),
        entry!(0x0098_d1a0, run_group_strategy(Ptr<CombatGroup>)),
        entry!(0x0098_d2c0, cluster_group_members(Ptr<CombatGroup>)),
        entry!(0x0098_dc40, refresh_cluster_centers(Ptr<CombatGroup>)),
        entry!(0x0098_de90, combat_group_save_game(Ptr<CombatGroup>, Ptr)),
        entry!(0x0099_50c0, combat_planner_get_node_connections(Ptr, Ptr, Ptr) -> bool),
        entry!(0x0099_5aa0, display_planner_state(Ptr)),
        entry!(0x0099_5dd0, collect_child_nodes(Ptr, u32, Ptr)),
        entry!(0x0099_5e30, count_descendants(Ptr, u32) -> u32),
        entry!(0x0099_5ef0, display_search_tree(Ptr, u32, Ptr)),
        entry!(0x0099_6320, node_map_first_entry(Ptr) -> u32),
        entry!(0x0099_6420, build_action_plan(Ptr, Ptr, Ptr, bool) -> bool),
        entry!(0x0099_6840, clear_plan_hash(Ptr, u32) -> u32),
        entry!(0x0099_6860, search_for_goal(Ptr) -> u32),
        entry!(0x0099_6ae0, unpack_node_chain(Ptr, u32, Ptr, Ptr) -> bool),
        entry!(
            0x0099_ebe0,
            combat_state_find_best_flee_location(
                Ptr<CombatState>,
                u32,
                Ptr<CombatLocation>,
                u32,
            ) -> bool
        ),
        entry!(
            0x0099_f480,
            combat_state_find_los_location(Ptr<CombatState>, Ptr<CombatLocation>, u32) -> bool
        ),
        entry!(
            0x0099_f6d0,
            record_better_equipment(Ptr<CombatState>) -> bool
        ),
        entry!(
            0x009a_0910,
            set_location_target(Ptr<CombatState>, u32, u8, f32, f32)
        ),
        entry!(
            0x009a_0b30,
            target_location_distances(Ptr<CombatState>) -> f32
        ),
        entry!(
            0x009a_1060,
            combat_state_update_threat_ratio(Ptr<CombatState>)
        ),
        entry!(
            0x009a_1400,
            queue_path_checks(Ptr<CombatState>, u32) -> bool
        ),
        entry!(0x009e_b620, initialize_crime(Ptr) -> u32),
        entry!(0x009e_b660, crime_destructor(Ptr<Crime>)),
        entry!(
            0x009e_b8a0,
            crime_should_crime_be_removed(Ptr<Crime>) -> bool
        ),
        entry!(0x009e_b9a0, crime_knows_actor(Ptr<Crime>, u32) -> bool),
        entry!(0x009e_ba00, forget_crime_actor(Ptr<Crime>, u32)),
        entry!(0x009e_ba30, crime_clear_actor_know_list(Ptr<Crime>)),
        entry!(0x009e_bae0, ensure_enemy_faction_list(Ptr<Crime>, u32)),
        entry!(0x009e_bb80, crime_save_size(Ptr<Crime>) -> u16),
        entry!(0x009e_bca0, save_crime(Ptr<Crime>)),
        entry!(0x009e_bfe0, crime_save_game(Ptr<Crime>, u32)),
        entry!(0x009e_c1a0, crime_load_game(Ptr<Crime>, u32)),
        entry!(0x009e_c400, resolve_crime_references(Ptr<Crime>, u32)),
        entry!(0x009e_c670, create_alarm_package(Ptr, u32) -> Ptr),
        entry!(0x009e_c810, alarm_package_is_crime_in_list(Ptr, u32) -> bool),
        entry!(0x009e_c830, append_alarm_crime(Ptr, u32)),
        entry!(0x009e_c850, alarm_package_remove_crime(Ptr, u32, u32)),
        entry!(0x009e_c890, alarm_save_size(Ptr) -> u16),
        entry!(0x009e_c990, save_alarm_package(Ptr)),
        entry!(0x009e_cbe0, alarm_package_load_game(Ptr)),
        entry!(0x009f_0e00, flee_package_flee_package(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x009f_1210, flee_package_get_closest_avoided_ref(Ptr, u32) -> u32),
        entry!(0x009f_1440, add_avoidance_sphere(Ptr) -> u32),
        entry!(0x009f_1830, prune_avoidance_spheres(Ptr, u32)),
        entry!(0x009f_19f0, avoidance_save_size(Ptr) -> u16),
        entry!(0x009f_1b70, save_avoidance(Ptr)),
        entry!(0x009f_1e80, flee_package_load_game(Ptr)),
        entry!(0x009f_2220, resolve_avoidance(Ptr)),
        entry!(0x009f_2380, flee_package_save_game(Ptr, Ptr)),
        entry!(0x009f_3af0, resolve_sandbox_location(Ptr, Ptr, Ptr)),
        entry!(0x009f_3c90, activity_has_ended(Ptr, Ptr) -> bool),
        entry!(0x009f_3d50, is_inside_activity(Ptr) -> bool),
        entry!(0x009f_3e80, select_next_activity(Ptr)),
        entry!(0x009f_43c0, sand_box_actor_package_data_should_pick_new_procedure(Ptr, Ptr) -> bool),
        entry!(0x009f_4700, choose_scored_procedure(Ptr, Ptr, Ptr)),
        entry!(0x009f_5070, scan_activity_reference(Ptr, Ptr) -> bool),
        entry!(
            0x009f_54d0,
            sand_box_actor_package_data_scan_world(Ptr, Ptr)
        ),
        entry!(0x009f_56b0, move_to_sandbox_location(Ptr, Ptr, f32) -> bool),
        entry!(0x009f_5a60, sand_box_actor_package_data_save_game(Ptr, Ptr)),
        entry!(0x009f_5ca0, sand_box_actor_package_data_load_game(Ptr, Ptr)),
        entry!(
            0x009f_5ea0,
            sand_box_actor_package_data_init_load_game(Ptr, Ptr)
        ),
        entry!(0x009f_61b0, construct_choice_array(Ptr) -> Ptr),
        entry!(0x009f_6340, add_array_choice(Ptr, Ptr) -> u32),
    ]
}
