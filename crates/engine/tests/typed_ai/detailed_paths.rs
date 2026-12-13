use detailed_paths::DetailedActorPathHandler as H;
use engine_core::abi::Arg;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::types::NiTArray;
use engine_core::{args, entry, Engine, Ptr, Ret};
use engine_typed::ai::detailed_paths;
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const ACTOR_BASE_FORM: u32 = 0x0041_81e0;
const ACTOR_BASE_IS_IMMOBILE: u32 = 0x005f_0c80;
const ACTOR_BYTE_14D: u32 = 0x005a_2030;
const ACTOR_BYTE_1B0: u32 = 0x0087_eeb0;
const ACTOR_CAN_MOVE: u32 = 0x0088_43a0;
const ACTOR_CAN_PASS: u32 = 0x008b_c7d0;
const ACTOR_COMPUTE_MOVE_DELTA: u32 = 0x008b_7100;
const ACTOR_FLAG_008B3C50: u32 = 0x008b_3c50;
const ACTOR_GET_ANIM_GROUP_DURATION: u32 = 0x0089_7b50;
const ACTOR_GET_CHAR_CONTROLLER: u32 = 0x0093_06d0;
const ACTOR_GET_CURRENT_SPEED: u32 = 0x008a_0b10;
const ACTOR_GET_DESTINATION: u32 = 0x008b_3860;
const ACTOR_GET_FORWARD_LENGTH: u32 = 0x008b_e420;
const ACTOR_GET_HEIGHT: u32 = 0x0088_53a0;
const ACTOR_GET_LOOKING: u32 = 0x0093_1d70;
const ACTOR_GET_RADIUS: u32 = 0x008b_e1b0;
const ACTOR_GET_RUN_SPEED: u32 = 0x0088_4eb0;
const ACTOR_GET_WALK_SPEED: u32 = 0x0088_4dc0;
const ACTOR_IN_DIALOGUE_WITH_PLAYER: u32 = 0x0093_3840;
const ACTOR_IS_MOVING: u32 = 0x0049_38e0;
const ACTOR_LIST_ADD: u32 = 0x007c_b2e0;
const ACTOR_LIST_CONSTRUCT: u32 = 0x008c_1c00;
const ACTOR_LIST_DESTRUCT: u32 = 0x008c_1cb0;
const ACTOR_MEASURE_008BE350: u32 = 0x008b_e350;
const ACTOR_MOVE_DELTA: u32 = 0x008b_3d50;
const ACTOR_MOVE_FLAGS: u32 = 0x0088_46e0;
const ACTOR_MOVE_TO_PATH_END: u32 = 0x008a_d1c0;
const ACTOR_PROCESS: u32 = 0x008d_8520;
const ACTOR_SET_LOOKING: u32 = 0x0093_1d90;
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
const ACTOR_STATE_IS_3: u32 = 0x0043_7bd0;
const ACTOR_STATE_IS_5: u32 = 0x0043_7bf0;
const ACTOR_VTABLE: u32 = 0x7100_0000;
const ANGLE_DIFFERENCE: u32 = 0x004b_15e0;
const ANGLE_LEFT: u32 = 0x0101_6b78;
const ANGLE_RIGHT: u32 = 0x0101_ff38;
const ANGLE_TO_PROJECTED_POINT: u32 = 0x009a_88e0;
const ANGLE_TO_PROJECTED_POINT_BETWEEN: u32 = 0x009a_8af0;
const ANIMATION_GROUP_LOADED: u32 = 0x0049_4710;
const ANIMATION_SHOULD_BE_MOVING: u32 = 0x0049_5be0;
const ARRAY_ADD: u32 = 0x0096_a610;
const ARRAY_CLEAR: u32 = 0x005e_03d0;
const ARRAY_COMPACT: u32 = 0x0060_0bc0;
const ARRAY_ELEMENT: u32 = 0x0087_7a30;
const ARRAY_ELEMENT_8: u32 = 0x0069_50d0;
const ARRAY_FIND: u32 = 0x0071_9b20;
const ARRAY_IS_EMPTY: u32 = 0x0076_b610;
const ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const ARRAY_SIZE: u32 = 0x0044_ddc0;
const AVOID_ARRAY_ADD: u32 = 0x009e_99a0;
const AVOID_ARRAY_CONSTRUCT: u32 = 0x009e_9950;
const AVOID_DATA_CONSTRUCT_RANGE: u32 = 0x009e_9a50;
const AVOID_FACTOR_RUN: u32 = 0x011a_5cfc;
const AVOID_FACTOR_WALK: u32 = 0x011a_5cf4;
const AVOID_NODE_ARRAY_ADD: u32 = 0x0090_5450;
const AVOID_NODE_ARRAY_CONSTRUCT: u32 = 0x006a_7f60;
const AVOID_NODE_ARRAY_DESTRUCT: u32 = 0x006a_7f90;
const AVOID_NODE_ARRAY_NEW: u32 = 0x006e_3850;
const AVOID_NODE_FLOAT_1C: u32 = 0x0049_5460;
const AVOID_NODE_RADIUS: u32 = 0x004a_7bd0;
const AVOID_NODE_SET_FLOAT_1C: u32 = 0x0080_4cb0;
const AVOID_NODE_SET_RADIUS: u32 = 0x0081_9a50;
const AVOID_NODE_WEIGHT: u32 = 0x0101_62c0;
const AVOID_RADIUS_RUN: u32 = 0x0102_8358;
const AVOID_RADIUS_WALK: u32 = 0x0101_6088;
const AVOID_RANGE_SQUARED: u32 = 0x0106_b798;
const A_CAN_MOVE: u32 = 0x90;
const A_CONTROLLER: u32 = 0x9c;
const A_FLAG_21C: u32 = 0xa8;
const A_HEADING: u32 = 0x80;
const A_LOCATION: u32 = 0x30;
const A_LOOKING: u32 = 0x94;
const A_PROCESS: u32 = 0xa4;
const A_RADIUS: u32 = 0x84;
const A_SLOT_214: u32 = 0xa0;
const A_SPEED: u32 = 0x98;
const A_TURN_SPEED: u32 = 0x88;
const BASE_CONSTRUCT: u32 = 0x009d_fd70;
const BASE_CONSTRUCT_WITH_PATH: u32 = 0x009d_fe40;
const BASE_DESTRUCT: u32 = 0x009d_fed0;
const BLOCK_TIME: u32 = 0x0101_6ff0;
const BS_WRAP: u32 = 0x004e_44f0;
const BYTE_AT_104: u32 = 0x0049_3bb0;
const CALENDAR_GET_TIME_SCALE: u32 = 0x0086_7950;
const CALLEES: &[u32] = &[
    NIPOINTER_GET,
    NIPOINTER_ASSIGN,
    NIPOINTER_FROM_RAW,
    NIPOINTER_RELEASE,
    DEFAULT_CONSTRUCT,
    POINT_CONSTRUCT,
    LIST_CONSTRUCT,
    LIST_CLEAR,
    LIST_DESTRUCT,
    BASE_CONSTRUCT,
    BASE_CONSTRUCT_WITH_PATH,
    BASE_DESTRUCT,
    OPERATOR_DELETE,
    OPERATOR_NEW,
    POINTER_EQUALS,
    PATH_NODE_COUNT,
    PATH_BYTE_40,
    PATH_END_NODE,
    PATH_LENGTH,
    FLAGS_BOTH_LOW,
    FLAGS_BIT_2,
    FLOAT_AT_74,
    FLOAT_MAX_OF,
    BYTE_AT_104,
    MOVER_FACE_TARGET_POINT,
    MOVER_GET_LOOK_AT_POINT,
    MOVER_MOVE_MODE_BASE,
    MOVER_BYTE_70,
    MOVER_BYTE_71,
    MOVER_REQUEST_PATH,
    EMPTY_FUNCTION,
    POINT_SUBTRACT_ASSIGN,
    POINT_SUBTRACT,
    POINT_SCALE,
    POINT_LENGTH,
    POINT_LENGTH_XY,
    POINT_LENGTH_SQUARED_XY,
    POINT_NORMALIZE,
    POINT_DOT,
    MATRIX_TIMES_POINT,
    FLOAT_ABS,
    Z_ANGLE_FROM_VECTOR,
    CLAMP_ANGLE,
    ANGLE_DIFFERENCE,
    SIN_COS,
    ACTOR_CAN_MOVE,
    ACTOR_GET_CHAR_CONTROLLER,
    PLAYER_IS_SLEEPING,
    CONTROLLER_STATE,
    CONTROLLER_FALL_TIME,
    SETTING_VALUE,
    SETTING_BOOL,
    REQUEST_CONSTRUCT,
    REQUEST_COPY_TO,
    LOCATION_ASSIGN,
    PATH_LAST_NODE,
    PLUS_4,
    PLUS_34,
    LOCATION_FLAG_2,
    COPY_POINT_AT_4,
    ACTOR_BASE_IS_IMMOBILE,
    ACTOR_BASE_FORM,
    ACTOR_BYTE_1B0,
    ACTOR_IN_DIALOGUE_WITH_PLAYER,
    FIRING_LOCATION,
    ANGLE_TO_PROJECTED_POINT,
    ACTOR_GET_RADIUS,
    CHECK_GOAL_REACHED,
    RESET_MOVE_DELTA,
    ACTOR_BYTE_14D,
    ACTOR_CAN_PASS,
    ACTOR_COMPUTE_MOVE_DELTA,
    ACTOR_FLAG_008B3C50,
    ACTOR_GET_ANIM_GROUP_DURATION,
    ACTOR_GET_CURRENT_SPEED,
    ACTOR_GET_DESTINATION,
    ACTOR_GET_FORWARD_LENGTH,
    ACTOR_GET_HEIGHT,
    ACTOR_GET_LOOKING,
    ACTOR_SET_LOOKING,
    ACTOR_GET_RUN_SPEED,
    ACTOR_GET_WALK_SPEED,
    ACTOR_IS_MOVING,
    ACTOR_MOVE_FLAGS,
    ACTOR_MOVE_DELTA,
    ACTOR_MOVE_TO_PATH_END,
    ACTOR_PROCESS,
    ACTOR_STATE_IS_3,
    ACTOR_STATE_IS_5,
    ACTOR_LIST_CONSTRUCT,
    ACTOR_LIST_DESTRUCT,
    ACTOR_LIST_ADD,
    ANGLE_TO_PROJECTED_POINT_BETWEEN,
    ANIMATION_GROUP_LOADED,
    ANIMATION_SHOULD_BE_MOVING,
    ARRAY_CLEAR,
    ARRAY_SET_SIZE,
    ARRAY_ADD,
    ARRAY_ELEMENT,
    ARRAY_ELEMENT_8,
    ARRAY_FIND,
    ARRAY_IS_EMPTY,
    ARRAY_SIZE,
    AVOID_NODE_ARRAY_CONSTRUCT,
    AVOID_NODE_ARRAY_DESTRUCT,
    AVOID_NODE_ARRAY_NEW,
    AVOID_NODE_ARRAY_ADD,
    AVOID_NODE_RADIUS,
    AVOID_NODE_SET_RADIUS,
    AVOID_NODE_FLOAT_1C,
    AVOID_NODE_SET_FLOAT_1C,
    BS_WRAP,
    CALENDAR_GET_TIME_SCALE,
    CELL_IS_INTERIOR,
    CHECK_LINE_OF_SIGHT,
    CONTROLLER_FLAGS_TEST,
    CONTROLLER_HK_POSITION,
    CONTROLLER_FLOAT_5FC,
    CONTROLLER_SUPPORT,
    COPY_16_BYTES,
    HK_VECTOR_TO_POINT,
    FILTER_BASE_CONSTRUCT,
    DOUBLE_ABS,
    DWORD_AT_18,
    FIND_REFERENCE_FOR_3D,
    FLOAT_AT_68,
    FLOAT_CLAMP,
    FLOAT_MODULO,
    FORM_DWORD_C,
    FRAME_FLOAT_C,
    FTOL,
    GET_OPEN_STATE,
    LINKED_REFERENCE,
    LIST_CONTAINS,
    LIST_COUNT,
    LIST_IS_EMPTY,
    LIST_NEXT,
    LIST_PUSH_FRONT,
    LIST_POP_FRONT,
    LOCATION_COPY,
    LOCATION_DEFAULT,
    LOCATION_FROM_REFERENCE,
    LOCATION_FROM_POINT,
    LOCATION_FROM_POINT_IN_CELL,
    LOCATION_DESTRUCT,
    LOCATION_GET_CELL,
    LOCATION_GET_WORLDSPACE,
    LOCATION_GET_NAVMESH_AND_TRIANGLE,
    LOCATION_RESOLVE_NAVMESH,
    LOCATION_WITHIN,
    LOOKUP_FORM,
    MATRIX_MAKE_X_ROTATION,
    NAVMESH_ADD_AVOID_NODE,
    NAVMESH_CLOSED_DOOR_INFO,
    NAVMESH_GET_TRIANGLE,
    NAVMESH_STATIC_AVOID_NODES,
    TRIANGLE_HAS_FLAG,
    NAVMESH_Z_FOR_LOCATION,
    NIPOINTER_CONSTRUCT_NULL,
    NIPOINTER_COPY,
    NIPOINTER_DESTRUCT,
    PATH_ADVANCE,
    PATH_DISTANCE_AT,
    PATH_IS_USABLE,
    PATH_LOCATION_AFTER,
    PATH_NODE,
    PATH_NODE_COUNT_2,
    PATH_PARAMETER_AT,
    PATH_POINT_AT,
    PLUS_2C,
    PLUS_80,
    PLUS_C,
    POINT_ADD,
    POINT_DIVIDE,
    POINT_LENGTH_SQUARED,
    POINT_UNITIZE,
    POINT_TIMES_MATRIX,
    PROCESS_FLAG_4000,
    PROCESS_FLAG_100000,
    REFERENCE_ACTIVATE,
    REFERENCE_SET_TARGETED,
    REFERENCE_GET_WORLDSPACE,
    REFERENCE_WATER_HEIGHT,
    REFERENCE_PARENT_CELL,
    REFERENCE_POSITION,
    REQUEST_AVOID_NODES,
    REQUEST_SET_AVOID_NODES,
    REQUEST_BYTE_98,
    REQUEST_BYTE_99,
    REQUEST_BYTE_AC,
    REQUEST_FLOAT_8C,
    REQUEST_SET_BYTE_9C,
    REQUEST_SET_INITIAL_HEADING,
    REQUEST_SET_ORIGIN,
    SEGMENT_CIRCLE_INTERSECTION,
    SIGNED_BYTE_AT_20,
    STAMP_OF,
    SUPPORT_OBJECT,
    TES_GET_WORLDSPACE,
    TES_INTERIOR_CELL,
    TRIG_004F6E40,
    WORLDSPACE_CELL_AT,
    AVOID_ARRAY_CONSTRUCT,
    AVOID_ARRAY_ADD,
    LOCATION_GET_CELL,
    PATH_NODE_BY_INDEX,
    PATHFIND_006D5340,
    REQUEST_FLOAT_70,
    FLOAT_MIN,
    HAS_NAME,
    REFERENCE_NAME,
    LOG_MESSAGE,
    ACTOR_MEASURE_008BE350,
    MOVER_MOVE_ACTOR_TO_LOCATION,
    ARRAY_COMPACT,
    LIST_REMOVE,
    LIST_SET_ITEM,
    STRING_COPY,
    STRING_APPEND,
    STRING_FORMAT,
    SAVE_BYTES,
    SAVE_FORM_ID,
    SAVE_START_VARIABLE_SIZED,
    SAVE_VARIABLE_SIZED,
    LOAD_BYTES,
    LOAD_FORM_ID,
    LOAD_VARIABLE_SIZED,
    RT_DYNAMIC_CAST,
    SIMPLE_ARRAY_DESTRUCT,
    SIMPLE_ARRAY_GROW,
    AVOID_DATA_CONSTRUCT_RANGE,
];
const CANDIDATES: u32 = 0x011f_2bf8;
const CANDIDATES_SIZE: u32 = 0x011f_2aa0;
const CELL_IS_INTERIOR: u32 = 0x0042_5fd0;
const CHECK_GOAL_REACHED: u32 = 0x009e_8000;
const CHECK_LINE_OF_SIGHT: u32 = 0x006d_7490;
const CLAMP_ANGLE: u32 = 0x004b_1480;
const CONTROLLER_FALL_TIME: u32 = 0x0088_b0f0;
const CONTROLLER_FLAGS_TEST: u32 = 0x0062_1270;
const CONTROLLER_FLOAT_5FC: u32 = 0x008a_3b50;
const CONTROLLER_HK_POSITION: u32 = 0x0062_1a40;
const CONTROLLER_STATE: u32 = 0x005c_0880;
const CONTROLLER_SUPPORT: u32 = 0x00c6_fd60;
const COPY_16_BYTES: u32 = 0x004a_3c90;
const COPY_POINT_AT_4: u32 = 0x005c_3420;
const DEFAULT_CONSTRUCT: u32 = 0x0068_15c0;
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
const DOOR_SLOT_F0: u32 = 0xf0;
const DOUBLE_ABS: u32 = 0x00ec_6cde;
const DWORD_AT_18: u32 = 0x0096_11e0;
const EIGHTH: u32 = 0x0109_24a8;
const EMPTY_FUNCTION: u32 = 0x0048_3710;
const END_UPDATE_RANGE_SQUARED: u32 = 0x0109_2508;
const FAKE: u32 = 0x7200_0000;
const FALL_TIME_LANDED: u32 = 0x0107_4b98;
const FALL_TIME_STOP: u32 = 0x0102_90c0;
const FIFTEEN_DEGREES: u32 = 0x0109_2490;
const FIFTH: u32 = 0x0101_8a90;
const FILTER_BASE_CONSTRUCT: u32 = 0x006c_d650;
const FIND_REFERENCE_FOR_3D: u32 = 0x0056_f930;
const FIRING_LOCATION: u32 = 0x009a_8050;
const FIVE: u32 = 0x0102_0998;
const FLAGS_BIT_2: u32 = 0x006c_a0c0;
const FLAGS_BOTH_LOW: u32 = 0x006e_2330;
const FLOAT_ABS: u32 = 0x0040_8840;
const FLOAT_AT_68: u32 = 0x0069_ef80;
const FLOAT_AT_74: u32 = 0x009b_0bd0;
const FLOAT_CLAMP: u32 = 0x0053_30e0;
const FLOAT_MAX: u32 = 0x0101_6970;
const FLOAT_MAX_OF: u32 = 0x0040_4010;
const FLOAT_MIN: u32 = 0x0040_ebd0;
const FLOAT_MODULO: u32 = 0x004b_1500;
const FORM_DWORD_C: u32 = 0x0084_e3a0;
const FORTY_FIVE: u32 = 0x0103_57e8;
const FOUR: u32 = 0x0101_db80;
const FRAME_FLOAT_C: u32 = 0x0084_d030;
const FTOL: u32 = 0x00ec_62c0;
const GET_OPEN_STATE: u32 = 0x0047_b250;
const GOAL_MIN_DISTANCE: u32 = 0x011a_5d00;
const GOAL_RADIUS_BOTH_FLAGS: u32 = 0x0109_2470;
const GOAL_RADIUS_PATH_FLAG: u32 = 0x0108_b8bc;
const HALF: u32 = 0x0101_1588;
const HALF_PI: u32 = 0x0106_4f50;
const HAS_NAME: u32 = 0x0047_4cb0;
const HEIGHT_LIMIT: u32 = 0x0104_ed58;
const HK_VECTOR_TO_POINT: u32 = 0x0045_8620;
const HUNDRED: u32 = 0x0101_7a40;
const LARGE_TURN: u32 = 0x0109_2488;
const LINKED_REFERENCE: u32 = 0x0056_8e50;
const LIST_CLEAR: u32 = 0x0047_0470;
const LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const LIST_CONTAINS: u32 = 0x005f_65d0;
const LIST_COUNT: u32 = 0x005a_e380;
const LIST_DESTRUCT: u32 = 0x0046_ffb0;
const LIST_IS_EMPTY: u32 = 0x0082_56d0;
const LIST_NEXT: u32 = 0x0072_6070;
const LIST_POP_FRONT: u32 = 0x0063_f7b0;
const LIST_PUSH_FRONT: u32 = 0x005a_e3d0;
const LIST_REMOVE: u32 = 0x0090_5330;
const LIST_SET_ITEM: u32 = 0x0072_6c60;
const LOAD_BYTES: u32 = 0x0086_4980;
const LOAD_FORM_ID: u32 = 0x0086_48e0;
const LOAD_VARIABLE_SIZED: u32 = 0x0086_4a60;
const LOCATION_ASSIGN: u32 = 0x006d_1bc0;
const LOCATION_COPY: u32 = 0x006d_cc40;
const LOCATION_DEFAULT: u32 = 0x006d_cbb0;
const LOCATION_DESTRUCT: u32 = 0x004f_f7e0;
const LOCATION_FLAG_2: u32 = 0x006a_9520;
const LOCATION_FROM_POINT: u32 = 0x006d_ce10;
const LOCATION_FROM_POINT_IN_CELL: u32 = 0x006d_cee0;
const LOCATION_FROM_REFERENCE: u32 = 0x006d_cd70;
const LOCATION_GET_CELL: u32 = 0x006d_d4f0;
const LOCATION_GET_NAVMESH_AND_TRIANGLE: u32 = 0x006d_d640;
const LOCATION_GET_WORLDSPACE: u32 = 0x0044_1110;
const LOCATION_RESOLVE_NAVMESH: u32 = 0x006d_d6f0;
const LOCATION_WITHIN: u32 = 0x006d_eeb0;
const LOG_MESSAGE: u32 = 0x005b_5e40;
const LOOKING_RATE: u32 = 0x0109_24a0;
const LOOKUP_FORM: u32 = 0x0048_39c0;
const MATRIX_MAKE_X_ROTATION: u32 = 0x0052_4ac0;
const MATRIX_TIMES_POINT: u32 = 0x004b_4500;
const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
const MINUS_PI_FLOAT: u32 = 0x0106_b648;
const MIN_TURN_FACTOR: u32 = 0x0103_13d4;
const MOVER_BYTE_70: u32 = 0x0097_f2f0;
const MOVER_BYTE_71: u32 = 0x0097_fb20;
const MOVER_FACE_TARGET_POINT: u32 = 0x008b_3d10;
const MOVER_GET_LOOK_AT_POINT: u32 = 0x009d_e270;
const MOVER_MOVE_ACTOR_TO_LOCATION: u32 = 0x009d_f010;
const MOVER_MOVE_MODE_BASE: u32 = 0x009d_d130;
const MOVER_REQUEST_PATH: u32 = 0x009d_b090;
const MOVER_SLOT_1C: u32 = 0x1c;
const MOVER_VTABLE: u32 = 0x7100_1000;
const NAVMESH_ADD_AVOID_NODE: u32 = 0x0069_1510;
const NAVMESH_CLOSED_DOOR_INFO: u32 = 0x0069_9af0;
const NAVMESH_GET_TRIANGLE: u32 = 0x0055_82f0;
const NAVMESH_STATIC_AVOID_NODES: u32 = 0x0069_1660;
const NAVMESH_Z_FOR_LOCATION: u32 = 0x006d_9830;
const NINETY_FIVE_HUNDREDTHS: u32 = 0x0107_d1b8;
const NIPOINTER_ASSIGN: u32 = 0x0066_b0d0;
const NIPOINTER_CONSTRUCT_NULL: u32 = 0x0042_fb00;
const NIPOINTER_COPY: u32 = 0x0055_9a40;
const NIPOINTER_DESTRUCT: u32 = 0x0042_fa40;
const NIPOINTER_FROM_RAW: u32 = 0x0063_3c90;
const NIPOINTER_GET: u32 = 0x0055_9450;
const NIPOINTER_RELEASE: u32 = 0x0045_cec0;
const NO_POINT: u32 = 0x011f_426c;
const NO_WATER_HEIGHT: u32 = 0x0102_41b0;
const OBJECT_SLOT_128: u32 = 0x128;
const OBJECT_SLOT_27C: u32 = 0x27c;
const OBJECT_SLOT_280: u32 = 0x280;
const OBJECT_VTABLE: u32 = 0x7100_2000;
const ONE_DOUBLE: u32 = 0x0101_2070;
const ONE_TENTH_FLOAT: u32 = 0x0101_e2bc;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const PATHFIND_006D5340: u32 = 0x006d_5340;
const PATH_ADVANCE: u32 = 0x006e_7e70;
const PATH_BYTE_40: u32 = 0x006b_05d0;
const PATH_DISTANCE_AT: u32 = 0x006e_84b0;
const PATH_END_NODE: u32 = 0x006b_05a0;
const PATH_IS_USABLE: u32 = 0x009d_c530;
const PATH_LAST_NODE: u32 = 0x009d_db30;
const PATH_LENGTH: u32 = 0x006e_78d0;
const PATH_LOCATION_AFTER: u32 = 0x006e_8790;
const PATH_NODE: u32 = 0x006e_7970;
const PATH_NODE_BY_INDEX: u32 = 0x006e_78b0;
const PATH_NODE_COUNT: u32 = 0x008b_6800;
const PATH_NODE_COUNT_2: u32 = 0x005a_4320;
const PATH_PARAMETER_AT: u32 = 0x006e_8680;
const PATH_POINT_AT: u32 = 0x006e_7a10;
const PI_FLOAT: u32 = 0x0102_b3c8;
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_IS_SLEEPING: u32 = 0x0094_df60;
const PLUS_2C: u32 = 0x005d_8a70;
const PLUS_34: u32 = 0x006a_9540;
const PLUS_4: u32 = 0x0071_7e50;
const PLUS_80: u32 = 0x0096_e290;
const PLUS_C: u32 = 0x0048_d150;
const POINTER_EQUALS: u32 = 0x0082_2510;
const POINT_ADD: u32 = 0x0043_9e90;
const POINT_CONSTRUCT: u32 = 0x0041_6870;
const POINT_DIVIDE: u32 = 0x0053_d280;
const POINT_DOT: u32 = 0x004b_6190;
const POINT_LENGTH: u32 = 0x0045_7990;
const POINT_LENGTH_SQUARED: u32 = 0x004a_7290;
const POINT_LENGTH_SQUARED_XY: u32 = 0x0059_5c80;
const POINT_LENGTH_XY: u32 = 0x0058_9850;
const POINT_NORMALIZE: u32 = 0x004a_0c10;
const POINT_SCALE: u32 = 0x0043_9180;
const POINT_SUBTRACT: u32 = 0x0043_9ef0;
const POINT_SUBTRACT_ASSIGN: u32 = 0x0045_78c0;
const POINT_TIMES_MATRIX: u32 = 0x004b_3ae0;
const POINT_UNITIZE: u32 = 0x0045_7910;
const PRINTER_SLOT_PRINT: u32 = 0x14;
const PROCESS_FLAG_100000: u32 = 0x0055_2470;
const PROCESS_FLAG_4000: u32 = 0x007f_f8e0;
const PROCESS_SLOT_278: u32 = 0x278;
const P_END_NODE: u32 = 0x48;
const P_LENGTH: u32 = 0x44;
const P_NODES: u32 = 0x100;
const QUARTER: u32 = 0x0102_90b0;
const RADIANS_TO_DEGREES: u32 = 0x0102_f248;
const RADIUS_LIMIT: u32 = 0x0102_e430;
const REFERENCE_ACTIVATE: u32 = 0x0057_3170;
const REFERENCE_GET_WORLDSPACE: u32 = 0x0057_5d70;
const REFERENCE_NAME: u32 = 0x0055_d520;
const REFERENCE_PARENT_CELL: u32 = 0x008d_6f30;
const REFERENCE_POSITION: u32 = 0x0043_6aa0;
const REFERENCE_SET_TARGETED: u32 = 0x0056_4db0;
const REFERENCE_SLOT_100: u32 = 0x100;
const REFERENCE_WATER_HEIGHT: u32 = 0x0057_b0a0;
const REQUEST_AVOID_NODES: u32 = 0x0069_e390;
const REQUEST_BYTE_98: u32 = 0x0073_cb80;
const REQUEST_BYTE_99: u32 = 0x0050_5c00;
const REQUEST_BYTE_AC: u32 = 0x0063_2ce0;
const REQUEST_CONSTRUCT: u32 = 0x006e_2420;
const REQUEST_COPY_TO: u32 = 0x006e_2750;
const REQUEST_FLOAT_70: u32 = 0x0051_b860;
const REQUEST_FLOAT_8C: u32 = 0x0050_7e10;
const REQUEST_SET_AVOID_NODES: u32 = 0x006d_61e0;
const REQUEST_SET_BYTE_9C: u32 = 0x008e_7c50;
const REQUEST_SET_INITIAL_HEADING: u32 = 0x006e_2bb0;
const REQUEST_SET_ORIGIN: u32 = 0x006d_3ac0;
const RESET_MOVE_DELTA: u32 = 0x009e_8790;
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const SAVE_BYTES: u32 = 0x0086_5e50;
const SAVE_FORM_ID: u32 = 0x0086_5df0;
const SAVE_START_VARIABLE_SIZED: u32 = 0x0086_5f20;
const SAVE_VARIABLE_SIZED: u32 = 0x0086_5ff0;
const SCALE_NEAR_END: u32 = 0x0101_6248;
const SCALE_SLOW: u32 = 0x0101_df44;
const SCALE_SLOWEST: u32 = 0x0101_81bc;
const SECONDS_PER_HOUR: u32 = 0x0101_2640;
const SEGMENT_CIRCLE_INTERSECTION: u32 = 0x006b_a9e0;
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
const SETTING_VALUE: u32 = 0x0040_3e20;
const SIGNED_BYTE_AT_20: u32 = 0x0041_ca90;
const SIMPLE_ARRAY_DESTRUCT: u32 = 0x0084_54f0;
const SIMPLE_ARRAY_GROW: u32 = 0x0084_5460;
const SIN_COS: u32 = 0x0063_9730;
const SPLINE_STEP: u32 = 0x0101_ffa0;
const STAMP_OF: u32 = 0x0082_5c00;
const STATE_AT_END: u32 = 3;
const STATE_DONE: u32 = 5;
const STATE_MOVING: u32 = 2;
const STATE_ROTATED: u32 = 7;
const STEEP_PITCH: u32 = 0x0109_2478;
const STRING_APPEND: u32 = 0x0040_6d50;
const STRING_COPY: u32 = 0x0040_6d30;
const STRING_FORMAT: u32 = 0x0040_6d00;
const SUPPORT_OBJECT: u32 = 0x0081_0660;
const TEN: u32 = 0x0102_0758;
const TES_GET_WORLDSPACE: u32 = 0x004f_d3e0;
const TES_INTERIOR_CELL: u32 = 0x005f_36f0;
const TETHER_DIST_FROM_ACTOR: u32 = 0x0101_7868;
const TETHER_MIN_MOVE: u32 = 0x0101_7b78;
const THIRD: u32 = 0x0102_6998;
const THREE: u32 = 0x0102_1928;
const TRIANGLE_HAS_FLAG: u32 = 0x0069_1140;
const TRIG_004F6E40: u32 = 0x004f_6e40;
const TURN_SLOW: u32 = 0x0106_efa0;
const TURN_SLOWEST: u32 = 0x0109_2498;
const TURN_THRESHOLD: u32 = 0x0109_23dc;
const TURN_THRESHOLD_EXACT: u32 = 0x0109_23e4;
const TURN_THRESHOLD_RUNNING: u32 = 0x0109_23e0;
const TWO_DOUBLE: u32 = 0x0101_1590;
const TWO_PI_DOUBLE: u32 = 0x0101_ff48;
const TWO_PI_FLOAT: u32 = 0x0101_ff50;
const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
const VTABLE: u32 = 0x0109_23ec;
const WARP_END_FACTOR: u32 = 0x0102_90b8;
const WARP_MIN_DISTANCE: u32 = 0x0101_e6ec;
const WARP_TETHER_DISTANCE: u32 = 0x0101_e704;
const WORLDSPACE_CELL_AT: u32 = 0x0058_7550;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const Z_ANGLE_FROM_VECTOR: u32 = 0x004b_13c0;
const PATH_CALLS: &[u32] = &[
    0x0040_3e20,
    0x0040_4010,
    0x0040_6d00,
    0x0040_6d30,
    0x0040_6d50,
    0x0040_8840,
    0x0040_8d60,
    0x0041_6870,
    0x0041_81e0,
    0x0041_ca90,
    0x0042_5fd0,
    0x0042_fa40,
    0x0042_fb00,
    0x0043_6aa0,
    0x0043_7bd0,
    0x0043_7bf0,
    0x0043_9180,
    0x0043_9e90,
    0x0043_9ef0,
    0x0044_1110,
    0x0044_ddc0,
    0x0045_78c0,
    0x0045_7910,
    0x0045_7990,
    0x0045_8620,
    0x0045_cec0,
    0x0046_ffb0,
    0x0047_0470,
    0x0048_3710,
    0x0048_39c0,
    0x0048_d150,
    0x0049_38e0,
    0x0049_3bb0,
    0x0049_4710,
    0x0049_5460,
    0x0049_5be0,
    0x004a_0c10,
    0x004a_3c90,
    0x004a_7290,
    0x004a_7bd0,
    0x004b_13c0,
    0x004b_1500,
    0x004b_3ae0,
    0x004b_4500,
    0x004b_6190,
    0x004f_6e40,
    0x004f_d3e0,
    0x004f_f7e0,
    0x0050_5c00,
    0x0050_7e10,
    0x0053_30e0,
    0x0053_d280,
    0x0055_82f0,
    0x0055_9450,
    0x0055_9a40,
    0x0056_4db0,
    0x0056_f930,
    0x0058_7550,
    0x0058_9850,
    0x0059_5c80,
    0x005a_2030,
    0x005a_4320,
    0x005c_0880,
    0x005f_0c80,
    0x005f_36f0,
    0x0062_1270,
    0x0062_1a40,
    0x0063_3c90,
    0x0063_f7b0,
    0x0066_b0d0,
    0x0068_15c0,
    0x0069_1140,
    0x0069_1510,
    0x0069_1660,
    0x0069_50d0,
    0x0069_e390,
    0x0069_ef80,
    0x006a_7f60,
    0x006a_7f90,
    0x006a_9520,
    0x006a_9540,
    0x006b_05a0,
    0x006b_05d0,
    0x006b_a9e0,
    0x006c_a0c0,
    0x006d_1bc0,
    0x006d_3ac0,
    0x006d_61e0,
    0x006d_7490,
    0x006d_9830,
    0x006d_cbb0,
    0x006d_cc40,
    0x006d_cee0,
    0x006d_d4f0,
    0x006d_d640,
    0x006e_2330,
    0x006e_2420,
    0x006e_2750,
    0x006e_2bb0,
    0x006e_3850,
    0x006e_78d0,
    0x006e_7970,
    0x006e_7a10,
    0x006e_7e70,
    0x006e_84b0,
    0x006e_8680,
    0x006e_8790,
    0x0072_6070,
    0x0072_6c60,
    0x0073_cb80,
    0x0076_b610,
    0x007c_b2e0,
    0x0080_4cb0,
    0x0081_0660,
    0x0081_9a50,
    0x0082_2510,
    0x0082_56d0,
    0x0084_d030,
    0x0084_e3a0,
    0x0086_48e0,
    0x0086_4980,
    0x0086_4a60,
    0x0086_5df0,
    0x0086_5e50,
    0x0086_5f20,
    0x0086_5ff0,
    0x0086_7950,
    0x0087_7a30,
    0x0087_eeb0,
    0x0088_43a0,
    0x0088_46e0,
    0x0088_4dc0,
    0x0088_4eb0,
    0x0088_53a0,
    0x0088_b0f0,
    0x0089_7b50,
    0x008a_0b10,
    0x008a_3b50,
    0x008a_d1c0,
    0x008b_3860,
    0x008b_3c50,
    0x008b_3d10,
    0x008b_3d50,
    0x008b_6800,
    0x008b_7100,
    0x008b_c7d0,
    0x008b_e1b0,
    0x008b_e420,
    0x008c_1c00,
    0x008c_1cb0,
    0x008d_6f30,
    0x008d_8520,
    0x008e_7c50,
    0x0093_06d0,
    0x0093_1d70,
    0x0093_1d90,
    0x0093_3840,
    0x0094_df60,
    0x0096_a2d0,
    0x0097_f2f0,
    0x0097_fb20,
    0x009a_8050,
    0x009a_88e0,
    0x009a_8af0,
    0x009b_0bd0,
    0x009d_b090,
    0x009d_c530,
    0x009d_d130,
    0x009d_db30,
    0x009d_e270,
    0x009d_fd70,
    0x009d_fe40,
    0x009d_fed0,
    0x009e_16c0,
    0x009e_20a0,
    0x009e_20c0,
    0x009e_22d0,
    0x009e_2690,
    0x009e_27e0,
    0x009e_2aa0,
    0x009e_32d0,
    0x009e_3520,
    0x009e_3560,
    0x009e_3970,
    0x009e_3c00,
    0x009e_3d50,
    0x009e_4450,
    0x009e_4800,
    0x009e_4c60,
    0x009e_4cf0,
    0x009e_5480,
    0x009e_5690,
    0x009e_5ab0,
    0x009e_5ae0,
    0x009e_68c0,
    0x009e_6900,
    0x009e_7550,
    0x009e_7610,
    0x009e_77d0,
    0x009e_7d70,
    0x009e_98d0,
    0x009e_9950,
    0x009e_9980,
    0x00aa_13e0,
    0x00c6_fd60,
    0x00ec_43fb,
    0x00ec_62c0,
    0x00ec_6cde,
];

