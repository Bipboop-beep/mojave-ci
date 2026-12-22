//! Tether placement, local movement and avoidance for detailed actor paths.
use engine_core::prelude::*;
use engine_core::types::{BSSimpleList, NiPoint3};
use engine_core::x87::x87_step;
layout! {
 pub struct ActorMover: 0x88{
  0x2c DetectionDoorID:u32,
  0x42 iNextNode:u16,
  0x6c eState:u32,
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
type H = DetailedActorPathHandler;
const ACTOR_COMPUTE_MOVE_DELTA: u32 = 0x008b_7100;
const ACTOR_GET_ANIM_GROUP_DURATION: u32 = 0x0089_7b50;
const ACTOR_SLOT_214: u32 = 0x214;
const ACTOR_SLOT_21C: u32 = 0x21c;
const ACTOR_SLOT_2C0: u32 = 0x2c0;
const ACTOR_SLOT_42C: u32 = 0x42c;
const ACTOR_SLOT_ANIMATION: u32 = 0x1e4;
const ACTOR_SLOT_GET_HEADING: u32 = 0x2bc;
const ACTOR_SLOT_LOCATION: u32 = 0x1f4;
const ACTOR_SLOT_PROCESS: u32 = 0x1d0;
const ACTOR_SLOT_SET_HEADING: u32 = 0x2c4;
const ACTOR_SLOT_TURN_SPEED: u32 = 0x354;
const ANGLE_DIFFERENCE: u32 = 0x004b_15e0;
const ANGLE_LEFT: u32 = 0x0101_6b78;
const ANGLE_RIGHT: u32 = 0x0101_ff38;
const AVOID_FACTOR_RUN: u32 = 0x011a_5cfc;
const AVOID_FACTOR_WALK: u32 = 0x011a_5cf4;
const AVOID_NODE_WEIGHT: u32 = 0x0101_62c0;
const AVOID_RADIUS_RUN: u32 = 0x0102_8358;
const AVOID_RADIUS_WALK: u32 = 0x0101_6088;
const AVOID_RANGE_SQUARED: u32 = 0x0106_b798;
const BLOCK_TIME: u32 = 0x0101_6ff0;
const CALENDAR: u32 = 0x011d_e7b8;
const CANDIDATES: u32 = 0x011f_2bf8;
const CANDIDATES_SIZE: u32 = 0x011f_2aa0;
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
const DOOR_SLOT_F0: u32 = 0xf0;
const EIGHTH: u32 = 0x0109_24a8;
const FALL_TIME_LANDED: u32 = 0x0107_4b98;
const FALL_TIME_STOP: u32 = 0x0102_90c0;
const FIFTEEN_DEGREES: u32 = 0x0109_2490;
const FIFTH: u32 = 0x0101_8a90;
const FIVE: u32 = 0x0102_0998;
const FLOAT_MAX: u32 = 0x0101_6970;
const FORTY_FIVE: u32 = 0x0103_57e8;
const FOUR: u32 = 0x0101_db80;
const FRAME_OBJECT: u32 = 0x011f_6394;
const GOAL_RADIUS_BOTH_FLAGS: u32 = 0x0109_2470;
const GOAL_RADIUS_PATH_FLAG: u32 = 0x0108_b8bc;
const HALF: u32 = 0x0101_1588;
const HALF_PI: u32 = 0x0106_4f50;
const HEIGHT_LIMIT: u32 = 0x0104_ed58;
const HUNDRED: u32 = 0x0101_7a40;
const LARGE_TURN: u32 = 0x0109_2488;
const LOAD_SLOT_VERSION: u32 = 0x00;
const LOCATION_RESOLVE_NAVMESH: u32 = 0x006d_d6f0;
const LOOKING_RATE: u32 = 0x0109_24a0;
const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
const MINUS_PI_FLOAT: u32 = 0x0106_b648;
const MIN_TURN_FACTOR: u32 = 0x0103_13d4;
const MOVER_SLOT_1C: u32 = 0x1c;
const NINETY_FIVE_HUNDREDTHS: u32 = 0x0107_d1b8;
const NO_POINT: u32 = 0x011f_426c;
const NO_WATER_HEIGHT: u32 = 0x0102_41b0;
const ONE_DOUBLE: u32 = 0x0101_2070;
const ONE_TENTH_FLOAT: u32 = 0x0101_e2bc;
const PI_FLOAT: u32 = 0x0102_b3c8;
const PLAYER: u32 = 0x011d_ea3c;
const POINT_ADD: u32 = 0x0043_9e90;
const POINT_TIMES_MATRIX: u32 = 0x004b_3ae0;
const PRINTER_SLOT_PRINT: u32 = 0x14;
const PROCESS_SLOT_278: u32 = 0x278;
const QUARTER: u32 = 0x0102_90b0;
const RADIANS_TO_DEGREES: u32 = 0x0102_f248;
const RADIUS_LIMIT: u32 = 0x0102_e430;
const REFERENCE_SLOT_100: u32 = 0x100;
const SAVED_FIELDS: [(u32, u32); 43] = [
    (0x1c, 0xc),
    (0x28, 0xc),
    (0x34, 0xc),
    (0x40, 0xc),
    (0x4c, 0xc),
    (0x60, 4),
    (0x64, 4),
    (0x68, 4),
    (0x6c, 4),
    (0x70, 4),
    (0x74, 4),
    (0x78, 4),
    (0x7c, 4),
    (0x80, 4),
    (0x84, 4),
    (0x88, 4),
    (0x8c, 4),
    (0x90, 4),
    (0x94, 4),
    (0x98, 4),
    (0x9c, 4),
    (0xac, 4),
    (0xb0, 4),
    (0xb4, 4),
    (0xb8, 4),
    (0x14, 4),
    (0x18, 4),
    (0xc8, 4),
    (0xcc, 4),
    (0xd0, 4),
    (0xd4, 4),
    (0xdc, 1),
    (0xdd, 1),
    (0xde, 1),
    (0xdf, 1),
    (0xe0, 1),
    (0xe2, 1),
    (0xe1, 1),
    (0xc0, 1),
    (0xc1, 1),
    (0xc4, 4),
    (0xa0, 0xc),
    (0xbc, 4),
];
const SCALE_NEAR_END: u32 = 0x0101_6248;
const SCALE_SLOW: u32 = 0x0101_df44;
const SCALE_SLOWEST: u32 = 0x0101_81bc;
const SECONDS_PER_HOUR: u32 = 0x0101_2640;
const SETTING_AVOIDANCE_ENABLED: u32 = 0x011f_2bb8;
const SETTING_AVOIDANCE_TIMER: u32 = 0x011f_2b2c;
const SETTING_AVOID_CONTROLLER_LIMIT: u32 = 0x011f_2bd0;
const SETTING_AVOID_LOOK_AHEAD: u32 = 0x011f_2b98;
const SETTING_AVOID_MIN_TIMER: u32 = 0x011f_2bc4;
const SETTING_AVOID_NEAR: u32 = 0x011f_2b8c;
const SETTING_AVOID_NODE_WEIGHT: u32 = 0x011f_2b5c;
const SETTING_AVOID_REPATH_TIMER: u32 = 0x011f_2b3c;
const SETTING_AVOID_THRESHOLD: u32 = 0x011f_2b1c;
const SETTING_AVOID_WAIT_TIME: u32 = 0x011f_2b74;
const SETTING_BOOL: u32 = 0x0040_8d60;
const SETTING_MIN_ROTATE_TIME: u32 = 0x011c_d294;
const SETTING_PATH_LEAD: u32 = 0x011f_2b68;
const SETTING_TURN_RATE_A: u32 = 0x011f_2ac4;
const SETTING_TURN_RATE_B: u32 = 0x011f_2ad8;
const SETTING_TURN_RATE_C: u32 = 0x011f_2b10;
const SETTING_TURN_RATE_D: u32 = 0x011f_2c10;
const SLOT_GET_DISTANCE_TRAVELED: u32 = 0x18;
const SLOT_GET_MOVE_MODE: u32 = 0x48;
const SLOT_IS_DETAILED: u32 = 0x34;
const SLOT_IS_WAITING_FOR_AVOIDANCE: u32 = 0x3c;
const SLOT_UPDATE: u32 = 0x0c;
const SLOT_UPDATE_WHILE_PLAYER_WAITS: u32 = 0x14;
const SMALL_TURN: u32 = FORTY_FIVE;
const SPLINE_STEP: u32 = 0x0101_ffa0;
const START_DELTA: u32 = 0x011a_9478;
const STATE_AT_END: u32 = 3;
const STATE_DONE: u32 = 5;
const STATE_INIT: u32 = 1;
const STATE_MOVING: u32 = 2;
const STATE_PAST_END: u32 = 4;
const STATE_ROTATED: u32 = 7;
const STATE_ROTATING: u32 = 6;
const STEEP_PITCH: u32 = 0x0109_2478;
const STRING_FORMAT: u32 = 0x0040_6d00;
const TEN: u32 = 0x0102_0758;
const TES: u32 = 0x011d_ea10;
const TETHER_DIST_FROM_ACTOR: u32 = 0x0101_7868;
const TETHER_MIN_MOVE: u32 = 0x0101_7b78;
const THIRD: u32 = 0x0102_6998;
const THREE: u32 = 0x0102_1928;
const TURN_SLOW: u32 = 0x0106_efa0;
const TURN_SLOWEST: u32 = 0x0109_2498;
const TURN_THRESHOLD: u32 = 0x0109_23dc;
const TURN_THRESHOLD_EXACT: u32 = 0x0109_23e4;
const TURN_THRESHOLD_RUNNING: u32 = 0x0109_23e0;
const TWO_DOUBLE: u32 = 0x0101_1590;
const TWO_PI_DOUBLE: u32 = 0x0101_ff48;
const TWO_PI_FLOAT: u32 = 0x0101_ff50;
const TYPE_ACTOR: u32 = 0x0118_46d4;
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
const UNDER_WATER: u32 = FIVE;
const VTABLE: u32 = 0x0109_23ec;
const ZERO_DOUBLE: u32 = 0x0101_2060;

fn actor_group_loaded(e: &mut Engine, this: Ptr<H>, group: u32) -> bool {
    let actor = e.get(this, H::pActor).addr();
    let animation = e.vcall(actor, ACTOR_SLOT_ANIMATION, &[]).u32();
    engine_core::typed_call!(crate::animation::FAMILY, 0x0049_4710, crate::animation::anim_object::group_loaded(e, crate::word_as(animation), crate::word_as(group)); words animation, group)
}

fn actor_heading(e: &mut Engine, this: Ptr<H>) -> f64 {
    let actor = e.get(this, H::pActor).addr();
    e.vcall(actor, ACTOR_SLOT_GET_HEADING, &args![0u32]).f64()
}

pub(crate) fn actor_location(e: &mut Engine, this: Ptr<H>) -> u32 {
    let actor = e.get(this, H::pActor).addr();
    e.vcall(actor, ACTOR_SLOT_LOCATION, &[]).u32()
}

fn actor_moving_direction(e: &mut Engine, actor: u32, matrix: Ptr, result: Ptr) -> u32 {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
    let heading =
        crate::native::to_float(e.vcall(actor, ACTOR_SLOT_GET_HEADING, &args![0u32]).f64());
    {
        let parameters = args![matrix, heading];
        e.inline_helper().call(0x009e_1640, &parameters);
    };
    let delta = engine_core::typed_call!(
        super::FAMILY,
        0x008b_3d50,
        super::actor_pathing::cached_move_delta(e, crate::word_as(actor))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004b_4500,
        crate::dispatch::math::rotate(
            e,
            crate::word_as(matrix),
            crate::word_as(result),
            crate::word_as(delta)
        )
    )
    .addr()
}

fn add_avoid_nodes(e: &mut Engine, this: Ptr<H>, nodes: u32, block: Ptr) {
    let multiplier = if e.get(this, H::MoveMode) & 0x200 != 0 {
        fld(e, AVOID_RADIUS_RUN)
    } else {
        fld(e, AVOID_RADIUS_WALK)
    };
    let multiplier = x87_quiet(multiplier);
    let mut node = this.addr() + H::ActorAvoidList.off;
    let request = request_of(e, this);
    let own_radius = crate::native::to_float(engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0069_ef80,
        crate::pathing::search::request_radius(e, crate::word_as(request))
    ));
    let difference = block;
    let actor_block = block.byte_add(0x10);
    while node != 0 {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let other = e.mem.u32(item);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        let mut near_factor = 1.0f32;
        let actor_location_now = actor_location(e, this);
        let other_location = e.vcall(other, ACTOR_SLOT_LOCATION, &[]).u32();
        let offset = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(other_location),
                crate::word_as(difference),
                crate::word_as(actor_location_now)
            )
        )
        .addr();
        let distance = crate::native::to_float(engine_core::typed_call!(crate::pathing::FAMILY, 0x0045_7990, crate::pathing::point::length(e, crate::word_as(offset)); registers offset).f64());
        let reach = (x87_step(engine_core::typed_call!(super::FAMILY, 0x008b_e1b0, super::actor_p6b::radius(e, crate::word_as(other)); registers other).f64()) + own_radius as f64).value();
        if (distance as f64) < reach {
            near_factor = fld(e, AVOID_RADIUS_WALK);
        }
        let (radius, node_type) = avoid_node_radius(e, other, multiplier, Some(near_factor));
        avoid_nodes_for_actor(e, other, radius, node_type, nodes, actor_block, |e| {
            setting_float(e, SETTING_AVOID_NODE_WEIGHT)
        });
    }
}

fn avoid_node_radius(
    e: &mut Engine,
    other: u32,
    multiplier: f32,
    factor: Option<f32>,
) -> (f32, u32) {
    let kind = e.vcall(other, ACTOR_SLOT_214, &[]).u32();
    let small = kind == 4 || e.vcall(other, ACTOR_SLOT_214, &[]).u32() == 9;
    let radius = engine_core::typed_call!(super::FAMILY, 0x008b_e1b0, super::actor_p6b::radius(e, crate::word_as(other)); registers other).f64();
    if small {
        (
            (x87_step(radius) * double(e, HALF) * multiplier as f64).single(),
            0,
        )
    } else {
        let scaled = (x87_step(radius) * multiplier as f64).value();
        let scaled = match factor {
            Some(factor) => (x87_step(scaled) * factor as f64).value(),
            None => scaled,
        };
        (crate::native::to_float(scaled), 2)
    }
}

fn avoid_nodes_for_actor(
    e: &mut Engine,
    other: u32,
    radius: f32,
    node_type: u32,
    nodes: u32,
    block: Ptr,
    position_weight: impl FnOnce(&mut Engine) -> f32,
) {
    let matrix = block;
    let moving = block.byte_add(0x24);
    let per_frame = block.byte_add(0x30);
    let ahead = block.byte_add(0x3c);
    let avoid_node = block.byte_add(0x48);
    let position = block.byte_add(0x6c);
    let havok = block.byte_add(0x78);
    let converted = block.byte_add(0x88);
    actor_moving_direction(e, other, matrix, moving);
    let tick = crate::native::to_float(engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(FRAME_OBJECT))
    ));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0053_d280,
        crate::dispatch::math::divided(
            e,
            crate::word_as(moving),
            crate::word_as(per_frame),
            crate::word_as(tick)
        )
    );
    let speed_squared = engine_core::typed_call!(crate::pathing::FAMILY, 0x004a_7290, crate::pathing::point::length_squared(e, crate::word_as(per_frame)); registers per_frame).f64();
    if engine_core::typed_call!(super::FAMILY, 0x008b_e1b0, super::actor_p6b::radius(e, crate::word_as(other)); registers other).f64() < speed_squared {
        let other_location = e.vcall(other, ACTOR_SLOT_LOCATION, &[]).u32();
        let point = e
            .call(POINT_ADD, &args![other_location, ahead, per_frame])
            .u32();
        let weight = fld(e, AVOID_NODE_WEIGHT);
        let built = {let parameters=args![avoid_node,
            Ptr::<()>::new(point),
            x87_quiet(radius),
            weight,
            node_type]; e.inline_helper().call(0x009e_6870,&parameters).ptr::<()>()};
        typed_call!(super::FAMILY, 0x0090_5450, super::process_tasks::bs_simple_array_pathing_avoid_node_add(e, Ptr::new(nodes), built));
    }
    let other_location = e.vcall(other, ACTOR_SLOT_LOCATION, &[]).u32();
    copy_point(e, position.addr(), other_location);
    let controller = engine_core::typed_call!(
        super::FAMILY,
        0x0093_06d0,
        super::mobile_object::char_controller(e, crate::word_as(other))
    );
    if controller != 0
        && engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_1270,
            crate::havok::bodies::flags_masked(
                e,
                crate::word_as(controller + 0x410),
                0x0800_0000u32
            )
        ) == 0
    {
        let source = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_1a40,
            crate::havok::camera_caster::character_proxy_hk_position(e, crate::word_as(controller))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3c90,
            crate::dispatch::math::copy_16(e, crate::word_as(havok), crate::word_as(source))
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, converted));
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8620,
            crate::cell_refs::tes_p2::fn_00458620(
                e,
                crate::word_as(converted),
                crate::word_as(havok)
            )
        );
        let x = fld(e, converted.addr());
        e.mem.set_f32(position.addr(), x);
        let y = fld(e, converted.addr() + 4);
        e.mem.set_f32(position.addr() + 4, y);
    }
    let weight = position_weight(e);
    let built = {
        let parameters = args![avoid_node, position, x87_quiet(radius), weight, node_type];
        e.inline_helper().call(0x009e_6870, &parameters).ptr::<()>()
    };
    typed_call!(
        super::FAMILY,
        0x0090_5450,
        super::process_tasks::bs_simple_array_pathing_avoid_node_add(e, Ptr::new(nodes), built)
    );
}

pub(crate) fn clear_frame_delta(e: &mut Engine, this: Ptr<H>) {
    copy_point(e, this.addr() + H::MoveDelta.off, NO_POINT);
    e.set(this, H::fLastFrameMinMoveDelta, 0.0);
    copy_point(e, this.addr() + H::LastFrameMinMoveDelta.off, NO_POINT);
}

fn construct_fields(e: &mut Engine, this: Ptr<H>) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    copy_point(e, base + H::MoveDelta.off, NO_POINT);
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, base + H::BlockedTargetPoint.off)
    );
    copy_point(e, base + H::TetherTargetPoint.off, NO_POINT);
    let max = fld(e, FLOAT_MAX);
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, base + H::LastLocation.off, max, max, max)
    );
    copy_point(e, base + H::LastTetherPoint.off, NO_POINT);
    engine_core::typed_call!(
        super::FAMILY,
        0x0096_a2d0,
        super::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + H::ActorAvoidList.off))
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, base + H::LastFrameMinMoveDelta.off)
    );
    e.set(this, H::MoveMode, 0);
    e.set(this, H::fTimeInAnim, 1.0);
    let minus_one = fld(e, MINUS_ONE_FLOAT);
    e.set(this, H::fMinRotateTime, minus_one);
    e.set(this, H::fAvoidanceDetectionValue, 0.0);
    e.set(this, H::fIgnoreLookAtPointTimer, 0.0);
    e.set(this, H::bEndUpdatePath, false);
    e.set(this, H::bWaitingForUpdate, false);
    e.set(this, H::bDeltaComputedThisFrame, false);
    e.set(this, H::bIgnoreLookAtPoint, false);
}

fn construct_rest(e: &mut Engine, this: Ptr<H>) {
    e.set(this, H::eBlendRunning, 0);
    e.set(this, H::fRunWalkTime, 0.0);
    e.set(this, H::eAvoidState, 0);
    e.set(this, H::iCurrentNodeIndex, 0);
    e.set(this, H::fGoalRadiusSqr, 0.0);
    e.set(this, H::fDistanceTraveled, 0.0);
    e.set(this, H::fPathLength, 0.0);
    e.set(this, H::fCurrentSplineT, 0.0);
    let min_move = fld(e, TETHER_MIN_MOVE);
    e.set(this, H::fTetherMinMove, min_move);
    let dist = fld(e, TETHER_DIST_FROM_ACTOR);
    e.set(this, H::fTetherDistFromActor, dist);
    e.set(this, H::pCurrentDoor, Ptr::NULL);
    e.set(this, H::bIgnoreInitialRotation, false);
    e.set(this, H::bIgnoreInitialRotationKeepActorHeading, false);
    e.set(this, H::fIgnoreInitialRotationTetherParam, 0.0);
    e.set(this, H::fLastRotationApplied, 0.0);
}

fn controller_touches_reference(e: &mut Engine, controller: u32) -> bool {
    let support = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_fd60,
        crate::havok::character_controller::fn_00c6fd60(e, crate::word_as(controller))
    );
    let object = if support != 0 {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0081_0660,
            crate::magic::magic_ball_projectile::fn_00810660(e, crate::word_as(support))
        )
    } else {
        0
    };
    let reference = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0056_f930,
        crate::scene::helpers::reference_for_3d(e, crate::word_as(object))
    );
    reference != 0 && e.vcall(reference, REFERENCE_SLOT_100, &[]).bool()
}

fn copy_float_field(e: &mut Engine, this: Ptr<H>, other: Ptr<H>, field: Field<H, f32>) {
    let value = fld(e, other.addr() + field.off);
    e.set(this, field, value);
}

pub(crate) fn copy_point(e: &mut Engine, dst: u32, src: u32) {
    for i in 0..3 {
        let w = e.mem.u32(src + 4 * i);
        e.mem.set_u32(dst + 4 * i, w);
    }
}

pub(crate) fn door_filter_hit(e: &Engine, filter: Ptr) -> bool {
    e.mem.u8(filter.addr() + 8) != 0
        || e.mem.u8(filter.addr() + 9) != 0
        || e.mem.u8(filter.addr() + 0x0a) != 0
}

fn door_triangle_flag(
    e: &mut Engine,
    location: Ptr,
    navmesh_holder: Ptr,
    triangle: Ptr,
    filter: Ptr,
) {
    if engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006d_d640,
        crate::pathing::location::mesh_and_triangle(
            e,
            crate::word_as(location),
            crate::word_as(navmesh_holder),
            crate::word_as(triangle)
        )
    ) {
        let index = e.mem.u16(triangle.addr()) as u32;
        let navmesh = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, navmesh_holder)
        );
        let found = engine_core::typed_call!(crate::pathing::FAMILY, 0x0055_82f0, crate::pathing::navmesh::triangle(e, crate::word_as(navmesh), crate::word_as(index)); words navmesh, index).addr();
        if found != 0 {
            let flag = engine_core::typed_call!(crate::pathing::FAMILY, 0x0069_1140, crate::pathing::navmesh::has_flags(e, crate::word_as(found), 0x1000u32); registers found, 0x1000u32).u8();
            e.mem.set_u8(filter.addr() + 0x0a, flag);
        }
    }
}

fn double(e: &Engine, addr: u32) -> f64 {
    e.global::<f64>(addr)
}

fn fld(e: &Engine, addr: u32) -> f32 {
    x87_quiet(e.mem.f32(addr))
}

fn last_node_parameter(e: &mut Engine, this: Ptr<H>) -> f64 {
    let path = path_of(e, this);
    let count = engine_core::typed_call!(
        super::FAMILY,
        0x008b_6800,
        super::actor_steps::count_at_20(e, crate::word_as(path))
    );
    count.wrapping_sub(1) as f64
}

fn mark_avoid_nodes(e: &mut Engine, this: Ptr<H>) {
    let actor = e.get(this, H::pActor);
    let worldspace = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(actor)
        )
    ))
    .u32();
    let cell = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
    );
    let tether = this.addr() + H::TetherTargetPoint.off;
    e.with_stack(0x50, |e, block| {
        let location = block;
        let navmesh_holder = block.byte_add(0x28);
        let triangle = block.byte_add(0x2c);
        let nodes = block.byte_add(0x30);
        let difference = block.byte_add(0x40);
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_cee0, crate::pathing::location::new_at(e, crate::word_as(location), crate::word_as(tether), crate::word_as(cell), crate::word_as(worldspace)));
        if e.call(LOCATION_RESOLVE_NAVMESH, &args![location, 0u32])
            .bool()
        {
            engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_fb00, crate::extra_data::arrays::navmesh_ptr_null(e, crate::word_as(navmesh_holder)));
            if engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_d640, crate::pathing::location::mesh_and_triangle(e, crate::word_as(location), crate::word_as(navmesh_holder), crate::word_as(triangle)))
            {
                engine_core::typed_call!(crate::pathing::FAMILY, 0x006a_7f60, crate::pathing::navmesh_search::static_avoid_array_new(e, crate::word_as(nodes)));
                let index = e.mem.u16(triangle.addr()) as u32;
                let navmesh = typed_call!(
                    leaf::FAMILY,
                    0x0055_9450,
                    leaf::word_at_0(e, navmesh_holder)
                );
                engine_core::typed_call!(crate::pathing::FAMILY, 0x0069_1660, crate::pathing::navmesh::avoid_nodes_for_triangle(e, crate::word_as(navmesh), crate::word_as(index), crate::word_as(nodes)); words navmesh, index, nodes);
                let mut none_near = true;
                if !engine_core::typed_call!(crate::scene::FAMILY, 0x0076_b610, crate::scene::helpers::word_8_is_zero(e, crate::word_as(nodes))) {
                    let mut i = 0u32;
                    while i < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, nodes)) {
                        let slot = typed_call!(
                            leaf::FAMILY,
                            0x0087_7a30,
                            leaf::array_element(e, nodes, i)
                        );
                        let node = e.mem.u32(slot);
                        let point =
                            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                        let offset = engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(point), crate::word_as(difference), crate::word_as(tether))).addr();
                        let distance_squared = engine_core::typed_call!(crate::pathing::FAMILY, 0x004a_7290, crate::pathing::point::length_squared(e, crate::word_as(offset)); registers offset).f64();
                        let radius_a = engine_core::typed_call!(super::FAMILY, 0x004a_7bd0, super::records::virtual_actor_path_handler_get_distance_traveled(e, crate::word_as(node)); registers node).f64();
                        let radius_b = engine_core::typed_call!(super::FAMILY, 0x004a_7bd0, super::records::virtual_actor_path_handler_get_distance_traveled(e, crate::word_as(node)); registers node).f64();
                        if (x87_step(radius_b) * radius_a).value() > distance_squared {
                            let radius = engine_core::typed_call!(super::FAMILY, 0x004a_7bd0, super::records::virtual_actor_path_handler_get_distance_traveled(e, crate::word_as(node)); registers node).f64();
                            if radius < double(e, RADIUS_LIMIT) {
                                let radius = engine_core::typed_call!(super::FAMILY, 0x004a_7bd0, super::records::virtual_actor_path_handler_get_distance_traveled(e, crate::word_as(node)); registers node).f64();
                                let doubled = (x87_step(radius) + radius).single();
                                engine_core::typed_call!(crate::magic::FAMILY, 0x0081_9a50, crate::magic::magic_fog_projectile::fn_00819a50(e, crate::word_as(node), crate::word_as(x87_quiet(doubled))));
                            } else {
                                let value = engine_core::typed_call!(crate::animation::FAMILY, 0x0049_5460, crate::animation::transform::scale_of(e, crate::word_as(node)); registers node).f64();
                                let scaled = (x87_step(value) * double(e, TEN)).single();
                                engine_core::typed_call!(crate::magic::FAMILY, 0x0080_4cb0, crate::magic::active_effect::fn_00804cb0(e, crate::word_as(node), crate::word_as(x87_quiet(scaled))));
                            }
                            none_near = false;
                        }
                        i += 1;
                    }
                }
                if none_near {
                    let request = request_of(e, this);
                    let radius = crate::native::to_float(engine_core::typed_call!(crate::pathing::FAMILY, 0x0069_ef80, crate::pathing::search::request_radius(e, crate::word_as(request))));
                    let navmesh = typed_call!(
                        leaf::FAMILY,
                        0x0055_9450,
                        leaf::word_at_0(e, navmesh_holder)
                    );
                    engine_core::typed_call!(crate::pathing::FAMILY, 0x0069_1510, crate::pathing::navmesh::add_avoid_node(e, crate::word_as(navmesh), crate::word_as(tether), crate::word_as(index), crate::word_as(radius), 1.0f32); words navmesh, tether, index, radius, 1.0f32);
                }
                engine_core::typed_call!(crate::pathing::FAMILY, 0x006a_7f90, crate::pathing::navmesh_search::static_avoid_array_dtor(e, crate::word_as(nodes)));
            }
            engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_fa40, crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(navmesh_holder)));
        }
        engine_core::typed_call!(crate::forms::FAMILY, 0x004f_f7e0, crate::forms::fields::write_save_game_vtable(e, crate::word_as(location)));
    });
}

