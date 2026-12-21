use engine_core::prelude::*;
use engine_core::types::{BSSimpleArray, NiPoint3};
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `CombatTimer` (Xbox PDB, `LowProcess::fCombatDelayTimer`): the time
    /// the timer was started and its delay.
    pub struct CombatTimer: 0x8 {
        /// The game time at the start.
        0x00 fStartTime: f32,
        /// The delay.
        0x04 fDelay: f32,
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
}

layout! {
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
}

layout! {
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
}

layout! {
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

/// `FLT_MAX` (`float`); `-FLT_MAX` is built from it with `FCHS`.
const MAX_FLOAT: u32 = 0x0108_df70;
/// `-1.0` (`float`).
const MINUS_ONE: u32 = 0x0101_2054;
/// `2.0` (`float`).
const TWO: u32 = 0x0101_62c0;
/// `0.25` (`float`).
const QUARTER: u32 = 0x0101_622c;
/// `0.5` (`float`).
const HALF: u32 = 0x0101_6248;
/// `0.1` (`float`).
const TENTH: u32 = 0x0101_e2bc;
/// `5.0` (`float`).
const FIVE: u32 = 0x0101_712c;
/// `0.0` (`double`).
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// `256.0` (`double`).
const TWO_HUNDRED_FIFTY_SIX_DOUBLE: u32 = 0x0102_31d8;
/// `100.0` (`double`).
const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
/// `10.0` (`double`).
const TEN_DOUBLE: u32 = 0x0102_0758;
/// `65536.0` (`double`).
const SIXTY_FIVE_THOUSAND_DOUBLE: u32 = 0x0108_e058;
/// Three floats at `011f426c` (zero in the exe's data) that the code copies
/// as a default point.
const ZERO_POINT: u32 = 0x011f_426c;
/// The pointer at `011f1958` that `00992720` and `009a5670`'s getter are
/// called on (the combat manager in other units).
const COMBAT_MANAGER: u32 = 0x011f_1958;
/// The pointer at `011f1708` that `CombatDialogueManager::StartDialogue`
/// (`00983970`) is called on.
const COMBAT_DIALOGUE_MANAGER: u32 = 0x011f_1708;
/// The pointer at `011dea3c` (the player character in other units).
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
/// A byte switch at `011f1ae4` that turns the location-target search of
/// `00997cf0` on.
const LOCATION_TARGET_SEARCH_011F1AE4: u32 = 0x011f_1ae4;
/// A byte switch at `011a4d34` (1 in the exe's data) choosing between the
/// two location-target searches of `00997cf0`.
const LOCATION_TARGET_MODE_011A4D34: u32 = 0x011a_4d34;
/// Three floats at `011a5308`, `011a530c`, `011a5310` (1024, 768, 384 in the
/// exe's data) that `00997cf0` passes to the location-target search.
const LOCATION_TARGET_MAX_DISTANCE: u32 = 0x011a_5308;
const LOCATION_TARGET_SECOND_DISTANCE: u32 = 0x011a_530c;
const LOCATION_TARGET_FIRST_DISTANCE: u32 = 0x011a_5310;
/// The 8-byte entries per combat location type that `0099ac20` reads: a byte
/// at +0, a byte at +1 and a float at +4.
const LOCATION_TYPE_TABLE: u32 = 0x011a_5650;

/// `Setting` value address (`00403e20`): +4 of the setting, or a zeroed
/// scratch float for a null setting.
const SETTING_VALUE: u32 = 0x0040_3e20;
/// The game time in ST0 (`00435dd0`).
const GAME_TIME: u32 = 0x0043_5dd0;
/// Stores its float argument into a `CombatTimeStamp` (`00435de0`).
const TIME_STAMP_SET: u32 = 0x0043_5de0;
/// The time since a `CombatTimeStamp`, in ST0 (`00435e00`).
const TIME_STAMP_ELAPSED: u32 = 0x0043_5e00;
/// `CombatTimer`: start with a delay (`008d7f40`).
const TIMER_START: u32 = 0x008d_7f40;
/// `CombatTimer`: the delay has passed (`008d7f80`).
const TIMER_EXPIRED: u32 = 0x008d_7f80;
/// `CombatTimer`: the delay is not zero (`0097fa50`).
const TIMER_RUNNING: u32 = 0x0097_fa50;
/// `CombatTimer`: clears the delay (`00910b10`).
const TIMER_STOP: u32 = 0x0091_0b10;
/// `CombatController` +0xbc (`0097ae90`).
const CONTROLLER_ATTACKER: u32 = 0x0097_ae90;
/// `CombatController` +0xc0 (`004030b0`).
const CONTROLLER_TARGET: u32 = 0x0040_30b0;
/// `CombatController` +0x80 (`004fb070`).
const CONTROLLER_GROUP: u32 = 0x004f_b070;
/// `RandomFloat` (Xbox PDB, `00476b70`): cdecl, two floats.
const RANDOM_FLOAT: u32 = 0x0047_6b70;
/// `TESObjectREFR::GetWorldLocation` (Xbox PDB, `00575650`).
const GET_WORLD_LOCATION: u32 = 0x0057_5650;
/// `TESObjectREFR::GetSpace` (Xbox PDB, `00575ca0`).
const GET_SPACE: u32 = 0x0057_5ca0;
/// `memset`-shaped cdecl helper (`00403d30`): address, byte, size.
const FILL_BYTES: u32 = 0x0040_3d30;
/// `CombatState::ClearCoverLocation` (Xbox PDB, `009a03d0`).
const CLEAR_COVER_LOCATION: u32 = 0x009a_03d0;

/// `-FLT_MAX` as the exe builds it (`FLD FLT_MAX`, `FCHS`), as bits.
fn negative_max_bits(e: &Engine) -> u32 {
    x87_quiet_bits(e.global::<u32>(MAX_FLOAT)) ^ 0x8000_0000
}

/// A float constant pushed through `FLD`/`FSTP`, as bits.
fn constant_bits(e: &Engine, addr: u32) -> u32 {
    x87_quiet_bits(e.global::<u32>(addr))
}

/// The address of a `Setting`'s value (`00403e20`).
fn setting_value_address(e: &mut Engine, setting: u32) -> u32 {
    typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    )
    .into_ret()
    .u32()
}

/// A `Setting`'s value loaded with `FLD` and pushed with `FSTP`, as bits.
fn setting_bits(e: &mut Engine, setting: u32) -> u32 {
    let value = setting_value_address(e, setting);
    x87_quiet_bits(e.mem.u32(value))
}

/// A `Setting`'s value as `FLD` loads it for a comparison.
fn setting_value(e: &mut Engine, setting: u32) -> f32 {
    let value = setting_value_address(e, setting);
    e.mem.f32(value)
}

/// The word a `CombatTimeStamp` local holds after `00435de0` stored `bits`
/// into it (the code then copies the local into the member).
fn time_stamp_word(e: &mut Engine, bits: u32) -> u32 {
    e.with_stack(4, |e, stamp| {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5de0,
            crate::cell_refs::methods::extradataobjects_construct(
                e,
                crate::word_as(stamp),
                crate::word_as(bits)
            )
        );
        e.mem.u32(stamp.addr())
    })
}

/// The game time (`00435dd0`) as the `FSTP` to the stack rounds it, as bits.
fn game_time_bits(e: &mut Engine) -> u32 {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_5dd0,
        crate::cell_refs::fields::extradataobjects_read_hit_clock(e)
    )
    .into_ret()
    .f32()
    .to_bits()
}

fn state_controller(e: &Engine, this: Ptr<CombatState>) -> u32 {
    e.get(this, CombatState::pCombatController)
}

fn attacker(e: &mut Engine, this: Ptr<CombatState>) -> u32 {
    let controller = state_controller(e, this);
    typed_call!(
        crate::ai::FAMILY,
        0x0097_ae90,
        crate::ai::fields::combatactions_read_u32_at_bc(e, crate::word_as(controller))
    )
    .into_ret()
    .u32()
}

fn target(e: &mut Engine, this: Ptr<CombatState>) -> u32 {
    let controller = state_controller(e, this);
    typed_call!(
        crate::magic::FAMILY,
        0x0040_30b0,
        crate::magic::alchemy_item::addiction_item(e, crate::word_as(controller))
    )
    .into_ret()
    .u32()
}

fn timer_start(e: &mut Engine, timer: u32, delay_bits: u32) {
    typed_call!(
        crate::ai::FAMILY,
        0x008d_7f40,
        crate::ai::methods::highprocess_update_clock(
            e,
            crate::word_as(timer),
            crate::word_as(delay_bits)
        )
    );
}

fn timer_expired(e: &mut Engine, timer: u32) -> bool {
    typed_call!(
        crate::ai::FAMILY,
        0x008d_7f80,
        crate::ai::process_actions::highprocess_test_clock(e, crate::word_as(timer))
    )
    .into_ret()
    .bool()
}

fn timer_running(e: &mut Engine, timer: u32) -> bool {
    typed_call!(
        crate::ai::FAMILY,
        0x0097_fa50,
        crate::ai::process_actions::combatcontroller_get_step(e, crate::word_as(timer))
    )
    .into_ret()
    .bool()
}

fn timer_stop(e: &mut Engine, timer: u32) {
    typed_call!(
        crate::forms::FAMILY,
        0x0091_0b10,
        crate::forms::entry_conditions::tes_weight_form_initialize_data_component(
            e,
            crate::word_as(timer)
        )
    );
}

/// `RandomFloat(low, high)` (`00476b70`) as the `FSTP` to the stack rounds
/// it, as bits.
fn random_float_bits(e: &mut Engine, low_bits: u32, high_bits: u32) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x0047_6b70,
        crate::forms::operations::random_float(
            e,
            crate::word_as(low_bits),
            crate::word_as(high_bits)
        )
    )
    .into_ret()
    .f32()
    .to_bits()
}

/// Copies `count` words from `from` to `to`.
fn copy_words(e: &mut Engine, to: u32, from: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}

/// The address of member `off` of the state.
fn member(this: Ptr<CombatState>, off: u32) -> u32 {
    this.addr().wrapping_add(off)
}

// Typed from 00997cf0
/// The full per-frame update of the target information:
/// - whether the target is in another space (and dropping line of sight
///   when it leaves, `0097f200`);
/// - without a target: detection level -1, no 360-degree line of sight, the
///   detection and line-of-sight stamps `-FLT_MAX`, the flush state -1;
///   with one, a detection update through the group (`009887b0`) when the
///   controller asks for it or the target changed, the last-seen location
///   and stamp while the target is in 360-degree view, the flush state;
/// - the combat items (`0099a530`), the dynamic-cover timer, the location
///   target (searched through the group when the switch at `011f1ae4` is
///   on, then kept up to date: its reference's location, whether the
///   attacker is near it, and what that means for each target type), the
///   threat score (`009a5670`), the firing stamp, the out-of-range weapon
///   check, the inventory update (`009993c0`), the confidence (`009a0c50`)
///   and the flee door, and finally remembers the target.
pub fn fn_00997cf0(e: &mut Engine, this: Ptr<CombatState>) {
    let attacker = attacker(e, this);
    let target = target(e, this);
    let attacker_space = typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5ca0,
        crate::cell_refs::components::tes_object_refr_get_space(e, crate::word_as(attacker))
    )
    .into_ret()
    .u32();

    if target != 0
        && attacker_space
            != typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5ca0,
                crate::cell_refs::components::tes_object_refr_get_space(e, crate::word_as(target))
            )
            .into_ret()
            .u32()
    {
        if e.get(this, CombatState::bTargetSpaceDifferent) == 0 {
            if e.get(this, CombatState::bTargetLineOfSight) != 0 {
                let controller = state_controller(e, this);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0097_f200,
                    crate::ai::operations::call_member_offset(e, crate::word_as(controller))
                );
            }
            e.set(this, CombatState::bTargetSpaceDifferent, 1);
        }
    } else {
        e.set(this, CombatState::bTargetSpaceDifferent, 0);
    }

    if target == 0 {
        e.set(this, CombatState::iTargetDetectionLevel, -1);
        e.set(this, CombatState::bTarget360LineOfSight, 0);
        let bits = negative_max_bits(e);
        let stamp = time_stamp_word(e, bits);
        e.set(this, CombatState::fLastTargetDetectedTimeStamp, stamp);
        let bits = negative_max_bits(e);
        let stamp = time_stamp_word(e, bits);
        e.set(this, CombatState::fLastTarget360LineOfSightTimeStamp, stamp);
        e.set(this, CombatState::cTargetFlushed, -1);
    } else {
        let controller = state_controller(e, this);
        let updated = typed_call!(
            crate::ai::FAMILY,
            0x0099_8a10,
            crate::ai::fields::combatstate_read_u8_at_c5(e, crate::word_as(controller))
        )
        .into_ret()
        .u8()
            != 0;
        if updated || e.get(this, CombatState::pLastTarget) != target {
            e.with_stack(4, |e, level| {
                e.mem.set_u32(level.addr(), 0xffff_ff9c);
                let controller = state_controller(e, this);
                let group = typed_call!(
                    crate::forms::FAMILY,
                    0x004f_b070,
                    crate::forms::bgs_explosion::word_at_80(e, crate::word_as(controller))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::ai::FAMILY,
                    0x0098_87b0,
                    crate::ai::run_00988750::fn_009887b0(
                        e,
                        crate::word_as(group),
                        crate::word_as(attacker),
                        crate::word_as(target),
                        crate::word_as(level),
                        crate::word_as(member(this, 0x94)),
                        crate::word_as(member(this, 0x70)),
                        crate::word_as(member(this, 0x71))
                    )
                );
                let detection = e.mem.i32(level.addr());
                e.set(this, CombatState::iTargetDetectionLevel, detection);
            });
            let controller = state_controller(e, this);
            typed_call!(
                crate::ai::FAMILY,
                0x008f_6630,
                crate::ai::fields::highprocess_write_u8_at_c5(
                    e,
                    crate::word_as(controller),
                    crate::word_as(0u32)
                )
            );
        }
        if e.get(this, CombatState::bTarget360LineOfSight) != 0 {
            let now = game_time_bits(e);
            let stamp = time_stamp_word(e, now);
            e.set(this, CombatState::fLastTarget360LineOfSightTimeStamp, stamp);
            let location = e.vcall(target, 0x1f4, &args![]).u32();
            copy_words(e, member(this, 0x84), location, 3);
            let controller = state_controller(e, this);
            let item = typed_call!(
                crate::scene::FAMILY,
                0x004f_9bf0,
                crate::scene::helpers::word_at_ac(e, crate::word_as(controller))
            )
            .into_ret()
            .u32();
            if item == 0
                || typed_call!(
                    crate::scene::FAMILY,
                    0x0082_5c00,
                    crate::scene::frame::word_at_14(e, crate::word_as(item))
                )
                .into_ret()
                .u32()
                    != 0xd
            {
                e.set(this, CombatState::cTargetFlushed, -1);
                e.set(this, CombatState::bGrenadeThrowHighArc, 0);
            }
        }
        if e.get(this, CombatState::bTarget360LineOfSight) != 0
            && e.get(this, CombatState::bTargetBlocked) == 0
        {
            let controller = state_controller(e, this);
            if typed_call!(
                crate::ai::FAMILY,
                0x0098_1940,
                crate::ai::operations::combat_plan_contains_action(
                    e,
                    crate::word_as(controller),
                    crate::word_as(0x18u32)
                )
            )
            .into_ret()
            .bool()
            {
                let controller = state_controller(e, this);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0097_f200,
                    crate::ai::operations::call_member_offset(e, crate::word_as(controller))
                );
            }
        }
        if !e.inline_helper().call(0x0099_8980, &args![this]).bool()
            && e.get(this, CombatState::cTargetFlushed) == -1
        {
            e.set(this, CombatState::cTargetFlushed, 0);
        }
    }

    e.inline_helper().call(0x0099_a530, &args![this]);

    let dynamic_cover_timer = member(this, 0x1fc);
    if timer_running(e, dynamic_cover_timer) {
        if timer_expired(e, dynamic_cover_timer) {
            typed_call!(
                crate::ai::FAMILY,
                0x009a_03d0,
                crate::ai::combat_decisions::combat_state_clear_cover_location(
                    e,
                    crate::word_as(this),
                    crate::word_as(0u32)
                )
            );
            timer_stop(e, dynamic_cover_timer);
        }
    } else {
        let cover = e.get(this, CombatState::pCoverLocation);
        if cover != 0 && e.mem.i32(cover + 0x6c) != -1 {
            let cover = e.get(this, CombatState::pCoverLocation);
            let key = e.mem.u32(cover + 0x6c);
            let cover = e.get(this, CombatState::pCoverLocation);
            if !typed_call!(
                crate::pathing::FAMILY,
                0x006e_4650,
                crate::pathing::cover_request::cover_owner_is(
                    e,
                    crate::word_as(cover + 0x14),
                    crate::word_as(key)
                )
            )
            .into_ret()
            .bool()
            {
                let delay = constant_bits(e, TWO);
                timer_start(e, dynamic_cover_timer, delay);
            }
        }
    }

    if e.global::<u8>(LOCATION_TARGET_SEARCH_011F1AE4) != 0 {
        let location_target = e.get(this, CombatState::pLocationTarget);
        if location_target == 0 || e.mem.u8(location_target) == 2 {
            let mut first = x87_quiet(e.global::<f32>(LOCATION_TARGET_FIRST_DISTANCE));
            let mut second = x87_quiet(e.global::<f32>(LOCATION_TARGET_SECOND_DISTANCE));
            let mut maximum = x87_quiet(e.global::<f32>(LOCATION_TARGET_MAX_DISTANCE));
            if typed_call!(
                crate::ai::FAMILY,
                0x009a_9630,
                crate::ai::combat_utilities::sectors::combat_utilities_is_actor_using_melee(
                    e,
                    crate::word_as(attacker)
                )
            )
            .into_ret()
            .bool()
            {
                first = (first as f64 + first as f64) as f32;
                second = (second as f64 + second as f64) as f32;
            }
            let margin: f64 = e.global(TWO_HUNDRED_FIFTY_SIX_DOUBLE);
            if (maximum as f64) < second as f64 + margin {
                let margin: f64 = e.global(TWO_HUNDRED_FIFTY_SIX_DOUBLE);
                maximum = (second as f64 + margin) as f32;
            }
            let first_bits = x87_quiet_bits(first.to_bits());
            let second_bits = x87_quiet_bits(second.to_bits());
            if e.global::<u8>(LOCATION_TARGET_MODE_011A4D34) != 0 {
                let mut reference = 0;
                let location_target = e.get(this, CombatState::pLocationTarget);
                if location_target != 0 && e.mem.u32(location_target + 4) != 0 {
                    let location_target = e.get(this, CombatState::pLocationTarget);
                    let object = e.mem.u32(location_target + 4);
                    if e.vcall(object, 0x100, &args![]).bool() {
                        let location_target = e.get(this, CombatState::pLocationTarget);
                        reference = e.mem.u32(location_target + 4);
                    }
                }
                let controller = state_controller(e, this);
                let group = typed_call!(
                    crate::forms::FAMILY,
                    0x004f_b070,
                    crate::forms::bgs_explosion::word_at_80(e, crate::word_as(controller))
                )
                .into_ret()
                .u32();
                let maximum_bits = x87_quiet_bits(maximum.to_bits());
                let found = typed_call!(
                    crate::ai::FAMILY,
                    0x0098_cd50,
                    crate::ai::combat_coordination::nearest_other_member(
                        e,
                        crate::word_as(group),
                        crate::word_as(attacker),
                        crate::word_as(reference),
                        crate::word_as(maximum_bits)
                    )
                )
                .addr();
                if found != 0 {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x009a_0790,
                        crate::ai::combat_decisions::combat_state_set_location_target_ref(
                            e,
                            crate::word_as(this),
                            crate::word_as(found),
                            crate::word_as(2u32),
                            crate::word_as(first_bits),
                            crate::word_as(second_bits)
                        )
                    );
                } else {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x009a_0a40,
                        crate::ai::lifecycle::combatstate_update_operator_delete_2(
                            e,
                            crate::word_as(this)
                        )
                    );
                }
            } else {
                let controller = state_controller(e, this);
                let group = typed_call!(
                    crate::forms::FAMILY,
                    0x004f_b070,
                    crate::forms::bgs_explosion::word_at_80(e, crate::word_as(controller))
                )
                .into_ret()
                .u32();
                let found = typed_call!(
                    crate::ai::FAMILY,
                    0x0098_de00,
                    crate::ai::operations::combatgroup_query_p_cluster(
                        e,
                        crate::word_as(group),
                        crate::word_as(attacker)
                    )
                )
                .into_ret()
                .u32();
                if found != 0 {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x009a_0910,
                        crate::ai::combat_coordination::set_location_target(
                            e,
                            crate::word_as(this),
                            crate::word_as(found),
                            crate::word_as(2u32),
                            crate::word_as(first_bits),
                            crate::word_as(second_bits)
                        )
                    );
                } else {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x009a_0a40,
                        crate::ai::lifecycle::combatstate_update_operator_delete_2(
                            e,
                            crate::word_as(this)
                        )
                    );
                }
            }
        }
    } else {
        let location_target = e.get(this, CombatState::pLocationTarget);
        if location_target != 0 && e.mem.u8(location_target) == 2 {
            typed_call!(
                crate::ai::FAMILY,
                0x009a_0a40,
                crate::ai::lifecycle::combatstate_update_operator_delete_2(e, crate::word_as(this))
            );
        }
    }

    if e.get(this, CombatState::pLocationTarget) != 0 {
        update_location_target(e, this, attacker, target, attacker_space);
    }

    let previous_score = x87_quiet(e.get(this, CombatState::fThreatScore));
    let controller = state_controller(e, this);
    let combat_plan = typed_call!(
        crate::ai::FAMILY,
        0x0098_0070,
        crate::ai::fields::combatcontroller_read_u32_at_f4(e, crate::word_as(controller))
    )
    .into_ret()
    .u32();
    if !typed_call!(
        crate::dispatch::FAMILY,
        0x0099_89d0,
        crate::dispatch::forward::combatstate_forward(e, crate::word_as(combat_plan))
    )
    .into_ret()
    .bool()
    {
        let threshold = setting_value(e, 0x011c_fbcc);
        let score = e.get(this, CombatState::fThreatScore);
        if threshold < score || e.get(this, CombatState::iCombatPermissions) & 0x100 != 0 {
            let location = e.vcall(attacker, 0x1f4, &args![]).u32();
            let (x, y, z) = (
                e.mem.u32(location),
                e.mem.u32(location + 4),
                e.mem.u32(location + 8),
            );
            let manager: u32 = e.global(COMBAT_MANAGER);
            let threat_map = typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(manager))
            )
            .into_ret()
            .u32();
            let stamp = e.get(this, CombatState::fThreatsConsideredTimeStamp);
            let score = typed_call!(
                crate::ai::FAMILY,
                0x009a_5670,
                crate::ai::combat_threat_map::total_threat_at(
                    e,
                    crate::word_as(threat_map),
                    crate::word_as(x),
                    crate::word_as(y),
                    crate::word_as(z),
                    crate::word_as(attacker),
                    crate::word_as(0.0f32.to_bits()),
                    crate::word_as(0.0f32.to_bits()),
                    crate::word_as(stamp),
                    crate::word_as(0.0f32.to_bits())
                )
            )
            .into_ret()
            .f32();
            e.set(this, CombatState::fThreatScore, score);
            let threshold = setting_value(e, 0x011c_fbcc);
            let score = e.get(this, CombatState::fThreatScore);
            if threshold <= score {
                let threshold = setting_value(e, 0x011c_fbcc);
                if threshold > previous_score {
                    let controller = state_controller(e, this);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0097_f200,
                        crate::ai::operations::call_member_offset(e, crate::word_as(controller))
                    );
                }
            }
        } else {
            e.set(this, CombatState::fThreatScore, 0.0);
        }
    }

    let firing = typed_call!(
        crate::pathing::FAMILY,
        0x006a_7f50,
        crate::pathing::search::first_float(e, crate::word_as(member(this, 0xa4)))
    )
    .into_ret()
    .f64();
    let lowest = f32::from_bits(negative_max_bits(e)) as f64;
    if lowest != firing
        && !typed_call!(
            crate::ai::FAMILY,
            0x0089_4900,
            crate::ai::actor_steps::is_attacking(e, crate::word_as(attacker))
        )
        .into_ret()
        .bool()
    {
        let bits = negative_max_bits(e);
        let stamp = time_stamp_word(e, bits);
        e.set(this, CombatState::fFiringStartedTimeStamp, stamp);
    }

    if target != 0 {
        let zero: f64 = e.global(ZERO_DOUBLE);
        let range = e.get(this, CombatState::fBetterWeaponOutOfRangeDistance);
        if range as f64 > zero {
            e.with_stack(32, |e, locations| {
                let (mine, theirs) = (locations.addr(), locations.addr() + 16);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5650,
                    crate::cell_refs::operations::tes_object_refr_get_world_location(
                        e,
                        crate::word_as(attacker),
                        crate::word_as(mine)
                    )
                );
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5650,
                    crate::cell_refs::operations::tes_object_refr_get_world_location(
                        e,
                        crate::word_as(target),
                        crate::word_as(theirs)
                    )
                );
                let distance = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0052_7a40,
                    crate::forms::forms_016::bgs_world_location_get_distance_squared(
                        e,
                        crate::word_as(mine),
                        crate::word_as(theirs)
                    )
                ))
                .f64();
                let range = e.get(this, CombatState::fBetterWeaponOutOfRangeDistance) as f64;
                if range * range > distance {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0097_f220,
                        crate::ai::methods::set_float_minus_one(
                            e,
                            crate::word_as(member(this, 0x21c))
                        )
                    );
                }
            });
        }
    }

    let inventory_timer = member(this, 0x21c);
    if e.get(this, CombatState::bInventoryDirty) != 0
        || (timer_running(e, inventory_timer) && timer_expired(e, inventory_timer))
    {
        typed_call!(
            crate::ai::FAMILY,
            0x0099_93c0,
            crate::ai::combatstate::fn_009993c0(e, crate::word_as(this))
        );
    }
    typed_call!(
        crate::ai::FAMILY,
        0x009a_0c50,
        crate::ai::combat_behavior::combatstate_invoke_get_world_location(
            e,
            crate::word_as(this),
            crate::word_as(0u32)
        )
    );

    if e.get(this, CombatState::iLastFleeDoor) != 0 {
        let elapsed = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5e00,
            crate::cell_refs::reference_updates::extradataobjects_query(
                e,
                crate::word_as(member(this, 0xe0))
            )
        )
        .into_ret()
        .f64();
        let limit = setting_value(e, 0x011c_eed8);
        if (limit as f64) < elapsed {
            e.set(this, CombatState::iLastFleeDoor, 0);
        }
    }
    e.set(this, CombatState::pLastTarget, target);
}

