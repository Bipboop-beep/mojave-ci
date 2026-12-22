//! Combat decisions and saved state, actor modifiers and package updates.
use super::actor_package::field;
use super::combat_behavior::component_game_time_bits as game_time_bits;
use super::combat_coordination::{
    constant_bits, location_target, logged_form, member, new_location_target,
    setting_bits as state_setting_bits, state_attacker, state_controller, target,
    CombatLocationTarget, CombatState,
};
use super::components::component_setting_value_address as setting_value_address;
use crate::ai::combat_behavior::component_setting_bits as setting_bits;
use crate::ai::process_actions::component_save_bytes as save_bytes;
use engine_core::prelude::*;
use engine_core::types::{BSSimpleArray, NiPoint3};
use engine_core::x87::x87_step;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet, x87_quiet_bits, x87_store32, x87_sub,
};
layout! {
pub struct CombatTimer: 0x8 {

        0x00 fStartTime: f32,

        0x04 fDelay: f32,
    }
}
layout! {
pub struct ModifierList: 0x10 {

        0x08 bZeroValuesAllowed: u8,

        0x0C pFastModifiers: u32,
    }
}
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



    pub struct CombatCoverSearchInfo: 0x3c {

        0x00 TargetLocation: Inline<NiPoint3>,

        0x0c Center: Inline<NiPoint3>,

        0x18 fRadius: f32,

        0x1c fTimeStamp: u32,


        0x20 CoverLocations: Inline<BSSimpleArray>,

        0x30 iPreviousCoverLocationKey: u32,

        0x34 ePreviousCoverState: u32,

        0x38 bUsedLastSeenLocation: u8,
    }



    pub struct CombatLocation: 0x20 {

        0x00 WorldLoc: u32,

        0x10 pRef: u32,

        0x14 iLocation: i32,

        0x18 fRadius: f32,

        0x1c iFlags: u32,
    }


}
struct CandidateCheck {
    request: u32,
    start: u32,
    goal: u32,
    pathing: u32,
    cover: u32,
    radius: u32,
    goal_budget: u32,
    total_budget: u32,
    path_ok: u8,
    preferred: u8,
}
const ACTOR: u32 = 0xb0;
const ACTOR_HEAD_TRACK: u32 = 0xbc;

const BGS_EXPLOSION_TYPE: u32 = 0x0118_620c;
const BLOCK_HEADER: u32 = 0x424c_4f4b;
const BOOL_SETTING_VALUE: u32 = 0x0040_8d60;
const COMBAT_CONTROLLER_VTABLE: u32 = 0x0108_ce74;
const COMBAT_DIALOGUE_MANAGER: u32 = 0x011f_1708;
const COMBAT_MANAGER: u32 = 0x011f_1958;
const COMBAT_PLANNER_STACK_SIZE: u32 = 0x21dc;
const CONTINUE_MOVING: u32 = 0xbe;
const CONTROLLER_COUNT: u32 = 0x011f_1590;
const CONVERSATION: u32 = 0xa4;
const CONVERSATION_TIMER: u32 = 0x88;
const COVERED_MOVE_FRAME: u32 = 0x1a0;
const COVER_MIN_DISTANCE_SQUARED_DOUBLE: u32 = 0x0106_cd60;
const COVER_SEARCH_FRAME_D480: u32 = 0x300;
const COVER_SEARCH_OBJECT: u32 = 0x011f_1a63;
const CREATED_PACK: u32 = 0xbd;
const CURRENT_ITEM: u32 = 0xa8;
const CURRENT_RESPONSE: u32 = 0xac;
const DEFAULT_HEIGHT: u32 = 0x0101_e704;
const DEFAULT_PACKAGE_DISTANCE: u32 = 0x0101_8f5c;
const DEFAULT_SNEAK_HEIGHT: u32 = 0x0101_e6ec;
const DIALOGUE_SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const DIALOGUE_SOURCE_FILE: u32 = 0x0109_3108;
const DIALOGUE_TYPE_ACTOR: u32 = 0x0118_46d4;
const DIALOGUE_TYPE_TES_FORM: u32 = 0x0118_3028;
const DO_NOT_CONTROL_TARGET_MOVEMENT: u32 = 0xc1;
const ELEMENT_TARGET: u32 = 0x0090_52c0;
const EMOTION: u32 = 0xc4;
const EMOTION_VALUE: u32 = 0xc8;
const EVENT_CENTER: u32 = 0x94;
const EVENT_RADIUS: u32 = 0x8c;
const FAST_SLOT_COUNT: u32 = 0x011e_0750;
const FAST_SLOT_INDEX: u32 = 0x011e_0618;
const FLAG_COMPLETED: u32 = 0x90;
const GAME_TIMER: u32 = 0x011f_6394;
const GENERIC_SECOND_LOCATION: u32 = 0x9c;
const GROUP_CHOOSE_TARGET: u32 = 0x0098_6c60;
const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
const ITEM_BY_INDEX: u32 = 0x0083_bac0;
const LAST_PATH_REQUEST_TIME: u32 = 0x80;
const LIMIT_OBJECT: u32 = 0x011c_e3cc;
const LISTEN_TIMER: u32 = 0x90;
const LOCATION_TARGET_DISTANCE_SETTING: u32 = 0x011c_f0d8;
const LOOK_AHEAD_SETTING: u32 = 0x011c_e3fc;
const FLOAT_MAX: u32 = 0x0040_4010;
const MAX_FLOAT: u32 = 0x0108_df70;
const MINUS_ONE: u32 = 0x0101_2054;
const FLOAT_MIN: u32 = 0x0040_ebd0;
const MODIFIERS_SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const MODIFIERS_ZERO_DOUBLE: u32 = 0x0101_2060;
const NINE_TENTHS_DOUBLE: u32 = 0x0106_b9e8;
const COMBAT_UPDATE_GUARD: u32 = 0x011f_15cc;
const COMBAT_MANAGER_POINTER: u32 = 0x011d_df38;
const ONE_TENTH: u32 = 0x0101_ffa0;
const PLAN_TIMER_DELAY: u32 = 0x0101_e2bc;
const PLAYER_POINTER: u32 = 0x011d_ea3c;
const POINTS_FRAME: u32 = 0x30;
const PRINT: u32 = 0x005b_5e40;
const RADIUS_OF: u32 = 0x0040_19d0;
const REACHED_AMBUSH_LOCATION: u32 = 0xc2;
const RESPONSE_BY_INDEX: u32 = 0x0083_c970;
const SAVED_FIELDS: [(u32, u32); 9] = [
    (0xc7, 1),
    (0xc8, 4),
    (0xd8, 4),
    (0xdc, 4),
    (0xe4, 1),
    (0x125, 1),
    (0x126, 1),
    (0x144, 4),
    (0x148, 4),
];
const SAVE_LOGGING_SETTING: u32 = 0x011d_e4e8;
const SPECTATOR_CONVERSATION_DELAY: u32 = 0x011c_cff0;
const SPECTATOR_THREAT_REFRESH: u32 = 0x011c_d264;
const SPECTATOR_CONVERSATION_CHANCE: u32 = 0x011c_dc04;
const COMBAT_STRENGTH_RATIO_LIMIT: u32 = 0x011c_e04c;
const GROUP_SEARCH_RADIUS: u32 = 0x011c_e454;
const RECENT_TARGET_TIME: u32 = 0x011c_e528;
const SEARCH_STRENGTH_FACTOR: u32 = 0x011c_e72c;
const EXPLOSION_MIN_RADIUS: u32 = 0x011c_ea74;
const COMBAT_SEARCH_DELAY: u32 = 0x011c_eec0;
const EXPLOSION_MIN_DAMAGE: u32 = 0x011c_f3f0;
const GROUP_RECHECK_DELAY: u32 = 0x011c_fc14;
const NEARBY_SEARCH_RADIUS: u32 = 0x011c_fe5c;
const SLOT_ACTOR_0X218: u32 = 0x218;
const SLOT_ACTOR_0X22C: u32 = 0x22c;
const SLOT_ACTOR_0X230: u32 = 0x230;
const SLOT_ACTOR_0X234: u32 = 0x234;
const SLOT_ACTOR_TARGET: u32 = 0x42c;
const SLOT_PROCESS_0X2A4: u32 = 0x2a4;
const SLOT_PROCESS_0X30C: u32 = 0x30c;
const SLOT_PROCESS_0X310: u32 = 0x310;
const SLOT_PROCESS_0X504: u32 = 0x504;
const SLOT_TARGET_WATCHABLE: u32 = 0x100;
const SOUND_FILE: u32 = 0xcc;
const SOURCE_FILE: u32 = 0x0108_d9f0;
const SPECTATOR_HALF: u32 = 0x0101_6248;
const SPECTATOR_POINT: u32 = 0x011f_426c;
const SPECTATOR_ZERO: u32 = 0x0101_2060;
const STATE_COMBAT_MANAGER: u32 = 0x011f_1958;
const TALKING_ACTIVATOR: u32 = 0xb8;
const TALKING_ACTOR: u32 = 0x94;
const TARGET_ACTOR: u32 = 0xb4;
const TARGET_CONTINUE_MOVING: u32 = 0xbf;
const TARGET_MOVE_TOWARD_STARTER: u32 = 0xc0;
const TES_BOUND_OBJECT_TYPE: u32 = 0x0118_3108;
const TES_FORM_TYPE: u32 = 0x0118_3028;
const TES_OBJECT_WEAP_TYPE: u32 = 0x0118_3998;
const THOUSAND: u32 = 0x0101_7b70;
const THOUSAND_TWENTY_FOUR: u32 = 0x0102_36e0;
const THREAT_HAS_SOURCE: u32 = 0x2c;
const THREAT_HAS_TARGET: u32 = 0x2d;
const THREAT_INFO_LIST: u32 = 0xa0;
const THREAT_LAST_PERCEIVED_TIME: u32 = 0x0c;
const THREAT_LEVEL: u32 = 0x08;
const THREAT_RADIUS: u32 = 0x10;
const THREAT_SOURCE: u32 = 0x00;
const THREAT_SOURCE_POSITION: u32 = 0x14;
const GET_THREAT_SOURCE_POSITION: u32 = 0x009f_7050;
const THREAT_TARGET: u32 = 0x04;
const THREAT_TARGET_POSITION: u32 = 0x20;
const GET_THREAT_TARGET_POSITION: u32 = 0x009f_7080;
const THREE: u32 = 0x0101_7718;
const TIMER: u32 = 0x84;
const TOPIC: u32 = 0x8c;

const TRAILING_TIMERS: [u32; 11] = [
    0x1cc, 0x1d4, 0x1dc, 0x1e4, 0x1ec, 0x1f4, 0x1fc, 0x20c, 0x204, 0x214, 0x21c,
];
const TWO_DOUBLE: u32 = 0x0101_1590;
const TWO_HUNDRED_FIFTY_SIX: u32 = 0x0103_2adc;
const TWO_THOUSAND_FORTY_EIGHT: u32 = 0x0101_8bfc;
const TYPE_TES_TOPIC: u32 = 0x0118_4720;
const UNSET_MAGNITUDE: u32 = 0x0108_d9b0;
const UPDATE_ENABLED: u32 = 0x011a_4880;
const USE_IDLE_MANAGER: u32 = 0xa0;

const WAITING_FOR_LIP_FILE: u32 = 0x98;
const ZERO: u32 = 0x0101_2060;
const ZERO_DOUBLE: u32 = 0x0101_2060;

pub(crate) fn action_vcall(e: &mut Engine, this: Ptr<CombatController>, slot: u32, words: &[u32]) {
    if !e.get(this, CombatController::pActionProcedure).is_null() {
        let procedure = e.get(this, CombatController::pActionProcedure);
        e.vcall(procedure.addr(), slot, words);
    }
}

fn actor_from_form_id(e: &mut Engine, id: u32) -> u32 {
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
            0x0118_3028u32,
            0x0118_46d4u32,
            0u32
        )
    )
}

fn array_bytes(count: u32) -> u32 {
    count.saturating_mul(4)
}

fn attacker_of(e: &mut Engine, this: Ptr<CombatController>) -> u32 {
    engine_core::typed_call!(
        super::FAMILY,
        0x0097_ae90,
        super::fields::combatactions_read_u32_at_bc(e, crate::word_as(this))
    )
}

fn background(this: Ptr<CombatController>) -> u32 {
    this.addr().wrapping_add(0x8c)
}

fn background_at(e: &mut Engine, this: Ptr<CombatController>, index: u32) -> u32 {
    let slot = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_7ad0,
        crate::pathing::search::element(e, crate::word_as(background(this)), crate::word_as(index))
    );
    e.mem.u32(slot)
}

fn background_count(e: &mut Engine, this: Ptr<CombatController>) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, background(this))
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
            crate::word_as(DIALOGUE_TYPE_TES_FORM),
            crate::word_as(to),
            0u32
        )
    )
}

fn check_cover_candidate(
    e: &mut Engine,
    check: &CandidateCheck,
    frame: Ptr,
    candidate: u32,
) -> bool {
    let local = |k: u32| frame.addr() + COVER_SEARCH_FRAME_D480 - k;
    let verdict = candidate + 0x52;
    let key_slot = local(0x1b4);
    let key = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_4570,
        crate::pathing::cover_request::cover_location_key(e, crate::word_as(candidate))
    );
    e.mem.set_u32(key_slot, key);
    let unreachable = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_4f90,
        crate::pathing::covered_move::unreachable_array_4f90(e, crate::word_as(check.request))
    )
    .addr();
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0071_9b20,
        crate::dispatch::refs::array_find(
            e,
            crate::word_as(unreachable),
            crate::word_as(key_slot),
            0u32,
            0x009a_3830u32
        )
    ) != -1
    {
        e.mem.set_u8(verdict, cover_verdict::UNREACHABLE);
        return false;
    }
    let reservation = local(0x1a0);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006d_3280,
        crate::pathing::pathfind_cover::cover_reservation_info_new(e, crate::word_as(reservation))
    );
    let size = x87_store32(engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0069_ef80,
        crate::pathing::search::request_radius(e, crate::word_as(check.request))
    ));
    let manager: u32 = e.global(STATE_COMBAT_MANAGER);
    let cover_map = engine_core::typed_call!(
        super::FAMILY,
        0x0096_11e0,
        super::actor_frame::word_at_18(e, crate::word_as(manager))
    );
    if !e
        .call(
            0x0098_35d0,
            &args![
                cover_map,
                key,
                candidate,
                0u32,
                size,
                reservation,
                1u32,
                0u32
            ],
        )
        .bool()
    {
        e.mem.set_u8(verdict, cover_verdict::RESERVED);
        return false;
    }
    let point = local(0x1d0);
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_3420, crate::scripts::quest_commands::copy_position_words(e, crate::word_as(candidate), crate::word_as(point)); registers candidate, point);
    let size = x87_store32(engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0069_ef80,
        crate::pathing::search::request_radius(e, crate::word_as(check.request))
    ));
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_93e0,
        super::combat_utilities::sectors::calculate_cover_edge_positions_for_radius(
            e,
            crate::word_as(size),
            crate::word_as(candidate),
            crate::word_as(reservation),
            crate::word_as(point),
            engine_core::Ptr::new(0)
        )
    );
    let location = local(0x20c);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006d_d0d0,
        crate::pathing::location::new_from_location(
            e,
            crate::word_as(location),
            crate::word_as(point),
            crate::word_as(candidate)
        )
    );
    let step = x87_store32(engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_2c20, crate::pathing::pathfind_accessors::min_distance(e, crate::word_as(check.request)); registers check.request).f64());
    if !engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006d_ed70,
        crate::pathing::location::is_valid_location(
            e,
            crate::word_as(location),
            crate::word_as(step)
        )
    ) {
        e.mem.set_u8(verdict, cover_verdict::INVALID);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
        );
        return false;
    }
    let goal_point = {
        let arg0 = check.goal;
        let arg1 = local(0x2c0);
        engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_3420, crate::scripts::quest_commands::copy_position_words(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
    }.u32();
    let to_goal = local(0x1c4);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(point),
            crate::word_as(to_goal),
            crate::word_as(goal_point)
        )
    );
    let squared = engine_core::typed_call!(crate::pathing::FAMILY, 0x004a_7290, crate::pathing::point::length_squared(e, crate::word_as(to_goal)); registers to_goal).f64();
    let budget = check.goal_budget;
    if x87_mul(x87_load32(budget), x87_m32(budget)) < squared {
        e.mem.set_u8(verdict, cover_verdict::TOO_FAR_FROM_GOAL);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
        );
        return false;
    }
    let start_point = {
        let arg0 = check.start;
        let arg1 = local(0x2cc);
        engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_3420, crate::scripts::quest_commands::copy_position_words(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
    }.u32();
    let from_start = local(0x1b0);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(start_point),
            crate::word_as(from_start),
            crate::word_as(point)
        )
    );
    let squared = engine_core::typed_call!(crate::pathing::FAMILY, 0x004a_7290, crate::pathing::point::length_squared(e, crate::word_as(from_start)); registers from_start).f64();
    let r = check.radius;
    if x87_mul(x87_load32(r), x87_m32(r)) > squared {
        e.mem.set_u8(verdict, cover_verdict::TOO_NEAR_START);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
        );
        return false;
    }
    if check.preferred != 0 {
        let offset = local(0x220);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(point),
                crate::word_as(offset),
                crate::word_as(check.cover + 8)
            )
        );
        let squared = engine_core::typed_call!(crate::pathing::FAMILY, 0x004a_7290, crate::pathing::point::length_squared(e, crate::word_as(offset)); registers offset).f64();
        let limit: f64 = e.global(COVER_MIN_DISTANCE_SQUARED_DOUBLE);
        if squared < limit {
            e.mem.set_u8(verdict, cover_verdict::TOO_NEAR_PREFERRED);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004f_f7e0,
                crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
            );
            return false;
        }
    }
    let distance = engine_core::typed_call!(crate::pathing::FAMILY, 0x0045_7990, crate::pathing::point::length(e, crate::word_as(from_start)); registers from_start).f64();
    let speed = engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_2c40, crate::pathing::pathfind_accessors::max_distance(e, crate::word_as(check.request)); registers check.request).f64();
    let travel = x87_store32(x87_div(distance, speed));
    let last = x87_store32(engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_6d90, crate::pathing::pathfind_request_fields::crouch_height(e, crate::word_as(check.request)); registers check.request).f64());
    let stamp = stamp_word(e, 0.0f32.to_bits());
    let (x, y, z) = (e.mem.u32(point), e.mem.u32(point + 4), e.mem.u32(point + 8));
    let manager: u32 = e.global(STATE_COMBAT_MANAGER);
    let threat_map = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(manager))
    );
    let threat = e
        .call(
            0x009a_5670,
            &args![
                threat_map,
                x,
                y,
                z,
                0u32,
                x87_quiet_bits(travel),
                0.0f32.to_bits(),
                stamp,
                last
            ],
        )
        .f64();
    let zero: f64 = e.global(ZERO_DOUBLE);
    if threat > zero {
        e.mem.set_u8(verdict, cover_verdict::THREATENED);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
        );
        return false;
    }
    let points = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_4fb0,
        crate::pathing::covered_move::target_array_4fb0(e, crate::word_as(check.request))
    )
    .addr();
    let exposed = if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, points)) != 0 {
        let points = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_4fb0,
            crate::pathing::covered_move::target_array_4fb0(e, crate::word_as(check.request))
        )
        .addr();
        {
            let parameters = args![location, points];
            e.inline_helper().call(0x0099_cb00, &parameters).bool()
        }
    } else {
        let goal_point = {
            let arg0 = check.goal;
            let arg1 = local(0x2dc);
            engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_3420, crate::scripts::quest_commands::copy_position_words(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
        }.u32();
        {
            let parameters = args![location, goal_point, 0];
            e.inline_helper().call(0x0099_cc60, &parameters).bool()
        }
    };
    if exposed {
        e.mem.set_u8(verdict, cover_verdict::EXPOSED);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
        );
        return false;
    }
    let to_goal_length = local(0x194);
    e.mem.set_u32(to_goal_length, 0);
    let steps = local(0x1e4);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_bbb0,
        crate::pathing::max_cost::scrap_node_array_ctor(e, crate::word_as(steps))
    );
    let goal_ok = engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_5490, crate::pathing::pathfind_paths::fn_006d5490(e, crate::word_as(location), crate::word_as(check.goal), crate::word_as(check.pathing), crate::word_as(to_goal_length), crate::word_as(steps)); registers location, check.goal, check.pathing, to_goal_length, steps)
        .u8();
    let goal_length = e.mem.u32(to_goal_length);
    if (check.path_ok != 0 && goal_ok == 0)
        || x87_load32(check.goal_budget) < x87_load32(goal_length)
    {
        e.mem.set_u8(verdict, cover_verdict::GOAL_PATH);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_bc50,
            crate::pathing::max_cost::scrap_array_dtor(e, crate::word_as(steps))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
        );
        return false;
    }
    let from_start_length = local(0x210);
    e.mem.set_u32(from_start_length, 0);
    let start_ok = engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_5490, crate::pathing::pathfind_paths::fn_006d5490(e, crate::word_as(check.start), crate::word_as(location), crate::word_as(check.pathing), crate::word_as(from_start_length), engine_core::Ptr::new(0)); registers check.start, location, check.pathing, from_start_length, 0u32)
        .u8();
    let sum = x87_add(
        x87_load32(e.mem.u32(to_goal_length)),
        x87_m32(e.mem.u32(from_start_length)),
    );
    if (check.path_ok != 0 && start_ok == 0) || x87_load32(check.total_budget) < sum {
        e.mem.set_u8(verdict, cover_verdict::START_PATH);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_bc50,
            crate::pathing::max_cost::scrap_array_dtor(e, crate::word_as(steps))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
        );
        return false;
    }
    e.mem.set_u8(verdict, cover_verdict::CHOSEN);
    let cover = check.cover;
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_4430,
        crate::pathing::cover_request::cover_location_assign(
            e,
            crate::word_as(cover + 0x14),
            crate::word_as(candidate)
        )
    );
    e.mem.set_u32(cover + 0x68, e.mem.u32(key_slot));
    let reserved = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_4740,
        crate::pathing::cover_request::cover_owner_word(e, crate::word_as(cover + 0x14))
    );
    e.mem.set_u32(cover + 0x6c, reserved);
    let word = e.mem.u32(reservation);
    e.mem.set_u32(cover + 0x70, word);
    let half = e.mem.u16(reservation + 4);
    e.mem.set_u16(cover + 0x74, half);
    let byte = engine_core::typed_call!(
        super::FAMILY,
        0x0099_c1f0,
        super::fields::combatstate_read_u8_at_4c(e, crate::word_as(cover + 0x14))
    );
    e.mem.set_u8(cover + 2, byte);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_07b0, crate::cell_refs::fields::tesland_write_u8(e, crate::word_as(cover), 0u8); words cover, 0u32);
    if check.preferred == 0 {
        if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, steps)) > 1 {
            let next = local(0x22c);
            let step = engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006d_ad90,
                crate::pathing::search::entry_14_of(e, crate::word_as(steps), 1u32)
            );
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006a_6eb0,
                crate::pathing::search::location_center(
                    e,
                    crate::word_as(step),
                    crate::word_as(next)
                )
            );
            if engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006e_4840,
                crate::pathing::cover_request::right_vertex_farther(
                    e,
                    crate::word_as(cover + 0x14),
                    crate::word_as(next)
                )
            ) {
                e.mem.set_u8(cover + 0x75, 1);
            }
        }
    } else {
        let aim = local(0x24c);
        crate::dispatch::copy_words(e, local(0x44), aim, 3);
        let preferred_steps = local(0x240);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_bbb0,
            crate::pathing::max_cost::scrap_node_array_ctor(e, crate::word_as(preferred_steps))
        );
        let preferred_location = local(0x274);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006d_d0d0,
            crate::pathing::location::new_from_location(
                e,
                crate::word_as(preferred_location),
                crate::word_as(local(0x44)),
                crate::word_as(check.start)
            )
        );
        if engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006d_5490,
            crate::pathing::pathfind_paths::fn_006d5490(
                e,
                crate::word_as(location),
                crate::word_as(preferred_location),
                crate::word_as(check.pathing),
                engine_core::Ptr::new(0),
                crate::word_as(preferred_steps)
            )
        ) && typed_call!(
            leaf::FAMILY,
            0x0044_ddc0,
            leaf::word_at_8(e, preferred_steps)
        ) > 1
        {
            let step = engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006d_ad90,
                crate::pathing::search::entry_14_of(e, crate::word_as(preferred_steps), 1u32)
            );
            let source = engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006a_6eb0,
                crate::pathing::search::location_center(
                    e,
                    crate::word_as(step),
                    crate::word_as(local(0x2e8))
                )
            )
            .addr();
            crate::dispatch::copy_words(e, source, aim, 3);
        }
        if engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_4840,
            crate::pathing::cover_request::right_vertex_farther(
                e,
                crate::word_as(cover + 0x14),
                crate::word_as(aim)
            )
        ) {
            e.mem.set_u8(cover + 0x75, 1);
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(preferred_location))
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_bc50,
            crate::pathing::max_cost::scrap_array_dtor(e, crate::word_as(preferred_steps))
        );
    }
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006d_30b0,
        crate::pathing::pathfind_cover::set_cover_location_point(
            e,
            crate::word_as(check.request),
            crate::word_as(point)
        )
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_bc50,
        crate::pathing::max_cost::scrap_array_dtor(e, crate::word_as(steps))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_f7e0,
        crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
    );
    true
}

fn check_load_block(e: &mut Engine, start: u32, length: u16) {
    let manager = save_load_game(e);
    let now = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(manager))
    );
    let manager = save_load_game(e);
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
                DIALOGUE_SOURCE_FILE,
                0x288u32,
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
        let manager = save_load_game(e);
        let version = u32::from(engine_core::typed_call!(
            super::FAMILY,
            0x008d_f040,
            super::fields::highprocess_read_u8_at_80(e, crate::word_as(manager))
        ));
        e.call(
            PRINT,
            &args![format, amount, DIALOGUE_SOURCE_FILE, 0x288u32, version],
        );
    }
}

fn clear_cover_location_at(
    e: &mut Engine,
    this: Ptr<CombatState>,
    field: Field<CombatState, u32>,
    mark_unreachable: u8,
) {
    if e.get(this, field) == 0 {
        return;
    }
    if mark_unreachable != 0 {
        let key = e.mem.u32(e.get(this, field) + 0x68);
        {
            let parameters = args![this, key];
            e.inline_helper().call(0x009a_0d00, &parameters);
        };
    }
    let cover = e.get(this, field);
    if (engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_c960,
        crate::scripts::fields::tesscriptfunctions_read_u8_at_1(e, crate::word_as(cover))
    ) != 0)
    {
        let cover = e.get(this, field);
        engine_core::typed_call!(
            super::FAMILY,
            0x009a_05b0,
            super::components::combat_cover_map_unreserve_cover_location(
                e,
                crate::word_as(this),
                crate::word_as(cover)
            )
        );
    }
    let cover = e.get(this, field);
    if cover != 0 {
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006d_3370,
            crate::pathing::pathfind_cover_objects::combat_cover_location_scalar_deleting_dtor(
                e,
                crate::word_as(cover),
                1u32
            )
        );
    }
    e.set(this, field, 0);
}

fn fast_slot_index(e: &Engine, kind: i8) -> u32 {
    e.mem
        .u32(FAST_SLOT_INDEX.wrapping_add((i32::from(kind) as u32).wrapping_mul(4)))
}

fn fast_slots(e: &Engine, this: Ptr<ModifierList>) -> u32 {
    let collection = e.get(this, ModifierList::pFastModifiers);
    e.mem.u32(collection)
}

fn float_copy(e: &Engine, address: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(address))
}

fn float_pair(e: &mut Engine, function: u32, a: u32, b: u32) -> u32 {
    let first = float_copy(e, a);
    let second = float_copy(e, b);
    let value = e.call(function, &args![first, second]).f64();
    x87_store32(value)
}

fn group_at(e: &mut Engine, this: Ptr, i: u32) -> u32 {
    let slot = typed_call!(leaf::FAMILY, 0x0087_7a30, leaf::array_element(e, this, i));
    e.mem.u32(slot)
}

fn group_bit_shifted(e: &mut Engine, group: u32) -> u64 {
    let n = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, group));
    let low = 1u32.wrapping_shl(n);
    low as i32 as i64 as u64
}

fn group_time_since(e: &mut Engine, group: u32, actor: u32) -> f64 {
    e.with_stack(4, |e, stamp| {
        engine_core::typed_call!(
            super::FAMILY,
            0x0098_9090,
            super::operations::combatgroup_initialize(
                e,
                crate::word_as(group),
                crate::word_as(stamp),
                crate::word_as(actor)
            )
        );
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5e00,
            crate::cell_refs::reference_updates::extradataobjects_query(e, crate::word_as(stamp))
        ))
        .f64()
    })
}

fn in_scope<R>(e: &mut Engine, line: u32, f: impl FnOnce(&mut Engine) -> R) -> R {
    e.with_stack(4, |e, scope| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(scope), 0x2bu32, 1u8, crate::word_as(SOURCE_FILE), crate::word_as(line)); words scope, 0x2bu32, 1u32, SOURCE_FILE, line);
        let r = f(e);
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(scope)));
        r
    })
}

fn load_bytes(e: &mut Engine, buffer: Ptr, address: u32, size: u32) {
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(address),
            crate::word_as(size)
        )
    );
}

