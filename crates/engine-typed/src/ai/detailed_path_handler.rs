use engine_core::prelude::*;
use engine_core::types::{BSSimpleList, NiPoint3};
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `ActorMover` (Xbox PDB), 0x88 bytes on the PC.
    pub struct ActorMover: 0x88 {
        /// `LookAtPoint` (Xbox PDB): the point the actor faces.
        0x04 LookAtPoint: Inline<NiPoint3>,
        /// `CachedMoveDelta` (Xbox PDB): the movement of the last update.
        0x10 CachedMoveDelta: Inline<NiPoint3>,
        /// `spCurrentRequest` (Xbox PDB): `NiPointer<PathingRequest>`.
        0x1C spCurrentRequest: Ptr,
        /// `spCurrentPath` (Xbox PDB): `NiPointer<PathingSolution>`.
        0x20 spCurrentPath: Ptr,
        /// `pCurrentPathHandler` (Xbox PDB): `ActorPathHandler*`.
        0x24 pCurrentPathHandler: Ptr,
        /// `pActor` (Xbox PDB): `Actor*`.
        0x28 pActor: Ptr,
        /// `DetectionDoorID` (Xbox PDB).
        0x2C DetectionDoorID: u32,
        /// `spMessageQueue` (Xbox PDB): `NiPointer<ActorPathingMessageQueue>`.
        0x30 spMessageQueue: Ptr,
        /// `uiPreferredMoveMode` (Xbox PDB): the constructor stores `0x101`.
        0x34 uiPreferredMoveMode: u32,
        /// `uiForcedMoveMode` (Xbox PDB).
        0x38 uiForcedMoveMode: u32,
        /// `iCachedLastValidMoveMode` (Xbox PDB).
        0x3C iCachedLastValidMoveMode: u32,
        /// `iPreviousNode` (Xbox PDB).
        0x40 iPreviousNode: u16,
        /// `iNextNode` (Xbox PDB).
        0x42 iNextNode: u16,
        /// `FailedPathDestination` (Xbox PDB).
        0x44 FailedPathDestination: Inline<crate::pathing::layout::PathingLocation>,
        /// `eState` (Xbox PDB, `ACTOR_MOVER_STATE`; stored as a dword).
        0x6C eState: u32,
        /// `bPathingFailed` (Xbox PDB).
        0x70 bPathingFailed: bool,
        /// `bForceMoveMode` (Xbox PDB).
        0x71 bForceMoveMode: bool,
        /// `bStopMovementNextUpdate` (Xbox PDB).
        0x72 bStopMovementNextUpdate: bool,
        /// `bFaceTargetPoint` (Xbox PDB).
        0x73 bFaceTargetPoint: bool,
        /// `bWaitingForPath` (Xbox PDB).
        0x74 bWaitingForPath: bool,
        /// `bActorChangedProcessLevel` (Xbox PDB).
        0x75 bActorChangedProcessLevel: bool,
        /// `bInDialog` (Xbox PDB).
        0x76 bInDialog: bool,
        /// `bHaveValidDeltaThisFrame` (Xbox PDB).
        0x77 bHaveValidDeltaThisFrame: bool,
        /// `bStopCurrentMoveAnim` (Xbox PDB).
        0x78 bStopCurrentMoveAnim: bool,
        /// `iLastFailureTimeStamp` (Xbox PDB).
        0x7C iLastFailureTimeStamp: u32,
        /// `iFirstFailureTimeStamp` (Xbox PDB).
        0x80 iFirstFailureTimeStamp: u32,
        /// `iContinuedFailureCount` (Xbox PDB).
        0x84 iContinuedFailureCount: i32,
    }
}

