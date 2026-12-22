use combat_coordination::{
    CombatController, CombatGroup, CombatLocation, CombatMember, CombatState, CombatTarget, Crime,
    DetectionTaskData, MovementTaskData, PackageUpdateTaskData,
};
use engine_core::abi::RetVal;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::types::NiPoint3;
use engine_core::{args, entry, Engine, Ptr, Ret};
use engine_typed::ai::combat_coordination;
use std::{cell::RefCell, rc::Rc};
#[path = "locks.rs"]
mod locks;

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const ABS: u32 = 0x00ec_7d40;
const ACTIVITY: u32 = 0x58;
const ACTIVITY_DURATION: u32 = 0x54;
const ACTIVITY_START_DAY: u32 = 0x4c;
const ACTIVITY_START_HOUR: u32 = 0x50;
const ACTIVITY_TIMES: u32 = 0x0064_3540;
const ACTOR_MOVER: u32 = 0x190;
const ACTOR_IS_FLEEING_ARG: u32 = 0x008a_6650;
const ACTOR_LIST: u32 = 0x7200_0000;
const ACTOR_LOCATION: u32 = 0x60;
const ACTOR_PROCESS_ME: u32 = 0xbc;
const TEST_ACTOR_BASE: u32 = 0x0043_7bd0;
const ACTOR_VTABLE: u32 = 0x7100_0000;
const ALARM_ACTOR_TYPE: u32 = 0x0118_46d4;
const ALARM_FORM_ID: u32 = 0x0084_e3a0;
const ALARM_NODE_ITEM: u32 = 0x0068_15c0;
const ALARM_NODE_NEXT: u32 = 0x0072_6070;
const ALARM_OPERATOR_DELETE: u32 = 0x0040_1030;
const ALARM_OPERATOR_NEW: u32 = 0x0040_1000;
const ALARM_RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const ALARM_SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const ALARM_SETTING_VALUE: u32 = 0x0040_8d60;
const ALARM_TIME_STAMP_SET: u32 = 0x0043_5de0;
const ALARM_VTABLE: u32 = 0x0200_0000;
const ALLOCATE: u32 = 0x7000_0120;
const ANGLE_ARRAY_ADD: u32 = 0x006d_c320;
const ANGLE_ARRAY_CONSTRUCT: u32 = 0x006d_b680;
const ANGLE_ARRAY_DESTRUCT: u32 = 0x006d_b740;
const ANIM_GROUP_GET_TIME: u32 = 0x005f_3780;
const ANIM_GROUP_OF: u32 = 0x0048_f7f0;
const ANIM_MAP_GET_AT: u32 = 0x0049_c390;
const ANIM_MAP_OF: u32 = 0x0049_7280;
const ARRAY_AT: u32 = 0x006a_7ad0;
const ARRAY_BUFFER: u32 = 0x04;
const ARRAY_CLEAR: u32 = 0x0084_54f0;
const ARRAY_COUNT: u32 = 0x0044_ddc0;
const ARRAY_COUNT_OFFSET: u32 = 0x08;
const ARRAY_ELEMENT: u32 = 0x006a_7ad0;
const ARRAY_RELEASE: u32 = 0x0084_54f0;
const ARRAY_SORT: u32 = 0x0072_9970;
const AVOID_LIST: u32 = 0x98;
// 0087f990 reads byte +6 of the base form's (004181e0) component at +0x90 through this (dis
// 0087f99a, 0087f9a6).
const BASE_COMPONENT_BYTE_6: u32 = 0x005b_b4d0;
const BED: u32 = 0x37;
const BLOCK_TAG: u32 = 0x424c_4f4b;
const BOOL_SETTING_VALUE: u32 = 0x0040_8d60;
const BUFFER_LOAD_FORM: u32 = 0x0086_48e0;
const BUFFER_LOAD_FORM_ID: u32 = 0x0086_48a0;
const BUFFER_LOAD_SIZE: u32 = 0x0086_4a60;
const BUFFER_POSITION: u32 = 0x0082_5c00;
const BUFFER_READ: u32 = 0x0086_4980;
const BUFFER_SAVE_FORM: u32 = 0x0086_5df0;
const BUFFER_SAVE_SIZE: u32 = 0x0086_5ff0;
const BUFFER_START_SIZE: u32 = 0x0086_5f20;
const BUFFER_WRITE: u32 = 0x0086_5e50;
const BYTE_SETTINGS_ON: [(u32, u8); 3] = [
    (SETTING_THREADED, 0),
    (SETTING_NO_DETECTION, 0),
    (SETTING_NO_MOVEMENT, 0),
];
const GAME_CALENDAR: u32 = 0x011d_e7b8;
const CALENDAR_DAY_GLOBAL: u32 = 8;
const CALENDAR_DAYS_PASSED: u32 = 0x18;
const GLOBAL_VALUE: u32 = 0x24;
const GLOBAL_VALUE_OF: u32 = 0x0052_6ac0;
const CALENDAR_GET_HOUR: u32 = 0x0086_7da0;
const CALENDAR_MONTH: u32 = 0x0086_7d20;
const CALENDAR_YEAR: u32 = 0x0086_7c60;
const CELL_FLAG_0: u32 = 0x0042_5fd0;
const CELL_GET_WORLD_SPACE: u32 = 0x0054_ddd0;
const CHAIR: u32 = 0x36;
const CHOICE_ARRAY_DESTROY_ITEMS: u32 = 0x0072_ba80;
const CHOICE_ARRAY_GROW: u32 = 0x006f_31f0;
const CHOICE_ARRAY_MOVE_ITEMS: u32 = 0x006c_8bd0;
const CHOICE_FULL_SCORE: u32 = 0x0084_e3a0;
const CHOICE_SET_FULL_SCORE: u32 = 0x0041_fd00;
const CHOICE_TARGET: u32 = 0x0055_9450;
const CHOOSE_STRATEGY: u32 = 0x0099_00f0;
const CLAMP_ANGLE: u32 = 0x004b_1480;
const CLEANUP_OWNER: u32 = 0x011c_3f2c;
const CLEANUP_TEST: u32 = 0x0042_26e0;
const CLUSTER_AT: u32 = 0x006a_7ad0;
const CLUSTER_DELAY: u32 = 0x011a_4d30;
const CLUSTER_DISABLE: u32 = 0x011a_4d34;
const CLUSTER_RADIUS: u32 = 0x011a_4d2c;
const CLUSTER_SEARCH: u32 = 0x0071_9b20;
const COLLECT_TELEPORT_DOORS: u32 = 0x006d_9350;
const COMBAT_MANAGER: u32 = 0x011f_1958;
const COMBAT_MODE: u32 = 0x81;
const COMBAT_TIME: u32 = 0x0043_5dd0;
const CONTAINER_CHANGES: u32 = 0x0041_8520;
const CONTROLLER_GROUP: u32 = 0x004f_b070;
const CONTROLLER_TARGET: u32 = 0x0040_30b0;
const COST_LIMIT: u32 = 0x0108_dbf0;
const COVER_MIN_DISTANCE_SQUARED_DOUBLE: u32 = 0x0106_cd60;
const CREATE_THREAD_SAFE_FILES: u32 = 0x0046_2ee0;
const CRIME_AGE_SETTING: u32 = 0x011c_d39c;
const CRIME_LIST: u32 = 0x0041_cf00;
const CRIME_TARGET: u32 = 0x0044_ddc0;
const CRITICAL_SECTION_ENTER: u32 = 0x0045_38a0;
const CRITICAL_SECTION_LEAVE: u32 = 0x0045_38c0;
const CURRENT_TARGET_MARKER: u32 = 0x40;
const CURRENT_TARGET_OBJECT: u32 = 0x3c;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const DEBUG_PRINT: u32 = 0x005b_5e40;
const DEFAULT_HEIGHT: u32 = 0x0101_e704;
const DEFAULT_SNEAK_HEIGHT: u32 = 0x0101_e6ec;
const DEFAULT_TOTAL_TIME: u32 = 0x0104_e0e8;
const DELAY_CAP: u32 = 0x0101_712c;
const DIALOGUE_MANAGER: u32 = 0x011f_1708;
const DISTANCE_SQUARED: u32 = 0x0052_7a40;
const DISTANCE_TO: u32 = 0x0057_23b0;
const DOOR_TELEPORT_REFERENCE: u32 = 0x0056_8e50;
const EIGHT_DOUBLE: u32 = 0x0102_40b0;
const ELAPSED_LIMIT: u32 = 0x0101_7b70;
const ELEMENT_TARGET: u32 = 0x0055_8dd0;
const EMPTY_DESTRUCTOR: u32 = 0x0048_3710;
const ENUM_REFERENCES_CLOSE_TO_POINT: u32 = 0x0046_f280;
const ERROR: u32 = 0x0040_fbe0;
const ERROR_PRINT: u32 = 0x0040_fbe0;
const EVALUATE_POINT: u32 = 0x80;
const EXTRA_DATA: u32 = 0x005d_43c0;
const EXTRA_DATA_0X51: u32 = 0x0041_e410;
const EXTRA_DATA_0X6F: u32 = 0x0041_fe90;
const EXTRA_DATA_LIST: u32 = 0x005d_43c0;
const FACTION_RELEASE: u32 = 0x0047_eb90;
const FAKE_IS_ACTOR: u32 = 0x7000_0100;
const FAKE_SLOT_160: u32 = 0x7000_0308;
const FAKE_SLOT_24: u32 = 0x7000_0300;
const FAKE_SLOT_25C: u32 = 0x7000_0304;
const FIND_CLOSEST_POINT_ON_NAVMESH: u32 = 0x006d_6f80;
const FIND_INDEX: u32 = 0x0071_9b20;
const FIVE_DOUBLE: u32 = 0x0102_0998;
const FLEE_ALLOCATE: u32 = 0x0040_1000;
const FLEE_FORM_ID: u32 = 0x0084_e3a0;
const FLEE_LIST_COUNT: u32 = 0x005a_e380;
const FLEE_LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
const FLEE_PLAYER: u32 = 0x011d_ea3c;
const FLEE_RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const FLEE_SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const FLEE_SAVE_NUMERIC_ID: u32 = 0x0048_4d20;
const FLEE_ZERO_POINT: u32 = 0x011f_426c;
const FLOAT_AT_0: u32 = 0x006a_7f50;
const FLOAT_MAX: u32 = 0x0040_4010;
const FOOD: u32 = 0x35;
const FORM_FOR_ID: u32 = 0x0048_39c0;
const FORM_ID: u32 = 0x0084_e3a0;
const FORM_OF_ID: u32 = 0x0048_39c0;
const FORM_TYPE: u32 = 0x0040_1170;
const FORM_TYPE_BYTE: u32 = 0x0040_1170;
const FOUR_DOUBLE: u32 = 0x0101_db80;
const FOUR_THOUSAND_NINETY_SIX_DOUBLE: u32 = 0x0101_7a10;
const FTOL: u32 = 0x00ec_62c0;
const FUNCTOR_CONSTRUCT: u32 = 0x004b_0680;
const FURNITURE_CAN_SIT_ON: u32 = 0x0050_93f0;
const FURNITURE_CAN_SLEEP_ON: u32 = 0x0050_9420;
const FURNITURE_MARKER_FIND: u32 = 0x00c5_4400;
const FURNITURE_MARKER_VALUE: u32 = 0x0050_9490;
const GAME: u32 = 0x0500_0000;
const GAME_TIME: u32 = 0x0043_5dd0;
const GAME_TIME_NOW: u32 = 0x0043_5dd0;
const GET_MARKER_USED: u32 = 0x0056_7f80;
const GET_PROCESS: u32 = 0x008d_8520;
const GET_TARGET: u32 = 0x0040_30b0;
const GET_WORLD_LOCATION: u32 = 0x0057_5650;
const GROUP_ARRAY_SIZE: u32 = 0x0044_ddc0;
const GROUP_COMBAT_MANAGER: u32 = 0x011f_1958;
const GROUP_MINUS_ONE: u32 = 0x0101_2054;
const GROUP_OPERATOR_DELETE: u32 = 0x0040_1030;
const GROUP_OPERATOR_NEW: u32 = 0x00aa_13e0;
const GROUP_SAVE_BYTES: u32 = 0x0086_5e50;
const HALF_FLOAT: u32 = 0x0101_6248;
const HANDLE_COUNT: u32 = 0x7000_0010;
const HANDLE_END: u32 = 0x7000_0018;
const HANDLE_MOB: u32 = 0x7000_0014;
const HK_INIT_THREAD: u32 = 0x00cb_b930;
const HK_QUIT_THREAD: u32 = 0x00cb_b990;
const HOURS_PER_DAY: u32 = 0x0103_56d8;
const HUNDRED: u32 = 0x0101_6410;
const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
const HUNDRED_TWENTY_DOUBLE: u32 = 0x0107_18b8;
const IDLE_COLLECTION_TEST: u32 = 0x0047_9fb0;
const FIRST_IDLE_COLLECTION_VALUE: u32 = 0x0047_9e80;
const INVENTORY_GET_BEST_FOOD: u32 = 0x004c_afe0;
const IS_POWER_ATTACK_ACTION: u32 = 0x005f_2670;
const ITEM_KIND: u32 = 0x0055_9450;
const KNOWN_ACTORS: u32 = 0x1c;
const LAST_TIME_CHANGED: u32 = 0x14;
const LIST_ADD: u32 = 0x005a_e3d0;
const LIST_APPEND: u32 = 0x005a_e3d0;
const LIST_CONTAINS: u32 = 0x005f_65d0;
const LIST_COUNT: u32 = 0x005a_e380;
const LIST_DELETE: u32 = 0x0047_02f0;
const LIST_DESTRUCT: u32 = 0x0046_ffb0;
const LIST_EMPTY: u32 = 0x0082_56d0;
const LIST_IS_EMPTY: u32 = 0x0082_56d0;
const LIST_ITEM: u32 = 0x0068_15c0;
const LIST_NEXT: u32 = 0x0072_6070;
const LIST_REMOVE: u32 = 0x0090_5330;
const LIST_REMOVE_ALL: u32 = 0x0047_0470;
const LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
const LIST_SET_ITEM: u32 = 0x0072_6c60;
const LOADED_FORM: u32 = 0x004f_d3c0;
const LOADED_REFERENCES: u32 = 0x011c_95c8;
const LOAD_DATA: u32 = 0x0086_4980;
const LOAD_DATA_OLD: u32 = 0x0048_4d00;
const LOAD_FORM_ID: u32 = 0x0086_48e0;
const LOAD_GAME_DATA_OLD: u32 = 0x0048_4d00;
const LOAD_NUMERIC_ID: u32 = 0x0048_4d40;
const LOAD_RECORD: u32 = 0x004f_d3c0;
const LOAD_VARIABLE_SIZED_VALUE: u32 = 0x0086_4a60;
const LOCATION: u32 = 0x10;
const LOCATION_ARRAY_ADD: u32 = 0x006c_f1b0;
const LOCATION_ARRAY_DESTRUCT: u32 = 0x006f_2bb0;
const LOCATION_LOADED: u32 = 0x0052_7a00;
const LOCATION_TARGET_DISTANCE_SETTING: u32 = 0x011c_f0d8;
const LOG_MESSAGE: u32 = 0x005b_5e40;
const LOOKUP_FORM: u32 = 0x0048_39c0;
const LOS_GRID_MAP_APPLY: u32 = 0x006d_7ca0;
const LOS_GRID_MAP_CONSTRUCT: u32 = 0x006e_01d0;
const LOS_GRID_MAP_SAVE: u32 = 0x006e_0c40;
const LOS_GRID_MAP_STEP: u32 = 0x006e_05b0;
const LOS_GRID_MAP_UPDATE: u32 = 0x006e_0320;
const LOS_SEARCH_LIMIT: u32 = 0x0108_e060;
const MANAGER: u32 = 0x7300_0000;
const MAX_FLOAT: u32 = 0x0108_d540;
/// The `FLT_MAX` a time stamp's save and load test against (`CombatTimeStamp::SaveGame`, 009a5f90).
const TIME_STAMP_LIMIT: u32 = 0x0108_e360;
const TIME_STAMP_LIMIT_PAGE: u32 = 0x0108_e000;
const ACTIVITY_WAIT_MAX: u32 = 0x0101_6970;
const MEMBER_AT: u32 = 0x006d_ad90;
const MEMBER_OF_GROUP: u32 = 0x0098_8790;
const MEMORY_SYSTEM_GET_INSTANCE: u32 = 0x00cb_bfc0;
const MEMORY_SYSTEM_INIT: u32 = 0x7000_0100;
const MEMORY_SYSTEM_QUIT: u32 = 0x7000_0110;
const MEMSET: u32 = 0x0040_3d30;
const MINUS_ONE: u32 = 0x0101_2054;
const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
const MOBILE_OBJECT_GET_CURRENT_PACKAGE: u32 = 0x0093_44a0;
const MOVE_COUNT: u32 = 0x0042_f5a0;
const MOVE_MODE_1_WALK_MULT: u32 = 0x0101_6088;
const MOVE_MODE_4_RUN_MULT: u32 = 0x0103_20e4;
const MOVE_MODE_FLAGS: u32 = 0x011a_4884;
const MOVER_SLOTS: u32 = 0x7600_0000;
const N023_VTABLE: u32 = 0x0e00_0000;
const N025_EXTERNAL: &[u32] = &[
    0x0040_1000,
    0x0040_1030,
    0x0040_1050,
    0x0040_1170,
    0x0040_30b0,
    0x0040_30d0,
    0x0040_3e20,
    0x0040_4010,
    0x0040_8840,
    0x0040_8d60,
    0x0040_ebd0,
    0x0041_81e0,
    0x0041_86f0,
    0x0041_8b10,
    0x0042_e800,
    0x0042_eb40,
    0x0043_5dd0,
    0x0043_5de0,
    0x0043_5e00,
    0x0043_7b90,
    0x0043_9e90,
    0x0043_9ef0,
    0x0043_a2b0,
    0x0043_a320,
    0x0043_a390,
    0x0044_1110,
    0x0044_ddc0,
    0x0045_36e0,
    0x0045_3700,
    0x0045_7910,
    0x0045_7990,
    0x0045_79e0,
    0x0045_bb20,
    0x0046_1110,
    0x0046_1580,
    0x0047_7ba0,
    0x0047_d0b0,
    0x0047_eeb0,
    0x0048_3710,
    0x0048_39c0,
    0x0048_73d0,
    0x0048_d150,
    0x0048_ee50,
    0x0049_3bb0,
    0x0049_5460,
    0x0049_f210,
    0x004a_0bd0,
    0x004a_0c10,
    0x004a_7290,
    0x004b_13c0,
    0x004b_15e0,
    0x004b_3800,
    0x004b_9ba0,
    0x004b_cdb0,
    0x004c_0c30,
    0x004d_ff00,
    0x004f_8960,
    0x004f_9bf0,
    0x004f_b070,
    0x004f_f7e0,
    0x0050_21a0,
    0x0050_7610,
    0x0050_76c0,
    0x0050_7b00,
    0x0051_b840,
    0x0052_5980,
    0x0052_71f0,
    0x0052_72d0,
    0x0052_73c0,
    0x0052_7a40,
    0x0052_7b70,
    0x0052_7ba0,
    0x0054_07b0,
    0x0054_6a90,
    0x0055_9450,
    0x0055_e200,
    0x0056_4db0,
    0x0056_7790,
    0x0056_7d20,
    0x0056_8e50,
    0x0056_9160,
    0x0057_5650,
    0x0057_5ca0,
    0x0057_85e0,
    0x0058_6150,
    0x0058_9850,
    0x005a_00a0,
    0x005a_4320,
    0x005c_3420,
    0x005d_43c0,
    0x005d_8a70,
    0x005d_c960,
    0x005e_04c0,
    0x005e_04f0,
    0x005e_58f0,
    0x0063_3c90,
    0x0063_77e0,
    0x0064_50c0,
    0x0064_6060,
    0x0067_fdb0,
    0x0068_15c0,
    0x0068_efb0,
    0x0069_50d0,
    0x0069_e390,
    0x0069_ef80,
    0x006a_2770,
    0x006a_6eb0,
    0x006a_7ad0,
    0x006a_7f50,
    0x006a_9540,
    0x006a_bbb0,
    0x006a_bc50,
    0x006b_3160,
    0x006b_3eb0,
    0x006b_7f20,
    0x006b_a6e0,
    0x006c_ee30,
    0x006d_1bc0,
    0x006d_2c20,
    0x006d_2c40,
    0x006d_30b0,
    0x006d_30e0,
    0x006d_3100,
    0x006d_3120,
    0x006d_3150,
    0x006d_3280,
    0x006d_3370,
    0x006d_3ac0,
    0x006d_5490,
    0x006d_61e0,
    0x006d_62e0,
    0x006d_6d90,
    0x006d_6f80,
    0x006d_7490,
    0x006d_7a40,
    0x006d_9350,
    0x006d_ad40,
    0x006d_ad70,
    0x006d_ad90,
    0x006d_bde0,
    0x006d_be40,
    0x006d_bee0,
    0x006d_bfc0,
    0x006d_cbb0,
    0x006d_cd70,
    0x006d_ce10,
    0x006d_d0d0,
    0x006d_d4f0,
    0x006d_ed70,
    0x006e_2420,
    0x006e_4080,
    0x006e_4320,
    0x006e_4340,
    0x006e_4360,
    0x006e_43e0,
    0x006e_4430,
    0x006e_4570,
    0x006e_4740,
    0x006e_4820,
    0x006e_4840,
    0x006e_4a50,
    0x006e_4bf0,
    0x006e_4ef0,
    0x006e_4f10,
    0x006e_4f90,
    0x006e_4fb0,
    0x006e_5ee0,
    0x006e_b9d0,
    0x006e_bf30,
    0x0070_31c0,
    0x0070_58c0,
    0x0070_5b10,
    0x0071_7e50,
    0x0071_9b20,
    0x0072_ba80,
    0x0078_81d0,
    0x007a_f430,
    0x0081_9a50,
    0x0082_5c00,
    0x0084_4160,
    0x0084_5460,
    0x0084_54f0,
    0x0084_e3a0,
    0x0086_48a0,
    0x0086_48e0,
    0x0086_4980,
    0x0086_4a60,
    0x0086_5db0,
    0x0086_5df0,
    0x0086_5e50,
    0x0086_5f60,
    0x008a_6650,
    0x008d_8520,
    0x008e_eaa0,
    0x0097_ede0,
    0x0097_ee90,
    0x0097_fd40,
    0x0099_5890,
    0x009a_0240,
    0x009a_0260,
    0x00aa_13e0,
    0x00ec_43fb,
    // Callees of this file's older functions that the batch n025_calls directly.
    0x00aa_6060,
    0x006a_7af0,
    0x0042_fc00,
    0x0072_6bf0,
];
const N025_OWNER_SLOTS: u32 = 0x0320_0000;
const N025_SIGHT_SLOTS: u32 = 0x0330_0000;
const N025_SLOTS: u32 = 0x0300_0000;
const N025_VTABLE: u32 = 0x0200_0000;
const NEXT_TIME_TO_CHANGE_LOCATIONS: u32 = 0x1c;
const NEXT_TIME_TO_SCAN_WORLD: u32 = 0x30;
const NINETY: u32 = 0x0102_49d8;
const NINE_TENTHS_DOUBLE: u32 = 0x0106_b9e8;
const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;
const NI_POINTER_GET: u32 = 0x0055_9450;
const NODE_DATA: u32 = 0x0068_15c0;
const NODE_ITEM: u32 = 0x0068_15c0;
const NODE_NEXT: u32 = 0x0062_d990;
const NODE_NEXT_OR_VALUE: u32 = 0x0072_6070;
const NODE_PARENT: u32 = 0x0044_edb0;
const NODE_SET_ITEM: u32 = 0x0072_6c60;
const NOW: f32 = 100.0;
const OBJECT_AT_0X68: u32 = 0x008d_8520;
const ONE_AND_A_HALF_DOUBLE: u32 = 0x0101_6ff0;
const ONE_DOUBLE: u32 = 0x0101_2070;
const ONE_MILLION_FLOAT: u32 = 0x0108_cb00;
const ONE_TENTH: u32 = 0x0101_ffa0;
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_NEW_SMALL: u32 = 0x0040_1000;
const OUT_OF_RANGE_DIVISOR_DOUBLE: u32 = 0x0102_f078;
const OWNER_EXTRA: u32 = 0x7300_0077;
const PACKAGE_CONSTRUCT: u32 = 0x0067_07c0;
const PACKAGE_COPY: u32 = 0x0067_3290;
const PACKAGE_DESTRUCT: u32 = 0x0067_08b0;
const PACKAGE_GET_LOCATION_CELL: u32 = 0x0067_5c20;
const PACKAGE_GET_LOCATION_COORD: u32 = 0x0067_5de0;
const PACKAGE_LOAD: u32 = 0x0067_9340;
const PACKAGE_LOCATION_GET_LOC_REFERENCE: u32 = 0x0067_f390;
const PACKAGE_LOCATION_GET_LOC_TYPE: u32 = 0x0067_8ca0;
const PACKAGE_LOCATION_RADIUS: u32 = 0x0067_6280;
const PACKAGE_PLAYER: u32 = 0x7500_0000;
const PACKAGE_SAVE: u32 = 0x0067_9120;
const PACKAGE_SAVE_SIZE: u32 = 0x0067_8fd0;
const PACKAGE_TARGET: u32 = 0x0067_1d10;
const PATHING_LOCATION_DESTRUCT: u32 = 0x004f_f7e0;
const PATHING_LOCATION_FROM_ACTOR: u32 = 0x006d_cd70;
const PATHING_LOCATION_FROM_POINT: u32 = 0x006d_cee0;
const PATHING_LOCATION_RESOLVE: u32 = 0x006d_d6f0;
const PATHING_LOCATION_SET_POINT: u32 = 0x006f_4ed0;
const PICKUP_TARGET_NEAR_DOUBLE: u32 = 0x0108_cb08;
const PLACEMENT_NEW: u32 = 0x006e_6da0;
const PLACE_BLOCK: u32 = 0x006e_6da0;
const PLAN_TIMER_DELAY: u32 = 0x0101_e2bc;
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_IN_COMBAT: u32 = 0xdf0;
const PLAYER_SLEEP_TIME: u32 = 0x654;
const POINTER_ARRAY_CONSTRUCT: u32 = 0x005e_04c0;
const POINTER_ARRAY_DESTRUCT: u32 = 0x005e_04f0;
const POINTS_EQUAL: u32 = 0x0043_90c0;
const DEFAULT_ACTIVITY_POINT: u32 = 0x011f_426c;
const POINT_ACCUMULATE: u32 = 0x0063_c8a0;
const POINT_ADD: u32 = 0x0043_9e90;
const POINT_DIVIDE_IN_PLACE: u32 = 0x0049_41c0;
const POINT_LENGTH_SQUARED: u32 = 0x004a_7290;
const POINT_NO_OP: u32 = 0x0068_15c0;
const POINT_SCALE: u32 = 0x0045_bb20;
const POINT_SUBTRACT: u32 = 0x0043_9ef0;
const POOL_COMPARE_EXCHANGE: u32 = 0x0043_b460;
const POOL_DEBUG_CHECK: u32 = 0x0040_fbe0;
const POSITION_DIFFERENCE: u32 = 0x0043_9ef0;
const POTENTIAL_TARGETS: u32 = 0x20;
const PREV_TARGET_CHANGED_TIME_STAMP: u32 = 0x48;
const PREV_TARGET_OBJECT: u32 = 0x44;
const PRINT: u32 = 0x005b_5e40;
const PRINT_TEXT: u32 = 0x0040_6d00;
const PROCEDURE: u32 = 0x08;
const PROCEDURES_FOR_ACTIVITIES: u32 = 0x011a_5f3c;
const PROCEDURE_DURATION: u32 = 0x0c;
const GET_PROCEDURE_DURATION: u32 = 0x0064_35c0;
const PROCEDURE_WEIGHT: u32 = 0x5c;
const PROCESS_COMBAT_STATE: u32 = 0x0058_6150;
const PROCESS_FLAG_BIT_3: u32 = 0x0040_13e0;
const PROCESS_LISTS: u32 = 0x011e_0e80;
const PUSH_SLOT: u32 = 0x7000_0040;
const QUARTER_PI_DOUBLE: u32 = 0x0103_b100;
const QUEUE_DRAIN: u32 = 0x7000_0030;
const QUEUE_RUN: u32 = 0x7000_0020;
const RAND: u32 = 0x00ec_adb8;
const RANDOM_FLOAT: u32 = 0x0047_6b70;
const RANDOM_DRAW: u32 = 0x00aa_5230;
const RANDOM_GENERATOR_MADE: u32 = 0x011c_4b4c;
const RANGE_SQUARED_DOUBLE: u32 = 0x0108_d658;
const RAW_WRITE: u32 = 0x0085_79b0;
const READ: u32 = 0x0085_79e0;
const REFERENCE_BASE_FORM: u32 = 0x007a_f430;
const REFERENCE_CELL: u32 = 0x008d_6f30;
const REFERENCE_FLAG_0X20: u32 = 0x0044_0d80;
const REFERENCE_FLAG_0X4000: u32 = 0x0040_77c0;
const REFERENCE_FLAG_0X800: u32 = 0x0044_0da0;
const REFERENCE_GET_FIRST_FREE_MARKER_INDEX: u32 = 0x0056_82c0;
const REFERENCE_GET_MODEL_BOUND_SIZE: u32 = 0x0057_1600;
const REFERENCE_GET_OWNER: u32 = 0x0056_7790;
const REFERENCE_GET_WORLD_SPACE: u32 = 0x0057_5d70;
const REFERENCE_HAS_FREE_MARKER: u32 = 0x0056_8260;
const REFERENCE_PERSISTS: u32 = 0x0056_53d0;
const REFERENCE_IS_AN_OWNER: u32 = 0x0057_85e0;
const REFERENCE_SPACE: u32 = 0x0057_5ca0;
const REFERENCE_TEST: u32 = 0x0057_b500;
const REFERENCE_VALUE: u32 = 0x0056_9b80;
const REFR_GET_SCALE: u32 = 0x0056_7400;
const REF_FLEE_TO: u32 = 0xa4;
const REF_PERSISTS: u32 = 0x0056_53d0;
const FIRST_REFERENCE_CHECK: u32 = 0x0044_0d80;
const SECOND_REFERENCE_CHECK: u32 = 0x0044_0da0;
const RESTORE_AMOUNT: u32 = 0x0101_62c0;
const RETURN_THIS: u32 = 0x0068_15c0;
const ROUTER_SET_WORD_C: u32 = 0x0041_fd00;
const ROUTER_WORD: u32 = 0x0044_edb0;
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const SAVED_FORM: u32 = 0x004f_d3e0;
const SAVE_DATA: u32 = 0x0086_5e50;
const SAVE_DATA_OLD: u32 = 0x0048_4ce0;
const SAVE_DEBUG_SETTING: u32 = 0x011d_e4e8;
const SAVE_FORM_ID: u32 = 0x0086_5df0;
const SAVE_FORM_ID_PLAIN: u32 = 0x0086_5db0;
const SAVE_NUMERIC_ID: u32 = 0x0085_7a10;
const SAVE_RECORD: u32 = 0x004f_d3e0;
const SAVE_SIZED_VALUE: u32 = 0x0086_5f60;
const SAVE_VARIABLE_SIZED_VALUE: u32 = 0x0086_5f60;
const SCORE: u32 = 0x0064_7b70;
const SCRAP_ALIGNMENT: u32 = 0x010a_2720;
const SCRAP_ALLOCATE: u32 = 0x00aa_54a0;
const SEARCH_AREA_MARGIN: u32 = 0x0102_e430;
const SEARCH_AREA_MOVE_LIMIT: u32 = 0x0101_7a10;
const SEARCH_DOOR_AT: u32 = 0x006a_1440;
const SEARCH_DOOR_ELEMENT: u32 = 0x006a_7af0;
const SEARCH_LOCATION_ADD: u32 = 0x006b_fd40;
const SEARCH_LOCATION_AT: u32 = 0x0098_8770;
const SEARCH_LOCATION_COUNT: u32 = 0x0098_8750;
const SEARCH_LOCATION_ELEMENT: u32 = 0x0098_ebc0;
const SEARCH_LOCATION_SLOT: u32 = 0x006b_f670;
const SEARCH_RADIUS_TABLE: u32 = 0x011a_4d38;
const SEND_MESSAGE: u32 = 0x00fd_f28c;
const SETTING_BOOL_VALUE: u32 = 0x0040_8d60;
const SETTING_BYTE: u32 = 0x0040_8d60;
const SETTING_DIALOGUE_RANGE: u32 = 0x011c_cf38;
const SETTING_FLOAT: u32 = 0x0040_3e20;
const SETTING_FLOAT_VALUE: u32 = 0x0040_3e20;
const SETTING_INT: u32 = 0x0043_d4d0;
const SETTING_NO_DETECTION: u32 = 0x011d_fc70;
const SETTING_NO_MOVEMENT: u32 = 0x011d_fb88;
const SETTING_PREVIOUS_TARGET_SECONDS: u32 = 0x011c_db3c;
const SETTING_RADIUS: u32 = 0x011c_d3f0;
const SETTING_SCAN_DELAY_A: u32 = 0x011c_df60;
const SETTING_SCAN_DELAY_B: u32 = 0x011c_d0a4;
const SETTING_SPLIT_UPDATE: u32 = 0x011c_3ea4;
const SETTING_THREADED: u32 = 0x011d_fb68;
const SETTING_VALUE: u32 = 0x0040_3e20;
const SET_LOCATION_REFERENCE: u32 = 0x0067_f3c0;
const SET_MARKER_RESERVED: u32 = 0x0056_8150;
const SET_TARGETED: u32 = 0x0056_4db0;
const SET_TARGET_REFERENCE: u32 = 0x0068_0110;
const SHOULD_PICK_NEW_PROCEDURE: u32 = 0x34;
const SHOW_WINDOW: u32 = 0x00fd_f288;
const SIGNED_MIN: u32 = 0x004a_8f20;
const SIMPLE_ARRAY_INIT: u32 = 0x006b_3eb0;
const SIXTEEN_THOUSAND_THREE_HUNDRED_EIGHTY_FOUR: u32 = 0x0106_6510;
const SIXTY: u32 = 0x0101_2638;
const SIXTY_FOUR: u32 = 0x0101_e6ec;
const SLOT_100: u32 = 0x0300_0100;
const SLOT_130: u32 = 0x0300_0130;
const SLOT_22C: u32 = 0x0300_022c;
const SPECIAL_BASE_B: u32 = 0x011c_a244;
const SQUARED_LENGTH: u32 = 0x004a_7290;
const SQUARE_ROOT: u32 = 0x0045_79e0;
const STATE: u32 = 0x04;
const STATE_COMBAT_STRENGTH: u32 = 0x0045_3700;
const STEP_LISTS: u32 = 0x011f_13d0;
const STRATEGY_DELAY: u32 = 0x0101_712c;
const STRATEGY_INDEX: u32 = 0x0072_6070;
const TARGET_COUNT: u32 = 0x005a_4320;
const TASKLET_BASE_CONSTRUCTOR: u32 = 0x006c_7850;
const TASKLET_OFFSETS: [u32; 6] = [0x00, 0x40, 0x78, 0xbc, 0xf8, 0x138];
const TASKS_FREE: u32 = 0x7000_0130;
const TASKS_GET_PROCESS: u32 = 0x008d_8520;
const TASKS_NODE_NEXT: u32 = 0x0072_6070;
const TASKS_OPERATOR_NEW: u32 = 0x0040_1000;
const TASKS_PLAYER_CHARACTER: u32 = 0x011d_ea3c;
const TASKS_PROCESS_LISTS: u32 = 0x011e_0e80;
const TASKS_SETTING_INT: u32 = 0x0043_d4d0;
const TASKS_ZERO: u32 = 0x0101_2060;
const TASK_RING: u32 = 0x011d_fb98;
const TELEPORT_DOOR: u32 = 0xa0;
const TELEPORT_WORLD_LOCATION: u32 = 0x0043_a390;
const TEN_DOUBLE: u32 = 0x0102_0758;
const TES_FACTION_TYPE: u32 = 0x0118_4704;
const THOUSAND: u32 = 0x0101_7b70;
const THOUSAND_TWENTY_FOUR: u32 = 0x0102_36e0;
const THREAD_MANAGER: u32 = 0x011d_fc24;
const THREAD_SAFE_FILES_OWNER: u32 = 0x011c_3f2c;
const THREE: u32 = 0x0101_7718;
const THREE_DOUBLE: u32 = 0x0102_1928;
const THREE_QUARTERS_DOUBLE: u32 = 0x0101_de30;
const TIMER_NOW: u32 = 0x0082_5c00;
const TIMER_RESET: u32 = 0x0091_0b10;
const TIMER_SAVE: u32 = 0x009a_5eb0;
const TIMER_START: u32 = 0x008d_7f40;
const TIME_STAMP_AGE: u32 = 0x0043_5e00;
const TIME_STAMP_CONSTRUCT: u32 = 0x0043_00a0;
const TIME_STAMP_ELAPSED: u32 = 0x0043_5e00;
const TIME_STAMP_SAVE: u32 = 0x009a_5f90;
const TIME_STAMP_SET: u32 = 0x0043_5de0;
const TIME_STAMP_VALUE: u32 = 0x006a_7f50;
const TIME_STAMP_ZERO: u32 = 0x0043_00a0;
const TOTAL_TIME: u32 = 0x18;
const TREE_INSERT_ITEM: u32 = 0x1100;
const TREE_ITEM_MASK: u32 = 0x27;
const TREE_LAST: u32 = 0xffff_0002;
const TREE_TEXT: u32 = 0x0046_4f30;
const TWENTY: u32 = 0x0101_7868;
const TWENTY_DOUBLE: u32 = 0x0102_fc70;
const TWO: u32 = 0x0101_62c0;
const TWO_AND_QUARTER_DOUBLE: u32 = 0x0108_d6e8;
const TWO_DOUBLE: u32 = 0x0101_1590;
const TWO_FLOAT: u32 = 0x0101_62c0;
const TWO_HUNDRED_FIFTY_SIX: u32 = 0x0103_2adc;
const TWO_THOUSAND_FORTY_EIGHT: u32 = 0x0101_8bfc;
const UPDATE_ENABLED: u32 = 0x011a_4880;
const UPDATE_WINDOW: u32 = 0x00fd_f284;
const UP_VECTOR: u32 = 0x011a_9484;
const USE_BLOCKS: u32 = 0x0086_2110;
const USE_SAVE_GAME_BLOCKS: u32 = 0x0086_2110;
const VECTOR_CONSTRUCTOR: u32 = 0x0040_1050;
const WORD_AT_4: u32 = 0x0072_6070;
const WORD_AT_8: u32 = 0x0044_ddc0;
const WORLD_LOCATION_CONSTRUCT: u32 = 0x0097_ede0;
const WORLD_LOCATION_DISTANCE: u32 = 0x0052_7a80;
const WORLD_LOCATION_GET_CELL_OR_WORLD: u32 = 0x0052_7990;
const WORLD_LOCATION_SAVE: u32 = 0x0052_7b70;
const WORLD_STATE_IS_TRUE: u32 = 0x009a_adc0;
const WRITE: u32 = 0x0085_79b0;
const WRITE_POSITION: u32 = 0x0082_5c00;
const ZERO: u32 = 0x0101_2060;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const COORDINATION_CALLS: &[u32] = &[
    0x0070_14e0,
    0x0043_5e00,
    CHOICE_ARRAY_DESTROY_ITEMS,
    CHOICE_ARRAY_MOVE_ITEMS,
    0x0040_1460,
    0x0041_8520,
    0x0042_e800,
    0x0042_fc00,
    0x0045_cd60,
    0x0047_6c00,
    0x0047_bcf0,
    0x0052_72b0,
    0x005b_b4d0,
    0x005f_2370,
    0x0049_5740,
    0x005f_65d0,
    0x00cb_bfc0,
    0x00cb_b930,
    0x0053_7e90,
    0x005e_0b50,
    0x0046_2ee0,
    0x00cb_b990,
    TASKLET_BASE_CONSTRUCTOR,
    0x0040_1020,
    GLOBAL_VALUE_OF,
    FTOL,
    0x008c_7490,
    0x008c_9fb0,
    0x0086_c6a0,
    0x00c8_5770,
    SIMPLE_ARRAY_INIT,
    FIND_INDEX,
    0x0076_1540,
    0x0072_6bf0,
    0x0040_1000,
    0x0040_1030,
    0x0040_1050,
    0x0040_1170,
    0x0040_30b0,
    0x0040_3d30,
    0x0040_3e20,
    0x0040_4010,
    0x0040_6d00,
    0x0040_77c0,
    0x0040_8d60,
    0x0040_9140,
    0x0040_ebd0,
    0x0040_fbe0,
    0x0040_fc90,
    0x0040_fca0,
    0x0041_3f40,
    0x0041_81e0,
    0x0041_86f0,
    0x0041_cf00,
    0x0041_d8a0,
    0x0041_e410,
    0x0041_fd00,
    0x0041_fe90,
    0x0042_2690,
    0x0042_26e0,
    0x0042_2700,
    0x0042_2720,
    0x0042_5fd0,
    0x0042_eb40,
    0x0043_5dd0,
    0x0043_5de0,
    0x0043_7b90,
    0x0043_7bd0,
    0x0043_9e90,
    0x0043_9ef0,
    0x0043_a2b0,
    0x0043_a390,
    0x0043_b460,
    0x0043_d4d0,
    0x0044_0d80,
    0x0044_0da0,
    0x0044_1110,
    0x0044_ddc0,
    0x0044_edb0,
    0x0045_36e0,
    0x0045_79e0,
    0x0045_bb20,
    0x0046_1110,
    0x0046_4f30,
    0x0046_f280,
    0x0046_ffb0,
    0x0047_02f0,
    0x0047_0470,
    0x0047_6b70,
    0x0047_7ba0,
    0x0047_9e80,
    0x0047_9fb0,
    0x0047_c850,
    0x0047_d0b0,
    0x0047_eb90,
    0x0048_3710,
    0x0048_39c0,
    0x0048_4ce0,
    0x0048_4d00,
    0x0048_4d20,
    0x0048_4d40,
    0x0048_73d0,
    0x0048_d150,
    0x0048_f7f0,
    0x0049_3bb0,
    0x0049_41c0,
    0x0049_7280,
    0x0049_c390,
    0x004a_7290,
    0x004a_7bd0,
    0x004a_8f20,
    0x004b_0680,
    0x004b_9ba0,
    0x004f_b070,
    0x004f_d3c0,
    0x004f_d3e0,
    0x004f_f7e0,
    0x0050_93f0,
    0x0050_9420,
    0x0050_9490,
    0x0052_71f0,
    0x0052_72d0,
    0x0052_73c0,
    0x0052_7a00,
    0x0052_7a40,
    0x0052_7a80,
    0x0052_7ac0,
    0x0052_7b70,
    0x0054_6a90,
    0x0054_ddd0,
    0x0055_9450,
    0x0055_e200,
    0x0056_4db0,
    0x0056_53d0,
    0x0056_7400,
    0x0056_7790,
    0x0056_7d20,
    0x0056_9160,
    0x0057_1600,
    0x0057_23b0,
    0x0057_5610,
    0x0057_5650,
    0x0057_5ca0,
    0x0057_6d30,
    0x0057_b500,
    0x0058_6150,
    0x005a_4320,
    0x005b_5e40,
    0x005b_e5c0,
    0x005d_43c0,
    0x005e_04c0,
    0x005e_04f0,
    0x005e_3fc0,
    0x005f_2670,
    0x005f_3780,
    0x005f_4c90,
    0x005f_9b50,
    0x0063_3c90,
    0x0063_c8a0,
    0x0063_f7b0,
    0x0064_50c0,
    0x0064_7b70,
    0x0066_b0d0,
    0x0067_07c0,
    0x0067_0b30,
    0x0067_0fc0,
    0x0067_1d10,
    0x0067_1d30,
    0x0067_2fc0,
    0x0067_4d70,
    0x0067_5c20,
    0x0067_5de0,
    0x0067_6280,
    0x0067_8ca0,
    0x0067_8fd0,
    0x0067_9120,
    0x0067_9340,
    0x0067_96c0,
    0x0067_97c0,
    0x0067_f030,
    0x0067_f390,
    0x0067_f3c0,
    0x0067_f410,
    0x0067_ff70,
    0x0068_00b0,
    0x0068_0110,
    0x0068_15c0,
    0x0069_15d0,
    0x006a_1400,
    0x006a_7ad0,
    0x006a_7af0,
    0x006a_7f50,
    0x006b_7f20,
    0x006b_8fe0,
    0x006b_9130,
    0x006b_94a0,
    0x006b_9540,
    0x006c_f1b0,
    0x006d_6f80,
    0x006d_7ca0,
    0x006d_9350,
    0x006d_ad90,
    0x006d_b680,
    0x006d_b740,
    0x006d_c320,
    0x006d_cee0,
    0x006e_01d0,
    0x006e_0320,
    0x006e_05b0,
    0x006e_0c40,
    0x006e_2420,
    0x006e_3850,
    0x006e_3ad0,
    0x006e_6da0,
    0x006e_bf30,
    0x006e_cd40,
    0x006f_2290,
    0x006f_31f0,
    0x006f_4ed0,
    0x0070_31c0,
    0x0070_3490,
    0x0070_34c0,
    0x0070_58c0,
    0x0070_5cf0,
    0x0072_6070,
    0x0072_6c60,
    0x007a_f430,
    0x007b_3fa0,
    0x007c_b2e0,
    0x007d_6bb0,
    0x0081_9a50,
    0x0082_56d0,
    0x0082_5c00,
    0x0082_6b40,
    0x0082_6b90,
    0x0084_54f0,
    0x0084_b5c0,
    0x0084_d030,
    0x0084_e3a0,
    0x0085_79b0,
    0x0085_79e0,
    0x0085_7a10,
    0x0086_2110,
    0x0086_48a0,
    0x0086_48e0,
    0x0086_4980,
    0x0086_4a60,
    0x0086_5db0,
    0x0086_5df0,
    0x0086_5e50,
    0x0086_5f20,
    0x0086_5f60,
    0x0086_5ff0,
    0x0086_7c60,
    0x0086_7d20,
    0x0086_7d60,
    0x0086_7da0,
    0x0087_7a30,
    0x0087_f990,
    0x0088_1680,
    0x0088_4f80,
    0x0088_59e0,
    0x0088_b510,
    0x0088_b5a0,
    0x0088_c600,
    0x0089_1d30,
    0x0089_7910,
    0x008a_0d10,
    0x008a_61b0,
    0x008a_6650,
    0x008a_cbe0,
    0x008b_0520,
    0x008b_06d0,
    0x008b_3880,
    0x008b_38d0,
    0x008b_3b90,
    0x008b_3bf0,
    0x008b_c700,
    0x008b_c860,
    0x008b_c9d0,
    0x008b_e1b0,
    0x008c_82a0,
    0x008c_8830,
    0x008c_89a0,
    0x008c_8ae0,
    0x008c_8fd0,
    0x008c_9020,
    0x008c_9170,
    0x008c_9a20,
    0x008c_9a50,
    0x008c_9d70,
    0x008c_9e40,
    0x008c_a680,
    0x008c_a7c0,
    0x008d_6f30,
    0x008d_7f40,
    0x008d_8520,
    0x008d_f040,
    0x008d_f900,
    0x0090_1c50,
    0x0090_3600,
    0x0090_57d0,
    0x0092_b440,
    0x0093_1850,
    0x0093_44a0,
    0x0093_e510,
    0x0094_4460,
    0x0094_df60,
    0x0096_11e0,
    0x0096_6f20,
    0x0096_7350,
    0x0096_8670,
    0x0096_a2b0,
    0x0096_a2d0,
    0x0096_e3c0,
    0x0097_19e0,
    0x0097_22e0,
    0x0097_26e0,
    0x0097_2740,
    0x0097_27c0,
    0x0097_ae90,
    0x0097_ef30,
    0x0097_f220,
    0x0097_fd40,
    0x0098_0070,
    0x0098_00e0,
    0x0098_4f60,
    0x0098_5ae0,
    0x0098_65d0,
    0x0098_6a80,
    0x0098_ad70,
    0x0098_adb0,
    0x0098_add0,
    0x0098_afb0,
    0x0098_b100,
    0x0098_dc00,
    0x0098_dc40,
    0x0098_ebc0,
    0x0099_0890,
    0x0099_4250,
    0x0099_47f0,
    0x0099_48b0,
    0x0099_48d0,
    0x0099_4e60,
    0x0099_4ea0,
    0x0099_50a0,
    0x0099_5760,
    0x0099_5780,
    0x0099_57c0,
    0x0099_5db0,
    0x0099_5dd0,
    0x0099_5e30,
    0x0099_5ef0,
    0x0099_62d0,
    0x0099_62f0,
    0x0099_6320,
    0x0099_66c0,
    0x0099_66f0,
    0x0099_6860,
    0x0099_6ae0,
    0x0099_6c00,
    0x0099_6c80,
    0x0099_b540,
    0x0099_b8b0,
    0x009a_0240,
    0x009a_08d0,
    0x009a_0a40,
    0x009a_1240,
    0x009a_1260,
    0x009a_4320,
    0x009a_4f40,
    0x009a_68b0,
    0x009a_96f0,
    0x009a_a150,
    0x009b_ec10,
    0x009e_ba30,
    0x009f_3800,
    0x009f_3c90,
    0x009f_3d50,
    0x009f_3e80,
    0x009f_4060,
    0x009f_45e0,
    0x009f_4600,
    0x009f_4620,
    0x009f_54b0,
    0x009f_54d0,
    0x009f_5690,
    0x009f_6190,
    0x009f_6340,
    0x009f_63a0,
    0x009f_65f0,
    0x00aa_13e0,
    0x00b0_0a00,
    0x00ec_43fb,
    0x00ec_adb8,
];