pub(crate) fn mover_of(e: &Engine, this: Ptr<H>) -> u32 {
    e.get(this, H::pActorMover).addr()
}

fn no_path_turn(e: &mut Engine, this: Ptr<H>, seconds: f32, immobile: bool, block: Ptr) -> f32 {
    let target = block;
    let firing = block.byte_add(0x0c);
    let projected = block.byte_add(0x18);
    let to_target = block.byte_add(0x24);
    let difference = block.byte_add(0x30);
    let direction = block.byte_add(0x3c);
    let actor = e.get(this, H::pActor);
    let mover = mover_of(e, this);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, target));
    if !engine_core::typed_call!(
        super::FAMILY,
        0x009d_e270,
        super::actor_mover::look_at_target(e, crate::word_as(mover), crate::word_as(target))
    ) {
        return 0.0;
    }
    if engine_core::typed_call!(
        super::FAMILY,
        0x0093_3840,
        super::mobile_object::in_dialogue_with_player(e, crate::word_as(actor))
    ) {
        return 0.0;
    }
    let heading_now = crate::native::to_float(actor_heading(e, this));
    let mut heading = crate::native::to_float(
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_1480,
            crate::forms::inventory_updates::clamp_angle(e, crate::word_as(heading_now))
        ))
        .f64(),
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_8050,
        super::combat_utilities::projection::get_attacker_firing_location(
            e,
            crate::word_as(firing),
            crate::word_as(actor)
        )
    );
    let offset = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(firing),
            crate::word_as(difference),
            crate::word_as(target)
        )
    )
    .addr();
    let distance_squared = engine_core::typed_call!(crate::pathing::FAMILY, 0x0059_5c80, crate::pathing::point::length_xy_squared(e, crate::word_as(offset)); registers offset).f64();
    let radius_a = engine_core::typed_call!(super::FAMILY, 0x008b_e1b0, super::actor_p6b::radius(e, crate::word_as(actor)); registers actor).f64();
    let radius_b = engine_core::typed_call!(super::FAMILY, 0x008b_e1b0, super::actor_p6b::radius(e, crate::word_as(actor)); registers actor).f64();
    if (x87_step(radius_b) * radius_a * double(e, QUARTER)).value() > distance_squared {
        return 0.0;
    }
    let tx = e.mem.u32(target.addr());
    let ty = e.mem.u32(target.addr() + 4);
    let tz = e.mem.u32(target.addr() + 8);
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_88e0,
        super::combat_utilities::projection::get_angle_to_projected_point(
            e,
            crate::word_as(projected),
            crate::word_as(actor),
            super::combat_utilities::PointArg([tx, ty, tz])
        )
    );
    let yaw_raw = fld(e, projected.addr() + 8);
    let yaw = crate::native::to_float(
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_1480,
            crate::forms::inventory_updates::clamp_angle(e, crate::word_as(yaw_raw))
        ))
        .f64(),
    );
    let pitch = fld(e, projected.addr());
    let difference_abs = if engine_core::typed_call!(super::FAMILY, 0x008b_e1b0, super::actor_p6b::radius(e, crate::word_as(actor)); registers actor).f64() >= double(e, HUNDRED) {
        let location = actor_location(e, this);
        engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(target), crate::word_as(to_target), crate::word_as(location)));
        e.mem.set_f32(to_target.addr() + 8, 0.0);
        let angle = crate::native::to_float(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_13c0, crate::forms::operations::get_z_angle_from_vector(e, crate::word_as(to_target)); registers to_target).f64());
        let turn = crate::native::to_float(e
            .call(
                ANGLE_DIFFERENCE,
                &args![x87_quiet(heading), angle, direction],
            )
            .f64());
        crate::native::to_float(engine_core::typed_call!(crate::pathing::FAMILY, 0x0040_8840, crate::pathing::point::abs(e, crate::word_as(turn)); registers turn).f64())
    } else {
        let turn = crate::native::to_float(e
            .call(
                ANGLE_DIFFERENCE,
                &args![x87_quiet(heading), x87_quiet(yaw), direction],
            )
            .f64());
        crate::native::to_float(engine_core::typed_call!(crate::pathing::FAMILY, 0x0040_8840, crate::pathing::point::abs(e, crate::word_as(turn)); registers turn).f64())
    };
    let rate = e.vcall(actor.addr(), ACTOR_SLOT_TURN_SPEED, &[]).f64();
    let mut step = (x87_step(rate) * double(e, DEGREES_TO_RADIANS) * seconds as f64).single();
    let flagged = e.vcall(actor.addr(), ACTOR_SLOT_21C, &[]).bool();
    let byte = (engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x0049_3bb0,
        crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))
    ) != 0);
    let factor = match (flagged, byte) {
        (false, true) => setting_float(e, SETTING_TURN_RATE_A),
        (false, false) => setting_float(e, SETTING_TURN_RATE_B),
        (true, true) => setting_float(e, SETTING_TURN_RATE_C),
        (true, false) => setting_float(e, SETTING_TURN_RATE_D),
    };
    step = crate::native::to_float(step as f64 * factor as f64);
    let mut turn = x87_quiet(difference_abs);
    if step < turn {
        turn = x87_quiet(step);
    }
    let dir = e.mem.f32(direction.addr());
    let mut mode = e.get(this, H::MoveMode);
    if !immobile && e.get(this, H::fMinRotateTime) as f64 > double(e, ZERO_DOUBLE) {
        let left = crate::native::to_float(e.get(this, H::fMinRotateTime) as f64 - seconds as f64);
        e.set(this, H::fMinRotateTime, left);
        heading = (x87_step(turn as f64) * dir as f64 + heading as f64).single();
    } else if e.global::<f32>(TURN_THRESHOLD) < difference_abs {
        if !immobile {
            let minimum = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(
                    e,
                    crate::word_as(SETTING_MIN_ROTATE_TIME)
                )
            );
            let left = crate::native::to_float(e.mem.f32(minimum) as f64 - seconds as f64);
            e.set(this, H::fMinRotateTime, left);
        }
        if dir as f64 == double(e, ONE_DOUBLE) {
            mode = engine_core::typed_call!(
                super::FAMILY,
                0x009d_d130,
                super::actor_mover::preferred_high_mode(e, crate::word_as(mover))
            ) | 0x20;
            heading = crate::native::to_float(heading as f64 + turn as f64);
        } else if dir as f64 == double(e, MINUS_ONE_DOUBLE) {
            mode = engine_core::typed_call!(
                super::FAMILY,
                0x009d_d130,
                super::actor_mover::preferred_high_mode(e, crate::word_as(mover))
            ) | 0x10;
            heading = crate::native::to_float(heading as f64 - turn as f64);
        }
    } else {
        mode = engine_core::typed_call!(
            super::FAMILY,
            0x009d_d130,
            super::actor_mover::preferred_high_mode(e, crate::word_as(mover))
        );
        heading = (x87_step(turn as f64) * dir as f64 + heading as f64).single();
    }
    if !(engine_core::typed_call!(
        super::FAMILY,
        0x0097_fb20,
        super::fields::combatcontroller_read_u8_at_71(e, crate::word_as(mover))
    ) != 0)
    {
        e.set(this, H::MoveMode, mode);
    }
    let set_heading = !immobile
        || {
            let pitch_abs = engine_core::typed_call!(crate::pathing::FAMILY, 0x0040_8840, crate::pathing::point::abs(e, crate::word_as(pitch)); registers pitch).f64();
            pitch_abs <= double(e, STEEP_PITCH)
        };
    if set_heading {
        set_actor_heading(e, this, x87_quiet(heading));
    }
    if immobile {
        typed_call!(
            crate::ai::FAMILY,
            0x009e_4c60,
            crate::ai::detailed_paths::update_looking(e, this, x87_quiet(seconds), pitch)
        );
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(mover))
    );
    pitch
}

fn other_at_path_end(e: &mut Engine, this: Ptr<H>, other: u32, block: Ptr) -> Option<u32> {
    if path_of(e, this) == 0 {
        return None;
    }
    let end_location = block;
    let other_location = block.byte_add(0x28);
    let path = path_of(e, this);
    let node = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_05a0,
        crate::pathing::smoother_pov::last_node(e, crate::word_as(path))
    )
    .addr();
    let location = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, node)
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006d_cc40,
        crate::pathing::location::copy(e, crate::word_as(end_location), crate::word_as(location))
    );
    let radius = crate::native::to_float(engine_core::typed_call!(super::FAMILY, 0x008b_e1b0, super::actor_p6b::radius(e, crate::word_as(other)); registers other).f64());
    let built = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006d_cd70,
        crate::pathing::location::new_from_reference(
            e,
            crate::word_as(other_location),
            crate::word_as(other)
        )
    )
    .addr();
    let near = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006d_eeb0,
        crate::pathing::location::within(
            e,
            crate::word_as(end_location),
            crate::word_as(built),
            crate::word_as(radius)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_f7e0,
        crate::forms::fields::write_save_game_vtable(e, crate::word_as(other_location))
    );
    if near {
        let request = request_of(e, this);
        if engine_core::typed_call!(
            crate::env::FAMILY,
            0x0063_2ce0,
            crate::env::cast::pick_result(e, crate::word_as(request))
        ) != 0
        {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004f_f7e0,
                crate::forms::fields::write_save_game_vtable(e, crate::word_as(end_location))
            );
            return Some(3);
        }
        let request = request_of(e, this);
        engine_core::typed_call!(super::FAMILY, 0x008e_7c50, super::fields::pathing_request_write_u8_at_9c(e, crate::word_as(request), 0u8); words request, 0u32);
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_f7e0,
        crate::forms::fields::write_save_game_vtable(e, crate::word_as(end_location))
    );
    None
}

pub(crate) fn path_of(e: &mut Engine, this: Ptr<H>) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr() + H::spPath.off)
    )
}

fn pitch_off_vertical(e: &mut Engine, pitch: f32) -> f64 {
    let pitch_abs = engine_core::typed_call!(crate::pathing::FAMILY, 0x0040_8840, crate::pathing::point::abs(e, crate::word_as(pitch)); registers pitch).f64();
    let off = (x87_step(pitch_abs) - double(e, HALF_PI)).value();
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_6cde,
        crate::crt::math::fabs(e, off)
    )
}

pub(crate) fn request_of(e: &mut Engine, this: Ptr<H>) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr() + H::spRequest.off)
    )
}

fn reset_move_delta(e: &mut Engine, this: Ptr<H>) {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009e_8790,
        crate::ai::detailed_path_handler::fn_009e8790(e, crate::word_as(this))
    );
}

fn resolve_form(e: &mut Engine, id: u32, target: u32) -> u32 {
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
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(target),
            0u32
        )
    )
}

fn set_actor_heading(e: &mut Engine, this: Ptr<H>, heading: f32) {
    let actor = e.get(this, H::pActor).addr();
    e.vcall(actor, ACTOR_SLOT_SET_HEADING, &args![heading]);
}

fn set_request_origin(e: &mut Engine, request: Ptr, build: impl FnOnce(&mut Engine, Ptr) -> u32) {
    e.with_stack(0x28, |e, location| {
        let built = build(e, location);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006d_3ac0,
            crate::pathing::pathfind_array_entries::set_origin(
                e,
                crate::word_as(request),
                crate::word_as(built)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
        );
    });
}

fn setting_float(e: &mut Engine, setting: u32) -> f32 {
    let value = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    fld(e, value)
}

fn tether_measures(e: &mut Engine, this: Ptr<H>, block: Ptr, first: bool) -> (f32, f32, f32) {
    let direction = block;
    let to_tether = block.byte_add(0x0c);
    let ahead = block.byte_add(0x18);
    let temporary = block.byte_add(0x24);
    let tether = this.addr() + H::TetherTargetPoint.off;
    if first {
        let location = actor_location(e, this);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(tether),
                crate::word_as(to_tether),
                crate::word_as(location)
            )
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, ahead));
    }
    let parameter =
        (x87_step(e.get(this, H::fCurrentSplineT) as f64) + double(e, SPLINE_STEP)).single();
    let path = path_of(e, this);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_7a10,
        crate::pathing::solution::point_at(
            e,
            crate::word_as(path),
            crate::word_as(parameter),
            crate::word_as(ahead)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_78c0,
        crate::cell_refs::tes::fn_004578c0(e, crate::word_as(ahead), crate::word_as(tether))
    );
    if !first {
        let location = actor_location(e, this);
        let result = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(tether),
                crate::word_as(temporary),
                crate::word_as(location)
            )
        )
        .addr();
        copy_point(e, to_tether.addr(), result);
    }
    e.mem.set_f32(to_tether.addr() + 8, 0.0);
    let along = crate::native::to_float(
        typed_call!(
            leaf::FAMILY,
            0x004b_6190,
            leaf::point3_dot(e, direction, to_tether)
        )
        .into_ret()
        .f64(),
    );
    let ahead_dot = crate::native::to_float(
        typed_call!(
            leaf::FAMILY,
            0x004b_6190,
            leaf::point3_dot(e, ahead, to_tether)
        )
        .into_ret()
        .f64(),
    );
    let distance = crate::native::to_float(engine_core::typed_call!(crate::pathing::FAMILY, 0x0059_5c80, crate::pathing::point::length_xy_squared(e, crate::word_as(to_tether)); registers to_tether).f64());
    (along, ahead_dot, distance)
}

fn tether_to_path_end(e: &mut Engine, this: Ptr<H>) {
    e.with_stack(12, |e, local| {
        let path = path_of(e, this);
        let node = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006b_05a0,
            crate::pathing::smoother_pov::last_node(e, crate::word_as(path))
        )
        .addr();
        let location = engine_core::typed_call!(engine_core::typed::shared::FAMILY, 0x0071_7e50, engine_core::typed::shared::address_plus_4(e, node));
        let copied = engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_3420, crate::scripts::quest_commands::copy_position_words(e, crate::word_as(location), crate::word_as(local)); registers location, local).u32();
        copy_point(e, this.addr() + H::TetherTargetPoint.off, copied);
    });
}

fn update_request_new_path(e: &mut Engine, this: Ptr<H>) -> Option<u32> {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xb0u32)
    );
    let request = if block != 0 {
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_2420,
            crate::pathing::requests::request_construct(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    e.with_stack(4, |e, holder| {
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(holder),
                crate::word_as(request)
            )
        );
        let new_request = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        let current = request_of(e, this);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_2750,
            crate::pathing::requests::request_copy_to(
                e,
                crate::word_as(current),
                crate::word_as(new_request)
            )
        );
        if path_of(e, this) == 0 {
            e.set(this, H::eAvoidState, 2);
            reset_move_delta(e, this);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(holder))
            );
            return Some(0);
        }
        let path = path_of(e, this);
        let use_path_end = if !(engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006b_05d0,
            crate::pathing::search::byte_at_40(e, crate::word_as(path))
        ) != 0)
        {
            true
        } else {
            let current = request_of(e, this);
            let destination = engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006a_9540,
                crate::pathing::search::at_34(e, crate::word_as(current))
            );
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006a_9520,
                crate::pathing::location::is_valid(e, crate::word_as(destination))
            )
        };
        let location = if use_path_end {
            let path = path_of(e, this);
            let last = engine_core::typed_call!(
                super::FAMILY,
                0x009d_db30,
                super::actor_mover::last_node(e, crate::word_as(path))
            );
            engine_core::typed_call!(
                engine_core::typed::shared::FAMILY,
                0x0071_7e50,
                engine_core::typed::shared::address_plus_4(e, last)
            )
        } else {
            let current = request_of(e, this);
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006a_9540,
                crate::pathing::search::at_34(e, crate::word_as(current))
            )
        };
        let new_request = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006d_1bc0,
            crate::pathing::pathfind_accessors::set_embedded_location(
                e,
                crate::word_as(new_request),
                crate::word_as(location)
            )
        );
        let new_request = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        engine_core::typed_call!(
            super::FAMILY,
            0x009e_16c0,
            super::fields::detailedactorpathhandler_write_u8_at_a0(
                e,
                crate::word_as(Ptr::<()>::new(new_request))
            )
        );
        e.set(this, H::eAvoidState, 3);
        let new_request = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        let mover = mover_of(e, this);
        engine_core::typed_call!(
            super::FAMILY,
            0x009d_b090,
            super::actor_mover::start_pathing(
                e,
                crate::word_as(mover),
                crate::word_as(new_request)
            )
        );
        let mover_state = e.get(Ptr::<ActorMover>::new(mover), ActorMover::eState);
        if mover_state == 6 {
            reset_move_delta(e, this);
            e.set(this, H::bWaitingForUpdate, false);
            e.set(this, H::eState, STATE_DONE);
        }
        if e.get(this, H::bWaitingForUpdate) {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(this.addr() + H::spPath.off),
                    engine_core::Ptr::new(0)
                )
            );
            if e.get(this, H::eState) == STATE_PAST_END {
                reset_move_delta(e, this);
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_cec0,
                    crate::dispatch::refs::release_held(e, crate::word_as(holder))
                );
                return Some(0);
            }
        } else {
            e.set(this, H::eAvoidState, 1);
        }
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(holder))
        );
        None
    })
}

fn wrap_pi(e: &mut Engine, value: Ptr) {
    let minus_pi = fld(e, MINUS_PI_FLOAT);
    let pi = fld(e, PI_FLOAT);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_44f0,
        crate::cell_refs::reference_updates::bs_wrap(
            e,
            crate::word_as(value),
            crate::word_as(minus_pi),
            crate::word_as(pi)
        )
    );
}

// Typed from 009dff40
pub fn detailed_actor_path_handler(e: &mut Engine, this: Ptr<H>, actor: Ptr, mover: Ptr) -> Ptr<H> {
    engine_core::typed_call!(
        super::FAMILY,
        0x009d_fd70,
        super::lifecycle::actor_path_handler_construct(
            e,
            crate::word_as(this),
            crate::word_as(actor),
            crate::word_as(mover)
        )
    );
    construct_fields(e, this);
    e.set(this, H::eState, STATE_DONE);
    construct_rest(e, this);
    this
}

// Typed from 009e0190
pub fn construct_with_path(
    e: &mut Engine,
    this: Ptr<H>,
    actor: Ptr,
    mover: Ptr,
    path_pointer: Ptr,
    request: Ptr,
) -> Ptr<H> {
    engine_core::typed_call!(
        super::FAMILY,
        0x009d_fe40,
        super::lifecycle::actor_path_handler_construct_2(
            e,
            crate::word_as(this),
            crate::word_as(actor),
            crate::word_as(mover),
            crate::word_as(path_pointer),
            crate::word_as(request)
        )
    );
    construct_fields(e, this);
    let no_path = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_2510,
        crate::scene::frame::word_equals(e, crate::word_as(path_pointer), 0u32)
    ))
    .bool();
    let state = if no_path && request.is_null() {
        STATE_DONE
    } else {
        0
    };
    e.set(this, H::eState, state);
    construct_rest(e, this);
    this
}

// Typed from 009e03e0
pub fn destroy_body(e: &mut Engine, this: Ptr<H>) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + H::spPath.off),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + H::spRequest.off),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(base + H::ActorAvoidList.off))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(base + H::ActorAvoidList.off))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x009d_fed0,
        super::lifecycle::actor_path_handler_destruct(e, crate::word_as(this))
    );
}

// Typed from 009e0470
pub fn init(e: &mut Engine, this: Ptr<H>, start_distance: f32, update_seconds: f32) -> u32 {
    e.set(this, H::eState, STATE_INIT);
    if e.get(this, H::eBlendRunning) == 0 {
        e.set(this, H::eBlendRunning, 3);
    }
    let avoid = e.get(this, H::eAvoidState);
    if avoid != 2 && avoid != 4 {
        e.set(this, H::eAvoidState, 1);
        e.set(this, H::fActorAvoidanceTimer, 0.0);
        e.set(this, H::fWaitTime, 0.0);
    }
    copy_point(e, this.addr() + H::MoveDelta.off, NO_POINT);
    e.set(this, H::bRotateMode, false);
    e.set(this, H::bDeltaComputedThisFrame, false);
    e.set(this, H::bMovementBlocked, false);
    e.set(this, H::fBlockTime, 0.0);
    e.set(this, H::iUnblockDirection, 0);
    e.set(this, H::fAlternateFacingAngle, 0.0);
    e.set(this, H::fBlockedStartAngle, 0.0);
    e.set(this, H::fLastFrameMinMoveDelta, 0.0);
    copy_point(e, this.addr() + H::LastFrameMinMoveDelta.off, NO_POINT);
    let location = actor_location(e, this);
    copy_point(e, this.addr() + H::LastLocation.off, location);
    e.set(this, H::fFallTime, 0.0);
    let minus_one = fld(e, MINUS_ONE_FLOAT);
    e.set(this, H::fMinRotateTime, minus_one);

    let path = path_of(e, this);
    if engine_core::typed_call!(
        super::FAMILY,
        0x008b_6800,
        super::actor_steps::count_at_20(e, crate::word_as(path))
    ) < 2
    {
        reset_move_delta(e, this);
        e.set(this, H::bWaitingForUpdate, false);
        let location = actor_location(e, this);
        copy_point(e, this.addr() + H::TetherTargetPoint.off, location);
        copy_point(
            e,
            this.addr() + H::LastTetherPoint.off,
            this.addr() + H::TetherTargetPoint.off,
        );
        e.set(this, H::eState, STATE_DONE);
        return 5;
    }

    let path = path_of(e, this);
    let radius = if (engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_05d0,
        crate::pathing::search::byte_at_40(e, crate::word_as(path))
    ) != 0)
    {
        fld(e, GOAL_RADIUS_PATH_FLAG)
    } else {
        let minimum = fld(e, ONE_TENTH_FLOAT);
        let request = request_of(e, this);
        let first = engine_core::typed_call!(super::FAMILY, 0x009b_0bd0, super::fields::explosion_read_f32_at_74(e, crate::word_as(request)); registers request).f64();
        let request = request_of(e, this);
        let second = engine_core::typed_call!(super::FAMILY, 0x009b_0bd0, super::fields::explosion_read_f32_at_74(e, crate::word_as(request)); registers request).f64();
        let product = x87_quiet((x87_step(second) * first).single());
        let mut radius = crate::native::to_float(engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(product), crate::word_as(minimum)); registers product, minimum).f64());
        let path = path_of(e, this);
        let source = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006b_05a0,
            crate::pathing::smoother_pov::last_node(e, crate::word_as(path))
        )
        .addr();
        if engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_2330,
            crate::pathing::requests::flags_2330(e, crate::word_as(source))
        ) {
            radius = fld(e, GOAL_RADIUS_BOTH_FLAGS);
        }
        radius
    };
    e.set(this, H::fGoalRadiusSqr, radius);
    let path = path_of(e, this);
    let source = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_05a0,
        crate::pathing::smoother_pov::last_node(e, crate::word_as(path))
    )
    .addr();
    if engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006c_a0c0,
        crate::pathing::builder_nodes::virtual_node_is_door(e, crate::word_as(source))
    ) {
        e.set(this, H::bEndUpdatePath, true);
    }
    typed_call!(
        crate::ai::FAMILY,
        0x009e_27e0,
        crate::ai::detailed_paths::read_tether_distances(e, this)
    );
    let waiting = e.get(this, H::bWaitingForUpdate);
    typed_call!(
        crate::ai::FAMILY,
        0x009e_77d0,
        crate::ai::detailed_paths::set_initial_tether(e, this, x87_quiet(start_distance))
    );
    e.set(this, H::bIgnoreInitialRotation, false);
    e.set(this, H::bIgnoreInitialRotationKeepActorHeading, false);
    e.set(this, H::fIgnoreInitialRotationTetherParam, 0.0);
    let actor = e.get(this, H::pActor);
    if !(engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x0049_3bb0,
        crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))
    ) != 0)
    {
        let path = path_of(e, this);
        let length = engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_78d0, crate::pathing::solution::current_path_length(e, crate::word_as(path)); registers path).f64();
        if e.get(this, H::fTetherDistFromActor) as f64 > length {
            let mover = mover_of(e, this);
            if !(engine_core::typed_call!(
                super::FAMILY,
                0x008b_3d10,
                super::actor_pathing::face_target_point(e, crate::word_as(mover))
            ) != 0)
            {
                e.set(this, H::bIgnoreInitialRotation, true);
                e.set(this, H::bIgnoreInitialRotationKeepActorHeading, true);
                let path = path_of(e, this);
                let count = engine_core::typed_call!(
                    super::FAMILY,
                    0x008b_6800,
                    super::actor_steps::count_at_20(e, crate::word_as(path))
                );
                e.set(this, H::fIgnoreInitialRotationTetherParam, count as f32);
            }
        }
    }

    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009e_8000,
        crate::ai::detailed_path_handler::detailed_actor_path_handler_check_goal_reached(
            e,
            crate::word_as(this)
        )
    ) == 0
    {
        let heading = e.with_stack(12, |e, target| {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, target));
            let have_look_at = !e.get(this, H::bIgnoreLookAtPoint) && {
                let mover = mover_of(e, this);
                engine_core::typed_call!(super::FAMILY, 0x009d_e270, super::actor_mover::look_at_target(e, crate::word_as(mover), crate::word_as(target)))
            };
            if !have_look_at {
                copy_point(e, target.addr(), this.addr() + H::TetherTargetPoint.off);
            }
            let location = actor_location(e, this);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_78c0, crate::cell_refs::tes::fn_004578c0(e, crate::word_as(target), crate::word_as(location)));
            let length = engine_core::typed_call!(crate::pathing::FAMILY, 0x0045_7990, crate::pathing::point::length(e, crate::word_as(target)); registers target).f64();
            let limit = (x87_step(length) * double(e, NINETY_FIVE_HUNDREDTHS)).value();
            let z = fld(e, target.addr() + 8);
            let z_abs = engine_core::typed_call!(crate::pathing::FAMILY, 0x0040_8840, crate::pathing::point::abs(e, crate::word_as(z)); registers z).f64();
            if z_abs >= limit {
                crate::native::to_float(actor_heading(e, this))
            } else {
                crate::native::to_float(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_13c0, crate::forms::operations::get_z_angle_from_vector(e, crate::word_as(target)); registers target).f64())
            }
        });
        if !waiting {
            if start_distance as f64 == double(e, ZERO_DOUBLE) {
                typed_call!(
                    crate::ai::FAMILY,
                    0x009e_7610,
                    crate::ai::detailed_paths::init_rotation_mode(
                        e,
                        this,
                        x87_quiet(heading),
                        false,
                        waiting
                    )
                );
            } else {
                set_actor_heading(e, this, x87_quiet(heading));
            }
        }
    }
    e.set(this, H::eState, STATE_MOVING);
    if update_seconds as f64 > double(e, ZERO_DOUBLE) {
        e.vcall(this.addr(), SLOT_UPDATE, &args![x87_quiet(update_seconds)])
            .u32()
    } else {
        0
    }
}

