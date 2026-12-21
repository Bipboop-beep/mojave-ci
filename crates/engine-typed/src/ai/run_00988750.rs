use engine_core::prelude::*;
use engine_core::types::BSSimpleArray;
use engine_core::units::crt::glue::alloca16_esp;
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `CombatGroup` (Xbox PDB), 0x15c bytes, every scalar field the
    /// constructor sets. Embedded `CombatTimer`s, `BGSWorldLocation`s and
    /// `BSSimpleArray`s are addressed with the offset constants of
    /// `impl CombatGroup`.
    pub struct CombatGroup: 0x15c {
        /// `iGroupNum` (Xbox PDB).
        0x00 iGroupNum: u32,
        /// `iGroupID` (Xbox PDB).
        0x04 iGroupID: u32,
        /// `pGroupStrategy` (Xbox PDB): `CombatGroupStrategy*`.
        0x28 pGroupStrategy: Ptr,
        /// `bStrategyForced` (Xbox PDB).
        0x2c bStrategyForced: bool,
        /// `iLastGroupStrategyChosenIndex` (Xbox PDB).
        0x40 iLastGroupStrategyChosenIndex: u32,
        /// `fLastGroupStrategyChosenTimeStamp` (Xbox PDB).
        0x44 fLastGroupStrategyChosenTimeStamp: f32,
        /// `fMemberCombatStrength` (Xbox PDB).
        0xc0 fMemberCombatStrength: f32,
        /// `fAverageMemberDamagePerSecond` (Xbox PDB).
        0xc4 fAverageMemberDamagePerSecond: f32,
        /// `fTargetCombatStrength` (Xbox PDB).
        0xc8 fTargetCombatStrength: f32,
        /// `fAverageTargetCombatStrength` (Xbox PDB).
        0xcc fAverageTargetCombatStrength: f32,
        /// `iSearchCount` (Xbox PDB).
        0xd0 iSearchCount: u32,
        /// `spPathingLOSGridMap` (Xbox PDB): an `NiPointer`.
        0xd4 spPathingLOSGridMap: Ptr,
        /// `fSearchStartedTimeStamp` (Xbox PDB).
        0xe8 fSearchStartedTimeStamp: f32,
        /// `pSearchingMember` (Xbox PDB): `Actor*`.
        0xec pSearchingMember: Ptr,
        /// `fSearchRadius` (Xbox PDB).
        0x10c fSearchRadius: f32,
        /// `spSearchDebugGeometry` (Xbox PDB): `NiPointer<NiNode>`.
        0x130 spSearchDebugGeometry: Ptr,
        /// `bUpdateSearchDebugGeometry` (Xbox PDB).
        0x134 bUpdateSearchDebugGeometry: bool,
        /// `iInitializedMemberCount` (Xbox PDB).
        0x148 iInitializedMemberCount: u32,
        /// `iFleeingMemberCount` (Xbox PDB).
        0x14c iFleeingMemberCount: u32,
        /// `iNonFleeingMemberCount` (Xbox PDB).
        0x150 iNonFleeingMemberCount: u32,
        /// `cCombatMusicState` (Xbox PDB); -1 until the music timer decides.
        0x154 cCombatMusicState: i8,
        /// `spDebugGeometry` (Xbox PDB): `NiPointer<NiNode>`.
        0x158 spDebugGeometry: Ptr,
    }
}

layout! {
    /// `CombatTarget` (Xbox PDB), 0x68 bytes on both builds. The four
    /// `BGSWorldLocation`s (0x10 bytes each) are at +0x08, +0x18, +0x28 and
    /// +0x38; see the `*_LOCATION` constants.
    pub struct CombatTarget: 0x68 {
        /// `pActor` (Xbox PDB): `Actor*`.
        0x00 pActor: Ptr,
        /// `iDetectionLevel` (Xbox PDB).
        0x04 iDetectionLevel: i32,
        /// `sLastSearchNoticed` (Xbox PDB).
        0x48 sLastSearchNoticed: u16,
        /// `sAttackerCount` (Xbox PDB).
        0x4a sAttackerCount: u16,
        /// `fLastSeenTimeStamp` (Xbox PDB): a `CombatTimeStamp`.
        0x4c fLastSeenTimeStamp: f32,
        /// `fLastDetectedTimeStamp` (Xbox PDB).
        0x50 fLastDetectedTimeStamp: f32,
        /// `fDetectionLevelUpdateTimeStamp` (Xbox PDB).
        0x54 fDetectionLevelUpdateTimeStamp: f32,
        /// `fLastNoticedTimeStamp` (Xbox PDB).
        0x58 fLastNoticedTimeStamp: f32,
        /// `fDetectionEventTimeStamp` (Xbox PDB).
        0x5c fDetectionEventTimeStamp: f32,
        /// `fLastAttackedMemberTimeStamp` (Xbox PDB).
        0x60 fLastAttackedMemberTimeStamp: f32,
        /// `cMemberLOSCount` (Xbox PDB).
        0x64 cMemberLOSCount: u8,
        /// `cMember360LOSCount` (Xbox PDB).
        0x65 cMember360LOSCount: u8,
    }
}