fn load_cover_location(
    e: &mut Engine,
    this: Ptr<CombatState>,
    field: Field<CombatState, u32>,
    buffer: u32,
) {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x78u32)
    )
    .addr();
    let cover = if block != 0 {
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006d_3150,
            crate::pathing::pathfind_cover::combat_cover_location_new(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    e.set(this, field, cover);
    let cover = e.get(this, field);
    {
        let parameters = args![Ptr::<()>::new(cover), buffer];
        e.inline_helper().call(0x009a_2ea0, &parameters);
    };
    let cover = e.get(this, field);
    if (engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_c960,
        crate::scripts::fields::tesscriptfunctions_read_u8_at_1(e, crate::word_as(cover))
    ) != 0)
    {
        let cover = e.get(this, field);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0067_fdb0, crate::forms::schedule::set_day_of_week(e, crate::word_as(cover), 0u8); words cover, 0u32);
        let cover = e.get(this, field);
        engine_core::typed_call!(
            super::FAMILY,
            0x009a_0510,
            super::components::combat_cover_map_reserve_cover_location(
                e,
                crate::word_as(this),
                crate::word_as(cover)
            )
        );
    }
}

fn load_form(e: &mut Engine, buffer: u32, target_type: u32) -> u32 {
    let id = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48a0,
        crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer))
    );
    resolve_loaded_form(e, id, target_type)
}

fn load_indexes(e: &mut Engine, this: Ptr, item_slot: u32, response_slot: u32) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4d00,
        crate::forms::tesform::load_game_data_old(
            e,
            crate::word_as(this),
            crate::word_as(item_slot),
            2u32
        )
    );
    let item_index = e.mem.u16(item_slot);
    if item_index as i16 != -1 {
        let conversation = e.mem.u32(field(this, CONVERSATION));
        let item = e
            .call(ITEM_BY_INDEX, &args![conversation, u32::from(item_index)])
            .u32();
        e.mem.set_u32(field(this, CURRENT_ITEM), item);
    } else {
        e.mem.set_u32(field(this, CURRENT_ITEM), 0);
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4d00,
        crate::forms::tesform::load_game_data_old(
            e,
            crate::word_as(this),
            crate::word_as(response_slot),
            2u32
        )
    );
    let response_index = e.mem.u16(response_slot);
    e.mem.set_u32(
        field(this, CURRENT_RESPONSE),
        i32::from(response_index as i16) as u32,
    );
    let item = e.mem.u32(field(this, CURRENT_ITEM));
    if item != 0 && response_index as i16 != -1 {
        let response = e
            .call(RESPONSE_BY_INDEX, &args![item, u32::from(response_index)])
            .u32();
        e.mem.set_u32(field(this, CURRENT_RESPONSE), response);
    } else {
        e.mem.set_u32(field(this, CURRENT_RESPONSE), 0);
    }
}

fn logging(e: &mut Engine) -> bool {
    let value = e
        .call(BOOL_SETTING_VALUE, &args![SAVE_LOGGING_SETTING])
        .u32();
    e.mem.u8(value) != 0
}

pub(crate) fn movement_vcall(
    e: &mut Engine,
    this: Ptr<CombatController>,
    slot: u32,
    words: &[u32],
) {
    if !e.get(this, CombatController::pMovementProcedure).is_null() {
        let procedure = e.get(this, CombatController::pMovementProcedure);
        e.vcall(procedure.addr(), slot, words);
    }
}

pub(crate) fn negative_max_bits(e: &Engine) -> u32 {
    x87_quiet_bits(e.global::<u32>(MAX_FLOAT)) ^ 0x8000_0000
}

fn new_controller(e: &mut Engine, site: u32, actor: Ptr, group: u32, flag: u32) -> u32 {
    let size = if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
        e.site(site, &[]).unwrap_or(0x188)
    } else {
        0x188
    };
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .addr();
    if block == 0 {
        return 0;
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x0097_d3a0,
        combat_controller_combat_controller(
            e,
            crate::word_as(block),
            crate::word_as(actor),
            crate::word_as(group),
            crate::word_as(flag)
        )
    )
    .addr()
}

fn new_modifier(e: &mut Engine, kind: u8, value_bits: u32) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 8u32)
    )
    .addr();
    if block == 0 {
        0
    } else {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0093_75b0,
            crate::ai::process_actions::modifierlist_construct(
                e,
                crate::word_as(block),
                crate::word_as(kind),
                crate::word_as(f32::from_bits(value_bits))
            )
        ; words block, kind, f32::from_bits(value_bits)))
        .u32()
    }
}

fn release_and_delete(e: &mut Engine, procedure: u32) {
    e.vcall(procedure, 0x0c, &[]);
    if procedure != 0 {
        e.vcall(procedure, 0x00, &args![1u32]);
    }
}

fn resolve_loaded_form(e: &mut Engine, word: u32, target_type: u32) -> u32 {
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(word))
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TES_FORM_TYPE),
            crate::word_as(target_type),
            0u32
        )
    )
}

fn save_load_game(e: &Engine) -> u32 {
    e.global::<u32>(DIALOGUE_SAVE_LOAD_GAME)
}

fn saved_count(e: &mut Engine, array: u32) -> u32 {
    if array == 0 {
        0
    } else {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
    }
}

fn search_stamped(e: &mut Engine, stamp: u32) -> bool {
    let value = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_7f50,
        crate::pathing::search::first_float(e, crate::word_as(stamp))
    );
    let unset = f64::from(f32::from_bits(negative_max_bits(e)));
    value != unset
}

fn set_location_target(
    e: &mut Engine,
    this: Ptr<CombatController>,
    process: u32,
    flag: u32,
    first: f32,
    second: f32,
) {
    let attacker = e.get(this, CombatController::pAttacker);
    let reference = e.vcall(process, 0x9c, &args![attacker]).u32();
    let worldspace = if reference != 0 {
        if engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0042_5fd0,
            crate::game_update::frame::cell_is_interior(e, crate::word_as(reference))
        ) {
            reference
        } else {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_ddd0,
                crate::cell_refs::cell_members::world_space(e, crate::word_as(reference))
            )
        }
    } else {
        let attacker = e.get(this, CombatController::pAttacker);
        e.vcall(process, 0xa0, &args![attacker]).u32()
    };
    e.with_stack(0x1c, |e, block| {
        let point_out = block;
        let location = block.byte_add(0x0c);
        let attacker = e.get(this, CombatController::pAttacker);
        let point = e
            .vcall(process, 0x98, &args![point_out, attacker, 1u32])
            .u32();
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_a3c0, crate::cell_refs::reference_updates::bgs_world_location_bgs_world_location(e, crate::word_as(location), crate::word_as(point), crate::word_as(worldspace)));
        let state = e.get(this, CombatController::pCombatState);
        let arg0 = x87_quiet(first);
        let arg1 = x87_quiet(second);
        engine_core::typed_call!(crate::ai::FAMILY, 0x009a_0910, crate::ai::combat_coordination::set_location_target(e, crate::word_as(state), crate::word_as(location), crate::word_as(flag), crate::word_as(arg0), crate::word_as(arg1)); registers state, location, flag, arg0, arg1);
    });
}

fn set_location_target_distances(
    e: &mut Engine,
    this: Ptr<CombatState>,
    minimum: f32,
    maximum: f32,
) {
    let setting = state_setting_bits(e, LOCATION_TARGET_DISTANCE_SETTING);
    let value = engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(x87_quiet_bits(minimum.to_bits())), crate::word_as(setting)); registers x87_quiet_bits(minimum.to_bits()), setting)
        .f64();
    let target = location_target(e, this);
    e.set(
        target,
        CombatLocationTarget::fMinDistance,
        f32::from_bits(x87_store32(value)),
    );
    let setting = state_setting_bits(e, LOCATION_TARGET_DISTANCE_SETTING);
    let value = engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(x87_quiet_bits(maximum.to_bits())), crate::word_as(setting)); registers x87_quiet_bits(maximum.to_bits()), setting)
        .f64();
    let target = location_target(e, this);
    e.set(
        target,
        CombatLocationTarget::fMaxDistance,
        f32::from_bits(x87_store32(value)),
    );
}

fn set_location_target_ref(
    e: &mut Engine,
    this: Ptr<CombatController>,
    reference: u32,
    flag: u32,
    first: f32,
    second: f32,
) {
    let state = e.get(this, CombatController::pCombatState);
    engine_core::typed_call!(super::FAMILY, 0x009a_0790, combat_state_set_location_target_ref(e, crate::word_as(state), crate::word_as(reference), crate::word_as(flag), crate::word_as(x87_quiet(first)), crate::word_as(x87_quiet(second))); words state, reference, flag, x87_quiet(first), x87_quiet(second));
}

fn setting_float(e: &mut Engine, setting: u32) -> f32 {
    let value = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    x87_quiet(e.mem.f32(value))
}

fn source_still_fighting(e: &mut Engine, actor: u32, source: u32) -> bool {
    if source == 0 || e.vcall(source, SLOT_ACTOR_0X218, &args![]).u8() == 0 {
        return true;
    }
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) == 0 {
        return true;
    }
    let found = if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        e.vcall(process, SLOT_PROCESS_0X504, &args![source, 0u32])
            .u32()
    } else {
        0
    };
    found != 0 && (e.mem.u32(found + 8) as i32) > 0
}

fn spectator_threat_at(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_8a80,
        crate::dispatch::forward::spectatorpackage_forward(
            e,
            crate::word_as(Ptr::<()>::new(this.addr() + THREAT_INFO_LIST)),
            crate::word_as(index)
        )
    )
    .addr()
}

fn stamp_is_set(e: &mut Engine, this: Ptr) -> bool {
    let stamp = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_7f50,
        crate::pathing::search::first_float(e, crate::word_as(this.addr().wrapping_add(0x20)))
    );
    let unset = -x87_load32(e.mem.u32(UNSET_MAGNITUDE));
    unset != stamp
}

fn stamp_word(e: &mut Engine, bits: u32) -> u32 {
    e.with_stack(4, |e, stamp| {
        engine_core::typed_call!(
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

fn target_map(e: &mut Engine) -> u32 {
    let manager = e.mem.u32(COMBAT_MANAGER);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0044_1110,
        crate::pathing::location::world_space(e, crate::word_as(manager))
    )
}

fn threat_position(e: &mut Engine, threat: u32, source: bool, scratch: u32) -> u32 {
    let function = if source {
        GET_THREAT_SOURCE_POSITION
    } else {
        GET_THREAT_TARGET_POSITION
    };
    e.call(function, &args![threat, scratch]).u32()
}

fn watchable_target(e: &mut Engine, this: Ptr) -> u32 {
    let first: Ptr = e
        .call(
            0x009f_8aa0,
            &engine_core::args![Ptr::<()>::new(this.addr() + THREAT_INFO_LIST)],
        )
        .ptr();
    let target = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, first));
    if target != 0 && e.vcall(target, SLOT_TARGET_WATCHABLE, &args![]).u8() != 0 {
        target
    } else {
        0
    }
}

fn widen_bounds(e: &mut Engine, threat: u32, source: bool, high: u32, low: u32, scratch: [u32; 6]) {
    for (i, at) in (0u32..).zip(scratch.iter()) {
        let axis = 4 * (i % 3);
        let (function, bound) = if i < 3 {
            (FLOAT_MAX, high)
        } else {
            (FLOAT_MIN, low)
        };
        let point = threat_position(e, threat, source, *at);
        let value = float_pair(e, function, bound + axis, point + axis);
        e.mem.set_u32(bound + axis, value);
    }
}

// Typed from 009370b0
pub fn modifier_list_delete_all_modifiers(e: &mut Engine, this: Ptr<ModifierList>) {
    loop {
        let item_address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, this));
        let item = e.mem.u32(item_address);
        if item == 0 {
            break;
        }
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(item))
        );
        engine_core::typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(this))
        );
    }
    if e.get(this, ModifierList::pFastModifiers) != 0 {
        let collection = e.get(this, ModifierList::pFastModifiers);
        if collection != 0 {
            engine_core::typed_call!(
                super::FAMILY,
                0x0093_7130,
                super::destroy::modifierlist_scalar_deleting_destructor(
                    e,
                    crate::word_as(Ptr::<()>::new(collection)),
                    1u32
                )
            );
        }
        e.set(this, ModifierList::pFastModifiers, 0);
    }
}

// Typed from 00937160
pub fn replace_modifier_source(e: &mut Engine, this: Ptr<ModifierList>, source: Ptr<ModifierList>) {
    engine_core::typed_call!(
        super::FAMILY,
        0x0093_70b0,
        modifier_list_delete_all_modifiers(e, crate::word_as(this))
    );
    if source.addr() == 0 {
        return;
    }
    if e.get(source, ModifierList::pFastModifiers) != 0 {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 4u32)
        )
        .addr();
        let collection = if block != 0 {
            let fast_modifiers = e.get(source, ModifierList::pFastModifiers);
            engine_core::typed_call!(
                super::FAMILY,
                0x0093_7e10,
                copy_modifier_collection(e, crate::word_as(block), crate::word_as(fast_modifiers))
            )
            .addr()
        } else {
            0
        };
        e.set(this, ModifierList::pFastModifiers, collection);
    }
    let mut node = source.addr();
    while node != 0 {
        let item_address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(item_address) == 0 {
            break;
        }
        let item_address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(item_address);
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 8u32)
        )
        .addr();
        let modifier = if block != 0 {
            engine_core::typed_call!(
                super::FAMILY,
                0x0093_6fd0,
                super::lifecycle::copy_construct(e, crate::word_as(block), crate::word_as(item))
            )
        } else {
            0
        };
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0093_7380,
            crate::ai::process_tasks::modifierlist_update_actor_value_info(
                e,
                crate::word_as(this),
                crate::word_as(modifier)
            )
        );
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

// Typed from 00937280
pub fn store_modifier_slot(e: &mut Engine, this: Ptr<ModifierList>, kind: i8, modifier: u32) {
    if modifier == 0 && e.get(this, ModifierList::pFastModifiers) == 0 {
        return;
    }
    if e.get(this, ModifierList::pFastModifiers) != 0 {
        let collection = e.get(this, ModifierList::pFastModifiers);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0093_8060,
            crate::ai::combat_behavior::modifierlist_clear(
                e,
                crate::word_as(collection),
                crate::word_as(i32::from(kind))
            )
        );
    }
    if modifier == 0 {
        return;
    }
    let value = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_9130,
        crate::pathing::search::second_float(e, crate::word_as(modifier))
    );

    let zero = e.mem.f64(MODIFIERS_ZERO_DOUBLE);
    if value == zero && e.get(this, ModifierList::bZeroValuesAllowed) == 0 {
        return;
    }
    if e.get(this, ModifierList::pFastModifiers) == 0 {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 4u32)
        )
        .addr();
        let collection = if block == 0 {
            0
        } else {
            typed_call!(
                crate::ai::FAMILY,
                0x0093_7d70,
                crate::ai::combat_decisions::construct_modifier_collection(e, Ptr::new(block))
            )
            .addr()
        };
        e.set(this, ModifierList::pFastModifiers, collection);
    }
    let slots = fast_slots(e, this);
    let index = fast_slot_index(e, kind);
    e.mem
        .set_u32(slots.wrapping_add(index.wrapping_mul(4)), modifier);
}

// Typed from 009378d0
pub fn modifier_list_save_game(e: &mut Engine, this: Ptr<ModifierList>) {
    e.with_stack(4, |e, count_local| {
        let mut count: u16 = 0;
        let save = e.global::<u32>(MODIFIERS_SAVE_LOAD_GAME);
        let count_slot = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(save))
        );
        e.mem.set_u16(count_local.addr(), count);
        let save = e.global::<u32>(MODIFIERS_SAVE_LOAD_GAME);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_79b0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy(
                e,
                crate::word_as(save),
                crate::word_as(count_local),
                2u32
            )
        );
        let mut node = this.addr();
        while node != 0 {
            let item_address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if e.mem.u32(item_address) == 0 {
                break;
            }
            let item_address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let item = e.mem.u32(item_address);
            if e.inline_helper()
                .call(0x0093_7870, &args![this, item])
                .bool()
            {
                count = count.wrapping_add(1);
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        let slots = if e.get(this, ModifierList::pFastModifiers) != 0 {
            e.mem.u32(FAST_SLOT_COUNT)
        } else {
            0
        };
        let mut index = 0i32;
        while index < slots as i32 {
            let item = e
                .mem
                .u32(fast_slots(e, this).wrapping_add((index as u32).wrapping_mul(4)));
            {
                let parameters = args![this, item];
                e.inline_helper().call(0x0093_7870, &parameters).bool()
            };
            count = count.wrapping_add(1);
            index += 1;
        }
        e.mem.set_u16(count_slot, count);
    });
}

// Typed from 009379c0
pub fn modifier_list_load_game(e: &mut Engine, this: Ptr<ModifierList>) {
    e.with_stack(8, |e, local| {
        let count_at = local.addr();
        let kind_at = local.addr() + 3;
        let value_at = local.addr() + 4;
        let save = e.global::<u32>(MODIFIERS_SAVE_LOAD_GAME);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_79e0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                e,
                crate::word_as(save),
                crate::word_as(count_at),
                2u32
            )
        );
        let mut index = 0u32;
        while index < u32::from(e.mem.u16(count_at)) {
            let save = e.global::<u32>(MODIFIERS_SAVE_LOAD_GAME);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0085_79e0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                    e,
                    crate::word_as(save),
                    crate::word_as(kind_at),
                    1u32
                )
            );
            let save = e.global::<u32>(MODIFIERS_SAVE_LOAD_GAME);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0085_79e0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                    e,
                    crate::word_as(save),
                    crate::word_as(value_at),
                    4u32
                )
            );
            let kind = e.mem.u8(kind_at);
            let value = x87_quiet_bits(e.mem.u32(value_at));
            let modifier = new_modifier(e, kind, value);
            engine_core::typed_call!(
                super::FAMILY,
                0x0093_7380,
                super::process_tasks::modifierlist_update_actor_value_info(
                    e,
                    crate::word_as(this),
                    crate::word_as(modifier)
                )
            );
            index += 1;
        }
    });
}

// Typed from 00937ab0
#[allow(clippy::cast_possible_truncation)] // 16-bit stores of the size, as the exe's.
pub fn modifier_list_get_save_size(e: &mut Engine, this: Ptr<ModifierList>) -> u16 {
    let mut size: u16 = 0;
    let per_modifier: u16 = 5;
    if per_modifier == 0 {
        return 0;
    }
    let items = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(this))
    ))
    .u32();
    size = (u32::from(size)
        .wrapping_add(u32::from(per_modifier).wrapping_mul(items))
        .wrapping_add(2)) as u16;
    let slots = if e.get(this, ModifierList::pFastModifiers) != 0 {
        e.mem.u32(FAST_SLOT_COUNT)
    } else {
        0
    };
    (u32::from(size).wrapping_add(u32::from(per_modifier).wrapping_mul(slots))) as u16
}

// Typed from 00937b50
pub fn modifier_list_save_game_ov2(e: &mut Engine, this: Ptr<ModifierList>, buffer: Ptr) {
    let mut count = 0u32;
    let token = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5f20,
        crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
    );
    let mut node = this.addr();
    while node != 0 {
        let item_address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(item_address);
        if item != 0 {
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_5e50,
                crate::save::savegame_buffer::save_bytes(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(item),
                    1u32,
                    0u32
                )
            );
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_5e50,
                crate::save::savegame_buffer::save_bytes(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(item + 4),
                    4u32,
                    0u32
                )
            );
            count = count.wrapping_add(1);
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    if e.get(this, ModifierList::pFastModifiers) != 0 {
        let mut i = 0u32;
        while i < e.mem.u32(FAST_SLOT_COUNT) {
            let slot = |e: &Engine| {
                e.mem
                    .u32(fast_slots(e, this).wrapping_add(i.wrapping_mul(4)))
            };
            if slot(e) != 0 {
                let item = slot(e);
                engine_core::typed_call!(
                    crate::save::FAMILY,
                    0x0086_5e50,
                    crate::save::savegame_buffer::save_bytes(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(item),
                        1u32,
                        0u32
                    )
                );
                let item = slot(e);
                engine_core::typed_call!(
                    crate::save::FAMILY,
                    0x0086_5e50,
                    crate::save::savegame_buffer::save_bytes(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(item.wrapping_add(4)),
                        4u32,
                        0u32
                    )
                );
                count = count.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5ff0,
        crate::save::savegame_buffer::finish_variable_value(
            e,
            crate::word_as(buffer),
            crate::word_as(count),
            crate::word_as(token)
        )
    );
}

// Typed from 00937d70
pub fn construct_modifier_collection(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0093_7fd0,
        crate::ai::run_00937fd0::fn_00937fd0(e)
    );
    if e.mem.u32(FAST_SLOT_COUNT) == 0 {
        e.mem.set_u32(this.addr(), 0);
        return this;
    }
    let count = e.mem.u32(FAST_SLOT_COUNT);
    let block = if count == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(array_bytes(count)))
        )
        .addr()
    };
    e.mem.set_u32(this.addr(), block);
    let mut i = 0i32;
    while i < e.mem.u32(FAST_SLOT_COUNT) as i32 {
        let array = e.mem.u32(this.addr());
        e.mem
            .set_u32(array.wrapping_add((i as u32).wrapping_mul(4)), 0);
        i += 1;
    }
    this
}

// Typed from 00937e10
pub fn copy_modifier_collection(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    if e.mem.u32(other.addr()) == 0 {
        e.mem.set_u32(this.addr(), 0);
        return this;
    }
    let count = e.mem.u32(FAST_SLOT_COUNT);
    let block = if count == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(array_bytes(count)))
        )
        .addr()
    };
    e.mem.set_u32(this.addr(), block);
    let mut i = 0i32;
    while i < e.mem.u32(FAST_SLOT_COUNT) as i32 {
        let at = (i as u32).wrapping_mul(4);
        let source = e.mem.u32(e.mem.u32(other.addr()).wrapping_add(at));
        let copy = if source != 0 {
            let block = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, 8u32)
            )
            .addr();
            if block == 0 {
                0
            } else {
                let source = e.mem.u32(e.mem.u32(other.addr()).wrapping_add(at));
                engine_core::typed_call!(
                    super::FAMILY,
                    0x0093_6fd0,
                    super::lifecycle::copy_construct(
                        e,
                        crate::word_as(block),
                        crate::word_as(source)
                    )
                )
            }
        } else {
            0
        };
        let array = e.mem.u32(this.addr());
        e.mem.set_u32(array.wrapping_add(at), copy);
        i += 1;
    }
    this
}

// Typed from 0097d3a0
pub fn combat_controller_combat_controller(
    e: &mut Engine,
    this: Ptr<CombatController>,
    attacker: Ptr,
    combat_group: Ptr,
    package: u32,
) -> Ptr<CombatController> {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_07c0,
        crate::forms::package::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), COMBAT_CONTROLLER_VTABLE);
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_2430,
        super::lifecycle::combatcontroller_construct(e, crate::word_as(background(this)))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0090_6f60,
        super::lifecycle::construct_2(e, crate::word_as(this.byte_add(0xb4)))
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.byte_add(0xe8)),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.byte_add(0xec)),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1050,
        crate::dispatch::math::construct_array(
            e,
            crate::word_as(this.byte_add(0x128)),
            0x0cu32,
            crate::word_as(2u32),
            0x0068_15c0u32
        )
    );

    let count: i32 = e.global(CONTROLLER_COUNT);
    let remainder = count.wrapping_rem(10);
    let one_tenth: f64 = e.global(ONE_TENTH);
    let stagger = f32::from_bits(x87_store32(
        (x87_step(remainder as f64) * one_tenth).value(),
    ));
    let count: i32 = e.global(CONTROLLER_COUNT);
    e.set_global(CONTROLLER_COUNT, count.wrapping_add(1));

    e.set(this, CombatController::pCombatGroup, combat_group);
    e.set(this, CombatController::pActionProcedure, Ptr::NULL);
    e.set(this, CombatController::pMovementProcedure, Ptr::NULL);

    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x22cu32)
    )
    .addr();
    let state = if block != 0 {
        typed_call!(
            super::FAMILY,
            0x0099_7600,
            construct_combat_state(e, Ptr::new(block), this.addr(), stagger.to_bits())
        )
        .addr()
    } else {
        0
    };
    e.set(this, CombatController::pCombatState, Ptr::new(state));
    e.set(this, CombatController::pCombatPlan, Ptr::NULL);
    e.set(this, CombatController::pCombatPlannerData, Ptr::NULL);
    e.set(this, CombatController::pCurrentAction, Ptr::NULL);
    e.set(this, CombatController::pCurrentGoal, Ptr::NULL);
    e.set(this, CombatController::iCurrentActionValue, 0);
    e.set(this, CombatController::pCurrentWeapon, Ptr::NULL);
    e.set(this, CombatController::pCurrentCombatStyle, Ptr::NULL);

    let delay = x87_quiet(e.global(PLAN_TIMER_DELAY));
    engine_core::typed_call!(
        super::FAMILY,
        0x008d_7f40,
        super::methods::highprocess_update_clock(
            e,
            crate::word_as(this.byte_add(0xb4)),
            crate::word_as(delay)
        )
    );
    e.set(this, CombatController::fLowMovementDelta, 0.0);

    let failed = if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
        e.site(0x0097_d55f, &[]).unwrap_or(0x3c)
    } else {
        0x3c
    };
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(this.byte_add(0x14c)),
            crate::word_as(0u32),
            crate::word_as(failed)
        )
    );

    e.set(this, CombatController::pAttacker, attacker);
    e.set(this, CombatController::pTarget, Ptr::NULL);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_0fc0,
        crate::forms::package::set_pack_type(e, crate::word_as(this), crate::word_as(0x12u32))
    );

    let combat_position = x87_quiet(e.global(MINUS_ONE));
    e.set(this, CombatController::fCombatPosition, combat_position);
    e.set(this, CombatController::bForceCombat, false);
    e.set(this, CombatController::bFirstUpdate, false);
    e.set(this, CombatController::bForceSneak, false);
    e.set(this, CombatController::iMoveMode, 0);
    let height = x87_quiet(e.global(DEFAULT_HEIGHT));
    e.set(this, CombatController::fAttackerHeight, height);
    let sneak_height = x87_quiet(e.global(DEFAULT_SNEAK_HEIGHT));
    e.set(this, CombatController::fAttackerSneakHeight, sneak_height);
    e.set(this, CombatController::bAttackerCanSneak, 1);
    e.set(this, CombatController::bAttackerCanMove, true);
    e.set(this, CombatController::fWalkSpeedMult, 1.0);
    e.set(this, CombatController::fRunSpeedMult, 1.0);
    e.set(this, CombatController::fLowMovementDelta, 0.0);
    e.set(this, CombatController::bHasForwardAttacks, false);
    e.set(this, CombatController::cUseIronSights, -1);
    e.set(this, CombatController::bUpdatedDetection, false);
    e.set(this, CombatController::bDeterminedPowerAttackDeltas, false);
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_4f60,
        super::fields::write_u32_at_18(e, crate::word_as(this), 0x0cu32)
    );
    e.set(this, CombatController::bDestructing, false);
    e.set(this, CombatController::bStopCombat, false);
    e.set(this, CombatController::bStoppingCombat, false);
    e.set(this, CombatController::eLowState, 0);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(this.byte_add(0xfc)),
            crate::word_as(0u32),
            0x14u32
        )
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(this.byte_add(0x110)),
            crate::word_as(0u32),
            0x14u32
        )
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(this.byte_add(0x128)),
            crate::word_as(0u32),
            0x18u32
        )
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(this.byte_add(0x140)),
            crate::word_as(0u32),
            2u32
        )
    );
    e.set(this, CombatController::cIgnoreLookAtTarget, 0);

    if !e.get(this, CombatController::pAttacker).is_null() {
        let mut package = package;
        if package == 0 {
            let attacker = e.get(this, CombatController::pAttacker);
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, attacker));
            package = e.vcall(process, 0x22c, &[]).u32();
        }

        if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
            let _ = e.site(0x0097_d71f, &[attacker.addr(), this.addr()]);
        }
        engine_core::typed_call!(
            super::FAMILY,
            0x0098_0ae0,
            combat_controller_update_package_data(e, crate::word_as(this), crate::word_as(package))
        );
    }
    this
}

