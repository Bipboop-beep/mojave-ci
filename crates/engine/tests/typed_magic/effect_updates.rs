use effect_updates::BSTempEffectSimpleDecal as Decal;
use effect_updates::{info, MagicModelHitEffect, MagicShaderHitEffect};
use engine_core::abi::{Arg, RetVal};
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::AbiFn;
use engine_core::{args, entry, Engine, Ptr, Ret};
use engine_typed::magic::active_effect::ActiveEffect;
use engine_typed::magic::effect_updates;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const ACTIVATE_SEQUENCE: u32 = 0x0047_aab0;
const ACTIVE_EFFECT_AGE: u32 = 0x006b_9130;
const ACTIVE_EFFECT_FINALIZE: u32 = 0x0080_4160;
const ACTIVE_EFFECT_FINISH_INIT_LOAD_GAME: u32 = 0x0080_5760;
const ACTIVE_EFFECT_FLAG: u32 = 0x0080_4b80;
const ACTIVE_EFFECT_ITEM: u32 = 0x007d_f1d0;
const ACTIVE_HIT_EFFECT: u32 = 0x0082_0bf0;
const ACTOR_GET_ALPHA_MULT: u32 = 0x008c_4850;
const ACTOR_KILL: u32 = 0x0089_d900;
const ACTOR_SET_ALPHA_MULT: u32 = 0x008c_4890;
const ACTOR_SLOT_22C: u32 = 0x00c4_022c;
const ACTOR_SLOT_360: u32 = 0x00c4_0360;
const ACTOR_SLOT_39C: u32 = 0x00c4_039c;
const ACTOR_SLOT_3A4: u32 = 0x00c4_03a4;
const ACTOR_SLOT_3AC: u32 = 0x00c4_03ac;
const ACTOR_UPDATE_ALPHA: u32 = 0x008c_4640;
const ADDON_SCALE: u32 = 0x0101_3ea4;
const ADD_TEMP_EFFECT: u32 = 0x0097_3fd0;
const ADD_WEIGHTED_RESULT: u32 = 0x009b_7990;
const ALCHEMY_HAS_FLAG: u32 = 0x0040_29d0;
const ALLOCATE: u32 = 0x00aa_13e0;
const ALPHA_LIMIT: u32 = 0x0106_d508;
const ALPHA_PROPERTY_CONSTRUCT: u32 = 0x0043_91c0;
const ALPHA_SET_BLENDING: u32 = 0x0049_ed90;
const ALPHA_SET_TESTING: u32 = 0x0043_93c0;
const ALPHA_SET_TEST_FUNCTION: u32 = 0x0043_93e0;
const ALPHA_SET_THRESHOLD: u32 = 0x0094_db80;
const ALPHA_TIMER: u32 = 0x0101_6410;
const ANIMATION: u32 = 0x0049_0f80;
const ANIMATION_HAS_KF_FILES: u32 = 0x0047_fd90;
const ARRAY_APPEND: u32 = 0x007c_b2e0;
const APPEND_EFFECT_ARRAY: u32 = 0x006c_61b0;
const EFFECT_ARRAY_AT: u32 = 0x006a_7ad0;
const EMITTER_ARRAY_AT: u32 = 0x0087_7a30;
const ARRAY_CLEAR: u32 = 0x0084_54f0;
const ARRAY_CONSTRUCT: u32 = 0x006b_3eb0;
const ARRAY_CONSTRUCTOR: u32 = 0x006b_3eb0;
const ARRAY_DESTROY: u32 = 0x0068_ab60;
const ARRAY_DESTRUCT_ITEMS: u32 = 0x0082_2820;
const ARRAY_ELEMENT: u32 = 0x0087_7a30;
const ARRAY_FREE_BUFFER: u32 = 0x006a_8500;
const INIT_EMITTER_ARRAY: u32 = 0x0068_abb0;
const INIT_HIT_EFFECT_ARRAY: u32 = 0x0082_2860;
const ARRAY_SIZE: u32 = 0x0044_ddc0;
const EFFECT_ARRAY_SIZE: u32 = 0x0065_8930;
const ATTACH_PARENT: u32 = 0x00a5_9d00;
const ATTACH_PROPERTY: u32 = 0x0043_9410;
const B066_LOADER: u32 = 0x00c0_ffee;
const BASE_CONSTRUCT: u32 = 0x0068_27b0;
const BASE_DESTRUCT: u32 = 0x0068_2860;
const BASE_INITIALIZE: u32 = 0x0068_2810;
const BASE_UPDATE: u32 = 0x0068_28a0;
const BIPED_MODEL_BY_INDEX: u32 = 0x0048_11e0;
const BIPED_SLOT: u32 = 0x004a_af30;
const BOUND_RADIUS: u32 = 0x0084_d030;
const BOX_COPY_ROOT: u32 = 0x0110_7000;
const BOX_SHAPE_LOOKUP: u32 = 0x0060_9c9c;
const BOX_STREAM_ROOT: u32 = 0x0110_7100;
const BOX_VTABLE: u32 = 0x0110_7200;
const BS_AUDIO_INSTANCE: u32 = 0x0045_3a70;
const BS_AUDIO_STOP_MOVING_SOUNDS: u32 = 0x00ad_8570;
const BS_TEMP_EFFECT_CONSTRUCT: u32 = 0x0068_27b0;
const BUILD_DEFAULT_MODEL_LIST: u32 = 0x0060_af90;
const CAMERA_POSITION: u32 = 0x0045_bb80;
const CASTER_AS_ACTOR: u32 = 0x0081_5410;
const CELL_NODE: u32 = 0x0045_6fc0;
const CHILD_AT: u32 = 0x0043_b4a0;
const CHILD_COUNT: u32 = 0x0045_3470;
const CLIP_ANGLE_FLOOR: u32 = 0x0103_1148;
const CLIP_ANGLE_LIMIT: u32 = 0x0119_c29c;
const CLIP_PARAMETER_TOLERANCE: u32 = 0x0106_9ff0;
const CLONE_3D: u32 = 0x0081_e460;
const CLONING_PROCESS_CONSTRUCT: u32 = 0x004a_d050;
const CLONING_PROCESS_DESTROY: u32 = 0x004a_d270;
const CLONING_PROCESS_DESTRUCT: u32 = 0x004a_d270;
const CLONING_PROCESS_INIT: u32 = 0x004a_d050;
const COLLECT: u32 = 0x0068_a8f0;
const COLOR4_CONSTRUCT: u32 = 0x0041_4430;
const CONSTRUCTOR_CALLEES: [u32; 4] = [
    BS_TEMP_EFFECT_CONSTRUCT,
    TRANSFORM_INIT,
    SOUND_HANDLE_INIT,
    NI_TRANSFORM_MAKE_IDENTITY,
];
const CONTROLLER_END: u32 = 0x004a_7bd0;
const CONTROLLER_MANAGER: u32 = 0x0065_3270;
const CONTROLLER_START: u32 = 0x0047_c860;
const PARTICLE_COUNT: u32 = 0x0065_8930;
const LIST_COUNT: u32 = 0x0072_6070;
const COUNT_PRELOADED: u32 = 0x0040_ab50;
const CRT_STRNICMP: u32 = 0x00ec_7ec0;
const CRT_STRRCHR: u32 = 0x00ec_6e30;
const DEACTIVATE_ALL: u32 = 0x0048_fef0;
const DEBRIS_LIST: u32 = 0x011d_6a74;
const DEBUG_BOX_LIFETIME: u32 = 0x0101_8f5c;
const DEBUG_HOLDER_CONSTRUCT: u32 = 0x0045_8ef0;
const DEBUG_PLANE_TOLERANCE: u32 = 0x0101_7d00;
const DECAL_DEBUG_FLAGS: u32 = 0x011c_57f4;
const DECAL_LIST: u32 = 0x011d_6a30;
const DECAL_NODE_ADD: u32 = 0x0060_0104;
const DECAL_NODE_CONSTRUCT: u32 = 0x004e_e120;
const DECAL_NODE_MEMBER_ADD: u32 = 0x0063_1540;
const DECAL_NODE_RTTI: u32 = 0x011c_7d34;
const DECAL_NODE_VTABLE: u32 = 0x0110_5000;
const DECAL_VERTEX_CONSTRUCT: u32 = 0x0062_40d0;
const DECAL_VERTEX_DELETE: u32 = 0x007b_3fa0;
const DECAL_VTABLE: u32 = 0x0110_4000;
const DEEP_COPY: u32 = 0x00a5_d510;
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
const DIAGNOSTICS_SETTING: u32 = 0x011c_5904;
const DIFFICULTY_ADJUST: u32 = 0x0088_08a0;
const DURATION_TERM: u32 = 0x004d_d130;
const EFFECT_AGE: u32 = 0x0062_1b00;
const EFFECT_CASTER: u32 = 0x0045_cd60;
const EFFECT_ITEM: u32 = 0x0044_ddc0;
const EFFECT_ITEM_DURATION: u32 = 0x0040_44d0;
const EFFECT_ITEM_GET_COST: u32 = 0x0040_3f80;
const EFFECT_ITEM_INIT_ITEM: u32 = 0x0040_3db0;
const EFFECT_ITEM_IS_HOSTILE: u32 = 0x0040_4710;
const EFFECT_ITEM_SETTING: u32 = 0x0082_5c00;
const EFFECT_ITEM_SKIPPED: u32 = 0x0040_5e40;
const EFFECT_LIFETIME: u32 = 0x0048_8d50;
const EFFECT_NOT_PLAIN: u32 = 0x007d_f210;
const EFFECT_SETTING_ASSOCIATED_FORM: u32 = 0x005f_5f80;
const EFFECT_SETTING_IS_ASSOCIATED_ITEM_QUEUED: u32 = 0x0040_88a0;
const EFFECT_SETTING_IS_EFFECT_LOADED: u32 = 0x0040_8a00;
const EFFECT_SETTING_IS_EFFECT_QUEUED: u32 = 0x0040_8a20;
const EFFECT_SETTING_QUALIFIES: u32 = 0x0040_64b0;
const EFFECT_SLOT_COPY_DATA: u32 = 0x00c1_0044;
const EFFECT_SLOT_MODIFY: u32 = 0x00c1_0064;
const EFFECT_SLOT_VALUE: u32 = 0x00c1_0060;
const EFFECT_TARGET: u32 = 0x0059_bb30;
const EFFECT_TEST: u32 = 0x0080_4b60;
const ELEMENT: u32 = 0x0087_7a30;
const EMPTY_CONSTRUCTOR: u32 = 0x0068_15c0;
const FILENAME_LIST_CLEAR: u32 = 0x0047_0470;
const FILENAME_LIST_DESTROY: u32 = 0x0047_02f0;
const FIND_MODEL: u32 = 0x0044_72a0;
const FINISHED_LOADING_LOADER: u32 = 0x00c0_ffee;
const FIRE_SHADER_84A51: u32 = 0x0008_4a51;
const FIRST_CONTROLLER: u32 = 0x0043_b230;
const FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;
const FIXED_STRING_DESTRUCT: u32 = 0x0043_81b0;
const FIXED_STRING_FROM: u32 = 0x0043_8170;
const FIXED_STRING_RELEASE: u32 = 0x0043_81b0;
const FLOAT_HELPER: u32 = 0x0040_4010;
const FLOAT_MAX: u32 = 0x0040_4010;
const FLOAT_NEARLY_EQUAL: u32 = 0x0040_eb10;
const FORMAT: u32 = 0x0040_6d00;
const FORM: u32 = 0x007a_f430;
const FORM_COUNTER_A8: u32 = 0x0040_88c0;
const FORM_HAS_FLAG: u32 = 0x0040_3e60;
const FORM_ID: u32 = 0x0084_e3a0;
const FOUR_FLOAT: u32 = 0x0101_e570;
const FREE: u32 = 0x0040_1030;
const FREE_BLOCK: u32 = 0x0040_1030;
const FREE_SIZED: u32 = 0x00aa_1460;
const FTOL: u32 = 0x00ec_62c0;
const GEOMETRY_COLORS: u32 = 0x004a_8050;
const GEOMETRY_NAME_HOLDER: u32 = 0x0041_3f40;
const GEOMETRY_NORMALS: u32 = 0x004a_8030;
const GEOMETRY_RTTI: u32 = 0x011f_4a20;
const GEOMETRY_STRIP_DATA: u32 = 0x0054_95f0;
const GEOMETRY_TRIANGLE_COUNT: u32 = 0x004a_1ff0;
const GEOMETRY_VERTEX_COUNT: u32 = 0x0045_6650;
const GEOMETRY_VERTICES: u32 = 0x0049_ec60;
const GETTER: u32 = 0x0084_e3a0;
const GET_ROTATION_Z_TO_VECTOR_TRANSPOSE: u32 = 0x00c4_b8a0;
const GET_SEQUENCE: u32 = 0x0047_a520;
const GET_SOUND_HANDLE_BY_NAME: u32 = 0x00ad_7550;
const HALF: u32 = 0x0101_1588;
const HAS_FLAGS: u32 = 0x0040_3e60;
const HEALTH: u32 = 0x10;
const HIT_EFFECT_VTABLE: u32 = 0x0f10_0000;
const HOLDER_ATTACH: u32 = 0x0060_dcdc;
const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
const INTEGER_ADDRESS: u32 = 0x0043_d4d0;
const IS_KIND_OF: u32 = 0x0043_b300;
const IS_KIND_OF_CHILD: u32 = 0x0045_bad0;
const ITEM_FLAG: u32 = 0x0040_3e60;
const LIGHTING_CONFIG: u32 = 0x0110_2000;
const LIGHTING_LOAD_TEXTURE_SET: u32 = 0x00b6_6ad0;
const LIGHTING_PROPERTY_CONSTRUCT: u32 = 0x00bb_4520;
const LIGHTING_QUERY: u32 = 0x0060_f4f4;
const LIGHTING_SET_PARALLAX_SCALE: u32 = 0x009b_d580;
const LIGHTING_SET_TYPE: u32 = 0x005a_8060;
const LIGHTING_VTABLE: u32 = 0x0110_1000;
const LINK_OBJECT: u32 = 0x0110_6000;
const LISTED_DECAL_COUNT: u32 = 0x011d_6a20;
const LIST_ADD: u32 = 0x0052_a9b0;
const LIST_EMPTY: u32 = 0x0069_b080;
const EFFECT_LIST_HEAD: u32 = 0x0040_9140;
const LIST_NODE_HEAD: u32 = 0x0044_ddc0;
const LIST_NODE_IS_EMPTY: u32 = 0x0082_56d0;
const LIST_NODE_ITEM_SLOT: u32 = 0x0068_15c0;
const LIST_NODE_NEXT: u32 = 0x0072_6070;
const LIST_REMOVE_HEAD: u32 = 0x004e_e8a0;
const LOADED_TEXTURE: u32 = 0x0abc_def0;
const LOADER: u32 = 0x00c0_ffee;
const LOAD_FILE: u32 = 0x0044_7080;
const LOCATION: u32 = 0x0067_33e0;
const LOWER_ALPHA: u32 = 0x0106_682c;
const MAGIC_HIT_EFFECT_CONSTRUCTOR: u32 = 0x0081_b700;
const MAGIC_HIT_EFFECT_DESTRUCTOR: u32 = 0x0081_b7b0;
const MAGIC_ITEM_GET_AV_EFFECT: u32 = 0x0040_a300;
const MAGIC_ITEM_IS_LOADED: u32 = 0x0040_b470;
const MAGIC_ITEM_IS_LOADING: u32 = 0x0040_b6b0;
const MARK_CHANGED: u32 = 0x004b_c480;
const MATERIAL_GET_ALPHA: u32 = 0x0059_8040;
const MATERIAL_PROPERTY_CONSTRUCT: u32 = 0x00a7_5650;
const MATERIAL_PROPERTY_TYPE: u32 = 0x004a_f350;
const MATERIAL_SET_SPECULAR: u32 = 0x0065_4700;
const MATRIX: u32 = 0x004a_0c90;
const MATRIX_GET_ROW: u32 = 0x0047_6930;
const MATRIX_INIT: u32 = 0x0068_15c0;
const MATRIX_INVERSE: u32 = 0x004b_45b0;
const MATRIX_MAKE_Z_ROTATION: u32 = 0x004a_0c90;
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
const MATRIX_TRANSFORM_POINT: u32 = 0x004b_4500;
const MATRIX_TRANSFORM_VERTICES: u32 = 0x00a5_82f0;
const MAX_DECAL_COUNT: u32 = 0x0119_c298;
const MEMBER_LIST_AT_4: u32 = 0x0071_7e50;
const MEMORY_ALLOCATE: u32 = 0x00aa_1070;
const MEMORY_COPY: u32 = 0x0040_1460;
const MEMORY_FILL: u32 = 0x0040_3d30;
const MEMORY_FREE: u32 = 0x00aa_10f0;
const MEMORY_MANAGER_GETTER: u32 = 0x0040_1020;
const MESSAGE_TIME: u32 = 0x0101_62c0;
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
const MODEL: u32 = 0x0092_c870;
const MODEL_LOADER: u32 = 0x011c_3b3c;
const MODEL_LOADER_BUILD_KF_LIST: u32 = 0x0044_7330;
const MODEL_LOADER_FIND_MODEL: u32 = 0x0044_72a0;
const MODEL_LOADER_LOAD_FILE: u32 = 0x0044_7080;
const MODEL_LOADER_LOAD_KF: u32 = 0x0044_71c0;
const MODEL_LOADER_QUEUE_ITEM: u32 = 0x0044_4f10;
const MODEL_LOADER_RELEASE_KF: u32 = 0x0044_5370;
const MODEL_LOADER_RELEASE_MODEL: u32 = 0x0044_5300;
const MODEL_MAGIC_HIT_EFFECT_CONSTRUCTOR: u32 = 0x0081_b700;
const MODEL_MAGIC_HIT_EFFECT_DESTRUCTOR: u32 = 0x0081_b7b0;
const MODEL_MODEL_LOADER: u32 = 0x011c_3b3c;
const MODEL_MODEL_ROOT: u32 = 0x0043_b230;
const MODEL_MOD_MANUAL_REF_COUNT: u32 = 0x0043_b410;
const MODEL_PATH_LENGTH: u32 = 0x0048_cee0;
const MODEL_PATH_SLOT: u32 = 0x0f10_0100;
const MODEL_PLAYER: u32 = 0x011d_ea3c;
const MODEL_POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const MODEL_POINTER_DESTRUCT: u32 = 0x0040_c110;
const MODEL_POINTER_GET: u32 = 0x0055_9450;
const MODEL_RELEASE: u32 = 0x0045_a5e0;
const MODEL_ROOT: u32 = 0x0043_b230;
const MODEL_TABLE: u32 = 0x0f10_0000;
const MODEL_THOUSAND: u32 = 0x0101_7b70;
const MODEL_ZERO: u32 = 0x0101_2060;
const MODIFICATION_EFFECT_ITEM_SETTING: u32 = 0x0082_5c00;
const MODIFICATION_ONE: u32 = 0x0101_2070;
const MODIFICATION_PLAYER: u32 = 0x011d_ea3c;
const MODIFICATION_ZERO: u32 = 0x0101_2060;
const MOD_STAT: u32 = 0x004d_5e10;
const NAME_STRING: u32 = 0x0040_8da0;
const NAME_TEXT: u32 = 0x0043_b1b0;
const NEXT_CONTROLLER: u32 = 0x004a_8a90;
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const NI_AV_OBJECT_UPDATE_PROPERTIES: u32 = 0x00a5_a040;
const NI_MATRIX3_INVERSE: u32 = 0x004b_45b0;
const NI_MATRIX3_MAKE_Y_ROTATION: u32 = 0x0043_f850;
const NI_MATRIX3_MULTIPLY: u32 = 0x0043_f8d0;
const NI_NODE_CONSTRUCT: u32 = 0x00a5_ecb0;
const NI_OBJECT_CLONE: u32 = 0x00a5_d2c0;
const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;
const NI_POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const NI_POINTER_DESTRUCT: u32 = 0x0045_cec0;
const NI_POINTER_FROM: u32 = 0x0063_3c90;
const NI_POINTER_GET: u32 = 0x0055_9450;
const NI_POINTER_RELEASE: u32 = 0x0045_cec0;
const NI_TIME_CONTROLLER_START_ANIMATIONS: u32 = 0x00a6_d2d0;
const NI_TRANSFORM_INVERT_NON_UNIFORM: u32 = 0x004b_4880;
const NI_TRANSFORM_MAKE_IDENTITY: u32 = 0x00a8_6bf0;
const NODE_CHILD: u32 = 0x0043_b4a0;
const NODE_CHILD_COUNT: u32 = 0x0043_b480;
const NODE_EMPTY: u32 = 0x0082_56d0;
const NODE_GET_PROPERTY: u32 = 0x00a5_9d30;
const NODE_ITEM: u32 = 0x0063_17a0;
const NODE_LOCAL_ROTATE: u32 = 0x006a_9540;
const NODE_LOCAL_SCALE: u32 = 0x009c_dae0;
const NODE_LOCAL_TRANSLATE: u32 = 0x0043_c490;
const NODE_MEMBER: u32 = 0x0abc_a000;
const NODE_PARENT: u32 = 0x0096_11e0;
const NODE_SET: u32 = 0x0043_fa80;
const NODE_SET_ROTATE: u32 = 0x0043_fa80;
const NODE_SET_SCALE: u32 = 0x0044_0490;
const NODE_SET_TRANSLATE: u32 = 0x0044_0460;
const NODE_SET_WORLD_POINT: u32 = 0x00a5_9c60;
const NODE_SLOT: u32 = 0x0320_0004;
const NODE_UPDATE_PROPERTIES: u32 = 0x00a5_a040;
const NODE_WORLD_ROTATE: u32 = 0x0046_1130;
const NODE_WORLD_SCALE: u32 = 0x008d_01e0;
const NODE_WORLD_TRANSLATE: u32 = 0x0045_bb80;
const NO_LIGHTING_PROPERTY_CONSTRUCT: u32 = 0x00b6_fc90;
const NO_LIGHTING_SET_TEXTURE: u32 = 0x0043_8230;
const GET_EFFECT_OBJECT: u32 = 0x007d_f1d0;
const OCCLUSION_QUERY_DELETE: u32 = 0x004a_4410;
const OCCLUSION_QUERY_RESULT: u32 = 0x00c4_edf0;
const ONE: u32 = 0x0101_2070;
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const ORIGIN_X: u32 = 0x011c_3c08;
const OWNER_SLOT_FLOAT: u32 = 0x00c6_000c;
const OWNER_SLOT_PERMANENT: u32 = 0x00c6_0020;
const OWNER_SLOT_VALUE: u32 = 0x00c6_0008;
const PARENT: u32 = 0x0096_11e0;
const PARENT_REMOVE_DECAL: u32 = 0x004e_e560;
const PARENT_SLOT: u32 = 0x0320_0000;
const PARTICLE_CACHE_OWNER: u32 = 0x011d_ea10;
const PARTICLE_FIRST_PERSON: u32 = 0x0082_0bb0;
const PARTICLE_OBJECTS: u32 = 0x0082_0b50;
const PARTICLE_SET: u32 = 0x0082_0bd0;
const PARTICLE_SET_RADIUS: u32 = 0x0082_0b70;
const PARTICLE_THIRD_PERSON: u32 = 0x0082_0b90;
const PERMANENT_NAME_WORD: u32 = 0x011c_622c;
const PI_FLOAT: u32 = 0x0102_b3c8;
const PLANE_CONSTANT: u32 = 0x0084_d030;
const PLANE_CONSTRUCT: u32 = 0x00a6_9970;
const PLANE_SIDE: u32 = 0x0049_da80;
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_FLAG: u32 = 0x004e_af60;
const PLAYER_GET_BIPED: u32 = 0x0095_0b00;
const PLAYER_NODE: u32 = 0x0095_0bb0;
const POINT2_CONSTRUCT: u32 = 0x0045_2dc0;
const POINT3_ADD: u32 = 0x0043_9e90;
const POINT3_CONSTRUCT: u32 = 0x0041_6870;
const POINT3_CROSS: u32 = 0x004b_3800;
const POINT3_DOT: u32 = 0x004b_6190;
const POINT3_EQUALS: u32 = 0x0043_90c0;
const POINT3_LENGTH: u32 = 0x0045_7990;
const POINT3_SCALE: u32 = 0x0045_bb20;
const POINT3_SUBTRACT: u32 = 0x0043_9ef0;
const POINTER_ASSIGN: u32 = 0x0066_b0d0;
const POINTER_ASSIGN_POINTER: u32 = 0x006e_5cc0;
const POINTER_CONSTRUCTOR: u32 = 0x0063_3c90;
const POINTER_DESTROY: u32 = 0x0045_cec0;
const POINTER_DESTRUCTOR: u32 = 0x0045_cec0;
const POINTER_GET: u32 = 0x0055_9450;
const POINTER_INIT: u32 = 0x0063_3c90;
const POINTER_RELEASE: u32 = 0x0040_c110;
const POINTER_SET: u32 = 0x0066_b0d0;
const POINT_LENGTH: u32 = 0x0045_7990;
const POINT_SET: u32 = 0x0043_d410;
const POINT_SUBTRACT: u32 = 0x0043_9ef0;
const PREPARE_OBJECT: u32 = 0x00b5_7e30;
const PRINT: u32 = 0x005b_5e40;
const PRINT_LINE: u32 = 0x005b_5e40;
const PROCESS_LISTS_ADD_TEMP_EFFECT: u32 = 0x0097_3fd0;
const PROCESS_SELECTIVE_UPDATE: u32 = 0x00c4_b500;
const PROPERTY_LIST_CLEAR: u32 = 0x004a_4650;
const QUERY: u32 = 0x0045_6610;
const QUEUED_FILE_POINTER_ASSIGN: u32 = 0x006f_74f0;
const QUEUE_ATTACH_TEST: u32 = 0x008c_7aa0;
const QUEUE_NODE_ATTACH: u32 = 0x0087_ac00;
const RADIATION_AMOUNT: u32 = 0x0049_5460;
const REAL: u32 = 0x004a_4240;
const RELEASE_MODEL: u32 = 0x0044_5300;
const REMOVE_FROM_PROPERTY_LIGHTS: u32 = 0x00b5_b0e0;
const REMOVE_HAVOK: u32 = 0x0062_bc10;
const ROOT_PARENT_ADD: u32 = 0x0060_bcbc;
const ROTATION_Z_TO_VECTOR: u32 = 0x00c4_b600;
const ROTATION_Z_TO_VECTOR_TRANSPOSE: u32 = 0x00c4_b8a0;
const BOUND_OBJECT_RTTI: u32 = 0x0118_3108;
const RTTI_CAST_FOR_10000: u32 = 0x0118_3998;
const RTTI_CAST_FOR_20000: u32 = 0x0118_3a34;
const RTTI_CAST_FOR_40000_FIRST: u32 = 0x0118_3a1c;
const RTTI_CAST_FOR_40000_SECOND: u32 = 0x0118_3a00;
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const RUNTIME_DELETE: u32 = 0x0040_1030;
const RUNTIME_NEW: u32 = 0x0040_1000;
const SAVED_ACQUIRE_OBJECT: u32 = 0x008d_8520;
const SAVE_LOAD_BYTE_AT_80: u32 = 0x008d_f040;
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const SCENE_NODE: u32 = 0x0abc_0000;
const SCRAP_ALLOCATE: u32 = 0x00aa_54a0;
const SCRAP_DEALLOCATE: u32 = 0x00aa_5610;
const SELF: u32 = 0x0068_15c0;
pub(super) const CATEGORY_BASE: u32 = 0x011d_158c;
pub(super) const FALLOFF_SECOND_FACTOR: u32 = 0x011d_164c;
pub(super) const TARGET_LEVEL_MULTIPLIER: u32 = 0x011d_1704;
pub(super) const FALLOFF_MULTIPLIER: u32 = 0x011d_1764;
pub(super) const FALLOFF_FLOOR: u32 = 0x011d_1938;
pub(super) const CATEGORY_FIRST_LIMIT: u32 = 0x011d_19c0;
pub(super) const FALLOFF_FIRST_FACTOR: u32 = 0x011d_1b68;
pub(super) const CATEGORY_FOURTH_LIMIT: u32 = 0x011d_1b80;
pub(super) const CATEGORY_MULTIPLIER: u32 = 0x011d_1b98;
pub(super) const CATEGORY_SECOND_LIMIT: u32 = 0x011d_1cc4;
pub(super) const CATEGORY_THIRD_LIMIT: u32 = 0x011d_1d0c;
const SETTING_ASSOCIATED_COUNT: u32 = 0x0040_87e0;
const SETTING_BYTE_GETTER: u32 = 0x0040_8d60;
const SETTING_COUNTER_ADJUST: u32 = 0x0040_86e0;
const SETTING_COUNTER_NEGATIVE: u32 = 0x0040_88a0;
const SETTING_COUNTER_POSITIVE: u32 = 0x0040_8880;
const SETTING_HAS_FLAG: u32 = 0x0040_3e60;
const SETTING_REVERSES: u32 = 0x0078_69e0;
const SETTING_UNLOAD: u32 = 0x0040_8730;
const UNLOAD_ASSOCIATED_SETTING: u32 = 0x0040_8910;
const SETTING_VALUE: u32 = 0x0040_3e20;
const SETTING_VALUE_GETTER: u32 = 0x0043_d4d0;
const SET_FLAG: u32 = 0x0047_aa40;
const SET_NAME: u32 = 0x00a5_b950;
const SET_OBJECT_TYPE_RECURSE: u32 = 0x00b5_5360;
const SET_PHASE: u32 = 0x00a3_28b0;
const SET_ROTATE: u32 = 0x0043_fa80;
const SET_SCALE: u32 = 0x0044_0490;
const SET_TRANSLATE: u32 = 0x0044_0460;
const UPDATE_NODE_TRANSFORM: u32 = 0x00a5_9c60;
const SHADER_FILL_TEXTURE: u32 = 0x0050_6390;
const SHADER_FLAG: u32 = 0x0050_7040;
const SHADER_SET_FLAG: u32 = 0x0044_1130;
const FIRST_SHADER_TEXTURE: u32 = 0x0050_6370;
const SECOND_SHADER_TEXTURE: u32 = 0x0050_63b0;
const FIRST_SHADER_PARAMETER: u32 = 0x0056_7470;
const SECOND_SHADER_PARAMETER: u32 = 0x0064_4930;
const THIRD_SHADER_PARAMETER: u32 = 0x008d_01e0;
const SHADOW_SCENE_NODE_GETTER: u32 = 0x0045_0b80;
const SIZED_DELETE: u32 = 0x00aa_1460;
const SKELETON_TEXT: u32 = 0x0101_3458;
const SLOTS: u32 = 0x00f9_0000;
const SLOT_ACTOR_360: u32 = 0x360;
const SLOT_ACTOR_39C: u32 = 0x39c;
const SLOT_ACTOR_3B4: u32 = 0x3b4;
const SLOT_BASE: u32 = 0x0f20_0000;
const SLOT_GET_ACTOR_VALUE: u32 = 0x60;
const SLOT_MODEL_PATH: u32 = 0x14;
const SOUND_HANDLE_DESTRUCT: u32 = 0x0048_3710;
const SOUND_HANDLE_INIT: u32 = 0x0041_a250;
const SOUND_PLAY: u32 = 0x00ad_8830;
const SOUND_SET_OBJECT_TO_FOLLOW: u32 = 0x00ad_8f20;
const SOUND_SET_POSITION: u32 = 0x00ad_8b60;
const SOUND_SET_VOLUME: u32 = 0x00ad_89e0;
const SPECIAL_ANIMS_SEPARATOR_TEXT: u32 = 0x0101_3444;
const SPECIAL_ANIMS_TEXT: u32 = 0x0101_3448;
const START_AGE: u32 = 0x006b_9130;
const START_ANIMATIONS: u32 = 0x00a6_d2d0;
const START_PARTICLE_SHADER: u32 = 0x0050_77c0;
const START_TEXTURE_SHADER: u32 = 0x0050_7b40;
const STAT_AMOUNT: u32 = 0x0040_ebd0;
const STOP_PARTICLE_SHADER: u32 = 0x0050_7810;
const STOP_TEXTURE_SHADER: u32 = 0x0050_7c90;
const STREAM_CONSTRUCT: u32 = 0x0043_cfd0;
const STREAM_DESTRUCT: u32 = 0x0043_d090;
const STREAM_LOAD: u32 = 0x00c3_a8a0;
const STREAM_ROOT: u32 = 0x0043_b200;
const STREAM_ROOT_COUNT: u32 = 0x0043_b1e0;
const STRING_APPEND: u32 = 0x0040_6d50;
const STRING_ARRAY_CLEAR: u32 = 0x0084_54f0;
const STRING_CONSTRUCTOR: u32 = 0x0043_8170;
const STRING_COPY: u32 = 0x0040_6d30;
const STRING_DESTRUCTOR: u32 = 0x0043_81b0;
const STRING_LENGTH: u32 = 0x0048_cee0;
const STRIP_INDICES: u32 = 0x00a7_5f10;
const SUB_BUFFER_CONSTRUCTOR: u32 = 0x0044_dee0;
const SUB_BUFFER_DESTRUCTOR: u32 = 0x0043_5b20;
const TARGET_AS_ACTOR: u32 = 0x0082_2b40;
const TARGET_LINK_A: u32 = 0x0050_d100;
const TARGET_LINK_B: u32 = 0x0045_8b50;
const TASK_QUEUE: u32 = 0x0045_37b0;
const TASK_QUEUE_QUEUE_NODE_ATTACH: u32 = 0x0087_ac00;
const TEST: u32 = 0x008c_7aa0;
const TES_ADD_DEBUG_OBJECT: u32 = 0x0045_8e20;
const TES_CREATE_TEXTURE_IMAGE: u32 = 0x0045_68c0;
const TES_GET_UNUSED_CACHED_PARTICLE_OBJECT: u32 = 0x0045_aba0;
const TES_REMOVE_TEXTURE_IMAGE: u32 = 0x0045_6800;
const TES_SINGLETON: u32 = 0x011d_ea10;
const TEXTURE_EFFECT_DATA: u32 = 0x0050_7830;
const TEXTURE_FETCH: u32 = 0x0060_9090;
const TEXTURE_SET_SHADER_SET: u32 = 0x0059_2cf0;
const TEXTURE_VTABLE: u32 = 0x0110_3000;
const THREAD_SCRAP_HEAP: u32 = 0x00aa_42e0;
const TIME: u32 = 0x0082_5c00;
const TRANSFORM_INIT: u32 = 0x0047_6a80;
const TRANSIENT_NAME_WORD_GETTER: u32 = 0x0068_8460;
const TRI_DATA_CONSTRUCT: u32 = 0x00a7_b630;
const TRI_SHAPE_CONSTRUCT: u32 = 0x00a7_4480;
const TWELVE_FLOAT: u32 = 0x0101_8f7c;
const TWO: u32 = 0x0101_1590;
const TWO_SIDED_PROPERTY_CONSTRUCT: u32 = 0x0049_ec80;
const TWO_SIDED_SET_MODE: u32 = 0x0049_ee30;
const UNCOUNT_PRELOADED: u32 = 0x0040_bed0;
const UPDATE: u32 = 0x00a5_9c60;
const UPDATE_BLOCK: u32 = 0x0043_d410;
const UPDATE_OBJECT_LIGHTING: u32 = 0x00b5_d9f0;
const UPDATE_STEP: u32 = 0x0107_b7f0;
const VALID_DECAL_COUNT: u32 = 0x011c_57ec;
const VALUE_TEST_A: u32 = 0x005d_1260;
const VECTOR_CONSTRUCTOR: u32 = 0x0040_1050;
const WEIGHTED_RANDOM_CONSTRUCT: u32 = 0x0082_2440;
const WEIGHTED_RANDOM_DESTRUCT: u32 = 0x0082_24b0;
const WEIGHTED_RANDOM_PICK: u32 = 0x0082_2650;
const WELD_DISTANCE: u32 = 0x0101_3ea4;
const WORD_18: u32 = 0x0096_11e0;
const WORD_AT_0: u32 = 0x0055_9450;
const WORD_AT_10C: u32 = 0x005a_29b0;
const WORD_AT_18: u32 = 0x0096_11e0;
const WORD_AT_4: u32 = 0x0072_6070;
const WORD_AT_78: u32 = 0x0040_7820;
const WORD_AT_8: u32 = 0x0044_ddc0;
const WORD_AT_C: u32 = 0x0084_e3a0;
const WORD_AT_THIS: u32 = 0x0055_9450;
const WORD_DIFFERS: u32 = 0x0052_aa80;
const WORLD_BOUND: u32 = 0x0043_d450;
const WORLD_POINT_CONSTRUCT: u32 = 0x0043_d410;
const WORLD_TRANSFORM: u32 = 0x0046_1130;
const ZERO: u32 = 0x0101_2060;
const EFFECTS_CALLS: &[u32] = &[
    ALCHEMY_HAS_FLAG,
    CRT_STRRCHR,
    PROCESS_SELECTIVE_UPDATE,
    ROTATION_Z_TO_VECTOR,
    ROTATION_Z_TO_VECTOR_TRANSPOSE,
    NO_LIGHTING_PROPERTY_CONSTRUCT,
    ATTACH_PROPERTY,
    BASE_UPDATE,
    CLONE_3D,
    EFFECT_ITEM_GET_COST,
    MOD_STAT,
    SET_ROTATE,
    0x0040_1000,
    0x0040_1020,
    0x0040_1030,
    0x0040_1050,
    0x0040_1460,
    0x0040_3db0,
    0x0040_3e20,
    0x0040_3e60,
    0x0040_4010,
    0x0040_44d0,
    0x0040_4710,
    0x0040_5e40,
    0x0040_64b0,
    0x0040_6d00,
    0x0040_6d30,
    0x0040_6d50,
    0x0040_7820,
    0x0040_86e0,
    0x0040_8730,
    0x0040_87e0,
    0x0040_8880,
    0x0040_88a0,
    0x0040_88c0,
    0x0040_8910,
    0x0040_89c0,
    0x0040_8a00,
    0x0040_8a20,
    0x0040_8d60,
    0x0040_8da0,
    0x0040_9140,
    0x0040_a300,
    0x0040_a420,
    0x0040_ab30,
    0x0040_ab50,
    0x0040_b470,
    0x0040_b580,
    0x0040_b6b0,
    0x0040_b800,
    0x0040_bed0,
    0x0040_c110,
    0x0040_ebd0,
    0x0041_3f40,
    0x0041_4430,
    0x0041_6870,
    0x0043_8170,
    0x0043_81b0,
    0x0043_8230,
    0x0043_93c0,
    0x0043_93e0,
    0x0043_9e90,
    0x0043_9ef0,
    0x0043_b1b0,
    0x0043_b1e0,
    0x0043_b200,
    0x0043_b230,
    0x0043_b300,
    0x0043_b480,
    0x0043_b4a0,
    0x0043_c490,
    0x0043_cfd0,
    0x0043_d090,
    0x0043_d410,
    0x0043_d450,
    0x0043_d4d0,
    0x0043_f8d0,
    0x0044_0460,
    0x0044_0490,
    0x0044_ddc0,
    0x0045_0b80,
    0x0045_2dc0,
    0x0045_3470,
    0x0045_37b0,
    0x0045_3a70,
    0x0045_6610,
    0x0045_6650,
    0x0045_6800,
    0x0045_68c0,
    0x0045_6fc0,
    0x0045_7990,
    0x0045_8b50,
    0x0045_8e20,
    0x0045_a5e0,
    0x0045_aba0,
    0x0045_bad0,
    0x0045_bb20,
    0x0045_bb80,
    0x0045_cd60,
    0x0045_cec0,
    0x0046_1130,
    0x0047_02f0,
    0x0047_0470,
    0x0047_6930,
    0x0047_6a80,
    0x0047_aa40,
    0x0047_aab0,
    0x0047_c860,
    0x0047_f060,
    0x0047_fd90,
    0x0048_3710,
    0x0048_8d50,
    0x0048_cee0,
    0x0048_fef0,
    0x0049_0f80,
    0x0049_5460,
    0x0049_da80,
    0x0049_ec60,
    0x0049_ed90,
    0x0049_ee30,
    0x004a_1ff0,
    0x004a_4240,
    0x004a_4410,
    0x004a_7bd0,
    0x004a_8030,
    0x004a_8050,
    0x004a_8a90,
    0x004a_d050,
    0x004a_d270,
    0x004a_f350,
    0x004b_4500,
    0x004b_45b0,
    0x004b_4880,
    0x004b_6190,
    0x004e_4470,
    0x004e_af60,
    0x004e_e560,
    0x004e_e8a0,
    0x0050_6370,
    0x0050_6390,
    0x0050_63b0,
    0x0050_7040,
    0x0050_77c0,
    0x0050_7810,
    0x0050_d100,
    0x0052_a9b0,
    0x0052_aa80,
    0x0054_95f0,
    0x0054_97a0,
    0x0055_9450,
    0x0055_b980,
    0x0056_7470,
    0x0059_2cf0,
    0x0059_8040,
    0x005a_29b0,
    0x005a_8060,
    0x005b_5e40,
    0x005f_5f80,
    0x0062_c250,
    0x0063_17a0,
    0x0063_3c90,
    0x0064_4930,
    0x0065_3270,
    0x0065_8930,
    0x0066_b0d0,
    0x0066_fd90,
    0x0067_33e0,
    0x0068_15c0,
    0x0068_27b0,
    0x0068_2810,
    0x0068_2860,
    0x0068_2d10,
    0x0068_3520,
    0x0068_3550,
    0x0068_8460,
    0x0068_8fc0,
    0x0068_9310,
    0x0068_9840,
    0x0068_aa50,
    0x0068_ab60,
    0x0068_abb0,
    0x0068_b050,
    0x0068_b220,
    0x0068_b4c0,
    0x0068_c870,
    0x0068_c8b0,
    0x0068_c8d0,
    0x0068_c9f0,
    0x0068_ca10,
    0x0068_ca90,
    0x0068_d230,
    0x0068_d660,
    0x0068_d820,
    0x0068_e740,
    0x0068_e760,
    0x0068_eb00,
    0x0068_eb30,
    0x0069_b080,
    0x006a_7ad0,
    0x006a_9540,
    0x006b_3eb0,
    0x006b_9130,
    0x006c_61b0,
    0x006c_6200,
    0x006e_5cc0,
    0x0072_6070,
    0x0078_69e0,
    0x007a_f430,
    0x007b_3fa0,
    0x007d_f1d0,
    0x007d_f210,
    0x007e_6580,
    0x0080_4160,
    0x0080_4b60,
    0x0080_4b80,
    0x0080_5760,
    0x0081_5410,
    0x0081_b700,
    0x0081_b7b0,
    0x0082_0b50,
    0x0082_0b70,
    0x0082_0b90,
    0x0082_0bb0,
    0x0082_0bd0,
    0x0082_0bf0,
    0x0082_0c10,
    0x0082_2440,
    0x0082_24b0,
    0x0082_2510,
    0x0082_2530,
    0x0082_2560,
    0x0082_2580,
    0x0082_25b0,
    0x0082_2b40,
    0x0082_56d0,
    0x0082_5c00,
    0x0082_ce70,
    0x0084_54f0,
    0x0084_d030,
    0x0084_e3a0,
    0x0087_7a30,
    0x0087_ac00,
    0x0087_f3d0,
    0x0088_08a0,
    0x0089_d900,
    0x008c_4640,
    0x008c_4850,
    0x008c_4890,
    0x008c_7aa0,
    0x008d_01e0,
    0x008d_8520,
    0x008d_f040,
    0x0092_c870,
    0x0094_db80,
    0x0095_0b00,
    0x0095_0bb0,
    0x0096_11e0,
    0x0096_8730,
    0x0097_3fd0,
    0x009b_d580,
    0x009c_dae0,
    0x00a3_28b0,
    0x00a5_9c60,
    0x00a5_9d00,
    0x00a5_9d30,
    0x00a5_a040,
    0x00a5_ecb0,
    0x00a6_9970,
    0x00a7_5f10,
    0x00aa_13e0,
    0x00ad_7550,
    0x00ad_8570,
    0x00b5_b0e0,
    0x00b5_d9f0,
    0x00ec_43fb,
    0x00ec_62c0,
    0x00ec_7ec0,
];

