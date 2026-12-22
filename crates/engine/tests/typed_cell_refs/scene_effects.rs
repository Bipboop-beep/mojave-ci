use engine_core::abi::{Arg, RetVal};
use engine_core::typed::diff::{Case, Diff, Input};

use engine_core::{args, entry, Engine, Ptr, Ret};
use engine_typed::cell_refs::scene_effects;
use scene_effects::{
    Base, DepthRadialBlur, Dof, ExtraAmmo, ExtraCombatStyle, ExtraFactionChanges,
    ExtraFollowerSwimBreadcrumbs, ExtraFriendHits, ExtraRadioData, ExtraSayTopicInfoOnceADay,
    ExtraWaterZoneMap, Form, RadialBlur, TESObjectCELL, TESObjectREFR, Temp,
};
use std::collections::HashMap;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const ADDRESS_PLUS_B4: u32 = 0x006a_b360;
const ADD_SETTING: u32 = HIT_SETTING_ADD;
const ALPHA_PROPERTY_CONSTRUCT: u32 = 0x0043_91c0;
const ALPHA_PROPERTY_SET_49ED90: u32 = 0x0049_ed90;
const ANSWERS: u32 = 0x400;
const APPLY_FORM: u32 = 0x0053_1720;
const APPLY_FORM_BLEND: u32 = 0x0053_2220;
const APPLY_FORM_WEATHER: u32 = 0x0053_1d20;
const AS_FORM_ITSELF: u32 = 0x0070_0001;
const AS_FORM_NULL: u32 = 0x0070_0002;
const AS_NODE_SELF: u32 = 0x00ff_0001;
const ATTACHES_ARE_QUEUED: u32 = 0x008c_7aa0;
const ATTACH_ENTRY_DESTRUCT: u32 = 0x0062_08d0;
const ATTACH_PROPERTY: u32 = 0x0043_9410;
const AUDIO_HANDLE_BY_FILENAME: u32 = 0x00ad_7480;
const AUDIO_HANDLE_BY_ID: u32 = 0x00ad_73b0;
const AUDIO_SPAWN_AT: u32 = 0x00ad_7620;
const BGS_PRIMITIVE_BOX_VTABLE: u32 = 0x0101_e8c4;
const BGS_PRIMITIVE_PLANE_VTABLE: u32 = 0x0101_e75c;
const BOUND_B8: u32 = 0x00ff_0301;
const BOUND_CENTER_ADDRESS: u32 = 0x0068_15c0;
const CONSTRUCT_MULTI_BOUND: u32 = 0x0062_40d0;
const BS_EXTRA_DATA_COMPARE: u32 = 0x0040_f700;
const BS_EXTRA_DATA_CONSTRUCT: u32 = 0x0040_ec80;
const BS_EXTRA_DATA_DESTRUCT: u32 = 0x0040_ecb0;
const CANOPY_DISABLED_FLAG: u32 = 0x011c_a090;
const CANOPY_RANDOM_RANGE: u32 = 0x0102_edc0;
const CELL_ADD_ACTIVATING_REF: u32 = 0x0054_55c0;
const CELL_ADD_EMITTANCE_REF: u32 = 0x0054_53b0;
const CELL_ADD_MULTI_BOUND_REF: u32 = 0x0054_52c0;
const CELL_ADD_SCRIPTED_REF: u32 = 0x0054_5560;
const CELL_ADD_WATER_REF: u32 = 0x0054_56b0;
const CELL_CHILD_NODE: u32 = 0x0045_6fc0;
const CELL_ENCOUNTER_ZONE: u32 = 0x0054_6c20;
const CELL_EXTRA_DATA_LIST: u32 = 0x0046_10d0;
const CELL_FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;
const CELL_FIXED_STRING_DESTRUCT: u32 = 0x0043_81b0;
const CELL_FLAG_2: u32 = 0x0045_18e0;
const CELL_FLAG_80: u32 = 0x0045_4b10;
const CELL_FORM_TYPE: u32 = 0x0040_1170;
const CELL_GET_DATA_X: u32 = 0x0054_4c30;
const CELL_GET_DATA_Y: u32 = 0x0054_4c60;
const CELL_GET_LAND: u32 = 0x0054_6fb0;
const CELL_GET_WORLD_SPACE: u32 = 0x0054_ddd0;
const CELL_IS_INTERIOR: u32 = 0x0042_5fd0;
const CELL_LOAD_ALL_TEMP_DATA: u32 = 0x0055_0340;
const CELL_LOCK_ENTER: u32 = 0x0054_1ac0;
const CELL_LOCK_LEAVE: u32 = 0x0054_1ae0;
const CELL_PERSISTENT_FLAG: u32 = 0x0055_16c0;
const CELL_PORTAL_GRAPH: u32 = 0x009d_9f20;
const CELL_PORTAL_GRAPH_CREATE: u32 = 0x0054_5b30;
const CELL_REFERENCE_LIST: u32 = 0x0096_04f0;
const CELL_REMOVE_ACTIVATING_REF: u32 = 0x0054_5670;
const CELL_REMOVE_EMITTANCE_REF: u32 = 0x0054_5360;
const CELL_REMOVE_MULTI_BOUND_REF: u32 = 0x0054_54f0;
const CELL_REMOVE_REFERENCE: u32 = 0x0054_ca90;
const CELL_REMOVE_SCRIPTED_REF: u32 = 0x0054_5590;
const CELL_START_FADE_IN: u32 = 0x0055_7aa0;
const CELL_STATE: u32 = 0x0045_0fd0;
const CELL_STATE_IS_5: u32 = 0x0045_23c0;
const CELL_STATE_IS_6: u32 = 0x0045_0ff0;
const CELL_WATER_OBJECT: u32 = 0x0045_43c0;
const CHANGES_ADD: u32 = 0x004c_3380;
const CHILD_ARRAY_NEXT: u32 = 0x0057_cbe0;
const CHILD_AT: u32 = 0x0043_b4a0;
const CHILD_COUNT: u32 = 0x0043_b480;
const COLOR_SET: u32 = 0x0041_4430;
const CONTAINER_CHANGES_MERGE: u32 = 0x004d_26d0;
const COORDINATE_DATA_CONSTRUCT: u32 = 0x0053_a510;
const CRT_FINITE: u32 = 0x00ec_7595;
const CRT_ISNAN: u32 = 0x00ec_75b1;
const CRUMB_DELETE: u32 = 0x007b_3fa0;
const CRUMB_LIST_ADD: u32 = 0x0090_5820;
const CURRENT_TIME: u32 = 0x011c_96fc;
const DATA_HANDLER_FIND_CELL: u32 = 0x0046_1c20;
const DATA_HANDLER_FLAG_4226E0: u32 = 0x0042_26e0;
const DATA_HANDLER_LOADING_FLAG: u32 = 0x0045_16b0;
const DATA_HANDLER_POINTER: u32 = 0x011c_3f2c;
const DEBUG_PRINT: u32 = 0x005b_5e40;
const DEFAULT_ENCOUNTER_ZONE: u32 = 0x0054_6a90;
const DEFAULT_VECTOR: u32 = 0x011f_426c;
const DOUBLE_HALF: u32 = 0x0101_1588;
const DOUBLE_SMALL: u32 = 0x0101_6408;
const DOUBLE_THOUSANDTH: u32 = 0x0101_e788;
const DOUBLE_ZERO: u32 = 0x0101_2060;
const EFFECTS_AUDIO_INSTANCE: u32 = 0x0045_3a70;
const EFFECTS_NI_OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const EFFECTS_NI_OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
const EFFECT_MANAGER: u32 = 0x004e_3270;
const EXTENT_LIMIT: u32 = 0x0102_efc0;
const EXTRA_DATA_KEY: u32 = 0x0044_8a80;
const EXTRA_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const EXTRA_GET_DATA: u32 = 0x0041_0220;
const EXTRA_GET_PARENT_CELL: u32 = 0x008d_6f30;
const EXTRA_GET_SOUND: u32 = 0x0041_8890;
const EXTRA_LIST_CONSTRUCT: u32 = 0x0041_0360;
const EXTRA_LIST_DUPLICATE_FOR_CONTAINER: u32 = 0x0041_2380;
const EXTRA_LIST_GET_CANOPY_MASK: u32 = 0x0041_c580;
const EXTRA_LIST_GET_CONTAINER_CHANGES: u32 = 0x0041_8520;
const EXTRA_LIST_GET_COUNT: u32 = 0x0041_8770;
const EXTRA_LIST_GET_LINKED_KEY: u32 = 0x0042_0bc0;
const EXTRA_LIST_GET_LINK_LIST: u32 = 0x0042_07b0;
const EXTRA_LIST_GET_MERCHANT_CONTAINER: u32 = 0x0042_1400;
const EXTRA_LIST_GET_OCCLUSION_LINKED_REFS: u32 = 0x0042_0100;
const EXTRA_LIST_GET_OCCLUSION_PLANE: u32 = 0x0042_2120;
const EXTRA_LIST_GET_PRIMITIVE: u32 = 0x0041_fbe0;
const EXTRA_LIST_GET_ROOM_KEY: u32 = 0x0042_1e10;
const EXTRA_LIST_REMOVE_OWNERSHIP: u32 = 0x0041_aed0;
const EXTRA_LIST_SET_CANOPY_MASK: u32 = 0x0041_c490;
const EXTRA_LIST_SET_COUNT: u32 = 0x0041_9ad0;
const EXTRA_LIST_SET_PERSISTENT_CELL: u32 = 0x0041_d390;
const EXTRA_LIST_SET_REFERENCE: u32 = 0x0041_8550;
const EXTRA_NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;
const EXTRA_NI_POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const EXTRA_NI_POINTER_DESTRUCT: u32 = 0x0045_cec0;
const EXTRA_OPERATOR_NEW: u32 = 0x0040_1000;
const EXTRA_REFRACTION_PROPERTY_DESTRUCT: u32 = 0x0043_5f80;
const EXTRA_REMOVE: u32 = 0x0041_0020;
const EXTRA_REMOVE_TYPE: u32 = 0x0041_0140;
const EXTRA_SAVED_ANIMATION_DESTRUCT: u32 = 0x0043_5ac0;
const EXTRA_SAVED_HAVOK_DATA_DESTRUCT: u32 = 0x0043_5bb0;
const EXTRA_SET_ROTATION: u32 = 0x0057_5700;
const EXTRA_SET_SAY_TO: u32 = 0x0042_ee00;
const EXTRA_SET_SAY_TO_INFO: u32 = 0x0042_ec70;
const EXTRA_SET_SOUND: u32 = 0x0041_a800;
const EXTRA_SOUND_HANDLE_DESTRUCT: u32 = 0x0048_3710;
const FACTION_LIST_OF: u32 = 0x005d_8a70;
const FACTION_MAP_CONSTRUCT: u32 = 0x0043_83e0;
const FACTION_MAP_DESTRUCT: u32 = 0x0043_88a0;
const FACTION_MAP_LOOKUP: u32 = 0x0057_c850;
const FACTION_MAP_SET_AT: u32 = 0x0055_94e0;
const FADE_NODE_CHECK_FADE_RADIUS: u32 = 0x00b4_eb10;
const FADE_NODE_CONSTRUCT: u32 = 0x00b4_e150;
const FADE_NODE_PREPARE: u32 = 0x0047_6ab0;
const FADE_NODE_SET_KIND: u32 = 0x0070_5b10;
const FADE_NODE_SET_RANGE: u32 = 0x00b4_dfd0;
const FADE_NODE_SET_TREE_FLAG: u32 = 0x0049_ee60;
const FILTER_OBJECT_ACCEPTS: u32 = 0x0051_9500;
const FILTER_OBJECT_USABLE: u32 = 0x0051_94d0;
const FIND_REFERENCE_FOR_3D: u32 = 0x0056_f930;
const FLAG_A8_100: u32 = 0x0050_d230;
const FLAG_A8_40: u32 = 0x0050_d1f0;
const FLAG_A8_8: u32 = 0x0050_d1d0;
const FLAG_A8_80: u32 = 0x0050_d210;
const FLOAT_HALF: u32 = 0x0101_6248;
const FLOAT_LARGER: u32 = 0x0040_4010;
const FLOAT_MAX: u32 = 0x0101_6970;
const FLOAT_MINUS_ONE: u32 = 0x0101_2054;
const FLOAT_SMALL: u32 = 0x0101_3ea4;
const FLOAT_SMALLER: u32 = 0x0040_ebd0;
const FLOAT_TO_INT: u32 = 0x0040_6d90;
const FLOAT_TWO: u32 = 0x0101_62c0;
const FORMAT_STRING: u32 = 0x0040_6d00;
const FORM_FLAG_20: u32 = 0x0044_0d80;
const FORM_FLAG_20000000: u32 = 0x0088_5a30;
const FORM_FLAG_4000: u32 = 0x0040_77c0;
const FORM_FLAG_8: u32 = 0x0040_13e0;
const FORM_FLAG_800: u32 = 0x0044_0da0;
const FORM_FLAG_800000: u32 = 0x0047_7ba0;
const FORM_FLAG_820: u32 = 0x0043_7b90;
const FORM_FORMAT: u32 = 0x0102_d274;
const FORM_IS_EXPIRED: u32 = 0x0053_16c0;
const FRAMES_PER_SECOND: u32 = 0x0101_db88;
const FROM_EULER_ANGLES: u32 = 0x00a5_9540;
const FRUSTUM_PLANES_CONSTRUCT: u32 = 0x0045_c620;
const FTOL: u32 = 0x00ec_62c0;
const FULL_TURN_THRESHOLD: u32 = 0x0103_0f28;
const GAME_LOADER_FLAG_244_2: u32 = 0x0042_ce10;
const GAME_LOADER_FLAG_4121B0: u32 = 0x0041_21b0;
const GAME_LOADER_POINTER: u32 = 0x011d_df38;
const GEOMETRY_A: u32 = 0x013e_0000;
const GEOMETRY_B: u32 = 0x013e_1000;
const GEOMETRY_DATA: u32 = 0x0054_95f0;
const GEOMETRY_SET_BOUND: u32 = 0x004a_5200;
const GET_COLOR_413F90: u32 = 0x0041_3f90;
const GET_FIELD_0C: u32 = 0x0084_e3a0;
const GET_FIELD_18: u32 = 0x0096_11e0;
const GET_FIELD_1C: u32 = 0x0044_1110;
const GET_PROCESS: u32 = 0x008d_8520;
const GET_PROCESS_KIND: u32 = 0x0045_cd60;
const GET_PROPERTY: u32 = 0x00a5_9d30;
const GET_RADIUS_4A7BD0: u32 = 0x004a_7bd0;
const GET_SIZE_413FC0: u32 = 0x0041_3fc0;
const GET_TELEPORT_DATA: u32 = 0x0056_8e50;
const GET_WATER_SYSTEM: u32 = 0x0070_ec90;
const GLOBAL_BASE_FORM_230: u32 = 0x011c_a230;
const GLOBAL_BASE_FORM_234: u32 = 0x011c_a234;
const GLOBAL_BASE_FORM_238: u32 = 0x011c_a238;
const GLOBAL_BASE_FORM_23C: u32 = 0x011c_a23c;
const GLOBAL_BASE_FORM_A: u32 = 0x011c_a240;
const GLOBAL_BASE_FORM_B: u32 = 0x011c_a27c;
const GLOBAL_DATA_HANDLER: u32 = 0x011c_3f2c;
const GLOBAL_PLAYER: u32 = 0x011d_ea3c;
const GLOBAL_SLOT_GET: u32 = 0x0045_c670;
const GLOBAL_TES: u32 = 0x011d_ea10;
const GLOBAL_VIRTUAL_TEST: u32 = 0x0044_4ed0;
const GROUND_MARGIN: u32 = 0x0102_e430;
const HALF_PI: u32 = 0x0103_0f38;
const HANDLE_FADE_OUT_AND_RELEASE: u32 = 0x00ad_8da0;
const HANDLE_IS_VALID: u32 = 0x00ad_8ce0;
const HANDLE_RELEASE: u32 = 0x00ad_8d10;
const HANDLE_SET_COMPLETION_CALLBACK: u32 = 0x00ad_8e60;
const HANDLE_SET_FOLLOW: u32 = 0x00ad_8f20;
const HANDLE_SET_MIN_MAX: u32 = 0x00ad_8be0;
const HANDLE_SET_POSITION: u32 = 0x00ad_8b60;
const HANDLE_SET_VECTOR: u32 = 0x00ad_8ba0;
const HANDLE_STOP: u32 = 0x00ad_88f0;
const HAS_TIME_CONTROLLERS: u32 = 0x0056_5580;
const HIGH_PROCESS_CONSTRUCT: u32 = 0x008d_7510;
const HITS_ARRAY_CONSTRUCT: u32 = 0x0043_85c0;
const HITS_ARRAY_DESTRUCT: u32 = 0x0043_85f0;
const HIT_CLOCK: u32 = 0x011f_1bf0;
const HIT_SETTING_ADD: u32 = 0x011c_d78c;
const HIT_SETTING_REMOVE: u32 = 0x011c_d580;
const IDENTITY_ROTATION: u32 = 0x011a_9448;
const INCREMENT_FIELD_B8: u32 = 0x0045_ce40;
const IS_KIND_OF: u32 = 0x0043_b300;
const ITEM_CHANGE_CONSTRUCT: u32 = 0x004b_c550;
const ITEM_CHANGE_SET_COUNT_DELTA: u32 = 0x006e_cd40;
const ITEM_SLOT_GET: u32 = 0x0045_c4c0;
const LAND_GET_COORD_DATA: u32 = 0x0053_b550;
const LAST_SLOT: u32 = 0x470;
const LIST_ADD: u32 = 0x0052_a9b0;
const LIST_CONTAINS: u32 = 0x005f_65d0;
const LIST_COUNT_IS_ZERO: u32 = 0x0076_b610;
const LIST_IS_END: u32 = 0x0082_56d0;
const LIST_NODE_NEXT: u32 = 0x0072_6070;
const LIST_OF_OWNER: u32 = 0x0043_b5d0;
const LIST_OWNER: u32 = 0x011d_ea10;
const LIST_REMOVE: u32 = 0x0063_1620;
const LIST_REMOVE_ITEM: u32 = 0x0090_5330;
const LOADED_DATA_DEFAULT_HEIGHT: u32 = 0x0101_5f5c;
const LOADING_MENU_VISIBLE: u32 = 0x0070_5e80;
const LOWEST_FLOAT: u32 = 0x0101_5f5c;
const VECTOR_MAGNITUDE: u32 = 0x0040_8840;
const MANAGER_DOF_WITHOUT_TARGET: u32 = 0x00b8_b0d0;
const MANAGER_DOF_WITH_TARGET: u32 = 0x00b8_b8d0;
const MANAGER_DRB_WITHOUT_TARGET: u32 = 0x00b8_b060;
const MANAGER_DRB_WITH_TARGET: u32 = 0x00b8_b7d0;
const MANAGER_RB_WITHOUT_TARGET: u32 = 0x00b8_b000;
const MANAGER_RB_WITH_TARGET: u32 = 0x00b8_b760;
const MAP_FIRST_POSITION: u32 = 0x004b_9ba0;
const MAP_GET_AT: u32 = 0x006c_62d0;
const MAP_GET_NEXT: u32 = 0x0055_9120;
const MARK_AS_CHANGED: u32 = 0x00a6_7090;
const MARK_CHANGED: u32 = 0x00ff_0100;
const MASK_PIXEL_DIVISOR: u32 = 0x0102_40c0;
const MASK_TEST: u32 = 0x0044_8a60;
const MEMCMP: u32 = 0x00ec_4835;
const MINUS_ONE: u32 = 0x0101_2054;
const MOBILE_OBJECT_CONSTRUCT: u32 = 0x0092_eb50;
const MODEL_LOADER_POINTER: u32 = 0x011c_3b3c;
const MODEL_LOADER_QUEUE_REFERENCE: u32 = 0x0044_4850;
const MULTI_BOUND_SHAPE_CONSTRUCT: u32 = 0x00c4_f980;
const NAME_OF: u32 = 0x0070_0004;
const NI_POINTER_ASSIGN_FROM: u32 = 0x006e_5cc0;
const NI_POINTER_GET: u32 = 0x0055_9450;
const NODE_ALLOCATE: u32 = 0x00aa_13e0;
const NODE_DONE: u32 = 0x00ff_0302;
const NODE_GET_WORLD_BOUND: u32 = 0x0043_d450;
const SET_NODE_MEMBER: u32 = 0x00a5_9c60;
const NODE_SET_NAME: u32 = 0x00a5_b950;
const NODE_SLOT: u32 = 0x013e_2000;
const NODE_TYPE: u32 = 0x0120_2de8;
const NODE_UPDATE_PROPERTIES: u32 = 0x00a5_a040;
const NOT_STARTED: u32 = 0x0102_d270;
const NOT_STARTED_LIMIT: u32 = 0x0102_d268;
const NOT_WEATHER_TEXT: u32 = 0x0102_0770;
const NO_CACHED_RADIUS: u32 = 0x0101_2054;
const NO_LIGHTING_PROPERTY_CONSTRUCT: u32 = 0x00b6_fc90;
const NO_WATER_HEIGHT: u32 = 0x0101_5f5c;
const NULL_TEXT: u32 = 0x0102_d294;
const OBJECT_FIELD_24: u32 = 0x0059_bb30;
const OBJECT_GET_EXTRA_DATA: u32 = 0x00a5_bdd0;
const OBJECT_INIT: u32 = 0x0093_5ae0;
const OBJECT_SIZE: u32 = 0x900;
const OBJECT_SOUND_RANGE_MIN: u32 = 0x011f_6da8;
const OCCLUSION_MARKER_FORM_234: u32 = 0x011c_a234;
const ONE: u32 = 0x0101_2070;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const OPERATOR_DELETE_SIZED: u32 = 0x00aa_1460;
const WORLD_ORIGIN: u32 = 0x011f_426c;
const OWNERSHIP_VALUE_LIMIT: u32 = 0x0101_2060;
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_GET_CURRENT_3D: u32 = 0x0095_0bb0;
const PLAYER_IS_SLEEPING_OR_RESTING: u32 = 0x0094_df60;
const PLAYER_POINTER: u32 = 0x011d_ea3c;
const PLAY_SOUND_HANDLE: u32 = 0x00ad_8830;
const POINT2_SET: u32 = 0x0045_2dc0;
const POINT3_SCALED: u32 = 0x0045_bb20;
const POINT3_SCALE_IN_PLACE: u32 = 0x0043_9180;
const ZERO_POINT: u32 = 0x0043_d410;
const PORTAL_GRAPH_ADD_NODE: u32 = 0x00c5_b370;
const PORTAL_GRAPH_ADD_PLANE: u32 = 0x00c5_ae70;
const PORTAL_GRAPH_LIST: u32 = 0x007d_6bb0;
const PORTAL_GRAPH_REMOVE_NODE: u32 = 0x00c5_b1c0;
const POSITION_LIMIT: u32 = 0x0102_efb8;
const PREPARE_OBJECT: u32 = 0x00b5_7e30;
const PROCESS_CONSTRUCT_0B4: u32 = 0x0090_6dc0;
const PROCESS_CONSTRUCT_0C8: u32 = 0x0092_c950;
const PROCESS_CONSTRUCT_25C: u32 = 0x0091_3fe0;
const PROCESS_LISTS_ADD_ACTOR_TO_TEMP_CHANGE_LIST: u32 = 0x0096_e870;
const PROCESS_LISTS_ADD_REFERENCE: u32 = 0x0096_d450;
const PROPERTY_SET_5A8060: u32 = 0x005a_8060;
const QUARTER_TURN_THRESHOLD: u32 = 0x0101_dae8;
const QUEUED_ATTACH_MAP_CLEAR: u32 = 0x0043_8af0;
const QUEUED_ATTACH_MAP_GET_NEXT: u32 = 0x0055_93a0;
const QUEUED_ATTACH_MAP_REMOVE_AT: u32 = 0x0040_5430;
const RANDOM_BELOW: u32 = 0x0094_4460;
const RANDOM_DIVISOR: u32 = 0x0101_7a40;
const RANDOM_FLOAT: u32 = 0x0047_6b70;
const REFERENCE_ADD_LIGHT_TO_SCENE: u32 = 0x0057_28c0;
const REFERENCE_EXTRA_DATA_LIST: u32 = 0x005d_43c0;
const REFERENCE_FADES_OUT: u32 = 0x0056_4f00;
const REFERENCE_GET_3D: u32 = 0x0043_fcd0;
const REFERENCE_GET_BASE_FORM: u32 = 0x007a_f430;
const REFERENCE_GET_ENCOUNTER_ZONE: u32 = 0x0056_7d20;
const REFERENCE_GET_OWNER: u32 = 0x0056_7790;
const REFERENCE_GET_REF_PERSISTS: u32 = 0x0056_53d0;
const REFERENCE_GET_WORLD_SPACE: u32 = 0x0057_5d70;
const REFERENCE_HAS_VISIBLE_DISTANT: u32 = 0x0056_4e60;
const REFERENCE_IS_ACTIVATING_CHILDREN: u32 = 0x0056_a250;
const REFERENCE_IS_AN_OWNER: u32 = 0x0057_85e0;
const REFERENCE_IS_SCRIPTED: u32 = 0x0056_56d0;
const REFERENCE_NOTE_ROOM: u32 = 0x0056_9ae0;
const REFERENCE_SET_ENCOUNTER_ZONE: u32 = 0x0056_7dd0;
const REFERENCE_USES_EXTERNAL_EMITTANCE: u32 = 0x0056_94c0;
const REMOVE_SETTING: u32 = HIT_SETTING_REMOVE;
const RENDERED_TEXTURE_CREATE: u32 = 0x00a7_fc00;
const RENDERER_CAN_CREATE_MASK: u32 = 0x004b_c3f0;
const RENDERER_GLOBAL: u32 = 0x0043_c4b0;
const RENDERER_LOCK: u32 = 0x004a_0370;
const RENDERER_UNLOCK: u32 = 0x004a_03c0;
const RETURNS_FALSE: u32 = 0x00ff_0003;
const RETURNS_TRUE: u32 = 0x00ff_0002;
const ROOM_TEST_INTERSECTION: u32 = 0x00c3_4890;
const ROTATION_THRESHOLD: u32 = 0x0103_0f40;
const RTTI_CELL: u32 = 0x0118_3fb4;
const RTTI_FORM_FILTER_TO: u32 = 0x0118_6530;
const RTTI_WORLD_SPACE: u32 = 0x0118_3fd0;
const SAVE_GAME_FLAG: u32 = 0x0047_c850;
const SAVE_GAME_POINTER: u32 = 0x011d_e45c;
const SAY_SLOT_AFTER: u32 = 0x00ff_0205;
const SAY_SLOT_D0: u32 = 0x00ff_0201;
const SAY_SLOT_INTERRUPT: u32 = 0x00ff_0209;
const SAY_SLOT_LINE: u32 = 0x00ff_0207;
const SAY_SLOT_MODEL: u32 = 0x00ff_0208;
const SAY_SLOT_OWNER_MODEL: u32 = 0x00ff_020b;
const SAY_SLOT_POSITION: u32 = 0x00ff_0206;
const SAY_SLOT_PREDICATE: u32 = 0x00ff_020a;
const SAY_SLOT_RESPONSE: u32 = 0x00ff_0204;
const SAY_SLOT_START: u32 = 0x00ff_0203;
const SCRAP_MAP_CONSTRUCT: u32 = 0x0055_95e0;
const SCRAP_MAP_RELEASE: u32 = 0x0055_96e0;
const SEEN_RADIUS: u32 = 0x013e_3000;
const SETTING_FIRST_CHAR: u32 = 0x0045_4af0;
const SETTING_FLOAT_VALUE: u32 = 0x0040_3e20;
const SETTING_TEXT: u32 = 0x0040_8d60;
const SET_ALPHA: u32 = 0x0045_0f90;
const SET_BYTE_8: u32 = 0x0093_7090;
const SET_FLAG_BYTE_81: u32 = 0x0089_8280;
const SET_LOCATION_ON_REFERENCE: u32 = 0x0057_5830;
const SET_OBJECT_REFERENCE: u32 = 0x0057_5690;
const SET_PROCESS: u32 = 0x0040_7800;
const SET_PROPERTY_FADE_ALPHA: u32 = 0x00b6_bb30;
const SET_REF_PERSISTS: u32 = 0x0056_5480;
const SET_ROTATION_4396B0: u32 = 0x0043_96b0;
const SET_SOURCE_REFERENCE: u32 = 0x004f_bf00;
const SHADER_PROPERTY_SET_FLAG: u32 = 0x0044_1130;
const SHADE_BASE: u32 = 0x0101_e568;
const SHADE_FALLOFF: u32 = 0x0101_2638;
const SHADOW_SCENE_NODE_GETTER: u32 = 0x0045_0b80;
const SHADOW_SCENE_NODE_UPDATE_LIGHTING: u32 = 0x00b5_d9f0;
const SIMPLE_ARRAY_APPEND: u32 = 0x0043_8610;
const SIMPLE_ARRAY_AT: u32 = 0x006a_7ad0;
const SIMPLE_ARRAY_REMOVE_AT: u32 = 0x009a_4320;
const SIMPLE_ARRAY_SIZE: u32 = 0x0044_ddc0;
const SIMPLE_LIST_ADD_HEAD: u32 = 0x005a_e3d0;
const SIMPLE_LIST_CLEAR: u32 = 0x0047_0470;
const SIMPLE_LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const SIMPLE_LIST_DELETE: u32 = 0x0047_02f0;
const SIMPLE_LIST_DESTRUCT: u32 = 0x0046_ffb0;
const SIMPLE_LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
const SLOT_AS_FORM: u32 = 0x94;
const SLOT_AT_AC_GET: u32 = 0x0066_29f0;
const SLOT_COPY_CONSTRUCT: u32 = 0x0055_9a40;
const SLOT_NAME: u32 = 0x130;
const SLOT_TARGET: u32 = 0x7000_0000;
const SLOT_TARGET_PREPARE: u32 = 0xbc;
const SMALLEST_NORMAL_FLOAT: u32 = 0x0102_efc4;
const SOUND_HANDLE_ASSIGN: u32 = 0x0041_8900;
const SOUND_HANDLE_CONSTRUCT: u32 = 0x0041_a250;
const SPARE_SLOT: u32 = 0x00ff_0101;
const SPHERE_POINTS: u32 = 0x0118_7ac8;
const SPHERE_VTABLE: u32 = 0x0101_ea64;
const SPRINTF: u32 = 0x00ec_623a;
const SQUARE_ROOT: u32 = 0x0040_19b0;
const STATE_6_ADD_REFERENCE: u32 = 0x0052_6f20;
const STATE_6_OBJECT_POINTER: u32 = 0x011c_95c8;
const STATE_6_REMOVE_REFERENCE: u32 = 0x0052_70b0;
const STILL_THRESHOLD: u32 = 0x0101_7d00;
const STRING_GET_TEXT: u32 = 0x0040_8da0;
const STRNCMP: u32 = 0x00ec_8a19;
const SURFACE_OWNER_SLOT_SURFACE: u32 = 0x9c;
const SURFACE_SLOT_LOCK_RECT: u32 = 0x4c;
const SWAP_FLAG: u32 = 0x0046_23f0;
const TARGET_PREPARE: u32 = 0x0070_0003;
const TASK_QUEUE_GETTER: u32 = 0x0045_37b0;
const TASK_QUEUE_SET_3D_NULL: u32 = 0x0087_b400;
const TERRAIN_MANAGER_HIDE_TREE: u32 = 0x006f_cfa0;
const TERRAIN_MANAGER_SET_FLAG_28: u32 = 0x0092_9260;
const TEST_VTABLE: u32 = 0x0130_0000;
const TES_GET_CELL_PRIORITY: u32 = 0x0045_8be0;
const TES_IS_CELL_LOADED: u32 = 0x0045_11e0;
const TES_POINTER: u32 = 0x011d_ea10;
const THREE_HALF_PI: u32 = 0x0103_0f30;
const TREE_MANAGER_REFRESH: u32 = 0x0066_5610;
const TREE_UPDATE_FLAG: u32 = 0x0045_2480;
const TRI_STRIPS_CONSTRUCT: u32 = 0x00a7_1c40;
const TWO: u32 = 0x0101_62c0;
const TWO_PI: u32 = 0x0101_ff48;
const TYPE_BOUNDED_NODE: u32 = 0x0120_2e74;
const TYPE_BOUND_TARGET_A: u32 = 0x0118_85dc;
const TYPE_BOUND_TARGET_B: u32 = 0x0118_861c;
const UFLOAT8_TABLE: u32 = 0x010c_7948;
const VECTOR3_CONSTRUCT: u32 = 0x0041_6870;
const VECTOR_ADD: u32 = 0x0043_9e90;
const VECTOR_CONSTRUCTOR: u32 = 0x0040_1050;
const VECTOR_DIVIDE: u32 = 0x0053_d280;
const VECTOR_SUBTRACT: u32 = 0x0043_9ef0;
const VELOCITY_LIMIT: u32 = 0x0102_0998;
const VELOCITY_SCALE: u32 = 0x0102_90b0;
const VERTEX_COUNT: u32 = 0x004a_8ae0;
const VTABLE: u32 = 0x0600_0000;
const VTABLE_FORM_INSTANCE: u32 = 0x0300_0000;
const VTABLE_PLAIN_INSTANCE: u32 = 0x0300_1000;
const WATER_REMOVE_FROM_GROUP: u32 = 0x004e_5df0;
const WATER_SYSTEM_ADD_PLACEABLE_WATER: u32 = 0x004e_46b0;
const WORLD_SCALE: u32 = 0x0045_87d0;
const WORLD_SPACE_ADD_TO_PERSISTENT_REF_DATA: u32 = 0x0058_7d10;
const WORLD_SPACE_GET_CELL_FROM_COORD: u32 = 0x0058_75a0;
const WORLD_SPACE_GET_TERRAIN_MANAGER: u32 = 0x0058_6170;
const WORLD_SPACE_PERSISTENT_CELL: u32 = 0x005f_36f0;
const WORLD_SPACE_REMOVE_FROM_PERSISTENT_REF_DATA: u32 = 0x0058_7e40;
const ZERO: u32 = 0x0101_2060;
const ZERO_VECTOR: u32 = 0x011f_426c;
const ZONE_MAP_LOOKUP: u32 = 0x0085_3130;
const ZONE_MAP_NEXT: u32 = 0x006b_7f20;
const ZONE_MAP_SET_AT: u32 = 0x0084_4700;
const SCENE_CALLS: &[u32] = &[
    0x0062_b8d0,
    0x0062_c3c0,
    0x0043_8af0,
    0x00c4_f460,
    0x00c5_b140,
    0x00c5_aef0,
    FADE_NODE_SET_RANGE,
    FADE_NODE_CHECK_FADE_RADIUS,
    FADE_NODE_CONSTRUCT,
    NO_LIGHTING_PROPERTY_CONSTRUCT,
    0x0040_1000,
    0x0040_1030,
    0x0040_1050,
    0x0040_1170,
    0x0040_19b0,
    0x0040_36b0,
    0x0040_37b0,
    0x0040_37d0,
    0x0040_37f0,
    0x0040_3e20,
    0x0040_5430,
    0x0040_6d00,
    0x0040_6d30,
    0x0040_6d90,
    0x0040_77c0,
    0x0040_7800,
    0x0040_7840,
    0x0040_8840,
    0x0040_8d60,
    0x0040_8da0,
    0x0040_ec80,
    0x0040_ecb0,
    0x0040_f700,
    0x0040_ff60,
    0x0041_0020,
    0x0041_0140,
    0x0041_0220,
    0x0041_0360,
    0x0041_21b0,
    0x0041_2380,
    0x0041_3f40,
    0x0041_3fc0,
    0x0041_6870,
    0x0041_69f0,
    0x0041_6a30,
    0x0041_6a70,
    0x0041_8520,
    0x0041_8550,
    0x0041_8770,
    0x0041_8890,
    0x0041_8900,
    0x0041_9ad0,
    0x0041_a250,
    0x0041_a800,
    0x0041_aed0,
    0x0041_c580,
    0x0041_d390,
    0x0041_fbe0,
    0x0042_0100,
    0x0042_0410,
    0x0042_0810,
    0x0042_08b0,
    0x0042_0ba0,
    0x0042_0dd0,
    0x0042_0e00,
    0x0042_0ed0,
    0x0042_0f00,
    0x0042_1400,
    0x0042_1e10,
    0x0042_2020,
    0x0042_2120,
    0x0042_2150,
    0x0042_26e0,
    0x0042_5fd0,
    0x0042_ce10,
    0x0042_f1d0,
    0x0043_0830,
    0x0043_6aa0,
    0x0043_7b90,
    0x0043_7c10,
    0x0043_8170,
    0x0043_81b0,
    0x0043_83e0,
    0x0043_88a0,
    0x0043_9090,
    0x0043_9180,
    0x0043_91c0,
    0x0043_9410,
    0x0043_9680,
    0x0043_96b0,
    0x0043_9920,
    0x0043_a2b0,
    0x0043_b1b0,
    0x0043_b230,
    0x0043_b300,
    0x0043_b480,
    0x0043_b4a0,
    0x0043_b5d0,
    0x0043_b610,
    0x0043_c4b0,
    0x0043_d410,
    0x0043_d450,
    0x0043_d4d0,
    0x0043_fa80,
    0x0043_fcd0,
    0x0044_0460,
    0x0044_0d80,
    0x0044_0da0,
    0x0044_1110,
    0x0044_4850,
    0x0044_4ed0,
    0x0044_8a20,
    0x0044_8a80,
    0x0044_8bf0,
    0x0044_ddc0,
    0x0045_0b80,
    0x0045_0f90,
    0x0045_0ff0,
    0x0045_11e0,
    0x0045_16b0,
    0x0045_18e0,
    0x0045_23c0,
    0x0045_23e0,
    0x0045_2440,
    0x0045_2480,
    0x0045_2dc0,
    0x0045_3470,
    0x0045_37b0,
    0x0045_3860,
    0x0045_3a70,
    0x0045_43c0,
    0x0045_4af0,
    0x0045_6610,
    0x0045_6fc0,
    0x0045_8900,
    0x0045_8b20,
    0x0045_8be0,
    0x0045_a190,
    0x0045_bb20,
    0x0045_bb80,
    0x0045_c670,
    0x0045_cd60,
    0x0045_ce40,
    0x0045_ce80,
    0x0045_cec0,
    0x0046_0140,
    0x0046_10d0,
    0x0046_1130,
    0x0046_17e0,
    0x0046_1bc0,
    0x0046_1c20,
    0x0046_ffb0,
    0x0047_02f0,
    0x0047_0470,
    0x0047_6ab0,
    0x0047_6b70,
    0x0047_7ba0,
    0x0047_c850,
    0x0047_d740,
    0x0047_d7c0,
    0x0048_3710,
    0x0048_4a10,
    0x0048_4a70,
    0x0048_7f50,
    0x0048_af70,
    0x0048_cee0,
    0x0049_02f0,
    0x0049_97b0,
    0x0049_ed90,
    0x0049_ee60,
    0x004a_3760,
    0x004a_3c90,
    0x004a_51b0,
    0x004a_51d0,
    0x004a_5200,
    0x004a_61f0,
    0x004a_7290,
    0x004a_8a90,
    0x004a_8ae0,
    0x004a_ddc0,
    0x004a_e6a0,
    0x004b_0460,
    0x004b_3ae0,
    0x004b_9ba0,
    0x004d_52d0,
    0x004d_5850,
    0x004e_32c0,
    0x004e_5df0,
    0x004f_91b0,
    0x004f_9230,
    0x004f_b070,
    0x004f_bf00,
    0x004f_d3a0,
    0x004f_d3c0,
    0x004f_d3e0,
    0x0050_0940,
    0x0050_9420,
    0x0051_7690,
    0x0051_94d0,
    0x0051_9500,
    0x0052_6f20,
    0x0052_7080,
    0x0052_70b0,
    0x0052_9540,
    0x0052_9700,
    0x0052_9990,
    0x0052_9ea0,
    0x0052_a8b0,
    0x0052_a9b0,
    0x0053_a510,
    0x0054_1ac0,
    0x0054_1ae0,
    0x0054_43e0,
    0x0054_4c30,
    0x0054_4c60,
    0x0054_6930,
    0x0054_6a40,
    0x0054_6a90,
    0x0054_6c20,
    0x0054_6ca0,
    0x0054_6fb0,
    0x0054_79c0,
    0x0054_8210,
    0x0054_8230,
    0x0054_8700,
    0x0054_8720,
    0x0054_8880,
    0x0054_9580,
    0x0054_95a0,
    0x0054_95d0,
    0x0054_95f0,
    0x0054_9610,
    0x0054_9690,
    0x0054_96b0,
    0x0054_97a0,
    0x0054_acf0,
    0x0054_ca90,
    0x0054_cfd0,
    0x0054_d090,
    0x0054_ddd0,
    0x0055_0340,
    0x0055_16c0,
    0x0055_7aa0,
    0x0055_7d10,
    0x0055_9450,
    0x0056_0d80,
    0x0056_4c10,
    0x0056_4c60,
    0x0056_4e60,
    0x0056_4f00,
    0x0056_53d0,
    0x0056_5480,
    0x0056_5580,
    0x0056_56d0,
    0x0056_7790,
    0x0056_7960,
    0x0056_79f0,
    0x0056_7d20,
    0x0056_7dd0,
    0x0056_9160,
    0x0056_c7d0,
    0x0056_c7f0,
    0x0056_c880,
    0x0056_c8f0,
    0x0056_eab0,
    0x0056_f140,
    0x0056_f930,
    0x0056_fa00,
    0x0057_0ea0,
    0x0057_2160,
    0x0057_28c0,
    0x0057_29e0,
    0x0057_3ed0,
    0x0057_5690,
    0x0057_5700,
    0x0057_6660,
    0x0057_6d30,
    0x0057_6d50,
    0x0057_7070,
    0x0057_7190,
    0x0057_7c40,
    0x0057_7e20,
    0x0057_8060,
    0x0057_8170,
    0x0057_8250,
    0x0057_8300,
    0x0057_8400,
    0x0057_84f0,
    0x0057_85e0,
    0x0057_8770,
    0x0057_90b0,
    0x0057_90d0,
    0x0057_90f0,
    0x0057_a3c0,
    0x0057_a410,
    0x0057_a870,
    0x0057_a960,
    0x0057_ace0,
    0x0057_ad20,
    0x0057_b1d0,
    0x0057_b700,
    0x0057_bd10,
    0x0057_bd40,
    0x0057_bd60,
    0x0057_bd80,
    0x0057_c2a0,
    0x0057_c370,
    0x0057_cbe0,
    0x0058_6170,
    0x0059_e300,
    0x005a_8060,
    0x005a_c750,
    0x005b_5e40,
    0x005d_43c0,
    0x005e_39b0,
    0x005e_3fa0,
    0x005f_36f0,
    0x005f_65d0,
    0x0061_f150,
    0x0062_0130,
    0x0062_08d0,
    0x0062_0b80,
    0x0063_1620,
    0x0063_3c90,
    0x0063_c8a0,
    0x0063_f7b0,
    0x0066_29f0,
    0x0066_5610,
    0x0066_b0d0,
    0x0068_15c0,
    0x006a_1b60,
    0x006a_7ad0,
    0x006a_9540,
    0x006a_b360,
    0x006b_7f20,
    0x006e_5cc0,
    0x006e_cd40,
    0x006f_a820,
    0x006f_cfa0,
    0x0070_3150,
    0x0070_5210,
    0x0070_5b10,
    0x0070_5e80,
    0x0070_ec90,
    0x0072_6070,
    0x007a_f430,
    0x007b_3fa0,
    0x0082_56d0,
    0x0083_25b0,
    0x0083_c7b0,
    0x0083_c820,
    0x0083_c850,
    0x0084_4700,
    0x0084_d030,
    0x0084_e3a0,
    0x0085_3130,
    0x0086_a830,
    0x0087_b400,
    0x0088_1680,
    0x0088_5a30,
    0x0089_8280,
    0x008a_e640,
    0x008b_8e90,
    0x008c_1bc0,
    0x008c_7aa0,
    0x008c_dd90,
    0x008d_01e0,
    0x008d_6f30,
    0x008d_8520,
    0x0091_85e0,
    0x0092_9260,
    0x0093_06d0,
    0x0093_5ae0,
    0x0093_7090,
    0x0094_4460,
    0x0094_df60,
    0x0095_0bb0,
    0x0096_04f0,
    0x0096_11e0,
    0x0096_a2d0,
    0x0096_d450,
    0x0096_e570,
    0x0096_e870,
    0x0097_07f0,
    0x009a_4320,
    0x009d_9f20,
    0x009d_9f40,
    0x009e_e040,
    0x00a5_9c60,
    0x00a5_9d30,
    0x00a5_a040,
    0x00a5_bdd0,
    0x00a6_7090,
    0x00aa_13e0,
    0x00ad_73b0,
    0x00ad_7480,
    0x00ad_7620,
    0x00ad_8570,
    0x00b5_d9f0,
    0x00c3_6310,
    0x00ec_43fb,
    0x00ec_4835,
    0x00ec_623a,
    0x00ec_62c0,
    0x00ec_7595,
    0x00ec_75b1,
    0x00ec_8a19,
    0x00a6_9e00,
    0x00a6_aa40,
];

fn position_words(e: &mut Engine, position: u32) -> [u32; 3] {
    [
        e.mem.u32(position),
        e.mem.u32(position + 4),
        e.mem.u32(position + 8),
    ]
}
type Call = (u32, Vec<u32>);
type Calls = Rc<RefCell<Vec<Vec<u32>>>>;
type CellLog = Vec<(u32, Vec<u32>)>;
type Log = Vec<(u32, Vec<u32>)>;
type Masks = Rc<RefCell<HashMap<u32, (u32, u32)>>>;
type Seen = std::rc::Rc<std::cell::RefCell<Vec<(u32, u32, [u32; 3])>>>;
struct Scene {
    node: u32,
    owner: u32,
    refr: u32,
    cell: u32,
}
struct SpeechWorld {
    this: u32,
    out: u32,
}
struct BoundCase {
    node: u32,
    owner: u32,
}
struct BoxCase {
    this: u32,
}
struct World {
    cell: Ptr<TESObjectCELL>,
    tes: u32,
    player: u32,
    handler: u32,
    save: u32,
    nodes: Vec<u32>,
}
struct Rooms {
    entries: Vec<(u32, u32)>,
    visited: Vec<u32>,
}
fn filled(e: &mut Engine, words: u32, value: u32) -> u32 {
    let block = e.mem.alloc(words * 4);
    for i in 0..words {
        e.mem.set_u32(block + 4 * i, value);
    }
    block
}

fn set_player_process(e: &mut Engine, kind: Option<u32>) {
    let player = e.mem.alloc(0x80);
    e.mem.set_u32(PLAYER, player);
    if let Some(kind) = kind {
        let process = e.mem.alloc(0x40);
        e.mem.set_u32(process + 0x28, kind);
        e.mem.set_u32(player + 0x68, process);
    }
}

fn session_engine(e: &mut Engine) {
    extra_engine(e);
    e.register_double(SOUND_HANDLE_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], 0xffff_ffff);
        e.mem.set_u8(a[0] + 4, 0);
        e.mem.set_u32(a[0] + 8, 0);
        extra_ret(a[0])
    });
    e.register_double(SOUND_HANDLE_ASSIGN, |e, a| {
        let id = e.mem.u32(a[1]);
        let assume = e.mem.u8(a[1] + 4);
        let state = e.mem.u32(a[1] + 8);
        e.mem.set_u32(a[0], id);
        e.mem.set_u8(a[0] + 4, assume);
        e.mem.set_u32(a[0] + 8, state);
        extra_ret(a[0])
    });
    e.register_double(EXTRA_SOUND_HANDLE_DESTRUCT, |_, _| Ret::default());
    e.register_double(BOUND_CENTER_ADDRESS, |_, a| extra_ret(a[0]));
    e.register_double(LIST_NODE_NEXT, |e, a| extra_ret(e.mem.u32(a[0] + 4)));
    e.register_double(SIMPLE_LIST_CONSTRUCT, |_, a| extra_ret(a[0]));
    e.register_double(MOBILE_OBJECT_CONSTRUCT, |_, a| extra_ret(a[0]));
    e.register_double(SIMPLE_LIST_ADD_HEAD, |e, a| {
        let item = e.mem.u32(a[1]);
        let mut node = a[0];
        if e.mem.u32(node) == 0 {
            e.mem.set_u32(node, item);
            return Ret::default();
        }
        while e.mem.u32(node + 4) != 0 {
            node = e.mem.u32(node + 4);
        }
        let fresh = e.mem.alloc(8);
        e.mem.set_u32(fresh, item);
        e.mem.set_u32(node + 4, fresh);
        Ret::default()
    });
}

fn extra_engine(e: &mut Engine) {
    e.register_double(OPERATOR_DELETE, |e, a| {
        e.mem.free(a[0]);
        Ret::default()
    });
    e.register_double(BS_EXTRA_DATA_CONSTRUCT, |e, a| {
        e.mem.set_u8(a[0] + 4, a[1] as u8);
        extra_ret(a[0])
    });
    e.register_double(BS_EXTRA_DATA_DESTRUCT, |_, _| Ret::default());
    e.register_double(EXTRA_DYNAMIC_CAST, |_, a| extra_ret(a[0]));
    for noop in [
        EXTRA_NI_POINTER_CONSTRUCT,
        EXTRA_NI_POINTER_ASSIGN,
        EXTRA_NI_POINTER_DESTRUCT,
        SIMPLE_LIST_CONSTRUCT,
        SIMPLE_LIST_CLEAR,
        SIMPLE_LIST_DESTRUCT,
        HITS_ARRAY_CONSTRUCT,
        HITS_ARRAY_DESTRUCT,
        EXTRA_SAVED_ANIMATION_DESTRUCT,
        EXTRA_SAVED_HAVOK_DATA_DESTRUCT,
        EXTRA_REFRACTION_PROPERTY_DESTRUCT,
        EXTRA_SOUND_HANDLE_DESTRUCT,
    ] {
        e.register_double(noop, |_, _| Ret::default());
    }
    for page in [0x011c_d000, 0x011f_1000] {
        e.map(page, 0x1000);
    }
}

fn extra_ret(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn cell_start_log(e: &mut Engine) {
    e.call_log = Some(vec![]);
}

fn set_list(e: &mut Engine, items: &[u32]) {
    let mut node = e.mem.u32(LIST_OWNER) + 0x6c;
    for (index, item) in items.iter().enumerate() {
        if index > 0 {
            let fresh = e.mem.alloc(8);
            e.mem.set_u32(node + 4, fresh);
            node = fresh;
        }
        e.mem.set_u32(node, *item);
    }
}

fn room_world(e: &mut Engine) -> (World, Calls, Rc<RefCell<Rooms>>, u32) {
    let (w, attaches) = scene_world(e);
    let rooms = Rc::new(RefCell::new(Rooms {
        entries: vec![],
        visited: vec![],
    }));
    let table = rooms.clone();
    e.register_double(MAP_GET_AT, move |e, a| {
        if let Some((_, room)) = table.borrow().entries.iter().find(|(k, _)| *k == a[1]) {
            e.mem.set_u32(a[2], *room);
        }
        Ret::default()
    });
    let table = rooms.clone();
    e.register_double(MAP_FIRST_POSITION, move |_, _| {
        u32::from(!table.borrow().entries.is_empty()).into_ret()
    });
    let table = rooms.clone();
    e.register_double(MAP_GET_NEXT, move |e, a| {
        let entries = &table.borrow().entries;
        let index = e.mem.u32(a[1]) as usize - 1;
        e.mem.set_u32(a[2], entries[index].0);
        e.mem.set_u32(a[3], entries[index].1);
        let next = if index + 1 < entries.len() {
            index + 2
        } else {
            0
        };
        e.mem.set_u32(a[1], next as u32);
        Ret::default()
    });
    cell_quiet(e, &[SCRAP_MAP_CONSTRUCT, SCRAP_MAP_RELEASE]);
    let table = rooms.clone();
    e.register_double(FACTION_MAP_SET_AT, move |_, a| {
        table.borrow_mut().visited.push(a[1]);
        Ret::default()
    });
    let table = rooms.clone();
    e.register_double(FACTION_MAP_LOOKUP, move |_, a| {
        u32::from(table.borrow().visited.contains(&a[1])).into_ret()
    });

    let graph = cell_object(e);
    cell_returns(e, CELL_PORTAL_GRAPH, graph);
    cell_returns(e, CELL_PORTAL_GRAPH_CREATE, graph);
    e.register_double(PORTAL_GRAPH_LIST, |_, a| (a[0] + 0x14).into_ret());
    e.register_double(LIST_COUNT_IS_ZERO, |e, a| {
        u32::from(e.mem.u32(a[0] + 8) == 0).into_ret()
    });
    e.register_double(ADDRESS_PLUS_B4, |_, a| (a[0] + 0xb4).into_ret());
    e.register_double(SIMPLE_ARRAY_SIZE, |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register_double(CHILD_ARRAY_NEXT, |e, a| {
        let node = e.mem.u32(a[1]);
        let next = e.mem.u32(node + 4);
        e.mem.set_u32(a[1], next);
        node.into_ret()
    });
    e.register_double(ITEM_SLOT_GET, |e, a| e.mem.u32(a[0] + 0x30).into_ret());
    e.register_double(ROOM_TEST_INTERSECTION, |e, a| {
        e.mem.u32(a[0] + 0x20).into_ret()
    });
    e.register_double(NODE_GET_WORLD_BOUND, |_, a| (a[0] + 0x100).into_ret());
    e.register_double(BOUND_CENTER_ADDRESS, |_, a| a[0].into_ret());
    cell_returns(e, EXTRA_LIST_GET_OCCLUSION_PLANE, 0);
    cell_returns(e, REFERENCE_NOTE_ROOM, 0);
    cell_returns(e, EXTRA_LIST_GET_LINK_LIST, 0);
    cell_returns(e, EXTRA_LIST_GET_LINKED_KEY, 0);
    cell_quiet(
        e,
        &[
            PORTAL_GRAPH_ADD_NODE,
            PORTAL_GRAPH_REMOVE_NODE,
            PORTAL_GRAPH_ADD_PLANE,
        ],
    );
    (w, attaches, rooms, graph)
}

fn scene_world(e: &mut Engine) -> (World, Calls) {
    let (w, attaches) = attach_world(e);
    e.register_double(NODE_ALLOCATE, |e, _| cell_object(e).into_ret());
    (w, attaches)
}

fn attach_world(e: &mut Engine) -> (World, Calls) {
    let w = cell_world(e);
    for node in w.nodes.clone() {
        answer(e, node, 0x14, 1);
    }
    let attaches = cell_record(e, fake(0xdc), 0);
    for (address, mask) in [
        (FLAG_A8_8, 8u32),
        (FLAG_A8_40, 0x40),
        (FLAG_A8_80, 0x80),
        (FLAG_A8_100, 0x100),
    ] {
        e.register_double(address, move |e, a| {
            u32::from(e.mem.u32(a[0] + 0xa8) & mask != 0).into_ret()
        });
    }
    e.register_double(MASK_TEST, |e, a| (e.mem.u32(a[0] + 0xc) & a[1]).into_ret());
    cell_returns(e, OBJECT_GET_EXTRA_DATA, 0);
    cell_returns(e, EXTRA_DATA_KEY, 0x77);
    cell_returns(e, HAS_TIME_CONTROLLERS, 0);
    cell_returns(e, CELL_WATER_OBJECT, 0);
    cell_returns(e, GET_WATER_SYSTEM, 0x8000);
    cell_returns(e, EXTRA_LIST_GET_ROOM_KEY, 0);
    (w, attaches)
}

fn cell_returns(e: &mut Engine, address: u32, value: u32) {
    e.register_double(address, move |_, _| value.into_ret());
}

fn fake(slot: u32) -> u32 {
    0x7000_0000 + slot
}

fn answer(e: &mut Engine, o: u32, slot: u32, value: u32) {
    e.mem.set_u32(o + ANSWERS + slot, value);
}

fn cell_record(e: &mut Engine, address: u32, result: u32) -> Rc<RefCell<Vec<Vec<u32>>>> {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let seen = calls.clone();
    e.register_double(address, move |_, a| {
        seen.borrow_mut().push(a.to_vec());
        result.into_ret()
    });
    calls
}

fn cell_world(e: &mut Engine) -> World {
    cell_engine(e);
    let tes = cell_object(e);
    let player = cell_object(e);
    let handler = cell_object(e);
    let save = cell_object(e);
    e.set_global(TES_POINTER, tes);
    e.set_global(PLAYER_POINTER, player);
    e.set_global(DATA_HANDLER_POINTER, handler);
    e.set_global(SAVE_GAME_POINTER, save);
    e.set_global(GAME_LOADER_POINTER, tes);
    let nodes: Vec<u32> = (0..10).map(|_| cell_object(e)).collect();
    let table = nodes.clone();
    e.register_double(CELL_CHILD_NODE, move |_, a| table[a[1] as usize].into_ret());
    cell_quiet(
        e,
        &[
            EXTRA_LIST_SET_PERSISTENT_CELL,
            WORLD_SPACE_ADD_TO_PERSISTENT_REF_DATA,
            CELL_REMOVE_REFERENCE,
            STATE_6_ADD_REFERENCE,
            CELL_ADD_SCRIPTED_REF,
            CELL_ADD_ACTIVATING_REF,
            MODEL_LOADER_QUEUE_REFERENCE,
            PROCESS_LISTS_ADD_ACTOR_TO_TEMP_CHANGE_LIST,
            QUEUED_ATTACH_MAP_REMOVE_AT,
            REFERENCE_ADD_LIGHT_TO_SCENE,
            TASK_QUEUE_SET_3D_NULL,
            TERRAIN_MANAGER_HIDE_TREE,
            TERRAIN_MANAGER_SET_FLAG_28,
            INCREMENT_FIELD_B8,
            SET_BYTE_8,
            DEBUG_PRINT,
            CELL_ADD_EMITTANCE_REF,
            CELL_ADD_WATER_REF,
            CELL_ADD_MULTI_BOUND_REF,
            WATER_SYSTEM_ADD_PLACEABLE_WATER,
            NODE_UPDATE_PROPERTIES,
            FADE_NODE_PREPARE,
            FADE_NODE_SET_KIND,
            FADE_NODE_SET_RANGE,
            FADE_NODE_SET_TREE_FLAG,
            FADE_NODE_CHECK_FADE_RADIUS,
            SET_PROPERTY_FADE_ALPHA,
            SHADOW_SCENE_NODE_UPDATE_LIGHTING,
            CELL_START_FADE_IN,
        ],
    );
    for (address, offset) in [
        (REFERENCE_HAS_VISIBLE_DISTANT, 0x180u32),
        (REFERENCE_IS_SCRIPTED, 0x184),
        (REFERENCE_IS_ACTIVATING_CHILDREN, 0x188),
        (REFERENCE_FADES_OUT, 0x18c),
        (REFERENCE_GET_WORLD_SPACE, 0x190),
        (REFERENCE_USES_EXTERNAL_EMITTANCE, 0x194),
        (TES_IS_CELL_LOADED, 0x180),
        (PLAYER_IS_SLEEPING_OR_RESTING, 0x180),
        (SAVE_GAME_FLAG, 0x180),
    ] {
        e.register_double(address, move |e, a| e.mem.u32(a[0] + offset).into_ret());
    }
    e.register_double(DATA_HANDLER_LOADING_FLAG, |e, a| {
        (e.mem.u8(a[0] + 0x61a) as u32).into_ret()
    });
    cell_returns(e, ATTACHES_ARE_QUEUED, 0);
    cell_returns(e, TES_GET_CELL_PRIORITY, 7);
    cell_returns(e, TASK_QUEUE_GETTER, 0x6000);
    cell_returns(e, WORLD_SPACE_GET_TERRAIN_MANAGER, 0x7000);
    cell_returns(e, GLOBAL_VIRTUAL_TEST, 0);
    cell_returns(e, EXTRA_LIST_GET_PRIMITIVE, 0);
    cell_returns(e, SETTING_FIRST_CHAR, 0);
    cell_returns(e, LOADING_MENU_VISIBLE, 0);
    cell_returns(e, GAME_LOADER_FLAG_244_2, 0);
    cell_returns(e, REFERENCE_GET_REF_PERSISTS, 0);
    cell_returns(e, REFERENCE_IS_AN_OWNER, 0);
    cell_returns(e, GLOBAL_SLOT_GET, 0x5000);
    cell_returns(e, SLOT_AT_AC_GET, 0x5100);
    cell_returns(e, SHADOW_SCENE_NODE_GETTER, 0x5200);
    e.register_double(LIST_CONTAINS, |e, a| {
        let mut node = a[0];
        let item = e.mem.u32(a[1]);
        while node != 0 {
            if e.mem.u32(node) == item {
                return 1u32.into_ret();
            }
            node = e.mem.u32(node + 4);
        }
        0u32.into_ret()
    });
    let c = cell(e);
    World {
        cell: c,
        tes,
        player,
        handler,
        save,
        nodes,
    }
}

fn cell_object(e: &mut Engine) -> u32 {
    let o = e.mem.alloc(OBJECT_SIZE);
    e.mem.set_u32(o, TEST_VTABLE);
    o
}

fn cell_engine(e: &mut Engine) {
    for page in [
        0x0101_6000,
        0x0101_2000,
        0x0101_7000,
        0x0101_e000,
        0x0102_4000,
        0x0102_e000,
        0x0118_b000,
        0x011a_b000,
        0x011c_3000,
        0x011c_7000,
        0x011c_9000,
        0x011c_a000,
        0x011d_d000,
        0x011d_e000,
        0x011f_4000,
        0x0120_2000,
    ] {
        e.map(page, 0x1000);
    }
    let slots: Vec<u32> = (0..=LAST_SLOT / 4).map(|i| fake(4 * i)).collect();
    e.put_vtable(TEST_VTABLE, &slots);
    for slot in (0..=LAST_SLOT).step_by(4) {
        e.register_double(fake(slot), move |e, a| {
            e.mem.u32(a[0] + ANSWERS + slot).into_ret()
        });
    }
    e.register_double(CELL_EXTRA_DATA_LIST, |_, a| (a[0] + 0x28).into_ret());
    e.register_double(REFERENCE_EXTRA_DATA_LIST, |_, a| (a[0] + 0x44).into_ret());
    e.register_double(CELL_IS_INTERIOR, |e, a| {
        u32::from(e.mem.u8(a[0] + 0x24) & 1 != 0).into_ret()
    });
    e.register_double(CELL_GET_WORLD_SPACE, |e, a| {
        if e.mem.u8(a[0] + 0x24) & 1 != 0 {
            0u32.into_ret()
        } else {
            e.mem.u32(a[0] + 0xc0).into_ret()
        }
    });
    e.register_double(CELL_FLAG_80, |e, a| {
        u32::from(e.mem.u8(a[0] + 0x24) & 0x80 != 0).into_ret()
    });
    e.register_double(CELL_FLAG_2, |e, a| {
        u32::from(e.mem.u8(a[0] + 0x24) & 2 != 0).into_ret()
    });
    e.register_double(CELL_PERSISTENT_FLAG, |e, a| {
        u32::from(e.mem.u32(a[0] + 8) & 0x400 != 0).into_ret()
    });
    e.register_double(CELL_STATE, |e, a| (e.mem.u8(a[0] + 0x26) as u32).into_ret());
    e.register_double(CELL_STATE_IS_6, |e, a| {
        u32::from(e.mem.u8(a[0] + 0x26) == 6).into_ret()
    });
    e.register_double(CELL_STATE_IS_5, |e, a| {
        u32::from(e.mem.u8(a[0] + 0x26) == 5).into_ret()
    });
    e.register_double(CELL_REFERENCE_LIST, |_, a| (a[0] + 0xac).into_ret());
    e.register_double(REFERENCE_GET_BASE_FORM, |e, a| {
        e.mem.u32(a[0] + 0x20).into_ret()
    });
    e.register_double(CELL_FORM_TYPE, |e, a| {
        (e.mem.u8(a[0] + 4) as u32).into_ret()
    });
    e.register_double(GET_FIELD_0C, |e, a| e.mem.u32(a[0] + 0xc).into_ret());
    flag_test(e, FORM_FLAG_800, 0x800);
    flag_test(e, FORM_FLAG_20, 0x20);
    flag_test(e, FORM_FLAG_820, 0x820);
    flag_test(e, FORM_FLAG_4000, 0x4000);
    flag_test(e, FORM_FLAG_20000000, 0x2000_0000);
    flag_test(e, FORM_FLAG_800000, 0x80_0000);
    flag_test(e, FORM_FLAG_8, 0x8);
    e.register_double(GET_FIELD_18, |e, a| e.mem.u32(a[0] + 0x18).into_ret());
    e.register_double(EXTRA_GET_PARENT_CELL, |e, a| {
        e.mem.u32(a[0] + 0x40).into_ret()
    });
    e.register_double(REFERENCE_GET_3D, |e, a| e.mem.u32(a[0] + 0x64).into_ret());
    e.register_double(NI_POINTER_GET, |e, a| e.mem.u32(a[0]).into_ret());
    e.register_double(EXTRA_NI_POINTER_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    e.register_double(EXTRA_NI_POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    e.register_double(SLOT_COPY_CONSTRUCT, |e, a| {
        let value = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], value);
        a[0].into_ret()
    });
    cell_quiet(
        e,
        &[EXTRA_NI_POINTER_DESTRUCT, CELL_LOCK_ENTER, CELL_LOCK_LEAVE],
    );

    e.register_double(LIST_IS_END, |e, a| {
        u32::from(e.mem.u32(a[0]) == 0 && e.mem.u32(a[0] + 4) == 0).into_ret()
    });
    e.register_double(BOUND_CENTER_ADDRESS, |_, a| a[0].into_ret());
    e.register_double(LIST_NODE_NEXT, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(SIMPLE_LIST_ADD_HEAD, |e, a| {
        let item = e.mem.u32(a[1]);
        if item != 0 {
            if e.mem.u32(a[0]) != 0 {
                let node = e.mem.alloc(8);
                let head_item = e.mem.u32(a[0]);
                let head_next = e.mem.u32(a[0] + 4);
                e.mem.set_u32(node, head_item);
                e.mem.set_u32(node + 4, head_next);
                e.mem.set_u32(a[0] + 4, node);
            }
            e.mem.set_u32(a[0], item);
        }
        Ret::default()
    });
    e.register_double(SIMPLE_LIST_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, 0);
        a[0].into_ret()
    });
    cell_quiet(e, &[SIMPLE_LIST_CLEAR, SIMPLE_LIST_DESTRUCT]);
    e.register_double(EXTRA_DYNAMIC_CAST, |_, a| a[0].into_ret());
    e.register_double(EXTRA_OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(OPERATOR_DELETE, |e, a| {
        e.mem.free(a[0]);
        Ret::default()
    });
    e.register_double(NODE_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
}

fn flag_test(e: &mut Engine, address: u32, mask: u32) {
    e.register_double(address, move |e, a| {
        u32::from(e.mem.u32(a[0] + 8) & mask != 0).into_ret()
    });
}

fn cell_quiet(e: &mut Engine, addresses: &[u32]) {
    for address in addresses {
        e.register_double(*address, |_, _| Ret::default());
    }
}

fn cell(e: &mut Engine) -> Ptr<TESObjectCELL> {
    Ptr::new(cell_object(e))
}

fn take_log(e: &mut Engine) -> Log {
    e.call_log.take().expect("log started")
}

fn effects_calls_to(calls: &[Call], address: u32) -> Vec<Vec<u32>> {
    calls
        .iter()
        .filter(|(callee, _)| *callee == address)
        .map(|(_, words)| words.clone())
        .collect()
}

fn scene(e: &mut Engine) -> Scene {
    e.register_double(CRT_FINITE, |_, a| double_of(a).is_finite().into_ret());
    e.register_double(CRT_ISNAN, |_, a| double_of(a).is_nan().into_ret());

    e.register_double(0x0044_ddc0, |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register_double(0x0046_1130, |_, a| (a[0] + 0x68).into_ret());
    e.register_double(0x0045_bb80, |_, a| (a[0] + 0x8c).into_ret());
    e.register_double(0x0068_15c0, |_, a| a[0].into_ret());
    stub(
        e,
        &[
            0x0062_c3c0,
            0x0044_0460,
            0x0043_fa80,
            0x00c6_bd00,
            0x0043_d410,
            0x00a5_9c60,
            0x0057_3ed0,
            0x005b_5e40,
            0x0057_5830,
            SWAP_FLAG,
            0x0048_4a70,
            0x0057_29e0,
            0x00b5_d9f0,
            0x0054_cfd0,
            0x0057_3800,
            0x0054_96b0,
            0x0054_abd0,
            0x008a_e640,
            0x00a5_92c0,
            0x0057_5700,
            0x00c6_9ee0,
            0x009e_e040,
            0x0046_17e0,
            0x006f_a820,
            0x008c_7aa0,
            0x0054_97a0,
        ],
    );
    returns(e, 0x0045_0b80, 0x00a0_0000);

    returns(e, 0x0042_5fd0, 0);
    returns(e, 0x0054_6fb0, 0);
    returns(e, 0x005f_36f0, 1);
    e.mem.set_f64(GROUND_MARGIN, 128.0);
    e.mem.set_f64(VELOCITY_SCALE, 0.25);
    e.mem.set_f64(VELOCITY_LIMIT, 5.0);

    e.register_double(0x00ff_0080, |e, a| {
        for i in 0..3 {
            let v = e.mem.u32(a[0] + 0x90 + 4 * i);
            e.mem.set_u32(a[1] + 4 * i, v);
        }
        a[1].into_ret()
    });
    e.register_double(0x00ff_0081, |_, a| (a[0] + 0x90).into_ret());
    e.register_double(0x00ff_0082, |e, a| e.mem.u32(a[0] + 0x98).into_ret());
    let model = node(e, &[]);
    let get_model = 0x00ff_0083;
    returns(e, get_model, model);
    let refr = object_with(
        e,
        0x100,
        &[
            (0x100, RETURNS_FALSE),
            (0x1d0, get_model),
            (0x170, 0x00ff_0080),
            (0x1f4, 0x00ff_0081),
            (0x48, 0x00ff_0090),
            (0x130, 0x00ff_0091),
            (0x174, 0x00ff_0092),
        ],
    );
    stub(e, &[0x00ff_0090, 0x00ff_0091, 0x00ff_0092]);
    let base = form(e, 0x30, 0);
    e.mem.set_u32(refr + 0x20, base);
    let cell = e.mem.alloc(0x40);
    e.mem.set_u32(refr + 0x40, cell);
    let owner = e.mem.alloc(0x100);
    let node_object = object_with(e, 0x40, &[(0xb0, 0x00ff_0093)]);
    stub(e, &[0x00ff_0093]);
    e.mem.set_u32(node_object + 8, owner);
    returns(e, 0x0056_f930, refr);

    e.mem.set_f32(owner + 0x8c + 8, 50.0);
    e.mem.set_f32(refr + 0x90 + 8, 60.0);
    Scene {
        node: node_object,
        owner,
        refr,
        cell,
    }
}

fn double_of(a: &[u32]) -> f64 {
    f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32)
}

fn node(e: &mut Engine, children: &[u32]) -> u32 {
    let node = object_with(e, 0x80, &[(0x0c, AS_NODE_SELF)]);
    e.mem.set_u32(node + 0x20, children.len() as u32);
    for (i, child) in children.iter().enumerate() {
        e.mem.set_u32(node + 0x24 + 4 * i as u32, *child);
    }
    node
}

fn object_with(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
    let object = e.mem.alloc(size);
    let vtable = e.mem.alloc(0x400);
    for (offset, target) in slots {
        e.mem.set_u32(vtable + offset, *target);
    }
    e.mem.set_u32(object, vtable);
    object
}

fn stub(e: &mut Engine, addrs: &[u32]) {
    for addr in addrs {
        e.register_double(*addr, |_, _| Ret::default());
    }
}

fn returns(e: &mut Engine, addr: u32, value: u32) {
    e.register_double(addr, move |_, _| Ret {
        eax: value,
        ..Ret::default()
    });
}

fn form(e: &mut Engine, kind: u8, flags: u32) -> u32 {
    let form = e.mem.alloc(0x100);
    e.mem.set_u8(form + 4, kind);
    e.mem.set_u32(form + 8, flags);
    form
}

fn faction_changes_with(e: &mut Engine, list: u32) -> u32 {
    let this = dirty_object(e, 0x10);
    e.mem.set_u32(this + 0xc, list);
    this
}

fn dirty_object(e: &mut Engine, size: u32) -> u32 {
    let object = e.mem.alloc(size);
    e.mem.set_u32(object, 0xdead_0001);
    e.mem.set_u32(object + 0xc, 0xdead_0002);
    object
}

fn object(e: &mut Engine, size: u32) -> u32 {
    let object = e.mem.alloc(size);
    e.mem.set_u32(object, VTABLE);
    object
}

fn hits_engine(e: &mut Engine, clock: f32, add_setting: f32, remove_setting: f32) {
    extra_engine(e);
    e.register_double(SIMPLE_ARRAY_SIZE, |e, a| extra_ret(e.mem.u32(a[0] + 8)));
    e.register_double(SIMPLE_ARRAY_AT, |e, a| {
        extra_ret(e.mem.u32(a[0] + 4) + 4 * a[1])
    });
    e.register_double(SIMPLE_ARRAY_REMOVE_AT, |e, a| {
        let buffer = e.mem.u32(a[0] + 4);
        let count = e.mem.u32(a[0] + 8);
        for i in a[1]..count - 1 {
            let next = e.mem.u32(buffer + 4 * (i + 1));
            e.mem.set_u32(buffer + 4 * i, next);
        }
        e.mem.set_u32(a[0] + 8, count - 1);
        Ret::default()
    });
    e.register_double(SIMPLE_ARRAY_APPEND, |e, a| {
        let buffer = e.mem.u32(a[0] + 4);
        let count = e.mem.u32(a[0] + 8);
        let value = e.mem.u32(a[1]);
        e.mem.set_u32(buffer + 4 * count, value);
        e.mem.set_u32(a[0] + 8, count + 1);
        extra_ret(count)
    });
    e.register_double(SETTING_FLOAT_VALUE, |_, a| extra_ret(a[0]));
    e.set_global(HIT_CLOCK, clock);
    e.set_global(ADD_SETTING, add_setting);
    e.set_global(REMOVE_SETTING, remove_setting);
}

fn effects_ret(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn form_with_sound(e: &mut Engine, offset: u32, id: u32) -> u32 {
    let form = e.mem.alloc(0x40);
    let sound = e.mem.alloc(0x10);
    e.mem.set_u32(sound + 0xc, id);
    e.mem.set_u32(form + offset, sound);
    form
}

fn cell_with(e: &mut Engine, items: &[u32]) -> Ptr<TESObjectCELL> {
    let c = cell(e);
    embedded_list(e, c.addr() + 0xac, items);
    c
}

fn embedded_list(e: &mut Engine, at: u32, items: &[u32]) {
    let mut next = 0;
    for (i, item) in items.iter().enumerate().rev() {
        let node = if i == 0 { at } else { e.mem.alloc(8) };
        e.mem.set_u32(node, *item);
        e.mem.set_u32(node + 4, next);
        next = node;
    }
}

fn removal_engine(e: &mut Engine) {
    cell_engine(e);
    e.register_double(REFERENCE_HAS_VISIBLE_DISTANT, |e, a| {
        u32::from(e.mem.u32(a[0] + 0x30) & 1 != 0).into_ret()
    });
    e.register_double(REFERENCE_GET_ENCOUNTER_ZONE, |e, a| {
        e.mem.u32(a[0] + 0x34).into_ret()
    });
    e.register_double(REFERENCE_IS_SCRIPTED, |e, a| {
        e.mem.u32(a[0] + 0x38).into_ret()
    });
    e.register_double(REFERENCE_IS_ACTIVATING_CHILDREN, |e, a| {
        e.mem.u32(a[0] + 0x3c).into_ret()
    });
    e.register_double(CELL_ENCOUNTER_ZONE, |e, a| {
        e.mem.u32(a[0] + 0x30).into_ret()
    });
    e.register_double(DATA_HANDLER_LOADING_FLAG, |_, _| 0u32.into_ret());
    e.register_double(REFERENCE_GET_REF_PERSISTS, |e, a| {
        e.mem.u32(a[0] + 0x40).into_ret()
    });
    cell_returns(e, DEFAULT_ENCOUNTER_ZONE, 0x1111);
    e.set_global(OCCLUSION_MARKER_FORM_234, 0x7234u32);
    cell_quiet(
        e,
        &[
            DATA_HANDLER_FLAG_4226E0,
            GAME_LOADER_FLAG_4121B0,
            FORM_FLAG_4000,
            REFERENCE_SET_ENCOUNTER_ZONE,
        ],
    );
}

fn canopy_engine(e: &mut Engine) -> (Masks, Calls, Calls) {
    cell_engine(e);
    let masks: Masks = Rc::new(RefCell::new(HashMap::new()));
    let table = masks.clone();
    e.register_double(EXTRA_LIST_GET_CANOPY_MASK, move |e, a| {
        match table.borrow().get(&a[0]) {
            Some((texture, rect)) => {
                e.mem.set_u32(a[1], *texture);
                e.mem.set_u32(a[2], *rect);
                1u32.into_ret()
            }
            None => {
                e.mem.set_u32(a[1], 0);
                0u32.into_ret()
            }
        }
    });
    cell_returns(e, RENDERER_CAN_CREATE_MASK, 1);
    cell_returns(e, RENDERER_GLOBAL, 0x5555);
    e.register_double(CELL_FIXED_STRING_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    cell_quiet(e, &[CELL_FIXED_STRING_DESTRUCT]);
    let creates = Rc::new(RefCell::new(Vec::new()));
    let seen = creates.clone();
    e.register_double(RENDERED_TEXTURE_CREATE, move |e, a| {
        let mut call = a.to_vec();
        call.push(e.mem.u32(a[0]));
        seen.borrow_mut().push(call);
        let texture = cell_object(e);
        answer(e, texture, 0x98, 2);
        texture.into_ret()
    });
    let table = masks.clone();
    e.register_double(EXTRA_LIST_SET_CANOPY_MASK, move |e, a| {
        let rect = e.mem.alloc(8);
        let bits = e.mem.alloc(512);
        for i in 0..512 {
            e.mem.set_u8(bits + i, 0xaa);
        }
        e.mem.set_u32(rect, 4);
        e.mem.set_u32(rect + 4, bits);
        e.mem.set_u32(a[3], rect);
        table.borrow_mut().insert(a[0], (a[2], rect));
        Ret::default()
    });

    let locks = cell_record(e, fake(SURFACE_SLOT_LOCK_RECT), 0);
    e.register_double(OBJECT_FIELD_24, |e, a| {
        let owner = cell_object(e);
        let surface = cell_object(e);
        answer(e, owner, SURFACE_OWNER_SLOT_SURFACE, surface);
        let _ = a;
        owner.into_ret()
    });
    (masks, locks, creates)
}

fn b008_engine(e: &mut Engine, doubles: bool) {
    if doubles {
        e.map(FLOAT_TWO, 4);
        e.mem.set_f32(FLOAT_TWO, 2.0);
        e.map(FLOAT_HALF, 4);
        e.mem.set_f32(FLOAT_HALF, 0.5);
        e.map(DOUBLE_HALF, 8);
        e.mem.set_u64(DOUBLE_HALF, 0.5f64.to_bits());
        e.map(DOUBLE_THOUSANDTH, 8);
        e.mem.set_u64(DOUBLE_THOUSANDTH, 0.001f64.to_bits());
    }
}

fn placed_reference(
    e: &mut Engine,
    w: &World,
    form_type: u8,
    actor: bool,
    with_3d: bool,
) -> (u32, u32, u32) {
    let base = cell_form(e, form_type, 0, 0xb000 + form_type as u32);
    let fade = cell_object(e);
    let node_3d = cell_object(e);
    answer(e, node_3d, 0x10, fade);
    let r = reference(e, base, if with_3d { node_3d } else { 0 }, actor);
    e.mem.set_u32(r + 0x40, w.cell.addr());
    (r, base, node_3d)
}

fn cell_form(e: &mut Engine, form_type: u8, flags: u32, id: u32) -> u32 {
    let f = cell_object(e);
    e.mem.set_u8(f + 4, form_type);
    e.mem.set_u32(f + 8, flags);
    e.mem.set_u32(f + 0xc, id);
    f
}

fn reference(e: &mut Engine, base: u32, node_3d: u32, actor: bool) -> u32 {
    let r = cell_object(e);
    e.mem.set_u32(r + 0x20, base);
    e.mem.set_u32(r + 0x64, node_3d);
    answer(e, r, 0x100, u32::from(actor));
    answer(e, r, 0x1d0, node_3d);
    r
}

fn give_mask(
    e: &mut Engine,
    masks: &Masks,
    c: Ptr<TESObjectCELL>,
    rows: u32,
    fill: u8,
) -> (u32, u32, u32) {
    let texture = cell_object(e);
    answer(e, texture, 0x98, rows);
    let rect = e.mem.alloc(8);
    let bits = e.mem.alloc(rows * 64 + 16);
    for i in 0..rows * 64 + 16 {
        e.mem.set_u8(bits + i, fill);
    }
    e.mem.set_u32(rect, 64);
    e.mem.set_u32(rect + 4, bits);
    masks.borrow_mut().insert(c.addr() + 0x28, (texture, rect));
    (texture, rect, bits)
}

fn say_engine(e: &mut Engine) {
    engine3(e);
    e.map(0x011c_d000, 0x1000);
    let lock = e.mem.alloc(8);
    e.mem.set_u32(lock, 0x1234);
    returns(e, 0x0043_d4d0, lock);
    stub(
        e,
        &[
            0x0045_ce80,
            0x0096_e570,
            SAY_SLOT_D0,
            0x0088_1680,
            0x005a_c750,
            0x0083_c7b0,
            0x0083_c850,
            0x0070_5210,
            SAY_SLOT_START,
            SAY_SLOT_AFTER,
            SAY_SLOT_LINE,
            SAY_SLOT_INTERRUPT,
            HANDLE_SET_COMPLETION_CALLBACK,
            EXTRA_SOUND_HANDLE_DESTRUCT,
            EXTRA_SET_SAY_TO,
            EXTRA_SET_SAY_TO_INFO,
            0x005e_3fa0,
        ],
    );
}

fn engine3(e: &mut Engine) {
    engine2(e);
    e.map(0x0101_f000, 0x1000);
    e.register_double(0x0044_ddc0, |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register_double(LIST_NODE_NEXT, |e, a| e.mem.u32(a[0] + 0x10).into_ret());
}

fn engine2(e: &mut Engine) {
    engine(e);
    e.map(0x0101_5000, 0x1000);
    e.register_double(MARK_CHANGED, |_, _| Ret::default());

    e.register_double(0x0084_e3a0, |e, a| e.mem.u32(a[0] + 0x0c).into_ret());
    e.register_double(0x0055_9450, |e, a| e.mem.u32(a[0]).into_ret());
}

fn engine(e: &mut Engine) {
    for page in [
        0x0101_2000,
        0x0101_7000,
        0x0101_d000,
        0x0102_0000,
        0x0102_9000,
        0x0102_e000,
        0x0103_0000,
        0x010c_7000,
        0x011c_3000,
        0x011c_a000,
        0x011d_d000,
        0x011d_e000,
        0x011f_4000,
    ] {
        e.map(page, 0x1000);
    }
    e.register_double(AS_NODE_SELF, |_, a| a[0].into_ret());
    e.register_double(RETURNS_TRUE, |_, _| true.into_ret());
    e.register_double(RETURNS_FALSE, |_, _| false.into_ret());

    e.register_double(CHILD_COUNT, |e, a| e.mem.u32(a[0] + 0x20).into_ret());
    e.register_double(CHILD_AT, |e, a| {
        e.mem.u32(a[0] + 0x24 + 4 * a[1]).into_ret()
    });

    e.register_double(IS_KIND_OF, |_, a| (a[0] == NODE_TYPE).into_ret());

    e.register_double(REFERENCE_EXTRA_DATA_LIST, |_, a| (a[0] + 0x44).into_ret());

    e.register_double(REFERENCE_GET_BASE_FORM, |e, a| {
        e.mem.u32(a[0] + 0x20).into_ret()
    });
    e.register_double(CELL_FORM_TYPE, |e, a| {
        u32::from(e.mem.u8(a[0] + 4)).into_ret()
    });

    e.register_double(EXTRA_GET_PARENT_CELL, |e, a| {
        e.mem.u32(a[0] + 0x40).into_ret()
    });
}

fn cell_owned(e: &mut Engine, form_type: u8, flags: u32) -> u32 {
    let base = cell_form(e, form_type, 0, 0);
    let r = cell_object(e);
    e.mem.set_u32(r + 0x20, base);
    e.mem.set_u32(r + 8, flags);
    e.mem.set_u32(r + 0x310, 0x1000);
    e.mem.set_u32(r + 0x314, 1);
    r
}

fn f(value: f32) -> u32 {
    value.to_bits()
}

fn pick_engine(e: &mut Engine) {
    cell_engine(e);
    e.register_double(EXTRA_DYNAMIC_CAST, |e, a| {
        let kind = e.mem.u32(a[0] + 0x300);
        let wanted = a[3];
        let matches = (wanted == RTTI_CELL && kind == 1)
            || (wanted == RTTI_WORLD_SPACE && kind == 2)
            || (wanted == RTTI_FORM_FILTER_TO && kind == 3);
        (if matches { a[0] } else { 0 }).into_ret()
    });
    e.register_double(FILTER_OBJECT_USABLE, |_, _| 1u32.into_ret());
    e.register_double(FILTER_OBJECT_ACCEPTS, |e, a| {
        e.mem.u32(a[0] + 0x304).into_ret()
    });
    e.register_double(GET_TELEPORT_DATA, |e, a| e.mem.u32(a[0] + 0x308).into_ret());
    e.register_double(WORLD_SPACE_PERSISTENT_CELL, |e, a| {
        e.mem.u32(a[0] + 0x34).into_ret()
    });
}

fn recorded(e: &mut Engine) -> Vec<Call> {
    e.call_log.take().unwrap()[1..].to_vec()
}

fn walked_node(e: &mut Engine, children: Option<u32>) -> u32 {
    e.register_double(0x00ff_0060, |e, a| {
        e.mem.set_f32(a[1], 7.0);
        Ret::default()
    });
    e.register_double(0x00ff_0061, move |_, a| {
        let _ = a;
        Ret::default()
    });
    let node = object_with(e, 0x80, &[(0xb8, 0x00ff_0060), (0x0c, 0x00ff_0061)]);
    if let Some(children) = children {
        let vtable = e.mem.u32(node);
        e.mem.set_u32(vtable + 0x0c, AS_NODE_SELF);

        e.mem.set_u32(node + 0x20, 1);
        e.mem.set_u32(node + 0x24, children);
    }
    node
}

fn source_reference(e: &mut Engine, cell: u32, persistent: u32, location: u32) -> u32 {
    let source = e.mem.alloc(0x80);
    e.mem.set_u32(source + 0x24, 0x1111);
    e.mem.set_u32(source + 0x28, 0x2222);
    e.mem.set_u32(source + 0x2c, 0x3333);
    e.mem.set_u32(source + 0x40, cell);
    e.mem.set_u8(source + 0x7f, 1);
    e.register_double(0x00f0_0010, move |_, _| extra_ret(persistent));
    e.register_double(0x00f0_0011, move |_, _| extra_ret(location));
    let vtable = e.mem.alloc(0x300);
    e.mem.set_u32(vtable + 0x1f4, 0x00f0_0011);
    e.mem.set_u32(source, vtable);
    let child_vtable = e.mem.alloc(8);
    e.mem.set_u32(child_vtable, 0x00f0_0010);
    e.mem.set_u32(source + 0x18, child_vtable);
    source
}

fn plain_instance(e: &mut Engine) -> u32 {
    let instance = e.mem.alloc(0x48);
    e.mem.set_u32(instance, VTABLE_PLAIN_INSTANCE);
    instance
}

pub(super) fn zone_map(e: &mut Engine) -> Rc<RefCell<Vec<(u32, u32)>>> {
    let entries: Rc<RefCell<Vec<(u32, u32)>>> = Rc::default();
    e.map(0x0101_5000, 0x1000);
    e.set_global(LOWEST_FLOAT, 0xff7f_ffffu32);
    let map = entries.clone();
    e.register_double(ZONE_MAP_LOOKUP, move |e, a| {
        if let Some((_, count)) = map.borrow().iter().find(|(key, _)| *key == a[1]) {
            e.mem.set_u32(a[2], *count);
        }
        Ret::default()
    });
    let map = entries.clone();
    e.register_double(ZONE_MAP_SET_AT, move |e, a| {
        let mut map = map.borrow_mut();
        match map.iter_mut().find(|(key, _)| *key == a[1]) {
            Some(entry) => entry.1 = a[2],
            None => map.push((a[1], a[2])),
        }
        e.mem.set_u32(a[0] + 0xc, map.len() as u32);
        Ret::default()
    });
    let map = entries.clone();
    e.register_double(QUEUED_ATTACH_MAP_REMOVE_AT, move |e, a| {
        let mut map = map.borrow_mut();
        map.retain(|(key, _)| *key != a[1]);
        e.mem.set_u32(a[0] + 0xc, map.len() as u32);
        Ret::default()
    });
    let map = entries.clone();
    e.register_double(MAP_FIRST_POSITION, move |_, _| {
        extra_ret(!map.borrow().is_empty() as u32)
    });
    let map = entries.clone();
    e.register_double(ZONE_MAP_NEXT, move |e, a| {
        let map = map.borrow();
        let index = e.mem.u32(a[1]) as usize - 1;
        e.mem.set_u32(a[2], map[index].0);
        e.mem.set_u32(a[3], map[index].1);
        let next = if index + 1 < map.len() { index + 2 } else { 0 };
        e.mem.set_u32(a[1], next as u32);
        Ret::default()
    });
    entries
}

fn owner_for_first_calls(e: &mut Engine, owner: u32, calls: u32) {
    let count = std::rc::Rc::new(std::cell::Cell::new(0u32));
    e.register_double(0x0056_7790, move |_, _| {
        let n = count.get();
        count.set(n + 1);
        Ret {
            eax: if n < calls { owner } else { 0 },
            ..Ret::default()
        }
    });
}

fn neighbours(e: &mut Engine) -> Rc<RefCell<HashMap<(i32, i32), u32>>> {
    let table = Rc::new(RefCell::new(HashMap::new()));
    let seen = table.clone();
    e.register_double(DATA_HANDLER_FIND_CELL, move |_, a| {
        seen.borrow()
            .get(&(a[1] as i32, a[2] as i32))
            .copied()
            .unwrap_or(0)
            .into_ret()
    });
    table
}

fn painting_engine(e: &mut Engine, coordinate: f32) -> (Masks, Ptr<TESObjectCELL>, u32) {
    let (masks, _, _) = canopy_engine(e);
    cell_returns(e, TREE_UPDATE_FLAG, 0);
    cell_quiet(e, &[TREE_MANAGER_REFRESH]);
    let c = cell(e);
    let cell_world = cell_object(e);
    e.mem.set_u32(c.addr() + 0xc0, cell_world);
    e.mem.set_u32(c.addr() + 0x4c, 0x7777);
    e.mem.set_u32(c.addr() + 0x1f0, 100);
    e.mem.set_u32(c.addr() + 0x1f4, 200);
    let name = e.mem.alloc(8);
    e.mem.set_u8(name, b'W');
    e.register_double(STRING_GET_TEXT, move |_, _| name.into_ret());
    e.register_double(CELL_GET_LAND, |e, a| e.mem.u32(a[0] + 0x4c).into_ret());
    e.register_double(CELL_GET_DATA_X, |e, a| e.mem.u32(a[0] + 0x1f0).into_ret());
    e.register_double(CELL_GET_DATA_Y, |e, a| e.mem.u32(a[0] + 0x1f4).into_ret());
    cell_quiet(
        e,
        &[COORDINATE_DATA_CONSTRUCT, RENDERER_LOCK, RENDERER_UNLOCK],
    );
    e.register_double(LAND_GET_COORD_DATA, move |e, a| {
        e.mem.set_f32(a[1], coordinate * 64.0);
        e.mem.set_f32(a[1] + 4, 32.0 * 64.0);
        1u32.into_ret()
    });
    e.register_double(FTOL, |_, a| {
        let value = f64::take(a, &mut 0);
        (value as i32).into_ret()
    });
    e.register_double(SQUARE_ROOT, |_, a| {
        let value = f32::from_bits(a[0]);
        Ret {
            st0: (value as f64).sqrt(),
            ..Ret::default()
        }
    });
    e.register_double(RANDOM_FLOAT, |_, _| Ret {
        st0: 10.0,
        ..Ret::default()
    });
    e.set_global(CANOPY_RANDOM_RANGE, 55.0f32);
    e.set_global(MASK_PIXEL_DIVISOR, 64.0f64);
    e.set_global(SHADE_BASE, 255.0f64);
    e.set_global(SHADE_FALLOFF, 60.0f64);
    let (_, _, bits) = give_mask(e, &masks, c, 64, 0);
    (masks, c, bits)
}

fn cell_take_log(e: &mut Engine) -> CellLog {
    e.call_log.take().unwrap()
}

fn vector_engine(e: &mut Engine) {
    cell_engine(e);
    e.register_double(VECTOR3_CONSTRUCT, |e, a| {
        for i in 1..4 {
            e.mem.set_u32(a[0] + 4 * (i as u32 - 1), a[i]);
        }
        a[0].into_ret()
    });
    fn combine(e: &mut Engine, a: &[u32], f: fn(f32, f32) -> f32) -> Ret {
        for i in 0..3u32 {
            let value = f(e.mem.f32(a[0] + 4 * i), e.mem.f32(a[2] + 4 * i));
            e.mem.set_f32(a[1] + 4 * i, value);
        }
        a[1].into_ret()
    }
    e.register_double(VECTOR_ADD, |e, a| combine(e, a, |x, y| x + y));
    e.register_double(VECTOR_SUBTRACT, |e, a| combine(e, a, |x, y| x - y));
    e.register_double(VECTOR_DIVIDE, |e, a| {
        let divisor = f32::from_bits(a[2]);
        for i in 0..3u32 {
            let value = e.mem.f32(a[0] + 4 * i) / divisor;
            e.mem.set_f32(a[1] + 4 * i, value);
        }
        a[1].into_ret()
    });
    e.register_double(FLOAT_SMALLER, |_, a| {
        f32::from_bits(a[0]).min(f32::from_bits(a[1])).into_ret()
    });
    e.register_double(FLOAT_LARGER, |_, a| {
        f32::from_bits(a[0]).max(f32::from_bits(a[1])).into_ret()
    });
    e.register_double(VECTOR_MAGNITUDE, |_, a| {
        f32::from_bits(a[0]).abs().into_ret()
    });
    e.register_double(WORLD_SCALE, |_, a| f32::from_bits(a[0]).into_ret());
    e.set_global(FLOAT_MAX, f32::MAX);
    e.set_global(TWO, 2.0f32);
    e.set_global(EXTENT_LIMIT, 1000.0f32);
    e.set_global(SMALLEST_NORMAL_FLOAT, f32::MIN_POSITIVE);
    e.set_global(POSITION_LIMIT, 30000.0f64);
    for (i, v) in [9.0f32, 9.0, 9.0].iter().enumerate() {
        e.set_global(DEFAULT_VECTOR + 4 * i as u32, *v);
    }
}

fn geometry(e: &mut Engine, count: u32) -> u32 {
    let data = e.mem.alloc(0xbc);
    let vertices = e.mem.alloc(0xc * count);
    let colors = e.mem.alloc(0x10 * count);
    e.mem.set_u32(data, vertices);
    e.mem.set_u32(data + 4, colors);
    data
}

fn refr_with_base(e: &mut Engine, base: u32) -> u32 {
    let this = refr(e, 0x30, &[]);
    e.mem.set_u32(this + 0x20, base);
    this
}

fn refr(e: &mut Engine, kind: u8, slots: &[(u32, u32)]) -> u32 {
    let mut all = vec![(0x100, RETURNS_FALSE), (0x48, MARK_CHANGED)];
    all.extend_from_slice(slots);
    let this = object_with(e, 0x600, &all);
    let base = form(e, kind, 0);
    e.mem.set_u32(this + 0x20, base);
    this
}

fn extra_start_log(e: &mut Engine) {
    e.call_log = Some(vec![]);
}

fn friend_hits_with(e: &mut Engine, stamps: &[f32]) -> u32 {
    let this = e.mem.alloc(0x1c);
    let buffer = e.mem.alloc(32);
    for (i, stamp) in stamps.iter().enumerate() {
        e.mem.set_u32(buffer + 4 * i as u32, stamp.to_bits());
    }
    e.mem.set_u32(this + 0x10, buffer);
    e.mem.set_u32(this + 0x14, stamps.len() as u32);
    this
}

fn copy_engine(e: &mut Engine) -> (Calls, Calls, Calls, Calls) {
    cell_engine(e);
    e.register_double(EXTRA_LIST_GET_MERCHANT_CONTAINER, |e, a| {
        e.mem.u32(a[0]).into_ret()
    });
    e.register_double(REFERENCE_GET_OWNER, |e, a| {
        e.mem.u32(a[0] + 0x310).into_ret()
    });
    e.register_double(REFERENCE_IS_AN_OWNER, |e, a| {
        e.mem.u32(a[0] + 0x314).into_ret()
    });

    e.register_double(ITEM_CHANGE_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, a[2]);
        e.mem.set_u32(a[0] + 8, a[1]);
        a[0].into_ret()
    });
    e.register_double(EXTRA_LIST_CONSTRUCT, |_, a| a[0].into_ret());
    e.register_double(EXTRA_LIST_GET_COUNT, |e, a| e.mem.u32(a[0]).into_ret());
    e.register_double(EXTRA_LIST_GET_CONTAINER_CHANGES, |e, a| {
        e.mem.u32(a[0]).into_ret()
    });
    let duplicates = cell_record(e, EXTRA_LIST_DUPLICATE_FOR_CONTAINER, 0);
    let counts = cell_record(e, EXTRA_LIST_SET_COUNT, 0);
    let adds = cell_record(e, CHANGES_ADD, 0);
    let merges = cell_record(e, CONTAINER_CHANGES_MERGE, 0);
    cell_quiet(
        e,
        &[
            EXTRA_LIST_SET_REFERENCE,
            EXTRA_LIST_REMOVE_OWNERSHIP,
            ITEM_CHANGE_SET_COUNT_DELTA,
        ],
    );
    (duplicates, counts, adds, merges)
}

fn owned(e: &mut Engine, owner: u32) -> u32 {
    returns(e, 0x0056_7790, owner);
    stub(e, &[0x0056_79f0, 0x0056_7960]);
    e.mem.alloc(0x80)
}

fn allocator(e: &mut Engine, addr: u32) {
    e.register_double(addr, |e, a| Ret {
        eax: e.mem.alloc(a[0]),
        ..Ret::default()
    });
}

fn color_engine(e: &mut Engine, geometry: u32, colors: u32, vertices: u32) {
    b008_engine(e, true);
    e.register_double(NI_POINTER_GET, move |_, _| geometry.into_ret());
    e.register_double(GEOMETRY_DATA, |_, a| (a[0] + 1).into_ret());
    e.register_double(GET_PROCESS_KIND, move |_, _| colors.into_ret());
    e.register_double(VERTEX_COUNT, move |_, _| vertices.into_ret());
    e.register_double(MARK_AS_CHANGED, |_, _| Ret::default());
    e.register_double(SET_ALPHA, |_, _| Ret::default());
}

fn effect_instance(e: &mut Engine, size: u32) -> u32 {
    let this = e.mem.alloc(size);
    e.mem.set_f32(this + 0xc, 0.6);
    e.mem.set_f32(this + 0x14, 5.5);
    this
}

fn addon_world(e: &mut Engine, records: &[(u32, u32)]) {
    e.register_double(0x009e_e040, |_, a| a[0].into_ret());
    let table: Vec<(u32, u32)> = records.to_vec();
    e.register_double(0x0046_17e0, move |_, a| Ret {
        eax: table
            .iter()
            .find(|(key, _)| *key == a[1])
            .map_or(0, |(_, record)| *record),
        ..Ret::default()
    });
}

fn speech_world(e: &mut Engine, name: &[u8]) -> SpeechWorld {
    let this = refr(e, 0x2a, &[(0x1d0, SPARE_SLOT), (0x1f4, 0x00ff_0170)]);
    returns(e, SPARE_SLOT, 0);
    returns(e, 0x00ff_0170, this + 0x30);
    e.mem.set_u32(this + 0x0c, 0xf00d);
    for (i, v) in [7.0f32, 8.0, 9.0].iter().enumerate() {
        e.mem.set_f32(this + 0x30 + 4 * i as u32, *v);
    }
    let out = e.mem.alloc(12);
    let dialogue = e.mem.alloc(0x20);
    let info = e.mem.alloc(0x20);
    e.mem.set_u32(dialogue + 0x0c, info);
    returns(e, 0x0061_b320, dialogue);
    stub(
        e,
        &[
            EXTRA_SET_SAY_TO,
            EXTRA_SET_SAY_TO_INFO,
            0x0061_f170,
            0x0061_f150,
            0x0083_c7b0,
            0x0048_39c0,
            SOUND_HANDLE_CONSTRUCT,
            EXTRA_SOUND_HANDLE_DESTRUCT,
            SOUND_HANDLE_ASSIGN,
            PLAY_SOUND_HANDLE,
            HANDLE_SET_COMPLETION_CALLBACK,
            EFFECTS_AUDIO_INSTANCE,
            0x0040_6d30,
            0x0070_5210,
        ],
    );
    let response = e.mem.alloc(0x20);
    returns(e, 0x0083_c820, response);

    let name_pointer = e.mem.alloc(8);
    let name_text = e.mem.alloc(0x40);
    e.mem.set_cstr(name_text, name);
    e.mem
        .set_u32(name_pointer, if name.is_empty() { 0 } else { name_text });
    returns(e, 0x0046_0140, name_pointer);
    let text_pointer = e.mem.alloc(8);
    e.mem.set_u32(text_pointer, 0x1c1c);
    returns(e, 0x0068_15c0, text_pointer);
    returns(e, AUDIO_HANDLE_BY_FILENAME, 0x7100);

    let setting = e.mem.alloc(4);
    returns(e, 0x0040_8d60, setting);
    returns(e, 0x008c_1bc0, 0);
    SpeechWorld { this, out }
}

fn returns_float(e: &mut Engine, addr: u32, value: f32) {
    e.register_double(addr, move |_, _| Ret {
        st0: f64::from(value),
        ..Ret::default()
    });
}

fn candidate(e: &mut Engine, form_type: u8, flags: u32, accepts: bool, blocked: bool) -> u32 {
    let base = cell_form(e, form_type, 0, 0);
    e.mem.set_u32(base + 0x300, 3);
    e.mem.set_u32(base + 0x304, u32::from(accepts));
    let r = cell_object(e);
    e.mem.set_u32(r + 0x20, base);
    e.mem.set_u32(r + 8, flags);
    e.mem.set_u32(r + 0x308, u32::from(blocked));
    r
}

fn record(e: &mut Engine) {
    e.call_log = Some(vec![]);
}

fn map_sphere_points(e: &mut Engine) {
    e.mem.map(SPHERE_POINTS, 0x70 * 0x18);
    for i in 0..0x70u32 {
        e.mem.set_u64(SPHERE_POINTS + i * 0x18, 1.0f64.to_bits());
        e.mem
            .set_u64(SPHERE_POINTS + i * 0x18 + 8, (-0.5f64).to_bits());
        e.mem
            .set_u64(SPHERE_POINTS + i * 0x18 + 16, f64::from(i).to_bits());
    }
}

fn sound_world(e: &mut Engine) {
    stub(
        e,
        &[
            0x0044_0da0,
            0x0047_7ba0,
            SOUND_HANDLE_CONSTRUCT,
            EXTRA_SOUND_HANDLE_DESTRUCT,
            EXTRA_GET_SOUND,
            HANDLE_IS_VALID,
            HANDLE_STOP,
            HANDLE_RELEASE,
            HANDLE_FADE_OUT_AND_RELEASE,
            EXTRA_REMOVE_TYPE,
            EXTRA_SET_SOUND,
            SOUND_HANDLE_ASSIGN,
            0x0043_fcd0,
            0x004f_d3c0,
            0x0042_ce10,
            0x0042_26e0,
            0x0083_25b0,
            EFFECTS_AUDIO_INSTANCE,
            0x004e_75d0,
        ],
    );
}

fn addon_sound_world(e: &mut Engine, existing: u32) {
    e.register_double(0x0063_3c90, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(0x0066_b0d0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    returns(e, 0x00a5_bdd0, existing);
    stub(
        e,
        &[
            0x0045_cec0,
            HANDLE_STOP,
            HANDLE_RELEASE,
            0x00a5_be90,
            SOUND_HANDLE_ASSIGN,
            EXTRA_SOUND_HANDLE_DESTRUCT,
            HANDLE_SET_FOLLOW,
            HANDLE_SET_POSITION,
            PLAY_SOUND_HANDLE,
            0x00a5_bca0,
            0x004f_9230,
            0x009e_e040,
        ],
    );
}

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn loaded_reference(e: &mut Engine, base: u32, model: u32, actor: bool) -> u32 {
    let is_actor = if actor { RETURNS_TRUE } else { RETURNS_FALSE };
    let base = if base == 0 { form(e, 0x30, 0) } else { base };
    let get_model = 0x00ff_0010;
    e.register_double(get_model, move |_, _| Ret {
        eax: model,
        ..Ret::default()
    });
    let refr = object_with(e, 0x80, &[(0x100, is_actor), (0x1d0, get_model)]);
    e.mem.set_u32(refr + 0x20, base);
    refr
}

fn sequence(log: &CellLog) -> Vec<u32> {
    log.iter().skip(1).map(|(a, _)| *a).collect()
}

fn stealing_world(e: &mut Engine, owner: u32) -> u32 {
    let player_form = form(e, 0x30, 0);
    let get_form = 0x00ff_0120;
    returns(e, get_form, player_form);
    let player = refr(
        e,
        0x2a,
        &[
            (0x100, RETURNS_TRUE),
            (0x22c, RETURNS_FALSE),
            (0x1a4, get_form),
        ],
    );
    e.set_global(GLOBAL_PLAYER, player);
    returns(e, 0x0056_9160, 0);
    returns(e, 0x0056_7790, owner);
    returns(e, 0x0056_79f0, 0);
    returns(e, 0x0056_7960, 0);
    returns(e, 0x0049_97b0, 0);
    player
}

fn list_engine(e: &mut Engine) {
    session_engine(e);
    e.register_double(SIMPLE_LIST_REMOVE_HEAD, |e, a| {
        let next = e.mem.u32(a[0] + 4);
        if next == 0 {
            e.mem.set_u32(a[0], 0);
        } else {
            let item = e.mem.u32(next);
            let after = e.mem.u32(next + 4);
            e.mem.set_u32(a[0], item);
            e.mem.set_u32(a[0] + 4, after);
        }
        Ret::default()
    });
    e.register_double(SIMPLE_LIST_DELETE, |_, a| extra_ret(a[0]));
}

fn bound_case(e: &mut Engine, angle: f32, cast: bool) -> BoundCase {
    engine3(e);
    for (addr, bits) in [
        (ROTATION_THRESHOLD, 0x3EE4_F8B5_88E3_68F1u64),
        (HALF_PI, 0x3FF9_21FB_6000_0000),
        (THREE_HALF_PI, 0x4012_D97C_8000_0000),
        (QUARTER_TURN_THRESHOLD, 0x3EE4_F8B5_8000_0000),
        (FULL_TURN_THRESHOLD, 0x3F1A_36E2_EB1C_432D),
        (TWO_PI, 0x4019_21FB_6000_0000),
    ] {
        e.set_global::<f64>(addr, f64::from_bits(bits));
    }
    let seen: Seen = Default::default();
    e.register_double(IS_KIND_OF, |e, a| {
        (a[0] == TYPE_BOUNDED_NODE && e.mem.u32(a[1] + 0x7c) == 1).into_ret()
    });
    e.register_double(0x0045_3470, |e, a| e.mem.u32(a[0] + 0x20).into_ret());
    e.register_double(CHILD_AT, |e, a| {
        e.mem.u32(a[0] + 0x24 + 4 * a[1]).into_ret()
    });
    e.register_double(0x0046_1130, |_, a| (a[0] + 0x40).into_ret());
    e.register_double(0x00a5_8550, |e, a| {
        let angle = e.mem.f32(a[0]);
        e.mem.set_f32(a[1], angle);
        Ret::default()
    });
    e.register_double(0x0040_8840, |_, a| Ret {
        st0: f64::from(f32::from_bits(a[0]).abs()),
        ..Ret::default()
    });
    e.register_double(0x0066_29f0, |e, a| e.mem.u32(a[0] + 0x44).into_ret());
    e.register_double(0x0043_b230, |e, a| e.mem.u32(a[0]).into_ret());
    e.register_double(EXTRA_DYNAMIC_CAST, |e, a| {
        let at = match a[3] {
            TYPE_BOUND_TARGET_A => 4,
            TYPE_BOUND_TARGET_B => 8,
            _ => panic!("unexpected cast target"),
        };
        e.mem.u32(a[0] + at).into_ret()
    });
    e.register_double(0x0050_0940, |_, a| (a[0] + 0x10).into_ret());
    e.register_double(0x0045_bb80, |_, a| (a[0] + 0x50).into_ret());
    e.register_double(0x0043_d450, |_, a| (a[0] + 0x30).into_ret());
    e.register_double(0x0068_15c0, |_, a| (a[0] + 0x10).into_ret());
    returns_float(e, 0x008d_01e0, 2.0);
    stub(e, &[0x0043_96b0, 0x004a_ddc0, NODE_DONE]);
    e.register_double(0x00c3_6310, |_, a| a[0].into_ret());
    e.register_double(0x00aa_13e0, |e, a| {
        assert_eq!(a[0], 0x48);
        Ret {
            eax: object_with(e, 0x48, &[(0xb8, BOUND_B8)]),
            ..Ret::default()
        }
    });
    let log = seen.clone();
    e.register_double(BOUND_B8, move |e, a| {
        let centre = words(e, a[1]);
        log.borrow_mut().push((BOUND_B8, a[0], centre));
        Ret::default()
    });
    let log = seen.clone();
    e.register_double(0x0043_9180, move |e, a| {
        let extent = words(e, a[0]);
        log.borrow_mut().push((0x0043_9180, a[1], extent));
        Ret::default()
    });
    let log = seen.clone();
    e.register_double(0x0043_9680, move |e, a| {
        let extent = words(e, a[1]);
        log.borrow_mut().push((0x0043_9680, a[0], extent));
        Ret::default()
    });
    let bound = object_with(e, 0x40, &[(0xb8, BOUND_B8)]);
    let first = e.mem.alloc(0x40);
    e.mem.set_f32(first + 0x10, 1.0);
    e.mem.set_f32(first + 0x14, 2.0);
    e.mem.set_f32(first + 0x18, 3.0);
    e.mem.set_u32(bound + 4, if cast { first } else { 0 });
    let owner = e.mem.alloc(0x10);
    e.mem.set_u32(owner, bound);
    let node = object_with(e, 0x80, &[(0x0c, AS_NODE_SELF), (0xbc, NODE_DONE)]);
    e.mem.set_u32(node + 0x7c, 1);
    e.mem.set_u32(node + 0x44, owner);
    e.mem.set_f32(node + 0x40, angle);
    e.mem.set_f32(node + 0x50, 0.5);
    e.mem.set_f32(node + 0x54, 0.25);
    e.mem.set_f32(node + 0x58, 0.125);
    BoundCase { node, owner }
}

fn words(e: &mut Engine, at: u32) -> [u32; 3] {
    position_words(e, at)
}

fn with_base(e: &mut Engine, base: u32) -> u32 {
    let r = cell_object(e);
    e.mem.set_u32(r + 0x20, base);
    r
}

fn form_instance(e: &mut Engine, form: u32) -> u32 {
    let instance = e.mem.alloc(0x30);
    e.mem.set_u32(instance, VTABLE_FORM_INSTANCE);
    e.mem.set_u32(instance + 0x1c, form);
    instance
}

fn primitive_world(e: &mut Engine) -> (u32, u32) {
    e.map(0x5000, 0x1000);
    let primitive = object_with(e, 0x40, &[(0x14, SPARE_SLOT)]);
    returns(e, SPARE_SLOT, 0x3333);
    returns(e, EXTRA_LIST_GET_PRIMITIVE, primitive);
    let vector = e.mem.alloc(16);
    for (i, v) in [1.0f32, 2.0, 3.0].iter().enumerate() {
        e.mem.set_f32(vector + 4 * i as u32, *v);
    }
    returns(e, 0x0041_3fc0, vector);
    returns(e, 0x0056_c7f0, 0x5100);
    returns(e, 0x0045_bb80, 0x5200);
    returns(e, 0x006a_9540, 0x5300);
    stub(e, &[0x0043_d410, 0x0045_0b80, 0x00a5_9c60]);
    e.register_double(0x0045_2dc0, |_, a| a[0].into_ret());
    stub(e, &[0x0041_6a30, 0x0041_69f0, 0x0041_6a70]);
    e.set_global(GLOBAL_BASE_FORM_234, 0x1001u32);
    e.set_global(GLOBAL_BASE_FORM_23C, 0x1002u32);
    e.set_global(GLOBAL_BASE_FORM_238, 0x1003u32);
    e.set_global(GLOBAL_BASE_FORM_230, 0x1004u32);
    (primitive, vector)
}

fn talking_engine(e: &mut Engine) {
    session_engine(e);
    e.map(PLAYER & !0xfff, 0x1000);
    e.register_double(EXTRA_GET_PARENT_CELL, |e, a| {
        extra_ret(e.mem.u32(a[0] + 0x40))
    });
    e.register_double(CELL_IS_INTERIOR, |e, a| {
        extra_ret(e.mem.u8(a[0] + 0x24) as u32 & 1)
    });
    e.register_double(GET_PROCESS, |e, a| extra_ret(e.mem.u32(a[0] + 0x68)));
    e.register_double(GET_PROCESS_KIND, |e, a| extra_ret(e.mem.u32(a[0] + 0x28)));
    e.register_double(REFERENCE_EXTRA_DATA_LIST, |_, a| extra_ret(a[0] + 0x44));
    e.register_double(REFERENCE_GET_REF_PERSISTS, |e, a| {
        extra_ret(e.mem.u8(a[0] + 0x7f) as u32)
    });

    e.register_double(MOBILE_OBJECT_CONSTRUCT, |e, a| {
        let vtable = e.mem.alloc(0x300);
        e.mem.set_u32(vtable + 0x228, 0x00f0_0002);
        e.mem.set_u32(a[0], vtable);
        extra_ret(a[0])
    });
    for process in [
        HIGH_PROCESS_CONSTRUCT,
        PROCESS_CONSTRUCT_25C,
        PROCESS_CONSTRUCT_0C8,
        PROCESS_CONSTRUCT_0B4,
    ] {
        e.register_double(process, move |e, a| {
            e.mem.set_u32(a[0] + 0x28, process);
            extra_ret(a[0])
        });
    }
    for noop in [
        SET_OBJECT_REFERENCE,
        SET_REF_PERSISTS,
        SET_LOCATION_ON_REFERENCE,
        EXTRA_SET_ROTATION,
        SET_SOURCE_REFERENCE,
        SET_FLAG_BYTE_81,
        OBJECT_INIT,
        EXTRA_LIST_SET_PERSISTENT_CELL,
        PROCESS_LISTS_ADD_REFERENCE,
        0x00f0_0002,
    ] {
        e.register_double(noop, |_, _| Ret::default());
    }
    e.register_double(SET_PROCESS, |e, a| {
        e.mem.set_u32(a[0] + 0x68, a[1]);
        Ret::default()
    });
}

fn calls(e: &mut Engine) -> Vec<(u32, Vec<u32>)> {
    e.call_log.take().unwrap()[1..].to_vec()
}

fn b008_box_engine(e: &mut Engine, node_present: bool) -> BoxCase {
    for (at, bits) in [(DOUBLE_SMALL, 0.01f64.to_bits()), (DOUBLE_ZERO, 0)] {
        e.map(at, 8);
        e.mem.set_u64(at, bits);
    }
    e.map(FLOAT_SMALL, 4);
    e.mem.set_f32(FLOAT_SMALL, 0.01);
    e.map(FLOAT_MINUS_ONE, 4);
    e.mem.set_f32(FLOAT_MINUS_ONE, -1.0);
    e.map(WORLD_ORIGIN, 0xc);
    e.register_double(VECTOR_MAGNITUDE, |_, a| Ret {
        st0: f64::from(f32::from_bits(a[0])).abs(),
        ..Ret::default()
    });
    e.register_double(VECTOR3_CONSTRUCT, |e, a| {
        for i in 0..3 {
            e.mem.set_u32(a[0] + 4 * i, a[1 + i as usize]);
        }
        a[0].into_ret()
    });
    let corners = e.mem.alloc(0x60);
    let normals = e.mem.alloc(0x18);
    e.mem.set_f32(normals, -3.0);
    e.mem.set_f32(normals + 4, 2.0);
    e.mem.set_f32(normals + 8, 0.0);
    e.mem.set_f32(normals + 0xc, 1.0);
    e.mem.set_f32(normals + 0x10, -1.0);
    e.mem.set_f32(normals + 0x14, 5.0);
    let node = e.mem.alloc(4);
    let table = e.mem.alloc(0xc0);
    e.mem.set_u32(table + 0xbc, NODE_SLOT);
    e.mem.set_u32(node, table);
    let this = e.mem.alloc(0x34);
    e.mem.set_u32(this + 0x24, GEOMETRY_A);
    e.mem.set_u32(this + 0x28, GEOMETRY_B);
    e.mem
        .set_u32(this + 0x2c, if node_present { node } else { 0 });
    e.register_double(NI_POINTER_GET, |e, a| e.mem.u32(a[0]).into_ret());
    e.register_double(GEOMETRY_DATA, |_, a| (a[0] + 1).into_ret());
    e.register_double(REFERENCE_GET_BASE_FORM, move |_, a| {
        (if a[0] == GEOMETRY_A + 1 {
            corners
        } else {
            normals
        })
        .into_ret()
    });
    e.register_double(VERTEX_COUNT, |_, _| 2u32.into_ret());
    e.map(SEEN_RADIUS, 4);
    e.register_double(GEOMETRY_SET_BOUND, |e, a| {
        let radius = e.mem.u32(a[1] + 0xc);
        e.mem.set_u32(SEEN_RADIUS, radius);
        Ret::default()
    });
    for f in [
        MARK_AS_CHANGED,
        ZERO_POINT,
        CONSTRUCT_MULTI_BOUND,
        SET_NODE_MEMBER,
        NODE_UPDATE_PROPERTIES,
        NODE_SLOT,
    ] {
        e.register_double(f, |_, _| Ret::default());
    }

    BoxCase { this }
}

fn calls_to(log: &Log, addr: u32) -> Vec<Vec<u32>> {
    log.iter()
        .filter(|(a, _)| *a == addr)
        .map(|(_, args)| args.clone())
        .collect()
}

pub(super) fn zone_with_height(e: &mut Engine, height: f32) -> u32 {
    let zone = e.mem.alloc(0x20);
    e.mem.set_u32(zone + 0x18, height.to_bits());
    zone
}

fn st0(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

fn double_words(value: f64) -> Vec<u32> {
    let raw = value.to_bits();
    vec![raw as u32, (raw >> 32) as u32]
}

fn item_list(e: &mut Engine, items: &[u32]) -> u32 {
    let head = e.mem.alloc(8);
    let mut node = head;
    for (index, item) in items.iter().enumerate() {
        e.mem.set_u32(node, *item);
        if index + 1 < items.len() {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
    head
}

fn loaded_data(e: &mut Engine, this: u32) -> u32 {
    let loaded = e.mem.alloc(0x20);
    e.mem.set_u32(this + 0x64, loaded);
    loaded
}

fn loaded_model_world(e: &mut Engine) {
    stub(
        e,
        &[
            0x0045_3860,
            0x0056_c880,
            0x0056_c8f0,
            0x0056_eab0,
            0x0056_f140,
            0x0056_d7e0,
            0x0086_a830,
            0x0056_4c60,
            0x00c6_a350,
            0x0062_b8d0,
            0x0045_bb20,
            0x004a_3c90,
        ],
    );
    stub(
        e,
        &[
            0x0045_0ff0,
            0x0045_23c0,
            0x0045_23e0,
            0x0045_2440,
            0x0041_fbe0,
            0x0056_4c10,
            0x0042_ce10,
            0x0045_8900,
            0x004b_5260,
            0x0056_0d80,
            0x00c8_12d0,
            0x0044_ddc0,
            0x0062_0b80,
            0x009d_9f40,
            0x0051_7690,
            0x0045_43c0,
        ],
    );
}

fn n037_engine(e: &mut Engine) {
    let slots: Vec<u32> = (0..0x40).map(|i| SLOT_TARGET + 4 * i).collect();
    e.put_vtable(VTABLE, &slots);
    for i in 0..0x40 {
        e.register_double(SLOT_TARGET + 4 * i, |_, _| Ret::default());
    }
    for addr in [
        MARK_AS_CHANGED,
        CONSTRUCT_MULTI_BOUND,
        SET_NODE_MEMBER,
        NODE_UPDATE_PROPERTIES,
        ZERO_POINT,
        EFFECTS_NI_OBJECT_DESTRUCT,
        EXTRA_NI_POINTER_DESTRUCT,
        OPERATOR_DELETE_SIZED,
        EFFECTS_NI_OBJECT_CONSTRUCT,
        MULTI_BOUND_SHAPE_CONSTRUCT,
        FRUSTUM_PLANES_CONSTRUCT,
        VECTOR_CONSTRUCTOR,
        BOUND_CENTER_ADDRESS,
        COLOR_SET,
        FROM_EULER_ANGLES,
        SET_ROTATION_4396B0,
        POINT3_SCALE_IN_PLACE,
    ] {
        e.register_double(addr, |_, _| Ret::default());
    }
    e.register_double(NI_POINTER_GET, |e, a| ret(e.mem.u32(a[0])));
    e.register_double(EXTRA_NI_POINTER_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(EXTRA_NI_POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(GEOMETRY_DATA, |_, a| ret(a[0]));
    e.register_double(REFERENCE_GET_BASE_FORM, |e, a| ret(e.mem.u32(a[0])));
    e.register_double(GET_PROCESS_KIND, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register_double(VECTOR_MAGNITUDE, |_, a| {
        st0(f64::from(f32::from_bits(a[0])).abs())
    });
    e.register_double(VECTOR3_CONSTRUCT, |e, a| {
        for i in 0..3 {
            e.mem.set_u32(a[0] + 4 * i, a[1 + i as usize]);
        }
        ret(a[0])
    });
    e.register_double(POINT2_SET, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u32(a[0] + 4, a[2]);
        ret(a[0])
    });
    e.register_double(NODE_ALLOCATE, |e, a| ret(e.mem.alloc(a[0])));
    e.register_double(EXTRA_OPERATOR_NEW, |e, a| ret(e.mem.alloc(a[0])));
    e.map(WORLD_ORIGIN, 0x10);
    e.map(IDENTITY_ROTATION, 0x24);
    for vtable in [
        BGS_PRIMITIVE_PLANE_VTABLE,
        BGS_PRIMITIVE_BOX_VTABLE,
        SPHERE_VTABLE,
    ] {
        e.put_vtable(vtable, &slots[..0x10]);
    }
}

fn start_log(e: &mut Engine) {
    e.call_log = Some(vec![]);
}

fn n037_calls_to(e: &Engine, addr: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|c| c.0 == addr)
        .map(|c| c.1.clone())
        .collect()
}

fn extra_calls(e: &Engine, addr: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(called, _)| *called == addr)
        .map(|(_, words)| words.clone())
        .collect()
}

fn shape_doubles(e: &mut Engine) {
    stub(
        e,
        &[
            0x0043_d410,
            0x0056_ded0,
            0x0056_df80,
            0x00ca_4120,
            0x00ca_36a0,
        ],
    );
    matrix_helpers(e);
    returns(e, 0x0043_b610, 0);
}

fn matrix_helpers(e: &mut Engine) {
    e.register_double(0x004b_4cf0, |_, a| (a[0] + a[1] * 16).into_ret());
    e.register_double(0x0056_0d30, |_, a| (a[0] + a[1] * 4).into_ret());

    e.register_double(0x0068_15c0, |_, a| a[0].into_ret());
    e.register_double(0x0053_8f40, |e, a| {
        for i in 0..4 {
            e.mem.set_u32(a[0] + 4 * i, 0);
        }
        Ret::default()
    });
    e.register_double(0x004a_3f10, |e, a| {
        for i in 0..4 {
            let v = e.mem.u32(a[1] + 4 * i);
            e.mem.set_u32(a[0] + 4 * i, v);
        }
        Ret::default()
    });
}

fn world(e: &mut Engine) {
    for (address, length) in [
        (LIST_OWNER, 4),
        (CURRENT_TIME, 4),
        (ZERO, 8),
        (ONE, 8),
        (NOT_STARTED_LIMIT, 8),
        (NOT_STARTED, 4),
        (VTABLE_FORM_INSTANCE, 0x2000),
    ] {
        e.map(address, length);
    }
    e.mem.set_f64(ZERO, 0.0);
    e.mem.set_f64(ONE, 1.0);
    e.mem.set_f64(NOT_STARTED_LIMIT, -10000.0);
    e.mem.set_f32(NOT_STARTED, -10000.0);
    e.mem.set_f32(CURRENT_TIME, 7.5);
    let owner = e.mem.alloc(0x80);
    e.mem.set_u32(LIST_OWNER, owner);
    for vtable in [VTABLE_FORM_INSTANCE, VTABLE_PLAIN_INSTANCE] {
        e.mem.set_u32(vtable + SLOT_TARGET_PREPARE, TARGET_PREPARE);
        e.mem.set_u32(vtable + SLOT_NAME, NAME_OF);
    }
    e.mem
        .set_u32(VTABLE_FORM_INSTANCE + SLOT_AS_FORM, AS_FORM_ITSELF);
    e.mem
        .set_u32(VTABLE_PLAIN_INSTANCE + SLOT_AS_FORM, AS_FORM_NULL);
    e.register_double(AS_FORM_ITSELF, |_, a| effects_ret(a[0]));
    e.register_double(AS_FORM_NULL, |_, _| effects_ret(0));
    e.register_double(TARGET_PREPARE, nothing);
    e.register_double(NAME_OF, |_, a| effects_ret(a[0] + 0x1000));
    e.register_double(EFFECTS_NI_OBJECT_CONSTRUCT, |_, a| effects_ret(a[0]));
    e.register_double(EFFECTS_NI_OBJECT_DESTRUCT, nothing);
    e.register_double(EXTRA_NI_POINTER_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        effects_ret(a[0])
    });
    e.register_double(EXTRA_NI_POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        effects_ret(a[0])
    });
    e.register_double(NI_POINTER_ASSIGN_FROM, |e, a| {
        let value = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], value);
        effects_ret(a[0])
    });
    e.register_double(EXTRA_NI_POINTER_DESTRUCT, nothing);
    e.register_double(NODE_ALLOCATE, |e, a| effects_ret(e.mem.alloc(a[0])));
    e.register_double(OPERATOR_DELETE_SIZED, nothing);
    e.register_double(FORMAT_STRING, nothing);
    e.register_double(LIST_OF_OWNER, |_, a| effects_ret(a[0] + 0x6c));
    e.register_double(BOUND_CENTER_ADDRESS, |_, a| effects_ret(a[0]));
    e.register_double(NI_POINTER_GET, |e, a| effects_ret(e.mem.u32(a[0])));
    e.register_double(LIST_NODE_NEXT, |e, a| effects_ret(e.mem.u32(a[0] + 4)));
    e.register_double(LIST_REMOVE, list_remove);
    e.register_double(LIST_ADD, list_add);
    e.register_double(FORM_IS_EXPIRED, |_, _| effects_ret(1));
    e.register_double(APPLY_FORM_WEATHER, nothing);
    e.register_double(APPLY_FORM, nothing);
    e.register_double(APPLY_FORM_BLEND, nothing);
    e.register_double(GET_FIELD_1C, |e, a| effects_ret(e.mem.u32(a[0] + 0x1c)));
    e.register_double(GET_FIELD_18, |e, a| effects_ret(e.mem.u32(a[0] + 0x18)));
    e.register_double(GET_FIELD_0C, |e, a| effects_ret(e.mem.u32(a[0] + 0xc)));
    e.register_double(EFFECT_MANAGER, |_, _| effects_ret(0x4141));
    e.register_double(NODE_GET_WORLD_BOUND, |_, _| effects_ret(0x7777));
    for manager_call in [
        MANAGER_DOF_WITHOUT_TARGET,
        MANAGER_DOF_WITH_TARGET,
        MANAGER_RB_WITHOUT_TARGET,
        MANAGER_RB_WITH_TARGET,
        MANAGER_DRB_WITHOUT_TARGET,
        MANAGER_DRB_WITH_TARGET,
    ] {
        e.register_double(manager_call, nothing);
    }
    e.register_double(EFFECTS_AUDIO_INSTANCE, |_, _| effects_ret(0xa0d1));
    e.register_double(AUDIO_HANDLE_BY_ID, |_, a| effects_ret(a[1]));
    e.register_double(PLAY_SOUND_HANDLE, |_, _| effects_ret(1));
    e.register_double(EXTRA_SOUND_HANDLE_DESTRUCT, nothing);
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn list_add(e: &mut Engine, a: &[u32]) -> Ret {
    let mut node = a[0];
    let item = e.mem.u32(a[1]);
    if e.mem.u32(node) == 0 && e.mem.u32(node + 4) == 0 {
        e.mem.set_u32(node, item);
    } else {
        while e.mem.u32(node + 4) != 0 {
            node = e.mem.u32(node + 4);
        }
        let fresh = e.mem.alloc(8);
        e.mem.set_u32(fresh, item);
        e.mem.set_u32(node + 4, fresh);
    }
    effects_ret(1)
}

fn list_remove(e: &mut Engine, a: &[u32]) -> Ret {
    let node = a[0];
    let item = e.mem.u32(a[1]);
    if e.mem.u32(node) == item {
        let next = e.mem.u32(node + 4);
        if next != 0 {
            let next_item = e.mem.u32(next);
            let next_next = e.mem.u32(next + 4);
            e.mem.set_u32(node, next_item);
            e.mem.set_u32(node + 4, next_next);
        } else {
            e.mem.set_u32(node, 0);
        }
    }
    effects_ret(1)
}

fn faction_list(e: &mut Engine, entries: &[(u32, u8)]) -> u32 {
    let head = e.mem.alloc(8);
    let mut node = head;
    for (index, (faction, rank)) in entries.iter().enumerate() {
        let entry = e.mem.alloc(8);
        e.mem.set_u32(entry, *faction);
        e.mem.set_u8(entry + 4, *rank);
        e.mem.set_u32(node, entry);
        if index + 1 < entries.len() {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
    head
}

fn prepare_equal_float_lanes_compares_four_floats(e: &mut Engine, stage: u32) -> Vec<u32> {
    b008_engine(e, false);
    let a = e.mem.alloc(16);
    let b = e.mem.alloc(16);
    for i in 0..4 {
        e.mem.set_f32(a + 4 * i, i as f32);
        e.mem.set_f32(b + 4 * i, i as f32);
    }
    if stage == 0 {
        return args![a, b].to_vec();
    }

    e.call(0x004a_4cc0, &args![a, b]);
    e.mem.set_f32(b + 0xc, 9.0);
    if stage == 1 {
        return args![a, b].to_vec();
    }

    e.call(0x004a_4cc0, &args![a, b]);
    e.mem.set_f32(b + 0xc, 3.0);
    e.mem.set_f32(a, f32::NAN);
    e.mem.set_f32(b, f32::NAN);
    args![a, b].to_vec()
}

fn prepare_accepts_sound_reference_accepts_the_sound_carrying_types(e: &mut Engine) -> Vec<u32> {
    engine2(e);
    for kind in 0u8..0x80 {
        let this = refr(e, kind, &[]);
        let _ = matches!(
            kind,
            0x0d | 0x15 | 0x17 | 0x1b | 0x1c | 0x1e | 0x1f | 0x20 | 0x22 | 0x23 | 0x2b
        );
        e.call(0x0057_a2f0, &args![this]);
    }
    let without_base = object_with(e, 0x100, &[]);
    args![without_base].to_vec()
}

fn prepare_occlusion_plane_and_portal_from_the_plane(e: &mut Engine, stage: u32) -> Vec<u32> {
    n037_engine(e);
    let this = e.mem.alloc(0x34);
    e.mem.set_u32(this + 0x18, f(4.0));
    e.mem.set_u32(this + 0x20, f(6.0));
    if stage == 0 {
        return ([this]).to_vec();
    }

    let _ = e.call(0x004a_5f50, &[this]).u32();

    if stage == 1 {
        return ([this]).to_vec();
    }

    let _ = e.call(0x004a_6150, &[this]).u32();

    e.register_double(NODE_ALLOCATE, |_, _| ret(0));
    if stage == 2 {
        return ([this]).to_vec();
    }

    e.call(0x004a_5f50, &[this]);
    ([this]).to_vec()
}

fn prepare_combat_style_compare_asks_the_base_then_the_style(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    session_engine(e);
    e.register_double(BS_EXTRA_DATA_COMPARE, |_, _| Ret::default());
    let this = dirty_object(e, 0x10);
    let same = dirty_object(e, 0x10);
    let other = dirty_object(e, 0x10);
    e.mem.set_u32(this + 0xc, 0x1234);
    e.mem.set_u32(same + 0xc, 0x1234);
    e.mem.set_u32(other + 0xc, 0x5678);
    extra_start_log(e);
    if stage == 0 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x0043_7300, &args![this, 0u32]);
    if stage == 1 {
        return args![this, same].to_vec();
    }

    e.call(0x0043_7300, &args![this, same]);
    if stage == 2 {
        return args![this, other].to_vec();
    }

    e.call(0x0043_7300, &args![this, other]);
    let _ = extra_calls(e, EXTRA_DYNAMIC_CAST);

    e.register_double(BS_EXTRA_DATA_COMPARE, |_, _| extra_ret(1));
    args![this, same].to_vec()
}

fn prepare_temp_constructor_stores_the_duration(e: &mut Engine) -> Vec<u32> {
    world(e);
    let this = e.mem.alloc(0x20);
    let target = e.mem.alloc(0x10);
    record(e);
    args![this, -3.0f32, 0.9f32, target, 6.0f32].to_vec()
}

fn prepare_sphere_is_inside_and_colour(e: &mut Engine, stage: u32) -> Vec<u32> {
    n037_engine(e);
    let this = e.mem.alloc(0x34);
    e.mem.set_u32(this + 0x18, f(2.0));
    let p = e.mem.alloc(0xc);
    e.mem.set_u32(p, f(1.0));
    if stage == 0 {
        return ([this, p]).to_vec();
    }

    e.call(0x004a_7240, &[this, p]);
    e.mem.set_u32(p + 4, f(2.0));
    if stage == 1 {
        return ([this, p]).to_vec();
    }

    e.call(0x004a_7240, &[this, p]);
    let color = e.mem.alloc(0x10);
    e.mem.set_u32(color + 0xc, f(0.5));
    if stage == 2 {
        return ([this, color]).to_vec();
    }

    e.call(0x004a_7830, &[this, color]);

    let geometry = geometry(e, 0x70);
    e.mem.set_u32(this + 0x24, geometry);
    ([this, color]).to_vec()
}

fn prepare_faction_set_rank_changes_only_existing_entries(e: &mut Engine, stage: u32) -> Vec<u32> {
    session_engine(e);
    let list = faction_list(e, &[(0xa1, 2), (0xa2, 5)]);
    let this = faction_changes_with(e, list);
    if stage == 0 {
        return args![this, 0xa1u32, 9u32].to_vec();
    }

    e.call(0x0043_6f20, &args![this, 0xa1u32, 9u32]);
    if stage == 1 {
        return args![this, 0xa9u32, 9u32].to_vec();
    }

    e.call(0x0043_6f20, &args![this, 0xa9u32, 9u32]);

    let bare = faction_changes_with(e, 0);
    args![bare, 0xa1u32, 9u32].to_vec()
}

fn prepare_form_trigger_starts_an_instance_lists_it_and_plays_the_sound(
    e: &mut Engine,
) -> Vec<u32> {
    world(e);
    let form = form_with_sound(e, 0x1c, 0x77);
    let target = plain_instance(e);
    record(e);
    args![form, 0.75f32, target].to_vec()
}

fn prepare_form_trigger_without_a_form_or_a_sound(e: &mut Engine, stage: u32) -> Vec<u32> {
    world(e);
    record(e);
    if stage == 0 {
        return args![0u32, 1.0f32, 0u32].to_vec();
    }

    e.call(0x005299a0, &args![0u32, 1.0f32, 0u32]);

    let form = e.mem.alloc(0x40);
    record(e);
    args![form, 1.0f32, 0u32].to_vec()
}

fn prepare_form_trigger_with_a_failed_allocation_lists_a_null_pointer(e: &mut Engine) -> Vec<u32> {
    world(e);
    e.register_double(NODE_ALLOCATE, |_, _| effects_ret(0));
    let form = e.mem.alloc(0x40);
    args![form, 1.0f32, 0u32].to_vec()
}

fn prepare_radio_data_compare_compares_the_sixteen_bytes(e: &mut Engine, stage: u32) -> Vec<u32> {
    session_engine(e);
    e.register_double(BS_EXTRA_DATA_COMPARE, |_, _| Ret::default());
    e.register_double(MEMCMP, |e, a| {
        let differs = (0..a[2]).any(|i| e.mem.u8(a[0] + i) != e.mem.u8(a[1] + i));
        extra_ret(differs as u32)
    });
    let this = dirty_object(e, 0x1c);
    let same = dirty_object(e, 0x1c);
    let other = dirty_object(e, 0x1c);
    e.mem.set_u8(other + 0xc + 15, 1);
    extra_start_log(e);
    if stage == 0 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x0043_7290, &args![this, 0u32]);
    if stage == 1 {
        return args![this, same].to_vec();
    }

    e.call(0x0043_7290, &args![this, same]);
    if stage == 2 {
        return args![this, other].to_vec();
    }

    e.call(0x0043_7290, &args![this, other]);
    let _ = extra_calls(e, EXTRA_DYNAMIC_CAST);

    e.register_double(BS_EXTRA_DATA_COMPARE, |_, _| extra_ret(1));
    args![this, same].to_vec()
}

fn prepare_faction_changes_constructor_makes_an_empty_list(e: &mut Engine) -> Vec<u32> {
    session_engine(e);
    let this = dirty_object(e, 0x10);
    extra_start_log(e);
    args![this].to_vec()
}

fn prepare_ammo_compare_checks_the_count_and_the_ammo(e: &mut Engine, stage: u32) -> Vec<u32> {
    session_engine(e);
    e.register_double(BS_EXTRA_DATA_COMPARE, |_, _| Ret::default());
    let make = |e: &mut Engine, ammo: u32, count: u32| {
        let object = dirty_object(e, 0x14);
        e.mem.set_u32(object + 0xc, ammo);
        e.mem.set_u32(object + 0x10, count);
        object
    };
    let this = make(e, 0x10, 5);
    let same = make(e, 0x10, 5);
    let other_ammo = make(e, 0x11, 5);
    let other_count = make(e, 0x10, 6);
    if stage == 0 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x0043_73c0, &args![this, 0u32]);
    if stage == 1 {
        return args![this, same].to_vec();
    }

    e.call(0x0043_73c0, &args![this, same]);
    if stage == 2 {
        return args![this, other_ammo].to_vec();
    }

    e.call(0x0043_73c0, &args![this, other_ammo]);
    if stage == 3 {
        return args![this, other_count].to_vec();
    }

    e.call(0x0043_73c0, &args![this, other_count]);
    e.register_double(BS_EXTRA_DATA_COMPARE, |_, _| extra_ret(1));
    args![this, same].to_vec()
}

fn prepare_color_box_vertices_paints_every_vertex_of_both_geometries(e: &mut Engine) -> Vec<u32> {
    color_engine(e, 0x900, 0, 3);
    let colors = e.mem.alloc(0x40);
    e.register_double(GET_PROCESS_KIND, move |_, _| colors.into_ret());
    let this = e.mem.alloc(0x34);
    let color = e.mem.alloc(16);
    e.mem.set_f32(color, 1.0);
    args![this, color].to_vec()
}

fn prepare_say_topic_info_once_a_day_constructor_builds_a_list(e: &mut Engine) -> Vec<u32> {
    session_engine(e);
    e.register_double(EXTRA_OPERATOR_NEW, |e, a| extra_ret(e.mem.alloc(a[0])));
    let this = dirty_object(e, 0x10);
    extra_start_log(e);
    args![this].to_vec()
}

fn prepare_base_constructor_stores_the_arguments_and_quiets_nans(e: &mut Engine) -> Vec<u32> {
    world(e);
    let this = e.mem.alloc(0x1c);
    let target = e.mem.alloc(0x10);
    let signalling = f32::from_bits(0x7fa0_0000);
    record(e);
    args![this, signalling, 2.5f32, target].to_vec()
}

fn prepare_dof_print_info_writes_distance_range_and_strength(e: &mut Engine) -> Vec<u32> {
    world(e);
    let this = effect_instance(e, 0x30);
    e.mem.set_f32(this + 0x20, 100.0);
    e.mem.set_f32(this + 0x24, 20.0);
    record(e);
    args![this, 0x9000u32].to_vec()
}

fn prepare_faction_set_or_add_rank_adds_a_missing_entry(e: &mut Engine, stage: u32) -> Vec<u32> {
    session_engine(e);
    let list = faction_list(e, &[(0xa1, 2)]);
    let this = faction_changes_with(e, list);
    if stage == 0 {
        return args![this, 0xa1u32, 7u32].to_vec();
    }

    e.call(0x0043_6f80, &args![this, 0xa1u32, 7u32]);
    args![this, 0xa5u32, 4u32].to_vec()
}

fn prepare_dof_constructor_stores_the_depth_of_field_settings(e: &mut Engine) -> Vec<u32> {
    world(e);
    let this = e.mem.alloc(0x30);
    let target = e.mem.alloc(0x10);
    args![this, 0.9f32, -3.0f32, 2u32, 100.0f32, 20.0f32, 0.4f32, target, 6.0f32].to_vec()
}

fn prepare_stop_removes_every_entry_of_the_instance(e: &mut Engine) -> Vec<u32> {
    world(e);
    let wanted = e.mem.alloc(0x20);
    let other = e.mem.alloc(0x20);
    set_list(e, &[wanted, other, wanted]);
    record(e);
    args![wanted].to_vec()
}

fn prepare_stop_without_a_match_leaves_the_list(e: &mut Engine) -> Vec<u32> {
    world(e);
    let other = e.mem.alloc(0x20);
    set_list(e, &[other]);
    record(e);
    args![0x1234u32].to_vec()
}

fn prepare_delete_loaded_data_deletes_the_loaded_data(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine3(e);
    stub(e, &[0x0066_b0d0, 0x0045_cec0, OPERATOR_DELETE]);
    let this = e.mem.alloc(0x100);
    start_log(e);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0057_c300, &args![this]);

    let loaded = e.mem.alloc(0x20);
    e.mem.set_u32(this + 0x64, loaded);
    start_log(e);
    args![this].to_vec()
}

fn prepare_next_matching_word_scans_from_the_cursor_until_the_predicate_holds(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine3(e);

    e.register_double(0x0057_cbe0, |e, a| {
        let entry = e.mem.u32(a[1]);
        e.mem
            .set_u32(a[1], if entry >= 0x30 { 0 } else { entry + 0x10 });
        entry.into_ret()
    });
    e.register_double(0x004b_0460, |_, a| (a[1] == a[0]).into_ret());
    let this = e.mem.alloc(8);
    e.mem.set_u32(this, 0x10);
    if stage == 0 {
        return args![this, 0x20u32, 0u32].to_vec();
    }

    e.call(0x0057_c6a0, &args![this, 0x20u32, 0u32]);
    if stage == 1 {
        return args![this, 0x30u32, 0x20u32].to_vec();
    }

    e.call(0x0057_c6a0, &args![this, 0x30u32, 0x20u32]);
    if stage == 2 {
        return args![this, 0x99u32, 0u32].to_vec();
    }

    e.call(0x0057_c6a0, &args![this, 0x99u32, 0u32]);

    e.mem.set_u32(this, 0);
    args![this, 0x20u32, 0u32].to_vec()
}

fn prepare_has_addon_nodes_searches_the_tree(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let leaf = node(e, &[]);
    let root = node(e, &[leaf]);
    returns(e, 0x0045_3470, 0);
    if stage == 0 {
        return args![root].to_vec();
    }

    e.call(0x0057_8400, &args![root]);
    if stage == 1 {
        return args![0u32].to_vec();
    }

    e.call(0x0057_8400, &args![0u32]);

    returns(e, 0x0045_3470, 0);
    if stage == 2 {
        return args![root].to_vec();
    }

    e.call(0x0057_8400, &args![root]);
    e.register_double(0x0045_3470, move |_, a| Ret {
        eax: u32::from(a[0] == leaf),
        ..Ret::default()
    });
    if stage == 3 {
        return args![root].to_vec();
    }

    e.call(0x0057_8400, &args![root]);

    e.register_double(0x0045_3470, move |_, a| Ret {
        eax: u32::from(a[0] == root),
        ..Ret::default()
    });
    start_log(e);
    args![root].to_vec()
}

fn prepare_friend_hits_remove_old_hits_removes_only_the_older_than_the_setting(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    hits_engine(e, 100.0, 5.0, 20.0);

    let this = friend_hits_with(e, &[10.0, 95.0, 80.0, 99.0, 40.0]);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0043_5e40, &args![this]);

    let run = friend_hits_with(e, &[1.0, 2.0, 3.0, 99.0]);
    args![run].to_vec()
}

fn prepare_friend_hits_remove_old_hits_keeps_everything_when_unordered(e: &mut Engine) -> Vec<u32> {
    hits_engine(e, 100.0, 5.0, f32::NAN);
    let this = friend_hits_with(e, &[1.0, 2.0]);
    args![this].to_vec()
}

fn prepare_default_form_constructor_clears_the_instance(e: &mut Engine) -> Vec<u32> {
    world(e);
    let this = e.mem.alloc(0x30);
    for offset in (4..0x30).step_by(4) {
        e.mem.set_u32(this + offset, 0xdead_beef);
    }
    record(e);
    args![this].to_vec()
}

fn prepare_form_constructor_stores_the_form_and_clears_the_blend(e: &mut Engine) -> Vec<u32> {
    world(e);
    let this = e.mem.alloc(0x30);
    for offset in (0x1c..0x30).step_by(4) {
        e.mem.set_u32(this + offset, 0xdead_beef);
    }
    let target = e.mem.alloc(0x10);
    args![this, 0xf0f0u32, -5.0f32, 0.75f32, target].to_vec()
}

fn prepare_rb_print_info_writes_the_ramps_and_the_strength(e: &mut Engine) -> Vec<u32> {
    world(e);
    let this = effect_instance(e, 0x38);
    for (offset, value) in [(0x20, 1.0f32), (0x24, 2.0), (0x28, 3.0), (0x2c, 4.0)] {
        e.mem.set_f32(this + offset, value);
    }
    record(e);
    args![this, 0x9000u32].to_vec()
}

fn prepare_primitive_factories(e: &mut Engine) -> Vec<u32> {
    n037_engine(e);
    e.mem.map(FLOAT_TWO, 4);
    e.mem.set_u32(FLOAT_TWO, f(2.0));
    e.mem.map(FLOAT_HALF, 4);
    e.mem.set_u32(FLOAT_HALF, f(0.5));
    e.mem.map(DOUBLE_HALF, 8);
    e.mem.set_u64(DOUBLE_HALF, 0.5f64.to_bits());
    e.register_double(POINT3_SCALED, |e, a| {
        let factor = f32::from_bits(a[2]);
        for i in 0..3 {
            let v = e.mem.f32(a[0] + 4 * i) * factor;
            e.mem.set_u32(a[1] + 4 * i, v.to_bits());
        }
        ret(a[1])
    });
    e.register_double(GET_SIZE_413FC0, |e, a| {
        for i in 0..3 {
            let v = e.mem.u32(a[0] + 0x18 + 4 * i);
            e.mem.set_u32(a[1] + 4 * i, v);
        }
        ret(a[1])
    });
    e.register_double(GET_COLOR_413F90, |_, _| Ret::default());
    e.register_double(LIST_NODE_NEXT, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register_double(GET_RADIUS_4A7BD0, |e, a| {
        st0(f64::from(e.mem.f32(a[0] + 0x18)))
    });
    let source = e.mem.alloc(0x34);
    e.mem.set_u32(source + 0x18, f(1.0));
    e.mem.set_u32(source + 0x1c, f(2.0));
    e.mem.set_u32(source + 0x20, f(3.0));

    e.mem.set_u32(source + 4, 3);
    let _ = e.call(0x004a_4d40, &[source]).u32();

    e.mem.set_u32(source + 4, 1);
    let _ = e.call(0x004a_4d40, &[source]).u32();

    e.mem.set_u32(source + 4, 2);
    e.mem.set_u32(source + 0x18, f(-4.0));
    let sphere = e.call(0x004a_4d40, &[source]).u32();

    e.mem.set_u32(source + 4, 9);
    e.call(0x004a_4d40, &[source]);
    ([sphere, 0x77]).to_vec()
}

fn prepare_visit_valid_nodes_visits_the_nodes_it_accepts(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let leaf = node(e, &[]);
    let root = node(e, &[leaf]);
    e.register_double(0x0057_0ea0, move |_, a| Ret {
        eax: u32::from(a[0] == root),
        ..Ret::default()
    });
    returns(e, 0x0045_3a70, 0x6000);
    stub(e, &[0x00ad_8570]);
    start_log(e);
    if stage == 0 {
        return args![root].to_vec();
    }

    e.call(0x0057_8250, &args![root]);
    let _log = take_log(e);

    e.register_double(0x0057_0ea0, move |_, a| Ret {
        eax: u32::from(a[0] == leaf),
        ..Ret::default()
    });
    start_log(e);
    if stage == 1 {
        return args![root].to_vec();
    }

    e.call(0x0057_8250, &args![root]);
    let _ = take_log(e);
    args![0u32].to_vec()
}

fn prepare_transformed_node_position_an_unrotated_node_uses_the_zero_extent(
    e: &mut Engine,
) -> Vec<u32> {
    let c = bound_case(e, 0.0, false);
    let this = e.mem.alloc(8);
    start_log(e);
    args![this, c.node].to_vec()
}

fn prepare_transformed_node_position_a_quarter_turn_swaps_the_first_two_extent_components(
    e: &mut Engine,
) -> Vec<u32> {
    let c = bound_case(e, 1.570_796_4, true);
    let this = e.mem.alloc(8);
    args![this, c.node].to_vec()
}

fn prepare_transformed_node_position_a_negative_angle_is_wrapped_before_the_tests(
    e: &mut Engine,
) -> Vec<u32> {
    let c = bound_case(e, -1.570_796_4, true);
    let this = e.mem.alloc(8);
    args![this, c.node].to_vec()
}

fn prepare_transformed_node_position_any_other_rotation_makes_a_new_bound(
    e: &mut Engine,
) -> Vec<u32> {
    let c = bound_case(e, 1.0, true);
    let this = e.mem.alloc(8);
    start_log(e);
    args![this, c.node].to_vec()
}

fn prepare_transformed_node_position_a_single_child_gives_the_centre_and_trees_stop_at_the_first_hit(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let c = bound_case(e, 0.0, false);

    let child = object_with(e, 0x80, &[(0x0c, AS_NODE_SELF)]);
    e.mem.set_u32(c.node + 0x20, 1);
    e.mem.set_u32(c.node + 0x24, child);
    e.mem.set_f32(child + 0x40, 9.0);
    e.mem.set_f32(child + 0x44, 8.0);
    e.mem.set_f32(child + 0x48, 7.0);
    let this = e.mem.alloc(8);
    if stage == 0 {
        return args![this, c.node].to_vec();
    }

    e.call(0x0057_bd80, &args![this, c.node]);

    let d = bound_case(e, 0.0, false);
    let second = object_with(e, 0x80, &[(0x0c, AS_NODE_SELF), (0xbc, NODE_DONE)]);
    e.mem.set_u32(second + 0x7c, 1);
    e.mem.set_u32(second + 0x44, d.owner);
    let plain = object_with(e, 0x80, &[(0x0c, AS_NODE_SELF)]);
    e.mem.set_u32(plain + 0x20, 3);
    let miss = object_with(e, 0x80, &[(0x0c, AS_NODE_SELF)]);
    e.mem.set_u32(plain + 0x24, miss);
    e.mem.set_u32(plain + 0x28, d.node);
    e.mem.set_u32(plain + 0x2c, second);
    let this = e.mem.alloc(8);
    start_log(e);
    if stage == 1 {
        return args![this, plain].to_vec();
    }

    e.call(0x0057_bd80, &args![this, plain]);
    let _ = take_log(e);

    e.mem.set_u32(plain + 0x20, 1);
    if stage == 2 {
        return args![this, plain].to_vec();
    }

    e.call(0x0057_bd80, &args![this, plain]);
    args![this, 0u32].to_vec()
}

fn prepare_actor_process_check_an_actor_without_a_process_only_brackets_the_call(
    e: &mut Engine,
) -> Vec<u32> {
    say_engine(e);
    returns(e, 0x008d_8520, 0);
    let this = refr(e, 0x30, &[(0x100, RETURNS_TRUE), (0xd0, SAY_SLOT_D0)]);
    start_log(e);
    args![this, 0x77u32, 1u8, 0u32].to_vec()
}

fn prepare_actor_process_check_an_actor_runs_the_topic_and_shows_the_subtitle(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    say_engine(e);
    let player = 0x00a1_a1a1;
    e.set_global(GLOBAL_PLAYER, player);
    let response = 0xc000;
    let process = object_with(
        e,
        0x40,
        &[
            (0x30c, RETURNS_TRUE),
            (0x2a4, SAY_SLOT_START),
            (0x248, SAY_SLOT_RESPONSE),
            (0x24c, SAY_SLOT_AFTER),
            (0x1dc, SAY_SLOT_LINE),
        ],
    );
    returns(e, SAY_SLOT_RESPONSE, response);
    returns(e, 0x008d_8520, process);
    returns(e, 0x0061_b320, 0x6666);
    returns(e, 0x0083_c820, 0xc100);
    let text = e.mem.alloc(8);
    let holder = e.mem.alloc(8);
    e.mem.set_u32(holder, text);
    returns(e, 0x0068_15c0, holder);
    stub(e, &[0x0042_ed30, 0x0055_d520, SPRINTF]);
    returns(e, 0x0055_d520, 0x4e4e);
    returns(e, 0x0070_3150, 0);
    let position = e.mem.alloc(16);
    e.mem.set_f32(position, 1.0);
    e.mem.set_f32(position + 4, 2.0);
    e.mem.set_f32(position + 8, 3.0);
    returns(e, SAY_SLOT_POSITION, position);
    returns(e, SAY_SLOT_INTERRUPT, 0);
    let this = refr(
        e,
        0x30,
        &[
            (0x100, RETURNS_TRUE),
            (0xd0, SAY_SLOT_D0),
            (0x22c, RETURNS_FALSE),
            (0x214, SAY_SLOT_INTERRUPT),
            (0x1f4, SAY_SLOT_POSITION),
        ],
    );
    start_log(e);
    if stage == 0 {
        return args![this, 0x77u32, 1u8, 0u32].to_vec();
    }

    e.call(0x0057_b7c0, &args![this, 0x77u32, 1u8, 0u32]);
    let _ = take_log(e);

    let _ = e.global::<u32>(GLOBAL_PLAYER);

    returns(e, 0x0070_3150, 1);
    start_log(e);
    args![this, 0x77u32, 1u8, 0u32].to_vec()
}

fn prepare_actor_process_check_other_references_start_the_line_through_virtual_13c(
    e: &mut Engine,
) -> Vec<u32> {
    say_engine(e);
    let player = 0x00a1_a1a1;
    e.set_global(GLOBAL_PLAYER, player);
    returns(e, SAY_SLOT_MODEL, 0x3d3d);
    let dialogue = e.mem.alloc(0x20);
    e.mem.set_u32(dialogue + 0x0c, 0xd1d1);
    returns(e, 0x0061_b320, dialogue);
    let this = refr(
        e,
        0x30,
        &[
            (0xd0, SAY_SLOT_D0),
            (0x1d0, SAY_SLOT_MODEL),
            (0xfc, RETURNS_TRUE),
            (0x13c, SAY_SLOT_LINE),
        ],
    );
    e.mem.set_u32(this + 0x0c, 0xf0f0);
    start_log(e);
    args![this, 0x77u32, 0u8, 0u32].to_vec()
}

fn prepare_actor_process_check_a_reference_without_a_model_asks_its_owner(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    say_engine(e);
    returns(e, SAY_SLOT_MODEL, 0);
    returns(e, 0x005e_3fa0, 0);
    let this = refr(
        e,
        0x30,
        &[
            (0xd0, SAY_SLOT_D0),
            (0x1d0, SAY_SLOT_MODEL),
            (0xfc, RETURNS_TRUE),
        ],
    );
    let owner = object_with(e, 0x40, &[(0x1d0, SAY_SLOT_OWNER_MODEL)]);
    returns(e, SAY_SLOT_OWNER_MODEL, 0);
    returns(e, 0x005e_3fa0, owner);
    start_log(e);
    if stage == 0 {
        return args![this, 0x77u32, 0u8, 0u32].to_vec();
    }

    e.call(0x0057_b7c0, &args![this, 0x77u32, 0u8, 0u32]);
    let _ = take_log(e);

    let this = refr(
        e,
        0x30,
        &[
            (0xd0, SAY_SLOT_D0),
            (0x1d0, SAY_SLOT_MODEL),
            (0xfc, SAY_SLOT_PREDICATE),
        ],
    );
    returns(e, SAY_SLOT_PREDICATE, 0);
    start_log(e);
    args![this, 0x77u32, 0u8, 0u32].to_vec()
}

fn prepare_faction_expel_marks_an_existing_entry(e: &mut Engine) -> Vec<u32> {
    session_engine(e);
    let list = faction_list(e, &[(0xa1, 2), (0xa2, 5)]);
    let this = faction_changes_with(e, list);
    args![this, 0xa2u32].to_vec()
}

fn prepare_faction_expel_adds_a_missing_entry(e: &mut Engine) -> Vec<u32> {
    session_engine(e);
    let list = faction_list(e, &[(0xa1, 2)]);
    let this = faction_changes_with(e, list);
    args![this, 0xa3u32].to_vec()
}

fn prepare_faction_expel_creates_the_list_when_there_is_none(e: &mut Engine) -> Vec<u32> {
    session_engine(e);
    let this = faction_changes_with(e, 0);
    extra_start_log(e);
    args![this, 0xa3u32].to_vec()
}

fn prepare_master_particle_addon_nodes_are_switched_on_and_off(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let leaf = node(e, &[]);
    let root = node(e, &[leaf]);
    let record = e.mem.alloc(0x80);
    addon_world(e, &[(leaf, record)]);
    returns(e, 0x0044_8bf0, 1);
    stub(e, &[0x0045_0f90, 0x00c5_05c0]);
    returns(e, 0x0059_e300, 0x6000);
    returns(e, 0x0045_a190, 0x6100);
    returns(e, 0x0045_6610, 0);
    start_log(e);
    if stage == 0 {
        return args![root].to_vec();
    }

    e.call(0x0057_8060, &args![root]);
    let _log = take_log(e);

    returns(e, 0x0045_6610, 1);
    start_log(e);
    if stage == 1 {
        return args![root].to_vec();
    }

    e.call(0x0057_8060, &args![root]);
    let _log = take_log(e);
    if stage == 2 {
        return args![0u32].to_vec();
    }

    e.call(0x0057_8060, &args![0u32]);

    start_log(e);
    if stage == 3 {
        return args![root].to_vec();
    }

    e.call(0x0057_8170, &args![root]);
    let _ = take_log(e);

    returns(e, 0x0044_8bf0, 0);
    if stage == 4 {
        return args![root].to_vec();
    }

    e.call(0x0057_8170, &args![root]);
    args![0u32].to_vec()
}

fn prepare_rb_constructor_copies_the_center_words(e: &mut Engine) -> Vec<u32> {
    world(e);
    let this = e.mem.alloc(0x38);
    let center = e.mem.alloc(8);
    e.mem.set_f32(center, 0.25);
    e.mem.set_f32(center + 4, 0.75);
    args![this, 0.9f32, -3.0f32, 0u32, 6.0f32, 1.0f32, 2.0f32, 3.0f32, 4.0f32, center].to_vec()
}

fn prepare_say_topic_info_once_a_day_destructor_frees_every_item(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    list_engine(e);
    let first = e.mem.alloc(8);
    let second = e.mem.alloc(8);
    let list = item_list(e, &[first, second]);
    let this = dirty_object(e, 0x10);
    e.mem.set_u32(this + 0xc, list);
    extra_start_log(e);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0043_75c0, &args![this]);

    let bare = dirty_object(e, 0x10);
    e.mem.set_u32(bare + 0xc, 0);
    extra_start_log(e);
    args![bare].to_vec()
}

fn prepare_trigger_if_not_active_does_nothing_when_the_form_is_running(e: &mut Engine) -> Vec<u32> {
    world(e);
    let form = form_with_sound(e, 0x1c, 0x77);
    let other_form = e.mem.alloc(0x40);
    let plain = plain_instance(e);
    let other = form_instance(e, other_form);
    let running = form_instance(e, form);
    set_list(e, &[plain, other, running]);
    record(e);
    args![form, 1.0f32, 0u32].to_vec()
}

fn prepare_trigger_if_not_active_starts_the_form_otherwise(e: &mut Engine, stage: u32) -> Vec<u32> {
    world(e);
    let form = form_with_sound(e, 0x1c, 0x77);
    let other_form = e.mem.alloc(0x40);
    let plain = plain_instance(e);
    let other = form_instance(e, other_form);
    set_list(e, &[plain, other]);
    record(e);
    if stage == 0 {
        return args![form, 0.5f32, 0u32].to_vec();
    }

    let _ = e.call(0x00529ae0, &args![form, 0.5f32, 0u32]).u32();
    let _ = recorded(e);

    args![0u32, 0.5f32, 0u32].to_vec()
}

fn prepare_play_reference_sound_makes_and_plays_the_sound_of_an_addon_node(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine2(e);
    let this = refr(e, 0x30, &[]);
    let node = node(e, &[]);
    let record = e.mem.alloc(0x20);
    addon_sound_world(e, 0);
    returns(e, 0x0045_6610, 0);
    returns(e, 0x0046_17e0, record);
    let sound = form(e, 0x30, 0);
    e.mem.set_u32(sound + 0x0c, 0x4321);
    returns(e, 0x006a_1b60, sound);
    let holder = e.mem.alloc(0x20);
    returns(e, 0x00aa_13e0, holder);
    returns(e, 0x004f_91b0, holder);
    let info = e.mem.alloc(0x20);
    returns(e, 0x004e_75d0, info);
    returns(e, 0x005e_39b0, 0);
    returns(e, EFFECTS_AUDIO_INSTANCE, 0x7000);
    returns(e, AUDIO_HANDLE_BY_ID, 0x7100);
    let position = e.mem.alloc(16);
    for (i, v) in [4.0f32, 5.0, 6.0].iter().enumerate() {
        e.mem.set_f32(position + 4 * i as u32, *v);
    }
    returns(e, 0x0045_bb80, position);
    start_log(e);
    if stage == 0 {
        return args![this, node, 0u8].to_vec();
    }

    e.call(0x0057_a410, &args![this, node, 0u8]);
    let log = take_log(e);
    let _ = holder + 0xc;
    let _ = calls_to(&log, AUDIO_HANDLE_BY_ID);

    returns(e, 0x005e_39b0, 0x20);
    start_log(e);
    args![this, node, 0u8].to_vec()
}

fn prepare_play_reference_sound_stops_an_existing_handle_when_asked_to(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine2(e);
    let this = refr(e, 0x30, &[]);
    let child = node(e, &[]);
    let parent = node(e, &[child]);
    let record = e.mem.alloc(0x20);
    let holder = e.mem.alloc(0x20);
    addon_sound_world(e, holder);

    e.register_double(0x0046_17e0, move |_, a| Ret {
        eax: if a[1] == child { record } else { 0 },
        ..Ret::default()
    });
    e.register_double(0x009e_e040, |_, a| a[0].into_ret());
    e.register_double(0x0045_6610, move |_, a| Ret {
        eax: u32::from(a[0] == child),
        ..Ret::default()
    });
    returns(e, 0x006a_1b60, 0x6000);
    start_log(e);
    if stage == 0 {
        return args![this, parent, 0u8].to_vec();
    }

    e.call(0x0057_a410, &args![this, parent, 0u8]);
    let _ = take_log(e);

    start_log(e);
    args![this, 0u32, 0u8].to_vec()
}

fn prepare_follower_swim_breadcrumbs_destructor_destroys_every_crumb(e: &mut Engine) -> Vec<u32> {
    session_engine(e);
    e.register_double(CRUMB_DELETE, |_, _| Ret::default());
    let this = dirty_object(e, 0x28);
    let crumb = e.mem.alloc(0x24);
    let second = e.mem.alloc(8);

    e.mem.set_u32(this + 0x20, crumb);
    e.mem.set_u32(this + 0x24, second);
    e.mem.set_u32(second, 0);
    e.mem.set_u32(second + 4, 0);
    extra_start_log(e);
    args![this].to_vec()
}

fn prepare_visit_parent_cells_stops_for_a_cell_the_two_tests_reject(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    loaded_model_world(e);
    let cell = e.mem.alloc(0x40);
    let model = node(e, &[]);
    let refr = loaded_reference(e, 0, model, false);
    e.mem.set_u32(refr + 0x40, cell);
    start_log(e);
    if stage == 0 {
        return args![refr].to_vec();
    }

    e.call(0x0057_68b0, &args![refr]);
    let _ = take_log(e);

    returns(e, 0x0045_23c0, 1);
    start_log(e);
    args![refr].to_vec()
}

fn prepare_visit_parent_cells_without_a_model_only_finishes(e: &mut Engine) -> Vec<u32> {
    engine(e);
    loaded_model_world(e);
    let refr = loaded_reference(e, 0, 0, false);
    start_log(e);
    args![refr].to_vec()
}

fn prepare_visit_parent_cells_initializes_placeable_water_and_hands_the_model_to_the_world(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    loaded_model_world(e);
    let base = form(e, 0x23, 0);
    let model = node(e, &[]);
    let refr = loaded_reference(e, base, model, true);
    let cell = e.mem.alloc(0x40);
    e.mem.set_u32(refr + 0x40, cell);
    returns(e, 0x0045_0ff0, 1);

    e.register_double(0x00ff_0020, |_, _| Ret::default());
    e.register_double(0x00ff_0021, |_, _| Ret::default());
    let world = object_with(e, 0x20, &[(0x94, 0x00ff_0020), (0xd4, 0x00ff_0021)]);
    returns(e, 0x0045_43c0, world);
    start_log(e);
    if stage == 0 {
        return args![refr].to_vec();
    }

    e.call(0x0057_68b0, &args![refr]);
    let _ = take_log(e);
    let _ = e.global::<u32>(GLOBAL_TES);

    returns(e, 0x0045_2440, 1);
    start_log(e);
    args![refr].to_vec()
}

fn prepare_visit_parent_cells_picks_the_initializer_by_the_base_form(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    loaded_model_world(e);
    let model = node(e, &[]);

    let special = form(e, 1, 0);
    e.set_global(GLOBAL_BASE_FORM_A, special);
    let refr = loaded_reference(e, special, model, false);
    start_log(e);
    if stage == 0 {
        return args![refr].to_vec();
    }

    e.call(0x0057_68b0, &args![refr]);
    let _log = take_log(e);

    let other = form(e, 0x0e, 0);
    e.mem.set_u32(refr + 0x20, other);
    start_log(e);
    if stage == 1 {
        return args![refr].to_vec();
    }

    e.call(0x0057_68b0, &args![refr]);
    let _log = take_log(e);

    let trigger = form(e, 0x15, 0);
    e.mem.set_u32(refr + 0x20, trigger);
    returns(e, 0x0041_fbe0, 0x5000);
    start_log(e);
    if stage == 2 {
        return args![refr].to_vec();
    }

    e.call(0x0057_68b0, &args![refr]);
    let _ = take_log(e);

    returns(e, 0x0045_23e0, 1);
    start_log(e);
    args![refr].to_vec()
}

fn prepare_visit_parent_cells_sets_the_motion_of_special_bases(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    loaded_model_world(e);
    let model = node(e, &[]);
    let special = form(e, 0x30, 0);
    e.set_global(GLOBAL_BASE_FORM_B, special);
    let refr = loaded_reference(e, special, model, true);
    let cell = e.mem.alloc(0x40);
    e.mem.set_u32(refr + 0x40, cell);
    returns(e, 0x0045_0ff0, 1);
    e.register_double(0x00ff_0021, |_, _| Ret::default());
    let world = object_with(e, 0x20, &[(0xd4, 0x00ff_0021), (0x94, 0x00ff_0021)]);
    returns(e, 0x0045_43c0, world);
    start_log(e);
    if stage == 0 {
        return args![refr].to_vec();
    }

    e.call(0x0057_68b0, &args![refr]);
    let _log = take_log(e);

    returns(e, 0x0056_4c10, 1);
    start_log(e);
    if stage == 1 {
        return args![refr].to_vec();
    }

    e.call(0x0057_68b0, &args![refr]);
    let _log = take_log(e);

    let collision = e.mem.alloc(0x40);
    returns(e, 0x004b_5260, collision);

    returns(e, 0x00ff_0040, 5);
    let body = object_with(e, 0x40, &[(0x94, 0x00ff_0040)]);
    returns(e, 0x006f_a820, body);
    returns(e, 0x0042_ce10, 1);
    returns(e, 0x0045_8900, 1);
    returns(e, 0x0045_8b20, 0x0126_7e30);
    start_log(e);
    if stage == 2 {
        return args![refr].to_vec();
    }

    e.call(0x0057_68b0, &args![refr]);
    let _ = take_log(e);

    let _ = e.global::<u32>(STILL_THRESHOLD);

    returns(e, 0x00ff_0040, 0);
    start_log(e);
    args![refr].to_vec()
}

fn prepare_visit_parent_cells_offers_a_model_without_target_to_the_world(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    loaded_model_world(e);
    let model = node(e, &[]);
    let refr = loaded_reference(e, 0, model, false);
    let cell = e.mem.alloc(0x40);
    e.mem.set_u32(refr + 0x40, cell);
    returns(e, 0x0045_0ff0, 1);

    returns(e, 0x00c8_12d0, 0x9000);
    e.register_double(IS_KIND_OF, |_, a| (a[0] == 0x011d_5e70).into_ret());
    e.register_double(0x00ff_0030, |_, _| Ret::default());
    let world = object_with(e, 0x20, &[(0xd0, 0x00ff_0030)]);
    returns(e, 0x0045_43c0, world);
    start_log(e);
    args![refr].to_vec()
}

fn prepare_remove_addon_nodes_tells_the_record_and_recurses(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let leaf = node(e, &[]);
    let root = node(e, &[leaf]);
    let tell = 0x00ff_00a0;
    returns(e, tell, 0);
    let record = object_with(e, 0x60, &[(0x150, tell)]);
    addon_world(e, &[(root, record)]);
    stub(e, &[0x00c6_9ee0, 0x0057_2160]);
    returns(e, 0x0048_cee0, 1);
    returns(e, 0x0045_3470, 1);
    start_log(e);
    if stage == 0 {
        return args![root].to_vec();
    }

    e.call(0x0057_8300, &args![root]);
    let _log = take_log(e);

    returns(e, 0x0048_cee0, 0);
    start_log(e);
    if stage == 1 {
        return args![root].to_vec();
    }

    e.call(0x0057_8300, &args![root]);
    let _ = take_log(e);
    args![0u32].to_vec()
}

fn prepare_reference_location_name_names_the_location(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let this = scene(e).refr;
    stub(e, &[0x0040_37f0]);
    returns(e, 0x0040_8da0, 0x6000);
    returns(e, 0x0042_5fd0, 1);
    let result = e.mem.alloc(16);

    start_log(e);
    if stage == 0 {
        return args![this, result].to_vec();
    }

    e.call(0x0057_8870, &args![this, result]);
    let _log = take_log(e);
    let _ = e.mem.u32(this + 0x40);

    returns(e, 0x0042_5fd0, 0);
    let format = 0x00ff_00e0;
    returns(e, format, 0);
    let place = object_with(e, 0x80, &[(0x138, format)]);
    returns(e, 0x0057_5d70, place);
    e.mem.set_f32(this + 0x90, 1.0);
    start_log(e);
    if stage == 1 {
        return args![this, result].to_vec();
    }

    e.call(0x0057_8870, &args![this, result]);
    let _ = take_log(e);

    returns(e, 0x0057_5d70, 0);
    start_log(e);
    args![this, result].to_vec()
}

fn prepare_find_or_create_sound_record_makes_the_record_when_missing(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine2(e);
    let this = refr(e, 0x30, &[]);
    let existing = e.mem.alloc(0x20);
    e.mem.set_u32(existing + 0xc, 0x777);
    returns(e, 0x0052_7080, existing);
    start_log(e);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0057_a770, &args![this]);

    returns(e, 0x0052_7080, 0);
    let receiver = e.mem.alloc(0x18);
    let record = e.mem.alloc(0x10);
    let blocks = std::rc::Rc::new(std::cell::RefCell::new(vec![receiver, record]));
    e.register_double(0x0040_1000, move |_, _a| Ret {
        eax: blocks.borrow_mut().remove(0),
        ..Ret::default()
    });
    stub(e, &[0x006e_cd40, 0x0040_ff60, 0x0040_ec80, 0x0057_c700]);
    start_log(e);
    args![this].to_vec()
}

fn prepare_trans_change_callback_ignores_a_node_without_reference(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let s = scene(e);
    returns(e, 0x0056_f930, 0);
    start_log(e);
    args![s.node, 3u32].to_vec()
}

fn prepare_trans_change_callback_with_no_flags_only_refreshes_the_lighting(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let s = scene(e);
    start_log(e);
    args![s.node, 0u32].to_vec()
}

fn prepare_trans_change_callback_writes_the_position_back_around_a_flag_swap(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let s = scene(e);

    returns(e, SWAP_FLAG, 1);

    returns(e, 0x0054_6fb0, 0x5000);
    let height = e.mem.alloc(8);
    e.mem.set_f32(height, 100.0);
    returns(e, 0x0053_f440, height);
    start_log(e);
    args![s.node, 1u32].to_vec()
}

fn prepare_trans_change_callback_disables_the_collision_of_a_slow_fallen_node(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let s = scene(e);

    e.mem.set_f32(s.owner + 0x8c, f32::NAN);
    returns(e, 0x006f_a820, 0x7000);
    returns(e, 0x004a_e750, 0);
    returns(e, 0x0084_e3a0, 0x0012_34ab);
    returns(e, 0x00ff_0091, 0x6666);
    start_log(e);
    args![s.node, 1u32].to_vec()
}

fn prepare_trans_change_callback_limits_a_fast_fallen_body(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let s = scene(e);
    e.mem.set_f32(s.owner + 0x8c, f32::INFINITY);
    returns(e, 0x006f_a820, 0x7000);

    returns(e, 0x004a_e750, 0x7100);
    returns(e, 0x00ca_86c0, 0x7200);
    returns(e, 0x0046_0140, 0x6000_0000);
    returns(e, 0x009d_9f40, 0x7300);
    e.map(0x6000_0000, 0x1000);
    e.mem.set_u8(0x6000_0000 + 0xac, 7);
    e.mem.set_f32(UFLOAT8_TABLE + 28, 40.0);
    let stored = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let stored_in_double = stored.clone();
    e.register_double(0x00ca_9360, move |e, a| {
        stored_in_double.borrow_mut().push((a[0], e.mem.f32(a[1])));
        Ret::default()
    });
    start_log(e);
    args![s.node, 1u32].to_vec()
}

fn prepare_trans_change_callback_replaces_a_reference_below_the_land(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let s = scene(e);

    e.mem.set_f32(s.owner + 0x8c + 8, -50.0);
    e.mem.set_f32(s.refr + 0x90 + 8, -40.0);
    returns(e, 0x0054_6fb0, 0x5000);
    let height = e.mem.alloc(8);
    e.mem.set_f32(height, 100.0);
    returns(e, 0x0053_f440, height);
    e.mem.set_u32(ZERO_VECTOR, 0x1111);
    e.mem.set_u32(ZERO_VECTOR + 4, 0x2222);
    e.mem.set_u32(ZERO_VECTOR + 8, 0x3333);
    start_log(e);
    if stage == 0 {
        return args![s.node, 1u32].to_vec();
    }

    e.call(0x0057_7450, &args![s.node, 1u32]);
    let log = take_log(e);

    let _ = calls_to(&log, 0x0054_cfd0);

    e.mem.set_f32(s.refr + 0x90 + 8, 60.0);
    start_log(e);
    args![s.node, 1u32].to_vec()
}

fn prepare_trans_change_callback_compares_with_the_bounds_of_an_interior_cell(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let s = scene(e);
    returns(e, 0x0042_5fd0, 1);
    returns(e, 0x0045_6fc0, 0x5000);

    let bounds = e.mem.alloc(16);
    e.mem.set_f32(bounds + 8, 100.0);
    returns(e, 0x0043_d450, bounds);
    returns(e, 0x0043_9090, 1);
    returns_float(e, 0x0084_d030, 5.0);
    start_log(e);
    if stage == 0 {
        return args![s.node, 1u32].to_vec();
    }

    e.call(0x0057_7450, &args![s.node, 1u32]);
    let _log = take_log(e);

    returns_float(e, 0x0084_d030, 80.0);
    start_log(e);
    if stage == 1 {
        return args![s.node, 1u32].to_vec();
    }

    e.call(0x0057_7450, &args![s.node, 1u32]);
    let _log = take_log(e);

    returns_float(e, 0x0084_d030, 45.0);
    start_log(e);
    if stage == 2 {
        return args![s.node, 1u32].to_vec();
    }

    e.call(0x0057_7450, &args![s.node, 1u32]);
    let _ = take_log(e);

    returns(e, 0x0043_9090, 0);
    start_log(e);
    args![s.node, 1u32].to_vec()
}

fn prepare_trans_change_callback_submits_the_water_bound_reference_to_the_sinking(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let s = scene(e);
    let water = form(e, 0x1e, 0);
    e.mem.set_u32(s.refr + 0x20, water);
    returns(e, 0x0044_8a20, 0);
    returns_float(e, 0x0057_b0a0, 70.0);
    start_log(e);
    if stage == 0 {
        return args![s.node, 1u32].to_vec();
    }

    e.call(0x0057_7450, &args![s.node, 1u32]);
    let _log = take_log(e);

    returns_float(e, 0x0057_b0a0, 10.0);
    start_log(e);
    if stage == 1 {
        return args![s.node, 1u32].to_vec();
    }

    e.call(0x0057_7450, &args![s.node, 1u32]);
    let _ = take_log(e);

    returns_float(e, 0x0057_b0a0, 70.0);
    returns(e, 0x0044_8a20, 1);
    start_log(e);
    args![s.node, 1u32].to_vec()
}

fn prepare_trans_change_callback_writes_the_euler_angles_back(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let s = scene(e);
    e.register_double(0x00a5_92c0, |e, a| {
        e.mem.set_f32(a[1], 0.5);
        e.mem.set_f32(a[2], 1.5);
        e.mem.set_f32(a[3], 2.5);
        Ret::default()
    });
    start_log(e);
    args![s.node, 2u32].to_vec()
}

fn prepare_trans_change_callback_moves_the_reference_to_the_cell_of_its_coordinates(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let s = scene(e);

    returns(e, 0x005f_36f0, 0);
    returns(e, 0x004f_d3e0, 0x77);
    e.mem.set_f32(s.refr + 0x90, 11.0);
    e.mem.set_f32(s.refr + 0x94, 22.0);

    let cell = s.cell;
    returns(e, 0x0046_1bc0, cell);
    start_log(e);
    if stage == 0 {
        return args![s.node, 1u32].to_vec();
    }

    e.call(0x0057_7450, &args![s.node, 1u32]);
    let _log = take_log(e);
    let _ = e.global::<u32>(GLOBAL_DATA_HANDLER);

    returns(e, 0x0046_1bc0, 0);
    start_log(e);
    if stage == 1 {
        return args![s.node, 1u32].to_vec();
    }

    e.call(0x0057_7450, &args![s.node, 1u32]);
    let _log = take_log(e);

    returns(e, 0x0046_1bc0, 0x0abc_0000);
    returns(e, 0x0054_97a0, 0x0def_0000);
    start_log(e);
    if stage == 2 {
        return args![s.node, 1u32].to_vec();
    }

    e.call(0x0057_7450, &args![s.node, 1u32]);
    let _log = take_log(e);

    returns(e, 0x008c_7aa0, 1);
    start_log(e);
    if stage == 3 {
        return args![s.node, 1u32].to_vec();
    }

    e.call(0x0057_7450, &args![s.node, 1u32]);
    let _ = take_log(e);

    let vtable = e.mem.u32(s.refr);
    e.mem.set_u32(vtable + 0x100, RETURNS_TRUE);
    start_log(e);
    args![s.node, 1u32].to_vec()
}

fn prepare_bgs_primitive_plane_set_color_fills_eight_colours(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    color_engine(e, 0x900, 0, 0);
    let colors = e.mem.alloc(0x80);
    e.register_double(GET_PROCESS_KIND, move |_, _| colors.into_ret());
    let this = e.mem.alloc(0x34);
    let color = e.mem.alloc(16);
    for i in 0..4 {
        e.mem.set_f32(color + 4 * i, 0.25 * i as f32);
    }
    if stage == 0 {
        return args![this, color].to_vec();
    }

    start_log(e);
    e.call(0x004a_53e0, &args![this, color]);
    let _ = calls(e);

    color_engine(e, 0, 0, 0);
    let this = e.mem.alloc(0x34);
    args![this, color].to_vec()
}

fn prepare_randomize_addons_walks_both_lists_and_the_children(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let leaf = node(e, &[]);
    let root = node(e, &[leaf]);
    let first = e.mem.alloc(16);
    let second_list = e.mem.alloc(16);
    let second = e.mem.alloc(16);
    e.register_double(0x0043_b230, move |_, a| Ret {
        eax: if a[0] == root {
            first
        } else if a[0] == second_list {
            second
        } else {
            0
        },
        ..Ret::default()
    });
    returns(e, 0x004a_8a90, 0);
    e.register_double(0x00a5_9d30, move |_, a| Ret {
        eax: if a[0] == root { second_list } else { 0 },
        ..Ret::default()
    });
    stub(e, &[0x0062_1b20]);
    start_log(e);
    if stage == 0 {
        return args![root, 1.5f32].to_vec();
    }

    e.call(0x0057_84f0, &args![root, 1.5f32]);
    let log = take_log(e);
    let _ = 1.5f32.to_bits();

    let _ = calls_to(&log, 0x0043_b230);

    args![0u32, 1.5f32].to_vec()
}

fn prepare_form_stop_removes_the_instances_and_plays_the_sound_once(e: &mut Engine) -> Vec<u32> {
    world(e);
    let form = form_with_sound(e, 0x18, 0x99);
    let plain = plain_instance(e);
    let first = form_instance(e, form);
    let second = form_instance(e, form);
    set_list(e, &[first, plain, second]);
    record(e);
    args![form].to_vec()
}

fn prepare_form_stop_without_a_sound_or_a_form(e: &mut Engine, stage: u32) -> Vec<u32> {
    world(e);
    let form = e.mem.alloc(0x40);
    let running = form_instance(e, form);
    set_list(e, &[running]);
    record(e);
    if stage == 0 {
        return args![form].to_vec();
    }

    e.call(0x00529c90, &args![form]);
    let _ = recorded(e);

    record(e);
    args![0u32].to_vec()
}

fn prepare_drb_constructor_stores_all_settings(e: &mut Engine) -> Vec<u32> {
    world(e);
    let this = e.mem.alloc(0x44);
    let center = e.mem.alloc(8);
    e.mem.set_f32(center, 0.25);
    e.mem.set_f32(center + 4, 0.75);
    args![
        this, 0.9f32, -3.0f32, 0u32, 6.0f32, 3u32, 50.0f32, 8.0f32, 1.0f32, 2.0f32, 3.0f32, 4.0f32,
        center
    ]
    .to_vec()
}

fn prepare_coc_placement_info_starts_in_the_middle_of_the_cell(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    vector_engine(e);
    cell_returns(e, CELL_GET_DATA_X, 3);
    cell_returns(e, CELL_GET_DATA_Y, 4);
    cell_returns(e, CELL_GET_LAND, 0);
    let setting = e.mem.alloc(4);
    e.mem.set_u8(setting, 1);
    cell_returns(e, SETTING_TEXT, setting);
    let loads = cell_record(e, CELL_LOAD_ALL_TEMP_DATA, 0);
    let c = cell(e);
    let out = e.mem.alloc(24);
    if stage == 0 {
        return args![c, out, out + 12].to_vec();
    }

    e.call(0x0054_cfd0, &args![c, out, out + 12]);

    e.mem.set_u8(setting, 0);
    if stage == 1 {
        return args![c, out, out + 12].to_vec();
    }

    e.call(0x0054_cfd0, &args![c, out, out + 12]);

    e.mem.set_u8(setting, 1);
    loads.borrow_mut().clear();
    e.mem.set_u8(c.addr() + 0x24, 1);
    args![c, out, out + 12].to_vec()
}

fn prepare_create_loaded_data_fills_the_record(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine3(e);
    e.set_global::<f32>(NO_WATER_HEIGHT, -3.0e38);
    e.set_global::<f32>(NO_CACHED_RADIUS, -1.0);
    allocator(e, 0x0040_1000);
    stub(e, &[0x0063_3c90, 0x0066_b0d0]);
    returns_float(e, 0x0054_71e0, 42.5);
    returns(e, 0x0045_18e0, 1);
    let this = refr(e, 0x30, &[]);
    e.mem.set_u32(this + 0x40, 0xce11);
    start_log(e);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0057_c180, &args![this]);
    let _ = take_log(e);
    let _loaded = e.mem.u32(this + 0x64);

    start_log(e);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x0057_c180, &args![this]);

    e.mem.set_u32(this + 0x64, 0);
    returns(e, 0x0045_18e0, 0);
    if stage == 2 {
        return args![this].to_vec();
    }

    e.call(0x0057_c180, &args![this]);
    let _ = e.mem.u32(this + 0x64);

    e.mem.set_u32(this + 0x64, 0);
    e.mem.set_u32(this + 0x40, 0);
    args![this].to_vec()
}

fn prepare_switching_forms_keeps_the_previous_one_for_the_blend(e: &mut Engine) -> Vec<u32> {
    world(e);
    let current = e.mem.alloc(0x30);
    let next = e.mem.alloc(0x30);
    let this = form_instance(e, current);
    let old_target = plain_instance(e);
    let new_target = plain_instance(e);
    e.mem.set_f32(this + 0xc, 0.8);
    e.mem.set_u32(this + 0x10, old_target);
    record(e);
    args![this, next, 2.0f32, 0.3f32, new_target].to_vec()
}

fn prepare_switching_forms_is_refused_for_flagged_forms(e: &mut Engine, stage: u32) -> Vec<u32> {
    world(e);
    let flagged = e.mem.alloc(0x30);
    e.mem.set_u8(flagged + 0x20, 1);
    let free = e.mem.alloc(0x30);
    let this = form_instance(e, flagged);
    if stage == 0 {
        return args![this, free, 1.0f32, 1.0f32, 0u32].to_vec();
    }

    let _refused = e.call(0x00529df0, &args![this, free, 1.0f32, 1.0f32, 0u32]);

    let this = form_instance(e, free);
    if stage == 1 {
        return args![this, flagged, 1.0f32, 1.0f32, 0u32].to_vec();
    }

    let _ = e.call(0x00529df0, &args![this, flagged, 1.0f32, 1.0f32, 0u32]);

    let this = form_instance(e, 0);
    args![this, 0u32, 1.0f32, 1.0f32, 0u32].to_vec()
}

fn prepare_form_print_info_describes_the_blend_or_the_form(e: &mut Engine, stage: u32) -> Vec<u32> {
    world(e);
    let buffer = e.mem.alloc(0x800);
    let form = plain_instance(e);
    let last_form = plain_instance(e);
    let this = form_instance(e, form);
    e.mem.set_u32(this + 0x20, last_form);
    record(e);
    if stage == 0 {
        return args![this, buffer].to_vec();
    }

    e.call(0x00529ec0, &args![this, buffer]);
    let _blend = effects_calls_to(&recorded(e), FORMAT_STRING);

    e.mem.set_u32(this + 0x1c, 0);
    record(e);
    if stage == 1 {
        return args![this, buffer].to_vec();
    }

    e.call(0x00529ec0, &args![this, buffer]);
    let _ = effects_calls_to(&recorded(e), FORMAT_STRING);

    e.mem.set_u32(this + 0x20, 0);
    e.mem.set_f32(this + 0xc, 0.5);
    record(e);
    if stage == 2 {
        return args![this, buffer].to_vec();
    }

    e.call(0x00529ec0, &args![this, buffer]);
    let mut expected = vec![buffer, 0x800, FORM_FORMAT, NOT_WEATHER_TEXT, NULL_TEXT];
    expected.extend(double_words(0.5));

    e.mem.set_u32(this + 0x1c, form);
    e.mem.set_u8(this + 8, 1);
    record(e);
    args![this, buffer].to_vec()
}

fn prepare_paint_pixel_writes_the_value_or_saturates(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (masks, _, _) = canopy_engine(e);
    let neighbour_table = neighbours(e);
    let c = cell(e);
    let n = cell(e);
    neighbour_table.borrow_mut().insert((5, 6), n.addr());
    let (_, _rect, _bits) = give_mask(e, &masks, n, 2, 0);
    let slot = e.mem.alloc(4);
    if stage == 0 {
        return args![c, 9i32, 9i32, slot, 3u32, 7u32].to_vec();
    }

    e.call(0x0054_79c0, &args![c, 9i32, 9i32, slot, 3u32, 7u32]);
    if stage == 1 {
        return args![c, 5i32, 6i32, slot, 3u32, 7u32].to_vec();
    }

    e.call(0x0054_79c0, &args![c, 5i32, 6i32, slot, 3u32, 7u32]);

    if stage == 2 {
        return args![c, 0i32, 0i32, slot, 3u32, 9u32].to_vec();
    }

    e.call(0x0054_79c0, &args![c, 0i32, 0i32, slot, 3u32, 9u32]);
    args![c, 0i32, 0i32, slot, 4u32, 9u32].to_vec()
}

fn prepare_paint_pixel_creates_the_neighbours_mask_when_it_has_none(e: &mut Engine) -> Vec<u32> {
    let (_masks, _, _) = canopy_engine(e);
    let neighbour_table = neighbours(e);
    let c = cell(e);
    let n = cell(e);
    neighbour_table.borrow_mut().insert((1, 2), n.addr());
    let slot = e.mem.alloc(4);
    args![c, 1i32, 2i32, slot, 5u32, 0x33u32].to_vec()
}

fn prepare_paint_pixel_locks_a_rect_without_bits(e: &mut Engine) -> Vec<u32> {
    let (masks, _locks, _) = canopy_engine(e);
    let c = cell(e);
    let (_, rect, bits) = give_mask(e, &masks, c, 2, 0);

    e.mem.set_u32(rect + 4, 0);
    let slot = e.mem.alloc(4);
    e.mem.set_u32(slot, rect);
    let lock_calls = cell_record(e, OBJECT_FIELD_24, 0);
    let surface = cell_object(e);
    let owner = cell_object(e);
    answer(e, owner, SURFACE_OWNER_SLOT_SURFACE, surface);
    e.register_double(OBJECT_FIELD_24, move |_, _| owner.into_ret());
    let _ = (lock_calls, bits);

    let new_bits = e.mem.alloc(16);
    e.register_double(fake(SURFACE_SLOT_LOCK_RECT), move |e, a| {
        e.mem.set_u32(a[2] + 4, new_bits);
        Ret::default()
    });
    args![c, 0i32, 0i32, slot, 2u32, 0x44u32].to_vec()
}

fn prepare_play_door_sound_starts_the_sound_of_a_door_like_form_in_the_extra(
    e: &mut Engine,
) -> Vec<u32> {
    engine2(e);
    sound_world(e);
    let this = refr(e, 0x17, &[(0x1f4, SPARE_SLOT)]);
    let position = this + 0x30;
    returns(e, SPARE_SLOT, position);
    e.mem.set_f32(position, 1.0);
    e.mem.set_f32(position + 4, 2.0);
    e.mem.set_f32(position + 8, 3.0);
    let _ = e.mem.u32(this + 0x20);
    returns(e, 0x004f_d3a0, 0x5000);
    returns(e, 0x0084_e3a0, 0x1234);
    let data = e.mem.alloc(0x20);
    e.mem.set_u32(data + 4, 0x10);
    returns(e, 0x004e_75d0, data);
    returns(e, EFFECTS_AUDIO_INSTANCE, 0x7000);
    returns(e, AUDIO_SPAWN_AT, 0x7100);

    returns(e, HANDLE_IS_VALID, 1);
    start_log(e);
    args![this, 1u8].to_vec()
}

fn prepare_play_door_sound_records_a_sound_without_position_in_prandomsound(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine2(e);
    sound_world(e);
    let this = refr(e, 0x1b, &[]);
    returns(e, 0x0091_85e0, 0x5000);
    let data = e.mem.alloc(0x20);
    returns(e, 0x004e_75d0, data);
    returns(e, 0x0043_fcd0, 0x9000);
    returns(e, 0x0045_23e0, 0);
    start_log(e);
    if stage == 0 {
        return args![this, 1u8].to_vec();
    }

    e.call(0x0057_9ac0, &args![this, 1u8]);
    let _log = take_log(e);

    returns(e, 0x0091_85e0, 0);
    e.mem.set_u32(this + 0x1c, 0);
    start_log(e);
    if stage == 1 {
        return args![this, 1u8].to_vec();
    }

    e.call(0x0057_9ac0, &args![this, 1u8]);
    let _ = take_log(e);

    returns(e, 0x0044_0da0, 1);
    start_log(e);
    args![this, 1u8].to_vec()
}

fn prepare_play_door_sound_picks_the_sound_by_the_base_form_type(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine2(e);
    sound_world(e);
    let data = e.mem.alloc(0x20);
    returns(e, 0x004e_75d0, data);

    let this = refr(e, 0x20, &[]);
    let base = e.mem.u32(this + 0x20);
    e.mem.set_u32(base + 0x54, 0x5001);
    if stage == 0 {
        return args![this, 1u8].to_vec();
    }

    e.call(0x0057_9ac0, &args![this, 1u8]);

    let this = refr(e, 0x22, &[]);
    let base = e.mem.u32(this + 0x20);
    e.register_double(0x005e_3fa0, move |_, a| Ret {
        eax: if a[0] == base - 0x14 { 0x5002 } else { 0 },
        ..Ret::default()
    });
    if stage == 1 {
        return args![this, 1u8].to_vec();
    }

    e.call(0x0057_9ac0, &args![this, 1u8]);

    let (kind, getter, sound) = [
        (0x1cu8, 0x004f_b070u32, 0x5003u32),
        (0x1e, 0x0040_36b0, 0x5004),
        (0x1f, 0x008c_dd90, 0x5005),
    ][0];

    let this = refr(e, kind, &[]);
    let base = e.mem.u32(this + 0x20);
    e.register_double(getter, move |_, a| Ret {
        eax: if a[0] == base { sound } else { 0 },
        ..Ret::default()
    });
    if stage == 2 {
        return args![this, 1u8].to_vec();
    }

    e.call(0x0057_9ac0, &args![this, 1u8]);

    let (kind, getter, sound) = [
        (0x1cu8, 0x004f_b070u32, 0x5003u32),
        (0x1e, 0x0040_36b0, 0x5004),
        (0x1f, 0x008c_dd90, 0x5005),
    ][1];

    let this = refr(e, kind, &[]);
    let base = e.mem.u32(this + 0x20);
    e.register_double(getter, move |_, a| Ret {
        eax: if a[0] == base { sound } else { 0 },
        ..Ret::default()
    });
    if stage == 3 {
        return args![this, 1u8].to_vec();
    }

    e.call(0x0057_9ac0, &args![this, 1u8]);

    let (kind, getter, sound) = [
        (0x1cu8, 0x004f_b070u32, 0x5003u32),
        (0x1e, 0x0040_36b0, 0x5004),
        (0x1f, 0x008c_dd90, 0x5005),
    ][2];

    let this = refr(e, kind, &[]);
    let base = e.mem.u32(this + 0x20);
    e.register_double(getter, move |_, a| Ret {
        eax: if a[0] == base { sound } else { 0 },
        ..Ret::default()
    });
    if stage == 4 {
        return args![this, 1u8].to_vec();
    }

    e.call(0x0057_9ac0, &args![this, 1u8]);

    let slot140 = 0x00ff_0130;
    returns(e, slot140, 0x6000);
    let this = refr(e, 0x23, &[]);
    let base = e.mem.u32(this + 0x20);
    let vtable_owner = object_with(e, 0x10, &[(0x140, slot140)]);
    let vtable = e.mem.u32(vtable_owner);
    e.mem.set_u32(base, vtable);
    stub(e, &[0x0045_2440, 0x004e_32c0]);
    returns(e, 0x0040_7840, 0x5006);
    if stage == 5 {
        return args![this, 1u8].to_vec();
    }

    e.call(0x0057_9ac0, &args![this, 1u8]);

    let slot21c = 0x00ff_0131;
    returns(e, slot21c, 1);
    let this = refr(e, 0x2b, &[(0x100, RETURNS_TRUE), (0x21c, slot21c)]);
    start_log(e);
    returns(e, 0x005f_92d0, 0x5007);
    args![this, 1u8].to_vec()
}

fn prepare_play_door_sound_primitive_sounds_are_spawned_with_the_computed_vectors(
    e: &mut Engine,
) -> Vec<u32> {
    engine2(e);
    sound_world(e);
    let this = refr(e, 0x0d, &[(0x1f4, SPARE_SLOT)]);
    let position = e.mem.alloc(16);
    returns(e, SPARE_SLOT, position);
    for (i, v) in [10.0f32, 20.0, 30.0].iter().enumerate() {
        e.mem.set_f32(position + 4 * i as u32, *v);
    }
    let primitive = 0x5500;
    returns(e, EXTRA_LIST_GET_PRIMITIVE, primitive);
    stub(e, &[0x0056_fa00, 0x0063_c8a0]);

    let box_vector = e.mem.alloc(16);
    for (i, v) in [1.0f32, 2.0, 3.0].iter().enumerate() {
        e.mem.set_f32(box_vector + 4 * i as u32, *v);
    }
    returns(e, 0x0041_3fc0, box_vector);
    e.register_double(0x004a_3760, |_, a| a[2].into_ret());
    e.register_double(0x004b_3ae0, |_, a| a[1].into_ret());
    e.set_global(MINUS_ONE, -1.0f32);
    let data = e.mem.alloc(0x20);
    returns(e, 0x004e_75d0, data);
    returns(e, 0x004f_9230, 0);
    returns(e, 0x0084_e3a0, 0x777);
    returns(e, EFFECTS_AUDIO_INSTANCE, 0x7000);
    returns(e, AUDIO_SPAWN_AT, 0x7100);
    stub(e, &[HANDLE_SET_VECTOR]);
    start_log(e);
    args![this, 1u8].to_vec()
}

fn prepare_play_door_sound_stops_by_fading_out(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine2(e);
    sound_world(e);
    let this = refr(e, 0x17, &[]);
    returns(e, HANDLE_IS_VALID, 1);
    start_log(e);
    if stage == 0 {
        return args![this, 0u8].to_vec();
    }

    e.call(0x0057_9ac0, &args![this, 0u8]);
    let _log = take_log(e);

    let this = refr(e, 0x15, &[]);
    returns(e, 0x004f_d3c0, 1);
    start_log(e);
    if stage == 1 {
        return args![this, 0u8].to_vec();
    }

    e.call(0x0057_9ac0, &args![this, 0u8]);

    returns(e, 0x0042_ce10, 1);
    start_log(e);
    if stage == 2 {
        return args![this, 0u8].to_vec();
    }

    e.call(0x0057_9ac0, &args![this, 0u8]);

    let this = refr(e, 0x30, &[]);
    start_log(e);
    if stage == 3 {
        return args![this, 0u8].to_vec();
    }

    e.call(0x0057_9ac0, &args![this, 0u8]);
    let _ = take_log(e);

    let nothing = object_with(e, 0x100, &[(0x100, RETURNS_FALSE)]);
    start_log(e);
    args![nothing, 0u8].to_vec()
}

fn prepare_perform_cell_node_attach_puts_the_3d_under_the_node(e: &mut Engine) -> Vec<u32> {
    let (w, _attaches, _, _) = room_world(e);
    let (r, _, _node_3d) = placed_reference(e, &w, 0x15, false, true);
    let node = w.nodes[2];
    let _ = cell_record(e, SHADOW_SCENE_NODE_UPDATE_LIGHTING, 0);
    let _ = cell_record(e, SHADOW_SCENE_NODE_GETTER, 0x5200);
    let _ = cell_record(e, SETTING_FIRST_CHAR, 0);
    cell_start_log(e);
    args![w.cell, r, node].to_vec()
}

fn prepare_perform_cell_node_attach_searches_unless_the_node_is_child_4_or_accepts(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (w, _, _, _) = room_world(e);
    let (r, _, _) = placed_reference(e, &w, 0x15, false, true);
    cell_quiet(e, &[SHADOW_SCENE_NODE_UPDATE_LIGHTING]);
    let _ = cell_record(e, SETTING_FIRST_CHAR, 0);

    let node = cell_object(e);
    if stage == 0 {
        return args![w.cell, r, node].to_vec();
    }

    e.call(0x0054_96b0, &args![w.cell, r, node]);
    if stage == 1 {
        return args![w.cell, r, w.nodes[4]].to_vec();
    }

    e.call(0x0054_96b0, &args![w.cell, r, w.nodes[4]]);

    answer(e, node, 0x14, 1);
    if stage == 2 {
        return args![w.cell, r, node].to_vec();
    }

    e.call(0x0054_96b0, &args![w.cell, r, node]);
    args![w.cell, r, 0u32].to_vec()
}

fn prepare_perform_cell_node_attach_without_a_node_detaches_the_3d(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (w, _attaches, _, _) = room_world(e);
    let (r, _, node_3d) = placed_reference(e, &w, 0x15, false, true);
    cell_quiet(e, &[SHADOW_SCENE_NODE_UPDATE_LIGHTING]);
    cell_returns(e, SETTING_FIRST_CHAR, 0);
    let parent = cell_object(e);
    e.mem.set_u32(node_3d + 0x18, parent);
    let _ = cell_record(e, fake(0xe8), 0);
    if stage == 0 {
        return args![w.cell, r, 0u32].to_vec();
    }

    e.call(0x0054_96b0, &args![w.cell, r, 0u32]);

    cell_start_log(e);
    let (bare, _, _) = placed_reference(e, &w, 0x15, false, false);
    if stage == 1 {
        return args![w.cell, bare, 0u32].to_vec();
    }

    e.call(0x0054_96b0, &args![w.cell, bare, 0u32]);
    args![w.cell, 0u32, 0u32].to_vec()
}

fn prepare_persistent_references_go_to_the_exterior_cell_of_their_position(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    cell_engine(e);
    e.register_double(FLOAT_TO_INT, |_, a| {
        (f32::from_bits(a[0]).round() as i32 as u32).into_ret()
    });
    let found = cell_object(e);
    e.register_double(WORLD_SPACE_GET_CELL_FROM_COORD, move |_, a| {
        if a[1] == 2 && a[2] == 3 {
            found.into_ret()
        } else {
            0u32.into_ret()
        }
    });
    let _ = cell_record(e, DEBUG_PRINT, 0);
    let cell_world = cell_object(e);
    answer(e, cell_world, 0x130, 0x111);
    let at = |e: &mut Engine, x: f32, y: f32, id: u32, name: u32| {
        let r = cell_object(e);
        let position = e.mem.alloc(12);
        e.mem.set_f32(position, x);
        e.mem.set_f32(position + 4, y);
        answer(e, r, 0x1f4, position);
        answer(e, r, 0x130, name);
        e.mem.set_u32(r + 0xc, id);
        r
    };
    let inside = at(e, 8200.0, 12300.0, 1, 0x211);
    let west = at(e, -5000.0, 100.0, 2, 0x222);
    let c = cell_with(e, &[inside, west]);
    e.mem.set_u32(c.addr() + 8, 0x400);
    e.mem.set_u32(c.addr() + 0xc, 0x99);
    cell_start_log(e);
    if stage == 0 {
        return args![c, cell_world].to_vec();
    }

    e.call(0x0054_c8c0, &args![c, cell_world]);
    let _ = cell_take_log(e);

    cell_start_log(e);
    if stage == 1 {
        return args![c, 0u32].to_vec();
    }

    e.call(0x0054_c8c0, &args![c, 0u32]);
    e.mem.set_u32(c.addr() + 8, 0);
    args![c, cell_world].to_vec()
}

fn prepare_faction_merge_expels_own_entries_and_adds_missing_ones(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;
    session_engine(e);
    let recorded: Rc<RefCell<HashMap<u32, u8>>> = Rc::default();
    e.register_double(FACTION_MAP_CONSTRUCT, |_, a| extra_ret(a[0]));
    e.register_double(FACTION_MAP_DESTRUCT, |_, _| Ret::default());
    let map = recorded.clone();
    e.register_double(FACTION_MAP_SET_AT, move |_, a| {
        map.borrow_mut().insert(a[1], a[2] as u8);
        Ret::default()
    });
    let map = recorded.clone();
    e.register_double(FACTION_MAP_LOOKUP, move |e, a| {
        match map.borrow().get(&a[1]) {
            Some(value) => {
                e.mem.set_u8(a[2], *value);
                extra_ret(1)
            }
            None => extra_ret(0),
        }
    });
    e.register_double(FACTION_LIST_OF, |_, a| extra_ret(a[0] + 0x2c));
    let list = faction_list(e, &[(0xa1, 2), (0xa2, 5)]);
    let this = faction_changes_with(e, list);

    let other = e.mem.alloc(0x80);
    let entry_a = e.mem.alloc(8);
    e.mem.set_u32(entry_a, 0xa2);
    let entry_b = e.mem.alloc(8);
    e.mem.set_u32(entry_b, 0xb7);
    let second = e.mem.alloc(8);
    e.mem.set_u32(second, entry_b);
    e.mem.set_u32(other + 0x5c, entry_a);
    e.mem.set_u32(other + 0x60, second);
    extra_start_log(e);
    if stage == 0 {
        return args![this, other].to_vec();
    }

    e.call(0x0043_70f0, &args![this, other]);

    let list = faction_list(e, &[(0xc1, 4)]);
    let alone = faction_changes_with(e, list);
    args![alone, 0u32].to_vec()
}

fn prepare_faction_merge_adds_entries_the_map_has_with_a_zero_value(e: &mut Engine) -> Vec<u32> {
    session_engine(e);
    e.register_double(FACTION_MAP_CONSTRUCT, |_, a| extra_ret(a[0]));
    e.register_double(FACTION_MAP_DESTRUCT, |_, _| Ret::default());
    e.register_double(FACTION_MAP_SET_AT, |_, _| Ret::default());
    e.register_double(FACTION_MAP_LOOKUP, |e, a| {
        e.mem.set_u8(a[2], 0);
        extra_ret(1)
    });
    e.register_double(FACTION_LIST_OF, |_, a| extra_ret(a[0] + 0x2c));
    let list = faction_list(e, &[]);
    let this = faction_changes_with(e, list);
    let other = e.mem.alloc(0x80);
    let entry = e.mem.alloc(8);
    e.mem.set_u32(entry, 0xd4);
    e.mem.set_u32(other + 0x5c, entry);
    args![this, other].to_vec()
}

fn prepare_queued_attaches_run_for_entries_whose_3d_moved(e: &mut Engine) -> Vec<u32> {
    let (w, _attaches, _, _) = room_world(e);
    cell_quiet(e, &[SHADOW_SCENE_NODE_UPDATE_LIGHTING]);

    let queued_node = w.nodes[5];
    let (r1, _, moved) = placed_reference(e, &w, 0x15, false, true);
    let (r2, _, settled) = placed_reference(e, &w, 0x15, false, true);
    e.mem.set_u32(settled + 0x18, queued_node);
    let (r3, _, orphan) = placed_reference(e, &w, 0x15, false, true);
    e.mem.set_u32(r3 + 0x40, 0);
    let entries = vec![(1u32, moved), (2, settled), (3, orphan), (4, 0)];
    let refs = [(moved, r1), (settled, r2), (orphan, r3)];
    let table = Rc::new(RefCell::new(entries.clone()));
    let seen = table.clone();
    e.register_double(MAP_FIRST_POSITION, move |_, _| {
        u32::from(!seen.borrow().is_empty()).into_ret()
    });
    let seen = table.clone();
    e.register_double(QUEUED_ATTACH_MAP_GET_NEXT, move |e, a| {
        let index = e.mem.u32(a[1]) as usize - 1;
        let (key, node_3d) = seen.borrow()[index];
        e.mem.set_u32(a[2], key);
        e.mem.set_u32(a[3], node_3d);
        e.mem.set_u32(a[3] + 4, queued_node);
        let next = if index + 1 < seen.borrow().len() {
            index + 2
        } else {
            0
        };
        e.mem.set_u32(a[1], next as u32);
        Ret::default()
    });
    e.register_double(FIND_REFERENCE_FOR_3D, move |_, a| {
        refs.iter()
            .find(|(node, _)| *node == a[0])
            .map(|(_, r)| *r)
            .unwrap_or(0)
            .into_ret()
    });
    let _ = cell_record(e, QUEUED_ATTACH_MAP_CLEAR, 0);
    cell_quiet(e, &[ATTACH_ENTRY_DESTRUCT]);
    answer(e, queued_node, 0x14, 1);
    args![].to_vec()
}

fn prepare_box_multi_bound_shape_by_rotation(e: &mut Engine, stage: u32) -> Vec<u32> {
    n037_engine(e);
    let this = e.mem.alloc(0x4c);
    let angles = e.mem.alloc(0xc);
    e.mem.map(DOUBLE_SMALL, 8);
    e.mem.set_u64(DOUBLE_SMALL, 0.01f64.to_bits());
    e.mem.set_u32(angles + 4, f(0.005));
    if stage == 0 {
        return ([this, angles]).to_vec();
    }

    let _ = e.call(0x004a_6e30, &[this, angles]).u32();

    e.mem.set_u32(angles + 8, f(-0.5));
    ([this, angles]).to_vec()
}

fn prepare_clear_reference_sounds_drains_the_map_and_tells_the_owners(e: &mut Engine) -> Vec<u32> {
    engine2(e);
    let slot_e8 = 0x00ff_0160;
    let slot_dc = 0x00ff_0161;
    stub(e, &[slot_e8, slot_dc]);
    let owner_object = object_with(e, 0x40, &[(0xe8, slot_e8)]);
    let target = object_with(e, 0x40, &[(0xdc, slot_dc)]);
    let reference = refr(e, 0x30, &[(0x1d0, SPARE_SLOT)]);
    returns(e, SPARE_SLOT, 0x9000);

    returns(e, 0x004b_9ba0, 1);
    e.register_double(0x006b_7f20, move |e, a| {
        e.mem.set_u32(a[1], 0);
        e.mem.set_u32(a[2], reference);
        e.mem.set_u32(a[3], 0x4444);
        Ret::default()
    });
    returns(e, 0x0054_97a0, 1);
    returns(e, 0x0096_11e0, owner_object);
    returns(e, 0x0054_5960, target);
    stub(e, &[0x0056_9ae0, 0x0043_8af0]);
    start_log(e);
    args![].to_vec()
}

fn prepare_clear_reference_sounds_skips_entries_of_the_same_cell_or_without_target(
    e: &mut Engine,
) -> Vec<u32> {
    engine2(e);
    let reference = refr(e, 0x30, &[(0x1d0, SPARE_SLOT)]);
    returns(e, SPARE_SLOT, 0x9000);

    let firsts = std::rc::Rc::new(std::cell::Cell::new(0u32));
    let counted = firsts.clone();
    e.register_double(0x004b_9ba0, move |_, _| {
        counted.set(counted.get() + 1);
        Ret {
            eax: 1,
            ..Ret::default()
        }
    });

    let values = std::rc::Rc::new(std::cell::RefCell::new(vec![0u32, 0x4444, 0x5555]));
    e.register_double(0x006b_7f20, move |e, a| {
        let position = e.mem.u32(a[1]);
        e.mem
            .set_u32(a[1], if position < 3 { position + 1 } else { 0 });
        e.mem.set_u32(a[2], reference);
        e.mem.set_u32(a[3], values.borrow_mut().remove(0));
        Ret::default()
    });

    let cells = std::rc::Rc::new(std::cell::RefCell::new(vec![7u32, 8]));
    e.register_double(0x0054_97a0, move |_, _| Ret {
        eax: cells.borrow_mut().remove(0),
        ..Ret::default()
    });
    let models = std::rc::Rc::new(std::cell::RefCell::new(vec![7u32, 9]));
    e.register_double(0x0096_11e0, move |_, _| Ret {
        eax: models.borrow_mut().remove(0),
        ..Ret::default()
    });
    returns(e, 0x0054_5960, 0);
    stub(e, &[0x0056_9ae0, 0x0043_8af0]);
    start_log(e);
    args![].to_vec()
}

fn prepare_follower_swim_breadcrumbs_record_appends_a_crumb_on_a_state_change(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    session_engine(e);
    e.register_double(EXTRA_OPERATOR_NEW, |e, a| extra_ret(e.mem.alloc(a[0])));
    let appended: Rc<RefCell<Vec<u32>>> = Rc::default();
    let log = appended.clone();
    e.register_double(CRUMB_LIST_ADD, move |e, a| {
        log.borrow_mut().push(e.mem.u32(a[1]));
        Ret::default()
    });
    let this = dirty_object(e, 0x28);
    let set = |e: &mut Engine, state: u32, nav_mesh: u32| {
        e.mem.set_u32(this + 0xc, state);
        e.mem.set_u32(this + 0x10, 1.0f32.to_bits());
        e.mem.set_u32(this + 0x14, 2.0f32.to_bits());
        e.mem.set_u32(this + 0x18, 3.0f32.to_bits());
        e.mem.set_u32(this + 0x1c, nav_mesh);
    };
    let (x, y, z) = (4.0f32.to_bits(), 5.0f32.to_bits(), 6.0f32.to_bits());

    set(e, 1, 0x70);
    if stage == 0 {
        return args![this, 0u32, x, y, z, 0x71u32].to_vec();
    }

    set(e, 0, 0x70);
    if stage == 1 {
        return args![this, 1u32, x, y, z, 0x71u32].to_vec();
    }

    if stage == 2 {
        return args![this, 1u32, x, y, z, 0x72u32].to_vec();
    }

    set(e, 1, 0x70);
    if stage == 3 {
        return args![this, 2u32, x, y, z, 0x71u32].to_vec();
    }

    set(e, 2, 0x70);
    args![this, 3u32, x, y, z, 0x71u32].to_vec()
}

fn prepare_water_zone_map_add_and_remove_keep_the_highest_zone(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    session_engine(e);
    let entries = zone_map(e);
    let this = dirty_object(e, 0x20);
    e.mem.set_u32(this + 0x1c, 0);
    let low = zone_with_height(e, 2.0);
    let high_a = zone_with_height(e, 7.0);
    let high_b = zone_with_height(e, 7.0);
    extra_start_log(e);
    if stage == 0 {
        return args![this, low, 1u32].to_vec();
    }

    e.call(0x0043_7850, &args![this, low, 1u32]);

    if stage == 1 {
        return args![this, high_a, 1u32].to_vec();
    }

    e.call(0x0043_7850, &args![this, high_a, 1u32]);
    if stage == 2 {
        return args![this, high_b, 1u32].to_vec();
    }

    e.call(0x0043_7850, &args![this, high_b, 1u32]);

    let floor = zone_with_height(e, f32::from_bits(0xff7f_ffff));
    if stage == 3 {
        return args![this, floor, 1u32].to_vec();
    }

    e.call(0x0043_7850, &args![this, floor, 1u32]);

    entries.borrow_mut()[0].1 = 3;
    if stage == 4 {
        return args![this, low, 0u32].to_vec();
    }

    e.call(0x0043_7850, &args![this, low, 0u32]);

    args![this, high_b, 0u32].to_vec()
}

fn prepare_water_zone_map_remove_of_the_last_zone_leaves_the_highest_alone(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    session_engine(e);
    let _ = zone_map(e);
    let this = dirty_object(e, 0x20);
    let only = zone_with_height(e, 4.0);
    if stage == 0 {
        return args![this, only, 1u32].to_vec();
    }

    e.call(0x0043_7850, &args![this, only, 1u32]);
    args![this, only, 0u32].to_vec()
}

fn prepare_is_an_owner_without_owner_everybody_owns(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let this = owned(e, 0);
    if stage == 0 {
        return args![this, 0x55u32, false].to_vec();
    }

    e.call(0x0057_85e0, &args![this, 0x55u32, false]);
    args![this, 0u32, false].to_vec()
}

fn prepare_is_an_owner_compares_the_actors_form_with_the_owner(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let owner = form(e, 0x30, 0);
    let this = owned(e, owner);
    if stage == 0 {
        return args![this, 0u32, false].to_vec();
    }

    e.call(0x0057_85e0, &args![this, 0u32, false]);

    let get_form = 0x00ff_00c0;
    returns(e, get_form, owner);
    let actor = object_with(e, 0x80, &[(0x1a4, get_form)]);
    if stage == 1 {
        return args![this, actor, false].to_vec();
    }

    e.call(0x0057_85e0, &args![this, actor, false]);

    returns(e, get_form, 0);
    e.mem.set_u32(actor + 0x20, owner);
    if stage == 2 {
        return args![this, actor, false].to_vec();
    }

    e.call(0x0057_85e0, &args![this, actor, false]);

    let other = form(e, 0x30, 0);
    e.mem.set_u32(actor + 0x20, other);
    args![this, actor, false].to_vec()
}

fn prepare_actors_owned_by_npc(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let npc = form(e, 8, 0);
    let this = owned(e, npc);
    let get_form = 0x00ff_00c0;

    let actor_form = form(e, 0x2a, 0);
    returns(e, get_form, actor_form);
    let actor = object_with(e, 0x80, &[(0x1a4, get_form)]);
    e.register_double(EXTRA_DYNAMIC_CAST, |_, a| a[0].into_ret());
    returns(e, 0x008b_8e90, 1);
    if stage == 0 {
        return args![this, actor, false].to_vec();
    }

    e.call(0x0057_85e0, &args![this, actor, false]);
    e.mem.set_u32(npc + 0x34, 0x200);
    start_log(e);
    if stage == 1 {
        return args![this, actor, false].to_vec();
    }

    e.call(0x0057_85e0, &args![this, actor, false]);
    let _ = take_log(e);

    e.mem.set_u32(npc + 0x34, 0);
    if stage == 2 {
        return args![this, actor, true].to_vec();
    }

    e.call(0x0057_85e0, &args![this, actor, true]);

    returns(e, 0x008b_8e90, 0);
    args![this, actor, true].to_vec()
}

fn prepare_is_an_owner_never_matches_a_faction_owner_by_value(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let faction = form(e, 0x2a, 0);
    let this = owned(e, faction);
    returns(e, 0x0056_7960, 0x6000);
    returns_float(e, 0x0052_6ac0, 1.0);
    e.mem.set_f64(OWNERSHIP_VALUE_LIMIT, 1.0);
    let get_form = 0x00ff_00c0;
    let actor_form = form(e, 0x30, 0);
    returns(e, get_form, actor_form);
    let actor = object_with(e, 0x80, &[(0x1a4, get_form)]);
    if stage == 0 {
        return args![this, actor, false].to_vec();
    }

    e.call(0x0057_85e0, &args![this, actor, false]);
    args![this, actor, true].to_vec()
}

fn prepare_copy_primitive_bounds_first_branch_copies_the_box_to_the_target(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine2(e);
    primitive_world(e);
    returns(e, 0x0042_2120, 0x4000);
    returns(e, 0x0042_0dd0, 0x4100);
    let (base, _target) = [(0x1001u32, 0x4000u32), (0x1002, 0x4100)][0];

    let this = refr_with_base(e, base);
    start_log(e);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0057_ada0, &args![this]);
    let log = take_log(e);

    let _made = calls_to(&log, 0x0045_2dc0);

    let (base, _target) = [(0x1001u32, 0x4000u32), (0x1002, 0x4100)][1];

    let this = refr_with_base(e, base);
    start_log(e);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x0057_ada0, &args![this]);
    let log = take_log(e);

    let _ = calls_to(&log, 0x0045_2dc0);

    returns(e, 0x0042_2120, 0);
    let this = refr_with_base(e, 0x1001);
    start_log(e);
    if stage == 2 {
        return args![this].to_vec();
    }

    e.call(0x0057_ada0, &args![this]);
    let _ = take_log(e);

    returns(e, EXTRA_LIST_GET_PRIMITIVE, 0);
    start_log(e);
    if stage == 3 {
        return args![this].to_vec();
    }

    e.call(0x0057_ada0, &args![this]);

    returns(e, EXTRA_LIST_GET_PRIMITIVE, 0x5555);
    let other = refr_with_base(e, 0x1fff);
    start_log(e);
    args![other].to_vec()
}

fn prepare_copy_primitive_bounds_second_branch_moves_the_shape_node(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine2(e);
    let (_primitive, _) = primitive_world(e);
    let slot8c = 0x00ff_0180;
    let slotb8 = 0x00ff_0181;
    stub(e, &[slotb8]);
    let plain = std::rc::Rc::new(std::cell::Cell::new(1u32));
    let plain_in = plain.clone();
    e.register_double(slot8c, move |_, _| Ret {
        eax: plain_in.get(),
        ..Ret::default()
    });
    let node = object_with(e, 0x40, &[(0x8c, slot8c), (0xb8, slotb8)]);
    returns(e, 0x0042_0ed0, 0x4200);
    returns(e, 0x0066_29f0, 0x4300);
    returns(e, 0x0042_2020, 0x4400);
    returns(e, 0x0043_b230, node);
    stub(e, &[0x0043_9680, 0x0043_96b0, 0x004a_ddc0]);
    let reference_position = e.mem.alloc(16);
    returns(e, 0x0043_0830, reference_position);
    let zero_matches = std::rc::Rc::new(std::cell::Cell::new(1u32));
    let zero_in = zero_matches.clone();
    e.register_double(0x0043_90c0, move |_, _| Ret {
        eax: zero_in.get(),
        ..Ret::default()
    });
    let this = refr_with_base(e, 0x1003);

    start_log(e);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0057_ada0, &args![this]);
    let _log = take_log(e);

    plain.set(0);
    start_log(e);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x0057_ada0, &args![this]);
    let _log = take_log(e);

    zero_matches.set(0);
    plain.set(1);
    start_log(e);
    if stage == 2 {
        return args![this].to_vec();
    }

    e.call(0x0057_ada0, &args![this]);
    let _log = take_log(e);

    plain.set(0);
    start_log(e);
    if stage == 3 {
        return args![this].to_vec();
    }

    e.call(0x0057_ada0, &args![this]);
    let _log = take_log(e);

    let other = refr_with_base(e, 0x1004);
    start_log(e);
    if stage == 4 {
        return args![other].to_vec();
    }

    e.call(0x0057_ada0, &args![other]);
    let _ = take_log(e);

    returns(e, 0x0042_0ed0, 0);
    start_log(e);
    args![this].to_vec()
}

fn prepare_add_addon_nodes_detaches_base_children_and_attaches_the_record(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);

    let detach = 0x00ff_00b0;
    returns(e, detach, 0);
    let child = object_with(e, 0x80, &[(0x0c, AS_NODE_SELF), (0xf0, detach)]);
    let attach = 0x00ff_00b1;
    returns(e, attach, 0);
    let root = object_with(e, 0x80, &[(0x0c, AS_NODE_SELF), (0xdc, attach)]);
    e.mem.set_u32(root + 0x20, 1);
    e.mem.set_u32(root + 0x24, child);

    e.register_double(0x0041_3f40, |_, a| a[0].into_ret());
    returns(e, 0x0048_af70, 1);
    e.register_double(0x0043_b1b0, |_, a| a[0].into_ret());
    e.register_double(STRNCMP, |e, a| {
        i32::from(e.mem.u32(a[0] + 0x10) != 0).into_ret()
    });

    addon_world(e, &[]);
    start_log(e);
    if stage == 0 {
        return args![root].to_vec();
    }

    e.call(0x0057_7e20, &args![root]);
    let _log = take_log(e);

    e.mem.set_u32(child + 0x10, 1);
    start_log(e);
    if stage == 1 {
        return args![root].to_vec();
    }

    e.call(0x0057_7e20, &args![root]);
    let _ = take_log(e);
    args![0u32].to_vec()
}

fn prepare_add_addon_nodes_attaches_a_randomized_record(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let attach = 0x00ff_00b1;
    returns(e, attach, 0);
    let root = object_with(e, 0x80, &[(0x0c, AS_NODE_SELF), (0xdc, attach)]);

    let created = node(e, &[]);
    let make = 0x00ff_00b2;
    returns(e, make, created);
    let second_getter = 0x00ff_00b3;
    returns(e, second_getter, 0x6000);
    let vtable = e.mem.u32(created);
    e.mem.set_u32(vtable + 0x10, second_getter);
    let record = object_with(e, 0x80, &[(0x178, make)]);
    addon_world(e, &[(root, record)]);
    returns(e, 0x0048_cee0, 1);
    returns(e, 0x0044_8bf0, 0);
    stub(e, &[0x0056_c7d0, 0x0049_02f0, 0x0057_6660]);

    returns(e, 0x0048_7f50, 1234);
    e.mem.set_f64(RANDOM_DIVISOR, 100.0);

    returns(e, 0x0043_b230, 0);
    returns(e, 0x00a5_9d30, 0);
    start_log(e);
    if stage == 0 {
        return args![root].to_vec();
    }

    e.call(0x0057_7e20, &args![root]);
    let _log = take_log(e);

    let entry = e.mem.alloc(16);
    e.register_double(0x0043_b230, move |_, a| Ret {
        eax: if a[0] == created { entry } else { 0 },
        ..Ret::default()
    });
    returns(e, 0x004a_8a90, 0);
    stub(e, &[0x0062_1b20]);
    start_log(e);
    if stage == 1 {
        return args![root].to_vec();
    }

    e.call(0x0057_7e20, &args![root]);
    let _ = take_log(e);

    returns(e, 0x0044_8bf0, 1);
    start_log(e);
    args![root].to_vec()
}

fn prepare_canopy_shadow_paints_the_pixels_within_the_radius(e: &mut Engine) -> Vec<u32> {
    let (_, c, _bits) = painting_engine(e, 32.0);
    cell_start_log(e);
    args![c, 0.0f32, 0.0f32, 0.0f32, 64u32, 0u32].to_vec()
}

fn prepare_canopy_shadow_saturates_set_pixels_and_defaults_the_radius(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (_, c, bits) = painting_engine(e, 32.0);
    e.mem.set_u8(bits + 32 * 64 + 32, 9);
    if stage == 0 {
        return args![c, 0.0f32, 0.0f32, 0.0f32, 0u32, 0u32].to_vec();
    }

    e.call(0x0054_7ad0, &args![c, 0.0f32, 0.0f32, 0.0f32, 0u32, 0u32]);

    let (_, c, _bits) = painting_engine(e, 32.0);
    args![c, 0.0f32, 0.0f32, 0.0f32, 0x401u32, 0u32].to_vec()
}

fn prepare_canopy_shadow_hands_pixels_beyond_the_edge_to_the_neighbour(e: &mut Engine) -> Vec<u32> {
    let (masks, c, _bits) = painting_engine(e, 63.0);
    let neighbour_table = neighbours(e);
    let east = cell(e);
    neighbour_table.borrow_mut().insert((101, 200), east.addr());
    let (_, _, _east_bits) = give_mask(e, &masks, east, 64, 0);
    args![c, 0.0f32, 0.0f32, 0.0f32, 128u32, 0u32].to_vec()
}

fn prepare_canopy_shadow_is_skipped_for_interiors_missing_names_and_land(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (_, c, _bits) = painting_engine(e, 32.0);
    e.mem.set_u8(c.addr() + 0x24, 1);
    if stage == 0 {
        return args![c, 0.0f32, 0.0f32, 0.0f32, 64u32, 0u32].to_vec();
    }

    e.call(0x0054_7ad0, &args![c, 0.0f32, 0.0f32, 0.0f32, 64u32, 0u32]);

    let (_, c, _bits) = painting_engine(e, 32.0);
    e.set_global(CANOPY_DISABLED_FLAG, 1u8);
    if stage == 1 {
        return args![c, 0.0f32, 0.0f32, 0.0f32, 64u32, 0u32].to_vec();
    }

    e.call(0x0054_7ad0, &args![c, 0.0f32, 0.0f32, 0.0f32, 64u32, 0u32]);

    let (_, c, _bits) = painting_engine(e, 32.0);
    let empty = e.mem.alloc(8);
    e.register_double(STRING_GET_TEXT, move |_, _| empty.into_ret());
    if stage == 2 {
        return args![c, 0.0f32, 0.0f32, 0.0f32, 64u32, 0u32].to_vec();
    }

    e.call(0x0054_7ad0, &args![c, 0.0f32, 0.0f32, 0.0f32, 64u32, 0u32]);

    let (_, c, _bits) = painting_engine(e, 32.0);
    e.mem.set_u32(c.addr() + 0x4c, 0);
    if stage == 3 {
        return args![c, 0.0f32, 0.0f32, 0.0f32, 64u32, 0u32].to_vec();
    }

    e.call(0x0054_7ad0, &args![c, 0.0f32, 0.0f32, 0.0f32, 64u32, 0u32]);

    let (_, c, _) = painting_engine(e, 32.0);
    cell_returns(e, TREE_UPDATE_FLAG, 1);
    let _ = cell_record(e, TREE_MANAGER_REFRESH, 0);
    args![c, 0.0f32, 0.0f32, 0.0f32, 64u32, 0u32].to_vec()
}

fn prepare_copy_owned_references_builds_an_item_change_for_container_kinds(
    e: &mut Engine,
) -> Vec<u32> {
    let (_duplicates, _counts, _adds, _) = copy_engine(e);
    let _ = cell_record(e, ITEM_CHANGE_SET_COUNT_DELTA, 0);
    let c = cell(e);
    let item = cell_object(e);
    let destination = cell_object(e);
    let first = cell_owned(e, 0x18, 0);
    e.mem.set_u32(first + 0x44, 0xfffe);
    let counted = cell_owned(e, 0x73, 0);
    e.mem.set_u32(counted + 0x44, 3);
    embedded_list(e, c.addr() + 0xac, &[first, counted]);
    let _ = cell_record(e, EXTRA_LIST_SET_REFERENCE, 0);
    cell_start_log(e);
    args![c, item, destination].to_vec()
}

fn prepare_copy_owned_references_skips_what_the_item_does_not_own(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (_, _counts, _adds, _merges) = copy_engine(e);
    let c = cell(e);
    let item = cell_object(e);
    let destination = cell_object(e);

    e.mem.set_u32(item + 0x44, 0);
    let excluded = cell_owned(e, 0x18, 0);
    e.mem.set_u32(item + 0x44, excluded);
    let temporary = cell_owned(e, 0x18, 0x800);
    let flag_20 = cell_owned(e, 0x18, 0x20);
    let ownerless = cell_owned(e, 0x18, 0);
    e.mem.set_u32(ownerless + 0x310, 0);
    let not_an_owner = cell_owned(e, 0x18, 0);
    e.mem.set_u32(not_an_owner + 0x314, 0);
    let other_kind = cell_owned(e, 0x15, 0);
    let qualifying = cell_owned(e, 0x18, 0);
    embedded_list(
        e,
        c.addr() + 0xac,
        &[
            excluded,
            temporary,
            flag_20,
            ownerless,
            not_an_owner,
            other_kind,
            qualifying,
        ],
    );
    if stage == 0 {
        return args![c, item, destination].to_vec();
    }

    e.call(0x0054_b260, &args![c, item, destination]);

    cell_start_log(e);
    if stage == 1 {
        return args![c, 0u32, destination].to_vec();
    }

    e.call(0x0054_b260, &args![c, 0u32, destination]);
    args![c, item, 0u32].to_vec()
}

fn prepare_copy_owned_references_merges_the_container_changes_of_type_0x1b(
    e: &mut Engine,
) -> Vec<u32> {
    let (_, _, _adds, _merges) = copy_engine(e);
    let c = cell(e);
    let item = cell_object(e);
    let destination = cell_object(e);
    let with_changes = cell_owned(e, 0x1b, 0);
    e.mem.set_u32(with_changes + 0x44, 0x4444);
    let without = cell_owned(e, 0x1b, 0);
    embedded_list(e, c.addr() + 0xac, &[with_changes, without]);
    args![c, item, destination].to_vec()
}

fn prepare_copy_owned_references_stops_at_an_empty_list_entry(e: &mut Engine) -> Vec<u32> {
    let (_, _, _adds, _) = copy_engine(e);
    let c = cell(e);
    let item = cell_object(e);
    let destination = cell_object(e);
    let ok = cell_owned(e, 0x18, 0);

    embedded_list(e, c.addr() + 0xac, &[0, ok]);
    args![c, item, destination].to_vec()
}

fn prepare_play_dialogue_line_plays_the_line_and_hands_back_the_handle(e: &mut Engine) -> Vec<u32> {
    engine2(e);
    let world = speech_world(e, b"line.wav");
    let this = world.this;
    start_log(e);
    args![this, world.out, 0x44u32, 0x55u32, 0u8, 1u8, 0u8, 0u32, 1u8].to_vec()
}

fn prepare_play_dialogue_line_flags_by_3d_and_variant(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine2(e);
    let world = speech_world(e, b"line.wav");
    let this = world.this;
    let model = 0x6000;
    returns(e, SPARE_SLOT, model);
    stub(
        e,
        &[HANDLE_SET_POSITION, HANDLE_SET_MIN_MAX, HANDLE_SET_FOLLOW],
    );
    let position = e.mem.alloc(16);
    for (i, v) in [1.0f32, 2.0, 3.0].iter().enumerate() {
        e.mem.set_f32(position + 4 * i as u32, *v);
    }
    returns(e, 0x0045_bb80, position);
    let range = e.mem.alloc(8);
    e.mem.set_f32(range, 5.0);
    e.register_double(0x0040_3e20, |e, a| {
        let target = e.mem.alloc(4);
        e.mem.set_f32(
            target,
            if a[0] == OBJECT_SOUND_RANGE_MIN {
                5.0
            } else {
                50.0
            },
        );
        target.into_ret()
    });
    let (ignore_3d, variant, _flags) = [
        (0u8, 1u8, 0x102u32),
        (0, 0, 0x106),
        (1, 1, 0x101),
        (1, 0, 0x105),
    ][0];

    start_log(e);
    if stage == 0 {
        return args![this, world.out, 1u32, 2u32, ignore_3d, variant, 0u8, 0u32, 0u8].to_vec();
    }

    e.call(
        0x0057_8a80,
        &args![this, world.out, 1u32, 2u32, ignore_3d, variant, 0u8, 0u32, 0u8],
    );
    let log = take_log(e);

    if ignore_3d == 0 {
        let _handle = calls_to(&log, PLAY_SOUND_HANDLE)[0][0];
    }

    let (ignore_3d, variant, _flags) = [
        (0u8, 1u8, 0x102u32),
        (0, 0, 0x106),
        (1, 1, 0x101),
        (1, 0, 0x105),
    ][1];

    start_log(e);
    if stage == 1 {
        return args![this, world.out, 1u32, 2u32, ignore_3d, variant, 0u8, 0u32, 0u8].to_vec();
    }

    e.call(
        0x0057_8a80,
        &args![this, world.out, 1u32, 2u32, ignore_3d, variant, 0u8, 0u32, 0u8],
    );
    let log = take_log(e);

    if ignore_3d == 0 {
        let _handle = calls_to(&log, PLAY_SOUND_HANDLE)[0][0];
    }

    let (ignore_3d, variant, _flags) = [
        (0u8, 1u8, 0x102u32),
        (0, 0, 0x106),
        (1, 1, 0x101),
        (1, 0, 0x105),
    ][2];

    start_log(e);
    if stage == 2 {
        return args![this, world.out, 1u32, 2u32, ignore_3d, variant, 0u8, 0u32, 0u8].to_vec();
    }

    e.call(
        0x0057_8a80,
        &args![this, world.out, 1u32, 2u32, ignore_3d, variant, 0u8, 0u32, 0u8],
    );
    let log = take_log(e);

    if ignore_3d == 0 {
        let _ = calls_to(&log, PLAY_SOUND_HANDLE)[0][0];
    }

    let (ignore_3d, variant, _flags) = [
        (0u8, 1u8, 0x102u32),
        (0, 0, 0x106),
        (1, 1, 0x101),
        (1, 0, 0x105),
    ][3];

    start_log(e);
    args![this, world.out, 1u32, 2u32, ignore_3d, variant, 0u8, 0u32, 0u8].to_vec()
}

fn prepare_play_dialogue_line_reads_the_lip_sync_length_and_shows_the_subtitle(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine2(e);
    let world = speech_world(e, b"line.wav");
    let this = world.this;

    stub(e, &[0x0040_37b0, 0x0040_37f0, 0x0040_37d0, 0x004d_5850]);
    returns(e, 0x004d_5ad0, 1);
    let lip = e.mem.alloc(8);
    e.mem.set_u32(lip, 90);
    returns(e, 0x004d_52d0, lip);
    e.map(0x0101_d000, 0x1000);
    e.mem.set_f64(FRAMES_PER_SECOND, 30.0);

    let setting = e.mem.alloc(4);
    e.mem.set_u8(setting, 1);
    returns(e, 0x0040_8d60, setting);
    start_log(e);
    if stage == 0 {
        return args![this, world.out, 1u32, 0x55u32, 0u8, 1u8, 1u8, 0u32, 1u8].to_vec();
    }

    e.call(
        0x0057_8a80,
        &args![this, world.out, 1u32, 0x55u32, 0u8, 1u8, 1u8, 0u32, 1u8],
    );
    let _ = take_log(e);

    returns(e, 0x004d_5ad0, 0);
    start_log(e);
    if stage == 1 {
        return args![this, world.out, 1u32, 0x55u32, 0u8, 1u8, 1u8, 0u32, 1u8].to_vec();
    }

    e.call(
        0x0057_8a80,
        &args![this, world.out, 1u32, 0x55u32, 0u8, 1u8, 1u8, 0u32, 1u8],
    );

    e.mem.set_u8(setting, 0);
    let actor = refr(
        e,
        0x2a,
        &[
            (0x100, RETURNS_TRUE),
            (0x1d0, SPARE_SLOT),
            (0x1f4, 0x00ff_0170),
        ],
    );
    returns(e, 0x008c_1bc0, 1);
    start_log(e);
    args![actor, world.out, 1u32, 0x55u32, 0u8, 1u8, 0u8, 0u32, 0u8].to_vec()
}

fn prepare_play_dialogue_line_without_a_sound_file_calls_the_completion_callback_directly(
    e: &mut Engine,
) -> Vec<u32> {
    engine2(e);
    let world = speech_world(e, b"");
    let this = world.this;
    start_log(e);
    args![this, world.out, 1u32, 0x55u32, 0u8, 1u8, 0u8, 0u32, 0u8].to_vec()
}

fn prepare_play_dialogue_line_without_a_dialogue_item_only_returns_the_handle(
    e: &mut Engine,
) -> Vec<u32> {
    engine2(e);
    let world = speech_world(e, b"line.wav");
    returns(e, 0x0061_b320, 0);
    start_log(e);
    args![world.this, world.out, 1u32, 2u32, 0u8, 0u8, 0u8, 0u32, 0u8].to_vec()
}

fn prepare_owned_object_check_an_owned_plain_object_is_stealing_unless_the_player_owns_it(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine2(e);
    let owner = form(e, 0x2a, 0);
    let player = stealing_world(e, owner);
    let this = refr(e, 0x30, &[]);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0057_9690, &args![this]);

    returns(e, 0x0056_7790, 0);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x0057_9690, &args![this]);

    returns(e, 0x0056_7790, owner);
    let creature = refr(e, 0x2b, &[]);
    if stage == 2 {
        return args![creature].to_vec();
    }

    e.call(0x0057_9690, &args![creature]);

    let flagged = 0x00ff_0121;
    returns(e, flagged, 1);
    e.mem.set_u32(e.mem.u32(player) + 0x22c, flagged);
    args![this].to_vec()
}

fn prepare_owned_object_check_beds_and_actors(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine2(e);
    let owner = form(e, 0x2a, 0);
    stealing_world(e, owner);

    let bed = refr(e, 0x27, &[]);
    returns(e, 0x0050_9420, 1);
    if stage == 0 {
        return args![bed].to_vec();
    }

    e.call(0x0057_9690, &args![bed]);
    returns(e, 0x0050_9420, 0);
    if stage == 1 {
        return args![bed].to_vec();
    }

    e.call(0x0057_9690, &args![bed]);
    returns(e, 0x0056_7790, 0);
    if stage == 2 {
        return args![bed].to_vec();
    }

    e.call(0x0057_9690, &args![bed]);
    returns(e, 0x0056_7790, owner);

    let flagged = 0x00ff_0122;
    returns(e, flagged, 0);
    let actor = refr(e, 0x2a, &[(0x22c, flagged)]);
    returns(e, 0x0056_7790, 0);
    returns(e, 0x0049_97b0, 1);
    if stage == 3 {
        return args![actor].to_vec();
    }

    e.call(0x0057_9690, &args![actor]);
    returns(e, flagged, 1);
    if stage == 4 {
        return args![actor].to_vec();
    }

    e.call(0x0057_9690, &args![actor]);

    let slot18 = 0x00ff_0123;
    returns(e, slot18, 1);
    let target = e.mem.alloc(0x40);
    let inner = object_with(e, 0x10, &[(0x18, slot18)]);
    e.mem.set_u32(target + 0x30, e.mem.u32(inner));
    returns(e, EXTRA_DYNAMIC_CAST, target);
    let creature = refr(e, 0x2b, &[(0x22c, flagged)]);
    returns(e, flagged, 0);
    if stage == 5 {
        return args![creature].to_vec();
    }

    e.call(0x0057_9690, &args![creature]);
    returns(e, slot18, 0);
    args![creature].to_vec()
}

fn prepare_owned_object_check_doors(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine2(e);
    let owner = form(e, 0x2a, 0);
    let _ = stealing_world(e, owner);
    let door = refr(e, 0x1c, &[]);

    owner_for_first_calls(e, owner, 3);
    returns(e, 0x0051_8f00, 1);
    if stage == 0 {
        return args![door].to_vec();
    }

    e.call(0x0057_9690, &args![door]);
    returns(e, 0x0051_8f00, 0);
    returns(e, 0x0056_9160, 0x6000);
    returns(e, 0x0050_21a0, 1);
    owner_for_first_calls(e, owner, 3);
    start_log(e);
    if stage == 1 {
        return args![door].to_vec();
    }

    e.call(0x0057_9690, &args![door]);
    let _ = take_log(e);

    returns(e, 0x0050_21a0, 0);
    returns(e, GET_TELEPORT_DATA, 0);
    owner_for_first_calls(e, owner, 3);
    if stage == 2 {
        return args![door].to_vec();
    }

    e.call(0x0057_9690, &args![door]);
    let teleport = e.mem.alloc(8);
    let cell = e.mem.alloc(0x40);
    let cell_owner = form(e, 0x2a, 0);
    returns(e, GET_TELEPORT_DATA, teleport);
    returns(e, 0x0043_a2b0, cell);
    returns(e, 0x0054_6a40, cell_owner);
    returns(e, 0x0042_5fd0, 1);
    returns(e, 0x0054_43e0, 0);
    returns(e, 0x0047_d740, 0);
    let _ = |e: &mut Engine| {
        owner_for_first_calls(e, owner, 3);
        e.call(0x0057_9690, &args![door]).bool()
    };

    returns(e, 0x0047_d740, 1);

    returns(e, 0x0047_d740, 0);
    returns(e, 0x0054_43e0, 1);

    returns(e, 0x0054_43e0, 0);
    returns(e, 0x0042_5fd0, 0);

    returns(e, 0x0042_5fd0, 1);
    returns(e, 0x0054_6a40, 0);

    let npc = form(e, 8, 0);
    returns(e, 0x0054_6a40, npc);
    returns(e, 0x0047_d7c0, 0);

    returns(e, 0x0047_d7c0, 1);

    returns(e, 0x0056_7790, 0);
    returns(e, 0x0047_d7c0, 0);
    returns(e, 0x0054_6ca0, 0);
    if stage == 3 {
        return args![door].to_vec();
    }

    e.call(0x0057_9690, &args![door]);
    start_log(e);
    returns(e, 0x0054_6ca0, 1);
    args![door].to_vec()
}

fn prepare_owned_object_check_jip_g31_door_answer_stands(e: &mut Engine, stage: u32) -> Vec<u32> {
    use engine_core::extend::jip_patches;
    engine2(e);
    let owner = form(e, 0x2a, 0);
    stealing_world(e, owner);
    let door = refr(e, 0x1c, &[]);

    returns(e, 0x0051_8f00, 0);
    returns(e, GET_TELEPORT_DATA, 0);
    const CHECK_OWNERSHIP: u32 = 0x0057_9942;
    thread_local! {static ANSWER:Cell<Option<u32>>=const{Cell::new(None)};}
    ANSWER.with(|v| v.set(Some(1)));
    e.on_site(
        engine_core::extend::SiteSlot::new(engine_core::extend::Owner::Jip, CHECK_OWNERSHIP),
        |_, _| ANSWER.with(Cell::get),
    );
    if stage == 0 {
        return args![door].to_vec();
    }

    e.call(0x0057_9690, &args![door]);
    e.set_jip_patches(jip_patches::INSTALLED);
    if stage == 1 {
        return args![door].to_vec();
    }

    e.call(0x0057_9690, &args![door]);

    e.set_jip_patches(jip_patches::FIXES);
    if stage == 2 {
        return args![door].to_vec();
    }

    e.call(0x0057_9690, &args![door]);

    ANSWER.with(|v| v.set(Some(0)));
    if stage == 3 {
        return args![door].to_vec();
    }

    e.call(0x0057_9690, &args![door]);
    ANSWER.with(|v| v.set(None));
    if stage == 4 {
        return args![door].to_vec();
    }

    e.call(0x0057_9690, &args![door]);
    ANSWER.with(|v| v.set(Some(1)));

    returns(e, 0x0056_9160, 0x6000);
    returns(e, 0x0050_21a0, 1);
    if stage == 5 {
        return args![door].to_vec();
    }

    e.call(0x0057_9690, &args![door]);

    returns(e, 0x0051_8f00, 1);
    if stage == 6 {
        return args![door].to_vec();
    }

    e.call(0x0057_9690, &args![door]);

    let thing = refr(e, 0x30, &[]);
    args![thing].to_vec()
}

fn prepare_set_node_direction_does_nothing_for_a_null_node(e: &mut Engine) -> Vec<u32> {
    engine(e);
    shape_doubles(e);
    start_log(e);
    args![0x11u32, 0u32].to_vec()
}

fn prepare_set_node_direction_converts_the_transform_and_walks_the_children(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    shape_doubles(e);
    let transform = filled(e, 13, 0x3f80_0000);
    returns(e, 0x0046_1130, transform);
    let child = walked_node(e, None);
    let root = walked_node(e, Some(child));
    start_log(e);
    args![0x11u32, root].to_vec()
}

fn prepare_set_node_direction_passes_the_transform_to_the_shape_setters(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    shape_doubles(e);
    let transform = filled(e, 13, 1);
    returns(e, 0x0046_1130, transform);
    let node = walked_node(e, None);

    returns(e, 0x0043_b610, 0x3000);
    returns(e, 0x006f_a820, 0x3100);
    returns(e, 0x004a_e6a0, 0x3200);
    returns(e, 0x0062_0b80, 0x5555);

    e.register_double(IS_KIND_OF, |_, a| (a[0] == 0x0126_82e8).into_ret());
    start_log(e);
    if stage == 0 {
        return args![0u32, node].to_vec();
    }

    e.call(0x0057_6d50, &args![0u32, node]);
    let log = take_log(e);
    let _ = calls_to(&log, 0x0056_df80)[0][0];

    e.register_double(IS_KIND_OF, |_, a| (a[0] == 0x0126_82dc).into_ret());
    start_log(e);
    if stage == 1 {
        return args![0u32, node].to_vec();
    }

    e.call(0x0057_6d50, &args![0u32, node]);
    let _ = take_log(e);

    e.register_double(IS_KIND_OF, |_, a| {
        (a[0] == 0x0126_82d0 || (a[0] == 0x0126_82dc && a[1] == 0x7001)).into_ret()
    });
    let get_inner = 0x00ff_0050;
    returns(e, get_inner, 0x7011);
    let wrapper = object_with(e, 0x20, &[(0x10, get_inner)]);
    e.register_double(0x004a_e750, move |_, _| Ret {
        eax: wrapper,
        ..Ret::default()
    });
    e.register_double(0x004a_3a40, |_, a| a[0].into_ret());
    start_log(e);
    args![0u32, node].to_vec()
}

fn prepare_clamped_reference_count_counts_and_clamps(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine2(e);
    stub(e, &[0x0048_4a10]);
    returns(e, 0x0054_5710, 0);
    returns(e, 0x0041_0220, 0);
    let this = refr(e, 0x30, &[]);
    if stage == 0 {
        return args![this, 1u8].to_vec();
    }

    e.call(0x0057_b240, &args![this, 1u8]);
    let loaded = loaded_data(e, this);
    e.mem.set_u32(loaded, 0x1111);
    e.mem.set_i32(loaded + 4, 5);
    if stage == 1 {
        return args![this, 1u8].to_vec();
    }

    e.call(0x0057_b240, &args![this, 1u8]);

    if stage == 2 {
        return args![this, 0u8].to_vec();
    }

    e.call(0x0057_b240, &args![this, 0u8]);

    e.mem.set_i32(loaded + 4, 0);
    args![this, 0u8].to_vec()
}

fn prepare_clamped_reference_count_back_on_land_takes_the_water_of_the_extra(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine2(e);
    stub(e, &[0x0048_4a10]);
    let this = refr(e, 0x30, &[]);
    let loaded = loaded_data(e, this);
    e.mem.set_i32(loaded + 4, 1);
    let inner = e.mem.alloc(0x20);
    let extra = e.mem.alloc(0x40);
    e.mem.set_u32(extra + 0x1c, inner);
    e.mem.set_u32(inner + 4 + 0x0c, 0x8123);
    returns(e, 0x0041_0220, extra);
    start_log(e);
    if stage == 0 {
        return args![this, 0u8].to_vec();
    }

    e.call(0x0057_b240, &args![this, 0u8]);
    let _ = take_log(e);

    let door = refr(e, 0x1c, &[]);
    let loaded = loaded_data(e, door);
    e.mem.set_i32(loaded + 4, 1);
    start_log(e);
    if stage == 1 {
        return args![door, 0u8].to_vec();
    }

    e.call(0x0057_b240, &args![door, 0u8]);

    returns(e, 0x0041_0220, 0);
    e.mem.set_i32(loaded + 4, 1);
    e.mem.set_u32(loaded, 0x55);
    args![door, 0u8].to_vec()
}

fn prepare_clamped_reference_count_entering_picks_the_first_water_of_the_cell(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine2(e);
    stub(e, &[0x0048_4a10]);
    let this = refr(e, 0x30, &[]);
    let cell = 0x7000;
    e.mem.set_u32(this + 0x40, cell);
    let loaded = loaded_data(e, this);
    e.mem.set_i32(loaded + 4, 0);

    let first = refr(e, 0x30, &[]);
    let second = refr(e, 0x30, &[]);
    let slot_first = e.mem.alloc(8);
    e.mem.set_u32(slot_first, first);
    let slot_second = e.mem.alloc(8);
    e.mem.set_u32(slot_second, second);
    returns(e, 0x0054_5710, 0xa1);
    e.register_double(BOUND_CENTER_ADDRESS, move |_, a| Ret {
        eax: if a[0] == 0xa1 {
            slot_first
        } else {
            slot_second
        },
        ..Ret::default()
    });
    e.register_double(LIST_NODE_NEXT, |_, a| {
        (if a[0] == 0xa1 { 0xa2 } else { 0 }).into_ret()
    });
    e.register_double(EXTRA_DYNAMIC_CAST, move |e, a| {
        let base_of_second = e.mem.u32(second + 0x20);

        Ret {
            eax: u32::from(a[0] == base_of_second),
            ..Ret::default()
        }
    });
    e.register_double(0x0045_2440, |_, a| (a[0] != 0).into_ret());
    start_log(e);
    if stage == 0 {
        return args![this, 1u8].to_vec();
    }

    e.call(0x0057_b240, &args![this, 1u8]);
    let _ = take_log(e);

    e.mem.set_u32(slot_first, 0);
    e.mem.set_i32(loaded + 4, 0);
    if stage == 1 {
        return args![this, 1u8].to_vec();
    }

    e.call(0x0057_b240, &args![this, 1u8]);

    e.mem.set_u32(this + 0x40, 0);
    e.mem.set_i32(loaded + 4, 0);
    if stage == 2 {
        return args![this, 1u8].to_vec();
    }

    e.call(0x0057_b240, &args![this, 1u8]);

    e.mem.set_i32(loaded + 4, 4);
    start_log(e);
    args![this, 1u8].to_vec()
}

fn prepare_talking_object_of_a_null_source_is_null(e: &mut Engine) -> Vec<u32> {
    talking_engine(e);
    extra_start_log(e);
    args![0u32, 0x55u32, 0u32].to_vec()
}

fn prepare_talking_object_copies_the_source_and_uses_its_cell(e: &mut Engine) -> Vec<u32> {
    talking_engine(e);
    set_player_process(e, None);
    let source = source_reference(e, 0x5000, 0, 0);
    let cell = e.mem.alloc(0x40);
    e.mem.set_u8(cell + 0x24, 1);
    e.mem.set_u32(source + 0x40, cell);
    extra_start_log(e);
    args![0u32, 0x55u32, source].to_vec()
}

fn prepare_talking_object_takes_the_persistent_cell_when_the_cell_is_refused(
    e: &mut Engine,
) -> Vec<u32> {
    talking_engine(e);
    set_player_process(e, None);
    let source = source_reference(e, 0, 0x7777, 0);

    extra_start_log(e);
    args![0u32, 0x55u32, source].to_vec()
}

fn prepare_talking_object_falls_back_to_the_cell_when_nothing_is_persistent(
    e: &mut Engine,
) -> Vec<u32> {
    talking_engine(e);
    set_player_process(e, None);
    let source = source_reference(e, 0, 0, 0);
    extra_start_log(e);
    args![0u32, 0x55u32, source].to_vec()
}

fn prepare_talking_object_with_an_unknown_process_kind_gets_no_process(e: &mut Engine) -> Vec<u32> {
    talking_engine(e);
    set_player_process(e, Some(9));
    let source = source_reference(e, 0, 0x7777, 0);
    e.register_double(GET_PROCESS_KIND, |e, a| {
        if a[0] == 0 {
            extra_ret(0)
        } else {
            extra_ret(e.mem.u32(a[0] + 0x28))
        }
    });
    extra_start_log(e);
    args![0u32, 0x55u32, source].to_vec()
}

fn prepare_remove_from_all_water_walks_the_zone_map_without_the_flag(e: &mut Engine) -> Vec<u32> {
    engine3(e);
    let water = 0x7777_0000;
    let tes = e.mem.alloc(8);
    e.set_global(GLOBAL_TES, tes);
    returns(e, GET_WATER_SYSTEM, water);
    returns(e, EXTRA_GET_DATA, 0xe0e0);
    returns(e, 0x0042_f1d0, 0x5000);
    returns(e, 0x004b_9ba0, 1);
    stub(
        e,
        &[
            0x0061_ff30,
            WATER_REMOVE_FROM_GROUP,
            0x004e_5fe0,
            EXTRA_REMOVE,
        ],
    );
    let this = refr(e, 0x30, &[]);
    let loaded = e.mem.alloc(0x20);
    e.mem.set_u32(this + 0x64, loaded);
    e.mem.set_u32(loaded, 0x1234);
    e.mem.set_i32(loaded + 4, 3);
    let mut zones = vec![];
    let mut holders = vec![];
    for i in 0..2u32 {
        let zone = e.mem.alloc(0x40);
        let holder = e.mem.alloc(0x40);
        e.mem.set_u32(zone + 0x10, 0x100 + i);
        e.mem.set_u32(zone + 0x14, holder);
        e.mem.set_f32(zone + 0x18, 3.5 + i as f32);

        e.mem.set_u32(holder + 0x10 + 0x0c, this);
        zones.push(zone);
        holders.push(holder);
    }
    let order = zones.clone();
    let mut next = 0usize;
    e.register_double(0x006b_7f20, move |e, a| {
        e.mem.set_u32(a[2], order[next]);
        next += 1;
        e.mem.set_u32(a[1], if next < 2 { 2 } else { 0 });
        Ret::default()
    });
    start_log(e);
    args![this, 0u8].to_vec()
}

fn prepare_remove_from_all_water_with_the_flag_detaches_the_cell_target(
    e: &mut Engine,
) -> Vec<u32> {
    engine3(e);
    let tes = e.mem.alloc(8);
    e.set_global(GLOBAL_TES, tes);
    e.set_global::<f32>(LOADED_DATA_DEFAULT_HEIGHT, 2.0);
    returns(e, GET_WATER_SYSTEM, 0);
    returns(e, EXTRA_GET_DATA, 0);
    returns(e, 0x0045_43c0, 0x4300);
    returns(e, 0x0059_bb30, 0x5900);
    returns(e, 0x0045_18e0, 1);
    returns_float(e, 0x004a_3e90, 0.5);
    let controller = e.mem.alloc(0x600);
    returns(e, 0x0093_06d0, controller);
    stub(e, &[0x0062_0130, 0x0063_1370, WATER_REMOVE_FROM_GROUP]);
    let this = refr(e, 0x30, &[(0x100, RETURNS_TRUE)]);
    e.mem.set_u32(this + 0x40, 0xce11);
    start_log(e);
    args![this, 1u8].to_vec()
}

fn prepare_pick_returns_null_for_missing_arguments(e: &mut Engine, stage: u32) -> Vec<u32> {
    pick_engine(e);
    let a = cell(e);
    cell_start_log(e);
    let (x, y, z) = [
        (0, 0x20, 0x30),
        (a.addr(), 0, 0x30),
        (a.addr(), 0x20, 0),
        (a.addr(), a.addr(), 0x30),
    ][0];
    if stage == 0 {
        return args![x, y, z].to_vec();
    }

    e.call(0x0054_afb0, &args![x, y, z]);

    let (x, y, z) = [
        (0, 0x20, 0x30),
        (a.addr(), 0, 0x30),
        (a.addr(), 0x20, 0),
        (a.addr(), a.addr(), 0x30),
    ][1];
    if stage == 1 {
        return args![x, y, z].to_vec();
    }

    e.call(0x0054_afb0, &args![x, y, z]);

    let (x, y, z) = [
        (0, 0x20, 0x30),
        (a.addr(), 0, 0x30),
        (a.addr(), 0x20, 0),
        (a.addr(), a.addr(), 0x30),
    ][2];
    if stage == 2 {
        return args![x, y, z].to_vec();
    }

    e.call(0x0054_afb0, &args![x, y, z]);

    let (x, y, z) = [
        (0, 0x20, 0x30),
        (a.addr(), 0, 0x30),
        (a.addr(), 0x20, 0),
        (a.addr(), a.addr(), 0x30),
    ][3];
    args![x, y, z].to_vec()
}

fn prepare_pick_chooses_among_the_qualifying_references_of_a_cell(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    pick_engine(e);
    let c = cell(e);
    e.mem.set_u32(c.addr() + 0x300, 1);
    let ok1 = candidate(e, 0x1c, 0, true, false);
    let wrong_type = candidate(e, 0x1d, 0, true, false);
    let flagged = candidate(e, 0x1c, 0x20, true, false);
    let refused = candidate(e, 0x1c, 0, false, false);
    let blocked = candidate(e, 0x1c, 0, true, true);
    let temporary = candidate(e, 0x1c, 0x800, true, false);
    let ok2 = candidate(e, 0x1c, 0, true, false);
    embedded_list(
        e,
        c.addr() + 0xac,
        &[ok1, wrong_type, flagged, refused, blocked, temporary, ok2],
    );
    let draws = Rc::new(RefCell::new(Vec::new()));
    let seen = draws.clone();
    e.register_double(RANDOM_BELOW, move |_, a| {
        seen.borrow_mut().push((a[0], a[1]));

        1u32.into_ret()
    });
    let b = cell_object(e);
    let anything = cell_object(e);
    if stage == 0 {
        return args![c, b, anything].to_vec();
    }

    let _ = e.call(0x0054_afb0, &args![c, b, anything]).u32();

    embedded_list(e, c.addr() + 0xac, &[wrong_type, ok2]);
    e.register_double(RANDOM_BELOW, |_, _| 0u32.into_ret());
    if stage == 1 {
        return args![c, b, anything].to_vec();
    }

    e.call(0x0054_afb0, &args![c, b, anything]);

    embedded_list(e, c.addr() + 0xac, &[wrong_type, flagged]);
    args![c, b, anything].to_vec()
}

fn prepare_pick_reads_the_persistent_cell_of_a_world_space(e: &mut Engine, stage: u32) -> Vec<u32> {
    pick_engine(e);
    let cell_world = cell_object(e);
    e.mem.set_u32(cell_world + 0x300, 2);
    let persistent = cell(e);
    e.mem.set_u32(cell_world + 0x34, persistent.addr());
    let ok = candidate(e, 0x1c, 0, true, false);
    embedded_list(e, persistent.addr() + 0xac, &[ok]);
    e.register_double(RANDOM_BELOW, |_, _| 0u32.into_ret());
    let _ = cell_record(e, CELL_LOCK_ENTER, 0);
    let b = cell_object(e);
    let anything = cell_object(e);
    if stage == 0 {
        return args![cell_world, b, anything].to_vec();
    }

    e.call(0x0054_afb0, &args![cell_world, b, anything]);

    let other = cell_object(e);
    args![other, b, anything].to_vec()
}

fn prepare_removal_takes_the_reference_out_and_lets_it_leave(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    removal_engine(e);
    let _ = cell_record(e, REFERENCE_SET_ENCOUNTER_ZONE, 0);
    let removed = Rc::new(RefCell::new(Vec::new()));
    let seen = removed.clone();
    e.register_double(LIST_REMOVE_ITEM, move |e, a| {
        seen.borrow_mut().push((a[0], e.mem.u32(a[1])));
        Ret::default()
    });
    let _ = cell_record(e, fake(0x228), 0);
    let loaded_slot = cell_record(e, fake(0xc8), 0);
    let c = cell(e);
    e.mem.set_i16(c.addr() + 0xa8, 5);
    let r = cell_object(e);
    e.mem.set_u32(r + 0x30, 1);
    cell_start_log(e);
    if stage == 0 {
        return args![c, r].to_vec();
    }

    e.call(0x0054_ca90, &args![c, r]);
    let log = cell_take_log(e);

    let order = sequence(&log);
    let _ = order.iter().position(|a| *a == CELL_LOCK_ENTER).unwrap();
    let _ = order.iter().position(|a| *a == CELL_LOCK_LEAVE).unwrap();

    loaded_slot.borrow_mut().clear();
    e.mem.set_u32(r + 0x40, 1);
    if stage == 1 {
        return args![c, r].to_vec();
    }

    e.call(0x0054_ca90, &args![c, r]);

    cell_start_log(e);
    args![c, 0u32].to_vec()
}

fn prepare_removal_undoes_the_loaded_data_bookkeeping(e: &mut Engine, stage: u32) -> Vec<u32> {
    removal_engine(e);
    let _ = cell_record(e, REFERENCE_SET_ENCOUNTER_ZONE, 0);
    cell_quiet(e, &[LIST_REMOVE_ITEM]);
    let state_6 = cell_record(e, STATE_6_REMOVE_REFERENCE, 0);
    let scripted = cell_record(e, CELL_REMOVE_SCRIPTED_REF, 0);
    let activating = cell_record(e, CELL_REMOVE_ACTIVATING_REF, 0);
    let emittance = cell_record(e, CELL_REMOVE_EMITTANCE_REF, 0);
    let multi_bound = cell_record(e, CELL_REMOVE_MULTI_BOUND_REF, 0);
    e.set_global(STATE_6_OBJECT_POINTER, 0x7600u32);
    let c = cell(e);
    e.mem.set_u32(c.addr() + 0x30, 0x2222);
    e.mem.set_u8(c.addr() + 0x26, 6);
    e.mem.set_u32(c.addr() + 0xc4, 0x1234);
    let r = cell_object(e);
    e.mem.set_u32(r + 0x38, 1);
    e.mem.set_u32(r + 0x3c, 1);
    if stage == 0 {
        return args![c, r].to_vec();
    }

    e.call(0x0054_ca90, &args![c, r]);

    for _calls in [&scripted, &activating, &emittance, &multi_bound] {}

    scripted.borrow_mut().clear();
    activating.borrow_mut().clear();
    state_6.borrow_mut().clear();
    e.mem.set_u8(c.addr() + 0x26, 5);
    let plain = cell_object(e);
    args![c, plain].to_vec()
}

fn prepare_removal_from_a_persistent_cell_clears_the_persistent_cell(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    removal_engine(e);
    cell_quiet(e, &[LIST_REMOVE_ITEM]);
    let _ = cell_record(e, EXTRA_LIST_SET_PERSISTENT_CELL, 0);
    let world_data = cell_record(e, WORLD_SPACE_REMOVE_FROM_PERSISTENT_REF_DATA, 0);
    let _ = cell_record(e, fake(0x228), 0);
    let c = cell(e);
    e.mem.set_u32(c.addr() + 8, 0x400);
    let cell_world = cell_object(e);
    e.mem.set_u32(c.addr() + 0xc0, cell_world);
    let r = cell_object(e);
    if stage == 0 {
        return args![c, r].to_vec();
    }

    e.call(0x0054_ca90, &args![c, r]);

    world_data.borrow_mut().clear();
    e.mem.set_u8(c.addr() + 0x24, 1);
    args![c, r].to_vec()
}

fn prepare_removal_clears_the_links_of_occlusion_planes(e: &mut Engine) -> Vec<u32> {
    removal_engine(e);
    cell_quiet(e, &[LIST_REMOVE_ITEM]);
    let marker = cell_form(e, 5, 0, 1);
    e.set_global(OCCLUSION_MARKER_FORM_234, marker);

    e.register_double(EXTRA_LIST_GET_OCCLUSION_LINKED_REFS, |e, a| {
        e.mem.u32(a[0]).into_ret()
    });
    let r = with_base(e, marker);
    let other = cell_object(e);
    let neighbour = cell_object(e);
    let own_links = e.mem.alloc(16);
    let neighbour_links = e.mem.alloc(16);
    e.mem.set_u32(r + 0x44, own_links);
    e.mem.set_u32(neighbour + 0x44, neighbour_links);

    e.mem.set_u32(own_links + 4, neighbour);
    for (slot, value) in [(0, r), (1, 0), (2, other), (3, r)] {
        e.mem.set_u32(neighbour_links + 4 * slot, value);
    }
    let c = cell(e);
    args![c, r].to_vec()
}

fn prepare_plane_set_radii_builds_both_geometries_and_the_bound(e: &mut Engine) -> Vec<u32> {
    n037_engine(e);
    let this = e.mem.alloc(0x34);
    let first = geometry(e, 8);
    let second = geometry(e, 16);
    let target = e.mem.alloc(0x20);
    e.mem.set_u32(first + 0xb8, target);
    let node = object(e, 8);
    e.mem.set_u32(this + 0x24, first);
    e.mem.set_u32(this + 0x28, second);
    e.mem.set_u32(this + 0x2c, node);
    let size = e.mem.alloc(0xc);
    e.mem.set_u32(size, f(-2.0));
    e.mem.set_u32(size + 4, f(9.0));
    e.mem.set_u32(size + 8, f(3.0));
    ([this, size]).to_vec()
}

fn prepare_plane_set_radii_without_geometry_or_node(e: &mut Engine) -> Vec<u32> {
    n037_engine(e);
    let this = e.mem.alloc(0x34);
    let size = e.mem.alloc(0xc);
    e.mem.set_u32(size, f(1.0));
    ([this, size]).to_vec()
}

fn prepare_build_box_geometry_builds_the_box(e: &mut Engine) -> Vec<u32> {
    let b = b008_box_engine(e, true);
    let size = e.mem.alloc(12);
    e.mem.set_f32(size, -2.0);
    e.mem.set_f32(size + 4, 4.0);
    e.mem.set_f32(size + 8, 0.005);
    args![b.this, size].to_vec()
}

fn prepare_build_box_geometry_without_a_node(e: &mut Engine) -> Vec<u32> {
    let b = b008_box_engine(e, false);
    let size = e.mem.alloc(12);
    e.mem.set_f32(size + 8, 1.0);
    args![b.this, size].to_vec()
}

fn prepare_sphere_build_makes_the_geometry_once(e: &mut Engine, stage: u32) -> Vec<u32> {
    n037_engine(e);
    map_sphere_points(e);
    for addr in [
        PROPERTY_SET_5A8060,
        ATTACH_PROPERTY,
        PREPARE_OBJECT,
        ALPHA_PROPERTY_SET_49ED90,
        SHADER_PROPERTY_SET_FLAG,
        CELL_FIXED_STRING_DESTRUCT,
        NODE_SET_NAME,
    ] {
        e.register_double(addr, |_, _| Ret::default());
    }
    e.register_double(TRI_STRIPS_CONSTRUCT, |e, a| {
        let target = e.mem.alloc(0x20);
        e.mem.set_u32(a[0] + 0xb8, target);
        e.mem.set_u32(a[0], a[2]);
        e.mem.set_u32(a[0] + 4, a[4]);
        ret(a[0])
    });
    e.register_double(NO_LIGHTING_PROPERTY_CONSTRUCT, |_, a| ret(a[0]));
    e.register_double(ALPHA_PROPERTY_CONSTRUCT, |_, a| ret(a[0]));
    e.register_double(FADE_NODE_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], VTABLE);
        ret(a[0])
    });
    e.register_double(CELL_FIXED_STRING_CONSTRUCT, |_, a| ret(a[1]));
    e.register_double(GET_PROPERTY, |_, a| ret(a[0] + 3));
    let this = object(e, 0x34);
    e.mem.set_u32(this + 0x18, f(2.0));
    e.mem.set_u32(this + 8, f(0.25));
    if stage == 0 {
        return ([this]).to_vec();
    }

    start_log(e);
    e.call(0x004a_72d0, &[this]);
    let strips = n037_calls_to(e, TRI_STRIPS_CONSTRUCT);

    let s = &strips[0];

    let _ = s[2];
    let _ = s[4];

    let _ = s[0];

    let _ = e.mem.u32(this + 0x2c);

    ([this]).to_vec()
}

fn prepare_add_reference_ignores_null_and_formless_references(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let w = cell_world(e);
    cell_start_log(e);
    if stage == 0 {
        return args![w.cell, 0u32, 0u32].to_vec();
    }

    e.call(0x0054_8230, &args![w.cell, 0u32, 0u32]);
    let r = reference(e, 0, 0, false);
    args![w.cell, r, 0u32].to_vec()
}

fn prepare_add_reference_to_a_persistent_cell_only_records_it(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let w = cell_world(e);
    let world_space = cell_object(e);
    e.mem.set_u32(w.cell.addr() + 0xc0, world_space);
    e.mem.set_u32(w.cell.addr() + 8, 0x400);
    let (r, _, _) = placed_reference(e, &w, 0x15, false, true);
    let _ = cell_record(e, fake(0xc8), 0);
    cell_start_log(e);
    if stage == 0 {
        return args![w.cell, r, 0u32].to_vec();
    }

    e.call(0x0054_8230, &args![w.cell, r, 0u32]);
    let _ = cell_take_log(e);

    e.mem.set_u8(w.handler + 0x61a, 1);
    args![w.cell, r, 0u32].to_vec()
}

fn prepare_add_reference_counts_visible_distant_references(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = cell_world(e);
    let (r, _, _) = placed_reference(e, &w, 0x15, false, true);
    e.mem.set_u32(r + 0x180, 1);
    if stage == 0 {
        return args![w.cell, r, 0u32].to_vec();
    }

    e.call(0x0054_8230, &args![w.cell, r, 0u32]);

    let (r, base, _) = placed_reference(e, &w, 0x15, false, true);
    e.mem.set_u32(r + 0x180, 1);
    e.mem.set_u32(r + 8, 0x800);
    let _ = base;
    args![w.cell, r, 0u32].to_vec()
}

fn prepare_add_reference_moves_the_reference_and_registers_it(e: &mut Engine) -> Vec<u32> {
    let w = cell_world(e);
    let previous = cell(e);
    let (r, _, _) = placed_reference(e, &w, 0x15, true, true);
    e.mem.set_u32(r + 0x40, previous.addr());
    e.mem.set_u32(r + 0x184, 1);
    e.mem.set_u32(r + 0x188, 1);
    e.set(w.cell, TESObjectCELL::pLoadedData, Ptr::new(0x3000));
    e.mem.set_u8(w.cell.addr() + 0x26, 6);
    let object_6 = cell_object(e);
    e.set_global(STATE_6_OBJECT_POINTER, object_6);

    let _ = cell_record(e, fake(0x228), 0);
    cell_start_log(e);
    args![w.cell, r, 0u32].to_vec()
}

fn prepare_add_reference_adds_scripted_non_actors_and_unloads_foreign_3d(
    e: &mut Engine,
) -> Vec<u32> {
    let w = cell_world(e);
    let (r, _, _) = placed_reference(e, &w, 0x15, false, true);
    e.mem.set_u32(r + 0x184, 1);
    e.set(w.cell, TESObjectCELL::pLoadedData, Ptr::new(0x3000));

    e.register_double(EXTRA_DYNAMIC_CAST, |_, _| Ret::default());
    let _ = cell_record(e, fake(0x1c4), 0);
    cell_start_log(e);
    args![w.cell, r, 0u32].to_vec()
}

fn prepare_add_reference_attaches_a_loaded_3d_in_a_loaded_cell(e: &mut Engine) -> Vec<u32> {
    let w = cell_world(e);
    let (r, _, node_3d) = placed_reference(e, &w, 0x15, true, false);

    answer(e, r, 0x1d0, node_3d);
    e.mem.set_u32(w.tes + 0x180, 1);
    cell_start_log(e);
    args![w.cell, r, 7u32].to_vec()
}

fn prepare_add_reference_queues_a_reference_without_3d_for_the_model_loader(
    e: &mut Engine,
) -> Vec<u32> {
    let w = cell_world(e);
    let loader = cell_object(e);
    e.set_global(MODEL_LOADER_POINTER, loader);
    let (r, _, _) = placed_reference(e, &w, 0x15, false, false);
    e.mem.set_u32(w.tes + 0x180, 1);
    cell_start_log(e);
    args![w.cell, r, 0u32].to_vec()
}

fn prepare_add_reference_wakes_actors_by_cell_state_before_queueing(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let w = cell_world(e);
    let (r, _, _) = placed_reference(e, &w, 0x15, true, false);
    e.mem.set_u32(w.tes + 0x180, 1);
    let _ = cell_record(e, fake(0x240), 0);
    let _ = cell_record(e, fake(0x24c), 0);
    if stage == 0 {
        return args![w.cell, r, 0u32].to_vec();
    }

    e.call(0x0054_8230, &args![w.cell, r, 0u32]);

    e.mem.set_u8(w.cell.addr() + 0x26, 5);
    if stage == 1 {
        return args![w.cell, r, 0u32].to_vec();
    }

    e.call(0x0054_8230, &args![w.cell, r, 0u32]);

    e.mem.set_u32(w.save + 0x180, 1);
    e.register_double(SAVE_GAME_FLAG, {
        let mut answers = vec![1u32, 0].into_iter();
        move |_, _| answers.next().unwrap_or(0).into_ret()
    });
    args![w.cell, r, 0u32].to_vec()
}

fn prepare_add_reference_to_an_unloaded_cell_drops_the_queue_entry_and_the_3d(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let w = cell_world(e);
    let (r, _, node_3d) = placed_reference(e, &w, 0x15, true, true);
    answer(e, r, 0x1d0, node_3d);
    let _ = cell_record(e, fake(0x1cc), 0);
    cell_start_log(e);
    if stage == 0 {
        return args![w.cell, r, 0u32].to_vec();
    }

    e.call(0x0054_8230, &args![w.cell, r, 0u32]);
    let _log = cell_take_log(e);

    cell_returns(e, ATTACHES_ARE_QUEUED, 1);
    cell_start_log(e);
    if stage == 1 {
        return args![w.cell, r, 0u32].to_vec();
    }

    e.call(0x0054_8230, &args![w.cell, r, 0u32]);
    let _ = cell_take_log(e);

    cell_returns(e, ATTACHES_ARE_QUEUED, 0);
    e.mem.set_u32(w.player + 0x180, 1);
    args![w.cell, r, 0u32].to_vec()
}

fn prepare_add_reference_keeps_the_kind_lists(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = cell_world(e);
    let (r, _, _) = placed_reference(e, &w, 0x15, false, false);

    e.mem.set_u32(r + 8, 0x3000_0000);

    e.register_double(fake(0x228), {
        let new_cell = w.cell.addr();
        move |e, a| {
            e.mem.set_u32(a[0] + 0x40, new_cell);
            Ret::default()
        }
    });
    if stage == 0 {
        return args![w.cell, r, 0u32].to_vec();
    }

    e.call(0x0054_8230, &args![w.cell, r, 0u32]);
    if stage == 1 {
        return args![w.cell, r, 0u32].to_vec();
    }

    e.call(0x0054_8230, &args![w.cell, r, 0u32]);

    let (r2, _, _) = placed_reference(e, &w, 0x15, false, false);
    e.mem.set_u32(r2 + 8, 0x3000_0000);
    e.mem.set_u8(w.cell.addr() + 0x24, 1);
    args![w.cell, r2, 0u32].to_vec()
}

fn prepare_attach_3d_does_nothing_without_a_3d(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (w, _attaches) = attach_world(e);
    let (r, _, _) = placed_reference(e, &w, 0x15, false, false);
    cell_start_log(e);
    if stage == 0 {
        return args![w.cell, r, 0u32].to_vec();
    }

    e.call(0x0054_8880, &args![w.cell, r, 0u32]);
    let _ = cell_take_log(e);

    args![w.cell, 0u32, 0u32].to_vec()
}

fn prepare_attach_3d_attaches_both_roots_of_the_player(e: &mut Engine) -> Vec<u32> {
    let (w, _attaches) = attach_world(e);
    let first = cell_object(e);
    let third = cell_object(e);
    e.register_double(PLAYER_GET_CURRENT_3D, move |_, a| {
        (if a[1] == 0 { first } else { third }).into_ret()
    });
    let _ = cell_record(e, NODE_UPDATE_PROPERTIES, 0);
    let _ = cell_record(e, FADE_NODE_PREPARE, 0);
    let base = cell_form(e, 0x2a, 0, 0);
    let player_3d = cell_object(e);
    e.mem.set_u32(w.player + 0x20, base);
    e.mem.set_u32(w.player + 0x64, player_3d);
    answer(e, w.player, 0x100, 1);

    let fade = cell_object(e);
    answer(e, first, 0x10, fade);
    args![w.cell, w.player, 0u32].to_vec()
}

#[test]
fn scene_equal_float_lanes() {
    Diff::new(entry!(0x004a_4cc0, scene_effects::equal_float_lanes(Ptr, Ptr) -> bool))
        .goes_by_address(SCENE_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_equal_float_lanes_compares_four_floats(e, 0),
            1 => prepare_equal_float_lanes_compares_four_floats(e, 1),
            2 => prepare_equal_float_lanes_compares_four_floats(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn scene_accepts_sound_reference() {
    Diff::new(entry!(0x0057_a2f0, scene_effects::accepts_sound_reference(Ptr) -> bool))
        .goes_by_address(SCENE_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_accepts_sound_reference_accepts_the_sound_carrying_types(e))
        .run()
        .assert_same();
}

#[test]
fn scene_bgs_primitive_plane_make_occlusion_plane() {
    Diff::new(
        entry!(0x004a_5f50, scene_effects::bgs_primitive_plane_make_occlusion_plane(Ptr) -> u32),
    )
    .goes_by_address(SCENE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_occlusion_plane_and_portal_from_the_plane(e, 0),
        1 => prepare_occlusion_plane_and_portal_from_the_plane(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn scene_bgs_primitive_plane_make_portal() {
    Diff::new(entry!(0x004a_6150, scene_effects::bgs_primitive_plane_make_portal(Ptr) -> u32))
        .goes_by_address(SCENE_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_occlusion_plane_and_portal_from_the_plane(e, 1),
            1 => prepare_occlusion_plane_and_portal_from_the_plane(e, 3),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn scene_extra_combat_style_compare() {
    Diff::new(entry!(
        0x0043_7300,
        scene_effects::extra_combat_style_compare(Ptr<ExtraCombatStyle>, Ptr) -> bool
    ))
    .goes_by_address(SCENE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_combat_style_compare_asks_the_base_then_the_style(e, 0),
        1 => prepare_combat_style_compare_asks_the_base_then_the_style(e, 1),
        2 => prepare_combat_style_compare_asks_the_base_then_the_style(e, 2),
        3 => prepare_combat_style_compare_asks_the_base_then_the_style(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn scene_temp_ctor() {
    Diff::new(entry!(
        0x0052_a8b0,
        scene_effects::temp_ctor(Ptr<Temp>, f32, f32, Ptr, f32) -> Ptr<Temp>
    ))
    .goes_by_address(SCENE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_temp_constructor_stores_the_duration(e))
    .run()
    .assert_same();
}

#[test]
fn scene_bgs_primitive_sphere_is_inside() {
    Diff::new(entry!(0x004a_7240, scene_effects::bgs_primitive_sphere_is_inside(Ptr, Ptr) -> bool))
        .goes_by_address(SCENE_CALLS)
        .translation_calls_plainly(&[0x004a_7290])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_sphere_is_inside_and_colour(e, 0),
            1 => prepare_sphere_is_inside_and_colour(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn scene_update_faction_rank() {
    Diff::new(entry!(
        0x0043_6f20,
        scene_effects::update_faction_rank(Ptr<ExtraFactionChanges>, Ptr, u8)
    ))
    .goes_by_address(SCENE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_faction_set_rank_changes_only_existing_entries(e, 0),
        1 => prepare_faction_set_rank_changes_only_existing_entries(e, 1),
        2 => prepare_faction_set_rank_changes_only_existing_entries(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn scene_form_trigger() {
    Diff::new(entry!(0x0052_99a0, scene_effects::form_trigger(Ptr, f32, Ptr) -> Ptr))
        .goes_by_address(SCENE_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_form_trigger_starts_an_instance_lists_it_and_plays_the_sound(e),
            1 => prepare_form_trigger_without_a_form_or_a_sound(e, 0),
            2 => prepare_form_trigger_without_a_form_or_a_sound(e, 1),
            3 => prepare_form_trigger_with_a_failed_allocation_lists_a_null_pointer(e),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x00ad_8830])
        .run()
        .assert_same();
}

#[test]
fn scene_extra_radio_data_compare() {
    Diff::new(entry!(
        0x0043_7290,
        scene_effects::extra_radio_data_compare(Ptr<ExtraRadioData>, Ptr) -> bool
    ))
    .goes_by_address(SCENE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_radio_data_compare_compares_the_sixteen_bytes(e, 0),
        1 => prepare_radio_data_compare_compares_the_sixteen_bytes(e, 1),
        2 => prepare_radio_data_compare_compares_the_sixteen_bytes(e, 2),
        3 => prepare_radio_data_compare_compares_the_sixteen_bytes(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn scene_construct_faction_changes() {
    Diff::new(entry!(
        0x0043_6cb0,
        scene_effects::construct_faction_changes(
            Ptr<ExtraFactionChanges>,
        ) -> Ptr<ExtraFactionChanges>
    ))
    .goes_by_address(SCENE_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_faction_changes_constructor_makes_an_empty_list(e))
    .run()
    .assert_same();
}

#[test]
fn scene_extra_ammo_compare() {
    Diff::new(entry!(
        0x0043_73c0,
        scene_effects::extra_ammo_compare(Ptr<ExtraAmmo>, Ptr) -> bool
    ))
    .goes_by_address(SCENE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_ammo_compare_checks_the_count_and_the_ammo(e, 0),
        1 => prepare_ammo_compare_checks_the_count_and_the_ammo(e, 1),
        2 => prepare_ammo_compare_checks_the_count_and_the_ammo(e, 2),
        3 => prepare_ammo_compare_checks_the_count_and_the_ammo(e, 3),
        4 => prepare_ammo_compare_checks_the_count_and_the_ammo(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn scene_color_box_vertices() {
    Diff::new(entry!(
        0x004a_64e0,
        scene_effects::color_box_vertices(Ptr, Ptr)
    ))
    .goes_by_address(SCENE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_color_box_vertices_paints_every_vertex_of_both_geometries(e))
    .run()
    .assert_same();
}

#[test]
fn scene_construct_daily_topic() {
    Diff::new(entry!(
        0x0043_7440,
        scene_effects::construct_daily_topic(
            Ptr<ExtraSayTopicInfoOnceADay>,
        ) -> Ptr<ExtraSayTopicInfoOnceADay>
    ))
    .goes_by_address(SCENE_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_say_topic_info_once_a_day_constructor_builds_a_list(e))
    .run()
    .assert_same();
}

#[test]
fn scene_construct_modifier_base() {
    Diff::new(entry!(
        0x0052_9540,
        scene_effects::construct_modifier_base(Ptr<Base>, f32, f32, Ptr) -> Ptr<Base>
    ))
    .goes_by_address(SCENE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_base_constructor_stores_the_arguments_and_quiets_nans(e))
    .goes_by_address(&[0x00a5_d3a0])
    .run()
    .assert_same();
}

#[test]
fn scene_dof_print_info() {
    Diff::new(entry!(
        0x0052_a240,
        scene_effects::dof_print_info(Ptr<Dof>, Ptr)
    ))
    .goes_by_address(SCENE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_dof_print_info_writes_distance_range_and_strength(e))
    .run()
    .assert_same();
}

#[test]
fn scene_set_or_add_faction_rank() {
    Diff::new(entry!(
        0x0043_6f80,
        scene_effects::set_or_add_faction_rank(Ptr<ExtraFactionChanges>, Ptr, u8)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(SCENE_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_faction_set_or_add_rank_adds_a_missing_entry(e, 0),
        1 => prepare_faction_set_or_add_rank_adds_a_missing_entry(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn scene_construct_depth_of_field() {
    Diff::new(entry!(
        0x0052_9fb0,
        scene_effects::construct_depth_of_field(
            Ptr<Dof>,
            f32,
            f32,
            u32,
            f32,
            f32,
            f32,
            Ptr,
            f32,
        ) -> Ptr<Dof>
    ))
    .goes_by_address(SCENE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_dof_constructor_stores_the_depth_of_field_settings(e))
    .run()
    .assert_same();
}

#[test]
fn scene_image_space_modifier_instance_stop() {
    Diff::new(entry!(
        0x0052_93f0,
        scene_effects::image_space_modifier_instance_stop(Ptr<Base>)
    ))
    .goes_by_address(SCENE_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_stop_removes_every_entry_of_the_instance(e),
        1 => prepare_stop_without_a_match_leaves_the_list(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn scene_delete_loaded_data() {
    Diff::new(entry!(0x0057_c300, scene_effects::delete_loaded_data(Ptr)))
        .goes_by_address(SCENE_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_delete_loaded_data_deletes_the_loaded_data(e, 0),
            1 => prepare_delete_loaded_data_deletes_the_loaded_data(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn scene_next_matching_word() {
    Diff::new(entry!(0x0057_c6a0, scene_effects::next_matching_word(Ptr, u32, u32) -> u32))
        .goes_by_address(SCENE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_next_matching_word_scans_from_the_cursor_until_the_predicate_holds(e, 0),
            1 => prepare_next_matching_word_scans_from_the_cursor_until_the_predicate_holds(e, 1),
            2 => prepare_next_matching_word_scans_from_the_cursor_until_the_predicate_holds(e, 2),
            3 => prepare_next_matching_word_scans_from_the_cursor_until_the_predicate_holds(e, 3),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn scene_tes_object_refr_has_addon_nodes() {
    Diff::new(entry!(0x0057_8400, scene_effects::tes_object_refr_has_addon_nodes(u32) -> bool))
        .goes_by_address(SCENE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_has_addon_nodes_searches_the_tree(e, 0),
            1 => prepare_has_addon_nodes_searches_the_tree(e, 1),
            2 => prepare_has_addon_nodes_searches_the_tree(e, 2),
            3 => prepare_has_addon_nodes_searches_the_tree(e, 3),
            4 => prepare_has_addon_nodes_searches_the_tree(e, 4),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn scene_extra_friend_hits_remove_old_hits() {
    Diff::new(entry!(
        0x0043_5e40,
        scene_effects::extra_friend_hits_remove_old_hits(Ptr<ExtraFriendHits>)
    ))
    .goes_by_address(SCENE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_friend_hits_remove_old_hits_removes_only_the_older_than_the_setting(e, 0),
        1 => prepare_friend_hits_remove_old_hits_removes_only_the_older_than_the_setting(e, 1),
        2 => prepare_friend_hits_remove_old_hits_keeps_everything_when_unordered(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn scene_construct_default_modifier() {
    Diff::new(entry!(
        0x0052_9490,
        scene_effects::construct_default_modifier(Ptr<Form>) -> Ptr<Form>
    ))
    .goes_by_address(SCENE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_default_form_constructor_clears_the_instance(e))
    .run()
    .assert_same();
}

#[test]
fn scene_form_ctor() {
    Diff::new(entry!(
        0x0052_9700,
        scene_effects::form_ctor(Ptr<Form>, Ptr, f32, f32, Ptr) -> Ptr<Form>
    ))
    .goes_by_address(SCENE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_form_constructor_stores_the_form_and_clears_the_blend(e))
    .run()
    .assert_same();
}

#[test]
fn scene_rb_print_info() {
    Diff::new(entry!(
        0x0052_a530,
        scene_effects::rb_print_info(Ptr<RadialBlur>, Ptr)
    ))
    .goes_by_address(SCENE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_rb_print_info_writes_the_ramps_and_the_strength(e))
    .run()
    .assert_same();
}

#[test]
fn scene_bgs_primitive_sphere_make_multi_bound_shape() {
    Diff::new(entry!(0x004a_7aa0, scene_effects::bgs_primitive_sphere_make_multi_bound_shape(Ptr, u32) -> u32))
       .goes_by_address(SCENE_CALLS)
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0])])
       .max_calls(4096)
       .setup(|e,_| prepare_primitive_factories(e))
       .run().assert_same();
}

#[test]
fn scene_visit_valid_nodes() {
    Diff::new(entry!(0x0057_8250, scene_effects::visit_valid_nodes(u32) -> bool))
        .goes_by_address(SCENE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_visit_valid_nodes_visits_the_nodes_it_accepts(e, 0),
            1 => prepare_visit_valid_nodes_visits_the_nodes_it_accepts(e, 1),
            2 => prepare_visit_valid_nodes_visits_the_nodes_it_accepts(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn scene_transformed_node_position() {
    Diff::new(entry!(0x0057_bd80, scene_effects::transformed_node_position(Ptr, u32) -> bool))
       .goes_by_address(SCENE_CALLS)

       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2,3,4,5,6,7])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_transformed_node_position_an_unrotated_node_uses_the_zero_extent(e),
1=>prepare_transformed_node_position_a_quarter_turn_swaps_the_first_two_extent_components(e),
2=>prepare_transformed_node_position_a_negative_angle_is_wrapped_before_the_tests(e),
3=>prepare_transformed_node_position_any_other_rotation_makes_a_new_bound(e),
4=>prepare_transformed_node_position_a_single_child_gives_the_centre_and_trees_stop_at_the_first_hit(e, 0),
5=>prepare_transformed_node_position_a_single_child_gives_the_centre_and_trees_stop_at_the_first_hit(e, 1),
6=>prepare_transformed_node_position_a_single_child_gives_the_centre_and_trees_stop_at_the_first_hit(e, 2),
7=>prepare_transformed_node_position_a_single_child_gives_the_centre_and_trees_stop_at_the_first_hit(e, 3),
_=>unreachable!(),
})
       .goes_by_address(&[0x00a5_8550]).run().assert_same();
}

#[test]
fn scene_actor_process_check() {
    Diff::new(entry!(
        0x0057_b7c0,
        scene_effects::actor_process_check(Ptr, u32, u8, u32)
    ))
    .goes_by_address(SCENE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_actor_process_check_an_actor_without_a_process_only_brackets_the_call(e),
        1 => prepare_actor_process_check_an_actor_runs_the_topic_and_shows_the_subtitle(e, 0),
        2 => prepare_actor_process_check_an_actor_runs_the_topic_and_shows_the_subtitle(e, 1),
        3 => prepare_actor_process_check_other_references_start_the_line_through_virtual_13c(e),
        4 => prepare_actor_process_check_a_reference_without_a_model_asks_its_owner(e, 0),
        5 => prepare_actor_process_check_a_reference_without_a_model_asks_its_owner(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00ad_8e60])
    .goes_by_address(&[0x0055_d520])
    .run()
    .assert_same();
}

#[test]
fn scene_expel_from_faction() {
    Diff::new(entry!(
        0x0043_6e10,
        scene_effects::expel_from_faction(Ptr<ExtraFactionChanges>, Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(SCENE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_faction_expel_marks_an_existing_entry(e),
        1 => prepare_faction_expel_adds_a_missing_entry(e),
        2 => prepare_faction_expel_creates_the_list_when_there_is_none(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn scene_tes_object_refr_remove_master_particle_addon_nodes() {
    Diff::new(entry!(0x0057_8170, scene_effects::tes_object_refr_remove_master_particle_addon_nodes(u32) -> bool))
       .goes_by_address(SCENE_CALLS)


       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_master_particle_addon_nodes_are_switched_on_and_off(e, 3),
1=>prepare_master_particle_addon_nodes_are_switched_on_and_off(e, 4),
2=>prepare_master_particle_addon_nodes_are_switched_on_and_off(e, 5),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn scene_bgs_primitive_sphere_set_color() {
    Diff::new(entry!(
        0x004a_7830,
        scene_effects::bgs_primitive_sphere_set_color(Ptr, Ptr)
    ))
    .goes_by_address(SCENE_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_sphere_is_inside_and_colour(e, 2),
        1 => prepare_sphere_is_inside_and_colour(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn scene_construct_radial_blur() {
    Diff::new(entry!(
        0x0052_a290,
        scene_effects::construct_radial_blur(
            Ptr<RadialBlur>,
            f32,
            f32,
            Ptr,
            f32,
            f32,
            f32,
            f32,
            f32,
            Ptr,
        ) -> Ptr<RadialBlur>
    ))
    .goes_by_address(SCENE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_rb_constructor_copies_the_center_words(e))
    .run()
    .assert_same();
}

#[test]
fn scene_destroy_daily_topic() {
    Diff::new(entry!(
        0x0043_75c0,
        scene_effects::destroy_daily_topic(Ptr<ExtraSayTopicInfoOnceADay>)
    ))
    .goes_by_address(SCENE_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_say_topic_info_once_a_day_destructor_frees_every_item(e, 0),
        1 => prepare_say_topic_info_once_a_day_destructor_frees_every_item(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn scene_form_trigger_if_not_active() {
    Diff::new(entry!(0x0052_9ae0, scene_effects::form_trigger_if_not_active(Ptr, f32, Ptr) -> Ptr))
        .goes_by_address(SCENE_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_trigger_if_not_active_does_nothing_when_the_form_is_running(e),
            1 => prepare_trigger_if_not_active_starts_the_form_otherwise(e, 0),
            2 => prepare_trigger_if_not_active_starts_the_form_otherwise(e, 1),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x00ad_8830])
        .run()
        .assert_same();
}

#[test]
fn scene_play_reference_sound() {
    Diff::new(entry!(
        0x0057_a410,
        scene_effects::play_reference_sound(Ptr, u32, u8)
    ))
    .goes_by_address(&[0x004e_75d0])
    .goes_by_address(SCENE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_play_reference_sound_makes_and_plays_the_sound_of_an_addon_node(e, 0),
        1 => prepare_play_reference_sound_makes_and_plays_the_sound_of_an_addon_node(e, 1),
        2 => prepare_play_reference_sound_stops_an_existing_handle_when_asked_to(e, 0),
        3 => prepare_play_reference_sound_stops_an_existing_handle_when_asked_to(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00a5_bca0, 0x00a5_be90])
    .goes_by_address(&[0x00ad_8f20, 0x00ad_8830, 0x00ad_88f0, 0x00ad_8d10])
    .run()
    .assert_same();
}

#[test]
fn scene_destroy_swim_breadcrumbs() {
    Diff::new(entry!(
        0x0043_7d10,
        scene_effects::destroy_swim_breadcrumbs(Ptr<ExtraFollowerSwimBreadcrumbs>)
    ))
    .goes_by_address(SCENE_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_follower_swim_breadcrumbs_destructor_destroys_every_crumb(e))
    .run()
    .assert_same();
}

#[test]
fn scene_visit_parent_cells() {
    Diff::new(entry!(
        0x0057_68b0,
        scene_effects::visit_parent_cells(Ptr<TESObjectREFR>)
    ))
    .goes_by_address(SCENE_CALLS)
    .translation_calls_plainly(&[0x0057_6d30])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_visit_parent_cells_stops_for_a_cell_the_two_tests_reject(e, 0),
        1 => prepare_visit_parent_cells_stops_for_a_cell_the_two_tests_reject(e, 1),
        2 => prepare_visit_parent_cells_without_a_model_only_finishes(e),
        3 => {
            prepare_visit_parent_cells_initializes_placeable_water_and_hands_the_model_to_the_world(
                e, 0,
            )
        }
        4 => {
            prepare_visit_parent_cells_initializes_placeable_water_and_hands_the_model_to_the_world(
                e, 1,
            )
        }
        5 => prepare_visit_parent_cells_picks_the_initializer_by_the_base_form(e, 0),
        6 => prepare_visit_parent_cells_picks_the_initializer_by_the_base_form(e, 1),
        7 => prepare_visit_parent_cells_picks_the_initializer_by_the_base_form(e, 2),
        8 => prepare_visit_parent_cells_picks_the_initializer_by_the_base_form(e, 3),
        9 => prepare_visit_parent_cells_sets_the_motion_of_special_bases(e, 0),
        10 => prepare_visit_parent_cells_sets_the_motion_of_special_bases(e, 1),
        11 => prepare_visit_parent_cells_sets_the_motion_of_special_bases(e, 2),
        12 => prepare_visit_parent_cells_sets_the_motion_of_special_bases(e, 3),
        13 => prepare_visit_parent_cells_offers_a_model_without_target_to_the_world(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x004b_5260, 0x00c8_12d0, 0x00c6_a350])
    .goes_by_address(&[0x0056_d7e0])
    .run()
    .assert_same();
}

#[test]
fn scene_tes_object_refr_remove_addon_nodes() {
    Diff::new(entry!(0x0057_8300, scene_effects::tes_object_refr_remove_addon_nodes(u32) -> bool))
        .goes_by_address(&[0x00c6_9ee0])
        .goes_by_address(SCENE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_remove_addon_nodes_tells_the_record_and_recurses(e, 0),
            1 => prepare_remove_addon_nodes_tells_the_record_and_recurses(e, 1),
            2 => prepare_remove_addon_nodes_tells_the_record_and_recurses(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn scene_reference_location_name() {
    Diff::new(entry!(
        0x0057_8870,
        scene_effects::reference_location_name(Ptr, Ptr)
    ))
    .goes_by_address(&[0x0057_5d70])
    .goes_by_address(SCENE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_reference_location_name_names_the_location(e, 0),
        1 => prepare_reference_location_name_names_the_location(e, 1),
        2 => prepare_reference_location_name_names_the_location(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn scene_find_or_create_sound_record() {
    Diff::new(entry!(0x0057_a770, scene_effects::find_or_create_sound_record(Ptr) -> u32))
        .goes_by_address(SCENE_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_find_or_create_sound_record_makes_the_record_when_missing(e, 0),
            1 => prepare_find_or_create_sound_record_makes_the_record_when_missing(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn scene_tes_object_refr_trans_change_callback() {
    Diff::new(entry!(
        0x0057_7450,
        scene_effects::tes_object_refr_trans_change_callback(Ptr, u32)
    ))
    .goes_by_address(SCENE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
    ])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_trans_change_callback_ignores_a_node_without_reference(e),
        1 => prepare_trans_change_callback_with_no_flags_only_refreshes_the_lighting(e),
        2 => prepare_trans_change_callback_writes_the_position_back_around_a_flag_swap(e),
        3 => prepare_trans_change_callback_disables_the_collision_of_a_slow_fallen_node(e),
        4 => prepare_trans_change_callback_limits_a_fast_fallen_body(e),
        5 => prepare_trans_change_callback_replaces_a_reference_below_the_land(e, 0),
        6 => prepare_trans_change_callback_replaces_a_reference_below_the_land(e, 1),
        7 => prepare_trans_change_callback_compares_with_the_bounds_of_an_interior_cell(e, 0),
        8 => prepare_trans_change_callback_compares_with_the_bounds_of_an_interior_cell(e, 1),
        9 => prepare_trans_change_callback_compares_with_the_bounds_of_an_interior_cell(e, 2),
        10 => prepare_trans_change_callback_compares_with_the_bounds_of_an_interior_cell(e, 3),
        11 => prepare_trans_change_callback_submits_the_water_bound_reference_to_the_sinking(e, 0),
        12 => prepare_trans_change_callback_submits_the_water_bound_reference_to_the_sinking(e, 1),
        13 => prepare_trans_change_callback_submits_the_water_bound_reference_to_the_sinking(e, 2),
        14 => prepare_trans_change_callback_writes_the_euler_angles_back(e),
        15 => {
            prepare_trans_change_callback_moves_the_reference_to_the_cell_of_its_coordinates(e, 0)
        }
        16 => {
            prepare_trans_change_callback_moves_the_reference_to_the_cell_of_its_coordinates(e, 1)
        }
        17 => {
            prepare_trans_change_callback_moves_the_reference_to_the_cell_of_its_coordinates(e, 2)
        }
        18 => {
            prepare_trans_change_callback_moves_the_reference_to_the_cell_of_its_coordinates(e, 3)
        }
        19 => {
            prepare_trans_change_callback_moves_the_reference_to_the_cell_of_its_coordinates(e, 4)
        }
        _ => unreachable!(),
    })
    .goes_by_address(&[
        0x0053_f440,
        0x00c6_bd00,
        0x0046_23f0,
        0x0054_abd0,
        0x0057_b0a0,
        0x00a6_9e00,
        0x00a6_aa40,
    ])
    .goes_by_address(&[0x00a5_92c0])
    .goes_by_address(&[0x0057_3800, 0x0057_5830])
    .run()
    .assert_same();
}

#[test]
fn scene_bgs_primitive_plane_set_color() {
    Diff::new(entry!(
        0x004a_53e0,
        scene_effects::bgs_primitive_plane_set_color(Ptr, Ptr)
    ))
    .goes_by_address(SCENE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_bgs_primitive_plane_set_color_fills_eight_colours(e, 0),
        1 => prepare_bgs_primitive_plane_set_color_fills_eight_colours(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn scene_randomize_addons() {
    Diff::new(entry!(
        0x0057_84f0,
        scene_effects::randomize_addons(u32, f32)
    ))
    .goes_by_address(&[0x0062_1b20])
    .goes_by_address(SCENE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_randomize_addons_walks_both_lists_and_the_children(e, 0),
        1 => prepare_randomize_addons_walks_both_lists_and_the_children(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn scene_form_stop() {
    Diff::new(entry!(0x0052_9c90, scene_effects::form_stop(Ptr)))
        .goes_by_address(SCENE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_form_stop_removes_the_instances_and_plays_the_sound_once(e),
            1 => prepare_form_stop_without_a_sound_or_a_form(e, 0),
            2 => prepare_form_stop_without_a_sound_or_a_form(e, 1),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x00ad_8830])
        .run()
        .assert_same();
}

#[test]
fn scene_construct_depth_radial_blur() {
    Diff::new(entry!(
        0x0052_a590,
        scene_effects::construct_depth_radial_blur(
            Ptr<DepthRadialBlur>,
            f32,
            f32,
            Ptr,
            f32,
            u32,
            f32,
            f32,
            f32,
            f32,
            f32,
            f32,
            Ptr,
        ) -> Ptr<DepthRadialBlur>
    ))
    .goes_by_address(SCENE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_drb_constructor_stores_all_settings(e))
    .run()
    .assert_same();
}

#[test]
fn scene_tes_object_cell_get_coc_placement_info() {
    Diff::new(entry!(
        0x0054_cfd0,
        scene_effects::tes_object_cell_get_coc_placement_info(Ptr<TESObjectCELL>, Ptr, Ptr)
    ))
    .goes_by_address(SCENE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_coc_placement_info_starts_in_the_middle_of_the_cell(e, 0),
        1 => prepare_coc_placement_info_starts_in_the_middle_of_the_cell(e, 1),
        2 => prepare_coc_placement_info_starts_in_the_middle_of_the_cell(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn scene_tes_object_refr_add_master_particle_addon_nodes() {
    Diff::new(entry!(0x0057_8060, scene_effects::tes_object_refr_add_master_particle_addon_nodes(u32) -> bool))
       .goes_by_address(SCENE_CALLS)


       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_master_particle_addon_nodes_are_switched_on_and_off(e, 0),
1=>prepare_master_particle_addon_nodes_are_switched_on_and_off(e, 1),
2=>prepare_master_particle_addon_nodes_are_switched_on_and_off(e, 2),
_=>unreachable!(),
})
       .goes_by_address(&[0x00c5_05c0])
       .run().assert_same();
}

#[test]
fn scene_tes_object_refr_create_loaded_data() {
    Diff::new(entry!(
        0x0057_c180,
        scene_effects::tes_object_refr_create_loaded_data(Ptr)
    ))
    .goes_by_address(&[0x0054_71e0])
    .goes_by_address(SCENE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_create_loaded_data_fills_the_record(e, 0),
        1 => prepare_create_loaded_data_fills_the_record(e, 1),
        2 => prepare_create_loaded_data_fills_the_record(e, 2),
        3 => prepare_create_loaded_data_fills_the_record(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn scene_switch_modifier_form() {
    Diff::new(entry!(
        0x0052_9df0,
        scene_effects::switch_modifier_form(Ptr<Form>, Ptr, f32, f32, Ptr) -> bool
    ))
    .goes_by_address(SCENE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_switching_forms_keeps_the_previous_one_for_the_blend(e),
        1 => prepare_switching_forms_is_refused_for_flagged_forms(e, 0),
        2 => prepare_switching_forms_is_refused_for_flagged_forms(e, 1),
        3 => prepare_switching_forms_is_refused_for_flagged_forms(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn scene_form_print_info() {
    Diff::new(entry!(
        0x0052_9ec0,
        scene_effects::form_print_info(Ptr<Form>, Ptr)
    ))
    .goes_by_address(SCENE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_form_print_info_describes_the_blend_or_the_form(e, 0),
        1 => prepare_form_print_info_describes_the_blend_or_the_form(e, 1),
        2 => prepare_form_print_info_describes_the_blend_or_the_form(e, 2),
        3 => prepare_form_print_info_describes_the_blend_or_the_form(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn scene_paint_pixel() {
    Diff::new(entry!(
        0x0054_79c0,
        scene_effects::paint_pixel(Ptr<TESObjectCELL>, i32, i32, Ptr, u32, u8)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(SCENE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_paint_pixel_writes_the_value_or_saturates(e, 0),
        1 => prepare_paint_pixel_writes_the_value_or_saturates(e, 1),
        2 => prepare_paint_pixel_writes_the_value_or_saturates(e, 2),
        3 => prepare_paint_pixel_writes_the_value_or_saturates(e, 3),
        4 => prepare_paint_pixel_creates_the_neighbours_mask_when_it_has_none(e),
        5 => prepare_paint_pixel_locks_a_rect_without_bits(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn scene_play_door_sound() {
    Diff::new(entry!(0x0057_9ac0, scene_effects::play_door_sound(Ptr, u8)))
        .goes_by_address(&[0x004e_75d0])
        .goes_by_address(SCENE_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
        ])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_play_door_sound_starts_the_sound_of_a_door_like_form_in_the_extra(e),
            1 => prepare_play_door_sound_records_a_sound_without_position_in_prandomsound(e, 0),
            2 => prepare_play_door_sound_records_a_sound_without_position_in_prandomsound(e, 1),
            3 => prepare_play_door_sound_records_a_sound_without_position_in_prandomsound(e, 2),
            4 => prepare_play_door_sound_picks_the_sound_by_the_base_form_type(e, 0),
            5 => prepare_play_door_sound_picks_the_sound_by_the_base_form_type(e, 1),
            6 => prepare_play_door_sound_picks_the_sound_by_the_base_form_type(e, 2),
            7 => prepare_play_door_sound_picks_the_sound_by_the_base_form_type(e, 3),
            8 => prepare_play_door_sound_picks_the_sound_by_the_base_form_type(e, 4),
            9 => prepare_play_door_sound_picks_the_sound_by_the_base_form_type(e, 5),
            10 => prepare_play_door_sound_picks_the_sound_by_the_base_form_type(e, 6),
            11 => prepare_play_door_sound_primitive_sounds_are_spawned_with_the_computed_vectors(e),
            12 => prepare_play_door_sound_stops_by_fading_out(e, 0),
            13 => prepare_play_door_sound_stops_by_fading_out(e, 1),
            14 => prepare_play_door_sound_stops_by_fading_out(e, 2),
            15 => prepare_play_door_sound_stops_by_fading_out(e, 3),
            16 => prepare_play_door_sound_stops_by_fading_out(e, 4),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x005f_92d0])
        .goes_by_address(&[
            0x00ad_8ce0,
            0x00ad_88f0,
            0x00ad_8d10,
            0x00ad_8ba0,
            0x00ad_8da0,
        ])
        .run()
        .assert_same();
}

#[test]
fn scene_tes_object_cell_perform_cell_node_attach() {
    Diff::new(entry!(
        0x0054_96b0,
        scene_effects::tes_object_cell_perform_cell_node_attach(Ptr<TESObjectCELL>, Ptr, Ptr)
    ))
    .goes_by_address(SCENE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_perform_cell_node_attach_puts_the_3d_under_the_node(e),
        1 => prepare_perform_cell_node_attach_searches_unless_the_node_is_child_4_or_accepts(e, 0),
        2 => prepare_perform_cell_node_attach_searches_unless_the_node_is_child_4_or_accepts(e, 1),
        3 => prepare_perform_cell_node_attach_searches_unless_the_node_is_child_4_or_accepts(e, 2),
        4 => prepare_perform_cell_node_attach_searches_unless_the_node_is_child_4_or_accepts(e, 3),
        5 => prepare_perform_cell_node_attach_without_a_node_detaches_the_3d(e, 0),
        6 => prepare_perform_cell_node_attach_without_a_node_detaches_the_3d(e, 1),
        7 => prepare_perform_cell_node_attach_without_a_node_detaches_the_3d(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn scene_tes_object_cell_assign_persistent_refs_to_cells_in_world() {
    Diff::new(entry!(
        0x0054_c8c0,
        scene_effects::tes_object_cell_assign_persistent_refs_to_cells_in_world(
            Ptr<TESObjectCELL>,
            Ptr,
        )
    ))
    .goes_by_address(&[0x0058_75a0])
    .goes_by_address(SCENE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_persistent_references_go_to_the_exterior_cell_of_their_position(e, 0),
        1 => prepare_persistent_references_go_to_the_exterior_cell_of_their_position(e, 1),
        2 => prepare_persistent_references_go_to_the_exterior_cell_of_their_position(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn scene_merge_faction_changes() {
    Diff::new(entry!(
        0x0043_70f0,
        scene_effects::merge_faction_changes(Ptr<ExtraFactionChanges>, Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(SCENE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_faction_merge_expels_own_entries_and_adds_missing_ones(e, 0),
        1 => prepare_faction_merge_expels_own_entries_and_adds_missing_ones(e, 1),
        2 => prepare_faction_merge_adds_entries_the_map_has_with_a_zero_value(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x005d_8a70])
    .run()
    .assert_same();
}

#[test]
fn scene_tes_object_cell_perform_queued_child_attaches() {
    Diff::new(entry!(
        0x0054_ae30,
        scene_effects::tes_object_cell_perform_queued_child_attaches()
    ))
    .goes_by_address(&[0x0055_93a0])
    .goes_by_address(SCENE_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_queued_attaches_run_for_entries_whose_3d_moved(e))
    .run()
    .assert_same();
}

#[test]
fn scene_box_multibound_shape() {
    Diff::new(entry!(0x004a_6e30, scene_effects::box_multibound_shape(Ptr, Ptr) -> u32))
        .goes_by_address(SCENE_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_box_multi_bound_shape_by_rotation(e, 0),
            1 => prepare_box_multi_bound_shape_by_rotation(e, 1),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x00a5_9540])
        .run()
        .assert_same();
}

#[test]
fn scene_clear_reference_sounds() {
    Diff::new(entry!(0x0057_ab70, scene_effects::clear_reference_sounds()))
        .goes_by_address(SCENE_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_clear_reference_sounds_drains_the_map_and_tells_the_owners(e),
            1 => prepare_clear_reference_sounds_skips_entries_of_the_same_cell_or_without_target(e),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x0054_5960, 0x0056_9ae0])
        .run()
        .assert_same();
}

#[test]
fn scene_append_swim_breadcrumb() {
    Diff::new(entry!(
        0x0043_7e50,
        scene_effects::append_swim_breadcrumb(
            Ptr<ExtraFollowerSwimBreadcrumbs>,
            u32,
            u32,
            u32,
            u32,
            u32,
        ) -> bool
    ))
    .goes_by_address(&[0x0090_5820])
    .goes_by_address(SCENE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_follower_swim_breadcrumbs_record_appends_a_crumb_on_a_state_change(e, 0),
        1 => prepare_follower_swim_breadcrumbs_record_appends_a_crumb_on_a_state_change(e, 1),
        2 => prepare_follower_swim_breadcrumbs_record_appends_a_crumb_on_a_state_change(e, 2),
        3 => prepare_follower_swim_breadcrumbs_record_appends_a_crumb_on_a_state_change(e, 3),
        4 => prepare_follower_swim_breadcrumbs_record_appends_a_crumb_on_a_state_change(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn scene_update_water_zone_map() {
    Diff::new(entry!(
        0x0043_7850,
        scene_effects::update_water_zone_map(Ptr<ExtraWaterZoneMap>, u32, bool)
    ))
    .goes_by_address(SCENE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_water_zone_map_add_and_remove_keep_the_highest_zone(e, 0),
        1 => prepare_water_zone_map_add_and_remove_keep_the_highest_zone(e, 1),
        2 => prepare_water_zone_map_add_and_remove_keep_the_highest_zone(e, 2),
        3 => prepare_water_zone_map_add_and_remove_keep_the_highest_zone(e, 3),
        4 => prepare_water_zone_map_add_and_remove_keep_the_highest_zone(e, 4),
        5 => prepare_water_zone_map_add_and_remove_keep_the_highest_zone(e, 5),
        6 => prepare_water_zone_map_remove_of_the_last_zone_leaves_the_highest_alone(e, 0),
        7 => prepare_water_zone_map_remove_of_the_last_zone_leaves_the_highest_alone(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn scene_tes_object_refr_is_an_owner() {
    Diff::new(
        entry!(0x0057_85e0, scene_effects::tes_object_refr_is_an_owner(Ptr, u32, bool) -> bool),
    )
    .goes_by_address(SCENE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_is_an_owner_without_owner_everybody_owns(e, 0),
        1 => prepare_is_an_owner_without_owner_everybody_owns(e, 1),
        2 => prepare_is_an_owner_compares_the_actors_form_with_the_owner(e, 0),
        3 => prepare_is_an_owner_compares_the_actors_form_with_the_owner(e, 1),
        4 => prepare_is_an_owner_compares_the_actors_form_with_the_owner(e, 2),
        5 => prepare_is_an_owner_compares_the_actors_form_with_the_owner(e, 3),
        6 => prepare_actors_owned_by_npc(e, 0),
        7 => prepare_actors_owned_by_npc(e, 1),
        8 => prepare_actors_owned_by_npc(e, 2),
        9 => prepare_actors_owned_by_npc(e, 3),
        10 => prepare_is_an_owner_never_matches_a_faction_owner_by_value(e, 0),
        11 => prepare_is_an_owner_never_matches_a_faction_owner_by_value(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0052_6ac0])
    .run()
    .assert_same();
}

#[test]
fn scene_copy_primitive_bounds() {
    Diff::new(entry!(
        0x0057_ada0,
        scene_effects::copy_primitive_bounds(Ptr)
    ))
    .goes_by_address(SCENE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_copy_primitive_bounds_first_branch_copies_the_box_to_the_target(e, 0),
        1 => prepare_copy_primitive_bounds_first_branch_copies_the_box_to_the_target(e, 1),
        2 => prepare_copy_primitive_bounds_first_branch_copies_the_box_to_the_target(e, 2),
        3 => prepare_copy_primitive_bounds_first_branch_copies_the_box_to_the_target(e, 3),
        4 => prepare_copy_primitive_bounds_first_branch_copies_the_box_to_the_target(e, 4),
        5 => prepare_copy_primitive_bounds_second_branch_moves_the_shape_node(e, 0),
        6 => prepare_copy_primitive_bounds_second_branch_moves_the_shape_node(e, 1),
        7 => prepare_copy_primitive_bounds_second_branch_moves_the_shape_node(e, 2),
        8 => prepare_copy_primitive_bounds_second_branch_moves_the_shape_node(e, 3),
        9 => prepare_copy_primitive_bounds_second_branch_moves_the_shape_node(e, 4),
        10 => prepare_copy_primitive_bounds_second_branch_moves_the_shape_node(e, 5),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn scene_tes_object_refr_add_addon_nodes() {
    Diff::new(entry!(0x0057_7e20, scene_effects::tes_object_refr_add_addon_nodes(u32) -> bool))
        .goes_by_address(SCENE_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_add_addon_nodes_detaches_base_children_and_attaches_the_record(e, 0),
            1 => prepare_add_addon_nodes_detaches_base_children_and_attaches_the_record(e, 1),
            2 => prepare_add_addon_nodes_detaches_base_children_and_attaches_the_record(e, 2),
            3 => prepare_add_addon_nodes_attaches_a_randomized_record(e, 0),
            4 => prepare_add_addon_nodes_attaches_a_randomized_record(e, 1),
            5 => prepare_add_addon_nodes_attaches_a_randomized_record(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn scene_paint_canopy_shadow() {
    Diff::new(entry!(
        0x0054_7ad0,
        scene_effects::paint_canopy_shadow(Ptr<TESObjectCELL>, f32, f32, f32, u32, u32)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(SCENE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_canopy_shadow_paints_the_pixels_within_the_radius(e),
        1 => prepare_canopy_shadow_saturates_set_pixels_and_defaults_the_radius(e, 0),
        2 => prepare_canopy_shadow_saturates_set_pixels_and_defaults_the_radius(e, 1),
        3 => prepare_canopy_shadow_hands_pixels_beyond_the_edge_to_the_neighbour(e),
        4 => prepare_canopy_shadow_is_skipped_for_interiors_missing_names_and_land(e, 0),
        5 => prepare_canopy_shadow_is_skipped_for_interiors_missing_names_and_land(e, 1),
        6 => prepare_canopy_shadow_is_skipped_for_interiors_missing_names_and_land(e, 2),
        7 => prepare_canopy_shadow_is_skipped_for_interiors_missing_names_and_land(e, 3),
        8 => prepare_canopy_shadow_is_skipped_for_interiors_missing_names_and_land(e, 4),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0053_b550, 0x00a6_9e00, 0x00a6_aa40])
    .run()
    .assert_same();
}

#[test]
fn scene_copy_owned_references() {
    Diff::new(entry!(
        0x0054_b260,
        scene_effects::copy_owned_references(Ptr<TESObjectCELL>, Ptr, Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(SCENE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_copy_owned_references_builds_an_item_change_for_container_kinds(e),
        1 => prepare_copy_owned_references_skips_what_the_item_does_not_own(e, 0),
        2 => prepare_copy_owned_references_skips_what_the_item_does_not_own(e, 1),
        3 => prepare_copy_owned_references_skips_what_the_item_does_not_own(e, 2),
        4 => prepare_copy_owned_references_merges_the_container_changes_of_type_0x1b(e),
        5 => prepare_copy_owned_references_stops_at_an_empty_list_entry(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x004c_3380, 0x004d_26d0, 0x004b_c550])
    .run()
    .assert_same();
}

#[test]
fn scene_play_dialogue_line() {
    Diff::new(entry!(0x0057_8a80, scene_effects::play_dialogue_line(Ptr, Ptr, u32, u32, u8, u8, u8, u32, u8) -> Ptr))
       .goes_by_address(&[0x004d_5ad0])
       .goes_by_address(SCENE_CALLS)

       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2,3,4,5,6,7,8,9])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_play_dialogue_line_plays_the_line_and_hands_back_the_handle(e),
1=>prepare_play_dialogue_line_flags_by_3d_and_variant(e, 0),
2=>prepare_play_dialogue_line_flags_by_3d_and_variant(e, 1),
3=>prepare_play_dialogue_line_flags_by_3d_and_variant(e, 2),
4=>prepare_play_dialogue_line_flags_by_3d_and_variant(e, 3),
5=>prepare_play_dialogue_line_reads_the_lip_sync_length_and_shows_the_subtitle(e, 0),
6=>prepare_play_dialogue_line_reads_the_lip_sync_length_and_shows_the_subtitle(e, 1),
7=>prepare_play_dialogue_line_reads_the_lip_sync_length_and_shows_the_subtitle(e, 2),
8=>prepare_play_dialogue_line_without_a_sound_file_calls_the_completion_callback_directly(e),
9=>prepare_play_dialogue_line_without_a_dialogue_item_only_returns_the_handle(e),
_=>unreachable!(),
})
       .goes_by_address(&[0x00ad_8830, 0x00ad_8e60, 0x00ad_8be0, 0x00ad_8f20])
.goes_by_address(&[0x0061_f170])
.run().assert_same();
}

#[test]
fn scene_owned_object_check() {
    Diff::new(entry!(0x0057_9690, scene_effects::owned_object_check(Ptr) -> bool))
       .goes_by_address(&[0x0056_8e50])
       .goes_by_address(SCENE_CALLS)
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_owned_object_check_an_owned_plain_object_is_stealing_unless_the_player_owns_it(e, 0),
1=>prepare_owned_object_check_an_owned_plain_object_is_stealing_unless_the_player_owns_it(e, 1),
2=>prepare_owned_object_check_an_owned_plain_object_is_stealing_unless_the_player_owns_it(e, 2),
3=>prepare_owned_object_check_an_owned_plain_object_is_stealing_unless_the_player_owns_it(e, 3),
4=>prepare_owned_object_check_beds_and_actors(e, 0),
5=>prepare_owned_object_check_beds_and_actors(e, 1),
6=>prepare_owned_object_check_beds_and_actors(e, 2),
7=>prepare_owned_object_check_beds_and_actors(e, 3),
8=>prepare_owned_object_check_beds_and_actors(e, 4),
9=>prepare_owned_object_check_beds_and_actors(e, 5),
10=>prepare_owned_object_check_beds_and_actors(e, 6),
11=>prepare_owned_object_check_doors(e, 0),
12=>prepare_owned_object_check_doors(e, 1),
13=>prepare_owned_object_check_doors(e, 2),
14=>prepare_owned_object_check_doors(e, 3),
15=>prepare_owned_object_check_doors(e, 4),
16=>prepare_owned_object_check_jip_g31_door_answer_stands(e, 0),
17=>prepare_owned_object_check_jip_g31_door_answer_stands(e, 1),
18=>prepare_owned_object_check_jip_g31_door_answer_stands(e, 2),
19=>prepare_owned_object_check_jip_g31_door_answer_stands(e, 3),
20=>prepare_owned_object_check_jip_g31_door_answer_stands(e, 4),
21=>prepare_owned_object_check_jip_g31_door_answer_stands(e, 5),
22=>prepare_owned_object_check_jip_g31_door_answer_stands(e, 6),
23=>prepare_owned_object_check_jip_g31_door_answer_stands(e, 7),
_=>unreachable!(),
})
       .goes_by_address(&[0x0050_21a0])
.run().assert_same();
}

#[test]
fn scene_set_node_direction() {
    Diff::new(entry!(
        0x0057_6d50,
        scene_effects::set_node_direction(Ptr, Ptr)
    ))
    .goes_by_address(&[0x00ca_36a0, 0x00ca_4120])
    .goes_by_address(SCENE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_set_node_direction_does_nothing_for_a_null_node(e),
        1 => prepare_set_node_direction_converts_the_transform_and_walks_the_children(e),
        2 => prepare_set_node_direction_passes_the_transform_to_the_shape_setters(e, 0),
        3 => prepare_set_node_direction_passes_the_transform_to_the_shape_setters(e, 1),
        4 => prepare_set_node_direction_passes_the_transform_to_the_shape_setters(e, 2),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00ca_4120, 0x00ca_36a0])
    .goes_by_address(&[0x0056_ded0, 0x0056_df80])
    .run()
    .assert_same();
}

#[test]
fn scene_clamped_reference_count() {
    Diff::new(entry!(
        0x0057_b240,
        scene_effects::clamped_reference_count(Ptr, u8)
    ))
    .goes_by_address(&[0x0054_5710])
    .goes_by_address(SCENE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_clamped_reference_count_counts_and_clamps(e, 0),
        1 => prepare_clamped_reference_count_counts_and_clamps(e, 1),
        2 => prepare_clamped_reference_count_counts_and_clamps(e, 2),
        3 => prepare_clamped_reference_count_counts_and_clamps(e, 3),
        4 => prepare_clamped_reference_count_back_on_land_takes_the_water_of_the_extra(e, 0),
        5 => prepare_clamped_reference_count_back_on_land_takes_the_water_of_the_extra(e, 1),
        6 => prepare_clamped_reference_count_back_on_land_takes_the_water_of_the_extra(e, 2),
        7 => prepare_clamped_reference_count_entering_picks_the_first_water_of_the_cell(e, 0),
        8 => prepare_clamped_reference_count_entering_picks_the_first_water_of_the_cell(e, 1),
        9 => prepare_clamped_reference_count_entering_picks_the_first_water_of_the_cell(e, 2),
        10 => prepare_clamped_reference_count_entering_picks_the_first_water_of_the_cell(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn scene_copy_talking_object() {
    Diff::new(entry!(0x0043_6780, scene_effects::copy_talking_object(Ptr, Ptr, Ptr) -> Ptr))
        .goes_by_address(SCENE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_talking_object_of_a_null_source_is_null(e),
            1 => prepare_talking_object_copies_the_source_and_uses_its_cell(e),
            2 => prepare_talking_object_takes_the_persistent_cell_when_the_cell_is_refused(e),
            3 => prepare_talking_object_falls_back_to_the_cell_when_nothing_is_persistent(e),
            4 => prepare_talking_object_with_an_unknown_process_kind_gets_no_process(e),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x0057_5830])
        .run()
        .assert_same();
}

#[test]
fn scene_tes_object_refr_remove_from_all_water() {
    Diff::new(entry!(
        0x0057_b520,
        scene_effects::tes_object_refr_remove_from_all_water(Ptr, u8)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(SCENE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_remove_from_all_water_walks_the_zone_map_without_the_flag(e),
        1 => prepare_remove_from_all_water_with_the_flag_detaches_the_cell_target(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0063_1370])
    .goes_by_address(&[0x004e_5fe0])
    .run()
    .assert_same();
}

#[test]
fn scene_pick_cell_reference() {
    Diff::new(entry!(0x0054_afb0, scene_effects::pick_cell_reference(Ptr, Ptr, Ptr) -> Ptr))
        .family_with_doubles(&engine_typed::forms::FORMS)
        .goes_by_address(&[0x0056_8e50])
        .goes_by_address(SCENE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_pick_returns_null_for_missing_arguments(e, 0),
            1 => prepare_pick_returns_null_for_missing_arguments(e, 1),
            2 => prepare_pick_returns_null_for_missing_arguments(e, 2),
            3 => prepare_pick_returns_null_for_missing_arguments(e, 3),
            4 => prepare_pick_chooses_among_the_qualifying_references_of_a_cell(e, 0),
            5 => prepare_pick_chooses_among_the_qualifying_references_of_a_cell(e, 1),
            6 => prepare_pick_chooses_among_the_qualifying_references_of_a_cell(e, 2),
            7 => prepare_pick_reads_the_persistent_cell_of_a_world_space(e, 0),
            8 => prepare_pick_reads_the_persistent_cell_of_a_world_space(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn scene_tes_object_cell_remove_reference() {
    Diff::new(entry!(
        0x0054_ca90,
        scene_effects::tes_object_cell_remove_reference(Ptr<TESObjectCELL>, Ptr)
    ))
    .goes_by_address(SCENE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_removal_takes_the_reference_out_and_lets_it_leave(e, 0),
        1 => prepare_removal_takes_the_reference_out_and_lets_it_leave(e, 1),
        2 => prepare_removal_takes_the_reference_out_and_lets_it_leave(e, 2),
        3 => prepare_removal_undoes_the_loaded_data_bookkeeping(e, 0),
        4 => prepare_removal_undoes_the_loaded_data_bookkeeping(e, 1),
        5 => prepare_removal_from_a_persistent_cell_clears_the_persistent_cell(e, 0),
        6 => prepare_removal_from_a_persistent_cell_clears_the_persistent_cell(e, 1),
        7 => prepare_removal_clears_the_links_of_occlusion_planes(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[
        0x0054_5360,
        0x0054_5670,
        0x0058_7e40,
        0x0054_54f0,
        0x0056_a250,
        0x0090_5330,
    ])
    .goes_by_address(&[0x0054_5590])
    .run()
    .assert_same();
}

#[test]
fn scene_bgs_primitive_plane_set_radii() {
    Diff::new(entry!(
        0x004a_55a0,
        scene_effects::bgs_primitive_plane_set_radii(Ptr, Ptr)
    ))
    .goes_by_address(&[0x0062_40d0])
    .goes_by_address(SCENE_CALLS)
    .translation_calls_plainly(&[0x004a_51d0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_plane_set_radii_builds_both_geometries_and_the_bound(e),
        1 => prepare_plane_set_radii_without_geometry_or_node(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn scene_build_box_geometry() {
    Diff::new(entry!(
        0x004a_6640,
        scene_effects::build_box_geometry(Ptr, Ptr)
    ))
    .goes_by_address(&[0x0062_40d0])
    .goes_by_address(SCENE_CALLS)
    .translation_calls_plainly(&[0x004a_51d0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_build_box_geometry_builds_the_box(e),
        1 => prepare_build_box_geometry_without_a_node(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn scene_bgs_primitive_sphere_build() {
    Diff::new(entry!(
        0x004a_72d0,
        scene_effects::bgs_primitive_sphere_build(Ptr)
    ))
    .goes_by_address(SCENE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_sphere_build_makes_the_geometry_once(e, 0),
        1 => prepare_sphere_build_makes_the_geometry_once(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0044_1130, 0x00b5_7e30])
    .goes_by_address(&[0x00a5_b950])
    .goes_by_address(&[0x00a7_1c40])
    .run()
    .assert_same();
}

#[test]
fn scene_tes_object_cell_add_reference() {
    Diff::new(entry!(
        0x0054_8230,
        scene_effects::tes_object_cell_add_reference(Ptr<TESObjectCELL>, Ptr, u8)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(SCENE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18,
    ])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_add_reference_ignores_null_and_formless_references(e, 0),
        1 => prepare_add_reference_ignores_null_and_formless_references(e, 1),
        2 => prepare_add_reference_to_a_persistent_cell_only_records_it(e, 0),
        3 => prepare_add_reference_to_a_persistent_cell_only_records_it(e, 1),
        4 => prepare_add_reference_counts_visible_distant_references(e, 0),
        5 => prepare_add_reference_counts_visible_distant_references(e, 1),
        6 => prepare_add_reference_moves_the_reference_and_registers_it(e),
        7 => prepare_add_reference_adds_scripted_non_actors_and_unloads_foreign_3d(e),
        8 => prepare_add_reference_attaches_a_loaded_3d_in_a_loaded_cell(e),
        9 => prepare_add_reference_queues_a_reference_without_3d_for_the_model_loader(e),
        10 => prepare_add_reference_wakes_actors_by_cell_state_before_queueing(e, 0),
        11 => prepare_add_reference_wakes_actors_by_cell_state_before_queueing(e, 1),
        12 => prepare_add_reference_wakes_actors_by_cell_state_before_queueing(e, 2),
        13 => prepare_add_reference_to_an_unloaded_cell_drops_the_queue_entry_and_the_3d(e, 0),
        14 => prepare_add_reference_to_an_unloaded_cell_drops_the_queue_entry_and_the_3d(e, 1),
        15 => prepare_add_reference_to_an_unloaded_cell_drops_the_queue_entry_and_the_3d(e, 2),
        16 => prepare_add_reference_keeps_the_kind_lists(e, 0),
        17 => prepare_add_reference_keeps_the_kind_lists(e, 1),
        18 => prepare_add_reference_keeps_the_kind_lists(e, 2),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0054_55c0, 0x0058_7d10, 0x0056_a250])
    .goes_by_address(&[0x0054_5560])
    .run()
    .assert_same();
}

#[test]
fn scene_tes_object_cell_attach_reference_3d() {
    Diff::new(entry!(
        0x0054_8880,
        scene_effects::tes_object_cell_attach_reference_3d(Ptr<TESObjectCELL>, Ptr, u32)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(SCENE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_attach_3d_does_nothing_without_a_3d(e, 0),
        1 => prepare_attach_3d_does_nothing_without_a_3d(e, 1),
        2 => prepare_attach_3d_attaches_both_roots_of_the_player(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00c3_35d0])
    .goes_by_address(&[0x0056_94c0])
    .run()
    .assert_same();
}