// Typed from 009e0930
pub fn init_rotation_only(e: &mut Engine, this: Ptr<H>, heading: f32, flag: bool) -> bool {
    e.set(this, H::bWaitingForUpdate, false);
    e.set(this, H::eState, STATE_DONE);
    e.set(this, H::eBlendRunning, 3);
    e.set(this, H::eAvoidState, 1);
    e.set(this, H::fAvoidanceDetectionValue, 0.0);
    e.set(this, H::fDistanceTraveled, 0.0);
    e.set(this, H::fPathLength, 0.0);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.addr() + H::spPath.off),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.addr() + H::spRequest.off),
            engine_core::Ptr::new(0)
        )
    );
    e.set(this, H::bIgnoreInitialRotation, false);
    e.set(this, H::bIgnoreInitialRotationKeepActorHeading, false);
    e.set(this, H::fIgnoreInitialRotationTetherParam, 0.0);
    if typed_call!(
        crate::ai::FAMILY,
        0x009e_7610,
        crate::ai::detailed_paths::init_rotation_mode(e, this, x87_quiet(heading), flag, false)
    ) {
        e.set(this, H::eState, STATE_ROTATING);
        true
    } else {
        e.set(this, H::eState, STATE_DONE);
        false
    }
}

// Typed from 009e0a00
pub fn update(e: &mut Engine, this: Ptr<H>, seconds: f32) -> u32 {
    let state = e.get(this, H::eState);
    if state == STATE_DONE || state == STATE_ROTATING {
        return 5;
    }
    let actor = e.get(this, H::pActor);
    if !engine_core::typed_call!(
        super::FAMILY,
        0x0088_43a0,
        super::actor_core_packages::can_move(e, crate::word_as(actor))
    ) {
        if path_of(e, this) != 0 {
            let goal = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x009e_8000,
                crate::ai::detailed_path_handler::detailed_actor_path_handler_check_goal_reached(
                    e,
                    crate::word_as(this)
                )
            );
            if goal == 5 {
                reset_move_delta(e, this);
                e.set(this, H::eState, STATE_DONE);
                return goal;
            }
        }
        return 0;
    }
    e.set(this, H::bDeltaComputedThisFrame, true);
    let controller = engine_core::typed_call!(
        super::FAMILY,
        0x0093_06d0,
        super::mobile_object::char_controller(e, crate::word_as(actor))
    );
    if seconds as f64 == double(e, ZERO_DOUBLE) || controller == 0 {
        reset_move_delta(e, this);
        return 0;
    }
    let player: u32 = e.global(PLAYER);
    if engine_core::typed_call!(
        super::FAMILY,
        0x0094_df60,
        super::movement::is_sleeping_or_resting(e, crate::word_as(player))
    ) {
        return e
            .vcall(
                this.addr(),
                SLOT_UPDATE_WHILE_PLAYER_WAITS,
                &args![x87_quiet(seconds)],
            )
            .u32();
    }
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x005c_0880,
        crate::dispatch::forward::tesscriptfunctions_forward_to_member_controller_part_value(
            e,
            crate::word_as(controller)
        )
    ) == 2
    {
        let fall = crate::native::to_float(engine_core::typed_call!(super::FAMILY, 0x0088_b0f0, super::actor_steps::float_548(e, crate::word_as(controller)); registers controller).f64());
        e.set(this, H::fFallTime, fall);
        if e.get(this, H::fFallTime) as f64 > double(e, FALL_TIME_STOP) {
            reset_move_delta(e, this);
            return 0;
        }
    } else {
        if e.get(this, H::fFallTime) as f64 > double(e, FALL_TIME_LANDED) {
            reset_move_delta(e, this);
            return 4;
        }
        e.set(this, H::fFallTime, 0.0);
    }

    if !e.get(this, H::bRotateMode) && !e.get(this, H::bWaitingForUpdate) {
        let goal = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009e_8000,
            crate::ai::detailed_path_handler::detailed_actor_path_handler_check_goal_reached(
                e,
                crate::word_as(this)
            )
        );
        if goal != 0
            && (goal != 5
                || typed_call!(
                    crate::ai::FAMILY,
                    0x009e_7550,
                    crate::ai::detailed_paths::check_for_end_rotate(e, this)
                ) == 0)
        {
            reset_move_delta(e, this);
            e.set(this, H::eState, STATE_DONE);
            return goal;
        }
    }
    if !e.get(this, H::bWaitingForUpdate) {
        typed_call!(
            crate::ai::FAMILY,
            0x009e_3d50,
            crate::ai::detailed_paths::advance_tether(e, this, x87_quiet(seconds).to_bits())
        );
    }
    if e.get(this, H::bIgnoreInitialRotation)
        && e.get(this, H::fIgnoreInitialRotationTetherParam) <= e.get(this, H::fCurrentSplineT)
    {
        e.set(this, H::bIgnoreInitialRotation, false);
        e.set(this, H::bIgnoreInitialRotationKeepActorHeading, false);
        e.set(this, H::fIgnoreInitialRotationTetherParam, 0.0);
    }

    if e.get(this, H::bRotateMode) {
        let heading = typed_call!(
            crate::ai::FAMILY,
            0x009e_7d70,
            crate::ai::detailed_paths::update_rotation(e, this, x87_quiet(seconds))
        );
        set_actor_heading(e, this, x87_quiet(heading));
        let looking = e.with_stack(8, |e, out| {
            let heading_out = out;
            let looking_out = out.byte_add(4);
            typed_call!(
                crate::ai::FAMILY,
                0x009e_4450,
                crate::ai::detailed_paths::compute_heading_and_looking(
                    e,
                    this,
                    heading_out,
                    looking_out
                )
            );
            fld(e, looking_out.addr())
        });
        typed_call!(
            crate::ai::FAMILY,
            0x009e_4c60,
            crate::ai::detailed_paths::update_looking(e, this, x87_quiet(seconds), looking)
        );
        clear_frame_delta(e, this);
        let mover = mover_of(e, this);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(mover))
        );
        return 0;
    }
    if e.get(this, H::eState) == STATE_PAST_END {
        reset_move_delta(e, this);
        return 0;
    }
    if e.get(this, H::eAvoidState) == 2 {
        let wait = crate::native::to_float(e.get(this, H::fWaitTime) as f64 - seconds as f64);
        e.set(this, H::fWaitTime, wait);
        if e.get(this, H::fWaitTime) as f64 > double(e, ZERO_DOUBLE) {
            let avoid = typed_call!(
                crate::ai::FAMILY,
                0x009e_5ae0,
                crate::ai::detailed_paths::needs_avoidance(e, this, x87_quiet(seconds))
            );
            if avoid == 0 {
                let timer = crate::native::to_float(
                    e.get(this, H::fActorAvoidanceTimer) as f64 - seconds as f64,
                );
                e.set(this, H::fActorAvoidanceTimer, timer);
                if e.get(this, H::fActorAvoidanceTimer) as f64 <= double(e, ZERO_DOUBLE) {
                    e.set(this, H::fWaitTime, 0.0);
                    e.set(this, H::eAvoidState, 1);
                }
            } else if avoid == 3 {
                reset_move_delta(e, this);
                return 1;
            } else {
                let timer = setting_float(e, SETTING_AVOIDANCE_TIMER);
                e.set(this, H::fActorAvoidanceTimer, timer);
            }
        } else {
            e.set(this, H::fWaitTime, 0.0);
            e.set(this, H::eAvoidState, 1);
        }
        reset_move_delta(e, this);
        return 0;
    }
    match typed_call!(
        crate::ai::FAMILY,
        0x009e_20c0,
        crate::ai::detailed_paths::handle_door_opening(e, this)
    ) {
        1 => {
            reset_move_delta(e, this);
            return 0;
        }
        2 => {
            reset_move_delta(e, this);
            return 3;
        }
        _ => {}
    }
    typed_call!(
        crate::ai::FAMILY,
        0x009e_2aa0,
        crate::ai::detailed_paths::blend_run_direction(e, this, x87_quiet(seconds))
    );
    if !typed_call!(
        crate::ai::FAMILY,
        0x009e_4cf0,
        crate::ai::detailed_paths::check_blocked(e, this, x87_quiet(seconds))
    ) {
        if e.get(this, H::eState) == STATE_PAST_END {
            reset_move_delta(e, this);
            return 0;
        }
        e.set(this, H::eAvoidState, 5);
        return 1;
    }
    typed_call!(
        crate::ai::FAMILY,
        0x009e_3520,
        crate::ai::detailed_paths::forward_move_delta(e, this, x87_quiet(seconds))
    );
    let enabled = e
        .call(SETTING_BOOL, &args![SETTING_AVOIDANCE_ENABLED])
        .u32();
    if e.mem.u8(enabled) != 0 {
        if !e.get(this, H::bMovementBlocked) {
            let avoid = typed_call!(
                crate::ai::FAMILY,
                0x009e_5ae0,
                crate::ai::detailed_paths::needs_avoidance(e, this, x87_quiet(seconds))
            );
            if avoid != 0 {
                e.set(this, H::fAvoidanceDetectionValue, 0.0);
                match avoid {
                    1 => {
                        e.set(this, H::eAvoidState, 2);
                        reset_move_delta(e, this);
                        return 0;
                    }
                    2 => {
                        if let Some(result) = update_request_new_path(e, this) {
                            return result;
                        }
                    }
                    3 => {
                        reset_move_delta(e, this);
                        return 1;
                    }
                    _ => {}
                }
            }
        }
        if e.get(this, H::eAvoidState) == 4 {
            let timer = crate::native::to_float(
                e.get(this, H::fActorAvoidanceTimer) as f64 - seconds as f64,
            );
            e.set(this, H::fActorAvoidanceTimer, timer);
            if (e.get(this, H::fActorAvoidanceTimer) as f64) < double(e, ZERO_DOUBLE) {
                e.set(this, H::fActorAvoidanceTimer, 0.0);
                e.set(this, H::eAvoidState, 1);
            }
        }
    }

    e.with_stack(4, |e, scale_out| {
        let heading = typed_call!(
            crate::ai::FAMILY,
            0x009e_4800,
            crate::ai::detailed_paths::turn_toward_heading(e, this, x87_quiet(seconds), scale_out)
        );
        set_actor_heading(e, this, x87_quiet(heading));
        let mover = mover_of(e, this);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(mover))
        );
        let scale = e.mem.f32(scale_out.addr());
        if scale as f64 > double(e, ZERO_DOUBLE) {
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0043_9180,
                crate::pathing::point::scale_by(
                    e,
                    crate::word_as(this.addr() + H::MoveDelta.off),
                    crate::word_as(x87_quiet(scale))
                )
            );
        }
    });
    typed_call!(
        crate::ai::FAMILY,
        0x009e_3560,
        crate::ai::detailed_paths::move_toward_tether(e, this, x87_quiet(seconds).to_bits())
    );
    let length = crate::native::to_float(engine_core::typed_call!(crate::pathing::FAMILY, 0x0058_9850, crate::pathing::point::length_2d(e, crate::word_as(this.addr() + H::MoveDelta.off)); registers this.addr() + H::MoveDelta.off)
        .f64());
    e.set(this, H::fLastFrameMinMoveDelta, length);
    e.with_stack(0x24 + 12, |e, block| {
        let matrix = block;
        let rotated = block.byte_add(0x24);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
        let heading_now = crate::native::to_float(actor_heading(e, this));
        {
            let parameters = args![matrix, heading_now];
            e.inline_helper().call(0x009e_1640, &parameters);
        };
        let result = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4500,
            crate::dispatch::math::rotate(
                e,
                crate::word_as(matrix),
                crate::word_as(rotated),
                crate::word_as(this.addr() + H::MoveDelta.off)
            )
        )
        .addr();
        copy_point(e, this.addr() + H::LastFrameMinMoveDelta.off, result);
    });

    if e.get(this, H::eState) == STATE_AT_END {
        e.with_stack(24, |e, block| {
            let along = block;
            let to_actor = block.byte_add(12);
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(this.addr() + H::TetherTargetPoint.off),
                    crate::word_as(along),
                    crate::word_as(this.addr() + H::LastTetherPoint.off)
                )
            );
            e.mem.set_f32(along.addr() + 8, 0.0);
            let location = actor_location(e, this);
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(this.addr() + H::TetherTargetPoint.off),
                    crate::word_as(to_actor),
                    crate::word_as(location)
                )
            );
            e.mem.set_f32(to_actor.addr() + 8, 0.0);
            let dot = crate::native::to_float(
                typed_call!(
                    leaf::FAMILY,
                    0x004b_6190,
                    leaf::point3_dot(e, along, to_actor)
                )
                .into_ret()
                .f64(),
            );
            if dot as f64 <= double(e, ZERO_DOUBLE) {
                e.set(this, H::eState, STATE_PAST_END);
            }
        });
        return 0;
    }
    if path_of(e, this) != 0 {
        let next = e.get(this, H::iCurrentNodeIndex).wrapping_add(1);
        let path = path_of(e, this);
        let count = engine_core::typed_call!(
            super::FAMILY,
            0x008b_6800,
            super::actor_steps::count_at_20(e, crate::word_as(path))
        );
        if next >= count {
            e.with_stack(24, |e, block| {
                let goal = block;
                let difference = block.byte_add(12);
                let path = path_of(e, this);
                let source = engine_core::typed_call!(crate::pathing::FAMILY, 0x006b_05a0, crate::pathing::smoother_pov::last_node(e, crate::word_as(path))).addr();
                let point = engine_core::typed_call!(engine_core::typed::shared::FAMILY, 0x0071_7e50, engine_core::typed::shared::address_plus_4(e, source));
                let goal = engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_3420, crate::scripts::quest_commands::copy_position_words(e, crate::word_as(point), crate::word_as(goal)); registers point, goal).u32();
                let location = actor_location(e, this);
                let difference = engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(location), crate::word_as(difference), crate::word_as(goal))).addr();
                let distance = crate::native::to_float(engine_core::typed_call!(crate::pathing::FAMILY, 0x0058_9850, crate::pathing::point::length_2d(e, crate::word_as(difference)); registers difference).f64());
                if distance < e.get(this, H::fLastFrameMinMoveDelta) {
                    let delta = this.addr() + H::MoveDelta.off;
                    let z = fld(e, delta + 8);
                    engine_core::typed_call!(crate::dispatch::FAMILY, 0x004a_0c10, crate::dispatch::math::normalize(e, crate::word_as(delta)));
                    let x = crate::native::to_float(e.mem.f32(delta) as f64 * distance as f64);
                    e.mem.set_f32(delta, x);
                    let y = crate::native::to_float(e.mem.f32(delta + 4) as f64 * distance as f64);
                    e.mem.set_f32(delta + 4, y);
                    e.mem.set_f32(delta + 8, z);
                    let length = crate::native::to_float(engine_core::typed_call!(crate::pathing::FAMILY, 0x0058_9850, crate::pathing::point::length_2d(e, crate::word_as(delta)); registers delta).f64());
                    e.set(this, H::fLastFrameMinMoveDelta, length);
                    copy_point(e, this.addr() + H::LastFrameMinMoveDelta.off, delta);
                }
            });
        }
    }
    0
}

// Typed from 009e16e0
pub fn no_path_update(e: &mut Engine, this: Ptr<H>, seconds: f32) -> u32 {
    let mut result: i32 = -1;
    let actor = e.get(this, H::pActor);
    let base = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(actor))
    );
    let immobile = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_0c80,
        crate::forms::actor_base::is_immobile(e, crate::word_as(base))
    );
    let mover = mover_of(e, this);
    if !(engine_core::typed_call!(
        super::FAMILY,
        0x0087_eeb0,
        super::movement::turret_behavior(e, crate::word_as(actor))
    ) != 0)
        && !(engine_core::typed_call!(
            super::FAMILY,
            0x0097_f2f0,
            super::fields::read_u8_at_70(e, crate::word_as(mover))
        ) != 0)
        && !(engine_core::typed_call!(
            super::FAMILY,
            0x0097_fb20,
            super::fields::combatcontroller_read_u8_at_71(e, crate::word_as(mover))
        ) != 0)
    {
        match e.get(this, H::eState) {
            STATE_AT_END => {
                e.vcall(this.addr(), SLOT_UPDATE, &args![x87_quiet(seconds)]);
                result = 0;
            }
            STATE_ROTATED => {
                reset_move_delta(e, this);
                e.set(this, H::eState, STATE_DONE);
                result = 5;
            }
            STATE_ROTATING => {
                let heading = typed_call!(
                    crate::ai::FAMILY,
                    0x009e_7d70,
                    crate::ai::detailed_paths::update_rotation(e, this, x87_quiet(seconds))
                );
                set_actor_heading(e, this, heading);
                clear_frame_delta(e, this);
                e.set(this, H::bDeltaComputedThisFrame, true);
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0048_3710,
                    crate::dispatch::refs::nothing_1(e, crate::word_as(mover))
                );
                if !e.get(this, H::bRotateMode) {
                    e.set(this, H::eState, STATE_ROTATED);
                }
                result = 0;
            }
            state @ (0 | STATE_PAST_END | STATE_DONE) => {
                if state == STATE_DONE {
                    engine_core::typed_call!(
                        crate::scene::FAMILY,
                        0x0066_b0d0,
                        crate::scene::helpers::pointer_assign(
                            e,
                            crate::word_as(this.addr() + H::spPath.off),
                            engine_core::Ptr::new(0)
                        )
                    );
                    engine_core::typed_call!(
                        crate::scene::FAMILY,
                        0x0066_b0d0,
                        crate::scene::helpers::pointer_assign(
                            e,
                            crate::word_as(this.addr() + H::spRequest.off),
                            engine_core::Ptr::new(0)
                        )
                    );
                }
                if !(engine_core::typed_call!(
                    super::FAMILY,
                    0x008b_3d10,
                    super::actor_pathing::face_target_point(e, crate::word_as(mover))
                ) != 0)
                {
                    let mode = engine_core::typed_call!(
                        super::FAMILY,
                        0x009d_d130,
                        super::actor_mover::preferred_high_mode(e, crate::word_as(mover))
                    );
                    e.set(this, H::MoveMode, mode);
                    result = 5;
                }
            }
            _ => {}
        }
    }

    let mut looking = 0.0f32;
    if result == -1 {
        if e.get(this, H::bIgnoreLookAtPoint) {
            let timer = crate::native::to_float(
                e.get(this, H::fIgnoreLookAtPointTimer) as f64 - seconds as f64,
            );
            e.set(this, H::fIgnoreLookAtPointTimer, timer);
            if (timer as f64) < double(e, ZERO_DOUBLE) {
                e.set(this, H::bIgnoreLookAtPoint, false);
                result = 0;
            }
        }
        if result == -1 {
            looking = e.with_stack(0x60, |e, block| {
                no_path_turn(e, this, seconds, immobile, block)
            });
        }
        result = 0;
    }
    if !immobile {
        typed_call!(
            crate::ai::FAMILY,
            0x009e_4c60,
            crate::ai::detailed_paths::update_looking(
                e,
                this,
                x87_quiet(seconds),
                x87_quiet(looking)
            )
        );
    }
    result as u32
}

// Typed from 009e1d50
pub fn update_while_player_waits(e: &mut Engine, this: Ptr<H>, _unused_1: u32) -> u32 {
    typed_call!(
        crate::ai::FAMILY,
        0x009e_5480,
        crate::ai::detailed_paths::clear_blocked(e, this)
    );
    typed_call!(
        crate::ai::FAMILY,
        0x009e_68c0,
        crate::ai::detailed_paths::end_avoidance(e, this)
    );
    e.set(this, H::bRotateMode, false);
    e.set(this, H::eState, STATE_MOVING);
    e.set(this, H::eBlendRunning, 3);
    e.set(this, H::fFallTime, 0.0);
    let request = request_of(e, this);
    if request != 0 {
        let request = request_of(e, this);
        if engine_core::typed_call!(
            super::FAMILY,
            0x009e_20a0,
            super::fields::detailedactorpathhandler_read_u8_at_9f(
                e,
                crate::word_as(Ptr::<()>::new(request))
            )
        ) != 0
        {
            let player: u32 = e.global(PLAYER);
            let actor = e.get(this, H::pActor).addr();
            e.vcall(actor, ACTOR_SLOT_2C0, &args![player]);
            return 0;
        }
    }
    let traveled = e.vcall(this.addr(), SLOT_GET_DISTANCE_TRAVELED, &[]).f64();
    let _remaining = (x87_step(e.get(this, H::fPathLength) as f64) - traveled).single();
    e.with_stack(0x30, |e, block| {
        let destination = block;
        let first = block.byte_add(0x0c);
        let second = block.byte_add(0x18);
        let along = block.byte_add(0x24);
        let path = path_of(e, this);
        let source = engine_core::typed_call!(crate::pathing::FAMILY, 0x006b_05a0, crate::pathing::smoother_pov::last_node(e, crate::word_as(path))).addr();
        let location = engine_core::typed_call!(engine_core::typed::shared::FAMILY, 0x0071_7e50, engine_core::typed::shared::address_plus_4(e, source));
        engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_3420, crate::scripts::quest_commands::copy_position_words(e, crate::word_as(location), crate::word_as(destination)); registers location, destination);
        let angle_source = engine_core::typed_call!(engine_core::typed::shared::FAMILY, 0x005d_8a70, engine_core::typed::shared::address_plus_2c(e, source));
        let mut heading = crate::native::to_float(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_13c0, crate::forms::operations::get_z_angle_from_vector(e, crate::word_as(angle_source)); registers angle_source).f64());
        let cell = engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_d4f0, crate::pathing::location::cell(e, crate::word_as(location)));
        let worldspace = engine_core::typed_call!(crate::pathing::FAMILY, 0x0044_1110, crate::pathing::location::world_space(e, crate::word_as(location)));
        let time_scale = engine_core::typed_call!(crate::save::FAMILY, 0x0086_7950, crate::save::calendar::calendar_get_time_scale(e, crate::word_as(CALENDAR)); registers CALENDAR).f64();
        let hours = (x87_step(double(e, SECONDS_PER_HOUR)) / time_scale).single();
        let actor = e.get(this, H::pActor);
        let speed = engine_core::typed_call!(super::FAMILY, 0x008a_0b10, super::actor_p3::actor_get_current_speed(e, crate::word_as(actor)); registers actor).f64();
        let _distance = (x87_step(speed) * hours as f64).single();
        let mover = mover_of(e, this);
        let next = e.get(Ptr::<ActorMover>::new(mover), ActorMover::iNextNode) as u32 + 1;
        let path = path_of(e, this);
        let count = engine_core::typed_call!(crate::scripts::FAMILY, 0x005a_4320, crate::scripts::conditions_p2::fn_005a4320(e, crate::word_as(path)));
        let at_end = next == count;
        let kind = e.vcall(actor.addr(), ACTOR_SLOT_214, &[]).u32();
        let skip = kind == 4 && e.vcall(actor.addr(), ACTOR_SLOT_214, &[]).u32() == 9;
        if !skip {
            let request = request_of(e, this);
            let use_request = request != 0 && {
                let request = request_of(e, this);
                (engine_core::typed_call!(crate::forms::FAMILY, 0x0050_5c00, crate::forms::fields::read_u8_at_99(e, crate::word_as(request))) != 0) && at_end
            };
            if use_request {
                let request = request_of(e, this);
                heading = crate::native::to_float(engine_core::typed_call!(crate::forms::FAMILY, 0x0050_7e10, crate::forms::fields::read_f32_at_8c(e, crate::word_as(request)); registers request).f64());
            } else if (engine_core::typed_call!(super::FAMILY, 0x008b_3d10, super::actor_pathing::face_target_point(e, crate::word_as(mover))) != 0) {
                let target = first;
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, target));
                engine_core::typed_call!(super::FAMILY, 0x009d_e270, super::actor_mover::look_at_target(e, crate::word_as(mover), crate::word_as(target)));
                let tx = e.mem.u32(target.addr());
                let ty = e.mem.u32(target.addr() + 4);
                let tz = e.mem.u32(target.addr() + 8);
                engine_core::typed_call!(super::FAMILY, 0x009a_88e0, super::combat_utilities::projection::get_angle_to_projected_point(e, crate::word_as(second), crate::word_as(actor), super::combat_utilities::PointArg([tx, ty, tz])));
                let yaw = fld(e, second.addr() + 8);
                heading = crate::native::to_float(engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_1480, crate::forms::inventory_updates::clamp_angle(e, crate::word_as(yaw)))).f64());
            } else {
                let path = path_of(e, this);
                let count = engine_core::typed_call!(super::FAMILY, 0x008b_6800, super::actor_steps::count_at_20(e, crate::word_as(path)));
                if count <= 1 {
                    heading = crate::native::to_float(actor_heading(e, this));
                } else {
                    let path = path_of(e, this);
                    let node = engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_7970, crate::pathing::solution::current_node(e, crate::word_as(path), crate::word_as(count.wrapping_sub(2)))).addr();
                    let point = engine_core::typed_call!(engine_core::typed::shared::FAMILY, 0x0071_7e50, engine_core::typed::shared::address_plus_4(e, node));
                    engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_3420, crate::scripts::quest_commands::copy_position_words(e, crate::word_as(point), crate::word_as(first)); registers point, first);
                    let path = path_of(e, this);
                    let node = engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_7970, crate::pathing::solution::current_node(e, crate::word_as(path), crate::word_as(count.wrapping_sub(1)))).addr();
                    let point = engine_core::typed_call!(engine_core::typed::shared::FAMILY, 0x0071_7e50, engine_core::typed::shared::address_plus_4(e, node));
                    engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_3420, crate::scripts::quest_commands::copy_position_words(e, crate::word_as(point), crate::word_as(second)); registers point, second);
                    engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(second), crate::word_as(along), crate::word_as(first)));
                    heading = crate::native::to_float(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_13c0, crate::forms::operations::get_z_angle_from_vector(e, crate::word_as(along)); registers along).f64());
                }
            }
        }
        engine_core::typed_call!(super::FAMILY, 0x008a_d1c0, super::actor_life_state::move_group(e, crate::word_as(actor), crate::word_as(destination), crate::word_as(x87_quiet(heading)), crate::word_as(cell), crate::word_as(worldspace), true, false); words actor, destination, x87_quiet(heading), cell, worldspace, 1u32, 0u32);
        reset_move_delta(e, this);
        e.set(this, H::eState, STATE_DONE);
        if at_end {
            5
        } else {
            6
        }
    })
}

