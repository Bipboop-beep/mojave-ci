use combat_decisions::{CombatController, ModifierList};
use engine_core::abi::RetVal;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::ai::combat_coordination::CombatState;

use engine_core::{args, entry, Engine, Ptr, Ret};
use engine_typed::ai::combat_decisions;

use std::{cell::RefCell, rc::Rc};
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const ACTION_TABLE: u32 = 0x011f_1420;
const ACTOR_CLEAR_LOOK_AT_TARGET: u32 = 0x008b_3d30;
const ACTOR_GET_BLOCKED: u32 = 0x0089_4d60;
const ACTOR_MAP_VTABLE: u32 = 0x0108_db2c;
const ACTOR_PROCESS: u32 = 0x008d_8520;
const ACTOR_SET_BLOCK: u32 = 0x0089_4cc0;
const ACTOR_SET_IRON_SIGHTS: u32 = 0x008b_b650;
const ACTOR_SET_LOOK_AT_TARGET: u32 = 0x008b_3cd0;
const ACTOR_STOP_MOVING: u32 = 0x008b_3ab0;
const ACTOR_VALUE_INFO: u32 = 0x0066_e920;
const ADD_MODIFIER: u32 = 0x0093_7380;
const AFTER_TARGET_CHANGE: u32 = 0x0097_f200;
const ALLOCATE_SLOT: u32 = 0x0670_0004;
const ARRAY_ADD: u32 = 0x007c_b2e0;
const ARRAY_ELEMENT: u32 = 0x006a_7ad0;
const ARRAY_FREE_BUFFER: u32 = 0x006a_8500;
const ARRAY_REMOVE: u32 = 0x009a_4320;
const ARRAY_SET_AT_GROW: u32 = 0x0047_0000;
const ARRAY_SIZE: u32 = 0x0044_ddc0;
const ARRAY_VTABLE: u32 = 0x0109_3980;
const BOOL_SETTING_VALUE: u32 = 0x0040_8d60;
const BUCKETS_ALLOCATE: u32 = 0x00aa_1070;
const BUILD_FAST_SLOTS: u32 = 0x0093_7fd0;
const COMBAT_DIALOGUE_MANAGER: u32 = 0x011f_1708;
const COMBAT_MANAGER: u32 = 0x011f_1958;
const COMBAT_TIMER_START: u32 = 0x008d_7f40;
const CONTROLLER_ATTACKER: u32 = 0x0097_ae90;
const CONTROLLER_CONSTRUCT: u32 = 0x0097_d3a0;
const CONTROLLER_COUNT: u32 = 0x011f_1590;
const CONTROLLER_GROUP: u32 = 0x004f_b070;
const CONTROLLER_TARGET: u32 = 0x0040_30b0;
const CONVERSATION_CONSTRUCTOR: u32 = 0x0083_b830;
const CONVERSATION_ITEM_INDEX: u32 = 0x0083_ba50;
const CONVERSATION_SAVE_GAME: u32 = 0x0083_c270;
const CONVERSATION_TIMER: u32 = 0x88;
const COVER_MIN_DISTANCE_SQUARED_DOUBLE: u32 = 0x0106_cd60;
const CURRENT_TIME: u32 = 0x0043_5dd0;
const GET_CURRENT_TIME: u32 = 0x0045_7fe0;
const DEBUG_PRINT: u32 = 0x005b_5e40;
const DEFAULT_HEIGHT: u32 = 0x0101_e704;
const DEFAULT_PACKAGE_DISTANCE: u32 = 0x0101_8f5c;
const DEFAULT_SNEAK_HEIGHT: u32 = 0x0101_e6ec;
const DELETE_ALL_MODIFIERS: u32 = 0x0093_70b0;
const DIALOGUE_PACKAGE_SAVE_GAME: u32 = 0x0067_97c0;
const DIALOGUE_SAVE_DATA: u32 = 0x0086_5e50;
const DIALOGUE_SAVE_FORM_ID: u32 = 0x0086_5df0;
const EIGHT_DOUBLE: u32 = 0x0102_40b0;
const ELAPSED_LIMIT: u32 = 0x0101_7b70;
const ELEMENT_TARGET: u32 = 0x0090_52c0;
const ERROR: u32 = 0x0040_fbe0;
const FAST_KIND: u8 = 5;
const FAST_MODIFIERS_COPY: u32 = 0x0093_7e10;
const FAST_SLOT: u32 = 1;
const FAST_SLOT_COUNT: u32 = 0x011e_0750;
const FAST_SLOT_INDEX: u32 = 0x011e_0618;
const FAST_SLOT_REMOVE: u32 = 0x0093_8060;
const FILL_BYTES: u32 = 0x0040_3d30;
const FIXED_BLOCK: u32 = 0x0e00_0000;
const FORM_FLAG_20: u32 = 0x0044_0d80;
const FORM_FOR_ID: u32 = 0x0048_39c0;
const FORM_LOAD_GAME_DATA_OLD: u32 = 0x0048_4d00;
const FORM_SAVE_GAME_DATA_OLD: u32 = 0x0048_4ce0;
const FOUR_THOUSAND_NINETY_SIX_DOUBLE: u32 = 0x0101_7a10;
const FREE_SLOT: u32 = 0x0670_0008;
const GET_WORLD_LOCATION: u32 = 0x0057_5650;
const GROUP_ADD_MEMBER: u32 = 0x0098_67d0;
const GROUP_ADD_TARGET: u32 = 0x0098_6410;
const GROUP_CHOOSE_TARGET: u32 = 0x0098_6c60;
const GROUP_CONSTRUCT: u32 = 0x0098_5d10;
const GROUP_COUNT: u32 = 0x0065_8930;
const GROUP_INCREMENT_ATTACKER_COUNT: u32 = 0x0098_74b0;
const GROUP_IS_TARGET: u32 = 0x0098_65b0;
const GROUP_MEMBER: u32 = 0x0090_3600;
const GROUP_MEMBER_COUNT: u32 = 0x0099_0890;
const GROUP_NUMBER: u32 = 0x0055_9450;
const GROUP_SET_INDEX: u32 = 0x0053_7e90;
const GROUP_SLOT: u32 = 0x0087_7a30;
const GROUP_TIME_STAMP: u32 = 0x0098_9090;
const HALF: u32 = 0x0101_6248;
const HUNDRED: u32 = 0x0101_6410;
const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
const HUNDRED_TWENTY_DOUBLE: u32 = 0x0107_18b8;
const ITEM_BY_INDEX: u32 = 0x0083_bac0;
const ITEM_RESPONSE_INDEX: u32 = 0x0083_c900;
const LAST_PATH_REQUEST_TIME: u32 = 0x80;
const LIST_ADD: u32 = 0x005a_e3d0;
const LIST_COUNT: u32 = 0x005a_e380;
const LIST_REMOVE: u32 = 0x0090_5330;
const LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
const LOADED_FORM: u32 = 0x004f_d3c0;
const LOAD_BYTES: u32 = 0x0086_4980;
const LOAD_FORM_ID: u32 = 0x0086_48a0;
const LOAD_FORM_ID_INTO: u32 = 0x0086_48e0;
const LOAD_NUMERIC_ID: u32 = 0x0048_4d40;
const LOAD_VARIABLE_SIZED_VALUE: u32 = 0x0086_4a60;
const LOCATION_TARGET_DISTANCE_SETTING: u32 = 0x011c_f0d8;
const LOOK_AHEAD_SETTING: u32 = 0x011c_e3fc;
const LOS_SEARCH_LIMIT: u32 = 0x0108_e060;
const MAP_FIRST_POSITION: u32 = 0x004b_9ba0;
const MAP_REMOVE_ALL: u32 = 0x0043_8af0;
const MAP_VTABLE: u32 = 0x0e01_0000;
const FLOAT_MAX: u32 = 0x0040_4010;
const MAX_FLOAT: u32 = 0x0108_df70;
const MINUS_ONE: u32 = 0x0101_2054;
const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
const FLOAT_MIN: u32 = 0x0040_ebd0;
const MODIFIER_COPY: u32 = 0x0093_6fd0;
const MODIFIER_SET_VALUE: u32 = 0x004f_5d90;
const MOVE_COUNT: u32 = 0x0042_f5a0;
const N025_EXPIRED: u32 = 1;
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
    0x0057_5610,
    0x0057_5650,
    0x0057_5ca0,
    0x0057_85e0,
    0x0058_6150,
    0x0058_9850,
    0x005a_00a0,
    0x005a_4320,
    0x005c_3420,
    0x005d_43c0,
    0x005d_c960,
    0x005e_04c0,
    0x005e_04f0,
    0x005f_9b50,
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
    0x007c_b2e0,
    0x0081_9a50,
    0x0082_5c00,
    0x0084_4160,
    0x0084_5460,
    0x0084_54f0,
    0x0084_b5c0,
    0x0084_e3a0,
    0x0086_48a0,
    0x0086_48e0,
    0x0086_4980,
    0x0086_4a60,
    0x0086_5db0,
    0x0086_5df0,
    0x0086_5e50,
    0x0086_5f60,
    0x0088_c600,
    0x008a_0b10,
    0x008a_1710,
    0x008a_6650,
    0x008a_cbe0,
    0x008b_06d0,
    0x008b_3880,
    0x008b_38d0,
    0x008b_c9d0,
    0x008b_e1b0,
    0x008b_e600,
    0x008d_8520,
    0x008d_8660,
    0x008d_f900,
    0x008e_eaa0,
    0x0090_3600,
    0x0090_52c0,
    0x0090_57d0,
    0x0092_3000,
    0x0093_e510,
    0x0096_11e0,
    0x0096_8630,
    0x0096_a2d0,
    0x0097_ae90,
    0x0097_ede0,
    0x0097_ee60,
    0x0097_ee90,
    0x0097_f200,
    0x0097_fd40,
    0x0098_0070,
    0x0098_1340,
    0x0098_1420,
    0x0098_2c20,
    0x0098_2ca0,
    0x0098_35d0,
    0x0098_3720,
    0x0098_6a80,
    0x0098_9140,
    0x0098_9700,
    0x0098_cb30,
    0x0098_cc20,
    0x0098_f1f0,
    0x0099_0890,
    0x0099_2530,
    0x0099_28c0,
    0x0099_5890,
    0x009a_0240,
    0x009a_0260,
    0x009a_0510,
    0x009a_05b0,
    0x009a_3950,
    0x009a_3a80,
    0x009a_3c50,
    0x009a_3d00,
    0x009a_5670,
    0x009a_5eb0,
    0x009a_5f20,
    0x009a_5f90,
    0x009a_5ff0,
    0x009a_68b0,
    0x009a_69c0,
    0x009a_7940,
    0x009a_7fa0,
    0x009a_93e0,
    0x009a_9630,
    0x00aa_13e0,
    0x00ec_43fb,
    // Callees of this file's older functions that the batch n025_calls directly.
    0x00aa_6060,
    0x0098_9010,
    0x006a_7af0,
    0x0042_fc00,
    0x0072_6bf0,
];
const N025_SLOTS: u32 = 0x0300_0000;
const N025_VTABLE: u32 = 0x0200_0000;
const NEXT_NODE: u32 = 0x0072_6070;
const NINE_TENTHS_DOUBLE: u32 = 0x0106_b9e8;
const NODE_ITEM_ADDRESS: u32 = 0x0068_15c0;
const COMBAT_MANAGER_POINTER: u32 = 0x011d_df38;
const OBJECT_TEST: u32 = 0x0042_ce10;
const ONE_AND_A_HALF_DOUBLE: u32 = 0x0101_6ff0;
const ONE_DOUBLE: u32 = 0x0101_2070;
const ONE_TENTH: u32 = 0x0101_ffa0;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const OPERATOR_NEW: u32 = 0x0040_1000;
const OUT_OF_RANGE_DIVISOR_DOUBLE: u32 = 0x0102_f078;
const PACKAGE_DATA: u32 = 0x0067_1d10;
const PACKAGE_INIT_LOAD_GAME: u32 = 0x0067_9a90;
const PACKAGE_LOAD_GAME: u32 = 0x0067_9340;
const PACKAGE_LOAD_GAME_OV2: u32 = 0x0067_98c0;
const PACKAGE_LOCATION: u32 = 0x0055_b980;
const PACKAGE_QUERY: u32 = 0x0067_a700;
const PACKAGE_SAVE: u32 = 0x0067_9120;
const PACKAGE_SAVE_SIZE: u32 = 0x0067_8fd0;
const SET_PACKAGE_STATE: u32 = 0x0067_a720;
const SET_ACTOR_PACKAGE: u32 = 0x0089_8200;
const PACKAGE_STEP: u32 = 0x0067_96c0;
const PACKAGE_UPDATE: u32 = 0x0045_34f0;
const PICKUP_TARGET_NEAR_DOUBLE: u32 = 0x0108_cb08;
const PLANNER_PLAN: u32 = 0x0099_4bd0;
const PLAN_GOAL: u32 = 0x0084_e3a0;
const PLAN_START: u32 = 0x0099_4050;
const PLAN_TIMER_DELAY: u32 = 0x0101_e2bc;
const PLAYER_POINTER: u32 = 0x011d_ea3c;
const QUARTER_PI_DOUBLE: u32 = 0x0103_b100;
const RADIUS_OF: u32 = 0x0040_19d0;
const RANDOM: u32 = 0x0048_7f50;
const RANGE_SQUARED_DOUBLE: u32 = 0x0108_d658;
const REALLOCATE_SLOT: u32 = 0x0670_000c;
const REFERENCE_STEP: u32 = 0x0057_bd60;
const RELEASE_PROCEDURE: u32 = 0x0097_f270;
const RESPONSE_BY_INDEX: u32 = 0x0083_c970;
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const SAVED_FORM: u32 = 0x004f_d3e0;
const SAVE_END_VARIABLE_SIZED: u32 = 0x0086_5ff0;
const SAVE_LOAD_COUNT_SLOT: u32 = 0x0082_5c00;
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const SAVE_LOAD_READ: u32 = 0x0085_79e0;
const SAVE_LOAD_WRITE: u32 = 0x0085_79b0;
const SAVE_LOGGING_SETTING: u32 = 0x011d_e4e8;
const SAVE_NUMERIC_ID: u32 = 0x0048_4d20;
const SAVE_START_VARIABLE_SIZED: u32 = 0x0086_5f20;
const SAVE_VARIABLE_SIZED_VALUE: u32 = 0x0086_5f60;
const SAVE_VERSION: u32 = 0x008d_f040;
const SCOPE_BEGIN: u32 = 0x0040_4eb0;
const SCOPE_END: u32 = 0x0040_4ee0;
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
const SETTING_VALUE: u32 = 0x0040_3e20;
const SET_TARGETED: u32 = 0x0056_4db0;
const SET_TARGET: u32 = 0x0098_0830;
const SHIFT_LEFT_64: u32 = 0x00ec_7810;
const SIXTEEN_THOUSAND_THREE_HUNDRED_EIGHTY_FOUR: u32 = 0x0106_6510;
const SIXTY_FOUR: u32 = 0x0101_e6ec;
const SLOT_ACTOR_0X218: u32 = 0x218;
const SLOT_ACTOR_0X22C: u32 = 0x22c;
const SLOT_ACTOR_0X230: u32 = 0x230;
const SLOT_ACTOR_0X234: u32 = 0x234;
const SLOT_ACTOR_TARGET: u32 = 0x42c;
const SLOT_PROCESS_0X2A4: u32 = 0x2a4;
const SLOT_PROCESS_0X30C: u32 = 0x30c;
const SLOT_PROCESS_0X310: u32 = 0x310;
const SLOT_PROCESS_0X628: u32 = 0x628;
const SLOT_PROCESS_0X644: u32 = 0x644;
const SLOT_TARGET_WATCHABLE: u32 = 0x100;
const START_DIALOGUE: u32 = 0x0098_3970;
const STATE_SET_LOCATION: u32 = 0x009a_0910;
const STATE_SET_LOCATION_TARGET_REF: u32 = 0x009a_0790;
const TARGET_MAP_ADD_ATTACKER: u32 = 0x009a_3fe0;
const TEN_DOUBLE: u32 = 0x0102_0758;
const THOUSAND: u32 = 0x0101_7b70;
const THOUSAND_TWENTY_FOUR: u32 = 0x0102_36e0;
const THREATS_CONSTRUCT: u32 = 0x009f_8de0;
const THREATS_MOVE: u32 = 0x009f_8fa0;
const THREAT_DELETE: u32 = 0x009f_9180;
const THREAT_HAS_SOURCE: u32 = 0x2c;
const THREAT_HAS_TARGET: u32 = 0x2d;
const THREAT_INFO_LIST: u32 = 0xa0;
const THREAT_LAST_PERCEIVED_TIME: u32 = 0x0c;
const THREAT_LEVEL: u32 = 0x08;
const THREAT_REFRESH: u32 = 0x009f_6d50;
const THREAT_SIZE: u32 = 0x34;
const THREAT_SOURCE: u32 = 0x00;
const THREAT_SOURCE_POSITION: u32 = 0x14;
const GET_THREAT_SOURCE_POSITION: u32 = 0x009f_7050;
const THREAT_TARGET: u32 = 0x04;
const THREAT_TARGET_POSITION: u32 = 0x20;
const GET_THREAT_TARGET_POSITION: u32 = 0x009f_7080;
const THREE: u32 = 0x0101_7718;
const THREE_DOUBLE: u32 = 0x0102_1928;
const THREE_QUARTERS_DOUBLE: u32 = 0x0101_de30;
const TIMER_EXPIRED: u32 = 0x008d_7f80;
const TIMER_RESET: u32 = 0x0091_0b10;
const TIMER_RUNNING: u32 = 0x0097_fa50;
const TIME_STAMP_ELAPSED: u32 = 0x0043_5e00;
const TIME_STAMP_SET: u32 = 0x0043_5de0;
const TOPIC_GET_TOPIC: u32 = 0x0061_a2d0;
const TWO: u32 = 0x0101_62c0;
const TWO_DOUBLE: u32 = 0x0101_1590;
const TWO_HUNDRED_FIFTY_SIX: u32 = 0x0103_2adc;
const TWO_THOUSAND_FORTY_EIGHT: u32 = 0x0101_8bfc;
const UNSET_MAGNITUDE: u32 = 0x0108_d9b0;
const UPDATE_ENABLED: u32 = 0x011a_4880;
const UP_VECTOR: u32 = 0x011a_9484;
const USE_SAVE_GAME_BLOCKS: u32 = 0x0086_2110;
const VTABLE: u32 = 0x0e00_0000;
const WORD_AT_1C_GETTER: u32 = 0x0044_1110;
const ZERO: u32 = 0x0101_2060;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const DECISION_CALLS: &[u32] = &[
    0x00ec_7810,
    0x0099_7600,
    0x0099_a420,
    0x0041_6870,
    0x0098_1450,
    0x0097_f390,
    0x0061_a2d0,
    0x006f_2290,
    0x0086_2110,
    0x0093_7380,
    0x0098_35d0,
    0x0040_1000,
    0x0040_1030,
    0x0040_1050,
    0x0040_19d0,
    0x0040_30b0,
    0x0040_30d0,
    0x0040_3d30,
    0x0040_3e20,
    0x0040_4010,
    0x0040_4eb0,
    0x0040_4ee0,
    0x0040_8d60,
    0x0040_fbe0,
    0x0041_ca90,
    0x0042_5fd0,
    0x0042_ce10,
    0x0043_5dd0,
    0x0043_5de0,
    0x0043_9180,
    0x0043_9e90,
    0x0043_9ef0,
    0x0043_d4d0,
    0x0044_0d80,
    0x0044_0da0,
    0x0044_1110,
    0x0044_ddc0,
    0x0045_34f0,
    0x0045_3700,
    0x0045_7910,
    0x0045_7990,
    0x0045_7fe0,
    0x0045_8400,
    0x0045_bb20,
    0x0048_3710,
    0x0048_39c0,
    0x0048_4ce0,
    0x0048_4d00,
    0x0048_4d20,
    0x0048_4d40,
    0x0048_7f50,
    0x0048_d150,
    0x0048_ee50,
    0x0049_3830,
    0x0049_3bb0,
    0x0049_5460,
    0x0049_f210,
    0x004a_7290,
    0x004b_9ba0,
    0x004f_8960,
    0x004f_b070,
    0x004f_d3c0,
    0x004f_d3e0,
    0x004f_f7e0,
    0x0051_b840,
    0x0054_07b0,
    0x0054_ddd0,
    0x0055_9450,
    0x0055_b980,
    0x0056_4db0,
    0x0056_6950,
    0x0057_5650,
    0x0057_bd60,
    0x0058_6150,
    0x005a_4320,
    0x005a_c750,
    0x005b_5e40,
    0x005c_1ae0,
    0x005d_43c0,
    0x005d_c960,
    0x0063_3c90,
    0x0063_77e0,
    0x0063_c8a0,
    0x0063_f7b0,
    0x0065_8930,
    0x0066_6f00,
    0x0067_07c0,
    0x0067_0fc0,
    0x0067_1d10,
    0x0067_33e0,
    0x0067_3400,
    0x0067_6280,
    0x0067_8ca0,
    0x0067_8fd0,
    0x0067_9120,
    0x0067_9340,
    0x0067_96c0,
    0x0067_97c0,
    0x0067_98c0,
    0x0067_9a90,
    0x0067_a700,
    0x0067_a720,
    0x0067_fdb0,
    0x0068_0020,
    0x0068_15c0,
    0x0068_efb0,
    0x0069_e390,
    0x0069_ef80,
    0x006a_6eb0,
    0x006a_78f0,
    0x006a_7ad0,
    0x006a_7f50,
    0x006a_9540,
    0x006a_bbb0,
    0x006a_bc50,
    0x006b_9130,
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
    0x006d_ad40,
    0x006d_ad70,
    0x006d_ad90,
    0x006d_bde0,
    0x006e_4080,
    0x006e_4320,
    0x006e_4340,
    0x006e_4360,
    0x006e_43e0,
    0x006e_4430,
    0x006e_4570,
    0x006e_4740,
    0x006e_4840,
    0x006e_4a50,
    0x006e_4bf0,
    0x006e_4f90,
    0x006e_4fb0,
    0x0070_58c0,
    0x0070_5b10,
    0x0071_9b20,
    0x0072_6070,
    0x007a_f430,
    0x007c_b2e0,
    0x0082_5c00,
    0x0083_b830,
    0x0083_b850,
    0x0083_ba50,
    0x0083_bac0,
    0x0083_bb30,
    0x0083_bc80,
    0x0083_bec0,
    0x0083_c220,
    0x0083_c270,
    0x0083_c330,
    0x0083_c8a0,
    0x0083_c900,
    0x0083_c970,
    0x0084_4160,
    0x0084_54f0,
    0x0084_d030,
    0x0084_e3a0,
    0x0085_79b0,
    0x0085_79e0,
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
    0x0087_7a30,
    0x0089_4cc0,
    0x0089_4d60,
    0x0089_8200,
    0x008a_7a40,
    0x008a_7f80,
    0x008a_cbe0,
    0x008b_0670,
    0x008b_3960,
    0x008b_3ab0,
    0x008b_3af0,
    0x008b_3bd0,
    0x008b_3cd0,
    0x008b_3d30,
    0x008b_b650,
    0x008b_e1b0,
    0x008d_7f40,
    0x008d_8520,
    0x008d_8660,
    0x008d_f040,
    0x008e_eaa0,
    0x0090_1c50,
    0x0090_3600,
    0x0090_52c0,
    0x0090_6f60,
    0x0092_3000,
    0x0093_1850,
    0x0093_6fd0,
    0x0093_70b0,
    0x0093_7130,
    0x0093_7d70,
    0x0093_7e10,
    0x0096_11e0,
    0x0096_70f0,
    0x0096_8630,
    0x0096_a2d0,
    0x0097_ae90,
    0x0097_d3a0,
    0x0097_d990,
    0x0097_e310,
    0x0097_e330,
    0x0097_e3e0,
    0x0097_e490,
    0x0097_ee20,
    0x0097_ef30,
    0x0097_f200,
    0x0097_f3f0,
    0x0097_f4d0,
    0x0097_f8c0,
    0x0097_f9c0,
    0x0097_fc40,
    0x0098_0070,
    0x0098_0250,
    0x0098_0360,
    0x0098_0470,
    0x0098_04d0,
    0x0098_0550,
    0x0098_05b0,
    0x0098_0790,
    0x0098_0830,
    0x0098_0ae0,
    0x0098_1300,
    0x0098_1320,
    0x0098_1340,
    0x0098_1740,
    0x0098_23c0,
    0x0098_2430,
    0x0098_3970,
    0x0098_4f60,
    0x0098_65b0,
    0x0098_6a80,
    0x0098_74b0,
    0x0098_74f0,
    0x0098_9090,
    0x0098_91d0,
    0x0098_a2e0,
    0x0099_0890,
    0x0099_28a0,
    0x0099_28e0,
    0x0099_2900,
    0x0099_2ba0,
    0x0099_31a0,
    0x0099_3820,
    0x0099_3d60,
    0x0099_5890,
    0x0099_7cb0,
    0x0099_a9a0,
    0x0099_b8b0,
    0x0099_c1f0,
    0x0099_c210,
    0x0099_d480,
    0x0099_e040,
    0x009a_0510,
    0x009a_05b0,
    0x009a_06c0,
    0x009a_0790,
    0x009a_08d0,
    0x009a_0a40,
    0x009a_17a0,
    0x009a_2040,
    0x009a_2d20,
    0x009a_2d50,
    0x009a_2d80,
    0x009a_2db0,
    0x009a_3130,
    0x009a_31b0,
    0x009a_4320,
    0x009a_5670,
    0x009a_59e0,
    0x009a_5c40,
    0x009a_8250,
    0x009a_93e0,
    0x009b_73b0,
    0x009f_70b0,
    0x009f_7170,
    0x009f_76e0,
    0x009f_8a80,
    0x009f_8aa0,
    0x009f_8c70,
    0x00ec_43fb,
];