layout! {
    /// `DetectionState` (Xbox PDB), size 0x24.
    pub struct DetectionState: 0x24 {
        /// `pActor` (Xbox PDB): `Actor*` (the save writes its form ID).
        0x00 pActor: Ptr,
        /// `eDetectionLevel` (Xbox PDB): one byte in the save, a whole word
        /// in memory.
        0x04 eDetectionLevel: i32,
        /// `iLevel` (Xbox PDB).
        0x08 iLevel: i32,
        /// `LastPositionDetected` (Xbox PDB): `NiPoint3`, three words.
        0x0c lastPositionDetectedX: u32,
        /// `fLastTimeDetected` (Xbox PDB): `CombatTimeStamp`.
        0x18 fLastTimeDetected: u32,
        /// `b360view` (Xbox PDB).
        0x1c b360view: u8,
        /// `bcombat` (Xbox PDB).
        0x1d bcombat: u8,
        /// `bLineofSight` (Xbox PDB).
        0x1e bLineofSight: u8,
        /// `bEvaluated` (Xbox PDB).
        0x1f bEvaluated: u8,
        /// `iDetectedEventLevel` (Xbox PDB).
        0x20 iDetectedEventLevel: u32,
    }
}

/// `0098ebc0` (engine map: `combatgroup.cpp`): the address of element `i`
/// of `SearchLocations`.
const SEARCH_LOCATION_AT: u32 = 0x0098_ebc0;
/// `006dad90` (engine map: `pathfind.cpp`): the address of element `i` of
/// `MemberArray`.
const MEMBER_AT: u32 = 0x006d_ad90;

/// `00435de0`: stores a `float` argument into the word at `this` (a
/// `CombatTimeStamp` built in a local).
const STORE_FLOAT: u32 = 0x0043_5de0;
/// `00435dd0`: the combat clock (`float` at `011f1bf0`, in ST0).
const COMBAT_TIME: u32 = 0x0043_5dd0;
/// `00435e00`: the combat clock minus the time stamp at `this` (ST0).
const TIME_SINCE: u32 = 0x0043_5e00;
/// `006a7f50`: the `float` at `this` (ST0).
const LOAD_FLOAT: u32 = 0x006a_7f50;
/// `009865d0` (engine map: `combatgroup.cpp`): the group's `CombatTarget`
/// for an actor, or null.
const TARGET_FOR: u32 = 0x0098_65d0;
/// `0097ede0` (engine map: `BGSWorldLocation::CheckSpace`): run on each
/// fresh 16-byte location local before use.
const LOCATION_INIT: u32 = 0x0097_ede0;
/// `00990890` (engine map: `combatgroupstrategy.cpp`): the member count.
const MEMBER_COUNT: u32 = 0x0099_0890;
/// `00903600` (engine map: `highprocess.cpp`): member `i`'s actor.
const MEMBER_ACTOR: u32 = 0x0090_3600;
/// Process slot +0x504: the `DetectionState` about an actor (two words:
/// the actor, 0), or null.
const SLOT_DETECTION_STATE: u32 = 0x504;
/// Process slot +0xF8: a detection event about an actor, or null.
const SLOT_DETECTION_EVENT: u32 = 0xf8;
/// `0066e590` (engine map name `BSSimpleList<DetectionState_P>::AddHead`,
/// folded code): initializes the local `DetectionState`.
const DETECTION_STATE_INIT: u32 = 0x0066_e590;
/// `00931850`: `MobileObject::GetCurrentProcessType` (engine map).
const PROCESS_TYPE: u32 = 0x0093_1850;
/// `00575650`: `TESObjectREFR::GetWorldLocation` (engine map), into a
/// 16-byte local.
const GET_WORLD_LOCATION: u32 = 0x0057_5650;
/// `00527a40`: `BGSWorldLocation::GetDistanceSquared` (engine map).
const DISTANCE_SQUARED: u32 = 0x0052_7a40;
/// `00403e20`: the address of a `Setting`'s float value.
const SETTING_VALUE: u32 = 0x0040_3e20;
/// `00ec62c0`: `_ftol2` (the value is passed as an `f64`).
const FTOL: u32 = 0x00ec_62c0;
/// Actor slot +0x428: the actor's combat controller (or null); slot
/// +0x42C (no arguments) is what `Script::SetActionFlag` gets.
const SLOT_COMBAT_CONTROLLER: u32 = 0x428;
const SLOT_ACTION_TARGET: u32 = 0x42c;
/// `004030b0`: the controller's target.
const CONTROLLER_TARGET: u32 = 0x0040_30b0;
/// `00586150`: the controller's combat state (thiscall, no arguments).
const CONTROLLER_STATE: u32 = 0x0058_6150;
/// `0099a360` (engine map: `combatstate.cpp`): asked with (actor, target).
const STATE_CHECK: u32 = 0x0099_a360;
/// `00575ca0`: `TESObjectREFR::GetSpace` (engine map).
const GET_SPACE: u32 = 0x0057_5ca0;
/// `00989010`: `BGSWorldLocation::SetLocation` (engine map): point, space.
const SET_LOCATION: u32 = 0x0098_9010;
/// `0097ef30`: whether `iSearchCount` is non-zero.
const IS_SEARCHING: u32 = 0x0097_ef30;
/// The `CombatDialogueManager` (`011f1708`) and `StartDialogue_ov2`
/// (`009839b0`, engine map).
const DIALOGUE_MANAGER: u32 = 0x011f_1708;
const START_DIALOGUE: u32 = 0x0098_39b0;
/// `005d43c0`: the actor's address + 0x44.
const ACTOR_PLUS_44: u32 = 0x005d_43c0;
/// `005ac750`: `Script::SetActionFlag` (engine map), cdecl.
const SET_ACTION_FLAG: u32 = 0x005a_c750;
/// `0040ebd0`: the larger of two floats (cdecl, ST0).
const FLOAT_MAX: u32 = 0x0040_ebd0;
/// `0098bfb0` (engine map: `combatgroup.cpp`): (location, radius, 0).
const ADD_SEARCH_LOCATION: u32 = 0x0098_bfb0;
/// `011dea3c`: the player character.
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;