type N025Log = Vec<(u32, Vec<u32>)>;
type Log = Vec<(u32, Vec<u32>)>;
struct Schedule {
    manager: Ptr,
}
struct Package {
    guard_576d30: bool,
    has_process: bool,
    process_type: u32,
    is_actor: bool,
    process_me: bool,
}
struct Connections {
    planner: u32,
    node: u32,
    out: u32,
    step: u32,
}
struct N025Fixture {
    state: Ptr<CombatState>,
    controller: u32,
    attacker: u32,
    group: u32,
}
fn field(this: Ptr, offset: u32) -> u32 {
    this.addr().wrapping_add(offset)
}
fn activity(e: &mut Engine, this: u32, day: u32, start: f32, duration: f32) {
    e.mem.set_u32(this + ACTIVITY, 1);
    e.mem.set_u32(this + ACTIVITY_START_DAY, day);
    e.mem.set_f32(this + ACTIVITY_START_HOUR, start);
    e.mem.set_f32(this + ACTIVITY_DURATION, duration);
}

fn actor(e: &mut Engine, form_id: u32) -> Ptr {
    let actor = e.mem.alloc(ACTOR_MOVER + 4);
    e.mem.set_u32(actor, ACTOR_VTABLE);
    e.mem.set_u32(actor + 0x0c, form_id);
    // 008b3b90 and 008b3bf0 read the mover's failed (+0x70) and waiting (+0x74) bytes.
    let mover = e.mem.alloc(0x78);
    e.mem.set_u32(actor + ACTOR_MOVER, mover);
    Ptr::new(actor)
}

fn add_process_fakes(e: &mut Engine) {
    e.register_double(PROCESS_COMBAT_STATE, |_, a| a[0].into_ret());
    e.register_double(STATE_COMBAT_STRENGTH, |e, a| e.mem.f32(a[0] + 4).into_ret());
    e.register_double(PROCESS_FLAG_BIT_3, |e, a| {
        (e.mem.u32(a[0] + 8) & 8 != 0).into_ret()
    });

    e.register_double(ACTOR_IS_FLEEING_ARG, |e, a| {
        e.mem.u8(a[0] + 0x3e).into_ret()
    });
}

fn add_search_fakes(e: &mut Engine) {
    // Let the combat dialogue manager run with speech disabled.
    if !e.mem.is_mapped(0x011f_1768) {
        e.map(0x011f_1000, 0x1000);
    }
    e.mem.set_u8(0x011f_1764, 1);
    for page in [
        0x011d_e000u32,
        0x0102_e000,
        0x0101_7000,
        0x0106_d000,
        0x0107_3000,
        0x0108_c000,
    ] {
        e.map(page, 0x1000);
    }
    e.set_global(PLAYER, 0x7300_0000u32);
    e.register_double(SEARCH_LOCATION_COUNT, |e, a| {
        e.mem.u32(a[0] + 0x118).into_ret()
    });
    e.register_double(SEARCH_LOCATION_AT, |e, a| {
        (e.mem.u32(a[0] + 0x114) + a[1] * 0x1c).into_ret()
    });
    e.register_double(SEARCH_LOCATION_ELEMENT, |e, a| {
        (e.mem.u32(a[0] + 4) + a[1] * 0x1c).into_ret()
    });
    e.register_double(SEARCH_LOCATION_SLOT, |e, a| {
        (e.mem.u32(a[0] + 4) + a[1] * 0x1c).into_ret()
    });
    e.register_double(SEARCH_LOCATION_ADD, |e, a| {
        let size = e.mem.u32(a[0] + 8);
        e.mem.set_u32(a[0] + 8, size + 1);
        size.into_ret()
    });
    e.register_double(MEMBER_OF_GROUP, |e, a| {
        (e.mem.u32(a[0] + 0x1c) + a[1] * 0x14).into_ret()
    });
    e.register_double(SEARCH_DOOR_ELEMENT, |e, a| {
        (e.mem.u32(a[0] + 4) + a[1] * 12).into_ret()
    });
    e.register_double(SEARCH_DOOR_AT, |e, a| {
        (e.mem.u32(a[0] + 4) + a[1] * 12).into_ret()
    });
    e.register_double(NI_POINTER_GET, |e, a| e.mem.u32(a[0]).into_ret());
    e.register_double(POINT_NO_OP, |_, a| a[0].into_ret());
    e.register_double(FORM_TYPE_BYTE, |e, a| e.mem.u8(a[0] + 4).into_ret());
    e.register_double(DISTANCE_SQUARED, |e, a| {
        let d = |i: u32| e.mem.f32(a[0] + 4 * i) - e.mem.f32(a[1] + 4 * i);
        ((d(0) * d(0) + d(1) * d(1) + d(2) * d(2)) as f64).into_ret()
    });
    e.register_double(SQUARE_ROOT, |_, a| f32::from_bits(a[0]).sqrt().into_ret());
    e.register_double(POINT_SCALE, |e, a| {
        let factor = f32::from_bits(a[2]);
        for i in 0..3 {
            let value = e.mem.f32(a[0] + 4 * i) * factor;
            e.mem.set_f32(a[1] + 4 * i, value);
        }
        a[1].into_ret()
    });
    e.register_double(POINT_ACCUMULATE, |e, a| {
        for i in 0..3 {
            let value = e.mem.f32(a[0] + 4 * i) + e.mem.f32(a[1] + 4 * i);
            e.mem.set_f32(a[0] + 4 * i, value);
        }
        a[0].into_ret()
    });
    e.register_double(POINT_ADD, |e, a| {
        for i in 0..3 {
            let value = e.mem.f32(a[0] + 4 * i) + e.mem.f32(a[2] + 4 * i);
            e.mem.set_f32(a[1] + 4 * i, value);
        }
        a[1].into_ret()
    });
    e.register_double(POINT_SUBTRACT, |e, a| {
        for i in 0..3 {
            let value = e.mem.f32(a[0] + 4 * i) - e.mem.f32(a[2] + 4 * i);
            e.mem.set_f32(a[1] + 4 * i, value);
        }
        a[1].into_ret()
    });
    e.register_double(POINT_LENGTH_SQUARED, |e, a| {
        let c = |i: u32| e.mem.f32(a[0] + 4 * i);
        (c(0) * c(0) + c(1) * c(1) + c(2) * c(2)).into_ret()
    });
    e.register_double(POINT_DIVIDE_IN_PLACE, |e, a| {
        let factor = 1.0 / f32::from_bits(a[1]);
        for i in 0..3 {
            let value = e.mem.f32(a[0] + 4 * i) * factor;
            e.mem.set_f32(a[0] + 4 * i, value);
        }
        a[0].into_ret()
    });

    e.register_double(GET_WORLD_LOCATION, |e, a| {
        for word in 0..4 {
            let value = e.mem.u32(a[0] + ACTOR_LOCATION + 4 * word);
            e.mem.set_u32(a[1] + 4 * word, value);
        }
        a[1].into_ret()
    });
    e.register_double(WORLD_LOCATION_CONSTRUCT, |e, a| {
        for word in 0..4 {
            e.mem.set_u32(a[0] + 4 * word, 0);
        }
        a[0].into_ret()
    });
}

fn alarm_calls(e: &Engine, addr: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(a, _)| *a == addr)
        .map(|(_, w)| w.clone())
        .collect()
}