// Typed from 0097da50
pub fn update_combat_controller(e: &mut Engine, this: Ptr<CombatController>) {
    if e.global::<u8>(UPDATE_ENABLED) == 0 {
        return;
    }
    if e.get(this, CombatController::bStoppingCombat) {
        return;
    }
    let attacker = attacker_of(e, this);
    if attacker == 0 || typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, attacker)) == 0 {
        return;
    }
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0098_1450,
        crate::ai::process_tasks::combatcontroller_test_b_stop_combat(e, crate::word_as(this))
    ))
    .bool()
    {
        e.vcall(attacker, 0x434, &args![0u32]);
        return;
    }
    let anim_data = e.vcall(attacker, 0x1e4, &[]).u32();
    let slot_1d0 = e.vcall(attacker, 0x1d0, &[]).u32();
    if slot_1d0 == 0 || anim_data == 0 {
        return;
    }
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, attacker));
    let process_kind = e.vcall(process, 0x610, &[]).u32();
    if process_kind != 0 && process_kind != 2 && process_kind != 1 {
        return;
    }
    if e.vcall(attacker, 0x214, &[]).u32() != 0 {
        return;
    }
    if !e.get(this, CombatController::bFirstUpdate) {
        engine_core::typed_call!(
            super::FAMILY,
            0x0097_d990,
            super::operations::combatcontroller_invoke_p_combat_state(e, crate::word_as(this))
        );
        e.set(this, CombatController::bFirstUpdate, true);
    }
    if e.vcall(attacker, 0x2e8, &[]).bool() {
        return;
    }
    if e.vcall(attacker, 0x22c, &args![0u32]).bool() {
        e.vcall(attacker, 0x434, &args![0u32]);
        return;
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x0097_f390,
        super::process_tasks::combatcontroller_update_p_current_weapon(e, this.cast())
    );
    let target = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_30b0,
        crate::magic::alchemy_item::addiction_item(e, crate::word_as(this))
    );
    if target != 0 {
        let stops =
            if e.vcall(target, 0x22c, &args![0u32]).bool() && !e.vcall(target, 0x2e8, &[]).bool() {
                true
            } else {
                typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, target))
                    || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, target))
            };
        if stops {
            e.vcall(attacker, 0x434, &args![target]);
            return;
        }
    }
    let process = e.mem.u32(attacker.wrapping_add(0x68));
    let state_kind = e.vcall(process, 0x3e4, &[]).u16() as i16;
    if state_kind == 8 || state_kind == 10 {
        return;
    }
    if e.vcall(attacker, 0x230, &[]).bool() || e.vcall(attacker, 0x234, &[]).bool() {
        return;
    }
    let state = e.get(this, CombatController::pCombatState);
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_7cb0,
        super::components::combatstate_invoke_in_order(e, crate::word_as(state))
    );
    if e.get(this, CombatController::bStopCombat) {
        return;
    }
    let state = e.get(this, CombatController::pCombatState);
    if (engine_core::typed_call!(
        super::FAMILY,
        0x009b_73b0,
        super::fields::hitdata_read_u8_at_1c8(e, crate::word_as(state))
    ) != 0)
    {
        return;
    }
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0049_3830,
        crate::forms::methods::get_offset_2(e, crate::word_as(anim_data))
    ) {
        return;
    }
    if e.vcall(attacker, 0x230, &[]).bool() {
        return;
    }
    if engine_core::typed_call!(
        super::FAMILY,
        0x008a_7a40,
        super::actor_steps::package_is_1d(e, crate::word_as(attacker))
    ) {
        return;
    }

    let mut replan = false;
    if engine_core::typed_call!(
        super::FAMILY,
        0x0098_0470,
        super::operations::combatcontroller_test_p_action_procedure(e, crate::word_as(this))
    ) {
        replan = true;
        let action = e.get(this, CombatController::pActionProcedure);
        if !action.is_null()
            && engine_core::typed_call!(
                super::FAMILY,
                0x0097_e310,
                super::methods::combatcontroller_get_step(e, crate::word_as(action))
            )
        {
            let action = e.get(this, CombatController::pActionProcedure);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0097_f270,
                crate::ai::process_actions::update_clock_value(
                    e,
                    crate::word_as(this),
                    crate::word_as(action)
                )
            );
        }
        let movement = e.get(this, CombatController::pMovementProcedure);
        if !movement.is_null()
            && engine_core::typed_call!(
                super::FAMILY,
                0x0097_e310,
                super::methods::combatcontroller_get_step(e, crate::word_as(movement))
            )
        {
            let movement = e.get(this, CombatController::pMovementProcedure);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0097_f270,
                crate::ai::process_actions::update_clock_value(
                    e,
                    crate::word_as(this),
                    crate::word_as(movement)
                )
            );
        }
    }
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_7f80,
        crate::ai::process_actions::highprocess_test_clock(e, crate::word_as(this.byte_add(0xb4)))
    ))
    .bool()
    {
        replan = true;
    }
    if !replan
        && engine_core::typed_call!(
            super::FAMILY,
            0x0098_04d0,
            super::methods::combatcontroller_test_p_action_procedure(e, crate::word_as(this))
        )
        && !e.get(this, CombatController::pCombatPlan).is_null()
    {
        let plan = e.get(this, CombatController::pCombatPlan);
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0097_e490,
            crate::dispatch::methods::get_offset_2(e, crate::word_as(plan))
        ))
        .bool()
        {
            let plan = e.get(this, CombatController::pCombatPlan);
            let goal = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, plan));
            let group = e.get(this, CombatController::pCombatGroup);
            engine_core::typed_call!(
                super::FAMILY,
                0x0098_91d0,
                super::operations::combatgroup_invoke_p_group_strategy(
                    e,
                    crate::word_as(group),
                    crate::word_as(this),
                    crate::word_as(goal)
                )
            );
            replan = true;
        } else {
            let plan = e.get(this, CombatController::pCombatPlan);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0099_4050,
                crate::ai::combat_procedures::test_plan_is_done(
                    e,
                    crate::word_as(plan),
                    crate::word_as(this)
                )
            );
        }
    }

    if replan {
        typed_call!(
            crate::ai::FAMILY,
            0x0098_0550,
            crate::ai::combat_decisions::release_combat_plan(e, this)
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0098_0360,
            crate::ai::combat_decisions::replace_background_procedures(e, this)
        );
        let group = e.get(this, CombatController::pCombatGroup);
        let attacker_field = e.get(this, CombatController::pAttacker);
        let chosen = e
            .call(GROUP_CHOOSE_TARGET, &args![group, attacker_field])
            .u32();
        engine_core::typed_call!(
            super::FAMILY,
            0x0098_0830,
            set_combat_target(e, crate::word_as(this), crate::word_as(chosen))
        );
        movement_vcall(e, this, 0x2c, &[]);
        action_vcall(e, this, 0x2c, &[]);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(COMBAT_UPDATE_GUARD))
        );
        e.with_stack(COMBAT_PLANNER_STACK_SIZE, |e, planner| {
            engine_core::typed_call!(
                super::FAMILY,
                0x0097_e330,
                super::lifecycle::combat_planner_construct(e, crate::word_as(planner))
            );
            let plan = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0099_4bd0,
                crate::ai::run_009948f0::fn_00994bd0(
                    e,
                    crate::word_as(planner),
                    crate::word_as(this),
                    crate::word_as(0u32)
                )
            );
            e.set(this, CombatController::pCombatPlan, Ptr::new(plan));
            let goal = if !e.get(this, CombatController::pCombatPlan).is_null() {
                let plan = e.get(this, CombatController::pCombatPlan);
                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, plan))
            } else {
                0
            };
            e.set(this, CombatController::pCurrentGoal, Ptr::new(goal));
            engine_core::typed_call!(
                super::FAMILY,
                0x0098_05b0,
                super::components::combatcontroller_invoke_p_combat_plan(e, crate::word_as(this))
            );
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0099_5830,
                crate::ai::combat_groups::combatplanner_invoke_object_pointer(
                    e,
                    crate::word_as(planner)
                )
            );
            e.set(this, CombatController::pCombatPlannerData, Ptr::NULL);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(COMBAT_UPDATE_GUARD))
            );
            engine_core::typed_call!(
                super::FAMILY,
                0x008d_7f40,
                super::methods::highprocess_update_clock(
                    e,
                    crate::word_as(this.byte_add(0xb4)),
                    1.0f32
                )
            );
            if !e.get(this, CombatController::pCombatPlan).is_null() {
                let plan = e.get(this, CombatController::pCombatPlan);
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0099_4050,
                    crate::ai::combat_procedures::test_plan_is_done(
                        e,
                        crate::word_as(plan),
                        crate::word_as(this)
                    )
                );
            } else {
                engine_core::typed_call!(
                    super::FAMILY,
                    0x0098_0250,
                    super::operations::combatcontroller_invoke_in_order(e, crate::word_as(this))
                );
                e.set(this, CombatController::pCurrentAction, Ptr::NULL);
            }
            movement_vcall(e, this, 0x30, &[]);
            action_vcall(e, this, 0x30, &[]);
            let state = e.get(this, CombatController::pCombatState);
            engine_core::typed_call!(
                super::FAMILY,
                0x0099_a9a0,
                super::methods::combatstate_invoke_clear_cover_location(e, crate::word_as(state))
            );
            engine_core::typed_call!(
                super::FAMILY,
                0x0097_f390,
                super::process_tasks::combatcontroller_update_p_current_weapon(e, this.cast())
            );
            engine_core::typed_call!(
                super::FAMILY,
                0x0097_e3e0,
                super::lifecycle::combat_planner_destruct(e, crate::word_as(planner))
            );
        });
    }

    movement_vcall(e, this, 0x04, &[]);
    action_vcall(e, this, 0x04, &[]);

    if !(engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x0049_3bb0,
        crate::ai_queries::queries::byte_at_104(e, crate::word_as(attacker))
    ) != 0)
    {
        return;
    }
    let mut index: u32 = 0;
    while index < background_count(e, this) {
        let procedure = background_at(e, this, index);
        e.vcall(procedure, 0x04, &[]);
        let done = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_6f00,
            crate::scene::tree_model::is_instance(e, crate::word_as(procedure))
        );
        if done
            || engine_core::typed_call!(
                super::FAMILY,
                0x0097_e310,
                super::methods::combatcontroller_get_step(
                    e,
                    crate::word_as(Ptr::<()>::new(procedure))
                )
            )
        {
            if engine_core::typed_call!(
                super::FAMILY,
                0x0097_e310,
                super::methods::combatcontroller_get_step(
                    e,
                    crate::word_as(Ptr::<()>::new(procedure))
                )
            ) {
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0097_f270,
                    crate::ai::process_actions::update_clock_value(
                        e,
                        crate::word_as(this),
                        crate::word_as(procedure)
                    )
                );
            }
            release_and_delete(e, procedure);
            engine_core::typed_call!(
                super::FAMILY,
                0x009a_4320,
                super::methods::bs_simple_array_body_part_move_items(
                    e,
                    crate::word_as(background(this)),
                    crate::word_as(index),
                    1u32
                )
            );
            index = index.wrapping_sub(1);
        }
        index = index.wrapping_add(1);
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_1740,
        combat_controller_update_look_at_target(e, crate::word_as(this))
    );
    let iron_sights = e.get(this, CombatController::cUseIronSights) == 1;
    engine_core::typed_call!(super::FAMILY, 0x008b_b650, super::actor_p6::set_iron_sights(e, crate::word_as(attacker), crate::word_as(iron_sights as u32), 0u8, 0u8); words attacker, iron_sights as u32, 0u32, 0u32);
    e.set(this, CombatController::eLowState, 0);
}

// Typed from 0097f4d0
pub fn combat_controller_stop_combat(
    e: &mut Engine,
    this: Ptr<CombatController>,
    target: Ptr,
) -> bool {
    let mut stopped = false;
    if target.is_null() {
        stopped = true;
    } else {
        engine_core::typed_call!(
            super::FAMILY,
            0x0097_f9c0,
            super::methods::combat_controller_remove_target(
                e,
                crate::word_as(this),
                crate::word_as(target)
            )
        );
        if e.get(this, CombatController::pTarget) == target {
            let group = e.get(this, CombatController::pCombatGroup);
            let attacker = e.get(this, CombatController::pAttacker);
            let chosen = e.call(GROUP_CHOOSE_TARGET, &args![group, attacker]).u32();
            engine_core::typed_call!(
                super::FAMILY,
                0x0098_0830,
                set_combat_target(e, crate::word_as(this), crate::word_as(chosen))
            );
            if e.get(this, CombatController::pTarget).is_null() {
                engine_core::typed_call!(
                    super::FAMILY,
                    0x0098_0250,
                    super::operations::combatcontroller_invoke_in_order(e, crate::word_as(this))
                );
                typed_call!(
                    crate::ai::FAMILY,
                    0x0098_0550,
                    crate::ai::combat_decisions::release_combat_plan(e, this)
                );
                engine_core::typed_call!(
                    super::FAMILY,
                    0x0097_f200,
                    super::operations::call_member_offset(e, crate::word_as(this))
                );
            }
        }
    }
    let attacker = attacker_of(e, this);
    if engine_core::typed_call!(
        super::FAMILY,
        0x0089_4d60,
        super::actor_steps::is_blocking(e, crate::word_as(attacker))
    ) {
        let attacker = attacker_of(e, this);
        engine_core::typed_call!(super::FAMILY, 0x0089_4cc0, super::actor_steps::set_block(e, crate::word_as(attacker), 0u8); words attacker, 0u32);
    }
    stopped
}

// Typed from 0097f6d0
pub fn reset_attack_deltas(e: &mut Engine, this: Ptr<CombatController>, value: u32) {
    e.set(this, CombatController::bDeterminedPowerAttackDeltas, false);
    let state = e.get(this, CombatController::pCombatState);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_a720,
        crate::ai::combat_procedures::combatstate_update_f_disarmed_dps(e, crate::word_as(state))
    );
    action_vcall(e, this, 0x1c, &args![value]);
}

// Typed from 0097f720
pub fn notify_combat_state(e: &mut Engine, this: Ptr<CombatController>, value: u32) {
    let state = e.get(this, CombatController::pCombatState);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_a5e0,
        crate::ai::combat_behavior::combatstate_update_f_last_attack_time_stamp(
            e,
            crate::word_as(state),
            crate::word_as(value)
        )
    );
    action_vcall(e, this, 0x20, &args![value]);
    movement_vcall(e, this, 0x20, &args![value]);
}

// Typed from 0097f820
pub fn send_combat_event(
    e: &mut Engine,
    this: Ptr<CombatController>,
    first: u32,
    second: u32,
    third: u32,
    flag: u8,
) {
    let state = e.get(this, CombatController::pCombatState);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_a7d0,
        crate::ai::combat_behavior::combatstate_is_fleeing(
            e,
            crate::word_as(state),
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(third),
            crate::word_as(flag)
        )
    );
    action_vcall(e, this, 0x28, &args![first, second, third, flag]);
    movement_vcall(e, this, 0x28, &args![first, second, third, flag]);
}

// Typed from 0097f8c0
pub fn notify_active_procedure(e: &mut Engine, this: Ptr<CombatController>) {
    let state = e.get(this, CombatController::pCombatState);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_a8d0,
        crate::ai::combat_groups::combatstate_invoke_p_cover_location(e, crate::word_as(state))
    );
    action_vcall(e, this, 0x24, &[]);
    movement_vcall(e, this, 0x24, &[]);
}

// Typed from 00980270
pub fn combat_controller_add_background_procedure(
    e: &mut Engine,
    this: Ptr<CombatController>,
    procedure: Ptr,
) {
    let mut index: u32 = 0;
    while index < background_count(e, this) {
        let existing = background_at(e, this, index);
        let existing_kind = e.vcall(existing, 0x34, &[]).u32();
        let kind = e.vcall(procedure.addr(), 0x34, &[]).u32();
        if existing_kind == kind {
            release_and_delete(e, existing);
            engine_core::typed_call!(
                super::FAMILY,
                0x009a_4320,
                super::methods::bs_simple_array_body_part_move_items(
                    e,
                    crate::word_as(background(this)),
                    crate::word_as(index),
                    1u32
                )
            );
            break;
        }
        index += 1;
    }

    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), procedure.addr());
        engine_core::typed_call!(
            super::FAMILY,
            0x007c_b2e0,
            super::components::hitdata_update_array_reserve_slot(
                e,
                crate::word_as(background(this)),
                crate::word_as(slot)
            )
        );
        let procedure = e.mem.u32(slot.addr());
        e.vcall(procedure, 0x08, &args![this]);
    });
}

// Typed from 00980360
pub fn replace_background_procedures(e: &mut Engine, this: Ptr<CombatController>) {
    let mut index: u32 = 0;
    while index < background_count(e, this) {
        let procedure = background_at(e, this, index);
        release_and_delete(e, procedure);
        index += 1;
    }
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(background(this)), 1u8); words background(this), 1u32);
}

// Typed from 00980550
pub fn release_combat_plan(e: &mut Engine, this: Ptr<CombatController>) {
    if e.get(this, CombatController::pCombatPlan).is_null() {
        return;
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_0790,
        super::operations::combatcontroller_release(e, crate::word_as(this))
    );
    let plan = e.get(this, CombatController::pCombatPlan);
    if !plan.is_null() {
        engine_core::typed_call!(
            super::FAMILY,
            0x0097_fc40,
            super::destroy::combatcontroller_scalar_deleting_destructor_3(
                e,
                crate::word_as(plan),
                1u32
            )
        );
    }
    e.set(this, CombatController::pCombatPlan, Ptr::NULL);
}

// Typed from 00980830
pub fn set_combat_target(e: &mut Engine, this: Ptr<CombatController>, target: Ptr) {
    if target == e.get(this, CombatController::pTarget) {
        return;
    }
    if !e.get(this, CombatController::pTarget).is_null() {
        if !e.get(this, CombatController::pCombatGroup).is_null() {
            let group = e.get(this, CombatController::pCombatGroup);
            let old = e.get(this, CombatController::pTarget);
            engine_core::typed_call!(
                super::FAMILY,
                0x0098_74f0,
                super::operations::combatgroup_update_s_attacker_count(
                    e,
                    crate::word_as(group),
                    crate::word_as(old)
                )
            );
        }
        let attacker = attacker_of(e, this);
        let old = e.get(this, CombatController::pTarget);
        let map = target_map(e);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_4120,
            crate::ai::combattargetmap::fn_009a4120(
                e,
                crate::word_as(map),
                crate::word_as(old),
                crate::word_as(attacker)
            )
        );
    }
    let previous = e.get(this, CombatController::pTarget);
    e.set(this, CombatController::pTarget, target);
    if !e.get(this, CombatController::bDestructing) {
        let attacker = e.get(this, CombatController::pAttacker);
        if !e.vcall(attacker.addr(), 0x22c, &args![0u32]).bool() {
            if !previous.is_null() && e.get(this, CombatController::pTarget).is_null() {
                let group = e.get(this, CombatController::pCombatGroup);
                if engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_8400,
                    crate::cell_refs::tes_p2::fn_00458400(e, crate::word_as(group))
                ) == 0
                {
                    let manager = e.mem.u32(COMBAT_DIALOGUE_MANAGER);
                    engine_core::typed_call!(super::FAMILY, 0x0098_3970, super::operations::combat_dialogue_manager_start_dialogue(e, crate::word_as(manager), crate::word_as(this), 4u32, 6u32, 0u8); words manager, this, 4u32, 6u32, 0u32);
                }
            } else if !e.get(this, CombatController::pTarget).is_null() && previous.is_null() {
                let group = e.get(this, CombatController::pCombatGroup);
                if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0098_9040,
                    crate::ai::combat_groups::combatgroup_update_time_stamp_zero(
                        e,
                        crate::word_as(group),
                        crate::word_as(target)
                    )
                ))
                .i32()
                    > 0
                {
                    let attacker = e.get(this, CombatController::pAttacker);
                    let flags = engine_core::typed_call!(
                        crate::scripts::FAMILY,
                        0x005d_43c0,
                        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                            e,
                            crate::word_as(attacker)
                        )
                    );
                    let current = e.get(this, CombatController::pTarget);
                    e.call(0x005a_c750, &args![current, flags, 0x8000u32]);
                    let manager = e.mem.u32(COMBAT_DIALOGUE_MANAGER);
                    engine_core::typed_call!(super::FAMILY, 0x0098_3970, super::operations::combat_dialogue_manager_start_dialogue(e, crate::word_as(manager), crate::word_as(this), 4u32, 4u32, 1u8); words manager, this, 4u32, 4u32, 1u32);
                }
            }
        }
    }
    if !e.get(this, CombatController::pTarget).is_null() {
        let group = e.get(this, CombatController::pCombatGroup);
        let current = e.get(this, CombatController::pTarget);
        engine_core::typed_call!(
            super::FAMILY,
            0x0098_74b0,
            super::operations::combat_group_increment_attacker_count(
                e,
                crate::word_as(group),
                crate::word_as(current)
            )
        );
        let attacker = attacker_of(e, this);
        let current = e.get(this, CombatController::pTarget);
        let map = target_map(e);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_3fe0,
            crate::ai::combat_groups::combat_target_map_add_target_attacker(
                e,
                crate::word_as(map),
                crate::word_as(current),
                crate::word_as(attacker)
            )
        );
    }
    if !e.get(this, CombatController::bDestructing) {
        let state = e.get(this, CombatController::pCombatState);
        if !(engine_core::typed_call!(
            super::FAMILY,
            0x009b_73b0,
            super::fields::hitdata_read_u8_at_1c8(e, crate::word_as(state))
        ) != 0)
        {
            let attacker = e.get(this, CombatController::pAttacker);
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                super::FAMILY,
                0x0093_1850,
                super::mobile_object::current_process_type(e, crate::word_as(attacker))
            ))
            .u32()
                == 0
            {
                let state = e.get(this, CombatController::pCombatState);
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0099_7cf0,
                    crate::ai::combatstate::fn_00997cf0(e, crate::word_as(state))
                );
            }
        }
        typed_call!(
            crate::ai::FAMILY,
            0x0097_f8c0,
            crate::ai::combat_decisions::notify_active_procedure(e, this)
        );
    }
}

// Typed from 00980a30
pub fn notify_actor_detected(e: &mut Engine, this: Ptr<CombatController>, actor: Ptr) {
    if !e.get(this, CombatController::pCombatState).is_null() {
        let state = e.get(this, CombatController::pCombatState);
        engine_core::typed_call!(
            super::FAMILY,
            0x0099_a420,
            forget_reference(e, Ptr::new(state.addr()), actor.addr(), 0)
        );
    }
    action_vcall(e, this, 0x10, &args![actor]);
    movement_vcall(e, this, 0x10, &args![actor]);
    if e.get(this, CombatController::pTarget) == actor {
        let target = e.get(this, CombatController::pTarget);
        typed_call!(
            crate::ai::FAMILY,
            0x0097_f4d0,
            crate::ai::combat_decisions::combat_controller_stop_combat(e, this, target)
        );
    }
}

// Typed from 00980ae0
pub fn combat_controller_update_package_data(
    e: &mut Engine,
    this: Ptr<CombatController>,
    package: Ptr,
) {
    if engine_core::typed_call!(
        super::FAMILY,
        0x0098_1300,
        super::fields::combatcontroller_test_bit_25_at_1c(e, crate::word_as(this.cast::<()>()))
    ) || engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_a700,
        crate::forms::package_flags::pack_flag_4000000(e, crate::word_as(this))
    ) {
        let state = e.get(this, CombatController::pCombatState);
        let item = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_58c0,
            crate::interface::interface_cpp::fn_007058c0(e, crate::word_as(state))
        );
        if item != 0 && (e.mem.u8(item) == 1 || e.mem.u8(item) == 0) {
            let state = e.get(this, CombatController::pCombatState);
            engine_core::typed_call!(
                super::FAMILY,
                0x009a_0a40,
                super::lifecycle::combatstate_update_operator_delete_2(e, crate::word_as(state))
            );
        }
        let state = e.get(this, CombatController::pCombatState);
        engine_core::typed_call!(
            super::FAMILY,
            0x0098_1340,
            super::components::combatcontroller_update_operator_delete(
                e,
                crate::word_as(state),
                2u32
            )
        );
    }
    engine_core::typed_call!(super::FAMILY, 0x0089_8200, super::actor_p3::fn_00898200(e, crate::word_as(this), 0u8); words this, 0u32);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0067_a720, crate::forms::package_flags::set_pack_flag_4000000(e, crate::word_as(this), 0u8); words this, 0u32);
    engine_core::typed_call!(
        super::FAMILY,
        0x0067_3400,
        super::fields::low_process_set_second_generic_location(
            e,
            crate::word_as(this),
            engine_core::Ptr::new(0)
        )
    );
    if package.is_null() {
        engine_core::typed_call!(
            super::FAMILY,
            0x0097_f3f0,
            super::methods::combatcontroller_update_after_target_change(e, crate::word_as(this))
        );
        return;
    }
    let second_location = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0067_33e0,
        crate::multibound::getters::word_at_48(e, crate::word_as(package))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0067_3400,
        super::fields::low_process_set_second_generic_location(
            e,
            crate::word_as(this),
            crate::word_as(second_location)
        )
    );
    let flags = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0044_1110,
        crate::pathing::location::world_space(e, crate::word_as(package))
    );
    if flags & 0x0600_0000 != 0 {
        engine_core::typed_call!(super::FAMILY, 0x0089_8200, super::actor_p3::fn_00898200(e, crate::word_as(this), crate::word_as((flags & 0x0200_0000 != 0) as u32)); words this, (flags & 0x0200_0000 != 0) as u32);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0067_a720, crate::forms::package_flags::set_pack_flag_4000000(e, crate::word_as(this), crate::word_as((flags & 0x0400_0000 != 0) as u32)); words this, (flags & 0x0400_0000 != 0) as u32);
        let attacker = e.get(this, CombatController::pAttacker);
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, attacker));
        let mut use_reference = true;
        if engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(package))
        ) != 0
        {
            let location = engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x0055_b980,
                crate::ai_queries::queries::word_at_2c(e, crate::word_as(package))
            );
            let location_type = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0067_8ca0,
                crate::forms::records::package_location_get_loc_type(e, crate::word_as(location))
            );
            if location_type > 0 && location_type <= 3 {
                use_reference = false;
            }
        }
        let attacker = e.get(this, CombatController::pAttacker);
        let mut reference = e.vcall(process, 0x94, &args![attacker, 0u32]).u32();
        let attacker = e.get(this, CombatController::pAttacker);
        let mut radius =
            f32::from_bits(x87_store32(e.vcall(process, 0xa4, &args![attacker]).f64()));
        if reference == 0 || reference == e.get(this, CombatController::pAttacker).addr() {
            reference = e.vcall(process, 0x128, &[]).u32();
            if reference == 0
                && typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package)) != 0
            {
                let data = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
                if engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0068_0020,
                    crate::forms::package_target::targ_reference(e, crate::word_as(data))
                ) != 0
                {
                    let data = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
                    reference = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0068_0020,
                        crate::forms::package_target::targ_reference(e, crate::word_as(data))
                    );
                    let data = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
                    radius = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        engine_core::typed::leaf::FAMILY,
                        0x0044_ddc0,
                        engine_core::typed::leaf::word_at_8(e, data)
                    ))
                    .i32() as f32;
                }
            }
        }
        match engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(package))
        ))
        .u32()
        {
            0 | 0x11 => {
                let form = if reference != 0 {
                    typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference))
                } else {
                    0
                };
                let state = e.get(this, CombatController::pCombatState);
                engine_core::typed_call!(
                    super::FAMILY,
                    0x009a_06c0,
                    combat_state_set_combat_item(
                        e,
                        crate::word_as(state),
                        2u32,
                        crate::word_as(reference),
                        crate::word_as(form)
                    )
                );
            }
            1 | 7 => {
                let attacker = e.get(this, CombatController::pAttacker);
                let force = (engine_core::typed_call!(
                    super::FAMILY,
                    0x0056_6950,
                    super::movement::force_next_update(e, crate::word_as(attacker))
                ) != 0);
                let scale = setting_float(e, if force { 0x011c_ed7c } else { 0x011c_eafc });
                let minimum = setting_float(e, if force { 0x011c_e6a8 } else { 0x011c_efcc });
                let offset = setting_float(e, if force { 0x011c_e588 } else { 0x011c_e218 });
                let data = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
                let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0044_ddc0,
                    engine_core::typed::leaf::word_at_8(e, data)
                ))
                .i32() as f32;
                let distance = f32::from_bits(x87_store32(
                    (x87_step(count as f64) * scale as f64 + offset as f64).value(),
                ));
                let distance = f32::from_bits(x87_store32(engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(x87_quiet(distance)), crate::word_as(x87_quiet(minimum))); registers x87_quiet(distance), x87_quiet(minimum))
                    .f64()));
                if use_reference {
                    set_location_target_ref(e, this, reference, 1, count, distance);
                } else {
                    set_location_target(e, this, process, 1, count, distance);
                }
            }
            0x0e => {
                if engine_core::typed_call!(
                    super::FAMILY,
                    0x0098_1320,
                    super::fields::combatcontroller_test_bit_2_at_24(e, crate::word_as(package))
                ) {
                    use_reference = true;
                }
                let data = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
                let has_location = engine_core::typed_call!(
                    super::FAMILY,
                    0x0090_1c50,
                    super::fields::highprocess_test_bit_2_at_24(e, crate::word_as(package))
                ) && engine_core::typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0055_b980,
                    crate::ai_queries::queries::word_at_2c(e, crate::word_as(package))
                ) != 0;
                let distance = if has_location {
                    let attacker = e.get(this, CombatController::pAttacker);
                    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0067_6280,
                        crate::forms::package_place::location_radius_for(
                            e,
                            crate::word_as(package),
                            crate::word_as(attacker)
                        )
                    ))
                    .u32() as f32
                } else if data != 0 {
                    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        engine_core::typed::leaf::FAMILY,
                        0x0044_ddc0,
                        engine_core::typed::leaf::word_at_8(e, data)
                    ))
                    .i32() as f32
                } else {
                    x87_quiet(e.global(DEFAULT_PACKAGE_DISTANCE))
                };
                let scale = engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3e20,
                    crate::game_update::readers::setting_float(e, 0x011c_e630u32)
                );
                let scaled = f32::from_bits(x87_store32(
                    (x87_step(distance as f64) * e.mem.f32(scale) as f64).value(),
                ));
                let minimum = setting_float(e, 0x011c_ec10);
                let scaled = f32::from_bits(x87_store32(engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(x87_quiet(scaled)), crate::word_as(minimum)); registers x87_quiet(scaled), minimum).f64()));
                if use_reference {
                    set_location_target_ref(e, this, reference, 1, distance, scaled);
                } else {
                    set_location_target(e, this, process, 1, distance, scaled);
                }
            }
            _ => {
                if use_reference {
                    set_location_target_ref(e, this, reference, 0, radius, radius);
                } else {
                    set_location_target(e, this, process, 0, radius, radius);
                }
                engine_core::typed_call!(
                    super::FAMILY,
                    0x0097_f200,
                    super::operations::call_member_offset(e, crate::word_as(this))
                );
                let attacker = e.get(this, CombatController::pAttacker);
                engine_core::typed_call!(
                    super::FAMILY,
                    0x008b_3af0,
                    super::actor_pathing::clear_stop_movement_of_actor(e, crate::word_as(attacker))
                );
            }
        }
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x0097_f3f0,
        super::methods::combatcontroller_update_after_target_change(e, crate::word_as(this))
    );
}