layout! {
    /// `DetailedActorPathHandler` (Xbox PDB), 0xE4 bytes on the PC (the
    /// operator new in `ActorMover` asks for 0xE4); the Xbox build's debug
    /// fields after +0xE2 (`spAvoidanceDebugGeometry`, ...) are not there.
    /// Offsets checked against the constructors.
    pub struct DetailedActorPathHandler: 0xE4 {
        /// `pActor` (Xbox PDB, `ActorPathHandler`): `Actor*`.
        0x04 pActor: Ptr,
        /// `pActorMover` (Xbox PDB, `ActorPathHandler`): `ActorMover*`.
        0x08 pActorMover: Ptr,
        /// `spPath` (Xbox PDB): `NiPointer<PathingSolution>`.
        0x0C spPath: Ptr,
        /// `spRequest` (Xbox PDB): `NiPointer<PathingRequest>`.
        0x10 spRequest: Ptr,
        /// `fTetherMinMove` (Xbox PDB).
        0x14 fTetherMinMove: f32,
        /// `fTetherDistFromActor` (Xbox PDB).
        0x18 fTetherDistFromActor: f32,
        /// `MoveDelta` (Xbox PDB).
        0x1C MoveDelta: Inline<NiPoint3>,
        /// `BlockedTargetPoint` (Xbox PDB).
        0x28 BlockedTargetPoint: Inline<NiPoint3>,
        /// `TetherTargetPoint` (Xbox PDB).
        0x34 TetherTargetPoint: Inline<NiPoint3>,
        /// `LastLocation` (Xbox PDB).
        0x40 LastLocation: Inline<NiPoint3>,
        /// `LastTetherPoint` (Xbox PDB).
        0x4C LastTetherPoint: Inline<NiPoint3>,
        /// `ActorAvoidList` (Xbox PDB): `BSSimpleList<Actor *>`.
        0x58 ActorAvoidList: Inline<BSSimpleList>,
        /// `MoveMode` (Xbox PDB).
        0x60 MoveMode: u32,
        /// `iCurrentNodeIndex` (Xbox PDB).
        0x64 iCurrentNodeIndex: u32,
        /// `fRotateGoal` (Xbox PDB).
        0x68 fRotateGoal: f32,
        /// `fPathLength` (Xbox PDB).
        0x6C fPathLength: f32,
        /// `fCurrentSplineT` (Xbox PDB).
        0x70 fCurrentSplineT: f32,
        /// `fActorAvoidanceTimer` (Xbox PDB).
        0x74 fActorAvoidanceTimer: f32,
        /// `fAvoidanceDetectionValue` (Xbox PDB).
        0x78 fAvoidanceDetectionValue: f32,
        /// `iUnblockDirection` (Xbox PDB).
        0x7C iUnblockDirection: i32,
        /// `fAlternateFacingAngle` (Xbox PDB).
        0x80 fAlternateFacingAngle: f32,
        /// `fBlockedStartAngle` (Xbox PDB).
        0x84 fBlockedStartAngle: f32,
        /// `fBlockTime` (Xbox PDB).
        0x88 fBlockTime: f32,
        /// `fTimeInAnim` (Xbox PDB).
        0x8C fTimeInAnim: f32,
        /// `fRunWalkTime` (Xbox PDB).
        0x90 fRunWalkTime: f32,
        /// `fMinRotateTime` (Xbox PDB).
        0x94 fMinRotateTime: f32,
        /// `fWaitTime` (Xbox PDB).
        0x98 fWaitTime: f32,
        /// `fLastFrameMinMoveDelta` (Xbox PDB).
        0x9C fLastFrameMinMoveDelta: f32,
        /// `LastFrameMinMoveDelta` (Xbox PDB).
        0xA0 LastFrameMinMoveDelta: Inline<NiPoint3>,
        /// `fGoalRadiusSqr` (Xbox PDB).
        0xAC fGoalRadiusSqr: f32,
        /// `fFallTime` (Xbox PDB).
        0xB0 fFallTime: f32,
        /// `fDistanceTraveled` (Xbox PDB).
        0xB4 fDistanceTraveled: f32,
        /// `fIgnoreLookAtPointTimer` (Xbox PDB).
        0xB8 fIgnoreLookAtPointTimer: f32,
        /// `fLastRotationApplied` (Xbox PDB).
        0xBC fLastRotationApplied: f32,
        /// `bIgnoreInitialRotation` (Xbox PDB).
        0xC0 bIgnoreInitialRotation: bool,
        /// `bIgnoreInitialRotationKeepActorHeading` (Xbox PDB).
        0xC1 bIgnoreInitialRotationKeepActorHeading: bool,
        /// `fIgnoreInitialRotationTetherParam` (Xbox PDB).
        0xC4 fIgnoreInitialRotationTetherParam: f32,
        /// `eState` (Xbox PDB, `PATH_HANDLER_STATE`).
        0xC8 eState: u32,
        /// `eBlendRunning` (Xbox PDB, `PATH_RUNNING_BLEND`).
        0xCC eBlendRunning: u32,
        /// `eAvoidState` (Xbox PDB, `PATH_AVOID_STATE`).
        0xD0 eAvoidState: u32,
        /// `eDoorState` (Xbox PDB, `PATH_HANDLER_DOOR_STATE`).
        0xD4 eDoorState: u32,
        /// `pCurrentDoor` (Xbox PDB): `TESObjectREFR*`.
        0xD8 pCurrentDoor: Ptr,
        /// `bRotateMode` (Xbox PDB).
        0xDC bRotateMode: bool,
        /// `bRotateCCW` (Xbox PDB).
        0xDD bRotateCCW: bool,
        /// `bMovementBlocked` (Xbox PDB).
        0xDE bMovementBlocked: bool,
        /// `bEndUpdatePath` (Xbox PDB).
        0xDF bEndUpdatePath: bool,
        /// `bWaitingForUpdate` (Xbox PDB).
        0xE0 bWaitingForUpdate: bool,
        /// `bIgnoreLookAtPoint` (Xbox PDB).
        0xE1 bIgnoreLookAtPoint: bool,
        /// `bDeltaComputedThisFrame` (Xbox PDB).
        0xE2 bDeltaComputedThisFrame: bool,
    }
}