// Typed from 009e20c0
pub fn handle_door_opening(e: &mut Engine, this: Ptr<H>) -> u32 {
    match e.get(this, H::eDoorState) {
        0 => {
            let mover = Ptr::<ActorMover>::new(mover_of(e, this));
            let door_id = e.get(mover, ActorMover::DetectionDoorID);
            let door = if door_id != 0 {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_39c0,
                    crate::forms::tesform::form_by_id(e, crate::word_as(door_id))
                )
            } else {
                0
            };
            if door != 0 && e.vcall(door, DOOR_SLOT_F0, &[]).bool() {
                if typed_call!(
                    crate::forms::FAMILY,
                    0x0047_b250,
                    crate::forms::file_records::bgs_open_close_form_get_open_state(e, door)
                ) != 3
                {
                    return 0;
                }
                let request = request_of(e, this);
                if !(engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0073_cb80,
                    crate::interface::caravan_menu::fn_0073cb80(e, crate::word_as(request))
                ) != 0)
                {
                    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, door));
                    if typed_call!(
                        crate::ai::FAMILY,
                        0x009e_22d0,
                        crate::ai::detailed_paths::is_door_in_path(e, this, id)
                    ) {
                        let actor = e.get(this, H::pActor);
                        if engine_core::typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0057_3170,
                            crate::cell_refs::object_refr_p4::tes_object_refr_activate(
                                e,
                                crate::word_as(door),
                                crate::word_as(actor),
                                crate::word_as(0u32),
                                crate::word_as(0u32),
                                crate::word_as(1u32)
                            )
                        ) {
                            e.set(this, H::pCurrentDoor, Ptr::new(door));
                            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_4db0, crate::cell_refs::refr_lifecycle::set_targeted(e, crate::word_as(door), 1u8); words door, 1u32);
                            e.set(this, H::eDoorState, 1);
                        } else {
                            e.set(this, H::eDoorState, 2);
                        }
                    }
                }
                return e.get(this, H::eDoorState);
            }
            e.set(this, H::eDoorState, 0);
            0
        }
        1 => {
            let door = e.get(this, H::pCurrentDoor);
            if door.is_null() {
                e.set(this, H::eDoorState, 2);
                return 2;
            }
            match typed_call!(
                crate::forms::FAMILY,
                0x0047_b250,
                crate::forms::file_records::bgs_open_close_form_get_open_state(e, door.addr())
            ) {
                1 => {
                    e.set(this, H::pCurrentDoor, Ptr::NULL);
                    e.set(this, H::eDoorState, 0);
                    0
                }
                2 => 1,
                _ => 0,
            }
        }
        2 => 2,
        _ => {
            e.set(this, H::eDoorState, 0);
            0
        }
    }
}

// Typed from 009e22d0
pub fn is_door_in_path(e: &mut Engine, this: Ptr<H>, door_id: u32) -> bool {
    let actor = e.get(this, H::pActor);
    if path_of(e, this) == 0 {
        return e.with_stack(0x40, |e, block| {
            let filter = block;
            let location = block.byte_add(0x0c);
            let navmesh_holder = block.byte_add(0x34);
            let triangle = block.byte_add(0x38);
            engine_core::typed_call!(
                super::FAMILY,
                0x009e_2690,
                super::lifecycle::detailedactorpathhandler_construct(
                    e,
                    crate::word_as(filter),
                    crate::word_as(door_id)
                )
            );
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006d_cd70,
                crate::pathing::location::new_from_reference(
                    e,
                    crate::word_as(location),
                    crate::word_as(actor)
                )
            );
            e.call(LOCATION_RESOLVE_NAVMESH, &args![location, 0u32]);
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fb00,
                crate::extra_data::arrays::navmesh_ptr_null(e, crate::word_as(navmesh_holder))
            );
            door_triangle_flag(e, location, navmesh_holder, triangle, filter);
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006d_7490,
                crate::pathing::pathfind_misc::check_line_of_sight(
                    e,
                    crate::word_as(location),
                    crate::word_as(this.addr() + H::TetherTargetPoint.off),
                    engine_core::Ptr::new(0),
                    crate::word_as(filter)
                )
            );
            let hit = door_filter_hit(e, filter);
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(navmesh_holder))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004f_f7e0,
                crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
            );
            hit
        });
    }
    let path = path_of(e, this);
    let parameters = args![Ptr::<()>::new(path), door_id];
    if e.inline_helper().call(0x009e_2660, &parameters).bool() {
        return true;
    }
    let mut t = 0.0f32;
    loop {
        let path = path_of(e, this);
        let count = engine_core::typed_call!(
            super::FAMILY,
            0x008b_6800,
            super::actor_steps::count_at_20(e, crate::word_as(path))
        );
        if (t as f64) >= (x87_step(count as f64) - double(e, ONE_DOUBLE)).value() || t.is_nan() {
            return false;
        }
        let next = (x87_step(t as f64) + double(e, HALF)).single();
        let hit = e.with_stack(0x58, |e, block| {
            let start = block;
            let end = block.byte_add(0x0c);
            let filter = block.byte_add(0x18);
            let location = block.byte_add(0x24);
            let navmesh_holder = block.byte_add(0x4c);
            let triangle = block.byte_add(0x50);
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, start));
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, end));
            let path = path_of(e, this);
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006e_7a10,
                crate::pathing::solution::point_at(
                    e,
                    crate::word_as(path),
                    crate::word_as(x87_quiet(t)),
                    crate::word_as(start)
                )
            );
            let path = path_of(e, this);
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006e_7a10,
                crate::pathing::solution::point_at(
                    e,
                    crate::word_as(path),
                    crate::word_as(x87_quiet(next)),
                    crate::word_as(end)
                )
            );
            engine_core::typed_call!(
                super::FAMILY,
                0x009e_2690,
                super::lifecycle::detailedactorpathhandler_construct(
                    e,
                    crate::word_as(filter),
                    crate::word_as(door_id)
                )
            );
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006d_ce10,
                crate::pathing::location::new_at_reference(
                    e,
                    crate::word_as(location),
                    crate::word_as(start),
                    crate::word_as(actor)
                )
            );
            e.call(LOCATION_RESOLVE_NAVMESH, &args![location, 0u32]);
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fb00,
                crate::extra_data::arrays::navmesh_ptr_null(e, crate::word_as(navmesh_holder))
            );
            door_triangle_flag(e, location, navmesh_holder, triangle, filter);
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006d_7490,
                crate::pathing::pathfind_misc::check_line_of_sight(
                    e,
                    crate::word_as(location),
                    crate::word_as(end),
                    engine_core::Ptr::new(0),
                    crate::word_as(filter)
                )
            );
            let hit = door_filter_hit(e, filter);
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, crate::word_as(navmesh_holder))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004f_f7e0,
                crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
            );
            hit
        });
        if hit {
            return true;
        }
        t = (x87_step(t as f64) + double(e, HALF)).single();
    }
}

// Typed from 009e27e0
pub fn read_tether_distances(e: &mut Engine, this: Ptr<H>) -> bool {
    let min_move = fld(e, TETHER_MIN_MOVE);
    e.set(this, H::fTetherMinMove, min_move);
    let dist = fld(e, TETHER_DIST_FROM_ACTOR);
    e.set(this, H::fTetherDistFromActor, dist);
    let request = request_of(e, this);
    let radius = crate::native::to_float(engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0069_ef80,
        crate::pathing::search::request_radius(e, crate::word_as(request))
    ));
    e.set(this, H::fTetherDistFromActor, radius);
    let half = (x87_step(e.get(this, H::fTetherDistFromActor) as f64) * double(e, HALF)).single();
    e.set(this, H::fTetherMinMove, half);
    false
}

// Typed from 009e2830
pub fn get_distance_traveled(e: &mut Engine, this: Ptr<H>) -> f32 {
    if path_of(e, this) == 0 {
        0.0
    } else {
        x87_quiet(e.get(this, H::fDistanceTraveled))
    }
}

// Typed from 009e2860
pub fn get_distance_remaining(e: &mut Engine, this: Ptr<H>) -> f32 {
    let traveled = e.vcall(this.addr(), SLOT_GET_DISTANCE_TRAVELED, &[]).f64();
    let remaining = (x87_step(e.get(this, H::fPathLength) as f64) - traveled).single();
    let at_least = crate::native::to_float(engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(x87_quiet(remaining)), 0.0f32); registers x87_quiet(remaining), 0.0f32)
        .f64());
    x87_quiet(at_least)
}

// Typed from 009e28a0
pub fn get_percent_traveled(e: &mut Engine, this: Ptr<H>) -> f32 {
    if e.get(this, H::fPathLength) as f64 <= double(e, ZERO_DOUBLE) {
        return 1.0;
    }
    let traveled = e.vcall(this.addr(), SLOT_GET_DISTANCE_TRAVELED, &[]).f64();
    let fraction = (x87_step(traveled) / e.get(this, H::fPathLength) as f64).single();
    e.with_stack(4, |e, value| {
        e.mem.set_f32(value.addr(), fraction);
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0053_30e0,
            crate::game_update::image_space::clamp(
                e,
                crate::word_as(value),
                crate::word_as(0.0f32),
                crate::word_as(1.0f32)
            )
        );
        fld(e, value.addr())
    })
}

// Typed from 009e2900
pub fn compute_approximate_location(
    e: &mut Engine,
    this: Ptr<H>,
    result: Ptr,
    seconds: f32,
) -> Ptr {
    let mover = mover_of(e, this);
    if (engine_core::typed_call!(
        super::FAMILY,
        0x0097_f2f0,
        super::fields::read_u8_at_70(e, crate::word_as(mover))
    ) != 0)
    {
        let location = actor_location(e, this);
        copy_point(e, result.addr(), location);
        return result;
    }
    e.with_stack(4, |e, holder| {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0055_9a40,
            crate::scene::helpers::pointer_copy(
                e,
                crate::word_as(holder),
                crate::word_as(this.addr() + H::spPath.off)
            )
        );
        let path = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        let has_nodes = path != 0 && {
            let path = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
            engine_core::typed_call!(
                super::FAMILY,
                0x008b_6800,
                super::actor_steps::count_at_20(e, crate::word_as(path))
            ) != 0
        };
        if has_nodes {
            let mode = e.vcall(mover, MOVER_SLOT_1C, &[]).u32();
            let actor = e.get(this, H::pActor);
            let speed = if mode & 0x200 != 0 {
                crate::native::to_float(engine_core::typed_call!(
                    super::FAMILY,
                    0x0088_4eb0,
                    super::actor_p2_speed::run_speed(e, crate::word_as(actor))
                ))
            } else {
                crate::native::to_float(engine_core::typed_call!(
                    super::FAMILY,
                    0x0088_4dc0,
                    super::actor_p2_speed::walk_speed(e, crate::word_as(actor))
                ))
            };
            let distance = crate::native::to_float(speed as f64 * seconds as f64);
            let spline = fld(e, this.addr() + H::fCurrentSplineT.off);
            let path = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006e_8790,
                crate::pathing::solution::point_along(
                    e,
                    crate::word_as(path),
                    crate::word_as(result),
                    crate::word_as(spline),
                    crate::word_as(x87_quiet(distance))
                )
            );
        } else {
            let location = actor_location(e, this);
            copy_point(e, result.addr(), location);
        }
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(holder))
        );
    });
    result
}

// Typed from 009e2a80
pub fn is_waiting_for_avoidance(e: &mut Engine, this: Ptr<H>) -> bool {
    e.get(this, H::eAvoidState) == 2
}

// Typed from 009e2aa0
pub fn blend_run_direction(e: &mut Engine, this: Ptr<H>, seconds: f32) -> bool {
    let actor = e.get(this, H::pActor);
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_7bf0,
        crate::cell_refs::methods::extradataobjects_test_reference_kind_2(e, crate::word_as(actor))
    ) || engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_7bd0,
        crate::cell_refs::methods::extradataobjects_test_reference_kind(e, crate::word_as(actor))
    ) {
        e.set(this, H::MoveMode, 0);
        return true;
    }
    let old_mode = e.get(this, H::MoveMode);
    if e.get(this, H::bIgnoreLookAtPoint) {
        let timer = crate::native::to_float(
            e.get(this, H::fIgnoreLookAtPointTimer) as f64 - seconds as f64,
        );
        e.set(this, H::fIgnoreLookAtPointTimer, timer);
        if (timer as f64) < double(e, ZERO_DOUBLE) {
            e.set(this, H::bIgnoreLookAtPoint, false);
            e.set(this, H::fTimeInAnim, 1.0);
        }
    }
    let mover = mover_of(e, this);
    let mut base = engine_core::typed_call!(
        super::FAMILY,
        0x009d_d130,
        super::actor_mover::preferred_high_mode(e, crate::word_as(mover))
    );
    let mut direction = e.get(this, H::MoveMode) & 0x3f;
    if (engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x005a_2030,
        crate::dispatch::refs::byte_14d(e, crate::word_as(actor))
    ) != 0)
        && e.vcall(actor.addr(), ACTOR_SLOT_21C, &[]).bool()
    {
        e.set(this, H::MoveMode, base | 1);
        return true;
    }

    let facing = !e.get(this, H::bIgnoreLookAtPoint)
        && ((engine_core::typed_call!(
            super::FAMILY,
            0x008b_3d10,
            super::actor_pathing::face_target_point(e, crate::word_as(mover))
        ) != 0)
            || e.get(this, H::bIgnoreInitialRotation));
    if facing {
        e.with_stack(0x18, |e, block| {
            let point = block;
            let projected = block.byte_add(0x0c);
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
            let target_angle = if (engine_core::typed_call!(super::FAMILY, 0x008b_3d10, super::actor_pathing::face_target_point(e, crate::word_as(mover))) != 0) {
                engine_core::typed_call!(super::FAMILY, 0x009d_e270, super::actor_mover::look_at_target(e, crate::word_as(mover), crate::word_as(point)));
                let location = actor_location(e, this);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_78c0, crate::cell_refs::tes::fn_004578c0(e, crate::word_as(point), crate::word_as(location)));
                crate::native::to_float(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_13c0, crate::forms::operations::get_z_angle_from_vector(e, crate::word_as(point)); registers point).f64())
            } else if e.get(this, H::bIgnoreInitialRotationKeepActorHeading) {
                copy_point(e, point.addr(), NO_POINT);
                crate::native::to_float(actor_heading(e, this))
            } else if path_of(e, this) != 0 {
                let parameter = fld(e, this.addr() + H::fIgnoreInitialRotationTetherParam.off);
                let path = path_of(e, this);
                engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_7a10, crate::pathing::solution::point_at(e, crate::word_as(path), crate::word_as(parameter), crate::word_as(point)));
                let location = actor_location(e, this);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_78c0, crate::cell_refs::tes::fn_004578c0(e, crate::word_as(point), crate::word_as(location)));
                crate::native::to_float(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_13c0, crate::forms::operations::get_z_angle_from_vector(e, crate::word_as(point)); registers point).f64())
            } else {
                copy_point(e, point.addr(), NO_POINT);
                crate::native::to_float(actor_heading(e, this))
            };
            let tether = this.addr() + H::TetherTargetPoint.off;
            let (tx, ty, tz) = (
                e.mem.u32(tether),
                e.mem.u32(tether + 4),
                e.mem.u32(tether + 8),
            );
            let location = actor_location(e, this);
            let (lx, ly, lz) = (
                e.mem.u32(location),
                e.mem.u32(location + 4),
                e.mem.u32(location + 8),
            );
            engine_core::typed_call!(super::FAMILY, 0x009a_8af0, super::combat_utilities::projection::get_angle_to_projected_point_ov2(e, crate::word_as(projected), super::combat_utilities::PointArg([lx, ly, lz]), super::combat_utilities::PointArg([tx, ty, tz])));
            let pitch = fld(e, projected.addr());
            let yaw = fld(e, projected.addr() + 8);
            let near_vertical = (engine_core::typed_call!(crate::dispatch::FAMILY, 0x005a_2030, crate::dispatch::refs::byte_14d(e, crate::word_as(actor))) != 0) && {
                let off = pitch_off_vertical(e, pitch);
                off < double(e, FIFTEEN_DEGREES)
            };
            let angle = if near_vertical {
                x87_quiet(target_angle)
            } else {
                yaw
            };
            let side = block.byte_add(0x14);
            e.mem.set_f32(side.addr(), 1.0);
            let angle = crate::native::to_float(engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_1480, crate::forms::inventory_updates::clamp_angle(e, crate::word_as(angle)))).f64());
            let turn = crate::native::to_float(e
                .call(
                    ANGLE_DIFFERENCE,
                    &args![x87_quiet(angle), x87_quiet(target_angle), side],
                )
                .f64());
            if e.get(this, H::fTimeInAnim) as f64 > double(e, QUARTER) {
                let turn_abs = engine_core::typed_call!(crate::pathing::FAMILY, 0x0040_8840, crate::pathing::point::abs(e, crate::word_as(x87_quiet(turn))); registers x87_quiet(turn)).f64();
                if turn_abs > double(e, DEGREES_TO_RADIANS) {
                    let degrees = (x87_step(turn as f64) * double(e, RADIANS_TO_DEGREES)).single();
                    let mut chosen = None;
                    let degrees_abs = engine_core::typed_call!(crate::pathing::FAMILY, 0x0040_8840, crate::pathing::point::abs(e, crate::word_as(x87_quiet(degrees))); registers x87_quiet(degrees)).f64();
                    if degrees_abs > double(e, LARGE_TURN) && actor_group_loaded(e, this, 4) {
                        let off = pitch_off_vertical(e, pitch);
                        let backwards = if off >= double(e, FIFTEEN_DEGREES) {
                            true
                        } else {
                            !(engine_core::typed_call!(crate::dispatch::FAMILY, 0x005a_2030, crate::dispatch::refs::byte_14d(e, crate::word_as(actor))) != 0)
                        };
                        if backwards {
                            chosen = Some(2);
                        }
                    }
                    direction = match chosen {
                        Some(bits) => bits,
                        None => {
                            let degrees_abs = engine_core::typed_call!(crate::pathing::FAMILY, 0x0040_8840, crate::pathing::point::abs(e, crate::word_as(x87_quiet(degrees))); registers x87_quiet(degrees)).f64();
                            if degrees_abs > double(e, SMALL_TURN) {
                                let side_value = e.mem.f32(side.addr());
                                let (group, bits) = if side_value as f64 > double(e, ZERO_DOUBLE) {
                                    (5, 4)
                                } else {
                                    (6, 8)
                                };
                                if e.vcall(actor.addr(), ACTOR_SLOT_21C, &[]).bool()
                                    && !actor_group_loaded(e, this, group)
                                {
                                    e.set(this, H::bIgnoreLookAtPoint, true);
                                    e.set(this, H::fIgnoreLookAtPointTimer, 1.0);
                                    1
                                } else {
                                    bits
                                }
                            } else {
                                1
                            }
                        }
                    };
                } else {
                    direction = e.vcall(mover, MOVER_SLOT_1C, &[]).u32() & 0x3f;
                }
            } else {
                let time = crate::native::to_float(e.get(this, H::fTimeInAnim) as f64 + seconds as f64);
                e.set(this, H::fTimeInAnim, time);
            }
        });
    } else {
        direction = e.vcall(mover, MOVER_SLOT_1C, &[]).u32() & 0x3f;
    }

    let blend = match e.get(this, H::eBlendRunning) {
        1 => true,
        2 => {
            e.set(this, H::eBlendRunning, 3);
            false
        }
        3 => {
            let start = base & 0x200 != 0
                && (old_mode & 0x200 == 0 || (old_mode & 0x30 != 0 && direction & 0x30 == 0));
            if start {
                e.set(this, H::eBlendRunning, 1);
                let duration = e
                    .call(ACTOR_GET_ANIM_GROUP_DURATION, &args![actor, 3u32])
                    .f64();
                e.set(
                    this,
                    H::fRunWalkTime,
                    (x87_step(duration) * double(e, HALF)).single(),
                );
            }
            start
        }
        _ => false,
    };
    if blend {
        base = (base & !0x200) | 0x100;
        let time = crate::native::to_float(e.get(this, H::fRunWalkTime) as f64 - seconds as f64);
        e.set(this, H::fRunWalkTime, time);
        if (time as f64) < double(e, ZERO_DOUBLE) {
            e.set(this, H::eBlendRunning, 2);
            e.set(this, H::fRunWalkTime, 0.0);
        }
    }
    e.set(this, H::MoveMode, direction | base);
    true
}

// Typed from 009e3110
pub fn compute_path_passes_through_players_area(e: &mut Engine, this: Ptr<H>) -> bool {
    let path = path_of(e, this);
    if path == 0 {
        return false;
    }
    let path = path_of(e, this);
    if !engine_core::typed_call!(
        super::FAMILY,
        0x009d_c530,
        super::actor_mover::path_is_usable(e, crate::word_as(path))
    ) {
        return false;
    }
    let path = path_of(e, this);
    let count = engine_core::typed_call!(
        super::FAMILY,
        0x008b_6800,
        super::actor_steps::count_at_20(e, crate::word_as(path))
    );
    let mut index = e.get(this, H::iCurrentNodeIndex).wrapping_add(1);
    let mut by_cell = true;
    let player: u32 = e.global(PLAYER);
    let mut cell = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
    );
    let mut worldspace = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(player)
        )
    ))
    .u32();
    if cell == 0 {
        let tes: u32 = e.global(TES);
        cell = engine_core::typed_call!(
            super::FAMILY,
            0x005f_36f0,
            super::movement::word_at_34(e, crate::word_as(tes))
        );
        if cell == 0 {
            by_cell = false;
        }
    }
    if !by_cell && worldspace == 0 {
        let tes: u32 = e.global(TES);
        worldspace = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x004f_d3e0,
            crate::multibound::getters::world_space(e, crate::word_as(tes))
        );
        if worldspace == 0 {
            return false;
        }
    }
    while index < count {
        let path = path_of(e, this);
        let node = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_7970,
            crate::pathing::solution::current_node(e, crate::word_as(path), crate::word_as(index))
        )
        .addr();
        index = index.wrapping_add(1);
        if node == 0 {
            continue;
        }
        let location = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, node)
        );
        if by_cell {
            if cell
                == engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x006d_d4f0,
                    crate::pathing::location::cell(e, crate::word_as(location))
                )
            {
                return true;
            }
        } else if worldspace
            == engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0044_1110,
                crate::pathing::location::world_space(e, crate::word_as(location))
            )
        {
            return true;
        }
        if !engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_2330,
            crate::pathing::requests::flags_2330(e, crate::word_as(node))
        ) {
            continue;
        }
        let linked = e
            .call(0x009e_32d0, &engine_core::args![Ptr::<()>::new(node)])
            .u32();
        if linked == 0 {
            continue;
        }
        let holder = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8e50,
            crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
                e,
                crate::word_as(linked)
            )
        ))
        .u32();
        if holder == 0 {
            continue;
        }
        let reference = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        if reference == 0 {
            continue;
        }
        if by_cell {
            if cell
                == engine_core::typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
                )
            {
                return true;
            }
        } else if worldspace
            == engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5d70,
                crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                    e,
                    crate::word_as(reference)
                )
            ))
            .u32()
        {
            return true;
        }
    }
    false
}

// Typed from 009e32f0
pub fn get_move_delta(e: &mut Engine, this: Ptr<H>, result: Ptr) -> bool {
    if e.get(this, H::bDeltaComputedThisFrame) {
        e.set(this, H::bDeltaComputedThisFrame, false);
        copy_point(e, result.addr(), this.addr() + H::MoveDelta.off);
        true
    } else {
        copy_point(e, result.addr(), NO_POINT);
        false
    }
}

// Typed from 009e3360
pub fn force_move_mode(e: &mut Engine, this: Ptr<H>, mode: u32) {
    e.set(this, H::MoveMode, mode);
}