/// `pLocationTarget`, re-read.
fn current_location_target(e: &Engine, this: Ptr<CombatState>) -> Ptr<CombatLocationTarget> {
    Ptr::new(e.get(this, CombatState::pLocationTarget))
}

/// The location-target part of `00997cf0` (`pLocationTarget` is set).
fn update_location_target(
    e: &mut Engine,
    this: Ptr<CombatState>,
    attacker: u32,
    target: u32,
    attacker_space: u32,
) {
    let lt = current_location_target(e, this);
    if e.get(lt, CombatLocationTarget::cType) == 3 {
        let lt = current_location_target(e, this);
        let space = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, lt.addr() + 8));
        if space != attacker_space {
            typed_call!(
                crate::ai::FAMILY,
                0x009a_0c50,
                crate::ai::combat_behavior::combatstate_invoke_get_world_location(
                    e,
                    crate::word_as(this),
                    crate::word_as(1u32)
                )
            );
        }
    }
    let lt = current_location_target(e, this);
    if e.get(lt, CombatLocationTarget::pRef) != 0 {
        e.with_stack(16, |e, location| {
            let lt = current_location_target(e, this);
            let reference = e.get(lt, CombatLocationTarget::pRef);
            let result = typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5650,
                crate::cell_refs::operations::tes_object_refr_get_world_location(
                    e,
                    crate::word_as(reference),
                    crate::word_as(location)
                )
            )
            .addr();
            let lt = current_location_target(e, this);
            copy_words(e, lt.addr() + 8, result, 4);
        });
    }

    let distance = e.with_stack(12 + 16, |e, locals| {
        let (scale, location) = (locals.addr(), locals.addr() + 12);
        let quarter = constant_bits(e, QUARTER);
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, scale, 1.0f32.to_bits(), 1.0f32.to_bits(), quarter)
        );
        let mine = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5650,
            crate::cell_refs::operations::tes_object_refr_get_world_location(
                e,
                crate::word_as(attacker),
                crate::word_as(location)
            )
        )
        .addr();
        let lt = current_location_target(e, this);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_7ac0,
            crate::forms::forms_016::fn_00527ac0(
                e,
                crate::word_as(lt.addr() + 8),
                crate::word_as(mine),
                crate::word_as(scale)
            )
        )
    });

    let mut near_override = false;
    let lt = current_location_target(e, this);
    let kind = e.get(lt, CombatLocationTarget::cType);
    let lt = current_location_target(e, this);
    if (kind == 0 || e.get(lt, CombatLocationTarget::cType) == 1) && target != 0 {
        let controller = state_controller(e, this);
        if typed_call!(
            crate::ai::FAMILY,
            0x0098_1300,
            crate::ai::fields::combatcontroller_test_bit_25_at_1c(e, crate::word_as(controller))
        )
        .into_ret()
        .bool()
        {
            let controller = state_controller(e, this);
            if !typed_call!(
                crate::forms::FAMILY,
                0x0067_a700,
                crate::forms::package_flags::pack_flag_4000000(e, crate::word_as(controller))
            )
            .into_ret()
            .bool()
            {
                near_override = true;
            }
        }
    }

    if near_override {
        let lt = current_location_target(e, this);
        e.set(lt, CombatLocationTarget::bNearTarget, 1);
    } else {
        let lt = current_location_target(e, this);
        let maximum = e.get(lt, CombatLocationTarget::fMaxDistance);
        let minimum = e.get(lt, CombatLocationTarget::fMinDistance);
        if minimum < maximum
            && typed_call!(
                crate::ai::FAMILY,
                0x009a_0a80,
                crate::ai::components::combatstate_test_p_combat_controller(
                    e,
                    crate::word_as(this)
                )
            )
            .into_ret()
            .bool()
        {
            let radius = typed_call!(
                crate::ai::FAMILY,
                0x009a_0b70,
                crate::ai::combat_procedures::combatstate_query_p_location_target(
                    e,
                    crate::word_as(this)
                )
            )
            .into_ret()
            .f32();
            let lt = current_location_target(e, this);
            let squared = radius as f64 * radius as f64;
            if e.get(lt, CombatLocationTarget::bNearTarget) != 0 {
                if distance as f64 > squared {
                    let lt = current_location_target(e, this);
                    e.set(lt, CombatLocationTarget::bNearTarget, 0);
                }
            } else if (distance as f64) < squared {
                let lt = current_location_target(e, this);
                e.set(lt, CombatLocationTarget::bNearTarget, 1);
            }
        } else {
            let lt = current_location_target(e, this);
            e.set(lt, CombatLocationTarget::bNearTarget, 0);
            let lt = current_location_target(e, this);
            let minimum = e.get(lt, CombatLocationTarget::fMinDistance) as f64;
            if (distance as f64) < minimum * minimum {
                let lt = current_location_target(e, this);
                e.set(lt, CombatLocationTarget::bNearTarget, 1);
            }
        }
    }

    let lt = current_location_target(e, this);
    match e.get(lt, CombatLocationTarget::cType) {
        0 => {
            let lt = current_location_target(e, this);
            if e.get(lt, CombatLocationTarget::bNearTarget) != 0 && !near_override {
                typed_call!(
                    crate::ai::FAMILY,
                    0x009a_0a40,
                    crate::ai::lifecycle::combatstate_update_operator_delete_2(
                        e,
                        crate::word_as(this)
                    )
                );
                let controller = state_controller(e, this);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0098_1380,
                    crate::ai::combat_decisions::current_process_package(
                        e,
                        crate::word_as(controller)
                    )
                );
            }
        }
        1 => {
            let controller = state_controller(e, this);
            if typed_call!(
                crate::ai::FAMILY,
                0x0099_8a30,
                crate::ai::fields::combatstate_read_u8_at_d4(e, crate::word_as(controller))
            )
            .into_ret()
            .u8()
                == 0
            {
                return;
            }
            let lt = current_location_target(e, this);
            if e.get(lt, CombatLocationTarget::pRef) == 0 {
                return;
            }
            let lt = current_location_target(e, this);
            let object = e.get(lt, CombatLocationTarget::pRef);
            if !e.vcall(object, 0x100, &args![]).bool() {
                return;
            }
            let first = setting_value_address(e, 0x011c_f45c);
            let second = setting_value_address(e, 0x011c_f45c);
            let near = e.mem.f32(first) as f64 * e.mem.f32(second) as f64;
            if (distance as f64) < near {
                let lt = current_location_target(e, this);
                let reference = e.get(lt, CombatLocationTarget::pRef);
                let theirs = typed_call!(
                    crate::game_update::FAMILY,
                    0x0049_97b0,
                    crate::game_update::readers::is_walking(e, crate::word_as(reference))
                )
                .into_ret()
                .u8();
                let mine = typed_call!(
                    crate::game_update::FAMILY,
                    0x0049_97b0,
                    crate::game_update::readers::is_walking(e, crate::word_as(attacker))
                )
                .into_ret()
                .u8();
                let guard_sneak_timer = member(this, 0x1f4);
                if theirs == mine {
                    timer_stop(e, guard_sneak_timer);
                } else if !timer_running(e, guard_sneak_timer) {
                    let delay = if reference == e.global::<u32>(PLAYER_CHARACTER) {
                        let low = constant_bits(e, HALF);
                        random_float_bits(e, low, 1.0f32.to_bits())
                    } else {
                        let high = constant_bits(e, HALF);
                        let low = constant_bits(e, TENTH);
                        random_float_bits(e, low, high)
                    };
                    timer_start(e, guard_sneak_timer, delay);
                } else if timer_expired(e, guard_sneak_timer) {
                    let controller = state_controller(e, this);
                    e.call(0x0098_1520, &args![controller, theirs as u32]);
                    timer_stop(e, guard_sneak_timer);
                }
            } else {
                let controller = state_controller(e, this);
                if typed_call!(
                    crate::ai::FAMILY,
                    0x0099_89f0,
                    crate::ai::fields::combatstate_read_u8_at_c7(e, crate::word_as(controller))
                )
                .into_ret()
                .u8()
                    != 0
                {
                    let controller = state_controller(e, this);
                    e.call(0x0098_1520, &args![controller, 0u32]);
                }
            }
        }
        _ => {}
    }
}

// Typed from 00998a50
/// The second half of the full update: picks another embedded weapon at
/// random when the embedded-weapon timer allows it (avoiding the current one
/// when the timer was cancelled), retries the blocked explosive projectile
/// through `00992720`, re-evaluates the better-weapon timer (`0099f6d0`),
/// the combat strength (`009a1010`) and threat ratio (`009a1060`), handles a
/// queued path check (`spPathCheckQueue`: its message, `009a1400`) or the
/// target-unreachable timer, updates the permissions (`00999260`), and
/// starts or ends the flee dialogue state.
pub fn fn_00998a50(e: &mut Engine, this: Ptr<CombatState>) {
    let attacker = attacker(e, this);
    let target = target(e, this);
    let embedded = this.at(CombatState::EmbeddedWeaponsArray).addr();
    let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, embedded))
        .into_ret()
        .i32();
    let embedded_timer = member(this, 0x214);
    if count > 1 {
        let controller = state_controller(e, this);
        let switching = typed_call!(
            crate::ai::FAMILY,
            0x0098_1970,
            crate::ai::operations::combat_controller_is_switching_weapons(
                e,
                crate::word_as(controller)
            )
        )
        .into_ret()
        .u8();
        if !timer_running(e, embedded_timer) && switching == 0 {
            let delay = setting_bits(e, 0x011c_eb50);
            timer_start(e, embedded_timer, delay);
        }
        if (timer_running(e, embedded_timer) && timer_expired(e, embedded_timer))
            || e.get(this, CombatState::bInitializing) != 0
        {
            let cancelled = e
                .inline_helper()
                .call(0x0099_90c0, &args![embedded_timer])
                .bool();
            let chance = setting_bits(e, 0x011c_ec7c);
            if typed_call!(
                crate::scene::FAMILY,
                0x004d_ff00,
                crate::scene::unplaced_a_004::random_chance(e, crate::word_as(chance))
            )
            .into_ret()
            .bool()
                || e.get(this, CombatState::bInitializing) != 0
                || cancelled
            {
                let mut chosen = 0;
                if cancelled && e.get(this, CombatState::pCurrentEmbeddedWeapon) != 0 {
                    let mut skip = typed_call!(
                        crate::ai::FAMILY,
                        0x0094_4460,
                        crate::ai::operations::playercharacter_query_in_order(
                            e,
                            crate::word_as(0u32),
                            crate::word_as((count - 1) as u32)
                        )
                    )
                    .into_ret()
                    .i32();
                    let mut index = 0u32;
                    while index
                        < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, embedded))
                    {
                        let slot = typed_call!(
                            crate::pathing::FAMILY,
                            0x006a_7ad0,
                            crate::pathing::search::element(
                                e,
                                crate::word_as(embedded),
                                crate::word_as(index)
                            )
                        )
                        .into_ret()
                        .u32();
                        let weapon = e.mem.u32(slot);
                        if weapon != e.get(this, CombatState::pCurrentEmbeddedWeapon) {
                            if skip == 0 {
                                chosen = weapon;
                                break;
                            }
                            skip -= 1;
                        }
                        index += 1;
                    }
                } else {
                    let index = typed_call!(
                        crate::ai::FAMILY,
                        0x0094_4460,
                        crate::ai::operations::playercharacter_query_in_order(
                            e,
                            crate::word_as(0u32),
                            crate::word_as(count as u32)
                        )
                    )
                    .into_ret()
                    .u32();
                    let slot = typed_call!(
                        crate::pathing::FAMILY,
                        0x006a_7ad0,
                        crate::pathing::search::element(
                            e,
                            crate::word_as(embedded),
                            crate::word_as(index)
                        )
                    )
                    .into_ret()
                    .u32();
                    chosen = e.mem.u32(slot);
                }
                if chosen != e.get(this, CombatState::pCurrentEmbeddedWeapon) {
                    e.set(this, CombatState::pCurrentEmbeddedWeapon, chosen);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0099_93c0,
                        crate::ai::combatstate::fn_009993c0(e, crate::word_as(this))
                    );
                    let controller = state_controller(e, this);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0097_f200,
                        crate::ai::operations::call_member_offset(e, crate::word_as(controller))
                    );
                }
            }
            timer_stop(e, embedded_timer);
        }
    }

    let blocked_timer = member(this, 0x1dc);
    if e.get(this, CombatState::pExplosiveProjectileBlocked) != 0 {
        if !timer_running(e, blocked_timer) {
            let delay = setting_bits(e, 0x011c_f15c);
            timer_start(e, blocked_timer, delay);
        }
        if timer_expired(e, blocked_timer) {
            let mut clear = true;
            if target != 0 {
                let radius = constant_bits(e, TWO);
                let location = e.vcall(target, 0x1f4, &args![]).u32();
                let blocked = e.get(this, CombatState::pExplosiveProjectileBlocked);
                let manager: u32 = e.global(COMBAT_MANAGER);
                clear = typed_call!(
                    crate::ai::FAMILY,
                    0x0099_2720,
                    crate::ai::combat_decisions::check_explosion(
                        e,
                        crate::word_as(manager),
                        crate::word_as(attacker),
                        crate::word_as(blocked),
                        crate::word_as(location),
                        crate::word_as(radius)
                    )
                )
                .into_ret()
                .bool();
            }
            if clear {
                e.set(this, CombatState::pExplosiveProjectileBlocked, 0);
            } else {
                let delay = setting_bits(e, 0x011c_f15c);
                timer_start(e, blocked_timer, delay);
            }
        }
    } else {
        timer_stop(e, blocked_timer);
    }

    let better_weapon_timer = member(this, 0x1d4);
    if timer_expired(e, better_weapon_timer) {
        typed_call!(
            crate::ai::FAMILY,
            0x0099_f6d0,
            crate::ai::combat_coordination::record_better_equipment(e, crate::word_as(this))
        );
        let disarmed = e.get(this, CombatState::fDisarmedDPS);
        let best = e.get(this, CombatState::fMaxCombatWeaponDPS);
        if best > disarmed {
            let delay = setting_bits(e, 0x011c_f9f8);
            timer_start(e, better_weapon_timer, delay);
            e.set(this, CombatState::fDisarmedDPS, 0.0);
        } else {
            let delay = setting_bits(e, 0x011c_e9d8);
            timer_start(e, better_weapon_timer, delay);
        }
    }
    update_strength_and_threat_ratio(e, this);

    let queue = member(this, 0x224);
    let unreachable_timer = member(this, 0x1cc);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, queue)) != 0 {
        e.with_stack(8, |e, message| {
            typed_call!(
                crate::pathing::FAMILY,
                0x006e_9bd0,
                crate::pathing::path_messages::actor_pathing_message_construct(
                    e,
                    crate::word_as(message)
                )
            );
            let queue_object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, queue));
            if e.vcall(queue_object, 0x10, &args![message]).bool() {
                if e.mem.u32(message.addr()) == 0 {
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0099_9100,
                        crate::dispatch::forward::combatstate_forward_2(e, crate::word_as(this))
                    );
                    e.set(this, CombatState::iQueuedPathCheck, -1);
                } else if e.get(this, CombatState::iQueuedPathCheck) == 1
                    && typed_call!(
                        crate::dispatch::FAMILY,
                        0x0097_fd40,
                        crate::dispatch::forward::combatcontroller_forward(e, crate::word_as(this))
                    )
                    .into_ret()
                    .bool()
                    && target != 0
                {
                    if !typed_call!(
                        crate::ai::FAMILY,
                        0x009a_1400,
                        crate::ai::combat_coordination::queue_path_checks(
                            e,
                            crate::word_as(this),
                            crate::word_as(0u32)
                        )
                    )
                    .into_ret()
                    .bool()
                    {
                        e.set(this, CombatState::iQueuedPathCheck, -1);
                    }
                } else {
                    e.set(this, CombatState::iQueuedPathCheck, -1);
                }
                if e.get(this, CombatState::iQueuedPathCheck) == -1 {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0090_57d0,
                        crate::ai::methods::highprocess_initialize_2(
                            e,
                            crate::word_as(queue),
                            crate::word_as(0u32)
                        )
                    );
                }
            }
            typed_call!(
                crate::pathing::FAMILY,
                0x0080_0190,
                crate::pathing::path_messages::actor_pathing_message_destruct(
                    e,
                    crate::word_as(message)
                )
            );
        });
    } else if typed_call!(
        crate::dispatch::FAMILY,
        0x0097_fd40,
        crate::dispatch::forward::combatcontroller_forward(e, crate::word_as(this))
    )
    .into_ret()
    .bool()
        && target != 0
    {
        if !timer_running(e, unreachable_timer) {
            let delay = constant_bits(e, FIVE);
            timer_start(e, unreachable_timer, delay);
        }
        if timer_expired(e, unreachable_timer) {
            let mut queued = false;
            if typed_call!(
                crate::forms::FAMILY,
                0x0046_1580,
                crate::forms::methods::tesdatahandler_get_offset(
                    e,
                    crate::word_as(this),
                    crate::word_as(2u32)
                )
            )
            .into_ret()
            .bool()
                && typed_call!(
                    crate::ai::FAMILY,
                    0x009a_1400,
                    crate::ai::combat_coordination::queue_path_checks(
                        e,
                        crate::word_as(this),
                        crate::word_as(1u32)
                    )
                )
                .into_ret()
                .bool()
            {
                queued = true;
            }
            if !queued {
                typed_call!(
                    crate::ai::FAMILY,
                    0x009a_1400,
                    crate::ai::combat_coordination::queue_path_checks(
                        e,
                        crate::word_as(this),
                        crate::word_as(0u32)
                    )
                );
            }
            let delay = constant_bits(e, FIVE);
            timer_start(e, unreachable_timer, delay);
        }
    } else {
        timer_stop(e, unreachable_timer);
    }

    e.inline_helper().call(0x0099_9260, &args![this]);
    let controller = state_controller(e, this);
    if typed_call!(
        crate::ai::FAMILY,
        0x0098_1990,
        crate::ai::methods::combat_controller_is_fleeing(e, crate::word_as(controller))
    )
    .into_ret()
    .bool()
    {
        let controller = state_controller(e, this);
        if !e
            .inline_helper()
            .call(0x0099_9120, &args![controller])
            .bool()
            && e.get(this, CombatState::cFleeState) == 0
        {
            e.set(this, CombatState::cFleeState, 1);
            typed_call!(
                crate::ai::FAMILY,
                0x008a_6840,
                crate::ai::actor_packages::set_weapon_out(
                    e,
                    crate::word_as(attacker),
                    crate::word_as(0u32)
                )
            );
            let controller = state_controller(e, this);
            let dialogue: u32 = e.global(COMBAT_DIALOGUE_MANAGER);
            typed_call!(
                crate::ai::FAMILY,
                0x0098_3970,
                crate::ai::operations::combat_dialogue_manager_start_dialogue(
                    e,
                    crate::word_as(dialogue),
                    crate::word_as(controller),
                    crate::word_as(2u32),
                    crate::word_as(3u32),
                    crate::word_as(1u32)
                )
            );
        }
    } else {
        let mut clear = true;
        let controller = state_controller(e, this);
        if typed_call!(
            crate::scene::FAMILY,
            0x004f_9bf0,
            crate::scene::helpers::word_at_ac(e, crate::word_as(controller))
        )
        .into_ret()
        .u32()
            != 0
        {
            let controller = state_controller(e, this);
            let item = typed_call!(
                crate::scene::FAMILY,
                0x004f_9bf0,
                crate::scene::helpers::word_at_ac(e, crate::word_as(controller))
            )
            .into_ret()
            .u32();
            if typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(item))
            )
            .into_ret()
            .u32()
                == 6
                && typed_call!(
                    crate::ai::FAMILY,
                    0x009a_1380,
                    crate::ai::combat_behavior::combatstate_test_c_current_confidence(
                        e,
                        crate::word_as(this)
                    )
                )
                .into_ret()
                .bool()
            {
                clear = false;
            }
        }
        if clear {
            e.set(this, CombatState::cFleeState, 0);
        }
    }
}