fn alarm_engine(e: &mut Engine) {
    log_calls(e);
    let mut slots = vec![0u32; 0x230 / 4];
    slots[0x100 / 4] = SLOT_100;
    slots[0x22c / 4] = SLOT_22C;
    slots[0x130 / 4] = SLOT_130;
    e.put_vtable(ALARM_VTABLE, &slots);
    for page in [
        0x011c_3000,
        0x011c_d000,
        0x011d_e000,
        0x011e_0000,
        0x011f_1000,
        0x011f_4000,
    ] {
        e.map(page, 0x1000);
    }
    e.map(GAME, 0x30000);
    time_stamp_limit(e);
    e.set_global(ALARM_SAVE_LOAD_GAME, GAME);
    e.register_double(ALARM_NODE_ITEM, |_, a| a[0].into_ret());
    e.register_double(ALARM_NODE_NEXT, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(LIST_EMPTY, |e, a| {
        (e.mem.u32(a[0]) == 0 && e.mem.u32(a[0] + 4) == 0).into_ret()
    });
    e.register_double(LIST_CONTAINS, |e, a| {
        let item = e.mem.u32(a[1]);
        let mut node = a[0];
        while node != 0 {
            if e.mem.u32(node) == item {
                return true.into_ret();
            }
            node = e.mem.u32(node + 4);
        }
        false.into_ret()
    });
    e.register_double(LIST_ADD, |e, a| {
        let item = e.mem.u32(a[1]);
        if e.mem.u32(a[0]) == 0 {
            e.mem.set_u32(a[0], item);
            return Ret::default();
        }
        let mut node = a[0];
        while e.mem.u32(node + 4) != 0 {
            node = e.mem.u32(node + 4);
        }
        let fresh = e.mem.alloc(8);
        e.mem.set_u32(fresh, item);
        e.mem.set_u32(node + 4, fresh);
        Ret::default()
    });
    e.register_double(LIST_COUNT, |e, a| {
        let mut count = 0u32;
        let mut node = a[0];
        while node != 0 {
            count += u32::from(e.mem.u32(node) != 0);
            node = e.mem.u32(node + 4);
        }
        count.into_ret()
    });
    for addr in [
        LIST_REMOVE_ALL,
        LIST_DESTRUCT,
        LIST_DELETE,
        NODE_SET_ITEM,
        LIST_REMOVE_HEAD,
    ] {
        e.register_double(addr, |_, a| a[0].into_ret());
    }
}

fn alarm_object(e: &mut Engine) -> u32 {
    let p = e.mem.alloc(0x20);
    e.mem.set_u32(p, ALARM_VTABLE);
    p
}

fn answer(e: &mut Engine, addr: u32, value: u32) {
    e.register_double(addr, move |_, _| value.into_ret());
}

fn answer_float(e: &mut Engine, addr: u32, value: f32) {
    e.register_double(addr, move |_, _| value.into_ret());
}

fn array_doubles(e: &mut Engine) {
    const BUFFER_BYTES: u32 = 0x100;
    const WORD_BYTES: u32 = 4;
    const RESERVED_SIZE: u32 = 0xc;
    e.register_double(SIMPLE_ARRAY_INIT, |e, a| {
        let buffer = e.mem.alloc(BUFFER_BYTES);
        e.mem.set_u32(a[0] + 4, buffer);
        e.mem.set_u32(a[0] + 8, 0);
        e.mem
            .set_u32(a[0] + RESERVED_SIZE, BUFFER_BYTES / WORD_BYTES);
        Ret::default()
    });
    e.register_double(0x0076_1540, |e, a| {
        let n = e.mem.u32(a[0] + 8);
        assert!(n < e.mem.u32(a[0] + RESERVED_SIZE));
        e.mem.set_u32(a[0] + 8, n + 1);
        n.into_ret()
    });
    e.register_double(0x0072_6bf0, |_, _| Ret::default());
    e.register_double(0x0042_f5a0, |_, a| a[0].min(a[1]).into_ret());
    e.register_double(0x0072_ba80, |_, _| Ret::default());
    e.register_double(0x0042_fb60, |e, a| {
        let words = e.mem.bytes(a[2], a[3] * WORD_BYTES);
        e.mem.write(a[1], &words);
        Ret::default()
    });
    e.register_double(ARRAY_COUNT, |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register_double(ARRAY_AT, |e, a| (e.mem.u32(a[0] + 4) + 4 * a[1]).into_ret());
    e.register_double(ARRAY_ELEMENT, |e, a| {
        (e.mem.u32(a[0] + 4) + 4 * a[1]).into_ret()
    });
    e.register_double(ARRAY_RELEASE, |e, a| {
        e.mem.set_u32(a[0] + 8, 0);
        Ret::default()
    });
}

fn array_engine(e: &mut Engine) {
    group_engine(e);
    with_manager(e);
    // The member array's add (0098f180) and the target and member arrays' removals (0098ef10,
    // 0098f1f0) are main's natives and run over the arrays' real buffers.

    e.register_double(WORLD_LOCATION_CONSTRUCT, |_, a| a[0].into_ret());
    e.register_double(GET_WORLD_LOCATION, |_, a| a[1].into_ret());
    e.register_double(0x0047_4cb0, |e, a| e.mem.u8(a[0] + 0x3d).into_ret());
    e.register_double(0x0055_d520, |_, _| 0xcafeu32.into_ret());
    // The manager's 009926c0, 009926e0 and 00992700 pass their words on to these (dis 009926d2,
    // 009926f2, 0099270e).
    // The target add and removal (00992a50, 00992b00) run as themselves, over the manager's
    // actor map (+0x10, read at 00992a72 and 00992b22): a real empty one, as their translations
    // call its lookup (00993a00) and store (00844310) plainly.
    e.map(MANAGER, 0x1000);
    let targets = super::combat_decisions::actor_map(e, 1);
    e.mem.set_u32(MANAGER + 0x10, targets);
}

fn array_search_engine(e: &mut Engine) {
    array_engine(e);
    add_search_fakes(e);
    e.register_double(TEST_ACTOR_BASE, |_, _| Ret::default());
}

fn attacker(e: &Engine, this: Ptr<CombatController>) -> u32 {
    e.get(this, CombatController::pAttacker).addr()
}

fn calendar(e: &mut Engine, month: u32, day: u8, year: u32) {
    e.register_double(CALENDAR_MONTH, move |_, _| month.into_ret());
    let global = e.mem.alloc(GLOBAL_VALUE + 4);
    e.mem.set_f32(global + GLOBAL_VALUE, f32::from(day));
    e.mem.set_u32(GAME_CALENDAR + CALENDAR_DAY_GLOBAL, global);
    e.register_double(GLOBAL_VALUE_OF, |e, a| {
        e.mem.f32(a[0] + GLOBAL_VALUE).into_ret()
    });
    e.register_double(CALENDAR_YEAR, move |_, _| year.into_ret());
}

/// 00891d30 asks 004cafe0 for the best food of the actor's container changes (00418520; dis
/// 00891d4a, 00891d5b).
fn best_food(e: &mut Engine, food: u32) {
    let changes = e.mem.alloc(8);
    answer(e, CONTAINER_CHANGES, changes);
    answer(e, INVENTORY_GET_BEST_FOOD, food);
}

fn callback_setup(e: &mut Engine, kind: u8) -> (u32, u32, u32, u32) {
    word_of(e, WORD_AT_4, 4);
    word_of(e, CHOICE_TARGET, 0);
    word_of(e, REFERENCE_BASE_FORM, 0x20);
    e.register_double(FORM_TYPE, |e, a| u32::from(e.mem.u8(a[0] + 4)).into_ret());
    answer(e, REFERENCE_FLAG_0X20, 0);
    answer(e, REFERENCE_FLAG_0X4000, 0);
    answer(e, REFERENCE_FLAG_0X800, 0);
    answer(e, REFERENCE_TEST, 0);
    answer(e, REFERENCE_GET_OWNER, 0);
    e.register_double(SET_TARGETED, nothing);
    e.register_double(CHOICE_ARRAY_GROW, |e, a| {
        let size = e.mem.u32(a[0] + 8);
        e.mem.set_u32(a[0] + 8, size + 1);
        size.into_ret()
    });
    let package = e.mem.alloc(0x28);
    answer(e, MOBILE_OBJECT_GET_CURRENT_PACKAGE, package);
    let actor = sandbox_object(e, &[(0x1a0, 0x0600_01a0)]);
    answer(e, 0x0600_01a0, 0);
    let base_form = e.mem.alloc(0x40);
    e.mem.set_u32(actor + 0x20, base_form);
    let data = e.mem.alloc(0x64);
    let buffer = e.mem.alloc(0x40);
    e.mem.set_u32(data + POTENTIAL_TARGETS + 4, buffer);
    let functor = e.mem.alloc(8);
    e.mem.set_u32(functor, actor);
    e.mem.set_u32(functor + 4, data);
    let reference = sandbox_object(e, &[(0x100, 0x0600_0100), (0x1d0, 0x0600_01d0)]);
    let form = e.mem.alloc(0x40);
    e.mem.set_u8(form + 4, kind);
    e.mem.set_u32(reference + 0x20, form);
    (functor, data, reference, package)
}

fn calls_to(e: &Engine, addr: u32) -> Vec<Vec<u32>> {
    e.call_log
        .iter()
        .flatten()
        .filter(|(a, _)| *a == addr)
        .map(|(_, w)| w.clone())
        .collect()
}

fn choice_array(e: &mut Engine) {
    e.register_double(ELEMENT_TARGET, |e, a| {
        (e.mem.u32(a[0] + 4) + (a[1] << 4)).into_ret()
    });
    e.register_double(MOVE_COUNT, |_, a| a[0].min(a[1]).into_ret());
    e.register_double(CHOICE_ARRAY_DESTROY_ITEMS, load_nothing);
    e.register_double(CHOICE_ARRAY_MOVE_ITEMS, |e, a| {
        for i in 0..a[3] * 4 {
            let word = e.mem.u32(a[2] + 4 * i);
            e.mem.set_u32(a[1] + 4 * i, word);
        }
        Ret::default()
    });
    load_word_of(e, WORD_AT_8, 8);
    load_word_of(e, WORD_AT_4, 4);
    load_word_of(e, CHOICE_TARGET, 0);
}

fn cluster_at(e: &Engine, group: Ptr<CombatGroup>, index: u32) -> u32 {
    e.mem.u32(e.mem.u32(group.addr() + 0x13c) + 4 * index)
}

fn cluster_engine(e: &mut Engine, radius: f32) {
    search_engine(e);
    array_doubles(e);
    e.map(0x011a_4000, 0x1000);
    e.set_global(CLUSTER_RADIUS, radius);
    e.set_global(CLUSTER_DELAY, 2.0f32);
    e.set_global(FOUR_DOUBLE, 4.0f64);
    e.set_global(TWO_FLOAT, 2.0f32);
    e.mem.set_u8(CLUSTER_DISABLE, 0);
    record(e, &[VECTOR_CONSTRUCTOR, GROUP_OPERATOR_DELETE]);
    e.register_double(MEMSET, |e, a| {
        e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
        Ret::default()
    });
    e.register_double(OPERATOR_NEW_SMALL, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(SIGNED_MIN, |_, a| (a[0] as i32).min(a[1] as i32).into_ret());
}

fn cluster_group(e: &mut Engine, positions: &[f32], space: u32) -> Ptr<CombatGroup> {
    let mut members = vec![];
    for (i, x) in positions.iter().enumerate() {
        let who = actor(e, 10 + i as u32);
        place_actor(e, who, 0, *x, space);
        members.push(who);
    }
    let group = group_with(e, &[], &members);
    let buffer = e.mem.alloc(0x100);
    e.mem.set_u32(group.addr() + 0x13c, buffer);
    e.mem.set_u32(group.addr() + 0x144, 0x100 / 4);

    e.mem.set_u8(group.addr() + 0xb0, 1);
    group
}

/// The world states' table (`011a55b0`, 8 bytes an entry) as the exe holds it: each state's
/// name (read at 009aa12c) and whether its value is a bit mask (the byte at +4, read at 009aae1c).
fn world_states(e: &mut Engine) {
    const WORLD_STATES: u32 = 0x011a_55b0;
    const ENTRY_BYTES: u32 = 8;
    const IS_MASK: u32 = 4;
    const MASKS: [bool; 20] = [
        false, true, true, false, false, false, false, false, false, false, false, false, true,
        true, false, false, false, false, true, false,
    ];
    e.map(WORLD_STATES & !0xfff, 0x1000);
    for (kind, mask) in (0u32..).zip(MASKS) {
        let entry = WORLD_STATES + kind * ENTRY_BYTES;
        let name = e.mem.alloc(0x10);
        e.mem.set_cstr(name, format!("State {kind}").as_bytes());
        e.mem.set_u32(entry, name);
        e.mem.set_u8(entry + IS_MASK, u8::from(mask));
    }
}

fn connections(e: &mut Engine, root: bool, goals: &[(u32, u32, u32)]) -> Connections {
    log_calls(e);
    world_states(e);
    list_doubles(e);
    array_doubles(e);
    e.map(SCRAP_ALIGNMENT & !0xfff, 0x1000);
    e.mem.set_u32(SCRAP_ALIGNMENT, 4);
    e.register_double(SCRAP_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register_double(PLACE_BLOCK, |_, a| a[1].into_ret());
    e.map(COST_LIMIT & !0xfff, 0x1000);
    e.mem.set_f32(COST_LIMIT, 100.0);
    e.register_double(NODE_PARENT, |e, a| e.mem.u32(a[0] + 0x10).into_ret());
    e.register_double(0x0099_4830, |_, _| Ret::default());
    e.register_double(0x005e_3fc0, |_, a| (a[0] + 1).into_ret());
    e.register_double(planner_address(0), |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register_double(planner_address(0xc), |e, a| Ret {
        st0: f64::from(e.mem.f32(a[0] + 0xc)),
        ..Ret::default()
    });
    for list_of in [0x007d_6bb0u32, 0x0040_9140, 0x0048_d150] {
        e.register_double(list_of, |e, _| {
            let empty = e.mem.alloc(8);
            empty.into_ret()
        });
    }
    // 009950a0 passes the new state's word 0 to 00994a90 (dis 009950a7..009950ac), and the
    // root's 0084b5c0 reallocates the out array with 0042fc00 (dis 0084b615).
    e.register_double(0x0099_4a90, |_, _| 0x5eedu32.into_ret());
    noop(e, &[0x0042_fc00]);
    e.register_double(WORLD_STATE_IS_TRUE, |_, _| 1u32.into_ret());
    e.register_double(0x004b_0680, |_, a| a[0].into_ret());
    let planner = e.mem.alloc(0x20c0);
    // 006ecd40 stores the frame at +4 of the object 005e3fc0 makes from this holder.
    let holder = e.mem.alloc(0x10);
    e.mem.set_u32(planner + 0x2058, holder);
    let state = e.mem.alloc(0xe0);
    e.mem.set_u32(state + 0xdc, goals.len() as u32);
    e.map(STEP_LISTS, 0x100);
    // 00994250 tests the flag word +0x28, the tenth word.
    let step = n023_object(e, &[0, 1, 0, 0, 0, 0, 0, 0, 0, 0]);
    e.mem.set_f32(step + 0xc, 3.0);
    let steps = list(e, &[step]);
    for (i, (kind, value, extra)) in goals.iter().enumerate() {
        let goal = pair(e, *kind, *value);
        e.mem.set_u32(state + 0x5c + 8 * i as u32, goal);
        e.mem.set_u32(state + 0x60 + 8 * i as u32, *extra);
        e.mem.set_u32(STEP_LISTS + 4 * kind, steps);
    }
    // The step's effects, the list headed at +0x14 that 009aa3b0 walks (at 009957df): a record of
    // each goal's kind and any value (0xffffffff, 009aa29b), so the step meets every goal.
    const STEP_EFFECTS: u32 = 0x14;
    const ANY_VALUE: u32 = u32::MAX;
    let effects: Vec<u32> = goals
        .iter()
        .map(|&(kind, _, _)| {
            let effect = e.mem.alloc(8);
            e.mem.set_u32(effect, kind);
            e.mem.set_u32(effect + 4, ANY_VALUE);
            effect
        })
        .collect();
    let head = list_of(e, &effects);
    for word in [0, 4] {
        let value = e.mem.u32(head + word);
        e.mem.set_u32(step + STEP_EFFECTS + word, value);
    }
    let node = e.mem.alloc(0x20);
    e.mem.set_f32(node, 2.0);
    e.mem.set_u32(node + 8, state);
    if !root {
        e.mem.set_u32(node + 0x10, 0x9999);
    }
    let out = e.mem.alloc(0x10);
    e.call(SIMPLE_ARRAY_INIT, &args![out, 0u32, 0u32]);
    Connections {
        planner,
        node,
        out,
        step,
    }
}

fn constant(e: &mut Engine, addr: u32, value: f64) {
    e.map(addr, 8);
    e.set_global(addr, value);
}

fn constant32(e: &mut Engine, addr: u32, value: f32) {
    e.map(addr, 4);
    e.set_global(addr, value);
}

fn constants(e: &mut Engine) {
    constant(e, ZERO, 0.0);
    constant(e, HOURS_PER_DAY, 24.0);
    constant(e, SIXTY, 60.0);
    constant(e, THOUSAND, 1000.0);
    constant(e, TWENTY_DOUBLE, 20.0);
    constant32(e, FLOAT_MAX, f32::MAX);
    constant32(e, DEFAULT_TOTAL_TIME, 24.0);
    constant32(e, MINUS_ONE, -1.0);
    constant32(e, TWENTY, 20.0);
    constant32(e, NINETY, 90.0);
    constant32(e, ACTIVITY_WAIT_MAX, f32::MAX);
}

fn controller(e: &mut Engine) -> Ptr<CombatController> {
    let this: Ptr<CombatController> = e.new_object();
    let attacker = object(e, 0x7100_0000, 0x200);
    let process = object(e, 0x7200_0000, 0x40);
    e.mem.set_u32(attacker + 0x68, process);
    e.set(this, CombatController::pAttacker, Ptr::new(attacker));
    let state = Ptr::new(e.mem.alloc(0x100));
    e.set(this, CombatController::pCombatState, state);
    let group = Ptr::new(e.mem.alloc(0x40));
    e.set(this, CombatController::pCombatGroup, group);
    let buffer = e.mem.alloc(0x40);
    e.mem.set_u32(this.addr() + 0x90, buffer);
    e.mem.set_u32(this.addr() + 0x98, 0x40 / 4);
    this
}

fn crime(e: &mut Engine) -> Ptr<Crime> {
    e.new_object::<Crime>()
}

fn data(e: &mut Engine) -> u32 {
    e.mem.alloc(0x64)
}

fn engine(e: &mut Engine) {
    e.register_double(GET_TARGET, |e, a| ret(e.mem.u32(a[0] + 0xc0)));
    e.register_double(GET_PROCESS, |e, a| ret(e.mem.u32(a[0] + 0x68)));
    e.register_double(0x0070_31c0, |e, a| ret(e.mem.u32(a[0] + 0xf0)));
    array_doubles(e);
    for page in [
        0x0101_2000,
        0x0101_7000,
        0x0101_e000,
        0x0101_f000,
        0x011a_4000,
        0x011c_3000,
        0x011d_d000,
        0x011d_e000,
        0x011f_1000,
        0x011f_4000,
    ] {
        e.map(page, 0x1000);
    }
    e.set_global(ONE_TENTH, 0.1f32 as f64);
    e.set_global(PLAN_TIMER_DELAY, 0.1f32);
    e.set_global(MINUS_ONE, -1.0f32);
    e.set_global(DEFAULT_HEIGHT, 128.0f32);
    e.set_global(DEFAULT_SNEAK_HEIGHT, 64.0f32);
    e.set_global(ZERO, 0.0f64);
    e.set_global(ELAPSED_LIMIT, 1000.0f64);
    e.set_global(UPDATE_ENABLED, 1u8);
}

fn entry(e: &mut Engine, map: u32, key: u32, parent: u32) -> u32 {
    let n = e.mem.alloc(0x28);
    e.mem.set_u32(n + 0x1c, key);
    e.mem.set_u32(n + 0x10, parent);
    let bucket = map + 4 * (key % 0x7f7);
    let head = e.mem.u32(bucket);
    e.mem.set_u32(n + 0x20, head);
    e.mem.set_u32(bucket, n);
    n
}

fn entry_answer(e: &mut Engine, status: u32) -> u32 {
    let entry = e.mem.alloc(0x10);
    e.register_double(0x006b_8fe0, move |e, a| {
        e.mem.set_u32(a[3], entry);
        status.into_ret()
    });
    entry
}

fn flee_object(e: &mut Engine, vtable: u32, slots: &[(u32, Ret)]) -> u32 {
    let size = slots.iter().map(|(s, _)| *s).max().unwrap_or(0) / 4 + 1;
    let mut words = vec![0u32; size as usize];
    for (slot, ret) in slots {
        let target = vtable + 0x10_0000 + slot;
        words[*slot as usize / 4] = target;
        let ret = *ret;
        e.register_double(target, move |_, _| ret);
    }
    e.put_vtable(vtable, &words);
    let flee_object = e.mem.alloc(0x100);
    e.mem.set_u32(flee_object, vtable);
    flee_object
}

fn flee_quiet(e: &mut Engine, addresses: &[u32]) {
    for address in addresses {
        e.register_double(*address, |_, _| Ret::default());
    }
}

fn flee_st0(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

fn ftol(e: &mut Engine) {
    e.register_double(FTOL, |_, a| {
        let v = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        (v as i32).into_ret()
    });
}

fn fuller_actor_vtable(e: &mut Engine) {
    let mut slots = vec![0u32; 0x120];
    for slot in [
        0x130u32, 0x1d0, 0x1f4, 0x21c, 0x22c, 0x230, 0x2bc, 0x2e8, 0x3fc, 0x428, 0x42c,
    ] {
        slots[(slot / 4) as usize] = fake(slot);
    }
    e.put_vtable(ACTOR_VTABLE, &slots);
    e.register_double(fake(0x21c), |e, a| e.mem.u8(a[0] + 0x3c).into_ret());
    e.register_double(fake(0x2bc), |e, a| e.mem.f32(a[0] + 0x48).into_ret());
    e.register_double(fake(0x42c), |e, a| e.mem.u32(a[0] + 0x4c).into_ret());
}

fn give_search_buffers(e: &mut Engine, group: Ptr<CombatGroup>) {
    let locations = e.mem.alloc(0x1c * 16);
    e.mem.set_u32(group.addr() + 0x114, locations);
    let doors = e.mem.alloc(12 * 16);
    e.mem.set_u32(group.addr() + 0x124, doors);
}

fn group_calls(e: &Engine, addr: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(a, _)| *a == addr)
        .map(|(_, args)| args.clone())
        .collect()
}

fn group_engine(e: &mut Engine) {
    for page in [
        0x0101_2000u32,
        0x0101_6000,
        0x0101_d000,
        0x0101_e000,
        0x0101_f000,
        0x0102_0000,
        0x0102_3000,
        0x0102_6000,
        0x0105_1000,
        0x0103_2000,
        0x0108_d000,
        0x011a_4000,
        0x011c_e000,
        0x011c_f000,
        0x011f_1000,
        0x011f_4000,
    ] {
        e.map(page, 0x1000);
    }
    e.set_global(0x011f_1bf0, NOW);
    e.set_global(MAX_FLOAT, f32::MAX);
    e.set_global(GROUP_MINUS_ONE, -1.0f32);
    e.set_global(ZERO_DOUBLE, 0.0f64);

    e.register_double(GROUP_ARRAY_SIZE, |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register_double(TARGET_COUNT, |e, a| e.mem.u32(a[0] + 0x10).into_ret());
    e.register_double(MEMBER_AT, |e, a| {
        (e.mem.u32(a[0] + 4) + a[1] * 0x14).into_ret()
    });
    e.register_double(CLUSTER_AT, |e, a| {
        (e.mem.u32(a[0] + 4) + a[1] * 4).into_ret()
    });
    e.register_double(FORM_ID, |e, a| e.mem.u32(a[0] + 0x0c).into_ret());
    e.register_double(TIME_STAMP_VALUE, |e, a| e.mem.f32(a[0]).into_ret());
    e.register_double(GAME_TIME_NOW, |e, _| {
        e.global::<f32>(0x011f_1bf0).into_ret()
    });
    e.register_double(TIME_STAMP_SET, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    e.register_double(TIME_STAMP_ZERO, |e, a| {
        e.mem.set_f32(a[0], 0.0);
        a[0].into_ret()
    });
    e.register_double(TIME_STAMP_AGE, |e, a| (NOW - e.mem.f32(a[0])).into_ret());

    e.register_double(0x0040_ebd0, |_, a| {
        let (x, y) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
        (if y <= x { y } else { x }).into_ret()
    });
    e.register_double(0x0040_4010, |_, a| {
        let (x, y) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
        (if y < x { x } else { y }).into_ret()
    });

    e.register_double(SETTING_BOOL_VALUE, |_, a| a[0].into_ret());
    e.register_double(SETTING_FLOAT_VALUE, |_, a| a[0].into_ret());
    e.register_double(LOG_MESSAGE, |_, _| Ret::default());

    let mut slots = vec![0u32; 0x120];
    for slot in [0x130u32, 0x1d0, 0x1f4, 0x22c, 0x230, 0x2e8, 0x3fc, 0x428] {
        slots[(slot / 4) as usize] = fake(slot);
    }
    e.put_vtable(ACTOR_VTABLE, &slots);
    e.register_double(fake(0x130), |_, _| 0xbeefu32.into_ret());
    e.register_double(fake(0x1d0), |e, a| e.mem.u32(a[0] + 0x30).into_ret());
    e.register_double(fake(0x1f4), |_, a| (a[0] + 0x40).into_ret());
    e.register_double(fake(0x22c), |e, a| e.mem.u8(a[0] + 0x34).into_ret());
    e.register_double(fake(0x230), |e, a| e.mem.u8(a[0] + 0x35).into_ret());
    e.register_double(fake(0x3fc), |_, _| Ret::default());
    e.register_double(fake(0x428), |e, a| e.mem.u32(a[0] + 0x38).into_ret());
}

fn group_with(e: &mut Engine, targets: &[Ptr], members: &[Ptr]) -> Ptr<CombatGroup> {
    let group = e.new_object::<CombatGroup>();
    let target_buffer = e.mem.alloc(0x68 * (targets.len() as u32 + 4));
    for (i, target) in targets.iter().enumerate() {
        e.mem
            .set_u32(target_buffer + 0x68 * i as u32, target.addr());
    }
    e.mem.set_u32(group.addr() + 0x0c, target_buffer);
    e.mem.set_u32(group.addr() + 0x10, targets.len() as u32);
    let member_buffer = e.mem.alloc(0x14 * (members.len() as u32 + 4));
    for (i, member) in members.iter().enumerate() {
        e.mem
            .set_u32(member_buffer + 0x14 * i as u32, member.addr());
    }
    e.mem.set_u32(group.addr() + 0x1c, member_buffer);
    e.mem.set_u32(group.addr() + 0x20, members.len() as u32);
    group
}

fn init_doubles(e: &mut Engine) {
    choice_array(e);
    load_answer(e, TIMER_NOW, 1000);
    e.register_double(LOOKUP_FORM, |_, a| (a[0] + 0x1000).into_ret());
    e.register_double(RT_DYNAMIC_CAST, |_, a| a[0].into_ret());
    e.register_double(SET_TARGETED, load_nothing);
    e.register_double(SET_MARKER_RESERVED, load_nothing);
    e.register_double(EXTRA_DATA_LIST, |_, a| (a[0] + 0x44).into_ret());
    load_answer(e, EXTRA_DATA_0X51, 1);
    load_answer(e, EXTRA_DATA_0X6F, 0x6f00);
    load_answer_float(e, FLOAT_AT_0, 2.5);
    load_constant(e, THOUSAND, 1000.0);
}

fn know(e: &mut Engine, crime: Ptr<Crime>, items: &[u32]) {
    let list = list_of(e, items);
    let first = e.mem.u64(list);
    e.mem.set_u64(crime.addr() + KNOWN_ACTORS, first);
}

fn list(e: &mut Engine, items: &[u32]) -> u32 {
    let mut node = pair(e, 0, 0);
    for item in items.iter().rev() {
        node = pair(e, *item, node);
    }
    node
}

fn list_append(e: &mut Engine, list: u32, item: u32) {
    if e.mem.u32(list) == 0 {
        e.mem.set_u32(list, item);
        return;
    }
    let mut node = list;
    while e.mem.u32(node + 4) != 0 {
        node = e.mem.u32(node + 4);
    }
    let fresh = e.mem.alloc(8);
    e.mem.set_u32(fresh, item);
    e.mem.set_u32(node + 4, fresh);
}

fn list_doubles(e: &mut Engine) {
    e.register_double(NODE_ITEM, |_, a| a[0].into_ret());
    e.register_double(NODE_NEXT_OR_VALUE, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(NODE_NEXT, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(ITEM_KIND, |e, a| e.mem.u32(a[0]).into_ret());
}

fn list_of(e: &mut Engine, items: &[u32]) -> u32 {
    let head = e.mem.alloc(8);
    let mut node = head;
    for (i, item) in items.iter().enumerate() {
        e.mem.set_u32(node, *item);
        if i + 1 < items.len() {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
    head
}

fn lists(e: &mut Engine) {
    log_calls(e);
    e.register_double(LIST_IS_EMPTY, |e, a| {
        u32::from(e.mem.u32(a[0]) == 0 && e.mem.u32(a[0] + 4) == 0).into_ret()
    });
    e.register_double(LIST_ITEM, |_, a| a[0].into_ret());
    e.register_double(LIST_NEXT, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(FLEE_LIST_REMOVE_HEAD, |e, a| {
        let next = e.mem.u32(a[0] + 4);
        let (item, after) = if next != 0 {
            (e.mem.u32(next), e.mem.u32(next + 4))
        } else {
            (0, 0)
        };
        e.mem.set_u32(a[0], item);
        e.mem.set_u32(a[0] + 4, after);
        Ret::default()
    });
    e.register_double(LIST_APPEND, |e, a| {
        let value = e.mem.u32(a[1]);
        let mut node = a[0];
        if e.mem.u32(node) != 0 {
            while e.mem.u32(node + 4) != 0 {
                node = e.mem.u32(node + 4);
            }
            let fresh = e.mem.alloc(8);
            e.mem.set_u32(node + 4, fresh);
            node = fresh;
        }
        e.mem.set_u32(node, value);
        Ret::default()
    });
    e.register_double(FLEE_LIST_COUNT, |e, a| {
        let mut count = 0u32;
        let mut node = a[0];
        while node != 0 && e.mem.u32(node) != 0 {
            count += 1;
            node = e.mem.u32(node + 4);
        }
        count.into_ret()
    });
}

fn load_answer(e: &mut Engine, addr: u32, value: u32) {
    e.register_double(addr, move |_, _| value.into_ret());
}

fn load_answer_float(e: &mut Engine, addr: u32, value: f32) {
    e.register_double(addr, move |_, _| value.into_ret());
}

fn load_constant(e: &mut Engine, addr: u32, value: f64) {
    e.map(addr, 8);
    e.set_global(addr, value);
}

fn load_nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn load_word_of(e: &mut Engine, addr: u32, offset: u32) {
    e.register_double(addr, move |e, a| e.mem.u32(a[0] + offset).into_ret());
}

fn log_calls(e: &mut Engine) {
    e.call_log = Some(vec![]);
}

fn logged(e: &mut Engine, f: impl FnOnce(&mut Engine)) -> Log {
    e.call_log = Some(vec![]);
    f(e);
    e.call_log.take().unwrap()
}

fn manager(e: &mut Engine, blocks: u32, version: u32) -> u32 {
    e.map(0x011d_e000, 0x1000);
    let game = e.mem.alloc(0x100);
    e.set_global(FLEE_SAVE_LOAD_GAME, game);
    e.mem.set_u8(game + 0x80, version.to_le_bytes()[0]);
    e.register_double(USE_SAVE_GAME_BLOCKS, move |_, _| word(blocks));
    e.register_double(BOOL_SETTING_VALUE, |_, a| (a[0] + 4).into_ret());
    e.register_double(SAVED_FORM, |_, _| word(0));
    e.register_double(LOADED_FORM, |_, _| word(0));
    let position = e.mem.alloc(0x100);
    let cursor = std::rc::Rc::new(std::cell::Cell::new(position));
    let at = cursor.clone();
    e.register_double(BUFFER_POSITION, move |_, _| word(at.get()));
    let step = cursor;
    e.register_double(RAW_WRITE, move |_, a| {
        step.set(step.get() + a[2]);
        Ret::default()
    });
    flee_quiet(e, &[ERROR, PRINT]);
    position
}

fn member_entry(e: &Engine, group: Ptr<CombatGroup>, index: u32) -> Ptr<CombatMember> {
    Ptr::new(e.mem.u32(group.addr() + 0x1c) + 0x14 * index)
}

fn move_to_location_doubles(e: &mut Engine) {
    constants(e);
    answer(e, REFERENCE_GET_WORLD_SPACE, 0x30);
    answer(e, REFERENCE_CELL, 0);
    e.map(SPECIAL_BASE_B, 8);
    word_of(e, REFERENCE_BASE_FORM, 0x20);
    e.register_double(FORM_TYPE, |e, a| u32::from(e.mem.u8(a[0] + 4)).into_ret());
    answer_float(e, REFERENCE_GET_MODEL_BOUND_SIZE, 30.0);
    answer(e, EXTRA_DATA_LIST, 0);
    answer(e, BASE_COMPONENT_BYTE_6, 1);
}

fn n023_calls(e: &Engine, address: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|c| c.0 == address)
        .map(|c| c.1.clone())
        .collect()
}

fn n023_object(e: &mut Engine, words: &[u32]) -> u32 {
    if !e.mem.is_mapped(N023_VTABLE) {
        let slots: Vec<u32> = (0..0x40).map(|i| planner_address(4 * i)).collect();
        e.put_vtable(N023_VTABLE, &slots);
    }
    let o = e.mem.alloc(4 + 4 * words.len() as u32);
    e.mem.set_u32(o, N023_VTABLE);
    for (i, w) in words.iter().enumerate() {
        e.mem.set_u32(o + 4 + 4 * i as u32, *w);
    }
    o
}

fn n025_engine(e: &mut Engine) {
    for &addr in N025_EXTERNAL {
        n025_stub(e, addr, 0);
    }
    let mut slots = vec![];
    for slot in (0..0x800).step_by(4) {
        slots.push(N025_SLOTS + slot);
        n025_stub(e, N025_SLOTS + slot, 0);
    }
    e.put_vtable(N025_VTABLE, &slots);
    e.map(0x0101_0000, 0x0008_0000);
    e.map(0x0118_0000, 0x0001_0000);
    e.map(0x011a_0000, 0x0001_0000);
    e.map(0x011c_0000, 0x0002_0000);
    e.map(0x011f_0000, 0x0001_0000);
    for (addr, value) in [
        (MAX_FLOAT, f32::MAX),
        (HUNDRED, 100.0),
        (MINUS_ONE, -1.0),
        (TWO, 2.0),
        (THREE, 3.0),
        (THOUSAND_TWENTY_FOUR, 1024.0),
        (TWO_THOUSAND_FORTY_EIGHT, 2048.0),
        (TWO_HUNDRED_FIFTY_SIX, 256.0),
        (SIXTEEN_THOUSAND_THREE_HUNDRED_EIGHTY_FOUR, 16384.0),
        (LOS_SEARCH_LIMIT, 67_108_864.0),
        (SIXTY_FOUR, 64.0),
    ] {
        e.mem.set_f32(addr, value);
    }
    for (addr, value) in [
        (ZERO_DOUBLE, 0.0),
        (ONE_DOUBLE, 1.0),
        (TWO_DOUBLE, 2.0),
        (THREE_DOUBLE, 3.0),
        (MINUS_ONE_DOUBLE, -1.0),
        (HUNDRED_DOUBLE, 100.0),
        (HUNDRED_TWENTY_DOUBLE, 120.0),
        (TEN_DOUBLE, 10.0),
        (RANGE_SQUARED_DOUBLE, 4_194_304.0),
        (COVER_MIN_DISTANCE_SQUARED_DOUBLE, 16384.0),
        (QUARTER_PI_DOUBLE, f64::from(std::f32::consts::FRAC_PI_4)),
        (ONE_AND_A_HALF_DOUBLE, 1.5),
        (THREE_QUARTERS_DOUBLE, 0.75),
        (NINE_TENTHS_DOUBLE, f64::from(0.9f32)),
        (FOUR_THOUSAND_NINETY_SIX_DOUBLE, 4096.0),
        (EIGHT_DOUBLE, 8.0),
        (PICKUP_TARGET_NEAR_DOUBLE, 589_824.0),
        (OUT_OF_RANGE_DIVISOR_DOUBLE, 10000.0),
    ] {
        e.mem.set_f64(addr, value);
    }
    put_point(e, UP_VECTOR, 0.0, 0.0, 1.0);
    e.register_double(SETTING_VALUE, |_, a| n025_ret(a[0] + 4));
    e.register_double(CONTROLLER_TARGET, |e, a| n025_ret(e.mem.u32(a[0] + 0xc0)));
    e.register_double(CONTROLLER_GROUP, |e, a| n025_ret(e.mem.u32(a[0] + 0x80)));
    e.register_double(GAME_TIME, |_, _| n025_st0(5.0));
    e.register_double(TIME_STAMP_SET, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        n025_ret(a[0])
    });
    e.register_double(TIME_STAMP_ELAPSED, |e, a| {
        n025_st0((5.0 - e.mem.f32(a[0])) as f64)
    });
    e.register_double(0x0068_15c0, |_, a| n025_ret(a[0]));
    e.register_double(OPERATOR_NEW, |e, a| n025_ret(e.mem.alloc(a[0])));

    for addr in [
        0x005c_3420u32,
        0x0043_9ef0,
        0x0043_9e90,
        0x0045_bb20,
        0x004a_0bd0,
        0x006a_6eb0,
        0x0043_a390,
        GET_WORLD_LOCATION,
    ] {
        e.register_double(addr, |_, a| n025_ret(a[1]));
    }
}

fn n025_fixture(e: &mut Engine, with_target: bool) -> N025Fixture {
    let state: Ptr<CombatState> = e.new_object();
    let controller = e.mem.alloc(0x188);
    let attacker = n025_object(e, 0x200);
    e.mem.set_u32(attacker + 0xa4, N025_VTABLE);
    let target = if with_target {
        n025_object(e, 0x200)
    } else {
        0
    };
    let group = n025_object(e, 0x100);
    e.mem.set_u32(controller + 0xbc, attacker);
    e.mem.set_u32(controller + 0xc0, target);
    e.mem.set_u32(controller + 0x80, group);
    e.set(state, CombatState::pCombatController, controller);
    N025Fixture {
        state,
        controller,
        attacker,
        group,
    }
}

fn n025_logged(e: &mut Engine, f: impl FnOnce(&mut Engine)) -> N025Log {
    e.call_log = Some(vec![]);
    f(e);
    e.call_log.take().unwrap()
}

fn n025_new_location_target(e: &mut Engine, state: Ptr<CombatState>, kind: u8) -> u32 {
    let target = e.mem.alloc(0x20);
    e.mem.set_u8(target, kind);
    e.set(state, CombatState::pLocationTarget, target);
    target
}

fn n025_object(e: &mut Engine, size: u32) -> u32 {
    let n025_object = e.mem.alloc(size.max(0x10));
    e.mem.set_u32(n025_object, N025_VTABLE);
    n025_object
}

fn n025_ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// The actor's owner (+0xa8) as 008be1b0 (radius, slot 0), 008bea10 (aggression, slot 0x30) and
/// 008beae0 (assistance, slot 0x34: 0, helping nobody) read it without a cached process: each
/// owner's table holds its answers past the slots.
fn n025_owner(e: &mut Engine, actor: u32, radius: f32, aggression: u32) {
    const ASSISTANCE: u32 = 0x34;
    const ANSWERS: u32 = 0x40;
    let table = e.mem.alloc(ANSWERS + 0xc);
    e.mem.set_u32(table, N025_OWNER_SLOTS);
    e.mem.set_u32(table + 0x30, N025_OWNER_SLOTS + 0x30);
    e.mem
        .set_u32(table + ASSISTANCE, N025_OWNER_SLOTS + ASSISTANCE);
    e.mem.set_f32(table + ANSWERS, radius);
    e.mem.set_u32(table + ANSWERS + 4, aggression);
    e.mem.set_u32(table + ANSWERS + 8, 0);
    e.mem.set_u32(actor + 0xa8, table);
    e.register_double(N025_OWNER_SLOTS, |e, a| {
        n025_st0(f64::from(e.mem.f32(e.mem.u32(a[0]) + ANSWERS)))
    });
    e.register_double(N025_OWNER_SLOTS + 0x30, |e, a| {
        n025_ret(e.mem.u32(e.mem.u32(a[0]) + ANSWERS + 4))
    });
    e.register_double(N025_OWNER_SLOTS + ASSISTANCE, |e, a| {
        n025_ret(e.mem.u32(e.mem.u32(a[0]) + ANSWERS + 8))
    });
}

/// The actor's process (+0x68) as 0088c600 (Has360LineOfSight) reads it: slot 0x504 answers an
/// entry whose byte +0x1c says whether the actor sees. Returns the entry.
fn n025_sight(e: &mut Engine, actor: u32, sees: bool) -> u32 {
    let entry = e.mem.alloc(0x20);
    e.mem.set_u8(entry + 0x1c, u8::from(sees));
    let table = e.mem.alloc(0x508);
    e.mem.set_u32(table + 0x504, N025_SIGHT_SLOTS + 0x504);
    let process = e.mem.alloc(8);
    e.mem.set_u32(process, table);
    e.mem.set_u32(process + 4, entry);
    e.mem.set_u32(actor + 0x68, process);
    e.register_double(N025_SIGHT_SLOTS + 0x504, |e, a| {
        n025_ret(e.mem.u32(a[0] + 4))
    });
    entry
}

/// The group's members as 00990890 (their count, +0x20) and 00903600 (the actor at index,
/// through 006dad90's 0x14-byte entries from +0x1c) read them.
fn n025_members(e: &mut Engine, group: u32, members: &[u32]) {
    let entries = e.mem.alloc(0x14 * members.len() as u32);
    for (i, member) in members.iter().enumerate() {
        e.mem.set_u32(entries + 0x14 * i as u32, *member);
    }
    e.mem.set_u32(group + 0x1c, entries);
    e.mem.set_u32(group + 0x20, members.len() as u32);
    e.register_double(ARRAY_COUNT, |e, a| {
        n025_ret(e.mem.u32(a[0] + ARRAY_COUNT_OFFSET))
    });
    e.register_double(MEMBER_AT, |e, a| {
        n025_ret(e.mem.u32(a[0] + 4) + 0x14 * a[1])
    });
}

fn n025_st0(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

fn n025_stub(e: &mut Engine, addr: u32, eax: u32) {
    e.register_double(addr, move |_, _| n025_ret(eax));
}

fn n025_stub_st0(e: &mut Engine, addr: u32, value: f64) {
    e.register_double(addr, move |_, _| n025_st0(value));
}

fn node(e: &mut Engine, cost: f32, goal: bool, connections: &[u32]) -> u32 {
    let n = e.mem.alloc(0x40);
    e.mem.set_f32(n + 0x20, cost);
    e.mem.set_u32(n + 0x28, u32::from(goal));
    e.mem.set_u32(n + 0x2c, connections.len() as u32);
    for (i, c) in connections.iter().enumerate() {
        e.mem.set_u32(n + 0x30 + 4 * i as u32, *c);
    }
    n
}

fn noop(e: &mut Engine, addrs: &[u32]) {
    for a in addrs {
        e.register_double(*a, |_, _| Ret::default());
    }
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn object(e: &mut Engine, base: u32, size: u32) -> u32 {
    let object = e.mem.alloc(size.max(0x10));
    let vtable = e.mem.alloc(0x800);
    for slot in (0..0x800).step_by(4) {
        e.mem.set_u32(vtable + slot, base + slot);
    }
    e.mem.set_u32(object, vtable);
    object
}

fn object_with_slots(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> Ptr {
    let table = e.mem.alloc(0x400);
    for (offset, target) in slots {
        e.mem.set_u32(table + offset, *target);
    }
    let object = e.mem.alloc(size);
    e.mem.set_u32(object, table);
    Ptr::new(object)
}

fn ok(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn package(e: &mut Engine, avoided: &[u32]) -> Ptr {
    let this: Ptr = Ptr::new(e.mem.alloc(0xb0));
    for reference in avoided {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), *reference);
            e.call(LIST_APPEND, &args![field(this, AVOID_LIST), slot]);
        });
    }
    this
}

fn pair(e: &mut Engine, first: u32, second: u32) -> u32 {
    let p = e.mem.alloc(8);
    e.mem.set_u32(p, first);
    e.mem.set_u32(p + 4, second);
    p
}

fn pick_doubles(e: &mut Engine) -> (u32, u32) {
    constants(e);
    answer(e, TIMER_NOW, 1000);
    e.register_double(SET_MARKER_RESERVED, nothing);
    e.map(DATA_HANDLER, 4);
    e.register_double(ARRAY_RELEASE, nothing);
    e.register_double(ACTIVITY_TIMES, |e, a| {
        e.mem.set_f32(a[1], 30.0);
        e.mem.set_f32(a[2], 1.0);
        Ret::default()
    });
    sandbox_calendar(e, 2, 10.0);
    e.map(SETTING_RADIUS, 8);
    e.mem.set_f32(SETTING_RADIUS + 4, 100.0);
    e.map(SETTING_DIALOGUE_RANGE, 8);
    e.mem.set_f32(SETTING_DIALOGUE_RANGE + 4, 50.0);
    e.register_double(SETTING_FLOAT, |_, a| (a[0] + 4).into_ret());
    e.register_double(SETTING_INT, |_, a| (a[0] + 4).into_ret());
    for setting in [
        SETTING_PREVIOUS_TARGET_SECONDS,
        SETTING_SCAN_DELAY_A,
        SETTING_SCAN_DELAY_B,
    ] {
        e.map(setting, 8);
        e.mem.set_u32(setting + 4, 2);
    }
    // The scan delay is drawn between the two settings' seconds by 00944460.
    e.mem.set_u32(SETTING_SCAN_DELAY_A + 4, 3);
    random_draws(e);
    word_of(e, REFERENCE_CELL, 0x40);
    answer(e, CELL_GET_WORLD_SPACE, 0x30);
    answer(e, REFERENCE_GET_WORLD_SPACE, 0x30);
    answer(e, CELL_FLAG_0, 0);
    word_of(e, WORD_AT_8, 8);
    word_of(e, WORD_AT_4, 4);
    word_of(e, CHOICE_TARGET, 0);
    word_of(e, CHOICE_FULL_SCORE, 0xc);
    e.register_double(CHOICE_SET_FULL_SCORE, |e, a| {
        e.mem.set_u32(a[0] + 0xc, a[1]);
        Ret::default()
    });
    e.register_double(SCORE, |_, a| a[0].into_ret());
    e.register_double(ELEMENT_TARGET, |e, a| {
        (e.mem.u32(a[0] + 4) + (a[1] << 4)).into_ret()
    });
    e.register_double(POSITION_DIFFERENCE, |e, a| {
        for i in 0..3 {
            let d = e.mem.f32(a[0] + 4 * i) - e.mem.f32(a[2] + 4 * i);
            e.mem.set_f32(a[1] + 4 * i, d);
        }
        a[1].into_ret()
    });
    e.register_double(SQUARED_LENGTH, |e, a| {
        let mut sum = 0.0f32;
        for i in 0..3 {
            let v = e.mem.f32(a[0] + 4 * i);
            sum += v * v;
        }
        sum.into_ret()
    });
    answer(e, REFERENCE_HAS_FREE_MARKER, 1);
    answer(e, REFERENCE_GET_FIRST_FREE_MARKER_INDEX, 2);
    answer(e, BASE_COMPONENT_BYTE_6, 1);
    answer_float(e, GET_PROCEDURE_DURATION, 4.0);
    answer(e, RAND, 7);
    answer(e, MOBILE_OBJECT_GET_CURRENT_PACKAGE, 0);
    let position = e.mem.alloc(12);
    let actor = sandbox_object(e, &[(0x1f4, 0x0600_01f4)]);
    e.register_double(0x0600_01f4, move |_, _| position.into_ret());
    word_of(e, OBJECT_AT_0X68, 0x68);
    (actor, position)
}

fn place_actor(e: &mut Engine, actor: Ptr, process: u32, x: f32, space: u32) {
    e.mem.set_u32(actor.addr() + 0x38, process);
    e.mem.set_f32(actor.addr() + ACTOR_LOCATION, x);
    e.mem.set_u32(actor.addr() + ACTOR_LOCATION + 0x0c, space);

    e.mem.set_f32(actor.addr() + 0x40, x);
}

fn place_choices(e: &mut Engine, this: u32, choices: &[(u32, u32, u32)]) -> u32 {
    let buffer = e.mem.alloc(0x100);
    for (i, (t, p, s)) in choices.iter().enumerate() {
        let item = buffer + 0x10 * i as u32;
        e.mem.set_u32(item, *t);
        e.mem.set_u32(item + 4, *p);
        e.mem.set_u32(item + 8, *s);
    }
    e.mem.set_u32(this + POTENTIAL_TARGETS + 4, buffer);
    e.mem
        .set_u32(this + POTENTIAL_TARGETS + 8, choices.len() as u32);
    e.mem.set_u32(this + POTENTIAL_TARGETS + 0xc, 0x10);
    buffer
}

fn point_at(e: &Engine, addr: u32) -> [f32; 3] {
    [e.mem.f32(addr), e.mem.f32(addr + 4), e.mem.f32(addr + 8)]
}

fn pool_environment(e: &mut Engine) {
    quiet(
        e,
        &[POOL_COMPARE_EXCHANGE, POOL_DEBUG_CHECK, EMPTY_DESTRUCTOR],
    );
    e.register_double(RETURN_THIS, |_, a| ok(a[0]));
    e.register_double(PLACEMENT_NEW, |_, a| {
        assert_eq!(a[0], 0xc);
        ok(a[1])
    });
}

fn power_attack_doubles(e: &mut Engine) {
    stub(e, 0x7100_0390, 0);
    stub(e, 0x7200_0148, 0);
    stub(e, 0x7200_044c, 0);
    stub(e, 0x7200_0454, 0);
    stub(e, 0x7200_06ec, 0);
    stub(e, 0x7200_06f4, 0);
    stub(e, 0x0049_3bb0, 0);
    stub(e, 0x005f_2370, 0x55);
    stub(e, 0x0049_5740, 0x55);
    stub(e, IS_POWER_ATTACK_ACTION, 1);
    stub(e, 0x7100_01e4, 0x700);
    stub(e, ANIM_MAP_OF, 0x800);
    let sequence = object(e, 0x7900_0000, 0x10);
    e.register_double(ANIM_MAP_GET_AT, move |e, a| {
        e.mem.set_u32(a[2], sequence);
        ret(1)
    });
    stub(e, 0x7900_0010, 0x66);
    stub(e, ANIM_GROUP_OF, 0x77);
    e.register_double(ANIM_GROUP_GET_TIME, |_, a| Ret {
        st0: [0.0, 0.25, 0.75][a[1] as usize],
        ..Ret::default()
    });
    e.register_double(0x005f_4c90, |e, a| {
        for (i, v) in [1.0f32, 2.0, 3.0].iter().enumerate() {
            e.mem.set_f32(a[1] + 4 * i as u32, *v);
        }
        ret(a[1])
    });
    e.register_double(0x0045_bb20, |e, a| {
        let factor = f32::from_bits(a[2]);
        for i in 0..3 {
            let v = e.mem.f32(a[0] + 4 * i) * factor;
            e.mem.set_f32(a[1] + 4 * i, v);
        }
        ret(a[1])
    });
    stub_st0(e, REFR_GET_SCALE, 2.0);
}

fn procedure(e: &mut Engine, base: u32, kind: u32, flag_word: u32) -> u32 {
    let procedure = object(e, base, 0x40);
    e.mem.set_u32(procedure + 8, flag_word);
    stub(e, base + 0x34, kind);
    stubs(e, &[base, base + 0x04, base + 0x08, base + 0x0c]);
    procedure
}

fn push_open(e: &mut Engine, planner: u32, n: u32) {
    e.call(0x006b_94a0, &args![planner + 0x1ff4, n]);
}

fn put_doors(e: &mut Engine, group: Ptr<CombatGroup>, doors: &[(u32, u32, u8, u8, u8)]) {
    if e.mem.u32(group.addr() + 0x124) == 0 {
        give_search_buffers(e, group);
    }
    let buffer = e.mem.u32(group.addr() + 0x124);
    for (i, (reference, linked, attempts, investigated, reserved)) in doors.iter().enumerate() {
        let at = buffer + 12 * i as u32;
        e.mem.set_u32(at, *reference);
        e.mem.set_u32(at + 4, *linked);
        e.mem.set_u8(at + 8, *attempts);
        e.mem.set_u8(at + 9, *investigated);
        e.mem.set_u8(at + 10, *reserved);
    }
    e.mem.set_u32(group.addr() + 0x128, doors.len() as u32);
}

fn put_locations(e: &mut Engine, group: Ptr<CombatGroup>, locations: &[([f32; 3], u32, f32, u32)]) {
    give_search_buffers(e, group);
    let buffer = e.mem.u32(group.addr() + 0x114);
    for (i, (point, space, score, id)) in locations.iter().enumerate() {
        let at = buffer + 0x1c * i as u32;
        for (axis, value) in point.iter().enumerate() {
            e.mem.set_f32(at + 4 * axis as u32, *value);
        }
        e.mem.set_u32(at + 0x0c, *space);
        e.mem.set_f32(at + 0x10, NOW);
        e.mem.set_u32(at + 0x14, *id);
        e.mem.set_f32(at + 0x18, *score);
    }
    e.mem.set_u32(group.addr() + 0x118, locations.len() as u32);
}

fn put_point(e: &mut Engine, addr: u32, x: f32, y: f32, z: f32) {
    e.mem.set_f32(addr, x);
    e.mem.set_f32(addr + 4, y);
    e.mem.set_f32(addr + 8, z);
}

fn put_radius_settings(e: &mut Engine, smaller: f32, larger: f32) {
    e.set_global(0x011f_1100u32, smaller);
    e.set_global(0x011f_1104u32, larger);

    e.set_global(SEARCH_RADIUS_TABLE + 12, 0x011f_1100u32);
    e.set_global(SEARCH_RADIUS_TABLE + 16, 0x011f_1104u32);
    e.set_global(SEARCH_RADIUS_TABLE + 20, 0x011f_1104u32);
}

fn put_setting(e: &mut Engine, setting: u32, value: f32) {
    e.mem.set_f32(setting + 4, value);
}

fn quiet(e: &mut Engine, addrs: &[u32]) {
    for addr in addrs {
        e.register_double(*addr, |_, _| Ret::default());
    }
}

/// 00944460 takes the game's generator from 00476c00, here already made (its guard's bit 0 set,
/// dis 00476c22..00476c2a), and draws below the span with 00aa5230 (dis 0094446b, 00944472,
/// 00944491), which answers the span's top.
fn random_draws(e: &mut Engine) {
    e.map(RANDOM_GENERATOR_MADE & !0xfff, 0x1000);
    e.mem.set_u32(RANDOM_GENERATOR_MADE, 1);
    e.register_double(RANDOM_DRAW, |_, a| a[1].saturating_sub(1).into_ret());
}

fn record(e: &mut Engine, addrs: &[u32]) {
    for &addr in addrs {
        e.register_double(addr, |_, _| Ret::default());
    }
    e.call_log = Some(vec![]);
}

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ret_f64(v: f64) -> Ret {
    Ret {
        st0: v,
        ..Ret::default()
    }
}

fn package_mob(e: &mut Engine) -> Ptr {
    object_with_slots(
        e,
        0x1c4,
        &[
            (0x100, FAKE_IS_ACTOR),
            (0x160, FAKE_SLOT_160),
            (0x25c, FAKE_SLOT_25C),
        ],
    )
}

fn run_package(
    e: &mut Engine,
    scene: &Package,
    owner_items: &[u32],
) -> (Ptr<PackageUpdateTaskData>, Ptr, Ptr, u32) {
    tasks_engine(e);
    e.set_global(RESTORE_AMOUNT, 2.0f32);
    e.map(PACKAGE_PLAYER, 0x1000);
    let player: Ptr = Ptr::new(PACKAGE_PLAYER);
    e.set_global(TASKS_PLAYER_CHARACTER, player.addr());

    let process = object_with_slots(e, 0x300, &[(0x24, FAKE_SLOT_24)]);
    // 00931850 reads the process's level at +0x28 (0045cd60).
    e.mem.set_u32(process.addr() + 0x28, scene.process_type);
    let mob = package_mob(e);
    e.mem.set_u8(mob.addr() + 0xbc, u8::from(scene.process_me));
    if scene.has_process {
        e.mem.set_u32(mob.addr() + 0x68, process.addr());
    }
    quiet(e, &[FAKE_SLOT_24, FAKE_SLOT_25C]);
    // 008b0520 answers false at once for an actor whose slot 0x160 holds.
    e.register_double(FAKE_SLOT_160, |_, _| ok(1));
    let is_actor = scene.is_actor;
    e.register_double(FAKE_IS_ACTOR, move |_, _| ok(u32::from(is_actor)));
    let guard = scene.guard_576d30;
    e.register_double(0x0057_6d30, move |_, _| ok(u32::from(guard)));
    e.register_double(0x0044_0d80, |_, _| ok(0));
    e.register_double(0x0044_0da0, |_, _| ok(0));
    e.register_double(TASKS_GET_PROCESS, |e, a| ok(e.mem.u32(a[0] + 0x68)));

    let owner = e.mem.alloc(0x20);
    let first = e.mem.alloc(8);
    for item in owner_items {
        list_append(e, first, *item);
    }
    e.mem.set_u32(owner + 0xc, first);
    e.register_double(0x005d_43c0, |_, _| ok(OWNER_EXTRA));
    e.register_double(0x0042_2700, move |_, _| ok(owner));
    e.register_double(NODE_DATA, |_, a| ok(a[0]));
    e.register_double(TASKS_NODE_NEXT, |e, a| ok(e.mem.u32(a[0] + 4)));
    e.register_double(0x005a_e3d0, |e, a| {
        let item = e.mem.u32(a[1]);
        list_append(e, a[0], item);
        Ret::default()
    });

    quiet(e, &[0x0042_2690, 0x0047_0470, 0x0047_02f0, 0x0042_2720]);
    e.register_double(0x0082_56d0, |_, a| ok(u32::from(a[0] != 0)));

    let this: Ptr<PackageUpdateTaskData> = e.new_object();
    e.mem.set_u32(this.addr() + 0x18, 0x5555);
    log_calls(e);
    e.call(0x008c_8be0, &args![this, mob]);
    (this, mob, player, owner)
}

fn sandbox_calendar(e: &mut Engine, day: u32, hour: f32) {
    e.map(GAME_CALENDAR & !0xfff, 0x1000);
    e.mem.set_u32(GAME_CALENDAR + CALENDAR_DAYS_PASSED, day);
    answer_float(e, CALENDAR_GET_HOUR, hour);
}

fn sandbox_object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let size = slots.iter().map(|(s, _)| s + 4).max().unwrap_or(4);
    let vtable = e.mem.alloc(size);
    for (slot, sandbox_target) in slots {
        e.mem.set_u32(vtable + slot, *sandbox_target);
    }
    let sandbox_object = e.mem.alloc(0x80);
    e.mem.set_u32(sandbox_object, vtable);
    sandbox_object
}

fn sandbox_target(e: &mut Engine, x: f32, slot: u32) -> u32 {
    let position = e.mem.alloc(12);
    e.mem.set_f32(position, x);
    let sandbox_target = sandbox_object(e, &[(0x1f4, slot)]);
    e.register_double(slot, move |_, _| position.into_ret());
    sandbox_target
}

fn saving(e: &mut Engine, blocks: bool, debug: bool) {
    e.mem.set_u8(GAME + 0x10, blocks as u8);
    e.mem.set_u8(SAVE_DEBUG_SETTING, debug as u8);
    e.mem.set_u32(GAME + 0x14, GAME + 0x100);
    e.register_double(USE_BLOCKS, |e, a| e.mem.u8(a[0] + 0x10).into_ret());
    e.register_double(ALARM_SETTING_VALUE, |_, a| a[0].into_ret());
    e.register_double(WRITE_POSITION, |e, a| e.mem.u32(a[0] + 0x14).into_ret());
    e.register_double(WRITE, |e, a| {
        let position = e.mem.u32(a[0] + 0x14);
        e.mem.set_u32(a[0] + 0x14, position + a[2]);
        Ret::default()
    });
    e.register_double(SAVE_NUMERIC_ID, |e, a| {
        let position = e.mem.u32(a[0] + 0x14);
        e.mem.set_u32(a[0] + 0x14, position + a[2]);
        Ret::default()
    });
    e.register_double(ALARM_FORM_ID, |_, a| (a[0] + 1).into_ret());
    e.register_double(SAVE_RECORD, |_, _| 0u32.into_ret());
    e.register_double(ERROR_PRINT, |_, _| Ret::default());
    e.register_double(DEBUG_PRINT, |_, _| Ret::default());
}

fn scan_doubles(e: &mut Engine) -> (u32, u32) {
    e.map(SETTING_RADIUS, 8);
    e.register_double(SETTING_FLOAT, |_, a| (a[0] + 4).into_ret());
    e.mem.set_f32(SETTING_RADIUS + 4, 500.0);
    e.map(DATA_HANDLER, 4);
    e.set_global(DATA_HANDLER, 0x0700_0000u32);
    word_of(e, REFERENCE_CELL, 0x40);
    e.register_double(ARRAY_RELEASE, nothing);
    e.register_double(FUNCTOR_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u32(a[0] + 4, a[2]);
        a[0].into_ret()
    });
    e.register_double(ENUM_REFERENCES_CLOSE_TO_POINT, nothing);
    e.register_double(SET_TARGETED, nothing);
    let position = e.mem.alloc(12);
    e.mem.set_f32(position, 1.0);
    let actor = sandbox_object(e, &[(0x1f4, 0x0600_01f4)]);
    e.register_double(0x0600_01f4, move |_, _| position.into_ret());
    e.mem.set_u32(actor + 0x40, 0x0800_0000);
    let package = e.mem.alloc(0x28);
    (actor, package)
}

fn schedule(e: &mut Engine, bytes: &[(u32, u8)], ints: &[(u32, i32)], count: u32) -> Schedule {
    e.map(0x011a_3000, 0x1000);
    e.map(0x011f_1000, 0x1000);
    e.map(0x011c_3000, 0x1000);
    e.map(0x011d_1000, 0x1000);
    e.mem.set_u8(0x011a_34e7, 0);
    e.mem.set_u8(0x011f_1220, 1);
    let manager: Ptr = Ptr::new(e.mem.alloc(0x10184));
    let table = e.mem.alloc(0x40);
    e.mem.set_u32(table + 4, PUSH_SLOT);
    e.mem.set_u32(table + 0xc, QUEUE_RUN);
    e.mem.set_u32(table + 0x10, QUEUE_DRAIN);
    for offset in TASKLET_OFFSETS {
        e.mem.set_u32(manager.addr() + offset + 0x1c, table);
    }
    let log = Rc::new(RefCell::new(Vec::new()));
    let base = manager.addr();
    e.register_double(PUSH_SLOT, move |e, a| {
        let message = a[1];
        log.borrow_mut().push((
            a[0] - 0x1c - base,
            e.mem.u32(message),
            e.mem.u32(message + 4),
            e.mem.u32(message + 8),
        ));
        ok(1)
    });
    e.register_double(QUEUE_RUN, |_, _| ok(0));
    let mut cells = Vec::new();
    for (setting, value) in bytes {
        let cell = e.mem.alloc(1);
        e.mem.set_u8(cell, *value);
        cells.push((*setting, cell));
    }
    let byte_cells = cells.clone();
    e.register_double(SETTING_BYTE, move |_, a| {
        ok(byte_cells.iter().find(|(s, _)| *s == a[0]).unwrap().1)
    });
    let mut int_cells = Vec::new();
    for (setting, value) in ints {
        let cell = e.mem.alloc(4);
        e.mem.set_i32(cell, *value);
        int_cells.push((*setting, cell));
    }
    e.register_double(TASKS_SETTING_INT, move |_, a| {
        ok(int_cells.iter().find(|(s, _)| *s == a[0]).unwrap().1)
    });
    e.register_double(0x0071_7e50, |_, a| {
        assert_eq!(a, &[TASKS_PROCESS_LISTS]);
        ok(ACTOR_LIST)
    });
    e.register_double(0x005b_e5c0, move |_, a| {
        assert_eq!(a, &[ACTOR_LIST, 0]);
        ok(count)
    });
    e.register_double(0x0096_8670, |_, a| {
        assert_eq!(a[0], ACTOR_LIST);
        ok(0x5000 + a[1])
    });
    quiet(e, &[0x0070_34c0, 0x0070_3490]);
    Schedule { manager }
}

fn search_engine(e: &mut Engine) {
    group_engine(e);
    add_search_fakes(e);
    time_stamp_limit(e);
}

/// The time stamps' saves and loads, main's natives, run: they read their `FLT_MAX`.
fn time_stamp_limit(e: &mut Engine) {
    e.map(TIME_STAMP_LIMIT_PAGE, 0x1000);
    e.mem.set_f32(TIME_STAMP_LIMIT, f32::MAX);
}

fn search_planner(e: &mut Engine) -> u32 {
    array_doubles(e);
    let p = e.mem.alloc(0x2100);
    e.mem.set_u32(p, N023_VTABLE);
    n023_object(e, &[]);
    e.register_double(planner_address(8), |e, a| e.mem.u32(a[1] + 0x28).into_ret());
    e.register_double(planner_address(4), |e, a| {
        let count = e.mem.u32(a[1] + 0x2c);
        for i in 0..count {
            let next = e.mem.u32(a[1] + 0x30 + 4 * i);
            let n = e.mem.u32(a[2] + 8);
            let buffer = e.mem.u32(a[2] + 4);
            e.mem.set_u32(buffer + 4 * n, next);
            e.mem.set_u32(a[2] + 8, n + 1);
        }
        Ret::default()
    });

    e.register_double(0x006b_94a0, |e, a| {
        let bucket = a[0] + 4;
        let head = e.mem.u32(bucket);
        e.mem.set_u32(a[1] + 0x18, head);
        if head != 0 {
            e.mem.set_u32(head + 0x14, a[1] + 0x18);
        }
        e.mem.set_u32(bucket, a[1]);
        Ret::default()
    });
    noop(e, &[0x006b_9540, 0x0040_fca0]);
    e.register_double(0x006b_9130, |e, a| Ret {
        st0: f64::from(e.mem.f32(a[0] + 0x20)),
        ..Ret::default()
    });
    e.register_double(0x0040_1020, |_, _| 0x5500u32.into_ret());
    e.register_double(0x00aa_42e0, |_, _| 0x5600u32.into_ret());
    p
}

fn search_start_engine(e: &mut Engine) {
    search_engine(e);
    e.set_global(HALF_FLOAT, 0.5f32);
    e.set_global(0x011c_f870u32, 4.0f32);
    e.set_global(0x011c_e35cu32, 9.0f32);
    e.set_global(0x011c_f24cu32, 2.0f32);
    e.set_global(0x011c_e528u32, 0.0f32);
    e.mem.set_f64(0x0107_3568, 70.0);
    e.mem.set_f64(0x0101_db88, 30.0);
    e.register_double(RANDOM_FLOAT, |_, _| 3.5f32.into_ret());
    e.register_double(WORLD_LOCATION_DISTANCE, |_, _| 0.0f64.into_ret());
    record(
        e,
        &[
            POINTER_ARRAY_CONSTRUCT,
            POINTER_ARRAY_DESTRUCT,
            COLLECT_TELEPORT_DOORS,
            ARRAY_SORT,
        ],
    );
}

fn search_start_group(e: &mut Engine) -> Ptr<CombatGroup> {
    let space = e.mem.alloc(8);
    put_radius_settings(e, 10.0, 30.0);
    let member = actor(e, 1);
    place_actor(e, member, 0, 5.0, space);
    let (t0, t1) = (actor(e, 2), actor(e, 3));
    let group = group_with(e, &[t0, t1], &[member]);

    let (first, second) = (target_entry(e, group, 0), target_entry(e, group, 1));
    for (target, detected, noticed) in [(first, 60.0f32, 70.0f32), (second, 80.0, 50.0)] {
        e.set(target, CombatTarget::fLastDetectedTimeStamp, detected);
        e.set(target, CombatTarget::fLastNoticedTimeStamp, noticed);
        e.set(target, CombatTarget::fLastAttackedMemberTimeStamp, 0.0f32);
        e.set(target, CombatTarget::sLastSearchNoticed, 7);
        let x = if target == first { 10.0f32 } else { 20.0 };
        e.mem.set_f32(target.addr() + 0x18, x);
    }
    give_search_buffers(e, group);
    group
}

fn search_step_engine(e: &mut Engine) {
    search_engine(e);
    add_process_fakes(e);
    fuller_actor_vtable(e);
    e.set_global(DIALOGUE_MANAGER, 0x4444u32);
    e.register_double(NI_POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(GROUP_OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(LOS_GRID_MAP_CONSTRUCT, |_, a| a[0].into_ret());
    e.register_double(WORLD_LOCATION_GET_CELL_OR_WORLD, |e, a| {
        e.mem.set_u32(a[1], 0xbb);
        e.mem.set_u32(a[2], 0xaa);
        true.into_ret()
    });
    e.register_double(FIND_CLOSEST_POINT_ON_NAVMESH, |_, _| true.into_ret());
    e.register_double(PATHING_LOCATION_RESOLVE, |_, _| true.into_ret());
    e.register_double(REFERENCE_SPACE, |e, a| {
        e.mem.u32(a[0] + ACTOR_LOCATION + 0x0c).into_ret()
    });

    e.register_double(PATHING_LOCATION_FROM_ACTOR, |e, a| {
        let info = e.mem.u8(a[1] + 0x3f) as u32;
        e.mem.set_u32(a[0] + 0x10, info);
        a[0].into_ret()
    });
    e.register_double(LOCATION_ARRAY_ADD, |e, a| {
        let size = e.mem.u32(a[0] + 8);
        e.mem.set_u32(a[0] + 8, size + 1);
        Ret::default()
    });
    e.register_double(CLAMP_ANGLE, |_, a| (f32::from_bits(a[0]) + 1.0).into_ret());
    random_draws(e);
    record(
        e,
        &[
            LOS_GRID_MAP_STEP,
            LOS_GRID_MAP_UPDATE,
            LOS_GRID_MAP_APPLY,
            PATHING_LOCATION_FROM_POINT,
            PATHING_LOCATION_SET_POINT,
            PATHING_LOCATION_DESTRUCT,
            LOCATION_ARRAY_DESTRUCT,
            ANGLE_ARRAY_CONSTRUCT,
            ANGLE_ARRAY_DESTRUCT,
            ANGLE_ARRAY_ADD,
            TIMER_RESET,
            ARRAY_CLEAR,
        ],
    );
}

fn sequence_st0(e: &mut Engine, addr: u32, results: Vec<f64>) {
    let mut next = 0;
    e.register_double(addr, move |_, _| {
        let value = results[next.min(results.len() - 1)];
        next += 1;
        n025_st0(value)
    });
}

fn slot(e: &mut Engine, slot: u32, eax: u32) {
    n025_stub(e, N025_SLOTS + slot, eax);
}

fn slot_st0(e: &mut Engine, slot: u32, value: f64) {
    n025_stub_st0(e, N025_SLOTS + slot, value);
}

fn standard_handlers() -> [(u32, u32); 3] {
    [(0x10, HANDLE_COUNT), (0x14, HANDLE_MOB), (0x18, HANDLE_END)]
}

fn strategy_engine(e: &mut Engine) {
    search_engine(e);
    log_calls(e);
    e.register_double(STRATEGY_INDEX, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.set_global(STRATEGY_DELAY, 5.0f32);
    e.put_vtable(0x7220_0000, &[0, 0, fake(8)]);
    e.register_double(fake(8), |e, a| e.mem.u8(a[0] + 8).into_ret());
}

fn stub(e: &mut Engine, addr: u32, eax: u32) {
    e.register_double(addr, move |_, _| ret(eax));
}

fn stub_st0(e: &mut Engine, addr: u32, st0: f64) {
    e.register_double(addr, move |_, _| Ret {
        st0,
        ..Ret::default()
    });
}

fn stubs(e: &mut Engine, addrs: &[u32]) {
    for addr in addrs {
        stub(e, *addr, 0);
    }
}

fn target_entry(e: &Engine, group: Ptr<CombatGroup>, index: u32) -> Ptr<CombatTarget> {
    Ptr::new(e.mem.u32(group.addr() + 0x0c) + 0x68 * index)
}

fn tasklet(e: &mut Engine, size: u32, handlers: &[(u32, u32)]) -> Ptr {
    let this: Ptr = object_with_slots(e, size, handlers);
    let queue_table = e.mem.alloc(0x40);
    e.mem.set_u32(queue_table + 0xc, QUEUE_RUN);
    e.mem.set_u32(queue_table + 0x10, QUEUE_DRAIN);
    e.mem.set_u32(this.addr() + 0x1c, queue_table);
    this
}

fn tasks_engine(e: &mut Engine) {
    for page in [
        0x011d_e000u32,
        0x011d_f000,
        0x011d_8000,
        0x011e_0000,
        0x0101_2000,
        0x0101_7000,
        0x0101_6000,
    ] {
        e.map(page, 0x1000);
    }
    e.set_global(TASKS_ZERO, 0.0f64);
}

fn thread_environment(e: &mut Engine) {
    e.map(0x011c_3000, 0x1000);
    e.set_global(THREAD_SAFE_FILES_OWNER, 0x7300_0000u32);
    let memory_system = object_with_slots(
        e,
        0x10,
        &[(0x0c, MEMORY_SYSTEM_INIT), (0x10, MEMORY_SYSTEM_QUIT)],
    )
    .addr();
    let allocator = object_with_slots(e, 0x10, &[(0x04, ALLOCATE), (0x08, TASKS_FREE)]).addr();
    let block = e.mem.alloc(0x20);
    e.register_double(MEMORY_SYSTEM_GET_INSTANCE, move |_, _| ok(memory_system));
    e.register_double(ROUTER_WORD, move |_, _| ok(allocator));
    e.register_double(RETURN_THIS, |_, a| ok(a[0]));
    e.register_double(ALLOCATE, move |_, _| ok(block));
    quiet(
        e,
        &[
            MEMORY_SYSTEM_INIT,
            MEMORY_SYSTEM_QUIT,
            TASKS_FREE,
            HK_INIT_THREAD,
            HK_QUIT_THREAD,
            ROUTER_SET_WORD_C,
            CREATE_THREAD_SAFE_FILES,
        ],
    );
}

fn tree_doubles(e: &mut Engine) -> std::rc::Rc<std::cell::RefCell<Vec<[u32; 4]>>> {
    let inserted = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let seen = inserted.clone();
    e.register_double(SEND_MESSAGE, move |e, a| {
        assert_eq!((a[1], a[2]), (TREE_INSERT_ITEM, 0));
        let tv = a[3];
        assert_eq!(
            (e.mem.u32(tv + 4), e.mem.u32(tv + 8)),
            (TREE_LAST, TREE_ITEM_MASK)
        );
        let item = [
            e.mem.u32(tv),
            e.mem.u32(tv + 0x18),
            e.mem.u32(tv + 0x20),
            e.mem.u32(tv + 0x2c),
        ];
        assert_eq!(e.mem.u32(tv + 0x24), item[2]);
        seen.borrow_mut().push(item);
        (0x100 + seen.borrow().len() as u32).into_ret()
    });
    e.register_double(TREE_TEXT, |e, a| {
        if a[0] < 0x2000_0000 {
            a[0].into_ret()
        } else {
            e.mem.u32(a[0]).into_ret()
        }
    });
    inserted
}

fn window_with_map(e: &mut Engine) -> (u32, u32) {
    let map = e.mem.alloc(4 * 0x7f7);
    let planner = e.mem.alloc(4);
    e.mem.set_u32(planner, map);
    e.register_double(0x007d_6bb0, |e, a| e.mem.u32(a[0]).into_ret());
    e.register_double(NODE_PARENT, |e, a| e.mem.u32(a[0] + 0x10).into_ret());
    let window = e.mem.alloc(0x40);
    e.mem.set_u32(window + 0x30, planner);
    (window, map)
}

fn with_manager(e: &mut Engine) {
    e.set_global(GROUP_COMBAT_MANAGER, MANAGER);
}

fn word(value: u32) -> Ret {
    value.into_ret()
}

fn word_of(e: &mut Engine, addr: u32, offset: u32) {
    e.register_double(addr, move |e, a| e.mem.u32(a[0] + offset).into_ret());
}

fn prepare_the_hash_and_the_clear(_e: &mut Engine) -> Vec<u32> {
    args![0u32, 0x7f8u32].to_vec()
}

fn prepare_the_alarm_package_keeps_crimes(e: &mut Engine, stage: u32) -> Vec<u32> {
    const ACTOR: u32 = 0x6600;
    const PAGE_SIZE: u32 = 0x1000;
    alarm_engine(e);
    e.register_double(PACKAGE_CONSTRUCT, |_, _| Ret::default());
    e.register_double(PACKAGE_DESTRUCT, |_, _| Ret::default());
    e.register_double(PACKAGE_COPY, |_, _| Ret::default());
    e.register_double(ALARM_OPERATOR_DELETE, |_, _| Ret::default());
    e.map(ACTOR & !(PAGE_SIZE - 1), PAGE_SIZE);
    let this = e.mem.alloc(0x90);
    e.call(0x009e_c5d0, &args![this]);

    if stage == 0 {
        return args![this, 0x4400u32].to_vec();
    }

    e.call(0x009e_c670, &args![this, 0x4400u32]);
    if stage == 1 {
        return args![this, 0x4400u32].to_vec();
    }

    e.call(0x009e_c810, &args![this, 0x4400u32]);
    if stage == 2 {
        return args![this, 0x4500u32].to_vec();
    }

    e.call(0x009e_c830, &args![this, 0x4500u32]);
    if stage == 3 {
        return args![this, 0x4500u32].to_vec();
    }

    e.call(0x009e_c810, &args![this, 0x4500u32]);
    if stage == 4 {
        return args![this, 0x4400u32, ACTOR].to_vec();
    }

    e.call(0x009e_c850, &args![this, 0x4400u32, ACTOR]);

    e.mem.set_u64(this + 0x80, 0);
    args![this, 0x4500u32, ACTOR].to_vec()
}

fn prepare_the_known_actor_list(e: &mut Engine, stage: u32) -> Vec<u32> {
    alarm_engine(e);
    let this = crime(e);
    e.call(0x009e_b9c0, &args![this, 0x6600u32]);
    e.call(0x009e_b9c0, &args![this, 0x6600u32]);
    e.call(0x009e_b9c0, &args![this, 0x6700u32]);
    if stage == 0 {
        return args![this, 0x6700u32].to_vec();
    }

    e.call(0x009e_b9a0, &args![this, 0x6700u32]);
    if stage == 1 {
        return args![this, 0x6800u32].to_vec();
    }

    e.call(0x009e_b9a0, &args![this, 0x6800u32]);
    e.call(0x009e_bab0, &args![this]);
    if stage == 2 {
        return args![this, 0x6600u32].to_vec();
    }

    e.call(0x009e_ba00, &args![this, 0x6600u32]);

    let _ = alarm_calls(e, LIST_REMOVE);

    let other = crime(e);
    e.call(0x009e_bab0, &args![other]);

    e.register_double(EXTRA_DATA, |_, a| a[0].into_ret());
    e.register_double(CRIME_LIST, |_, a| {
        if a[0] == 0x6600 { 0x6610u32 } else { 0 }.into_ret()
    });
    args![this].to_vec()
}

fn prepare_choice_array_construct_and_initialize(e: &mut Engine) -> Vec<u32> {
    let array = sandbox_object(e, &[(4, 0x0600_0004)]);
    e.register_double(0x0600_0004, |e, a| e.mem.alloc(a[1] * 16).into_ret());
    let _ = e.mem.u32(array);
    args![array].to_vec()
}

fn prepare_the_first_bucket_entry_of_the_node_map(e: &mut Engine, stage: u32) -> Vec<u32> {
    let map = e.mem.alloc(4 * 0x7f7);
    if stage == 0 {
        return args![map].to_vec();
    }

    e.call(0x0099_6320, &args![map]);
    e.mem.set_u32(map + 4 * 0x7f6, 9);
    e.mem.set_u32(map + 4 * 0x400, 8);
    args![map].to_vec()
}

fn prepare_a_new_crime_takes_its_number_and_stamps(e: &mut Engine) -> Vec<u32> {
    alarm_engine(e);
    calendar(e, 3, 5, 2);
    e.register_double(SET_TARGETED, |_, _| Ret::default());
    e.register_double(TIME_STAMP_CONSTRUCT, |_, _| Ret::default());
    e.register_double(COMBAT_TIME, |_, _| ret_f64(12.5));
    e.register_double(ALARM_TIME_STAMP_SET, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    e.set_global(PROCESS_LISTS + 0x103b8, 41u32);
    let this = crime(e);
    e.mem.set_u32(this.addr(), 9);
    e.mem.set_u8(this.addr() + 0x10, 1);
    let _ = e
        .call(
            0x009e_b500,
            &args![this, 4u32, 0x7000u32, 0x7100u32, 0x7200u32, 3u32, 0x7300u32],
        )
        .u32();

    calendar(e, 3, 0xfe, 2);

    e.call(
        0x009e_b500,
        &args![this, 4u32, 0u32, 0u32, 0u32, 0u32, 0u32],
    );

    args![PROCESS_LISTS].to_vec()
}

fn prepare_clear_parallel_flag_signals_index_two_then_clears_the_byte(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    tasks_engine(e);
    quiet(e, &[0x008c_7490]);
    e.mem.set_u32(0x011d_fc24 + 8, 0xaaaa);
    let manager: Ptr = Ptr::new(e.mem.alloc(0x10184));
    e.mem.set_u8(manager.addr() + 0x10180, 1);
    log_calls(e);
    if stage == 0 {
        return args![manager].to_vec();
    }

    e.call(0x008c_a300, &args![manager]);

    args![manager].to_vec()
}

fn prepare_set_location_target_ref_and_world_location(e: &mut Engine) -> Vec<u32> {
    n025_engine(e);
    let f = n025_fixture(e, false);
    put_setting(e, LOCATION_TARGET_DISTANCE_SETTING, 7.0);
    sequence_st0(e, 0x0040_4010, vec![50.0, 60.0]);
    let world = e.mem.alloc(16);
    for k in 0..4u32 {
        e.mem.set_u32(world + 4 * k, 0x100 + k);
    }
    n025_stub(e, GET_WORLD_LOCATION, world);
    let _log = n025_logged(e, |e| {
        e.call(0x009a_0790, &args![f.state, 0x900u32, 2u32, 1.0f32, 2.0f32]);
    });
    let _ = e.get(f.state, CombatState::pLocationTarget);

    let _ = n025_logged(e, |e| {
        e.call(0x009a_0790, &args![f.state, 0u32, 2u32, 1.0f32, 2.0f32]);
    });

    sequence_st0(e, 0x0040_4010, vec![5.0, 6.0]);
    args![f.state, world, 3u32, 1.0f32, 2.0f32].to_vec()
}

fn prepare_forward_distance_and_attacker_query(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let this = controller(e);
    let _ = attacker(e, this);
    power_attack_doubles(e);
    if stage == 0 {
        return args![this, 0x5cu32].to_vec();
    }

    e.call(0x0098_0090, &args![this, 0x5cu32]);
    let out = e.mem.alloc(12);
    let _ = logged(e, |e| {
        e.call(0x0098_00e0, &args![this, 0x5cu32, out]);
    });

    stub(e, IS_POWER_ATTACK_ACTION, 0);
    args![this, 0x5cu32].to_vec()
}

fn prepare_location_target_distances(e: &mut Engine) -> Vec<u32> {
    n025_engine(e);
    let f = n025_fixture(e, true);
    let target = n025_new_location_target(e, f.state, 2);
    e.mem.set_f32(target + 0x18, 100.0);
    e.mem.set_f32(target + 0x1c, 200.0);

    let _ = e.call(0x009a_0b00, &args![f.state]).f64();

    n025_stub(e, 0x0097_ee90, 1);
    e.call(0x009a_0a80, &args![f.state]);
    e.call(0x009a_0b00, &args![f.state]);

    e.mem.set_u32(f.controller + 0xc0, 0);
    n025_stub(e, 0x0097_ee90, 0);
    e.call(0x009a_0a80, &args![f.state]);
    e.mem.set_u8(target, 1);
    e.call(0x009a_0a80, &args![f.state]);
    e.set(f.state, CombatState::pLocationTarget, 0);
    args![f.state].to_vec()
}

fn prepare_look_at_slots(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let this = controller(e);
    let action = procedure(e, 0x7300_0000, 1, 0);
    let movement = procedure(e, 0x7400_0000, 2, 0);
    e.set(this, CombatController::pActionProcedure, Ptr::new(action));
    e.set(
        this,
        CombatController::pMovementProcedure,
        Ptr::new(movement),
    );
    e.call(0x0098_1690, &args![this, action]);
    e.call(0x0098_1690, &args![this, movement]);
    e.call(0x0098_1690, &args![this, 0x1234u32]);
    let point = e.mem.alloc(12);
    for (i, v) in [1.0f32, 2.0, 3.0].iter().enumerate() {
        e.mem.set_f32(point + 4 * i as u32, *v);
    }
    args![this, 1u32, point, 7u32].to_vec()
}

fn prepare_pool_link_chains_the_array_and_ends_it_with_zero(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    tasks_engine(e);
    pool_environment(e);
    let pool: Ptr = Ptr::new(e.mem.alloc(0x20));
    let array = e.mem.alloc(0x30);
    log_calls(e);
    if stage == 0 {
        return args![pool, 3u32, array].to_vec();
    }

    e.call(0x008c_a830, &args![pool, 3u32, array]);

    let single = e.mem.alloc(0x10);
    e.mem.set_u32(single + 0x0c, 0xdead);
    args![pool, 1u32, single].to_vec()
}

fn prepare_enemy_factions_get_a_list_once(e: &mut Engine, stage: u32) -> Vec<u32> {
    alarm_engine(e);
    e.register_double(ALARM_OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    let this = crime(e);
    if stage == 0 {
        return args![this, 0x8800u32].to_vec();
    }

    e.call(0x009e_bae0, &args![this, 0x8800u32]);
    args![this, 0x8900u32].to_vec()
}

fn prepare_the_alarm_package_save_size_and_save(e: &mut Engine, stage: u32) -> Vec<u32> {
    alarm_engine(e);
    saving(e, true, true);
    e.register_double(PACKAGE_SAVE_SIZE, |_, _| 0x30u16.into_ret());
    e.register_double(PACKAGE_SAVE, |_, _| Ret::default());
    let this = e.mem.alloc(0x90);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x009e_c890, &args![this]);

    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x009e_c990, &args![this]);
    let _sizes: Vec<u32> = alarm_calls(e, WRITE).iter().map(|w| w[2]).collect();

    e.register_double(WRITE_POSITION, |e, a| {
        let position = e.mem.u32(a[0] + 0x14);
        e.mem.set_u32(a[0] + 0x14, position + 0x8000);
        position.into_ret()
    });
    e.mem.set_u8(SAVE_DEBUG_SETTING, 0);
    args![this].to_vec()
}

fn prepare_choice_array_add_and_remove(e: &mut Engine) -> Vec<u32> {
    e.register_double(CHOICE_ARRAY_DESTROY_ITEMS, nothing);
    e.register_double(CHOICE_ARRAY_MOVE_ITEMS, nothing);
    answer(e, CHOICE_ARRAY_GROW, 2);
    answer(e, MOVE_COUNT, 1);
    let array = e.mem.alloc(0x10);
    let buffer = e.mem.alloc(0x40);
    e.mem.set_u32(array + ARRAY_BUFFER, buffer);
    e.mem.set_u32(array + ARRAY_COUNT_OFFSET, 3);
    let item = e.mem.alloc(0x10);
    for word in 0..4 {
        e.mem.set_u32(item + 4 * word, 0x100 + word);
    }
    args![array, item].to_vec()
}

fn prepare_search_center_from_locations(e: &mut Engine) -> Vec<u32> {
    search_engine(e);
    let space = e.mem.alloc(8);
    let group = e.new_object::<CombatGroup>();
    put_radius_settings(e, 20.0, 100.0);
    e.set_global(0x011c_e7b0u32, 20.0f32);
    let first = space;
    put_locations(
        e,
        group,
        &[
            ([0.0, 0.0, 0.0], first, 40.0, 0),
            ([10.0, 0.0, 0.0], first, 20.0, 0),
        ],
    );
    e.call(0x0098_b100, &args![group]);

    let factor = 1.0f32 / 60.0;
    let _ = point_at(e, group.addr() + 0xf0);

    let _ = e.get(group, CombatGroup::fSearchRadius);
    let _ = (10.0f32 - 200.0 * factor).powi(2);

    put_radius_settings(e, 1.0, 5.0);
    e.call(0x0098_b100, &args![group]);

    let single = e.new_object::<CombatGroup>();
    put_locations(e, single, &[([3.0, 4.0, 5.0], first, 9.0, 0)]);
    args![single].to_vec()
}

fn prepare_a_plan_comes_from_a_found_or_the_best_node(e: &mut Engine, stage: u32) -> Vec<u32> {
    let p = search_planner(e);
    let manager = n023_object(e, &[]);
    e.register_double(0x00b0_0a00, move |_, _| manager.into_ret());
    e.register_double(0x0040_fc90, |_, _| 0x31u32.into_ret());
    e.register_double(planner_address(0xc), |_, a| (a[1] + 1).into_ret());
    let nodes = e.mem.alloc(0x10);
    let links = e.mem.alloc(0x10);
    e.call(SIMPLE_ARRAY_INIT, &args![nodes, 0u32, 0u32]);

    e.mem.set_u32(p + 0x2048, 0);
    if stage == 0 {
        return args![p, nodes, links, 0u32].to_vec();
    }

    e.call(0x0099_6420, &args![p, nodes, links, 0u32]);

    let best = node(e, 1.0, false, &[]);
    e.mem.set_u32(best + 8, 0x4321);
    e.mem.set_u32(p + 0x2048, best);
    if stage == 1 {
        return args![p, nodes, links, 1u32].to_vec();
    }

    e.call(0x0099_6420, &args![p, nodes, links, 1u32]);

    let goal = node(e, 1.0, true, &[]);
    push_open(e, p, goal);
    args![p, nodes, links, 0u32].to_vec()
}

fn prepare_linked_message_queue_push_appends_and_reports_allocator_failure(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    tasks_engine(e);
    pool_environment(e);
    let queue: Ptr = Ptr::new(e.mem.alloc(0x20));
    let node = e.mem.alloc(0x20);
    let pool: Ptr = Ptr::new(e.mem.alloc(0x10));
    e.mem.set_u32(pool.addr() + 8, node);
    e.mem.set_u32(queue.addr() + 8, pool.addr());
    e.mem.set_u32(queue.addr() + 0xc, 0);
    e.mem.set_u32(queue.addr() + 0x10, queue.addr() + 0x0c);
    let message = e.mem.alloc(0xc);
    for (index, value) in [0x1234, 0x5678, 0xabcd].into_iter().enumerate() {
        e.mem.set_u32(message + 4 * index as u32, value);
    }
    log_calls(e);
    if stage == 0 {
        return args![queue, message].to_vec();
    }

    e.call(0x008c_a5a0, &args![queue, message]);
    if stage == 2 {
        return args![queue, message].to_vec();
    }

    e.mem.set_u32(queue.addr() + 8, 0);
    args![queue, message].to_vec()
}

fn prepare_the_children_of_a_node_are_collected(e: &mut Engine) -> Vec<u32> {
    array_doubles(e);
    let (window, map) = window_with_map(e);
    let root = entry(e, map, 1, 0);
    let a = entry(e, map, 2, root);
    let _ = entry(e, map, 5, root);
    entry(e, map, 7, a);
    let out = e.mem.alloc(0x10);
    e.call(SIMPLE_ARRAY_INIT, &args![out, 0u32, 0u32]);
    args![window, root, out].to_vec()
}

fn prepare_worker_thread_proc_runs_queued_tasklets_until_the_kill_flag(e: &mut Engine) -> Vec<u32> {
    tasks_engine(e);
    thread_environment(e);
    let this: Ptr = Ptr::new(e.mem.alloc(0x78));
    e.mem.set_u32(this.addr() + 0x4c, 5);
    quiet(
        e,
        &[CRITICAL_SECTION_ENTER, CRITICAL_SECTION_LEAVE, 0x0044_2550],
    );

    let tasklet: Ptr = tasklet(e, 0x38, &standard_handlers());
    quiet(e, &[QUEUE_RUN]);
    e.mem.set_i32(TASK_RING + 0x40, 1);
    e.mem.set_i32(TASK_RING + 0x44, 0);
    e.mem.set_u32(TASK_RING + 0x18, tasklet.addr());

    let waits = Rc::new(RefCell::new(0u32));
    let counter = waits.clone();
    let kill = this.addr() + 0x48;
    let _ = this.addr() + 0x30;
    e.register_double(0x0044_24e0, move |e, _a| {
        *counter.borrow_mut() += 1;
        if *counter.borrow() == 2 {
            e.mem.set_u8(kill, 1);
        }
        ok(0)
    });
    log_calls(e);
    args![this].to_vec()
}

fn prepare_the_crime_save_size_and_block(e: &mut Engine, stage: u32) -> Vec<u32> {
    alarm_engine(e);
    saving(e, true, true);
    e.register_double(SLOT_130, |_, _| 0x5150u32.into_ret());
    let this = crime(e);
    know(e, this, &[0x6600, 0x6700]);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x009e_bb80, &args![this]);

    let record = e.mem.alloc(0x10);
    e.mem.set_u32(record, 0x77);
    e.mem.set_u32(record + 5, 0x1234_5678);
    let form = alarm_object(e);
    e.register_double(SAVE_RECORD, move |_, _| record.into_ret());
    e.register_double(FORM_OF_ID, move |_, _| form.into_ret());
    saving(e, false, true);
    e.register_double(SAVE_RECORD, move |_, _| record.into_ret());
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x009e_bb80, &args![this]);

    saving(e, true, false);
    e.set(this, Crime::pcrimetarget, 0x7000);
    args![this].to_vec()
}

fn prepare_activity_over_and_inside(e: &mut Engine, stage: u32) -> Vec<u32> {
    constants(e);
    let this = data(e);
    let ended = e.mem.alloc(4);
    e.mem.set_u32(this + ACTIVITY, 0xffff_ffff);
    sandbox_calendar(e, 3, 10.0);
    if stage == 0 {
        return args![this, ended].to_vec();
    }

    e.call(0x009f_3c90, &args![this, ended]);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x009f_3d50, &args![this]);

    activity(e, this, 3, 22.0, 4.0);
    let cases = [
        (3u32, 23.0f32, false, None, true),
        (4, 1.0, false, None, true),
        (4, 2.0, true, Some(1u8), false),
        (5, 0.0, true, Some(0), false),
        (2, 23.0, false, None, false),
        (3, 21.0, false, None, false),
    ];
    for (day, hour, _over, _flag, _inside) in cases {
        sandbox_calendar(e, day, hour);
        e.mem.set_u8(ended, 9);
        e.call(0x009f_3c90, &args![this, ended]);

        e.call(0x009f_3d50, &args![this]);
    }
    sandbox_calendar(e, 4, 3.0);
    args![this, 0u32].to_vec()
}

fn prepare_movement_mob_routes_by_actor_state_and_increments_for_each_message(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    const ACTOR_UPDATE: u32 = 0x7000_0220;
    const NONACTOR_A: u32 = 0x7000_0224;
    const NONACTOR_B: u32 = 0x7000_0228;
    const ACTOR_CHECK: u32 = 0x7000_022c;
    const NONACTOR_TIME: u32 = 0x7000_0230;
    // The non-actor's step (009ae580, at 008c92da): the frame timer's time (011f6394 +0xc) to its
    // slot 0x2f8 and onto its float at +0x88.
    const FRAME_TIMER: u32 = 0x011f_6394;
    const FRAME_TIME: u32 = FRAME_TIMER + 0xc;
    const NONACTOR_BYTES: u32 = 0x8c;
    tasks_engine(e);
    e.map(FRAME_TIMER & !0xfff, 0x1000);
    e.mem.set_f32(FRAME_TIME, 0.25);
    quiet(e, &[NONACTOR_TIME]);
    e.register_double(ACTOR_CHECK, |_, _| ok(1));
    quiet(e, &[ACTOR_UPDATE]);
    let actor = object_with_slots(e, 0x1c4, &[(0x100, ACTOR_CHECK), (0x348, ACTOR_UPDATE)]);
    e.mem.set_u8(actor.addr() + ACTOR_PROCESS_ME, 1);
    // 0094df60: the player sleeps while its sleep time (+0x654) is above 0.
    let player: Ptr = Ptr::new(e.mem.alloc(PLAYER_SLEEP_TIME + 4));
    e.mem.set_i32(player.addr() + PLAYER_SLEEP_TIME, 1);
    e.set_global(TASKS_PLAYER_CHARACTER, player.addr());
    let not_actor = object_with_slots(
        e,
        NONACTOR_BYTES,
        &[
            (0x100, ACTOR_CHECK),
            (0x224, NONACTOR_A),
            (0x220, NONACTOR_B),
            (0x2f8, NONACTOR_TIME),
        ],
    );
    let check_calls = Rc::new(RefCell::new(0));
    let checks = check_calls.clone();
    e.register_double(ACTOR_CHECK, move |_, _| {
        let call = *checks.borrow();
        *checks.borrow_mut() += 1;
        ok(u32::from(call == 0))
    });
    e.register_double(NONACTOR_A, |_, _| ok(0));
    e.register_double(NONACTOR_B, |_, _| ok(1));
    let this: Ptr<MovementTaskData> = e.new_object();
    log_calls(e);
    if stage == 0 {
        return args![this, actor].to_vec();
    }

    e.call(0x008c_9220, &args![this, actor]);
    args![this, not_actor].to_vec()
}

fn prepare_the_nodes_below_are_counted_recursively(e: &mut Engine, stage: u32) -> Vec<u32> {
    array_doubles(e);
    let (window, map) = window_with_map(e);
    let root = entry(e, map, 1, 0);
    let a = entry(e, map, 2, root);
    entry(e, map, 5, root);
    entry(e, map, 7, a);
    if stage == 0 {
        return args![window, root].to_vec();
    }

    e.call(0x0099_5e30, &args![window, root]);
    args![window, a].to_vec()
}

fn prepare_move_modes_and_forced_sneak(e: &mut Engine, mode: u32) -> Vec<u32> {
    engine(e);
    let this = controller(e);
    let attacker = attacker(e, this);
    // 00884f80 clears the run (0x2000) and walk (0x1000) flags of the cached values at
    // process+0x2c, word +0x44; 009815f0 calls 008b39f0 or 008b3a80, which reach the mover's
    // (+0x190) slots 4 and 8.
    let cached = e.mem.alloc(0x48);
    e.mem.set_u32(cached + 0x44, 0x3301);
    e.mem.set_u32(e.mem.u32(attacker + 0x68) + 0x2c, cached);
    let mover = object(e, MOVER_SLOTS, 0x10);
    e.mem.set_u32(attacker + ACTOR_MOVER, mover);
    stubs(e, &[MOVER_SLOTS + 4, MOVER_SLOTS + 8]);
    e.map(0x0101_6000, 0x1000);
    e.map(0x0103_2000, 0x1000);
    e.set_global(MOVE_MODE_1_WALK_MULT, 1.5f32);
    e.set_global(MOVE_MODE_4_RUN_MULT, 0.67f32);
    for (mode, flags) in [(1u32, 0x100u32), (4, 0x200), (2, 0)] {
        e.mem.set_u32(MOVE_MODE_FLAGS + 4 * mode, flags);
    }
    let _ = logged(e, |e| {
        e.call(0x0098_1570, &args![this, 1u32]);
    });

    args![this, mode].to_vec()
}

fn prepare_manager_constructor_initializes_each_tasklet_and_clears_its_worker_flag(
    e: &mut Engine,
) -> Vec<u32> {
    tasks_engine(e);
    locks::install(e);
    quiet(e, &[TASKLET_BASE_CONSTRUCTOR]);
    let this: Ptr = Ptr::new(e.mem.alloc(0x10184));
    log_calls(e);
    args![this].to_vec()
}

fn prepare_search_area_moves_when_the_radius_or_the_center_changed_enough(
    e: &mut Engine,
) -> Vec<u32> {
    search_engine(e);
    let space = e.mem.alloc(8);
    put_radius_settings(e, 20.0, 100.0);
    e.set_global(SEARCH_AREA_MARGIN, 128.0f64);
    e.set_global(SEARCH_AREA_MOVE_LIMIT, 4096.0f64);
    record(
        e,
        &[
            POINTER_ARRAY_CONSTRUCT,
            POINTER_ARRAY_DESTRUCT,
            COLLECT_TELEPORT_DOORS,
            ARRAY_SORT,
        ],
    );
    let group = e.new_object::<CombatGroup>();
    put_locations(e, group, &[([0.0, 0.0, 0.0], space, 9.0, 0)]);

    e.mem.set_f32(group.addr() + 0xf0, 0.0);
    e.set(group, CombatGroup::fSearchRadius, 20.0f32);

    e.set(group, CombatGroup::fSearchRadius, 149.0f32);
    args![group].to_vec()
}

fn prepare_a_node_chain_becomes_two_arrays_back_to_front(e: &mut Engine, stage: u32) -> Vec<u32> {
    array_doubles(e);
    let nodes_array = e.mem.alloc(0x40);
    let links_array = e.mem.alloc(0x40);
    e.call(SIMPLE_ARRAY_INIT, &args![nodes_array, 0u32, 0u32]);
    e.call(SIMPLE_ARRAY_INIT, &args![links_array, 0u32, 0u32]);

    let chain: Vec<u32> = (0..3).map(|_| e.mem.alloc(0x14)).collect();
    for (index, node) in chain.iter().enumerate() {
        e.mem.set_u32(node + 8, 0x10 + index as u32);
        e.mem.set_u32(node + 0xc, 0x20 + index as u32);
        let next = chain.get(index + 1).copied().unwrap_or(0);
        e.mem.set_u32(node + 0x10, next);
    }
    if stage == 0 {
        return args![0u32, chain[0], nodes_array, links_array].to_vec();
    }

    let _ = e.call(
        0x0099_6ae0,
        &args![0u32, chain[0], nodes_array, links_array],
    );

    let _nodes: Vec<u32> = (0..3)
        .map(|i| e.mem.u32(e.mem.u32(nodes_array + ARRAY_BUFFER) + 4 * i))
        .collect();
    let _links: Vec<u32> = (0..2)
        .map(|i| e.mem.u32(e.mem.u32(links_array + ARRAY_BUFFER) + 4 * i))
        .collect();

    args![0u32, 0u32, nodes_array, links_array].to_vec()
}

fn prepare_old_unreferenced_or_ignored_crimes_go(e: &mut Engine, stage: u32) -> Vec<u32> {
    alarm_engine(e);
    calendar(e, 0, 10, 0);
    e.register_double(SETTING_INT, |_, a| a[0].into_ret());
    e.set_global(CRIME_AGE_SETTING, 5u32);
    e.register_double(SLOT_22C, |e, a| (e.mem.u32(a[0] + 4) as u8).into_ret());
    let this = crime(e);
    e.set(this, Crime::iCrimeStamp, 4);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x009e_b8a0, &args![this]);
    e.set(this, Crime::iCrimeStamp, 6);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x009e_b8a0, &args![this]);
    e.set(this, Crime::iRefCount, 1);
    if stage == 2 {
        return args![this].to_vec();
    }

    e.call(0x009e_b8a0, &args![this]);
    let ignoring = alarm_object(e);
    e.mem.set_u32(ignoring + 4, 1);
    let watching = alarm_object(e);
    know(e, this, &[ignoring, watching]);
    if stage == 3 {
        return args![this].to_vec();
    }

    e.call(0x009e_b8a0, &args![this]);

    e.mem.set_u32(watching + 4, 1);
    args![this].to_vec()
}

fn prepare_power_attack_hit_time(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let actor = object(e, 0x7100_0000, ACTOR_MOVER + 4);
    let process = object(e, 0x7200_0000, 0x40);
    e.mem.set_u32(actor + 0x68, process);
    power_attack_doubles(e);
    if stage == 0 {
        return args![actor, 0x5du32].to_vec();
    }

    e.call(0x0097_feb0, &args![actor, 0x5du32]);
    stub(e, ANIM_MAP_GET_AT, 0);
    if stage == 1 {
        return args![actor, 0x5du32].to_vec();
    }

    e.call(0x0097_feb0, &args![actor, 0x5du32]);
    stub(e, IS_POWER_ATTACK_ACTION, 0);
    args![actor, 0x5du32].to_vec()
}

fn prepare_new_save_and_load(e: &mut Engine) -> Vec<u32> {
    lists(e);
    let this = package(e, &[0x10, 0x20]);
    e.mem.set_u32(field(this, TELEPORT_DOOR), 0x30);
    flee_quiet(e, &[0x0067_97c0, 0x0086_5e50, 0x0086_5df0, 0x0086_5ff0]);
    e.register_double(0x0086_5f20, |_, _| word(0x99));
    args![this, 0x0b00_0000u32].to_vec()
}

fn prepare_old_save_size_save_and_load(e: &mut Engine, stage: u32) -> Vec<u32> {
    lists(e);
    let _ = manager(e, 1, 0x71);
    let this = package(e, &[0x0c00_0000, 0x0c10_0000]);
    e.register_double(0x0067_8fd0, |_, _| word(0x10));
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x009f_19f0, &args![this]);

    flee_quiet(e, &[0x0067_9120, SAVE_DATA_OLD]);
    e.register_double(FLEE_FORM_ID, |_, a| (a[0] >> 16).into_ret());
    let ids = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let list = ids.clone();
    e.register_double(FLEE_SAVE_NUMERIC_ID, move |e, a| {
        list.borrow_mut().push(e.mem.u32(a[1]));
        Ret::default()
    });
    e.mem.set_u32(field(this, REF_FLEE_TO), 0x0d00_0000);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x009f_1b70, &args![this]);

    lists(e);
    manager(e, 0, 0x71);
    flee_quiet(e, &[0x0067_9340]);
    let this = package(e, &[]);
    e.register_double(LOAD_DATA_OLD, |e, a| {
        if a[2] == 2 {
            e.mem.set_u16(a[1], 2);
        }
        Ret::default()
    });
    let next = std::rc::Rc::new(std::cell::Cell::new(0x100u32));
    let counter = next.clone();
    e.register_double(LOAD_NUMERIC_ID, move |e, a| {
        e.mem.set_u32(a[1], counter.get());
        counter.set(counter.get() + 1);
        Ret::default()
    });
    args![this].to_vec()
}

fn prepare_closest_avoided_reference(e: &mut Engine, stage: u32) -> Vec<u32> {
    lists(e);
    e.map(0x0101_6000, 0x1000);
    e.mem.set_f32(0x0101_6970, f32::MAX);
    let near = flee_object(e, 0x0a00_0000, &[(0x22c, word(0))]);
    let far = flee_object(e, 0x0a20_0000, &[(0x22c, word(0))]);
    let dead = flee_object(e, 0x0a40_0000, &[(0x22c, word(1))]);
    let this = package(e, &[far, dead, near]);
    e.mem.set_u8(field(this, EVALUATE_POINT), 1);
    e.register_double(REF_PERSISTS, |_, _| word(1));
    e.register_double(DISTANCE_TO, move |_, a| {
        flee_st0(if a[0] == near { 5.0 } else { 50.0 })
    });
    e.register_double(SECOND_REFERENCE_CHECK, |_, _| word(0));

    e.register_double(PACKAGE_TARGET, |_, _| word(0));
    if stage == 0 {
        return args![this, 0x99u32].to_vec();
    }

    e.call(0x009f_1210, &args![this, 0x99u32]);

    e.mem.set_u8(field(this, EVALUATE_POINT), 0);
    args![this, 0x99u32].to_vec()
}

fn prepare_scan_world_enumerates_and_adds_food_and_wander(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (actor, package) = scan_doubles(e);
    answer(e, MOBILE_OBJECT_GET_CURRENT_PACKAGE, package);
    e.register_double(PACKAGE_GET_LOCATION_COORD, |e, a| {
        e.mem.set_f32(a[1], 7.0);
        a[1].into_ret()
    });
    answer(e, PACKAGE_LOCATION_RADIUS, 300);
    best_food(e, 0);

    let this = data(e);
    let buffer = e.mem.alloc(0x40);
    e.mem.set_u32(this + POTENTIAL_TARGETS + 4, buffer);
    e.register_double(CHOICE_ARRAY_GROW, |e, a| {
        let size = e.mem.u32(a[0] + 8);
        e.mem.set_u32(a[0] + 8, size + 1);
        size.into_ret()
    });

    let seen = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let record = std::rc::Rc::clone(&seen);
    e.register_double(ENUM_REFERENCES_CLOSE_TO_POINT, move |e, a| {
        record.borrow_mut().push([
            e.mem.f32(a[2]).to_bits(),
            e.mem.u32(a[7]),
            e.mem.u32(a[7] + 4),
        ]);
        Ret::default()
    });
    e.mem.set_u8(this + BED, 1);
    if stage == 0 {
        return args![this, actor].to_vec();
    }

    log_calls(e);
    e.call(0x009f_54d0, &args![this, actor]);

    let enumerate = calls_to(e, ENUM_REFERENCES_CLOSE_TO_POINT);

    let _ = &enumerate[0];

    e.mem.set_u16(package + 0x24, 0x20);
    let food = e.mem.alloc(0xc);
    e.mem.set_u32(food + 8, 2);
    best_food(e, food);
    word_of(e, WORD_AT_8, 8);
    args![this, actor].to_vec()
}

fn prepare_scan_world_copies_the_centre_from_a_live_point(e: &mut Engine) -> Vec<u32> {
    e.mem.enable_freed_check(true);
    let (actor, package) = scan_doubles(e);
    answer(e, MOBILE_OBJECT_GET_CURRENT_PACKAGE, package);
    e.register_double(PACKAGE_GET_LOCATION_COORD, |e, a| {
        e.mem.set_f32(a[1], 7.0);
        e.mem.set_f32(a[1] + 4, -3.0);
        e.mem.set_f32(a[1] + 8, 0.5);
        a[1].into_ret()
    });
    answer(e, PACKAGE_LOCATION_RADIUS, 300);
    best_food(e, 0);
    let this = data(e);
    let buffer = e.mem.alloc(0x40);
    e.mem.set_u32(this + POTENTIAL_TARGETS + 4, buffer);
    e.register_double(CHOICE_ARRAY_GROW, |e, a| {
        let size = e.mem.u32(a[0] + 8);
        e.mem.set_u32(a[0] + 8, size + 1);
        size.into_ret()
    });

    let centres = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let seen = std::rc::Rc::clone(&centres);
    e.register_double(ENUM_REFERENCES_CLOSE_TO_POINT, move |e, a| {
        seen.borrow_mut()
            .push([e.mem.f32(a[2]), e.mem.f32(a[2] + 4), e.mem.f32(a[2] + 8)]);
        Ret::default()
    });
    args![this, actor].to_vec()
}

fn prepare_nearest_other_member_within_a_radius(e: &mut Engine) -> Vec<u32> {
    search_engine(e);
    add_process_fakes(e);
    let (who, near, preferred, farther) = (actor(e, 1), actor(e, 2), actor(e, 3), actor(e, 4));
    for (a, x) in [(who, 0.0f32), (near, 3.0), (preferred, 4.0), (farther, 4.5)] {
        place_actor(e, a, 0, x, 0);
    }
    let group = group_with(e, &[], &[who, near, preferred, farther]);

    e.set_global(TWO_AND_QUARTER_DOUBLE, 2.25f64);
    args![group, who, 0u32, 5.0f32].to_vec()
}

fn prepare_pruning_and_shut_down(e: &mut Engine, stage: u32) -> Vec<u32> {
    lists(e);
    e.map(0x011c_d000, 0x1000);
    e.mem.set_f32(0x011c_d348 + 4, 30.0);
    e.register_double(0x0040_3e20, |_, a| (a[0] + 4).into_ret());
    e.map(0x011d_e000, 0x1000);
    flee_object(e, 0x0a00_0000, &[(0x100, word(1)), (0x22c, word(0))]);
    // 00953c50 reads the player's combat byte +0xdf0 and copies +0xdf1 out.
    let player = e.mem.alloc(PLAYER_IN_COMBAT + 2);
    e.mem.set_u32(player, 0x0a00_0000);
    e.mem.set_u8(player + PLAYER_IN_COMBAT + 1, 1);
    e.set_global(FLEE_PLAYER, player);
    let stranger = flee_object(e, 0x0a20_0000, &[(0x100, word(1)), (0x22c, word(0))]);
    let thing = flee_object(e, 0x0a40_0000, &[(0x100, word(0)), (0x22c, word(0))]);
    let this = package(e, &[stranger, thing, player]);
    e.mem.set_u8(field(this, COMBAT_MODE), 1);
    e.register_double(FIRST_REFERENCE_CHECK, |_, _| word(0));
    e.register_double(0x0049_3bb0, |_, _| word(0));
    e.register_double(0x0043_5dd0, |_, _| flee_st0(100.0));
    let combat = flee_object(e, 0x0a60_0000, &[(0x20, flee_st0(80.0))]);
    if stage == 0 {
        return args![this, combat].to_vec();
    }

    e.call(0x009f_1830, &args![this, combat]);
    let _ = e.call_log.take().unwrap();

    e.call(0x009f_1990, &args![this]);
    e.register_double(0x0043_5dd0, |_, _| flee_st0(200.0));

    e.register_double(0x0a50_022c, |_, _| word(1));
    args![this, combat].to_vec()
}

fn prepare_invalid_targets_are_dropped_and_a_lone_one_is_commented_on(e: &mut Engine) -> Vec<u32> {
    array_search_engine(e);
    e.set_global(0x011c_e744u32, 10.0f32);
    e.set_global(0x011f_1708u32, 0x4444u32);
    e.set_global(ONE_MILLION_FLOAT, 1.0e6f32);
    let (stale, fresh, speaker) = (actor(e, 1), actor(e, 2), actor(e, 3));
    place_actor(e, speaker, 0, 5.0, 0);
    let group = group_with(e, &[stale, fresh], &[speaker]);

    e.set(
        target_entry(e, group, 0),
        CombatTarget::fLastNoticedTimeStamp,
        0.0f32,
    );
    e.set(
        target_entry(e, group, 1),
        CombatTarget::fLastNoticedTimeStamp,
        NOW,
    );
    e.call(0x0098_d030, &args![group]);

    let lone = group_with(e, &[stale], &[speaker]);
    e.set(
        target_entry(e, lone, 0),
        CombatTarget::fLastNoticedTimeStamp,
        0.0f32,
    );
    e.set(
        target_entry(e, lone, 0),
        CombatTarget::fLastDetectedTimeStamp,
        -f32::MAX,
    );
    args![lone].to_vec()
}

fn prepare_load_fix_up_resolves_or_drops(e: &mut Engine) -> Vec<u32> {
    lists(e);
    let this = package(e, &[0x10, 0x20, 0x30]);
    e.mem.set_u32(field(this, REF_FLEE_TO), 0x40);
    flee_quiet(e, &[0x0067_96c0]);
    e.register_double(FORM_FOR_ID, |_, a| (a[0] + 1).into_ret());
    e.register_double(FLEE_RT_DYNAMIC_CAST, |_, a| {
        let value = if a[0] == 0x21 { 0 } else { a[0] + 0x1000 };
        value.into_ret()
    });
    e.register_double(LIST_SET_ITEM, |e, a| {
        let value = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], value);
        Ret::default()
    });
    args![this].to_vec()
}

fn prepare_find_los_location_branches(e: &mut Engine, stage: u32) -> Vec<u32> {
    n025_engine(e);
    let f = n025_fixture(e, true);
    let out: Ptr<CombatLocation> = e.new_object();
    let member = n025_object(e, 0x200);
    e.set(out, CombatLocation::pRef, member);
    slot(e, 0x100, 1);
    let near = n025_object(e, 0x200);
    n025_members(e, f.group, &[f.attacker, near]);
    let sights = [n025_sight(e, member, true), n025_sight(e, near, true)];
    n025_owner(e, f.attacker, 1.0, 0);
    n025_owner(e, near, 1.0, 0);
    // 00986a80 asks 00986670 for the reference's member entry (dis 00986a80..00986a9f), which
    // finds the member whose actor's form id (+0xc) is the reference's: first the group lists the
    // reference, then it no longer does.
    for (actor, id) in [(f.attacker, 0x100), (near, 0x101), (member, 0x102)] {
        e.mem.set_u32(actor + 0xc, id);
    }
    n025_members(e, f.group, &[f.attacker, near, member]);

    let _ = n025_logged(e, |e| {
        e.call(0x0099_f480, &args![f.state, out, 0u32]);
    });

    n025_members(e, f.group, &[f.attacker, near]);
    n025_stub_st0(e, 0x0052_7a40, 10.0);
    put_setting(e, 0x011c_f144, 0.0);
    if stage == 0 {
        return args![f.state, out, 0u32].to_vec();
    }

    e.call(0x0099_f480, &args![f.state, out, 0u32]);

    for sight in sights {
        e.mem.set_u8(sight + 0x1c, 0);
    }
    args![f.state, out, 0u32].to_vec()
}

fn prepare_location_from_the_package_location(e: &mut Engine, stage: u32) -> Vec<u32> {
    constants(e);
    e.register_double(PACKAGE_LOCATION_GET_LOC_TYPE, |e, a| {
        u32::from(e.mem.u8(a[0])).into_ret()
    });
    answer(e, PACKAGE_LOCATION_GET_LOC_REFERENCE, 0x1000);
    answer(e, REFERENCE_VALUE, 0x2000);
    let holder = sandbox_object(e, &[(0x514, 0x0600_0514)]);
    answer(e, 0x0600_0514, 0x3000);
    let actor = e.mem.alloc(0x70);
    e.mem.set_u32(actor + 0x68, holder);
    word_of(e, OBJECT_AT_0X68, 0x68);
    answer(e, EXTRA_DATA_LIST, 0x4000);
    answer(e, EXTRA_DATA_0X51, 0);
    let this = data(e);
    let location = e.mem.alloc(4);
    let (kind, _expected) = [
        (0u8, 0x1000u32),
        (4, 0x3000),
        (5, 0x3000),
        (6, 0x2000),
        (2, 0),
        (7, 0),
    ][0];

    e.mem.set_u8(location, kind);
    if stage == 0 {
        return args![this, actor, location].to_vec();
    }

    e.call(0x009f_3af0, &args![this, actor, location]);

    let (kind, _expected) = [
        (0u8, 0x1000u32),
        (4, 0x3000),
        (5, 0x3000),
        (6, 0x2000),
        (2, 0),
        (7, 0),
    ][1];

    e.mem.set_u8(location, kind);
    if stage == 1 {
        return args![this, actor, location].to_vec();
    }

    e.call(0x009f_3af0, &args![this, actor, location]);

    let (kind, _expected) = [
        (0u8, 0x1000u32),
        (4, 0x3000),
        (5, 0x3000),
        (6, 0x2000),
        (2, 0),
        (7, 0),
    ][2];

    e.mem.set_u8(location, kind);
    if stage == 2 {
        return args![this, actor, location].to_vec();
    }

    e.call(0x009f_3af0, &args![this, actor, location]);

    let (kind, _expected) = [
        (0u8, 0x1000u32),
        (4, 0x3000),
        (5, 0x3000),
        (6, 0x2000),
        (2, 0),
        (7, 0),
    ][3];

    e.mem.set_u8(location, kind);
    if stage == 3 {
        return args![this, actor, location].to_vec();
    }

    e.call(0x009f_3af0, &args![this, actor, location]);

    let (kind, _expected) = [
        (0u8, 0x1000u32),
        (4, 0x3000),
        (5, 0x3000),
        (6, 0x2000),
        (2, 0),
        (7, 0),
    ][4];

    e.mem.set_u8(location, kind);
    if stage == 4 {
        return args![this, actor, location].to_vec();
    }

    e.call(0x009f_3af0, &args![this, actor, location]);

    let (kind, _expected) = [
        (0u8, 0x1000u32),
        (4, 0x3000),
        (5, 0x3000),
        (6, 0x2000),
        (2, 0),
        (7, 0),
    ][5];

    e.mem.set_u8(location, kind);
    if stage == 5 {
        return args![this, actor, location].to_vec();
    }

    e.call(0x009f_3af0, &args![this, actor, location]);

    e.mem.set_u32(this + LOCATION, 0x77);
    e.mem.set_u32(actor + 0x68, 0);
    e.mem.set_u8(location, 4);
    if stage == 6 {
        return args![this, actor, location].to_vec();
    }

    e.call(0x009f_3af0, &args![this, actor, location]);

    answer(e, EXTRA_DATA_0X51, 0x51);
    answer(e, EXTRA_DATA_0X6F, 0x6f);
    answer(e, TIMER_NOW, 10_000);
    answer_float(e, FLOAT_AT_0, 1.5);
    e.mem.set_u8(location, 6);
    if stage == 7 {
        return args![this, actor, location].to_vec();
    }

    e.call(0x009f_3af0, &args![this, actor, location]);

    answer(e, EXTRA_DATA_0X6F, 0);
    args![this, actor, location].to_vec()
}

fn prepare_crime_save_and_load_game(e: &mut Engine, stage: u32) -> Vec<u32> {
    alarm_engine(e);
    for addr in [
        BUFFER_WRITE,
        BUFFER_SAVE_FORM,
        BUFFER_SAVE_SIZE,
        BUFFER_READ,
        BUFFER_LOAD_FORM,
        LIST_DELETE,
    ] {
        e.register_double(addr, |_, _| Ret::default());
    }
    e.register_double(BUFFER_START_SIZE, |_, _| 0x55u32.into_ret());
    let this = crime(e);
    e.set(this, Crime::pcrimetarget, 0x7000);
    know(e, this, &[0x6600, 0, 0x6700]);
    let factions = list_of(e, &[0x8800]);
    e.set(this, Crime::pListofEnemyFactions, factions);
    if stage == 0 {
        return args![this, 0x9000u32].to_vec();
    }

    e.call(0x009e_bfe0, &args![this, 0x9000u32]);

    e.register_double(BUFFER_LOAD_SIZE, |_, _| 2u32.into_ret());
    e.register_double(BUFFER_LOAD_FORM_ID, |_, _| 0x31u32.into_ret());
    e.register_double(FORM_OF_ID, |_, a| (a[0] + 0x100).into_ret());
    e.register_double(ALARM_RT_DYNAMIC_CAST, |_, a| {
        if a[3] == TES_FACTION_TYPE { 0u32 } else { a[0] }.into_ret()
    });
    e.register_double(ALARM_OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    let fresh = crime(e);
    args![fresh, 0x9100u32].to_vec()
}

fn prepare_sandbox_load_loads_every_field_and_choice(e: &mut Engine) -> Vec<u32> {
    choice_array(e);
    load_answer(e, TIMER_NOW, 1000);
    e.register_double(LOAD_FORM_ID, load_nothing);
    load_answer(e, LOAD_VARIABLE_SIZED_VALUE, 2);
    let items = e.mem.alloc(0x20);
    let allocate = 0x0640_0000;
    e.register_double(allocate, move |_, _| items.into_ret());
    let this = e.mem.alloc(0x64);
    let vtable = e.mem.alloc(8);
    e.mem.set_u32(vtable + 4, allocate);
    e.mem.set_u32(this + POTENTIAL_TARGETS, vtable);

    e.register_double(LOAD_DATA, move |e, a| {
        let in_data = (this..this + 0x64).contains(&a[1]);
        let in_items = (items..items + 0x20).contains(&a[1]);
        if !in_data && !in_items {
            e.mem.set_u32(a[1], 250);
        }
        Ret::default()
    });
    args![this, 0x55u32].to_vec()
}

fn prepare_the_load_fix_up_resolves_and_drops_ids(e: &mut Engine, stage: u32) -> Vec<u32> {
    alarm_engine(e);
    e.register_double(FORM_OF_ID, |_, a| (a[0] + 0x100).into_ret());

    e.register_double(ALARM_RT_DYNAMIC_CAST, |_, a| {
        if a[3] == ALARM_ACTOR_TYPE && a[0] >= 0x150 {
            0u32
        } else {
            a[0]
        }
        .into_ret()
    });
    e.register_double(SET_TARGETED, |_, _| Ret::default());
    let this = crime(e);
    e.set(this, Crime::pcrimetarget, 0x10);
    e.set(this, Crime::pcriminal, 0x60);
    e.set(this, Crime::pOwnership, 0x20);
    know(e, this, &[0x11, 0x70, 0x12]);
    let head = this.addr() + 0x1c;
    let _ = e.mem.u32(head + 4);
    if stage == 0 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x009e_c400, &args![this, 0u32]);

    e.register_double(LIST_REMOVE_HEAD, |e, a| {
        let next = e.mem.u32(a[0] + 4);
        let moved = e.mem.u64(next);
        e.mem.set_u64(a[0], moved);
        Ret::default()
    });
    know(e, this, &[0, 0x11]);
    args![this, 0u32].to_vec()
}

fn prepare_power_attack_movement_scales_the_vector(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let actor = object(e, 0x7100_0000, ACTOR_MOVER + 4);
    let process = object(e, 0x7200_0000, 0x40);
    e.mem.set_u32(actor + 0x68, process);
    power_attack_doubles(e);
    let out = e.mem.alloc(12);
    let _ = logged(e, |e| {
        e.call(0x0097_fd80, &args![actor, 0x5cu32, out]);
    });

    stub(e, IS_POWER_ATTACK_ACTION, 0);
    e.set_global(DEFAULT_ACTIVITY_POINT + 4, 9.0f32);
    if stage == 0 {
        return args![actor, 0x5cu32, out].to_vec();
    }

    e.call(0x0097_fd80, &args![actor, 0x5cu32, out]);
    args![0u32, 0x5cu32, out].to_vec()
}

fn prepare_best_search_location_for_an_actor(e: &mut Engine) -> Vec<u32> {
    search_engine(e);
    let space = e.mem.alloc(8);
    e.set_global(0x0108_d5a0u32, 1000.0f32);
    e.set_global(0x0108_d598u32, 1.0f64);
    e.set_global(0x0102_0758u32, 10.0f64);
    e.set_global(FIVE_DOUBLE, 5.0f64);
    e.register_double(POINTS_EQUAL, |e, a| {
        (0..3)
            .all(|i| e.mem.f32(a[0] + 4 * i) == e.mem.f32(a[1] + 4 * i))
            .into_ret()
    });
    let who = actor(e, 1);
    place_actor(e, who, 0, 0.0, space);
    let group = e.new_object::<CombatGroup>();

    let scores = [8.0f32, 9.0, 12.0, 12.0, 6.0];
    let list: Vec<([f32; 3], u32, f32, u32)> = scores
        .iter()
        .enumerate()
        .map(|(i, s)| ([i as f32, 0.0, 0.0], space, *s, 0))
        .collect();
    put_locations(e, group, &list);
    let reference = e.mem.alloc(0x10);
    e.mem.set_f32(reference, 1.0);
    e.mem.set_u32(reference + 0x0c, space);
    let _entries: Vec<u32> = (0..5)
        .map(|i| e.mem.u32(group.addr() + 0x114) + 0x1c * i)
        .collect();

    let _ = e
        .call(
            0x0098_bc00,
            &args![group, who, 10, Ptr::<()>::new(reference)],
        )
        .ptr::<()>();
    args![group, who, 10u32, 0u32].to_vec()
}

fn prepare_save_game_writes_every_field_and_choice(e: &mut Engine) -> Vec<u32> {
    e.register_double(SAVE_DATA, nothing);
    e.register_double(SAVE_FORM_ID, nothing);
    e.register_double(SAVE_VARIABLE_SIZED_VALUE, nothing);
    answer(e, TIMER_NOW, 100);
    word_of(e, WORD_AT_8, 8);
    e.register_double(ELEMENT_TARGET, |e, a| {
        (e.mem.u32(a[0] + 4) + (a[1] << 4)).into_ret()
    });
    let this = data(e);
    e.mem.set_u32(this + PREV_TARGET_CHANGED_TIME_STAMP, 40);
    e.mem.set_u32(this + LOCATION, 0x11);
    e.mem.set_u32(this + CURRENT_TARGET_OBJECT, 0x22);
    e.mem.set_u32(this + PREV_TARGET_OBJECT, 0x33);
    let buffer = e.mem.alloc(0x20);
    e.mem.set_u32(this + POTENTIAL_TARGETS + 4, buffer);
    e.mem.set_u32(this + POTENTIAL_TARGETS + 8, 2);
    args![this, 0x77u32].to_vec()
}

fn prepare_save_game_time_since_the_previous_target(e: &mut Engine) -> Vec<u32> {
    e.register_double(SAVE_FORM_ID, nothing);
    e.register_double(SAVE_VARIABLE_SIZED_VALUE, nothing);
    answer(e, TIMER_NOW, 100);
    word_of(e, WORD_AT_8, 8);
    let this = data(e);
    e.mem.set_u32(this + PREV_TARGET_CHANGED_TIME_STAMP, 40);
    let seen = std::rc::Rc::new(std::cell::Cell::new(0u32));
    let record = seen.clone();
    e.register_double(SAVE_DATA, move |e, a| {
        if a[2] == 4 && (a[1] < this || a[1] >= this + 0x64) {
            record.set(e.mem.u32(a[1]));
        }
        Ret::default()
    });
    args![this, 0x77u32].to_vec()
}

fn prepare_strategy_is_chosen_and_run(e: &mut Engine) -> Vec<u32> {
    strategy_engine(e);
    let strategy = e.mem.alloc(0x10);
    e.mem.set_u32(strategy, 0x7220_0000);
    e.mem.set_u32(strategy + 4, 3);
    e.mem.set_u8(strategy + 8, 1);
    e.register_double(CHOOSE_STRATEGY, move |_, _| strategy.into_ret());
    let (a, b) = (actor(e, 1), actor(e, 2));
    let group = group_with(e, &[], &[a, b]);

    e.mem.set_u8(group.addr() + 0x30, 1);
    e.mem.set_u8(group.addr() + 0x38, 1);

    e.call(0x0098_d1a0, &args![group]);

    let _ = group_calls(e, TIMER_START);

    e.mem.set_u8(strategy + 8, 0);
    e.mem.set_u8(group.addr() + 0x30, 0);
    args![group].to_vec()
}

fn prepare_centres_of_clusters_are_recomputed_from_their_members(e: &mut Engine) -> Vec<u32> {
    cluster_engine(e, 5.0);
    let space = e.mem.alloc(8);
    let group = cluster_group(e, &[2.0, 4.0, 9.0], space);
    let (one, two) = (e.mem.alloc(0x14), e.mem.alloc(0x14));

    for cluster in [one, two] {
        e.mem.set_f32(cluster, 77.0);
        e.mem.set_u32(cluster + 0x10, 5);
    }
    e.mem.set_u32(group.addr() + 0x140, 2);
    e.mem.set_u32(e.mem.u32(group.addr() + 0x13c), one);
    e.mem.set_u32(e.mem.u32(group.addr() + 0x13c) + 4, two);
    for (i, cluster) in [(0u32, one), (1, one), (2, two)] {
        e.set(
            member_entry(e, group, i),
            CombatMember::pCluster,
            Ptr::new(cluster),
        );
    }
    e.call(0x0098_dc40, &args![group]);

    let empty = e.mem.alloc(0x14);
    e.mem.set_u32(group.addr() + 0x140, 3);
    e.mem.set_u32(e.mem.u32(group.addr() + 0x13c) + 8, empty);
    args![group].to_vec()
}

fn prepare_detection_mob_message_with_no_mob_only_draws_the_delay(e: &mut Engine) -> Vec<u32> {
    tasks_engine(e);
    e.set_global(DELAY_CAP, 4.0f32);
    e.register_double(0x0084_d030, |_, _| 2.0f32.into_ret());
    e.register_double(0x0040_ebd0, |_, a| {
        f32::from_bits(a[0]).min(f32::from_bits(a[1])).into_ret()
    });
    e.register_double(0x0047_6b70, |_, a| (f32::from_bits(a[1]) / 2.0).into_ret());
    let this: Ptr<DetectionTaskData> = e.new_object();
    args![this, 0u32].to_vec()
}

fn prepare_parallel_process_handles_only_the_tasklets_the_first_pass_skipped(
    e: &mut Engine,
) -> Vec<u32> {
    tasks_engine(e);
    let s = schedule(
        e,
        &[
            (SETTING_THREADED, 0),
            (SETTING_NO_DETECTION, 1),
            (SETTING_NO_MOVEMENT, 0),
        ],
        &[(SETTING_SPLIT_UPDATE, 1)],
        2,
    );
    log_calls(e);
    args![s.manager].to_vec()
}

fn prepare_parallel_process_with_threads_queues_both_and_releases_worker_two(
    e: &mut Engine,
) -> Vec<u32> {
    tasks_engine(e);
    let s = schedule(
        e,
        &[
            (SETTING_THREADED, 1),
            (SETTING_NO_DETECTION, 1),
            (SETTING_NO_MOVEMENT, 1),
        ],
        &[(SETTING_SPLIT_UPDATE, 1)],
        1,
    );
    let worker = e.mem.alloc(0x78);
    e.mem.set_u32(THREAD_MANAGER + 8, worker);
    quiet(e, &[0x0044_2550]);
    e.mem.set_i32(TASK_RING + 0x40, 0);
    e.mem.set_i32(TASK_RING + 0x44, 0);
    log_calls(e);
    args![s.manager].to_vec()
}

fn prepare_parallel_process_needs_the_setting_a_tasklet_and_actors(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    tasks_engine(e);
    let s = schedule(
        e,
        &[
            (SETTING_THREADED, 0),
            (SETTING_NO_DETECTION, 1),
            (SETTING_NO_MOVEMENT, 1),
        ],
        &[(SETTING_SPLIT_UPDATE, 0)],
        2,
    );
    if stage == 0 {
        return args![s.manager].to_vec();
    }

    e.call(0x008c_a070, &args![s.manager]);

    tasks_engine(e);
    let s = schedule(e, &BYTE_SETTINGS_ON, &[(SETTING_SPLIT_UPDATE, 1)], 2);
    if stage == 1 {
        return args![s.manager].to_vec();
    }

    e.call(0x008c_a070, &args![s.manager]);

    tasks_engine(e);
    let s = schedule(
        e,
        &[
            (SETTING_THREADED, 0),
            (SETTING_NO_DETECTION, 1),
            (SETTING_NO_MOVEMENT, 1),
        ],
        &[(SETTING_SPLIT_UPDATE, 1)],
        0,
    );
    if stage == 2 {
        return args![s.manager].to_vec();
    }

    e.call(0x008c_a070, &args![s.manager]);

    tasks_engine(e);
    let s = schedule(
        e,
        &[
            (SETTING_THREADED, 0),
            (SETTING_NO_DETECTION, 1),
            (SETTING_NO_MOVEMENT, 1),
        ],
        &[(SETTING_SPLIT_UPDATE, 1)],
        2,
    );
    e.mem.set_u8(0x011f_1220, 0);
    args![s.manager].to_vec()
}

fn prepare_package_mob_message_without_a_follower_owner_does_no_cleanup(
    e: &mut Engine,
) -> Vec<u32> {
    let scene = Package::new();
    // A follower without a process: 008bc860 answers false at once.
    let follower = e.mem.alloc(0x70);
    let (_, first, _, _) = run_package(e, &scene, &[follower]);
    e.register_double(0x005d_43c0, |_, _| ok(0));
    let this: Ptr<PackageUpdateTaskData> = e.new_object();
    let mob = package_mob(e);
    e.mem.set_u8(mob.addr() + 0xbc, 1);
    let process = e.mem.u32(first.addr() + 0x68);
    e.mem.set_u32(mob.addr() + 0x68, process);
    log_calls(e);
    args![this, mob].to_vec()
}

fn prepare_nearest_search_door_of_an_actor(e: &mut Engine) -> Vec<u32> {
    search_engine(e);
    fuller_actor_vtable(e);
    e.set_global(0x011c_fc98u32, 5u32);
    let who = actor(e, 1);
    place_actor(e, who, 0, 0.0, 0);

    let mut references = vec![];
    for (i, x) in [50.0f32, 10.0, 20.0, 30.0, 40.0, 5.0, 60.0]
        .iter()
        .enumerate()
    {
        let door = actor(e, 100 + i as u32);
        place_actor(e, door, 0, *x, 0);
        references.push(door.addr());
    }
    let group = e.new_object::<CombatGroup>();

    put_doors(
        e,
        group,
        &[
            (references[0], 1, 0, 0, 0),
            (references[1], 1, 0, 0, 0),
            (references[2], 0, 0, 0, 0),
            (references[3], 1, 0, 0, 1),
            (references[4], 1, 0, 1, 0),
            (references[5], 1, 9, 0, 0),
            (references[6], 1, 0, 0, 0),
        ],
    );
    let no_teleport = references[6];
    e.register_double(DOOR_TELEPORT_REFERENCE, move |_, a| {
        (if a[0] == no_teleport { 0 } else { a[0] + 1 }).into_ret()
    });

    e.register_double(TELEPORT_WORLD_LOCATION, |e, a| {
        e.mem.set_u32(a[1], a[0]);
        a[1].into_ret()
    });
    // 009a96f0 asks whether the reference persists (005653d0), then whether the location is
    // loaded (00527a00).
    let blocked = references[1] + 1;
    e.register_double(REFERENCE_PERSISTS, |_, _| false.into_ret());
    e.register_double(LOCATION_LOADED, move |e, a| {
        (e.mem.u32(a[0]) != blocked).into_ret()
    });
    let _ = e
        .call(0x0098_c3d0, &args![group, who, 100.0f32, 0])
        .ptr::<()>();
    args![group, who, 8.0f32, 0u32].to_vec()
}

fn prepare_avoid_spheres(e: &mut Engine) -> Vec<u32> {
    lists(e);
    e.map(0x0101_6000, 0x1000);
    e.mem.set_f32(0x0101_6410, 100.0);
    e.map(0x0102_3000, 0x1000);
    e.mem.set_f32(0x0102_31a0, 300.0);
    e.map(0x0103_2000, 0x1000);
    e.mem.set_f32(0x0103_2adc, 256.0);
    let live = flee_object(
        e,
        0x0a00_0000,
        &[(0x22c, word(0)), (0x1f4, word(0x0c00_0000))],
    );
    let gone = flee_object(e, 0x0a20_0000, &[(0x22c, word(1))]);
    let this = package(e, &[live, gone, live]);
    e.register_double(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(0x006e_3850, |_, a| a[0].into_ret());
    e.register_double(PACKAGE_TARGET, |_, _| word(0));
    e.register_double(0x0040_4010, |_, a| {
        flee_st0(f64::from(f32::from_bits(a[0]).max(f32::from_bits(a[1]))))
    });
    e.register_double(SECOND_REFERENCE_CHECK, |_, _| word(0));
    e.register_double(0x0044_ddc0, |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register_double(0x006e_3ad0, |e, a| {
        e.mem.set_u32(a[0] + 8, a[1]);
        Ret::default()
    });
    e.register_double(0x0069_15d0, |e, a| {
        for i in 0..9 {
            e.mem.set_u32(a[0] + 4 * i, a[1 + (i as usize % 3)]);
        }
        a[0].into_ret()
    });
    let slots = e.mem.alloc(0x100);
    e.register_double(0x006a_1400, move |_, a| word(slots + 0x24 * a[1]));
    args![this].to_vec()
}

fn prepare_the_destructor_cleans_up_only_with_its_owner(e: &mut Engine, stage: u32) -> Vec<u32> {
    alarm_engine(e);
    let this = crime(e);
    let first_faction = e.mem.alloc(0x40);
    let second_faction = e.mem.alloc(0x40);
    let factions = list_of(e, &[first_faction, second_faction]);
    e.set(this, Crime::pListofEnemyFactions, factions);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x009e_b660, &args![this]);

    e.set_global(CLEANUP_OWNER, 0x4400u32);
    e.register_double(CLEANUP_TEST, |_, _| false.into_ret());
    e.register_double(FACTION_RELEASE, |_, _| Ret::default());
    let kind_list = list_of(e, &[this.addr()]);
    e.mem.set_u32(PROCESS_LISTS + 0x44, kind_list);
    let other_crime = crime(e);
    let other_factions = list_of(e, &[first_faction]);
    e.set(other_crime, Crime::pListofEnemyFactions, other_factions);
    let other_crimes = list_of(e, &[other_crime.addr()]);
    e.mem.set_u32(PROCESS_LISTS + 0x50, other_crimes);
    e.register_double(CRIME_TARGET, |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register_double(EXTRA_DATA, |_, a| a[0].into_ret());
    e.register_double(CRIME_LIST, |e, a| e.mem.u32(a[0] + 0x10).into_ret());
    let target = alarm_object(e);
    let target_list = e.mem.alloc(8);
    e.mem.set_u32(target + 0x10, target_list);
    e.set(this, Crime::pcrimetarget, target);
    e.mem.set_u32(target + 4, 1);
    e.register_double(SLOT_100, |e, a| (e.mem.u32(a[0] + 4) as u8).into_ret());
    let known = e.mem.alloc(0x100);
    e.mem.set_u32(known, ALARM_VTABLE);
    know(e, this, &[known]);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x009e_b660, &args![this]);

    let _removed: Vec<u32> = alarm_calls(e, LIST_REMOVE).iter().map(|w| w[0]).collect();

    e.register_double(CLEANUP_TEST, |_, _| true.into_ret());
    args![this].to_vec()
}

fn prepare_queue_path_checks_queues_path_checks(e: &mut Engine) -> Vec<u32> {
    n025_engine(e);
    let _ = n025_fixture(e, true);

    let lonely = n025_fixture(e, false);
    args![lonely.state, 0u32].to_vec()
}

fn prepare_next_activity_takes_the_least_wait(e: &mut Engine, stage: u32) -> Vec<u32> {
    constants(e);

    e.register_double(ACTIVITY_TIMES, |e, a| {
        let (start, duration) =
            [(22.0f32, 8.0f32), (7.0, 1.0), (12.0, 1.0), (18.0, 1.0)][a[0] as usize];
        e.mem.set_f32(a[1], start);
        e.mem.set_f32(a[2], duration);
        Ret::default()
    });
    let this = data(e);
    e.mem.set_u32(this + ACTIVITY, 0xffff_ffff);
    sandbox_calendar(e, 5, 10.0);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x009f_3e80, &args![this]);

    sandbox_calendar(e, 5, 19.5);
    e.mem.set_u32(this + ACTIVITY, 0xffff_ffff);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x009f_3e80, &args![this]);

    sandbox_calendar(e, 5, 23.0);
    e.mem.set_u32(this + ACTIVITY, 0xffff_ffff);
    if stage == 2 {
        return args![this].to_vec();
    }

    e.call(0x009f_3e80, &args![this]);

    activity(e, this, 5, 22.0, 8.0);
    e.mem.set_u32(this + ACTIVITY, 3);
    args![this].to_vec()
}

fn prepare_constructor_with_and_without_a_reference_variant_0(e: &mut Engine) -> Vec<u32> {
    let (reference, cell, location) = [
        (0u32, 0u32, 0u32),
        (0x11, 0, 0),
        (0x11, 0x22, 0),
        (0x11, 0x22, 0x33),
    ][0];

    e.map(0x0101_2000, 0x1000);
    e.mem.set_f32(0x0101_2054, -1.0);
    e.map(0x011f_4000, 0x1000);
    e.mem.set_u32(FLEE_ZERO_POINT, 0x0abc);
    flee_quiet(
        e,
        &[
            0x0067_07c0,
            LIST_ITEM,
            0x0067_0fc0,
            0x0082_6b40,
            0x0082_6b90,
            SET_LOCATION_REFERENCE,
            0x0067_f410,
            0x0067_1d30,
            0x0067_0b30,
            0x0067_2fc0,
            0x007b_3fa0,
            0x0068_00b0,
            SET_TARGET_REFERENCE,
            0x0067_4d70,
        ],
    );
    e.register_double(FLEE_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(0x0067_f030, |_, a| a[0].into_ret());
    e.register_double(0x0067_ff70, |_, a| a[0].into_ret());
    e.register_double(PACKAGE_TARGET, |_, _| word(0x0c00_0000));
    let this: Ptr = Ptr::new(e.mem.alloc(0xb0));
    args![this, reference, cell, location].to_vec()
}

fn prepare_constructor_with_and_without_a_reference_variant_1(e: &mut Engine) -> Vec<u32> {
    let (reference, cell, location) = [
        (0u32, 0u32, 0u32),
        (0x11, 0, 0),
        (0x11, 0x22, 0),
        (0x11, 0x22, 0x33),
    ][1];

    e.map(0x0101_2000, 0x1000);
    e.mem.set_f32(0x0101_2054, -1.0);
    e.map(0x011f_4000, 0x1000);
    e.mem.set_u32(FLEE_ZERO_POINT, 0x0abc);
    flee_quiet(
        e,
        &[
            0x0067_07c0,
            LIST_ITEM,
            0x0067_0fc0,
            0x0082_6b40,
            0x0082_6b90,
            SET_LOCATION_REFERENCE,
            0x0067_f410,
            0x0067_1d30,
            0x0067_0b30,
            0x0067_2fc0,
            0x007b_3fa0,
            0x0068_00b0,
            SET_TARGET_REFERENCE,
            0x0067_4d70,
        ],
    );
    e.register_double(FLEE_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(0x0067_f030, |_, a| a[0].into_ret());
    e.register_double(0x0067_ff70, |_, a| a[0].into_ret());
    e.register_double(PACKAGE_TARGET, |_, _| word(0x0c00_0000));
    let this: Ptr = Ptr::new(e.mem.alloc(0xb0));
    args![this, reference, cell, location].to_vec()
}

fn prepare_constructor_with_and_without_a_reference_variant_2(e: &mut Engine) -> Vec<u32> {
    let (reference, cell, location) = [
        (0u32, 0u32, 0u32),
        (0x11, 0, 0),
        (0x11, 0x22, 0),
        (0x11, 0x22, 0x33),
    ][2];

    e.map(0x0101_2000, 0x1000);
    e.mem.set_f32(0x0101_2054, -1.0);
    e.map(0x011f_4000, 0x1000);
    e.mem.set_u32(FLEE_ZERO_POINT, 0x0abc);
    flee_quiet(
        e,
        &[
            0x0067_07c0,
            LIST_ITEM,
            0x0067_0fc0,
            0x0082_6b40,
            0x0082_6b90,
            SET_LOCATION_REFERENCE,
            0x0067_f410,
            0x0067_1d30,
            0x0067_0b30,
            0x0067_2fc0,
            0x007b_3fa0,
            0x0068_00b0,
            SET_TARGET_REFERENCE,
            0x0067_4d70,
        ],
    );
    e.register_double(FLEE_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(0x0067_f030, |_, a| a[0].into_ret());
    e.register_double(0x0067_ff70, |_, a| a[0].into_ret());
    e.register_double(PACKAGE_TARGET, |_, _| word(0x0c00_0000));
    let this: Ptr = Ptr::new(e.mem.alloc(0xb0));
    args![this, reference, cell, location].to_vec()
}

fn prepare_constructor_with_and_without_a_reference_variant_3(e: &mut Engine) -> Vec<u32> {
    let (reference, cell, location) = [
        (0u32, 0u32, 0u32),
        (0x11, 0, 0),
        (0x11, 0x22, 0),
        (0x11, 0x22, 0x33),
    ][3];

    e.map(0x0101_2000, 0x1000);
    e.mem.set_f32(0x0101_2054, -1.0);
    e.map(0x011f_4000, 0x1000);
    e.mem.set_u32(FLEE_ZERO_POINT, 0x0abc);
    flee_quiet(
        e,
        &[
            0x0067_07c0,
            LIST_ITEM,
            0x0067_0fc0,
            0x0082_6b40,
            0x0082_6b90,
            SET_LOCATION_REFERENCE,
            0x0067_f410,
            0x0067_1d30,
            0x0067_0b30,
            0x0067_2fc0,
            0x007b_3fa0,
            0x0068_00b0,
            SET_TARGET_REFERENCE,
            0x0067_4d70,
        ],
    );
    e.register_double(FLEE_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(0x0067_f030, |_, a| a[0].into_ret());
    e.register_double(0x0067_ff70, |_, a| a[0].into_ret());
    e.register_double(PACKAGE_TARGET, |_, _| word(0x0c00_0000));
    let this: Ptr = Ptr::new(e.mem.alloc(0xb0));
    args![this, reference, cell, location].to_vec()
}

fn prepare_the_search_finds_a_goal_and_keeps_the_best_node(e: &mut Engine, stage: u32) -> Vec<u32> {
    let p = search_planner(e);

    e.mem.set_u32(p + 0x204c, 0x77);
    if stage == 0 {
        return args![p].to_vec();
    }

    e.call(0x0099_6860, &args![p]);

    let cheap = node(e, 5.0, false, &[]);
    let goal = node(e, 7.0, true, &[]);
    let start = node(e, 10.0, false, &[cheap, goal]);
    push_open(e, p, start);
    if stage == 1 {
        return args![p].to_vec();
    }

    e.call(0x0099_6860, &args![p]);

    let p = search_planner(e);
    let worse = node(e, 12.0, false, &[]);
    let start = node(e, 10.0, false, &[worse]);
    push_open(e, p, start);
    if stage == 2 {
        return args![p].to_vec();
    }

    e.call(0x0099_6860, &args![p]);

    let p = search_planner(e);
    let parent = node(e, 1.0, false, &[]);
    let start = node(e, 10.0, false, &[parent]);
    e.mem.set_u32(start + 0x10, parent);
    push_open(e, p, start);
    args![p].to_vec()
}

fn prepare_starting_a_search_sets_up_the_state(e: &mut Engine) -> Vec<u32> {
    search_start_engine(e);
    let group = search_start_group(e);

    e.call(0x0098_add0, &args![group]);

    for i in 0..2 {
        let _ = target_entry(e, group, i);
    }

    let _ = point_at(e, group.addr() + 0xf0);

    let _starts: Vec<(u32, f32)> = group_calls(e, TIMER_START)
        .iter()
        .map(|c| (c[0] - group.addr(), f32::from_bits(c[1])))
        .collect();

    let _ = group_calls(e, RANDOM_FLOAT);

    args![group].to_vec()
}

fn prepare_update_threat_ratio_branches(e: &mut Engine, stage: u32) -> Vec<u32> {
    n025_engine(e);
    let f = n025_fixture(e, false);
    e.set(f.state, CombatState::fThreatRatio, 7.0);
    // 009a1240 asks 009928c0 for bit 4 of the step word (+0xa8) of the controller's +0xf4.
    let steps = e.mem.alloc(0xac);
    e.mem.set_u32(f.controller + 0xf4, steps);

    e.set(f.state, CombatState::cFleeState, 1);
    if stage == 0 {
        return args![f.state].to_vec();
    }

    e.call(0x009a_1060, &args![f.state]);

    e.set(f.state, CombatState::cFleeState, 0);
    e.mem.set_f32(f.state.addr() + 0xa0, -200.0);
    if stage == 1 {
        return args![f.state].to_vec();
    }

    e.call(0x009a_1060, &args![f.state]);

    e.mem.set_f32(f.state.addr() + 0xa0, 4.0);
    // The group's one member is not the attacker and has no process (slot 0x428 answers 0):
    // 0098cb30 sums its combat strength (+0xc), 0098cc20 averages its damage per second (+8).
    let member = n025_object(e, 0x200);
    n025_members(e, f.group, &[member]);
    let entry = e.mem.u32(f.group + 0x1c);
    e.mem.set_f32(entry + 0xc, 30.0);
    e.mem.set_f32(f.group + 0xc8, 10.0);
    if stage == 2 {
        return args![f.state].to_vec();
    }

    e.call(0x009a_1060, &args![f.state]);

    e.mem.set_u32(steps + 0xa8, 4);
    e.mem.set_f32(entry + 8, 5.0);
    n025_stub_st0(e, 0x0045_36e0, 4.0);
    // 008acbe0 scales the 5.0 by actor value 0x10, the value owner's (+0xa4) slot 8.
    slot(e, 8, 2);
    if stage == 3 {
        return args![f.state].to_vec();
    }

    e.call(0x009a_1060, &args![f.state]);

    slot_st0(e, 0xc, 3.0);
    if stage == 4 {
        return args![f.state].to_vec();
    }

    e.call(0x009a_1060, &args![f.state]);

    slot_st0(e, 0xc, 0.0);
    e.set(f.state, CombatState::cFleeState, 2);
    e.set(f.state, CombatState::cCurrentConfidence, 1);
    // 00989700 finds the group's one target (+8: data +0xc, count +0x10; 0x68 bytes each,
    // 0096a33a): seen recently, as 009897a0 compares its stamp's age (00435e00 answers 0) with the
    // setting at 011ce9b4 (00403e20 answers its value's address), and within the square of the
    // search distance (setting 011ce08c) of the attacker (00527a40 answers 0).
    const TARGET_BYTES: u32 = 0x68;
    let targets = e.mem.alloc(TARGET_BYTES);
    let target = n025_object(e, 0x200);
    e.mem.set_u32(targets, target);
    e.mem.set_u32(f.group + 0xc, targets);
    e.mem.set_u32(f.group + 0x10, 1);
    e.register_double(SETTING_VALUE, |_, a| (a[0] + 4).into_ret());
    put_setting(e, 0x011c_e9b4, 30.0);
    put_setting(e, 0x011c_e08c, 1000.0);
    args![f.state].to_vec()
}

fn prepare_should_pick_new_procedure_branches(e: &mut Engine, stage: u32) -> Vec<u32> {
    constants(e);
    ftol(e);
    e.register_double(ABS, |_, a| (a[0] as i32).wrapping_abs().into_ret());
    answer(e, TIMER_NOW, 1000);
    let package = e.mem.alloc(0x28);
    e.mem.set_u16(package + 0x24, 0x2);
    answer(e, MOBILE_OBJECT_GET_CURRENT_PACKAGE, package);
    let this = data(e);

    e.mem.set_u8(this + BED, 1);
    if stage == 0 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x009f_43c0, &args![this, 0u32]);

    e.mem.set_u32(this + LOCATION, 0x10);
    e.mem.set_u32(this + PROCEDURE, 2);
    e.mem.set_u32(this + NEXT_TIME_TO_CHANGE_LOCATIONS, 999);
    if stage == 1 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x009f_43c0, &args![this, 0u32]);
    e.mem
        .set_u32(this + NEXT_TIME_TO_CHANGE_LOCATIONS, 0xffff_ffff);

    e.mem.set_u8(this + SHOULD_PICK_NEW_PROCEDURE, 1);
    if stage == 2 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x009f_43c0, &args![this, 0u32]);
    e.mem.set_u8(this + SHOULD_PICK_NEW_PROCEDURE, 0);
    if stage == 3 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x009f_43c0, &args![this, 0u32]);
    e.mem.set_f32(this + PROCEDURE_DURATION, 2.0);
    if stage == 4 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x009f_43c0, &args![this, 0u32]);
    e.mem.set_f32(this + TOTAL_TIME, 24.0);

    e.mem.set_u32(this + CURRENT_TARGET_OBJECT, 0x20);
    answer(e, GET_MARKER_USED, 1);
    if stage == 5 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x009f_43c0, &args![this, 0u32]);
    e.mem.set_u32(this + STATE, 3);

    e.mem.set_u32(this + ACTIVITY, 0xffff_ffff);
    sandbox_calendar(e, 1, 9.0);
    if stage == 6 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x009f_43c0, &args![this, 0u32]);

    e.map(PROCEDURES_FOR_ACTIVITIES, 16);
    e.mem.set_u32(PROCEDURES_FOR_ACTIVITIES + 4, 2);
    activity(e, this, 1, 8.0, 4.0);
    e.mem.set_u8(this + FOOD, 1);
    if stage == 7 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x009f_43c0, &args![this, 0u32]);
    e.mem.set_u32(this + PROCEDURE, 3);
    if stage == 8 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x009f_43c0, &args![this, 0u32]);

    e.mem.set_u8(this + FOOD, 0);
    e.mem.set_f32(this + LAST_TIME_CHANGED, 8.5);
    if stage == 9 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x009f_43c0, &args![this, 0u32]);
    e.mem.set_f32(this + PROCEDURE_DURATION, 40.0);
    args![this, 0u32].to_vec()
}