struct World {
    this: Ptr<H>,
    actor: u32,
    mover: u32,
    path: u32,
    request: u32,
}

fn actor_slots(e: &mut Engine) {
    let slots = [
        (ACTOR_SLOT_LOCATION, FAKE),
        (ACTOR_SLOT_GET_HEADING, FAKE + 1),
        (ACTOR_SLOT_SET_HEADING, FAKE + 2),
        (ACTOR_SLOT_TURN_SPEED, FAKE + 3),
        (ACTOR_SLOT_21C, FAKE + 4),
        (ACTOR_SLOT_214, FAKE + 5),
        (ACTOR_SLOT_PROCESS, FAKE + 6),
        (ACTOR_SLOT_ANIMATION, FAKE + 7),
        (ACTOR_SLOT_2C0, FAKE + 8),
        (ACTOR_SLOT_42C, FAKE + 7),
        (REFERENCE_SLOT_100, FAKE + 9),
    ];
    e.map(ACTOR_VTABLE, 0x1000);
    for (slot, target) in slots {
        e.mem.set_u32(ACTOR_VTABLE + slot, target);
    }
    e.register_double(FAKE, |_, a| ret_u32(a[0] + A_LOCATION));
    e.register_double(FAKE + 1, |e, a| ret_f(e.mem.f32(a[0] + A_HEADING) as f64));
    e.register_double(FAKE + 2, |e, a| {
        e.mem.set_f32(a[0] + A_HEADING, f(a, 1));
        Ret::default()
    });
    e.register_double(
        FAKE + 3,
        |e, a| ret_f(e.mem.f32(a[0] + A_TURN_SPEED) as f64),
    );
    e.register_double(FAKE + 4, |e, a| ret_u32(e.mem.u8(a[0] + A_FLAG_21C) as u32));
    e.register_double(FAKE + 5, |e, a| ret_u32(e.mem.u32(a[0] + A_SLOT_214)));
    e.register_double(FAKE + 6, |e, a| ret_u32(e.mem.u32(a[0] + A_PROCESS)));
    e.register_double(FAKE + 7, |_, _| Ret::default());
    e.register_double(FAKE + 8, |_, _| Ret::default());
    e.register_double(FAKE + 9, |_, _| ret_u32(1));
    e.map(MOVER_VTABLE, 0x1000);
    e.mem.set_u32(MOVER_VTABLE + MOVER_SLOT_1C, FAKE + 10);
    e.register_double(FAKE + 10, |e, a| ret_u32(e.mem.u32(a[0] + 0x34)));
    e.map(OBJECT_VTABLE, 0x1000);
    for slot in [
        PROCESS_SLOT_278,
        OBJECT_SLOT_27C,
        OBJECT_SLOT_280,
        OBJECT_SLOT_128,
    ] {
        e.mem.set_u32(OBJECT_VTABLE + slot, FAKE + 7);
    }
}