/// The combat-strength (`009a1010`, setting `011cf198`) and threat-ratio
/// (`CombatState::UpdateThreatRatio`, setting `011cf804`) timers, as
/// `00998a50` and `00999160` run them.
fn update_strength_and_threat_ratio(e: &mut Engine, this: Ptr<CombatState>) {
    let strength_timer = member(this, 0x204);
    if timer_expired(e, strength_timer) {
        typed_call!(
            crate::ai::FAMILY,
            0x009a_1010,
            crate::ai::combat_procedures::combatstate_update_f_damage_per_second(
                e,
                crate::word_as(this)
            )
        );
        let delay = setting_bits(e, 0x011c_f198);
        timer_start(e, strength_timer, delay);
    }
    let ratio_timer = member(this, 0x20c);
    if timer_expired(e, ratio_timer) {
        typed_call!(
            crate::ai::FAMILY,
            0x009a_1060,
            crate::ai::combat_coordination::combat_state_update_threat_ratio(
                e,
                crate::word_as(this)
            )
        );
        let delay = setting_bits(e, 0x011c_f804);
        timer_start(e, ratio_timer, delay);
    }
}

/// Size of the stack frame `009993c0` keeps its locals in; a local at
/// `EBP - k` is at `frame + INVENTORY_FRAME - k`.
const INVENTORY_FRAME: u32 = 0x160;
/// `9999999.0` (`float`): the DPS `009993c0` gives a weapon the attacker
/// cannot unequip.
const FORCED_WEAPON_DPS: u32 = 0x0108_dfac;
/// `1000000.0` (`double`): the bonus `009993c0` gives the current embedded
/// weapon.
const CURRENT_WEAPON_BONUS_DOUBLE: u32 = 0x0106_b798;
/// `10000.0` (`double`): the divisor `009993c0` applies to out-of-range
/// weapons.
const OUT_OF_RANGE_DIVISOR_DOUBLE: u32 = 0x0102_f078;
/// `"D:\_Fallout3\Platforms\Common\Code\Fallout\AI\Combat\CombatState.cpp"`.
const SOURCE_FILE_NAME: u32 = 0x0108_dfb0;

// Typed from 009993c0
/// Re-evaluates the attacker's inventory for combat (inside a scope guard
/// `00404eb0`/`00404ee0`, category 0x2b, line 0x346 of the source file):
/// - clears the weapon arrays and DPS values;
/// - walks the inventory (`004d4830`): weapons the attacker can use
///   (`008bc9d0`) go into a local 0x14-byte-entry list with their health
///   over 100, form type 0x29 entries into a second list (`007cb2e0`), and
///   form type 0x2f items fill the two usable combat items (effect scores
///   for types 0x11 and 0x12);
/// - a weapon the attacker cannot unequip (`ExtraDataList::GetCanNotWear`
///   on the acquired object) becomes the only weapon, with DPS 9999999;
/// - otherwise every listed weapon gets its ammunition checked (queueing a
///   reload or an ammunition change where needed), its DPS (`00646060`;
///   weapons without DPS leave the list), its optimal range against the
///   target distance, then the best weapon per type, the maximum DPS
///   values, the embedded weapons (`0046e8c0`) and the hand-to-hand DPS;
/// - finally checks the projectile of the first weapon against the target
///   (`00992720`, else `00442a80`) and restarts the inventory timer.
pub fn fn_009993c0(e: &mut Engine, this: Ptr<CombatState>) {
    e.with_stack(INVENTORY_FRAME, |e, frame| {
        let local = |k: u32| frame.addr() + INVENTORY_FRAME - k;
        let scope = local(0x3c);
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(scope),
                crate::word_as(0x2bu32),
                crate::word_as(1u32),
                crate::word_as(SOURCE_FILE_NAME),
                crate::word_as(0x346u32)
            )
        );
        let attacker = attacker(e, this);
        let target = target(e, this);
        let controller = state_controller(e, this);
        let plan = typed_call!(
            crate::ai::FAMILY,
            0x0098_0070,
            crate::ai::fields::combatcontroller_read_u32_at_f4(e, crate::word_as(controller))
        )
        .into_ret()
        .u32();
        let mut distance = 0.0f32;
        if target != 0 {
            let (mine, theirs) = (local(0x90), local(0x80));
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5650,
                crate::cell_refs::operations::tes_object_refr_get_world_location(
                    e,
                    crate::word_as(attacker),
                    crate::word_as(mine)
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5650,
                crate::cell_refs::operations::tes_object_refr_get_world_location(
                    e,
                    crate::word_as(target),
                    crate::word_as(theirs)
                )
            );
            distance = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0052_7a40,
                crate::forms::forms_016::bgs_world_location_get_distance_squared(
                    e,
                    crate::word_as(mine),
                    crate::word_as(theirs)
                )
            );
        }
        typed_call!(
            crate::ai::FAMILY,
            0x0099_a2a0,
            crate::ai::operations::combatstate_call_member_fill_bytes(e, crate::word_as(this))
        );
        e.set(this, CombatState::bInventoryDirty, 0);
        e.set(this, CombatState::fMaxCombatWeaponDPS, 0.0);
        e.set(this, CombatState::fMaxRangedWeaponDPS, 0.0);
        e.set(this, CombatState::fMaxModifiedCombatWeaponDPS, 0.0);
        e.set(this, CombatState::fBetterWeaponOutOfRangeDistance, 0.0);
        e.set(this, CombatState::iHasCombatWeapon, 0);
        e.set(this, CombatState::iHasCombatItem, 0);
        typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(member(this, 0x3c)),
                crate::word_as(0u32),
                crate::word_as(0x1cu32)
            )
        );
        typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(member(this, 0x1a4)),
                crate::word_as(0u32),
                crate::word_as(8u32)
            )
        );
        let item_scores = local(0x34);
        typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(item_scores),
                crate::word_as(0u32),
                crate::word_as(8u32)
            )
        );
        let weapons = local(0x68);
        typed_call!(
            crate::ai::FAMILY,
            0x009a_37e0,
            crate::ai::lifecycle::bs_simple_array_construct_3(
                e,
                crate::word_as(weapons),
                crate::word_as(0x20u32),
                crate::word_as(0u32)
            )
        );
        let others = local(0x54);
        typed_call!(
            crate::ai::FAMILY,
            0x009a_3750,
            crate::ai::lifecycle::bs_simple_array_construct_2(
                e,
                crate::word_as(others),
                crate::word_as(0x20u32),
                crate::word_as(0u32)
            )
        );
        let item = local(0x44);
        e.mem.set_u32(item, 0);
        let iterator = local(0x24);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0052_7270,
            crate::dispatch::loaded_refs::item_change_init(e, crate::word_as(iterator))
        );
        let changes = typed_call!(
            crate::forms::FAMILY,
            0x004b_f220,
            crate::forms::component_queries::inventory_changes_get_inventory_changes(
                e,
                crate::word_as(attacker)
            )
        )
        .into_ret()
        .u32();

        while typed_call!(
            crate::forms::FAMILY,
            0x004d_4830,
            crate::forms::inventorychanges::fn_004d4830(
                e,
                crate::word_as(changes),
                crate::word_as(iterator),
                crate::word_as(item),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .bool()
        {
            let entry = e.mem.u32(item);
            let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
            match typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(object))
            )
            .into_ret()
            .u32()
            {
                0x28 => {
                    if typed_call!(
                        crate::ai::FAMILY,
                        0x008b_c9d0,
                        crate::ai::actor_p6b::can_be_commanded(
                            e,
                            crate::word_as(attacker),
                            crate::word_as(object),
                            crate::word_as(1u32)
                        )
                    )
                    .into_ret()
                    .bool()
                    {
                        let index = typed_call!(
                            crate::interface::FAMILY,
                            0x0078_81d0,
                            crate::interface::methods::levelupmenu_update_array_is_full(
                                e,
                                crate::word_as(weapons)
                            )
                        )
                        .into_ret()
                        .u32();
                        let slot = typed_call!(
                            crate::pathing::FAMILY,
                            0x006b_3160,
                            crate::pathing::search::entry_14(
                                e,
                                crate::word_as(weapons),
                                crate::word_as(index)
                            )
                        )
                        .into_ret()
                        .u32();
                        typed_call!(
                            crate::crt::FAMILY,
                            0x0040_3d30,
                            crate::crt::mem::memset_wrapper(
                                e,
                                crate::word_as(slot),
                                crate::word_as(0u32),
                                crate::word_as(0x14u32)
                            )
                        );
                        let slot = typed_call!(
                            crate::pathing::FAMILY,
                            0x006b_3160,
                            crate::pathing::search::entry_14(
                                e,
                                crate::word_as(weapons),
                                crate::word_as(index)
                            )
                        )
                        .into_ret()
                        .u32();
                        e.mem.set_u32(slot, object);
                        let entry = e.mem.u32(item);
                        let health = typed_call!(
                            crate::forms::FAMILY,
                            0x004b_cdb0,
                            crate::forms::component_queries::item_change_get_item_health(
                                e,
                                crate::word_as(entry),
                                crate::word_as(1u32)
                            )
                        )
                        .into_ret()
                        .f64();
                        let hundred: f64 = e.global(HUNDRED_DOUBLE);
                        let health = health / hundred;
                        let slot = typed_call!(
                            crate::pathing::FAMILY,
                            0x006b_3160,
                            crate::pathing::search::entry_14(
                                e,
                                crate::word_as(weapons),
                                crate::word_as(index)
                            )
                        )
                        .into_ret()
                        .u32();
                        e.mem.set_f32(slot + 4, health as f32);
                    }
                }
                0x29 => {
                    let value = local(0x128);
                    e.mem.set_u32(value, object);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x007c_b2e0,
                        crate::ai::components::hitdata_update_array_reserve_slot(
                            e,
                            crate::word_as(others),
                            crate::word_as(value)
                        )
                    );
                }
                0x2f => {
                    for slot in 0u32..2 {
                        let mut score = 0.0f32;
                        let kind = slot + 0x11;
                        if kind == 0x11 {
                            let effects = object + 0x3c;
                            score = typed_call!(
                                crate::magic::FAMILY,
                                0x0040_5c00,
                                crate::magic::effect_item_list::effect_score(
                                    e,
                                    crate::word_as(effects),
                                    crate::word_as(0u32),
                                    crate::word_as(0u32),
                                    crate::word_as(0x10u32)
                                )
                            )
                            .into_ret()
                            .f32();
                            let more = typed_call!(
                                crate::magic::FAMILY,
                                0x0040_5c00,
                                crate::magic::effect_item_list::effect_score(
                                    e,
                                    crate::word_as(effects),
                                    crate::word_as(0x22u32),
                                    crate::word_as(0u32),
                                    crate::word_as(0x10u32)
                                )
                            )
                            .into_ret()
                            .f64();
                            score = (more + score as f64) as f32;
                        } else if kind == 0x12
                            && !typed_call!(
                                crate::ai::FAMILY,
                                0x0099_28c0,
                                crate::ai::methods::combatmanager_get_step(
                                    e,
                                    crate::word_as(plan),
                                    crate::word_as(0x100u32)
                                )
                            )
                            .into_ret()
                            .bool()
                        {
                            score = typed_call!(
                                crate::magic::FAMILY,
                                0x0040_5c00,
                                crate::magic::effect_item_list::effect_score(
                                    e,
                                    crate::word_as(object + 0x3c),
                                    crate::word_as(0xcu32),
                                    crate::word_as(0u32),
                                    crate::word_as(0x4du32)
                                )
                            )
                            .into_ret()
                            .f32();
                        }
                        let best = e.mem.f32(item_scores + 4 * slot);
                        if best < score {
                            e.mem.set_u32(member(this, 0x1a4) + 4 * slot, object);
                            e.mem.set_f32(item_scores + 4 * slot, x87_quiet(score));
                            let items = e.get(this, CombatState::iHasCombatItem);
                            e.set(
                                this,
                                CombatState::iHasCombatItem,
                                1u32.wrapping_shl(kind) | items,
                            );
                            break;
                        }
                    }
                }
                _ => {}
            }
        }

        let mut forced = 0;
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, attacker));
        let acquired = e.vcall(process, 0x148, &args![]).u32();
        if acquired != 0
            && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, acquired)) != 0
        {
            let extra = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, acquired));
            let list = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, extra));
            if e.mem.u32(list) != 0 {
                let extra = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, acquired));
                let list = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, extra));
                let first = e.mem.u32(list);
                if e.call(0x0041_8b10, &args![first]).bool() {
                    forced = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, acquired));
                }
            }
        }

        if forced == 0 {
            rate_weapons(
                e,
                this,
                frame,
                WeaponContext {
                    attacker,
                    target,
                    plan,
                    changes,
                    acquired,
                    distance,
                },
            );
        } else {
            let kind = typed_call!(
                crate::forms::FAMILY,
                0x0052_2c80,
                crate::forms::component_queries::tes_object_weap_get_combat_weapon_type(
                    e,
                    crate::word_as(forced)
                )
            )
            .into_ret()
            .u32();
            let weapon_slot = member(this, 0xc).wrapping_add(4u32.wrapping_mul(kind));
            e.mem.set_u32(weapon_slot, forced);
            let dps_slot = member(this, 0x3c).wrapping_add(4u32.wrapping_mul(kind));
            let dps = constant_bits(e, FORCED_WEAPON_DPS);
            e.mem.set_u32(dps_slot, dps);
            let types = e.get(this, CombatState::iHasCombatWeapon);
            e.set(
                this,
                CombatState::iHasCombatWeapon,
                1u32.wrapping_shl(kind) | types,
            );
            let dps = x87_quiet(
                e.mem
                    .f32(member(this, 0x3c).wrapping_add(4u32.wrapping_mul(kind))),
            );
            e.set(this, CombatState::fMaxCombatWeaponDPS, dps);
            let dps = x87_quiet(
                e.mem
                    .f32(member(this, 0x3c).wrapping_add(4u32.wrapping_mul(kind))),
            );
            e.set(this, CombatState::fMaxModifiedCombatWeaponDPS, dps);
            if kind == 1 || kind == 0 {
                let dps = x87_quiet(
                    e.mem
                        .f32(member(this, 0x3c).wrapping_add(4u32.wrapping_mul(kind))),
                );
                e.set(this, CombatState::fMaxRangedWeaponDPS, dps);
            }
        }

        if target != 0 && e.get(this, CombatState::pCombatWeapons) != 0 {
            let weapon = e.get(this, CombatState::pCombatWeapons);
            let owner = attacker;
            let ammo = e.call(0x0052_5a90, &args![weapon, owner]).u32();
            let projectile = typed_call!(
                crate::forms::FAMILY,
                0x004f_d3c0,
                crate::forms::fields::read_u32_at_84(e, crate::word_as(ammo))
            )
            .into_ret()
            .u32();
            let radius = constant_bits(e, TWO);
            let location = e.vcall(target, 0x1f4, &args![]).u32();
            let manager: u32 = e.global(COMBAT_MANAGER);
            if !typed_call!(
                crate::ai::FAMILY,
                0x0099_2720,
                crate::ai::combat_decisions::check_explosion(
                    e,
                    crate::word_as(manager),
                    crate::word_as(attacker),
                    crate::word_as(projectile),
                    crate::word_as(location),
                    crate::word_as(radius)
                )
            )
            .into_ret()
            .bool()
            {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_2a80,
                    crate::cell_refs::fields::modelloader_write_u32_at_78(
                        e,
                        crate::word_as(this),
                        crate::word_as(projectile)
                    )
                );
            }
        }
        let delay = setting_bits(e, 0x011c_f660);
        timer_start(e, member(this, 0x21c), delay);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0052_72b0,
            crate::dispatch::loaded_refs::item_change_cleanup(e, crate::word_as(iterator))
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0096_a5f0,
            crate::ai::playercharacter_p4::fn_0096a5f0(e, crate::word_as(others))
        );
        typed_call!(
            crate::ai::FAMILY,
            0x009a_3810,
            crate::ai::lifecycle::bs_simple_array_destruct_11(e, crate::word_as(weapons))
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(scope))
        );
    });
}