fn prepare_the_alarm_package_load_game_checks_its_block(e: &mut Engine, stage: u32) -> Vec<u32> {
    const CRIME_KIND: u32 = 2;
    const CRIME_COUNT: u32 = 6;
    const CRIME_LISTS_OFFSET: u32 = 0x44;
    alarm_engine(e);
    saving(e, true, false);
    let crimes: Vec<_> = (0..CRIME_COUNT).map(|_| crime(e).addr()).collect();
    let list = list_of(e, &crimes);
    e.mem
        .set_u32(PROCESS_LISTS + CRIME_LISTS_OFFSET + 4 * CRIME_KIND, list);
    e.register_double(PACKAGE_LOAD, |_, _| Ret::default());
    e.register_double(LOAD_RECORD, |_, _| 0u32.into_ret());
    e.mem.set_u8(GAME + 0x80, 7);

    e.register_double(READ, |e, a| {
        let position = e.mem.u32(a[0] + 0x14);
        e.mem.set_u32(a[0] + 0x14, position + a[2]);
        let value = match a[2] {
            4 => e.mem.u32(GAME + 0x20),
            2 => 5,
            _ => CRIME_KIND,
        };
        match a[2] {
            4 => e.mem.set_u32(a[1], value),
            2 => e.mem.set_u16(a[1], value as u16),
            _ => e.mem.set_u8(a[1], value as u8),
        }
        Ret::default()
    });
    e.register_double(LOAD_GAME_DATA_OLD, |e, a| {
        e.mem.set_u16(a[1], 1);
        Ret::default()
    });
    e.mem.set_u32(GAME + 0x20, BLOCK_TAG);
    let this = e.mem.alloc(0x90);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x009e_cbe0, &args![this]);

    e.mem.set_u32(GAME + 0x20, 0x1234);
    e.mem.set_u32(GAME + 0x14, GAME + 0x100);
    e.register_double(LOAD_GAME_DATA_OLD, |e, a| {
        e.mem.set_u16(a[1], 2);
        Ret::default()
    });
    args![this].to_vec()
}