fn avoid_list(e: &mut Engine, this: Ptr<H>, first: u32, third: u32) -> (u32, u32) {
    let second = e.mem.alloc(8);
    let last = e.mem.alloc(8);
    let head = this.addr() + 0x58;
    e.mem.set_u32(head, first);
    e.mem.set_u32(head + 4, second);
    e.mem.set_u32(second + 4, last);
    e.mem.set_u32(last, third);
    (second, last)
}

fn calls(e: &Engine, address: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(a, _)| *a == address)
        .map(|(_, w)| w.clone())
        .collect()
}

fn f(a: &[u32], i: usize) -> f32 {
    f32::from_bits(a[i])
}

fn handler_vtable(e: &mut Engine) {
    let slots: [u32; 33] = [
        0x009e_0160,
        0x009e_0470,
        0x009e_0930,
        0x009e_0a00,
        0x009e_16e0,
        0x009e_1d50,
        0x009e_2830,
        0x009e_28a0,
        0x009e_3a70,
        0x009e_3b60,
        0x009e_2860,
        0x009e_2900,
        0x0070_ec90,
        0x008d_0360,
        0x009e_6ba0,
        0x009e_2a80,
        0x009e_3be0,
        0x009e_3110,
        0x005f_5f80,
        0x009e_32f0,
        0x009e_3990,
        0x009e_3360,
        0x009e_3380,
        0x009e_8690,
        0x009e_8b50,
        0x0048_3710,
        0x008d_05e0,
        0x0048_3710,
        0x009e_39c0,
        0x009e_8800,
        0x009e_8f80,
        0x009e_9390,
        0x009e_9760,
    ];
    e.put_vtable(VTABLE, &slots);
    e.register_double(0x008d_0360, |_, _| ret_u32(1));
    e.register_double(0x005f_5f80, |e, a| ret_u32(e.mem.u32(a[0] + 0x60)));
}