// Typed from 00981380
pub fn current_process_package(e: &mut Engine, this: Ptr<CombatController>) {
    if !engine_core::typed_call!(
        super::FAMILY,
        0x0098_1300,
        super::fields::combatcontroller_test_bit_25_at_1c(e, crate::word_as(this.cast::<()>()))
    ) && !engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_a700,
        crate::forms::package_flags::pack_flag_4000000(e, crate::word_as(this))
    ) {
        return;
    }
    e.with_stack(4, |e, package| {
        let attacker = e.get(this, CombatController::pAttacker);
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, attacker));
        let attacker = e.get(this, CombatController::pAttacker);
        if e.vcall(process, 0xb4, &args![attacker, package]).bool() {
            engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_1ae0, crate::scripts::fields::tesscriptfunctions_write_u8_at_125_1(e, crate::word_as(this)));
        } else if e.mem.u32(package.addr()) != 0 {
            let package = Ptr::new(e.mem.u32(package.addr()));
            typed_call!(crate::ai::FAMILY, 0x0098_0ae0, crate::ai::combat_decisions::combat_controller_update_package_data(e, this, package));
        } else {
            engine_core::typed_call!(super::FAMILY, 0x0089_8200, super::actor_p3::fn_00898200(e, crate::word_as(this), 0u8); words this, 0u32);
            engine_core::typed_call!(crate::forms::FAMILY, 0x0067_a720, crate::forms::package_flags::set_pack_flag_4000000(e, crate::word_as(this), 0u8); words this, 0u32);
        }
    });
}

// Typed from 00981740
pub fn combat_controller_update_look_at_target(e: &mut Engine, this: Ptr<CombatController>) {
    let actor = attacker_of(e, this);
    let mut best_index = u32::MAX;
    let mut best: u32 = 1;
    for index in 0..2u32 {
        let priority = e
            .mem
            .u8(this.addr().wrapping_add(index).wrapping_add(0x140)) as u32;
        if priority >= best {
            best = priority;
            best_index = index;
        }
    }
    if best_index != u32::MAX && best > e.get(this, CombatController::cIgnoreLookAtTarget) as u32 {
        let point = this
            .addr()
            .wrapping_add(best_index * 0x0c)
            .wrapping_add(0x128);
        let (x, y, z) = (
            e.mem.u32(point),
            e.mem.u32(point.wrapping_add(4)),
            e.mem.u32(point.wrapping_add(8)),
        );
        engine_core::typed_call!(
            super::FAMILY,
            0x008b_3cd0,
            super::actor_pathing::set_look_at_target(
                e,
                crate::word_as(actor),
                crate::word_as(x),
                crate::word_as(y),
                crate::word_as(z)
            )
        );
        return;
    }
    let setting = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(LOOK_AHEAD_SETTING))
    );
    let distance = e.mem.f32(setting) as f64;
    let zero: f64 = e.global(ZERO);
    if distance > zero
        && engine_core::typed_call!(
            super::FAMILY,
            0x008b_3bd0,
            super::actor_update::is_pathing(e, crate::word_as(actor))
        )
        && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            super::FAMILY,
            0x008b_3960,
            super::actor_pathing::is_path_valid(e, crate::word_as(actor))
        ))
        .bool()
    {
        e.with_stack(0x18, |e, block| {
            let ahead = block.addr();
            let own = ahead.wrapping_add(0x0c);
            let distance = setting_float(e, LOOK_AHEAD_SETTING);
            e.vcall(actor, 0x4d8, &args![ahead, distance]);
            engine_core::typed_call!(
                super::FAMILY,
                0x009a_8250,
                super::combat_utilities::projection::get_attacker_raised_position(
                    e,
                    crate::word_as(own),
                    crate::word_as(actor)
                )
            );
            let position = e.vcall(actor, 0x1f4, &[]).u32();
            let height = (x87_step(e.mem.f32(own.wrapping_add(8)) as f64)
                - e.mem.f32(position.wrapping_add(8)) as f64
                + e.mem.f32(ahead.wrapping_add(8)) as f64)
                .value();
            e.mem
                .set_f32(ahead.wrapping_add(8), f32::from_bits(x87_store32(height)));
            let (x, y, z) = (
                e.mem.u32(ahead),
                e.mem.u32(ahead.wrapping_add(4)),
                e.mem.u32(ahead.wrapping_add(8)),
            );
            engine_core::typed_call!(
                super::FAMILY,
                0x008b_3cd0,
                super::actor_pathing::set_look_at_target(
                    e,
                    crate::word_as(actor),
                    crate::word_as(x),
                    crate::word_as(y),
                    crate::word_as(z)
                )
            );
        });
        return;
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x008b_3d30,
        super::actor_pathing::clear_look_at_target(e, crate::word_as(actor))
    );
}

// Typed from 009819f0
pub fn save_combat_controller(e: &mut Engine, this: Ptr<CombatController>, buffer: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_97c0,
        crate::forms::package_save::save_game(e, crate::word_as(this), crate::word_as(buffer))
    );
    let attacker = e.get(this, CombatController::pAttacker);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(attacker), 0u32)
    );
    let target = e.get(this, CombatController::pTarget);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(target), 0u32)
    );
    e.with_stack(8, |e, locals| {
        let group_word = locals.addr();
        let has_plan = group_word.wrapping_add(4);
        let action_byte = group_word.wrapping_add(5);
        let group = e.get(this, CombatController::pCombatGroup);
        let word = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, group));
        e.mem.set_u32(group_word, word);
        save_bytes(e, buffer, group_word, 4);
        let state = e.get(this, CombatController::pCombatState);
        engine_core::typed_call!(
            super::FAMILY,
            0x009a_17a0,
            save_combat_state(e, crate::word_as(state), crate::word_as(buffer))
        );
        {
            let parameters = args![this.cast::<()>(), this.byte_add(0x84), buffer];
            e.inline_helper().call(0x0098_2350, &parameters);
        };
        {
            let parameters = args![this.cast::<()>(), this.byte_add(0x88), buffer];
            e.inline_helper().call(0x0098_2350, &parameters);
        };
        let count = if background(this) != 0 {
            background_count(e, this)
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
        let mut index: u32 = 0;
        while index < count {
            let slot = engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006a_7ad0,
                crate::pathing::search::element(
                    e,
                    crate::word_as(background(this)),
                    crate::word_as(index)
                )
            );
            {
                let parameters = args![this.cast::<()>(), Ptr::<()>::new(slot), buffer];
                e.inline_helper().call(0x0098_2350, &parameters);
            };
            index += 1;
        }
        let plan = !e.get(this, CombatController::pCombatPlan).is_null();
        e.mem.set_u8(has_plan, plan as u8);
        save_bytes(e, buffer, has_plan, 1);
        if e.mem.u8(has_plan) != 0 {
            let plan = e.get(this, CombatController::pCombatPlan);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0099_48f0,
                crate::ai::combat_behavior::update_save_data(
                    e,
                    crate::word_as(plan),
                    crate::word_as(buffer)
                )
            );
        }
        let action = if e.get(this, CombatController::pCurrentAction).is_null() {
            0xff
        } else {
            let action = e.get(this, CombatController::pCurrentAction);
            crate::word_as::<u8>(crate::forms::unplaced_a_005::read_word_24(e, action))
        };
        e.mem.set_u8(action_byte, action);
        save_bytes(e, buffer, action_byte, 1);
    });
    save_bytes(e, buffer, this.addr() + 0xb0, 4);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5eb0,
        crate::ai::combat_procedures::combat_timer_save_game(
            e,
            crate::word_as(this.byte_add(0xb4)),
            crate::word_as(buffer)
        )
    );
    for (offset, size) in SAVED_FIELDS {
        save_bytes(e, buffer, this.addr() + offset, size);
    }
    for index in 0..2u32 {
        save_bytes(e, buffer, this.addr() + 0x128 + index * 0x0c, 0x0c);
        save_bytes(e, buffer, this.addr() + 0x140 + index, 1);
    }
    save_bytes(e, buffer, this.addr() + 0x142, 1);
    save_bytes(e, buffer, this.addr() + 0xc6, 1);
    save_bytes(e, buffer, this.addr() + 0xc5, 1);
}

// Typed from 00981d00
pub fn load_combat_controller(e: &mut Engine, this: Ptr<CombatController>, buffer: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_98c0,
        crate::forms::package_save::load_game(e, crate::word_as(this), crate::word_as(buffer))
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(this.byte_add(0xbc))
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(this.byte_add(0xc0))
        )
    );
    e.with_stack(8, |e, locals| {
        let group_word = locals.addr();
        let has_plan = group_word.wrapping_add(4);
        let action_byte = group_word.wrapping_add(5);
        e.mem.set_u32(group_word, 0);
        load_bytes(e, buffer, group_word, 4);
        let word = e.mem.u32(group_word);
        let manager = e.mem.u32(COMBAT_MANAGER);
        let group = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0099_1d60,
            crate::ai::combat_behavior::query_offset(
                e,
                crate::word_as(manager),
                crate::word_as(word)
            )
        ))
        .u32();
        e.set(this, CombatController::pCombatGroup, Ptr::new(group));
        let state = e.get(this, CombatController::pCombatState);
        engine_core::typed_call!(
            super::FAMILY,
            0x009a_2040,
            load_combat_state(e, crate::word_as(state), crate::word_as(buffer))
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0098_23c0,
            crate::ai::combat_decisions::load_combat_procedure(
                e,
                this.cast(),
                this.byte_add(0x84),
                buffer
            )
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0098_23c0,
            crate::ai::combat_decisions::load_combat_procedure(
                e,
                this.cast(),
                this.byte_add(0x88),
                buffer
            )
        );
        let count = engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4a60,
            crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
        );
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x006f_2290,
            crate::ai::process_tasks::bs_simple_array_tes_object_weap_set_size(
                e,
                crate::word_as(background(this)),
                crate::word_as(count),
                crate::word_as(1u32)
            )
        );
        let mut index: u32 = 0;
        while index < count {
            let slot = engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006a_7ad0,
                crate::pathing::search::element(
                    e,
                    crate::word_as(background(this)),
                    crate::word_as(index)
                )
            );
            typed_call!(
                crate::ai::FAMILY,
                0x0098_23c0,
                crate::ai::combat_decisions::load_combat_procedure(
                    e,
                    this.cast(),
                    Ptr::new(slot),
                    buffer
                )
            );
            index += 1;
        }
        e.mem.set_u8(has_plan, 0);
        load_bytes(e, buffer, has_plan, 1);
        if e.mem.u8(has_plan) != 0 {
            let block = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, 0x18u32)
            )
            .addr();
            let plan = if block != 0 {
                engine_core::typed_call!(
                    super::FAMILY,
                    0x0099_3d60,
                    super::lifecycle::clear_field_4(e, crate::word_as(block), crate::word_as(this))
                )
                .addr()
            } else {
                0
            };
            e.set(this, CombatController::pCombatPlan, Ptr::new(plan));
            let plan = e.get(this, CombatController::pCombatPlan);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0099_49a0,
                crate::ai::combat_behavior::update_load_data(
                    e,
                    crate::word_as(plan),
                    crate::word_as(buffer)
                )
            );
            let plan = e.get(this, CombatController::pCombatPlan);
            let goal = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, plan));
            e.set(this, CombatController::pCurrentGoal, Ptr::new(goal));
        }
        e.mem.set_u8(action_byte, 0xff);
        load_bytes(e, buffer, action_byte, 1);
        let action = e.mem.i8(action_byte) as i32;
        if action != -1 {
            let action = {
                let parameters = args![action];
                e.inline_helper().call(0x0098_2070, &parameters).u32()
            };
            e.set(this, CombatController::pCurrentAction, Ptr::new(action));
        }
    });
    load_bytes(e, buffer, this.addr() + 0xb0, 4);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5f20,
        crate::ai::combat_procedures::combat_timer_load_game(
            e,
            crate::word_as(this.byte_add(0xb4)),
            crate::word_as(buffer)
        )
    );
    for (offset, size) in SAVED_FIELDS {
        load_bytes(e, buffer, this.addr() + offset, size);
    }
    for index in 0..2u32 {
        load_bytes(e, buffer, this.addr() + 0x128 + index * 0x0c, 0x0c);
        load_bytes(e, buffer, this.addr() + 0x140 + index, 1);
    }
    load_bytes(e, buffer, this.addr() + 0x142, 1);
    if e.vcall(buffer.addr(), 0, &[]).u8() >= 10 {
        load_bytes(e, buffer, this.addr() + 0xc6, 1);
        load_bytes(e, buffer, this.addr() + 0xc5, 1);
    }
}

// Typed from 00982080
pub fn combat_controller_init_load_game(e: &mut Engine, this: Ptr<CombatController>, buffer: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_9a90,
        crate::forms::package_save::init_load_game(e, crate::word_as(this), crate::word_as(buffer))
    );
    let attacker = if e.get(this, CombatController::pAttacker).is_null() {
        0
    } else {
        let id = e.get(this, CombatController::pAttacker).addr();
        actor_from_form_id(e, id)
    };
    e.set(this, CombatController::pAttacker, Ptr::new(attacker));
    let target = if e.get(this, CombatController::pTarget).is_null() {
        0
    } else {
        let id = e.get(this, CombatController::pTarget).addr();
        actor_from_form_id(e, id)
    };
    e.set(this, CombatController::pTarget, Ptr::new(target));
    if !e.get(this, CombatController::pTarget).is_null() {
        let attacker = e.get(this, CombatController::pAttacker);
        let target = e.get(this, CombatController::pTarget);
        let map = target_map(e);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_3fe0,
            crate::ai::combat_groups::combat_target_map_add_target_attacker(
                e,
                crate::word_as(map),
                crate::word_as(target),
                crate::word_as(attacker)
            )
        );
    }
    action_vcall(e, this, 0x40, &args![buffer]);
    movement_vcall(e, this, 0x40, &args![buffer]);
    let count = background_count(e, this);
    let mut index: u32 = 0;
    while index < count {
        let procedure = background_at(e, this, index);
        e.vcall(procedure, 0x40, &args![buffer]);
        index += 1;
    }
    let state = e.get(this, CombatController::pCombatState);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_2a30,
        crate::ai::combat_behavior::combat_state_init_load_game(
            e,
            crate::word_as(state),
            crate::word_as(buffer)
        )
    );
    if !e.get(this, CombatController::pCombatPlan).is_null() {
        let plan = e.get(this, CombatController::pCombatPlan);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_34f0,
            crate::dispatch::refs::nothing_2(e, crate::word_as(plan), crate::word_as(buffer))
        );
    }
    if !e.get(this, CombatController::pCombatGroup).is_null() {
        let group = e.get(this, CombatController::pCombatGroup);
        let attacker = e.get(this, CombatController::pAttacker);
        if !engine_core::typed_call!(
            super::FAMILY,
            0x0098_6a80,
            super::operations::combat_group_is_member(
                e,
                crate::word_as(group),
                crate::word_as(attacker)
            )
        ) {
            let group = e.get(this, CombatController::pCombatGroup);
            let attacker = e.get(this, CombatController::pAttacker);
            if !engine_core::typed_call!(
                super::FAMILY,
                0x0098_67d0,
                super::group::add_member(e, crate::word_as(group), crate::word_as(attacker))
            ) {
                e.set(this, CombatController::pCombatGroup, Ptr::NULL);
            }
        }
    }
    if e.get(this, CombatController::pCombatGroup).is_null() {
        let manager = e.mem.u32(COMBAT_MANAGER);
        let group = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0099_1e80,
            crate::ai::combat_behavior::combat_manager_create_combat_group(
                e,
                crate::word_as(manager)
            )
        ))
        .u32();
        e.set(this, CombatController::pCombatGroup, Ptr::new(group));
        let attacker = e.get(this, CombatController::pAttacker);
        engine_core::typed_call!(
            super::FAMILY,
            0x0098_67d0,
            super::group::add_member(e, crate::word_as(group), crate::word_as(attacker))
        );
        if !e.get(this, CombatController::pTarget).is_null() {
            let group = e.get(this, CombatController::pCombatGroup);
            let target = e.get(this, CombatController::pTarget);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0098_6410,
                crate::ai::combat_roster::add_target(
                    e,
                    crate::word_as(group),
                    crate::word_as(target)
                )
            );
            let group = e.get(this, CombatController::pCombatGroup);
            let target = e.get(this, CombatController::pTarget);
            engine_core::typed_call!(
                super::FAMILY,
                0x0098_74b0,
                super::operations::combat_group_increment_attacker_count(
                    e,
                    crate::word_as(group),
                    crate::word_as(target)
                )
            );
        }
    }
}

// Typed from 009823c0
pub fn load_combat_procedure(e: &mut Engine, this: Ptr, slot: Ptr, buffer: Ptr) {
    let kind = e.with_stack(4, |e, byte| {
        e.mem.set_u8(byte.addr(), 0xff);
        load_bytes(e, buffer, byte.addr(), 1);
        e.mem.i8(byte.addr()) as i32
    });
    if kind == -1 {
        return;
    }
    let procedure = engine_core::typed_call!(
        super::FAMILY,
        0x0099_6f10,
        super::factories::create_procedure(e, kind as u32)
    );
    e.mem.set_u32(slot.addr(), procedure);
    let procedure = e.mem.u32(slot.addr());
    e.vcall(procedure, 0x08, &args![this]);
    let procedure = e.mem.u32(slot.addr());
    e.vcall(procedure, 0x3c, &args![buffer]);
}

// Typed from 00992110
pub fn combat_manager_add_combatant(
    e: &mut Engine,
    this: Ptr,
    actor: Ptr,
    target: Ptr,
    _unused_3: u32,
    _unused_4: u32,
) -> u32 {
    in_scope(e, 0x1a7, |e| {
        let controller = e.vcall(actor.addr(), 0x428, &[]).u32();
        if controller != 0 {
            let group = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004f_b070,
                crate::forms::bgs_explosion::word_at_80(e, crate::word_as(controller))
            );
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0098_6410,
                crate::ai::combat_roster::add_target(
                    e,
                    crate::word_as(group),
                    crate::word_as(target)
                )
            );
            return controller;
        }
        if !engine_core::typed_call!(
            super::FAMILY,
            0x008b_0670,
            super::actor_reactions::should_attack_engaged(
                e,
                crate::word_as(actor),
                crate::word_as(target)
            )
        ) {
            return 0;
        }
        let group = {
            let parameters = args![this];
            e.inline_helper().call(0x0099_1e80, &parameters).u32()
        };
        engine_core::typed_call!(
            super::FAMILY,
            0x0098_67d0,
            super::group::add_member(e, crate::word_as(group), crate::word_as(actor))
        );
        let controller = new_controller(e, 0x0099_21c2, actor, group, 0);
        if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_6410,
            crate::ai::combat_roster::add_target(e, crate::word_as(group), crate::word_as(target))
        ))
        .bool()
        {
            if controller != 0 {
                e.vcall(controller, 0x10, &args![1u32]);
            }
            return 0;
        }
        controller
    })
}

// Typed from 009922b0
pub fn combat_manager_add_group_member(e: &mut Engine, _this: Ptr, actor: Ptr, group: Ptr) -> u32 {
    in_scope(e, 0x1c6, |e| {
        let mut controller = e.vcall(actor.addr(), 0x428, &[]).u32();
        if controller != 0 {
            let old = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004f_b070,
                crate::forms::bgs_explosion::word_at_80(e, crate::word_as(controller))
            );
            if old != group.addr()
                && engine_core::typed_call!(
                    super::FAMILY,
                    0x0098_7530,
                    super::group::merge(e, group.cast(), Ptr::new(old))
                )
            {
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0098_6bd0,
                    crate::ai::combat_roster::unregister_members(e, crate::word_as(old))
                );
            }
        } else if engine_core::typed_call!(
            super::FAMILY,
            0x0098_67d0,
            super::group::add_member(e, crate::word_as(group), crate::word_as(actor))
        ) {
            controller = new_controller(e, 0x0099_2352, actor, group.addr(), 0);
        }
        controller
    })
}

// Typed from 009923d0
pub fn combat_manager_add_pretend_combatant(
    e: &mut Engine,
    this: Ptr,
    actor: Ptr,
    flag: u32,
) -> u32 {
    let group = {
        let parameters = args![this];
        e.inline_helper().call(0x0099_1e80, &parameters).u32()
    };
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_67d0,
        super::group::add_member(e, crate::word_as(group), crate::word_as(actor))
    );
    new_controller(e, 0x0099_2416, actor, group, flag)
}

// Typed from 00992720
pub fn check_explosion(
    e: &mut Engine,
    this: Ptr,
    actor: Ptr,
    explosion: Ptr,
    point: Ptr,
    height: f32,
) -> bool {
    if explosion.is_null() {
        return true;
    }
    let blast = x87_store32(
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_7900,
            crate::forms::inventory_updates::bgs_explosion_get_radius_bs_units(
                e,
                crate::word_as(explosion)
            )
        ))
        .f64(),
    );
    let inner = x87_store32(engine_core::typed_call!(crate::pathing::FAMILY, 0x006a_78f0, crate::pathing::navmesh_search::center_radius(e, crate::word_as(explosion)); registers explosion).f64());
    let limit = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(EXPLOSION_MIN_DAMAGE))
    );
    if x87_load32(e.mem.u32(limit)) > x87_load32(inner) {
        return true;
    }
    let limit = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(EXPLOSION_MIN_DAMAGE))
    );
    let limit_bits = x87_quiet_bits(e.mem.u32(limit));
    let reach = f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_79a0,
        crate::forms::scales::danger_radius(
            e,
            f32::from_bits(x87_quiet_bits(blast)),
            f32::from_bits(x87_quiet_bits(inner)),
            f32::from_bits(limit_bits)
        )
    ));
    let reach = x87_store32(reach);
    let floor = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(EXPLOSION_MIN_RADIUS))
    );
    if x87_load32(e.mem.u32(floor)) > x87_load32(reach) {
        return true;
    }
    let p = point.addr();
    let (x, y, z) = (e.mem.u32(p), e.mem.u32(p + 4), e.mem.u32(p + 8));
    let (own, same_group, other) = e.with_stack(0x10, |e, counts| {
        let c = counts.addr();
        typed_call!(
            crate::ai::FAMILY,
            0x0099_2ba0,
            crate::ai::combat_decisions::count_nearby_actors(
                e,
                this,
                x,
                y,
                z,
                f32::from_bits(x87_quiet_bits(reach)),
                f32::from_bits(x87_quiet_bits(height.to_bits())),
                actor,
                Ptr::new(c),
                Ptr::new(c + 4),
                Ptr::new(c + 8),
                Ptr::new(c + 0xc)
            )
        );
        (e.mem.u32(c), e.mem.u32(c + 4), e.mem.u32(c + 0xc))
    });
    let reaction: Ptr = Ptr::new(engine_core::typed_call!(
        super::FAMILY,
        0x008a_7f80,
        super::actor_ammo::combat_style(e, crate::word_as(actor))
    ));
    if own != 0
        && !engine_core::typed_call!(
            super::FAMILY,
            0x0099_28a0,
            super::operations::combatmanager_test_argument(e, crate::word_as(reaction))
        )
    {
        return false;
    }
    if same_group != 0
        && !engine_core::typed_call!(
            super::FAMILY,
            0x0099_28e0,
            super::operations::combatmanager_test_argument_2(e, crate::word_as(reaction))
        )
    {
        return false;
    }
    if other != 0 {
        let holder = actor.addr().wrapping_add(0xa4);
        let caught = e.vcall(holder, 8, &args![3u32]).i32();
        let limit = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, crate::word_as(LIMIT_OBJECT))
        );
        if caught >= e.mem.u32(limit) as i32
            && !engine_core::typed_call!(
                super::FAMILY,
                0x0099_2900,
                super::operations::combatmanager_test_argument_3(e, crate::word_as(reaction))
            )
        {
            return false;
        }
    }
    true
}

// Typed from 00992a50
pub fn combat_manager_target_localactor(e: &mut Engine, this: Ptr, actor: Ptr, group: Ptr) {
    let me = this.addr();
    let mut mask = e.with_stack(8, |e, value| {
        let map: Ptr = Ptr::new(e.mem.u32(me.wrapping_add(0x10)));
        if e.inline_helper()
            .call(0x0099_3a00, &args![map, actor.addr(), value])
            .bool()
        {
            u64::from(e.mem.u32(value.addr())) | u64::from(e.mem.u32(value.addr() + 4)) << 32
        } else {
            0
        }
    });
    let bit = group_bit_shifted(e, group.addr());
    if mask & bit == 0 {
        mask |= bit;
        let map: Ptr = Ptr::new(e.mem.u32(me.wrapping_add(0x10)));
        {
            let parameters = args![map, actor.addr(), mask];
            e.inline_helper().call(0x0084_4310, &parameters);
        };
    }
}

// Typed from 00992b00
pub fn clear_group_flag(e: &mut Engine, this: Ptr, actor: Ptr, group: Ptr) {
    let me = this.addr();
    let found = e.with_stack(8, |e, value| {
        let map: Ptr = Ptr::new(e.mem.u32(me.wrapping_add(0x10)));
        if e.inline_helper()
            .call(0x0099_3a00, &args![map, actor.addr(), value])
            .bool()
        {
            Some(u64::from(e.mem.u32(value.addr())) | u64::from(e.mem.u32(value.addr() + 4)) << 32)
        } else {
            None
        }
    });
    let Some(mask) = found else {
        return;
    };
    let bit = group_bit_shifted(e, group.addr());
    if mask & bit != 0 {
        let mask = !bit & mask;
        let map: Ptr = Ptr::new(e.mem.u32(me.wrapping_add(0x10)));
        {
            let parameters = args![map, actor.addr(), mask];
            e.inline_helper().call(0x0084_4310, &parameters);
        };
    }
}

// Typed from 00992ba0
/// The exe's thiscall takes ten stack words (`RET 0x28`).
#[allow(clippy::too_many_arguments)]
pub fn count_nearby_actors(
    e: &mut Engine,
    this: Ptr,
    point_x: u32,
    point_y: u32,
    point_z: u32,
    radius: f32,
    height: f32,
    actor: Ptr,
    out_self: Ptr,
    out_group: Ptr,
    out_flagged: Ptr,
    out_other: Ptr,
) -> u32 {
    let me = this.addr();
    let mut total = 0u32;
    let mut own = 0u32;
    let mut same_group = 0u32;
    let mut flagged = 0u32;
    let mut other = 0u32;
    let group = e.vcall(actor.addr(), 0x3f8, &[]).u32();
    let radius_bits = radius.to_bits();
    let radius_squared = x87_store32(x87_mul(x87_load32(radius_bits), x87_m32(radius_bits)));
    let mut mask = 0u64;
    if group != 0 {
        let shift = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, group));
        mask = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_7810,
            crate::crt::unplaced_b_g5::allshl(e, 1u64, crate::word_as(shift))
        );
    }

    e.with_stack(0x34, |e, frame| {
        let f = frame.addr();
        e.mem.set_u32(f + 0x28, point_x);
        e.mem.set_u32(f + 0x2c, point_y);
        e.mem.set_u32(f + 0x30, point_z);
        let map = e.mem.u32(me.wrapping_add(0x10));
        let first = engine_core::typed_call!(crate::scene::FAMILY, 0x004b_9ba0, crate::scene::maths::map_first(e, crate::word_as(map)));
        e.mem.set_u32(f, first);
        while e.mem.u32(f) != 0 {
            e.mem.set_u32(f + 4, 0);
            e.mem.set_u32(f + 8, 0);
            e.mem.set_u32(f + 0xc, 0);
            let map:Ptr = Ptr::new(e.mem.u32(me.wrapping_add(0x10)));
            {let parameters=args![map,
                Ptr::<()>::new(f),
                Ptr::<()>::new(f + 4),
                Ptr::<()>::new(f + 8)]; e.inline_helper().call(0x0099_3a80,&parameters);};
            let key = e.mem.u32(f + 4);
            if key == 0 {
                continue;
            }


            if key != 0
                && (e.vcall(key, 0x22c, &args![0u32]).bool()
                    || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, key))
                    || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, key)))
            {
                continue;
            }
            e.vcall(
                key,
                0x4d8,
                &args![f + 0x10, x87_quiet_bits(height.to_bits())],
            );
            engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(f + 0x28), crate::word_as(f + 0x1c), crate::word_as(f + 0x10)));
            let distance = engine_core::typed_call!(crate::pathing::FAMILY, 0x004a_7290, crate::pathing::point::length_squared(e, crate::word_as(f + 0x1c)); registers f + 0x1c).f64();
            if x87_load32(radius_squared) > distance {
                total = total.wrapping_add(1);
                if key == actor.addr() {
                    own = own.wrapping_add(1);
                } else if e.vcall(key, 0x3f8, &[]).u32() == group {
                    same_group = same_group.wrapping_add(1);
                } else {
                    let value = u64::from(e.mem.u32(f + 8)) | u64::from(e.mem.u32(f + 0xc)) << 32;
                    if value & mask != 0 {
                        flagged = flagged.wrapping_add(1);
                    } else {
                        other = other.wrapping_add(1);
                    }
                }
            }
        }
    });
    for (out, count) in [
        (out_self, own),
        (out_group, same_group),
        (out_flagged, flagged),
        (out_other, other),
    ] {
        if !out.is_null() {
            e.mem.set_u32(out.addr(), count);
        }
    }
    total
}