// Typed from 009e3380
pub fn handle_previous_path_transition(e: &mut Engine, this: Ptr<H>, previous: Ptr<H>) {
    if previous.is_null() || !e.vcall(previous.addr(), SLOT_IS_DETAILED, &[]).bool() {
        return;
    }
    let mode = e.get(previous, H::MoveMode);
    e.set(this, H::MoveMode, mode);
    let blend = e.get(previous, H::eBlendRunning);
    e.set(this, H::eBlendRunning, blend);
    copy_float_field(e, this, previous, H::fRunWalkTime);
    copy_float_field(e, this, previous, H::fTimeInAnim);
    copy_float_field(e, this, previous, H::fAvoidanceDetectionValue);
    match e.get(previous, H::eAvoidState) {
        2 => {
            e.set(this, H::eAvoidState, 2);
            copy_float_field(e, this, previous, H::fActorAvoidanceTimer);
            copy_float_field(e, this, previous, H::fWaitTime);
        }
        3 => {
            e.set(this, H::eAvoidState, 4);
            copy_float_field(e, this, previous, H::fActorAvoidanceTimer);
            e.set(this, H::fWaitTime, 0.0);
            let from = previous.addr() + H::ActorAvoidList.off;
            let to = this.addr() + H::ActorAvoidList.off;
            loop {
                let list = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, from));
                if e.mem.u32(list) == 0 {
                    break;
                }
                let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, from));
                crate::forms::unplaced_a_005::prepend(e, to, item);
                engine_core::typed_call!(
                    crate::sky::FAMILY,
                    0x0063_f7b0,
                    crate::sky::runs::pop_first_node(e, crate::word_as(from))
                );
            }
        }
        _ => {}
    }
    let ignore = e.mem.u8(previous.addr() + H::bIgnoreLookAtPoint.off);
    e.mem
        .set_u8(this.addr() + H::bIgnoreLookAtPoint.off, ignore);
    copy_float_field(e, this, previous, H::fIgnoreLookAtPointTimer);
    if e.get(previous, H::bWaitingForUpdate) {
        e.set(this, H::bWaitingForUpdate, true);
        copy_point(
            e,
            this.addr() + H::LastTetherPoint.off,
            previous.addr() + H::LastTetherPoint.off,
        );
        copy_point(
            e,
            this.addr() + H::TetherTargetPoint.off,
            previous.addr() + H::TetherTargetPoint.off,
        );
    }
}

// Typed from 009e3520
pub fn forward_move_delta(e: &mut Engine, this: Ptr<H>, seconds: f32) {
    let actor = e.get(this, H::pActor);
    if !e
        .call(
            ACTOR_COMPUTE_MOVE_DELTA,
            &args![actor, this.addr() + H::MoveDelta.off],
        )
        .bool()
    {
        let speed = engine_core::typed_call!(super::FAMILY, 0x008a_0b10, super::actor_p3::actor_get_current_speed(e, crate::word_as(actor)); registers actor).f64();
        let y = (x87_step(speed) * seconds as f64).single();
        e.mem.set_f32(this.addr() + H::MoveDelta.off + 4, y);
    }
}

// Typed from 009e3560
pub fn move_toward_tether(e: &mut Engine, this: Ptr<H>, _unused_1: u32) {
    let actor = e.get(this, H::pActor);
    if (engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x005a_2030,
        crate::dispatch::refs::byte_14d(e, crate::word_as(actor))
    ) != 0)
    {
        e.with_stack(0x54, |e, block| {
            let point = block;
            let position = block.byte_add(0x0c);
            let matrix = block.byte_add(0x18);
            let rotated = block.byte_add(0x3c);
            let tether = this.addr() + H::TetherTargetPoint.off;
            copy_point(e, point.addr(), tether);
            let water = crate::native::to_float(engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_b0a0, crate::cell_refs::reference_streams::tes_object_refr_get_relevant_water_height(e, crate::word_as(actor)))).f64());
            if water as f64 != double(e, NO_WATER_HEIGHT) && water < e.mem.f32(tether + 8) {
                let height = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_b0a0, crate::cell_refs::reference_streams::tes_object_refr_get_relevant_water_height(e, crate::word_as(actor)))).f64();
                e.mem
                    .set_f32(tether + 8, (x87_step(height) - double(e, UNDER_WATER)).single());
            }
            let controller = engine_core::typed_call!(super::FAMILY, 0x0093_06d0, super::mobile_object::char_controller(e, crate::word_as(actor)));
            let actor_position = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_6aa0, crate::dispatch::refs::position(e, crate::word_as(actor))).addr();
            copy_point(e, position.addr(), actor_position);
            if controller != 0 {
                let half_height = (x87_step(engine_core::typed_call!(super::FAMILY, 0x0088_53a0, super::actor_update::height(e, crate::word_as(actor)); registers actor).f64()) * double(e, HALF)).value();
                let factor = e
                    .call(0x009e_3970, &engine_core::args![Ptr::<()>::new(controller)])
                    .f32() as f64;
                let z = (x87_step(factor) * half_height + e.mem.f32(position.addr() + 8) as f64).single();
                e.mem.set_f32(position.addr() + 8, z);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_78c0, crate::cell_refs::tes::fn_004578c0(e, crate::word_as(point), crate::word_as(position)));
            } else {
                let location = actor_location(e, this);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_78c0, crate::cell_refs::tes::fn_004578c0(e, crate::word_as(point), crate::word_as(location)));
            }
            let height = engine_core::typed_call!(super::FAMILY, 0x0088_53a0, super::actor_update::height(e, crate::word_as(actor)); registers actor).f64();
            let position_z = e.mem.f32(position.addr() + 8);
            let tether_z = e.mem.f32(tether + 8);
            if tether_z as f64 >= (x87_step(position_z as f64) - height).value() && position_z > tether_z {
                e.mem.set_f32(point.addr() + 8, 0.0);
            }
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x004a_0c10, crate::dispatch::math::normalize(e, crate::word_as(point)));
            let minus_one = fld(e, MINUS_ONE_FLOAT);
            engine_core::typed_call!(crate::game_update::FAMILY, 0x0053_30e0, crate::game_update::image_space::clamp(e, crate::word_as(point.addr() + 8), crate::word_as(minus_one), crate::word_as(1.0f32)));
            let z = fld(e, point.addr() + 8);
            let pitch = if z as f64 >= double(e, ZERO_DOUBLE) {
                let angle = crate::native::to_float(engine_core::typed_call!(crate::forms::FAMILY, 0x004f_6e40, crate::forms::region::float_acos(e, crate::word_as(z)); registers z).f64());
                (x87_step(double(e, HALF_PI)) - angle as f64).single()
            } else {
                let angle = crate::native::to_float(engine_core::typed_call!(crate::forms::FAMILY, 0x004f_6e40, crate::forms::region::float_acos(e, crate::word_as(-z)); registers -z).f64());
                (x87_step(angle as f64) - double(e, HALF_PI)).single()
            };
            let delta_y = e.mem.f32(this.addr() + H::MoveDelta.off + 4);
            let pitch =
                if (delta_y as f64) < double(e, ZERO_DOUBLE) && e.get(this, H::MoveMode) & 2 != 0 {
                    -pitch
                } else {
                    pitch
                };
            engine_core::typed_call!(crate::forms::FAMILY, 0x0052_4ac0, crate::forms::impact_records::nimatrix3_make_x_rotation(e, crate::word_as(matrix), crate::word_as(pitch)); registers matrix, pitch);
            let result = e
                .call(
                    POINT_TIMES_MATRIX,
                    &args![rotated, this.addr() + H::MoveDelta.off, matrix],
                )
                .u32();
            copy_point(e, this.addr() + H::MoveDelta.off, result);
        });
        return;
    }
    e.with_stack(0x3c, |e, block| {
        let point = block;
        let matrix = block.byte_add(0x0c);
        let rotated = block.byte_add(0x30);
        let source = if e.get(this, H::bMovementBlocked) {
            this.addr() + H::BlockedTargetPoint.off
        } else {
            this.addr() + H::TetherTargetPoint.off
        };
        copy_point(e, point.addr(), source);
        let location = actor_location(e, this);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_78c0, crate::cell_refs::tes::fn_004578c0(e, crate::word_as(point), crate::word_as(location)));
        e.mem.set_f32(point.addr() + 8, 0.0);
        let angle = crate::native::to_float(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_13c0, crate::forms::operations::get_z_angle_from_vector(e, crate::word_as(point)); registers point).f64());
        let mode = e.vcall(this.addr(), SLOT_GET_MOVE_MODE, &[]).u32() & 0xf;

        let offset = match mode {
            2 => fld(e, PI_FLOAT),
            4 => fld(e, ANGLE_LEFT),
            8 => fld(e, ANGLE_RIGHT),
            _ => 0.0,
        };
        let heading = actor_heading(e, this);
        let facing = (x87_step(heading) + offset as f64).single();
        let turn = crate::native::to_float(angle as f64 - facing as f64);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
        {let parameters=args![matrix, x87_quiet(turn)]; e.inline_helper().call(0x009e_1640,&parameters);};
        let result = engine_core::typed_call!(crate::dispatch::FAMILY, 0x004b_4500, crate::dispatch::math::rotate(e, crate::word_as(matrix), crate::word_as(rotated), crate::word_as(this.addr() + H::MoveDelta.off))).addr();
        copy_point(e, this.addr() + H::MoveDelta.off, result);
    });
}

// Typed from 009e3990
pub fn get_next_tether_point(e: &mut Engine, this: Ptr<H>, result: Ptr) -> bool {
    copy_point(e, result.addr(), this.addr() + H::TetherTargetPoint.off);
    true
}

// Typed from 009e39c0
pub fn clear_movement(e: &mut Engine, this: Ptr<H>) {
    copy_point(e, this.addr() + H::MoveDelta.off, NO_POINT);
    let mover = mover_of(e, this);
    let mode = engine_core::typed_call!(
        super::FAMILY,
        0x009d_d130,
        super::actor_mover::preferred_high_mode(e, crate::word_as(mover))
    );
    e.set(this, H::MoveMode, mode);
    e.set(this, H::fDistanceTraveled, 0.0);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.addr() + H::spPath.off),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.addr() + H::spRequest.off),
            engine_core::Ptr::new(0)
        )
    );
    e.set(this, H::bWaitingForUpdate, false);
    e.set(this, H::eDoorState, 0);
    e.set(this, H::pCurrentDoor, Ptr::NULL);
    e.set(this, H::eAvoidState, 1);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(
            e,
            crate::word_as(this.addr() + H::ActorAvoidList.off)
        )
    );
    e.set(this, H::eState, STATE_DONE);
}

// Typed from 009e3a70
pub fn get_next_node_location(e: &mut Engine, this: Ptr<H>, result: Ptr) -> Ptr {
    let has_nodes = path_of(e, this) != 0 && {
        let path = path_of(e, this);
        engine_core::typed_call!(
            super::FAMILY,
            0x008b_6800,
            super::actor_steps::count_at_20(e, crate::word_as(path))
        ) != 0
    };
    if !has_nodes {
        let location = actor_location(e, this);
        copy_point(e, result.addr(), location);
        return result;
    }
    let next = e.get(this, H::iCurrentNodeIndex).wrapping_add(1);
    let path = path_of(e, this);
    let count = engine_core::typed_call!(
        super::FAMILY,
        0x008b_6800,
        super::actor_steps::count_at_20(e, crate::word_as(path))
    );
    let node = if next < count {
        let next = e.get(this, H::iCurrentNodeIndex).wrapping_add(1);
        let path = path_of(e, this);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_7970,
            crate::pathing::solution::current_node(e, crate::word_as(path), crate::word_as(next))
        )
        .addr()
    } else {
        let path = path_of(e, this);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006b_05a0,
            crate::pathing::smoother_pov::last_node(e, crate::word_as(path))
        )
        .addr()
    };
    let location = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, node)
    );
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_3420, crate::scripts::quest_commands::copy_position_words(e, crate::word_as(location), crate::word_as(result)); registers location, result);
    result
}

// Typed from 009e3b60
pub fn get_node_location(e: &mut Engine, this: Ptr<H>, index: u32, result: Ptr) -> bool {
    if path_of(e, this) == 0 {
        return false;
    }
    let path = path_of(e, this);
    if index
        >= engine_core::typed_call!(
            super::FAMILY,
            0x008b_6800,
            super::actor_steps::count_at_20(e, crate::word_as(path))
        )
    {
        return false;
    }
    e.with_stack(12, |e, local| {
        let path = path_of(e, this);
        let node = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_7970,
            crate::pathing::solution::current_node(e, crate::word_as(path), crate::word_as(index))
        )
        .addr();
        let location = engine_core::typed_call!(engine_core::typed::shared::FAMILY, 0x0071_7e50, engine_core::typed::shared::address_plus_4(e, node));
        let copied = engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_3420, crate::scripts::quest_commands::copy_position_words(e, crate::word_as(location), crate::word_as(local)); registers location, local).u32();
        copy_point(e, result.addr(), copied);
    });
    true
}

// Typed from 009e3be0
pub fn is_movement_blocked(e: &mut Engine, this: Ptr<H>) -> u8 {
    e.mem.u8(this.addr() + H::bMovementBlocked.off)
}

// Typed from 009e3c00
pub fn update_tether_position(e: &mut Engine, this: Ptr<H>, distance: f32) {
    let path = path_of(e, this);
    if engine_core::typed_call!(
        super::FAMILY,
        0x008b_6800,
        super::actor_steps::count_at_20(e, crate::word_as(path))
    ) == 0
    {
        return;
    }
    let next = e.get(this, H::iCurrentNodeIndex).wrapping_add(1);
    let path = path_of(e, this);
    if next
        >= engine_core::typed_call!(
            super::FAMILY,
            0x008b_6800,
            super::actor_steps::count_at_20(e, crate::word_as(path))
        )
    {
        return;
    }
    let spline = fld(e, this.addr() + H::fCurrentSplineT.off);
    let path = path_of(e, this);
    let traveled = crate::native::to_float(engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_84b0, crate::pathing::solution::length_up_to(e, crate::word_as(path), crate::word_as(spline)); registers path, spline).f64());
    e.set(this, H::fDistanceTraveled, traveled);
    copy_point(
        e,
        this.addr() + H::LastTetherPoint.off,
        this.addr() + H::TetherTargetPoint.off,
    );
    typed_call!(
        crate::ai::FAMILY,
        0x009e_5480,
        crate::ai::detailed_paths::clear_blocked(e, this)
    );
    e.with_stack(16, |e, block| {
        let point = block;
        let parameter = block.byte_add(12);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
        let spline = fld(e, this.addr() + H::fCurrentSplineT.off);
        let (amount, forward) = if distance as f64 >= double(e, ZERO_DOUBLE) {
            (x87_quiet(distance), 1u32)
        } else {
            (-x87_quiet(distance), 0u32)
        };
        let path = path_of(e, this);
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_7e70, crate::pathing::solution::walk(e, crate::word_as(path), crate::word_as(spline), crate::word_as(amount), crate::word_as(forward), crate::word_as(parameter), crate::word_as(point)); words path, spline, amount, forward, parameter, point);
        let new_spline = fld(e, parameter.addr());
        e.set(this, H::fCurrentSplineT, new_spline);
        copy_point(e, this.addr() + H::TetherTargetPoint.off, point.addr());
    });
    let spline = e.get(this, H::fCurrentSplineT);
    let index = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, spline as f64)
    ))
    .u32();
    e.set(this, H::iCurrentNodeIndex, index);
    let mover = mover_of(e, this);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(mover))
    );
}

// Typed from 009e3d50
pub fn advance_tether(e: &mut Engine, this: Ptr<H>, _unused_1: u32) {
    let path = path_of(e, this);
    if engine_core::typed_call!(
        super::FAMILY,
        0x008b_6800,
        super::actor_steps::count_at_20(e, crate::word_as(path))
    ) == 0
    {
        return;
    }
    let path = path_of(e, this);
    if engine_core::typed_call!(
        super::FAMILY,
        0x008b_6800,
        super::actor_steps::count_at_20(e, crate::word_as(path))
    ) != 0
    {
        let next = e.get(this, H::iCurrentNodeIndex).wrapping_add(1);
        let path = path_of(e, this);
        if next
            >= engine_core::typed_call!(
                super::FAMILY,
                0x008b_6800,
                super::actor_steps::count_at_20(e, crate::word_as(path))
            )
        {
            tether_to_path_end(e, this);
            return;
        }
    }
    let mode = e.get(this, H::MoveMode);
    let zero = double(e, ZERO_DOUBLE);
    let delta = this.addr() + H::MoveDelta.off;
    if mode & 1 != 0 && (e.mem.f32(delta + 4) as f64) < zero {
        return;
    }
    if mode & 2 != 0 && e.mem.f32(delta + 4) as f64 > zero {
        return;
    }
    if mode & 4 != 0 && e.mem.f32(delta) as f64 > zero {
        return;
    }
    if mode & 8 != 0 && (e.mem.f32(delta) as f64) < zero {
        return;
    }
    e.with_stack(0x54, |e, block| {
        let direction = block;
        let matrix = block.byte_add(0x30);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
        let heading = crate::native::to_float(actor_heading(e, this));
        {let parameters=args![matrix, heading]; e.inline_helper().call(0x009e_1640,&parameters);};
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x004b_4500, crate::dispatch::math::rotate(e, crate::word_as(matrix), crate::word_as(direction), crate::word_as(delta)));
        let (mut along, mut ahead, mut distance) = tether_measures(e, this, block, true);
        let length = engine_core::typed_call!(crate::pathing::FAMILY, 0x004a_7290, crate::pathing::point::length_squared(e, crate::word_as(delta)); registers delta).f64();
        let limit = (x87_step(length) * double(e, FOUR)).single();
        let min_move = e.get(this, H::fTetherMinMove);
        let min_move_squared = crate::native::to_float(min_move as f64 * min_move as f64);
        let limit = crate::native::to_float(engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(x87_quiet(limit)), crate::word_as(x87_quiet(min_move_squared))); registers x87_quiet(limit), x87_quiet(min_move_squared))
            .f64());
        let advance = (along as f64) < zero || (ahead as f64) < zero || limit > distance;
        if !advance {
            return;
        }
        let spline = fld(e, this.addr() + H::fCurrentSplineT.off);
        let path = path_of(e, this);
        let traveled = crate::native::to_float(engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_84b0, crate::pathing::solution::length_up_to(e, crate::word_as(path), crate::word_as(spline)); registers path, spline).f64());
        e.set(this, H::fDistanceTraveled, traveled);
        copy_point(
            e,
            this.addr() + H::LastTetherPoint.off,
            this.addr() + H::TetherTargetPoint.off,
        );
        let last = last_node_parameter(e, this);
        if e.get(this, H::fCurrentSplineT) as f64 >= last {
            let last = last_node_parameter(e, this);
            e.set(this, H::fCurrentSplineT, crate::native::to_float(last));
            let spline = e.get(this, H::fCurrentSplineT);
            let index = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, spline as f64))).u32();
            e.set(this, H::iCurrentNodeIndex, index);
            tether_to_path_end(e, this);
            return;
        }
        let mut previous = x87_quiet(along);
        loop {
            let spline = (x87_step(e.get(this, H::fCurrentSplineT) as f64) + double(e, SPLINE_STEP)).single();
            e.set(this, H::fCurrentSplineT, spline);
            let path = path_of(e, this);
            engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_7a10, crate::pathing::solution::point_at(e, crate::word_as(path), crate::word_as(x87_quiet(spline)), crate::word_as(this.addr() + H::TetherTargetPoint.off)));
            (along, ahead, distance) = tether_measures(e, this, block, false);
            let last = last_node_parameter(e, this);
            if e.get(this, H::fCurrentSplineT) as f64 >= last {
                let last = last_node_parameter(e, this);
                e.set(this, H::fCurrentSplineT, crate::native::to_float(last));
                break;
            }
            let stop = if (along as f64) < zero || (ahead as f64) < zero {
                previous > along
            } else {
                limit <= distance
            };
            if stop {
                break;
            }
            previous = x87_quiet(along);
        }
        let spline = e.get(this, H::fCurrentSplineT);
        let index = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, spline as f64))).u32();
        e.set(this, H::iCurrentNodeIndex, index);
        let mover = mover_of(e, this);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0048_3710, crate::dispatch::refs::nothing_1(e, crate::word_as(mover)));
    });
}

// Typed from 009e4450
pub fn compute_heading_and_looking(
    e: &mut Engine,
    this: Ptr<H>,
    heading_out: Ptr,
    looking_out: Ptr,
) {
    let actor = e.get(this, H::pActor);
    let (heading, looking) = if e.get(this, H::bMovementBlocked) {
        (fld(e, this.addr() + H::fAlternateFacingAngle.off), 0.0)
    } else if e.get(this, H::bIgnoreInitialRotation) {
        let heading = if e.get(this, H::bIgnoreInitialRotationKeepActorHeading) {
            crate::native::to_float(actor_heading(e, this))
        } else if path_of(e, this) != 0 {
            e.with_stack(0x18, |e, block| {
                let point = block;
                let vector = block.byte_add(0x0c);
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
                let parameter = fld(e, this.addr() + H::fIgnoreInitialRotationTetherParam.off);
                let path = path_of(e, this);
                engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_7a10, crate::pathing::solution::point_at(e, crate::word_as(path), crate::word_as(parameter), crate::word_as(point)));
                let location = actor_location(e, this);
                engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(point), crate::word_as(vector), crate::word_as(location)));
                e.mem.set_f32(vector.addr() + 8, 0.0);
                crate::native::to_float(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_13c0, crate::forms::operations::get_z_angle_from_vector(e, crate::word_as(vector)); registers vector).f64())
            })
        } else {
            crate::native::to_float(actor_heading(e, this))
        };
        (heading, 0.0)
    } else if !e.get(this, H::bIgnoreLookAtPoint) && {
        let mover = mover_of(e, this);
        (engine_core::typed_call!(
            super::FAMILY,
            0x008b_3d10,
            super::actor_pathing::face_target_point(e, crate::word_as(mover))
        ) != 0)
    } {
        e.with_stack(0x48, |e, block| {
            let target = block;
            let firing = block.byte_add(0x0c);
            let difference = block.byte_add(0x18);
            let projected = block.byte_add(0x24);
            let vector = block.byte_add(0x30);
            let mut looking = 0.0f32;
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, target));
            let mover = mover_of(e, this);
            engine_core::typed_call!(super::FAMILY, 0x009d_e270, super::actor_mover::look_at_target(e, crate::word_as(mover), crate::word_as(target)));
            engine_core::typed_call!(super::FAMILY, 0x009a_8050, super::combat_utilities::projection::get_attacker_firing_location(e, crate::word_as(firing), crate::word_as(actor)));
            let offset = engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(firing), crate::word_as(difference), crate::word_as(target))).addr();
            let distance_squared = engine_core::typed_call!(crate::pathing::FAMILY, 0x0059_5c80, crate::pathing::point::length_xy_squared(e, crate::word_as(offset)); registers offset).f64();
            let radius_a = engine_core::typed_call!(super::FAMILY, 0x008b_e1b0, super::actor_p6b::radius(e, crate::word_as(actor)); registers actor).f64();
            let radius_b = engine_core::typed_call!(super::FAMILY, 0x008b_e1b0, super::actor_p6b::radius(e, crate::word_as(actor)); registers actor).f64();
            if (x87_step(radius_b) * radius_a * double(e, QUARTER)).value() > distance_squared {
                return (crate::native::to_float(actor_heading(e, this)), looking);
            }
            let tx = e.mem.u32(target.addr());
            let ty = e.mem.u32(target.addr() + 4);
            let tz = e.mem.u32(target.addr() + 8);
            engine_core::typed_call!(super::FAMILY, 0x009a_88e0, super::combat_utilities::projection::get_angle_to_projected_point(e, crate::word_as(projected), crate::word_as(actor), super::combat_utilities::PointArg([tx, ty, tz])));
            if !(engine_core::typed_call!(crate::dispatch::FAMILY, 0x005a_2030, crate::dispatch::refs::byte_14d(e, crate::word_as(actor))) != 0) {
                looking = fld(e, projected.addr());
            }
            let heading = if engine_core::typed_call!(super::FAMILY, 0x008b_e1b0, super::actor_p6b::radius(e, crate::word_as(actor)); registers actor).f64() >= double(e, HUNDRED) {
                let location = actor_location(e, this);
                engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(target), crate::word_as(vector), crate::word_as(location)));
                e.mem.set_f32(vector.addr() + 8, 0.0);
                crate::native::to_float(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_13c0, crate::forms::operations::get_z_angle_from_vector(e, crate::word_as(vector)); registers vector).f64())
            } else {
                fld(e, projected.addr() + 8)
            };
            (heading, looking)
        })
    } else {
        let heading = e.with_stack(0x18, |e, block| {
            let point = block;
            let vector = block.byte_add(0x0c);
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
            let has_nodes = path_of(e, this) != 0 && {
                let path = path_of(e, this);
                engine_core::typed_call!(super::FAMILY, 0x008b_6800, super::actor_steps::count_at_20(e, crate::word_as(path))) != 0
            };
            if has_nodes {
                let parameter =
                    (x87_step(e.get(this, H::fCurrentSplineT) as f64) + double(e, SPLINE_STEP)).single();
                let path = path_of(e, this);
                engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_7a10, crate::pathing::solution::point_at(e, crate::word_as(path), crate::word_as(parameter), crate::word_as(point)));
            } else {
                copy_point(e, point.addr(), this.addr() + H::TetherTargetPoint.off);
            }
            let location = actor_location(e, this);
            engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(point), crate::word_as(vector), crate::word_as(location)));
            let keep = (engine_core::typed_call!(crate::dispatch::FAMILY, 0x005a_2030, crate::dispatch::refs::byte_14d(e, crate::word_as(actor))) != 0) && {
                let length = engine_core::typed_call!(crate::pathing::FAMILY, 0x0045_7990, crate::pathing::point::length(e, crate::word_as(vector)); registers vector).f64();
                let limit = (x87_step(length) * double(e, NINETY_FIVE_HUNDREDTHS)).value();
                let z = fld(e, vector.addr() + 8);
                engine_core::typed_call!(crate::pathing::FAMILY, 0x0040_8840, crate::pathing::point::abs(e, crate::word_as(z)); registers z).f64() >= limit
            };
            if keep {
                crate::native::to_float(actor_heading(e, this))
            } else {
                crate::native::to_float(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_13c0, crate::forms::operations::get_z_angle_from_vector(e, crate::word_as(vector)); registers vector).f64())
            }
        });

        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x005a_2030,
            crate::dispatch::refs::byte_14d(e, crate::word_as(actor))
        );
        (heading, 0.0)
    };
    e.mem.set_f32(heading_out.addr(), x87_quiet(heading));
    e.mem.set_f32(looking_out.addr(), x87_quiet(looking));
}