type HookRequests = Vec<(u32, Vec<u32>, usize)>;
thread_local! { static HOOK_REQUESTS: RefCell<HookRequests> = const { RefCell::new(Vec::new()) }; }
fn fast_slots(e: &Engine, this: Ptr<ModifierList>) -> u32 {
    let collection = e.get(this, ModifierList::pFastModifiers);
    e.mem.u32(collection)
}
fn copy_words(e: &mut Engine, to: u32, from: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}
type CopyLog = std::rc::Rc<std::cell::RefCell<Vec<(u32, Vec<u32>)>>>;
type Points = Rc<RefCell<Vec<[f32; 3]>>>;
type Reads = std::rc::Rc<std::cell::RefCell<Vec<(u32, u32)>>>;
type Saved = std::rc::Rc<std::cell::RefCell<Vec<(u32, Vec<u8>)>>>;
struct N025Fixture {
    state: Ptr<CombatState>,
}
struct CoveredMove {
    request: u32,
}
fn sequence_st0(e: &mut Engine, addr: u32, results: Vec<f64>) {
    let mut next = 0;
    e.register_double(addr, move |_, _| {
        let value = results[next.min(results.len() - 1)];
        next += 1;
        n025_st0(value)
    });
}

fn n025_st0(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

fn record_point(e: &mut Engine, addr: u32, index: usize, eax: u32) -> Points {
    let seen: Points = Rc::new(RefCell::new(vec![]));
    let keep = seen.clone();
    e.register_double(addr, move |e, a| {
        let p = a[index];
        keep.borrow_mut()
            .push([e.mem.f32(p), e.mem.f32(p + 4), e.mem.f32(p + 8)]);
        n025_ret(eax)
    });
    seen
}

fn n025_ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn combat_state(e: &mut Engine, slots: u32, stamp: f32) -> Ptr {
    object_test(e, false);
    e.map(UNSET_MAGNITUDE, 4);
    e.mem.set_f32(UNSET_MAGNITUDE, f32::MAX);
    e.map(0x0101_2054, 4);
    e.mem.set_f32(0x0101_2054, -1.0);
    e.map(0x0101_2060, 8);
    e.set_global(0x0101_2060, 0.0f64);
    e.register_double(TIMER_EXPIRED, |_, _| 1u32.into_ret());
    e.register_double(0x008a_cbe0, |_, _| Ret {
        st0: 10.0,
        ..Ret::default()
    });
    e.register_double(CURRENT_TIME, |_, _| Ret {
        st0: 42.0,
        ..Ret::default()
    });
    e.register_double(TIME_STAMP_SET, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    noop(
        e,
        &[COMBAT_TIMER_START, TIMER_RESET, 0x0097_ef30, 0x0098_a2e0],
    );
    e.register_double(0x005a_4320, |_, _| 1u32.into_ret());
    group_doubles(e);
    settings(
        e,
        &[
            (COMBAT_SEARCH_DELAY, 2.0),
            (RECENT_TARGET_TIME, 5.0),
            (COMBAT_STRENGTH_RATIO_LIMIT, 3.0),
            (GROUP_SEARCH_RADIUS, 100.0),
            (NEARBY_SEARCH_RADIUS, 200.0),
            (SEARCH_STRENGTH_FACTOR, 0.5),
            (GROUP_RECHECK_DELAY, 7.0),
        ],
    );
    player(e, 0);
    let this = manager(e, slots);
    e.mem.set_f32(this.addr() + 0x20, stamp);
    this
}

fn noop(e: &mut Engine, addrs: &[u32]) {
    for a in addrs {
        e.register_double(*a, |_, _| Ret::default());
    }
}

fn player(e: &mut Engine, own_group: u32) -> u32 {
    let p = e.mem.alloc(8);
    let table = e.mem.alloc(0x400);
    e.mem.set_u32(p, table);
    e.mem.set_u32(table + 0x3f8, 0x0090_2000);
    e.register_double(0x0090_2000, move |_, _| own_group.into_ret());
    e.map(PLAYER_POINTER, 4);
    e.set_global(PLAYER_POINTER, p);
    p
}

fn group_doubles(e: &mut Engine) {
    e.register_double(GROUP_MEMBER_COUNT, |e, a| e.mem.u32(a[0]).into_ret());
    e.register_double(GROUP_IS_TARGET, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(GROUP_TIME_STAMP, |e, a| {
        e.mem.set_u32(a[1], a[0]);
        Ret::default()
    });
    e.register_double(TIME_STAMP_ELAPSED, |e, a| {
        let g = e.mem.u32(a[0]);
        Ret {
            st0: f64::from(e.mem.f32(g + 8)),
            ..Ret::default()
        }
    });
}

fn settings(e: &mut Engine, values: &[(u32, f32)]) {
    e.register_double(SETTING_VALUE, |_, a| (a[0] + 4).into_ret());
    for (setting, value) in values {
        e.map(*setting, 8);
        e.mem.set_f32(*setting + 4, *value);
    }
}

fn object_test(e: &mut Engine, answer: bool) {
    e.map(COMBAT_MANAGER_POINTER, 4);
    e.set_global(COMBAT_MANAGER_POINTER, 0x0055_0000u32);
    if answer {
        e.register_double(OBJECT_TEST, |_, _| 1u32.into_ret());
    } else {
        e.register_double(OBJECT_TEST, |_, _| Ret::default());
    }
}

fn manager(e: &mut Engine, slots: u32) -> Ptr {
    let this = Ptr::new(e.mem.alloc(0x40));
    let table = e.mem.alloc(4 * slots + 4);
    e.mem.set_u32(this.addr() + 0x38, table);
    e.mem.set_u32(this.addr() + 0x3c, slots);
    e.register_double(GROUP_COUNT, |e, a| e.mem.u32(a[0] + 0x3c).into_ret());
    e.register_double(GROUP_SLOT, |e, a| {
        (e.mem.u32(a[0] + 0x38) + 4 * a[1]).into_ret()
    });
    this
}

fn b019_engine(e: &mut Engine) {
    e.map(0x0101_2000, 0x1000);
    e.map(0x011e_0000, 0x1000);
    e.set_global(ZERO_DOUBLE, 0.0f64);
    e.set_global(FAST_SLOT_COUNT, 2u32);
    for kind in 0..0x4du32 {
        e.set_global(FAST_SLOT_INDEX + 4 * kind, 0x4du32);
    }
    e.set_global(FAST_SLOT_INDEX + 4 * u32::from(FAST_KIND), FAST_SLOT);
    let info = e.mem.alloc(0x48);
    e.mem.set_u32(info + 0x44, 1);
    e.register_double(ACTOR_VALUE_INFO, move |_, a| Ret {
        eax: if a[0] == u32::from(FAST_KIND) {
            info
        } else {
            0
        },
        ..Ret::default()
    });
    e.register_double(NODE_ITEM_ADDRESS, |_, a| Ret {
        eax: a[0],
        ..Ret::default()
    });
    e.register_double(NEXT_NODE, |e, a| Ret {
        eax: e.mem.u32(a[0] + 4),
        ..Ret::default()
    });
    e.register_double(OPERATOR_NEW, |e, a| Ret {
        eax: e.mem.alloc(a[0]),
        ..Ret::default()
    });
    e.register_double(MODIFIER_SET_VALUE, |e, a| {
        e.mem.set_u32(a[0] + 4, a[1]);
        Ret::default()
    });
    e.register_double(MODIFIER_COPY, |e, a| {
        let (kind, value) = (e.mem.u32(a[1]), e.mem.u32(a[1] + 4));
        e.mem.set_u32(a[0], kind);
        e.mem.set_u32(a[0] + 4, value);
        Ret {
            eax: a[0],
            ..Ret::default()
        }
    });
    for address in [
        OPERATOR_DELETE,
        LIST_REMOVE_HEAD,
        LIST_ADD,
        LIST_REMOVE,
        FAST_SLOT_REMOVE,
        BUILD_FAST_SLOTS,
        SAVE_START_VARIABLE_SIZED,
        DIALOGUE_SAVE_DATA,
        SAVE_END_VARIABLE_SIZED,
    ] {
        e.register_double(address, |_, _| Ret {
            eax: 0x7700,
            ..Ret::default()
        });
    }
}

fn engine(e: &mut Engine) {
    e.register_double(CONTROLLER_ATTACKER, |e, a| ret(e.mem.u32(a[0] + 0xbc)));
    e.register_double(CONTROLLER_TARGET, |e, a| ret(e.mem.u32(a[0] + 0xc0)));
    e.register_double(ACTOR_PROCESS, |e, a| ret(e.mem.u32(a[0] + 0x68)));
    e.register_double(0x0070_31c0, |e, a| ret(e.mem.u32(a[0] + 0xf0)));
    e.register_double(ARRAY_SIZE, |e, a| ret(e.mem.u32(a[0] + 8)));
    e.register_double(ARRAY_ELEMENT, |e, a| ret(e.mem.u32(a[0] + 4) + 4 * a[1]));
    e.register_double(ARRAY_REMOVE, |e, a| {
        let (array, index, count) = (a[0], a[1], a[2]);
        let size = e.mem.u32(array + 8);
        let buffer = e.mem.u32(array + 4);
        for j in index..size - count {
            let word = e.mem.u32(buffer + 4 * (j + count));
            e.mem.set_u32(buffer + 4 * j, word);
        }
        e.mem.set_u32(array + 8, size - count);
        ret(0)
    });
    e.register_double(ARRAY_ADD, |e, a| {
        let array = a[0];
        let size = e.mem.u32(array + 8);
        let buffer = e.mem.u32(array + 4);
        let value = e.mem.u32(a[1]);
        e.mem.set_u32(buffer + 4 * size, value);
        e.mem.set_u32(array + 8, size + 1);
        ret(0)
    });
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

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn set_target_doubles(e: &mut Engine) {
    e.register_double(WORD_AT_1C_GETTER, |e, a| ret(e.mem.u32(a[0] + 0x1c)));
    let manager = e.mem.alloc(0x40);
    e.mem.set_u32(manager + 0x1c, 0x5000);
    e.mem.set_u32(COMBAT_MANAGER, manager);
    e.mem.set_u32(COMBAT_DIALOGUE_MANAGER, 0x6000);
    e.register_double(0x005d_43c0, |_, a| ret(a[0] + 0x44));
    stubs(
        e,
        &[
            0x0098_74f0,
            0x009a_4120,
            0x0045_8400,
            START_DIALOGUE,
            0x005a_c750,
            GROUP_INCREMENT_ATTACKER_COUNT,
            TARGET_MAP_ADD_ATTACKER,
            0x009b_73b0,
            0x0093_1850,
            0x0099_7cf0,
            0x0099_a8d0,
            0x7100_022c,
        ],
    );
    stub(e, 0x0098_9040, 1);
}

fn stubs(e: &mut Engine, addrs: &[u32]) {
    for addr in addrs {
        stub(e, *addr, 0);
    }
}

fn stub(e: &mut Engine, addr: u32, eax: u32) {
    e.register_double(addr, move |_, _| ret(eax));
}

fn map_vtable(e: &mut Engine, at: u32) {
    e.put_vtable(
        at,
        &[
            virtual_slot(0x800),
            virtual_slot(0x804),
            virtual_slot(0x808),
            0x0099_3b30,
            0,
            virtual_slot(0x814),
        ],
    );
    e.register_double(virtual_slot(0x804), |e, a| {
        (a[1] % e.mem.u32(a[0] + 4)).into_ret()
    });
    e.register_double(virtual_slot(0x808), |_, a| {
        u32::from(a[1] == a[2]).into_ret()
    });
    e.register_double(virtual_slot(0x814), |e, _| e.mem.alloc(0x10).into_ret());
}

fn slot(e: &mut Engine, slot: u32, eax: u32) {
    n025_stub(e, N025_SLOTS + slot, eax);
}

fn n025_stub(e: &mut Engine, addr: u32, eax: u32) {
    e.register_double(addr, move |_, _| n025_ret(eax));
}

fn group(e: &mut Engine, members: u32, targets: bool, since: f32) -> u32 {
    let g = e.mem.alloc(0x10);
    e.mem.set_u32(g, members);
    e.mem.set_u32(g + 4, targets as u32);
    e.mem.set_f32(g + 8, since);
    g
}

fn word(value: u32) -> Ret {
    value.into_ret()
}

fn modifier(e: &mut Engine, kind: u8, value: f32) -> u32 {
    let m = e.mem.alloc(8);
    e.mem.set_u8(m, kind);
    e.mem.set_f32(m + 4, value);
    m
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
    this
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

fn conversation_world(e: &mut Engine, busy: u32) -> (u32, u32) {
    threat_world(e);
    let process = spectator_object(
        e,
        0x10,
        &[
            (SLOT_PROCESS_0X310, 0x0673_0310),
            (SLOT_PROCESS_0X30C, 0x0673_030c),
            (SLOT_PROCESS_0X2A4, 0x0673_02a4),
            (SLOT_PROCESS_0X628, 0x0673_0628),
            (SLOT_PROCESS_0X644, 0x0673_0644),
        ],
    );
    for slot in [0x0673_0310, 0x0673_02a4, 0x0673_0628, 0x0673_0644] {
        e.register_double(slot, spectator_nothing);
    }
    e.register_double(0x0673_030c, move |_, _| busy.into_ret());
    let actor = e.mem.alloc(0x80);
    e.mem.set_u32(actor + 0x68, process);
    e.register_double(ACTOR_PROCESS, |e, a| e.mem.u32(a[0] + 0x68).into_ret());
    (actor, process)
}

fn spectator_nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn threat_world(e: &mut Engine) {
    e.put_vtable(
        ARRAY_VTABLE,
        &[0, ALLOCATE_SLOT, FREE_SLOT, REALLOCATE_SLOT],
    );
    e.register_double(ALLOCATE_SLOT, |e, a| {
        e.mem.alloc(a[1] * THREAT_SIZE + 4).into_ret()
    });
    e.register_double(FREE_SLOT, spectator_nothing);

    e.register_double(REALLOCATE_SLOT, |e, a| {
        let fresh = e.mem.alloc(a[2] * THREAT_SIZE + 4);
        for i in 0..THREAT_SIZE {
            let word = e.mem.u32(a[1] + 4 * i);
            e.mem.set_u32(fresh + 4 * i, word);
        }
        fresh.into_ret()
    });
    e.register_double(ARRAY_SIZE, |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register_double(GROUP_NUMBER, |e, a| e.mem.u32(a[0]).into_ret());
    e.register_double(NEXT_NODE, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(PLAN_GOAL, |e, a| e.mem.u32(a[0] + 0xc).into_ret());
    e.register_double(THREATS_CONSTRUCT, |e, a| {
        for i in 0..(a[2] * THREAT_SIZE / 4) {
            e.mem.set_u32(a[1] + 4 * i, 0);
        }
        Ret::default()
    });
    e.register_double(THREAT_DELETE, |_, a| a[0].into_ret());
    e.register_double(THREATS_MOVE, |e, a| {
        let words: Vec<u32> = (0..(a[3] * THREAT_SIZE / 4))
            .map(|i| e.mem.u32(a[2] + 4 * i))
            .collect();
        for (i, w) in words.iter().enumerate() {
            e.mem.set_u32(a[1] + 4 * i as u32, *w);
        }
        Ret::default()
    });
    e.register_double(MOVE_COUNT, |_, a| a[0].min(a[1]).into_ret());
    e.register_double(ARRAY_FREE_BUFFER, |e, a| {
        e.mem.set_u32(a[0] + 4, 0);
        Ret::default()
    });
}

fn spectator_object(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
    let length = slots.iter().map(|(s, _)| s + 4).max().unwrap_or(4);
    let vtable = e.mem.alloc(length);
    for (slot, target) in slots {
        e.mem.set_u32(vtable + slot, *target);
    }
    let spectator_object = e.mem.alloc(size);
    e.mem.set_u32(spectator_object, vtable);
    spectator_object
}

fn put_point(e: &mut Engine, addr: u32, x: f32, y: f32, z: f32) {
    e.mem.set_f32(addr, x);
    e.mem.set_f32(addr + 4, y);
    e.mem.set_f32(addr + 8, z);
}

fn save_buffer(e: &mut Engine) -> (u32, Saved) {
    let buffer = object(e, 0x7500_0000, 0x10);
    let saved: Saved = Default::default();
    let record = saved.clone();
    e.register_double(DIALOGUE_SAVE_DATA, move |e, a| {
        assert_eq!((a[0], a[3]), (buffer, 0));
        record.borrow_mut().push((a[1], e.mem.bytes(a[1], a[2])));
        ret(0)
    });
    (buffer, saved)
}

fn update_doubles(e: &mut Engine) {
    stub(e, 0x0098_1450, 0);
    stub(e, 0x7100_01e4, 0x0090_0000);
    stub(e, 0x7100_01d0, 1);
    stub(e, 0x7200_0610, 2);
    stubs(
        e,
        &[
            0x7100_0214,
            0x7100_02e8,
            0x7100_022c,
            0x7100_0434,
            0x7100_0230,
            0x7100_0234,
            0x7200_03e4,
            0x008a_1710,
            0x0099_7c30,
            0x0099_7cb0,
            0x009b_73b0,
            0x0049_3830,
            0x008a_7a40,
            0x008d_7f80,
            0x0066_6f00,
            0x0098_1740,
            ACTOR_SET_IRON_SIGHTS,
            RELEASE_PROCEDURE,
        ],
    );
    stub(e, 0x0093_1850, 1);
    stub(e, 0x0049_3bb0, 1);
}

fn list(e: &mut Engine, items: &[u32]) -> Ptr<ModifierList> {
    let this: Ptr<ModifierList> = e.new_object();
    let mut node = this.addr();
    for (i, item) in items.iter().enumerate() {
        e.mem.set_u32(node, *item);
        if i + 1 < items.len() {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
    this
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
    e.register_double(CONTROLLER_ATTACKER, |e, a| n025_ret(e.mem.u32(a[0] + 0xbc)));
    e.register_double(CONTROLLER_TARGET, |e, a| n025_ret(e.mem.u32(a[0] + 0xc0)));
    e.register_double(CONTROLLER_GROUP, |e, a| n025_ret(e.mem.u32(a[0] + 0x80)));
    e.register_double(CURRENT_TIME, |_, _| n025_st0(5.0));
    e.register_double(TIME_STAMP_SET, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        n025_ret(a[0])
    });
    e.register_double(TIME_STAMP_ELAPSED, |e, a| {
        n025_st0((5.0 - e.mem.f32(a[0])) as f64)
    });
    e.register_double(COMBAT_TIMER_START, |e, a| {
        e.mem.set_f32(a[0], 5.0);
        e.mem.set_u32(a[0] + 4, a[1]);
        n025_ret(0)
    });
    e.register_double(TIMER_EXPIRED, |e, a| {
        n025_ret((e.mem.u32(a[0]) == N025_EXPIRED) as u32)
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

fn n025_stub_st0(e: &mut Engine, addr: u32, value: f64) {
    e.register_double(addr, move |_, _| n025_st0(value));
}

fn spectator_calls_to(e: &Engine, address: u32) -> Vec<Vec<u32>> {
    e.call_log
        .iter()
        .flatten()
        .filter(|(a, _)| *a == address)
        .map(|(_, w)| w.clone())
        .collect()
}

fn crowd(e: &mut Engine, members: &[(u32, u64)]) -> u32 {
    let m = n023_manager(e);
    let map = e.mem.u32(m + 0x10);
    for (actor, mask) in members {
        e.call(
            0x0084_4310,
            &args![map, *actor, *mask as u32, (*mask >> 32) as u32],
        );
    }
    m
}

fn n023_manager(e: &mut Engine) -> u32 {
    let m = e.mem.alloc(0x40);
    let map = actor_map(e, 7);
    e.mem.set_u32(m + 0x10, map);
    m
}

pub(crate) fn actor_map(e: &mut Engine, buckets: u32) -> u32 {
    map_vtable(e, MAP_VTABLE);
    let map = e.mem.alloc(0x10);
    let table = e.mem.alloc(4 * buckets);
    e.mem.set_u32(map, MAP_VTABLE);
    e.mem.set_u32(map + 4, buckets);
    e.mem.set_u32(map + 8, table);
    map
}

fn set_point(e: &mut Engine, at: u32, point: [f32; 3]) {
    for (i, v) in point.iter().enumerate() {
        e.mem.set_f32(at + 4 * i as u32, *v);
    }
}

fn n026_manager(e: &mut Engine, blocks: u32, version: u32, logging: u32, form: u32) -> u32 {
    e.map(0x011d_e000, 0x1000);
    e.set_global(SAVE_LOAD_GAME, 0x0b00_0000u32);
    e.register_double(USE_SAVE_GAME_BLOCKS, move |_, _| word(blocks));
    e.register_double(SAVE_VERSION, move |_, _| word(version));
    e.mem.set_u8(SAVE_LOGGING_SETTING + 4, logging as u8);
    e.register_double(BOOL_SETTING_VALUE, |_, a| (a[0] + 4).into_ret());
    e.register_double(SAVED_FORM, move |_, _| word(form));
    e.register_double(LOADED_FORM, move |_, _| word(form));
    let position = e.mem.alloc(0x100);
    let cursor = std::rc::Rc::new(std::cell::Cell::new(position));
    let at = cursor.clone();
    e.register_double(SAVE_LOAD_COUNT_SLOT, move |_, _| word(at.get()));
    let step = cursor;
    e.register_double(SAVE_LOAD_WRITE, move |_, a| {
        step.set(step.get() + a[2]);
        Ret::default()
    });
    quiet(e, &[ERROR, DEBUG_PRINT]);
    position
}

fn quiet(e: &mut Engine, addresses: &[u32]) {
    for address in addresses {
        e.register_double(*address, |_, _| Ret::default());
    }
}

fn set_background(e: &mut Engine, this: Ptr<CombatController>, procedures: &[u32]) {
    let buffer = e.mem.u32(this.addr() + 0x90);
    for (i, p) in procedures.iter().enumerate() {
        e.mem.set_u32(buffer + 4 * i as u32, *p);
    }
    e.mem.set_u32(this.addr() + 0x94, procedures.len() as u32);
}

fn set_group(e: &mut Engine, this: Ptr, i: u32, group: u32) {
    let table = e.mem.u32(this.addr() + 0x38);
    e.mem.set_u32(table + 4 * i, group);
}

fn watched_target(e: &mut Engine, watchable: u32) -> u32 {
    e.register_double(0x0674_0100, move |_, _| watchable.into_ret());
    spectator_object(e, 0x10, &[(SLOT_TARGET_WATCHABLE, 0x0674_0100)])
}

fn n023_object(e: &mut Engine, words: &[u32]) -> u32 {
    if !e.mem.is_mapped(VTABLE) {
        let slots: Vec<u32> = (0..0x140).map(|i| virtual_slot(4 * i)).collect();
        e.put_vtable(VTABLE, &slots);
    }
    let o = e.mem.alloc(4 + 4 * words.len() as u32);
    e.mem.set_u32(o, VTABLE);
    for (i, w) in words.iter().enumerate() {
        e.mem.set_u32(o + 4 + 4 * i as u32, *w);
    }
    o
}

fn attacker(e: &Engine, this: Ptr<CombatController>) -> u32 {
    e.get(this, CombatController::pAttacker).addr()
}

fn n025_sequence(e: &mut Engine, addr: u32, results: Vec<u32>) {
    let mut next = 0;
    e.register_double(addr, move |_, _| {
        let value = results[next.min(results.len() - 1)];
        next += 1;
        n025_ret(value)
    });
}

fn controller_doubles(e: &mut Engine) {
    group_creation(e);
    e.register_double(ARRAY_SET_AT_GROW, |_, _| 1u32.into_ret());
    e.register_double(virtual_slot(0x428), |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(CONTROLLER_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], VTABLE);
        a[0].into_ret()
    });
    e.register_double(CONTROLLER_GROUP, |e, a| e.mem.u32(a[0] + 4).into_ret());
    n023_noop(e, &[virtual_slot(0x10)]);
}

fn n023_noop(e: &mut Engine, addrs: &[u32]) {
    for a in addrs {
        e.register_double(*a, |_, _| Ret::default());
    }
}

fn group_creation(e: &mut Engine) {
    n023_noop(e, &[SCOPE_BEGIN, SCOPE_END, GROUP_SET_INDEX, DEBUG_PRINT]);
    e.register_double(OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(GROUP_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0] + 0x158, a[1]);
        a[0].into_ret()
    });
}

fn threat(e: &Engine, this: u32, index: u32) -> u32 {
    e.mem.u32(this + THREAT_INFO_LIST + 4) + THREAT_SIZE * index
}

fn load_buffer(e: &mut Engine, version: u32, plan: u8, action: u8) -> (u32, Reads) {
    let buffer = object(e, 0x7600_0000, 0x10);
    stub(e, 0x7600_0000, version);
    let reads: Reads = Default::default();
    let record = reads.clone();
    e.register_double(LOAD_BYTES, move |e, a| {
        assert_eq!(a[0], buffer);
        let mut reads = record.borrow_mut();
        reads.push((a[1], a[2]));
        let fill = match reads.len() {
            1 => {
                e.mem.set_u32(a[1], 0x42);
                return ret(0);
            }

            2 | 3 => 0xff,
            4 => plan,
            5 => action,
            n => n as u8,
        };
        for i in 0..a[2] {
            e.mem.set_u8(a[1] + i, fill);
        }
        ret(0)
    });
    (buffer, reads)
}

fn covered_move(e: &mut Engine) -> CoveredMove {
    let request = e.mem.alloc(0x120);
    let start = e.mem.alloc(0x30);
    let goal = e.mem.alloc(0x30);
    let cover = e.mem.alloc(0x78);
    let info = e.mem.alloc(0x3c);
    let candidate = e.mem.alloc(0x54);
    n025_stub(e, 0x0048_d150, start);
    n025_stub(e, 0x006a_9540, goal);
    n025_stub(e, 0x0069_e390, 0x77);
    n025_stub(e, 0x0068_efb0, cover);
    n025_stub(e, 0x004f_8960, info);
    n025_stub(e, 0x006d_62e0, 1);
    n025_stub(e, ELEMENT_TARGET, candidate);
    n025_stub(e, 0x006e_4570, 0x42);
    n025_stub(e, 0x0071_9b20, u32::MAX);
    n025_stub(e, 0x0098_35d0, 1);
    n025_stub(e, 0x006d_ed70, 1);
    n025_stub_st0(e, 0x0045_7910, 1000.0);
    n025_stub_st0(e, 0x0045_7990, 70.0);
    n025_stub_st0(e, 0x006d_2c40, 2.0);
    let list = info + 0x20;
    e.register_double(ARRAY_SIZE, move |_, a| n025_ret(u32::from(a[0] == list)));
    e.register_double(0x006d_5490, move |e, a| {
        if a[3] != 0 {
            let length = if a[0] == start { 100.0 } else { 30.0 };
            e.mem.set_f32(a[3], length);
        }
        n025_ret(1)
    });
    sequence_st0(e, 0x004a_7290, vec![1_000_000.0, 100.0, 5000.0]);
    CoveredMove { request }
}

fn copy_fixture(e: &mut Engine, allocation: u32) -> CopyLog {
    let log: CopyLog = CopyLog::default();
    let calls = std::rc::Rc::new(std::cell::Cell::new(0u32));
    for address in [
        DELETE_ALL_MODIFIERS,
        OPERATOR_NEW,
        FAST_MODIFIERS_COPY,
        NODE_ITEM_ADDRESS,
        MODIFIER_COPY,
        ADD_MODIFIER,
        NEXT_NODE,
    ] {
        let log = log.clone();
        let calls = calls.clone();
        e.register_double(address, move |e, a| {
            log.borrow_mut().push((address, a.to_vec()));
            let eax = match address {
                OPERATOR_NEW if allocation == 0 => 0,
                OPERATOR_NEW => {
                    calls.set(calls.get() + 1);
                    FIXED_BLOCK + 0x10 * calls.get()
                }
                FAST_MODIFIERS_COPY => a[0],
                MODIFIER_COPY => a[0] + 1,
                NODE_ITEM_ADDRESS => a[0],
                NEXT_NODE => e.mem.u32(a[0] + 4),
                _ => 0,
            };
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }
    log
}

fn event_world(e: &mut Engine) {
    threat_world(e);
    e.map(0x011f_4000, 0x1000);
    e.map(0x0101_6000, 0x1000);
    e.set_global(HALF, 0.5f32);
    e.register_double(GET_THREAT_SOURCE_POSITION, |e, a| {
        copy_words(e, a[1], a[0] + THREAT_SOURCE_POSITION, 3);
        a[1].into_ret()
    });
    e.register_double(GET_THREAT_TARGET_POSITION, |e, a| {
        copy_words(e, a[1], a[0] + THREAT_TARGET_POSITION, 3);
        a[1].into_ret()
    });
    e.register_double(FLOAT_MAX, |_, a| {
        let (x, y) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
        Ret {
            st0: f64::from(if x <= y { y } else { x }),
            ..Ret::default()
        }
    });
    e.register_double(FLOAT_MIN, |_, a| {
        let (x, y) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
        Ret {
            st0: f64::from(if y <= x { y } else { x }),
            ..Ret::default()
        }
    });
    e.register_double(RADIUS_OF, |_, a| Ret {
        st0: f64::from(f32::from_bits(a[0])).sqrt(),
        ..Ret::default()
    });
}

fn n026_object(e: &mut Engine, vtable: u32, slots: &[(u32, Ret)]) -> u32 {
    let size = slots.iter().map(|(s, _)| *s).max().unwrap_or(0) / 4 + 1;
    let mut words = vec![0u32; size as usize];
    for (slot, ret) in slots {
        let target = vtable + 0x10_0000 + slot;
        words[*slot as usize / 4] = target;
        let ret = *ret;
        e.register_double(target, move |_, _| ret);
    }
    e.put_vtable(vtable, &words);
    let n026_object = e.mem.alloc(0x300);
    e.mem.set_u32(n026_object, vtable);
    n026_object
}

fn nearby_doubles(e: &mut Engine) {
    e.register_double(virtual_slot(0x22c), |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(virtual_slot(0x3f8), |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register_double(virtual_slot(0x4d8), |e, a| {
        assert_eq!(a[2], 0.5f32.to_bits());
        let x = e.mem.u32(a[0] + 0xc);
        e.mem.set_u32(a[1], x);
        e.mem.set_u32(a[1] + 4, 0);
        e.mem.set_u32(a[1] + 8, 0);
        Ret::default()
    });
    e.register_double(0x0043_9ef0, |e, a| {
        for k in 0..3 {
            let d = e.mem.f32(a[0] + 4 * k) - e.mem.f32(a[2] + 4 * k);
            e.mem.set_f32(a[1] + 4 * k, d);
        }
        Ret::default()
    });
    e.register_double(0x004a_7290, |e, a| {
        let s: f32 = (0..3).map(|k| e.mem.f32(a[0] + 4 * k).powi(2)).sum();
        Ret {
            st0: f64::from(s),
            ..Ret::default()
        }
    });
    n023_noop(e, &[0x0044_0da0, 0x0044_0d80]);
    e.register_double(GROUP_NUMBER, |e, a| e.mem.u32(a[0]).into_ret());
    e.register_double(SHIFT_LEFT_64, |_, a| {
        let value = u64::from(a[0]) | (u64::from(a[1]) << 32);
        (value << (a[2] as u8)).into_ret()
    });
    e.register_double(MAP_FIRST_POSITION, |e, a| {
        let table = e.mem.u32(a[0] + 8);
        (0..e.mem.u32(a[0] + 4))
            .map(|i| e.mem.u32(table + 4 * i))
            .find(|h| *h != 0)
            .unwrap_or(0)
            .into_ret()
    });
}

fn n025_object(e: &mut Engine, size: u32) -> u32 {
    let n025_object = e.mem.alloc(size.max(0x10));
    e.mem.set_u32(n025_object, N025_VTABLE);
    n025_object
}

fn package_doubles(e: &mut Engine, flags: u32) -> u32 {
    e.register_double(WORD_AT_1C_GETTER, |e, a| ret(e.mem.u32(a[0] + 0x1c)));
    e.register_double(PACKAGE_LOCATION, |e, a| ret(e.mem.u32(a[0] + 0x2c)));
    e.register_double(PACKAGE_DATA, |e, a| ret(e.mem.u32(a[0] + 0x30)));
    e.register_double(SETTING_VALUE, |_, a| ret(a[0]));
    e.register_double(FLOAT_MAX, |_, a| {
        let (first, second) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
        Ret {
            st0: if second < first { first } else { second } as f64,
            ..Ret::default()
        }
    });
    e.map(0x011c_e000, 0x1000);
    e.map(0x0101_8000, 0x1000);
    e.set_global(DEFAULT_PACKAGE_DISTANCE, 30.0f32);
    stubs(
        e,
        &[
            PACKAGE_QUERY,
            SET_ACTOR_PACKAGE,
            SET_PACKAGE_STATE,
            0x0067_3400,
            0x008a_7f80,
            0x0067_8ca0,
            0x7200_0128,
            0x0068_0020,
            0x009a_06c0,
            0x0056_6950,
            0x0090_1c50,
            0x0067_6280,
            STATE_SET_LOCATION_TARGET_REF,
            STATE_SET_LOCATION,
            0x0043_a3c0,
            0x0042_5fd0,
            0x0054_ddd0,
            0x7200_009c,
            0x7200_00a0,
            0x7200_0098,
            AFTER_TARGET_CHANGE,
            0x008b_3af0,
        ],
    );
    stub(e, 0x0067_33e0, 0x33);
    stub(e, 0x7200_0094, 0x4444);
    stub_st0(e, 0x7200_00a4, 8.5);
    let package = e.mem.alloc(0x40);
    e.mem.set_u32(package + 0x1c, flags);
    package
}

fn stub_st0(e: &mut Engine, addr: u32, st0: f64) {
    e.register_double(addr, move |_, _| Ret {
        st0,
        ..Ret::default()
    });
}

fn at(e: &mut Engine, skip: u32, group: u32, x: f32) -> u32 {
    n023_object(e, &[skip, group, x.to_bits()])
}

fn procedure(e: &mut Engine, base: u32, kind: u32, flag_word: u32) -> u32 {
    let procedure = object(e, base, 0x40);
    e.mem.set_u32(procedure + 8, flag_word);
    stub(e, base + 0x34, kind);
    stubs(e, &[base, base + 0x04, base + 0x08, base + 0x0c]);
    procedure
}

fn put_setting(e: &mut Engine, setting: u32, value: f32) {
    e.mem.set_f32(setting + 4, value);
}

fn save_engine(e: &mut Engine) -> std::rc::Rc<std::cell::RefCell<Vec<(u32, u32)>>> {
    e.map(0x011d_e000, 0x3000);
    e.set_global(SAVE_LOAD_GAME, 0x5000u32);
    let written = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let record = written.clone();
    e.register_double(SAVE_LOAD_WRITE, move |e, a| {
        let value = match a[2] {
            1 => u32::from(e.mem.u8(a[1])),
            2 => u32::from(e.mem.u16(a[1])),
            _ => e.mem.u32(a[1]),
        };
        record.borrow_mut().push((a[2], value));
        Ret::default()
    });
    e.register_double(NODE_ITEM_ADDRESS, |_, a| a[0].into_ret());
    e.register_double(NEXT_NODE, |e, a| e.mem.u32(a[0] + 4).into_ret());

    written
}

fn n027_modifier(e: &mut Engine, kind: u8, value: f32) -> u32 {
    let block = e.mem.alloc(8);
    e.mem.set_u8(block, kind);
    e.mem.set_f32(block + 4, value);
    block
}

fn package(e: &mut Engine, threats: &[(u32, u32, u8, u8)]) -> u32 {
    let this = e.mem.alloc(0xb4);
    let list = this + THREAT_INFO_LIST;
    e.mem.set_u32(list, ARRAY_VTABLE);
    let buffer = e.mem.alloc(THREAT_SIZE * 8);
    e.mem.set_u32(list + 4, buffer);
    e.mem.set_u32(list + 8, threats.len() as u32);
    e.mem.set_u32(list + 0xc, 8);
    for (i, (source, target, has_source, has_target)) in threats.iter().enumerate() {
        let threat = buffer + THREAT_SIZE * i as u32;
        e.mem.set_u32(threat + THREAT_SOURCE, *source);
        e.mem.set_u32(threat + THREAT_TARGET, *target);
        e.mem.set_u8(threat + THREAT_HAS_SOURCE, *has_source);
        e.mem.set_u8(threat + THREAT_HAS_TARGET, *has_target);
    }
    this
}

fn collection(e: &mut Engine, this: Ptr<ModifierList>, slots: [u32; 2]) -> (u32, u32) {
    let array = e.mem.alloc(8);
    e.mem.set_u32(array, slots[0]);
    e.mem.set_u32(array + 4, slots[1]);
    let collection = e.mem.alloc(4);
    e.mem.set_u32(collection, array);
    e.set(this, ModifierList::pFastModifiers, collection);
    (collection, array)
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
    N025Fixture { state }
}

fn prepare_clear_cover_location_marks_and_releases(e: &mut Engine, stage: u32) -> Vec<u32> {
    n025_engine(e);
    let f = n025_fixture(e, false);
    let cover = e.mem.alloc(0x78);
    e.mem.set_u32(cover + 0x68, 0x99);
    e.set(f.state, CombatState::pCoverLocation, cover);
    n025_stub(e, 0x005d_c960, 1);
    let entry = e.mem.alloc(8);
    n025_stub(e, 0x0069_50d0, entry);
    if stage == 0 {
        return args![f.state, 1u32].to_vec();
    }

    e.call(0x009a_03d0, &args![f.state, 1u32]);

    args![f.state, 1u32].to_vec()
}

fn prepare_clear_secondary_cover_location_uses_its_own_field(e: &mut Engine) -> Vec<u32> {
    n025_engine(e);
    let f = n025_fixture(e, false);
    let cover = e.mem.alloc(0x78);
    e.set(f.state, CombatState::pSecondaryCoverLocation, cover);
    e.set(f.state, CombatState::pCoverLocation, 0x4444);
    args![f.state, 0u32].to_vec()
}

fn prepare_save_size_and_old_save_functions(e: &mut Engine) -> Vec<u32> {
    e.register_double(PACKAGE_SAVE_SIZE, |_, _| 0xfffcu32.into_ret());
    for callee in [
        PACKAGE_SAVE,
        PACKAGE_LOAD_GAME,
        PACKAGE_STEP,
        FORM_SAVE_GAME_DATA_OLD,
        FORM_LOAD_GAME_DATA_OLD,
    ] {
        e.register_double(callee, spectator_nothing);
    }
    args![0x5000u32].to_vec()
}

fn prepare_a_pretend_combatant_gets_a_group_and_a_controller_with_the_flag(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    controller_doubles(e);
    n023_noop(e, &[GROUP_ADD_MEMBER]);
    let m = e.mem.alloc(0x40);
    let actor = n023_object(e, &[0]);
    if stage == 0 {
        return args![m, actor, 3u32].to_vec();
    }

    let _ = e.call(0x0099_23d0, &args![m, actor, 3u32]).u32();

    e.register_double(OPERATOR_NEW, |e, a| {
        if a[0] == 0x188 {
            Ret::default()
        } else {
            e.mem.alloc(a[0]).into_ret()
        }
    });
    args![m, actor, 3u32].to_vec()
}

fn prepare_state_and_procedure_forwarders(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let this = controller(e);
    let _ = e.get(this, CombatController::pCombatState).addr();
    let action = procedure(e, 0x7400_0000, 1, 0);
    let movement = procedure(e, 0x7500_0000, 1, 0);
    e.set(this, CombatController::pActionProcedure, Ptr::new(action));
    e.set(
        this,
        CombatController::pMovementProcedure,
        Ptr::new(movement),
    );
    stubs(
        e,
        &[
            0x0099_a720,
            0x0099_a5e0,
            0x0099_a650,
            0x0099_a680,
            0x0099_a6b0,
            0x0099_a7d0,
            0x0099_a8d0,
            0x004f_ebd0,
            0x7400_001c,
            0x7400_0020,
            0x7500_0020,
            0x7400_0024,
            0x7500_0024,
            0x7400_0028,
            0x7500_0028,
        ],
    );
    e.set(this, CombatController::bDeterminedPowerAttackDeltas, true);
    let signalling = f32::from_bits(0x7f80_0001);
    if stage == 0 {
        return args![this, 5u32].to_vec();
    }

    e.call(0x0097_f6d0, &args![this, 5u32]);
    if stage == 1 {
        return args![this, 6u32].to_vec();
    }

    e.call(0x0097_f720, &args![this, 6u32]);
    e.call(0x0097_f7a0, &args![this, 7u32, 0x1ffu32]);
    e.call(0x0097_f7d0, &args![this, 8u32]);
    e.call(0x0097_f7f0, &args![this, 9u32, signalling]);
    if stage == 2 {
        return args![this, 1u32, 2u32, 3u32, 0x104u32].to_vec();
    }

    e.call(0x0097_f820, &args![this, 1u32, 2u32, 3u32, 0x104u32]);
    if stage == 3 {
        return args![this].to_vec();
    }

    e.call(0x0097_f8c0, &args![this]);
    e.call(0x0097_fd60, &args![this, 10u32]);

    e.set(this, CombatController::pActionProcedure, Ptr::NULL);
    e.set(this, CombatController::pMovementProcedure, Ptr::NULL);
    args![this, 6u32].to_vec()
}

fn prepare_background_procedures_replace_find_and_clear(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let this = controller(e);
    let first = procedure(e, 0x7400_0000, 1, 0);
    let second = procedure(e, 0x7500_0000, 2, 0);
    let replacement = procedure(e, 0x7600_0000, 1, 0);
    set_background(e, this, &[first, second]);
    if stage == 0 {
        return args![this, replacement].to_vec();
    }

    e.call(0x0098_0270, &args![this, replacement]);

    e.call(0x0098_0400, &args![this, 1u32]);
    e.call(0x0098_0400, &args![this, 3u32]);

    e.register_double(0x0084_54f0, |e, a| {
        e.mem.set_u32(a[0] + 8, 0);
        ret(0)
    });
    args![this].to_vec()
}

fn prepare_plan_deleted_after_update(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let this = controller(e);
    stubs(e, &[0x0098_0790, 0x0099_3f70, OPERATOR_DELETE]);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0098_0550, &args![this]);

    e.set(this, CombatController::pCombatPlan, Ptr::new(0x6000));
    args![this].to_vec()
}

fn prepare_set_location_target_ref_and_world_location(e: &mut Engine, stage: u32) -> Vec<u32> {
    n025_engine(e);
    let f = n025_fixture(e, false);
    put_setting(e, LOCATION_TARGET_DISTANCE_SETTING, 7.0);
    sequence_st0(e, 0x0040_4010, vec![50.0, 60.0]);
    let world = e.mem.alloc(16);
    for k in 0..4u32 {
        e.mem.set_u32(world + 4 * k, 0x100 + k);
    }
    n025_stub(e, GET_WORLD_LOCATION, world);
    if stage == 0 {
        return args![f.state, 0x900u32, 2u32, 1.0f32, 2.0f32].to_vec();
    }

    e.call(0x009a_0790, &args![f.state, 0x900u32, 2u32, 1.0f32, 2.0f32]);

    let _ = e.get(f.state, CombatState::pLocationTarget);

    args![f.state, 0u32, 2u32, 1.0f32, 2.0f32].to_vec()
}

fn prepare_actor_notice_reaches_state_procedures_and_stops_combat(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let this = controller(e);
    let _ = e.get(this, CombatController::pCombatState).addr();
    let action = procedure(e, 0x7300_0000, 1, 0);
    let movement = procedure(e, 0x7400_0000, 2, 0);
    e.set(this, CombatController::pActionProcedure, Ptr::new(action));
    e.set(
        this,
        CombatController::pMovementProcedure,
        Ptr::new(movement),
    );
    stubs(
        e,
        &[
            0x0099_a420,
            0x7300_0010,
            0x7400_0010,
            0x0098_6500,
            ACTOR_GET_BLOCKED,
        ],
    );
    if stage == 0 {
        return args![this, 0x9000u32].to_vec();
    }

    e.call(0x0098_0a30, &args![this, 0x9000u32]);

    e.set(this, CombatController::pTarget, Ptr::new(0x9000));
    stub(e, GROUP_CHOOSE_TARGET, 0x9000);
    args![this, 0x9000u32].to_vec()
}

fn prepare_procedure_save_and_load(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let this = controller(e);
    let (buffer, saved) = save_buffer(e);
    let p = procedure(e, 0x7300_0000, 0x0106, 0);
    stub(e, 0x7300_0038, 0);
    let slot = e.mem.alloc(4);
    e.mem.set_u32(slot, p);

    e.call(0x0098_2350, &args![this, slot, buffer]);
    e.mem.set_u32(slot, 0);
    e.call(0x0098_2350, &args![this, slot, buffer]);

    let _bytes: Vec<Vec<u8>> = saved.borrow().iter().map(|(_, b)| b.clone()).collect();

    let buffer = object(e, 0x7600_0000, 0x10);
    e.register_double(LOAD_BYTES, |e, a| {
        e.mem.set_u8(a[1], 4);
        ret(0)
    });
    let made = procedure(e, 0x7700_0000, 4, 0);
    stubs(e, &[0x7700_003c]);
    stub(e, 0x0099_6f10, made);
    if stage == 0 {
        return args![this, slot, buffer].to_vec();
    }

    e.call(0x0098_23c0, &args![this, slot, buffer]);

    e.register_double(LOAD_BYTES, |_, _| ret(0));
    e.mem.set_u32(slot, 0);
    args![this, slot, buffer].to_vec()
}

fn prepare_add_group_member_merges_or_builds_a_controller(e: &mut Engine, stage: u32) -> Vec<u32> {
    controller_doubles(e);
    e.register_double(0x0098_7530, |_, _| 1u32.into_ret());
    n023_noop(e, &[0x0098_6bd0]);
    let m = e.mem.alloc(0x40);
    let group = e.mem.alloc(0x40);

    let controller = n023_object(e, &[0x7100]);
    let member = n023_object(e, &[controller]);
    if stage == 0 {
        return args![m, member, group].to_vec();
    }

    e.call(0x0099_22b0, &args![m, member, group]);

    e.mem.set_u32(controller + 4, group);
    if stage == 1 {
        return args![m, member, group].to_vec();
    }

    e.call(0x0099_22b0, &args![m, member, group]);

    let loner = n023_object(e, &[0]);
    e.register_double(GROUP_ADD_MEMBER, |_, _| Ret::default());
    if stage == 2 {
        return args![m, loner, group].to_vec();
    }

    e.call(0x0099_22b0, &args![m, loner, group]);
    e.register_double(GROUP_ADD_MEMBER, |_, _| 1u32.into_ret());
    args![m, loner, group].to_vec()
}

fn prepare_get_save_size_counts_five_bytes_a_modifier(e: &mut Engine, stage: u32) -> Vec<u32> {
    e.map(0x011e_0000, 0x1000);
    e.set_global(FAST_SLOT_COUNT, 3u32);
    e.register_double(LIST_COUNT, |_, _| 4u32.into_ret());
    let list: Ptr<ModifierList> = e.new_object();
    if stage == 0 {
        return args![list].to_vec();
    }

    e.call(0x0093_7ab0, &args![list]);
    e.set(list, ModifierList::pFastModifiers, 0x100);
    if stage == 1 {
        return args![list].to_vec();
    }

    e.call(0x0093_7ab0, &args![list]);

    e.register_double(LIST_COUNT, |_, _| 0x3334u32.into_ret());
    args![list].to_vec()
}

fn prepare_collection_constructor_clears_one_word_per_slot(e: &mut Engine, stage: u32) -> Vec<u32> {
    b019_engine(e);
    let this = e.mem.alloc(4);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0093_7d70, &args![this]);

    let _ = e.mem.u32(this);

    e.set_global(FAST_SLOT_COUNT, 0u32);
    args![this].to_vec()
}

fn prepare_set_combat_item_stores_a_new_record(e: &mut Engine, stage: u32) -> Vec<u32> {
    n025_engine(e);
    let f = n025_fixture(e, false);
    e.register_double(0x0096_a2d0, |_, a| n025_ret(a[0]));
    if stage == 0 {
        return args![f.state, 2u32, 0x500u32, 0x600u32].to_vec();
    }

    e.call(0x009a_06c0, &args![f.state, 2u32, 0x500u32, 0x600u32]);

    let _ = e.mem.u32(f.state.addr() + 0x198);

    args![f.state, 1u32, 0u32, 0x600u32].to_vec()
}

fn prepare_delete_all_frees_the_items_and_the_fast_collection(e: &mut Engine) -> Vec<u32> {
    b019_engine(e);
    let item = modifier(e, 2, 1.0);
    let this = list(e, &[item]);

    e.register_double(LIST_REMOVE_HEAD, |e, a| {
        e.mem.set_u32(a[0], 0);
        Ret::default()
    });
    let fast = modifier(e, FAST_KIND, 2.0);
    let (_collection, _array) = collection(e, this, [0, fast]);
    args![this].to_vec()
}

fn prepare_targeting_an_actor_sets_the_groups_bit_sign_extended(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let m = n023_manager(e);
    e.register_double(GROUP_NUMBER, |e, a| e.mem.u32(a[0]).into_ret());
    let _ = e.mem.u32(m + 0x10);
    let actor = 0x0002_0000u32;
    let group = |e: &mut Engine, n: u32| {
        let g = e.mem.alloc(4);
        e.mem.set_u32(g, n);
        g
    };
    let g3 = group(e, 3);
    let g33 = group(e, 33);
    let g31 = group(e, 31);
    if stage == 0 {
        return args![m, actor, g3].to_vec();
    }

    e.call(0x0099_2a50, &args![m, actor, g3]);
    if stage == 1 {
        return args![m, actor, g33].to_vec();
    }

    e.call(0x0099_2a50, &args![m, actor, g33]);
    if stage == 2 {
        return args![m, actor, g31].to_vec();
    }

    e.call(0x0099_2a50, &args![m, actor, g31]);
    args![m, actor, g3].to_vec()
}

fn prepare_clearing_a_groups_bit_needs_the_actor_and_the_bit(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let m = n023_manager(e);
    e.register_double(GROUP_NUMBER, |e, a| e.mem.u32(a[0]).into_ret());
    let map = e.mem.u32(m + 0x10);
    let g1 = e.mem.alloc(4);
    e.mem.set_u32(g1, 1);
    if stage == 0 {
        return args![m, 0x30u32, g1].to_vec();
    }

    e.call(0x0099_2b00, &args![m, 0x30u32, g1]);

    e.call(0x0084_4310, &args![map, 0x30u32, 6u32, 1u32]);
    if stage == 1 {
        return args![m, 0x30u32, g1].to_vec();
    }

    e.call(0x0099_2b00, &args![m, 0x30u32, g1]);
    args![m, 0x30u32, g1].to_vec()
}

fn prepare_add_combatant_reuses_or_builds_a_controller(e: &mut Engine, stage: u32) -> Vec<u32> {
    controller_doubles(e);
    e.register_double(GROUP_ADD_MEMBER, |_, _| 1u32.into_ret());
    let m = e.mem.alloc(0x40);
    let target = e.mem.alloc(4);

    let controller = n023_object(e, &[0x7000]);
    let fighter = n023_object(e, &[controller]);
    n023_noop(e, &[GROUP_ADD_TARGET]);
    if stage == 0 {
        return args![m, fighter, target, 9u32, 9u32].to_vec();
    }

    let _r = e
        .call(0x0099_2110, &args![m, fighter, target, 9u32, 9u32])
        .u32();

    let newcomer = n023_object(e, &[0]);
    e.register_double(0x008b_0670, |_, _| Ret::default());
    if stage == 1 {
        return args![m, newcomer, target, 0u32, 0u32].to_vec();
    }

    e.call(0x0099_2110, &args![m, newcomer, target, 0u32, 0u32]);

    e.register_double(0x008b_0670, |_, _| 1u32.into_ret());
    e.register_double(GROUP_ADD_TARGET, |_, _| 1u32.into_ret());
    if stage == 2 {
        return args![m, newcomer, target, 0u32, 0u32].to_vec();
    }

    let _ = e
        .call(0x0099_2110, &args![m, newcomer, target, 0u32, 0u32])
        .u32();

    e.register_double(GROUP_ADD_TARGET, |_, _| Ret::default());
    args![m, newcomer, target, 0u32, 0u32].to_vec()
}

fn prepare_load_game_reads_each_modifier_into_the_list(e: &mut Engine) -> Vec<u32> {
    e.map(0x011d_e000, 0x3000);
    e.set_global(SAVE_LOAD_GAME, 0x5000u32);

    let stream = [2u32, 7, 1.5f32.to_bits(), 9, 4.0f32.to_bits()];
    let mut next = 0usize;
    e.register_double(SAVE_LOAD_READ, move |e, a| {
        let value = stream[next];
        next += 1;
        match a[2] {
            1 => e.mem.set_u8(a[1], value as u8),
            2 => e.mem.set_u16(a[1], value as u16),
            _ => e.mem.set_u32(a[1], value),
        }
        Ret::default()
    });
    e.register_double(OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(MODIFIER_SET_VALUE, |e, a| {
        e.mem.set_u32(a[0] + 4, a[1]);
        Ret::default()
    });

    e.register_double(ACTOR_VALUE_INFO, |_, _| 0u32.into_ret());
    e.register_double(LIST_ADD, |e, a| {
        let n027_modifier = e.mem.u32(a[1]);
        let count = e.mem.u32(a[0] + 8);
        e.mem.set_u32(a[0] + 0x10 + 4 * count, n027_modifier);
        e.mem.set_u32(a[0] + 8, count + 1);
        Ret::default()
    });
    let list = e.mem.alloc(0x20);
    args![list].to_vec()
}

fn prepare_threat_save_and_load(e: &mut Engine, stage: u32) -> Vec<u32> {
    e.register_double(GET_CURRENT_TIME, |_, _| 1000u32.into_ret());
    e.register_double(DIALOGUE_SAVE_FORM_ID, spectator_nothing);
    e.register_double(LOAD_FORM_ID_INTO, spectator_nothing);
    let threat = e.mem.alloc(THREAT_SIZE);
    e.mem.set_u32(threat + THREAT_LAST_PERCEIVED_TIME, 900);
    e.mem.set_u32(threat + THREAT_SOURCE, 0x11);
    e.mem.set_u32(threat + THREAT_TARGET, 0x22);
    let saved = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let sink = saved.clone();
    e.register_double(DIALOGUE_SAVE_DATA, move |e, a| {
        sink.borrow_mut().push((a[1], a[2], e.mem.u32(a[1])));
        Ret::default()
    });
    if stage == 0 {
        return args![threat, 0x55u32].to_vec();
    }

    e.call(0x009f_70b0, &args![threat, 0x55u32]);
    let saved = saved.borrow();
    let _fields: Vec<(u32, u32)> = saved
        .iter()
        .map(|s| (s.0.wrapping_sub(threat), s.1))
        .collect();

    e.register_double(LOAD_BYTES, |e, a| {
        if a[2] == 4 && e.mem.u32(a[1]) == 0 {
            e.mem.set_u32(a[1], 250);
        }
        Ret::default()
    });
    let fresh = e.mem.alloc(THREAT_SIZE);
    e.mem.set_u32(fresh + THREAT_LEVEL, 7);
    args![fresh, 0x55u32].to_vec()
}

fn prepare_package_from_the_process(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let this = controller(e);
    stubs(
        e,
        &[
            PACKAGE_QUERY,
            0x005c_1ae0,
            SET_ACTOR_PACKAGE,
            SET_PACKAGE_STATE,
            0x7200_00b4,
        ],
    );
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0098_1380, &args![this]);

    stub(e, PACKAGE_QUERY, 1);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x0098_1380, &args![this]);

    stub(e, 0x7200_00b4, 1);
    args![this].to_vec()
}

fn prepare_package_from_the_process_runs_update_package_data(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let this = controller(e);
    package_doubles(e, 0);
    stub(e, PACKAGE_QUERY, 1);
    stubs(e, &[0x0070_58c0, 0x005c_1ae0, OPERATOR_DELETE]);
    let state = e.mem.alloc(0x200);
    e.set(this, CombatController::pCombatState, Ptr::new(state));
    let package = e.mem.alloc(0x40);
    e.register_double(0x7200_00b4, move |e, a| {
        e.mem.set_u32(a[2], package);
        ret(0)
    });
    args![this].to_vec()
}

fn prepare_collection_copy_copies_each_used_slot(e: &mut Engine, stage: u32) -> Vec<u32> {
    b019_engine(e);
    let fast = modifier(e, FAST_KIND, 2.0);
    let array = e.mem.alloc(8);
    e.mem.set_u32(array + 4, fast);
    let other = e.mem.alloc(4);
    e.mem.set_u32(other, array);
    let this = e.mem.alloc(4);
    if stage == 0 {
        return args![this, other].to_vec();
    }

    e.call(0x0093_7e10, &args![this, other]);
    let copy = e.mem.u32(this);

    let _ = e.mem.u32(copy + 4);

    e.mem.set_u32(other, 0);
    args![this, other].to_vec()
}

fn prepare_stop_combat_retargets_and_clears_when_no_target_is_left(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let this = controller(e);
    stubs(e, &[0x0098_6500, AFTER_TARGET_CHANGE, ACTOR_SET_BLOCK]);
    e.register_double(SET_TARGET, |e, a| {
        e.mem.set_u32(a[0] + 0xc0, a[1]);
        ret(0)
    });
    stub(e, GROUP_CHOOSE_TARGET, 0);
    stub(e, ACTOR_GET_BLOCKED, 1);
    e.set(this, CombatController::pTarget, Ptr::new(0x3333));
    if stage == 0 {
        return args![this, 0x3333u32].to_vec();
    }

    e.call(0x0097_f4d0, &args![this, 0x3333u32]);

    let _ = e.get(this, CombatController::pCombatGroup).addr();

    stub(e, ACTOR_GET_BLOCKED, 0);
    args![this, 0u32].to_vec()
}

fn prepare_combatant_count_sums_targeting_groups_less_the_players_own(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    group_doubles(e);
    settings(e, &[(RECENT_TARGET_TIME, 5.0)]);
    let a = group(e, 3, true, 10.0);
    let b = group(e, 4, true, 1.0);
    let c = group(e, 7, false, 10.0);
    player(e, b);
    let this = manager(e, 4);
    set_group(e, this, 0, a);
    set_group(e, this, 2, b);
    set_group(e, this, 3, c);
    let recent = e.mem.alloc(4);
    e.mem.set_u32(recent, 99);
    let target = e.mem.alloc(4);
    if stage == 0 {
        return ([this.addr(), target, recent]).to_vec();
    }

    e.call(0x0099_31c0, &[this.addr(), target, recent]);
    if stage == 1 {
        return ([this.addr(), 0, recent]).to_vec();
    }

    e.call(0x0099_31c0, &[this.addr(), 0, recent]);
    ([this.addr(), 0, 0]).to_vec()
}

fn prepare_fast_slot_store_follows_value_and_zero_rule(e: &mut Engine, stage: u32) -> Vec<u32> {
    b019_engine(e);
    let this = list(e, &[]);
    if stage == 0 {
        return args![this, FAST_KIND, 0u32].to_vec();
    }

    e.call(0x0093_7280, &args![this, FAST_KIND, 0u32]);

    let zero = modifier(e, FAST_KIND, 0.0);
    if stage == 1 {
        return args![this, FAST_KIND, zero].to_vec();
    }

    e.call(0x0093_7280, &args![this, FAST_KIND, zero]);

    e.set(this, ModifierList::bZeroValuesAllowed, 1);
    if stage == 2 {
        return args![this, FAST_KIND, zero].to_vec();
    }

    e.call(0x0093_7280, &args![this, FAST_KIND, zero]);

    let _ = fast_slots(e, this);

    let other = modifier(e, FAST_KIND, 3.0);
    args![this, FAST_KIND, other].to_vec()
}

fn prepare_spectator_save_load_and_init(e: &mut Engine, stage: u32) -> Vec<u32> {
    threat_world(e);
    e.register_double(SAVE_LOAD_COUNT_SLOT, |_, _| 5000u32.into_ret());
    e.register_double(GET_CURRENT_TIME, |_, _| 5000u32.into_ret());
    for callee in [
        DIALOGUE_PACKAGE_SAVE_GAME,
        PACKAGE_LOAD_GAME_OV2,
        PACKAGE_INIT_LOAD_GAME,
        DIALOGUE_SAVE_DATA,
        DIALOGUE_SAVE_FORM_ID,
        SAVE_VARIABLE_SIZED_VALUE,
        LOAD_FORM_ID_INTO,
        SET_TARGETED,
    ] {
        e.register_double(callee, spectator_nothing);
    }
    let this = package(e, &[(0, 0, 0, 0), (0, 0, 0, 0)]);
    e.mem.set_u32(this + LAST_PATH_REQUEST_TIME, 4000);
    if stage == 0 {
        return args![this, 0x55u32].to_vec();
    }

    e.call(0x009f_87d0, &args![this, 0x55u32]);

    let saves = spectator_calls_to(e, DIALOGUE_SAVE_DATA);
    let _own: Vec<(u32, u32)> = saves
        .iter()
        .filter(|a| (this..this + 0xb4).contains(&a[1]))
        .map(|a| (a[1] - this, a[2]))
        .collect();

    e.register_double(LOAD_VARIABLE_SIZED_VALUE, |_, _| 3u32.into_ret());
    e.register_double(LOAD_BYTES, |e, a| {
        if a[2] == 4 && e.mem.u32(a[1]) == 0 {
            e.mem.set_u32(a[1], 300);
        }
        Ret::default()
    });
    args![this, 0x55u32].to_vec()
}

fn prepare_sum_member_positions_adds_each_member_position(e: &mut Engine) -> Vec<u32> {
    n025_engine(e);
    let f = n025_fixture(e, true);
    let points = e.mem.alloc(0x10);
    n025_stub(e, 0x005a_4320, 2);
    let first = n025_object(e, 0x20);
    let second = n025_object(e, 0x20);
    n025_sequence(e, 0x0096_8630, vec![first, second]);

    e.register_double(0x0098_9140, |e, a| {
        if a[1] == 1 {
            put_point(e, a[2], 7.0, 8.0, 9.0);
            n025_ret(1)
        } else {
            n025_ret(0)
        }
    });
    let current = e.mem.alloc(12);
    put_point(e, current, 1.0, 2.0, 3.0);
    slot(e, 0x1f4, current);
    let _ = record_point(e, 0x0049_f210, 1, 0);
    args![f.state, points].to_vec()
}

fn prepare_a_null_source_only_deletes_what_this_holds(e: &mut Engine) -> Vec<u32> {
    let _ = copy_fixture(e, 1);
    let this = e.mem.alloc(0x10);
    args![this, 0u32].to_vec()
}

fn prepare_copies_the_fast_modifiers_and_every_item(e: &mut Engine) -> Vec<u32> {
    let _ = copy_fixture(e, 1);
    let this = e.mem.alloc(0x10);
    let second = e.mem.alloc(8);
    e.mem.set_u32(second, 0xbbb0);
    e.mem.set_u32(second + 4, 0);
    let source = e.mem.alloc(0x10);
    e.mem.set_u32(source, 0xaaa0);
    e.mem.set_u32(source + 4, second);
    e.mem.set_u32(source + 0xc, 0x5000);
    args![this, source].to_vec()
}

fn prepare_without_fast_modifiers_only_the_items_are_copied(e: &mut Engine) -> Vec<u32> {
    let _ = copy_fixture(e, 1);
    let this = e.mem.alloc(0x10);
    e.mem.set_u32(this + 0xc, 0x7777);
    let source = e.mem.alloc(0x10);
    e.mem.set_u32(source, 0xccc0);
    args![this, source].to_vec()
}

fn prepare_an_empty_head_ends_the_walk(e: &mut Engine) -> Vec<u32> {
    let _ = copy_fixture(e, 1);
    let this = e.mem.alloc(0x10);
    let source = e.mem.alloc(0x10);
    args![this, source].to_vec()
}

fn prepare_a_failed_allocation_hands_over_a_null_copy(e: &mut Engine) -> Vec<u32> {
    let _ = copy_fixture(e, 0);
    let this = e.mem.alloc(0x10);
    e.mem.set_u32(this + 0xc, 0x7777);
    let source = e.mem.alloc(0x10);
    e.mem.set_u32(source, 0xccc0);
    e.mem.set_u32(source + 0xc, 0x5000);
    args![this, source].to_vec()
}

fn prepare_save_writes_list_then_fast_modifiers_and_the_count(e: &mut Engine) -> Vec<u32> {
    b019_engine(e);
    let a = modifier(e, 3, 1.0);
    let this = list(e, &[a]);
    let fast = modifier(e, FAST_KIND, 2.0);
    collection(e, this, [0, fast]);
    let buffer = 0x9900u32;
    args![this, buffer].to_vec()
}

fn prepare_save_game_writes_the_list_and_fast_slots_and_the_count(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _written = save_engine(e);
    let count_slot = e.mem.alloc(4);
    e.register_double(SAVE_LOAD_COUNT_SLOT, move |_, _| count_slot.into_ret());

    let list: Ptr<ModifierList> = e.new_object();
    let second = e.mem.alloc(8);
    let third = e.mem.alloc(8);
    let a = n027_modifier(e, 1, 1.0);
    let b = n027_modifier(e, 2, 2.0);
    e.mem.set_u32(list.addr(), a);
    e.mem.set_u32(list.addr() + 4, second);
    e.mem.set_u32(second, b);
    e.mem.set_u32(second + 4, third);

    e.set_global(FAST_SLOT_COUNT, 2u32);
    let collection = e.mem.alloc(4);
    let slots = e.mem.alloc(8);
    e.mem.set_u32(collection, slots);
    let c = n027_modifier(e, 3, 3.0);
    e.mem.set_u32(slots, c);
    e.set(list, ModifierList::pFastModifiers, collection);
    if stage == 0 {
        return args![list].to_vec();
    }

    e.call(0x0093_78d0, &args![list]);

    e.set(list, ModifierList::pFastModifiers, 0);
    args![list].to_vec()
}

fn prepare_save_size_counts_the_parts(e: &mut Engine, stage: u32) -> Vec<u32> {
    n026_manager(e, 1, 0x6a, 1, 0);
    let this: Ptr = Ptr::new(e.mem.alloc(0xd0));
    e.register_double(0x0067_8fd0, |_, _| word(0xfff0));
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x009e_f560, &args![this]);
    e.mem.set_u32(this.addr() + 0xa4, 0x99);
    e.register_double(0x0083_bb30, |_, _| word(0x10));
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x009e_f560, &args![this]);
    e.call_log.take();
    let _ = (0x000d_i32 - 0xfff0) as u32;

    let record = e.mem.alloc(0x10);
    e.mem.set_u32(record, 0x1234);
    e.mem.set_u32(record + 5, 0x77);
    n026_manager(e, 0, 0x10, 1, record);
    e.register_double(0x0067_8fd0, |_, _| word(2));
    let form = n026_object(e, 0x0a00_0000, &[(0x130, word(0x0abc))]);
    e.register_double(FORM_FOR_ID, move |_, _| word(form));
    let this: Ptr = Ptr::new(e.mem.alloc(0xd0));
    args![this].to_vec()
}

fn prepare_init_load_game_moves_resolved_keys_into_a_new_map(e: &mut Engine) -> Vec<u32> {
    nearby_doubles(e);
    map_vtable(e, ACTOR_MAP_VTABLE);
    e.register_double(OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(BUCKETS_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
    n023_noop(
        e,
        &[
            FILL_BYTES,
            MAP_REMOVE_ALL,
            virtual_slot(0x900),
            0x0098_e990,
            0x009a_5c40,
        ],
    );
    e.register_double(0x0048_39c0, |_, a| (a[0] + 1).into_ret());
    e.register_double(0x00ec_43fb, |_, a| {
        u32::from(a[0] == 0x101).wrapping_mul(0x9101).into_ret()
    });
    let m = crowd(e, &[(0x100, 5), (0x200, 6)]);
    e.mem.set_u32(MAP_VTABLE, virtual_slot(0x900));
    let _ = e.mem.u32(m + 0x10);
    let table = e.mem.alloc(8);
    e.mem.set_u32(table, 0x6000);
    e.mem.set_u32(m + 0x38, table);
    e.mem.set_u32(m + 0x3c, 2);
    e.mem.set_u32(m + 0x14, 0x6200);
    e.register_double(GROUP_COUNT, |e, a| e.mem.u32(a[0] + 0x3c).into_ret());
    e.register_double(GROUP_SLOT, |e, a| {
        (e.mem.u32(a[0] + 0x38) + 4 * a[1]).into_ret()
    });
    let buffer = 0x9000u32;
    args![m, buffer].to_vec()
}

fn prepare_update_look_at_target_picks_the_highest_slot_or_the_path(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let this = controller(e);
    let _ = attacker(e, this);
    stubs(e, &[ACTOR_SET_LOOK_AT_TARGET, ACTOR_CLEAR_LOOK_AT_TARGET]);
    e.register_double(SETTING_VALUE, |_, a| ret(a[0]));
    e.map(0x011c_e000, 0x1000);
    for i in 0..6u32 {
        e.mem.set_u32(this.addr() + 0x128 + 4 * i, 0x10 + i);
    }

    e.mem.set_u8(this.addr() + 0x140, 2);
    e.mem.set_u8(this.addr() + 0x141, 2);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0098_1740, &args![this]);

    e.set(this, CombatController::cIgnoreLookAtTarget, 2);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x0098_1740, &args![this]);

    e.mem.set_u8(this.addr() + 0x140, 0);
    e.mem.set_u8(this.addr() + 0x141, 0);
    e.mem.set_f32(LOOK_AHEAD_SETTING, 256.0);
    stub(e, 0x008b_3bd0, 1);
    stub(e, 0x008b_3960, 1);
    e.register_double(0x7100_04d8, |e, a| {
        for (i, v) in [100.0f32, 200.0, 10.0].iter().enumerate() {
            e.mem.set_f32(a[1] + 4 * i as u32, *v);
        }
        ret(a[1])
    });
    e.register_double(0x009a_8250, |e, a| {
        e.mem.set_f32(a[0] + 8, 50.0);
        ret(a[0])
    });
    let position = e.mem.alloc(12);
    e.mem.set_f32(position + 8, 20.0);
    stub(e, 0x7100_01f4, position);
    if stage == 2 {
        return args![this].to_vec();
    }

    e.call(0x0098_1740, &args![this]);

    stub(e, 0x008b_3bd0, 0);
    if stage == 3 {
        return args![this].to_vec();
    }

    e.call(0x0098_1740, &args![this]);

    stub(e, 0x008b_3bd0, 1);
    e.mem.set_f32(LOOK_AHEAD_SETTING, f32::NAN);
    args![this].to_vec()
}

fn prepare_stops_or_starts_a_conversation(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (actor, _process) = conversation_world(e, 0);
    e.register_double(ACTOR_STOP_MOVING, spectator_nothing);
    e.register_double(RANDOM, |_, _| 142u32.into_ret());
    e.map(0x011c_c000, 0x2000);
    e.map(0x0101_2000, 0x1000);
    e.set_global(ZERO, 0.0f64);
    e.register_double(SETTING_VALUE, |_, a| (a[0] + 4).into_ret());
    e.set_global(SPECTATOR_CONVERSATION_CHANCE + 4, 50.0f32);
    e.set_global(SPECTATOR_CONVERSATION_DELAY + 4, 12.0f32);
    e.register_double(TOPIC_GET_TOPIC, |_, _| 0x7070u32.into_ret());
    e.register_double(REFERENCE_STEP, spectator_nothing);
    const CONVERSATION_CLOCK: u32 = 0x011f_6394;
    e.map(CONVERSATION_CLOCK, 0x10);
    e.mem.set_f32(CONVERSATION_CLOCK + 0xc, 0.5);
    let target = watched_target(e, 1);
    let this = package(e, &[(0x11, target, 1, 1)]);

    if stage == 0 {
        return args![this, actor, 0u32].to_vec();
    }

    e.call(0x009f_7d70, &args![this, actor, 0u32]);

    if stage == 1 {
        return args![this, actor, 1u32].to_vec();
    }

    e.call(0x009f_7d70, &args![this, actor, 1u32]);

    if stage == 2 {
        return args![this, actor, 1u32].to_vec();
    }

    e.call(0x009f_7d70, &args![this, actor, 1u32]);

    e.mem.set_f32(this + CONVERSATION_TIMER, 0.0);
    e.register_double(RANDOM, |_, _| 150u32.into_ret());
    if stage == 3 {
        return args![this, actor, 1u32].to_vec();
    }

    e.call(0x009f_7d70, &args![this, actor, 1u32]);

    let hidden = watched_target(e, 0);
    let other = package(e, &[(0x11, hidden, 1, 1)]);
    args![other, actor, 1u32].to_vec()
}

fn prepare_save_game_writes_groups_keys_and_timers_in_order(e: &mut Engine) -> Vec<u32> {
    let this = manager(e, 3);
    set_group(e, this, 0, 0x0060_0000);
    set_group(e, this, 2, 0x0060_0100);
    e.mem.set_u32(this.addr() + 0x14, 0x0062_0000);
    e.mem.set_u32(this.addr() + 0x10, 0x0063_0000);
    let buffer = 0x0064_0000u32;
    let written = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let w = written.clone();
    e.register_double(0x0086_5e50, move |e, a| {
        w.borrow_mut().push(e.mem.u32(a[1]));
        Ret::default()
    });
    e.register_double(0x0086_5f20, |_, _| 0x77u32.into_ret());
    e.register_double(0x0055_9450, |_, a| (a[0] + 1).into_ret());
    e.register_double(0x0072_6070, |_, a| (a[0] + 2).into_ret());
    noop(
        e,
        &[
            0x0098_de90,
            0x0086_5ff0,
            0x009a_59e0,
            0x0086_5df0,
            0x009a_5f90,
            0x009a_5eb0,
        ],
    );

    e.register_double(0x004b_9ba0, |_, _| 2u32.into_ret());
    e.register_double(0x0099_3a80, |e, a| {
        let left = e.mem.u32(a[1]);
        e.mem.set_u32(a[2], 0x13 + left);
        e.mem.set_u32(a[1], left - 1);
        Ret::default()
    });
    e.mem.set_u32(this.addr() + 0x34, 0xabcd);
    ([this.addr(), buffer]).to_vec()
}

fn prepare_an_explosion_goes_ahead_unless_someone_protected_is_caught(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    nearby_doubles(e);
    e.register_double(0x0047_7900, |_, _| Ret {
        st0: 6.0,
        ..Ret::default()
    });
    e.register_double(0x0064_79a0, |_, a| Ret {
        st0: f64::from(f32::from_bits(a[0])),
        ..Ret::default()
    });
    e.register_double(SETTING_VALUE, |_, a| (a[0] + 4).into_ret());
    e.map(EXPLOSION_MIN_DAMAGE, 8);
    e.mem.set_f32(EXPLOSION_MIN_DAMAGE + 4, 2.0);
    e.map(EXPLOSION_MIN_RADIUS, 8);
    e.mem.set_f32(EXPLOSION_MIN_RADIUS + 4, 1.0);
    let reaction = e.mem.alloc(0xac);
    e.register_double(0x008a_7f80, move |_, _| reaction.into_ret());
    let limit = e.mem.alloc(4);
    e.mem.set_u32(limit, 2);
    e.register_double(0x0043_d4d0, move |_, _| limit.into_ret());
    e.register_double(virtual_slot(0x8), |e, a| e.mem.u32(a[0] + 4).into_ret());

    let actor = n023_object(e, &[0; 0x2c]);
    e.mem.set_f32(actor + 0xc, 1.0);
    e.mem.set_u32(actor + 0xa4, VTABLE);
    e.mem.set_u32(actor + 0xa8, 2);
    const EXPLOSION_RADIUS: u32 = 0x78;
    let explosion = e.mem.alloc(EXPLOSION_RADIUS + 4);
    e.mem.set_f32(explosion + EXPLOSION_RADIUS, 3.0);
    let point = e.mem.alloc(12);
    let m = crowd(e, &[(actor, 0)]);
    if stage == 0 {
        return args![m, actor, 0u32, point, 0.5f32].to_vec();
    }

    e.mem.set_f32(explosion + EXPLOSION_RADIUS, 1.0);
    if stage == 1 {
        return args![m, actor, explosion, point, 0.5f32].to_vec();
    }

    e.mem.set_f32(explosion + EXPLOSION_RADIUS, 3.0);

    e.mem.set_f32(EXPLOSION_MIN_RADIUS + 4, 7.0);
    if stage == 2 {
        return args![m, actor, explosion, point, 0.5f32].to_vec();
    }

    e.mem.set_f32(EXPLOSION_MIN_RADIUS + 4, 1.0);

    if stage == 3 {
        return args![m, actor, explosion, point, 0.5f32].to_vec();
    }

    e.mem.set_u32(reaction + 0xa8, 0x20);
    if stage == 4 {
        return args![m, actor, explosion, point, 0.5f32].to_vec();
    }

    let stranger = at(e, 0, 0x55, 2.0);
    let m = crowd(e, &[(actor, 0), (stranger, 0)]);
    if stage == 5 {
        return args![m, actor, explosion, point, 0.5f32].to_vec();
    }

    e.mem.set_u32(reaction + 0xa8, 0xa0);
    if stage == 6 {
        return args![m, actor, explosion, point, 0.5f32].to_vec();
    }

    e.mem.set_u32(reaction + 0xa8, 0x20);
    e.mem.set_u32(limit, 3);
    args![m, actor, explosion, point, 0.5f32].to_vec()
}

fn prepare_save_game_writes_everything_and_the_conversation_indexes_variant_0(
    e: &mut Engine,
) -> Vec<u32> {
    let (conversation, item, response) = [(0u32, 0u32, 0u32), (0x50, 0x60, 0x70), (0x50, 0, 0)][0];

    e.register_double(DIALOGUE_PACKAGE_SAVE_GAME, |_, _| Ret::default());
    e.register_double(DIALOGUE_SAVE_FORM_ID, |_, _| Ret::default());
    e.map(0x7300_0000, 0x10);
    e.register_double(DIALOGUE_SAVE_DATA, |e, a| {
        if a[2] == 2 {
            let n = e.mem.u32(0x7300_0000);
            e.mem.set_u16(0x7300_0004 + 2 * n, e.mem.u16(a[1]));
            e.mem.set_u32(0x7300_0000, n + 1);
        }
        Ret::default()
    });
    e.register_double(CONVERSATION_SAVE_GAME, |_, _| Ret::default());
    e.register_double(CONVERSATION_ITEM_INDEX, |_, _| 3u32.into_ret());
    e.register_double(ITEM_RESPONSE_INDEX, |_, _| 0xffff_0004u32.into_ret());
    let this = e.mem.alloc(0xd0);
    e.mem.set_u32(this + 0xa4, conversation);
    e.mem.set_u32(this + 0xa8, item);
    e.mem.set_u32(this + 0xac, response);
    e.mem.set_u32(this + 0x94, 0x1001);
    args![this, 0x8000u32].to_vec()
}

fn prepare_save_game_writes_everything_and_the_conversation_indexes_variant_1(
    e: &mut Engine,
) -> Vec<u32> {
    let (conversation, item, response) = [(0u32, 0u32, 0u32), (0x50, 0x60, 0x70), (0x50, 0, 0)][1];

    e.register_double(DIALOGUE_PACKAGE_SAVE_GAME, |_, _| Ret::default());
    e.register_double(DIALOGUE_SAVE_FORM_ID, |_, _| Ret::default());
    e.map(0x7300_0000, 0x10);
    e.register_double(DIALOGUE_SAVE_DATA, |e, a| {
        if a[2] == 2 {
            let n = e.mem.u32(0x7300_0000);
            e.mem.set_u16(0x7300_0004 + 2 * n, e.mem.u16(a[1]));
            e.mem.set_u32(0x7300_0000, n + 1);
        }
        Ret::default()
    });
    e.register_double(CONVERSATION_SAVE_GAME, |_, _| Ret::default());
    e.register_double(CONVERSATION_ITEM_INDEX, |_, _| 3u32.into_ret());
    e.register_double(ITEM_RESPONSE_INDEX, |_, _| 0xffff_0004u32.into_ret());
    let this = e.mem.alloc(0xd0);
    e.mem.set_u32(this + 0xa4, conversation);
    e.mem.set_u32(this + 0xa8, item);
    e.mem.set_u32(this + 0xac, response);
    e.mem.set_u32(this + 0x94, 0x1001);
    args![this, 0x8000u32].to_vec()
}

fn prepare_save_game_writes_everything_and_the_conversation_indexes_variant_2(
    e: &mut Engine,
) -> Vec<u32> {
    let (conversation, item, response) = [(0u32, 0u32, 0u32), (0x50, 0x60, 0x70), (0x50, 0, 0)][2];

    e.register_double(DIALOGUE_PACKAGE_SAVE_GAME, |_, _| Ret::default());
    e.register_double(DIALOGUE_SAVE_FORM_ID, |_, _| Ret::default());
    e.map(0x7300_0000, 0x10);
    e.register_double(DIALOGUE_SAVE_DATA, |e, a| {
        if a[2] == 2 {
            let n = e.mem.u32(0x7300_0000);
            e.mem.set_u16(0x7300_0004 + 2 * n, e.mem.u16(a[1]));
            e.mem.set_u32(0x7300_0000, n + 1);
        }
        Ret::default()
    });
    e.register_double(CONVERSATION_SAVE_GAME, |_, _| Ret::default());
    e.register_double(CONVERSATION_ITEM_INDEX, |_, _| 3u32.into_ret());
    e.register_double(ITEM_RESPONSE_INDEX, |_, _| 0xffff_0004u32.into_ret());
    let this = e.mem.alloc(0xd0);
    e.mem.set_u32(this + 0xa4, conversation);
    e.mem.set_u32(this + 0xa8, item);
    e.mem.set_u32(this + 0xac, response);
    e.mem.set_u32(this + 0x94, 0x1001);
    args![this, 0x8000u32].to_vec()
}

fn prepare_init_load_rebuilds_an_old_conversation(e: &mut Engine) -> Vec<u32> {
    n026_manager(e, 0, 0x10, 0, 0);
    let this: Ptr = Ptr::new(e.mem.alloc(0xd0));
    e.mem.set_u32(this.addr() + 0x94, 0x11);
    e.mem.set_u32(this.addr() + 0xb0, 0x12);
    e.mem.set_u32(this.addr() + 0xb4, 0x13);
    e.mem.set_u32(this.addr() + 0x8c, 0x14);
    e.mem.set_u32(this.addr() + 0xa4, 0x99);
    e.mem.set_u32(this.addr() + 0xa8, 2);
    e.mem.set_u32(this.addr() + 0xac, 0xffff);
    quiet(e, &[0x0067_96c0, 0x0083_c8a0]);
    e.register_double(FORM_FOR_ID, |_, a| (a[0] + 0x100).into_ret());
    e.register_double(RT_DYNAMIC_CAST, |_, a| (a[0] + 0x1000).into_ret());
    e.register_double(OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(0x0083_b850, |_, a| a[0].into_ret());
    e.register_double(ITEM_BY_INDEX, |_, a| (0x5000 + a[1]).into_ret());
    args![this].to_vec()
}

fn prepare_nearby_actors_are_counted_by_kind(e: &mut Engine, stage: u32) -> Vec<u32> {
    nearby_doubles(e);
    let group = e.mem.alloc(4);
    e.mem.set_u32(group, 3);
    let me = at(e, 0, group, 1.0);
    let friend = at(e, 0, group, 2.0);
    let marked = at(e, 0, 0x55, 3.0);
    let stranger = at(e, 0, 0x55, 4.0);
    let far = at(e, 0, 0x55, 100.0);
    let busy = at(e, 1, 0x55, 1.0);
    let m = crowd(
        e,
        &[
            (me, 0),
            (friend, 0),
            (marked, 8),
            (stranger, 0x10),
            (far, 0),
            (busy, 0),
            (0, 0),
        ],
    );
    let outs = e.mem.alloc(16);
    if stage == 0 {
        return args![
            m,
            0.0f32,
            0.0f32,
            0.0f32,
            10.0f32,
            0.5f32,
            me,
            outs,
            outs + 4,
            outs + 8,
            outs + 12
        ]
        .to_vec();
    }

    let _ = e
        .call(
            0x0099_2ba0,
            &args![
                m,
                0.0f32,
                0.0f32,
                0.0f32,
                10.0f32,
                0.5f32,
                me,
                outs,
                outs + 4,
                outs + 8,
                outs + 12
            ],
        )
        .u32();

    let _counts: Vec<u32> = (0..4).map(|i| e.mem.u32(outs + 4 * i)).collect();

    let loner = at(e, 0, 0, 1.0);
    let m = crowd(e, &[(loner, 0), (marked, 8)]);
    e.mem.set_u32(outs + 12, 0);
    args![
        m,
        0.0f32,
        0.0f32,
        0.0f32,
        10.0f32,
        0.5f32,
        loner,
        0u32,
        0u32,
        0u32,
        outs + 12
    ]
    .to_vec()
}

fn prepare_new_load_restores_the_conversation(e: &mut Engine) -> Vec<u32> {
    let this: Ptr = Ptr::new(e.mem.alloc(0xd0));
    let buffer = n026_object(e, 0x0a10_0000, &[(0, word(3))]);
    quiet(e, &[0x0067_98c0, LOAD_FORM_ID_INTO, 0x0083_c330]);
    e.register_double(LOAD_FORM_ID, |_, _| word(0x21));
    e.register_double(LOAD_FORM_ID_INTO, |_, _| word(0x21));
    e.register_double(FORM_FOR_ID, |_, a| (a[0] + 1).into_ret());
    e.register_double(RT_DYNAMIC_CAST, |_, a| (a[0] + 1).into_ret());
    e.register_double(LOAD_BYTES, |e, a| {
        match a[2] {
            1 => e.mem.set_u8(a[1], 1),
            2 => e.mem.set_u16(a[1], 4),
            _ => {}
        }
        Ret::default()
    });
    e.register_double(OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(CONVERSATION_CONSTRUCTOR, |_, a| a[0].into_ret());
    e.register_double(ITEM_BY_INDEX, |_, a| (0x5000 + a[1]).into_ret());
    e.register_double(RESPONSE_BY_INDEX, |_, a| (0x6000 + a[1]).into_ret());
    args![this, buffer].to_vec()
}

fn prepare_save_game_writes_every_field_in_order(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let this = controller(e);
    let (buffer, saved) = save_buffer(e);
    let a = this.addr();
    stubs(
        e,
        &[
            0x0067_97c0,
            0x0086_5df0,
            0x009a_17a0,
            0x0086_5f60,
            0x0099_48f0,
            0x009a_5eb0,
            0x7300_0038,
            0x7400_0038,
        ],
    );
    stub(e, 0x0072_6070, 0x0102_0304);
    stub(e, 0x0059_bb30, 0x1234_5609);
    let action = procedure(e, 0x7300_0000, 3, 0);
    let background = procedure(e, 0x7400_0000, 7, 0);
    e.set(this, CombatController::pActionProcedure, Ptr::new(action));
    set_background(e, this, &[background]);
    e.set(this, CombatController::pTarget, Ptr::new(0x9000));
    e.set(this, CombatController::pCombatPlan, Ptr::new(0x6000));
    e.set(this, CombatController::pCurrentAction, Ptr::new(0x6100));
    e.set(this, CombatController::iCurrentActionValue, 0x0a0b_0c0d);
    e.set(this, CombatController::cUseIronSights, -1);
    if stage == 0 {
        return args![this, buffer].to_vec();
    }

    e.call(0x0098_19f0, &args![this, buffer]);

    let saved = saved.borrow();
    let _bytes: Vec<Vec<u8>> = saved.iter().map(|(_, b)| b.clone()).collect();

    let _fields: Vec<(u32, usize)> = saved[6..]
        .iter()
        .map(|(addr, b)| (addr - a, b.len()))
        .collect();

    drop(saved);

    e.set(this, CombatController::pCombatPlan, Ptr::NULL);
    e.set(this, CombatController::pCurrentAction, Ptr::NULL);
    let (buffer, _saved) = save_buffer(e);
    args![this, buffer].to_vec()
}

fn prepare_set_target_first_target_starts_dialogue(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let this = controller(e);
    set_target_doubles(e);
    let _ = e.get(this, CombatController::pCombatGroup).addr();
    let _ = e.get(this, CombatController::pCombatState).addr();
    let _ = attacker(e, this);
    if stage == 0 {
        return args![this, 0x9000u32].to_vec();
    }

    e.call(0x0098_0830, &args![this, 0x9000u32]);

    args![this, 0x9000u32].to_vec()
}

fn prepare_set_target_losing_the_target_and_destructing(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let this = controller(e);
    set_target_doubles(e);
    let _ = e.get(this, CombatController::pCombatGroup).addr();
    let _ = attacker(e, this);
    e.set(this, CombatController::pTarget, Ptr::new(0x9000));
    if stage == 0 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x0098_0830, &args![this, 0u32]);

    e.set(this, CombatController::bDestructing, true);
    args![this, 0x9100u32].to_vec()
}

fn prepare_load_game_reads_every_field_in_order(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let this = controller(e);
    let a = this.addr();
    let (buffer, reads) = load_buffer(e, 10, 1, 2);
    e.mem.set_u32(COMBAT_MANAGER, 0x5100);
    e.mem.set_u32(ACTION_TABLE + 8, 0xacac);
    stubs(
        e,
        &[
            0x0067_98c0,
            0x0086_48e0,
            0x009a_2040,
            0x0086_4a60,
            0x006f_2290,
            0x0099_49a0,
            0x009a_5f20,
        ],
    );
    stub(e, 0x0099_1d60, 0x5200);
    stub(e, OPERATOR_NEW, 0x5300);
    stub(e, 0x0099_3d60, 0x5400);
    stub(e, PLAN_GOAL, 0x5500);
    if stage == 0 {
        return args![this, buffer].to_vec();
    }

    e.call(0x0098_1d00, &args![this, buffer]);

    let reads = reads.borrow();
    let _fields: Vec<(u32, u32)> = reads[5..]
        .iter()
        .map(|(addr, size)| (addr - a, *size))
        .collect();

    drop(reads);

    let other = controller(e);
    let (buffer, _reads) = load_buffer(e, 9, 0, 0xff);
    args![other, buffer].to_vec()
}

fn prepare_init_load_game_resolves_actors_and_rejoins_the_group(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let this = controller(e);
    let _ = e.get(this, CombatController::pCombatGroup).addr();
    let _ = e.get(this, CombatController::pCombatState).addr();
    e.register_double(WORD_AT_1C_GETTER, |e, a| ret(e.mem.u32(a[0] + 0x1c)));
    let manager = e.mem.alloc(0x40);
    e.mem.set_u32(manager + 0x1c, 0x5000);
    e.mem.set_u32(COMBAT_MANAGER, manager);
    e.set(this, CombatController::pAttacker, Ptr::new(0x0001_0001));
    e.set(this, CombatController::pTarget, Ptr::new(0x0001_0002));
    e.register_double(0x0048_39c0, |_, a| ret(a[0] + 0x1000_0000));
    e.register_double(RT_DYNAMIC_CAST, |_, a| ret(a[0] + 0x100));
    let action = procedure(e, 0x7300_0000, 1, 0);
    let background = procedure(e, 0x7400_0000, 7, 0);
    e.set(this, CombatController::pActionProcedure, Ptr::new(action));
    set_background(e, this, &[background]);
    e.set(this, CombatController::pCombatPlan, Ptr::new(0x6000));
    stubs(
        e,
        &[
            0x0067_9a90,
            TARGET_MAP_ADD_ATTACKER,
            0x7300_0040,
            0x7400_0040,
            0x009a_2a30,
            0x0045_34f0,
            0x0098_6a80,
            0x0098_67d0,
            0x0098_6410,
            GROUP_INCREMENT_ATTACKER_COUNT,
        ],
    );
    stub(e, 0x0099_1e80, 0x5800);
    let buffer = 0x7777u32;
    if stage == 0 {
        return args![this, buffer].to_vec();
    }

    e.call(0x0098_2080, &args![this, buffer]);

    let _ = 0x1001_0101;
    let _ = 0x1001_0102;

    e.set(this, CombatController::pTarget, Ptr::NULL);
    stub(e, 0x0098_6a80, 1);
    args![this, buffer].to_vec()
}

fn prepare_expires_drops_and_refreshes_threats(e: &mut Engine) -> Vec<u32> {
    event_world(e);
    e.register_double(GET_CURRENT_TIME, |_, _| 10_000u32.into_ret());
    e.map(0x011c_d000, 0x1000);
    e.map(0x0101_7000, 0x1000);
    e.set_global(THOUSAND, 1000.0f64);
    e.register_double(SETTING_VALUE, |_, a| (a[0] + 4).into_ret());
    e.set_global(SPECTATOR_THREAT_REFRESH + 4, 5.0f32);
    e.register_double(FORM_FLAG_20, |_, _| Ret::default());
    e.register_double(THREAT_REFRESH, spectator_nothing);
    e.register_double(PACKAGE_UPDATE, spectator_nothing);
    e.register_double(ACTOR_PROCESS, |_, _| Ret::default());

    let gone = spectator_object(e, 0x10, &[(SLOT_ACTOR_0X22C, 0x0675_0000)]);
    e.register_double(0x0675_0000, |_, _| 1u32.into_ret());
    let here = spectator_object(
        e,
        0x10,
        &[
            (SLOT_ACTOR_0X22C, 0x0675_0004),
            (SLOT_ACTOR_0X230, 0x0675_0004),
            (SLOT_ACTOR_0X234, 0x0675_0004),
        ],
    );
    e.register_double(0x0675_0004, spectator_nothing);

    let source = spectator_object(
        e,
        0x10,
        &[
            (SLOT_ACTOR_0X218, 0x0675_0008),
            (SLOT_ACTOR_TARGET, 0x0675_000c),
        ],
    );
    e.register_double(0x0675_0008, spectator_nothing);
    e.register_double(0x0675_000c, move |_, _| here.into_ret());
    let this = package(
        e,
        &[
            (0, 0, 0, 0),
            (0, gone, 0, 1),
            (source, here, 1, 1),
            (0, 0, 0, 0),
        ],
    );

    e.mem
        .set_u32(threat(e, this, 0) + THREAT_LAST_PERCEIVED_TIME, 4000);

    e.mem
        .set_u32(threat(e, this, 1) + THREAT_LAST_PERCEIVED_TIME, 7000);
    e.mem
        .set_u32(threat(e, this, 2) + THREAT_LAST_PERCEIVED_TIME, 7000);
    e.mem
        .set_u32(threat(e, this, 3) + THREAT_LAST_PERCEIVED_TIME, 9000);
    let actor = e.mem.alloc(0x80);
    args![this, actor].to_vec()
}

fn prepare_find_available_cover_asks_the_cover_map_then_searches(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    n025_engine(e);
    let f = n025_fixture(e, true);
    let info = e.mem.alloc(0x3c);
    e.mem.set_u32(info + 0x30, 9);
    let cover = e.mem.alloc(0x78);
    let location = e.mem.alloc(0x20);
    let manager = e.mem.alloc(0x40);
    e.mem.set_u32(COMBAT_MANAGER, manager);
    n025_stub(e, 0x0096_11e0, 0x7700);
    e.mem.set_u32(cover + 0x68, 0x55);
    e.mem.set_u32(cover + 4, 3);
    e.mem.set_u8(cover + 0x75, 1);
    n025_stub(e, 0x0098_35d0, 1);
    if stage == 0 {
        return args![f.state, info, cover, location, 3u32, 0x900u32, 0.0f32, 4u32].to_vec();
    }

    n025_stub(e, 0x0098_35d0, 0);
    put_setting(e, 0x011c_e618, 100.0);
    put_setting(e, 0x011c_f6e8, 300.0);
    n025_stub_st0(e, 0x0049_5460, 50.0);
    e.mem.set_u32(cover + 4, 6);

    n025_stub_st0(e, 0x004a_7290, 0.0);
    args![f.state, info, cover, location, 6u32, 0x900u32, 0.0f32, 4u32].to_vec()
}

fn prepare_old_load_reads_by_version_variant_0(e: &mut Engine) -> Vec<u32> {
    let version = [0x10u32, 0x6a][0];

    n026_manager(e, 1, version, 0, 0);
    let this: Ptr = Ptr::new(e.mem.alloc(0xd0));
    quiet(e, &[0x0067_9340, 0x0083_bec0]);
    e.register_double(OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(CONVERSATION_CONSTRUCTOR, |_, a| a[0].into_ret());
    e.register_double(SAVE_LOAD_READ, |e, a| {
        if a[2] == 4 {
            e.mem.set_u32(a[1], 0x1111);
        }
        Ret::default()
    });
    e.register_double(LOAD_NUMERIC_ID, |e, a| {
        e.mem.set_u32(a[1], 0x0d00);
        Ret::default()
    });
    e.register_double(FORM_LOAD_GAME_DATA_OLD, |e, a| {
        match a[2] {
            4 => e.mem.set_u32(a[1], 0x0e00_0000),
            2 => e.mem.set_u16(a[1], 0xffff),
            _ => {}
        }
        Ret::default()
    });
    e.register_double(FORM_FOR_ID, |_, a| (a[0] + 1).into_ret());
    e.register_double(RT_DYNAMIC_CAST, |_, a| (a[0] + 1).into_ret());
    args![this].to_vec()
}

fn prepare_old_load_reads_by_version_variant_1(e: &mut Engine) -> Vec<u32> {
    let version = [0x10u32, 0x6a][1];

    n026_manager(e, 1, version, 0, 0);
    let this: Ptr = Ptr::new(e.mem.alloc(0xd0));
    quiet(e, &[0x0067_9340, 0x0083_bec0]);
    e.register_double(OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(CONVERSATION_CONSTRUCTOR, |_, a| a[0].into_ret());
    e.register_double(SAVE_LOAD_READ, |e, a| {
        if a[2] == 4 {
            e.mem.set_u32(a[1], 0x1111);
        }
        Ret::default()
    });
    e.register_double(LOAD_NUMERIC_ID, |e, a| {
        e.mem.set_u32(a[1], 0x0d00);
        Ret::default()
    });
    e.register_double(FORM_LOAD_GAME_DATA_OLD, |e, a| {
        match a[2] {
            4 => e.mem.set_u32(a[1], 0x0e00_0000),
            2 => e.mem.set_u16(a[1], 0xffff),
            _ => {}
        }
        Ret::default()
    });
    e.register_double(FORM_FOR_ID, |_, a| (a[0] + 1).into_ret());
    e.register_double(RT_DYNAMIC_CAST, |_, a| (a[0] + 1).into_ret());
    args![this].to_vec()
}

fn prepare_old_save_writes_ids_and_the_block_length(e: &mut Engine) -> Vec<u32> {
    let _ = n026_manager(e, 1, 0x6a, 0, 0);
    let this: Ptr = Ptr::new(e.mem.alloc(0xd0));
    e.mem.set_u32(this.addr() + 0x94, 0x0c00_0000);
    e.mem.set_u32(this.addr() + 0xb4, 0x0c10_0000);
    e.mem.set_u32(this.addr() + 0xa4, 0x0c20_0000);
    e.mem.set_u32(this.addr() + 0xa8, 0x0c30_0000);
    quiet(e, &[0x0067_9120, 0x0083_bc80]);
    e.register_double(0x0084_e3a0, |_, a| (a[0] >> 16).into_ret());
    e.register_double(0x0083_bb30, |_, _| word(3));
    e.register_double(CONVERSATION_ITEM_INDEX, |_, _| word(0xab));

    let saved = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let into = saved.clone();
    e.register_double(FORM_SAVE_GAME_DATA_OLD, move |e, a| {
        into.borrow_mut().push((a[1], a[2], e.mem.u32(a[1])));
        Ret::default()
    });
    let ids = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let id_list = ids.clone();
    e.register_double(SAVE_NUMERIC_ID, move |e, a| {
        id_list.borrow_mut().push(e.mem.u32(a[1]));
        Ret::default()
    });
    args![this].to_vec()
}

fn prepare_combat_state_skips_the_search_when_the_timer_has_not_run_out(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let this = combat_state(e, 0, 1.0);
    e.register_double(TIMER_EXPIRED, |_, _| Ret::default());
    if stage == 0 {
        return ([this.addr()]).to_vec();
    }

    e.call(0x0099_2d90, &[this.addr()]);
    let this = combat_state(e, 0, -f32::MAX);
    e.register_double(TIMER_EXPIRED, |_, _| Ret::default());
    if stage == 1 {
        return ([this.addr()]).to_vec();
    }

    e.call(0x0099_2d90, &[this.addr()]);

    let this = combat_state(e, 0, f32::NAN);
    object_test(e, true);
    ([this.addr()]).to_vec()
}

fn prepare_a_recent_target_group_with_weak_members_sets_the_state(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let this = combat_state(e, 1, -f32::MAX);
    let g = group(e, 2, true, 1.0);
    set_group(e, this, 0, g);
    let member_table = e.mem.alloc(0x430);
    e.mem.set_u32(member_table + 0x428, 0x0090_3000);
    let with_process = e.mem.alloc(4);
    e.mem.set_u32(with_process, member_table);
    let without = e.mem.alloc(4);
    e.mem.set_u32(without, member_table);
    e.register_double(GROUP_MEMBER, move |_, a| {
        [with_process, without][a[1] as usize].into_ret()
    });
    e.register_double(0x0096_70f0, |_, _| 1u32.into_ret());
    e.register_double(0x0090_3000, move |_, a| {
        let process = if a[0] == with_process {
            0x0066_0000u32
        } else {
            0
        };
        process.into_ret()
    });
    e.register_double(0x0058_6150, |_, a| a[0].into_ret());
    e.register_double(0x0045_3700, |_, _| Ret {
        st0: 2.0,
        ..Ret::default()
    });
    if stage == 0 {
        return ([this.addr()]).to_vec();
    }

    e.call(0x0099_2d90, &[this.addr()]);

    e.mem.set_f32(COMBAT_STRENGTH_RATIO_LIMIT + 4, 6.0);
    ([this.addr()]).to_vec()
}

fn prepare_a_nearby_group_keeps_the_state_set(e: &mut Engine) -> Vec<u32> {
    let this = combat_state(e, 1, 1.0);
    let g = group(e, 0, false, 0.0);
    set_group(e, this, 0, g);
    e.register_double(0x0099_31a0, |_, _| 1u32.into_ret());
    e.register_double(0x0098_9880, |_, a| {
        u32::from(f32::from_bits(a[2]) == 100.0).into_ret()
    });
    ([this.addr()]).to_vec()
}

fn prepare_losing_the_reason_restarts_or_clears_the_stamp(e: &mut Engine, stage: u32) -> Vec<u32> {
    let this = combat_state(e, 1, 1.0);
    e.register_double(TIMER_RUNNING, |_, _| Ret::default());
    if stage == 0 {
        return ([this.addr()]).to_vec();
    }

    e.call(0x0099_2d90, &[this.addr()]);
    e.call_log.take();

    e.register_double(TIMER_RUNNING, |_, _| 1u32.into_ret());
    ([this.addr()]).to_vec()
}

fn prepare_a_far_group_adds_its_strength_once_a_member_was_seen(e: &mut Engine) -> Vec<u32> {
    let this = combat_state(e, 2, -f32::MAX);
    let g = group(e, 1, false, 0.0);
    set_group(e, this, 0, g);
    set_group(e, this, 1, g);
    e.register_double(0x0099_31a0, |_, _| 1u32.into_ret());
    e.register_double(0x0098_9880, |_, a| {
        u32::from(f32::from_bits(a[2]) == 200.0).into_ret()
    });
    e.register_double(GROUP_MEMBER, |_, _| 0x0067_0000u32.into_ret());
    e.register_double(0x0096_70f0, |_, _| 1u32.into_ret());
    e.register_double(0x0098_cb30, |_, _| Ret {
        st0: 3.0,
        ..Ret::default()
    });

    ([this.addr()]).to_vec()
}

fn prepare_centers_the_event_on_the_positions(e: &mut Engine, stage: u32) -> Vec<u32> {
    event_world(e);
    let this = package(e, &[(0, 0, 0, 0), (1, 2, 1, 1), (3, 0, 0, 1)]);
    let first = threat(e, this, 1);
    set_point(e, first + THREAT_SOURCE_POSITION, [0.0, 0.0, 0.0]);
    set_point(e, first + THREAT_TARGET_POSITION, [4.0, 2.0, 0.0]);
    let second = threat(e, this, 2);
    set_point(e, second + THREAT_TARGET_POSITION, [-4.0, 6.0, 0.0]);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x009f_76e0, &args![this]);

    let empty = package(e, &[(1, 0, 0, 0)]);
    if stage == 1 {
        return args![empty].to_vec();
    }

    e.call(0x009f_76e0, &args![empty]);

    let none = package(e, &[]);
    args![none].to_vec()
}

fn prepare_a_single_source_sets_both_bounds(e: &mut Engine) -> Vec<u32> {
    event_world(e);
    let this = package(e, &[(1, 0, 1, 0)]);
    let only = threat(e, this, 0);
    set_point(e, only + THREAT_SOURCE_POSITION, [7.0, 8.0, 9.0]);
    args![this].to_vec()
}

fn prepare_constructor_sets_defaults_and_updates_package_data(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    stubs(
        e,
        &[
            0x0067_07c0,
            0x0098_2430,
            0x0090_6f60,
            0x0063_3c90,
            0x0040_1050,
            COMBAT_TIMER_START,
            FILL_BYTES,
            0x0067_0fc0,
            0x0098_4f60,
            0x0098_0ae0,
        ],
    );
    state_constructor_world(e);
    let block = e.mem.alloc(0x22c);
    stub(e, OPERATOR_NEW, block);
    e.set_global(CONTROLLER_COUNT, 13i32);
    let this: Ptr<CombatController> = e.new_object();
    let attacker = object(e, 0x7100_0000, 0x100);
    let process = object(e, 0x7200_0000, 0x40);
    e.mem.set_u32(attacker + 0x68, process);
    stub(e, 0x7200_022c, 0x55);
    if stage == 0 {
        return args![this, attacker, 0x0070_0000u32, 0u32].to_vec();
    }

    let _ = e.call(0x0097_d3a0, &args![this, attacker, 0x0070_0000u32, 0u32]);

    stub(e, OPERATOR_NEW, 0);
    let other: Ptr<CombatController> = e.new_object();
    args![other, 0u32, 0u32, 7u32].to_vec()
}

fn prepare_h16_seams_in_the_constructor_variant_0(e: &mut Engine, stage: u32) -> Vec<u32> {
    use engine_core::extend::{jip_patches, Owner, SiteSlot};
    let word = [
        0,
        jip_patches::FIXES,
        jip_patches::INSTALLED,
        jip_patches::INSTALLED | jip_patches::FIXES,
    ][0];

    let with_attacker = [true, false][0];

    engine(e);
    stubs(
        e,
        &[
            0x0067_07c0,
            0x0098_2430,
            0x0090_6f60,
            0x0063_3c90,
            0x0040_1050,
            COMBAT_TIMER_START,
            FILL_BYTES,
            0x0067_0fc0,
            0x0098_4f60,
            0x0098_0ae0,
        ],
    );
    state_constructor_world(e);
    let block = e.mem.alloc(0x22c);
    stub(e, OPERATOR_NEW, block);
    e.on_site(
        SiteSlot::new(Owner::Jip, 0x0097_d55f),
        record_controller_clear,
    );
    e.on_site(
        SiteSlot::new(Owner::Jip, 0x0097_d71f),
        record_controller_setup,
    );
    e.set_jip_patches(word);
    HOOK_REQUESTS.with(|s| s.borrow_mut().clear());

    let this: Ptr<CombatController> = Ptr::new(e.mem.alloc(0x18c));
    let attacker = if with_attacker {
        object(e, 0x7100_0000, 0x100)
    } else {
        0
    };
    if stage == 0 {
        return args![this, attacker, 0x0070_0000u32, 0x55u32].to_vec();
    }

    e.call(0x0097_d3a0, &args![this, attacker, 0x0070_0000u32, 0x55u32]);

    HOOK_REQUESTS.with(|s| s.borrow_mut().clear());

    let with_attacker = [true, false][1];

    engine(e);
    stubs(
        e,
        &[
            0x0067_07c0,
            0x0098_2430,
            0x0090_6f60,
            0x0063_3c90,
            0x0040_1050,
            COMBAT_TIMER_START,
            FILL_BYTES,
            0x0067_0fc0,
            0x0098_4f60,
            0x0098_0ae0,
        ],
    );
    state_constructor_world(e);
    let block = e.mem.alloc(0x22c);
    stub(e, OPERATOR_NEW, block);
    e.set_jip_patches(word);
    HOOK_REQUESTS.with(|s| s.borrow_mut().clear());

    let this: Ptr<CombatController> = Ptr::new(e.mem.alloc(0x18c));
    let attacker = if with_attacker {
        object(e, 0x7100_0000, 0x100)
    } else {
        0
    };
    args![this, attacker, 0x0070_0000u32, 0x55u32].to_vec()
}

fn prepare_h16_seams_in_the_constructor_variant_1(e: &mut Engine, stage: u32) -> Vec<u32> {
    use engine_core::extend::{jip_patches, Owner, SiteSlot};
    let word = [
        0,
        jip_patches::FIXES,
        jip_patches::INSTALLED,
        jip_patches::INSTALLED | jip_patches::FIXES,
    ][1];

    let with_attacker = [true, false][0];

    engine(e);
    stubs(
        e,
        &[
            0x0067_07c0,
            0x0098_2430,
            0x0090_6f60,
            0x0063_3c90,
            0x0040_1050,
            COMBAT_TIMER_START,
            FILL_BYTES,
            0x0067_0fc0,
            0x0098_4f60,
            0x0098_0ae0,
        ],
    );
    state_constructor_world(e);
    let block = e.mem.alloc(0x22c);
    stub(e, OPERATOR_NEW, block);
    e.on_site(
        SiteSlot::new(Owner::Jip, 0x0097_d55f),
        record_controller_clear,
    );
    e.on_site(
        SiteSlot::new(Owner::Jip, 0x0097_d71f),
        record_controller_setup,
    );
    e.set_jip_patches(word);
    HOOK_REQUESTS.with(|s| s.borrow_mut().clear());

    let this: Ptr<CombatController> = Ptr::new(e.mem.alloc(0x18c));
    let attacker = if with_attacker {
        object(e, 0x7100_0000, 0x100)
    } else {
        0
    };
    if stage == 0 {
        return args![this, attacker, 0x0070_0000u32, 0x55u32].to_vec();
    }

    e.call(0x0097_d3a0, &args![this, attacker, 0x0070_0000u32, 0x55u32]);

    HOOK_REQUESTS.with(|s| s.borrow_mut().clear());

    let with_attacker = [true, false][1];

    engine(e);
    stubs(
        e,
        &[
            0x0067_07c0,
            0x0098_2430,
            0x0090_6f60,
            0x0063_3c90,
            0x0040_1050,
            COMBAT_TIMER_START,
            FILL_BYTES,
            0x0067_0fc0,
            0x0098_4f60,
            0x0098_0ae0,
        ],
    );
    state_constructor_world(e);
    let block = e.mem.alloc(0x22c);
    stub(e, OPERATOR_NEW, block);
    e.set_jip_patches(word);
    HOOK_REQUESTS.with(|s| s.borrow_mut().clear());

    let this: Ptr<CombatController> = Ptr::new(e.mem.alloc(0x18c));
    let attacker = if with_attacker {
        object(e, 0x7100_0000, 0x100)
    } else {
        0
    };
    args![this, attacker, 0x0070_0000u32, 0x55u32].to_vec()
}

fn prepare_h16_seams_in_the_constructor_variant_2(e: &mut Engine, stage: u32) -> Vec<u32> {
    use engine_core::extend::{jip_patches, Owner, SiteSlot};
    let word = [
        0,
        jip_patches::FIXES,
        jip_patches::INSTALLED,
        jip_patches::INSTALLED | jip_patches::FIXES,
    ][2];

    let with_attacker = [true, false][0];

    engine(e);
    stubs(
        e,
        &[
            0x0067_07c0,
            0x0098_2430,
            0x0090_6f60,
            0x0063_3c90,
            0x0040_1050,
            COMBAT_TIMER_START,
            FILL_BYTES,
            0x0067_0fc0,
            0x0098_4f60,
            0x0098_0ae0,
        ],
    );
    state_constructor_world(e);
    let block = e.mem.alloc(0x22c);
    stub(e, OPERATOR_NEW, block);
    e.on_site(
        SiteSlot::new(Owner::Jip, 0x0097_d55f),
        record_controller_clear,
    );
    e.on_site(
        SiteSlot::new(Owner::Jip, 0x0097_d71f),
        record_controller_setup,
    );
    e.set_jip_patches(word);
    HOOK_REQUESTS.with(|s| s.borrow_mut().clear());

    let this: Ptr<CombatController> = Ptr::new(e.mem.alloc(0x18c));
    let attacker = if with_attacker {
        object(e, 0x7100_0000, 0x100)
    } else {
        0
    };
    if stage == 0 {
        return args![this, attacker, 0x0070_0000u32, 0x55u32].to_vec();
    }

    e.call(0x0097_d3a0, &args![this, attacker, 0x0070_0000u32, 0x55u32]);

    HOOK_REQUESTS.with(|s| s.borrow_mut().clear());

    let with_attacker = [true, false][1];

    engine(e);
    stubs(
        e,
        &[
            0x0067_07c0,
            0x0098_2430,
            0x0090_6f60,
            0x0063_3c90,
            0x0040_1050,
            COMBAT_TIMER_START,
            FILL_BYTES,
            0x0067_0fc0,
            0x0098_4f60,
            0x0098_0ae0,
        ],
    );
    state_constructor_world(e);
    let block = e.mem.alloc(0x22c);
    stub(e, OPERATOR_NEW, block);
    e.set_jip_patches(word);
    HOOK_REQUESTS.with(|s| s.borrow_mut().clear());

    let this: Ptr<CombatController> = Ptr::new(e.mem.alloc(0x18c));
    let attacker = if with_attacker {
        object(e, 0x7100_0000, 0x100)
    } else {
        0
    };
    args![this, attacker, 0x0070_0000u32, 0x55u32].to_vec()
}

fn prepare_h16_seams_in_the_constructor_variant_3(e: &mut Engine, stage: u32) -> Vec<u32> {
    use engine_core::extend::{jip_patches, Owner, SiteSlot};
    let word = [
        0,
        jip_patches::FIXES,
        jip_patches::INSTALLED,
        jip_patches::INSTALLED | jip_patches::FIXES,
    ][3];

    let with_attacker = [true, false][0];

    engine(e);
    stubs(
        e,
        &[
            0x0067_07c0,
            0x0098_2430,
            0x0090_6f60,
            0x0063_3c90,
            0x0040_1050,
            COMBAT_TIMER_START,
            FILL_BYTES,
            0x0067_0fc0,
            0x0098_4f60,
            0x0098_0ae0,
        ],
    );
    state_constructor_world(e);
    let block = e.mem.alloc(0x22c);
    stub(e, OPERATOR_NEW, block);
    e.on_site(
        SiteSlot::new(Owner::Jip, 0x0097_d55f),
        record_controller_clear,
    );
    e.on_site(
        SiteSlot::new(Owner::Jip, 0x0097_d71f),
        record_controller_setup,
    );
    e.set_jip_patches(word);
    HOOK_REQUESTS.with(|s| s.borrow_mut().clear());

    let this: Ptr<CombatController> = Ptr::new(e.mem.alloc(0x18c));
    let attacker = if with_attacker {
        object(e, 0x7100_0000, 0x100)
    } else {
        0
    };
    if stage == 0 {
        return args![this, attacker, 0x0070_0000u32, 0x55u32].to_vec();
    }

    e.call(0x0097_d3a0, &args![this, attacker, 0x0070_0000u32, 0x55u32]);

    HOOK_REQUESTS.with(|s| s.borrow_mut().clear());

    let with_attacker = [true, false][1];

    engine(e);
    stubs(
        e,
        &[
            0x0067_07c0,
            0x0098_2430,
            0x0090_6f60,
            0x0063_3c90,
            0x0040_1050,
            COMBAT_TIMER_START,
            FILL_BYTES,
            0x0067_0fc0,
            0x0098_4f60,
            0x0098_0ae0,
        ],
    );
    state_constructor_world(e);
    let block = e.mem.alloc(0x22c);
    stub(e, OPERATOR_NEW, block);
    e.set_jip_patches(word);
    HOOK_REQUESTS.with(|s| s.borrow_mut().clear());

    let this: Ptr<CombatController> = Ptr::new(e.mem.alloc(0x18c));
    let attacker = if with_attacker {
        object(e, 0x7100_0000, 0x100)
    } else {
        0
    };
    args![this, attacker, 0x0070_0000u32, 0x55u32].to_vec()
}

fn prepare_save_combat_state_saves_the_state(e: &mut Engine) -> Vec<u32> {
    n025_engine(e);
    let f = n025_fixture(e, false);
    let me = f.state.addr();
    e.mem.set_f32(me + 0x108, -f32::MAX);
    e.mem.set_f32(me + 0x144, 3.0);
    e.register_double(0x006a_7f50, |e, a| n025_st0(f64::from(e.mem.f32(a[0]))));
    let cover = e.mem.alloc(0x78);
    e.mem.set_u32(cover + 0x14, N025_VTABLE);
    e.set(f.state, CombatState::pCoverLocation, cover);
    let record = e.mem.alloc(8);
    e.mem.set_u32(record, 0x11);
    e.mem.set_u32(record + 4, 0x22);
    e.mem.set_u32(me + 0x190 + 8, record);
    let flags = Rc::new(RefCell::new(vec![]));
    let seen = flags.clone();
    e.register_double(DIALOGUE_SAVE_DATA, move |e, a| {
        let own = (me..me + 0x22c).contains(&a[1]) || (cover..cover + 0x78).contains(&a[1]);
        if a[2] == 1 && !own {
            seen.borrow_mut().push(e.mem.u8(a[1]));
        }
        n025_ret(0)
    });
    args![f.state, 0x8000u32].to_vec()
}

fn prepare_load_combat_state_loads_the_state(e: &mut Engine, stage: u32) -> Vec<u32> {
    n025_engine(e);
    let f = n025_fixture(e, false);
    let me = f.state.addr();
    let buffer = n025_object(e, 0x40);
    slot(e, 0x0, 0x14);
    e.register_double(0x0048_39c0, |_, a| n025_ret(a[0]));
    e.register_double(0x00ec_43fb, |_, a| n025_ret(a[3]));

    let mut bytes = 0u32;
    e.register_double(LOAD_BYTES, move |e, a| {
        if a[2] == 1 && !(me..me + 0x22c).contains(&a[1]) {
            let value = if bytes % 2 == 0 { 0x10 } else { 1 };
            bytes += 1;
            e.mem.set_u8(a[1], value);
        } else if a[1] == me + 4 {
            e.mem.set_u32(a[1], u32::MAX);
        }
        n025_ret(0)
    });
    let array = me + 0x24;
    e.mem.set_u32(array, N025_VTABLE);
    n025_stub(e, N025_SLOTS + 4, 0x4400);
    n025_stub(e, LOAD_VARIABLE_SIZED_VALUE, 0);
    e.register_double(0x0096_a2d0, |_, a| n025_ret(a[0]));
    if stage == 0 {
        return args![f.state, buffer].to_vec();
    }

    e.call(0x009a_2040, &args![f.state, buffer]);

    let _ = e.get(f.state, CombatState::pCombatLocation);

    let _ = e.mem.u32(me + 0x190);

    slot(e, 0x0, 0xe);
    args![f.state, buffer].to_vec()
}

fn prepare_update_package_data_without_package_clears_and_drops_the_item(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let this = controller(e);
    package_doubles(e, 0);
    let state = e.mem.alloc(0x200);
    e.set(this, CombatController::pCombatState, Ptr::new(state));
    e.mem.set_u32(state + 0x198, 0x7777);
    e.mem.set_u32(this.addr() + 0x1c, 0x0200_0000);
    let item = e.mem.alloc(4);
    e.mem.set_u8(item, 1);
    stub(e, 0x0070_58c0, item);
    stubs(e, &[0x009a_0a40, OPERATOR_DELETE]);
    if stage == 0 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x0098_0ae0, &args![this, 0u32]);

    e.mem.set_u8(item, 2);
    e.mem.set_u32(this.addr() + 0x1c, 0);
    let package = e.mem.alloc(0x40);
    args![this, package].to_vec()
}

fn prepare_update_package_data_combat_item_and_distance_types(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let this = controller(e);
    let package = package_doubles(e, 0x0200_0000);
    let _ = e.get(this, CombatController::pCombatState).addr();

    stub(e, 0x0041_ca90, 0);
    stub(e, 0x007a_f430, 0x5555);
    if stage == 0 {
        return args![this, package].to_vec();
    }

    e.call(0x0098_0ae0, &args![this, package]);

    let data = e.mem.alloc(0x10);
    e.mem.set_u32(data + 8, 3);
    e.mem.set_u32(package + 0x30, data);
    stub(e, 0x0041_ca90, 7);
    stub(e, 0x0056_6950, 1);
    e.mem.set_f32(0x011c_ed7c, 2.0);
    e.mem.set_f32(0x011c_e6a8, 10.0);
    e.mem.set_f32(0x011c_e588, 1.0);
    if stage == 1 {
        return args![this, package].to_vec();
    }

    e.call(0x0098_0ae0, &args![this, package]);

    stub(e, 0x0056_6950, 0);
    e.mem.set_f32(0x011c_eafc, 4.0);
    e.mem.set_f32(0x011c_efcc, 1.0);
    e.mem.set_f32(0x011c_e218, 5.0);
    args![this, package].to_vec()
}

fn prepare_update_package_data_location_for_type_e(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let this = controller(e);
    let package = package_doubles(e, 0x0400_0000);
    let _ = e.get(this, CombatController::pCombatState).addr();
    e.mem.set_u32(package + 0x2c, 0x2c2c);
    stub(e, 0x0067_8ca0, 2);
    stub(e, 0x0041_ca90, 0x0e);
    stub(e, 0x0090_1c50, 1);
    stub(e, 0x0067_6280, 50);
    e.mem.set_f32(0x011c_e630, 0.5);
    e.mem.set_f32(0x011c_ec10, 5.0);
    stub(e, 0x7200_009c, 0x6000);
    stub(e, 0x0054_ddd0, 0x7000);
    stub(e, 0x7200_0098, 0x9898);
    if stage == 0 {
        return args![this, package].to_vec();
    }

    e.call(0x0098_0ae0, &args![this, package]);

    let _ = attacker(e, this);

    e.mem.set_u16(package + 0x24, 4);
    stub(e, 0x0090_1c50, 0);
    if stage == 1 {
        return args![this, package].to_vec();
    }

    e.call(0x0098_0ae0, &args![this, package]);

    e.mem.set_u16(package + 0x24, 0);
    stub(e, 0x7200_009c, 0);
    stub(e, 0x7200_00a0, 0x7100);
    args![this, package].to_vec()
}

fn prepare_update_package_data_other_types_use_the_radius(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let this = controller(e);
    let package = package_doubles(e, 0x0600_0000);
    let _ = e.get(this, CombatController::pCombatState).addr();
    let me = attacker(e, this);
    stub(e, 0x0041_ca90, 3);

    stub(e, 0x7200_0094, me);
    let data = e.mem.alloc(0x10);
    e.mem.set_u32(data + 8, 12);
    e.mem.set_u32(package + 0x30, data);
    stub(e, 0x0068_0020, 0x8888);
    if stage == 0 {
        return args![this, package].to_vec();
    }

    e.call(0x0098_0ae0, &args![this, package]);

    stub(e, 0x0041_ca90, 0x12);
    stub(e, 0x7200_0094, 0x4444);
    args![this, package].to_vec()
}

fn prepare_choose_cover_candidate_chooses_a_candidate(e: &mut Engine) -> Vec<u32> {
    n025_engine(e);
    let m = covered_move(e);
    e.mem.set_u32(COMBAT_MANAGER, 0x6000);
    args![m.request, 64.0f32, 0u32].to_vec()
}

fn prepare_choose_cover_candidate_rejects_and_refreshes(e: &mut Engine, stage: u32) -> Vec<u32> {
    n025_engine(e);
    let m = covered_move(e);

    n025_stub(e, 0x0071_9b20, 0);
    if stage == 0 {
        return args![m.request, 64.0f32, 0u32].to_vec();
    }

    e.call(0x0099_d480, &args![m.request, 64.0f32, 0u32]);

    n025_stub(e, 0x0071_9b20, u32::MAX);
    sequence_st0(e, 0x004a_7290, vec![1_000_000.0, 100.0, 5000.0]);
    n025_stub_st0(e, 0x009a_5670, 1.0);
    if stage == 1 {
        return args![m.request, 64.0f32, 1u32].to_vec();
    }

    e.call(0x0099_d480, &args![m.request, 64.0f32, 1u32]);

    sequence_st0(e, 0x004a_7290, vec![100.0]);
    args![m.request, 64.0f32, 0u32].to_vec()
}

fn prepare_update_does_nothing_when_disabled_or_stopping(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let this = controller(e);
    e.set_global(UPDATE_ENABLED, 0u8);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0097_da50, &args![this]);

    e.set_global(UPDATE_ENABLED, 1u8);
    e.set(this, CombatController::bStoppingCombat, true);
    args![this].to_vec()
}

fn prepare_update_hands_over_to_slot_434_when_asked(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let this = controller(e);
    update_doubles(e);
    stub(e, 0x0098_1450, 1);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0097_da50, &args![this]);

    stub(e, 0x0098_1450, 0);
    let target = object(e, 0x7300_0000, 0x40);
    stub(e, 0x7300_022c, 1);
    stub(e, 0x7300_02e8, 0);
    e.set(this, CombatController::pTarget, Ptr::new(target));
    args![this].to_vec()
}

fn prepare_update_runs_procedures_and_deletes_finished_background_ones(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let this = controller(e);
    update_doubles(e);
    e.set(this, CombatController::bFirstUpdate, true);
    let action = procedure(e, 0x7400_0000, 1, 0);
    e.set(this, CombatController::pActionProcedure, Ptr::new(action));
    let finished = procedure(e, 0x7500_0000, 2, 1);
    let running = procedure(e, 0x7600_0000, 3, 0);
    set_background(e, this, &[finished, running]);
    e.set(this, CombatController::cUseIronSights, 1);
    e.set(this, CombatController::eLowState, 7);
    args![this].to_vec()
}

fn prepare_update_replans_when_the_plan_timer_fires(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let this = controller(e);
    update_doubles(e);
    e.set(this, CombatController::bFirstUpdate, true);
    stub(e, 0x008d_7f80, 1);
    stub(e, 0x0049_3bb0, 0);
    let plan = e.mem.alloc(0x20);
    stub(e, PLANNER_PLAN, plan);
    stub(e, PLAN_GOAL, 0x4444);
    stub(e, 0x0044_edb0, u32::MAX);
    stub(e, GROUP_CHOOSE_TARGET, 0x5555);
    stubs(
        e,
        &[
            0x0084_54f0,
            SET_TARGET,
            0x0048_3710,
            0x0098_2480,
            0x009a_a470,
            0x00aa_53f0,
            0x0099_58b0,
            0x0053_7e90,
            0x0099_5830,
            0x0099_5910,
            0x00aa_5460,
            0x0098_2530,
            0x009a_0680,
            0x009a_03d0,
            COMBAT_TIMER_START,
            PLAN_START,
            0x0099_a9a0,
        ],
    );
    args![this].to_vec()
}
fn record_controller_clear(e: &mut Engine, a: &[u32]) -> Option<u32> {
    let before = e.call_log.as_ref().map_or(0, Vec::len);
    HOOK_REQUESTS.with(|s| s.borrow_mut().push((0x0097_d55f, a.to_vec(), before)));
    Some(0x40)
}
fn record_controller_setup(e: &mut Engine, a: &[u32]) -> Option<u32> {
    let before = e.call_log.as_ref().map_or(0, Vec::len);
    HOOK_REQUESTS.with(|s| s.borrow_mut().push((0x0097_d71f, a.to_vec(), before)));

    e.mem.set_u32(a[1] + 0x188, 0x24);
    None
}

#[test]
fn decision_combat_state_clear_cover_location() {
    Diff::new(entry!(
        0x009a_03d0,
        combat_decisions::combat_state_clear_cover_location(Ptr<CombatState>, u8)
    ))
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_clear_cover_location_marks_and_releases(e, 0),
        1 => prepare_clear_cover_location_marks_and_releases(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn decision_combat_state_clear_secondary_cover_location() {
    Diff::new(entry!(
        0x009a_0470,
        combat_decisions::combat_state_clear_secondary_cover_location(Ptr<CombatState>, u8)
    ))
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_clear_secondary_cover_location_uses_its_own_field(e))
    .run()
    .assert_same();
}

#[test]
fn decision_spectator_save_size() {
    Diff::new(entry!(0x009f_86f0, combat_decisions::spectator_save_size(Ptr) -> u16))
        .goes_by_address(DECISION_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_save_size_and_old_save_functions(e))
        .run()
        .assert_same();
}

#[test]
fn decision_combat_manager_add_pretend_combatant() {
    Diff::new(entry!(0x0099_23d0, combat_decisions::combat_manager_add_pretend_combatant(Ptr, Ptr, u32) -> u32))
       .goes_by_address(DECISION_CALLS)

       .inputs(&[Input::Of(&[0,1])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_a_pretend_combatant_gets_a_group_and_a_controller_with_the_flag(e, 0),
1=>prepare_a_pretend_combatant_gets_a_group_and_a_controller_with_the_flag(e, 1),
_=>unreachable!(),
})
       .goes_by_address(&[0x0098_67d0])
       .run().assert_same();
}

#[test]
fn decision_notify_active_procedure() {
    Diff::new(entry!(
        0x0097_f8c0,
        combat_decisions::notify_active_procedure(Ptr<CombatController>)
    ))
    .goes_by_address(&[0x0099_a8d0])
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_state_and_procedure_forwarders(e, 3))
    .run()
    .assert_same();
}

#[test]
fn decision_notify_combat_state() {
    Diff::new(entry!(
        0x0097_f720,
        combat_decisions::notify_combat_state(Ptr<CombatController>, u32)
    ))
    .goes_by_address(&[0x0099_a5e0])
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_state_and_procedure_forwarders(e, 1),
        1 => prepare_state_and_procedure_forwarders(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn decision_reset_attack_deltas() {
    Diff::new(entry!(
        0x0097_f6d0,
        combat_decisions::reset_attack_deltas(Ptr<CombatController>, u32)
    ))
    .goes_by_address(&[0x0099_a720])
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_state_and_procedure_forwarders(e, 0))
    .run()
    .assert_same();
}

#[test]
fn decision_replace_background_procedures() {
    Diff::new(entry!(
        0x0098_0360,
        combat_decisions::replace_background_procedures(Ptr<CombatController>)
    ))
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_background_procedures_replace_find_and_clear(e, 1))
    .run()
    .assert_same();
}

#[test]
fn decision_send_combat_event() {
    Diff::new(entry!(
        0x0097_f820,
        combat_decisions::send_combat_event(Ptr<CombatController>, u32, u32, u32, u8)
    ))
    .goes_by_address(&[0x0099_a7d0])
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_state_and_procedure_forwarders(e, 2))
    .run()
    .assert_same();
}

#[test]
fn decision_release_combat_plan() {
    Diff::new(entry!(
        0x0098_0550,
        combat_decisions::release_combat_plan(Ptr<CombatController>)
    ))
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_plan_deleted_after_update(e, 0),
        1 => prepare_plan_deleted_after_update(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn decision_combat_state_set_location_target_ref() {
    Diff::new(entry!(
        0x009a_0790,
        combat_decisions::combat_state_set_location_target_ref(Ptr<CombatState>, u32, u8, f32, f32)
    ))
    .goes_by_address(DECISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_set_location_target_ref_and_world_location(e, 0),
        1 => prepare_set_location_target_ref_and_world_location(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn decision_notify_actor_detected() {
    Diff::new(entry!(
        0x0098_0a30,
        combat_decisions::notify_actor_detected(Ptr<CombatController>, Ptr)
    ))
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_actor_notice_reaches_state_procedures_and_stops_combat(e, 0),
        1 => prepare_actor_notice_reaches_state_procedures_and_stops_combat(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn decision_load_combat_procedure() {
    Diff::new(entry!(
        0x0098_23c0,
        combat_decisions::load_combat_procedure(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(&[0x0099_6f10])
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_procedure_save_and_load(e, 0),
        1 => prepare_procedure_save_and_load(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn decision_combat_manager_add_group_member() {
    Diff::new(entry!(0x0099_22b0, combat_decisions::combat_manager_add_group_member(Ptr, Ptr, Ptr) -> u32))
       .goes_by_address(&[0x0098_6bd0])
       .goes_by_address(DECISION_CALLS)


       .inputs(&[Input::Of(&[0,1,2,3])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_add_group_member_merges_or_builds_a_controller(e, 0),
1=>prepare_add_group_member_merges_or_builds_a_controller(e, 1),
2=>prepare_add_group_member_merges_or_builds_a_controller(e, 2),
3=>prepare_add_group_member_merges_or_builds_a_controller(e, 3),
_=>unreachable!(),
})
       .goes_by_address(&[0x0098_67d0, 0x0098_7530])
       .run().assert_same();
}

#[test]
fn decision_modifier_list_get_save_size() {
    Diff::new(entry!(
        0x0093_7ab0,
        combat_decisions::modifier_list_get_save_size(Ptr<ModifierList>) -> u16
    ))
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_get_save_size_counts_five_bytes_a_modifier(e, 0),
        1 => prepare_get_save_size_counts_five_bytes_a_modifier(e, 1),
        2 => prepare_get_save_size_counts_five_bytes_a_modifier(e, 2),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x005a_e380])
    .run()
    .assert_same();
}

#[test]
fn decision_construct_modifier_collection() {
    Diff::new(entry!(0x0093_7d70, combat_decisions::construct_modifier_collection(Ptr) -> Ptr))
        .goes_by_address(DECISION_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_collection_constructor_clears_one_word_per_slot(e, 0),
            1 => prepare_collection_constructor_clears_one_word_per_slot(e, 1),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x0093_7fd0])
        .run()
        .assert_same();
}

#[test]
fn decision_combat_state_set_combat_item() {
    Diff::new(entry!(
        0x009a_06c0,
        combat_decisions::combat_state_set_combat_item(Ptr<CombatState>, u32, u32, u32)
    ))
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_set_combat_item_stores_a_new_record(e, 0),
        1 => prepare_set_combat_item_stores_a_new_record(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn decision_modifier_list_delete_all_modifiers() {
    Diff::new(entry!(
        0x0093_70b0,
        combat_decisions::modifier_list_delete_all_modifiers(Ptr<ModifierList>)
    ))
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_delete_all_frees_the_items_and_the_fast_collection(e))
    .run()
    .assert_same();
}

#[test]
fn decision_combat_manager_target_localactor() {
    Diff::new(entry!(
        0x0099_2a50,
        combat_decisions::combat_manager_target_localactor(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_targeting_an_actor_sets_the_groups_bit_sign_extended(e, 0),
        1 => prepare_targeting_an_actor_sets_the_groups_bit_sign_extended(e, 1),
        2 => prepare_targeting_an_actor_sets_the_groups_bit_sign_extended(e, 2),
        3 => prepare_targeting_an_actor_sets_the_groups_bit_sign_extended(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn decision_clear_group_flag() {
    Diff::new(entry!(
        0x0099_2b00,
        combat_decisions::clear_group_flag(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_clearing_a_groups_bit_needs_the_actor_and_the_bit(e, 0),
        1 => prepare_clearing_a_groups_bit_needs_the_actor_and_the_bit(e, 1),
        2 => prepare_clearing_a_groups_bit_needs_the_actor_and_the_bit(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn decision_combat_controller_add_background_procedure() {
    Diff::new(entry!(
        0x0098_0270,
        combat_decisions::combat_controller_add_background_procedure(Ptr<CombatController>, Ptr)
    ))
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_background_procedures_replace_find_and_clear(e, 0))
    .run()
    .assert_same();
}

#[test]
fn decision_combat_manager_add_combatant() {
    Diff::new(entry!(0x0099_2110, combat_decisions::combat_manager_add_combatant(Ptr, Ptr, Ptr, u32, u32) -> u32))
       .goes_by_address(&[0x0098_6410])
       .goes_by_address(DECISION_CALLS)

       .inputs(&[Input::Of(&[0,1,2,3])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_add_combatant_reuses_or_builds_a_controller(e, 0),
1=>prepare_add_combatant_reuses_or_builds_a_controller(e, 1),
2=>prepare_add_combatant_reuses_or_builds_a_controller(e, 2),
3=>prepare_add_combatant_reuses_or_builds_a_controller(e, 3),
_=>unreachable!(),
})
       .goes_by_address(&[0x0098_67d0])
       .run().assert_same();
}

#[test]
fn decision_modifier_list_load_game() {
    Diff::new(entry!(
        0x0093_79c0,
        combat_decisions::modifier_list_load_game(Ptr<ModifierList>)
    ))
    .goes_by_address(&[0x0093_75b0])
    .goes_by_address(DECISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_load_game_reads_each_modifier_into_the_list(e))
    .run()
    .assert_same();
}

#[test]
fn decision_spectator_threat_info_load_game() {
    Diff::new(entry!(
        0x009f_7170,
        combat_decisions::spectator_threat_info_load_game(Ptr, Ptr)
    ))
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_threat_save_and_load(e, 1))
    .run()
    .assert_same();
}

#[test]
fn decision_current_process_package() {
    Diff::new(entry!(
        0x0098_1380,
        combat_decisions::current_process_package(Ptr<CombatController>)
    ))
    .goes_by_address(DECISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_package_from_the_process(e, 0),
        1 => prepare_package_from_the_process(e, 1),
        2 => prepare_package_from_the_process(e, 2),
        3 => prepare_package_from_the_process_runs_update_package_data(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn decision_spectator_threat_info_save_game() {
    Diff::new(entry!(
        0x009f_70b0,
        combat_decisions::spectator_threat_info_save_game(Ptr, Ptr)
    ))
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_threat_save_and_load(e, 0))
    .run()
    .assert_same();
}

#[test]
fn decision_copy_modifier_collection() {
    Diff::new(entry!(0x0093_7e10, combat_decisions::copy_modifier_collection(Ptr, Ptr) -> Ptr))
        .goes_by_address(DECISION_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_collection_copy_copies_each_used_slot(e, 0),
            1 => prepare_collection_copy_copies_each_used_slot(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn decision_combat_controller_stop_combat() {
    Diff::new(entry!(
        0x0097_f4d0,
        combat_decisions::combat_controller_stop_combat(Ptr<CombatController>, Ptr) -> bool
    ))
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_stop_combat_retargets_and_clears_when_no_target_is_left(e, 0),
        1 => prepare_stop_combat_retargets_and_clears_when_no_target_is_left(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn decision_combat_manager_get_combatant_count() {
    Diff::new(entry!(0x0099_31c0, combat_decisions::combat_manager_get_combatant_count(Ptr, Ptr, Ptr) -> u32))
       .goes_by_address(&[0x0043_5e00])
       .goes_by_address(DECISION_CALLS)

       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_combatant_count_sums_targeting_groups_less_the_players_own(e, 0),
1=>prepare_combatant_count_sums_targeting_groups_less_the_players_own(e, 1),
2=>prepare_combatant_count_sums_targeting_groups_less_the_players_own(e, 2),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn decision_store_modifier_slot() {
    Diff::new(entry!(
        0x0093_7280,
        combat_decisions::store_modifier_slot(Ptr<ModifierList>, i8, u32)
    ))
    .goes_by_address(&[0x0093_8060])
    .goes_by_address(DECISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_fast_slot_store_follows_value_and_zero_rule(e, 0),
        1 => prepare_fast_slot_store_follows_value_and_zero_rule(e, 1),
        2 => prepare_fast_slot_store_follows_value_and_zero_rule(e, 2),
        3 => prepare_fast_slot_store_follows_value_and_zero_rule(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn decision_spectator_package_load_game() {
    Diff::new(entry!(
        0x009f_8900,
        combat_decisions::spectator_package_load_game(Ptr, Ptr)
    ))
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_spectator_save_load_and_init(e, 1))
    .run()
    .assert_same();
}

#[test]
fn decision_spectator_package_save_game() {
    Diff::new(entry!(
        0x009f_87d0,
        combat_decisions::spectator_package_save_game(Ptr, Ptr)
    ))
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_spectator_save_load_and_init(e, 0))
    .run()
    .assert_same();
}

#[test]
fn decision_sum_member_positions() {
    Diff::new(entry!(
        0x0099_cb70,
        combat_decisions::sum_member_positions(Ptr<CombatState>, u32)
    ))
    .goes_by_address(&[0x0097_ede0, 0x0098_9140])
    .goes_by_address(DECISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_sum_member_positions_adds_each_member_position(e))
    .run()
    .assert_same();
}

#[test]
fn decision_replace_modifier_source() {
    Diff::new(entry!(
        0x0093_7160,
        combat_decisions::replace_modifier_source(Ptr<ModifierList>, Ptr<ModifierList>)
    ))
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_a_null_source_only_deletes_what_this_holds(e),
        1 => prepare_copies_the_fast_modifiers_and_every_item(e),
        2 => prepare_without_fast_modifiers_only_the_items_are_copied(e),
        3 => prepare_an_empty_head_ends_the_walk(e),
        4 => prepare_a_failed_allocation_hands_over_a_null_copy(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn decision_modifier_list_save_game_ov2() {
    Diff::new(entry!(
        0x0093_7b50,
        combat_decisions::modifier_list_save_game_ov2(Ptr<ModifierList>, Ptr)
    ))
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_save_writes_list_then_fast_modifiers_and_the_count(e))
    .run()
    .assert_same();
}

#[test]
fn decision_modifier_list_save_game() {
    Diff::new(entry!(
        0x0093_78d0,
        combat_decisions::modifier_list_save_game(Ptr<ModifierList>)
    ))
    .goes_by_address(DECISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_save_game_writes_the_list_and_fast_slots_and_the_count(e, 0),
        1 => prepare_save_game_writes_the_list_and_fast_slots_and_the_count(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn decision_dialogue_save_size() {
    Diff::new(entry!(0x009e_f560, combat_decisions::dialogue_save_size(Ptr) -> u16))
        .goes_by_address(DECISION_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_save_size_counts_the_parts(e, 0),
            1 => prepare_save_size_counts_the_parts(e, 1),
            2 => prepare_save_size_counts_the_parts(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn decision_combat_manager_init_load_game() {
    Diff::new(entry!(
        0x0099_3600,
        combat_decisions::combat_manager_init_load_game(Ptr, Ptr)
    ))
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_init_load_game_moves_resolved_keys_into_a_new_map(e))
    .goes_by_address(&[0x0043_8af0, 0x0098_e990])
    .run()
    .assert_same();
}

#[test]
fn decision_combat_controller_update_look_at_target() {
    Diff::new(entry!(
        0x0098_1740,
        combat_decisions::combat_controller_update_look_at_target(Ptr<CombatController>)
    ))
    .goes_by_address(DECISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_update_look_at_target_picks_the_highest_slot_or_the_path(e, 0),
        1 => prepare_update_look_at_target_picks_the_highest_slot_or_the_path(e, 1),
        2 => prepare_update_look_at_target_picks_the_highest_slot_or_the_path(e, 2),
        3 => prepare_update_look_at_target_picks_the_highest_slot_or_the_path(e, 3),
        4 => prepare_update_look_at_target_picks_the_highest_slot_or_the_path(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn decision_set_spectator_watching() {
    Diff::new(entry!(
        0x009f_7d70,
        combat_decisions::set_spectator_watching(Ptr, Ptr, u8)
    ))
    .goes_by_address(DECISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_stops_or_starts_a_conversation(e, 0),
        1 => prepare_stops_or_starts_a_conversation(e, 1),
        2 => prepare_stops_or_starts_a_conversation(e, 2),
        3 => prepare_stops_or_starts_a_conversation(e, 3),
        4 => prepare_stops_or_starts_a_conversation(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn decision_combat_manager_save_game() {
    Diff::new(entry!(
        0x0099_32d0,
        combat_decisions::combat_manager_save_game(Ptr, Ptr)
    ))
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_save_game_writes_groups_keys_and_timers_in_order(e))
    .goes_by_address(&[0x0098_de90, 0x0099_3a80, 0x009a_5eb0, 0x009a_5f90])
    .run()
    .assert_same();
}

#[test]
fn decision_check_explosion() {
    Diff::new(
        entry!(0x0099_2720, combat_decisions::check_explosion(Ptr, Ptr, Ptr, Ptr, f32) -> bool),
    )
    .goes_by_address(&[0x0047_7900, 0x0064_79a0])
    .goes_by_address(DECISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_an_explosion_goes_ahead_unless_someone_protected_is_caught(e, 0),
        1 => prepare_an_explosion_goes_ahead_unless_someone_protected_is_caught(e, 1),
        2 => prepare_an_explosion_goes_ahead_unless_someone_protected_is_caught(e, 2),
        3 => prepare_an_explosion_goes_ahead_unless_someone_protected_is_caught(e, 3),
        4 => prepare_an_explosion_goes_ahead_unless_someone_protected_is_caught(e, 4),
        5 => prepare_an_explosion_goes_ahead_unless_someone_protected_is_caught(e, 5),
        6 => prepare_an_explosion_goes_ahead_unless_someone_protected_is_caught(e, 6),
        7 => prepare_an_explosion_goes_ahead_unless_someone_protected_is_caught(e, 7),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn decision_dialogue_package_save_game() {
    Diff::new(entry!(
        0x009f_01d0,
        combat_decisions::dialogue_package_save_game(Ptr, Ptr)
    ))
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_save_game_writes_everything_and_the_conversation_indexes_variant_0(e),
        1 => prepare_save_game_writes_everything_and_the_conversation_indexes_variant_1(e),
        2 => prepare_save_game_writes_everything_and_the_conversation_indexes_variant_2(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn decision_dialogue_package_init_load_game() {
    Diff::new(entry!(
        0x009e_ff60,
        combat_decisions::dialogue_package_init_load_game(Ptr)
    ))
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_init_load_rebuilds_an_old_conversation(e))
    .run()
    .assert_same();
}

#[test]
fn decision_count_nearby_actors() {
    Diff::new(entry!(0x0099_2ba0, combat_decisions::count_nearby_actors(Ptr, u32, u32, u32, f32, f32, Ptr, Ptr, Ptr, Ptr, Ptr) -> u32))
       .goes_by_address(DECISION_CALLS)
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_nearby_actors_are_counted_by_kind(e, 0),
1=>prepare_nearby_actors_are_counted_by_kind(e, 1),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn decision_dialogue_package_load_game_ov2() {
    Diff::new(entry!(
        0x009f_0460,
        combat_decisions::dialogue_package_load_game_ov2(Ptr, Ptr)
    ))
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_new_load_restores_the_conversation(e))
    .run()
    .assert_same();
}

#[test]
fn decision_save_combat_controller() {
    Diff::new(entry!(
        0x0098_19f0,
        combat_decisions::save_combat_controller(Ptr<CombatController>, Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(&[0x0099_48f0, 0x009a_5eb0])
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_save_game_writes_every_field_in_order(e, 0),
        1 => prepare_save_game_writes_every_field_in_order(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn decision_set_combat_target() {
    Diff::new(entry!(
        0x0098_0830,
        combat_decisions::set_combat_target(Ptr<CombatController>, Ptr)
    ))
    .goes_by_address(&[0x0098_9040, 0x009a_3fe0])
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_set_target_first_target_starts_dialogue(e, 0),
        1 => prepare_set_target_first_target_starts_dialogue(e, 1),
        2 => prepare_set_target_losing_the_target_and_destructing(e, 0),
        3 => prepare_set_target_losing_the_target_and_destructing(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0099_7cf0, 0x009a_4120])
    .run()
    .assert_same();
}

#[test]
fn decision_load_combat_controller() {
    Diff::new(entry!(
        0x0098_1d00,
        combat_decisions::load_combat_controller(Ptr<CombatController>, Ptr)
    ))
    .goes_by_address(&[0x0099_1d60, 0x0099_49a0, 0x009a_5f20])
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_load_game_reads_every_field_in_order(e, 0),
        1 => prepare_load_game_reads_every_field_in_order(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn decision_combat_controller_init_load_game() {
    Diff::new(entry!(
        0x0098_2080,
        combat_decisions::combat_controller_init_load_game(Ptr<CombatController>, Ptr)
    ))
    .goes_by_address(&[0x0098_6410, 0x0099_1e80, 0x009a_2a30, 0x009a_3fe0])
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_init_load_game_resolves_actors_and_rejoins_the_group(e, 0),
        1 => prepare_init_load_game_resolves_actors_and_rejoins_the_group(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0098_67d0])
    .run()
    .assert_same();
}

#[test]
fn decision_update_spectator_package() {
    Diff::new(entry!(
        0x009f_8020,
        combat_decisions::update_spectator_package(Ptr, Ptr)
    ))
    .goes_by_address(DECISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_expires_drops_and_refreshes_threats(e))
    .goes_by_address(&[0x009f_6d50])
    .run()
    .assert_same();
}

#[test]
fn decision_find_available_cover() {
    Diff::new(entry!(
        0x0099_d030,
        combat_decisions::find_available_cover(
            Ptr<CombatState>,
            u32,
            u32,
            u32,
            u32,
            u32,
            f32,
            u32,
        ) -> bool
    ))
    .goes_by_address(DECISION_CALLS)
    .translation_calls_plainly(&[0x0099_cb00])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_find_available_cover_asks_the_cover_map_then_searches(e, 0),
        1 => prepare_find_available_cover_asks_the_cover_map_then_searches(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x006d_cd70, 0x006d_ce10])
    .run()
    .assert_same();
}

#[test]
fn decision_dialogue_package_load_game() {
    Diff::new(entry!(
        0x009e_fa50,
        combat_decisions::dialogue_package_load_game(Ptr)
    ))
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_old_load_reads_by_version_variant_0(e),
        1 => prepare_old_load_reads_by_version_variant_1(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn decision_save_dialogue_legacy() {
    Diff::new(entry!(
        0x009e_f6e0,
        combat_decisions::save_dialogue_legacy(Ptr)
    ))
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_old_save_writes_ids_and_the_block_length(e))
    .run()
    .assert_same();
}

#[test]
fn decision_search_combat_state() {
    Diff::new(entry!(0x0099_2d90, combat_decisions::search_combat_state(Ptr) -> bool))
        .goes_by_address(&[
            0x0043_5e00,
            0x008d_7f80,
            0x0091_0b10,
            0x0097_fa50,
            0x0098_9880,
            0x0098_cb30,
        ])
        .goes_by_address(DECISION_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_combat_state_skips_the_search_when_the_timer_has_not_run_out(e, 0),
            1 => prepare_combat_state_skips_the_search_when_the_timer_has_not_run_out(e, 1),
            2 => prepare_combat_state_skips_the_search_when_the_timer_has_not_run_out(e, 2),
            3 => prepare_a_recent_target_group_with_weak_members_sets_the_state(e, 0),
            4 => prepare_a_recent_target_group_with_weak_members_sets_the_state(e, 1),
            5 => prepare_a_nearby_group_keeps_the_state_set(e),
            6 => prepare_losing_the_reason_restarts_or_clears_the_stamp(e, 0),
            7 => prepare_losing_the_reason_restarts_or_clears_the_stamp(e, 1),
            8 => prepare_a_far_group_adds_its_strength_once_a_member_was_seen(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn decision_center_spectator_event() {
    Diff::new(entry!(
        0x009f_76e0,
        combat_decisions::center_spectator_event(Ptr)
    ))
    .goes_by_address(DECISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_centers_the_event_on_the_positions(e, 0),
        1 => prepare_centers_the_event_on_the_positions(e, 1),
        2 => prepare_centers_the_event_on_the_positions(e, 2),
        3 => prepare_a_single_source_sets_both_bounds(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn decision_combat_controller_combat_controller() {
    Diff::new(entry!(
        0x0097_d3a0,
        combat_decisions::combat_controller_combat_controller(
            Ptr<CombatController>,
            Ptr,
            Ptr,
            u32,
        ) -> Ptr<CombatController>
    ))
    .goes_by_address(DECISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_constructor_sets_defaults_and_updates_package_data(e, 0),
        1 => prepare_constructor_sets_defaults_and_updates_package_data(e, 1),
        2 => prepare_h16_seams_in_the_constructor_variant_0(e, 0),
        3 => prepare_h16_seams_in_the_constructor_variant_0(e, 1),
        4 => prepare_h16_seams_in_the_constructor_variant_1(e, 0),
        5 => prepare_h16_seams_in_the_constructor_variant_1(e, 1),
        6 => prepare_h16_seams_in_the_constructor_variant_2(e, 0),
        7 => prepare_h16_seams_in_the_constructor_variant_2(e, 1),
        8 => prepare_h16_seams_in_the_constructor_variant_3(e, 0),
        9 => prepare_h16_seams_in_the_constructor_variant_3(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn decision_save_combat_state() {
    Diff::new(entry!(
        0x009a_17a0,
        combat_decisions::save_combat_state(Ptr<CombatState>, u32)
    ))
    .goes_by_address(&[0x009a_5eb0, 0x009a_5f90])
    .goes_by_address(DECISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_save_combat_state_saves_the_state(e))
    .run()
    .assert_same();
}

#[test]
fn decision_load_combat_state() {
    Diff::new(entry!(
        0x009a_2040,
        combat_decisions::load_combat_state(Ptr<CombatState>, u32)
    ))
    .goes_by_address(&[0x009a_5f20, 0x009a_5ff0])
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_load_combat_state_loads_the_state(e, 0),
        1 => prepare_load_combat_state_loads_the_state(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn decision_combat_controller_update_package_data() {
    Diff::new(entry!(
        0x0098_0ae0,
        combat_decisions::combat_controller_update_package_data(Ptr<CombatController>, Ptr)
    ))
    .goes_by_address(DECISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_update_package_data_without_package_clears_and_drops_the_item(e, 0),
        1 => prepare_update_package_data_without_package_clears_and_drops_the_item(e, 1),
        2 => prepare_update_package_data_combat_item_and_distance_types(e, 0),
        3 => prepare_update_package_data_combat_item_and_distance_types(e, 1),
        4 => prepare_update_package_data_combat_item_and_distance_types(e, 2),
        5 => prepare_update_package_data_location_for_type_e(e, 0),
        6 => prepare_update_package_data_location_for_type_e(e, 1),
        7 => prepare_update_package_data_location_for_type_e(e, 2),
        8 => prepare_update_package_data_other_types_use_the_radius(e, 0),
        9 => prepare_update_package_data_other_types_use_the_radius(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x009a_0910, 0x0043_a3c0])
    .run()
    .assert_same();
}

#[test]
fn decision_choose_cover_candidate() {
    Diff::new(entry!(0x0099_d480, combat_decisions::choose_cover_candidate(u32, f32, u8) -> bool))
        .goes_by_address(DECISION_CALLS)
        .translation_calls_plainly(&[0x0099_cb00])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_choose_cover_candidate_chooses_a_candidate(e),
            1 => prepare_choose_cover_candidate_rejects_and_refreshes(e, 0),
            2 => prepare_choose_cover_candidate_rejects_and_refreshes(e, 1),
            3 => prepare_choose_cover_candidate_rejects_and_refreshes(e, 2),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x005c_3420])
        .goes_by_address(&[0x0050_76c0])
        .goes_by_address(&[0x006d_d0d0, 0x006d_ed70])
        .run()
        .assert_same();
}

#[test]
fn decision_update_combat_controller() {
    Diff::new(entry!(
        0x0097_da50,
        combat_decisions::update_combat_controller(Ptr<CombatController>)
    ))
    .goes_by_address(&[0x008d_7f80, 0x0097_f270, 0x0099_4050, 0x0099_5830])
    .goes_by_address(DECISION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_update_does_nothing_when_disabled_or_stopping(e, 0),
        1 => prepare_update_does_nothing_when_disabled_or_stopping(e, 1),
        2 => prepare_update_hands_over_to_slot_434_when_asked(e, 0),
        3 => prepare_update_hands_over_to_slot_434_when_asked(e, 1),
        4 => prepare_update_runs_procedures_and_deletes_finished_background_ones(e),
        5 => prepare_update_replans_when_the_plan_timer_fires(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0099_4bd0])
    .run()
    .assert_same();
}

const fn virtual_slot(offset: u32) -> u32 {
    0x0f00_0000 + offset
}

#[test]
fn release_invalid_items() {
    Diff::new(entry!(
        0x0099_a530,
        combat_decisions::release_invalid_items(Ptr<CombatState>)
    ))
    .goes_by_address(&[0x0097_cfc0, 0x0098_1340, 0x0043_7b90, 0x0040_1030])
    .inputs(&[
        Input::Of(&[0, 1, 8, 16, 24, 31]),
        Input::Of(&[0x20, 0x800, 0x100]),
    ])
    .setup(|e, c| {
        let state = e.mem.alloc(0x22c);
        for index in 0..5 {
            let item = e.mem.alloc(4);
            let reference = e.mem.alloc(12);
            let flags = if c.word(0) & (1 << index) != 0 {
                c.word(1)
            } else {
                0
            };
            e.mem.set_u32(reference + 8, flags);
            e.mem.set_u32(item, if index == 1 { 0 } else { reference });
            e.mem
                .set_u32(state + 0x190 + 4 * index, if index == 2 { 0 } else { item });
        }
        e.register_double(0x00aa_4060, |_, _| Ret::default());
        vec![state]
    })
    .run()
    .assert_same();
}

#[test]
fn forget_reference() {
    Diff::new(entry!(
        0x0099_a420,
        combat_decisions::forget_reference(Ptr<CombatState>, u32, u8)
    ))
    .goes_by_address(&[
        0x0097_cfc0,
        0x0098_1340,
        0x0044_edb0,
        0x009a_0a40,
        0x009a_0680,
        0x0040_1030,
    ])
    .inputs(&[
        Input::Of(&[0, 1, 0x100, 0xff]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
    ])
    .setup(|e, c| {
        let state = e.mem.alloc(0x22c);
        let reference = e.mem.alloc(4);
        let target = e.mem.alloc(8);
        let location = e.mem.alloc(20);
        let paired = e.mem.alloc(4);
        e.mem.set_u32(paired, reference);
        e.mem.set_u32(state + 0x19c, paired);
        let other = e.mem.alloc(4);
        e.mem.set_u32(other, target);
        e.mem.set_u32(state + 0x1a0, other);
        if c.word(1) & 1 != 0 {
            e.mem.set_u32(state + 0xc4, target);
        }
        if c.word(1) & 2 != 0 {
            e.mem.set_u32(state + 0x18c, location);
        }
        e.mem.set_u32(target + 4, reference);
        e.mem.set_u32(location + 16, reference);
        e.mem.set_u32(state + 0x1c0, reference);
        e.register_double(0x00aa_4060, |_, _| Ret::default());
        vec![
            state,
            if c.word(2) == 0 { reference } else { location },
            c.word(0),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn restart_item_timer() {
    Diff::new(entry!(
        0x0099_a840,
        combat_decisions::restart_item_timer(Ptr<CombatState>, u32)
    ))
    .goes_by_address(&[0x0040_3e20, 0x008d_7f40, 0x0043_5dd0])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0x4234_0000, 0x8000_0000, 0x7f80_1234]),
    ])
    .setup(|e, c| {
        e.map(0x011c_f000, 4096);
        e.map(0x011f_1000, 4096);
        e.mem.set_f32(0x011f_1bf0, 8.5);
        e.mem.set_f32(0x011c_fddc, 30.0);
        e.mem.set_u32(0x011c_f484, c.word(1));
        let state = e.mem.alloc(0x22c);
        for slot in 0..2 {
            let item = if c.word(0) & (1 << slot) != 0 { 42 } else { 77 };
            e.mem.set_u32(state + 0x1a4 + slot * 4, item);
        }
        vec![state, 42]
    })
    .run()
    .assert_same();
}

#[test]
fn ally_blocks_location() {
    Diff::new(entry!(
        0x0099_ca00,
        combat_decisions::ally_blocks_location(Ptr<CombatState>, u32, u32) -> bool
    ))
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(&[
        0x004f_b070,
        0x005a_4320,
        0x0096_8630,
        0x0097_ede0,
        0x0098_9140,
        0x0099_cc60,
    ])
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2, 11, 12]),
    ])
    .setup(|e, c| {
        e.map(0x0101_7000, 4096);
        e.map(0x011f_4000, 4096);
        e.mem.set_f32(0x0101_7718, 3.0);
        let state = e.mem.alloc(0x22c);
        let controller = e.mem.alloc(0x84);
        let group = e.mem.alloc(20);
        let records = e.mem.alloc(0xd0);
        let actors = e.mem.alloc(32);
        let vt = e.mem.alloc(0x200);
        e.mem.set_u32(state + 0x1c4, controller);
        e.mem.set_u32(controller + 0x80, group);
        e.mem.set_u32(group + 12, records);
        e.mem.set_u32(group + 16, c.word(0));
        e.mem.set_u32(vt + 0x1f4, 0x7320_0000);
        for i in 0..2 {
            let actor = actors + i * 16;
            e.mem.set_u32(records + i * 0x68, actor);
            e.mem.set_u32(actor, vt);
            e.mem.set_u32(actor + 4, i + 1);
        }
        e.register_double(0x7320_0000, |_, a| (a[0] + 4).into_ret());
        let recent = c.word(2);
        e.register_double(0x0098_9140, move |e, a| {
            e.mem.set_u32(a[2], 11 + a[1]);
            recent.into_ret()
        });
        e.register_double(0x0099_cc60, |e, a| (e.mem.u32(a[1]) == a[0]).into_ret());
        vec![state, c.word(3), if c.word(1) != 0 { actors } else { 0 }]
    })
    .run()
    .assert_same();
}

#[test]
fn ledge_hides_point() {
    Diff::new(entry!(
        0x0099_cec0,
        combat_decisions::ledge_hides_point(Ptr<CombatState>, u32, u32, u32, u32) -> bool
    ))
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(&[
        0x0040_ebd0,
        0x009a_7fa0,
        0x006b_a6e0,
        0x0043_9ef0,
        0x0058_9850,
        0x0099_8a30,
        0x0045_3700,
        0x0045_36e0,
    ])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Flag,
        Input::Of(&[0x4100_0000, 0x4110_0000, 0x7f80_1234]),
    ])
    .setup(|e, c| {
        e.map(0x0101_2000, 4096);
        e.mem.set_f64(0x0101_2070, 1.0);
        let state = e.mem.alloc(0x22c);
        let controller = e.mem.alloc(0xd8);
        e.mem.set_u32(state + 0x1c4, controller);
        e.mem.set_u8(controller + 0xd4, c.word(1).to_le_bytes()[0]);
        e.mem.set_f32(controller + 0xcc, 5.0);
        e.mem.set_u32(controller + 0xd0, c.word(2));
        let cover = e.mem.alloc(0x54);
        let position = e.mem.alloc(12);
        let point = e.mem.alloc(12);
        let mode = c.word(0);
        let x = match mode {
            0 => 0.0,
            1 => 8.0,
            _ => 3.0,
        };
        let height = match mode {
            2 => 0.0,
            3 => 2.0,
            _ => 8.0,
        };
        for (base, y) in [(cover + 0x28, -1.0), (cover + 0x34, 1.0)] {
            e.mem.set_f32(base, x);
            e.mem.set_f32(base + 4, y);
            e.mem.set_f32(base + 8, height);
        }
        e.mem.set_f32(point, if mode == 4 { 0.0 } else { 7.0 });
        e.register_double(0x009a_7fa0, |_, _| 2.0f32.into_ret());
        e.register_double(0x0045_79e0, |_, a| f32::from_bits(a[0]).sqrt().into_ret());
        vec![state, cover, point, position, 0x700]
    })
    .run()
    .assert_same();
}

#[test]
fn cover_safe() {
    Diff::new(entry!(
        0x0099_ccd0,
        combat_decisions::cover_safe(Ptr<CombatState>, u32, u32, u32, u8) -> bool
    ))
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(&[
        0x0043_9ef0,
        0x004a_7290,
        0x004b_13c0,
        0x004b_15e0,
        0x0040_8840,
        0x009a_9630,
        0x008a_1710,
        0x009a_69c0,
        0x006d_7490,
        0x006e_4820,
        0x0099_cec0,
        0x004f_f7e0,
        0x0040_ebd0,
    ])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Of(&[0, 1, 0x100]),
        Input::Of(&[127, 128, 150, 151]),
    ])
    .setup(|e, c| {
        e.map(0x0106_c000, 4096);
        e.map(0x0103_b000, 4096);
        e.map(0x0101_6000, 4096);
        e.mem.set_f64(0x0106_cd60, 16384.0);
        e.mem.set_f64(0x0103_b100, std::f64::consts::FRAC_PI_4);
        e.mem.set_f64(0x0101_6ff0, 1.5);
        let mode = c.word(0);
        let state = e.mem.alloc(0x22c);
        let cover = e.mem.alloc(0x54);
        let actor = e.mem.alloc(4);
        let vt = e.mem.alloc(0x2c0);
        let position = e.mem.alloc(12);
        let point = e.mem.alloc(12);
        e.mem.set_u32(actor, vt);
        e.mem.set_u32(vt + 0x1f4, 0x7710_0000);
        e.mem.set_u32(vt + 0x2bc, 0x7710_0004);
        e.mem.set_f32(point, f32::from(c.word(2).to_le_bytes()[0]));
        if mode == 5 {
            e.mem.set_u8(cover + 0x4c, 2);
        }
        e.register_double(0x7710_0000, move |_, _| position.into_ret());
        e.register_double(0x7710_0004, |_, _| 0.0f32.into_ret());
        e.register_double(0x004b_13c0, |_, _| 0.5f32.into_ret());
        e.register_double(0x004b_15e0, move |_, _| {
            if mode == 1 { -1.0f32 } else { 0.5f32 }.into_ret()
        });
        e.register_double(0x0040_8840, |_, a| f32::from_bits(a[0]).abs().into_ret());
        e.register_double(0x009a_9630, move |_, _| (mode == 2 || mode == 3).into_ret());
        e.register_double(0x008a_1710, |_, _| 0x3400u32.into_ret());
        e.register_double(0x009a_69c0, move |_, _| {
            if mode == 2 { 100f32 } else { f32::NAN }.into_ret()
        });
        e.register_double(0x006d_ce10, |_, a| a[0].into_ret());
        e.register_double(0x006d_7490, move |_, _| (mode == 4).into_ret());
        vec![state, cover, point, actor, c.word(1)]
    })
    .run()
    .assert_same();
}

fn state_constructor_world(e: &mut Engine) {
    for page in [0x0101_6000, 0x0106_c000, 0x0108_d000, 0x011c_f000] {
        e.map(page, 4096);
    }
    e.mem.set_f32(0x0101_6410, 100.0);
    e.mem.set_f32(0x0106_cb30, f32::MAX);
    e.mem.set_f32(0x0108_df70, f32::MAX);
    e.mem.set_f32(0x011c_f808, 5.0);
    e.mem.set_f32(0x011c_f7f0, 1.5);
    e.mem.set_f32(0x011c_fdd0, 0.5);
    e.mem.set_f32(0x011f_1bf0, 12.0);
    e.register_double(0x0047_6b70, |_, a| {
        ((f32::from_bits(a[0]) + f32::from_bits(a[1])) * 0.5).into_ret()
    });
}

#[test]
fn construct_combat_state() {
    Diff::new(entry!(
        0x0099_7600,
        combat_decisions::construct_combat_state(Ptr<CombatState>, u32, u32) -> Ptr<CombatState>
    ))
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(&[
        0x009a_33e0,
        0x0043_5de0,
        0x0090_6f60,
        0x0043_00a0,
        0x006d_32e0,
        0x009a_3430,
        0x009a_35c0,
        0x0040_1050,
        0x006e_bf60,
        0x0040_3d30,
        0x0040_3e20,
        0x0047_6b70,
        0x008d_7f40,
    ])
    .inputs(&[
        Input::Of(&[0, 0xfeed_beef]),
        Input::Of(&[0, 0x7f80_1234]),
        Input::Of(&[0, 0xabab_abab]),
    ])
    .setup(|e, c| {
        for page in [0x0101_2000, 0x011f_1000, 0x011f_4000] {
            e.map(page, 4096);
        }
        e.mem.set_f32(MINUS_ONE, -1.0);
        state_constructor_world(e);
        let block = e.mem.alloc(0x22c);
        for offset in (0..0x22c).step_by(4) {
            e.mem.set_u32(block + offset, c.word(2));
        }
        vec![block, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}