type Log = Rc<RefCell<Vec<String>>>;
struct Finalizing {
    decal: Ptr<Decal>,
    target: u32,
    parent: u32,
}
struct DebugBox {
    decal: Ptr<Decal>,
    color: u32,
}
struct Fixture {
    effect: Ptr<ActiveEffect>,
    target: u32,
    flags: Rc<Cell<u32>>,
}
struct Init {
    this: u32,
}
fn array(e: &mut Engine, at: u32, words: &[u32]) {
    let buffer = e.mem.alloc(0x40);
    for (i, w) in words.iter().enumerate() {
        e.mem.set_u32(buffer + 4 * i as u32, *w);
    }
    e.mem.set_u32(at + 4, buffer);
    e.mem.set_u32(at + 8, words.len() as u32);
}

fn object(e: &mut Engine, size: u32) -> u32 {
    let o = e.mem.alloc(size.max(0x70));
    e.mem.set_u32(o, HIT_EFFECT_VTABLE);
    o
}

fn init_engine(e: &mut Engine, count: u32) -> (u32, u32) {
    make_engine(e, 0);
    let model = b066_object(e, &[(0xc, NODE_SLOT)]);
    b066_answer(e, MODEL_LOADER_LOAD_FILE, model);
    b066_answer(e, NODE_SLOT, 0);
    b066_answer(e, LIST_COUNT, count);
    let parent = b066_object(e, &[(0xdc, PARENT_SLOT)]);
    quiet_all(
        e,
        &[
            PARENT_SLOT,
            SET_TRANSLATE,
            SET_ROTATE,
            SET_SCALE,
            TEST,
            NI_AV_OBJECT_UPDATE_PROPERTIES,
            NI_TIME_CONTROLLER_START_ANIMATIONS,
            INIT_EMITTER_ARRAY,
            COLLECT,
            EFFECT_ARRAY_SIZE,
            ARRAY_DESTROY,
            FIRST_CONTROLLER,
            CLONING_PROCESS_INIT,
            CLONING_PROCESS_DESTROY,
            TRANSFORM_INIT,
            NI_TRANSFORM_INVERT_NON_UNIFORM,
        ],
    );
    (model, parent)
}

fn b066_answer(e: &mut Engine, addr: u32, eax: u32) {
    e.register_double(addr, move |_, _| Ret {
        eax,
        ..Ret::default()
    });
}

fn make_engine(e: &mut Engine, model: u32) {
    pointers(e);
    quiet_all(e, &CONSTRUCTOR_CALLEES);
    e.map(MODEL_LOADER, 4);
    e.mem.set_u32(MODEL_LOADER, 0x4300);
    e.map(PARTICLE_CACHE_OWNER, 4);
    b066_answer(e, MODEL_LOADER_LOAD_FILE, model);
}

fn quiet_all(e: &mut Engine, addrs: &[u32]) {
    for a in addrs {
        b066_answer(e, *a, 0);
    }
}

fn pointers(e: &mut Engine) {
    e.register_double(POINTER_GET, |e, a| Ret {
        eax: e.mem.u32(a[0]),
        ..Ret::default()
    });
    e.register_double(POINTER_SET, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(POINTER_INIT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(POINTER_ASSIGN_POINTER, |e, a| {
        let value = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], value);
        Ret::default()
    });
    b066_answer(e, POINTER_DESTROY, 0);
}

fn b066_object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x100);
    for (slot, target) in slots {
        e.mem.set_u32(vtable + slot, *target);
    }
    let this = e.mem.alloc(0x100);
    e.mem.set_u32(this, vtable);
    this
}

fn model_with_path(e: &mut Engine, at: u32, path: u32) {
    let vtable = e.mem.alloc(0x20);
    let function = 0x00f0_0000 + (at & 0xffff);
    e.mem.set_u32(vtable + 0x14, function);
    e.mem.set_u32(at, vtable);
    e.register_double(function, move |_, _| path.into_ret());
}

fn setup_world(e: &mut Engine) {
    stub(
        e,
        &[
            0x0068_27b0,
            0x0063_3c90,
            POINTER_SET,
            0x007e_6580,
            0x0045_aba0,
            0x004a_d050,
            0x004a_d270,
            0x0044_0460,
            0x0043_fa80,
            0x0044_0490,
            0x00b5_5360,
            0x00a5_a040,
            0x0043_d410,
            0x00a5_9c60,
            0x0062_b8d0,
            0x0062_ba80,
            0x0097_3fd0,
        ],
    );
    e.map(MODEL_LOADER, 4);
    e.set_global(MODEL_LOADER, 0x0bad_0001u32);
    e.map(0x011d_ea10, 4);
    e.map(0x011c_3c08, 4);
    e.set_global(0x011c_3c08, 0x7f80_0002u32);
    e.register_double(0x0044_7080, |_, _| 0x4700u32.into_ret());
    e.register_double(0x00a5_d2c0, |_, _| 0x4800u32.into_ret());
    e.register_double(LIST_EMPTY, |_, _| 1u32.into_ret());
}

fn stub(e: &mut Engine, addresses: &[u32]) {
    for address in addresses {
        e.register_double(*address, quiet);
    }
}

fn write_points(e: &mut Engine, address: u32, list: &[[f32; 3]]) {
    for (i, point) in list.iter().enumerate() {
        for (k, component) in point.iter().enumerate() {
            e.mem
                .set_f32(address + 12 * i as u32 + 4 * k as u32, *component);
        }
    }
}

fn put_text(e: &mut Engine, text: &str) -> u32 {
    let address = e.mem.alloc(text.len() as u32 + 1);
    e.mem.set_cstr(address, text.as_bytes());
    address
}

fn fixture(e: &mut Engine) -> Fixture {
    for page in [0x0101_2000, 0x0101_6000, 0x011d_e000] {
        e.map(page, 0x1000);
    }
    e.set_global(MODIFICATION_ZERO, 0.0f64);
    e.set_global(MODIFICATION_ONE, 1.0f64);
    e.set_global(MESSAGE_TIME, 2.0f32);
    let effect = Ptr::<ActiveEffect>::new(e.mem.alloc(0x4c));
    table(
        e,
        effect.addr(),
        0x00c0_0000,
        &[
            (0x44, EFFECT_SLOT_COPY_DATA),
            (0x60, EFFECT_SLOT_VALUE),
            (0x64, EFFECT_SLOT_MODIFY),
        ],
    );
    e.register_double(EFFECT_SLOT_VALUE, |e, a| ret(e.mem.u32(a[0] + 0x48)));
    e.register_double(EFFECT_SLOT_MODIFY, |_, _| Ret::default());
    e.register_double(EFFECT_SLOT_COPY_DATA, |_, _| Ret::default());
    let target = e.mem.alloc(0x200);
    table(
        e,
        target,
        0x00c3_0000,
        &[
            (0x22c, ACTOR_SLOT_22C),
            (0x360, ACTOR_SLOT_360),
            (0x39c, ACTOR_SLOT_39C),
            (0x3a4, ACTOR_SLOT_3A4),
            (0x3ac, ACTOR_SLOT_3AC),
        ],
    );
    for slot in [ACTOR_SLOT_39C, ACTOR_SLOT_3A4, ACTOR_SLOT_3AC] {
        returns(e, slot, 0);
    }
    returns(e, ACTOR_SLOT_22C, 0);
    returns(e, ACTOR_SLOT_360, 0);
    table(
        e,
        target + 0xa4,
        0x00c5_0000,
        &[
            (0x8, OWNER_SLOT_VALUE),
            (0xc, OWNER_SLOT_FLOAT),
            (0x20, OWNER_SLOT_PERMANENT),
        ],
    );
    e.set(effect, ActiveEffect::pTarget, target);
    e.set(effect, ActiveEffect::pEffect, 0x00c7_0000);
    e.register_double(EFFECT_TARGET, |e, a| ret(e.mem.u32(a[0] + 0x24)));
    e.register_double(TARGET_AS_ACTOR, |_, a| ret(a[0]));
    e.register_double(EFFECT_CASTER, |e, a| ret(e.mem.u32(a[0] + 0x28)));
    e.register_double(CASTER_AS_ACTOR, |_, a| ret(a[0]));
    returns(e, MODIFICATION_EFFECT_ITEM_SETTING, 0x00c2_0000);
    let flags = Rc::new(Cell::new(0u32));
    let f = flags.clone();
    e.register_double(SETTING_HAS_FLAG, move |_, a| {
        ret(u32::from(f.get() & a[1] != 0))
    });
    returns(e, EFFECT_NOT_PLAIN, 1);
    returns(e, EFFECT_TEST, 0);
    Fixture {
        effect,
        target,
        flags,
    }
}

fn returns(e: &mut Engine, addr: u32, value: u32) {
    e.register_double(addr, move |_, _| ret(value));
}

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn table(e: &mut Engine, object: u32, at: u32, slots: &[(u32, u32)]) {
    let mut words = vec![0u32; 0x200];
    for (offset, target) in slots {
        words[(*offset / 4) as usize] = *target;
    }
    e.put_vtable(at, &words);
    e.mem.set_u32(object, at);
}

fn states(e: &mut Engine, model: (u8, u8), associated: (u8, u8)) -> Ptr {
    b066_rig(e);
    let first = setting(e, 4, 0);
    e.mem.set_u8(first + 0x30, model.0);
    e.mem.set_u8(first + 0x31, model.1);
    e.mem.set_u8(first + 0x32, 1);
    let second = setting(e, 0, 0);
    e.mem.set_u8(second + 0x32, associated.0);
    e.mem.set_u8(second + 0x33, associated.1);
    let a = effect_item(e, first, 1, 0.0);
    let b = effect_item(e, second, 0, 0.0);
    magic_item(e, &[a, b])
}

fn effect_item(e: &mut Engine, setting: u32, level: u32, cost: f32) -> u32 {
    let item = e.mem.alloc(0x24);
    e.mem.set_u32(item + 0x14, setting);
    e.mem.set_u32(item + 0x18, level);
    e.mem.set_f32(item + 0x1c, cost);
    item
}

fn setting(e: &mut Engine, path: u32, flags: u32) -> u32 {
    let setting = e.mem.alloc(0x80);
    e.mem.set_u32(setting + 8, flags);
    e.mem.set_u32(setting + 0x18, MODEL_TABLE);
    e.mem.set_u32(setting + 0x1c, path);
    e.mem.set_u32(setting + 0x20, path + 0x100);
    setting
}