fn prepare_the_debug_window_lists_states_plan_and_planner(e: &mut Engine) -> Vec<u32> {
    array_doubles(e);
    list_doubles(e);
    let _ = tree_doubles(e);
    let (window, map) = window_with_map(e);
    e.mem.set_u32(window + 0xc, 0x3300);
    e.mem.set_u32(window + 8, 0x3400);
    noop(
        e,
        &[
            0x009a_ae70,
            planner_address(0x10),
            SHOW_WINDOW,
            UPDATE_WINDOW,
            PRINT_TEXT,
        ],
    );
    e.register_double(0x006a_7f50, |_, _| Ret::default());
    e.register_double(0x0041_3f40, |_, a| (a[0] + 4).into_ret());
    e.register_double(0x0099_4a90, |_, _| Ret::default());

    let planner = e.mem.u32(window + 0x30);
    let big = e.mem.alloc(0x2060);
    e.mem.set_u32(big, e.mem.u32(planner));
    e.mem.set_u32(window + 0x30, big);
    let root = entry(e, map, 1, 0);
    let leaf = entry(e, map, 2, root);
    e.mem.set_u32(big + 0x2050, leaf);
    let state = e.mem.alloc(0xe0);
    e.mem.set_u32(root + 4, state);
    e.mem.set_u32(leaf + 4, state);
    e.register_double(0x0048_d150, |_, a| (a[0] + 8).into_ret());
    e.register_double(FIND_INDEX, |_, _| 0xffff_ffffu32.into_ret());
    let named = n023_object(e, &[]);
    let holder = e.mem.alloc(0xc);
    e.mem.set_u32(holder, named);
    e.mem.set_u32(leaf + 8, holder);

    let step = n023_object(e, &[]);
    let element = e.mem.alloc(0x10);
    e.mem.set_u32(element, step);
    e.mem.set_u32(element + 0xc, 0x42);
    let empty = e.mem.alloc(0x10);
    let base = pair(e, empty, element);
    let plan = pair(e, base, 2);
    e.mem.set_u32(window + 0x34, plan);
    args![window].to_vec()
}