/// `FLT_MAX` (`float`), negated for "never".
const FLT_MAX: u32 = 0x0108_d540;
/// `67108864.0` (`double`): squared distance under which a member counts
/// as detecting by proximity.
const PROXIMITY_SQUARED: u32 = 0x0108_a7a0;
/// `1.0` (`double`).
const ONE: u32 = 0x0101_2070;
/// `5.0` (`double`).
const EVENT_MAX_AGE: u32 = 0x0102_0998;
/// `5.0` (`float`).
const RADIUS_FLOOR: u32 = 0x0101_712c;
/// `20.0`, `55.0`, `2.0`, `40.0` (`double`s).
const LEVEL_DIVISOR: u32 = 0x0102_fc70;
const RADIUS_BASE: u32 = 0x0108_d6e0;
const LOW_LEVEL_DIVISOR: u32 = 0x0101_1590;
const LOW_RADIUS_BASE: u32 = 0x0103_5810;
/// Two `Setting`s: a detection level threshold and a time limit.
const LEVEL_SETTING: u32 = 0x011c_d45c;
const TIME_SETTING: u32 = 0x011c_e9b4;
/// "Not set" for `DetectionState::iDetectedEventLevel`.
const NO_EVENT_LEVEL: u32 = 0x7fff_ffff;

// The function's locals, in one stack block.
const LOCAL_SIZE: u32 = 0x80;
/// 16-byte location updated from the best-timed member's state.
const NEWEST_LOCATION: u32 = 0x00;
/// The target's world location.
const TARGET_LOCATION: u32 = 0x10;
/// The newest detection time seen (a `float` time stamp).
const NEWEST_TIME: u32 = 0x20;
/// A `DetectionState` built when a member is close enough.
const PROXIMITY_STATE: u32 = 0x24;
const MEMBER_LOCATION: u32 = 0x48;
const OTHER_LOCATION: u32 = 0x58;
const SEARCH_LOCATION: u32 = 0x68;
const FLOAT_TEMP: u32 = 0x78;

// Typed from 00988750
/// The size of `SearchLocations` (+0x110).
pub fn fn_00988750(e: &mut Engine, this: Ptr<CombatGroup>) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, this.addr() + CombatGroup::SEARCH_LOCATIONS)
    )
}

// Typed from 00988770
/// Element `index` of `SearchLocations` (+0x110).
pub fn fn_00988770(e: &mut Engine, this: Ptr<CombatGroup>, index: u32) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0098_ebc0,
        crate::dispatch::forward::combatgroup_forward_search_location_slot(
            e,
            crate::word_as(this.addr() + CombatGroup::SEARCH_LOCATIONS),
            crate::word_as(index)
        )
    )
    .into_ret()
    .u32()
}