// Typed from 00992d90
pub fn search_combat_state(e: &mut Engine, this: Ptr) -> bool {
    let me = this.addr();
    let set = stamp_is_set(e, this);
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_7f80,
        crate::ai::process_actions::highprocess_test_clock(
            e,
            crate::word_as(me.wrapping_add(0x2c))
        )
    ))
    .bool()
    {
        return set;
    }
    let object = e.mem.u32(COMBAT_MANAGER_POINTER);
    if engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(object))
    ) {
        return set;
    }
    let delay = x87_quiet_bits(setting_bits(e, COMBAT_SEARCH_DELAY));
    engine_core::typed_call!(
        super::FAMILY,
        0x008d_7f40,
        super::methods::highprocess_update_clock(
            e,
            crate::word_as(me.wrapping_add(0x2c)),
            crate::word_as(delay)
        )
    );
    let mut reason = false;
    let mut sum_bits = x87_store32(0.0);
    let mut seen = false;
    let player = e.mem.u32(PLAYER_POINTER);
    let strength_argument = x87_quiet_bits(e.mem.u32(0x0101_2054));
    let strength = engine_core::typed_call!(super::FAMILY, 0x008a_cbe0, super::actor_life_state::combat_strength(e, crate::word_as(player), crate::word_as(strength_argument)); registers player, strength_argument).f64();
    let strength_bits = x87_store32(strength);
    let mut i = 0u32;
    while i < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_8930, crate::dispatch::scene::array_size(e, crate::word_as(this)); registers this).u32() {
        let group = group_at(e, this, i);
        if group != 0 {
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(super::FAMILY, 0x0097_ef30, super::methods::get_offset_3(e, crate::word_as(group)))).bool()
                || engine_core::typed_call!(crate::scripts::FAMILY, 0x005a_4320, crate::scripts::conditions_p2::fn_005a4320(e, crate::word_as(group))) == 0
                || engine_core::typed_call!(super::FAMILY, 0x0098_a2e0, super::methods::combatgroup_address_of_i_non_fleeing_member_count(e, crate::word_as(group)))
            {

                i = i.wrapping_add(1);
                continue;
            }
            let player = e.mem.u32(PLAYER_POINTER);
            if engine_core::typed_call!(super::FAMILY, 0x0098_65b0, super::operations::combat_group_is_target(e, crate::word_as(group), crate::word_as(player))) {
                let player = e.mem.u32(PLAYER_POINTER);
                let since = group_time_since(e, group, player);
                let limit = x87_load32(setting_bits(e, RECENT_TARGET_TIME));
                if limit > since {
                    if set {
                        reason = true;
                    } else {
                        let mut total_bits = x87_store32(0.0);
                        let members = engine_core::typed_call!(super::FAMILY, 0x0099_0890, super::methods::bs_simple_array_get_offset(e, crate::word_as(group)));
                        let mut j = 0u32;
                        while j < members {
                            let member = engine_core::typed_call!(super::FAMILY, 0x0090_3600, super::methods::highprocess_query_offset(e, crate::word_as(group), crate::word_as(j)));
                            let player = e.mem.u32(PLAYER_POINTER);
                            if engine_core::typed_call!(super::FAMILY, 0x0096_70f0, super::playercharacter_p3::fn_009670f0(e, crate::word_as(player), crate::word_as(member))) {
                                let process = e.vcall(member, 0x428, &[]).u32();
                                if process != 0 {
                                    let inner = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_6150, crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(process))).addr();
                                    let value = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_3700, crate::cell_refs::tes::fn_00453700(e, crate::word_as(inner)); registers inner).f64();
                                    total_bits = x87_store32(x87_add(value, x87_m32(total_bits)));
                                }
                            }
                            j = j.wrapping_add(1);
                        }
                        let zero: f64 = e.global(0x0101_2060);
                        if x87_load32(total_bits) > zero {
                            let ratio_bits = x87_store32(x87_div(
                                x87_load32(strength_bits),
                                x87_m32(total_bits),
                            ));
                            let limit = x87_load32(setting_bits(e, COMBAT_STRENGTH_RATIO_LIMIT));
                            if limit > x87_load32(ratio_bits) {
                                reason = true;
                            }
                        }
                    }
                }
            } else if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(super::FAMILY, 0x0099_31a0, super::methods::combatmanager_get_step_2(e, crate::word_as(group)))).bool() {
                if set {
                    let radius = x87_quiet_bits(setting_bits(e, GROUP_SEARCH_RADIUS));
                    let player = e.mem.u32(PLAYER_POINTER);
                    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::ai::FAMILY, 0x0098_9880, crate::ai::combat_groups::combatgroup_query_get_world_location(e, crate::word_as(group), crate::word_as(player), crate::word_as(radius)))).u32() != 0 {
                        reason = true;
                    }
                } else {
                    let radius = x87_quiet_bits(setting_bits(e, NEARBY_SEARCH_RADIUS));
                    let player = e.mem.u32(PLAYER_POINTER);
                    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::ai::FAMILY, 0x0098_9880, crate::ai::combat_groups::combatgroup_query_get_world_location(e, crate::word_as(group), crate::word_as(player), crate::word_as(radius)))).u32() != 0 {
                        if !seen {
                            let members = engine_core::typed_call!(super::FAMILY, 0x0099_0890, super::methods::bs_simple_array_get_offset(e, crate::word_as(group)));
                            let mut j = 0u32;
                            while j < members {
                                let member = engine_core::typed_call!(super::FAMILY, 0x0090_3600, super::methods::highprocess_query_offset(e, crate::word_as(group), crate::word_as(j)));
                                let player = e.mem.u32(PLAYER_POINTER);
                                if engine_core::typed_call!(super::FAMILY, 0x0096_70f0, super::playercharacter_p3::fn_009670f0(e, crate::word_as(player), crate::word_as(member))) {
                                    seen = true;
                                    break;
                                }
                                j = j.wrapping_add(1);
                            }
                        }
                        let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::ai::FAMILY, 0x0098_cb30, crate::ai::combat_procedures::combatgroup_query_member_count_2(e, crate::word_as(group), crate::word_as(0u32)))).f64();
                        sum_bits = x87_store32(x87_add(value, x87_m32(sum_bits)));
                        if seen {
                            let factor = setting_bits(e, SEARCH_STRENGTH_FACTOR);
                            let product = x87_mul(x87_load32(strength_bits), x87_m32(factor));
                            if x87_load32(sum_bits) > product {
                                reason = true;
                            }
                        }
                    }
                }
            }
        }
        if reason {
            break;
        }
        i = i.wrapping_add(1);
    }
    if set != reason {
        let timer = me.wrapping_add(0x24);
        if reason {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0091_0b10,
                crate::forms::entry_conditions::tes_weight_form_initialize_data_component(
                    e,
                    crate::word_as(timer)
                )
            );
            let now = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_5dd0, crate::cell_refs::fields::extradataobjects_read_hit_clock(e); registers ).f64();
            let word = stamp_word(e, x87_store32(now));
            e.mem.set_u32(me.wrapping_add(0x20), word);
        } else if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0097_fa50,
            crate::ai::process_actions::combatcontroller_get_step(e, crate::word_as(timer))
        ))
        .bool()
        {
            let delay = x87_quiet_bits(setting_bits(e, GROUP_RECHECK_DELAY));
            engine_core::typed_call!(
                super::FAMILY,
                0x008d_7f40,
                super::methods::highprocess_update_clock(
                    e,
                    crate::word_as(timer),
                    crate::word_as(delay)
                )
            );
        } else if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_7f80,
            crate::ai::process_actions::highprocess_test_clock(e, crate::word_as(timer))
        ))
        .bool()
        {
            let unset = x87_store32(-x87_load32(e.mem.u32(UNSET_MAGNITUDE)));
            let word = stamp_word(e, unset);
            e.mem.set_u32(me.wrapping_add(0x20), word);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0091_0b10,
                crate::forms::entry_conditions::tes_weight_form_initialize_data_component(
                    e,
                    crate::word_as(timer)
                )
            );
        }
    }
    stamp_is_set(e, this)
}

// Typed from 009931c0
pub fn combat_manager_get_combatant_count(
    e: &mut Engine,
    this: Ptr,
    target: Ptr,
    recent: Ptr,
) -> u32 {
    let mut total = 0u32;
    if !recent.is_null() {
        e.mem.set_u32(recent.addr(), 0);
    }
    let mut i = 0u32;
    while i < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_8930, crate::dispatch::scene::array_size(e, crate::word_as(this)); registers this).u32() {
        let group = group_at(e, this, i);
        if group != 0 && (target.is_null() || engine_core::typed_call!(super::FAMILY, 0x0098_65b0, super::operations::combat_group_is_target(e, crate::word_as(group), crate::word_as(target))))
        {
            let mut count = engine_core::typed_call!(super::FAMILY, 0x0099_0890, super::methods::bs_simple_array_get_offset(e, crate::word_as(group)));
            if count != 0 {
                let player = e.mem.u32(PLAYER_POINTER);
                if e.vcall(player, 0x3f8, &[]).u32() == group {
                    count = count.wrapping_sub(1);
                }
            }
            total = total.wrapping_add(count);
            if !target.is_null() && !recent.is_null() {
                let since = group_time_since(e, group, target.addr());
                let limit = x87_load32(setting_bits(e, RECENT_TARGET_TIME));
                if limit < since {
                    let sum = e.mem.u32(recent.addr()).wrapping_add(count);
                    e.mem.set_u32(recent.addr(), sum);
                }
            }
        }
        i = i.wrapping_add(1);
    }
    total
}

// Typed from 009932d0
pub fn combat_manager_save_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    let me = this.addr();
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(me.wrapping_add(0x34)),
            4u32,
            0u32
        )
    );

    e.with_stack(0x18, |e, frame| {
        let f = frame.addr();
        let mut saved = 0u32;
        let start = engine_core::typed_call!(crate::save::FAMILY, 0x0086_5f20, crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer)));
        let mut i = 0u32;
        while i < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_8930, crate::dispatch::scene::array_size(e, crate::word_as(this)); registers this).u32() {
            let group = group_at(e, this, i);
            if group != 0 {
                let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, group));
                e.mem.set_u32(f + 0x10, first);
                engine_core::typed_call!(crate::save::FAMILY, 0x0086_5e50, crate::save::savegame_buffer::save_bytes(e, crate::word_as(buffer), crate::word_as(f + 0x10), 4u32, 0u32));
                let second = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, group));
                e.mem.set_u32(f + 0x14, second);
                engine_core::typed_call!(crate::save::FAMILY, 0x0086_5e50, crate::save::savegame_buffer::save_bytes(e, crate::word_as(buffer), crate::word_as(f + 0x14), 4u32, 0u32));
                engine_core::typed_call!(crate::ai::FAMILY, 0x0098_de90, crate::ai::combat_coordination::combat_group_save_game(e, crate::word_as(group), crate::word_as(buffer)); registers group, buffer);
                saved = saved.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        engine_core::typed_call!(crate::save::FAMILY, 0x0086_5ff0, crate::save::savegame_buffer::finish_variable_value(e, crate::word_as(buffer), crate::word_as(saved), crate::word_as(start)));
        let threat_map = e.mem.u32(me.wrapping_add(0x14));
        engine_core::typed_call!(super::FAMILY, 0x009a_59e0, super::combat_threat_map::save_game(e, crate::word_as(threat_map), crate::word_as(buffer)));
        let mut keys = 0u32;
        let start = engine_core::typed_call!(crate::save::FAMILY, 0x0086_5f20, crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer)));
        let actor_map = e.mem.u32(me.wrapping_add(0x10));
        let first = engine_core::typed_call!(crate::scene::FAMILY, 0x004b_9ba0, crate::scene::maths::map_first(e, crate::word_as(actor_map)));
        e.mem.set_u32(f, first);
        while e.mem.u32(f) != 0 {
            let actor_map = e.mem.u32(me.wrapping_add(0x10));
            engine_core::typed_call!(crate::ai::FAMILY, 0x0099_3a80, crate::ai::combat_behavior::ni_t_map_base_actor_int64_get_next(e, crate::word_as(actor_map), crate::word_as(f), crate::word_as(f + 4), crate::word_as(f + 8)));
            let key = e.mem.u32(f + 4);
            engine_core::typed_call!(crate::save::FAMILY, 0x0086_5df0, crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(key), 0u32));
            keys = keys.wrapping_add(1);
        }
        engine_core::typed_call!(crate::save::FAMILY, 0x0086_5ff0, crate::save::savegame_buffer::finish_variable_value(e, crate::word_as(buffer), crate::word_as(keys), crate::word_as(start)));
    });
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5f90,
        crate::ai::combat_procedures::combat_time_stamp_save_game(
            e,
            crate::word_as(me.wrapping_add(0x20)),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5eb0,
        crate::ai::combat_procedures::combat_timer_save_game(
            e,
            crate::word_as(me.wrapping_add(0x24)),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5eb0,
        crate::ai::combat_procedures::combat_timer_save_game(
            e,
            crate::word_as(me.wrapping_add(0x2c)),
            crate::word_as(buffer)
        )
    );
}

// Typed from 00993600
pub fn combat_manager_init_load_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    let me = this.addr();
    let old = e.mem.u32(me.wrapping_add(0x10));
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x10u32)
    )
    .addr();
    let map = if block != 0 {
        engine_core::typed_call!(
            super::FAMILY,
            0x0099_3820,
            super::operations::combatmanager_construct(
                e,
                crate::word_as(Ptr::<()>::new(block)),
                0x25u32
            )
        )
        .addr()
    } else {
        0
    };
    e.mem.set_u32(me.wrapping_add(0x10), map);

    e.with_stack(0x10, |e, frame| {
        let f = frame.addr();
        let first = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_9ba0,
            crate::scene::maths::map_first(e, crate::word_as(old))
        );
        e.mem.set_u32(f, first);
        while e.mem.u32(f) != 0 {
            {
                let parameters = args![
                    Ptr::<()>::new(old),
                    Ptr::<()>::new(f),
                    Ptr::<()>::new(f + 4),
                    Ptr::<()>::new(f + 8)
                ];
                e.inline_helper().call(0x0099_3a80, &parameters);
            };
            let key = e.mem.u32(f + 4);
            let actor = if key != 0 {
                let object = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_39c0,
                    crate::forms::tesform::form_by_id(e, crate::word_as(key))
                );
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_43fb,
                    crate::crt::rtti::rt_dyn_cast(
                        e,
                        crate::word_as(object),
                        0u32,
                        0x0118_3028u32,
                        0x0118_46d4u32,
                        0u32
                    )
                )
            } else {
                0
            };
            e.mem.set_u32(f + 4, actor);
            if actor != 0 {
                let low = e.mem.u32(f + 8);
                let high = e.mem.u32(f + 0xc);
                let map: Ptr = Ptr::new(e.mem.u32(me.wrapping_add(0x10)));
                {
                    let parameters = args![map, actor, low, high];
                    e.inline_helper().call(0x0084_4310, &parameters);
                };
            }
        }
    });
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(old))
    );
    if old != 0 {
        e.vcall(old, 0, &args![1u32]);
    }
    let mut i = 0u32;
    while i < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_8930, crate::dispatch::scene::array_size(e, crate::word_as(this)); registers this).u32() {
        let group = group_at(e, this, i);
        if group != 0 {
            engine_core::typed_call!(super::FAMILY, 0x0098_e990, super::group::init_load(e, Ptr::new(group), crate::word_as(buffer)));
        }
        i = i.wrapping_add(1);
    }
    let threat_map = e.mem.u32(me.wrapping_add(0x14));
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_5c40,
        super::combat_threat_map::init_load_game(
            e,
            crate::word_as(threat_map),
            crate::word_as(buffer)
        )
    );
}

// Typed from 0099cb70
pub fn sum_member_positions(e: &mut Engine, this: Ptr<CombatState>, points: u32) {
    let controller = state_controller(e, this);
    let group = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_b070,
        crate::forms::bgs_explosion::word_at_80(e, crate::word_as(controller))
    );
    let count = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005a_4320,
        crate::scripts::conditions_p2::fn_005a4320(e, crate::word_as(group))
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006c_ee30,
        crate::pathing::builder_arrays::reserve_spaces(
            e,
            crate::word_as(points),
            crate::word_as(count)
        )
    );
    e.with_stack(POINTS_FRAME, |e, frame| {
        let local = |k: u32| frame.addr() + POINTS_FRAME - k;
        let mut index = 0u32;
        while index < count {
            let member = engine_core::typed_call!(
                super::FAMILY,
                0x0096_8630,
                super::playercharacter_p4::fn_00968630(
                    e,
                    crate::word_as(group),
                    crate::word_as(index)
                )
            );
            let world = local(0x1c);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0097_ede0,
                crate::forms::actor_forms::bgsworldlocation_initialize_count(
                    e,
                    crate::word_as(world)
                )
            );
            let position = local(0x28);
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
            let three = constant_bits(e, THREE);
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0098_9140,
                crate::ai::combat_roster::advance_last_seen_time(
                    e,
                    crate::word_as(group),
                    crate::word_as(index),
                    crate::word_as(world),
                    crate::word_as(three)
                )
            ))
            .bool()
            {
                let source = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, world));
                crate::dispatch::copy_words(e, source, position, 3);
            } else {
                let source = e.vcall(member, 0x1f4, &args![]).u32();
                crate::dispatch::copy_words(e, source, position, 3);
            }
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0049_f210,
                crate::pathing::pathfind_array_entries::parent_space_node_add(
                    e,
                    crate::word_as(points),
                    crate::word_as(position)
                )
            );
            index += 1;
        }
    });
}

// Typed from 0099d030
/// The exe's thiscall takes seven stack words (`RET 0x1c`).
#[allow(clippy::too_many_arguments)]
pub fn find_available_cover(
    e: &mut Engine,
    this: Ptr<CombatState>,
    search_info: u32,
    cover: u32,
    location: u32,
    kind: u32,
    point: u32,
    radius: f32,
    flags: u32,
) -> bool {
    e.with_stack(COVERED_MOVE_FRAME, |e, frame| {
        let local = |k: u32| frame.addr() + COVERED_MOVE_FRAME - k;
        let unused = constant_bits(e, THOUSAND_TWENTY_FOUR);
        e.mem.set_u32(local(0x18), unused);
        let unused = constant_bits(e, TWO_THOUSAND_FORTY_EIGHT);
        e.mem.set_u32(local(0x130), unused);
        e.mem.set_u32(local(0x160), 200);
        let state_attacker = state_attacker(e, this);
        e.mem.set_u32(local(0x14), state_attacker);
        let target = target(e, this);
        e.mem.set_u32(local(0x164), target);
        let zero: f64 = e.global(ZERO_DOUBLE);
        let mut search_radius = if x87_load32(radius.to_bits()) == zero {
            constant_bits(e, TWO_HUNDRED_FIFTY_SIX)
        } else {
            x87_quiet_bits(radius.to_bits())
        };
        if kind == 6 {
            let base = setting_value_address(e, 0x011c_e618);
            let controller = state_controller(e, this);
            let source = engine_core::typed_call!(super::FAMILY, 0x0098_0070, super::fields::combatcontroller_read_u32_at_f4(e, crate::word_as(controller)));
            let value = engine_core::typed_call!(crate::animation::FAMILY, 0x0049_5460, crate::animation::transform::scale_of(e, crate::word_as(source)); registers source).f64();
            let hundred: f64 = e.global(HUNDRED_DOUBLE);
            let scale = x87_sub(1.0, x87_div(value, hundred));
            let high = setting_value_address(e, 0x011c_f6e8);
            let low = setting_value_address(e, 0x011c_e618);
            let span = x87_sub(x87_load32(e.mem.u32(high)), x87_m32(e.mem.u32(low)));
            search_radius = x87_store32(x87_add(x87_mul(span, scale), x87_m32(e.mem.u32(base))));
        }
        e.mem.set_u32(search_info.wrapping_add(0x30), 0);
        if e.mem.u32(cover.wrapping_add(0x68)) != 0 && kind == e.mem.u32(cover.wrapping_add(4)) {
            let flag = u32::from(e.mem.u8(cover.wrapping_add(0x75)));
            let size = x87_store32(engine_core::typed_call!(super::FAMILY, 0x008b_e1b0, super::actor_p6b::radius(e, crate::word_as(state_attacker)); registers state_attacker).f64());
            let controller = state_controller(e, this);
            let key = e.mem.u32(cover.wrapping_add(0x68));
            let manager: u32 = e.global(STATE_COMBAT_MANAGER);
            let cover_map = engine_core::typed_call!(super::FAMILY, 0x0096_11e0, super::actor_frame::word_at_18(e, crate::word_as(manager)));
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::ai::FAMILY, 0x0098_35d0, crate::ai::process_tasks::combatcovermap_test_lock_for_read(e, crate::word_as(cover_map), crate::word_as(key), crate::word_as(cover.wrapping_add(0x14)), crate::word_as(controller), crate::word_as(size), crate::word_as(cover.wrapping_add(0x70)), crate::word_as(1u32), crate::word_as(flag)))).bool()
            {
                return true;
            }
        }
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0048_3710, crate::dispatch::refs::nothing_1(e, crate::word_as(COVER_SEARCH_OBJECT)));
        let request = local(0x12c);
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_4a50, crate::pathing::covered_move::covered_move_new(e, crate::word_as(request)));
        {let parameters=args![this, request]; e.inline_helper().call(0x0099_d310,&parameters);};
        let start = local(0x15c);
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_cd70, crate::pathing::location::new_from_reference(e, crate::word_as(start), crate::word_as(state_attacker)));
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_3ac0, crate::pathing::pathfind_array_entries::set_origin(e, crate::word_as(request), crate::word_as(start)));
        let goal = local(0x18c);
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_ce10, crate::pathing::location::new_at_reference(e, crate::word_as(goal), crate::word_as(point), crate::word_as(state_attacker)));
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_1bc0, crate::pathing::pathfind_accessors::set_embedded_location(e, crate::word_as(request), crate::word_as(goal)));
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_30e0, crate::pathing::pathfind_cover::set_cover_search_info(e, crate::word_as(request), crate::word_as(search_info)));
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_3100, crate::pathing::pathfind_cover::set_cover_location(e, crate::word_as(request), crate::word_as(cover)));
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_61e0, crate::pathing::pathfind_cover_objects::set_avoid_node_array(e, crate::word_as(request), crate::word_as(flags)));
        engine_core::typed_call!(crate::interface::FAMILY, 0x0070_5b10, crate::interface::interface_cpp_p2::fn_00705b10(e, crate::word_as(request), crate::word_as(kind)));
        let found = typed_call!(crate::ai::FAMILY, 0x0099_d480, crate::ai::combat_decisions::choose_cover_candidate(e, request, f32::from_bits(x87_quiet_bits(search_radius)), 0));
        e.mem.set_u8(local(0x131), u8::from(found));
        if found {
            let result = engine_core::typed_call!(crate::sky::FAMILY, 0x0063_77e0, crate::sky::precipitation::member_at_c8(e, crate::word_as(request))).addr();
            engine_core::typed_call!(super::FAMILY, 0x0099_b8b0, super::lifecycle::combatstate_set_location(e, crate::word_as(Ptr::<()>::new(location)), crate::word_as(result), 0u32));
        }
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_3120, crate::pathing::pathfind_cover::clear_cover(e, crate::word_as(request)));
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0048_3710, crate::dispatch::refs::nothing_1(e, crate::word_as(COVER_SEARCH_OBJECT)));
        engine_core::typed_call!(crate::forms::FAMILY, 0x004f_f7e0, crate::forms::fields::write_save_game_vtable(e, crate::word_as(goal)));
        engine_core::typed_call!(crate::forms::FAMILY, 0x004f_f7e0, crate::forms::fields::write_save_game_vtable(e, crate::word_as(start)));
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_4bf0, crate::pathing::covered_move::covered_move_dtor(e, crate::word_as(request)));
        found
    })
}

// Typed from 0099d480
pub fn choose_cover_candidate(
    e: &mut Engine,
    request: u32,
    radius: f32,
    keep_reservations: u8,
) -> bool {
    e.with_stack(COVER_SEARCH_FRAME_D480, |e, frame| {
        let local = |k: u32| frame.addr() + COVER_SEARCH_FRAME_D480 - k;
        let r = radius.to_bits();
        let cap_init = constant_bits(e, THOUSAND_TWENTY_FOUR);
        e.mem.set_u32(local(0x30), cap_init);
        let mut cap = constant_bits(e, TWO_THOUSAND_FORTY_EIGHT);
        e.mem.set_u32(local(0x4c), 200);
        let start = engine_core::typed_call!(crate::animation::FAMILY, 0x0048_d150, crate::animation::transform::rotate_of(e, crate::word_as(request))).addr();
        let goal = engine_core::typed_call!(crate::pathing::FAMILY, 0x006a_9540, crate::pathing::search::at_34(e, crate::word_as(request)));
        let pathing = engine_core::typed_call!(crate::pathing::FAMILY, 0x0069_e390, crate::pathing::search::first_word_at_94(e, crate::word_as(request)));
        let cover = engine_core::typed_call!(crate::pathing::FAMILY, 0x0068_efb0, crate::pathing::navmesh::info(e, crate::word_as(request)));
        let search_info = engine_core::typed_call!(crate::dispatch::FAMILY, 0x004f_8960, crate::dispatch::refs::word_108(e, crate::word_as(request)));
        let difference = local(0x2c);
        let start_point = {
            let arg0 = local(0x28c);
            engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_3420, crate::scripts::quest_commands::copy_position_words(e, crate::word_as(start), crate::word_as(arg0)); registers start, arg0)
        }.u32();
        let goal_point = {
            let arg0 = local(0x280);
            engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_3420, crate::scripts::quest_commands::copy_position_words(e, crate::word_as(goal), crate::word_as(arg0)); registers goal, arg0)
        }.u32();
        engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(goal_point), crate::word_as(difference), crate::word_as(start_point)));
        let squared = x87_store32(engine_core::typed_call!(crate::pathing::FAMILY, 0x004a_7290, crate::pathing::point::length_squared(e, crate::word_as(difference)); registers difference).f64());
        if x87_load32(squared) < x87_mul(x87_load32(r), x87_m32(r)) {
            return false;
        }
        let length_slot = local(0x5c);
        e.mem.set_u32(length_slot, 0);
        let path_ok = engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_5490, crate::pathing::pathfind_paths::fn_006d5490(e, crate::word_as(start), crate::word_as(goal), crate::word_as(pathing), crate::word_as(length_slot), engine_core::Ptr::new(0)); registers start, goal, pathing, length_slot, 0u32)
            .u8();
        let mut factor = 1.0f32.to_bits();
        if engine_core::typed_call!(crate::interface::FAMILY, 0x0070_58c0, crate::interface::interface_cpp::fn_007058c0(e, crate::word_as(request))) == 6 {
            factor = constant_bits(e, THREE);
        }
        let two: f64 = e.global(TWO_DOUBLE);
        let length = e.mem.u32(length_slot);
        let goal_budget = x87_store32(x87_sub(x87_m32(length), x87_div(x87_load32(r), two)));
        let total_budget = x87_store32(x87_add(
            x87_mul(x87_load32(r), x87_m32(factor)),
            x87_m32(length),
        ));
        if x87_load32(cap) > x87_load32(length) {
            cap = x87_quiet_bits(length);
        }
        let distance = x87_store32(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_7910, crate::cell_refs::tes::ni_point3_unitize_get_length(e, crate::word_as(difference)); registers difference).f64());
        let half = x87_store32(x87_div(x87_load32(distance), two));
        if x87_load32(cap) > x87_load32(half) {
            cap = x87_quiet_bits(half);
        }
        let nine_tenths: f64 = e.global(NINE_TENTHS_DOUBLE);
        let reach = x87_store32(x87_mul(x87_load32(cap), nine_tenths));
        let scaled = e
            .call(
                0x0045_bb20,
                &args![difference, local(0x2a4), x87_quiet_bits(reach)],
            )
            .u32();
        let centre = local(0x18);
        let from = {
            let arg0 = local(0x298);
            engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_3420, crate::scripts::quest_commands::copy_position_words(e, crate::word_as(start), crate::word_as(arg0)); registers start, arg0)
        }.u32();
        engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9e90, crate::pathing::point::add(e, crate::word_as(from), crate::word_as(centre), crate::word_as(scaled)));
        let centre_location = local(0x84);
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_d0d0, crate::pathing::location::new_from_location(e, crate::word_as(centre_location), crate::word_as(centre), crate::word_as(start)));
        let goal_point = local(0x44);
        engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_3420, crate::scripts::quest_commands::copy_position_words(e, crate::word_as(goal), crate::word_as(goal_point)); registers goal, goal_point);
        let mut preferred = 0u8;
        if (engine_core::typed_call!(super::FAMILY, 0x008d_8660, super::fields::middle_high_process_get_idle_done_once(e, crate::word_as(request))) != 0) {
            let source = engine_core::typed_call!(super::FAMILY, 0x0092_3000, super::actor_step::member_at_d4(e, crate::word_as(request)));
            crate::dispatch::copy_words(e,source,goal_point,3);
            preferred = 1;
        }
        let cover_request = local(0x17c);
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_4080, crate::pathing::cover_request::cover_request_new(e, crate::word_as(cover_request)));
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_3ac0, crate::pathing::pathfind_array_entries::set_origin(e, crate::word_as(cover_request), crate::word_as(centre_location)));
        let start_point = {
            let arg0 = local(0x2b0);
            engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_3420, crate::scripts::quest_commands::copy_position_words(e, crate::word_as(start), crate::word_as(arg0)); registers start, arg0)
        }.u32();
        {let parameters=args![Ptr::<()>::new(cover_request), Ptr::<()>::new(start_point)]; e.inline_helper().call(0x0099_e010,&parameters);};
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_ad40, crate::pathing::pathfind_misc::copy_point_to_b0(e, crate::word_as(cover_request), crate::word_as(goal_point)));
        let inner = x87_quiet_bits(e.mem.u32(local(0x30)));
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_4340, crate::pathing::cover_request::set_max_height_change(e, crate::word_as(cover_request), crate::word_as(inner)));
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_4320, crate::pathing::cover_request::set_max_cover_distance(e, crate::word_as(cover_request), crate::word_as(x87_quiet_bits(cap))));
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_30d0, crate::magic::alchemy_item::set_consumption_sound(e, crate::word_as(cover_request), 0xc8u32));
        let value = x87_store32(engine_core::typed_call!(crate::forms::FAMILY, 0x0048_ee50, crate::forms::component_parts::float_at_b8(e, crate::word_as(request)); registers request).f64());
        engine_core::typed_call!(crate::forms::FAMILY, 0x0051_b840, crate::forms::fallout_shared::set_float_6c(e, crate::word_as(cover_request), crate::word_as(value)));
        let value = engine_core::typed_call!(super::FAMILY, 0x0099_e040, super::fields::combatstate_read_f32_at_bc(e, crate::word_as(Ptr::<()>::new(request))))
            .to_bits();
        engine_core::typed_call!(crate::forms::FAMILY, 0x0050_76c0, crate::forms::unplaced_a_004::set_float_c0(e, crate::word_as(cover_request), crate::word_as(value)));
        let value = f64::from(
            engine_core::typed_call!(super::FAMILY, 0x0099_e040, super::fields::combatstate_read_f32_at_bc(e, crate::word_as(Ptr::<()>::new(request)))),
        );
        let zero: f64 = e.global(ZERO_DOUBLE);
        let non_zero = u32::from(value != zero);
        engine_core::typed_call!(crate::animation::FAMILY, 0x008e_eaa0, crate::animation::bs_group::animation_skip_update(e, crate::word_as(cover_request), crate::word_as(non_zero)); words cover_request, non_zero);
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_43e0, crate::pathing::cover_request::set_hide_cover(e, crate::word_as(cover_request), 1u8); words cover_request, 1u32);
        if preferred != 0 {
            engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_4360, crate::pathing::cover_request::set_find_both_sides(e, crate::word_as(cover_request), 1u8); words cover_request, 1u32);
        }
        let kind = engine_core::typed_call!(crate::interface::FAMILY, 0x0070_58c0, crate::interface::interface_cpp::fn_007058c0(e, crate::word_as(request)));
        e.mem.set_u32(cover + 4, kind);
        crate::dispatch::copy_words(e,goal_point,cover + 8,3);
        let now = game_time_bits(e);
        let stamp = local(0x2b4);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_5de0, crate::cell_refs::methods::extradataobjects_construct(e, crate::word_as(stamp), crate::word_as(now)));
        let stamp = e.mem.u32(stamp);
        e.mem.set_u32(search_info + 0x1c, stamp);
        crate::dispatch::copy_words(e,centre,search_info + 0xc,3);
        e.mem.set_u32(search_info + 0x18, x87_quiet_bits(cap));
        crate::dispatch::copy_words(e,cover + 8,search_info,3);
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_bde0, crate::pathing::arrays::clear_54(e, crate::word_as(search_info + 0x20), 0u8); words search_info + 0x20, 0u32);
        let filled = e
            .call(0x006d_62e0, &args![cover_request, search_info + 0x20])
            .u32();
        if filled != 0 {
            if keep_reservations == 0 {
                let manager: u32 = e.global(STATE_COMBAT_MANAGER);
                let cover_map = engine_core::typed_call!(super::FAMILY, 0x0096_11e0, super::actor_frame::word_at_18(e, crate::word_as(manager)));
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x0099_c210, crate::dispatch::forward::combatstate_forward_to_member(e, crate::word_as(cover_map)));
            }
            let check = CandidateCheck {
                request,
                start,
                goal,
                pathing,
                cover,
                radius: r,
                goal_budget,
                total_budget,
                path_ok,
                preferred,
            };
            let mut index = 0u32;
            while index
                < typed_call!(
                    leaf::FAMILY,
                    0x0044_ddc0,
                    leaf::word_at_8(e, search_info + 0x20)
                )
            {
                let candidate = e
                    .call(ELEMENT_TARGET, &args![search_info + 0x20, index])
                    .u32();
                if check_cover_candidate(e, &check, frame, candidate) {
                    engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_ad70, crate::pathing::pathfind_solvers_a::request_base_destruct(e, crate::word_as(cover_request)));
                    engine_core::typed_call!(crate::forms::FAMILY, 0x004f_f7e0, crate::forms::fields::write_save_game_vtable(e, crate::word_as(centre_location)));
                    return true;
                }
                index += 1;
            }
            if keep_reservations == 0 {
                let manager: u32 = e.global(STATE_COMBAT_MANAGER);
                let cover_map = engine_core::typed_call!(super::FAMILY, 0x0096_11e0, super::actor_frame::word_at_18(e, crate::word_as(manager)));
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x0099_5890, crate::dispatch::forward::combatplanner_forward_to_member_2(e, crate::word_as(cover_map)));
            }
        }
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_ad70, crate::pathing::pathfind_solvers_a::request_base_destruct(e, crate::word_as(cover_request)));
        engine_core::typed_call!(crate::forms::FAMILY, 0x004f_f7e0, crate::forms::fields::write_save_game_vtable(e, crate::word_as(centre_location)));
        false
    })
}