/// What `009993c0` hands to its weapon rating part.
struct WeaponContext {
    attacker: u32,
    target: u32,
    plan: u32,
    changes: u32,
    acquired: u32,
    distance: f32,
}

/// The weapon rating part of `009993c0` (no forced weapon): `frame` is its
/// stack frame (see [`INVENTORY_FRAME`]); the local weapon list is at
/// `EBP-0x68`, the ammunition list at `EBP-0x54`. Each weapon entry is
/// 0x14 bytes: weapon, health (+4), DPS (+8), optimal range (+0xc), in-range
/// flag (+0x10).
fn rate_weapons(e: &mut Engine, this: Ptr<CombatState>, frame: Ptr, context: WeaponContext) {
    let WeaponContext {
        attacker,
        target,
        plan,
        changes,
        acquired,
        distance,
    } = context;
    let local = |k: u32| frame.addr() + INVENTORY_FRAME - k;
    let weapons = local(0x68);
    let others = local(0x54);
    let mut best_out_of_range = 0.0f32;
    let mut best_out_of_range_weapon = 0u32;
    let mut best_in_range = 0.0f32;
    let mut index = 0u32;
    // The seam before the loop (`0x999857`, ADR-0016): JIP LN NVSE's LockEquipment hook, asked
    // with the attacker, the acquired item and the list; for an attacker whose equipment a
    // script locked it keeps only the held weapon (it cuts the list's count itself) and answers
    // the index the loop starts at. While the hook has no user: one load.
    if e.hook_users(engine_core::extend::Hook::LockEquipment) != 0 {
        if let Some(start) = e.site(0x0099_9857, &[attacker, acquired, weapons]) {
            index = start;
        }
    }
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, weapons)) {
        let entry = typed_call!(
            crate::pathing::FAMILY,
            0x006d_ad90,
            crate::pathing::search::entry_14_of(e, crate::word_as(weapons), crate::word_as(index))
        )
        .into_ret()
        .u32();
        let weapon = e.mem.u32(entry);
        let owner = if acquired != 0
            && weapon == typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, acquired))
        {
            attacker
        } else {
            0
        };
        let ammo = local(0xc8);
        let current_ammo = e.call(0x0052_5980, &args![weapon, owner]).u32();
        e.mem.set_u32(ammo, current_ammo);
        let has_ammo = current_ammo == 0
            || typed_call!(
                crate::ai::FAMILY,
                0x0099_62f0,
                crate::ai::methods::combatplanner_test_find_index(
                    e,
                    crate::word_as(others),
                    crate::word_as(ammo)
                )
            )
            .into_ret()
            .bool();
        if has_ammo {
            if acquired != 0
                && weapon == typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, acquired))
            {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, attacker));
                let object = e.vcall(process, 0x14c, &args![]).u32();
                if object != 0 {
                    let equipped = e.vcall(attacker, 0x1e4, &args![]).u32();
                    let acquired_weapon =
                        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, acquired));
                    if equipped != 0 && acquired_weapon != 0 {
                        let needs_reload = object != 0
                            && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, object))
                                .into_ret()
                                .i32()
                                <= 0
                            && acquired_weapon != 0
                            && typed_call!(
                                crate::game_update::FAMILY,
                                0x0052_4b60,
                                crate::game_update::readers::ammo_per_shot(
                                    e,
                                    crate::word_as(acquired_weapon)
                                )
                            )
                            .into_ret()
                            .u8()
                                != 0;
                        let busy = typed_call!(
                            crate::ai::FAMILY,
                            0x008a_8870,
                            crate::ai::actor_ammo::is_reload_action(e, crate::word_as(attacker))
                        )
                        .into_ret()
                        .bool()
                            || (equipped != 0
                                && typed_call!(
                                    crate::ai::FAMILY,
                                    0x0088_46c0,
                                    crate::ai::actor_frame::word_122_set(
                                        e,
                                        crate::word_as(equipped)
                                    )
                                )
                                .into_ret()
                                .bool());
                        if needs_reload && !busy {
                            typed_call!(
                                crate::ai::FAMILY,
                                0x008a_8840,
                                crate::ai::actor_ammo::queue_reload(e, crate::word_as(attacker))
                            );
                        }
                    }
                }
            }
        } else {
            let found = local(0xd1);
            e.mem.set_u8(found, 0);
            let other_ammo = local(0xd8);
            let replacement = typed_call!(
                crate::forms::FAMILY,
                0x004c_7300,
                crate::forms::inventory_stacks::loaded_ammunition(
                    e,
                    crate::word_as(changes),
                    crate::word_as(weapon),
                    crate::word_as(found)
                )
            )
            .into_ret()
            .u32();
            e.mem.set_u32(other_ammo, replacement);
            if replacement == 0
                || !typed_call!(
                    crate::ai::FAMILY,
                    0x0099_62f0,
                    crate::ai::methods::combatplanner_test_find_index(
                        e,
                        crate::word_as(others),
                        crate::word_as(other_ammo)
                    )
                )
                .into_ret()
                .bool()
            {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0098_f1f0,
                    crate::ai::combat_roster::remove_members(
                        e,
                        crate::word_as(weapons),
                        crate::word_as(index),
                        crate::word_as(1u32)
                    )
                );
                // The code steps the index back and the loop forward again.
                continue;
            }
            if acquired != 0
                && weapon == typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, acquired))
            {
                let equipped = e.vcall(attacker, 0x1e4, &args![]).u32();
                let busy = typed_call!(
                    crate::ai::FAMILY,
                    0x008a_8870,
                    crate::ai::actor_ammo::is_reload_action(e, crate::word_as(attacker))
                )
                .into_ret()
                .bool()
                    || (equipped != 0
                        && typed_call!(
                            crate::ai::FAMILY,
                            0x0088_46c0,
                            crate::ai::actor_frame::word_122_set(e, crate::word_as(equipped))
                        )
                        .into_ret()
                        .bool());
                if !busy {
                    let process =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, attacker));
                    let replacement = e.mem.u32(other_ammo);
                    let count = typed_call!(
                        crate::dispatch::FAMILY,
                        0x004c_8f30,
                        crate::dispatch::refs::item_count(
                            e,
                            crate::word_as(changes),
                            crate::word_as(replacement)
                        )
                    )
                    .into_ret()
                    .u32();
                    let block = typed_call!(
                        crate::crt::FAMILY,
                        0x0040_1000,
                        crate::crt::crt_a::operator_new(e, crate::word_as(0xcu32))
                    )
                    .into_ret()
                    .u32();
                    let change = if block == 0 {
                        0
                    } else {
                        let replacement = e.mem.u32(other_ammo);
                        typed_call!(
                            crate::forms::FAMILY,
                            0x004b_c550,
                            crate::forms::component_queries::item_change_item_change(
                                e,
                                crate::word_as(block),
                                crate::word_as(replacement),
                                crate::word_as(count)
                            )
                        )
                        .addr()
                    };
                    e.vcall(process, 0x168, &args![change]);
                    let object = e.vcall(process, 0x14c, &args![]).u32();
                    typed_call!(
                        crate::ai::FAMILY,
                        0x006e_cd40,
                        crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                            e,
                            crate::word_as(object),
                            crate::word_as(0u32)
                        )
                    );
                    typed_call!(
                        crate::ai::FAMILY,
                        0x008a_8840,
                        crate::ai::actor_ammo::queue_reload(e, crate::word_as(attacker))
                    );
                }
            }
        }

        let health = x87_quiet_bits(e.mem.u32(entry + 4));
        let dps = typed_call!(
            crate::forms::FAMILY,
            0x0064_6060,
            crate::forms::impact_records::combat_rating(
                e,
                crate::word_as(attacker),
                crate::word_as(weapon),
                crate::word_as(health),
                crate::word_as(plan),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .f32();
        e.mem.set_f32(entry + 8, dps);
        let zero: f64 = e.global(ZERO_DOUBLE);
        let dps = e.mem.f32(entry + 8) as f64;
        if dps <= zero {
            typed_call!(
                crate::ai::FAMILY,
                0x0098_f1f0,
                crate::ai::combat_roster::remove_members(
                    e,
                    crate::word_as(weapons),
                    crate::word_as(index),
                    crate::word_as(1u32)
                )
            );
            // The code steps the index back and the loop forward again.
            continue;
        }
        e.mem.set_u8(entry + 0x10, 1);
        e.mem.set_f32(entry + 0xc, 0.0);
        let kind = typed_call!(
            crate::forms::FAMILY,
            0x0052_2c80,
            crate::forms::component_queries::tes_object_weap_get_combat_weapon_type(
                e,
                crate::word_as(weapon)
            )
        )
        .into_ret()
        .u32();
        if target != 0 && (kind == 1 || kind == 0) {
            let (minimum, preferred, maximum) = (local(0x108), local(0x104), local(0x100));
            e.mem.set_f32(minimum, 0.0);
            e.mem.set_f32(preferred, 0.0);
            e.mem.set_f32(maximum, 0.0);
            let controller = state_controller(e, this);
            typed_call!(crate::ai::FAMILY, 0x009a_9180, crate::ai::combat_utilities::sectors::combat_utilities_compute_optimal_weapon_ranges(e, crate::word_as(controller), crate::word_as(weapon), crate::word_as(minimum), crate::word_as(preferred), crate::word_as(maximum)));
            let range = x87_quiet(e.mem.f32(maximum));
            e.mem.set_f32(entry + 0xc, range);
            let controller = state_controller(e, this);
            if e.call(0x0070_31c0, &args![controller]).u32() == weapon {
                let scale = setting_value_address(e, 0x011c_e4ac);
                let scaled = e.mem.f32(maximum) as f64 * e.mem.f32(scale) as f64;
                e.mem.set_f32(maximum, scaled as f32);
            }
            let range = e.mem.f32(maximum) as f64;
            let dps = e.mem.f32(entry + 8);
            if distance as f64 > range * range {
                e.mem.set_u8(entry + 0x10, 0);
                if best_out_of_range < dps {
                    best_out_of_range = x87_quiet(e.mem.f32(entry + 8));
                    best_out_of_range_weapon = weapon;
                }
            } else if best_in_range < dps {
                best_in_range = x87_quiet(e.mem.f32(entry + 8));
            }
        }
        index = index.wrapping_add(1);
    }

    let zero: f64 = e.global(ZERO_DOUBLE);
    if best_in_range as f64 > zero {
        best_out_of_range_weapon = 0;
    }

    let mut index = 0u32;
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, weapons)) {
        let entry = typed_call!(
            crate::pathing::FAMILY,
            0x006d_ad90,
            crate::pathing::search::entry_14_of(e, crate::word_as(weapons), crate::word_as(index))
        )
        .into_ret()
        .u32();
        let weapon_local = local(0x114);
        let weapon = e.mem.u32(entry);
        e.mem.set_u32(weapon_local, weapon);
        let kind = typed_call!(
            crate::forms::FAMILY,
            0x0052_2c80,
            crate::forms::component_queries::tes_object_weap_get_combat_weapon_type(
                e,
                crate::word_as(weapon)
            )
        )
        .into_ret()
        .u32();
        let mut score = x87_quiet(e.mem.f32(entry + 8));
        if weapon == e.get(this, CombatState::pCurrentEmbeddedWeapon) {
            let bonus: f64 = e.global(CURRENT_WEAPON_BONUS_DOUBLE);
            score = (score as f64 + bonus) as f32;
        }
        if weapon == best_out_of_range_weapon {
            e.mem.set_u8(entry + 0x10, 1);
        }
        if e.mem.u8(entry + 0x10) == 0 {
            let divisor: f64 = e.global(OUT_OF_RANGE_DIVISOR_DOUBLE);
            score = (score as f64 / divisor) as f32;
            let range = e.mem.f32(entry + 0xc);
            if e.get(this, CombatState::fBetterWeaponOutOfRangeDistance) < range
                && best_in_range < e.mem.f32(entry + 8)
            {
                let range = x87_quiet(e.mem.f32(entry + 0xc));
                e.set(this, CombatState::fBetterWeaponOutOfRangeDistance, range);
            }
        }
        if typed_call!(
            crate::forms::FAMILY,
            0x0046_e8c0,
            crate::forms::fields::tesdatahandler_test_bit_5_at_100(e, crate::word_as(weapon))
        )
        .into_ret()
        .bool()
            && e.mem.u8(entry + 0x10) != 0
        {
            let embedded = this.at(CombatState::EmbeddedWeaponsArray).addr();
            typed_call!(
                crate::ai::FAMILY,
                0x007c_b2e0,
                crate::ai::components::hitdata_update_array_reserve_slot(
                    e,
                    crate::word_as(embedded),
                    crate::word_as(weapon_local)
                )
            );
        }
        let dps = x87_quiet_bits(e.mem.u32(entry + 8));
        let best = x87_quiet_bits(e.get(this, CombatState::fMaxCombatWeaponDPS).to_bits());
        let best = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_4010,
            crate::draw_f::helpers::float_max(e, crate::word_as(best), crate::word_as(dps))
        )
        .into_ret()
        .f32();
        e.set(this, CombatState::fMaxCombatWeaponDPS, best);
        if kind == 1 || kind == 0 {
            let dps = x87_quiet_bits(e.mem.u32(entry + 8));
            let best = x87_quiet_bits(e.get(this, CombatState::fMaxRangedWeaponDPS).to_bits());
            let best = typed_call!(
                crate::draw_f::FAMILY,
                0x0040_4010,
                crate::draw_f::helpers::float_max(e, crate::word_as(best), crate::word_as(dps))
            )
            .into_ret()
            .f32();
            e.set(this, CombatState::fMaxRangedWeaponDPS, best);
        }
        let modified = x87_quiet_bits(score.to_bits());
        let best = x87_quiet_bits(
            e.get(this, CombatState::fMaxModifiedCombatWeaponDPS)
                .to_bits(),
        );
        let best = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_4010,
            crate::draw_f::helpers::float_max(e, crate::word_as(best), crate::word_as(modified))
        )
        .into_ret()
        .f32();
        e.set(this, CombatState::fMaxModifiedCombatWeaponDPS, best);
        let types = e.get(this, CombatState::iHasCombatWeapon);
        e.set(
            this,
            CombatState::iHasCombatWeapon,
            1u32.wrapping_shl(kind) | types,
        );
        let dps_slot = member(this, 0x3c).wrapping_add(4u32.wrapping_mul(kind));
        if e.mem.f32(dps_slot) < score {
            let weapon_slot = member(this, 0xc).wrapping_add(4u32.wrapping_mul(kind));
            e.mem.set_u32(weapon_slot, weapon);
            e.mem.set_f32(dps_slot, x87_quiet(score));
        }
        index = index.wrapping_add(1);
    }

    let unarmed = typed_call!(
        crate::forms::FAMILY,
        0x0064_6060,
        crate::forms::impact_records::combat_rating(
            e,
            crate::word_as(attacker),
            crate::word_as(0u32),
            crate::word_as(1.0f32.to_bits()),
            crate::word_as(plan),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .f32();
    e.set(this, CombatState::fUnarmedDPS, unarmed);
    let unarmed = x87_quiet_bits(e.get(this, CombatState::fUnarmedDPS).to_bits());
    let best = x87_quiet_bits(e.get(this, CombatState::fMaxCombatWeaponDPS).to_bits());
    let best = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, crate::word_as(best), crate::word_as(unarmed))
    )
    .into_ret()
    .f32();
    e.set(this, CombatState::fMaxCombatWeaponDPS, best);
    let unarmed = x87_quiet_bits(e.get(this, CombatState::fUnarmedDPS).to_bits());
    let best = x87_quiet_bits(
        e.get(this, CombatState::fMaxModifiedCombatWeaponDPS)
            .to_bits(),
    );
    let best = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, crate::word_as(best), crate::word_as(unarmed))
    )
    .into_ret()
    .f32();
    e.set(this, CombatState::fMaxModifiedCombatWeaponDPS, best);
    let types = e.get(this, CombatState::iHasCombatWeapon) | 0x40;
    e.set(this, CombatState::iHasCombatWeapon, types);
}

/// `128.0` (`float`): the dodge distances `0099ac20` passes.
const DODGE_DISTANCE: u32 = 0x0101_e704;
/// `"COMBAT: Invalid combat location type %i passed to
/// CombatState::FindCombatLocation()"`.
const INVALID_LOCATION_TYPE_MESSAGE: u32 = 0x0108_e000;
/// Stack frame of `0099ac20`; a local at `EBP - k` is at
/// `frame + FIND_LOCATION_FRAME - k`.
const FIND_LOCATION_FRAME: u32 = 0x80;