fn prepare_move_to_location_with_the_right_distance(e: &mut Engine, stage: u32) -> Vec<u32> {
    move_to_location_doubles(e);
    answer_float(e, GET_PROCEDURE_DURATION, 5.0);
    let actor = sandbox_object(e, &[(0x100, 0x0600_0100), (0x2cc, 0x0600_02cc)]);
    answer(e, 0x0600_0100, 1);
    answer(e, 0x0600_02cc, 1);
    let location = sandbox_object(e, &[(0x100, 0x0600_1100), (0x1f4, 0x0600_11f4)]);
    answer(e, 0x0600_1100, 0);
    answer(e, 0x0600_11f4, 0x4444);
    let form = e.mem.alloc(8);
    e.mem.set_u8(form + 4, 0x40);
    e.mem.set_u32(location + 0x20, form);
    let this = data(e);
    e.mem.set_u32(this + LOCATION, location);
    e.mem.set_u32(this + NEXT_TIME_TO_CHANGE_LOCATIONS, 5);
    e.mem.set_u32(this + PROCEDURE, 2);
    if stage == 0 {
        return args![this, actor, 0.0f32].to_vec();
    }

    e.call(0x009f_56b0, &args![this, actor, 0.0f32]);

    e.mem.set_u8(form + 4, 0x1b);
    if stage == 1 {
        return args![this, actor, 0.0f32].to_vec();
    }

    e.call(0x009f_56b0, &args![this, actor, 0.0f32]);
    if stage == 2 {
        return args![this, actor, 64.0f32].to_vec();
    }

    e.call(0x009f_56b0, &args![this, actor, 64.0f32]);

    answer(e, 0x0600_1100, 1);
    let location_vtable = e.mem.u32(location);
    let slots = e.mem.alloc(0x220);
    let copied = e.mem.bytes(location_vtable, 0x1f8);
    e.mem.write(slots, &copied);
    e.mem.set_u32(slots + 0x214, 0x0600_1214);
    e.mem.set_u32(location, slots);
    answer(e, 0x0600_1214, 9);
    if stage == 3 {
        return args![this, actor, 0.0f32].to_vec();
    }

    e.call(0x009f_56b0, &args![this, actor, 0.0f32]);

    e.register_double(REFERENCE_GET_WORLD_SPACE, |_, a| a[0].into_ret());
    if stage == 4 {
        return args![this, actor, 0.0f32].to_vec();
    }

    e.call(0x009f_56b0, &args![this, actor, 0.0f32]);

    e.mem.set_u32(this + LOCATION, 0);
    let package = sandbox_object(e, &[(0x13c, 0x0600_013c)]);
    answer(e, MOBILE_OBJECT_GET_CURRENT_PACKAGE, package);
    answer(e, 0x0600_013c, 1);
    if stage == 5 {
        return args![this, actor, 0.0f32].to_vec();
    }

    e.call(0x009f_56b0, &args![this, actor, 0.0f32]);
    args![this, 0u32, 0.0f32].to_vec()
}

fn prepare_moving_works_out_the_duration_only_when_the_change_time_starts(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    move_to_location_doubles(e);
    answer_float(e, GET_PROCEDURE_DURATION, 5.0);
    let actor = sandbox_object(e, &[(0x100, 0x0600_0100), (0x2cc, 0x0600_02cc)]);
    answer(e, 0x0600_0100, 1);
    answer(e, 0x0600_02cc, 1);
    let location = sandbox_object(e, &[(0x100, 0x0600_1100), (0x1f4, 0x0600_11f4)]);
    answer(e, 0x0600_1100, 0);
    answer(e, 0x0600_11f4, 0x4444);
    let form = e.mem.alloc(8);
    e.mem.set_u8(form + 4, 0x40);
    e.mem.set_u32(location + 0x20, form);
    let this = data(e);
    e.mem.set_u32(this + LOCATION, location);
    e.mem.set_u32(this + PROCEDURE, 2);

    e.mem
        .set_u32(this + NEXT_TIME_TO_CHANGE_LOCATIONS, 0xffff_ffff);
    answer(e, EXTRA_DATA_LIST, 0x7000);
    answer(e, EXTRA_DATA_0X51, 0);
    if stage == 0 {
        return args![this, actor, 0.0f32].to_vec();
    }

    e.call(0x009f_56b0, &args![this, actor, 0.0f32]);

    answer(e, EXTRA_DATA_0X51, 1);
    answer(e, EXTRA_DATA_0X6F, 0);
    args![this, actor, 0.0f32].to_vec()
}

fn prepare_the_search_tree_goes_into_the_window(e: &mut Engine) -> Vec<u32> {
    array_doubles(e);
    let _ = tree_doubles(e);
    let (window, map) = window_with_map(e);
    e.mem.set_u32(window + 0xc, 0x3300);

    e.register_double(PRINT_TEXT, |e, a| {
        e.mem.set_u32(a[0], a[2]);
        Ret::default()
    });

    e.register_double(0x006a_7f50, |e, a| Ret {
        st0: f64::from(e.mem.f32(a[0])),
        ..Ret::default()
    });
    e.register_double(0x0041_3f40, |_, a| (a[0] + 4).into_ret());
    e.register_double(0x0048_d150, |_, a| (a[0] + 8).into_ret());
    e.register_double(0x0099_4a90, |_, _| 0xabcu32.into_ret());
    e.register_double(FIND_INDEX, |_, _| 0xffff_ffffu32.into_ret());
    e.register_double(planner_address(0x10), |e, a| {
        e.mem.set_u32(a[1], 0x6e61_6d65);
        Ret::default()
    });
    // 009aa150 names the goal's kind and value (009aa1b0, 009aa120) and formats them with
    // 00406d00 (dis 009aa172, 009aa184, 009aa197).
    e.register_double(0x009a_a1b0, |_, _| 0x0bcdu32.into_ret());
    noop(e, &[0x0040_6d00]);
    // 009aa120 names the goal's kind from the world states' table.
    world_states(e);
    const GOAL_KIND: u32 = 7;
    let known = e.mem.alloc(0x10);
    e.mem.set_u32(window + 0x38, known);
    let root = entry(e, map, 1, 0);
    let child = entry(e, map, 2, root);
    let state = e.mem.alloc(0xe0);
    e.mem.set_u32(state + 0xdc, 2);
    let goal = pair(e, GOAL_KIND, 0x77);
    e.mem.set_u32(state + 0x5c + 8, goal);
    e.mem.set_f32(root, 2.0);
    e.mem.set_u32(root + 4, state);
    e.mem.set_f32(child, 5.0);
    let empty = e.mem.alloc(0xe0);
    e.mem.set_u32(child + 4, empty);
    let step = n023_object(e, &[0, 0x99]);
    let holder_block = e.mem.alloc(0xc);
    e.mem.set_u32(holder_block, step);
    e.mem.set_u32(holder_block + 8, 0x99);
    e.mem.set_u32(child + 8, holder_block);
    args![window, 0x55u32, root].to_vec()
}

fn prepare_scan_callback_skips_no_reference(e: &mut Engine) -> Vec<u32> {
    let (functor, _, _, _) = callback_setup(e, 0x2f);
    args![0u32, functor].to_vec()
}

fn prepare_scan_callback_adds_food_dialogue_idle_and_furniture(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (functor, data, reference, _) = callback_setup(e, 0x2f);
    if stage == 0 {
        return args![reference, functor].to_vec();
    }

    e.call(0x009f_5070, &args![reference, functor]);
    let _buffer = e.mem.u32(data + POTENTIAL_TARGETS + 4);

    let (functor, data, reference, _) = callback_setup(e, 0x2a);
    answer(e, 0x0600_0100, 1);
    e.map(PLAYER, 4);
    if stage == 1 {
        return args![reference, functor].to_vec();
    }

    e.call(0x009f_5070, &args![reference, functor]);
    let _buffer = e.mem.u32(data + POTENTIAL_TARGETS + 4);

    e.set_global(PLAYER, reference);
    if stage == 2 {
        return args![reference, functor].to_vec();
    }

    e.call(0x009f_5070, &args![reference, functor]);

    let (functor, data, reference, _) = callback_setup(e, 0x30);
    answer(e, FIRST_IDLE_COLLECTION_VALUE, 0);
    answer(e, IDLE_COLLECTION_TEST, 1);
    if stage == 3 {
        return args![reference, functor].to_vec();
    }

    e.call(0x009f_5070, &args![reference, functor]);
    let _buffer = e.mem.u32(data + POTENTIAL_TARGETS + 4);

    let (functor, data, reference, package) = callback_setup(e, 0x27);
    answer(e, 0x0600_01d0, 0x9000);
    answer(e, FURNITURE_MARKER_FIND, 0x9100);
    answer(e, FURNITURE_MARKER_VALUE, 1);
    answer(e, FURNITURE_CAN_SLEEP_ON, 1);
    answer(e, FURNITURE_CAN_SIT_ON, 1);
    if stage == 4 {
        return args![reference, functor].to_vec();
    }

    e.call(0x009f_5070, &args![reference, functor]);
    let _ = e.mem.u32(data + POTENTIAL_TARGETS + 4);

    e.mem.set_u16(package + 0x24, 0x2);
    if stage == 5 {
        return args![reference, functor].to_vec();
    }

    e.call(0x009f_5070, &args![reference, functor]);

    answer(e, FURNITURE_CAN_SLEEP_ON, 0);
    answer(e, FURNITURE_CAN_SIT_ON, 0);
    if stage == 6 {
        return args![reference, functor].to_vec();
    }

    e.call(0x009f_5070, &args![reference, functor]);

    answer(e, 0x0600_01d0, 0);
    args![reference, functor].to_vec()
}

fn prepare_scan_callback_skips_flagged_references_and_other_types(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (functor, _data, reference, _) = callback_setup(e, 0x2f);
    answer(e, REFERENCE_FLAG_0X4000, 1);
    if stage == 0 {
        return args![reference, functor].to_vec();
    }

    e.call(0x009f_5070, &args![reference, functor]);

    answer(e, REFERENCE_FLAG_0X4000, 0);
    answer(e, 0x0600_01a0, 1);
    // 008859e0 refuses a form of type 0x15, 0x27 or 0x30 without the flag 0x20000000 (+8).
    let form = e.mem.u32(reference + 0x20);
    e.mem.set_u8(form + 4, 0x15);
    if stage == 1 {
        return args![reference, functor].to_vec();
    }

    e.call(0x009f_5070, &args![reference, functor]);

    e.mem.set_u32(form + 8, 0x2000_0000);
    answer(e, REFERENCE_GET_OWNER, 0x55);
    answer(e, REFERENCE_IS_AN_OWNER, 0);
    if stage == 2 {
        return args![reference, functor].to_vec();
    }

    e.call(0x009f_5070, &args![reference, functor]);

    answer(e, REFERENCE_IS_AN_OWNER, 1);
    if stage == 3 {
        return args![reference, functor].to_vec();
    }

    e.call(0x009f_5070, &args![reference, functor]);

    e.mem.set_u8(form + 4, 0x28);
    if stage == 4 {
        return args![reference, functor].to_vec();
    }

    e.call(0x009f_5070, &args![reference, functor]);

    e.mem.set_u32(functor + 4, 0);
    args![reference, functor].to_vec()
}

fn prepare_g92_seam_decides_the_skip_variant_0(e: &mut Engine) -> Vec<u32> {
    use engine_core::extend::{jip_patches, Owner, SiteSlot};
    let fixes = jip_patches::INSTALLED | jip_patches::FIXES;
    let (word, reply, _asked, _added) = [
        (0, Some(0), false, false),
        (jip_patches::INSTALLED, Some(0), false, false),
        (fixes, Some(0), true, true),
        (fixes, Some(0x100), true, true),
        (fixes, Some(1), true, false),
        (fixes, None, true, false),
    ][0];

    e.on_site(SiteSlot::new(Owner::Jip, 0x009f_50c4), at_g92);
    let (functor, _data, reference, _) = callback_setup(e, 0x2f);
    answer(e, REFERENCE_FLAG_0X4000, 1);
    e.set_jip_patches(word);
    G92_ASKED.with(|s| s.borrow_mut().clear());
    G92_ANSWER.with(|c| c.set(reply));
    args![reference, functor].to_vec()
}

fn prepare_g92_seam_decides_the_skip_variant_1(e: &mut Engine) -> Vec<u32> {
    use engine_core::extend::{jip_patches, Owner, SiteSlot};
    let fixes = jip_patches::INSTALLED | jip_patches::FIXES;
    let (word, reply, _asked, _added) = [
        (0, Some(0), false, false),
        (jip_patches::INSTALLED, Some(0), false, false),
        (fixes, Some(0), true, true),
        (fixes, Some(0x100), true, true),
        (fixes, Some(1), true, false),
        (fixes, None, true, false),
    ][1];

    e.on_site(SiteSlot::new(Owner::Jip, 0x009f_50c4), at_g92);
    let (functor, _data, reference, _) = callback_setup(e, 0x2f);
    answer(e, REFERENCE_FLAG_0X4000, 1);
    e.set_jip_patches(word);
    G92_ASKED.with(|s| s.borrow_mut().clear());
    G92_ANSWER.with(|c| c.set(reply));
    args![reference, functor].to_vec()
}

fn prepare_g92_seam_decides_the_skip_variant_2(e: &mut Engine) -> Vec<u32> {
    use engine_core::extend::{jip_patches, Owner, SiteSlot};
    let fixes = jip_patches::INSTALLED | jip_patches::FIXES;
    let (word, reply, _asked, _added) = [
        (0, Some(0), false, false),
        (jip_patches::INSTALLED, Some(0), false, false),
        (fixes, Some(0), true, true),
        (fixes, Some(0x100), true, true),
        (fixes, Some(1), true, false),
        (fixes, None, true, false),
    ][2];

    e.on_site(SiteSlot::new(Owner::Jip, 0x009f_50c4), at_g92);
    let (functor, _data, reference, _) = callback_setup(e, 0x2f);
    answer(e, REFERENCE_FLAG_0X4000, 1);
    e.set_jip_patches(word);
    G92_ASKED.with(|s| s.borrow_mut().clear());
    G92_ANSWER.with(|c| c.set(reply));
    args![reference, functor].to_vec()
}

fn prepare_g92_seam_decides_the_skip_variant_3(e: &mut Engine) -> Vec<u32> {
    use engine_core::extend::{jip_patches, Owner, SiteSlot};
    let fixes = jip_patches::INSTALLED | jip_patches::FIXES;
    let (word, reply, _asked, _added) = [
        (0, Some(0), false, false),
        (jip_patches::INSTALLED, Some(0), false, false),
        (fixes, Some(0), true, true),
        (fixes, Some(0x100), true, true),
        (fixes, Some(1), true, false),
        (fixes, None, true, false),
    ][3];

    e.on_site(SiteSlot::new(Owner::Jip, 0x009f_50c4), at_g92);
    let (functor, _data, reference, _) = callback_setup(e, 0x2f);
    answer(e, REFERENCE_FLAG_0X4000, 1);
    e.set_jip_patches(word);
    G92_ASKED.with(|s| s.borrow_mut().clear());
    G92_ANSWER.with(|c| c.set(reply));
    args![reference, functor].to_vec()
}

fn prepare_g92_seam_decides_the_skip_variant_4(e: &mut Engine) -> Vec<u32> {
    use engine_core::extend::{jip_patches, Owner, SiteSlot};
    let fixes = jip_patches::INSTALLED | jip_patches::FIXES;
    let (word, reply, _asked, _added) = [
        (0, Some(0), false, false),
        (jip_patches::INSTALLED, Some(0), false, false),
        (fixes, Some(0), true, true),
        (fixes, Some(0x100), true, true),
        (fixes, Some(1), true, false),
        (fixes, None, true, false),
    ][4];

    e.on_site(SiteSlot::new(Owner::Jip, 0x009f_50c4), at_g92);
    let (functor, _data, reference, _) = callback_setup(e, 0x2f);
    answer(e, REFERENCE_FLAG_0X4000, 1);
    e.set_jip_patches(word);
    G92_ASKED.with(|s| s.borrow_mut().clear());
    G92_ANSWER.with(|c| c.set(reply));
    args![reference, functor].to_vec()
}