/// Short name for the handler in this file.
type H = DetailedActorPathHandler;

// Data the code reads from the exe.
/// A global `NiPoint3` the code copies word by word as the "no point" value
/// (three words at `011f426c`; its name is not confirmed).
pub(crate) const NO_POINT: u32 = 0x011f_426c;
/// `double` 0.0 (`01012060`).
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// `double` 100.0 (`01017a40`).
const HUNDRED: u32 = 0x0101_7a40;
/// `this + 4` (`00717e50`).
const PLUS_4: u32 = 0x0071_7e50;
const LOCATION_FROM_REFERENCE: u32 = 0x006d_cd70;
const LOCATION_RESOLVE_NAVMESH: u32 = 0x006d_d6f0;
/// The reference's name source: `00474cb0` (0 while the guard byte
/// `011c40c8` is set, else `0044a670` of what the actor's slot 0x130
/// returns when that is not null), then the slot itself, or
/// `TESObjectREFR`'s name (`0055d520`).
const HAS_NAME: u32 = 0x0047_4cb0;
const ACTOR_SLOT_NAME: u32 = 0x130;
const REFERENCE_NAME: u32 = 0x0055_d520;
/// The game's log line (`005b5e40`, cdecl, printf arguments).
const LOG_MESSAGE: u32 = 0x005b_5e40;
/// "PATHFINDING: Actor %s failed pathing due to goal Z difference %f,
/// being too large" (`010924b0`).
const GOAL_Z_MESSAGE: u32 = 0x0109_24b0;
/// `double` 25600.0 (`01092508`): the squared distance to the last node
/// within which `CheckGoalReached` keeps updating the path's end.
const END_UPDATE_RANGE_SQUARED: u32 = 0x0109_2508;
/// `float` 25.0 (`011a5d00`).
const GOAL_MIN_DISTANCE: u32 = 0x011a_5d00;
/// `float` 64.0 (`0101e6ec`) and 128.0 (`0101e704`): the distances
/// `WarpToNextNode` uses.
const WARP_MIN_DISTANCE: u32 = 0x0101_e6ec;
const WARP_TETHER_DISTANCE: u32 = 0x0101_e704;
/// `double` 0.6000000238418579 (`010290b8`).
const WARP_END_FACTOR: u32 = 0x0102_90b8;

// Actor virtual slots.
const ACTOR_SLOT_LOCATION: u32 = 0x1f4;

/// `float` from memory loaded and stored again through the FPU.
fn fld(e: &Engine, addr: u32) -> f32 {
    x87_quiet(e.mem.f32(addr))
}

/// Three words copied with `MOV`s.
fn copy_point(e: &mut Engine, dst: u32, src: u32) {
    for i in 0..3 {
        let w = e.mem.u32(src + 4 * i);
        e.mem.set_u32(dst + 4 * i, w);
    }
}

fn path_of(e: &mut Engine, this: Ptr<H>) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr() + H::spPath.off)
    )
}

fn request_of(e: &mut Engine, this: Ptr<H>) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr() + H::spRequest.off)
    )
}

fn actor_location(e: &mut Engine, this: Ptr<H>) -> u32 {
    let actor = e.get(this, H::pActor).addr();
    e.vcall(actor, ACTOR_SLOT_LOCATION, &[]).u32()
}

fn mover_of(e: &Engine, this: Ptr<H>) -> u32 {
    e.get(this, H::pActorMover).addr()
}

fn double(e: &Engine, addr: u32) -> f64 {
    e.global::<f64>(addr)
}