fn helpers(e: &mut Engine) {
    for address in CALLEES {
        e.register_double(*address, |_, _| Ret::default());
    }
    e.register_double(NIPOINTER_GET, |e, a| ret_u32(e.mem.u32(a[0])));
    e.register_double(NIPOINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret_u32(a[0])
    });
    e.register_double(NIPOINTER_FROM_RAW, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret_u32(a[0])
    });
    e.register_double(NIPOINTER_COPY, |e, a| {
        let v = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], v);
        ret_u32(a[0])
    });
    e.register_double(SETTING_VALUE, |_, a| ret_u32(a[0] + 4));
    e.register_double(SETTING_BOOL, |_, a| ret_u32(a[0] + 4));
    e.register_double(DEFAULT_CONSTRUCT, |_, a| ret_u32(a[0]));
    e.register_double(POINT_CONSTRUCT, |e, a| {
        set_point(e, a[0], [f(a, 1), f(a, 2), f(a, 3)]);
        ret_u32(a[0])
    });
    e.register_double(POINT_SUBTRACT, |e, a| {
        let l = point(e, a[0]);
        let r = point(e, a[2]);
        set_point(e, a[1], [l[0] - r[0], l[1] - r[1], l[2] - r[2]]);
        ret_u32(a[1])
    });
    e.register_double(POINT_ADD, |e, a| {
        let l = point(e, a[0]);
        let r = point(e, a[2]);
        set_point(e, a[1], [l[0] + r[0], l[1] + r[1], l[2] + r[2]]);
        ret_u32(a[1])
    });
    e.register_double(POINT_SUBTRACT_ASSIGN, |e, a| {
        let l = point(e, a[0]);
        let r = point(e, a[1]);
        set_point(e, a[0], [l[0] - r[0], l[1] - r[1], l[2] - r[2]]);
        ret_u32(a[0])
    });
    e.register_double(POINT_SCALE, |e, a| {
        let l = point(e, a[0]);
        let s = f(a, 1);
        set_point(e, a[0], [l[0] * s, l[1] * s, l[2] * s]);
        ret_u32(a[0])
    });
    e.register_double(POINT_DIVIDE, |e, a| {
        let l = point(e, a[0]);
        let s = f(a, 2);
        set_point(e, a[1], [l[0] / s, l[1] / s, l[2] / s]);
        ret_u32(a[1])
    });
    e.register_double(POINT_LENGTH, |e, a| {
        let p = point(e, a[0]);
        ret_f(((p[0] * p[0] + p[1] * p[1] + p[2] * p[2]) as f64).sqrt())
    });
    e.register_double(POINT_LENGTH_SQUARED, |e, a| {
        let p = point(e, a[0]);
        ret_f((p[0] * p[0] + p[1] * p[1] + p[2] * p[2]) as f64)
    });
    e.register_double(POINT_LENGTH_XY, |e, a| {
        let p = point(e, a[0]);
        ret_f(((p[0] * p[0] + p[1] * p[1]) as f64).sqrt())
    });
    e.register_double(POINT_LENGTH_SQUARED_XY, |e, a| {
        let p = point(e, a[0]);
        ret_f((p[0] * p[0] + p[1] * p[1]) as f64)
    });
    e.register_double(POINT_DOT, |e, a| {
        let l = point(e, a[0]);
        let r = point(e, a[1]);
        ret_f((l[0] * r[0] + l[1] * r[1] + l[2] * r[2]) as f64)
    });
    e.register_double(POINT_NORMALIZE, |e, a| {
        let p = point(e, a[0]);
        let l = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
        if l > 1e-6 {
            set_point(e, a[0], [p[0] / l, p[1] / l, p[2] / l]);
        }
        Ret::default()
    });
    e.register_double(POINT_UNITIZE, |e, a| {
        let p = point(e, a[0]);
        let l = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
        if l > 1e-6 {
            set_point(e, a[0], [p[0] / l, p[1] / l, p[2] / l]);
        }
        ret_f(l as f64)
    });
    e.register_double(MATRIX_TIMES_POINT, |e, a| {
        let m: Vec<f32> = (0..9).map(|i| e.mem.f32(a[0] + 4 * i)).collect();
        let p = point(e, a[2]);
        let r = [
            m[0] * p[0] + m[1] * p[1] + m[2] * p[2],
            m[3] * p[0] + m[4] * p[1] + m[5] * p[2],
            m[6] * p[0] + m[7] * p[1] + m[8] * p[2],
        ];
        set_point(e, a[1], r);
        ret_u32(a[1])
    });
    e.register_double(COPY_POINT_AT_4, |e, a| {
        let p = point(e, a[0] + 4);
        set_point(e, a[1], p);
        ret_u32(a[1])
    });
    e.register_double(PLUS_4, |_, a| ret_u32(a[0] + 4));
    e.register_double(PLUS_34, |_, a| ret_u32(a[0] + 0x34));
    e.register_double(PLUS_C, |_, a| ret_u32(a[0] + 0xc));
    e.register_double(FLOAT_ABS, |_, a| ret_f(f(a, 0).abs() as f64));
    e.register_double(FLOAT_MAX_OF, |_, a| ret_f(f(a, 0).max(f(a, 1)) as f64));
    e.register_double(FLOAT_CLAMP, |e, a| {
        let v = e.mem.f32(a[0]).clamp(f(a, 1), f(a, 2));
        e.mem.set_f32(a[0], v);
        Ret::default()
    });
    e.register_double(CLAMP_ANGLE, |_, a| ret_f(f(a, 0) as f64));
    e.register_double(Z_ANGLE_FROM_VECTOR, |e, a| {
        let p = point(e, a[0]);
        ret_f((p[0] as f64).atan2(p[1] as f64))
    });
    e.register_double(ANGLE_DIFFERENCE, |e, a| {
        let d = f(a, 1) - f(a, 0);
        e.mem.set_f32(a[2], if d == 0.0 { 0.0 } else { d.signum() });
        ret_f(d as f64)
    });
    e.register_double(SIN_COS, |e, a| {
        let angle = f(a, 0);
        e.mem.set_f32(a[1], angle.sin());
        e.mem.set_f32(a[2], angle.cos());
        Ret::default()
    });
    e.register_double(FTOL, |_, a| ret_u32(f64::take(a, &mut 0) as i32 as u32));
    e.register_double(PATH_NODE_COUNT, |e, a| ret_u32(e.mem.u32(a[0] + 8)));
    e.register_double(PATH_NODE_COUNT_2, |e, a| ret_u32(e.mem.u32(a[0] + 8)));
    e.register_double(PATH_BYTE_40, |e, a| ret_u32(e.mem.u8(a[0] + 0x40) as u32));
    e.register_double(PATH_LENGTH, |e, a| ret_f(e.mem.f32(a[0] + P_LENGTH) as f64));
    e.register_double(PATH_END_NODE, |e, a| ret_u32(e.mem.u32(a[0] + P_END_NODE)));
    e.register_double(PATH_NODE, |e, a| {
        ret_u32(e.mem.u32(a[0] + P_NODES + 4 * a[1]))
    });
    e.register_double(FLOAT_AT_68, |e, a| ret_f(e.mem.f32(a[0] + 0x68) as f64));
    e.register_double(FLOAT_AT_74, |e, a| ret_f(e.mem.f32(a[0] + 0x74) as f64));
    e.register_double(MOVER_MOVE_MODE_BASE, |e, a| {
        ret_u32(e.mem.u32(a[0] + 0x34) & 0xff00)
    });
    e.register_double(MOVER_FACE_TARGET_POINT, |e, a| {
        ret_u32(e.mem.u8(a[0] + 0x73) as u32)
    });
    e.register_double(MOVER_BYTE_70, |e, a| ret_u32(e.mem.u8(a[0] + 0x70) as u32));
    e.register_double(MOVER_BYTE_71, |e, a| ret_u32(e.mem.u8(a[0] + 0x71) as u32));
    e.register_double(MOVER_GET_LOOK_AT_POINT, |e, a| {
        if e.mem.u8(a[0] + 0x73) == 0 {
            return ret_u32(0);
        }
        let p = point(e, a[0] + 4);
        set_point(e, a[1], p);
        ret_u32(1)
    });
    e.register_double(ACTOR_GET_RADIUS, |e, a| {
        ret_f(e.mem.f32(a[0] + A_RADIUS) as f64)
    });
    e.register_double(ACTOR_CAN_MOVE, |e, a| {
        ret_u32(e.mem.u8(a[0] + A_CAN_MOVE) as u32)
    });
    e.register_double(ACTOR_GET_CHAR_CONTROLLER, |e, a| {
        ret_u32(e.mem.u32(a[0] + A_CONTROLLER))
    });
    e.register_double(ACTOR_GET_LOOKING, |e, a| {
        ret_f(e.mem.f32(a[0] + A_LOOKING) as f64)
    });
    e.register_double(ACTOR_SET_LOOKING, |e, a| {
        e.mem.set_f32(a[0] + A_LOOKING, f(a, 1));
        Ret::default()
    });
    e.register_double(ACTOR_GET_CURRENT_SPEED, |e, a| {
        ret_f(e.mem.f32(a[0] + A_SPEED) as f64)
    });
    e.register_double(ACTOR_GET_RUN_SPEED, |e, a| {
        ret_f(e.mem.f32(a[0] + A_SPEED) as f64 * 2.0)
    });
    e.register_double(ACTOR_GET_WALK_SPEED, |e, a| {
        ret_f(e.mem.f32(a[0] + A_SPEED) as f64)
    });
    e.register_double(ACTOR_PROCESS, |e, a| ret_u32(e.mem.u32(a[0] + A_PROCESS)));
    e.register_double(LIST_NEXT, |e, a| ret_u32(e.mem.u32(a[0] + 4)));
    e.register_double(ARRAY_SIZE, |e, a| ret_u32(e.mem.u32(a[0] + 8)));
    e.register_double(ARRAY_IS_EMPTY, |e, a| {
        ret_u32((e.mem.u32(a[0] + 8) == 0) as u32)
    });
    e.register_double(ARRAY_ELEMENT, |e, a| {
        ret_u32(e.mem.u32(a[0] + 4) + 4 * a[1])
    });
    e.register_double(ARRAY_ELEMENT_8, |e, a| {
        ret_u32(e.mem.u32(a[0] + 4) + 8 * a[1])
    });
    e.register_double(LIST_IS_EMPTY, |e, a| {
        ret_u32((e.mem.u32(a[0]) == 0 && e.mem.u32(a[0] + 4) == 0) as u32)
    });
}

fn node(e: &mut Engine, location: [f32; 3]) -> u32 {
    let node = e.mem.alloc(0x40);
    set_point(e, node + 8, location);
    node
}

fn point(e: &Engine, p: u32) -> [f32; 3] {
    [e.mem.f32(p), e.mem.f32(p + 4), e.mem.f32(p + 8)]
}

fn ret_f(v: f64) -> Ret {
    Ret {
        st0: v,
        ..Ret::default()
    }
}

fn ret_u32(v: u32) -> Ret {
    Ret {
        eax: v,
        ..Ret::default()
    }
}

fn set_data(e: &mut Engine) {
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_6000,
        0x0101_7000,
        0x0101_8000,
        0x0101_a000,
        0x0101_d000,
        0x0101_e000,
        0x0101_f000,
        0x0102_0000,
        0x0102_1000,
        0x0102_3000,
        0x0102_4000,
        0x0102_6000,
        0x0102_8000,
        0x0102_9000,
        0x0102_b000,
        0x0102_e000,
        0x0102_f000,
        0x0103_1000,
        0x0103_5000,
        0x0104_e000,
        0x0106_4000,
        0x0106_b000,
        0x0106_e000,
        0x0107_4000,
        0x0107_d000,
        0x0108_b000,
        0x0109_2000,
        0x011a_3000,
        0x011a_5000,
        0x011a_9000,
        0x011c_d000,
        0x011d_e000,
        0x011e_0000,
        0x011f_2000,
        0x011f_4000,
        0x011f_6000,
    ] {
        e.map(page, 0x1000);
    }
    let floats: &[(u32, f32)] = &[
        (FLOAT_MAX, f32::MAX),
        (MINUS_ONE_FLOAT, -1.0),
        (TETHER_MIN_MOVE, 10.0),
        (TETHER_DIST_FROM_ACTOR, 20.0),
        (ONE_TENTH_FLOAT, 0.1),
        (GOAL_RADIUS_PATH_FLAG, 900.0),
        (GOAL_RADIUS_BOTH_FLAGS, 6400.0),
        (TURN_THRESHOLD, 0.017_453_292),
        (PI_FLOAT, std::f32::consts::PI),
        (MINUS_PI_FLOAT, -std::f32::consts::PI),
        (ANGLE_LEFT, -std::f32::consts::FRAC_PI_2),
        (ANGLE_RIGHT, std::f32::consts::FRAC_PI_2),
        (TWO_PI_FLOAT, std::f32::consts::TAU),
        (SCALE_SLOWEST, 0.05),
        (SCALE_SLOW, 0.2),
        (SCALE_NEAR_END, 0.5),
        (MIN_TURN_FACTOR, 0.025),
        (TURN_THRESHOLD_EXACT, 0.017_453_292),
        (TURN_THRESHOLD_RUNNING, 0.523_598_8),
        (AVOID_RADIUS_WALK, 1.5),
        (AVOID_RADIUS_RUN, 1.75),
        (AVOID_NODE_WEIGHT, 2.0),
        (AVOID_FACTOR_WALK, 0.707_106_8),
        (AVOID_FACTOR_RUN, 0.866),
        (GOAL_MIN_DISTANCE, 25.0),
        (WARP_MIN_DISTANCE, 64.0),
        (WARP_TETHER_DISTANCE, 128.0),
    ];
    for (address, value) in floats {
        e.set_global(*address, *value);
    }
    let doubles: &[(u32, f64)] = &[
        (ZERO_DOUBLE, 0.0),
        (ONE_DOUBLE, 1.0),
        (MINUS_ONE_DOUBLE, -1.0),
        (NINETY_FIVE_HUNDREDTHS, 0.949_999_988_079_071),
        (FALL_TIME_STOP, 0.4),
        (FALL_TIME_LANDED, 0.65),
        (QUARTER, 0.25),
        (HUNDRED, 100.0),
        (DEGREES_TO_RADIANS, 0.017_453_292_384_743_69),
        (STEEP_PITCH, 1.535_889_744_758_606),
        (TWO_PI_DOUBLE, std::f64::consts::TAU),
        (HALF_PI, std::f64::consts::FRAC_PI_2),
        (HALF, 0.5),
        (TWO_DOUBLE, 2.0),
        (THREE, 3.0),
        (FOUR, 4.0),
        (FIVE, 5.0),
        (TEN, 10.0),
        (FORTY_FIVE, 45.0),
        (EIGHTH, 0.125),
        (FIFTH, 0.2),
        (THIRD, 0.33),
        (SPLINE_STEP, 0.1),
        (RADIANS_TO_DEGREES, 57.295_780_181_884_77),
        (FIFTEEN_DEGREES, 0.261_799_395_084_381_1),
        (LARGE_TURN, 135.0),
        (BLOCK_TIME, 1.5),
        (RADIUS_LIMIT, 128.0),
        (HEIGHT_LIMIT, 180.0),
        (AVOID_RANGE_SQUARED, 1.0e6),
        (NO_WATER_HEIGHT, -3.402_823_466_385_288_6e38),
        (LOOKING_RATE, 1.308_996_9),
        (TURN_SLOWEST, 2.700_000_047_683_716),
        (TURN_SLOW, 1.600_000_023_841_858),
        (SECONDS_PER_HOUR, 3600.0),
        (END_UPDATE_RANGE_SQUARED, 25600.0),
        (WARP_END_FACTOR, f64::from(0.6f32)),
    ];
    for (address, value) in doubles {
        e.set_global(*address, *value);
    }

    let settings: &[(u32, f32)] = &[
        (SETTING_AVOIDANCE_TIMER, 2.0),
        (SETTING_TURN_RATE_A, 1.0),
        (SETTING_TURN_RATE_B, 1.0),
        (SETTING_TURN_RATE_C, 1.0),
        (SETTING_TURN_RATE_D, 1.0),
        (SETTING_MIN_ROTATE_TIME, 0.5),
        (SETTING_AVOID_CONTROLLER_LIMIT, 1.0),
        (SETTING_AVOID_LOOK_AHEAD, 1.0),
        (SETTING_AVOID_NEAR, 50.0),
        (SETTING_AVOID_THRESHOLD, 1.0),
        (SETTING_AVOID_WAIT_TIME, 3.0),
        (SETTING_AVOID_MIN_TIMER, 4.0),
        (SETTING_AVOID_REPATH_TIMER, 5.0),
        (SETTING_AVOID_NODE_WEIGHT, 6.0),
        (SETTING_PATH_LEAD, 30.0),
    ];
    for (address, value) in settings {
        e.set_global(*address + 4, *value);
    }
    e.set_global(SETTING_AVOIDANCE_ENABLED + 4, 1u8);
    set_point(e, NO_POINT, [0.0, 0.0, 0.0]);
}

fn set_point(e: &mut Engine, p: u32, v: [f32; 3]) {
    for (i, c) in v.iter().enumerate() {
        e.mem.set_f32(p + 4 * i as u32, *c);
    }
}

fn world(e: &mut Engine) -> World {
    set_data(e);
    helpers(e);
    actor_slots(e);
    handler_vtable(e);
    e.map(PLAYER, 4);
    let player = e.mem.alloc(0x200);
    e.mem.set_u32(player, ACTOR_VTABLE);
    e.set_global(PLAYER, player);
    let actor = e.mem.alloc(0x200);
    e.mem.set_u32(actor, ACTOR_VTABLE);
    e.mem.set_u8(actor + A_CAN_MOVE, 1);
    e.mem.set_f32(actor + A_RADIUS, 30.0);
    e.mem.set_f32(actor + A_TURN_SPEED, 90.0);
    e.mem.set_f32(actor + A_SPEED, 100.0);
    let mover = e.mem.alloc(0x88);
    e.mem.set_u32(mover, MOVER_VTABLE);
    let path = e.mem.alloc(0x200);
    let request = e.mem.alloc(0xb0);
    let this: Ptr<H> = e.new_object();
    e.mem.set_u32(this.addr(), VTABLE);
    e.set(this, H::pActor, Ptr::new(actor));
    e.set(this, H::pActorMover, Ptr::new(mover));
    e.set(this, H::spPath, Ptr::new(path));
    e.set(this, H::spRequest, Ptr::new(request));
    World {
        this,
        actor,
        mover,
        path,
        request,
    }
}

fn prepare_force_move_mode_sets_the_mode(e: &mut Engine) -> Vec<u32> {
    let w = world(e);
    args![w.this, 0x77u32].to_vec()
}

fn prepare_waiting_for_avoidance_is_avoid_state_2(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    if stage == 0 {
        return args![w.this].to_vec();
    }

    e.call(0x009e_2a80, &args![w.this]);
    e.set(w.this, H::eAvoidState, 2);
    args![w.this].to_vec()
}

fn prepare_movement_blocked_flag(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    if stage == 0 {
        return args![w.this].to_vec();
    }

    e.call(0x009e_3be0, &args![w.this]);
    e.set(w.this, H::bMovementBlocked, true);
    args![w.this].to_vec()
}