// Typed from 009a03d0
pub fn combat_state_clear_cover_location(
    e: &mut Engine,
    this: Ptr<CombatState>,
    mark_unreachable: u8,
) {
    clear_cover_location_at(e, this, CombatState::pCoverLocation, mark_unreachable);
}

// Typed from 009a0470
pub fn combat_state_clear_secondary_cover_location(
    e: &mut Engine,
    this: Ptr<CombatState>,
    mark_unreachable: u8,
) {
    clear_cover_location_at(
        e,
        this,
        CombatState::pSecondaryCoverLocation,
        mark_unreachable,
    );
}

// Typed from 009a06c0
pub fn combat_state_set_combat_item(
    e: &mut Engine,
    this: Ptr<CombatState>,
    index: u32,
    item: u32,
    value: u32,
) {
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_1340,
        super::components::combatcontroller_update_operator_delete(
            e,
            crate::word_as(this),
            crate::word_as(index)
        )
    );
    if item == 0 {
        return;
    }
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 8u32)
    )
    .addr();
    let record = if block != 0 {
        engine_core::typed_call!(
            super::FAMILY,
            0x0096_a2d0,
            super::playercharacter_p4::fn_0096a2d0(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    let slot = member(this, 0x190).wrapping_add(index.wrapping_mul(4));
    e.mem.set_u32(slot, record);
    let record = e.mem.u32(slot);
    e.mem.set_u32(record, item);
    let record = e.mem.u32(slot);
    e.mem.set_u32(record + 4, value);
    if item != 0 {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_4db0, crate::cell_refs::refr_lifecycle::set_targeted(e, crate::word_as(item), 1u8); words item, 1u32);
    }
}

// Typed from 009a0790
pub fn combat_state_set_location_target_ref(
    e: &mut Engine,
    this: Ptr<CombatState>,
    reference: u32,
    kind: u8,
    minimum: f32,
    maximum: f32,
) {
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_0a40,
        super::lifecycle::combatstate_update_operator_delete_2(e, crate::word_as(this))
    );
    if reference == 0 {
        return;
    }
    new_location_target(e, this, kind, reference);
    e.with_stack(0x10, |e, world| {
        let source = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5650,
            crate::cell_refs::operations::tes_object_refr_get_world_location(
                e,
                crate::word_as(reference),
                crate::word_as(world)
            )
        )
        .addr();
        let to = location_target(e, this).addr() + 8;
        crate::dispatch::copy_words(e, source, to, 4);
    });
    set_location_target_distances(e, this, minimum, maximum);
}

// Typed from 009a17a0
pub fn save_combat_state(e: &mut Engine, this: Ptr<CombatState>, buffer: u32) {
    let me = this.addr();
    let data = |e: &mut Engine, off: u32, size: u32| {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(me.wrapping_add(off)),
                crate::word_as(size),
                0u32
            )
        );
    };
    let form = |e: &mut Engine, word: u32| {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5df0,
            crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(word), 0u32)
        );
    };
    data(e, 0, 1);
    data(e, 4, 4);
    for index in 0u32..6 {
        let weapon = e.mem.u32(me + 0xc + 4 * index);
        form(e, weapon);
    }
    let weapons = me.wrapping_add(0x24);
    let count = saved_count(e, weapons);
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
        let element = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_7ad0,
            crate::pathing::search::element(e, crate::word_as(weapons), crate::word_as(index))
        );
        let weapon = e.mem.u32(element);
        form(e, weapon);
    }
    let embedded = e.get(this, CombatState::pCurrentEmbeddedWeapon);
    form(e, embedded);
    data(e, 0x38, 4);
    for index in 0u32..7 {
        data(e, 0x3c + 4 * index, 4);
    }
    for off in [0x58u32, 0x5c, 0x64, 0x68, 0x6c] {
        data(e, off, 4);
    }
    for off in 0x70u32..0x78 {
        data(e, off, 1);
    }
    let explosion = e.get(this, CombatState::pExplosiveProjectileBlocked);
    form(e, explosion);
    data(e, 0x7c, 4);
    data(e, 0x80, 4);
    data(e, 0x84, 0xc);
    data(e, 0x90, 4);
    data(e, 0xc8, 1);
    data(e, 0xc9, 1);
    data(e, 0xcc, 4);
    data(e, 0xd0, 4);
    data(e, 0xd4, 4);
    data(e, 0x8, 4);
    data(e, 0xd8, 1);
    let door = e.get(this, CombatState::iLastFleeDoor);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5db0,
        crate::save::refs::save_numeric_form_id(
            e,
            crate::word_as(buffer),
            crate::word_as(door),
            0u32
        )
    );
    for off in [0x94u32, 0x98, 0x9c, 0xa0, 0xa4] {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_5f90,
            crate::ai::combat_procedures::combat_time_stamp_save_game(
                e,
                crate::word_as(me + off),
                crate::word_as(buffer)
            )
        );
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5eb0,
        crate::ai::combat_procedures::combat_timer_save_game(
            e,
            crate::word_as(me + 0xa8),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5eb0,
        crate::ai::combat_procedures::combat_timer_save_game(
            e,
            crate::word_as(me + 0xb0),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5f90,
        crate::ai::combat_procedures::combat_time_stamp_save_game(
            e,
            crate::word_as(me + 0xc0),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5eb0,
        crate::ai::combat_procedures::combat_timer_save_game(
            e,
            crate::word_as(me + 0xb8),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5f90,
        crate::ai::combat_procedures::combat_time_stamp_save_game(
            e,
            crate::word_as(me + 0xe0),
            crate::word_as(buffer)
        )
    );
    e.with_stack(4, |e, flags| {
        let mut parts = 0u8;
        if e.get(this, CombatState::pCoverLocation) != 0 {
            parts |= 1;
        }
        if search_stamped(e, me + 0x108) {
            parts |= 2;
        }
        if e.get(this, CombatState::pSecondaryCoverLocation) != 0 {
            parts |= 4;
        }
        if search_stamped(e, me + 0x144) {
            parts |= 8;
        }
        if e.get(this, CombatState::pCombatLocation) != 0 {
            parts |= 0x10;
        }
        if e.get(this, CombatState::pLocationTarget) != 0 {
            parts |= 0x20;
        }
        e.mem.set_u8(flags.addr(), parts);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(flags),
                1u32,
                0u32
            )
        );
    });
    let cover = e.get(this, CombatState::pCoverLocation);
    if cover != 0 {
        {
            let parameters = args![Ptr::<()>::new(cover), buffer];
            e.inline_helper().call(0x009a_2de0, &parameters);
        };
    }
    let cover = e.get(this, CombatState::pSecondaryCoverLocation);
    if cover != 0 {
        {
            let parameters = args![Ptr::<()>::new(cover), buffer];
            e.inline_helper().call(0x009a_2de0, &parameters);
        };
    }
    let location = e.get(this, CombatState::pCombatLocation);
    if location != 0 {
        {
            let parameters = args![Ptr::<()>::new(location), buffer];
            e.inline_helper().call(0x009a_2bf0, &parameters);
        };
    }
    let target = e.get(this, CombatState::pLocationTarget);
    if target != 0 {
        engine_core::typed_call!(
            super::FAMILY,
            0x009a_3130,
            super::lifecycle::combatstate_invoke_save_data_2(
                e,
                crate::word_as(Ptr::<()>::new(target)),
                crate::word_as(buffer)
            )
        );
    }
    if search_stamped(e, me + 0x108) {
        {
            let parameters = args![this.at(CombatState::CoverSearchInfo), buffer];
            e.inline_helper().call(0x009a_2f50, &parameters);
        };
    }
    if search_stamped(e, me + 0x144) {
        {
            let parameters = args![this.at(CombatState::SecondaryCoverSearchInfo), buffer];
            e.inline_helper().call(0x009a_2f50, &parameters);
        };
    }
    let array = me.wrapping_add(0x164);
    let count = saved_count(e, array);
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
        let entry = engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0084_4160,
            crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_query_array_element(
                e,
                crate::word_as(array),
                crate::word_as(index)
            )
        );
        engine_core::typed_call!(
            super::FAMILY,
            0x009a_2d20,
            super::lifecycle::combatstate_invoke_save_data(
                e,
                crate::word_as(Ptr::<()>::new(entry)),
                crate::word_as(buffer)
            )
        );
    }
    let array = me.wrapping_add(0x174);
    let count = saved_count(e, array);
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
        let entry = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006d_ad90,
            crate::pathing::search::entry_14_of(e, crate::word_as(array), crate::word_as(index))
        );
        engine_core::typed_call!(
            super::FAMILY,
            0x009a_2d80,
            super::lifecycle::combatstate_invoke_world_location_save(
                e,
                crate::word_as(Ptr::<()>::new(entry)),
                crate::word_as(buffer)
            )
        );
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5f90,
        crate::ai::combat_procedures::combat_time_stamp_save_game(
            e,
            crate::word_as(me + 0x184),
            crate::word_as(buffer)
        )
    );
    data(e, 0x188, 1);
    e.with_stack(4, |e, flags| {
        let mut present = 0u8;
        for index in 0u32..5 {
            if e.mem.u32(me + 0x190 + 4 * index) != 0 {
                present |= 1u8 << index;
            }
        }
        e.mem.set_u8(flags.addr(), present);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(flags),
                1u32,
                0u32
            )
        );
    });
    for index in 0u32..5 {
        let record = e.mem.u32(me + 0x190 + 4 * index);
        if record != 0 {
            let item = e.mem.u32(record);
            form(e, item);
            let record = e.mem.u32(me + 0x190 + 4 * index);
            let value = e.mem.u32(record + 4);
            form(e, value);
        }
    }
    for index in 0u32..2 {
        let item = e.mem.u32(me + 0x1a4 + 4 * index);
        form(e, item);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_5eb0,
            crate::ai::combat_procedures::combat_timer_save_game(
                e,
                crate::word_as(me + 0x1ac + 8 * index),
                crate::word_as(buffer)
            )
        );
    }
    data(e, 0x1bc, 4);
    let last = e.get(this, CombatState::pLastTarget);
    form(e, last);
    data(e, 0x1c8, 1);
    data(e, 0x228, 4);
    for off in TRAILING_TIMERS {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_5eb0,
            crate::ai::combat_procedures::combat_timer_save_game(
                e,
                crate::word_as(me + off),
                crate::word_as(buffer)
            )
        );
    }
}

// Typed from 009a2040
pub fn load_combat_state(e: &mut Engine, this: Ptr<CombatState>, buffer: u32) {
    let me = this.addr();
    let data = |e: &mut Engine, off: u32, size: u32| {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(me.wrapping_add(off)),
                crate::word_as(size)
            )
        );
    };
    data(e, 0, 1);
    data(e, 4, 4);
    if e.get(this, CombatState::iLocationUnreachable) == -1 {
        e.set(this, CombatState::iLocationUnreachable, 0);
    }
    for index in 0u32..6 {
        let weapon = load_form(e, buffer, TES_OBJECT_WEAP_TYPE);
        e.mem.set_u32(me + 0xc + 4 * index, weapon);
    }
    let count = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4a60,
        crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x006f_2290,
        super::process_tasks::bs_simple_array_tes_object_weap_set_size(
            e,
            this.at(CombatState::EmbeddedWeaponsArray).cast(),
            count,
            1u8
        )
    );
    for index in 0..count {
        let element = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_7ad0,
            crate::pathing::search::element(e, crate::word_as(me + 0x24), crate::word_as(index))
        );
        let weapon = load_form(e, buffer, TES_OBJECT_WEAP_TYPE);
        e.mem.set_u32(element, weapon);
    }
    let weapon = load_form(e, buffer, TES_OBJECT_WEAP_TYPE);
    e.set(this, CombatState::pCurrentEmbeddedWeapon, weapon);
    data(e, 0x38, 4);
    for index in 0u32..7 {
        data(e, 0x3c + 4 * index, 4);
    }
    for off in [0x58u32, 0x5c, 0x64, 0x68, 0x6c] {
        data(e, off, 4);
    }
    for off in 0x70u32..0x78 {
        data(e, off, 1);
    }
    let explosion = load_form(e, buffer, BGS_EXPLOSION_TYPE);
    e.set(this, CombatState::pExplosiveProjectileBlocked, explosion);
    data(e, 0x7c, 4);
    data(e, 0x80, 4);
    data(e, 0x84, 0xc);
    data(e, 0x90, 4);
    data(e, 0xc8, 1);
    data(e, 0xc9, 1);
    data(e, 0xcc, 4);
    data(e, 0xd0, 4);
    data(e, 0xd4, 4);
    data(e, 0x8, 4);
    data(e, 0xd8, 1);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(me + 0xdc)
        )
    );
    for off in [0x94u32, 0x98, 0x9c, 0xa0, 0xa4] {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_5ff0,
            crate::ai::combat_procedures::combat_time_stamp_load_game(
                e,
                crate::word_as(me + off),
                crate::word_as(buffer)
            )
        );
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5f20,
        crate::ai::combat_procedures::combat_timer_load_game(
            e,
            crate::word_as(me + 0xa8),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5f20,
        crate::ai::combat_procedures::combat_timer_load_game(
            e,
            crate::word_as(me + 0xb0),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5ff0,
        crate::ai::combat_procedures::combat_time_stamp_load_game(
            e,
            crate::word_as(me + 0xc0),
            crate::word_as(buffer)
        )
    );
    if e.vcall(buffer, 0x0, &args![]).u8() >= 0x14 {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_5f20,
            crate::ai::combat_procedures::combat_timer_load_game(
                e,
                crate::word_as(me + 0xb8),
                crate::word_as(buffer)
            )
        );
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_5ff0,
            crate::ai::combat_procedures::combat_time_stamp_load_game(
                e,
                crate::word_as(me + 0xe0),
                crate::word_as(buffer)
            )
        );
    }
    let parts = e.with_stack(4, |e, flags| {
        e.mem.set_u8(flags.addr(), 0);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(flags),
                1u32
            )
        );
        e.mem.u8(flags.addr())
    });
    if parts & 1 != 0 {
        load_cover_location(e, this, CombatState::pCoverLocation, buffer);
    }
    if parts & 4 != 0 {
        load_cover_location(e, this, CombatState::pSecondaryCoverLocation, buffer);
    }
    if parts & 0x10 != 0 {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x20u32)
        )
        .addr();
        let location = if block != 0 {
            engine_core::typed_call!(
                super::FAMILY,
                0x0097_ee20,
                super::methods::bgs_world_location_initialize(
                    e,
                    crate::word_as(Ptr::<()>::new(block))
                )
            )
            .addr()
        } else {
            0
        };
        e.set(this, CombatState::pCombatLocation, location);
        let location = e.get(this, CombatState::pCombatLocation);
        {
            let parameters = args![Ptr::<()>::new(location), buffer];
            e.inline_helper().call(0x009a_2c60, &parameters);
        };
    }
    if parts & 0x20 != 0 {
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
        let target = e.get(this, CombatState::pLocationTarget);
        engine_core::typed_call!(
            super::FAMILY,
            0x009a_31b0,
            super::lifecycle::combatstate_invoke_load_data_2(
                e,
                crate::word_as(Ptr::<()>::new(target)),
                crate::word_as(buffer)
            )
        );
    }
    if parts & 2 != 0 {
        {
            let parameters = args![this.at(CombatState::CoverSearchInfo), buffer];
            e.inline_helper().call(0x009a_3050, &parameters);
        };
    }
    if parts & 8 != 0 {
        {
            let parameters = args![this.at(CombatState::SecondaryCoverSearchInfo), buffer];
            e.inline_helper().call(0x009a_3050, &parameters);
        };
    }
    let count = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4a60,
        crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
    );
    {
        let parameters = args![Ptr::<()>::new(me + 0x164), count, 1];
        e.inline_helper().call(0x009a_3480, &parameters);
    };
    for index in 0..count {
        let entry = engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0084_4160,
            crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_query_array_element(
                e,
                crate::word_as(me + 0x164),
                crate::word_as(index)
            )
        );
        engine_core::typed_call!(
            super::FAMILY,
            0x009a_2d50,
            super::lifecycle::combatstate_invoke_load_data(
                e,
                crate::word_as(Ptr::<()>::new(entry)),
                crate::word_as(buffer)
            )
        );
    }
    let count = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4a60,
        crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
    );
    {
        let parameters = args![Ptr::<()>::new(me + 0x174), count, 1];
        e.inline_helper().call(0x009a_3610, &parameters);
    };
    for index in 0..count {
        let entry = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006d_ad90,
            crate::pathing::search::entry_14_of(
                e,
                crate::word_as(me + 0x174),
                crate::word_as(index)
            )
        );
        engine_core::typed_call!(
            super::FAMILY,
            0x009a_2db0,
            super::lifecycle::combatstate_invoke_world_location_load(
                e,
                crate::word_as(Ptr::<()>::new(entry)),
                crate::word_as(buffer)
            )
        );
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5ff0,
        crate::ai::combat_procedures::combat_time_stamp_load_game(
            e,
            crate::word_as(me + 0x184),
            crate::word_as(buffer)
        )
    );
    data(e, 0x188, 1);
    let present = e.with_stack(4, |e, flags| {
        e.mem.set_u8(flags.addr(), 0);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(flags),
                1u32
            )
        );
        e.mem.u8(flags.addr())
    });
    for index in 0u32..5 {
        if u32::from(present) & (1u32 << index) == 0 {
            continue;
        }
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 8u32)
        )
        .addr();
        let record = if block != 0 {
            engine_core::typed_call!(
                super::FAMILY,
                0x0096_a2d0,
                super::playercharacter_p4::fn_0096a2d0(e, crate::word_as(block))
            )
            .addr()
        } else {
            0
        };
        let slot = me + 0x190 + 4 * index;
        e.mem.set_u32(slot, record);
        let record = e.mem.u32(slot);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_48e0,
            crate::save::load_game_buffer::load_form_id_into(
                e,
                crate::word_as(buffer),
                crate::word_as(record)
            )
        );
        let value = load_form(e, buffer, TES_BOUND_OBJECT_TYPE);
        let record = e.mem.u32(slot);
        e.mem.set_u32(record + 4, value);
    }
    for index in 0u32..2 {
        let item = load_form(e, buffer, TES_BOUND_OBJECT_TYPE);
        e.mem.set_u32(me + 0x1a4 + 4 * index, item);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_5f20,
            crate::ai::combat_procedures::combat_timer_load_game(
                e,
                crate::word_as(me + 0x1ac + 8 * index),
                crate::word_as(buffer)
            )
        );
    }
    data(e, 0x1bc, 4);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(me + 0x1c0)
        )
    );
    data(e, 0x1c8, 1);
    if e.vcall(buffer, 0x0, &args![]).u8() >= 0xf {
        data(e, 0x228, 4);
    }
    for off in TRAILING_TIMERS {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_5f20,
            crate::ai::combat_procedures::combat_timer_load_game(
                e,
                crate::word_as(me + off),
                crate::word_as(buffer)
            )
        );
    }
}

// Typed from 009ef560
pub fn dialogue_save_size(e: &mut Engine, this: Ptr) -> u16 {
    let mut size = 0u16;
    size = size.wrapping_add(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_8fd0,
        crate::forms::package_save::save_size(e, crate::word_as(this))
    ));
    let start = size;
    let manager = save_load_game(e);
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_2110,
        crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(
            e,
            crate::word_as(manager)
        )
    ))
    .bool()
    {
        size = size.wrapping_add(4);
        size = size.wrapping_add(2);
    }
    size = size.wrapping_add(4);
    let manager = save_load_game(e);
    if engine_core::typed_call!(
        super::FAMILY,
        0x008d_f040,
        super::fields::highprocess_read_u8_at_80(e, crate::word_as(manager))
    ) >= 0x6a
    {
        size = size.wrapping_add(1);
    }
    size = size.wrapping_add(0x10);
    size = size.wrapping_add(2);
    let conversation = e.mem.u32(field(this, CONVERSATION));
    if conversation != 0 {
        size = size.wrapping_add(engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0083_bb30,
            crate::interface::conversation::fn_0083bb30(e, crate::word_as(conversation))
        ));
        size = size.wrapping_add(2);
        size = size.wrapping_add(2);
    }
    if logging(e) {
        let difference = (i32::from(size) - i32::from(start)) as u32;
        let manager = save_load_game(e);
        let record = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x004f_d3e0,
            crate::multibound::getters::world_space(e, crate::word_as(manager))
        );
        if record != 0 {
            let (id, name, _, flags) = logged_form(e, record);
            typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words 0x0101_2cb0u32, difference, id, name, flags, 0x1f4u32, DIALOGUE_SOURCE_FILE);
        } else {
            typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words 0x0101_2c78u32, difference, 0x1f4u32, DIALOGUE_SOURCE_FILE);
        }
    }
    size
}

// Typed from 009ef6e0
pub fn save_dialogue_legacy(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_9120,
        crate::forms::package_save::save_old(e, crate::word_as(this))
    );
    e.with_stack(0x48, |e, frame| {
        let ebp = frame.addr() + 0x48;
        let length = ebp - 0x18;
        e.mem.set_u16(length, 0);
        let mut block = 0u32;
        let manager = save_load_game(e);
        let mut start = engine_core::typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(manager)));
        if logging(e) {
            let manager = save_load_game(e);
            start = engine_core::typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(manager)));
        }
        let manager = save_load_game(e);
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0086_2110, crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(e, crate::word_as(manager)))).bool() {
            let header = ebp - 0x24;
            e.mem.set_u32(header, BLOCK_HEADER);
            engine_core::typed_call!(crate::forms::FAMILY, 0x0085_79b0, crate::forms::operations::tessaveloadgame_invoke_memcpy(e, crate::word_as(manager), crate::word_as(header), 4u32));
            let manager = save_load_game(e);
            block = engine_core::typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(manager)));
            let manager = save_load_game(e);
            engine_core::typed_call!(crate::forms::FAMILY, 0x0085_79b0, crate::forms::operations::tessaveloadgame_invoke_memcpy(e, crate::word_as(manager), crate::word_as(length), 2u32));
        }
        engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ce0, crate::forms::tesform::save_game_data_old(e, crate::word_as(this), crate::word_as(field(this, LISTEN_TIMER)), 4u32));
        let manager = save_load_game(e);
        if engine_core::typed_call!(super::FAMILY, 0x008d_f040, super::fields::highprocess_read_u8_at_80(e, crate::word_as(manager))) >= 0x6a {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ce0, crate::forms::tesform::save_game_data_old(e, crate::word_as(this), crate::word_as(field(this, WAITING_FOR_LIP_FILE)), 1u32));
        }
        for (offset, slot) in [
            (TALKING_ACTOR, ebp - 4),
            (ACTOR, ebp - 0x14),
            (TARGET_ACTOR, ebp - 0x20),
            (TOPIC, ebp - 0xc),
        ] {
            e.mem.set_u32(slot, 0);
            let form = e.mem.u32(field(this, offset));
            if form != 0 {
                let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
                e.mem.set_u32(slot, id);
            }
            engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4d20, crate::forms::tesform::save_numeric_id(e, crate::word_as(this), crate::word_as(slot), 4u32));
        }
        let count = ebp - 0x10;
        e.mem.set_u16(count, 0);
        let conversation = e.mem.u32(field(this, CONVERSATION));
        if conversation != 0 {
            let size = engine_core::typed_call!(crate::interface::FAMILY, 0x0083_bb30, crate::interface::conversation::fn_0083bb30(e, crate::word_as(conversation)));
            e.mem.set_u16(count, size);
        }
        let manager = save_load_game(e);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0085_79b0, crate::forms::operations::tessaveloadgame_invoke_memcpy(e, crate::word_as(manager), crate::word_as(count), 2u32));
        if e.mem.u16(count) != 0 {
            let conversation = e.mem.u32(field(this, CONVERSATION));
            engine_core::typed_call!(crate::interface::FAMILY, 0x0083_bc80, crate::interface::conversation::fn_0083bc80(e, crate::word_as(conversation)));
            let item_index = ebp - 0x2c;
            e.mem.set_u16(item_index, 0xffff);
            let item = e.mem.u32(field(this, CURRENT_ITEM));
            if item != 0 {
                let conversation = e.mem.u32(field(this, CONVERSATION));
                let index = engine_core::typed_call!(crate::interface::FAMILY, 0x0083_ba50, crate::interface::conversation::conversation_get_dialogue_item_index(e, crate::word_as(conversation), crate::word_as(item)));
                e.mem.set_u16(item_index, index);
            }
            engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ce0, crate::forms::tesform::save_game_data_old(e, crate::word_as(this), crate::word_as(item_index), 2u32));
            let response_index = ebp - 0x28;
            e.mem.set_u16(response_index, 0xffff);
            let item = e.mem.u32(field(this, CURRENT_ITEM));
            let response = e.mem.u32(field(this, CURRENT_RESPONSE));
            if item != 0 && response != 0 {
                let index = engine_core::typed_call!(crate::interface::FAMILY, 0x0083_c900, crate::interface::dialogue_item::dialogue_item_get_dialogue_response_index(e, crate::word_as(item), crate::word_as(response)));
                e.mem.set_u16(response_index, index);
            }
            engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ce0, crate::forms::tesform::save_game_data_old(e, crate::word_as(this), crate::word_as(response_index), 2u32));
        }
        if logging(e) {
            let manager = save_load_game(e);
            let now = engine_core::typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(manager)));
            let manager = save_load_game(e);
            let record = engine_core::typed_call!(crate::multibound::FAMILY, 0x004f_d3e0, crate::multibound::getters::world_space(e, crate::word_as(manager)));
            let difference = now.wrapping_sub(start);
            if record != 0 {
                let (id, name, _, flags) = logged_form(e, record);
                typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words 0x0101_53a0u32, difference, id, name, flags, 0x231u32, DIALOGUE_SOURCE_FILE);
            } else {
                typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words 0x0101_536cu32, difference, 0x231u32, DIALOGUE_SOURCE_FILE);
            }
        }
        let manager = save_load_game(e);
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0086_2110, crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(e, crate::word_as(manager)))).bool() {
            let manager = save_load_game(e);
            let now = engine_core::typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(manager)));
            if now > block.wrapping_add(0xffff) {
                e.call(PRINT, &args![0x0101_5318u32, DIALOGUE_SOURCE_FILE, 0x231u32]);
            }
            #[allow(clippy::cast_possible_truncation)] // A 16-bit store, as the exe's.
            e.mem.set_u16(block, now.wrapping_sub(block) as u16);
        }
    });
}