fn b066_rig(e: &mut Engine) {
    e.map(MODEL_LOADER, 4);
    e.set_global(MODEL_LOADER, B066_LOADER);
    e.put_vtable(MODEL_TABLE, &[0, 0, 0, 0, 0, MODEL_PATH_SLOT]);
    e.register_double(MODEL_PATH_SLOT, |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register_double(MODEL_PATH_LENGTH, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(LIST_NODE_IS_EMPTY, |e, a| {
        u32::from(e.mem.u32(a[0]) == 0 && e.mem.u32(a[0] + 4) == 0).into_ret()
    });
    e.register_double(LIST_NODE_ITEM_SLOT, |_, a| a[0].into_ret());
    e.register_double(LIST_NODE_NEXT, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(EFFECT_ITEM_SETTING, |e, a| {
        e.mem.u32(a[0] + 0x14).into_ret()
    });
    e.register_double(GETTER, |e, a| e.mem.u32(a[0] + 0x18).into_ret());
    e.register_double(EFFECT_ITEM_GET_COST, |e, a| Ret {
        st0: f64::from(e.mem.f32(a[0] + 0x1c)),
        ..Ret::default()
    });
    e.register_double(FTOL, |_, a| {
        (f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32) as i32).into_ret()
    });
    e.register_double(EFFECT_ITEM_SKIPPED, |e, a| {
        u32::from(e.mem.u8(a[0] + 0x20)).into_ret()
    });
    e.register_double(EFFECT_SETTING_QUALIFIES, |_, a| {
        u32::from(a[0] != 0).into_ret()
    });
    e.register_double(EFFECT_SETTING_IS_EFFECT_LOADED, loaded_byte);
    e.register_double(EFFECT_SETTING_IS_EFFECT_QUEUED, queued_byte);
    e.register_double(SETTING_COUNTER_POSITIVE, associated_loaded_byte);
    e.register_double(SETTING_COUNTER_NEGATIVE, associated_queued_byte);
    e.register_double(EFFECT_SETTING_ASSOCIATED_FORM, |e, a| {
        e.mem.u32(a[0] + 0x60).into_ret()
    });
    e.register_double(FORM_HAS_FLAG, |e, a| {
        u32::from(e.mem.u32(a[0] + 8) & a[1] != 0).into_ret()
    });
    e.register_double(RT_DYNAMIC_CAST, |_, a| a[0].into_ret());
    for f in [
        MODEL_LOADER_RELEASE_MODEL,
        MODEL_LOADER_RELEASE_KF,
        UNLOAD_ASSOCIATED_SETTING,
        SETTING_UNLOAD,
        UNCOUNT_PRELOADED,
        FILENAME_LIST_CLEAR,
        FILENAME_LIST_DESTROY,
    ] {
        answer(e, f, 0);
    }
}

fn associated_queued_byte(e: &mut Engine, a: &[u32]) -> Ret {
    u32::from(e.mem.u8(a[0] + 0x33)).into_ret()
}

fn associated_loaded_byte(e: &mut Engine, a: &[u32]) -> Ret {
    u32::from(e.mem.u8(a[0] + 0x32)).into_ret()
}

fn queued_byte(e: &mut Engine, a: &[u32]) -> Ret {
    u32::from(e.mem.u8(a[0] + 0x31)).into_ret()
}

fn loaded_byte(e: &mut Engine, a: &[u32]) -> Ret {
    u32::from(e.mem.u8(a[0] + 0x30)).into_ret()
}

fn answer(e: &mut Engine, addr: u32, eax: u32) {
    e.register_double(addr, move |_, _| Ret {
        eax,
        ..Ret::default()
    });
}

pub(super) fn magic_item(e: &mut Engine, items: &[u32]) -> Ptr {
    let this = e.mem.alloc(0x20);
    let mut node = this + 0x10;
    for (i, item) in items.iter().enumerate() {
        e.mem.set_u32(node, *item);
        let next = if i + 1 < items.len() {
            e.mem.alloc(8)
        } else {
            0
        };
        e.mem.set_u32(node + 4, next);
        node = next;
    }
    Ptr::new(this)
}

fn float(st0: f64) -> Ret {
    Ret {
        st0,
        ..Ret::default()
    }
}

fn points(e: &Engine, address: u32, count: u32) -> Vec<[f32; 3]> {
    (0..count)
        .map(|i| {
            [
                e.mem.f32(address + 12 * i),
                e.mem.f32(address + 12 * i + 4),
                e.mem.f32(address + 12 * i + 8),
            ]
        })
        .collect()
}

fn noops(e: &mut Engine, addresses: &[u32]) {
    for address in addresses {
        e.register_double(*address, |_, _| Ret::default());
    }
}

fn with_vtable(e: &mut Engine, size: u32, slots: &[u32]) -> u32 {
    let object = e.mem.alloc(size);
    let vtable = e.mem.alloc(0x400);
    for slot in slots {
        e.mem.set_u32(vtable + slot, SLOTS + slot);
    }
    e.mem.set_u32(object, vtable);
    object
}

fn debug_box_scene(e: &mut Engine) -> DebugBox {
    decal_engine(e);
    e.map(0x0110_7000, 0x1000);
    e.map(0x011d_e000, 0x1000);
    returns_this(
        e,
        &[
            ALPHA_PROPERTY_CONSTRUCT,
            NO_LIGHTING_PROPERTY_CONSTRUCT,
            FIXED_STRING_CONSTRUCT,
        ],
    );
    noops(
        e,
        &[
            ALPHA_SET_BLENDING,
            SHADER_SET_FLAG,
            ATTACH_PROPERTY,
            PREPARE_OBJECT,
            NODE_SET_TRANSLATE,
            NODE_SET_ROTATE,
            NODE_SET_SCALE,
            PROPERTY_LIST_CLEAR,
            REMOVE_HAVOK,
            SET_NAME,
            FIXED_STRING_RELEASE,
            STREAM_CONSTRUCT,
            STREAM_DESTRUCT,
            TES_ADD_DEBUG_OBJECT,
            WORLD_POINT_CONSTRUCT,
            NODE_SET_WORLD_POINT,
            ROOT_PARENT_ADD,
            HOLDER_ATTACH,
        ],
    );
    e.register_double(STREAM_LOAD, |_, _| value(1));
    e.register_double(STREAM_ROOT_COUNT, |_, _| value(1));
    e.register_double(STREAM_ROOT, |_, _| value(BOX_STREAM_ROOT));
    e.register_double(DEEP_COPY, |e, a| {
        e.mem.set_u32(a[1], BOX_COPY_ROOT);
        value(a[1])
    });
    e.register_double(FLOAT_NEARLY_EQUAL, |_, a| {
        value(((f32::from_bits(a[0]) - f32::from_bits(a[1])).abs() <= f32::from_bits(a[2])) as u32)
    });
    e.register_double(POINT3_EQUALS, |e, a| {
        value((0..3).all(|i| e.mem.f32(a[0] + 4 * i) == e.mem.f32(a[1] + 4 * i)) as u32)
    });
    e.register_double(GEOMETRY_VERTICES, |e, a| value(e.mem.u32(a[0] + 0xe0)));
    e.register_double(GEOMETRY_COLORS, |e, a| value(e.mem.u32(a[0] + 0xe8)));
    e.register_double(GEOMETRY_VERTEX_COUNT, |e, a| {
        value(e.mem.u16(a[0] + 0xec) as u32)
    });
    e.register_double(NODE_LOCAL_TRANSLATE, |_, a| value(a[0] + 0x58));
    e.register_double(
        NODE_LOCAL_SCALE,
        |e, a| float(e.mem.f32(a[0] + 0x98) as f64),
    );
    e.register_double(DEBUG_HOLDER_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], BOX_VTABLE);
        value(a[0])
    });
    e.put_vtable(BOX_VTABLE, &[0u32; 60]);
    e.mem.set_u32(BOX_VTABLE + 0xdc, HOLDER_ATTACH);
    e.mem.set_u32(BOX_VTABLE + 0x9c, BOX_SHAPE_LOOKUP);
    e.mem.set_u32(BOX_VTABLE + 0xbc, ROOT_PARENT_ADD);

    let shape = e.mem.alloc(0x100);
    let vertices = e.mem.alloc(24);
    write_points(e, vertices, &[[1.0, 2.0, 3.0], [-1.0, -2.0, -3.0]]);
    let colors = e.mem.alloc(32);
    e.mem.set_u32(shape + 0xe0, vertices);
    e.mem.set_u32(shape + 0xe8, colors);
    e.mem.set_u16(shape + 0xec, 2);
    e.register_double(BOX_SHAPE_LOOKUP, move |_, _| value(shape));
    e.mem.set_u32(BOX_COPY_ROOT, BOX_VTABLE);
    let root_parent = e.mem.alloc(0x40);
    e.mem.set_u32(root_parent, BOX_VTABLE);
    e.mem.set_u32(BOX_COPY_ROOT + 0x18, root_parent);
    let tes = e.mem.alloc(0x40);
    e.set_global(TES_SINGLETON, tes);

    let target_parent = e.mem.alloc(0x40);
    e.mem.set_u32(target_parent, BOX_VTABLE);
    let target = e.mem.alloc(0x100);
    e.mem.set_u32(target + 0x18, target_parent);
    e.mem.set_f32(target + 0x98, 0.5);
    write_identity(e, target + 0x34);
    write_identity(e, target + 0x68);

    let decal = new_decal(e);
    e.set(decal, Decal::fWidth, 2.0);
    e.set(decal, Decal::fHeight, 3.0);
    e.set(decal, Decal::fDepth, 4.0);
    e.set(decal, Decal::spTargetNode, Ptr::new(target));
    write_points(e, decal.addr() + 0x34, &[[5.0, 6.0, 7.0]]);
    write_points(e, decal.addr() + 0x4c, &[[8.0, 9.0, 10.0]]);
    let color = e.mem.alloc(16);
    for (i, v) in [0.25f32, 0.5, 0.75, 1.0].iter().enumerate() {
        e.mem.set_f32(color + 4 * i as u32, *v);
    }

    DebugBox { decal, color }
}

fn write_identity(e: &mut Engine, address: u32) {
    let identity = [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    for (i, v) in identity.iter().enumerate() {
        e.mem.set_f32(address + 4 * i as u32, *v);
    }
}

fn new_decal(e: &mut Engine) -> Ptr<Decal> {
    e.new_object::<Decal>()
}

fn value(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn returns_this(e: &mut Engine, addresses: &[u32]) {
    for address in addresses {
        e.register_double(*address, |_, a| value(a[0]));
    }
}

fn decal_engine(e: &mut Engine) {
    for page in [
        0x010a_2000u32,
        0x0101_1000,
        0x0101_2000,
        0x0101_3000,
        0x0101_7000,
        0x0101_8000,
        0x0102_3000,
        0x0103_1000,
        0x0106_9000,
        0x0119_c000,
        0x011c_3000,
        0x011c_5000,
        0x011c_6000,
        0x011c_7000,
        0x011d_6000,
        0x011d_e000,
        0x011e_0000,
        0x011f_4000,
        0x011f_9000,
    ] {
        e.map(page, 0x1000);
    }
    e.set_global(HALF, 0.5f64);
    e.set_global(TWO, 2.0f64);
    e.set_global(ZERO, 0.0f64);
    e.set_global(ONE, 1.0f64);
    e.set_global(CLIP_PARAMETER_TOLERANCE, 1.0001f64);
    e.set_global(DEGREES_TO_RADIANS, std::f64::consts::PI / 180.0);
    e.set_global(CLIP_ANGLE_FLOOR, 0.01f64);
    e.set_global(WELD_DISTANCE, 0.01f32);
    e.set_global(DEBUG_PLANE_TOLERANCE, 0.001f32);
    e.set_global(DEBUG_BOX_LIFETIME, 30.0f32);
    e.set_global(CLIP_ANGLE_LIMIT, 0.5f32);

    e.register_double(NI_POINTER_GET, |e, a| value(e.mem.u32(a[0])));
    for address in [
        NI_POINTER_ASSIGN,
        NI_POINTER_CONSTRUCT,
        QUEUED_FILE_POINTER_ASSIGN,
    ] {
        e.register_double(address, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            value(a[0])
        });
    }
    noops(e, &[NI_POINTER_RELEASE, VECTOR_CONSTRUCTOR]);
    returns_this(e, &[EMPTY_CONSTRUCTOR]);
    e.register_double(POINT3_CONSTRUCT, |e, a| {
        for i in 0..3 {
            e.mem.set_u32(a[0] + 4 * i, a[1 + i as usize]);
        }
        value(a[0])
    });
    e.register_double(COLOR4_CONSTRUCT, |e, a| {
        for i in 0..4 {
            e.mem.set_u32(a[0] + 4 * i, a[1 + i as usize]);
        }
        value(a[0])
    });
    e.register_double(POINT2_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u32(a[0] + 4, a[2]);
        value(a[0])
    });
    e.register_double(PLANE_CONSTRUCT, |e, a| {
        for i in 0..3 {
            let word = e.mem.u32(a[1] + 4 * i);
            e.mem.set_u32(a[0] + 4 * i, word);
        }
        e.mem.set_u32(a[0] + 12, a[2]);
        value(a[0])
    });
    e.register_double(POINT3_SUBTRACT, |e, a| {
        for i in 0..3 {
            let v = e.mem.f32(a[0] + 4 * i) - e.mem.f32(a[2] + 4 * i);
            e.mem.set_f32(a[1] + 4 * i, v);
        }
        value(a[1])
    });
    e.register_double(POINT3_ADD, |e, a| {
        for i in 0..3 {
            let v = e.mem.f32(a[0] + 4 * i) + e.mem.f32(a[2] + 4 * i);
            e.mem.set_f32(a[1] + 4 * i, v);
        }
        value(a[1])
    });
    e.register_double(POINT3_SCALE, |e, a| {
        for i in 0..3 {
            let v = e.mem.f32(a[0] + 4 * i) * f32::from_bits(a[2]);
            e.mem.set_f32(a[1] + 4 * i, v);
        }
        value(a[1])
    });
    e.register_double(POINT3_CROSS, |e, a| {
        let p: Vec<f32> = (0..3).map(|i| e.mem.f32(a[0] + 4 * i)).collect();
        let q: Vec<f32> = (0..3).map(|i| e.mem.f32(a[2] + 4 * i)).collect();
        e.mem.set_f32(a[1], p[1] * q[2] - p[2] * q[1]);
        e.mem.set_f32(a[1] + 4, p[2] * q[0] - p[0] * q[2]);
        e.mem.set_f32(a[1] + 8, p[0] * q[1] - p[1] * q[0]);
        value(a[1])
    });
    e.register_double(POINT3_DOT, |e, a| {
        let sum: f32 = (0..3)
            .map(|i| e.mem.f32(a[0] + 4 * i) * e.mem.f32(a[1] + 4 * i))
            .sum();
        float(sum as f64)
    });
    e.register_double(POINT3_LENGTH, |e, a| {
        let sum: f32 = (0..3)
            .map(|i| e.mem.f32(a[0] + 4 * i) * e.mem.f32(a[0] + 4 * i))
            .sum();
        float((sum as f64).sqrt())
    });
    e.register_double(PLANE_SIDE, |e, a| {
        let distance: f32 = (0..3)
            .map(|i| e.mem.f32(a[0] + 4 * i) * e.mem.f32(a[1] + 4 * i))
            .sum::<f32>()
            - e.mem.f32(a[0] + 12);
        value(if distance < 0.0 {
            2
        } else if distance > 0.0 {
            1
        } else {
            0
        })
    });
    e.register_double(PLANE_CONSTANT, |e, a| float(e.mem.f32(a[0] + 12) as f64));

    e.register_double(MATRIX_INVERSE, |e, a| {
        for i in 0..9 {
            let word = e.mem.u32(a[0] + 4 * i);
            e.mem.set_u32(a[1] + 4 * i, word);
        }
        value(a[1])
    });
    e.register_double(MATRIX_TRANSFORM_POINT, |e, a| {
        let m = matrix_of(e, a[0]);
        let v = [e.mem.f32(a[2]), e.mem.f32(a[2] + 4), e.mem.f32(a[2] + 8)];
        let r = multiply_vector(&m, v);
        for (i, x) in r.iter().enumerate() {
            e.mem.set_f32(a[1] + 4 * i as u32, *x);
        }
        value(a[1])
    });
    e.register_double(MATRIX_TRANSFORM_VERTICES, |e, a| {
        let m = matrix_of(e, a[0]);
        let t = [e.mem.f32(a[1]), e.mem.f32(a[1] + 4), e.mem.f32(a[1] + 8)];
        for n in 0..a[2] {
            let v = [
                e.mem.f32(a[3] + 12 * n),
                e.mem.f32(a[3] + 12 * n + 4),
                e.mem.f32(a[3] + 12 * n + 8),
            ];
            let r = multiply_vector(&m, v);
            for k in 0..3 {
                e.mem.set_f32(a[4] + 12 * n + 4 * k as u32, r[k] + t[k]);
            }
        }
        Ret::default()
    });
    e.register_double(MATRIX_MAKE_Z_ROTATION, |e, a| {
        let angle = f32::from_bits(a[1]);
        let (s, c) = angle.sin_cos();
        for (i, v) in [c, s, 0.0, -s, c, 0.0, 0.0, 0.0, 1.0].iter().enumerate() {
            e.mem.set_f32(a[0] + 4 * i as u32, *v);
        }
        Ret::default()
    });
    e.register_double(MATRIX_MULTIPLY, |e, a| {
        let m = matrix_of(e, a[0]);
        let n = matrix_of(e, a[2]);
        let mut r = [0.0f32; 9];
        for row in 0..3 {
            for col in 0..3 {
                r[row * 3 + col] =
                    m[row * 3 + 2] * n[6 + col] + m[row * 3 + 1] * n[3 + col] + m[row * 3] * n[col];
            }
        }
        for (i, v) in r.iter().enumerate() {
            e.mem.set_f32(a[1] + 4 * i as u32, *v);
        }
        value(a[1])
    });
    e.register_double(MATRIX_GET_ROW, |e, a| {
        for k in 0..3 {
            let word = e.mem.u32(a[0] + 12 * a[1] + 4 * k);
            e.mem.set_u32(a[2] + 4 * k, word);
        }
        Ret::default()
    });
    e.register_double(ROTATION_Z_TO_VECTOR, |e, a| {
        write_identity(e, a[0]);
        Ret::default()
    });
    e.register_double(ROTATION_Z_TO_VECTOR_TRANSPOSE, |e, a| {
        write_identity(e, a[0]);
        Ret::default()
    });

    e.register_double(NODE_LOCAL_ROTATE, |_, a| value(a[0] + 0x34));
    e.register_double(NODE_WORLD_ROTATE, |_, a| value(a[0] + 0x68));
    e.register_double(NODE_WORLD_TRANSLATE, |_, a| value(a[0] + 0x8c));
    e.register_double(
        NODE_WORLD_SCALE,
        |e, a| float(e.mem.f32(a[0] + 0x98) as f64),
    );
    e.register_double(NODE_PARENT, |e, a| value(e.mem.u32(a[0] + 0x18)));

    e.register_double(MEMORY_MANAGER_GETTER, |_, _| value(0x011f_6238));
    e.register_double(THREAD_SCRAP_HEAP, |_, _| value(0x5000_0000));
    e.register_double(SCRAP_ALLOCATE, |e, a| value(e.mem.alloc(a[1])));
    e.register_double(SCRAP_DEALLOCATE, |e, a| {
        e.mem.free(a[1]);
        Ret::default()
    });
    for address in [OPERATOR_NEW, RUNTIME_NEW, MEMORY_ALLOCATE] {
        e.register_double(address, |e, a| value(e.mem.alloc(a[0])));
    }
    for address in [MEMORY_FREE, RUNTIME_DELETE] {
        e.register_double(address, |e, a| {
            e.mem.free(a[0]);
            Ret::default()
        });
    }
    e.register_double(MEMORY_COPY, |e, a| {
        for i in 0..a[2] {
            let byte = e.mem.u8(a[1] + i);
            e.mem.set_u8(a[0] + i, byte);
        }
        value(a[0])
    });
    e.register_double(MEMORY_FILL, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1] as u8);
        }
        value(a[0])
    });

    e.register_double(ARRAY_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0] + 4, 0);
        e.mem.set_u32(a[0] + 8, 0);
        e.mem.set_u32(a[0] + 12, 0);
        value(a[0])
    });
    e.register_double(ARRAY_SIZE, |e, a| value(e.mem.u32(a[0] + 8)));
    e.register_double(ARRAY_ELEMENT, |e, a| value(e.mem.u32(a[0] + 4) + 4 * a[1]));
    e.register_double(ARRAY_APPEND, |e, a| {
        let size = e.mem.u32(a[0] + 8);
        let capacity = e.mem.u32(a[0] + 12);
        let mut buffer = e.mem.u32(a[0] + 4);
        if buffer == 0 || size >= capacity {
            let new_capacity = (capacity * 2).max(8);
            let new_buffer = e.mem.alloc(4 * new_capacity);
            for i in 0..size {
                let word = e.mem.u32(buffer + 4 * i);
                e.mem.set_u32(new_buffer + 4 * i, word);
            }
            if buffer != 0 {
                e.mem.free(buffer);
            }
            buffer = new_buffer;
            e.mem.set_u32(a[0] + 4, buffer);
            e.mem.set_u32(a[0] + 12, new_capacity);
        }
        let item = e.mem.u32(a[1]);
        e.mem.set_u32(buffer + 4 * size, item);
        e.mem.set_u32(a[0] + 8, size + 1);
        value(size)
    });
    e.register_double(ARRAY_CLEAR, |e, a| {
        e.mem.set_u32(a[0] + 8, 0);
        if a[1] != 0 {
            let buffer = e.mem.u32(a[0] + 4);
            if buffer != 0 {
                e.mem.free(buffer);
            }
            e.mem.set_u32(a[0] + 4, 0);
            e.mem.set_u32(a[0] + 12, 0);
        }
        Ret::default()
    });
    e.register_double(DECAL_VERTEX_DELETE, |e, a| {
        if a[1] & 1 != 0 {
            e.mem.free(a[0]);
        }
        Ret::default()
    });
    returns_this(e, &[DECAL_VERTEX_CONSTRUCT]);

    e.register_double(SETTING_BYTE_GETTER, |_, a| value(a[0] + 4));
    noops(e, &[PRINT_LINE]);
}

fn matrix_of(e: &Engine, address: u32) -> [f32; 9] {
    let mut m = [0.0; 9];
    for (i, v) in m.iter_mut().enumerate() {
        *v = e.mem.f32(address + 4 * i as u32);
    }
    m
}

fn multiply_vector(m: &[f32; 9], v: [f32; 3]) -> [f32; 3] {
    [
        m[2] * v[2] + m[1] * v[1] + m[0] * v[0],
        m[5] * v[2] + m[4] * v[1] + m[3] * v[0],
        m[8] * v[2] + m[7] * v[1] + m[6] * v[0],
    ]
}

fn finalize_scene(e: &mut Engine) -> Finalizing {
    decal_engine(e);
    for page in [
        0x0110_1000u32,
        0x0110_2000,
        0x0110_3000,
        0x0110_4000,
        0x0110_5000,
        0x0110_6000,
    ] {
        e.map(page, 0x1000);
    }
    returns_this(
        e,
        &[
            MATERIAL_PROPERTY_CONSTRUCT,
            ALPHA_PROPERTY_CONSTRUCT,
            TWO_SIDED_PROPERTY_CONSTRUCT,
            NO_LIGHTING_PROPERTY_CONSTRUCT,
        ],
    );
    noops(
        e,
        &[
            MATERIAL_SET_SPECULAR,
            ALPHA_SET_BLENDING,
            ALPHA_SET_TESTING,
            ALPHA_SET_TEST_FUNCTION,
            ALPHA_SET_THRESHOLD,
            TWO_SIDED_SET_MODE,
            LIGHTING_SET_TYPE,
            SHADER_SET_FLAG,
            LIGHTING_LOAD_TEXTURE_SET,
            LIGHTING_SET_PARALLAX_SCALE,
            NO_LIGHTING_SET_TEXTURE,
            ATTACH_PROPERTY,
            PREPARE_OBJECT,
            SET_NAME,
            REMOVE_HAVOK,
            SET_OBJECT_TYPE_RECURSE,
            ADD_TEMP_EFFECT,
            LIST_ADD,
            LIST_REMOVE_HEAD,
            NODE_SET_TRANSLATE,
            NODE_SET_ROTATE,
            NODE_SET_SCALE,
            NODE_UPDATE_PROPERTIES,
            WORLD_POINT_CONSTRUCT,
            NODE_SET_WORLD_POINT,
            UPDATE_OBJECT_LIGHTING,
            DECAL_NODE_MEMBER_ADD,
            DECAL_NODE_ADD,
        ],
    );
    e.register_double(LIGHTING_PROPERTY_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], LIGHTING_VTABLE);
        value(a[0])
    });
    e.put_vtable(LIGHTING_VTABLE, &[0u32; 62]);
    e.mem.set_u32(LIGHTING_VTABLE + 0xf4, LIGHTING_QUERY);

    e.register_double(LIGHTING_QUERY, |e, a| {
        value(e.mem.u32(LIGHTING_CONFIG + 4 * a[1]))
    });
    e.mem.set_u32(LIGHTING_CONFIG + 4, 1);
    e.mem.set_u32(LIGHTING_CONFIG + 12, 1);
    e.register_double(TEXTURE_SET_SHADER_SET, |_, _| value(0x0abc_0abc));

    e.put_vtable(TEXTURE_VTABLE, &[0u32; 37]);
    e.mem.set_u32(TEXTURE_VTABLE + 0x90, TEXTURE_FETCH);
    e.register_double(TEXTURE_FETCH, |e, a| {
        e.mem.set_u32(a[2], LOADED_TEXTURE);
        Ret::default()
    });
    e.register_double(TARGET_LINK_A, |_, a| value(a[0]));
    e.register_double(TARGET_LINK_B, |_, _| value(LINK_OBJECT));
    e.mem.set_u16(LINK_OBJECT + 0x18, 1);
    e.register_double(TRANSIENT_NAME_WORD_GETTER, |_, _| value(0x1111));
    e.set_global(PERMANENT_NAME_WORD, 0x2222u32);
    e.register_double(NODE_LOCAL_TRANSLATE, |_, a| value(a[0] + 0x58));
    e.register_double(
        NODE_LOCAL_SCALE,
        |e, a| float(e.mem.f32(a[0] + 0x98) as f64),
    );

    e.register_double(NODE_CHILD_COUNT, |e, a| value(e.mem.u32(a[0] + 0x100)));
    e.register_double(NODE_CHILD, |e, a| {
        let children = e.mem.u32(a[0] + 0x104);
        value(e.mem.u32(children + 4 * a[1]))
    });
    e.register_double(IS_KIND_OF_CHILD, |e, a| {
        value((a[0] == DECAL_NODE_RTTI && e.mem.u32(a[1] + 0x10) == 0xdeca) as u32)
    });
    e.put_vtable(DECAL_NODE_VTABLE, &[0u32; 66]);
    e.mem.set_u32(DECAL_NODE_VTABLE + 0x104, DECAL_NODE_ADD);
    e.register_double(DECAL_NODE_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], DECAL_NODE_VTABLE);
        e.mem.set_u32(a[0] + 0xac, NODE_MEMBER);
        value(a[0])
    });
    e.register_double(SHADOW_SCENE_NODE_GETTER, |_, _| value(SCENE_NODE));
    e.register_double(GEOMETRY_COLORS, |e, a| value(e.mem.u32(a[0] + 0xe8)));
    e.register_double(GEOMETRY_VERTEX_COUNT, |e, a| {
        value(e.mem.u16(a[0] + 0xec) as u32)
    });

    let parent = e.mem.alloc(0x120);
    let target = e.mem.alloc(0x100);
    e.mem.set_u32(target + 0x18, parent);
    e.mem.set_f32(target + 0x98, 2.0);
    let shape = e.mem.alloc(0x100);
    let colors = e.mem.alloc(32);
    e.mem.set_u32(shape + 0xe8, colors);
    e.mem.set_u16(shape + 0xec, 2);
    let texture_set = e.mem.alloc(0x80);
    e.mem.set_u32(texture_set + 0x30, TEXTURE_VTABLE);

    let decal = new_decal(e);
    e.mem.set_u32(decal.addr(), DECAL_VTABLE);
    e.put_vtable(DECAL_VTABLE, &[0u32; 39]);
    e.mem.set_u32(DECAL_VTABLE + 0x98, 0x0068_acc0);
    e.set(decal, Decal::sp3D, Ptr::new(shape));
    e.set(decal, Decal::spTargetNode, Ptr::new(target));
    e.set(decal, Decal::pTextureSet, Ptr::new(texture_set));
    e.set(decal, Decal::fSpecular, 0.5);
    e.set(decal, Decal::fParallaxOcclusionScale, 0.25);
    e.set(decal, Decal::ucParallaxOcclusionMaxPasses, 7);
    e.set_global(MAX_DECAL_COUNT, 3i32);
    e.set_global(LISTED_DECAL_COUNT, 0i32);

    Finalizing {
        decal,
        target,
        parent,
    }
}

fn destructor_engine(e: &mut Engine) {
    decal_engine(e);
    noops(
        e,
        &[BASE_DESTRUCT, REMOVE_FROM_PROPERTY_LIGHTS, SIZED_DELETE],
    );
}