fn prepare_unblock_clears_flag_and_time(e: &mut Engine) -> Vec<u32> {
    let w = world(e);
    e.set(w.this, H::bMovementBlocked, true);
    e.set(w.this, H::fBlockTime, 3.0);
    args![w.this].to_vec()
}

fn prepare_next_tether_point_is_the_tether_target(e: &mut Engine) -> Vec<u32> {
    let w = world(e);
    let result = e.mem.alloc(12);
    set_point(e, w.this.addr() + 0x34, [4.0, 5.0, 6.0]);
    args![w.this, result].to_vec()
}

fn prepare_distance_traveled_remaining_and_percent(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    e.set(w.this, H::fDistanceTraveled, 30.0);
    e.set(w.this, H::fPathLength, 120.0);
    if stage == 0 {
        return args![w.this].to_vec();
    }

    e.call(0x009e_2830, &args![w.this]);
    if stage == 1 {
        return args![w.this].to_vec();
    }

    e.call(0x009e_2860, &args![w.this]);
    if stage == 2 {
        return args![w.this].to_vec();
    }

    e.call(0x009e_28a0, &args![w.this]);
    e.set(w.this, H::fDistanceTraveled, 150.0);
    if stage == 3 {
        return args![w.this].to_vec();
    }

    e.call(0x009e_2860, &args![w.this]);
    if stage == 4 {
        return args![w.this].to_vec();
    }

    e.call(0x009e_28a0, &args![w.this]);
    e.set(w.this, H::fPathLength, 0.0);
    if stage == 5 {
        return args![w.this].to_vec();
    }

    e.call(0x009e_28a0, &args![w.this]);
    e.set(w.this, H::spPath, Ptr::NULL);
    args![w.this].to_vec()
}

fn prepare_constructor_without_path_sets_the_defaults(e: &mut Engine) -> Vec<u32> {
    let w = world(e);
    let this: Ptr<H> = e.new_object();
    args![this, w.actor, w.mover].to_vec()
}

fn prepare_end_avoidance(e: &mut Engine) -> Vec<u32> {
    let w = world(e);
    e.set(w.this, H::eAvoidState, 4);
    e.set(w.this, H::fActorAvoidanceTimer, 2.0);
    args![w.this].to_vec()
}

fn prepare_move_delta_is_handed_out_once(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    let result = e.mem.alloc(12);
    set_point(e, w.this.addr() + 0x1c, [1.0, 2.0, 3.0]);
    e.set(w.this, H::bDeltaComputedThisFrame, true);
    if stage == 0 {
        return args![w.this, result].to_vec();
    }

    e.call(0x009e_32f0, &args![w.this, result]);
    args![w.this, result].to_vec()
}

fn prepare_move_delta_forward_speed(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    if stage == 0 {
        return args![w.this, 0.5f32].to_vec();
    }

    e.call(0x009e_3520, &args![w.this, 0.5f32]);

    e.mem.set_f32(w.this.addr() + 0x20, 1.0);
    e.register_double(ACTOR_COMPUTE_MOVE_DELTA, |_, _| ret_u32(1));
    args![w.this, 0.5f32].to_vec()
}

fn prepare_constructor_with_path_is_done_only_without_path_and_request(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let w = world(e);
    e.register_double(POINTER_EQUALS, |e, a| {
        ret_u32((e.mem.u32(a[0]) == a[1]) as u32)
    });
    let holder = e.mem.alloc(4);
    let this: Ptr<H> = e.new_object();
    if stage == 0 {
        return args![this, w.actor, w.mover, holder, 0u32].to_vec();
    }

    e.call(0x009e_0190, &args![this, w.actor, w.mover, holder, 0u32]);
    if stage == 1 {
        return args![this, w.actor, w.mover, holder, w.request].to_vec();
    }

    e.call(
        0x009e_0190,
        &args![this, w.actor, w.mover, holder, w.request],
    );

    e.mem.set_u32(holder, w.path);
    args![this, w.actor, w.mover, holder, 0u32].to_vec()
}

fn prepare_destructor_body_releases_path_request_and_list(e: &mut Engine) -> Vec<u32> {
    let w = world(e);
    args![w.this].to_vec()
}

fn prepare_node_location_by_index(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    let result = e.mem.alloc(12);
    e.mem.set_u32(w.path + 8, 1);
    let first = node(e, [5.0, 6.0, 7.0]);
    e.mem.set_u32(w.path + P_NODES, first);
    if stage == 0 {
        return args![w.this, 0u32, result].to_vec();
    }

    e.call(0x009e_3b60, &args![w.this, 0u32, result]);
    args![w.this, 1u32, result].to_vec()
}

fn prepare_tether_distances_from_the_request(e: &mut Engine) -> Vec<u32> {
    let w = world(e);
    e.mem.set_f32(w.request + 0x68, 50.0);
    args![w.this].to_vec()
}

fn prepare_clear_movement_resets_the_handler(e: &mut Engine) -> Vec<u32> {
    let w = world(e);
    e.mem.set_u32(w.mover + 0x34, 0x0203);
    e.set(w.this, H::eDoorState, 2);
    e.set(w.this, H::bWaitingForUpdate, true);
    args![w.this].to_vec()
}

fn prepare_save_game_writes_fields_door_and_avoid_list(e: &mut Engine) -> Vec<u32> {
    let w = world(e);
    let buffer = e.mem.alloc(4);
    e.set(w.this, H::pCurrentDoor, Ptr::new(0x5000));
    avoid_list(e, w.this, 0x6000, 0x7000);
    e.register_double(SAVE_START_VARIABLE_SIZED, |_, _| ret_u32(77));
    args![w.this, buffer].to_vec()
}

fn prepare_looking_moves_at_75_degrees_per_second(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    if stage == 0 {
        return args![w.this, 0.1f32, 1.0f32].to_vec();
    }

    e.call(0x009e_4c60, &args![w.this, 0.1f32, 1.0f32]);
    let _ = e.mem.f32(w.actor + A_LOOKING);
    args![w.this, 10.0f32, 1.0f32].to_vec()
}

fn prepare_end_rotate_at_the_last_node(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    if stage == 0 {
        return args![w.this].to_vec();
    }

    e.call(0x009e_7550, &args![w.this]);
    e.register_double(REQUEST_BYTE_99, |_, _| ret_u32(1));
    e.register_double(REQUEST_FLOAT_8C, |_, _| ret_f(1.0));
    e.mem.set_u32(w.path + 8, 3);
    e.mem.set_u16(w.mover + 0x42, 2);
    if stage == 1 {
        return args![w.this].to_vec();
    }

    e.call(0x009e_7550, &args![w.this]);

    e.set(w.this, H::bRotateMode, false);
    e.mem.set_u16(w.mover + 0x42, 0);
    args![w.this].to_vec()
}

fn prepare_next_node_location(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    let result = e.mem.alloc(12);
    set_point(e, w.actor + A_LOCATION, [1.0, 1.0, 1.0]);
    if stage == 0 {
        return args![w.this, result].to_vec();
    }

    e.call(0x009e_3a70, &args![w.this, result]);

    e.mem.set_u32(w.path + 8, 2);
    let second = node(e, [2.0, 2.0, 2.0]);
    e.mem.set_u32(w.path + P_NODES + 4, second);
    if stage == 1 {
        return args![w.this, result].to_vec();
    }

    e.call(0x009e_3a70, &args![w.this, result]);

    let end = node(e, [3.0, 3.0, 3.0]);
    e.mem.set_u32(w.path + P_END_NODE, end);
    e.set(w.this, H::iCurrentNodeIndex, 1);
    args![w.this, result].to_vec()
}

fn prepare_init_rotation_only_starts_a_turn(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    if stage == 0 {
        return args![w.this, 1.0f32, false].to_vec();
    }

    e.call(0x009e_0930, &args![w.this, 1.0f32, false]);

    e.set(w.this, H::bRotateMode, false);
    args![w.this, 0.0f32, false].to_vec()
}

fn prepare_load_version_3(e: &mut Engine) -> Vec<u32> {
    let w = world(e);
    let buffer = e.mem.alloc(8);
    let vtable = e.mem.alloc(4);
    e.mem.set_u32(buffer, vtable);
    e.mem.set_u32(vtable, FAKE + 21);
    e.register_double(FAKE + 21, |e, a| ret_u32(e.mem.u32(a[0] + 4)));
    e.register_double(LOAD_VARIABLE_SIZED, |_, _| ret_u32(2));
    e.register_double(LOAD_FORM_ID, |e, a| {
        let next = e.mem.u32(a[1]) + 0x100;
        e.mem.set_u32(a[1], next);
        Ret::default()
    });
    let pushed = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let record = pushed.clone();
    e.register_double(LIST_PUSH_FRONT, move |e, a| {
        record.borrow_mut().push((a[0], e.mem.u32(a[1])));
        Ret::default()
    });
    e.mem.set_u32(buffer + 4, 3u32);
    args![w.this, buffer].to_vec()
}

fn prepare_load_version_4(e: &mut Engine) -> Vec<u32> {
    let w = world(e);
    let buffer = e.mem.alloc(8);
    let vtable = e.mem.alloc(4);
    e.mem.set_u32(buffer, vtable);
    e.mem.set_u32(vtable, FAKE + 21);
    e.register_double(FAKE + 21, |e, a| ret_u32(e.mem.u32(a[0] + 4)));
    e.register_double(LOAD_VARIABLE_SIZED, |_, _| ret_u32(2));
    e.register_double(LOAD_FORM_ID, |e, a| {
        let next = e.mem.u32(a[1]) + 0x100;
        e.mem.set_u32(a[1], next);
        Ret::default()
    });
    let pushed = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let record = pushed.clone();
    e.register_double(LIST_PUSH_FRONT, move |e, a| {
        record.borrow_mut().push((a[0], e.mem.u32(a[1])));
        Ret::default()
    });
    e.mem.set_u32(buffer + 4, 4u32);
    args![w.this, buffer].to_vec()
}

fn prepare_load_version_12(e: &mut Engine) -> Vec<u32> {
    let w = world(e);
    let buffer = e.mem.alloc(8);
    let vtable = e.mem.alloc(4);
    e.mem.set_u32(buffer, vtable);
    e.mem.set_u32(vtable, FAKE + 21);
    e.register_double(FAKE + 21, |e, a| ret_u32(e.mem.u32(a[0] + 4)));
    e.register_double(LOAD_VARIABLE_SIZED, |_, _| ret_u32(2));
    e.register_double(LOAD_FORM_ID, |e, a| {
        let next = e.mem.u32(a[1]) + 0x100;
        e.mem.set_u32(a[1], next);
        Ret::default()
    });
    let pushed = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let record = pushed.clone();
    e.register_double(LIST_PUSH_FRONT, move |e, a| {
        record.borrow_mut().push((a[0], e.mem.u32(a[1])));
        Ret::default()
    });
    e.mem.set_u32(buffer + 4, 12u32);
    args![w.this, buffer].to_vec()
}

fn prepare_load_version_18(e: &mut Engine) -> Vec<u32> {
    let w = world(e);
    let buffer = e.mem.alloc(8);
    let vtable = e.mem.alloc(4);
    e.mem.set_u32(buffer, vtable);
    e.mem.set_u32(vtable, FAKE + 21);
    e.register_double(FAKE + 21, |e, a| ret_u32(e.mem.u32(a[0] + 4)));
    e.register_double(LOAD_VARIABLE_SIZED, |_, _| ret_u32(2));
    e.register_double(LOAD_FORM_ID, |e, a| {
        let next = e.mem.u32(a[1]) + 0x100;
        e.mem.set_u32(a[1], next);
        Ret::default()
    });
    let pushed = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let record = pushed.clone();
    e.register_double(LIST_PUSH_FRONT, move |e, a| {
        record.borrow_mut().push((a[0], e.mem.u32(a[1])));
        Ret::default()
    });
    e.mem.set_u32(buffer + 4, 18u32);
    args![w.this, buffer].to_vec()
}

fn prepare_deleted_reference_leaves_door_candidates_and_avoid_list(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let w = world(e);
    let reference = e.mem.alloc(0x10);
    e.mem.set_u32(reference, ACTOR_VTABLE);
    let other = e.mem.alloc(0x10);
    e.set(w.this, H::pCurrentDoor, Ptr::new(reference));
    e.set(w.this, H::eDoorState, 2);
    e.set(w.this, H::eAvoidState, 3);
    let buffer = e.mem.alloc(12);
    for (i, v) in [reference, other, reference].into_iter().enumerate() {
        e.mem.set_u32(buffer + 4 * i as u32, v);
    }
    let array: Ptr<NiTArray> = Ptr::new(CANDIDATES);
    e.set(array, NiTArray::m_pBase, buffer);
    e.set(array, NiTArray::m_usSize, 3);
    e.set(array, NiTArray::m_usESize, 3);
    e.set_global(CANDIDATES_SIZE, 3u32);
    e.register_double(LIST_CONTAINS, |_, _| ret_u32(1));
    if stage == 0 {
        return args![w.this, reference].to_vec();
    }

    e.call(0x009e_8690, &args![w.this, reference]);

    let _ = w.this.addr() + 0x58;

    let vtable = e.mem.alloc(0x200);
    e.mem.set_u32(vtable + REFERENCE_SLOT_100, FAKE + 7);
    e.mem.set_u32(other, vtable);
    args![w.this, other].to_vec()
}

fn prepare_init_load_game_resolves_door_and_actors(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    e.register_double(LOOKUP_FORM, |_, a| ret_u32(a[0] + 0x1000));

    e.register_double(RT_DYNAMIC_CAST, |_, a| {
        let ok = a[3] == TYPE_TES_OBJECT_REFR || a[0] == 0x1007;

        ret_u32(if ok { a[0] } else { 0 })
    });
    e.register_double(LIST_POP_FRONT, |e, a| {
        let next = e.mem.u32(a[0] + 4);
        let (item, after) = if next == 0 {
            (0, 0)
        } else {
            (e.mem.u32(next), e.mem.u32(next + 4))
        };
        e.mem.set_u32(a[0], item);
        e.mem.set_u32(a[0] + 4, after);
        Ret::default()
    });
    e.register_double(LIST_SET_ITEM, |e, a| {
        let v = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], v);
        Ret::default()
    });
    e.register_double(LIST_REMOVE, |e, a| {
        let next = e.mem.u32(a[0] + 4);
        let after = e.mem.u32(next + 4);
        e.mem.set_u32(a[0] + 4, after);
        Ret::default()
    });
    e.set(w.this, H::pCurrentDoor, Ptr::new(5));
    let _ = w.this.addr() + 0x58;
    let (second, _last) = avoid_list(e, w.this, 0, 9);
    e.mem.set_u32(second, 7);
    if stage == 0 {
        return args![w.this, 0u32].to_vec();
    }

    e.call(0x009e_9760, &args![w.this, 0u32]);
    let _ = 0x1005;

    e.set(w.this, H::pCurrentDoor, Ptr::NULL);
    args![w.this, 0u32].to_vec()
}

fn prepare_approximate_location_along_the_path(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    let result = e.mem.alloc(12);
    set_point(e, w.actor + A_LOCATION, [1.0, 2.0, 3.0]);
    if stage == 0 {
        return args![w.this, result, 0.5f32].to_vec();
    }

    e.call(0x009e_2900, &args![w.this, result, 0.5f32]);

    e.mem.set_u32(w.path + 8, 3);
    e.mem.set_u32(w.mover + 0x34, 0x200);
    e.set(w.this, H::fCurrentSplineT, 1.5);
    args![w.this, result, 0.5f32].to_vec()
}