/// `MoveDelta` and the last frame's delta set to the "no point" value and
/// `fLastFrameMinMoveDelta` to 0 (the same stores in several functions).
fn clear_frame_delta(e: &mut Engine, this: Ptr<H>) {
    copy_point(e, this.addr() + H::MoveDelta.off, NO_POINT);
    e.set(this, H::fLastFrameMinMoveDelta, 0.0);
    copy_point(e, this.addr() + H::LastFrameMinMoveDelta.off, NO_POINT);
}

/// Writes the triangle flag test of `IsDoorInPath` into `filter + 0x0A`:
/// whether the location's triangle has flag 0x1000.
fn door_triangle_flag(
    e: &mut Engine,
    location: Ptr,
    navmesh_holder: Ptr,
    triangle: Ptr,
    filter: Ptr,
) {
    if typed_call!(
        crate::pathing::FAMILY,
        0x006d_d640,
        crate::pathing::location::mesh_and_triangle(
            e,
            crate::word_as(location),
            crate::word_as(navmesh_holder),
            crate::word_as(triangle)
        )
    )
    .into_ret()
    .bool()
    {
        let index = e.mem.u16(triangle.addr()) as u32;
        let navmesh = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, navmesh_holder)
        );
        let found = typed_call!(
            crate::pathing::FAMILY,
            0x0055_82f0,
            crate::pathing::navmesh::triangle(e, crate::word_as(navmesh), crate::word_as(index))
        )
        .addr();
        if found != 0 {
            let flag = typed_call!(
                crate::pathing::FAMILY,
                0x0069_1140,
                crate::pathing::navmesh::has_flags(
                    e,
                    crate::word_as(found),
                    crate::word_as(0x1000u32)
                )
            )
            .into_ret()
            .u8();
            e.mem.set_u8(filter.addr() + 0x0a, flag);
        }
    }
}

/// Any of the three flags of a `DoorInPathFilter` (+8, +9, +0xA).
fn door_filter_hit(e: &Engine, filter: Ptr) -> bool {
    e.mem.u8(filter.addr() + 8) != 0
        || e.mem.u8(filter.addr() + 9) != 0
        || e.mem.u8(filter.addr() + 0x0a) != 0
}