// Typed from 00988790
/// Element `index` of `MemberArray` (+0x18).
pub fn fn_00988790(e: &mut Engine, this: Ptr<CombatGroup>, index: u32) -> u32 {
    typed_call!(
        crate::pathing::FAMILY,
        0x006d_ad90,
        crate::pathing::search::entry_14_of(
            e,
            crate::word_as(this.addr() + CombatGroup::MEMBER_ARRAY),
            crate::word_as(index)
        )
    )
    .into_ret()
    .u32()
}

/// `00435de0` on a stack word: the word the game stores for `bits`.
fn stored_float(e: &mut Engine, frame: u32, bits: u32) -> u32 {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_5de0,
        crate::cell_refs::methods::extradataobjects_construct(
            e,
            crate::word_as(frame + FLOAT_TEMP),
            crate::word_as(bits)
        )
    );
    e.mem.u32(frame + FLOAT_TEMP)
}

/// `-FLT_MAX` as pushed through the x87 stack.
fn never(e: &Engine) -> u32 {
    x87_quiet_bits(e.global::<u32>(FLT_MAX) ^ 0x8000_0000)
}

/// The combat clock as pushed through the x87 stack.
fn now_bits(e: &mut Engine) -> u32 {
    let now = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_5dd0,
        crate::cell_refs::fields::extradataobjects_read_hit_clock(e)
    )
    .into_ret()
    .f64() as f32;
    x87_quiet_bits(now.to_bits())
}

fn setting(e: &mut Engine, setting: u32) -> f32 {
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    e.mem.f32(value)
}

fn ftol(e: &mut Engine, value: f64) -> i32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    )
    .into_ret()
    .i32()
}

fn level_setting_int(e: &mut Engine) -> i32 {
    let value = setting(e, LEVEL_SETTING);
    ftol(e, value as f64)
}

fn load_float(e: &mut Engine, addr: u32) -> f64 {
    typed_call!(
        crate::pathing::FAMILY,
        0x006a_7f50,
        crate::pathing::search::first_float(e, crate::word_as(addr))
    )
    .into_ret()
    .f64()
}

fn dialogue_manager(e: &Engine) -> u32 {
    e.global(DIALOGUE_MANAGER)
}

fn copy_location(e: &mut Engine, to: u32, from: u32) {
    for i in 0..4 {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}

// Typed from 009887b0
/// Updates the group's `CombatTarget` for `target` and reports it:
/// `*detection_level` gets its `iDetectionLevel` (-100 when the group has
/// no such target), `*detected_time` its `fLastDetectedTimeStamp`
/// (`-FLT_MAX` without a target), and `*line_of_sight` / `*view_360` the
/// `DetectionState` flags of `actor` about the target.
///
/// When the target's detection was updated after the clock
/// (`fDetectionLevelUpdateTimeStamp` not before now), only `actor`'s own
/// state is read. Otherwise every member's state about the target is
/// visited (or a fresh state when member and target both have processes
/// and are within `sqrt(67108864)`): line-of-sight and 360° counts, the
/// highest detection level (raised to the event level when it is one above
/// the level setting; a member whose combat controller targets the target
/// and whose combat state `0099a360` refuses keeps the old level), and the
/// newest detected position when the old one has no space. The level is
/// then forced above the setting for a target noticed within a second,
/// search dialogue is started for an undetected target (`fLastDetected`
/// never set: members get `SetActionFlag(0x8000)` and topic 3, else topic
/// 9), and time stamps and locations are refreshed; a strong detection
/// event younger than 5 seconds adds a search location whose radius
/// grows with the event level.
#[allow(clippy::too_many_arguments)]
pub fn fn_009887b0(
    e: &mut Engine,
    this: Ptr<CombatGroup>,
    actor: Ptr,
    target: Ptr,
    detection_level: Ptr,
    detected_time: Ptr,
    line_of_sight: Ptr,
    view_360: Ptr,
) {
    e.with_stack(LOCAL_SIZE, |e, frame| {
        let frame = frame.addr();
        e.mem.set_u8(line_of_sight.addr(), 0);
        e.mem.set_u8(view_360.addr(), 0);
        e.mem.set_u32(detection_level.addr(), 0xffff_ff9c);
        let bits = never(e);
        let never_word = stored_float(e, frame, bits);
        e.mem.set_u32(detected_time.addr(), never_word);

        let entry: Ptr<CombatTarget> = typed_call!(
            crate::ai::FAMILY,
            0x0098_65d0,
            crate::ai::operations::combat_target_query(
                e,
                crate::word_as(this),
                crate::word_as(target)
            )
        )
        .into_ret()
        .ptr();
        if entry.is_null() {
            return;
        }
        let base = entry.addr();
        let entry_level = e.get(entry, CombatTarget::iDetectionLevel);
        let updated = load_float(e, base + 0x54);
        let now = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5dd0,
            crate::cell_refs::fields::extradataobjects_read_hit_clock(e)
        )
        .into_ret()
        .f64();
        if now > updated {
            update_target(
                e,
                this,
                actor,
                target,
                entry,
                entry_level,
                frame,
                line_of_sight,
                view_360,
            );
        } else {
            let state = if actor.is_null() {
                0
            } else {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                e.vcall(process, SLOT_DETECTION_STATE, &args![target, 0u32])
                    .u32()
            };
            if state != 0 {
                let state: Ptr<DetectionState> = Ptr::new(state);
                let los = e.get(state, DetectionState::bLineofSight);
                e.mem.set_u8(line_of_sight.addr(), los);
                let view = e.get(state, DetectionState::b360view);
                e.mem.set_u8(view_360.addr(), view);
            }
        }
        let level = e.get(entry, CombatTarget::iDetectionLevel);
        e.mem.set_u32(detection_level.addr(), level as u32);
        let detected = e.mem.u32(base + 0x50);
        e.mem.set_u32(detected_time.addr(), detected);
    });
}