fn prepare_door_opening_states(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    if stage == 0 {
        return args![w.this].to_vec();
    }

    e.call(0x009e_20c0, &args![w.this]);
    e.set(w.this, H::eDoorState, 2);
    if stage == 1 {
        return args![w.this].to_vec();
    }

    e.call(0x009e_20c0, &args![w.this]);

    let door = e.mem.alloc(0x100);
    e.mem.set_u32(door, OBJECT_VTABLE);
    e.set(w.this, H::eDoorState, 1);
    e.set(w.this, H::pCurrentDoor, Ptr::new(door));
    e.register_double(GET_OPEN_STATE, |_, _| ret_u32(2));
    if stage == 2 {
        return args![w.this].to_vec();
    }

    e.call(0x009e_20c0, &args![w.this]);
    e.register_double(GET_OPEN_STATE, |_, _| ret_u32(1));
    if stage == 3 {
        return args![w.this].to_vec();
    }

    e.call(0x009e_20c0, &args![w.this]);

    e.mem.set_u32(w.mover + 0x2c, 0x1234);
    e.mem.set_u32(OBJECT_VTABLE + DOOR_SLOT_F0, FAKE + 9);
    e.register_double(LOOKUP_FORM, move |_, _| ret_u32(door));
    e.register_double(GET_OPEN_STATE, |_, _| ret_u32(3));
    e.register_double(REFERENCE_ACTIVATE, |_, _| ret_u32(1));
    args![w.this].to_vec()
}

fn prepare_avoid_nodes_at_the_start_of_a_path(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    e.set(w.this, H::eAvoidState, 3);
    if stage == 0 {
        return args![w.actor, w.request, w.this].to_vec();
    }

    e.call(0x009e_71b0, &args![w.actor, w.request, w.this]);

    e.set(w.this, H::eAvoidState, 1);
    e.register_double(ARRAY_IS_EMPTY, |_, _| ret_u32(1));
    e.register_double(FRAME_FLOAT_C, |_, _| ret_f(0.1));
    args![w.actor, w.request, w.this].to_vec()
}

fn prepare_tether_moves_along_the_path(e: &mut Engine) -> Vec<u32> {
    let w = world(e);
    e.mem.set_u32(w.path + 8, 3);
    set_point(e, w.this.addr() + 0x34, [1.0, 0.0, 0.0]);
    e.register_double(PATH_DISTANCE_AT, |_, _| ret_f(12.0));
    e.register_double(PATH_ADVANCE, |e, a| {
        e.mem.set_f32(a[4], 1.5);
        set_point(e, a[5], [2.0, 0.0, 0.0]);
        Ret::default()
    });
    args![w.this, -5.0f32].to_vec()
}

fn prepare_rotation_mode_starts_above_the_threshold(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    if stage == 0 {
        return args![w.this, 0.01f32, false, false].to_vec();
    }

    e.call(0x009e_7610, &args![w.this, 0.01f32, false, false]);
    if stage == 1 {
        return args![w.this, 1.0f32, false, false].to_vec();
    }

    e.call(0x009e_7610, &args![w.this, 1.0f32, false, false]);

    e.register_double(FLOAT_MODULO, |_, a| ret_f((f(a, 0) % f(a, 1)) as f64));
    if stage == 2 {
        return args![w.this, -1.0f32, false, false].to_vec();
    }

    e.call(0x009e_7610, &args![w.this, -1.0f32, false, false]);
    let _ = e.get(w.this, H::fRotateGoal);

    e.set(w.this, H::bIgnoreInitialRotation, true);
    args![w.this, 1.0f32, false, false].to_vec()
}

fn prepare_previous_path_state_is_taken_over(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    let previous: Ptr<H> = e.new_object();
    e.mem.set_u32(previous.addr(), VTABLE);
    e.set(previous, H::MoveMode, 0x201);
    e.set(previous, H::eBlendRunning, 1);
    e.set(previous, H::fRunWalkTime, 0.5);
    e.set(previous, H::eAvoidState, 2);
    e.set(previous, H::fActorAvoidanceTimer, 1.5);
    e.set(previous, H::fWaitTime, 2.5);
    e.set(previous, H::bWaitingForUpdate, true);
    set_point(e, previous.addr() + 0x34, [1.0, 2.0, 3.0]);
    e.mem.set_u8(previous.addr() + H::bIgnoreLookAtPoint.off, 2);
    if stage == 0 {
        return args![w.this, previous].to_vec();
    }

    e.call(0x009e_3380, &args![w.this, previous]);

    e.set(previous, H::eAvoidState, 3);
    e.mem.set_u32(previous.addr() + 0x58, 0x99);
    e.register_double(LIST_POP_FRONT, |e, a| {
        e.mem.set_u32(a[0], 0);
        Ret::default()
    });
    args![w.this, previous].to_vec()
}

fn prepare_path_through_the_players_cell(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    e.mem.set_u32(w.path + 8, 3);
    let cell = 0x4444;
    e.register_double(PATH_IS_USABLE, |_, _| ret_u32(1));
    e.register_double(REFERENCE_PARENT_CELL, |_, _| ret_u32(0x4444));
    let far = node(e, [0.0, 0.0, 0.0]);
    e.mem.set_u32(w.path + P_NODES + 4, far);
    let near = node(e, [0.0, 0.0, 0.0]);
    e.mem.set_u32(w.path + P_NODES + 8, near);
    e.register_double(LOCATION_GET_CELL, move |_, a| {
        ret_u32(if a[0] == near + 4 { cell } else { 0 })
    });
    if stage == 0 {
        return args![w.this].to_vec();
    }

    e.call(0x009e_3110, &args![w.this]);

    e.set(w.this, H::iCurrentNodeIndex, 2);
    args![w.this].to_vec()
}

fn prepare_no_path_update_by_state(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    e.set(w.this, H::eState, STATE_ROTATED);
    if stage == 0 {
        return args![w.this, 0.1f32].to_vec();
    }

    e.call(0x009e_16e0, &args![w.this, 0.1f32]);

    e.mem.set_u32(w.mover + 0x34, 0x0201);
    if stage == 1 {
        return args![w.this, 0.1f32].to_vec();
    }

    e.call(0x009e_16e0, &args![w.this, 0.1f32]);

    e.set(w.this, H::eState, STATE_MOVING);
    e.mem.set_f32(w.actor + A_LOOKING, 0.5);
    args![w.this, 0.1f32].to_vec()
}

fn prepare_no_path_update_turns_towards_the_look_at_point(e: &mut Engine) -> Vec<u32> {
    let w = world(e);
    e.set(w.this, H::eState, STATE_MOVING);
    e.mem.set_u8(w.mover + 0x73, 1);
    set_point(e, w.mover + 4, [100.0, 0.0, 0.0]);
    e.register_double(FIRING_LOCATION, |e, a| {
        set_point(e, a[0], [0.0, 0.0, 0.0]);
        ret_u32(a[0])
    });
    e.register_double(ANGLE_TO_PROJECTED_POINT, |e, a| {
        set_point(e, a[0], [0.0, 0.0, std::f32::consts::FRAC_PI_2]);
        ret_u32(a[0])
    });
    e.mem.set_u32(w.mover + 0x34, 0x0100);
    args![w.this, 0.1f32].to_vec()
}

fn prepare_door_in_path_checks(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);

    e.register_double(ARRAY_FIND, |_, _| ret_u32(0));
    if stage == 0 {
        return args![w.this, 5u32].to_vec();
    }

    e.call(0x009e_22d0, &args![w.this, 5u32]);

    e.register_double(ARRAY_FIND, |_, _| ret_u32(u32::MAX));
    if stage == 1 {
        return args![w.this, 5u32].to_vec();
    }

    e.call(0x009e_22d0, &args![w.this, 5u32]);

    e.set(w.this, H::spPath, Ptr::NULL);
    args![w.this, 5u32].to_vec()
}

fn prepare_rotation_step_and_finish(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    e.mem.set_u32(w.mover + 0x34, 0x0100);
    e.set(w.this, H::fRotateGoal, 1.0);
    e.set(w.this, H::bRotateCCW, true);
    e.set(w.this, H::bRotateMode, true);
    if stage == 0 {
        return args![w.this, 0.1f32].to_vec();
    }

    let _ = e.call(0x009e_7d70, &args![w.this, 0.1f32]).f32();

    e.mem.set_f32(w.actor + A_HEADING, 0.95);
    if stage == 1 {
        return args![w.this, 0.1f32].to_vec();
    }

    e.call(0x009e_7d70, &args![w.this, 0.1f32]);

    e.mem.set_u8(w.actor + A_CAN_MOVE, 0);
    args![w.this, 0.1f32].to_vec()
}

fn prepare_print_current_status_names_the_states(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    let printer = e.mem.alloc(4);
    let vtable = e.mem.alloc(0x20);
    e.mem.set_u32(printer, vtable);
    e.mem.set_u32(vtable + PRINTER_SLOT_PRINT, FAKE + 20);
    e.register_double(FAKE + 20, |_, _| Ret::default());
    set_point(e, w.actor + A_LOCATION, [1.0, 2.0, 3.0]);
    e.set(w.this, H::eState, STATE_MOVING);
    e.set(w.this, H::bMovementBlocked, true);
    e.set(w.this, H::eAvoidState, 4);
    e.set(w.this, H::fAvoidanceDetectionValue, 0.5);
    if stage == 0 {
        return args![w.this, printer, 11u32, 12u32].to_vec();
    }

    e.call(0x009e_8b50, &args![w.this, printer, 11u32, 12u32]);
    let _ = calls(e, FAKE + 20);

    let _appended: Vec<u32> = calls(e, STRING_APPEND).iter().map(|a| a[2]).collect();

    e.set(w.this, H::eState, 9);
    e.set(w.this, H::eAvoidState, 1);
    e.set(w.this, H::fAvoidanceDetectionValue, 0.0);
    args![w.this, printer, 11u32, 12u32].to_vec()
}

fn prepare_blocked_check(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    e.set(w.this, H::eAvoidState, 3);
    if stage == 0 {
        return args![w.this, 0.1f32].to_vec();
    }

    e.call(0x009e_4cf0, &args![w.this, 0.1f32]);

    e.set(w.this, H::eAvoidState, 1);
    e.set(w.this, H::fLastFrameMinMoveDelta, 10.0);
    e.set(w.this, H::eState, STATE_AT_END);
    if stage == 1 {
        return args![w.this, 0.1f32].to_vec();
    }

    e.call(0x009e_4cf0, &args![w.this, 0.1f32]);

    e.set(w.this, H::eState, STATE_MOVING);
    set_point(e, w.actor + A_LOCATION, [10.0, 0.0, 0.0]);
    if stage == 2 {
        return args![w.this, 0.1f32].to_vec();
    }

    e.call(0x009e_4cf0, &args![w.this, 0.1f32]);

    e.set(w.this, H::fBlockTime, 1.6);
    e.register_double(FAKE + 7, |_, _| ret_u32(0x5555));
    e.register_double(ANIMATION_SHOULD_BE_MOVING, |_, _| ret_u32(1));
    args![w.this, 0.1f32].to_vec()
}

fn prepare_actor_in_the_way_test(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    let other = e.mem.alloc(0x200);
    e.mem.set_u32(other, ACTOR_VTABLE);
    e.mem.set_f32(other + A_RADIUS, 10.0);
    set_point(e, other + A_LOCATION, [0.0, 20.0, 0.0]);
    let position = e.mem.alloc(12);
    let direction = e.mem.alloc(12);
    set_point(e, direction, [0.0, 1.0, 0.0]);
    let value = e.mem.alloc(4);
    if stage == 0 {
        return args![w.actor, w.this, other, position, direction, 100.0f32, 0.5f32, value, true]
            .to_vec();
    }

    e.call(
        0x009e_6900,
        &args![w.actor, w.this, other, position, direction, 100.0f32, 0.5f32, value, true],
    );

    set_point(e, other + A_LOCATION, [0.0, 60.0, 0.0]);
    if stage == 1 {
        return args![w.actor, w.this, other, position, direction, 100.0f32, 0.5f32, value, false]
            .to_vec();
    }

    e.call(
        0x009e_6900,
        &args![w.actor, w.this, other, position, direction, 100.0f32, 0.5f32, value, false],
    );

    set_point(e, direction, [0.0, 0.8, 0.0]);
    if stage == 2 {
        return args![w.actor, w.this, other, position, direction, 100.0f32, 0.5f32, value, false]
            .to_vec();
    }

    e.call(
        0x009e_6900,
        &args![w.actor, w.this, other, position, direction, 100.0f32, 0.5f32, value, false],
    );
    let _ = ((0.8f32 * 0.8) * (0.8f32 * 0.8)) as f64;

    set_point(e, other + A_LOCATION, [0.0, -100.0, 0.0]);
    if stage == 3 {
        return args![w.actor, w.this, other, position, direction, 100.0f32, 0.5f32, value, false]
            .to_vec();
    }

    e.call(
        0x009e_6900,
        &args![w.actor, w.this, other, position, direction, 100.0f32, 0.5f32, value, false],
    );

    set_point(e, other + A_LOCATION, [0.0, 111.0, 0.0]);
    args![w.actor, w.this, other, position, direction, 100.0f32, 0.5f32, value, false].to_vec()
}

fn prepare_tether_advances_or_sits_at_the_path_end(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    e.mem.set_u32(w.path + 8, 2);
    let end = node(e, [9.0, 9.0, 0.0]);
    e.mem.set_u32(w.path + P_END_NODE, end);
    e.set(w.this, H::iCurrentNodeIndex, 1);
    if stage == 0 {
        return args![w.this, 0u32].to_vec();
    }

    e.call(0x009e_3d50, &args![w.this, 0u32]);

    e.set(w.this, H::iCurrentNodeIndex, 0);
    e.set(w.this, H::fTetherMinMove, 10.0);
    set_point(e, w.this.addr() + 0x34, [0.0, 0.0, 0.0]);
    e.mem.set_u32(w.path + 8, 3);
    if stage == 1 {
        return args![w.this, 0u32].to_vec();
    }

    e.call(0x009e_3d50, &args![w.this, 0u32]);

    e.set(w.this, H::fCurrentSplineT, 0.0);
    e.set(w.this, H::iCurrentNodeIndex, 0);
    e.set(w.this, H::MoveMode, 1);
    set_point(e, w.this.addr() + 0x1c, [0.0, -1.0, 0.0]);
    args![w.this, 0u32].to_vec()
}

fn prepare_update_while_player_waits_moves_to_the_end(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    e.register_double(PLUS_2C, |_, a| ret_u32(a[0] + 0x2c));
    let end = node(e, [7.0, 8.0, 9.0]);
    e.mem.set_u32(w.path + P_END_NODE, end);
    e.mem.set_u32(w.path + 8, 4);
    for (i, at) in [(2u32, [0.0f32, 0.0, 0.0]), (3, [0.0, 10.0, 0.0])] {
        let n = node(e, at);
        e.mem.set_u32(w.path + P_NODES + 4 * i, n);
    }
    e.mem.set_u16(w.mover + 0x42, 3);
    if stage == 0 {
        return args![w.this, 0u32].to_vec();
    }

    let _ = e.call(0x009e_1d50, &args![w.this, 0u32]).u32();

    e.mem.set_u16(w.mover + 0x42, 1);
    if stage == 1 {
        return args![w.this, 0u32].to_vec();
    }

    e.call(0x009e_1d50, &args![w.this, 0u32]);

    e.mem.set_u8(w.request + 0x9f, 1);
    args![w.this, 0u32].to_vec()
}