// Typed from 009e8000
/// `DetailedActorPathHandler::CheckGoalReached` (Xbox PDB): 5 when the
/// actor has reached the goal, 2 when the path failed on the goal's height,
/// otherwise 0.
///
/// While `bEndUpdatePath` is set the path's end is still being updated:
/// near the end (the current node two before the last and within 160 units
/// of the next one, or past it) the check `006d5340` decides (1: the goal;
/// 2 or 3: `bEndUpdatePath` from the end node's flag 4 and the mover's
/// `iNextNode` from the path's dword at +0x1C; else `bEndUpdatePath` ends).
///
/// Otherwise the goal is the end node's point (or, when the path's byte at
/// +0x40 is clear and its dword at +0x1C names its last node, that node's
/// point); it is reached within `fGoalRadiusSqr` (horizontal, squared).
/// With the request's byte at +0x9C set and both the radius and the
/// distance above 25, a tether point that has stopped moving towards the
/// goal while there is no avoidance and no block does not count. Then the
/// height difference decides: against the request's float at +0x70, or,
/// with the actor's byte at +0x14D set, against the smaller of that and
/// the actor's height. An actor two nodes or less from the end with too
/// large a difference fails (and the reason is logged).
pub fn detailed_actor_path_handler_check_goal_reached(e: &mut Engine, this: Ptr<H>) -> u32 {
    if e.get(this, H::bEndUpdatePath) {
        return check_goal_while_updating_end(e, this);
    }
    e.with_stack(0x54, |e, block| {
        let goal = block;
        let difference = block.byte_add(0x0c);
        let copy = block.byte_add(0x18);
        let result = block.byte_add(0x24);
        let along = block.byte_add(0x30);
        let to_actor = block.byte_add(0x3c);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, goal));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, difference));
        let path = path_of(e, this);
        let mut node = None;
        if !typed_call!(
            crate::pathing::FAMILY,
            0x006b_05d0,
            crate::pathing::search::byte_at_40(e, crate::word_as(path))
        )
        .into_ret()
        .bool()
        {
            let path = path_of(e, this);
            let index = typed_call!(
                crate::pathing::FAMILY,
                0x0044_1110,
                crate::pathing::location::world_space(e, crate::word_as(path))
            )
            .into_ret()
            .u32();
            let path = path_of(e, this);
            let count = typed_call!(
                crate::scripts::FAMILY,
                0x005a_4320,
                crate::scripts::conditions_p2::fn_005a4320(e, crate::word_as(path))
            )
            .into_ret()
            .u32();
            if index == count.wrapping_sub(1) {
                let path = path_of(e, this);
                let index = typed_call!(
                    crate::pathing::FAMILY,
                    0x0044_1110,
                    crate::pathing::location::world_space(e, crate::word_as(path))
                )
                .into_ret()
                .u32();
                let path = path_of(e, this);
                node = Some(
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x006e_78b0,
                        crate::pathing::search::solution_node(
                            e,
                            crate::word_as(path),
                            crate::word_as(index)
                        )
                    )
                    .into_ret()
                    .u32(),
                );
            }
        }
        let node = match node {
            Some(node) => node,
            None => {
                let path = path_of(e, this);
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006b_05a0,
                    crate::pathing::smoother_pov::last_node(e, crate::word_as(path))
                )
                .addr()
            }
        };
        let point = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0071_7e50,
            crate::ai::baseprocess::fn_00717e50(e, crate::word_as(node))
        );
        let copied = typed_call!(
            crate::scripts::FAMILY,
            0x005c_3420,
            crate::scripts::quest_commands::copy_position_words(
                e,
                crate::word_as(point),
                crate::word_as(copy)
            )
        )
        .addr();
        copy_point(e, goal.addr(), copied);
        let location = actor_location(e, this);
        let offset = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(goal),
                crate::word_as(result),
                crate::word_as(location)
            )
        )
        .addr();
        copy_point(e, difference.addr(), offset);
        let distance = typed_call!(
            crate::pathing::FAMILY,
            0x0059_5c80,
            crate::pathing::point::length_xy_squared(e, crate::word_as(difference))
        )
        .into_ret()
        .f64() as f32;
        let radius = e.get(this, H::fGoalRadiusSqr);
        let within = distance <= radius;
        if !within {
            return 0;
        }
        let mut reached = true;
        let request = request_of(e, this);
        if typed_call!(
            crate::ai::FAMILY,
            0x009e_8670,
            crate::ai::fields::detailedactorpathhandler_read_u8_at_9c(
                e,
                crate::word_as(Ptr::<()>::new(request))
            )
        )
        .into_ret()
        .u8()
            != 0
        {
            let minimum = e.mem.f32(GOAL_MIN_DISTANCE);
            if minimum < e.get(this, H::fGoalRadiusSqr) && minimum < distance {
                let tether = this.addr() + H::TetherTargetPoint.off;
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9ef0,
                    crate::pathing::point::subtract(
                        e,
                        crate::word_as(tether),
                        crate::word_as(along),
                        crate::word_as(this.addr() + H::LastTetherPoint.off)
                    )
                );
                e.mem.set_f32(along.addr() + 8, 0.0);
                let location = actor_location(e, this);
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9ef0,
                    crate::pathing::point::subtract(
                        e,
                        crate::word_as(tether),
                        crate::word_as(to_actor),
                        crate::word_as(location)
                    )
                );
                e.mem.set_f32(to_actor.addr() + 8, 0.0);
                let dot = typed_call!(
                    leaf::FAMILY,
                    0x004b_6190,
                    leaf::point3_dot(e, along, to_actor)
                )
                .into_ret()
                .f64() as f32;
                if dot as f64 >= double(e, ZERO_DOUBLE)
                    && e.get(this, H::fAvoidanceDetectionValue) as f64 == double(e, ZERO_DOUBLE)
                    && e.get(this, H::fBlockTime) as f64 == double(e, ZERO_DOUBLE)
                {
                    reached = false;
                }
            }
        }
        if !reached {
            return 0;
        }
        let actor = e.get(this, H::pActor).addr();
        let height_difference = |e: &mut Engine| {
            let z = x87_quiet(e.mem.f32(difference.addr() + 8));
            typed_call!(
                crate::pathing::FAMILY,
                0x0040_8840,
                crate::pathing::point::abs(e, crate::word_as(z.to_bits()))
            )
            .into_ret()
            .f64()
        };
        if !typed_call!(
            crate::dispatch::FAMILY,
            0x005a_2030,
            crate::dispatch::refs::byte_14d(e, crate::word_as(actor))
        )
        .into_ret()
        .bool()
        {
            let z_abs = height_difference(e);
            let request = request_of(e, this);
            let allowed = typed_call!(
                crate::forms::FAMILY,
                0x0051_b860,
                crate::forms::fallout_shared::float_70(e, crate::word_as(request))
            )
            .into_ret()
            .f64();
            if allowed >= z_abs {
                return 5;
            }
            let index = e.get(this, H::iCurrentNodeIndex);
            let path = path_of(e, this);
            let count = typed_call!(
                crate::ai::FAMILY,
                0x008b_6800,
                crate::ai::actor_steps::count_at_20(e, crate::word_as(path))
            )
            .into_ret()
            .u32();
            if index.wrapping_add(1) < count
                || typed_call!(
                    crate::dispatch::FAMILY,
                    0x005a_2030,
                    crate::dispatch::refs::byte_14d(e, crate::word_as(actor))
                )
                .into_ret()
                .bool()
            {
                return 0;
            }
            let name = if e.call(HAS_NAME, &args![actor]).u32() != 0 {
                e.vcall(actor, ACTOR_SLOT_NAME, &[]).u32()
            } else {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_d520,
                    crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
                )
            };
            let z_abs = height_difference(e);
            e.call(LOG_MESSAGE, &args![GOAL_Z_MESSAGE, name, z_abs]);
            2
        } else {
            let height = typed_call!(
                crate::ai::FAMILY,
                0x0088_53a0,
                crate::ai::actor_update::height(e, crate::word_as(actor))
            )
            .into_ret()
            .f64() as f32;
            let request = request_of(e, this);
            let allowed = typed_call!(
                crate::forms::FAMILY,
                0x0051_b860,
                crate::forms::fallout_shared::float_70(e, crate::word_as(request))
            )
            .into_ret()
            .f64() as f32;
            let limit = typed_call!(
                crate::draw_f::FAMILY,
                0x0040_ebd0,
                crate::draw_f::helpers::float_min(
                    e,
                    crate::word_as(allowed.to_bits()),
                    crate::word_as(height.to_bits())
                )
            )
            .into_ret()
            .f64() as f32;
            let z_abs = height_difference(e);
            if limit as f64 >= z_abs {
                5
            } else {
                0
            }
        }
    })
}