// Typed from 009efa50
pub fn dialogue_package_load_game(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_9340,
        crate::forms::package_save::load_old(e, crate::word_as(this))
    );
    e.with_stack(0x68, |e, frame| {
        let ebp = frame.addr() + 0x68;
        let length = ebp - 0x1c;
        e.mem.set_u16(length, 0);
        let mut start = 0u32;
        let manager = save_load_game(e);
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0086_2110,
            crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(
                e,
                crate::word_as(manager)
            )
        ))
        .bool()
        {
            let header = ebp - 0x28;
            let manager = save_load_game(e);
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
                let manager = save_load_game(e);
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
                            DIALOGUE_SOURCE_FILE,
                            0x239u32,
                            id,
                            name,
                            version,
                            flags
                        ],
                    );
                } else {
                    let manager = save_load_game(e);
                    let version = u32::from(engine_core::typed_call!(
                        super::FAMILY,
                        0x008d_f040,
                        super::fields::highprocess_read_u8_at_80(e, crate::word_as(manager))
                    ));
                    e.call(
                        PRINT,
                        &args![0x0101_56a8u32, DIALOGUE_SOURCE_FILE, 0x239u32, version],
                    );
                }
            }
            let manager = save_load_game(e);
            start = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(manager))
            );
            let manager = save_load_game(e);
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
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4d00,
            crate::forms::tesform::load_game_data_old(
                e,
                crate::word_as(this),
                crate::word_as(field(this, LISTEN_TIMER)),
                4u32
            )
        );
        let manager = save_load_game(e);
        if engine_core::typed_call!(
            super::FAMILY,
            0x008d_f040,
            super::fields::highprocess_read_u8_at_80(e, crate::word_as(manager))
        ) >= 0x6a
        {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4d00,
                crate::forms::tesform::load_game_data_old(
                    e,
                    crate::word_as(this),
                    crate::word_as(field(this, WAITING_FOR_LIP_FILE)),
                    1u32
                )
            );
        }
        for (slot, offset) in [
            (ebp - 0x10, TALKING_ACTOR),
            (ebp - 0x18, ACTOR),
            (ebp - 0x24, TARGET_ACTOR),
        ] {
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
        let topic = ebp - 0x14;
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4d40,
            crate::forms::tesform::load_numeric_id(
                e,
                crate::word_as(this),
                crate::word_as(topic),
                4u32
            )
        );
        let id = e.mem.u32(topic);
        let topic = cast_loaded(e, id, TYPE_TES_TOPIC);
        e.mem.set_u32(field(this, TOPIC), topic);
        let manager = save_load_game(e);
        if engine_core::typed_call!(
            super::FAMILY,
            0x008d_f040,
            super::fields::highprocess_read_u8_at_80(e, crate::word_as(manager))
        ) >= 0x20
        {
            let size = ebp - 0x34;
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4d00,
                crate::forms::tesform::load_game_data_old(
                    e,
                    crate::word_as(this),
                    crate::word_as(size),
                    2u32
                )
            );
            if e.mem.u16(size) != 0 {
                let block = engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, 0xcu32)
                )
                .addr();
                let conversation = if block != 0 {
                    engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x0083_b830,
                        crate::interface::conversation::conversation_conversation(
                            e,
                            crate::word_as(block)
                        )
                    )
                    .addr()
                } else {
                    0
                };
                e.mem.set_u32(field(this, CONVERSATION), conversation);
                let conversation = e.mem.u32(field(this, CONVERSATION));
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0083_bec0,
                    crate::interface::conversation::conversation_load_game(
                        e,
                        crate::word_as(conversation)
                    )
                );
                load_indexes(e, this, ebp - 0x3c, ebp - 0x38);
            }
        }
        let manager = save_load_game(e);
        if engine_core::typed_call!(
            super::FAMILY,
            0x008d_f040,
            super::fields::highprocess_read_u8_at_80(e, crate::word_as(manager))
        ) < 0x20
        {
            let word = ebp - 0x40;
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4d00,
                crate::forms::tesform::load_game_data_old(
                    e,
                    crate::word_as(this),
                    crate::word_as(word),
                    4u32
                )
            );
            let conversation = e.mem.u32(word);
            e.mem.set_u32(field(this, CONVERSATION), conversation);
            if conversation != 0 {
                for (slot, offset) in [(ebp - 0x48, CURRENT_ITEM), (ebp - 0x44, CURRENT_RESPONSE)] {
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0048_4d00,
                        crate::forms::tesform::load_game_data_old(
                            e,
                            crate::word_as(this),
                            crate::word_as(slot),
                            2u32
                        )
                    );
                    let index = e.mem.u16(slot) as i16;
                    e.mem.set_u32(field(this, offset), i32::from(index) as u32);
                }
            } else {
                e.mem.set_u32(field(this, CURRENT_ITEM), 0);
                e.mem.set_u32(field(this, CURRENT_RESPONSE), 0);
            }
        }
        let manager = save_load_game(e);
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0086_2110,
            crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(
                e,
                crate::word_as(manager)
            )
        ))
        .bool()
        {
            let length = e.mem.u16(length);
            check_load_block(e, start, length);
        }
    });
}

// Typed from 009eff60
pub fn dialogue_package_init_load_game(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_96c0,
        crate::forms::package_save::after_load(e, crate::word_as(this))
    );
    for offset in [TALKING_ACTOR, ACTOR, TARGET_ACTOR] {
        let id = e.mem.u32(field(this, offset));
        let actor = cast_loaded(e, id, DIALOGUE_TYPE_ACTOR);
        e.mem.set_u32(field(this, offset), actor);
    }
    let manager = save_load_game(e);
    if engine_core::typed_call!(
        super::FAMILY,
        0x008d_f040,
        super::fields::highprocess_read_u8_at_80(e, crate::word_as(manager))
    ) >= 0x20
    {
        let conversation = e.mem.u32(field(this, CONVERSATION));
        if conversation != 0 {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0083_c220,
                crate::interface::conversation::fn_0083c220(e, crate::word_as(conversation))
            );
        }
    }
    let manager = save_load_game(e);
    if engine_core::typed_call!(
        super::FAMILY,
        0x008d_f040,
        super::fields::highprocess_read_u8_at_80(e, crate::word_as(manager))
    ) >= 0x20
    {
        return;
    }
    let saved = e.mem.u32(field(this, CONVERSATION));
    let item_index = e.mem.u16(field(this, CURRENT_ITEM));
    let response_index = e.mem.u16(field(this, CURRENT_RESPONSE));
    if saved == 0 {
        return;
    }
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0xcu32)
    )
    .addr();
    let conversation = if block != 0 {
        let actor = e.mem.u32(field(this, ACTOR));
        let target = e.mem.u32(field(this, TARGET_ACTOR));
        let topic = e.mem.u32(field(this, TOPIC));
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0083_b850,
            crate::interface::conversation::conversation_conversation_ov2(
                e,
                crate::word_as(block),
                crate::word_as(actor),
                crate::word_as(target),
                crate::word_as(topic)
            )
        )
        .addr()
    } else {
        0
    };
    e.mem.set_u32(field(this, CONVERSATION), conversation);
    if item_index as i16 != -1 {
        let conversation = e.mem.u32(field(this, CONVERSATION));
        let item = e
            .call(ITEM_BY_INDEX, &args![conversation, u32::from(item_index)])
            .u32();
        e.mem.set_u32(field(this, CURRENT_ITEM), item);
    } else {
        e.mem.set_u32(field(this, CURRENT_ITEM), 0);
    }
    let item = e.mem.u32(field(this, CURRENT_ITEM));
    if item != 0 && response_index as i16 != -1 {
        let response = e
            .call(RESPONSE_BY_INDEX, &args![item, u32::from(response_index)])
            .u32();
        e.mem.set_u32(field(this, CURRENT_RESPONSE), response);
    } else {
        e.mem.set_u32(field(this, CURRENT_RESPONSE), 0);
    }
    let conversation = e.mem.u32(field(this, CONVERSATION));
    let item = e.mem.u32(field(this, CURRENT_ITEM));
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0083_c8a0,
        crate::interface::dialogue_item::dialogue_item_set_current_response(
            e,
            crate::word_as(conversation),
            crate::word_as(item)
        )
    );
    let item = e.mem.u32(field(this, CURRENT_ITEM));
    let response = e.mem.u32(field(this, CURRENT_RESPONSE));
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0083_c8a0,
        crate::interface::dialogue_item::dialogue_item_set_current_response(
            e,
            crate::word_as(item),
            crate::word_as(response)
        )
    );
}

// Typed from 009f01d0
pub fn dialogue_package_save_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_97c0,
        crate::forms::package_save::save_game(e, crate::word_as(this), crate::word_as(buffer))
    );
    for offset in [
        TALKING_ACTOR,
        ACTOR,
        TARGET_ACTOR,
        TALKING_ACTIVATOR,
        GENERIC_SECOND_LOCATION,
        TOPIC,
    ] {
        let form = e.mem.u32(field(this, offset));
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5df0,
            crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(form), 0u32)
        );
    }
    for (offset, size) in [
        (LISTEN_TIMER, 4u32),
        (WAITING_FOR_LIP_FILE, 1),
        (ACTOR_HEAD_TRACK, 1),
        (CREATED_PACK, 1),
        (CONTINUE_MOVING, 1),
        (TARGET_CONTINUE_MOVING, 1),
        (TARGET_MOVE_TOWARD_STARTER, 1),
        (DO_NOT_CONTROL_TARGET_MOVEMENT, 1),
        (EMOTION, 4),
        (EMOTION_VALUE, 4),
        (USE_IDLE_MANAGER, 1),
        (SOUND_FILE, 1),
        (REACHED_AMBUSH_LOCATION, 1),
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
    e.with_stack(0xc, |e, frame| {
        let has_conversation = frame.addr();
        let item_index = has_conversation + 4;
        let response_index = has_conversation + 8;
        let conversation = e.mem.u32(field(this, CONVERSATION));
        e.mem.set_u8(has_conversation, u8::from(conversation != 0));
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(has_conversation),
                1u32,
                0u32
            )
        );
        if e.mem.u8(has_conversation) == 0 {
            return;
        }
        let conversation = e.mem.u32(field(this, CONVERSATION));
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0083_c270,
            crate::interface::conversation::conversation_save_game(
                e,
                crate::word_as(conversation),
                crate::word_as(buffer)
            )
        );
        let item = e.mem.u32(field(this, CURRENT_ITEM));
        let index = if item != 0 {
            let conversation = e.mem.u32(field(this, CONVERSATION));
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0083_ba50,
                crate::interface::conversation::conversation_get_dialogue_item_index(
                    e,
                    crate::word_as(conversation),
                    crate::word_as(item)
                )
            )
        } else {
            0xffff
        };
        e.mem.set_u16(item_index, index);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(item_index),
                2u32,
                0u32
            )
        );
        let item = e.mem.u32(field(this, CURRENT_ITEM));
        let response = e.mem.u32(field(this, CURRENT_RESPONSE));
        let index = if item != 0 && response != 0 {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0083_c900,
                crate::interface::dialogue_item::dialogue_item_get_dialogue_response_index(
                    e,
                    crate::word_as(item),
                    crate::word_as(response)
                )
            )
        } else {
            0xffff
        };
        e.mem.set_u16(response_index, index);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(response_index),
                2u32,
                0u32
            )
        );
    });
}

// Typed from 009f0460
pub fn dialogue_package_load_game_ov2(e: &mut Engine, this: Ptr, buffer: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_98c0,
        crate::forms::package_save::load_game(e, crate::word_as(this), crate::word_as(buffer))
    );
    for offset in [
        TALKING_ACTOR,
        ACTOR,
        TARGET_ACTOR,
        TALKING_ACTIVATOR,
        GENERIC_SECOND_LOCATION,
    ] {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_48e0,
            crate::save::load_game_buffer::load_form_id_into(
                e,
                crate::word_as(buffer),
                crate::word_as(field(this, offset))
            )
        );
    }
    let id = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48a0,
        crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer))
    );
    let topic = cast_loaded(e, id, TYPE_TES_TOPIC);
    e.mem.set_u32(field(this, TOPIC), topic);
    for (offset, size) in [
        (LISTEN_TIMER, 4u32),
        (WAITING_FOR_LIP_FILE, 1),
        (ACTOR_HEAD_TRACK, 1),
        (CREATED_PACK, 1),
        (CONTINUE_MOVING, 1),
        (TARGET_CONTINUE_MOVING, 1),
        (TARGET_MOVE_TOWARD_STARTER, 1),
        (DO_NOT_CONTROL_TARGET_MOVEMENT, 1),
        (EMOTION, 4),
        (EMOTION_VALUE, 4),
        (USE_IDLE_MANAGER, 1),
        (SOUND_FILE, 1),
    ] {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(field(this, offset)),
                crate::word_as(size)
            )
        );
    }
    if i32::from(e.vcall(buffer.addr(), 0, &args![]).u8()) >= 3 {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(field(this, REACHED_AMBUSH_LOCATION)),
                1u32
            )
        );
    }
    e.with_stack(0xc, |e, frame| {
        let flag = frame.addr();
        e.mem.set_u8(flag, 0);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(flag),
                1u32
            )
        );
        if e.mem.u8(flag) == 0 {
            return;
        }
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0xcu32)
        )
        .addr();
        let conversation = if block != 0 {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0083_b830,
                crate::interface::conversation::conversation_conversation(e, crate::word_as(block))
            )
            .addr()
        } else {
            0
        };
        e.mem.set_u32(field(this, CONVERSATION), conversation);
        let conversation = e.mem.u32(field(this, CONVERSATION));
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0083_c330,
            crate::interface::conversation::conversation_load_game_ov2(
                e,
                crate::word_as(conversation),
                crate::word_as(buffer)
            )
        );
        let item_slot = frame.addr() + 4;
        e.mem.set_u16(item_slot, 0xffff);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(item_slot),
                2u32
            )
        );
        let index = e.mem.u16(item_slot);
        if index as i16 != -1 {
            let conversation = e.mem.u32(field(this, CONVERSATION));
            let item = e
                .call(ITEM_BY_INDEX, &args![conversation, u32::from(index)])
                .u32();
            e.mem.set_u32(field(this, CURRENT_ITEM), item);
        }
        let response_slot = frame.addr() + 8;
        e.mem.set_u16(response_slot, 0xffff);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(response_slot),
                2u32
            )
        );
        let index = e.mem.u16(response_slot);
        let item = e.mem.u32(field(this, CURRENT_ITEM));
        if item != 0 && index as i16 != -1 {
            let response = e
                .call(RESPONSE_BY_INDEX, &args![item, u32::from(index)])
                .u32();
            e.mem.set_u32(field(this, CURRENT_RESPONSE), response);
        }
    });
}

// Typed from 009f70b0
pub fn spectator_threat_info_save_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    let base = this.addr();
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(base + THREAT_LEVEL),
            4u32,
            0u32
        )
    );
    let now = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_7fe0,
        crate::game_update::readers::ticks(e)
    );
    let since = now.wrapping_sub(e.mem.u32(base + THREAT_LAST_PERCEIVED_TIME));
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
        (THREAT_RADIUS, 4),
        (THREAT_SOURCE_POSITION, 0xc),
        (THREAT_TARGET_POSITION, 0xc),
        (THREAT_HAS_SOURCE, 1),
        (THREAT_HAS_TARGET, 1),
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
    for offset in [THREAT_SOURCE, THREAT_TARGET] {
        let form = e.mem.u32(base + offset);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5df0,
            crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(form), 0u32)
        );
    }
}

// Typed from 009f7170
pub fn spectator_threat_info_load_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    let base = this.addr();
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(base + THREAT_LEVEL),
            4u32
        )
    );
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
    let now = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_7fe0,
        crate::game_update::readers::ticks(e)
    );
    e.mem
        .set_u32(base + THREAT_LAST_PERCEIVED_TIME, now.wrapping_sub(since));
    let fields: [(u32, u32); 5] = [
        (THREAT_RADIUS, 4),
        (THREAT_SOURCE_POSITION, 0xc),
        (THREAT_TARGET_POSITION, 0xc),
        (THREAT_HAS_SOURCE, 1),
        (THREAT_HAS_TARGET, 1),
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
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(base + THREAT_SOURCE)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(base + THREAT_TARGET)
        )
    );
}

// Typed from 009f76e0
pub fn center_spectator_event(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let list = base + THREAT_INFO_LIST;
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list)) == 0 {
        return;
    }
    let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list)) as i32;

    e.with_stack(0x1cc, |e, frame| {
        let origin = frame.addr();
        let at = move |offset: u32| origin + 0x1cc - offset;
        let (high, low, center) = (at(0x38), at(0x2c), at(0x14));
        let mut positions: u32 = 0;
        crate::dispatch::copy_words(e,SPECTATOR_POINT,high,3);
        crate::dispatch::copy_words(e,SPECTATOR_POINT,low,3);
        let mut index: i32 = 0;
        while index < count {
            let threat = spectator_threat_at(e, this, index as u32);
            let has_source = e.mem.u8(threat + THREAT_HAS_SOURCE) != 0;
            let has_target = e.mem.u8(threat + THREAT_HAS_TARGET) != 0;
            if has_source && has_target {


                let scratch = [
                    (0x54, 0x60),
                    (0x6c, 0x78),
                    (0x84, 0x90),
                    (0x9c, 0xa8),
                    (0xb4, 0xc0),
                    (0xcc, 0xd8),
                ];
                for (i, (target_scratch, source_scratch)) in (0u32..).zip(scratch.iter()) {
                    let axis = 4 * (i % 3);
                    let (function, bound) = if i < 3 {
                        (FLOAT_MAX, high)
                    } else {
                        (FLOAT_MIN, low)
                    };
                    let target = threat_position(e, threat, false, at(*target_scratch));
                    let source = threat_position(e, threat, true, at(*source_scratch));
                    let value = float_pair(e, function, source + axis, target + axis);
                    e.mem.set_u32(bound + axis, value);
                }
                positions = positions.wrapping_add(2);
                break;
            }
            if has_source {
                let point = threat_position(e, threat, true, at(0xe4));
                crate::dispatch::copy_words(e,point,high,3);
                let point = threat_position(e, threat, true, at(0xf0));
                crate::dispatch::copy_words(e,point,low,3);
                positions = positions.wrapping_add(1);
                break;
            }
            if has_target {
                let point = threat_position(e, threat, false, at(0xfc));
                crate::dispatch::copy_words(e,point,high,3);
                let point = threat_position(e, threat, false, at(0x108));
                crate::dispatch::copy_words(e,point,low,3);
                positions = positions.wrapping_add(1);
                break;
            }
            index = index.wrapping_add(1);
        }
        index = index.wrapping_add(1);
        while index < count {
            let threat = spectator_threat_at(e, this, index as u32);
            if e.mem.u8(threat + THREAT_HAS_SOURCE) != 0 {
                let scratch = [0x114, 0x120, 0x12c, 0x138, 0x144, 0x150].map(at);
                widen_bounds(e, threat, true, high, low, scratch);
                positions = positions.wrapping_add(1);
            }
            if e.mem.u8(threat + THREAT_HAS_TARGET) != 0 {
                let scratch = [0x15c, 0x168, 0x174, 0x180, 0x18c, 0x198].map(at);
                widen_bounds(e, threat, false, high, low, scratch);
                positions = positions.wrapping_add(1);
            }
            index = index.wrapping_add(1);
        }
        if positions == 0 {
            e.mem.set_u8(base + FLAG_COMPLETED, 1);
            return;
        }
        crate::dispatch::copy_words(e,high,center,3);
        engine_core::typed_call!(crate::pathing::FAMILY, 0x0063_c8a0, crate::pathing::point::add_to(e, crate::word_as(center), crate::word_as(low)));
        let half = x87_quiet_bits(e.global::<u32>(SPECTATOR_HALF));
        engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9180, crate::pathing::point::scale_by(e, crate::word_as(center), crate::word_as(half)));
        let mut largest = x87_store32(0.0);
        let mut index: i32 = 0;
        while index < count {
            let threat = spectator_threat_at(e, this, index as u32);
            let has_source = e.mem.u8(threat + THREAT_HAS_SOURCE) != 0;
            let has_target = e.mem.u8(threat + THREAT_HAS_TARGET) != 0;
            if has_source || has_target {
                if e.mem.u8(threat + THREAT_HAS_SOURCE) != 0 {
                    let point = threat_position(e, threat, true, at(0x1a4));
                    let offset = engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(center), crate::word_as(at(0x1b0)), crate::word_as(point))).addr();
                    let squared = engine_core::typed_call!(crate::pathing::FAMILY, 0x004a_7290, crate::pathing::point::length_squared(e, crate::word_as(offset)); registers offset).f64();
                    let squared = x87_store32(squared);


                    if x87_load32(largest) <= x87_load32(squared) {
                        largest = x87_quiet_bits(squared);
                    }
                }
                if e.mem.u8(threat + THREAT_HAS_TARGET) != 0 {
                    let point = threat_position(e, threat, false, at(0x1bc));
                    let offset = engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(center), crate::word_as(at(0x1c8)), crate::word_as(point))).addr();
                    let squared = engine_core::typed_call!(crate::pathing::FAMILY, 0x004a_7290, crate::pathing::point::length_squared(e, crate::word_as(offset)); registers offset).f64();
                    let squared = x87_store32(squared);
                    if x87_load32(largest) <= x87_load32(squared) {
                        largest = x87_quiet_bits(squared);
                    }
                }
            }
            index = index.wrapping_add(1);
        }
        crate::dispatch::copy_words(e,center,base + EVENT_CENTER,3);
        let radius = e
            .call(RADIUS_OF, &args![x87_quiet_bits(largest)])
            .f64();
        e.mem.set_u32(base + EVENT_RADIUS, x87_store32(radius));
    });
}

// Typed from 009f7d70
pub fn set_spectator_watching(e: &mut Engine, this: Ptr, actor: Ptr, watching: u8) {
    let base = this.addr();
    let actor = actor.addr();
    if watching == 0 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        e.vcall(process, SLOT_PROCESS_0X310, &args![0u32]);
        engine_core::typed_call!(
            super::FAMILY,
            0x008b_3ab0,
            super::actor_pathing::stop_moving(e, crate::word_as(actor))
        );
        return;
    }
    if typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, base + THREAT_INFO_LIST)
    ) == 0
    {
        return;
    }
    let roll = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_7f50,
        crate::forms::leveled_list::random_number(e)
    ) % 100;
    let target = watchable_target(e, this);
    if target == 0 {
        return;
    }
    let talks = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0
        && {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            e.vcall(process, SLOT_PROCESS_0X30C, &args![]).u8() == 0
        }
        && {
            let value = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(
                    e,
                    crate::word_as(SPECTATOR_CONVERSATION_CHANCE)
                )
            );
            x87_load32(e.mem.u32(value)) > f64::from(roll)
        }
        && { x87_load32(e.mem.u32(base + CONVERSATION_TIMER)) <= e.global::<f64>(SPECTATOR_ZERO) };
    if talks {
        let topic = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_a2d0,
            crate::forms::record_values::tes_topic_get_topic(
                e,
                crate::word_as(6u32),
                crate::word_as(0u32)
            )
        ))
        .u32();
        if topic != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_bd60,
                crate::cell_refs::fields::tesobjectrefr_write_u32_at_70(
                    e,
                    crate::word_as(actor),
                    crate::word_as(target)
                )
            );
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            e.vcall(
                process,
                SLOT_PROCESS_0X2A4,
                &args![actor, topic, 0u32, 0u32, 1u32, 0u32],
            );
            let value = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(
                    e,
                    crate::word_as(SPECTATOR_CONVERSATION_DELAY)
                )
            );
            let timer = float_copy(e, value);
            e.mem.set_u32(base + CONVERSATION_TIMER, timer);
        }
    }
    let elapsed = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(GAME_TIMER))
    );

    let timer = x87_sub(x87_m32(e.mem.u32(base + CONVERSATION_TIMER)), elapsed);
    e.mem.set_u32(base + CONVERSATION_TIMER, x87_store32(timer));
}

// Typed from 009f8020
pub fn update_spectator_package(e: &mut Engine, this: Ptr, actor: Ptr) {
    let base = this.addr();
    let list = base + THREAT_INFO_LIST;
    let actor_word = actor.addr();
    let mut changed = false;
    let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list)) as i32;
    let mut index: i32 = 0;
    while index < count {
        let threat = spectator_threat_at(e, this, index as u32);
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, threat)) != 0
            && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, threat)) != 0
        {
            let source = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, threat));
            let aimed = e.vcall(source, SLOT_ACTOR_TARGET, &args![]).u32();
            if aimed != 0
                && aimed != typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, threat))
            {
                {
                    let parameters = args![this, actor];
                    e.inline_helper().call(0x009f_8330, &parameters);
                };
                changed = true;
            }
        }
        index = index.wrapping_add(1);
    }
    let mut count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list)) as i32;
    let mut index: i32 = 0;
    while index < count {
        let threat = spectator_threat_at(e, this, index as u32);
        let source = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, threat));
        let target = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, threat));
        let now = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_7fe0,
            crate::game_update::readers::ticks(e)
        );
        let last = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, threat));
        if now <= last.wrapping_add(0x7d0) {
            index = index.wrapping_add(1);
            continue;
        }

        let now = f64::from(engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_7fe0,
            crate::game_update::readers::ticks(e)
        ));
        let last = f64::from(typed_call!(
            leaf::FAMILY,
            0x0084_e3a0,
            leaf::word_at_c(e, threat)
        ));
        let value = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(SPECTATOR_THREAT_REFRESH))
        );
        let thousand: f64 = e.global(THOUSAND);
        let deadline = x87_add(x87_mul(x87_load32(e.mem.u32(value)), thousand), last);
        if deadline < now {
            engine_core::typed_call!(
                super::FAMILY,
                0x009f_8c70,
                super::operations::spectatorpackage_update_move_count(
                    e,
                    crate::word_as(Ptr::<()>::new(list)),
                    index as u32,
                    1u32
                )
            );
            count = count.wrapping_sub(1);
            changed = true;

            continue;
        }
        if target != 0 {
            let gone = e.vcall(target, SLOT_ACTOR_0X22C, &args![0u32]).u8() != 0
                || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, target))
                    .into_ret()
                    .u8()
                    != 0
                || e.vcall(target, SLOT_ACTOR_0X234, &args![]).u8() != 0
                || e.vcall(target, SLOT_ACTOR_0X230, &args![]).u8() != 0;
            if gone {
                e.mem.set_u32(threat + THREAT_TARGET, 0);
                changed = true;
                index = index.wrapping_add(1);
                continue;
            }
        }
        if !source_still_fighting(e, actor_word, source) {
            index = index.wrapping_add(1);
            continue;
        }
        if source != 0
            && target != 0
            && e.vcall(source, SLOT_ACTOR_TARGET, &args![]).u32() != target
        {
            index = index.wrapping_add(1);
            continue;
        }
        changed = true;
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009f_6d50,
            crate::ai::run_009f6c90::fn_009f6d50(e, crate::word_as(threat))
        );
        index = index.wrapping_add(1);
    }
    if changed {
        typed_call!(
            crate::ai::FAMILY,
            0x009f_76e0,
            crate::ai::combat_decisions::center_spectator_event(e, this)
        );
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), crate::word_as(actor))
    );
}

// Typed from 009f86f0
pub fn spectator_save_size(e: &mut Engine, this: Ptr) -> u16 {
    let size = engine_core::typed_call!(crate::forms::FAMILY, 0x0067_8fd0, crate::forms::package_save::save_size(e, crate::word_as(this)); registers this).u16();
    size.wrapping_add(8)
}