fn prepare_g92_seam_decides_the_skip_variant_5(e: &mut Engine) -> Vec<u32> {
    use engine_core::extend::{jip_patches, Owner, SiteSlot};
    let fixes = jip_patches::INSTALLED | jip_patches::FIXES;
    let (word, reply, _asked, _added) = [
        (0, Some(0), false, false),
        (jip_patches::INSTALLED, Some(0), false, false),
        (fixes, Some(0), true, true),
        (fixes, Some(0x100), true, true),
        (fixes, Some(1), true, false),
        (fixes, None, true, false),
    ][5];

    e.on_site(SiteSlot::new(Owner::Jip, 0x009f_50c4), at_g92);
    let (functor, _data, reference, _) = callback_setup(e, 0x2f);
    answer(e, REFERENCE_FLAG_0X4000, 1);
    e.set_jip_patches(word);
    G92_ASKED.with(|s| s.borrow_mut().clear());
    G92_ANSWER.with(|c| c.set(reply));
    args![reference, functor].to_vec()
}

fn prepare_g92_seam_not_asked_for_no_reference_variant_0(e: &mut Engine) -> Vec<u32> {
    use engine_core::extend::{jip_patches, Owner, SiteSlot};
    let reply = [Some(1), Some(0)][0];

    e.on_site(SiteSlot::new(Owner::Jip, 0x009f_50c4), at_g92);
    let (functor, _data, _, _) = callback_setup(e, 0x2f);
    e.set_jip_patches(jip_patches::INSTALLED | jip_patches::FIXES);
    G92_ASKED.with(|s| s.borrow_mut().clear());
    G92_ANSWER.with(|c| c.set(reply));
    args![0u32, functor].to_vec()
}

fn prepare_g92_seam_not_asked_for_no_reference_variant_1(e: &mut Engine) -> Vec<u32> {
    use engine_core::extend::{jip_patches, Owner, SiteSlot};
    let reply = [Some(1), Some(0)][1];

    e.on_site(SiteSlot::new(Owner::Jip, 0x009f_50c4), at_g92);
    let (functor, _data, _, _) = callback_setup(e, 0x2f);
    e.set_jip_patches(jip_patches::INSTALLED | jip_patches::FIXES);
    G92_ASKED.with(|s| s.borrow_mut().clear());
    G92_ANSWER.with(|c| c.set(reply));
    args![0u32, functor].to_vec()
}

fn prepare_sandbox_load_drops_target_less_choices_and_resets(e: &mut Engine) -> Vec<u32> {
    init_doubles(e);
    load_answer(e, REFERENCE_HAS_FREE_MARKER, 1);
    let this = e.mem.alloc(0x64);
    e.mem.set_u32(this + LOCATION, 0x10);
    e.mem.set_u32(this + CURRENT_TARGET_OBJECT, 0x20);
    e.mem.set_u8(this + CURRENT_TARGET_MARKER, 2);
    e.mem.set_u32(this + PROCEDURE, 4);
    let _ = place_choices(e, this, &[(5, 1, 1), (0, 7, 2), (0, 8, 3)]);
    args![this, 0x55u32].to_vec()
}

fn prepare_sandbox_load_keeps_a_target_with_a_free_marker(e: &mut Engine, stage: u32) -> Vec<u32> {
    init_doubles(e);
    load_answer(e, REFERENCE_HAS_FREE_MARKER, 1);
    let this = e.mem.alloc(0x64);
    e.mem.set_u32(this + LOCATION, 0x10);
    e.mem.set_u32(this + NEXT_TIME_TO_CHANGE_LOCATIONS, 77);
    e.mem.set_u32(this + CURRENT_TARGET_OBJECT, 0x20);
    e.mem.set_u32(this + PREV_TARGET_OBJECT, 0x30);
    e.mem.set_u32(this + PROCEDURE, 4);
    place_choices(e, this, &[(5, 1, 1), (0, 8, 3)]);
    if stage == 0 {
        return args![this, 0x55u32].to_vec();
    }

    e.call(0x009f_5ea0, &args![this, 0x55u32]);

    load_answer(e, REFERENCE_HAS_FREE_MARKER, 0);
    e.mem.set_u32(this + CURRENT_TARGET_OBJECT, 0x20);
    args![this, 0x55u32].to_vec()
}

fn prepare_find_best_flee_location_branches(e: &mut Engine) -> Vec<u32> {
    n025_engine(e);
    let f = n025_fixture(e, true);
    let out: Ptr<CombatLocation> = e.new_object();
    let list = e.mem.alloc(0x20);
    n025_stub(e, 0x0046_1110, list);
    put_setting(e, 0x011c_f020, 100.0);
    put_setting(e, 0x011c_e040, 1.0);
    put_setting(e, 0x011c_f144, 4.0);
    let ally = n025_object(e, 0x200);

    n025_stub(e, 0x004b_9ba0, 1);
    e.register_double(0x006b_7f20, move |e, a| {
        e.mem.set_u32(a[1], 0);
        e.mem.set_u32(a[3], ally);
        n025_ret(0)
    });
    slot(e, 0x100, 1);

    sequence_st0(e, 0x0052_7a40, vec![50.0, 400.0, 300.0]);
    // 008b06d0 answers by the ally's aggression: 0 refuses both attacks, 3 takes both.
    n025_owner(e, ally, 16.0, 0);
    n025_owner(e, f.attacker, 16.0, 0);
    e.mem.set_u32(COMBAT_MANAGER, 0x6000);
    let _log = n025_logged(e, |e| {
        e.call(0x0099_ebe0, &args![f.state, 0u32, out, 0u32]);
    });

    sequence_st0(e, 0x0052_7a40, vec![50.0, 400.0, 300.0]);
    n025_owner(e, ally, 16.0, 3);
    let _ = n025_new_location_target(e, f.state, 1);
    let _ = n025_logged(e, |_e| {});

    e.set(f.state, CombatState::pLocationTarget, 0);
    e.set(out, CombatLocation::iFlags, 0);
    n025_stub(e, 0x004b_9ba0, 0);
    args![f.state, 0u32, out, 10u32].to_vec()
}

fn prepare_manager_process_clears_start_flag_and_runs_final_setting_branch(
    e: &mut Engine,
) -> Vec<u32> {
    tasks_engine(e);
    e.map(0x011a_3000, 0x1000);
    e.map(0x011f_1000, 0x1000);
    e.map(0x011c_3000, 0x1000);
    e.map(0x011d_1000, 0x1000);
    let setting_byte_data = e.mem.alloc(1);
    e.mem.set_u8(setting_byte_data, 0);
    let setting_a = e.mem.alloc(4);
    let setting_b = e.mem.alloc(4);
    e.mem.set_u8(0x011a_34e7, 1);
    e.mem.set_u8(0x011f_1220, 0);
    e.mem.set_i32(setting_a, 1);
    e.mem.set_i32(setting_b, 42);
    e.register_double(0x0040_8d60, move |_, _a| ok(setting_byte_data));
    e.register_double(0x0043_d4d0, move |_, a| {
        ok(match a[0] {
            0x011c_3ea4 => setting_a,
            0x011d_10d4 => setting_b,
            _ => 0,
        })
    });
    quiet(e, &[0x0070_34c0, 0x0070_3490]);
    let this: Ptr = Ptr::new(e.mem.alloc(0x10184));
    log_calls(e);
    args![this].to_vec()
}

fn prepare_manager_process_queues_every_tasklet_and_runs_them_here_without_threads(
    e: &mut Engine,
) -> Vec<u32> {
    tasks_engine(e);
    let s = schedule(
        e,
        &BYTE_SETTINGS_ON,
        &[(SETTING_SPLIT_UPDATE, 1), (0x011d_10d4, 7)],
        2,
    );
    log_calls(e);
    args![s.manager].to_vec()
}

fn prepare_manager_process_skips_disabled_tasklets(e: &mut Engine) -> Vec<u32> {
    tasks_engine(e);
    let s = schedule(
        e,
        &[
            (SETTING_THREADED, 0),
            (SETTING_NO_DETECTION, 1),
            (SETTING_NO_MOVEMENT, 1),
        ],
        &[(SETTING_SPLIT_UPDATE, 0)],
        1,
    );
    log_calls(e);
    args![s.manager].to_vec()
}

fn prepare_manager_process_hands_the_tasklets_to_the_workers_with_threads(
    e: &mut Engine,
) -> Vec<u32> {
    tasks_engine(e);
    let s = schedule(
        e,
        &[
            (SETTING_THREADED, 1),
            (SETTING_NO_DETECTION, 0),
            (SETTING_NO_MOVEMENT, 0),
        ],
        &[(SETTING_SPLIT_UPDATE, 1), (0x011d_10d4, 3)],
        1,
    );

    let thread = e.mem.alloc(0x78);
    e.mem.set_u32(THREAD_MANAGER, thread);
    e.mem.set_i32(THREAD_MANAGER + 0x0c, 1);
    quiet(e, &[0x0044_2550, 0x008c_7490]);
    e.mem.set_i32(TASK_RING + 0x40, 0);
    e.mem.set_i32(TASK_RING + 0x44, 0);
    log_calls(e);
    args![s.manager].to_vec()
}

fn prepare_manager_process_does_nothing_for_an_empty_actor_list_or_without_the_flag(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    tasks_engine(e);
    let s = schedule(e, &BYTE_SETTINGS_ON, &[(SETTING_SPLIT_UPDATE, 0)], 0);
    if stage == 0 {
        return args![s.manager].to_vec();
    }

    e.call(0x008c_94e0, &args![s.manager]);

    tasks_engine(e);
    let s = schedule(e, &BYTE_SETTINGS_ON, &[(SETTING_SPLIT_UPDATE, 0)], 3);
    e.mem.set_u8(0x011f_1220, 0);
    args![s.manager].to_vec()
}

fn prepare_manager_process_creates_three_workers_once(e: &mut Engine) -> Vec<u32> {
    tasks_engine(e);
    let s = schedule(
        e,
        &[
            (SETTING_THREADED, 1),
            (SETTING_NO_DETECTION, 0),
            (SETTING_NO_MOVEMENT, 0),
        ],
        &[(SETTING_SPLIT_UPDATE, 0)],
        0,
    );
    e.mem.set_u8(0x011a_34e7, 1);
    e.mem.set_i32(THREAD_MANAGER + 0x0c, 0);
    quiet(
        e,
        &[
            0x00aa_6360,
            0x0086_c6a0,
            0x00c8_5770,
            0x00aa_6430,
            0x00aa_6540,
            0x00aa_6550,
        ],
    );
    e.register_double(TASKS_OPERATOR_NEW, |e, _| ok(e.mem.alloc(0x78)));
    log_calls(e);
    args![s.manager].to_vec()
}

fn prepare_search_update_resets_or_starts_the_search(e: &mut Engine) -> Vec<u32> {
    search_step_engine(e);
    e.set_global(0x011c_e9b4u32, 10.0f32);
    e.set_global(0x011c_e528u32, 5.0f32);
    let (t0, t1) = (actor(e, 1), actor(e, 2));
    let idle = actor(e, 3);

    let group = group_with(e, &[], &[idle]);
    e.set(group, CombatGroup::iInitializedMemberCount, 1);
    e.set(group, CombatGroup::iSearchCount, 2);

    e.call(0x0098_a580, &args![group]);

    let group = group_with(e, &[t0, t1], &[idle]);
    e.set(group, CombatGroup::iInitializedMemberCount, 2);
    e.set(group, CombatGroup::iSearchCount, 2);
    e.set(
        target_entry(e, group, 0),
        CombatTarget::fLastDetectedTimeStamp,
        50.0f32,
    );
    e.set(
        target_entry(e, group, 1),
        CombatTarget::fLastDetectedTimeStamp,
        95.0f32,
    );
    args![group].to_vec()
}

fn prepare_search_update_starts_a_search_when_every_target_is_old_enough(
    e: &mut Engine,
) -> Vec<u32> {
    search_start_engine(e);
    e.set_global(0x011c_e528u32, 5.0f32);
    let group = search_start_group(e);
    e.set(group, CombatGroup::iInitializedMemberCount, 2);

    e.call(0x0098_a580, &args![group]);

    e.set(target_entry(e, group, 1), CombatTarget::sAttackerCount, 1);
    e.call(0x0098_a580, &args![group]);

    let group = search_start_group(e);
    e.set(group, CombatGroup::iInitializedMemberCount, 2);
    e.set(target_entry(e, group, 1), CombatTarget::sAttackerCount, 1);
    e.set(
        target_entry(e, group, 0),
        CombatTarget::fLastDetectedTimeStamp,
        98.0f32,
    );
    args![group].to_vec()
}