/// `CheckGoalReached` while `bEndUpdatePath` is set.
fn check_goal_while_updating_end(e: &mut Engine, this: Ptr<H>) -> u32 {
    let index = e.get(this, H::iCurrentNodeIndex);
    let path = path_of(e, this);
    if index.wrapping_add(2)
        < typed_call!(
            crate::ai::FAMILY,
            0x008b_6800,
            crate::ai::actor_steps::count_at_20(e, crate::word_as(path))
        )
        .into_ret()
        .u32()
    {
        return 0;
    }
    e.with_stack(0x24, |e, block| {
        let offset = block;
        let copy = block.byte_add(0x0c);
        let result = block.byte_add(0x18);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, offset));
        let index = e.get(this, H::iCurrentNodeIndex);
        let path = path_of(e, this);
        let count = typed_call!(
            crate::ai::FAMILY,
            0x008b_6800,
            crate::ai::actor_steps::count_at_20(e, crate::word_as(path))
        )
        .into_ret()
        .u32();
        if index.wrapping_add(2) == count {
            let location = actor_location(e, this);
            let index = e.get(this, H::iCurrentNodeIndex);
            let path = path_of(e, this);
            let node = typed_call!(
                crate::pathing::FAMILY,
                0x006e_7970,
                crate::pathing::solution::current_node(
                    e,
                    crate::word_as(path),
                    crate::word_as(index)
                )
            )
            .addr();
            let point = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0071_7e50,
                crate::ai::baseprocess::fn_00717e50(e, crate::word_as(node))
            );
            let copied = typed_call!(
                crate::scripts::FAMILY,
                0x005c_3420,
                crate::scripts::quest_commands::copy_position_words(
                    e,
                    crate::word_as(point),
                    crate::word_as(copy)
                )
            )
            .addr();
            let difference = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(copied),
                    crate::word_as(result),
                    crate::word_as(location)
                )
            )
            .addr();
            copy_point(e, offset.addr(), difference);
            let distance = typed_call!(
                crate::pathing::FAMILY,
                0x0059_5c80,
                crate::pathing::point::length_xy_squared(e, crate::word_as(offset))
            )
            .into_ret()
            .f64();
            let near = distance <= double(e, END_UPDATE_RANGE_SQUARED);
            if !near {
                return 0;
            }
        }
        let path = path_of(e, this);
        typed_call!(
            crate::ai::FAMILY,
            0x008b_6800,
            crate::ai::actor_steps::count_at_20(e, crate::word_as(path))
        );
        let mover = Ptr::<ActorMover>::new(mover_of(e, this));
        let next = e.get(mover, ActorMover::iNextNode) as u32;
        // One less unless it is 0.
        let node_index = next.saturating_sub(1);
        let location = actor_location(e, this);
        let path = path_of(e, this);
        let request = request_of(e, this);
        let check = typed_call!(
            crate::pathing::FAMILY,
            0x006d_5340,
            crate::pathing::pathfind_solvers_a::solve_base_with_arguments(
                e,
                crate::word_as(request),
                crate::word_as(path),
                crate::word_as(node_index),
                crate::word_as(location)
            )
        )
        .into_ret()
        .i32();
        match check {
            1 => 5,
            2 | 3 => {
                let path = path_of(e, this);
                let end = typed_call!(
                    crate::pathing::FAMILY,
                    0x006b_05a0,
                    crate::pathing::smoother_pov::last_node(e, crate::word_as(path))
                )
                .addr();
                let flag = typed_call!(
                    crate::pathing::FAMILY,
                    0x006c_a0c0,
                    crate::pathing::builder_nodes::virtual_node_is_door(e, crate::word_as(end))
                )
                .into_ret()
                .u8();
                e.mem.set_u8(this.addr() + H::bEndUpdatePath.off, flag);
                let path = path_of(e, this);
                let next = typed_call!(
                    crate::pathing::FAMILY,
                    0x0044_1110,
                    crate::pathing::location::world_space(e, crate::word_as(path))
                )
                .into_ret()
                .u32();
                e.set(mover, ActorMover::iNextNode, next as u16);
                0
            }
            _ => {
                e.set(this, H::bEndUpdatePath, false);
                0
            }
        }
    })
}

