use engine_core::abi::{Arg, RetVal};
use engine_core::extend::jip_patches;
use engine_core::typed::diff::{Case, Diff, Input};

use engine_core::{args, entry, Engine, Ptr, Ret};
use engine_typed::scripts::quest_commands;
use engine_typed::scripts::script_args::ScriptArgs;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const ABSOLUTE_VALUE: u32 = 0x0040_8840;
const ACTOR_BASE_DATA_GET_LEVEL: u32 = 0x0047_ded0;
const ACTOR_BASE_DATA_SET_FIELD_0E: u32 = 0x0047_de40;
const ACTOR_BASE_DATA_SET_FIELD_10: u32 = 0x0047_de70;
const ACTOR_BASE_DATA_SET_FLAG_BIT: u32 = 0x0047_dd50;
const ACTOR_BASE_GET_SEX: u32 = 0x005f_0cc0;
const ACTOR_BASE_RACE: u32 = 0x004a_c110;
const ACTOR_CAN_EQUIP: u32 = 0x008b_c9d0;
const ACTOR_END_MOVEMENT: u32 = 0x0087_faa0;
const ACTOR_GET_COMBAT_CONTROLLER_SLOT: u32 = 0x428;
const ACTOR_GET_PERK_RANK_SLOT: u32 = 0x4a0;
const ACTOR_GET_SEX: u32 = 0x0087_f4c0;
const ACTOR_IS_LIFE_STATE_3: u32 = 0x0043_7bd0;
const ACTOR_PERK_SLOT_49C: u32 = 0x49c;
const ACTOR_QUEUE_EQUIP_OBJECT: u32 = 0x0088_c650;
const ACTOR_QUEUE_UNEQUIP_OBJECT: u32 = 0x0088_c790;
const ACTOR_SET_LIFE_STATE_3: u32 = 0x008a_ce10;
const ACTOR_SET_LIFE_STATE_5: u32 = 0x008a_ce50;
const ACTOR_SET_PERK_RANK_SLOT: u32 = 0x498;
const SET_ACTOR_OPTIONS: u32 = 0x008b_bf40;
const ACTOR_VALUE_HAS_FLAG: u32 = 0x0040_6d70;
const ACTOR_VALUE_SCRIPT_NAME: u32 = 0x0066_eac0;
const ADD_EXTRA: u32 = 0x0040_ff60;
const ADD_EXTRA_DATA_0X5E: u32 = 0x0042_e760;
const ADD_PENDING_DISABLED_REFERENCE: u32 = 0x005a_a500;
const ADD_PENDING_ENABLED_REFERENCE: u32 = 0x005a_a580;
const ALLOCATE: u32 = 0x00aa_13e0;
const APPLY_CELL_NODE_STATE: u32 = 0x0045_6d00;
const ARRAY_AT_4: u32 = 0x0071_7e50;
const SET_AUDIO_MASK: u32 = 0x00ad_84b0;
const AUDIO_GET_FLAG: u32 = 0x005b_b4d0;
const AUDIO_MUTE_TYPE: u32 = 0x00ad_8480;
const AUDIO_SET_MULTI_THREADED: u32 = 0x00ad_7230;
const AWARDS_DISABLED: u32 = 0x011d_8ce4;
const AWARDS_QUERY_INSTANCE: u32 = 0x00af_22d0;
const AWARDS_UNLOCK: u32 = 0x00af_2420;
const BARTER_MENU_CREATE: u32 = 0x0070_4f80;
const BS_AUDIO_Q_INSTANCE: u32 = 0x0045_3a70;
const BS_FILE_CLOSE: u32 = 0x00af_fd10;
const BS_FILE_CONSTRUCT: u32 = 0x00b0_0260;
const BS_FILE_DESTRUCT: u32 = 0x00af_f240;
const BS_FILE_OPEN: u32 = 0x00af_f300;
const BS_FILE_WRITE: u32 = 0x00af_f950;
const BS_STRING_CONSTRUCT: u32 = 0x0040_37b0;
const BS_STRING_DESTRUCT: u32 = 0x0040_37d0;
const BS_STRING_FORMAT: u32 = 0x0040_6f60;
const BS_STRING_TEXT: u32 = 0x0040_3df0;
const CARAVAN_MENU_CREATE: u32 = 0x0074_1060;
const CATEGORY_ACTOR: u32 = 0x0103_95c8;
const CATEGORY_EFFECTS: u32 = 0x0103_9590;
const CATEGORY_LOD: u32 = 0x0103_9578;
const CATEGORY_MENUS: u32 = 0x0103_95ac;
const CATEGORY_MISCREF: u32 = 0x0103_9568;
const CATEGORY_SKY: u32 = 0x0103_9584;
const CATEGORY_WATER: u32 = 0x0102_3014;
const CELL_CONDITION: u32 = 0x0054_6bf0;
const CHANGE_FLAGS_CONSTRUCT: u32 = 0x008c_71b0;
const CHARACTER_PROGRESSION_FORCE_LEVEL: u32 = 0x008d_5300;
const CHARACTER_RESET_3D: u32 = 0x008d_3fa0;
const CHAR_CONTROLLER_SET_SHAPE_TYPE: u32 = 0x00c7_0830;
const COLLISION_RESET_SIM: u32 = 0x00c6_bd00;
const COMBAT_ACTION_SET_COST: u32 = 0x0097_abd0;
const COMBAT_DEBUG_READ_ORDER: [u32; 17] = [
    0x011f_1680,
    0x011f_1ba0,
    0x011f_1878,
    0x011f_1858,
    0x011f_1b24,
    0x011f_1674,
    0x011f_1814,
    0x011f_168c,
    0x011f_16e0,
    0x011f_16c0,
    0x011f_15a4,
    0x011f_15b0,
    0x011f_1824,
    0x011f_15d0,
    0x011f_197c,
    0x011f_1c4c,
    0x011f_15ec,
];
const COMBAT_GROUP_GET_COUNT: u32 = 0x0099_0890;
const COMBAT_GROUP_OF_CONTROLLER: u32 = 0x004f_b070;
const COMBAT_GROUP_SET_STRATEGY: u32 = 0x0098_62e0;
const COMBAT_GROUP_STRATEGY_BY_NAME: u32 = 0x0099_0250;
const COMBAT_GROUP_STRATEGY_NAME: u32 = 0x0098_fdd0;
const COMBAT_OPTION_NAMES: [(u32, &str); 24] = [
    (0x0103_cacc, "cover"),
    (0x0103_ca90, "covertext"),
    (0x0103_ca58, "cover2"),
    (0x0103_ca4c, "coversearch"),
    (0x0103_ca18, "cover2text"),
    (0x0103_ca08, "coversearchtext"),
    (0x0103_c9d4, "cover3"),
    (0x0103_c9c4, "coversearch2"),
    (0x0103_c988, "threats"),
    (0x0103_c95c, "groups"),
    (0x0103_c930, "groups2"),
    (0x0103_c904, "targets"),
    (0x0103_c8d8, "search"),
    (0x0103_c8ac, "guard"),
    (0x0103_c87c, "cluster"),
    (0x0103_c870, "clusters"),
    (0x0103_c83c, "text"),
    (0x0103_c808, "color"),
    (0x0103_c7d0, "size"),
    (0x0103_c798, "unreach"),
    (0x0103_c78c, "unreachable"),
    (0x0103_c750, "events"),
    (0x0103_c71c, "plos"),
    (0x0103_c6e8, "area"),
];
const COORD_BLOCK_DESTRUCT: u32 = 0x0044_9680;
const COORD_LIST_CONSTRUCT: u32 = 0x005e_0560;
const COORD_LIST_DESTRUCT: u32 = 0x005e_0590;
const COPY_FACEGEN_COORD: u32 = 0x0065_29a0;
const COPY_FOUR_BYTES: u32 = 0x005a_cc90;
const COPY_LOOK_FROM: u32 = 0x0060_3790;
const COPY_SAVE_GAMES: u32 = 0x0085_2080;
const CREATE_PARTICLE_EFFECT: u32 = 0x0068_90b0;
const CREATE_TEXTURE_IMAGE: u32 = 0x0045_68c0;
const CREATURE_INIT_DEFAULT_WORN: u32 = 0x005f_9e00;
const D3D_FORMAT_ID: u32 = 0x00e7_bd20;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const DATA_HANDLER_QUESTS: u32 = 0x0045_5600;
const DEBUG_RESET_SAID_ONCE_FLAGS: u32 = 0x0076_4290;
const DEBUG_TEXT_TABLE_GETTER: u32 = 0x005b_a8d0;
const DEBUG_TEXT_TABLE_SEND_PAGE: u32 = 0x0080_2a00;
const DECAL_OWNER: u32 = 0x011d_ea0c;
const DECAL_OWNER_OBJECT: u32 = 0x004e_2190;
const DECAL_RENDERING_GET: u32 = 0x0086_f840;
const DECAL_RENDERING_SET: u32 = 0x005d_b4c0;
const DIALOG_DATA_HANDLER: u32 = 0x011c_3f2c;
const DIALOG_DOUBLE_TWO: u32 = 0x0101_1590;
const DIALOG_FTOL: u32 = 0x00ec_62c0;
const DIALOG_UPDATE_DATA_CONSTRUCT: u32 = 0x0043_d410;
const DIALOG_V_FALSE: u32 = 0x0900_0002;
const DIALOG_V_RECORD: u32 = 0x0900_0003;
const DIALOG_V_TRUE: u32 = 0x0900_0001;
const DOUBLE_255: u32 = 0x0101_e568;
const DOUBLE_256: u32 = 0x0102_31d8;
const DOUBLE_FAR_LIMIT: u32 = 0x0103_a480;
const DOUBLE_HALF: u32 = 0x0101_1588;
const DOUBLE_HUNDRED: u32 = 0x0101_7a40;
const DOUBLE_MICRO: u32 = 0x0101_e3d0;
const DOUBLE_ONE: u32 = 0x0101_2070;
const DOUBLE_RADIANS_PER_DEGREE: u32 = 0x0102_3128;
const DOUBLE_TWENTY: u32 = 0x0102_fc70;
const DOUBLE_TWO_PI: u32 = 0x0101_ff48;
const RESET_DIALOGUE_ELEMENT: u32 = 0x0061_f280;
const ERROR_REPORT: u32 = 0x0040_fbe0;
const EXTRA_DATA_0X5E_UPDATE: u32 = 0x0043_70f0;
const EXTRA_LIST_CONSTRUCT: u32 = 0x0041_0360;
const EXTRA_LIST_GET_WORN: u32 = 0x0041_8ab0;
const EXTRA_LIST_SET_CAN_NOT_WEAR: u32 = 0x0041_ab70;
const FACE_CONTROL_VALUE: u32 = 0x0065_2440;
const SET_FACE_CONTROL: u32 = 0x0065_2470;
const SUM_FACE_COORDINATES: u32 = 0x0065_2af0;
const FACE_COORDINATE_DIFFERENCE: u32 = 0x0065_2e00;
const SCALE_FACE_COORDINATES: u32 = 0x0065_3000;
const FACE_GEN_OUTPUT_MODEL_MAP: u32 = 0x0064_fe80;
const FADE_PER_UNIT: u32 = 0x0101_ffa0;
const FIELD_ADDRESS_18: u32 = 0x0050_0940;
const FIELD_AT_8: u32 = 0x0044_ddc0;
const FIND_NPCS_OF_RACE_AND_SEX: u32 = 0x0060_3280;
const FIND_SUBSTRING: u32 = 0x0048_12f0;
const FIRST_TEXTURE: u32 = 0x0045_6510;
const FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;
const FIXED_STRING_DESTRUCT: u32 = 0x0043_81b0;
const FIX_PATH: u32 = 0x004a_fb00;
const FLOAT_ARGUMENT: u32 = 0x0101_2054;
const FLOAT_DECAL_1000: u32 = 0x0101_3974;
const FLOAT_DECAL_90: u32 = 0x0102_49d8;
const FLOAT_FAR_LIMIT: u32 = 0x0103_17c4;
const FLOAT_FUNCTION_A: u32 = 0x005b_9e80;
const FLOAT_FUNCTION_B: u32 = 0x005c_53d0;
const FLOAT_HALF: u32 = 0x0101_6248;
const FLOAT_MAX: u32 = 0x0040_4010;
const FLOAT_MINUS_ONE: u32 = 0x0101_2054;
const FLOAT_ROUND_RANGE: u32 = 0x0101_e570;
const FLOAT_TWO: u32 = 0x0101_62c0;
const TEXTURE_NODE_NAME: u32 = 0x0041_3f40;
const TEXTURE_MEMBER: u32 = 0x007d_6bb0;
const FORMAT_INTO_BUFFER: u32 = 0x0040_6d00;
const FORM_SLOT_48: u32 = 0x48;
const FORM_TYPE_CHECKED_METHOD: u32 = 0x004f_f0e0;
const FORM_TYPE_NAMES: u32 = 0x0118_7004;
const FOV_DEFAULT: u32 = 0x0102_f0f8;
const FOV_LIMIT: u32 = 0x0103_b1a4;
const FRAME_DATA_FLOAT: u32 = 0x0084_d030;
const PUSH_ACTOR_AWAY: u32 = 0x005f_5950;
const GENERAL_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const GENERAL_EXTRA_DATA_LIST: u32 = 0x005d_43c0;
const GENERAL_FORM_TYPE: u32 = 0x0040_1170;
const GENERAL_GET_BASE_FORM: u32 = 0x007a_f430;
const GENERAL_LIST_APPEND: u32 = 0x005a_e3d0;
const GENERAL_LIST_IS_EMPTY: u32 = 0x0082_56d0;
const GENERAL_LIST_NEXT: u32 = 0x0072_6070;
const GENERAL_NI_POINTER_GET: u32 = 0x0055_9450;
const GENERAL_V_FALSE: u32 = 0x0900_0002;
const GENERAL_V_KIND: u32 = 0x0900_0010;
const GENERAL_V_RECORD: u32 = 0x0900_0004;
const GENERAL_V_TRUE: u32 = 0x0900_0001;
const GET_BASE_FORM_OF_REFERENCE: u32 = 0x0041_81e0;
const GET_BOUND_SIZE: u32 = 0x0050_ebf0;
const GET_CALC_LEVEL: u32 = 0x0056_7e10;
const GET_CELL_NODE_FLAG: u32 = 0x0054_68f0;
const GET_CELL_OWNERSHIP_CONDITION: u32 = 0x005a_2ed0;
const GET_CONTAINER_CHANGES: u32 = 0x0041_8520;
const GET_CURRENT_NODE_INDEX: u32 = 0x0070_ec90;
const GET_D3D_FORMAT_STRING: u32 = 0x00e7_a9a0;
const GET_D3D_TEXTURE: u32 = 0x0059_bb30;
const GET_DEFAULT_OPEN_CONDITION: u32 = 0x005a_27e0;
const GET_ENABLE_STATE_PARENT: u32 = 0x0056_a9f0;
const GET_EXTRA_DATA_0X5E: u32 = 0x0042_e800;
const GET_FIELD_C0: u32 = 0x0040_30b0;
const GET_FORM_AS_BIPED_MODEL_LIST: u32 = 0x0047_5020;
const GET_FORM_AS_HEALTH_FORM: u32 = 0x0048_72e0;
const GET_INTERIOR_CELL: u32 = 0x005f_36f0;
const GET_INVENTORY_CHANGES: u32 = 0x004b_f220;
const GET_INVENTORY_COUNT: u32 = 0x0057_5590;
const GET_INVENTORY_ENTRY: u32 = 0x0057_54a0;
const GET_INVENTORY_ITEM: u32 = 0x004d_0650;
const GET_KNOCKBACK_SPEED: u32 = 0x0064_6580;
const GET_MODEL_CACHE: u32 = 0x0065_2110;
const GET_MODE_FOR_FORM: u32 = 0x0045_c6b0;
const GET_NAME_GUARDED: u32 = 0x0047_4cb0;
const GET_PACKAGE_EXTRA: u32 = 0x0041_cb10;
const GET_PACKAGE_SET_AS_CURRENT: u32 = 0x0088_1510;
const GET_PACKAGE_TYPE: u32 = 0x0041_ca90;
const GET_PROCESS_MODE: u32 = 0x0070_58c0;
const GET_PROPERTY: u32 = 0x00a5_9d30;
const GET_SHADER_PROPERTY_TYPE: u32 = 0x0044_1110;
const GET_TOPIC: u32 = 0x0061_a2d0;
const GET_WORLD_ROTATE: u32 = 0x006a_9540;
const GET_WORLD_TRANSLATE: u32 = 0x0043_c490;
const GLOBAL_VALUE_ADDRESS: u32 = 0x0040_8d60;
const GLOBAL_VALUE_SET: u32 = 0x004d_e2d0;
const HAS_EXTRA_FLAG_0X8: u32 = 0x0056_5090;
const HAS_FORM_FLAG_0X4000: u32 = 0x0040_77c0;
const HAS_FORM_FLAG_0X800: u32 = 0x0044_0da0;
const HUNDRED: u32 = 0x0101_7a40;
const INC_DISABLE_WARNING_COUNT: u32 = 0x0043_b2b0;
const INIT_FACEGEN_COORD: u32 = 0x0065_21f0;
const INTERFACE_IS_DEBUG_TEXT_VISIBLE: u32 = 0x0070_2fc0;
const REBUILD_INVENTORY_ENTRIES: u32 = 0x004d_1440;
const RESET_INVENTORY_CHANGES: u32 = 0x004d_17a0;
const INVENTORY_ENTRY_RELEASE: u32 = 0x0044_59e0;
const INVENTORY_REMOVE_ALL_OBJECTS_WORN: u32 = 0x004b_fe50;
const IO_MANAGER: u32 = 0x0120_2d98;
const IO_MANAGER_AFTER_MOVIE: u32 = 0x00c3_e340;
const IO_MANAGER_BEFORE_MOVIE: u32 = 0x00c3_e310;
const IS_POSITION_LOADED: u32 = 0x0045_1110;
const ITEM_CHANGE_GET_WORN: u32 = 0x004b_ddd0;
const LARGEST_FLOAT: u32 = 0x0103_9310;
const LIMB_RESTORE_AMOUNT: u32 = 0x0103_b2d0;
const LIST_COUNT: u32 = 0x005a_e380;
const LIST_DELETE: u32 = 0x0047_02f0;
const LIST_DESTRUCT: u32 = 0x0046_ffb0;
const LIST_FIRST_NODE: u32 = 0x0046_12e0;
const LIST_HEAD_CONSTRUCT: u32 = 0x0096_a2d0;
const LIST_OWNER: u32 = 0x011c_3f2c;
const LIST_POP_FRONT: u32 = 0x0063_f7b0;
const LOCALS_GET_VARIABLE: u32 = 0x005a_9140;
const LOCALS_IS_REFERENCE: u32 = 0x005a_9480;
const LOVE_TESTER_MENU_CREATE: u32 = 0x0079_15e0;
const LOVE_TESTER_MENU_CREATE_OV2: u32 = 0x0079_15f0;
const MAGIC_MODEL_HIT_EFFECT_CONSTRUCT: u32 = 0x0081_c720;
const MAGIC_SHADER_HIT_EFFECT_CONSTRUCT: u32 = 0x0081_f580;
const MASK_SET_HIGH_BITS: u32 = 0x0059_ce80;
const MASK_SET_LOW_BITS: u32 = 0x004a_39f0;
const MATRIX_ELEMENT: u32 = 0x004b_55c0;
const MEGABYTE: u32 = 0x0101_ece0;
const MEMSET: u32 = 0x00ec_61c0;
const MESSAGE_DURATION: u32 = 0x0101_62c0;
const MOBILE_OBJECT_GET_CHAR_CONTROLLER: u32 = 0x0093_06d0;
const MODEL_LOADER: u32 = 0x011c_3b3c;
const MODEL_LOADER_OUTPUT_MODEL_MAP: u32 = 0x0044_3270;
const MOVIE_PLAYER: u32 = 0x0126_fac4;
const MOVIE_PLAYER_PLAY: u32 = 0x00ec_2320;
const MSG_GET_DEFAULT_OPEN: u32 = 0x0103_b84c;
const MSG_IS_PLAYER_IN_REGION: u32 = 0x0103_babc;
const N045_ANGLE_CONSTANT: u32 = 0x0103_d24c;
const N045_ANGLE_FUNCTION: u32 = 0x0040_ebd0;
const N045_ANIMATION_DATA: u32 = 0x0066_29f0;
const N045_DATA_HANDLER: u32 = 0x011c_3f2c;
const N045_FADE_IN: u32 = 0x008b_cd20;
const N045_FIND_REFERENCE_FOR_3D: u32 = 0x0056_f930;
const N045_FLAGS_OF: u32 = 0x004a_3a20;
const N045_FORM_MODE_2: u32 = 0x011c_a280;
const N045_FORM_OTHER: u32 = 0x011c_a27c;
const N045_HEALTH_SCALE: u32 = 0x0101_7a40;
const N045_HEIGHT_DOWN: u32 = 0x0102_31d8;
const N045_HEIGHT_UP: u32 = 0x0102_f070;
const N045_INDEX_LIST_CONSTRUCT: u32 = 0x005e_05d0;
const N045_INDEX_LIST_DESTRUCT: u32 = 0x005e_0600;
const N045_LIST_ADD: u32 = 0x0041_e340;
const N045_MATRIX_GET_ROW: u32 = 0x005d_f560;
const N045_MATRIX_OF: u32 = 0x0046_1130;
const N045_MATRIX_SET_ROW: u32 = 0x005d_f510;
const N045_MATRIX_TIMES: u32 = 0x004b_4500;
const N045_MOBILE_931ED0: u32 = 0x0093_1ed0;
const N045_NAVMESH_NORMAL: u32 = 0x006d_9100;
const N045_NEXT_PICK_ID: u32 = 0x005d_be10;
const N045_OBJECT_OF: u32 = 0x004a_3a40;
const N045_OBJECT_TEST: u32 = 0x005d_be40;
const N045_PATHING_LOCATION: u32 = 0x006d_cd70;
const N045_PATHING_LOCATION_DESTRUCT: u32 = 0x004f_f7e0;
const N045_PICK_DATA_CONSTRUCT: u32 = 0x004a_3c20;
const N045_PICK_NORMAL: u32 = 0x0045_8620;
const N045_PICK_POINT: u32 = 0x005d_be60;
const N045_PICK_RESULT_OBJECT: u32 = 0x005c_53f0;
const N045_PICK_SET_END: u32 = 0x004a_3eb0;
const N045_PICK_SET_FILTER: u32 = 0x004a_3f70;
const N045_PICK_SET_START: u32 = 0x004a_3da0;
const N045_PLACE_REFERENCE: u32 = 0x0046_98a0;
const N045_PLAYER: u32 = 0x011d_ea3c;
const N045_PLAYER_POINT: u32 = 0x005d_f5b0;
const N045_POINT_PLUS: u32 = 0x0043_9e90;
const N045_REFERENCE_FLAG_564C60: u32 = 0x0056_4c60;
const N045_REFERENCE_FLAG_56C780: u32 = 0x0056_c780;
const N045_RESULT_TEST: u32 = 0x0056_09f0;
const N045_ROTATION_TO_VECTOR: u32 = 0x00c4_b8a0;
const N045_SET_MULTI_LAYER_COLLISION: u32 = 0x00c8_2870;
const N045_SET_REF_PERSISTS: u32 = 0x0056_5480;
const N045_SET_SCALE_LIKE: u32 = 0x0056_8bd0;
const N045_SINGLETON_45C670: u32 = 0x0045_c670;
const N045_TES: u32 = 0x011d_ea10;
const N045_TES_PICK: u32 = 0x0045_8420;
const N045_TO_EULER_ANGLES: u32 = 0x00a5_92c0;
const N045_WORLD_SPACE: u32 = 0x0057_5d70;
const NAME_SLOT: u32 = 0x130;
const NAME_TEXT: u32 = 0x0043_b1b0;
const NI_DYNAMIC_CAST: u32 = 0x0065_3270;
const NI_POINTER_ASSIGN: u32 = 0x006e_5cc0;
const NI_POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const NI_POINTER_DESTRUCT: u32 = 0x0045_cec0;
const NI_POINTER_SET: u32 = 0x0066_b0d0;
const NODE_ACTOR: u32 = 0x0103_b178;
const NODE_DYNAMIC: u32 = 0x0103_b160;
const NODE_LAND: u32 = 0x0103_b168;
const NODE_MARKER: u32 = 0x0103_b170;
const NODE_MULTI_BOUND: u32 = 0x0103_b154;
const NODE_SET_ORIENTATION: u32 = 0x0043_fa80;
const NODE_STATIC: u32 = 0x0102_9520;
const NODE_UPDATE: u32 = 0x00a5_9c60;
const NODE_WATER: u32 = 0x0103_31a8;
const NOOP_TWO_WORDS: u32 = 0x008d_0600;
const NPC_COORDS: u32 = 0x0060_1800;
const NPC_GET_FIELD_0X130: u32 = 0x0050_2430;
const NPC_INIT_DEFAULT_WORN: u32 = 0x0060_47c0;
const NPC_SET_FIELD_0X130: u32 = 0x0060_1c70;
const OBJECTIVE_ABOVE_ONE: u32 = 0x005a_5dc0;
const OBJECTIVE_BIT_0: u32 = 0x005a_5e70;
const OPEN_CHARGEN_MENU: u32 = 0x0070_62a0;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const PACKAGE_GET_LOCATION: u32 = 0x0055_b980;
const PACKAGE_LOCATION_SET_CELL: u32 = 0x0067_f410;
const PACKAGE_LOCATION_SET_REFERENCE: u32 = 0x0067_f3c0;
const PACKAGE_NAME_SLOT: u32 = 0x130;
const PACKAGE_SET_BYTE_80: u32 = 0x005d_0b80;
const PARTICLE_EFFECT_SET_NAME: u32 = 0x0068_9920;
const PATH_ARMOR: u32 = 0x0103_9624;
const PATH_CHARACTERS: u32 = 0x0103_9608;
const PATH_CREATURES: u32 = 0x0103_9618;
const PATH_DECALS: u32 = 0x0103_95e0;
const PATH_EFFECTS: u32 = 0x0103_95a0;
const PATH_FONTS: u32 = 0x0103_95c0;
const PATH_GORE: u32 = 0x0103_9598;
const PATH_INTERFACE: u32 = 0x0103_95b4;
const PATH_LOD: u32 = 0x0103_957c;
const PATH_PIPBOY: u32 = 0x0103_95f8;
const PATH_PROJECTILES: u32 = 0x0103_95d0;
const PATH_SKY: u32 = 0x0103_9588;
const PATH_WATER: u32 = 0x0103_9570;
const PATH_WEAPONS: u32 = 0x0103_95ec;
const PICK_HEIGHT: u32 = 0x0102_40c0;
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_ADD_CARD: u32 = 0x0096_9bc0;
const PLAYER_ADD_NOTE: u32 = 0x0096_6a70;
const PLAYER_CHARACTER_PROGRESSION: u32 = 0x0046_4e10;
const PLAYER_HAS_TEAMMATE: u32 = 0x0096_2720;
const PLAYER_REFRACTION: u32 = 0x0107_a214;
const PLAYER_REGION_LIST: u32 = 0x004f_2770;
const PLAYER_SET_ACTOR_BASE_VALUE: u32 = 0x0093_a7c0;
const PLAYER_TEAMMATE_COUNT: u32 = 0x0096_2620;
const PLAYER_UPDATE_3D: u32 = 0x0095_0030;
const POINT3_ADD_ASSIGN: u32 = 0x0063_c8a0;
const POINT3_CONSTRUCT: u32 = 0x0041_6870;
const POINT3_DEFAULT_CONSTRUCT: u32 = 0x0068_15c0;
const POINT3_DIFFERENCE: u32 = 0x0043_9ef0;
const POINT3_SCALE: u32 = 0x0043_9180;
const POINT3_SCALED: u32 = 0x0045_bb20;
const POINT3_SUBTRACT_ASSIGN: u32 = 0x0045_78c0;
const POINT3_UNITIZE: u32 = 0x004a_0c10;
const PROCESS_FIELD_28: u32 = 0x0045_cd60;
const PROCESS_GET_LIST_SLOT: u32 = 0x148;
const PROCESS_GET_TARGET_SLOT: u32 = 0x128;
const PROCESS_LISTS_ACTOR: u32 = 0x0096_8670;
const PROCESS_LISTS_ADD_TEMP_EFFECT: u32 = 0x0097_3fd0;
const PROCESS_LISTS_COUNT: u32 = 0x005b_e5c0;
const PROCESS_LISTS_FINISH_MAGIC_SHADER: u32 = 0x0097_4a50;
const PROCESS_LISTS_VISIT: u32 = 0x0096_bbc0;
const PROCESS_SET_STAGE_SLOT: u32 = 0x284;
const PROCESS_SLOT_418: u32 = 0x418;
const PROPERTY_SET_TEXTURE: u32 = 0x0043_8230;
const PROPERTY_TYPE_SHADE: u32 = 0x0043_8220;
const QUEST_ACTOR_BASE_DATA_SET_LEVEL: u32 = 0x0047_dfe0;
const QUEST_CURRENT_STAGE: u32 = 0x0060_d700;
const QUEST_FIND_OBJECTIVE: u32 = 0x0060_c8e0;
const QUEST_FLAG_2: u32 = 0x0059_e400;
const QUEST_GET_PARENT_CELL: u32 = 0x008d_6f30;
const QUEST_IS_RUNNING: u32 = 0x0045_5620;
const QUEST_NAME_SLOT: u32 = 0x138;
const QUEST_PARSE_PARAMETERS: u32 = 0x005a_ccb0;
const QUEST_PLAYER: u32 = 0x011d_ea3c;
const QUEST_PUT_NUMERIC_ID_IN_DOUBLE: u32 = 0x005a_cc70;
const QUEST_RTTI_TES_BOUND_OBJECT: u32 = 0x0118_3108;
const QUEST_RTTI_TES_NPC: u32 = 0x0118_3a1c;
const QUEST_TARGET_SET_STATE: u32 = 0x005e_c5d0;
const QUEST_TLS_ECHO: u32 = 0x268;
const QUEST_V_FALSE: u32 = 0x0900_0002;
const QUEST_V_POSITION: u32 = 0x0900_0005;
const QUEST_V_TRUE: u32 = 0x0900_0001;
const RANDOM_ANGLE_FROM: u32 = 0x004d_ff60;
const RANDOM_OBJECT: u32 = 0x0047_6c00;
const REFERENCE_CLEAR_ACTION_BITS: u32 = 0x0057_2db0;
const REFERENCE_GET_BYTE_81: u32 = 0x0057_4900;
const REFERENCE_GET_EXTRA_DATA: u32 = 0x0052_7080;
const REFERENCE_GET_FIELD_6C: u32 = 0x005e_3fa0;
const REFERENCE_GET_ORIENTATION: u32 = 0x0056_fa00;
const REFERENCE_GET_ROTATION: u32 = 0x0043_0830;
const REFERENCE_HAS_CONTAINER: u32 = 0x0055_d310;
const REFERENCE_SET_ACTION_BITS: u32 = 0x0057_2d50;
const REFERENCE_SET_ANGLE_X: u32 = 0x0057_5770;
const REFERENCE_SET_ANGLE_Y: u32 = 0x0057_57a0;
const REFERENCE_SET_ANGLE_Z: u32 = 0x0057_57d0;
const REFERENCE_SLOT_1D0: u32 = 0x1d0;
const REFERENCE_TEST_ACTION_BITS: u32 = 0x0057_2d30;
const REFRACTION_LIMIT: u32 = 0x0101_7b78;
const REFRESH_MENUS: u32 = 0x0070_4af0;
const REFRESH_PATH_NODES: u32 = 0x004e_6370;
const REFR_GET_VECTOR_SLOT: u32 = 0x1f4;
const REFR_IS_ACTOR_SLOT: u32 = 0x100;
const REMOVE_DELAYED_SCRIPT_ACTION_REFERENCE: u32 = 0x005a_a5d0;
const REMOVE_LAST_FINISHED_SEQUENCE: u32 = 0x0042_2920;
const REMOVE_SAVED_ANIMATION: u32 = 0x0042_2aa0;
const RESET_PLAYER_GREET_FLAG: u32 = 0x0095_3ce0;
const RESTORE_ACTOR_VALUE: u32 = 0x0088_b740;
const RING_ANGLE_STEP: u32 = 0x0103_b100;
const RING_RADIUS: u32 = 0x0101_6410;
const RING_Y: u32 = 0x004e_44b0;
const ROLL_LEVELED_LIST: u32 = 0x0048_7f70;
const RTTI_FLEE_PACKAGE: u32 = 0x0118_c6f4;
const RTTI_NI_SHADE_PROPERTY: u32 = 0x011f_5ae0;
const RTTI_TES_ACTOR_BASE: u32 = 0x0118_46e8;
const RTTI_TES_NPC: u32 = 0x0118_3a1c;
const SAVE_GAME: u32 = 0x0085_03b0;
const SAVE_GAME_WITH_FLAG: u32 = 0x0085_0760;
const SAVE_LOAD_GAME: u32 = 0x011d_df38;
const SAVE_LOAD_GET_CHANGE: u32 = 0x0084_a6d0;
const SAVE_LOAD_MANAGER: u32 = 0x011d_e134;
const SCOPE_GUARD_CONSTRUCT: u32 = 0x0040_4eb0;
const SCOPE_GUARD_DESTRUCT: u32 = 0x0040_4ee0;
const SCRIPT_VARIABLE_LIST: u32 = 0x005d_43e0;
const SECURITRON_FACE_APPLY_FACE: u32 = 0x0043_7f90;
const SECURITRON_FACE_CONSTRUCT: u32 = 0x0042_ccc0;
const SECURITRON_FACE_SET_MOOD: u32 = 0x0043_8280;
const SECURITRON_FACE_SET_PERSONALITY: u32 = 0x0043_8260;
const SETTING_VALUE_ADDRESS: u32 = 0x0043_d4d0;
const SET_CAMERA_FOV: u32 = 0x00c5_2020;
const SET_EXTRA_FLAG_0X8: u32 = 0x0056_50d0;
const SET_OPEN_STATE: u32 = 0x0047_aec0;
const SET_PACKAGE_FLAG: u32 = 0x0067_4f30;
const SET_PROCESS_MODE: u32 = 0x0070_5b10;
const SET_SHADER_FOV: u32 = 0x00b5_4000;
const SET_WATER_FOV: u32 = 0x004e_d780;
const SEX_NAMES: u32 = 0x0119_9e8c;
const SHOW_MESSAGE: u32 = 0x0070_52f0;
const SPECIAL_BOOK_MENU_CREATE: u32 = 0x007c_5fb0;
const SPECIAL_BOOK_MENU_CREATE_OV2: u32 = 0x007c_5fc0;
const STORE_BYTE: u32 = 0x0062_2570;
const STRCPY_S: u32 = 0x0040_6d30;
const STRING_ASSIGN: u32 = 0x0043_8390;
const STRING_COMPARE: u32 = 0x00ec_6da0;
const STRING_COMPARE_NO_CASE: u32 = 0x0040_4dc0;
const STRING_LENGTH: u32 = 0x0040_48e0;
const STRING_LENGTH_AT_4: u32 = 0x0048_cee0;
const STRING_SET_TEXT: u32 = 0x0048_9100;
const STRING_TEXT_OR_EMPTY: u32 = 0x0040_8da0;
const SWAP_PLATFORM_LANGUAGE_TEXTURE_PATH: u32 = 0x004b_7240;
const TALKING_ACTIVATOR_GET_SPEAKER: u32 = 0x0051_6bf0;
const TES: u32 = 0x011d_ea10;
const TES_CONTAINER_CONSTRUCT: u32 = 0x0048_1610;
const TES_CONTAINER_DESTRUCT: u32 = 0x0048_1680;
const TES_GET_WORLD_SPACE: u32 = 0x004f_d3e0;
const TES_IS_CELL_LOADED: u32 = 0x0045_11e0;
const TES_NPC_INIT_VALUES: u32 = 0x0060_3be0;
const TES_SINGLETON: u32 = 0x011d_ea10;
const TEXTURE_IS_SOURCE: u32 = 0x0043_b300;
const TEXTURE_KIND: u32 = 0x0043_c430;
const TEXT_CULLED: u32 = 0x0103_b140;
const TEXT_DISPLAYED: u32 = 0x0103_b148;
const TEXT_MS: u32 = 0x0103_b108;
const TEXT_OFF: u32 = 0x0103_99b8;
const TEXT_ON: u32 = 0x0103_99bc;
const TEXT_WORN: u32 = 0x0103_cc54;
const TLS_ECHO: u32 = 0x268;
const UTILITY_ARRAY_ELEMENT_ADDRESS: u32 = 0x0087_7a30;
const UTILITY_CONSOLE_PRINT: u32 = 0x0070_3c00;
const UTILITY_GET_FORM_ID: u32 = 0x0084_e3a0;
const UTILITY_LOG_STUB: u32 = 0x005b_5e40;
const UTILITY_OPERATOR_NEW: u32 = 0x0040_1000;
const UTILITY_PLAYER: u32 = 0x011d_ea3c;
const UTILITY_RTTI_TES_BOUND_OBJECT: u32 = 0x0118_3108;
const UTILITY_RTTI_TES_NPC: u32 = 0x0118_3a1c;
const UTILITY_VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
const UTILITY_V_FALSE: u32 = 0x0900_0003;
const UTILITY_V_NAME: u32 = 0x0900_0001;
const UTILITY_V_PROCESS: u32 = 0x0900_0006;
const UTILITY_V_RECORD: u32 = 0x0900_0010;
const UTILITY_V_TRUE: u32 = 0x0900_0002;
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x0040_1050;
const VECTOR_DESTRUCTOR_ITERATOR: u32 = 0x00ec_5fce;
const V_ACTOR_RECORD: u32 = 0x0900_002c;
const V_ATTRIBUTE: u32 = 0x0900_0032;
const V_CONTROLLER: u32 = 0x0900_0023;
const V_FALSE: u32 = 0x0900_0020;
const V_FIND_NODE: u32 = 0x0900_0025;
const V_FLOAT: u32 = 0x0900_0010;
const V_GET_3D: u32 = 0x0900_0022;
const V_HIT_DESTROY: u32 = 0x0900_0035;
const V_HIT_FAILED: u32 = 0x0900_0034;
const V_HIT_INITIALISED: u32 = 0x0900_0033;
const V_IS_ACTOR: u32 = 0x0900_0002;
const V_KIND: u32 = 0x0900_0010;
const V_MODEL_PATH: u32 = 0x0900_0036;
const V_NAME: u32 = 0x0900_0001;
const V_NAME_SLOT: u32 = 0x0900_0024;
const V_NINE: u32 = 0x0900_0003;
const V_NODE: u32 = 0x0900_0006;
const V_NONZERO: u32 = 0x0900_0030;
const V_NOT_ACTOR: u32 = 0x0900_0020;
const V_OWNER_FIRST: u32 = 0x0900_0020;
const V_OWNER_SECOND: u32 = 0x0900_0021;
const V_PACKAGE_TARGET: u32 = 0x0900_002a;
const V_PATH: u32 = 0x0900_0001;
const V_PERK_HELD: u32 = 0x0900_0004;
const V_PERK_NOT_HELD: u32 = 0x0900_0005;
const V_POSITION: u32 = 0x0900_0037;
const V_PROCESS: u32 = 0x0900_0027;
const V_PROCESS_B: u32 = 0x0900_0028;
const V_PROCESS_C: u32 = 0x0900_0029;
const V_PROCESS_LIST: u32 = 0x0900_0027;
const V_PROCESS_PACKAGE: u32 = 0x0900_002b;
const V_PROCESS_PUSH: u32 = 0x0900_0026;
const V_PROXY_SLOT: u32 = 0x0900_0005;
const V_QUEST_NAME: u32 = 0x0900_002a;
const V_RANK: u32 = 0x0900_0006;
const V_RECORD: u32 = 0x0900_0004;
const V_RECORD_A: u32 = 0x0900_0023;
const V_RECORD_B: u32 = 0x0900_0024;
const V_SET_RANK: u32 = 0x0900_0007;
const V_SET_TEXTURE: u32 = 0x0900_0026;
const V_SLOT: u32 = 0x0900_0003;
const V_SLOT_434: u32 = 0x0900_0028;
const V_SLOT_49C: u32 = 0x0900_0008;
const V_STAGE: u32 = 0x0900_0002;
const V_TARGET: u32 = 0x0900_0003;
const V_TRUE: u32 = 0x0900_0021;
const V_VECTOR: u32 = 0x0900_0025;
const V_WORD: u32 = 0x0900_0011;
const WEARING_OBJECT: u32 = 0x004b_fda0;
const WORLD_ACTOR_SLOT_434: u32 = 0x434;
const WORLD_EMPTY_STRING: u32 = 0x0101_1584;
const WORLD_GET_FULL_NAME: u32 = 0x0048_2720;
const WORLD_GET_PROCESS: u32 = 0x008d_8520;
const WORLD_GET_REFERENCE_NAME: u32 = 0x0055_d520;
const WORLD_ITEM_CHANGE_GET_ITEM_HEALTH: u32 = 0x004b_cdb0;
const WORLD_PLAYER: u32 = 0x011d_ea3c;
const WORLD_STRING_COPY: u32 = 0x0040_46f0;
const WORLD_STRING_LENGTH: u32 = 0x00ec_6130;
const WORLD_TLS_ECHO: u32 = 0x268;
const WORLD_V_TARGET: u32 = 0x0900_0004;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const ZERO_FILL: u32 = 0x0040_3d30;
const EXECUTE_CALLS: &[u32] = &[
    N045_ROTATION_TO_VECTOR,
    0x0043_fa80,
    0x004a_3f70,
    0x004b_ddd0,
    0x0060_3790,
    0x0061_a2d0,
    0x0040_1000,
    0x0040_1050,
    0x0040_1170,
    0x0040_30b0,
    0x0040_37b0,
    0x0040_37d0,
    0x0040_3d30,
    0x0040_3df0,
    0x0040_3e20,
    0x0040_46f0,
    0x0040_48e0,
    0x0040_4eb0,
    0x0040_4ee0,
    0x0040_6d00,
    0x0040_6d30,
    0x0040_77c0,
    0x0040_8d60,
    0x0040_8da0,
    0x0040_ebd0,
    0x0040_fbe0,
    0x0040_ff60,
    0x0041_0360,
    0x0041_3f40,
    0x0041_6870,
    0x0041_81e0,
    0x0041_8520,
    0x0041_8ab0,
    0x0041_ab70,
    0x0041_ca90,
    0x0041_cb10,
    0x0041_e340,
    0x0042_2920,
    0x0042_2aa0,
    0x0042_ccc0,
    0x0042_e760,
    0x0042_e800,
    0x0043_0830,
    0x0043_7bd0,
    0x0043_8170,
    0x0043_81b0,
    0x0043_8220,
    0x0043_8230,
    0x0043_8260,
    0x0043_8280,
    0x0043_8390,
    0x0043_9180,
    0x0043_9e90,
    0x0043_9ef0,
    0x0043_b1b0,
    0x0043_b230,
    0x0043_b2b0,
    0x0043_b300,
    0x0043_c430,
    0x0043_c490,
    0x0043_d410,
    0x0043_d4d0,
    0x0044_0da0,
    0x0044_1110,
    0x0044_59e0,
    0x0044_ddc0,
    0x0045_1110,
    0x0045_11e0,
    0x0045_3a70,
    0x0045_5600,
    0x0045_5620,
    0x0045_6510,
    0x0045_68c0,
    0x0045_6d00,
    0x0045_78c0,
    0x0045_8420,
    0x0045_8620,
    0x0045_bb20,
    0x0045_c670,
    0x0045_c6b0,
    0x0045_cd60,
    0x0045_cec0,
    0x0046_1130,
    0x0046_4e10,
    0x0047_5020,
    0x0047_dd50,
    0x0047_de40,
    0x0047_de70,
    0x0047_ded0,
    0x0047_dfe0,
    0x0048_12f0,
    0x0048_1610,
    0x0048_1680,
    0x0048_2720,
    0x0048_7f70,
    0x0048_9100,
    0x0048_cee0,
    0x004a_0c10,
    0x004a_39f0,
    0x004a_3a20,
    0x004a_3a40,
    0x004a_c110,
    0x004a_fb00,
    0x004b_4500,
    0x004d_e2d0,
    0x004e_2190,
    0x004e_d780,
    0x004f_2770,
    0x004f_b070,
    0x004f_d3e0,
    0x004f_f7e0,
    0x0050_0940,
    0x0050_2430,
    0x0050_ebf0,
    0x0051_6bf0,
    0x0052_7080,
    0x0054_6bf0,
    0x0055_9450,
    0x0055_b980,
    0x0055_d310,
    0x0056_09f0,
    0x0056_4c60,
    0x0056_5090,
    0x0056_50d0,
    0x0056_5480,
    0x0056_7e10,
    0x0056_a9f0,
    0x0056_c780,
    0x0056_f930,
    0x0056_fa00,
    0x0057_2d30,
    0x0057_2db0,
    0x0059_ce80,
    0x0059_e400,
    0x005a_2ed0,
    0x005a_5dc0,
    0x005a_5e70,
    0x005a_a500,
    0x005a_a580,
    0x005a_a5d0,
    0x005a_cc70,
    0x005a_ccb0,
    0x005b_5e40,
    0x005b_92e0,
    0x005b_9e80,
    0x005b_a8d0,
    0x005b_b4d0,
    0x005b_e5c0,
    0x005c_4b30,
    0x005c_53d0,
    0x005c_53f0,
    0x005c_5420,
    0x005c_59c0,
    0x005c_59e0,
    0x005c_6b40,
    0x005d_0b80,
    0x005d_1070,
    0x005d_1260,
    0x005d_14d0,
    0x005d_1530,
    0x005d_1590,
    0x005d_1720,
    0x005d_1740,
    0x005d_43c0,
    0x005d_4ee0,
    0x005d_5120,
    0x005d_8af0,
    0x005d_9f70,
    0x005d_9f90,
    0x005d_9fb0,
    0x005d_b4c0,
    0x005d_be10,
    0x005d_be40,
    0x005d_f5b0,
    0x005e_0560,
    0x005e_0590,
    0x005e_05b0,
    0x005e_05d0,
    0x005e_0600,
    0x005e_3fa0,
    0x005e_c5d0,
    0x005f_0cc0,
    0x005f_36f0,
    0x0060_1800,
    0x0060_1c70,
    0x0060_c8e0,
    0x0060_d700,
    0x0063_3c90,
    0x0063_c8a0,
    0x0064_fe80,
    0x0065_2110,
    0x0065_21f0,
    0x0065_2440,
    0x0065_2470,
    0x0065_29a0,
    0x0065_2af0,
    0x0065_2e00,
    0x0065_3000,
    0x0065_3270,
    0x0066_29f0,
    0x0066_b0d0,
    0x0067_4f30,
    0x0067_f3c0,
    0x0067_f410,
    0x0068_15c0,
    0x006a_9540,
    0x006d_9100,
    0x006e_5cc0,
    0x0070_2fc0,
    0x0070_3c00,
    0x0070_4af0,
    0x0070_4f80,
    0x0070_52f0,
    0x0070_58c0,
    0x0070_5b10,
    0x0070_62a0,
    0x0070_ec90,
    0x0072_6070,
    0x0074_1060,
    0x0076_4290,
    0x0079_15e0,
    0x007a_f430,
    0x007c_5fb0,
    0x007c_5fc0,
    0x007d_6bb0,
    0x0080_2a00,
    0x0082_56d0,
    0x0084_a6d0,
    0x0084_e3a0,
    0x0085_03b0,
    0x0085_0760,
    0x0085_2080,
    0x0086_f840,
    0x0087_7a30,
    0x0087_f4c0,
    0x0087_faa0,
    0x0088_1510,
    0x0088_b740,
    0x0088_c650,
    0x0088_c790,
    0x008a_ce10,
    0x008b_bf40,
    0x008b_c9d0,
    0x008b_cd20,
    0x008c_71b0,
    0x008d_0600,
    0x008d_3fa0,
    0x008d_6f30,
    0x008d_8520,
    0x0093_06d0,
    0x0093_1ed0,
    0x0095_0030,
    0x0095_3ce0,
    0x0096_6a70,
    0x0096_8670,
    0x0096_9bc0,
    0x0096_a2d0,
    0x0096_bbc0,
    0x0097_3fd0,
    0x0097_4a50,
    0x0099_0890,
    0x00a5_9c60,
    0x00a5_9d30,
    0x00aa_13e0,
    0x00ad_7230,
    0x00af_f240,
    0x00af_f950,
    0x00af_fd10,
    0x00b0_0260,
    0x00b5_4000,
    0x00c5_2020,
    0x00c7_0830,
    0x00c8_2870,
    0x00ec_43fb,
    0x00ec_5fce,
    0x00ec_6130,
    0x00ec_61c0,
    0x00ec_6da0,
];

thread_local! {
    static NO_RESET_SEEN: RefCell<Vec<Vec<u32>>> = const { RefCell::new(Vec::new()) };
    static NO_RESET_ANSWER: Cell<Option<u32>> = const { Cell::new(None) };
    static COMBAT_MODES: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
}
type Created = std::rc::Rc<std::cell::RefCell<Vec<(u32, [f32; 3], [f32; 3])>>>;
type SavedCalls = std::rc::Rc<std::cell::RefCell<Vec<(Vec<u32>, Vec<u8>)>>>;
struct SwapSetup {
    reference: u32,
}
struct Blend {
    actor: u32,
    source: u32,
    actor_npc: u32,
    slot: u32,
}
fn perk_with_max_rank(e: &mut Engine, max_rank: u8) -> u32 {
    let perk = e.mem.alloc(0x100);
    e.mem.set_u8(perk + 0x3a, max_rank);
    perk
}

fn object(e: &mut Engine) -> u32 {
    object_with(e, &[])
}

fn object_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x800);
    for (offset, function) in slots {
        e.mem.set_u32(vtable + offset, *function);
    }
    let object = e.mem.alloc(0x800);
    e.mem.set_u32(object, vtable);
    object
}

fn hit_effect(e: &mut Engine, initialise: u32) -> u32 {
    object_with(e, &[(0xc4, initialise), (0, V_HIT_DESTROY)])
}

fn dialog_engine_c(e: &mut Engine) {
    dialog_engine_b(e);
    for page in [
        0x0101_1000,
        0x0101_6000,
        0x0102_0000,
        0x0103_9000,
        0x0119_7000,
        0x0119_9000,
        0x011a_3000,
        0x011d_3000,
    ] {
        e.map(page, 0x1000);
    }
    e.set_global(FADE_PER_UNIT, 0.1f32 as f64);
    e.set_global(LARGEST_FLOAT, f32::MAX);
    e.set_global(FLOAT_TWO, 2.0f32);
    e.set_global(FLOAT_HALF, 0.5f32);
    e.set_global(DIALOG_DOUBLE_TWO, 2.0f64);
    e.set_global(DOUBLE_HALF, 0.5f64);
    e.register_double(UTILITY_GET_FORM_ID, |e, a| e.mem.u32(a[0] + 0xc).into_ret());
    e.register_double(WORLD_GET_REFERENCE_NAME, |_, a| (a[0] + 2).into_ret());
    dialog_accept(e, &[UTILITY_LOG_STUB]);
}

fn dialog_accept(e: &mut Engine, addrs: &[u32]) {
    for addr in addrs {
        e.register_double(*addr, |_, _| Ret::default());
    }
}

fn dialog_engine_b(e: &mut Engine) {
    dialog_engine(e);
    for page in [
        0x0101_3000,
        0x0101_e000,
        0x0101_f000,
        0x0102_3000,
        0x0102_4000,
        0x0103_1000,
        0x0118_c000,
        0x011a_9000,
        0x011a_d000,
        0x011c_a000,
        0x011d_b000,
        0x011f_4000,
        0x011f_6000,
        0x011f_9000,
        0x011f_a000,
    ] {
        e.map(page, 0x1000);
    }
    e.set_global(DOUBLE_FAR_LIMIT, 163840.0f64);
    e.set_global(FLOAT_FAR_LIMIT, 163840.0f32);
    e.set_global(DOUBLE_256, 256.0f64);
    e.set_global(
        DOUBLE_RADIANS_PER_DEGREE,
        f64::from_bits(0x3f91_df46_a000_0000),
    );
    e.set_global(DOUBLE_TWO_PI, f64::from_bits(0x4019_21fb_6000_0000));
    e.set_global(FLOAT_ROUND_RANGE, 4.0f32);
    e.set_global(FLOAT_DECAL_1000, 1000.0f32);
    e.set_global(FLOAT_DECAL_90, 90.0f32);
}

fn dialog_engine(e: &mut Engine) {
    for page in [
        0x0101_2000,
        0x0102_1000,
        0x0103_a000,
        0x011c_3000,
        0x011c_6000,
        0x011c_9000,
        0x011d_0000,
        0x011d_6000,
        0x011d_7000,
        0x011d_e000,
        0x011e_0000,
        0x011f_1000,
        0x011f_3000,
    ] {
        e.map(page, 0x1000);
    }
    e.map(0x0118_e000, 0xa000);
    e.register_double(DIALOG_V_TRUE, |_, _| true.into_ret());
    e.register_double(DIALOG_V_FALSE, |_, _| false.into_ret());
    e.register_double(DIALOG_V_RECORD, |_, _| Ret::default());
    for k in 0..32u32 {
        e.register_double(V_FLOAT + k, move |_, _| (k as f32 + 0.5).into_ret());
    }
    e.register_double(UTILITY_CONSOLE_PRINT, |_, _| Ret::default());

    e.register_double(GENERAL_DYNAMIC_CAST, |e, a| {
        let actor = if a[0] != 0 && e.mem.u8(a[0] + 0x50) != 0 {
            a[0]
        } else {
            0
        };
        actor.into_ret()
    });

    e.register_double(ACTOR_VALUE_HAS_FLAG, |_, a| {
        let flags = match a[0] {
            5 => 0x4000,
            6 => 0x200,
            7 => 0x80,
            _ => 0,
        };
        (flags & a[1] != 0).into_ret()
    });
    e.register_double(ACTOR_VALUE_SCRIPT_NAME, |_, a| {
        (0x0a00_0000 + a[0]).into_ret()
    });
    e.register_double(ABSOLUTE_VALUE, |_, a| f32::from_bits(a[0]).abs().into_ret());
    e.register_double(DIALOG_FTOL, |_, a| {
        let value = f64::from_bits(a[0] as u64 | (a[1] as u64) << 32);
        (value as i32).into_ret()
    });

    e.register_double(SETTING_VALUE_ADDRESS, |_, a| (a[0] + 4).into_ret());
    e.register_double(UTILITY_OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
}

fn extra_data_engine(e: &mut Engine, answer: u32, extra_present: bool) -> u32 {
    quest_engine(e);
    let reference = quest_object_with(e, &[(0x100, answer), (0x48, V_RECORD)]);
    e.register_double(GENERAL_EXTRA_DATA_LIST, |_, a| (a[0] + 0x44).into_ret());
    e.register_double(GET_BASE_FORM_OF_REFERENCE, |_, _| 0x9000u32.into_ret());
    accept(e, &[EXTRA_DATA_0X5E_UPDATE]);
    let present = std::rc::Rc::new(std::cell::Cell::new(extra_present));
    let for_add = present.clone();
    e.register_double(ADD_EXTRA_DATA_0X5E, move |_, _| {
        for_add.set(true);
        Ret::default()
    });
    e.register_double(GET_EXTRA_DATA_0X5E, move |_, _| {
        (if present.get() { 0xe000u32 } else { 0 }).into_ret()
    });
    reference
}

fn accept(e: &mut Engine, addrs: &[u32]) {
    for addr in addrs {
        e.register_double(*addr, |_, _| Ret::default());
    }
}

fn quest_engine(e: &mut Engine) {
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_6000,
        0x0101_e000,
        0x0102_4000,
        0x0102_f000,
        0x0103_9000,
        0x0103_b000,
        0x0118_7000,
        0x0119_9000,
        0x011c_3000,
        0x011d_e000,
        0x011f_9000,
    ] {
        e.map(page, 0x1000);
    }
    e.register_double(QUEST_V_TRUE, |_, _| true.into_ret());
    e.register_double(QUEST_V_FALSE, |_, _| false.into_ret());
    e.register_double(V_RECORD, |_, _| Ret::default());
    e.register_double(QUEST_V_POSITION, |_, a| (a[0] + 0x30).into_ret());
    e.register_double(V_NODE, |e, a| e.mem.u32(a[0] + 0x100).into_ret());
    for k in 0..16u32 {
        e.register_double(V_KIND + k, move |_, _| k.into_ret());
    }
    e.register_double(UTILITY_LOG_STUB, |_, _| 0u32.into_ret());
    e.register_double(UTILITY_CONSOLE_PRINT, |_, _| Ret::default());
    e.register_double(GENERAL_NI_POINTER_GET, |e, a| e.mem.u32(a[0]).into_ret());
    e.register_double(UTILITY_GET_FORM_ID, |e, a| e.mem.u32(a[0] + 0xc).into_ret());
    e.register_double(GENERAL_GET_BASE_FORM, |e, a| {
        e.mem.u32(a[0] + 0x20).into_ret()
    });
    e.register_double(GENERAL_FORM_TYPE, |e, a| {
        (e.mem.u8(a[0] + 4) as u32).into_ret()
    });
    e.register_double(HAS_FORM_FLAG_0X800, |e, a| {
        (e.mem.u32(a[0] + 8) & 0x800 != 0).into_ret()
    });
    e.register_double(HAS_FORM_FLAG_0X4000, |e, a| {
        (e.mem.u32(a[0] + 8) & 0x4000 != 0).into_ret()
    });
    e.register_double(ARRAY_AT_4, |_, a| (a[0] + 4).into_ret());
    e.register_double(FIELD_ADDRESS_18, |_, a| (a[0] + 0x18).into_ret());
}

fn quest_object_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x600);
    for (offset, function) in slots {
        e.mem.set_u32(vtable + offset, *function);
    }
    let object = e.mem.alloc(0x200);
    e.mem.set_u32(object, vtable);
    object
}

fn enable_engine(e: &mut Engine) {
    quest_engine(e);
    accept(
        e,
        &[
            N045_REFERENCE_FLAG_56C780,
            REMOVE_DELAYED_SCRIPT_ACTION_REFERENCE,
            ADD_PENDING_ENABLED_REFERENCE,
            ADD_PENDING_DISABLED_REFERENCE,
            SET_PROCESS_MODE,
            SET_EXTRA_FLAG_0X8,
        ],
    );
    e.register_double(GET_ENABLE_STATE_PARENT, |_, _| 0u32.into_ret());
    e.register_double(GET_NAME_GUARDED, |_, _| 0u32.into_ret());
    e.register_double(WORLD_GET_REFERENCE_NAME, |_, _| 0x7777u32.into_ret());
    e.register_double(GET_PROCESS_MODE, |e, a| e.mem.u32(a[0] + 0xc4).into_ret());
    e.register_double(GET_MODE_FOR_FORM, |_, a| (a[0] + 1).into_ret());
    e.register_double(HAS_EXTRA_FLAG_0X8, |_, _| false.into_ret());
}

fn utility_start_log(e: &mut Engine) {
    e.call_log = Some(vec![]);
}

fn command(e: &mut Engine, this_obj: u32) -> ScriptArgs {
    let result = e.mem.alloc(8);
    ScriptArgs {
        param_info: 1,
        script_data: 2,
        this_obj: Ptr::new(this_obj),
        containing_obj: Ptr::NULL,
        script_obj: Ptr::new(5),
        event_list: 6,
        result: Ptr::new(result),
        opcode_offset: 8,
    }
}

fn magic_scene(e: &mut Engine, loaded: bool) -> u32 {
    e.register_double(QUEST_GET_PARENT_CELL, |_, _| 0xcc00u32.into_ret());
    e.set_global(TES_SINGLETON, 0x7100u32);
    e.set_global(FLOAT_ARGUMENT, 2.5f32);
    e.register_double(TES_IS_CELL_LOADED, move |_, _| loaded.into_ret());
    e.register_double(PROCESS_LISTS_ADD_TEMP_EFFECT, |_, _| Ret::default());
    e.register_double(ALLOCATE, |_, a| (0x9000 + a[0]).into_ret());
    set_player(e)
}

fn set_player(e: &mut Engine) -> u32 {
    let existing: u32 = e.global(PLAYER);
    if existing != 0 {
        return existing;
    }
    let player = object(e);
    e.set_global(PLAYER, player);
    player
}

fn command_with_script(e: &mut Engine, this_obj: u32, script: u32) -> ScriptArgs {
    let mut a = command(e, this_obj);
    a.script_obj = Ptr::new(script);
    a
}

fn menu_reference(e: &mut Engine, mobile: bool, actor: bool) -> u32 {
    object_with(
        e,
        &[
            (0xfc, if mobile { V_TRUE } else { V_FALSE }),
            (0x100, if actor { V_TRUE } else { V_FALSE }),
        ],
    )
}

fn utility_object_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x800);
    for (offset, function) in slots {
        e.mem.set_u32(vtable + offset, *function);
    }
    let utility_object = e.mem.alloc(0x800);
    e.mem.set_u32(utility_object, vtable);
    utility_object
}

fn camera_engine(e: &mut Engine) {
    quest_engine(e);
    e.set_global(FOV_LIMIT, 160.0f32);
    e.set_global(FOV_DEFAULT, 75.0f32);
    e.set_global(ZERO_DOUBLE, 0.0f64);
    e.register_double(N045_ANGLE_FUNCTION, |_, a| {
        f32::from_bits(a[0]).min(f32::from_bits(a[1])).into_ret()
    });
    e.register_double(N045_SINGLETON_45C670, |_, _| 0x5c3eu32.into_ret());
    accept(e, &[SET_CAMERA_FOV, SET_SHADER_FOV, SET_WATER_FOV]);
}

fn life_state_doubles(e: &mut Engine) -> u32 {
    e.register_double(ACTOR_SET_LIFE_STATE_3, |_, _| Ret::default());
    e.register_double(ACTOR_SET_LIFE_STATE_5, |_, _| Ret::default());
    e.register_double(ACTOR_END_MOVEMENT, |_, _| Ret::default());
    e.register_double(ACTOR_IS_LIFE_STATE_3, |e, a| {
        (e.mem.u8(a[0] + 0x108) == 3).into_ret()
    });
    for slot in [V_RECORD_A, V_RECORD_B, V_PROCESS_B, V_PROCESS_C] {
        e.register_double(slot, |_, _| Ret::default());
    }
    let process = object_with(
        e,
        &[
            (0x614, V_RECORD_A),
            (0x71c, V_RECORD_B),
            (0x338, V_PROCESS_B),
        ],
    );
    e.register_double(WORLD_GET_PROCESS, move |_, _| process.into_ret());
    e.register_double(V_ACTOR_RECORD, |_, _| Ret::default());
    process
}

fn n045_object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let o = e.mem.alloc(0x20);
    let vt = e.mem.alloc(0x420);
    e.mem.set_u32(o, vt);
    for (slot, target) in slots {
        e.mem.set_u32(vt + slot, *target);
    }
    o
}

fn engine_b(e: &mut Engine) {
    general_engine(e);
    for page in [
        0x0101_1000,
        0x0101_7000,
        0x0101_8000,
        0x0101_a000,
        0x0101_d000,
        0x0101_e000,
        0x0102_0000,
        0x0102_2000,
        0x0118_c000,
        0x0119_b000,
        0x011a_2000,
        0x011a_9000,
        0x011c_6000,
        0x011c_a000,
        0x011c_b000,
        0x011f_2000,
        0x011f_4000,
        0x0126_8000,
    ] {
        e.map(page, 0x1000);
    }
}

fn general_engine(e: &mut Engine) {
    for page in [
        0x0101_2000,
        0x0101_6000,
        0x0102_3000,
        0x0103_9000,
        0x011c_3000,
        0x011d_d000,
        0x011d_e000,
        0x011e_0000,
        0x011f_1000,
        0x011f_6000,
        0x011f_9000,
    ] {
        e.map(page, 0x1000);
    }
    e.register_double(GENERAL_V_TRUE, |_, _| true.into_ret());
    e.register_double(GENERAL_V_FALSE, |_, _| false.into_ret());
    e.register_double(V_NINE, |_, _| 9u32.into_ret());
    e.register_double(GENERAL_V_RECORD, |_, _| Ret::default());
    for k in 0..4u32 {
        e.register_double(GENERAL_V_KIND + k, move |_, _| k.into_ret());
    }
    e.register_double(GENERAL_FORM_TYPE, |e, a| {
        (e.mem.u8(a[0] + 4) as u32).into_ret()
    });
    e.register_double(GENERAL_GET_BASE_FORM, |e, a| {
        e.mem.u32(a[0] + 0x20).into_ret()
    });
    e.register_double(GENERAL_EXTRA_DATA_LIST, |_, a| (a[0] + 0x44).into_ret());
    e.register_double(GENERAL_NI_POINTER_GET, |e, a| e.mem.u32(a[0]).into_ret());
    list_doubles(e);
}

fn list_doubles(e: &mut Engine) {
    e.register_double(GENERAL_LIST_IS_EMPTY, |e, a| {
        (e.mem.u32(a[0]) == 0 && e.mem.u32(a[0] + 4) == 0).into_ret()
    });
    e.register_double(POINT3_DEFAULT_CONSTRUCT, |_, a| a[0].into_ret());
    e.register_double(GENERAL_LIST_NEXT, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(LIST_POP_FRONT, |e, a| {
        let head = a[0];
        let next = e.mem.u32(head + 4);
        if next != 0 {
            let item = e.mem.u32(next);
            let after = e.mem.u32(next + 4);
            e.mem.set_u32(head, item);
            e.mem.set_u32(head + 4, after);
        } else {
            e.mem.set_u32(head, 0);
        }
        Ret::default()
    });
    e.register_double(LIST_HEAD_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, 0);
        Ret::default()
    });
    e.register_double(GENERAL_LIST_APPEND, |e, a| {
        let item = e.mem.u32(a[1]);
        if item != 0 {
            let head = a[0];
            if e.mem.u32(head) == 0 {
                e.mem.set_u32(head, item);
            } else {
                let mut tail = head;
                while e.mem.u32(tail + 4) != 0 {
                    tail = e.mem.u32(tail + 4);
                }
                let node = e.mem.alloc(8);
                e.mem.set_u32(node, item);
                e.mem.set_u32(tail + 4, node);
            }
        }
        Ret::default()
    });
    e.register_double(LIST_DESTRUCT, |_, _| Ret::default());
    e.register_double(LIST_DELETE, |_, _| Ret::default());
    e.register_double(LIST_COUNT, |e, a| {
        let mut n = 0u32;
        let mut node = a[0];
        while node != 0 {
            if e.mem.u32(node) != 0 {
                n += 1;
            }
            node = e.mem.u32(node + 4);
        }
        n.into_ret()
    });
}

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn world_command(e: &mut Engine, this_obj: u32) -> ScriptArgs {
    let result = e.mem.alloc(8);
    ScriptArgs {
        param_info: 1,
        script_data: 2,
        this_obj: Ptr::new(this_obj),
        containing_obj: Ptr::NULL,
        script_obj: Ptr::new(5),
        event_list: 6,
        result: Ptr::new(result),
        opcode_offset: 8,
    }
}

fn world_set_echo(e: &mut Engine, on: bool) {
    let tls = e.tls();
    e.mem.set_u8(tls + WORLD_TLS_ECHO, on as u8);
}

fn f64_words(value: f64) -> [u32; 2] {
    let bits = value.to_bits();
    [bits as u32, (bits >> 32) as u32]
}

fn jip_fixes_on(e: &mut Engine) {
    e.register_double(0x00fd_f088, |_, _| Ret {
        eax: 0xffff_ffff,
        ..Ret::default()
    });
    e.register_double(0x0061_a310, |_, _| Ret::default());
    e.set_jip_patches(jip_patches::FIXES | jip_patches::INSTALLED);
    e.on_site_for_test(0x005d_3b69, |_, _| Some(1));
    assert_ne!(e.jip_patches() & jip_patches::FIXES, 0);
}

fn words(a: ScriptArgs) -> Vec<u32> {
    let mut out = vec![];
    a.put(&mut out);
    out
}

fn parse_gives(e: &mut Engine, ok: bool, outs: &[u32]) {
    let outs = outs.to_vec();
    e.register_double(QUEST_PARSE_PARAMETERS, move |e, a| {
        for (i, value) in outs.iter().enumerate() {
            e.mem.set_u32(a[7 + i], *value);
        }
        ok.into_ret()
    });
}

fn general_accept(e: &mut Engine, addrs: &[u32]) {
    for addr in addrs {
        e.register_double(*addr, |_, _| Ret::default());
    }
}

fn start_log(e: &mut Engine) {
    e.call_log = Some(vec![]);
}

fn package_scene(e: &mut Engine, package_type: i8, current: bool) -> (u32, u32, u32) {
    let package = object_with(e, &[(PACKAGE_NAME_SLOT, V_NAME)]);
    e.mem.set_u8(package + 0x20, package_type as u8);
    let process = object_with(e, &[(PROCESS_SET_STAGE_SLOT, V_STAGE)]);
    let actor = object(e);
    e.mem.set_u32(actor + 0x68, process);
    let current_package = if current { package } else { 0x1234 };
    e.register_double(GET_PACKAGE_SET_AS_CURRENT, move |_, _| {
        current_package.into_ret()
    });
    e.register_double(GET_PACKAGE_EXTRA, |_, _| Ret::default());
    e.register_double(GET_PACKAGE_TYPE, |e, a| {
        (e.mem.u8(a[0] + 0x20) as i8 as i32 as u32).into_ret()
    });
    e.register_double(WORLD_GET_PROCESS, |e, a| e.mem.u32(a[0] + 0x68).into_ret());
    e.register_double(SET_PACKAGE_FLAG, |_, _| Ret::default());
    (actor, package, process)
}

fn entry_with_list(e: &mut Engine, extra_list: u32) -> u32 {
    let node = e.mem.alloc(8);
    e.mem.set_u32(node, extra_list);
    e.mem.set_u32(node + 4, 0);
    let entry = e.mem.alloc(8);
    e.mem.set_u32(entry, node);
    entry
}

fn calls(e: &Engine, addr: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(a, _)| *a == addr)
        .map(|(_, words)| words.clone())
        .collect()
}

fn set_echo(e: &mut Engine, on: bool) {
    let tls = e.tls();
    e.mem.set_u8(tls + TLS_ECHO, on as u8);
}

fn perk_actor(e: &mut Engine, is_actor: bool, rank: u8) -> u32 {
    e.register_double(V_IS_ACTOR, move |_, _| is_actor.into_ret());
    e.register_double(V_RANK, move |_, _| (rank as u32).into_ret());
    e.register_double(V_SET_RANK, |_, _| Ret::default());
    e.register_double(V_SLOT_49C, |_, _| Ret::default());
    world_object_with(
        e,
        &[
            (REFR_IS_ACTOR_SLOT, V_IS_ACTOR),
            (ACTOR_GET_PERK_RANK_SLOT, V_RANK),
            (ACTOR_SET_PERK_RANK_SLOT, V_SET_RANK),
            (ACTOR_PERK_SLOT_49C, V_SLOT_49C),
        ],
    )
}

fn world_object_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x800);
    for (offset, function) in slots {
        e.mem.set_u32(vtable + offset, *function);
    }
    let world_object = e.mem.alloc(0x800);
    e.mem.set_u32(world_object, vtable);
    world_object
}

fn parse_gives_texts(e: &mut Engine, reference: u32, texts: &[&str]) {
    let texts: Vec<String> = texts.iter().map(|text| text.to_string()).collect();
    e.register_double(QUEST_PARSE_PARAMETERS, move |e, a| {
        e.mem.set_u32(a[7], reference);
        for (i, text) in texts.iter().enumerate() {
            for (j, byte) in text.bytes().chain([0]).enumerate() {
                e.mem.set_u8(a[8 + i] + j as u32, byte);
            }
        }
        true.into_ret()
    });
}

fn script_args(e: &mut Engine, this: u32) -> (ScriptArgs, u32) {
    let result = e.mem.alloc(8);
    e.mem.set_f64(result, 7.0);
    (
        ScriptArgs {
            param_info: 1,
            script_data: 2,
            this_obj: Ptr::new(this),
            containing_obj: Ptr::NULL,
            script_obj: Ptr::NULL,
            event_list: 0,
            result: Ptr::new(result),
            opcode_offset: 3,
        },
        result,
    )
}

fn base_engine(e: &mut Engine) {
    e.map(0x011c_0000, 0x2_0000);
    e.map(0x0101_0000, 0x4_0000);
    quiet_all(
        e,
        &[
            POINT3_CONSTRUCT,
            N045_SET_MULTI_LAYER_COLLISION,
            N045_PICK_DATA_CONSTRUCT,
            CHANGE_FLAGS_CONSTRUCT,
            MASK_SET_LOW_BITS,
            MASK_SET_HIGH_BITS,
            N045_PICK_SET_FILTER,
            N045_PICK_SET_START,
            N045_PICK_SET_END,
            POINT3_DEFAULT_CONSTRUCT,
            N045_PATHING_LOCATION,
            N045_NAVMESH_NORMAL,
            N045_PATHING_LOCATION_DESTRUCT,
            N045_PICK_NORMAL,
            N045_ROTATION_TO_VECTOR,
            N045_TO_EULER_ANGLES,
            N045_PICK_POINT,
            N045_REFERENCE_FLAG_564C60,
            N045_REFERENCE_FLAG_56C780,
            N045_SET_REF_PERSISTS,
            N045_LIST_ADD,
            N045_MATRIX_GET_ROW,
            N045_MATRIX_SET_ROW,
            N045_MOBILE_931ED0,
            N045_FADE_IN,
            N045_SET_SCALE_LIKE,
            QUEST_PUT_NUMERIC_ID_IN_DOUBLE,
            N045_INDEX_LIST_CONSTRUCT,
            N045_INDEX_LIST_DESTRUCT,
        ],
    );
    e.register_double(N045_NEXT_PICK_ID, |_, _| ret(11));
    e.register_double(GENERAL_EXTRA_DATA_LIST, |_, a| ret(a[0] + 0x10));
    e.register_double(N045_WORLD_SPACE, |_, _| ret(0x5100));
    e.register_double(QUEST_GET_PARENT_CELL, |_, _| ret(0x5200));
    e.register_double(N045_FLAGS_OF, |_, _| ret(0x22));
}

fn quiet_all(e: &mut Engine, addrs: &[u32]) {
    for a in addrs {
        e.register_double(*a, ok);
    }
}

fn rotation_engine(e: &mut Engine) -> (u32, u32) {
    let node = e.mem.alloc(0x80);
    e.register_double(V_FLOAT + 20, move |_, _| node.into_ret());
    let reference = dialog_object_with(
        e,
        &[
            (0x1d0, V_FLOAT + 20),
            (0x1e4, DIALOG_V_FALSE),
            (0x100, DIALOG_V_FALSE),
        ],
    );
    e.register_double(REFERENCE_GET_ROTATION, |_, a| (a[0] + 0x24).into_ret());
    e.register_double(FRAME_DATA_FLOAT, |_, _| 1.0f32.into_ret());
    e.register_double(REFERENCE_SET_ANGLE_X, |e, a| {
        e.mem.set_u32(a[0] + 0x24, a[1]);
        Ret::default()
    });
    e.register_double(REFERENCE_SET_ANGLE_Y, |e, a| {
        e.mem.set_u32(a[0] + 0x28, a[1]);
        Ret::default()
    });
    e.register_double(REFERENCE_SET_ANGLE_Z, |e, a| {
        e.mem.set_u32(a[0] + 0x2c, a[1]);
        Ret::default()
    });
    e.register_double(REFERENCE_GET_ORIENTATION, |_, a| a[1].into_ret());
    dialog_accept(
        e,
        &[
            NODE_SET_ORIENTATION,
            DIALOG_UPDATE_DATA_CONSTRUCT,
            NODE_UPDATE,
            COLLISION_RESET_SIM,
        ],
    );
    (reference, node)
}

fn dialog_object_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let table = vtable(e, slots);
    let object = e.mem.alloc(0x800);
    e.mem.set_u32(object, table);
    object
}

fn vtable(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x500);
    for (offset, function) in slots {
        e.mem.set_u32(vtable + offset, *function);
    }
    vtable
}

fn restore_engine(e: &mut Engine, actor_answer: u32) -> u32 {
    quest_engine(e);
    let actor = quest_object_with(e, &[(0x100, actor_answer)]);
    let owner = actor + 0xa4;

    e.register_double(V_OWNER_FIRST, move |_, a| {
        assert_eq!(a[..2], [owner, 0x10]);
        30.25f32.into_ret()
    });
    e.register_double(V_OWNER_SECOND, move |_, a| {
        assert_eq!(a[..2], [owner, 0x10]);
        100.5f32.into_ret()
    });
    accept(e, &[RESTORE_ACTOR_VALUE]);
    e.set_global(LIMB_RESTORE_AMOUNT, 999.0f32);
    let owner_vtable = e.mem.alloc(0x100);
    e.mem.set_u32(owner_vtable + 0xc, V_OWNER_FIRST);
    e.mem.set_u32(owner_vtable + 0x20, V_OWNER_SECOND);
    e.mem.set_u32(owner, owner_vtable);
    actor
}

fn debug_page_scene(e: &mut Engine, visible: bool) -> u32 {
    let table = e.mem.alloc(0x400);
    e.mem.set_u32(table + 0x18, 3);
    e.register_double(MEMSET, |_, _| Ret::default());
    e.register_double(INTERFACE_IS_DEBUG_TEXT_VISIBLE, move |_, _| {
        visible.into_ret()
    });
    e.register_double(DEBUG_TEXT_TABLE_GETTER, move |_, _| table.into_ret());
    e.register_double(DEBUG_TEXT_TABLE_SEND_PAGE, |_, _| Ret::default());
    table
}

fn name_functions(e: &mut Engine, length: u32, text: u32) {
    e.register_double(GET_NAME_GUARDED, move |_, _| length.into_ret());
    e.register_double(V_NAME_SLOT, move |_, _| text.into_ret());
    e.register_double(WORLD_GET_FULL_NAME, |_, _| 0xf0f0u32.into_ret());
}

fn copy_engine(e: &mut Engine) -> ScriptArgs {
    quest_engine(e);
    let this_obj = quest_object_with(e, &[(0x100, QUEST_V_TRUE)]);
    let argument = e.mem.alloc(0x40);
    e.mem.set_u32(this_obj + 0x20, 0x5000);
    e.mem.set_u32(argument + 0x20, 0x6000);
    e.register_double(GENERAL_DYNAMIC_CAST, |_, a| {
        assert_eq!(
            a[1..],
            [0, QUEST_RTTI_TES_BOUND_OBJECT, QUEST_RTTI_TES_NPC, 0]
        );
        match a[0] {
            0x5000 => 0x5100u32.into_ret(),
            0x6000 => 0x6100u32.into_ret(),
            _ => 0u32.into_ret(),
        }
    });
    e.register_double(NPC_GET_FIELD_0X130, |_, _| 0xf1e1_d000u32.into_ret());
    e.register_double(ACTOR_BASE_DATA_GET_LEVEL, |_, _| 0xdead_1234u32.into_ret());
    accept(
        e,
        &[
            NPC_SET_FIELD_0X130,
            QUEST_ACTOR_BASE_DATA_SET_LEVEL,
            TES_NPC_INIT_VALUES,
        ],
    );
    quest_parse_gives(e, true, &[argument]);

    script(e, this_obj)
}

fn quest_parse_gives(e: &mut Engine, ok: bool, outs: &[u32]) {
    let outs = outs.to_vec();
    e.register_double(QUEST_PARSE_PARAMETERS, move |e, a| {
        for (i, value) in outs.iter().enumerate() {
            e.mem.set_u32(a[7 + i], *value);
        }
        ok.into_ret()
    });
}

fn script(e: &mut Engine, this_obj: u32) -> ScriptArgs {
    let result = e.mem.alloc(8);
    ScriptArgs {
        param_info: 1,
        script_data: 2,
        this_obj: ptr(this_obj),
        containing_obj: Ptr::NULL,
        script_obj: ptr(5),
        event_list: 6,
        result: ptr(result),
        opcode_offset: 8,
    }
}

fn ptr(addr: u32) -> Ptr {
    Ptr::new(addr)
}

fn point3(e: &Engine, p: u32) -> [f32; 3] {
    [e.mem.f32(p), e.mem.f32(p + 4), e.mem.f32(p + 8)]
}

fn placing_reference(e: &mut Engine, position: [f32; 3], node: u32) -> u32 {
    let reference = quest_object_with(e, &[(0x1f4, QUEST_V_POSITION), (0x1d0, V_NODE)]);
    put_point3(e, reference + 0x30, position);
    put_point3(e, reference + 0x24, [0.1, 0.2, 0.3]);
    e.mem.set_u32(reference + 0x100, node);
    reference
}

fn put_point3(e: &mut Engine, p: u32, v: [f32; 3]) {
    for (i, value) in v.iter().enumerate() {
        e.mem.set_f32(p + 4 * i as u32, *value);
    }
}

fn action_bits_doubles(e: &mut Engine) {
    e.register_double(REFERENCE_TEST_ACTION_BITS, |e, a| {
        ((e.mem.u8(a[0] + 0x10) as u32 & a[1]) != 0).into_ret()
    });
    e.register_double(REFERENCE_SET_ACTION_BITS, |e, a| {
        let bits = e.mem.u8(a[0] + 0x10) | a[1] as u8;
        e.mem.set_u8(a[0] + 0x10, bits);
        Ret::default()
    });
    e.register_double(REFERENCE_CLEAR_ACTION_BITS, |e, a| {
        let bits = e.mem.u8(a[0] + 0x10) & !(a[1] as u8);
        e.mem.set_u8(a[0] + 0x10, bits);
        Ret::default()
    });
    e.register_double(REMOVE_SAVED_ANIMATION, |_, _| Ret::default());
    e.register_double(REMOVE_LAST_FINISHED_SEQUENCE, |_, _| Ret::default());
    e.register_double(CHANGE_FLAGS_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    e.register_double(SET_OPEN_STATE, |_, _| Ret::default());
}

fn general_script(this_obj: u32) -> ScriptArgs {
    ScriptArgs {
        param_info: 1,
        script_data: 2,
        this_obj: Ptr::new(this_obj),
        containing_obj: Ptr::NULL,
        script_obj: Ptr::new(5),
        event_list: 6,
        result: Ptr::NULL,
        opcode_offset: 8,
    }
}

fn world_calls(e: &Engine, addr: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(a, _)| *a == addr)
        .map(|(_, words)| words.clone())
        .collect()
}

fn set_level_scene(e: &mut Engine, player_actor: bool) -> u32 {
    e.register_double(GET_BASE_FORM_OF_REFERENCE, |_, _| 0x7000u32.into_ret());
    e.register_double(GENERAL_GET_BASE_FORM, |_, _| 0x7000u32.into_ret());
    e.register_double(REFERENCE_HAS_CONTAINER, |_, _| 1u32.into_ret());
    e.register_double(GET_INVENTORY_CHANGES, |_, _| 0x6000u32.into_ret());
    for function in [
        QUEST_ACTOR_BASE_DATA_SET_LEVEL,
        ACTOR_BASE_DATA_SET_FIELD_0E,
        ACTOR_BASE_DATA_SET_FIELD_10,
        ACTOR_BASE_DATA_SET_FLAG_BIT,
        INVENTORY_REMOVE_ALL_OBJECTS_WORN,
        RESET_INVENTORY_CHANGES,
        REBUILD_INVENTORY_ENTRIES,
        NPC_INIT_DEFAULT_WORN,
        CREATURE_INIT_DEFAULT_WORN,
        CHARACTER_PROGRESSION_FORCE_LEVEL,
        TES_NPC_INIT_VALUES,
    ] {
        e.register_double(function, |_, _| Ret::default());
    }
    e.register_double(PLAYER_CHARACTER_PROGRESSION, |_, _| 0x8888u32.into_ret());
    set_player(e);
    let slot_360 = if player_actor { V_TRUE } else { V_FALSE };
    object_with(e, &[(0x360, slot_360), (0x218, V_TRUE)])
}

fn push_actor_scene(e: &mut Engine) -> (u32, u32, u32) {
    world_engine(e);
    e.register_double(V_PROCESS_PUSH, |_, _| Ret::default());
    let process = world_object_with(e, &[(PROCESS_SLOT_418, V_PROCESS_PUSH)]);
    let vector = e.mem.alloc(16);
    e.mem.set_u32(vector, bits(1.0));
    e.mem.set_u32(vector + 4, bits(2.0));
    e.mem.set_u32(vector + 8, bits(3.0));
    e.register_double(V_VECTOR, move |_, _| vector.into_ret());
    let actor = actor_with(e, &[(REFR_GET_VECTOR_SLOT, V_VECTOR)]);
    e.register_double(WORLD_GET_PROCESS, move |_, a| {
        if a[0] == actor {
            process.into_ret()
        } else {
            Ret::default()
        }
    });
    e.register_double(GET_KNOCKBACK_SPEED, |_, _| 6.5f32.into_ret());
    e.register_double(PROCESS_FIELD_28, |_, _| Ret::default());
    world_parse_gives(e, true, &[actor, 3]);
    (actor, process, vector)
}

fn world_engine(e: &mut Engine) {
    e.map(0x0101_0000, 0x9_0000);
    e.map(0x0118_0000, 0x9_0000);
    e.set_global(FLOAT_MINUS_ONE, -1.0f32);
    e.set_global(DOUBLE_ONE, 1.0f64);
    e.set_global(DOUBLE_HUNDRED, 100.0f64);
    e.set_global(DOUBLE_TWENTY, 20.0f64);
    e.set_global(DOUBLE_255, 255.0f64);
    e.set_global(DOUBLE_MICRO, 1e-6f64);
    e.set_global(REFRACTION_LIMIT, 10.0f32);
    e.set_global(PLAYER_REFRACTION, 0.05f32);
    e.register_double(UTILITY_CONSOLE_PRINT, |_, _| Ret::default());

    e.register_double(GENERAL_DYNAMIC_CAST, |_, a| a[0].into_ret());
    e.register_double(WORLD_GET_REFERENCE_NAME, |_, _| 0xaaaa.into_ret());
    e.register_double(N045_ANGLE_FUNCTION, |_, a| {
        let (x, y) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
        (if y <= x { y } else { x }).into_ret()
    });
    e.register_double(FLOAT_MAX, |_, a| {
        let (x, y) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
        (if y < x { x } else { y }).into_ret()
    });
    e.register_double(DIALOG_FTOL, |_, a| {
        (f64::from_bits(a[0] as u64 | (a[1] as u64) << 32) as i32 as u32).into_ret()
    });
    e.register_double(GET_CURRENT_NODE_INDEX, |_, a| (a[0] + 0x64).into_ret());
    for v in [V_PATH, V_IS_ACTOR, V_SLOT, WORLD_V_TARGET, V_PROXY_SLOT] {
        e.register_double(v, |_, _| Ret::default());
    }
}

fn bits(value: f32) -> u32 {
    value.to_bits()
}

fn world_parse_gives(e: &mut Engine, ok: bool, outs: &[u32]) {
    let outs = outs.to_vec();
    e.register_double(QUEST_PARSE_PARAMETERS, move |e, a| {
        for (i, value) in outs.iter().enumerate() {
            e.mem.set_u32(a[7 + i], *value);
        }
        ok.into_ret()
    });
}

fn actor_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    e.register_double(V_IS_ACTOR, |_, _| true.into_ret());
    let mut all = vec![(REFR_IS_ACTOR_SLOT, V_IS_ACTOR)];
    all.extend_from_slice(slots);
    world_object_with(e, &all)
}

fn quest_scene(
    e: &mut Engine,
    flag_set: bool,
    above_one: bool,
    odd: bool,
) -> (u32, u32, ScriptArgs) {
    world_engine(e);
    e.register_double(V_QUEST_NAME, |_, _| 0x9999u32.into_ret());
    let quest = world_object_with(e, &[(QUEST_NAME_SLOT, V_QUEST_NAME)]);
    let objective = e.mem.alloc(0x40);
    e.register_double(QUEST_FIND_OBJECTIVE, move |_, a| {
        (if a[1] == 3 { objective } else { 0 }).into_ret()
    });
    e.register_double(QUEST_FLAG_2, move |_, _| flag_set.into_ret());
    e.register_double(OBJECTIVE_ABOVE_ONE, move |_, _| above_one.into_ret());
    e.register_double(OBJECTIVE_BIT_0, move |_, _| odd.into_ret());
    e.register_double(QUEST_TARGET_SET_STATE, |_, _| Ret::default());
    e.register_double(UTILITY_GET_FORM_ID, |_, a| (a[0] + 0x1000).into_ret());
    e.register_double(UTILITY_LOG_STUB, |_, _| Ret::default());
    let this_obj = world_object(e);
    let a = world_command(e, this_obj);
    world_parse_gives(e, true, &[quest, 3, 1]);
    (quest, objective, a)
}

fn world_object(e: &mut Engine) -> u32 {
    world_object_with(e, &[])
}

fn blend_engine(e: &mut Engine) -> Blend {
    engine_p7b(e);
    let actor = utility_object_with(e, &[(REFERENCE_SLOT_1D0, V_WORD)]);
    let source = utility_object(e);
    let actor_npc = utility_object_with(e, &[(FORM_SLOT_48, UTILITY_V_RECORD)]);
    let source_npc = utility_object(e);
    let chosen = utility_object(e);
    let slot = e.mem.alloc(4);
    e.mem.set_u32(slot, chosen);
    let raw = e.mem.alloc(0x84);
    e.register_double(GENERAL_GET_BASE_FORM, move |_, args| {
        if args[0] == actor {
            0xaa00u32.into_ret()
        } else {
            assert_eq!(args[0], source);
            0x5500u32.into_ret()
        }
    });
    e.register_double(GENERAL_DYNAMIC_CAST, move |_, args| {
        assert_eq!(
            args[1..],
            [0, UTILITY_RTTI_TES_BOUND_OBJECT, UTILITY_RTTI_TES_NPC, 0]
        );
        if args[0] == 0xaa00 {
            actor_npc.into_ret()
        } else {
            source_npc.into_ret()
        }
    });
    for function in [
        UTILITY_VECTOR_CONSTRUCTOR_ITERATOR,
        VECTOR_DESTRUCTOR_ITERATOR,
        COORD_LIST_CONSTRUCT,
        COORD_LIST_DESTRUCT,
        FIND_NPCS_OF_RACE_AND_SEX,
        FACE_COORDINATE_DIFFERENCE,
        INIT_FACEGEN_COORD,
        SCALE_FACE_COORDINATES,
        SUM_FACE_COORDINATES,
        SET_FACE_CONTROL,
        COPY_FACEGEN_COORD,
        CHARACTER_RESET_3D,
        OPERATOR_DELETE,
        COORD_BLOCK_DESTRUCT,
    ] {
        e.register_double(function, |_, _| Ret::default());
    }
    e.register_double(ACTOR_BASE_GET_SEX, |_, _| 1u32.into_ret());
    e.register_double(ACTOR_BASE_RACE, |_, _| 0x5000u32.into_ret());
    e.register_double(UTILITY_ARRAY_ELEMENT_ADDRESS, move |_, _| slot.into_ret());
    e.register_double(NPC_COORDS, move |_, args| {
        if args[0] == actor_npc {
            0xc0a0u32.into_ret()
        } else if args[0] == source_npc {
            0xc050u32.into_ret()
        } else {
            0xc0c0u32.into_ret()
        }
    });
    e.register_double(FACE_CONTROL_VALUE, |_, _| Ret {
        st0: 1.5,
        ..Ret::default()
    });
    e.register_double(UTILITY_OPERATOR_NEW, move |_, _| raw.into_ret());
    Blend {
        actor,
        source,
        actor_npc,
        slot,
    }
}

fn utility_object(e: &mut Engine) -> u32 {
    utility_object_with(e, &[])
}

fn engine_p7b(e: &mut Engine) {
    utility_engine(e);
    e.map(0x0101_7000, 0x1000);
    e.set_global(HUNDRED, 100.0f64);
    e.register_double(UTILITY_V_RECORD, |_, _| Ret::default());
    e.register_double(V_WORD, |_, _| 0x5151u32.into_ret());
}

fn utility_engine(e: &mut Engine) {
    e.map(0x011c_3000, 0x1000);
    e.map(0x011d_e000, 0x1000);
    e.register_double(UTILITY_CONSOLE_PRINT, |_, _| Ret::default());
    e.register_double(UTILITY_LOG_STUB, |_, _| Ret::default());
    e.register_double(UTILITY_GET_FORM_ID, |e, a| {
        e.mem.u32(a[0] + 0x0c).into_ret()
    });
    e.register_double(UTILITY_V_NAME, |_, _| 0xbbbb.into_ret());
    e.register_double(UTILITY_V_TRUE, |_, _| true.into_ret());
    e.register_double(UTILITY_V_FALSE, |_, _| false.into_ret());
    e.register_double(V_PERK_HELD, |_, _| true.into_ret());
    e.register_double(V_PERK_NOT_HELD, |_, _| false.into_ret());
    e.register_double(UTILITY_V_PROCESS, |_, _| Ret::default());
}

fn sex_engine(e: &mut Engine) {
    quest_engine(e);
    accept(
        e,
        &[
            ACTOR_BASE_DATA_SET_FLAG_BIT,
            CHARACTER_RESET_3D,
            COORD_LIST_CONSTRUCT,
            COORD_LIST_DESTRUCT,
            FIND_NPCS_OF_RACE_AND_SEX,
            COPY_LOOK_FROM,
            BS_STRING_CONSTRUCT,
            BS_STRING_DESTRUCT,
        ],
    );
    e.register_double(ACTOR_GET_SEX, |e, a| e.mem.u32(a[0] + 0x150).into_ret());
    e.register_double(ACTOR_BASE_GET_SEX, |_, _| 1u32.into_ret());
    e.register_double(ACTOR_BASE_RACE, |_, _| 0x6aceu32.into_ret());
    e.register_double(UTILITY_ARRAY_ELEMENT_ADDRESS, |e, a| {
        let cell = e.mem.alloc(4);
        e.mem.set_u32(cell, 0x0a9c);
        let _ = a;
        cell.into_ret()
    });
    e.register_double(WORLD_GET_REFERENCE_NAME, |_, _| 0x7777u32.into_ret());
    e.set_global(SEX_NAMES, 0x1000u32);
    e.set_global(SEX_NAMES + 4, 0x2000u32);
}

fn follower_scene(e: &mut Engine, target: u32, teammate: bool, count: i32, limit: i32) -> u32 {
    let player = set_player(e);
    e.register_double(V_TARGET, move |_, _| target.into_ret());
    e.register_double(PLAYER_HAS_TEAMMATE, move |_, _| teammate.into_ret());
    e.register_double(PLAYER_TEAMMATE_COUNT, move |_, _| (count as u32).into_ret());
    let cell = e.mem.alloc(4);
    e.mem.set_u32(cell, limit as u32);
    e.register_double(SETTING_VALUE_ADDRESS, move |_, _| cell.into_ret());
    e.register_double(BS_STRING_TEXT, |_, _| 0x7777.into_ret());
    e.register_double(SHOW_MESSAGE, |_, _| Ret::default());
    e.set_global(MESSAGE_DURATION, 2.5f32);
    player
}

fn world_assert_parsed(e: &Engine, this_obj: u32) {
    assert_eq!(
        world_calls(e, QUEST_PARSE_PARAMETERS)[0][..7],
        [1, 2, 8, this_obj, 0, 5, 6]
    );
}

fn strategy_engine(e: &mut Engine, text: &'static [u8]) {
    combat_debug_engine(e);
    e.register_double(QUEST_PARSE_PARAMETERS, move |e, a| {
        e.mem.set_cstr(a[7], text);
        true.into_ret()
    });
    name_functions(e, 1, 0xabcd);
    e.register_double(COMBAT_GROUP_OF_CONTROLLER, |_, a| (a[0] + 0x80).into_ret());
    e.register_double(COMBAT_GROUP_GET_COUNT, |_, _| 3u32.into_ret());
    e.register_double(COMBAT_GROUP_SET_STRATEGY, |_, _| Ret::default());
    e.register_double(COMBAT_GROUP_STRATEGY_BY_NAME, |_, _| 0x5757u32.into_ret());
    e.register_double(COMBAT_GROUP_STRATEGY_NAME, |_, _| 0x7575u32.into_ret());
}

fn combat_debug_engine(e: &mut Engine) {
    world_engine(e);
    e.map(0x011f_1000, 0x1_0000);
    e.register_double(GLOBAL_VALUE_ADDRESS, |_, a| (a[0] + 4).into_ret());
    e.register_double(GLOBAL_VALUE_SET, |e, a| {
        e.mem.set_u8(a[0] + 4, a[1] as u8);
        Ret::default()
    });
    e.register_double(WORLD_STRING_COPY, |e, a| {
        let text = e.mem.cstr(a[1]);
        e.mem.set_cstr(a[0], &text);
        a[0].into_ret()
    });
    e.register_double(WORLD_STRING_LENGTH, |e, a| {
        (e.mem.cstr(a[0]).len() as u32).into_ret()
    });
    e.register_double(STRING_COMPARE_NO_CASE, |e, a| {
        let first = e.mem.cstr(a[0]).to_ascii_lowercase();
        let second = e.mem.cstr(a[1]).to_ascii_lowercase();
        (first.cmp(&second) as i32 as u32).into_ret()
    });
    for (address, name) in COMBAT_OPTION_NAMES {
        e.mem.set_cstr(address, name.as_bytes());
    }
    e.mem.set_cstr(TEXT_ON, b"On");
    e.mem.set_cstr(TEXT_OFF, b"Off");
}

fn engine2(e: &mut Engine) {
    engine(e);
    e.map(0x011d_d000, 0x1000);
    e.map(0x011d_9000, 0x1000);
    e.map(0x0101_2000, 0x1000);
    e.register_double(V_FALSE, |_, _| false.into_ret());
    e.register_double(V_TRUE, |_, _| true.into_ret());
    e.register_double(V_RECORD_A, |_, _| Ret::default());
    e.register_double(V_RECORD_B, |_, _| Ret::default());
    e.register_double(V_ACTOR_RECORD, |_, _| Ret::default());
    e.register_double(V_PROCESS, |_, _| Ret::default());
}

fn engine(e: &mut Engine) {
    e.map(0x0101_6000, 0x1000);
    e.map(0x011d_e000, 0x1000);
    e.register_double(UTILITY_CONSOLE_PRINT, |_, _| Ret::default());

    e.register_double(GENERAL_DYNAMIC_CAST, |_, a| a[0].into_ret());
    e.register_double(UTILITY_GET_FORM_ID, |e, a| {
        e.mem.u32(a[0] + 0x0c).into_ret()
    });
    e.register_double(QUEST_PUT_NUMERIC_ID_IN_DOUBLE, |e, a| {
        let id = e.mem.u32(a[0]);
        e.mem.set_f64(a[1], id as f64);
        Ret::default()
    });
    e.register_double(GENERAL_EXTRA_DATA_LIST, |_, a| (a[0] + 0x44).into_ret());
    e.register_double(WORLD_GET_REFERENCE_NAME, |_, _| 0xaaaa.into_ret());
    e.register_double(V_NAME, |_, _| 0xbbbb.into_ret());
    e.register_double(V_STAGE, |_, _| Ret::default());
}

fn quest_start_log(e: &mut Engine) {
    e.call_log = Some(vec![]);
}

fn swap_texture_setup(
    e: &mut Engine,
    shader_type: i32,
    with_shader: bool,
    with_textured: bool,
) -> SwapSetup {
    let node = object(e);
    e.register_double(V_FIND_NODE, move |_, _| node.into_ret());
    let root = object_with(e, &[(0x9c, V_FIND_NODE)]);
    e.register_double(V_GET_3D, move |_, _| root.into_ret());
    let reference = object_with(e, &[(0x1d0, V_GET_3D)]);
    let shader = object_with(e, &[(0xf0, V_SET_TEXTURE)]);
    e.register_double(V_SET_TEXTURE, |_, _| Ret::default());
    let textured = object(e);
    e.register_double(BS_STRING_CONSTRUCT, |_, _| Ret::default());
    e.register_double(BS_STRING_DESTRUCT, |_, _| Ret::default());
    e.register_double(STRING_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(STRING_LENGTH, |e, a| {
        let text = e.mem.u32(a[0]);
        (e.mem.u8(text) as u32).into_ret()
    });
    e.register_double(GENERAL_NI_POINTER_GET, |e, a| e.mem.u32(a[0]).into_ret());
    e.register_double(FIXED_STRING_CONSTRUCT, |_, _| Ret::default());
    e.register_double(FIXED_STRING_DESTRUCT, |_, _| Ret::default());
    e.register_double(NI_POINTER_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(NI_POINTER_DESTRUCT, |_, _| Ret::default());
    e.register_double(FORMAT_INTO_BUFFER, |_, _| Ret::default());
    e.register_double(SWAP_PLATFORM_LANGUAGE_TEXTURE_PATH, |_, _| Ret::default());
    e.register_double(CREATE_TEXTURE_IMAGE, |e, a| {
        e.mem.set_u32(a[2], 0x7777);
        Ret::default()
    });
    e.register_double(GET_PROPERTY, move |_, a| (a[0] + 0x30).into_ret());
    e.register_double(PROPERTY_TYPE_SHADE, |_, _| 3u32.into_ret());
    e.register_double(NI_DYNAMIC_CAST, move |_, a| {
        let wanted = if a[0] == RTTI_NI_SHADE_PROPERTY {
            with_shader.then_some(shader)
        } else {
            with_textured.then_some(textured)
        };
        wanted.unwrap_or(0).into_ret()
    });
    e.register_double(GET_SHADER_PROPERTY_TYPE, move |_, _| {
        (shader_type as u32).into_ret()
    });
    e.register_double(PROPERTY_SET_TEXTURE, |_, _| Ret::default());
    SwapSetup { reference }
}

fn dialog_list_of(e: &mut Engine, items: &[u32]) -> u32 {
    let mut next = 0;
    for item in items.iter().rev() {
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, *item);
        e.mem.set_u32(node + 4, next);
        next = node;
    }
    next
}

fn assert_parsed(e: &Engine, this_obj: u32) {
    assert_eq!(
        calls(e, QUEST_PARSE_PARAMETERS)[0][..7],
        [1, 2, 8, this_obj, 0, 5, 6]
    );
}

fn general_start_log(e: &mut Engine) {
    e.call_log = Some(vec![]);
}

fn put_str(e: &mut Engine, addr: u32, text: &str) {
    e.mem.set_cstr(addr, text.as_bytes());
}

fn dialog_start_log(e: &mut Engine) {
    e.call_log = Some(vec![]);
}

fn non_actor_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    e.register_double(V_NOT_ACTOR, |_, _| false.into_ret());
    let mut all = vec![(REFR_IS_ACTOR_SLOT, V_NOT_ACTOR)];
    all.extend_from_slice(slots);
    world_object_with(e, &all)
}

fn parse_writes(e: &mut Engine, values: Vec<u32>) {
    e.register_double(QUEST_PARSE_PARAMETERS, move |e, a| {
        for (i, v) in values.iter().enumerate() {
            e.mem.set_u32(a[7 + i], *v);
        }
        ret(1)
    });
}

fn world_set_player(e: &mut Engine) -> u32 {
    let existing: u32 = e.global(WORLD_PLAYER);
    if existing != 0 {
        return existing;
    }
    let player = world_object(e);
    e.set_global(WORLD_PLAYER, player);
    player
}

fn install_leveled_roll(e: &mut Engine, items: &[(i32, u32)]) {
    let items = items.to_vec();
    e.register_double(GET_CALC_LEVEL, |_, _| 0x0001_0005u32.into_ret());
    e.register_double(TES_CONTAINER_CONSTRUCT, |_, _| Ret::default());
    e.register_double(TES_CONTAINER_DESTRUCT, |_, _| Ret::default());
    e.register_double(ROLL_LEVELED_LIST, move |e, a| {
        let mut node = a[3] + 4;
        for (i, (count, form)) in items.iter().enumerate() {
            let entry = e.mem.alloc(8);
            e.mem.set_i32(entry, *count);
            e.mem.set_u32(entry + 4, *form);
            e.mem.set_u32(node, entry);
            if i + 1 < items.len() {
                let next = e.mem.alloc(8);
                e.mem.set_u32(node + 4, next);
                node = next;
            }
        }
        Ret::default()
    });
    e.register_double(GENERAL_LIST_IS_EMPTY, |e, a| {
        (e.mem.u32(a[0]) == 0 && e.mem.u32(a[0] + 4) == 0).into_ret()
    });
    e.register_double(POINT3_DEFAULT_CONSTRUCT, |_, a| a[0].into_ret());
    e.register_double(GENERAL_LIST_NEXT, |e, a| e.mem.u32(a[0] + 4).into_ret());
}

fn dump_engine(e: &mut Engine) {
    quest_engine(e);
    e.register_double(STRCPY_S, |e, a| {
        let text = e.mem.cstr(a[2]);
        e.mem.set_cstr(a[0], &text);
        Ret::default()
    });
    e.register_double(WORLD_STRING_COPY, |e, a| {
        let text = e.mem.cstr(a[1]);
        e.mem.set_cstr(a[0], &text);
        Ret::default()
    });
    e.register_double(FORMAT_INTO_BUFFER, |_, _| Ret::default());
    e.register_double(WORLD_STRING_LENGTH, |e, a| {
        (e.mem.cstr(a[0]).len() as u32).into_ret()
    });
    e.register_double(FIND_SUBSTRING, |e, a| {
        let haystack = e.mem.cstr(a[0]);
        let needle = e.mem.cstr(a[1]);
        let found = !needle.is_empty()
            && haystack
                .windows(needle.len())
                .any(|window| window == needle.as_slice());
        (found as u32).into_ret()
    });
    accept(
        e,
        &[
            INC_DISABLE_WARNING_COUNT,
            BS_FILE_CONSTRUCT,
            BS_FILE_OPEN,
            BS_FILE_CLOSE,
            BS_FILE_DESTRUCT,
            BS_FILE_WRITE,
            MODEL_LOADER_OUTPUT_MODEL_MAP,
            FACE_GEN_OUTPUT_MODEL_MAP,
            UTILITY_VECTOR_CONSTRUCTOR_ITERATOR,
            VECTOR_DESTRUCTOR_ITERATOR,
            ZERO_FILL,
            FIX_PATH,
        ],
    );
    e.register_double(GET_MODEL_CACHE, |_, _| 0u32.into_ret());

    e.register_double(GENERAL_LIST_NEXT, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(FIRST_TEXTURE, |_, _| 0u32.into_ret());
    e.register_double(GET_INTERIOR_CELL, |_, _| 0u32.into_ret());
    e.register_double(TES_GET_WORLD_SPACE, |_, _| 0u32.into_ret());
    e.set_global(TES, 0x7e5u32);
    e.set_global(MEGABYTE, 1048576.0f64);
}

fn inventory_doubles(e: &mut Engine) {
    e.register_double(GET_CONTAINER_CHANGES, |_, a| (a[0] + 0x1000).into_ret());
    e.register_double(GENERAL_NI_POINTER_GET, |e, a| e.mem.u32(a[0]).into_ret());
    e.register_double(POINT3_DEFAULT_CONSTRUCT, |_, a| a[0].into_ret());
    e.register_double(GENERAL_LIST_NEXT, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(EXTRA_LIST_GET_WORN, |e, a| {
        (e.mem.u8(a[0] + 0x10) != 0).into_ret()
    });
    e.register_double(EXTRA_LIST_SET_CAN_NOT_WEAR, |_, _| Ret::default());
    e.register_double(INVENTORY_ENTRY_RELEASE, |_, _| Ret::default());
    e.register_double(ACTOR_QUEUE_EQUIP_OBJECT, |_, _| Ret::default());
    e.register_double(ACTOR_QUEUE_UNEQUIP_OBJECT, |_, _| Ret::default());
    e.register_double(UTILITY_LOG_STUB, |_, _| Ret::default());
    e.register_double(BS_STRING_CONSTRUCT, |_, _| Ret::default());
    e.register_double(BS_STRING_DESTRUCT, |_, _| Ret::default());
    e.register_double(BS_STRING_FORMAT, |_, _| Ret::default());
    e.register_double(BS_STRING_TEXT, |_, a| (a[0] + 0x10).into_ret());
    e.register_double(WORLD_GET_FULL_NAME, |_, a| (a[0] + 0x20).into_ret());
    e.register_double(SHOW_MESSAGE, |_, _| Ret::default());
    e.register_double(PLAYER_UPDATE_3D, |_, _| Ret::default());
    e.register_double(REFRESH_MENUS, |_, _| Ret::default());
    e.register_double(V_PROCESS, |_, _| Ret::default());
}

fn place_engine(e: &mut Engine) -> Created {
    quest_engine(e);
    let created: Created = Default::default();
    e.set_global(RING_ANGLE_STEP, 0.785_398_185_253_143_3f64);
    e.set_global(RING_RADIUS, 100.0f32);
    e.set_global(PICK_HEIGHT, 64.0f64);
    e.set_global(TES, 0x7e5u32);
    e.set_global(DATA_HANDLER, 0xda7au32);
    e.register_double(REFERENCE_GET_ROTATION, |_, a| (a[0] + 0x24).into_ret());
    e.register_double(POINT3_CONSTRUCT, |e, a| {
        put_point3(
            e,
            a[0],
            [
                f32::from_bits(a[1]),
                f32::from_bits(a[2]),
                f32::from_bits(a[3]),
            ],
        );
        a[0].into_ret()
    });
    e.register_double(GET_WORLD_ROTATE, |_, a| (a[0] + 0x34).into_ret());
    e.register_double(GET_WORLD_TRANSLATE, |_, a| (a[0] + 0x58).into_ret());
    e.register_double(MATRIX_ELEMENT, |e, a| {
        e.mem.f32(a[0] + a[1] * 12 + a[2] * 4).into_ret()
    });
    e.register_double(POINT3_SCALE, |e, a| {
        let v = point3(e, a[0]);
        let f = f32::from_bits(a[1]);
        put_point3(e, a[0], v.map(|x| x * f));
        a[0].into_ret()
    });
    e.register_double(POINT3_SUBTRACT_ASSIGN, |e, a| {
        let (v, w) = (point3(e, a[0]), point3(e, a[1]));
        put_point3(e, a[0], [v[0] - w[0], v[1] - w[1], v[2] - w[2]]);
        a[0].into_ret()
    });
    e.register_double(POINT3_ADD_ASSIGN, |e, a| {
        let (v, w) = (point3(e, a[0]), point3(e, a[1]));
        put_point3(e, a[0], [v[0] + w[0], v[1] + w[1], v[2] + w[2]]);
        a[0].into_ret()
    });
    e.register_double(POINT3_SCALED, |e, a| {
        let v = point3(e, a[0]);
        let f = f32::from_bits(a[2]);
        put_point3(e, a[1], v.map(|x| x * f));
        a[1].into_ret()
    });
    e.register_double(N045_POINT_PLUS, |e, a| {
        let (v, w) = (point3(e, a[0]), point3(e, a[2]));
        put_point3(e, a[1], [v[0] + w[0], v[1] + w[1], v[2] + w[2]]);
        a[1].into_ret()
    });
    e.register_double(POINT3_DIFFERENCE, |e, a| {
        let (v, w) = (point3(e, a[0]), point3(e, a[2]));
        put_point3(e, a[1], [v[0] - w[0], v[1] - w[1], v[2] - w[2]]);
        a[1].into_ret()
    });
    e.register_double(POINT3_UNITIZE, |e, a| {
        let v = point3(e, a[0]);
        let length = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        put_point3(
            e,
            a[0],
            v.map(|x| if length > 0.0 { x / length } else { 0.0 }),
        );
        Ret::default()
    });
    accept(e, &[POINT3_DEFAULT_CONSTRUCT, VECTOR_CONSTRUCTOR_ITERATOR]);
    e.register_double(FLOAT_FUNCTION_A, |_, a| {
        f32::from_bits(a[0]).cos().into_ret()
    });
    e.register_double(RING_Y, |_, a| f32::from_bits(a[0]).sin().into_ret());
    e.register_double(RANDOM_OBJECT, |_, _| 1u32.into_ret());
    e.register_double(RANDOM_ANGLE_FROM, |_, _| 0.0f32.into_ret());
    e.register_double(N045_WORLD_SPACE, |_, _| 0x5ace_u32.into_ret());
    e.register_double(QUEST_GET_PARENT_CELL, |_, _| 0xce11u32.into_ret());
    e.register_double(IS_POSITION_LOADED, |_, _| true.into_ret());
    accept(
        e,
        &[
            N045_FADE_IN,
            N045_SET_SCALE_LIKE,
            N045_PICK_DATA_CONSTRUCT,
            N045_PICK_SET_FILTER,
        ],
    );
    accept(e, &[N045_PICK_SET_START, N045_PICK_SET_END]);
    e.register_double(CHANGE_FLAGS_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(MASK_SET_LOW_BITS, |e, a| {
        let mask = (e.mem.u32(a[0]) & !0x7f) | (a[1] & 0x7f);
        e.mem.set_u32(a[0], mask);
        Ret::default()
    });
    e.register_double(MASK_SET_HIGH_BITS, |e, a| {
        let mask = (e.mem.u32(a[0]) & 0xffff) | (a[1] << 16);
        e.mem.set_u32(a[0], mask);
        Ret::default()
    });
    e.register_double(STORE_BYTE, |e, a| {
        e.mem.set_u8(a[0], a[1] as u8);
        Ret::default()
    });
    e.register_double(N045_RESULT_TEST, |e, a| (e.mem.u8(a[0]) != 0).into_ret());
    accept(e, &[N045_TES_PICK]);
    e.register_double(GET_BOUND_SIZE, |_, _| 10.0f32.into_ret());
    e.register_double(GET_FORM_AS_HEALTH_FORM, |_, _| 0u32.into_ret());
    let log = created.clone();
    e.register_double(N045_PLACE_REFERENCE, move |e, a| {
        assert_eq!(a[0], 0xda7a, "the data handler is `this`");
        assert_eq!(a[4..], [0xce11, 0x5ace, 0, 0, 0]);
        let position = point3(e, a[2]);
        let rotation = point3(e, a[3]);
        log.borrow_mut().push((a[1], position, rotation));
        let index = log.borrow().len() as u32;
        let reference = quest_object_with(e, &[(0x100, QUEST_V_TRUE), (0x41c, V_RECORD)]);
        e.mem.set_u32(reference + 0xc, 0x00ff_0000 + index);
        reference.into_ret()
    });
    created
}

fn world_start_log(e: &mut Engine) {
    e.call_log = Some(vec![]);
}

fn pick_engine(e: &mut Engine) {
    base_engine(e);
    let point = e.mem.alloc(0xc);
    e.mem.set_f32(point, 5.0);
    e.register_double(0x0050_0000, move |_, _| ret(point));
    e.register_double(0x0050_0010, |_, _| ret(1));
    e.register_double(0x0050_0020, ok);
    let player = n045_object(e, &[(0x1f4, 0x0050_0000), (0x100, 0x0050_0010)]);
    e.set_global::<u32>(N045_PLAYER, player);
    e.set_global::<u32>(N045_TES, 0x7500);
    e.register_double(N045_ANGLE_FUNCTION, |_, a| Ret {
        st0: f64::from(f32::from_bits(a[0])) * 2.0,
        ..Ret::default()
    });
    e.register_double(N045_SINGLETON_45C670, |_, _| ret(0x6100));
    e.register_double(N045_ANIMATION_DATA, |_, _| ret(0x6200));
    let matrix = e.mem.alloc(0x24);
    e.register_double(N045_MATRIX_OF, move |_, _| ret(matrix));
    e.register_double(N045_PLAYER_POINT, move |_, _| ret(point));
    e.register_double(N045_MATRIX_TIMES, move |_, _| ret(point));
    e.register_double(N045_POINT_PLUS, move |_, _| ret(point));
    e.register_double(REFERENCE_GET_ROTATION, move |_, _| ret(point));
    e.register_double(N045_TES_PICK, |_, _| ret(0x6300));
}

fn ok(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn model_scene(e: &mut Engine, length: u32, initialise: u32) -> (u32, u32, u32) {
    magic_scene(e, true);
    e.register_double(STRING_LENGTH_AT_4, move |_, _| length.into_ret());
    e.register_double(V_MODEL_PATH, |_, _| 0x7a7au32.into_ret());
    let effect = hit_effect(e, initialise);
    e.register_double(MAGIC_MODEL_HIT_EFFECT_CONSTRUCT, move |_, _| {
        effect.into_ret()
    });
    let setting = e.mem.alloc(0x40);
    let model_vtable = e.mem.alloc(0x40);
    e.mem.set_u32(model_vtable + 0x14, V_MODEL_PATH);
    e.mem.set_u32(setting + 0x18, model_vtable);
    let reference = object_with(e, &[(0x1d0, V_NONZERO)]);
    (setting, effect, reference)
}

fn parse_save_name(e: &mut Engine, flag: u32) {
    e.register_double(QUEST_PARSE_PARAMETERS, move |e, a| {
        e.mem.set_cstr(a[7], b"quick");
        e.mem.set_u32(a[8], flag);
        true.into_ret()
    });
}

fn variables_world(e: &mut Engine) {
    e.register_double(POINT3_DEFAULT_CONSTRUCT, |_, a| a[0].into_ret());
    e.register_double(GENERAL_LIST_NEXT, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(GENERAL_LIST_IS_EMPTY, |e, a| {
        (e.mem.u32(a[0]) == 0 && e.mem.u32(a[0] + 4) == 0).into_ret()
    });
    e.register_double(SCRIPT_VARIABLE_LIST, |_, a| (a[0] + 0x4c).into_ret());
    e.register_double(GENERAL_NI_POINTER_GET, |_, a| (a[0] + 0x1000).into_ret());
    e.register_double(LOCALS_IS_REFERENCE, |_, a| (a[1] == 100).into_ret());
    e.register_double(LOCALS_GET_VARIABLE, |_, a| {
        match a[1] {
            100 => f64::from_bits(0x0100_0abc),
            1 => 3.9,
            _ => 1.5,
        }
        .into_ret()
    });
    e.register_double(COPY_FOUR_BYTES, |e, a| {
        let value = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], value);
        Ret::default()
    });
}

fn sex_actor(e: &mut Engine, sex: u32) -> (u32, u32) {
    let process = quest_object_with(e, &[(0xc, V_RECORD)]);
    let actor = quest_object_with(
        e,
        &[
            (0x218, QUEST_V_TRUE),
            (0x360, QUEST_V_TRUE),
            (0x1d0, V_NODE),
            (0x100, QUEST_V_TRUE),
        ],
    );
    let base = e.mem.alloc(0x100);
    e.mem.set_u32(actor + 0x100, process);
    e.mem.set_u32(actor + 0x20, base);
    e.mem.set_u32(actor + 0xc, 0xa7);
    e.mem.set_u32(actor + 0x150, sex);
    (actor, base)
}

fn double_words(value: f64) -> Vec<u32> {
    let bits = value.to_bits();
    vec![bits as u32, (bits >> 32) as u32]
}

fn reference_with_process(e: &mut Engine, process_object: u32) -> u32 {
    let process = quest_object_with(e, &[(0x10, V_KIND + 5)]);
    e.register_double(V_KIND + 5, move |_, _| process_object.into_ret());
    let reference = quest_object_with(e, &[(0x1d0, V_NODE), (0x130, V_KIND + 6)]);
    e.mem.set_u32(reference + 0x100, process);
    e.mem.set_u32(reference + 0x20, 0xba5e);
    e.mem.set_u32(reference + 0xc, 0x1234);
    reference
}

fn quest_calls(e: &Engine, addr: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(a, _)| *a == addr)
        .map(|(_, words)| words.clone())
        .collect()
}

fn quest_with_script(e: &mut Engine, dialog_script: u32) -> u32 {
    e.register_double(0x0910_0ffe, |_, a| (a[0] + 3).into_ret());
    let quest = dialog_object_with(e, &[(0x138, 0x0910_0ffe)]);
    e.mem.set_u32(quest + 0x1c, dialog_script);
    e.mem.set_u8(quest + 0x3d, 9);
    quest
}

fn event_list(e: &mut Engine, bytes: &[u8], flags: u8) -> u32 {
    let list = e.mem.alloc(0x20);
    let block = e.mem.alloc(0x10);
    for (i, byte) in bytes.iter().enumerate() {
        e.mem.set_u8(block + i as u32, *byte);
    }
    e.mem.set_u32(list + 0x10, block);
    e.mem.set_u8(list + 4, flags);
    list
}

fn movie_scene(e: &mut Engine, audio_flag: bool) {
    e.register_double(BS_AUDIO_Q_INSTANCE, |_, _| 0xa000u32.into_ret());
    e.register_double(AUDIO_GET_FLAG, move |_, _| audio_flag.into_ret());
    for function in [
        AUDIO_SET_MULTI_THREADED,
        AUDIO_MUTE_TYPE,
        SET_AUDIO_MASK,
        IO_MANAGER_BEFORE_MOVIE,
        IO_MANAGER_AFTER_MOVIE,
        MOVIE_PLAYER_PLAY,
    ] {
        e.register_double(function, |_, _| Ret::default());
    }
    e.set_global(IO_MANAGER, 0x7777u32);
    e.set_global(MOVIE_PLAYER, 0x6666u32);
}

fn utility_set_player(e: &mut Engine) -> u32 {
    let existing: u32 = e.global(UTILITY_PLAYER);
    if existing != 0 {
        return existing;
    }
    let player_object = utility_object(e);
    e.set_global(UTILITY_PLAYER, player_object);
    player_object
}

fn engine3(e: &mut Engine) {
    engine2(e);
    e.map(0x0126_f000, 0x1000);
    e.map(0x0120_2000, 0x1000);
    e.register_double(V_NONZERO, |_, _| 1u32.into_ret());
    e.register_double(V_HIT_INITIALISED, |_, _| true.into_ret());
    e.register_double(V_HIT_FAILED, |_, _| false.into_ret());
    e.register_double(V_HIT_DESTROY, |_, _| Ret::default());
}

fn menu_target_doubles(e: &mut Engine) {
    e.register_double(GENERAL_GET_BASE_FORM, |e, a| {
        e.mem.u32(a[0] + 0x20).into_ret()
    });
    e.register_double(TALKING_ACTIVATOR_GET_SPEAKER, |e, a| {
        e.mem.u32(a[0] + 0x90).into_ret()
    });
    e.register_double(REFERENCE_GET_FIELD_6C, |e, a| {
        e.mem.u32(a[0] + 0x6c).into_ret()
    });
    e.register_double(REFERENCE_GET_BYTE_81, |e, a| {
        e.mem.u8(a[0] + 0x81).into_ret()
    });

    e.register_double(GENERAL_DYNAMIC_CAST, |e, a| {
        if a[0] != 0 && e.mem.u32(a[0] + 0x94) == 0xac71 {
            a[0].into_ret()
        } else {
            Ret::default()
        }
    });
}

fn placed_form(e: &mut Engine, kind: u8) -> u32 {
    let form = quest_object_with(e, &[(0xe4, QUEST_V_TRUE)]);
    e.mem.set_u8(form + 4, kind);
    form
}

fn prepare_change_attribute_accepts_attributes_5_to_11(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine3(e);
    let (attribute, _expected) = [
        (-1i32, false),
        (4, false),
        (5, true),
        (11, true),
        (12, false),
    ][0];
    if stage == 0 {
        return args![attribute].to_vec();
    }

    e.call(0x005d_1260, &args![attribute]);

    let (attribute, _expected) = [
        (-1i32, false),
        (4, false),
        (5, true),
        (11, true),
        (12, false),
    ][1];
    if stage == 1 {
        return args![attribute].to_vec();
    }

    e.call(0x005d_1260, &args![attribute]);

    let (attribute, _expected) = [
        (-1i32, false),
        (4, false),
        (5, true),
        (11, true),
        (12, false),
    ][2];
    if stage == 2 {
        return args![attribute].to_vec();
    }

    e.call(0x005d_1260, &args![attribute]);

    let (attribute, _expected) = [
        (-1i32, false),
        (4, false),
        (5, true),
        (11, true),
        (12, false),
    ][3];
    if stage == 3 {
        return args![attribute].to_vec();
    }

    e.call(0x005d_1260, &args![attribute]);

    let (attribute, _expected) = [
        (-1i32, false),
        (4, false),
        (5, true),
        (11, true),
        (12, false),
    ][4];
    args![attribute].to_vec()
}

fn prepare_show_character_creation_opens_the_menu_for_the_first_or_the_third_value(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    world_engine(e);
    e.register_double(OPEN_CHARGEN_MENU, |_, _| Ret::default());
    let this_obj = world_object(e);
    let a = world_command(e, this_obj);
    e.register_double(QUEST_PARSE_PARAMETERS, |e, a| {
        for _slot in &a[7..10] {}
        e.mem.set_u32(a[7], 4);
        e.mem.set_u32(a[9], 9);
        true.into_ret()
    });
    world_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_7150, &args![a]);

    world_parse_gives(e, true, &[0, 7, 9]);
    world_start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_7150, &args![a]);

    world_parse_gives(e, true, &[u32::MAX, 7, 0]);
    world_start_log(e);
    args![a].to_vec()
}

fn prepare_show_character_creation_alternate_opens_the_menu_with_the_second_flag(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    world_engine(e);
    e.register_double(OPEN_CHARGEN_MENU, |_, _| Ret::default());
    let this_obj = world_object(e);
    let a = world_command(e, this_obj);
    world_parse_gives(e, true, &[4, 0, 0]);
    world_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_71f0, &args![a]);

    world_parse_gives(e, true, &[0, 0, 6]);
    world_start_log(e);
    args![a].to_vec()
}

fn prepare_rotating_entry_indexes_the_table_modulo_ten(e: &mut Engine, stage: u32) -> Vec<u32> {
    utility_engine(e);
    if stage == 0 {
        return args![0u32].to_vec();
    }

    e.call(0x005d_8550, &args![0u32]);
    if stage == 1 {
        return args![13u32].to_vec();
    }

    e.call(0x005d_8550, &args![13u32]);
    if stage == 2 {
        return args![9u32].to_vec();
    }

    e.call(0x005d_8550, &args![9u32]);
    if stage == 3 {
        return args![10u32].to_vec();
    }

    e.call(0x005d_8550, &args![10u32]);
    args![0xffff_ffffu32].to_vec()
}

fn prepare_report_argument_error_calls_error_without_arguments(e: &mut Engine) -> Vec<u32> {
    world_engine(e);
    e.register_double(ERROR_REPORT, |_, _| Ret::default());
    let this_obj = world_object(e);
    let a = world_command(e, this_obj);
    world_start_log(e);
    args![a].to_vec()
}

fn prepare_position_copy(e: &mut Engine) -> Vec<u32> {
    dialog_engine_c(e);
    let source = e.mem.alloc(0x20);
    let out = e.mem.alloc(0x10);
    for i in 0..3 {
        e.mem.set_u32(source + 4 + 4 * i, 0x100 + i);
    }
    e.mem.set_u32(source, 0xdead);
    e.mem.set_u32(source + 0x10, 0xbeef);
    args![source, out].to_vec()
}

fn prepare_swap_texture_on_ref_loads_the_texture_into_the_properties(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine2(e);
    let setup = swap_texture_setup(e, 10, true, true);
    let a = command(e, 0);
    parse_gives_texts(e, setup.reference, &["Node01", "face"]);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_f860, &args![a]);
    let parse_words = calls(e, QUEST_PARSE_PARAMETERS).remove(0);

    let (_node_name, _texture_name) = (parse_words[8], parse_words[9]);

    let (shader_type, _passes) = [(7, false), (8, true), (12, true), (13, false), (-1, false)][0];

    engine2(e);
    let setup = swap_texture_setup(e, shader_type, true, false);
    parse_gives_texts(e, setup.reference, &["Node01", "face"]);
    start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005c_f860, &args![a]);

    let (shader_type, _passes) = [(7, false), (8, true), (12, true), (13, false), (-1, false)][1];

    engine2(e);
    let setup = swap_texture_setup(e, shader_type, true, false);
    parse_gives_texts(e, setup.reference, &["Node01", "face"]);
    start_log(e);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005c_f860, &args![a]);

    let (shader_type, _passes) = [(7, false), (8, true), (12, true), (13, false), (-1, false)][2];

    engine2(e);
    let setup = swap_texture_setup(e, shader_type, true, false);
    parse_gives_texts(e, setup.reference, &["Node01", "face"]);
    start_log(e);
    if stage == 3 {
        return args![a].to_vec();
    }

    e.call(0x005c_f860, &args![a]);

    let (shader_type, _passes) = [(7, false), (8, true), (12, true), (13, false), (-1, false)][3];

    engine2(e);
    let setup = swap_texture_setup(e, shader_type, true, false);
    parse_gives_texts(e, setup.reference, &["Node01", "face"]);
    start_log(e);
    if stage == 4 {
        return args![a].to_vec();
    }

    e.call(0x005c_f860, &args![a]);

    let (shader_type, _passes) = [(7, false), (8, true), (12, true), (13, false), (-1, false)][4];

    engine2(e);
    let setup = swap_texture_setup(e, shader_type, true, false);
    parse_gives_texts(e, setup.reference, &["Node01", "face"]);
    start_log(e);
    if stage == 5 {
        return args![a].to_vec();
    }

    e.call(0x005c_f860, &args![a]);

    engine2(e);
    let setup = swap_texture_setup(e, 10, false, true);
    parse_gives_texts(e, setup.reference, &["Node01", "face"]);
    start_log(e);
    args![a].to_vec()
}

fn prepare_swap_texture_on_ref_needs_both_texts_and_a_node(e: &mut Engine, stage: u32) -> Vec<u32> {
    let a = ScriptArgs {
        param_info: 1,
        script_data: 2,
        this_obj: Ptr::NULL,
        containing_obj: Ptr::NULL,
        script_obj: Ptr::new(5),
        event_list: 6,
        result: Ptr::NULL,
        opcode_offset: 8,
    };

    let texts = [["", "face"], ["Node01", ""]][0];

    engine2(e);
    let setup = swap_texture_setup(e, 10, true, true);
    parse_gives_texts(e, setup.reference, &texts);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_f860, &args![a]);

    let texts = [["", "face"], ["Node01", ""]][1];

    engine2(e);
    let setup = swap_texture_setup(e, 10, true, true);
    parse_gives_texts(e, setup.reference, &texts);
    start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005c_f860, &args![a]);

    engine2(e);
    swap_texture_setup(e, 10, true, true);
    parse_gives(e, false, &[]);
    start_log(e);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005c_f860, &args![a]);

    engine2(e);
    let setup = swap_texture_setup(e, 10, true, true);
    e.register_double(V_FIND_NODE, |_, _| Ret::default());
    parse_gives_texts(e, setup.reference, &["Node01", "face"]);
    start_log(e);
    if stage == 3 {
        return args![a].to_vec();
    }

    e.call(0x005c_f860, &args![a]);

    parse_gives_texts(e, 0, &["Node01", "face"]);
    if stage == 4 {
        return args![a].to_vec();
    }

    e.call(0x005c_f860, &args![a]);
    parse_gives_texts(e, setup.reference, &["Node01", "face"]);
    e.register_double(V_GET_3D, |_, _| Ret::default());
    start_log(e);
    args![a].to_vec()
}

fn prepare_get_default_open_echoes_the_result_when_the_condition_function_succeeds(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine2(e);
    let this_obj = object(e);
    let a = command(e, this_obj);
    e.register_double(GET_DEFAULT_OPEN_CONDITION, |e, a| {
        e.mem.set_f64(a[3], 1.0);
        true.into_ret()
    });
    set_echo(e, true);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_eb90, &args![a]);

    let mut expected = vec![MSG_GET_DEFAULT_OPEN];
    expected.extend(double_words(1.0));

    set_echo(e, false);
    start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005c_eb90, &args![a]);

    e.register_double(GET_DEFAULT_OPEN_CONDITION, |_, _| false.into_ret());
    set_echo(e, true);
    start_log(e);
    args![a].to_vec()
}

fn prepare_float_command_returns_the_float_in_the_block(e: &mut Engine, stage: u32) -> Vec<u32> {
    quest_engine(e);
    let mut a = script(e, 0);
    a.event_list = event_list(e, &[0; 8], 0);
    let block = e.mem.u32(a.event_list + 0x10);
    e.mem.set_f32(block + 4, 2.5);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_43a0, &args![a]);

    a.event_list = 0;
    args![a].to_vec()
}

fn prepare_show_love_tester_menu_picks_the_variant_by_the_parse(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine2(e);
    e.register_double(LOVE_TESTER_MENU_CREATE, |_, _| Ret::default());
    e.register_double(LOVE_TESTER_MENU_CREATE_OV2, |_, _| Ret::default());
    let this_obj = object(e);
    let a = command(e, this_obj);
    parse_gives(e, true, &[0x42]);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_f5e0, &args![a]);

    set_player(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005c_f5e0, &args![a]);

    parse_gives(e, false, &[]);
    start_log(e);
    args![a].to_vec()
}

fn prepare_show_special_book_menu_picks_the_variant_by_the_parse(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine2(e);
    e.register_double(SPECIAL_BOOK_MENU_CREATE, |_, _| Ret::default());
    e.register_double(SPECIAL_BOOK_MENU_CREATE_OV2, |_, _| Ret::default());
    let this_obj = object(e);
    let a = command(e, this_obj);
    parse_gives(e, true, &[9]);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_efe0, &args![a]);

    set_player(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005c_efe0, &args![a]);

    parse_gives(e, false, &[]);
    start_log(e);
    args![a].to_vec()
}

fn prepare_player_byte_command_stores_whether_the_number_is_positive(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    quest_engine(e);
    let player = e.mem.alloc(0x300);
    e.set_global(QUEST_PLAYER, player);
    let a = script(e, 0x40);
    let (number, _expected) = [
        (5u32, 1u8),
        (1, 1),
        (0, 0),
        (0xffff_ffff, 0),
        (0x8000_0000, 0),
    ][0];

    e.mem.set_u8(player + 0x240, 0xaa);
    quest_parse_gives(e, true, &[number]);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_6ad0, &args![a]);

    let (number, _expected) = [
        (5u32, 1u8),
        (1, 1),
        (0, 0),
        (0xffff_ffff, 0),
        (0x8000_0000, 0),
    ][1];

    e.mem.set_u8(player + 0x240, 0xaa);
    quest_parse_gives(e, true, &[number]);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005c_6ad0, &args![a]);

    let (number, _expected) = [
        (5u32, 1u8),
        (1, 1),
        (0, 0),
        (0xffff_ffff, 0),
        (0x8000_0000, 0),
    ][2];

    e.mem.set_u8(player + 0x240, 0xaa);
    quest_parse_gives(e, true, &[number]);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005c_6ad0, &args![a]);

    let (number, _expected) = [
        (5u32, 1u8),
        (1, 1),
        (0, 0),
        (0xffff_ffff, 0),
        (0x8000_0000, 0),
    ][3];

    e.mem.set_u8(player + 0x240, 0xaa);
    quest_parse_gives(e, true, &[number]);
    if stage == 3 {
        return args![a].to_vec();
    }

    e.call(0x005c_6ad0, &args![a]);

    let (number, _expected) = [
        (5u32, 1u8),
        (1, 1),
        (0, 0),
        (0xffff_ffff, 0),
        (0x8000_0000, 0),
    ][4];

    e.mem.set_u8(player + 0x240, 0xaa);
    quest_parse_gives(e, true, &[number]);
    if stage == 4 {
        return args![a].to_vec();
    }

    e.call(0x005c_6ad0, &args![a]);

    e.mem.set_u8(player + 0x240, 0xaa);
    quest_parse_gives(e, false, &[]);
    args![a].to_vec()
}

fn prepare_add_note_passes_the_echo_byte(e: &mut Engine, stage: u32) -> Vec<u32> {
    world_engine(e);
    let _ = world_set_player(e);
    let a = world_command(e, 0);
    e.register_double(PLAYER_ADD_NOTE, |_, _| Ret::default());
    world_parse_gives(e, true, &[0x3300]);
    world_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_5230, &args![a]);

    world_set_echo(e, true);
    world_start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_5230, &args![a]);

    world_parse_gives(e, true, &[0]);
    world_start_log(e);
    args![a].to_vec()
}

fn prepare_add_achievement_unlocks_unless_disabled(e: &mut Engine, stage: u32) -> Vec<u32> {
    world_engine(e);
    let this_obj = world_object(e);
    let a = world_command(e, this_obj);
    e.register_double(AWARDS_QUERY_INSTANCE, |_, _| 0x6000u32.into_ret());
    e.register_double(AWARDS_UNLOCK, |_, _| Ret::default());
    world_parse_gives(e, true, &[12]);
    world_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_3b20, &args![a]);
    world_assert_parsed(e, this_obj);

    e.set_global(AWARDS_DISABLED, 1u8);
    world_start_log(e);
    args![a].to_vec()
}

fn prepare_unlock_with_active_patch(e: &mut Engine) -> Vec<u32> {
    world_engine(e);
    let this_obj = world_object(e);
    let a = world_command(e, this_obj);
    e.register_double(AWARDS_QUERY_INSTANCE, |_, _| 0x6000u32.into_ret());
    e.register_double(AWARDS_UNLOCK, |_, _| Ret::default());
    world_parse_gives(e, true, &[12]);
    e.set_global(AWARDS_DISABLED, 1u8);
    jip_fixes_on(e);
    world_start_log(e);
    args![a].to_vec()
}

fn prepare_check_cell_argument_calls_the_cell_with_the_second_word(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine3(e);
    e.register_double(CELL_CONDITION, |_, _| Ret::default());
    e.register_double(GENERAL_GET_BASE_FORM, |_, _| 0x4242u32.into_ret());
    set_player(e);
    let a = command(e, 0);
    parse_gives(e, true, &[0x1111, 0x2222]);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_17f0, &args![a]);
    assert_parsed(e, 0);

    parse_gives(e, true, &[0x1111]);
    start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_17f0, &args![a]);

    parse_gives(e, true, &[0, 0x2222]);
    start_log(e);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005d_17f0, &args![a]);

    parse_gives(e, false, &[]);
    args![a].to_vec()
}

fn prepare_save_game_saves_under_the_given_name(e: &mut Engine, stage: u32) -> Vec<u32> {
    quest_engine(e);
    e.set_global(SAVE_LOAD_MANAGER, 0x3a9eu32);
    parse_save_name(e, 1);
    let saved: SavedCalls = Default::default();
    let log = saved.clone();
    e.register_double(SAVE_GAME, move |e, a| {
        log.borrow_mut().push((a.to_vec(), e.mem.cstr(a[1])));
        Ret::default()
    });
    let a = script(e, 0);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_5440, &args![a]);
    let saved_calls = saved.borrow();

    drop(saved_calls);

    parse_save_name(e, 0);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005c_5440, &args![a]);

    e.register_double(QUEST_PARSE_PARAMETERS, |_, _| false.into_ret());
    args![a].to_vec()
}

fn prepare_save_game_variant_passes_an_extra_one(e: &mut Engine, stage: u32) -> Vec<u32> {
    quest_engine(e);
    e.set_global(SAVE_LOAD_MANAGER, 0x3a9eu32);
    parse_save_name(e, 5);
    accept(e, &[SAVE_GAME_WITH_FLAG]);
    let a = script(e, 0);
    quest_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_54d0, &args![a]);
    let _ = &quest_calls(e, SAVE_GAME_WITH_FLAG)[0];

    e.register_double(QUEST_PARSE_PARAMETERS, |_, _| false.into_ret());
    args![a].to_vec()
}

fn prepare_open_barter_menu_opens_the_barter_menu_on_the_menu_target(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine2(e);
    menu_target_doubles(e);
    e.register_double(BARTER_MENU_CREATE, |_, _| Ret::default());
    let player = set_player(e);
    parse_gives(e, true, &[7]);

    let activator = object(e);
    e.mem.set_u32(activator + 0x94, 0xac71);
    e.mem.set_u32(activator + 0x90, 0x3333);
    let object_ref = menu_reference(e, false, false);
    e.mem.set_u32(object_ref + 0x20, activator);
    let a = command(e, object_ref);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_eeb0, &args![a]);

    let other = object(e);
    e.mem.set_u32(object_ref + 0x20, other);
    start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005c_eeb0, &args![a]);

    let actor = menu_reference(e, true, true);
    let a = command(e, actor);
    start_log(e);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005c_eeb0, &args![a]);

    let creature = menu_reference(e, true, false);
    let member = object(e);
    let member_base = object(e);
    e.mem.set_u32(creature + 0x6c, member);
    e.mem.set_u32(member + 0x20, member_base);
    e.mem.set_u32(member_base + 0x90, 0x4444);
    let a = command(e, creature);
    start_log(e);
    if stage == 3 {
        return args![a].to_vec();
    }

    e.call(0x005c_eeb0, &args![a]);

    e.mem.set_u8(creature + 0x81, 1);
    if stage == 4 {
        return args![a].to_vec();
    }

    e.call(0x005c_eeb0, &args![a]);

    let this_obj = [player, 0][0];

    let a = command(e, this_obj);
    start_log(e);
    if stage == 5 {
        return args![a].to_vec();
    }

    e.call(0x005c_eeb0, &args![a]);

    let this_obj = [player, 0][1];

    let a = command(e, this_obj);
    start_log(e);
    if stage == 6 {
        return args![a].to_vec();
    }

    e.call(0x005c_eeb0, &args![a]);

    parse_gives(e, false, &[]);
    let a = command(e, actor);
    start_log(e);
    args![a].to_vec()
}

fn prepare_check_cell_ownership_asks_the_cell_ownership_condition(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine3(e);
    e.register_double(GET_CELL_OWNERSHIP_CONDITION, |_, _| true.into_ret());
    e.register_double(GENERAL_GET_BASE_FORM, |_, _| 0x4242u32.into_ret());
    set_player(e);
    let this_obj = object(e);
    let a = command(e, this_obj);
    e.mem.set_f64(a.result.addr(), 9.0);
    parse_gives(e, true, &[0x1111, 0x2222]);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_1760, &args![a]);
    assert_parsed(e, this_obj);

    parse_gives(e, true, &[0x1111]);
    start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_1760, &args![a]);

    e.mem.set_f64(a.result.addr(), 9.0);
    parse_gives(e, false, &[]);
    start_log(e);
    args![a].to_vec()
}

fn prepare_copy_save_games_compares_the_argument_with_ms(e: &mut Engine, stage: u32) -> Vec<u32> {
    quest_engine(e);
    e.register_double(WORLD_STRING_COPY, |e, a| {
        let text = e.mem.cstr(a[1]);
        e.mem.set_cstr(a[0], &text);
        Ret::default()
    });
    e.register_double(STRING_COMPARE_NO_CASE, |e, a| {
        let (x, y) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
        let (x, y) = (x.to_ascii_lowercase(), y.to_ascii_lowercase());
        (x.cmp(&y) as i32 as u32).into_ret()
    });
    accept(e, &[COPY_SAVE_GAMES]);
    e.set_global(SAVE_LOAD_MANAGER, 0x3a9eu32);
    e.mem.set_cstr(TEXT_MS, b"ms");
    let a = script(e, 0);
    let (argument, _expected) = [(&b"MS"[..], 1u32), (b"pc", 0), (b"", 0)][0];

    e.register_double(QUEST_PARSE_PARAMETERS, move |e, a| {
        e.mem.set_cstr(a[7], argument);
        true.into_ret()
    });
    quest_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_55d0, &args![a]);

    let (argument, _expected) = [(&b"MS"[..], 1u32), (b"pc", 0), (b"", 0)][1];

    e.register_double(QUEST_PARSE_PARAMETERS, move |e, a| {
        e.mem.set_cstr(a[7], argument);
        true.into_ret()
    });
    quest_start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005c_55d0, &args![a]);

    let (argument, _expected) = [(&b"MS"[..], 1u32), (b"pc", 0), (b"", 0)][2];

    e.register_double(QUEST_PARSE_PARAMETERS, move |e, a| {
        e.mem.set_cstr(a[7], argument);
        true.into_ret()
    });
    quest_start_log(e);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005c_55d0, &args![a]);

    e.set_global(SAVE_LOAD_MANAGER, 0u32);
    quest_start_log(e);
    if stage == 3 {
        return args![a].to_vec();
    }

    e.call(0x005c_55d0, &args![a]);

    e.register_double(QUEST_PARSE_PARAMETERS, |_, _| false.into_ret());
    args![a].to_vec()
}

fn prepare_mod_pc_attribute_adds_to_the_players_attributes_5_to_11(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine3(e);
    let player = set_player(e);
    let table = e.mem.alloc(0x40);
    e.mem.set_u32(table, V_ATTRIBUTE);
    e.mem.set_u32(player + 0xa4, table);
    e.register_double(V_ATTRIBUTE, |_, _| 40u32.into_ret());
    e.register_double(PLAYER_SET_ACTOR_BASE_VALUE, |_, _| Ret::default());
    let a = command(e, 0);
    parse_gives(e, true, &[5, 0xffff_fffd]);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_11b0, &args![a]);
    assert_parsed(e, 0);

    parse_gives(e, true, &[4, 1]);
    start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_11b0, &args![a]);
    parse_gives(e, true, &[12, 1]);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005d_11b0, &args![a]);

    parse_gives(e, false, &[]);
    args![a].to_vec()
}

fn prepare_show_caravan_menu_opens_on_the_menu_target(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine2(e);
    menu_target_doubles(e);
    e.register_double(CARAVAN_MENU_CREATE, |_, _| Ret::default());
    e.register_double(UTILITY_LOG_STUB, |_, _| Ret::default());
    let player = set_player(e);
    let actor = menu_reference(e, true, true);
    let a = command(e, actor);
    parse_gives(e, true, &[0x10, 0x20, 0x3f80_0000]);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_f250, &args![a]);

    parse_gives(e, true, &[0, 0x20, 0]);
    start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005c_f250, &args![a]);
    parse_gives(e, true, &[0x10, 0x20, 0]);
    let this_obj = [player, 0][0];

    let a = command(e, this_obj);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005c_f250, &args![a]);

    let this_obj = [player, 0][1];

    let a = command(e, this_obj);
    if stage == 3 {
        return args![a].to_vec();
    }

    e.call(0x005c_f250, &args![a]);

    parse_gives(e, false, &[]);
    if stage == 4 {
        return args![a].to_vec();
    }

    e.call(0x005c_f250, &args![a]);

    e.set_global(PLAYER, 0u32);
    start_log(e);
    args![a].to_vec()
}

fn prepare_set_actor_options_calls_the_actor_method_with_the_nine_values(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    world_engine(e);
    e.register_double(V_SLOT_434, |_, _| Ret::default());
    let actor = actor_with(e, &[(WORLD_ACTOR_SLOT_434, V_SLOT_434)]);
    let a = world_command(e, actor);
    e.register_double(SET_ACTOR_OPTIONS, |_, _| Ret::default());
    e.register_double(QUEST_PARSE_PARAMETERS, |e, a| {
        let _initial: Vec<u32> = (7..16).map(|i| e.mem.u32(a[i])).collect();

        for (i, value) in [10u32, 11, 12, 13, 0, 5, 0, 8, 19].iter().enumerate() {
            e.mem.set_u32(a[7 + i], *value);
        }
        true.into_ret()
    });
    world_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_7a30, &args![a]);

    let plain = non_actor_with(e, &[]);
    let a = world_command(e, plain);
    world_start_log(e);
    args![a].to_vec()
}

fn prepare_update_base_form_calls_the_method_for_a_base_form_of_the_checked_type(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    world_engine(e);
    let this_obj = world_object(e);
    let a = world_command(e, this_obj);
    e.register_double(GENERAL_GET_BASE_FORM, |_, _| 0xf0f0u32.into_ret());
    e.register_double(FORM_TYPE_CHECKED_METHOD, |_, _| Ret::default());
    e.register_double(GENERAL_FORM_TYPE, |_, _a| 0xaaaa_aa16u32.into_ret());
    world_parse_gives(e, true, &[0x55]);
    world_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_4cc0, &args![a]);
    world_assert_parsed(e, this_obj);

    e.register_double(GENERAL_FORM_TYPE, |_, _| 0x15u32.into_ret());
    world_start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_4cc0, &args![a]);

    e.register_double(GENERAL_FORM_TYPE, |_, _| 0x16u32.into_ret());
    world_parse_gives(e, false, &[0x66]);
    world_start_log(e);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005d_4cc0, &args![a]);

    let a = world_command(e, 0);
    world_start_log(e);
    args![a].to_vec()
}

fn prepare_set_combat_action_cost_reports_the_action(e: &mut Engine, stage: u32) -> Vec<u32> {
    world_engine(e);
    let this_obj = world_object(e);
    let a = world_command(e, this_obj);
    e.register_double(QUEST_PARSE_PARAMETERS, |e, a| {
        e.mem.set_cstr(a[7], b"flee");
        e.mem.set_f32(a[8], 1.5);
        true.into_ret()
    });
    e.register_double(COMBAT_ACTION_SET_COST, |_e, _a| true.into_ret());
    world_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_5780, &args![a]);
    let _ = world_calls(e, COMBAT_ACTION_SET_COST)[0][0];

    world_set_echo(e, true);
    world_start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_5780, &args![a]);
    let [_low, _high] = f64_words(1.5);

    e.register_double(COMBAT_ACTION_SET_COST, |_, _| false.into_ret());
    world_start_log(e);
    args![a].to_vec()
}

fn prepare_toggle_decal_rendering_flips_the_flag(e: &mut Engine, stage: u32) -> Vec<u32> {
    world_engine(e);
    let owner = e.mem.alloc(0x200);
    let world_object = e.mem.alloc(0x200);
    e.set_global(DECAL_OWNER, owner);
    e.register_double(DECAL_OWNER_OBJECT, move |_, _| world_object.into_ret());
    e.register_double(DECAL_RENDERING_GET, |e, a| {
        e.mem.u8(a[0] + 0x16c).into_ret()
    });
    e.register_double(DECAL_RENDERING_SET, |e, a| {
        e.mem.set_u8(a[0] + 0x16c, a[1] as u8);
        Ret::default()
    });
    let this_obj = world_object_with(e, &[]);
    let a = world_command(e, this_obj);
    world_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_7850, &args![a]);

    world_start_log(e);
    args![a].to_vec()
}

fn prepare_place_at_me_command_stores_the_id_of_the_placed_reference(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = place_engine(e);
    e.register_double(QUEST_PUT_NUMERIC_ID_IN_DOUBLE, |e, a| {
        let id = e.mem.u32(a[0]);
        e.mem.set_f64(a[1], id as f64 + 0.5);
        Ret::default()
    });
    let reference = placing_reference(e, [1.0, 2.0, 3.0], 0);
    let form = placed_form(e, 0x28);

    quest_parse_gives(e, true, &[form, 2, 0, 0]);
    let a = script(e, reference);
    e.mem.set_f64(a.result.addr(), 9.0);
    quest_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_4a70, &args![a]);

    let _ = &quest_calls(e, QUEST_PARSE_PARAMETERS)[0];

    quest_parse_gives(e, true, &[0, 1, 0, 0]);
    e.mem.set_f64(a.result.addr(), 9.0);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005c_4a70, &args![a]);

    quest_parse_gives(e, false, &[]);
    e.mem.set_f64(a.result.addr(), 9.0);
    args![a].to_vec()
}

fn prepare_place_at_me_command_defaults_to_one_reference(e: &mut Engine) -> Vec<u32> {
    let _ = place_engine(e);
    e.register_double(QUEST_PUT_NUMERIC_ID_IN_DOUBLE, |_, _| Ret::default());
    let reference = placing_reference(e, [1.0, 2.0, 3.0], 0);
    let form = placed_form(e, 0x28);

    e.register_double(QUEST_PARSE_PARAMETERS, move |e, a| {
        e.mem.set_u32(a[7], form);
        true.into_ret()
    });
    let a = script(e, reference);
    args![a].to_vec()
}

fn prepare_set_processing_flag_sets_the_processing_byte_of_an_actor(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    world_engine(e);
    let actor = actor_with(e, &[]);
    let a = world_command(e, actor);
    world_parse_gives(e, true, &[5]);
    world_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_6a60, &args![a]);
    world_assert_parsed(e, actor);

    world_parse_gives(e, true, &[0]);
    world_set_echo(e, true);
    world_start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_6a60, &args![a]);

    world_parse_gives(e, true, &[1]);
    world_start_log(e);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005d_6a60, &args![a]);

    e.register_double(GENERAL_DYNAMIC_CAST, |_, _| Ret::default());
    e.mem.set_u8(actor + 0xbc, 9);
    if stage == 3 {
        return args![a].to_vec();
    }

    e.call(0x005d_6a60, &args![a]);

    let plain = non_actor_with(e, &[]);
    let a = world_command(e, plain);
    world_start_log(e);
    if stage == 4 {
        return args![a].to_vec();
    }

    e.call(0x005d_6a60, &args![a]);

    let a = world_command(e, actor);
    world_parse_gives(e, false, &[]);
    args![a].to_vec()
}

fn prepare_char_controller_shape_switches_between_zero_and_one(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine_b(e);
    e.register_double(GENERAL_DYNAMIC_CAST, |_, a| {
        (if a[0] == 0x66 { 0u32 } else { a[0] + 1 }).into_ret()
    });
    let controller = e.mem.alloc(0x600);
    e.register_double(MOBILE_OBJECT_GET_CHAR_CONTROLLER, move |_, a| {
        (if a[0] == 0x41 { controller } else { 0 }).into_ret()
    });
    general_accept(e, &[CHAR_CONTROLLER_SET_SHAPE_TYPE]);
    let (before, _after) = [(0u32, 1u32), (1, 0), (2, 2)][0];

    e.mem.set_u32(controller + 0x59c, before);
    general_start_log(e);
    if stage == 0 {
        return args![general_script(0x40)].to_vec();
    }

    e.call(0x005b_9260, &args![general_script(0x40)]);

    let (before, _after) = [(0u32, 1u32), (1, 0), (2, 2)][1];

    e.mem.set_u32(controller + 0x59c, before);
    general_start_log(e);
    if stage == 1 {
        return args![general_script(0x40)].to_vec();
    }

    e.call(0x005b_9260, &args![general_script(0x40)]);

    let (before, _after) = [(0u32, 1u32), (1, 0), (2, 2)][2];

    e.mem.set_u32(controller + 0x59c, before);
    general_start_log(e);
    if stage == 2 {
        return args![general_script(0x40)].to_vec();
    }

    e.call(0x005b_9260, &args![general_script(0x40)]);

    e.call(0x005b_92e0, &args![Ptr::<()>::new(controller)]);

    let this_obj = [0, 0x66, 0x50][0];

    general_start_log(e);
    if stage == 3 {
        return args![general_script(this_obj)].to_vec();
    }

    e.call(0x005b_9260, &args![general_script(this_obj)]);

    let this_obj = [0, 0x66, 0x50][1];

    general_start_log(e);
    if stage == 4 {
        return args![general_script(this_obj)].to_vec();
    }

    e.call(0x005b_9260, &args![general_script(this_obj)]);

    let this_obj = [0, 0x66, 0x50][2];

    general_start_log(e);
    args![general_script(this_obj)].to_vec()
}

fn prepare_form_type_command_compares_the_type_name_with_the_argument(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    quest_engine(e);
    e.register_double(STRING_COMPARE, |e, a| {
        let (x, y) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
        (x.cmp(&y) as i32 as u32).into_ret()
    });

    e.register_double(QUEST_PARSE_PARAMETERS, |e, a| {
        e.mem.set_cstr(a[7], b"ARMO");
        true.into_ret()
    });

    let name = e.mem.alloc(8);
    e.mem.set_cstr(name, b"ARMO");
    e.mem.set_u32(FORM_TYPE_NAMES + 0x28 * 12, name);
    let base = e.mem.alloc(0x20);
    e.mem.set_u8(base + 4, 0x28);
    let reference = e.mem.alloc(0x40);
    e.mem.set_u32(reference + 0x20, base);
    let a = script(e, reference);
    quest_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_4940, &args![a]);

    e.mem.set_u8(base + 4, 0x29);
    let other = e.mem.alloc(8);
    e.mem.set_cstr(other, b"WEAP");
    e.mem.set_u32(FORM_TYPE_NAMES + 0x29 * 12, other);
    let tls = e.tls();
    e.mem.set_u8(tls + QUEST_TLS_ECHO, 1);
    quest_start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005c_4940, &args![a]);

    e.register_double(QUEST_PARSE_PARAMETERS, |_, _| false.into_ret());
    e.mem.set_f64(a.result.addr(), 5.0);
    args![a].to_vec()
}

fn prepare_set_player_flags_sets_the_players_flags(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine3(e);
    let player = set_player(e);
    let a = command(e, 0);
    let _ = |e: &Engine| (e.mem.u8(player + 0x66d), e.mem.u8(player + 0x66e));

    e.mem.set_u8(player + 0x66d, 0b11);
    parse_gives(e, true, &[]);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_13e0, &args![a]);
    assert_parsed(e, 0);

    e.mem.set_u8(player + 0x66d, 0b01);
    parse_gives(e, true, &[0, 0, 1]);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_13e0, &args![a]);

    e.mem.set_u8(player + 0x66d, 0);
    e.mem.set_u8(player + 0x66e, 0);
    parse_gives(e, true, &[1, 0, 1]);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005d_13e0, &args![a]);

    parse_gives(e, true, &[1, 1, 0]);
    if stage == 3 {
        return args![a].to_vec();
    }

    e.call(0x005d_13e0, &args![a]);

    parse_gives(e, false, &[]);
    args![a].to_vec()
}

fn prepare_stop_magic_shader_removes_the_shader_and_prints_without_the_echo_flag(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine3(e);
    let _ = magic_scene(e, true);
    e.register_double(PROCESS_LISTS_FINISH_MAGIC_SHADER, |_, _| Ret::default());
    let reference = object(e);
    let a = command(e, reference);
    parse_gives(e, true, &[0x3131]);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_2130, &args![a]);
    assert_parsed(e, reference);

    e.register_double(WORLD_GET_REFERENCE_NAME, |_, _| Ret::default());
    let b = command(e, 0);
    start_log(e);
    if stage == 1 {
        return args![b].to_vec();
    }

    e.call(0x005d_2130, &args![b]);

    parse_gives(e, false, &[]);
    start_log(e);
    args![a].to_vec()
}

fn prepare_script_set_angle_base_converts_degrees_and_updates_the_node(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    dialog_engine_b(e);
    let (reference, _node) = rotation_engine(e);
    let _ = (90.0f32 as f64 * f64::from_bits(0x3f91_df46_a000_0000)) as f32;
    let (axis, _offset) = [(b'X', 0x24), (b'Y', 0x28), (b'Z', 0x2c)][0];

    dialog_start_log(e);
    if stage == 0 {
        return args![reference, axis as u32, 90.0f32].to_vec();
    }

    e.call(0x005c_0b10, &args![reference, axis as u32, 90.0f32]);

    let (axis, _offset) = [(b'X', 0x24), (b'Y', 0x28), (b'Z', 0x2c)][1];

    dialog_start_log(e);
    if stage == 1 {
        return args![reference, axis as u32, 90.0f32].to_vec();
    }

    e.call(0x005c_0b10, &args![reference, axis as u32, 90.0f32]);

    let (axis, _offset) = [(b'X', 0x24), (b'Y', 0x28), (b'Z', 0x2c)][2];

    dialog_start_log(e);
    if stage == 2 {
        return args![reference, axis as u32, 90.0f32].to_vec();
    }

    e.call(0x005c_0b10, &args![reference, axis as u32, 90.0f32]);

    let table = e.mem.u32(reference);
    e.mem.set_u32(table + 0x1e4, DIALOG_V_TRUE);
    dialog_start_log(e);
    if stage == 3 {
        return args![reference, b'X' as u32, 1.0f32].to_vec();
    }

    e.call(0x005c_0b10, &args![reference, b'X' as u32, 1.0f32]);

    dialog_start_log(e);
    if stage == 4 {
        return args![0u32, b'X' as u32, 1.0f32].to_vec();
    }

    e.call(0x005c_0b10, &args![0u32, b'X' as u32, 1.0f32]);
    e.mem.set_u32(table + 0x1d0, DIALOG_V_FALSE);
    if stage == 5 {
        return args![reference, b'X' as u32, 1.0f32].to_vec();
    }

    e.call(0x005c_0b10, &args![reference, b'X' as u32, 1.0f32]);

    dialog_start_log(e);
    args![reference, b'W' as u32, 1.0f32].to_vec()
}

fn prepare_picked_reference_answers_the_picked_reference(e: &mut Engine, stage: u32) -> Vec<u32> {
    pick_engine(e);
    parse_writes(e, vec![0, 0]);
    e.register_double(N045_FIND_REFERENCE_FOR_3D, |_, _| ret(0x6400));
    e.register_double(UTILITY_GET_FORM_ID, |_, _| ret(0x0001_2345));
    let (a, _result) = script_args(e, 0);
    if stage == 0 {
        return (words(a)).to_vec();
    }

    e.call(0x005d_f5d0, &words(a));
    e.register_double(N045_TES_PICK, |_, _| ret(0));
    (words(a)).to_vec()
}

fn prepare_add_card_to_player_adds_a_caravan_card(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine2(e);
    e.register_double(GENERAL_GET_BASE_FORM, |e, a| {
        e.mem.u32(a[0] + 0x20).into_ret()
    });
    e.register_double(PLAYER_ADD_CARD, |_, _| true.into_ret());
    e.register_double(UTILITY_LOG_STUB, |_, _| Ret::default());
    e.register_double(V_NAME, |_, _| 0xbbbb.into_ret());

    e.register_double(GENERAL_DYNAMIC_CAST, |_, a| {
        if a[0] == 0xca2d {
            a[0].into_ret()
        } else {
            Ret::default()
        }
    });
    let _ = set_player(e);
    let reference = object_with(e, &[(0x130, V_NAME)]);
    let a = command(e, reference);
    parse_gives(e, true, &[]);

    e.mem.set_u32(reference + 0x20, 0xca2d);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_f3d0, &args![a]);

    e.mem.set_u32(reference + 0x20, 0x1234);
    start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005c_f3d0, &args![a]);

    e.mem.set_u32(reference + 0x20, 0);
    parse_gives(e, false, &[]);
    start_log(e);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005c_f3d0, &args![a]);

    let none = command(e, 0);
    start_log(e);
    args![none].to_vec()
}

fn prepare_update_extra_data_command_uses_the_existing_extra_data(e: &mut Engine) -> Vec<u32> {
    let reference = extra_data_engine(e, QUEST_V_TRUE, true);
    let a = script(e, reference);
    quest_start_log(e);
    args![a].to_vec()
}

fn prepare_update_extra_data_command_adds_the_extra_data_when_missing(e: &mut Engine) -> Vec<u32> {
    let reference = extra_data_engine(e, QUEST_V_TRUE, false);
    let a = script(e, reference);
    quest_start_log(e);
    args![a].to_vec()
}

fn prepare_update_extra_data_command_needs_a_reference_that_answers_true(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let reference = extra_data_engine(e, QUEST_V_FALSE, true);
    let a = script(e, reference);
    quest_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_8340, &args![a]);

    let a = script(e, 0);
    args![a].to_vec()
}

fn prepare_transfer_actor_process_values_hands_the_process_values_to_the_other_actor(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine2(e);
    e.register_double(V_PROCESS, |_, _| 0x41u32.into_ret());
    e.register_double(V_PROCESS_B, |_, _| 0x42u32.into_ret());
    e.register_double(V_PROCESS_C, |_, _| 0x43u32.into_ret());
    let process = object_with(
        e,
        &[
            (0x4d0, V_PROCESS),
            (0x4d4, V_PROCESS_B),
            (0x4c8, V_PROCESS_C),
        ],
    );
    e.register_double(WORLD_GET_PROCESS, move |_, _| process.into_ret());
    let actor = object_with(e, &[(0x100, V_TRUE)]);
    let other = object_with(e, &[(0x100, V_TRUE), (0x374, V_ACTOR_RECORD)]);
    let a = command(e, actor);
    parse_gives(e, true, &[other]);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_fdf0, &args![a]);
    assert_parsed(e, actor);

    let _order: Vec<u32> = e
        .call_log
        .as_ref()
        .unwrap()
        .iter()
        .map(|(address, _)| *address)
        .filter(|address| [V_PROCESS, V_PROCESS_B, V_PROCESS_C].contains(address))
        .collect();

    let not_actor = object_with(e, &[(0x100, V_FALSE), (0x374, V_ACTOR_RECORD)]);
    let other = [not_actor, 0][0];

    parse_gives(e, true, &[other]);
    start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005c_fdf0, &args![a]);

    let other = [not_actor, 0][1];

    parse_gives(e, true, &[other]);
    start_log(e);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005c_fdf0, &args![a]);

    let not_actor_this = object_with(e, &[(0x100, V_FALSE)]);
    let b = command(e, not_actor_this);
    parse_gives(e, true, &[other]);
    if stage == 3 {
        return args![b].to_vec();
    }

    e.call(0x005c_fdf0, &args![b]);

    parse_gives(e, false, &[]);
    args![a].to_vec()
}

fn prepare_restore_command_restores_health_and_the_limb_values(e: &mut Engine) -> Vec<u32> {
    let actor = restore_engine(e, QUEST_V_TRUE);
    let a = script(e, actor);
    quest_start_log(e);
    args![a].to_vec()
}

fn prepare_restore_command_does_nothing_for_a_non_actor_or_no_reference(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let actor = restore_engine(e, QUEST_V_FALSE);
    let a = script(e, actor);
    quest_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_6b60, &args![a]);

    let a = script(e, 0);
    args![a].to_vec()
}

fn prepare_restore_command_no_health_reset_seam(e: &mut Engine, stage: u32) -> Vec<u32> {
    use engine_core::extend::{Hook, Owner, SiteSlot};
    let actor = restore_engine(e, QUEST_V_TRUE);
    e.on_site(SiteSlot::new(Owner::Jip, 0x005c_6b8b), no_reset_handler);
    NO_RESET_ANSWER.with(|c| c.set(Some(1)));
    let a = script(e, actor);
    quest_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_6b60, &args![a]);

    e.add_hook_user(Hook::NoHealthReset, true);
    quest_start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005c_6b60, &args![a]);

    NO_RESET_ANSWER.with(|c| c.set(None));
    quest_start_log(e);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005c_6b60, &args![a]);

    let actor = restore_engine(e, QUEST_V_FALSE);
    e.add_hook_user(Hook::NoHealthReset, true);
    NO_RESET_SEEN.with(|s| s.take());
    let a = script(e, actor);
    args![a].to_vec()
}

fn prepare_script_show_quests_function_lists_the_quests(e: &mut Engine, stage: u32) -> Vec<u32> {
    dialog_engine_c(e);
    variables_world(e);
    let handler = e.mem.alloc(0x40);
    e.set_global(DIALOG_DATA_HANDLER, handler);
    let first = quest_with_script(e, 0);
    let second = quest_with_script(e, 0);
    let list = dialog_list_of(e, &[first, 0, second]);

    e.register_double(DATA_HANDLER_QUESTS, move |_, _a| list.into_ret());
    e.register_double(QUEST_IS_RUNNING, move |_, a| (a[0] == first).into_ret());
    e.register_double(QUEST_CURRENT_STAGE, |_, a| (a[0] & 0xff).into_ret());
    dialog_start_log(e);
    if stage == 0 {
        return args![].to_vec();
    }

    e.call(0x005c_3bf0, &args![]);

    let list = dialog_list_of(e, &[first, second]);
    e.register_double(DATA_HANDLER_QUESTS, move |_, _| list.into_ret());
    dialog_start_log(e);
    args![].to_vec()
}

fn prepare_disable_all_actors_skips_the_reference_flagged_ones_and_non_actors(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    quest_engine(e);
    accept(e, &[ADD_PENDING_DISABLED_REFERENCE]);

    let actor = quest_object_with(e, &[(0x100, QUEST_V_TRUE)]);
    let this_actor = quest_object_with(e, &[(0x100, QUEST_V_TRUE)]);
    let flagged = quest_object_with(e, &[(0x100, QUEST_V_TRUE)]);
    e.mem.set_u32(flagged + 8, 0x800);
    let other = quest_object_with(e, &[(0x100, QUEST_V_FALSE)]);
    let entries = [actor, this_actor, flagged, other, 0];
    let table = e.mem.alloc(0x40);
    for (i, entry) in entries.iter().enumerate() {
        e.mem.set_u32(table + 4 * i as u32, *entry);
    }
    e.register_double(PROCESS_LISTS_COUNT, |_, _a| 5u32.into_ret());
    e.register_double(PROCESS_LISTS_ACTOR, move |e, a| {
        e.mem.u32(table + 4 * a[1]).into_ret()
    });
    e.register_double(GENERAL_DYNAMIC_CAST, move |_, _a| this_actor.into_ret());
    let mut a = script(e, 0x40);
    a.event_list = event_list(e, &[], 0x00);
    quest_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_47e0, &args![a]);

    e.register_double(PROCESS_LISTS_COUNT, |_, _| 0u32.into_ret());
    e.mem.set_u8(a.event_list + 4, 0);
    args![a].to_vec()
}

fn prepare_toggle_decal_debug_ignores_other_options(e: &mut Engine, stage: u32) -> Vec<u32> {
    world_engine(e);
    let this_obj = world_object(e);
    let a = world_command(e, this_obj);
    e.register_double(QUEST_PARSE_PARAMETERS, |_e, _a| true.into_ret());
    world_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_7610, &args![a]);
    let option = [6u32, 100][0];

    world_parse_gives(e, true, &[option]);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_7610, &args![a]);

    let option = [6u32, 100][1];

    world_parse_gives(e, true, &[option]);
    args![a].to_vec()
}

fn prepare_set_package_flag_sets_the_package_flag_by_package_type(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let (actor, package, _process) = package_scene(e, 2, true);
    parse_gives(e, true, &[package]);
    let a = command(e, actor);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_dad0, &args![a]);
    assert_parsed(e, actor);

    let kind = [7, 1][0];

    let (actor, package, _) = package_scene(e, kind, true);
    parse_gives(e, true, &[package]);
    let a = command(e, actor);
    start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005c_dad0, &args![a]);

    let kind = [7, 1][1];

    let (actor, package, _) = package_scene(e, kind, true);
    parse_gives(e, true, &[package]);
    let a = command(e, actor);
    start_log(e);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005c_dad0, &args![a]);

    let (actor, package, _) = package_scene(e, 5, true);
    parse_gives(e, true, &[package]);
    let a = command(e, actor);
    start_log(e);
    if stage == 3 {
        return args![a].to_vec();
    }

    e.call(0x005c_dad0, &args![a]);

    let (actor, package, _) = package_scene(e, 2, false);
    parse_gives(e, true, &[package]);
    let a = command(e, actor);
    start_log(e);
    if stage == 4 {
        return args![a].to_vec();
    }

    e.call(0x005c_dad0, &args![a]);

    let (actor, package, _) = package_scene(e, 2, false);
    e.register_double(GET_PACKAGE_EXTRA, move |_, _| package.into_ret());
    parse_gives(e, true, &[package]);
    let a = command(e, actor);
    start_log(e);
    if stage == 5 {
        return args![a].to_vec();
    }

    e.call(0x005c_dad0, &args![a]);

    parse_gives(e, true, &[0]);
    start_log(e);
    if stage == 6 {
        return args![a].to_vec();
    }

    e.call(0x005c_dad0, &args![a]);

    parse_gives(e, false, &[]);
    args![a].to_vec()
}

fn prepare_add_perk_raises_the_rank_below_the_maximum(e: &mut Engine, stage: u32) -> Vec<u32> {
    world_engine(e);
    let actor = perk_actor(e, true, 1);
    let perk = perk_with_max_rank(e, 3);
    let a = world_command(e, actor);
    e.register_double(STRING_TEXT_OR_EMPTY, |_, _| 0xbbbbu32.into_ret());
    world_parse_gives(e, true, &[perk, 4]);
    world_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_4d90, &args![a]);
    world_assert_parsed(e, actor);

    world_set_echo(e, true);
    args![a].to_vec()
}

fn prepare_add_perk_keeps_a_rank_that_reached_the_maximum(e: &mut Engine) -> Vec<u32> {
    world_engine(e);
    let actor = perk_actor(e, true, 3);
    let perk = perk_with_max_rank(e, 3);
    let a = world_command(e, actor);
    e.mem.set_f64(a.result.addr(), -1.0);
    world_parse_gives(e, true, &[perk, 0]);
    world_start_log(e);
    args![a].to_vec()
}

fn prepare_add_perk_does_nothing_without_a_perk_or_an_actor(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    world_engine(e);
    let actor = perk_actor(e, false, 1);
    let perk = perk_with_max_rank(e, 3);
    let a = world_command(e, actor);
    e.mem.set_f64(a.result.addr(), -1.0);
    world_parse_gives(e, true, &[perk, 0]);
    world_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_4d90, &args![a]);

    let actor = perk_actor(e, true, 1);
    let a = world_command(e, actor);
    world_parse_gives(e, true, &[0, 0]);
    args![a].to_vec()
}

fn prepare_toggle_cell_node_prints_the_new_state_of_the_named_node(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    quest_engine(e);
    e.set_global(TES, 0x7e5u32);
    e.register_double(GET_CELL_NODE_FLAG, |_, a| (a[0] % 2 == 1).into_ret());
    accept(e, &[APPLY_CELL_NODE_STATE, REFRESH_PATH_NODES]);
    e.register_double(GET_CURRENT_NODE_INDEX, |_, _| 0u32.into_ret());
    let a = script(e, 0);
    let (index, _name, _state) = [
        (0u32, NODE_ACTOR, TEXT_CULLED),
        (1, NODE_MARKER, TEXT_DISPLAYED),
        (2, NODE_LAND, TEXT_CULLED),
        (3, NODE_STATIC, TEXT_DISPLAYED),
        (4, NODE_DYNAMIC, TEXT_CULLED),
        (5, NODE_MULTI_BOUND, TEXT_DISPLAYED),
        (6, NODE_WATER, TEXT_CULLED),
    ][0];

    quest_parse_gives(e, true, &[index]);
    quest_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_5680, &args![a]);
    let _shown = u32::from(index % 2 == 1);

    let (index, _name, _state) = [
        (0u32, NODE_ACTOR, TEXT_CULLED),
        (1, NODE_MARKER, TEXT_DISPLAYED),
        (2, NODE_LAND, TEXT_CULLED),
        (3, NODE_STATIC, TEXT_DISPLAYED),
        (4, NODE_DYNAMIC, TEXT_CULLED),
        (5, NODE_MULTI_BOUND, TEXT_DISPLAYED),
        (6, NODE_WATER, TEXT_CULLED),
    ][1];

    quest_parse_gives(e, true, &[index]);
    quest_start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005c_5680, &args![a]);
    let _shown = u32::from(index % 2 == 1);

    let (index, _name, _state) = [
        (0u32, NODE_ACTOR, TEXT_CULLED),
        (1, NODE_MARKER, TEXT_DISPLAYED),
        (2, NODE_LAND, TEXT_CULLED),
        (3, NODE_STATIC, TEXT_DISPLAYED),
        (4, NODE_DYNAMIC, TEXT_CULLED),
        (5, NODE_MULTI_BOUND, TEXT_DISPLAYED),
        (6, NODE_WATER, TEXT_CULLED),
    ][2];

    quest_parse_gives(e, true, &[index]);
    quest_start_log(e);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005c_5680, &args![a]);
    let _shown = u32::from(index % 2 == 1);

    let (index, _name, _state) = [
        (0u32, NODE_ACTOR, TEXT_CULLED),
        (1, NODE_MARKER, TEXT_DISPLAYED),
        (2, NODE_LAND, TEXT_CULLED),
        (3, NODE_STATIC, TEXT_DISPLAYED),
        (4, NODE_DYNAMIC, TEXT_CULLED),
        (5, NODE_MULTI_BOUND, TEXT_DISPLAYED),
        (6, NODE_WATER, TEXT_CULLED),
    ][3];

    quest_parse_gives(e, true, &[index]);
    quest_start_log(e);
    if stage == 3 {
        return args![a].to_vec();
    }

    e.call(0x005c_5680, &args![a]);
    let _shown = u32::from(index % 2 == 1);

    let (index, _name, _state) = [
        (0u32, NODE_ACTOR, TEXT_CULLED),
        (1, NODE_MARKER, TEXT_DISPLAYED),
        (2, NODE_LAND, TEXT_CULLED),
        (3, NODE_STATIC, TEXT_DISPLAYED),
        (4, NODE_DYNAMIC, TEXT_CULLED),
        (5, NODE_MULTI_BOUND, TEXT_DISPLAYED),
        (6, NODE_WATER, TEXT_CULLED),
    ][4];

    quest_parse_gives(e, true, &[index]);
    quest_start_log(e);
    if stage == 4 {
        return args![a].to_vec();
    }

    e.call(0x005c_5680, &args![a]);
    let _shown = u32::from(index % 2 == 1);

    let (index, _name, _state) = [
        (0u32, NODE_ACTOR, TEXT_CULLED),
        (1, NODE_MARKER, TEXT_DISPLAYED),
        (2, NODE_LAND, TEXT_CULLED),
        (3, NODE_STATIC, TEXT_DISPLAYED),
        (4, NODE_DYNAMIC, TEXT_CULLED),
        (5, NODE_MULTI_BOUND, TEXT_DISPLAYED),
        (6, NODE_WATER, TEXT_CULLED),
    ][5];

    quest_parse_gives(e, true, &[index]);
    quest_start_log(e);
    if stage == 5 {
        return args![a].to_vec();
    }

    e.call(0x005c_5680, &args![a]);
    let _ = u32::from(index % 2 == 1);

    let (index, _name, _state) = [
        (0u32, NODE_ACTOR, TEXT_CULLED),
        (1, NODE_MARKER, TEXT_DISPLAYED),
        (2, NODE_LAND, TEXT_CULLED),
        (3, NODE_STATIC, TEXT_DISPLAYED),
        (4, NODE_DYNAMIC, TEXT_CULLED),
        (5, NODE_MULTI_BOUND, TEXT_DISPLAYED),
        (6, NODE_WATER, TEXT_CULLED),
    ][6];

    quest_parse_gives(e, true, &[index]);
    quest_start_log(e);
    args![a].to_vec()
}

fn prepare_toggle_cell_node_refreshes_the_path_handler_for_water(e: &mut Engine) -> Vec<u32> {
    quest_engine(e);
    e.set_global(TES, 0x7e5u32);
    e.register_double(GET_CELL_NODE_FLAG, |_, _| true.into_ret());
    accept(e, &[APPLY_CELL_NODE_STATE, REFRESH_PATH_NODES]);
    e.register_double(GET_CURRENT_NODE_INDEX, |_, _| 0x4a4au32.into_ret());
    quest_parse_gives(e, true, &[6]);
    let a = script(e, 0);
    quest_start_log(e);
    args![a].to_vec()
}

fn prepare_toggle_cell_node_rejects_other_indices_and_ignores_the_default(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    quest_engine(e);
    e.set_global(TES, 0x7e5u32);
    accept(e, &[APPLY_CELL_NODE_STATE]);
    let a = script(e, 0);
    let index = [7u32, 100, 0x8000_0000][0];

    quest_parse_gives(e, true, &[index]);
    quest_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_5680, &args![a]);

    let index = [7u32, 100, 0x8000_0000][1];

    quest_parse_gives(e, true, &[index]);
    quest_start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005c_5680, &args![a]);

    let index = [7u32, 100, 0x8000_0000][2];

    quest_parse_gives(e, true, &[index]);
    quest_start_log(e);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005c_5680, &args![a]);

    quest_parse_gives(e, true, &[0xffff_ffff]);
    quest_start_log(e);
    if stage == 3 {
        return args![a].to_vec();
    }

    e.call(0x005c_5680, &args![a]);

    quest_parse_gives(e, false, &[]);
    args![a].to_vec()
}

fn prepare_sherlock_page_uses_the_parsed_name_as_the_page(e: &mut Engine) -> Vec<u32> {
    world_engine(e);
    let _ = debug_page_scene(e, false);
    let reference = world_object(e);
    let a = world_command(e, reference);

    world_parse_gives(e, true, &[0x6e61_6d65]);
    world_start_log(e);
    args![a].to_vec()
}

fn prepare_sherlock_page_asks_for_a_name_when_debug_text_is_hidden(e: &mut Engine) -> Vec<u32> {
    world_engine(e);
    debug_page_scene(e, false);
    let a = world_command(e, 0);
    world_parse_gives(e, true, &[0]);
    world_start_log(e);
    args![a].to_vec()
}

fn prepare_sherlock_page_uses_the_table_slot_when_visible_without_a_name(
    e: &mut Engine,
) -> Vec<u32> {
    world_engine(e);
    let _ = debug_page_scene(e, true);
    let _ = world_set_player(e);

    let a = world_command(e, 0);
    world_parse_gives(e, true, &[0]);
    world_start_log(e);
    args![a].to_vec()
}

fn prepare_sherlock_page_succeeds_even_when_the_parameters_do_not_parse(
    e: &mut Engine,
) -> Vec<u32> {
    world_engine(e);
    debug_page_scene(e, true);
    let a = world_command(e, 0);
    world_parse_gives(e, false, &[]);
    world_start_log(e);
    args![a].to_vec()
}

fn prepare_set_quest_objective_sets_the_state_of_the_objective(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (quest, _objective, a) = quest_scene(e, false, false, false);
    world_parse_gives(e, true, &[quest, 3, 0]);
    world_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_7c20, &args![a]);

    world_start_log(e);
    world_parse_gives(e, true, &[quest, 3, 1]);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_7c20, &args![a]);

    let (quest, _objective, a) = quest_scene(e, false, false, true);
    world_start_log(e);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005d_7c20, &args![a]);

    let _ = quest;

    let (_, _, a) = quest_scene(e, false, true, true);
    world_start_log(e);
    if stage == 3 {
        return args![a].to_vec();
    }

    e.call(0x005d_7c20, &args![a]);

    let (_, _, a) = quest_scene(e, true, false, false);
    world_start_log(e);
    args![a].to_vec()
}

fn prepare_set_quest_objective_logs_a_missing_objective(e: &mut Engine) -> Vec<u32> {
    let (quest, _, a) = quest_scene(e, false, false, false);
    world_parse_gives(e, true, &[quest, 8, 1]);
    world_start_log(e);
    args![a].to_vec()
}

fn prepare_set_quest_objective_logs_a_missing_quest(e: &mut Engine) -> Vec<u32> {
    let (_, _, a) = quest_scene(e, false, false, false);
    e.map(0, 0x1000);
    let vtable = e.mem.alloc(0x200);
    e.mem.set_u32(vtable + QUEST_NAME_SLOT, V_QUEST_NAME);
    e.mem.set_u32(0, vtable);
    world_parse_gives(e, true, &[0, 3, 1]);
    world_start_log(e);
    args![a].to_vec()
}

fn prepare_disable_marks_the_reference_pending_disabled(e: &mut Engine, stage: u32) -> Vec<u32> {
    enable_engine(e);
    quest_parse_gives(e, true, &[1]);
    let process_object = e.mem.alloc(0x100);
    let reference = reference_with_process(e, process_object);
    let mut a = script(e, reference);
    a.event_list = event_list(e, &[], 0x00);
    quest_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_45e0, &args![a]);

    quest_parse_gives(e, true, &[0]);
    e.mem.set_u8(a.event_list + 4, 0);
    quest_start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005c_45e0, &args![a]);

    quest_parse_gives(e, true, &[2]);
    e.register_double(HAS_EXTRA_FLAG_0X8, |_, _| true.into_ret());
    quest_start_log(e);
    args![a].to_vec()
}

fn prepare_disable_leaves_flagged_references_alone_but_still_sets_the_bit(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    enable_engine(e);
    quest_parse_gives(e, true, &[1]);
    let reference = reference_with_process(e, 0);
    let mut a = script(e, reference);
    a.event_list = event_list(e, &[], 0x00);
    let flag = [0x800u32, 0x4000][0];

    e.mem.set_u32(reference + 8, flag);
    e.mem.set_u8(a.event_list + 4, 0);
    quest_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_45e0, &args![a]);

    let flag = [0x800u32, 0x4000][1];

    e.mem.set_u32(reference + 8, flag);
    e.mem.set_u8(a.event_list + 4, 0);
    quest_start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005c_45e0, &args![a]);

    let mut none = a;
    none.this_obj = Ptr::NULL;
    e.mem.set_u8(a.event_list + 4, 0);
    if stage == 2 {
        return args![none].to_vec();
    }

    e.call(0x005c_45e0, &args![none]);

    quest_parse_gives(e, false, &[]);
    args![a].to_vec()
}

fn prepare_disable_with_an_enable_state_parent_only_logs_a_warning(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    enable_engine(e);
    quest_parse_gives(e, true, &[1]);
    e.register_double(GET_ENABLE_STATE_PARENT, |_, _| 1u32.into_ret());
    let reference = reference_with_process(e, 0);
    let script_obj = quest_object_with(e, &[(0x130, V_KIND + 7)]);
    e.mem.set_u32(script_obj + 0xc, 0x99);
    let mut a = script(e, reference);
    a.script_obj = ptr(script_obj);
    a.event_list = event_list(e, &[], 0x00);
    quest_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_45e0, &args![a]);

    e.mem.set_u32(script_obj + 0xc, 0);
    quest_start_log(e);
    args![a].to_vec()
}

fn prepare_copy_npc_command_copies_the_field_and_the_level_then_initializes(
    e: &mut Engine,
) -> Vec<u32> {
    let a = copy_engine(e);
    quest_start_log(e);
    args![a].to_vec()
}

fn prepare_copy_npc_command_needs_both_casts_an_actor_and_an_argument(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let a = copy_engine(e);
    let vtable = e.mem.u32(a.this_obj.addr());
    e.mem.set_u32(vtable + 0x100, QUEST_V_FALSE);
    quest_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_6c80, &args![a]);

    let mut none = a;
    none.this_obj = Ptr::NULL;
    if stage == 1 {
        return args![none].to_vec();
    }

    e.call(0x005c_6c80, &args![none]);

    let a = copy_engine(e);
    quest_parse_gives(e, true, &[0]);
    quest_start_log(e);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005c_6c80, &args![a]);

    let a = copy_engine(e);
    e.mem.set_u32(a.this_obj.addr() + 0x20, 0x7000);
    quest_start_log(e);
    if stage == 3 {
        return args![a].to_vec();
    }

    e.call(0x005c_6c80, &args![a]);

    let a = copy_engine(e);
    quest_parse_gives(e, false, &[]);
    quest_start_log(e);
    args![a].to_vec()
}

fn prepare_set_life_state_sets_and_clears_life_state_3(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine2(e);
    let _ = life_state_doubles(e);
    e.set_global(FLOAT_ARGUMENT, 2.5f32);
    let actor = object_with(e, &[(0x434, V_ACTOR_RECORD)]);
    let a = command(e, actor);

    parse_gives(e, true, &[1]);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_0760, &args![a]);
    assert_parsed(e, actor);

    e.mem.set_u8(actor + 0x108, 3);
    start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_0760, &args![a]);

    parse_gives(e, true, &[0]);
    start_log(e);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005d_0760, &args![a]);

    e.mem.set_u8(actor + 0x108, 0);
    start_log(e);
    if stage == 3 {
        return args![a].to_vec();
    }

    e.call(0x005d_0760, &args![a]);

    e.register_double(WORLD_GET_PROCESS, |_, _| Ret::default());
    parse_gives(e, true, &[1]);
    start_log(e);
    if stage == 4 {
        return args![a].to_vec();
    }

    e.call(0x005d_0760, &args![a]);

    e.register_double(GENERAL_DYNAMIC_CAST, |_, _| Ret::default());
    start_log(e);
    if stage == 5 {
        return args![a].to_vec();
    }

    e.call(0x005d_0760, &args![a]);

    let none = command(e, 0);
    if stage == 6 {
        return args![none].to_vec();
    }

    e.call(0x005d_0760, &args![none]);
    parse_gives(e, false, &[]);
    args![a].to_vec()
}

fn prepare_set_base_name_copies_the_string_into_the_base_form(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine3(e);
    e.register_double(STRING_TEXT_OR_EMPTY, |_, _| 0x5050u32.into_ret());
    e.register_double(STRING_SET_TEXT, |_, _| Ret::default());
    e.register_double(V_RECORD_A, |_, _| Ret::default());
    let base = object_with(e, &[(0x48, V_RECORD_A)]);
    e.register_double(GET_BASE_FORM_OF_REFERENCE, move |_, _| base.into_ret());
    e.register_double(GENERAL_GET_BASE_FORM, move |_, _| base.into_ret());
    e.register_double(GENERAL_FORM_TYPE, |_, _| 0x16u32.into_ret());
    let form = object(e);

    let actor = object_with(e, &[(0x100, V_TRUE)]);
    let a = command(e, actor);
    parse_gives(e, true, &[form]);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_1920, &args![a]);
    assert_parsed(e, actor);

    let other = object_with(e, &[(0x100, V_FALSE)]);
    let b = command(e, other);
    start_log(e);
    if stage == 1 {
        return args![b].to_vec();
    }

    e.call(0x005d_1920, &args![b]);

    e.register_double(GENERAL_FORM_TYPE, |_, _| 0x17u32.into_ret());
    start_log(e);
    if stage == 2 {
        return args![b].to_vec();
    }

    e.call(0x005d_1920, &args![b]);

    parse_gives(e, true, &[0]);
    start_log(e);
    if stage == 3 {
        return args![a].to_vec();
    }

    e.call(0x005d_1920, &args![a]);

    let none = command(e, 0);
    start_log(e);
    if stage == 4 {
        return args![none].to_vec();
    }

    e.call(0x005d_1920, &args![none]);

    parse_gives(e, false, &[]);
    args![a].to_vec()
}

fn prepare_model_map_dump_writes_the_loaders_and_the_face_gen_maps(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    dump_engine(e);
    e.register_double(QUEST_PARSE_PARAMETERS, |e, a| {
        e.mem.set_cstr(a[7], b"Run1");
        true.into_ret()
    });
    e.set_global(MODEL_LOADER, 0x6000u32);
    e.register_double(GET_MODEL_CACHE, |_, _| 0x7000u32.into_ret());
    let a = script(e, 0);
    quest_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_6430, &args![a]);

    let _ = &quest_calls(e, FORMAT_INTO_BUFFER)[0];

    let _ = quest_calls(e, BS_FILE_CONSTRUCT)[0][0];

    e.set_global(MODEL_LOADER, 0u32);
    e.register_double(GET_MODEL_CACHE, |_, _| 0u32.into_ret());
    let mut b = a;
    b.param_info = 0;
    quest_start_log(e);
    if stage == 1 {
        return args![b].to_vec();
    }

    e.call(0x005c_6430, &args![b]);

    e.register_double(QUEST_PARSE_PARAMETERS, |_, _| false.into_ret());
    quest_start_log(e);
    args![a].to_vec()
}

fn prepare_set_camera_fov_limits_and_defaults_the_values(e: &mut Engine) -> Vec<u32> {
    camera_engine(e);
    let player = e.mem.alloc(0x800);
    e.set_global(QUEST_PLAYER, player);

    quest_parse_gives(e, true, &[200.0f32.to_bits(), 0.0f32.to_bits()]);
    let a = script(e, 0);
    quest_start_log(e);
    args![a].to_vec()
}

fn prepare_set_camera_fov_inverts_negative_values(e: &mut Engine, stage: u32) -> Vec<u32> {
    camera_engine(e);
    let player = e.mem.alloc(0x800);
    e.set_global(QUEST_PLAYER, player);
    quest_parse_gives(e, true, &[(-2.0f32).to_bits(), (-4.0f32).to_bits()]);
    let a = script(e, 0);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_5840, &args![a]);

    e.mem.set_f32(player + 0x670, 1.0);
    quest_parse_gives(e, false, &[]);
    args![a].to_vec()
}

fn prepare_set_securitron_face_applies_the_securitron_face(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine2(e);
    e.register_double(V_GET_3D, |_, _| 0x7000u32.into_ret());
    let reference = object_with(e, &[(0x1d0, V_GET_3D), (0x48, V_RECORD_A)]);
    e.register_double(REFERENCE_GET_EXTRA_DATA, |_, _| 0x6100u32.into_ret());
    for address in [
        SECURITRON_FACE_SET_PERSONALITY,
        SECURITRON_FACE_SET_MOOD,
        SECURITRON_FACE_APPLY_FACE,
        ADD_EXTRA,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    e.register_double(UTILITY_OPERATOR_NEW, |e, _| e.mem.alloc(0x1c).into_ret());
    e.register_double(SECURITRON_FACE_CONSTRUCT, |_, a| a[0].into_ret());
    let a = command(e, 0);
    parse_gives_texts(e, reference, &["Cheerful", "Happy"]);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_f680, &args![a]);
    let parse_words = calls(e, QUEST_PARSE_PARAMETERS).remove(0);
    let (_personality, _mood) = (parse_words[8], parse_words[9]);

    e.register_double(REFERENCE_GET_EXTRA_DATA, |_, _| Ret::default());
    start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005c_f680, &args![a]);

    e.register_double(V_GET_3D, |_, _| Ret::default());
    start_log(e);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005c_f680, &args![a]);

    parse_gives_texts(e, 0, &["", ""]);
    if stage == 3 {
        return args![a].to_vec();
    }

    e.call(0x005c_f680, &args![a]);
    parse_gives(e, false, &[]);
    args![a].to_vec()
}

fn prepare_is_player_in_region_walks_the_players_regions(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine2(e);
    e.register_double(PLAYER_REGION_LIST, |_, a| (a[0] + 0x764).into_ret());
    e.register_double(POINT3_DEFAULT_CONSTRUCT, |_, a| a[0].into_ret());
    e.register_double(GENERAL_LIST_NEXT, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(UTILITY_LOG_STUB, |_, _| Ret::default());
    let player = set_player(e);

    let region_a = object(e);
    let region_b = object(e);
    let wanted = object(e);
    e.mem.set_u32(region_a + 0x0c, 0x100);
    e.mem.set_u32(region_b + 0x0c, 0x200);
    e.mem.set_u32(wanted + 0x0c, 0x200);
    let second = e.mem.alloc(0x10);
    e.mem.set_u32(second + 4, region_b);
    e.mem.set_u32(second + 8, 0);
    e.mem.set_u32(player + 0x764 + 4, region_a);
    e.mem.set_u32(player + 0x764 + 8, second + 4);
    let this_obj = object(e);
    let a = command(e, this_obj);
    parse_gives(e, true, &[wanted]);
    set_echo(e, true);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_f490, &args![a]);

    let mut expected = vec![MSG_IS_PLAYER_IN_REGION];
    expected.extend(double_words(1.0));

    let stranger = object(e);
    e.mem.set_u32(stranger + 0x0c, 0x300);
    parse_gives(e, true, &[stranger]);
    e.mem.set_f64(a.result.addr(), 5.0);
    start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005c_f490, &args![a]);

    let mut expected = vec![MSG_IS_PLAYER_IN_REGION];
    expected.extend(double_words(0.0));

    parse_gives(e, true, &[0]);
    start_log(e);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005c_f490, &args![a]);

    parse_gives(e, false, &[]);
    e.mem.set_f64(a.result.addr(), 5.0);
    start_log(e);
    args![a].to_vec()
}

fn prepare_enable_reports_parameters_that_do_not_parse(e: &mut Engine) -> Vec<u32> {
    enable_engine(e);
    quest_parse_gives(e, false, &[]);
    let a = script(e, 0x40);
    quest_start_log(e);
    args![a].to_vec()
}

fn prepare_enable_with_argument_zero_sets_the_flag_even_without_a_reference(
    e: &mut Engine,
) -> Vec<u32> {
    enable_engine(e);
    quest_parse_gives(e, true, &[0]);
    let mut a = script(e, 0);
    a.event_list = event_list(e, &[], 0xff);
    quest_start_log(e);
    args![a].to_vec()
}

fn prepare_enable_does_the_work_of_an_ordinary_reference(e: &mut Engine, stage: u32) -> Vec<u32> {
    enable_engine(e);
    quest_parse_gives(e, true, &[1]);
    let process_object = e.mem.alloc(0x100);
    e.mem.set_u32(process_object + 0xc4, 9);
    let reference = reference_with_process(e, process_object);
    e.mem.set_u32(reference + 8, 0x800);
    e.register_double(HAS_EXTRA_FLAG_0X8, |_, _| true.into_ret());
    let mut a = script(e, reference);
    a.event_list = event_list(e, &[], 0x03);
    quest_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_43d0, &args![a]);

    e.mem.set_u32(reference + 8, 0);
    e.mem.set_u32(process_object + 0xc4, 3);
    e.register_double(HAS_EXTRA_FLAG_0X8, |_, _| false.into_ret());
    quest_start_log(e);
    args![a].to_vec()
}

fn prepare_enable_with_an_enable_state_parent_only_logs_a_warning(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    enable_engine(e);
    quest_parse_gives(e, true, &[1]);
    e.register_double(GET_ENABLE_STATE_PARENT, |_, _| 1u32.into_ret());
    let reference = reference_with_process(e, 0);
    let script_obj = quest_object_with(e, &[(0x130, V_KIND + 7)]);
    let mut a = script(e, reference);
    a.script_obj = ptr(script_obj);
    a.event_list = event_list(e, &[], 0x01);

    quest_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_43d0, &args![a]);

    e.mem.set_u32(script_obj + 0xc, 0x99);
    e.register_double(GET_NAME_GUARDED, |_, _| 1u32.into_ret());
    quest_start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005c_43d0, &args![a]);

    e.register_double(GET_NAME_GUARDED, |_, _| 0u32.into_ret());
    quest_start_log(e);
    args![a].to_vec()
}

fn prepare_reset_dialogue_flags_resets_every_element_of_every_item_of_every_topic(
    e: &mut Engine,
) -> Vec<u32> {
    utility_engine(e);
    let _ = utility_set_player(e);

    fn node(e: &mut Engine, data: u32, next: u32) -> u32 {
        let n = e.mem.alloc(8);
        e.mem.set_u32(n, data);
        e.mem.set_u32(n + 4, next);
        n
    }
    e.register_double(LIST_FIRST_NODE, |e, a| e.mem.u32(a[0]).into_ret());
    e.register_double(GENERAL_LIST_NEXT, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(POINT3_DEFAULT_CONSTRUCT, |_, a| a[0].into_ret());

    e.register_double(ARRAY_AT_4, |e, a| e.mem.u32(a[0]).into_ret());
    e.register_double(UTILITY_ARRAY_ELEMENT_ADDRESS, |_, a| {
        (a[0] + 0x20 + 4 * a[1]).into_ret()
    });
    for addr in [
        RESET_PLAYER_GREET_FLAG,
        GET_TOPIC,
        RESET_DIALOGUE_ELEMENT,
        DEBUG_RESET_SAID_ONCE_FLAGS,
    ] {
        e.register_double(addr, |_, _| Ret::default());
    }
    let functor_seen = Rc::new(RefCell::new(vec![]));
    let seen = functor_seen.clone();
    e.register_double(PROCESS_LISTS_VISIT, move |e, a| {
        seen.borrow_mut()
            .push((a[0], e.mem.u32(a[1]), e.mem.u32(a[1] + 4)));
        Ret::default()
    });

    let make_array = |e: &mut Engine, elements: &[u32]| {
        let array = e.mem.alloc(0x40);
        e.mem.set_u32(array + 0x0c, elements.len() as u32);
        for (i, element) in elements.iter().enumerate() {
            e.mem.set_u32(array + 0x20 + 4 * i as u32, *element);
        }
        array
    };
    let make_item = |e: &mut Engine, array: u32| {
        let item = e.mem.alloc(8);
        e.mem.set_u32(item, array);
        item
    };
    let array1 = make_array(e, &[0x101, 0, 0x102]);
    let array2 = make_array(e, &[0x103]);
    let item1 = make_item(e, array1);
    let item2 = make_item(e, array2);

    let topic1 = e.mem.alloc(0x40);
    let last = node(e, item2, 0);
    let null_entry = node(e, 0, last);
    e.mem.set_u32(topic1 + 0x2c, item1);
    e.mem.set_u32(topic1 + 0x30, null_entry);
    let topic2 = e.mem.alloc(0x40);
    let n3 = node(e, topic2, 0);
    let n2 = node(e, 0, n3);
    let n1 = node(e, topic1, n2);
    let owner = e.mem.alloc(0x20);
    e.mem.set_u32(owner, n1);
    e.set_global(LIST_OWNER, owner);

    utility_start_log(e);
    args![].to_vec()
}

fn prepare_set_default_open_sets_the_bit_records_the_change_and_the_open_state(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine2(e);
    action_bits_doubles(e);
    e.register_double(SAVE_LOAD_GET_CHANGE, |_, _| false.into_ret());
    e.set_global(SAVE_LOAD_GAME, 0x5555u32);
    let reference = object_with(e, &[(0x48, V_RECORD_A), (0x4c, V_RECORD_B)]);
    let a = command(e, reference);
    parse_gives(e, true, &[1]);
    set_echo(e, true);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_ebf0, &args![a]);
    assert_parsed(e, reference);

    start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005c_ebf0, &args![a]);

    parse_gives(e, true, &[0]);
    e.register_double(SAVE_LOAD_GET_CHANGE, |_, _| true.into_ret());
    start_log(e);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005c_ebf0, &args![a]);

    let none = command(e, 0);
    start_log(e);
    if stage == 3 {
        return args![none].to_vec();
    }

    e.call(0x005c_ebf0, &args![none]);

    parse_gives(e, false, &[]);
    start_log(e);
    args![a].to_vec()
}

fn prepare_force_combat_group_strategy_reports_a_non_actor(e: &mut Engine, stage: u32) -> Vec<u32> {
    strategy_engine(e, b"flank");
    let plain = non_actor_with(e, &[(NAME_SLOT, V_NAME_SLOT)]);
    let a = world_command(e, plain);
    world_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_67f0, &args![a]);

    name_functions(e, 0, 0xabcd);
    world_start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_67f0, &args![a]);

    world_parse_gives(e, false, &[]);
    args![a].to_vec()
}

fn prepare_force_combat_group_strategy_reports_an_actor_not_in_combat(e: &mut Engine) -> Vec<u32> {
    strategy_engine(e, b"flank");
    e.register_double(V_CONTROLLER, |_, _| Ret::default());
    let actor = actor_with(
        e,
        &[
            (NAME_SLOT, V_NAME_SLOT),
            (ACTOR_GET_COMBAT_CONTROLLER_SLOT, V_CONTROLLER),
        ],
    );
    let a = world_command(e, actor);
    world_start_log(e);
    args![a].to_vec()
}

fn prepare_force_combat_group_strategy_sets_clears_and_reports(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let controller = 0x7000_0000u32;
    strategy_engine(e, b"flank");
    e.register_double(V_CONTROLLER, move |_, _| controller.into_ret());
    let actor = actor_with(e, &[(ACTOR_GET_COMBAT_CONTROLLER_SLOT, V_CONTROLLER)]);
    let a = world_command(e, actor);
    let _ = controller + 0x80;

    e.register_double(COMBAT_GROUP_GET_COUNT, |_, _| 1u32.into_ret());
    world_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_67f0, &args![a]);

    e.register_double(COMBAT_GROUP_GET_COUNT, |_, _| 2u32.into_ret());

    world_start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_67f0, &args![a]);
    let _ = world_calls(e, COMBAT_GROUP_STRATEGY_BY_NAME)[0][0];

    world_set_echo(e, true);
    world_start_log(e);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005d_67f0, &args![a]);

    e.register_double(COMBAT_GROUP_STRATEGY_BY_NAME, |_, _| Ret::default());
    world_start_log(e);
    if stage == 3 {
        return args![a].to_vec();
    }

    e.call(0x005d_67f0, &args![a]);

    e.register_double(QUEST_PARSE_PARAMETERS, |_, _| true.into_ret());
    world_start_log(e);
    args![a].to_vec()
}

fn prepare_set_flee_location_moves_the_flee_package_location(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine2(e);
    e.set_global(FLOAT_ARGUMENT, 2.5f32);
    e.register_double(V_PACKAGE_TARGET, |_, _| 0x4400u32.into_ret());
    e.register_double(V_PROCESS_PACKAGE, |_, _| 0x5500u32.into_ret());
    e.register_double(GET_FIELD_C0, |_, _| 0x99u32.into_ret());
    e.register_double(NOOP_TWO_WORDS, |_, _| Ret::default());
    e.register_double(PACKAGE_GET_LOCATION, |_, a| (a[0] + 0x2c).into_ret());
    e.register_double(PACKAGE_LOCATION_SET_REFERENCE, |_, _| Ret::default());
    e.register_double(PACKAGE_LOCATION_SET_CELL, |_, _| Ret::default());
    e.register_double(PACKAGE_SET_BYTE_80, |_, _| Ret::default());
    let process = object_with(e, &[(0x27c, V_PROCESS_PACKAGE)]);
    e.register_double(WORLD_GET_PROCESS, move |_, _| process.into_ret());
    let actor = object_with(e, &[(0x428, V_PACKAGE_TARGET), (0x410, V_ACTOR_RECORD)]);
    let a = command(e, actor);

    parse_gives(e, true, &[0x1111, 0x2222]);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_09e0, &args![a]);

    parse_gives(e, true, &[0x1111, 0]);
    start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_09e0, &args![a]);

    parse_gives(e, true, &[0, 0]);
    start_log(e);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005d_09e0, &args![a]);

    parse_gives(e, true, &[0x1111, 0x2222]);
    e.register_double(GENERAL_DYNAMIC_CAST, |_, a| {
        if a[3] == RTTI_FLEE_PACKAGE {
            Ret::default()
        } else {
            a[0].into_ret()
        }
    });
    start_log(e);
    if stage == 3 {
        return args![a].to_vec();
    }

    e.call(0x005d_09e0, &args![a]);

    let idle = object_with(e, &[(0x428, V_FALSE), (0x410, V_ACTOR_RECORD)]);
    let b = command(e, idle);
    e.register_double(GENERAL_DYNAMIC_CAST, |_, a| a[0].into_ret());
    start_log(e);
    if stage == 4 {
        return args![b].to_vec();
    }

    e.call(0x005d_09e0, &args![b]);

    let player = set_player(e);
    let c = command(e, player);
    start_log(e);
    if stage == 5 {
        return args![c].to_vec();
    }

    e.call(0x005d_09e0, &args![c]);

    let none = command(e, 0);
    if stage == 6 {
        return args![none].to_vec();
    }

    e.call(0x005d_09e0, &args![none]);
    e.register_double(WORLD_GET_PROCESS, |_, _| Ret::default());
    start_log(e);
    if stage == 7 {
        return args![a].to_vec();
    }

    e.call(0x005d_09e0, &args![a]);

    e.register_double(GENERAL_DYNAMIC_CAST, |_, _| Ret::default());
    if stage == 8 {
        return args![a].to_vec();
    }

    e.call(0x005d_09e0, &args![a]);
    parse_gives(e, false, &[]);
    args![a].to_vec()
}

fn prepare_play_magic_shader_adds_the_effect_when_it_initialises(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine3(e);
    let player = magic_scene(e, true);
    e.register_double(SCOPE_GUARD_CONSTRUCT, |_, _| Ret::default());
    e.register_double(SCOPE_GUARD_DESTRUCT, |_, _| Ret::default());
    let effect = hit_effect(e, V_HIT_INITIALISED);
    e.register_double(MAGIC_SHADER_HIT_EFFECT_CONSTRUCT, move |_, _| {
        effect.into_ret()
    });
    let reference = object_with(e, &[(0x1d0, V_NONZERO)]);
    let a = command(e, reference);
    parse_gives(e, true, &[0x3131]);
    set_echo(e, true);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_1b80, &args![a]);
    assert_parsed(e, reference);

    parse_gives(e, true, &[0x3131, 1.0f32.to_bits()]);
    let b = command(e, 0);
    e.mem.set_u32(player, e.mem.u32(reference));
    start_log(e);
    if stage == 1 {
        return args![b].to_vec();
    }

    e.call(0x005d_1b80, &args![b]);

    parse_gives(e, false, &[]);
    args![a].to_vec()
}

fn prepare_play_magic_shader_destroys_an_effect_that_fails_to_initialise(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine3(e);
    magic_scene(e, true);
    e.register_double(SCOPE_GUARD_CONSTRUCT, |_, _| Ret::default());
    e.register_double(SCOPE_GUARD_DESTRUCT, |_, _| Ret::default());
    let effect = hit_effect(e, V_HIT_FAILED);
    e.register_double(MAGIC_SHADER_HIT_EFFECT_CONSTRUCT, move |_, _| {
        effect.into_ret()
    });
    let reference = object_with(e, &[(0x1d0, V_NONZERO)]);
    let a = command(e, reference);
    parse_gives(e, true, &[0x3131]);
    set_echo(e, true);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_1b80, &args![a]);

    e.register_double(WORLD_GET_REFERENCE_NAME, |_, _| Ret::default());
    start_log(e);
    args![a].to_vec()
}

fn prepare_play_magic_shader_does_nothing_without_a_loaded_cell_or_3d(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine3(e);
    magic_scene(e, false);
    e.register_double(SCOPE_GUARD_CONSTRUCT, |_, _| Ret::default());
    let reference = object_with(e, &[(0x1d0, V_NONZERO)]);
    let a = command(e, reference);
    parse_gives(e, true, &[0x3131]);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_1b80, &args![a]);

    e.register_double(TES_IS_CELL_LOADED, |_, _| true.into_ret());
    let no_3d = object_with(e, &[(0x1d0, V_FALSE)]);
    let b = command(e, no_3d);
    args![b].to_vec()
}

fn prepare_push_actor_away_pushes_the_actor_with_the_knockback_vector(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (_actor, _process, _) = push_actor_scene(e);
    let this_obj = non_actor_with(e, &[(REFR_GET_VECTOR_SLOT, V_VECTOR)]);
    let a = world_command(e, this_obj);
    world_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_6b60, &args![a]);
    world_assert_parsed(e, this_obj);

    e.register_double(PROCESS_FIELD_28, |_, _| 1u32.into_ret());
    world_start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_6b60, &args![a]);

    e.register_double(PROCESS_FIELD_28, |_, _| Ret::default());
    e.register_double(WORLD_GET_PROCESS, |_, _| Ret::default());
    world_start_log(e);
    args![a].to_vec()
}

fn prepare_push_actor_away_by_the_player_evaluates_the_form_first(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (actor, process, _) = push_actor_scene(e);
    let player = actor_with(e, &[(REFR_GET_VECTOR_SLOT, V_VECTOR)]);
    e.set_global(WORLD_PLAYER, player);
    let list = e.mem.alloc(16);
    e.register_double(V_PROCESS_LIST, move |_, _| list.into_ret());
    let player_process = world_object_with(e, &[(PROCESS_GET_LIST_SLOT, V_PROCESS_LIST)]);
    e.register_double(WORLD_GET_PROCESS, move |_, a| {
        if a[0] == actor {
            process.into_ret()
        } else {
            player_process.into_ret()
        }
    });
    e.register_double(FIELD_AT_8, |_, _| 4u32.into_ret());
    e.register_double(GENERAL_GET_BASE_FORM, |_, _| 0xf00du32.into_ret());
    e.register_double(PUSH_ACTOR_AWAY, |_, _| Ret::default());
    let a = world_command(e, player);
    world_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_6b60, &args![a]);

    e.register_double(V_PROCESS_LIST, |_, _| Ret::default());
    world_start_log(e);
    args![a].to_vec()
}

fn prepare_push_actor_away_logs_a_non_actor_target(e: &mut Engine, stage: u32) -> Vec<u32> {
    world_engine(e);
    let target = non_actor_with(e, &[]);
    let script_obj = world_object_with(e, &[(NAME_SLOT, V_NAME_SLOT)]);
    e.register_double(V_NAME_SLOT, |_, _| 0x5c5cu32.into_ret());
    e.register_double(UTILITY_LOG_STUB, |_, _| Ret::default());
    let mut a = world_command(e, 0);
    a.script_obj = Ptr::new(script_obj);
    world_parse_gives(e, true, &[target, 1]);
    world_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_6b60, &args![a]);

    a.script_obj = Ptr::NULL;
    world_start_log(e);
    args![a].to_vec()
}

fn prepare_clear_package_flag_clears_the_package_flag_unless_the_player_has_too_many_followers(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let (actor, package, _process) = package_scene(e, 2, true);
    parse_gives(e, true, &[package]);
    let a = command(e, actor);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_dc10, &args![a]);
    assert_parsed(e, actor);

    let (actor, package, process) = package_scene(e, 7, true);
    let vtable = e.mem.alloc(0x800);
    e.mem.set_u32(vtable + PROCESS_GET_TARGET_SLOT, V_TARGET);
    e.mem.set_u32(process, vtable);
    let player = follower_scene(e, 0x5555, false, 9, 3);
    parse_gives(e, true, &[package]);
    let a = command(e, actor);
    start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005c_dc10, &args![a]);

    let player_target = player;
    follower_scene(e, player_target, false, 4, 3);
    start_log(e);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005c_dc10, &args![a]);

    follower_scene(e, player_target, false, 3, 3);
    start_log(e);
    if stage == 3 {
        return args![a].to_vec();
    }

    e.call(0x005c_dc10, &args![a]);

    follower_scene(e, player_target, true, 9, 3);
    start_log(e);
    if stage == 4 {
        return args![a].to_vec();
    }

    e.call(0x005c_dc10, &args![a]);

    let (actor, package, _) = package_scene(e, 4, true);
    parse_gives(e, true, &[package]);
    let a = command(e, actor);
    start_log(e);
    if stage == 5 {
        return args![a].to_vec();
    }

    e.call(0x005c_dc10, &args![a]);

    let (actor, package, _) = package_scene(e, 2, false);
    parse_gives(e, true, &[package]);
    let a = command(e, actor);
    start_log(e);
    if stage == 6 {
        return args![a].to_vec();
    }

    e.call(0x005c_dc10, &args![a]);

    parse_gives(e, false, &[]);
    args![a].to_vec()
}

fn prepare_equip_item_queues_the_item_and_tells_the_player(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine2(e);
    inventory_doubles(e);
    let player = set_player(e);
    let process = object_with(e, &[(0x580, V_PROCESS)]);
    e.register_double(WORLD_GET_PROCESS, move |_, _| process.into_ret());
    let item = object(e);

    e.register_double(GET_INVENTORY_ITEM, |_, _| Ret::default());
    let a = command_with_script(e, player, 0x5000);
    parse_gives(e, true, &[item, 1, 0]);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_0060, &args![a]);

    parse_gives(e, true, &[item, 0xffff_ffff, 1]);
    start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_0060, &args![a]);

    let npc = object(e);
    let b = command_with_script(e, npc, 0x5000);
    parse_gives(e, true, &[item, 1, 0]);
    start_log(e);
    if stage == 2 {
        return args![b].to_vec();
    }

    e.call(0x005d_0060, &args![b]);

    e.register_double(GET_CONTAINER_CHANGES, |_, _| Ret::default());
    start_log(e);
    args![b].to_vec()
}

fn prepare_equip_item_leaves_a_worn_item_alone(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine2(e);
    inventory_doubles(e);
    let player = set_player(e);
    let process = object_with(e, &[(0x580, V_PROCESS)]);
    e.register_double(WORLD_GET_PROCESS, move |_, _| process.into_ret());
    let item = object(e);
    let worn_list = object(e);
    e.mem.set_u8(worn_list + 0x10, 1);
    let entry = entry_with_list(e, worn_list);
    e.register_double(GET_INVENTORY_ITEM, move |_, _| entry.into_ret());
    let a = command_with_script(e, player, 0x5000);
    parse_gives(e, true, &[item, 5, 0]);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_0060, &args![a]);

    let plain_list = object(e);
    let entry = entry_with_list(e, plain_list);
    e.register_double(GET_INVENTORY_ITEM, move |_, _| entry.into_ret());
    start_log(e);
    args![a].to_vec()
}

fn prepare_equip_item_reports_a_missing_item_and_bad_parameters(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine2(e);
    inventory_doubles(e);
    let player = set_player(e);
    e.register_double(V_NAME, |_, _| 0xbbbb.into_ret());
    let script = object_with(e, &[(0x130, V_NAME)]);
    let a = command_with_script(e, player, script);
    parse_gives(e, true, &[0, 1, 0]);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_0060, &args![a]);

    let none = command_with_script(e, 0, script);
    start_log(e);
    if stage == 1 {
        return args![none].to_vec();
    }

    e.call(0x005d_0060, &args![none]);

    e.register_double(GENERAL_DYNAMIC_CAST, |_, _| Ret::default());
    parse_gives(e, true, &[player, 1, 0]);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005d_0060, &args![a]);

    parse_gives(e, false, &[]);
    args![a].to_vec()
}

fn prepare_play_movie_plays_the_movie_between_the_audio_and_io_calls(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine3(e);
    movie_scene(e, false);
    let a = command(e, 0);

    parse_gives(e, true, &[0x4142_4344, 1, 1, 0, 1]);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_15d0, &args![a]);
    let parse = &calls(e, QUEST_PARSE_PARAMETERS)[0];

    let _ = parse[7];

    parse_gives(e, true, &[0, 0, 0, 1, 1]);
    start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_15d0, &args![a]);

    let _ = &calls(e, MOVIE_PLAYER_PLAY)[0];

    movie_scene(e, true);
    start_log(e);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005d_15d0, &args![a]);

    parse_gives(e, false, &[]);
    start_log(e);
    args![a].to_vec()
}

fn prepare_sex_change_toggles_by_default(e: &mut Engine, stage: u32) -> Vec<u32> {
    sex_engine(e);
    let (actor, _base) = sex_actor(e, 0);
    quest_parse_gives(e, true, &[0xffff_ffff, 0]);
    let a = script(e, actor);
    quest_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_65a0, &args![a]);

    e.mem.set_u32(actor + 0x150, 1);
    quest_start_log(e);
    args![a].to_vec()
}

fn prepare_sex_change_to_a_given_sex_does_nothing_when_it_is_already_that_sex(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    sex_engine(e);
    let (actor, _base) = sex_actor(e, 1);
    let a = script(e, actor);

    quest_parse_gives(e, true, &[1, 0]);
    quest_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_65a0, &args![a]);

    quest_parse_gives(e, true, &[0, 0]);
    quest_start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005c_65a0, &args![a]);

    e.mem.set_u32(actor + 0x150, 0);
    quest_parse_gives(e, true, &[1, 0]);
    quest_start_log(e);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005c_65a0, &args![a]);

    e.mem.set_u32(actor + 0x150, 0xffff_ffff);
    quest_parse_gives(e, true, &[0xffff_ffff, 0]);
    quest_start_log(e);
    args![a].to_vec()
}

fn prepare_sex_change_copies_the_look_of_the_first_npc_of_the_new_sex(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    sex_engine(e);
    let (actor, _base) = sex_actor(e, 0);
    quest_parse_gives(e, true, &[1, 1]);
    let a = script(e, actor);
    quest_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_65a0, &args![a]);

    let search = &quest_calls(e, FIND_NPCS_OF_RACE_AND_SEX)[0];

    let _ = search[2];

    let (actor, _) = sex_actor(e, 0);
    let vtable = e.mem.u32(actor);
    e.mem.set_u32(vtable + 0x360, QUEST_V_FALSE);
    let a = script(e, actor);
    quest_start_log(e);
    args![a].to_vec()
}

fn prepare_sex_change_prints_the_new_sex_when_the_console_echo_is_on(e: &mut Engine) -> Vec<u32> {
    sex_engine(e);
    let (actor, _) = sex_actor(e, 0);
    quest_parse_gives(e, true, &[0xffff_ffff, 0]);
    let tls = e.tls();
    e.mem.set_u8(tls + QUEST_TLS_ECHO, 1);
    let message = e.mem.alloc(0x40);
    e.register_double(BS_STRING_FORMAT, move |e, a| {
        e.mem.set_u32(a[0], message);
        Ret::default()
    });
    let a = script(e, actor);
    quest_start_log(e);
    args![a].to_vec()
}

fn prepare_sex_change_falls_back_to_the_player_and_does_nothing_without_one(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    sex_engine(e);
    let (player, _base) = sex_actor(e, 0);
    e.set_global(QUEST_PLAYER, player);
    quest_parse_gives(e, true, &[0xffff_ffff, 0]);

    let other = quest_object_with(e, &[(0x218, QUEST_V_FALSE)]);
    let a = script(e, other);
    quest_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_65a0, &args![a]);

    let a = script(e, 0);
    quest_start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005c_65a0, &args![a]);

    e.set_global(QUEST_PLAYER, 0u32);
    quest_start_log(e);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005c_65a0, &args![a]);

    quest_parse_gives(e, false, &[]);
    args![a].to_vec()
}

fn prepare_unequip_worn_item_unequips_the_worn_item(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine2(e);
    inventory_doubles(e);
    let player = set_player(e);
    let process = object_with(e, &[(0x580, V_PROCESS)]);
    e.register_double(WORLD_GET_PROCESS, move |_, _| process.into_ret());
    e.register_double(GET_INVENTORY_CHANGES, |_, a| (a[0] + 0x2000).into_ret());
    e.register_double(WEARING_OBJECT, |_, _| 0x6600u32.into_ret());
    let item = object(e);
    let a = command(e, player);
    parse_gives(e, true, &[item, 1, 0]);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_0300, &args![a]);

    parse_gives(e, true, &[item, 0, 1]);
    start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_0300, &args![a]);

    let npc = object(e);
    let b = command(e, npc);
    parse_gives(e, true, &[item, 1, 0]);
    start_log(e);
    if stage == 2 {
        return args![b].to_vec();
    }

    e.call(0x005d_0300, &args![b]);

    e.register_double(WEARING_OBJECT, |_, _| Ret::default());
    start_log(e);
    if stage == 3 {
        return args![b].to_vec();
    }

    e.call(0x005d_0300, &args![b]);

    e.register_double(GET_INVENTORY_CHANGES, |_, _| Ret::default());
    if stage == 4 {
        return args![b].to_vec();
    }

    e.call(0x005d_0300, &args![b]);
    e.register_double(GENERAL_DYNAMIC_CAST, |_, _| Ret::default());
    if stage == 5 {
        return args![b].to_vec();
    }

    e.call(0x005d_0300, &args![b]);

    parse_gives(e, false, &[]);
    if stage == 6 {
        return args![b].to_vec();
    }

    e.call(0x005d_0300, &args![b]);
    parse_gives(e, true, &[item, 1, 0]);
    let none = command(e, 0);
    args![none].to_vec()
}

fn prepare_unequip_worn_item_without_an_item_marks_the_first_extra_list(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine2(e);
    inventory_doubles(e);
    e.register_double(GET_INVENTORY_CHANGES, |_, a| (a[0] + 0x2000).into_ret());
    e.register_double(UTILITY_OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(EXTRA_LIST_CONSTRUCT, |_, a| a[0].into_ret());
    e.register_double(LIST_HEAD_CONSTRUCT, |_, a| a[0].into_ret());
    e.register_double(GENERAL_LIST_APPEND, |_, _| Ret::default());
    let reference = object(e);
    let a = command(e, reference);
    parse_gives(e, true, &[0, 1, 0]);

    let existing = object(e);
    let entry = entry_with_list(e, existing);
    e.register_double(GET_INVENTORY_ITEM, move |_, _| entry.into_ret());
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_0300, &args![a]);

    let empty_entry = entry_with_list(e, 0);
    e.register_double(GET_INVENTORY_ITEM, move |_, _| empty_entry.into_ret());
    start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_0300, &args![a]);

    let bare = e.mem.alloc(8);
    e.mem.set_u32(bare, 0);
    e.register_double(GET_INVENTORY_ITEM, move |_, _| bare.into_ret());
    start_log(e);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005d_0300, &args![a]);

    let _ = e.mem.u32(bare);

    e.register_double(UTILITY_OPERATOR_NEW, |_, _| Ret::default());
    e.mem.set_u32(bare, 0);
    start_log(e);
    if stage == 3 {
        return args![a].to_vec();
    }

    e.call(0x005d_0300, &args![a]);

    e.register_double(GET_INVENTORY_ITEM, |_, _| Ret::default());
    start_log(e);
    args![a].to_vec()
}

fn prepare_toggle_combat_debug_without_a_name_switches_all_displays(e: &mut Engine) -> Vec<u32> {
    combat_debug_engine(e);
    e.mem.set_u8(COMBAT_DEBUG_READ_ORDER[5] + 4, 1);
    for global in COMBAT_DEBUG_READ_ORDER {
        if global != COMBAT_DEBUG_READ_ORDER[5] {
            e.mem.set_u8(global + 4, 0);
        }
    }
    world_set_echo(e, true);

    world_parse_gives(e, false, &[]);
    let this_obj = world_object(e);
    let a = world_command(e, this_obj);
    args![a].to_vec()
}

fn prepare_set_actor_levels_stores_the_levels_and_refills_the_worn_items(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine3(e);
    let actor = set_level_scene(e, false);
    let a = command(e, actor);
    parse_gives(e, true, &[10, 1, 3, 20]);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_0e30, &args![a]);

    parse_gives(e, true, &[10, 0]);
    start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_0e30, &args![a]);

    e.register_double(GENERAL_DYNAMIC_CAST, |_, a| {
        if a[3] == RTTI_TES_NPC && a[2] == RTTI_TES_ACTOR_BASE {
            Ret::default()
        } else {
            a[0].into_ret()
        }
    });
    start_log(e);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005d_0e30, &args![a]);

    e.register_double(GENERAL_DYNAMIC_CAST, |_, a| a[0].into_ret());

    e.register_double(REFERENCE_HAS_CONTAINER, |_, _| Ret::default());
    start_log(e);
    if stage == 3 {
        return args![a].to_vec();
    }

    e.call(0x005d_0e30, &args![a]);

    e.register_double(REFERENCE_HAS_CONTAINER, |_, _| 1u32.into_ret());
    e.register_double(GET_INVENTORY_CHANGES, |_, _| Ret::default());
    start_log(e);
    if stage == 4 {
        return args![a].to_vec();
    }

    e.call(0x005d_0e30, &args![a]);

    e.register_double(GENERAL_DYNAMIC_CAST, |_, _| Ret::default());
    start_log(e);
    if stage == 5 {
        return args![a].to_vec();
    }

    e.call(0x005d_0e30, &args![a]);

    e.register_double(GENERAL_DYNAMIC_CAST, |_, a| a[0].into_ret());
    parse_gives(e, false, &[]);
    args![a].to_vec()
}

fn prepare_set_actor_levels_forces_the_players_level(e: &mut Engine) -> Vec<u32> {
    engine3(e);
    let actor = set_level_scene(e, true);
    let _ = set_player(e);
    let a = command(e, actor);
    parse_gives(e, true, &[0x1_0010]);
    start_log(e);
    args![a].to_vec()
}

fn prepare_place_picked_form_places_the_form_where_the_player_looks(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    pick_engine(e);
    let health = n045_object(e, &[(0x10, 0x0050_0040)]);
    e.register_double(0x0050_0040, |_, _| ret(50));
    e.register_double(0x0050_0030, |_, _| ret(1));
    let form = n045_object(e, &[(0xe4, 0x0050_0030)]);
    e.register_double(GET_FORM_AS_HEALTH_FORM, move |_, _| ret(health));
    e.register_double(IS_POSITION_LOADED, |_, _| ret(1));
    e.register_double(0x0050_0050, ok);
    let placed = n045_object(e, &[(0x100, 0x0050_0010), (0x41c, 0x0050_0050)]);
    e.register_double(N045_PLACE_REFERENCE, move |_, _| ret(placed));
    e.set_global::<f64>(N045_HEALTH_SCALE, 0.5);
    e.set_global::<u32>(N045_ANGLE_CONSTANT, 1.0f32.to_bits());
    parse_writes(e, vec![form, 1, 0, 1.5f32.to_bits()]);
    let (a, _result) = script_args(e, 0);
    if stage == 0 {
        return (words(a)).to_vec();
    }

    e.call(0x005d_f040, &words(a));
    e.register_double(N045_PLACE_REFERENCE, |_, _| ret(0));
    if stage == 1 {
        return (words(a)).to_vec();
    }

    e.call(0x005d_f040, &words(a));
    e.register_double(0x0050_0030, |_, _| ret(0));
    if stage == 2 {
        return (words(a)).to_vec();
    }

    e.call(0x005d_f040, &words(a));

    e.register_double(QUEST_PARSE_PARAMETERS, |_, _| ret(0));
    (words(a)).to_vec()
}

fn prepare_show_inventory_prints_nothing_for_an_empty_inventory(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    world_engine(e);
    let actor = actor_with(e, &[]);
    e.register_double(GET_INVENTORY_COUNT, |_, _| 0u32.into_ret());
    let a = world_command(e, actor);
    world_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_6d40, &args![a]);

    e.register_double(GET_INVENTORY_COUNT, |_, _| u32::MAX.into_ret());
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_6d40, &args![a]);

    let a = world_command(e, 0);
    world_start_log(e);
    args![a].to_vec()
}

fn prepare_show_inventory_lists_the_entries_by_form_type(e: &mut Engine, stage: u32) -> Vec<u32> {
    world_engine(e);
    name_functions(e, 1, 0xabcd);
    let actor = actor_with(e, &[(NAME_SLOT, V_NAME_SLOT)]);
    let a = world_command(e, actor);

    let forms: Vec<u32> = (0..3)
        .map(|_| world_object_with(e, &[(NAME_SLOT, V_NAME_SLOT)]))
        .collect();
    let items: Vec<u32> = (0..3).map(|_| e.mem.alloc(16)).collect();
    for (item, form) in items.iter().zip(&forms) {
        e.mem.set_u32(item + 8, *form);
    }
    e.mem.set_u32(items[0] + 4, 2);
    e.mem.set_u32(items[1] + 4, 1);
    e.mem.set_u32(items[2] + 4, 30);
    e.register_double(GET_INVENTORY_COUNT, |_, _| 4u32.into_ret());
    let entries = items.clone();
    e.register_double(GET_INVENTORY_ENTRY, move |_, a| {
        entries.get(a[1] as usize).copied().unwrap_or(0).into_ret()
    });
    e.register_double(FIELD_AT_8, |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register_double(GENERAL_LIST_NEXT, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(UTILITY_GET_FORM_ID, |_, a| (a[0] + 0x1000).into_ret());
    let form_types = forms.clone();
    e.register_double(GENERAL_FORM_TYPE, move |_, a| {
        let which = form_types.iter().position(|f| *f == a[0]).unwrap();
        [0x28u32, 0x18, 0x31][which].into_ret()
    });
    e.register_double(ACTOR_CAN_EQUIP, |_, _| false.into_ret());
    e.register_double(ITEM_CHANGE_GET_WORN, |_, a| (a[0] % 16 == 0).into_ret());
    e.register_double(WORLD_ITEM_CHANGE_GET_ITEM_HEALTH, |_, a| {
        (if a[1] == 0 { 120.0f32 } else { 75.5f32 }).into_ret()
    });
    e.register_double(GET_FORM_AS_BIPED_MODEL_LIST, |_, _| Ret::default());
    e.register_double(INVENTORY_ENTRY_RELEASE, |_, _| Ret::default());
    world_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_6d40, &args![a]);
    let _ = |item: u32| {
        if item % 16 == 0 {
            TEXT_WORN
        } else {
            WORLD_EMPTY_STRING
        }
    };
    let [_h0_low, _h0_high] = f64_words(120.0);
    let [_h1_low, _h1_high] = f64_words(75.5);

    e.register_double(ACTOR_CAN_EQUIP, |_, _| true.into_ret());
    world_start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_6d40, &args![a]);

    let plain = non_actor_with(e, &[(NAME_SLOT, V_NAME_SLOT)]);
    let a = world_command(e, plain);
    world_start_log(e);
    args![a].to_vec()
}

fn prepare_show_inventory_names_forms_without_a_name_slot_text_and_lists_biped_models(
    e: &mut Engine,
) -> Vec<u32> {
    world_engine(e);

    name_functions(e, 0, 0xabcd);
    let reference = world_object_with(e, &[(REFR_IS_ACTOR_SLOT, V_NOT_ACTOR)]);
    e.register_double(V_NOT_ACTOR, |_, _| false.into_ret());
    let a = world_command(e, reference);
    let form = e.mem.alloc(16);
    let item = e.mem.alloc(16);
    e.mem.set_u32(item + 8, form);
    e.mem.set_u32(item + 4, 1);
    e.register_double(GET_INVENTORY_COUNT, |_, _| 1u32.into_ret());
    e.register_double(GET_INVENTORY_ENTRY, move |_, _| item.into_ret());
    e.register_double(FIELD_AT_8, |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register_double(GENERAL_LIST_NEXT, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(UTILITY_GET_FORM_ID, |_, a| (a[0] + 0x1000).into_ret());
    e.register_double(GENERAL_FORM_TYPE, |_, _| 0x31u32.into_ret());
    e.register_double(ITEM_CHANGE_GET_WORN, |_, _| false.into_ret());
    e.register_double(INVENTORY_ENTRY_RELEASE, |_, _| Ret::default());

    let list = e.mem.alloc(16);
    let owner = e.mem.alloc(0x40);
    e.mem.set_u32(list + 4, owner);
    let (first, second) = (e.mem.alloc(16), e.mem.alloc(16));
    let node_b = e.mem.alloc(16);
    e.mem.set_u32(owner + 0x18, first);
    e.mem.set_u32(owner + 0x1c, node_b);
    e.mem.set_u32(node_b, second);
    e.register_double(FIELD_ADDRESS_18, |_, a| (a[0] + 0x18).into_ret());
    e.register_double(GET_FORM_AS_BIPED_MODEL_LIST, move |_, _| list.into_ret());
    e.register_double(POINT3_DEFAULT_CONSTRUCT, |_, a| a[0].into_ret());
    world_start_log(e);
    args![a].to_vec()
}

fn prepare_play_magic_effect_creates_a_particle_effect_for_a_reference_without_3d(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine3(e);
    magic_scene(e, true);

    let rotation = e.mem.alloc(12);
    e.mem.set_f32(rotation + 8, 0.5);
    let position = e.mem.alloc(12);
    for (i, value) in [1.0f32, 2.0, 3.0].iter().enumerate() {
        e.mem.set_f32(position + 4 * i as u32, *value);
    }
    e.register_double(V_POSITION, move |_, _| position.into_ret());
    e.register_double(REFERENCE_GET_ROTATION, move |_, _| rotation.into_ret());

    e.register_double(FLOAT_FUNCTION_A, |_, a| {
        (f32::from_bits(a[0]) * 2.0).into_ret()
    });
    e.register_double(FLOAT_FUNCTION_B, |_, a| {
        (f32::from_bits(a[0]) + 10.0).into_ret()
    });
    e.register_double(POINT3_CONSTRUCT, |e, a| {
        for i in 0..3 {
            e.mem.set_u32(a[0] + 4 * i, a[1 + i as usize]);
        }
        Ret::default()
    });
    e.register_double(V_MODEL_PATH, |_, _| 0x7a7au32.into_ret());
    e.register_double(CREATE_PARTICLE_EFFECT, |_, _| 0xeff0u32.into_ret());
    e.register_double(PARTICLE_EFFECT_SET_NAME, |_, _| Ret::default());
    let reference = object_with(e, &[(0x1d0, V_FALSE), (0x1f4, V_POSITION)]);
    let setting = e.mem.alloc(0x40);
    let model_vtable = e.mem.alloc(0x40);
    e.mem.set_u32(model_vtable + 0x14, V_MODEL_PATH);
    e.mem.set_u32(setting + 0x18, model_vtable);
    let a = command(e, reference);
    parse_gives(e, true, &[setting]);
    set_echo(e, true);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_1dc0, &args![a]);
    assert_parsed(e, reference);

    e.register_double(TES_IS_CELL_LOADED, |_, _| false.into_ret());
    start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_1dc0, &args![a]);

    parse_gives(e, false, &[]);
    args![a].to_vec()
}

fn prepare_play_magic_effect_adds_a_model_hit_effect_that_initialises(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine3(e);
    let (setting, _effect, reference) = model_scene(e, 5, V_HIT_INITIALISED);
    let a = command(e, reference);
    parse_gives(e, true, &[setting, 4.0f32.to_bits()]);
    set_echo(e, true);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_1dc0, &args![a]);

    parse_gives(e, true, &[setting]);
    start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_1dc0, &args![a]);

    e.register_double(WORLD_GET_REFERENCE_NAME, |_, _| Ret::default());
    start_log(e);
    args![a].to_vec()
}

fn prepare_play_magic_effect_destroys_a_model_hit_effect_that_fails(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine3(e);
    let (setting, _effect, reference) = model_scene(e, 5, V_HIT_FAILED);
    let a = command(e, reference);
    parse_gives(e, true, &[setting]);
    set_echo(e, true);
    start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005d_1dc0, &args![a]);

    e.register_double(WORLD_GET_REFERENCE_NAME, |_, _| Ret::default());
    start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005d_1dc0, &args![a]);

    e.register_double(WORLD_GET_REFERENCE_NAME, |_, _| 0xaaaau32.into_ret());
    e.register_double(STRING_LENGTH_AT_4, |_, _| Ret::default());
    start_log(e);
    if stage == 2 {
        return args![a].to_vec();
    }

    e.call(0x005d_1dc0, &args![a]);

    parse_gives(e, true, &[0]);
    start_log(e);
    if stage == 3 {
        return args![a].to_vec();
    }

    e.call(0x005d_1dc0, &args![a]);

    e.register_double(TES_IS_CELL_LOADED, |_, _| false.into_ret());
    start_log(e);
    args![a].to_vec()
}

fn prepare_blend_face_blends_the_face_of_the_chosen_npc_into_the_actor(e: &mut Engine) -> Vec<u32> {
    let b = blend_engine(e);
    utility_start_log(e);
    args![b.actor, b.source, 50i32].to_vec()
}

fn prepare_blend_face_replaces_an_existing_array_and_handles_an_empty_list(
    e: &mut Engine,
) -> Vec<u32> {
    let b = blend_engine(e);

    let old_block = e.mem.alloc(0x84);
    e.mem.set_u32(old_block, 4);
    e.mem.set_u32(b.actor_npc + 0x1b4, old_block + 4);

    e.mem.set_u32(b.slot, 0);
    let still = utility_object_with(e, &[(REFERENCE_SLOT_1D0, UTILITY_V_FALSE)]);
    e.register_double(GENERAL_GET_BASE_FORM, move |_, args| {
        if args[0] == still {
            0xaa00u32.into_ret()
        } else {
            0x5500u32.into_ret()
        }
    });
    utility_start_log(e);
    args![still, b.source, -25i32].to_vec()
}

fn prepare_blend_face_needs_both_objects(e: &mut Engine, stage: u32) -> Vec<u32> {
    let b = blend_engine(e);
    utility_start_log(e);
    if stage == 0 {
        return args![0u32, b.source, 50i32].to_vec();
    }

    e.call(0x005d_9bc0, &args![0u32, b.source, 50i32]);
    args![b.actor, 0u32, 50i32].to_vec()
}

fn prepare_place_pick_marker_places_a_marker_at_the_pick(e: &mut Engine, stage: u32) -> Vec<u32> {
    base_engine(e);

    COMBAT_MODES.with(|m| m.borrow_mut().clear());
    e.on_site_for_test(0x005d_bcfd, combat_mode_answer);
    let (a, _) = script_args(e, 0);
    e.register_double(QUEST_PARSE_PARAMETERS, |_, _| ret(0));
    if stage == 0 {
        return (words(a)).to_vec();
    }

    e.call(0x005d_b870, &words(a));
    parse_writes(e, vec![2]);
    if stage == 1 {
        return (words(a)).to_vec();
    }

    e.call(0x005d_b870, &words(a));

    let point = e.mem.alloc(0xc);
    e.mem.set_f32(point, 1.0);
    e.mem.set_f32(point + 4, 2.0);
    e.mem.set_f32(point + 8, 3.0);
    e.register_double(0x0050_0000, move |_, _| ret(point));
    e.register_double(0x0050_0010, |_, _| ret(1));
    e.register_double(0x0050_0020, ok);
    e.register_double(0x0050_0030, |_, _| ret(4));
    let this = n045_object(
        e,
        &[
            (0x1f4, 0x0050_0000),
            (0x100, 0x0050_0010),
            (0x48, 0x0050_0020),
            (0x1d0, 0x0050_0030),
        ],
    );
    e.register_double(REFERENCE_GET_ROTATION, move |_, _| ret(point));
    e.register_double(N045_TES_PICK, ok);
    e.register_double(N045_PICK_RESULT_OBJECT, |_, a| ret(a[0]));
    e.register_double(N045_RESULT_TEST, |_, _| ret(0));
    let placed = n045_object(e, &[(0x48, 0x0050_0020)]);
    e.register_double(N045_PLACE_REFERENCE, move |_, _| ret(placed));
    e.set_global::<u32>(N045_FORM_MODE_2, 0x7200);
    e.set_global::<u32>(N045_FORM_OTHER, 0x7300);
    e.set_global::<u32>(N045_DATA_HANDLER, 0x7400);
    e.set_global::<f64>(N045_HEIGHT_UP, 0.5);
    e.set_global::<f64>(N045_HEIGHT_DOWN, 0.25);
    let heights = std::rc::Rc::new(std::cell::Cell::new((0.0f32, 0.0f32)));
    let h1 = heights.clone();
    e.register_double(N045_PICK_SET_START, move |e, a| {
        h1.set((e.mem.f32(a[1] + 8), h1.get().1));
        Ret::default()
    });
    let h2 = heights.clone();
    e.register_double(N045_PICK_SET_END, move |e, a| {
        h2.set((h2.get().0, e.mem.f32(a[1] + 8)));
        Ret::default()
    });
    let (a, _) = script_args(e, this);
    if stage == 2 {
        return (words(a)).to_vec();
    }

    e.call(0x005d_b870, &words(a));
    e.register_double(N045_RESULT_TEST, |_, _| ret(1));
    e.register_double(GENERAL_NI_POINTER_GET, |_, _| ret(0x6600));
    e.register_double(N045_OBJECT_OF, |_, a| ret(a[0]));
    e.register_double(N045_OBJECT_TEST, |_, _| ret(1));
    parse_writes(e, vec![1]);
    if stage == 3 {
        return (words(a)).to_vec();
    }

    e.call(0x005d_b870, &words(a));
    e.register_double(N045_OBJECT_TEST, |_, _| ret(0));
    e.register_double(N045_PICK_RESULT_OBJECT, |e, a| {
        e.mem.set_u32(a[0] + 0x20, 0xffff_ffff);
        ret(a[0])
    });
    if stage == 4 {
        return (words(a)).to_vec();
    }

    e.call(0x005d_b870, &words(a));
    e.set_jip_patches(engine_core::extend::jip_patches::INSTALLED);
    let mode = [1u32, 2][0];

    parse_writes(e, vec![mode]);
    if stage == 5 {
        return (words(a)).to_vec();
    }

    e.call(0x005d_b870, &words(a));
    let mode = [1u32, 2][1];

    parse_writes(e, vec![mode]);
    (words(a)).to_vec()
}

fn prepare_texture_palette_uses_the_name_it_is_given(e: &mut Engine, stage: u32) -> Vec<u32> {
    dump_engine(e);
    e.register_double(QUEST_PARSE_PARAMETERS, |e, a| {
        e.mem.set_cstr(a[7], b"mine.txt");
        true.into_ret()
    });
    let paths: std::rc::Rc<std::cell::RefCell<Vec<Vec<u8>>>> = Default::default();
    let log = paths.clone();
    e.register_double(BS_FILE_CONSTRUCT, move |e, a| {
        log.borrow_mut().push(e.mem.cstr(a[1]));
        Ret::default()
    });
    let a = script(e, 0);
    quest_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_5a70, &args![a]);

    e.register_double(QUEST_PARSE_PARAMETERS, |_, _| false.into_ret());
    quest_start_log(e);
    args![a].to_vec()
}

fn prepare_texture_palette_without_parameters_names_the_file_after_the_place(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    dump_engine(e);
    let mut a = script(e, 0);
    a.param_info = 0;

    let interior = quest_object_with(e, &[(0x130, V_KIND + 9)]);
    e.register_double(GET_INTERIOR_CELL, move |_, _| interior.into_ret());
    quest_start_log(e);
    if stage == 0 {
        return args![a].to_vec();
    }

    e.call(0x005c_5a70, &args![a]);

    let _naming = &quest_calls(e, FORMAT_INTO_BUFFER)[0];

    e.register_double(GET_INTERIOR_CELL, |_, _| 0u32.into_ret());
    let world = quest_object_with(e, &[(0x130, V_KIND + 8)]);
    e.register_double(TES_GET_WORLD_SPACE, move |_, _| world.into_ret());
    e.register_double(GET_D3D_TEXTURE, |_, _| 3u32.into_ret());
    e.register_double(PROCESS_FIELD_28, |_, _| 4u32.into_ret());
    quest_start_log(e);
    if stage == 1 {
        return args![a].to_vec();
    }

    e.call(0x005c_5a70, &args![a]);
    let _ = &quest_calls(e, FORMAT_INTO_BUFFER)[0];

    e.register_double(TES_GET_WORLD_SPACE, |_, _| 0u32.into_ret());
    quest_start_log(e);
    args![a].to_vec()
}

fn prepare_texture_palette_lists_the_textures_with_their_category(e: &mut Engine) -> Vec<u32> {
    dump_engine(e);
    for (addr, text) in [
        (PATH_ARMOR, "\\armor\\"),
        (PATH_CREATURES, "\\creatures\\"),
        (PATH_CHARACTERS, "\\characters\\"),
        (PATH_PIPBOY, "\\pipboy3000\\"),
        (PATH_WEAPONS, "\\weapons\\"),
        (PATH_DECALS, "\\decals\\"),
        (PATH_PROJECTILES, "\\projectiles\\"),
        (PATH_FONTS, "\\fonts\\"),
        (PATH_INTERFACE, "\\interface\\"),
        (PATH_EFFECTS, "\\effects\\"),
        (PATH_GORE, "\\gore\\"),
        (PATH_SKY, "\\sky\\"),
        (PATH_LOD, "\\lod\\"),
        (PATH_WATER, "\\water\\"),
    ] {
        put_str(e, addr, text);
    }

    let vtable = e.mem.alloc(0x100);
    let owner_name = e.mem.alloc(8);
    let owner = e.mem.alloc(8);
    e.mem.set_u32(owner, owner_name);
    e.register_double(V_KIND + 1, move |_, _| owner.into_ret());
    e.register_double(V_KIND + 2, |_, _| 128u32.into_ret());
    e.register_double(V_KIND + 3, |_, _| 64u32.into_ret());
    e.register_double(V_KIND + 4, |_, a| a[0].into_ret());
    e.mem.set_u32(vtable + 0x08, V_KIND + 1);
    e.mem.set_u32(vtable + 0x94, V_KIND + 2);
    e.mem.set_u32(vtable + 0x98, V_KIND + 3);
    e.mem.set_u32(vtable + 0x9c, V_KIND + 4);
    let armor_name = e.mem.alloc(0x40);
    put_str(e, armor_name, "textures\\armor\\vault.dds");
    let empty = e.mem.alloc(8);
    let mut textures = vec![];
    for (is_source, name, kind) in [(1, armor_name, 3), (1, 0, 1), (0, empty, 1)] {
        let t = e.mem.alloc(0x60);
        e.mem.set_u32(t, vtable);
        e.mem.set_u32(t + 4, 3);
        e.mem.set_u32(t + 0x24, 0xd3d0 + textures.len() as u32);
        e.mem.set_u32(t + 0x30, is_source);
        e.mem.set_u32(t + 0x34, name);
        e.mem.set_u32(t + 0x38, kind);
        textures.push(t);
    }
    for i in 0..2 {
        e.mem.set_u32(textures[i] + 0x2c, textures[i + 1]);
    }
    let first = textures[0];
    e.register_double(FIRST_TEXTURE, move |_, _| first.into_ret());
    e.register_double(PACKAGE_GET_LOCATION, |e, a| {
        e.mem.u32(a[0] + 0x2c).into_ret()
    });
    e.register_double(GET_D3D_TEXTURE, |e, a| e.mem.u32(a[0] + 0x24).into_ret());
    e.register_double(NI_POINTER_ASSIGN, assign_texture_pointer);
    e.register_double(NI_POINTER_SET, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(TEXTURE_IS_SOURCE, |e, a| {
        (e.mem.u32(a[1] + 0x30) != 0).into_ret()
    });

    e.register_double(NAME_TEXT, |e, a| e.mem.u32(a[0] + 0x34).into_ret());
    e.register_double(TEXTURE_NODE_NAME, |_, a| a[0].into_ret());
    e.register_double(TEXTURE_MEMBER, |_, a| a[0].into_ret());
    e.register_double(D3D_FORMAT_ID, |_, a| (a[0] + 1).into_ret());
    e.register_double(GET_D3D_FORMAT_STRING, |_, a| (a[0] + 2).into_ret());
    e.register_double(TEXTURE_KIND, |e, a| e.mem.u32(a[0] + 0x38).into_ret());
    let mut a = script(e, 0);
    a.param_info = 0;
    quest_start_log(e);
    args![a].to_vec()
}

fn assign_texture_pointer(e: &mut Engine, a: &[u32]) -> Ret {
    let value = e.mem.u32(a[1]);
    e.mem.set_u32(a[0], value);
    Ret::default()
}

fn prepare_texture_palette_categories_follow_the_path_variant_0(e: &mut Engine) -> Vec<u32> {
    let (path, _category) = [
        ("a\\creatures\\x", CATEGORY_ACTOR),
        ("a\\projectiles\\x", CATEGORY_ACTOR),
        ("a\\interface\\x", CATEGORY_MENUS),
        ("a\\gore\\x", CATEGORY_EFFECTS),
        ("a\\sky\\x", CATEGORY_SKY),
        ("a\\lod\\x", CATEGORY_LOD),
        ("a\\water\\x", CATEGORY_WATER),
        ("a\\other\\x", CATEGORY_MISCREF),
    ][0];

    dump_engine(e);
    for (addr, text) in [
        (PATH_ARMOR, "\\armor\\"),
        (PATH_CREATURES, "\\creatures\\"),
        (PATH_CHARACTERS, "\\characters\\"),
        (PATH_PIPBOY, "\\pipboy3000\\"),
        (PATH_WEAPONS, "\\weapons\\"),
        (PATH_DECALS, "\\decals\\"),
        (PATH_PROJECTILES, "\\projectiles\\"),
        (PATH_FONTS, "\\fonts\\"),
        (PATH_INTERFACE, "\\interface\\"),
        (PATH_EFFECTS, "\\effects\\"),
        (PATH_GORE, "\\gore\\"),
        (PATH_SKY, "\\sky\\"),
        (PATH_LOD, "\\lod\\"),
        (PATH_WATER, "\\water\\"),
    ] {
        put_str(e, addr, text);
    }
    let name = e.mem.alloc(0x40);
    put_str(e, name, path);
    let vtable = e.mem.alloc(0x100);
    let owner = e.mem.alloc(8);
    e.register_double(V_KIND + 1, move |_, _| owner.into_ret());
    e.mem.set_u32(vtable + 0x08, V_KIND + 1);
    e.register_double(V_KIND + 4, |_, a| a[0].into_ret());
    e.mem.set_u32(vtable + 0x9c, V_KIND + 4);
    e.mem.set_u32(vtable + 0x94, V_KIND);
    e.mem.set_u32(vtable + 0x98, V_KIND);
    let texture = e.mem.alloc(0x60);
    e.mem.set_u32(texture, vtable);
    e.mem.set_u32(texture + 0x34, name);
    e.register_double(FIRST_TEXTURE, move |_, _| texture.into_ret());
    e.register_double(PACKAGE_GET_LOCATION, |_, _| 0u32.into_ret());
    e.register_double(GET_D3D_TEXTURE, |_, _| 1u32.into_ret());
    e.register_double(NI_POINTER_ASSIGN, assign_texture_pointer);
    e.register_double(NI_POINTER_SET, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(TEXTURE_IS_SOURCE, |_, _| true.into_ret());
    e.register_double(NAME_TEXT, |e, a| e.mem.u32(a[0] + 0x34).into_ret());
    accept(e, &[TEXTURE_NODE_NAME, TEXTURE_MEMBER, D3D_FORMAT_ID]);
    e.register_double(GET_D3D_FORMAT_STRING, |_, _| 0u32.into_ret());
    e.register_double(TEXTURE_KIND, |_, _| 0u32.into_ret());
    let mut a = script(e, 0);
    a.param_info = 0;
    quest_start_log(e);
    args![a].to_vec()
}

fn prepare_texture_palette_categories_follow_the_path_variant_1(e: &mut Engine) -> Vec<u32> {
    let (path, _category) = [
        ("a\\creatures\\x", CATEGORY_ACTOR),
        ("a\\projectiles\\x", CATEGORY_ACTOR),
        ("a\\interface\\x", CATEGORY_MENUS),
        ("a\\gore\\x", CATEGORY_EFFECTS),
        ("a\\sky\\x", CATEGORY_SKY),
        ("a\\lod\\x", CATEGORY_LOD),
        ("a\\water\\x", CATEGORY_WATER),
        ("a\\other\\x", CATEGORY_MISCREF),
    ][1];

    dump_engine(e);
    for (addr, text) in [
        (PATH_ARMOR, "\\armor\\"),
        (PATH_CREATURES, "\\creatures\\"),
        (PATH_CHARACTERS, "\\characters\\"),
        (PATH_PIPBOY, "\\pipboy3000\\"),
        (PATH_WEAPONS, "\\weapons\\"),
        (PATH_DECALS, "\\decals\\"),
        (PATH_PROJECTILES, "\\projectiles\\"),
        (PATH_FONTS, "\\fonts\\"),
        (PATH_INTERFACE, "\\interface\\"),
        (PATH_EFFECTS, "\\effects\\"),
        (PATH_GORE, "\\gore\\"),
        (PATH_SKY, "\\sky\\"),
        (PATH_LOD, "\\lod\\"),
        (PATH_WATER, "\\water\\"),
    ] {
        put_str(e, addr, text);
    }
    let name = e.mem.alloc(0x40);
    put_str(e, name, path);
    let vtable = e.mem.alloc(0x100);
    let owner = e.mem.alloc(8);
    e.register_double(V_KIND + 1, move |_, _| owner.into_ret());
    e.mem.set_u32(vtable + 0x08, V_KIND + 1);
    e.register_double(V_KIND + 4, |_, a| a[0].into_ret());
    e.mem.set_u32(vtable + 0x9c, V_KIND + 4);
    e.mem.set_u32(vtable + 0x94, V_KIND);
    e.mem.set_u32(vtable + 0x98, V_KIND);
    let texture = e.mem.alloc(0x60);
    e.mem.set_u32(texture, vtable);
    e.mem.set_u32(texture + 0x34, name);
    e.register_double(FIRST_TEXTURE, move |_, _| texture.into_ret());
    e.register_double(PACKAGE_GET_LOCATION, |_, _| 0u32.into_ret());
    e.register_double(GET_D3D_TEXTURE, |_, _| 1u32.into_ret());
    e.register_double(NI_POINTER_ASSIGN, assign_texture_pointer);
    e.register_double(NI_POINTER_SET, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(TEXTURE_IS_SOURCE, |_, _| true.into_ret());
    e.register_double(NAME_TEXT, |e, a| e.mem.u32(a[0] + 0x34).into_ret());
    accept(e, &[TEXTURE_NODE_NAME, TEXTURE_MEMBER, D3D_FORMAT_ID]);
    e.register_double(GET_D3D_FORMAT_STRING, |_, _| 0u32.into_ret());
    e.register_double(TEXTURE_KIND, |_, _| 0u32.into_ret());
    let mut a = script(e, 0);
    a.param_info = 0;
    quest_start_log(e);
    args![a].to_vec()
}

fn prepare_texture_palette_categories_follow_the_path_variant_2(e: &mut Engine) -> Vec<u32> {
    let (path, _category) = [
        ("a\\creatures\\x", CATEGORY_ACTOR),
        ("a\\projectiles\\x", CATEGORY_ACTOR),
        ("a\\interface\\x", CATEGORY_MENUS),
        ("a\\gore\\x", CATEGORY_EFFECTS),
        ("a\\sky\\x", CATEGORY_SKY),
        ("a\\lod\\x", CATEGORY_LOD),
        ("a\\water\\x", CATEGORY_WATER),
        ("a\\other\\x", CATEGORY_MISCREF),
    ][2];

    dump_engine(e);
    for (addr, text) in [
        (PATH_ARMOR, "\\armor\\"),
        (PATH_CREATURES, "\\creatures\\"),
        (PATH_CHARACTERS, "\\characters\\"),
        (PATH_PIPBOY, "\\pipboy3000\\"),
        (PATH_WEAPONS, "\\weapons\\"),
        (PATH_DECALS, "\\decals\\"),
        (PATH_PROJECTILES, "\\projectiles\\"),
        (PATH_FONTS, "\\fonts\\"),
        (PATH_INTERFACE, "\\interface\\"),
        (PATH_EFFECTS, "\\effects\\"),
        (PATH_GORE, "\\gore\\"),
        (PATH_SKY, "\\sky\\"),
        (PATH_LOD, "\\lod\\"),
        (PATH_WATER, "\\water\\"),
    ] {
        put_str(e, addr, text);
    }
    let name = e.mem.alloc(0x40);
    put_str(e, name, path);
    let vtable = e.mem.alloc(0x100);
    let owner = e.mem.alloc(8);
    e.register_double(V_KIND + 1, move |_, _| owner.into_ret());
    e.mem.set_u32(vtable + 0x08, V_KIND + 1);
    e.register_double(V_KIND + 4, |_, a| a[0].into_ret());
    e.mem.set_u32(vtable + 0x9c, V_KIND + 4);
    e.mem.set_u32(vtable + 0x94, V_KIND);
    e.mem.set_u32(vtable + 0x98, V_KIND);
    let texture = e.mem.alloc(0x60);
    e.mem.set_u32(texture, vtable);
    e.mem.set_u32(texture + 0x34, name);
    e.register_double(FIRST_TEXTURE, move |_, _| texture.into_ret());
    e.register_double(PACKAGE_GET_LOCATION, |_, _| 0u32.into_ret());
    e.register_double(GET_D3D_TEXTURE, |_, _| 1u32.into_ret());
    e.register_double(NI_POINTER_ASSIGN, assign_texture_pointer);
    e.register_double(NI_POINTER_SET, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(TEXTURE_IS_SOURCE, |_, _| true.into_ret());
    e.register_double(NAME_TEXT, |e, a| e.mem.u32(a[0] + 0x34).into_ret());
    accept(e, &[TEXTURE_NODE_NAME, TEXTURE_MEMBER, D3D_FORMAT_ID]);
    e.register_double(GET_D3D_FORMAT_STRING, |_, _| 0u32.into_ret());
    e.register_double(TEXTURE_KIND, |_, _| 0u32.into_ret());
    let mut a = script(e, 0);
    a.param_info = 0;
    quest_start_log(e);
    args![a].to_vec()
}

fn prepare_texture_palette_categories_follow_the_path_variant_3(e: &mut Engine) -> Vec<u32> {
    let (path, _category) = [
        ("a\\creatures\\x", CATEGORY_ACTOR),
        ("a\\projectiles\\x", CATEGORY_ACTOR),
        ("a\\interface\\x", CATEGORY_MENUS),
        ("a\\gore\\x", CATEGORY_EFFECTS),
        ("a\\sky\\x", CATEGORY_SKY),
        ("a\\lod\\x", CATEGORY_LOD),
        ("a\\water\\x", CATEGORY_WATER),
        ("a\\other\\x", CATEGORY_MISCREF),
    ][3];

    dump_engine(e);
    for (addr, text) in [
        (PATH_ARMOR, "\\armor\\"),
        (PATH_CREATURES, "\\creatures\\"),
        (PATH_CHARACTERS, "\\characters\\"),
        (PATH_PIPBOY, "\\pipboy3000\\"),
        (PATH_WEAPONS, "\\weapons\\"),
        (PATH_DECALS, "\\decals\\"),
        (PATH_PROJECTILES, "\\projectiles\\"),
        (PATH_FONTS, "\\fonts\\"),
        (PATH_INTERFACE, "\\interface\\"),
        (PATH_EFFECTS, "\\effects\\"),
        (PATH_GORE, "\\gore\\"),
        (PATH_SKY, "\\sky\\"),
        (PATH_LOD, "\\lod\\"),
        (PATH_WATER, "\\water\\"),
    ] {
        put_str(e, addr, text);
    }
    let name = e.mem.alloc(0x40);
    put_str(e, name, path);
    let vtable = e.mem.alloc(0x100);
    let owner = e.mem.alloc(8);
    e.register_double(V_KIND + 1, move |_, _| owner.into_ret());
    e.mem.set_u32(vtable + 0x08, V_KIND + 1);
    e.register_double(V_KIND + 4, |_, a| a[0].into_ret());
    e.mem.set_u32(vtable + 0x9c, V_KIND + 4);
    e.mem.set_u32(vtable + 0x94, V_KIND);
    e.mem.set_u32(vtable + 0x98, V_KIND);
    let texture = e.mem.alloc(0x60);
    e.mem.set_u32(texture, vtable);
    e.mem.set_u32(texture + 0x34, name);
    e.register_double(FIRST_TEXTURE, move |_, _| texture.into_ret());
    e.register_double(PACKAGE_GET_LOCATION, |_, _| 0u32.into_ret());
    e.register_double(GET_D3D_TEXTURE, |_, _| 1u32.into_ret());
    e.register_double(NI_POINTER_ASSIGN, assign_texture_pointer);
    e.register_double(NI_POINTER_SET, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(TEXTURE_IS_SOURCE, |_, _| true.into_ret());
    e.register_double(NAME_TEXT, |e, a| e.mem.u32(a[0] + 0x34).into_ret());
    accept(e, &[TEXTURE_NODE_NAME, TEXTURE_MEMBER, D3D_FORMAT_ID]);
    e.register_double(GET_D3D_FORMAT_STRING, |_, _| 0u32.into_ret());
    e.register_double(TEXTURE_KIND, |_, _| 0u32.into_ret());
    let mut a = script(e, 0);
    a.param_info = 0;
    quest_start_log(e);
    args![a].to_vec()
}

fn prepare_texture_palette_categories_follow_the_path_variant_4(e: &mut Engine) -> Vec<u32> {
    let (path, _category) = [
        ("a\\creatures\\x", CATEGORY_ACTOR),
        ("a\\projectiles\\x", CATEGORY_ACTOR),
        ("a\\interface\\x", CATEGORY_MENUS),
        ("a\\gore\\x", CATEGORY_EFFECTS),
        ("a\\sky\\x", CATEGORY_SKY),
        ("a\\lod\\x", CATEGORY_LOD),
        ("a\\water\\x", CATEGORY_WATER),
        ("a\\other\\x", CATEGORY_MISCREF),
    ][4];

    dump_engine(e);
    for (addr, text) in [
        (PATH_ARMOR, "\\armor\\"),
        (PATH_CREATURES, "\\creatures\\"),
        (PATH_CHARACTERS, "\\characters\\"),
        (PATH_PIPBOY, "\\pipboy3000\\"),
        (PATH_WEAPONS, "\\weapons\\"),
        (PATH_DECALS, "\\decals\\"),
        (PATH_PROJECTILES, "\\projectiles\\"),
        (PATH_FONTS, "\\fonts\\"),
        (PATH_INTERFACE, "\\interface\\"),
        (PATH_EFFECTS, "\\effects\\"),
        (PATH_GORE, "\\gore\\"),
        (PATH_SKY, "\\sky\\"),
        (PATH_LOD, "\\lod\\"),
        (PATH_WATER, "\\water\\"),
    ] {
        put_str(e, addr, text);
    }
    let name = e.mem.alloc(0x40);
    put_str(e, name, path);
    let vtable = e.mem.alloc(0x100);
    let owner = e.mem.alloc(8);
    e.register_double(V_KIND + 1, move |_, _| owner.into_ret());
    e.mem.set_u32(vtable + 0x08, V_KIND + 1);
    e.register_double(V_KIND + 4, |_, a| a[0].into_ret());
    e.mem.set_u32(vtable + 0x9c, V_KIND + 4);
    e.mem.set_u32(vtable + 0x94, V_KIND);
    e.mem.set_u32(vtable + 0x98, V_KIND);
    let texture = e.mem.alloc(0x60);
    e.mem.set_u32(texture, vtable);
    e.mem.set_u32(texture + 0x34, name);
    e.register_double(FIRST_TEXTURE, move |_, _| texture.into_ret());
    e.register_double(PACKAGE_GET_LOCATION, |_, _| 0u32.into_ret());
    e.register_double(GET_D3D_TEXTURE, |_, _| 1u32.into_ret());
    e.register_double(NI_POINTER_ASSIGN, assign_texture_pointer);
    e.register_double(NI_POINTER_SET, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(TEXTURE_IS_SOURCE, |_, _| true.into_ret());
    e.register_double(NAME_TEXT, |e, a| e.mem.u32(a[0] + 0x34).into_ret());
    accept(e, &[TEXTURE_NODE_NAME, TEXTURE_MEMBER, D3D_FORMAT_ID]);
    e.register_double(GET_D3D_FORMAT_STRING, |_, _| 0u32.into_ret());
    e.register_double(TEXTURE_KIND, |_, _| 0u32.into_ret());
    let mut a = script(e, 0);
    a.param_info = 0;
    quest_start_log(e);
    args![a].to_vec()
}

fn prepare_texture_palette_categories_follow_the_path_variant_5(e: &mut Engine) -> Vec<u32> {
    let (path, _category) = [
        ("a\\creatures\\x", CATEGORY_ACTOR),
        ("a\\projectiles\\x", CATEGORY_ACTOR),
        ("a\\interface\\x", CATEGORY_MENUS),
        ("a\\gore\\x", CATEGORY_EFFECTS),
        ("a\\sky\\x", CATEGORY_SKY),
        ("a\\lod\\x", CATEGORY_LOD),
        ("a\\water\\x", CATEGORY_WATER),
        ("a\\other\\x", CATEGORY_MISCREF),
    ][5];

    dump_engine(e);
    for (addr, text) in [
        (PATH_ARMOR, "\\armor\\"),
        (PATH_CREATURES, "\\creatures\\"),
        (PATH_CHARACTERS, "\\characters\\"),
        (PATH_PIPBOY, "\\pipboy3000\\"),
        (PATH_WEAPONS, "\\weapons\\"),
        (PATH_DECALS, "\\decals\\"),
        (PATH_PROJECTILES, "\\projectiles\\"),
        (PATH_FONTS, "\\fonts\\"),
        (PATH_INTERFACE, "\\interface\\"),
        (PATH_EFFECTS, "\\effects\\"),
        (PATH_GORE, "\\gore\\"),
        (PATH_SKY, "\\sky\\"),
        (PATH_LOD, "\\lod\\"),
        (PATH_WATER, "\\water\\"),
    ] {
        put_str(e, addr, text);
    }
    let name = e.mem.alloc(0x40);
    put_str(e, name, path);
    let vtable = e.mem.alloc(0x100);
    let owner = e.mem.alloc(8);
    e.register_double(V_KIND + 1, move |_, _| owner.into_ret());
    e.mem.set_u32(vtable + 0x08, V_KIND + 1);
    e.register_double(V_KIND + 4, |_, a| a[0].into_ret());
    e.mem.set_u32(vtable + 0x9c, V_KIND + 4);
    e.mem.set_u32(vtable + 0x94, V_KIND);
    e.mem.set_u32(vtable + 0x98, V_KIND);
    let texture = e.mem.alloc(0x60);
    e.mem.set_u32(texture, vtable);
    e.mem.set_u32(texture + 0x34, name);
    e.register_double(FIRST_TEXTURE, move |_, _| texture.into_ret());
    e.register_double(PACKAGE_GET_LOCATION, |_, _| 0u32.into_ret());
    e.register_double(GET_D3D_TEXTURE, |_, _| 1u32.into_ret());
    e.register_double(NI_POINTER_ASSIGN, assign_texture_pointer);
    e.register_double(NI_POINTER_SET, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(TEXTURE_IS_SOURCE, |_, _| true.into_ret());
    e.register_double(NAME_TEXT, |e, a| e.mem.u32(a[0] + 0x34).into_ret());
    accept(e, &[TEXTURE_NODE_NAME, TEXTURE_MEMBER, D3D_FORMAT_ID]);
    e.register_double(GET_D3D_FORMAT_STRING, |_, _| 0u32.into_ret());
    e.register_double(TEXTURE_KIND, |_, _| 0u32.into_ret());
    let mut a = script(e, 0);
    a.param_info = 0;
    quest_start_log(e);
    args![a].to_vec()
}

fn prepare_texture_palette_categories_follow_the_path_variant_6(e: &mut Engine) -> Vec<u32> {
    let (path, _category) = [
        ("a\\creatures\\x", CATEGORY_ACTOR),
        ("a\\projectiles\\x", CATEGORY_ACTOR),
        ("a\\interface\\x", CATEGORY_MENUS),
        ("a\\gore\\x", CATEGORY_EFFECTS),
        ("a\\sky\\x", CATEGORY_SKY),
        ("a\\lod\\x", CATEGORY_LOD),
        ("a\\water\\x", CATEGORY_WATER),
        ("a\\other\\x", CATEGORY_MISCREF),
    ][6];

    dump_engine(e);
    for (addr, text) in [
        (PATH_ARMOR, "\\armor\\"),
        (PATH_CREATURES, "\\creatures\\"),
        (PATH_CHARACTERS, "\\characters\\"),
        (PATH_PIPBOY, "\\pipboy3000\\"),
        (PATH_WEAPONS, "\\weapons\\"),
        (PATH_DECALS, "\\decals\\"),
        (PATH_PROJECTILES, "\\projectiles\\"),
        (PATH_FONTS, "\\fonts\\"),
        (PATH_INTERFACE, "\\interface\\"),
        (PATH_EFFECTS, "\\effects\\"),
        (PATH_GORE, "\\gore\\"),
        (PATH_SKY, "\\sky\\"),
        (PATH_LOD, "\\lod\\"),
        (PATH_WATER, "\\water\\"),
    ] {
        put_str(e, addr, text);
    }
    let name = e.mem.alloc(0x40);
    put_str(e, name, path);
    let vtable = e.mem.alloc(0x100);
    let owner = e.mem.alloc(8);
    e.register_double(V_KIND + 1, move |_, _| owner.into_ret());
    e.mem.set_u32(vtable + 0x08, V_KIND + 1);
    e.register_double(V_KIND + 4, |_, a| a[0].into_ret());
    e.mem.set_u32(vtable + 0x9c, V_KIND + 4);
    e.mem.set_u32(vtable + 0x94, V_KIND);
    e.mem.set_u32(vtable + 0x98, V_KIND);
    let texture = e.mem.alloc(0x60);
    e.mem.set_u32(texture, vtable);
    e.mem.set_u32(texture + 0x34, name);
    e.register_double(FIRST_TEXTURE, move |_, _| texture.into_ret());
    e.register_double(PACKAGE_GET_LOCATION, |_, _| 0u32.into_ret());
    e.register_double(GET_D3D_TEXTURE, |_, _| 1u32.into_ret());
    e.register_double(NI_POINTER_ASSIGN, assign_texture_pointer);
    e.register_double(NI_POINTER_SET, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(TEXTURE_IS_SOURCE, |_, _| true.into_ret());
    e.register_double(NAME_TEXT, |e, a| e.mem.u32(a[0] + 0x34).into_ret());
    accept(e, &[TEXTURE_NODE_NAME, TEXTURE_MEMBER, D3D_FORMAT_ID]);
    e.register_double(GET_D3D_FORMAT_STRING, |_, _| 0u32.into_ret());
    e.register_double(TEXTURE_KIND, |_, _| 0u32.into_ret());
    let mut a = script(e, 0);
    a.param_info = 0;
    quest_start_log(e);
    args![a].to_vec()
}

fn prepare_texture_palette_categories_follow_the_path_variant_7(e: &mut Engine) -> Vec<u32> {
    let (path, _category) = [
        ("a\\creatures\\x", CATEGORY_ACTOR),
        ("a\\projectiles\\x", CATEGORY_ACTOR),
        ("a\\interface\\x", CATEGORY_MENUS),
        ("a\\gore\\x", CATEGORY_EFFECTS),
        ("a\\sky\\x", CATEGORY_SKY),
        ("a\\lod\\x", CATEGORY_LOD),
        ("a\\water\\x", CATEGORY_WATER),
        ("a\\other\\x", CATEGORY_MISCREF),
    ][7];

    dump_engine(e);
    for (addr, text) in [
        (PATH_ARMOR, "\\armor\\"),
        (PATH_CREATURES, "\\creatures\\"),
        (PATH_CHARACTERS, "\\characters\\"),
        (PATH_PIPBOY, "\\pipboy3000\\"),
        (PATH_WEAPONS, "\\weapons\\"),
        (PATH_DECALS, "\\decals\\"),
        (PATH_PROJECTILES, "\\projectiles\\"),
        (PATH_FONTS, "\\fonts\\"),
        (PATH_INTERFACE, "\\interface\\"),
        (PATH_EFFECTS, "\\effects\\"),
        (PATH_GORE, "\\gore\\"),
        (PATH_SKY, "\\sky\\"),
        (PATH_LOD, "\\lod\\"),
        (PATH_WATER, "\\water\\"),
    ] {
        put_str(e, addr, text);
    }
    let name = e.mem.alloc(0x40);
    put_str(e, name, path);
    let vtable = e.mem.alloc(0x100);
    let owner = e.mem.alloc(8);
    e.register_double(V_KIND + 1, move |_, _| owner.into_ret());
    e.mem.set_u32(vtable + 0x08, V_KIND + 1);
    e.register_double(V_KIND + 4, |_, a| a[0].into_ret());
    e.mem.set_u32(vtable + 0x9c, V_KIND + 4);
    e.mem.set_u32(vtable + 0x94, V_KIND);
    e.mem.set_u32(vtable + 0x98, V_KIND);
    let texture = e.mem.alloc(0x60);
    e.mem.set_u32(texture, vtable);
    e.mem.set_u32(texture + 0x34, name);
    e.register_double(FIRST_TEXTURE, move |_, _| texture.into_ret());
    e.register_double(PACKAGE_GET_LOCATION, |_, _| 0u32.into_ret());
    e.register_double(GET_D3D_TEXTURE, |_, _| 1u32.into_ret());
    e.register_double(NI_POINTER_ASSIGN, assign_texture_pointer);
    e.register_double(NI_POINTER_SET, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(TEXTURE_IS_SOURCE, |_, _| true.into_ret());
    e.register_double(NAME_TEXT, |e, a| e.mem.u32(a[0] + 0x34).into_ret());
    accept(e, &[TEXTURE_NODE_NAME, TEXTURE_MEMBER, D3D_FORMAT_ID]);
    e.register_double(GET_D3D_FORMAT_STRING, |_, _| 0u32.into_ret());
    e.register_double(TEXTURE_KIND, |_, _| 0u32.into_ret());
    let mut a = script(e, 0);
    a.param_info = 0;
    quest_start_log(e);
    args![a].to_vec()
}

fn prepare_place_at_me_puts_the_first_at_the_reference_and_the_rest_on_the_ring(
    e: &mut Engine,
) -> Vec<u32> {
    let _ = place_engine(e);
    let reference = placing_reference(e, [10.0, 20.0, 30.0], 0);
    let form = placed_form(e, 0x28);
    args![ptr(reference), ptr(form), 3i32, 0i32, 0i32, 1.0f32].to_vec()
}

fn prepare_place_at_me_wraps_around_the_ring_after_nine_positions(e: &mut Engine) -> Vec<u32> {
    let _ = place_engine(e);
    let reference = placing_reference(e, [0.0, 0.0, 0.0], 0);
    let form = placed_form(e, 0x28);
    args![ptr(reference), ptr(form), 11i32, 0i32, 0i32, 1.0f32].to_vec()
}

fn prepare_place_at_me_without_a_loaded_ring_position_uses_the_reference_position(
    e: &mut Engine,
) -> Vec<u32> {
    let _ = place_engine(e);
    e.register_double(IS_POSITION_LOADED, |_, _| false.into_ret());
    let reference = placing_reference(e, [1.0, 2.0, 3.0], 0);
    let form = placed_form(e, 0x28);
    args![ptr(reference), ptr(form), 2i32, 0i32, 0i32, 1.0f32].to_vec()
}

fn prepare_place_at_me_casts_a_ray_and_backs_off_when_it_hits(e: &mut Engine) -> Vec<u32> {
    let _ = place_engine(e);

    e.register_double(N045_TES_PICK, |e, a| {
        e.mem.set_u32(a[1] + 0x30 + 0x50, 1);
        Ret::default()
    });

    let points: std::rc::Rc<std::cell::RefCell<Vec<[f32; 3]>>> = Default::default();
    for addr in [N045_PICK_SET_START, N045_PICK_SET_END] {
        let log = points.clone();
        e.register_double(addr, move |e, a| {
            log.borrow_mut().push(point3(e, a[1]));
            Ret::default()
        });
    }
    let reference = placing_reference(e, [10.0, 20.0, 30.0], 0);
    let form = placed_form(e, 0x28);
    quest_start_log(e);
    args![ptr(reference), ptr(form), 2i32, 0i32, 0i32, 1.0f32].to_vec()
}

fn prepare_place_at_me_gives_the_health_form_a_scaled_health(e: &mut Engine) -> Vec<u32> {
    let _ = place_engine(e);
    let reference = placing_reference(e, [0.0; 3], 0);
    let form = placed_form(e, 0x28);
    let health_form = quest_object_with(e, &[(0x10, V_KIND + 10)]);
    e.register_double(GET_FORM_AS_HEALTH_FORM, move |_, _a| health_form.into_ret());
    quest_start_log(e);
    args![ptr(reference), ptr(form), 1i32, 0i32, 0i32, 0.5f32].to_vec()
}

fn prepare_place_at_me_stops_when_a_reference_cannot_be_created(e: &mut Engine) -> Vec<u32> {
    let created = place_engine(e);
    let log = created.clone();
    e.register_double(N045_PLACE_REFERENCE, move |e, a| {
        log.borrow_mut().push((a[1], [0.0; 3], [0.0; 3]));
        if log.borrow().len() == 2 {
            0u32.into_ret()
        } else {
            quest_object_with(e, &[(0x100, QUEST_V_FALSE)]).into_ret()
        }
    });
    let reference = placing_reference(e, [0.0; 3], 0);
    let form = placed_form(e, 0x28);
    args![ptr(reference), ptr(form), 3i32, 0i32, 0i32, 1.0f32].to_vec()
}

fn prepare_place_at_me_ignores_forms_that_fail_virtual_slot_0xe4(e: &mut Engine) -> Vec<u32> {
    let _ = place_engine(e);
    let reference = placing_reference(e, [0.0; 3], 0);
    let form = quest_object_with(e, &[(0xe4, QUEST_V_FALSE)]);
    e.mem.set_u8(form + 4, 0x28);
    args![ptr(reference), ptr(form), 2i32, 0i32, 0i32, 1.0f32].to_vec()
}

fn prepare_place_at_me_rolls_a_leveled_list_and_creates_each_item_at_the_centre_variant_0(
    e: &mut Engine,
) -> Vec<u32> {
    let kind = [0x2c, 0x2d][0];

    let _ = place_engine(e);
    install_leveled_roll(e, &[(2, 0xf1), (1, 0xf2)]);
    let reference = placing_reference(e, [10.0, 20.0, 30.0], 0);
    let list = placed_form(e, kind);
    quest_start_log(e);
    args![
        ptr(reference),
        ptr(list),
        0x0002_0004i32,
        0i32,
        0i32,
        1.0f32
    ]
    .to_vec()
}

fn prepare_place_at_me_rolls_a_leveled_list_and_creates_each_item_at_the_centre_variant_1(
    e: &mut Engine,
) -> Vec<u32> {
    let kind = [0x2c, 0x2d][1];

    let _ = place_engine(e);
    install_leveled_roll(e, &[(2, 0xf1), (1, 0xf2)]);
    let reference = placing_reference(e, [10.0, 20.0, 30.0], 0);
    let list = placed_form(e, kind);
    quest_start_log(e);
    args![
        ptr(reference),
        ptr(list),
        0x0002_0004i32,
        0i32,
        0i32,
        1.0f32
    ]
    .to_vec()
}

fn prepare_place_at_me_offsets_the_centre_along_the_nodes_rotation_variant_0(
    e: &mut Engine,
) -> Vec<u32> {
    let (direction, _expected) = [
        (0, [1.0, 12.0, 3.0]),
        (1, [1.0, -8.0, 3.0]),
        (2, [-9.0, 2.0, 3.0]),
        (3, [11.0, 2.0, 3.0]),
        (7, [1.0, 12.0, 3.0]),
    ][0];

    let _ = place_engine(e);
    install_leveled_roll(e, &[(1, 0xf1)]);
    let node = e.mem.alloc(0x100);

    for (row, column, value) in [(0, 0, 1.0f32), (1, 1, 1.0)] {
        e.mem.set_f32(node + 0x34 + 12 * row + 4 * column, value);
    }
    put_point3(e, node + 0x58, [1.0, 2.0, 3.0]);
    let reference = placing_reference(e, [100.0, 100.0, 100.0], node);
    let list = placed_form(e, 0x2c);
    args![ptr(reference), ptr(list), 1i32, 10i32, direction, 1.0f32].to_vec()
}

fn prepare_place_at_me_offsets_the_centre_along_the_nodes_rotation_variant_1(
    e: &mut Engine,
) -> Vec<u32> {
    let (direction, _expected) = [
        (0, [1.0, 12.0, 3.0]),
        (1, [1.0, -8.0, 3.0]),
        (2, [-9.0, 2.0, 3.0]),
        (3, [11.0, 2.0, 3.0]),
        (7, [1.0, 12.0, 3.0]),
    ][1];

    let _ = place_engine(e);
    install_leveled_roll(e, &[(1, 0xf1)]);
    let node = e.mem.alloc(0x100);

    for (row, column, value) in [(0, 0, 1.0f32), (1, 1, 1.0)] {
        e.mem.set_f32(node + 0x34 + 12 * row + 4 * column, value);
    }
    put_point3(e, node + 0x58, [1.0, 2.0, 3.0]);
    let reference = placing_reference(e, [100.0, 100.0, 100.0], node);
    let list = placed_form(e, 0x2c);
    args![ptr(reference), ptr(list), 1i32, 10i32, direction, 1.0f32].to_vec()
}

fn prepare_place_at_me_offsets_the_centre_along_the_nodes_rotation_variant_2(
    e: &mut Engine,
) -> Vec<u32> {
    let (direction, _expected) = [
        (0, [1.0, 12.0, 3.0]),
        (1, [1.0, -8.0, 3.0]),
        (2, [-9.0, 2.0, 3.0]),
        (3, [11.0, 2.0, 3.0]),
        (7, [1.0, 12.0, 3.0]),
    ][2];

    let _ = place_engine(e);
    install_leveled_roll(e, &[(1, 0xf1)]);
    let node = e.mem.alloc(0x100);

    for (row, column, value) in [(0, 0, 1.0f32), (1, 1, 1.0)] {
        e.mem.set_f32(node + 0x34 + 12 * row + 4 * column, value);
    }
    put_point3(e, node + 0x58, [1.0, 2.0, 3.0]);
    let reference = placing_reference(e, [100.0, 100.0, 100.0], node);
    let list = placed_form(e, 0x2c);
    args![ptr(reference), ptr(list), 1i32, 10i32, direction, 1.0f32].to_vec()
}

fn prepare_place_at_me_offsets_the_centre_along_the_nodes_rotation_variant_3(
    e: &mut Engine,
) -> Vec<u32> {
    let (direction, _expected) = [
        (0, [1.0, 12.0, 3.0]),
        (1, [1.0, -8.0, 3.0]),
        (2, [-9.0, 2.0, 3.0]),
        (3, [11.0, 2.0, 3.0]),
        (7, [1.0, 12.0, 3.0]),
    ][3];

    let _ = place_engine(e);
    install_leveled_roll(e, &[(1, 0xf1)]);
    let node = e.mem.alloc(0x100);

    for (row, column, value) in [(0, 0, 1.0f32), (1, 1, 1.0)] {
        e.mem.set_f32(node + 0x34 + 12 * row + 4 * column, value);
    }
    put_point3(e, node + 0x58, [1.0, 2.0, 3.0]);
    let reference = placing_reference(e, [100.0, 100.0, 100.0], node);
    let list = placed_form(e, 0x2c);
    args![ptr(reference), ptr(list), 1i32, 10i32, direction, 1.0f32].to_vec()
}

fn prepare_place_at_me_offsets_the_centre_along_the_nodes_rotation_variant_4(
    e: &mut Engine,
) -> Vec<u32> {
    let (direction, _expected) = [
        (0, [1.0, 12.0, 3.0]),
        (1, [1.0, -8.0, 3.0]),
        (2, [-9.0, 2.0, 3.0]),
        (3, [11.0, 2.0, 3.0]),
        (7, [1.0, 12.0, 3.0]),
    ][4];

    let _ = place_engine(e);
    install_leveled_roll(e, &[(1, 0xf1)]);
    let node = e.mem.alloc(0x100);

    for (row, column, value) in [(0, 0, 1.0f32), (1, 1, 1.0)] {
        e.mem.set_f32(node + 0x34 + 12 * row + 4 * column, value);
    }
    put_point3(e, node + 0x58, [1.0, 2.0, 3.0]);
    let reference = placing_reference(e, [100.0, 100.0, 100.0], node);
    let list = placed_form(e, 0x2c);
    args![ptr(reference), ptr(list), 1i32, 10i32, direction, 1.0f32].to_vec()
}

#[test]
fn execute_change_attribute() {
    Diff::new(entry!(0x005d_1260, quest_commands::change_attribute(i32) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_change_attribute_accepts_attributes_5_to_11(e, 0),
            1 => prepare_change_attribute_accepts_attributes_5_to_11(e, 1),
            2 => prepare_change_attribute_accepts_attributes_5_to_11(e, 2),
            3 => prepare_change_attribute_accepts_attributes_5_to_11(e, 3),
            4 => prepare_change_attribute_accepts_attributes_5_to_11(e, 4),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn execute_show_character_creation() {
    Diff::new(entry!(0x005d_7150, quest_commands::show_character_creation(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_show_character_creation_opens_the_menu_for_the_first_or_the_third_value(
                e, 0,
            ),
            1 => prepare_show_character_creation_opens_the_menu_for_the_first_or_the_third_value(
                e, 1,
            ),
            2 => prepare_show_character_creation_opens_the_menu_for_the_first_or_the_third_value(
                e, 2,
            ),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn execute_show_character_creation_alternate() {
    Diff::new(
        entry!(0x005d_71f0, quest_commands::show_character_creation_alternate(ScriptArgs) -> bool),
    )
    .goes_by_address(EXECUTE_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_show_character_creation_alternate_opens_the_menu_with_the_second_flag(e, 0),
        1 => prepare_show_character_creation_alternate_opens_the_menu_with_the_second_flag(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn execute_rotating_entry() {
    Diff::new(entry!(0x005d_8550, quest_commands::rotating_entry(u32) -> u32))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_rotating_entry_indexes_the_table_modulo_ten(e, 0),
            1 => prepare_rotating_entry_indexes_the_table_modulo_ten(e, 1),
            2 => prepare_rotating_entry_indexes_the_table_modulo_ten(e, 2),
            3 => prepare_rotating_entry_indexes_the_table_modulo_ten(e, 3),
            4 => prepare_rotating_entry_indexes_the_table_modulo_ten(e, 4),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn execute_report_argument_error() {
    Diff::new(entry!(0x005d_74d0, quest_commands::report_argument_error(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_report_argument_error_calls_error_without_arguments(e))
        .run()
        .assert_same();
}

#[test]
fn execute_copy_position_words() {
    Diff::new(entry!(0x005c_3420, quest_commands::copy_position_words(Ptr, Ptr) -> Ptr))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_position_copy(e))
        .run()
        .assert_same();
}

#[test]
fn execute_script_swap_texture_on_ref() {
    Diff::new(entry!(0x005c_f860, quest_commands::script_swap_texture_on_ref(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_swap_texture_on_ref_loads_the_texture_into_the_properties(e, 0),
            1 => prepare_swap_texture_on_ref_loads_the_texture_into_the_properties(e, 1),
            2 => prepare_swap_texture_on_ref_loads_the_texture_into_the_properties(e, 2),
            3 => prepare_swap_texture_on_ref_loads_the_texture_into_the_properties(e, 3),
            4 => prepare_swap_texture_on_ref_loads_the_texture_into_the_properties(e, 4),
            5 => prepare_swap_texture_on_ref_loads_the_texture_into_the_properties(e, 5),
            6 => prepare_swap_texture_on_ref_loads_the_texture_into_the_properties(e, 6),
            7 => prepare_swap_texture_on_ref_needs_both_texts_and_a_node(e, 0),
            8 => prepare_swap_texture_on_ref_needs_both_texts_and_a_node(e, 1),
            9 => prepare_swap_texture_on_ref_needs_both_texts_and_a_node(e, 2),
            10 => prepare_swap_texture_on_ref_needs_both_texts_and_a_node(e, 3),
            11 => prepare_swap_texture_on_ref_needs_both_texts_and_a_node(e, 4),
            12 => prepare_swap_texture_on_ref_needs_both_texts_and_a_node(e, 5),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x004b_7240])
        .run()
        .assert_same();
}

#[test]
fn execute_script_get_default_open_function() {
    Diff::new(
        entry!(0x005c_eb90, quest_commands::script_get_default_open_function(ScriptArgs) -> bool),
    )
    .goes_by_address(EXECUTE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_get_default_open_echoes_the_result_when_the_condition_function_succeeds(e, 0),
        1 => prepare_get_default_open_echoes_the_result_when_the_condition_function_succeeds(e, 1),
        2 => prepare_get_default_open_echoes_the_result_when_the_condition_function_succeeds(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn execute_get_event_float() {
    Diff::new(entry!(0x005c_43a0, quest_commands::get_event_float(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_float_command_returns_the_float_in_the_block(e, 0),
            1 => prepare_float_command_returns_the_float_in_the_block(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn execute_script_show_love_tester_menu() {
    Diff::new(
        entry!(0x005c_f5e0, quest_commands::script_show_love_tester_menu(ScriptArgs) -> bool),
    )
    .goes_by_address(EXECUTE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_show_love_tester_menu_picks_the_variant_by_the_parse(e, 0),
        1 => prepare_show_love_tester_menu_picks_the_variant_by_the_parse(e, 1),
        2 => prepare_show_love_tester_menu_picks_the_variant_by_the_parse(e, 2),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0079_15f0])
    .run()
    .assert_same();
}

#[test]
fn execute_script_show_special_book_menu() {
    Diff::new(
        entry!(0x005c_efe0, quest_commands::script_show_special_book_menu(ScriptArgs) -> bool),
    )
    .goes_by_address(EXECUTE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_show_special_book_menu_picks_the_variant_by_the_parse(e, 0),
        1 => prepare_show_special_book_menu_picks_the_variant_by_the_parse(e, 1),
        2 => prepare_show_special_book_menu_picks_the_variant_by_the_parse(e, 2),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
}

#[test]
fn execute_set_player_option() {
    Diff::new(entry!(0x005c_6ad0, quest_commands::set_player_option(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_player_byte_command_stores_whether_the_number_is_positive(e, 0),
            1 => prepare_player_byte_command_stores_whether_the_number_is_positive(e, 1),
            2 => prepare_player_byte_command_stores_whether_the_number_is_positive(e, 2),
            3 => prepare_player_byte_command_stores_whether_the_number_is_positive(e, 3),
            4 => prepare_player_byte_command_stores_whether_the_number_is_positive(e, 4),
            5 => prepare_player_byte_command_stores_whether_the_number_is_positive(e, 5),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn execute_script_add_note_function() {
    Diff::new(entry!(0x005d_5230, quest_commands::script_add_note_function(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_add_note_passes_the_echo_byte(e, 0),
            1 => prepare_add_note_passes_the_echo_byte(e, 1),
            2 => prepare_add_note_passes_the_echo_byte(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn execute_script_add_achievement() {
    Diff::new(entry!(0x005d_3b20, quest_commands::script_add_achievement(ScriptArgs) -> bool))
        .goes_by_address(&[AWARDS_QUERY_INSTANCE, AWARDS_UNLOCK])
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_add_achievement_unlocks_unless_disabled(e, 0),
            1 => prepare_add_achievement_unlocks_unless_disabled(e, 1),
            2 => prepare_unlock_with_active_patch(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn execute_check_cell_argument() {
    Diff::new(entry!(0x005d_17f0, quest_commands::check_cell_argument(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_check_cell_argument_calls_the_cell_with_the_second_word(e, 0),
            1 => prepare_check_cell_argument_calls_the_cell_with_the_second_word(e, 1),
            2 => prepare_check_cell_argument_calls_the_cell_with_the_second_word(e, 2),
            3 => prepare_check_cell_argument_calls_the_cell_with_the_second_word(e, 3),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn execute_script_save_game() {
    Diff::new(entry!(0x005c_5440, quest_commands::script_save_game(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_save_game_saves_under_the_given_name(e, 0),
            1 => prepare_save_game_saves_under_the_given_name(e, 1),
            2 => prepare_save_game_saves_under_the_given_name(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn execute_save_game_extra() {
    Diff::new(entry!(0x005c_54d0, quest_commands::save_game_extra(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_save_game_variant_passes_an_extra_one(e, 0),
            1 => prepare_save_game_variant_passes_an_extra_one(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn execute_open_barter_menu() {
    Diff::new(entry!(0x005c_eeb0, quest_commands::open_barter_menu(ScriptArgs) -> bool))
        .family_with_doubles(&engine_typed::forms::FORMS)
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_open_barter_menu_opens_the_barter_menu_on_the_menu_target(e, 0),
            1 => prepare_open_barter_menu_opens_the_barter_menu_on_the_menu_target(e, 1),
            2 => prepare_open_barter_menu_opens_the_barter_menu_on_the_menu_target(e, 2),
            3 => prepare_open_barter_menu_opens_the_barter_menu_on_the_menu_target(e, 3),
            4 => prepare_open_barter_menu_opens_the_barter_menu_on_the_menu_target(e, 4),
            5 => prepare_open_barter_menu_opens_the_barter_menu_on_the_menu_target(e, 5),
            6 => prepare_open_barter_menu_opens_the_barter_menu_on_the_menu_target(e, 6),
            7 => prepare_open_barter_menu_opens_the_barter_menu_on_the_menu_target(e, 7),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn execute_check_cell_ownership() {
    Diff::new(entry!(0x005d_1760, quest_commands::check_cell_ownership(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_check_cell_ownership_asks_the_cell_ownership_condition(e, 0),
            1 => prepare_check_cell_ownership_asks_the_cell_ownership_condition(e, 1),
            2 => prepare_check_cell_ownership_asks_the_cell_ownership_condition(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn execute_script_copy_save_games() {
    Diff::new(entry!(0x005c_55d0, quest_commands::script_copy_save_games(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_copy_save_games_compares_the_argument_with_ms(e, 0),
            1 => prepare_copy_save_games_compares_the_argument_with_ms(e, 1),
            2 => prepare_copy_save_games_compares_the_argument_with_ms(e, 2),
            3 => prepare_copy_save_games_compares_the_argument_with_ms(e, 3),
            4 => prepare_copy_save_games_compares_the_argument_with_ms(e, 4),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn execute_script_mod_pc_attribute_function() {
    Diff::new(
        entry!(0x005d_11b0, quest_commands::script_mod_pc_attribute_function(ScriptArgs) -> bool),
    )
    .goes_by_address(EXECUTE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_mod_pc_attribute_adds_to_the_players_attributes_5_to_11(e, 0),
        1 => prepare_mod_pc_attribute_adds_to_the_players_attributes_5_to_11(e, 1),
        2 => prepare_mod_pc_attribute_adds_to_the_players_attributes_5_to_11(e, 2),
        3 => prepare_mod_pc_attribute_adds_to_the_players_attributes_5_to_11(e, 3),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0093_a7c0])
    .run()
    .assert_same();
}

#[test]
fn execute_script_show_caravan_menu() {
    Diff::new(entry!(0x005c_f250, quest_commands::script_show_caravan_menu(ScriptArgs) -> bool))
        .family_with_doubles(&engine_typed::forms::FORMS)
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_show_caravan_menu_opens_on_the_menu_target(e, 0),
            1 => prepare_show_caravan_menu_opens_on_the_menu_target(e, 1),
            2 => prepare_show_caravan_menu_opens_on_the_menu_target(e, 2),
            3 => prepare_show_caravan_menu_opens_on_the_menu_target(e, 3),
            4 => prepare_show_caravan_menu_opens_on_the_menu_target(e, 4),
            5 => prepare_show_caravan_menu_opens_on_the_menu_target(e, 5),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x00a6_d2d0])
        .run()
        .assert_same();
}

#[test]
fn execute_set_actor_options() {
    Diff::new(entry!(0x005d_7a30, quest_commands::set_actor_options(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_set_actor_options_calls_the_actor_method_with_the_nine_values(e, 0),
            1 => prepare_set_actor_options_calls_the_actor_method_with_the_nine_values(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn execute_update_base_form() {
    Diff::new(entry!(0x005d_4cc0, quest_commands::update_base_form(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .goes_by_address(&[FORM_TYPE_CHECKED_METHOD])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => {
                prepare_update_base_form_calls_the_method_for_a_base_form_of_the_checked_type(e, 0)
            }
            1 => {
                prepare_update_base_form_calls_the_method_for_a_base_form_of_the_checked_type(e, 1)
            }
            2 => {
                prepare_update_base_form_calls_the_method_for_a_base_form_of_the_checked_type(e, 2)
            }
            3 => {
                prepare_update_base_form_calls_the_method_for_a_base_form_of_the_checked_type(e, 3)
            }
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn execute_script_set_combat_action_cost_function() {
    Diff::new(entry!(0x005d_5780, quest_commands::script_set_combat_action_cost_function(ScriptArgs) -> bool))
       .goes_by_address(&[0x0097_abd0])
       .goes_by_address(EXECUTE_CALLS)

       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_set_combat_action_cost_reports_the_action(e, 0),
1=>prepare_set_combat_action_cost_reports_the_action(e, 1),
2=>prepare_set_combat_action_cost_reports_the_action(e, 2),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn execute_script_toggle_decal_rendering() {
    Diff::new(
        entry!(0x005d_7850, quest_commands::script_toggle_decal_rendering(ScriptArgs) -> bool),
    )
    .goes_by_address(EXECUTE_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_toggle_decal_rendering_flips_the_flag(e, 0),
        1 => prepare_toggle_decal_rendering_flips_the_flag(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn execute_place_at_player() {
    Diff::new(entry!(0x005c_4a70, quest_commands::place_at_player(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_place_at_me_command_stores_the_id_of_the_placed_reference(e, 0),
            1 => prepare_place_at_me_command_stores_the_id_of_the_placed_reference(e, 1),
            2 => prepare_place_at_me_command_stores_the_id_of_the_placed_reference(e, 2),
            3 => prepare_place_at_me_command_defaults_to_one_reference(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn execute_set_processing_flag() {
    Diff::new(entry!(0x005d_6a60, quest_commands::set_processing_flag(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_set_processing_flag_sets_the_processing_byte_of_an_actor(e, 0),
            1 => prepare_set_processing_flag_sets_the_processing_byte_of_an_actor(e, 1),
            2 => prepare_set_processing_flag_sets_the_processing_byte_of_an_actor(e, 2),
            3 => prepare_set_processing_flag_sets_the_processing_byte_of_an_actor(e, 3),
            4 => prepare_set_processing_flag_sets_the_processing_byte_of_an_actor(e, 4),
            5 => prepare_set_processing_flag_sets_the_processing_byte_of_an_actor(e, 5),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x0055_d520])
        .run()
        .assert_same();
}

#[test]
fn execute_script_toggle_char_controller_shape_function() {
    Diff::new(entry!(0x005b_9260, quest_commands::script_toggle_char_controller_shape_function(ScriptArgs) -> bool))
       .goes_by_address(EXECUTE_CALLS)


       .inputs(&[Input::Of(&[0,1,2,3,4,5])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_char_controller_shape_switches_between_zero_and_one(e, 0),
1=>prepare_char_controller_shape_switches_between_zero_and_one(e, 1),
2=>prepare_char_controller_shape_switches_between_zero_and_one(e, 2),
3=>prepare_char_controller_shape_switches_between_zero_and_one(e, 3),
4=>prepare_char_controller_shape_switches_between_zero_and_one(e, 4),
5=>prepare_char_controller_shape_switches_between_zero_and_one(e, 5),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn execute_script_get_is_form_type_function() {
    Diff::new(
        entry!(0x005c_4940, quest_commands::script_get_is_form_type_function(ScriptArgs) -> bool),
    )
    .goes_by_address(EXECUTE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_form_type_command_compares_the_type_name_with_the_argument(e, 0),
        1 => prepare_form_type_command_compares_the_type_name_with_the_argument(e, 1),
        2 => prepare_form_type_command_compares_the_type_name_with_the_argument(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn execute_set_player_flags() {
    Diff::new(entry!(0x005d_13e0, quest_commands::set_player_flags(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_set_player_flags_sets_the_players_flags(e, 0),
            1 => prepare_set_player_flags_sets_the_players_flags(e, 1),
            2 => prepare_set_player_flags_sets_the_players_flags(e, 2),
            3 => prepare_set_player_flags_sets_the_players_flags(e, 3),
            4 => prepare_set_player_flags_sets_the_players_flags(e, 4),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn execute_script_stop_magic_shader() {
    Diff::new(entry!(0x005d_2130, quest_commands::script_stop_magic_shader(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => {
                prepare_stop_magic_shader_removes_the_shader_and_prints_without_the_echo_flag(e, 0)
            }
            1 => {
                prepare_stop_magic_shader_removes_the_shader_and_prints_without_the_echo_flag(e, 1)
            }
            2 => {
                prepare_stop_magic_shader_removes_the_shader_and_prints_without_the_echo_flag(e, 2)
            }
            _ => unreachable!(),
        })
        .goes_by_address(&[0x0055_d520])
        .run()
        .assert_same();
}

#[test]
fn execute_script_set_angle_base() {
    Diff::new(entry!(
        0x005c_0b10,
        quest_commands::script_set_angle_base(Ptr, u8, f32)
    ))
    .goes_by_address(EXECUTE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_script_set_angle_base_converts_degrees_and_updates_the_node(e, 0),
        1 => prepare_script_set_angle_base_converts_degrees_and_updates_the_node(e, 1),
        2 => prepare_script_set_angle_base_converts_degrees_and_updates_the_node(e, 2),
        3 => prepare_script_set_angle_base_converts_degrees_and_updates_the_node(e, 3),
        4 => prepare_script_set_angle_base_converts_degrees_and_updates_the_node(e, 4),
        5 => prepare_script_set_angle_base_converts_degrees_and_updates_the_node(e, 5),
        6 => prepare_script_set_angle_base_converts_degrees_and_updates_the_node(e, 6),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00c6_bd00])
    .run()
    .assert_same();
}

#[test]
fn execute_picked_reference() {
    Diff::new(entry!(0x005d_f5d0, quest_commands::picked_reference(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_picked_reference_answers_the_picked_reference(e, 0),
            1 => prepare_picked_reference_answers_the_picked_reference(e, 1),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x005d_f510, 0x005d_f560])
        .goes_by_address(&[0x004a_3c20, 0x004a_3da0, 0x004a_3eb0])
        .run()
        .assert_same();
}

#[test]
fn execute_script_add_card_to_player() {
    Diff::new(entry!(0x005c_f3d0, quest_commands::script_add_card_to_player(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_add_card_to_player_adds_a_caravan_card(e, 0),
            1 => prepare_add_card_to_player_adds_a_caravan_card(e, 1),
            2 => prepare_add_card_to_player_adds_a_caravan_card(e, 2),
            3 => prepare_add_card_to_player_adds_a_caravan_card(e, 3),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn execute_update_extra_data() {
    Diff::new(entry!(0x005c_8340, quest_commands::update_extra_data(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_update_extra_data_command_uses_the_existing_extra_data(e),
            1 => prepare_update_extra_data_command_adds_the_extra_data_when_missing(e),
            2 => prepare_update_extra_data_command_needs_a_reference_that_answers_true(e, 0),
            3 => prepare_update_extra_data_command_needs_a_reference_that_answers_true(e, 1),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x0043_70f0])
        .run()
        .assert_same();
}

#[test]
fn execute_transfer_actor_process_values() {
    Diff::new(
        entry!(0x005c_fdf0, quest_commands::transfer_actor_process_values(ScriptArgs) -> bool),
    )
    .goes_by_address(EXECUTE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => {
            prepare_transfer_actor_process_values_hands_the_process_values_to_the_other_actor(e, 0)
        }
        1 => {
            prepare_transfer_actor_process_values_hands_the_process_values_to_the_other_actor(e, 1)
        }
        2 => {
            prepare_transfer_actor_process_values_hands_the_process_values_to_the_other_actor(e, 2)
        }
        3 => {
            prepare_transfer_actor_process_values_hands_the_process_values_to_the_other_actor(e, 3)
        }
        4 => {
            prepare_transfer_actor_process_values_hands_the_process_values_to_the_other_actor(e, 4)
        }
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn execute_restore_actor_health() {
    Diff::new(entry!(0x005c_6b60, quest_commands::restore_actor_health(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_restore_command_restores_health_and_the_limb_values(e),
            1 => prepare_restore_command_does_nothing_for_a_non_actor_or_no_reference(e, 0),
            2 => prepare_restore_command_does_nothing_for_a_non_actor_or_no_reference(e, 1),
            3 => prepare_restore_command_no_health_reset_seam(e, 0),
            4 => prepare_restore_command_no_health_reset_seam(e, 1),
            5 => prepare_restore_command_no_health_reset_seam(e, 2),
            6 => prepare_restore_command_no_health_reset_seam(e, 3),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn execute_script_show_quests_function() {
    Diff::new(entry!(0x005c_3bf0, quest_commands::script_show_quests_function() -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_script_show_quests_function_lists_the_quests(e, 0),
            1 => prepare_script_show_quests_function_lists_the_quests(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn execute_disable_all_actors() {
    Diff::new(entry!(0x005c_47e0, quest_commands::disable_all_actors(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_disable_all_actors_skips_the_reference_flagged_ones_and_non_actors(e, 0),
            1 => prepare_disable_all_actors_skips_the_reference_flagged_ones_and_non_actors(e, 1),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x0071_7e50])
        .run()
        .assert_same();
}

#[test]
fn execute_script_toggle_decal_debug() {
    Diff::new(entry!(0x005d_7610, quest_commands::script_toggle_decal_debug(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_toggle_decal_debug_ignores_other_options(e, 0),
            1 => prepare_toggle_decal_debug_ignores_other_options(e, 1),
            2 => prepare_toggle_decal_debug_ignores_other_options(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn execute_set_package_flag() {
    Diff::new(entry!(0x005c_dad0, quest_commands::set_package_flag(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_set_package_flag_sets_the_package_flag_by_package_type(e, 0),
            1 => prepare_set_package_flag_sets_the_package_flag_by_package_type(e, 1),
            2 => prepare_set_package_flag_sets_the_package_flag_by_package_type(e, 2),
            3 => prepare_set_package_flag_sets_the_package_flag_by_package_type(e, 3),
            4 => prepare_set_package_flag_sets_the_package_flag_by_package_type(e, 4),
            5 => prepare_set_package_flag_sets_the_package_flag_by_package_type(e, 5),
            6 => prepare_set_package_flag_sets_the_package_flag_by_package_type(e, 6),
            7 => prepare_set_package_flag_sets_the_package_flag_by_package_type(e, 7),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x0055_d520])
        .run()
        .assert_same();
}

#[test]
fn execute_script_add_perk_function() {
    Diff::new(entry!(0x005d_4d90, quest_commands::script_add_perk_function(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_add_perk_raises_the_rank_below_the_maximum(e, 0),
            1 => prepare_add_perk_raises_the_rank_below_the_maximum(e, 1),
            2 => prepare_add_perk_keeps_a_rank_that_reached_the_maximum(e),
            3 => prepare_add_perk_does_nothing_without_a_perk_or_an_actor(e, 0),
            4 => prepare_add_perk_does_nothing_without_a_perk_or_an_actor(e, 1),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x0055_d520])
        .run()
        .assert_same();
}

#[test]
fn execute_script_toggle_cell_node() {
    Diff::new(entry!(0x005c_5680, quest_commands::script_toggle_cell_node(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_toggle_cell_node_prints_the_new_state_of_the_named_node(e, 0),
            1 => prepare_toggle_cell_node_prints_the_new_state_of_the_named_node(e, 1),
            2 => prepare_toggle_cell_node_prints_the_new_state_of_the_named_node(e, 2),
            3 => prepare_toggle_cell_node_prints_the_new_state_of_the_named_node(e, 3),
            4 => prepare_toggle_cell_node_prints_the_new_state_of_the_named_node(e, 4),
            5 => prepare_toggle_cell_node_prints_the_new_state_of_the_named_node(e, 5),
            6 => prepare_toggle_cell_node_prints_the_new_state_of_the_named_node(e, 6),
            7 => prepare_toggle_cell_node_refreshes_the_path_handler_for_water(e),
            8 => prepare_toggle_cell_node_rejects_other_indices_and_ignores_the_default(e, 0),
            9 => prepare_toggle_cell_node_rejects_other_indices_and_ignores_the_default(e, 1),
            10 => prepare_toggle_cell_node_rejects_other_indices_and_ignores_the_default(e, 2),
            11 => prepare_toggle_cell_node_rejects_other_indices_and_ignores_the_default(e, 3),
            12 => prepare_toggle_cell_node_rejects_other_indices_and_ignores_the_default(e, 4),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x0054_68f0])
        .goes_by_address(&[0x004e_6370])
        .run()
        .assert_same();
}

#[test]
fn execute_script_send_sherlock_debug_page() {
    Diff::new(
        entry!(0x005d_5020, quest_commands::script_send_sherlock_debug_page(ScriptArgs) -> bool),
    )
    .goes_by_address(EXECUTE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_sherlock_page_uses_the_parsed_name_as_the_page(e),
        1 => prepare_sherlock_page_asks_for_a_name_when_debug_text_is_hidden(e),
        2 => prepare_sherlock_page_uses_the_table_slot_when_visible_without_a_name(e),
        3 => prepare_sherlock_page_succeeds_even_when_the_parameters_do_not_parse(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn execute_set_quest_objective() {
    Diff::new(entry!(0x005d_7c20, quest_commands::set_quest_objective(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_set_quest_objective_sets_the_state_of_the_objective(e, 0),
            1 => prepare_set_quest_objective_sets_the_state_of_the_objective(e, 1),
            2 => prepare_set_quest_objective_sets_the_state_of_the_objective(e, 2),
            3 => prepare_set_quest_objective_sets_the_state_of_the_objective(e, 3),
            4 => prepare_set_quest_objective_sets_the_state_of_the_objective(e, 4),
            5 => prepare_set_quest_objective_logs_a_missing_objective(e),
            6 => prepare_set_quest_objective_logs_a_missing_quest(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn execute_script_disable_function() {
    Diff::new(entry!(0x005c_45e0, quest_commands::script_disable_function(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_disable_marks_the_reference_pending_disabled(e, 0),
            1 => prepare_disable_marks_the_reference_pending_disabled(e, 1),
            2 => prepare_disable_marks_the_reference_pending_disabled(e, 2),
            3 => prepare_disable_leaves_flagged_references_alone_but_still_sets_the_bit(e, 0),
            4 => prepare_disable_leaves_flagged_references_alone_but_still_sets_the_bit(e, 1),
            5 => prepare_disable_leaves_flagged_references_alone_but_still_sets_the_bit(e, 2),
            6 => prepare_disable_leaves_flagged_references_alone_but_still_sets_the_bit(e, 3),
            7 => prepare_disable_with_an_enable_state_parent_only_logs_a_warning(e, 0),
            8 => prepare_disable_with_an_enable_state_parent_only_logs_a_warning(e, 1),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x0055_d520])
        .run()
        .assert_same();
}

#[test]
fn execute_copy_npc_data() {
    Diff::new(entry!(0x005c_6c80, quest_commands::copy_npc_data(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_copy_npc_command_copies_the_field_and_the_level_then_initializes(e),
            1 => prepare_copy_npc_command_needs_both_casts_an_actor_and_an_argument(e, 0),
            2 => prepare_copy_npc_command_needs_both_casts_an_actor_and_an_argument(e, 1),
            3 => prepare_copy_npc_command_needs_both_casts_an_actor_and_an_argument(e, 2),
            4 => prepare_copy_npc_command_needs_both_casts_an_actor_and_an_argument(e, 3),
            5 => prepare_copy_npc_command_needs_both_casts_an_actor_and_an_argument(e, 4),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x0060_3be0])
        .run()
        .assert_same();
}

#[test]
fn execute_set_life_state() {
    Diff::new(entry!(0x005d_0760, quest_commands::set_life_state(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_set_life_state_sets_and_clears_life_state_3(e, 0),
            1 => prepare_set_life_state_sets_and_clears_life_state_3(e, 1),
            2 => prepare_set_life_state_sets_and_clears_life_state_3(e, 2),
            3 => prepare_set_life_state_sets_and_clears_life_state_3(e, 3),
            4 => prepare_set_life_state_sets_and_clears_life_state_3(e, 4),
            5 => prepare_set_life_state_sets_and_clears_life_state_3(e, 5),
            6 => prepare_set_life_state_sets_and_clears_life_state_3(e, 6),
            7 => prepare_set_life_state_sets_and_clears_life_state_3(e, 7),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn execute_set_base_name() {
    Diff::new(entry!(0x005d_1920, quest_commands::set_base_name(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_set_base_name_copies_the_string_into_the_base_form(e, 0),
            1 => prepare_set_base_name_copies_the_string_into_the_base_form(e, 1),
            2 => prepare_set_base_name_copies_the_string_into_the_base_form(e, 2),
            3 => prepare_set_base_name_copies_the_string_into_the_base_form(e, 3),
            4 => prepare_set_base_name_copies_the_string_into_the_base_form(e, 4),
            5 => prepare_set_base_name_copies_the_string_into_the_base_form(e, 5),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn execute_script_dump_model_map() {
    Diff::new(entry!(0x005c_6430, quest_commands::script_dump_model_map(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_model_map_dump_writes_the_loaders_and_the_face_gen_maps(e, 0),
            1 => prepare_model_map_dump_writes_the_loaders_and_the_face_gen_maps(e, 1),
            2 => prepare_model_map_dump_writes_the_loaders_and_the_face_gen_maps(e, 2),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x0044_3270])
        .run()
        .assert_same();
}

#[test]
fn execute_script_set_camera_fov() {
    Diff::new(entry!(0x005c_5840, quest_commands::script_set_camera_fov(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_set_camera_fov_limits_and_defaults_the_values(e),
            1 => prepare_set_camera_fov_inverts_negative_values(e, 0),
            2 => prepare_set_camera_fov_inverts_negative_values(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn execute_set_securitron_face() {
    Diff::new(entry!(0x005c_f680, quest_commands::set_securitron_face(ScriptArgs) -> bool))
        .goes_by_address(&[0x0043_7f90])
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_set_securitron_face_applies_the_securitron_face(e, 0),
            1 => prepare_set_securitron_face_applies_the_securitron_face(e, 1),
            2 => prepare_set_securitron_face_applies_the_securitron_face(e, 2),
            3 => prepare_set_securitron_face_applies_the_securitron_face(e, 3),
            4 => prepare_set_securitron_face_applies_the_securitron_face(e, 4),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn execute_script_is_player_in_region() {
    Diff::new(entry!(0x005c_f490, quest_commands::script_is_player_in_region(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_is_player_in_region_walks_the_players_regions(e, 0),
            1 => prepare_is_player_in_region_walks_the_players_regions(e, 1),
            2 => prepare_is_player_in_region_walks_the_players_regions(e, 2),
            3 => prepare_is_player_in_region_walks_the_players_regions(e, 3),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn execute_script_enable_function() {
    Diff::new(entry!(0x005c_43d0, quest_commands::script_enable_function(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_enable_reports_parameters_that_do_not_parse(e),
            1 => prepare_enable_with_argument_zero_sets_the_flag_even_without_a_reference(e),
            2 => prepare_enable_does_the_work_of_an_ordinary_reference(e, 0),
            3 => prepare_enable_does_the_work_of_an_ordinary_reference(e, 1),
            4 => prepare_enable_with_an_enable_state_parent_only_logs_a_warning(e, 0),
            5 => prepare_enable_with_an_enable_state_parent_only_logs_a_warning(e, 1),
            6 => prepare_enable_with_an_enable_state_parent_only_logs_a_warning(e, 2),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x0055_d520])
        .run()
        .assert_same();
}

#[test]
fn execute_reset_dialogue_flags() {
    Diff::new(entry!(0x005d_8930, quest_commands::reset_dialogue_flags() -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| {
            prepare_reset_dialogue_flags_resets_every_element_of_every_item_of_every_topic(e)
        })
        .goes_by_address(&[0x0061_f280])
        .run()
        .assert_same();
}

#[test]
fn execute_script_set_default_open_function() {
    Diff::new(
        entry!(0x005c_ebf0, quest_commands::script_set_default_open_function(ScriptArgs) -> bool),
    )
    .goes_by_address(EXECUTE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_set_default_open_sets_the_bit_records_the_change_and_the_open_state(e, 0),
        1 => prepare_set_default_open_sets_the_bit_records_the_change_and_the_open_state(e, 1),
        2 => prepare_set_default_open_sets_the_bit_records_the_change_and_the_open_state(e, 2),
        3 => prepare_set_default_open_sets_the_bit_records_the_change_and_the_open_state(e, 3),
        4 => prepare_set_default_open_sets_the_bit_records_the_change_and_the_open_state(e, 4),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0047_aec0, 0x0057_2d50])
    .run()
    .assert_same();
}

#[test]
fn execute_script_force_combat_group_strategy_function() {
    Diff::new(entry!(0x005d_67f0, quest_commands::script_force_combat_group_strategy_function(ScriptArgs) -> bool))
       .goes_by_address(&[0x0098_62e0, 0x0098_fdd0])
       .goes_by_address(EXECUTE_CALLS)


       .inputs(&[Input::Of(&[0,1,2,3,4,5,6,7,8])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_force_combat_group_strategy_reports_a_non_actor(e, 0),
1=>prepare_force_combat_group_strategy_reports_a_non_actor(e, 1),
2=>prepare_force_combat_group_strategy_reports_a_non_actor(e, 2),
3=>prepare_force_combat_group_strategy_reports_an_actor_not_in_combat(e),
4=>prepare_force_combat_group_strategy_sets_clears_and_reports(e, 0),
5=>prepare_force_combat_group_strategy_sets_clears_and_reports(e, 1),
6=>prepare_force_combat_group_strategy_sets_clears_and_reports(e, 2),
7=>prepare_force_combat_group_strategy_sets_clears_and_reports(e, 3),
8=>prepare_force_combat_group_strategy_sets_clears_and_reports(e, 4),
_=>unreachable!(),
})
       .goes_by_address(&[0x0055_d520, 0x0099_0250])
       .run().assert_same();
}

#[test]
fn execute_set_flee_location() {
    Diff::new(entry!(0x005d_09e0, quest_commands::set_flee_location(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_set_flee_location_moves_the_flee_package_location(e, 0),
            1 => prepare_set_flee_location_moves_the_flee_package_location(e, 1),
            2 => prepare_set_flee_location_moves_the_flee_package_location(e, 2),
            3 => prepare_set_flee_location_moves_the_flee_package_location(e, 3),
            4 => prepare_set_flee_location_moves_the_flee_package_location(e, 4),
            5 => prepare_set_flee_location_moves_the_flee_package_location(e, 5),
            6 => prepare_set_flee_location_moves_the_flee_package_location(e, 6),
            7 => prepare_set_flee_location_moves_the_flee_package_location(e, 7),
            8 => prepare_set_flee_location_moves_the_flee_package_location(e, 8),
            9 => prepare_set_flee_location_moves_the_flee_package_location(e, 9),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn execute_script_play_magic_shader() {
    Diff::new(entry!(0x005d_1b80, quest_commands::script_play_magic_shader(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_play_magic_shader_adds_the_effect_when_it_initialises(e, 0),
            1 => prepare_play_magic_shader_adds_the_effect_when_it_initialises(e, 1),
            2 => prepare_play_magic_shader_adds_the_effect_when_it_initialises(e, 2),
            3 => prepare_play_magic_shader_destroys_an_effect_that_fails_to_initialise(e, 0),
            4 => prepare_play_magic_shader_destroys_an_effect_that_fails_to_initialise(e, 1),
            5 => prepare_play_magic_shader_does_nothing_without_a_loaded_cell_or_3d(e, 0),
            6 => prepare_play_magic_shader_does_nothing_without_a_loaded_cell_or_3d(e, 1),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x0055_d520, 0x0081_f580])
        .run()
        .assert_same();
}

#[test]
fn execute_script_push_actor_away_function() {
    Diff::new(
        entry!(0x005d_6b60, quest_commands::script_push_actor_away_function(ScriptArgs) -> bool),
    )
    .goes_by_address(EXECUTE_CALLS)
    .goes_by_address(&[0x005f_5950])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_push_actor_away_pushes_the_actor_with_the_knockback_vector(e, 0),
        1 => prepare_push_actor_away_pushes_the_actor_with_the_knockback_vector(e, 1),
        2 => prepare_push_actor_away_pushes_the_actor_with_the_knockback_vector(e, 2),
        3 => prepare_push_actor_away_by_the_player_evaluates_the_form_first(e, 0),
        4 => prepare_push_actor_away_by_the_player_evaluates_the_form_first(e, 1),
        5 => prepare_push_actor_away_logs_a_non_actor_target(e, 0),
        6 => prepare_push_actor_away_logs_a_non_actor_target(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn execute_clear_package_flag() {
    Diff::new(entry!(0x005c_dc10, quest_commands::clear_package_flag(ScriptArgs) -> bool))
       .goes_by_address(EXECUTE_CALLS)

       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2,3,4,5,6,7])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_clear_package_flag_clears_the_package_flag_unless_the_player_has_too_many_followers(e, 0),
1=>prepare_clear_package_flag_clears_the_package_flag_unless_the_player_has_too_many_followers(e, 1),
2=>prepare_clear_package_flag_clears_the_package_flag_unless_the_player_has_too_many_followers(e, 2),
3=>prepare_clear_package_flag_clears_the_package_flag_unless_the_player_has_too_many_followers(e, 3),
4=>prepare_clear_package_flag_clears_the_package_flag_unless_the_player_has_too_many_followers(e, 4),
5=>prepare_clear_package_flag_clears_the_package_flag_unless_the_player_has_too_many_followers(e, 5),
6=>prepare_clear_package_flag_clears_the_package_flag_unless_the_player_has_too_many_followers(e, 6),
7=>prepare_clear_package_flag_clears_the_package_flag_unless_the_player_has_too_many_followers(e, 7),
_=>unreachable!(),
})
       .goes_by_address(&[0x0055_d520, 0x0096_2620, 0x0096_2720])
       .run().assert_same();
}

#[test]
fn execute_script_equip_item_function() {
    Diff::new(entry!(0x005d_0060, quest_commands::script_equip_item_function(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_equip_item_queues_the_item_and_tells_the_player(e, 0),
            1 => prepare_equip_item_queues_the_item_and_tells_the_player(e, 1),
            2 => prepare_equip_item_queues_the_item_and_tells_the_player(e, 2),
            3 => prepare_equip_item_queues_the_item_and_tells_the_player(e, 3),
            4 => prepare_equip_item_leaves_a_worn_item_alone(e, 0),
            5 => prepare_equip_item_leaves_a_worn_item_alone(e, 1),
            6 => prepare_equip_item_reports_a_missing_item_and_bad_parameters(e, 0),
            7 => prepare_equip_item_reports_a_missing_item_and_bad_parameters(e, 1),
            8 => prepare_equip_item_reports_a_missing_item_and_bad_parameters(e, 2),
            9 => prepare_equip_item_reports_a_missing_item_and_bad_parameters(e, 3),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x0040_6f60])
        .run()
        .assert_same();
}

#[test]
fn execute_play_movie() {
    Diff::new(entry!(0x005d_15d0, quest_commands::play_movie(ScriptArgs) -> bool))
        .goes_by_address(&[MOVIE_PLAYER_PLAY])
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_play_movie_plays_the_movie_between_the_audio_and_io_calls(e, 0),
            1 => prepare_play_movie_plays_the_movie_between_the_audio_and_io_calls(e, 1),
            2 => prepare_play_movie_plays_the_movie_between_the_audio_and_io_calls(e, 2),
            3 => prepare_play_movie_plays_the_movie_between_the_audio_and_io_calls(e, 3),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x00c3_e310, 0x00c3_e340])
        .run()
        .assert_same();
}

#[test]
fn execute_change_actor_sex() {
    Diff::new(entry!(0x005c_65a0, quest_commands::change_actor_sex(ScriptArgs) -> bool))
        .goes_by_address(&[0x0060_3280])
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_sex_change_toggles_by_default(e, 0),
            1 => prepare_sex_change_toggles_by_default(e, 1),
            2 => prepare_sex_change_to_a_given_sex_does_nothing_when_it_is_already_that_sex(e, 0),
            3 => prepare_sex_change_to_a_given_sex_does_nothing_when_it_is_already_that_sex(e, 1),
            4 => prepare_sex_change_to_a_given_sex_does_nothing_when_it_is_already_that_sex(e, 2),
            5 => prepare_sex_change_to_a_given_sex_does_nothing_when_it_is_already_that_sex(e, 3),
            6 => prepare_sex_change_copies_the_look_of_the_first_npc_of_the_new_sex(e, 0),
            7 => prepare_sex_change_copies_the_look_of_the_first_npc_of_the_new_sex(e, 1),
            8 => prepare_sex_change_prints_the_new_sex_when_the_console_echo_is_on(e),
            9 => prepare_sex_change_falls_back_to_the_player_and_does_nothing_without_one(e, 0),
            10 => prepare_sex_change_falls_back_to_the_player_and_does_nothing_without_one(e, 1),
            11 => prepare_sex_change_falls_back_to_the_player_and_does_nothing_without_one(e, 2),
            12 => prepare_sex_change_falls_back_to_the_player_and_does_nothing_without_one(e, 3),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x0040_6f60])
        .goes_by_address(&[0x0055_d520])
        .run()
        .assert_same();
}

#[test]
fn execute_unequip_worn_item() {
    Diff::new(entry!(0x005d_0300, quest_commands::unequip_worn_item(ScriptArgs) -> bool))
        .family_with_doubles(&engine_typed::forms::FORMS)
        .goes_by_address(&[0x004b_f220, 0x004b_fda0])
        .goes_by_address(EXECUTE_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_unequip_worn_item_unequips_the_worn_item(e, 0),
            1 => prepare_unequip_worn_item_unequips_the_worn_item(e, 1),
            2 => prepare_unequip_worn_item_unequips_the_worn_item(e, 2),
            3 => prepare_unequip_worn_item_unequips_the_worn_item(e, 3),
            4 => prepare_unequip_worn_item_unequips_the_worn_item(e, 4),
            5 => prepare_unequip_worn_item_unequips_the_worn_item(e, 5),
            6 => prepare_unequip_worn_item_unequips_the_worn_item(e, 6),
            7 => prepare_unequip_worn_item_unequips_the_worn_item(e, 7),
            8 => prepare_unequip_worn_item_without_an_item_marks_the_first_extra_list(e, 0),
            9 => prepare_unequip_worn_item_without_an_item_marks_the_first_extra_list(e, 1),
            10 => prepare_unequip_worn_item_without_an_item_marks_the_first_extra_list(e, 2),
            11 => prepare_unequip_worn_item_without_an_item_marks_the_first_extra_list(e, 3),
            12 => prepare_unequip_worn_item_without_an_item_marks_the_first_extra_list(e, 4),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x0040_6f60])
        .run()
        .assert_same();
}

#[test]
fn execute_script_toggle_combat_debug_function() {
    Diff::new(entry!(0x005d_5850, quest_commands::script_toggle_combat_debug_function(ScriptArgs) -> bool))
       .goes_by_address(EXECUTE_CALLS)

       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0])])
       .max_calls(4096)
       .setup(|e,_| prepare_toggle_combat_debug_without_a_name_switches_all_displays(e))
       .run().assert_same();
}

#[test]
fn execute_set_actor_levels() {
    Diff::new(entry!(0x005d_0e30, quest_commands::set_actor_levels(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_set_actor_levels_stores_the_levels_and_refills_the_worn_items(e, 0),
            1 => prepare_set_actor_levels_stores_the_levels_and_refills_the_worn_items(e, 1),
            2 => prepare_set_actor_levels_stores_the_levels_and_refills_the_worn_items(e, 2),
            3 => prepare_set_actor_levels_stores_the_levels_and_refills_the_worn_items(e, 3),
            4 => prepare_set_actor_levels_stores_the_levels_and_refills_the_worn_items(e, 4),
            5 => prepare_set_actor_levels_stores_the_levels_and_refills_the_worn_items(e, 5),
            6 => prepare_set_actor_levels_stores_the_levels_and_refills_the_worn_items(e, 6),
            7 => prepare_set_actor_levels_forces_the_players_level(e),
            _ => unreachable!(),
        })
        .goes_by_address(&[
            0x0060_3be0,
            0x004b_f220,
            0x004b_fe50,
            0x004d_1440,
            0x004d_17a0,
        ])
        .goes_by_address(&[0x005f_9e00])
        .goes_by_address(&[0x008d_5300])
        .run()
        .assert_same();
}

#[test]
fn execute_place_picked_form() {
    Diff::new(entry!(0x005d_f040, quest_commands::place_picked_form(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_place_picked_form_places_the_form_where_the_player_looks(e, 0),
            1 => prepare_place_picked_form_places_the_form_where_the_player_looks(e, 1),
            2 => prepare_place_picked_form_places_the_form_where_the_player_looks(e, 2),
            3 => prepare_place_picked_form_places_the_form_where_the_player_looks(e, 3),
            _ => unreachable!(),
        })
        .goes_by_address(&[
            0x005d_be60,
            0x005d_f510,
            0x005d_f560,
            0x0046_98a0,
            0x0056_8bd0,
            0x0057_5d70,
        ])
        .goes_by_address(&[0x0048_72e0])
        .goes_by_address(&[0x004a_3c20, 0x004a_3da0, 0x004a_3eb0])
        .run()
        .assert_same();
}

#[test]
fn execute_script_show_inventory_function() {
    Diff::new(
        entry!(0x005d_6d40, quest_commands::script_show_inventory_function(ScriptArgs) -> bool),
    )
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(EXECUTE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_show_inventory_prints_nothing_for_an_empty_inventory(e, 0),
        1 => prepare_show_inventory_prints_nothing_for_an_empty_inventory(e, 1),
        2 => prepare_show_inventory_prints_nothing_for_an_empty_inventory(e, 2),
        3 => prepare_show_inventory_lists_the_entries_by_form_type(e, 0),
        4 => prepare_show_inventory_lists_the_entries_by_form_type(e, 1),
        5 => prepare_show_inventory_lists_the_entries_by_form_type(e, 2),
        6 => prepare_show_inventory_names_forms_without_a_name_slot_text_and_lists_biped_models(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0055_d520])
    .run()
    .assert_same();
}

#[test]
fn execute_script_play_magic_effect() {
    Diff::new(entry!(0x005d_1dc0, quest_commands::script_play_magic_effect(ScriptArgs) -> bool))
        .goes_by_address(&[0x0068_90b0])
        .goes_by_address(EXECUTE_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => {
                prepare_play_magic_effect_creates_a_particle_effect_for_a_reference_without_3d(e, 0)
            }
            1 => {
                prepare_play_magic_effect_creates_a_particle_effect_for_a_reference_without_3d(e, 1)
            }
            2 => {
                prepare_play_magic_effect_creates_a_particle_effect_for_a_reference_without_3d(e, 2)
            }
            3 => prepare_play_magic_effect_adds_a_model_hit_effect_that_initialises(e, 0),
            4 => prepare_play_magic_effect_adds_a_model_hit_effect_that_initialises(e, 1),
            5 => prepare_play_magic_effect_adds_a_model_hit_effect_that_initialises(e, 2),
            6 => prepare_play_magic_effect_destroys_a_model_hit_effect_that_fails(e, 0),
            7 => prepare_play_magic_effect_destroys_a_model_hit_effect_that_fails(e, 1),
            8 => prepare_play_magic_effect_destroys_a_model_hit_effect_that_fails(e, 2),
            9 => prepare_play_magic_effect_destroys_a_model_hit_effect_that_fails(e, 3),
            10 => prepare_play_magic_effect_destroys_a_model_hit_effect_that_fails(e, 4),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x00a6_d2d0])
        .goes_by_address(&[0x0055_d520, 0x0068_9920])
        .run()
        .assert_same();
}

#[test]
fn execute_blend_face() {
    Diff::new(entry!(
        0x005d_9bc0,
        quest_commands::blend_face(Ptr, Ptr, i32)
    ))
    .goes_by_address(&[0x0060_3280])
    .goes_by_address(EXECUTE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_blend_face_blends_the_face_of_the_chosen_npc_into_the_actor(e),
        1 => prepare_blend_face_replaces_an_existing_array_and_handles_an_empty_list(e),
        2 => prepare_blend_face_needs_both_objects(e, 0),
        3 => prepare_blend_face_needs_both_objects(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn execute_place_pick_marker() {
    Diff::new(entry!(0x005d_b870, quest_commands::place_pick_marker(ScriptArgs) -> bool))
        .goes_by_address(EXECUTE_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_place_pick_marker_places_a_marker_at_the_pick(e, 0),
            1 => prepare_place_pick_marker_places_a_marker_at_the_pick(e, 1),
            2 => prepare_place_pick_marker_places_a_marker_at_the_pick(e, 2),
            3 => prepare_place_pick_marker_places_a_marker_at_the_pick(e, 3),
            4 => prepare_place_pick_marker_places_a_marker_at_the_pick(e, 4),
            5 => prepare_place_pick_marker_places_a_marker_at_the_pick(e, 5),
            6 => prepare_place_pick_marker_places_a_marker_at_the_pick(e, 6),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x005d_be60, 0x0046_98a0, 0x0057_5d70])
        .goes_by_address(&[0x00a5_92c0])
        .goes_by_address(&[0x004a_3c20, 0x004a_3da0, 0x004a_3eb0, 0x006d_cd70])
        .run()
        .assert_same();
}

#[test]
fn execute_script_dump_texture_palette() {
    Diff::new(entry!(0x005c_5a70, quest_commands::script_dump_texture_palette(ScriptArgs) -> bool))
        .family_with_doubles(&engine_typed::forms::FORMS)
        .goes_by_address(EXECUTE_CALLS)
        .goes_by_address(&[D3D_FORMAT_ID])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13])])
        .max_calls(0x800 * 32)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_texture_palette_uses_the_name_it_is_given(e, 0),
            1 => prepare_texture_palette_uses_the_name_it_is_given(e, 1),
            2 => prepare_texture_palette_without_parameters_names_the_file_after_the_place(e, 0),
            3 => prepare_texture_palette_without_parameters_names_the_file_after_the_place(e, 1),
            4 => prepare_texture_palette_without_parameters_names_the_file_after_the_place(e, 2),
            5 => prepare_texture_palette_lists_the_textures_with_their_category(e),
            6 => prepare_texture_palette_categories_follow_the_path_variant_0(e),
            7 => prepare_texture_palette_categories_follow_the_path_variant_1(e),
            8 => prepare_texture_palette_categories_follow_the_path_variant_2(e),
            9 => prepare_texture_palette_categories_follow_the_path_variant_3(e),
            10 => prepare_texture_palette_categories_follow_the_path_variant_4(e),
            11 => prepare_texture_palette_categories_follow_the_path_variant_5(e),
            12 => prepare_texture_palette_categories_follow_the_path_variant_6(e),
            13 => prepare_texture_palette_categories_follow_the_path_variant_7(e),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x00e7_a9a0])
        .run()
        .assert_same();
}

#[test]
fn execute_place_at_reference() {
    Diff::new(entry!(0x005c_4b30, quest_commands::place_at_reference(Ptr, Ptr, i32, i32, i32, f32) -> Ptr))
       .goes_by_address(&[0x0046_98a0, 0x0056_8bd0, 0x0057_5d70])
       .goes_by_address(EXECUTE_CALLS)

       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2,3,4,5,6,7,8,9,10,11,12,13])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_place_at_me_puts_the_first_at_the_reference_and_the_rest_on_the_ring(e),
1=>prepare_place_at_me_wraps_around_the_ring_after_nine_positions(e),
2=>prepare_place_at_me_without_a_loaded_ring_position_uses_the_reference_position(e),
3=>prepare_place_at_me_casts_a_ray_and_backs_off_when_it_hits(e),
4=>prepare_place_at_me_gives_the_health_form_a_scaled_health(e),
5=>prepare_place_at_me_stops_when_a_reference_cannot_be_created(e),
6=>prepare_place_at_me_ignores_forms_that_fail_virtual_slot_0xe4(e),
7=>prepare_place_at_me_rolls_a_leveled_list_and_creates_each_item_at_the_centre_variant_0(e),
8=>prepare_place_at_me_rolls_a_leveled_list_and_creates_each_item_at_the_centre_variant_1(e),
9=>prepare_place_at_me_offsets_the_centre_along_the_nodes_rotation_variant_0(e),
10=>prepare_place_at_me_offsets_the_centre_along_the_nodes_rotation_variant_1(e),
11=>prepare_place_at_me_offsets_the_centre_along_the_nodes_rotation_variant_2(e),
12=>prepare_place_at_me_offsets_the_centre_along_the_nodes_rotation_variant_3(e),
13=>prepare_place_at_me_offsets_the_centre_along_the_nodes_rotation_variant_4(e),
_=>unreachable!(),
})
       .goes_by_address(&[0x004b_55c0])
.goes_by_address(&[0x0048_72e0, 0x004a_3c20, 0x004a_3da0, 0x004a_3eb0, 0x0071_7e50])
.run().assert_same();
}

fn no_reset_handler(_: &mut Engine, a: &[u32]) -> Option<u32> {
    NO_RESET_SEEN.with(|s| s.borrow_mut().push(a.to_vec()));
    NO_RESET_ANSWER.with(|c| c.get())
}
fn combat_mode_answer(_: &mut Engine, a: &[u32]) -> Option<u32> {
    COMBAT_MODES.with(|m| m.borrow_mut().push(a[0]));
    Some(0x7500)
}