fn prepare_move_delta_turned_towards_the_tether(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    set_point(e, w.this.addr() + 0x34, [0.0, 10.0, 0.0]);
    set_point(e, w.this.addr() + 0x1c, [0.0, 1.0, 0.0]);

    e.set(w.this, H::MoveMode, 8);
    if stage == 0 {
        return args![w.this, 0u32].to_vec();
    }

    e.call(0x009e_3560, &args![w.this, 0u32]);
    let _ = point(e, w.this.addr() + 0x1c);

    e.register_double(ACTOR_BYTE_14D, |_, _| ret_u32(1));
    e.register_double(POINT_TIMES_MATRIX, |e, a| {
        set_point(e, a[0], [9.0, 9.0, 9.0]);
        ret_u32(a[0])
    });
    e.register_double(REFERENCE_POSITION, |_, a| ret_u32(a[0] + A_LOCATION));
    args![w.this, 0u32].to_vec()
}

fn prepare_heading_and_looking_sources(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    let out = e.mem.alloc(8);
    e.set(w.this, H::bMovementBlocked, true);
    e.set(w.this, H::fAlternateFacingAngle, 0.5);
    if stage == 0 {
        return args![w.this, out, out + 4].to_vec();
    }

    e.call(0x009e_4450, &args![w.this, out, out + 4]);

    e.set(w.this, H::bMovementBlocked, false);
    set_point(e, w.this.addr() + 0x34, [10.0, 0.0, 0.0]);
    if stage == 1 {
        return args![w.this, out, out + 4].to_vec();
    }

    e.call(0x009e_4450, &args![w.this, out, out + 4]);

    e.mem.set_u8(w.mover + 0x73, 1);
    set_point(e, w.mover + 4, [100.0, 0.0, 0.0]);
    e.register_double(ANGLE_TO_PROJECTED_POINT, |e, a| {
        set_point(e, a[0], [0.25, 0.0, 1.25]);
        ret_u32(a[0])
    });
    e.register_double(FIRING_LOCATION, |e, a| {
        set_point(e, a[0], [0.0, 0.0, 0.0]);
        ret_u32(a[0])
    });
    args![w.this, out, out + 4].to_vec()
}

fn prepare_actors_in_the_way_include_the_player_ahead(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    e.register_double(FRAME_FLOAT_C, |_, _| ret_f(0.1));
    let delta = e.mem.alloc(12);
    set_point(e, delta, [0.0, 1.0, 0.0]);
    let result = e.mem.alloc(0x10);
    e.mem.set_f32(w.request + 0x68, 30.0);
    let player: u32 = e.global(PLAYER);
    e.mem.set_f32(player + A_RADIUS, 60.0);
    set_point(e, player + A_LOCATION, [0.0, 20.0, 0.0]);
    if stage == 0 {
        return args![w.actor, w.request, 0u32, delta, w.this, result].to_vec();
    }

    e.call(
        0x009e_5690,
        &args![w.actor, w.request, 0u32, delta, w.this, result],
    );

    set_point(e, player + A_LOCATION, [0.0, -60.0, 0.0]);
    args![w.actor, w.request, 0u32, delta, w.this, result].to_vec()
}

fn prepare_init_finishes_paths_shorter_than_two_nodes(e: &mut Engine) -> Vec<u32> {
    let w = world(e);
    set_point(e, w.actor + A_LOCATION, [1.0, 2.0, 3.0]);
    e.mem.set_u32(w.path + 8, 1);
    args![w.this, 0.0f32, 1.0f32].to_vec()
}

fn prepare_init_sets_goal_radius_tether_and_ignored_rotation(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let w = world(e);
    e.mem.set_u32(w.path + 8, 3);
    e.mem.set_f32(w.request + 0x74, 3.0);
    e.mem.set_f32(w.request + 0x68, 40.0);
    e.register_double(CHECK_GOAL_REACHED, |_, _| ret_u32(1));
    if stage == 0 {
        return args![w.this, 0.0f32, 0.0f32].to_vec();
    }

    let _ = e.call(0x009e_0470, &args![w.this, 0.0f32, 0.0f32]).u32();

    e.mem.set_u8(w.path + 0x40, 1);
    args![w.this, 0.0f32, 0.0f32].to_vec()
}

fn prepare_heading_step_is_limited_by_the_turn_rate(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    let scale = e.mem.alloc(4);
    let end = node(e, [1000.0, 1000.0, 0.0]);
    e.mem.set_u32(w.path + P_END_NODE, end);

    set_point(e, w.this.addr() + 0x34, [10.0, 0.0, 0.0]);
    if stage == 0 {
        return args![w.this, 0.1f32, scale].to_vec();
    }

    let _ = e.call(0x009e_4800, &args![w.this, 0.1f32, scale]).f32();

    let _ = e.get(w.this, H::fLastRotationApplied);

    set_point(e, w.this.addr() + 0x34, [0.1, -10.0, 0.0]);
    if stage == 1 {
        return args![w.this, 0.1f32, scale].to_vec();
    }

    e.call(0x009e_4800, &args![w.this, 0.1f32, scale]);

    set_point(e, w.this.addr() + 0x34, [0.0, 10.0, 0.0]);
    args![w.this, 0.1f32, scale].to_vec()
}

fn prepare_tether_placed_at_the_start_distance(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    e.mem.set_f32(w.path + P_LENGTH, 100.0);
    e.register_double(PATH_PARAMETER_AT, |e, a| {
        e.mem.set_u32(a[3], 1);
        ret_f(1.25)
    });
    e.register_double(PATH_POINT_AT, |e, a| {
        set_point(e, a[2], [f(a, 1), 0.0, 0.0]);
        Ret::default()
    });
    if stage == 0 {
        return args![w.this, 5.0f32].to_vec();
    }

    e.call(0x009e_77d0, &args![w.this, 5.0f32]);

    e.mem.set_f32(w.path + P_LENGTH, 0.0);
    e.mem.set_u32(w.path + 8, 4);
    let end = node(e, [8.0, 8.0, 8.0]);
    e.mem.set_u32(w.path + P_END_NODE, end);
    e.set(w.this, H::bWaitingForUpdate, true);
    args![w.this, 5.0f32].to_vec()
}

fn prepare_wait_for_updated_path(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    let request = e.mem.alloc(0xb0);
    if stage == 0 {
        return args![w.this, request].to_vec();
    }

    e.call(0x009e_6ba0, &args![w.this, request]);

    e.mem.set_u32(w.path + 8, 3);
    e.set(w.this, H::bWaitingForUpdate, true);
    if stage == 1 {
        return args![w.this, request].to_vec();
    }

    e.call(0x009e_6ba0, &args![w.this, request]);

    e.set(w.this, H::bWaitingForUpdate, false);
    e.set(w.this, H::eState, STATE_MOVING);
    e.set(w.this, H::bMovementBlocked, true);
    set_point(e, w.actor + A_LOCATION, [3.0, 4.0, 0.0]);
    args![w.this, request].to_vec()
}

fn prepare_move_direction_bits_and_run_blend(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);

    e.register_double(ACTOR_STATE_IS_5, |_, _| ret_u32(1));
    e.set(w.this, H::MoveMode, 0x123);
    if stage == 0 {
        return args![w.this, 0.1f32].to_vec();
    }

    e.call(0x009e_2aa0, &args![w.this, 0.1f32]);

    e.register_double(ACTOR_STATE_IS_5, |_, _| ret_u32(0));
    e.mem.set_u32(w.mover + 0x34, 0x0101);
    e.set(w.this, H::eBlendRunning, 2);
    if stage == 1 {
        return args![w.this, 0.1f32].to_vec();
    }

    e.call(0x009e_2aa0, &args![w.this, 0.1f32]);

    e.mem.set_u32(w.mover + 0x34, 0x0201);
    e.register_double(ACTOR_GET_ANIM_GROUP_DURATION, |_, _| ret_f(2.0));
    args![w.this, 0.1f32].to_vec()
}

fn prepare_avoidance_check_needs_a_moving_process(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    if stage == 0 {
        return args![w.this, 0.1f32].to_vec();
    }

    e.call(0x009e_5ae0, &args![w.this, 0.1f32]);

    let process = e.mem.alloc(0x10);
    e.mem.set_u32(process, OBJECT_VTABLE);
    e.mem.set_u32(OBJECT_VTABLE + PROCESS_SLOT_278, FAKE + 7);
    e.mem.set_u32(w.actor + A_PROCESS, process);
    e.register_double(PROCESS_FLAG_4000, |_, _| ret_u32(1));
    set_point(e, w.this.addr() + 0x1c, [0.1, 0.1, 0.0]);
    if stage == 1 {
        return args![w.this, 0.1f32].to_vec();
    }

    e.call(0x009e_5ae0, &args![w.this, 0.1f32]);

    set_point(e, w.this.addr() + 0x1c, [0.0, 5.0, 0.0]);
    e.set(w.this, H::fAvoidanceDetectionValue, 0.5);
    e.register_double(ARRAY_IS_EMPTY, |_, _| ret_u32(1));
    args![w.this, 0.1f32].to_vec()
}

fn prepare_update_returns_early_by_state_and_controller(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    e.set(w.this, H::eState, STATE_DONE);
    if stage == 0 {
        return args![w.this, 0.1f32].to_vec();
    }

    e.call(0x009e_0a00, &args![w.this, 0.1f32]);

    e.set(w.this, H::eState, STATE_MOVING);
    e.mem.set_u8(w.actor + A_CAN_MOVE, 0);
    e.register_double(CHECK_GOAL_REACHED, |_, _| ret_u32(5));
    if stage == 1 {
        return args![w.this, 0.1f32].to_vec();
    }

    e.call(0x009e_0a00, &args![w.this, 0.1f32]);

    e.set(w.this, H::eState, STATE_MOVING);
    e.mem.set_u8(w.actor + A_CAN_MOVE, 1);
    args![w.this, 0.1f32].to_vec()
}

fn prepare_update_handles_falling(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    e.set(w.this, H::eState, STATE_MOVING);
    e.mem.set_u32(w.actor + A_CONTROLLER, 0x1234);
    e.register_double(CONTROLLER_STATE, |_, _| ret_u32(2));
    e.register_double(CONTROLLER_FALL_TIME, |_, _| ret_f(0.5));
    if stage == 0 {
        return args![w.this, 0.1f32].to_vec();
    }

    e.call(0x009e_0a00, &args![w.this, 0.1f32]);

    e.register_double(CONTROLLER_STATE, |_, _| ret_u32(0));
    e.set(w.this, H::fFallTime, 0.7);
    args![w.this, 0.1f32].to_vec()
}

fn prepare_update_in_rotate_mode_turns_and_clears_the_delta(e: &mut Engine) -> Vec<u32> {
    let w = world(e);
    e.set(w.this, H::eState, STATE_MOVING);
    e.mem.set_u32(w.actor + A_CONTROLLER, 0x1234);
    e.set(w.this, H::bRotateMode, true);
    e.set(w.this, H::fRotateGoal, 1.0);
    set_point(e, w.this.addr() + 0x1c, [5.0, 5.0, 5.0]);
    args![w.this, 0.1f32].to_vec()
}

#[test]
fn path_force_move_mode() {
    Diff::new(entry!(
        0x009e_3360,
        detailed_paths::force_move_mode(Ptr<H>, u32)
    ))
    .goes_by_address(PATH_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_force_move_mode_sets_the_mode(e))
    .run()
    .assert_same();
}