/// The main path of [`fn_009887b0`] (the target's level is stale).
#[allow(clippy::too_many_arguments)]
fn update_target(
    e: &mut Engine,
    this: Ptr<CombatGroup>,
    actor: Ptr,
    target: Ptr,
    entry: Ptr<CombatTarget>,
    entry_level: i32,
    frame: u32,
    line_of_sight: Ptr,
    view_360: Ptr,
) {
    let base = entry.addr();
    let mut best_level: i32 = -100;
    let mut max_event_level: i32 = -100;
    let detected_location = base + CombatTarget::LAST_DETECTED_LOCATION;
    let track_newest = typed_call!(
        leaf::FAMILY,
        0x0084_e3a0,
        leaf::word_at_c(e, detected_location)
    ) == 0;
    let mut best_actor = 0u32;
    e.mem.set_u8(base + 0x65, 0);
    e.mem.set_u8(base + 0x64, 0);
    typed_call!(
        crate::forms::FAMILY,
        0x0097_ede0,
        crate::forms::actor_forms::bgsworldlocation_initialize_count(
            e,
            crate::word_as(frame + NEWEST_LOCATION)
        )
    );
    let bits = never(e);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_5de0,
        crate::cell_refs::methods::extradataobjects_construct(
            e,
            crate::word_as(frame + NEWEST_TIME),
            crate::word_as(bits)
        )
    );
    let count = typed_call!(
        crate::ai::FAMILY,
        0x0099_0890,
        crate::ai::methods::bs_simple_array_get_offset(e, crate::word_as(this))
    )
    .into_ret()
    .u32();

    for i in 0..count {
        let member = typed_call!(
            crate::ai::FAMILY,
            0x0090_3600,
            crate::ai::methods::highprocess_query_offset(
                e,
                crate::word_as(this),
                crate::word_as(i)
            )
        )
        .into_ret()
        .u32();
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, member));
        let mut state = e
            .vcall(process, SLOT_DETECTION_STATE, &args![target, 0u32])
            .u32();
        let local_state = frame + PROXIMITY_STATE;
        typed_call!(
            crate::forms::FAMILY,
            0x0066_e590,
            crate::forms::actorcause::fn_0066e590(e, crate::word_as(local_state))
        );
        if typed_call!(
            crate::ai::FAMILY,
            0x0093_1850,
            crate::ai::mobile_object::current_process_type(e, crate::word_as(member))
        )
        .into_ret()
        .u32()
            != 0
            && typed_call!(
                crate::ai::FAMILY,
                0x0093_1850,
                crate::ai::mobile_object::current_process_type(e, crate::word_as(target))
            )
            .into_ret()
            .u32()
                != 0
        {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5650,
                crate::cell_refs::operations::tes_object_refr_get_world_location(
                    e,
                    crate::word_as(member),
                    crate::word_as(frame + MEMBER_LOCATION)
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5650,
                crate::cell_refs::operations::tes_object_refr_get_world_location(
                    e,
                    crate::word_as(target),
                    crate::word_as(frame + OTHER_LOCATION)
                )
            );
            let distance = e
                .call(
                    DISTANCE_SQUARED,
                    &args![frame + MEMBER_LOCATION, frame + OTHER_LOCATION],
                )
                .f64();
            if distance < e.global::<f64>(PROXIMITY_SQUARED) {
                e.mem.set_u32(local_state + 8, 1);
                state = local_state;
            }
        }
        if state == 0 {
            continue;
        }
        let ptr: Ptr<DetectionState> = Ptr::new(state);
        if e.get(ptr, DetectionState::bLineofSight) != 0 {
            let n = e.mem.u8(base + 0x64);
            e.mem.set_u8(base + 0x64, n.wrapping_add(1));
        }
        if e.get(ptr, DetectionState::b360view) != 0 {
            let n = e.mem.u8(base + 0x65);
            e.mem.set_u8(base + 0x65, n.wrapping_add(1));
        }
        if member == actor.addr() {
            let los = e.get(ptr, DetectionState::bLineofSight);
            e.mem.set_u8(line_of_sight.addr(), los);
            let view = e.get(ptr, DetectionState::b360view);
            e.mem.set_u8(view_360.addr(), view);
        }
        let mut level = e.get(ptr, DetectionState::iLevel);
        let event_level = e.get(ptr, DetectionState::iDetectedEventLevel);
        if event_level != NO_EVENT_LEVEL {
            let event_level = event_level as i32;
            if max_event_level < event_level {
                max_event_level = event_level;
            }
            let threshold = level_setting_int(e);
            if level == threshold.wrapping_add(1) {
                let threshold = setting(e, LEVEL_SETTING);
                if (threshold as f64) < event_level as f64 {
                    let threshold = setting(e, LEVEL_SETTING);
                    level = ftol(e, threshold as f64);
                }
            }
        }
        let controller = e.vcall(member, SLOT_COMBAT_CONTROLLER, &args![]).u32();
        let refused = controller != 0
            && typed_call!(
                crate::magic::FAMILY,
                0x0040_30b0,
                crate::magic::alchemy_item::addiction_item(e, crate::word_as(controller))
            )
            .into_ret()
            .u32()
                == target.addr()
            && {
                let combat_state = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0058_6150,
                    crate::cell_refs::records::get_tes_world_space_p_music_type(
                        e,
                        crate::word_as(controller)
                    )
                )
                .addr();
                !typed_call!(
                    crate::ai::FAMILY,
                    0x0099_a360,
                    crate::ai::components::combatstate_test_p_last_target(
                        e,
                        crate::word_as(combat_state),
                        crate::word_as(member),
                        crate::word_as(target)
                    )
                )
                .into_ret()
                .bool()
            };
        if refused {
            if entry_level > best_level {
                best_level = entry_level;
                best_actor = member;
            }
        } else if level > best_level {
            best_level = level;
            best_actor = member;
        }
        if track_newest {
            let state_time = load_float(e, state + 0x18);
            let newest = load_float(e, frame + NEWEST_TIME);
            if newest < state_time {
                let space = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5ca0,
                    crate::cell_refs::components::tes_object_refr_get_space(
                        e,
                        crate::word_as(member)
                    )
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::ai::FAMILY,
                    0x0098_9010,
                    crate::ai::combat_groups::bgs_world_location_set_location(
                        e,
                        crate::word_as(frame + NEWEST_LOCATION),
                        crate::word_as(state + 0x0c),
                        crate::word_as(space)
                    )
                );
                let time = e.mem.u32(state + 0x18);
                e.mem.set_u32(frame + NEWEST_TIME, time);
            }
        }
    }

    let threshold = level_setting_int(e);
    if best_level <= threshold {
        let since = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5e00,
            crate::cell_refs::reference_updates::extradataobjects_query(
                e,
                crate::word_as(base + 0x60)
            )
        )
        .into_ret()
        .f64();
        let one: f64 = e.global(ONE);
        if since < one {
            let value = setting(e, LEVEL_SETTING);
            best_level = ftol(e, (x87_step(value as f64) + one).value());
        }
    }

    if typed_call!(
        crate::ai::FAMILY,
        0x0097_ef30,
        crate::ai::methods::get_offset_3(e, crate::word_as(this))
    )
    .into_ret()
    .bool()
        && entry_level <= 0
        && best_level > 0
    {
        let last_detected = load_float(e, base + 0x50);
        let never_time = -(e.global::<f32>(FLT_MAX) as f64);
        if never_time == last_detected {
            for j in 0..count {
                let member = typed_call!(
                    crate::ai::FAMILY,
                    0x0090_3600,
                    crate::ai::methods::highprocess_query_offset(
                        e,
                        crate::word_as(this),
                        crate::word_as(j)
                    )
                )
                .into_ret()
                .u32();
                if member != e.global::<u32>(PLAYER_CHARACTER) {
                    let flags = typed_call!(
                        crate::scripts::FAMILY,
                        0x005d_43c0,
                        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                            e,
                            crate::word_as(member)
                        )
                    )
                    .into_ret()
                    .u32();
                    let action = e.vcall(member, SLOT_ACTION_TARGET, &args![]).u32();
                    e.call(SET_ACTION_FLAG, &args![action, flags, 0x8000u32]);
                }
            }
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0098_39b0,
                crate::ai::dialogue::start_line(
                    e,
                    crate::word_as(dialogue_manager(e)),
                    crate::word_as(best_actor),
                    crate::word_as(target),
                    crate::word_as(4u32),
                    crate::word_as(3u32),
                    crate::word_as(1u32),
                    crate::word_as(0u32)
                )
            );
        } else {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0098_39b0,
                crate::ai::dialogue::start_line(
                    e,
                    crate::word_as(dialogue_manager(e)),
                    crate::word_as(best_actor),
                    crate::word_as(target),
                    crate::word_as(4u32),
                    crate::word_as(9u32),
                    crate::word_as(1u32),
                    crate::word_as(0u32)
                )
            );
        }
    }

    e.set(entry, CombatTarget::iDetectionLevel, best_level);
    let bits = now_bits(e);
    let word = stored_float(e, frame, bits);
    e.mem.set_u32(base + 0x54, word);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5650,
        crate::cell_refs::operations::tes_object_refr_get_world_location(
            e,
            crate::word_as(target),
            crate::word_as(frame + TARGET_LOCATION)
        )
    );
    if best_level > 0 {
        let bits = now_bits(e);
        let word = stored_float(e, frame, bits);
        e.mem.set_u32(base + 0x50, word);
    }
    let since_detected = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_5e00,
        crate::cell_refs::reference_updates::extradataobjects_query(e, crate::word_as(base + 0x50))
    )
    .into_ret()
    .f64();
    let limit = setting(e, TIME_SETTING);
    if limit as f64 > since_detected {
        copy_location(e, detected_location, frame + TARGET_LOCATION);
    } else if track_newest {
        copy_location(e, detected_location, frame + NEWEST_LOCATION);
    }
    let threshold = level_setting_int(e);
    if best_level > threshold {
        let bits = now_bits(e);
        let word = stored_float(e, frame, bits);
        e.mem.set_u32(base + 0x58, word);
        copy_location(
            e,
            base + CombatTarget::LAST_NOTICED_LOCATION,
            frame + TARGET_LOCATION,
        );
        let search_count = e.mem.u16(this.addr() + 0xd0);
        e.set(entry, CombatTarget::sLastSearchNoticed, search_count);
    }
    if e.mem.u8(base + 0x65) != 0 {
        copy_location(
            e,
            base + CombatTarget::LAST_SEEN_LOCATION,
            frame + TARGET_LOCATION,
        );
        let bits = now_bits(e);
        let word = stored_float(e, frame, bits);
        e.mem.set_u32(base + 0x4c, word);
    }

    let threshold = setting(e, LEVEL_SETTING);
    if (threshold as f64) < max_event_level as f64
        && typed_call!(
            crate::ai::FAMILY,
            0x0097_ef30,
            crate::ai::methods::get_offset_3(e, crate::word_as(this))
        )
        .into_ret()
        .bool()
    {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target));
        let event = e.vcall(process, SLOT_DETECTION_EVENT, &args![target]).u32();
        if event == 0 {
            return;
        }
        let age = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5e00,
            crate::cell_refs::reference_updates::extradataobjects_query(
                e,
                crate::word_as(event + 0x10)
            )
        )
        .into_ret()
        .f64();
        if !(age < e.global::<f64>(EVENT_MAX_AGE)) {
            return;
        }
        let event_time = load_float(e, event + 0x10);
        let handled = load_float(e, base + 0x5c);
        if !(handled < event_time) {
            return;
        }
        let radius: f32 = if max_event_level > 0 {
            let floor = x87_quiet_bits(e.global::<u32>(RADIUS_FLOOR));
            let scaled =
                (x87_step(max_event_level as f64) / e.global::<f64>(LEVEL_DIVISOR)).single();
            let larger = typed_call!(
                crate::draw_f::FAMILY,
                0x0040_ebd0,
                crate::draw_f::helpers::float_min(
                    e,
                    crate::word_as(x87_quiet_bits(scaled.to_bits())),
                    crate::word_as(floor)
                )
            )
            .into_ret()
            .f64();
            (x87_step(larger) + e.global::<f64>(RADIUS_BASE)).single()
        } else {
            let threshold = level_setting_int(e);
            let difference = max_event_level.wrapping_sub(threshold);
            (x87_step(difference as f64) / e.global::<f64>(LOW_LEVEL_DIVISOR)
                + e.global::<f64>(LOW_RADIUS_BASE))
            .single()
        };
        typed_call!(
            crate::forms::FAMILY,
            0x0097_ede0,
            crate::forms::actor_forms::bgsworldlocation_initialize_count(
                e,
                crate::word_as(frame + SEARCH_LOCATION)
            )
        );
        let space = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5ca0,
            crate::cell_refs::components::tes_object_refr_get_space(e, crate::word_as(target))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::ai::FAMILY,
            0x0098_9010,
            crate::ai::combat_groups::bgs_world_location_set_location(
                e,
                crate::word_as(frame + SEARCH_LOCATION),
                crate::word_as(event + 4),
                crate::word_as(space)
            )
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0098_bfb0,
            crate::ai::combat_roster::add_search_location(
                e,
                crate::word_as(this),
                crate::word_as(frame + SEARCH_LOCATION),
                crate::word_as(x87_quiet_bits(radius.to_bits())),
                crate::word_as(0u32)
            )
        );
        let stamp = e.mem.u32(event + 0x10);
        e.mem.set_u32(base + 0x5c, stamp);
    }
}