// Typed from 009e8790
/// Resets the movement of this frame: `MoveMode` from the mover
/// (`009dd130`), `MoveDelta` and `LastFrameMinMoveDelta` to the "no point"
/// value, `fLastFrameMinMoveDelta` 0.
pub fn fn_009e8790(e: &mut Engine, this: Ptr<H>) {
    let mover = mover_of(e, this);
    let mode = typed_call!(
        crate::ai::FAMILY,
        0x009d_d130,
        crate::ai::actor_mover::preferred_high_mode(e, crate::word_as(mover))
    )
    .into_ret()
    .u32();
    e.set(this, H::MoveMode, mode);
    clear_frame_delta(e, this);
}

// Typed from 009e8800
/// `DetailedActorPathHandler::WarpToNextNode` (Xbox PDB): moves the actor
/// straight to the tether point when that is safe. Not with a request whose
/// float at +0x68 is above 100 or a path without nodes. A tether point less
/// than 128 units away (horizontally) is pushed further first; then the
/// tether point must be at least 64 away, and the path's end at least the
/// actor's `008be350` float times 0.6 from it when the path's byte at +0x40
/// is set (else 0). The line from the actor to the tether point is checked
/// with a `DoorInPathFilter` for no door (`Pathing::CheckLineOfSight`);
/// without a hit the mover moves the actor there
/// (`ActorMover::MoveActorToLocation`) and the result is `true`.
pub fn detailed_actor_path_handler_warp_to_next_node(e: &mut Engine, this: Ptr<H>) -> bool {
    if request_of(e, this) != 0 {
        let request = request_of(e, this);
        let value = typed_call!(
            crate::pathing::FAMILY,
            0x0069_ef80,
            crate::pathing::search::request_radius(e, crate::word_as(request))
        )
        .into_ret()
        .f64();
        if value > double(e, HUNDRED) {
            return false;
        }
    }
    // The code also stores the squares of both distances; nothing reads them.
    let min_distance = fld(e, WARP_MIN_DISTANCE);
    let tether_distance = fld(e, WARP_TETHER_DISTANCE);
    let tether = this.addr() + H::TetherTargetPoint.off;
    e.with_stack(0x6c, |e, block| {
        let first = block;
        let second = block.byte_add(0x0c);
        let copy = block.byte_add(0x18);
        let third = block.byte_add(0x24);
        let filter = block.byte_add(0x30);
        let location = block.byte_add(0x3c);
        let navmesh_holder = block.byte_add(0x64);
        let triangle = block.byte_add(0x68);
        let actor_at = actor_location(e, this);
        let offset = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(tether),
                crate::word_as(first),
                crate::word_as(actor_at)
            )
        )
        .addr();
        let distance = typed_call!(
            crate::pathing::FAMILY,
            0x0058_9850,
            crate::pathing::point::length_2d(e, crate::word_as(offset))
        )
        .into_ret()
        .f64() as f32;
        let mut end_limit = 0.0f32;
        let path = path_of(e, this);
        if typed_call!(
            crate::pathing::FAMILY,
            0x006b_05d0,
            crate::pathing::search::byte_at_40(e, crate::word_as(path))
        )
        .into_ret()
        .bool()
        {
            let actor = e.get(this, H::pActor).addr();
            let value = typed_call!(
                crate::ai::FAMILY,
                0x008b_e350,
                crate::ai::actor_p6b::length(e, crate::word_as(actor))
            )
            .into_ret()
            .f64();
            end_limit = (value * double(e, WARP_END_FACTOR)) as f32;
        }
        let path = path_of(e, this);
        if typed_call!(
            crate::ai::FAMILY,
            0x008b_6800,
            crate::ai::actor_steps::count_at_20(e, crate::word_as(path))
        )
        .into_ret()
        .u32()
            == 0
        {
            return false;
        }
        if tether_distance > distance {
            let further = (tether_distance as f64 - distance as f64) as f32;
            typed_call!(
                crate::ai::FAMILY,
                0x009e_3c00,
                crate::ai::detailed_paths::update_tether_position(
                    e,
                    crate::word_as(this),
                    crate::word_as(x87_quiet(further))
                )
            );
        }
        let actor_at = actor_location(e, this);
        let offset = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(tether),
                crate::word_as(second),
                crate::word_as(actor_at)
            )
        )
        .addr();
        let distance = typed_call!(
            crate::pathing::FAMILY,
            0x0058_9850,
            crate::pathing::point::length_2d(e, crate::word_as(offset))
        )
        .into_ret()
        .f64() as f32;
        let path = path_of(e, this);
        let end = typed_call!(
            crate::pathing::FAMILY,
            0x006b_05a0,
            crate::pathing::smoother_pov::last_node(e, crate::word_as(path))
        )
        .addr();
        let point = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0071_7e50,
            crate::ai::baseprocess::fn_00717e50(e, crate::word_as(end))
        );
        let copied = typed_call!(
            crate::scripts::FAMILY,
            0x005c_3420,
            crate::scripts::quest_commands::copy_position_words(
                e,
                crate::word_as(point),
                crate::word_as(copy)
            )
        )
        .addr();
        let offset = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(copied),
                crate::word_as(third),
                crate::word_as(tether)
            )
        )
        .addr();
        let end_distance = typed_call!(
            crate::pathing::FAMILY,
            0x0058_9850,
            crate::pathing::point::length_2d(e, crate::word_as(offset))
        )
        .into_ret()
        .f64() as f32;
        if min_distance > distance || end_limit > end_distance {
            return false;
        }
        let actor = e.get(this, H::pActor);
        typed_call!(
            crate::ai::FAMILY,
            0x009e_2690,
            crate::ai::lifecycle::detailedactorpathhandler_construct(
                e,
                crate::word_as(filter),
                crate::word_as(0u32)
            )
        );
        e.call(LOCATION_FROM_REFERENCE, &args![location, actor]);
        e.call(LOCATION_RESOLVE_NAVMESH, &args![location, 0u32]);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb00,
            crate::extra_data::arrays::navmesh_ptr_null(e, crate::word_as(navmesh_holder))
        );
        door_triangle_flag(e, location, navmesh_holder, triangle, filter);
        typed_call!(
            crate::pathing::FAMILY,
            0x006d_7490,
            crate::pathing::pathfind_misc::check_line_of_sight(
                e,
                crate::word_as(location),
                crate::word_as(tether),
                crate::word_as(0u32),
                crate::word_as(filter)
            )
        );
        let moved = if door_filter_hit(e, filter) {
            false
        } else {
            let mover = mover_of(e, this);
            typed_call!(
                crate::ai::FAMILY,
                0x009d_f010,
                crate::ai::actor_mover::move_actor_to_location(
                    e,
                    crate::word_as(mover),
                    crate::word_as(tether)
                )
            );
            true
        };
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fa40,
            crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(navmesh_holder))
        );
        typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
        );
        moved
    })
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x009e_8000,
            detailed_actor_path_handler_check_goal_reached(Ptr<H>) -> u32
        ),
        entry!(0x009e_8790, fn_009e8790(Ptr<H>)),
        entry!(
            0x009e_8800,
            detailed_actor_path_handler_warp_to_next_node(Ptr<H>) -> bool
        ),
    ]
}