#[test]
fn path_is_waiting_for_avoidance() {
    Diff::new(entry!(
        0x009e_2a80,
        detailed_paths::is_waiting_for_avoidance(Ptr<H>) -> bool
    ))
    .goes_by_address(PATH_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_waiting_for_avoidance_is_avoid_state_2(e, 0),
        1 => prepare_waiting_for_avoidance_is_avoid_state_2(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_is_movement_blocked() {
    Diff::new(entry!(
        0x009e_3be0,
        detailed_paths::is_movement_blocked(Ptr<H>) -> u8
    ))
    .goes_by_address(PATH_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_movement_blocked_flag(e, 0),
        1 => prepare_movement_blocked_flag(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_clear_blocked() {
    Diff::new(entry!(0x009e_5480, detailed_paths::clear_blocked(Ptr<H>)))
        .goes_by_address(PATH_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_unblock_clears_flag_and_time(e))
        .run()
        .assert_same();
}

#[test]
fn path_get_next_tether_point() {
    Diff::new(entry!(
        0x009e_3990,
        detailed_paths::get_next_tether_point(Ptr<H>, Ptr) -> bool
    ))
    .goes_by_address(PATH_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_next_tether_point_is_the_tether_target(e))
    .run()
    .assert_same();
}

#[test]
fn path_get_distance_traveled() {
    Diff::new(entry!(
        0x009e_2830,
        detailed_paths::get_distance_traveled(Ptr<H>) -> f32
    ))
    .goes_by_address(PATH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_distance_traveled_remaining_and_percent(e, 0),
        1 => prepare_distance_traveled_remaining_and_percent(e, 6),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_detailed_actor_path_handler() {
    Diff::new(entry!(
        0x009d_ff40,
        detailed_paths::detailed_actor_path_handler(Ptr<H>, Ptr, Ptr) -> Ptr<H>
    ))
    .goes_by_address(PATH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_constructor_without_path_sets_the_defaults(e))
    .run()
    .assert_same();
}

#[test]
fn path_end_avoidance() {
    Diff::new(entry!(0x009e_68c0, detailed_paths::end_avoidance(Ptr<H>)))
        .goes_by_address(PATH_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_end_avoidance(e))
        .run()
        .assert_same();
}

#[test]
fn path_get_move_delta() {
    Diff::new(entry!(
        0x009e_32f0,
        detailed_paths::get_move_delta(Ptr<H>, Ptr) -> bool
    ))
    .goes_by_address(PATH_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_move_delta_is_handed_out_once(e, 0),
        1 => prepare_move_delta_is_handed_out_once(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_get_distance_remaining() {
    Diff::new(entry!(
        0x009e_2860,
        detailed_paths::get_distance_remaining(Ptr<H>) -> f32
    ))
    .goes_by_address(PATH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_distance_traveled_remaining_and_percent(e, 1),
        1 => prepare_distance_traveled_remaining_and_percent(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_forward_move_delta() {
    Diff::new(entry!(
        0x009e_3520,
        detailed_paths::forward_move_delta(Ptr<H>, f32)
    ))
    .goes_by_address(PATH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_move_delta_forward_speed(e, 0),
        1 => prepare_move_delta_forward_speed(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_construct_with_path() {
    Diff::new(entry!(
        0x009e_0190,
        detailed_paths::construct_with_path(Ptr<H>, Ptr, Ptr, Ptr, Ptr) -> Ptr<H>
    ))
    .goes_by_address(PATH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_constructor_with_path_is_done_only_without_path_and_request(e, 0),
        1 => prepare_constructor_with_path_is_done_only_without_path_and_request(e, 1),
        2 => prepare_constructor_with_path_is_done_only_without_path_and_request(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_destroy_body() {
    Diff::new(entry!(0x009e_03e0, detailed_paths::destroy_body(Ptr<H>)))
        .goes_by_address(PATH_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_destructor_body_releases_path_request_and_list(e))
        .run()
        .assert_same();
}

#[test]
fn path_get_percent_traveled() {
    Diff::new(entry!(
        0x009e_28a0,
        detailed_paths::get_percent_traveled(Ptr<H>) -> f32
    ))
    .goes_by_address(PATH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_distance_traveled_remaining_and_percent(e, 2),
        1 => prepare_distance_traveled_remaining_and_percent(e, 4),
        2 => prepare_distance_traveled_remaining_and_percent(e, 5),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_get_node_location() {
    Diff::new(entry!(
        0x009e_3b60,
        detailed_paths::get_node_location(Ptr<H>, u32, Ptr) -> bool
    ))
    .goes_by_address(PATH_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_node_location_by_index(e, 0),
        1 => prepare_node_location_by_index(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_read_tether_distances() {
    Diff::new(entry!(
        0x009e_27e0,
        detailed_paths::read_tether_distances(Ptr<H>) -> bool
    ))
    .goes_by_address(PATH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_tether_distances_from_the_request(e))
    .run()
    .assert_same();
}

#[test]
fn path_clear_movement() {
    Diff::new(entry!(0x009e_39c0, detailed_paths::clear_movement(Ptr<H>)))
        .goes_by_address(PATH_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_clear_movement_resets_the_handler(e))
        .run()
        .assert_same();
}

#[test]
fn path_save_game() {
    Diff::new(entry!(0x009e_8f80, detailed_paths::save_game(Ptr<H>, Ptr)))
        .goes_by_address(PATH_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_save_game_writes_fields_door_and_avoid_list(e))
        .run()
        .assert_same();
}

#[test]
fn path_update_looking() {
    Diff::new(entry!(
        0x009e_4c60,
        detailed_paths::update_looking(Ptr<H>, f32, f32)
    ))
    .goes_by_address(PATH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_looking_moves_at_75_degrees_per_second(e, 0),
        1 => prepare_looking_moves_at_75_degrees_per_second(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_check_for_end_rotate() {
    Diff::new(entry!(
        0x009e_7550,
        detailed_paths::check_for_end_rotate(Ptr<H>) -> u8
    ))
    .goes_by_address(PATH_CALLS)
    .translation_calls_plainly(&[0x009e_7610])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_end_rotate_at_the_last_node(e, 0),
        1 => prepare_end_rotate_at_the_last_node(e, 1),
        2 => prepare_end_rotate_at_the_last_node(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_get_next_node_location() {
    Diff::new(entry!(
        0x009e_3a70,
        detailed_paths::get_next_node_location(Ptr<H>, Ptr) -> Ptr
    ))
    .goes_by_address(PATH_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_next_node_location(e, 0),
        1 => prepare_next_node_location(e, 1),
        2 => prepare_next_node_location(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_init_rotation_only() {
    Diff::new(entry!(
        0x009e_0930,
        detailed_paths::init_rotation_only(Ptr<H>, f32, bool) -> bool
    ))
    .goes_by_address(PATH_CALLS)
    .translation_calls_plainly(&[0x009e_7610])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_init_rotation_only_starts_a_turn(e, 0),
        1 => prepare_init_rotation_only_starts_a_turn(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_load_game() {
    Diff::new(entry!(0x009e_9390, detailed_paths::load_game(Ptr<H>, Ptr)))
        .goes_by_address(PATH_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_load_version_3(e),
            1 => prepare_load_version_4(e),
            2 => prepare_load_version_12(e),
            3 => prepare_load_version_18(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn path_handle_deleted_reference() {
    Diff::new(entry!(
        0x009e_8690,
        detailed_paths::handle_deleted_reference(Ptr<H>, Ptr)
    ))
    .goes_by_address(PATH_CALLS)
    .translation_calls_plainly(&[0x009e_68c0])
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_deleted_reference_leaves_door_candidates_and_avoid_list(e, 0),
        1 => prepare_deleted_reference_leaves_door_candidates_and_avoid_list(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_init_load_game() {
    Diff::new(entry!(
        0x009e_9760,
        detailed_paths::init_load_game(Ptr<H>, u32)
    ))
    .goes_by_address(PATH_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_init_load_game_resolves_door_and_actors(e, 0),
        1 => prepare_init_load_game_resolves_door_and_actors(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_compute_approximate_location() {
    Diff::new(entry!(
        0x009e_2900,
        detailed_paths::compute_approximate_location(Ptr<H>, Ptr, f32) -> Ptr
    ))
    .goes_by_address(PATH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_approximate_location_along_the_path(e, 0),
        1 => prepare_approximate_location_along_the_path(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_handle_door_opening() {
    Diff::new(entry!(
        0x009e_20c0,
        detailed_paths::handle_door_opening(Ptr<H>) -> u32
    ))
    .goes_by_address(PATH_CALLS)
    .translation_calls_plainly(&[0x009e_22d0, 0x009e_2660])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_door_opening_states(e, 0),
        1 => prepare_door_opening_states(e, 1),
        2 => prepare_door_opening_states(e, 2),
        3 => prepare_door_opening_states(e, 3),
        4 => prepare_door_opening_states(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_avoid_initial_nodes() {
    Diff::new(entry!(
        0x009e_71b0,
        detailed_paths::avoid_initial_nodes(Ptr, Ptr, Ptr<H>)
    ))
    .goes_by_address(PATH_CALLS)
    .translation_calls_plainly(&[
        0x009e_1640,
        0x009e_54a0,
        0x009e_55e0,
        0x009e_5690,
        0x009e_6870,
        0x009e_6900,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_avoid_nodes_at_the_start_of_a_path(e, 0),
        1 => prepare_avoid_nodes_at_the_start_of_a_path(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_update_tether_position() {
    Diff::new(entry!(
        0x009e_3c00,
        detailed_paths::update_tether_position(Ptr<H>, f32)
    ))
    .goes_by_address(PATH_CALLS)
    .translation_calls_plainly(&[0x009e_5480])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_tether_moves_along_the_path(e))
    .run()
    .assert_same();
}

#[test]
fn path_init_rotation_mode() {
    Diff::new(entry!(
        0x009e_7610,
        detailed_paths::init_rotation_mode(Ptr<H>, f32, bool, bool) -> bool
    ))
    .goes_by_address(PATH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_rotation_mode_starts_above_the_threshold(e, 0),
        1 => prepare_rotation_mode_starts_above_the_threshold(e, 1),
        2 => prepare_rotation_mode_starts_above_the_threshold(e, 2),
        3 => prepare_rotation_mode_starts_above_the_threshold(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_handle_previous_path_transition() {
    Diff::new(entry!(
        0x009e_3380,
        detailed_paths::handle_previous_path_transition(Ptr<H>, Ptr<H>)
    ))
    .goes_by_address(PATH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_previous_path_state_is_taken_over(e, 0),
        1 => prepare_previous_path_state_is_taken_over(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_compute_path_passes_through_players_area() {
    Diff::new(entry!(
        0x009e_3110,
        detailed_paths::compute_path_passes_through_players_area(Ptr<H>) -> bool
    ))
    .goes_by_address(PATH_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_path_through_the_players_cell(e, 0),
        1 => prepare_path_through_the_players_cell(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_no_path_update() {
    Diff::new(entry!(
        0x009e_16e0,
        detailed_paths::no_path_update(Ptr<H>, f32) -> u32
    ))
    .goes_by_address(PATH_CALLS)
    .translation_calls_plainly(&[0x009e_4c60, 0x009e_7d70])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_no_path_update_by_state(e, 0),
        1 => prepare_no_path_update_by_state(e, 1),
        2 => prepare_no_path_update_by_state(e, 2),
        3 => prepare_no_path_update_turns_towards_the_look_at_point(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_is_door_in_path() {
    Diff::new(entry!(
        0x009e_22d0,
        detailed_paths::is_door_in_path(Ptr<H>, u32) -> bool
    ))
    .goes_by_address(PATH_CALLS)
    .translation_calls_plainly(&[0x009e_2660])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_door_in_path_checks(e, 0),
        1 => prepare_door_in_path_checks(e, 1),
        2 => prepare_door_in_path_checks(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_update_rotation() {
    Diff::new(entry!(
        0x009e_7d70,
        detailed_paths::update_rotation(Ptr<H>, f32) -> f32
    ))
    .goes_by_address(PATH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_rotation_step_and_finish(e, 0),
        1 => prepare_rotation_step_and_finish(e, 1),
        2 => prepare_rotation_step_and_finish(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_print_current_status() {
    Diff::new(entry!(
        0x009e_8b50,
        detailed_paths::print_current_status(Ptr<H>, Ptr, u32, u32)
    ))
    .goes_by_address(PATH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_print_current_status_names_the_states(e, 0),
        1 => prepare_print_current_status_names_the_states(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_check_blocked() {
    Diff::new(entry!(
        0x009e_4cf0,
        detailed_paths::check_blocked(Ptr<H>, f32) -> bool
    ))
    .goes_by_address(PATH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_blocked_check(e, 0),
        1 => prepare_blocked_check(e, 1),
        2 => prepare_blocked_check(e, 2),
        3 => prepare_blocked_check(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_actor_in_the_way() {
    Diff::new(entry!(
        0x009e_6900,
        detailed_paths::actor_in_the_way(Ptr, Ptr<H>, Ptr, Ptr, Ptr, f32, f32, Ptr, bool) -> bool
    ))
    .goes_by_address(PATH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_actor_in_the_way_test(e, 0),
        1 => prepare_actor_in_the_way_test(e, 1),
        2 => prepare_actor_in_the_way_test(e, 2),
        3 => prepare_actor_in_the_way_test(e, 3),
        4 => prepare_actor_in_the_way_test(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_advance_tether() {
    Diff::new(entry!(
        0x009e_3d50,
        detailed_paths::advance_tether(Ptr<H>, u32)
    ))
    .goes_by_address(PATH_CALLS)
    .translation_calls_plainly(&[0x009e_1640])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_tether_advances_or_sits_at_the_path_end(e, 0),
        1 => prepare_tether_advances_or_sits_at_the_path_end(e, 1),
        2 => prepare_tether_advances_or_sits_at_the_path_end(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_update_while_player_waits() {
    Diff::new(entry!(
        0x009e_1d50,
        detailed_paths::update_while_player_waits(Ptr<H>, u32) -> u32
    ))
    .goes_by_address(PATH_CALLS)
    .translation_calls_plainly(&[0x009e_5480, 0x009e_68c0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_update_while_player_waits_moves_to_the_end(e, 0),
        1 => prepare_update_while_player_waits_moves_to_the_end(e, 1),
        2 => prepare_update_while_player_waits_moves_to_the_end(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_move_toward_tether() {
    Diff::new(entry!(
        0x009e_3560,
        detailed_paths::move_toward_tether(Ptr<H>, u32)
    ))
    .goes_by_address(PATH_CALLS)
    .translation_calls_plainly(&[0x009e_1640])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_move_delta_turned_towards_the_tether(e, 0),
        1 => prepare_move_delta_turned_towards_the_tether(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_compute_heading_and_looking() {
    Diff::new(entry!(
        0x009e_4450,
        detailed_paths::compute_heading_and_looking(Ptr<H>, Ptr, Ptr)
    ))
    .goes_by_address(PATH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_heading_and_looking_sources(e, 0),
        1 => prepare_heading_and_looking_sources(e, 1),
        2 => prepare_heading_and_looking_sources(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_find_blocking_actors() {
    Diff::new(entry!(
        0x009e_5690,
        detailed_paths::find_blocking_actors(Ptr, Ptr, u32, Ptr, Ptr<H>, Ptr)
    ))
    .goes_by_address(PATH_CALLS)
    .translation_calls_plainly(&[0x009e_1640, 0x009e_54a0, 0x009e_55e0, 0x009e_6900])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_actors_in_the_way_include_the_player_ahead(e, 0),
        1 => prepare_actors_in_the_way_include_the_player_ahead(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_init() {
    Diff::new(entry!(
        0x009e_0470,
        detailed_paths::init(Ptr<H>, f32, f32) -> u32
    ))
    .goes_by_address(PATH_CALLS)
    .translation_calls_plainly(&[
        0x009e_27e0,
        0x009e_3c00,
        0x009e_5480,
        0x009e_7610,
        0x009e_77d0,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_init_finishes_paths_shorter_than_two_nodes(e),
        1 => prepare_init_sets_goal_radius_tether_and_ignored_rotation(e, 0),
        2 => prepare_init_sets_goal_radius_tether_and_ignored_rotation(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_turn_toward_heading() {
    Diff::new(entry!(
        0x009e_4800,
        detailed_paths::turn_toward_heading(Ptr<H>, f32, Ptr) -> f32
    ))
    .goes_by_address(PATH_CALLS)
    .translation_calls_plainly(&[0x009e_4450, 0x009e_4c60])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_heading_step_is_limited_by_the_turn_rate(e, 0),
        1 => prepare_heading_step_is_limited_by_the_turn_rate(e, 1),
        2 => prepare_heading_step_is_limited_by_the_turn_rate(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_set_initial_tether() {
    Diff::new(entry!(
        0x009e_77d0,
        detailed_paths::set_initial_tether(Ptr<H>, f32)
    ))
    .goes_by_address(PATH_CALLS)
    .translation_calls_plainly(&[0x009e_3c00, 0x009e_5480])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_tether_placed_at_the_start_distance(e, 0),
        1 => prepare_tether_placed_at_the_start_distance(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_set_wait_for_updated_path() {
    Diff::new(entry!(
        0x009e_6ba0,
        detailed_paths::set_wait_for_updated_path(Ptr<H>, Ptr)
    ))
    .goes_by_address(PATH_CALLS)
    .translation_calls_plainly(&[0x009e_3c00, 0x009e_5480])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_wait_for_updated_path(e, 0),
        1 => prepare_wait_for_updated_path(e, 1),
        2 => prepare_wait_for_updated_path(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_blend_run_direction() {
    Diff::new(entry!(
        0x009e_2aa0,
        detailed_paths::blend_run_direction(Ptr<H>, f32) -> bool
    ))
    .goes_by_address(PATH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_move_direction_bits_and_run_blend(e, 0),
        1 => prepare_move_direction_bits_and_run_blend(e, 1),
        2 => prepare_move_direction_bits_and_run_blend(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_needs_avoidance() {
    Diff::new(entry!(
        0x009e_5ae0,
        detailed_paths::needs_avoidance(Ptr<H>, f32) -> u32
    ))
    .goes_by_address(PATH_CALLS)
    .translation_calls_plainly(&[
        0x009e_1640,
        0x009e_54a0,
        0x009e_55e0,
        0x009e_5690,
        0x009e_6870,
        0x009e_6900,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_avoidance_check_needs_a_moving_process(e, 0),
        1 => prepare_avoidance_check_needs_a_moving_process(e, 1),
        2 => prepare_avoidance_check_needs_a_moving_process(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn path_update() {
    Diff::new(entry!(
        0x009e_0a00,
        detailed_paths::update(Ptr<H>, f32) -> u32
    ))
    .goes_by_address(PATH_CALLS)
    .translation_calls_plainly(&[
        0x009e_1640,
        0x009e_20c0,
        0x009e_22d0,
        0x009e_2660,
        0x009e_2aa0,
        0x009e_3520,
        0x009e_3560,
        0x009e_3d50,
        0x009e_4450,
        0x009e_4800,
        0x009e_4c60,
        0x009e_4cf0,
        0x009e_54a0,
        0x009e_55e0,
        0x009e_5690,
        0x009e_5ae0,
        0x009e_6870,
        0x009e_6900,
        0x009e_7550,
        0x009e_7610,
        0x009e_7d70,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_update_returns_early_by_state_and_controller(e, 0),
        1 => prepare_update_returns_early_by_state_and_controller(e, 1),
        2 => prepare_update_returns_early_by_state_and_controller(e, 2),
        3 => prepare_update_handles_falling(e, 0),
        4 => prepare_update_handles_falling(e, 1),
        5 => prepare_update_in_rotate_mode_turns_and_clears_the_delta(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}