// Typed from 009e4800
pub fn turn_toward_heading(e: &mut Engine, this: Ptr<H>, seconds: f32, scale_out: Ptr) -> f32 {
    let actor = e.get(this, H::pActor);
    e.with_stack(0x80, |e, block| {
        let heading = block;
        let looking = block.byte_add(4);
        let current = block.byte_add(8);
        let turn = block.byte_add(0x0c);
        let factor = block.byte_add(0x10);
        let wrapped = block.byte_add(0x14);
        let spline_out = block.byte_add(0x18);
        let tether = block.byte_add(0x1c);
        let to_tether = block.byte_add(0x28);
        let vector = block.byte_add(0x34);
        let goal = block.byte_add(0x40);
        let goal_offset = block.byte_add(0x4c);
        typed_call!(crate::ai::FAMILY, 0x009e_4450, crate::ai::detailed_paths::compute_heading_and_looking(e, this, heading, looking));
        let now = crate::native::to_float(actor_heading(e, this));
        e.mem.set_f32(current.addr(), now);
        wrap_pi(e, current);
        wrap_pi(e, heading);
        let difference =
            crate::native::to_float(e.mem.f32(heading.addr()) as f64 - e.mem.f32(current.addr()) as f64);
        e.mem.set_f32(turn.addr(), difference);
        wrap_pi(e, turn);
        let turn_value = fld(e, turn.addr());
        if engine_core::typed_call!(crate::pathing::FAMILY, 0x0040_8840, crate::pathing::point::abs(e, crate::word_as(turn_value)); registers turn_value).f64() >= double(e, DEGREES_TO_RADIANS) {
            e.mem.set_f32(factor.addr(), 1.0);
            if path_of(e, this) != 0
                && e.vcall(actor.addr(), ACTOR_SLOT_TURN_SPEED, &[]).f64() > double(e, FORTY_FIVE)
            {
                let location = actor_location(e, this);
                let offset = engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(this.addr() + H::TetherTargetPoint.off), crate::word_as(to_tether), crate::word_as(location))).addr();
                let distance = crate::native::to_float(engine_core::typed_call!(crate::pathing::FAMILY, 0x0045_7990, crate::pathing::point::length(e, crate::word_as(offset)); registers offset).f64());
                let speed = if e.get(this, H::MoveMode) & 0x200 != 0 {
                    crate::native::to_float(engine_core::typed_call!(super::FAMILY, 0x0088_4eb0, super::actor_p2_speed::run_speed(e, crate::word_as(actor))))
                } else {
                    crate::native::to_float(engine_core::typed_call!(super::FAMILY, 0x0088_4dc0, super::actor_p2_speed::walk_speed(e, crate::word_as(actor))))
                };
                let speed = x87_quiet(speed);
                copy_point(e, tether.addr(), this.addr() + H::TetherTargetPoint.off);
                if speed > distance {
                    let rest = crate::native::to_float(speed as f64 - distance as f64);
                    let spline = fld(e, this.addr() + H::fCurrentSplineT.off);
                    let path = path_of(e, this);
                    engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_7e70, crate::pathing::solution::walk(e, crate::word_as(path), crate::word_as(spline), crate::word_as(x87_quiet(rest)), true, crate::word_as(spline_out), crate::word_as(tether)); words path, spline, x87_quiet(rest), 1u32, spline_out, tether);
                }
                let now = crate::native::to_float(actor_heading(e, this));
                let location = actor_location(e, this);
                engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(tether), crate::word_as(vector), crate::word_as(location)));
                let towards = crate::native::to_float(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_13c0, crate::forms::operations::get_z_angle_from_vector(e, crate::word_as(vector)); registers vector).f64());
                e.mem
                    .set_f32(wrapped.addr(), crate::native::to_float(towards as f64 - now as f64));
                wrap_pi(e, wrapped);
                let wrapped_value = fld(e, wrapped.addr());
                let off = engine_core::typed_call!(crate::pathing::FAMILY, 0x0040_8840, crate::pathing::point::abs(e, crate::word_as(wrapped_value)); registers wrapped_value).f64();
                e.mem
                    .set_f32(factor.addr(), (x87_step(off) / double(e, HALF_PI)).single());
                let low = fld(e, MIN_TURN_FACTOR);
                engine_core::typed_call!(crate::game_update::FAMILY, 0x0053_30e0, crate::game_update::image_space::clamp(e, crate::word_as(factor), crate::word_as(low), crate::word_as(1.0f32)));
            }
            let rate = e.vcall(actor.addr(), ACTOR_SLOT_TURN_SPEED, &[]).f64();
            let step = (x87_step(rate) * double(e, DEGREES_TO_RADIANS) * seconds as f64 * double(e, THREE) * e.mem.f32(factor.addr()) as f64).single();
            let turn_value = fld(e, turn.addr());
            if (step as f64) < engine_core::typed_call!(crate::pathing::FAMILY, 0x0040_8840, crate::pathing::point::abs(e, crate::word_as(turn_value)); registers turn_value).f64() {
                let abs = |e: &mut Engine| {
                    let turn_value = fld(e, turn.addr());
                    engine_core::typed_call!(crate::pathing::FAMILY, 0x0040_8840, crate::pathing::point::abs(e, crate::word_as(turn_value)); registers turn_value).f64()
                };
                if abs(e) > double(e, TURN_SLOWEST) {
                    let scale = fld(e, SCALE_SLOWEST);
                    e.mem.set_f32(scale_out.addr(), scale);
                } else if abs(e) > double(e, TWO_DOUBLE) {
                    let scale = fld(e, ONE_TENTH_FLOAT);
                    e.mem.set_f32(scale_out.addr(), scale);
                } else if abs(e) > double(e, TURN_SLOW) {
                    let scale = fld(e, SCALE_SLOW);
                    e.mem.set_f32(scale_out.addr(), scale);
                } else if path_of(e, this) != 0 && request_of(e, this) != 0 {
                    let path = path_of(e, this);
                    let node = engine_core::typed_call!(crate::pathing::FAMILY, 0x006b_05a0, crate::pathing::smoother_pov::last_node(e, crate::word_as(path))).addr();
                    let point = engine_core::typed_call!(engine_core::typed::shared::FAMILY, 0x0071_7e50, engine_core::typed::shared::address_plus_4(e, node));
                    let end = engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_3420, crate::scripts::quest_commands::copy_position_words(e, crate::word_as(point), crate::word_as(goal)); registers point, goal).u32();
                    let location = actor_location(e, this);
                    let offset = engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(location), crate::word_as(goal_offset), crate::word_as(end))).addr();
                    let distance_squared = engine_core::typed_call!(crate::pathing::FAMILY, 0x0059_5c80, crate::pathing::point::length_xy_squared(e, crate::word_as(offset)); registers offset).f64();
                    let radius_a = engine_core::typed_call!(super::FAMILY, 0x008b_e1b0, super::actor_p6b::radius(e, crate::word_as(actor)); registers actor).f64();
                    let radius_b = engine_core::typed_call!(super::FAMILY, 0x008b_e1b0, super::actor_p6b::radius(e, crate::word_as(actor)); registers actor).f64();
                    if (x87_step(radius_b) * radius_a).value() > distance_squared {
                        let scale = fld(e, SCALE_NEAR_END);
                        e.mem.set_f32(scale_out.addr(), scale);
                    }
                }
            }
            let step = x87_quiet(step);
            engine_core::typed_call!(crate::game_update::FAMILY, 0x0053_30e0, crate::game_update::image_space::clamp(e, crate::word_as(turn), crate::word_as(-step), crate::word_as(step)));
            let new_heading =
                crate::native::to_float(e.mem.f32(current.addr()) as f64 + e.mem.f32(turn.addr()) as f64);
            e.mem.set_f32(heading.addr(), new_heading);
        }
        let turn_value = fld(e, turn.addr());
        let applied = crate::native::to_float(engine_core::typed_call!(crate::pathing::FAMILY, 0x0040_8840, crate::pathing::point::abs(e, crate::word_as(turn_value)); registers turn_value).f64());
        e.set(this, H::fLastRotationApplied, applied);
        let looking_value = fld(e, looking.addr());
        typed_call!(crate::ai::FAMILY, 0x009e_4c60, crate::ai::detailed_paths::update_looking(e, this, x87_quiet(seconds), looking_value));
        fld(e, heading.addr())
    })
}

// Typed from 009e4c60
pub fn update_looking(e: &mut Engine, this: Ptr<H>, seconds: f32, looking: f32) {
    let actor = e.get(this, H::pActor);
    let current = crate::native::to_float(engine_core::typed_call!(
        super::FAMILY,
        0x0093_1d70,
        super::movement::looking(e, crate::word_as(actor))
    ));
    let max_step = (x87_step(seconds as f64) * double(e, LOOKING_RATE)).single();
    let step = e.with_stack(4, |e, direction| {
        e.mem.set_f32(direction.addr(), 0.0);
        let turn = crate::native::to_float(e
            .call(
                ANGLE_DIFFERENCE,
                &args![x87_quiet(current), x87_quiet(looking), direction],
            )
            .f64());
        let size = crate::native::to_float(engine_core::typed_call!(crate::pathing::FAMILY, 0x0040_8840, crate::pathing::point::abs(e, crate::word_as(turn)); registers turn).f64());
        let mut step = x87_quiet(size);
        if max_step < step {
            step = x87_quiet(max_step);
        }
        (step, e.mem.f32(direction.addr()))
    });
    let new_looking = (x87_step(step.0 as f64) * step.1 as f64 + current as f64).single();
    engine_core::typed_call!(
        super::FAMILY,
        0x0093_1d90,
        super::movement::set_looking(
            e,
            crate::word_as(actor),
            crate::word_as(x87_quiet(new_looking))
        )
    );
}

// Typed from 009e4cf0
pub fn check_blocked(e: &mut Engine, this: Ptr<H>, seconds: f32) -> bool {
    let avoid = e.get(this, H::eAvoidState);
    if avoid == 3 || avoid == 4 {
        return true;
    }
    let actor = e.get(this, H::pActor);
    let (stuck, obstacle) = e.with_stack(0x30, |e, block| {
        let location = block;
        let tether_from_last = block.byte_add(0x0c);
        let tether_from_here = block.byte_add(0x18);
        let moved = block.byte_add(0x24);
        let actor_point = actor_location(e, this);
        copy_point(e, location.addr(), actor_point);
        let tether = this.addr() + H::TetherTargetPoint.off;
        let last = this.addr() + H::LastLocation.off;
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(tether),
                crate::word_as(tether_from_last),
                crate::word_as(last)
            )
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(tether),
                crate::word_as(tether_from_here),
                crate::word_as(location)
            )
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(location),
                crate::word_as(moved),
                crate::word_as(last)
            )
        );
        let mut stuck = false;
        let mut obstacle = false;
        let short = if !(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x005a_2030,
            crate::dispatch::refs::byte_14d(e, crate::word_as(actor))
        ) != 0)
        {
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0059_5c80,
                crate::pathing::point::length_xy_squared(e, crate::word_as(tether_from_last))
            );
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0058_9850,
                crate::pathing::point::length_2d(e, crate::word_as(tether_from_last))
            );
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0059_5c80,
                crate::pathing::point::length_xy_squared(e, crate::word_as(tether_from_here))
            );
            let moved_squared =
                typed_call!(leaf::FAMILY, 0x004b_6190, leaf::point3_dot(e, moved, moved))
                    .into_ret()
                    .f64();
            let expected = e.get(this, H::fLastFrameMinMoveDelta) as f64;
            (x87_step(expected) * expected * double(e, EIGHTH)).value() > moved_squared
        } else {
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x004a_7290,
                crate::pathing::point::length_squared(e, crate::word_as(tether_from_last))
            );
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, crate::word_as(tether_from_last))
            );
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x004a_7290,
                crate::pathing::point::length_squared(e, crate::word_as(tether_from_here))
            );
            let moved_squared =
                typed_call!(leaf::FAMILY, 0x004b_6190, leaf::point3_dot(e, moved, moved))
                    .into_ret()
                    .f64();
            let last_delta = this.addr() + H::LastFrameMinMoveDelta.off;
            let expected = typed_call!(
                leaf::FAMILY,
                0x004b_6190,
                leaf::point3_dot(e, last_delta, last_delta)
            )
            .into_ret()
            .f64();
            (x87_step(expected) * double(e, EIGHTH)).value() > moved_squared
        };
        if short {
            let controller = engine_core::typed_call!(
                super::FAMILY,
                0x0093_06d0,
                super::mobile_object::char_controller(e, crate::word_as(actor))
            );
            if controller != 0 && controller_touches_reference(e, controller) {
                obstacle = true;
            }
            stuck = true;
        }
        copy_point(e, last, location.addr());
        (stuck, obstacle)
    });
    if stuck {
        let time = if obstacle {
            (x87_step(seconds as f64) * double(e, FIFTH) + e.get(this, H::fBlockTime) as f64)
                .single()
        } else {
            crate::native::to_float(e.get(this, H::fBlockTime) as f64 + seconds as f64)
        };
        e.set(this, H::fBlockTime, time);
        if e.get(this, H::eState) == STATE_AT_END {
            e.set(this, H::eState, STATE_PAST_END);
            return false;
        }
    } else if !e.get(this, H::bMovementBlocked) {
        e.set(this, H::fBlockTime, 0.0);
        return true;
    }
    if e.get(this, H::fBlockTime) as f64 > double(e, BLOCK_TIME) {
        let animation = e.vcall(actor.addr(), ACTOR_SLOT_ANIMATION, &[]).u32();
        if animation != 0 {
            let animation = e.vcall(actor.addr(), ACTOR_SLOT_ANIMATION, &[]).u32();
            if engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0049_5be0,
                crate::animation::anim_object::should_be_moving(e, crate::word_as(animation))
            ) {
                e.set(this, H::bMovementBlocked, true);
            }
        }
    }
    let blocked = e.get(this, H::bMovementBlocked);
    if blocked {
        let avoid = e.get(this, H::eAvoidState);
        if avoid == 0 || avoid == 1 || avoid == 5 {
            mark_avoid_nodes(e, this);
        }
        let mover = mover_of(e, this);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(mover))
        );
    }
    !blocked
}

// Typed from 009e5480
pub fn clear_blocked(e: &mut Engine, this: Ptr<H>) {
    e.set(this, H::bMovementBlocked, false);
    e.set(this, H::fBlockTime, 0.0);
}

// Typed from 009e5690
pub fn find_blocking_actors(
    e: &mut Engine,
    actor: Ptr,
    request: Ptr,
    move_mode: u32,
    delta: Ptr,
    handler: Ptr<H>,
    result: Ptr,
) {
    e.with_stack(0x100, |e, block| {
        let matrix = block;
        let rotated = block.byte_add(0x24);
        let direction = block.byte_add(0x30);
        let position = block.byte_add(0x3c);
        let value = block.byte_add(0x48);
        let offset = block.byte_add(0x4c);
        let relative = block.byte_add(0x58);
        let other_matrix = block.byte_add(0x64);
        let other_direction = block.byte_add(0x88);
        let to_other = block.byte_add(0x94);
        let to_other_unit = block.byte_add(0xa0);
        let pair = block.byte_add(0xac);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
        let heading = crate::native::to_float(e
            .vcall(actor.addr(), ACTOR_SLOT_GET_HEADING, &args![0u32])
            .f64());
        {let parameters=args![matrix, heading]; e.inline_helper().call(0x009e_1640,&parameters);};
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x004b_4500, crate::dispatch::math::rotate(e, crate::word_as(matrix), crate::word_as(rotated), crate::word_as(delta)));
        copy_point(e, direction.addr(), rotated.addr());
        let tick = crate::native::to_float(engine_core::typed_call!(crate::scripts::FAMILY, 0x0084_d030, crate::scripts::run::float_at_c(e, crate::word_as(FRAME_OBJECT))));
        let look_ahead = setting_float(e, SETTING_AVOID_LOOK_AHEAD);
        let length = crate::native::to_float(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_7910, crate::cell_refs::tes::ni_point3_unitize_get_length(e, crate::word_as(direction)); registers direction).f64());
        let speed = crate::native::to_float(length as f64 / tick as f64);
        let reach = crate::native::to_float(look_ahead as f64 * speed as f64);
        let location = e.vcall(actor.addr(), ACTOR_SLOT_LOCATION, &[]).u32();
        copy_point(e, position.addr(), location);
        let radius = crate::native::to_float(engine_core::typed_call!(crate::pathing::FAMILY, 0x0069_ef80, crate::pathing::search::request_radius(e, crate::word_as(request))));
        e.mem.set_f32(value.addr(), 0.0);
        let mut factor = fld(e, AVOID_FACTOR_WALK);
        {let parameters=args![actor]; e.inline_helper().call(0x009e_55e0,&parameters).u32()};
        if move_mode & 0x200 != 0 {
            factor = fld(e, AVOID_FACTOR_RUN);
        }
        {let parameters=args![]; e.inline_helper().call(0x009e_54a0,&parameters).bool()};
        let mut i = 0u32;
        while i < e.global::<u32>(CANDIDATES_SIZE) {
            let slot = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, CANDIDATES, i)
            );
            let other = e.mem.u32(slot);
            i += 1;
            if other == actor.addr() {
                continue;
            }
            let other_location = e.vcall(other, ACTOR_SLOT_LOCATION, &[]).u32();
            copy_point(e, offset.addr(), other_location);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_78c0, crate::cell_refs::tes::fn_004578c0(e, crate::word_as(offset), crate::word_as(position)));
            let distance_squared = crate::native::to_float(engine_core::typed_call!(crate::pathing::FAMILY, 0x0059_5c80, crate::pathing::point::length_xy_squared(e, crate::word_as(offset)); registers offset).f64());
            if distance_squared as f64 > double(e, AVOID_RANGE_SQUARED) {
                continue;
            }
            let other_radius = crate::native::to_float(engine_core::typed_call!(super::FAMILY, 0x008b_e1b0, super::actor_p6b::radius(e, crate::word_as(other)); registers other).f64());
            let third = (x87_step(radius as f64) * double(e, THIRD)).value();
            if (other_radius as f64) < third || other_radius.is_nan() || third.is_nan() {
                continue;
            }
            copy_point(e, relative.addr(), rotated.addr());
            if engine_core::typed_call!(crate::game_update::FAMILY, 0x0049_38e0, crate::game_update::readers::is_moving(e, crate::word_as(other))) {
                actor_moving_direction(e, other, other_matrix, other_direction);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_78c0, crate::cell_refs::tes::fn_004578c0(e, crate::word_as(relative), crate::word_as(other_direction)));
            }
            let relative_length = crate::native::to_float(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_7910, crate::cell_refs::tes::ni_point3_unitize_get_length(e, crate::word_as(relative)); registers relative).f64());
            let near_a = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3e20, crate::game_update::readers::setting_float(e, crate::word_as(SETTING_AVOID_NEAR)));
            let near_b = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3e20, crate::game_update::readers::setting_float(e, crate::word_as(SETTING_AVOID_NEAR)));
            let near_squared = (x87_step(e.mem.f32(near_a) as f64) * e.mem.f32(near_b) as f64).value();
            if distance_squared as f64 > near_squared {
                let other_location = e.vcall(other, ACTOR_SLOT_LOCATION, &[]).u32();
                copy_point(e, to_other.addr(), other_location);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_78c0, crate::cell_refs::tes::fn_004578c0(e, crate::word_as(to_other), crate::word_as(position)));
                copy_point(e, to_other_unit.addr(), to_other.addr());
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x004a_0c10, crate::dispatch::math::normalize(e, crate::word_as(to_other_unit)));
                let ahead = typed_call!(
                    leaf::FAMILY,
                    0x004b_6190,
                    leaf::point3_dot(e, to_other_unit, direction)
                )
                .into_ret()
                .f64();
                if ahead < double(e, ZERO_DOUBLE) {
                    continue;
                }
            }
            let other_speed = crate::native::to_float(relative_length as f64 / tick as f64);
            let other_reach = crate::native::to_float(look_ahead as f64 * other_speed as f64);
            let mut distance = crate::native::to_float(radius as f64 + other_reach as f64);
            let minimum = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3e20, crate::game_update::readers::setting_float(e, crate::word_as(SETTING_AVOID_NEAR)));
            if e.mem.f32(minimum) > distance {
                let minimum = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3e20, crate::game_update::readers::setting_float(e, crate::word_as(SETTING_AVOID_NEAR)));
                distance = fld(e, minimum);
            }
            if typed_call!(crate::ai::FAMILY, 0x009e_6900, crate::ai::detailed_paths::actor_in_the_way(e,
                actor,
                handler,
                Ptr::new(other),
                position,
                relative,
                x87_quiet(distance),
                x87_quiet(factor),
                value,
                false)) {
                let hit = fld(e, value.addr());
                let entry: Ptr = e
                    .call(0x009e_5ab0, &engine_core::args![pair, other, hit])
                    .ptr();
                engine_core::typed_call!(crate::ai::FAMILY, 0x009e_99a0, crate::ai::actor_state::detailedactorpathhandler_query_simple_array_grow(e, crate::word_as(result), crate::word_as(entry)));
            }
        }
        let player: u32 = e.global(PLAYER);
        if typed_call!(crate::ai::FAMILY, 0x009e_6900, crate::ai::detailed_paths::actor_in_the_way(e,
            actor,
            handler,
            Ptr::new(player),
            position,
            rotated,
            x87_quiet(reach),
            x87_quiet(factor),
            value,
            false)) {
            let hit = fld(e, value.addr());
            let player: u32 = e.global(PLAYER);
            let entry: Ptr = e
                .call(0x009e_5ab0, &engine_core::args![pair, player, hit])
                .ptr();
            engine_core::typed_call!(crate::ai::FAMILY, 0x009e_99a0, crate::ai::actor_state::detailedactorpathhandler_query_simple_array_grow(e, crate::word_as(result), crate::word_as(entry)));
        }
    });
}