// Typed from 009f87d0
pub fn spectator_package_save_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_97c0,
        crate::forms::package_save::save_game(e, crate::word_as(this), crate::word_as(buffer))
    );
    let now = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(GAME_TIMER))
    );
    let since = now.wrapping_sub(e.mem.u32(base + LAST_PATH_REQUEST_TIME));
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
        (TIMER, 4),
        (CONVERSATION_TIMER, 4),
        (EVENT_RADIUS, 4),
        (FLAG_COMPLETED, 1),
        (EVENT_CENTER, 0xc),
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
    let list = base.wrapping_add(THREAT_INFO_LIST);
    let count = if list != 0 {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list))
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
        let threat = spectator_threat_at(e, this, index);
        typed_call!(
            crate::ai::FAMILY,
            0x009f_70b0,
            crate::ai::combat_decisions::spectator_threat_info_save_game(
                e,
                Ptr::new(threat),
                buffer
            )
        );
        index = index.wrapping_add(1);
    }
}

// Typed from 009f8900
pub fn spectator_package_load_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_98c0,
        crate::forms::package_save::load_game(e, crate::word_as(this), crate::word_as(buffer))
    );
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
    let now = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(GAME_TIMER))
    );
    e.mem
        .set_u32(base + LAST_PATH_REQUEST_TIME, now.wrapping_sub(since));
    let fields: [(u32, u32); 5] = [
        (TIMER, 4),
        (CONVERSATION_TIMER, 4),
        (EVENT_RADIUS, 4),
        (FLAG_COMPLETED, 1),
        (EVENT_CENTER, 0xc),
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
    let count = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4a60,
        crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
    );
    {
        let parameters = args![Ptr::<()>::new(base + THREAT_INFO_LIST), count, 1];
        e.inline_helper().call(0x009f_8b30, &parameters);
    };
    let mut index = 0u32;
    while index < count {
        let threat = spectator_threat_at(e, this, index);
        typed_call!(
            crate::ai::FAMILY,
            0x009f_7170,
            crate::ai::combat_decisions::spectator_threat_info_load_game(
                e,
                Ptr::new(threat),
                buffer
            )
        );
        index = index.wrapping_add(1);
    }
}

fn combat_item(e: &mut Engine, state: Ptr<CombatState>, index: u32) -> u32 {
    engine_core::typed_call!(
        super::FAMILY,
        0x0097_cfc0,
        super::components::combatactions_get_stride_3(e, Ptr::new(state.addr()), index)
    )
}

fn release_item(e: &mut Engine, state: Ptr<CombatState>, index: u32) {
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_1340,
        super::components::combatcontroller_update_operator_delete(
            e,
            Ptr::new(state.addr()),
            index
        )
    );
}

fn release_matching_items(
    e: &mut Engine,
    state: Ptr<CombatState>,
    keep_pair: bool,
    should_release: impl Fn(&mut Engine, u32) -> bool,
) {
    let third = e.mem.u32(state.addr() + 0x19c);
    let fourth = e.mem.u32(state.addr() + 0x1a0);
    for index in 0..5 {
        let item = combat_item(e, state, index);
        if item == 0 {
            continue;
        }
        let reference = e.mem.u32(item);
        if should_release(e, reference) {
            release_item(e, state, index);
        }
    }
    if !keep_pair && (third != combat_item(e, state, 3) || fourth != combat_item(e, state, 4)) {
        release_item(e, state, 3);
        release_item(e, state, 4);
    }
}

// Typed from 0099a530
/// Discard invalid references. Slots 3 and 4 must be released together if either changed.
pub fn release_invalid_items(e: &mut Engine, state: Ptr<CombatState>) {
    release_matching_items(e, state, false, |e, reference| {
        reference != 0
            && engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_7b90,
                crate::cell_refs::fields::extradataobjects_test_u32_at_8(e, Ptr::new(reference))
            )
    });
}

// Typed from 0099a420
pub fn forget_reference(e: &mut Engine, state: Ptr<CombatState>, reference: u32, keep_pair: u8) {
    release_matching_items(e, state, keep_pair != 0, |_, held| held == reference);
    if e.get(state, CombatState::pLocationTarget) != 0 {
        let target = e.get(state, CombatState::pLocationTarget);
        if e.mem.u32(target + 4) == reference {
            engine_core::typed_call!(
                super::FAMILY,
                0x009a_0a40,
                super::lifecycle::combatstate_update_operator_delete_2(e, Ptr::new(state.addr()))
            );
        }
    }
    if e.get(state, CombatState::pCombatLocation) != 0 {
        let location = e.get(state, CombatState::pCombatLocation);
        if engine_core::typed_call!(
            crate::facegen::FAMILY,
            0x0044_edb0,
            crate::facegen::keyframe::word_at_10(e, Ptr::new(location))
        ) == reference
        {
            engine_core::typed_call!(
                super::FAMILY,
                0x009a_0680,
                super::lifecycle::combatstate_update_operator_delete(e, Ptr::new(state.addr()))
            );
        }
    }
    if e.get(state, CombatState::pLastTarget) == reference {
        e.set(state, CombatState::pLastTarget, 0);
    }
}

// Typed from 0099a840
/// Restart only the first matching usable item timer.
pub fn restart_item_timer(e: &mut Engine, state: Ptr<CombatState>, item: u32) {
    for index in 0..2 {
        if e.mem.u32(state.addr() + 0x1a4 + 4 * index) != item {
            continue;
        }
        // The restore slot reads its own setting before overwriting it with the buff delay.
        if index == 0 {
            let _ = state_setting_bits(e, 0x011c_fdd8);
        }
        let delay = f32::from_bits(state_setting_bits(e, 0x011c_f480));
        let timer = Ptr::new(state.addr() + 0x1ac + 8 * index);
        engine_core::typed_call!(
            super::FAMILY,
            0x008d_7f40,
            super::methods::highprocess_update_clock(e, timer, delay)
        );
        break;
    }
}

// Typed from 0099ca00
/// Test the group's recent positions first, falling back to each actor's current position.
pub fn ally_blocks_location(
    e: &mut Engine,
    state: Ptr<CombatState>,
    location: u32,
    ignored: u32,
) -> bool {
    let controller = state_controller(e, state);
    let group = typed_call!(
        crate::forms::FAMILY,
        0x004f_b070,
        crate::forms::bgs_explosion::word_at_80(e, Ptr::new(controller))
    );
    let count = typed_call!(
        crate::scripts::FAMILY,
        0x005a_4320,
        crate::scripts::conditions_p2::fn_005a4320(e, Ptr::new(group))
    );
    e.with_stack(0x30, |e, frame| {
        let world = frame.addr() + 0x14;
        let point = frame.addr() + 8;
        for index in 0..count {
            let ally = typed_call!(
                super::FAMILY,
                0x0096_8630,
                super::playercharacter_p4::fn_00968630(e, Ptr::new(group), index)
            );
            if ally == ignored {
                continue;
            }
            typed_call!(
                crate::forms::FAMILY,
                0x0097_ede0,
                crate::forms::actor_forms::bgsworldlocation_initialize_count(e, Ptr::new(world))
            );
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
            let age = f32::from_bits(constant_bits(e, 0x0101_7718));
            let recent = typed_call!(
                super::FAMILY,
                0x0098_9140,
                super::combat_roster::advance_last_seen_time(
                    e,
                    Ptr::new(group),
                    index,
                    Ptr::new(world),
                    age
                )
            );
            let source = if recent {
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, world))
            } else {
                e.vcall(ally, 0x1f4, &args![]).u32()
            };
            for offset in [0, 4, 8] {
                let word = e.mem.u32(source + offset);
                e.mem.set_u32(point + offset, word);
            }
            if typed_call!(
                super::FAMILY,
                0x0099_cc60,
                super::combat_procedures::combatstate_test_frame_bytes(e, location, point, 0)
            ) {
                return true;
            }
        }
        false
    })
}

fn ledge_distance(e: &mut Engine, crossing: u32, scratch: u32, endpoint: u32) -> u32 {
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            Ptr::new(crossing),
            Ptr::new(scratch),
            Ptr::new(endpoint)
        )
    );
    let distance = typed_call!(
        crate::pathing::FAMILY,
        0x0058_9850,
        crate::pathing::point::length_2d(e, Ptr::new(scratch));
        registers scratch
    )
    .f64();
    x87_store32(distance)
}

// Typed from 0099cec0
/// Project the ledge's drop across the sight line and compare with the current stance.
pub fn ledge_hides_point(
    e: &mut Engine,
    state: Ptr<CombatState>,
    cover: u32,
    point: u32,
    position: u32,
    actor: u32,
) -> bool {
    let a = x87_quiet(e.mem.f32(cover.wrapping_add(0x30)));
    let b = x87_quiet(e.mem.f32(cover.wrapping_add(0x3c)));
    let height = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_ebd0,
        crate::draw_f::helpers::float_min(e, a, b)
    );
    if height <= e.mem.f32(position.wrapping_add(8)) {
        return false;
    }
    e.with_stack(0x54, |e, frame| {
        let raised = frame.addr() + 0x44;
        for offset in [0, 4, 8] {
            let word = e.mem.u32(position + offset);
            e.mem.set_u32(raised + offset, word);
        }
        let offset = typed_call!(
            super::FAMILY,
            0x009a_7fa0,
            super::combat_utilities::projection::get_attacker_firing_z_offset(e, Ptr::new(actor), true);
            registers actor, 1u32
        ).f64();
        let z = x87_store32(x87_add(offset, x87_m32(e.mem.u32(raised + 8))));
        e.mem.set_u32(raised + 8, z);
        if height <= f32::from_bits(z) {
            return false;
        }
        let crossing = frame.addr() + 0xc;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, crossing));
        let crossed = typed_call!(
            crate::pathing::FAMILY,
            0x006b_a6e0,
            crate::pathing::navmeshmath::line_hit_by_segment(
                e,
                Ptr::new(cover.wrapping_add(0x28)),
                Ptr::new(cover.wrapping_add(0x34)),
                Ptr::new(raised),
                Ptr::new(point),
                Ptr::new(crossing)
            );
            registers cover.wrapping_add(0x28), cover.wrapping_add(0x34), raised, point, crossing
        ).u8();
        e.mem.set_u8(frame.addr() + 0x2f, crossed);
        if crossed == 0 {
            return false;
        }
        let drop = x87_store32(x87_sub(x87_load32(e.mem.u32(crossing + 8)), x87_m32(z)));
        let near = ledge_distance(e, crossing, frame.addr() + 0x30, raised);
        let far = ledge_distance(e, crossing, frame.addr() + 0x1c, point);
        let projected = x87_store32(x87_div(
            x87_mul(x87_load32(drop), x87_m32(far)),
            x87_m32(near),
        ));
        let controller = state_controller(e, state);
        let crouched = typed_call!(
            super::FAMILY,
            0x0099_8a30,
            super::fields::combatstate_read_u8_at_d4(e, controller)
        );
        let controller = state_controller(e, state);
        let limit = if crouched != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_3700,
                crate::cell_refs::tes::fn_00453700(e, Ptr::new(controller))
            )
        } else {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_36e0,
                crate::cell_refs::tes::fn_004536e0(e, Ptr::new(controller))
            )
        };
        // An unordered comparison also leaves the point hidden.
        f32::from_bits(projected).partial_cmp(&limit) != Some(std::cmp::Ordering::Less)
    })
}

fn outside_cover_heading(e: &mut Engine, actor: u32, difference: u32, direction: u32) -> bool {
    let angle = typed_call!(
        crate::forms::FAMILY,
        0x004b_13c0,
        crate::forms::operations::get_z_angle_from_vector(e, Ptr::new(difference))
    );
    let heading = x87_store32(e.vcall(actor, 0x2bc, &args![0u32]).f64());
    let turn = typed_call!(
        crate::forms::FAMILY,
        0x004b_15e0,
        crate::forms::component_queries::globalfunc_get_half_turn(
            e,
            f32::from_bits(heading),
            x87_quiet(angle),
            Ptr::new(direction)
        )
    );
    let turn = x87_quiet_bits(turn.to_bits());
    let magnitude = typed_call!(
        crate::pathing::FAMILY,
        0x0040_8840,
        crate::pathing::point::abs(e, crate::word_as(turn));
        registers turn
    )
    .f64();
    magnitude > e.global::<f64>(0x0103_b100)
}

// Typed from 0099ccd0
/// Check distance and heading before testing melee reach or visibility from cover.
pub fn cover_safe(
    e: &mut Engine,
    state: Ptr<CombatState>,
    cover: u32,
    point: u32,
    actor: u32,
    check_heading: u8,
) -> bool {
    e.with_stack(0x68, |e, frame| {
        let position = frame.addr() + 0x40;
        let source = e.vcall(actor, 0x1f4, &args![]).u32();
        for offset in [0, 4, 8] {
            let word = e.mem.u32(source + offset);
            e.mem.set_u32(position + offset, word);
        }
        let difference = frame.addr() + 0x50;
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                Ptr::new(point),
                Ptr::new(difference),
                Ptr::new(position)
            )
        );
        let squared = typed_call!(
            crate::pathing::FAMILY,
            0x004a_7290,
            crate::pathing::point::length_squared(e, Ptr::new(difference))
        );
        let squared = x87_quiet_bits(squared.to_bits());
        e.mem.set_u32(frame.addr() + 0x4c, squared);
        if x87_load32(squared) < e.global::<f64>(0x0106_cd60) {
            return false;
        }
        if check_heading != 0 && outside_cover_heading(e, actor, difference, frame.addr() + 0x38) {
            return true;
        }
        if typed_call!(
            super::FAMILY,
            0x009a_9630,
            super::combat_utilities::sectors::combat_utilities_is_actor_using_melee(
                e,
                Ptr::new(actor)
            )
        ) {
            let weapon = typed_call!(
                super::FAMILY,
                0x008a_1710,
                super::actor_update::current_weapon(e, Ptr::new(actor))
            );
            let reach = typed_call!(
                super::FAMILY,
                0x009a_69c0,
                super::combat_utilities::facing::get_weapon_reach(e, Ptr::new(actor), Ptr::new(weapon));
                registers actor, weapon
            ).f64();
            let range = x87_store32(x87_mul(reach, e.global::<f64>(0x0101_6ff0)));
            let range_squared = x87_mul(x87_load32(range), x87_m32(range));
            return x87_load32(squared).partial_cmp(&range_squared)
                != Some(std::cmp::Ordering::Less);
        }
        let location = frame.addr() + 8;
        typed_call!(crate::pathing::FAMILY, 0x006d_ce10, crate::pathing::location::new_at_reference(e, crate::word_as(location), crate::word_as(point), crate::word_as(actor)));
        let visible = typed_call!(
            crate::pathing::FAMILY,
            0x006d_7490,
            crate::pathing::pathfind_misc::check_line_of_sight(
                e,
                Ptr::new(location),
                Ptr::new(position),
                Ptr::new(0),
                Ptr::new(0)
            )
        );
        let safe = if visible {
            false
        } else if typed_call!(
            crate::pathing::FAMILY,
            0x006e_4820,
            crate::pathing::cover_request::cover_height_is_2(e, Ptr::new(cover))
        ) {
            let current = e.vcall(actor, 0x1f4, &args![]).u32();
            typed_call!(
                super::FAMILY,
                0x0099_cec0,
                ledge_hides_point(e, state, cover, point, current, actor);
                inline
            )
        } else {
            true
        };
        typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, Ptr::new(location))
        );
        safe
    })
}

// Typed from 00997600
pub fn construct_combat_state(
    e: &mut Engine,
    this: Ptr<CombatState>,
    combat_controller: u32,
    _stagger_bits: u32,
) -> Ptr<CombatState> {
    let at = |off: u32| member(this, off);
    e.set(this, CombatState::bBlocking, false);
    e.set(this, CombatState::iLocationUnreachable, 0);
    let ratio = constant_bits(e, 0x0101_6410);
    e.set(this, CombatState::fThreatRatio, f32::from_bits(ratio));
    typed_call!(
        super::FAMILY,
        0x009a_33e0,
        super::lifecycle::bs_simple_array_construct(e, Ptr::new(at(0x24)))
    );
    e.set(this, CombatState::pCurrentEmbeddedWeapon, 0);
    e.set(this, CombatState::iHasCombatWeapon, 0);
    e.set(this, CombatState::fMaxCombatWeaponDPS, 0.0);
    e.set(this, CombatState::fMaxRangedWeaponDPS, 0.0);
    e.set(this, CombatState::fMaxModifiedCombatWeaponDPS, 0.0);
    e.set(this, CombatState::fDisarmedDPS, 0.0);
    e.set(this, CombatState::fBetterWeaponOutOfRangeDistance, 0.0);
    e.set(this, CombatState::iTargetDetectionLevel, -1);
    e.set(this, CombatState::bTargetLineOfSight, 0);
    e.set(this, CombatState::bTarget360LineOfSight, 0);
    e.set(this, CombatState::bTargetBlocked, 0);
    e.set(this, CombatState::cTargetFlushed, -1);
    e.set(this, CombatState::bTargetSpaceDifferent, 0);
    e.set(this, CombatState::bHasHandToHandEquip, 0);
    e.set(this, CombatState::bGrenadeThrowHighArc, 0);
    e.set(this, CombatState::bInventoryDirty, 0);
    e.set(this, CombatState::pExplosiveProjectileBlocked, 0);
    e.set(this, CombatState::eTargetSegmentInView, 3);
    e.set(this, CombatState::fThreatScore, 0.0);
    for offset in [0, 4, 8] {
        let coordinate = e.mem.u32(0x011f_426c + offset);
        e.mem.set_u32(at(0x84 + offset), coordinate);
    }
    e.set(this, CombatState::iCombatPermissions, 0);
    for off in [0x94, 0x98, 0x9c, 0xa0, 0xa4] {
        let bits = negative_max_bits(e);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5de0,
            crate::cell_refs::methods::extradataobjects_construct(
                e,
                Ptr::new(at(off)),
                f32::from_bits(bits)
            )
        );
    }
    for off in [0xa8, 0xb0, 0xb8] {
        typed_call!(
            super::FAMILY,
            0x0090_6f60,
            super::lifecycle::construct_2(e, Ptr::new(at(off)))
        );
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0043_00a0,
        crate::forms::lifecycle::initialize(e, Ptr::new(at(0xc0)))
    );
    e.set(this, CombatState::pLocationTarget, 0);
    e.set(this, CombatState::cStartingConfidence, 0);
    e.set(this, CombatState::cCurrentConfidence, 0);
    let minus_one = f32::from_bits(constant_bits(e, MINUS_ONE));
    e.set(this, CombatState::fCombatStrength, minus_one);
    e.set(this, CombatState::fDamagePerSecond, minus_one);
    e.set(this, CombatState::cFleeState, 0);
    e.set(this, CombatState::iLastFleeDoor, 0);
    let bits = negative_max_bits(e);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_5de0,
        crate::cell_refs::methods::extradataobjects_construct(
            e,
            Ptr::new(at(0xe0)),
            f32::from_bits(bits)
        )
    );
    e.set(this, CombatState::pCoverLocation, 0);
    e.set(this, CombatState::pSecondaryCoverLocation, 0);
    typed_call!(
        crate::pathing::FAMILY,
        0x006d_32e0,
        crate::pathing::pathfind_cover_objects::combat_cover_search_info_new(e, Ptr::new(at(0xec)))
    );
    typed_call!(
        crate::pathing::FAMILY,
        0x006d_32e0,
        crate::pathing::pathfind_cover_objects::combat_cover_search_info_new(
            e,
            Ptr::new(at(0x128))
        )
    );
    typed_call!(
        super::FAMILY,
        0x009a_3430,
        super::operations::bs_simple_array_construct(e, Ptr::new(at(0x164)))
    );
    typed_call!(
        super::FAMILY,
        0x009a_35c0,
        super::operations::bs_simple_array_construct_2(e, Ptr::new(at(0x174)))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0043_00a0,
        crate::forms::lifecycle::initialize(e, Ptr::new(at(0x184)))
    );
    e.set(this, CombatState::cLastDodgeDirection, 0xff);
    e.set(this, CombatState::pCombatLocation, 0);
    // `vector constructor iterator` (stdcall): two 8-byte timers built by
    // `00906f60`.
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1050,
        crate::dispatch::math::construct_array(e, at(0x1ac), 8, 2, 0x0090_6f60)
    );
    e.set(this, CombatState::iHasCombatItem, 0);
    e.set(this, CombatState::pLastTarget, 0);
    e.set(this, CombatState::pCombatController, combat_controller);
    e.set(this, CombatState::bInitializing, 1);
    for off in [
        0x1cc, 0x1d4, 0x1dc, 0x1e4, 0x1ec, 0x1f4, 0x1fc, 0x204, 0x20c, 0x214, 0x21c,
    ] {
        typed_call!(
            super::FAMILY,
            0x0090_6f60,
            super::lifecycle::construct_2(e, Ptr::new(at(off)))
        );
    }
    typed_call!(
        crate::pathing::FAMILY,
        0x006e_bf60,
        crate::pathing::path_holders::holder_new(e, Ptr::new(at(0x224)), 0)
    );
    e.set(this, CombatState::iQueuedPathCheck, -1);

    // Clear weapon pointers, damage values, combat items and usable items in that order.
    for (offset, bytes) in [(0xc, 0x18), (0x3c, 0x1c), (0x190, 0x14), (0x1a4, 8)] {
        typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(e, Ptr::new(at(offset)), 0, bytes)
        );
    }
    let high = f32::from_bits(state_setting_bits(e, 0x011c_f804));
    let delay = typed_call!(
        crate::forms::FAMILY,
        0x0047_6b70,
        crate::forms::operations::random_float(e, 0.0, high)
    );
    typed_call!(
        super::FAMILY,
        0x008d_7f40,
        super::methods::highprocess_update_clock(e, Ptr::new(at(0x20c)), delay)
    );
    let high = f32::from_bits(state_setting_bits(e, 0x011c_f7ec));
    let low = f32::from_bits(state_setting_bits(e, 0x011c_fdcc));
    let modifier = typed_call!(
        crate::forms::FAMILY,
        0x0047_6b70,
        crate::forms::operations::random_float(e, low, high)
    );
    e.set(this, CombatState::fConfidenceModifier, modifier);
    this
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0099_7600,
            construct_combat_state(Ptr<CombatState>, u32, u32) -> Ptr<CombatState>
        ),
        entry!(
            0x0099_ccd0,
            cover_safe(Ptr<CombatState>, u32, u32, u32, u8) -> bool
        ),
        entry!(
            0x0099_cec0,
            ledge_hides_point(Ptr<CombatState>, u32, u32, u32, u32) -> bool
        ),
        entry!(
            0x0099_ca00,
            ally_blocks_location(Ptr<CombatState>, u32, u32) -> bool
        ),
        entry!(0x0099_a840, restart_item_timer(Ptr<CombatState>, u32)),
        entry!(0x0099_a420, forget_reference(Ptr<CombatState>, u32, u8)),
        entry!(0x0099_a530, release_invalid_items(Ptr<CombatState>)),
        entry!(
            0x0093_70b0,
            modifier_list_delete_all_modifiers(Ptr<ModifierList>)
        ),
        entry!(
            0x0093_7160,
            replace_modifier_source(Ptr<ModifierList>, Ptr<ModifierList>)
        ),
        entry!(0x0093_7280, store_modifier_slot(Ptr<ModifierList>, i8, u32)),
        entry!(0x0093_78d0, modifier_list_save_game(Ptr<ModifierList>)),
        entry!(0x0093_79c0, modifier_list_load_game(Ptr<ModifierList>)),
        entry!(
            0x0093_7ab0,
            modifier_list_get_save_size(Ptr<ModifierList>) -> u16
        ),
        entry!(
            0x0093_7b50,
            modifier_list_save_game_ov2(Ptr<ModifierList>, Ptr)
        ),
        entry!(0x0093_7d70, construct_modifier_collection(Ptr) -> Ptr),
        entry!(0x0093_7e10, copy_modifier_collection(Ptr, Ptr) -> Ptr),
        entry!(
            0x0097_d3a0,
            combat_controller_combat_controller(
                Ptr<CombatController>,
                Ptr,
                Ptr,
                u32,
            ) -> Ptr<CombatController>
        ),
        entry!(0x0097_da50, update_combat_controller(Ptr<CombatController>)),
        entry!(
            0x0097_f4d0,
            combat_controller_stop_combat(Ptr<CombatController>, Ptr) -> bool
        ),
        entry!(0x0097_f6d0, reset_attack_deltas(Ptr<CombatController>, u32)),
        entry!(0x0097_f720, notify_combat_state(Ptr<CombatController>, u32)),
        entry!(
            0x0097_f820,
            send_combat_event(Ptr<CombatController>, u32, u32, u32, u8)
        ),
        entry!(0x0097_f8c0, notify_active_procedure(Ptr<CombatController>)),
        entry!(
            0x0098_0270,
            combat_controller_add_background_procedure(Ptr<CombatController>, Ptr)
        ),
        entry!(
            0x0098_0360,
            replace_background_procedures(Ptr<CombatController>)
        ),
        entry!(0x0098_0550, release_combat_plan(Ptr<CombatController>)),
        entry!(0x0098_0830, set_combat_target(Ptr<CombatController>, Ptr)),
        entry!(
            0x0098_0a30,
            notify_actor_detected(Ptr<CombatController>, Ptr)
        ),
        entry!(
            0x0098_0ae0,
            combat_controller_update_package_data(Ptr<CombatController>, Ptr)
        ),
        entry!(0x0098_1380, current_process_package(Ptr<CombatController>)),
        entry!(
            0x0098_1740,
            combat_controller_update_look_at_target(Ptr<CombatController>)
        ),
        entry!(
            0x0098_19f0,
            save_combat_controller(Ptr<CombatController>, Ptr)
        ),
        entry!(
            0x0098_1d00,
            load_combat_controller(Ptr<CombatController>, Ptr)
        ),
        entry!(
            0x0098_2080,
            combat_controller_init_load_game(Ptr<CombatController>, Ptr)
        ),
        entry!(0x0098_23c0, load_combat_procedure(Ptr, Ptr, Ptr)),
        entry!(0x0099_2110, combat_manager_add_combatant(Ptr, Ptr, Ptr, u32, u32) -> u32),
        entry!(0x0099_22b0, combat_manager_add_group_member(Ptr, Ptr, Ptr) -> u32),
        entry!(0x0099_23d0, combat_manager_add_pretend_combatant(Ptr, Ptr, u32) -> u32),
        entry!(0x0099_2720, check_explosion(Ptr, Ptr, Ptr, Ptr, f32) -> bool),
        entry!(0x0099_2a50, combat_manager_target_localactor(Ptr, Ptr, Ptr)),
        entry!(0x0099_2b00, clear_group_flag(Ptr, Ptr, Ptr)),
        entry!(0x0099_2ba0, count_nearby_actors(Ptr, u32, u32, u32, f32, f32, Ptr, Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(0x0099_2d90, search_combat_state(Ptr) -> bool),
        entry!(0x0099_31c0, combat_manager_get_combatant_count(Ptr, Ptr, Ptr) -> u32),
        entry!(0x0099_32d0, combat_manager_save_game(Ptr, Ptr)),
        entry!(0x0099_3600, combat_manager_init_load_game(Ptr, Ptr)),
        entry!(0x0099_cb70, sum_member_positions(Ptr<CombatState>, u32)),
        entry!(
            0x0099_d030,
            find_available_cover(Ptr<CombatState>, u32, u32, u32, u32, u32, f32, u32) -> bool
        ),
        entry!(0x0099_d480, choose_cover_candidate(u32, f32, u8) -> bool),
        entry!(
            0x009a_03d0,
            combat_state_clear_cover_location(Ptr<CombatState>, u8)
        ),
        entry!(
            0x009a_0470,
            combat_state_clear_secondary_cover_location(Ptr<CombatState>, u8)
        ),
        entry!(
            0x009a_06c0,
            combat_state_set_combat_item(Ptr<CombatState>, u32, u32, u32)
        ),
        entry!(
            0x009a_0790,
            combat_state_set_location_target_ref(Ptr<CombatState>, u32, u8, f32, f32)
        ),
        entry!(0x009a_17a0, save_combat_state(Ptr<CombatState>, u32)),
        entry!(0x009a_2040, load_combat_state(Ptr<CombatState>, u32)),
        entry!(0x009e_f560, dialogue_save_size(Ptr) -> u16),
        entry!(0x009e_f6e0, save_dialogue_legacy(Ptr)),
        entry!(0x009e_fa50, dialogue_package_load_game(Ptr)),
        entry!(0x009e_ff60, dialogue_package_init_load_game(Ptr)),
        entry!(0x009f_01d0, dialogue_package_save_game(Ptr, Ptr)),
        entry!(0x009f_0460, dialogue_package_load_game_ov2(Ptr, Ptr)),
        entry!(0x009f_70b0, spectator_threat_info_save_game(Ptr, Ptr)),
        entry!(0x009f_7170, spectator_threat_info_load_game(Ptr, Ptr)),
        entry!(0x009f_76e0, center_spectator_event(Ptr)),
        entry!(0x009f_7d70, set_spectator_watching(Ptr, Ptr, u8)),
        entry!(0x009f_8020, update_spectator_package(Ptr, Ptr)),
        entry!(0x009f_86f0, spectator_save_size(Ptr) -> u16),
        entry!(0x009f_87d0, spectator_package_save_game(Ptr, Ptr)),
        entry!(0x009f_8900, spectator_package_load_game(Ptr, Ptr)),
    ]
}

mod cover_verdict {

    pub const UNREACHABLE: u8 = 3;

    pub const INVALID: u8 = 4;

    pub const TOO_FAR_FROM_GOAL: u8 = 7;

    pub const TOO_NEAR_START: u8 = 8;

    pub const RESERVED: u8 = 9;

    pub const TOO_NEAR_PREFERRED: u8 = 0xa;

    pub const THREATENED: u8 = 0xb;

    pub const EXPOSED: u8 = 0xd;

    pub const GOAL_PATH: u8 = 0x11;

    pub const START_PATH: u8 = 0x12;

    pub const CHOSEN: u8 = 0x13;
}