// Typed from 0099ac20
/// `CombatState::FindCombatLocation` (Xbox PDB): looks for a combat location
/// of `kind` for the planner (`005e3fc0` on the controller). A location the
/// planner already has (`00980700`) is reused (`00979f70`); an unreachable
/// one (`0097bd00` gives `FLT_MAX`) fails at once. Otherwise a new
/// `CombatLocation` (0x20 bytes, `0097ee20`) and `CombatCoverLocation` (0x78
/// bytes, `006d3150`) are made, the current combat location of the same kind
/// is reused, or the kind's search runs (target reference or group location,
/// cover search `0099b8e0`, dodge, location target, flee, grenade arc, line
/// of sight, the flag kinds 14 and 15, combat items 17-21). A found location
/// gets the attacker's space if it has none, is checked for movement
/// (`CombatState::CheckMovement`), costed (`CombatAction::GetMovementCost`
/// when the kind's table entry says so) and handed to the planner
/// (`00995980`, `009959c0`); otherwise both objects are freed and the planner
/// is told `FLT_MAX`.
pub fn combat_state_find_combat_location(
    e: &mut Engine,
    this: Ptr<CombatState>,
    kind: u32,
) -> bool {
    let attacker = attacker(e, this);
    let target = target(e, this);
    let controller = state_controller(e, this);
    let group = typed_call!(
        crate::forms::FAMILY,
        0x004f_b070,
        crate::forms::bgs_explosion::word_at_80(e, crate::word_as(controller))
    )
    .into_ret()
    .u32();
    let controller = state_controller(e, this);
    let planner = typed_call!(
        crate::forms::FAMILY,
        0x005e_3fc0,
        crate::forms::run_005e::impact_set_id(e, crate::word_as(controller))
    )
    .into_ret()
    .u32();
    if typed_call!(
        crate::ai::FAMILY,
        0x0098_0700,
        crate::ai::components::combatcontroller_get_stride(
            e,
            crate::word_as(planner),
            crate::word_as(kind)
        )
    )
    .into_ret()
    .u32()
        != 0
    {
        typed_call!(
            crate::ai::FAMILY,
            0x0097_9f70,
            crate::ai::lifecycle::combataction_invoke_store_word(
                e,
                crate::word_as(planner),
                crate::word_as(kind)
            )
        );
        return true;
    }
    let cost = typed_call!(
        crate::ai::FAMILY,
        0x0097_bd00,
        crate::ai::components::combatactions_get_stride(
            e,
            crate::word_as(planner),
            crate::word_as(kind)
        )
    )
    .into_ret()
    .f64();
    let unreachable = f32::from_bits(x87_quiet_bits(e.global::<u32>(MAX_FLOAT))) as f64;
    if unreachable == cost {
        return false;
    }
    e.with_stack(FIND_LOCATION_FRAME, |e, frame| {
        let local = |k: u32| frame.addr() + FIND_LOCATION_FRAME - k;
        let mut found = false;
        let block = typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(0x20u32))).into_ret().u32();
        let location = if block == 0 {
            Ptr::<CombatLocation>::NULL
        } else {
            typed_call!(crate::ai::FAMILY, 0x0097_ee20, crate::ai::methods::bgs_world_location_initialize(e, crate::word_as(Ptr::<()>::new(block)))).into_ret().ptr()
        };
        let block = typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(0x78u32))).into_ret().u32();
        let cover = if block == 0 {
            0
        } else {
            typed_call!(crate::pathing::FAMILY, 0x006d_3150, crate::pathing::pathfind_cover::combat_cover_location_new(e, crate::word_as(block))).addr()
        };
        typed_call!(crate::forms::FAMILY, 0x0060_0ab0, crate::forms::unplaced_a_006::set_word_14(e, crate::word_as(location), crate::word_as(kind)));
        let radius = x87_quiet_bits(e.mem.u32(LOCATION_TYPE_TABLE + 4 + 8 * kind));
        typed_call!(crate::magic::FAMILY, 0x0081_9a50, crate::magic::magic_fog_projectile::fn_00819a50(e, crate::word_as(location), crate::word_as(radius)));

        if e.get(this, CombatState::pCombatLocation) != 0 {
            let current = e.get(this, CombatState::pCombatLocation);
            if typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(current))).into_ret().u32() == kind {
                let current = e.get(this, CombatState::pCombatLocation);
                e.inline_helper().call(
                    0x0099_73a0,
                    &engine_core::args![location, Ptr::<()>::new(current)],
                );
                let current_cover = e.get(this, CombatState::pCoverLocation);
                if current_cover != 0 {
                    let current_cover = e.get(this, CombatState::pCoverLocation);
                    if e.mem.u32(current_cover + 4) == kind {
                        let current_cover = e.get(this, CombatState::pCoverLocation);
                        e.inline_helper().call(
                            0x0099_7480,
                            &engine_core::args![
                                Ptr::<()>::new(cover),
                                Ptr::<()>::new(current_cover)
                            ],
                        );
                    }
                }
                if e.mem.u8(LOCATION_TYPE_TABLE + 8 * kind) == 0 {
                    e.inline_helper().call(0x0099_7440, &args![location]);
                    found = true;
                }
            }
        }
        let near_flag = kind == 10 || kind == 0xc || kind == 0xf;

        if !found {
            found = find_location_of_kind(
                e,
                this,
                FindContext {
                    kind,
                    location,
                    cover,
                    attacker,
                    target,
                    group,
                    point: local(0x48),
                    world_location: local(0x3c),
                },
            );
        }

        if found {
            if typed_call!(crate::ai::FAMILY, 0x0099_b580, crate::ai::methods::combatstate_get(e, crate::word_as(location))).into_ret().u32() == 0 {
                let space = typed_call!(crate::cell_refs::FAMILY, 0x0057_5ca0, crate::cell_refs::components::tes_object_refr_get_space(e, crate::word_as(attacker))).into_ret().u32();
                typed_call!(crate::dispatch::FAMILY, 0x0099_b520, crate::dispatch::forward::combatstate_forward_3(e, crate::word_as(location), crate::word_as(space)));
            }
            let world = local(0x64);
            let source = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, location));
            copy_words(e, world, source, 4);
            let point = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, world));
            let at_origin = typed_call!(crate::cell_refs::FAMILY, 0x0043_90c0, crate::cell_refs::multiboundmarkerdata::multi_bound_marker_data_extents_equal(e, crate::word_as(point), crate::word_as(ZERO_POINT))).into_ret().bool();
            if at_origin
                || typed_call!(crate::ai::FAMILY, 0x009a_02a0, crate::ai::combat_behavior::combat_state_check_movement(e, crate::word_as(this), crate::word_as(world), crate::word_as(1u32), crate::word_as(near_flag as u32))).into_ret().bool()
            {
                let mut movement_cost = 0.0f32;
                if e.mem.u8(LOCATION_TYPE_TABLE + 1 + 8 * kind) != 0 {
                    let mine = local(0x78);
                    typed_call!(crate::cell_refs::FAMILY, 0x0057_5650, crate::cell_refs::operations::tes_object_refr_get_world_location(e, crate::word_as(attacker), crate::word_as(mine)));
                    let controller = state_controller(e, this);
                    movement_cost = typed_call!(crate::ai::FAMILY, 0x0097_acb0, crate::ai::process_actions::combat_action_get_movement_cost(e, crate::word_as(controller), crate::word_as(mine), crate::word_as(world))).into_ret().f32();
                }
                let cost_bits = x87_quiet_bits(movement_cost.to_bits());
                typed_call!(crate::ai::FAMILY, 0x0099_5980, crate::ai::components::combatplanner_update_stride(e, crate::word_as(planner), crate::word_as(kind), crate::word_as(location), crate::word_as(cost_bits)));
                if e.mem.u32(cover + 0x68) != 0 {
                    typed_call!(crate::ai::FAMILY, 0x0099_59c0, crate::ai::components::combatplanner_update_stride_2(e, crate::word_as(planner), crate::word_as(kind), crate::word_as(cover)));
                } else if cover != 0 {
                    typed_call!(crate::pathing::FAMILY, 0x006d_3370, crate::pathing::pathfind_cover_objects::combat_cover_location_scalar_deleting_dtor(e, crate::word_as(cover), crate::word_as(1u32)));
                }
                return true;
            }
        }
        typed_call!(crate::draw_f::FAMILY, 0x0040_1030, crate::draw_f::memory::operator_delete(e, crate::word_as(location)));
        if cover != 0 {
            typed_call!(crate::pathing::FAMILY, 0x006d_3370, crate::pathing::pathfind_cover_objects::combat_cover_location_scalar_deleting_dtor(e, crate::word_as(cover), crate::word_as(1u32)));
        }
        let unreachable = constant_bits(e, MAX_FLOAT);
        typed_call!(crate::ai::FAMILY, 0x0099_5980, crate::ai::components::combatplanner_update_stride(e, crate::word_as(planner), crate::word_as(kind), crate::word_as(0u32), crate::word_as(unreachable)));
        false
    })
}

/// What the kind switch of `0099ac20` works on: the new location and cover
/// location, the attacker, target and group, and two of its locals (a point
/// at `EBP-0x48`, a `BGSWorldLocation` at `EBP-0x3c`).
struct FindContext {
    kind: u32,
    location: Ptr<CombatLocation>,
    cover: u32,
    attacker: u32,
    target: u32,
    group: u32,
    point: u32,
    world_location: u32,
}

/// The kind switch of `0099ac20` (its jump table at `0099b4dc`, indices at
/// `0099b508`); returns whether a location was found.
fn find_location_of_kind(e: &mut Engine, this: Ptr<CombatState>, context: FindContext) -> bool {
    let FindContext {
        kind,
        location,
        cover,
        attacker,
        target,
        group,
        point,
        world_location,
    } = context;
    let search_info = this.at(CombatState::CoverSearchInfo).addr();
    match kind {
        0 | 1 => {
            if target == 0 {
                return false;
            }
            if typed_call!(
                crate::ai::FAMILY,
                0x0097_ee90,
                crate::ai::run_0097ee60::fn_0097ee90(e, crate::word_as(this))
            )
            .into_ret()
            .bool()
            {
                if !typed_call!(
                    crate::dispatch::FAMILY,
                    0x0097_fd40,
                    crate::dispatch::forward::combatcontroller_forward(e, crate::word_as(this))
                )
                .into_ret()
                .bool()
                {
                    e.inline_helper()
                        .call(0x0099_7400, &args![location, target]);
                    return true;
                }
                false
            } else {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0097_ede0,
                    crate::forms::actor_forms::bgsworldlocation_initialize_count(
                        e,
                        crate::word_as(world_location)
                    )
                );
                if typed_call!(
                    crate::ai::FAMILY,
                    0x0098_90e0,
                    crate::ai::combat_roster::last_detected_location(
                        e,
                        crate::word_as(group),
                        crate::word_as(target),
                        crate::word_as(world_location)
                    )
                )
                .into_ret()
                .bool()
                {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0097_ee60,
                        crate::ai::process_tasks::get_count(
                            e,
                            crate::word_as(location),
                            crate::word_as(world_location)
                        )
                    );
                    return true;
                }
                false
            }
        }
        2 | 4 | 5 => {
            let controller = state_controller(e, this);
            let weapon = e.call(0x0070_31c0, &args![controller]).u32();
            typed_call!(
                crate::ai::FAMILY,
                0x0099_b8e0,
                crate::ai::combatstate::fn_0099b8e0(
                    e,
                    crate::word_as(this),
                    crate::word_as(weapon),
                    crate::word_as(Ptr::<()>::new(search_info)),
                    crate::word_as(cover),
                    crate::word_as(location.addr()),
                    crate::word_as(kind)
                )
            )
            .into_ret()
            .bool()
        }
        3 => {
            let distance = constant_bits(e, DODGE_DISTANCE);
            let distance2 = constant_bits(e, DODGE_DISTANCE);
            typed_call!(
                crate::ai::FAMILY,
                0x0099_e190,
                crate::ai::combatstate::combat_state_find_best_dodge_location(
                    e,
                    crate::word_as(this),
                    crate::word_as(location),
                    crate::word_as(3u32),
                    crate::word_as(0xfu32),
                    crate::word_as(distance2),
                    crate::word_as(distance)
                )
            )
            .into_ret()
            .bool()
        }
        6 => {
            let location_target = e.get(this, CombatState::pLocationTarget);
            if location_target != 0 && e.mem.u8(location_target) == 0 {
                let location_target = e.get(this, CombatState::pLocationTarget);
                let spot = typed_call!(
                    leaf::FAMILY,
                    0x0068_15c0,
                    leaf::same_word(e, location_target + 8)
                );
                typed_call!(
                    crate::ai::FAMILY,
                    0x0099_d030,
                    crate::ai::combat_decisions::find_available_cover(
                        e,
                        crate::word_as(this),
                        crate::word_as(search_info),
                        crate::word_as(cover),
                        crate::word_as(location),
                        crate::word_as(kind),
                        crate::word_as(spot),
                        crate::word_as(0.0f32.to_bits()),
                        crate::word_as(0u32)
                    )
                )
                .into_ret()
                .bool()
            } else if self::target(e, this) != 0 {
                let target = self::target(e, this);
                let source = e.vcall(target, 0x1f4, &args![]).u32();
                copy_words(e, point, source, 3);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0099_d030,
                    crate::ai::combat_decisions::find_available_cover(
                        e,
                        crate::word_as(this),
                        crate::word_as(search_info),
                        crate::word_as(cover),
                        crate::word_as(location),
                        crate::word_as(kind),
                        crate::word_as(point),
                        crate::word_as(0.0f32.to_bits()),
                        crate::word_as(0u32)
                    )
                )
                .into_ret()
                .bool()
            } else {
                false
            }
        }
        7..=9 | 0x10 => {
            if e.get(this, CombatState::pLocationTarget) == 0 {
                return false;
            }
            if kind == 8
                && typed_call!(
                    crate::forms::FAMILY,
                    0x0046_1580,
                    crate::forms::methods::tesdatahandler_get_offset(
                        e,
                        crate::word_as(this),
                        crate::word_as(1u32.wrapping_shl(kind))
                    )
                )
                .into_ret()
                .bool()
            {
                return false;
            }
            let location_target = e.get(this, CombatState::pLocationTarget);
            if e.mem.u32(location_target + 4) != 0 {
                let location_target = e.get(this, CombatState::pLocationTarget);
                let reference = e.mem.u32(location_target + 4);
                e.inline_helper()
                    .call(0x0099_7400, &args![location, reference]);
                let location_target = e.get(this, CombatState::pLocationTarget);
                let object = e.mem.u32(location_target + 4);
                if e.vcall(object, 0x100, &args![]).bool() {
                    let location_target = e.get(this, CombatState::pLocationTarget);
                    let reference = e.mem.u32(location_target + 4);
                    let theirs = typed_call!(
                        crate::ai::FAMILY,
                        0x008b_e1b0,
                        crate::ai::actor_p6b::radius(e, crate::word_as(reference))
                    )
                    .into_ret()
                    .f64();
                    let mine = typed_call!(
                        crate::ai::FAMILY,
                        0x008b_e1b0,
                        crate::ai::actor_p6b::radius(e, crate::word_as(attacker))
                    )
                    .into_ret()
                    .f64();
                    let sum = (mine + theirs) as f32;
                    typed_call!(
                        crate::magic::FAMILY,
                        0x0081_9a50,
                        crate::magic::magic_fog_projectile::fn_00819a50(
                            e,
                            crate::word_as(location),
                            crate::word_as(x87_quiet_bits(sum.to_bits()))
                        )
                    );
                }
            } else {
                let location_target = e.get(this, CombatState::pLocationTarget);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0097_ee60,
                    crate::ai::process_tasks::get_count(
                        e,
                        crate::word_as(location),
                        crate::word_as(location_target + 8)
                    )
                );
            }
            let location_target = e.get(this, CombatState::pLocationTarget);
            let radius = x87_quiet_bits(e.mem.u32(location_target + 0x18));
            typed_call!(
                crate::magic::FAMILY,
                0x0081_9a50,
                crate::magic::magic_fog_projectile::fn_00819a50(
                    e,
                    crate::word_as(location),
                    crate::word_as(radius)
                )
            );
            true
        }
        10 | 0xc => typed_call!(
            crate::ai::FAMILY,
            0x0099_ebe0,
            crate::ai::combat_coordination::combat_state_find_best_flee_location(
                e,
                crate::word_as(this),
                crate::word_as(cover),
                crate::word_as(location),
                crate::word_as(kind)
            )
        )
        .into_ret()
        .bool(),
        0xb => {
            let weapon = e.mem.u32(member(this, 0x18));
            typed_call!(
                crate::ai::FAMILY,
                0x0099_b5a0,
                crate::ai::combatstate::fn_0099b5a0(
                    e,
                    crate::word_as(this),
                    crate::word_as(location),
                    crate::word_as(member(this, 0x76)),
                    crate::word_as(weapon)
                )
            )
            .into_ret()
            .bool()
        }
        0xd => typed_call!(
            crate::ai::FAMILY,
            0x0099_f480,
            crate::ai::combat_coordination::combat_state_find_los_location(
                e,
                crate::word_as(this),
                crate::word_as(location),
                crate::word_as(kind)
            )
        )
        .into_ret()
        .bool(),
        0xe => {
            typed_call!(
                crate::ai::FAMILY,
                0x0099_b540,
                crate::ai::methods::combatstate_clear_i_flags(
                    e,
                    crate::word_as(location),
                    crate::word_as(1u32),
                    crate::word_as(1u8)
                )
            );
            true
        }
        0xf => {
            let spot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, location));
            let controller = state_controller(e, this);
            let group = typed_call!(
                crate::forms::FAMILY,
                0x004f_b070,
                crate::forms::bgs_explosion::word_at_80(e, crate::word_as(controller))
            )
            .into_ret()
            .u32();
            let search = typed_call!(
                crate::ai::FAMILY,
                0x0098_bc00,
                crate::ai::combat_coordination::combat_group_find_search_location(
                    e,
                    crate::word_as(group),
                    crate::word_as(attacker),
                    crate::word_as(0x32u32),
                    crate::word_as(spot)
                )
            )
            .addr();
            let mut found = false;
            if search != 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0097_ee60,
                    crate::ai::process_tasks::get_count(
                        e,
                        crate::word_as(location),
                        crate::word_as(search)
                    )
                );
                found = true;
            } else {
                let own = typed_call!(
                    crate::ai::FAMILY,
                    0x0097_b940,
                    crate::ai::methods::combatactions_get(e, crate::word_as(location))
                )
                .addr();
                if typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_9090,
                    crate::cell_refs::operations::multi_bound_marker_data_differs(
                        e,
                        crate::word_as(own),
                        crate::word_as(ZERO_POINT)
                    )
                )
                .into_ret()
                .bool()
                {
                    found = true;
                }
            }
            if found {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0099_b540,
                    crate::ai::methods::combatstate_clear_i_flags(
                        e,
                        crate::word_as(location),
                        crate::word_as(2u32),
                        crate::word_as(1u8)
                    )
                );
            }
            found
        }
        0x11..=0x15 => {
            let item = typed_call!(
                crate::ai::FAMILY,
                0x0097_cfc0,
                crate::ai::components::combatactions_get_stride_3(
                    e,
                    crate::word_as(this),
                    crate::word_as(kind - 0x11)
                )
            )
            .into_ret()
            .u32();
            if item == 0 || e.mem.u32(item) == 0 {
                return false;
            }
            let reference = e.mem.u32(item);
            e.inline_helper()
                .call(0x0099_7400, &args![location, reference]);
            let reference = e.mem.u32(item);
            let size = typed_call!(
                crate::refr_3d::FAMILY,
                0x0057_1600,
                crate::refr_3d::set_3d::tes_object_refr_get_model_bound_size(
                    e,
                    crate::word_as(reference)
                )
            )
            .into_ret()
            .f64();
            let reach = typed_call!(
                crate::ai::FAMILY,
                0x008b_e420,
                crate::ai::actor_p6b::forward_length(e, crate::word_as(attacker))
            )
            .into_ret()
            .f64();
            let sum = reach + size;
            let extra = setting_value(e, 0x011c_f914);
            let radius = (extra as f64 + sum) as f32;
            typed_call!(
                crate::magic::FAMILY,
                0x0081_9a50,
                crate::magic::magic_fog_projectile::fn_00819a50(
                    e,
                    crate::word_as(location),
                    crate::word_as(x87_quiet_bits(radius.to_bits()))
                )
            );
            typed_call!(
                crate::ai::FAMILY,
                0x0099_b540,
                crate::ai::methods::combatstate_clear_i_flags(
                    e,
                    crate::word_as(location),
                    crate::word_as(2u32),
                    crate::word_as(1u8)
                )
            );
            true
        }
        _ => {
            e.call(0x005b_5e40, &args![INVALID_LOCATION_TYPE_MESSAGE, kind]);
            false
        }
    }
}

/// Stack frame of `0099b5a0`; a local at `EBP - k` is at
/// `frame + GRENADE_FRAME - k`.
const GRENADE_FRAME: u32 = 0x68;

// Typed from 0099b5a0
/// Looks for a spot to throw `weapon`'s projectile at: with a projectile
/// (`00525a90` on the weapon) and a target, tries first the target's group
/// location in the attacker's space, then the last seen location (seen
/// within 10 s); a spot qualifies when it is within the projectile's range
/// (`009a7f00`) but not closer than 256 units (`65536` squared), the combat
/// manager accepts the projectile there (`00992720`), the arc reaches it
/// (`CombatUtilities::CheckProjectileArc`, arc flag in `high_arc`) and, for a
/// projectile with an explosion, the manager also accepts it at the flight
/// time (`CombatUtilities::ComputeProjectileTime`). The spot becomes `out`
/// (`0099b8b0`).
pub fn fn_0099b5a0(
    e: &mut Engine,
    this: Ptr<CombatState>,
    out: Ptr<CombatLocation>,
    high_arc: u32,
    weapon: u32,
) -> bool {
    if weapon == 0 {
        return false;
    }
    let attacker = attacker(e, this);
    if e.call(0x0052_5a90, &args![weapon, attacker]).u32() == 0 {
        return false;
    }
    let attacker = self::attacker(e, this);
    let target = target(e, this);
    if target == 0 {
        return false;
    }
    e.with_stack(GRENADE_FRAME, |e, frame| {
        let local = |k: u32| frame.addr() + GRENADE_FRAME - k;
        let projectile = e.call(0x0052_5a90, &args![weapon, attacker]).u32();
        let range = typed_call!(
            crate::ai::FAMILY,
            0x009a_7f00,
            crate::ai::combat_utilities::los::compute_projectile_max_range(
                e,
                crate::word_as(projectile),
                crate::word_as(0.0f32.to_bits())
            )
        )
        .into_ret()
        .f32();
        let origin = local(0x18);
        typed_call!(
            crate::ai::FAMILY,
            0x009a_8050,
            crate::ai::combat_utilities::projection::get_attacker_firing_location(
                e,
                crate::word_as(origin),
                crate::word_as(attacker)
            )
        );
        let spot = local(0x48);
        for attempt in 0u32..2 {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, spot));
            if attempt == 0 {
                let world = local(0x5c);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0097_ede0,
                    crate::forms::actor_forms::bgsworldlocation_initialize_count(
                        e,
                        crate::word_as(world)
                    )
                );
                let controller = state_controller(e, this);
                let group = typed_call!(
                    crate::forms::FAMILY,
                    0x004f_b070,
                    crate::forms::bgs_explosion::word_at_80(e, crate::word_as(controller))
                )
                .into_ret()
                .u32();
                if !typed_call!(
                    crate::ai::FAMILY,
                    0x0098_90e0,
                    crate::ai::combat_roster::last_detected_location(
                        e,
                        crate::word_as(group),
                        crate::word_as(target),
                        crate::word_as(world)
                    )
                )
                .into_ret()
                .bool()
                {
                    continue;
                }
                let space = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, world));
                if space
                    != typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0057_5ca0,
                        crate::cell_refs::components::tes_object_refr_get_space(
                            e,
                            crate::word_as(attacker)
                        )
                    )
                    .into_ret()
                    .u32()
                {
                    continue;
                }
                let source = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, world));
                copy_words(e, spot, source, 3);
            } else {
                let elapsed = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_5e00,
                    crate::cell_refs::reference_updates::extradataobjects_query(
                        e,
                        crate::word_as(member(this, 0x98))
                    )
                )
                .into_ret()
                .f64();
                let limit: f64 = e.global(TEN_DOUBLE);
                if elapsed > limit {
                    continue;
                }
                copy_words(e, spot, member(this, 0x84), 3);
            }
            let offset = typed_call!(
                crate::ai::FAMILY,
                0x009a_8460,
                crate::ai::combat_utilities::projection::get_target_firing_z_offset(
                    e,
                    crate::word_as(target),
                    crate::word_as(2u32),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .f64();
            let z = e.mem.f32(spot + 8);
            e.mem
                .set_f32(spot + 8, (x87_step(offset) + z as f64).single());
            let difference = local(0x2c);
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(spot),
                    crate::word_as(difference),
                    crate::word_as(origin)
                )
            );
            let distance = typed_call!(
                crate::pathing::FAMILY,
                0x0059_5c80,
                crate::pathing::point::length_xy_squared(e, crate::word_as(difference))
            )
            .into_ret()
            .f32();
            if distance as f64 > (x87_step(range as f64) * range as f64).value() {
                continue;
            }
            let closest: f64 = e.global(SIXTY_FIVE_THOUSAND_DOUBLE);
            if (distance as f64) < closest {
                continue;
            }
            let explosion = typed_call!(
                crate::forms::FAMILY,
                0x004f_d3c0,
                crate::forms::fields::read_u32_at_84(e, crate::word_as(projectile))
            )
            .into_ret()
            .u32();
            let manager: u32 = e.global(COMBAT_MANAGER);
            if explosion != 0
                && !typed_call!(
                    crate::ai::FAMILY,
                    0x0099_2720,
                    crate::ai::combat_decisions::check_explosion(
                        e,
                        crate::word_as(manager),
                        crate::word_as(attacker),
                        crate::word_as(explosion),
                        crate::word_as(spot),
                        crate::word_as(0.0f32.to_bits())
                    )
                )
                .into_ret()
                .bool()
            {
                continue;
            }
            let landing = local(0x3c);
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, landing));
            let minus_one = constant_bits(e, MINUS_ONE);
            let (ox, oy, oz) = (
                e.mem.u32(origin),
                e.mem.u32(origin + 4),
                e.mem.u32(origin + 8),
            );
            let (sx, sy, sz) = (e.mem.u32(spot), e.mem.u32(spot + 4), e.mem.u32(spot + 8));
            let (zx, zy, zz) = (
                e.global::<u32>(ZERO_POINT),
                e.global::<u32>(ZERO_POINT + 4),
                e.global::<u32>(ZERO_POINT + 8),
            );
            let reaches = e
                .call(
                    0x009a_7670,
                    &args![
                        attacker, target, projectile, ox, oy, oz, sx, sy, sz, zx, zy, zz, high_arc,
                        landing, minus_one
                    ],
                )
                .bool();
            if !reaches {
                continue;
            }
            if explosion != 0 {
                let arc = e.mem.u8(high_arc) as u32;
                let (ox, oy, oz) = (
                    e.mem.u32(origin),
                    e.mem.u32(origin + 4),
                    e.mem.u32(origin + 8),
                );
                let (sx, sy, sz) = (e.mem.u32(spot), e.mem.u32(spot + 4), e.mem.u32(spot + 8));
                let time = e
                    .call(
                        0x009a_7e00,
                        &args![projectile, ox, oy, oz, sx, sy, sz, arc, 0.0f32.to_bits()],
                    )
                    .f32();
                let manager: u32 = e.global(COMBAT_MANAGER);
                if !typed_call!(
                    crate::ai::FAMILY,
                    0x0099_2720,
                    crate::ai::combat_decisions::check_explosion(
                        e,
                        crate::word_as(manager),
                        crate::word_as(attacker),
                        crate::word_as(explosion),
                        crate::word_as(spot),
                        crate::word_as(x87_quiet_bits(time.to_bits()))
                    )
                )
                .into_ret()
                .bool()
                {
                    continue;
                }
            }
            typed_call!(
                crate::ai::FAMILY,
                0x0099_b8b0,
                crate::ai::lifecycle::combatstate_set_location(
                    e,
                    crate::word_as(out),
                    crate::word_as(spot),
                    crate::word_as(0u32)
                )
            );
            return true;
        }
        false
    })
}