fn outputs(e: &mut Engine) -> u32 {
    e.mem.alloc(0x20)
}

fn init_world(e: &mut Engine, target_answer: u32, model: u32, sequence: u32) -> Init {
    pointer_engine(e);
    for page in [
        0x0101_2000,
        0x0101_7000,
        0x011d_e000,
        0x011f_3000,
        0x011f_6000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f64(MODEL_THOUSAND, 1000.0);
    e.mem.set_f64(MODEL_ZERO, 0.0);
    let target_vtable = e.mem.alloc(0x1d4);
    e.mem.set_u32(target_vtable + 0x1d0, 0x71d0);
    e.register_double(0x71d0, move |_, _| target_answer.into_ret());
    let target = e.mem.alloc(8);
    e.mem.set_u32(target, target_vtable);
    let vtable = e.mem.alloc(0xd0);
    e.mem.set_u32(vtable + 0xcc, 0x70cc);
    e.register_double(0x70cc, |_, _| Ret::default());
    let this = e.mem.alloc(0x3c);
    e.mem.set_u32(this, vtable);
    e.mem.set_u32(this + 0x1c, target);
    let name = e.mem.alloc(4);
    e.mem.set_u8(name, b'm');
    e.mem.set_u32(this + 0x2c, name);
    let clone = e.mem.alloc(0x20);
    e.register_double(LOAD_FILE, move |_, _| model.into_ret());
    e.register_double(CLONE_3D, move |_, _| clone.into_ret());
    e.register_double(MODEL_MODEL_ROOT, |_, a| (a[0] + 1).into_ret());
    e.register_double(CONTROLLER_MANAGER, |_, a| (a[1] + 0x100).into_ret());
    e.register_double(STRING_CONSTRUCTOR, |_, a| a[0].into_ret());
    e.register_double(STRING_DESTRUCTOR, |_, _| Ret::default());
    e.register_double(GET_SEQUENCE, move |_, _| sequence.into_ret());
    e.register_double(PROCESS_SELECTIVE_UPDATE, |_, _| Ret::default());
    e.register_double(TIME, |_, _| 2500u32.into_ret());
    e.register_double(UPDATE_BLOCK, |_, _| Ret::default());
    e.register_double(UPDATE, |_, _| Ret::default());
    e.register_double(DEACTIVATE_ALL, |_, _| Ret::default());
    e.register_double(ACTIVATE_SEQUENCE, |_, _| Ret::default());
    e.register_double(SET_FLAG, |_, _| Ret::default());
    e.register_double(SET_PHASE, |_, _| Ret::default());
    Init { this }
}

fn pointer_engine(e: &mut Engine) {
    e.register_double(POINTER_CONSTRUCTOR, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(MODEL_POINTER_GET, |e, a| e.mem.u32(a[0]).into_ret());
    e.register_double(WORD_18, |e, a| e.mem.u32(a[0] + 0x18).into_ret());
    for address in [
        MODEL_MAGIC_HIT_EFFECT_CONSTRUCTOR,
        MODEL_MAGIC_HIT_EFFECT_DESTRUCTOR,
        POINTER_DESTRUCTOR,
        SUB_BUFFER_CONSTRUCTOR,
        SUB_BUFFER_DESTRUCTOR,
        RELEASE_MODEL,
        FREE,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    e.map(0x011c_3000, 0x1000);
    e.mem.set_u32(MODEL_MODEL_LOADER, 0x3b3c);
}

fn link(e: &mut Engine, list: u32, items: &[u32]) -> Vec<u32> {
    let nodes: Vec<u32> = items.iter().map(|_| e.mem.alloc(0xc)).collect();
    for (i, node) in nodes.iter().enumerate() {
        e.mem.set_u32(node + 8, items[i]);
        let next = nodes.get(i + 1).copied().unwrap_or(0);
        let previous = if i == 0 { 0 } else { nodes[i - 1] };
        e.mem.set_u32(*node, next);
        e.mem.set_u32(node + 4, previous);
    }
    e.mem.set_u32(list + 4, nodes.first().copied().unwrap_or(0));
    e.mem.set_u32(list + 8, nodes.last().copied().unwrap_or(0));
    e.mem.set_u32(list + 0xc, nodes.len() as u32);
    nodes
}

fn returns_float(e: &mut Engine, addr: u32, value: f64) {
    e.register_double(addr, move |_, _| modification_float(value));
}

fn modification_float(st0: f64) -> Ret {
    Ret {
        st0,
        ..Ret::default()
    }
}

fn set_box_planes(e: &mut Engine, decal: Ptr<Decal>) {
    let planes = [
        ([1.0f32, 0.0, 0.0], -2.0f32),
        ([-1.0, 0.0, 0.0], -2.0),
        ([0.0, 1.0, 0.0], -2.0),
        ([0.0, -1.0, 0.0], -2.0),
        ([0.0, 0.0, -1.0], -2.0),
        ([0.0, 0.0, 1.0], -2.0),
    ];
    for (i, (normal, constant)) in planes.iter().enumerate() {
        let at = decal.addr() + 0x64 + 0x10 * i as u32;
        write_points(e, at, &[*normal]);
        e.mem.set_f32(at + 12, *constant);
    }
    write_points(e, decal.addr() + 0x58, &[[0.0, 0.0, 1.0]]);
}

fn update_world(e: &mut Engine, now: f64, alive: u32) -> (u32, u32) {
    e.register_double(0x0068_28a0, move |_, _| alive.into_ret());
    e.register_double(0x0048_8d50, move |_, _| Ret {
        st0: now,
        ..Ret::default()
    });
    e.register_double(0x0062_1b00, |_, _| Ret {
        st0: 7.5,
        ..Ret::default()
    });
    e.map(0x0101_2060, 8);
    e.set_global(0x0101_2060, 0.0f64);
    let threshold = e.mem.alloc(4);
    e.mem.set_u32(threshold, 5.0f32.to_bits());
    e.register_double(0x0040_3e20, move |_, _| threshold.into_ret());
    e.register_double(0x00b6_bb30, quiet);
    let node_holder = e.mem.alloc(4);
    e.put_vtable(0x0324_0000, &[0, 0, 0, 0x0324_100c]);
    e.mem.set_u32(node_holder, 0x0324_0000);
    e.register_double(0x0324_100c, |_, _| 0x5555u32.into_ret());
    let this = e.mem.alloc(0x24);
    let mut own = vec![0u32; 0x27];
    own[0x26] = 0x0325_1098;
    e.put_vtable(0x0325_0000, &own);
    e.mem.set_u32(this, 0x0325_0000);
    e.register_double(0x0325_1098, move |_, _| node_holder.into_ret());
    (this, node_holder)
}

fn quiet(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn rig(e: &mut Engine, effect: u32) -> (Log, Log) {
    e.map(MODEL_LOADER, 4);
    e.set_global(MODEL_LOADER, LOADER);
    e.register_double(MAGIC_ITEM_GET_AV_EFFECT, move |_, _| effect.into_ret());
    e.register_double(MAGIC_ITEM_IS_LOADED, |_, _| Ret::default());
    e.register_double(MAGIC_ITEM_IS_LOADING, |_, _| Ret::default());
    e.register_double(MODEL_LOADER_QUEUE_ITEM, |_, _| Ret::default());
    e.register_double(MODEL_PATH_LENGTH, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(0x0f00_8100, |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register_double(FORM_COUNTER_A8, |_, _| Ret::default());
    e.register_double(LIST_NODE_IS_EMPTY, |e, a| {
        u32::from(e.mem.u32(a[0]) == 0 && e.mem.u32(a[0] + 4) == 0).into_ret()
    });
    e.register_double(LIST_NODE_ITEM_SLOT, |_, a| a[0].into_ret());
    e.register_double(LIST_NODE_NEXT, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(EFFECT_ITEM_SETTING, |e, a| {
        e.mem.u32(a[0] + 0x14).into_ret()
    });
    e.register_double(EFFECT_SETTING_QUALIFIES, |_, a| {
        u32::from(a[0] != 0).into_ret()
    });
    e.register_double(EFFECT_SETTING_ASSOCIATED_FORM, |e, a| {
        e.mem.u32(a[0] + 0x60).into_ret()
    });
    e.register_double(FORM_HAS_FLAG, |e, a| {
        u32::from(e.mem.u32(a[0] + 8) & a[1] != 0).into_ret()
    });
    e.register_double(SETTING_COUNTER_POSITIVE, |_, _| Ret::default());
    e.register_double(SETTING_COUNTER_NEGATIVE, |_, _| Ret::default());
    e.register_double(COUNT_PRELOADED, |_, _| Ret::default());
    e.register_double(SETTING_COUNTER_ADJUST, |_, _| Ret::default());
    let loaded: Log = Rc::new(RefCell::new(Vec::new()));
    let animations: Log = Rc::new(RefCell::new(Vec::new()));
    let sink = loaded.clone();
    e.register_double(MODEL_LOADER_LOAD_FILE, move |e, a| {
        assert_eq!(a[0], LOADER);
        assert_eq!(a[2..], [0, 1, 0, 0, 0]);
        sink.borrow_mut().push(text(e, a[1]));
        Ret::default()
    });
    let sink = animations.clone();
    e.register_double(MODEL_LOADER_LOAD_KF, move |e, a| {
        assert_eq!(a[0], LOADER);
        sink.borrow_mut().push(text(e, a[1]));
        Ret::default()
    });
    (loaded, animations)
}

fn text(e: &Engine, address: u32) -> String {
    String::from_utf8(e.mem.cstr(address)).unwrap()
}

fn finished_loading_item_with_setting(e: &mut Engine, flags: u32, count: u32, form: u32) -> Ptr {
    let setting = e.mem.alloc(0xb0);
    e.mem.set_u32(setting, flags);
    e.mem.set_u32(setting + 0x60, form);
    e.mem.set_u32(setting + 0xac, count);
    let effect_item = e.mem.alloc(0x24);
    e.mem.set_u32(effect_item + 0x14, setting);
    let item = e.mem.alloc(0x20);
    e.mem.set_u32(item + 0x10, effect_item);
    Ptr::new(item)
}

fn settings_of(e: &Engine, item: Ptr) -> (u32, u32) {
    let first = e.mem.u32(e.mem.u32(item.addr() + 0x10) + 0x14);
    let node = e.mem.u32(item.addr() + 0x14);
    let second = e.mem.u32(e.mem.u32(node) + 0x14);
    (first, second)
}

fn finished_loading_text(e: &Engine, address: u32) -> String {
    String::from_utf8(e.mem.cstr(address)).unwrap()
}

fn update_scene(e: &mut Engine, age: f32) -> (Ptr<Decal>, u32, u32) {
    decal_engine(e);
    e.map(0x0110_6000, 0x1000);
    e.register_double(BASE_UPDATE, |e, _| value(e.mem.u32(0x0110_6000)));
    e.register_double(EFFECT_AGE, |e, a| float(e.mem.f32(a[0] + 0x10) as f64));
    e.register_double(EFFECT_LIFETIME, |e, a| float(e.mem.f32(a[0] + 8) as f64));
    e.register_double(MATERIAL_PROPERTY_TYPE, |_, _| value(2));
    e.register_double(NODE_GET_PROPERTY, |e, a| value(e.mem.u32(a[0] + 0x30)));
    e.register_double(MATERIAL_GET_ALPHA, |e, a| {
        float(e.mem.f32(a[0] + 0x3c) as f64)
    });
    noops(e, &[MARK_CHANGED, PARENT_REMOVE_DECAL]);
    let decal = new_decal(e);
    e.mem.set_f32(decal.addr() + 8, 10.0);
    e.mem.set_f32(decal.addr() + 0x10, age);
    let shape = e.mem.alloc(0x80);
    let parent = e.mem.alloc(0x40);
    let property = e.mem.alloc(0x80);
    e.mem.set_f32(property + 0x3c, 1.0);
    e.mem.set_u32(shape + 0x18, parent);
    e.mem.set_u32(shape + 0x30, property);
    e.set(decal, Decal::sp3D, Ptr::new(shape));

    (decal, property, parent)
}

fn set_which(e: &mut Engine, effect: Ptr<ActiveEffect>, value: u32) {
    e.mem.set_u32(effect.addr() + 0x48, value);
}

fn put_model(e: &mut Engine, address: u32, path: &str) {
    let table = 0x0f00_8000;
    let mut slots = [0u32; 8];
    slots[SLOT_MODEL_PATH as usize / 4] = 0x0f00_8100;
    e.put_vtable(table, &slots);
    e.mem.set_u32(address, table);
    let pointer = if path.is_empty() {
        0
    } else {
        put_text(e, path)
    };
    e.mem.set_u32(address + 4, path.len() as u32);
    e.mem.set_u32(address + 8, pointer);
}

fn init_words(effect: u32, parent: u32, flags: u32) -> Vec<u32> {
    let mut words = vec![effect, parent];
    words.extend(0x10..0x19);
    words.extend([0x20, 0x21, 0x22, 3.0f32.to_bits(), flags]);
    words
}

fn node_list(e: &mut Engine, items: &[u32]) -> u32 {
    let mut next = 0;
    for item in items.iter().rev() {
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, *item);
        e.mem.set_u32(node + 4, next);
        next = node;
    }
    next
}

fn calls_to(e: &Engine, address: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .map(|log| {
            log.iter()
                .filter(|(a, _)| *a == address)
                .map(|(_, args)| args.clone())
                .collect()
        })
        .unwrap_or_default()
}

fn engine(e: &mut Engine) {
    e.map(0x011c_3000, 0x1000);
    e.set_global(MODEL_LOADER, FINISHED_LOADING_LOADER);
    e.register_double(LIST_NODE_ITEM_SLOT, |_, a| a[0].into_ret());
    e.register_double(LIST_NODE_NEXT, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(LIST_NODE_IS_EMPTY, |e, a| {
        u32::from(e.mem.u32(a[0]) == 0 && e.mem.u32(a[0] + 4) == 0).into_ret()
    });
    e.register_double(MODEL_POINTER_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(MODEL_POINTER_DESTRUCT, |_, _| Ret::default());
    e.register_double(WORD_AT_THIS, |e, a| e.mem.u32(a[0]).into_ret());
    e.register_double(MODEL_LOADER_FIND_MODEL, |e, a| {
        let path = e.mem.cstr(a[1]);
        let copy = e.mem.alloc(path.len() as u32 + 1);
        e.mem.write(copy, &path);
        e.mem.set_u8(copy + path.len() as u32, 0);
        let model = e.mem.alloc(8);
        e.mem.set_u32(model, copy);
        e.mem.set_u32(a[2], model);
        Ret::default()
    });
    e.register_double(MODEL_MOD_MANUAL_REF_COUNT, |_, _| Ret::default());
    e.register_double(MODEL_PATH_LENGTH, |e, a| {
        u32::from(e.mem.u32(a[0] + 4) != 0).into_ret()
    });
    e.register_double(EFFECT_ITEM_SETTING, |e, a| {
        e.mem.u32(a[0] + 0x14).into_ret()
    });
    e.register_double(EFFECT_SETTING_ASSOCIATED_FORM, |e, a| {
        e.mem.u32(a[0] + 0x60).into_ret()
    });
    e.register_double(FORM_HAS_FLAG, |e, a| {
        u32::from(e.mem.u32(a[0]) & a[1] != 0).into_ret()
    });
    e.register_double(EFFECT_SETTING_IS_ASSOCIATED_ITEM_QUEUED, |e, a| {
        u32::from(e.mem.u32(a[0] + 0xac) != 0).into_ret()
    });
    e.register_double(SETTING_ASSOCIATED_COUNT, |e, a| {
        e.mem.u32(a[0] + 0xac).into_ret()
    });
    e.register_double(MAGIC_ITEM_IS_LOADING, |_, _| 1u32.into_ret());
}

fn processing_scene(e: &mut Engine) -> (Ptr<Decal>, u32) {
    decal_engine(e);
    let geometry = e.mem.alloc(0x100);
    write_identity(e, geometry + 0x34);
    write_identity(e, geometry + 0x68);
    e.mem.set_f32(geometry + 0x98, 1.0);
    let vertices = e.mem.alloc(36);
    write_points(
        e,
        vertices,
        &[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
    );
    let normals = e.mem.alloc(36);
    write_points(e, normals, &[[0.0, 0.0, 1.0]; 3]);
    let strip_data = e.mem.alloc(0x60);
    let strip = e.mem.alloc(8);
    for (i, index) in [0u16, 1, 2].iter().enumerate() {
        e.mem.set_u16(strip + 2 * i as u32, *index);
    }
    e.mem.set_u32(strip_data + 0x4c, strip);
    e.mem.set_u32(geometry + 0xe0, vertices);
    e.mem.set_u32(geometry + 0xe4, normals);
    e.mem.set_u32(geometry + 0xe8, strip_data);
    e.mem.set_u16(geometry + 0xec, 1);
    e.register_double(GEOMETRY_VERTICES, |e, a| value(e.mem.u32(a[0] + 0xe0)));
    e.register_double(GEOMETRY_NORMALS, |e, a| value(e.mem.u32(a[0] + 0xe4)));
    e.register_double(GEOMETRY_STRIP_DATA, |e, a| value(e.mem.u32(a[0] + 0xe8)));
    e.register_double(GEOMETRY_TRIANGLE_COUNT, |e, a| {
        value(e.mem.u16(a[0] + 0xec) as u32)
    });
    e.register_double(STRIP_INDICES, |e, a| value(e.mem.u32(a[0] + 0x4c)));
    e.register_double(IS_KIND_OF, |_, a| {
        value((a[0] == GEOMETRY_RTTI && a[1] != 0) as u32)
    });
    e.register_double(GEOMETRY_NAME_HOLDER, |_, a| value(a[0] + 8));
    e.register_double(NAME_TEXT, |_, _| value(0x0777_0000));
    returns_this(e, &[TRI_SHAPE_CONSTRUCT, TRI_DATA_CONSTRUCT]);
    e.set_global(CLIP_ANGLE_LIMIT, 0.5f32);

    let decal = new_decal(e);
    write_points(e, decal.addr() + 0x34, &[[0.0, 0.0, 0.0], [0.0, 0.0, 1.0]]);
    e.set(decal, Decal::fWidth, 4.0);
    e.set(decal, Decal::fHeight, 4.0);
    e.set(decal, Decal::fDepth, 2.0);
    e.set(decal, Decal::spTargetNode, Ptr::new(geometry));
    e.set(decal, Decal::fVertexColor, 1.0);
    e.set(decal, Decal::fVertexColorGreen, 0.5);
    e.set(decal, Decal::fVertexColorBlue, 0.25);
    (decal, geometry)
}

pub(super) fn formula_engine(e: &mut Engine, settings: &[(u32, f32)]) {
    e.map(0x011d_1000, 0x1000);
    e.map(0x0101_7000, 0x8000);
    e.set_global(HUNDRED_DOUBLE, 100.0f64);
    e.set_global(TWELVE_FLOAT, 12.0f32);
    e.set_global(FOUR_FLOAT, 4.0f32);
    for (setting, value) in settings {
        e.set_global(setting + 4, *value);
    }
    e.register_double(SETTING_VALUE, |_, a| (a[0] + 4).into_ret());
}

fn n050_engine(e: &mut Engine) {
    e.map(0x011d_e000, 0x1000);
    e.register_double(EFFECT_TARGET, |e, a| e.mem.u32(a[0] + 0x24).into_ret());
    e.register_double(EFFECT_CASTER, |e, a| e.mem.u32(a[0] + 0x28).into_ret());
    e.register_double(TARGET_AS_ACTOR, |_, a| a[0].into_ret());
    e.register_double(CASTER_AS_ACTOR, |_, a| a[0].into_ret());
}

fn walking_doubles(e: &mut Engine) {
    e.register_double(LIST_EMPTY, |_, _| 0u32.into_ret());
    e.register_double(LIST_NODE_HEAD, |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register_double(NODE_ITEM, |_, a| (a[1] + 8).into_ret());
}

fn polygon(e: &mut Engine, indices: &[u32], vertices: &[[f32; 3]]) -> (u32, u32, u32) {
    let index_block = e.mem.alloc(4 * indices.len() as u32 + 4);
    for (i, index) in indices.iter().enumerate() {
        e.mem.set_u32(index_block + 4 * i as u32, *index);
    }
    let vertex_block = e.mem.alloc(12 * vertices.len() as u32 + 12);
    write_points(e, vertex_block, vertices);
    let normal_block = e.mem.alloc(12 * vertices.len() as u32 + 12);
    write_points(e, normal_block, &vec![[0.0, 0.0, 1.0]; vertices.len()]);
    (index_block, vertex_block, normal_block)
}

fn rig_last_arm(
    e: &mut Engine,
    model_path: &str,
    extra: &[&str],
    kf_files: &[&str],
    animations: &[&str],
    has_special_animations: bool,
) -> (u32, Log) {
    for (address, content) in [
        (SKELETON_TEXT, "Skeleton"),
        (SPECIAL_ANIMS_TEXT, "SpecialAnims"),
        (SPECIAL_ANIMS_SEPARATOR_TEXT, "\\"),
    ] {
        e.map(address, 16);
        e.mem.set_cstr(address, content.as_bytes());
    }
    e.register_double(STRING_COPY, |e, a| {
        let source = e.mem.cstr(a[2]);
        e.mem.set_cstr(a[0], &source);
        Ret::default()
    });
    e.register_double(STRING_APPEND, |e, a| {
        let mut joined = e.mem.cstr(a[0]);
        joined.extend(e.mem.cstr(a[2]));
        e.mem.set_cstr(a[0], &joined);
        Ret::default()
    });
    e.register_double(CRT_STRRCHR, |e, a| {
        let bytes = e.mem.cstr(a[0]);
        match bytes.iter().rposition(|b| u32::from(*b) == a[1]) {
            Some(index) => (a[0] + index as u32).into_ret(),
            None => Ret::default(),
        }
    });
    e.register_double(CRT_STRNICMP, |e, a| {
        let left = e.mem.cstr(a[0]).to_ascii_lowercase();
        let right = e.mem.cstr(a[1]).to_ascii_lowercase();
        let n = a[2] as usize;
        let left = &left[..left.len().min(n)];
        let right = &right[..right.len().min(n)];
        u32::from(left != right).into_ret()
    });
    let form = e.mem.alloc(0x140);
    put_model(e, form + 0xdc, model_path);
    let extra_list = string_list(e, extra);
    let animation_list = string_list(e, animations);
    e.register_double(MEMBER_LIST_AT_4, move |_, a| {
        if a[0] == form + 0x114 {
            extra_list.into_ret()
        } else {
            assert_eq!(a[0], form + 0xc4);
            animation_list.into_ret()
        }
    });
    let kf_list = string_list(e, kf_files);
    e.register_double(MODEL_LOADER_BUILD_KF_LIST, move |_, a| {
        assert_eq!(a[0], LOADER);
        assert_eq!(a[2..], [0, 0, 0]);
        kf_list.into_ret()
    });
    e.register_double(FILENAME_LIST_CLEAR, |_, _| Ret::default());
    e.register_double(FILENAME_LIST_DESTROY, |_, _| Ret::default());
    e.register_double(ANIMATION_HAS_KF_FILES, move |_, a| {
        assert_eq!(a[0], form + 0xc4);
        u32::from(has_special_animations).into_ret()
    });
    let freed: Log = Rc::new(RefCell::new(Vec::new()));
    let sink = freed.clone();
    e.register_double(FREE_BLOCK, move |e, a| {
        sink.borrow_mut().push(text(e, a[0]));
        Ret::default()
    });
    e.register_double(RT_DYNAMIC_CAST, move |_, a| {
        if a[3] == RTTI_CAST_FOR_40000_SECOND {
            a[0]
        } else {
            0
        }
        .into_ret()
    });
    (form, freed)
}

fn string_list(e: &mut Engine, items: &[&str]) -> u32 {
    let mut next = 0;
    for item in items.iter().rev() {
        let node = e.mem.alloc(8);
        let pointer = put_text(e, item);
        e.mem.set_u32(node, pointer);
        e.mem.set_u32(node + 4, next);
        next = node;
    }
    next
}

fn hit_effect_rig(e: &mut Engine) {
    for page in [
        0x011d_e000,
        0x011c_3000,
        0x0101_2000,
        0x0101_3000,
        0x0101_6000,
        0x0106_6000,
        0x0106_d000,
        0x0107_b000,
        0x011a_9000,
    ] {
        e.map(page, 0x1000);
    }
    e.set_global(ALPHA_TIMER, 100.0f32);
    e.set_global(UPDATE_STEP, 0.166f64);
    e.set_global(ALPHA_LIMIT, 0.99f64);
    e.set_global(LOWER_ALPHA, 0.99f32);
    e.set_global(ADDON_SCALE, 0.01f32);
    let slots: Vec<u32> = (0..0x130u32).map(|i| SLOT_BASE + 4 * i).collect();
    e.put_vtable(HIT_EFFECT_VTABLE, &slots);
    for addr in slots {
        e.register_double(addr, |_, _| Ret::default());
    }
    let field = |offset: u32| -> AbiFn {
        match offset {
            0x40 => |e, a| e.mem.u32(a[0] + 0x40).into_ret(),
            0x44 => |e, a| e.mem.u32(a[0] + 0x44).into_ret(),
            0x48 => |e, a| e.mem.u32(a[0] + 0x48).into_ret(),
            0x50 => |_, a| (a[0] + 0x50).into_ret(),
            0x5c => |e, a| e.mem.u32(a[0] + 0x5c).into_ret(),
            0x60 => |e, a| e.mem.u32(a[0] + 0x60).into_ret(),
            _ => |e, a| e.mem.u32(a[0] + 0x64).into_ret(),
        }
    };
    for (slot, offset) in [
        (0x100u32, 0x40u32),
        (0x1d0, 0x44),
        (0x1e8, 0x48),
        (0x1f4, 0x50),
        (0xc, 0x5c),
        (0x1b0, 0x60),
        (0x454, 0x64),
    ] {
        e.register_double(SLOT_BASE + slot, field(offset));
    }
    for addr in [
        ARRAY_DESTRUCT_ITEMS,
        ARRAY_FREE_BUFFER,
        INIT_HIT_EFFECT_ARRAY,
        STRING_ARRAY_CLEAR,
        FREE_SIZED,
        MAGIC_HIT_EFFECT_CONSTRUCTOR,
        MAGIC_HIT_EFFECT_DESTRUCTOR,
        NI_POINTER_DESTRUCT,
        MAGIC_ITEM_GET_AV_EFFECT,
        FORM_ID,
        PLAYER_NODE,
        PLAYER_GET_BIPED,
        QUERY,
        MODEL_LOADER_LOAD_FILE,
        MODEL_RELEASE,
        STOP_TEXTURE_SHADER,
        STOP_PARTICLE_SHADER,
        ATTACH_PARENT,
        BS_AUDIO_INSTANCE,
        BS_AUDIO_STOP_MOVING_SOUNDS,
        SHADER_FILL_TEXTURE,
        FIRST_SHADER_TEXTURE,
        SECOND_SHADER_TEXTURE,
        NAME_STRING,
        STRING_LENGTH,
        FORMAT,
        TES_REMOVE_TEXTURE_IMAGE,
        TES_CREATE_TEXTURE_IMAGE,
        RT_DYNAMIC_CAST,
        ANIMATION,
        ACTIVE_HIT_EFFECT,
        SAVED_ACQUIRE_OBJECT,
        LOCATION,
        BIPED_SLOT,
        FORM,
        WORLD_BOUND,
        BOUND_RADIUS,
        POINT_SET,
        UPDATE_NODE_TRANSFORM,
        CAMERA_POSITION,
        POINT_SUBTRACT,
        POINT_LENGTH,
        ACTIVE_EFFECT_AGE,
        ACTIVE_EFFECT_ITEM,
        ITEM_FLAG,
        ACTIVE_EFFECT_FLAG,
        SHADER_FLAG,
        START_PARTICLE_SHADER,
        TEXTURE_EFFECT_DATA,
        START_TEXTURE_SHADER,
        THIRD_SHADER_PARAMETER,
        SECOND_SHADER_PARAMETER,
        FIRST_SHADER_PARAMETER,
        FLOAT_HELPER,
        FTOL,
        GET_SOUND_HANDLE_BY_NAME,
        SOUND_SET_POSITION,
        SOUND_SET_VOLUME,
        SOUND_PLAY,
        SOUND_SET_OBJECT_TO_FOLLOW,
        SOUND_HANDLE_DESTRUCT,
        ALLOCATE,
        NI_NODE_CONSTRUCT,
        FIXED_STRING_FROM,
        FIXED_STRING_DESTRUCT,
        SET_NAME,
        NODE_SET,
        PARTICLE_SET_RADIUS,
        PARTICLE_SET,
        PARTICLE_FIRST_PERSON,
        PARTICLE_THIRD_PERSON,
        ACTOR_GET_ALPHA_MULT,
        ACTOR_SET_ALPHA_MULT,
        ACTOR_UPDATE_ALPHA,
        PARTICLE_OBJECTS,
        PARTICLE_COUNT,
        ELEMENT,
        WEIGHTED_RANDOM_CONSTRUCT,
        ADD_WEIGHTED_RESULT,
        WEIGHTED_RANDOM_PICK,
        WEIGHTED_RANDOM_DESTRUCT,
        FIND_MODEL,
        MODEL_ROOT,
        CLONING_PROCESS_CONSTRUCT,
        CLONING_PROCESS_DESTRUCT,
        NI_OBJECT_CLONE,
        QUEUE_ATTACH_TEST,
        TASK_QUEUE,
        QUEUE_NODE_ATTACH,
        SET_SCALE,
        START_ANIMATIONS,
        POINTER_RELEASE,
    ] {
        e.register_double(addr, |_, _| Ret::default());
    }

    e.register_double(NI_POINTER_FROM, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    e.register_double(NI_POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(WORD_AT_0, |e, a| e.mem.u32(a[0]).into_ret());
    e.register_double(WORD_AT_8, |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register_double(WORD_AT_18, |e, a| e.mem.u32(a[0] + 0x18).into_ret());
    e.register_double(WORD_AT_78, |e, a| e.mem.u32(a[0] + 0x78).into_ret());
    e.register_double(WORD_AT_10C, |e, a| e.mem.u32(a[0] + 0x10c).into_ret());
    e.register_double(WORD_AT_4, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(EFFECT_LIST_HEAD, |_, a| (a[0] + 0x1c).into_ret());
    e.register_double(SELF, |_, a| a[0].into_ret());
    e.register_double(WORD_DIFFERS, |e, a| {
        u32::from(e.mem.u32(a[0]) != a[1]).into_ret()
    });
    e.register_double(NODE_EMPTY, |e, a| {
        u32::from(e.mem.u32(a[0] + 4) == 0 && e.mem.u32(a[0]) == 0).into_ret()
    });
    e.register_double(EFFECT_ARRAY_AT, |e, a| {
        (e.mem.u32(a[0] + 4) + 4 * a[1]).into_ret()
    });

    e.register_double(APPEND_EFFECT_ARRAY, |e, a| {
        let mut buffer = e.mem.u32(a[0] + 4);
        if buffer == 0 {
            buffer = e.mem.alloc(0x40);
            e.mem.set_u32(a[0] + 4, buffer);
        }
        let size = e.mem.u32(a[0] + 8);
        let value = e.mem.u32(a[1]);
        e.mem.set_u32(buffer + 4 * size, value);
        e.mem.set_u32(a[0] + 8, size + 1);
        Ret::default()
    });
}

fn debris_list(e: &mut Engine) {
    e.map(DEBRIS_LIST, 0x10);
    e.put_vtable(0x0320_0000, &[0, 0x0320_1004, 0x0320_1008]);
    e.mem.set_u32(DEBRIS_LIST, 0x0320_0000);
    e.register_double(0x0320_1004, |e, _| e.mem.alloc(0xc).into_ret());
    e.register_double(0x0320_1008, quiet);
}

fn init_rig(e: &mut Engine) -> (u32, u32) {
    hit_effect_rig(e);
    e.map(0x0120_0000, 0x1000);
    e.mem.set_u32(0x0120_03ec, 1);
    for page in [
        0x0101_6000,
        0x0101_7000,
        0x0102_2000,
        0x0102_3000,
        0x0102_9000,
        0x0109_9000,
        0x011f_4000,
        0x0107_c000,
        0x011c_4000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f32(0x0101_6970, f32::MAX);
    e.mem.set_f64(0x0102_31b0, f64::from(f32::MAX));
    e.mem.set_f32(0x0107_cc20, -10000.0);
    e.mem.set_f64(0x0101_7a40, 100.0);
    e.mem.set_f64(0x0102_29c0, 2f64.powi(-32));
    e.mem.set_f64(0x0102_3128, std::f64::consts::PI / 180.0);
    e.mem.set_f64(0x0102_9790, 32767.0);
    e.mem.set_f32(0x0109_9378, 4294967296.0);
    e.mem.set_f64(0x0101_2070, 1.0);
    e.mem.set_u32(0x011c_4b4c, 1);
    for addr in [0x004d_ffa0, 0x004a_fc80, 0x00a5_eb20, 0x00aa_5230] {
        e.register(addr, |_, _| Ret::default());
    }
    let target = object(e, 0x70);
    let node = object(e, 0x70);
    e.mem.set_u32(target + 0x44, node);
    e.register_double(FORM, |_, _| 0x5900u32.into_ret());
    e.register_double(RT_DYNAMIC_CAST, |_, a| {
        u32::from(a[2] == BOUND_OBJECT_RTTI)
            .wrapping_mul(a[0])
            .into_ret()
    });
    let this = object(e, 0x6c);
    e.mem.set_u32(this + 0x1c, target);
    let shader = e.mem.alloc(0x120);
    e.mem.set_u32(this + 0x30, shader);
    (this, shader)
}

fn finished_loading_put_text(e: &mut Engine, finished_loading_text: &str) -> u32 {
    let address = e.mem.alloc(finished_loading_text.len() as u32 + 1);
    e.mem.write(address, finished_loading_text.as_bytes());
    e.mem
        .set_u8(address + finished_loading_text.len() as u32, 0);
    address
}

fn item_with_setting(e: &mut Engine, flags: u32, associated: u32) -> u32 {
    let this = e.mem.alloc(0x20);
    let effect_item = e.mem.alloc(0x20);
    let setting = e.mem.alloc(0x80);
    e.mem.set_u32(this + 0x10, effect_item);
    e.mem.set_u32(this + 0x14, 0);
    e.mem.set_u32(effect_item + 0x14, setting);
    e.mem.set_u32(setting + 8, flags);
    e.mem.set_u32(setting + 0x60, associated);
    this
}

fn prepare_larger_of_two_keeps_the_float_on_ties_and_nan(e: &mut Engine, stage: u32) -> Vec<u32> {
    decal_engine(e);
    if stage == 0 {
        return args![0.01f64, 0.5f32].to_vec();
    }

    e.call(0x0068_b050, &args![0.01f64, 0.5f32]);
    if stage == 1 {
        return args![0.01f64, 0.005f32].to_vec();
    }

    e.call(0x0068_b050, &args![0.01f64, 0.005f32]);
    if stage == 2 {
        return args![0.25f64, 0.25f32].to_vec();
    }

    e.call(0x0068_b050, &args![0.25f64, 0.25f32]);
    args![0.01f64, f32::NAN].to_vec()
}

fn prepare_get_3d_returns_the_pointer_in_sp3d(e: &mut Engine) -> Vec<u32> {
    decal_engine(e);
    let decal = new_decal(e);
    e.set(decal, Decal::sp3D, Ptr::new(0x1234));
    args![decal].to_vec()
}

fn prepare_create_tri_shape_constructs_from_the_data(e: &mut Engine, stage: u32) -> Vec<u32> {
    decal_engine(e);
    returns_this(e, &[TRI_SHAPE_CONSTRUCT]);
    if stage == 0 {
        return args![0x4321u32].to_vec();
    }

    let _ = e.call(0x0068_ca10, &args![0x4321u32]).u32();

    e.register_double(OPERATOR_NEW, |_, _| value(0));
    args![0x4321u32].to_vec()
}

fn prepare_stores_the_vtable_then_builds_an_empty_array(e: &mut Engine) -> Vec<u32> {
    e.register_double(ARRAY_CONSTRUCTOR, |_e, _a| Ret::default());
    let this = e.mem.alloc(16);
    args![this].to_vec()
}

fn prepare_initialize_runs_the_base_initialize_after_processing(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (decal, _geometry) = processing_scene(e);
    noops(e, &[BASE_INITIALIZE]);
    if stage == 0 {
        return args![decal].to_vec();
    }

    e.call(0x0068_b1e0, &args![decal]);

    let (decal, _geometry) = processing_scene(e);
    noops(e, &[BASE_INITIALIZE]);
    e.set(decal, Decal::spTargetNode, Ptr::NULL);
    args![decal].to_vec()
}

fn prepare_target_level_against_magnitude(e: &mut Engine) -> Vec<u32> {
    formula_engine(e, &[(TARGET_LEVEL_MULTIPLIER, 2.0)]);
    let cap = e.mem.alloc(4);
    e.mem.set_u32(cap, 30);
    e.register_double(INTEGER_ADDRESS, move |_, _| cap.into_ret());
    args![100i32, 15.0f32].to_vec()
}

fn prepare_occlusion_query_check_destroys_the_answered_query(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    decal_engine(e);
    e.register_double(OCCLUSION_QUERY_RESULT, |e, a| {
        e.mem.set_u32(a[1], 77);
        value(a[2] + 1)
    });
    noops(e, &[OCCLUSION_QUERY_DELETE]);
    let decal = new_decal(e);
    e.set(decal, Decal::pOcclusionQuery, Ptr::new(0x4400));
    if stage == 0 {
        return args![decal].to_vec();
    }

    e.call(0x0068_de30, &args![decal]);

    e.register_double(OCCLUSION_QUERY_RESULT, |_, _| value(0));
    e.set(decal, Decal::pOcclusionQuery, Ptr::new(0x4400));
    args![decal].to_vec()
}

fn prepare_loaded_loading_and_loading_or_loaded_states(e: &mut Engine, stage: u32) -> Vec<u32> {
    for (model, associated, _want) in [
        ((1, 0), (1, 0), (true, true, false)),
        ((0, 1), (1, 0), (false, true, true)),
        ((0, 0), (1, 0), (false, false, false)),
        ((1, 0), (0, 1), (false, true, true)),
        ((1, 0), (0, 0), (false, false, false)),
        ((0, 1), (0, 1), (false, true, true)),
    ] {
        let item = states(e, model, associated);
        let _ = (
            e.call(0x0040_b470, &args![item]).bool(),
            e.call(0x0040_b580, &args![item]).bool(),
            e.call(0x0040_b6b0, &args![item]).bool(),
        );
    }

    b066_rig(e);
    let item = magic_item(e, &[]);
    if stage == 0 {
        return args![item].to_vec();
    }

    e.call(0x0040_b470, &args![item]);
    if stage == 1 {
        return args![item].to_vec();
    }

    e.call(0x0040_b580, &args![item]);
    args![item].to_vec()
}

fn prepare_category_by_thresholds(e: &mut Engine, value: f32) -> Vec<u32> {
    formula_engine(
        e,
        &[
            (CATEGORY_BASE, 1.0),
            (CATEGORY_MULTIPLIER, 2.0),
            (CATEGORY_FIRST_LIMIT, 5.0),
            (CATEGORY_SECOND_LIMIT, 10.0),
            (CATEGORY_THIRD_LIMIT, 20.0),
            (CATEGORY_FOURTH_LIMIT, 40.0),
        ],
    );
    args![value].to_vec()
}

fn prepare_magic_item_init_item_counts_hostile_effects(e: &mut Engine) -> Vec<u32> {
    b066_rig(e);
    answer(e, EFFECT_ITEM_INIT_ITEM, 0);
    e.register_double(EFFECT_ITEM_IS_HOSTILE, |e, a| {
        u32::from(e.mem.u8(a[0] + 0x20)).into_ret()
    });
    let a = effect_item(e, 0, 0, 0.0);
    let b = effect_item(e, 0, 0, 0.0);
    e.mem.set_u8(b + 0x20, 1);
    let item = magic_item(e, &[a, 0, b]);
    e.mem.set_u32(item.addr() + 0x18, 9);
    args![item, 0x5000u32].to_vec()
}

fn prepare_debris_constructs_and_stops_without_a_node(e: &mut Engine) -> Vec<u32> {
    setup_world(e);
    e.register_double(POINTER_GET, |_, _| 0u32.into_ret());
    let this = e.mem.alloc(0x24);
    e.mem.write(this, &[0xcc; 0x24]);
    let nan = f32::from_bits(0x7f80_0001);

    let words = args![
        this, 0xc1u32, nan, 0xf1u32, 0x11u32, 0x12u32, 0x13u32, 0x14u32, 0x15u32, 2.0f32, 0x101u32,
        0x201u32
    ];
    (words).to_vec()
}

fn prepare_continue_keeps_the_alchemy_stats_for_the_player(e: &mut Engine) -> Vec<u32> {
    n050_engine(e);

    let player = e.mem.alloc(0xb0);
    let owner_vtable = e.mem.alloc(0x30);
    e.mem.set_u32(owner_vtable + 0x20, SLOTS + 0x20);
    e.mem.set_u32(owner_vtable + 0xc, SLOTS + 0xc);
    e.mem.set_u32(player + 0xa4, owner_vtable);
    e.register_double(SLOTS + 0x20, |_, _| Ret {
        st0: 100.0,
        ..Ret::default()
    });
    e.register_double(SLOTS + 0xc, |_, _| Ret {
        st0: 70.0,
        ..Ret::default()
    });
    e.set_global(PLAYER, player);
    let item = with_vtable(e, 0xd8, &[0x18]);
    e.register_double(SLOTS + 0x18, |_, _| 7u32.into_ret());
    e.register_double(EFFECT_ITEM, move |_, _| item.into_ret());
    e.register_double(RT_DYNAMIC_CAST, |_, a| a[0].into_ret());
    e.mem.set_u8(item + 0xbc, 6);
    e.register_double(EFFECT_ITEM_DURATION, |_, _| 4u32.into_ret());
    e.register_double(STAT_AMOUNT, |_, a| Ret {
        st0: f64::from(f32::from_bits(a[0])) + f64::from(f32::from_bits(a[1])),
        ..Ret::default()
    });
    e.register_double(FTOL, |_, a| {
        (f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32) as i32).into_ret()
    });
    e.register_double(MOD_STAT, |_, _| Ret::default());
    let this: Ptr<ActiveEffect> = Ptr::new(e.mem.alloc(0x4c));
    let this_word = this.addr();
    e.mem.set_u32(this_word + 0x24, player);
    e.mem.set_u32(this_word + 0xc, 0x4000);
    e.mem.set_u32(this_word + 0x48, HEALTH);
    e.set(this, ActiveEffect::fMagnitude, 2.5);
    args![this].to_vec()
}

fn prepare_create_tri_data_passes_the_final_arrays(e: &mut Engine, stage: u32) -> Vec<u32> {
    decal_engine(e);
    returns_this(e, &[TRI_DATA_CONSTRUCT]);
    let decal = new_decal(e);
    e.set(decal, Decal::iDecalVertexCount, 0x1_0005);
    e.set(decal, Decal::iDecalTriangleCount, 7);
    e.set(decal, Decal::pFinalVertexArray, Ptr::new(0x11));
    e.set(decal, Decal::pFinalNormalArray, Ptr::new(0x22));
    e.set(decal, Decal::pFinalColorArray, Ptr::new(0x33));
    e.set(decal, Decal::pFinalTexcoordArray, Ptr::new(0x44));
    e.set(decal, Decal::pFinalIndexArray, Ptr::new(0x55));
    if stage == 0 {
        return args![decal].to_vec();
    }

    let _ = e.call(0x0068_ca90, &args![decal]).u32();

    e.register_double(OPERATOR_NEW, |_, _| value(0));
    args![decal].to_vec()
}

fn prepare_debris_remove_the_effect(e: &mut Engine, stage: u32) -> Vec<u32> {
    debris_list(e);
    walking_doubles(e);
    let list = DEBRIS_LIST;
    let _ = link(e, list, &[1, 2, 3]);
    if stage == 0 {
        return args![2u32].to_vec();
    }

    e.call(0x0068_3330, &args![2u32]);

    if stage == 1 {
        return args![9u32].to_vec();
    }

    e.call(0x0068_3330, &args![9u32]);

    args![0u32].to_vec()
}

fn prepare_finalize_reverses_and_adjusts_health(e: &mut Engine) -> Vec<u32> {
    let Fixture { effect, .. } = fixture(e);
    returns(e, SETTING_REVERSES, 1);
    returns(e, ACTIVE_EFFECT_FINALIZE, 0);
    e.register_double(WORD_AT_C, |e, a| ret(e.mem.u32(a[0] + 0xc)));
    let item = e.mem.alloc(0x10);
    e.mem.set_u32(item + 0xc, 1);
    e.set(effect, ActiveEffect::pEffect, item);
    set_which(e, effect, HEALTH);
    e.set(effect, ActiveEffect::fMagnitude, 5.0);
    returns_float(e, DIFFICULTY_ADJUST, 7.5);
    args![effect].to_vec()
}

fn prepare_check_adjust_keeps_the_value_from_going_negative(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let Fixture { effect, .. } = fixture(e);
    if stage == 0 {
        return args![effect, -5.0f32].to_vec();
    }
    returns(e, EFFECT_NOT_PLAIN, 0);
    returns(e, VALUE_TEST_A, 1);
    returns_float(e, OWNER_SLOT_FLOAT, 5.0);
    let amount = match stage {
        1 => -6.0f32,
        2 => -5.0,
        3 => -4.0,
        4 => 1.0,
        _ => unreachable!(),
    };
    args![effect, amount].to_vec()
}

fn prepare_get_av_effect_picks_the_highest_level_then_cost(e: &mut Engine, stage: u32) -> Vec<u32> {
    b066_rig(e);
    let a = effect_item(e, 0xa0, 2, 5.0);
    let b = effect_item(e, 0xb0, 3, 1.0);
    let c = effect_item(e, 0xc0, 3, 4.9);
    let d = effect_item(e, 0xd0, 9, 9.0);
    e.mem.set_u8(d + 0x20, 1);
    let item = magic_item(e, &[a, b, c, d]);
    if stage == 0 {
        return args![item, 0u32].to_vec();
    }

    e.call(0x0040_a300, &args![item, 0u32]);
    if stage == 1 {
        return args![item, 4u32].to_vec();
    }

    e.call(0x0040_a300, &args![item, 4u32]);

    let item = magic_item(e, &[a]);
    if stage == 2 {
        return args![item, 2u32].to_vec();
    }

    e.call(0x0040_a300, &args![item, 2u32]);

    let item = magic_item(e, &[]);
    args![item, 0u32].to_vec()
}

fn prepare_update_applies_magnitude_times_seconds(e: &mut Engine) -> Vec<u32> {
    let Fixture {
        effect,
        target,
        flags: _,
    } = fixture(e);
    e.set_global(MODIFICATION_PLAYER, target);
    set_which(e, effect, HEALTH);
    e.set(effect, ActiveEffect::fMagnitude, 2.0);
    e.set(effect, ActiveEffect::eSpellType, 4);
    let item = e.mem.alloc(0x10);
    table(e, item + 0xc, 0x00cc_0000, &[(0x4, 0x00cc_1004)]);
    returns(e, 0x00cc_1004, 1);
    returns(e, EFFECT_ITEM, item);
    returns(e, PRINT, 0);
    args![effect, 0.25f32].to_vec()
}

fn prepare_debris_fades_the_node_by_the_remaining_time(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (this, _) = update_world(e, 10.0, 0x101);
    if stage == 0 {
        return args![this, 0.25f32].to_vec();
    }

    e.call(0x0068_30a0, &args![this, 0.25f32]);

    for now in [13.0f64, 7.0, f64::NAN] {
        let (this, _) = update_world(e, now, 1);

        e.call(0x0068_30a0, &args![this, 0.25f32]);
    }

    let (this, _) = update_world(e, 10.0, 0x100);
    if stage == 1 {
        return args![this, 0.25f32].to_vec();
    }

    e.call(0x0068_30a0, &args![this, 0.25f32]);

    let (this, _) = update_world(e, 10.0, 1);
    e.mem.set_u8(this + 0x21, 1);
    args![this, 0.25f32].to_vec()
}

fn prepare_finish_init_load_game_reapplies_for_bytes_5f_to_61(e: &mut Engine) -> Vec<u32> {
    n050_engine(e);
    e.set_global(SAVE_LOAD_GAME, 0x4444u32);
    e.register_double(ACTIVE_EFFECT_FINISH_INIT_LOAD_GAME, |_, _| Ret::default());
    e.register_double(SAVE_LOAD_BYTE_AT_80, |e, _| {
        e.mem.u32(0x011d_e800).into_ret()
    });
    e.set_global(0x011d_e800u32, 0x60u32);
    let target = with_vtable(e, 0x10, &[SLOT_ACTOR_360, SLOT_ACTOR_3B4, SLOT_ACTOR_39C]);
    e.register_double(SLOTS + SLOT_ACTOR_360, |_, _| 1u32.into_ret());
    e.register_double(SLOTS + SLOT_ACTOR_3B4, |_, _| Ret::default());
    e.register_double(SLOTS + SLOT_ACTOR_39C, |_, _| Ret::default());
    e.register_double(EFFECT_TEST, |_, _| 1u32.into_ret());
    e.register_double(EFFECT_ITEM_SETTING, |_, a| a[0].into_ret());
    e.register_double(SETTING_HAS_FLAG, |_, a| {
        u32::from(a[0] & a[1] != 0).into_ret()
    });
    e.register_double(RADIATION_AMOUNT, |_, _| Ret {
        st0: 3.0,
        ..Ret::default()
    });
    let this = with_vtable(e, 0x4c, &[SLOT_GET_ACTOR_VALUE]);
    e.register_double(SLOTS + SLOT_GET_ACTOR_VALUE, |_, _| 0x22u32.into_ret());
    e.mem.set_u32(this + 0x24, target);
    e.mem.set_u32(this + 0x28, 0x5150);
    e.mem.set_u32(this + 0xc, 2);
    args![this, 9u32].to_vec()
}

fn prepare_longest_range_covers_controllers_and_children(e: &mut Engine, stage: u32) -> Vec<u32> {
    e.map(MINUS_ONE_FLOAT, 4);
    e.mem.set_f32(MINUS_ONE_FLOAT, -1.0);

    e.register_double(FIRST_CONTROLLER, |e, a| Ret {
        eax: e.mem.u32(a[0] + 4),
        ..Ret::default()
    });
    e.register_double(NEXT_CONTROLLER, |e, a| Ret {
        eax: e.mem.u32(a[0]),
        ..Ret::default()
    });
    e.register_double(CONTROLLER_END, |e, a| Ret {
        st0: f64::from(e.mem.f32(a[0] + 4)),
        ..Ret::default()
    });
    e.register_double(CONTROLLER_START, |e, a| Ret {
        st0: f64::from(e.mem.f32(a[0] + 8)),
        ..Ret::default()
    });
    e.register_double(FLOAT_MAX, |_, a| Ret {
        st0: f64::from(f32::from_bits(a[0]).max(f32::from_bits(a[1]))),
        ..Ret::default()
    });
    e.register_double(0x0320_0100, |e, a| Ret {
        eax: e.mem.u32(a[0] + 8),
        ..Ret::default()
    });
    e.register_double(CHILD_COUNT, |e, a| Ret {
        eax: e.mem.u32(a[0]),
        ..Ret::default()
    });
    e.register_double(CHILD_AT, |e, a| Ret {
        eax: e.mem.u32(a[0] + 4 + 4 * a[1]),
        ..Ret::default()
    });
    let make = |e: &mut Engine, end: f32, start: f32, node: u32| {
        let o = b066_object(e, &[(0xc, 0x0320_0100)]);
        let controller = e.mem.alloc(12);
        e.mem.set_f32(controller + 4, end);
        e.mem.set_f32(controller + 8, start);
        e.mem.set_u32(o + 4, controller);
        e.mem.set_u32(o + 8, node);
        o
    };
    let child = make(e, 9.0, 1.0, 0);
    let node = e.mem.alloc(12);
    e.mem.set_u32(node, 2);
    e.mem.set_u32(node + 4, 0);
    e.mem.set_u32(node + 8, child);
    let root = make(e, 3.0, 1.0, node);
    if stage == 0 {
        return args![0u32, root].to_vec();
    }

    e.call(0x0068_9840, &args![0u32, root]);
    let lone = make(e, 3.0, 1.0, 0);
    args![0u32, lone].to_vec()
}

fn prepare_emitters_are_turned_half_about_y(e: &mut Engine) -> Vec<u32> {
    e.map(PI_FLOAT, 4);
    e.mem.set_f32(PI_FLOAT, std::f32::consts::PI);
    let items = e.mem.alloc(8);
    e.mem.set_u32(items, 0x5100);
    e.mem.set_u32(items + 4, 0);
    e.register_double(EFFECT_ARRAY_SIZE, |_, _| Ret {
        eax: 2,
        ..Ret::default()
    });
    e.register_double(EMITTER_ARRAY_AT, move |_, a| Ret {
        eax: items + 4 * a[1],
        ..Ret::default()
    });
    b066_answer(e, PARENT, 0x5200);
    b066_answer(e, WORLD_TRANSFORM, 0x5300);
    b066_answer(e, NI_MATRIX3_MULTIPLY, 0x5400);
    quiet_all(
        e,
        &[
            INIT_EMITTER_ARRAY,
            COLLECT,
            ARRAY_DESTROY,
            NI_MATRIX3_INVERSE,
            MATRIX_INIT,
            NI_MATRIX3_MAKE_Y_ROTATION,
            SET_ROTATE,
        ],
    );
    args![0x5000u32, 0x5500u32].to_vec()
}

fn prepare_update_returns_true_while_the_effect_is_alive(e: &mut Engine) -> Vec<u32> {
    let (decal, _property, _) = update_scene(e, 5.0);
    e.mem.set_u32(0x0110_6000, 1);
    args![decal, 0.016f32].to_vec()
}

fn prepare_update_fades_the_material_after_expiry(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (decal, _property, _) = update_scene(e, 10.25);
    if stage == 0 {
        return args![decal, 0.016f32].to_vec();
    }

    e.call(0x0068_c8e0, &args![decal, 0.016f32]);

    args![decal, 0.016f32].to_vec()
}

fn prepare_update_removes_the_decal_after_the_fade(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (decal, _property, _parent) = update_scene(e, 11.5);
    if stage == 0 {
        return args![decal, 0.016f32].to_vec();
    }

    e.call(0x0068_c8e0, &args![decal, 0.016f32]);

    let (decal, _property, _) = update_scene(e, 11.0);
    if stage == 1 {
        return args![decal, 0.016f32].to_vec();
    }

    e.call(0x0068_c8e0, &args![decal, 0.016f32]);

    let (decal, _, _) = update_scene(e, 12.0);
    let shape = e.get(decal, Decal::sp3D).addr();
    e.mem.set_u32(shape + 0x18, 0);
    args![decal, 0.016f32].to_vec()
}

fn prepare_update_without_a_shape_returns_the_base_result(e: &mut Engine) -> Vec<u32> {
    let (decal, _, _) = update_scene(e, 12.0);
    e.set(decal, Decal::sp3D, Ptr::NULL);
    args![decal, 0.016f32].to_vec()
}

fn prepare_make_needs_a_cell_and_adds_the_effect(e: &mut Engine, stage: u32) -> Vec<u32> {
    make_engine(e, 0);

    let words = [0u32, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    if stage == 0 {
        return (words).to_vec();
    }

    e.call(0x0068_90b0, &words);

    let block = e.mem.alloc(0x74);
    b066_answer(e, NI_ALLOCATE, block);
    e.register_double(REAL, |_, _| Ret {
        st0: 0.5,
        ..Ret::default()
    });
    b066_answer(e, GET_ROTATION_Z_TO_VECTOR_TRANSPOSE, 0x4400);
    quiet_all(
        e,
        &[
            MATRIX_INIT,
            MATRIX,
            NI_MATRIX3_MULTIPLY,
            PROCESS_LISTS_ADD_TEMP_EFFECT,
        ],
    );
    b066_answer(e, CELL_NODE, 0x4500);
    let words = [
        0x4000u32,
        1.5f32.to_bits(),
        0x4100,
        1,
        2,
        3,
        4,
        5,
        6,
        2.0f32.to_bits(),
        7,
        0x4200,
    ];
    (words).to_vec()
}

fn prepare_destructor_detaches_a_non_permanent_shape(e: &mut Engine) -> Vec<u32> {
    destructor_engine(e);
    let decal = new_decal(e);
    let shape = e.mem.alloc(0x40);
    let parent = e.mem.alloc(0x40);
    e.mem.set_u32(shape + 0x18, parent);
    e.put_vtable(0x0110_0000, &[0u32; 59]);
    e.mem.set_u32(0x0110_0000 + 0xe8, 0x0060_e8e8);
    e.mem.set_u32(parent, 0x0110_0000);
    noops(e, &[0x0060_e8e8]);
    e.set(decal, Decal::sp3D, Ptr::new(shape));
    e.set(decal, Decal::spTargetNode, Ptr::new(0x77));
    e.set(decal, Decal::pParentNode, Ptr::new(0x88));
    e.set(decal, Decal::bValidDecal, true);
    e.set_global(VALID_DECAL_COUNT, 5u32);
    args![decal].to_vec()
}

fn prepare_destructor_leaves_the_shape_of_a_permanent_decal(e: &mut Engine) -> Vec<u32> {
    destructor_engine(e);
    let decal = new_decal(e);
    e.set(decal, Decal::sp3D, Ptr::new(0x9900));
    e.set(decal, Decal::bPermanent, true);
    e.set_global(VALID_DECAL_COUNT, 5u32);
    args![decal].to_vec()
}

fn prepare_clip_against_a_plane_adds_the_crossing_points(e: &mut Engine) -> Vec<u32> {
    decal_engine(e);
    let plane = e.mem.alloc(16);
    write_points(e, plane, &[[1.0, 0.0, 0.0]]);
    e.mem.set_f32(plane + 12, 0.0);
    let (indices, vertices, normals) = polygon(
        e,
        &[10, 11, 12],
        &[[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [1.0, 1.0, 0.0]],
    );
    let (out_indices, out_vertices, out_normals) = polygon(e, &[0; 8], &[[0.0; 3]; 8]);
    args![
        plane,
        3i32,
        indices,
        vertices,
        normals,
        out_indices,
        out_vertices,
        out_normals
    ]
    .to_vec()
}

fn prepare_clip_against_a_plane_keeps_or_drops_whole_polygons(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    decal_engine(e);
    let plane = e.mem.alloc(16);
    write_points(e, plane, &[[1.0, 0.0, 0.0]]);
    let (indices, vertices, normals) = polygon(
        e,
        &[1, 2, 3],
        &[[1.0, 0.0, 0.0], [2.0, 0.0, 0.0], [3.0, 1.0, 0.0]],
    );
    let (out_indices, out_vertices, out_normals) = polygon(e, &[0; 4], &[[0.0; 3]; 4]);
    let args_of = |p: u32, i: u32, v: u32, n: u32| {
        args![p, 3i32, i, v, n, out_indices, out_vertices, out_normals]
    };
    if stage == 0 {
        return (args_of(plane, indices, vertices, normals)).to_vec();
    }

    e.call(0x0068_d820, &args_of(plane, indices, vertices, normals));

    let (back_indices, back_vertices, back_normals) = polygon(
        e,
        &[1, 2, 3],
        &[[-1.0, 0.0, 0.0], [-2.0, 0.0, 0.0], [-3.0, 1.0, 0.0]],
    );
    (args_of(plane, back_indices, back_vertices, back_normals)).to_vec()
}

fn prepare_clean_up_memory_returns_temporary_arrays_of_an_invalid_decal(
    e: &mut Engine,
) -> Vec<u32> {
    decal_engine(e);
    let decal = new_decal(e);
    let arrays: Vec<u32> = (0..5).map(|_| e.mem.alloc(16)).collect();
    let map = e.mem.alloc(16);
    for (field, array) in [
        Decal::pTempVertexArray,
        Decal::pTempNormalArray,
        Decal::pTempTexcoordArray,
        Decal::pTempColorArray,
        Decal::pTempIndexArray,
    ]
    .iter()
    .zip(&arrays)
    {
        e.set(decal, *field, Ptr::new(*array));
    }
    e.set(decal, Decal::pOldToNewIndexArray, Ptr::new(map));

    let table = decal.addr() + 0xf8;
    e.call(0x0068_eb00, &args![table]);
    let first = e.mem.alloc(16);
    let second = e.mem.alloc(16);
    for vertex in [first, second] {
        let holder = e.mem.alloc(4);
        e.mem.set_u32(holder, vertex);
        e.call(ARRAY_APPEND, &args![table, holder]);
    }
    args![decal].to_vec()
}

fn prepare_clean_up_memory_keeps_the_arrays_of_a_valid_decal(e: &mut Engine) -> Vec<u32> {
    decal_engine(e);
    let decal = new_decal(e);
    let array = e.mem.alloc(16);
    e.set(decal, Decal::pTempVertexArray, Ptr::new(array));
    e.set(decal, Decal::bValidDecal, true);
    e.call(0x0068_eb00, &args![decal.addr() + 0xf8]);
    args![decal].to_vec()
}

fn prepare_unload_releases_the_effect_and_associated_models(e: &mut Engine) -> Vec<u32> {
    let item = states(e, (1, 0), (1, 0));
    let (_first, second) = settings_of(e, item);

    let associated = e.mem.alloc(0x50);
    e.mem.set_u32(associated + 0x3c, MODEL_TABLE);
    e.mem.set_u32(associated + 0x40, 3);
    e.mem.set_u32(associated + 0x44, 0x7700);
    e.mem.set_u32(second + 8, 0x0001_0000);
    e.mem.set_u32(second + 0x60, associated);
    args![item, 0x101u32].to_vec()
}

fn prepare_unload_skips_releases_while_loading_and_needs_a_loaded_item(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let item = states(e, (0, 1), (1, 0));
    if stage == 0 {
        return args![item, 0u32].to_vec();
    }

    e.call(0x0040_b800, &args![item, 0u32]);

    let item = states(e, (0, 0), (1, 0));
    args![item, 0u32].to_vec()
}

fn prepare_unload_releases_biped_and_default_models_and_uncounts(e: &mut Engine) -> Vec<u32> {
    let item = states(e, (1, 0), (1, 0));
    let (first, second) = settings_of(e, item);

    e.mem.set_u32(first + 8, 0x0002_0000);
    e.mem.set_u32(first + 0x60, 0x7000);
    e.register_double(BIPED_MODEL_BY_INDEX, |_, a| (a[0] + a[1]).into_ret());

    e.mem.set_u32(second + 8, 0x0004_0000);
    e.mem.set_u32(second + 0x60, 0x7100);
    e.register_double(SETTING_UNLOAD, |e, a| {
        e.mem.set_u8(a[0] + 0x32, 0);
        Ret::default()
    });
    let list = e.mem.alloc(8);
    let tail = e.mem.alloc(8);
    e.mem.set_u32(list, 0x7200);
    e.mem.set_u32(list + 4, tail);
    e.mem.set_u32(tail, 0x7300);
    answer(e, BUILD_DEFAULT_MODEL_LIST, list);
    e.register_double(RT_DYNAMIC_CAST, |_, a| {
        (if a[3] == RTTI_CAST_FOR_40000_SECOND {
            0
        } else {
            a[0]
        })
        .into_ret()
    });
    args![item, 0u32].to_vec()
}

fn prepare_finish_takes_the_magnitude_back(e: &mut Engine) -> Vec<u32> {
    let Fixture {
        effect,
        target: _,
        flags,
    } = fixture(e);
    flags.set(2);
    set_which(e, effect, 7);
    e.set(effect, ActiveEffect::fMagnitude, 10.0);
    returns(e, ACTOR_SLOT_22C, 1);
    returns(e, OWNER_SLOT_VALUE, 3);
    args![effect].to_vec()
}

fn prepare_clip_polygon_visits_the_planes_in_order(e: &mut Engine) -> Vec<u32> {
    decal_engine(e);
    let decal = new_decal(e);
    set_box_planes(e, decal);
    let (indices, vertices, normals) = polygon(
        e,
        &[10, 11, 12],
        &[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
    );
    let (out_indices, out_vertices, out_normals) = polygon(e, &[0; 12], &[[0.0; 3]; 12]);
    args![
        decal,
        3i32,
        indices,
        vertices,
        normals,
        out_indices,
        out_vertices,
        out_normals
    ]
    .to_vec()
}

fn prepare_clip_polygon_cuts_and_gives_up(e: &mut Engine, stage: u32) -> Vec<u32> {
    decal_engine(e);
    let decal = new_decal(e);
    set_box_planes(e, decal);
    let (out_indices, out_vertices, out_normals) = polygon(e, &[0; 12], &[[0.0; 3]; 12]);

    let (indices, vertices, normals) = polygon(
        e,
        &[10, 11, 12],
        &[[0.0, 0.0, 0.0], [3.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
    );
    if stage == 0 {
        return args![
            decal,
            3i32,
            indices,
            vertices,
            normals,
            out_indices,
            out_vertices,
            out_normals
        ]
        .to_vec();
    }

    let _ = e
        .call(
            0x0068_d660,
            &args![
                decal,
                3i32,
                indices,
                vertices,
                normals,
                out_indices,
                out_vertices,
                out_normals
            ],
        )
        .i32();

    let _ = points(e, out_vertices, 4);

    let (indices, vertices, normals) = polygon(
        e,
        &[10, 11, 12],
        &[[-3.0, 0.0, 0.0], [-4.0, 0.0, 0.0], [-3.0, 1.0, 0.0]],
    );
    args![
        decal,
        3i32,
        indices,
        vertices,
        normals,
        out_indices,
        out_vertices,
        out_normals
    ]
    .to_vec()
}

fn prepare_not_loading_preloads_and_unloads(e: &mut Engine) -> Vec<u32> {
    engine(e);
    e.register_double(MAGIC_ITEM_IS_LOADING, |_, _| Ret::default());
    e.register_double(MAGIC_ITEM_GET_AV_EFFECT, |_, _| Ret::default());
    let item: Ptr = Ptr::new(e.mem.alloc(0x20));
    args![item].to_vec()
}

fn prepare_default_models_and_animations(e: &mut Engine) -> Vec<u32> {
    engine(e);
    e.register_double(MAGIC_ITEM_GET_AV_EFFECT, |_, _| Ret::default());
    let creature = e.mem.alloc(0x200);
    e.register_double(RT_DYNAMIC_CAST, move |_, a| {
        if a[3] == RTTI_CAST_FOR_40000_FIRST {
            Ret::default()
        } else {
            creature.into_ret()
        }
    });
    let model_path = finished_loading_put_text(e, "creatures\\dog\\Skeleton.nif");
    model_with_path(e, creature + 0xdc, model_path);
    let extra = finished_loading_put_text(e, "head.nif");
    let names = node_list(e, &[extra, 0]);
    e.mem.set_u32(creature + 0x118, names);
    let special = finished_loading_put_text(e, "idle.kf");
    let special_list = node_list(e, &[special]);
    e.mem.set_u32(creature + 0xc8, special_list);
    e.register_double(MEMBER_LIST_AT_4, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(MODEL, |_, _| Ret::default());
    e.register_double(STRING_COPY, |e, a| {
        let source = e.mem.cstr(a[2]);
        e.mem.write(a[0], &source);
        e.mem.set_u8(a[0] + source.len() as u32, 0);
        Ret::default()
    });
    e.register_double(STRING_APPEND, |e, a| {
        let start = a[0] + e.mem.cstr(a[0]).len() as u32;
        let source = e.mem.cstr(a[2]);
        e.mem.write(start, &source);
        e.mem.set_u8(start + source.len() as u32, 0);
        Ret::default()
    });
    e.register_double(CRT_STRRCHR, |e, a| {
        let bytes = e.mem.cstr(a[0]);
        match bytes.iter().rposition(|b| u32::from(*b) == a[1]) {
            Some(i) => (a[0] + i as u32).into_ret(),
            None => Ret::default(),
        }
    });
    e.register_double(CRT_STRNICMP, |e, a| {
        let left = e.mem.cstr(a[0]);
        let right = e.mem.cstr(a[1]);
        let n = a[2] as usize;
        let same = left
            .iter()
            .take(n)
            .map(u8::to_ascii_lowercase)
            .eq(right.iter().take(n).map(u8::to_ascii_lowercase));
        u32::from(!same).into_ret()
    });
    let kf = finished_loading_put_text(e, "skeleton.kf");
    let kf_list = node_list(e, &[kf]);
    e.register_double(MODEL_LOADER_BUILD_KF_LIST, move |_, _| kf_list.into_ret());
    e.register_double(FREE_BLOCK, |_, _| Ret::default());
    e.register_double(FILENAME_LIST_CLEAR, |_, _| Ret::default());
    e.register_double(FILENAME_LIST_DESTROY, |_, _| Ret::default());
    e.register_double(ANIMATION_HAS_KF_FILES, |_, _| 1u32.into_ret());
    e.map(0x0101_3000, 0x1000);
    e.mem.write(SPECIAL_ANIMS_TEXT, b"SpecialAnims\0");
    e.mem.write(SPECIAL_ANIMS_SEPARATOR_TEXT, b"\\\0");
    e.mem.write(SKELETON_TEXT, b"Skeleton\0");
    let loaded = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let seen = loaded.clone();
    e.register_double(MODEL_LOADER_LOAD_KF, move |e, a| {
        seen.borrow_mut().push(finished_loading_text(e, a[1]));
        Ret::default()
    });
    let item = finished_loading_item_with_setting(e, 0x0004_0000, 2, creature);
    args![item].to_vec()
}

fn prepare_resize_moves_the_arrays_to_exact_blocks(e: &mut Engine) -> Vec<u32> {
    decal_engine(e);
    let decal = new_decal(e);
    e.set(decal, Decal::iDecalVertexCount, 2);
    e.set(decal, Decal::iDecalTriangleCount, 1);
    let temp_vertices = e.mem.alloc(24);
    write_points(e, temp_vertices, &[[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);
    let temp_normals = e.mem.alloc(24);
    write_points(e, temp_normals, &[[0.0, 0.0, 1.0], [0.0, 1.0, 0.0]]);
    let temp_texcoords = e.mem.alloc(16);
    e.mem.set_f32(temp_texcoords + 12, 0.75);
    let temp_colors = e.mem.alloc(32);
    e.mem.set_f32(temp_colors + 28, 0.5);
    let temp_indices = e.mem.alloc(16);
    for (i, v) in [7u16, 8, 9].iter().enumerate() {
        e.mem.set_u16(temp_indices + 2 * i as u32, *v);
    }
    e.set(decal, Decal::pTempVertexArray, Ptr::new(temp_vertices));
    e.set(decal, Decal::pTempNormalArray, Ptr::new(temp_normals));
    e.set(decal, Decal::pTempTexcoordArray, Ptr::new(temp_texcoords));
    e.set(decal, Decal::pTempColorArray, Ptr::new(temp_colors));
    e.set(decal, Decal::pTempIndexArray, Ptr::new(temp_indices));
    args![decal].to_vec()
}

fn prepare_preload_only_tells_the_loader_when_the_item_is_not_ready(e: &mut Engine) -> Vec<u32> {
    let (_loaded, _) = rig(e, 0x9000);
    let this = item_with_setting(e, 0, 0);
    args![this, 0u8].to_vec()
}

fn prepare_preload_force_skips_the_state_checks_and_loads_the_effect_model(
    e: &mut Engine,
) -> Vec<u32> {
    let (_loaded, _) = rig(e, 0);
    let effect = e.mem.alloc(0x40);
    put_model(e, effect + 0x18, "effect.nif");
    e.register_double(MAGIC_ITEM_GET_AV_EFFECT, move |_, _| effect.into_ret());
    let this = e.mem.alloc(0x20);
    args![this, 1u8].to_vec()
}

fn prepare_preload_a_model_without_a_path_is_not_loaded(e: &mut Engine) -> Vec<u32> {
    let (_loaded, _) = rig(e, 0);
    let effect = e.mem.alloc(0x40);
    put_model(e, effect + 0x18, "");
    e.register_double(MAGIC_ITEM_GET_AV_EFFECT, move |_, _| effect.into_ret());
    let this = e.mem.alloc(0x20);
    args![this, 1u8].to_vec()
}

fn prepare_preload_an_item_that_is_only_loading_counts_the_effect_without_loading(
    e: &mut Engine,
) -> Vec<u32> {
    let (_loaded, _) = rig(e, 0);
    let effect = e.mem.alloc(0x40);
    put_model(e, effect + 0x18, "effect.nif");
    e.register_double(MAGIC_ITEM_GET_AV_EFFECT, move |_, _| effect.into_ret());
    e.register_double(MAGIC_ITEM_IS_LOADING, |_, _| 1u32.into_ret());
    let this = item_with_setting(e, 0x0004_0000, 0);
    args![this, 0u8].to_vec()
}

fn prepare_preload_counters_decide_whether_the_setting_is_counted(e: &mut Engine) -> Vec<u32> {
    for (positive, negative, _counted) in [(0u32, 0u32, true), (1, 0, false), (0, 1, false)] {
        let (_, _) = rig(e, 0);
        e.register_double(SETTING_COUNTER_POSITIVE, move |_, _| positive.into_ret());
        e.register_double(SETTING_COUNTER_NEGATIVE, move |_, _| negative.into_ret());
        let this = item_with_setting(e, 0x0004_0000, 0);
        e.call(0x0040_a420, &args![this, 1u8]);
    }

    let (_, _) = rig(e, 0);
    let this = item_with_setting(e, 0x0001_0000, 0);
    args![this, 1u8].to_vec()
}

fn prepare_preload_a_setting_that_does_not_qualify_is_skipped(e: &mut Engine) -> Vec<u32> {
    let (_loaded, _) = rig(e, 0);
    e.register_double(EFFECT_SETTING_QUALIFIES, |_, _| Ret::default());
    let this = item_with_setting(e, 0x0004_0000, 0x1234);
    args![this, 1u8].to_vec()
}

fn prepare_preload_walks_the_whole_list_and_checks_it_is_not_empty_once(
    e: &mut Engine,
) -> Vec<u32> {
    let (_, _) = rig(e, 0);
    let this = item_with_setting(e, 0, 0);

    let second_container = e.mem.alloc(0x20);
    let second_item = e.mem.alloc(0x20);
    let second_setting = e.mem.alloc(0x80);
    e.mem.set_u32(second_container + 4, second_item);
    e.mem.set_u32(second_item + 0x14, second_setting);
    e.mem.set_u32(this + 0x14, second_container + 4);
    args![this, 1u8].to_vec()
}

fn prepare_preload_flag_0x10000_loads_the_model_of_the_cast_form(e: &mut Engine) -> Vec<u32> {
    let (_loaded, _) = rig(e, 0);
    let form = e.mem.alloc(0x100);
    put_model(e, form + 0x3c, "weapon.nif");
    e.register_double(RT_DYNAMIC_CAST, move |_, a| {
        if a[3] == RTTI_CAST_FOR_10000 { a[0] } else { 0 }.into_ret()
    });
    let this = item_with_setting(e, 0x0001_0000, form);
    args![this, 1u8].to_vec()
}

fn prepare_preload_a_failed_cast_loads_nothing(e: &mut Engine) -> Vec<u32> {
    let (_loaded, _) = rig(e, 0);
    e.register_double(RT_DYNAMIC_CAST, |_, _| Ret::default());
    let this = item_with_setting(e, 0x0007_0000, 0x5555);
    args![this, 1u8].to_vec()
}

fn prepare_preload_flag_0x20000_loads_both_biped_models(e: &mut Engine) -> Vec<u32> {
    let (_loaded, _) = rig(e, 0);
    let form = e.mem.alloc(0x100);
    e.register_double(RT_DYNAMIC_CAST, move |_, a| {
        if a[3] == RTTI_CAST_FOR_20000 { a[0] } else { 0 }.into_ret()
    });
    let male = put_text(e, "male.nif");
    let female = put_text(e, "female.nif");
    e.register_double(BIPED_MODEL_BY_INDEX, move |_, a| {
        [male, female][a[1] as usize].into_ret()
    });
    let this = item_with_setting(e, 0x0002_0000, form);
    args![this, 1u8].to_vec()
}

fn prepare_preload_flag_0x40000_loads_the_default_models_and_frees_the_list(
    e: &mut Engine,
) -> Vec<u32> {
    let (_loaded, _) = rig(e, 0);
    let form = e.mem.alloc(0x100);
    e.register_double(RT_DYNAMIC_CAST, move |_, a| {
        if a[3] == RTTI_CAST_FOR_40000_FIRST {
            a[0]
        } else {
            0
        }
        .into_ret()
    });
    let second = e.mem.alloc(8);
    let first = e.mem.alloc(8);
    let first_path = put_text(e, "head.nif");
    let second_path = put_text(e, "hair.nif");
    e.mem.set_u32(first, first_path);
    e.mem.set_u32(first + 4, second);
    e.mem.set_u32(second, second_path);
    e.register_double(BUILD_DEFAULT_MODEL_LIST, move |_, _a| first.into_ret());
    e.register_double(FILENAME_LIST_CLEAR, |_, _| Ret::default());
    e.register_double(FILENAME_LIST_DESTROY, |_, _| Ret::default());
    let this = item_with_setting(e, 0x0004_0000, form);
    args![this, 1u8].to_vec()
}

fn prepare_preload_flag_0x40000_without_a_list_still_clears_it(e: &mut Engine) -> Vec<u32> {
    let (_loaded, _) = rig(e, 0);
    let form = e.mem.alloc(0x100);
    e.register_double(RT_DYNAMIC_CAST, move |_, a| {
        if a[3] == RTTI_CAST_FOR_40000_FIRST {
            a[0]
        } else {
            0
        }
        .into_ret()
    });
    e.register_double(BUILD_DEFAULT_MODEL_LIST, |_, _| Ret::default());
    e.register_double(FILENAME_LIST_CLEAR, |_, _| Ret::default());
    e.register_double(FILENAME_LIST_DESTROY, |_, _| Ret::default());
    let this = item_with_setting(e, 0x0004_0000, form);
    args![this, 1u8].to_vec()
}

fn prepare_preload_the_last_arm_loads_the_model_its_files_and_the_animations(
    e: &mut Engine,
) -> Vec<u32> {
    let (_loaded, _animations) = rig(e, 0);
    let (form, _freed) = rig_last_arm(
        e,
        "actors\\skeleton\\Skeleton.nif",
        &["a.nif", "b.nif"],
        &["idle.kf", "walk.kf"],
        &["x.kf", "y.kf"],
        true,
    );
    let this = item_with_setting(e, 0x0004_0000, form);
    args![this, 1u8].to_vec()
}

fn prepare_preload_the_last_arm_skips_what_does_not_apply(e: &mut Engine) -> Vec<u32> {
    let (_loaded, _animations) = rig(e, 0);
    let (form, _freed) = rig_last_arm(
        e,
        "actors\\skeleton\\Other.nif",
        &[],
        &["idle.kf"],
        &["x.kf"],
        false,
    );
    let this = item_with_setting(e, 0x0004_0000, form);
    args![this, 1u8].to_vec()
}

fn prepare_start_applies_now_and_kills_a_spent_target(e: &mut Engine) -> Vec<u32> {
    let Fixture {
        effect,
        target: _,
        flags,
    } = fixture(e);
    flags.set(2);
    set_which(e, effect, 7);
    e.set(effect, ActiveEffect::fMagnitude, -5.0);
    e.set(effect, ActiveEffect::pCaster, 0x99);
    returns_float(e, OWNER_SLOT_FLOAT, 0.5);
    returns(e, ACTOR_KILL, 0);
    args![effect].to_vec()
}

fn prepare_falloff_between_limits(e: &mut Engine) -> Vec<u32> {
    formula_engine(
        e,
        &[
            (FALLOFF_FLOOR, 0.5),
            (FALLOFF_FIRST_FACTOR, 3.0),
            (FALLOFF_SECOND_FACTOR, 5.0),
            (FALLOFF_MULTIPLIER, 2.0),
        ],
    );

    e.register_double(DURATION_TERM, |_, a| Ret {
        st0: f64::from(f32::from_bits(a[0])) * f64::from(f32::from_bits(a[1])),
        ..Ret::default()
    });

    let words = args![3.0f32, 8.0f32, 4.0f32, 9.0f32, 0u32, 1.0f32, 0u32];
    (words).to_vec()
}

fn prepare_modify_actor_value_routes(e: &mut Engine) -> Vec<u32> {
    let Fixture {
        effect,
        target: _,
        flags: _,
    } = fixture(e);
    returns(e, PRINT, 0);
    args![effect, 0u32, 1.0f32, 5i32].to_vec()
}

fn prepare_constructor_builds_the_members_and_loads_the_add_ons(e: &mut Engine) -> Vec<u32> {
    hit_effect_rig(e);
    let player = object(e, 0x70);
    e.set_global(PLAYER, player);
    e.set_global(MODEL_LOADER, 0x4400u32);
    e.register_double(PLAYER_NODE, |_, _| 0x5500u32.into_ret());
    e.register_double(QUERY, |_, _| 0x100u32.into_ret());
    e.register_double(MAGIC_ITEM_GET_AV_EFFECT, |_, a| (a[0] + 1).into_ret());

    let shader = e.mem.alloc(0x120);
    let source = e.mem.alloc(0x40);
    e.mem.set_u32(shader + 0x10c, source);
    let data = e.mem.alloc(8);
    e.mem.set_u32(data + 4, 0x7700);
    e.mem.set_u32(source + 0x1c, data);
    let setting = e.mem.alloc(0x80);
    e.mem.set_u32(setting + 0x78, shader);
    e.register_double(MAGIC_ITEM_GET_AV_EFFECT, move |_, _| setting.into_ret());
    let effect = e.mem.alloc(0x10);
    let this = e.mem.alloc(0x6c);
    e.mem.set_u32(this + 0x1c, player);
    args![this, 0x11u32, effect].to_vec()
}

fn prepare_debris_clones_or_caches_then_places_the_node(e: &mut Engine, stage: u32) -> Vec<u32> {
    setup_world(e);
    debris_list(e);
    e.register_double(POINTER_GET, |_, _| 0x5000u32.into_ret());
    e.register_double(GETTER, |_, _| 0x6000u32.into_ret());
    let target = e.mem.alloc(4);
    let mut slots = vec![0u32; 0x38];
    slots[0x37] = 0x0322_10dc;
    e.put_vtable(0x0322_0000, &slots);
    e.mem.set_u32(target, 0x0322_0000);
    e.register_double(0x0322_10dc, quiet);
    e.register_double(0x0054_97a0, move |_, _| target.into_ret());
    let this = e.mem.alloc(0x24);

    let mut own = vec![0u32; 0x27];
    own[0x26] = 0x0323_1098;
    e.put_vtable(0x0323_0000, &own);
    e.mem.set_u32(this, 0x0323_0000);
    e.register_double(0x0323_1098, |_, _| 0u32.into_ret());
    e.mem.set_u32(this + 0x1c, 0xf1);
    e.mem.set_u8(this + 0x20, 1);

    let words = args![this, 1u32, 2u32, 3u32, 4u32, 5u32, 0x7f80_0003u32, 0x100u32];
    if stage == 0 {
        return (words).to_vec();
    }

    e.call(0x0068_2d10, &words);
    let _ = e.mem.u32(DEBRIS_LIST + 4);

    e.set_global(0x011d_ea10, 0x0cac_0000u32);
    e.mem.set_u8(this + 0x20, 0);

    let words = args![this, 1u32, 2u32, 3u32, 4u32, 5u32, 0u32, 1u32];
    (words).to_vec()
}

fn prepare_clip_mesh_adds_the_facing_triangle(e: &mut Engine) -> Vec<u32> {
    let (decal, geometry) = processing_scene(e);
    set_box_planes(e, decal);
    args![decal, geometry].to_vec()
}

fn prepare_clip_mesh_gives_the_clipped_polygon_nine_index_words(e: &mut Engine) -> Vec<u32> {
    let (decal, geometry) = processing_scene(e);
    set_box_planes(e, decal);
    args![decal, geometry].to_vec()
}

fn prepare_clip_mesh_flips_odd_strip_triangles_and_skips_degenerate_ones(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (decal, geometry) = processing_scene(e);
    set_box_planes(e, decal);

    let strip_data = e.mem.u32(geometry + 0xe8);
    let strip = e.mem.u32(strip_data + 0x4c);
    for (i, index) in [0u16, 1, 2, 0, 0].iter().enumerate() {
        e.mem.set_u16(strip + 2 * i as u32, *index);
    }
    e.mem.set_u16(geometry + 0xec, 3);
    if stage == 0 {
        return args![decal, geometry].to_vec();
    }

    e.call(0x0068_d230, &args![decal, geometry]);

    let (decal, geometry) = processing_scene(e);
    set_box_planes(e, decal);
    let strip_data = e.mem.u32(geometry + 0xe8);
    let strip = e.mem.u32(strip_data + 0x4c);
    for (i, index) in [1u16, 1, 0, 2].iter().enumerate() {
        e.mem.set_u16(strip + 2 * i as u32, *index);
    }
    e.mem.set_u16(geometry + 0xec, 2);
    args![decal, geometry].to_vec()
}

fn prepare_clip_mesh_ignores_triangles_facing_away(e: &mut Engine) -> Vec<u32> {
    let (decal, geometry) = processing_scene(e);
    set_box_planes(e, decal);
    write_points(e, decal.addr() + 0x58, &[[0.0, 0.0, -1.0]]);
    args![decal, geometry].to_vec()
}

fn prepare_clip_mesh_reports_a_geometry_without_normals(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (decal, geometry) = processing_scene(e);
    set_box_planes(e, decal);
    e.mem.set_u32(geometry + 0xe4, 0);
    if stage == 0 {
        return args![decal, geometry].to_vec();
    }

    e.call(0x0068_d230, &args![decal, geometry]);

    let (decal, geometry) = processing_scene(e);
    set_box_planes(e, decal);
    e.mem.set_u32(geometry + 0xe8, 0);
    args![decal, geometry].to_vec()
}

fn prepare_clip_mesh_stops_when_the_decal_is_full(e: &mut Engine) -> Vec<u32> {
    let (decal, geometry) = processing_scene(e);
    set_box_planes(e, decal);
    e.set(decal, Decal::iDecalVertexCount, 0x1ff);
    args![decal, geometry].to_vec()
}

fn prepare_init_attaches_the_clone_and_starts_the_sequence(e: &mut Engine) -> Vec<u32> {
    let w = init_world(e, 1, 0, 0x5e9);
    let this = w.this;

    let effect = e.mem.alloc(8);
    e.mem.set_f32(effect + 4, 0.75);
    e.mem.set_u32(this + 0x18, effect);
    e.register_double(START_AGE, |e, a| f64::from(e.mem.f32(a[0] + 4)).into_ret());
    e.register_double(GET_EFFECT_OBJECT, |_, _| 0x7df1u32.into_ret());
    e.register_double(HAS_FLAGS, |_, _| 1u32.into_ret());
    ([this]).to_vec()
}

fn prepare_init_without_age_skips_the_phase_and_marks_finished(e: &mut Engine) -> Vec<u32> {
    let w = init_world(e, 1, 0, 0x5e9);
    let this = w.this;
    let effect = e.mem.alloc(8);
    e.mem.set_u32(this + 0x18, effect);
    e.register_double(START_AGE, |_, _| 0.0f64.into_ret());
    e.register_double(GET_EFFECT_OBJECT, |_, _| 0x7df1u32.into_ret());
    e.register_double(HAS_FLAGS, |_, _| 0u32.into_ret());
    ([this]).to_vec()
}

fn prepare_init_answers_false_early(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = init_world(e, 0, 0, 0x5e9);
    if stage == 0 {
        return ([w.this]).to_vec();
    }

    e.call(0x0081_c950, &[w.this]);

    let w = init_world(e, 1, 0, 0x5e9);
    let name = e.mem.u32(w.this + 0x2c);
    e.mem.set_u8(name, 0);
    if stage == 1 {
        return ([w.this]).to_vec();
    }

    e.call(0x0081_c950, &[w.this]);

    let w = init_world(e, 1, 0x6000, 0);
    if stage == 2 {
        return ([w.this]).to_vec();
    }

    e.call(0x0081_c950, &[w.this]);

    let w = init_world(e, 1, 0, 0);
    ([w.this]).to_vec()
}

fn prepare_init_records_third_person_for_the_player(e: &mut Engine) -> Vec<u32> {
    let w = init_world(e, 1, 0, 0x5e9);
    let target = e.mem.u32(w.this + 0x1c);
    e.mem.set_u32(MODEL_PLAYER, target);
    e.register_double(PLAYER_FLAG, |_, _| 1u32.into_ret());
    ([w.this]).to_vec()
}

fn prepare_attach_point_of_the_player_sets_the_first_flag(e: &mut Engine) -> Vec<u32> {
    hit_effect_rig(e);
    let player = object(e, 0x70);
    e.set_global(PLAYER, player);
    e.mem.set_u32(player + 0x40, 1);
    e.mem.set_u32(player + 0x44, 0x5600);
    e.register_double(RT_DYNAMIC_CAST, |_, a| a[0].into_ret());
    e.register_double(PLAYER_NODE, |_, a| (0x5500 + a[1]).into_ret());
    e.register_double(PLAYER_GET_BIPED, |_, _| 0x5800u32.into_ret());
    let this = e.mem.alloc(0x6c);
    e.mem.set_u32(this + 0x1c, player);
    let out = outputs(e);
    args![this, out, out + 1, out + 4, out + 8, out + 0xc].to_vec()
}

fn prepare_attach_point_of_another_object_measures_its_bound(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    hit_effect_rig(e);
    let target = object(e, 0x70);
    let node = object(e, 0x70);
    e.mem.set_u32(target + 0x44, node);
    e.register_double(FORM, |_, _| 0x5900u32.into_ret());
    e.register_double(RT_DYNAMIC_CAST, |_, a| {
        u32::from(a[2] == BOUND_OBJECT_RTTI)
            .wrapping_mul(a[0])
            .into_ret()
    });
    e.register_double(BOUND_RADIUS, |_, _| Ret {
        st0: 2.0,
        ..Ret::default()
    });
    e.register_double(POINT_LENGTH, |_, _| Ret {
        st0: 0.5,
        ..Ret::default()
    });
    let this = e.mem.alloc(0x6c);
    e.mem.set_u32(this + 0x1c, target);
    let out = outputs(e);
    if stage == 0 {
        return args![this, out, out + 1, out + 4, out + 8, out + 0xc].to_vec();
    }

    e.call(
        0x0082_0c10,
        &args![this, out, out + 1, out + 4, out + 8, out + 0xc],
    );

    e.register_double(BOUND_RADIUS, |_, _| Ret::default());
    args![this, out, out + 1, out + 4, out + 8, out + 0xc].to_vec()
}

fn prepare_attach_point_of_a_weapon_enchantment_hands_over_the_acquire_object(
    e: &mut Engine,
) -> Vec<u32> {
    hit_effect_rig(e);
    let target = object(e, 0x70);
    e.mem.set_u32(target + 0x40, 1);
    let acquired = object(e, 0x70);
    e.register_double(SAVED_ACQUIRE_OBJECT, move |_, _| acquired.into_ret());
    let this = e.mem.alloc(0x6c);
    e.mem.set_u32(this + 0x1c, target);
    e.mem.set_u8(this + 0x28, 1);
    let out = outputs(e);
    e.mem.set_u32(out + 8, 0xdead);
    args![this, out, out + 1, out + 4, out + 8, out + 0xc].to_vec()
}

fn prepare_constructor_copies_the_creation_info(e: &mut Engine, stage: u32) -> Vec<u32> {
    decal_engine(e);
    let decal = new_decal(e);
    let info = e.mem.alloc(0x80);
    write_points(e, info, &[[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);
    e.mem.set_u32(info + info::TARGET_NODE, 0x2000);
    e.mem.set_u32(info + info::TEXTURE_SET, 0x3000);
    e.mem.set_f32(info + info::WIDTH, 10.0);
    e.mem.set_f32(info + info::HEIGHT, 20.0);
    e.mem.set_f32(info + info::DEPTH, 30.0);
    e.mem.set_f32(info + info::ROTATION, 0.5);
    e.mem.set_u32(info + info::CELL, 0x4000);
    e.mem.set_f32(info + info::PARALLAX_SCALE, 0.25);
    e.mem.set_f32(info + info::SPECULAR, 0.75);
    e.mem.set_f32(info + info::ANGLE_DEGREES, 60.0);
    write_points(e, info + info::VERTEX_COLOR, &[[0.1, 0.2, 0.3]]);
    e.mem.set_u8(info + info::SUB_TEXTURE, 2);
    e.mem.set_u8(info + info::PERMANENT, 1);
    e.mem.set_u8(info + info::PARALLAX_OCCLUSION, 1);
    e.mem.set_u8(info + info::ALPHA_TESTING, 1);
    e.mem.set_u8(info + info::ALPHA_BLENDING, 1);
    e.mem.set_u8(info + info::PARALLAX_MAX_PASSES, 7);
    e.mem.set_u8(info + info::MODEL_SPACE, 1);
    e.mem.set_u8(info + info::FORCE_FADE, 1);
    e.mem.set_u8(info + info::TWO_SIDED, 1);

    noops(e, &[BASE_CONSTRUCT]);
    let setting = e.mem.alloc(4);
    e.mem.set_u32(setting, 50);
    e.register_double(SETTING_VALUE_GETTER, move |_, _| value(setting));
    e.register_double(0x004e_4470, |_, a| {
        float((f32::from_bits(a[0]) as f64).cos())
    });
    e.set_global(MAX_DECAL_COUNT, -1i32);
    if stage == 0 {
        return args![decal, 0x5000u32, 7.5f32, info].to_vec();
    }

    let _ = e.call(0x0068_ad20, &args![decal, 0x5000u32, 7.5f32, info]);

    let _ = decal.addr();

    e.mem.set_f32(info + info::ANGLE_DEGREES, 90.0);
    let other = new_decal(e);
    args![other, 0u32, 1.0f32, info].to_vec()
}

fn prepare_destructor_stops_the_shaders_and_releases_the_members(e: &mut Engine) -> Vec<u32> {
    hit_effect_rig(e);
    let player = object(e, 0x70);
    e.set_global(PLAYER, player);
    e.register_double(FORM_ID, |_, _| FIRE_SHADER_84A51.into_ret());
    e.register_double(PLAYER_NODE, |_, a| (0x5500 + a[1]).into_ret());
    e.register_double(NAME_STRING, |_, _| 0x6600u32.into_ret());
    e.register_double(STRING_LENGTH, |_, _| 4u32.into_ret());
    e.register_double(BS_AUDIO_INSTANCE, |_, _| 0x4300u32.into_ret());
    let this = e.mem.alloc(0x6c);
    e.mem.set_u32(this + 0x1c, player);
    e.mem.set_u32(player + 0x44, 0x5600);
    let shader = e.mem.alloc(0x120);
    e.mem.set_u32(this + 0x30, shader);
    e.mem.set_u32(this + 0x68, 0x7100);
    e.mem.set_u32(this + 0x48, 0x7200);
    array(e, this + 0x38, &[0x7300]);
    let parent = object(e, 0x70);
    let child = e.mem.alloc(0x20);
    e.mem.set_u32(child + 0x18, parent);
    array(e, this + 0x50, &[child]);
    args![this].to_vec()
}

fn prepare_init_stops_without_a_model(e: &mut Engine) -> Vec<u32> {
    make_engine(e, 0);
    let effect = e.mem.alloc(0x74);
    (init_words(effect, 0x100, 0)).to_vec()
}

fn prepare_init_places_and_attaches_the_loaded_object(e: &mut Engine) -> Vec<u32> {
    let (_model, parent) = init_engine(e, 1);
    let effect = e.mem.alloc(0x74);
    (init_words(effect, parent, 0)).to_vec()
}

fn prepare_init_passes_its_argument_words_by_address(e: &mut Engine) -> Vec<u32> {
    let (_, parent) = init_engine(e, 1);
    e.register_double(SET_TRANSLATE, |_e, _a| Ret::default());
    e.register_double(SET_ROTATE, |_e, _a| Ret::default());
    let effect = e.mem.alloc(0x74);
    (init_words(effect, parent, 0)).to_vec()
}

fn prepare_init_clones_a_shared_object_and_reads_the_cache_first(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (_, parent) = init_engine(e, 3);
    let effect = e.mem.alloc(0x74);
    if stage == 0 {
        return (init_words(effect, parent, 0)).to_vec();
    }

    e.call(0x0068_9310, &init_words(effect, parent, 0));

    let clone = b066_object(e, &[(0xc, NODE_SLOT)]);
    b066_answer(e, NI_OBJECT_CLONE, clone);
    if stage == 1 {
        return (init_words(effect, parent, 2)).to_vec();
    }

    e.call(0x0068_9310, &init_words(effect, parent, 2));

    e.mem.set_u32(PARTICLE_CACHE_OWNER, 0x4700);
    let cached = b066_object(e, &[(0xc, NODE_SLOT)]);
    e.register_double(TES_GET_UNUSED_CACHED_PARTICLE_OBJECT, move |e, a| {
        e.mem.set_u32(a[2], cached);
        Ret {
            eax: 1,
            ..Ret::default()
        }
    });
    (init_words(effect, parent, 1)).to_vec()
}

fn prepare_init_queues_the_attach_when_asked(e: &mut Engine) -> Vec<u32> {
    let (_model, parent) = init_engine(e, 1);
    b066_answer(e, TEST, 1);
    b066_answer(e, TASK_QUEUE, 0x4a00);
    b066_answer(e, TASK_QUEUE_QUEUE_NODE_ATTACH, 0);
    let effect = e.mem.alloc(0x74);
    (init_words(effect, parent, 0)).to_vec()
}

fn prepare_debug_box_is_loaded_once_and_named(e: &mut Engine, stage: u32) -> Vec<u32> {
    let DebugBox { decal, color, .. } = debug_box_scene(e);
    write_points(e, decal.addr() + 0x58, &[[0.0, 0.0, 1.0]]);
    if stage == 0 {
        return args![decal, color, false].to_vec();
    }

    e.call(0x0068_dea0, &args![decal, color, false]);
    let _ = calls_to(e, STREAM_LOAD);

    let _ = calls_to(e, FIXED_STRING_CONSTRUCT);

    args![decal, color, false].to_vec()
}

fn prepare_debug_box_is_skipped_when_the_file_cannot_be_loaded(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let DebugBox { decal, color, .. } = debug_box_scene(e);
    e.register_double(STREAM_LOAD, |_, _| value(0));
    if stage == 0 {
        return args![decal, color, false].to_vec();
    }

    e.call(0x0068_dea0, &args![decal, color, false]);

    e.register_double(STREAM_LOAD, |_, _| value(1));
    e.register_double(STREAM_ROOT_COUNT, |_, _| value(2));
    args![decal, color, false].to_vec()
}

fn prepare_debug_box_world_space_places_the_copy_with_the_decal(e: &mut Engine) -> Vec<u32> {
    let DebugBox { decal, color } = debug_box_scene(e);

    write_points(e, decal.addr() + 0x58, &[[0.0005, -0.0005, 1.0]]);
    args![decal, color, true].to_vec()
}

fn prepare_debug_box_without_the_flag_leaves_the_lighting_flag_alone(e: &mut Engine) -> Vec<u32> {
    let DebugBox { decal, color, .. } = debug_box_scene(e);
    write_points(e, decal.addr() + 0x58, &[[0.0, 0.0, 1.0]]);
    args![decal, color, false].to_vec()
}

fn prepare_debug_box_in_model_space_hangs_under_the_target(e: &mut Engine) -> Vec<u32> {
    let DebugBox { decal, color } = debug_box_scene(e);
    e.set(decal, Decal::bModelSpace, true);

    write_points(e, decal.addr() + 0x58, &[[0.0, 0.0, 0.0]]);
    write_points(e, decal.addr() + 0x40, &[[0.0, 0.0, 1.0]]);
    args![decal, color, false].to_vec()
}

fn prepare_process_geometry_builds_the_planes_and_the_shape(e: &mut Engine) -> Vec<u32> {
    let (decal, geometry) = processing_scene(e);
    args![decal, geometry].to_vec()
}

fn prepare_process_geometry_needs_a_geometry_of_the_right_class(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (decal, geometry) = processing_scene(e);
    if stage == 0 {
        return args![decal, 0u32].to_vec();
    }

    e.call(0x0068_b4c0, &args![decal, 0u32]);

    e.set(decal, Decal::bFinished, false);
    e.register_double(IS_KIND_OF, |_, _| value(0));
    args![decal, geometry].to_vec()
}

fn prepare_process_geometry_with_nothing_left_reports_and_finishes(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (decal, geometry) = processing_scene(e);

    write_points(e, decal.addr() + 0x40, &[[0.0, 0.0, -1.0]]);
    e.mem.set_u8(DIAGNOSTICS_SETTING + 4, 1);
    if stage == 0 {
        return args![decal, geometry].to_vec();
    }

    e.call(0x0068_b4c0, &args![decal, geometry]);

    let (decal, geometry) = processing_scene(e);
    write_points(e, decal.addr() + 0x40, &[[0.0, 0.0, -1.0]]);
    args![decal, geometry].to_vec()
}

fn prepare_process_geometry_in_model_space_uses_the_local_rotation(e: &mut Engine) -> Vec<u32> {
    let (decal, geometry) = processing_scene(e);
    e.set(decal, Decal::bModelSpace, true);

    let turned = [0.0f32, 1.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
    for (i, v) in turned.iter().enumerate() {
        e.mem.set_f32(geometry + 0x34 + 4 * i as u32, *v);
    }
    write_points(e, decal.addr() + 0x34, &[[2.0, 0.0, 0.0], [1.0, 0.0, 0.0]]);
    args![decal, geometry].to_vec()
}

fn prepare_process_geometry_divides_the_size_by_the_world_scale(e: &mut Engine) -> Vec<u32> {
    let (decal, geometry) = processing_scene(e);
    e.mem.set_f32(geometry + 0x98, 2.0);
    e.set(decal, Decal::fWidth, 8.0);
    e.set(decal, Decal::fHeight, 8.0);
    e.set(decal, Decal::fDepth, 4.0);
    args![decal, geometry].to_vec()
}

fn prepare_finalize_builds_the_lighting_path_for_a_normal_decal(e: &mut Engine) -> Vec<u32> {
    let Finalizing {
        decal,
        target: _,
        parent: _,
    } = finalize_scene(e);
    e.set(decal, Decal::bUseParallaxOcclusion, true);
    e.set(decal, Decal::bUseAlphaBlending, true);
    e.set_global(ORIGIN_X, 1.5f32);
    args![decal].to_vec()
}

fn prepare_finalize_drops_the_oldest_decal_over_the_limit(e: &mut Engine, stage: u32) -> Vec<u32> {
    let Finalizing { decal, .. } = finalize_scene(e);
    e.set_global(LISTED_DECAL_COUNT, 3i32);
    e.mem.set_u32(DECAL_LIST, 0x0aaa_0001);
    e.mem.set_u8(DIAGNOSTICS_SETTING + 4, 1);
    if stage == 0 {
        return args![decal].to_vec();
    }

    e.call(0x0068_be90, &args![decal]);

    let Finalizing { decal, .. } = finalize_scene(e);
    e.set_global(LISTED_DECAL_COUNT, 3i32);
    args![decal].to_vec()
}

fn prepare_finalize_uses_the_no_lighting_property_when_the_shader_refuses(
    e: &mut Engine,
) -> Vec<u32> {
    let Finalizing { decal, .. } = finalize_scene(e);
    e.mem.set_u32(LIGHTING_CONFIG + 4, 0);
    args![decal].to_vec()
}

fn prepare_finalize_colours_the_vertices_yellow_with_the_debug_flag(e: &mut Engine) -> Vec<u32> {
    let Finalizing { decal, .. } = finalize_scene(e);
    e.mem.set_u32(LIGHTING_CONFIG + 4, 0);
    e.set_global(DECAL_DEBUG_FLAGS, 0x20u32);
    args![decal].to_vec()
}

fn prepare_finalize_without_a_texture_set_skips_the_texture(e: &mut Engine) -> Vec<u32> {
    let Finalizing { decal, .. } = finalize_scene(e);
    e.mem.set_u32(LIGHTING_CONFIG + 4, 0);
    e.set(decal, Decal::pTextureSet, Ptr::NULL);
    args![decal].to_vec()
}

fn prepare_finalize_skips_the_flag_35_when_the_target_flag_test_fails(e: &mut Engine) -> Vec<u32> {
    let Finalizing { decal, .. } = finalize_scene(e);
    e.mem.set_u16(LINK_OBJECT + 0x18, 0);
    args![decal].to_vec()
}

fn prepare_finalize_names_a_permanent_shape_and_leaves_the_lists_alone(e: &mut Engine) -> Vec<u32> {
    let Finalizing { decal, .. } = finalize_scene(e);
    e.set(decal, Decal::bPermanent, true);
    args![decal].to_vec()
}

fn prepare_finalize_hands_a_force_fade_decal_to_the_process_lists(e: &mut Engine) -> Vec<u32> {
    let Finalizing { decal, .. } = finalize_scene(e);
    e.set(decal, Decal::bForceFade, true);
    args![decal].to_vec()
}

fn prepare_finalize_adds_the_two_sided_property(e: &mut Engine) -> Vec<u32> {
    let Finalizing { decal, .. } = finalize_scene(e);
    e.set(decal, Decal::bTwoSided, true);
    args![decal].to_vec()
}

fn prepare_finalize_reuses_an_existing_decal_node(e: &mut Engine) -> Vec<u32> {
    let Finalizing { decal, parent, .. } = finalize_scene(e);
    let plain = e.mem.alloc(0x100);
    let existing = e.mem.alloc(0x100);
    e.mem.set_u32(existing, DECAL_NODE_VTABLE);
    e.mem.set_u32(existing + 0x10, 0xdeca);
    e.mem.set_u32(existing + 0xac, NODE_MEMBER);
    let children = e.mem.alloc(16);
    e.mem.set_u32(children, 0);
    e.mem.set_u32(children + 4, plain);
    e.mem.set_u32(children + 8, existing);
    e.mem.set_u32(parent + 0x100, 3);
    e.mem.set_u32(parent + 0x104, children);
    args![decal].to_vec()
}

fn prepare_finalize_fails_without_a_shape_or_a_parent(e: &mut Engine, stage: u32) -> Vec<u32> {
    let Finalizing { decal, .. } = finalize_scene(e);
    e.set(decal, Decal::sp3D, Ptr::NULL);
    if stage == 0 {
        return args![decal].to_vec();
    }

    e.call(0x0068_be90, &args![decal]);

    let Finalizing { decal, target, .. } = finalize_scene(e);
    e.mem.set_u32(target + 0x18, 0);
    args![decal].to_vec()
}

fn prepare_init_without_nodes_answers_false(e: &mut Engine) -> Vec<u32> {
    let (this, _) = init_rig(e);
    let target = e.mem.u32(this + 0x1c);
    e.mem.set_u32(target + 0x44, 0);
    args![this].to_vec()
}

fn particle_property(e: &mut Engine) -> u32 {
    let property = e.mem.alloc(0x14c);
    let instances = e.mem.alloc(0x30);
    e.mem.set_u32(property + 0x60, instances);
    for offset in [0x7c, 0x84, 0x134, 0x138] {
        e.mem.set_f32(property + offset, 1.0);
    }
    property
}

fn prepare_init_starts_particles_and_the_texture_shader(e: &mut Engine) -> Vec<u32> {
    let (this, _shader) = init_rig(e);
    e.register_double(ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(NI_NODE_CONSTRUCT, |_, a| a[0].into_ret());
    e.register_double(STRING_LENGTH, |_, _| 3u32.into_ret());
    e.register_double(FLOAT_HELPER, |_, _| Ret {
        st0: 2.0,
        ..Ret::default()
    });
    e.register_double(FTOL, |_, a| (f64::take(a, &mut 0) as i32).into_ret());
    e.register_double(START_PARTICLE_SHADER, |e, _| {
        particle_property(e).into_ret()
    });
    let data = e.mem.alloc(0x70);
    e.register_double(TEXTURE_EFFECT_DATA, move |_, _| data.into_ret());
    args![this].to_vec()
}

fn prepare_init_stops_particles_when_the_shader_has_flag_8(e: &mut Engine) -> Vec<u32> {
    let (this, _shader) = init_rig(e);
    e.register_double(SHADER_FLAG, |_, _| 1u32.into_ret());
    e.mem.set_u32(this + 0x48, 0x7200);
    let property = particle_property(e);
    array(e, this + 0x38, &[property]);
    args![this].to_vec()
}

fn prepare_init_restarts_the_players_particles_and_attaches_add_ons(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, shader) = init_rig(e);
    let player = e.mem.u32(this + 0x1c);
    e.set_global(PLAYER, player);
    e.mem.set_u32(player + 0x40, 1);
    e.mem.set_f32(this + 0x20, 1.0);
    e.mem.set_f32(this + 0x34, 1.0);

    let effect = e.mem.alloc(0x10);
    e.mem.set_u32(this + 0x18, effect);
    e.register_double(ACTIVE_EFFECT_AGE, |_, _| Ret {
        st0: 1.0,
        ..Ret::default()
    });
    e.register_double(ACTIVE_EFFECT_FLAG, |_, _| 1u32.into_ret());
    e.register_double(ITEM_FLAG, |_, _| 1u32.into_ret());
    e.register_double(PLAYER_NODE, |e, a| e.mem.u32(a[0] + 0x44).into_ret());
    e.register_double(SHADER_FLAG, |_, a| u32::from(a[1] == 1).into_ret());
    e.mem.set_u32(this + 0x48, 0x7200);
    let property = particle_property(e);
    array(e, this + 0x38, &[property]);

    let source = e.mem.alloc(0x40);
    e.mem.set_u32(shader + 0x10c, source);
    let data = e.mem.alloc(8);
    e.mem.set_u8(data, 3);
    e.mem.set_u32(data + 4, 0x7700);
    e.mem.set_u32(source + 0x1c, data);
    e.register_double(PARTICLE_COUNT, |_, _| 1u32.into_ret());
    let holder = object(e, 0x70);
    let parent = object(e, 0x70);
    e.mem.set_u32(holder + 0x5c, parent);
    let element = e.mem.alloc(4);
    e.mem.set_u32(element, holder);
    e.register_double(ELEMENT, move |_, _| element.into_ret());
    e.register_double(FIND_MODEL, |e, a| {
        e.mem.set_u32(a[2], 0x7900);
        Ret::default()
    });
    e.register_double(MODEL_ROOT, |_, _| 0x7a00u32.into_ret());
    e.register_double(NI_OBJECT_CLONE, |_, _| 0x7b00u32.into_ret());
    e.register_double(FLOAT_HELPER, |_, _| Ret {
        st0: 0.25,
        ..Ret::default()
    });
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0081_fc70, &args![this]);
    args![this].to_vec()
}

#[test]
fn effects_larger_value() {
    Diff::new(entry!(0x0068_b050, effect_updates::larger_value(f64, f32) -> f64))
        .goes_by_address(EFFECTS_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_larger_of_two_keeps_the_float_on_ties_and_nan(e, 0),
            1 => prepare_larger_of_two_keeps_the_float_on_ties_and_nan(e, 1),
            2 => prepare_larger_of_two_keeps_the_float_on_ties_and_nan(e, 2),
            3 => prepare_larger_of_two_keeps_the_float_on_ties_and_nan(e, 3),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn effects_bstempeffectsimpledecal_get_3d() {
    Diff::new(entry!(
        0x0068_acc0,
        effect_updates::bstempeffectsimpledecal_get_3d(Ptr<Decal>) -> Ptr
    ))
    .goes_by_address(EFFECTS_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_get_3d_returns_the_pointer_in_sp3d(e))
    .run()
    .assert_same();
}

#[test]
fn effects_bstempeffectsimpledecal_create_tri_shape() {
    Diff::new(
        entry!(0x0068_ca10, effect_updates::bstempeffectsimpledecal_create_tri_shape(Ptr) -> Ptr),
    )
    .goes_by_address(EFFECTS_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_create_tri_shape_constructs_from_the_data(e, 0),
        1 => prepare_create_tri_shape_constructs_from_the_data(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00a7_4480])
    .run()
    .assert_same();
}

#[test]
fn effects_construct_shader_array() {
    Diff::new(entry!(0x0082_2600, effect_updates::construct_shader_array(Ptr) -> Ptr))
        .goes_by_address(EFFECTS_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_stores_the_vtable_then_builds_an_empty_array(e))
        .run()
        .assert_same();
}

#[test]
fn effects_bstempeffectsimpledecal_initialize() {
    Diff::new(entry!(
        0x0068_b1e0,
        effect_updates::bstempeffectsimpledecal_initialize(Ptr<Decal>)
    ))
    .goes_by_address(EFFECTS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_initialize_runs_the_base_initialize_after_processing(e, 0),
        1 => prepare_initialize_runs_the_base_initialize_after_processing(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00a7_4480, 0x00a7_b630])
    .run()
    .assert_same();
}

#[test]
fn effects_magic_formulas_check_target_level_magnitude() {
    Diff::new(entry!(0x0064_94d0, effect_updates::magic_formulas_check_target_level_magnitude(i32, f32) -> bool))
       .goes_by_address(EFFECTS_CALLS)

       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0])])
       .max_calls(4096)
       .setup(|e,_| prepare_target_level_against_magnitude(e))
       .run().assert_same();
}

#[test]
fn effects_poll_occlusion_query() {
    Diff::new(entry!(
        0x0068_de30,
        effect_updates::poll_occlusion_query(Ptr<Decal>) -> bool
    ))
    .goes_by_address(EFFECTS_CALLS)
    .goes_by_address(&[OCCLUSION_QUERY_RESULT])
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_occlusion_query_check_destroys_the_answered_query(e, 0),
        1 => prepare_occlusion_query_check_destroys_the_answered_query(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn effects_magic_item_is_loaded() {
    Diff::new(entry!(0x0040_b470, effect_updates::magic_item_is_loaded(Ptr) -> bool))
        .goes_by_address(EFFECTS_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_loaded_loading_and_loading_or_loaded_states(e, 0))
        .run()
        .assert_same();
}

#[test]
fn effects_effect_category() {
    Diff::new(entry!(0x0064_91d0, effect_updates::effect_category(f32) -> u32))
        .goes_by_address(EFFECTS_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_category_by_thresholds(e, 1.0),
            1 => prepare_category_by_thresholds(e, 2.0),
            2 => prepare_category_by_thresholds(e, 4.5),
            3 => prepare_category_by_thresholds(e, 9.5),
            4 => prepare_category_by_thresholds(e, 19.5),
            5 => prepare_category_by_thresholds(e, 30.0),
            6 => prepare_category_by_thresholds(e, 40.0),
            7 => prepare_category_by_thresholds(e, f32::NAN),
            8 => prepare_category_by_thresholds(e, f32::NEG_INFINITY),
            9 => prepare_category_by_thresholds(e, f32::INFINITY),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn effects_magic_item_magic_item_init_item() {
    Diff::new(entry!(
        0x0040_c030,
        effect_updates::magic_item_magic_item_init_item(Ptr, u32)
    ))
    .goes_by_address(EFFECTS_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_magic_item_init_item_counts_hostile_effects(e))
    .run()
    .assert_same();
}

#[test]
fn effects_construct_debris() {
    Diff::new(entry!(0x0068_2c40, effect_updates::construct_debris(Ptr, u32, f32, u32, u32, u32, u32, u32, u32, f32, u32, u32) -> Ptr))
       .goes_by_address(EFFECTS_CALLS)
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0])])
       .max_calls(4096)
       .setup(|e,_| prepare_debris_constructs_and_stops_without_a_node(e))
       .run().assert_same();
}

#[test]
fn effects_magic_item_is_loading_or_loaded() {
    Diff::new(entry!(0x0040_b580, effect_updates::magic_item_is_loading_or_loaded(Ptr) -> bool))
        .goes_by_address(EFFECTS_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_loaded_loading_and_loading_or_loaded_states(e, 1))
        .run()
        .assert_same();
}

#[test]
fn effects_value_modifier_effect_continue() {
    Diff::new(entry!(
        0x0082_c490,
        effect_updates::value_modifier_effect_continue(Ptr<ActiveEffect>)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(EFFECTS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .goes_by_address(&[0x0040_29d0])
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_continue_keeps_the_alchemy_stats_for_the_player(e))
    .run()
    .assert_same();
}

#[test]
fn effects_magic_item_is_loading() {
    Diff::new(entry!(0x0040_b6b0, effect_updates::magic_item_is_loading(Ptr) -> bool))
        .goes_by_address(EFFECTS_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_loaded_loading_and_loading_or_loaded_states(e, 2))
        .run()
        .assert_same();
}

#[test]
fn effects_bstempeffectsimpledecal_create_tri_data() {
    Diff::new(entry!(
        0x0068_ca90,
        effect_updates::bstempeffectsimpledecal_create_tri_data(Ptr<Decal>) -> Ptr
    ))
    .goes_by_address(EFFECTS_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_create_tri_data_passes_the_final_arrays(e, 0),
        1 => prepare_create_tri_data_passes_the_final_arrays(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00a7_b630])
    .run()
    .assert_same();
}

#[test]
fn effects_remove_debris() {
    Diff::new(entry!(0x0068_3330, effect_updates::remove_debris(u32)))
        .goes_by_address(EFFECTS_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_debris_remove_the_effect(e, 0),
            1 => prepare_debris_remove_the_effect(e, 1),
            2 => prepare_debris_remove_the_effect(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn effects_value_modifier_effect_finalize() {
    Diff::new(entry!(
        0x0082_bd20,
        effect_updates::value_modifier_effect_finalize(Ptr<ActiveEffect>)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(EFFECTS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_finalize_reverses_and_adjusts_health(e))
    .run()
    .assert_same();
}

#[test]
fn effects_value_modifier_effect_check_adjust_no_negative_magnitude() {
    Diff::new(entry!(
        0x0082_ce70,
        effect_updates::value_modifier_effect_check_adjust_no_negative_magnitude(
            Ptr<ActiveEffect>,
            f32,
        ) -> f64
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(EFFECTS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c| prepare_check_adjust_keeps_the_value_from_going_negative(e, c.word(0)))
    .goes_by_address(&[0x005d_1260])
    .run()
    .assert_same();
}

#[test]
fn effects_magic_item_get_av_effect() {
    Diff::new(entry!(0x0040_a300, effect_updates::magic_item_get_av_effect(Ptr, i32) -> u32))
        .goes_by_address(EFFECTS_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_get_av_effect_picks_the_highest_level_then_cost(e, 0),
            1 => prepare_get_av_effect_picks_the_highest_level_then_cost(e, 1),
            2 => prepare_get_av_effect_picks_the_highest_level_then_cost(e, 2),
            3 => prepare_get_av_effect_picks_the_highest_level_then_cost(e, 3),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn effects_value_modifier_effect_update() {
    Diff::new(entry!(
        0x0082_c660,
        effect_updates::value_modifier_effect_update(Ptr<ActiveEffect>, f32)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(EFFECTS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_update_applies_magnitude_times_seconds(e))
    .run()
    .assert_same();
}

#[test]
fn effects_bs_temp_effect_debris_update() {
    Diff::new(entry!(0x0068_30a0, effect_updates::bs_temp_effect_debris_update(Ptr, f32) -> u8))
        .goes_by_address(&[0x0062_1b00, 0x00b6_bb30])
        .goes_by_address(EFFECTS_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_debris_fades_the_node_by_the_remaining_time(e, 0),
            1 => prepare_debris_fades_the_node_by_the_remaining_time(e, 1),
            2 => prepare_debris_fades_the_node_by_the_remaining_time(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn effects_value_modifier_effect_finish_init_load_game() {
    Diff::new(entry!(
        0x0082_cd10,
        effect_updates::value_modifier_effect_finish_init_load_game(Ptr<ActiveEffect>, u32)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(EFFECTS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_finish_init_load_game_reapplies_for_bytes_5f_to_61(e))
    .run()
    .assert_same();
}

#[test]
fn effects_longest_animation() {
    Diff::new(entry!(0x0068_9840, effect_updates::longest_animation(Ptr, u32) -> f32))
        .goes_by_address(EFFECTS_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_longest_range_covers_controllers_and_children(e, 0),
            1 => prepare_longest_range_covers_controllers_and_children(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn effects_turn_emitters() {
    Diff::new(entry!(0x0068_aa50, effect_updates::turn_emitters(Ptr, u32)))
        .goes_by_address(EFFECTS_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_emitters_are_turned_half_about_y(e))
        .goes_by_address(&[0x0043_f850])
        .goes_by_address(&[0x0068_a8f0])
        .run()
        .assert_same();
}

#[test]
fn effects_bstempeffectsimpledecal_update() {
    Diff::new(entry!(
        0x0068_c8e0,
        effect_updates::bstempeffectsimpledecal_update(Ptr<Decal>, f32) -> bool
    ))
    .goes_by_address(&[0x0062_1b00])
    .goes_by_address(EFFECTS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_update_returns_true_while_the_effect_is_alive(e),
        1 => prepare_update_fades_the_material_after_expiry(e, 0),
        2 => prepare_update_fades_the_material_after_expiry(e, 1),
        3 => prepare_update_removes_the_decal_after_the_fade(e, 0),
        4 => prepare_update_removes_the_decal_after_the_fade(e, 1),
        5 => prepare_update_removes_the_decal_after_the_fade(e, 2),
        6 => prepare_update_without_a_shape_returns_the_base_result(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn effects_create_particle() {
    Diff::new(entry!(0x0068_90b0, effect_updates::create_particle(u32, f32, u32, u32, u32, u32, u32, u32, u32, f32, u32, u32) -> u32))
       .goes_by_address(EFFECTS_CALLS)
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_make_needs_a_cell_and_adds_the_effect(e, 0),
1=>prepare_make_needs_a_cell_and_adds_the_effect(e, 1),
_=>unreachable!(),
})
       .goes_by_address(&[0x00a6_d2d0]).goes_by_address(&[0x004a_0c90]).run().assert_same();
}

#[test]
fn effects_bstempeffectsimpledecal_destructor() {
    Diff::new(entry!(
        0x0068_b080,
        effect_updates::bstempeffectsimpledecal_destructor(Ptr<Decal>)
    ))
    .goes_by_address(EFFECTS_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_destructor_detaches_a_non_permanent_shape(e),
        1 => prepare_destructor_leaves_the_shape_of_a_permanent_decal(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn effects_bstempeffectsimpledecal_clip_polygon_against_plane() {
    Diff::new(entry!(0x0068_d820, effect_updates::bstempeffectsimpledecal_clip_polygon_against_plane(Ptr, i32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> i32))
       .goes_by_address(EFFECTS_CALLS)

       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_clip_against_a_plane_adds_the_crossing_points(e),
1=>prepare_clip_against_a_plane_keeps_or_drops_whole_polygons(e, 0),
2=>prepare_clip_against_a_plane_keeps_or_drops_whole_polygons(e, 1),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn effects_bstempeffectsimpledecal_clean_up_memory() {
    Diff::new(entry!(
        0x0068_b220,
        effect_updates::bstempeffectsimpledecal_clean_up_memory(Ptr<Decal>)
    ))
    .goes_by_address(&[0x00aa_10f0])
    .goes_by_address(EFFECTS_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_clean_up_memory_returns_temporary_arrays_of_an_invalid_decal(e),
        1 => prepare_clean_up_memory_keeps_the_arrays_of_a_valid_decal(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn effects_magic_item_unload() {
    Diff::new(entry!(
        0x0040_b800,
        effect_updates::magic_item_unload(Ptr, u8)
    ))
    .goes_by_address(&[0x0060_af90, 0x0044_5300, 0x0048_11e0])
    .goes_by_address(EFFECTS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_unload_releases_the_effect_and_associated_models(e),
        1 => prepare_unload_skips_releases_while_loading_and_needs_a_loaded_item(e, 0),
        2 => prepare_unload_skips_releases_while_loading_and_needs_a_loaded_item(e, 1),
        3 => prepare_unload_releases_biped_and_default_models_and_uncounts(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn effects_value_modifier_effect_finish() {
    Diff::new(entry!(
        0x0082_c810,
        effect_updates::value_modifier_effect_finish(Ptr<ActiveEffect>)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(EFFECTS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_finish_takes_the_magnitude_back(e))
    .run()
    .assert_same();
}

#[test]
fn effects_bstempeffectsimpledecal_clip_polygon() {
    Diff::new(entry!(
        0x0068_d660,
        effect_updates::bstempeffectsimpledecal_clip_polygon(
            Ptr<Decal>,
            i32,
            Ptr,
            Ptr,
            Ptr,
            Ptr,
            Ptr,
            Ptr,
        ) -> i32
    ))
    .goes_by_address(EFFECTS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_clip_polygon_visits_the_planes_in_order(e),
        1 => prepare_clip_polygon_cuts_and_gives_up(e, 0),
        2 => prepare_clip_polygon_cuts_and_gives_up(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn effects_magic_item_finished_loading() {
    Diff::new(entry!(
        0x0040_ab70,
        effect_updates::magic_item_finished_loading(Ptr)
    ))
    .goes_by_address(EFFECTS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_not_loading_preloads_and_unloads(e),
        1 => prepare_default_models_and_animations(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0044_71c0, 0x0044_72a0, 0x0044_7330, 0x0043_b410])
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn effects_bstempeffectsimpledecal_resize_data_arrays() {
    Diff::new(entry!(
        0x0068_e760,
        effect_updates::bstempeffectsimpledecal_resize_data_arrays(Ptr<Decal>)
    ))
    .goes_by_address(EFFECTS_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_resize_moves_the_arrays_to_exact_blocks(e))
    .run()
    .assert_same();
}

#[test]
fn effects_magic_item_preload() {
    Diff::new(entry!(
        0x0040_a420,
        effect_updates::magic_item_preload(Ptr, u8)
    ))
    .goes_by_address(EFFECTS_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_preload_only_tells_the_loader_when_the_item_is_not_ready(e),
        1 => prepare_preload_force_skips_the_state_checks_and_loads_the_effect_model(e),
        2 => prepare_preload_a_model_without_a_path_is_not_loaded(e),
        3 => prepare_preload_an_item_that_is_only_loading_counts_the_effect_without_loading(e),
        4 => prepare_preload_counters_decide_whether_the_setting_is_counted(e),
        5 => prepare_preload_a_setting_that_does_not_qualify_is_skipped(e),
        6 => prepare_preload_walks_the_whole_list_and_checks_it_is_not_empty_once(e),
        7 => prepare_preload_flag_0x10000_loads_the_model_of_the_cast_form(e),
        8 => prepare_preload_a_failed_cast_loads_nothing(e),
        9 => prepare_preload_flag_0x20000_loads_both_biped_models(e),
        10 => prepare_preload_flag_0x40000_loads_the_default_models_and_frees_the_list(e),
        11 => prepare_preload_flag_0x40000_without_a_list_still_clears_it(e),
        12 => prepare_preload_the_last_arm_loads_the_model_its_files_and_the_animations(e),
        13 => prepare_preload_the_last_arm_skips_what_does_not_apply(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[
        0x0044_4f10,
        0x0044_7080,
        0x0044_71c0,
        0x0044_7330,
        0x0060_af90,
        0x0048_11e0,
    ])
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn effects_value_modifier_effect_start() {
    Diff::new(entry!(
        0x0082_c000,
        effect_updates::value_modifier_effect_start(Ptr<ActiveEffect>)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(EFFECTS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_start_applies_now_and_kills_a_spent_target(e))
    .run()
    .assert_same();
}

#[test]
fn effects_falloff_between_limits() {
    Diff::new(entry!(0x0064_9390, effect_updates::falloff_between_limits(f32, f32, f32, f32, u8, f32, u8) -> f64))
       .goes_by_address(EFFECTS_CALLS)
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0])])
       .max_calls(4096)
       .setup(|e,_| prepare_falloff_between_limits(e))
       .run().assert_same();
}

#[test]
fn effects_value_modifier_effect_modify_actor_value() {
    Diff::new(entry!(
        0x0082_ca50,
        effect_updates::value_modifier_effect_modify_actor_value(Ptr<ActiveEffect>, u32, f32, i32)
    ))
    .goes_by_address(EFFECTS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_modify_actor_value_routes(e))
    .run()
    .assert_same();
}

#[test]
fn effects_magic_shader_hit_effect_magic_shader_hit_effect() {
    Diff::new(entry!(
        0x0081_f350,
        effect_updates::magic_shader_hit_effect_magic_shader_hit_effect(
            Ptr<MagicShaderHitEffect>,
            u32,
            u32,
        ) -> Ptr<
            MagicShaderHitEffect,
        >
    ))
    .goes_by_address(EFFECTS_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_constructor_builds_the_members_and_loads_the_add_ons(e))
    .goes_by_address(&[0x0044_7080])
    .run()
    .assert_same();
}

#[test]
fn effects_place_debris_node() {
    Diff::new(entry!(
        0x0068_2d10,
        effect_updates::place_debris_node(Ptr, u32, u32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(&[0x0044_7080, 0x00b5_5360])
    .goes_by_address(EFFECTS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_debris_clones_or_caches_then_places_the_node(e, 0),
        1 => prepare_debris_clones_or_caches_then_places_the_node(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00a5_d2c0])
    .goes_by_address(&[0x0062_b8d0, 0x0062_ba80])
    .run()
    .assert_same();
}

#[test]
fn effects_bstempeffectsimpledecal_clip_mesh() {
    Diff::new(entry!(
        0x0068_d230,
        effect_updates::bstempeffectsimpledecal_clip_mesh(Ptr<Decal>, Ptr)
    ))
    .goes_by_address(EFFECTS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_clip_mesh_adds_the_facing_triangle(e),
        1 => prepare_clip_mesh_gives_the_clipped_polygon_nine_index_words(e),
        2 => prepare_clip_mesh_flips_odd_strip_triangles_and_skips_degenerate_ones(e, 0),
        3 => prepare_clip_mesh_flips_odd_strip_triangles_and_skips_degenerate_ones(e, 1),
        4 => prepare_clip_mesh_ignores_triangles_facing_away(e),
        5 => prepare_clip_mesh_reports_a_geometry_without_normals(e, 0),
        6 => prepare_clip_mesh_reports_a_geometry_without_normals(e, 1),
        7 => prepare_clip_mesh_stops_when_the_decal_is_full(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x004b_3800])
    .run()
    .assert_same();
}

#[test]
fn effects_magic_model_hit_effect_init() {
    Diff::new(entry!(
        0x0081_c950,
        effect_updates::magic_model_hit_effect_init(Ptr<MagicModelHitEffect>) -> bool
    ))
    .goes_by_address(&[0x0044_7080, 0x0044_5300])
    .goes_by_address(EFFECTS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_init_attaches_the_clone_and_starts_the_sequence(e),
        1 => prepare_init_without_age_skips_the_phase_and_marks_finished(e),
        2 => prepare_init_answers_false_early(e, 0),
        3 => prepare_init_answers_false_early(e, 1),
        4 => prepare_init_answers_false_early(e, 2),
        5 => prepare_init_answers_false_early(e, 3),
        6 => prepare_init_records_third_person_for_the_player(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0047_a520])
    .run()
    .assert_same();
}

#[test]
fn effects_set_player_attachment() {
    Diff::new(entry!(
        0x0082_0c10,
        effect_updates::set_player_attachment(Ptr<MagicShaderHitEffect>, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(EFFECTS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_attach_point_of_the_player_sets_the_first_flag(e),
        1 => prepare_attach_point_of_another_object_measures_its_bound(e, 0),
        2 => prepare_attach_point_of_another_object_measures_its_bound(e, 1),
        3 => prepare_attach_point_of_a_weapon_enchantment_hands_over_the_acquire_object(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn effects_copy_decal_parameters() {
    Diff::new(entry!(
        0x0068_ad20,
        effect_updates::copy_decal_parameters(Ptr<Decal>, Ptr, f32, Ptr) -> Ptr<Decal>
    ))
    .goes_by_address(EFFECTS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_constructor_copies_the_creation_info(e, 0),
        1 => prepare_constructor_copies_the_creation_info(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn effects_magic_shader_hit_effect_destructor() {
    Diff::new(entry!(
        0x0081_f770,
        effect_updates::magic_shader_hit_effect_destructor(Ptr<MagicShaderHitEffect>)
    ))
    .goes_by_address(EFFECTS_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_destructor_stops_the_shaders_and_releases_the_members(e))
    .goes_by_address(&[0x0050_7c90])
    .run()
    .assert_same();
}

#[test]
fn effects_bs_temp_effect_particle_init() {
    Diff::new(entry!(
        0x0068_9310,
        effect_updates::bs_temp_effect_particle_init(
            Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, f32, u32
        )
    ))
    .goes_by_address(&[0x0044_7080])
    .goes_by_address(EFFECTS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_init_stops_without_a_model(e),
        1 => prepare_init_places_and_attaches_the_loaded_object(e),
        2 => prepare_init_passes_its_argument_words_by_address(e),
        3 => prepare_init_clones_a_shared_object_and_reads_the_cache_first(e, 0),
        4 => prepare_init_clones_a_shared_object_and_reads_the_cache_first(e, 1),
        5 => prepare_init_clones_a_shared_object_and_reads_the_cache_first(e, 2),
        6 => prepare_init_queues_the_attach_when_asked(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00a5_d2c0])
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
}

#[test]
fn effects_bstempeffectsimpledecal_create_debug_box() {
    Diff::new(entry!(
        0x0068_dea0,
        effect_updates::bstempeffectsimpledecal_create_debug_box(Ptr<Decal>, Ptr, bool)
    ))
    .goes_by_address(&[0x0062_bc10])
    .goes_by_address(&[0x00c3_a8a0, 0x00b5_7e30])
    .goes_by_address(EFFECTS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_debug_box_is_loaded_once_and_named(e, 0),
        1 => prepare_debug_box_is_loaded_once_and_named(e, 1),
        2 => prepare_debug_box_is_skipped_when_the_file_cannot_be_loaded(e, 0),
        3 => prepare_debug_box_is_skipped_when_the_file_cannot_be_loaded(e, 1),
        4 => prepare_debug_box_world_space_places_the_copy_with_the_decal(e),
        5 => prepare_debug_box_without_the_flag_leaves_the_lighting_flag_alone(e),
        6 => prepare_debug_box_in_model_space_hangs_under_the_target(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0044_1130])
    .goes_by_address(&[0x00a5_b950, 0x00a5_d510])
    .goes_by_address(&[0x0040_eb10, 0x0043_90c0, 0x004a_0c90])
    .run()
    .assert_same();
}

#[test]
fn effects_bstempeffectsimpledecal_process_geometry() {
    Diff::new(entry!(
        0x0068_b4c0,
        effect_updates::bstempeffectsimpledecal_process_geometry(Ptr<Decal>, Ptr) -> bool
    ))
    .goes_by_address(EFFECTS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_process_geometry_builds_the_planes_and_the_shape(e),
        1 => prepare_process_geometry_needs_a_geometry_of_the_right_class(e, 0),
        2 => prepare_process_geometry_needs_a_geometry_of_the_right_class(e, 1),
        3 => prepare_process_geometry_with_nothing_left_reports_and_finishes(e, 0),
        4 => prepare_process_geometry_with_nothing_left_reports_and_finishes(e, 1),
        5 => prepare_process_geometry_in_model_space_uses_the_local_rotation(e),
        6 => prepare_process_geometry_divides_the_size_by_the_world_scale(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00a5_82f0])
    .goes_by_address(&[0x00a7_4480, 0x00a7_b630])
    .goes_by_address(&[0x004a_0c90])
    .run()
    .assert_same();
}

#[test]
fn effects_bstempeffectsimpledecal_finalize_geometry() {
    Diff::new(entry!(
        0x0068_be90,
        effect_updates::bstempeffectsimpledecal_finalize_geometry(Ptr<Decal>) -> bool
    ))
    .goes_by_address(&[0x0062_bc10])
    .goes_by_address(EFFECTS_CALLS)
    .goes_by_address(&[MATERIAL_SET_SPECULAR])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_finalize_builds_the_lighting_path_for_a_normal_decal(e),
        1 => prepare_finalize_drops_the_oldest_decal_over_the_limit(e, 0),
        2 => prepare_finalize_drops_the_oldest_decal_over_the_limit(e, 1),
        3 => prepare_finalize_uses_the_no_lighting_property_when_the_shader_refuses(e),
        4 => prepare_finalize_colours_the_vertices_yellow_with_the_debug_flag(e),
        5 => prepare_finalize_without_a_texture_set_skips_the_texture(e),
        6 => prepare_finalize_skips_the_flag_35_when_the_target_flag_test_fails(e),
        7 => prepare_finalize_names_a_permanent_shape_and_leaves_the_lists_alone(e),
        8 => prepare_finalize_hands_a_force_fade_decal_to_the_process_lists(e),
        9 => prepare_finalize_adds_the_two_sided_property(e),
        10 => prepare_finalize_reuses_an_existing_decal_node(e),
        11 => prepare_finalize_fails_without_a_shape_or_a_parent(e, 0),
        12 => prepare_finalize_fails_without_a_shape_or_a_parent(e, 1),
        13 => {
            let Finalizing { decal, .. } = finalize_scene(e);
            e.set(decal, Decal::fSpecular, f32::from_bits(0x7f80_1234));
            e.register_double(MATERIAL_SET_SPECULAR, |_, a| {
                assert_eq!(a[1], 0x7fc0_1234);
                Ret::default()
            });
            args![decal].to_vec()
        }
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0044_1130, 0x00b5_5360, 0x00b5_7e30, 0x00b6_6ad0])
    .goes_by_address(&[0x00a5_b950])
    .goes_by_address(&[0x0063_1540])
    .run()
    .assert_same();
}

#[test]
fn effects_magic_shader_hit_effect_init() {
    Diff::new(entry!(
        0x0081_fc70,
        effect_updates::magic_shader_hit_effect_init(Ptr<MagicShaderHitEffect>) -> bool
    ))
    .family(&engine_typed::shader::SHADER)
    .goes_by_address(&[0x004d_ffa0, 0x00a5_eb20, 0x00aa_5230])
    .goes_by_address(EFFECTS_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_init_without_nodes_answers_false(e),
        1 => prepare_init_starts_particles_and_the_texture_shader(e),
        2 => prepare_init_stops_particles_when_the_shader_has_flag_8(e),
        3 => prepare_init_restarts_the_players_particles_and_attaches_add_ons(e, 0),
        4 => prepare_init_restarts_the_players_particles_and_attaches_add_ons(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0044_7080, 0x0044_72a0, 0x009b_7990])
    .goes_by_address(&[0x00a5_b950, 0x00a5_d2c0])
    .goes_by_address(&[0x00a6_d2d0])
    .goes_by_address(&[0x004a_fc80, 0x0050_7b40])
    .run()
    .assert_same();
}