// Typed from 009e5ae0
pub fn needs_avoidance(e: &mut Engine, this: Ptr<H>, seconds: f32) -> u32 {
    let actor = e.get(this, H::pActor);
    let process = e.vcall(actor.addr(), ACTOR_SLOT_PROCESS, &[]).u32();
    if process == 0
        || !engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007f_f8e0,
            crate::interface::rendered::has_flag_4000(e, crate::word_as(process))
        )
    {
        return 0;
    }
    if engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_2470, crate::cell_refs::cell_state::has_cell_world_flag(e, crate::word_as(process)); registers process).bool() {
        let controller = engine_core::typed_call!(
            super::FAMILY,
            0x0093_06d0,
            super::mobile_object::char_controller(e, crate::word_as(actor))
        );
        let value = engine_core::typed_call!(super::FAMILY, 0x008a_3b50, super::actor_p3::fn_008a3b50(e, crate::word_as(controller)); registers controller).f64();
        let limit = setting_float(e, SETTING_AVOID_CONTROLLER_LIMIT);
        if (limit as f64) < value {
            return 0;
        }
    }
    if e.get(this, H::eAvoidState) != 2 {
        let speed = engine_core::typed_call!(crate::pathing::FAMILY, 0x0059_5c80, crate::pathing::point::length_xy_squared(e, crate::word_as(this.addr() + H::MoveDelta.off)); registers this.addr() + H::MoveDelta.off)
            .f64();
        if speed < double(e, QUARTER) {
            return 0;
        }
    }
    let avoid = e.get(this, H::eAvoidState);
    if avoid != 4 && avoid != 3 {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(
                e,
                crate::word_as(this.addr() + H::ActorAvoidList.off)
            )
        );
    }
    let target = {
        let parameters = args![actor];
        e.inline_helper().call(0x009e_55e0, &parameters).u32()
    };

    e.with_stack(0x310, |e, block| {
        let found = block.byte_add(0x300);
        let delta = block.byte_add(0x0c);
        let up = block.byte_add(0x18);
        let in_way = block.byte_add(0x24);
        let entry = block.byte_add(0x34);
        let location = block.byte_add(0x40);
        let scratch = block.byte_add(0x68);
        let nodes_block = block.byte_add(0x100);
        engine_core::typed_call!(super::FAMILY, 0x009e_9950, super::operations::detailedactorpathhandler_construct(e, crate::word_as(found)));
        copy_point(e, delta.addr(), this.addr() + H::MoveDelta.off);
        if e.get(this, H::eAvoidState) == 2 {
            let point = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, up, 0.0f32, 1.0f32, 0.0f32)
            );
            copy_point(e, delta.addr(), point);
        }
        let request = request_of(e, this);
        let mode = e.get(this, H::MoveMode);
        typed_call!(crate::ai::FAMILY, 0x009e_5690, crate::ai::detailed_paths::find_blocking_actors(e, actor, Ptr::new(request), mode, delta, this, found));
        engine_core::typed_call!(super::FAMILY, 0x008c_1c00, super::actor_p7::construct_actor_array(e, crate::word_as(in_way)));
        let cleanup = |e: &mut Engine| {
            engine_core::typed_call!(super::FAMILY, 0x008c_1cb0, super::lifecycle::destruct(e, crate::word_as(in_way)));
            engine_core::typed_call!(super::FAMILY, 0x009e_9980, super::lifecycle::detailedactorpathhandler_destruct(e, crate::word_as(found)));
        };
        let mut must_wait = false;
        let mut player_in_way = false;
        let mut i = 0u32;
        while i < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, found)) {
            let item = engine_core::typed_call!(crate::pathing::FAMILY, 0x0069_50d0, crate::pathing::search::entry_8(e, crate::word_as(found), crate::word_as(i)));
            let other = e.mem.u32(item);
            let item = engine_core::typed_call!(crate::pathing::FAMILY, 0x0069_50d0, crate::pathing::search::entry_8(e, crate::word_as(found), crate::word_as(i)));
            let weight = fld(e, item + 4);
            i += 1;
            let player: u32 = e.global(PLAYER);
            if other == player {
                if player != target {
                    if let Some(result) = other_at_path_end(e, this, player, scratch) {
                        cleanup(e);
                        return result;
                    }
                    let value = (x87_step(weight as f64) * seconds as f64 + e.get(this, H::fAvoidanceDetectionValue) as f64).single();
                    e.set(this, H::fAvoidanceDetectionValue, value);
                    e.mem.set_u32(entry.addr(), player);
                    engine_core::typed_call!(super::FAMILY, 0x007c_b2e0, super::components::hitdata_update_array_reserve_slot(e, crate::word_as(in_way), crate::word_as(entry)));
                    player_in_way = true;
                }
                continue;
            }
            let mut moving = engine_core::typed_call!(crate::game_update::FAMILY, 0x0049_38e0, crate::game_update::readers::is_moving(e, crate::word_as(other)))
                && !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(super::FAMILY, 0x008b_3c50, super::actor_pathing::path_handler_slot_3c(e, crate::word_as(other)))).bool();
            engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_cbb0, crate::pathing::location::new(e, crate::word_as(location)));
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(super::FAMILY, 0x008b_3860, super::actor_pathing::path_end_location(e, crate::word_as(other), crate::word_as(location))))
                .bool()
            {
                let request = request_of(e, this);
                let radius = crate::native::to_float(engine_core::typed_call!(crate::pathing::FAMILY, 0x0069_ef80, crate::pathing::search::request_radius(e, crate::word_as(request))));
                let own = scratch.byte_add(0x50);
                let built = engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_cd70, crate::pathing::location::new_from_reference(e, crate::word_as(own), crate::word_as(actor))).addr();
                let near = engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_eeb0, crate::pathing::location::within(e, crate::word_as(location), crate::word_as(built), crate::word_as(radius)));
                engine_core::typed_call!(crate::forms::FAMILY, 0x004f_f7e0, crate::forms::fields::write_save_game_vtable(e, crate::word_as(own)));
                if near {
                    moving = false;
                }
            }
            e.mem.set_u32(entry.addr(), other);
            if moving {
                if e.get(this, H::eAvoidState) == 2 {
                    engine_core::typed_call!(crate::forms::FAMILY, 0x004f_f7e0, crate::forms::fields::write_save_game_vtable(e, crate::word_as(location)));
                    cleanup(e);
                    return 1;
                }
                let value = (x87_step(weight as f64) * seconds as f64 + e.get(this, H::fAvoidanceDetectionValue) as f64).single();
                e.set(this, H::fAvoidanceDetectionValue, value);
                if e.get(this, H::MoveMode) & 0x200 != 0 {
                    if engine_core::typed_call!(super::FAMILY, 0x0088_46e0, super::actor_frame::mover_flags(e, crate::word_as(other))) & 0x200 != 0 {
                        must_wait = true;
                    } else {
                        engine_core::typed_call!(super::FAMILY, 0x007c_b2e0, super::components::hitdata_update_array_reserve_slot(e, crate::word_as(in_way), crate::word_as(entry)));
                    }
                } else if !(engine_core::typed_call!(super::FAMILY, 0x008b_c7d0, super::actor_p6b::has_follower(e, crate::word_as(actor), crate::word_as(other))) != 0) {
                    must_wait = true;
                    let threshold = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3e20, crate::game_update::readers::setting_float(e, crate::word_as(SETTING_AVOID_THRESHOLD)));
                    let threshold = e.mem.f32(threshold);
                    if threshold <= e.get(this, H::fAvoidanceDetectionValue) {
                        engine_core::typed_call!(crate::forms::FAMILY, 0x004f_f7e0, crate::forms::fields::write_save_game_vtable(e, crate::word_as(location)));
                        break;
                    }
                }
            } else {
                if e.get(this, H::eAvoidState) == 2 {
                    engine_core::typed_call!(crate::forms::FAMILY, 0x004f_f7e0, crate::forms::fields::write_save_game_vtable(e, crate::word_as(location)));
                    continue;
                }
                let value = (x87_step(weight as f64) * double(e, TWO_DOUBLE) * seconds as f64 + e.get(this, H::fAvoidanceDetectionValue) as f64).single();
                e.set(this, H::fAvoidanceDetectionValue, value);
                if target != 0 && other == target {
                    must_wait = true;
                }
                if let Some(result) = other_at_path_end(e, this, other, scratch) {
                    engine_core::typed_call!(crate::forms::FAMILY, 0x004f_f7e0, crate::forms::fields::write_save_game_vtable(e, crate::word_as(location)));
                    cleanup(e);
                    return result;
                }
                engine_core::typed_call!(super::FAMILY, 0x007c_b2e0, super::components::hitdata_update_array_reserve_slot(e, crate::word_as(in_way), crate::word_as(entry)));
            }
            engine_core::typed_call!(crate::forms::FAMILY, 0x004f_f7e0, crate::forms::fields::write_save_game_vtable(e, crate::word_as(location)));
        }

        if e.get(this, H::eAvoidState) == 2 {
            cleanup(e);
            return 0;
        }
        let value = e.get(this, H::fAvoidanceDetectionValue);
        if value as f64 == double(e, ZERO_DOUBLE) {
            cleanup(e);
            return 0;
        }
        let threshold = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3e20, crate::game_update::readers::setting_float(e, crate::word_as(SETTING_AVOID_THRESHOLD)));
        let threshold = e.mem.f32(threshold);
        let reached = threshold <= e.get(this, H::fAvoidanceDetectionValue);
        if reached {
            if must_wait {
                let wait = setting_float(e, SETTING_AVOID_WAIT_TIME);
                e.set(this, H::fWaitTime, wait);
                let timer = setting_float(e, SETTING_AVOIDANCE_TIMER);
                e.set(this, H::fActorAvoidanceTimer, timer);
                let mover = mover_of(e, this);
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x0048_3710, crate::dispatch::refs::nothing_1(e, crate::word_as(mover)));
                cleanup(e);
                return 1;
            }
            if !engine_core::typed_call!(crate::scene::FAMILY, 0x0076_b610, crate::scene::helpers::word_8_is_zero(e, crate::word_as(in_way))) {
                if e.get(this, H::eAvoidState) == 4
                    || player_in_way
                    || e.get(this, H::MoveMode) & 0x200 != 0
                {
                    let minimum = setting_float(e, SETTING_AVOID_MIN_TIMER);
                    let timer = fld(e, this.addr() + H::fActorAvoidanceTimer.off);
                    let longer = crate::native::to_float(engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(timer), crate::word_as(minimum)); registers timer, minimum).f64());
                    e.set(this, H::fActorAvoidanceTimer, longer);
                } else {
                    let timer = setting_float(e, SETTING_AVOID_REPATH_TIMER);
                    e.set(this, H::fActorAvoidanceTimer, timer);
                }
                let memory = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, 0x18u32));
                let nodes = if memory != 0 {
                    engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_3850, crate::pathing::requests::avoid_array_derived_new(e, crate::word_as(memory))).addr()
                } else {
                    0
                };
                let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, in_way));
                for j in 0..count {
                    let slot =
                        typed_call!(leaf::FAMILY, 0x0087_7a30, leaf::array_element(e, in_way, j));
                    crate::forms::unplaced_a_005::prepend(e, this.addr() + H::ActorAvoidList.off, slot);
                }
                add_avoid_nodes(e, this, nodes, nodes_block);
                let own = scratch;
                let built = engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_cd70, crate::pathing::location::new_from_reference(e, crate::word_as(own), crate::word_as(actor))).addr();
                let request = request_of(e, this);
                engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_3ac0, crate::pathing::pathfind_array_entries::set_origin(e, crate::word_as(request), crate::word_as(built)));
                engine_core::typed_call!(crate::forms::FAMILY, 0x004f_f7e0, crate::forms::fields::write_save_game_vtable(e, crate::word_as(own)));
                let request = request_of(e, this);
                engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_61e0, crate::pathing::pathfind_cover_objects::set_avoid_node_array(e, crate::word_as(request), crate::word_as(nodes)));
                let mover = mover_of(e, this);
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x0048_3710, crate::dispatch::refs::nothing_1(e, crate::word_as(mover)));
                cleanup(e);
                return 2;
            }
        }
        if !must_wait && engine_core::typed_call!(crate::scene::FAMILY, 0x0076_b610, crate::scene::helpers::word_8_is_zero(e, crate::word_as(in_way))) {
            let value = crate::native::to_float(e.get(this, H::fAvoidanceDetectionValue) as f64 - seconds as f64);
            e.set(this, H::fAvoidanceDetectionValue, value);
            if (value as f64) < double(e, ZERO_DOUBLE) {
                e.set(this, H::fAvoidanceDetectionValue, 0.0);
            }
        }
        cleanup(e);
        0
    })
}

// Typed from 009e68c0
pub fn end_avoidance(e: &mut Engine, this: Ptr<H>) {
    e.set(this, H::eAvoidState, 1);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(
            e,
            crate::word_as(this.addr() + H::ActorAvoidList.off)
        )
    );
    e.set(this, H::fAvoidanceDetectionValue, 0.0);
    e.set(this, H::fActorAvoidanceTimer, 0.0);
}

// Typed from 009e6900
#[allow(clippy::too_many_arguments)]
pub fn actor_in_the_way(
    e: &mut Engine,
    actor: Ptr,
    handler: Ptr<H>,
    other: Ptr,
    position: Ptr,
    direction: Ptr,
    distance: f32,
    threshold: f32,
    value_out: Ptr,
    quick: bool,
) -> bool {
    e.with_stack(0x24, |e, block| {
        let offset = block;
        let difference = block.byte_add(0x0c);
        let key = block.byte_add(0x18);
        let ratio = block.byte_add(0x1c);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, offset));
        e.mem.set_f32(value_out.addr(), 0.0);
        if !handler.is_null() {
            let avoid = e.get(handler, H::eAvoidState);
            if avoid == 4 || avoid == 3 {
                e.mem.set_u32(key.addr(), other.addr());
                if typed_call!(crate::forms::FAMILY, 0x005f_65d0, crate::forms::record_values::list_contains(e, Ptr::new(handler.addr() + H::ActorAvoidList.off), key))
                {
                    return false;
                }
            }
        }
        let other_location = e.vcall(other.addr(), ACTOR_SLOT_LOCATION, &[]).u32();
        let result = engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(other_location), crate::word_as(difference), crate::word_as(position))).addr();
        copy_point(e, offset.addr(), result);
        let forward = crate::native::to_float(engine_core::typed_call!(super::FAMILY, 0x008b_e420, super::actor_p6b::forward_length(e, crate::word_as(actor)); registers actor).f64());
        let radius = engine_core::typed_call!(super::FAMILY, 0x008b_e1b0, super::actor_p6b::radius(e, crate::word_as(other)); registers other).f64();
        let reach = (x87_step(radius) + distance as f64 + forward as f64).single();
        let reach_squared = crate::native::to_float(reach as f64 * reach as f64);
        let distance_squared = engine_core::typed_call!(crate::pathing::FAMILY, 0x0059_5c80, crate::pathing::point::length_xy_squared(e, crate::word_as(offset)); registers offset).f64();
        if reach_squared as f64 <= distance_squared
            || reach_squared.is_nan()
            || distance_squared.is_nan()
        {
            return false;
        }
        let z = fld(e, offset.addr() + 8);
        let height = engine_core::typed_call!(crate::pathing::FAMILY, 0x0040_8840, crate::pathing::point::abs(e, crate::word_as(z)); registers z).f64();
        if height >= double(e, HEIGHT_LIMIT) || height.is_nan() {
            return false;
        }
        if (engine_core::typed_call!(crate::ai_queries::FAMILY, 0x0049_3bb0, crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))) != 0)
            && e.vcall(actor.addr(), ACTOR_SLOT_42C, &[]).u32() == other.addr()
        {
            return false;
        }
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        let engaged = if process != 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            e.vcall(process, PROCESS_SLOT_278, &[]).u32()
        } else {
            0
        };
        if engaged != 0 && typed_call!(engine_core::typed::leaf::FAMILY,0x0044_ddc0,engine_core::typed::leaf::word_at_8(e, engaged)) == other.addr() {
            let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, engaged));
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::ai_queries::FAMILY, 0x0041_ca90, crate::ai_queries::queries::package_type(e, crate::word_as(first)))).u32() != 1 {
                return false;
            }
        }



        if e.jip_patches() & engine_core::extend::jip_patches::FIXES == 0
            || e.site(0x009e_6a82, &[offset.addr()]).is_none()
        {
            e.mem.set_f32(offset.addr() + 8, 0.0);
        }
        let length = crate::native::to_float(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_7910, crate::cell_refs::tes::ni_point3_unitize_get_length(e, crate::word_as(offset)); registers offset).f64());
        let near = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3e20, crate::game_update::readers::setting_float(e, crate::word_as(SETTING_AVOID_NEAR)));
        let close = e.mem.f32(near) > length;
        let remaining = crate::native::to_float(length as f64 - forward as f64);
        let remaining = crate::native::to_float(engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(x87_quiet(remaining)), 0.0f32); registers x87_quiet(remaining), 0.0f32)
            .f64());
        let dot = crate::native::to_float(typed_call!(
            leaf::FAMILY,
            0x004b_6190,
            leaf::point3_dot(e, offset, direction)
        )
        .into_ret()
        .f64());
        let hit = threshold <= dot || close;
        if !hit {
            return false;
        }
        if quick {
            return true;
        }
        e.mem
            .set_f32(ratio.addr(), crate::native::to_float(remaining as f64 / reach as f64));
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0053_30e0, crate::game_update::image_space::clamp(e, crate::word_as(ratio), crate::word_as(0.0f32), crate::word_as(1.0f32)));
        let scaled = (x87_step(e.mem.f32(ratio.addr()) as f64) * double(e, FOUR)).value();
        let quarters = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, scaled))).u32();
        let mut value = x87_quiet(dot);

        let squarings = match quarters.wrapping_sub(1) {
            0 => 1,
            1 => 2,
            2 | 3 => 3,
            _ => 0,
        };
        for _ in 0..squarings {
            value = crate::native::to_float(value as f64 * value as f64);
        }
        e.mem.set_f32(value_out.addr(), x87_quiet(value));
        true
    })
}

// Typed from 009e6ba0
pub fn set_wait_for_updated_path(e: &mut Engine, this: Ptr<H>, request: Ptr) {
    let has_nodes = path_of(e, this) != 0 && {
        let path = path_of(e, this);
        engine_core::typed_call!(
            super::FAMILY,
            0x008b_6800,
            super::actor_steps::count_at_20(e, crate::word_as(path))
        ) != 0
    };
    let player: u32 = e.global(PLAYER);
    if !has_nodes
        || engine_core::typed_call!(
            super::FAMILY,
            0x0094_df60,
            super::movement::is_sleeping_or_resting(e, crate::word_as(player))
        )
    {
        e.set(this, H::eState, 0);
        return;
    }
    e.set(this, H::fDistanceTraveled, 0.0);
    let actor = e.get(this, H::pActor);
    let tether = this.addr() + H::TetherTargetPoint.off;
    if e.get(this, H::bWaitingForUpdate) {
        set_request_origin(e, request, |e, location| {
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006d_ce10,
                crate::pathing::location::new_at_reference(
                    e,
                    crate::word_as(location),
                    crate::word_as(tether),
                    crate::word_as(actor)
                )
            )
            .addr()
        });
        return;
    }
    if e.get(this, H::eState) != STATE_MOVING {
        return;
    }
    e.set(this, H::bWaitingForUpdate, true);
    e.with_stack(0x80, |e, block| {
        let here = block;
        let destination = block.byte_add(0x0c);
        let origin = block.byte_add(0x18);
        let span = block.byte_add(0x24);
        let to_tether = block.byte_add(0x30);
        let start = block.byte_add(0x3c);
        let ahead = block.byte_add(0x48);
        let location = actor_location(e, this);
        copy_point(e, here.addr(), location);
        let stop = e.get(this, H::bMovementBlocked)
            || e.vcall(this.addr(), SLOT_IS_WAITING_FOR_AVOIDANCE, &[])
                .bool()
            || e.get(this, H::bRotateMode);
        if stop {
            copy_point(e, tether, here.addr());
            copy_point(e, this.addr() + H::LastTetherPoint.off, here.addr());
            e.set(this, H::eState, STATE_PAST_END);
            set_request_origin(e, request, |e, location| {
                engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_cd70, crate::pathing::location::new_from_reference(e, crate::word_as(location), crate::word_as(actor))).addr()
            });
            return;
        }
        let end = engine_core::typed_call!(crate::pathing::FAMILY, 0x006a_9540, crate::pathing::search::at_34(e, crate::word_as(request)));
        let end_point = engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_3420, crate::scripts::quest_commands::copy_position_words(e, crate::word_as(end), crate::word_as(destination)); registers end, destination).u32();
        let begin = engine_core::typed_call!(crate::animation::FAMILY, 0x0048_d150, crate::animation::transform::rotate_of(e, crate::word_as(request))).addr();
        let begin_point = engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_3420, crate::scripts::quest_commands::copy_position_words(e, crate::word_as(begin), crate::word_as(origin)); registers begin, origin).u32();
        let length = engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(begin_point), crate::word_as(span), crate::word_as(end_point))).addr();
        let request_length = crate::native::to_float(engine_core::typed_call!(crate::pathing::FAMILY, 0x0058_9850, crate::pathing::point::length_2d(e, crate::word_as(length)); registers length).f64());
        let mut lead = setting_float(e, SETTING_PATH_LEAD);
        if e.get(this, H::MoveMode) & 0x200 != 0 {
            let more = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3e20, crate::game_update::readers::setting_float(e, crate::word_as(SETTING_PATH_LEAD)));
            lead = crate::native::to_float(lead as f64 + e.mem.f32(more) as f64);
        }
        lead = crate::native::to_float(lead as f64 + lead as f64);
        if lead > request_length {
            lead = (x87_step(request_length as f64) * double(e, HALF)).single();
        }
        let offset = engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(here), crate::word_as(to_tether), crate::word_as(tether))).addr();
        let tether_distance = crate::native::to_float(engine_core::typed_call!(crate::pathing::FAMILY, 0x0058_9850, crate::pathing::point::length_2d(e, crate::word_as(offset)); registers offset).f64());
        if lead > tether_distance {
            let further = crate::native::to_float(lead as f64 - tether_distance as f64);
            typed_call!(crate::ai::FAMILY, 0x009e_3c00, crate::ai::detailed_paths::update_tether_position(e, this, x87_quiet(further)));
        } else {
            let back = crate::native::to_float(tether_distance as f64 - lead as f64);
            typed_call!(crate::ai::FAMILY, 0x009e_3c00, crate::ai::detailed_paths::update_tether_position(e, this, -x87_quiet(back)));
        }
        let mut outside = true;
        let cell = engine_core::typed_call!(crate::ai_queries::FAMILY, 0x008d_6f30, crate::ai_queries::queries::word_at_40(e, crate::word_as(actor)));
        let interior = cell != 0 && {
            let cell = engine_core::typed_call!(crate::ai_queries::FAMILY, 0x008d_6f30, crate::ai_queries::queries::word_at_40(e, crate::word_as(actor)));
            engine_core::typed_call!(crate::game_update::FAMILY, 0x0042_5fd0, crate::game_update::frame::cell_is_interior(e, crate::word_as(cell)))
        };
        if interior {
            outside = false;
        } else if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5d70, crate::cell_refs::reference_streams::tes_object_refr_get_world_space(e, crate::word_as(actor)))).u32() != 0 {
            let worldspace = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5d70, crate::cell_refs::reference_streams::tes_object_refr_get_world_space(e, crate::word_as(actor)))).u32();
            if engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_7550, crate::cell_refs::components::tes_world_space_get_cell_from_world_coord(e, crate::word_as(worldspace), crate::word_as(tether))).addr() != 0 {
                outside = false;
            }
        }
        if outside {
            copy_point(e, tether, here.addr());
            copy_point(e, this.addr() + H::LastTetherPoint.off, here.addr());
            e.set(this, H::eState, STATE_PAST_END);
            return;
        }
        copy_point(e, this.addr() + H::LastTetherPoint.off, here.addr());
        e.set(this, H::eState, STATE_AT_END);
        copy_point(e, start.addr(), tether);
        let mut use_heading = true;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, ahead));
        let parameter = (x87_step(e.get(this, H::fCurrentSplineT) as f64) + double(e, SPLINE_STEP)).single();
        let path = path_of(e, this);
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_7a10, crate::pathing::solution::point_at(e, crate::word_as(path), crate::word_as(parameter), crate::word_as(ahead)));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_78c0, crate::cell_refs::tes::fn_004578c0(e, crate::word_as(ahead), crate::word_as(tether)));
        let heading = crate::native::to_float(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_13c0, crate::forms::operations::get_z_angle_from_vector(e, crate::word_as(ahead)); registers ahead).f64());
        let list = this.addr() + H::ActorAvoidList.off;
        if !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
            let mut node = list;
            while node != 0 {
                let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let other = e.mem.u32(item);
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                let radius = crate::native::to_float(engine_core::typed_call!(super::FAMILY, 0x008b_e1b0, super::actor_p6b::radius(e, crate::word_as(other)); registers other).f64());
                let other_location = e.vcall(other, ACTOR_SLOT_LOCATION, &[]).u32();
                let location = actor_location(e, this);
                if engine_core::typed_call!(crate::pathing::FAMILY, 0x006b_a9e0, crate::pathing::navmeshmath::segment_circle_intersection(e, crate::word_as(location), crate::word_as(tether), crate::word_as(other_location), crate::word_as(radius)))
                {
                    let location = actor_location(e, this);
                    copy_point(e, start.addr(), location);
                    use_heading = false;
                    break;
                }
            }
        }
        set_request_origin(e, request, |e, location| {
            engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_ce10, crate::pathing::location::new_at_reference(e, crate::word_as(location), crate::word_as(start), crate::word_as(actor))).addr()
        });
        let current = request_of(e, this);
        if use_heading {
            engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_2bb0, crate::pathing::requests::set_initial_heading(e, crate::word_as(current), crate::word_as(x87_quiet(heading))));
        } else {
            engine_core::typed_call!(super::FAMILY, 0x009e_16c0, super::fields::detailedactorpathhandler_write_u8_at_a0(e, crate::word_as(Ptr::<()>::new(current))));
        }
    });
}

// Typed from 009e71b0
pub fn avoid_initial_nodes(e: &mut Engine, actor: Ptr, request: Ptr, handler: Ptr<H>) {
    if !handler.is_null() && e.get(handler, H::eAvoidState) == 3 {
        return;
    }
    let multiplier = fld(e, AVOID_RADIUS_WALK);

    e.with_stack(0xd0, |e, block| {
        let found = block.byte_add(0xc0);
        let slot = block.byte_add(0x0c);
        let nodes_block = block.byte_add(0x10);
        engine_core::typed_call!(
            super::FAMILY,
            0x009e_9950,
            super::operations::detailedactorpathhandler_construct(e, crate::word_as(found))
        );
        typed_call!(
            crate::ai::FAMILY,
            0x009e_5690,
            crate::ai::detailed_paths::find_blocking_actors(
                e,
                actor,
                request,
                0x101,
                Ptr::new(START_DELTA),
                handler,
                found
            )
        );
        if !engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0076_b610,
            crate::scene::helpers::word_8_is_zero(e, crate::word_as(found))
        ) {
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0069_ef80,
                crate::pathing::search::request_radius(e, crate::word_as(request))
            );
            let mut nodes = engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0069_e390,
                crate::pathing::search::first_word_at_94(e, crate::word_as(request))
            );
            if nodes == 0 {
                let memory = engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x00aa_13e0,
                    crate::crt::ni_file::allocate(e, 0x18u32)
                );
                nodes = if memory != 0 {
                    engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x006e_3850,
                        crate::pathing::requests::avoid_array_derived_new(
                            e,
                            crate::word_as(memory)
                        )
                    )
                    .addr()
                } else {
                    0
                };
                engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x006d_61e0,
                    crate::pathing::pathfind_cover_objects::set_avoid_node_array(
                        e,
                        crate::word_as(request),
                        crate::word_as(nodes)
                    )
                );
            }
            let mut i = 0u32;
            while i < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, found)) {
                let item = engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x0069_50d0,
                    crate::pathing::search::entry_8(e, crate::word_as(found), crate::word_as(i))
                );
                let other = e.mem.u32(item);
                e.mem.set_u32(slot.addr(), other);
                if !handler.is_null() {
                    crate::forms::unplaced_a_005::prepend(
                        e,
                        handler.addr() + H::ActorAvoidList.off,
                        slot,
                    );
                }
                let (radius, node_type) = avoid_node_radius(e, other, multiplier, None);
                avoid_nodes_for_actor(e, other, radius, node_type, nodes, nodes_block, |e| {
                    fld(e, AVOID_NODE_WEIGHT)
                });
                if !handler.is_null() {
                    e.set(handler, H::eAvoidState, 3);
                }
                i += 1;
            }
        }
        engine_core::typed_call!(
            super::FAMILY,
            0x009e_9980,
            super::lifecycle::detailedactorpathhandler_destruct(e, crate::word_as(found))
        );
    });
}

// Typed from 009e7550
pub fn check_for_end_rotate(e: &mut Engine, this: Ptr<H>) -> u8 {
    let request = request_of(e, this);
    if !(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_5c00,
        crate::forms::fields::read_u8_at_99(e, crate::word_as(request))
    ) != 0)
    {
        return 0;
    }
    let mover = Ptr::<ActorMover>::new(mover_of(e, this));
    let next = e.get(mover, ActorMover::iNextNode) as u32 + 1;
    let path = path_of(e, this);
    if next
        != engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005a_4320,
            crate::scripts::conditions_p2::fn_005a4320(e, crate::word_as(path))
        )
    {
        return 0;
    }
    let actor = e.get(this, H::pActor).addr();
    if e.vcall(actor, ACTOR_SLOT_214, &[]).u32() == 4
        || e.vcall(actor, ACTOR_SLOT_214, &[]).u32() == 9
    {
        return 0;
    }
    let request = request_of(e, this);
    let heading = crate::native::to_float(engine_core::typed_call!(crate::forms::FAMILY, 0x0050_7e10, crate::forms::fields::read_f32_at_8c(e, crate::word_as(request)); registers request).f64());
    typed_call!(
        crate::ai::FAMILY,
        0x009e_7610,
        crate::ai::detailed_paths::init_rotation_mode(e, this, heading, false, false)
    );
    e.mem.u8(this.addr() + H::bRotateMode.off)
}

// Typed from 009e7610
pub fn init_rotation_mode(
    e: &mut Engine,
    this: Ptr<H>,
    heading: f32,
    exact: bool,
    running_only: bool,
) -> bool {
    if e.get(this, H::bIgnoreInitialRotation) {
        return false;
    }
    let mut heading = heading;
    if (heading as f64) < double(e, ZERO_DOUBLE) {
        let full = fld(e, TWO_PI_FLOAT);
        let raised = (x87_step(heading as f64) + double(e, TWO_PI_DOUBLE)).single();
        heading = crate::native::to_float(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_1500, crate::forms::operations::globalfunc_query(e, crate::word_as(x87_quiet(raised)), crate::word_as(full)); registers x87_quiet(raised), full).f64());
    } else if heading as f64 >= double(e, TWO_PI_DOUBLE) {
        let full = fld(e, TWO_PI_FLOAT);
        heading = crate::native::to_float(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_1500, crate::forms::operations::globalfunc_query(e, crate::word_as(x87_quiet(heading)), crate::word_as(full)); registers x87_quiet(heading), full).f64());
    }
    let (turn_abs, side) = e.with_stack(4, |e, direction| {
        let now = crate::native::to_float(actor_heading(e, this));
        let turn = crate::native::to_float(e
            .call(ANGLE_DIFFERENCE, &args![now, x87_quiet(heading), direction])
            .f64());
        let turn_abs = crate::native::to_float(engine_core::typed_call!(crate::pathing::FAMILY, 0x0040_8840, crate::pathing::point::abs(e, crate::word_as(x87_quiet(turn))); registers x87_quiet(turn)).f64());
        (turn_abs, e.mem.f32(direction.addr()))
    });
    let mut minimum = fld(e, TURN_THRESHOLD);
    if exact {
        minimum = fld(e, TURN_THRESHOLD_EXACT);
    } else if running_only {
        let mover = mover_of(e, this);
        if engine_core::typed_call!(
            super::FAMILY,
            0x009d_d130,
            super::actor_mover::preferred_high_mode(e, crate::word_as(mover))
        ) & 0x200
            != 0
        {
            minimum = fld(e, TURN_THRESHOLD_RUNNING);
        }
    }
    if minimum >= turn_abs || minimum.is_nan() || turn_abs.is_nan() {
        return false;
    }
    e.set(this, H::bRotateCCW, side as f64 > double(e, ZERO_DOUBLE));
    e.set(this, H::bRotateMode, true);
    e.set(this, H::fRotateGoal, x87_quiet(heading));
    let goal = this.addr() + H::fRotateGoal.off;
    wrap_pi(e, Ptr::new(goal));
    let actor = e.get(this, H::pActor);
    if !(engine_core::typed_call!(
        super::FAMILY,
        0x0087_eeb0,
        super::movement::turret_behavior(e, crate::word_as(actor))
    ) != 0)
    {
        let time = setting_float(e, SETTING_MIN_ROTATE_TIME);
        e.set(this, H::fMinRotateTime, time);
    }
    let mover = mover_of(e, this);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(mover))
    );
    true
}