/// `512.0` (`float`).
const FIVE_HUNDRED_TWELVE: u32 = 0x0102_31a0;
/// `2048.0` (`float`).
const TWO_THOUSAND_FORTY_EIGHT: u32 = 0x0101_8bfc;
/// `10000.0` (`float`).
const TEN_THOUSAND: u32 = 0x0102_2958;
/// `4096.0` (`float`).
const FOUR_THOUSAND_NINETY_SIX: u32 = 0x0101_7a3c;
/// `2.0` (`double`).
const TWO_DOUBLE: u32 = 0x0101_1590;
/// `1000.0` (`double`).
const THOUSAND_DOUBLE: u32 = 0x0101_7b70;
/// `3.0` (`double`).
const THREE_DOUBLE: u32 = 0x0102_1928;
/// `-1.0` (`double`).
const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
/// `256.0` (`float`).
const TWO_HUNDRED_FIFTY_SIX: u32 = 0x0103_2adc;
/// The object `00483710` is called on around the cover search (a byte at
/// `011f1a61`).
const COVER_SEARCH_TOGGLE: u32 = 0x011f_1a61;
/// The object at `011f6394` whose +0x14 word (`00825c00`) the cover search
/// compares cover time stamps with, in milliseconds.
const TIMER_OBJECT_011F6394: u32 = 0x011f_6394;
/// Stack frame of `0099b8e0`; a local at `EBP - k` is at
/// `frame + COVER_SEARCH_FRAME - k`.
const COVER_SEARCH_FRAME: u32 = 0x1e0;

// Typed from 0099b8e0
/// Searches cover for location `kind` (2, 4, 5, 10 or 12) against the
/// target (inside `00483710` on `011f1a61`): the weapon's optimal ranges
/// (`CombatUtilities::ComputeOptimalWeaponRanges`, scaled by the setting at
/// `011ce3f0` and limited by `0040ebd0`) and the kind's parameters give the
/// search; the current cover location is kept when it still passes
/// `0099c230`; otherwise a `PathingRequestCover` (built from the attacker's
/// or the location target's position, the search centre and the kind's
/// flags) fills `search_info`'s cover locations (`006d62e0`) and the first one
/// that passes `0099c230` (skipping ones used in the last 3 s) becomes the
/// cover location. Returns whether a location was found.
pub fn fn_0099b8e0(
    e: &mut Engine,
    this: Ptr<CombatState>,
    weapon: u32,
    search_info: Ptr<CombatCoverSearchInfo>,
    cover: u32,
    location: u32,
    kind: u32,
) -> bool {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(COVER_SEARCH_TOGGLE))
    );
    let search_radius = x87_quiet(e.global::<f32>(FIVE_HUNDRED_TWELVE));
    let mut distance = x87_quiet(e.global::<f32>(TWO_THOUSAND_FORTY_EIGHT));
    let attacker = attacker(e, this);
    let target = target(e, this);
    if target == 0 {
        return false;
    }
    e.with_stack(COVER_SEARCH_FRAME, |e, frame| {
        let local = |k: u32| frame.addr() + COVER_SEARCH_FRAME - k;
        let (minimum, range, maximum) = (local(0x30), local(0x3c), local(0x70));
        e.mem.set_f32(minimum, 0.0);
        let mut half_base = x87_quiet(e.global::<f32>(FIVE_HUNDRED_TWELVE));
        let value = x87_quiet(e.global::<f32>(TWO_THOUSAND_FORTY_EIGHT));
        e.mem.set_f32(range, value);
        let value = x87_quiet(e.global::<f32>(TWO_THOUSAND_FORTY_EIGHT));
        e.mem.set_f32(maximum, value);
        let controller = state_controller(e, this);
        typed_call!(
            crate::ai::FAMILY,
            0x009a_9180,
            crate::ai::combat_utilities::sectors::combat_utilities_compute_optimal_weapon_ranges(
                e,
                crate::word_as(controller),
                crate::word_as(weapon),
                crate::word_as(minimum),
                crate::word_as(range),
                crate::word_as(maximum)
            )
        );
        let scale = setting_value_address(e, 0x011c_e3f0);
        let scaled = (e.mem.f32(range) as f64 * e.mem.f32(scale) as f64) as f32;
        e.mem.set_f32(range, scaled);
        let upper = x87_quiet_bits(e.mem.u32(maximum));
        let lower = x87_quiet_bits(e.mem.u32(range));
        let limited = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_ebd0,
            crate::draw_f::helpers::float_min(e, crate::word_as(lower), crate::word_as(upper))
        )
        .into_ret()
        .f32();
        e.mem.set_f32(range, limited);
        let mut flag_006e4380 = 0u8;
        let mut flag_006e43a0 = 0u8;
        let mut flag_006e43c0 = 0u8;
        let mut flag_006e43e0 = 0u8;
        match kind {
            2 => {
                let controller = state_controller(e, this);
                let plan = typed_call!(
                    crate::ai::FAMILY,
                    0x0098_0070,
                    crate::ai::fields::combatcontroller_read_u32_at_f4(
                        e,
                        crate::word_as(controller)
                    )
                )
                .into_ret()
                .u32();
                distance = typed_call!(
                    crate::ai::FAMILY,
                    0x004a_7bd0,
                    crate::ai::records::virtual_actor_path_handler_get_distance_traveled(
                        e,
                        crate::word_as(plan)
                    )
                )
                .into_ret()
                .f32();
            }
            4 => {
                flag_006e43e0 = 1;
                flag_006e4380 = 1;
            }
            5 => {
                distance = x87_quiet(e.global::<f32>(FOUR_THOUSAND_NINETY_SIX));
                let value = x87_quiet(e.global::<f32>(TEN_THOUSAND));
                e.mem.set_f32(range, value);
                flag_006e43e0 = 1;
                flag_006e43a0 = 1;
                flag_006e43c0 = 1;
            }
            10 => {
                let value = x87_quiet(e.global::<f32>(TEN_THOUSAND));
                e.mem.set_f32(range, value);
                flag_006e43e0 = 1;
            }
            12 => {
                half_base = x87_quiet(setting_value(e, 0x011c_ed34));
                distance = x87_quiet(setting_value(e, 0x011c_f8d4));
                let value = x87_quiet(e.global::<f32>(TEN_THOUSAND));
                e.mem.set_f32(range, value);
                flag_006e43a0 = 1;
                flag_006e43c0 = 1;
                flag_006e43e0 = 1;
            }
            _ => {}
        }

        let state = local(0x168);
        e.mem.set_u32(state, 0);
        let found_distance = local(0x38);
        e.mem.set_f32(found_distance, 0.0);
        if e.mem.u32(cover + 0x68) != 0 {
            let key = e.mem.u32(cover + 0x68);
            e.set(
                search_info,
                CombatCoverSearchInfo::iPreviousCoverLocationKey,
                key,
            );
            e.set(search_info, CombatCoverSearchInfo::ePreviousCoverState, 0);
            if kind == e.mem.u32(cover + 4) {
                let two: f64 = e.global(TWO_DOUBLE);
                let half = (half_base as f64 / two) as f32;
                let key = e.mem.u32(cover + 0x68);
                let keeps = typed_call!(
                    crate::ai::FAMILY,
                    0x0099_c230,
                    crate::ai::combatstate::fn_0099c230(
                        e,
                        crate::word_as(this),
                        CoverCheck {
                            cover_location: cover + 0x14,
                            out: location,
                            reservation: cover + 0x70,
                            search_point: cover + 8,
                            key,
                            current_key: key,
                            kind,
                            attacker,
                            target,
                            minimum_distance: x87_quiet(half),
                            maximum_distance: x87_quiet(e.mem.f32(range)),
                            state,
                            distance: found_distance,
                            flag_006e43e0,
                        }
                    )
                )
                .into_ret()
                .bool();
                if keeps {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0054_07b0,
                        crate::cell_refs::fields::tesland_write_u8(
                            e,
                            crate::word_as(cover),
                            crate::word_as(0u32)
                        )
                    );
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0048_3710,
                        crate::dispatch::refs::nothing_1(e, crate::word_as(COVER_SEARCH_TOGGLE))
                    );
                    return true;
                }
                let previous = e.mem.u32(state);
                e.set(
                    search_info,
                    CombatCoverSearchInfo::ePreviousCoverState,
                    previous,
                );
            } else {
                e.set(search_info, CombatCoverSearchInfo::ePreviousCoverState, 0xf);
            }
        } else {
            e.set(
                search_info,
                CombatCoverSearchInfo::iPreviousCoverLocationKey,
                0,
            );
        }

        let origin = local(0x18);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, origin));
        let location_target = e.get(this, CombatState::pLocationTarget);
        let near_location_target = location_target != 0 && {
            let target_kind = e.mem.u8(e.get(this, CombatState::pLocationTarget));
            target_kind == 1 || e.mem.u8(e.get(this, CombatState::pLocationTarget)) == 2
        };
        if near_location_target {
            let location_target = e.get(this, CombatState::pLocationTarget);
            let source = typed_call!(
                leaf::FAMILY,
                0x0068_15c0,
                leaf::same_word(e, location_target + 8)
            );
            copy_words(e, origin, source, 3);
            distance = typed_call!(
                crate::ai::FAMILY,
                0x009a_0b00,
                crate::ai::operations::combat_state_get_location_target_distance(
                    e,
                    crate::word_as(this)
                )
            )
            .into_ret()
            .f32();
        } else {
            let source = e.vcall(attacker, 0x1f4, &args![]).u32();
            copy_words(e, origin, source, 3);
        }

        let request = local(0x164);
        typed_call!(
            crate::pathing::FAMILY,
            0x006e_4080,
            crate::pathing::cover_request::cover_request_new(e, crate::word_as(request))
        );
        let pathing_location = local(0x6c);
        e.call(0x006d_ce10, &args![pathing_location, origin, attacker]);
        typed_call!(
            crate::pathing::FAMILY,
            0x006d_3ac0,
            crate::pathing::pathfind_array_entries::set_origin(
                e,
                crate::word_as(request),
                crate::word_as(pathing_location)
            )
        );
        let info = search_info.addr();
        if kind == 5 {
            let (group_point, member_point) = (local(0x198), local(0x17c));
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, group_point));
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, member_point));
            let controller = state_controller(e, this);
            let group = typed_call!(
                crate::forms::FAMILY,
                0x004f_b070,
                crate::forms::bgs_explosion::word_at_80(e, crate::word_as(controller))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::ai::FAMILY,
                0x0098_9eb0,
                crate::ai::combat_roster::target_bounds_center(
                    e,
                    crate::word_as(group),
                    crate::word_as(group_point)
                )
            );
            let controller = state_controller(e, this);
            let group = typed_call!(
                crate::forms::FAMILY,
                0x004f_b070,
                crate::forms::bgs_explosion::word_at_80(e, crate::word_as(controller))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::ai::FAMILY,
                0x0098_9e20,
                crate::ai::combat_roster::member_bounds_center(
                    e,
                    crate::word_as(group),
                    crate::word_as(member_point)
                )
            );
            copy_words(e, info, group_point, 3);
            let direction = local(0x18c);
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(member_point),
                    crate::word_as(direction),
                    crate::word_as(group_point)
                )
            );
            typed_call!(
                crate::pathing::FAMILY,
                0x006e_4400,
                crate::pathing::cover_request::set_projection_vector(
                    e,
                    crate::word_as(request),
                    crate::word_as(direction)
                )
            );
        } else {
            let elapsed = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_5e00,
                crate::cell_refs::reference_updates::extradataobjects_query(
                    e,
                    crate::word_as(member(this, 0x98))
                )
            )
            .into_ret()
            .f64();
            let limit = setting_value(e, 0x011c_f6cc);
            let seen = limit as f64 > elapsed;
            e.set(
                search_info,
                CombatCoverSearchInfo::bUsedLastSeenLocation,
                seen as u8,
            );
            if e.get(search_info, CombatCoverSearchInfo::bUsedLastSeenLocation) != 0 {
                copy_words(e, info, member(this, 0x84), 3);
            } else {
                let source = e.vcall(target, 0x1f4, &args![]).u32();
                copy_words(e, info, source, 3);
            }
        }
        typed_call!(
            crate::pathing::FAMILY,
            0x006d_ad40,
            crate::pathing::pathfind_misc::copy_point_to_b0(
                e,
                crate::word_as(request),
                crate::word_as(info)
            )
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x006e_4340,
            crate::pathing::cover_request::set_max_height_change(
                e,
                crate::word_as(request),
                crate::word_as(x87_quiet_bits(search_radius.to_bits()))
            )
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x006e_4320,
            crate::pathing::cover_request::set_max_cover_distance(
                e,
                crate::word_as(request),
                crate::word_as(x87_quiet_bits(distance.to_bits()))
            )
        );
        typed_call!(
            crate::magic::FAMILY,
            0x0040_30d0,
            crate::magic::alchemy_item::set_consumption_sound(
                e,
                crate::word_as(request),
                crate::word_as(200u32)
            )
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x006e_4380,
            crate::pathing::cover_request::set_find_behind_target(
                e,
                crate::word_as(request),
                crate::word_as(flag_006e4380 as u32)
            )
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x006e_43a0,
            crate::pathing::cover_request::set_sort_farthest_first(
                e,
                crate::word_as(request),
                crate::word_as(flag_006e43a0 as u32)
            )
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x006e_43c0,
            crate::pathing::cover_request::set_sort_distance_from_target(
                e,
                crate::word_as(request),
                crate::word_as(flag_006e43c0 as u32)
            )
        );
        let controller = state_controller(e, this);
        let height = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_36e0,
            crate::cell_refs::tes::fn_004536e0(e, crate::word_as(controller))
        )
        .into_ret()
        .f32();
        typed_call!(
            crate::forms::FAMILY,
            0x0051_b840,
            crate::forms::fallout_shared::set_float_6c(
                e,
                crate::word_as(request),
                crate::word_as(height.to_bits())
            )
        );
        let controller = state_controller(e, this);
        let sneak_height = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_3700,
            crate::cell_refs::tes::fn_00453700(e, crate::word_as(controller))
        )
        .into_ret()
        .f32();
        typed_call!(
            crate::forms::FAMILY,
            0x0050_76c0,
            crate::forms::unplaced_a_004::set_float_c0(
                e,
                crate::word_as(request),
                crate::word_as(sneak_height.to_bits())
            )
        );
        let controller = state_controller(e, this);
        let can_sneak = typed_call!(
            crate::ai::FAMILY,
            0x0099_8a30,
            crate::ai::fields::combatstate_read_u8_at_d4(e, crate::word_as(controller))
        )
        .into_ret()
        .u8();
        typed_call!(
            crate::animation::FAMILY,
            0x008e_eaa0,
            crate::animation::bs_group::animation_skip_update(
                e,
                crate::word_as(request),
                crate::word_as(can_sneak as u32)
            )
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x006e_43e0,
            crate::pathing::cover_request::set_hide_cover(
                e,
                crate::word_as(request),
                crate::word_as(flag_006e43e0 as u32)
            )
        );
        e.mem.set_u32(cover + 4, kind);
        copy_words(e, cover + 8, info, 3);
        let now = game_time_bits(e);
        let stamp = time_stamp_word(e, now);
        e.set(search_info, CombatCoverSearchInfo::fTimeStamp, stamp);
        copy_words(e, info + 0xc, origin, 3);
        e.set(
            search_info,
            CombatCoverSearchInfo::fRadius,
            x87_quiet(distance),
        );
        let locations = info + 0x20;
        typed_call!(
            crate::pathing::FAMILY,
            0x006d_bde0,
            crate::pathing::arrays::clear_54(e, crate::word_as(locations), crate::word_as(0u32))
        );
        if typed_call!(
            crate::pathing::FAMILY,
            0x006d_62e0,
            crate::pathing::pathfind_paths::fn_006d62e0(
                e,
                crate::word_as(request),
                crate::word_as(locations)
            )
        )
        .into_ret()
        .u32()
            != 0
        {
            let manager: u32 = e.global(COMBAT_MANAGER);
            let cover_map = typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(manager))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::dispatch::FAMILY,
                0x0099_c210,
                crate::dispatch::forward::combatstate_forward_to_member(
                    e,
                    crate::word_as(cover_map)
                )
            );
            let mut index = 0u32;
            while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, locations)) {
                let entry = typed_call!(
                    crate::ai::FAMILY,
                    0x0090_52c0,
                    crate::ai::methods::highprocess_get_offset(
                        e,
                        crate::word_as(locations),
                        crate::word_as(index)
                    )
                )
                .addr();
                let entry_state = local(0x1a4);
                e.mem.set_u32(entry_state, 0);
                let entry_distance = local(0x1a8);
                e.mem.set_f32(entry_distance, 0.0);
                let key = typed_call!(
                    crate::pathing::FAMILY,
                    0x006e_4570,
                    crate::pathing::cover_request::cover_location_key(e, crate::word_as(entry))
                )
                .into_ret()
                .u32();
                if key == e.mem.u32(cover + 0x68) {
                    let previous = e.mem.u8(state);
                    e.mem.set_u8(entry + 0x52, previous);
                    index += 1;
                    continue;
                }
                let moved = typed_call!(
                    crate::pathing::FAMILY,
                    0x006e_4740,
                    crate::pathing::cover_request::cover_owner_word(e, crate::word_as(entry))
                )
                .into_ret()
                .u32();
                if moved != 0 {
                    let now = typed_call!(
                        crate::scene::FAMILY,
                        0x0082_5c00,
                        crate::scene::frame::word_at_14(e, crate::word_as(TIMER_OBJECT_011F6394))
                    )
                    .into_ret()
                    .u32();
                    let seconds = now.wrapping_sub(moved) as f64 / e.global::<f64>(THOUSAND_DOUBLE);
                    if seconds < e.global::<f64>(THREE_DOUBLE) {
                        e.mem.set_u8(entry + 0x52, 1);
                        index += 1;
                        continue;
                    }
                }
                let reservation = local(0x1b4);
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006d_3280,
                    crate::pathing::pathfind_cover::cover_reservation_info_new(
                        e,
                        crate::word_as(reservation)
                    )
                );
                let passes = typed_call!(
                    crate::ai::FAMILY,
                    0x0099_c230,
                    crate::ai::combatstate::fn_0099c230(
                        e,
                        crate::word_as(this),
                        CoverCheck {
                            cover_location: entry,
                            out: location,
                            reservation,
                            search_point: cover + 8,
                            key,
                            current_key: 0,
                            kind,
                            attacker,
                            target,
                            minimum_distance: x87_quiet(half_base),
                            maximum_distance: x87_quiet(e.mem.f32(range)),
                            state: entry_state,
                            distance: entry_distance,
                            flag_006e43e0,
                        }
                    )
                )
                .into_ret()
                .bool();
                if passes {
                    e.mem.set_u8(entry + 0x52, 0x13);
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x006e_4430,
                        crate::pathing::cover_request::cover_location_assign(
                            e,
                            crate::word_as(cover + 0x14),
                            crate::word_as(entry)
                        )
                    );
                    e.mem.set_u32(cover + 0x68, key);
                    e.mem.set_u32(cover + 0x6c, moved);
                    copy_words(e, cover + 0x70, reservation, 1);
                    let half = e.mem.u16(reservation + 4);
                    e.mem.set_u16(cover + 0x74, half);
                    let height = typed_call!(
                        crate::ai::FAMILY,
                        0x0099_c1f0,
                        crate::ai::fields::combatstate_read_u8_at_4c(
                            e,
                            crate::word_as(cover + 0x14)
                        )
                    )
                    .into_ret()
                    .u8();
                    e.mem.set_u8(cover + 2, height);
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0054_07b0,
                        crate::cell_refs::fields::tesland_write_u8(
                            e,
                            crate::word_as(cover),
                            crate::word_as(0u32)
                        )
                    );
                    timer_stop(e, member(this, 0x1fc));
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0048_3710,
                        crate::dispatch::refs::nothing_1(e, crate::word_as(COVER_SEARCH_TOGGLE))
                    );
                    typed_call!(
                        crate::forms::FAMILY,
                        0x004f_f7e0,
                        crate::forms::fields::write_save_game_vtable(
                            e,
                            crate::word_as(pathing_location)
                        )
                    );
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x006d_ad70,
                        crate::pathing::pathfind_solvers_a::request_base_destruct(
                            e,
                            crate::word_as(request)
                        )
                    );
                    return true;
                }
                let failed = e.mem.u8(entry_state);
                e.mem.set_u8(entry + 0x52, failed);
                index += 1;
            }
            let manager: u32 = e.global(COMBAT_MANAGER);
            let cover_map = typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(manager))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::dispatch::FAMILY,
                0x0099_5890,
                crate::dispatch::forward::combatplanner_forward_to_member_2(
                    e,
                    crate::word_as(cover_map)
                )
            );
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(COVER_SEARCH_TOGGLE))
        );
        typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(pathing_location))
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x006d_ad70,
            crate::pathing::pathfind_solvers_a::request_base_destruct(e, crate::word_as(request))
        );
        false
    })
}