fn prepare_save_game_writes_the_group_in_order(e: &mut Engine) -> Vec<u32> {
    search_engine(e);
    let saved = std::rc::Rc::new(std::cell::RefCell::new(Vec::<(u32, Vec<u8>)>::new()));
    let log = saved.clone();
    record(
        e,
        &[
            SAVE_SIZED_VALUE,
            WORLD_LOCATION_SAVE,
            SAVE_FORM_ID,
            SAVE_FORM_ID_PLAIN,
            LOS_GRID_MAP_SAVE,
            CLUSTER_SEARCH,
        ],
    );
    e.register_double(GROUP_SAVE_BYTES, move |e, a| {
        log.borrow_mut().push((a[2], e.mem.bytes(a[1], a[2])));
        Ret::default()
    });
    e.register_double(STRATEGY_INDEX, |e, a| e.mem.u32(a[0] + 4).into_ret());
    let strategy = e.mem.alloc(0x10);
    e.mem.set_u32(strategy + 4, 3);
    let (t1, t2, m1) = (actor(e, 1), actor(e, 2), actor(e, 3));
    let group = group_with(e, &[t1, t2], &[m1]);
    let g = group.addr();

    let cluster = e.mem.alloc(0x14);
    let cluster_buffer = e.mem.alloc(0x10);
    e.mem.set_u32(cluster_buffer, cluster);
    e.mem.set_u32(g + 0x13c, cluster_buffer);
    e.mem.set_u32(g + 0x140, 1);
    put_locations(
        e,
        group,
        &[
            ([1.0, 2.0, 3.0], 0, 4.0, 0x55),
            ([5.0, 6.0, 7.0], 0, 8.0, 0),
        ],
    );
    put_doors(e, group, &[(0x61, 0x62, 1, 0, 1)]);
    let grid = e.mem.alloc(0x10);
    e.mem.set_u32(g + 0xd4, grid);
    e.set(group, CombatGroup::pGroupStrategy, Ptr::new(strategy));
    let searching = actor(e, 4);
    e.set(group, CombatGroup::pSearchingMember, searching);
    e.set(group, CombatGroup::iSearchCount, 2);
    e.set(group, CombatGroup::cCombatMusicState, 5);

    e.call(0x0098_de90, &args![group, Ptr::<()>::new(0x9000)]);
    let inside = |p: u32| p >= g && p < g + 0x15c;
    let _summary: Vec<String> = e
        .call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter_map(|(address, a)| match *address {
            SAVE_SIZED_VALUE => Some(format!("count {}", a[1])),
            GROUP_SAVE_BYTES if inside(a[1]) => Some(format!("bytes +{:x} x{}", a[1] - g, a[2])),
            TIMER_SAVE if inside(a[0]) => Some(format!("timer +{:x}", a[0] - g)),
            TIME_STAMP_SAVE if inside(a[0]) => Some(format!("stamp +{:x}", a[0] - g)),
            WORLD_LOCATION_SAVE if inside(a[0]) => Some(format!("location +{:x}", a[0] - g)),
            _ => None,
        })
        .collect();
    let mut expected: Vec<String> = [
        "count 1",
        "count 2",
        "count 1",
        "bytes +2c x1",
        "timer +30",
        "timer +38",
        "bytes +40 x4",
        "stamp +44",
        "timer +48",
        "timer +b0",
        "timer +a8",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    for timer in 0..10u32 {
        expected.push(format!("timer +{:x}", 0x58 + 8 * timer));
    }
    expected.extend(
        [
            "bytes +d0 x4",
            "bytes +100 x12",
            "timer +d8",
            "timer +e0",
            "stamp +e8",
            "location +f0",
            "bytes +10c x4",
            "count 2",
            "count 1",
            "timer +50",
            "bytes +c0 x4",
            "bytes +c4 x4",
            "bytes +c8 x4",
            "bytes +cc x4",
            "timer +b8",
            "bytes +154 x1",
        ]
        .iter()
        .map(|s| s.to_string()),
    );

    let _singles: Vec<Vec<u8>> = saved
        .borrow()
        .iter()
        .filter(|(n, _)| *n == 1)
        .map(|(_, b)| b.clone())
        .collect();

    let _written: Vec<u32> = group_calls(e, SAVE_FORM_ID).iter().map(|c| c[1]).collect();

    saved.borrow_mut().clear();
    let quiet = group_with(e, &[], &[]);
    args![quiet, 0x9000u32].to_vec()
}

fn prepare_record_better_equipment_records_a_better_weapon(e: &mut Engine, stage: u32) -> Vec<u32> {
    n025_engine(e);
    let f = n025_fixture(e, false);
    let process = n025_object(e, 0x40);
    n025_stub(e, 0x008d_8520, process);
    if stage == 0 {
        return args![f.state].to_vec();
    }

    e.call(0x0099_f6d0, &args![f.state]);
    n025_stub(e, 0x009a_0240, 1);
    e.set(f.state, CombatState::fMaxCombatWeaponDPS, 10.0);
    put_setting(e, 0x011c_fb6c, 0.5);
    put_setting(e, 0x011c_ee9c, 100.0);
    put_setting(e, 0x011c_ec4c, 1000.0);
    put_setting(e, 0x011c_e7fc, 2.0);
    e.mem.set_u32(LOADED_REFERENCES, 0x7000);

    let reference = n025_object(e, 0x100);
    let mut left = 1;
    e.register_double(0x0052_73c0, move |e, a| {
        if left == 0 {
            return n025_ret(0);
        }
        left -= 1;
        e.mem.set_u32(a[2], reference);
        e.mem.set_u32(a[3], 0);
        n025_ret(1)
    });
    n025_stub_st0(e, 0x0041_86f0, -1.0);
    let form = n025_object(e, 0x130);
    n025_stub(e, 0x007a_f430, form);
    n025_stub_st0(e, 0x0064_6060, 30.0);
    // 008bc9d0: the form's combat bit (+0x12c) clear, the attacker's slot 0x218 holds, and
    // 0047bcf0 lets the form command it.
    slot(e, 0x218, 1);
    n025_stub(e, 0x0047_bcf0, 1);
    n025_stub_st0(e, 0x0052_7a40, 400.0);
    e.register_double(0x0045_79e0, |_, a| {
        n025_st0(f64::from(f32::from_bits(a[0]).sqrt()))
    });
    e.register_double(0x0040_4010, |_, a| {
        n025_st0(f64::from(f32::from_bits(a[0]).max(f32::from_bits(a[1]))))
    });
    let _ = n025_logged(e, |e| {
        e.call(0x0099_f6d0, &args![f.state]);
    });

    let _ = e.mem.u32(f.state.addr() + 0x190 + 16);

    let mut left = 1;
    e.register_double(0x0052_73c0, move |e, a| {
        if left == 0 {
            return n025_ret(0);
        }
        left -= 1;
        e.mem.set_u32(a[2], reference);
        n025_ret(1)
    });
    n025_stub_st0(e, 0x0064_6060, 15.0);
    args![f.state].to_vec()
}

fn prepare_a_step_that_applies_connects_through_a_new_entry(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let c = connections(e, true, &[(3, 0x30, 0x300)]);
    let entry = entry_answer(e, 0);
    if stage == 0 {
        return args![c.planner, c.node, c.out].to_vec();
    }

    e.call(0x0099_50c0, &args![c.planner, c.node, c.out]);

    let _ = n023_calls(e, 0x006b_8fe0);

    let _ = e.mem.u32(entry + 8);

    let link = e.mem.u32(entry + 0xc);
    let _words: Vec<u32> = (0..4).map(|i| e.mem.u32(link + 4 * i)).collect();

    let c = connections(e, true, &[(3, 0x30, 0x300)]);
    let entry = entry_answer(e, 1);
    e.mem.set_u32(entry + 8, 0x1111);
    if stage == 1 {
        return args![c.planner, c.node, c.out].to_vec();
    }

    e.call(0x0099_50c0, &args![c.planner, c.node, c.out]);

    let c = connections(e, true, &[(3, 0x30, 0x300)]);
    entry_answer(e, 2);
    args![c.planner, c.node, c.out].to_vec()
}

fn prepare_a_goal_without_an_applying_step_empties_the_result(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let c = connections(e, true, &[(3, 0x30, 0x300)]);
    entry_answer(e, 0);
    // The step without effects: its list at +0x14 empty.
    e.mem.set_u32(c.step + 0x14, 0);
    if stage == 0 {
        return args![c.planner, c.node, c.out].to_vec();
    }

    e.call(0x0099_50c0, &args![c.planner, c.node, c.out]);

    let c = connections(e, true, &[(3, 0x30, 0x300)]);
    e.mem.set_f32(c.step + 0xc, 100.0);
    if stage == 1 {
        return args![c.planner, c.node, c.out].to_vec();
    }

    e.call(0x0099_50c0, &args![c.planner, c.node, c.out]);

    let c = connections(e, false, &[(3, 0x30, 0x300)]);
    e.mem.set_u32(c.step + 4, 1);
    if stage == 2 {
        return args![c.planner, c.node, c.out].to_vec();
    }

    e.call(0x0099_50c0, &args![c.planner, c.node, c.out]);

    let c = connections(e, true, &[]);
    args![c.planner, c.node, c.out].to_vec()
}

fn prepare_the_new_state_takes_effects_and_unmet_goals(e: &mut Engine) -> Vec<u32> {
    let c = connections(e, true, &[(3, 0x30, 0x300), (4, 0x40, 0x400)]);
    entry_answer(e, 0);

    let effect = pair(e, 9, 0x90);
    let effects = list(e, &[effect]);
    e.register_double(0x007d_6bb0, move |_, _| effects.into_ret());
    let need = pair(e, 8, 0x80);
    let needs = list(e, &[need]);
    e.register_double(0x0048_d150, move |_, _| needs.into_ret());

    e.register_double(WORLD_STATE_IS_TRUE, |_, a| u32::from(a[1] == 4).into_ret());
    e.register_double(0x004b_0680, |_, a| (a[1] << 16 | a[2]).into_ret());
    args![c.planner, c.node, c.out].to_vec()
}

fn prepare_h16_seam_decides_the_applicable_test_variant_0(e: &mut Engine, stage: u32) -> Vec<u32> {
    use engine_core::extend::{jip_patches, Owner, SiteSlot};
    let word = [
        0,
        jip_patches::FIXES,
        jip_patches::INSTALLED,
        jip_patches::INSTALLED | jip_patches::FIXES,
    ][0];

    let installed = word & jip_patches::INSTALLED != 0;
    let answer = [Some(0), Some(0x100), Some(1), None][0];

    let c = connections(e, true, &[(3, 0x30, 0x300)]);
    entry_answer(e, 0);
    e.on_site(SiteSlot::new(Owner::Jip, 0x0099_51b3), at_h16);
    e.set_jip_patches(word);
    H16.with(|s| *s.borrow_mut() = (Vec::new(), answer));
    if stage == 0 {
        return args![c.planner, c.node, c.out].to_vec();
    }

    let _connected = e.call(0x0099_50c0, &args![c.planner, c.node, c.out]).bool();
    let _asked = H16.with(|s| std::mem::take(&mut s.borrow_mut().0));

    let _excluded = installed && answer.is_some_and(|a| a & 0xff == 0);
    let _exe_test = !installed || answer.is_none();

    let answer = [Some(0), Some(0x100), Some(1), None][1];

    let c = connections(e, true, &[(3, 0x30, 0x300)]);
    entry_answer(e, 0);
    e.set_jip_patches(word);
    H16.with(|s| *s.borrow_mut() = (Vec::new(), answer));
    if stage == 1 {
        return args![c.planner, c.node, c.out].to_vec();
    }

    let _connected = e.call(0x0099_50c0, &args![c.planner, c.node, c.out]).bool();
    let _asked = H16.with(|s| std::mem::take(&mut s.borrow_mut().0));

    let _excluded = installed && answer.is_some_and(|a| a & 0xff == 0);
    let _exe_test = !installed || answer.is_none();

    let answer = [Some(0), Some(0x100), Some(1), None][2];

    let c = connections(e, true, &[(3, 0x30, 0x300)]);
    entry_answer(e, 0);
    e.set_jip_patches(word);
    H16.with(|s| *s.borrow_mut() = (Vec::new(), answer));
    if stage == 2 {
        return args![c.planner, c.node, c.out].to_vec();
    }

    let _ = e.call(0x0099_50c0, &args![c.planner, c.node, c.out]).bool();
    let _ = H16.with(|s| std::mem::take(&mut s.borrow_mut().0));

    let _ = installed && answer.is_some_and(|a| a & 0xff == 0);
    let _ = !installed || answer.is_none();

    let answer = [Some(0), Some(0x100), Some(1), None][3];

    let c = connections(e, true, &[(3, 0x30, 0x300)]);
    entry_answer(e, 0);
    e.set_jip_patches(word);
    H16.with(|s| *s.borrow_mut() = (Vec::new(), answer));
    args![c.planner, c.node, c.out].to_vec()
}

fn prepare_h16_seam_decides_the_applicable_test_variant_1(e: &mut Engine, stage: u32) -> Vec<u32> {
    use engine_core::extend::{jip_patches, Owner, SiteSlot};
    let word = [
        0,
        jip_patches::FIXES,
        jip_patches::INSTALLED,
        jip_patches::INSTALLED | jip_patches::FIXES,
    ][1];

    let installed = word & jip_patches::INSTALLED != 0;
    let answer = [Some(0), Some(0x100), Some(1), None][0];

    let c = connections(e, true, &[(3, 0x30, 0x300)]);
    entry_answer(e, 0);
    e.on_site(SiteSlot::new(Owner::Jip, 0x0099_51b3), at_h16);
    e.set_jip_patches(word);
    H16.with(|s| *s.borrow_mut() = (Vec::new(), answer));
    if stage == 0 {
        return args![c.planner, c.node, c.out].to_vec();
    }

    let _connected = e.call(0x0099_50c0, &args![c.planner, c.node, c.out]).bool();
    let _asked = H16.with(|s| std::mem::take(&mut s.borrow_mut().0));

    let _excluded = installed && answer.is_some_and(|a| a & 0xff == 0);
    let _exe_test = !installed || answer.is_none();

    let answer = [Some(0), Some(0x100), Some(1), None][1];

    let c = connections(e, true, &[(3, 0x30, 0x300)]);
    entry_answer(e, 0);
    e.set_jip_patches(word);
    H16.with(|s| *s.borrow_mut() = (Vec::new(), answer));
    if stage == 1 {
        return args![c.planner, c.node, c.out].to_vec();
    }

    let _connected = e.call(0x0099_50c0, &args![c.planner, c.node, c.out]).bool();
    let _asked = H16.with(|s| std::mem::take(&mut s.borrow_mut().0));

    let _excluded = installed && answer.is_some_and(|a| a & 0xff == 0);
    let _exe_test = !installed || answer.is_none();

    let answer = [Some(0), Some(0x100), Some(1), None][2];

    let c = connections(e, true, &[(3, 0x30, 0x300)]);
    entry_answer(e, 0);
    e.set_jip_patches(word);
    H16.with(|s| *s.borrow_mut() = (Vec::new(), answer));
    if stage == 2 {
        return args![c.planner, c.node, c.out].to_vec();
    }

    let _ = e.call(0x0099_50c0, &args![c.planner, c.node, c.out]).bool();
    let _ = H16.with(|s| std::mem::take(&mut s.borrow_mut().0));

    let _ = installed && answer.is_some_and(|a| a & 0xff == 0);
    let _ = !installed || answer.is_none();

    let answer = [Some(0), Some(0x100), Some(1), None][3];

    let c = connections(e, true, &[(3, 0x30, 0x300)]);
    entry_answer(e, 0);
    e.set_jip_patches(word);
    H16.with(|s| *s.borrow_mut() = (Vec::new(), answer));
    args![c.planner, c.node, c.out].to_vec()
}

fn prepare_h16_seam_decides_the_applicable_test_variant_2(e: &mut Engine, stage: u32) -> Vec<u32> {
    use engine_core::extend::{jip_patches, Owner, SiteSlot};
    let word = [
        0,
        jip_patches::FIXES,
        jip_patches::INSTALLED,
        jip_patches::INSTALLED | jip_patches::FIXES,
    ][2];

    let installed = word & jip_patches::INSTALLED != 0;
    let answer = [Some(0), Some(0x100), Some(1), None][0];

    let c = connections(e, true, &[(3, 0x30, 0x300)]);
    entry_answer(e, 0);
    e.on_site(SiteSlot::new(Owner::Jip, 0x0099_51b3), at_h16);
    e.set_jip_patches(word);
    H16.with(|s| *s.borrow_mut() = (Vec::new(), answer));
    if stage == 0 {
        return args![c.planner, c.node, c.out].to_vec();
    }

    let _connected = e.call(0x0099_50c0, &args![c.planner, c.node, c.out]).bool();
    let _asked = H16.with(|s| std::mem::take(&mut s.borrow_mut().0));

    let _excluded = installed && answer.is_some_and(|a| a & 0xff == 0);
    let _exe_test = !installed || answer.is_none();

    let answer = [Some(0), Some(0x100), Some(1), None][1];

    let c = connections(e, true, &[(3, 0x30, 0x300)]);
    entry_answer(e, 0);
    e.set_jip_patches(word);
    H16.with(|s| *s.borrow_mut() = (Vec::new(), answer));
    if stage == 1 {
        return args![c.planner, c.node, c.out].to_vec();
    }

    let _connected = e.call(0x0099_50c0, &args![c.planner, c.node, c.out]).bool();
    let _asked = H16.with(|s| std::mem::take(&mut s.borrow_mut().0));

    let _excluded = installed && answer.is_some_and(|a| a & 0xff == 0);
    let _exe_test = !installed || answer.is_none();

    let answer = [Some(0), Some(0x100), Some(1), None][2];

    let c = connections(e, true, &[(3, 0x30, 0x300)]);
    entry_answer(e, 0);
    e.set_jip_patches(word);
    H16.with(|s| *s.borrow_mut() = (Vec::new(), answer));
    if stage == 2 {
        return args![c.planner, c.node, c.out].to_vec();
    }

    let _ = e.call(0x0099_50c0, &args![c.planner, c.node, c.out]).bool();
    let _ = H16.with(|s| std::mem::take(&mut s.borrow_mut().0));

    let _ = installed && answer.is_some_and(|a| a & 0xff == 0);
    let _ = !installed || answer.is_none();

    let answer = [Some(0), Some(0x100), Some(1), None][3];

    let c = connections(e, true, &[(3, 0x30, 0x300)]);
    entry_answer(e, 0);
    e.set_jip_patches(word);
    H16.with(|s| *s.borrow_mut() = (Vec::new(), answer));
    args![c.planner, c.node, c.out].to_vec()
}

fn prepare_h16_seam_decides_the_applicable_test_variant_3(e: &mut Engine, stage: u32) -> Vec<u32> {
    use engine_core::extend::{jip_patches, Owner, SiteSlot};
    let word = [
        0,
        jip_patches::FIXES,
        jip_patches::INSTALLED,
        jip_patches::INSTALLED | jip_patches::FIXES,
    ][3];

    let installed = word & jip_patches::INSTALLED != 0;
    let answer = [Some(0), Some(0x100), Some(1), None][0];

    let c = connections(e, true, &[(3, 0x30, 0x300)]);
    entry_answer(e, 0);
    e.on_site(SiteSlot::new(Owner::Jip, 0x0099_51b3), at_h16);
    e.set_jip_patches(word);
    H16.with(|s| *s.borrow_mut() = (Vec::new(), answer));
    if stage == 0 {
        return args![c.planner, c.node, c.out].to_vec();
    }

    let _connected = e.call(0x0099_50c0, &args![c.planner, c.node, c.out]).bool();
    let _asked = H16.with(|s| std::mem::take(&mut s.borrow_mut().0));

    let _excluded = installed && answer.is_some_and(|a| a & 0xff == 0);
    let _exe_test = !installed || answer.is_none();

    let answer = [Some(0), Some(0x100), Some(1), None][1];

    let c = connections(e, true, &[(3, 0x30, 0x300)]);
    entry_answer(e, 0);
    e.set_jip_patches(word);
    H16.with(|s| *s.borrow_mut() = (Vec::new(), answer));
    if stage == 1 {
        return args![c.planner, c.node, c.out].to_vec();
    }

    let _connected = e.call(0x0099_50c0, &args![c.planner, c.node, c.out]).bool();
    let _asked = H16.with(|s| std::mem::take(&mut s.borrow_mut().0));

    let _excluded = installed && answer.is_some_and(|a| a & 0xff == 0);
    let _exe_test = !installed || answer.is_none();

    let answer = [Some(0), Some(0x100), Some(1), None][2];

    let c = connections(e, true, &[(3, 0x30, 0x300)]);
    entry_answer(e, 0);
    e.set_jip_patches(word);
    H16.with(|s| *s.borrow_mut() = (Vec::new(), answer));
    if stage == 2 {
        return args![c.planner, c.node, c.out].to_vec();
    }

    let _ = e.call(0x0099_50c0, &args![c.planner, c.node, c.out]).bool();
    let _ = H16.with(|s| std::mem::take(&mut s.borrow_mut().0));

    let _ = installed && answer.is_some_and(|a| a & 0xff == 0);
    let _ = !installed || answer.is_none();

    let answer = [Some(0), Some(0x100), Some(1), None][3];

    let c = connections(e, true, &[(3, 0x30, 0x300)]);
    entry_answer(e, 0);
    e.set_jip_patches(word);
    H16.with(|s| *s.borrow_mut() = (Vec::new(), answer));
    args![c.planner, c.node, c.out].to_vec()
}

fn prepare_nearby_members_form_a_cluster(e: &mut Engine) -> Vec<u32> {
    cluster_engine(e, 5.0);
    let space = e.mem.alloc(8);

    let group = cluster_group(e, &[0.0, 1.0, 100.0], space);
    e.call(0x0098_d2c0, &args![group]);

    let cluster = cluster_at(e, group, 0);
    let (_m0, _m1, _m2) = (
        member_entry(e, group, 0),
        member_entry(e, group, 1),
        member_entry(e, group, 2),
    );

    let _ = group_calls(e, TIMER_START);

    e.mem.set_u8(group.addr() + 0xb0, 0);
    e.mem.set_f32(cluster, 99.0);
    args![group].to_vec()
}

fn prepare_pick_procedure_draws_a_scored_choice(e: &mut Engine) -> Vec<u32> {
    let (actor, _) = pick_doubles(e);
    let this = data(e);
    e.mem.set_u32(this + NEXT_TIME_TO_SCAN_WORLD, 5000);
    e.mem.set_u32(this + ACTIVITY, 0xffff_ffff);
    for i in 0..6 {
        e.mem.set_u8(this + PROCEDURE_WEIGHT + i, 2);
    }
    e.mem.set_u8(this + PROCEDURE_WEIGHT + 5, 0xff);
    e.mem.set_u8(this + CHAIR, 1);

    let near = sandbox_target(e, 10.0, 0x0610_0000);
    let far = sandbox_target(e, 1000.0, 0x0610_0004);
    let buffer = e.mem.alloc(0x30);
    let choices = [(near, 0u32, 3u32), (far, 2, 9), (0, 3, 5)];
    for (i, (t, p, s)) in choices.iter().enumerate() {
        let item = buffer + 0x10 * i as u32;
        e.mem.set_u32(item, *t);
        e.mem.set_u32(item + 4, *p);
        e.mem.set_u32(item + 8, *s);
    }
    e.mem.set_u32(this + POTENTIAL_TARGETS + 4, buffer);
    e.mem.set_u32(this + POTENTIAL_TARGETS + 8, 3);
    e.mem.set_u32(this + CURRENT_TARGET_OBJECT, 0x9999);
    args![this, actor, 0u32].to_vec()
}

fn prepare_pick_procedure_without_any_score_resets(e: &mut Engine) -> Vec<u32> {
    let (actor, _) = pick_doubles(e);
    e.register_double(ENUM_REFERENCES_CLOSE_TO_POINT, nothing);
    e.register_double(FUNCTOR_CONSTRUCT, nothing);
    let this = data(e);
    e.mem.set_u32(this + ACTIVITY, 0xffff_ffff);
    e.mem.set_u32(this + PROCEDURE, 2);
    e.mem.set_f32(this + TOTAL_TIME, 6.0);
    let package = e.mem.alloc(0x28);
    e.mem.set_u16(package + 0x24, 0x21);
    e.register_double(PACKAGE_GET_LOCATION_COORD, |_, a| a[1].into_ret());
    answer(e, PACKAGE_LOCATION_RADIUS, 0);
    answer(e, PACKAGE_GET_LOCATION_CELL, 0);
    answer(e, MOBILE_OBJECT_GET_CURRENT_PACKAGE, package);
    args![this, actor, 0u32].to_vec()
}
impl Package {
    fn new() -> Package {
        Package {
            guard_576d30: false,
            has_process: true,
            process_type: 0,
            is_actor: true,
            process_me: true,
        }
    }
}

#[test]
fn coordination_clear_plan_hash() {
    Diff::new(entry!(0x0099_6840, combat_coordination::clear_plan_hash(Ptr, u32) -> u32))
        .family_with_doubles(&engine_typed::ai::AI)
        .goes_by_address(COORDINATION_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_the_hash_and_the_clear(e))
        .run()
        .assert_same();
}

#[test]
fn coordination_append_alarm_crime() {
    Diff::new(entry!(
        0x009e_c830,
        combat_coordination::append_alarm_crime(Ptr, u32)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_the_alarm_package_keeps_crimes(e, 2))
    .run()
    .assert_same();
}

#[test]
fn coordination_alarm_package_is_crime_in_list() {
    Diff::new(
        entry!(0x009e_c810, combat_coordination::alarm_package_is_crime_in_list(Ptr, u32) -> bool),
    )
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_alarm_package_keeps_crimes(e, 1),
        1 => prepare_the_alarm_package_keeps_crimes(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn coordination_crime_knows_actor() {
    Diff::new(entry!(
        0x009e_b9a0,
        combat_coordination::crime_knows_actor(Ptr<Crime>, u32) -> bool
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_known_actor_list(e, 0),
        1 => prepare_the_known_actor_list(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn coordination_construct_choice_array() {
    Diff::new(entry!(0x009f_61b0, combat_coordination::construct_choice_array(Ptr) -> Ptr))
        .family_with_doubles(&engine_typed::ai::AI)
        .goes_by_address(COORDINATION_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_choice_array_construct_and_initialize(e))
        .run()
        .assert_same();
}

#[test]
fn coordination_node_map_first_entry() {
    Diff::new(entry!(0x0099_6320, combat_coordination::node_map_first_entry(Ptr) -> u32))
        .family_with_doubles(&engine_typed::ai::AI)
        .goes_by_address(COORDINATION_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_the_first_bucket_entry_of_the_node_map(e, 0),
            1 => prepare_the_first_bucket_entry_of_the_node_map(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn coordination_initialize_crime() {
    Diff::new(entry!(0x009e_b620, combat_coordination::initialize_crime(Ptr) -> u32))
        .family_with_doubles(&engine_typed::ai::AI)
        .goes_by_address(COORDINATION_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_a_new_crime_takes_its_number_and_stamps(e))
        .run()
        .assert_same();
}

#[test]
fn coordination_forget_crime_actor() {
    Diff::new(entry!(
        0x009e_ba00,
        combat_coordination::forget_crime_actor(Ptr<Crime>, u32)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_the_known_actor_list(e, 2))
    .run()
    .assert_same();
}

#[test]
fn coordination_ai_task_manager_clear_parallel_flag() {
    Diff::new(entry!(
        0x008c_a300,
        combat_coordination::ai_task_manager_clear_parallel_flag(Ptr)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_clear_parallel_flag_signals_index_two_then_clears_the_byte(e, 0),
        1 => prepare_clear_parallel_flag_signals_index_two_then_clears_the_byte(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn coordination_alarm_package_remove_crime() {
    Diff::new(entry!(
        0x009e_c850,
        combat_coordination::alarm_package_remove_crime(Ptr, u32, u32)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_alarm_package_keeps_crimes(e, 4),
        1 => prepare_the_alarm_package_keeps_crimes(e, 5),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn coordination_create_alarm_package() {
    Diff::new(entry!(0x009e_c670, combat_coordination::create_alarm_package(Ptr, u32) -> Ptr))
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family_with_doubles(&engine_typed::ai::AI)
        .goes_by_address(COORDINATION_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_the_alarm_package_keeps_crimes(e, 0))
        .run()
        .assert_same();
}

#[test]
fn coordination_set_location_target() {
    Diff::new(entry!(
        0x009a_0910,
        combat_coordination::set_location_target(Ptr<CombatState>, u32, u8, f32, f32)
    ))
    .goes_by_address(&[0x0097_ede0])
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_set_location_target_ref_and_world_location(e))
    .run()
    .assert_same();
}

#[test]
fn coordination_forward_attack_distance() {
    Diff::new(entry!(
        0x0098_0090,
        combat_coordination::forward_attack_distance(Ptr<CombatController>, u32) -> f32
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_forward_distance_and_attacker_query(e, 0),
        1 => prepare_forward_distance_and_attacker_query(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn coordination_target_location_distances() {
    Diff::new(entry!(
        0x009a_0b30,
        combat_coordination::target_location_distances(Ptr<CombatState>) -> f32
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_location_target_distances(e))
    .run()
    .assert_same();
}

#[test]
fn coordination_combat_controller_set_look_at_target() {
    Diff::new(entry!(
        0x0098_16d0,
        combat_coordination::combat_controller_set_look_at_target(
            Ptr<CombatController>,
            u8,
            Ptr<NiPoint3>,
            u8,
        )
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_look_at_slots(e))
    .run()
    .assert_same();
}

#[test]
fn coordination_message_pool_link_nodes() {
    Diff::new(entry!(
        0x008c_a830,
        combat_coordination::message_pool_link_nodes(Ptr, u32, Ptr)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_pool_link_chains_the_array_and_ends_it_with_zero(e, 0),
        1 => prepare_pool_link_chains_the_array_and_ends_it_with_zero(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn coordination_ensure_enemy_faction_list() {
    Diff::new(entry!(
        0x009e_bae0,
        combat_coordination::ensure_enemy_faction_list(Ptr<Crime>, u32)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_enemy_factions_get_a_list_once(e, 0),
        1 => prepare_enemy_factions_get_a_list_once(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn coordination_alarm_save_size() {
    Diff::new(entry!(0x009e_c890, combat_coordination::alarm_save_size(Ptr) -> u16))
        .family_with_doubles(&engine_typed::ai::AI)
        .goes_by_address(COORDINATION_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_the_alarm_package_save_size_and_save(e, 0))
        .run()
        .assert_same();
}

#[test]
fn coordination_add_array_choice() {
    Diff::new(entry!(0x009f_6340, combat_coordination::add_array_choice(Ptr, Ptr) -> u32))
        .family_with_doubles(&engine_typed::ai::AI)
        .goes_by_address(COORDINATION_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_choice_array_add_and_remove(e))
        .run()
        .assert_same();
}

#[test]
fn coordination_search_location_center() {
    Diff::new(entry!(
        0x0098_b100,
        combat_coordination::search_location_center(Ptr<CombatGroup>)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .translation_calls_plainly(&[0x0098_9010])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_search_center_from_locations(e))
    .run()
    .assert_same();
}

#[test]
fn coordination_build_action_plan() {
    Diff::new(
        entry!(0x0099_6420, combat_coordination::build_action_plan(Ptr, Ptr, Ptr, bool) -> bool),
    )
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_a_plan_comes_from_a_found_or_the_best_node(e, 0),
        1 => prepare_a_plan_comes_from_a_found_or_the_best_node(e, 1),
        2 => prepare_a_plan_comes_from_a_found_or_the_best_node(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn coordination_crime_clear_actor_know_list() {
    Diff::new(entry!(
        0x009e_ba30,
        combat_coordination::crime_clear_actor_know_list(Ptr<Crime>)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_the_known_actor_list(e, 3))
    .run()
    .assert_same();
}

#[test]
fn coordination_common_ll_message_queue_try_push() {
    Diff::new(entry!(0x008c_a5a0, combat_coordination::common_ll_message_queue_try_push(Ptr, Ptr) -> bool))
       .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)


       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_linked_message_queue_push_appends_and_reports_allocator_failure(e, 0),
1=>prepare_linked_message_queue_push_appends_and_reports_allocator_failure(e, 1),
2=>prepare_linked_message_queue_push_appends_and_reports_allocator_failure(e, 2),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn coordination_collect_child_nodes() {
    Diff::new(entry!(
        0x0099_5dd0,
        combat_coordination::collect_child_nodes(Ptr, u32, Ptr)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_the_children_of_a_node_are_collected(e))
    .run()
    .assert_same();
}

#[test]
fn coordination_ai_task_thread_thread_proc() {
    Diff::new(entry!(0x008c_9c70, combat_coordination::ai_task_thread_thread_proc(Ptr) -> u32))
        .goes_by_address(&[0x0045_38a0, 0x0045_38c0])
        .family_with_doubles(&engine_typed::ai::AI)
        .goes_by_address(COORDINATION_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_worker_thread_proc_runs_queued_tasklets_until_the_kill_flag(e))
        .run()
        .assert_same();
}

#[test]
fn coordination_crime_save_size() {
    Diff::new(entry!(
        0x009e_bb80,
        combat_coordination::crime_save_size(Ptr<Crime>) -> u16
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_crime_save_size_and_block(e, 0),
        1 => prepare_the_crime_save_size_and_block(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn coordination_activity_has_ended() {
    Diff::new(entry!(0x009f_3c90, combat_coordination::activity_has_ended(Ptr, Ptr) -> bool))
        .family_with_doubles(&engine_typed::ai::AI)
        .goes_by_address(COORDINATION_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_activity_over_and_inside(e, 0),
            1 => prepare_activity_over_and_inside(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn coordination_movement_task_data_handle_mob_message() {
    Diff::new(entry!(
        0x008c_9220,
        combat_coordination::movement_task_data_handle_mob_message(Ptr<MovementTaskData>, Ptr)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_movement_mob_routes_by_actor_state_and_increments_for_each_message(e, 0),
        1 => prepare_movement_mob_routes_by_actor_state_and_increments_for_each_message(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn coordination_count_descendants() {
    Diff::new(entry!(0x0099_5e30, combat_coordination::count_descendants(Ptr, u32) -> u32))
        .family_with_doubles(&engine_typed::ai::AI)
        .goes_by_address(COORDINATION_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_the_nodes_below_are_counted_recursively(e, 0),
            1 => prepare_the_nodes_below_are_counted_recursively(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn coordination_combat_controller_set_move_mode() {
    Diff::new(entry!(
        0x0098_1570,
        combat_coordination::combat_controller_set_move_mode(Ptr<CombatController>, u32)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[4, 1, 2])])
    .max_calls(4096)
    .setup(|e, c| prepare_move_modes_and_forced_sneak(e, c.word(0)))
    .run()
    .assert_same();
}

#[test]
fn coordination_is_inside_activity() {
    Diff::new(entry!(0x009f_3d50, combat_coordination::is_inside_activity(Ptr) -> bool))
        .family_with_doubles(&engine_typed::ai::AI)
        .goes_by_address(COORDINATION_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_activity_over_and_inside(e, 1))
        .run()
        .assert_same();
}

#[test]
fn coordination_ai_task_manager_constructor() {
    Diff::new(entry!(0x008c_9330, combat_coordination::ai_task_manager_constructor(Ptr) -> Ptr))
        .family_with_doubles(&engine_typed::ai::AI)
        .goes_by_address(COORDINATION_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(16 * 4096)
        .setup(|e, _| {
            prepare_manager_constructor_initializes_each_tasklet_and_clears_its_worker_flag(e)
        })
        .run()
        .assert_same();
}

#[test]
fn coordination_combat_group_update_search_area() {
    Diff::new(entry!(
        0x0098_afb0,
        combat_coordination::combat_group_update_search_area(Ptr<CombatGroup>) -> bool
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .translation_calls_plainly(&[0x0098_9010])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_search_area_moves_when_the_radius_or_the_center_changed_enough(e))
    .goes_by_address(&[0x0072_9970])
    .run()
    .assert_same();
}

#[test]
fn coordination_unpack_node_chain() {
    Diff::new(
        entry!(0x0099_6ae0, combat_coordination::unpack_node_chain(Ptr, u32, Ptr, Ptr) -> bool),
    )
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_a_node_chain_becomes_two_arrays_back_to_front(e, 0),
        1 => prepare_a_node_chain_becomes_two_arrays_back_to_front(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn coordination_crime_should_crime_be_removed() {
    Diff::new(entry!(
        0x009e_b8a0,
        combat_coordination::crime_should_crime_be_removed(Ptr<Crime>) -> bool
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    // Calendar::GetDay reads this pure getter in place, as its own differential test does.
    .ignore_calls(&[GLOBAL_VALUE_OF])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_old_unreferenced_or_ignored_crimes_go(e, 0),
        1 => prepare_old_unreferenced_or_ignored_crimes_go(e, 1),
        2 => prepare_old_unreferenced_or_ignored_crimes_go(e, 2),
        3 => prepare_old_unreferenced_or_ignored_crimes_go(e, 3),
        4 => prepare_old_unreferenced_or_ignored_crimes_go(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn coordination_attack_hit_time() {
    Diff::new(entry!(0x0097_feb0, combat_coordination::attack_hit_time(Ptr, u32) -> f32))
        .family_with_doubles(&engine_typed::ai::AI)
        .goes_by_address(COORDINATION_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_power_attack_hit_time(e, 0),
            1 => prepare_power_attack_hit_time(e, 1),
            2 => prepare_power_attack_hit_time(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn coordination_flee_package_save_game() {
    Diff::new(entry!(
        0x009f_2380,
        combat_coordination::flee_package_save_game(Ptr, Ptr)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_new_save_and_load(e))
    .run()
    .assert_same();
}

#[test]
fn coordination_avoidance_save_size() {
    Diff::new(entry!(0x009f_19f0, combat_coordination::avoidance_save_size(Ptr) -> u16))
        .family_with_doubles(&engine_typed::ai::AI)
        .goes_by_address(COORDINATION_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_old_save_size_save_and_load(e, 0))
        .run()
        .assert_same();
}

#[test]
fn coordination_flee_package_get_closest_avoided_ref() {
    Diff::new(entry!(0x009f_1210, combat_coordination::flee_package_get_closest_avoided_ref(Ptr, u32) -> u32))
       .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_closest_avoided_reference(e, 0),
1=>prepare_closest_avoided_reference(e, 1),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn coordination_sand_box_actor_package_data_scan_world() {
    Diff::new(entry!(
        0x009f_54d0,
        combat_coordination::sand_box_actor_package_data_scan_world(Ptr, Ptr)
    ))
    .goes_by_address(&[0x004c_afe0])
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_scan_world_enumerates_and_adds_food_and_wander(e, 0),
        1 => prepare_scan_world_enumerates_and_adds_food_and_wander(e, 1),
        2 => prepare_scan_world_copies_the_centre_from_a_live_point(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn coordination_nearest_other_member() {
    Diff::new(entry!(
        0x0098_cd50,
        combat_coordination::nearest_other_member(Ptr<CombatGroup>, Ptr, Ptr, f32) -> Ptr
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_nearest_other_member_within_a_radius(e))
    .run()
    .assert_same();
}

#[test]
fn coordination_prune_avoidance_spheres() {
    Diff::new(entry!(
        0x009f_1830,
        combat_coordination::prune_avoidance_spheres(Ptr, u32)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_pruning_and_shut_down(e, 0),
        1 => prepare_pruning_and_shut_down(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn coordination_drop_invalid_targets() {
    Diff::new(entry!(
        0x0098_d030,
        combat_coordination::drop_invalid_targets(Ptr<CombatGroup>)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_invalid_targets_are_dropped_and_a_lone_one_is_commented_on(e))
    .run()
    .assert_same();
}

#[test]
fn coordination_save_alarm_package() {
    Diff::new(entry!(
        0x009e_c990,
        combat_coordination::save_alarm_package(Ptr)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_alarm_package_save_size_and_save(e, 1),
        1 => prepare_the_alarm_package_save_size_and_save(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn coordination_resolve_avoidance() {
    Diff::new(entry!(
        0x009f_2220,
        combat_coordination::resolve_avoidance(Ptr)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_load_fix_up_resolves_or_drops(e))
    .run()
    .assert_same();
}

#[test]
fn coordination_combat_state_find_los_location() {
    Diff::new(entry!(
        0x0099_f480,
        combat_coordination::combat_state_find_los_location(
            Ptr<CombatState>,
            Ptr<CombatLocation>,
            u32,
        ) -> bool
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .translation_calls_plainly(&[0x0099_7400, 0x0099_8980])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_find_los_location_branches(e, 0),
        1 => prepare_find_los_location_branches(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn coordination_resolve_sandbox_location() {
    Diff::new(entry!(
        0x009f_3af0,
        combat_coordination::resolve_sandbox_location(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(&[0x0056_9b80])
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_location_from_the_package_location(e, 0),
        1 => prepare_location_from_the_package_location(e, 1),
        2 => prepare_location_from_the_package_location(e, 2),
        3 => prepare_location_from_the_package_location(e, 3),
        4 => prepare_location_from_the_package_location(e, 4),
        5 => prepare_location_from_the_package_location(e, 5),
        6 => prepare_location_from_the_package_location(e, 6),
        7 => prepare_location_from_the_package_location(e, 7),
        8 => prepare_location_from_the_package_location(e, 8),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn coordination_crime_save_game() {
    Diff::new(entry!(
        0x009e_bfe0,
        combat_coordination::crime_save_game(Ptr<Crime>, u32)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_crime_save_and_load_game(e, 0))
    .run()
    .assert_same();
}

#[test]
fn coordination_save_crime() {
    Diff::new(entry!(
        0x009e_bca0,
        combat_coordination::save_crime(Ptr<Crime>)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_the_crime_save_size_and_block(e, 2))
    .run()
    .assert_same();
}

#[test]
fn coordination_sand_box_actor_package_data_load_game() {
    Diff::new(entry!(
        0x009f_5ca0,
        combat_coordination::sand_box_actor_package_data_load_game(Ptr, Ptr)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_sandbox_load_loads_every_field_and_choice(e))
    .run()
    .assert_same();
}

#[test]
fn coordination_resolve_crime_references() {
    Diff::new(entry!(
        0x009e_c400,
        combat_coordination::resolve_crime_references(Ptr<Crime>, u32)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_load_fix_up_resolves_and_drops_ids(e, 0),
        1 => prepare_the_load_fix_up_resolves_and_drops_ids(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn coordination_scale_attack_movement() {
    Diff::new(entry!(
        0x0097_fd80,
        combat_coordination::scale_attack_movement(Ptr, u32, Ptr<NiPoint3>) -> bool
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_power_attack_movement_scales_the_vector(e, 0),
        1 => prepare_power_attack_movement_scales_the_vector(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn coordination_combat_group_find_search_location() {
    Diff::new(entry!(
        0x0098_bc00,
        combat_coordination::combat_group_find_search_location(
            Ptr<CombatGroup>,
            Ptr,
            u8,
            Ptr,
        ) -> Ptr
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_best_search_location_for_an_actor(e))
    .run()
    .assert_same();
}

#[test]
fn coordination_crime_load_game() {
    Diff::new(entry!(
        0x009e_c1a0,
        combat_coordination::crime_load_game(Ptr<Crime>, u32)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_crime_save_and_load_game(e, 1))
    .run()
    .assert_same();
}

#[test]
fn coordination_sand_box_actor_package_data_save_game() {
    Diff::new(entry!(
        0x009f_5a60,
        combat_coordination::sand_box_actor_package_data_save_game(Ptr, Ptr)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_save_game_writes_every_field_and_choice(e),
        1 => prepare_save_game_time_since_the_previous_target(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn coordination_run_group_strategy() {
    Diff::new(entry!(
        0x0098_d1a0,
        combat_coordination::run_group_strategy(Ptr<CombatGroup>)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_strategy_is_chosen_and_run(e))
    .run()
    .assert_same();
}

#[test]
fn coordination_refresh_cluster_centers() {
    Diff::new(entry!(
        0x0098_dc40,
        combat_coordination::refresh_cluster_centers(Ptr<CombatGroup>)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_centres_of_clusters_are_recomputed_from_their_members(e))
    .run()
    .assert_same();
}

#[test]
fn coordination_detection_task_data_handle_mob_message() {
    Diff::new(entry!(
        0x008c_84c0,
        combat_coordination::detection_task_data_handle_mob_message(Ptr<DetectionTaskData>, Ptr)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_detection_mob_message_with_no_mob_only_draws_the_delay(e))
    .run()
    .assert_same();
}

#[test]
fn coordination_ai_task_manager_process_parallel() {
    Diff::new(entry!(
        0x008c_a070,
        combat_coordination::ai_task_manager_process_parallel(Ptr)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_parallel_process_handles_only_the_tasklets_the_first_pass_skipped(e),
        1 => prepare_parallel_process_with_threads_queues_both_and_releases_worker_two(e),
        2 => prepare_parallel_process_needs_the_setting_a_tasklet_and_actors(e, 0),
        3 => prepare_parallel_process_needs_the_setting_a_tasklet_and_actors(e, 1),
        4 => prepare_parallel_process_needs_the_setting_a_tasklet_and_actors(e, 2),
        5 => prepare_parallel_process_needs_the_setting_a_tasklet_and_actors(e, 3),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn coordination_package_update_task_data_handle_mob_message() {
    Diff::new(entry!(
        0x008c_8be0,
        combat_coordination::package_update_task_data_handle_mob_message(
            Ptr<PackageUpdateTaskData>,
            Ptr,
        )
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_package_mob_message_without_a_follower_owner_does_no_cleanup(e))
    .run()
    .assert_same();
}

#[test]
fn coordination_combat_group_find_search_door() {
    Diff::new(entry!(
        0x0098_c3d0,
        combat_coordination::combat_group_find_search_door(Ptr<CombatGroup>, Ptr, f32, u8) -> Ptr
    ))
    .goes_by_address(&[0x0056_8e50])
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_nearest_search_door_of_an_actor(e))
    .run()
    .assert_same();
}

#[test]
fn coordination_add_avoidance_sphere() {
    Diff::new(entry!(0x009f_1440, combat_coordination::add_avoidance_sphere(Ptr) -> u32))
        .family_with_doubles(&engine_typed::ai::AI)
        .goes_by_address(COORDINATION_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_avoid_spheres(e))
        .run()
        .assert_same();
}

#[test]
fn coordination_crime_destructor() {
    Diff::new(entry!(
        0x009e_b660,
        combat_coordination::crime_destructor(Ptr<Crime>)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_destructor_cleans_up_only_with_its_owner(e, 0),
        1 => prepare_the_destructor_cleans_up_only_with_its_owner(e, 1),
        2 => prepare_the_destructor_cleans_up_only_with_its_owner(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn coordination_queue_path_checks() {
    Diff::new(entry!(
        0x009a_1400,
        combat_coordination::queue_path_checks(Ptr<CombatState>, u32) -> bool
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_queue_path_checks_queues_path_checks(e))
    .run()
    .assert_same();
}

#[test]
fn coordination_select_next_activity() {
    Diff::new(entry!(
        0x009f_3e80,
        combat_coordination::select_next_activity(Ptr)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .goes_by_address(&[ACTIVITY_TIMES])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_next_activity_takes_the_least_wait(e, 0),
        1 => prepare_next_activity_takes_the_least_wait(e, 1),
        2 => prepare_next_activity_takes_the_least_wait(e, 2),
        3 => prepare_next_activity_takes_the_least_wait(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn coordination_flee_package_flee_package() {
    Diff::new(entry!(0x009f_0e00, combat_coordination::flee_package_flee_package(Ptr, u32, u32, u32) -> Ptr))
       .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)

       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2,3])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_constructor_with_and_without_a_reference_variant_0(e),
1=>prepare_constructor_with_and_without_a_reference_variant_1(e),
2=>prepare_constructor_with_and_without_a_reference_variant_2(e),
3=>prepare_constructor_with_and_without_a_reference_variant_3(e),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn coordination_search_for_goal() {
    Diff::new(entry!(0x0099_6860, combat_coordination::search_for_goal(Ptr) -> u32))
        .family_with_doubles(&engine_typed::ai::AI)
        .goes_by_address(COORDINATION_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_the_search_finds_a_goal_and_keeps_the_best_node(e, 0),
            1 => prepare_the_search_finds_a_goal_and_keeps_the_best_node(e, 1),
            2 => prepare_the_search_finds_a_goal_and_keeps_the_best_node(e, 2),
            3 => prepare_the_search_finds_a_goal_and_keeps_the_best_node(e, 3),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn coordination_flee_package_load_game() {
    Diff::new(entry!(
        0x009f_1e80,
        combat_coordination::flee_package_load_game(Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_old_save_size_save_and_load(e, 2))
    .run()
    .assert_same();
}

#[test]
fn coordination_begin_group_search() {
    Diff::new(entry!(
        0x0098_add0,
        combat_coordination::begin_group_search(Ptr<CombatGroup>)
    ))
    .goes_by_address(&[0x006b_f670, 0x006b_fd40])
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_starting_a_search_sets_up_the_state(e))
    .goes_by_address(&[0x0072_9970])
    .run()
    .assert_same();
}

#[test]
fn coordination_combat_state_update_threat_ratio() {
    Diff::new(entry!(
        0x009a_1060,
        combat_coordination::combat_state_update_threat_ratio(Ptr<CombatState>)
    ))
    .goes_by_address(&[0x0043_5e00])
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_update_threat_ratio_branches(e, 0),
        1 => prepare_update_threat_ratio_branches(e, 1),
        2 => prepare_update_threat_ratio_branches(e, 2),
        3 => prepare_update_threat_ratio_branches(e, 3),
        4 => prepare_update_threat_ratio_branches(e, 4),
        5 => prepare_update_threat_ratio_branches(e, 5),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn coordination_sand_box_actor_package_data_should_pick_new_procedure() {
    Diff::new(entry!(0x009f_43c0, combat_coordination::sand_box_actor_package_data_should_pick_new_procedure(Ptr, Ptr) -> bool))
       .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2,3,4,5,6,7,8,9,10])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_should_pick_new_procedure_branches(e, 0),
1=>prepare_should_pick_new_procedure_branches(e, 1),
2=>prepare_should_pick_new_procedure_branches(e, 2),
3=>prepare_should_pick_new_procedure_branches(e, 3),
4=>prepare_should_pick_new_procedure_branches(e, 4),
5=>prepare_should_pick_new_procedure_branches(e, 5),
6=>prepare_should_pick_new_procedure_branches(e, 6),
7=>prepare_should_pick_new_procedure_branches(e, 7),
8=>prepare_should_pick_new_procedure_branches(e, 8),
9=>prepare_should_pick_new_procedure_branches(e, 9),
10=>prepare_should_pick_new_procedure_branches(e, 10),
_=>unreachable!(),
})
       .goes_by_address(&[0x0056_7f80])
       .run().assert_same();
}

#[test]
fn coordination_alarm_package_load_game() {
    Diff::new(entry!(
        0x009e_cbe0,
        combat_coordination::alarm_package_load_game(Ptr)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_alarm_package_load_game_checks_its_block(e, 0),
        1 => prepare_the_alarm_package_load_game_checks_its_block(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn coordination_display_planner_state() {
    Diff::new(entry!(
        0x0099_5aa0,
        combat_coordination::display_planner_state(Ptr)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_the_debug_window_lists_states_plan_and_planner(e))
    .run()
    .assert_same();
}

#[test]
fn coordination_move_to_sandbox_location() {
    Diff::new(
        entry!(0x009f_56b0, combat_coordination::move_to_sandbox_location(Ptr, Ptr, f32) -> bool),
    )
    .goes_by_address(&[0x0057_5d70])
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(&[GET_PROCEDURE_DURATION])
    .goes_by_address(COORDINATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_move_to_location_with_the_right_distance(e, 0),
        1 => prepare_move_to_location_with_the_right_distance(e, 1),
        2 => prepare_move_to_location_with_the_right_distance(e, 2),
        3 => prepare_move_to_location_with_the_right_distance(e, 3),
        4 => prepare_move_to_location_with_the_right_distance(e, 4),
        5 => prepare_move_to_location_with_the_right_distance(e, 5),
        6 => prepare_move_to_location_with_the_right_distance(e, 6),
        7 => prepare_moving_works_out_the_duration_only_when_the_change_time_starts(e, 0),
        8 => prepare_moving_works_out_the_duration_only_when_the_change_time_starts(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn coordination_display_search_tree() {
    Diff::new(entry!(
        0x0099_5ef0,
        combat_coordination::display_search_tree(Ptr, u32, Ptr)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_the_search_tree_goes_into_the_window(e))
    .run()
    .assert_same();
}

#[test]
fn coordination_save_avoidance() {
    Diff::new(entry!(
        0x009f_1b70,
        combat_coordination::save_avoidance(Ptr)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_old_save_size_save_and_load(e, 1))
    .run()
    .assert_same();
}

#[test]
fn coordination_scan_activity_reference() {
    Diff::new(entry!(0x009f_5070, combat_coordination::scan_activity_reference(Ptr, Ptr) -> bool))
        .family_with_doubles(&engine_typed::ai::AI)
        .goes_by_address(COORDINATION_CALLS)
        .inputs(&[Input::Of(&[
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22,
        ])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_scan_callback_skips_no_reference(e),
            1 => prepare_scan_callback_adds_food_dialogue_idle_and_furniture(e, 0),
            2 => prepare_scan_callback_adds_food_dialogue_idle_and_furniture(e, 1),
            3 => prepare_scan_callback_adds_food_dialogue_idle_and_furniture(e, 2),
            4 => prepare_scan_callback_adds_food_dialogue_idle_and_furniture(e, 3),
            5 => prepare_scan_callback_adds_food_dialogue_idle_and_furniture(e, 4),
            6 => prepare_scan_callback_adds_food_dialogue_idle_and_furniture(e, 5),
            7 => prepare_scan_callback_adds_food_dialogue_idle_and_furniture(e, 6),
            8 => prepare_scan_callback_adds_food_dialogue_idle_and_furniture(e, 7),
            9 => prepare_scan_callback_skips_flagged_references_and_other_types(e, 0),
            10 => prepare_scan_callback_skips_flagged_references_and_other_types(e, 1),
            11 => prepare_scan_callback_skips_flagged_references_and_other_types(e, 2),
            12 => prepare_scan_callback_skips_flagged_references_and_other_types(e, 3),
            13 => prepare_scan_callback_skips_flagged_references_and_other_types(e, 4),
            14 => prepare_scan_callback_skips_flagged_references_and_other_types(e, 5),
            15 => prepare_g92_seam_decides_the_skip_variant_0(e),
            16 => prepare_g92_seam_decides_the_skip_variant_1(e),
            17 => prepare_g92_seam_decides_the_skip_variant_2(e),
            18 => prepare_g92_seam_decides_the_skip_variant_3(e),
            19 => prepare_g92_seam_decides_the_skip_variant_4(e),
            20 => prepare_g92_seam_decides_the_skip_variant_5(e),
            21 => prepare_g92_seam_not_asked_for_no_reference_variant_0(e),
            22 => prepare_g92_seam_not_asked_for_no_reference_variant_1(e),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x00c5_4400])
        .run()
        .assert_same();
}

#[test]
fn coordination_sand_box_actor_package_data_init_load_game() {
    Diff::new(entry!(
        0x009f_5ea0,
        combat_coordination::sand_box_actor_package_data_init_load_game(Ptr, Ptr)
    ))
    .goes_by_address(&[0x0056_8150])
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_sandbox_load_drops_target_less_choices_and_resets(e),
        1 => prepare_sandbox_load_keeps_a_target_with_a_free_marker(e, 0),
        2 => prepare_sandbox_load_keeps_a_target_with_a_free_marker(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0056_8260])
    .run()
    .assert_same();
}

#[test]
fn coordination_combat_state_find_best_flee_location() {
    Diff::new(entry!(
        0x0099_ebe0,
        combat_coordination::combat_state_find_best_flee_location(
            Ptr<CombatState>,
            u32,
            Ptr<CombatLocation>,
            u32,
        ) -> bool
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .translation_calls_plainly(&[0x0099_7400, 0x0099_b8e0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_find_best_flee_location_branches(e))
    .run()
    .assert_same();
}

#[test]
fn coordination_ai_task_manager_process() {
    Diff::new(entry!(
        0x008c_94e0,
        combat_coordination::ai_task_manager_process(Ptr)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_manager_process_clears_start_flag_and_runs_final_setting_branch(e),
        1 => prepare_manager_process_queues_every_tasklet_and_runs_them_here_without_threads(e),
        2 => prepare_manager_process_skips_disabled_tasklets(e),
        3 => prepare_manager_process_hands_the_tasklets_to_the_workers_with_threads(e),
        4 => prepare_manager_process_does_nothing_for_an_empty_actor_list_or_without_the_flag(e, 0),
        5 => prepare_manager_process_does_nothing_for_an_empty_actor_list_or_without_the_flag(e, 1),
        6 => prepare_manager_process_creates_three_workers_once(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00aa_6360, 0x00aa_6430, 0x00aa_6550, 0x00aa_6540])
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn coordination_update_group_search() {
    Diff::new(entry!(
        0x0098_a580,
        combat_coordination::update_group_search(Ptr<CombatGroup>)
    ))
    .goes_by_address(&[0x0091_0b10])
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .translation_calls_plainly(&[0x0098_5bb0, 0x0098_9010, 0x0098_b070])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_search_update_resets_or_starts_the_search(e),
        1 => prepare_search_update_starts_a_search_when_every_target_is_old_enough(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn coordination_combat_group_save_game() {
    Diff::new(entry!(
        0x0098_de90,
        combat_coordination::combat_group_save_game(Ptr<CombatGroup>, Ptr)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .translation_calls_plainly(&[0x0098_56e0, 0x0098_59c0])
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_save_game_writes_the_group_in_order(e))
    .run()
    .assert_same();
}

#[test]
fn coordination_record_better_equipment() {
    Diff::new(entry!(
        0x0099_f6d0,
        combat_coordination::record_better_equipment(Ptr<CombatState>) -> bool
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_record_better_equipment_records_a_better_weapon(e, 0),
        1 => prepare_record_better_equipment_records_a_better_weapon(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0064_6060])
    .run()
    .assert_same();
}

#[test]
fn coordination_combat_planner_get_node_connections() {
    Diff::new(entry!(0x0099_50c0, combat_coordination::combat_planner_get_node_connections(Ptr, Ptr, Ptr) -> bool))
       .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_a_step_that_applies_connects_through_a_new_entry(e, 0),
1=>prepare_a_step_that_applies_connects_through_a_new_entry(e, 1),
2=>prepare_a_step_that_applies_connects_through_a_new_entry(e, 2),
3=>prepare_a_goal_without_an_applying_step_empties_the_result(e, 0),
4=>prepare_a_goal_without_an_applying_step_empties_the_result(e, 1),
5=>prepare_a_goal_without_an_applying_step_empties_the_result(e, 2),
6=>prepare_a_goal_without_an_applying_step_empties_the_result(e, 3),
7=>prepare_the_new_state_takes_effects_and_unmet_goals(e),
8=>prepare_h16_seam_decides_the_applicable_test_variant_0(e, 0),
9=>prepare_h16_seam_decides_the_applicable_test_variant_0(e, 1),
10=>prepare_h16_seam_decides_the_applicable_test_variant_0(e, 2),
11=>prepare_h16_seam_decides_the_applicable_test_variant_0(e, 3),
12=>prepare_h16_seam_decides_the_applicable_test_variant_1(e, 0),
13=>prepare_h16_seam_decides_the_applicable_test_variant_1(e, 1),
14=>prepare_h16_seam_decides_the_applicable_test_variant_1(e, 2),
15=>prepare_h16_seam_decides_the_applicable_test_variant_1(e, 3),
16=>prepare_h16_seam_decides_the_applicable_test_variant_2(e, 0),
17=>prepare_h16_seam_decides_the_applicable_test_variant_2(e, 1),
18=>prepare_h16_seam_decides_the_applicable_test_variant_2(e, 2),
19=>prepare_h16_seam_decides_the_applicable_test_variant_2(e, 3),
20=>prepare_h16_seam_decides_the_applicable_test_variant_3(e, 0),
21=>prepare_h16_seam_decides_the_applicable_test_variant_3(e, 1),
22=>prepare_h16_seam_decides_the_applicable_test_variant_3(e, 2),
23=>prepare_h16_seam_decides_the_applicable_test_variant_3(e, 3),
_=>unreachable!(),
})
       .goes_by_address(&[0x0062_d990])
.run().assert_same();
}

#[test]
fn coordination_cluster_group_members() {
    Diff::new(entry!(
        0x0098_d2c0,
        combat_coordination::cluster_group_members(Ptr<CombatGroup>)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .translation_calls_plainly(&[0x0098_9010])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_nearby_members_form_a_cluster(e))
    .run()
    .assert_same();
}

#[test]
fn coordination_choose_scored_procedure() {
    Diff::new(entry!(
        0x009f_4700,
        combat_coordination::choose_scored_procedure(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(&[0x0056_8150, 0x0057_5d70])
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(&[GET_PROCEDURE_DURATION, ACTIVITY_TIMES])
    .goes_by_address(COORDINATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_pick_procedure_draws_a_scored_choice(e),
        1 => prepare_pick_procedure_without_any_score_resets(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00aa_5230])
    .goes_by_address(&[0x0056_8260])
    .run()
    .assert_same();
}

const fn planner_address(offset: u32) -> u32 {
    0x0f00_0000 + offset
}
const fn fake(slot: u32) -> u32 {
    0x7000_0000 + slot
}
thread_local! {
    static G92_ASKED: std::cell::RefCell<Vec<Vec<u32>>> = const { std::cell::RefCell::new(Vec::new()) };
    static G92_ANSWER: std::cell::Cell<Option<u32>> = const { std::cell::Cell::new(None) };
}

fn at_g92(_: &mut Engine, a: &[u32]) -> Option<u32> {
    G92_ASKED.with(|s| s.borrow_mut().push(a.to_vec()));
    G92_ANSWER.with(|c| c.get())
}
thread_local! {

    static H16: std::cell::RefCell<(Vec<Vec<u32>>, Option<u32>)> =
        const { std::cell::RefCell::new((Vec::new(), None)) };
}

fn at_h16(_: &mut Engine, a: &[u32]) -> Option<u32> {
    H16.with(|s| {
        let mut s = s.borrow_mut();
        s.0.push(a.to_vec());
        s.1
    })
}

#[test]
fn group_collect_search_doors() {
    Diff::new(entry!(
        0x0098_b8c0,
        engine_typed::ai::group::build_doors(Ptr)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        search_start_engine(e);
        let group = search_start_group(e);
        e.mem.set_f32(group.addr() + 0x10c, 10.0);
        let distance: f64 = if c.word(0) == 0 { 0.0 } else { 1.0e8 };
        e.register_double(WORLD_LOCATION_DISTANCE, move |_, _| distance.into_ret());
        let buffer = e.mem.alloc(32);
        let duplicate = c.word(1) != 0;
        e.register_double(POINTER_ARRAY_CONSTRUCT, move |e, a| {
            e.mem.set_u32(a[0] + 4, buffer);
            e.mem.set_u32(a[0] + 8, 0);
            a[0].into_ret()
        });
        e.register_double(COLLECT_TELEPORT_DOORS, move |e, a| {
            let n = e.mem.u32(a[3] + 8);
            let reference = 0x4000 + 4 * n;
            e.mem.set_u32(buffer + 4 * n, reference);
            if duplicate {
                e.mem.set_u32(buffer + 4 * n + 4, reference);
            }
            e.mem.set_u32(a[3] + 8, n + 1 + u32::from(duplicate));
            1u32.into_ret()
        });
        e.register_double(0x0056_8e50, |_, _| 0u32.into_ret());
        vec![group.addr()]
    })
    .goes_by_address(&[0x0072_9970, 0x0042_fb60, 0x0056_8e50])
    .run()
    .assert_same();
}

#[test]
fn group_visits_search_locations() {
    Diff::new(entry!(
        0x0098_bd70,
        engine_typed::ai::group::visit_search_locations(Ptr, Ptr)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 2, 99])])
    .setup(|e, c| {
        search_start_engine(e);
        let group = search_start_group(e);
        e.mem.set_f32(0x0101_622c, 0.25);
        e.mem.set_f32(0x011c_f684, 4.0);
        e.mem.set_f32(0x011c_f688, 4.0);
        put_locations(
            e,
            group,
            &[
                ([1.0, 2.0, 3.0], 0, 55.0, c.word(1)),
                ([0.0; 3], 0, 10.0, 0),
            ],
        );
        let distance = [0.0f64, 16.0, 17.0, f64::NAN][c.word(0) as usize];
        e.register_double(0x0052_7ac0, move |_, _| distance.into_ret());
        vec![group.addr(), e.mem.alloc(16)]
    })
    .goes_by_address(&[0x0041_6870])
    .run()
    .assert_same();
}

#[test]
fn group_rebuilds_search_locations() {
    Diff::new(entry!(
        0x0098_c0d0,
        engine_typed::ai::group::rebuild_locations(Ptr)
    ))
    .family_with_doubles(&engine_typed::ai::AI)
    .goes_by_address(COORDINATION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        search_start_engine(e);
        let group = search_start_group(e);
        let target = target_entry(e, group, 0);
        let stamp = [0.0f32, 80.0, 100.0, 65.0][c.word(0) as usize];
        e.mem.set_f32(target.addr() + 0x58, stamp);
        e.mem.set_u32(target.addr() + 0x14, c.word(1));
        put_locations(
            e,
            group,
            &[
                ([1.0; 3], 0, 1.0, 0),
                ([2.0; 3], 0, -1.0, 0),
                ([3.0; 3], 0, 5.0, 2),
            ],
        );
        vec![group.addr()]
    })
    .goes_by_address(&[0x006b_fd40, 0x006b_f670, 0x0097_ede0, 0x0043_a3c0])
    .run()
    .assert_same();
}