// Typed from 009e77d0
pub fn set_initial_tether(e: &mut Engine, this: Ptr<H>, start_distance: f32) {
    let path = path_of(e, this);
    let length = crate::native::to_float(engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_78d0, crate::pathing::solution::current_path_length(e, crate::word_as(path)); registers path).f64());
    e.set(this, H::fPathLength, length);
    let length = fld(e, this.addr() + H::fPathLength.off);
    let path = path_of(e, this);
    let index = this.addr() + H::iCurrentNodeIndex.off;
    let spline = typed_call!(
        crate::pathing::FAMILY,
        0x006e_8680,
        crate::pathing::solution::segment_at_fraction(
            e,
            Ptr::new(path),
            x87_quiet(start_distance),
            length,
            Ptr::new(index)
        )
    );
    e.set(this, H::fCurrentSplineT, spline);
    let tether = this.addr() + H::TetherTargetPoint.off;
    let last_tether = this.addr() + H::LastTetherPoint.off;
    let actor = e.get(this, H::pActor);
    if !e.get(this, H::bWaitingForUpdate) {
        let spline = fld(e, this.addr() + H::fCurrentSplineT.off);
        let path = path_of(e, this);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_7a10,
            crate::pathing::solution::point_at(
                e,
                crate::word_as(path),
                crate::word_as(spline),
                crate::word_as(tether)
            )
        );
        copy_point(e, last_tether, tether);
        if start_distance as f64 > double(e, ZERO_DOUBLE) {
            e.with_stack(0x34, |e, block| {
                let location = block;
                let point = block.byte_add(0x28);
                engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_ce10, crate::pathing::location::new_at_reference(e, crate::word_as(location), crate::word_as(tether), crate::word_as(actor)));
                copy_point(e, point.addr(), tether);
                engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_9830, crate::pathing::pathfind_solvers_c::nav_mesh_z_for_location(e, crate::word_as(location), crate::word_as(point.addr() + 8)));
                let heading = crate::native::to_float(actor_heading(e, this));
                let worldspace = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5d70, crate::cell_refs::reference_streams::tes_object_refr_get_world_space(e, crate::word_as(actor)))).u32();
                let cell = engine_core::typed_call!(crate::ai_queries::FAMILY, 0x008d_6f30, crate::ai_queries::queries::word_at_40(e, crate::word_as(actor)));
                engine_core::typed_call!(super::FAMILY, 0x008a_d1c0, super::actor_life_state::move_group(e, crate::word_as(actor), crate::word_as(point), crate::word_as(x87_quiet(heading)), crate::word_as(cell), crate::word_as(worldspace), true, true); words actor, point, x87_quiet(heading), cell, worldspace, 1u32, 1u32);
                engine_core::typed_call!(crate::forms::FAMILY, 0x004f_f7e0, crate::forms::fields::write_save_game_vtable(e, crate::word_as(location)));
            });
        }
        typed_call!(
            crate::ai::FAMILY,
            0x009e_3c00,
            crate::ai::detailed_paths::update_tether_position(e, this, 0.0)
        );
        return;
    }
    e.set(this, H::bWaitingForUpdate, false);
    if e.get(this, H::fPathLength) as f64 == double(e, ZERO_DOUBLE) {
        let path = path_of(e, this);
        let count = engine_core::typed_call!(
            super::FAMILY,
            0x008b_6800,
            super::actor_steps::count_at_20(e, crate::word_as(path))
        );
        e.set(this, H::iCurrentNodeIndex, count.wrapping_sub(1));
        let last = e.get(this, H::iCurrentNodeIndex);
        e.set(this, H::fCurrentSplineT, last as f32);
        tether_to_path_end(e, this);
        let location = actor_location(e, this);
        copy_point(e, last_tether, location);
        e.set(this, H::bWaitingForUpdate, false);
        return;
    }
    e.with_stack(0x60, |e, block| {
        let along = block;
        let here = block.byte_add(0x0c);
        let to_tether = block.byte_add(0x18);
        let candidate = block.byte_add(0x24);
        let point = block.byte_add(0x30);
        let difference = block.byte_add(0x3c);
        let node = block.byte_add(0x48);
        engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(tether), crate::word_as(along), crate::word_as(last_tether)));
        e.mem.set_f32(along.addr() + 8, 0.0);
        let location = actor_location(e, this);
        copy_point(e, here.addr(), location);
        engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(tether), crate::word_as(to_tether), crate::word_as(here)));
        let side = crate::native::to_float(typed_call!(
            leaf::FAMILY,
            0x004b_6190,
            leaf::point3_dot(e, to_tether, along)
        )
        .into_ret()
        .f64());
        let behind = (side as f64) < double(e, ZERO_DOUBLE);
        let length = e.get(this, H::fPathLength);
        let step = (x87_step(double(e, FIVE)) / length as f64).single();
        let spacing = (x87_step(step as f64) * double(e, FOUR)).single();
        let mut best_distance = fld(e, FLOAT_MAX);
        let mut best_parameter = 0.0f32;
        let mut best_index = 0u32;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, candidate));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
        let mut found = false;
        for k in 0..4i32 {
            let distance =
                ((x87_step(start_distance as f64) + step as f64) + x87_step(k as f64) * spacing as f64).single();
            let length = fld(e, this.addr() + H::fPathLength.off);
            let path = path_of(e, this);
            let parameter = typed_call!(
                crate::pathing::FAMILY,
                0x006e_8680,
                crate::pathing::solution::segment_at_fraction(
                    e,
                    Ptr::new(path),
                    x87_quiet(distance),
                    length,
                    node
                )
            );
            let path = path_of(e, this);
            engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_7a10, crate::pathing::solution::point_at(e, crate::word_as(path), crate::word_as(x87_quiet(parameter)), crate::word_as(point)));
            let result = engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(point), crate::word_as(difference), crate::word_as(here))).addr();
            copy_point(e, candidate.addr(), result);
            e.mem.set_f32(candidate.addr() + 8, 0.0);
            let dot = crate::native::to_float(typed_call!(
                leaf::FAMILY,
                0x004b_6190,
                leaf::point3_dot(e, candidate, along)
            )
            .into_ret()
            .f64());
            let distance_squared = crate::native::to_float(engine_core::typed_call!(crate::pathing::FAMILY, 0x0059_5c80, crate::pathing::point::length_xy_squared(e, crate::word_as(candidate)); registers candidate).f64());
            let crossing = if behind {
                dot as f64 > double(e, ZERO_DOUBLE)
            } else {
                (dot as f64) < double(e, ZERO_DOUBLE)
            };
            let node_index = e.mem.u32(node.addr());
            if crossing && !found {
                found = true;
                best_index = node_index;
                best_parameter = x87_quiet(parameter);
                best_distance = x87_quiet(distance_squared);
            } else if best_distance > distance_squared {
                best_index = node_index;
                best_parameter = x87_quiet(parameter);
                best_distance = x87_quiet(distance_squared);
            }
        }
        let path = path_of(e, this);
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_7a10, crate::pathing::solution::point_at(e, crate::word_as(path), crate::word_as(x87_quiet(best_parameter)), crate::word_as(tether)));
        e.set(this, H::iCurrentNodeIndex, best_index);
        e.set(this, H::fCurrentSplineT, x87_quiet(best_parameter));
        copy_point(e, last_tether, here.addr());
    });
}

// Typed from 009e7d70
pub fn update_rotation(e: &mut Engine, this: Ptr<H>, seconds: f32) -> f32 {
    let actor = e.get(this, H::pActor);
    let mover = mover_of(e, this);
    e.with_stack(8, |e, block| {
        let heading = block;
        let turn = block.byte_add(4);
        let now = crate::native::to_float(actor_heading(e, this));
        e.mem.set_f32(heading.addr(), now);
        if !engine_core::typed_call!(super::FAMILY, 0x0088_43a0, super::actor_core_packages::can_move(e, crate::word_as(actor))) {
            let mode = engine_core::typed_call!(super::FAMILY, 0x009d_d130, super::actor_mover::preferred_high_mode(e, crate::word_as(mover)));
            e.set(this, H::MoveMode, mode);
            return fld(e, heading.addr());
        }
        wrap_pi(e, heading);
        let difference =
            crate::native::to_float(e.get(this, H::fRotateGoal) as f64 - e.mem.f32(heading.addr()) as f64);
        e.mem.set_f32(turn.addr(), difference);
        wrap_pi(e, turn);
        let finish = |e: &mut Engine| {
            let goal = fld(e, this.addr() + H::fRotateGoal.off);
            e.mem.set_f32(heading.addr(), goal);
            if e.get(this, H::fMinRotateTime) as f64 <= double(e, ZERO_DOUBLE) {
                e.set(this, H::bRotateMode, false);
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x0048_3710, crate::dispatch::refs::nothing_1(e, crate::word_as(mover)));
            }
        };
        let turn_value = fld(e, turn.addr());
        if engine_core::typed_call!(crate::pathing::FAMILY, 0x0040_8840, crate::pathing::point::abs(e, crate::word_as(turn_value)); registers turn_value).f64() > double(e, DEGREES_TO_RADIANS) {
            let rate = e.vcall(actor.addr(), ACTOR_SLOT_TURN_SPEED, &[]).f64();
            let step = (x87_step(rate) * double(e, DEGREES_TO_RADIANS) * seconds as f64).single();
            let flagged = e.vcall(actor.addr(), ACTOR_SLOT_21C, &[]).bool();
            let byte = (engine_core::typed_call!(crate::ai_queries::FAMILY, 0x0049_3bb0, crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))) != 0);
            let factor = match (flagged, byte) {
                (false, true) => setting_float(e, SETTING_TURN_RATE_A),
                (false, false) => setting_float(e, SETTING_TURN_RATE_B),
                (true, true) => setting_float(e, SETTING_TURN_RATE_C),
                (true, false) => setting_float(e, SETTING_TURN_RATE_D),
            };
            let step = crate::native::to_float(step as f64 * factor as f64);
            let turn_value = fld(e, turn.addr());
            let turn_abs = engine_core::typed_call!(crate::pathing::FAMILY, 0x0040_8840, crate::pathing::point::abs(e, crate::word_as(turn_value)); registers turn_value).f64();
            if step as f64 > turn_abs {
                finish(e);
            } else if e.get(this, H::bRotateCCW) {
                let mode = engine_core::typed_call!(super::FAMILY, 0x009d_d130, super::actor_mover::preferred_high_mode(e, crate::word_as(mover))) | 0x20;
                e.set(this, H::MoveMode, mode);
                let next = crate::native::to_float(e.mem.f32(heading.addr()) as f64 + step as f64);
                e.mem.set_f32(heading.addr(), next);
            } else {
                let mode = engine_core::typed_call!(super::FAMILY, 0x009d_d130, super::actor_mover::preferred_high_mode(e, crate::word_as(mover))) | 0x10;
                e.set(this, H::MoveMode, mode);
                let next = crate::native::to_float(e.mem.f32(heading.addr()) as f64 - step as f64);
                e.mem.set_f32(heading.addr(), next);
            }
        } else {
            finish(e);
        }
        let left = crate::native::to_float(e.get(this, H::fMinRotateTime) as f64 - seconds as f64);
        e.set(this, H::fMinRotateTime, left);
        fld(e, heading.addr())
    })
}

// Typed from 009e8690
pub fn handle_deleted_reference(e: &mut Engine, this: Ptr<H>, reference: Ptr) {
    if reference.addr() == e.get(this, H::pCurrentDoor).addr() {
        e.set(this, H::eDoorState, 0);
        e.set(this, H::pCurrentDoor, Ptr::NULL);
    }
    if !e.vcall(reference.addr(), REFERENCE_SLOT_100, &[]).bool() {
        return;
    }
    let mut index = 0u32;
    while index < e.global::<u32>(CANDIDATES_SIZE) {
        let slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, CANDIDATES, index)
        );
        if e.mem.u32(slot) == reference.addr() {
            engine_core::typed_call!(
                super::FAMILY,
                0x009e_98d0,
                super::components::detailedactorpathhandler_get_m_us_size(
                    e,
                    crate::word_as(Ptr::<()>::new(CANDIDATES)),
                    crate::word_as(index)
                )
            );
            engine_core::typed_call!(crate::forms::FAMILY, 0x0060_0bc0, crate::forms::unplaced_a_006::idle_array_compact(e, crate::word_as(CANDIDATES)); registers CANDIDATES);
            let size = e.global::<u32>(CANDIDATES_SIZE);
            e.set_global(CANDIDATES_SIZE, size.wrapping_sub(1));
        }
        index += 1;
    }
    let list = this.addr() + H::ActorAvoidList.off;
    let listed = e.with_stack(4, |e, item| {
        e.mem.set_u32(item.addr(), reference.addr());
        typed_call!(
            crate::forms::FAMILY,
            0x005f_65d0,
            crate::forms::record_values::list_contains(e, Ptr::new(list), item)
        )
    });
    if !listed {
        return;
    }
    e.with_stack(4, |e, item| {
        e.mem.set_u32(item.addr(), reference.addr());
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
    if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
        typed_call!(
            crate::ai::FAMILY,
            0x009e_68c0,
            crate::ai::detailed_paths::end_avoidance(e, this)
        );
    }
}

// Typed from 009e8b50
pub fn print_current_status(e: &mut Engine, this: Ptr<H>, printer: Ptr, first: u32, second: u32) {
    const POSITION_FORMAT: u32 = 0x0109_2604;
    const STATE_TITLE: u32 = 0x0109_25f4;
    const STATE_INITIALIZING: u32 = 0x0109_25e4;
    const STATE_ROTATING_TEXT: u32 = 0x0109_25d8;
    const STATE_STATIC_AVOIDANCE: u32 = 0x0109_25c4;
    const STATE_MOVING_TEXT: u32 = 0x0109_25bc;
    const STATE_MOVING_WHILE_WAITING: u32 = 0x0109_25a4;
    const STATE_WAITING_FOR_PATH: u32 = 0x0109_2588;
    const STATE_GOAL_REACHED: u32 = 0x0109_2578;
    const STATE_ROTATING_WITHOUT_PATH: u32 = 0x0109_2560;
    const INVALID: u32 = 0x0104_8858;
    const AVOID_TITLE: u32 = 0x0109_254c;
    const AVOID_OK: u32 = 0x0103_934c;
    const AVOID_DETECT_FORMAT: u32 = 0x0109_2540;
    const AVOID_WAITING: u32 = 0x0107_1db4;
    const AVOID_REPATHING: u32 = 0x0109_2528;
    const AVOID_REPATH_IGNORE: u32 = 0x0109_2518;
    const AVOID_FAILED: u32 = 0x0109_2510;
    const SIZE: u32 = 0x104;

    let location = actor_location(e, this);
    let [x, y, z] = [0, 4, 8].map(|i| x87_quiet(e.mem.f32(location + i)) as f64);
    e.vcall(
        printer.addr(),
        PRINTER_SLOT_PRINT,
        &args![first, second, POSITION_FORMAT, x, y, z],
    );
    e.with_stack(0x210, |e, block| {
        let text = block;
        let detect = block.byte_add(0x108);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(text),
                crate::word_as(SIZE),
                crate::word_as(STATE_TITLE)
            )
        );
        let state = match e.get(this, H::eState) {
            1 => STATE_INITIALIZING,
            2 if e.get(this, H::bRotateMode) => STATE_ROTATING_TEXT,
            2 if e.get(this, H::bMovementBlocked) => STATE_STATIC_AVOIDANCE,
            2 => STATE_MOVING_TEXT,
            3 => STATE_MOVING_WHILE_WAITING,
            4 => STATE_WAITING_FOR_PATH,
            5 => STATE_GOAL_REACHED,
            6 | 7 => STATE_ROTATING_WITHOUT_PATH,
            _ => INVALID,
        };
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(
                e,
                crate::word_as(text),
                crate::word_as(SIZE),
                crate::word_as(state)
            )
        );
        e.vcall(
            printer.addr(),
            PRINTER_SLOT_PRINT,
            &args![first, second, text],
        );
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(text),
                crate::word_as(SIZE),
                crate::word_as(AVOID_TITLE)
            )
        );
        let avoid_state = e.get(this, H::eAvoidState);
        let name = match avoid_state {
            1 => AVOID_OK,
            2 => AVOID_WAITING,
            3 => AVOID_REPATHING,
            4 => AVOID_REPATH_IGNORE,
            5 => AVOID_FAILED,
            _ => INVALID,
        };
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(
                e,
                crate::word_as(text),
                crate::word_as(SIZE),
                crate::word_as(name)
            )
        );
        if avoid_state == 1 || avoid_state == 4 {
            let detection = e.get(this, H::fAvoidanceDetectionValue);
            if detection as f64 > double(e, ZERO_DOUBLE) {
                let value = x87_quiet(detection) as f64;
                e.call(
                    STRING_FORMAT,
                    &args![detect, SIZE, AVOID_DETECT_FORMAT, value],
                );
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d50,
                    crate::crt::game_wrappers::strcat_s(
                        e,
                        crate::word_as(text),
                        crate::word_as(SIZE),
                        crate::word_as(detect)
                    )
                );
            }
        }
        e.vcall(
            printer.addr(),
            PRINTER_SLOT_PRINT,
            &args![first, second, text],
        );
    });
}

// Typed from 009e8f80
pub fn save_game(e: &mut Engine, this: Ptr<H>, buffer: Ptr) {
    for (offset, size) in SAVED_FIELDS {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(this.addr() + offset),
                crate::word_as(size),
                0u32
            )
        );
    }
    let door = e.get(this, H::pCurrentDoor);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(door), 0u32)
    );
    let mut count = 0u32;
    let start = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5f20,
        crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
    );
    let mut node = this.addr() + H::ActorAvoidList.off;
    while node != 0 {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let actor = e.mem.u32(item);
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
            count += 1;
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
            crate::word_as(start)
        )
    );
}

// Typed from 009e9390
pub fn load_game(e: &mut Engine, this: Ptr<H>, buffer: Ptr) {
    let load = |e: &mut Engine, fields: &[(u32, u32)]| {
        for (offset, size) in fields {
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_4980,
                crate::save::load_game_buffer::load_raw(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(this.addr() + offset),
                    crate::word_as(*size)
                )
            );
        }
    };
    let version = |e: &mut Engine| e.vcall(buffer.addr(), LOAD_SLOT_VERSION, &[]).u8();
    load(e, &SAVED_FIELDS[..25]);
    if version(e) >= 4 {
        load(e, &SAVED_FIELDS[25..27]);
    }
    load(e, &SAVED_FIELDS[27..38]);
    if version(e) >= 12 {
        load(e, &SAVED_FIELDS[38..41]);
    }
    if version(e) >= 18 {
        load(e, &SAVED_FIELDS[41..]);
    }
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + H::pCurrentDoor.off)
        )
    );
    let count = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4a60,
        crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
    );
    let list = this.addr() + H::ActorAvoidList.off;
    for _ in 0..count {
        e.with_stack(4, |e, id| {
            e.mem.set_u32(id.addr(), 0);
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_48e0,
                crate::save::load_game_buffer::load_form_id_into(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(id)
                )
            );
            crate::forms::unplaced_a_005::prepend(e, list, id);
        });
    }
}

// Typed from 009e9760
pub fn init_load_game(e: &mut Engine, this: Ptr<H>, _unused_1: u32) {
    let door = e.get(this, H::pCurrentDoor).addr();
    let door = resolve_form(e, door, TYPE_TES_OBJECT_REFR);
    e.set(this, H::pCurrentDoor, Ptr::new(door));
    let mut node = this.addr() + H::ActorAvoidList.off;
    let mut previous = 0u32;
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let id = e.mem.u32(item);
        let remove = if id == 0 {
            true
        } else {
            let actor = resolve_form(e, id, TYPE_ACTOR);
            if actor == 0 {
                true
            } else {
                e.with_stack(4, |e, value| {
                    e.mem.set_u32(value.addr(), actor);
                    engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x0072_6c60,
                        crate::interface::small_units::fn_00726c60(
                            e,
                            crate::word_as(node),
                            crate::word_as(value)
                        )
                    );
                });
                false
            }
        };
        if !remove {
            previous = node;
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        } else if previous != 0 {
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
    }
    let door = e.get(this, H::pCurrentDoor);
    if !door.is_null() {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_4db0, crate::cell_refs::refr_lifecycle::set_targeted(e, crate::word_as(door), 1u8); words door, 1u32);
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x009d_ff40,
            detailed_actor_path_handler(Ptr<H>, Ptr, Ptr) -> Ptr<H>
        ),
        entry!(
            0x009e_0190,
            construct_with_path(Ptr<H>, Ptr, Ptr, Ptr, Ptr) -> Ptr<H>
        ),
        entry!(0x009e_03e0, destroy_body(Ptr<H>)),
        entry!(0x009e_0470, init(Ptr<H>, f32, f32) -> u32),
        entry!(0x009e_0930, init_rotation_only(Ptr<H>, f32, bool) -> bool),
        entry!(0x009e_0a00, update(Ptr<H>, f32) -> u32),
        entry!(0x009e_16e0, no_path_update(Ptr<H>, f32) -> u32),
        entry!(0x009e_1d50, update_while_player_waits(Ptr<H>, u32) -> u32),
        entry!(0x009e_20c0, handle_door_opening(Ptr<H>) -> u32),
        entry!(0x009e_22d0, is_door_in_path(Ptr<H>, u32) -> bool),
        entry!(0x009e_27e0, read_tether_distances(Ptr<H>) -> bool),
        entry!(0x009e_2830, get_distance_traveled(Ptr<H>) -> f32),
        entry!(0x009e_2860, get_distance_remaining(Ptr<H>) -> f32),
        entry!(0x009e_28a0, get_percent_traveled(Ptr<H>) -> f32),
        entry!(
            0x009e_2900,
            compute_approximate_location(Ptr<H>, Ptr, f32) -> Ptr
        ),
        entry!(0x009e_2a80, is_waiting_for_avoidance(Ptr<H>) -> bool),
        entry!(0x009e_2aa0, blend_run_direction(Ptr<H>, f32) -> bool),
        entry!(
            0x009e_3110,
            compute_path_passes_through_players_area(Ptr<H>) -> bool
        ),
        entry!(0x009e_32f0, get_move_delta(Ptr<H>, Ptr) -> bool),
        entry!(0x009e_3360, force_move_mode(Ptr<H>, u32)),
        entry!(0x009e_3380, handle_previous_path_transition(Ptr<H>, Ptr<H>)),
        entry!(0x009e_3520, forward_move_delta(Ptr<H>, f32)),
        entry!(0x009e_3560, move_toward_tether(Ptr<H>, u32)),
        entry!(0x009e_3990, get_next_tether_point(Ptr<H>, Ptr) -> bool),
        entry!(0x009e_39c0, clear_movement(Ptr<H>)),
        entry!(0x009e_3a70, get_next_node_location(Ptr<H>, Ptr) -> Ptr),
        entry!(0x009e_3b60, get_node_location(Ptr<H>, u32, Ptr) -> bool),
        entry!(0x009e_3be0, is_movement_blocked(Ptr<H>) -> u8),
        entry!(0x009e_3c00, update_tether_position(Ptr<H>, f32)),
        entry!(0x009e_3d50, advance_tether(Ptr<H>, u32)),
        entry!(0x009e_4450, compute_heading_and_looking(Ptr<H>, Ptr, Ptr)),
        entry!(0x009e_4800, turn_toward_heading(Ptr<H>, f32, Ptr) -> f32),
        entry!(0x009e_4c60, update_looking(Ptr<H>, f32, f32)),
        entry!(0x009e_4cf0, check_blocked(Ptr<H>, f32) -> bool),
        entry!(0x009e_5480, clear_blocked(Ptr<H>)),
        entry!(
            0x009e_5690,
            find_blocking_actors(Ptr, Ptr, u32, Ptr, Ptr<H>, Ptr)
        ),
        entry!(0x009e_5ae0, needs_avoidance(Ptr<H>, f32) -> u32),
        entry!(0x009e_68c0, end_avoidance(Ptr<H>)),
        entry!(
            0x009e_6900,
            actor_in_the_way(Ptr, Ptr<H>, Ptr, Ptr, Ptr, f32, f32, Ptr, bool) -> bool
        ),
        entry!(0x009e_6ba0, set_wait_for_updated_path(Ptr<H>, Ptr)),
        entry!(0x009e_71b0, avoid_initial_nodes(Ptr, Ptr, Ptr<H>)),
        entry!(0x009e_7550, check_for_end_rotate(Ptr<H>) -> u8),
        entry!(
            0x009e_7610,
            init_rotation_mode(Ptr<H>, f32, bool, bool) -> bool
        ),
        entry!(0x009e_77d0, set_initial_tether(Ptr<H>, f32)),
        entry!(0x009e_7d70, update_rotation(Ptr<H>, f32) -> f32),
        entry!(0x009e_8690, handle_deleted_reference(Ptr<H>, Ptr)),
        entry!(0x009e_8b50, print_current_status(Ptr<H>, Ptr, u32, u32)),
        entry!(0x009e_8f80, save_game(Ptr<H>, Ptr)),
        entry!(0x009e_9390, load_game(Ptr<H>, Ptr)),
        entry!(0x009e_9760, init_load_game(Ptr<H>, u32)),
    ]
}