/// The fourteen argument words of `0099c230`, in order.
#[derive(Clone, Copy)]
pub struct CoverCheck {
    /// The `PathingCoverLocation` to check.
    pub cover_location: u32,
    /// The `CombatLocation` set on success (`0099b8b0`).
    pub out: u32,
    /// The `CoverReservationInfo` the cover map fills (`009835d0`).
    pub reservation: u32,
    /// The point the cover is searched from.
    pub search_point: u32,
    /// The cover location's key.
    pub key: u32,
    /// The current cover location's key (equal to `key` when re-checking
    /// it, 0 otherwise).
    pub current_key: u32,
    /// The combat location kind.
    pub kind: u32,
    pub attacker: u32,
    pub target: u32,
    pub minimum_distance: f32,
    pub maximum_distance: f32,
    /// Out: the failure reason.
    pub state: u32,
    /// Out: the squared distance from the search point.
    pub distance: u32,
    /// The flag the search also passes to `006e43e0`.
    pub flag_006e43e0: u8,
}

impl engine_core::abi::Arg for CoverCheck {
    const WORDS: usize = 14;
    fn take(words: &[u32], i: &mut usize) -> Self {
        let w: [u32; 14] = core::array::from_fn(|_| u32::take(words, i));
        CoverCheck {
            cover_location: w[0],
            out: w[1],
            reservation: w[2],
            search_point: w[3],
            key: w[4],
            current_key: w[5],
            kind: w[6],
            attacker: w[7],
            target: w[8],
            minimum_distance: f32::from_bits(w[9]),
            maximum_distance: f32::from_bits(w[10]),
            state: w[11],
            distance: w[12],
            flag_006e43e0: w[13] as u8,
        }
    }
    fn put(self, out: &mut Vec<u32>) {
        out.extend_from_slice(&args![
            self.cover_location,
            self.out,
            self.reservation,
            self.search_point,
            self.key,
            self.current_key,
            self.kind,
            self.attacker,
            self.target,
            self.minimum_distance,
            self.maximum_distance,
            self.state,
            self.distance,
            self.flag_006e43e0
        ]);
    }
}

/// Stack frame of `0099c230`; a local at `EBP - k` is at
/// `frame + COVER_CHECK_FRAME - k`.
const COVER_CHECK_FRAME: u32 = 0x110;

// Typed from 0099c230
/// Checks one cover location (one or two passes, one per open edge, for an
/// edge cover outside a long-range search): failure reasons go to `state`
/// (2 closed edges, 13 blocked from the target's position, 3 a cover the
/// state rejects `009a0d70`, 9 reserved `009835d0`, 6 ledge angle, 4/5
/// invalid locations, 16 movement `009a0260`, 7 too far, 8 too close, 10 a
/// target near it, 11/12 threatened `009a5670`, 13 blocked `0099cc60` /
/// `0099ca00`, 14 no line of sight); the highest reason of the last two
/// passes is kept. On success the location is stored into `out`
/// (`0099b8b0`).
pub fn fn_0099c230(e: &mut Engine, this: Ptr<CombatState>, check: CoverCheck) -> bool {
    let CoverCheck {
        cover_location,
        out,
        reservation,
        search_point,
        key,
        current_key,
        kind,
        attacker: mover,
        target,
        minimum_distance,
        maximum_distance,
        state,
        distance,
        flag_006e43e0,
    } = check;
    let attacker = attacker(e, this);
    let near_radius = x87_quiet(e.global::<f32>(TWO_HUNDRED_FIFTY_SIX));
    e.with_stack(COVER_CHECK_FRAME, |e, frame| {
        let local = |k: u32| frame.addr() + COVER_CHECK_FRAME - k;
        if typed_call!(
            crate::ai::FAMILY,
            0x0098_2be0,
            crate::ai::methods::test_offset(e, crate::word_as(cover_location))
        )
        .into_ret()
        .bool()
            && flag_006e43e0 == 0
            && e.mem.u8(cover_location + 0x4f) == 0
            && e.mem.u8(cover_location + 0x50) == 0
        {
            e.mem.set_u32(state, 2);
            return false;
        }
        if key == current_key {
            let target_location = e.vcall(target, 0x1f4, &args![]).u32();
            let point = typed_call!(
                crate::scripts::FAMILY,
                0x005c_3420,
                crate::scripts::quest_commands::copy_position_words(
                    e,
                    crate::word_as(cover_location),
                    crate::word_as(local(0xd8))
                )
            )
            .addr();
            if !typed_call!(
                crate::pathing::FAMILY,
                0x0069_6540,
                crate::pathing::navmesh_util_grid::segments_intersect_2d(
                    e,
                    crate::word_as(point),
                    crate::word_as(target_location),
                    crate::word_as(cover_location + 0x28),
                    crate::word_as(cover_location + 0x34)
                )
            )
            .into_ret()
            .bool()
            {
                e.mem.set_u32(state, 0xd);
                return false;
            }
        }
        if typed_call!(
            crate::ai::FAMILY,
            0x009a_0d70,
            crate::ai::combat_procedures::combatstate_test_time_stamp_elapsed_2(
                e,
                crate::word_as(this),
                crate::word_as(key)
            )
        )
        .into_ret()
        .bool()
        {
            e.mem.set_u32(state, 3);
            return false;
        }
        let mut reason = 0u32;
        let mut previous = 0u32;
        e.mem.set_f32(distance, 0.0);
        let mut travel_time = x87_quiet(e.global::<f32>(MINUS_ONE));
        let radius = typed_call!(
            crate::ai::FAMILY,
            0x008b_e1b0,
            crate::ai::actor_p6b::radius(e, crate::word_as(attacker))
        )
        .into_ret()
        .f32();
        let mut side = 1u32;
        if e.mem.u8(reservation + 1) != 0 {
            if e.mem.u8(reservation + 5) != 0 {
                side = 0;
            }
        } else {
            let mover_location = e.vcall(mover, 0x1f4, &args![]).u32();
            if typed_call!(
                crate::pathing::FAMILY,
                0x006e_4840,
                crate::pathing::cover_request::right_vertex_farther(
                    e,
                    crate::word_as(cover_location),
                    crate::word_as(mover_location)
                )
            )
            .into_ret()
            .bool()
            {
                side = 0;
            }
        }
        let both_edges = typed_call!(
            crate::ai::FAMILY,
            0x0098_2be0,
            crate::ai::methods::test_offset(e, crate::word_as(cover_location))
        )
        .into_ret()
        .bool()
            && flag_006e43e0 == 0;
        let lean = (typed_call!(
            crate::ai::FAMILY,
            0x0098_2be0,
            crate::ai::methods::test_offset(e, crate::word_as(cover_location))
        )
        .into_ret()
        .bool()
            || typed_call!(
                crate::pathing::FAMILY,
                0x006e_4820,
                crate::pathing::cover_request::cover_height_is_2(e, crate::word_as(cover_location))
            )
            .into_ret()
            .bool())
            && flag_006e43e0 == 0;
        let passes = both_edges as u32 + 1;
        let (point, lean_point) = (local(0x64), local(0x48));
        let (location, lean_location) = (local(0x90), local(0xbc));
        for pass in 0..passes {
            if reason != 0 {
                previous = reason;
            }
            let mut edge = 0u8;
            if both_edges {
                if pass == side && e.mem.u8(cover_location + 0x4f) != 0 {
                    edge = 1;
                } else if pass != side && e.mem.u8(cover_location + 0x50) != 0 {
                    edge = 0;
                } else {
                    continue;
                }
            }
            let manager: u32 = e.global(COMBAT_MANAGER);
            let cover_map = typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(manager))
            )
            .into_ret()
            .u32();
            let controller = state_controller(e, this);
            if !typed_call!(
                crate::ai::FAMILY,
                0x0098_35d0,
                crate::ai::process_tasks::combatcovermap_test_lock_for_read(
                    e,
                    crate::word_as(cover_map),
                    crate::word_as(key),
                    crate::word_as(cover_location),
                    crate::word_as(controller),
                    crate::word_as(x87_quiet_bits(radius.to_bits())),
                    crate::word_as(reservation),
                    crate::word_as(flag_006e43e0 as u32),
                    crate::word_as(edge as u32)
                )
            )
            .into_ret()
            .bool()
            {
                reason = 9;
                continue;
            }
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, lean_point));
            let controller = state_controller(e, this);
            typed_call!(
                crate::ai::FAMILY,
                0x009a_93a0,
                crate::ai::combat_utilities::sectors::calculate_cover_edge_positions(
                    e,
                    crate::word_as(controller),
                    crate::word_as(cover_location),
                    crate::word_as(reservation),
                    crate::word_as(point),
                    crate::word_as(lean_point)
                )
            );
            if typed_call!(
                crate::pathing::FAMILY,
                0x006e_4820,
                crate::pathing::cover_request::cover_height_is_2(e, crate::word_as(cover_location))
            )
            .into_ret()
            .bool()
                && target != 0
                && !e
                    .call(
                        0x0099_cec0,
                        &args![this, cover_location, point, search_point, target],
                    )
                    .bool()
            {
                reason = 6;
                continue;
            }
            e.call(0x006d_d0d0, &args![location, point, cover_location]);
            let radius = typed_call!(
                crate::ai::FAMILY,
                0x008b_e1b0,
                crate::ai::actor_p6b::radius(e, crate::word_as(attacker))
            )
            .into_ret()
            .f32();
            if !e
                .call(0x006d_ed70, &args![location, radius.to_bits()])
                .bool()
            {
                reason = 4;
                typed_call!(
                    crate::forms::FAMILY,
                    0x004f_f7e0,
                    crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
                );
                continue;
            }
            if lean {
                e.call(
                    0x006d_d0d0,
                    &args![lean_location, lean_point, cover_location],
                );
                let radius = typed_call!(
                    crate::ai::FAMILY,
                    0x008b_e1b0,
                    crate::ai::actor_p6b::radius(e, crate::word_as(attacker))
                )
                .into_ret()
                .f32();
                if !e
                    .call(0x006d_ed70, &args![lean_location, radius.to_bits()])
                    .bool()
                {
                    reason = 5;
                    typed_call!(
                        crate::forms::FAMILY,
                        0x004f_f7e0,
                        crate::forms::fields::write_save_game_vtable(
                            e,
                            crate::word_as(lean_location)
                        )
                    );
                    typed_call!(
                        crate::forms::FAMILY,
                        0x004f_f7e0,
                        crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
                    );
                    continue;
                }
                typed_call!(
                    crate::forms::FAMILY,
                    0x004f_f7e0,
                    crate::forms::fields::write_save_game_vtable(e, crate::word_as(lean_location))
                );
            }
            let space = typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5ca0,
                crate::cell_refs::components::tes_object_refr_get_space(e, crate::word_as(mover))
            )
            .into_ret()
            .u32();
            if !typed_call!(
                crate::dispatch::FAMILY,
                0x009a_0260,
                crate::dispatch::unplaced_b_g2::combat_state_check_movement_point(
                    e,
                    crate::word_as(this),
                    crate::word_as(point),
                    crate::word_as(space),
                    crate::word_as(1u32),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .bool()
            {
                reason = 0x10;
                typed_call!(
                    crate::forms::FAMILY,
                    0x004f_f7e0,
                    crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
                );
                continue;
            }
            let difference = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(search_point),
                    crate::word_as(local(0xe4)),
                    crate::word_as(point)
                )
            )
            .addr();
            let squared = typed_call!(
                crate::pathing::FAMILY,
                0x004a_7290,
                crate::pathing::point::length_squared(e, crate::word_as(difference))
            )
            .into_ret()
            .f32();
            e.mem.set_f32(distance, squared);
            let squared = e.mem.f32(distance) as f64;
            if squared > maximum_distance as f64 * maximum_distance as f64 {
                reason = 7;
                typed_call!(
                    crate::forms::FAMILY,
                    0x004f_f7e0,
                    crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
                );
                continue;
            }
            if squared < minimum_distance as f64 * minimum_distance as f64 {
                reason = 8;
                typed_call!(
                    crate::forms::FAMILY,
                    0x004f_f7e0,
                    crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
                );
                continue;
            }
            let world = local(0x58);
            typed_call!(
                crate::forms::FAMILY,
                0x0097_ede0,
                crate::forms::actor_forms::bgsworldlocation_initialize_count(
                    e,
                    crate::word_as(world)
                )
            );
            let space = typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5ca0,
                crate::cell_refs::components::tes_object_refr_get_space(e, crate::word_as(mover))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::ai::FAMILY,
                0x0098_9010,
                crate::ai::combat_groups::bgs_world_location_set_location(
                    e,
                    crate::word_as(world),
                    crate::word_as(point),
                    crate::word_as(space)
                )
            );
            let controller = state_controller(e, this);
            let group = typed_call!(
                crate::forms::FAMILY,
                0x004f_b070,
                crate::forms::bgs_explosion::word_at_80(e, crate::word_as(controller))
            )
            .into_ret()
            .u32();
            if typed_call!(
                crate::ai::FAMILY,
                0x0098_9700,
                crate::ai::combat_behavior::combat_group_find_target_near_location(
                    e,
                    crate::word_as(group),
                    crate::word_as(world),
                    crate::word_as(x87_quiet_bits(near_radius.to_bits())),
                    crate::word_as(0u32)
                )
            )
            .addr()
                != 0
            {
                reason = 0xa;
                typed_call!(
                    crate::forms::FAMILY,
                    0x004f_f7e0,
                    crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
                );
                continue;
            }
            if travel_time as f64 == e.global::<f64>(MINUS_ONE_DOUBLE) {
                let from = e.vcall(mover, 0x1f4, &args![]).u32();
                let offset = local(0xc8);
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9ef0,
                    crate::pathing::point::subtract(
                        e,
                        crate::word_as(from),
                        crate::word_as(offset),
                        crate::word_as(point)
                    )
                );
                let length = typed_call!(
                    crate::pathing::FAMILY,
                    0x0045_7990,
                    crate::pathing::point::length(e, crate::word_as(offset))
                )
                .into_ret()
                .f64();
                let speed = typed_call!(
                    crate::ai::FAMILY,
                    0x008a_0b10,
                    crate::ai::actor_p3::actor_get_current_speed(e, crate::word_as(mover))
                )
                .into_ret()
                .f64();
                travel_time = (length / speed) as f32;
            }
            if threat_at(e, point, mover, travel_time) {
                reason = 0xb;
                typed_call!(
                    crate::forms::FAMILY,
                    0x004f_f7e0,
                    crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
                );
                continue;
            }
            if lean && threat_at(e, lean_point, mover, travel_time) {
                reason = 0xc;
                typed_call!(
                    crate::forms::FAMILY,
                    0x004f_f7e0,
                    crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
                );
                continue;
            }
            let mut blocked = typed_call!(
                crate::ai::FAMILY,
                0x0099_cc60,
                crate::ai::combat_procedures::combatstate_test_frame_bytes(
                    e,
                    crate::word_as(location),
                    crate::word_as(search_point),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .bool();
            if !blocked {
                blocked = e
                    .inline_helper()
                    .call(0x0099_ca00, &args![this, location, target])
                    .bool();
            }
            if blocked {
                reason = 0xd;
                typed_call!(
                    crate::forms::FAMILY,
                    0x004f_f7e0,
                    crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
                );
                continue;
            }
            let check_sight = !(kind == 5 || flag_006e43e0 != 0 || key == current_key);
            if check_sight
                && !typed_call!(
                    crate::ai::FAMILY,
                    0x009a_7940,
                    crate::ai::combat_utilities::los::calculate_los(
                        e,
                        crate::word_as(mover),
                        crate::word_as(target),
                        crate::word_as(lean_point),
                        crate::word_as(search_point),
                        crate::word_as(1u32),
                        crate::word_as(0xffff_ffffu32)
                    )
                )
                .into_ret()
                .bool()
            {
                reason = 0xe;
                typed_call!(
                    crate::forms::FAMILY,
                    0x004f_f7e0,
                    crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
                );
                continue;
            }
            typed_call!(
                crate::ai::FAMILY,
                0x0099_b8b0,
                crate::ai::lifecycle::combatstate_set_location(
                    e,
                    crate::word_as(Ptr::<()>::new(out)),
                    crate::word_as(point),
                    crate::word_as(0u32)
                )
            );
            typed_call!(
                crate::forms::FAMILY,
                0x004f_f7e0,
                crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
            );
            return true;
        }
        if (previous as i32) > (reason as i32) {
            e.mem.set_u32(state, previous);
        } else {
            e.mem.set_u32(state, reason);
        }
        false
    })
}

/// The threat test of `0099c230`: the threat map (`00825c00` on the combat
/// manager) value at `point` for `mover` arriving after `travel_time`
/// (`009a5670`, with a `CombatTimeStamp` of 0 built on the argument stack by
/// `00435de0`), true when it is above zero.
fn threat_at(e: &mut Engine, point: u32, mover: u32, travel_time: f32) -> bool {
    let stamp = time_stamp_word(e, 0.0f32.to_bits());
    let (x, y, z) = (e.mem.u32(point), e.mem.u32(point + 4), e.mem.u32(point + 8));
    let manager: u32 = e.global(COMBAT_MANAGER);
    let threat_map = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(manager))
    )
    .into_ret()
    .u32();
    let threat = typed_call!(
        crate::ai::FAMILY,
        0x009a_5670,
        crate::ai::combat_threat_map::total_threat_at(
            e,
            crate::word_as(threat_map),
            crate::word_as(x),
            crate::word_as(y),
            crate::word_as(z),
            crate::word_as(mover),
            crate::word_as(x87_quiet_bits(travel_time.to_bits())),
            crate::word_as(0.0f32.to_bits()),
            crate::word_as(stamp),
            crate::word_as(0.0f32.to_bits())
        )
    )
    .into_ret()
    .f64();
    let zero: f64 = e.global(ZERO_DOUBLE);
    threat > zero
}

