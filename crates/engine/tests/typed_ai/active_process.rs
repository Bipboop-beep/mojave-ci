use active_process::HighProcess;
use engine_core::abi::AbiFn;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::{args, entry, Engine, Ptr, Ret};
use engine_typed::ai::active_process;
use std::cell::Cell;
use std::rc::Rc;
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const ACCOMPANY_EXTRA_DISTANCE: u32 = 0x0107_7e08;
const ACCOMPANY_PACKAGE: u32 = 0x5000;
const ACCOMPANY_RUN_FACTOR: u32 = 0x0102_1928;
const ACCOMPANY_TARGET_PACKAGE: u32 = 0x5100;
const ACCOMPANY_TARGET_POSITION: u32 = 0x7a30_0000;
const ACQUIRE_ACTION_FLAG: u32 = 0x14;
const ACQUIRE_ADDED: u32 = 0x7a50_0000;
const ACQUIRE_COUNT: u32 = 0xc;
const ACQUIRE_OBJECT_DELETE: u32 = 0x007b_3fa0;
const ACTIVATE_GOAL_RADIUS: u32 = 0x0101_712c;
const ACTIVATE_MARKER_RADIUS: u32 = 0x0101_7868;
const ACTIVATE_PACKAGE_FAR_DISTANCE: u32 = 0x0108_8210;
const ACTIVATE_PLAYER_FAR_DISTANCE: u32 = 0x0108_8218;
const ACTOR_AFTER_PACKAGE_CHANGE: u32 = 0x008a_8f60;
const ACTOR_BASE_DATA_GLOBAL: u32 = 0x011d_e45c;
const ACTOR_BASE_FACTION_RANK: u32 = 0x0047_d680;
const ACTOR_BASE_FLAG_ALWAYS_FALSE: u32 = 0x0047_c850;
const ACTOR_BASE_FORM: u32 = 0x0041_81e0;
const ACTOR_BASE_FORM_BYTE: u32 = 0x0087_f990;
const ACTOR_BUILD_REQUEST: u32 = 0x008b_3880;
const ACTOR_BYTE_AT_680_TEST: u32 = 0x005a_03f0;
const ACTOR_CLEAR_IN_COMBAT: u32 = 0x008a_08e0;
const ACTOR_CLEAR_LOOK_AT_TARGET: u32 = 0x008b_3d30;
const ACTOR_CLEAR_MOVE_MODE: u32 = 0x008b_3a80;
const ACTOR_CLEAR_RUN_BITS: u32 = 0x0088_4f80;
const ACTOR_COVER_FLAG: u32 = 0x008e_ea60;
const ACTOR_CREATURE_LIKE: u32 = 0x0049_3bb0;
const ACTOR_CURRENT_PACKAGE: u32 = 0x0093_44a0;
const ACTOR_DETECTION_LEVEL: u32 = 0x008a_0d10;
const ACTOR_DISTANCE_TO_POINT: u32 = 0x0057_2380;
const ACTOR_DO_DEATH_STUFF: u32 = 0x008b_01c0;
const ACTOR_DRAW_WEAPON: u32 = 0x008a_6840;
const ACTOR_END_INTERRUPT_PACKAGE: u32 = 0x0088_1680;
const ACTOR_END_MOVEMENT: u32 = 0x0087_faa0;
const ACTOR_EQUIP_OBJECT: u32 = 0x0088_c830;
const ACTOR_FLEE_ARRIVAL_CHECK: u32 = 0x008b_3b90;
const ACTOR_FORCE_MOVE_MODE: u32 = 0x008b_3a20;
const ACTOR_GET_BEST_FOOD_ITEM: u32 = 0x0089_1d30;
const ACTOR_GET_CLASS: u32 = 0x0088_4350;
const ACTOR_GET_CURRENT_PACKAGE_TARGET: u32 = 0x0088_1650;
const ACTOR_GET_CURRENT_PATHFINDING_GOAL: u32 = 0x008b_3840;
const ACTOR_GET_FACE_ANIMATION_DATA: u32 = 0x008a_dcb0;
const ACTOR_GET_FATIGUE_PERCENTAGE: u32 = 0x0089_3530;
const ACTOR_GET_HEIGHT: u32 = 0x0088_53a0;
const ACTOR_GET_OUT_OF_FURNITURE_QUICK: u32 = 0x0088_d640;
const ACTOR_GET_PACKAGE_SET_AS_CURRENT: u32 = 0x0088_1510;
const ACTOR_GET_SHOULD_ATTACK: u32 = 0x008b_06d0;
const ACTOR_GET_SNEAK_HEIGHT: u32 = 0x0088_54d0;
const ACTOR_GOLD_AMOUNT: u32 = 0x0089_1d70;
const ACTOR_HAS_OBJECTS: u32 = 0x0089_1db0;
const ACTOR_IS_ALARMED: u32 = 0x008a_61b0;
const ACTOR_IS_CONTINUING_PACKAGE_FOR_PC: u32 = 0x008a_69d0;
const ACTOR_IS_FLEEING: u32 = 0x008a_6650;
const ACTOR_IS_PATHING: u32 = 0x008b_3bd0;
const ACTOR_IS_PATHING_COMPLETE: u32 = 0x008b_3bb0;
const ACTOR_IS_PLAYING_LOWER_BODY_SPECIAL_IDLE: u32 = 0x008b_a530;
const ACTOR_IS_ROTATING: u32 = 0x008b_3c30;
const ACTOR_IS_RUNNING_RUN_ONCE: u32 = 0x0088_1570;
const ACTOR_IS_SUBMERGED: u32 = 0x0088_5520;
const ACTOR_IS_TRYING_TO_ENTER_FURNITURE: u32 = 0x008c_13d0;
const ACTOR_LINE_OF_SIGHT: u32 = 0x0088_b880;
const ACTOR_MOVER_IS_PATHING_COMPLETE: u32 = 0x009d_cd40;
const ACTOR_MOVE_MODE: u32 = 0x0088_46e0;
const ACTOR_MOVE_MODE_BITS_30: u32 = 0x008a_3b30;
const ACTOR_MOVE_MODE_HAS_SPEED: u32 = 0x0049_38e0;
const ACTOR_MOVE_TO_NAV_MESH: u32 = 0x0088_1860;
const ACTOR_PACKAGE_ITEM: u32 = 0x008a_2d40;
const ACTOR_PATHING_MESSAGE_CONSTRUCTOR: u32 = 0x006e_9bd0;
const ACTOR_PATHING_MESSAGE_DESTRUCTOR: u32 = 0x0080_0190;
const ACTOR_PICK_ANIMATIONS: u32 = 0x0089_5110;
const ACTOR_PROCESS: u32 = 0x008d_8520;
const ACTOR_PROCESS_WORD: u32 = 0x68;
const ACTOR_PUT_IN_CONTAINER: u32 = 0x0089_2e90;
const ACTOR_QUEUE_UNEQUIP_OBJECT: u32 = 0x0088_c790;
const ACTOR_REQUEST_ROTATE: u32 = 0x008b_b5c0;
const ACTOR_REQUEST_TURN_TO: u32 = 0x008b_b520;
const ACTOR_SET_ALERT: u32 = 0x008a_5e40;
const ACTOR_SET_BYTE_AT_125: u32 = 0x005c_e9d0;
const ACTOR_SET_LOOK_AT_TARGET: u32 = 0x008b_3cd0;
const ACTOR_SET_MOVE_MODE: u32 = 0x008b_39f0;
const ACTOR_SET_PATHFINDING_GOAL: u32 = 0x008b_3690;
const ACTOR_SET_PATHFINDING_GOAL_REFERENCE: u32 = 0x008b_36f0;
const ACTOR_SET_PATHFINDING_GOAL_REQUEST: u32 = 0x008b_3630;
const ACTOR_SET_PATHFINDING_GOAL_WITH_HEADING: u32 = 0x008b_3750;
const ACTOR_SHOULD_SKIP_FALL_OUT_BEHAVIOR: u32 = 0x008a_78f0;
const ACTOR_SLOT_0X16C: u32 = 0x16c;
const ACTOR_SLOT_0X17C: u32 = 0x17c;
const ACTOR_SLOT_0X218: u32 = 0x218;
const ACTOR_SLOT_0X21C: u32 = 0x21c;
const ACTOR_SLOT_0X22C: u32 = 0x22c;
const ACTOR_SLOT_0X288: u32 = 0x288;
const ACTOR_SLOT_0X28C: u32 = 0x28c;
const ACTOR_SLOT_0X2BC: u32 = 0x2bc;
const ACTOR_SLOT_0X2E8: u32 = 0x2e8;
const ACTOR_SLOT_0X304: u32 = 0x304;
const ACTOR_SLOT_0X358: u32 = 0x358;
const ACTOR_SLOT_0X3BC: u32 = 0x3bc;
const ACTOR_SLOT_0X3D0: u32 = 0x3d0;
const ACTOR_SLOT_0X400: u32 = 0x400;
const ACTOR_SLOT_0X418: u32 = 0x418;
const ACTOR_SLOT_0X428: u32 = 0x428;
const ACTOR_SLOT_0X448: u32 = 0x448;
const ACTOR_SLOT_ADD_PACKAGE: u32 = 0x2f4;
const ACTOR_SLOT_ANIMATION: u32 = 0x1e4;
const ACTOR_SLOT_CAN_SEE_POSITION: u32 = 0x2cc;
const ACTOR_SLOT_COMBAT_CONTROLLER_ATTACK: u32 = 0x424;
const ACTOR_SLOT_GET_LAST_SPEAKING_EMOTION: u32 = 0x2e8;
const ACTOR_SLOT_IS_ACTOR: u32 = 0x100;
const ACTOR_SLOT_IS_MOBILE_OBJECT: u32 = 0xfc;
const ACTOR_SLOT_NODE: u32 = 0x1d0;
const ACTOR_SLOT_NODE_FOR_FOLLOW: u32 = 0x1d0;
const ACTOR_SLOT_PAUSED_A: u32 = 0x230;
const ACTOR_SLOT_POSITION: u32 = 0x1f4;
const ACTOR_SLOT_SET_PACKAGE: u32 = 0x27c;
const ACTOR_SLOT_STATE: u32 = 0x214;
const ACTOR_START_GREETING_PLAYER: u32 = 0x008b_c3d0;
const ACTOR_STOP_MOVING: u32 = 0x008b_3ab0;
const ACTOR_TABLE: u32 = 0x7200_0000;
const ACTOR_UNIQUE_STATE_IS_3: u32 = 0x0043_7bd0;
const ACTOR_VT: u32 = 0x7100_0000;
const ACTOR_WEAPON_IS_MINE: u32 = 0x0057_9670;
const AI_FORM_SELL_BUYS_ITEM: u32 = 0x0047_f600;
const AMBUSH_LARGE_RADIUS: u32 = 0x0106_b178;
const ANGLE_DIFFERENCE: u32 = 0x004b_15e0;
const ANIMATION_HAS_QUEUED_ITEMS: u32 = 0x0049_3830;
const ANIMATION_SPECIAL_IDLE_DONE_PLAYING: u32 = 0x0049_85f0;
const ANIMATION_SPECIAL_IDLE_FREE: u32 = 0x0049_8910;
const ANIMATION_SPECIAL_IDLE_PLAYING: u32 = 0x0049_85b0;
const ANIMATION_SPECIAL_IDLE_WORKING: u32 = 0x0049_8f80;
const ARRAY_ALLOCATE: u32 = 0x00aa_13e0;
const AVOID_RADIATION_SETTING: u32 = 0x011c_e570;
const BACK_UP_PACKAGE_POSITION: u32 = 0x009e_d350;
const BACK_UP_VIEW_DISTANCE: u32 = 0x0102_f0f8;
const BASE_DESTRUCTOR: u32 = 0x0091_4610;
const BONE_LOD_CONTROLLER: u32 = 0x2e4;
const BONE_LOD_MAXIMUM: u32 = 0x009e_32d0;
const BOX_SHAPE_COUNT: u32 = 0x0126_825c;
const BYTE_AT_2C: u32 = 0x0089_05f0;
const CALENDAR_GET_DAY: u32 = 0x0086_7d60;
const CALENDAR_GET_HOUR: u32 = 0x0086_7da0;
const CANDIDATE_FLAG_493BB0: u32 = 0x0049_3bb0;
const CANDIDATE_FLAG_579670: u32 = 0x0057_9670;
const CELL_ACTOR_CHECK: u32 = 0x0054_6ca0;
const CELL_ENUMERATE_AROUND: u32 = 0x0054_d4b0;
const CELL_FLAG_TEST: u32 = 0x0042_5fd0;
const CELL_PHYSICS_WORLD: u32 = 0x0045_43c0;
const CHECK_TO_TALK_FIRST_SETTING: u32 = 0x011c_d328;
const CHECK_TO_TALK_SECOND_SETTING: u32 = 0x011c_d038;
const CLASS_IS_GUARD: u32 = 0x005f_6e60;
const CLOSE_POINT_REQUEST_CONSTRUCTOR: u32 = 0x006e_3f30;
const CLOSE_POINT_REQUEST_DESTRUCTOR: u32 = 0x006d_ad70;
const CLOSE_POINT_SET_LIMIT: u32 = 0x0050_7610;
const CLOSE_POINT_SET_LOCATION: u32 = 0x006d_3ac0;
const CLOSE_POINT_SET_RADIUS: u32 = 0x006e_5ee0;
const CLOSE_POINT_SUBMIT: u32 = 0x006d_33c0;
const COMBAT_MANAGER_POINTER: u32 = 0x011f_1958;
const COMPARE_EXCHANGE_LOCK: u32 = 0x0043_b460;
const CONSOLE_PRINT: u32 = 0x0070_3c00;
const CONVERSATION_CONSTRUCTOR: u32 = 0x0083_b850;
const COVER_ARRAY_CLEAR: u32 = 0x006d_ae90;
const COVER_ARRAY_CONSTRUCTOR: u32 = 0x006d_ae60;
const COVER_ARRAY_ELEMENT: u32 = 0x0090_52c0;
const COVER_FIND: u32 = 0x006d_62e0;
const COVER_LOCATION_CELL: u32 = 0x006d_d4f0;
const COVER_LOCATION_WORLD: u32 = 0x0044_1110;
const COVER_REQUEST_CONSTRUCTOR: u32 = 0x006e_4080;
const COVER_REQUEST_FLOAT: u32 = 0x0102_36e0;
const COVER_SET_FLAG: u32 = 0x008e_eaa0;
const COVER_SET_FLOAT_A: u32 = 0x006e_4340;
const COVER_SET_FLOAT_B: u32 = 0x006e_4320;
const COVER_SET_HEIGHT: u32 = 0x0051_b840;
const COVER_SET_INTEGER: u32 = 0x0040_30d0;
const COVER_SET_SNEAK_HEIGHT: u32 = 0x0050_76c0;
const CREATURE_INIT_DEFAULT_WORN: u32 = 0x005f_9e00;
const CRIME_WORD_AT_24: u32 = 0x0059_bb30;
const DATA_HANDLER_GLOBAL: u32 = 0x011c_3f2c;
const DEATH_TIMER_MAX: u32 = 0x0102_31b0;
const DEBUG_CHECK: u32 = 0x0040_fbe0;
const DEFAULT_TALK_DISTANCE: u32 = 0x0102_226c;
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
const DELAY_FROM_FATIGUE: u32 = 0x0064_34f0;
const DELETE_ATTACHED_ARROWS: u32 = 0x008c_ddd0;
const DETECTION_COUNTER: u32 = 0x3d8;
const DETECTION_DISTANCE_LIMIT: u32 = 0x0108_4d28;
const DETECTION_ENABLED: u32 = 0x011f_1221;
const DIALOGUE_ACTOR_STARTED_CONVERSATION: u32 = 0x009e_e040;
const DIALOGUE_CONVERSATION: u32 = 0x005e_3fc0;
const DIALOGUE_DEFAULT_DISTANCE: u32 = 0x0101_7e70;
const DIALOGUE_DEFAULT_TARGET_DISTANCE: u32 = 0x0103_11a8;
const DIALOGUE_PACKAGE_BYTE_BE: u32 = 0x0087_eed0;
const DIALOGUE_PACKAGE_CONTINUES_MOVING: u32 = 0x008e_95c0;
const DIALOGUE_PACKAGE_SPEAK: u32 = 0x009e_e0a0;
const DIALOGUE_SET_CONVERSATION: u32 = 0x0099_4ef0;
const DIALOGUE_SLOT_REACHED_TARGET: u32 = 0x144;
const DIALOGUE_SQUARED_DISTANCE: u32 = 0x0102_f078;
const DIALOGUE_TARGET_OF_CONVERSATION: u32 = 0x008d_80e0;
const DISTANCE_FACTOR: u32 = 0x0103_5710;
const DISTANCE_FROM_REFERENCE: u32 = 0x0057_23b0;
const DOOR_TIMER: u32 = 0x438;
const DOOR_TIMER_RANDOM_HIGH: u32 = 0x0101_8204;
const DOOR_TIMER_RANDOM_LOW: u32 = 0x0103_0ff0;
const ENUM_RADIUS: u32 = 0x0103_0020;
const ENUM_REFERENCES_CLOSE_TO_POINT: u32 = 0x0046_f280;
const ESCORT_FLAG_FACTOR: u32 = 0x0108_8140;
const ESCORT_ITEM_SCRATCH: u32 = 0x7f20_0000;
const ESCORT_OTHER_QUEUE_TABLE: u32 = 0x7c00_0000;
const ESCORT_QUEUE_TABLE: u32 = 0x7b00_0000;
const ESCORT_SETTING_BASE_RADIUS: u32 = 0x011c_dbac;
const ESCORT_SETTING_PATHING_EXTRA: u32 = 0x011c_d1c8;
const ESCORT_SETTING_RADIUS_SCALE: u32 = 0x011c_d82c;
const ESCORT_SOLUTION_MINE: u32 = 0x8100;
const ESCORT_SOLUTION_THEIRS: u32 = 0x8200;
const EXTRA_ADD_FLOAT_AT_80: u32 = 0x008d_b4c0;
const EXTRA_ADD_INTEGER_AT_84: u32 = 0x009f_94d0;
const EXTRA_DATA_LIST_OF: u32 = 0x005d_43c0;
const EXTRA_DATA_REFERENCE_POINTER: u32 = 0x0041_c8d0;
const EXTRA_GET_CONTAINER_CHANGES: u32 = 0x0041_8520;
const EXTRA_GET_MERCHANT_CONTAINER: u32 = 0x0042_1400;
const EXTRA_GET_PACKAGE: u32 = 0x0041_cb10;
const EXTRA_GET_PLAYER_CRIME_LIST: u32 = 0x0041_cf00;
const EXTRA_GET_TYPE_1A: u32 = 0x0041_cd70;
const EXTRA_SET_PACKAGE_ACTION_COMPLETE: u32 = 0x0041_cbd0;
const FADER_GET_ALPHA: u32 = 0x0070_14e0;
const FADER_MANAGER: u32 = 0x011d_8804;
const FIND_SPECIAL_IDLE_TO_PLAY: u32 = 0x008f_f0b0;
const FLEE_IDLE_CHATTER_TIMER: u32 = 0x298;
const FLEE_LOCATION: u32 = 0x6100;
const FLEE_PACKAGE: u32 = 0x5000;
const FLEE_PACKAGE_ADD_AVOIDED_REF: u32 = 0x009f_1310;
const FLEE_PACKAGE_FLAG_574900: u32 = 0x0057_4900;
const FLEE_PACKAGE_TARGET: u32 = 0x6200;
const FLEE_PACKAGE_TIME_VALUE: u32 = 0x006c_a4e0;
const FLEE_REQUEST_FIRST_FLOAT: u32 = 0x0101_7868;
const FLEE_REQUEST_SECOND_FLOAT: u32 = 0x0101_3dc0;
const FLEE_TARGET: u32 = 0x6000;
const FLEE_TIME_FACTOR: u32 = 0x0101_a6b0;
const FLEE_TIME_LIMIT: u32 = 0x0102_0998;
const FLOAT_ABSOLUTE_FOR_LOD: u32 = 0x0040_8840;
const FLOAT_ABSOLUTE_VALUE: u32 = 0x0040_8840;
const FLOAT_AT_0X110: u32 = 0x0050_8070;
const FLOAT_MINIMUM: u32 = 0x0040_ebd0;
const FLOAT_SQUARE_ROOT: u32 = 0x0040_19d0;
const FLOAT_TO_INT: u32 = 0x00ec_62c0;
const FORM_ACQUIRE_TEST: u32 = 0x0046_f070;
const FORM_SLOT_0X124: u32 = 0x124;
const FORM_TYPE_BYTE: u32 = 0x0040_1170;
const FORM_TYPE_OF: u32 = 0x0040_1170;
const FORM_VALUE: u32 = 0x0048_e8a0;
const FORM_WORD_A: u32 = 0x011c_a244;
const FORM_WORD_AT_90: u32 = 0x0051_6bf0;
const FORM_WORD_B: u32 = 0x011c_a248;
const FRAME_CELL: u32 = 0x7ff3_0000;
const FRAME_TIME: u32 = 0x0084_d030;
const FURNITURE_GATE_CHECK: u32 = 0x0044_b130;
const FURNITURE_GATE_RELEASE: u32 = 0x0082_f1f0;
const FURNITURE_MARKER_HEADING: u32 = 0x0056_8650;
const FURNITURE_NEAR_DISTANCE: u32 = 0x0101_79e0;
const FURNITURE_TIME_GLOBAL: u32 = 0x011c_a28c;
const FURNITURE_WALK_RADIUS: u32 = 0x0102_226c;
const GET_CELL_FROM_WORLD_COORD: u32 = 0x0046_1bc0;
const GET_TOPIC: u32 = 0x0061_a2d0;
const GOAL_SCRATCH: u32 = 0x7a20_0000;
const HAVOK_VECTOR_TO_POINT: u32 = 0x0045_8620;
const HEAD_FLAGS: u32 = 0x410;
const HEAD_WORDS: u32 = 0x3f8;
const HIGH_ACTORS_COUNT: u32 = 0x005b_e5c0;
const IDENTITY_MATRIX: u32 = 0x011a_9448;
const IDLE_TALK_DISTANCE_FOLLOWER_SETTING: u32 = 0x011c_d75c;
const IDLE_TALK_DISTANCE_SETTING: u32 = 0x011c_d92c;
const INTERFACE_GET_TARGET_REFERENCE: u32 = 0x0070_3180;
const INVENTORY_REMOVE_STOLEN_ITEMS: u32 = 0x004c_b5f0;
const IS_IN_EVIL_FACTIONS_ONLY: u32 = 0x0047_d740;
const ITEM_CHANGE_CONSTRUCTOR: u32 = 0x004b_c550;
const ITEM_DELETE: u32 = 0x0044_59e0;
const KEY_FORM_GLOBAL: u32 = 0x011c_a268;
const KF_MODEL_POINTER_SET: u32 = 0x0044_b070;
const KNOCK_FLOAT: u32 = 0x0101_2054;
const LINKED_DOOR_TELEPORT_POSITION: u32 = 0x0056_8fa0;
const LIST_ADD_HEAD: u32 = 0x005a_e3d0;
const LIST_ADD_ITEM: u32 = 0x0090_5820;
const LIST_CLEAR: u32 = 0x0047_0470;
const LIST_COUNT: u32 = 0x005a_e380;
const LIST_DELETE: u32 = 0x0047_02f0;
const LIST_DESTRUCTOR: u32 = 0x0046_ffb0;
const LIST_IS_EMPTY: u32 = 0x0082_56d0;
const LIST_NODE_ITEM: u32 = 0x0068_15c0;
const LIST_REMOVE_ITEM: u32 = 0x0090_5330;
const LOD_TABLE_ENTRY: u32 = 0x007d_1d00;
const LOW_ACQUIRE_OBJECT: u32 = 0x64;
const LOW_TARGET: u32 = 0x40;
const MARKER_FORM_GLOBAL: u32 = 0x011c_a248;
const MENU_ID_VISIBLE: u32 = 0x0070_2680;
const MINIMUM: u32 = 0x0040_ebd0;
const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
const MOBILE_GET_CURRENT_PROCESS_TYPE: u32 = 0x0093_1850;
const MOBILE_IS_IN_DIALOGUE: u32 = 0x0093_36c0;
const MOBILE_OBJECT_PROCESS_TYPE: u32 = 0x0093_1850;
const MOBILE_UPDATE_IDLES: u32 = 0x0093_5ae0;
const MOVER_POSITION: u32 = 0x009d_e0a0;
const MOVE_MODE_RUNNING_ONLY: u32 = 0x0049_97b0;
const NI_POINTER_DESTRUCTOR: u32 = 0x0045_cec0;
const NI_POINTER_GET: u32 = 0x0055_9450;
const NI_POINTER_SET: u32 = 0x0066_b0d0;
const NODE_FLAG_2: u32 = 0x004f_0140;
const NODE_ITEM_ADDRESS: u32 = 0x0068_15c0;
const NODE_NEXT: u32 = 0x0072_6070;
const NODE_TRANSFORM: u32 = 0x0046_1130;
const NO_LIMIT_FLOAT: u32 = 0x0101_2054;
const NPC_FORM_EQUIP: u32 = 0x0060_47c0;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const OTHER_TABLE: u32 = 0x7300_0000;
const OTHER_VT: u32 = 0x7300_0000;
const PACKAGE_ACQUIRE_RADIUS: u32 = 0x0067_28a0;
const PACKAGE_CRIME_LIST: u32 = 0x0061_30e0;
const PACKAGE_DIALOGUE_DO_NOT_CONTROL_TARGET: u32 = 0x0067_27b0;
const PACKAGE_DIALOGUE_NO_HEADTRACK: u32 = 0x0067_2800;
const PACKAGE_DIALOGUE_SAY_TO_FLAG: u32 = 0x0067_2710;
const PACKAGE_DIALOGUE_TOPIC: u32 = 0x0067_2760;
const PACKAGE_DISTANCE_FOR_ACTOR: u32 = 0x0067_6280;
const PACKAGE_ESCORT_FOLLOW_DISTANCE: u32 = 0x0067_84c0;
const PACKAGE_FLAG_1: u32 = 0x0088_40d0;
const PACKAGE_FLAG_10000: u32 = 0x008a_6290;
const PACKAGE_FLAG_100000: u32 = 0x0067_a690;
const PACKAGE_FLAG_2: u32 = 0x008b_1ff0;
const PACKAGE_FLAG_200: u32 = 0x0088_40f0;
const PACKAGE_FLAG_2000: u32 = 0x0067_a480;
const PACKAGE_FLAG_20000: u32 = 0x0067_a4f0;
const PACKAGE_FLAG_200000: u32 = 0x0044_1b00;
const PACKAGE_FLAG_4: u32 = 0x0067_efd0;
const PACKAGE_FLAG_800000: u32 = 0x0067_a460;
const PACKAGE_FLAG_80_AT_22: u32 = 0x0067_abd0;
const PACKAGE_FLAG_ENUM_A: u32 = 0x0067_0f40;
const PACKAGE_FLAG_ENUM_B: u32 = 0x0067_0f60;
const PACKAGE_FOLLOW_DATA: u32 = 0x0067_5950;
const PACKAGE_GET_IS_CREATED: u32 = 0x0067_4d40;
const PACKAGE_GET_LOCATION_REFERENCE: u32 = 0x0067_6140;
const PACKAGE_INITIAL_TARGET_COUNT: u32 = 0x0067_2930;
const PACKAGE_IS_INTERRUPT: u32 = 0x0067_8610;
const PACKAGE_IS_NEVER_TO_RUN: u32 = 0x0067_4e40;
const PACKAGE_IS_TARGET_AT_SECOND_LOCATION: u32 = 0x0067_7570;
const PACKAGE_LIST_AT_38: u32 = 0x0041_d8a0;
const PACKAGE_LOCATION_CELL: u32 = 0x0067_5c20;
const PACKAGE_LOCATION_COORD: u32 = 0x0067_5de0;
const PACKAGE_LOCATION_GET_REFERENCE: u32 = 0x0067_f390;
const PACKAGE_LOCATION_IS_GENERIC: u32 = 0x0067_f970;
const PACKAGE_LOCATION_TYPE: u32 = 0x0067_8ca0;
const PACKAGE_LOCATION_WORD: u32 = 0x0055_b980;
const PACKAGE_LOCATION_WORLD: u32 = 0x0067_5a50;
const PACKAGE_OBJECT_TYPE_FROM_FORM: u32 = 0x0067_9ba0;
const PACKAGE_ONCE_PER_DAY: u32 = 0x0067_0f90;
const PACKAGE_ON_BEGIN: u32 = 0x4c;
const PACKAGE_ON_CHANGE: u32 = 0x6c;
const PACKAGE_PATROL_DATA: u32 = 0x0067_5920;
const PACKAGE_PROCEDURE_TYPE: u32 = 0x0096_11e0;
const PACKAGE_RADIUS_ACTOR_TO_LOCATION: u32 = 0x0067_8670;
const PACKAGE_RADIUS_ACTOR_TO_REF_TARGET: u32 = 0x0067_87e0;
const PACKAGE_SEARCH_LOCATION: u32 = 0x0067_2f20;
const PACKAGE_SECOND_LOCATION: u32 = 0x0067_2dd0;
const PACKAGE_SECOND_LOCATION_CELL: u32 = 0x0067_51a0;
const PACKAGE_SECOND_LOCATION_COORD: u32 = 0x0067_5360;
const PACKAGE_SECOND_LOCATION_WORLD: u32 = 0x0067_4fd0;
const PACKAGE_SET_FLAG_10000: u32 = 0x0067_4f30;
const PACKAGE_SET_NEVER_RUN: u32 = 0x0067_4e70;
const PACKAGE_SLOT_0X13C: u32 = 0x13c;
const PACKAGE_SLOT_0X144: u32 = 0x144;
const PACKAGE_SLOT_0X148: u32 = 0x148;
const PACKAGE_SLOT_FIND_LOCATION: u32 = 0x13c;
const PACKAGE_SLOT_FIND_SECOND_LOCATION: u32 = 0x140;
const PACKAGE_TABLE: u32 = 0x7f00_0000;
const PACKAGE_TARGET_GET_OBJECT_TYPE: u32 = 0x0068_0080;
const PACKAGE_TARGET_GET_REFERENCE: u32 = 0x0068_0020;
const PACKAGE_TARGET_GET_TYPE: u32 = 0x0051_9b00;
const PACKAGE_TARGET_OBJECT_TYPE: u32 = 0x0068_0080;
const PACKAGE_TARGET_REFERENCE_WORD: u32 = 0x0040_36b0;
const PACKAGE_TARGET_TYPE: u32 = 0x0051_9b00;
const PACKAGE_TARGET_WORD: u32 = 0x0067_1d10;
const PACKAGE_TEST_67A480: u32 = 0x0067_a480;
const PACKAGE_TYPE: u32 = 0x0041_ca90;
const PACKAGE_USE_WEAPON_DATA: u32 = 0x0067_58f0;
const PACKAGE_WORD_AT_0X18: u32 = 0x0096_11e0;
const PATHING_LOCATION_COORDINATES: u32 = 0x005c_3420;
const PATHING_LOCATION_DESTRUCTOR: u32 = 0x004f_f7e0;
const PATHING_LOCATION_FROM_ACTOR: u32 = 0x006d_cd70;
const PATHING_LOCATION_FROM_COORD: u32 = 0x006d_cee0;
const PATHING_LOCATION_GET_CELL: u32 = 0x006d_d4f0;
const PATHING_LOCATION_GET_WORLDSPACE: u32 = 0x0044_1110;
const PATHING_LOCATION_NEW: u32 = 0x006d_ce60;
const PATHING_LOCATION_NEW_IN_WORLD: u32 = 0x006d_cea0;
const PATHING_REQUEST_CONSTRUCTOR: u32 = 0x006e_2420;
const PATHING_REQUEST_DESTRUCTOR: u32 = 0x006e_2620;
const PATHING_REQUEST_SET_ACTOR: u32 = 0x006e_29f0;
const PATHING_REQUEST_SET_GOAL: u32 = 0x006d_1bc0;
const PATHING_REQUEST_SET_RADIUS: u32 = 0x006e_2960;
const PATHING_SOLUTION_LENGTH: u32 = 0x006e_7800;
const PATH_MANAGER_BUILD_PATH: u32 = 0x006e_b9d0;
const PATH_MANAGER_INSTANCE: u32 = 0x0047_d0b0;
const PHANTOM_CONSTRUCTOR: u32 = 0x0056_e2d0;
const PHANTOM_SLOT_0X94: u32 = 0x94;
const PHANTOM_SLOT_ADD_TO_WORLD: u32 = 0x9c;
const PHANTOM_X_FACTOR: u32 = 0x0101_1588;
const PHANTOM_Y_FACTOR: u32 = 0x0101_8c00;
const PI_DOUBLE: u32 = 0x0101_ff40;
const PLAYER_ACTOR_COUNT: u32 = 0x0096_2620;
const PLAYER_BYTE_6CC: u32 = 0x008d_efe0;
const PLAYER_GREET_TEST: u32 = 0x0096_9860;
const PLAYER_IS_IN_COMBAT: u32 = 0x0095_3c50;
const PLAYER_IS_SLEEPING_OR_RESTING: u32 = 0x0094_df60;
const PLAYER_KNOWS_ACTOR: u32 = 0x0096_2720;
const PLAYER_POINTER: u32 = 0x011d_ea3c;
const PLAYER_SET_SLEEP_STATE: u32 = 0x005c_1a00;
const POINT_CONSTRUCT: u32 = 0x0041_6870;
const POINT_DIFFERENCE: u32 = 0x0043_9ef0;
const POINT_LENGTH: u32 = 0x0045_7990;
const POINT_LENGTH_FLOAT: u32 = 0x0045_7990;
const POINT_LENGTH_FOR_LOD: u32 = POINT_LENGTH;
const POINT_SCALE: u32 = 0x0045_bb20;
const POINT_SQUARED_LENGTH: u32 = 0x004a_7290;
const POINT_SUBTRACT: u32 = 0x0045_78c0;
const POINT_SUM: u32 = 0x0043_9e90;
const POINT_TO_HAVOK_VECTOR: u32 = 0x004a_3e00;
const POINT_UNITIZE: u32 = 0x004a_0c10;
const POINT_UNITIZE_GET_LENGTH: u32 = 0x0045_7910;
const PROCEDURE_GET_COUNT: u32 = 0x0096_a820;
const PROCESS_ALIGN_TO_FURNITURE: u32 = 0x0092_1350;
const PROCESS_CLEAR_FURNITURE_MARKER: u32 = 0x0092_c680;
const PROCESS_EVALUATION_END_A: u32 = 0x0091_b580;
const PROCESS_EVALUATION_END_B: u32 = 0x0091_b640;
const PROCESS_FIND_BED_CHAIRS: u32 = 0x0092_2670;
const PROCESS_GET_FORCE_NEXT_UPDATE: u32 = 0x0056_6950;
const PROCESS_IS_CURRENT_WEAPON_GRENADE: u32 = 0x008d_8220;
const PROCESS_IS_CURRENT_WEAPON_MINE: u32 = 0x005c_e8f0;
const PROCESS_LISTS_GET_ACTOR_REF_IN_HIGH: u32 = 0x0097_0a20;
const PROCESS_LISTS_REMOVE_CRIME: u32 = 0x0097_26e0;
const PROCESS_LISTS_SEND_ACTORS_YELL_ALARM: u32 = 0x0097_11e0;
const PROCESS_MOVEMENT_DONE: u32 = 0x0091_5ef0;
const PROCESS_NODE_FIND_FLAG_4534F0: u32 = 0x0045_34f0;
const PROCESS_PROCESS_8DB240: u32 = 0x008d_b240;
const PROCESS_PROCESS_ALERT_BEHAVIOR: u32 = 0x008d_d8e0;
const PROCESS_PROCESS_AVOID_AREA: u32 = 0x0090_8f40;
const PROCESS_PROCESS_BACK_UP: u32 = 0x008e_7c70;
const PROCESS_PROCESS_CREATE_FOLLOW: u32 = 0x008d_b4f0;
const PROCESS_PROCESS_SEARCH_FOR_TARGET: u32 = 0x008d_d980;
const PROCESS_PROCESS_SURFACE: u32 = 0x008d_f060;
const PROCESS_PROCESS_TAKE_BACK: u32 = 0x008f_21f0;
const PROCESS_REFRESH_FLAG_18A: u32 = 0x0080_ced0;
const PROCESS_SCRIPT_START_HOUR: u32 = 0x0062_1b00;
const PROCESS_SET_SKIPPED_UPDATE: u32 = 0x008c_8fd0;
const PROCESS_SHOULD_WAIT_FOR_ESCORT_TARGET: u32 = 0x008d_f1e0;
const PROCESS_SLOT_LOD_NODE_A: u32 = 0x790;
const PROCESS_SLOT_LOD_NODE_B: u32 = 0x798;
const PROCESS_SLOT_LOD_NODE_C: u32 = 0x7a0;
const PROCESS_SLOT_SHAPE_SOURCE: u32 = 0x5f0;
const PROCESS_TABLE: u32 = 0x7100_0000;
const PROCESS_UPDATE_BONE_LOD: u32 = 0x008e_5730;
const PROCESS_UPDATE_HEAD_TRACK_TARGETS: u32 = 0x0090_1550;
const PROCESS_UPDATE_MIDDLE_HIGH: u32 = 0x0092_9960;
const PROCESS_VT: u32 = 0x7200_0000;
const PROCESS_WANTS_TO_FINISH_SLEEP: u32 = 0x0091_5ef0;
const PROCESS_WORD_AT_28: u32 = 0x0045_cd60;
const QUEUE_POINTER_COPY: u32 = 0x006e_bf30;
const QUEUE_POINTER_SET: u32 = 0x0090_57d0;
const RADIATION_CAP_SETTING: u32 = 0x011d_0db0;
const RADIUS_CELL_FLAG: u32 = 0x0101_7868;
const RADIUS_FLAG_SET: u32 = 0x0101_7b78;
const RANDOM_BETWEEN: u32 = 0x0064_65f0;
const RANDOM_FLOAT: u32 = 0x005c_5420;
const RANDOM_FLOAT_RANGE: u32 = 0x0047_6b70;
const RANDOM_NUMBER: u32 = 0x0048_7f50;
const REFERENCE_ACTIVATE: u32 = 0x0057_3170;
const REFERENCE_AI_FORM: u32 = 0x0041_81e0;
const REFERENCE_BYTE_AT_81: u32 = 0x0057_4900;
const REFERENCE_EXTRA_DATA: u32 = 0x005d_43c0;
const REFERENCE_FIELD_AT_0X30: u32 = 0x0043_6aa0;
const REFERENCE_FLAG_20: u32 = 0x0044_0d80;
const REFERENCE_FLAG_800: u32 = 0x0044_0da0;
const REFERENCE_GET_CLOSEST_FREE_MARKER: u32 = 0x0056_86b0;
const REFERENCE_GET_FORM: u32 = 0x007a_f430;
const REFERENCE_GET_INTERIOR: u32 = 0x0057_5d10;
const REFERENCE_GET_INVENTORY_ITEM: u32 = 0x0057_6260;
const REFERENCE_GET_LOCK: u32 = 0x0056_9160;
const REFERENCE_GET_MARKER_USED: u32 = 0x0056_7f80;
const REFERENCE_GET_OWNER: u32 = 0x0056_7790;
const REFERENCE_GET_SCALE: u32 = 0x0056_7400;
const REFERENCE_GET_WORLD_SPACE: u32 = 0x0057_5d70;
const REFERENCE_HAS_CONTAINER: u32 = 0x0055_d310;
const REFERENCE_HAS_FREE_MARKER: u32 = 0x0056_8260;
const REFERENCE_HOLDS_OBJECT: u32 = 0x0057_5450;
const REFERENCE_IS_AN_OWNER: u32 = 0x0057_85e0;
const REFERENCE_IS_FURNITURE: u32 = 0x0056_8680;
const REFERENCE_LINKED_DOOR_EXTRA: u32 = 0x0056_8e50;
const REFERENCE_NAME: u32 = 0x0055_d520;
const REFERENCE_PATHING_CELL: u32 = 0x008d_6f30;
const REFERENCE_PROCESS: u32 = 0x008d_8520;
const REFERENCE_ROTATION_ADDRESS: u32 = 0x0043_0830;
const REFERENCE_SET_TARGETED: u32 = 0x0056_4db0;
const REFERENCE_SET_WORD_AT_70: u32 = 0x0057_bd60;
const REFERENCE_TABLE_BASE: u32 = 0x7e00_0000;
const REFERENCE_WATER_HEIGHT: u32 = 0x0057_b0a0;
const REFERENCE_WORD_AT_6C: u32 = 0x005e_3fa0;
const REQUEST_POINTER_COPY: u32 = 0x0055_9a40;
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const SANDBOX_PACKAGE_RESET: u32 = 0x009f_41c0;
const SANDMAN_PACKAGE_FLOAT: u32 = 0x0104_ef80;
const SANDMAN_RANGE: u32 = 0x0103_5810;
const SCRIPT_END_TIME_SCALE: u32 = 0x0101_7a40;
const SCRIPT_LOCALS: u32 = 0x0041_8830;
const SCRIPT_SET_ACTION_FLAG: u32 = 0x005a_c750;
const SETTINGS_TABLE: u32 = 0x7ff0_0000;
const SETTING_FLOAT: u32 = 0x0040_3e20;
const SETTING_INTEGER_POINTER: u32 = 0x0043_d4d0;
const SETTING_OFFSET: u32 = 0x1000;
const SETTING_VALUE: u32 = 0x0040_3e20;
const SETTING_VALUE_ADDRESS: u32 = 0x0043_d4d0;
const SHAPE_PHANTOM: u32 = 0x434;
const SHAPE_SOURCE_DIMENSIONS: u32 = 0x0050_0940;
const SLEEP_ACQUIRE_TIMER_VALUE: u32 = 0x0101_7868;
const SLEEP_FURNITURE_A: u32 = 0x7a40_0000;
const SLEEP_FURNITURE_B: u32 = 0x7a40_1000;
const SLOT_ADD_TO_PROCEDURE_INDEX_RUNNING: u32 = 0x288;
const SLOT_AMBUSH_LARGE_RADIUS: u32 = 0x84c;
const SLOT_CALCULATE_MOVE_MODE: u32 = 0x34c;
const SLOT_CALL_FOR_HELP: u32 = 0x344;
const SLOT_CAN_FORCE_GREET: u32 = 0x3fc;
const SLOT_CAN_SET_ACTION_HEAD_TRACK_TARGET: u32 = 0x66c;
const SLOT_CHECK_FOR_NEW_PACKAGE: u32 = 0x24;
const SLOT_CHECK_IF_HAS_OBJECT: u32 = 0x80c;
const SLOT_CLEAR_ACTION_HEAD_TRACK: u32 = 0x644;
const SLOT_CLEAR_CURRENT_PACKAGE: u32 = 0x234;
const SLOT_CLEAR_FURNITURE: u32 = 0x84;
const SLOT_CLEAR_RUN_ONCE_PACKAGE: u32 = 0x214;
const SLOT_CLEAR_SCRIPT_HEAD_TRACK_TARGET: u32 = 0x648;
const SLOT_EAT_AFTER: u32 = 0x394;
const SLOT_END_MOVE_MESSAGE: u32 = 0x294;
const SLOT_ENTER_COMBAT: u32 = 0x33c;
const SLOT_EVALUATE_ORDER_ACQUIRE_LIST: u32 = 0x818;
const SLOT_FREE_UP_SPECIAL_IDLE: u32 = 0x394;
const SLOT_GET_ALERT: u32 = 0x31c;
const SLOT_GET_ANIMATION: u32 = 0x1b8;
const SLOT_GET_ANIM_ACTION: u32 = 0x3e4;
const SLOT_GET_CHARACTER_CONTROLLER: u32 = 0x28c;
const SLOT_GET_COMMANDING_ACTOR: u32 = 0x52c;
const SLOT_GET_CURRENT_ACTION_COMPLETE: u32 = 0x11c;
const SLOT_GET_CURRENT_ACTION_COMPLETE_DIALOGUE: u32 = 0x11c;
const SLOT_GET_CURRENT_AMMO: u32 = 0x14c;
const SLOT_GET_CURRENT_FURNITURE_INDEX: u32 = 0x4d0;
const SLOT_GET_CURRENT_PACKAGE: u32 = 0x22c;
const SLOT_GET_CURRENT_PROCEDURE_INDEX: u32 = 0x23c;
const SLOT_GET_CURRENT_PROCEDURE_INDEX_FOR_DIALOGUE: u32 = 0x23c;
const SLOT_GET_CURRENT_WEAPON: u32 = 0x148;
const SLOT_GET_FORCE_ROTATE: u32 = 0x688;
const SLOT_GET_GENERIC_LOCATION: u32 = 0x514;
const SLOT_GET_GREETING_TIMER: u32 = 0x4b0;
const SLOT_GET_INSTANCE_DATA_THAT_IS_RUNNING: u32 = 0x274;
const SLOT_GET_LOCKED_LOCATION: u32 = 0x1bc;
const SLOT_GET_PACKAGE_THAT_IS_RUNNING: u32 = 0x27c;
const SLOT_GET_PROCEDURE_INDEX_RUNNING: u32 = 0x280;
const SLOT_GET_RUN_ONCE_PACKAGE: u32 = 0x20c;
const SLOT_GET_SIT_SLEEP_STATE: u32 = 0x4bc;
const SLOT_GET_SOUND_HANDLE: u32 = 0x48c;
const SLOT_GET_TALKING_TO_PC: u32 = 0x2d8;
const SLOT_GET_WANT_WEAPON_DRAWN: u32 = 0x44c;
const SLOT_GET_WEAPON_DRAWN: u32 = 0x454;
const SLOT_IS_TALKING: u32 = 0x4b8;
const SLOT_PROCESS_ACQUIRE: u32 = 0x7d0;
const SLOT_PROCESS_ACTIVATE: u32 = 0x7c8;
const SLOT_PROCESS_BUY_OBJECT_ACQUIRE: u32 = 0x830;
const SLOT_PROCESS_CANNIBAL: u32 = 0x80;
const SLOT_PROCESS_DIALOGUE: u32 = 0x83c;
const SLOT_PROCESS_FOLLOW: u32 = 0x298;
const SLOT_PROCESS_GET_UP_ONE_HOUR: u32 = 0x2ac;
const SLOT_PROCESS_GREET: u32 = 0x2a4;
const SLOT_PROCESS_PICK_POCKET: u32 = 0x838;
const SLOT_PROCESS_REMOVE_WORN: u32 = 0x848;
const SLOT_PROCESS_STEAL: u32 = 0x834;
const SLOT_PROCESS_TRAVEL: u32 = 0x2bc;
const SLOT_SAVE_PACKAGE_TO_EXTRA_DATA: u32 = 0x710;
const SLOT_SET_ACTION_HEAD_TRACK_TARGET: u32 = 0x628;
const SLOT_SET_ACTORS_ANIMATION: u32 = 0x350;
const SLOT_SET_CURRENT_ACTION_COMPLETE: u32 = 0x118;
const SLOT_SET_EXTRA_HEAD_TRACK: u32 = 0x628;
const SLOT_SET_HEAD_TRACK_TARGET: u32 = 0x63c;
const SLOT_SET_LOCKED_LOCATION: u32 = 0x1c0;
const SLOT_SET_PROCEDURE_INDEX_RUNNING: u32 = 0x284;
const SLOT_SET_TARGET: u32 = 0x12c;
const SLOT_SET_TARGET_ACTIVATED: u32 = 0x4ec;
const SLOT_SET_TARGET_FOR_PACKAGE: u32 = 0x8c;
const SOUND_HANDLE_DESTRUCTOR: u32 = 0x0048_3710;
const SOUND_HANDLE_IS_VALID: u32 = 0x00ad_8ce0;
const SOUND_HANDLE_IS_VALID_OBJECT: u32 = 0x00ad_8ce0;
const SPRINTF_FUNCTION: u32 = 0x00ec_623a;
const STATE_FLOAT_TO_INT: u32 = 0x00ec_62c0;
const STATE_FRAME_TIME: u32 = 0x0084_d030;
const STATE_LIST_CLEAR: u32 = 0x0047_0470;
const STATE_LIST_DELETE: u32 = 0x0047_02f0;
const STATE_LIST_IS_EMPTY: u32 = 0x0082_56d0;
const STATE_NI_POINTER_GET: u32 = 0x0055_9450;
const STATE_OPERATOR_DELETE: u32 = 0x0040_1030;
const STATE_PLAYER_POINTER: u32 = 0x011d_ea3c;
const STATE_WORD_AT_8: u32 = 0x0044_ddc0;
const STUBS: &[u32] = &[
    0x0040_8820,
    0x0040_8860,
    0x0040_ebd0,
    0x0041_81e0,
    0x0041_8830,
    0x0041_ca90,
    0x0042_5fd0,
    0x0043_01b0,
    0x0043_5dd0,
    0x0043_5de0,
    0x0043_5e00,
    0x0043_7b90,
    0x0044_b010,
    0x0044_b050,
    0x0048_7f50,
    0x0049_3bb0,
    0x0049_5e40,
    0x0049_85f0,
    0x0050_7610,
    0x0051_f5f0,
    0x0052_4b40,
    0x0054_6930,
    0x0055_b980,
    0x0056_4db0,
    0x0056_8650,
    0x0057_2380,
    0x0057_23b0,
    0x005a_c1e0,
    0x005a_e3d0,
    0x005c_c7a0,
    0x005f_25d0,
    0x005f_65d0,
    0x0060_2150,
    0x0064_65f0,
    0x0066_98d0,
    0x0067_1d10,
    0x0067_5a50,
    0x0067_5c20,
    0x0067_8610,
    0x0067_efd0,
    0x0069_15d0,
    0x006d_3b00,
    0x006d_61e0,
    0x006d_ad70,
    0x006d_ad90,
    0x006e_29f0,
    0x006e_2b50,
    0x006e_2bb0,
    0x006e_3850,
    0x006e_3c90,
    0x006e_5390,
    0x0070_f490,
    0x0088_4f80,
    0x0089_35f0,
    0x0089_7bd0,
    0x0089_82c0,
    0x0089_d900,
    0x008a_6650,
    0x008a_78f0,
    0x008a_80c0,
    0x008b_0670,
    0x008b_06d0,
    0x008b_3690,
    0x008b_3bb0,
    0x008b_3bd0,
    0x008b_87a0,
    0x008b_b630,
    0x008b_cc80,
    0x008b_ffc0,
    0x008c_0460,
    0x008d_6f30,
    0x008d_8520,
    0x008d_f000,
    0x008f_db10,
    0x008f_db90,
    0x0090_1c50,
    0x0090_5a10,
    0x0091_fe80,
    0x0093_44a0,
    0x0093_dd20,
    0x0096_11e0,
    0x0096_8730,
    0x0096_a2d0,
    0x0099_2480,
    0x009f_1310,
    0x00aa_13e0,
    0x00ec_62c0,
];
const SUB_TABLE: u32 = 0x7600_0000;
const SURFACE_HEIGHT_OFFSET: u32 = 0x0101_81e8;
const TAKE_BACK_DISTANCE: u32 = 0x0101_7b70;
const TALKED_TO_CLEAR_SETTING: u32 = 0x011c_dcd8;
const TALK_CHANCE_FOLLOWER_SETTING: u32 = 0x011c_d02c;
const TALK_CHANCE_SETTING: u32 = 0x011c_dc04;
const TARGET_PROCESS_TABLE: u32 = 0x7d00_0000;
const THREATS: u32 = 0x0b00_0000;
const UPDATE_CELL_IS_ATTACHED: u32 = 0x0045_0ff0;
const VALUE_VT: u32 = 0x7400_0000;
const VECTOR_DESTRUCT: u32 = 0x00ec_5fce;
const WANDER_ARRIVED_DISTANCE: u32 = 0x0102_0998;
const WANDER_DELAY_LIMIT: u32 = 0x0102_0758;
const WANDER_EXTRA_DISTANCE: u32 = 0x0104_84f0;
const WANDER_FAR_DISTANCE: u32 = 0x0101_e2c0;
const WANDER_GOAL_RADIUS: u32 = 0x0101_b268;
const WANDER_GOAL_RADIUS_FAR: u32 = 0x0101_6410;
const WANDER_LIMIT_FLOAT: u32 = 0x0101_e340;
const WANDER_NEAR_DISTANCE: u32 = 0x0102_fc70;
const WANDER_POINT_RADIUS: u32 = 0x0102_2454;
const WANDER_RADIUS_DIVISOR: u32 = 0x0101_1590;
const WANDER_RADIUS_FACTOR: u32 = 0x0101_de30;
const WANDER_RESET_TIMER: u32 = 0x0101_7868;
const WANDER_SMALL_RADIUS: u32 = 0x0101_2638;
const WORD_AT_0XC: u32 = 0x0084_e3a0;
const WORD_AT_4: u32 = 0x0072_6070;
const WORD_AT_8: u32 = 0x0044_ddc0;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const ZERO_DOUBLE_VALUE: u32 = 0x0101_2060;
const Z_ANGLE_FROM_VECTOR: u32 = 0x004b_13c0;

struct Talk {
    s: Scene,
    candidate: u32,
}
struct Scene {
    process: u32,
    actor: u32,
    player: u32,
}
struct PairScene {
    process: u32,
    actor: u32,
    other: u32,
    state: u32,
}
struct UseScene {
    process: u32,
    actor: u32,

    package_ok: std::rc::Rc<std::cell::Cell<u32>>,

    drawn: std::rc::Rc<std::cell::Cell<u32>>,

    distance: std::rc::Rc<std::cell::Cell<f64>>,
}
struct UpdateScene {
    process: u32,
    actor: u32,
    package: u32,
}
fn accompany_world(e: &mut Engine) -> (Ptr<HighProcess>, u32, u32) {
    let p = block(e);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[
            (0x27c, ACCOMPANY_PACKAGE),
            (0x8c, 0),
            (0x288, 0),
            (0x294, 0),
            (0x34c, 0),
            (0x12c, 0),
        ],
    );
    let my_position = e.mem.alloc(0x10);
    let target_position = ACCOMPANY_TARGET_POSITION;
    e.map(target_position, 0x10);
    put_point(e, target_position, 500.0, 0.0, 0.0);
    let actor = object_with_slots(e, ACTOR_TABLE, &[(0x1f4, my_position), (0x100, 1)]);
    let target = object_with_slots(
        e,
        OTHER_TABLE,
        &[(0x100, 1), (0x22c, 0), (0x1f4, target_position)],
    );
    e.mem.set_u32(p.addr() + 0x40, target);
    let target_process = object_with_slots(
        e,
        TARGET_PROCESS_TABLE,
        &[
            (0x27c, ACCOMPANY_TARGET_PACKAGE),
            (0x98, 0),
            (0x9c, 0x111),
            (0xa0, 0x222),
        ],
    );
    e.register_double(slot_target(TARGET_PROCESS_TABLE, 0x98), |e, a| {
        put_point(e, a[1], 100.0, 0.0, 0.0);
        Ret::default()
    });
    e.register_double(ACTOR_PROCESS, move |_, a| {
        ret(if a[0] == target { target_process } else { 0 })
    });
    e.mem.set_u32(actor + 0x190, 0x6000);
    e.mem.set_u32(target + 0x190, 0x6100);
    e.register_double(MOVER_POSITION, |e, a| {
        let x = if a[0] == 0x6100 { 300.0 } else { 0.0 };
        put_point(e, a[1], x, 0.0, 0.0);
        ret(a[1])
    });
    point_arithmetic(e);
    returning(e, PACKAGE_FLAG_10000, 0);
    returning(e, PACKAGE_ESCORT_FOLLOW_DISTANCE, 100);
    returning(e, ACTOR_IS_PATHING_COMPLETE, 1);
    returning(e, ACTOR_IS_PATHING, 0);
    returning(e, REFERENCE_FLAG_800, 0);
    returning(e, REFERENCE_HOLDS_OBJECT, 0);
    returning(e, WORD_AT_0XC, 0);
    returning_float(e, DISTANCE_FROM_REFERENCE, 0.0);
    returning(e, ACTOR_MOVE_MODE, 2);
    stub(e, &[ACTOR_SET_MOVE_MODE]);
    e.map(GOAL_SCRATCH, 0x40);
    e.register_double(ACTOR_SET_PATHFINDING_GOAL, |e, a| {
        for i in 0..3 {
            let value = e.mem.u32(a[1] + i * 4);
            e.mem.set_u32(GOAL_SCRATCH + i * 4, value);
        }
        Ret::default()
    });
    global_f64(e, ACCOMPANY_EXTRA_DISTANCE, 300.0);
    global_f64(e, ACCOMPANY_RUN_FACTOR, 3.0);
    (p, actor, target)
}

fn acquire_entry(e: &mut Engine, reference: u32, form: u32) -> u32 {
    let entry = e.mem.alloc(0x40);
    e.mem.set_u32(entry, reference);
    e.mem.set_u32(entry + 4, form);
    entry
}

fn acquire_form(e: &mut Engine, form_type: u8) -> u32 {
    let form = e.mem.alloc(0x20);
    e.mem.set_u8(form + 4, form_type);
    form
}

fn acquire_reference(e: &mut Engine, index: u32, is_actor: bool, npc: bool, dead: bool) -> u32 {
    let table = REFERENCE_TABLE_BASE + index * 0x1000;
    let reference = object_with_slots(
        e,
        table,
        &[
            (0x100, u32::from(is_actor)),
            (0x218, u32::from(npc)),
            (0x22c, u32::from(dead)),
        ],
    );

    e.mem.set_u32(reference + 0x14, 0);
    reference
}

fn acquire_travel_world(e: &mut Engine) -> (Ptr<HighProcess>, u32, u32) {
    let (p, actor, _player, package) = dialogue_world(e);
    stub(
        e,
        &[
            PACKAGE_INITIAL_TARGET_COUNT,
            PACKAGE_TARGET_OBJECT_TYPE,
            REFERENCE_FLAG_20,
            REFERENCE_FLAG_800,
            LIST_IS_EMPTY,
            NODE_ITEM_ADDRESS,
            LIST_REMOVE_ITEM,
            PACKAGE_FLAG_200000,
            REFERENCE_GET_FORM,
            NPC_FORM_EQUIP,
            CREATURE_INIT_DEFAULT_WORN,
            PACKAGE_PROCEDURE_TYPE,
            PACKAGE_LIST_AT_38,
            NODE_NEXT,
            ACTOR_MOVE_MODE,
            ACTOR_CLEAR_RUN_BITS,
            ACTOR_CLEAR_MOVE_MODE,
            PACKAGE_TARGET_TYPE,
            PACKAGE_SEARCH_LOCATION,
            FORM_TYPE_OF,
            FORM_ACQUIRE_TEST,
            PACKAGE_OBJECT_TYPE_FROM_FORM,
            PACKAGE_TARGET_GET_REFERENCE,
        ],
    );
    returning(e, PACKAGE_INITIAL_TARGET_COUNT, 4);
    returning(e, PACKAGE_TARGET_WORD, 0x6000);
    returning(e, PACKAGE_TYPE, 0);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[
            (SLOT_GET_SIT_SLEEP_STATE, 0),
            (SLOT_CHECK_IF_HAS_OBJECT, 0),
            (SLOT_GET_PROCEDURE_INDEX_RUNNING, 0),
            (SLOT_PROCESS_PICK_POCKET, 0),
            (SLOT_PROCESS_STEAL, 0),
            (SLOT_PROCESS_BUY_OBJECT_ACQUIRE, 0),
            (SLOT_SET_EXTRA_HEAD_TRACK, 0),
        ],
    );
    e.mem.set_u32(package + 0x18, 0);
    (p, actor, package)
}

fn acquire_typed_entry(e: &mut Engine, reference: u32, form_type: u8) -> u32 {
    let form = acquire_form(e, form_type);
    acquire_entry(e, reference, form)
}

fn acquire_world(e: &mut Engine) -> (Ptr<HighProcess>, u32, u32) {
    let p = block(e);
    let package = e.mem.alloc(0x40);
    give_vtable(e, p.addr(), PROCESS_TABLE, &[(0x27c, package)]);
    let actor = object_with_slots(e, ACTOR_TABLE, &[(0x21c, 0)]);
    list_doubles(e);
    e.register_double(FORM_TYPE_BYTE, |e, a| ret(u32::from(e.mem.u8(a[0] + 4))));
    e.register_double(REFERENCE_GET_OWNER, |e, a| ret(e.mem.u32(a[0] + 0x14)));
    returning(e, REFERENCE_IS_AN_OWNER, 0);
    returning(e, PROCESS_GET_FORCE_NEXT_UPDATE, 0);
    returning(e, ACTOR_CREATURE_LIKE, 0);
    returning(e, REFERENCE_GET_FORM, 0x9999);
    returning(e, REFERENCE_GET_LOCK, 0);
    returning(e, ACTOR_HAS_OBJECTS, 0);
    global_word(e, KEY_FORM_GLOBAL, 0x1111);
    returning_float(e, DISTANCE_FROM_REFERENCE, 123.9);
    e.register_double(FLOAT_TO_INT, |_, a| {
        let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        ret(value as i32 as u32)
    });
    stub(
        e,
        &[
            REFERENCE_SET_TARGETED,
            ACQUIRE_OBJECT_DELETE,
            PROCESS_EVALUATION_END_A,
            PROCESS_EVALUATION_END_B,
            LIST_CLEAR,
        ],
    );

    e.map(ACQUIRE_ADDED, 0x100);
    e.register_double(LIST_ADD_ITEM, |e, a| {
        let count = e.mem.u32(ACQUIRE_ADDED);
        let item = e.mem.u32(a[1]);
        e.mem.set_u32(ACQUIRE_ADDED + 4 + 4 * count, item);
        e.mem.set_u32(ACQUIRE_ADDED, count + 1);
        Ret::default()
    });
    (p, package, actor)
}

fn actions_calls_to(e: &Engine, addr: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .expect("the call log is on")
        .iter()
        .filter(|(called, _)| *called == addr)
        .map(|(_, words)| words.clone())
        .collect()
}

fn actions_global_f64(e: &mut Engine, addr: u32, value: f64) {
    e.map(addr, 8);
    e.mem.set_f64(addr, value);
}

fn actions_list_doubles(e: &mut Engine) {
    e.register_double(0x0068_15c0, |_, a| actions_ret(a[0]));
    e.register_double(0x0072_6070, |e, a| actions_ret(e.mem.u32(a[0] + 4)));
    e.register_double(0x005a_e3d0, |e, a| {
        let list = a[0];
        let item = e.mem.u32(a[1]);
        if e.mem.u32(list) == 0 {
            e.mem.set_u32(list, item);
        } else {
            let mut last = list;
            while e.mem.u32(last + 4) != 0 {
                last = e.mem.u32(last + 4);
            }
            let node = e.mem.alloc(8);
            e.mem.set_u32(node, item);
            e.mem.set_u32(last + 4, node);
        }
        actions_ret(0)
    });
    e.register_double(0x0040_1000, |e, a| actions_ret(e.mem.alloc(a[0])));
    e.register_double(0x0040_1030, |_, _| actions_ret(0));
    e.register_double(0x0066_e590, |e, a| {
        e.mem.set_u8(a[0] + 0x1f, 1);
        actions_ret(a[0])
    });
    e.register_double(0x0096_a2d0, |_, a| actions_ret(a[0]));
    e.register_double(0x0063_f7b0, |e, a| {
        let node = e.mem.u32(a[0] + 4);
        if node != 0 {
            let item = e.mem.u32(node);
            let next = e.mem.u32(node + 4);
            e.mem.set_u32(a[0], item);
            e.mem.set_u32(a[0] + 4, next);
        } else {
            e.mem.set_u32(a[0], 0);
        }
        actions_ret(0)
    });
    e.register_double(0x0090_5330, |e, a| {
        let item = e.mem.u32(a[1]);
        let mut previous = 0;
        let mut node = a[0];
        while node != 0 && e.mem.u32(node) != item {
            previous = node;
            node = e.mem.u32(node + 4);
        }
        if node != 0 {
            if previous == 0 {
                let next = e.mem.u32(node + 4);
                if next != 0 {
                    let next_item = e.mem.u32(next);
                    let after = e.mem.u32(next + 4);
                    e.mem.set_u32(node, next_item);
                    e.mem.set_u32(node + 4, after);
                } else {
                    e.mem.set_u32(node, 0);
                }
            } else {
                let next = e.mem.u32(node + 4);
                e.mem.set_u32(previous + 4, next);
            }
        }
        actions_ret(0)
    });
    e.register_double(0x0047_0470, |e, a| {
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, 0);
        actions_ret(0)
    });
    e.register_double(0x0082_56d0, |e, a| {
        actions_ret(u32::from(e.mem.u32(a[0]) == 0 && e.mem.u32(a[0] + 4) == 0))
    });
}

fn actions_ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn actions_stub(e: &mut Engine, addr: u32, eax: u32) {
    e.register_double(addr, move |_, _| actions_ret(eax));
}

fn activation_scene(e: &mut Engine, slot: u32, kind: u32, topic: u32) -> (Scene, u32) {
    let s = scene(e);
    let process = s.process;
    let activated = e.mem.alloc(0x40);
    state_vtable(e, activated, OTHER_VT);
    default_slots(e, OTHER_VT);
    slot_ret(e, OTHER_VT, 0x100, 1);
    let package = e.mem.alloc(0x20);
    e.mem.set_u32(process + slot, package);
    e.mem.set_u32(process + slot + 8, topic);
    e.register_double(0x0096_11e0, move |_, a| {
        word(if a[0] == package { kind } else { 0 })
    });
    e.register_double(0x008b_0670, |_, _| word(1));
    (s, activated)
}

fn alarm_world(e: &mut Engine) -> (Ptr<HighProcess>, u32, u32, u32, u32) {
    let (p, actor, player, package) = dialogue_world(e);
    stub(
        e,
        &[
            EXTRA_GET_PACKAGE,
            REFERENCE_EXTRA_DATA,
            PACKAGE_TARGET_GET_REFERENCE,
            ACTOR_BYTE_AT_680_TEST,
            ACTOR_GET_CLASS,
            CLASS_IS_GUARD,
            PACKAGE_CRIME_LIST,
            BYTE_AT_2C,
            CRIME_WORD_AT_24,
            ACTOR_BASE_FORM,
            ACTOR_BASE_FACTION_RANK,
            EXTRA_GET_TYPE_1A,
            EXTRA_ADD_INTEGER_AT_84,
            EXTRA_ADD_FLOAT_AT_80,
            FORM_TYPE_OF,
            WORD_AT_8,
            WORD_AT_0XC,
        ],
    );
    e.register_double(NODE_ITEM_ADDRESS, |_, a| ret(a[0]));
    e.register_double(NODE_NEXT, |e, a| ret(e.mem.u32(a[0] + 4)));
    global_f64(e, MINUS_ONE_DOUBLE, -1.0);
    global_f32(e, NO_LIMIT_FLOAT, -1.0);

    let entry = e.mem.alloc(0x40);
    let node = e.mem.alloc(8);
    e.mem.set_u32(node, entry);
    returning(e, PACKAGE_CRIME_LIST, node);
    let target = object_with_slots(
        e,
        0x7600_0000,
        &[(ACTOR_SLOT_0X448, 0), (ACTOR_SLOT_0X400, 0)],
    );
    returning(e, PACKAGE_TARGET_GET_REFERENCE, target);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[
            (SLOT_GET_CURRENT_PACKAGE, package),
            (SLOT_CALL_FOR_HELP, 0),
            (SLOT_ENTER_COMBAT, 0),
            (SLOT_PROCESS_FOLLOW, 0),
        ],
    );
    give_vtable(
        e,
        actor,
        ACTOR_TABLE,
        &[
            (ACTOR_SLOT_0X400, 0),
            (ACTOR_SLOT_0X418, 0),
            (ACTOR_SLOT_STATE, 0),
        ],
    );
    let _ = player;
    (p, actor, entry, target, package)
}

fn ambush_world(e: &mut Engine) -> (Ptr<HighProcess>, u32, u32) {
    let (p, actor, player, package) = dialogue_world(e);
    stub(
        e,
        &[
            PACKAGE_LOCATION_COORD,
            PACKAGE_SECOND_LOCATION_COORD,
            PACKAGE_RADIUS_ACTOR_TO_LOCATION,
            ACTOR_GET_SHOULD_ATTACK,
            ACTOR_DETECTION_LEVEL,
            REFERENCE_FLAG_20,
            REFERENCE_FLAG_800,
            ACTOR_SET_BYTE_AT_125,
            ACTOR_DISTANCE_TO_POINT,
            PACKAGE_SECOND_LOCATION_WORLD,
            COVER_REQUEST_CONSTRUCTOR,
            PATHING_LOCATION_NEW_IN_WORLD,
            CLOSE_POINT_SET_LOCATION,
            COVER_SET_FLOAT_A,
            COVER_SET_FLOAT_B,
            COVER_SET_INTEGER,
            COVER_SET_HEIGHT,
            COVER_SET_SNEAK_HEIGHT,
            COVER_SET_FLAG,
            ACTOR_GET_HEIGHT,
            ACTOR_GET_SNEAK_HEIGHT,
            ACTOR_COVER_FLAG,
            COVER_ARRAY_CONSTRUCTOR,
            COVER_ARRAY_CLEAR,
            COVER_ARRAY_ELEMENT,
            COVER_FIND,
            COVER_LOCATION_WORLD,
            COVER_LOCATION_CELL,
            PATHING_LOCATION_COORDINATES,
            PACKAGE_IS_TARGET_AT_SECOND_LOCATION,
            PATHING_LOCATION_DESTRUCTOR,
            CLOSE_POINT_REQUEST_DESTRUCTOR,
            ACTOR_SET_PATHFINDING_GOAL,
            PACKAGE_SET_NEVER_RUN,
            ACTOR_IS_PATHING_COMPLETE,
            WORD_AT_8,
        ],
    );
    let setting = e.mem.alloc(8);
    e.mem.set_f32(setting, 300.0);
    returning(e, SETTING_VALUE, setting);
    global_f32(e, COVER_REQUEST_FLOAT, 1024.0);
    global_f32(e, NO_LIMIT_FLOAT, -1.0);
    global_f64(e, WANDER_FAR_DISTANCE, 50.0);
    global_f64(e, AMBUSH_LARGE_RADIUS, 400.0);
    global_f32(e, RADIUS_FLAG_SET, 10.0);
    let _ = player;
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[
            (SLOT_AMBUSH_LARGE_RADIUS, 0),
            (SLOT_SET_TARGET_FOR_PACKAGE, 0),
        ],
    );
    give_vtable(
        e,
        actor,
        ACTOR_TABLE,
        &[
            (ACTOR_SLOT_COMBAT_CONTROLLER_ATTACK, 0),
            (ACTOR_SLOT_POSITION, 0),
            (ACTOR_SLOT_0X22C, 0),
        ],
    );
    (p, actor, package)
}

fn attack_world(e: &mut Engine, action: i32, animation: u32) -> Ptr<HighProcess> {
    let p = block(e);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(0x1b8, animation), (0x3e4, action as u32)],
    );
    global_word(e, PLAYER_POINTER, 0x0aaa_0000);
    returning(e, ACTOR_PROCESS, 0);
    stub(
        e,
        &[
            0x0049_1040,
            0x0048_f7f0,
            0x005f_2420,
            0x0088_46c0,
            0x0096_7ae0,
            0x0055_b980,
            0x005f_f260,
        ],
    );
    list_and_pointer_doubles(e);
    p
}

fn avoid_area(e: &mut Engine, reference: u32) -> u32 {
    let area = e.mem.alloc(0x34);
    e.mem.set_u32(area + 0x30, reference);
    area
}

fn avoid_scene(e: &mut Engine) -> Scene {
    let s = scene(e);
    let positions = e.mem.alloc(0x20);
    slot_ret(e, ACTOR_VT, 0x1f4, positions);
    let target = e.mem.alloc(0x40);
    state_vtable(e, target, OTHER_VT);
    default_slots(e, OTHER_VT);
    slot_ret(e, OTHER_VT, 0x1f4, positions);
    e.mem.set_u32(s.process + 0x40, target);
    s
}

fn avoid_scene_with_request(e: &mut Engine) -> Scene {
    let s = scene(e);
    let positions = e.mem.alloc(0x20);
    slot_ret(e, ACTOR_VT, 0x1f4, positions);
    let target = e.mem.alloc(0x40);
    state_vtable(e, target, OTHER_VT);
    default_slots(e, OTHER_VT);
    slot_ret(e, OTHER_VT, 0x1f4, positions);
    on_slot(e, PROCESS_VT, 0x8c, move |e, a| {
        e.mem.set_u32(a[0] + 0x40, target);
        Ret::default()
    });
    state_put_setting(e, AVOID_RADIATION_SETTING, 7.0);
    s
}

fn back_up_world(e: &mut Engine) -> (Ptr<HighProcess>, u32, u32) {
    let (p, actor, package) = travel_world(e);
    stub(e, &[ACTOR_FORCE_MOVE_MODE, BACK_UP_PACKAGE_POSITION]);
    e.register_double(RT_DYNAMIC_CAST, |_, a| ret(a[0]));
    global_f32(e, BACK_UP_VIEW_DISTANCE, 75.0);
    (p, actor, package)
}

fn bare(_e: &mut Engine) {}

fn block(e: &mut Engine) -> Ptr<HighProcess> {
    e.call_log.get_or_insert_with(Vec::new);
    Ptr::new(e.mem.alloc(0x800))
}

fn bone_lod_world(e: &mut Engine, maximum: u32) -> (Ptr<HighProcess>, u32) {
    stub_callees(e);
    settings_doubles(e);
    global_f64(e, DISTANCE_FACTOR, 1.0);
    global_word(e, PLAYER_POINTER, 0x1234);
    returning_float(e, REFERENCE_GET_SCALE, 1.0);
    returning_float(e, POINT_LENGTH_FOR_LOD, 100.0);
    returning_float(e, FLOAT_ABSOLUTE_FOR_LOD, 100.0);
    returning_float(e, FLOAT_AT_0X110, 2.0);
    returning_float(e, LOD_TABLE_ENTRY, 1.0);
    e.register_double(FLOAT_TO_INT, |_, a| {
        let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        ret(value as i32 as u32)
    });
    returning(e, BONE_LOD_MAXIMUM, maximum);
    let p = block(e);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[
            (PROCESS_SLOT_LOD_NODE_A, 0xa000),
            (PROCESS_SLOT_LOD_NODE_B, 0xb000),
            (PROCESS_SLOT_LOD_NODE_C, 0xc000),
        ],
    );
    e.mem.set_u32(p.addr() + BONE_LOD_CONTROLLER, 0xd000);
    let actor = object_with_slots(
        e,
        ACTOR_TABLE,
        &[(ACTOR_SLOT_POSITION, 0), (ACTOR_SLOT_NODE_FOR_FOLLOW, 0)],
    );
    (p, actor)
}

fn buffer_doubles(e: &mut Engine, version: u32) -> (u32, u32) {
    let stream = e.mem.alloc(0x4000);
    e.register_double(0x00aa_b100, move |_, _| actions_ret(version));
    let buffer_vtable = vtable(e, &[(0, 0x00aa_b100)]);
    let buffer = object(e, 0x40, buffer_vtable);
    e.mem.set_u32(buffer + 0xc, stream);
    fn put(e: &mut Engine, buffer: u32, bytes: &[u8]) {
        let position = e.mem.u32(buffer + 0xc);
        e.mem.write(position, bytes);
        e.mem.set_u32(buffer + 0xc, position + bytes.len() as u32);
    }
    fn take(e: &mut Engine, buffer: u32, size: u32) -> Vec<u8> {
        let position = e.mem.u32(buffer + 0xc);
        let bytes = e.mem.bytes(position, size);
        e.mem.set_u32(buffer + 0xc, position + size);
        bytes
    }
    e.register_double(0x0086_5e50, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]);
        put(e, a[0], &bytes);
        actions_ret(0)
    });
    e.register_double(0x0086_5df0, |e, a| {
        put(e, a[0], &a[1].to_le_bytes());
        actions_ret(0)
    });
    e.register_double(0x0086_5f20, |e, a| {
        let position = e.mem.u32(a[0] + 0xc);
        put(e, a[0], &0u32.to_le_bytes());
        actions_ret(position)
    });
    e.register_double(0x0086_5ff0, |e, a| {
        e.mem.set_u32(a[2], a[1]);
        actions_ret(0)
    });
    e.register_double(0x0084_e3a0, |e, a| actions_ret(e.mem.u32(a[0] + 0xc)));
    e.register_double(0x0086_4980, |e, a| {
        let bytes = take(e, a[0], a[2]);
        e.mem.write(a[1], &bytes);
        actions_ret(0)
    });
    e.register_double(0x0086_48e0, |e, a| {
        let bytes = take(e, a[0], 4);
        e.mem.write(a[1], &bytes);
        actions_ret(0)
    });
    e.register_double(0x0086_48a0, |e, a| {
        let bytes = take(e, a[0], 4);
        actions_ret(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    });
    e.register_double(0x0086_4a60, |e, a| {
        let bytes = take(e, a[0], 4);
        actions_ret(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    });

    for addr in [0x0083_ce40u32, 0x008d_7270] {
        e.register_double(addr, |e, a| {
            let word = e.mem.u32(a[0]);
            put(e, a[1], &word.to_le_bytes());
            actions_ret(0)
        });
    }
    for addr in [0x008d_73b0u32, 0x008d_7070] {
        e.register_double(addr, |e, a| {
            let word = e.mem.u32(a[0]);
            put(e, a[1], &word.to_le_bytes());
            actions_ret(0)
        });
    }
    for addr in [0x0083_cf40u32, 0x008d_72e0, 0x008d_7420, 0x008d_7140] {
        e.register_double(addr, |e, a| {
            let bytes = take(e, a[1], 4);
            e.mem.write(a[0], &bytes);
            actions_ret(0)
        });
    }
    for addr in [0x0083_c4d0u32, 0x008f_db90, 0x008f_db10, 0x0066_e590] {
        e.register_double(addr, |_, a| actions_ret(a[0]));
    }
    e.register_double(0x0092_8880, |e, a| {
        put(e, a[1], &0xcc_u32.to_le_bytes());
        actions_ret(0)
    });
    actions_stub(e, 0x0092_6a20, 0);
    actions_stub(e, 0x0092_7000, 0);
    actions_stub(e, 0x0084_a810, 0);
    global(e, 0x011d_df38, 0x5555);
    e.register_double(0x0048_39c0, |_, a| actions_ret(a[0]));
    e.register_double(0x00ec_43fb, |_, a| actions_ret(a[0]));
    (buffer, stream)
}

fn buy_world(e: &mut Engine) -> (Ptr<HighProcess>, u32, u32, u32, u32) {
    stub_callees(e);
    let package = object_with_slots(e, PACKAGE_TABLE, &[(0x144, 1)]);
    let p = block(e);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[
            (SLOT_GET_PACKAGE_THAT_IS_RUNNING, package),
            (SLOT_SET_TARGET_FOR_PACKAGE, 0),
            (SLOT_ADD_TO_PROCEDURE_INDEX_RUNNING, 0),
            (SLOT_END_MOVE_MESSAGE, 0),
            (SLOT_SET_TARGET, 0),
            (SLOT_SET_ACTORS_ANIMATION, 0),
        ],
    );
    let actor = object_with_slots(e, ACTOR_TABLE, &[(ACTOR_SLOT_STATE, 0)]);
    let seller = object_with_slots(e, OTHER_TABLE, &[(ACTOR_SLOT_0X17C, 0)]);
    let reference = object_with_slots(e, ACTOR_TABLE, &[(ACTOR_SLOT_IS_ACTOR, 1)]);
    let entry = e.mem.alloc(0x40);
    e.mem.set_u32(entry, reference);
    e.mem.set_u32(entry + 4, 0x9100);
    e.mem.set_u32(entry + ACQUIRE_COUNT, 3);
    e.mem.set_u32(entry + ACQUIRE_ACTION_FLAG, 0x55);
    e.mem.set_u32(p.addr() + LOW_TARGET, seller);
    e.mem.set_u32(p.addr() + LOW_ACQUIRE_OBJECT, entry);
    returning(e, FORM_VALUE, 7);
    returning(e, ACTOR_IS_PATHING_COMPLETE, 1);
    (p, actor, seller, entry, package)
}

fn call_for_help_world(e: &mut Engine) -> (Ptr<HighProcess>, u32, u32, u32, u32) {
    let (p, _actor, _player, _package) = dialogue_world(e);
    stub(
        e,
        &[
            FORM_TYPE_OF,
            WORD_AT_8,
            REFERENCE_GET_INTERIOR,
            CELL_ENUMERATE_AROUND,
            ENUM_REFERENCES_CLOSE_TO_POINT,
            LIST_CLEAR,
            LIST_DELETE,
            ACTOR_IS_ALARMED,
            CANDIDATE_FLAG_579670,
            CANDIDATE_FLAG_493BB0,
            BYTE_AT_2C,
            IS_IN_EVIL_FACTIONS_ONLY,
            REFERENCE_PATHING_CELL,
        ],
    );
    let setting = e.mem.alloc(8);
    e.mem.set_i32(setting, 700);
    returning(e, SETTING_INTEGER_POINTER, setting);
    returning(e, REFERENCE_GET_FORM, 0x4000);
    global_word(e, DATA_HANDLER_GLOBAL, 0x4321);
    returning(e, REFERENCE_PATHING_CELL, 0xcc);
    e.register_double(NODE_ITEM_ADDRESS, |_, a| ret(a[0]));
    e.register_double(NODE_NEXT, |e, a| ret(e.mem.u32(a[0] + 4)));
    let position = e.mem.alloc(16);
    let caller = object_with_slots(e, ACTOR_TABLE, &[(ACTOR_SLOT_POSITION, position)]);
    let candidate = object_with_slots(
        e,
        0x7600_0000,
        &[(ACTOR_SLOT_IS_ACTOR, 1), (ACTOR_SLOT_0X304, 0)],
    );
    let node = e.mem.alloc(8);
    e.mem.set_u32(node, candidate);
    returning(e, PROCESS_LISTS_SEND_ACTORS_YELL_ALARM, node);
    (p, caller, candidate, node, position)
}

fn call_order(e: &Engine) -> Vec<u32> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .skip(1)
        .map(|(a, _)| *a)
        .collect()
}

fn calls(e: &Engine, address: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(a, _)| *a == address)
        .map(|(_, words)| words.clone())
        .collect()
}

fn calls_to(e: &Engine, addr: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(a, _)| *a == addr)
        .map(|(_, args)| args.clone())
        .collect()
}

fn clear_escort_requests(e: &mut Engine, process: u32) {
    for offset in [0x45c, 0x460, 0x464, 0x468] {
        e.mem.set_u32(process + offset, 0);
    }
}

fn combat_entry(e: &mut Engine, target: u32, group: u32, alarm: u8, fleeing: u8) -> u32 {
    let entry = e.mem.alloc(0x14);
    e.mem.set_u32(entry, target);
    e.mem.set_u32(entry + 4, group);
    e.mem.set_u8(entry + 9, alarm);
    e.mem.set_u8(entry + 0xb, fleeing);
    entry
}

fn conversation_world(
    e: &mut Engine,
    created: bool,
) -> (Ptr<HighProcess>, u32, u32, u32, u32, u32) {
    let (p, actor, player, package) = dialogue_world(e);
    returning(e, PACKAGE_TYPE, 0x1c);
    let target_of = object_with_slots(
        e,
        0x7600_0000,
        &[
            (ACTOR_SLOT_STATE, 0),
            (ACTOR_SLOT_IS_ACTOR, 1),
            (ACTOR_SLOT_0X418, 0),
            (ACTOR_SLOT_ADD_PACKAGE, 0),
        ],
    );
    let started_by = object_with_slots(e, 0x7700_0000, &[(ACTOR_SLOT_POSITION, 0)]);
    returning(e, DIALOGUE_TARGET_OF_CONVERSATION, target_of);
    returning(e, DIALOGUE_ACTOR_STARTED_CONVERSATION, started_by);
    e.mem.set_u8(package + 0xbd, created as u8);
    (p, actor, player, package, target_of, started_by)
}

fn default_slots(e: &mut Engine, table: u32) {
    for slot in (0..0x700).step_by(4) {
        on_slot(e, table, slot, |_, _| Ret::default());
    }
}

fn destructor_world(e: &mut Engine, process_of_player: u32) {
    stub(
        e,
        &[
            0x0042_26e0,
            0x005b_5e40,
            0x0096_11e0,
            NI_POINTER_SET,
            0x004d_5850,
            LIST_CLEAR,
            LIST_DELETE,
            OPERATOR_DELETE,
            0x0090_4160,
            0x008f_f1b0,
            0x005c_90d0,
            0x008d_9f70,
            KF_MODEL_POINTER_SET,
            0x006e_bf90,
            NI_POINTER_DESTRUCTOR,
            LIST_DESTRUCTOR,
            VECTOR_DESTRUCT,
            BASE_DESTRUCTOR,
        ],
    );
    list_and_pointer_doubles(e);
    returning(e, ACTOR_PROCESS, process_of_player);
    global_word(e, PLAYER_POINTER, 0x0aaa_0000);
    global_word(e, 0x011c_3f2c, 0x0bbb_0000);
}

fn detection_process(e: &mut Engine, result: u32) -> u32 {
    e.register_double(0x00aa_aa40, move |_, _| actions_ret(result));
    process(e, &[(0x504, 0x00aa_aa40)])
}

fn detection_state_for(e: &mut Engine, actor: u32, level: i32) -> u32 {
    let state = e.mem.alloc(0x24);
    e.mem.set_u32(state, actor);
    e.mem.set_i32(state + 8, level);
    state
}

fn detection_world(e: &mut Engine) -> (Ptr<HighProcess>, u32) {
    stub_callees(e);
    stub(e, &[LIST_CLEAR, SOUND_HANDLE_DESTRUCTOR]);
    settings_doubles(e);
    global_f64(e, ZERO_DOUBLE, 0.0);
    global_f64(e, DETECTION_DISTANCE_LIMIT, 8192.0);
    global_word(e, FADER_MANAGER, 0x4000);
    e.map(DETECTION_ENABLED, 8);
    e.mem.set_u8(DETECTION_ENABLED, 1);
    returning_float(e, FADER_GET_ALPHA, 0.0);
    returning_float(e, DISTANCE_FROM_REFERENCE, 10.0);
    returning(e, HIGH_ACTORS_COUNT, 0);
    let p = block(e);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(SLOT_GET_COMMANDING_ACTOR, 0)],
    );
    let actor = object_with_slots(
        e,
        ACTOR_TABLE,
        &[
            (ACTOR_SLOT_PAUSED_A, 0),
            (ACTOR_SLOT_0X22C, 0),
            (ACTOR_SLOT_IS_ACTOR, 1),
        ],
    );

    global_word(e, PLAYER_POINTER, actor);
    (p, actor)
}

fn dialogue_stubs(e: &mut Engine) {
    stub(
        e,
        &[
            PACKAGE_DIALOGUE_SAY_TO_FLAG,
            PACKAGE_DIALOGUE_TOPIC,
            PACKAGE_DIALOGUE_DO_NOT_CONTROL_TARGET,
            PACKAGE_DIALOGUE_NO_HEADTRACK,
            PACKAGE_FLAG_2000,
            PACKAGE_FLAG_20000,
            MOVE_MODE_RUNNING_ONLY,
            ACTOR_CLEAR_RUN_BITS,
            ACTOR_SET_PATHFINDING_GOAL_REFERENCE,
            ACTOR_LINE_OF_SIGHT,
            ACTOR_IS_ROTATING,
            ACTOR_IS_PATHING,
            ACTOR_IS_PATHING_COMPLETE,
            ACTOR_GET_CURRENT_PATHFINDING_GOAL,
            POINT_SUBTRACT,
            POINT_SQUARED_LENGTH,
            ACTOR_GET_PACKAGE_SET_AS_CURRENT,
            ACTOR_IS_TRYING_TO_ENTER_FURNITURE,
            DIALOGUE_TARGET_OF_CONVERSATION,
            DIALOGUE_ACTOR_STARTED_CONVERSATION,
            REFERENCE_SET_WORD_AT_70,
            PACKAGE_TYPE,
            PACKAGE_TARGET_WORD,
            WORD_AT_8,
            PACKAGE_SECOND_LOCATION,
            PACKAGE_LOCATION_WORD,
            PACKAGE_GET_LOCATION_REFERENCE,
            REFERENCE_IS_FURNITURE,
            REFERENCE_GET_FORM,
            PACKAGE_PROCEDURE_TYPE,
            ACTOR_END_INTERRUPT_PACKAGE,
            ACTOR_SET_MOVE_MODE,
            ACTOR_STOP_MOVING,
            ACTOR_CURRENT_PACKAGE,
            DISTANCE_FROM_REFERENCE,
            PACKAGE_SET_NEVER_RUN,
            GET_TOPIC,
        ],
    );
    global_f32(e, NO_LIMIT_FLOAT, -1.0);
    global_f64(e, ZERO_DOUBLE_VALUE, 0.0);
    global_f32(e, DIALOGUE_DEFAULT_DISTANCE, 120.0);
    global_f32(e, DIALOGUE_DEFAULT_TARGET_DISTANCE, 400.0);
    global_f64(e, DIALOGUE_SQUARED_DISTANCE, 10000.0);
}

fn dialogue_world(e: &mut Engine) -> (Ptr<HighProcess>, u32, u32, u32) {
    dialogue_stubs(e);
    let player = object_with_slots(
        e,
        OTHER_TABLE,
        &[
            (ACTOR_SLOT_IS_MOBILE_OBJECT, 1),
            (ACTOR_SLOT_IS_ACTOR, 1),
            (ACTOR_SLOT_STATE, 0),
            (ACTOR_SLOT_0X418, 0),
            (ACTOR_SLOT_0X22C, 0),
            (ACTOR_SLOT_0X288, 0),
            (ACTOR_SLOT_ADD_PACKAGE, 0),
            (ACTOR_SLOT_POSITION, 0),
        ],
    );
    global_word(e, PLAYER_POINTER, player);
    let package = object_with_slots(
        e,
        PACKAGE_TABLE,
        &[
            (PACKAGE_SLOT_FIND_LOCATION, 1),
            (PACKAGE_SLOT_FIND_SECOND_LOCATION, 1),
            (DIALOGUE_SLOT_REACHED_TARGET, 0),
        ],
    );
    let p = block(e);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[
            (SLOT_GET_PACKAGE_THAT_IS_RUNNING, package),
            (SLOT_SET_TARGET_FOR_PACKAGE, 1),
            (SLOT_IS_TALKING, 0),
            (SLOT_ADD_TO_PROCEDURE_INDEX_RUNNING, 0),
            (SLOT_END_MOVE_MESSAGE, 0),
            (SLOT_PROCESS_ACTIVATE, 0),
            (SLOT_GET_RUN_ONCE_PACKAGE, 0),
            (SLOT_GET_CURRENT_PACKAGE, 0),
            (SLOT_GET_CURRENT_PROCEDURE_INDEX_FOR_DIALOGUE, 0),
            (SLOT_SET_TARGET, 0),
        ],
    );
    let actor = object_with_slots(
        e,
        ACTOR_TABLE,
        &[
            (ACTOR_SLOT_STATE, 0),
            (ACTOR_SLOT_0X418, 0),
            (ACTOR_SLOT_SET_PACKAGE, 0),
            (ACTOR_SLOT_0X288, 0),
            (ACTOR_SLOT_POSITION, 0),
        ],
    );
    let own_process = object_with_slots(
        e,
        0x7500_0000,
        &[
            (SLOT_CLEAR_SCRIPT_HEAD_TRACK_TARGET, 0),
            (SLOT_SET_EXTRA_HEAD_TRACK, 0),
            (SLOT_PROCESS_GREET, 0),
            (SLOT_SET_HEAD_TRACK_TARGET, 0),
            (SLOT_PROCESS_TRAVEL, 0),
            (SLOT_SAVE_PACKAGE_TO_EXTRA_DATA, 0),
            (SLOT_SET_TARGET, 0),
            (SLOT_ADD_TO_PROCEDURE_INDEX_RUNNING, 0),
            (SLOT_GET_RUN_ONCE_PACKAGE, 0),
        ],
    );
    returning(e, ACTOR_PROCESS, own_process);
    returning(e, PACKAGE_TYPE, 7);
    (p, actor, player, package)
}

fn door_world(e: &mut Engine, source: u32) -> (Ptr<HighProcess>, u32) {
    let (p, actor) = phantom_world(e, source);
    returning_float(e, FRAME_TIME, 0.5);
    global_f32(e, DOOR_TIMER_RANDOM_LOW, 0.8);
    global_f32(e, DOOR_TIMER_RANDOM_HIGH, 1.2);
    returning_float(e, RANDOM_FLOAT_RANGE, 1.0);
    (p, actor)
}

fn eat_world(e: &mut Engine) -> (Ptr<HighProcess>, u32, u32) {
    stub_callees(e);
    settings_doubles(e);
    pointer_doubles(e);
    global_f64(e, ZERO_DOUBLE, 0.0);
    let package = object_with_slots(e, PACKAGE_TABLE, &[(PACKAGE_SLOT_0X13C, 0)]);
    let p = block(e);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[
            (SLOT_GET_PACKAGE_THAT_IS_RUNNING, package),
            (SLOT_GET_CURRENT_ACTION_COMPLETE, 1),
            (SLOT_EAT_AFTER, 0),
            (SLOT_SET_PROCEDURE_INDEX_RUNNING, 0),
            (SLOT_ADD_TO_PROCEDURE_INDEX_RUNNING, 0),
        ],
    );
    let actor = object_with_slots(
        e,
        ACTOR_TABLE,
        &[
            (ACTOR_SLOT_STATE, 0),
            (ACTOR_SLOT_0X418, 0),
            (ACTOR_SLOT_0X218, 0),
            (ACTOR_SLOT_0X3D0, 0),
            (ACTOR_SLOT_ANIMATION, 0),
        ],
    );
    (p, actor, package)
}

fn empty_detection_lists(e: &mut Engine, process: u32) {
    let empty = e.mem.alloc(8);
    for offset in [0x264u32, 0x25c, 0x268, 0x26c, 0x260] {
        e.mem.set_u32(process + offset, empty);
    }
}

fn engine(e: &mut Engine) {
    e.call_log.get_or_insert_with(Vec::new);
    e.map(STATE_PLAYER_POINTER, 4);
    e.map(COMBAT_MANAGER_POINTER, 4);
    for (address, value) in [
        (KNOCK_FLOAT, -1.0f32),
        (DEFAULT_TALK_DISTANCE, 200.0),
        (FLEE_REQUEST_FIRST_FLOAT, 20.0),
        (FLEE_REQUEST_SECOND_FLOAT, 300.0),
        (SANDMAN_PACKAGE_FLOAT, 40.0),
    ] {
        e.map(address, 4);
        e.mem.set_f32(address, value);
    }
    e.map(SANDMAN_RANGE, 8);
    e.mem.set_f64(SANDMAN_RANGE, 40.0);
    e.map(SETTINGS_TABLE, 0x2_0000);
    e.map(FRAME_CELL, 8);
    for address in STUBS {
        e.register_double(*address, |_, _| Ret::default());
    }
    e.register_double(LIST_NODE_ITEM, |_, a| word(a[0]));
    e.register_double(WORD_AT_4, |e, a| word(e.mem.u32(a[0] + 4)));
    e.register_double(STATE_WORD_AT_8, |e, a| word(e.mem.u32(a[0] + 8)));
    e.register_double(STATE_NI_POINTER_GET, |e, a| word(e.mem.u32(a[0])));
    e.register_double(STATE_LIST_IS_EMPTY, |e, a| {
        word((e.mem.u32(a[0]) == 0 && e.mem.u32(a[0] + 4) == 0) as u32)
    });
    e.register_double(STATE_LIST_CLEAR, |e, a| {
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, 0);
        Ret::default()
    });
    e.register_double(STATE_LIST_DELETE, |_, _| Ret::default());
    e.register_double(STATE_OPERATOR_DELETE, |_, _| Ret::default());
    e.register_double(SETTING_FLOAT, |e, a| {
        let cell = e.mem.u32(SETTINGS_TABLE + (a[0] & 0x1_ffff));
        assert_ne!(cell, 0, "setting {:08x} not set by the test", a[0]);
        word(cell)
    });
    e.register_double(STATE_FRAME_TIME, |e, _| float(e.mem.f32(FRAME_CELL)));
    e.register_double(EXTRA_DATA_LIST_OF, |_, a| word(a[0] + 0x44));
    e.register_double(SCRIPT_LOCALS, |_, _| word(0x9999));
    e.register_double(0x0054_6930, |e, a| word(e.mem.u32(a[0] + PACKAGE_ON_BEGIN)));
    e.register_double(0x0066_98d0, |e, a| {
        word(e.mem.u32(a[0] + PACKAGE_ON_CHANGE))
    });
    e.register_double(0x006d_ad90, |_, _| word(FRAME_CELL + 4));
    e.register_double(COMPARE_EXCHANGE_LOCK, |_, _| Ret::default());
    e.register_double(DEBUG_CHECK, |_, _| Ret::default());
}

fn escort_carrying_world(e: &mut Engine) -> (Ptr<HighProcess>, u32, u32, u32, u32) {
    let (p, actor, _escorted, package) = escort_run_world(e);
    give_vtable(e, package, PACKAGE_TABLE, &[(0x13c, 1)]);
    returning(e, PACKAGE_LOCATION_WORD, 0x3000);
    let entry = e.mem.alloc(0x10);
    let item = escort_item(e, entry);
    returning(e, ACTOR_PACKAGE_ITEM, item);
    returning(e, EXTRA_DATA_REFERENCE_POINTER, 0x4400);
    returning(e, WORD_AT_0XC, 0x7c00);
    e.register_double(WORD_AT_8, |e, a| ret(e.mem.u32(a[0] + 8)));
    returning(e, PACKAGE_INITIAL_TARGET_COUNT, 4);
    returning(e, PACKAGE_TARGET_GET_OBJECT_TYPE, 3);
    returning(e, REFERENCE_GET_FORM, 0x9999);
    let container = e.mem.alloc(0x10);
    returning(e, PACKAGE_LOCATION_GET_REFERENCE, container);
    returning(e, REFERENCE_HAS_CONTAINER, 1);
    (p, actor, package, item, entry)
}

fn escort_item(e: &mut Engine, entry: u32) -> u32 {
    let node = e.mem.alloc(8);
    e.mem.set_u32(node, entry);
    let item = e.mem.alloc(0x20);
    e.mem.set_u32(item, node);
    e.mem.set_u32(item + 8, 42);
    item
}

fn escort_message_world(
    e: &mut Engine,
    mine_length: f64,
    theirs_length: f64,
) -> (Ptr<HighProcess>, u32, u32, u32, u32) {
    let w = escort_world(e);
    let p = w.0.addr();
    e.mem.set_u32(p + 0x45c, 0x100);
    e.mem.set_u32(p + 0x460, 0x200);
    let my_queue = object_with_slots(e, ESCORT_QUEUE_TABLE, &[(0x10, 1), (4, 0)]);
    let other_queue = object_with_slots(e, ESCORT_OTHER_QUEUE_TABLE, &[(0x10, 1)]);
    e.mem.set_u32(p + 0x464, my_queue);
    e.mem.set_u32(p + 0x468, other_queue);
    let mut made = 0;
    e.register_double(ACTOR_PATHING_MESSAGE_CONSTRUCTOR, move |e, a| {
        let solution = if made == 0 {
            ESCORT_SOLUTION_MINE
        } else {
            ESCORT_SOLUTION_THEIRS
        };
        made += 1;
        e.mem.set_u32(a[0] + 4, solution);
        Ret::default()
    });
    e.register_double(PATHING_SOLUTION_LENGTH, move |_, a| Ret {
        st0: if a[0] == ESCORT_SOLUTION_MINE {
            mine_length
        } else {
            theirs_length
        },
        ..Ret::default()
    });
    w
}

fn escort_run_world(e: &mut Engine) -> (Ptr<HighProcess>, u32, u32, u32) {
    let (p, actor, escorted, _location, _flag) = escort_world(e);
    let package = object_with_slots(e, PACKAGE_TABLE, &[(0x13c, 0)]);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[
            (0x27c, package),
            (0x8c, 0),
            (0x288, 0),
            (0x294, 0),
            (0x284, 0),
            (0x660, 0),
            (0x118, 0),
            (0x24, 0),
            (0x120, 0),
            (0x34c, 0),
            (0x350, 0),
            (0x12c, 0),
            (0x22c, 0),
        ],
    );
    give_vtable(
        e,
        actor,
        ACTOR_TABLE,
        &[
            (0x1e4, 0),
            (0x214, 0),
            (0x218, 0),
            (0x21c, 0),
            (0x418, 0),
            (0x3cc, 0),
            (0x100, 1),
        ],
    );
    give_vtable(e, escorted, OTHER_TABLE, &[(0x100, 1)]);
    e.mem.set_u32(p.addr() + 0x40, 0);
    returning(e, ACTOR_PACKAGE_ITEM, 0);
    returning(e, WORD_AT_0XC, 0);
    returning(e, REFERENCE_HOLDS_OBJECT, 0);
    returning(e, ACTOR_IS_PATHING_COMPLETE, 1);
    returning(e, PACKAGE_TYPE, 0);
    returning(e, PACKAGE_GET_IS_CREATED, 0);
    returning(e, PACKAGE_TARGET_WORD, 0);
    returning(e, PACKAGE_TARGET_GET_TYPE, 1);
    returning(e, REFERENCE_FLAG_800, 0);
    returning(e, REFERENCE_FLAG_20, 0);
    returning(e, REFERENCE_EXTRA_DATA, 0x3300);
    returning(e, EXTRA_DATA_REFERENCE_POINTER, 0);
    returning(e, ACTOR_IS_PLAYING_LOWER_BODY_SPECIAL_IDLE, 0);
    returning(e, PACKAGE_LOCATION_WORD, 0);
    returning(e, PACKAGE_LOCATION_WORLD, 0x111);
    returning(e, PACKAGE_LOCATION_CELL, 0x222);
    returning(e, ACTOR_CURRENT_PACKAGE, 0);
    returning(e, PACKAGE_IS_INTERRUPT, 0);
    returning_float(e, PACKAGE_RADIUS_ACTOR_TO_LOCATION, 12.5);
    returning(e, PROCESS_IS_CURRENT_WEAPON_GRENADE, 0);
    returning(e, PACKAGE_TEST_67A480, 0);
    returning(e, ANIMATION_SPECIAL_IDLE_DONE_PLAYING, 1);
    e.register_double(PACKAGE_LOCATION_COORD, |e, a| {
        e.mem.set_u32(a[1], 0x333);
        ret(a[1])
    });
    e.register_double(ACTOR_PROCESS, |_, _| ret(0));
    stub(
        e,
        &[
            ACTOR_CLEAR_LOOK_AT_TARGET,
            PACKAGE_SET_NEVER_RUN,
            ANIMATION_SPECIAL_IDLE_FREE,
            ITEM_DELETE,
            ACTOR_BUILD_REQUEST,
            ACTOR_SET_PATHFINDING_GOAL_REQUEST,
            PATHING_REQUEST_DESTRUCTOR,
            FIND_SPECIAL_IDLE_TO_PLAY,
            ACTOR_END_MOVEMENT,
            ACTOR_PUT_IN_CONTAINER,
            NPC_FORM_EQUIP,
            CREATURE_INIT_DEFAULT_WORN,
            ACQUIRE_OBJECT_DELETE,
            PATHING_LOCATION_FROM_COORD,
        ],
    );
    global_f32(e, NO_LIMIT_FLOAT, -1.0);
    (p, actor, escorted, package)
}

fn escort_with_escorted_actor(
    e: &mut Engine,
    p: Ptr<HighProcess>,
    escorted: u32,
    player_is_escorted: bool,
) -> u32 {
    e.mem.set_u32(p.addr() + 0x40, escorted);
    let target_process =
        object_with_slots(e, TARGET_PROCESS_TABLE, &[(0x22c, 0x9c00), (0x27c, 0x9b00)]);
    e.register_double(ACTOR_PROCESS, move |_, a| {
        ret(if a[0] == escorted { target_process } else { 0 })
    });
    returning(e, PACKAGE_TYPE, 1);
    if player_is_escorted {
        global_word(e, PLAYER_POINTER, escorted);
    }
    target_process
}

fn escort_world(e: &mut Engine) -> (Ptr<HighProcess>, u32, u32, u32, u32) {
    let p = block(e);
    give_vtable(e, p.addr(), PROCESS_TABLE, &[(0x27c, 0x5000)]);
    let me_position = e.mem.alloc(0x10);
    let other_position = e.mem.alloc(0x10);
    let me = object_with_slots(e, ACTOR_TABLE, &[(0x1f4, me_position)]);
    let escorted = object_with_slots(e, OTHER_TABLE, &[(0x1f4, other_position)]);
    let location = e.mem.alloc(0x40);
    let flag = e.mem.alloc(0x10);
    e.mem.set_u32(p.addr() + 0x40, 0x1234);
    global_word(e, PLAYER_POINTER, 0x9999);
    returning(e, PACKAGE_ESCORT_FOLLOW_DISTANCE, 300);
    returning(e, REFERENCE_PATHING_CELL, 0x9000);
    returning(e, CELL_FLAG_TEST, 1);

    e.register_double(SETTING_VALUE, |_, a| ret(a[0] + 0x1000));
    global_f32(e, ESCORT_SETTING_BASE_RADIUS + 0x1000, 400.0);
    global_f32(e, ESCORT_SETTING_RADIUS_SCALE + 0x1000, 2.0);
    global_f32(e, ESCORT_SETTING_PATHING_EXTRA + 0x1000, 100.0);
    global_f64(e, ESCORT_FLAG_FACTOR, 0.5);
    returning(e, ACTOR_IS_PATHING, 0);
    stub(e, &[POINT_DIFFERENCE]);
    returning_float(e, POINT_SQUARED_LENGTH, 1.0e6);
    stub(
        e,
        &[
            PATHING_LOCATION_GET_CELL,
            PATHING_LOCATION_GET_WORLDSPACE,
            PATHING_LOCATION_FROM_ACTOR,
            PATHING_LOCATION_DESTRUCTOR,
            ACTOR_PATHING_MESSAGE_DESTRUCTOR,
            PATHING_REQUEST_CONSTRUCTOR,
            PATHING_REQUEST_SET_ACTOR,
            PATHING_REQUEST_SET_GOAL,
            PATH_MANAGER_BUILD_PATH,
            0x0090_5580,
            0x0049_68b0,
        ],
    );
    list_and_pointer_doubles(e);
    e.register_double(PATHING_REQUEST_CONSTRUCTOR, |_, a| ret(a[0]));
    e.register_double(OPERATOR_NEW, |e, a| ret(e.mem.alloc(a[0])));
    e.register_double(NI_POINTER_SET, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register_double(QUEUE_POINTER_SET, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    let copy: AbiFn = |e, a| {
        let value = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], value);
        ret(a[0])
    };
    e.register_double(QUEUE_POINTER_COPY, copy);
    e.register_double(REQUEST_POINTER_COPY, copy);
    returning(e, PATH_MANAGER_INSTANCE, 0x5555);
    (p, me, escorted, location, flag)
}

fn fade_constants(e: &mut Engine) {
    actions_global_f64(e, 0x0101_2060, 0.0);
    actions_global_f64(e, 0x0101_2070, 1.0);
}

fn fill_list(e: &mut Engine, head: u32, items: &[u32]) {
    let mut node = head;
    for (index, item) in items.iter().enumerate() {
        e.mem.set_u32(node, *item);
        if index + 1 < items.len() {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        } else {
            e.mem.set_u32(node + 4, 0);
        }
    }
    if items.is_empty() {
        e.mem.set_u32(head, 0);
        e.mem.set_u32(head + 4, 0);
    }
}

fn fill_saved_fields(e: &mut Engine, this: u32) {
    for offset in (0x290..0x460).step_by(4) {
        e.mem.set_u32(this + offset, 0x0100_0000 + offset);
    }

    for offset in [
        0x2c6u32, 0x2dc, 0x32c, 0x340, 0x349, 0x374, 0x375, 0x3a0, 0x3a8, 0x3b8, 0x420,
    ] {
        e.mem.set_u8(this + offset, 1);
    }
}

fn flee_main_world(e: &mut Engine) -> (Ptr<HighProcess>, u32, u32) {
    stub_callees(e);
    settings_doubles(e);
    pointer_doubles(e);
    global_f64(e, ZERO_DOUBLE, 0.0);
    global_f64(e, FLEE_TIME_FACTOR, 2.0);
    global_f64(e, FLEE_TIME_LIMIT, 10.0);
    global_word(e, PLAYER_POINTER, 0x1234);
    let package = 0x5500;
    let p = block(e);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[
            (SLOT_GET_PACKAGE_THAT_IS_RUNNING, package),
            (SLOT_ADD_TO_PROCEDURE_INDEX_RUNNING, 0),
            (SLOT_END_MOVE_MESSAGE, 0),
        ],
    );
    let actor = object_with_slots(
        e,
        ACTOR_TABLE,
        &[
            (ACTOR_SLOT_0X428, 0),
            (ACTOR_SLOT_0X358, 0),
            (ACTOR_SLOT_ANIMATION, 0),
        ],
    );
    returning(e, PACKAGE_TYPE, 0x16);
    returning_float(e, FRAME_TIME, 0.5);
    (p, actor, package)
}

fn flee_world(e: &mut Engine) -> (Ptr<HighProcess>, u32) {
    let p = block(e);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[
            (0x27c, FLEE_PACKAGE),
            (0x8c, 0),
            (0x90, 0),
            (0x12c, 0),
            (0x128, 0),
            (0x514, 0),
            (0x288, 0),
            (0x294, 0),
            (0x118, 0),
            (0x44, 0),
            (0x24, 0),
        ],
    );
    let actor = object_with_slots(e, ACTOR_TABLE, &[(0x358, 0), (0x410, 0), (0x1e4, 0)]);
    returning(e, PACKAGE_TARGET_WORD, FLEE_PACKAGE_TARGET);
    returning(e, PACKAGE_TARGET_GET_REFERENCE, 0x7000);
    returning(e, WORD_AT_8, 50);
    returning(e, PACKAGE_DISTANCE_FOR_ACTOR, 80);
    returning(e, PACKAGE_TYPE, 0x16);
    returning(e, ACTOR_IS_PATHING_COMPLETE, 0);
    returning(e, ANIMATION_SPECIAL_IDLE_DONE_PLAYING, 0);
    returning(e, PACKAGE_FLAG_4, 0);
    returning(e, PACKAGE_FLAG_2, 0);
    returning_float(e, DISTANCE_FROM_REFERENCE, 0.0);
    stub(e, &[FLEE_PACKAGE_ADD_AVOIDED_REF]);
    global_f32(e, NO_LIMIT_FLOAT, -1.0);
    (p, actor)
}

fn float(value: f32) -> Ret {
    Ret {
        st0: value as f64,
        ..Ret::default()
    }
}

fn float_settings(e: &mut Engine, settings: &[(u32, f32)]) {
    let table: Vec<(u32, u32)> = settings
        .iter()
        .map(|(addr, value)| {
            let cell = e.mem.alloc(4);
            e.mem.set_f32(cell, *value);
            (*addr, cell)
        })
        .collect();
    e.register_double(0x0040_3e20, move |_, a| {
        actions_ret(
            table
                .iter()
                .find(|(addr, _)| *addr == a[0])
                .map_or(0, |(_, cell)| *cell),
        )
    });
}

fn float_slot(e: &mut Engine, table: u32, slot: u32, value: f64) {
    let target = slot_target(table, slot);
    e.map(table, 0x900);
    e.mem.set_u32(table + slot, target);
    returning_float(e, target, value);
}

fn follow_main_world(e: &mut Engine) -> (Ptr<HighProcess>, u32, u32) {
    stub_callees(e);
    settings_doubles(e);
    global_f64(e, ZERO_DOUBLE, 0.0);
    let package = object_with_slots(e, PACKAGE_TABLE, &[(PACKAGE_SLOT_0X13C, 0)]);
    let p = block(e);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[
            (SLOT_GET_PACKAGE_THAT_IS_RUNNING, package),
            (SLOT_SET_TARGET_FOR_PACKAGE, 0),
            (SLOT_ADD_TO_PROCEDURE_INDEX_RUNNING, 0),
            (SLOT_SET_TARGET, 0),
            (SLOT_SET_PROCEDURE_INDEX_RUNNING, 0),
            (SLOT_END_MOVE_MESSAGE, 0),
        ],
    );
    let actor = object_with_slots(
        e,
        ACTOR_TABLE,
        &[
            (ACTOR_SLOT_0X428, 0),
            (ACTOR_SLOT_STATE, 0),
            (ACTOR_SLOT_0X418, 0),
        ],
    );
    global_word(e, PLAYER_POINTER, 0x1234);
    (p, actor, package)
}

fn follow_world(
    e: &mut Engine,
    target_type: u32,
    followers: Vec<u32>,
) -> (Ptr<HighProcess>, u32, u32, u32, u32) {
    let package = e.mem.alloc(0x100);
    let escort = e.mem.alloc(0x100);
    let p = block(e);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[
            (0x27c, package),
            (0x274, escort),
            (0x20c, 0),
            (0x294, 0),
            (0x288, 0),
            (0xc8, 0),
        ],
    );
    let set_target = slot_target(PROCESS_TABLE, 0x12c);
    e.mem.set_u32(PROCESS_TABLE + 0x12c, set_target);
    e.register_double(set_target, |e, a| {
        e.mem.set_u32(a[0] + 0x40, a[1]);
        Ret::default()
    });
    let data = e.mem.alloc(0x40);
    returning(e, 0x0067_1d10, data);
    returning(e, 0x0051_9b00, target_type);
    returning(e, 0x0068_0050, 0x4040);
    returning(e, 0x005f_65d0, 0);
    returning(e, 0x0044_ddc0, 2);
    returning(e, 0x009f_0a80, 0);
    let mut queue = followers.into_iter();
    e.register_double(0x0067_80e0, move |_, _| ret(queue.next().unwrap_or(0)));
    returning(e, ACTOR_IS_PATHING_COMPLETE, 0);
    stub(e, &[0x009f_0a20]);
    returning_float(e, 0x0086_7da0, 10.0);
    returning_float(e, 0x0062_1b00, f64::from(9.9_f32));
    returning_float(e, 0x0040_8840, 0.1);
    global_f64(e, 0x0107_0c80, 0.15);
    global_word(e, PLAYER_POINTER, 0x0aaa_0000);
    let actor = 0x00a0_0000u32;
    (p, actor, package, escort, data)
}

fn follower(e: &mut Engine, base: u32, is_actor: u32, wait: f64) -> u32 {
    let table = vtable(
        e,
        &[
            (0x25c, base),
            (0x100, base + 4),
            (0x2b4, base + 8),
            (0x22c, base + 12),
            (0x2b0, base + 16),
            (0x2b8, base + 20),
        ],
    );
    actions_stub(e, base, 0);
    actions_stub(e, base + 4, is_actor);
    stub_float(e, base + 8, wait);
    actions_stub(e, base + 12, 0);
    actions_stub(e, base + 16, 0);
    actions_stub(e, base + 20, 0);
    object(e, 0x40, table)
}

fn followers_scene(e: &mut Engine, followers: &[u32]) -> (u32, u32) {
    actions_list_doubles(e);
    fade_constants(e);
    global(e, 0x011d_ea3c, 0);
    let leader = e.mem.alloc(0x100);
    let extra = 0x7100u32;
    e.register_double(0x005d_43c0, move |_, _| actions_ret(extra));
    let data = e.mem.alloc(0x20);
    let list = make_list(e, followers);
    e.mem.set_u32(data + 0xc, list);
    e.register_double(0x0042_2700, move |_, _| actions_ret(data));

    e.register_double(0x0090_5820, |e, a| {
        let item = e.mem.u32(a[1]);
        let list = a[0];
        if e.mem.u32(list) == 0 {
            e.mem.set_u32(list, item);
        } else {
            let mut last = list;
            while e.mem.u32(last + 4) != 0 {
                last = e.mem.u32(last + 4);
            }
            let node = e.mem.alloc(8);
            e.mem.set_u32(node, item);
            e.mem.set_u32(last + 4, node);
        }
        actions_ret(0)
    });
    for addr in [
        0x0042_2690,
        0x0042_2720,
        0x0047_02f0,
        0x0043_7bd0,
        0x0069_3d50,
    ] {
        actions_stub(e, addr, 0);
    }
    actions_stub(e, 0x0071_7e50, 0x9000);
    actions_stub(e, 0x005b_e5c0, 8);
    stub_float(e, 0x0084_d030, 2.0);
    stub_float(e, 0x0086_7da0, 10.0);
    actions_stub(e, 0x008d_8520, 0x9200);
    global(e, 0x0108_4838, 3600.0f32.to_bits());
    actions_global_f64(e, 0x0102_90b0, 0.25);
    (leader, data)
}

fn force_greet_world(e: &mut Engine, action: i16) -> (Ptr<HighProcess>, u32, u32) {
    let player = object_with_slots(e, ACTOR_TABLE, &[(0x214, 0)]);
    global_word(e, PLAYER_POINTER, player);
    global_f64(e, 0x0107_3828, 0.875);
    e.map(0x011e_07a9, 8);
    returning(e, 0x0052_5430, 0);
    returning(e, 0x0088_c600, 1);
    returning(e, 0x0093_44a0, 0);
    returning(e, PACKAGE_TYPE, 0);
    returning(e, 0x008d_6f30, 0x55);
    let object = e.mem.alloc(0x40);
    e.mem.set_f32(object + 8, 0.5);
    returning(e, 0x0043_6aa0, object);
    returning_float(e, 0x0088_5560, 0.5);
    let p = block(e);
    e.mem.set_i16(p.addr() + 0x2ec, action);
    let other = e.mem.alloc(0x40);
    (p, other, player)
}

fn give_vtable(e: &mut Engine, object: u32, table: u32, slots: &[(u32, u32)]) {
    e.map(table, 0x900);
    for &(slot, value) in slots {
        let target = slot_target(table, slot);
        e.mem.set_u32(table + slot, target);
        returning(e, target, value);
    }
    e.mem.set_u32(object, table);
}

fn global(e: &mut Engine, addr: u32, value: u32) {
    e.map(addr, 4);
    e.mem.set_u32(addr, value);
}

fn global_f32(e: &mut Engine, addr: u32, value: f32) {
    e.map(addr, 8);
    e.mem.set_f32(addr, value);
}

fn global_f64(e: &mut Engine, addr: u32, value: f64) {
    e.map(addr, 8);
    e.mem.set_f64(addr, value);
}

fn global_word(e: &mut Engine, addr: u32, value: u32) {
    e.map(addr, 8);
    e.mem.set_u32(addr, value);
}

fn guard_setup(e: &mut Engine, mode: u32) -> (u32, u32, u32) {
    e.call_log.get_or_insert_with(Vec::new);
    let process_table = vtable(
        e,
        &[
            (0x20c, 0x00aa_f20c),
            (0x270, 0x00aa_f270),
            (0x284, 0x00aa_f284),
            (0x27c, 0x00aa_f27c),
            (0x128, 0x00aa_f128),
            (0x12c, 0x00aa_f12c),
            (0x35c, 0x00aa_f35c),
            (0x34c, 0x00aa_f34c),
            (0x350, 0x00aa_f350),
            (0x7f8, 0x00aa_f7f8),
            (0x644, 0x00aa_f644),
            (0x654, 0x00aa_f654),
        ],
    );
    let proc = object(e, 0x500, process_table);
    for slot in [
        0x00aa_f20c,
        0x00aa_f270,
        0x00aa_f284,
        0x00aa_f12c,
        0x00aa_f35c,
        0x00aa_f350,
        0x00aa_f7f8,
        0x00aa_f644,
        0x00aa_f654,
    ] {
        actions_stub(e, slot, 0);
    }
    actions_stub(e, 0x00aa_f34c, 0x77);
    let package_table = vtable(e, &[(0x13c, 0x00aa_f13c)]);
    let package = object(e, 0x80, package_table);
    actions_stub(e, 0x00aa_f27c, package);
    actions_stub(e, 0x00aa_f13c, 1);
    let actor_table = vtable(
        e,
        &[
            (0x214, 0x00aa_f214),
            (0x4b4, 0x00aa_f4b4),
            (0x418, 0x00aa_f418),
            (0x1f4, 0x00aa_f1f4),
        ],
    );
    let actor = object(e, 0x200, actor_table);
    actions_stub(e, 0x00aa_f214, 0);
    actions_stub(e, 0x00aa_f4b4, 0);
    actions_stub(e, 0x00aa_f418, 0);
    let state = e.mem.alloc(0x40);
    e.mem.set_u32(state + 4, mode);
    actions_stub(e, 0x008d_0430, state);
    e.register_double(0x0072_6070, |e, a| actions_ret(e.mem.u32(a[0] + 4)));
    actions_stub(e, 0x0067_59e0, 0);
    actions_stub(e, 0x005d_43c0, 0x8800);
    actions_stub(e, 0x0041_c8d0, 0);
    actions_stub(e, 0x00aa_f128, actor);
    actions_stub(e, 0x0041_ca90, 1);
    actions_stub(e, 0x0055_b980, 0);
    actions_stub(e, 0x0067_1d10, 0);
    actions_stub(e, 0x0067_a7e0, 0);
    actions_stub(e, 0x008b_3d30, 0);
    actions_stub(e, 0x0044_ddc0, 0);
    actions_stub(e, 0x0067_8670, 0);
    actions_stub(e, 0x008b_3bb0, 0);
    actions_stub(e, 0x008b_3b90, 0);
    actions_stub(e, 0x006e_cd40, 0);
    put_float(e, 0x0101_8f5c, 5.0);
    put_float(e, 0x0101_2054, -1.0);
    stub_float(e, 0x0057_23b0, 100.0);
    (proc, actor, state)
}

fn idle_setup(e: &mut Engine, mode: u32) -> (u32, u32, u32) {
    let process_table = vtable(
        e,
        &[
            (0x12c, 0x00aa_f12c),
            (0x8c, 0x00aa_f08c),
            (0x294, 0x00aa_f294),
            (0x288, 0x00aa_f288),
            (0x27c, 0x00aa_f27c),
            (0x34c, 0x00aa_f34c),
            (0x350, 0x00aa_f350),
            (0x660, 0x00aa_f660),
            (0x44, 0x00aa_f044),
        ],
    );
    let proc = object(e, 0x500, process_table);
    for slot in [
        0x00aa_f12c,
        0x00aa_f08c,
        0x00aa_f294,
        0x00aa_f288,
        0x00aa_f660,
        0x00aa_f044,
        0x00aa_f350,
    ] {
        actions_stub(e, slot, 0);
    }
    actions_stub(e, 0x00aa_f27c, 0x5100);
    actions_stub(e, 0x00aa_f34c, 0x77);
    let position = e.mem.alloc(12);
    let target_table = vtable(e, &[(0x1f4, 0x00aa_f1f4)]);
    let target = object(e, 0x200, target_table);
    actions_stub(e, 0x00aa_f1f4, position);
    let owner = e.mem.alloc(0x10);
    let actor_table = vtable(
        e,
        &[
            (0x1f4, 0x00aa_f1f4),
            (0x214, 0x00aa_f214),
            (0x1e4, 0x00aa_f1e4),
            (0x234, 0x00aa_f234),
        ],
    );
    let actor = object(e, 0x200, actor_table);
    actions_stub(e, 0x00aa_f214, 0);
    actions_stub(e, 0x00aa_f1e4, owner);
    actions_stub(e, 0x00aa_f234, 0);
    let marker_form = e.mem.alloc(0x40);
    actions_stub(e, 0x007a_f430, marker_form);
    actions_stub(e, 0x0047_9e80, mode);
    actions_stub(e, 0x0040_1170, 0x30);
    actions_stub(e, 0x0091_5ef0, 0);
    actions_stub(e, 0x008b_3bd0, 0);
    put_float(e, 0x0101_e6ec, 64.0);
    put_float(e, 0x0101_6410, 100.0);
    put_float(e, 0x0101_7b78, 10.0);
    put_float(e, 0x0103_0ff0, 0.75);
    put_float(e, 0x0101_2054, -1.0);
    put_double(e, 0x0101_ffa0, 0.1);
    actions_stub(e, 0x0043_9ef0, 0);
    e.mem.set_u32(proc + 0x40, target);
    (proc, actor, target)
}

fn init_scene(e: &mut Engine, version: u32) -> (u32, u32, u32) {
    actions_list_doubles(e);
    for addr in [
        0x0092_78d0,
        0x0056_4db0,
        0x0083_d0d0,
        0x008d_74a0,
        0x008d_7220,
        0x008d_7340,
        0x008d_6f10,
        0x008e_5730,
        0x008c_6eb0,
    ] {
        actions_stub(e, addr, 0);
    }
    e.register_double(0x0048_39c0, |_, a| actions_ret(a[0]));
    e.register_double(0x00ec_43fb, |_, a| {
        actions_ret(if a[0] == 0x66 { 0 } else { a[0] })
    });
    e.register_double(0x0072_6c60, |e, a| {
        let item = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], item);
        actions_ret(0)
    });
    global(e, 0x011d_ea3c, 0x5000);
    let node_3d = e.mem.alloc(8);
    let actor = slots_object(e, 0x40, &[(0x1d0, 0x00aa_c000, node_3d)]);
    let buffer = slots_object(
        e,
        8,
        &[(0, 0x00aa_c010, version), (0xc, 0x00aa_c020, actor)],
    );
    let this = e.mem.alloc(0x500);
    (this, buffer, actor)
}

fn initiate_setup(e: &mut Engine) -> (u32, u32, u32) {
    let player = e.mem.alloc(0x10);
    global(e, 0x011d_ea3c, player);
    put_double(e, 0x0101_2060, 0.0);
    put_double(e, 0x0101_db88, 1.0);
    e.map(0x011f_1221, 4);
    e.mem.set_u8(0x011f_1221, 0);
    actions_stub(e, 0x0096_9860, 0);
    actions_stub(e, 0x008d_efe0, 0);
    actions_stub(e, 0x0088_4480, 1);
    actions_stub(e, 0x0057_9670, 0);
    actions_stub(e, 0x008a_78f0, 0);
    actions_stub(e, 0x0089_3190, 1);
    actions_stub(e, 0x0088_1510, 0);
    let other_process_table = vtable(e, &[(0x1f8, 0x00aa_f1f8)]);
    let other_process = object(e, 0x500, other_process_table);
    actions_stub(e, 0x00aa_f1f8, 1);
    actions_stub(e, 0x008d_8520, other_process);
    let other_table = vtable(e, &[(0x1d0, 0x00aa_f1d0)]);
    let other = object(e, 0x200, other_table);
    actions_stub(e, 0x00aa_f1d0, 0x6001);
    let actor = e.mem.alloc(0x200);
    let table = vtable(e, &[(0x27c, 0x00aa_f27c), (0x504, 0x00aa_f504)]);
    let proc = object(e, 0x500, table);
    actions_stub(e, 0x00aa_f27c, 0x6002);
    let state = e.mem.alloc(0x40);
    actions_stub(e, 0x00aa_f504, state);
    stub_float(e, 0x0043_5e00, 0.5);
    (proc, actor, other)
}

fn inline_list(e: &mut Engine, head: u32, items: &[u32]) {
    if let Some((first, rest)) = items.split_first() {
        e.mem.set_u32(head, *first);
        let next = if rest.is_empty() {
            0
        } else {
            make_list(e, rest)
        };
        e.mem.set_u32(head + 4, next);
    }
}

fn int_settings(e: &mut Engine, settings: &[(u32, i32)]) {
    let table: Vec<(u32, u32)> = settings
        .iter()
        .map(|(addr, value)| {
            let cell = e.mem.alloc(4);
            e.mem.set_i32(cell, *value);
            (*addr, cell)
        })
        .collect();
    e.register_double(0x0043_d4d0, move |_, a| {
        actions_ret(
            table
                .iter()
                .find(|(addr, _)| *addr == a[0])
                .map_or(0, |(_, cell)| *cell),
        )
    });
}

fn intruder_setup(e: &mut Engine) -> (u32, u32, u32, u32) {
    let (proc, actor, state) = guard_setup(e, 1);
    e.register_double(0x0068_15c0, |_, a| actions_ret(a[0]));
    actions_stub(e, 0x0082_56d0, 0);
    let candidate_table = vtable(
        e,
        &[
            (0x22c, 0x00aa_f22c),
            (0x2e8, 0x00aa_f2e8),
            (0x230, 0x00aa_f230),
            (0x234, 0x00aa_f234),
            (0x1f4, 0x00aa_f1f4),
        ],
    );
    let candidate = object(e, 0x200, candidate_table);
    for slot in [0x00aa_f22c, 0x00aa_f2e8, 0x00aa_f230, 0x00aa_f234] {
        actions_stub(e, slot, 0);
    }
    let position = e.mem.alloc(12);
    e.mem.set_f32(position, 1.0);
    e.mem.set_f32(position + 4, 2.0);
    e.mem.set_f32(position + 8, 3.0);
    actions_stub(e, 0x00aa_f1f4, position);
    let entry = e.mem.alloc(0x10);
    e.mem.set_u32(entry, candidate);
    e.mem.set_u32(entry + 8, 5);
    let node = e.mem.alloc(8);
    e.mem.set_u32(node, entry);
    e.mem.set_u32(proc + 0x25c, node);
    actions_stub(e, 0x0067_a7e0, 1);
    actions_stub(e, 0x0044_ddc0, 10);
    let their_process = e.mem.alloc(0x40);
    actions_stub(e, 0x008d_8520, their_process);
    actions_stub(e, 0x0045_cd60, 0);
    actions_stub(e, 0x0043_7bd0, 0);
    actions_stub(e, 0x0043_9ef0, 0);
    stub_float(e, 0x004a_7290, 4.0);
    actions_stub(e, 0x0056_7790, 0);
    actions_stub(e, 0x008b_06d0, 1);
    actions_stub(e, 0x008b_b520, 0);
    actions_stub(e, 0x009f_2970, 0);
    actions_stub(e, 0x0061_a2d0, 0x9001);
    let table = vtable(e, &[(0x294, 0x00aa_f294), (0x2a4, 0x00aa_f2a4)]);
    let _ = table;
    (proc, actor, state, candidate)
}

fn list_and_pointer_doubles(e: &mut Engine) {
    e.register_double(NODE_ITEM_ADDRESS, |_, a| ret(a[0]));
    e.register_double(NODE_NEXT, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register_double(NI_POINTER_GET, |e, a| ret(e.mem.u32(a[0])));
}

fn list_doubles(e: &mut Engine) {
    e.register_double(NODE_ITEM_ADDRESS, |_, a| ret(a[0]));
    e.register_double(NODE_NEXT, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register_double(LIST_IS_EMPTY, |e, a| {
        ret(u32::from(e.mem.u32(a[0]) == 0 && e.mem.u32(a[0] + 4) == 0))
    });
    e.register_double(LIST_COUNT, |e, a| {
        let mut node = a[0];
        let mut count = 0;
        while node != 0 && e.mem.u32(node) != 0 {
            count += 1;
            node = e.mem.u32(node + 4);
        }
        ret(count)
    });

    e.register_double(LIST_REMOVE_ITEM, |e, a| {
        let next = e.mem.u32(a[0] + 4);
        if next != 0 {
            let item = e.mem.u32(next);
            let after = e.mem.u32(next + 4);
            e.mem.set_u32(a[0], item);
            e.mem.set_u32(a[0] + 4, after);
        } else {
            e.mem.set_u32(a[0], 0);
        }
        Ret::default()
    });
}

fn list_items(e: &Engine, list: u32) -> Vec<u32> {
    let mut items = Vec::new();
    let mut node = list;
    while node != 0 && e.mem.u32(node) != 0 {
        items.push(e.mem.u32(node));
        node = e.mem.u32(node + 4);
    }
    items
}

fn location_into_buffer(e: &mut Engine, addr: u32, point: [f32; 3]) {
    e.register_double(addr, move |e, a| {
        for (i, value) in point.iter().enumerate() {
            e.mem.set_f32(a[1] + 4 * i as u32, *value);
        }
        ret(a[1])
    });
}

fn make_list(e: &mut Engine, items: &[u32]) -> u32 {
    let mut next = 0;
    for item in items.iter().rev() {
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, *item);
        e.mem.set_u32(node + 4, next);
        next = node;
    }
    if next == 0 {
        next = e.mem.alloc(8);
    }
    next
}

fn next_frame(e: &mut Engine, size: u32) -> u32 {
    e.next_stack_local(size)
}

fn object(e: &mut Engine, size: u32, vtable: u32) -> u32 {
    let block = e.mem.alloc(size);
    e.mem.set_u32(block, vtable);
    block
}

fn object_with_slots(e: &mut Engine, table: u32, slots: &[(u32, u32)]) -> u32 {
    let object = e.mem.alloc(0x800);
    give_vtable(e, object, table, slots);
    object
}

fn observe_world(e: &mut Engine) -> (Ptr<HighProcess>, u32, u32) {
    let package = e.mem.alloc(0x100);
    let p = block(e);
    give_vtable(e, p.addr(), PROCESS_TABLE, &[(0x27c, package), (0x350, 0)]);
    let position = e.mem.alloc(0x10);
    let actor = object_with_slots(
        e,
        ACTOR_TABLE,
        &[(0x410, 0), (0x1f4, position), (0x21c, 0), (0x218, 0)],
    );
    e.map(SUB_TABLE, 0x100);
    e.mem.set_u32(actor + 0xa4, SUB_TABLE);
    let live = SUB_TABLE + 0x10_0000 + 8;
    e.mem.set_u32(SUB_TABLE + 8, live);
    returning(e, live, 1);
    e.map(THREATS, 0x100);
    e.mem.set_u32(THREATS, 0x1111);
    e.mem.set_u32(THREATS + 4, 0x2222);
    returning(e, PACKAGE_TYPE, 0x18);
    returning(e, 0x008d_0300, 0);
    returning(e, 0x0044_ddc0, 0);
    e.register_double(0x006a_7ad0, |_, a| ret(THREATS + 4 * a[1]));
    returning(e, ACTOR_CURRENT_PACKAGE, 0x5000);
    returning(e, RT_DYNAMIC_CAST, 0);
    returning(e, 0x009f_7fe0, 0);
    e.register_double(0x009f_8300, |_, a| ret(a[1]));
    returning_float(e, 0x0057_2380, 30.0);
    returning(e, 0x008d_6f30, 0);
    returning(e, 0x0042_5fd0, 0);
    e.register_double(SETTING_VALUE, |_, a| ret(a[0] + SETTING_OFFSET));
    returning(e, ACTOR_IS_PATHING_COMPLETE, 1);
    returning(e, 0x0082_5c00, 100_000);
    returning(e, 0x004f_b070, 0);
    returning(e, 0x006d_ce10, 0x7777);
    returning_float(e, 0x0050_7e10, 5.0);
    returning(e, 0x009f_8570, 3);
    returning(e, 0x008b_b630, 1);
    returning(e, 0x0089_4d60, 0);
    returning(e, 0x009d_e2b0, 1);
    stub(
        e,
        &[
            0x008c_1c00,
            0x008c_1cb0,
            0x009f_8660,
            0x0088_1680,
            0x009f_1310,
            0x009f_8020,
            0x009f_7f20,
            0x009f_7d70,
            0x008a_c890,
            0x006e_5510,
            0x006e_29f0,
            0x0041_81e0,
            0x006e_2b50,
            0x004f_f7e0,
            0x006d_3b00,
            0x006d_61e0,
            0x0089_4cc0,
            ACTOR_SET_MOVE_MODE,
            0x006e_55e0,
            0x008b_3b90,
            0x006d_cce0,
        ],
    );
    global_word(e, 0x011f_1958, 0x0c00_0000);
    global_f64(e, 0x0102_e430, 128.0);
    global_f32(e, 0x0101_e6ec, 64.0);
    global_f64(e, 0x0102_40c0, 64.0);
    global_f32(e, 0x0101_2054, -1.0);
    (p, actor, package)
}

fn on_slot(
    e: &mut Engine,
    table: u32,
    slot: u32,
    f: impl FnMut(&mut Engine, &[u32]) -> Ret + 'static,
) {
    e.map(table, 0x1000);
    e.mem.set_u32(table + slot, vt_fn(table, slot));
    e.register_double(vt_fn(table, slot), f);
}

fn one_hour_world(e: &mut Engine) -> (Ptr<HighProcess>, u32, u32, u32) {
    let (p, actor, player, package) = dialogue_world(e);
    stub(
        e,
        &[
            PACKAGE_FLAG_10000,
            PLAYER_KNOWS_ACTOR,
            PLAYER_ACTOR_COUNT,
            PACKAGE_SET_FLAG_10000,
            REFERENCE_FLAG_20,
            REFERENCE_FLAG_800,
            PACKAGE_GET_IS_CREATED,
            PACKAGE_FLAG_200,
            PACKAGE_FLAG_1,
            CELL_ACTOR_CHECK,
            ACTOR_LINE_OF_SIGHT,
            PACKAGE_RADIUS_ACTOR_TO_REF_TARGET,
            PACKAGE_LOCATION_WORLD,
            PACKAGE_LOCATION_CELL,
            PACKAGE_LOCATION_COORD,
            PACKAGE_LOCATION_TYPE,
            REFERENCE_LINKED_DOOR_EXTRA,
            LINKED_DOOR_TELEPORT_POSITION,
            PROCESS_MOVEMENT_DONE,
            MOBILE_GET_CURRENT_PROCESS_TYPE,
            PLAYER_IS_SLEEPING_OR_RESTING,
            PLAYER_SET_SLEEP_STATE,
            ACTOR_SET_PATHFINDING_GOAL,
            ACTOR_IS_PATHING,
            POINT_DIFFERENCE,
            POINT_LENGTH_FLOAT,
            ACQUIRE_OBJECT_DELETE,
            REFERENCE_ACTIVATE,
            PACKAGE_LIST_AT_38,
            PACKAGE_PROCEDURE_TYPE,
            REFERENCE_PATHING_CELL,
            REFERENCE_GET_WORLD_SPACE,
            PACKAGE_LOCATION_WORD,
            GET_CELL_FROM_WORLD_COORD,
            CLOSE_POINT_REQUEST_CONSTRUCTOR,
            CLOSE_POINT_REQUEST_DESTRUCTOR,
            PATHING_LOCATION_NEW,
            CLOSE_POINT_SET_LOCATION,
            CLOSE_POINT_SET_LIMIT,
            CLOSE_POINT_SET_RADIUS,
            CLOSE_POINT_SUBMIT,
            PATHING_LOCATION_DESTRUCTOR,
            INTERFACE_GET_TARGET_REFERENCE,
            SPRINTF_FUNCTION,
            CONSOLE_PRINT,
            REFERENCE_NAME,
            PACKAGE_DISTANCE_FOR_ACTOR,
        ],
    );
    e.register_double(NODE_NEXT, |e, a| ret(e.mem.u32(a[0] + 4)));
    let setting = e.mem.alloc(8);
    e.mem.set_i32(setting, 3);
    returning(e, SETTING_INTEGER_POINTER, setting);
    global_f32(e, NO_LIMIT_FLOAT, -1.0);
    global_f32(e, WANDER_LIMIT_FLOAT, 32.0);
    global_f32(e, WANDER_GOAL_RADIUS_FAR, 100.0);
    global_word(e, DATA_HANDLER_GLOBAL, 0x4321);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[
            (SLOT_SET_TARGET_ACTIVATED, 0),
            (SLOT_PROCESS_GET_UP_ONE_HOUR, 0),
            (SLOT_CLEAR_CURRENT_PACKAGE, 0),
            (SLOT_CHECK_FOR_NEW_PACKAGE, 0),
            (SLOT_GET_CURRENT_PACKAGE, 0),
            (SLOT_ENTER_COMBAT, 0),
            (SLOT_SET_TARGET, 0),
        ],
    );
    give_vtable(
        e,
        package,
        PACKAGE_TABLE,
        &[(PACKAGE_SLOT_0X148, 1), (PACKAGE_SLOT_0X144, 1)],
    );
    let position = e.mem.alloc(16);
    give_vtable(
        e,
        actor,
        ACTOR_TABLE,
        &[(ACTOR_SLOT_STATE, 0), (ACTOR_SLOT_POSITION, position)],
    );
    (p, actor, player, package)
}

fn pair_scene(e: &mut Engine) -> PairScene {
    actions_list_doubles(e);
    fade_constants(e);
    for addr in [
        0x0070_5cf0,
        0x0082_5c00,
        0x0049_3bb0,
        0x0044_0da0,
        0x008b_8e90,
        0x0088_1510,
        0x0067_a770,
        0x0043_7bd0,
        0x005a_4320,
        0x008a_c6f0,
        0x0099_2530,
        0x0095_3c20,
        0x0098_65b0,
        0x008a_ce90,
        0x0047_d740,
        0x0059_f610,
        0x0040_30b0,
        0x008a_78f0,
        0x0043_9ef0,
        0x0043_6aa0,
    ] {
        actions_stub(e, addr, 0);
    }
    actions_stub(e, 0x0041_81e0, 0x6000);
    actions_stub(e, 0x0058_db10, 0x7777);

    actions_stub(e, 0x008b_0970, 1);
    actions_stub(e, 0x008b_06d0, 0);
    stub_float(e, 0x008a_cbe0, 2.0);
    stub_float(e, 0x0047_eeb0, 0.5);
    stub_float(e, 0x004a_7290, 0.0);
    float_settings(e, &[(0x011c_d45c, 10.0), (0x011c_df10, 5.0)]);
    int_settings(e, &[(0x011c_f414, 3)]);
    global(e, 0x011d_ea3c, 0x5000);
    global(e, 0x011f_1958, 0x5500);
    global(e, 0x0101_2054, (-1.0f32).to_bits());
    let other = slots_object(
        e,
        0x100,
        &[
            (0x100, 0x00aa_d000, 1),
            (0x3f8, 0x00aa_d010, 0x8100),
            (0x218, 0x00aa_d020, 0),
            (0x274, 0x00aa_d030, 0),
            (0x42c, 0x00aa_d040, 0),
            (0x37c, 0x00aa_d050, 0),
            (0x22c, 0x00aa_d060, 0),
            (0x428, 0x00aa_d070, 0),
        ],
    );
    let actor = slots_object(
        e,
        0x100,
        &[
            (0x100, 0x00aa_d0d0, 1),
            (0x3f8, 0x00aa_d080, 0x8200),
            (0x21c, 0x00aa_d090, 0),
            (0x304, 0x00aa_d0a0, 0),
        ],
    );

    let interface = vtable(e, &[(8, 0x00aa_d0b0)]);
    actions_stub(e, 0x00aa_d0b0, 0);
    e.mem.set_u32(actor + 0xa4, interface);
    let state = detection_state_for(e, other, 20);
    let process = slots_object(e, 0x500, &[(0x504, 0x00aa_d0c0, state)]);

    actions_stub(e, 0x008d_8520, process);
    PairScene {
        process,
        actor,
        other,
        state,
    }
}

fn phantom_world(e: &mut Engine, source: u32) -> (Ptr<HighProcess>, u32) {
    stub_callees(e);
    settings_doubles(e);
    pointer_doubles(e);
    global_f64(e, ZERO_DOUBLE, 0.0);
    let p = block(e);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(SLOT_GET_CHARACTER_CONTROLLER, 0)],
    );
    let actor_process = object_with_slots(
        e,
        TARGET_PROCESS_TABLE,
        &[(PROCESS_SLOT_SHAPE_SOURCE, source)],
    );
    let actor = object_with_slots(
        e,
        ACTOR_TABLE,
        &[
            (ACTOR_SLOT_POSITION, 0),
            (ACTOR_SLOT_NODE_FOR_FOLLOW, 0x4400),
        ],
    );
    e.mem.set_u32(actor + ACTOR_PROCESS_WORD, actor_process);
    (p, actor)
}

fn point_arithmetic(e: &mut Engine) {
    e.register_double(POINT_DIFFERENCE, |e, a| {
        for i in 0..3 {
            let value = e.mem.f32(a[0] + i * 4) - e.mem.f32(a[2] + i * 4);
            e.mem.set_f32(a[1] + i * 4, value);
        }
        ret(a[1])
    });
    e.register_double(POINT_SQUARED_LENGTH, |e, a| {
        let mut sum = 0.0f64;
        for i in 0..3 {
            let value = f64::from(e.mem.f32(a[0] + i * 4));
            sum += value * value;
        }
        Ret {
            st0: sum,
            ..Ret::default()
        }
    });
    e.register_double(FLOAT_SQUARE_ROOT, |_, a| Ret {
        st0: f64::from(f32::from_bits(a[0])).sqrt(),
        ..Ret::default()
    });
}

fn point_reader(
    e: &mut Engine,
    addr: u32,
    index: usize,
) -> std::rc::Rc<std::cell::RefCell<Vec<[f32; 3]>>> {
    let seen = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let log = std::rc::Rc::clone(&seen);
    e.register_double(addr, move |e, a| {
        let point = a[index];
        log.borrow_mut()
            .push([e.mem.f32(point), e.mem.f32(point + 4), e.mem.f32(point + 8)]);
        Ret::default()
    });
    seen
}

fn pointer_doubles(e: &mut Engine) {
    e.register_double(NI_POINTER_GET, |e, a| ret(e.mem.u32(a[0])));
    e.register_double(NI_POINTER_SET, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
}

fn procedure_table(e: &mut Engine, kind: u32, selectors: &[u32]) {
    e.map(0x011a_3ff0, 0x100);
    let row = e.mem.alloc(4 * selectors.len() as u32 + 4);
    for (index, selector) in selectors.iter().enumerate() {
        e.mem.set_u32(row + 4 * index as u32, *selector);
    }
    e.mem.set_u32(0x011a_3ff0 + 4 * kind, row);
}

fn process(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let table = vtable(e, slots);
    object(e, 0x500, table)
}

fn process_activate_world(e: &mut Engine) -> (Ptr<HighProcess>, u32, u32, u32, u32) {
    let (p, actor, player, package) = one_hour_world(e);
    stub(
        e,
        &[
            REFERENCE_EXTRA_DATA,
            EXTRA_GET_PACKAGE,
            ACTOR_FLEE_ARRIVAL_CHECK,
            REFERENCE_ROTATION_ADDRESS,
            ACTOR_REQUEST_ROTATE,
            ACTOR_REQUEST_TURN_TO,
            PROCESS_ALIGN_TO_FURNITURE,
            PROCESS_CLEAR_FURNITURE_MARKER,
            REFERENCE_GET_MARKER_USED,
            REFERENCE_GET_CLOSEST_FREE_MARKER,
            FURNITURE_MARKER_HEADING,
            ACTOR_SET_PATHFINDING_GOAL_WITH_HEADING,
            ANIMATION_SPECIAL_IDLE_DONE_PLAYING,
            FIND_SPECIAL_IDLE_TO_PLAY,
            PACKAGE_ONCE_PER_DAY,
            CALENDAR_GET_DAY,
            PROCEDURE_GET_COUNT,
            ACTOR_MOVE_MODE_HAS_SPEED,
            ACTOR_CREATURE_LIKE,
            PROCESS_IS_CURRENT_WEAPON_GRENADE,
            PROCESS_IS_CURRENT_WEAPON_MINE,
            PROCESS_GET_FORCE_NEXT_UPDATE,
            ACTOR_DISTANCE_TO_POINT,
            PACKAGE_TARGET_REFERENCE_WORD,
            PACKAGE_FLAG_4,
        ],
    );
    e.register_double(CALENDAR_GET_HOUR, |_, _| Ret {
        st0: 13.0,
        ..Ret::default()
    });
    e.register_double(FLOAT_MINIMUM, |_, a| Ret {
        st0: f64::from(f32::from_bits(a[0]).min(f32::from_bits(a[1]))),
        ..Ret::default()
    });
    returning(e, PACKAGE_TYPE, 0);
    returning(e, ACTOR_SET_PATHFINDING_GOAL, 1);
    returning_float(e, FADER_GET_ALPHA, 0.0);
    returning_float(e, FRAME_TIME, 0.25);
    global_word(e, FADER_MANAGER, 0x4000);
    global_word(e, FORM_WORD_A, 0x5551);
    global_word(e, FORM_WORD_B, 0x5552);
    global_f64(e, ACTIVATE_PLAYER_FAR_DISTANCE, 800.0);
    global_f64(e, ACTIVATE_PACKAGE_FAR_DISTANCE, 600.0);
    global_f32(e, ACTIVATE_GOAL_RADIUS, 5.0);
    global_f32(e, ACTIVATE_MARKER_RADIUS, 20.0);
    global_f64(e, WANDER_RADIUS_FACTOR, 0.75);
    let setting = e.mem.alloc(8);
    e.mem.set_f32(setting, 10.0);
    returning(e, SETTING_VALUE, setting);

    let procedures = e.mem.alloc(16);
    e.mem.set_u32(procedures, 0x36);
    e.map(0x011a_3ff0, 0x40);
    e.mem.set_u32(0x011a_3ff0, procedures);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[
            (SLOT_GET_SIT_SLEEP_STATE, 0),
            (SLOT_GET_RUN_ONCE_PACKAGE, 0),
            (SLOT_GET_TALKING_TO_PC, 0),
            (SLOT_FREE_UP_SPECIAL_IDLE, 0),
            (SLOT_SET_ACTION_HEAD_TRACK_TARGET, 0),
            (SLOT_CLEAR_ACTION_HEAD_TRACK, 0),
            (SLOT_SET_CURRENT_ACTION_COMPLETE, 0),
            (SLOT_CAN_FORCE_GREET, 1),
            (SLOT_GET_CURRENT_PROCEDURE_INDEX, 0),
            (SLOT_SET_TARGET_ACTIVATED, 0),
        ],
    );
    let position = e.mem.alloc(16);
    e.mem.set_f32(position, 8.0);
    give_vtable(
        e,
        actor,
        ACTOR_TABLE,
        &[
            (ACTOR_SLOT_STATE, 0),
            (ACTOR_SLOT_POSITION, position),
            (ACTOR_SLOT_ANIMATION, 0),
            (ACTOR_SLOT_0X418, 0),
            (ACTOR_SLOT_0X218, 0),
            (ACTOR_SLOT_0X28C, 0),
        ],
    );
    let target_position = e.mem.alloc(16);
    e.mem.set_f32(target_position, 24.0);
    let target = object_with_slots(
        e,
        0x7600_0000,
        &[
            (ACTOR_SLOT_0X22C, 0),
            (ACTOR_SLOT_IS_ACTOR, 0),
            (ACTOR_SLOT_IS_MOBILE_OBJECT, 0),
            (ACTOR_SLOT_POSITION, target_position),
            (ACTOR_SLOT_STATE, 0),
            (ACTOR_SLOT_0X218, 0),
        ],
    );
    e.mem.set_u32(p.addr() + 0x40, target);
    (p, actor, player, package, target)
}

fn process_dialogue_world(e: &mut Engine) -> (Ptr<HighProcess>, u32, u32, u32, u32) {
    let (p, actor, _player, package, target_of, started_by) = conversation_world(e, false);
    stub(
        e,
        &[
            REFERENCE_EXTRA_DATA,
            EXTRA_GET_PACKAGE,
            EXTRA_SET_PACKAGE_ACTION_COMPLETE,
            REFERENCE_BYTE_AT_81,
            DIALOGUE_CONVERSATION,
            REFERENCE_WORD_AT_6C,
            FORM_WORD_AT_90,
            CONVERSATION_CONSTRUCTOR,
            DIALOGUE_SET_CONVERSATION,
            PACKAGE_FLAG_100000,
            ACTOR_MOVE_MODE_BITS_30,
            ACTOR_REQUEST_TURN_TO,
            Z_ANGLE_FROM_VECTOR,
            SOUND_HANDLE_IS_VALID,
            DIALOGUE_PACKAGE_SPEAK,
            PROCESS_WORD_AT_28,
            POINT_DIFFERENCE,
            ANGLE_DIFFERENCE,
            FLOAT_ABSOLUTE_FOR_LOD,
            SOUND_HANDLE_DESTRUCTOR,
        ],
    );
    let setting = e.mem.alloc(8);
    e.mem.set_i32(setting, 90);
    returning(e, SETTING_INTEGER_POINTER, setting);
    global_f64(e, PI_DOUBLE, std::f64::consts::PI);
    global_f64(e, DEGREES_TO_RADIANS, 0.017_453_292_384_743_69);
    global_f64(e, ZERO_DOUBLE_VALUE, 0.0);

    returning(e, DIALOGUE_CONVERSATION, 0x5151);
    returning(e, PACKAGE_FLAG_100000, 1);
    returning(e, ACTOR_PROCESS, 0x7c00_0000);
    give_vtable(
        e,
        actor,
        ACTOR_TABLE,
        &[(ACTOR_SLOT_GET_LAST_SPEAKING_EMOTION, 0)],
    );
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[
            (SLOT_GET_CURRENT_ACTION_COMPLETE_DIALOGUE, 0),
            (SLOT_GET_SOUND_HANDLE, 0),
            (SLOT_GET_GREETING_TIMER, 0),
        ],
    );
    (p, actor, package, target_of, started_by)
}

fn push_scene(e: &mut Engine, free_node: u32) {
    e.register_double(0x006e_cd60, move |e, a| {
        if free_node == 0 {
            return word(0);
        }
        e.mem.set_u32(a[1], free_node);
        word(1)
    });
    quiet(e, &[0x0090_5b00]);
}

fn put_double(e: &mut Engine, addr: u32, value: f64) {
    e.map(addr, 8);
    e.mem.set_f64(addr, value);
}

fn put_float(e: &mut Engine, addr: u32, value: f32) {
    global(e, addr, value.to_bits());
}

fn put_point(e: &mut Engine, address: u32, x: f32, y: f32, z: f32) {
    e.mem.set_f32(address, x);
    e.mem.set_f32(address + 4, y);
    e.mem.set_f32(address + 8, z);
}

fn put_setting(e: &mut Engine, object: u32, value: f32) {
    e.map(object, 8);
    e.mem.set_f32(object + 4, value);
    e.register_double(0x0040_3e20, |_, a| actions_ret(a[0] + 4));
}

fn quiet(e: &mut Engine, addresses: &[u32]) {
    for address in addresses {
        e.register_double(*address, |_, _| Ret::default());
    }
}

fn random_offset_world(e: &mut Engine, values: Vec<f64>) {
    let mut next = 0;
    e.register_double(RANDOM_FLOAT, move |_, _| {
        let value = values[next];
        next += 1;
        Ret {
            st0: value,
            ..Ret::default()
        }
    });
    e.register_double(POINT_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u32(a[0] + 4, a[2]);
        e.mem.set_u32(a[0] + 8, a[3]);
        ret(a[0])
    });
    stub(e, &[POINT_UNITIZE]);
    e.register_double(POINT_SCALE, |e, a| {
        let factor = f32::from_bits(a[2]);
        for i in 0..3 {
            let value = e.mem.f32(a[0] + i * 4) * factor;
            e.mem.set_f32(a[1] + i * 4, value);
        }
        ret(a[1])
    });
    e.register_double(POINT_SUM, |e, a| {
        for i in 0..3 {
            let value = e.mem.f32(a[0] + i * 4) + e.mem.f32(a[2] + i * 4);
            e.mem.set_f32(a[1] + i * 4, value);
        }
        ret(a[1])
    });
}

fn react_scene(e: &mut Engine) -> (u32, u32, u32) {
    actions_list_doubles(e);
    fade_constants(e);
    for addr in [
        0x008b_0970,
        0x008b_06d0,
        0x008a_78f0,
        0x008a_61b0,
        0x0049_3bb0,
    ] {
        actions_stub(e, addr, 0);
    }
    stub_float(e, 0x0057_23b0, 50.0);
    float_settings(e, &[(0x011c_dfe4, 100.0)]);
    global(e, 0x011d_ea3c, 0x5000);
    let process = e.mem.alloc(0x500);
    let b = slots_object(
        e,
        0x40,
        &[
            (0x42c, 0x00aa_c0e0, 0x6000),
            (0x428, 0x00aa_c0f0, 0x6100),
            (0x3f8, 0x00aa_c100, 0x6200),
        ],
    );
    (process, 0xa1, b)
}

fn ret(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn ret_float(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

fn returning(e: &mut Engine, addr: u32, value: u32) {
    e.register_double(addr, move |_, _| ret(value));
}

fn returning_float(e: &mut Engine, addr: u32, value: f64) {
    e.register_double(addr, move |_, _| Ret {
        st0: value,
        ..Ret::default()
    });
}

fn sandman_close(e: &mut Engine) -> (Scene, u32, u32, u32) {
    let (s, victim, victim_process, actor_process) = victim_scene(e);
    e.register_double(0x0057_2380, |_, _| float(10.0));
    e.register_double(STATE_FLOAT_TO_INT, |_, _| word(10));
    (s, victim, victim_process, actor_process)
}

fn scene(e: &mut Engine) -> Scene {
    engine(e);
    let process = e.mem.alloc(0x500);
    let actor = e.mem.alloc(0x400);
    let player = e.mem.alloc(0x400);
    state_vtable(e, process, PROCESS_VT);
    state_vtable(e, actor, ACTOR_VT);
    default_slots(e, PROCESS_VT);
    default_slots(e, ACTOR_VT);
    e.mem.set_u32(STATE_PLAYER_POINTER, player);
    Scene {
        process,
        actor,
        player,
    }
}

fn set_form_fields(e: &mut Engine, this: u32, offsets: &[u32]) -> Vec<u32> {
    let mut ids = Vec::new();
    for (index, offset) in offsets.iter().enumerate() {
        let form = e.mem.alloc(0x20);
        let id = 0x00ff_0000 + index as u32;
        e.mem.set_u32(form + 0xc, id);
        e.mem.set_u32(this + offset, form);
        ids.push(id);
    }
    ids
}

fn settings_doubles(e: &mut Engine) {
    let float = e.mem.alloc(16);
    e.mem.set_f32(float, 4.0);
    let integer = e.mem.alloc(16);
    e.mem.set_u32(integer, 2);
    returning(e, SETTING_VALUE, float);
    returning(e, SETTING_VALUE_ADDRESS, integer);
}

fn sleep_world(e: &mut Engine) -> (Ptr<HighProcess>, u32) {
    let p = block(e);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[
            (0x27c, 0x5000),
            (0x4bc, 0),
            (0x12c, 0),
            (0x7c8, 0),
            (0x118, 0),
            (0x294, 0),
            (0x288, 0),
            (0x84, 0),
        ],
    );
    let actor = object_with_slots(e, ACTOR_TABLE, &[(0x214, 1), (0x218, 1), (0x418, 0)]);
    for furniture in [SLEEP_FURNITURE_A, SLEEP_FURNITURE_B] {
        e.map(furniture, 0x40);
    }
    list_doubles(e);
    stub(
        e,
        &[
            ACTOR_GET_OUT_OF_FURNITURE_QUICK,
            PROCESS_CLEAR_FURNITURE_MARKER,
            PROCESS_FIND_BED_CHAIRS,
            FURNITURE_GATE_RELEASE,
            LIST_CLEAR,
        ],
    );
    returning(e, FURNITURE_GATE_CHECK, 1);

    e.register_double(REFERENCE_HAS_FREE_MARKER, |e, a| {
        ret(e.mem.u32(a[0] + 0x10))
    });
    e.register_double(REFERENCE_GET_OWNER, |e, a| ret(e.mem.u32(a[0] + 0x14)));
    returning(e, RANDOM_NUMBER, 5);
    returning(e, PROCESS_WANTS_TO_FINISH_SLEEP, 0);
    returning(e, ACTOR_GET_FACE_ANIMATION_DATA, 0);
    global_word(e, FURNITURE_TIME_GLOBAL, 100);
    global_f32(e, SLEEP_ACQUIRE_TIMER_VALUE, 20.0);
    (p, actor)
}

fn slot_calls(e: &Engine, table: u32, slot: u32) -> Vec<Vec<u32>> {
    calls(e, vt_fn(table, slot))
}

fn slot_ret(e: &mut Engine, table: u32, slot: u32, value: u32) {
    on_slot(e, table, slot, move |_, _| word(value));
}

fn slot_target(table: u32, slot: u32) -> u32 {
    table + 0x10_0000 + slot
}

fn slots_object(e: &mut Engine, size: u32, slots: &[(u32, u32, u32)]) -> u32 {
    let pairs: Vec<(u32, u32)> = slots
        .iter()
        .map(|(offset, target, _)| (*offset, *target))
        .collect();
    for (_, target, eax) in slots {
        actions_stub(e, *target, *eax);
    }
    let table = vtable(e, &pairs);
    object(e, size, table)
}

fn state_fill_list(e: &mut Engine, head: u32, items: &[u32]) {
    let mut node = head;
    for (i, item) in items.iter().enumerate() {
        e.mem.set_u32(node, *item);
        if i + 1 < items.len() {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
}

fn state_put_setting(e: &mut Engine, setting: u32, value: f32) {
    let cell = e.mem.alloc(4);
    e.mem.set_f32(cell, value);
    e.mem.set_u32(SETTINGS_TABLE + (setting & 0x1_ffff), cell);
}

fn state_vtable(e: &mut Engine, object: u32, table: u32) {
    e.map(table, 0x1000);
    e.mem.set_u32(object, table);
}

fn step_world(e: &mut Engine) -> (Ptr<HighProcess>, u32, u32, u32) {
    let package = e.mem.alloc(0x100);
    e.mem.set_f32(package + 0x80, 1.0);
    let p = block(e);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(0x27c, package), (0x8c, 0), (0x288, 0), (0x2a4, 0)],
    );
    let target = object_with_slots(e, OTHER_TABLE, &[(0x100, 1), (0x448, 1)]);
    e.mem.set_u32(p.addr() + 0x40, target);
    let actor = object_with_slots(e, ACTOR_TABLE, &[(0x424, 0)]);
    returning(e, PACKAGE_TYPE, 0x17);
    returning(e, 0x008b_06d0, 0);
    returning(e, 0x0088_1680, 0);
    returning_float(e, 0x0064_4790, 1.0);
    returning(e, 0x0054_6a40, 0x9100);
    returning(e, 0x008d_6f30, 0x9000);
    returning(e, 0x008b_ff30, 0);
    returning(e, GET_TOPIC, 0x8000);
    returning(e, 0x009f_94d0, 0);
    e.register_double(SETTING_VALUE, |_, a| ret(a[0] + SETTING_OFFSET));
    global_f32(e, 0x011c_d2c4 + SETTING_OFFSET, 2.5);
    global_f64(e, 0x0101_2060, 0.0);
    global_word(e, PLAYER_POINTER, 0x0aaa_0000);
    (p, actor, target, package)
}

fn stream_doubles(e: &mut Engine, version: u32, blocks: bool) -> (u32, u32) {
    let tes = e.mem.alloc(0x100);
    let stream = e.mem.alloc(0x2000);
    e.mem.set_u32(tes + 0x14, stream);
    global(e, 0x011d_e45c, tes);
    e.register_double(0x0082_5c00, |e, a| actions_ret(e.mem.u32(a[0] + 0x14)));
    e.register_double(0x0086_2110, move |_, _| actions_ret(u32::from(blocks)));
    e.register_double(0x008d_f040, move |_, _| actions_ret(version));
    e.register_double(0x0084_e3a0, |e, a| actions_ret(e.mem.u32(a[0] + 0xc)));
    for addr in [0x0085_79b0u32, 0x0085_7a10] {
        e.register_double(addr, |e, a| {
            let position = e.mem.u32(a[0] + 0x14);
            for byte in 0..a[2] {
                let value = e.mem.u8(a[1] + byte);
                e.mem.set_u8(position + byte, value);
            }
            e.mem.set_u32(a[0] + 0x14, position + a[2]);
            actions_ret(0)
        });
    }
    for addr in [0x0085_79e0u32, 0x0085_7aa0] {
        e.register_double(addr, |e, a| {
            let position = e.mem.u32(a[0] + 0x14);
            for byte in 0..a[2] {
                let value = e.mem.u8(position + byte);
                e.mem.set_u8(a[1] + byte, value);
            }
            e.mem.set_u32(a[0] + 0x14, position + a[2]);
            actions_ret(0)
        });
    }

    let flag = e.mem.alloc(4);
    e.register_double(0x0040_8d60, move |_, _| actions_ret(flag));
    e.register_double(0x005b_5e40, |_, _| actions_ret(0));
    e.register_double(0x0040_fbe0, |_, _| actions_ret(0));
    actions_stub(e, 0x004f_d3e0, 0);
    actions_stub(e, 0x004f_d3c0, 0);
    (tes, stream)
}

fn stub(e: &mut Engine, addrs: &[u32]) {
    for &addr in addrs {
        e.register_double(addr, |_, _| Ret::default());
    }
}

fn stub_callees(e: &mut Engine) {
    let callees: &[u32] = &[
        0x0040_1170,
        0x0040_19d0,
        0x0040_30b0,
        0x0040_4010,
        0x0040_77c0,
        0x0040_8840,
        0x0040_8860,
        0x0040_ebd0,
        0x0041_3f40,
        0x0041_6870,
        0x0041_81e0,
        0x0041_9700,
        0x0041_c8d0,
        0x0042_16f0,
        0x0042_5fd0,
        0x0042_f420,
        0x0042_fa40,
        0x0042_fb00,
        0x0043_0830,
        0x0043_5dd0,
        0x0043_7dd0,
        0x0043_7df0,
        0x0043_7e50,
        0x0043_9180,
        0x0043_9e90,
        0x0043_9ef0,
        0x0043_b230,
        0x0043_c490,
        0x0043_d4d0,
        0x0044_0d80,
        0x0044_0da0,
        0x0044_1110,
        0x0044_1b00,
        0x0044_59e0,
        0x0044_b130,
        0x0044_ddc0,
        0x0045_43c0,
        0x0045_7990,
        0x0045_8620,
        0x0045_8b20,
        0x0045_8b50,
        0x0045_af00,
        0x0045_bad0,
        0x0045_bb20,
        0x0045_c670,
        0x0045_cd60,
        0x0046_1130,
        0x0046_f280,
        0x0047_6a80,
        0x0047_6b70,
        0x0047_6c00,
        0x0047_7ba0,
        0x0047_d0b0,
        0x0047_f600,
        0x0048_7f50,
        0x0048_e8a0,
        0x0049_02f0,
        0x0049_38e0,
        0x0049_3bb0,
        0x0049_85f0,
        0x0049_8910,
        0x004a_0c10,
        0x004a_0c90,
        0x004a_39f0,
        0x004a_3a20,
        0x004a_3e00,
        0x004a_7290,
        0x004a_e6a0,
        0x004a_e750,
        0x004b_4e50,
        0x004f_0140,
        0x004f_d400,
        0x004f_f7e0,
        0x0050_0940,
        0x0050_0a20,
        0x0050_7610,
        0x0050_8070,
        0x0051_9b00,
        0x0053_d280,
        0x0054_6ca0,
        0x0055_2470,
        0x0055_8310,
        0x0055_9a40,
        0x0055_b980,
        0x0055_d310,
        0x0055_d520,
        0x0056_4db0,
        0x0056_6950,
        0x0056_7400,
        0x0056_7790,
        0x0056_8260,
        0x0056_8e50,
        0x0056_8fa0,
        0x0056_9160,
        0x0056_df20,
        0x0056_e090,
        0x0056_e2d0,
        0x0056_e690,
        0x0056_e810,
        0x0056_ea90,
        0x0056_f930,
        0x0057_2380,
        0x0057_2500,
        0x0057_3170,
        0x0057_4900,
        0x0057_5450,
        0x0057_5d70,
        0x0057_6260,
        0x0057_85e0,
        0x0057_9670,
        0x0057_b0a0,
        0x0057_bd60,
        0x0058_db10,
        0x0059_5c80,
        0x0059_bb30,
        0x0059_ce80,
        0x005a_2030,
        0x005a_3740,
        0x005a_c750,
        0x005a_e380,
        0x005a_e3d0,
        0x005b_5e40,
        0x005b_e5c0,
        0x005c_0880,
        0x005c_3420,
        0x005c_5420,
        0x005d_43c0,
        0x005e_3fc0,
        0x005f_9e00,
        0x0060_0900,
        0x0060_47c0,
        0x0060_8d80,
        0x0062_3150,
        0x0062_c250,
        0x0062_d310,
        0x0062_d350,
        0x0062_d4b0,
        0x0062_e150,
        0x0063_c8a0,
        0x0064_2bc0,
        0x0064_3f20,
        0x0064_3f90,
        0x0064_3fa0,
        0x0064_3ff0,
        0x0064_65f0,
        0x0066_29f0,
        0x0066_ef20,
        0x0067_1d10,
        0x0067_2930,
        0x0067_2f20,
        0x0067_4d40,
        0x0067_4e70,
        0x0067_57e0,
        0x0067_5830,
        0x0067_58a0,
        0x0067_5a50,
        0x0067_5c20,
        0x0067_5de0,
        0x0067_6140,
        0x0067_6280,
        0x0067_84c0,
        0x0067_8610,
        0x0067_8670,
        0x0067_87e0,
        0x0067_8ca0,
        0x0067_9ba0,
        0x0067_a480,
        0x0067_efd0,
        0x0067_f390,
        0x0067_f3e0,
        0x0068_0020,
        0x0068_0050,
        0x0068_0080,
        0x0068_ef70,
        0x0069_3d50,
        0x0069_3d70,
        0x0069_ad00,
        0x006c_a4e0,
        0x006d_1bc0,
        0x006d_3b00,
        0x006d_61e0,
        0x006d_ad70,
        0x006d_cd70,
        0x006d_ce10,
        0x006d_cee0,
        0x006d_d4f0,
        0x006d_d540,
        0x006d_d6f0,
        0x006d_dc00,
        0x006e_2420,
        0x006e_2620,
        0x006e_2960,
        0x006e_29f0,
        0x006e_2b50,
        0x006e_2bb0,
        0x006e_5390,
        0x006e_7800,
        0x006e_9bd0,
        0x006e_b9d0,
        0x006e_bf30,
        0x0070_14e0,
        0x0070_c440,
        0x0071_7e50,
        0x007a_f430,
        0x007b_3fa0,
        0x007d_1d00,
        0x0080_0190,
        0x0081_0530,
        0x0082_56d0,
        0x0082_f1f0,
        0x0084_e3a0,
        0x0086_7da0,
        0x0087_f350,
        0x0087_f390,
        0x0087_f570,
        0x0087_f660,
        0x0087_faa0,
        0x0088_40d0,
        0x0088_40f0,
        0x0088_43a0,
        0x0088_4b50,
        0x0088_4f80,
        0x0088_4fc0,
        0x0088_4ff0,
        0x0088_53a0,
        0x0088_55f0,
        0x0088_58c0,
        0x0088_b880,
        0x0088_c240,
        0x0088_c570,
        0x0088_c650,
        0x0088_d640,
        0x0089_1170,
        0x0089_1d30,
        0x0089_1d70,
        0x0089_1db0,
        0x0089_24e0,
        0x0089_2e90,
        0x0089_8250,
        0x008a_0d10,
        0x008a_2d40,
        0x008a_5e40,
        0x008a_5e80,
        0x008a_6290,
        0x008a_69d0,
        0x008a_6ce0,
        0x008a_ce90,
        0x008a_d1c0,
        0x008a_dcb0,
        0x008b_0190,
        0x008b_06d0,
        0x008b_1ff0,
        0x008b_3630,
        0x008b_3690,
        0x008b_3880,
        0x008b_38d0,
        0x008b_3960,
        0x008b_3a80,
        0x008b_3ab0,
        0x008b_3ad0,
        0x008b_3b90,
        0x008b_3bd0,
        0x008b_3bf0,
        0x008b_3c30,
        0x008b_3cb0,
        0x008b_3d30,
        0x008b_6240,
        0x008b_a530,
        0x008b_b630,
        0x008b_c700,
        0x008b_c790,
        0x008c_1de0,
        0x008c_8bb0,
        0x008d_6f30,
        0x008d_8220,
        0x008f_f0b0,
        0x008f_fd10,
        0x008f_fdc0,
        0x0090_57d0,
        0x0090_dd80,
        0x0091_5ef0,
        0x0091_b580,
        0x0091_b640,
        0x0092_2670,
        0x0092_c680,
        0x0093_06d0,
        0x0093_1850,
        0x0094_4460,
        0x0094_4480,
        0x0095_3c50,
        0x0095_49a0,
        0x0096_11e0,
        0x0096_8670,
        0x0096_9860,
        0x0096_d450,
        0x0096_d470,
        0x0097_0a20,
        0x0097_15c0,
        0x0099_4ef0,
        0x009d_cbf0,
        0x009d_cc20,
        0x009d_cc50,
        0x009d_cdb0,
        0x009d_e0a0,
        0x009d_f010,
        0x009e_32d0,
        0x009f_1140,
        0x009f_1210,
        0x009f_1310,
        0x009f_1440,
        0x009f_1830,
        0x009f_1990,
        0x009f_6900,
        0x00aa_13e0,
        0x00aa_1460,
        0x00c4_f7b0,
        0x00c5_2960,
        0x00c7_fa90,
        0x00ec_7595,
    ];
    for &addr in callees {
        {
            e.register_double(addr, |_, _| Ret::default());
        }
    }
}

fn stub_float(e: &mut Engine, addr: u32, value: f64) {
    e.register_double(addr, move |_, _| ret_float(value));
}

fn take_back_world(e: &mut Engine) -> (Ptr<HighProcess>, u32, u32) {
    let (p, actor, player, package) = dialogue_world(e);
    stub(
        e,
        &[
            REFERENCE_EXTRA_DATA,
            EXTRA_GET_PACKAGE,
            EXTRA_GET_PLAYER_CRIME_LIST,
            EXTRA_GET_MERCHANT_CONTAINER,
            EXTRA_GET_CONTAINER_CHANGES,
            INVENTORY_REMOVE_STOLEN_ITEMS,
            PROCESS_LISTS_REMOVE_CRIME,
            CRIME_WORD_AT_24,
            LIST_REMOVE_ITEM,
            REFERENCE_SET_WORD_AT_70,
            ACTOR_REQUEST_TURN_TO,
            FIND_SPECIAL_IDLE_TO_PLAY,
            REFERENCE_GET_FORM,
            OPERATOR_DELETE,
            0x009e_b660,
        ],
    );
    let setting = e.mem.alloc(8);
    e.mem.set_f32(setting, 30.0);
    returning(e, SETTING_VALUE, setting);
    global_f64(e, TAKE_BACK_DISTANCE, 1000.0);
    e.register_double(NODE_ITEM_ADDRESS, |_, a| ret(a[0]));
    e.register_double(NODE_NEXT, |e, a| ret(e.mem.u32(a[0] + 4)));
    returning(e, GET_TOPIC, 0x9090);
    let position = e.mem.alloc(16);
    e.mem.set_f32(position, 4.0);
    give_vtable(
        e,
        player,
        OTHER_TABLE,
        &[(ACTOR_SLOT_POSITION, position), (ACTOR_SLOT_STATE, 0)],
    );
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[
            (SLOT_GET_CURRENT_ACTION_COMPLETE_DIALOGUE, 0),
            (SLOT_SET_CURRENT_ACTION_COMPLETE, 0),
            (SLOT_PROCESS_FOLLOW, 0),
            (SLOT_PROCESS_TRAVEL, 0),
            (SLOT_SET_TARGET, 0),
        ],
    );
    give_vtable(e, package, PACKAGE_TABLE, &[(PACKAGE_SLOT_0X144, 1)]);
    give_vtable(
        e,
        actor,
        ACTOR_TABLE,
        &[
            (ACTOR_SLOT_COMBAT_CONTROLLER_ATTACK, 0),
            (ACTOR_SLOT_STATE, 0),
        ],
    );
    (p, actor, player)
}

fn talk(e: &mut Engine) -> Talk {
    let s = scene(e);
    let process = s.process;
    slot_ret(e, PROCESS_VT, 0x27c, 0x7700);
    e.register_double(0x0041_ca90, |_, _| word(3));

    let candidate = e.mem.alloc(0x40);
    let state = e.mem.alloc(0x24);
    e.mem.set_u32(state, candidate);
    e.mem.set_u32(state + 4, 3);
    let list = e.mem.alloc(8);
    state_fill_list(e, list, &[state]);
    e.mem.set_u32(process + 0x25c, list);
    let spoke_to = e.mem.alloc(8);
    e.mem.set_u32(process + 0x264, spoke_to);
    let candidate_process = e.mem.alloc(0x40);
    state_vtable(e, candidate_process, OTHER_VT);
    default_slots(e, OTHER_VT);
    slot_ret(e, OTHER_VT, 0x1f4, 1);
    slot_ret(e, PROCESS_VT, 0x1f4, 1);
    e.register_double(REFERENCE_PROCESS, move |_, a| {
        word(if a[0] == candidate {
            candidate_process
        } else {
            0
        })
    });
    state_put_setting(e, IDLE_TALK_DISTANCE_SETTING, 150.0);
    state_put_setting(e, IDLE_TALK_DISTANCE_FOLLOWER_SETTING, 400.0);
    state_put_setting(e, TALKED_TO_CLEAR_SETTING, 30.0);
    state_put_setting(e, TALK_CHANCE_SETTING, 50.0);
    state_put_setting(e, TALK_CHANCE_FOLLOWER_SETTING, 90.0);
    state_put_setting(e, CHECK_TO_TALK_FIRST_SETTING, 10.0);
    state_put_setting(e, CHECK_TO_TALK_SECOND_SETTING, 20.0);

    e.register_double(0x0057_23b0, |_, _| float(100.0));
    e.register_double(0x0048_7f50, |_, _| word(207));
    e.register_double(0x0064_65f0, |_, a| {
        let (first, second) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
        float(first + second)
    });
    Talk { s, candidate }
}

fn travel_stubs(e: &mut Engine) {
    stub(
        e,
        &[
            ANIMATION_SPECIAL_IDLE_WORKING,
            ANIMATION_SPECIAL_IDLE_PLAYING,
            PACKAGE_FOLLOW_DATA,
            PACKAGE_LOCATION_WORD,
            PACKAGE_GET_LOCATION_REFERENCE,
            PACKAGE_LOCATION_TYPE,
            PACKAGE_SECOND_LOCATION_COORD,
            PACKAGE_LOCATION_COORD,
            ACTOR_DISTANCE_TO_POINT,
            PACKAGE_SECOND_LOCATION,
            PACKAGE_LOCATION_GET_REFERENCE,
            REFERENCE_IS_FURNITURE,
            ACTOR_IS_PATHING_COMPLETE,
            ACTOR_IS_PATHING,
            REFERENCE_GET_MARKER_USED,
            PROCESS_CLEAR_FURNITURE_MARKER,
            REFERENCE_PATHING_CELL,
            CELL_FLAG_TEST,
            REFERENCE_GET_CLOSEST_FREE_MARKER,
            DISTANCE_FROM_REFERENCE,
            REFERENCE_GET_WORLD_SPACE,
            ACTOR_BUILD_REQUEST,
            ACTOR_SET_PATHFINDING_GOAL_REQUEST,
            PATHING_REQUEST_CONSTRUCTOR,
            PATHING_REQUEST_DESTRUCTOR,
            ACTOR_STOP_MOVING,
            FURNITURE_MARKER_HEADING,
            ANGLE_DIFFERENCE,
            SETTING_INTEGER_POINTER,
            PACKAGE_RADIUS_ACTOR_TO_LOCATION,
            PACKAGE_LOCATION_CELL,
            PACKAGE_LOCATION_WORLD,
            PACKAGE_SECOND_LOCATION_CELL,
            PACKAGE_SECOND_LOCATION_WORLD,
            PACKAGE_FLAG_2,
            PACKAGE_FLAG_4,
            PACKAGE_TARGET_WORD,
            PACKAGE_ONCE_PER_DAY,
            PACKAGE_LIST_AT_38,
            CALENDAR_GET_DAY,
            PACKAGE_FLAG_ENUM_A,
            PACKAGE_FLAG_ENUM_B,
            PACKAGE_FLAG_200000,
            PACKAGE_FLAG_2000,
            WORD_AT_8,
            ACTOR_QUEUE_UNEQUIP_OBJECT,
            ACTOR_GET_BEST_FOOD_ITEM,
            DELETE_ATTACHED_ARROWS,
            PROCESS_ALIGN_TO_FURNITURE,
            REFERENCE_GET_FORM,
            PROCESS_MOVEMENT_DONE,
            ACTOR_REQUEST_ROTATE,
            REFERENCE_ROTATION_ADDRESS,
            PACKAGE_PROCEDURE_TYPE,
            PROCEDURE_GET_COUNT,
            POINT_DIFFERENCE,
            POINT_LENGTH_FLOAT,
            FORM_TYPE_OF,
            ENUM_REFERENCES_CLOSE_TO_POINT,
            NODE_NEXT,
            NODE_ITEM_ADDRESS,
        ],
    );

    let value = e.mem.alloc(8);
    e.mem.set_f32(value, 50.0);
    returning(e, SETTING_VALUE, value);
    global_f32(e, NO_LIMIT_FLOAT, -1.0);
    global_word(e, PLAYER_POINTER, 0x1234);
    global_word(e, DATA_HANDLER_GLOBAL, 0x4321);
    global_f32(e, ENUM_RADIUS, 2000.0);
    global_f32(e, RADIUS_CELL_FLAG, 20.0);
    global_f64(e, FURNITURE_NEAR_DISTANCE, 200.0);
    global_f32(e, FURNITURE_WALK_RADIUS, 100.0);
    global_word(e, MARKER_FORM_GLOBAL, 0x7777);
}

fn travel_world(e: &mut Engine) -> (Ptr<HighProcess>, u32, u32) {
    travel_stubs(e);
    let package = object_with_slots(
        e,
        PACKAGE_TABLE,
        &[
            (PACKAGE_SLOT_FIND_LOCATION, 0),
            (PACKAGE_SLOT_FIND_SECOND_LOCATION, 0),
        ],
    );
    let p = block(e);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[
            (SLOT_GET_PACKAGE_THAT_IS_RUNNING, package),
            (SLOT_GET_RUN_ONCE_PACKAGE, 0),
            (SLOT_ADD_TO_PROCEDURE_INDEX_RUNNING, 0),
            (SLOT_END_MOVE_MESSAGE, 0),
            (SLOT_SET_TARGET, 0),
            (SLOT_GET_SIT_SLEEP_STATE, 0),
            (SLOT_CLEAR_FURNITURE, 0),
            (SLOT_GET_LOCKED_LOCATION, 1),
            (SLOT_SET_LOCKED_LOCATION, 0),
            (SLOT_GET_CURRENT_WEAPON, 0),
            (SLOT_GET_CURRENT_AMMO, 0),
            (SLOT_GET_FORCE_ROTATE, 0),
            (SLOT_GET_CURRENT_FURNITURE_INDEX, 0),
            (SLOT_SET_PROCEDURE_INDEX_RUNNING, 0),
            (SLOT_GET_CURRENT_PACKAGE, 0),
            (SLOT_CALCULATE_MOVE_MODE, 0x55),
            (SLOT_SET_ACTORS_ANIMATION, 0),
            (SLOT_GET_GENERIC_LOCATION, 0),
        ],
    );
    let position = e.mem.alloc(16);
    let actor = object_with_slots(
        e,
        ACTOR_TABLE,
        &[
            (ACTOR_SLOT_ANIMATION, 0),
            (ACTOR_SLOT_STATE, 0),
            (ACTOR_SLOT_POSITION, position),
            (ACTOR_SLOT_NODE, 0),
            (ACTOR_SLOT_0X418, 0),
            (ACTOR_SLOT_0X28C, 0),
            (ACTOR_SLOT_0X16C, position),
            (ACTOR_SLOT_0X2BC, 0),
            (ACTOR_SLOT_CAN_SEE_POSITION, 0),
        ],
    );
    returning(e, PACKAGE_TYPE, 7);
    (p, actor, package)
}

fn update_scene(e: &mut Engine, selectors: &[u32]) -> UpdateScene {
    actions_list_doubles(e);
    global(e, 0x011d_ea3c, 0x0abc_0000);
    global(e, 0x011d_e7b8, 0);
    for addr in [
        0x0045_3a70u32,
        0x00ad_8780,
        0x0095_3ce0,
        0x0090_1550,
        0x0055_b980,
        0x008b_01c0,
        0x00aa_b200,
        0x00aa_b210,
    ] {
        actions_stub(e, addr, 0);
    }
    actions_stub(e, 0x0056_53d0, 1);
    actions_stub(e, 0x0096_11e0, 2);
    e.map(0x0101_2060, 8);
    global(e, 0x0101_2054, (-1.0f32).to_bits());
    procedure_table(e, 2, selectors);
    let package_vtable = vtable(e, &[(0x13c, 0x00aa_b220)]);
    actions_stub(e, 0x00aa_b220, 1);
    let package = object(e, 0x100, package_vtable);
    e.register_double(0x00aa_b230, move |_, _| actions_ret(package));
    actions_stub(e, 0x00aa_b240, 1);
    let actor_process_vtable = vtable(e, &[(0x28, 0x00aa_b210)]);
    let actor_process = object(e, 0x40, actor_process_vtable);
    e.register_double(0x008d_8520, move |_, _| actions_ret(actor_process));
    let process = process(
        e,
        &[
            (0x27c, 0x00aa_b230),
            (0x280, 0x00aa_b240),
            (0x22c, 0x00aa_b200),
            (0x20c, 0x00aa_b240),
            (0x514, 0x00aa_b280),
            (0x24, 0x00aa_b200),
            (0x82c, 0x00aa_b210),
            (0x4b4, 0x00aa_b210),
            (0x288, 0x00aa_b210),
            (0x2ac, 0x00aa_b210),
            (0x354, 0x00aa_b210),
            (0x74, 0x00aa_b210),
            (0x7c, 0x00aa_b210),
            (0x80, 0x00aa_b210),
        ],
    );
    let actor_vtable = vtable(
        e,
        &[
            (0x100, 0x00aa_b240),
            (0x2e8, 0x00aa_b200),
            (0x214, 0x00aa_b200),
            (0x28c, 0x00aa_b210),
            (0x2c4, 0x00aa_b210),
        ],
    );
    let actor = object(e, 0x100, actor_vtable);
    actions_stub(e, 0x00aa_b280, 0);

    actions_stub(e, 0x0093_1850, 1);
    UpdateScene {
        process,
        actor,
        package,
    }
}

fn update_set_action(e: &mut Engine, action: u32) {
    let procedures = e.mem.u32(0x011a_3ff0);
    e.mem.set_u32(procedures, action);
}

fn update_world(e: &mut Engine) -> (Ptr<HighProcess>, u32, u32, u32, u32) {
    let all: Vec<(u32, u32)> = (0..0x240u32).map(|i| (i * 4, 0)).collect();
    let p = block(e);
    let package = object_with_slots(e, PACKAGE_TABLE, &all);
    let player = object_with_slots(e, OTHER_TABLE, &all);
    let actor = object_with_slots(e, ACTOR_TABLE, &all);
    give_vtable(e, p.addr(), PROCESS_TABLE, &all);
    global_word(e, PLAYER_POINTER, player);
    global_word(e, FADER_MANAGER, 0x4000);
    global_word(e, FORM_WORD_A, 0x5551);
    global_word(e, FORM_WORD_B, 0x5552);
    global_word(e, ACTOR_BASE_DATA_GLOBAL, 0x7a7a);
    global_f64(e, DEATH_TIMER_MAX, 3.4028234663852886e+38);
    global_f64(e, SCRIPT_END_TIME_SCALE, 100.0);
    global_f64(e, DEGREES_TO_RADIANS, 0.01745329238474369);
    global_f32(e, NO_LIMIT_FLOAT, -1.0);
    global_f32(e, ACTIVATE_GOAL_RADIUS, 5.0);
    e.map(0x011a_3ff0, 0x400);
    let setting = e.mem.alloc(8);
    e.mem.set_f32(setting, 10.0);
    returning(e, SETTING_VALUE, setting);
    returning(e, REFERENCE_PATHING_CELL, 0xcc00);
    returning(e, UPDATE_CELL_IS_ATTACHED, 1);
    returning(e, REFERENCE_BYTE_AT_81, 1);
    returning_float(e, FRAME_TIME, 0.5);
    returning_float(e, FADER_GET_ALPHA, 0.0);
    stub(
        e,
        &[
            SOUND_HANDLE_DESTRUCTOR,
            NODE_NEXT,
            PACKAGE_LIST_AT_38,
            SOUND_HANDLE_IS_VALID_OBJECT,
            ACTOR_DO_DEATH_STUFF,
            REFERENCE_FLAG_20,
            REFERENCE_FLAG_800,
            ANIMATION_HAS_QUEUED_ITEMS,
            MOBILE_UPDATE_IDLES,
            PROCESS_SET_SKIPPED_UPDATE,
            PROCESS_UPDATE_HEAD_TRACK_TARGETS,
            REFERENCE_FIELD_AT_0X30,
            ACTOR_IS_SUBMERGED,
            ACTOR_MOVE_TO_NAV_MESH,
            PROCESS_UPDATE_BONE_LOD,
            PROCESS_REFRESH_FLAG_18A,
            0x008f_21c0,
            0x008f_21a0,
            ACTOR_UNIQUE_STATE_IS_3,
            ACTOR_BASE_FLAG_ALWAYS_FALSE,
            ACTOR_CREATURE_LIKE,
            ACTOR_GET_CURRENT_PACKAGE_TARGET,
            ACTOR_IS_FLEEING,
            ACTOR_END_INTERRUPT_PACKAGE,
            MENU_ID_VISIBLE,
            0x0090_1740,
            ACTOR_SET_LOOK_AT_TARGET,
            ACTOR_CLEAR_IN_COMBAT,
            PLAYER_GREET_TEST,
            PLAYER_BYTE_6CC,
            ACTOR_DETECTION_LEVEL,
            ACTOR_WEAPON_IS_MINE,
            MOVE_MODE_RUNNING_ONLY,
            ACTOR_IS_RUNNING_RUN_ONCE,
            DISTANCE_FROM_REFERENCE,
            PLAYER_IS_IN_COMBAT,
            ACTOR_SHOULD_SKIP_FALL_OUT_BEHAVIOR,
            ACTOR_IS_CONTINUING_PACKAGE_FOR_PC,
            ACTOR_IS_ALARMED,
            MOBILE_IS_IN_DIALOGUE,
            ACTOR_MOVE_MODE_HAS_SPEED,
            GET_TOPIC,
            ACTOR_START_GREETING_PLAYER,
            RANDOM_BETWEEN,
            CALENDAR_GET_HOUR,
            CALENDAR_GET_DAY,
            PROCESS_SCRIPT_START_HOUR,
            FLOAT_ABSOLUTE_VALUE,
            PACKAGE_ONCE_PER_DAY,
            PACKAGE_IS_NEVER_TO_RUN,
            PACKAGE_IS_INTERRUPT,
            PACKAGE_TARGET_WORD,
            PACKAGE_TARGET_TYPE,
            PACKAGE_INITIAL_TARGET_COUNT,
            PROCESS_UPDATE_MIDDLE_HIGH,
            ACTOR_AFTER_PACKAGE_CHANGE,
            PACKAGE_FLAG_200,
            PACKAGE_FLAG_1,
            CELL_ACTOR_CHECK,
            REFERENCE_EXTRA_DATA,
            EXTRA_GET_PACKAGE,
            PACKAGE_FLAG_800000,
            ACTOR_DRAW_WEAPON,
            ACTOR_EQUIP_OBJECT,
            NI_POINTER_GET,
            NODE_ITEM_ADDRESS,
            WORD_AT_8,
            PROCESS_ALIGN_TO_FURNITURE,
            PACKAGE_TYPE,
            MOBILE_OBJECT_PROCESS_TYPE,
            PROCESS_WORD_AT_28,
            PACKAGE_TARGET_REFERENCE_WORD,
            PACKAGE_LOCATION_WORD,
            PACKAGE_LOCATION_IS_GENERIC,
            REFERENCE_IS_FURNITURE,
            ACTOR_IS_PATHING_COMPLETE,
            PACKAGE_LOCATION_TYPE,
            REFERENCE_GET_FORM,
            PROCESS_MOVEMENT_DONE,
            PROCESS_PROCESS_CREATE_FOLLOW,
            PROCESS_PROCESS_8DB240,
            PROCESS_PROCESS_SURFACE,
            PROCESS_PROCESS_ALERT_BEHAVIOR,
            PROCESS_PROCESS_SEARCH_FOR_TARGET,
            PROCESS_PROCESS_BACK_UP,
            PROCESS_PROCESS_TAKE_BACK,
            PROCESS_PROCESS_AVOID_AREA,
            PROCESS_NODE_FIND_FLAG_4534F0,
            PACKAGE_FLAG_80_AT_22,
            ACTOR_IS_PLAYING_LOWER_BODY_SPECIAL_IDLE,
            ANIMATION_SPECIAL_IDLE_FREE,
            REFERENCE_ROTATION_ADDRESS,
            ACTOR_REQUEST_ROTATE,
            PACKAGE_FLAG_2,
            PACKAGE_FLAG_4,
            ACQUIRE_OBJECT_DELETE,
            LIST_IS_EMPTY,
            LIST_CLEAR,
            LIST_REMOVE_ITEM,
            PACKAGE_GET_IS_CREATED,
            SCRIPT_SET_ACTION_FLAG,
            ACTOR_SET_ALERT,
            PACKAGE_USE_WEAPON_DATA,
            PACKAGE_PATROL_DATA,
            SANDBOX_PACKAGE_RESET,
            PACKAGE_LOCATION_WORLD,
            PACKAGE_LOCATION_CELL,
            PACKAGE_LOCATION_COORD,
            PATHING_LOCATION_FROM_COORD,
            PROCESS_SHOULD_WAIT_FOR_ESCORT_TARGET,
            PATHING_LOCATION_DESTRUCTOR,
            ACTOR_CLEAR_LOOK_AT_TARGET,
            ACTOR_STOP_MOVING,
            ACTOR_FLEE_ARRIVAL_CHECK,
            DIALOGUE_ACTOR_STARTED_CONVERSATION,
            DIALOGUE_PACKAGE_BYTE_BE,
            DIALOGUE_PACKAGE_CONTINUES_MOVING,
            ACTOR_PROCESS,
            ACTOR_CURRENT_PACKAGE,
            PACKAGE_FOLLOW_DATA,
            PACKAGE_SECOND_LOCATION,
            PACKAGE_IS_TARGET_AT_SECOND_LOCATION,
            PLAYER_ACTOR_COUNT,
            SETTING_INTEGER_POINTER,
            PACKAGE_SET_NEVER_RUN,
            PACKAGE_FLAG_10000,
            PROCEDURE_GET_COUNT,
            ACTOR_PICK_ANIMATIONS,
        ],
    );
    returning_float(e, CALENDAR_GET_HOUR, 13.0);
    returning_float(e, PROCESS_SCRIPT_START_HOUR, 12.0);
    e.register_double(FLOAT_ABSOLUTE_VALUE, |_, a| Ret {
        st0: f64::from(f32::from_bits(a[0]).abs()),
        ..Ret::default()
    });

    let actor_process = object_with_slots(e, 0x7700_0000, &all);
    returning(e, ACTOR_PROCESS, actor_process);
    let position = e.mem.alloc(16);
    give_vtable(
        e,
        actor,
        ACTOR_TABLE,
        &[(ACTOR_SLOT_IS_ACTOR, 1), (ACTOR_SLOT_POSITION, position)],
    );
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(SLOT_GET_PACKAGE_THAT_IS_RUNNING, package)],
    );
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(SLOT_GET_ANIM_ACTION, u32::MAX)],
    );
    give_vtable(
        e,
        package,
        PACKAGE_TABLE,
        &[(PACKAGE_SLOT_FIND_LOCATION, 0)],
    );

    let procedures = e.mem.alloc(0x40);
    e.mem.set_u32(0x011a_3ff0, procedures);
    returning(e, PACKAGE_PROCEDURE_TYPE, 0);
    (p, actor, player, package, 0xcc00)
}

fn use_scene(e: &mut Engine) -> UseScene {
    use std::cell::Cell;
    use std::rc::Rc;
    actions_list_doubles(e);
    global(e, 0x011d_ea3c, 0x0abc_0000);
    global(e, 0x011c_a248, 0x1234);
    global(e, 0x0101_2054, (-1.0f32).to_bits());
    global(e, 0x0103_0ff0, 0.8f32.to_bits());
    e.map(0x0101_2060, 8);
    float_settings(e, &[(0x011c_d674, 100.0), (0x011c_dd3c, 100.0)]);
    let distance = Rc::new(Cell::new(10.0));
    let distance_source = distance.clone();
    e.register_double(0x0057_23b0, move |_, _| ret_float(distance_source.get()));
    let idle_done = Rc::new(Cell::new(1));
    let idle_source = idle_done.clone();
    e.register_double(0x0049_85f0, move |_, _| actions_ret(idle_source.get()));
    e.register_double(0x0048_7f50, |_, _| actions_ret(2500));
    for addr in [
        0x0055_b980u32,
        0x004b_f220,
        0x0067_f390,
        0x0049_38e0,
        0x0067_0f90,
        0x0067_4d20,
        0x0067_2dd0,
        0x008a_6840,
        0x0092_bf20,
        0x0060_0900,
        0x0088_c650,
        0x0088_c790,
        0x008b_3ab0,
        0x008b_3d30,
        0x0093_1d90,
        0x008b_b650,
        0x005c_e9d0,
        0x008b_b5c0,
        0x007a_f430,
        0x0040_6d00,
        0x005b_5e40,
        0x0089_4d60,
        0x0089_4cc0,
        0x0097_fd80,
        0x0049_97b0,
        0x005a_2030,
        0x0056_9b80,
        0x006e_cd40,
        0x0083_3c20,
        0x0067_a4f0,
    ] {
        actions_stub(e, addr, 0);
    }
    actions_stub(e, 0x008b_3bb0, 1);
    actions_stub(e, 0x0089_35f0, 1);
    actions_stub(e, 0x005f_2540, 1);
    actions_stub(e, 0x0089_7910, 0x77);
    let target = e.mem.alloc(0x20);
    let data = e.mem.alloc(0x40);
    let weapon = 0x6200u32;
    actions_stub(e, 0x0067_1d10, target);
    actions_stub(e, 0x0067_58f0, data);
    actions_stub(e, 0x0051_9b00, 1);
    actions_stub(e, 0x0068_0050, weapon);
    actions_stub(e, 0x0067_9ba0, 12);
    actions_stub(e, 0x0044_ddc0, weapon);
    actions_stub(e, 0x0040_1170, 0x28);
    actions_stub(e, 0x0082_4060, 1);
    actions_stub(e, 0x008f_21d0, 3);
    actions_stub(e, 0x004c_0bf0, 1);
    actions_stub(e, 0x0044_6390, 3);
    actions_stub(e, 0x0090_37e0, 0);
    let package_ok = Rc::new(Cell::new(1));
    let package_source = package_ok.clone();
    e.register_double(0x00aa_b400, move |_, _| actions_ret(package_source.get()));
    actions_stub(e, 0x00aa_b410, 0x7700);
    actions_stub(e, 0x00aa_b420, 1);
    let package_vtable = vtable(
        e,
        &[
            (0x13c, 0x00aa_b400),
            (0x130, 0x00aa_b410),
            (0x140, 0x00aa_b420),
        ],
    );
    let package = object(e, 0x100, package_vtable);
    let drawn = Rc::new(Cell::new(0));
    let drawn_source = drawn.clone();
    e.register_double(0x00aa_b430, move |_, _| actions_ret(drawn_source.get()));
    e.register_double(0x00aa_b440, move |_, _| actions_ret(package));
    actions_stub(e, 0x00aa_b450, 0);
    actions_stub(e, 0x00aa_b460, 0x6100);
    actions_stub(e, 0x00aa_b470, 1);
    actions_stub(e, 0x00aa_b480, 0xffff_ffff);
    let process = process(
        e,
        &[
            (0x27c, 0x00aa_b440),
            (0x8c, 0x00aa_b450),
            (0x274, 0x00aa_b450),
            (0x148, 0x00aa_b460),
            (0x80c, 0x00aa_b470),
            (0x288, 0x00aa_b450),
            (0x14c, 0x00aa_b450),
            (0x618, 0x00aa_b450),
            (0x638, 0x00aa_b450),
            (0x454, 0x00aa_b430),
            (0x44c, 0x00aa_b450),
            (0x3e4, 0x00aa_b480),
            (0x1b0, 0x00aa_b450),
            (0x394, 0x00aa_b450),
            (0x434, 0x00aa_b450),
            (0x294, 0x00aa_b450),
            (0x654, 0x00aa_b450),
            (0x278, 0x00aa_b450),
            (0x628, 0x00aa_b450),
            (0x644, 0x00aa_b450),
            (0x12c, 0x00aa_b450),
            (0x20c, 0x00aa_b470),
            (0x44, 0x00aa_b450),
            (0x338, 0x00aa_b450),
            (0x1d0, 0x00aa_b450),
            (0x7c8, 0x00aa_b450),
            (0x688, 0x00aa_b450),
        ],
    );
    actions_stub(e, 0x00aa_b490, 0x3000);
    let actor_vtable = vtable(
        e,
        &[
            (0x1e4, 0x00aa_b490),
            (0x100, 0x00aa_b470),
            (0x22c, 0x00aa_b450),
            (0x214, 0x00aa_b450),
            (0x2bc, 0x00aa_b450),
            (0x1f4, 0x00aa_b450),
            (0x2c4, 0x00aa_b450),
        ],
    );
    let actor = object(e, 0x100, actor_vtable);

    e.mem.set_i16(process + 0x2c2, 3);
    UseScene {
        process,
        actor,
        package_ok,
        drawn,
        distance,
    }
}

fn victim_scene(e: &mut Engine) -> (Scene, u32, u32, u32) {
    let s = scene(e);
    let victim = e.mem.alloc(0x40);
    state_vtable(e, victim, OTHER_VT);
    default_slots(e, OTHER_VT);
    slot_ret(e, OTHER_VT, 0x100, 1);
    e.mem.set_u32(s.process + 0x40, victim);
    let victim_process = e.mem.alloc(0x40);
    state_vtable(e, victim_process, VALUE_VT);
    default_slots(e, VALUE_VT);
    let actor_process = e.mem.alloc(0x40);
    state_vtable(e, actor_process, 0x7500_0000);
    default_slots(e, 0x7500_0000);
    let (actor, player) = (s.actor, s.player);
    e.register_double(REFERENCE_PROCESS, move |_, a| {
        word(if a[0] == victim {
            victim_process
        } else if a[0] == actor || a[0] == player {
            actor_process
        } else {
            0
        })
    });
    (s, victim, victim_process, actor_process)
}

fn vt_fn(table: u32, slot: u32) -> u32 {
    table + 0x800 + slot
}

fn vtable(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let size = slots.iter().map(|slot| slot.0).max().unwrap_or(0) + 4;
    let table = e.mem.alloc(size);
    for (offset, target) in slots {
        e.mem.set_u32(table + offset, *target);
    }
    table
}

fn wait_setup(e: &mut Engine) -> (u32, u32, u32, u32) {
    let (proc, actor, state) = guard_setup(e, 2);
    let table = e.mem.u32(proc);
    for (slot, double) in [
        (0x628u32, 0x00aa_f628u32),
        (0x400, 0x00aa_f400),
        (0x638, 0x00aa_f638),
        (0x338, 0x00aa_f338),
        (0x33c, 0x00aa_f33c),
        (0x1b8, 0x00aa_f1b8),
        (0x2a4, 0x00aa_f2a4),
    ] {
        e.mem.set_u32(table + slot, double);
        actions_stub(e, double, 0);
    }
    let animation = e.mem.alloc(0x40);
    actions_stub(e, 0x00aa_f1b8, animation);
    let guard_table = vtable(e, &[(0x1f4, 0x00aa_f1f4)]);
    let guard = object(e, 0x100, guard_table);
    actions_stub(e, 0x00aa_f128, guard);
    let position = e.mem.alloc(12);
    actions_stub(e, 0x00aa_f1f4, position);
    let target_table = vtable(
        e,
        &[
            (0x22c, 0x00aa_f22c),
            (0x2e8, 0x00aa_f2e8),
            (0x230, 0x00aa_f230),
            (0x234, 0x00aa_f234),
            (0x1f4, 0x00aa_f1f4),
        ],
    );
    let target = object(e, 0x200, target_table);
    for slot in [0x00aa_f22c, 0x00aa_f2e8, 0x00aa_f230, 0x00aa_f234] {
        actions_stub(e, slot, 0);
    }
    e.register_double(0x0044_ddc0, move |_, a| {
        actions_ret(if a[0] == state { target } else { 10 })
    });
    actions_stub(e, 0x0043_7bd0, 0);
    actions_stub(e, 0x0043_9ef0, 0);
    put_setting(e, 0x011c_d1f8, 0.5);
    put_setting(e, 0x011c_dd30, 1.5);
    put_setting(e, 0x011c_d5fc, 3.0);
    actions_stub(e, 0x0049_85f0, 1);
    actions_stub(e, 0x0049_8910, 0);
    actions_stub(e, 0x008a_16d0, 1);
    actions_stub(e, 0x008a_6840, 0);
    actions_stub(e, 0x008a_1710, 0);
    actions_stub(e, 0x008b_3d30, 0);
    actions_stub(e, 0x0067_a460, 1);

    actions_stub(e, 0x009a_8600, position);
    actions_stub(e, 0x008b_3cd0, 0);
    actions_stub(e, 0x009a_8050, position);
    actions_stub(e, 0x009a_6ae0, 1);
    stub_float(e, 0x0084_d030, 0.25);
    actions_stub(e, 0x0090_3160, 0);
    stub_float(e, 0x0062_1b00, 5.0);
    actions_stub(e, 0x0067_5980, 0);
    actions_stub(e, 0x0084_e3a0, 0);
    actions_stub(e, 0x0061_a2d0, 0x9001);
    actions_stub(e, 0x0056_7790, 0);
    (proc, actor, state, target)
}

fn wander_world(e: &mut Engine) -> (Ptr<HighProcess>, u32, u32) {
    let (p, actor, _player, package) = dialogue_world(e);
    stub(
        e,
        &[
            PACKAGE_DISTANCE_FOR_ACTOR,
            PACKAGE_PROCEDURE_TYPE,
            ACTOR_GET_BEST_FOOD_ITEM,
            PACKAGE_LOCATION_COORD,
            PACKAGE_LOCATION_WORD,
            PACKAGE_LOCATION_GET_REFERENCE,
            PACKAGE_LOCATION_TYPE,
            REFERENCE_GET_FORM,
            REFERENCE_ROTATION_ADDRESS,
            ACTOR_REQUEST_ROTATE,
            ACTOR_IS_PATHING_COMPLETE,
            ACTOR_MOVER_IS_PATHING_COMPLETE,
            POINT_DIFFERENCE,
            POINT_UNITIZE_GET_LENGTH,
            CELL_FLAG_TEST,
            REFERENCE_PATHING_CELL,
            REFERENCE_GET_WORLD_SPACE,
            GET_CELL_FROM_WORLD_COORD,
            CLOSE_POINT_REQUEST_CONSTRUCTOR,
            CLOSE_POINT_REQUEST_DESTRUCTOR,
            PATHING_LOCATION_NEW,
            CLOSE_POINT_SET_LOCATION,
            CLOSE_POINT_SET_LIMIT,
            CLOSE_POINT_SET_RADIUS,
            CLOSE_POINT_SUBMIT,
            PATHING_LOCATION_DESTRUCTOR,
            FLOAT_MINIMUM,
            ACTOR_DISTANCE_TO_POINT,
            ACTOR_SET_PATHFINDING_GOAL,
            ACTOR_GET_FATIGUE_PERCENTAGE,
            ACTOR_BASE_FORM_BYTE,
            DELAY_FROM_FATIGUE,
            INTERFACE_GET_TARGET_REFERENCE,
            SPRINTF_FUNCTION,
            CONSOLE_PRINT,
            REFERENCE_NAME,
            REFERENCE_GET_MARKER_USED,
            PROCESS_CLEAR_FURNITURE_MARKER,
            POINT_LENGTH_FLOAT,
        ],
    );
    global_f64(e, ZERO_DOUBLE_VALUE, 0.0);
    global_f64(e, WANDER_SMALL_RADIUS, 60.0);
    global_f32(e, WANDER_RESET_TIMER, 20.0);
    global_f64(e, WANDER_RADIUS_FACTOR, 0.75);
    global_f64(e, WANDER_RADIUS_DIVISOR, 2.0);
    global_f64(e, WANDER_EXTRA_DISTANCE, 250.0);
    global_f32(e, WANDER_LIMIT_FLOAT, 32.0);
    global_f32(e, WANDER_POINT_RADIUS, 800.0);
    global_f64(e, WANDER_NEAR_DISTANCE, 20.0);
    global_f64(e, WANDER_ARRIVED_DISTANCE, 5.0);
    global_f64(e, WANDER_DELAY_LIMIT, 10.0);
    global_f64(e, WANDER_FAR_DISTANCE, 50.0);
    global_f32(e, WANDER_GOAL_RADIUS, 50.0);
    global_word(e, MARKER_FORM_GLOBAL, 0x7777);
    global_word(e, DATA_HANDLER_GLOBAL, 0x4321);
    let position = e.mem.alloc(16);
    let actor_object = actor;
    give_vtable(
        e,
        actor_object,
        ACTOR_TABLE,
        &[
            (ACTOR_SLOT_STATE, 0),
            (ACTOR_SLOT_POSITION, position),
            (ACTOR_SLOT_0X418, 0),
        ],
    );
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[
            (SLOT_GET_GENERIC_LOCATION, 0),
            (SLOT_GET_RUN_ONCE_PACKAGE, 0),
            (SLOT_SET_ACTORS_ANIMATION, 0),
            (SLOT_SET_PROCEDURE_INDEX_RUNNING, 0),
            (SLOT_SET_CURRENT_ACTION_COMPLETE, 0),
        ],
    );
    returning(e, PACKAGE_TYPE, 7);
    returning(e, PACKAGE_PROCEDURE_TYPE, 3);
    (p, actor, package)
}

fn word(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn prepare_test_high_process_clear_combat_head_track_target(e: &mut Engine) -> Vec<u32> {
    let proc = e.mem.alloc(0x500);
    e.mem.set_u32(proc + HEAD_WORDS + 12, 0x7004);
    e.mem.set_u8(proc + HEAD_FLAGS + 3, 1);
    e.mem.set_u32(proc + 0x41c, 0x7004);
    args![proc].to_vec()
}

fn prepare_test_high_process_set_head_track_target(e: &mut Engine, stage: u32) -> Vec<u32> {
    actions_stub(e, 0x0056_4db0, 0);
    let proc = e.mem.alloc(0x500);
    if stage == 0 {
        return args![proc, 3u32, 0x7003u32].to_vec();
    }

    e.call(0x0090_0ff0, &args![proc, 3u32, 0x7003u32]);

    args![proc, 3u32, 0u32].to_vec()
}

fn prepare_test_high_process_process_escort_without_item_or_target(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _escorted, _package) = escort_run_world(e);
    returning(e, ACTOR_IS_PATHING_COMPLETE, 0);
    clear_escort_requests(e, p.addr());
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008dfa10, &args![p, actor]);

    returning(e, ACTOR_IS_PATHING_COMPLETE, 1);
    clear_escort_requests(e, p.addr());
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_escort_builds_a_request_to_the_package_location(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, escorted, _package) = escort_run_world(e);

    give_vtable(e, escorted, OTHER_TABLE, &[(0x100, 0)]);
    e.mem.set_u32(p.addr() + 0x40, escorted);
    returning(e, WORD_AT_0XC, 7);
    returning(e, REFERENCE_HOLDS_OBJECT, 1);
    e.map(ESCORT_ITEM_SCRATCH, 0x100);
    e.register_double(ACTOR_SET_PATHFINDING_GOAL_REQUEST, |e, a| {
        let flag = e.mem.u8(a[1] + 0x9f);
        e.mem.set_u8(ESCORT_ITEM_SCRATCH, flag);
        Ret::default()
    });
    clear_escort_requests(e, p.addr());
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008dfa10, &args![p, actor]);

    let _ = calls_to(e, ACTOR_BUILD_REQUEST);

    let _ = calls_to(e, ACTOR_SET_PATHFINDING_GOAL_REQUEST);

    give_vtable(e, actor, ACTOR_TABLE, &[(0x214, 4)]);
    clear_escort_requests(e, p.addr());
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008dfa10, &args![p, actor]);

    give_vtable(e, actor, ACTOR_TABLE, &[(0x214, 0)]);
    returning(e, ACTOR_IS_PATHING, 1);
    clear_escort_requests(e, p.addr());
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_escort_ends_when_the_escorted_actor_has_no_package(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, escorted, _package) = escort_run_world(e);
    let target_process = escort_with_escorted_actor(e, p, escorted, false);

    give_vtable(e, target_process, TARGET_PROCESS_TABLE, &[(0x22c, 0)]);
    returning(e, ACTOR_PACKAGE_ITEM, 0x8800);
    clear_escort_requests(e, p.addr());
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008dfa10, &args![p, actor]);

    give_vtable(e, target_process, TARGET_PROCESS_TABLE, &[(0x22c, 0x9c00)]);
    returning(e, PACKAGE_TYPE, 3);
    clear_escort_requests(e, p.addr());
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008dfa10, &args![p, actor]);

    returning(e, PACKAGE_GET_IS_CREATED, 1);
    clear_escort_requests(e, p.addr());
    if stage == 2 {
        return args![p, actor].to_vec();
    }

    e.call(0x008dfa10, &args![p, actor]);

    returning(e, PACKAGE_GET_IS_CREATED, 0);
    global_word(e, PLAYER_POINTER, escorted);
    clear_escort_requests(e, p.addr());
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_escort_package_target_of_a_vanished_reference(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, escorted, _package) = escort_run_world(e);
    escort_with_escorted_actor(e, p, escorted, false);

    returning(e, PACKAGE_TARGET_WORD, 0x6600);
    returning(e, PACKAGE_TARGET_GET_TYPE, 0);
    returning(e, REFERENCE_FLAG_800, 1);
    clear_escort_requests(e, p.addr());
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008dfa10, &args![p, actor]);

    returning(e, REFERENCE_FLAG_800, 0);
    returning(e, REFERENCE_FLAG_20, 1);
    clear_escort_requests(e, p.addr());
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008dfa10, &args![p, actor]);

    returning(e, EXTRA_DATA_REFERENCE_POINTER, 0x4400);
    clear_escort_requests(e, p.addr());
    if stage == 2 {
        return args![p, actor].to_vec();
    }

    e.call(0x008dfa10, &args![p, actor]);

    returning(e, PACKAGE_TARGET_GET_TYPE, 1);
    returning(e, EXTRA_DATA_REFERENCE_POINTER, 0);
    clear_escort_requests(e, p.addr());
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_escort_keeps_pace_with_the_escorted_actor(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, escorted, package) = escort_run_world(e);
    escort_with_escorted_actor(e, p, escorted, false);

    returning_float(e, POINT_SQUARED_LENGTH, 100.0);
    returning(e, ACTOR_IS_PATHING_COMPLETE, 1);
    give_vtable(e, p.addr(), PROCESS_TABLE, &[(0x34c, 0x300)]);
    e.map(ESCORT_ITEM_SCRATCH, 0x100);
    e.register_double(ACTOR_SET_PATHFINDING_GOAL_REQUEST, |e, a| {
        let flag = e.mem.u8(a[1] + 0x9f);
        e.mem.set_u8(ESCORT_ITEM_SCRATCH, flag);
        Ret::default()
    });
    global_word(e, PLAYER_POINTER, escorted);
    clear_escort_requests(e, p.addr());
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008dfa10, &args![p, actor]);

    let _ = calls_to(e, PACKAGE_RADIUS_ACTOR_TO_LOCATION);

    let _ = package;

    global_word(e, PLAYER_POINTER, 0x9999);
    returning_float(e, POINT_SQUARED_LENGTH, 100_000.0);
    clear_escort_requests(e, p.addr());
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008dfa10, &args![p, actor]);

    returning_float(e, POINT_SQUARED_LENGTH, 100.0);
    returning(e, PROCESS_IS_CURRENT_WEAPON_GRENADE, 1);
    clear_escort_requests(e, p.addr());
    if stage == 2 {
        return args![p, actor].to_vec();
    }

    e.call(0x008dfa10, &args![p, actor]);

    returning(e, PROCESS_IS_CURRENT_WEAPON_GRENADE, 0);
    returning(e, PACKAGE_TEST_67A480, 1);
    clear_escort_requests(e, p.addr());
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_escort_waits_while_the_escorted_actor_is_far(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, escorted, _package) = escort_run_world(e);
    escort_with_escorted_actor(e, p, escorted, false);

    returning(e, ACTOR_IS_PATHING_COMPLETE, 0);
    clear_escort_requests(e, p.addr());
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008dfa10, &args![p, actor]);

    returning(e, ACTOR_IS_PATHING_COMPLETE, 1);
    clear_escort_requests(e, p.addr());
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008dfa10, &args![p, actor]);

    returning_float(e, POINT_SQUARED_LENGTH, 100.0);
    returning(e, ACTOR_CURRENT_PACKAGE, 0x9a00);
    returning(e, PACKAGE_IS_INTERRUPT, 1);
    returning(e, ACTOR_IS_PATHING_COMPLETE, 0);
    clear_escort_requests(e, p.addr());
    if stage == 2 {
        return args![p, actor].to_vec();
    }

    e.call(0x008dfa10, &args![p, actor]);

    returning(e, PACKAGE_IS_INTERRUPT, 0);
    clear_escort_requests(e, p.addr());
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_escort_ends_the_escorted_actors_created_package(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, escorted, package) = escort_run_world(e);
    escort_with_escorted_actor(e, p, escorted, false);
    returning_float(e, POINT_SQUARED_LENGTH, 100.0);

    returning(e, PACKAGE_LOCATION_WORD, 0x3000);
    give_vtable(e, package, PACKAGE_TABLE, &[(0x13c, 1)]);

    let target_process =
        object_with_slots(e, TARGET_PROCESS_TABLE, &[(0x22c, 0x9c00), (0x27c, 0x9b00)]);
    give_vtable(
        e,
        target_process,
        TARGET_PROCESS_TABLE,
        &[(0x288, 0), (0x234, 0)],
    );
    e.register_double(ACTOR_PROCESS, move |_, a| {
        ret(if a[0] == escorted { target_process } else { 0 })
    });
    returning(e, PACKAGE_WORD_AT_0X18, 6);
    returning(e, PACKAGE_GET_IS_CREATED, 1);
    clear_escort_requests(e, p.addr());
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008dfa10, &args![p, actor]);

    let order = call_order(e);
    let _ = &order[order.len() - 3..];

    returning(e, PACKAGE_WORD_AT_0X18, 5);
    returning(e, ACTOR_IS_PATHING_COMPLETE, 0);
    clear_escort_requests(e, p.addr());
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008dfa10, &args![p, actor]);

    returning(e, PACKAGE_WORD_AT_0X18, 6);
    returning(e, PACKAGE_GET_IS_CREATED, 0);
    returning(e, ACTOR_IS_PATHING_COMPLETE, 1);
    clear_escort_requests(e, p.addr());
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_escort_hands_an_item_to_a_container(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _package, _item, _entry) = escort_carrying_world(e);
    let _ = e.call(PACKAGE_LOCATION_GET_REFERENCE, &args![0u32]).u32();

    clear_escort_requests(e, p.addr());
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008dfa10, &args![p, actor]);

    clear_escort_requests(e, p.addr());
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_escort_hands_an_item_to_the_actor(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _package, _item, _entry) = escort_carrying_world(e);

    let location = object_with_slots(e, OTHER_TABLE, &[(0x1f4, 0x5551)]);
    returning(e, PACKAGE_LOCATION_GET_REFERENCE, 0);
    e.mem.set_u32(p.addr() + 0x44, location);
    returning(e, REFERENCE_HAS_CONTAINER, 0);
    global_word(e, FORM_WORD_A, 0x9999);
    global_word(e, FORM_WORD_B, 0x8888);
    clear_escort_requests(e, p.addr());
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008dfa10, &args![p, actor]);

    clear_escort_requests(e, p.addr());
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008dfa10, &args![p, actor]);

    returning(e, REFERENCE_GET_FORM, 0x1111);
    clear_escort_requests(e, p.addr());
    if stage == 2 {
        return args![p, actor].to_vec();
    }

    e.call(0x008dfa10, &args![p, actor]);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_escort_takes_the_next_objects_to_acquire(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _package, _item, _entry) = escort_carrying_world(e);
    list_doubles(e);
    returning(e, PACKAGE_TARGET_WORD, 0x6600);
    returning(e, PACKAGE_TARGET_GET_OBJECT_TYPE, 0xc);

    p.addr();
    e.set(p, HighProcess::bActivateAnim, 1);

    let first = e.mem.alloc(0x10);
    e.mem.set_u32(first, 0xa001);
    e.mem.set_u32(first + 4, 0xb001);
    let second = e.mem.alloc(0x10);
    e.mem.set_u32(second, 0xa002);
    e.mem.set_u32(second + 4, 0xb002);
    fill_list(e, p.addr() + 0x5c, &[first, second]);
    let next_item = escort_item(e, 0xe001);
    returning(e, REFERENCE_GET_INVENTORY_ITEM, next_item);
    clear_escort_requests(e, p.addr());
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008dfa10, &args![p, actor]);

    let _ = calls_to(e, ITEM_DELETE);

    give_vtable(e, actor, ACTOR_TABLE, &[(0x218, 1)]);
    fill_list(e, p.addr() + 0x5c, &[]);
    e.set(p, HighProcess::bActivateAnim, 1);
    clear_escort_requests(e, p.addr());
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008dfa10, &args![p, actor]);

    give_vtable(e, p.addr(), PROCESS_TABLE, &[(0x22c, 0x9d00)]);
    returning(e, PACKAGE_FLAG_200000, 1);
    e.set(p, HighProcess::bActivateAnim, 1);
    clear_escort_requests(e, p.addr());
    if stage == 2 {
        return args![p, actor].to_vec();
    }

    e.call(0x008dfa10, &args![p, actor]);

    give_vtable(e, actor, ACTOR_TABLE, &[(0x218, 0), (0x21c, 1)]);
    e.set(p, HighProcess::bActivateAnim, 1);
    clear_escort_requests(e, p.addr());
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_escort_waits_for_the_special_idle_to_finish(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _package, _item, _entry) = escort_carrying_world(e);

    give_vtable(e, actor, ACTOR_TABLE, &[(0x1e4, 0x7100)]);
    returning(e, ANIMATION_SPECIAL_IDLE_DONE_PLAYING, 0);
    e.set(p, HighProcess::bActivateAnim, 1);
    clear_escort_requests(e, p.addr());
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008dfa10, &args![p, actor]);

    e.set(p, HighProcess::bActivateAnim, 0);
    clear_escort_requests(e, p.addr());
    args![p, actor].to_vec()
}

fn prepare_test_high_process_can_set_action_head_track_target(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let proc = e.mem.alloc(0x500);
    e.mem.set_u8(proc + HEAD_FLAGS, 1);
    if stage == 0 {
        return args![proc].to_vec();
    }

    e.call(0x0090_1460, &args![proc]);
    e.mem.set_u8(proc + HEAD_FLAGS + 5, 1);
    args![proc].to_vec()
}

fn prepare_test_high_process_process_follow_early_exits(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (p, actor, _package) = follow_main_world(e);

    returning(e, PACKAGE_FLAG_10000, 1);
    if stage == 0 {
        return args![p, actor, 1, u32::MAX, 0].to_vec();
    }

    e.call(0x008e0f80, &args![p, actor, 1, u32::MAX, 0]);

    returning(e, PACKAGE_FLAG_10000, 0);
    give_vtable(e, actor, ACTOR_TABLE, &[(ACTOR_SLOT_STATE, 4)]);
    args![p, actor, 1, u32::MAX, 0].to_vec()
}

fn prepare_test_high_process_process_follow_without_a_target_ends_the_package(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _package) = follow_main_world(e);
    if stage == 0 {
        return args![p, actor, 1, u32::MAX, 0].to_vec();
    }

    e.call(0x008e0f80, &args![p, actor, 1, u32::MAX, 0]);

    args![p, actor, 0, u32::MAX, 0].to_vec()
}

fn prepare_test_high_process_process_follow_dead_target(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (p, actor, _package) = follow_main_world(e);
    let target = object_with_slots(
        e,
        OTHER_TABLE,
        &[(ACTOR_SLOT_0X22C, 1), (ACTOR_SLOT_IS_ACTOR, 1)],
    );
    e.mem.set_u32(p.addr() + LOW_TARGET, target);

    returning(e, PACKAGE_GET_IS_CREATED, 1);
    if stage == 0 {
        return args![p, actor, 1, u32::MAX, 0].to_vec();
    }

    e.call(0x008e0f80, &args![p, actor, 1, u32::MAX, 0]);

    returning(e, PACKAGE_GET_IS_CREATED, 0);
    returning(e, PACKAGE_TARGET_GET_TYPE, 0);
    if stage == 1 {
        return args![p, actor, 1, u32::MAX, 0].to_vec();
    }

    e.call(0x008e0f80, &args![p, actor, 1, u32::MAX, 0]);

    returning(e, PACKAGE_TARGET_GET_TYPE, 2);
    args![p, actor, 1, u32::MAX, 0].to_vec()
}

fn prepare_test_high_process_aim_at_target(e: &mut Engine, stage: u32) -> Vec<u32> {
    for (index, value) in [0.0f32, 0.0, 0.0].into_iter().enumerate() {
        global(e, 0x011f_426c + 4 * index as u32, value.to_bits());
    }
    global(e, 0x0108_8250, 0.5f32.to_bits());
    let attacker = e.mem.alloc(0x100);
    let target = e.mem.alloc(0x100);
    let this = e.mem.alloc(0x500);

    if stage == 0 {
        return args![this, attacker, 0u32, 0u8].to_vec();
    }

    actions_stub(e, 0x008a_1710, 0);
    let attacker_location = e.mem.alloc(12);
    let target_location = e.mem.alloc(12);
    e.mem.set_f32(target_location, 1.5);
    e.mem.set_f32(target_location + 4, 2.5);
    e.mem.set_f32(target_location + 8, 3.5);
    actions_stub(e, 0x009a_8050, attacker_location);
    actions_stub(e, 0x009a_8600, target_location);
    actions_stub(e, 0x008b_3cd0, 0);
    actions_stub(e, 0x009a_6ae0, 1);
    if stage == 1 {
        return args![this, attacker, target, 0u8].to_vec();
    }

    let weapon = e.mem.alloc(0x200);
    e.mem.set_f32(weapon + 0x170, 4.0);
    actions_stub(e, 0x008a_1710, weapon);
    actions_stub(e, 0x0052_5a90, 0);
    actions_stub(e, 0x0052_57a0, attacker_location);
    actions_stub(e, 0x0064_50c0, 0);
    let setting = e.mem.alloc(4);
    e.mem.set_f32(setting, 2.0);
    e.register_double(0x0040_3e20, move |_, _| actions_ret(setting));
    let attacker_vtable = vtable(e, &[(0x1f4, 0x00aa_ae00)]);
    actions_stub(e, 0x00aa_ae00, attacker_location);
    e.mem.set_u32(attacker, attacker_vtable);
    actions_stub(e, 0x0043_9ef0, 0);
    stub_float(e, 0x004a_7290, 100.0);
    actions_stub(e, 0x008b_b650, 0);
    actions_stub(e, 0x009a_6d70, 1);
    args![this, attacker, target, 0u8].to_vec()
}

fn prepare_aiming_keeps_its_points_at_the_exe_frame_offsets(e: &mut Engine) -> Vec<u32> {
    for (index, value) in [0.0f32, 0.0, 0.0].into_iter().enumerate() {
        global(e, 0x011f_426c + 4 * index as u32, value.to_bits());
    }
    let attacker = e.mem.alloc(0x100);
    let target = e.mem.alloc(0x100);
    let this = e.mem.alloc(0x500);
    actions_stub(e, 0x008a_1710, 0);
    let attacker_location = e.mem.alloc(12);
    let target_location = e.mem.alloc(12);
    actions_stub(e, 0x009a_8050, attacker_location);
    actions_stub(e, 0x009a_8600, target_location);
    actions_stub(e, 0x008b_3cd0, 0);
    actions_stub(e, 0x009a_6ae0, 1);
    let _ = next_frame(e, 0x84);
    args![this, attacker, target, 0u8].to_vec()
}

fn prepare_test_high_process_get_last_position_detected(e: &mut Engine, stage: u32) -> Vec<u32> {
    for (index, value) in [7.0f32, 8.0, 9.0].into_iter().enumerate() {
        global(e, 0x011f_426c + 4 * index as u32, value.to_bits());
    }
    let state = e.mem.alloc(0x24);
    e.mem.set_f32(state + 0xc, 1.0);
    e.mem.set_f32(state + 0x10, 2.0);
    e.mem.set_f32(state + 0x14, 3.0);
    let found = detection_process(e, state);
    let out = e.mem.alloc(12);
    if stage == 0 {
        return args![found, out, 0x55u32, 0u32].to_vec();
    }

    let _ = e.call(0x008f_6820, &args![found, out, 0x55u32, 0u32]);

    let missing = detection_process(e, 0);
    args![missing, out, 0x55u32, 0u32].to_vec()
}

fn prepare_test_high_process_clear_acquire_list(e: &mut Engine, stage: u32) -> Vec<u32> {
    let p = block(e);
    let list = p.addr() + 0x5c;
    e.mem.set_u32(list, 0x1000);
    list_and_pointer_doubles(e);

    let rounds = std::rc::Rc::new(std::cell::Cell::new(0u32));
    let seen = rounds.clone();
    e.register_double(0x0082_56d0, move |_, _| {
        seen.set(seen.get() + 1);
        ret((seen.get() > 2) as u32)
    });
    stub(e, &[0x007b_3fa0]);
    let holders = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let kept = holders.clone();
    e.register_double(LIST_REMOVE_ITEM, move |e, a| {
        kept.borrow_mut().push((a[0], e.mem.u32(a[1])));
        ret(0)
    });
    if stage == 0 {
        return args![p].to_vec();
    }

    e.call(0x008da600, &args![p]);

    e.mem.set_u32(list, 0);
    rounds.set(1);
    args![p].to_vec()
}

fn prepare_test_high_process_get_who_detects_me(e: &mut Engine) -> Vec<u32> {
    actions_list_doubles(e);
    let this = e.mem.alloc(0x500);
    let first = detection_state_for(e, 0xa1, 5);
    let second = detection_state_for(e, 0xa2, 7);
    let list = make_list(e, &[first, second]);
    e.mem.set_u32(this + 0x260, list);
    args![this, 0u32].to_vec()
}

fn prepare_test_high_process_clear_avoid_areas(e: &mut Engine, stage: u32) -> Vec<u32> {
    let s = scene(e);
    let process = s.process;
    if stage == 0 {
        return args![process].to_vec();
    }

    e.call(0x0090_4160, &args![process]);

    let one = avoid_area(e, 0x8001);
    let two = avoid_area(e, 0x8002);
    let list = e.mem.alloc(8);
    state_fill_list(e, list, &[one, two]);
    e.mem.set_u32(process + 0x44c, list);
    args![process].to_vec()
}

fn prepare_test_high_process_create_avoid_array(e: &mut Engine, stage: u32) -> Vec<u32> {
    let s = scene(e);
    let (process, actor) = (s.process, s.actor);
    e.register_double(ARRAY_ALLOCATE, |e, _a| word(e.mem.alloc(0x18)));
    e.register_double(0x006e_3850, move |_, a| word(a[0]));

    e.register_double(0x0090_5a10, |e, a| {
        let buffer = e.mem.alloc(0x48);
        e.mem.set_u32(a[0] + 4, buffer);
        word(0)
    });
    if stage == 0 {
        return args![process, actor].to_vec();
    }

    e.call(0x0090_4450, &args![process, actor]);
    e.register_double(0x008b_cc80, |_, _| word(1));
    if stage == 1 {
        return args![process, actor].to_vec();
    }

    e.call(0x0090_4450, &args![process, actor]);

    let area = e.mem.alloc(0x34);
    for i in 0..9 {
        e.mem.set_u32(area + 4 * i, 0x100 + i);
    }
    let list = e.mem.alloc(8);
    state_fill_list(e, list, &[area]);
    e.mem.set_u32(process + 0x44c, list);
    if stage == 2 {
        return args![process, actor].to_vec();
    }

    let result = e.call(0x0090_4450, &args![process, actor]).u32();

    let _ = e.mem.u32(result + 4);
    for _i in 0..9 {}

    e.mem.set_u32(list, 0);
    args![process, actor].to_vec()
}

fn prepare_test_bst_common_ll_message_queue_actor_pathing_message_do_try_push(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    bare(e);
    let queue = e.mem.alloc(0x14);
    if stage == 0 {
        return args![queue, 0x77u32].to_vec();
    }

    e.call(0x0090_56f0, &args![queue, 0x77u32]);
    let free_list = e.mem.alloc(0x10);
    e.mem.set_u32(queue + 8, free_list);

    push_scene(e, 0);
    if stage == 1 {
        return args![queue, 0x77u32].to_vec();
    }

    e.call(0x0090_56f0, &args![queue, 0x77u32]);

    let first = e.mem.alloc(0x10);
    push_scene(e, first);
    if stage == 2 {
        return args![queue, 0x77u32].to_vec();
    }

    e.call(0x0090_56f0, &args![queue, 0x77u32]);

    let second = e.mem.alloc(0x10);
    push_scene(e, second);
    args![queue, 0x78u32].to_vec()
}

fn prepare_guard_notification_0(e: &mut Engine) -> Vec<u32> {
    let (s, activated) = activation_scene(e, 0xe4, 0x29, 0x7000);
    let process = s.process;
    args![process, 0x6001u32, activated, 0x7000u32].to_vec()
}

fn prepare_guard_notification_1(e: &mut Engine) -> Vec<u32> {
    let (s, activated) = activation_scene(e, 4, 0x29, 0x7000);
    let process = s.process;
    args![process, 0x6001u32, activated, 0x7000u32].to_vec()
}

fn prepare_guard_notification_2(e: &mut Engine) -> Vec<u32> {
    let (s, activated) = activation_scene(e, 0xe4, 0x28, 0x7000);
    let process = s.process;
    args![process, 0x6001u32, activated, 0x7000u32].to_vec()
}

fn prepare_guard_notification_3(e: &mut Engine) -> Vec<u32> {
    let (s, activated) = activation_scene(e, 0xe4, 0x29, 0x7001);
    let process = s.process;
    args![process, 0x6001u32, activated, 0x7000u32].to_vec()
}

fn prepare_guard_notification_4(e: &mut Engine) -> Vec<u32> {
    let (s, activated) = activation_scene(e, 0xe4, 0x29, 0x7000);
    let process = s.process;
    args![process, 0x7000u32, activated, 0x7000u32].to_vec()
}

fn prepare_guard_notification_5(e: &mut Engine) -> Vec<u32> {
    let (s, activated) = activation_scene(e, 0xe4, 0x29, 0x7000);
    let process = s.process;
    slot_ret(e, OTHER_VT, 0x100, 0);
    args![process, 0x6001u32, activated, 0x7000u32].to_vec()
}

fn prepare_guard_notification_6(e: &mut Engine) -> Vec<u32> {
    let (s, activated) = activation_scene(e, 0xe4, 0x29, 0x7000);
    let process = s.process;
    e.register_double(0x008b_0670, |_, _| word(0));
    args![process, 0x6001u32, activated, 0x7000u32].to_vec()
}

fn prepare_test_high_process_process_eat_stops_in_state_9(e: &mut Engine) -> Vec<u32> {
    let (p, actor, _package) = eat_world(e);
    give_vtable(e, actor, ACTOR_TABLE, &[(ACTOR_SLOT_STATE, 9)]);
    args![p, actor, 0].to_vec()
}

fn prepare_test_high_process_process_eat_eats_the_food_on_the_ground(e: &mut Engine) -> Vec<u32> {
    let (p, actor, _package) = eat_world(e);

    returning(e, PACKAGE_GET_LOCATION_REFERENCE, 0x5000);
    returning(e, REFERENCE_GET_FORM, 0x6000);
    returning(e, FORM_TYPE_BYTE, 0x1d);
    returning(e, REFERENCE_EXTRA_DATA, 0x7000);
    args![p, actor, 0].to_vec()
}

fn prepare_test_high_process_process_eat_without_food_or_furniture(e: &mut Engine) -> Vec<u32> {
    let (p, actor, _package) = eat_world(e);

    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(SLOT_GET_CURRENT_ACTION_COMPLETE, 0)],
    );
    give_vtable(e, actor, ACTOR_TABLE, &[(ACTOR_SLOT_0X218, 1)]);
    returning(e, ACTOR_GET_BEST_FOOD_ITEM, 0x8000);
    returning(e, WORD_AT_8, 0x9000);
    global_f32(e, NO_LIMIT_FLOAT, -1.0);
    args![p, actor, 0].to_vec()
}

fn prepare_test_process_back_up_needs_a_back_up_package(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (p, actor, _package) = back_up_world(e);

    e.register_double(RT_DYNAMIC_CAST, |_, _| ret(0));
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e7c70, &args![p, actor]);

    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(SLOT_GET_PACKAGE_THAT_IS_RUNNING, 0)],
    );
    e.register_double(RT_DYNAMIC_CAST, |_, a| ret(a[0]));
    args![p, actor].to_vec()
}

fn prepare_test_process_back_up_arrival_ends_the_move(e: &mut Engine) -> Vec<u32> {
    let (p, actor, _package) = back_up_world(e);

    returning(e, ACTOR_IS_PATHING_COMPLETE, 1);
    give_vtable(e, actor, ACTOR_TABLE, &[(ACTOR_SLOT_CAN_SEE_POSITION, 1)]);
    e.mem.set_f32(p.addr() + 0x198, 4.0);
    args![p, actor].to_vec()
}

fn prepare_test_process_back_up_builds_a_request_to_the_position(e: &mut Engine) -> Vec<u32> {
    let (p, actor, package) = back_up_world(e);
    returning(e, ACTOR_IS_PATHING_COMPLETE, 1);
    returning(e, ACTOR_SET_PATHFINDING_GOAL_REQUEST, 1);
    returning(e, PACKAGE_LOCATION_WORLD, 0xaa);
    returning(e, PACKAGE_LOCATION_CELL, 0xbb);
    returning_float(e, PACKAGE_RADIUS_ACTOR_TO_LOCATION, 12.0);
    e.register_double(PATHING_REQUEST_CONSTRUCTOR, |_, a| ret(a[0]));
    let _ = package;
    args![p, actor].to_vec()
}

fn prepare_test_process_back_up_sets_the_movement_animation_for_other_actors(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _package) = back_up_world(e);
    returning_float(e, PACKAGE_RADIUS_ACTOR_TO_LOCATION, 30.0);
    returning_float(e, ACTOR_DISTANCE_TO_POINT, 300.0);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e7c70, &args![p, actor]);

    global_word(e, PLAYER_POINTER, actor);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_set_actors_detection_event(e: &mut Engine, stage: u32) -> Vec<u32> {
    let s = scene(e);
    let process = s.process;
    let reference = e.mem.alloc(0x40);
    e.register_double(0x008f_db10, |_, a| word(a[0]));
    e.register_double(0x0043_5dd0, |_, _| float(12.5));
    e.register_double(0x0043_5de0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });

    let previous = e.mem.alloc(0x1c);
    e.mem.set_u32(process + 0x3dc, previous);
    if stage == 0 {
        return args![process, 0xdeadu32, 1.0f32, 2.0f32, 3.0f32, 77u32, 0xbeefu32, reference]
            .to_vec();
    }

    e.call(
        0x0090_3e40,
        &args![process, 0xdeadu32, 1.0f32, 2.0f32, 3.0f32, 77u32, 0xbeefu32, reference],
    );

    let _ = e.mem.u32(process + 0x3dc);

    let s = scene(e);
    let process = s.process;
    e.register_double(0x008f_db10, |_, a| word(a[0]));
    e.register_double(0x0043_5dd0, |_, _| float(1.0));
    args![process, 0u32, 0.0f32, 0.0f32, 0.0f32, 5u32, 0u32, 0u32].to_vec()
}

fn prepare_test_high_process_insert_into_detection_list(e: &mut Engine, stage: u32) -> Vec<u32> {
    actions_list_doubles(e);

    let location = e.mem.alloc(12);
    e.mem.set_f32(location, 1.0);
    e.mem.set_f32(location + 4, 2.0);
    e.mem.set_f32(location + 8, 3.0);
    e.register_double(0x00aa_aa10, move |_, _| actions_ret(location));
    let actor_vtable = vtable(e, &[(0x1f4, 0x00aa_aa10)]);
    let actor = object(e, 0x40, actor_vtable);
    stub_float(e, 0x0043_5dd0, 12.5);
    e.register_double(0x0043_5de0, |e, a| {
        e.mem.set_f32(a[0], f32::from_bits(a[1]));
        actions_ret(0)
    });
    let this = e.mem.alloc(0x500);
    let thread_list = e.mem.alloc(8);
    let who_list = e.mem.alloc(8);
    e.mem.set_u32(this + 0x268, thread_list);
    e.mem.set_u32(this + 0x26c, who_list);
    if stage == 0 {
        return args![this, actor, 3u32, 1u8, 4i32, 0i32, 1u8, 1u8].to_vec();
    }

    let _ = e
        .call(
            0x008f_62b0,
            &args![this, actor, 3u32, 1u8, 4i32, 0i32, 1u8, 1u8],
        )
        .u32();

    args![this, actor, 0u32, 0u8, 0i32, 1i32, 0u8, 0u8].to_vec()
}

fn prepare_test_high_process_compute_allow_sandbox_conversation(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let t = talk(e);
    let (process, actor, player) = (t.s.process, t.s.actor, t.s.player);
    if stage == 0 {
        return args![process, actor, 0u32].to_vec();
    }

    e.call(0x0090_4c80, &args![process, actor, 0u32]);
    if stage == 1 {
        return args![process, actor, actor].to_vec();
    }

    if stage == 2 {
        return args![process, actor, player].to_vec();
    }

    let t = talk(e);
    let (process, actor, candidate) = (t.s.process, t.s.actor, t.candidate);
    let spoke = e.mem.alloc(8);
    e.mem.set_u32(spoke, 0x4444);
    e.mem.set_u32(process + 0x264, spoke);
    e.mem.set_f32(process + 0x2a0, 0.5);
    e.mem.set_f32(FRAME_CELL, 1.0);
    args![process, actor, candidate].to_vec()
}

fn prepare_sandbox_conversation_0(e: &mut Engine) -> Vec<u32> {
    let t = talk(e);

    let (process, actor, candidate) = (t.s.process, t.s.actor, t.candidate);
    args![process, actor, candidate].to_vec()
}

fn prepare_sandbox_conversation_1(e: &mut Engine) -> Vec<u32> {
    let t = talk(e);
    e.register_double(0x0043_7b90, |_, _| word(1));
    let (process, actor, candidate) = (t.s.process, t.s.actor, t.candidate);
    args![process, actor, candidate].to_vec()
}

fn prepare_sandbox_conversation_2(e: &mut Engine) -> Vec<u32> {
    let t = talk(e);
    slot_ret(e, PROCESS_VT, 0x1f4, 0);
    let (process, actor, candidate) = (t.s.process, t.s.actor, t.candidate);
    args![process, actor, candidate].to_vec()
}

fn prepare_sandbox_conversation_3(e: &mut Engine) -> Vec<u32> {
    let t = talk(e);
    e.register_double(0x005f_65d0, |_, _| word(1));
    let (process, actor, candidate) = (t.s.process, t.s.actor, t.candidate);
    args![process, actor, candidate].to_vec()
}

fn prepare_sandbox_conversation_4(e: &mut Engine) -> Vec<u32> {
    let t = talk(e);

    e.register_double(0x0093_44a0, |_, _| word(0x9000));
    e.register_double(0x0096_11e0, |_, _| word(0x25));

    let (process, actor, candidate) = (t.s.process, t.s.actor, t.candidate);
    args![process, actor, candidate].to_vec()
}

fn prepare_sandbox_conversation_5(e: &mut Engine) -> Vec<u32> {
    let t = talk(e);

    e.register_double(0x0093_44a0, |_, _| word(0x9000));
    e.register_double(0x0096_11e0, |_, _| word(0x25));
    e.register_double(0x0090_1c50, |_, _| word(1));

    let (process, actor, candidate) = (t.s.process, t.s.actor, t.candidate);
    args![process, actor, candidate].to_vec()
}

fn prepare_test_process_surface_one_hour(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (p, actor, _package) = travel_world(e);
    global_f32(e, SURFACE_HEIGHT_OFFSET, 25.0);
    returning_float(e, REFERENCE_WATER_HEIGHT, 100.0);
    stub(e, &[PATHING_REQUEST_SET_RADIUS]);
    e.register_double(PATHING_REQUEST_CONSTRUCTOR, |_, a| ret(a[0]));
    returning(e, REFERENCE_GET_WORLD_SPACE, 0xaa);
    returning(e, REFERENCE_PATHING_CELL, 0xbb);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(SLOT_CLEAR_RUN_ONCE_PACKAGE, 0)],
    );

    if stage == 0 {
        return args![p, 0u32].to_vec();
    }

    e.call(0x008eeac0, &args![p, 0u32]);

    args![p, actor].to_vec()
}

fn prepare_test_fn_008e3dc0_adds_a_random_offset(e: &mut Engine, stage: u32) -> Vec<u32> {
    let out = e.mem.alloc(0x10);

    random_offset_world(e, vec![0.5, 0.25, 0.75, 0.5]);
    if stage == 0 {
        return args![out, 10.0f32, 20.0f32, 30.0f32, 2.0f32, 1.0f32, 1u32].to_vec();
    }

    let _ = e
        .call(
            0x008e3dc0,
            &args![out, 10.0f32, 20.0f32, 30.0f32, 2.0f32, 1.0f32, 1u32],
        )
        .u32();

    random_offset_world(e, vec![0.5, 0.25, 0.1]);
    args![out, 0.0f32, 0.0f32, 0.0f32, 2.0f32, 1.0f32, 0u32].to_vec()
}

fn prepare_test_high_process_can_attack_refuses_for_two_anim_groups(e: &mut Engine) -> Vec<u32> {
    let animation = e.mem.alloc(0x200);
    for (action, group, _expected) in [
        (2, 0xe2, false),
        (5, 0xf0, false),
        (2, 0x10, true),
        (5, 0x11, true),
    ] {
        let p = attack_world(e, action, animation);
        returning(e, 0x0049_1040, 0x600);
        returning(e, 0x0048_f7f0, 0x700);
        returning(e, 0x005f_2420, group);

        e.call(0x008da2a0, &args![p]);
    }

    let p = attack_world(e, 2, animation);
    args![p].to_vec()
}

fn prepare_test_high_process_can_attack_checks_the_animation_and_the_players_pipboy(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let animation = e.mem.alloc(0x200);
    let p = attack_world(e, 3, animation);
    returning(e, 0x0088_46c0, 1);
    if stage == 0 {
        return args![p].to_vec();
    }

    e.call(0x008da2a0, &args![p]);
    returning(e, 0x0088_46c0, 0);
    if stage == 1 {
        return args![p].to_vec();
    }

    e.call(0x008da2a0, &args![p]);

    returning(e, ACTOR_PROCESS, p.addr());
    returning(e, 0x0096_7ae0, 1);
    if stage == 2 {
        return args![p].to_vec();
    }

    e.call(0x008da2a0, &args![p]);

    returning(e, 0x0096_7ae0, 0);
    args![p].to_vec()
}

fn prepare_test_high_process_can_attack_asks_the_animations_idle_form_for_other_processes(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let animation = e.mem.alloc(0x200);
    let held = 0x00ee_0000;
    e.mem.set_u32(animation + 0x124, held);
    let p = attack_world(e, 3, animation);
    returning(e, 0x0055_b980, 0x900);
    returning(e, 0x005f_f260, 1);
    if stage == 0 {
        return args![p].to_vec();
    }

    e.call(0x008da2a0, &args![p]);

    returning(e, 0x005f_f260, 0);
    if stage == 1 {
        return args![p].to_vec();
    }

    e.call(0x008da2a0, &args![p]);

    returning(e, 0x0055_b980, 0);
    args![p].to_vec()
}

fn prepare_test_high_process_can_force_greet_early_refusals(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, other, _player) = force_greet_world(e, -1);
    if stage == 0 {
        return args![p, other].to_vec();
    }

    e.call(0x008da420, &args![p, other]);

    returning(e, 0x0052_5430, 1);
    if stage == 1 {
        return args![p, other].to_vec();
    }

    e.call(0x008da420, &args![p, other]);

    returning(e, 0x0052_5430, 0);
    returning(e, 0x0088_c600, 0);
    args![p, other].to_vec()
}

fn prepare_test_high_process_can_force_greet_looks_at_the_players_package_and_state(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, other, _player) = force_greet_world(e, -1);

    returning(e, 0x0093_44a0, 0x600);
    returning(e, PACKAGE_TYPE, 6);
    if stage == 0 {
        return args![p, other].to_vec();
    }

    e.call(0x008da420, &args![p, other]);
    returning(e, PACKAGE_TYPE, 5);
    args![p, other].to_vec()
}

fn prepare_test_high_process_can_force_greet_compares_the_players_level(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, other, _player) = force_greet_world(e, -1);
    if stage == 0 {
        return args![p, other].to_vec();
    }

    e.call(0x008da420, &args![p, other]);

    returning_float(e, 0x0088_5560, 0.875);
    if stage == 1 {
        return args![p, other].to_vec();
    }

    e.call(0x008da420, &args![p, other]);
    returning_float(e, 0x0088_5560, 0.874);
    if stage == 2 {
        return args![p, other].to_vec();
    }

    e.call(0x008da420, &args![p, other]);
    returning_float(e, 0x0088_5560, f64::NAN);
    args![p, other].to_vec()
}

fn prepare_test_high_process_react_to_combat_situation_queues_a_spectator(
    e: &mut Engine,
) -> Vec<u32> {
    let (process, a, b) = react_scene(e);
    args![process, a, b].to_vec()
}

fn prepare_test_high_process_react_to_combat_situation_declines(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (process, a, b) = react_scene(e);
    actions_stub(e, 0x008b_0970, 1);
    if stage == 0 {
        return args![process, a, b].to_vec();
    }

    e.call(0x008f_fe50, &args![process, a, b]);

    let (process, a, b) = react_scene(e);
    actions_stub(e, 0x008b_06d0, 1);
    if stage == 1 {
        return args![process, a, b].to_vec();
    }

    e.call(0x008f_fe50, &args![process, a, b]);

    let (process, a, b) = react_scene(e);
    stub_float(e, 0x0057_23b0, 150.0);
    if stage == 2 {
        return args![process, a, b].to_vec();
    }

    e.call(0x008f_fe50, &args![process, a, b]);

    for addr in [0x008a_78f0, 0x008a_61b0, 0x0049_3bb0] {
        let (process, a, b) = react_scene(e);
        actions_stub(e, addr, 1);
        e.call(0x008f_fe50, &args![process, a, b]);
    }

    let (process, a, _) = react_scene(e);
    let bare = slots_object(
        e,
        0x40,
        &[
            (0x42c, 0x00aa_c110, 0x6000),
            (0x428, 0x00aa_c120, 0),
            (0x3f8, 0x00aa_c130, 0x6200),
        ],
    );
    if stage == 3 {
        return args![process, a, bare].to_vec();
    }

    e.call(0x008f_fe50, &args![process, a, bare]);

    global(e, 0x011d_ea3c, bare);
    args![process, a, bare].to_vec()
}

fn prepare_the_combat_reaction_verdict_sits_at_frame_offset_0x20(e: &mut Engine) -> Vec<u32> {
    let (process, a, b) = react_scene(e);
    let _ = next_frame(e, 0x34);
    args![process, a, b].to_vec()
}

fn prepare_test_high_process_compute_can_initiate_dialogue_with_npc(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (proc, actor, other) = initiate_setup(e);
    if stage == 0 {
        return args![proc, actor, other].to_vec();
    }

    e.call(0x0090_1800, &args![proc, actor, other]);

    actions_stub(e, 0x0096_9860, 1);
    if stage == 1 {
        return args![proc, actor, other].to_vec();
    }

    e.call(0x0090_1800, &args![proc, actor, other]);
    actions_stub(e, 0x0096_9860, 0);

    e.mem.set_f32(proc + 0x2a8, 1.0);
    if stage == 2 {
        return args![proc, actor, other].to_vec();
    }

    e.call(0x0090_1800, &args![proc, actor, other]);
    e.mem.set_f32(proc + 0x2a8, 0.0);

    actions_stub(e, 0x008a_78f0, 1);
    if stage == 3 {
        return args![proc, actor, other].to_vec();
    }

    e.call(0x0090_1800, &args![proc, actor, other]);
    actions_stub(e, 0x008a_78f0, 0);
    if stage == 4 {
        return args![proc, actor, actor].to_vec();
    }

    e.call(0x0090_1800, &args![proc, actor, actor]);

    actions_stub(e, 0x00aa_f1f8, 0);
    if stage == 5 {
        return args![proc, actor, other].to_vec();
    }

    e.call(0x0090_1800, &args![proc, actor, other]);
    actions_stub(e, 0x00aa_f1f8, 1);

    e.mem.set_u8(0x011f_1221, 1);
    if stage == 6 {
        return args![proc, actor, other].to_vec();
    }

    e.call(0x0090_1800, &args![proc, actor, other]);
    stub_float(e, 0x0043_5e00, 2.0);
    if stage == 7 {
        return args![proc, actor, other].to_vec();
    }

    e.call(0x0090_1800, &args![proc, actor, other]);
    actions_stub(e, 0x00aa_f504, 0);
    args![proc, actor, other].to_vec()
}

fn prepare_test_fn_008e51b0_counts_down_the_door_timer(e: &mut Engine) -> Vec<u32> {
    let (p, actor) = door_world(e, 0x4000);
    e.mem.set_f32(p.addr() + DOOR_TIMER, 3.0);
    args![p, actor].to_vec()
}

fn prepare_test_fn_008e51b0_without_a_shape_source_gives_no_door(e: &mut Engine) -> Vec<u32> {
    let (p, actor) = door_world(e, 0);
    e.mem.set_f32(p.addr() + DOOR_TIMER, 0.25);
    args![p, actor].to_vec()
}

fn prepare_test_fn_008e51b0_stops_when_the_phantom_is_not_in_the_world(e: &mut Engine) -> Vec<u32> {
    let (p, actor) = door_world(e, 0x4000);
    let phantom = object_with_slots(e, OTHER_TABLE, &[(PHANTOM_SLOT_0X94, 0)]);
    e.mem.set_u32(p.addr() + SHAPE_PHANTOM, phantom);
    e.mem.set_f32(p.addr() + DOOR_TIMER, 0.0);
    args![p, actor].to_vec()
}

fn prepare_test_fn_008e51b0_door_search_keeps_its_locals_in_the_frame(e: &mut Engine) -> Vec<u32> {
    let (p, actor) = door_world(e, 0x4000);
    let phantom = object_with_slots(e, OTHER_TABLE, &[(PHANTOM_SLOT_0X94, 1)]);
    e.mem.set_u32(p.addr() + SHAPE_PHANTOM, phantom);
    e.register_double(HAVOK_VECTOR_TO_POINT, |_, a| ret(a[0]));
    e.map(IDENTITY_MATRIX & !0xfff, 0x1000);
    let node_transform = e.mem.alloc(0x34);
    returning(e, NODE_TRANSFORM, node_transform);
    returning(e, NODE_NEXT, 0);
    e.mem.set_f32(p.addr() + DOOR_TIMER, 0.0);

    let _ = e.next_stack_local(0x274);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_init_load_game(e: &mut Engine) -> Vec<u32> {
    actions_list_doubles(e);
    let (_, _) = stream_doubles(e, 0x71, false);
    actions_stub(e, 0x0092_5490, 0);

    e.register_double(0x0048_39c0, |_, a| actions_ret(a[0]));
    e.register_double(0x00ec_43fb, |_, a| {
        actions_ret(if a[0] == 0x66 { 0 } else { a[0] })
    });
    global(e, 0x0118_3028, 0);
    let this = e.mem.alloc(0x500);
    e.mem.set_u32(this + 0x30c, 0x11);
    e.mem.set_u32(this + 0x2a4, 0x66);
    e.mem.set_u32(this + 0x3f0, 0x33);
    e.mem.set_u32(this + 0x41c, 0x44);
    e.mem.set_u32(this + 0x370, 0x55);

    let good = e.mem.alloc(0x24);
    e.mem.set_u32(good, 0x77);
    let bad = e.mem.alloc(0x24);
    e.mem.set_u32(bad, 0x66);
    let list = make_list(e, &[bad, good]);
    e.mem.set_u32(this + 0x25c, list);
    args![this, 0u32, 0u32, 0u32].to_vec()
}

fn prepare_test_high_process_fire_at_object_cannot_attack(e: &mut Engine) -> Vec<u32> {
    let s = scene(e);
    let (process, actor) = (s.process, s.actor);
    args![process, actor, 0x6000u32].to_vec()
}

fn prepare_test_high_process_update_radiation(e: &mut Engine, stage: u32) -> Vec<u32> {
    let s = scene(e);
    let (process, actor) = (s.process, s.actor);
    e.mem.set_f32(process + 0x43c, 1.5);
    if stage == 0 {
        return args![process, actor, 0.5f32].to_vec();
    }

    e.call(0x0090_3620, &args![process, actor, 0.5f32]);

    let s = scene(e);
    let (process, actor) = (s.process, s.actor);
    slot_ret(e, ACTOR_VT, 0x360, 1);
    state_put_setting(e, RADIATION_CAP_SETTING, 1.5);
    e.register_double(MINIMUM, |_, a| {
        float(f32::from_bits(a[0]).min(f32::from_bits(a[1])))
    });
    e.mem.set_f32(process + 0x43c, 2.0);
    args![process, actor, 1.0f32].to_vec()
}

fn prepare_test_high_process_update_radiation_player(e: &mut Engine) -> Vec<u32> {
    let s = scene(e);
    let (process, player) = (s.process, s.player);
    state_vtable(e, player, OTHER_VT);
    default_slots(e, OTHER_VT);
    slot_ret(e, OTHER_VT, 0x360, 1);
    state_put_setting(e, RADIATION_CAP_SETTING, 1.0);
    e.register_double(MINIMUM, |_, a| float(f32::from_bits(a[0])));
    args![process, player, 0.5f32].to_vec()
}

fn prepare_test_high_process_evaluate_order_acquire_list_keeps_special_forms_and_measures_the_rest(
    e: &mut Engine,
) -> Vec<u32> {
    let (p, _package, actor) = acquire_world(e);

    let special_a_reference = acquire_reference(e, 1, false, false, false);
    let special_a = acquire_typed_entry(e, special_a_reference, 0x2a);
    let special_b_reference = acquire_reference(e, 2, false, false, false);
    let special_b = acquire_typed_entry(e, special_b_reference, 0x2b);
    let plain_reference = acquire_reference(e, 3, false, false, false);
    let plain = acquire_typed_entry(e, plain_reference, 0x10);
    fill_list(e, p.addr() + 0x74, &[special_a, special_b, plain]);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_evaluate_order_acquire_list_package_flags(e: &mut Engine) -> Vec<u32> {
    let (p, package, actor) = acquire_world(e);

    let dead_npc = acquire_reference(e, 1, true, true, true);
    let dead = acquire_typed_entry(e, dead_npc, 0x10);

    let npc = acquire_reference(e, 2, true, true, false);
    let live = acquire_typed_entry(e, npc, 0x10);

    let object = acquire_reference(e, 3, false, false, false);
    let someone = acquire_form(e, 0x10);
    e.mem.set_u32(object + 0x14, someone);
    let owned = acquire_typed_entry(e, object, 0x10);
    e.mem.set_u32(owned + 0x18, 1);
    fill_list(e, p.addr() + 0x74, &[dead, live, owned]);
    e.mem.set_u16(package + 0x24, 0x600);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_evaluate_order_acquire_list_drops_what_is_locked(
    e: &mut Engine,
) -> Vec<u32> {
    let (p, package, actor) = acquire_world(e);
    let someone = acquire_form(e, 0x10);
    let object = acquire_reference(e, 3, false, false, false);
    e.mem.set_u32(object + 0x14, someone);
    let locked = acquire_typed_entry(e, object, 0x10);
    e.mem.set_u32(locked + 0x18, 1);
    let other_object = acquire_reference(e, 4, false, false, false);
    e.mem.set_u32(other_object + 0x14, someone);
    let unlocked = acquire_typed_entry(e, other_object, 0x10);
    e.mem.set_u32(unlocked + 0x18, 2);
    fill_list(e, p.addr() + 0x74, &[locked, unlocked]);
    e.mem.set_u16(package + 0x24, 0x400);
    returning(e, REFERENCE_GET_LOCK, 0x66);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_evaluate_order_acquire_list_prices_what_an_owner_buys(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, package, actor) = acquire_world(e);
    e.mem.set_u16(package + 0x24, 0x100);

    let owner_form = acquire_form(e, 0x2a);
    let object = acquire_reference(e, 3, false, false, false);
    e.mem.set_u32(object + 0x14, owner_form);
    let form = acquire_form(e, 0x10);
    let entry = acquire_entry(e, object, form);
    fill_list(e, p.addr() + 0x74, &[entry]);
    let owner_actor = acquire_reference(e, 5, true, true, false);
    e.register_double(PROCESS_LISTS_GET_ACTOR_REF_IN_HIGH, move |_, _| {
        ret(owner_actor)
    });
    let ai_form = e.mem.alloc(0x100);
    returning(e, REFERENCE_AI_FORM, ai_form);
    returning(e, AI_FORM_SELL_BUYS_ITEM, 1);
    returning(e, PACKAGE_OBJECT_TYPE_FROM_FORM, 5);
    returning(e, ACTOR_GOLD_AMOUNT, 100);
    returning(e, FORM_VALUE, 50);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e2b00, &args![p, actor]);

    returning(e, FORM_VALUE, 150);
    e.mem.set_u32(entry + 0x18, 0);
    e.mem.set_u32(ACQUIRE_ADDED, 0);
    fill_list(e, p.addr() + 0x74, &[entry]);
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e2b00, &args![p, actor]);

    returning(e, PACKAGE_OBJECT_TYPE_FROM_FORM, 0x12);
    e.mem.set_u32(ACQUIRE_ADDED, 0);
    fill_list(e, p.addr() + 0x74, &[entry]);
    if stage == 2 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e2b00, &args![p, actor]);

    returning(e, ACTOR_CREATURE_LIKE, 1);
    e.mem.set_u32(ACQUIRE_ADDED, 0);
    fill_list(e, p.addr() + 0x74, &[entry]);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_evaluate_order_acquire_list_forced_and_creature_actors(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, _package, actor) = acquire_world(e);

    let npc = acquire_reference(e, 2, true, true, false);
    let entry = acquire_typed_entry(e, npc, 0x10);
    fill_list(e, p.addr() + 0x74, &[entry]);
    returning(e, PROCESS_GET_FORCE_NEXT_UPDATE, 1);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e2b00, &args![p, actor]);

    returning(e, PROCESS_GET_FORCE_NEXT_UPDATE, 0);
    fill_list(e, p.addr() + 0x74, &[entry]);
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e2b00, &args![p, actor]);

    give_vtable(e, actor, ACTOR_TABLE, &[(0x21c, 1)]);

    fill_list(e, p.addr() + 0x74, &[entry]);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_avoid_area_wait(e: &mut Engine, stage: u32) -> Vec<u32> {
    let s = avoid_scene(e);
    let (process, actor) = (s.process, s.actor);
    e.register_double(0x008b_3bb0, |_, _| word(1));
    e.mem.set_f32(process + 0x450, 0.0);
    if stage == 0 {
        return args![process, actor].to_vec();
    }

    e.call(0x0090_4540, &args![process, actor]);

    let s = avoid_scene(e);
    let (process, actor) = (s.process, s.actor);
    e.register_double(0x008b_3bb0, |_, _| word(1));
    e.mem.set_f32(process + 0x450, 2.0);
    e.mem.set_f32(FRAME_CELL, 0.5);
    if stage == 1 {
        return args![process, actor].to_vec();
    }

    e.call(0x0090_4540, &args![process, actor]);

    let s = avoid_scene(e);
    let (process, actor) = (s.process, s.actor);
    e.mem.set_f32(process + 0x450, 0.0);
    e.mem.set_f32(FRAME_CELL, 0.25);
    if stage == 2 {
        return args![process, actor].to_vec();
    }

    e.call(0x0090_4540, &args![process, actor]);

    let s = scene(e);
    let (process, actor) = (s.process, s.actor);
    e.mem.set_f32(process + 0x450, 0.0);
    if stage == 3 {
        return args![process, actor].to_vec();
    }

    e.call(0x0090_4540, &args![process, actor]);

    e.mem.set_f32(process + 0x450, 3.0);
    e.mem.set_f32(FRAME_CELL, 1.0);
    args![process, actor].to_vec()
}

fn prepare_test_high_process_process_avoid_area_request(e: &mut Engine, stage: u32) -> Vec<u32> {
    let s = scene(e);
    let (process, actor) = (s.process, s.actor);
    let positions = e.mem.alloc(0x20);
    slot_ret(e, ACTOR_VT, 0x1f4, positions);
    let target = e.mem.alloc(0x40);
    state_vtable(e, target, OTHER_VT);
    default_slots(e, OTHER_VT);
    slot_ret(e, OTHER_VT, 0x1f4, positions);
    on_slot(e, PROCESS_VT, 0x8c, move |e, a| {
        e.mem.set_u32(a[0] + 0x40, target);
        Ret::default()
    });
    state_put_setting(e, AVOID_RADIATION_SETTING, 7.0);
    on_slot(e, ACTOR_VT, 0x2bc, |_, _| float(2.5));
    slot_ret(e, ACTOR_VT, 0x21c, 1);
    slot_ret(e, PROCESS_VT, 0x254, 0x5a5a);

    let base = e.mem.alloc(0x40);
    state_vtable(e, base + 0x30, VALUE_VT);
    on_slot(e, VALUE_VT, 0x28, |_, _| word(0x01));
    e.register_double(0x0041_81e0, move |_, _| word(base));
    if stage == 0 {
        return args![process, actor].to_vec();
    }

    e.call(0x0090_4540, &args![process, actor]);
    let _ = calls(e, 0x006e_5390)[0][0];

    let s = avoid_scene_with_request(e);
    let (process, actor) = (s.process, s.actor);
    args![process, actor].to_vec()
}

fn prepare_test_high_process_save_game_ov2_and_load_game_ov2_round_trip(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    actions_list_doubles(e);
    let (buffer, stream) = buffer_doubles(e, 0x71);
    let this = e.mem.alloc(0x500);
    for offset in (0x290..0x460).step_by(4) {
        e.mem.set_u32(this + offset, 0x0200_0000 + offset);
    }

    let forms: Vec<u32> = (0..8).map(|_| e.mem.alloc(0x20)).collect();
    for (index, offset) in [0x30cu32, 0x2a4, 0x3f0, 0x41c, 0x370, 0x350, 0x2ac]
        .into_iter()
        .enumerate()
    {
        e.mem.set_u32(this + offset, forms[index]);
    }
    for offset in [0x3f8u32, 0x3fc, 0x400, 0x404, 0x408, 0x40c] {
        e.mem.set_u32(this + offset, forms[7]);
    }
    e.mem.set_u32(this + 0x3cc, 0);

    e.mem.set_u32(this + 0x38c, forms[0]);
    let second = e.mem.alloc(8);
    e.mem.set_u32(second, forms[1]);
    e.mem.set_u32(this + 0x390, second);
    e.mem.set_u32(this + 0x394, forms[2]);
    e.mem.set_u32(this + 0x398, 0);
    let spoken = make_list(e, &[forms[3], forms[4]]);
    e.mem.set_u32(this + 0x264, spoken);
    let topic = e.mem.alloc(0x1c);
    e.mem.set_u32(topic, 0x7001);
    e.mem.set_u32(this + 0x368, topic);
    let area = e.mem.alloc(0x34);
    e.mem.set_u32(area, 0x7002);
    let avoid = make_list(e, &[area]);
    e.mem.set_u32(this + 0x44c, avoid);
    let state_a = detection_state_for(e, 0x7003, 0);
    let state_b = detection_state_for(e, 0x7004, 0);
    let detected = make_list(e, &[state_a]);
    let who = make_list(e, &[state_b]);
    e.mem.set_u32(this + 0x25c, detected);
    e.mem.set_u32(this + 0x260, who);
    let event = e.mem.alloc(0x1c);
    e.mem.set_u32(event, 0x7005);
    e.mem.set_u32(this + 0x3dc, event);
    if stage == 0 {
        return args![this, buffer].to_vec();
    }

    e.call(0x008f_c4f0, &args![this, buffer]);
    let _ = e.mem.u32(buffer + 0xc) - stream;

    e.mem.set_u32(buffer + 0xc, stream);
    let fresh = e.mem.alloc(0x500);
    for offset in [0x264u32, 0x25c, 0x260] {
        let head = e.mem.alloc(8);
        e.mem.set_u32(fresh + offset, head);
    }

    let _ = next_frame(e, 0xb8);
    args![fresh, buffer].to_vec()
}

fn prepare_test_high_process_init_load_game_ov2_resolves_everything(e: &mut Engine) -> Vec<u32> {
    let (this, buffer, _actor) = init_scene(e, 0x12);
    e.mem.set_u32(this + 0x30c, 0x11);
    e.mem.set_u32(this + 0x2a4, 0x66);
    e.mem.set_u32(this + 0x3f0, 0x33);
    e.mem.set_u32(this + 0x41c, 0x44);
    e.mem.set_u32(this + 0x370, 0x55);
    e.mem.set_u32(this + 0x2ac, 0x22);
    for (index, id) in [0x61u32, 0, 0x66, 0, 0, 0x62].into_iter().enumerate() {
        e.mem.set_u32(this + 0x3f8 + 4 * index as u32, id);
    }
    inline_list(e, this + 0x38c, &[0x71, 0x66, 0x72]);
    let spoke_to = make_list(e, &[0x81, 0x66]);
    e.mem.set_u32(this + 0x264, spoke_to);
    e.mem.set_u32(this + 0x368, 0x7000);
    let avoid = make_list(e, &[0x9100]);
    e.mem.set_u32(this + 0x44c, avoid);
    let good = detection_state_for(e, 0x77, 0);
    let bad = detection_state_for(e, 0, 0);
    let detected = make_list(e, &[bad, good]);
    e.mem.set_u32(this + 0x25c, detected);
    let other_bad = detection_state_for(e, 0, 0);
    let who_detects = make_list(e, &[other_bad]);
    e.mem.set_u32(this + 0x260, who_detects);
    e.mem.set_u32(this + 0x3dc, 0x6000);
    e.mem.set_u32(this + 0x2e4, 1);
    let cache = e.mem.alloc(0x10);
    e.mem.set_u32(this + 0x428, cache);
    args![this, buffer].to_vec()
}

fn prepare_test_high_process_init_load_game_ov2_old_save_and_player_actor(
    e: &mut Engine,
) -> Vec<u32> {
    let (this, _buffer, _) = init_scene(e, 0x0d);
    e.mem.set_u32(this + 0x2ac, 0x22);
    inline_list(e, this + 0x38c, &[]);
    let spoke_to = make_list(e, &[0x66]);
    e.mem.set_u32(this + 0x264, spoke_to);
    e.mem.set_u32(this + 0x2e4, 1);

    let player_buffer = slots_object(e, 8, &[(0, 0x00aa_c030, 0x0d), (0xc, 0x00aa_c040, 0x5000)]);
    args![this, player_buffer].to_vec()
}

fn prepare_test_high_process_get_save_size(e: &mut Engine, stage: u32) -> Vec<u32> {
    actions_list_doubles(e);
    let (tes, _) = stream_doubles(e, 0x71, true);
    let _ = tes;
    actions_stub(e, 0x0092_4220, 100);
    actions_stub(e, 0x0092_6350, 7);
    let counted = std::rc::Rc::new(std::cell::Cell::new(2u32));
    let counted_source = counted.clone();
    e.register_double(0x005a_e380, move |_, _| actions_ret(counted_source.get()));
    let this = e.mem.alloc(0x500);
    if stage == 0 {
        return args![this, 0x1000_0000u32, 0u32].to_vec();
    }

    let _size = e
        .call(0x008f_a630, &args![this, 0x1000_0000u32, 0u32])
        .u16();

    e.register_double(0x008d_f040, |_, _| actions_ret(0x10));
    e.register_double(0x0086_2110, |_, _| actions_ret(0));
    counted.set(0);
    if stage == 1 {
        return args![this, 0u32, 0u32].to_vec();
    }

    let _ = e.call(0x008f_a630, &args![this, 0u32, 0u32]).u16();

    let flag = e.mem.alloc(4);
    e.mem.set_u8(flag, 1);
    e.register_double(0x0040_8d60, move |_, _| actions_ret(flag));
    actions_stub(e, 0x004f_d3e0, 0);
    args![this, 0u32, 0u32].to_vec()
}

fn prepare_test_create_weapon_acquire_list(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (p, actor, _package) = travel_world(e);
    stub(
        e,
        &[
            LIST_CLEAR,
            PACKAGE_ACQUIRE_RADIUS,
            ENUM_REFERENCES_CLOSE_TO_POINT,
            LIST_IS_EMPTY,
            LIST_ADD_HEAD,
        ],
    );
    e.register_double(NODE_ITEM_ADDRESS, |_, a| ret(a[0]));
    e.register_double(NI_POINTER_GET, |e, a| ret(e.mem.u32(a[0])));
    e.register_double(ITEM_CHANGE_CONSTRUCTOR, |_, a| ret(a[0]));
    let setting = e.mem.alloc(8);
    e.mem.set_f32(setting, 750.0);
    returning(e, SETTING_VALUE, setting);
    returning(e, REFERENCE_PATHING_CELL, 0xcc);
    global_word(e, DATA_HANDLER_GLOBAL, 0x4321);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[
            (SLOT_GET_CURRENT_PACKAGE, 0),
            (SLOT_EVALUATE_ORDER_ACQUIRE_LIST, 0),
        ],
    );

    let entry = e.mem.alloc(0x40);
    e.mem.set_u32(entry + 4, 0x9999);
    e.mem.set_u32(p.addr() + 0x5c, entry);
    e.mem.set_u32(p.addr() + 0x84, 5);
    if stage == 0 {
        return args![p, actor, 7u32].to_vec();
    }

    let _ = e.call(0x008eebf0, &args![p, actor, 7u32]).u32();

    let _ = calls_to(e, ENUM_REFERENCES_CLOSE_TO_POINT);

    let _ = calls_to(e, ITEM_CHANGE_CONSTRUCTOR);

    returning(e, LIST_IS_EMPTY, 1);
    args![p, actor, 7u32].to_vec()
}

fn prepare_test_fn_008f36c0_sets_a_wander_goal(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (p, actor, _player, package) = one_hour_world(e);

    returning(e, REFERENCE_PATHING_CELL, 0xcc);
    returning(e, REFERENCE_GET_WORLD_SPACE, 0xaa);
    returning(e, PACKAGE_PROCEDURE_TYPE, 2);
    returning(e, PACKAGE_DISTANCE_FOR_ACTOR, 250);
    returning(e, INTERFACE_GET_TARGET_REFERENCE, actor);
    returning(e, REFERENCE_NAME, 0x6060);
    e.register_double(CLOSE_POINT_REQUEST_CONSTRUCTOR, |_, a| ret(a[0]));
    let _ = package;
    if stage == 0 {
        return args![p, actor, 0u32].to_vec();
    }

    e.call(0x008f36c0, &args![p, actor, 0u32]);

    let _ = calls_to(e, ACTOR_SET_PATHFINDING_GOAL);

    give_vtable(e, actor, ACTOR_TABLE, &[(ACTOR_SLOT_STATE, 4)]);
    if stage == 1 {
        return args![p, actor, 0u32].to_vec();
    }

    e.call(0x008f36c0, &args![p, actor, 0u32]);

    returning(e, REFERENCE_PATHING_CELL, 0);
    args![p, actor, 0u32].to_vec()
}

fn prepare_test_high_process_process_flee_stops_without_a_flee_package(e: &mut Engine) -> Vec<u32> {
    let (p, actor, _package) = flee_main_world(e);
    returning(e, PACKAGE_TYPE, 0x10);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_flee_only_advances_the_time_for_slot_0x358(
    e: &mut Engine,
) -> Vec<u32> {
    let (p, actor, _package) = flee_main_world(e);
    give_vtable(e, actor, ACTOR_TABLE, &[(ACTOR_SLOT_0X358, 1)]);
    returning_float(e, FLEE_PACKAGE_TIME_VALUE, 1.5);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_flee_idles_at_the_spot(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _package) = flee_main_world(e);

    returning(e, FLEE_PACKAGE_FLAG_574900, 1);
    returning(e, PACKAGE_FLAG_4, 1);
    returning_float(e, FLEE_PACKAGE_TIME_VALUE, 1.0);
    e.mem.set_f32(p.addr() + FLEE_IDLE_CHATTER_TIMER, 5.0);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008dddf0, &args![p, actor]);

    returning_float(e, FLEE_PACKAGE_TIME_VALUE, 12.0);
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008dddf0, &args![p, actor]);

    returning_float(e, FLEE_PACKAGE_TIME_VALUE, f64::NAN);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_flee_arrival_goes_to_the_actor(e: &mut Engine) -> Vec<u32> {
    let (p, actor, _) = flee_main_world(e);

    e.map(0, 0x1000);
    e.register_double(0, |_, _| Ret::default());
    give_vtable(e, actor, ACTOR_TABLE, &[(0x204, 0)]);
    give_vtable(e, p.addr(), PROCESS_TABLE, &[(0x204, 0)]);
    returning(e, FLEE_PACKAGE_FLAG_574900, 1);
    returning(e, ACTOR_FLEE_ARRIVAL_CHECK, 1);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_check_if_there_someone_talk_with_detected(e: &mut Engine) -> Vec<u32> {
    let t = talk(e);
    let (process, actor) = (t.s.process, t.s.actor);
    args![process, actor].to_vec()
}

fn prepare_test_high_process_check_if_there_someone_talk_with_variants(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let t = talk(e);
    let (process, actor) = (t.s.process, t.s.actor);
    e.register_double(0x0042_5fd0, |_, _| word(1));
    e.register_double(0x0057_23b0, |_, _| float(150.0));
    e.register_double(0x0048_7f50, |_, _| word(89));
    if stage == 0 {
        return args![process, actor].to_vec();
    }

    e.call(0x0090_4800, &args![process, actor]);

    let t = talk(e);
    let (process, actor) = (t.s.process, t.s.actor);
    e.register_double(0x0041_ca90, |_, _| word(0xc));
    e.register_double(0x0090_1c50, |_, _| word(1));
    if stage == 1 {
        return args![process, actor].to_vec();
    }

    e.call(0x0090_4800, &args![process, actor]);

    let t = talk(e);
    let (process, actor) = (t.s.process, t.s.actor);
    e.register_double(0x0041_ca90, |_, _| word(1));
    e.mem.set_u32(process + 0x40, 0x5555);
    if stage == 2 {
        return args![process, actor].to_vec();
    }

    e.call(0x0090_4800, &args![process, actor]);

    let t = talk(e);
    let (process, actor, player) = (t.s.process, t.s.actor, t.s.player);
    e.register_double(0x0041_ca90, |_, _| word(1));
    e.mem.set_u32(process + 0x40, player);
    if stage == 3 {
        return args![process, actor].to_vec();
    }

    e.call(0x0090_4800, &args![process, actor]);

    let t = talk(e);
    let (process, actor) = (t.s.process, t.s.actor);
    e.register_double(0x0093_44a0, |_, _| word(0x9000));
    e.register_double(0x0096_11e0, |_, _| word(0x25));
    e.register_double(0x0090_1c50, |_, _| word(1));
    args![process, actor].to_vec()
}

fn prepare_test_high_process_check_if_there_someone_talk_with_timers(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let t = talk(e);
    let (process, actor) = (t.s.process, t.s.actor);
    let spoke = e.mem.alloc(8);
    e.mem.set_u32(spoke, 0x4444);
    e.mem.set_u32(process + 0x264, spoke);
    e.mem.set_f32(process + 0x2a0, 3.0);
    e.mem.set_f32(FRAME_CELL, 1.0);
    if stage == 0 {
        return args![process, actor].to_vec();
    }

    e.call(0x0090_4800, &args![process, actor]);

    let t = talk(e);
    let (process, actor) = (t.s.process, t.s.actor);
    let spoke = e.mem.alloc(8);
    e.mem.set_u32(spoke, 0x4444);
    e.mem.set_u32(process + 0x264, spoke);
    e.mem.set_f32(process + 0x2a0, 0.5);
    e.mem.set_f32(FRAME_CELL, 1.0);
    args![process, actor].to_vec()
}

fn prepare_test_high_process_process_sleep_in_bed(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (p, actor) = sleep_world(e);
    let _ = p.addr() + 0xd0;
    give_vtable(e, actor, ACTOR_TABLE, &[(0x214, 9)]);
    let face = object_with_slots(e, OTHER_TABLE, &[(0xd4, 0), (0xd8, 0)]);
    returning(e, ACTOR_GET_FACE_ANIMATION_DATA, face);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e26e0, &args![p, actor]);

    give_vtable(e, face, OTHER_TABLE, &[(0xd4, 1)]);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_sleep_state_4_stops(e: &mut Engine) -> Vec<u32> {
    let (p, actor) = sleep_world(e);
    give_vtable(e, actor, ACTOR_TABLE, &[(0x214, 4)]);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_sleep_picks_a_free_furniture(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor) = sleep_world(e);
    let list = p.addr() + 0xd0;

    e.mem.set_u32(SLEEP_FURNITURE_B + 0x10, 1);
    fill_list(e, list, &[SLEEP_FURNITURE_A, SLEEP_FURNITURE_B]);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e26e0, &args![p, actor]);

    e.mem.set_u32(p.addr() + 0x40, 0x4444);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_sleep_random_furniture_when_unowned(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor) = sleep_world(e);
    let list = p.addr() + 0xd0;
    e.mem.set_u32(SLEEP_FURNITURE_A + 0x10, 1);
    e.mem.set_u32(SLEEP_FURNITURE_B + 0x10, 1);
    fill_list(e, list, &[SLEEP_FURNITURE_A, SLEEP_FURNITURE_B]);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e26e0, &args![p, actor]);

    e.mem.set_u32(p.addr() + 0x140, 0);
    e.mem.set_u32(SLEEP_FURNITURE_A + 0x14, 0x99);
    fill_list(e, list, &[SLEEP_FURNITURE_A, SLEEP_FURNITURE_B]);
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e26e0, &args![p, actor]);

    e.mem.set_u32(p.addr() + 0x140, 0);
    returning(e, FURNITURE_GATE_CHECK, 0);
    fill_list(e, list, &[SLEEP_FURNITURE_A, SLEEP_FURNITURE_B]);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_sleep_without_candidates(e: &mut Engine) -> Vec<u32> {
    let (p, actor) = sleep_world(e);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_sleep_finishes_when_the_process_says_so(
    e: &mut Engine,
) -> Vec<u32> {
    let (p, actor) = sleep_world(e);
    let list = p.addr() + 0xd0;
    e.mem.set_u32(p.addr() + 0x140, SLEEP_FURNITURE_A);
    e.mem.set_u32(p.addr() + 0x40, 0x4444);
    fill_list(e, list, &[SLEEP_FURNITURE_B]);
    returning(e, PROCESS_WANTS_TO_FINISH_SLEEP, 1);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_sleep_searches_for_beds_by_the_time_global(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor) = sleep_world(e);
    let list = p.addr() + 0xd0;
    fill_list(e, list, &[SLEEP_FURNITURE_A]);
    e.mem.set_u32(SLEEP_FURNITURE_A + 0x10, 0);
    returning(e, FURNITURE_GATE_CHECK, 0);

    e.mem.set_u32(p.addr() + 0x258, 101);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e26e0, &args![p, actor]);

    e.mem.set_u32(p.addr() + 0x258, 100);
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e26e0, &args![p, actor]);

    give_vtable(e, p.addr(), PROCESS_TABLE, &[(0x4bc, 1)]);
    args![p, actor].to_vec()
}

fn prepare_test_process_acquire_does_nothing_without_a_package_and_stands_up(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _package) = acquire_travel_world(e);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(SLOT_GET_PACKAGE_THAT_IS_RUNNING, 0)],
    );
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008ebc60, &args![p, actor]);

    let package = object_with_slots(e, PACKAGE_TABLE, &[(PACKAGE_SLOT_FIND_LOCATION, 0)]);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[
            (SLOT_GET_PACKAGE_THAT_IS_RUNNING, package),
            (SLOT_GET_SIT_SLEEP_STATE, 4),
        ],
    );
    args![p, actor].to_vec()
}

fn prepare_test_process_acquire_with_the_object_advances_the_procedure(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _package) = acquire_travel_world(e);
    give_vtable(e, p.addr(), PROCESS_TABLE, &[(SLOT_CHECK_IF_HAS_OBJECT, 1)]);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008ebc60, &args![p, actor]);

    let current = e.mem.alloc(0x40);
    e.mem.set_u32(current + 0x18, 0x1a);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(SLOT_GET_CURRENT_PACKAGE, current)],
    );
    args![p, actor].to_vec()
}

fn prepare_test_process_acquire_sets_a_missing_target(e: &mut Engine) -> Vec<u32> {
    let (p, actor, _package) = acquire_travel_world(e);

    returning(e, PACKAGE_TYPE, 1);
    args![p, actor].to_vec()
}

fn prepare_test_process_acquire_takes_the_next_object_of_the_list(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _package) = acquire_travel_world(e);

    returning(e, PACKAGE_TARGET_OBJECT_TYPE, 0xc);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[
            (SLOT_GET_PROCEDURE_INDEX_RUNNING, 2),
            (SLOT_PROCESS_ACTIVATE, 0),
        ],
    );

    let entry = e.mem.alloc(0x40);
    e.mem.set_u32(entry, 0xabcd);
    e.mem.set_u32(p.addr() + 0x5c, entry);
    e.register_double(NODE_ITEM_ADDRESS, |_, a| ret(a[0]));
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008ebc60, &args![p, actor]);

    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(SLOT_GET_PROCEDURE_INDEX_RUNNING, 1)],
    );
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008ebc60, &args![p, actor]);

    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(SLOT_GET_PROCEDURE_INDEX_RUNNING, 2)],
    );
    returning(e, LIST_IS_EMPTY, 1);
    returning(e, PACKAGE_TARGET_OBJECT_TYPE, 0x13);
    give_vtable(
        e,
        actor,
        ACTOR_TABLE,
        &[(ACTOR_SLOT_0X218, 0), (ACTOR_SLOT_0X21C, 1)],
    );
    returning(e, REFERENCE_GET_FORM, 0x7777);
    if stage == 2 {
        return args![p, actor].to_vec();
    }

    e.call(0x008ebc60, &args![p, actor]);

    returning(e, PACKAGE_FLAG_200000, 1);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(SLOT_GET_CURRENT_PACKAGE, 0x6600)],
    );
    if stage == 3 {
        return args![p, actor].to_vec();
    }

    e.call(0x008ebc60, &args![p, actor]);

    give_vtable(e, actor, ACTOR_TABLE, &[(ACTOR_SLOT_0X218, 1)]);
    args![p, actor].to_vec()
}

fn prepare_test_process_acquire_second_check_moves_on(e: &mut Engine) -> Vec<u32> {
    let (p, actor, _package) = acquire_travel_world(e);

    let counter = 0x7b00_0000u32;
    global_word(e, counter, 0);
    returning(e, PACKAGE_TYPE, 3);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(SLOT_GET_RUN_ONCE_PACKAGE, 0x4444)],
    );
    e.register_double(
        slot_target(PROCESS_TABLE, SLOT_CHECK_IF_HAS_OBJECT),
        move |e, _| {
            let n = e.mem.u32(counter);
            e.mem.set_u32(counter, n + 1);
            ret(if n >= 1 { 1 } else { 0 })
        },
    );
    returning(e, ACTOR_MOVE_MODE, 0x400);
    args![p, actor].to_vec()
}

fn prepare_test_process_acquire_dispatches_on_the_acquire_object_kind(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _package) = acquire_travel_world(e);
    returning(e, PACKAGE_TYPE, 1);

    let target = object_with_slots(e, 0x7600_0000, &[(ACTOR_SLOT_IS_ACTOR, 1)]);
    let acquire = e.mem.alloc(0x40);
    e.mem.set_u32(acquire + 0x18, 4);
    e.mem.set_u32(p.addr() + 0x40, target);
    e.mem.set_u32(p.addr() + 0x64, acquire);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008ebc60, &args![p, actor]);

    e.mem.set_u32(acquire + 0x18, 2);
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008ebc60, &args![p, actor]);

    e.mem.set_u32(acquire + 0x18, 9);
    if stage == 2 {
        return args![p, actor].to_vec();
    }

    e.call(0x008ebc60, &args![p, actor]);

    give_vtable(e, target, 0x7600_0000, &[(ACTOR_SLOT_IS_ACTOR, 0)]);
    e.mem.set_u32(acquire, 0x1357);
    e.mem.set_u32(acquire + 0x18, 3);
    args![p, actor].to_vec()
}

fn prepare_test_process_acquire_object_type_cases_for_type_8_packages(e: &mut Engine) -> Vec<u32> {
    let (p, actor, _package) = acquire_travel_world(e);
    returning(e, PACKAGE_TYPE, 8);

    returning(e, PACKAGE_TARGET_OBJECT_TYPE, 5);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_sandman_walk_closer(e: &mut Engine, stage: u32) -> Vec<u32> {
    let s = scene(e);
    let (process, actor) = (s.process, s.actor);
    slot_ret(e, PROCESS_VT, 0x27c, 0x7700);
    e.register_double(0x0057_2380, |_, _| float(41.0));
    e.register_double(STATE_FLOAT_TO_INT, |_, a| {
        word(f64::from_bits(a[0] as u64 | (a[1] as u64) << 32) as i32 as u32)
    });
    e.register_double(0x0067_5a50, |_, _| word(0xa1));
    e.register_double(0x0067_5c20, |_, _| word(0xb2));
    if stage == 0 {
        return args![process, actor].to_vec();
    }

    e.call(0x0090_4f50, &args![process, actor]);

    let s = scene(e);
    let (process, player) = (s.process, s.player);
    state_vtable(e, player, OTHER_VT);
    default_slots(e, OTHER_VT);
    e.register_double(0x0057_2380, |_, _| float(90.0));
    e.register_double(STATE_FLOAT_TO_INT, |_, _| word(90));
    e.register_double(0x0056_8650, |_, _| float(1.75));
    args![process, player].to_vec()
}

fn prepare_test_high_process_process_sandman_attack(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (s, _victim, _victim_process, _actor_process) = sandman_close(e);
    let (process, actor, player) = (s.process, s.actor, s.player);
    slot_ret(e, PROCESS_VT, 0x454, 1);

    e.mem.set_u32(player + 0x1fc, 2);
    if stage == 0 {
        return args![process, actor].to_vec();
    }

    e.call(0x0090_4f50, &args![process, actor]);

    let _ = slot_calls(e, 0x7500_0000, 0x210);

    let (s, _victim, _, _) = sandman_close(e);
    let (process, actor) = (s.process, s.actor);
    args![process, actor].to_vec()
}

fn prepare_test_high_process_process_sandman_busy_and_special(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (s, _, _, _) = sandman_close(e);
    let (process, actor) = (s.process, s.actor);
    slot_ret(e, PROCESS_VT, 0x4c8, 0x9100);
    slot_ret(e, PROCESS_VT, 0x2b0, 1);
    if stage == 0 {
        return args![process, actor].to_vec();
    }

    e.call(0x0090_4f50, &args![process, actor]);

    let (s, _, _, _) = sandman_close(e);
    let (process, actor) = (s.process, s.actor);
    slot_ret(e, PROCESS_VT, 0x4c8, 0x9100);
    args![process, actor].to_vec()
}

fn prepare_test_fn_008db240_target_that_cannot_be_attacked(e: &mut Engine) -> Vec<u32> {
    let (p, actor, target, _) = step_world(e);
    give_vtable(e, target, OTHER_TABLE, &[(0x448, 0)]);
    args![p, actor].to_vec()
}

fn prepare_test_fn_008db240_says_the_topic_and_leaves_with_minus_one(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _, package) = step_world(e);

    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008db240, &args![p, actor]);

    e.mem.set_f32(package + 0x80, 0.0);
    returning_float(e, 0x0064_4790, 0.0);
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008db240, &args![p, actor]);
    let _ = [
        0x008d_6f30,
        0x0054_6a40,
        0x008b_ff30,
        GET_TOPIC,
        slot_target(PROCESS_TABLE, 0x2a4),
        0x009f_94d0,
        slot_target(PROCESS_TABLE, 0x288),
    ];

    returning(e, GET_TOPIC, 0);
    args![p, actor].to_vec()
}

fn prepare_test_fn_008db240_attack_branch_for_package_types_0x22_and_0x23(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _target, _) = step_world(e);

    let reads = std::rc::Rc::new(std::cell::Cell::new(0u32));
    let counter = reads.clone();
    e.register_double(PACKAGE_TYPE, move |_, _| {
        counter.set(counter.get() + 1);
        ret(if counter.get() == 1 { 0x17 } else { 0x22 })
    });
    returning(e, 0x008b_06d0, 1);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008db240, &args![p, actor]);
    let _ = calls_to(e, 0x008b_06d0);

    returning(e, 0x008b_06d0, 0);
    reads.set(0);
    args![p, actor].to_vec()
}

fn prepare_test_fn_008db240_without_a_package_of_type_0x17(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (p, actor, target, _) = step_world(e);

    let greeter = object_with_slots(e, 0x7400_0000, &[(0x2a4, 0)]);
    returning(e, ACTOR_PROCESS, greeter);
    returning(e, PACKAGE_TYPE, 0x10);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008db240, &args![p, actor]);

    returning(e, PACKAGE_TYPE, 0x22);
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008db240, &args![p, actor]);

    give_vtable(e, target, OTHER_TABLE, &[(0x100, 0)]);
    args![p, actor].to_vec()
}

fn prepare_test_fn_008db240_asks_for_a_target_when_there_is_none(e: &mut Engine) -> Vec<u32> {
    let (p, actor, _, _) = step_world(e);
    e.mem.set_u32(p.addr() + 0x40, 0);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_create_followno_escort(e: &mut Engine, stage: u32) -> Vec<u32> {
    actions_list_doubles(e);
    global(e, 0x011d_ea3c, 0x0abc_0000);
    global(e, 0x011c_d210, 0);
    e.map(0x011c_d210, 4);
    e.mem.set_f32(0x011c_d210, 0.0);
    let setting = e.mem.alloc(4);
    e.mem.set_f32(setting, 9.5);
    e.register_double(0x0040_3e20, move |_, _| actions_ret(setting));

    actions_stub(e, 0x00aa_ac00, 0);
    let actor_vtable = vtable(
        e,
        &[
            (0x214, 0x00aa_ac10),
            (0x418, 0x00aa_ac20),
            (0x2f4, 0x00aa_ac20),
        ],
    );
    actions_stub(e, 0x00aa_ac10, 1);
    actions_stub(e, 0x00aa_ac20, 0);
    let actor = object(e, 0x100, actor_vtable);
    let created = e.mem.alloc(0x100);
    let target_slot = e.mem.alloc(0x40);
    e.mem.set_u32(created + 0x30, target_slot);
    actions_stub(e, 0x0067_0b90, created);
    for addr in [
        0x0067_0fc0u32,
        0x0082_6b40,
        0x0082_6b90,
        0x0067_2fc0,
        0x007b_3fa0,
        0x0068_00b0,
        0x0068_0110,
        0x0040_3550,
        0x0098_4f60,
        0x0067_3400,
        0x0067_a460,
        0x0067_1a20,
    ] {
        actions_stub(e, addr, 0);
    }
    actions_stub(e, 0x0067_ff70, 0x0cc0_0000);
    actions_stub(e, 0x0067_1d10, target_slot);
    let process = process(e, &[(0x27c, 0x00aa_ac00), (0x628, 0x00aa_ac20)]);
    if stage == 0 {
        return args![process, actor, 1u8].to_vec();
    }

    e.call(0x008f_7070, &args![process, actor, 1u8]);

    e.mem.set_f32(process + 0x34c, 0.0);
    args![process, actor, 0u8].to_vec()
}

fn prepare_test_high_process_process_flee_non_combat_stops_when_the_actor_says_so(
    e: &mut Engine,
) -> Vec<u32> {
    let (p, actor) = flee_world(e);
    give_vtable(e, actor, ACTOR_TABLE, &[(0x358, 1)]);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_flee_non_combat_without_target_or_location(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor) = flee_world(e);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008ddac0, &args![p, actor]);

    returning(e, PACKAGE_TARGET_WORD, 0);
    e.mem.set_u32(p.addr() + 0x40, 0x4444);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_flee_non_combat_flees_from_a_location(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor) = flee_world(e);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(0x128, FLEE_TARGET), (0x514, FLEE_LOCATION)],
    );

    returning_float(e, DISTANCE_FROM_REFERENCE, 100.0);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008ddac0, &args![p, actor]);

    returning(e, PACKAGE_TYPE, 0x10);
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008ddac0, &args![p, actor]);

    returning_float(e, DISTANCE_FROM_REFERENCE, 80.0);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_flee_non_combat_flees_from_a_target(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor) = flee_world(e);
    give_vtable(e, p.addr(), PROCESS_TABLE, &[(0x128, FLEE_TARGET)]);

    returning_float(e, DISTANCE_FROM_REFERENCE, 40.0);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008ddac0, &args![p, actor]);

    returning(e, PACKAGE_TARGET_WORD, 0);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_flee_non_combat_settles_when_far_enough(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor) = flee_world(e);
    give_vtable(e, p.addr(), PROCESS_TABLE, &[(0x128, FLEE_TARGET)]);
    returning_float(e, DISTANCE_FROM_REFERENCE, 60.0);

    give_vtable(e, actor, ACTOR_TABLE, &[(0x1e4, 0x7000)]);
    returning(e, ANIMATION_SPECIAL_IDLE_DONE_PLAYING, 1);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008ddac0, &args![p, actor]);

    returning(e, ACTOR_IS_PATHING_COMPLETE, 1);
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008ddac0, &args![p, actor]);

    returning(e, PACKAGE_FLAG_2, 1);
    if stage == 2 {
        return args![p, actor].to_vec();
    }

    e.call(0x008ddac0, &args![p, actor]);

    returning(e, PACKAGE_FLAG_2, 0);
    returning(e, PACKAGE_FLAG_4, 1);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_guard(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (proc, actor, state) = guard_setup(e, 3);

    actions_stub(e, 0x008d_0430, 0);
    if stage == 0 {
        return args![proc, actor].to_vec();
    }

    e.call(0x0090_2290, &args![proc, actor]);

    actions_stub(e, 0x00aa_f20c, 0x5001);
    actions_stub(e, 0x0041_ca90, 0xe);
    actions_stub(e, 0x00aa_f270, state);
    if stage == 1 {
        return args![proc, actor].to_vec();
    }

    e.call(0x0090_2290, &args![proc, actor]);

    actions_stub(e, 0x00aa_f20c, 0);
    actions_stub(e, 0x008d_0430, state);

    let guard_table = vtable(e, &[(0x48, 0x00aa_f048)]);
    let guard = object(e, 0x100, guard_table);
    actions_stub(e, 0x00aa_f048, 0);
    actions_stub(e, 0x0067_59e0, guard);
    actions_stub(e, 0x0042_1310, 0);
    actions_stub(e, 0x00aa_f128, 0x6666);
    if stage == 2 {
        return args![proc, actor].to_vec();
    }

    e.call(0x0090_2290, &args![proc, actor]);

    actions_stub(e, 0x0067_59e0, 0);
    actions_stub(e, 0x00aa_f128, actor);

    actions_stub(e, 0x00aa_f214, 4);
    if stage == 3 {
        return args![proc, actor].to_vec();
    }

    e.call(0x0090_2290, &args![proc, actor]);

    actions_stub(e, 0x00aa_f214, 0);

    if stage == 4 {
        return args![proc, actor].to_vec();
    }

    e.call(0x0090_2290, &args![proc, actor]);

    actions_stub(e, 0x00aa_f4b4, 1);
    if stage == 5 {
        return args![proc, actor].to_vec();
    }

    e.call(0x0090_2290, &args![proc, actor]);

    actions_stub(e, 0x00aa_f4b4, 0);

    e.mem.set_u32(state + 4, 0);
    if stage == 6 {
        return args![proc, actor].to_vec();
    }

    e.call(0x0090_2290, &args![proc, actor]);

    e.mem.set_u32(state + 4, 1);
    actions_stub(e, 0x008b_3b90, 1);
    args![proc, actor].to_vec()
}

fn prepare_test_high_process_process_guard_has_a_location(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (proc, actor, state) = guard_setup(e, 3);

    actions_stub(e, 0x0055_b980, 0x5100);
    actions_stub(e, 0x0067_6280, 7);
    if stage == 0 {
        return args![proc, actor].to_vec();
    }

    e.call(0x0090_2290, &args![proc, actor]);

    e.mem.set_u32(state + 4, 2);
    actions_stub(e, 0x0044_ddc0, 0);
    args![proc, actor].to_vec()
}

fn prepare_test_high_process_process_create_follow_does_nothing_without_a_package(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _, _, _) = follow_world(e, 2, vec![]);
    give_vtable(e, p.addr(), PROCESS_TABLE, &[(0x27c, 0)]);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008db4f0, &args![p, actor]);

    let (p, actor, _package, _, _) = follow_world(e, 2, vec![]);
    returning(e, 0x0067_1d10, 0);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_create_follow_reference_target(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _package, _escort, _data) = follow_world(e, 0, vec![0]);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008db4f0, &args![p, actor]);

    let (p, actor, _, _, _) = follow_world(e, 3, vec![0]);
    returning(e, ACTOR_IS_PATHING_COMPLETE, 1);
    returning(e, 0x005f_65d0, 1);
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008db4f0, &args![p, actor]);

    let target = object_with_slots(e, OTHER_TABLE, &[(ACTOR_SLOT_IS_ACTOR, 0)]);
    let (p, actor, _, _, _) = follow_world(e, 0, vec![target]);
    returning_float(e, 0x0040_8840, f64::NAN);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_create_follow_creates_followers(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let first = object_with_slots(e, OTHER_TABLE, &[(0x100, 1)]);
    let second = object_with_slots(e, 0x7400_0000, &[(0x100, 1)]);
    let (p, actor, _package, _escort, _) = follow_world(e, 2, vec![first, second]);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008db4f0, &args![p, actor]);

    returning_float(e, 0x0040_8840, 0.2);
    let first = object_with_slots(e, OTHER_TABLE, &[(0x100, 1)]);
    let (p, actor, _, _, _) = follow_world(e, 2, vec![first]);
    returning_float(e, 0x0040_8840, 0.2);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_create_follow_counts_the_player_and_escorted(
    e: &mut Engine,
) -> Vec<u32> {
    let other = object_with_slots(e, OTHER_TABLE, &[(0x100, 1)]);
    let player = 0x0aaa_0000u32;
    e.map(player, 0x100);
    give_vtable(e, player, 0x7500_0000, &[(0x100, 1)]);

    let (p, actor, _, _escort, _) = follow_world(e, 1, vec![player, other]);
    give_vtable(e, player, 0x7500_0000, &[(0x100, 1)]);
    returning(e, 0x009f_0a80, 1);
    args![p, actor].to_vec()
}

fn prepare_test_fn_008e4e50_needs_a_shape_source(e: &mut Engine) -> Vec<u32> {
    let (p, actor) = phantom_world(e, 0);
    args![p, actor].to_vec()
}

fn prepare_test_fn_008e4e50_adds_the_existing_phantom_to_the_world(e: &mut Engine) -> Vec<u32> {
    let (p, actor) = phantom_world(e, 0x4000);
    let phantom = object_with_slots(e, OTHER_TABLE, &[(PHANTOM_SLOT_ADD_TO_WORLD, 0)]);
    e.mem.set_u32(p.addr() + SHAPE_PHANTOM, phantom);
    returning(e, REFERENCE_PATHING_CELL, 0x222);
    returning(e, CELL_PHYSICS_WORLD, 0x333);
    args![p, actor].to_vec()
}

fn prepare_test_fn_008e4e50_makes_the_phantom(e: &mut Engine) -> Vec<u32> {
    let (p, actor) = phantom_world(e, 0x4000);
    global_word(e, BOX_SHAPE_COUNT, 0);

    let dimensions = e.mem.alloc(16);
    e.mem.set_f32(dimensions, 1.0);
    e.mem.set_f32(dimensions + 4, 2.0);
    e.mem.set_f32(dimensions + 8, 3.0);
    returning(e, SHAPE_SOURCE_DIMENSIONS, dimensions);
    returning_float(e, REFERENCE_GET_SCALE, 2.0);
    global_f64(e, PHANTOM_Y_FACTOR, 2.5);
    global_f64(e, PHANTOM_X_FACTOR, 0.5);
    e.register_double(OPERATOR_NEW, |e, a| ret(e.mem.alloc(a[0])));
    let seen = e.mem.alloc(16);
    e.register_double(POINT_TO_HAVOK_VECTOR, move |e, a| {
        for word in 0..3 {
            let value = e.mem.u32(a[1] + word * 4);
            e.mem.set_u32(seen + word * 4, value);
        }
        ret(a[0])
    });
    e.register_double(PHANTOM_CONSTRUCTOR, |e, a| {
        give_vtable(e, a[0], OTHER_TABLE, &[(PHANTOM_SLOT_ADD_TO_WORLD, 0)]);
        ret(a[0])
    });
    returning(e, CELL_PHYSICS_WORLD, 0x333);
    args![p, actor].to_vec()
}

fn prepare_test_call_for_help_exterior_asks_the_helpers_that_would_attack(
    e: &mut Engine,
) -> Vec<u32> {
    let (p, caller, _candidate, _node, _position) = call_for_help_world(e);
    returning(e, ACTOR_GET_SHOULD_ATTACK, 1);
    args![p, caller, 0x1111u32, 0x2222u32].to_vec()
}

fn prepare_test_call_for_help_interior_and_unfit_candidates(e: &mut Engine) -> Vec<u32> {
    let (p, caller, _candidate, _node, _position) = call_for_help_world(e);
    returning(e, REFERENCE_GET_INTERIOR, 1);
    returning(e, ACTOR_IS_ALARMED, 1);
    args![p, caller, 0x1111u32, 0x2222u32].to_vec()
}

fn prepare_test_high_process_should_wait_for_escort_target_flag(e: &mut Engine) -> Vec<u32> {
    let w = escort_world(e);

    e.mem.set_u8(w.4, 7);

    e.mem.set_u8(w.4, 7);

    clear_escort_requests(e, w.0.addr());
    args![w.0, w.1, w.2, w.3, 0u32].to_vec()
}

fn prepare_test_high_process_should_wait_for_escort_target_builds_the_paths(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let w = escort_world(e);
    let p = w.0.addr();
    returning_float(e, POINT_SQUARED_LENGTH, 1.0e6);
    if stage == 0 {
        return args![w.0, w.1, w.2, w.3, w.4].to_vec();
    }

    e.call(0x008df1e0, &args![w.0, w.1, w.2, w.3, w.4]);
    let _ = calls_to(e, OPERATOR_NEW);

    let _ = e.mem.u32(p + 0x45c);
    let _ = e.mem.u32(p + 0x460);
    let _ = e.mem.u32(p + 0x464);
    let _ = e.mem.u32(p + 0x468);

    let _ = calls_to(e, PATHING_LOCATION_FROM_ACTOR);

    let _ = calls_to(e, PATHING_LOCATION_DESTRUCTOR);

    returning(e, ACTOR_IS_PATHING, 1);
    clear_escort_requests(e, p);
    if stage == 1 {
        return args![w.0, w.1, w.2, w.3, w.4].to_vec();
    }

    e.call(0x008df1e0, &args![w.0, w.1, w.2, w.3, w.4]);

    e.mem.set_u32(p + 0x460, 0);
    args![w.0, w.1, w.2, w.3, w.4].to_vec()
}

fn prepare_test_high_process_should_wait_for_escort_target_shorter_own_solution(
    e: &mut Engine,
) -> Vec<u32> {
    let w = escort_message_world(e, 5.0, 9.0);
    let _ = w.0.addr();

    returning(e, ACTOR_IS_PATHING, 1);
    args![w.0, w.1, w.2, w.3, w.4].to_vec()
}

fn prepare_test_high_process_should_wait_for_escort_target_longer_own_solution(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let w = escort_message_world(e, 9.0, 5.0);
    let _ = w.0.addr();
    returning(e, ACTOR_IS_PATHING, 1);

    if stage == 0 {
        return args![w.0, w.1, w.2, w.3, w.4].to_vec();
    }

    e.call(0x008df1e0, &args![w.0, w.1, w.2, w.3, w.4]);

    let w = escort_message_world(e, 5.0, 5.0);
    returning(e, ACTOR_IS_PATHING, 0);
    args![w.0, w.1, w.2, w.3, w.4].to_vec()
}

fn prepare_test_high_process_should_wait_for_escort_target_queue_answers(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let w = escort_message_world(e, 5.0, 9.0);
    let p = w.0.addr();
    returning(e, ACTOR_IS_PATHING, 1);
    let my_queue = e.mem.u32(p + 0x464);

    give_vtable(e, my_queue, ESCORT_QUEUE_TABLE, &[(0x10, 0)]);
    if stage == 0 {
        return args![w.0, w.1, w.2, w.3, w.4].to_vec();
    }

    e.call(0x008df1e0, &args![w.0, w.1, w.2, w.3, w.4]);

    give_vtable(e, my_queue, ESCORT_QUEUE_TABLE, &[(0x10, 1)]);
    let other_queue = e.mem.u32(p + 0x468);
    give_vtable(e, other_queue, ESCORT_OTHER_QUEUE_TABLE, &[(0x10, 0)]);
    if stage == 1 {
        return args![w.0, w.1, w.2, w.3, w.4].to_vec();
    }

    e.call(0x008df1e0, &args![w.0, w.1, w.2, w.3, w.4]);
    let _ = calls_to(e, slot_target(ESCORT_QUEUE_TABLE, 0x10));
    let _ = calls_to(e, slot_target(ESCORT_QUEUE_TABLE, 0x4));

    give_vtable(e, other_queue, ESCORT_OTHER_QUEUE_TABLE, &[(0x10, 1)]);
    stub(e, &[ACTOR_PATHING_MESSAGE_CONSTRUCTOR]);
    args![w.0, w.1, w.2, w.3, w.4].to_vec()
}

fn prepare_test_high_process_run_detection_does_nothing_while_faded(e: &mut Engine) -> Vec<u32> {
    let (p, actor) = detection_world(e);
    returning_float(e, FADER_GET_ALPHA, 0.5);
    args![p, actor, 0.5f32].to_vec()
}

fn prepare_test_high_process_run_detection_far_from_the_player_or_switched_off(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor) = detection_world(e);
    returning_float(e, DISTANCE_FROM_REFERENCE, 9000.0);
    if stage == 0 {
        return args![p, actor, 0.5f32].to_vec();
    }

    e.call(0x008e40d0, &args![p, actor, 0.5f32]);

    returning_float(e, DISTANCE_FROM_REFERENCE, 10.0);
    e.mem.set_u8(DETECTION_ENABLED, 0);
    if stage == 1 {
        return args![p, actor, 0.5f32].to_vec();
    }

    e.call(0x008e40d0, &args![p, actor, 0.5f32]);

    e.mem.set_u8(DETECTION_ENABLED, 1);
    give_vtable(e, actor, ACTOR_TABLE, &[(ACTOR_SLOT_PAUSED_A, 1)]);
    args![p, actor, 0.5f32].to_vec()
}

fn prepare_test_high_process_run_detection_goes_on_at_a_nan_distance(e: &mut Engine) -> Vec<u32> {
    let (p, actor) = detection_world(e);
    returning_float(e, DISTANCE_FROM_REFERENCE, f64::NAN);
    args![p, actor, 0.5f32].to_vec()
}

fn prepare_test_high_process_run_detection_sets_the_timer_and_counter(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor) = detection_world(e);
    e.mem.set_u32(p.addr() + DETECTION_COUNTER, 11);
    if stage == 0 {
        return args![p, actor, 0.5f32].to_vec();
    }

    e.call(0x008e40d0, &args![p, actor, 0.5f32]);

    returning(e, ACTOR_CREATURE_LIKE, 1);
    args![p, actor, 0.5f32].to_vec()
}

fn prepare_detection_actor_list(e: &mut Engine, stage: u32) -> Vec<u32> {
    const ACTOR_ARRAY: u32 = 0x0071_7e50;
    const ARRAY_ITEM: u32 = 0x0096_8670;
    const RADIUS_SETTING: u32 = 0x011c_d7d8;
    const CLOSE_DISTANCE: u32 = 0x0101_1590;
    const THRESHOLD_SETTING: u32 = 0x011c_df10;
    const TIMER_SETTING: u32 = 0x011d_0b08;
    const GET_STATE: u32 = 0x504;
    const INSERT_STATE: u32 = 0xf0;
    const REMOVE_ACTOR: u32 = 0x2c4;
    const GET_EVENT: u32 = 0xf8;
    const OTHER_PROCESS_TABLE: u32 = 0x7500_0000;
    const NON_ACTOR_TABLE: u32 = 0x7600_0000;
    let (p, actor) = detection_world(e);
    let other_process = object_with_slots(
        e,
        OTHER_PROCESS_TABLE,
        &[
            (INSERT_STATE, 0),
            (REMOVE_ACTOR, 0),
            (GET_EVENT, 0),
            (SLOT_GET_COMMANDING_ACTOR, 0),
        ],
    );
    let other = object_with_slots(
        e,
        OTHER_TABLE,
        &[
            (ACTOR_SLOT_IS_ACTOR, 1),
            (SLOT_GET_INSTANCE_DATA_THAT_IS_RUNNING, 0),
        ],
    );
    let non_actor = object_with_slots(e, NON_ACTOR_TABLE, &[(ACTOR_SLOT_IS_ACTOR, 0)]);
    let flagged = e.mem.alloc(0x100);
    let state = detection_state_for(e, other, 20);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[
            (GET_STATE, if stage == 1 { 0 } else { state }),
            (INSERT_STATE, state),
        ],
    );
    let actors = [0, flagged, non_actor, actor, other];
    returning(e, ACTOR_ARRAY, 0);
    returning(e, HIGH_ACTORS_COUNT, actors.len() as u32);
    e.register_double(ARRAY_ITEM, move |_, a| ret(actors[a[1] as usize]));
    e.register_double(REFERENCE_FLAG_800, move |_, a| {
        ret(u32::from(a[0] == flagged))
    });
    returning(e, ACTOR_PROCESS, other_process);
    float_settings(
        e,
        &[
            (
                RADIUS_SETTING,
                if stage == 1 || stage == 2 { 1.0 } else { 100.0 },
            ),
            (THRESHOLD_SETTING, 4.0),
            (TIMER_SETTING, 4.0),
        ],
    );
    global_f64(e, CLOSE_DISTANCE, if stage == 3 { 1.0 } else { 20.0 });
    returning(e, ACTOR_DETECTION_LEVEL, (-10i32) as u32);
    args![p, actor, 0.5f32].to_vec()
}

fn prepare_test_high_process_update_followers(e: &mut Engine) -> Vec<u32> {
    let dropped = follower(e, 0x00aa_e100, 1, 0.0);
    let traveller = follower(e, 0x00aa_e140, 1, 0.0);
    let waiter = follower(e, 0x00aa_e180, 1, -1.0);
    let second_waiter = follower(e, 0x00aa_e1c0, 1, -2.0);
    let idle = follower(e, 0x00aa_e200, 1, 5.0);
    let player = follower(e, 0x00aa_e240, 1, 0.0);
    let (leader, _) = followers_scene(
        e,
        &[dropped, traveller, waiter, second_waiter, idle, player],
    );
    global(e, 0x011d_ea3c, player);
    e.register_double(0x008b_c860, move |_, a| {
        actions_ret(u32::from(a[0] != dropped))
    });
    e.register_double(0x0093_1850, move |_, a| {
        actions_ret(if a[0] == traveller { 3 } else { 0 })
    });
    let process = e.mem.alloc(0x500);
    args![process, leader, 0.0f32].to_vec()
}

fn prepare_test_high_process_update_followers_empty_list_and_missing_data(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (leader, _) = followers_scene(e, &[]);
    let process = e.mem.alloc(0x500);
    if stage == 0 {
        return args![process, leader, 1.0f32].to_vec();
    }

    e.call(0x0090_0830, &args![process, leader, 1.0f32]);

    let (leader, _) = followers_scene(e, &[]);
    actions_stub(e, 0x005d_43c0, 0);
    if stage == 1 {
        return args![process, leader, 1.0f32].to_vec();
    }

    e.call(0x0090_0830, &args![process, leader, 1.0f32]);

    let (leader, _) = followers_scene(e, &[]);
    actions_stub(e, 0x0042_2700, 0);
    args![process, leader, 1.0f32].to_vec()
}

fn prepare_test_high_process_destructor_releases_members_in_order(e: &mut Engine) -> Vec<u32> {
    destructor_world(e, 0x0ccc_0000);
    let p = block(e);
    let a = p.addr();

    let second = e.mem.alloc(8);
    e.mem.set_u32(second, 0x5002);
    let first = e.mem.alloc(8);
    e.mem.set_u32(first, 0x5001);
    e.mem.set_u32(first + 4, second);
    e.mem.set_u32(a + 0x25c, first);

    let empty_node = e.mem.alloc(8);
    e.mem.set_u32(a + 0x268, empty_node);

    let spoke = e.mem.alloc(8);
    e.mem.set_u32(spoke, 0x6001);
    e.mem.set_u32(a + 0x264, spoke);
    e.mem.set_u32(a + 0x3cc, 0x9999);
    e.mem.set_u32(a + 0x2cc, 0x4444);
    e.mem.set_u32(a + 0x368, 0x7001);
    e.mem.set_u32(a + 0x3b4, 0x7002);
    e.mem.set_u32(a + 0x3d4, 0x7003);
    e.mem.set_u32(a + 0x428, 0x7004);
    e.mem.set_u32(a + 0x3dc, 0x7005);
    args![p].to_vec()
}

fn prepare_test_high_process_destructor_warns_for_the_players_process(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let p = block(e);
    destructor_world(e, p.addr());
    empty_detection_lists(e, p.addr());
    if stage == 0 {
        return args![p].to_vec();
    }

    e.call(0x008d98e0, &args![p]);

    let p = block(e);
    destructor_world(e, p.addr());
    returning(e, 0x0042_26e0, 1);
    empty_detection_lists(e, p.addr());
    args![p].to_vec()
}

fn prepare_test_high_process_destructor_releases_the_ni_pointer_through_its_object(
    e: &mut Engine,
) -> Vec<u32> {
    destructor_world(e, 0);
    let p = block(e);
    let a = p.addr();
    empty_detection_lists(e, a);

    let held = 0x00dd_0000;
    e.mem.set_u32(a + 0x380, held);
    let found = object_with_slots(e, OTHER_TABLE, &[(0xe8, 0)]);
    returning(e, 0x0096_11e0, found);
    args![p].to_vec()
}

fn prepare_test_fn_008e5730_far_actors_get_level_minus_one(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (p, actor) = bone_lod_world(e, 50);
    returning(e, NODE_FLAG_2, 1);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e5730, &args![p, actor]);

    args![p, actor].to_vec()
}

fn prepare_test_fn_008e5730_near_actors_get_their_level(e: &mut Engine) -> Vec<u32> {
    let (p, actor) = bone_lod_world(e, 1000);
    args![p, actor].to_vec()
}

fn prepare_test_process_dialogue_activate_say_to_player_waits_while_talking(
    e: &mut Engine,
) -> Vec<u32> {
    let (p, actor, player, _package) = dialogue_world(e);
    e.mem.set_u32(p.addr() + 0x40, player);
    returning(e, PACKAGE_DIALOGUE_SAY_TO_FLAG, 1);
    give_vtable(e, p.addr(), PROCESS_TABLE, &[(SLOT_IS_TALKING, 1)]);
    args![p, actor].to_vec()
}

fn prepare_test_process_dialogue_activate_say_to_player_walks_to_the_player(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, player, _package) = dialogue_world(e);
    e.mem.set_u32(p.addr() + 0x40, player);
    returning(e, PACKAGE_DIALOGUE_SAY_TO_FLAG, 1);
    returning(e, ACTOR_IS_PATHING_COMPLETE, 1);
    returning(e, PACKAGE_FLAG_2000, 1);
    returning(e, PACKAGE_FLAG_20000, 1);

    e.register_double(DISTANCE_FROM_REFERENCE, |_, _| Ret {
        st0: 500.0,
        ..Ret::default()
    });
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e8600, &args![p, actor]);

    give_vtable(e, actor, ACTOR_TABLE, &[(ACTOR_SLOT_STATE, 4)]);
    args![p, actor].to_vec()
}

fn prepare_test_process_dialogue_activate_say_to_player_starts_the_greeting(
    e: &mut Engine,
) -> Vec<u32> {
    let (p, actor, player, _package) = dialogue_world(e);
    e.mem.set_u32(p.addr() + 0x40, player);
    returning(e, PACKAGE_DIALOGUE_SAY_TO_FLAG, 1);
    returning(e, ACTOR_LINE_OF_SIGHT, 1);
    returning(e, GET_TOPIC, 0x9999);

    e.register_double(DISTANCE_FROM_REFERENCE, |_, _| Ret {
        st0: 50.0,
        ..Ret::default()
    });
    let _ = e.call(ACTOR_PROCESS, &args![actor]).u32();
    args![p, actor].to_vec()
}

fn prepare_test_process_dialogue_activate_other_packages_forward_to_the_actor(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _player, _package) = dialogue_world(e);

    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(SLOT_SET_TARGET_FOR_PACKAGE, 0)],
    );
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e8600, &args![p, actor]);

    let target = object_with_slots(
        e,
        0x7600_0000,
        &[(ACTOR_SLOT_STATE, 0), (ACTOR_SLOT_0X418, 0)],
    );
    e.mem.set_u32(p.addr() + 0x40, target);
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e8600, &args![p, actor]);

    give_vtable(e, target, 0x7600_0000, &[(ACTOR_SLOT_STATE, 9)]);
    if stage == 2 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e8600, &args![p, actor]);

    give_vtable(e, target, 0x7600_0000, &[(ACTOR_SLOT_STATE, 2)]);
    args![p, actor].to_vec()
}

fn prepare_test_process_dialogue_activate_conversation_with_an_interrupt_package(
    e: &mut Engine,
) -> Vec<u32> {
    let (p, actor, _player, _package) = dialogue_world(e);
    returning(e, PACKAGE_TYPE, 0x1c);
    let target = object_with_slots(e, 0x7600_0000, &[(ACTOR_SLOT_0X22C, 1)]);
    e.mem.set_u32(p.addr() + 0x40, target);
    returning(e, ACTOR_GET_PACKAGE_SET_AS_CURRENT, 0xabc0);
    args![p, actor].to_vec()
}

fn prepare_test_process_dialogue_activate_created_conversation_for_the_target(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _player, package, _target_of, _started_by) = conversation_world(e, true);

    returning(e, DIALOGUE_TARGET_OF_CONVERSATION, actor);

    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e8600, &args![p, actor]);

    e.mem.set_u8(package + 0xbf, 1);
    returning(e, ACTOR_IS_PATHING_COMPLETE, 1);
    e.register_double(DISTANCE_FROM_REFERENCE, |_, _| Ret {
        st0: 900.0,
        ..Ret::default()
    });
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e8600, &args![p, actor]);

    returning(e, PACKAGE_TARGET_WORD, 0x4000);
    returning(e, WORD_AT_8, 50);
    e.register_double(DISTANCE_FROM_REFERENCE, |_, _| Ret {
        st0: 40.0,
        ..Ret::default()
    });
    args![p, actor].to_vec()
}

fn prepare_test_process_dialogue_activate_conversation_target_that_is_not_an_actor(
    e: &mut Engine,
) -> Vec<u32> {
    let (p, actor, _player, _package, _target_of, _started_by) = conversation_world(e, false);

    let target = object_with_slots(e, 0x7800_0000, &[(ACTOR_SLOT_IS_ACTOR, 0)]);
    returning(e, DIALOGUE_TARGET_OF_CONVERSATION, target);
    let _ = actor;
    let actor = target;
    args![p, actor].to_vec()
}

fn prepare_test_process_dialogue_activate_conversation_for_the_player_target(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, player, package, _target_of, _started_by) = conversation_world(e, false);
    returning(e, DIALOGUE_TARGET_OF_CONVERSATION, player);

    give_vtable(e, p.addr(), PROCESS_TABLE, &[(SLOT_PROCESS_ACTIVATE, 1)]);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e8600, &args![p, actor]);

    returning(e, PACKAGE_SECOND_LOCATION, 0x1234);
    give_vtable(
        e,
        package,
        PACKAGE_TABLE,
        &[(PACKAGE_SLOT_FIND_SECOND_LOCATION, 0)],
    );
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e8600, &args![p, actor]);

    let form = object_with_slots(e, 0x7900_0000, &[(FORM_SLOT_0X124, 0)]);
    returning(e, REFERENCE_GET_FORM, form);
    let _ = e.call(ACTOR_PROCESS, &args![actor]).u32();
    give_vtable(
        e,
        package,
        PACKAGE_TABLE,
        &[
            (PACKAGE_SLOT_FIND_SECOND_LOCATION, 1),
            (DIALOGUE_SLOT_REACHED_TARGET, 1),
        ],
    );
    e.mem.set_u8(package + 0xc2, 0);
    args![p, actor].to_vec()
}

fn prepare_test_process_follow_one_hour_target_handling(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (p, actor, _player, _package) = one_hour_world(e);

    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(SLOT_SET_TARGET_FOR_PACKAGE, 0)],
    );
    if stage == 0 {
        return args![p, actor, 0u32, 1u32].to_vec();
    }

    e.call(0x008f31d0, &args![p, actor, 0u32, 1u32]);

    if stage == 1 {
        return args![p, actor, 0u32, 0u32].to_vec();
    }

    e.call(0x008f31d0, &args![p, actor, 0u32, 0u32]);

    let target = object_with_slots(e, 0x7600_0000, &[(ACTOR_SLOT_0X22C, 0)]);
    e.mem.set_u32(p.addr() + 0x40, target);
    returning(e, REFERENCE_FLAG_20, 1);
    if stage == 2 {
        return args![p, actor, 0u32, 1u32].to_vec();
    }

    e.call(0x008f31d0, &args![p, actor, 0u32, 1u32]);

    returning(e, REFERENCE_FLAG_20, 0);
    give_vtable(e, target, 0x7600_0000, &[(ACTOR_SLOT_0X22C, 1)]);
    args![p, actor, 0u32, 1u32].to_vec()
}

fn prepare_test_process_follow_one_hour_moves_toward_the_target(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _player, _package) = one_hour_world(e);
    let target = object_with_slots(e, 0x7600_0000, &[(ACTOR_SLOT_0X22C, 0)]);
    e.mem.set_u32(p.addr() + 0x40, target);
    returning_float(e, PACKAGE_RADIUS_ACTOR_TO_REF_TARGET, 50.0);
    e.register_double(DISTANCE_FROM_REFERENCE, |_, _| Ret {
        st0: 300.0,
        ..Ret::default()
    });
    returning(e, PACKAGE_LOCATION_WORLD, 0xaa);
    returning(e, PACKAGE_LOCATION_CELL, 0xbb);
    returning(e, PACKAGE_LOCATION_COORD, 0xcc);

    if stage == 0 {
        return args![p, actor, 0u32, 1u32].to_vec();
    }

    e.call(0x008f31d0, &args![p, actor, 0u32, 1u32]);
    let _ = calls_to(e, ACTOR_SET_PATHFINDING_GOAL);

    e.register_double(DISTANCE_FROM_REFERENCE, |_, _| Ret {
        st0: 10.0,
        ..Ret::default()
    });
    if stage == 1 {
        return args![p, actor, 0u32, 1u32].to_vec();
    }

    e.call(0x008f31d0, &args![p, actor, 0u32, 1u32]);

    returning(e, PACKAGE_FLAG_10000, 1);
    returning(e, PLAYER_KNOWS_ACTOR, 1);
    if stage == 2 {
        return args![p, actor, 0u32, 1u32].to_vec();
    }

    e.call(0x008f31d0, &args![p, actor, 0u32, 1u32]);

    returning(e, PLAYER_KNOWS_ACTOR, 0);
    returning(e, PLAYER_ACTOR_COUNT, 3);
    if stage == 3 {
        return args![p, actor, 0u32, 1u32].to_vec();
    }

    e.call(0x008f31d0, &args![p, actor, 0u32, 1u32]);

    returning(e, PLAYER_ACTOR_COUNT, 2);
    args![p, actor, 0u32, 1u32].to_vec()
}

fn prepare_test_process_follow_one_hour_sets_the_goal_from_a_live_point(
    e: &mut Engine,
) -> Vec<u32> {
    e.mem.enable_freed_check(true);
    let (p, actor, _player, _package) = one_hour_world(e);
    let target = object_with_slots(e, 0x7600_0000, &[(ACTOR_SLOT_0X22C, 0)]);
    e.mem.set_u32(p.addr() + 0x40, target);
    returning_float(e, PACKAGE_RADIUS_ACTOR_TO_REF_TARGET, 50.0);
    e.register_double(DISTANCE_FROM_REFERENCE, |_, _| Ret {
        st0: 300.0,
        ..Ret::default()
    });
    location_into_buffer(e, PACKAGE_LOCATION_COORD, [12.0, 34.0, -5.0]);
    let _ = point_reader(e, ACTOR_SET_PATHFINDING_GOAL, 1);
    args![p, actor, 0u32, 1u32].to_vec()
}

fn prepare_test_high_process_revert_ov2(e: &mut Engine) -> Vec<u32> {
    actions_list_doubles(e);
    for addr in [
        0x0092_80f0,
        0x008c_6eb0,
        0x004d_5850,
        0x005c_90d0,
        0x0090_4160,
    ] {
        actions_stub(e, addr, 0);
    }
    global(e, 0x0101_7868, 3.5f32.to_bits());
    global(e, 0x0101_2054, (-1.0f32).to_bits());
    float_settings(e, &[(0x011c_dcd8, 2.5)]);
    let process = process(e, &[(0x6c4, 0x00aa_c050)]);
    actions_stub(e, 0x00aa_c050, 0);
    let cache = e.mem.alloc(0x10);
    e.mem.set_u32(process + 0x428, cache);
    e.mem.set_u32(process + 0x3cc, 0x1111);
    e.mem.set_u32(process + 0x368, 0x2222);
    inline_list(e, process + 0x38c, &[0x41]);
    inline_list(e, process + 0x394, &[0x42]);
    let spoke_to = make_list(e, &[0x43]);
    e.mem.set_u32(process + 0x264, spoke_to);
    let detected = make_list(e, &[0xd1, 0xd2]);
    e.mem.set_u32(process + 0x25c, detected);
    let who = make_list(e, &[0xd3]);
    e.mem.set_u32(process + 0x260, who);
    e.mem.set_u32(process + 0x3dc, 0x4444);
    e.mem.set_u32(process + 0x3e4, 0x5555);
    e.mem.set_u32(process + 0x3f8, 0x61);
    e.mem.set_u8(process + 0x410, 1);
    e.mem.set_u32(process + 0x41c, 0x62);
    e.mem.set_u32(process + 0x3ac, 7);
    e.mem.set_f32(process + 0x384, 9.0);

    let buffer = 0x1234u32;
    args![process, buffer].to_vec()
}

fn prepare_test_high_process_load_game_ov2_old_version_discards_a_field(
    e: &mut Engine,
) -> Vec<u32> {
    actions_list_doubles(e);
    let (buffer, stream) = buffer_doubles(e, 7);
    let this = e.mem.alloc(0x500);
    for offset in [0x264u32, 0x25c, 0x260] {
        let head = e.mem.alloc(8);
        e.mem.set_u32(this + offset, head);
    }

    let bytes = [
        1u8, 2, 3, 4, 5, 6, 0xde, 0xad, 0xbe, 0xef, 0x11, 0x22, 0x33, 0x44,
    ];
    e.mem.write(stream, &bytes);
    args![this, buffer].to_vec()
}

fn prepare_test_high_process_evaluate_combat_detection_lists_groups(e: &mut Engine) -> Vec<u32> {
    let s = scene(e);
    let (process, actor) = (s.process, s.actor);
    slot_ret(e, ACTOR_VT, 0x3f8, 7);
    slot_ret(e, ACTOR_VT, 0x428, 1);
    let same = combat_entry(e, 0x5001, 7, 0, 0);
    let other = combat_entry(e, 0x5002, 9, 1, 1);
    state_fill_list(e, process + 0x27c, &[same, other]);

    let cell = e.mem.alloc(4);
    e.mem.set_u32(cell, 0x6000);
    e.register_double(0x006d_ad90, |e, a| {
        let _ = a;
        word(e.mem.u32(FRAME_CELL + 4))
    });
    e.mem.set_u32(FRAME_CELL + 4, cell);
    let member_process = e.mem.alloc(0x40);
    state_vtable(e, member_process, OTHER_VT);
    slot_ret(e, OTHER_VT, 0x1c4, 1);
    e.register_double(REFERENCE_PROCESS, move |_, _a| word(member_process));
    args![process, actor].to_vec()
}

fn prepare_test_high_process_evaluate_combat_detection_lists_group_stops(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let s = scene(e);
    let (process, actor) = (s.process, s.actor);
    slot_ret(e, ACTOR_VT, 0x3f8, 7);
    slot_ret(e, ACTOR_VT, 0x428, 0);
    let first = combat_entry(e, 0x5001, 9, 0, 0);
    let second = combat_entry(e, 0x5002, 9, 0, 0);
    state_fill_list(e, process + 0x27c, &[first, second]);
    if stage == 0 {
        return args![process, actor].to_vec();
    }

    e.call(0x0090_31b0, &args![process, actor]);

    let s = scene(e);
    let (process, actor) = (s.process, s.actor);
    let asked = Rc::new(Cell::new(0));
    let counter = asked.clone();
    on_slot(e, ACTOR_VT, 0x3f8, move |_, _| {
        counter.set(counter.get() + 1);
        word(if counter.get() == 1 { 7 } else { 8 })
    });
    slot_ret(e, ACTOR_VT, 0x428, 1);
    let first = combat_entry(e, 0x5001, 9, 0, 0);
    let second = combat_entry(e, 0x5002, 9, 0, 0);
    state_fill_list(e, process + 0x27c, &[first, second]);
    args![process, actor].to_vec()
}

fn prepare_test_high_process_evaluate_combat_detection_lists_aggro(e: &mut Engine) -> Vec<u32> {
    let s = scene(e);
    let (process, actor, player) = (s.process, s.actor, s.player);
    let (attacked, ignored, reported) = (0x5100u32, 0x5200u32, 0x5300u32);
    let calm = combat_entry(e, attacked, 0, 1, 0);
    let on_player = combat_entry(e, player, 0, 0, 0);
    let already = combat_entry(e, reported, 0, 0, 0);
    let _ = ignored;
    state_fill_list(e, process + 0x274, &[calm, on_player, already]);

    e.register_double(0x008b_87a0, |e, a| {
        let reported = a[1] == 0x5300;
        e.mem.set_u8(a[2], reported as u8);
        word(0x55)
    });
    e.register_double(0x008b_ffc0, |_, _| word(1));
    let reaction = Rc::new(Cell::new(0));
    let seen = reaction.clone();
    e.register_double(0x008b_06d0, move |e, a| {
        seen.set(e.mem.u32(a[3]));
        word(1)
    });
    args![process, actor].to_vec()
}

fn prepare_test_high_process_evaluate_combat_detection_lists_after_lists(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let s = scene(e);
    let (process, actor) = (s.process, s.actor);
    state_fill_list(e, process + 0x38c, &[0x7001]);
    if stage == 0 {
        return args![process, actor].to_vec();
    }

    e.call(0x0090_31b0, &args![process, actor]);

    let s = scene(e);
    let (process, actor) = (s.process, s.actor);
    state_fill_list(e, process + 0x38c, &[0x7001]);
    slot_ret(e, PROCESS_VT, 0x20c, 0x7700);
    e.register_double(0x0041_ca90, |_, a| {
        word(if a[0] == 0x7700 { 0xe } else { 0 })
    });
    if stage == 1 {
        return args![process, actor].to_vec();
    }

    e.call(0x0090_31b0, &args![process, actor]);

    let s = scene(e);
    let (process, actor) = (s.process, s.actor);
    state_fill_list(e, process + 0x394, &[0x7001]);
    e.register_double(0x0049_3bb0, |_, _| word(1));
    args![process, actor].to_vec()
}

fn prepare_test_high_process_evaluate_combat_detection_lists_avoid_and_spectators(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let s = scene(e);
    let (process, actor) = (s.process, s.actor);
    state_fill_list(e, process + 0x394, &[0x7001, 0x7002]);
    e.mem.set_f32(KNOCK_FLOAT, -1.0);
    e.register_double(0x008a_6650, |_, _| word(0));
    slot_ret(e, PROCESS_VT, 0x27c, 0x7700);
    e.register_double(0x0041_ca90, |_, _| word(0x16));
    if stage == 0 {
        return args![process, actor].to_vec();
    }

    e.call(0x0090_31b0, &args![process, actor]);
    let _ = (-1.0f32).to_bits();

    let s = scene(e);
    let (process, actor) = (s.process, s.actor);
    state_fill_list(e, process + 0x394, &[0x7001]);
    e.register_double(0x008a_6650, |_, _| word(1));
    if stage == 1 {
        return args![process, actor].to_vec();
    }

    e.call(0x0090_31b0, &args![process, actor]);

    let s = scene(e);
    let (process, actor) = (s.process, s.actor);
    let manager = e.mem.alloc(8);
    e.mem.set_u32(COMBAT_MANAGER_POINTER, manager);
    let one = combat_entry(e, 0x7101, 0, 0, 0);
    let two = combat_entry(e, 0x7102, 0, 0, 0);
    state_fill_list(e, process + 0x28c, &[one, two]);
    args![process, actor].to_vec()
}

fn prepare_test_high_process_process_guard_wait_to_attack_resets_the_state(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (proc, actor, state, _target) = wait_setup(e);

    actions_stub(e, 0x00aa_f128, 0);
    e.mem.set_u32(state + 0xc, 4);
    if stage == 0 {
        return args![proc, actor, state].to_vec();
    }

    e.call(0x0090_2c80, &args![proc, actor, state]);

    let guard = e.mem.alloc(0x100);
    let guard_table = vtable(e, &[(0x1f4, 0x00aa_f1f4)]);
    e.mem.set_u32(guard, guard_table);
    actions_stub(e, 0x00aa_f128, guard);
    actions_stub(e, 0x00aa_f230, 1);
    if stage == 1 {
        return args![proc, actor, state].to_vec();
    }

    e.call(0x0090_2c80, &args![proc, actor, state]);

    actions_stub(e, 0x00aa_f230, 0);
    e.mem.set_u32(proc + 0x368, 1);
    actions_stub(e, 0x00aa_f128, 0);
    let actor_table = e.mem.u32(actor);
    e.mem.set_u32(actor_table + 0x4b4, 0x00aa_f4b4);
    actions_stub(e, 0x00aa_f4b4, 1);
    args![proc, actor, state].to_vec()
}

fn prepare_test_high_process_process_guard_wait_to_attack_in_range(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (proc, actor, state, _target) = wait_setup(e);

    stub_float(e, 0x004a_7290, 50.0);
    if stage == 0 {
        return args![proc, actor, state].to_vec();
    }

    e.call(0x0090_2c80, &args![proc, actor, state]);

    actions_stub(e, 0x0084_e3a0, 3);
    if stage == 1 {
        return args![proc, actor, state].to_vec();
    }

    e.call(0x0090_2c80, &args![proc, actor, state]);
    let _call = &actions_calls_to(e, 0x00aa_f33c)[0];

    actions_stub(e, 0x0084_e3a0, 0);
    stub_float(e, 0x004a_7290, 10.0);
    if stage == 2 {
        return args![proc, actor, state].to_vec();
    }

    e.call(0x0090_2c80, &args![proc, actor, state]);

    stub_float(e, 0x004a_7290, 50.0);
    stub_float(e, 0x0062_1b00, 1.0);
    e.mem.set_u32(state + 0xc, 0);
    if stage == 3 {
        return args![proc, actor, state].to_vec();
    }

    e.call(0x0090_2c80, &args![proc, actor, state]);

    e.mem.set_u32(proc + 0x368, 1);
    args![proc, actor, state].to_vec()
}

fn prepare_test_high_process_process_guard_wait_to_attack_out_of_range(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (proc, actor, state, _target) = wait_setup(e);
    stub_float(e, 0x004a_7290, 500.0);
    actions_stub(e, 0x0067_a460, 0);
    e.mem.set_u32(state + 0xc, 4);
    e.mem.set_f32(state + 0x10, 2.0);
    if stage == 0 {
        return args![proc, actor, state].to_vec();
    }

    e.call(0x0090_2c80, &args![proc, actor, state]);
    let _ = e.vcall(proc, 0x128, &args![]).u32();

    actions_stub(e, 0x0067_a460, 1);
    args![proc, actor, state].to_vec()
}

fn prepare_test_high_process_process_use_idle_marker_stops_moving_and_paths(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (proc, actor, _target) = idle_setup(e, 0);

    actions_stub(e, 0x0091_5ef0, 1);
    if stage == 0 {
        return args![proc, actor, 0x6600u32].to_vec();
    }

    e.call(0x0090_1c70, &args![proc, actor, 0x6600u32]);

    actions_stub(e, 0x0091_5ef0, 0);
    actions_stub(e, 0x008b_3bd0, 1);
    stub_float(e, 0x0057_23b0, 100.0);
    stub_float(e, 0x0067_8670, 5.0);
    if stage == 1 {
        return args![proc, actor, 0x6600u32].to_vec();
    }

    e.call(0x0090_1c70, &args![proc, actor, 0x6600u32]);

    stub_float(e, 0x0057_23b0, 10.0);
    args![proc, actor, 0x6600u32].to_vec()
}

fn prepare_test_high_process_process_use_idle_marker_target_far_or_turning(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (proc, actor, target) = idle_setup(e, 0);

    stub_float(e, 0x0059_5c80, 1000.0);
    actions_stub(e, 0x008b_37c0, 0);
    if stage == 0 {
        return args![proc, actor, 0u32].to_vec();
    }

    e.call(0x0090_1c70, &args![proc, actor, 0u32]);

    stub_float(e, 0x0059_5c80, 1.0);
    e.register_double(0x0040_8860, |_, a| Ret {
        st0: f64::from(f32::from_bits(a[0])),
        ..Ret::default()
    });

    e.register_double(0x0043_9ef0, |e, a| {
        e.mem.set_f32(a[1] + 8, 250.0);
        actions_ret(a[1])
    });
    if stage == 1 {
        return args![proc, actor, 0u32].to_vec();
    }

    e.call(0x0090_1c70, &args![proc, actor, 0u32]);

    e.register_double(0x0043_9ef0, |e, a| {
        e.mem.set_f32(a[1] + 8, 1.0);
        actions_ret(a[1])
    });
    let target_node = e.mem.alloc(0x20);
    e.mem.set_f32(target_node + 8, 3.0);
    let actor_node = e.mem.alloc(0x20);
    e.mem.set_f32(actor_node + 8, 2.0);
    e.register_double(0x0043_0830, move |_, a| {
        actions_ret(if a[0] == target {
            target_node
        } else {
            actor_node
        })
    });
    stub_float(e, 0x004b_15e0, 0.5);
    e.register_double(0x0040_8840, |_, a| Ret {
        st0: f64::from(f32::from_bits(a[0])),
        ..Ret::default()
    });
    actions_stub(e, 0x008b_b5c0, 0);
    args![proc, actor, 0u32].to_vec()
}

fn prepare_test_high_process_process_use_idle_marker_picks_an_idle(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (proc, actor, _target) = idle_setup(e, 0);
    stub_float(e, 0x0059_5c80, 1.0);
    e.register_double(0x0043_9ef0, |e, a| {
        e.mem.set_f32(a[1] + 8, 1.0);
        actions_ret(a[1])
    });
    e.register_double(0x0040_8860, |_, a| Ret {
        st0: f64::from(f32::from_bits(a[0])),
        ..Ret::default()
    });
    let node = e.mem.alloc(0x20);
    e.register_double(0x0043_0830, move |_, _| actions_ret(node));
    stub_float(e, 0x004b_15e0, 0.0);
    e.register_double(0x0040_8840, |_, a| Ret {
        st0: f64::from(f32::from_bits(a[0])),
        ..Ret::default()
    });
    actions_stub(e, 0x0090_58e0, 0);
    actions_stub(e, 0x0090_5910, 0);
    actions_stub(e, 0x0047_a030, 3);
    actions_stub(e, 0x00ec_adb8, 7);
    let table = e.mem.alloc(12);
    for (index, idle) in [0x1010u32, 0x1020, 0x1030].into_iter().enumerate() {
        e.mem.set_u32(table + 4 * index as u32, idle);
    }
    e.register_double(0x0087_7a30, move |_, a| actions_ret(table + 4 * a[1]));

    if stage == 0 {
        return args![proc, actor, 0u32].to_vec();
    }

    e.call(0x0090_1c70, &args![proc, actor, 0u32]);

    actions_stub(e, 0x0049_85f0, 0);
    if stage == 1 {
        return args![proc, actor, 0u32].to_vec();
    }

    e.call(0x0090_1c70, &args![proc, actor, 0u32]);

    actions_stub(e, 0x0047_9e80, 1);
    actions_stub(e, 0x0049_85f0, 1);
    e.mem.set_u32(proc + 0x190, 1);
    if stage == 2 {
        return args![proc, actor, 0u32].to_vec();
    }

    e.call(0x0090_1c70, &args![proc, actor, 0u32]);

    if stage == 3 {
        return args![proc, actor, 0u32].to_vec();
    }

    e.call(0x0090_1c70, &args![proc, actor, 0u32]);

    actions_stub(e, 0x00aa_f234, 1);
    e.mem.set_u32(proc + 0x190, 0);
    args![proc, actor, 0u32].to_vec()
}

fn prepare_test_high_process_process_use_idle_marker_gives_up_without_a_target(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (proc, actor, _target) = idle_setup(e, 0);
    e.mem.set_u32(proc + 0x40, 0);
    if stage == 0 {
        return args![proc, actor, 0u32].to_vec();
    }

    e.call(0x0090_1c70, &args![proc, actor, 0u32]);

    let target = e.mem.alloc(0x40);
    e.register_double(0x00aa_f08c, move |e, a| {
        e.mem.set_u32(a[0] + 0x40, target);
        actions_ret(0)
    });
    actions_stub(e, 0x0040_1170, 0x31);
    args![proc, actor, 0u32].to_vec()
}

fn prepare_test_fn_008f21f0_timer_and_attack(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (p, actor, _player) = take_back_world(e);

    e.set(p, HighProcess::fTakeBackTimer, -1.0);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008f21f0, &args![p, actor]);

    returning_float(e, FRAME_TIME, 2.0);
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008f21f0, &args![p, actor]);

    e.set(p, HighProcess::fTakeBackTimer, 1.0);
    args![p, actor].to_vec()
}

fn prepare_test_fn_008f21f0_greets_and_takes_the_stolen_items_back(e: &mut Engine) -> Vec<u32> {
    let (p, actor, _player) = take_back_world(e);
    e.set(p, HighProcess::fTakeBackTimer, 20.0);
    returning_float(e, FRAME_TIME, 0.0);

    let crime = e.mem.alloc(0x40);
    let node = e.mem.alloc(8);
    e.mem.set_u32(node, crime);
    returning(e, EXTRA_GET_PLAYER_CRIME_LIST, node);
    returning(e, CRIME_WORD_AT_24, 0x3434);
    returning(e, EXTRA_GET_CONTAINER_CHANGES, 0x5656);
    e.register_double(EXTRA_GET_PLAYER_CRIME_LIST, move |e, _| {
        let removed = e.mem.u32(0x7c10_0000);
        ret(if removed == 0 { node } else { 0 })
    });
    global_word(e, 0x7c10_0000, 0);
    e.register_double(PROCESS_LISTS_REMOVE_CRIME, |e, _| {
        e.mem.set_u32(0x7c10_0000, 1);
        ret(0)
    });
    args![p, actor].to_vec()
}

fn prepare_test_fn_008f21f0_finishes_or_walks_to_the_player(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _player) = take_back_world(e);
    e.set(p, HighProcess::fTakeBackTimer, 20.0);
    returning_float(e, FRAME_TIME, 0.0);

    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(SLOT_GET_CURRENT_ACTION_COMPLETE_DIALOGUE, 1)],
    );
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008f21f0, &args![p, actor]);

    let package = e
        .vcall(p.addr(), SLOT_GET_PACKAGE_THAT_IS_RUNNING, &args![])
        .u32();
    give_vtable(e, package, PACKAGE_TABLE, &[(PACKAGE_SLOT_0X144, 0)]);
    e.register_double(DISTANCE_FROM_REFERENCE, |_, _| Ret {
        st0: 400.0,
        ..Ret::default()
    });
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008f21f0, &args![p, actor]);

    e.register_double(DISTANCE_FROM_REFERENCE, |_, _| Ret {
        st0: 4000.0,
        ..Ret::default()
    });
    if stage == 2 {
        return args![p, actor].to_vec();
    }

    e.call(0x008f21f0, &args![p, actor]);

    e.register_double(DISTANCE_FROM_REFERENCE, |_, _| Ret {
        st0: f64::NAN,
        ..Ret::default()
    });
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_observe_combat_needs_an_observe_package(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _package) = observe_world(e);
    returning(e, PACKAGE_TYPE, 0x10);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008db810, &args![p, actor]);

    give_vtable(e, p.addr(), PROCESS_TABLE, &[(0x27c, 0)]);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_observe_combat_avoids_the_threats_of_a_flee_package(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _package) = observe_world(e);

    returning(e, 0x008d_0300, 1);
    returning(e, 0x0044_ddc0, 2);
    returning(e, RT_DYNAMIC_CAST, 0x6000);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008db810, &args![p, actor]);

    let arrays = calls_to(e, 0x008c_1c00);

    let _ = arrays[0][0];

    returning(e, RT_DYNAMIC_CAST, 0);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_observe_combat_without_threats_goes_on(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _package) = observe_world(e);

    let live = SUB_TABLE + 0x10_0000 + 8;
    returning(e, live, 0);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008db810, &args![p, actor]);

    returning(e, 0x009f_7fe0, 1);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_observe_combat_hides_from_the_fight(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _package) = observe_world(e);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008db810, &args![p, actor]);
    let _ = calls_to(e, 0x006e_5510)[0][0];
    let _ = [
        0x009f_8020,
        ACTOR_IS_PATHING_COMPLETE,
        0x009f_7f20,
        0x009f_7d70,
        0x008a_c890,
        0x006e_5510,
        0x006e_29f0,
        0x006d_ce10,
        0x006d_cce0,
        0x004f_f7e0,
        0x006d_3b00,
        0x006d_61e0,
        0x008b_b630,
        0x0089_4d60,
        ACTOR_SET_MOVE_MODE,
        0x009d_e2b0,
        slot_target(PROCESS_TABLE, 0x350),
        0x006e_55e0,
        0x008b_3b90,
    ];

    returning_float(e, 0x0057_2380, 80.0);
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008db810, &args![p, actor]);

    returning(e, 0x009d_e2b0, 0);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_observe_combat_hide_variants(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _) = observe_world(e);

    returning(e, 0x008b_b630, 0);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008db810, &args![p, actor]);

    returning(e, 0x008b_b630, 1);
    returning(e, 0x0089_4d60, 1);
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008db810, &args![p, actor]);

    let form = e.mem.alloc(0x80);
    let sub = form + 0x30;
    give_vtable(e, sub, 0x7700_0000, &[(0x28, 1)]);
    returning(e, 0x0041_81e0, form);
    give_vtable(e, actor, ACTOR_TABLE, &[(0x21c, 1)]);
    if stage == 2 {
        return args![p, actor].to_vec();
    }

    e.call(0x008db810, &args![p, actor]);

    returning(e, 0x0082_5c00, 0x5dc);
    if stage == 3 {
        return args![p, actor].to_vec();
    }

    e.call(0x008db810, &args![p, actor]);

    returning(e, ACTOR_IS_PATHING_COMPLETE, 0);
    if stage == 4 {
        return args![p, actor].to_vec();
    }

    e.call(0x008db810, &args![p, actor]);

    give_vtable(e, actor, ACTOR_TABLE, &[(0x218, 1)]);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_accompany_early_exits(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (p, actor, target) = accompany_world(e);

    give_vtable(e, p.addr(), PROCESS_TABLE, &[(0x27c, 0)]);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e0b00, &args![p, actor]);

    give_vtable(e, p.addr(), PROCESS_TABLE, &[(0x27c, ACCOMPANY_PACKAGE)]);
    returning(e, PACKAGE_FLAG_10000, 1);
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e0b00, &args![p, actor]);

    returning(e, PACKAGE_FLAG_10000, 0);
    e.register_double(ACTOR_PROCESS, |_, _| ret(0));
    if stage == 2 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e0b00, &args![p, actor]);

    e.mem.set_u32(p.addr() + 0x40, 0);
    give_vtable(e, target, OTHER_TABLE, &[(0x100, 0)]);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_accompany_without_an_actor_target(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, target) = accompany_world(e);
    give_vtable(e, target, OTHER_TABLE, &[(0x100, 0)]);
    returning(e, WORD_AT_0XC, 0x77);
    returning(e, ACTOR_IS_PATHING_COMPLETE, 0);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e0b00, &args![p, actor]);

    returning(e, REFERENCE_HOLDS_OBJECT, 1);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_accompany_dead_target(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (p, actor, target) = accompany_world(e);
    give_vtable(e, target, OTHER_TABLE, &[(0x22c, 1)]);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e0b00, &args![p, actor]);

    give_vtable(e, target, OTHER_TABLE, &[(0x22c, 0)]);
    returning(e, REFERENCE_FLAG_800, 1);
    returning(e, ACTOR_IS_PATHING_COMPLETE, 0);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_accompany_waits_for_a_far_target(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _target) = accompany_world(e);

    returning_float(e, DISTANCE_FROM_REFERENCE, 350.0);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e0b00, &args![p, actor]);

    let _ = calls_to(e, PACKAGE_FLAG_10000)[0][0];

    returning_float(e, DISTANCE_FROM_REFERENCE, 450.0);
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e0b00, &args![p, actor]);

    put_point(e, ACCOMPANY_TARGET_POSITION, 50.0, 0.0, 0.0);
    returning_float(e, DISTANCE_FROM_REFERENCE, 350.0);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_accompany_runs_after_a_far_target(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _target) = accompany_world(e);

    e.register_double(slot_target(TARGET_PROCESS_TABLE, 0x98), |e, a| {
        put_point(e, a[1], 500.0, 0.0, 0.0);
        Ret::default()
    });
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e0b00, &args![p, actor]);

    let _ = calls_to(e, ACTOR_SET_PATHFINDING_GOAL);

    returning(e, ACTOR_IS_PATHING, 1);
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e0b00, &args![p, actor]);

    returning(e, ACTOR_IS_PATHING, 0);
    e.register_double(MOVER_POSITION, |e, a| {
        let x = if a[0] == 0x6100 { 50.0 } else { 0.0 };
        put_point(e, a[1], x, 0.0, 0.0);
        ret(a[1])
    });
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_accompany_keeps_its_points_in_the_frame(
    e: &mut Engine,
) -> Vec<u32> {
    let (p, actor, _) = accompany_world(e);
    returning_float(e, DISTANCE_FROM_REFERENCE, 350.0);

    let _ = e.with_stack(12, |e, _| e.next_stack_local(0xac));
    args![p, actor].to_vec()
}

fn prepare_test_high_process_save_game_and_load_game_round_trip(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    actions_list_doubles(e);
    let (tes, stream) = stream_doubles(e, 0x7d, true);
    actions_stub(e, 0x0092_4560, 0);
    actions_stub(e, 0x0092_4b90, 0);
    actions_stub(e, 0x0092_6350, 0);
    actions_stub(e, 0x0085_7bd0, 0);
    global(e, 0x011d_ea3c, 0x0abc_0000);
    let this = e.mem.alloc(0x500);
    fill_saved_fields(e, this);
    let _ = set_form_fields(e, this, &[0x30c, 0x2a4, 0x3f0, 0x41c, 0x370]);

    let actor_form = e.mem.alloc(0x20);
    e.mem.set_u32(actor_form + 0xc, 0x00ee_0001);
    let state = detection_state_for(e, actor_form, 3);
    e.mem.set_u32(state + 4, 2);
    e.mem.set_u8(state + 0x1e, 1);
    let list = make_list(e, &[state]);
    e.mem.set_u32(this + 0x25c, list);
    e.mem.set_u32(this + 0x2f0, 0);

    e.register_double(0x0048_39c0, |_, a| actions_ret(a[0]));
    if stage == 0 {
        return args![this, 0u32, 0u32].to_vec();
    }

    e.call(0x008f_aa50, &args![this, 0u32, 0u32]);

    let _ = e.mem.u32(tes + 0x14);

    e.mem.set_u32(tes + 0x14, stream);
    let fresh = e.mem.alloc(0x500);
    let fresh_list = e.mem.alloc(8);
    e.mem.set_u32(fresh + 0x25c, fresh_list);
    args![fresh, 0u32, 0u32, 0u32].to_vec()
}

fn prepare_test_high_process_load_game_reports_a_missing_block_tag(e: &mut Engine) -> Vec<u32> {
    actions_list_doubles(e);
    let (_tes, stream) = stream_doubles(e, 0x71, true);
    actions_stub(e, 0x0092_4b90, 0);
    actions_stub(e, 0x0092_6350, 0);
    global(e, 0x011d_ea3c, 0x0abc_0000);
    actions_stub(e, 0x004f_d3c0, 0);
    e.mem.set_u32(stream, 0x1234_5678);
    let this = e.mem.alloc(0x500);
    e.mem.set_u32(this + 0x25c, e.mem.u32(this + 0x25c));
    let detected = e.mem.alloc(8);
    e.mem.set_u32(this + 0x25c, detected);
    e.register_double(0x0048_39c0, |_, a| actions_ret(a[0]));
    args![this, 0u32, 0u32, 0u32].to_vec()
}

fn prepare_test_fn_009026c0_finds_an_intruder(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (proc, actor, state, candidate) = intruder_setup(e);

    let table = e.mem.u32(proc);
    e.mem.set_u32(table + 0x294, 0x00aa_f294);
    e.mem.set_u32(table + 0x2a4, 0x00aa_f2a4);
    actions_stub(e, 0x00aa_f294, 0);
    actions_stub(e, 0x00aa_f2a4, 0);
    actions_stub(e, 0x0067_f390, 0);
    if stage == 0 {
        return args![proc, actor, state, 1u8].to_vec();
    }

    e.call(0x0090_26c0, &args![proc, actor, state, 1u8]);

    if stage == 1 {
        return args![proc, actor, state, 0u8].to_vec();
    }

    e.call(0x0090_26c0, &args![proc, actor, state, 0u8]);

    stub_float(e, 0x004a_7290, 400.0);
    actions_stub(e, 0x008b_3d30, 0);
    if stage == 2 {
        return args![proc, actor, state, 0u8].to_vec();
    }

    e.call(0x0090_26c0, &args![proc, actor, state, 0u8]);

    stub_float(e, 0x004a_7290, 4.0);
    actions_stub(e, 0x008b_06d0, 0);
    if stage == 3 {
        return args![proc, actor, state, 0u8].to_vec();
    }

    e.call(0x0090_26c0, &args![proc, actor, state, 0u8]);

    actions_stub(e, 0x008b_06d0, 1);
    actions_stub(e, 0x0045_cd60, 1);
    if stage == 4 {
        return args![proc, actor, state, 0u8].to_vec();
    }

    e.call(0x0090_26c0, &args![proc, actor, state, 0u8]);

    actions_stub(e, 0x0045_cd60, 0);
    let candidate_table = e.mem.u32(candidate);
    actions_stub(e, 0x00aa_f230, 1);
    if stage == 5 {
        return args![proc, actor, state, 0u8].to_vec();
    }

    e.call(0x0090_26c0, &args![proc, actor, state, 0u8]);

    let _ = candidate_table;
    actions_stub(e, 0x00aa_f230, 0);

    actions_stub(e, 0x0067_a7e0, 0);
    args![proc, actor, state, 0u8].to_vec()
}

fn prepare_test_fn_009026c0_skips_a_candidate_at_a_nan_distance(e: &mut Engine) -> Vec<u32> {
    let (proc, actor, state, _candidate) = intruder_setup(e);
    let table = e.mem.u32(proc);
    e.mem.set_u32(table + 0x294, 0x00aa_f294);
    e.mem.set_u32(table + 0x2a4, 0x00aa_f2a4);
    actions_stub(e, 0x00aa_f294, 0);
    actions_stub(e, 0x00aa_f2a4, 0);
    actions_stub(e, 0x0067_f390, 0);
    stub_float(e, 0x004a_7290, f64::NAN);

    e.map(0, 0x1000);
    actions_stub(e, 0, 0);
    args![proc, actor, state, 1u8].to_vec()
}

fn prepare_test_fn_009026c0_walks_back_when_nothing_is_found(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (proc, actor, state, _candidate) = intruder_setup(e);
    actions_stub(e, 0x0067_a7e0, 0);
    actions_stub(e, 0x008b_3d30, 0);
    let table = e.mem.u32(proc);
    e.mem.set_u32(table + 0x84c, 0x00aa_f84c);
    actions_stub(e, 0x00aa_f84c, 0);

    let guard_table = vtable(e, &[(0x1f4, 0x00aa_f1f4)]);
    let guard = object(e, 0x100, guard_table);
    actions_stub(e, 0x00aa_f128, guard);
    stub_float(e, 0x0040_19d0, 10.0);
    let position = e.mem.alloc(12);
    actions_stub(e, 0x00aa_f1f4, position);
    if stage == 0 {
        return args![proc, actor, state, 1u8].to_vec();
    }

    e.call(0x0090_26c0, &args![proc, actor, state, 1u8]);

    actions_stub(e, 0x0055_b980, 0x5100);
    actions_stub(e, 0x0067_6280, 3);
    if stage == 1 {
        return args![proc, actor, state, 1u8].to_vec();
    }

    e.call(0x0090_26c0, &args![proc, actor, state, 1u8]);

    actions_stub(e, 0x0055_b980, 0);
    actions_stub(e, 0x0044_ddc0, 0);
    let reference = e.mem.alloc(0x40);
    e.mem.set_u32(proc + 0x44, reference);
    let form = 0x4400u32;
    global(e, 0x011c_a248, form);
    actions_stub(e, 0x007a_f430, form);
    actions_stub(e, 0x008b_3bd0, 0);
    let reference_node = e.mem.alloc(0x20);
    e.mem.set_f32(reference_node + 8, 5.0);
    let actor_node = e.mem.alloc(0x20);
    e.mem.set_f32(actor_node + 8, 1.0);
    e.register_double(0x0043_0830, move |_, a| {
        actions_ret(if a[0] == reference {
            reference_node
        } else {
            actor_node
        })
    });
    e.register_double(0x0040_8840, |_, a| Ret {
        st0: f64::from(f32::from_bits(a[0])),
        ..Ret::default()
    });
    put_double(e, 0x0102_3128, 0.5);
    put_double(e, 0x0101_2060, 0.0);
    actions_stub(e, 0x008b_b5c0, 0);
    if stage == 2 {
        return args![proc, actor, state, 1u8].to_vec();
    }

    e.call(0x0090_26c0, &args![proc, actor, state, 1u8]);

    e.mem.set_f32(actor_node + 8, 4.8);
    if stage == 3 {
        return args![proc, actor, state, 1u8].to_vec();
    }

    e.call(0x0090_26c0, &args![proc, actor, state, 1u8]);

    e.mem.set_f32(actor_node + 8, 1.0);
    actions_stub(e, 0x008b_3bd0, 1);
    args![proc, actor, state, 1u8].to_vec()
}

fn prepare_test_process_alarm_early_exits(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (p, actor, _entry, target, _package) = alarm_world(e);

    returning(e, CLASS_IS_GUARD, 1);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008ecf20, &args![p, actor]);

    returning(e, CLASS_IS_GUARD, 0);
    give_vtable(e, actor, ACTOR_TABLE, &[(ACTOR_SLOT_STATE, 4)]);
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008ecf20, &args![p, actor]);

    give_vtable(e, actor, ACTOR_TABLE, &[(ACTOR_SLOT_STATE, 0)]);
    let player = e.global::<u32>(PLAYER_POINTER);
    let _ = target;
    returning(e, PACKAGE_TARGET_GET_REFERENCE, player);
    returning(e, ACTOR_BYTE_AT_680_TEST, 1);
    args![p, actor].to_vec()
}

fn prepare_test_process_alarm_walks_the_crimes(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (p, actor, _entry, _target, _package) = alarm_world(e);
    stub(e, &[ACTOR_GET_SHOULD_ATTACK, ACTOR_END_INTERRUPT_PACKAGE]);

    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008ecf20, &args![p, actor]);

    returning(e, ACTOR_GET_SHOULD_ATTACK, 1);
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008ecf20, &args![p, actor]);

    returning(e, ACTOR_GET_SHOULD_ATTACK, 0);
    returning(e, BYTE_AT_2C, 1);
    args![p, actor].to_vec()
}

fn prepare_test_process_alarm_the_target_that_answers_takes_the_extra_data(
    e: &mut Engine,
) -> Vec<u32> {
    let (p, actor, _entry, target, _package) = alarm_world(e);
    stub(e, &[ACTOR_GET_SHOULD_ATTACK, ACTOR_END_INTERRUPT_PACKAGE]);
    give_vtable(e, target, 0x7600_0000, &[(ACTOR_SLOT_0X448, 1)]);
    returning(e, EXTRA_GET_TYPE_1A, 0x5252);
    args![p, actor].to_vec()
}

fn prepare_test_process_dialogue_other_package_types_add_minus_two(e: &mut Engine) -> Vec<u32> {
    let (p, actor, _package, _target_of, _started_by) = process_dialogue_world(e);
    returning(e, PACKAGE_TYPE, 7);
    args![p, actor].to_vec()
}

fn prepare_test_process_dialogue_needs_both_actors_to_run_the_package(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, package, target_of, started_by) = process_dialogue_world(e);

    e.register_double(ACTOR_PROCESS, move |_, a| {
        ret(if a[0] == target_of { 0 } else { 0x7c00_0000 })
    });
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008ec460, &args![p, actor]);

    returning(e, ACTOR_PROCESS, 0x7c00_0000);
    global_word(e, PLAYER_POINTER, started_by);
    returning(e, ACTOR_CURRENT_PACKAGE, package + 1);
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008ec460, &args![p, actor]);

    returning(e, ACTOR_CURRENT_PACKAGE, package);
    args![p, actor].to_vec()
}

fn prepare_test_process_dialogue_creates_the_conversation(e: &mut Engine) -> Vec<u32> {
    let (p, actor, _package, _target_of, _started_by) = process_dialogue_world(e);
    returning(e, DIALOGUE_CONVERSATION, 0);
    returning(e, PACKAGE_DIALOGUE_TOPIC, 0x3030);
    e.register_double(CONVERSATION_CONSTRUCTOR, |_, a| ret(a[0] + 1));
    args![p, actor].to_vec()
}

fn prepare_test_process_dialogue_counts_down_the_package_timer(e: &mut Engine) -> Vec<u32> {
    let (p, actor, package, _target_of, _started_by) = process_dialogue_world(e);
    returning_float(e, FRAME_TIME, 0.5);
    e.mem.set_f32(package + 0x90, 2.0);
    args![p, actor].to_vec()
}

fn prepare_test_process_dialogue_speaks_or_finishes(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (p, actor, package, target_of, started_by) = process_dialogue_world(e);

    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[
            (SLOT_GET_CURRENT_ACTION_COMPLETE_DIALOGUE, 0),
            (SLOT_GET_SOUND_HANDLE, 0),
        ],
    );
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008ec460, &args![p, actor]);

    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[
            (SLOT_GET_CURRENT_ACTION_COMPLETE_DIALOGUE, 1),
            (SLOT_GET_SOUND_HANDLE, 0x7d00),
        ],
    );
    returning(e, ACTOR_CURRENT_PACKAGE, package);
    e.mem.set_f32(p.addr() + 0x2b4, 9.0);
    let other_process = e.mem.alloc(0x400);
    e.mem.set_f32(other_process + 0x2b4, 9.0);

    let _ = (target_of, started_by);
    returning(e, ACTOR_PROCESS, other_process);
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008ec460, &args![p, actor]);

    returning(e, SOUND_HANDLE_IS_VALID, 1);
    args![p, actor].to_vec()
}

fn prepare_test_process_dialogue_turns_the_actors_toward_each_other(e: &mut Engine) -> Vec<u32> {
    let (p, actor, package, target_of, started_by) = process_dialogue_world(e);
    let _ = package;

    returning(e, PACKAGE_FLAG_100000, 0);
    let starter_position = e.mem.alloc(16);
    let target_position = e.mem.alloc(16);
    e.mem.set_f32(starter_position, 1.0);
    e.mem.set_f32(starter_position + 4, 2.0);
    e.mem.set_f32(starter_position + 8, 3.0);
    give_vtable(
        e,
        started_by,
        0x7700_0000,
        &[
            (ACTOR_SLOT_POSITION, starter_position),
            (ACTOR_SLOT_IS_ACTOR, 1),
            (ACTOR_SLOT_STATE, 0),
            (ACTOR_SLOT_0X2BC, 0),
        ],
    );
    give_vtable(
        e,
        target_of,
        0x7600_0000,
        &[
            (ACTOR_SLOT_ADD_PACKAGE, 0),
            (ACTOR_SLOT_0X2BC, 0),
            (ACTOR_SLOT_POSITION, target_position),
        ],
    );

    returning(e, ACTOR_MOVE_MODE_BITS_30, 1);
    returning_float(e, FRAME_TIME, 0.0);
    e.mem.set_f32(package + 0x90, 5.0);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_buy_object(e: &mut Engine) -> Vec<u32> {
    let (p, actor, _seller, _entry, _package) = buy_world(e);
    args![p, actor].to_vec()
}

fn prepare_test_high_process_process_buy_object_other_cases(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _seller, _entry, _package) = buy_world(e);

    returning(e, REFERENCE_FLAG_800, 1);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e59c0, &args![p, actor]);

    returning(e, REFERENCE_FLAG_800, 0);
    e.mem.set_u32(p.addr() + LOW_ACQUIRE_OBJECT, 0);
    args![p, actor].to_vec()
}

fn prepare_test_process_ambush_wait_attacks_a_detected_player_in_range(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _package) = ambush_world(e);
    let _ = e.global::<u32>(PLAYER_POINTER);
    returning(e, ACTOR_GET_SHOULD_ATTACK, 1);
    returning(e, ACTOR_DETECTION_LEVEL, 5);

    e.register_double(DISTANCE_FROM_REFERENCE, |_, _| Ret {
        st0: 100.0,
        ..Ret::default()
    });
    e.set(p, HighProcess::bHiding, 1);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008ee3e0, &args![p, actor]);

    e.register_double(DISTANCE_FROM_REFERENCE, |_, _| Ret {
        st0: 400.0,
        ..Ret::default()
    });
    args![p, actor].to_vec()
}

fn prepare_test_process_ambush_wait_targets_flagged_and_unflagged(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _package) = ambush_world(e);
    returning(e, PACKAGE_TARGET_WORD, 0x6000);

    e.mem.set_f32(p.addr() + 0x2e0, 0.0);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008ee3e0, &args![p, actor]);

    e.mem.set_f32(p.addr() + 0x2e0, 4.0);
    returning_float(e, FRAME_TIME, 1.0);
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008ee3e0, &args![p, actor]);

    let target = object_with_slots(
        e,
        0x7600_0000,
        &[(ACTOR_SLOT_0X22C, 0), (ACTOR_SLOT_IS_ACTOR, 0)],
    );
    e.mem.set_u32(p.addr() + 0x40, target);
    returning(e, REFERENCE_FLAG_20, 1);
    args![p, actor].to_vec()
}

fn prepare_test_process_ambush_wait_leaves_when_far_and_hides_when_near(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, package) = ambush_world(e);

    returning_float(e, PACKAGE_RADIUS_ACTOR_TO_LOCATION, 100.0);
    returning_float(e, ACTOR_DISTANCE_TO_POINT, 500.0);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008ee3e0, &args![p, actor]);

    returning_float(e, ACTOR_DISTANCE_TO_POINT, 20.0);
    e.mem.set_u16(package + 0x24, 1);
    returning(e, COVER_FIND, 1);
    let cover_list = e.mem.alloc(0x20);
    e.mem.set_u32(cover_list + 8, 5);
    returning(e, WORD_AT_8, 5);
    returning(e, COVER_ARRAY_ELEMENT, 0x6600);
    returning(e, COVER_LOCATION_WORLD, 0xaa);
    returning(e, COVER_LOCATION_CELL, 0xbb);
    returning(e, PATHING_LOCATION_COORDINATES, 0xcc);
    e.register_double(COVER_REQUEST_CONSTRUCTOR, |_, a| ret(a[0]));
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008ee3e0, &args![p, actor]);
    let _ = calls_to(e, ACTOR_SET_PATHFINDING_GOAL);

    if stage == 2 {
        return args![p, actor].to_vec();
    }

    e.call(0x008ee3e0, &args![p, actor]);

    e.mem.set_u16(package + 0x24, 0);
    returning_float(e, PACKAGE_RADIUS_ACTOR_TO_LOCATION, 450.0);
    returning_float(e, ACTOR_DISTANCE_TO_POINT, 200.0);
    args![p, actor].to_vec()
}

fn prepare_test_process_activate_one_hour_activates_a_target(e: &mut Engine) -> Vec<u32> {
    let (p, actor, _player, _package) = one_hour_world(e);
    returning(e, ACTOR_IS_PATHING_COMPLETE, 1);
    let target = object_with_slots(
        e,
        0x7600_0000,
        &[(ACTOR_SLOT_0X22C, 0), (ACTOR_SLOT_IS_ACTOR, 0)],
    );
    e.mem.set_u32(p.addr() + 0x40, target);

    args![p, actor, 0u32].to_vec()
}

fn prepare_test_process_activate_one_hour_uses_the_acquire_object(e: &mut Engine) -> Vec<u32> {
    let (p, actor, _player, _package) = one_hour_world(e);
    returning(e, ACTOR_IS_PATHING_COMPLETE, 1);
    let target = object_with_slots(
        e,
        0x7600_0000,
        &[(ACTOR_SLOT_0X22C, 0), (ACTOR_SLOT_IS_ACTOR, 0)],
    );
    e.mem.set_u32(p.addr() + 0x40, target);
    let entry = e.mem.alloc(0x40);
    e.mem.set_u32(entry + 4, 0x7001);
    e.mem.set_u32(entry + 0xc, 5);
    e.mem.set_u32(p.addr() + 0x64, entry);
    e.mem.set_i32(p.addr() + 0x58, 1);
    args![p, actor, 0u32].to_vec()
}

fn prepare_test_process_activate_one_hour_early_exits_and_walking(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _player, package) = one_hour_world(e);

    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(SLOT_GET_PACKAGE_THAT_IS_RUNNING, 0)],
    );
    if stage == 0 {
        return args![p, actor, 0u32].to_vec();
    }

    e.call(0x008f3940, &args![p, actor, 0u32]);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(SLOT_GET_PACKAGE_THAT_IS_RUNNING, package)],
    );

    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(SLOT_SET_TARGET_FOR_PACKAGE, 0)],
    );
    returning(e, ACTOR_IS_PATHING_COMPLETE, 0);
    if stage == 1 {
        return args![p, actor, 0u32].to_vec();
    }

    e.call(0x008f3940, &args![p, actor, 0u32]);

    let position = e.mem.alloc(16);
    e.mem.set_f32(position, 8.0);
    let target = object_with_slots(
        e,
        0x7600_0000,
        &[
            (ACTOR_SLOT_0X22C, 0),
            (ACTOR_SLOT_IS_ACTOR, 0),
            (ACTOR_SLOT_POSITION, position),
        ],
    );
    e.mem.set_u32(p.addr() + 0x40, target);
    give_vtable(e, package, PACKAGE_TABLE, &[(PACKAGE_SLOT_0X144, 0)]);
    returning_float(e, PACKAGE_RADIUS_ACTOR_TO_REF_TARGET, 30.0);
    returning(e, REFERENCE_GET_WORLD_SPACE, 0xaa);
    returning(e, REFERENCE_PATHING_CELL, 0xbb);
    if stage == 2 {
        return args![p, actor, 0u32].to_vec();
    }

    e.call(0x008f3940, &args![p, actor, 0u32]);
    let _ = calls_to(e, ACTOR_SET_PATHFINDING_GOAL);

    returning(e, MOBILE_GET_CURRENT_PROCESS_TYPE, 2);
    args![p, actor, 0u32].to_vec()
}

fn prepare_detection_pair_branches(e: &mut Engine, stage: u32) -> Vec<u32> {
    let scene = pair_scene(e);
    let (actor, other) = (scene.actor, scene.other);
    match stage {
        0 => {}
        1 | 2 => {
            e.register_double(0x008b_06d0, move |e, a| {
                e.mem.set_u32(a[3], 0);
                ret(u32::from(a[0] == actor && a[1] == other))
            });
            if stage == 2 {
                actions_stub(e, 0x00aa_d020, 1);
                actions_stub(e, 0x0059_f610, 1);
            }
        }
        3 | 4 => {
            e.register_double(0x008b_06d0, move |e, a| {
                e.mem.set_u32(a[3], 0);
                ret(u32::from(a[0] == other && a[1] == actor))
            });
            stub_float(e, 0x0047_eeb0, if stage == 3 { 0.75 } else { 0.25 });
        }
        5..=7 | 17 | 18 => {
            actions_stub(e, 0x0070_5cf0, 1);
            actions_stub(e, 0x0082_5c00, 5);
            stub_float(e, 0x004a_7290, if stage == 6 { 30.0 } else { 20.0 });
            if stage == 7 {
                actions_stub(e, 0x008a_78f0, 1);
            }
            if stage >= 17 {
                float_settings(e, &[(0x011c_d45c, -10.0)]);
                e.mem.set_i32(scene.state + 8, i32::from(stage == 18));
                actions_stub(e, 0x00aa_d030, 1);
            }
        }
        8..=10 => {
            actions_stub(e, 0x00aa_d030, 1);
            actions_stub(e, 0x00aa_d040, 0x9300);
            actions_stub(e, 0x005a_4320, 1);
            actions_stub(e, 0x0099_2530, 1);
            if stage == 9 {
                actions_stub(e, 0x0095_3c20, 5);
                e.register_double(0x0098_65b0, |_, a| ret(u32::from(a[0] == 0x8100)));
            }
            if stage == 10 {
                let existing = e.mem.alloc(0x14);
                e.mem.set_u32(existing + 4, 0x8100);
                e.mem.set_u32(scene.process + 0x27c, existing);
            }
        }
        11 => actions_stub(e, 0x0044_0da0, 1),
        12 => actions_stub(e, 0x008b_8e90, 1),
        13 | 14 => {
            float_settings(e, &[(0x011c_d45c, 25.0)]);
            if stage == 14 {
                actions_stub(e, 0x0088_1510, 0x4242);
            }
        }
        15 => e.mem.set_u8(scene.state + 0x1f, 1),
        16 => actions_stub(e, 0x0043_7bd0, 1),
        19 => actions_stub(e, 0x00aa_d060, 1),
        20 => actions_stub(e, 0x00aa_d000, 0),
        21 => actions_stub(e, 0x00aa_d0c0, 0),
        _ => unreachable!(),
    }
    args![
        scene.process,
        other,
        actor,
        0u32,
        0u32,
        0u32,
        3.0f32,
        1.0f32
    ]
    .to_vec()
}

fn prepare_test_fn_008ff350_stops_early(e: &mut Engine, stage: u32) -> Vec<u32> {
    let scene = pair_scene(e);
    if stage == 0 {
        return args![
            scene.process,
            0u32,
            scene.actor,
            0u32,
            0u32,
            0u32,
            3.0f32,
            1.0f32
        ]
        .to_vec();
    }

    e.call(
        0x008f_f350,
        &args![
            scene.process,
            0u32,
            scene.actor,
            0u32,
            0u32,
            0u32,
            3.0f32,
            1.0f32
        ],
    );

    let scene = pair_scene(e);
    args![
        scene.process,
        scene.actor,
        scene.actor,
        0u32,
        0u32,
        0u32,
        3.0f32,
        1.0f32
    ]
    .to_vec()
}

fn prepare_test_high_process_process_use_item_at_far_actor_does_nothing(
    e: &mut Engine,
) -> Vec<u32> {
    let scene = use_scene(e);
    scene.distance.set(500.0);
    args![scene.process, scene.actor].to_vec()
}

fn prepare_test_high_process_process_use_item_at_failed_package_ends_the_procedure(
    e: &mut Engine,
) -> Vec<u32> {
    let scene = use_scene(e);
    scene.package_ok.set(0);
    args![scene.process, scene.actor].to_vec()
}

fn prepare_test_high_process_process_use_item_at_uses_the_item(e: &mut Engine) -> Vec<u32> {
    let scene = use_scene(e);

    actions_stub(e, 0x0067_1d10, 0);
    e.map(0x0101_6978, 8);
    e.mem.set_f64(0x0101_6978, 0.001);
    e.map(0x0102_0998, 8);
    e.mem.set_f64(0x0102_0998, 5.0);
    args![scene.process, scene.actor].to_vec()
}

fn prepare_test_high_process_process_use_item_at_reports_a_weapon_target(
    e: &mut Engine,
) -> Vec<u32> {
    let scene = use_scene(e);

    actions_stub(e, 0x0051_9b00, 2);
    actions_stub(e, 0x0068_0080, 12);

    let _ = next_frame(e, 0x1cc);
    args![scene.process, scene.actor].to_vec()
}

fn prepare_test_high_process_evaluate_detection(e: &mut Engine, stage: u32) -> Vec<u32> {
    actions_list_doubles(e);
    let player = e.mem.alloc(0x100);
    global(e, 0x011d_ea3c, player);
    global(e, 0x011f_1221, 1);
    e.map(0x011e_0280, 8);
    e.map(0x011f_1958, 4);
    actions_stub(e, 0x0088_1510, 0);
    actions_stub(e, 0x0041_81e0, 0);
    global(e, 0x0101_2054, (-1.0f32).to_bits());
    stub_float(e, 0x008a_cbe0, 1.0);
    float_settings(
        e,
        &[(0x011c_d7d8, 5.0), (0x011c_d45c, 0.0), (0x011c_df10, 10.0)],
    );
    int_settings(e, &[(0x011c_f414, 3)]);

    actions_stub(e, 0x00aa_b300, 0);
    e.register_double(0x00aa_b310, |_, _| ret_float(0.5));
    let owner_vtable = vtable(e, &[(8, 0x00aa_b300), (0xc, 0x00aa_b310)]);
    let actor_vtable = vtable(
        e,
        &[
            (0x22c, 0x00aa_b300),
            (0x3f8, 0x00aa_b300),
            (0x304, 0x00aa_b300),
        ],
    );
    let actor = object(e, 0x100, actor_vtable);
    e.mem.set_u32(actor + 0xa4, owner_vtable);
    let player_vtable = vtable(
        e,
        &[
            (0x22c, 0x00aa_b300),
            (0x3f8, 0x00aa_b300),
            (0x448, 0x00aa_b300),
            (0x2e8, 0x00aa_b300),
        ],
    );
    e.mem.set_u32(player, player_vtable);

    let state = detection_state_for(e, player, 50);
    e.mem.set_u8(state + 0x1f, 0);
    e.register_double(0x00aa_b320, move |_, _| actions_ret(state));
    actions_stub(e, 0x00aa_b330, 0);
    let process = process(
        e,
        &[
            (0x504, 0x00aa_b320),
            (0x27c, 0x00aa_b300),
            (0x6c, 0x00aa_b330),
        ],
    );

    e.register_double(0x008b_06d0, |e, a| {
        e.mem.set_u32(a[3], 2);
        actions_ret(1)
    });
    actions_stub(e, 0x008a_c6f0, 0);
    actions_stub(e, 0x0095_3c20, 0);
    actions_stub(e, 0x0047_d740, 0);
    actions_stub(e, 0x0095_3c50, 0);
    actions_stub(e, 0x008d_6f30, 0);
    actions_stub(e, 0x0071_7e50, 0x0ddd_0000);
    actions_stub(e, 0x005b_e5c0, 0);
    let heads = [0x274u32, 0x27c, 0x38c, 0x394];
    for offset in heads {
        e.mem.set_u32(process + offset, 0);
    }

    let _ = next_frame(e, 0x130);
    if stage == 0 {
        return args![process, actor].to_vec();
    }

    let _ = e.call(0x008f_5480, &args![process, actor]).bool();

    let _ = list_items(e, process + 0x274);

    actions_stub(e, 0x00aa_b300, 1);
    args![process, actor].to_vec()
}

fn prepare_test_high_process_update_ov2_runs_the_selected_step(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let scene = update_scene(e, &[0, 1]);
    actions_stub(e, 0x008f_36c0, 0);
    e.mem.set_u8(scene.process + 0x32c, 1);
    e.mem.set_f32(scene.process + 0x330, 4.0);
    if stage == 0 {
        return args![scene.process, scene.actor, 0.25f32].to_vec();
    }

    e.call(0x008f_4020, &args![scene.process, scene.actor, 0.25f32]);

    args![scene.process, 0u32, 0.25f32].to_vec()
}

fn prepare_test_high_process_update_ov2_dying_actor(e: &mut Engine) -> Vec<u32> {
    let scene = update_scene(e, &[0, 0xc]);
    let dying_vtable = vtable(
        e,
        &[
            (0x100, 0x00aa_b240),
            (0x2e8, 0x00aa_b240),
            (0x214, 0x00aa_b250),
            (0x28c, 0x00aa_b210),
        ],
    );
    actions_stub(e, 0x00aa_b250, 0);
    e.mem.set_u32(scene.actor, dying_vtable);
    args![scene.process, scene.actor, 0.0f32].to_vec()
}

fn prepare_test_high_process_update_ov2_case_0_package_done(e: &mut Engine) -> Vec<u32> {
    let scene = update_scene(e, &[0, 0]);
    global(e, 0x011c_a248, 0x1234);

    actions_stub(e, 0x007a_f430, 0);
    let location = e.mem.alloc(0x40);
    e.register_double(0x00aa_b280, move |_, _| actions_ret(location));
    args![scene.process, scene.actor, 0.0f32].to_vec()
}

fn prepare_test_high_process_update_ov2_tail_ends_the_procedure(e: &mut Engine) -> Vec<u32> {
    let scene = update_scene(e, &[0, 0x36]);

    actions_stub(e, 0x0056_53d0, 0);
    actions_stub(e, 0x0093_1850, 0);
    actions_stub(e, 0x0096_11e0, 0);
    procedure_table(e, 0, &[0, 0x36]);
    let package_vtable = e.mem.u32(scene.package);
    actions_stub(e, 0x00aa_b270, 0);
    e.mem.set_u32(package_vtable + 0x13c, 0x00aa_b270);
    e.mem.set_u32(scene.process + 0x378, 7);
    args![scene.process, scene.actor, 0.0f32].to_vec()
}

fn prepare_test_high_process_update_ov2_travel_keeps_its_goal_in_the_frame(
    e: &mut Engine,
) -> Vec<u32> {
    let scene = update_scene(e, &[0, 0]);
    global(e, 0x011c_a248, 0x1234);

    actions_stub(e, 0x00aa_b220, 0);
    actions_stub(e, 0x008b_3bb0, 1);
    for addr in [
        0x0067_8670u32,
        0x0067_5a50,
        0x0067_5c20,
        0x0067_5de0,
        0x008b_3690,
    ] {
        actions_stub(e, addr, 0);
    }

    actions_stub(e, 0x0045_cd60, 1);
    let _ = next_frame(e, 0xb4);
    args![scene.process, scene.actor, 0.0f32].to_vec()
}

fn prepare_test_process_activate_early_exits(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (p, actor, _player, _package, _target) = process_activate_world(e);

    returning_float(e, FADER_GET_ALPHA, 0.5);
    if stage == 0 {
        return args![p, actor, 1u32].to_vec();
    }

    e.call(0x008e9640, &args![p, actor, 1u32]);

    returning_float(e, FADER_GET_ALPHA, 0.0);
    give_vtable(e, p.addr(), PROCESS_TABLE, &[(SLOT_GET_SIT_SLEEP_STATE, 7)]);
    if stage == 1 {
        return args![p, actor, 1u32].to_vec();
    }

    e.call(0x008e9640, &args![p, actor, 1u32]);

    give_vtable(e, p.addr(), PROCESS_TABLE, &[(SLOT_GET_SIT_SLEEP_STATE, 4)]);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(SLOT_SET_TARGET_FOR_PACKAGE, 0)],
    );
    e.mem.set_u32(p.addr() + 0x40, 0);
    if stage == 2 {
        return args![p, actor, 1u32].to_vec();
    }

    e.call(0x008e9640, &args![p, actor, 1u32]);

    args![p, actor, 0u32].to_vec()
}

fn prepare_test_process_activate_gives_up_on_flagged_and_refusing_targets(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _player, package, target) = process_activate_world(e);

    returning(e, REFERENCE_FLAG_20, 1);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(SLOT_SET_TARGET_FOR_PACKAGE, 0)],
    );
    if stage == 0 {
        return args![p, actor, 1u32].to_vec();
    }

    e.call(0x008e9640, &args![p, actor, 1u32]);

    returning(e, REFERENCE_FLAG_20, 0);

    give_vtable(e, target, 0x7600_0000, &[(ACTOR_SLOT_0X22C, 1)]);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(SLOT_GET_RUN_ONCE_PACKAGE, package)],
    );
    if stage == 1 {
        return args![p, actor, 0u32].to_vec();
    }

    e.call(0x008e9640, &args![p, actor, 0u32]);

    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(SLOT_GET_RUN_ONCE_PACKAGE, 0x1234)],
    );
    args![p, actor, 0u32].to_vec()
}

fn prepare_test_process_activate_marker_form_sets_the_head_track(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _player, _package, _target) = process_activate_world(e);
    returning(e, REFERENCE_IS_FURNITURE, 1);
    returning(e, PACKAGE_GET_LOCATION_REFERENCE, 0x6600);
    returning(e, REFERENCE_GET_FORM, 0x5552);
    if stage == 0 {
        return args![p, actor, 0u32].to_vec();
    }

    e.call(0x008e9640, &args![p, actor, 0u32]);

    returning(e, REFERENCE_GET_FORM, 0x5551);
    args![p, actor, 0u32].to_vec()
}

fn prepare_test_process_activate_walks_to_a_target_that_is_not_reached(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _player, package, _target) = process_activate_world(e);
    give_vtable(e, package, PACKAGE_TABLE, &[(PACKAGE_SLOT_0X144, 0)]);
    returning(e, PROCESS_MOVEMENT_DONE, 0);
    returning(e, ACTOR_IS_PATHING_COMPLETE, 0);
    returning_float(e, PACKAGE_RADIUS_ACTOR_TO_REF_TARGET, 30.0);
    returning_float(e, POINT_LENGTH_FLOAT, 100.0);
    returning(e, REFERENCE_GET_WORLD_SPACE, 0xaa);
    returning(e, REFERENCE_PATHING_CELL, 0xbb);
    returning(e, PROCESS_IS_CURRENT_WEAPON_GRENADE, 1);
    if stage == 0 {
        return args![p, actor, 0u32].to_vec();
    }

    e.call(0x008e9640, &args![p, actor, 0u32]);

    let _ = calls_to(e, ACTOR_SET_PATHFINDING_GOAL);

    returning_float(e, POINT_LENGTH_FLOAT, 5.0);
    args![p, actor, 0u32].to_vec()
}

fn prepare_test_process_activate_unflagged_plays_the_idle_then_activates(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _player, _package, _target) = process_activate_world(e);
    returning(e, FIND_SPECIAL_IDLE_TO_PLAY, 0);
    if stage == 0 {
        return args![p, actor, 0u32].to_vec();
    }

    e.call(0x008e9640, &args![p, actor, 0u32]);

    let animation = e.mem.alloc(0x40);
    give_vtable(e, actor, ACTOR_TABLE, &[(ACTOR_SLOT_ANIMATION, animation)]);
    returning(e, ANIMATION_SPECIAL_IDLE_DONE_PLAYING, 1);
    args![p, actor, 0u32].to_vec()
}

fn prepare_test_process_activate_flagged_activates_and_advances(e: &mut Engine) -> Vec<u32> {
    let (p, actor, _player, _package, _target) = process_activate_world(e);

    e.set(p, HighProcess::bActivateAnim, 1);
    args![p, actor, 1u32].to_vec()
}

fn prepare_test_process_activate_flagged_uses_the_acquire_object(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _player, _package, _target) = process_activate_world(e);
    let entry = e.mem.alloc(0x40);
    e.mem.set_u32(entry, 0x7700);
    e.mem.set_u32(entry + 4, 0x7001);
    e.mem.set_u32(entry + 0xc, 5);
    e.mem.set_u32(p.addr() + 0x64, entry);
    e.mem.set_i32(p.addr() + 0x58, 1);

    returning(e, FIND_SPECIAL_IDLE_TO_PLAY, 1);
    if stage == 0 {
        return args![p, actor, 1u32].to_vec();
    }

    e.call(0x008e9640, &args![p, actor, 1u32]);

    let animation = e.mem.alloc(0x40);
    give_vtable(e, actor, ACTOR_TABLE, &[(ACTOR_SLOT_ANIMATION, animation)]);
    returning(e, ANIMATION_SPECIAL_IDLE_DONE_PLAYING, 0);
    if stage == 1 {
        return args![p, actor, 1u32].to_vec();
    }

    e.call(0x008e9640, &args![p, actor, 1u32]);

    e.set(p, HighProcess::fIdleTimer, 0.0);
    returning(e, ANIMATION_SPECIAL_IDLE_DONE_PLAYING, 1);
    args![p, actor, 1u32].to_vec()
}

fn prepare_test_process_activate_furniture_target_with_the_actor_seated(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _player, _package, _target) = process_activate_world(e);
    returning(e, REFERENCE_IS_FURNITURE, 1);

    give_vtable(e, actor, ACTOR_TABLE, &[(ACTOR_SLOT_STATE, 4)]);
    let target = e.mem.u32(p.addr() + 0x40);
    e.mem.set_u32(p.addr() + 0x140, target);
    e.mem.set_u8(p.addr() + 0x144, 1);
    if stage == 0 {
        return args![p, actor, 1u32].to_vec();
    }

    e.call(0x008e9640, &args![p, actor, 1u32]);

    args![p, actor, 0u32].to_vec()
}

fn prepare_test_process_activate_movement_done_with_a_path_package(e: &mut Engine) -> Vec<u32> {
    let (p, actor, _player, _package, _target) = process_activate_world(e);
    returning(e, PROCESS_MOVEMENT_DONE, 1);
    returning(e, PACKAGE_FLAG_4, 1);
    returning_float(e, PACKAGE_RADIUS_ACTOR_TO_REF_TARGET, 12.0);
    returning(e, REFERENCE_GET_WORLD_SPACE, 0xaa);
    returning(e, REFERENCE_PATHING_CELL, 0xbb);

    for flag in [0u32, 1u32] {
        e.call(0x008e9640, &args![p, actor, flag]);
        let _ = calls_to(e, ACTOR_SET_PATHFINDING_GOAL);
    }

    returning(e, PACKAGE_FLAG_4, 0);
    e.set(p, HighProcess::bActivateAnim, 1);
    args![p, actor, 1u32].to_vec()
}

fn prepare_test_process_wander_greeting_flag_only_ends_the_move(e: &mut Engine) -> Vec<u32> {
    let (p, actor, _package) = wander_world(e);
    e.mem.set_u8(p.addr() + 0x32c, 1);
    args![p, actor, 0u32, 0.0f32].to_vec()
}

fn prepare_test_process_wander_failed_search_ends_the_procedure(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, package) = wander_world(e);

    returning(e, PACKAGE_TYPE, 0);
    give_vtable(
        e,
        package,
        PACKAGE_TABLE,
        &[(PACKAGE_SLOT_FIND_LOCATION, 0)],
    );
    global_f32(e, NO_LIMIT_FLOAT, -1.0);
    if stage == 0 {
        return args![p, actor, 0u32, 100.0f32].to_vec();
    }

    e.call(0x008ed420, &args![p, actor, 0u32, 100.0f32]);

    returning(e, PACKAGE_TYPE, 4);
    give_vtable(
        e,
        package,
        PACKAGE_TABLE,
        &[(PACKAGE_SLOT_FIND_LOCATION, 1)],
    );
    give_vtable(e, actor, ACTOR_TABLE, &[(ACTOR_SLOT_STATE, 9)]);
    args![p, actor, 0u32, 100.0f32].to_vec()
}

fn prepare_test_process_wander_food_package_with_a_food_item(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _package) = wander_world(e);
    global_f32(e, NO_LIMIT_FLOAT, -1.0);
    returning(e, PACKAGE_TYPE, 3);
    returning(e, ACTOR_GET_BEST_FOOD_ITEM, 0x5000);
    returning(e, WORD_AT_8, 0x5008);
    give_vtable(e, actor, ACTOR_TABLE, &[(ACTOR_SLOT_STATE, 4)]);
    if stage == 0 {
        return args![p, actor, 0u32, 100.0f32].to_vec();
    }

    e.call(0x008ed420, &args![p, actor, 0u32, 100.0f32]);

    give_vtable(e, actor, ACTOR_TABLE, &[(ACTOR_SLOT_STATE, 0)]);
    e.mem.set_u32(p.addr() + 0x34, 0);
    args![p, actor, 0u32, 100.0f32].to_vec()
}

fn prepare_test_process_wander_small_radius_faces_the_marker(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _package) = wander_world(e);
    global_f32(e, NO_LIMIT_FLOAT, -1.0);

    returning(e, PACKAGE_PROCEDURE_TYPE, 1);
    returning(e, PACKAGE_LOCATION_WORD, 0x6100);
    returning(e, PACKAGE_LOCATION_GET_REFERENCE, 0x6200);
    returning(e, REFERENCE_GET_FORM, 0x7777);
    let rotation = e.mem.alloc(16);
    e.mem.set_f32(rotation + 8, 1.5);
    returning(e, REFERENCE_ROTATION_ADDRESS, rotation);
    if stage == 0 {
        return args![p, actor, 0u32, 30.0f32].to_vec();
    }

    e.call(0x008ed420, &args![p, actor, 0u32, 30.0f32]);

    let package = e
        .vcall(p.addr(), SLOT_GET_PACKAGE_THAT_IS_RUNNING, &args![])
        .u32();
    give_vtable(
        e,
        package,
        PACKAGE_TABLE,
        &[(PACKAGE_SLOT_FIND_LOCATION, 0)],
    );
    args![p, actor, 0u32, 30.0f32].to_vec()
}

fn prepare_test_process_wander_timer_and_animation(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (p, actor, _package) = wander_world(e);
    global_f32(e, NO_LIMIT_FLOAT, -1.0);

    e.mem.set_f32(p.addr() + 0x2e0, 0.0);
    returning(e, ACTOR_IS_PATHING_COMPLETE, 1);
    if stage == 0 {
        return args![p, actor, 0u32, 100.0f32].to_vec();
    }

    e.call(0x008ed420, &args![p, actor, 0u32, 100.0f32]);

    e.mem.set_f32(p.addr() + 0x2e0, 5.0);
    returning_float(e, FRAME_TIME, 1.5);
    returning(e, ACTOR_IS_PATHING_COMPLETE, 0);
    args![p, actor, 0u32, 100.0f32].to_vec()
}

fn prepare_test_process_wander_walks_to_the_target(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (p, actor, _package) = wander_world(e);
    global_f32(e, NO_LIMIT_FLOAT, -1.0);
    e.mem.set_f32(p.addr() + 0x2e0, 5.0);
    returning_float(e, FRAME_TIME, 0.0);
    returning(e, ACTOR_IS_PATHING_COMPLETE, 1);
    returning(e, ACTOR_MOVER_IS_PATHING_COMPLETE, 1);
    returning(e, REFERENCE_PATHING_CELL, 0xcc);
    returning(e, REFERENCE_GET_WORLD_SPACE, 0xaa);
    returning(e, ACTOR_SET_PATHFINDING_GOAL, 1);
    returning_float(e, POINT_UNITIZE_GET_LENGTH, 10.0);
    returning_float(e, POINT_LENGTH_FLOAT, 10.0);
    returning_float(e, ACTOR_DISTANCE_TO_POINT, 100.0);
    returning_float(e, ACTOR_GET_FATIGUE_PERCENTAGE, 0.5);
    returning(e, ACTOR_BASE_FORM_BYTE, 3);
    returning_float(e, DELAY_FROM_FATIGUE, 7.0);
    e.mem.set_f32(p.addr() + 0x2d0, 0.0);
    if stage == 0 {
        return args![p, actor, 0u32, 100.0f32].to_vec();
    }

    e.call(0x008ed420, &args![p, actor, 0u32, 100.0f32]);

    let _ = calls_to(e, ACTOR_SET_PATHFINDING_GOAL);

    returning_float(e, ACTOR_DISTANCE_TO_POINT, 5.0);
    e.mem.set_f32(p.addr() + 0x2d0, 3.0);
    args![p, actor, 0u32, 100.0f32].to_vec()
}

fn prepare_test_process_wander_too_far_restarts_the_procedure(e: &mut Engine) -> Vec<u32> {
    let (p, actor, _package) = wander_world(e);
    global_f32(e, NO_LIMIT_FLOAT, -1.0);
    e.mem.set_f32(p.addr() + 0x2e0, 5.0);
    returning_float(e, FRAME_TIME, 0.0);
    returning(e, ACTOR_IS_PATHING_COMPLETE, 1);
    returning(e, ACTOR_MOVER_IS_PATHING_COMPLETE, 1);

    returning_float(e, POINT_UNITIZE_GET_LENGTH, 400.0);
    args![p, actor, 0u32, 100.0f32].to_vec()
}

fn prepare_test_high_process_process_use_weapon_far_actor_does_nothing(e: &mut Engine) -> Vec<u32> {
    let scene = use_scene(e);
    scene.distance.set(500.0);
    args![scene.process, scene.actor].to_vec()
}

fn prepare_test_high_process_process_use_weapon_failed_package_cleans_up(
    e: &mut Engine,
) -> Vec<u32> {
    let scene = use_scene(e);
    scene.package_ok.set(0);
    args![scene.process, scene.actor].to_vec()
}

fn prepare_test_high_process_process_use_weapon_reports_a_non_weapon_target(
    e: &mut Engine,
) -> Vec<u32> {
    let scene = use_scene(e);

    actions_stub(e, 0x0067_1d10, 0);

    let _ = next_frame(e, 0x374);
    args![scene.process, scene.actor].to_vec()
}

fn prepare_test_high_process_process_use_weapon_equips_the_package_weapon(
    e: &mut Engine,
) -> Vec<u32> {
    let scene = use_scene(e);

    actions_stub(e, 0x0068_0050, 0x6300);
    args![scene.process, scene.actor].to_vec()
}

fn prepare_test_high_process_process_use_weapon_draws_the_weapon_first(e: &mut Engine) -> Vec<u32> {
    let scene = use_scene(e);
    scene.drawn.set(0);
    args![scene.process, scene.actor].to_vec()
}

fn prepare_test_high_process_process_use_weapon_fires_a_high_level_weapon(
    e: &mut Engine,
) -> Vec<u32> {
    let scene = use_scene(e);
    scene.drawn.set(1);
    args![scene.process, scene.actor].to_vec()
}

fn prepare_test_high_process_process_use_weapon_picks_an_attack_by_weight(
    e: &mut Engine,
) -> Vec<u32> {
    let scene = use_scene(e);
    scene.drawn.set(1);

    actions_stub(e, 0x0044_6390, 2);

    let _ = next_frame(e, 0x374);
    args![scene.process, scene.actor].to_vec()
}

fn prepare_test_fn_008f2610_without_a_package_does_nothing(e: &mut Engine) -> Vec<u32> {
    let (p, actor, _player, _package) = dialogue_world(e);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(SLOT_GET_PACKAGE_THAT_IS_RUNNING, 0)],
    );
    args![p, actor, 0].to_vec()
}

fn prepare_test_fn_008f2610_runs_without_escorted_actor_and_returns_false(
    e: &mut Engine,
) -> Vec<u32> {
    let (p, actor, _player, _package) = dialogue_world(e);
    returning(e, ACTOR_PACKAGE_ITEM, 0);
    args![p, actor, 0].to_vec()
}

fn prepare_test_fn_008f2610_sets_the_goal_from_a_live_point(e: &mut Engine) -> Vec<u32> {
    e.mem.enable_freed_check(true);
    let (p, actor, _player, _package) = one_hour_world(e);
    returning(e, ACTOR_PACKAGE_ITEM, 0x5000);
    location_into_buffer(e, PACKAGE_LOCATION_COORD, [7.0, 8.0, 9.5]);
    let _ = point_reader(e, ACTOR_SET_PATHFINDING_GOAL, 1);
    args![p, actor, 0].to_vec()
}

fn prepare_test_update_early_exits(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (p, actor, _player, _package, _cell) = update_world(e);

    if stage == 0 {
        return args![p, 0u32].to_vec();
    }

    e.call(0x008e_eec0, &args![p, 0u32]);

    returning(e, UPDATE_CELL_IS_ATTACHED, 0);
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e_eec0, &args![p, actor]);

    returning(e, UPDATE_CELL_IS_ATTACHED, 1);

    e.set(p, HighProcess::eFadeState, 3);
    if stage == 2 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e_eec0, &args![p, actor]);

    e.set(p, HighProcess::eFadeState, 4);
    if stage == 3 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e_eec0, &args![p, actor]);

    e.set(p, HighProcess::eFadeState, 0);
    returning(e, REFERENCE_BYTE_AT_81, 0);
    if stage == 4 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e_eec0, &args![p, actor]);

    give_vtable(e, actor, ACTOR_TABLE, &[(ACTOR_SLOT_NODE, 0x4444)]);
    give_vtable(e, p.addr(), PROCESS_TABLE, &[(SLOT_GET_ANIMATION, 0x5555)]);
    returning(e, ANIMATION_HAS_QUEUED_ITEMS, 1);
    args![p, actor].to_vec()
}

fn prepare_test_update_runs_down_the_timers_and_dispatches_wander_and_travel(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _player, _package, _cell) = update_world(e);
    e.set(p, HighProcess::fGreetingTimer, 5.0);
    e.set(p, HighProcess::fCheckToTalkTimer, 7.0);
    update_set_action(e, 0);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e_eec0, &args![p, actor]);

    update_set_action(e, 1);
    args![p, actor].to_vec()
}

fn prepare_test_update_dispatches_on_the_procedure_action(e: &mut Engine) -> Vec<u32> {
    let (p, actor, _player, _package, _cell) = update_world(e);
    let cases: [(u32, u32, Vec<u32>); 8] = [
        (2, SLOT_PROCESS_ACTIVATE, vec![p.addr(), actor, 1]),
        (3, SLOT_PROCESS_ACQUIRE, vec![p.addr(), actor]),
        (6, SLOT_PROCESS_FOLLOW, vec![p.addr(), actor, 1, 0x101, 0]),
        (0xc, SLOT_PROCESS_DIALOGUE, vec![p.addr(), actor]),
        (0x23, SLOT_PROCESS_REMOVE_WORN, vec![p.addr(), actor, 1, 0]),
        (
            0x2e,
            SLOT_ADD_TO_PROCEDURE_INDEX_RUNNING,
            vec![p.addr(), actor, 1],
        ),
        (0x34, SLOT_PROCESS_CANNIBAL, vec![p.addr(), actor]),
        (
            0x10,
            SLOT_PROCESS_GREET,
            vec![p.addr(), actor, 0, 0, 0, 1, 0],
        ),
    ];
    for (action, _slot, _expected) in cases {
        update_set_action(e, action);

        e.call(0x008e_eec0, &args![p, actor]);
    }

    for (action, _address) in [
        (0x11, PROCESS_PROCESS_CREATE_FOLLOW),
        (0x1f, PROCESS_PROCESS_SURFACE),
        (0x29, PROCESS_PROCESS_TAKE_BACK),
        (0x30, PROCESS_PROCESS_ALERT_BEHAVIOR),
        (0x35, PROCESS_PROCESS_BACK_UP),
        (0x2d, PROCESS_PROCESS_AVOID_AREA),
    ] {
        update_set_action(e, action);

        e.call(0x008e_eec0, &args![p, actor]);
    }

    update_set_action(e, 0x40);
    args![p, actor].to_vec()
}

fn prepare_test_update_non_actor_references_only_check_dialogue(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, _actor, _player, _package, _cell) = update_world(e);
    let thing = object_with_slots(
        e,
        0x7600_0000,
        &(0..0x80u32).map(|i| (i * 4, 0)).collect::<Vec<_>>(),
    );
    update_set_action(e, 0xc);
    if stage == 0 {
        return args![p, thing].to_vec();
    }

    e.call(0x008e_eec0, &args![p, thing]);

    update_set_action(e, 2);
    args![p, thing].to_vec()
}

fn prepare_test_update_dying_actor(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (p, actor, _player, _package, _cell) = update_world(e);
    give_vtable(e, actor, ACTOR_TABLE, &[(ACTOR_SLOT_0X2E8, 1)]);

    float_slot(
        e,
        PROCESS_TABLE,
        SLOT_GET_GREETING_TIMER,
        3.4028234663852886e+38,
    );
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e_eec0, &args![p, actor]);

    float_slot(e, PROCESS_TABLE, SLOT_GET_GREETING_TIMER, 1.0);
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e_eec0, &args![p, actor]);

    float_slot(e, PROCESS_TABLE, SLOT_GET_GREETING_TIMER, 0.0);
    args![p, actor].to_vec()
}

fn prepare_test_update_script_package_is_finished_when_the_end_time_passes(
    e: &mut Engine,
) -> Vec<u32> {
    let (p, actor, _player, _package, _cell) = update_world(e);
    update_set_action(e, 0x36);

    e.set(p, HighProcess::fScriptPackageEndTime, 50.0);
    returning(e, PACKAGE_ONCE_PER_DAY, 1);
    returning(e, CALENDAR_GET_DAY, 9);
    args![p, actor].to_vec()
}

fn prepare_test_update_script_package_ends_for_procedure_kinds_that_are_over_at_once(
    e: &mut Engine,
) -> Vec<u32> {
    let (p, actor, _player, _package, _cell) = update_world(e);
    update_set_action(e, 0x36);
    returning(e, PACKAGE_PROCEDURE_TYPE, 4);
    e.mem.set_u32(0x011a_3ff0 + 4 * 4, e.mem.u32(0x011a_3ff0));
    args![p, actor].to_vec()
}

fn prepare_test_update_script_package_of_procedure_type_0_searches_its_location(
    e: &mut Engine,
) -> Vec<u32> {
    let (p, actor, _player, _package, _cell) = update_world(e);
    update_set_action(e, 0x36);

    args![p, actor].to_vec()
}

fn prepare_test_update_draws_the_weapon_for_an_alerted_actor(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _player, _package, _cell) = update_world(e);
    update_set_action(e, 0x40);

    give_vtable(e, p.addr(), PROCESS_TABLE, &[(SLOT_GET_ALERT, 1)]);
    let item = e.mem.alloc(0x40);
    give_vtable(e, actor, ACTOR_TABLE, &[(ACTOR_SLOT_0X3BC, item)]);
    returning(e, NI_POINTER_GET, 0);
    returning(e, WORD_AT_8, 0x9001);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e_eec0, &args![p, actor]);

    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[
            (SLOT_GET_ALERT, 0),
            (SLOT_GET_WEAPON_DRAWN, 1),
            (SLOT_GET_WANT_WEAPON_DRAWN, 1),
        ],
    );
    args![p, actor].to_vec()
}

fn prepare_test_update_aware_timer_runs_down_and_ends_a_run_once_follow(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _player, _package, _cell) = update_world(e);
    update_set_action(e, 0x40);
    e.set(p, HighProcess::fAwarePlayerTimer, 2.0);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e_eec0, &args![p, actor]);

    let run_once = e.mem.alloc(0x40);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(SLOT_GET_RUN_ONCE_PACKAGE, run_once)],
    );
    returning(e, PACKAGE_TYPE, 1);
    e.set(p, HighProcess::fAwarePlayerTimer, 0.0);
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e_eec0, &args![p, actor]);

    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(SLOT_GET_RUN_ONCE_PACKAGE, 0)],
    );
    e.set(p, HighProcess::fAwarePlayerTimer, -1.0);
    if stage == 2 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e_eec0, &args![p, actor]);

    let _ = calls_to(e, FRAME_TIME).len();

    e.set(p, HighProcess::fAwarePlayerTimer, f32::NAN);
    args![p, actor].to_vec()
}

fn prepare_test_update_target_package_with_a_follow_package(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _player, _package, _cell) = update_world(e);
    update_set_action(e, 0xd);
    let target = object_with_slots(
        e,
        0x7600_0000,
        &(0..0x80u32).map(|i| (i * 4, 0)).collect::<Vec<_>>(),
    );
    e.mem.set_u32(p.addr() + 0x40, target);

    returning(e, PACKAGE_TYPE, 1);
    let limit = e.mem.alloc(8);
    e.mem.set_i32(limit, 3);
    returning(e, SETTING_INTEGER_POINTER, limit);
    returning(e, PLAYER_ACTOR_COUNT, 2);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e_eec0, &args![p, actor]);

    returning(e, PLAYER_ACTOR_COUNT, 3);
    if stage == 1 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e_eec0, &args![p, actor]);

    e.mem.set_u32(p.addr() + 0x40, 0);
    args![p, actor].to_vec()
}

fn prepare_test_update_script_package_sandbox_and_patrol(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (p, actor, _player, _package, _cell) = update_world(e);
    update_set_action(e, 0x36);

    returning(e, PACKAGE_PROCEDURE_TYPE, 0x25);
    e.mem
        .set_u32(0x011a_3ff0 + 0x25 * 4, e.mem.u32(0x011a_3ff0));
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(SLOT_GET_INSTANCE_DATA_THAT_IS_RUNNING, 0x6a6a)],
    );
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e_eec0, &args![p, actor]);

    returning(e, PACKAGE_PROCEDURE_TYPE, 0x26);
    e.mem
        .set_u32(0x011a_3ff0 + 0x26 * 4, e.mem.u32(0x011a_3ff0));
    returning(e, PACKAGE_PATROL_DATA, 0);
    args![p, actor].to_vec()
}

fn prepare_test_update_greets_the_player_who_is_detected_close_by(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _player, _package, _cell) = update_world(e);
    update_set_action(e, 0x40);
    returning(e, ACTOR_DETECTION_LEVEL, 3);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(SLOT_CAN_SET_ACTION_HEAD_TRACK_TARGET, 1)],
    );
    float_slot(e, PROCESS_TABLE, SLOT_GET_GREETING_TIMER, 0.0);
    returning_float(e, DISTANCE_FROM_REFERENCE, 4.0);
    returning(e, GET_TOPIC, 0x3030);
    if stage == 0 {
        return args![p, actor].to_vec();
    }

    e.call(0x008e_eec0, &args![p, actor]);

    returning_float(e, DISTANCE_FROM_REFERENCE, 400.0);
    e.set(p, HighProcess::fIdleChatterTimer, 3.0);
    args![p, actor].to_vec()
}

fn prepare_test_process_travel_does_nothing_without_a_package(e: &mut Engine) -> Vec<u32> {
    let (p, actor, _package) = travel_world(e);
    give_vtable(
        e,
        p.addr(),
        PROCESS_TABLE,
        &[(SLOT_GET_PACKAGE_THAT_IS_RUNNING, 0)],
    );
    args![p, actor, 0u32, 1u32, -1i32, 0u32].to_vec()
}

fn prepare_test_process_travel_waits_for_a_special_idle(e: &mut Engine) -> Vec<u32> {
    let (p, actor, _package) = travel_world(e);

    e.mem.set_u8(p.addr() + 0x30, 0x40);
    give_vtable(e, actor, ACTOR_TABLE, &[(ACTOR_SLOT_ANIMATION, 0x6600)]);
    returning(e, ANIMATION_SPECIAL_IDLE_PLAYING, 1);
    args![p, actor, 0u32, 1u32, -1i32, 0u32].to_vec()
}

fn prepare_test_process_travel_follow_package_without_data_adds_the_procedure(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _package) = travel_world(e);
    returning(e, PACKAGE_TYPE, 1);
    let follow_data = e.mem.alloc(16);
    returning(e, PACKAGE_FOLLOW_DATA, follow_data);
    if stage == 0 {
        return args![p, actor, 0u32, 0u32, -1i32, 0u32].to_vec();
    }

    e.call(0x008e5e90, &args![p, actor, 0u32, 0u32, -1i32, 0u32]);

    e.mem.set_u32(follow_data + 4, 9);
    args![p, actor, 0u32, 0u32, -1i32, 0u32].to_vec()
}

fn prepare_test_process_travel_types_f_and_1c_end_unless_their_location_is_the_actor(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (p, actor, _package) = travel_world(e);
    returning(e, PACKAGE_TYPE, 0xf);
    if stage == 0 {
        return args![p, actor, 0u32, 1u32, -1i32, 0u32].to_vec();
    }

    e.call(0x008e5e90, &args![p, actor, 0u32, 1u32, -1i32, 0u32]);

    returning(e, PACKAGE_LOCATION_WORD, 0x7000);
    returning(e, PACKAGE_GET_LOCATION_REFERENCE, actor);
    returning(e, PACKAGE_LOCATION_TYPE, 3);
    if stage == 1 {
        return args![p, actor, 0u32, 1u32, -1i32, 0u32].to_vec();
    }

    e.call(0x008e5e90, &args![p, actor, 0u32, 1u32, -1i32, 0u32]);

    returning(e, PACKAGE_LOCATION_TYPE, 2);
    args![p, actor, 0u32, 1u32, -1i32, 0u32].to_vec()
}

fn prepare_test_process_travel_arrival_ends_the_move(e: &mut Engine) -> Vec<u32> {
    let (p, actor, package) = travel_world(e);

    give_vtable(
        e,
        package,
        PACKAGE_TABLE,
        &[(PACKAGE_SLOT_FIND_LOCATION, 1)],
    );
    returning(e, ACTOR_IS_PATHING_COMPLETE, 1);
    e.mem.set_f32(p.addr() + 0x198, 3.0);
    e.mem.set_i16(p.addr() + 0x2c0, 0);
    args![p, actor, 0u32, 1u32, -1i32, 0u32].to_vec()
}

fn prepare_test_process_travel_without_a_location_builds_a_request_to_the_package(
    e: &mut Engine,
) -> Vec<u32> {
    let (p, actor, package) = travel_world(e);
    give_vtable(
        e,
        package,
        PACKAGE_TABLE,
        &[(PACKAGE_SLOT_FIND_LOCATION, 0)],
    );
    returning(e, ACTOR_IS_PATHING_COMPLETE, 1);
    returning(e, ACTOR_SET_PATHFINDING_GOAL_REQUEST, 1);
    returning(e, PACKAGE_LOCATION_WORLD, 0xaa);
    returning(e, PACKAGE_LOCATION_CELL, 0xbb);
    returning(e, PACKAGE_LOCATION_COORD, 0xcc);
    returning_float(e, PACKAGE_RADIUS_ACTOR_TO_LOCATION, 35.0);
    e.register_double(PATHING_REQUEST_CONSTRUCTOR, |_, a| ret(a[0]));
    args![p, actor, 0u32, 0u32, -1i32, 0u32].to_vec()
}

fn prepare_test_process_travel_sets_the_movement_animation(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (p, actor, package) = travel_world(e);
    give_vtable(
        e,
        package,
        PACKAGE_TABLE,
        &[(PACKAGE_SLOT_FIND_LOCATION, 0)],
    );
    returning_float(e, PACKAGE_RADIUS_ACTOR_TO_LOCATION, 30.0);
    returning_float(e, ACTOR_DISTANCE_TO_POINT, 300.0);
    if stage == 0 {
        return args![p, actor, 0u32, 0u32, -1i32, 0u32].to_vec();
    }

    e.call(0x008e5e90, &args![p, actor, 0u32, 0u32, -1i32, 0u32]);

    returning(e, PACKAGE_FLAG_2000, 1);
    args![p, actor, 0u32, 0u32, -1i32, 0u32].to_vec()
}

#[test]
fn actor_clear_combat_head_track_target() {
    Diff::new(entry!(
        0x0090_1200,
        active_process::clear_combat_head_track_target(Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_test_high_process_clear_combat_head_track_target(e))
    .run()
    .assert_same();
}

#[test]
fn actor_set_head_track_target() {
    Diff::new(entry!(
        0x0090_0ff0,
        active_process::set_head_track_target(Ptr, u32, u32)
    ))
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_set_head_track_target(e, 0),
        1 => prepare_test_high_process_set_head_track_target(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_process_escort() {
    Diff::new(entry!(
        0x008d_fa10,
        active_process::process_escort(Ptr<HighProcess>, Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35,
    ])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_process_escort_without_item_or_target(e, 0),
        1 => prepare_test_high_process_process_escort_without_item_or_target(e, 1),
        2 => {
            prepare_test_high_process_process_escort_builds_a_request_to_the_package_location(e, 0)
        }
        3 => {
            prepare_test_high_process_process_escort_builds_a_request_to_the_package_location(e, 1)
        }
        4 => {
            prepare_test_high_process_process_escort_builds_a_request_to_the_package_location(e, 2)
        }
        5 => prepare_test_high_process_process_escort_ends_when_the_escorted_actor_has_no_package(
            e, 0,
        ),
        6 => prepare_test_high_process_process_escort_ends_when_the_escorted_actor_has_no_package(
            e, 1,
        ),
        7 => prepare_test_high_process_process_escort_ends_when_the_escorted_actor_has_no_package(
            e, 2,
        ),
        8 => prepare_test_high_process_process_escort_ends_when_the_escorted_actor_has_no_package(
            e, 3,
        ),
        9 => prepare_test_high_process_process_escort_package_target_of_a_vanished_reference(e, 0),
        10 => prepare_test_high_process_process_escort_package_target_of_a_vanished_reference(e, 1),
        11 => prepare_test_high_process_process_escort_package_target_of_a_vanished_reference(e, 2),
        12 => prepare_test_high_process_process_escort_package_target_of_a_vanished_reference(e, 3),
        13 => prepare_test_high_process_process_escort_keeps_pace_with_the_escorted_actor(e, 0),
        14 => prepare_test_high_process_process_escort_keeps_pace_with_the_escorted_actor(e, 1),
        15 => prepare_test_high_process_process_escort_keeps_pace_with_the_escorted_actor(e, 2),
        16 => prepare_test_high_process_process_escort_keeps_pace_with_the_escorted_actor(e, 3),
        17 => prepare_test_high_process_process_escort_waits_while_the_escorted_actor_is_far(e, 0),
        18 => prepare_test_high_process_process_escort_waits_while_the_escorted_actor_is_far(e, 1),
        19 => prepare_test_high_process_process_escort_waits_while_the_escorted_actor_is_far(e, 2),
        20 => prepare_test_high_process_process_escort_waits_while_the_escorted_actor_is_far(e, 3),
        21 => {
            prepare_test_high_process_process_escort_ends_the_escorted_actors_created_package(e, 0)
        }
        22 => {
            prepare_test_high_process_process_escort_ends_the_escorted_actors_created_package(e, 1)
        }
        23 => {
            prepare_test_high_process_process_escort_ends_the_escorted_actors_created_package(e, 2)
        }
        24 => prepare_test_high_process_process_escort_hands_an_item_to_a_container(e, 0),
        25 => prepare_test_high_process_process_escort_hands_an_item_to_a_container(e, 1),
        26 => prepare_test_high_process_process_escort_hands_an_item_to_the_actor(e, 0),
        27 => prepare_test_high_process_process_escort_hands_an_item_to_the_actor(e, 1),
        28 => prepare_test_high_process_process_escort_hands_an_item_to_the_actor(e, 2),
        29 => prepare_test_high_process_process_escort_hands_an_item_to_the_actor(e, 3),
        30 => prepare_test_high_process_process_escort_takes_the_next_objects_to_acquire(e, 0),
        31 => prepare_test_high_process_process_escort_takes_the_next_objects_to_acquire(e, 1),
        32 => prepare_test_high_process_process_escort_takes_the_next_objects_to_acquire(e, 2),
        33 => prepare_test_high_process_process_escort_takes_the_next_objects_to_acquire(e, 3),
        34 => prepare_test_high_process_process_escort_waits_for_the_special_idle_to_finish(e, 0),
        35 => prepare_test_high_process_process_escort_waits_for_the_special_idle_to_finish(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_can_set_action_head_track_target() {
    Diff::new(entry!(0x0090_1460, active_process::can_set_action_head_track_target(Ptr) -> bool))
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_test_high_process_can_set_action_head_track_target(e, 0),
            1 => prepare_test_high_process_can_set_action_head_track_target(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn actor_process_follow() {
    Diff::new(entry!(
        0x008e_0f80,
        active_process::process_follow(Ptr<HighProcess>, Ptr, u8, i32, u8)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_process_follow_early_exits(e, 0),
        1 => prepare_test_high_process_process_follow_early_exits(e, 1),
        2 => prepare_test_high_process_process_follow_without_a_target_ends_the_package(e, 0),
        3 => prepare_test_high_process_process_follow_without_a_target_ends_the_package(e, 1),
        4 => prepare_test_high_process_process_follow_dead_target(e, 0),
        5 => prepare_test_high_process_process_follow_dead_target(e, 1),
        6 => prepare_test_high_process_process_follow_dead_target(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_aim_at_target() {
    Diff::new(entry!(0x008f_74c0, active_process::aim_at_target(Ptr, Ptr, Ptr, u8) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_test_high_process_aim_at_target(e, 0),
            1 => prepare_test_high_process_aim_at_target(e, 1),
            2 => prepare_test_high_process_aim_at_target(e, 2),
            3 => prepare_aiming_keeps_its_points_at_the_exe_frame_offsets(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn actor_get_last_position_detected() {
    Diff::new(
        entry!(0x008f_6820, active_process::get_last_position_detected(Ptr, Ptr, u32, u32) -> Ptr),
    )
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_get_last_position_detected(e, 0),
        1 => prepare_test_high_process_get_last_position_detected(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_clear_acquire_list() {
    Diff::new(entry!(
        0x008d_a600,
        active_process::clear_acquire_list(Ptr<HighProcess>)
    ))
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_clear_acquire_list(e, 0),
        1 => prepare_test_high_process_clear_acquire_list(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_get_who_detects_me() {
    Diff::new(entry!(0x008f_6180, active_process::get_who_detects_me(Ptr, u32) -> u32))
        .family_with_doubles(&engine_typed::forms::FORMS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_test_high_process_get_who_detects_me(e))
        .run()
        .assert_same();
}

#[test]
fn actor_clear_avoid_areas() {
    Diff::new(entry!(
        0x0090_4160,
        active_process::clear_avoid_areas(Ptr<HighProcess>)
    ))
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_clear_avoid_areas(e, 0),
        1 => prepare_test_high_process_clear_avoid_areas(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_create_avoid_array() {
    Diff::new(entry!(
        0x0090_4450,
        active_process::create_avoid_array(Ptr<HighProcess>, Ptr) -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_create_avoid_array(e, 0),
        1 => prepare_test_high_process_create_avoid_array(e, 1),
        2 => prepare_test_high_process_create_avoid_array(e, 2),
        3 => prepare_test_high_process_create_avoid_array(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_try_push_path_message() {
    Diff::new(entry!(0x0090_56f0, active_process::try_push_path_message(Ptr, Ptr) -> bool))
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_test_bst_common_ll_message_queue_actor_pathing_message_do_try_push(e, 0),
            1 => prepare_test_bst_common_ll_message_queue_actor_pathing_message_do_try_push(e, 1),
            2 => prepare_test_bst_common_ll_message_queue_actor_pathing_message_do_try_push(e, 2),
            3 => prepare_test_bst_common_ll_message_queue_actor_pathing_message_do_try_push(e, 3),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn actor_notify_guard_about_activation() {
    Diff::new(entry!(
        0x0090_4000,
        active_process::notify_guard_about_activation(Ptr<HighProcess>, Ptr, Ptr, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_guard_notification_0(e),
        1 => prepare_guard_notification_1(e),
        2 => prepare_guard_notification_2(e),
        3 => prepare_guard_notification_3(e),
        4 => prepare_guard_notification_4(e),
        5 => prepare_guard_notification_5(e),
        6 => prepare_guard_notification_6(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_process_eat() {
    Diff::new(entry!(
        0x008e_3140,
        active_process::process_eat(Ptr<HighProcess>, Ptr, u32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_process_eat_stops_in_state_9(e),
        1 => prepare_test_high_process_process_eat_eats_the_food_on_the_ground(e),
        2 => prepare_test_high_process_process_eat_without_food_or_furniture(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_process_back_up() {
    Diff::new(entry!(
        0x008e_7c70,
        active_process::process_back_up(Ptr<HighProcess>, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_process_back_up_needs_a_back_up_package(e, 0),
        1 => prepare_test_process_back_up_needs_a_back_up_package(e, 1),
        2 => prepare_test_process_back_up_arrival_ends_the_move(e),
        3 => prepare_test_process_back_up_builds_a_request_to_the_position(e),
        4 => prepare_test_process_back_up_sets_the_movement_animation_for_other_actors(e, 0),
        5 => prepare_test_process_back_up_sets_the_movement_animation_for_other_actors(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_set_actors_detection_event() {
    Diff::new(entry!(
        0x0090_3e40,
        active_process::set_actors_detection_event(
            Ptr<HighProcess>,
            u32,
            f32,
            f32,
            f32,
            u32,
            u32,
            Ptr,
        )
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_set_actors_detection_event(e, 0),
        1 => prepare_test_high_process_set_actors_detection_event(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_insert_into_detection_list() {
    Diff::new(entry!(0x008f_62b0, active_process::insert_into_detection_list(Ptr, Ptr, u32, u8, i32, i32, u8, u8) -> Ptr<DetectionState>))
        .family_with_doubles(&engine_typed::forms::FORMS)

       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_test_high_process_insert_into_detection_list(e, 0),
1=>prepare_test_high_process_insert_into_detection_list(e, 1),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn actor_compute_allow_sandbox_conversation() {
    Diff::new(entry!(
        0x0090_4c80,
        active_process::compute_allow_sandbox_conversation(Ptr<HighProcess>, Ptr, Ptr) -> bool
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_compute_allow_sandbox_conversation(e, 0),
        1 => prepare_test_high_process_compute_allow_sandbox_conversation(e, 1),
        2 => prepare_test_high_process_compute_allow_sandbox_conversation(e, 2),
        3 => prepare_test_high_process_compute_allow_sandbox_conversation(e, 3),
        4 => prepare_sandbox_conversation_0(e),
        5 => prepare_sandbox_conversation_1(e),
        6 => prepare_sandbox_conversation_2(e),
        7 => prepare_sandbox_conversation_3(e),
        8 => prepare_sandbox_conversation_4(e),
        9 => prepare_sandbox_conversation_5(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_process_surface_one_hour() {
    Diff::new(entry!(
        0x008e_eac0,
        active_process::process_surface_one_hour(Ptr<HighProcess>, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_process_surface_one_hour(e, 0),
        1 => prepare_test_process_surface_one_hour(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_offset_point_randomly() {
    Diff::new(entry!(0x008e_3dc0, active_process::offset_point_randomly(Ptr, u32, u32, u32, f32, f32, u8) -> Ptr))

       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_test_fn_008e3dc0_adds_a_random_offset(e, 0),
1=>prepare_test_fn_008e3dc0_adds_a_random_offset(e, 1),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn actor_can_attack() {
    Diff::new(entry!(
        0x008d_a2a0,
        active_process::can_attack(Ptr<HighProcess>) -> bool
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_can_attack_refuses_for_two_anim_groups(e),
        1 => prepare_test_high_process_can_attack_checks_the_animation_and_the_players_pipboy(e, 0),
        2 => prepare_test_high_process_can_attack_checks_the_animation_and_the_players_pipboy(e, 1),
        3 => prepare_test_high_process_can_attack_checks_the_animation_and_the_players_pipboy(e, 2),
        4 => prepare_test_high_process_can_attack_checks_the_animation_and_the_players_pipboy(e, 3),
        5 => {
            prepare_test_high_process_can_attack_asks_the_animations_idle_form_for_other_processes(
                e, 0,
            )
        }
        6 => {
            prepare_test_high_process_can_attack_asks_the_animations_idle_form_for_other_processes(
                e, 1,
            )
        }
        7 => {
            prepare_test_high_process_can_attack_asks_the_animations_idle_form_for_other_processes(
                e, 2,
            )
        }
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_can_force_greet() {
    Diff::new(entry!(
        0x008d_a420,
        active_process::can_force_greet(Ptr<HighProcess>, Ptr) -> bool
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_can_force_greet_early_refusals(e, 0),
        1 => prepare_test_high_process_can_force_greet_early_refusals(e, 1),
        2 => prepare_test_high_process_can_force_greet_early_refusals(e, 2),
        3 => prepare_test_high_process_can_force_greet_looks_at_the_players_package_and_state(e, 0),
        4 => prepare_test_high_process_can_force_greet_looks_at_the_players_package_and_state(e, 1),
        5 => prepare_test_high_process_can_force_greet_compares_the_players_level(e, 0),
        6 => prepare_test_high_process_can_force_greet_compares_the_players_level(e, 1),
        7 => prepare_test_high_process_can_force_greet_compares_the_players_level(e, 2),
        8 => prepare_test_high_process_can_force_greet_compares_the_players_level(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_react_to_combat_situation() {
    Diff::new(
        entry!(0x008f_fe50, active_process::react_to_combat_situation(Ptr, u32, u32) -> bool),
    )
    .family_with_doubles(&engine_typed::forms::FORMS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_react_to_combat_situation_queues_a_spectator(e),
        1 => prepare_test_high_process_react_to_combat_situation_declines(e, 0),
        2 => prepare_test_high_process_react_to_combat_situation_declines(e, 1),
        3 => prepare_test_high_process_react_to_combat_situation_declines(e, 2),
        4 => prepare_test_high_process_react_to_combat_situation_declines(e, 3),
        5 => prepare_test_high_process_react_to_combat_situation_declines(e, 4),
        6 => prepare_the_combat_reaction_verdict_sits_at_frame_offset_0x20(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_compute_can_initiate_dialogue_with_npc() {
    Diff::new(entry!(0x0090_1800, active_process::compute_can_initiate_dialogue_with_npc(Ptr, u32, u32) -> bool))

       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2,3,4,5,6,7,8])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_test_high_process_compute_can_initiate_dialogue_with_npc(e, 0),
1=>prepare_test_high_process_compute_can_initiate_dialogue_with_npc(e, 1),
2=>prepare_test_high_process_compute_can_initiate_dialogue_with_npc(e, 2),
3=>prepare_test_high_process_compute_can_initiate_dialogue_with_npc(e, 3),
4=>prepare_test_high_process_compute_can_initiate_dialogue_with_npc(e, 4),
5=>prepare_test_high_process_compute_can_initiate_dialogue_with_npc(e, 5),
6=>prepare_test_high_process_compute_can_initiate_dialogue_with_npc(e, 6),
7=>prepare_test_high_process_compute_can_initiate_dialogue_with_npc(e, 7),
8=>prepare_test_high_process_compute_can_initiate_dialogue_with_npc(e, 8),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn actor_check_for_closed_door() {
    Diff::new(entry!(
        0x008e_51b0,
        active_process::check_for_closed_door(Ptr<HighProcess>, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_fn_008e51b0_counts_down_the_door_timer(e),
        1 => prepare_test_fn_008e51b0_without_a_shape_source_gives_no_door(e),
        2 => prepare_test_fn_008e51b0_stops_when_the_phantom_is_not_in_the_world(e),
        3 => prepare_test_fn_008e51b0_door_search_keeps_its_locals_in_the_frame(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_init_load_game() {
    Diff::new(entry!(
        0x008f_bfd0,
        active_process::init_load_game(Ptr, u32, u32, u32)
    ))
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_test_high_process_init_load_game(e))
    .run()
    .assert_same();
}

#[test]
fn actor_fire_at_object() {
    Diff::new(entry!(
        0x0090_37e0,
        active_process::fire_at_object(Ptr<HighProcess>, Ptr, Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_test_high_process_fire_at_object_cannot_attack(e))
    .run()
    .assert_same();
}

#[test]
fn actor_update_radiation() {
    Diff::new(entry!(
        0x0090_3620,
        active_process::update_radiation(Ptr<HighProcess>, Ptr, f32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_update_radiation(e, 0),
        1 => prepare_test_high_process_update_radiation(e, 1),
        2 => prepare_test_high_process_update_radiation_player(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_evaluate_order_acquire_list() {
    Diff::new(entry!(0x008e_2b00, active_process::evaluate_order_acquire_list(Ptr<HighProcess>, Ptr)))

       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2,3,4,5,6,7,8,9])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_test_high_process_evaluate_order_acquire_list_keeps_special_forms_and_measures_the_rest(e),
1=>prepare_test_high_process_evaluate_order_acquire_list_package_flags(e),
2=>prepare_test_high_process_evaluate_order_acquire_list_drops_what_is_locked(e),
3=>prepare_test_high_process_evaluate_order_acquire_list_prices_what_an_owner_buys(e, 0),
4=>prepare_test_high_process_evaluate_order_acquire_list_prices_what_an_owner_buys(e, 1),
5=>prepare_test_high_process_evaluate_order_acquire_list_prices_what_an_owner_buys(e, 2),
6=>prepare_test_high_process_evaluate_order_acquire_list_prices_what_an_owner_buys(e, 3),
7=>prepare_test_high_process_evaluate_order_acquire_list_forced_and_creature_actors(e, 0),
8=>prepare_test_high_process_evaluate_order_acquire_list_forced_and_creature_actors(e, 1),
9=>prepare_test_high_process_evaluate_order_acquire_list_forced_and_creature_actors(e, 2),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn actor_process_avoid_area() {
    Diff::new(entry!(
        0x0090_4540,
        active_process::process_avoid_area(Ptr<HighProcess>, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_process_avoid_area_wait(e, 0),
        1 => prepare_test_high_process_process_avoid_area_wait(e, 1),
        2 => prepare_test_high_process_process_avoid_area_wait(e, 2),
        3 => prepare_test_high_process_process_avoid_area_wait(e, 3),
        4 => prepare_test_high_process_process_avoid_area_wait(e, 4),
        5 => prepare_test_high_process_process_avoid_area_request(e, 0),
        6 => prepare_test_high_process_process_avoid_area_request(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_save_process_game() {
    Diff::new(entry!(
        0x008f_c4f0,
        active_process::save_process_game(Ptr, u32)
    ))
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_test_high_process_save_game_ov2_and_load_game_ov2_round_trip(e, 0))
    .run()
    .assert_same();
}

#[test]
fn actor_initialize_loaded_process() {
    Diff::new(entry!(
        0x008f_dbd0,
        active_process::initialize_loaded_process(Ptr, u32)
    ))
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_init_load_game_ov2_resolves_everything(e),
        1 => prepare_test_high_process_init_load_game_ov2_old_save_and_player_actor(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_get_save_size() {
    Diff::new(entry!(0x008f_a630, active_process::get_save_size(Ptr, u32, u32) -> u16))
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_test_high_process_get_save_size(e, 0),
            1 => prepare_test_high_process_get_save_size(e, 1),
            2 => prepare_test_high_process_get_save_size(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn actor_create_weapon_acquire_list() {
    Diff::new(entry!(
        0x008e_ebf0,
        active_process::create_weapon_acquire_list(Ptr<HighProcess>, Ptr, u32) -> Ptr
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_create_weapon_acquire_list(e, 0),
        1 => prepare_test_create_weapon_acquire_list(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_wander_one_hour() {
    Diff::new(entry!(
        0x008f_36c0,
        active_process::wander_one_hour(Ptr<HighProcess>, Ptr, u32) -> bool
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_fn_008f36c0_sets_a_wander_goal(e, 0),
        1 => prepare_test_fn_008f36c0_sets_a_wander_goal(e, 1),
        2 => prepare_test_fn_008f36c0_sets_a_wander_goal(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_process_flee() {
    Diff::new(entry!(
        0x008d_ddf0,
        active_process::process_flee(Ptr<HighProcess>, Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_process_flee_stops_without_a_flee_package(e),
        1 => prepare_test_high_process_process_flee_only_advances_the_time_for_slot_0x358(e),
        2 => prepare_test_high_process_process_flee_idles_at_the_spot(e, 0),
        3 => prepare_test_high_process_process_flee_idles_at_the_spot(e, 1),
        4 => prepare_test_high_process_process_flee_idles_at_the_spot(e, 2),
        5 => prepare_test_high_process_process_flee_arrival_goes_to_the_actor(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_check_if_there_someone_talk_with() {
    Diff::new(entry!(
        0x0090_4800,
        active_process::check_if_there_someone_talk_with(Ptr<HighProcess>, Ptr) -> bool
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_check_if_there_someone_talk_with_detected(e),
        1 => prepare_test_high_process_check_if_there_someone_talk_with_variants(e, 0),
        2 => prepare_test_high_process_check_if_there_someone_talk_with_variants(e, 1),
        3 => prepare_test_high_process_check_if_there_someone_talk_with_variants(e, 2),
        4 => prepare_test_high_process_check_if_there_someone_talk_with_variants(e, 3),
        5 => prepare_test_high_process_check_if_there_someone_talk_with_variants(e, 4),
        6 => prepare_test_high_process_check_if_there_someone_talk_with_timers(e, 0),
        7 => prepare_test_high_process_check_if_there_someone_talk_with_timers(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_process_sleep() {
    Diff::new(entry!(
        0x008e_26e0,
        active_process::process_sleep(Ptr<HighProcess>, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_process_sleep_in_bed(e, 0),
        1 => prepare_test_high_process_process_sleep_in_bed(e, 1),
        2 => prepare_test_high_process_process_sleep_state_4_stops(e),
        3 => prepare_test_high_process_process_sleep_picks_a_free_furniture(e, 0),
        4 => prepare_test_high_process_process_sleep_picks_a_free_furniture(e, 1),
        5 => prepare_test_high_process_process_sleep_random_furniture_when_unowned(e, 0),
        6 => prepare_test_high_process_process_sleep_random_furniture_when_unowned(e, 1),
        7 => prepare_test_high_process_process_sleep_random_furniture_when_unowned(e, 2),
        8 => prepare_test_high_process_process_sleep_without_candidates(e),
        9 => prepare_test_high_process_process_sleep_finishes_when_the_process_says_so(e),
        10 => prepare_test_high_process_process_sleep_searches_for_beds_by_the_time_global(e, 0),
        11 => prepare_test_high_process_process_sleep_searches_for_beds_by_the_time_global(e, 1),
        12 => prepare_test_high_process_process_sleep_searches_for_beds_by_the_time_global(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_process_acquire() {
    Diff::new(entry!(
        0x008e_bc60,
        active_process::process_acquire(Ptr<HighProcess>, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17,
    ])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_process_acquire_does_nothing_without_a_package_and_stands_up(e, 0),
        1 => prepare_test_process_acquire_does_nothing_without_a_package_and_stands_up(e, 1),
        2 => prepare_test_process_acquire_with_the_object_advances_the_procedure(e, 0),
        3 => prepare_test_process_acquire_with_the_object_advances_the_procedure(e, 1),
        4 => prepare_test_process_acquire_sets_a_missing_target(e),
        5 => prepare_test_process_acquire_takes_the_next_object_of_the_list(e, 0),
        6 => prepare_test_process_acquire_takes_the_next_object_of_the_list(e, 1),
        7 => prepare_test_process_acquire_takes_the_next_object_of_the_list(e, 2),
        8 => prepare_test_process_acquire_takes_the_next_object_of_the_list(e, 3),
        9 => prepare_test_process_acquire_takes_the_next_object_of_the_list(e, 4),
        10 => prepare_test_process_acquire_second_check_moves_on(e),
        11 => prepare_test_process_acquire_dispatches_on_the_acquire_object_kind(e, 0),
        12 => prepare_test_process_acquire_dispatches_on_the_acquire_object_kind(e, 1),
        13 => prepare_test_process_acquire_dispatches_on_the_acquire_object_kind(e, 2),
        14 => prepare_test_process_acquire_dispatches_on_the_acquire_object_kind(e, 3),
        15 => prepare_test_process_acquire_object_type_cases_for_type_8_packages(e),
        16 | 17 => {
            let words = prepare_test_process_acquire_with_the_object_advances_the_procedure(e, 0);
            returning(
                e,
                PACKAGE_INITIAL_TARGET_COUNT,
                if c.word(0) == 16 { 0 } else { u32::MAX },
            );
            words
        }
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_process_sandman() {
    Diff::new(entry!(
        0x0090_4f50,
        active_process::process_sandman(Ptr<HighProcess>, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_process_sandman_walk_closer(e, 0),
        1 => prepare_test_high_process_process_sandman_walk_closer(e, 1),
        2 => prepare_test_high_process_process_sandman_attack(e, 0),
        3 => prepare_test_high_process_process_sandman_attack(e, 1),
        4 => prepare_test_high_process_process_sandman_busy_and_special(e, 0),
        5 => prepare_test_high_process_process_sandman_busy_and_special(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_process_attack_target() {
    Diff::new(entry!(
        0x008d_b240,
        active_process::process_attack_target(Ptr<HighProcess>, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_fn_008db240_target_that_cannot_be_attacked(e),
        1 => prepare_test_fn_008db240_says_the_topic_and_leaves_with_minus_one(e, 0),
        2 => prepare_test_fn_008db240_says_the_topic_and_leaves_with_minus_one(e, 1),
        3 => prepare_test_fn_008db240_says_the_topic_and_leaves_with_minus_one(e, 2),
        4 => prepare_test_fn_008db240_attack_branch_for_package_types_0x22_and_0x23(e, 0),
        5 => prepare_test_fn_008db240_attack_branch_for_package_types_0x22_and_0x23(e, 1),
        6 => prepare_test_fn_008db240_without_a_package_of_type_0x17(e, 0),
        7 => prepare_test_fn_008db240_without_a_package_of_type_0x17(e, 1),
        8 => prepare_test_fn_008db240_without_a_package_of_type_0x17(e, 2),
        9 => prepare_test_fn_008db240_asks_for_a_target_when_there_is_none(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_create_followno_escort() {
    Diff::new(entry!(
        0x008f_7070,
        active_process::create_followno_escort(Ptr, Ptr, u8)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_create_followno_escort(e, 0),
        1 => prepare_test_high_process_create_followno_escort(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_process_flee_non_combat() {
    Diff::new(entry!(
        0x008d_dac0,
        active_process::process_flee_non_combat(Ptr<HighProcess>, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_process_flee_non_combat_stops_when_the_actor_says_so(e),
        1 => prepare_test_high_process_process_flee_non_combat_without_target_or_location(e, 0),
        2 => prepare_test_high_process_process_flee_non_combat_without_target_or_location(e, 1),
        3 => prepare_test_high_process_process_flee_non_combat_flees_from_a_location(e, 0),
        4 => prepare_test_high_process_process_flee_non_combat_flees_from_a_location(e, 1),
        5 => prepare_test_high_process_process_flee_non_combat_flees_from_a_location(e, 2),
        6 => prepare_test_high_process_process_flee_non_combat_flees_from_a_target(e, 0),
        7 => prepare_test_high_process_process_flee_non_combat_flees_from_a_target(e, 1),
        8 => prepare_test_high_process_process_flee_non_combat_settles_when_far_enough(e, 0),
        9 => prepare_test_high_process_process_flee_non_combat_settles_when_far_enough(e, 1),
        10 => prepare_test_high_process_process_flee_non_combat_settles_when_far_enough(e, 2),
        11 => prepare_test_high_process_process_flee_non_combat_settles_when_far_enough(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_process_guard() {
    Diff::new(entry!(0x0090_2290, active_process::process_guard(Ptr, u32)))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_test_high_process_process_guard(e, 0),
            1 => prepare_test_high_process_process_guard(e, 1),
            2 => prepare_test_high_process_process_guard(e, 2),
            3 => prepare_test_high_process_process_guard(e, 3),
            4 => prepare_test_high_process_process_guard(e, 4),
            5 => prepare_test_high_process_process_guard(e, 5),
            6 => prepare_test_high_process_process_guard(e, 6),
            7 => prepare_test_high_process_process_guard(e, 7),
            8 => prepare_test_high_process_process_guard_has_a_location(e, 0),
            9 => prepare_test_high_process_process_guard_has_a_location(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn actor_process_create_follow() {
    Diff::new(entry!(
        0x008d_b4f0,
        active_process::process_create_follow(Ptr<HighProcess>, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_process_create_follow_does_nothing_without_a_package(e, 0),
        1 => prepare_test_high_process_process_create_follow_does_nothing_without_a_package(e, 1),
        2 => prepare_test_high_process_process_create_follow_reference_target(e, 0),
        3 => prepare_test_high_process_process_create_follow_reference_target(e, 1),
        4 => prepare_test_high_process_process_create_follow_reference_target(e, 2),
        5 => prepare_test_high_process_process_create_follow_creates_followers(e, 0),
        6 => prepare_test_high_process_process_create_follow_creates_followers(e, 1),
        7 => prepare_test_high_process_process_create_follow_counts_the_player_and_escorted(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_attach_shape_phantom() {
    Diff::new(entry!(
        0x008e_4e50,
        active_process::attach_shape_phantom(Ptr<HighProcess>, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_fn_008e4e50_needs_a_shape_source(e),
        1 => prepare_test_fn_008e4e50_adds_the_existing_phantom_to_the_world(e),
        2 => prepare_test_fn_008e4e50_makes_the_phantom(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_call_for_help() {
    Diff::new(entry!(
        0x008e_cbb0,
        active_process::call_for_help(Ptr<HighProcess>, Ptr, Ptr, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_call_for_help_exterior_asks_the_helpers_that_would_attack(e),
        1 => prepare_test_call_for_help_interior_and_unfit_candidates(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_should_wait_for_escort_target() {
    Diff::new(entry!(
        0x008d_f1e0,
        active_process::should_wait_for_escort_target(Ptr<HighProcess>, Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_should_wait_for_escort_target_flag(e),
        1 => prepare_test_high_process_should_wait_for_escort_target_builds_the_paths(e, 0),
        2 => prepare_test_high_process_should_wait_for_escort_target_builds_the_paths(e, 1),
        3 => prepare_test_high_process_should_wait_for_escort_target_builds_the_paths(e, 2),
        4 => prepare_test_high_process_should_wait_for_escort_target_shorter_own_solution(e),
        5 => prepare_test_high_process_should_wait_for_escort_target_longer_own_solution(e, 0),
        6 => prepare_test_high_process_should_wait_for_escort_target_longer_own_solution(e, 1),
        7 => prepare_test_high_process_should_wait_for_escort_target_queue_answers(e, 0),
        8 => prepare_test_high_process_should_wait_for_escort_target_queue_answers(e, 1),
        9 => prepare_test_high_process_should_wait_for_escort_target_queue_answers(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_run_detection() {
    Diff::new(entry!(
        0x008e_40d0,
        active_process::run_detection(Ptr<HighProcess>, Ptr, f32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_run_detection_does_nothing_while_faded(e),
        1 => prepare_test_high_process_run_detection_far_from_the_player_or_switched_off(e, 0),
        2 => prepare_test_high_process_run_detection_far_from_the_player_or_switched_off(e, 1),
        3 => prepare_test_high_process_run_detection_far_from_the_player_or_switched_off(e, 2),
        4 => prepare_test_high_process_run_detection_goes_on_at_a_nan_distance(e),
        5 => prepare_test_high_process_run_detection_sets_the_timer_and_counter(e, 0),
        6 => prepare_test_high_process_run_detection_sets_the_timer_and_counter(e, 1),
        7..=10 => prepare_detection_actor_list(e, c.word(0) - 7),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_update_followers() {
    Diff::new(entry!(
        0x0090_0830,
        active_process::update_followers(Ptr, u32, f32)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_update_followers(e),
        1 => prepare_test_high_process_update_followers_empty_list_and_missing_data(e, 0),
        2 => prepare_test_high_process_update_followers_empty_list_and_missing_data(e, 1),
        3 => prepare_test_high_process_update_followers_empty_list_and_missing_data(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_destructor() {
    Diff::new(entry!(
        0x008d_98e0,
        active_process::destructor(Ptr<HighProcess>)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_destructor_releases_members_in_order(e),
        1 => prepare_test_high_process_destructor_warns_for_the_players_process(e, 0),
        2 => prepare_test_high_process_destructor_warns_for_the_players_process(e, 1),
        3 => prepare_test_high_process_destructor_releases_the_ni_pointer_through_its_object(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_update_bone_detail() {
    Diff::new(entry!(
        0x008e_5730,
        active_process::update_bone_detail(Ptr<HighProcess>, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_fn_008e5730_far_actors_get_level_minus_one(e, 0),
        1 => prepare_test_fn_008e5730_far_actors_get_level_minus_one(e, 1),
        2 => prepare_test_fn_008e5730_near_actors_get_their_level(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_process_dialogue_activate() {
    Diff::new(entry!(
        0x008e_8600,
        active_process::process_dialogue_activate(Ptr<HighProcess>, Ptr) -> bool
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
    ])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_process_dialogue_activate_say_to_player_waits_while_talking(e),
        1 => prepare_test_process_dialogue_activate_say_to_player_walks_to_the_player(e, 0),
        2 => prepare_test_process_dialogue_activate_say_to_player_walks_to_the_player(e, 1),
        3 => prepare_test_process_dialogue_activate_say_to_player_starts_the_greeting(e),
        4 => prepare_test_process_dialogue_activate_other_packages_forward_to_the_actor(e, 0),
        5 => prepare_test_process_dialogue_activate_other_packages_forward_to_the_actor(e, 1),
        6 => prepare_test_process_dialogue_activate_other_packages_forward_to_the_actor(e, 2),
        7 => prepare_test_process_dialogue_activate_other_packages_forward_to_the_actor(e, 3),
        8 => prepare_test_process_dialogue_activate_conversation_with_an_interrupt_package(e),
        9 => prepare_test_process_dialogue_activate_created_conversation_for_the_target(e, 0),
        10 => prepare_test_process_dialogue_activate_created_conversation_for_the_target(e, 1),
        11 => prepare_test_process_dialogue_activate_created_conversation_for_the_target(e, 2),
        12 => prepare_test_process_dialogue_activate_conversation_target_that_is_not_an_actor(e),
        13 => prepare_test_process_dialogue_activate_conversation_for_the_player_target(e, 0),
        14 => prepare_test_process_dialogue_activate_conversation_for_the_player_target(e, 1),
        15 => prepare_test_process_dialogue_activate_conversation_for_the_player_target(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_follow_one_hour() {
    Diff::new(entry!(
        0x008f_31d0,
        active_process::follow_one_hour(Ptr<HighProcess>, Ptr, u32, u8) -> bool
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_process_follow_one_hour_target_handling(e, 0),
        1 => prepare_test_process_follow_one_hour_target_handling(e, 1),
        2 => prepare_test_process_follow_one_hour_target_handling(e, 2),
        3 => prepare_test_process_follow_one_hour_target_handling(e, 3),
        4 => prepare_test_process_follow_one_hour_moves_toward_the_target(e, 0),
        5 => prepare_test_process_follow_one_hour_moves_toward_the_target(e, 1),
        6 => prepare_test_process_follow_one_hour_moves_toward_the_target(e, 2),
        7 => prepare_test_process_follow_one_hour_moves_toward_the_target(e, 3),
        8 => prepare_test_process_follow_one_hour_moves_toward_the_target(e, 4),
        9 => prepare_test_process_follow_one_hour_sets_the_goal_from_a_live_point(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_revert_process() {
    Diff::new(entry!(
        0x008f_e420,
        active_process::revert_process(Ptr, u32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_test_high_process_revert_ov2(e))
    .run()
    .assert_same();
}

#[test]
fn actor_load_process_game() {
    Diff::new(entry!(
        0x008f_ce90,
        active_process::load_process_game(Ptr, u32)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_save_game_ov2_and_load_game_ov2_round_trip(e, 1),
        1 => prepare_test_high_process_load_game_ov2_old_version_discards_a_field(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_evaluate_combat_detection_lists() {
    Diff::new(entry!(
        0x0090_31b0,
        active_process::evaluate_combat_detection_lists(Ptr<HighProcess>, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_evaluate_combat_detection_lists_groups(e),
        1 => prepare_test_high_process_evaluate_combat_detection_lists_group_stops(e, 0),
        2 => prepare_test_high_process_evaluate_combat_detection_lists_group_stops(e, 1),
        3 => prepare_test_high_process_evaluate_combat_detection_lists_aggro(e),
        4 => prepare_test_high_process_evaluate_combat_detection_lists_after_lists(e, 0),
        5 => prepare_test_high_process_evaluate_combat_detection_lists_after_lists(e, 1),
        6 => prepare_test_high_process_evaluate_combat_detection_lists_after_lists(e, 2),
        7 => prepare_test_high_process_evaluate_combat_detection_lists_avoid_and_spectators(e, 0),
        8 => prepare_test_high_process_evaluate_combat_detection_lists_avoid_and_spectators(e, 1),
        9 => prepare_test_high_process_evaluate_combat_detection_lists_avoid_and_spectators(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_process_guard_wait_to_attack() {
    Diff::new(entry!(
        0x0090_2c80,
        active_process::process_guard_wait_to_attack(Ptr, u32, u32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_process_guard_wait_to_attack_resets_the_state(e, 0),
        1 => prepare_test_high_process_process_guard_wait_to_attack_resets_the_state(e, 1),
        2 => prepare_test_high_process_process_guard_wait_to_attack_resets_the_state(e, 2),
        3 => prepare_test_high_process_process_guard_wait_to_attack_in_range(e, 0),
        4 => prepare_test_high_process_process_guard_wait_to_attack_in_range(e, 1),
        5 => prepare_test_high_process_process_guard_wait_to_attack_in_range(e, 2),
        6 => prepare_test_high_process_process_guard_wait_to_attack_in_range(e, 3),
        7 => prepare_test_high_process_process_guard_wait_to_attack_in_range(e, 4),
        8 => prepare_test_high_process_process_guard_wait_to_attack_out_of_range(e, 0),
        9 => prepare_test_high_process_process_guard_wait_to_attack_out_of_range(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_process_use_idle_marker() {
    Diff::new(entry!(
        0x0090_1c70,
        active_process::process_use_idle_marker(Ptr, u32, u32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_process_use_idle_marker_stops_moving_and_paths(e, 0),
        1 => prepare_test_high_process_process_use_idle_marker_stops_moving_and_paths(e, 1),
        2 => prepare_test_high_process_process_use_idle_marker_stops_moving_and_paths(e, 2),
        3 => prepare_test_high_process_process_use_idle_marker_target_far_or_turning(e, 0),
        4 => prepare_test_high_process_process_use_idle_marker_target_far_or_turning(e, 1),
        5 => prepare_test_high_process_process_use_idle_marker_target_far_or_turning(e, 2),
        6 => prepare_test_high_process_process_use_idle_marker_picks_an_idle(e, 0),
        7 => prepare_test_high_process_process_use_idle_marker_picks_an_idle(e, 1),
        8 => prepare_test_high_process_process_use_idle_marker_picks_an_idle(e, 2),
        9 => prepare_test_high_process_process_use_idle_marker_picks_an_idle(e, 3),
        10 => prepare_test_high_process_process_use_idle_marker_picks_an_idle(e, 4),
        11 => prepare_test_high_process_process_use_idle_marker_gives_up_without_a_target(e, 0),
        12 => prepare_test_high_process_process_use_idle_marker_gives_up_without_a_target(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_recover_stolen_items() {
    Diff::new(entry!(
        0x008f_21f0,
        active_process::recover_stolen_items(Ptr<HighProcess>, Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_fn_008f21f0_timer_and_attack(e, 0),
        1 => prepare_test_fn_008f21f0_timer_and_attack(e, 1),
        2 => prepare_test_fn_008f21f0_timer_and_attack(e, 2),
        3 => prepare_test_fn_008f21f0_greets_and_takes_the_stolen_items_back(e),
        4 => prepare_test_fn_008f21f0_finishes_or_walks_to_the_player(e, 0),
        5 => prepare_test_fn_008f21f0_finishes_or_walks_to_the_player(e, 1),
        6 => prepare_test_fn_008f21f0_finishes_or_walks_to_the_player(e, 2),
        7 => prepare_test_fn_008f21f0_finishes_or_walks_to_the_player(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_process_observe_combat() {
    Diff::new(entry!(
        0x008d_b810,
        active_process::process_observe_combat(Ptr<HighProcess>, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14,
    ])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_process_observe_combat_needs_an_observe_package(e, 0),
        1 => prepare_test_high_process_process_observe_combat_needs_an_observe_package(e, 1),
        2 => prepare_test_high_process_process_observe_combat_avoids_the_threats_of_a_flee_package(
            e, 0,
        ),
        3 => prepare_test_high_process_process_observe_combat_avoids_the_threats_of_a_flee_package(
            e, 1,
        ),
        4 => prepare_test_high_process_process_observe_combat_without_threats_goes_on(e, 0),
        5 => prepare_test_high_process_process_observe_combat_without_threats_goes_on(e, 1),
        6 => prepare_test_high_process_process_observe_combat_hides_from_the_fight(e, 0),
        7 => prepare_test_high_process_process_observe_combat_hides_from_the_fight(e, 1),
        8 => prepare_test_high_process_process_observe_combat_hides_from_the_fight(e, 2),
        9 => prepare_test_high_process_process_observe_combat_hide_variants(e, 0),
        10 => prepare_test_high_process_process_observe_combat_hide_variants(e, 1),
        11 => prepare_test_high_process_process_observe_combat_hide_variants(e, 2),
        12 => prepare_test_high_process_process_observe_combat_hide_variants(e, 3),
        13 => prepare_test_high_process_process_observe_combat_hide_variants(e, 4),
        14 => prepare_test_high_process_process_observe_combat_hide_variants(e, 5),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_process_accompany() {
    Diff::new(entry!(
        0x008e_0b00,
        active_process::process_accompany(Ptr<HighProcess>, Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14,
    ])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_process_accompany_early_exits(e, 0),
        1 => prepare_test_high_process_process_accompany_early_exits(e, 1),
        2 => prepare_test_high_process_process_accompany_early_exits(e, 2),
        3 => prepare_test_high_process_process_accompany_early_exits(e, 3),
        4 => prepare_test_high_process_process_accompany_without_an_actor_target(e, 0),
        5 => prepare_test_high_process_process_accompany_without_an_actor_target(e, 1),
        6 => prepare_test_high_process_process_accompany_dead_target(e, 0),
        7 => prepare_test_high_process_process_accompany_dead_target(e, 1),
        8 => prepare_test_high_process_process_accompany_waits_for_a_far_target(e, 0),
        9 => prepare_test_high_process_process_accompany_waits_for_a_far_target(e, 1),
        10 => prepare_test_high_process_process_accompany_waits_for_a_far_target(e, 2),
        11 => prepare_test_high_process_process_accompany_runs_after_a_far_target(e, 0),
        12 => prepare_test_high_process_process_accompany_runs_after_a_far_target(e, 1),
        13 => prepare_test_high_process_process_accompany_runs_after_a_far_target(e, 2),
        14 => prepare_test_high_process_process_accompany_keeps_its_points_in_the_frame(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_load_game() {
    Diff::new(entry!(
        0x008f_b330,
        active_process::load_game(Ptr, u32, u32, Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_save_game_and_load_game_round_trip(e, 1),
        1 => prepare_test_high_process_load_game_reports_a_missing_block_tag(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_guard_find_intruder() {
    Diff::new(entry!(
        0x0090_26c0,
        active_process::guard_find_intruder(Ptr, u32, u32, u8)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_fn_009026c0_finds_an_intruder(e, 0),
        1 => prepare_test_fn_009026c0_finds_an_intruder(e, 1),
        2 => prepare_test_fn_009026c0_finds_an_intruder(e, 2),
        3 => prepare_test_fn_009026c0_finds_an_intruder(e, 3),
        4 => prepare_test_fn_009026c0_finds_an_intruder(e, 4),
        5 => prepare_test_fn_009026c0_finds_an_intruder(e, 5),
        6 => prepare_test_fn_009026c0_finds_an_intruder(e, 6),
        7 => prepare_test_fn_009026c0_skips_a_candidate_at_a_nan_distance(e),
        8 => prepare_test_fn_009026c0_walks_back_when_nothing_is_found(e, 0),
        9 => prepare_test_fn_009026c0_walks_back_when_nothing_is_found(e, 1),
        10 => prepare_test_fn_009026c0_walks_back_when_nothing_is_found(e, 2),
        11 => prepare_test_fn_009026c0_walks_back_when_nothing_is_found(e, 3),
        12 => prepare_test_fn_009026c0_walks_back_when_nothing_is_found(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_save_game() {
    Diff::new(entry!(
        0x008f_aa50,
        active_process::save_game(Ptr, u32, u32)
    ))
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_test_high_process_save_game_and_load_game_round_trip(e, 0))
    .run()
    .assert_same();
}

#[test]
fn actor_process_alarm() {
    Diff::new(entry!(
        0x008e_cf20,
        active_process::process_alarm(Ptr<HighProcess>, Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_process_alarm_early_exits(e, 0),
        1 => prepare_test_process_alarm_early_exits(e, 1),
        2 => prepare_test_process_alarm_early_exits(e, 2),
        3 => prepare_test_process_alarm_walks_the_crimes(e, 0),
        4 => prepare_test_process_alarm_walks_the_crimes(e, 1),
        5 => prepare_test_process_alarm_walks_the_crimes(e, 2),
        6 => prepare_test_process_alarm_the_target_that_answers_takes_the_extra_data(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_process_dialogue() {
    Diff::new(entry!(
        0x008e_c460,
        active_process::process_dialogue(Ptr<HighProcess>, Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_process_dialogue_other_package_types_add_minus_two(e),
        1 => prepare_test_process_dialogue_needs_both_actors_to_run_the_package(e, 0),
        2 => prepare_test_process_dialogue_needs_both_actors_to_run_the_package(e, 1),
        3 => prepare_test_process_dialogue_needs_both_actors_to_run_the_package(e, 2),
        4 => prepare_test_process_dialogue_creates_the_conversation(e),
        5 => prepare_test_process_dialogue_counts_down_the_package_timer(e),
        6 => prepare_test_process_dialogue_speaks_or_finishes(e, 0),
        7 => prepare_test_process_dialogue_speaks_or_finishes(e, 1),
        8 => prepare_test_process_dialogue_speaks_or_finishes(e, 2),
        9 => prepare_test_process_dialogue_turns_the_actors_toward_each_other(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_process_buy_object() {
    Diff::new(entry!(
        0x008e_59c0,
        active_process::process_buy_object(Ptr<HighProcess>, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_process_buy_object(e),
        1 => prepare_test_high_process_process_buy_object_other_cases(e, 0),
        2 => prepare_test_high_process_process_buy_object_other_cases(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_process_ambush_wait() {
    Diff::new(entry!(
        0x008e_e3e0,
        active_process::process_ambush_wait(Ptr<HighProcess>, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_process_ambush_wait_attacks_a_detected_player_in_range(e, 0),
        1 => prepare_test_process_ambush_wait_attacks_a_detected_player_in_range(e, 1),
        2 => prepare_test_process_ambush_wait_targets_flagged_and_unflagged(e, 0),
        3 => prepare_test_process_ambush_wait_targets_flagged_and_unflagged(e, 1),
        4 => prepare_test_process_ambush_wait_targets_flagged_and_unflagged(e, 2),
        5 => prepare_test_process_ambush_wait_leaves_when_far_and_hides_when_near(e, 0),
        6 => prepare_test_process_ambush_wait_leaves_when_far_and_hides_when_near(e, 1),
        7 => prepare_test_process_ambush_wait_leaves_when_far_and_hides_when_near(e, 2),
        8 => prepare_test_process_ambush_wait_leaves_when_far_and_hides_when_near(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_process_activate_one_hour() {
    Diff::new(entry!(
        0x008f_3940,
        active_process::process_activate_one_hour(Ptr<HighProcess>, Ptr, u32) -> bool
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_process_activate_one_hour_activates_a_target(e),
        1 => prepare_test_process_activate_one_hour_uses_the_acquire_object(e),
        2 => prepare_test_process_activate_one_hour_early_exits_and_walking(e, 0),
        3 => prepare_test_process_activate_one_hour_early_exits_and_walking(e, 1),
        4 => prepare_test_process_activate_one_hour_early_exits_and_walking(e, 2),
        5 => prepare_test_process_activate_one_hour_early_exits_and_walking(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_evaluate_detection_pair() {
    Diff::new(entry!(
        0x008f_f350,
        active_process::evaluate_detection_pair(Ptr, u32, u32, u32, u32, u32, f32, f32)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23,
    ])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_fn_008ff350_stops_early(e, 0),
        1 => prepare_test_fn_008ff350_stops_early(e, 1),
        stage => prepare_detection_pair_branches(e, stage - 2),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_process_use_item_at() {
    Diff::new(entry!(0x008f_9320, active_process::process_use_item_at(Ptr, Ptr) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_test_high_process_process_use_item_at_far_actor_does_nothing(e),
            1 => prepare_test_high_process_process_use_item_at_failed_package_ends_the_procedure(e),
            2 => prepare_test_high_process_process_use_item_at_uses_the_item(e),
            3 => prepare_test_high_process_process_use_item_at_reports_a_weapon_target(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn actor_evaluate_detection() {
    Diff::new(entry!(0x008f_5480, active_process::evaluate_detection(Ptr, Ptr) -> bool))
        .family_with_doubles(&engine_typed::forms::FORMS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_test_high_process_evaluate_detection(e, 0),
            1 => prepare_test_high_process_evaluate_detection(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn actor_update_process() {
    Diff::new(entry!(
        0x008f_4020,
        active_process::update_process(Ptr, Ptr, f32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_high_process_update_ov2_runs_the_selected_step(e, 0),
        1 => prepare_test_high_process_update_ov2_runs_the_selected_step(e, 1),
        2 => prepare_test_high_process_update_ov2_dying_actor(e),
        3 => prepare_test_high_process_update_ov2_case_0_package_done(e),
        4 => prepare_test_high_process_update_ov2_tail_ends_the_procedure(e),
        5 => prepare_test_high_process_update_ov2_travel_keeps_its_goal_in_the_frame(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_process_activate() {
    Diff::new(entry!(
        0x008e_9640,
        active_process::process_activate(Ptr<HighProcess>, Ptr, u8) -> bool
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
    ])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_process_activate_early_exits(e, 0),
        1 => prepare_test_process_activate_early_exits(e, 1),
        2 => prepare_test_process_activate_early_exits(e, 2),
        3 => prepare_test_process_activate_early_exits(e, 3),
        4 => prepare_test_process_activate_gives_up_on_flagged_and_refusing_targets(e, 0),
        5 => prepare_test_process_activate_gives_up_on_flagged_and_refusing_targets(e, 1),
        6 => prepare_test_process_activate_gives_up_on_flagged_and_refusing_targets(e, 2),
        7 => prepare_test_process_activate_marker_form_sets_the_head_track(e, 0),
        8 => prepare_test_process_activate_marker_form_sets_the_head_track(e, 1),
        9 => prepare_test_process_activate_walks_to_a_target_that_is_not_reached(e, 0),
        10 => prepare_test_process_activate_walks_to_a_target_that_is_not_reached(e, 1),
        11 => prepare_test_process_activate_unflagged_plays_the_idle_then_activates(e, 0),
        12 => prepare_test_process_activate_unflagged_plays_the_idle_then_activates(e, 1),
        13 => prepare_test_process_activate_flagged_activates_and_advances(e),
        14 => prepare_test_process_activate_flagged_uses_the_acquire_object(e, 0),
        15 => prepare_test_process_activate_flagged_uses_the_acquire_object(e, 1),
        16 => prepare_test_process_activate_flagged_uses_the_acquire_object(e, 2),
        17 => prepare_test_process_activate_furniture_target_with_the_actor_seated(e, 0),
        18 => prepare_test_process_activate_furniture_target_with_the_actor_seated(e, 1),
        19 => prepare_test_process_activate_movement_done_with_a_path_package(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_process_wander() {
    Diff::new(entry!(
        0x008e_d420,
        active_process::process_wander(Ptr<HighProcess>, Ptr, Ptr, f32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_process_wander_greeting_flag_only_ends_the_move(e),
        1 => prepare_test_process_wander_failed_search_ends_the_procedure(e, 0),
        2 => prepare_test_process_wander_failed_search_ends_the_procedure(e, 1),
        3 => prepare_test_process_wander_food_package_with_a_food_item(e, 0),
        4 => prepare_test_process_wander_food_package_with_a_food_item(e, 1),
        5 => prepare_test_process_wander_small_radius_faces_the_marker(e, 0),
        6 => prepare_test_process_wander_small_radius_faces_the_marker(e, 1),
        7 => prepare_test_process_wander_timer_and_animation(e, 0),
        8 => prepare_test_process_wander_timer_and_animation(e, 1),
        9 => prepare_test_process_wander_walks_to_the_target(e, 0),
        10 => prepare_test_process_wander_walks_to_the_target(e, 1),
        11 => prepare_test_process_wander_too_far_restarts_the_procedure(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_process_use_weapon() {
    Diff::new(entry!(0x008f_7730, active_process::process_use_weapon(Ptr, Ptr) -> bool))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_test_high_process_process_use_weapon_far_actor_does_nothing(e),
            1 => prepare_test_high_process_process_use_weapon_failed_package_cleans_up(e),
            2 => prepare_test_high_process_process_use_weapon_reports_a_non_weapon_target(e),
            3 => prepare_test_high_process_process_use_weapon_equips_the_package_weapon(e),
            4 => prepare_test_high_process_process_use_weapon_draws_the_weapon_first(e),
            5 => prepare_test_high_process_process_use_weapon_fires_a_high_level_weapon(e),
            6 => prepare_test_high_process_process_use_weapon_picks_an_attack_by_weight(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn actor_escort_one_hour() {
    Diff::new(entry!(
        0x008f_2610,
        active_process::escort_one_hour(Ptr<HighProcess>, Ptr, u32) -> bool
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_fn_008f2610_without_a_package_does_nothing(e),
        1 => prepare_test_fn_008f2610_runs_without_escorted_actor_and_returns_false(e),
        2 => prepare_test_fn_008f2610_sets_the_goal_from_a_live_point(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_update() {
    Diff::new(entry!(
        0x008e_eec0,
        active_process::update(Ptr<HighProcess>, Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27, 28, 29,
    ])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_update_early_exits(e, 0),
        1 => prepare_test_update_early_exits(e, 1),
        2 => prepare_test_update_early_exits(e, 2),
        3 => prepare_test_update_early_exits(e, 3),
        4 => prepare_test_update_early_exits(e, 4),
        5 => prepare_test_update_early_exits(e, 5),
        6 => prepare_test_update_runs_down_the_timers_and_dispatches_wander_and_travel(e, 0),
        7 => prepare_test_update_runs_down_the_timers_and_dispatches_wander_and_travel(e, 1),
        8 => prepare_test_update_dispatches_on_the_procedure_action(e),
        9 => prepare_test_update_non_actor_references_only_check_dialogue(e, 0),
        10 => prepare_test_update_non_actor_references_only_check_dialogue(e, 1),
        11 => prepare_test_update_dying_actor(e, 0),
        12 => prepare_test_update_dying_actor(e, 1),
        13 => prepare_test_update_dying_actor(e, 2),
        14 => prepare_test_update_script_package_is_finished_when_the_end_time_passes(e),
        15 => prepare_test_update_script_package_ends_for_procedure_kinds_that_are_over_at_once(e),
        16 => prepare_test_update_script_package_of_procedure_type_0_searches_its_location(e),
        17 => prepare_test_update_draws_the_weapon_for_an_alerted_actor(e, 0),
        18 => prepare_test_update_draws_the_weapon_for_an_alerted_actor(e, 1),
        19 => prepare_test_update_aware_timer_runs_down_and_ends_a_run_once_follow(e, 0),
        20 => prepare_test_update_aware_timer_runs_down_and_ends_a_run_once_follow(e, 1),
        21 => prepare_test_update_aware_timer_runs_down_and_ends_a_run_once_follow(e, 2),
        22 => prepare_test_update_aware_timer_runs_down_and_ends_a_run_once_follow(e, 3),
        23 => prepare_test_update_target_package_with_a_follow_package(e, 0),
        24 => prepare_test_update_target_package_with_a_follow_package(e, 1),
        25 => prepare_test_update_target_package_with_a_follow_package(e, 2),
        26 => prepare_test_update_script_package_sandbox_and_patrol(e, 0),
        27 => prepare_test_update_script_package_sandbox_and_patrol(e, 1),
        28 => prepare_test_update_greets_the_player_who_is_detected_close_by(e, 0),
        29 => prepare_test_update_greets_the_player_who_is_detected_close_by(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn actor_process_travel() {
    Diff::new(entry!(
        0x008e_5e90,
        active_process::process_travel(Ptr<HighProcess>, Ptr, u8, u8, i32, u8)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_test_process_travel_does_nothing_without_a_package(e),
        1 => prepare_test_process_travel_waits_for_a_special_idle(e),
        2 => prepare_test_process_travel_follow_package_without_data_adds_the_procedure(e, 0),
        3 => prepare_test_process_travel_follow_package_without_data_adds_the_procedure(e, 1),
        4 => {
            prepare_test_process_travel_types_f_and_1c_end_unless_their_location_is_the_actor(e, 0)
        }
        5 => {
            prepare_test_process_travel_types_f_and_1c_end_unless_their_location_is_the_actor(e, 1)
        }
        6 => {
            prepare_test_process_travel_types_f_and_1c_end_unless_their_location_is_the_actor(e, 2)
        }
        7 => prepare_test_process_travel_arrival_ends_the_move(e),
        8 => prepare_test_process_travel_without_a_location_builds_a_request_to_the_package(e),
        9 => prepare_test_process_travel_sets_the_movement_animation(e, 0),
        10 => prepare_test_process_travel_sets_the_movement_animation(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}