impl CombatGroup {
    /// `TargetArray` (`BSSimpleArray<CombatTarget, 1024>`).
    pub const TARGET_ARRAY: u32 = 0x08;
    /// `MemberArray` (`BSSimpleArray<CombatMember, 1024>`).
    pub const MEMBER_ARRAY: u32 = 0x18;
    /// `ChooseStrategyTimer`, `UpdateStrategyTimer` (`CombatTimer`s).
    pub const CHOOSE_STRATEGY_TIMER: u32 = 0x30;
    pub const UPDATE_STRATEGY_TIMER: u32 = 0x38;
    /// `AvoidThreatDialogueTimer`, `CombatStrengthTimer`.
    pub const AVOID_THREAT_DIALOGUE_TIMER: u32 = 0x48;
    pub const COMBAT_STRENGTH_TIMER: u32 = 0x50;
    /// `DetectionDialogueTimers`: ten `CombatTimer`s.
    pub const DETECTION_DIALOGUE_TIMERS: u32 = 0x58;
    /// `TargetUpdateTimer`, `ClusterUpdateTimer`, `CombatMusicUpdateTimer`.
    pub const TARGET_UPDATE_TIMER: u32 = 0xa8;
    pub const CLUSTER_UPDATE_TIMER: u32 = 0xb0;
    pub const COMBAT_MUSIC_UPDATE_TIMER: u32 = 0xb8;
    /// `SearchUpdateTimer`, `SearchAreaUpdateTimer`.
    pub const SEARCH_UPDATE_TIMER: u32 = 0xd8;
    pub const SEARCH_AREA_UPDATE_TIMER: u32 = 0xe0;
    /// `SearchCenter` (`BGSWorldLocation`).
    pub const SEARCH_CENTER: u32 = 0xf0;
    /// `SearchFocalPoint` (`NiPoint3`).
    pub const SEARCH_FOCAL_POINT: u32 = 0x100;
    /// `SearchLocations` (`BSSimpleArray<CombatSearchLocation, 1024>`).
    pub const SEARCH_LOCATIONS: u32 = 0x110;
    /// `SearchTeleportDoors` (`BSSimpleArray<CombatSearchDoor, 1024>`).
    pub const SEARCH_TELEPORT_DOORS: u32 = 0x120;
    /// `ClusterArray` (`BSSimpleArray<CombatGroupCluster *, 1024>`).
    pub const CLUSTER_ARRAY: u32 = 0x138;
}

impl CombatTarget {
    /// `LastNoticedLocation` (a `BGSWorldLocation`).
    pub const LAST_NOTICED_LOCATION: u32 = 0x08;
    /// `LastDetectedLocation`.
    pub const LAST_DETECTED_LOCATION: u32 = 0x18;
    /// `LastSeenLocation`.
    pub const LAST_SEEN_LOCATION: u32 = 0x28;
    /// `LastAttackedMemberLocation`.
    pub const LAST_ATTACKED_MEMBER_LOCATION: u32 = 0x38;
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0098_8750, fn_00988750(Ptr<CombatGroup>) -> u32),
        entry!(0x0098_8770, fn_00988770(Ptr<CombatGroup>, u32) -> u32),
        entry!(0x0098_8790, fn_00988790(Ptr<CombatGroup>, u32) -> u32),
        entry!(
            0x0098_87b0,
            fn_009887b0(Ptr<CombatGroup>, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
    ]
}