/// `CombatLocationTarget` at `pLocationTarget`.
fn location_target(e: &Engine, this: Ptr<CombatState>) -> Ptr<CombatLocationTarget> {
    Ptr::new(e.get(this, CombatState::pLocationTarget))
}

// ---- Batch n025: `0099e190` --------------------------------------------------------------

/// Stack frame of `0099e190` (from `EBP-0x198`).
const DODGE_FRAME: u32 = 0x198;
/// `8.0` (`double`).
const EIGHT_DOUBLE: u32 = 0x0102_40b0;
/// The up vector (0, 0, 1) at `011a9484` (three floats in the exe's data).
const UP_VECTOR: u32 = 0x011a_9484;

// Typed from 0099e190
/// `CombatState::FindBestDodgeLocation` (Xbox PDB; `thiscall`, `RET 0x14`): tries up to four
/// dodge directions from the attacker and puts one into `out` (`0099b8b0`, space 0); false
/// when none works.
/// - The directions come from the unit vector away from the target (`00439ef0`,
///   `004a0c10`) and its cross product with up (`004b3800` with `011a9484`): bit 0 the cross
///   product, bit 1 its negation (`004a0bd0`), bit 2 the negated away vector, bit 3 the
///   away vector (the exe's jump table at `0099e820`, here a `match`); only the bits set in
///   `directions` are tried.
/// - A direction's point is the attacker's position plus `distance` along it; with the
///   attacker's radius plus 8 further on as the probe. A point threatened by the combat
///   manager's threat map (`009a5670`) is skipped. When the probe is blocked
///   (`Pathing::CheckLineOfSight` `006d7490` false) the point is pulled back to the hit
///   (`005c3420`) less that margin, provided both `distance` and that pulled-back length
///   exceed `minimum`.
/// - Directions in `check_los` also need a line of fire from the point to the target
///   (`CombatUtilities::CalculateLOS` `009a7940` with 0, -1); every point must pass
///   `009a0260` (with the attacker's space, 1, 0).
/// - The previous direction (`cLastDodgeDirection`) is kept while it is less than 10 old
///   (`fLastDodgeSearch`) and still possible; otherwise a random one of the possible ones
///   (`005a00a0`) is chosen and the time stamped.
pub fn combat_state_find_best_dodge_location(
    e: &mut Engine,
    this: Ptr<CombatState>,
    out: Ptr<CombatLocation>,
    directions: u32,
    check_los: u32,
    distance: f32,
    minimum: f32,
) -> bool {
    e.with_stack(DODGE_FRAME, |e, frame| {
        let local = |k: u32| frame.addr() + DODGE_FRAME - k;
        let attacker = attacker(e, this);
        let target = target(e, this);
        let eight: f64 = e.global(EIGHT_DOUBLE);
        let margin = x87_store32(x87_add(
            typed_call!(
                crate::ai::FAMILY,
                0x008b_e1b0,
                crate::ai::actor_p6b::radius(e, crate::word_as(attacker))
            )
            .into_ret()
            .f64(),
            eight,
        ));
        let world = local(0xb4);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5650,
            crate::cell_refs::operations::tes_object_refr_get_world_location(
                e,
                crate::word_as(attacker),
                crate::word_as(world)
            )
        );
        let position = local(0x98);
        let source = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, world));
        copy_words(e, position, source, 3);
        let target_position = local(0x50);
        let source = e.vcall(target, 0x1f4, &args![]).u32();
        copy_words(e, target_position, source, 3);
        let from = local(0x7c);
        e.call(0x006d_cd70, &args![from, attacker]);
        let away = local(0xa4);
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(position),
                crate::word_as(away),
                crate::word_as(target_position)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, crate::word_as(away))
        );
        let side = local(0x8c);
        typed_call!(
            crate::forms::FAMILY,
            0x004b_3800,
            crate::forms::impact_records::compute_cross_product(
                e,
                crate::word_as(away),
                crate::word_as(side),
                crate::word_as(UP_VECTOR)
            )
        );
        let points = local(0x44);
        // `vector constructor iterator` (stdcall): four 12-byte points built by `006815c0`.
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1050,
            crate::dispatch::math::construct_array(
                e,
                crate::word_as(points),
                crate::word_as(0xcu32),
                crate::word_as(4u32),
                crate::word_as(0x0068_15c0u32)
            )
        );
        let slot_of = local(0xc0);
        let direction_of = local(0x54);
        let mut count = 0u32;
        for index in 0u32..4 {
            e.mem.set_u8(slot_of + index, 0xff);
            let bit = 1u32 << index;
            if directions & bit == 0 {
                continue;
            }
            let direction = local(0xd4);
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, direction));
            match bit {
                1 => copy_words(e, direction, side, 3),
                2 => {
                    let source = typed_call!(
                        crate::pathing::FAMILY,
                        0x004a_0bd0,
                        crate::pathing::point::negated(
                            e,
                            crate::word_as(side),
                            crate::word_as(local(0x130))
                        )
                    )
                    .addr();
                    copy_words(e, direction, source, 3);
                }
                4 => {
                    let source = typed_call!(
                        crate::pathing::FAMILY,
                        0x004a_0bd0,
                        crate::pathing::point::negated(
                            e,
                            crate::word_as(away),
                            crate::word_as(local(0x13c))
                        )
                    )
                    .addr();
                    copy_words(e, direction, source, 3);
                }
                8 => copy_words(e, direction, away, 3),
                _ => {}
            }
            let point = local(0x114);
            let step = typed_call!(
                crate::dispatch::FAMILY,
                0x0045_bb20,
                crate::dispatch::math::times(
                    e,
                    crate::word_as(direction),
                    crate::word_as(local(0x148)),
                    crate::word_as(x87_quiet_bits(distance.to_bits()))
                )
            )
            .addr();
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9e90,
                crate::pathing::point::add(
                    e,
                    crate::word_as(position),
                    crate::word_as(point),
                    crate::word_as(step)
                )
            );
            let probe = local(0x108);
            let step = typed_call!(
                crate::dispatch::FAMILY,
                0x0045_bb20,
                crate::dispatch::math::times(
                    e,
                    crate::word_as(direction),
                    crate::word_as(local(0x154)),
                    crate::word_as(x87_quiet_bits(margin))
                )
            )
            .addr();
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9e90,
                crate::pathing::point::add(
                    e,
                    crate::word_as(point),
                    crate::word_as(probe),
                    crate::word_as(step)
                )
            );
            if threat_at(e, point, attacker, 0.0) {
                continue;
            }
            let hit = local(0xfc);
            typed_call!(
                crate::pathing::FAMILY,
                0x006d_cbb0,
                crate::pathing::location::new(e, crate::word_as(hit))
            );
            if !typed_call!(
                crate::pathing::FAMILY,
                0x006d_7490,
                crate::pathing::pathfind_misc::check_line_of_sight(
                    e,
                    crate::word_as(from),
                    crate::word_as(probe),
                    crate::word_as(hit),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .bool()
            {
                let far_enough = x87_load32(distance.to_bits()) > x87_load32(minimum.to_bits());
                if !far_enough {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x004f_f7e0,
                        crate::forms::fields::write_save_game_vtable(e, crate::word_as(hit))
                    );
                    continue;
                }
                let hit_point = typed_call!(
                    crate::scripts::FAMILY,
                    0x005c_3420,
                    crate::scripts::quest_commands::copy_position_words(
                        e,
                        crate::word_as(hit),
                        crate::word_as(local(0x164))
                    )
                )
                .addr();
                let offset = local(0x120);
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9ef0,
                    crate::pathing::point::subtract(
                        e,
                        crate::word_as(position),
                        crate::word_as(offset),
                        crate::word_as(hit_point)
                    )
                );
                let length = x87_store32(
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x0058_9850,
                        crate::pathing::point::length_2d(e, crate::word_as(offset))
                    )
                    .into_ret()
                    .f64(),
                );
                let room = x87_sub(x87_load32(length), x87_m32(margin));
                if x87_load32(minimum.to_bits()) > room {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x004f_f7e0,
                        crate::forms::fields::write_save_game_vtable(e, crate::word_as(hit))
                    );
                    continue;
                }
                let room = x87_store32(x87_sub(x87_load32(length), x87_m32(margin)));
                let step = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_bb20,
                    crate::dispatch::math::times(
                        e,
                        crate::word_as(direction),
                        crate::word_as(local(0x170)),
                        crate::word_as(x87_quiet_bits(room))
                    )
                )
                .addr();
                let source = typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9e90,
                    crate::pathing::point::add(
                        e,
                        crate::word_as(position),
                        crate::word_as(local(0x17c)),
                        crate::word_as(step)
                    )
                )
                .addr();
                copy_words(e, point, source, 3);
            }
            if check_los & bit != 0
                && !typed_call!(
                    crate::ai::FAMILY,
                    0x009a_7940,
                    crate::ai::combat_utilities::los::calculate_los(
                        e,
                        crate::word_as(attacker),
                        crate::word_as(target),
                        crate::word_as(point),
                        crate::word_as(target_position),
                        crate::word_as(0u32),
                        crate::word_as(u32::MAX)
                    )
                )
                .into_ret()
                .bool()
            {
                typed_call!(
                    crate::forms::FAMILY,
                    0x004f_f7e0,
                    crate::forms::fields::write_save_game_vtable(e, crate::word_as(hit))
                );
                continue;
            }
            let space = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, world));
            if !typed_call!(
                crate::dispatch::FAMILY,
                0x009a_0260,
                crate::dispatch::unplaced_b_g2::combat_state_check_movement_point(
                    e,
                    crate::word_as(this),
                    crate::word_as(point),
                    crate::word_as(space),
                    crate::word_as(1u32),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .bool()
            {
                typed_call!(
                    crate::forms::FAMILY,
                    0x004f_f7e0,
                    crate::forms::fields::write_save_game_vtable(e, crate::word_as(hit))
                );
                continue;
            }
            copy_words(e, points + count.wrapping_mul(0xc), point, 3);
            e.mem.set_u8(slot_of + index, count as u8);
            e.mem.set_u8(direction_of.wrapping_add(count), index as u8);
            count += 1;
            typed_call!(
                crate::forms::FAMILY,
                0x004f_f7e0,
                crate::forms::fields::write_save_game_vtable(e, crate::word_as(hit))
            );
        }
        if count == 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x004f_f7e0,
                crate::forms::fields::write_save_game_vtable(e, crate::word_as(from))
            );
            return false;
        }
        let slot_point = |e: &Engine, direction: i8| {
            let slot = e.mem.u8(slot_of.wrapping_add(direction as i32 as u32)) as i8;
            points.wrapping_add((slot as i32 as u32).wrapping_mul(0xc))
        };
        let last = e.get(this, CombatState::cLastDodgeDirection) as i8;
        let keep = last != -1 && {
            let age = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_5e00,
                crate::cell_refs::reference_updates::extradataobjects_query(
                    e,
                    crate::word_as(member(this, 0x184))
                )
            )
            .into_ret()
            .f64();
            let limit: f64 = e.global(TEN_DOUBLE);
            age < limit && {
                let last = e.get(this, CombatState::cLastDodgeDirection) as i8;
                e.mem.u8(slot_of.wrapping_add(last as i32 as u32)) as i8 != -1
            }
        };
        if !keep {
            let pick = typed_call!(
                crate::scripts::FAMILY,
                0x005a_00a0,
                crate::scripts::conditions::fn_005a00a0(e, crate::word_as(count))
            )
            .into_ret()
            .u32();
            let chosen = e.mem.u8(direction_of.wrapping_add(pick));
            e.set(this, CombatState::cLastDodgeDirection, chosen);
            let now = game_time_bits(e);
            let stamp = local(0x184);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_5de0,
                crate::cell_refs::methods::extradataobjects_construct(
                    e,
                    crate::word_as(stamp),
                    crate::word_as(now)
                )
            );
            let stamp = e.mem.u32(stamp);
            e.set(this, CombatState::fLastDodgeSearch, stamp);
        }
        let last = e.get(this, CombatState::cLastDodgeDirection) as i8;
        let point = slot_point(e, last);
        typed_call!(
            crate::ai::FAMILY,
            0x0099_b8b0,
            crate::ai::lifecycle::combatstate_set_location(
                e,
                crate::word_as(out),
                crate::word_as(point),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(from))
        );
        true
    })
}

// ---- Batch n025: `0099e840`, `0099ebe0` ------------------------------------------------

/// Stack frame of `0099e840` (from `EBP-0x118`).
const RANGE_LOCATION_FRAME: u32 = 0x118;

// Typed from 0099e840
/// Unnamed in the engine map (`thiscall`, `RET 0x18`): finds a location between `near` and
/// `far` from the target and puts it into `out` (`0099b8b0`, space 0).
/// - The goal is the target's position less `(near + far) / 2` along the unit vector from
///   the attacker to the target (`00439ef0`, `00457910`, `0045bb20`); the tolerance is
///   `|(near + far) / 2 - distance|` (`00408840`).
/// - The closest navmesh point to the goal (`006d6f80` with the attacker location's
///   worldspace `00441110` and cell `006dd4f0`) must lie within the tolerance of it; then the
///   closest location reachable from the attacker within twice the tolerance
///   (`006d7a40`) is taken, and its squared distance to the target must lie between
///   `minimum` and `maximum` squared.
/// - With `check_los`, the location also needs a line of fire to the target
///   (`CombatUtilities::CalculateLOS` `009a7940` with 0, -1).
///
/// The pathing locations are destroyed (`004ff7e0`) on every exit.
#[allow(clippy::too_many_arguments)]
pub fn fn_0099e840(
    e: &mut Engine,
    this: Ptr<CombatState>,
    near: f32,
    far: f32,
    minimum: f32,
    maximum: f32,
    out: Ptr<CombatLocation>,
    check_los: u8,
) -> bool {
    e.with_stack(RANGE_LOCATION_FRAME, |e, frame| {
        let local = |k: u32| frame.addr() + RANGE_LOCATION_FRAME - k;
        let attacker = attacker(e, this);
        let target = target(e, this);
        let two: f64 = e.global(TWO_DOUBLE);
        let middle = x87_store32(x87_div(
            x87_add(x87_load32(near.to_bits()), x87_m32(far.to_bits())),
            two,
        ));
        let position = local(0x78);
        let source = e.vcall(attacker, 0x1f4, &args![]).u32();
        copy_words(e, position, source, 3);
        let target_position = local(0x44);
        let source = e.vcall(target, 0x1f4, &args![]).u32();
        copy_words(e, target_position, source, 3);
        let direction = local(0xb8);
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(target_position),
                crate::word_as(direction),
                crate::word_as(position)
            )
        );
        let distance = x87_store32(
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_7910,
                crate::cell_refs::tes::ni_point3_unitize_get_length(e, crate::word_as(direction))
            )
            .into_ret()
            .f64(),
        );
        let step = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(direction),
                crate::word_as(local(0xfc)),
                crate::word_as(x87_quiet_bits(middle))
            )
        )
        .addr();
        let goal = local(0xac);
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(target_position),
                crate::word_as(goal),
                crate::word_as(step)
            )
        );
        let offset = x87_store32(x87_sub(x87_load32(middle), x87_m32(distance)));
        let tolerance = x87_store32(
            typed_call!(
                crate::pathing::FAMILY,
                0x0040_8840,
                crate::pathing::point::abs(e, crate::word_as(x87_quiet_bits(offset)))
            )
            .into_ret()
            .f64(),
        );
        let from = local(0xa0);
        e.call(0x006d_cd70, &args![from, attacker]);
        let closest = local(0x2c);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, closest));
        let cell = typed_call!(
            crate::pathing::FAMILY,
            0x006d_d4f0,
            crate::pathing::location::cell(e, crate::word_as(from))
        )
        .into_ret()
        .u32();
        let space = typed_call!(
            crate::pathing::FAMILY,
            0x0044_1110,
            crate::pathing::location::world_space(e, crate::word_as(from))
        )
        .into_ret()
        .u32();
        if !typed_call!(
            crate::pathing::FAMILY,
            0x006d_6f80,
            crate::pathing::pathfind_solvers_c::find_closest_point_on_navmesh(
                e,
                crate::word_as(space),
                crate::word_as(cell),
                crate::word_as(goal),
                crate::word_as(closest)
            )
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::forms::FAMILY,
                0x004f_f7e0,
                crate::forms::fields::write_save_game_vtable(e, crate::word_as(from))
            );
            return false;
        }
        let gap = local(0x20);
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(closest),
                crate::word_as(gap),
                crate::word_as(goal)
            )
        );
        let squared = typed_call!(
            crate::pathing::FAMILY,
            0x004a_7290,
            crate::pathing::point::length_squared(e, crate::word_as(gap))
        )
        .into_ret()
        .f64();
        if x87_mul(x87_load32(tolerance), x87_m32(tolerance)) < squared {
            typed_call!(
                crate::forms::FAMILY,
                0x004f_f7e0,
                crate::forms::fields::write_save_game_vtable(e, crate::word_as(from))
            );
            return false;
        }
        let to = local(0xf0);
        e.call(0x006d_ce10, &args![to, closest, attacker]);
        let reach = x87_store32(x87_add(x87_load32(tolerance), x87_load32(tolerance)));
        let reached = local(0x6c);
        typed_call!(
            crate::pathing::FAMILY,
            0x006d_7a40,
            crate::pathing::pathfind::find_closest_reachable_location(
                e,
                crate::word_as(reached),
                crate::word_as(from),
                crate::word_as(to),
                crate::word_as(x87_quiet_bits(reach))
            )
        );
        let point = local(0xc8);
        typed_call!(
            crate::scripts::FAMILY,
            0x005c_3420,
            crate::scripts::quest_commands::copy_position_words(
                e,
                crate::word_as(reached),
                crate::word_as(point)
            )
        );
        let source = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(point),
                crate::word_as(local(0x10c)),
                crate::word_as(target_position)
            )
        )
        .addr();
        copy_words(e, direction, source, 3);
        let squared = x87_store32(
            typed_call!(
                crate::pathing::FAMILY,
                0x004a_7290,
                crate::pathing::point::length_squared(e, crate::word_as(direction))
            )
            .into_ret()
            .f64(),
        );
        let low = minimum.to_bits();
        let high = maximum.to_bits();
        let accepted = !(x87_load32(squared) < x87_mul(x87_load32(low), x87_m32(low)))
            && !(x87_load32(squared) > x87_mul(x87_load32(high), x87_m32(high)))
            && (check_los == 0
                || typed_call!(
                    crate::ai::FAMILY,
                    0x009a_7940,
                    crate::ai::combat_utilities::los::calculate_los(
                        e,
                        crate::word_as(attacker),
                        crate::word_as(target),
                        crate::word_as(point),
                        crate::word_as(target_position),
                        crate::word_as(0u32),
                        crate::word_as(u32::MAX)
                    )
                )
                .into_ret()
                .bool());
        if accepted {
            typed_call!(
                crate::ai::FAMILY,
                0x0099_b8b0,
                crate::ai::lifecycle::combatstate_set_location(
                    e,
                    crate::word_as(out),
                    crate::word_as(point),
                    crate::word_as(0u32)
                )
            );
        }
        typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(reached))
        );
        typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(to))
        );
        typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(from))
        );
        accepted
    })
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0099_7cf0, fn_00997cf0(Ptr<CombatState>)),
        entry!(0x0099_8a50, fn_00998a50(Ptr<CombatState>)),
        entry!(0x0099_93c0, fn_009993c0(Ptr<CombatState>)),
        entry!(
            0x0099_ac20,
            combat_state_find_combat_location(Ptr<CombatState>, u32) -> bool
        ),
        entry!(
            0x0099_b5a0,
            fn_0099b5a0(Ptr<CombatState>, Ptr<CombatLocation>, u32, u32) -> bool
        ),
        entry!(
            0x0099_b8e0,
            fn_0099b8e0(Ptr<CombatState>, u32, Ptr<CombatCoverSearchInfo>, u32, u32, u32) -> bool
        ),
        entry!(
            0x0099_c230,
            fn_0099c230(Ptr<CombatState>, CoverCheck) -> bool
        ),
        entry!(
            0x0099_e190,
            combat_state_find_best_dodge_location(
                Ptr<CombatState>,
                Ptr<CombatLocation>,
                u32,
                u32,
                f32,
                f32,
            ) -> bool
        ),
        entry!(
            0x0099_e840,
            fn_0099e840(Ptr<CombatState>, f32, f32, f32, f32, Ptr<CombatLocation>, u8) -> bool
        ),
    ]
}
