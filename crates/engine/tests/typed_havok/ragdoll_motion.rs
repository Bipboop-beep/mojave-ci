use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::{abi::RetVal, types::BSSimpleList};
use engine_core::{args, entry, Engine, Ptr, Ret};
use engine_typed::havok::ragdoll_motion;
use ragdoll_motion::{BhkRigidBody, BhkRigidBodyCinfo};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const AABB_HIGH_FILL: u32 = 0x0101_7d00;
const AABB_LOW_FILL: u32 = 0x0104_ffb8;
const AABB_W_FILL: u32 = 0x0101_1d78;
const ACCESS_SYNCED_POSE_MODEL_SPACE: u32 = 0x00cd_a4b0;
const ACTION_LIST_ADD_HEAD: u32 = 0x00c8_0a30;
const ACTION_LIST_REMOVE_HEAD: u32 = 0x00c8_8990;
const ACTION_RTTI: u32 = 0x0126_8158;
const ADD_CANDIDATE_POSE: u32 = 0x00ce_1420;
const ALLOCATE_DOUBLE: u32 = 0x0900_0010;
const ALLOCATE_SLOT: u32 = 0x0900_0004;
const ALLOCATOR_FREE: u32 = 0x0900_a010;
const ALLOCATOR_FREE_SIZED: u32 = 0x0900_a008;
const ANGLE_LIMIT_HARD: u32 = 0x0126_7d30;
const ANGLE_LIMIT_SOFT: u32 = 0x0126_7d24;
const APPLY_CANDIDATE: u32 = 0x00cc_1420;
const APPLY_MODEL_POSE: u32 = 0x00ce_1ad0;
const ARC_COSINE_ONE: u32 = 0x0101_2068;
const ARC_COSINE_PI: u32 = 0x0102_b3c8;
const ARRAY_ALLOCATE: u32 = 0x00aa_1070;
const ARRAY_APPEND: u32 = 0x00b5_c360;
const ARRAY_FREE: u32 = 0x00aa_10f0;
const ARRAY_RESERVE: u32 = 0x00c9_08c0;
const BLEND_FACTOR: u32 = 0x0101_6248;
const BODY_EMPTY_LOCK: u32 = 0x00a2_9680;
const BODY_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const BODY_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const BODY_MEMORY_ROUTER: u32 = 0x00c8_5750;
const BODY_ONES_VECTOR: u32 = 0x010e_c7f0;
const BODY_SCOPE_WORD: u32 = 0x2b4;
const BODY_TRANSFORM_POINT: u32 = 0x00c7_f640;
const BONE_ARRAY_FREE_SLOT: u32 = 0x010c_4cec;
const BONE_INFO: u32 = 0x5555;
const BONE_OBJECT: u32 = 0x0f00_0000;
const CALCULATE_BONE_MODEL_SPACE: u32 = 0x00cd_a180;
const CAPSULE_HOLDER: u32 = 0x005e_4ab0;
const CAST_OBJECT: u32 = 0x0065_3290;
const CAST_TO_COLLISION_OBJECT: u32 = 0x0065_3290;
const CAST_TYPED: u32 = 0x0065_3270;
const COLLISION_OBJECT_KEY: u32 = 0x0120_43f8;
const CONSTANT_VECTOR_A: u32 = 0x0126_7e30;
const CONSTANT_VECTOR_B: u32 = 0x0126_83b0;
const CONSTRAINT_GET_WORLD: u32 = 0x00c8_9a00;
const CONSTRAINT_RTTI: u32 = 0x0126_818c;
const COPY_FROM_OBJECT: u32 = 0x0900_00f0;
const CRT_ARC_COSINE: u32 = 0x00ec_a1d0;
const CRT_COSINE: u32 = 0x00ec_9f70;
const CRT_MEMSET: u32 = 0x00ec_61c0;
const DECAY_STEPS: u32 = 0x0126_7dcc;
const DECOMPOSE_REST_AXIS: u32 = 0x00cb_2ca0;
const DEFAULT_MAX_LINEAR_VELOCITY: u32 = 0x0101_3974;
const DEFAULT_PENETRATION_DEPTH: u32 = 0x0103_0ff4;
const DEFAULT_RESTITUTION: u32 = 0x010c_608c;
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
const DRIVE_STRENGTH: u32 = 0x011a_fe64;
const ELEMENT_DESTRUCT: u32 = 0x00c9_05b0;
const EMPTY_LOCK: u32 = 0x00a2_9680;
const ENTITY_ACTIVATE: u32 = 0x00c9_c1d0;
const ENTITY_GET_VIEWER_STRINGS: u32 = 0x00c9_d6b0;
const ENTITY_LOAD_BINARY: u32 = 0x00c9_d4f0;
const ENTITY_SAVE_BINARY: u32 = 0x00c9_d530;
const FIND_BEST_CANDIDATE: u32 = 0x00ce_11f0;
const FIND_BONE_WITH_NAME: u32 = 0x00cd_d390;
const FIND_NEXT_COLLISION_OBJECT: u32 = 0x00c8_02d0;
const FIXED_CONSTRAINT_RTTI: u32 = 0x0126_8628;
const FIXED_CONSTRAINT_STRENGTH: u32 = 0x0101_7870;
const FIXED_STRING_EQUALS: u32 = 0x00a3_05e0;
const FIX_CONSTRAINT: u32 = 0x00cc_81c0;
const FLOAT_TO_INT64: u32 = 0x00ec_62f6;
const FOOT_ELEMENT_INIT: u32 = 0x00cd_8820;
const FOOT_HEIGHT_LIMIT: u32 = 0x0126_7dd8;
const FOOT_HEIGHT_SCALE: u32 = 0x0126_7dc0;
const FOOT_INPUT_CONSTRUCT: u32 = 0x00cd_8a10;
const FOOT_RECORD_INIT: u32 = 0x00cd_8920;
const FOOT_SOLVE: u32 = 0x00cd_8d90;
const FOOT_TIMER: u32 = 0x00aa_12f0;
const FOOT_TIME_SCALE: u32 = 0x0101_7b70;
const FOOT_TIME_TOTAL: u32 = 0x0126_7c1c;
const FORMAT_TEXT: u32 = 0x0040_6d00;
const FREE_BYTES_DOUBLE: u32 = 0x0900_0013;
const GET_DYNAMIC_MASS: u32 = 0x0062_ab20;
const GET_MAX_LINEAR_VELOCITY: u32 = 0x0057_7b50;
const GET_OBJECT_BY_NAME: u32 = 0x00c4_b470;
const GET_POSE_MODEL_SPACE: u32 = 0x00ce_18f0;
const GET_RTTI_DOUBLE: u32 = 0x0900_0008;
const GET_SYNCED_POSE_LOCAL_SPACE: u32 = 0x00cd_b290;
const GET_SYNCED_POSE_MODEL_SPACE: u32 = 0x00cd_a8d0;
const GET_TIMER: u32 = 0x00aa_4d80;
const HAVOK_ERROR_OBJECT: u32 = 0x0126_8360;
const HAVOK_ERROR_SLOT_MESSAGE: u32 = 0xc;
const HK_STRING_ASSIGN: u32 = 0x00cb_0c10;
const HK_STRING_CONSTRUCT: u32 = 0x00cb_0a60;
const HK_STRING_DESTRUCT: u32 = 0x00cb_0c00;
const HK_UFLOAT8_ASSIGN: u32 = 0x00ca_9360;
const INIT_BONE_PARAMS: u32 = 0x00c7_9340;
const INIT_CAST_TYPE: u32 = 0x0126_83c8;
const INIT_CURSOR: u32 = 0x0001_0000;
const INIT_HEAD_NAME: u32 = 0x0101_f604;
const INIT_LOOK_IK_NORMALISE: u32 = 0x0056_11c0;
const INIT_LOOK_IK_TO_QUATERNION: u32 = 0x00a6_df40;
const INIT_NAME: u32 = 0x8000;
const INIT_NODE: u32 = 0x5000;
const INIT_POST_INIT: u32 = 0x0900_00bc;
const INIT_SET_HK_OBJECT: u32 = 0x0900_008c;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const IS_NODE_NONE: u32 = 0x0900_000c;
const IS_NODE_SELF: u32 = 0x0900_000d;
const ITEM_ADD: u32 = 0x0900_009c;
const ITEM_CLONE: u32 = 0x0900_0048;
const ITEM_DESTROY: u32 = 0x0900_0004;
const ITEM_REMOVE: u32 = 0x0900_00a0;
const LIMIT_TABLE: u32 = 0x010c_7948;
const LINE_ACTIVE_COLOR: u32 = 0x011a_9c10;
const LINE_DEFAULT_WEIGHT: u32 = 0x0101_6264;
const LOCAL_TO_MODEL_POSE: u32 = 0x00cd_dcf0;
const LOOK_AT_ACCESS_MODEL_SPACE: u32 = 0x00cd_ad80;
const LOOK_AT_ANGLE_LIMIT: u32 = 0x0126_7d3c;
const LOOK_AT_REFERENCE: u32 = 0x0126_7e30;
const LOOK_AT_SOLVE: u32 = 0x00ce_0290;
const LOOK_IK_POSE_X: u32 = 0x0105_0c98;
const LOOK_IK_POSE_Y: u32 = 0x0105_0c48;
const MAP_CLEAR: u32 = 0x00b6_01a0;
const MAP_LOOKUP: u32 = 0x00c7_4990;
const MAP_POSE: u32 = 0x00ce_3a00;
const MASK_XYZ_LANES: u32 = 0x010c_4c10;
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
const MAX_LINEAR_VELOCITY_FLOOR: u32 = 0x0101_7b70;
const MEMCPY: u32 = 0x00cb_1260;
const MEMMOVE: u32 = 0x00ec_7230;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_ROUTER: u32 = 0x00c8_5750;
const MEMSET: u32 = 0x00cb_1280;
const MODEL_TO_LOCAL_POSE: u32 = 0x00cd_def0;
const MOTION_GET_MASS: u32 = 0x00c8_6430;
const MOTION_TYPE_CHECK: u32 = 0x00c8_cce0;
const MOTION_TYPE_FOLLOWUP: u32 = 0x00ca_8630;
const NAME_HEAD: u32 = 0x0101_f63c;
const NAME_NON_ACCUM: u32 = 0x0106_4f70;
const NEGATIVE_BLEND_BASE: u32 = 0x010c_7160;
const NEG_HALF_LANES: u32 = 0x010c_71e0;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
const NI_GET_VIEWER_STRING_INT: u32 = 0x00a7_d510;
const NI_GET_VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
const NI_POINT3_FROM_VECTOR: u32 = 0x0045_8620;
const NI_POINT3_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
const NI_QUATERNION_GET_VIEWER_STRING: u32 = 0x00a6_e190;
const NI_TRANSFORM_MAKE_IDENTITY: u32 = 0x00a8_6bf0;
const NODE_ARRAY_APPEND: u32 = 0x0076_1540;
const NODE_MAP_VTABLE: u32 = 0x010c_4d18;
const NODE_PREPARE: u32 = 0x00a6_8bf0;
const NORMALISE: u32 = 0x0056_11c0;
const NORMALISE_VECTOR: u32 = 0x0056_11c0;
const NULL_STRING: u32 = 0x0109_b220;
const OFFSET_DECAY: u32 = 0x0102_17d8;
const OFFSET_HIGH: u32 = 0x0101_712c;
const OFFSET_LOW: u32 = 0x0102_caf8;
const ONES_VECTOR: u32 = 0x010e_c7f0;
const ONE_LANES: u32 = 0x010c_7170;
const ONE_VECTOR: u32 = 0x010e_c7f0;
const PENETRATION_DEPTH_CEILING: u32 = 0x0101_8a90;
const PENETRATION_DEPTH_FLOOR: u32 = 0x0104_da4c;
const POINT_COPY: u32 = 0x0045_8620;
const POSE_BONE_TRANSFORM: u32 = 0x00cd_a8e0;
const POSE_FINISH: u32 = 0x00cc_1360;
const POSE_LOADER_LOAD: u32 = 0x00e9_2760;
const POSE_LOADER_RELEASE: u32 = 0x00e9_1fd0;
const POSE_MATCHING_NEW: u32 = 0x00ce_14b0;
const POSE_MODEL_SPACE_CHANGED: u32 = 0x00cd_9fe0;
const POSE_TOLERANCE: u32 = 0x0101_7d00;
const QUALITY_EXTENT_LIMIT: u32 = 0x0126_77bc;
const QUALITY_VELOCITY_LIMIT: u32 = 0x0126_77c0;
const QUALITY_VELOCITY_SCALE: u32 = 0x011b_0c48;
const QUANTISED_FLOAT_TABLE: u32 = 0x010c_7948;
const QUATERNION_ABS_MASK: u32 = 0x0101_7d10;
const QUATERNION_CHECK: u32 = 0x00cb_24c0;
const QUATERNION_SET_MUL: u32 = 0x00c6_6320;
const QUATERNION_TOLERANCE: u32 = 0x0101_7d00;
const RAY_UP_OFFSET: u32 = 0x010c_4dd0;
const RECORDS_FREE_DOUBLE: u32 = 0x0900_e008;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const RESTITUTION_CEILING: u32 = 0x0102_e958;
const RIGID_BODY_CINFO_HK_CONSTRUCT: u32 = 0x00cf_5ea0;
const RIGID_BODY_CONSTRUCT: u32 = 0x00ca_8c90;
const RIGID_BODY_CONTROLLER_DESTRUCT: u32 = 0x00cd_b6f0;
const RIGID_BODY_DRIVE_TO_POSE: u32 = 0x00cd_b7c0;
const RIGID_BODY_GET_CINFO: u32 = 0x00ca_8f50;
const RIGID_BODY_GET_MOTION: u32 = 0x00ca_86c0;
const RIGID_BODY_REINITIALIZE: u32 = 0x00cd_b3e0;
const RIGID_BODY_SET_MOTION_TYPE: u32 = 0x00ca_8420;
const ROOT_HALF: u32 = 0x0101_6248;
const ROOT_THREE: u32 = 0x0101_7718;
const SCALE_FACTOR: u32 = 0x0126_7c20;
const SCORE_LIMIT: u32 = 0x011b_02e4;
const SELECTOR_DEFAULT: u32 = 0x0126_7da8;
const SERIALIZABLE_LOAD_CINFO: u32 = 0x00c8_7710;
const SETTING_FLOAT_POINTER: u32 = 0x0040_3e20;
const SETTING_FOOT_A: u32 = 0x0126_7d98;
const SET_AXIS_ANGLE: u32 = 0x00cb_2450;
const SET_CO_USE_VEL: u32 = 0x00c8_0330;
const SET_MOTION: u32 = 0x00c6_a350;
const SET_MOTION_TYPE: u32 = 0x00ca_8420;
const SET_SLERP: u32 = 0x00cb_2850;
const SET_TO_REFERENCE_POSE: u32 = 0x00cd_a110;
const SIGN_LANES: u32 = 0x010c_44d0;
const SIGN_XYZ_LANES: u32 = 0x010c_4c00;
const SKIPPED_TYPE: u32 = 0x0126_817c;
const SMOOTHING_SCALE: u32 = 0x0126_7db4;
const STREAM_READ_MULTIPLE_LINK_IDS: u32 = 0x00a6_4670;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const STRING_COPY: u32 = 0x00a5_b690;
const STRING_DUPLICATE: u32 = 0x00cb_1410;
const SYNC_LOCAL_SPACE: u32 = 0x00cd_a690;
const SYNC_MODEL_SPACE: u32 = 0x00cd_a340;
const TARGET_CLAMP_DISTANCE: u32 = 0x011b_05a8;
const TARGET_OFFSET_NEGATIVE: u32 = 0x0102_caf8;
const TARGET_OFFSET_POSITIVE: u32 = 0x0101_712c;
const TICK_FACTOR: u32 = 0x011a_c39c;
const TIMER_RESET: u32 = 0x0044_8e30;
const TIMER_SECONDS: u32 = 0x011b_02e8;
const TO_QUATERNION: u32 = 0x00a6_df40;
const TRANSFORM_POINT: u32 = 0x00c7_f7a0;
const TRANSFORM_POINT_INVERSE: u32 = 0x00c7_f840;
const TYPE_FIRST: u32 = 0x0126_831c;
const UNIT_QUATERNION: u32 = 0x010c_71b0;
const UPDATE_OBJECT: u32 = 0x00a5_9c60;
const UPDATE_SYNC_TRANSFORM: u32 = 0x00c7_aa60;
const VCALL_THIS: u32 = 0x7777_0000;
const VECTOR_FILL: u32 = 0x0101_1d78;
const VECTOR_THIRD: u32 = 0x0101_2068;
const VIEWER_STRINGS_ADD: u32 = 0x0096_a610;
const VSLOT_ADD: u32 = 0x9c;
const VSLOT_CREATE_CLONE: u32 = 0x48;
const VSLOT_GET_RTTI: u32 = 0x08;
const VSLOT_IS_NODE: u32 = 0x0c;
const VSLOT_REMOVE: u32 = 0xa0;
const WEIGHT_OFFSET: u32 = 0x010c_4dc8;
const WORLD_OBJECT_ADD: u32 = 0x00c8_5810;
const WORLD_OBJECT_COPY_CINFO: u32 = 0x00c8_5880;
const WORLD_OBJECT_COPY_MEMBERS: u32 = 0x00c8_5900;
const WORLD_OBJECT_GET_PROPERTY: u32 = 0x00c8_5ef0;
const WORLD_OBJECT_GET_WORLD: u32 = 0x00c8_7a40;
const WORLD_TRANSFORM_FETCH: u32 = 0x0062_c250;
const WRAPPED_DATA: u32 = 0x00cd_f6c0;
const X87_SQRT: u32 = 0x00ec_6040;
const MOTION_CALLS: &[u32] = &[
    FIXED_STRING_EQUALS,
    FOOT_TIMER,
    GET_OBJECT_BY_NAME,
    APPLY_CANDIDATE,
    POSE_FINISH,
    0x0040_6d00,
    0x00e9_2760,
    0x0043_f8d0,
    0x0044_8e30,
    0x0045_8620,
    0x0056_11c0,
    0x0062_c250,
    0x0065_3290,
    0x0076_1540,
    0x0096_ae90,
    0x00a2_9680,
    0x00a5_9af0,
    0x00a5_9c60,
    0x00a6_8bf0,
    0x00a6_df40,
    0x00a6_e190,
    0x00a8_6bf0,
    0x00aa_1070,
    0x00aa_13e0,
    0x00b5_c360,
    0x00c6_6320,
    0x00c7_4ac0,
    0x00c7_4b70,
    0x00c7_4c20,
    0x00c7_4c90,
    0x00c7_4dd0,
    0x00c7_4ea0,
    0x00c7_5180,
    0x00c7_51f0,
    0x00c7_5460,
    0x00c7_55e0,
    0x00c7_5850,
    0x00c7_61f0,
    0x00c7_6220,
    0x00c7_6350,
    0x00c7_9340,
    0x00c7_9680,
    0x00c7_9a50,
    0x00c7_9e20,
    0x00c7_a2d0,
    0x00c7_a380,
    0x00c7_a410,
    0x00c7_a730,
    0x00c7_a990,
    0x00c7_b140,
    0x00c7_b4f0,
    0x00c7_b6a0,
    0x00c7_ba50,
    0x00c7_bcb0,
    0x00c7_c030,
    0x00c7_c2b0,
    0x00c7_c870,
    0x00c7_cb50,
    0x00c7_d030,
    0x00c7_e3b0,
    0x00c7_f640,
    0x00c8_5750,
    0x00c8_5810,
    0x00c8_5880,
    0x00c8_5900,
    0x00c8_5ef0,
    0x00c8_7a40,
    0x00c8_9a00,
    0x00c8_cce0,
    0x00c8_ce70,
    0x00c8_cfd0,
    0x00c8_d390,
    0x00c8_dac0,
    0x00c8_e800,
    0x00c8_eb20,
    0x00c8_ec60,
    0x00c8_ecf0,
    0x00c8_ef80,
    0x00c8_f080,
    0x00c8_f210,
    0x00c8_f510,
    0x00c9_08c0,
    0x00c9_0940,
    0x00c9_c1d0,
    0x00ca_8420,
    0x00ca_8630,
    0x00ca_86c0,
    0x00ca_8c90,
    0x00ca_8f50,
    0x00cb_0a60,
    0x00cb_0c00,
    0x00cb_0c10,
    0x00cb_1260,
    0x00cb_1280,
    0x00cb_1410,
    0x00cb_1600,
    0x00cb_2450,
    0x00cb_24c0,
    0x00cb_26e0,
    0x00cb_2850,
    0x00cb_2ca0,
    0x00cb_2d90,
    0x00cb_8fe0,
    0x00cc_00e0,
    0x00cc_01c0,
    0x00cc_05a0,
    0x00cc_81c0,
    0x00cd_8a10,
    0x00cd_8d90,
    0x00cd_9fe0,
    0x00cd_a4b0,
    0x00cd_a8d0,
    0x00cd_b290,
    0x00cd_b3e0,
    0x00cd_dcf0,
    0x00cd_def0,
    0x00cd_ea20,
    0x00cd_ea80,
    0x00cd_eaa0,
    0x00cd_f230,
    0x00cd_f290,
    0x00cd_f6c0,
    0x00ce_14b0,
    0x00ce_4a20,
    0x00ce_5370,
    0x00ec_6040,
    0x00ec_61c0,
    0x00ec_62f6,
    0x00ec_7230,
    0x00ec_7750,
];

fn ragdoll_handler(e: &mut Engine, a: &[u32]) -> Option<u32> {
    let _ = e.mem.u8(a[0] + 0x41);
    Some(1)
}
type CallLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
type Words = Rc<RefCell<Vec<Vec<u32>>>>;
type Captures = Rc<RefCell<Vec<Vec<u32>>>>;
type Snapshots = Rc<RefCell<Vec<Vec<u8>>>>;
type Mul = Rc<RefCell<Vec<(Vec<u32>, Vec<u32>)>>>;
type Seen = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
type AdjustTargetSeen = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
type InitBoneParamsSeen = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
type InitLookIkSeen = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
type LookAtUpdateSeen = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
struct FootRig {
    this: u32,
    setup: u32,
    infos: [u32; 3],
}
struct SkeletonRig {
    this: u32,
    mapper: u32,
}
struct IkRig {
    this: u32,
    pose: u32,
    records: u32,
}
struct InitRig {
    this: u32,
    share: u32,
}
struct DebugLines {
    this: u32,
    objects: [u32; 4],
    list: u32,
    body: u32,
    entry: u32,
}
struct Mappers {
    this: u32,
    records: [u32; 2],
    table: u32,
    entries: u32,
}
struct Scene {
    seen: AdjustTargetSeen,
    this: u32,
}
struct InitBoneParamsScene {
    seen: InitBoneParamsSeen,
    this: u32,
    pose: u32,
    transforms: u32,
    flags: u32,
}
struct InitLookIkScene {
    this: u32,
    mappers: u32,
    answer: Rc<Cell<u32>>,
}
struct LookAtUpdateScene {
    seen: LookAtUpdateSeen,
    this: u32,
    pose: u32,
    outputs: u32,
    locals: u32,
    flags: u32,
    solved: Rc<Cell<u8>>,
    scribble: Rc<Cell<bool>>,
    check: Rc<Cell<u8>>,
    angle: Rc<Cell<f64>>,
    vector: u32,
}
fn load4(e: &Engine, address: u32) -> [f32; 4] {
    [0, 4, 8, 12].map(|offset| e.mem.f32(address + offset))
}
fn store4(e: &mut Engine, address: u32, lanes: [f32; 4]) {
    for (lane, value) in lanes.into_iter().enumerate() {
        e.mem.set_f32(address + 4 * lane as u32, value);
    }
}
fn action(e: &mut Engine) -> u32 {
    item_of(e, ACTION_RTTI)
}

fn adjust_target_calls(seen: &AdjustTargetSeen, address: u32) -> Vec<Vec<u32>> {
    seen.borrow()
        .iter()
        .filter(|(a, _)| *a == address)
        .map(|(_, words)| words.clone())
        .collect()
}

fn answering(
    e: &mut Engine,
    log: &CallLog,
    address: u32,
    mut answer: impl FnMut(&mut Engine, &[u32]) -> u32 + 'static,
) {
    let kept = Rc::clone(log);
    e.register_double(address, move |e, a| {
        kept.borrow_mut().push((address, a.to_vec()));
        Ret {
            eax: answer(e, a),
            ..Ret::default()
        }
    });
}

fn body_engine(e: &mut Engine) {
    e.map(0x0100_0000, 0x0030_0000);
    e.map(0x00fd_f000, 0x1000);
}

fn body_setup(e: &mut Engine, position: [f32; 3], scale: f32) -> u32 {
    let body = e.mem.alloc(0x100);
    put_floats(e, body + 0x58, &position);
    e.mem.set_f32(body + 0x64, scale);
    body
}

fn body_with_one_constraint(e: &mut Engine) -> (u32, u32) {
    let (body, _) = rigid_body(e, &[]);
    let item = constraint(e);
    set_items(e, body, &[item]);
    (body.addr(), body.addr() + 0x14)
}

fn calls(seen: &Seen, address: u32) -> Vec<Vec<u32>> {
    seen.borrow()
        .iter()
        .filter(|(a, _)| *a == address)
        .map(|(_, words)| words.clone())
        .collect()
}

fn calls_to(log: &CallLog, address: u32) -> Vec<Vec<u32>> {
    log.borrow()
        .iter()
        .filter(|c| c.0 == address)
        .map(|c| c.1.clone())
        .collect()
}

fn collision_object(e: &mut Engine, double: u32, kind: u32) -> u32 {
    let log = CallLog::default();
    recorder(e, &log, double, kind);
    let object = object_with_vtable(e, &[(8, double)]);
    recorder(e, &log, double + 1, object);
    object_with_vtable(e, &[(0x3c, double + 1)])
}

fn constraint(e: &mut Engine) -> u32 {
    item_of(e, CONSTRAINT_RTTI)
}

fn debug_lines_setup(e: &mut Engine, log: &CallLog) -> DebugLines {
    let this = e.mem.alloc(0x300);
    let objects = [
        line_object(e, false),
        line_object(e, false),
        line_object(e, false),
        line_object(e, true),
    ];
    e.mem.set_f32(objects[0] + 0x98, 2.0);
    e.mem.set_u32(this + 0x58, objects[0]);
    e.mem.set_u32(this + 0x84, objects[1]);
    let entry = object_with_vtable(e, &[(0xc, 0x0900_000c)]);
    recorder(e, log, 0x0900_000c, objects[2]);
    let entries = e.mem.alloc(0x10);
    e.mem.set_u32(entries + 4, entry);
    e.mem.set_u32(objects[1] + 0xa0, entries);
    let line_array = e.mem.alloc(0x10);
    e.mem.set_u32(line_array, objects[3]);
    e.mem.set_u32(objects[2] + 0xa0, line_array);
    let skeleton = e.mem.alloc(0x40);
    let parents = e.mem.alloc(0x10);
    e.mem.set_i16(parents, -1);
    e.mem.set_i16(parents + 2, 0);
    e.mem.set_u32(skeleton + 0xc, parents);
    e.mem.set_u32(skeleton + 0x1c, 2);
    let mappers = e.mem.alloc(0x40);
    e.mem.set_u32(mappers + 8, skeleton);
    e.mem.set_u32(this + 0x2a4, mappers);
    let list = e.mem.alloc(0x40);
    let slots = e.mem.alloc(0x10);
    e.mem.set_i32(slots, -1);
    e.mem.set_i32(slots + 4, -1);
    e.mem.set_u32(list + 0x20, slots);
    let bodies = e.mem.alloc(0x10);
    let body = e.mem.alloc(0x100);
    e.mem.set_u32(bodies, body);
    e.mem.set_u32(list + 8, bodies);
    e.mem.set_u32(this + 0x48, list);
    let block = e.mem.alloc(0x60);
    put_floats(e, block, &[10.0, 20.0, 30.0, 0.0]);
    put_floats(e, block + 0x30, &[40.0, 50.0, 60.0, 0.0]);
    let cursor = e.mem.alloc(0x100);
    install_router(e, log, cursor);
    recorder(e, log, 0x0900_a00c, block);
    recorder(e, log, GET_POSE_MODEL_SPACE, 0);
    e.register_double(POINT_COPY, |e, a| {
        for word in 0..3 {
            let value = e.mem.u32(a[1] + 4 * word);
            e.mem.set_u32(a[0] + 4 * word, value);
        }
        Ret::default()
    });
    e.mem.set_f32(LINE_DEFAULT_WEIGHT, 0.5);
    for (lane, value) in [0x11u32, 0x22, 0x33, 0x44].into_iter().enumerate() {
        e.mem.set_u32(LINE_ACTIVE_COLOR + 4 * lane as u32, value);
    }
    DebugLines {
        this,
        objects,
        list,
        body,
        entry,
    }
}

fn do_pose_matching_setup(e: &mut Engine, log: &CallLog) -> (u32, u32, u32, u32, u32) {
    let this = e.mem.alloc(0x300);
    let world = e.mem.alloc(0x100);
    put_floats(e, world + 0x8c, &[3.0, 4.0, 0.0]);
    e.mem.set_u32(this + 0x58, world);
    let objects = e.mem.alloc(0x40);
    let counts = e.mem.alloc(0x40);
    e.mem.set_u32(counts + 0x1c, 2);
    e.mem.set_u32(objects + 0x2c, counts);
    e.mem.set_u32(this + 0x48, objects);
    e.mem.set_u32(this + 0x250, 0xa11c);
    e.mem.set_u32(this + 0x248, 0xb00b);
    e.mem.set_u32(this + 0x288, 0xffff_ffff);
    e.mem.set_u32(this + 0x258, 0xffff_ffff);
    e.mem.set_u32(this + 0x26c, 0);
    e.mem.set_u32(this + 0x268, 1000);
    e.mem.set_f32(this + 0x280, 4.0);
    e.mem.set_f32(this + 0x27c, 2.0);
    install_sqrt(e, log);
    install_timer(e, 100);
    e.set_global(TICK_FACTOR, 2.0f32);
    e.mem.set_f32(SCORE_LIMIT, 1.0);
    let cursor = e.mem.alloc(0x400);
    let (router, _) = install_router(e, log, cursor);
    recorder(e, log, GET_POSE_MODEL_SPACE, 0);
    recorder(e, log, APPLY_CANDIDATE, 0);
    e.register_double(FIND_BEST_CANDIDATE, |e, a| {
        e.mem.set_f32(a[2], 0.5);
        Ret {
            eax: 4,
            ..Ret::default()
        }
    });
    let flag = e.mem.alloc(0x10);
    (this, flag, cursor, objects, router)
}

fn engine(e: &mut Engine) {
    e.map(0x0100_0000, 0x0030_0000);
    e.map(0x00fd_f000, 0x1000);
}

fn feedback_setup(e: &mut Engine, log: &CallLog) -> (u32, [u32; 2], u32, u32) {
    let (this, _) = world_setup(e, log, false);
    let list = e.mem.u32(this + 0x48);
    let bodies = [e.mem.alloc(0x400), e.mem.alloc(0x400)];
    let worlds = e.mem.u32(list + 8);
    e.mem.set_u32(worlds + 4, bodies[0]);
    e.mem.set_u32(worlds + 8, bodies[1]);
    let slots = e.mem.alloc(0x10);
    e.mem.set_i32(slots, 1);
    e.mem.set_i32(slots + 4, -1);
    e.mem.set_i32(slots + 8, 2);
    e.mem.set_u32(list + 0x20, slots);
    let count_holder = e.mem.alloc(0x40);
    e.mem.set_u32(count_holder + 0x1c, 3);
    e.mem.set_u32(list + 0x2c, count_holder);
    let skeleton = e.mem.alloc(0x80);
    let table = e.mem.alloc(0x10);
    e.mem.set_u16(table, 0);
    e.mem.set_u16(table + 2, 2);
    e.mem.set_u32(skeleton + 0x44, table);
    e.mem.set_u32(skeleton + 0x48, 2);
    let owner = e.mem.alloc(0x40);
    e.mem.set_u32(owner + 0x18, skeleton);
    e.mem.set_u32(this + 0x2a4, owner);
    for (index, body) in bodies.iter().enumerate() {
        let kind = [2u8, 5][index];
        e.mem.set_u8(body + 0xe8, kind);
        e.mem.set_u8(body + 0x2a, [1u8, 4][index]);
        put_floats(e, body + 0x1b0, &[1.0, 2.0, 3.0, 4.0]);
        put_floats(e, body + 0x1c0, &[5.0, 6.0, 7.0, 8.0]);
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(vtable + 0x40, 0x0900_0040);
        e.mem.set_u32(vtable + 0x44, 0x0900_0044);
        e.mem.set_u32(body + 0xe0, vtable);
    }
    recorder(e, log, 0x0900_0040, 0);
    recorder(e, log, 0x0900_0044, 0);
    let cursor = e.mem.alloc(0x400);
    let (router, _) = install_router(e, log, cursor);
    for double in [
        SET_MOTION_TYPE,
        MOTION_TYPE_FOLLOWUP,
        ENTITY_ACTIVATE,
        MEMSET,
        TIMER_RESET,
    ] {
        recorder(e, log, double, 0);
    }
    e.register_double(MOTION_TYPE_CHECK, |e, a| Ret {
        eax: u32::from((1..=3).contains(&e.mem.u32(a[0])) || e.mem.u32(a[0]) == 6),
        ..Ret::default()
    });
    install_timer(e, 100);
    e.set_global(TICK_FACTOR, 2.0f32);
    e.mem.set_f32(TIMER_SECONDS, 3000.0);
    e.set_global(POSE_TOLERANCE, 0.001f32);
    e.mem.set_u8(this + 0x28d, 1);
    (this, bodies, cursor, router)
}

fn fill(e: &mut Engine, address: u32, words: [u32; 4]) {
    for (lane, word) in words.into_iter().enumerate() {
        e.mem.set_u32(address + 4 * lane as u32, word);
    }
}

fn fill_table(e: &mut Engine) {
    for index in 0..256u32 {
        e.mem
            .set_f32(QUANTISED_FLOAT_TABLE + 4 * index, index as f32 * 0.5);
    }
}

fn fixed_constraint(e: &mut Engine) -> u32 {
    e.mem.set_u32(FIXED_CONSTRAINT_RTTI + 4, CONSTRAINT_RTTI);
    item_of(e, FIXED_CONSTRAINT_RTTI)
}

fn float_ret(value: f32) -> Ret {
    Ret {
        st0: f64::from(value),
        ..Ret::default()
    }
}

fn floats(e: &Engine, address: u32, count: u32) -> Vec<f32> {
    (0..count).map(|i| e.mem.f32(address + 4 * i)).collect()
}

fn foot_node(e: &mut Engine, child: Option<u32>) -> u32 {
    let node = object_with_vtable(e, &[(0xc, 0x0900_100c)]);
    if let Some(child) = child {
        let children = e.mem.alloc(0x10);
        e.mem.set_u32(children, child);
        e.mem.set_u32(node + 0xa0, children);
        e.mem.set_u16(node + 0xa6, 1);
    }
    node
}

fn foot_rig(e: &mut Engine, log: &CallLog, names: u32) -> FootRig {
    const RADIANS: f64 = std::f64::consts::PI / 180.0;
    for (address, value) in [
        (0x0102_f248u32, 180.0 / std::f64::consts::PI),
        (0x0106_6808, 90.0),
        (0x0102_0758, 10.0),
        (0x0102_3128, RADIANS),
        (0x0102_fc70, 20.0),
        (0x0101_1590, 2.0),
    ] {
        e.mem.set_f64(address, value);
    }
    e.mem.set_f32(0x0101_6248, 0.5);
    e.mem.set_f32(0x0101_7718, 3.0);
    recorder(e, log, 0x0900_100c, 1);
    let third = foot_node(e, None);
    let second = foot_node(e, Some(third));
    let top = foot_node(e, Some(second));
    recorder(e, log, GET_OBJECT_BY_NAME, top);
    recorder(e, log, STRING_COPY, 0x7000_0000);
    recorder(e, log, INTERLOCKED_DECREMENT, 0);
    let shape = e.mem.alloc(0x40);
    let capsule = e.mem.alloc(0x40);
    let inner = e.mem.alloc(0x40);
    let holder = object_with_vtable(e, &[(0xb4, 0x0900_10b4)]);
    e.mem.set_u32(shape + 8, capsule);
    e.mem.set_u32(capsule + 0x10, inner);
    e.mem.set_u32(inner + 8, holder);
    recorder(e, log, EMPTY_LOCK, 0);
    let nodes = [top, second, third];
    let collisions = [e.mem.alloc(0x40), e.mem.alloc(0x40), e.mem.alloc(0x40)];
    let infos = [e.mem.alloc(0x40), e.mem.alloc(0x40), e.mem.alloc(0x40)];
    for (index, name) in [0xa0u32, 0xb0, 0xc0].into_iter().enumerate() {
        let named = e.mem.alloc(0x10);
        e.mem.set_u32(named + 8, name);
        e.mem.set_u32(collisions[index] + 8, named);
        e.mem.set_u32(collisions[index] + 0x10, shape);
    }
    e.register_double(FIND_NEXT_COLLISION_OBJECT, move |_, a| Ret {
        eax: nodes
            .iter()
            .position(|&node| node == a[0])
            .map_or(0, |index| collisions[index]),
        ..Ret::default()
    });
    e.register_double(0x0900_10b4, move |e, a| {
        let handle = e.mem.u32(a[1]);
        Ret {
            eax: nodes
                .iter()
                .position(|&node| node == handle)
                .map_or(0, |index| infos[index]),
            ..Ret::default()
        }
    });
    put_floats(e, infos[1] + 0x10, &[3.0]);
    put_floats(e, infos[1] + 0x20, &[1.0]);
    put_floats(e, infos[2] + 4, &[0.5]);
    put_floats(e, infos[2] + 0x10, &[2.0, 0.0, 0.0, 0.0]);
    let shapes = [e.mem.alloc(0x100), e.mem.alloc(0x100)];
    put_floats(e, shapes[0] + 0x20, &[0.0, 3.0, 4.0, 0.0]);
    put_floats(e, shapes[1] + 0x50, &[0.25, 0.0, 0.0, 0.0]);
    let sources = [e.mem.alloc(0x10), e.mem.alloc(0x10)];
    let mut casts = [0; 2];
    for (index, shape_address) in shapes.into_iter().enumerate() {
        let held = e.mem.alloc(0x10);
        e.mem.set_u32(held + 4, shape_address);
        let body = e.mem.alloc(0x40);
        e.mem.set_u32(body + 0x14, held);
        casts[index] = e.mem.alloc(0x40);
        e.mem.set_u32(casts[index] + 0x10, body);
        e.mem.set_u32(nodes[index + 1] + 0x1c, sources[index]);
    }
    e.register_double(0x0065_3290, move |_, a| Ret {
        eax: sources
            .iter()
            .position(|&source| source == a[0])
            .map_or(0, |index| casts[index]),
        ..Ret::default()
    });
    e.register_double(CAST_TYPED, |_, a| Ret {
        eax: if a[0] == TYPE_FIRST { a[1] } else { 0 },
        ..Ret::default()
    });
    e.register_double(CAPSULE_HOLDER, |_, a| Ret {
        eax: a[0],
        ..Ret::default()
    });
    let settings = [e.mem.alloc(4), e.mem.alloc(4)];
    e.mem.set_f32(settings[0], 1.5);
    e.mem.set_f32(settings[1], 0.5);
    e.register_double(SETTING_FLOAT_POINTER, move |_, a| Ret {
        eax: settings[usize::from(a[0] != SETTING_FOOT_A)],
        ..Ret::default()
    });
    let cosines = Rc::new(RefCell::new(Vec::new()));
    let kept = Rc::clone(&cosines);
    e.register_double(CRT_COSINE, move |_, a| {
        let mut seen = kept.borrow_mut();
        seen.push(f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32));
        st0([0.25, 0.75][(seen.len() - 1) % 2])
    });
    let this = e.mem.alloc(0x300);
    e.mem.set_u32(this + 0x58, 0x5000);
    e.mem.set_u8(this + 0x42, 1);
    let setup = e.mem.alloc(0x20);
    let name_array = e.mem.alloc(4 * names.max(1));
    for index in 0..names {
        e.mem.set_u32(name_array + 4 * index, 0x8000 + 8 * index);
    }
    e.mem.set_u32(setup + 4, name_array);
    e.mem.set_u32(setup + 8, names);
    let _record = e.mem.alloc(0x78);
    FootRig { this, setup, infos }
}

fn grab_ik_controller(e: &mut Engine, flag: u8) -> u32 {
    let this = e.mem.alloc(0x300);
    let owner = e.mem.alloc(0x20);
    let skeleton = e.mem.alloc(0x20);
    e.mem.set_u32(this + 0x2a4, owner);
    e.mem.set_u32(owner + 0xc, skeleton);
    e.mem.set_u8(this + 0x42, flag);
    for entry in [this + 0x1b0, this + 0x1e0] {
        set_entry(e, entry, 0x99, 1.5, 2.5, [1, 1]);
    }
    this
}

fn grab_setup(e: &mut Engine) -> (u32, CallLog, Snapshots) {
    let log = CallLog::default();
    e.set_global(SCALE_FACTOR, 0.5f32);
    e.set_global(0x0126_7dfc, 0.5f32);
    e.set_global(0x0101_3ea4, 0.1f32);
    put_floats(e, ONES_VECTOR, &[1.0; 4]);
    put_floats(e, CONSTANT_VECTOR_A, &[0.0; 4]);
    put_floats(e, CONSTANT_VECTOR_B, &[0.0; 4]);
    e.mem.set_f32(0x0101_2054, 0.0);
    e.register_double(0x00c7_f840, {
        let kept = Rc::clone(&log);
        move |e, a| {
            kept.borrow_mut().push((0x00c7_f840, a.to_vec()));
            put_floats(e, a[0], &[7.0, 8.0, 9.0, 10.0]);
            Ret::default()
        }
    });
    let records = Rc::new(RefCell::new(Vec::new()));
    e.register_double(0x00cd_bae0, {
        let kept = Rc::clone(&log);
        let records = Rc::clone(&records);
        move |e, a| {
            kept.borrow_mut().push((0x00cd_bae0, a.to_vec()));
            records.borrow_mut().push(e.mem.bytes(a[1], 0x90));
            Ret::default()
        }
    });
    let this = e.mem.alloc(0x300);
    e.mem.set_u32(this + 0x88, 0x5151);
    for (index, bone) in [1u16, 2, 3, 4, 5, 6].into_iter().enumerate() {
        e.mem.set_u16(this + 0x210 + 2 * index as u32, bone);
    }
    e.mem.set_u8(this + 0x21e, 0x55);
    (this, log, records)
}

fn hash_map(e: &mut Engine) -> (u32, CallLog) {
    let log = CallLog::default();
    let vtable = e.mem.alloc(0x40);
    for (slot, double) in [
        (4, 0x0900_0004),
        (8, 0x0900_0008),
        (0xc, 0x0900_000c),
        (0x14, 0x0900_0014),
    ] {
        e.mem.set_u32(vtable + slot, double);
    }
    let kept = Rc::clone(&log);
    e.register_double(0x0900_0004, move |_, a| {
        kept.borrow_mut().push((4, a.to_vec()));
        Ret {
            eax: a[1] & 7,
            ..Ret::default()
        }
    });
    let kept = Rc::clone(&log);
    e.register_double(0x0900_0008, move |_, a| {
        kept.borrow_mut().push((8, a.to_vec()));
        Ret {
            eax: u32::from(a[1] == a[2]),
            ..Ret::default()
        }
    });
    let kept = Rc::clone(&log);
    e.register_double(0x0900_0014, move |e, a| {
        kept.borrow_mut().push((0x14, a.to_vec()));
        Ret {
            eax: e.mem.alloc(0x10),
            ..Ret::default()
        }
    });
    let kept = Rc::clone(&log);
    e.register_double(0x0900_000c, move |e, a| {
        kept.borrow_mut().push((0xc, a.to_vec()));
        e.mem.set_u32(a[1] + 4, a[2]);
        e.mem.set_u16(a[1] + 8, a[3] as u16);
        Ret::default()
    });
    let map = e.mem.alloc(0x10);
    e.mem.set_u32(map, vtable);
    let table = e.mem.alloc(0x20);
    e.mem.set_u32(map + 8, table);
    (map, log)
}

fn ik_rig(e: &mut Engine, log: &CallLog, feet: u32, flags: &[u32]) -> IkRig {
    set_pose_constants(e);
    for (address, value) in [
        (0x0126_7d48u32, 0.125f32),
        (0x0126_7d54, 0.25),
        (0x0126_7d60, 0.5),
        (0x0126_7d6c, 0.75),
        (0x0126_7d78, 0.875),
        (FOOT_HEIGHT_SCALE, 0.5),
        (FOOT_HEIGHT_LIMIT, 1.0),
        (FOOT_TIME_TOTAL, 10.0),
        (BLEND_FACTOR, 0.5),
        (SELECTOR_DEFAULT, 0.5),
        (SMOOTHING_SCALE, 2.0),
        (OFFSET_LOW, -5.0),
        (OFFSET_HIGH, 5.0),
    ] {
        e.mem.set_f32(address, value);
    }
    put_floats(e, ONE_VECTOR, &[1.0; 4]);
    put_floats(e, NEGATIVE_BLEND_BASE, &[0.0; 4]);
    e.mem.set_f64(FOOT_TIME_SCALE, 1000.0);
    e.mem.set_f64(OFFSET_DECAY, 0.8);
    e.mem.set_u32(DECAY_STEPS, 5);
    recorder(e, log, FOOT_INPUT_CONSTRUCT, 0);
    let calls = Rc::new(std::cell::Cell::new(0u32));
    e.register_double(FOOT_TIMER, move |_, _| {
        calls.set(calls.get() + 1);
        st0(f64::from(calls.get()) * 0.5)
    });
    let pose = pose_setup(e, &[-1, 0, 1], flags);
    let local = e.mem.u32(pose + 0x10);
    let output = e.mem.u32(pose + 4);
    for bone in 0..3 {
        put_floats(e, local + 0x30 * bone + 0x20, &[2.0, 2.0, 2.0, 1.0]);
        put_floats(e, output + 0x30 * bone, &[3.0, 3.0, 3.0, 0.0]);
        put_floats(e, output + 0x30 * bone + 0x20, &[2.0, 2.0, 2.0, 2.0]);
    }
    put_floats(e, local, &[1.0, 2.0, 2.0, 0.0]);
    let model = e.mem.alloc(0x30);
    put_floats(e, model, &[7.0, 8.0, 9.0, 0.0]);
    put_floats(e, model + 0x10, &[0.0, 0.0, 0.0, 1.0]);
    recorder(e, log, CALCULATE_BONE_MODEL_SPACE, model);
    let this = e.mem.alloc(0x300);
    e.mem.set_u32(this + 0x88, pose);
    let records = e.mem.alloc(0x1a0);
    let objects = [e.mem.alloc(0x100), e.mem.alloc(0x100)];
    for (index, object) in objects.into_iter().enumerate() {
        e.mem.set_u32(records + 0xd0 * index as u32, object);
        e.mem.set_i16(object + 0x18, index as i16 + 1);
        put_floats(e, object + 0x30, &[9.0 + index as f32; 4]);
    }
    e.mem.set_u32(this + 0x22c, records);
    e.mem.set_u32(this + 0x230, feet);
    e.mem.set_f32(this + 0x23c, 1.0);
    e.mem.set_f32(this + 0x244, 0.5);
    IkRig {
        this,
        pose,
        records,
    }
}

fn init_bone_params_scene(e: &mut Engine, found: u32, parent: u16) -> InitBoneParamsScene {
    e.map(0x0100_0000, 0x0030_0000);
    e.set_global(VECTOR_FILL, 0.0f32);
    e.set_global(VECTOR_THIRD, 1.0f32);
    e.set_global(ROOT_THREE, 3.0f32);
    e.set_global(ROOT_HALF, 0.5f32);
    e.set_global(SCALE_FACTOR, 1.0f32);
    for lane in 0..4 {
        e.mem.set_f32(NEG_HALF_LANES + 4 * lane, -0.5);
    }
    let seen: InitBoneParamsSeen = Rc::new(RefCell::new(Vec::new()));
    let this = e.mem.alloc(0x400);
    let owner = e.mem.alloc(0x40);
    let skeleton = e.mem.alloc(0x40);
    let parents = e.mem.alloc(0x10);
    e.mem.set_u32(this + 0x2a4, owner);
    e.mem.set_u32(owner + 0xc, skeleton);
    e.mem.set_u32(skeleton + 0xc, parents);
    if found != 0xffff {
        e.mem.set_u16(parents + 2 * found, parent);
    }
    let world = e.mem.alloc(0x100);
    e.mem.set_u32(this + 0x58, world);
    for word in 0..13 {
        e.mem.set_u32(world + 0x68 + 4 * word, 100 + word);
    }
    e.mem.set_u32(this + 0x88, 0xcafe);
    let pose = e.mem.alloc(0x40);
    let transforms = e.mem.alloc(0x30 * 4);
    let flags = e.mem.alloc(0x20);
    e.mem.set_u32(pose + 0x10, transforms);
    e.mem.set_u32(pose + 0x1c, flags);
    for bone in 0..4 {
        store4(e, transforms + 0x30 * bone + 0x10, [0.0, 0.0, 0.0, 1.0]);
    }
    let log = Rc::clone(&seen);
    e.register_double(FIND_BONE_WITH_NAME, move |_, a| {
        log.borrow_mut().push((FIND_BONE_WITH_NAME, a.to_vec()));

        (0xdead_0000 | found).into_ret()
    });
    let product = e.mem.alloc(0x30);
    for word in 0..9 {
        e.mem.set_u32(product + 4 * word, 200 + word);
    }
    let log = Rc::clone(&seen);
    e.register_double(MATRIX_MULTIPLY, move |_, a| {
        log.borrow_mut().push((MATRIX_MULTIPLY, a.to_vec()));
        product.into_ret()
    });
    let log = Rc::clone(&seen);
    e.register_double(TO_QUATERNION, move |e, a| {
        let words = (0..13).map(|word| e.mem.u32(a[1] + 4 * word)).collect();
        log.borrow_mut().push((TO_QUATERNION, words));
        Ret::default()
    });
    e.register_double(NORMALISE, |_, _| Ret::default());
    InitBoneParamsScene {
        seen,
        this,
        pose,
        transforms,
        flags,
    }
}

fn init_fixture(
    e: &mut Engine,
    mass: f32,
    motion: u8,
) -> (Ptr<BhkRigidBody>, u32, Ptr<BhkRigidBodyCinfo>) {
    install_heap(e);
    quiet_lock(e);
    e.set_global(PENETRATION_DEPTH_FLOOR, 0.001f32);
    e.set_global(PENETRATION_DEPTH_CEILING, 0.2f64);
    e.set_global(DEFAULT_PENETRATION_DEPTH, 0.15f32);
    e.set_global(MAX_LINEAR_VELOCITY_FLOOR, 1000.0f64);
    e.set_global(DEFAULT_MAX_LINEAR_VELOCITY, 1000.0f32);
    e.set_global(RESTITUTION_CEILING, 1.99f64);
    e.set_global(DEFAULT_RESTITUTION, 1.98f32);
    e.set_global(QUALITY_EXTENT_LIMIT, 0.5f32);
    e.set_global(QUALITY_VELOCITY_SCALE, 2.0f32);
    e.set_global(QUALITY_VELOCITY_LIMIT, 1.0f32);
    e.set_global(AABB_HIGH_FILL, 0.001f32);
    e.register_double(INIT_SET_HK_OBJECT, |e, a| {
        e.mem.set_u32(a[0] + 8, a[1]);
        Ret::default()
    });
    e.register_double(INIT_POST_INIT, |_, _| Ret::default());
    e.register_double(REMOVE_REFERENCE, |_, _| Ret::default());
    e.register_double(RIGID_BODY_SET_MOTION_TYPE, |_, _| Ret::default());
    e.register_double(0x0900_001c, |e, a| {
        set_vector(e, a[3], [0.0; 4]);
        set_vector(e, a[3] + 0x10, [1.0, 2.0, 3.0, 0.0]);
        Ret::default()
    });
    let shape = object(e, &[(0x1c, 0x0900_001c)]);
    let hk_body = e.mem.alloc(0x400);
    e.mem.set_u32(hk_body + 0x10, shape);
    e.register_double(RIGID_BODY_CONSTRUCT, move |_, _| ret(hk_body));
    let (body, _) = rigid_body(e, &[(0x8c, INIT_SET_HK_OBJECT), (0xbc, INIT_POST_INIT)]);
    e.set(body, BhkRigidBody::phkObject, Ptr::NULL);
    let cinfo = e.new_object::<BhkRigidBodyCinfo>();
    let base = cinfo.addr();
    e.mem.set_u32(base, 0x11);
    e.mem.set_u32(base + 4, 0x22);
    e.mem.set_f32(base + 0xb0, mass);
    e.mem.set_u8(base + 0xd4, motion);
    e.mem.set_u8(base + 0xd7, 0xff);
    e.mem.set_u8(base + 0xd6, 9);
    e.mem.set_f32(base + 0xd0, 0.0);
    e.mem.set_f32(base + 0xc8, 10.0);
    e.mem.set_f32(base + 0xc4, 2.5);
    (body, hk_body, cinfo)
}

fn init_look_ik_recorder(e: &mut Engine, seen: &InitLookIkSeen, address: u32) {
    let log = Rc::clone(seen);
    e.register_double(address, move |_, a| {
        log.borrow_mut().push((address, a.to_vec()));
        Ret::default()
    });
}

fn init_look_ik_scene(e: &mut Engine) -> InitLookIkScene {
    e.map(0x0100_0000, 0x0030_0000);
    e.set_global(VECTOR_FILL, 0.0f32);
    e.set_global(VECTOR_THIRD, 1.0f32);
    e.set_global(SCALE_FACTOR, 1.0f32);
    e.set_global(LOOK_IK_POSE_X, 9.0f32);
    e.set_global(LOOK_IK_POSE_Y, 6.0f32);
    let seen: InitLookIkSeen = Rc::new(RefCell::new(Vec::new()));

    let vtable = e.mem.alloc(0x20);
    e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
    let allocator = e.mem.alloc(0x10);
    e.mem.set_u32(allocator, vtable);
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router + 0x10, allocator);
    e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
    let log = Rc::clone(&seen);
    e.register_double(ALLOCATE_SLOT, move |e, a| {
        log.borrow_mut().push((ALLOCATE_SLOT, a.to_vec()));
        e.mem.alloc(a[1]).into_ret()
    });
    let log = Rc::clone(&seen);
    e.register_double(MEMORY_ALLOCATE, move |e, a| {
        log.borrow_mut().push((MEMORY_ALLOCATE, a.to_vec()));
        e.mem.alloc(a[1]).into_ret()
    });
    let log = Rc::clone(&seen);
    e.register_double(ARRAY_RESERVE, move |e, a| {
        log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
        let data = e.mem.alloc(a[2] * a[3]);
        e.mem.set_u32(a[1], data);
        e.mem.set_u32(a[1] + 8, a[2]);
        Ret::default()
    });
    for address in [
        HK_STRING_CONSTRUCT,
        HK_STRING_DESTRUCT,
        SET_TO_REFERENCE_POSE,
        SYNC_MODEL_SPACE,
    ] {
        init_look_ik_recorder(e, &seen, address);
    }

    let log = Rc::clone(&seen);
    e.register_double(NI_TRANSFORM_MAKE_IDENTITY, move |e, a| {
        log.borrow_mut()
            .push((NI_TRANSFORM_MAKE_IDENTITY, a.to_vec()));
        for word in 0..13 {
            let value = match word {
                0 | 4 | 8 | 12 => 1.0f32,
                _ => 0.0,
            };
            e.mem.set_f32(a[0] + 4 * word, value);
        }
        Ret::default()
    });
    init_look_ik_recorder(e, &seen, INIT_LOOK_IK_TO_QUATERNION);
    init_look_ik_recorder(e, &seen, INIT_LOOK_IK_NORMALISE);
    let answer = Rc::new(Cell::new(1u32));
    let reply = Rc::clone(&answer);
    let log = Rc::clone(&seen);
    e.register_double(INIT_BONE_PARAMS, move |_, a| {
        log.borrow_mut().push((INIT_BONE_PARAMS, a.to_vec()));
        reply.get().into_ret()
    });
    let this = e.mem.alloc(0x300);
    let mappers = e.mem.alloc(0x40);
    e.mem.set_u32(this + 0x2a4, mappers);
    e.mem.set_u8(this + 0x42, 1);
    e.mem.set_u8(this + 0x190, 1);
    e.mem.set_u32(this + 0x88, 0xbeef);
    for lane in 0..4 {
        e.mem.set_f32(this + 0x160 + 4 * lane, 1.0 + lane as f32);
        e.mem.set_f32(this + 0x150 + 4 * lane, 5.0 + lane as f32);
    }
    InitLookIkScene {
        this,
        mappers,
        answer,
    }
}

fn init_rig(e: &mut Engine, log: &CallLog, reorder: u32, with_cast: bool) -> InitRig {
    install_ni2hk(e);
    e.mem.set_u32(NULL_STRING, 0x7000);
    for address in [
        POSE_LOADER_LOAD,
        0x00b5_82b0,
        0x00a5_d3a0,
        0x00a8_6bf0,
        0x0062_4ad0,
        0x00ce_5310,
        0x00ce_5370,
    ] {
        recorder(e, log, address, 0);
    }
    recorder(e, log, INTERLOCKED_INCREMENT, 1);
    recorder(e, log, INTERLOCKED_DECREMENT, 1);
    answering(e, log, STRING_COPY, |_, a| a[0] + 0x1000);
    let (_router, _allocator) = install_router(e, log, INIT_CURSOR);
    answering(e, log, 0x0900_a004, |e, a| e.mem.alloc(a[1]));
    answering(e, log, 0x00aa_13e0, |e, a| {
        let object = e.mem.alloc(a[0]);
        for offset in (0..a[0]).step_by(4) {
            e.mem.set_u32(object + offset, 0xdead_beef);
        }
        object
    });
    let conversions = Captures::default();
    let kept = Rc::clone(&conversions);
    e.register_double(0x00a6_df40, move |e, a| {
        kept.borrow_mut().push(vec![
            a[0],
            a[1],
            e.mem.u32(a[1] + 0x24),
            e.mem.u32(a[1] + 0x30),
        ]);
        Ret::default()
    });
    let collision_node = e.mem.alloc(0x80);
    put_floats(e, collision_node + 0x34 + 0x24, &[2.0, 4.0, 6.0]);
    e.mem.set_f32(collision_node + 0x34 + 0x30, 3.0);
    let holder = e.mem.alloc(0x10);
    let cast_object = e.mem.alloc(0x60);
    for offset in 0..8 {
        e.mem
            .set_u32(cast_object + 0x20 + 4 * offset, 0x1111_1111 * (offset + 1));
    }
    let collision = e.mem.alloc(0x20);
    e.mem.set_u32(collision + 8, collision_node);
    e.mem
        .set_u32(collision + 0x10, if with_cast { holder } else { 0 });
    answering(e, log, FIND_NEXT_COLLISION_OBJECT, move |_, a| {
        if a[0] == INIT_NODE {
            collision
        } else {
            0
        }
    });
    answering(e, log, CAST_OBJECT, move |_, a| {
        if a[1] == INIT_CAST_TYPE {
            cast_object
        } else {
            0
        }
    });
    let quaternions = Captures::default();
    let kept = Rc::clone(&quaternions);
    e.register_double(0x00cb_2d90, move |e, a| {
        let mut words = vec![a[0], a[1]];
        words.extend((0..4).map(|i| e.mem.u32(a[0] + 0x30 + 4 * i)));
        kept.borrow_mut().push(words);
        Ret::default()
    });
    let result = e.mem.alloc(0x40);
    put_floats(e, result + 0x24, &[8.0, 10.0, 12.0]);
    e.mem.set_f32(result + 0x30, 7.0);
    answering(e, log, 0x0062_c250, move |_, _| result);
    let arrays = Captures::default();
    let kept = Rc::clone(&arrays);
    let log_reorder = Rc::clone(log);
    e.register_double(0x00ce_a030, move |e, a| {
        log_reorder.borrow_mut().push((0x00ce_a030, a.to_vec()));
        let mut words = vec![a[0], a[1]];
        for array in [a[0], a[1]] {
            words.extend((0..4).map(|i| e.mem.u32(array + 4 * i)));
        }
        kept.borrow_mut().push(words);
        Ret {
            eax: reorder,
            ..Ret::default()
        }
    });
    let built = e.mem.alloc(0x40);
    let built_bones = e.mem.alloc(0x20);
    for (index, name) in [0x6001, 0x6009, 0x6011].into_iter().enumerate() {
        e.mem.set_u32(built_bones + 8 * index as u32, name);
    }
    e.mem.set_u8(built_bones + 4, 1);
    e.mem.set_u32(built + 0x18, built_bones);
    e.mem.set_u32(built + 0x1c, 3);
    let transform = e.mem.alloc(0x40);
    e.mem.set_u32(built + 0x24, transform);
    answering(e, log, 0x00ce_b2c0, move |_, _| built);
    let instance = e.mem.alloc(0x10);
    answering(e, log, 0x00ce_a810, move |_, _| instance);
    answering(e, log, 0x00ec_7750, |_, a| {
        u32::from(a[1] == INIT_HEAD_NAME && (a[0] == 0x6008 || a[0] == 0x6010))
    });
    let controller = e.mem.alloc(0x10);
    let controller_floats = e.mem.alloc(0x30);
    e.mem.set_u32(controller, controller_floats);
    answering(e, log, 0x00cd_b400, move |_, _| controller);
    for index in 0..12 {
        let bits = if index == 1 {
            0x7f80_0001
        } else {
            0x3f80_0000 + index
        };
        e.mem.set_u32(0x0126_7c7c + 0xc * index, bits);
    }
    answering(e, log, 0x00cd_d390, |_, _| 3);
    let params = Captures::default();
    let kept = Rc::clone(&params);
    let log_mapping = Rc::clone(log);
    e.register_double(0x00ce_61c0, move |e, a| {
        log_mapping.borrow_mut().push((0x00ce_61c0, a.to_vec()));
        kept.borrow_mut().push(vec![
            e.mem.u32(a[0]),
            e.mem.u32(a[0] + 4),
            u32::from(e.mem.u8(a[0] + 0x39)),
        ]);
        Ret::default()
    });
    answering(e, log, 0x00ce_4a20, |_, a| a[0] + 0x10);
    let mapper_skeleton = e.mem.alloc(0x40);
    let mapper_structure = e.mem.alloc(0x10);
    e.mem.set_u8(mapper_structure + 4, 1);
    e.mem.set_u32(mapper_skeleton + 0x18, mapper_structure);
    let share = e.mem.alloc(0x40);
    e.mem.set_u32(share + 0xc, mapper_skeleton);
    let this = e.mem.alloc(0x300);
    e.mem.set_u32(this + 0x2a0, INIT_NAME);
    e.mem.set_u32(this + 0x2a4, share);
    InitRig { this, share }
}

fn install_bone_lookup(e: &mut Engine, log: &CallLog, missing: Option<u32>) {
    let names = [
        0x0102_03c4u32,
        0x010c_4c50,
        0x010c_4c40,
        0x0102_03a0,
        0x010c_4c30,
        0x010c_4c20,
    ];
    let kept = Rc::clone(log);
    e.register_double(0x00cd_d390, move |_, a| {
        kept.borrow_mut().push((0x00cd_d390, a.to_vec()));
        let position = names.iter().position(|n| *n == a[1]).unwrap() as u32;
        Ret {
            eax: if missing == Some(position) {
                0xffff_ffff
            } else {
                position + 1
            },
            ..Ret::default()
        }
    });
}

fn install_foot_ik(
    e: &mut Engine,
    log: &CallLog,
    rig: &FootRig,
    lookups: u32,
    real_solver: bool,
) -> (Words, u32) {
    let owner = e.mem.alloc(0x40);
    e.mem.set_u32(owner + 0xc, 0x7e7e);
    let mapper = e.mem.alloc(0x40);
    let records = e.mem.alloc(0x80);
    e.mem.set_u16(records, 9);
    e.mem.set_u16(records + 0x40, 5);
    e.mem.set_u16(records + 0x42, 0x77);
    e.mem.set_u32(mapper + 0x18, records);
    e.mem.set_i32(mapper + 0x1c, 2);
    e.mem.set_u32(owner + 0x10, mapper);
    e.mem.set_u32(rig.this + 0x2a4, owner);
    e.mem.set_f64(WEIGHT_OFFSET, 0.25);
    e.mem.set_f32(0x0101_2068, 1.0);
    e.mem.set_f32(0x0126_7d90, 0.1);
    if !real_solver {
        e.register_double(FOOT_RECORD_INIT, |e, a| {
            for lane in 0..3 {
                e.mem.set_u16(a[0] + 4 + 2 * lane, 0xffff);
            }
            Ret::default()
        });
    }
    let cursor = e.mem.alloc(0x10);
    let (_, allocator) = install_router(e, log, cursor);
    let kept = Rc::clone(log);
    e.register_double(0x0900_a004, move |e, a| {
        kept.borrow_mut().push((0x0900_a004, a.to_vec()));
        Ret {
            eax: e.mem.alloc(0x100),
            ..Ret::default()
        }
    });
    let kept = Rc::clone(log);
    e.register_double(ARRAY_RESERVE, move |e, a| {
        kept.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
        let data = e.mem.alloc(a[2] * 0xd0);
        e.mem.set_u32(a[1], data);
        e.mem.set_u32(a[1] + 8, a[2]);
        Ret::default()
    });
    let seen = Words::default();
    let kept_words = Rc::clone(&seen);
    let kept = Rc::clone(log);
    if !real_solver {
        e.register_double(FOOT_ELEMENT_INIT, move |e, a| {
            kept.borrow_mut().push((FOOT_ELEMENT_INIT, a.to_vec()));
            let words = (0..30).map(|word| e.mem.u32(a[1] + 4 * word)).collect();
            kept_words.borrow_mut().push(words);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
    }
    let count = Rc::new(std::cell::Cell::new(0u32));
    let counted = Rc::clone(&count);
    let kept = Rc::clone(log);
    e.register_double(FIND_BONE_WITH_NAME, move |_, a| {
        kept.borrow_mut().push((FIND_BONE_WITH_NAME, a.to_vec()));
        counted.set(counted.get() + 1);
        let bone = match a[1] {
            _ if counted.get() > lookups => 0xffff,
            0xa0 => 3,
            0xb0 => 4,
            _ => 5,
        };
        Ret {
            eax: bone,
            ..Ret::default()
        }
    });
    recorder(e, log, ELEMENT_DESTRUCT, 0);
    (seen, allocator)
}

fn install_foot_solver(e: &mut Engine, rig: &IkRig, outputs: [f32; 2], rewrite: Option<[f32; 4]>) {
    let mut results = outputs.into_iter();
    let this = rig.this;
    e.register_double(FOOT_SOLVE, move |e, a| {
        let bone = u32::from(e.mem.u16(a[0] + 0x18));
        let _indices = (e.mem.u16(this + 0x23a), e.mem.u16(this + 0x238));
        let _inputs: [u32; 32] = std::array::from_fn(|word| e.mem.u32(a[1] + 4 * word as u32));
        let _object = floats(e, a[0] + 0x30, 4);
        let _target = floats(e, e.mem.u32(a[3] + 4) + 0x30 * bone, 4);
        e.mem
            .set_f32(a[2], results.next().expect("two foot solver outputs"));
        if let Some(lanes) = rewrite {
            let output = e.mem.u32(a[3] + 4);
            store4(e, output + 0x30 * bone, lanes);
        }
        Ret::default()
    });
}

fn install_heap(e: &mut Engine) {
    let allocator = object(e, &[(4, ALLOCATE_DOUBLE), (0x10, FREE_BYTES_DOUBLE)]);
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router + 0x10, allocator);
    e.register_double(BODY_MEMORY_ROUTER, move |_, _| ret(router));
    e.register_double(ALLOCATE_DOUBLE, |e, a| ret(e.mem.alloc(a[1])));
    e.register_double(FREE_BYTES_DOUBLE, |_, _| Ret::default());
}

fn install_memmove(e: &mut Engine) -> CallLog {
    let log = CallLog::default();
    let kept = Rc::clone(&log);
    e.register_double(MEMMOVE, move |e, a| {
        kept.borrow_mut().push((MEMMOVE, a.to_vec()));
        let data = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &data);
        Ret::default()
    });
    log
}

fn install_ni2hk(e: &mut Engine) {
    e.set_global(SCALE_FACTOR, 0.5f32);
    e.register_double(0x00a6_df40, |_, _| Ret::default());
    e.register_double(0x0056_11c0, |_, _| Ret::default());
}

fn install_node_doubles(e: &mut Engine) {
    e.register_double(IS_NODE_NONE, |_, _| ret(0));
    e.register_double(IS_NODE_SELF, |_, a| ret(a[0]));
    e.register_double(GET_RTTI_DOUBLE, |e, a| ret(e.mem.u32(a[0] + 0x20)));
    e.register_double(COPY_FROM_OBJECT, |e, a| {
        for word in 0..4 {
            let value = e.mem.u32(a[0] + 0x40 + 4 * word);
            e.mem.set_u32(a[1] + 4 * word, value);
        }
        ret(a[1])
    });
}

fn install_property(e: &mut Engine, property: bool, record: u32) {
    let property_object = object(e, &[(0x3c, 0x0900_003c)]);
    e.register_double(0x0900_003c, move |_, _| ret(record));
    e.register_double(WORLD_OBJECT_GET_PROPERTY, move |e, a| {
        e.mem
            .set_u32(a[0], if property { property_object } else { 0 });
        ret(a[0])
    });
}

fn install_reference_counting(e: &mut Engine) {
    e.register_double(BODY_INTERLOCKED_INCREMENT, |_, _| ret(2));
    e.register_double(BODY_INTERLOCKED_DECREMENT, |_, _| ret(1));
    e.register_double(ACTION_LIST_ADD_HEAD, |_, _| Ret::default());
}

fn install_remove_head(e: &mut Engine) {
    e.register_double(ACTION_LIST_REMOVE_HEAD, |e, a| {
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
}

fn install_router(e: &mut Engine, log: &CallLog, cursor: u32) -> (u32, u32) {
    let slots = [
        (4, 0x0900_a004),
        (8, ALLOCATOR_FREE_SIZED),
        (0xc, 0x0900_a00c),
        (0x10, ALLOCATOR_FREE),
    ];
    for (_, double) in slots {
        recorder(e, log, double, 0x2222_0000);
    }
    let allocator = object_with_vtable(e, &slots);
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router, cursor);
    e.mem.set_u32(router + 0x10, allocator);
    e.register_double(MEMORY_ROUTER, move |_, _| Ret {
        eax: router,
        ..Ret::default()
    });
    (router, allocator)
}

fn install_set_mul(e: &mut Engine) -> Mul {
    let seen = Mul::default();
    let kept = Rc::clone(&seen);
    e.register_double(QUATERNION_SET_MUL, move |e, a| {
        let bits = (0..4).map(|lane| e.mem.u32(a[1] + 4 * lane)).collect();
        kept.borrow_mut().push((a.to_vec(), bits));
        Ret::default()
    });
    seen
}

fn install_sqrt(e: &mut Engine, log: &CallLog) {
    let kept = Rc::clone(log);
    e.register_double(X87_SQRT, move |_, a| {
        kept.borrow_mut().push((X87_SQRT, a.to_vec()));
        st0(f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt())
    });
}

fn install_timer(e: &mut Engine, now: u64) {
    e.register_double(GET_TIMER, move |_, _| Ret {
        eax: now as u32,
        edx: (now >> 32) as u32,
        ..Ret::default()
    });
    e.register_double(FLOAT_TO_INT64, |_, a| {
        let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        Ret {
            eax: value as i64 as u32,
            edx: (value as i64 >> 32) as u32,
            ..Ret::default()
        }
    });
}

fn item_of(e: &mut Engine, rtti: u32) -> u32 {
    e.register_double(GET_RTTI_DOUBLE, |e, a| ret(e.mem.u32(a[0] + 0x20)));
    for double in [ITEM_ADD, ITEM_REMOVE, ITEM_DESTROY, ITEM_CLONE] {
        e.register_double(double, |_, _| Ret::default());
    }
    let item = object(
        e,
        &[
            (VSLOT_GET_RTTI, GET_RTTI_DOUBLE),
            (VSLOT_ADD, ITEM_ADD),
            (VSLOT_REMOVE, ITEM_REMOVE),
            (4, ITEM_DESTROY),
            (VSLOT_CREATE_CLONE, ITEM_CLONE),
        ],
    );
    e.mem.set_u32(item + 0x20, rtti);
    item
}

fn leaf_with_body(e: &mut Engine, rigid: u32) -> (u32, u32) {
    install_node_doubles(e);
    let collision = object(e, &[(VSLOT_GET_RTTI, GET_RTTI_DOUBLE)]);
    e.mem.set_u32(collision + 0x20, COLLISION_OBJECT_KEY);
    e.mem.set_u32(collision + 0x10, rigid);
    let node = object(e, &[(VSLOT_IS_NODE, IS_NODE_NONE)]);
    e.mem.set_u32(node + 0x1c, collision);
    (node, collision)
}

fn line_object(e: &mut Engine, geometry: bool) -> u32 {
    let line = e.mem.alloc(0x100);
    let data = e.mem.alloc(0x20);
    e.mem.set_u32(line + 0x20, data);
    if geometry {
        let block = e.mem.alloc(0x40);
        let vertices = e.mem.alloc(0x20);
        let colors = e.mem.alloc(0x20);
        e.mem.set_u32(block + 0x20, vertices);
        e.mem.set_u32(block + 0x28, colors);
        e.mem.set_u32(line + 0xb8, block);
    }
    line
}

fn look_at_update_calls(seen: &LookAtUpdateSeen, address: u32) -> Vec<Vec<u32>> {
    seen.borrow()
        .iter()
        .filter(|(a, _)| *a == address)
        .map(|(_, words)| words.clone())
        .collect()
}

fn look_at_update_scene(e: &mut Engine, index: u32, inverse_point: [f32; 4]) -> LookAtUpdateScene {
    e.map(0x0100_0000, 0x0030_0000);
    e.set_global(VECTOR_FILL, 0.0f32);
    e.set_global(ROOT_THREE, 3.0f32);
    e.set_global(ROOT_HALF, 0.5f32);
    e.set_global(QUATERNION_TOLERANCE, 0.001f32);
    e.set_global(LOOK_AT_ANGLE_LIMIT, 10.0f32);
    e.set_global(DEGREES_TO_RADIANS, 0.017453292519943295f64);
    for lane in 0..4 {
        e.mem.set_f32(NEG_HALF_LANES + 4 * lane, -0.5);
        e.mem.set_f32(ONE_LANES + 4 * lane, 1.0);
        e.mem.set_u32(QUATERNION_ABS_MASK + 4 * lane, 0x7fff_ffff);
    }
    fill(e, SIGN_LANES, [0x8000_0000; 4]);
    fill(
        e,
        SIGN_XYZ_LANES,
        [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
    );
    fill(e, MASK_XYZ_LANES, [u32::MAX, u32::MAX, u32::MAX, 0]);
    store4(e, LOOK_AT_REFERENCE, [0.0, 0.0, 0.0, 1.0]);
    store4(e, UNIT_QUATERNION, [0.0, 0.0, 0.0, 1.0]);
    let seen: LookAtUpdateSeen = Rc::new(RefCell::new(Vec::new()));
    let this = e.mem.alloc(0x400);
    let entry = this + index * 0x50;
    let block = this + (index * 5 + 0xf) * 0x10;
    let pose = e.mem.alloc(0x40);
    let skeleton = e.mem.alloc(0x40);
    let parents = e.mem.alloc(0x10);
    let outputs = e.mem.alloc(0x30 * 4);
    let locals = e.mem.alloc(0x30 * 4);
    let flags = e.mem.alloc(0x20);
    e.mem.set_u32(pose, skeleton);
    e.mem.set_u32(pose + 4, outputs);
    e.mem.set_u32(pose + 0x10, locals);
    e.mem.set_u32(pose + 0x1c, flags);
    e.mem.set_u32(skeleton + 0xc, parents);
    e.mem.set_u32(skeleton + 0x1c, 3);
    e.mem.set_u16(parents, 0xffff);
    e.mem.set_u16(parents + 2, 0);
    e.mem.set_u16(parents + 4, 1);
    for bone in 0..3 {
        store4(e, outputs + 0x30 * bone + 0x10, [0.0, 0.0, 0.0, 1.0]);
        store4(e, outputs + 0x30 * bone + 0x20, [1.0; 4]);
    }
    e.mem.set_u32(block, pose);
    e.mem.set_u16(entry + 0xf4, 1);
    e.mem.set_u16(entry + 0xf6, 0);
    store4(e, entry + 0x100, [0.0, 1.0, 0.0, 0.0]);
    store4(e, entry + 0x120, [0.0, 0.0, 0.0, 1.0]);
    let vector = e.mem.alloc(0x10);
    let solved = Rc::new(Cell::new(1u8));
    let scribble = Rc::new(Cell::new(false));
    let check = Rc::new(Cell::new(1u8));
    let angle = Rc::new(Cell::new(0.0f64));
    let log = Rc::clone(&seen);
    e.register_double(TRANSFORM_POINT_INVERSE, move |e, a| {
        log.borrow_mut().push((TRANSFORM_POINT_INVERSE, a.to_vec()));
        store4(e, a[0], inverse_point);
        Ret::default()
    });
    let log = Rc::clone(&seen);
    e.register_double(POSE_BONE_TRANSFORM, move |_, a| {
        log.borrow_mut().push((POSE_BONE_TRANSFORM, a.to_vec()));
        vector.into_ret()
    });
    let log = Rc::clone(&seen);
    e.register_double(LOOK_AT_ACCESS_MODEL_SPACE, move |_, a| {
        log.borrow_mut()
            .push((LOOK_AT_ACCESS_MODEL_SPACE, a.to_vec()));
        BONE_INFO.into_ret()
    });
    let log = Rc::clone(&seen);
    let (answer, damage) = (Rc::clone(&solved), Rc::clone(&scribble));
    e.register_double(LOOK_AT_SOLVE, move |e, a| {
        let mut words = a.to_vec();
        words.extend((0..13).map(|word| e.mem.u32(a[1] + 4 * word)));
        words.extend((0..4).map(|word| e.mem.u32(a[2] + 4 * word)));
        log.borrow_mut().push((LOOK_AT_SOLVE, words));
        e.mem.set_u8(a[0], answer.get());
        if damage.get() {
            e.mem.set_u32(outputs + 0x30, 0xdead);
        }
        a[0].into_ret()
    });
    let log = Rc::clone(&seen);
    let verdict = Rc::clone(&check);
    e.register_double(QUATERNION_CHECK, move |e, a| {
        log.borrow_mut().push((QUATERNION_CHECK, a.to_vec()));
        e.mem.set_u8(a[1], verdict.get());
        a[1].into_ret()
    });
    let log = Rc::clone(&seen);
    let turned = Rc::clone(&angle);
    e.register_double(0x00c7_55e0, move |e, a| {
        let mut words = a.to_vec();
        words.extend((0..4).map(|word| e.mem.u32(a[2] + 4 * word)));
        log.borrow_mut().push((0x00c7_55e0, words));
        Ret {
            st0: turned.get(),
            ..Ret::default()
        }
    });
    LookAtUpdateScene {
        seen,
        this,
        pose,
        outputs,
        locals,
        flags,
        solved,
        scribble,
        check,
        angle,
        vector,
    }
}

fn mapper_setup(e: &mut Engine, log: &CallLog, counts: [i32; 2]) -> Mappers {
    let this = e.mem.alloc(0x300);
    let list = e.mem.alloc(0x40);
    let table = e.mem.alloc(0x10);
    for slot in 0..4 {
        e.mem.set_i32(table + 4 * slot, -1);
    }
    let entries = e.mem.alloc(0x10);
    e.mem.set_u32(list + 0x20, table);
    e.mem.set_u32(list + 8, entries);
    e.mem.set_u32(this + 0x48, list);
    let skeletons = [e.mem.alloc(0x40), e.mem.alloc(0x40)];
    let bones = [e.mem.alloc(0x40), e.mem.alloc(0x40)];
    for (skeleton, bone) in skeletons.iter().zip(bones) {
        e.mem.set_u32(skeleton + 0x18, bone);
    }
    e.mem.set_u8(bones[1] + 2 * 8 + 4, 1);
    let owner = e.mem.alloc(0x40);
    let mut records = [0; 2];
    for (index, count) in counts.into_iter().enumerate() {
        let mapper = e.mem.alloc(0x40);
        e.mem.set_u32(mapper + 0x10, skeletons[0]);
        e.mem.set_u32(mapper + 0x14, skeletons[1]);
        records[index] = e.mem.alloc(0x40);
        e.mem.set_i16(records[index], 1);
        e.mem.set_i16(records[index] + 2, 2);
        put_floats(e, records[index] + 0x10, &[0.3, 0.4, 0.0, 0.0]);
        e.mem.set_u32(mapper + 0x18, records[index]);
        e.mem.set_i32(mapper + 0x1c, count);
        e.mem.set_u32(owner + 0x10 + 4 * index as u32, mapper);
    }
    e.mem.set_u32(this + 0x2a4, owner);
    e.mem.set_f32(0x0101_3ea4, 0.01);
    let logger = object_with_vtable(e, &[(0xc, 0x0900_000c)]);
    e.mem.set_u32(0x0126_8360, logger);
    for double in [0x0900_000c, 0x00cb_1600, 0x00cc_00e0] {
        recorder(e, log, double, 0);
    }
    for double in [0x00cc_01c0, 0x00cc_05a0, 0x00cc_0320] {
        recorder(e, log, double, 0x77);
    }
    recorder(e, log, 0x0065_3290, 0x55);
    Mappers {
        this,
        records,
        table,
        entries,
    }
}

fn motor_setup(e: &mut Engine, log: &CallLog, kinds: &[u32]) -> (u32, Vec<u32>, Vec<u32>) {
    let controller = e.mem.alloc(0x40);
    let motors = e.mem.alloc(0x40);
    let table = e.mem.alloc(0x40);
    let array = e.mem.alloc(0x200);
    e.mem.set_u32(controller + 0x2c, motors);
    e.mem.set_i32(motors + 0x1c, kinds.len() as i32);
    e.mem.set_u32(controller + 0x20, table);
    e.mem.set_u32(controller + 0x14, array);
    let mut entries = Vec::new();
    let mut datas = Vec::new();
    for (index, kind) in kinds.iter().enumerate() {
        let double = 0x0900_1000 + index as u32;
        recorder(e, log, double, *kind);
        let data = object_with_vtable(e, &[(0x20, double)]);
        let entry = e.mem.alloc(0x20);
        e.mem.set_u32(entry + 0xc, data);
        e.mem.set_u32(array + 4 * index as u32, entry);
        e.mem.set_i32(table + 4 * index as u32, index as i32 + 1);
        entries.push(entry);
        datas.push(data);
    }
    (controller, entries, datas)
}

fn node_with_children(e: &mut Engine, children: &[u32]) -> u32 {
    install_node_doubles(e);
    let node = object(e, &[(VSLOT_IS_NODE, IS_NODE_SELF)]);
    let array = e.mem.alloc(4 * children.len() as u32 + 4);
    for (index, child) in children.iter().enumerate() {
        e.mem.set_u32(array + 4 * index as u32, *child);
    }
    e.mem.set_u32(node + 0xa0, array);
    e.mem.set_u16(node + 0xa6, children.len() as u16);
    node
}

fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let table = e.mem.alloc(0x100);
    for (offset, target) in slots {
        e.mem.set_u32(table + offset, *target);
    }
    let object = e.mem.alloc(0x400);
    e.mem.set_u32(object, table);
    object
}

fn object_with_vtable(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x100);
    for (slot, function) in slots {
        e.mem.set_u32(vtable + slot, *function);
    }
    let object = e.mem.alloc(0x400);
    e.mem.set_u32(object, vtable);
    object
}

fn other(e: &mut Engine) -> u32 {
    let rtti = e.mem.alloc(8);
    item_of(e, rtti)
}

fn pose_controller(e: &mut Engine, pose: u32, bodies: &[u32], world_scale: f32) -> u32 {
    let this = e.mem.alloc(0x300);
    let world = e.mem.alloc(0x100);
    e.mem.set_f32(world + 0x98, world_scale);
    e.mem.set_u32(this + 0x58, world);
    let source = e.mem.alloc(0x40);
    e.mem.set_u32(source + 0x1c, bodies.len() as u32);
    let owner = e.mem.alloc(0x40);
    e.mem.set_u32(owner + 0xc, source);
    e.mem.set_u32(this + 0x2a4, owner);
    let table = e.mem.alloc(4 * bodies.len() as u32);
    for (index, body) in bodies.iter().enumerate() {
        e.mem.set_u32(table + 4 * index as u32, *body);
    }
    e.mem.set_u32(this + 0xa4, table);
    e.mem.set_u32(this + 0x88, pose);
    this
}

fn pose_matching_setup(e: &mut Engine, log: &CallLog) -> (u32, u32, u32, Words) {
    let this = e.mem.alloc(0x300);
    e.mem.set_u8(this + 0x42, 1);
    let skeleton = e.mem.alloc(0x40);
    e.mem.set_u32(skeleton + 0x1c, 2);
    e.mem.set_u32(skeleton + 0xc, 0x5555);
    let owner = e.mem.alloc(0x40);
    e.mem.set_u32(owner + 8, skeleton);
    e.mem.set_u32(this + 0x2a4, owner);
    e.mem.set_u32(this + 0x24c, 0x7000);
    recorder(e, log, STRING_COPY, 0x6100);
    recorder(e, log, INTERLOCKED_DECREMENT, 0);
    let kept = Rc::clone(log);
    e.register_double(FIND_BONE_WITH_NAME, move |_, a| {
        kept.borrow_mut().push((FIND_BONE_WITH_NAME, a.to_vec()));
        let bone = match a[1] {
            NAME_NON_ACCUM => 3,
            NAME_HEAD => 5,
            _ => 0xffff,
        };
        Ret {
            eax: 0x1234_0000 | bone,
            ..Ret::default()
        }
    });
    let candidates = e.mem.alloc(0x40);
    let items = e.mem.alloc(0x10);
    for index in 0..2u32 {
        let item = e.mem.alloc(0x20);
        let poses = e.mem.alloc(0x60);
        for word in 0..24 {
            e.mem.set_u32(poses + 4 * word, 0x1000 * (index + 1) + word);
        }
        e.mem.set_u32(item + 4, poses);
        e.mem.set_u32(items + 4 * index, item);
    }
    e.mem.set_u32(candidates + 0x10, 2);
    e.mem.set_u32(candidates + 0x14, items);
    e.register_double(POSE_LOADER_LOAD, move |e, a| {
        e.mem.set_u32(a[2], candidates);
        Ret::default()
    });
    let kept = Rc::clone(log);
    e.register_double(POSE_MATCHING_NEW, move |e, a| {
        let mut seen = a.to_vec();
        seen.extend((0..4).map(|i| e.mem.u32(a[4] + 4 * i)));
        kept.borrow_mut().push((POSE_MATCHING_NEW, seen));
        Ret {
            eax: 0x3333_0000,
            ..Ret::default()
        }
    });
    let snapshots = Rc::new(RefCell::new(Vec::new()));
    let kept = Rc::clone(&snapshots);
    e.register_double(LOCAL_TO_MODEL_POSE, move |e, a| {
        kept.borrow_mut()
            .push((0..24).map(|i| e.mem.u32(a[2] + 4 * i)).collect());
        Ret::default()
    });
    recorder(e, log, ADD_CANDIDATE_POSE, 0);
    recorder(e, log, POSE_FINISH, 1);
    (this, skeleton, candidates, snapshots)
}

fn pose_setup(e: &mut Engine, parents: &[i16], flags: &[u32]) -> u32 {
    let bones = parents.len() as u32;
    let pose = e.mem.alloc(0x40);
    let skeleton = e.mem.alloc(0x40);
    let parent_array = e.mem.alloc(2 * bones);
    let flag_array = e.mem.alloc(4 * bones);
    let output = e.mem.alloc(0x30 * bones);
    let local = e.mem.alloc(0x30 * bones);
    for (index, parent) in parents.iter().enumerate() {
        let index = index as u32;
        e.mem.set_i16(parent_array + 2 * index, *parent);
        e.mem.set_u32(flag_array + 4 * index, flags[index as usize]);
        for array in [output, local] {
            put_floats(e, array + 0x30 * index + 0x10, &[0.0, 0.0, 0.0, 1.0]);
        }
    }
    e.mem.set_u32(skeleton + 0xc, parent_array);
    e.mem.set_u32(skeleton + 0x1c, bones);
    e.mem.set_u32(pose, skeleton);
    e.mem.set_u32(pose + 4, output);
    e.mem.set_u32(pose + 0x10, local);
    e.mem.set_u32(pose + 0x1c, flag_array);
    e.mem.set_u8(pose + 0x28, 1);
    pose
}

fn powered_setup(e: &mut Engine, log: &CallLog, kind: u32) -> (u32, u32) {
    recorder(e, log, 0x0900_0020, kind);
    let data = object_with_vtable(e, &[(0x20, 0x0900_0020)]);
    let entry = e.mem.alloc(0x20);
    e.mem.set_u32(entry + 0xc, data);
    let array = e.mem.alloc(0x10);
    e.mem.set_u32(array, entry);
    let list = e.mem.alloc(0x40);
    e.mem.set_u32(list + 0x14, array);
    e.mem.set_i32(list + 0x18, 1);
    let this = e.mem.alloc(0x300);
    e.mem.set_u32(this + 0x48, list);
    (this, data)
}

fn pulled(e: &mut Engine, inverse_point: [f32; 4]) -> LookAtUpdateScene {
    let s = look_at_update_scene(e, 1, inverse_point);
    e.mem.set_u8(s.this + 0x190, 1);
    e.mem.set_u32(s.this + 0xf0, 0x7777);
    store4(e, s.this + 0x150, [1.0, 0.0, 0.0, 0.0]);
    store4(e, s.vector, [0.0, 0.0, 1.0, 0.0]);
    store4(e, s.locals + 0x30, [0.0; 4]);
    s
}

fn push_into_array(e: &mut Engine, strings: u32, handle: u32) {
    let size = u32::from(e.mem.u16(strings + 0xa));
    let base = e.mem.u32(strings + 4);
    e.mem.set_u32(base + 4 * size, handle);
    e.mem.set_u16(strings + 0xa, (size + 1) as u16);
}

fn put_floats(e: &mut Engine, address: u32, values: &[f32]) {
    for (index, value) in values.iter().enumerate() {
        e.mem.set_f32(address + 4 * index as u32, *value);
    }
}

fn quaternion_limit_engine(e: &mut Engine) {
    e.map(0x0100_0000, 0x0030_0000);
    e.set_global(ARC_COSINE_ONE, 1.0f32);
    e.set_global(ARC_COSINE_PI, std::f32::consts::PI);
    e.set_global(QUATERNION_TOLERANCE, 0.001f32);
    e.set_global(ROOT_THREE, 3.0f32);
    e.set_global(ROOT_HALF, 0.5f32);
    e.set_global(VECTOR_FILL, 0.0f32);
    e.set_global(DEGREES_TO_RADIANS, 0.017453292519943295f64);
    e.set_global(ANGLE_LIMIT_SOFT, 10.0f32);
    e.set_global(ANGLE_LIMIT_HARD, 90.0f32);
    for lane in 0..4 {
        e.mem.set_u32(QUATERNION_ABS_MASK + 4 * lane, 0x7fff_ffff);
        e.mem.set_u32(SIGN_LANES + 4 * lane, 0x8000_0000);
    }
    for (lane, value) in [0.0f32, 0.0, 0.0, 1.0].into_iter().enumerate() {
        e.mem.set_f32(0x010c_71b0 + 4 * lane as u32, value);
    }
    e.register_double(CRT_ARC_COSINE, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).acos(),
        ..Ret::default()
    });
}

fn quiet_lock(e: &mut Engine) {
    e.register_double(BODY_EMPTY_LOCK, |_, _| Ret::default());
}

fn recorder(e: &mut Engine, log: &CallLog, address: u32, eax: u32) {
    let kept = Rc::clone(log);
    e.register_double(address, move |_, a| {
        kept.borrow_mut().push((address, a.to_vec()));
        Ret {
            eax,
            ..Ret::default()
        }
    });
}

fn ret(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn skeleton_fixture(e: &mut Engine, log: &CallLog) -> SkeletonRig {
    install_ni2hk(e);
    let (map, _) = hash_map(e);
    let map_vtable = e.mem.u32(map);
    for slot in (0..0x40).step_by(4) {
        let function = e.mem.u32(map_vtable + slot);
        e.mem.set_u32(NODE_MAP_VTABLE + slot, function);
    }
    e.mem.set_u32(BONE_ARRAY_FREE_SLOT, RECORDS_FREE_DOUBLE);
    recorder(e, log, RECORDS_FREE_DOUBLE, 0);
    let raws = Rc::new(RefCell::new(Vec::new()));
    let kept = Rc::clone(&raws);
    e.register_double(MEMORY_ALLOCATE, move |e, _| {
        let raw = ((e.mem.alloc(0x90) + 0xf) & !0xf) + 3;
        kept.borrow_mut().push(raw);
        Ret {
            eax: raw,
            ..Ret::default()
        }
    });
    recorder(e, log, MEMORY_DEALLOCATE, 0);
    e.register_double(ARRAY_APPEND, |e, a| {
        if e.mem.u32(a[0] + 4) == 0 {
            let data = e.mem.alloc(0x40);
            e.mem.set_u32(a[0] + 4, data);
        }
        let count = e.mem.u32(a[0] + 8);
        e.mem.set_u32(a[0] + 8, count + 1);
        Ret {
            eax: count,
            ..Ret::default()
        }
    });
    e.register_double(NODE_ARRAY_APPEND, |_, _| Ret::default());
    e.register_double(MAP_LOOKUP, |_, _| Ret::default());
    let kept = Rc::clone(log);
    e.register_double(ARRAY_ALLOCATE, move |e, a| {
        let table = e.mem.alloc(a[0]);
        kept.borrow_mut().push((ARRAY_ALLOCATE, vec![a[0], table]));
        Ret {
            eax: table,
            ..Ret::default()
        }
    });
    for address in [
        CRT_MEMSET,
        ARRAY_FREE,
        MAP_CLEAR,
        SET_TO_REFERENCE_POSE,
        HK_STRING_CONSTRUCT,
        HK_STRING_DESTRUCT,
        HK_STRING_ASSIGN,
    ] {
        recorder(e, log, address, 0);
    }
    e.register_double(STRING_DUPLICATE, |_, a| Ret {
        eax: a[0] + 0x1000,
        ..Ret::default()
    });
    let cursor = e.mem.alloc(0x10);
    let (_, _allocator) = install_router(e, log, cursor);
    let kept = Rc::clone(log);
    e.register_double(0x0900_a004, move |e, a| {
        kept.borrow_mut().push((0x0900_a004, a.to_vec()));
        Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        }
    });
    let kept = Rc::clone(log);
    e.register_double(ARRAY_RESERVE, move |e, a| {
        kept.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
        let data = e.mem.alloc(a[2] * a[3]);
        e.mem.set_u32(a[1], data);
        e.mem.set_u32(a[1] + 8, a[2]);
        Ret::default()
    });
    recorder(e, log, 0x0900_e00c, 0);
    let node = object_with_vtable(e, &[(0xc, 0x0900_e00c)]);
    e.mem.set_u32(node + 8, 0x77);
    e.mem.set_u32(node + 0x18, 9);
    put_floats(e, node + 0x58, &[2.0, 4.0, 6.0]);
    let collision = e.mem.alloc(0x20);
    e.mem.set_u32(collision + 8, node);
    e.register_double(FIND_NEXT_COLLISION_OBJECT, move |_, a| Ret {
        eax: if a[0] == 0x5000 { collision } else { 0 },
        ..Ret::default()
    });
    let this = e.mem.alloc(0x300);
    e.mem.set_u32(this + 0x58, 0x5000);
    let node_data = e.mem.alloc(0x40);
    e.mem.set_u32(this + 0xa4, node_data);
    let mapper = e.mem.alloc(0x40);
    e.mem.set_u32(this + 0x2a4, mapper);
    SkeletonRig { this, mapper }
}

fn rigid_body(e: &mut Engine, slots: &[(u32, u32)]) -> (Ptr<BhkRigidBody>, u32) {
    let body = Ptr::new(object(e, slots));
    let hk = e.mem.alloc(0x400);
    e.set(body, BhkRigidBody::phkObject, Ptr::new(hk));
    (body, hk)
}

fn rigid_body_setup(e: &mut Engine, log: &CallLog, mode: u32) -> (u32, u32, u32, u32, u32) {
    let this = e.mem.alloc(0x300);
    let list = e.mem.alloc(0x40);
    let skeleton = e.mem.alloc(0x40);
    let local = e.mem.alloc(0x80);
    e.mem.set_u32(skeleton + 0x1c, 2);
    e.mem.set_u32(skeleton + 0xc, 0x5555);
    e.mem.set_u32(skeleton + 0x24, local);
    e.mem.set_u32(list + 0x2c, skeleton);
    let bodies = e.mem.alloc(0x10);
    let body = e.mem.alloc(0x200);
    e.mem.set_u32(bodies, body);
    e.mem.set_u32(list + 8, bodies);
    let slots = e.mem.alloc(0x10);
    e.mem.set_i32(slots, 0);
    e.mem.set_i32(slots + 4, -1);
    e.mem.set_u32(list + 0x20, slots);
    e.mem.set_u32(this + 0x48, list);
    e.mem.set_u32(this + 0xc, mode);
    e.mem.set_u32(this + 0x4c, 0xc0de);
    e.mem.set_u32(this + 0x88, 0xa5a5);
    let owner = e.mem.alloc(0x40);
    e.mem.set_u32(owner + 0x10, 0x3a3a);
    e.mem.set_u32(this + 0x2a4, owner);
    let cursor = e.mem.alloc(0x400);
    let (router, _) = install_router(e, log, cursor);
    let cell = e.mem.alloc(0x10);
    e.mem.set_u32(cell, 0x7777);
    recorder(e, log, GET_SYNCED_POSE_MODEL_SPACE, cell);
    for double in [
        LOCAL_TO_MODEL_POSE,
        MAP_POSE,
        MODEL_TO_LOCAL_POSE,
        RIGID_BODY_DRIVE_TO_POSE,
        APPLY_MODEL_POSE,
        RIGID_BODY_REINITIALIZE,
    ] {
        recorder(e, log, double, 0);
    }
    let source = e.mem.alloc(0x80);
    (this, list, cursor, router, source)
}

fn scene(e: &mut Engine, inverse_point: [f32; 4]) -> Scene {
    e.map(0x0100_0000, 0x0030_0000);
    e.set_global(ROOT_THREE, 3.0f32);
    e.set_global(ROOT_HALF, 0.5f32);
    e.set_global(VECTOR_FILL, 0.0f32);
    e.set_global(TARGET_CLAMP_DISTANCE, 10.0f32);
    e.set_global(TARGET_OFFSET_POSITIVE, 0.5f32);
    e.set_global(TARGET_OFFSET_NEGATIVE, -0.25f32);
    for lane in 0..4 {
        e.mem.set_f32(NEG_HALF_LANES + 4 * lane, -0.5);
    }
    let seen: AdjustTargetSeen = Rc::new(RefCell::new(Vec::new()));
    let this = e.mem.alloc(0x400);
    let pose = e.mem.alloc(0x40);
    let transforms = e.mem.alloc(0x100);
    let flags = e.mem.alloc(0x20);
    e.mem.set_u32(pose + 0x10, transforms);
    e.mem.set_u32(pose + 0x1c, flags);
    e.mem.set_u32(this + 0x88, pose);
    e.mem.set_u16(this + 0x144, 1);
    let bone_transform = transforms + 0x30;
    store4(e, bone_transform + 0x10, [0.0, 0.0, 0.0, 1.0]);
    store4(e, this + 0x20, [0.0, 0.0, 0.0, 1.0]);

    let log = Rc::clone(&seen);
    e.register_double(TRANSFORM_POINT_INVERSE, move |e, a| {
        log.borrow_mut().push((TRANSFORM_POINT_INVERSE, a.to_vec()));
        store4(e, a[0], inverse_point);
        Ret::default()
    });

    let log = Rc::clone(&seen);
    e.register_double(TRANSFORM_POINT, move |e, a| {
        log.borrow_mut().push((TRANSFORM_POINT, a.to_vec()));
        let lanes = load4(e, a[2]);
        store4(e, a[0], lanes);
        Ret::default()
    });
    Scene { seen, this }
}

fn set_entry(e: &mut Engine, entry: u32, target: u32, blend: f32, weight: f32, flags: [u8; 2]) {
    e.mem.set_u32(entry, target);
    e.mem.set_f32(entry + 4, blend);
    e.mem.set_f32(entry + 8, weight);
    e.mem.set_u8(entry + 0xc, flags[0]);
    e.mem.set_u8(entry + 0xd, flags[1]);
}

fn set_items(e: &mut Engine, body: Ptr<BhkRigidBody>, items: &[u32]) {
    let mut node = body.at(BhkRigidBody::ActionConstraint);
    for (index, item) in items.iter().enumerate() {
        e.set(node, BSSimpleList::m_item, *item);
        if index + 1 < items.len() {
            let next = e.new_object::<BSSimpleList>();
            e.set(node, BSSimpleList::m_pkNext, next.addr());
            node = next;
        }
    }
}

fn set_pose_constants(e: &mut Engine) {
    put_floats(e, NEG_HALF_LANES, &[-0.5; 4]);
    put_floats(e, ONE_LANES, &[1.0; 4]);
    for lane in 0..4 {
        e.mem.set_u32(SIGN_LANES + 4 * lane, 0x8000_0000);
    }
    for lane in 0..3 {
        e.mem.set_u32(SIGN_XYZ_LANES + 4 * lane, 0x8000_0000);
        e.mem.set_u32(MASK_XYZ_LANES + 4 * lane, 0xffff_ffff);
    }
}

fn set_vector(e: &mut Engine, address: u32, vector: [f32; 4]) {
    for (lane, value) in vector.into_iter().enumerate() {
        e.mem.set_f32(address + 4 * lane as u32, value);
    }
}

fn settings_pair(e: &mut Engine) -> (u32, u32) {
    let (a, b) = (e.mem.alloc(0x50), e.mem.alloc(0x50));
    for record in [a, b] {
        let entries = e.mem.alloc(8);
        e.mem.set_u16(entries, 5);
        e.mem.set_u16(entries + 2, 6);
        e.mem.set_u32(record + 0x44, entries);
        e.mem.set_u32(record + 0x48, 2);
        e.mem.set_u8(record, 7);
        for index in 1..=12u32 {
            e.mem.set_f32(record + 4 * index, index as f32);
        }
        e.mem.set_u32(record + 0x38, 0x38);
        e.mem.set_u32(record + 0x3c, 0x3c);
        e.mem.set_f32(record + 0x34, 52.0);
    }
    (a, b)
}

fn settings_setup(e: &mut Engine) -> (u32, u32, u32) {
    e.set_global(0x0102_90d0, 2.0f64);
    e.set_global(0x0101_ffa0, 3.0f64);
    e.set_global(0x0101_2060, 0.5f64);
    e.set_global(0x0102_90b0, 10.0f64);
    e.set_global(0x0109_9378, 4294967296.0f32);
    let this = e.mem.alloc(0x300);
    let owner = e.mem.alloc(0x40);
    let settings = e.mem.alloc(0x60);
    let target = e.mem.alloc(0x40);
    let holder = e.mem.alloc(0x10);
    e.mem.set_u32(this + 0x2a4, owner);
    e.mem.set_u32(owner + 0x18, settings);
    e.mem.set_u32(this + 0x4c, holder);
    e.mem.set_u32(holder, target);
    put_floats(e, settings + 0xc, &[2.0, 1.5]);
    e.mem.set_f32(settings + 0x18, 4.0);
    e.mem.set_u32(settings + 0x38, 7);
    e.mem.set_u32(settings + 0x3c, 0xffff_fff0);
    (this, settings, target)
}

fn st0(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

fn turning(e: &mut Engine, index: u32) -> (Seen, u32, u32) {
    quaternion_limit_engine(e);
    let seen: Seen = Rc::new(RefCell::new(Vec::new()));
    let this = e.mem.alloc(0x400);
    let entry = this + index * 0x50;
    store4(e, entry + 0x120, [0.0, 0.0, 0.0, 1.0]);
    e.mem.set_u32(entry + 0xf0, BONE_OBJECT);
    e.mem.set_u16(entry + 0xf4, 0xfffe);
    let transform = e.mem.alloc(0x40);
    let log = Rc::clone(&seen);
    e.register_double(POSE_BONE_TRANSFORM, move |_, a| {
        log.borrow_mut().push((POSE_BONE_TRANSFORM, a.to_vec()));
        transform.into_ret()
    });
    for address in [SET_AXIS_ANGLE, NORMALISE_VECTOR] {
        let log = Rc::clone(&seen);
        e.register_double(address, move |e, a| {
            let mut words = a.to_vec();
            words.extend((0..4).map(|lane| {
                e.mem
                    .u32(a[1 - (address == NORMALISE_VECTOR) as usize] + 4 * lane)
            }));
            log.borrow_mut().push((address, words));
            Ret::default()
        });
    }

    let log = Rc::clone(&seen);
    e.register_double(QUATERNION_SET_MUL, move |e, a| {
        log.borrow_mut().push((QUATERNION_SET_MUL, a.to_vec()));
        let lanes = load4(e, a[1]);
        store4(e, a[0], lanes);
        Ret::default()
    });
    (seen, this, transform)
}

fn vec4(e: &mut Engine, lanes: [f32; 4]) -> u32 {
    let address = e.mem.alloc(0x10);
    store4(e, address, lanes);
    address
}

fn vector(e: &Engine, address: u32) -> [f32; 4] {
    [0, 4, 8, 12].map(|lane| e.mem.f32(address + lane))
}

fn weighted_body(e: &mut Engine, mass: f32, centre: [f32; 4]) -> u32 {
    install_node_doubles(e);
    e.register_double(GET_DYNAMIC_MASS, |e, a| float_ret(e.mem.f32(a[0] + 0x20)));
    let body = object(e, &[(0xf0, COPY_FROM_OBJECT)]);
    e.mem.set_f32(body + 0x20, mass);
    set_vector(e, body + 0x40, centre);
    body
}

fn world_setup(e: &mut Engine, log: &CallLog, holder_set: bool) -> (u32, [u32; 2]) {
    recorder(e, log, 0x00c6_b320, 0);
    recorder(e, log, 0x00c6_8d50, 0);
    let this = e.mem.alloc(0x300);
    let list = e.mem.alloc(0x40);
    let array = e.mem.alloc(0x10);
    let entries = [e.mem.alloc(0x20), e.mem.alloc(0x20)];
    e.mem.set_u32(array, entries[0]);
    e.mem.set_u32(array + 4, entries[1]);
    if holder_set {
        e.mem.set_u32(entries[0] + 8, 0x4000);
    }
    e.mem.set_u32(list + 0x14, array);
    e.mem.set_i32(list + 0x18, 2);
    let worlds = e.mem.alloc(0x10);
    let world = e.mem.alloc(0x20);
    let world_object = e.mem.alloc(0x400);
    e.mem.set_u32(world_object + 0x350, 0x9999);
    e.mem.set_u32(world + 8, world_object);
    e.mem.set_u32(worlds, world);
    e.mem.set_u32(list + 8, worlds);
    e.mem.set_u32(this + 0x48, list);
    (this, entries)
}

fn prepare_the_solver_gets_the_axis_the_target_and_the_bone_info(e: &mut Engine) -> Vec<u32> {
    let s = look_at_update_scene(e, 0, [1.0, 2.0, 3.0, 0.0]);
    let transform = e.mem.alloc(0x30);
    args![s.this, 0u32, transform].to_vec()
}

fn prepare_the_solver_gets_the_reference_direction_and_the_largest_angle(
    e: &mut Engine,
) -> Vec<u32> {
    let s = look_at_update_scene(e, 0, [1.0, 2.0, 3.0, 0.0]);
    let entry = s.this;
    e.mem.set_f32(entry + 0xf8, 1.25);
    store4(e, entry + 0x110, [2.0, 0.0, 0.0, 0.0]);

    let half_root = std::f32::consts::FRAC_1_SQRT_2;
    store4(e, s.locals + 0x10, [0.0, 0.0, half_root, half_root]);
    let transform = e.mem.alloc(0x30);
    args![s.this, 0u32, transform].to_vec()
}

fn prepare_the_solver_answer_is_kept(e: &mut Engine) -> Vec<u32> {
    let s = look_at_update_scene(e, 0, [1.0, 2.0, 3.0, 0.0]);
    let transform = e.mem.alloc(0x30);
    s.solved.set(0);
    args![s.this, 0u32, transform].to_vec()
}

fn prepare_the_quaternion_is_replaced_only_when_it_is_close_to_the_reference(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let s = look_at_update_scene(e, 0, [0.0; 4]);
    store4(e, s.outputs + 0x30 + 0x10, [0.1, 0.2, 0.3, 0.9]);
    store4(e, s.this + 0x120, [0.0, 0.0, 0.0005, 1.0]);
    if stage == 0 {
        return args![s.this, 0u32, 0u32].to_vec();
    }

    e.call(0x00c7_8610, &args![s.this, 0u32, 0u32]);

    store4(e, s.this + 0x120, [0.0, 0.0, 0.5, 1.0]);
    args![s.this, 0u32, 0u32].to_vec()
}

fn prepare_the_bone_angle_is_asked_for_once_the_record_has_been_used(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let s = look_at_update_scene(e, 0, [0.0; 4]);
    store4(e, s.outputs + 0x30 + 0x10, [0.1, 0.2, 0.3, 0.9]);
    if stage == 0 {
        return args![s.this, 0u32, 0u32].to_vec();
    }

    e.call(0x00c7_8610, &args![s.this, 0u32, 0u32]);

    args![s.this, 0u32, 0u32].to_vec()
}

fn prepare_a_small_angle_resets_the_quaternion_and_clears_the_bytes(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let s = look_at_update_scene(e, 0, [0.0; 4]);
    e.mem.set_u8(s.this + 0x130, 1);
    e.mem.set_u8(s.this + 0xb2, 1);
    e.mem.set_u8(s.this + 0xb3, 1);
    s.angle.set(0.1);
    store4(e, s.this + 0x120, [0.0, 0.0, 0.5, 0.5]);
    if stage == 0 {
        return args![s.this, 0u32, 0u32].to_vec();
    }

    e.call(0x00c7_8610, &args![s.this, 0u32, 0u32]);

    e.mem.set_u8(s.this + 0xb2, 1);
    e.mem.set_u8(s.this + 0xb3, 1);
    s.angle.set(0.2);
    store4(e, s.this + 0x120, [0.0, 0.0, 0.5, 0.5]);
    if stage == 1 {
        return args![s.this, 0u32, 0u32].to_vec();
    }

    e.call(0x00c7_8610, &args![s.this, 0u32, 0u32]);

    e.mem.set_u8(s.this + 0xb2, 0);
    s.angle.set(0.0);
    args![s.this, 0u32, 0u32].to_vec()
}

fn prepare_the_second_record_takes_back_one_of_the_counted_records(e: &mut Engine) -> Vec<u32> {
    let s = look_at_update_scene(e, 1, [0.0; 4]);
    let entry = s.this + 0x50;
    e.mem.set_u8(entry + 0x130, 1);
    e.mem.set_u8(s.this + 0xb2, 1);
    e.mem.set_u8(s.this + 0x190, 1);
    e.mem.set_u32(s.this + 0x194, 2);
    e.mem.set_u8(s.this + 2 * 0x50 + 0x131, 1);
    e.mem.set_u32(s.this + 0x150, 0);
    s.angle.set(0.0);
    store4(e, entry + 0x120, [0.0, 0.0, 0.5, 0.5]);
    args![s.this, 1u32, 0u32].to_vec()
}

fn prepare_a_bad_quaternion_puts_the_transform_back_and_flags_the_descendants(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let s = look_at_update_scene(e, 0, [0.0; 4]);
    s.check.set(0);
    s.scribble.set(true);
    store4(e, s.outputs + 0x30, [7.0, 8.0, 9.0, 0.0]);
    store4(e, s.outputs + 0x30 + 0x10, [0.1, 0.2, 0.3, 0.9]);
    e.mem.set_u8(s.pose + 0x28, 1);
    e.mem.set_u32(s.flags + 4, 0);
    if stage == 0 {
        return args![s.this, 0u32, 0u32].to_vec();
    }

    e.call(0x00c7_8610, &args![s.this, 0u32, 0u32]);

    let _ = look_at_update_calls(&s.seen, QUATERNION_CHECK);

    s.check.set(1);
    e.mem.set_u32(s.flags + 4, 0);
    e.mem.set_u32(s.outputs + 0x30, 0x1234);
    args![s.this, 0u32, 0u32].to_vec()
}

fn prepare_a_target_nearer_than_the_reach_is_pushed_out_along_its_direction(
    e: &mut Engine,
) -> Vec<u32> {
    let s = pulled(e, [0.0, 0.0, 0.5, 0.0]);
    args![s.this, 1u32, 0u32].to_vec()
}

fn prepare_a_target_farther_than_the_reach_stays(e: &mut Engine) -> Vec<u32> {
    let s = pulled(e, [0.0, 0.0, 5.0, 0.0]);
    args![s.this, 1u32, 0u32].to_vec()
}

fn prepare_the_look_at_pull_needs_the_byte_and_the_second_record(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let s = pulled(e, [0.0, 0.0, 0.5, 0.0]);
    e.mem.set_u8(s.this + 0x190, 0);
    if stage == 0 {
        return args![s.this, 1u32, 0u32].to_vec();
    }

    e.call(0x00c7_8610, &args![s.this, 1u32, 0u32]);

    let s = look_at_update_scene(e, 0, [0.0, 0.0, 0.5, 0.0]);
    e.mem.set_u8(s.this + 0x190, 1);
    args![s.this, 0u32, 0u32].to_vec()
}

fn prepare_a_target_near_the_anchor_is_left_alone(e: &mut Engine) -> Vec<u32> {
    let s = scene(e, [0.0, 3.0, 0.0, 0.0]);
    store4(e, s.this + 0xd0, [1.0, 2.0, 3.0, 0.0]);
    args![s.this].to_vec()
}

fn prepare_a_far_target_is_pulled_in_to_the_clamp_distance(e: &mut Engine) -> Vec<u32> {
    let s = scene(e, [0.0, 3.0, 0.0, 0.0]);
    store4(e, s.this + 0xd0, [0.0, 0.0, 30.0, 0.0]);
    args![s.this].to_vec()
}

fn prepare_a_normalised_point_below_the_plane_sets_the_flag_and_adds_the_offset(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let s = scene(e, [-1.0, -1.0, 0.0, 0.0]);
    store4(e, s.this + 0xd0, [9.0, 9.0, 9.0, 0.0]);
    if stage == 0 {
        return args![s.this].to_vec();
    }

    e.call(0x00c7_8160, &args![s.this]);

    let s = scene(e, [1.0, -1.0, 0.0, 0.0]);
    store4(e, s.this + 0xd0, [9.0, 9.0, 9.0, 0.0]);
    args![s.this].to_vec()
}

fn prepare_the_hard_mode_adds_three_times_the_rotated_vector(e: &mut Engine) -> Vec<u32> {
    let s = scene(e, [0.0, 1.0, 0.0, 0.0]);
    e.mem.set_u8(s.this + 0xb2, 1);
    store4(e, s.this + 0x150, [1.0, 0.0, 0.0, 0.0]);
    store4(e, s.this + 0xd0, [0.0, 0.0, 0.0, 0.0]);
    args![s.this].to_vec()
}

fn prepare_the_bone_one_vector_and_the_calculated_transform_are_used_when_asked_for(
    e: &mut Engine,
) -> Vec<u32> {
    let s = scene(e, [0.0, 1.0, 0.0, 0.0]);

    let pose = e.mem.u32(s.this + 0x88);
    let flags = e.mem.u32(pose + 0x1c);
    e.mem.set_u32(flags + 4, 2);
    e.mem.set_u8(s.this + 0x190, 1);
    e.mem.set_u32(s.this + 0xf0, 0x7777);
    let vector = e.mem.alloc(0x10);
    store4(e, vector, [0.0, 4.0, 0.0, 0.0]);
    let log = Rc::clone(&s.seen);
    e.register_double(POSE_BONE_TRANSFORM, move |_, a| {
        log.borrow_mut().push((POSE_BONE_TRANSFORM, a.to_vec()));
        vector.into_ret()
    });
    let calculated = e.mem.alloc(0x40);
    let log = Rc::clone(&s.seen);
    e.register_double(CALCULATE_BONE_MODEL_SPACE, move |_, a| {
        log.borrow_mut()
            .push((CALCULATE_BONE_MODEL_SPACE, a.to_vec()));
        calculated.into_ret()
    });
    store4(e, s.this + 0xd0, [0.0, 4.0, 0.0, 0.0]);
    args![s.this].to_vec()
}

fn prepare_the_locals_sit_in_one_aligned_frame_at_the_exe_offsets(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let s = scene(e, [-1.0, -1.0, 0.0, 0.0]);
    store4(e, s.this + 0xd0, [9.0, 9.0, 9.0, 0.0]);
    if stage == 0 {
        return args![s.this].to_vec();
    }

    e.call(0x00c7_8160, &args![s.this]);
    let inverse = adjust_target_calls(&s.seen, TRANSFORM_POINT_INVERSE);
    let forward = adjust_target_calls(&s.seen, TRANSFORM_POINT);
    let _ = inverse[0][0];

    for _call in &forward {}

    s.seen.borrow_mut().clear();
    args![s.this].to_vec()
}

fn prepare_align_storage_aligns_up_and_stores_the_distance_below(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let base = (e.mem.alloc(0x80) + 0xf) & !0xf;
    recorder(e, &log, MEMORY_ALLOCATE, base + 7);
    if stage == 0 {
        return args![0x30u32].to_vec();
    }

    e.call(0x00c74ea0, &args![0x30u32]);

    recorder(e, &log, MEMORY_ALLOCATE, base);
    args![0x30u32].to_vec()
}

fn prepare_release_item_releases_the_held_reference_and_deallocates_the_item(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    recorder(e, &log, INTERLOCKED_DECREMENT, 0);
    recorder(e, &log, MEMORY_DEALLOCATE, 0);
    recorder(e, &log, 0x0900_0004, 0);
    let held = object_with_vtable(e, &[(4, 0x0900_0004)]);
    let item = e.mem.alloc(0x10);
    e.mem.set_u32(item + 8, held);
    if stage == 0 {
        return args![VCALL_THIS, item].to_vec();
    }

    e.call(0x00c7beb0, &args![VCALL_THIS, item]);

    log.borrow_mut().clear();
    args![VCALL_THIS, item].to_vec()
}

fn prepare_cinfo_endian_swaps_every_multibyte_field(e: &mut Engine) -> Vec<u32> {
    body_engine(e);
    let cinfo = e.mem.alloc(0xe0);
    for word in 0..0x38u32 {
        e.mem.set_u32(cinfo + 4 * word, 0x0102_0300 + word);
    }
    args![cinfo].to_vec()
}

fn prepare_the_enable_byte_sets_the_flag_and_resets_the_quaternions_when_clear(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    quaternion_limit_engine(e);
    let this = e.mem.alloc(0x200);
    e.mem.set_u8(this + 0xb1, 1);
    if stage == 0 {
        return args![this, 1u8].to_vec();
    }

    e.call(0x00c7_5580, &args![this, 1u8]);

    e.mem.set_u8(this + 0x43, 1);
    e.mem.set_u8(this + 0xb3, 1);
    if stage == 1 {
        return args![this, 0u8].to_vec();
    }

    e.call(0x00c7_5580, &args![this, 0u8]);

    e.mem.set_u8(this + 0x43, 0);
    args![this, 0u8].to_vec()
}

fn prepare_stop_motors_runs_the_kind_two_and_seven_calls_with_zero(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    for address in [0x00cb_8fe0, 0x00cd_f290, 0x00cd_f230] {
        recorder(e, &log, address, 0);
    }
    let (controller, _entries, datas) = motor_setup(e, &log, &[7, 2, 3]);
    e.mem.set_f32(datas[1] + 0xac, 5.0);
    args![controller].to_vec()
}

fn prepare_copy_scaled_drive_copies_the_floats_quietly_and_scales_the_counters(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let (this, settings, _target) = settings_setup(e);
    e.mem.set_u32(settings + 0x10, 0x7f80_0001);
    e.mem.set_f32(settings + 4, 9.0);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x00c759f0, &args![this]);

    let owner = e.mem.u32(this + 0x2a4);
    e.mem.set_u32(owner + 0x18, 0);
    e.mem.set_f32(this + 0x290, 1.0);
    args![this].to_vec()
}

fn prepare_tree_mass_centre_returns_the_centre_and_total_of_a_tree(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    body_engine(e);
    set_vector(e, BODY_ONES_VECTOR, [1.0; 4]);
    let body = weighted_body(e, 3.0, [1.0, 2.0, 3.0, 0.0]);
    let (leaf, _) = leaf_with_body(e, body);
    let centre = e.mem.alloc(0x10);
    set_vector(e, centre, [9.0; 4]);
    let total = e.mem.alloc(4);
    e.mem.set_f32(total, 9.0);
    if stage == 0 {
        return args![leaf, centre, total].to_vec();
    }

    e.call(0x00c8_e940, &args![leaf, centre, total]);

    args![Ptr::<()>::NULL, centre, total].to_vec()
}

fn prepare_clear_world_items_empties_the_list_removing_items_that_are_in_a_world(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    body_engine(e);
    install_remove_head(e);
    let (body, _) = rigid_body(e, &[]);
    let in_world_constraint = constraint(e);
    let in_world_action = action(e);
    let items = [
        in_world_constraint,
        in_world_action,
        constraint(e),
        other(e),
    ];
    set_items(e, body, &items);
    e.register_double(CONSTRAINT_GET_WORLD, move |_, a| {
        ret(u32::from(a[0] == in_world_constraint))
    });
    e.register_double(WORLD_OBJECT_GET_WORLD, move |_, a| {
        ret(u32::from(a[0] == in_world_action))
    });
    if stage == 0 {
        return args![body].to_vec();
    }

    e.call(0x00c8_ec60, &args![body]);

    let _ = body.addr() + 0x14;

    args![body].to_vec()
}

fn prepare_add_act_con_references_a_constraint_or_action_and_adds_it_to_the_list(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    body_engine(e);
    let (body, _) = rigid_body(e, &[]);
    let scope = e.tls() + BODY_SCOPE_WORD;
    e.mem.set_u32(scope, 0x55);
    let remaining = Rc::new(Cell::new(1u32));
    let count = Rc::clone(&remaining);
    e.register_double(BODY_INTERLOCKED_INCREMENT, |_, _| ret(2));
    e.register_double(BODY_INTERLOCKED_DECREMENT, move |_, _| ret(count.get()));
    let logged = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&logged);
    e.register_double(ACTION_LIST_ADD_HEAD, move |e, a| {
        sink.borrow_mut().push((a[0], e.mem.u32(a[1])));
        Ret::default()
    });
    let _ = body.addr() + 0x14;
    let kept = constraint(e);
    if stage == 0 {
        return args![body, kept].to_vec();
    }

    e.call(0x00c8_ef80, &args![body, kept]);

    remaining.set(0);
    let dropped = action(e);
    if stage == 1 {
        return args![body, dropped].to_vec();
    }

    e.call(0x00c8_ef80, &args![body, dropped]);

    let stranger = other(e);
    if stage == 2 {
        return args![body, stranger].to_vec();
    }

    e.call(0x00c8_ef80, &args![body, stranger]);
    args![body, 0u32].to_vec()
}

fn prepare_move_elements_moves_elements_front_to_back_or_back_to_front(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = install_memmove(e);
    let block = e.mem.alloc(0x38 * 5);
    for element in 0..4u32 {
        e.mem.set_u32(block + 0x38 * element, 100 + element);
    }
    if stage == 0 {
        return args![block, block + 0x38, 3u32].to_vec();
    }

    e.call(0x00c749f0, &args![block, block + 0x38, 3u32]);
    let _moved: Vec<u32> = (0..4).map(|i| e.mem.u32(block + 0x38 * i)).collect();

    let _sources: Vec<u32> = calls_to(&log, MEMMOVE).iter().map(|c| c[1]).collect();

    log.borrow_mut().clear();
    args![block + 0x38, block, 3u32].to_vec()
}

fn prepare_move_elements_does_nothing_for_zero_elements_or_equal_addresses(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let _ = install_memmove(e);
    let block = e.mem.alloc(0x100);
    if stage == 0 {
        return args![block, block + 0x38, 0u32].to_vec();
    }

    e.call(0x00c749f0, &args![block, block + 0x38, 0u32]);
    args![block, block, 3u32].to_vec()
}

fn prepare_scale_drive_scales_three_floats_and_the_two_counters(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let (this, _settings, _target) = settings_setup(e);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x00c75910, &args![this]);

    e.set_global(0x0102_90b0, 1.0e19f64);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x00c75910, &args![this]);

    let owner = e.mem.u32(this + 0x2a4);
    e.mem.set_u32(owner + 0x18, 0);
    e.mem.set_u32(this + 0x29c, 5);
    args![this].to_vec()
}

fn prepare_start_motors_runs_the_kind_two_and_seven_setups(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    for address in [0x00cb_8fe0, 0x00cd_f290, 0x00cd_f230] {
        recorder(e, &log, address, 0);
    }
    let (controller, _entries, datas) = motor_setup(e, &log, &[2, 7, 1]);
    e.mem.set_f32(datas[0] + 0xac, 5.0);
    args![controller].to_vec()
}

fn prepare_motors_follow_wrapped_data_and_skip_missing_entries(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    recorder(e, &log, 0x00cb_8fe0, 0);
    let (controller, _entries, _datas) = motor_setup(e, &log, &[0xd, 2, 2]);
    recorder(e, &log, 0x0900_2000, 2);
    let wrapped = object_with_vtable(e, &[(0x20, 0x0900_2000)]);
    recorder(e, &log, WRAPPED_DATA, wrapped);
    let table = e.mem.u32(controller + 0x20);
    e.mem.set_i32(table + 4, 0);
    e.mem.set_i32(table + 8, 99);
    args![controller].to_vec()
}

fn prepare_multiply_quaternions_multiplies_two_quaternions_lane_by_lane(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let (out, a, b) = (e.mem.alloc(0x10), e.mem.alloc(0x10), e.mem.alloc(0x10));
    put_floats(e, a, &[1.0, 2.0, 3.0, 4.0]);
    put_floats(e, b, &[5.0, 6.0, 7.0, 8.0]);
    args![out, a, b].to_vec()
}

fn prepare_a_target_close_to_the_current_quaternion_changes_nothing(e: &mut Engine) -> Vec<u32> {
    let (_seen, this, _) = turning(e, 1);
    let target = vec4(e, [0.0005, 0.0, 0.0, 1.0]);
    args![this, 1u32, target].to_vec()
}

fn prepare_a_turn_within_the_limit_is_applied_as_it_is(e: &mut Engine) -> Vec<u32> {
    let (_seen, this, _transform) = turning(e, 1);

    let half = 0.05f32;
    let target = vec4(e, [0.0, 0.0, half.sin(), half.cos()]);
    args![this, 1u32, target].to_vec()
}

fn prepare_a_larger_turn_is_limited_to_the_soft_or_the_hard_angle(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (seen, this, _) = turning(e, 0);
    let half = 0.25f32;
    let target = vec4(e, [0.0, 0.0, half.sin(), half.cos()]);
    let _ = (10.0f64 * 0.017453292519943295) as f32;
    if stage == 0 {
        return args![this, 0u32, target].to_vec();
    }

    let _ = e.call(0x00c7_55e0, &args![this, 0u32, target]).f32();

    let _ = &calls(&seen, SET_AXIS_ANGLE)[0];

    let (_seen, this, _) = turning(e, 0);
    e.mem.set_u8(this + 0xb2, 1);
    let target = vec4(e, [0.0, 0.0, half.sin(), half.cos()]);
    args![this, 0u32, target].to_vec()
}

fn prepare_the_turn_and_the_axis_sit_in_one_aligned_frame_at_the_exe_offsets(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (seen, this, _) = turning(e, 0);
    let half = 0.25f32;
    let target = vec4(e, [0.0, 0.0, half.sin(), half.cos()]);
    if stage == 0 {
        return args![this, 0u32, target].to_vec();
    }

    e.call(0x00c7_55e0, &args![this, 0u32, target]);

    let rebuilt = &calls(&seen, SET_AXIS_ANGLE)[0];
    let (_turn, _axis) = (rebuilt[0], rebuilt[1]);

    store4(e, this + 0x120, [0.0, 0.0, 0.0, 1.0]);
    args![this, 0u32, target].to_vec()
}

fn prepare_add_act_con_to_world_adds_every_item_or_only_fixed_constraints(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    body_engine(e);
    let (body, _) = rigid_body(e, &[]);
    let items = [constraint(e), fixed_constraint(e), action(e), other(e)];
    set_items(e, body, &items);
    if stage == 0 {
        return args![body, 0x7777u32].to_vec();
    }

    e.call(0x00c8_dac0, &args![body, 0x7777u32]);

    e.set(body, BhkRigidBody::iFlags, 4);
    args![body, 0x7777u32].to_vec()
}

fn prepare_remove_action_constraints_removes_items_that_are_in_a_world(e: &mut Engine) -> Vec<u32> {
    body_engine(e);
    let (body, _) = rigid_body(e, &[]);
    let in_world_constraint = constraint(e);
    let in_world_action = action(e);
    let items = [
        in_world_constraint,
        in_world_action,
        constraint(e),
        other(e),
        action(e),
    ];
    set_items(e, body, &items);
    e.register_double(CONSTRAINT_GET_WORLD, move |_, a| {
        ret(u32::from(a[0] == in_world_constraint))
    });
    e.register_double(WORLD_OBJECT_GET_WORLD, move |_, a| {
        ret(u32::from(a[0] == in_world_action))
    });
    args![body].to_vec()
}

fn prepare_clear_tree_items_empties_the_lists_of_a_whole_tree(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    body_engine(e);
    install_remove_head(e);
    e.register_double(CONSTRAINT_GET_WORLD, |_, _| ret(0));
    e.register_double(CAST_TO_COLLISION_OBJECT, |_, a| ret(a[0]));
    let (root_body, _root_head) = body_with_one_constraint(e);
    let (first_body, _first_head) = body_with_one_constraint(e);
    let (second_body, _second_head) = body_with_one_constraint(e);
    let (first, _first_collision) = leaf_with_body(e, first_body);
    let (second, _second_collision) = leaf_with_body(e, second_body);
    let root = node_with_children(e, &[first, second]);
    let root_collision = e.mem.alloc(0x20);
    e.mem.set_u32(root_collision + 0x10, root_body);
    e.mem.set_u32(root + 0x1c, root_collision);
    if stage == 0 {
        return args![root].to_vec();
    }

    e.call(0x00c8_ecf0, &args![root]);

    args![Ptr::<()>::NULL].to_vec()
}

fn prepare_find_enabled_bone_finds_a_record_with_an_enabled_bone(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let this = e.mem.alloc(0x300);
    let table = e.mem.alloc(0x40);
    let bones: Vec<u32> = (0..3).map(|_| e.mem.alloc(0x40)).collect();
    for (index, bone) in bones.iter().enumerate() {
        e.mem.set_u32(table + 4 * index as u32, *bone);
        e.mem.set_u32(bone + 0x30, 2);
    }
    let records = e.mem.alloc(0xd0 * 2);
    let blocks = [e.mem.alloc(0x40), e.mem.alloc(0x40)];
    e.mem.set_u32(records, blocks[0]);
    e.mem.set_u32(records + 0xd0, blocks[1]);
    for block in blocks {
        e.mem.set_i16(block + 0x18, 0);
        e.mem.set_i16(block + 0x16, 1);
        e.mem.set_i16(block + 0x14, 2);
    }
    e.mem.set_i16(blocks[0] + 0x16, 0);
    e.mem.set_i16(blocks[0] + 0x14, 0);
    e.mem.set_u32(this + 0xa4, table);
    e.mem.set_u32(this + 0xa8, 3);
    e.mem.set_u32(this + 0x22c, records);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x00c78090, &args![this]);
    e.mem.set_i32(this + 0x230, 2);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x00c78090, &args![this]);
    e.mem.set_u32(bones[1] + 0x30, 0);
    e.mem.set_i16(blocks[1] + 0x16, 5);
    if stage == 2 {
        return args![this].to_vec();
    }

    e.call(0x00c78090, &args![this]);
    e.mem.set_i16(blocks[1] + 0x16, 1);
    if stage == 3 {
        return args![this].to_vec();
    }

    e.call(0x00c78090, &args![this]);
    e.mem.set_u32(bones[1] + 0x30, 2);
    e.mem.set_u32(bones[2] + 0x30, 0x10);
    if stage == 4 {
        return args![this].to_vec();
    }

    e.call(0x00c78090, &args![this]);
    e.mem.set_i16(blocks[0] + 0x14, -1);
    e.mem.set_i16(blocks[1] + 0x14, -1);
    args![this].to_vec()
}

fn prepare_capsule_bone_shape_info_follows_the_chain_to_slot_0xb4(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    recorder(e, &log, 0x00c8_02d0, 0);
    recorder(e, &log, EMPTY_LOCK, 0);
    let seen = Rc::new(RefCell::new(Vec::new()));
    let kept = Rc::clone(&seen);
    e.register_double(0x0900_00b4, move |e, a| {
        kept.borrow_mut().push((a[0], e.mem.u32(a[1])));
        Ret {
            eax: 0x77,
            ..Ret::default()
        }
    });
    let vtable = e.mem.alloc(0x100);
    e.mem.set_u32(vtable + 0xb4, 0x0900_00b4);
    let holder = e.mem.alloc(0x10);
    e.mem.set_u32(holder, vtable);
    let (found, shape, object, inner) = (
        e.mem.alloc(0x20),
        e.mem.alloc(0x20),
        e.mem.alloc(0x20),
        e.mem.alloc(0x10),
    );
    e.mem.set_u32(found + 0x10, shape);
    e.mem.set_u32(shape + 8, object);
    e.mem.set_u32(object + 0x10, inner);
    e.mem.set_u32(inner + 8, holder);
    if stage == 0 {
        return args![0u32].to_vec();
    }

    e.call(0x00c75180, &args![0u32]);
    if stage == 1 {
        return args![0x55u32].to_vec();
    }

    e.call(0x00c75180, &args![0x55u32]);
    recorder(e, &log, 0x00c8_02d0, found);
    if stage == 2 {
        return args![0x55u32].to_vec();
    }

    e.call(0x00c75180, &args![0x55u32]);

    e.mem.set_u32(inner + 8, 0);
    if stage == 3 {
        return args![0x55u32].to_vec();
    }

    e.call(0x00c75180, &args![0x55u32]);
    e.mem.set_u32(shape + 8, 0);
    args![0x55u32].to_vec()
}

fn prepare_create_cinfo_allocates_an_aligned_cinfo_once(e: &mut Engine, stage: u32) -> Vec<u32> {
    body_engine(e);
    e.register_double(RIGID_BODY_CINFO_HK_CONSTRUCT, |_, _| Ret::default());
    let raw = e.mem.alloc(0x120);
    let raw = raw + ((4 + 16 - (raw & 0xf)) & 0xf);
    e.register_double(MEMORY_MANAGER_ALLOCATE, move |_, _| ret(raw));
    let (body, hk) = rigid_body(e, &[]);
    e.set(body, BhkRigidBody::phkObject, Ptr::NULL);
    let scope = e.tls() + BODY_SCOPE_WORD;
    e.mem.set_u32(scope, 0x55);
    let created = e.mem.alloc(4);
    if stage == 0 {
        return args![body, created].to_vec();
    }

    let _ = e.call(0x00c8_f5a0, &args![body, created]).u32();

    if stage == 1 {
        return args![body, created].to_vec();
    }

    e.call(0x00c8_f5a0, &args![body, created]);

    e.set(body, BhkRigidBody::pInfo, Ptr::NULL);
    e.set(body, BhkRigidBody::phkObject, Ptr::new(hk));
    e.register_double(WORLD_OBJECT_COPY_CINFO, |_, _| Ret::default());
    e.register_double(RIGID_BODY_GET_CINFO, |_, _| Ret::default());
    e.register_double(RIGID_BODY_GET_MOTION, |_, _| ret(0));
    e.register_double(GET_MAX_LINEAR_VELOCITY, |_, _| float_ret(1.0));
    e.register_double(HK_UFLOAT8_ASSIGN, |_, _| Ret::default());
    args![body, created].to_vec()
}

fn prepare_notify_flags_sets_the_flag_bits_and_notifies_the_handler(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    recorder(e, &log, 0x0900_00dc, 0);
    recorder(e, &log, 0x0900_00e8, 0);
    let handler = object_with_vtable(e, &[(0xdc, 0x0900_00dc), (0xe8, 0x0900_00e8)]);
    recorder(e, &log, 0x0900_000c, handler);
    let owner = object_with_vtable(e, &[(0xc, 0x0900_000c)]);
    let this = e.mem.alloc(0x300);
    let object = e.mem.alloc(0x100);
    let entries = e.mem.alloc(0x10);
    let flagged: Vec<u32> = (0..3).map(|_| e.mem.alloc(0x40)).collect();
    for (index, entry) in flagged.iter().enumerate() {
        e.mem.set_u32(entries + 4 * index as u32, *entry);
        e.mem.set_u32(entry + 0x30, 0x10 | 1);
    }
    e.mem.set_u32(object + 0xa0, entries);
    e.mem.set_u32(this + 0x84, object);
    e.mem.set_u32(this + 0x58, owner);
    args![this, 1u32, 0u32, 1u32].to_vec()
}

fn prepare_notify_flags_with_everything_zero_calls_slot_0xe8_and_without_a_handler_nothing(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    recorder(e, &log, 0x0900_00dc, 0);
    recorder(e, &log, 0x0900_00e8, 0);
    let handler = object_with_vtable(e, &[(0xdc, 0x0900_00dc), (0xe8, 0x0900_00e8)]);
    let result = Rc::new(std::cell::Cell::new(handler));
    let given = Rc::clone(&result);
    e.register_double(0x0900_000c, move |_, _| Ret {
        eax: given.get(),
        ..Ret::default()
    });
    let owner = object_with_vtable(e, &[(0xc, 0x0900_000c)]);
    let this = e.mem.alloc(0x300);
    let object = e.mem.alloc(0x100);
    let entries = e.mem.alloc(0x10);
    for index in 0..3 {
        let entry = e.mem.alloc(0x40);
        e.mem.set_u32(entries + 4 * index, entry);
    }
    e.mem.set_u32(object + 0xa0, entries);
    e.mem.set_u32(this + 0x84, object);
    e.mem.set_u32(this + 0x58, owner);
    if stage == 0 {
        return args![this, 0u32, 0u32, 0u32].to_vec();
    }

    e.call(0x00c79d60, &args![this, 0u32, 0u32, 0u32]);

    e.mem.set_u32(object + 0x18, 5);
    if stage == 1 {
        return args![this, 0u32, 1u32, 0u32].to_vec();
    }

    e.call(0x00c79d60, &args![this, 0u32, 1u32, 0u32]);

    result.set(0);
    args![this, 1u32, 1u32, 1u32].to_vec()
}

fn prepare_get_aabb_local_queries_the_shape_or_fills_the_default_box(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    body_engine(e);
    quiet_lock(e);
    e.set_global(AABB_LOW_FILL, -0.5f32);
    e.set_global(AABB_HIGH_FILL, 0.25f32);
    e.set_global(AABB_W_FILL, 0.0f32);
    let (body, hk) = rigid_body(e, &[]);
    let out = e.mem.alloc(0x20);
    e.register_double(0x0900_001c, |_, _| Ret::default());
    let shape = object(e, &[(0x1c, 0x0900_001c)]);
    e.mem.set_u32(hk + 0x10, shape);
    if stage == 0 {
        return args![body, out].to_vec();
    }

    e.call(0x00c8_d390, &args![body, out]);

    e.mem.set_u32(hk + 0x10, 0);
    if stage == 1 {
        return args![body, out].to_vec();
    }

    e.call(0x00c8_d390, &args![body, out]);

    e.mem.set_f32(out, 9.0);
    e.set(body, BhkRigidBody::phkObject, Ptr::NULL);
    args![body, out].to_vec()
}

fn prepare_records_differ_reports_any_difference_between_the_records(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let (a, b) = settings_pair(e);
    if stage == 0 {
        return args![a, b].to_vec();
    }

    e.call(0x00c74fb0, &args![a, b]);
    e.mem.set_u32(b + 0x48, 3);
    if stage == 1 {
        return args![a, b].to_vec();
    }

    e.call(0x00c74fb0, &args![a, b]);
    e.mem.set_u32(b + 0x48, 2);
    let entries = e.mem.u32(b + 0x44);
    e.mem.set_u16(entries + 2, 9);
    if stage == 2 {
        return args![a, b].to_vec();
    }

    e.call(0x00c74fb0, &args![a, b]);
    e.mem.set_u16(entries + 2, 6);
    e.mem.set_u8(b, 8);
    if stage == 3 {
        return args![a, b].to_vec();
    }

    e.call(0x00c74fb0, &args![a, b]);
    e.mem.set_u8(b, 7);
    for offset in (4..=0x30).step_by(4) {
        e.mem.set_f32(b + offset, 99.0);
        e.call(0x00c74fb0, &args![a, b]);
        e.mem.set_f32(b + offset, (offset / 4) as f32);
    }
    for offset in [0x38, 0x3c] {
        e.mem.set_u32(b + offset, 1);
        e.call(0x00c74fb0, &args![a, b]);
        e.mem.set_u32(b + offset, offset);
    }
    e.mem.set_f32(b + 0x34, 53.0);
    if stage == 4 {
        return args![a, b].to_vec();
    }

    e.call(0x00c74fb0, &args![a, b]);
    e.mem.set_f32(b + 0x34, 52.0);
    if stage == 5 {
        return args![a, b].to_vec();
    }

    e.call(0x00c74fb0, &args![a, b]);
    e.mem.set_u32(a + 0x34, 0x7fc0_0000);
    e.mem.set_u32(b + 0x34, 0x7fc0_0000);
    args![a, b].to_vec()
}

fn prepare_records_differ_with_no_entries_compares_the_rest(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let (a, b) = settings_pair(e);
    e.mem.set_u32(a + 0x48, 0);
    e.mem.set_u32(b + 0x48, 0);
    e.mem.set_u32(a + 0x44, 0);
    e.mem.set_u32(b + 0x44, 0);
    args![a, b].to_vec()
}

fn prepare_ni2hk_ov2_reorders_the_quaternion_and_scales_the_position(e: &mut Engine) -> Vec<u32> {
    engine(e);
    e.set_global(SCALE_FACTOR, 0.5f32);
    let lanes = [
        1.0f32.to_bits(),
        0x7f80_0001,
        3.0f32.to_bits(),
        4.0f32.to_bits(),
    ];
    e.register_double(0x00a6_df40, move |e, a| {
        for (index, bits) in lanes.into_iter().enumerate() {
            e.mem.set_u32(a[0] + 4 * index as u32, bits);
        }
        Ret::default()
    });
    let seen = Rc::new(RefCell::new(Vec::new()));
    let kept = Rc::clone(&seen);
    e.register_double(0x0056_11c0, move |e, a| {
        kept.borrow_mut().push((a[0], floats(e, a[0], 4)));
        Ret::default()
    });
    let (destination, source) = (e.mem.alloc(0x40), e.mem.alloc(0x40));
    put_floats(e, source + 0x24, &[2.0, 4.0, 6.0]);
    e.mem.set_u32(source + 0x30, 0x7f80_0001);
    args![destination, source].to_vec()
}

fn prepare_collect_cast_nodes_collects_the_node_found_through_the_casts_and_recurses_into_the_children(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    install_router(e, &log, 0);
    let node = e.mem.alloc(0x20);
    let holder = e.mem.alloc(0x20);
    let outer = e.mem.alloc(0x20);
    let inner = e.mem.alloc(0x20);
    let target = e.mem.alloc(0x40);
    let group = e.mem.alloc(0x100);
    let children = e.mem.alloc(0x10);
    let leaves = [e.mem.alloc(0x20), e.mem.alloc(0x20)];
    e.mem.set_u32(node + 0x1c, holder);
    e.mem.set_u32(outer + 0x10, inner);
    e.mem.set_u32(target + 8, 0x42);
    e.mem.set_u32(group + 0xa0, children);
    e.mem.set_u16(group + 0xa6, 2);
    for (index, leaf) in leaves.iter().enumerate() {
        e.mem.set_u32(children + 4 * index as u32, *leaf);
    }
    let casts = [
        ((holder, 0x0126_7e64), outer),
        ((outer, 0x0126_817c), 0),
        ((inner, 0x0126_81c0), target),
        ((node, 0x011f_4428), group),
    ];
    let kept = Rc::clone(&log);
    e.register_double(0x0065_3290, move |_, a| {
        kept.borrow_mut().push((0x0065_3290, a.to_vec()));
        let found = casts.iter().find(|c| c.0 == (a[0], a[1]));
        Ret {
            eax: found.map_or(0, |c| c.1),
            ..Ret::default()
        }
    });
    let arrays = [e.mem.alloc(0x10), e.mem.alloc(0x10)];
    for array in arrays {
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, 4 | 0x8000_0000);
    }
    if stage == 0 {
        return args![node, arrays[0], arrays[1]].to_vec();
    }

    e.call(0x00c7b140, &args![node, arrays[0], arrays[1]]);
    let _ = e.mem.u32(arrays[0]);

    let _types: Vec<(u32, u32)> = calls_to(&log, 0x0065_3290)
        .into_iter()
        .map(|c| (c[0], c[1]))
        .collect();

    log.borrow_mut().clear();
    args![0u32, arrays[0], arrays[1]].to_vec()
}

fn prepare_is_powered_ragdoll_needs_a_list_and_checks_every_constraint_type(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let _ = CallLog::default();
    let this = e.mem.alloc(0x300);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x00c75850, &args![this]);
    let list = e.mem.alloc(0x40);
    e.mem.set_u32(this + 0x48, list);
    args![this].to_vec()
}

fn prepare_is_powered_ragdoll_type_two_needs_the_dword_at_0xb0(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let (this, data) = powered_setup(e, &log, 2);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x00c75850, &args![this]);
    e.mem.set_u32(data + 0xb0, 1);
    args![this].to_vec()
}

fn prepare_is_powered_ragdoll_type_seven_needs_the_three_getters_in_turn(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let (this, _data) = powered_setup(e, &log, 7);
    for getter in [0x00cd_ea20, 0x00cd_ea80, 0x00cd_eaa0] {
        recorder(e, &log, getter, 1);
    }
    args![this].to_vec()
}

fn prepare_set_fixed_fixes_or_unfixes_the_bodies_of_a_tree(e: &mut Engine, stage: u32) -> Vec<u32> {
    body_engine(e);
    e.register_double(NODE_PREPARE, |_, _| Ret::default());
    e.register_double(CAST_TO_COLLISION_OBJECT, |_, a| ret(a[0]));
    e.register_double(WORLD_OBJECT_GET_WORLD, |_, _| ret(0));
    let (root_body, _) = rigid_body(e, &[]);
    let (child_body, _) = rigid_body(e, &[]);
    let (child, _) = leaf_with_body(e, child_body.addr());
    let root = node_with_children(e, &[child]);
    let collision = e.mem.alloc(0x20);
    e.mem.set_u32(collision + 0x10, root_body.addr());
    e.mem.set_u32(root + 0x1c, collision);

    if stage == 0 {
        return args![root, true, 0u32].to_vec();
    }

    e.call(0x00c8_f210, &args![root, true, 0u32]);

    if stage == 1 {
        return args![root, false, 0u32].to_vec();
    }

    e.call(0x00c8_f210, &args![root, false, 0u32]);

    e.set(root_body, BhkRigidBody::iFlags, 4);
    e.set(child_body, BhkRigidBody::iFlags, 4);
    if stage == 2 {
        return args![root, false, 1u32].to_vec();
    }

    e.call(0x00c8_f210, &args![root, false, 1u32]);

    args![Ptr::<()>::NULL, true, 0u32].to_vec()
}

fn prepare_save_binary_writes_the_counts_and_swaps_the_cinfo_around_the_base(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    body_engine(e);
    let cinfo = e.mem.alloc(0xe0);
    e.mem.set_u32(cinfo + 0x30, 0x0102_0304);
    let (body, _) = rigid_body(e, &[(0xb4, 0x0900_00b4)]);
    e.register_double(0x0900_00b4, move |_, _| ret(cinfo));
    e.set(body, BhkRigidBody::iFlags, 0xabcd);
    set_items(e, body, &[10, 20]);
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&seen);
    e.register_double(ENTITY_SAVE_BINARY, move |e, _| {
        sink.borrow_mut().push(e.mem.u32(cinfo + 0x30));
        Ret::default()
    });
    let written = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&written);
    e.register_double(0x0900_0020, move |e, a| {
        sink.borrow_mut().push(e.mem.u32(a[1]));
        ret(4)
    });
    e.register_double(0x0900_0030, |_, _| Ret::default());
    let out = e.mem.alloc(0x20);
    e.mem.set_u32(out + 0xc, 0x0900_0020);
    let stream = object(e, &[(0x30, 0x0900_0030)]);
    e.mem.set_u32(stream + 0x250, out);
    if stage == 0 {
        return args![body, stream].to_vec();
    }

    e.call(0x00c8_d960, &args![body, stream]);

    e.mem.set_u8(stream + 0x1e4, 1);
    args![body, stream].to_vec()
}

fn prepare_init_grab_ik_looks_the_six_bones_up_and_clears_the_entries(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    install_bone_lookup(e, &log, None);
    let this = grab_ik_controller(e, 1);
    let _ = e.mem.u32(e.mem.u32(this + 0x2a4) + 0xc);
    args![this].to_vec()
}

fn prepare_init_grab_ik_without_the_flag_or_a_skeleton_skips_the_lookups(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    install_bone_lookup(e, &log, None);
    let this = grab_ik_controller(e, 0);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x00c75460, &args![this]);
    e.mem.set_u8(this + 0x42, 3);
    let owner = e.mem.u32(this + 0x2a4);
    e.mem.set_u32(owner + 0xc, 0);
    args![this].to_vec()
}

fn prepare_un_fix_removes_constraints_in_the_world_and_adds_the_others(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    body_engine(e);
    install_remove_head(e);
    let (body, _) = rigid_body(e, &[]);
    let in_world = constraint(e);
    let out_of_world = constraint(e);
    set_items(e, body, &[in_world, out_of_world]);
    let world = e.mem.alloc(0x400);
    e.mem.set_u32(world + 0x350, 7);
    e.register_double(WORLD_OBJECT_GET_WORLD, move |_, _| ret(world));
    e.register_double(CONSTRAINT_GET_WORLD, move |_, a| {
        ret(u32::from(a[0] == in_world))
    });
    let scope = e.tls() + BODY_SCOPE_WORD;
    e.mem.set_u32(scope, 0x55);

    if stage == 0 {
        return args![body, true].to_vec();
    }

    e.call(0x00c8_eb20, &args![body, true]);

    e.set(body, BhkRigidBody::iFlags, 4);
    if stage == 1 {
        return args![body, true].to_vec();
    }

    e.call(0x00c8_eb20, &args![body, true]);

    set_items(e, body, &[out_of_world]);
    e.set(body, BhkRigidBody::iFlags, 4);
    if stage == 2 {
        return args![body, false].to_vec();
    }

    e.call(0x00c8_eb20, &args![body, false]);

    e.mem.set_u32(world + 0x350, 0);
    e.set(body, BhkRigidBody::iFlags, 4);
    args![body, true].to_vec()
}

fn prepare_copy_pose_to_3d_reports_a_moved_object_and_forces_the_motion_type(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    recorder(e, &log, SET_CO_USE_VEL, 0);
    recorder(e, &log, SET_MOTION, 0);
    recorder(e, &log, UPDATE_OBJECT, 0);
    recorder(e, &log, INTERLOCKED_INCREMENT, 1);
    recorder(e, &log, INTERLOCKED_DECREMENT, 1);
    recorder(e, &log, FIXED_STRING_EQUALS, 0);
    recorder(e, &log, GET_OBJECT_BY_NAME, 0);
    recorder(e, &log, 0x0900_c001, 0);
    let collision = e.mem.alloc(0x40);
    let body = e.mem.alloc(0x40);
    let inner = e.mem.alloc(0x100);
    e.mem.set_u32(collision + 0x10, body);
    e.mem.set_u32(body + 8, inner);
    e.mem.set_u8(inner + 0xe8, 4);
    e.register_double(FIND_NEXT_COLLISION_OBJECT, move |_, a| Ret {
        eax: if a[0] == 0x1000 { collision } else { 0 },
        ..Ret::default()
    });
    let moved = e.mem.alloc(0x10);
    let motion = e.mem.alloc(0x10);
    let transforms = e.mem.alloc(0x10);
    e.mem.set_u16(collision + 0xc, 0x20);
    if stage == 0 {
        return args![0x1000u32, 0u32, transforms, moved, motion].to_vec();
    }

    e.call(
        0x00c7d3b0,
        &args![0x1000u32, 0u32, transforms, moved, motion],
    );

    e.mem.set_u16(collision + 0xc, 0x60);
    e.mem.set_u32(collision + 0x10, 0);
    if stage == 1 {
        return args![0x1000u32, 0u32, transforms, moved, motion].to_vec();
    }

    e.call(
        0x00c7d3b0,
        &args![0x1000u32, 0u32, transforms, moved, motion],
    );

    e.mem.set_u32(motion, 4);
    e.mem.set_u8(moved, 7);
    if stage == 2 {
        return args![0x2000u32, 0u32, transforms, moved, motion].to_vec();
    }

    e.call(
        0x00c7d3b0,
        &args![0x2000u32, 0u32, transforms, moved, motion],
    );

    let node = object_with_vtable(e, &[(0xc, 0x0900_c001)]);
    args![0x1000u32, node, transforms, moved, motion].to_vec()
}

fn prepare_collect_typed_items_collects_the_node_value_and_the_items_of_the_wanted_type(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router + 0x10, 0xa11c);
    e.register_double(MEMORY_ROUTER, move |_, _| Ret {
        eax: router,
        ..Ret::default()
    });
    e.register_double(0x00c9_0940, {
        let kept = Rc::clone(&log);
        move |e, a| {
            kept.borrow_mut().push((0x00c9_0940, a.to_vec()));
            e.mem.set_u32(a[1] + 8, 0x10);
            Ret::default()
        }
    });
    let derived = e.mem.alloc(0x10);
    e.mem.set_u32(derived + 4, 0x0126_818c);
    let other = e.mem.alloc(0x10);
    let kinds = [derived, other, 0x0126_818c, 0];
    let node = e.mem.alloc(0x40);
    e.mem.set_u32(node + 8, 0x42);
    let mut cell = node + 0x14;
    for (index, kind) in kinds.into_iter().enumerate() {
        let double = 0x0900_3000 + index as u32;
        recorder(e, &log, double, kind);
        let item = object_with_vtable(e, &[(8, double)]);
        e.mem.set_u32(item + 8, 0x100 + index as u32);
        e.mem.set_u32(cell, item);
        let next = if index + 1 < 4 { e.mem.alloc(8) } else { 0 };
        e.mem.set_u32(cell + 4, next);
        cell = next;
    }
    let arrays = [e.mem.alloc(0x10), e.mem.alloc(0x10)];
    for (array, capacity) in arrays.into_iter().zip([4, 1]) {
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity | 0x8000_0000);
    }
    if stage == 0 {
        return args![node, arrays[0], arrays[1]].to_vec();
    }

    e.call(0x00c7a990, &args![node, arrays[0], arrays[1]]);
    let _ = |e: &Engine, array: u32| -> Vec<u32> {
        let data = e.mem.u32(array);
        (0..e.mem.u32(array + 4))
            .map(|i| e.mem.u32(data + 4 * i))
            .collect()
    };

    args![0u32, arrays[0], arrays[1]].to_vec()
}

fn prepare_nothing_happens_without_the_enable_byte(e: &mut Engine) -> Vec<u32> {
    let s = init_look_ik_scene(e);
    e.mem.set_u8(s.this + 0x42, 0);
    e.mem.set_u8(s.this + 0xb0, 0x55);
    args![s.this, 0x1234u32].to_vec()
}

fn prepare_a_failed_bone_lookup_only_stores_the_answer(e: &mut Engine) -> Vec<u32> {
    let s = init_look_ik_scene(e);
    s.answer.set(0xaabb_cc00);
    e.mem.set_u8(s.this + 0xb0, 0x55);
    args![s.this, 0x1234u32].to_vec()
}

fn prepare_without_the_look_byte_only_the_flag_and_the_answer_are_stored(
    e: &mut Engine,
) -> Vec<u32> {
    let s = init_look_ik_scene(e);
    e.mem.set_u8(s.this + 0x190, 0);
    args![s.this, 0x1234u32].to_vec()
}

fn prepare_the_two_bone_skeleton_and_the_pose_are_built(e: &mut Engine) -> Vec<u32> {
    let s = init_look_ik_scene(e);
    args![s.this, 0x1234u32].to_vec()
}

fn prepare_an_existing_share_object_keeps_its_skeleton(e: &mut Engine) -> Vec<u32> {
    let s = init_look_ik_scene(e);
    let cell = e.mem.alloc(0x30);
    let skeleton = e.mem.alloc(0x80);
    e.mem.set_u32(cell, skeleton);
    e.mem.set_u32(skeleton + 0x1c, 3);
    e.mem.set_u32(skeleton + 0x34, 5);
    e.mem.set_u32(s.mappers + 0x1c, cell);
    args![s.this, 0x1234u32].to_vec()
}

fn prepare_get_aabb_asks_the_shape_with_the_transform_or_transforms_the_default_box(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    body_engine(e);
    quiet_lock(e);
    e.set_global(AABB_LOW_FILL, -0.5f32);
    e.set_global(AABB_HIGH_FILL, 0.25f32);
    e.set_global(AABB_W_FILL, 0.0f32);
    e.register_double(0x0900_00f4, |_, _| Ret::default());
    e.register_double(0x0900_001c, |_, _| Ret::default());
    let (body, hk) = rigid_body(e, &[(0xf4, 0x0900_00f4)]);
    let shape = object(e, &[(0x1c, 0x0900_001c)]);
    e.mem.set_u32(hk + 0x10, shape);
    let out = e.mem.alloc(0x20);
    if stage == 0 {
        return args![body, out].to_vec();
    }
    let boxes = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&boxes);
    e.register_double(BODY_TRANSFORM_POINT, move |e, a| {
        sink.borrow_mut().push((a[0], a[1], vector(e, a[2])));
        Ret::default()
    });
    e.mem.set_u32(hk + 0x10, 0);
    args![body, out].to_vec()
}

fn prepare_load_binary_limits_the_velocity_and_fixes_massless_bodies(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    body_engine(e);
    e.set_global(MAX_LINEAR_VELOCITY_FLOOR, 1000.0f64);
    e.set_global(DEFAULT_MAX_LINEAR_VELOCITY, 1000.0f32);
    let cinfo = e.mem.alloc(0xe0);
    e.mem.set_f32(cinfo + 0xc8, 5000.0);
    e.mem.set_u32(cinfo, 0x20);
    e.register_double(0x0900_00b4, move |_, _| ret(cinfo));
    let (body, _) = rigid_body(e, &[(0xb4, 0x0900_00b4)]);
    e.register_double(ENTITY_LOAD_BINARY, |_, _| Ret::default());
    e.register_double(GET_DYNAMIC_MASS, |_, _| float_ret(0.0));
    e.register_double(STREAM_READ_MULTIPLE_LINK_IDS, |_, _| Ret::default());
    e.register_double(0x0900_0040, |e, a| {
        e.mem.set_u32(a[1], 0xabcd);

        ret(4)
    });
    let input = e.mem.alloc(0x20);
    e.mem.set_u32(input + 8, 0x0900_0040);
    let stream = e.mem.alloc(0x300);
    e.mem.set_u32(stream + 0x24c, input);
    e.mem.set_u8(stream + 0x1e5, 1);
    if stage == 0 {
        return args![body, stream].to_vec();
    }

    e.call(0x00c8_ea30, &args![body, stream]);

    for (layer, _motion) in [(0xe, 4u8), (2, 0xff), (0x1c, 0xff)] {
        e.mem.set_u32(cinfo, layer);
        e.mem.set_u8(cinfo + 0xd4, 0xff);
        e.call(0x00c8_ea30, &args![body, stream]);
    }

    e.register_double(GET_DYNAMIC_MASS, |_, _| float_ret(1.0));
    e.mem.set_u32(cinfo, 0x20);
    if stage == 1 {
        return args![body, stream].to_vec();
    }

    e.call(0x00c8_ea30, &args![body, stream]);

    e.mem.set_u8(stream + 0x1e5, 0);
    e.mem.set_u32(cinfo + 0x30, 0x0102_0304);
    args![body, stream].to_vec()
}

fn prepare_copy_cinfo_reads_the_motion_and_the_velocity_limits(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    body_engine(e);
    fill_table(e);
    let (body, _hk) = rigid_body(e, &[]);
    let cinfo = e.new_object::<BhkRigidBodyCinfo>();
    let motion = object(e, &[(0x14, 0x0900_0014)]);
    set_vector(e, motion + 0x90, [1.0, 2.0, 3.0, 4.0]);
    e.mem.set_f32(motion + 0xb4, 0.25);
    e.mem.set_f32(motion + 0xb8, 0.5);
    e.mem.set_u8(motion + 0xbd, 20);
    e.register_double(WORLD_OBJECT_COPY_CINFO, |_, _| Ret::default());
    e.register_double(RIGID_BODY_GET_CINFO, |_, _| Ret::default());
    e.register_double(RIGID_BODY_GET_MOTION, move |_, _| ret(motion));
    e.register_double(MOTION_GET_MASS, |_, _| float_ret(5.5));
    e.register_double(0x0900_0014, |e, a| {
        e.mem.set_u32(a[1], 0x77);
        Ret::default()
    });
    e.register_double(GET_MAX_LINEAR_VELOCITY, |_, _| float_ret(123.0));
    if stage == 0 {
        return args![body, cinfo].to_vec();
    }

    e.call(0x00c8_cfd0, &args![body, cinfo]);

    let _ = cinfo.addr();

    e.set(body, BhkRigidBody::phkObject, Ptr::NULL);
    args![body, cinfo].to_vec()
}

fn prepare_convert_bone_transforms_converts_each_bone_transform_and_scales_its_point(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    install_sqrt(e, &log);
    let this = e.mem.alloc(0x300);
    let source = e.mem.alloc(0xa0);
    let owner = e.mem.alloc(0x20);
    let skeleton = e.mem.alloc(0x40);
    let transforms = e.mem.alloc(0x60);
    let table = e.mem.alloc(0x10);
    let bones = [e.mem.alloc(0x80), e.mem.alloc(0x80)];
    e.mem.set_f32(source + 0x98, 2.0);
    e.mem.set_u32(this + 0x58, source);
    e.mem.set_u32(this + 0x2a4, owner);
    e.mem.set_u32(owner + 0xc, skeleton);
    e.mem.set_i32(skeleton + 0x1c, 2);
    e.mem.set_u32(this + 0x94, transforms);
    e.mem.set_u32(this + 0xa4, table);
    e.mem.set_u32(table, bones[0]);
    e.mem.set_u32(table + 4, bones[1]);
    e.mem.set_f32(transforms + 0x1c, 1.0);
    e.mem.set_f32(transforms + 0x4c, 1.0);
    let calls = Rc::new(RefCell::new(Vec::new()));
    let kept = Rc::clone(&calls);
    e.register_double(0x004f_0180, move |e, a| {
        let call = kept.borrow().len() as u32;
        kept.borrow_mut().push(a.to_vec());
        for word in 0..9 {
            e.mem.set_u32(a[1] + 4 * word, 0x1000 * (call + 1) + word);
        }
        Ret::default()
    });
    e.register_double(POINT_COPY, |e, a| {
        put_floats(e, a[0], &[4.0, 6.0, 8.0]);
        Ret::default()
    });
    args![this].to_vec()
}

fn prepare_load_cinfo_uses_the_serializable_loader_for_new_streams(e: &mut Engine) -> Vec<u32> {
    body_engine(e);
    let cinfo = e.mem.alloc(0xe0);
    e.register_double(0x0900_00a8, |_, _| ret(0x99));
    e.register_double(0x0900_00b4, move |_, _| ret(cinfo));
    let (body, _) = rigid_body(e, &[(0xa8, 0x0900_00a8), (0xb4, 0x0900_00b4)]);
    e.register_double(SERIALIZABLE_LOAD_CINFO, |_, _| Ret::default());
    let stream = e.mem.alloc(0x300);
    e.mem.set_u32(stream + 4, 0x23);
    args![body, stream].to_vec()
}

fn prepare_load_cinfo_converts_an_old_cinfo_and_reports_it(e: &mut Engine) -> Vec<u32> {
    body_engine(e);
    install_heap(e);
    let cinfo = e.mem.alloc(0xe0);
    e.register_double(0x0900_00a8, |_, _| ret(0x99));
    e.register_double(0x0900_00b4, move |_, _| ret(cinfo));
    let (body, _) = rigid_body(e, &[(0xa8, 0x0900_00a8), (0xb4, 0x0900_00b4)]);
    e.register_double(0x0900_00aa, |e, a| {
        e.mem.set_u32(a[1], 0x1234);
        e.mem.set_u32(a[1] + 0x24, 0x5678);
        ret(0xe0)
    });
    let input = e.mem.alloc(0x20);
    e.mem.set_u32(input + 8, 0x0900_00aa);
    let stream = e.mem.alloc(0x300);
    e.mem.set_u32(stream + 4, 0x22);
    e.mem.set_u32(stream + 0x24c, input);
    e.register_double(FORMAT_TEXT, |_, _| Ret::default());
    e.register_double(0x0900_000c, |_, _| Ret::default());
    let reporter = object(e, &[(HAVOK_ERROR_SLOT_MESSAGE, 0x0900_000c)]);
    e.set_global(HAVOK_ERROR_OBJECT, reporter);
    args![body, stream].to_vec()
}

fn prepare_accumulate_mass_centre_accumulates_the_mass_weighted_centre(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    body_engine(e);
    set_vector(e, BODY_ONES_VECTOR, [1.0; 4]);
    let heavy = weighted_body(e, 2.0, [4.0, 4.0, 4.0, 0.0]);
    let light = weighted_body(e, 2.0, [0.0; 4]);
    let ignored = weighted_body(e, 100.0, [50.0; 4]);
    let (first, _) = leaf_with_body(e, heavy);
    let (second, _) = leaf_with_body(e, light);
    let (third, collision) = leaf_with_body(e, ignored);

    let unrelated = e.mem.alloc(8);
    e.mem.set_u32(collision + 0x20, unrelated);
    let (empty, _) = leaf_with_body(e, 0);
    let root = node_with_children(e, &[first, second, third, empty]);
    let centre = e.mem.alloc(0x10);
    let total = e.mem.alloc(4);
    if stage == 0 {
        return args![root, centre, total].to_vec();
    }

    e.call(0x00c8_e800, &args![root, centre, total]);

    args![Ptr::<()>::NULL, centre, total].to_vec()
}

fn prepare_fix_replaces_constraints_by_fixed_constraints(e: &mut Engine, stage: u32) -> Vec<u32> {
    body_engine(e);
    install_reference_counting(e);
    let (body, hk) = rigid_body(e, &[]);
    let old = constraint(e);
    let stranger = other(e);
    set_items(e, body, &[old, stranger]);
    let replacement = constraint(e);
    let world = e.mem.alloc(0x400);
    e.mem.set_u32(world + 0x350, 7);
    e.register_double(WORLD_OBJECT_GET_WORLD, move |_, _| ret(world));
    e.register_double(FIX_CONSTRAINT, move |_, _| ret(replacement));
    e.set_global(FIXED_CONSTRAINT_STRENGTH, 0.3f32);
    let scope = e.tls() + BODY_SCOPE_WORD;
    e.mem.set_u32(scope, 0x55);
    for (filter, _strength) in [
        (0x1108u32, 0.3f32),
        (0x151d, 0.3),
        (0x161d, 0.3),
        (0x1708, 1.0),
        (0x1103, 1.0),
        (0x0008, 1.0),
    ] {
        e.mem.set_u32(hk + 0x2c, filter);
        e.set(body, BhkRigidBody::iFlags, 0);

        e.call(0x00c8_f080, &args![body]);
    }

    if stage == 0 {
        return args![body].to_vec();
    }

    e.call(0x00c8_f080, &args![body]);

    e.set(body, BhkRigidBody::iFlags, 0);
    e.register_double(FIX_CONSTRAINT, |_, _| ret(0));
    if stage == 1 {
        return args![body].to_vec();
    }

    e.call(0x00c8_f080, &args![body]);

    e.set(body, BhkRigidBody::iFlags, 0);
    e.mem.set_u32(world + 0x350, 0);
    args![body].to_vec()
}

fn prepare_drive_to_pose_decomposes_kind_two_and_targets_kind_seven(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    for address in [0x00cb_26e0, 0x00c6_6320, 0x00cb_2d90, 0x00cd_f230] {
        recorder(e, &log, address, 0);
    }
    let axes = Rc::new(RefCell::new(Vec::new()));
    e.register_double(0x00cb_2ca0, {
        let kept = Rc::clone(&log);
        let axes = Rc::clone(&axes);
        move |e, a| {
            kept.borrow_mut().push((0x00cb_2ca0, a.to_vec()));
            axes.borrow_mut().push(floats(e, a[1], 4));
            e.mem.set_f32(a[3], 0.75);
            Ret::default()
        }
    });
    let (controller, _, datas) = motor_setup(e, &log, &[2, 7]);
    let pose = e.mem.alloc(0x100);
    e.mem.set_u32(datas[0] + 0xac, 0x7f80_0001);
    args![controller, pose].to_vec()
}

fn prepare_add_adds_the_items_after_the_base_add(e: &mut Engine, stage: u32) -> Vec<u32> {
    body_engine(e);
    quiet_lock(e);
    let (body, hk) = rigid_body(e, &[(0xa0, ITEM_REMOVE)]);
    let item = constraint(e);
    set_items(e, body, &[item]);
    install_property(e, false, 0);
    e.register_double(WORLD_OBJECT_ADD, |_, _| ret(1));
    if stage == 0 {
        return args![body, 0x7777u32].to_vec();
    }

    e.call(0x00c8_db50, &args![body, 0x7777u32]);

    e.register_double(WORLD_OBJECT_ADD, |_, _| ret(0));
    if stage == 1 {
        return args![body, 0x7777u32].to_vec();
    }

    e.call(0x00c8_db50, &args![body, 0x7777u32]);

    e.mem.set_u32(hk + 8, 0x4444);
    e.mem.set_u8(hk + 0xe8, 1);
    if stage == 2 {
        return args![body, 0x7777u32].to_vec();
    }

    e.call(0x00c8_db50, &args![body, 0x7777u32]);

    e.mem.set_u8(hk + 0xe8, 5);
    args![body, 0x7777u32].to_vec()
}

fn prepare_add_removes_an_unwanted_object_and_records_the_world(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    body_engine(e);
    quiet_lock(e);
    let (body, _) = rigid_body(e, &[(0xa0, 0x0900_00a1)]);
    e.register_double(0x0900_00a1, |_, _| Ret::default());
    let record = e.mem.alloc(0x40);
    e.mem.set_f32(record + 0x18, 1.0);
    e.mem.set_f32(record + 0x1c, 1.0);
    e.mem.set_u32(record + 0x28, 0);
    install_property(e, true, record);
    e.register_double(WORLD_OBJECT_ADD, |_, _| panic!("not added"));
    e.register_double(WORLD_OBJECT_GET_WORLD, |_, _| ret(0x4444));
    if stage == 0 {
        return args![body, 0x7777u32].to_vec();
    }

    e.call(0x00c8_db50, &args![body, 0x7777u32]);

    e.mem.set_u32(record + 0x24, 0);
    e.mem.set_i32(record + 0x28, 3);
    e.set(body, BhkRigidBody::iFlags, 0x40);
    if stage == 1 {
        return args![body, 0x7777u32].to_vec();
    }

    e.call(0x00c8_db50, &args![body, 0x7777u32]);

    e.register_double(WORLD_OBJECT_GET_WORLD, |_, _| ret(0));
    args![body, 0x7777u32].to_vec()
}

fn prepare_disable_ragdoll_anim_resets_the_state_and_clears_the_bone_flags(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let (this, _entries) = world_setup(e, &log, false);
    e.mem.set_u32(0x010c_71b0, 0x3f80_0000);
    let flagged = e.mem.alloc(0x20);
    e.mem.set_u8(flagged + 0x14, 1);
    recorder(e, &log, 0x0900_003c, flagged);
    let holder = object_with_vtable(e, &[(0x3c, 0x0900_003c)]);
    let bone = e.mem.alloc(0x40);
    e.mem.set_u32(bone + 0x1c, holder);
    let bones = e.mem.alloc(0x10);
    e.mem.set_u32(bones, bone);
    let second_bone = e.mem.alloc(0x40);
    e.mem.set_u32(bones + 4, second_bone);
    let skeleton = e.mem.alloc(0x40);
    e.mem.set_u32(skeleton + 0x1c, 2);
    let owner = e.mem.alloc(0x40);
    e.mem.set_u32(owner + 0xc, skeleton);
    e.mem.set_u32(this + 0xa4, bones);
    e.mem.set_u32(this + 0x2a4, owner);
    e.mem.set_u8(this + 0x42, 1);
    e.mem.set_u8(this + 0x222, 1);
    for offset in [0x41, 0x43, 0x21e, 0xb3, 0x221, 0xb2, 0x28f] {
        e.mem.set_u8(this + offset, 1);
    }
    e.mem.set_f32(this + 0x1e8, 5.0);
    e.mem.set_f32(this + 0x1b8, 5.0);
    e.mem.set_f32(this + 0x290, 5.0);
    e.mem.set_u32(this + 0x228, 7);
    e.mem.set_u32(this + 0x294, 7);
    if stage == 0 {
        return args![this, 1u32].to_vec();
    }

    e.call(0x00c7c150, &args![this, 1u32]);

    for _offset in [0x41, 0x43, 0x222, 0x21e, 0xb3, 0x221, 0xb2, 0x28f] {}

    log.borrow_mut().clear();
    e.mem.set_u8(this + 0x42, 0);
    e.mem.set_u8(this + 0x222, 1);
    args![this, 1u32].to_vec()
}

fn prepare_disable_ragdoll_anim_on_ragdoll_seam(e: &mut Engine, stage: u32) -> Vec<u32> {
    use engine_core::extend::{Hook, Owner, SiteSlot};
    engine(e);
    let this = e.mem.alloc(0x300);
    e.on_site(SiteSlot::new(Owner::Jip, 0x00c7_c151), ragdoll_handler);
    e.mem.set_u8(this + 0x41, 1);
    if stage == 0 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x00c7c150, &args![this, 0u32]);

    e.add_hook_user(Hook::OnRagdoll, true);
    if stage == 1 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x00c7c150, &args![this, 0u32]);

    e.mem.set_u8(this + 0x42, 1);
    let bones = e.mem.alloc(0x10);
    e.mem.set_u32(this + 0xa4, bones);
    let skeleton = e.mem.alloc(0x40);
    let owner = e.mem.alloc(0x40);
    e.mem.set_u32(owner + 0xc, skeleton);
    e.mem.set_u32(this + 0x2a4, owner);
    args![this, 0u32].to_vec()
}

fn prepare_copy_members_copies_the_cinfo_flags_and_cloned_items(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    body_engine(e);
    quiet_lock(e);
    install_reference_counting(e);
    e.register_double(WORLD_OBJECT_COPY_MEMBERS, |_, _| Ret::default());
    e.register_double(0x0900_00c4, |_, _| Ret::default());
    let cinfo = e.mem.alloc(0xe0);
    e.mem.set_f32(cinfo + 0xb0, 1.5);
    e.register_double(0x0900_00b4, move |_, _| ret(cinfo));
    let (this, this_hk) = rigid_body(e, &[(0xb4, 0x0900_00b4)]);
    let (destination, destination_hk) = rigid_body(e, &[(0xc4, 0x0900_00c4)]);
    e.mem.set_u32(this_hk + 0x210, 0x5150);
    e.mem.set_u32(destination_hk + 0x2c, 0x11);
    e.set(this, BhkRigidBody::iFlags, 0x239);
    e.set(destination, BhkRigidBody::iFlags, 0x4);
    let original = constraint(e);
    set_items(e, this, &[original]);
    let clone = constraint(e);
    e.register_double(ITEM_CLONE, move |_, _| ret(clone));
    let context = e.mem.alloc(0x20);
    e.mem.set_f32(context + 0x10, 2.0);
    if stage == 0 {
        return args![this, destination, context].to_vec();
    }

    e.call(0x00c8_f2a0, &args![this, destination, context]);

    e.mem.set_f32(context + 0x10, 1.0);
    e.set(this, BhkRigidBody::iFlags, 0);
    if stage == 1 {
        return args![this, destination, context].to_vec();
    }

    e.call(0x00c8_f2a0, &args![this, destination, context]);

    e.mem.set_u32(this_hk + 0x2c, 0x2000);
    e.mem.set_u32(destination_hk + 0x2c, 0);
    args![this, destination, context].to_vec()
}

fn prepare_copy_pose_to_3d_rec_copies_the_transforms_of_each_found_node(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    recorder(e, &log, INTERLOCKED_INCREMENT, 1);
    recorder(e, &log, INTERLOCKED_DECREMENT, 1);
    recorder(e, &log, 0x00a8_6bf0, 0);
    recorder(e, &log, 0x0900_c001, 0);
    let equal = Rc::new(std::cell::Cell::new(0u32));
    let kept = Rc::clone(&equal);
    e.register_double(FIXED_STRING_EQUALS, move |_, _| Ret {
        eax: kept.get(),
        ..Ret::default()
    });
    let found = e.mem.alloc(0x100);
    for word in 0..0x20 {
        e.mem.set_u32(found + 0x34 + 4 * word, 0x4000 + word);
    }
    e.register_double(GET_OBJECT_BY_NAME, move |_, a| Ret {
        eax: if a[0] == 0xc0de { found } else { 0 },
        ..Ret::default()
    });
    let source = e.mem.alloc(0x100);
    for word in 0..0x20 {
        e.mem.set_u32(source + 0x34 + 4 * word, 0x8000 + word);
    }
    let node = object_with_vtable(e, &[(0xc, 0x0900_c001)]);
    e.mem.set_u32(node + 8, 0x500);
    for word in 0..0x20 {
        e.mem.set_u32(node + 0x34 + 4 * word, 0xa000 + word);
    }
    e.mem.set_u32(node + 0x18, source);
    let transforms = e.mem.alloc(0x10);
    let elements = e.mem.alloc(0x38 * 4);
    e.mem.set_u32(transforms + 4, elements);
    e.mem.set_u32(transforms + 0xc, 4);
    if stage == 0 {
        return args![0xc0deu32, node, transforms].to_vec();
    }

    e.call(0x00c7bcb0, &args![0xc0deu32, node, transforms]);

    let _record: Vec<u32> = (0..14).map(|i| e.mem.u32(elements + 4 * i)).collect();
    let mut want = vec![found];
    want.extend((0..13).map(|w| 0x4000 + w));

    equal.set(1);
    args![0xc0deu32, node, transforms].to_vec()
}

fn prepare_collect_collision_nodes_records_the_node_and_the_children_that_have_a_collision_object(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    install_ni2hk(e);
    let (map, _) = hash_map(e);
    let this = e.mem.alloc(0x300);
    let world = e.mem.alloc(0x100);
    e.mem.set_f32(world + 0x98, 3.0);
    e.mem.set_u32(this + 0x58, world);
    let records = e.mem.alloc(0x20);
    let record_data = e.mem.alloc(0x40);
    e.mem.set_u32(records + 4, record_data);
    e.mem.set_u16(records + 8, 123);
    let node_data = e.mem.alloc(0x40);
    e.mem.set_u32(this + 0xa4, node_data);
    let count = Rc::new(std::cell::Cell::new(0u32));
    let kept = Rc::clone(&count);
    e.register_double(ARRAY_APPEND, move |_, _| {
        kept.set(kept.get() + 1);
        Ret {
            eax: kept.get() - 1,
            ..Ret::default()
        }
    });
    let kept = Rc::new(std::cell::Cell::new(0u32));
    let counter = Rc::clone(&kept);
    e.register_double(NODE_ARRAY_APPEND, move |_, _| {
        counter.set(counter.get() + 1);
        Ret {
            eax: counter.get() - 1,
            ..Ret::default()
        }
    });
    e.register_double(MAP_LOOKUP, |e, a| {
        if a[1] == 9 {
            e.mem.set_u32(a[2], 5);
        }
        Ret::default()
    });
    e.register_double(MEMORY_ALLOCATE, |e, _| Ret {
        eax: ((e.mem.alloc(0x90) + 0xf) & !0xf) + 3,
        ..Ret::default()
    });
    recorder(e, &log, 0x0900_c001, 0);
    let leaf_vtable = [(0xc, 0x0900_c001)];
    let children: Vec<u32> = (0..3)
        .map(|_| object_with_vtable(e, &leaf_vtable))
        .collect();
    let walked = children[0];
    let skipped = children[1];
    let plain_type = e.mem.alloc(0x10);
    let skipped_type = e.mem.alloc(0x10);
    e.mem.set_u32(skipped_type + 4, SKIPPED_TYPE);
    let walked_collision = collision_object(e, 0x0900_c100, plain_type);
    let skipped_collision = collision_object(e, 0x0900_c200, skipped_type);
    e.register_double(FIND_NEXT_COLLISION_OBJECT, move |_, a| Ret {
        eax: match a[0] {
            x if x == walked => walked_collision,
            x if x == skipped => skipped_collision,
            _ => 0,
        },
        ..Ret::default()
    });
    let group = e.mem.alloc(0x100);
    let table = e.mem.alloc(0x10);
    for (index, child) in children.iter().enumerate() {
        e.mem.set_u32(table + 4 * index as u32, *child);
    }
    e.mem.set_u32(group + 0xa0, table);
    e.mem.set_u16(group + 0xa6, 3);
    recorder(e, &log, 0x0900_c002, group);
    let node = object_with_vtable(e, &[(0xc, 0x0900_c002)]);
    e.mem.set_u32(node + 8, 0x77);
    e.mem.set_u32(node + 0x18, 9);
    put_floats(e, node + 0x58, &[2.0, 4.0, 6.0]);
    for child in &children {
        e.mem.set_u32(child + 0x18, 10);
        put_floats(e, child + 0x58, &[2.0, 4.0, 6.0]);
    }
    args![this, node, records, map].to_vec()
}

fn prepare_create_skeleton_pose_builds_the_skeleton_and_the_pose_from_the_bone_records(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let rig = skeleton_fixture(e, &log);
    let this = rig.this;
    e.mem.set_u32(this + 0x58, 0);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x00c7_e3b0, &args![this]);

    e.mem.set_u32(this + 0x58, 0x5000);
    args![this].to_vec()
}

fn prepare_create_skeleton_pose_keeps_an_existing_skeleton(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let rig = skeleton_fixture(e, &log);
    let this = rig.this;
    let skeleton = e.mem.alloc(0x80);
    e.mem.set_u32(skeleton + 0x1c, 3);
    e.mem.set_u32(skeleton + 0x34, 5);
    e.mem.set_u32(rig.mapper + 0xc, skeleton);
    args![this].to_vec()
}

fn prepare_set_sg_pose_local_space_composes_flagged_bones_and_stores_the_body_transforms(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    set_pose_constants(e);
    install_sqrt(e, &log);
    install_set_mul(e);
    recorder(e, &log, SYNC_LOCAL_SPACE, 0);
    e.register_double(0x004f_0180, |e, a| {
        for word in 0..9 {
            e.mem.set_u32(a[1] + 4 * word, 0x100 + word);
        }
        Ret::default()
    });
    e.register_double(POINT_COPY, |e, a| {
        for word in 0..3 {
            let value = e.mem.u32(a[1] + 4 * word);
            e.mem.set_u32(a[0] + 4 * word, value);
        }
        Ret::default()
    });
    let pose = pose_setup(e, &[-1, 0], &[1, 1]);
    let _ = e.mem.u32(pose + 4);
    let local = e.mem.u32(pose + 0x10);
    put_floats(e, local, &[1.0, 2.0, 3.0, 0.0]);
    put_floats(e, local + 0x20, &[2.0, 2.0, 2.0, 1.0]);
    put_floats(e, local + 0x30, &[5.0, 5.0, 5.0, 0.0]);
    put_floats(e, local + 0x50, &[3.0, 3.0, 3.0, 1.0]);
    let bodies = [body_setup(e, [0.0; 3], 1.0), body_setup(e, [0.0; 3], 1.0)];
    let record = e.mem.alloc(0x40);
    recorder(e, &log, 0x0900_003c, record);
    let object = object_with_vtable(e, &[(0x3c, 0x0900_003c)]);
    e.mem.set_u32(bodies[0] + 0x1c, object);
    let this = pose_controller(e, pose, &bodies, 2.0);
    args![this].to_vec()
}

fn prepare_do_grab_ik_replaces_the_vectors_and_solves_with_the_record(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let (this, _log, _records) = grab_setup(e);
    let target = e.mem.alloc(0x100);
    put_floats(e, target + 0x8c, &[2.0, 4.0, 6.0]);
    set_entry(e, this + 0x1b0, target, 0.25, 0.0, [1, 0]);
    args![this, 0x1234u32].to_vec()
}

fn prepare_do_grab_ik_blends_towards_the_new_vectors_when_the_weight_is_positive(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let (this, _, _) = grab_setup(e);
    let target = e.mem.alloc(0x100);
    put_floats(e, target + 0x8c, &[2.0, 4.0, 6.0]);
    let entry = this + 0x1b0;
    set_entry(e, entry, target, 0.25, 0.5, [1, 0]);
    put_floats(e, entry + 0x10, &[10.0; 4]);
    put_floats(e, entry + 0x20, &[4.0; 4]);
    args![this, 0x1234u32].to_vec()
}

fn prepare_do_grab_ik_releases_a_held_entry_whose_weight_falls_below_the_limit(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let (this, _log, _) = grab_setup(e);
    set_entry(e, this + 0x1b0, 0, 0.0, 0.05, [1, 1]);
    args![this, 0x1234u32].to_vec()
}

fn prepare_do_grab_ik_keeps_solving_a_held_entry_above_the_limit(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let (this, _log, _) = grab_setup(e);
    let entry = this + 0x1b0;
    set_entry(e, entry, 0, 0.0, 0.8, [1, 1]);
    args![this, 0x1234u32].to_vec()
}

fn prepare_do_grab_ik_only_steps_the_active_entries(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let (this, _log, _) = grab_setup(e);
    if stage == 0 {
        return args![this, 0x1234u32].to_vec();
    }

    e.call(0x00c751f0, &args![this, 0x1234u32]);

    e.mem.set_u8(this + 0x21e, 0x66);
    e.mem.set_u8(this + 0x1ec, 1);
    let target = e.mem.alloc(0x100);
    set_entry(e, this + 0x1e0, target, 0.0, 0.0, [1, 0]);
    args![this, 0x1234u32].to_vec()
}

fn prepare_update_ragdoll_rigid_bodies_maps_the_local_pose_and_applies_it_in_mode_one(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let (this, list, cursor, _router, _) = rigid_body_setup(e, &log, 1);
    if stage == 0 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x00c7d030, &args![this, 0u32]);
    let _ = cursor + 0x80;
    let skeleton = e.mem.u32(list + 0x2c);
    let _ = e.mem.u32(skeleton + 0x24);

    e.mem.set_u32(this + 0xc, 0);
    args![this, 0u32].to_vec()
}

fn prepare_update_ragdoll_rigid_bodies_copies_a_given_pose_and_handles_the_flags(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let (this, _, cursor, _, source) = rigid_body_setup(e, &log, 3);
    for word in 0..24 {
        e.mem.set_u32(source + 4 * word, 0x100 + word);
    }
    e.mem.set_u8(this + 4, 1);
    e.mem.set_u8(this + 0x44, 1);
    if stage == 0 {
        return args![this, source].to_vec();
    }

    e.call(0x00c7d030, &args![this, source]);
    let _copy: Vec<u32> = (0..24).map(|i| e.mem.u32(cursor + 4 * i)).collect();

    e.mem.set_u8(this + 0x44, 0);
    args![this, source].to_vec()
}

fn prepare_update_ragdoll_rigid_bodies_mode_two_drives_the_controller_and_checks_the_bodies(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let (this, list, _cursor, _router, _) = rigid_body_setup(e, &log, 2);
    let body = e.mem.u32(e.mem.u32(list + 8));
    e.mem.set_f32(LIMIT_TABLE + 4, 0.01);
    e.mem.set_u8(body + 0x19c, 1);
    e.mem.set_u8(this + 0x50, 1);
    e.mem.set_f32(DRIVE_STRENGTH, 0.0);
    if stage == 0 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x00c7d030, &args![this, 0u32]);

    e.mem.set_f32(DRIVE_STRENGTH, 0.5);
    if stage == 1 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x00c7d030, &args![this, 0u32]);

    put_floats(e, body + 0x1b0, &[0.5, 0.5, 0.5, 0.0]);
    args![this, 0u32].to_vec()
}

fn prepare_do_ragdoll_anim_clears_the_flags_when_nothing_needs_the_pose(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let this = e.mem.alloc(0x300);
    e.mem.set_u8(this + 0x43, 1);
    e.mem.set_u8(this + 0x41, 1);
    e.mem.set_u8(this + 0xb3, 1);
    if stage == 0 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x00c7d630, &args![this, 0u32]);

    e.mem.set_u8(this + 0xb3, 0);
    args![this, 0u32].to_vec()
}

fn prepare_do_ragdoll_anim_builds_the_transform_and_runs_the_enabled_passes(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let (this, _list, _cursor, _router, _) = rigid_body_setup(e, &log, 0);
    install_ni2hk(e);
    let captured = Rc::new(RefCell::new(Vec::new()));
    let kept = Rc::clone(&captured);
    e.register_double(0x00a6_df40, move |e, a| {
        let words: Vec<u32> = (0..13).map(|word| e.mem.u32(a[1] + 4 * word)).collect();
        kept.borrow_mut().push(words);
        Ret::default()
    });
    let product = e.mem.alloc(0x30);
    for word in 0..9 {
        e.mem.set_u32(product + 4 * word, 0x200 + word);
    }
    recorder(e, &log, MATRIX_MULTIPLY, product);
    recorder(e, &log, WORLD_TRANSFORM_FETCH, 0);
    let world = e.mem.alloc(0x100);
    let owner = e.mem.alloc(0x100);
    e.mem.set_u32(world + 0x18, owner);
    e.mem.set_u32(this + 0x58, world);
    e.mem.set_u8(0x0126_7c28, 1);
    e.mem.set_u8(this + 0x41, 1);
    e.mem.set_u8(this + 0x40, 1);
    args![this, 0u32].to_vec()
}

fn prepare_do_ragdoll_anim_runs_the_local_pose_passes_when_the_controller_is_not_frozen(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let (this, _, _cursor, _router, _) = rigid_body_setup(e, &log, 0);
    install_ni2hk(e);
    recorder(e, &log, WORLD_TRANSFORM_FETCH, 0);
    recorder(e, &log, SYNC_MODEL_SPACE, 0);
    recorder(e, &log, SYNC_LOCAL_SPACE, 0);
    recorder(e, &log, MEMCPY, 0);
    recorder(e, &log, UPDATE_SYNC_TRANSFORM, 0);
    let product = e.mem.alloc(0x30);
    recorder(e, &log, MATRIX_MULTIPLY, product);
    let transforms = e.mem.alloc(0x10);
    let cell = e.mem.alloc(0x10);
    e.mem.set_u32(cell, transforms);
    recorder(e, &log, GET_SYNCED_POSE_LOCAL_SPACE, cell);
    let world = e.mem.alloc(0x100);
    let owner = e.mem.alloc(0x100);
    e.mem.set_u32(world + 0x18, owner);
    e.mem.set_u32(this + 0x58, world);
    let source = e.mem.alloc(0x40);
    let mappers = e.mem.u32(this + 0x2a4);
    e.mem.set_u32(mappers + 0xc, source);
    e.mem.set_u8(0x0126_7c28, 1);
    e.mem.set_u8(0x0126_7c4c, 1);
    e.mem.set_u8(this + 0x41, 1);
    e.mem.set_u8(this + 0xb3, 1);
    args![this, 0u32].to_vec()
}

fn prepare_a_missing_bone_only_clears_the_byte(e: &mut Engine) -> Vec<u32> {
    let s = init_bone_params_scene(e, 0xffff, 0);
    e.mem.set_u8(s.this + 0xb2, 1);
    e.mem.set_u16(s.this + 0x50 + 0xf6, 0x7777);
    args![s.this, s.pose, 0x1234u32, 1u32].to_vec()
}

fn prepare_a_missing_parent_stores_the_index_and_stops(e: &mut Engine) -> Vec<u32> {
    let s = init_bone_params_scene(e, 2, 0xffff);
    e.mem.set_u8(s.this + 0xb2, 1);
    args![s.this, s.pose, 0x1234u32, 0u32].to_vec()
}

fn prepare_the_bone_and_parent_axes_are_turned_by_their_quaternions(e: &mut Engine) -> Vec<u32> {
    let s = init_bone_params_scene(e, 2, 1);
    let _ = s.this + 2 * 0x50;

    store4(
        e,
        s.transforms + 0x60 + 0x10,
        [0.0, 0.0, std::f32::consts::SQRT_2, std::f32::consts::SQRT_2],
    );
    let half = std::f32::consts::FRAC_1_SQRT_2;
    store4(e, s.transforms + 0x30 + 0x10, [0.0, 0.0, half, half]);
    args![s.this, s.pose, 0x1234u32, 2u32].to_vec()
}

fn prepare_the_world_transform_is_multiplied_and_converted(e: &mut Engine) -> Vec<u32> {
    let s = init_bone_params_scene(e, 2, 1);
    args![s.this, s.pose, 0x1234u32, 0u32].to_vec()
}

fn prepare_a_flagged_parent_uses_the_calculated_transform(e: &mut Engine) -> Vec<u32> {
    let s = init_bone_params_scene(e, 2, 1);

    e.mem.set_u32(s.flags + 4, 2);
    let calculated = e.mem.alloc(0x40);
    store4(e, calculated + 0x10, [0.0, 0.0, 1.0, 0.0]);
    let log = Rc::clone(&s.seen);
    e.register_double(CALCULATE_BONE_MODEL_SPACE, move |_, a| {
        log.borrow_mut()
            .push((CALCULATE_BONE_MODEL_SPACE, a.to_vec()));
        calculated.into_ret()
    });
    args![s.this, s.pose, 0x1234u32, 0u32].to_vec()
}

fn prepare_the_first_record_takes_the_vectors_of_the_extra_object(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let s = init_bone_params_scene(e, 2, 1);
    let extra = e.mem.alloc(0x40);
    store4(e, extra + 0x10, [1.0, 2.0, 3.0, 4.0]);
    store4(e, extra + 0x20, [5.0, 6.0, 7.0, 8.0]);
    let owner = e.mem.u32(s.this + 0x2a4);
    e.mem.set_u32(owner + 0x1c, extra);
    store4(e, s.this + 0x160, [9.0; 4]);
    store4(e, s.this + 0x150, [9.0; 4]);
    if stage == 0 {
        return args![s.this, s.pose, 0x1234u32, 0u32].to_vec();
    }

    e.call(0x00c7_9340, &args![s.this, s.pose, 0x1234u32, 0u32]);

    args![s.this, s.pose, 0x1234u32, 1u32].to_vec()
}

fn prepare_get_sg_pose_local_space_converts_the_bodies_and_composes_flagged_children(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    install_ni2hk(e);
    set_pose_constants(e);
    recorder(e, &log, SYNC_MODEL_SPACE, 0);
    recorder(e, &log, MEMCPY, 0);
    let transforms = e.mem.alloc(0x80);
    let cell = e.mem.alloc(0x10);
    e.mem.set_u32(cell, transforms);
    recorder(e, &log, GET_SYNCED_POSE_LOCAL_SPACE, cell);
    let _ = install_set_mul(e);
    let pose = pose_setup(e, &[-1, 0], &[0, 1]);
    let _ = e.mem.u32(pose + 4);
    let local = e.mem.u32(pose + 0x10);
    put_floats(e, local, &[1.0, 2.0, 3.0, 0.0]);
    put_floats(e, local + 0x20, &[2.0, 2.0, 2.0, 1.0]);
    put_floats(e, local + 0x30, &[5.0, 5.0, 5.0, 0.0]);
    put_floats(e, local + 0x50, &[3.0, 3.0, 3.0, 1.0]);
    let body = body_setup(e, [2.0, 4.0, 6.0], 3.0);
    let this = pose_controller(e, pose, &[body], 2.0);
    let destination = e.mem.alloc(0x40);
    e.mem.set_u32(this + 0x94, destination);
    args![this].to_vec()
}

fn prepare_do_pose_matching_waits_until_the_timer_or_the_distance_asks_for_a_run(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let (this, flag, _, _, _) = do_pose_matching_setup(e, &log);
    if stage == 0 {
        return args![this, 0x1111u32, 0x2222u32, flag].to_vec();
    }

    e.call(0x00c7ba50, &args![this, 0x1111u32, 0x2222u32, flag]);

    e.mem.set_u8(this + 0x284, 1);
    e.mem.set_f32(this + 0x27c, 5.0);
    if stage == 1 {
        return args![this, 0x1111u32, 0x2222u32, flag].to_vec();
    }

    e.call(0x00c7ba50, &args![this, 0x1111u32, 0x2222u32, flag]);

    e.mem.set_f32(this + 0x27c, 4.9);
    args![this, 0x1111u32, 0x2222u32, flag].to_vec()
}

fn prepare_do_pose_matching_applies_the_best_candidate_and_renews_the_timer(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let (this, flag, _cursor, objects, _router) = do_pose_matching_setup(e, &log);
    e.mem.set_u32(this + 0x268, 50);
    if stage == 0 {
        return args![this, 0x1111u32, 0x2222u32, flag].to_vec();
    }

    e.call(0x00c7ba50, &args![this, 0x1111u32, 0x2222u32, flag]);

    let _ = e.mem.u32(objects + 0x2c);

    e.mem.set_u32(this + 0x260, 0);
    args![this, 0x1111u32, 0x2222u32, flag].to_vec()
}

fn prepare_do_pose_matching_without_a_new_best_candidate_resets_the_mode(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let (this, flag, _, _, _) = do_pose_matching_setup(e, &log);
    e.mem.set_u32(this + 0x268, 50);
    e.mem.set_f32(SCORE_LIMIT, 0.25);
    e.mem.set_u32(this + 0xc, 3);
    if stage == 0 {
        return args![this, 0x1111u32, 0x2222u32, flag].to_vec();
    }

    e.call(0x00c7ba50, &args![this, 0x1111u32, 0x2222u32, flag]);

    e.mem.set_u8(flag, 1);
    e.mem.set_u32(this + 0xc, 3);
    e.mem.set_u8(this + 4, 0);
    e.mem.set_u32(this + 0x260, 0);
    args![this, 0x1111u32, 0x2222u32, flag].to_vec()
}

fn prepare_do_pose_matching_applies_a_stored_index_first(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let (this, flag, _, _objects, _) = do_pose_matching_setup(e, &log);
    e.mem.set_u32(this + 0x288, 7);
    args![this, 0x1111u32, 0x2222u32, flag].to_vec()
}

fn prepare_destroy_controller_members_destroys_the_members_in_order(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let (_, _allocator) = install_router(e, &log, 0);
    for double in [
        ELEMENT_DESTRUCT,
        RIGID_BODY_CONTROLLER_DESTRUCT,
        POSE_LOADER_RELEASE,
        0x0900_0b01,
    ] {
        recorder(e, &log, double, 0);
    }
    recorder(e, &log, INTERLOCKED_DECREMENT, 1);
    e.mem.set_u32(0x0107_1af4, 0x0900_0b01);
    let this = e.mem.alloc(0x300);
    let table = e.mem.alloc(0x1a0);
    let elements = [e.mem.alloc(0x10), e.mem.alloc(0x10)];
    e.mem.set_u32(table, elements[0]);
    e.mem.set_u32(table + 0xd0, elements[1]);
    e.mem.set_u32(this + 0x22c, table);
    e.mem.set_u32(this + 0x230, 2);
    e.mem.set_u32(this + 0x234, 3);
    let rigid_bodies = e.mem.alloc(0x80);
    e.mem.set_u32(this + 0x4c, rigid_bodies);
    let list = e.mem.alloc(0x80);
    e.mem.set_u32(this + 0x48, list);
    let mut empties = Vec::new();
    for field in [0x54, 0x88] {
        let object = e.mem.alloc(0x40);
        for flags in [0xc, 0x18, 0x24, 0x34] {
            e.mem.set_u32(object + flags, 0x8000_0000);
        }
        e.mem.set_u32(this + field, object);
        empties.push(object);
    }
    let candidates = e.mem.alloc(0x20);
    e.mem.set_u32(candidates + 4, 2);
    e.register_double(POSE_LOADER_LOAD, move |e, a| {
        e.mem.set_u32(a[2], candidates);
        Ret::default()
    });
    e.mem.set_u32(this + 0x24c, 0x6000);
    let owner = e.mem.alloc(0x20);
    e.mem.set_u32(owner + 4, 2);
    e.mem.set_u32(this + 0x2a4, owner);
    e.mem.set_u32(this + 0x2a0, 0x6100);
    let matching = e.mem.alloc(0x20);
    e.mem.set_u32(matching, 0x9000);
    e.mem.set_u32(matching + 4, 5);
    e.mem.set_u32(matching + 8, 2);
    e.mem.set_u32(this + 0x248, matching);
    e.mem.set_u32(this + 0xa4, 0x7000);
    e.mem.set_u32(this + 0xa8, 4);
    e.mem.set_u32(this + 0xac, 4);
    e.mem.set_u32(this + 0x94, 0xe000);
    e.mem.set_u32(this + 0x98, 1);
    e.mem.set_u32(this + 0x9c, 2);
    let reference = e.mem.alloc(0x20);
    e.mem.set_u32(this + 0x84, reference);
    args![this].to_vec()
}

fn prepare_init_clamps_the_cinfo_and_keeps_a_keyframed_motion_for_later(
    e: &mut Engine,
) -> Vec<u32> {
    body_engine(e);
    let (body, _hk_body, cinfo) = init_fixture(e, 2.0, 4);
    let word = e.tls() + BODY_SCOPE_WORD;
    e.mem.set_u32(word, 0x55);
    e.register_double(INIT_POST_INIT, move |_e, _| Ret::default());
    args![body, cinfo].to_vec()
}

fn prepare_init_picks_the_quality_of_a_dynamic_body_from_its_box(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    body_engine(e);
    let (body, hk_body, cinfo) = init_fixture(e, 1.0, 1);
    e.mem.set_f32(cinfo.addr() + 0xd0, 0.1);
    if stage == 0 {
        return args![body, cinfo].to_vec();
    }

    e.call(0x00c8_d650, &args![body, cinfo]);
    let base = cinfo.addr();

    e.register_double(0x0900_001c, |e, a| {
        set_vector(e, a[3], [0.0; 4]);
        set_vector(e, a[3] + 0x10, [0.1, 0.1, 0.1, 0.0]);
        Ret::default()
    });
    e.register_double(GET_MAX_LINEAR_VELOCITY, |_, _| float_ret(100.0));
    e.set_global(QUALITY_VELOCITY_LIMIT, 1000.0f32);
    e.set(body, BhkRigidBody::phkObject, Ptr::NULL);
    e.mem.set_u8(base + 0xd7, 0xff);
    e.mem.set_u8(hk_body + 0x2a, 0);
    if stage == 1 {
        return args![body, cinfo].to_vec();
    }

    e.call(0x00c8_d650, &args![body, cinfo]);

    e.set_global(QUALITY_VELOCITY_LIMIT, 1.0f32);
    e.set(body, BhkRigidBody::phkObject, Ptr::NULL);
    e.mem.set_u8(base + 0xd7, 2);
    if stage == 2 {
        return args![body, cinfo].to_vec();
    }

    e.call(0x00c8_d650, &args![body, cinfo]);

    e.set(body, BhkRigidBody::phkObject, Ptr::NULL);
    e.mem.set_u8(base + 0xd7, 5);
    args![body, cinfo].to_vec()
}

fn prepare_check_mappers_for_warnings_answers_true_without_mappers(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let this = e.mem.alloc(0x300);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x00c7_9e20, &args![this]);
    let owner = e.mem.alloc(0x40);
    e.mem.set_u32(this + 0x2a4, owner);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x00c7_9e20, &args![this]);
    e.mem.set_u32(owner + 0x10, 0x1000);
    args![this].to_vec()
}

fn prepare_check_mappers_for_warnings_logs_misaligned_first_mapper_records(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let Mappers {
        this,
        records,
        table,
        entries,
    } = mapper_setup(e, &log, [1, 0]);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x00c7_9e20, &args![this]);
    let init = calls_to(&log, 0x00cb_1600);

    let (_builder, _buffer) = (init[0][0], init[0][1]);

    let squares = [0.3f32 * 0.3, 0.4 * 0.4, 0.0];
    let _ = (squares[2] + (squares[1] + squares[0])).sqrt();

    let _ = e.mem.u32(0x0126_8360);

    put_floats(e, records[0] + 0x10, &[0.005, 0.0, 0.0, 0.0]);
    log.borrow_mut().clear();
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x00c7_9e20, &args![this]);

    put_floats(e, records[0] + 0x10, &[0.3, 0.4, 0.0, 0.0]);
    e.mem.set_i32(table + 8, 0);
    let entry = e.mem.alloc(0x20);
    e.mem.set_u32(entry + 0xc, 0x4242);
    e.mem.set_u32(entries, entry);
    args![this].to_vec()
}

fn prepare_check_mappers_for_warnings_walks_the_type_chain_for_the_second_mapper(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let Mappers {
        this,
        table,
        entries,
        ..
    } = mapper_setup(e, &log, [0, 1]);
    let chain = e.mem.alloc(0x10);
    recorder(e, &log, 0x0900_0008, chain);
    let object = object_with_vtable(e, &[(8, 0x0900_0008)]);
    let entry = e.mem.alloc(0x20);
    e.mem.set_u32(entry + 0xc, object);
    e.mem.set_u32(entries, entry);
    e.mem.set_i32(table + 4, 0);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x00c7_9e20, &args![this]);
    let _ = e.mem.u32(0x0126_8360);
    let _ = calls_to(&log, 0x0900_000c);

    log.borrow_mut().clear();
    e.mem.set_u32(chain + 4, 0x0126_83c8);
    args![this].to_vec()
}

fn prepare_init_pose_matching_builds_the_matching_object_and_adds_each_candidate_pose(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let (this, _skeleton, _candidates, _snapshots) = pose_matching_setup(e, &log);
    let cursor = e.mem.alloc(0x400);
    let (_router, _allocator) = install_router(e, &log, cursor);
    e.mem.set_u32(0x0101_1d78, 0);
    e.mem.set_u32(0x0101_2068, 1.0f32.to_bits());
    args![this, 0x6000u32, 0xffffu32, 4u32, 0xffffu32].to_vec()
}

fn prepare_init_pose_matching_does_nothing_when_all_bones_are_given_and_it_is_not_powered(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let (this, _, _, _snapshots) = pose_matching_setup(e, &log);
    e.mem.set_u32(this + 0x24c, 0x6000);
    if stage == 0 {
        return args![this, 0x6000u32, 1u32, 2u32, 3u32].to_vec();
    }

    e.call(0x00c7b1f0, &args![this, 0x6000u32, 1u32, 2u32, 3u32]);

    e.mem.set_u8(this + 0x42, 0);
    args![this, 0x6001u32, 0xffffu32, 2u32, 3u32].to_vec()
}

fn prepare_get_viewer_strings_describes_the_body_and_its_actions(e: &mut Engine) -> Vec<u32> {
    body_engine(e);
    install_heap(e);
    e.register_double(ENTITY_GET_VIEWER_STRINGS, |_, _| Ret::default());
    e.register_double(RIGID_BODY_CINFO_HK_CONSTRUCT, |_, _| Ret::default());
    e.register_double(WORLD_OBJECT_COPY_CINFO, |e, a| {
        let cinfo = a[1];
        set_vector(e, cinfo + 0x30, [1.0, 2.0, 3.0, 9.0]);
        set_vector(e, cinfo + 0x40, [0.5, 0.25, 0.125, 1.0]);
        set_vector(e, cinfo + 0xa0, [4.0, 5.0, 6.0, 9.0]);
        set_vector(e, cinfo + 0x50, [7.0, 8.0, 9.0, 9.0]);
        set_vector(e, cinfo + 0x60, [10.0, 11.0, 12.0, 9.0]);
        for (offset, value) in [(0x70, 13.0), (0x84, 14.0), (0x98, 15.0)] {
            e.mem.set_f32(cinfo + offset, value);
        }
        for (offset, value) in [
            (0xb0, 7.5),
            (0xb4, 0.25),
            (0xb8, 0.5),
            (0xc0, 0.75),
            (0xc4, 0.125),
            (0xc8, 100.0),
            (0xcc, 50.0),
            (0xd0, 0.5),
        ] {
            e.mem.set_f32(cinfo + offset, value);
        }
        e.mem.set_u8(cinfo + 0xd4, 2);
        e.mem.set_u8(cinfo + 0xd7, 2);
        Ret::default()
    });
    e.register_double(NI_POINT3_FROM_VECTOR, |e, a| {
        for lane in 0..3 {
            let value = e.mem.u32(a[1] + 4 * lane);
            e.mem.set_u32(a[0] + 4 * lane, value);
        }
        Ret::default()
    });
    let next = Rc::new(Cell::new(0x100u32));
    let points = Rc::new(RefCell::new(Vec::new()));
    let rotations = Rc::new(RefCell::new(Vec::new()));
    for address in [
        NI_GET_VIEWER_STRING,
        NI_GET_VIEWER_STRING_TEXT,
        NI_GET_VIEWER_STRING_FLOAT,
        NI_GET_VIEWER_STRING_INT,
    ] {
        let next = Rc::clone(&next);
        e.register_double(address, move |_, _| {
            next.set(next.get() + 1);
            ret(next.get() - 1)
        });
    }
    let counter = Rc::clone(&next);
    let sink = Rc::clone(&points);
    e.register_double(NI_POINT3_GET_VIEWER_STRING, move |e, a| {
        sink.borrow_mut()
            .push((a[1], [0, 4, 8].map(|lane| e.mem.f32(a[0] + lane))));
        counter.set(counter.get() + 1);
        ret(counter.get() - 1)
    });
    let counter = Rc::clone(&next);
    let sink = Rc::clone(&rotations);
    e.register_double(NI_QUATERNION_GET_VIEWER_STRING, move |e, a| {
        sink.borrow_mut().push((a[1], vector(e, a[0])));
        counter.set(counter.get() + 1);
        ret(counter.get() - 1)
    });
    e.register_double(VIEWER_STRINGS_ADD, |e, a| {
        let handle = e.mem.u32(a[1]);
        push_into_array(e, a[0], handle);
        Ret::default()
    });
    e.register_double(STRINGS_SET_AT, |e, a| {
        let handle = e.mem.u32(a[2]);
        push_into_array(e, a[0], handle);
        Ret::default()
    });
    e.register_double(STRINGS_GROW, |_, _| panic!("the array is large enough"));
    e.register_double(FORMAT_TEXT, |_, _| Ret::default());
    e.mem.set_u32(CONSTRAINT_RTTI, 0x5555);
    let (body, _) = rigid_body(e, &[]);
    e.set(body, BhkRigidBody::phkObject, Ptr::NULL);
    let first = constraint(e);
    let second = constraint(e);
    set_items(e, body, &[first, second]);
    let strings = e.mem.alloc(0x20);
    let storage = e.mem.alloc(0x200);
    e.mem.set_u32(strings + 4, storage);
    e.mem.set_u16(strings + 8, 100);
    e.mem.set_u16(strings + 0xe, 4);
    let scope = e.tls() + BODY_SCOPE_WORD;
    e.mem.set_u32(scope, 0x55);
    args![body, strings].to_vec()
}

fn prepare_do_foot_ik_lifts_the_root_runs_the_solver_per_foot_and_blends_the_offset(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let rig = ik_rig(e, &log, 2, &[0, 0, 1]);
    let _ = install_set_mul(e);
    install_foot_solver(e, &rig, [0.75, 0.25], Some([5.0, 5.0, 5.0, 0.0]));
    let transform = e.mem.alloc(0x30);
    put_floats(e, transform, &[1.0, 2.0, 3.0, 4.0]);
    let this = rig.this;
    args![this, transform].to_vec()
}

fn prepare_do_foot_ik_limits_and_blends_the_foot_rotation(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let rig = ik_rig(e, &log, 1, &[0, 0, 0]);
    let this = rig.this;
    let output = e.mem.u32(rig.pose + 4);
    put_floats(e, output + 0x30 + 0x10, &[1.0, 0.0, 0.0, 0.0]);
    let stored = rig.records + 0x90;
    put_floats(e, stored, &[10.0; 4]);
    put_floats(e, stored + 0x10, &[0.0, 0.0, 1.0, 0.0]);
    put_floats(e, stored + 0x20, &[4.0; 4]);
    e.mem.set_u16(stored + 0x30, 1);
    e.mem.set_u8(this + 0x240, 1);
    let owner = e.mem.alloc(0x40);
    let table = e.mem.alloc(8);
    e.mem.set_u32(table + 4, 1);
    let entries = e.mem.alloc(8);
    let wrapper = object_with_vtable(e, &[(0x20, 0x0900_f020)]);
    let data = object_with_vtable(e, &[(0x20, 0x0900_f021)]);
    let entry = e.mem.alloc(0x20);
    e.mem.set_u32(entries, entry);
    e.mem.set_u32(entry + 0xc, wrapper);
    e.mem.set_u32(owner + 0x20, table);
    e.mem.set_u32(owner + 0x14, entries);
    e.mem.set_u32(this + 0x48, owner);
    recorder(e, &log, 0x0900_f020, 0xd);
    recorder(e, &log, 0x0900_f021, 2);
    recorder(e, &log, WRAPPED_DATA, data);
    put_floats(e, data + 0x20, &[0.0, 1.0, 0.0, 0.0]);
    let seen = Rc::new(RefCell::new(Vec::<Vec<f32>>::new()));
    let kept = Rc::clone(&seen);
    let kept_log = Rc::clone(&log);
    e.register_double(DECOMPOSE_REST_AXIS, move |e, a| {
        kept_log
            .borrow_mut()
            .push((DECOMPOSE_REST_AXIS, a.to_vec()));
        kept.borrow_mut().push(floats(e, a[0], 4));
        kept.borrow_mut().push(floats(e, a[1], 4));
        e.mem.set_f32(a[3], 0.75);
        Ret::default()
    });
    let kept_log = Rc::clone(&log);
    e.register_double(SET_AXIS_ANGLE, move |e, a| {
        kept_log.borrow_mut().push((SET_AXIS_ANGLE, a.to_vec()));
        put_floats(e, a[0], &[0.0, 0.0, 0.0, 1.0]);
        Ret::default()
    });
    let kept_log = Rc::clone(&log);
    e.register_double(NORMALISE_VECTOR, move |e, a| {
        kept_log.borrow_mut().push((NORMALISE_VECTOR, a.to_vec()));
        let lanes = floats(e, a[0], 4);
        let length = lanes.iter().map(|lane| lane * lane).sum::<f32>().sqrt();
        for (index, lane) in lanes.into_iter().enumerate() {
            e.mem.set_f32(a[0] + 4 * index as u32, lane / length);
        }
        Ret::default()
    });
    install_foot_solver(e, &rig, [0.5, 0.0], Some([2.0; 4]));
    let transform = e.mem.alloc(0x30);
    if stage == 0 {
        return args![this, transform].to_vec();
    }

    e.call(0x00c7_6350, &args![this, transform]);
    let decompose = calls_to(&log, DECOMPOSE_REST_AXIS);

    let _ = decompose[0][0];

    let _ = 0.75f32.to_bits();
    let _ = calls_to(&log, SET_AXIS_ANGLE);

    let root = 0.5f32.sqrt();
    let rotation = floats(e, output + 0x30 + 0x10, 4);
    for (_got, _want) in rotation.iter().zip([0.0, 0.0, root, root]) {}

    put_floats(e, stored + 0x10, &[0.0, 0.0, 0.0, -1.0]);
    put_floats(e, output + 0x30 + 0x10, &[0.0, 0.0, 0.0, 1.0]);
    e.mem.set_u16(stored + 0x30, 0xffff);
    args![this, transform].to_vec()
}

fn prepare_do_foot_ik_limits_the_offset_and_counts_down_the_decay(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let rig = ik_rig(e, &log, 0, &[0, 0, 0]);
    let this = rig.this;
    let transform = e.mem.alloc(0x30);
    e.mem.set_f32(this + 0x23c, 7.0);
    e.mem.set_u8(this + 0x221, 1);
    e.mem.set_u8(this + 0x223, 1);
    e.mem.set_u8(this + 0x242, 1);
    if stage == 0 {
        return args![this, transform].to_vec();
    }

    e.call(0x00c7_6350, &args![this, transform]);

    e.mem.set_u32(DECAY_STEPS, 2);
    e.mem.set_f32(this + 0x23c, -9.0);
    e.mem.set_u8(this + 0x222, 1);
    if stage == 1 {
        return args![this, transform].to_vec();
    }

    e.call(0x00c7_6350, &args![this, transform]);

    let _bytes: Vec<u8> = [0x221, 0x222, 0x223, 0x242]
        .into_iter()
        .map(|offset| e.mem.u8(this + offset))
        .collect();

    e.mem.set_f32(this + 0x23c, -9.0);
    e.mem.set_u8(this + 0x243, 1);
    args![this, transform].to_vec()
}

fn prepare_do_ragdoll_feedback_blends_the_listed_bodies_and_maps_the_poses(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let cursor = e.mem.alloc(0x800);
    let (_router, _) = install_router(e, &log, cursor);
    install_timer(e, 100);
    for double in [
        GET_POSE_MODEL_SPACE,
        MODEL_TO_LOCAL_POSE,
        LOCAL_TO_MODEL_POSE,
        MAP_POSE,
        POSE_MODEL_SPACE_CHANGED,
    ] {
        recorder(e, &log, double, 0);
    }
    let cells: Vec<u32> = [0x1111_0000u32, 0x2222_1000, 0x3333_2000]
        .iter()
        .map(|&value| {
            let cell = e.mem.alloc(8);
            e.mem.set_u32(cell, value);
            cell
        })
        .collect();
    recorder(e, &log, GET_SYNCED_POSE_MODEL_SPACE, cells[0]);
    recorder(e, &log, ACCESS_SYNCED_POSE_MODEL_SPACE, cells[1]);
    recorder(e, &log, GET_SYNCED_POSE_LOCAL_SPACE, cells[2]);
    let slerps = Rc::new(RefCell::new(Vec::new()));
    let kept = Rc::clone(&slerps);
    e.register_double(SET_SLERP, move |e, a| {
        kept.borrow_mut().push(a.to_vec());
        for lane in 0..4 {
            e.mem.set_f32(a[0] + 4 * lane, 9.0 + lane as f32);
        }
        Ret::default()
    });
    let this = e.mem.alloc(0x300);
    let list = e.mem.alloc(0x40);
    let skeleton = e.mem.alloc(0x40);
    e.mem.set_u32(skeleton + 0x1c, 3);
    e.mem.set_u32(skeleton + 0xc, 0x5555);
    e.mem.set_u32(skeleton + 0x24, 0x6666);
    e.mem.set_u32(list + 0xc, 2);
    e.mem.set_u32(list + 0x2c, skeleton);
    let owner = e.mem.alloc(0x40);
    e.mem.set_u32(owner + 0x10, 0x3a3a);
    e.mem.set_u32(owner + 0x14, 0x3b3b);
    let table = e.mem.alloc(0x60);
    let data = e.mem.alloc(0x10);
    e.mem.set_u16(data, 7);
    e.mem.set_u16(data + 2, 1);
    e.mem.set_u32(table + 0x44, data);
    e.mem.set_u32(table + 0x48, 2);
    e.mem.set_u32(owner + 0x18, table);
    e.mem.set_u32(this + 0x48, list);
    e.mem.set_u32(this + 0x88, 0xa5a5);
    e.mem.set_u32(this + 0x2a4, owner);
    e.mem.set_f32(this + 0x290, 0.25);
    e.mem.set_u32(this + 0x2b0, 1000);
    args![this].to_vec()
}

fn prepare_do_ragdoll_feedback_switches_the_feedback_off_when_the_time_is_up(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let (this, _bodies, _, _) = feedback_setup(e, &log);
    e.mem.set_u8(this + 0x28e, 1);
    e.mem.set_u32(this + 0x2b0, 9);
    args![this].to_vec()
}

fn prepare_set_ragdoll_feedback_active_needs_the_feedback_flag(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    recorder(e, &log, TIMER_RESET, 0);
    let this = e.mem.alloc(0x300);
    if stage == 0 {
        return args![this, 1u32].to_vec();
    }

    e.call(0x00c7b6a0, &args![this, 1u32]);
    e.mem.set_u8(this + 0x28d, 1);
    args![this, 0u32].to_vec()
}

fn prepare_set_ragdoll_feedback_active_restarts_the_timer_when_it_is_already_on(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    recorder(e, &log, TIMER_RESET, 0);
    e.mem.set_f32(TIMER_SECONDS, 3000.0);
    let this = e.mem.alloc(0x300);
    e.mem.set_u8(this + 0x28d, 1);
    e.mem.set_u8(this + 0x28e, 1);
    args![this, 1u32].to_vec()
}

fn prepare_set_ragdoll_feedback_active_stores_the_poses_and_switches_the_motion_types(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let (this, _bodies, _cursor, _router) = feedback_setup(e, &log);
    args![this, 1u32].to_vec()
}

fn prepare_set_ragdoll_feedback_active_switches_back_when_it_is_turned_off(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let (this, _bodies, _, _) = feedback_setup(e, &log);
    e.mem.set_u8(this + 0x28e, 1);
    e.mem.set_u32(this + 0x2b0, 9);
    e.mem.set_u32(this + 0x2b4, 9);
    args![this, 0u32].to_vec()
}

fn prepare_update_debug_lines_does_nothing_without_the_owner_or_when_the_entry_is_flagged(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let DebugLines {
        this,
        objects,
        entry,
        ..
    } = debug_lines_setup(e, &log);
    e.mem.set_u32(this + 0x84, 0);
    if stage == 0 {
        return args![this, 1u32].to_vec();
    }

    e.call(0x00c7cb50, &args![this, 1u32]);

    e.mem.set_u32(this + 0x84, objects[1]);
    e.mem.set_u8(entry + 0x30, 1);
    args![this, 1u32].to_vec()
}

fn prepare_update_debug_lines_places_the_bone_lines_and_colours_them(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let DebugLines {
        this,
        objects,
        list,
        body,
        ..
    } = debug_lines_setup(e, &log);
    if stage == 0 {
        return args![this, 1u32].to_vec();
    }

    e.call(0x00c7cb50, &args![this, 1u32]);
    for _object in objects {}

    let geometry = e.mem.u32(objects[3] + 0xb8);
    let _ = e.mem.u32(geometry + 0x20);
    let colors = e.mem.u32(geometry + 0x28);

    let _ = 0.5f32.to_bits();
    let _ = 1.0f32.to_bits();
    let _default: Vec<u32> = (0..8).map(|word| e.mem.u32(colors + 4 * word)).collect();

    let slots = e.mem.u32(list + 0x20);
    let entries = e.mem.u32(list + 8);
    e.mem.set_i32(slots + 4, 0);
    e.mem.set_u32(entries, body);
    e.mem.set_u8(body + 0xe8, 4);
    args![this, 1u32].to_vec()
}

fn prepare_init_foot_ik_builds_one_element_per_foot_name(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let rig = foot_rig(e, &log, 2);
    let (_seen, _allocator) = install_foot_ik(e, &log, &rig, 99, false);
    args![rig.this, rig.setup].to_vec()
}

fn prepare_init_foot_ik_gives_the_solver_the_ray_lengths_of_the_exe(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let rig = foot_rig(e, &log, 1);
    install_foot_ik(e, &log, &rig, 99, true);
    e.mem.set_u32(rig.infos[2] + 4, 0x3f21_e807);
    e.mem
        .set_f64(RAY_UP_OFFSET, f64::from_bits(0x4010_0000_0400_0000));
    e.mem
        .set_f64(WEIGHT_OFFSET, f64::from_bits(0x401b_ffff_f800_0000));
    args![rig.this, rig.setup].to_vec()
}

fn prepare_init_foot_ik_destroys_the_elements_when_one_foot_fails(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let rig = foot_rig(e, &log, 2);
    install_foot_ik(e, &log, &rig, 3, false);
    args![rig.this, rig.setup].to_vec()
}

fn prepare_init_foot_ik_stops_without_names_flag_or_record(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let rig = foot_rig(e, &log, 1);
    let record_init = Rc::new(std::cell::Cell::new(0u32));
    let counted = Rc::clone(&record_init);
    e.register_double(FOOT_RECORD_INIT, move |_, _| {
        counted.set(counted.get() + 1);
        Ret::default()
    });
    e.mem.set_u8(rig.this + 0x42, 0);
    if stage == 0 {
        return args![rig.this, rig.setup].to_vec();
    }

    e.call(0x00c7_c3a0, &args![rig.this, rig.setup]);

    e.mem.set_u8(rig.this + 0x42, 1);
    e.mem.set_u32(rig.setup + 8, 0);
    if stage == 1 {
        return args![rig.this, rig.setup].to_vec();
    }

    e.call(0x00c7_c3a0, &args![rig.this, rig.setup]);

    e.mem.set_u32(rig.setup + 8, 1);
    let owner = e.mem.alloc(0x40);
    e.mem.set_u32(rig.this + 0x2a4, owner);
    recorder(e, &log, GET_OBJECT_BY_NAME, 0);
    args![rig.this, rig.setup].to_vec()
}

fn prepare_bhk_ragdoll_controller_init_builds_the_skeleton_instance_and_mappings(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let rig = init_rig(e, &log, 0, true);
    args![rig.this, INIT_NODE, INIT_NAME].to_vec()
}

fn prepare_bhk_ragdoll_controller_init_releases_grown_arrays_when_reordering_answers_one(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let rig = init_rig(e, &log, 1, true);
    let kept = Rc::clone(&log);
    e.register_double(0x00ce_a030, move |e, a| {
        kept.borrow_mut().push((0x00ce_a030, a.to_vec()));
        e.mem.set_u32(a[0], 0xd000);
        e.mem.set_u32(a[0] + 8, 5);
        e.mem.set_u32(a[1], 0xe000);
        e.mem.set_u32(a[1] + 8, 0x4000_0003);
        Ret {
            eax: 1,
            ..Ret::default()
        }
    });
    args![rig.this, INIT_NODE, INIT_NAME].to_vec()
}

fn prepare_bhk_ragdoll_controller_init_keeps_existing_data(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let rig = init_rig(e, &log, 0, false);
    let existing = e.mem.alloc(0x40);
    let bones = e.mem.alloc(0x10);
    e.mem.set_u32(existing + 0x18, bones);
    e.mem.set_u32(rig.share + 8, existing);
    e.mem.set_u32(rig.share + 0x14, 0x1234);
    answering(e, &log, 0x00ce_a810, |_, _| 0);
    args![rig.this, INIT_NODE, INIT_NAME].to_vec()
}

fn prepare_bhk_ragdoll_controller_init_skips_the_rotation_without_a_cast_object(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let rig = init_rig(e, &log, 0, false);
    args![rig.this, INIT_NODE, INIT_NAME].to_vec()
}

fn prepare_bhk_ragdoll_controller_init_allocates_the_share_data(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = CallLog::default();
    let rig = init_rig(e, &log, 0, true);
    let this = rig.this;
    e.mem.set_u32(this + 0x2a4, 0);
    if stage == 0 {
        return args![this, 0x6000u32, INIT_NAME].to_vec();
    }

    e.call(0x00c7_e9a0, &args![this, 0x6000u32, INIT_NAME]);
    let _ = e.mem.u32(this + 0x2a4);

    for _offset in [8, 0xc, 0x10, 0x14, 0x1c] {}

    log.borrow_mut().clear();
    answering(e, &log, 0x00aa_13e0, |_, _| 0);
    e.mem.set_u32(this + 0x2a4, 0);
    args![this, 0x6000u32, INIT_NAME].to_vec()
}

#[test]
fn motion_solve_bone_axis() {
    Diff::new(entry!(0x00c7_8610, ragdoll_motion::solve_bone_axis(Ptr, u32, u32) -> bool))
        .goes_by_address(MOTION_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
        ])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_the_solver_gets_the_axis_the_target_and_the_bone_info(e),
            1 => prepare_the_solver_gets_the_reference_direction_and_the_largest_angle(e),
            2 => prepare_the_solver_answer_is_kept(e),
            3 => prepare_the_quaternion_is_replaced_only_when_it_is_close_to_the_reference(e, 0),
            4 => prepare_the_quaternion_is_replaced_only_when_it_is_close_to_the_reference(e, 1),
            5 => prepare_the_bone_angle_is_asked_for_once_the_record_has_been_used(e, 0),
            6 => prepare_the_bone_angle_is_asked_for_once_the_record_has_been_used(e, 1),
            7 => prepare_a_small_angle_resets_the_quaternion_and_clears_the_bytes(e, 0),
            8 => prepare_a_small_angle_resets_the_quaternion_and_clears_the_bytes(e, 1),
            9 => prepare_a_small_angle_resets_the_quaternion_and_clears_the_bytes(e, 2),
            10 => prepare_the_second_record_takes_back_one_of_the_counted_records(e),
            11 => prepare_a_bad_quaternion_puts_the_transform_back_and_flags_the_descendants(e, 0),
            12 => prepare_a_bad_quaternion_puts_the_transform_back_and_flags_the_descendants(e, 1),
            13 => prepare_a_target_nearer_than_the_reach_is_pushed_out_along_its_direction(e),
            14 => prepare_a_target_farther_than_the_reach_stays(e),
            15 => prepare_the_look_at_pull_needs_the_byte_and_the_second_record(e, 0),
            16 => prepare_the_look_at_pull_needs_the_byte_and_the_second_record(e, 1),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x00cd_a8e0, 0x00cd_ad80, 0x00c7_f840])
        .goes_by_address(&[0x00ce_0290])
        .run()
        .assert_same();
}

#[test]
fn motion_adjust_current_target() {
    Diff::new(entry!(
        0x00c7_8160,
        ragdoll_motion::adjust_current_target(Ptr)
    ))
    .goes_by_address(MOTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_a_target_near_the_anchor_is_left_alone(e),
        1 => prepare_a_far_target_is_pulled_in_to_the_clamp_distance(e),
        2 => prepare_a_normalised_point_below_the_plane_sets_the_flag_and_adds_the_offset(e, 0),
        3 => prepare_a_normalised_point_below_the_plane_sets_the_flag_and_adds_the_offset(e, 1),
        4 => prepare_the_hard_mode_adds_three_times_the_rotated_vector(e),
        5 => prepare_the_bone_one_vector_and_the_calculated_transform_are_used_when_asked_for(e),
        6 => prepare_the_locals_sit_in_one_aligned_frame_at_the_exe_offsets(e, 0),
        7 => prepare_the_locals_sit_in_one_aligned_frame_at_the_exe_offsets(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00cd_a180, 0x00cd_a8e0, 0x00c7_f7a0, 0x00c7_f840])
    .run()
    .assert_same();
}

#[test]
fn motion_align_storage() {
    Diff::new(entry!(0x00c7_4ea0, ragdoll_motion::align_storage(u32) -> u32))
        .goes_by_address(MOTION_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_align_storage_aligns_up_and_stores_the_distance_below(e, 0),
            1 => prepare_align_storage_aligns_up_and_stores_the_distance_below(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn motion_release_item() {
    Diff::new(entry!(0x00c7_beb0, ragdoll_motion::release_item(u32, u32)))
        .goes_by_address(MOTION_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_release_item_releases_the_held_reference_and_deallocates_the_item(e, 0),
            1 => prepare_release_item_releases_the_held_reference_and_deallocates_the_item(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn motion_cinfo_endian() {
    Diff::new(entry!(
        0x00c8_ce70,
        ragdoll_motion::cinfo_endian(Ptr<BhkRigidBodyCinfo>)
    ))
    .goes_by_address(MOTION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_cinfo_endian_swaps_every_multibyte_field(e))
    .run()
    .assert_same();
}

#[test]
fn motion_enable_target() {
    Diff::new(entry!(0x00c7_5580, ragdoll_motion::enable_target(Ptr, u8)))
        .goes_by_address(MOTION_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_the_enable_byte_sets_the_flag_and_resets_the_quaternions_when_clear(e, 0),
            1 => prepare_the_enable_byte_sets_the_flag_and_resets_the_quaternions_when_clear(e, 1),
            2 => prepare_the_enable_byte_sets_the_flag_and_resets_the_quaternions_when_clear(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn motion_stop_motors() {
    Diff::new(entry!(0x00c7_a380, ragdoll_motion::stop_motors(u32)))
        .goes_by_address(MOTION_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_stop_motors_runs_the_kind_two_and_seven_calls_with_zero(e))
        .run()
        .assert_same();
}

#[test]
fn motion_copy_scaled_drive() {
    Diff::new(entry!(0x00c7_59f0, ragdoll_motion::copy_scaled_drive(Ptr)))
        .goes_by_address(MOTION_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_copy_scaled_drive_copies_the_floats_quietly_and_scales_the_counters(e, 0),
            1 => prepare_copy_scaled_drive_copies_the_floats_quietly_and_scales_the_counters(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn motion_tree_mass_centre() {
    Diff::new(entry!(
        0x00c8_e940,
        ragdoll_motion::tree_mass_centre(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(&[0x0062_ab20])
    .goes_by_address(MOTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_tree_mass_centre_returns_the_centre_and_total_of_a_tree(e, 0),
        1 => prepare_tree_mass_centre_returns_the_centre_and_total_of_a_tree(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn motion_clear_world_items() {
    Diff::new(entry!(
        0x00c8_ec60,
        ragdoll_motion::clear_world_items(Ptr<BhkRigidBody>)
    ))
    .goes_by_address(&[0x00c8_8990])
    .goes_by_address(MOTION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_clear_world_items_empties_the_list_removing_items_that_are_in_a_world(e, 0),
        1 => prepare_clear_world_items_empties_the_list_removing_items_that_are_in_a_world(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn motion_add_act_con() {
    Diff::new(entry!(
        0x00c8_ef80,
        ragdoll_motion::add_act_con(Ptr<BhkRigidBody>, u32)
    ))
    .goes_by_address(MOTION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_add_act_con_references_a_constraint_or_action_and_adds_it_to_the_list(e, 0),
        1 => prepare_add_act_con_references_a_constraint_or_action_and_adds_it_to_the_list(e, 1),
        2 => prepare_add_act_con_references_a_constraint_or_action_and_adds_it_to_the_list(e, 2),
        3 => prepare_add_act_con_references_a_constraint_or_action_and_adds_it_to_the_list(e, 3),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00c8_0a30])
    .run()
    .assert_same();
}

#[test]
fn motion_move_elements() {
    Diff::new(entry!(
        0x00c7_49f0,
        ragdoll_motion::move_elements(u32, u32, u32)
    ))
    .goes_by_address(MOTION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_move_elements_moves_elements_front_to_back_or_back_to_front(e, 0),
        1 => prepare_move_elements_moves_elements_front_to_back_or_back_to_front(e, 1),
        2 => prepare_move_elements_does_nothing_for_zero_elements_or_equal_addresses(e, 0),
        3 => prepare_move_elements_does_nothing_for_zero_elements_or_equal_addresses(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn motion_scale_drive() {
    Diff::new(entry!(0x00c7_5910, ragdoll_motion::scale_drive(Ptr)))
        .goes_by_address(MOTION_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_scale_drive_scales_three_floats_and_the_two_counters(e, 0),
            1 => prepare_scale_drive_scales_three_floats_and_the_two_counters(e, 1),
            2 => prepare_scale_drive_scales_three_floats_and_the_two_counters(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn motion_start_motors() {
    Diff::new(entry!(0x00c7_a2d0, ragdoll_motion::start_motors(u32)))
        .goes_by_address(MOTION_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_start_motors_runs_the_kind_two_and_seven_setups(e),
            1 => prepare_motors_follow_wrapped_data_and_skip_missing_entries(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn motion_multiply_quaternions() {
    Diff::new(entry!(
        0x00c7_4b70,
        ragdoll_motion::multiply_quaternions(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(MOTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_multiply_quaternions_multiplies_two_quaternions_lane_by_lane(e))
    .run()
    .assert_same();
}

#[test]
fn motion_update_quaternion_target() {
    Diff::new(entry!(0x00c7_55e0, ragdoll_motion::update_quaternion_target(Ptr, u32, Ptr) -> f32))
        .goes_by_address(MOTION_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_a_target_close_to_the_current_quaternion_changes_nothing(e),
            1 => prepare_a_turn_within_the_limit_is_applied_as_it_is(e),
            2 => prepare_a_larger_turn_is_limited_to_the_soft_or_the_hard_angle(e, 0),
            3 => prepare_a_larger_turn_is_limited_to_the_soft_or_the_hard_angle(e, 1),
            4 => prepare_the_turn_and_the_axis_sit_in_one_aligned_frame_at_the_exe_offsets(e, 0),
            5 => prepare_the_turn_and_the_axis_sit_in_one_aligned_frame_at_the_exe_offsets(e, 1),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x00cd_a8e0])
        .run()
        .assert_same();
}

#[test]
fn motion_add_act_con_to_world() {
    Diff::new(entry!(
        0x00c8_dac0,
        ragdoll_motion::add_act_con_to_world(Ptr<BhkRigidBody>, u32)
    ))
    .goes_by_address(MOTION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_add_act_con_to_world_adds_every_item_or_only_fixed_constraints(e, 0),
        1 => prepare_add_act_con_to_world_adds_every_item_or_only_fixed_constraints(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn motion_remove_action_constraints_from_world() {
    Diff::new(entry!(
        0x00c8_e770,
        ragdoll_motion::remove_action_constraints_from_world(Ptr<BhkRigidBody>)
    ))
    .goes_by_address(MOTION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_remove_action_constraints_removes_items_that_are_in_a_world(e))
    .run()
    .assert_same();
}

#[test]
fn motion_clear_tree_items() {
    Diff::new(entry!(0x00c8_ecf0, ragdoll_motion::clear_tree_items(Ptr)))
        .goes_by_address(MOTION_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_clear_tree_items_empties_the_lists_of_a_whole_tree(e, 0),
            1 => prepare_clear_tree_items_empties_the_lists_of_a_whole_tree(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn motion_find_enabled_bone() {
    Diff::new(entry!(0x00c7_8090, ragdoll_motion::find_enabled_bone(Ptr) -> bool))
        .goes_by_address(MOTION_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_find_enabled_bone_finds_a_record_with_an_enabled_bone(e, 0),
            1 => prepare_find_enabled_bone_finds_a_record_with_an_enabled_bone(e, 1),
            2 => prepare_find_enabled_bone_finds_a_record_with_an_enabled_bone(e, 2),
            3 => prepare_find_enabled_bone_finds_a_record_with_an_enabled_bone(e, 3),
            4 => prepare_find_enabled_bone_finds_a_record_with_an_enabled_bone(e, 4),
            5 => prepare_find_enabled_bone_finds_a_record_with_an_enabled_bone(e, 5),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn motion_get_capsule_bone_shape_info() {
    Diff::new(entry!(0x00c7_5180, ragdoll_motion::get_capsule_bone_shape_info(u32) -> u32))
        .goes_by_address(MOTION_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_capsule_bone_shape_info_follows_the_chain_to_slot_0xb4(e, 0),
            1 => prepare_capsule_bone_shape_info_follows_the_chain_to_slot_0xb4(e, 1),
            2 => prepare_capsule_bone_shape_info_follows_the_chain_to_slot_0xb4(e, 2),
            3 => prepare_capsule_bone_shape_info_follows_the_chain_to_slot_0xb4(e, 3),
            4 => prepare_capsule_bone_shape_info_follows_the_chain_to_slot_0xb4(e, 4),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x00c8_02d0])
        .run()
        .assert_same();
}

#[test]
fn motion_create_cinfo() {
    Diff::new(entry!(
        0x00c8_f5a0,
        ragdoll_motion::create_cinfo(Ptr<BhkRigidBody>, Ptr) -> Ptr<BhkRigidBodyCinfo>
    ))
    .goes_by_address(MOTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_create_cinfo_allocates_an_aligned_cinfo_once(e, 0),
        1 => prepare_create_cinfo_allocates_an_aligned_cinfo_once(e, 1),
        2 => prepare_create_cinfo_allocates_an_aligned_cinfo_once(e, 2),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00c8_cd20])
    .run()
    .assert_same();
}

#[test]
fn motion_notify_flags() {
    Diff::new(entry!(
        0x00c7_9d60,
        ragdoll_motion::notify_flags(Ptr, u8, u8, u8)
    ))
    .goes_by_address(MOTION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_notify_flags_sets_the_flag_bits_and_notifies_the_handler(e),
        1 => {
            prepare_notify_flags_with_everything_zero_calls_slot_0xe8_and_without_a_handler_nothing(
                e, 0,
            )
        }
        2 => {
            prepare_notify_flags_with_everything_zero_calls_slot_0xe8_and_without_a_handler_nothing(
                e, 1,
            )
        }
        3 => {
            prepare_notify_flags_with_everything_zero_calls_slot_0xe8_and_without_a_handler_nothing(
                e, 2,
            )
        }
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn motion_get_aabb_local() {
    Diff::new(entry!(
        0x00c8_d390,
        ragdoll_motion::get_aabb_local(Ptr<BhkRigidBody>, Ptr)
    ))
    .goes_by_address(MOTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_get_aabb_local_queries_the_shape_or_fills_the_default_box(e, 0),
        1 => prepare_get_aabb_local_queries_the_shape_or_fills_the_default_box(e, 1),
        2 => prepare_get_aabb_local_queries_the_shape_or_fills_the_default_box(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn motion_records_differ() {
    Diff::new(entry!(0x00c7_4fb0, ragdoll_motion::records_differ(Ptr, Ptr) -> bool))
        .goes_by_address(MOTION_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_records_differ_reports_any_difference_between_the_records(e, 0),
            1 => prepare_records_differ_reports_any_difference_between_the_records(e, 1),
            2 => prepare_records_differ_reports_any_difference_between_the_records(e, 2),
            3 => prepare_records_differ_reports_any_difference_between_the_records(e, 3),
            4 => prepare_records_differ_reports_any_difference_between_the_records(e, 4),
            5 => prepare_records_differ_reports_any_difference_between_the_records(e, 5),
            6 => prepare_records_differ_reports_any_difference_between_the_records(e, 6),
            7 => prepare_records_differ_with_no_entries_compares_the_rest(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn motion_ni2hk_ov2() {
    Diff::new(entry!(0x00c7_4dd0, ragdoll_motion::ni2hk_ov2(Ptr, Ptr) -> Ptr))
        .goes_by_address(MOTION_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_ni2hk_ov2_reorders_the_quaternion_and_scales_the_position(e))
        .run()
        .assert_same();
}

#[test]
fn motion_collect_cast_nodes() {
    Diff::new(entry!(0x00c7_b140, ragdoll_motion::collect_cast_nodes(u32, u32, u32)))
       .goes_by_address(MOTION_CALLS)

       .inputs(&[Input::Of(&[0,1])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_collect_cast_nodes_collects_the_node_found_through_the_casts_and_recurses_into_the_children(e, 0),
1=>prepare_collect_cast_nodes_collects_the_node_found_through_the_casts_and_recurses_into_the_children(e, 1),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn motion_is_powered_ragdoll() {
    Diff::new(entry!(0x00c7_5850, ragdoll_motion::is_powered_ragdoll(Ptr) -> bool))
        .goes_by_address(MOTION_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_is_powered_ragdoll_needs_a_list_and_checks_every_constraint_type(e, 0),
            1 => prepare_is_powered_ragdoll_needs_a_list_and_checks_every_constraint_type(e, 1),
            2 => prepare_is_powered_ragdoll_type_two_needs_the_dword_at_0xb0(e, 0),
            3 => prepare_is_powered_ragdoll_type_two_needs_the_dword_at_0xb0(e, 1),
            4 => prepare_is_powered_ragdoll_type_seven_needs_the_three_getters_in_turn(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn motion_set_fixed() {
    Diff::new(entry!(
        0x00c8_f210,
        ragdoll_motion::set_fixed(Ptr, bool, u32)
    ))
    .goes_by_address(MOTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_set_fixed_fixes_or_unfixes_the_bodies_of_a_tree(e, 0),
        1 => prepare_set_fixed_fixes_or_unfixes_the_bodies_of_a_tree(e, 1),
        2 => prepare_set_fixed_fixes_or_unfixes_the_bodies_of_a_tree(e, 2),
        3 => prepare_set_fixed_fixes_or_unfixes_the_bodies_of_a_tree(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn motion_save_binary() {
    Diff::new(entry!(
        0x00c8_d960,
        ragdoll_motion::save_binary(Ptr<BhkRigidBody>, u32)
    ))
    .goes_by_address(&[0x00c9_d530])
    .goes_by_address(MOTION_CALLS)
    .translation_calls_plainly(&[0x00c8_d0d0])
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_save_binary_writes_the_counts_and_swaps_the_cinfo_around_the_base(e, 0),
        1 => prepare_save_binary_writes_the_counts_and_swaps_the_cinfo_around_the_base(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn motion_init_grab_ik() {
    Diff::new(entry!(0x00c7_5460, ragdoll_motion::init_grab_ik(Ptr) -> u8))
        .goes_by_address(MOTION_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_init_grab_ik_looks_the_six_bones_up_and_clears_the_entries(e),
            1 => prepare_init_grab_ik_without_the_flag_or_a_skeleton_skips_the_lookups(e, 0),
            2 => prepare_init_grab_ik_without_the_flag_or_a_skeleton_skips_the_lookups(e, 1),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x00cd_d390])
        .run()
        .assert_same();
}

#[test]
fn motion_un_fix() {
    Diff::new(entry!(
        0x00c8_eb20,
        ragdoll_motion::un_fix(Ptr<BhkRigidBody>, bool)
    ))
    .goes_by_address(&[0x00c8_8990])
    .goes_by_address(MOTION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_un_fix_removes_constraints_in_the_world_and_adds_the_others(e, 0),
        1 => prepare_un_fix_removes_constraints_in_the_world_and_adds_the_others(e, 1),
        2 => prepare_un_fix_removes_constraints_in_the_world_and_adds_the_others(e, 2),
        3 => prepare_un_fix_removes_constraints_in_the_world_and_adds_the_others(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn motion_copy_pose_to_3d() {
    Diff::new(entry!(
        0x00c7_d3b0,
        ragdoll_motion::copy_pose_to_3d(u32, u32, Ptr, u32, u32)
    ))
    .goes_by_address(MOTION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_copy_pose_to_3d_reports_a_moved_object_and_forces_the_motion_type(e, 0),
        1 => prepare_copy_pose_to_3d_reports_a_moved_object_and_forces_the_motion_type(e, 1),
        2 => prepare_copy_pose_to_3d_reports_a_moved_object_and_forces_the_motion_type(e, 2),
        3 => prepare_copy_pose_to_3d_reports_a_moved_object_and_forces_the_motion_type(e, 3),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00c8_02d0, 0x00c8_0330, 0x00c6_a350])
    .run()
    .assert_same();
}

#[test]
fn motion_collect_typed_items() {
    Diff::new(entry!(
        0x00c7_a990,
        ragdoll_motion::collect_typed_items(u32, u32, u32)
    ))
    .goes_by_address(MOTION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_collect_typed_items_collects_the_node_value_and_the_items_of_the_wanted_type(
            e, 0,
        ),
        1 => prepare_collect_typed_items_collects_the_node_value_and_the_items_of_the_wanted_type(
            e, 1,
        ),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn motion_init_look_ik() {
    Diff::new(entry!(0x00c7_de60, ragdoll_motion::init_look_ik(Ptr, u32)))
        .goes_by_address(MOTION_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_nothing_happens_without_the_enable_byte(e),
            1 => prepare_a_failed_bone_lookup_only_stores_the_answer(e),
            2 => prepare_without_the_look_byte_only_the_flag_and_the_answer_are_stored(e),
            3 => prepare_the_two_bone_skeleton_and_the_pose_are_built(e),
            4 => prepare_an_existing_share_object_keeps_its_skeleton(e),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x00cd_a110, 0x00cd_a340])
        .run()
        .assert_same();
}

#[test]
fn motion_get_aabb() {
    Diff::new(entry!(
        0x00c8_e670,
        ragdoll_motion::get_aabb(Ptr<BhkRigidBody>, Ptr)
    ))
    .goes_by_address(MOTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_get_aabb_asks_the_shape_with_the_transform_or_transforms_the_default_box(e, 0),
        1 => prepare_get_aabb_asks_the_shape_with_the_transform_or_transforms_the_default_box(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn motion_load_binary() {
    Diff::new(entry!(
        0x00c8_ea30,
        ragdoll_motion::load_binary(Ptr<BhkRigidBody>, u32)
    ))
    .goes_by_address(&[0x0062_ab20])
    .goes_by_address(&[0x00c9_d4f0])
    .goes_by_address(MOTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_load_binary_limits_the_velocity_and_fixes_massless_bodies(e, 0),
        1 => prepare_load_binary_limits_the_velocity_and_fixes_massless_bodies(e, 1),
        2 => prepare_load_binary_limits_the_velocity_and_fixes_massless_bodies(e, 2),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00a6_4670])
    .run()
    .assert_same();
}

#[test]
fn motion_copy_cinfo() {
    Diff::new(entry!(
        0x00c8_cfd0,
        ragdoll_motion::copy_cinfo(Ptr<BhkRigidBody>, Ptr<BhkRigidBodyCinfo>)
    ))
    .goes_by_address(&[0x0057_7b50])
    .goes_by_address(MOTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_copy_cinfo_reads_the_motion_and_the_velocity_limits(e, 0),
        1 => prepare_copy_cinfo_reads_the_motion_and_the_velocity_limits(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00c8_cd20])
    .goes_by_address(&[0x00c8_6430])
    .run()
    .assert_same();
}

#[test]
fn motion_convert_bone_transforms() {
    Diff::new(entry!(
        0x00c7_5b40,
        ragdoll_motion::convert_bone_transforms(Ptr)
    ))
    .goes_by_address(MOTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| {
        prepare_convert_bone_transforms_converts_each_bone_transform_and_scales_its_point(e)
    })
    .run()
    .assert_same();
}

#[test]
fn motion_load_cinfo() {
    Diff::new(entry!(
        0x00c8_f6e0,
        ragdoll_motion::load_cinfo(Ptr<BhkRigidBody>, u32) -> u32
    ))
    .goes_by_address(MOTION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_load_cinfo_uses_the_serializable_loader_for_new_streams(e),
        1 => prepare_load_cinfo_converts_an_old_cinfo_and_reports_it(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00c8_7710])
    .run()
    .assert_same();
}

#[test]
fn motion_accumulate_mass_centre() {
    Diff::new(entry!(
        0x00c8_e800,
        ragdoll_motion::accumulate_mass_centre(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(&[0x0062_ab20])
    .goes_by_address(MOTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_accumulate_mass_centre_accumulates_the_mass_weighted_centre(e, 0),
        1 => prepare_accumulate_mass_centre_accumulates_the_mass_weighted_centre(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn motion_fix() {
    Diff::new(entry!(0x00c8_f080, ragdoll_motion::fix(Ptr<BhkRigidBody>)))
        .goes_by_address(MOTION_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_fix_replaces_constraints_by_fixed_constraints(e, 0),
            1 => prepare_fix_replaces_constraints_by_fixed_constraints(e, 1),
            2 => prepare_fix_replaces_constraints_by_fixed_constraints(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn motion_drive_to_pose() {
    Diff::new(entry!(0x00c7_a410, ragdoll_motion::drive_to_pose(u32, u32)))
        .goes_by_address(MOTION_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_drive_to_pose_decomposes_kind_two_and_targets_kind_seven(e))
        .run()
        .assert_same();
}

#[test]
fn motion_add() {
    Diff::new(entry!(
        0x00c8_db50,
        ragdoll_motion::add(Ptr<BhkRigidBody>, u32) -> bool
    ))
    .goes_by_address(MOTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_add_adds_the_items_after_the_base_add(e, 0),
        1 => prepare_add_adds_the_items_after_the_base_add(e, 1),
        2 => prepare_add_adds_the_items_after_the_base_add(e, 2),
        3 => prepare_add_adds_the_items_after_the_base_add(e, 3),
        4 => prepare_add_removes_an_unwanted_object_and_records_the_world(e, 0),
        5 => prepare_add_removes_an_unwanted_object_and_records_the_world(e, 1),
        6 => prepare_add_removes_an_unwanted_object_and_records_the_world(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn motion_disable_ragdoll_anim() {
    Diff::new(entry!(
        0x00c7_c150,
        ragdoll_motion::disable_ragdoll_anim(Ptr, u8)
    ))
    .goes_by_address(MOTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_disable_ragdoll_anim_resets_the_state_and_clears_the_bone_flags(e, 0),
        1 => prepare_disable_ragdoll_anim_resets_the_state_and_clears_the_bone_flags(e, 1),
        2 => prepare_disable_ragdoll_anim_on_ragdoll_seam(e, 0),
        3 => prepare_disable_ragdoll_anim_on_ragdoll_seam(e, 1),
        4 => prepare_disable_ragdoll_anim_on_ragdoll_seam(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn motion_copy_members() {
    Diff::new(entry!(
        0x00c8_f2a0,
        ragdoll_motion::copy_members(Ptr<BhkRigidBody>, Ptr<BhkRigidBody>, Ptr)
    ))
    .goes_by_address(MOTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_copy_members_copies_the_cinfo_flags_and_cloned_items(e, 0),
        1 => prepare_copy_members_copies_the_cinfo_flags_and_cloned_items(e, 1),
        2 => prepare_copy_members_copies_the_cinfo_flags_and_cloned_items(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn motion_copy_pose_to_3d_rec() {
    Diff::new(entry!(
        0x00c7_bcb0,
        ragdoll_motion::copy_pose_to_3d_rec(u32, u32, Ptr)
    ))
    .goes_by_address(MOTION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_copy_pose_to_3d_rec_copies_the_transforms_of_each_found_node(e, 0),
        1 => prepare_copy_pose_to_3d_rec_copies_the_transforms_of_each_found_node(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn motion_collect_collision_nodes() {
    Diff::new(entry!(0x00c7_b4f0, ragdoll_motion::collect_collision_nodes(Ptr, u32, u32, u32)))
       .goes_by_address(MOTION_CALLS)
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0])])
       .max_calls(4096)
       .setup(|e,_| prepare_collect_collision_nodes_records_the_node_and_the_children_that_have_a_collision_object(e))
       .goes_by_address(&[0x00c8_02d0, 0x00c7_4990])
       .run().assert_same();
}

#[test]
fn motion_create_skeleton_pose() {
    Diff::new(entry!(
        0x00c7_e3b0,
        ragdoll_motion::create_skeleton_pose(Ptr)
    ))
    .goes_by_address(MOTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_create_skeleton_pose_builds_the_skeleton_and_the_pose_from_the_bone_records(
            e, 0,
        ),
        1 => prepare_create_skeleton_pose_builds_the_skeleton_and_the_pose_from_the_bone_records(
            e, 1,
        ),
        2 => prepare_create_skeleton_pose_keeps_an_existing_skeleton(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00c8_02d0, 0x00cd_a110, 0x00aa_10f0, 0x00b6_01a0])
    .run()
    .assert_same();
}

#[test]
fn motion_set_sg_pose_local_space() {
    Diff::new(entry!(
        0x00c7_9a50,
        ragdoll_motion::set_sg_pose_local_space(Ptr)
    ))
    .goes_by_address(MOTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| {
        prepare_set_sg_pose_local_space_composes_flagged_bones_and_stores_the_body_transforms(e)
    })
    .goes_by_address(&[0x00cd_a690])
    .run()
    .assert_same();
}

#[test]
fn motion_do_grab_ik() {
    Diff::new(entry!(0x00c7_51f0, ragdoll_motion::do_grab_ik(Ptr, u32)))
        .goes_by_address(&[0x00c7_f840])
        .goes_by_address(MOTION_CALLS)
        .goes_by_address(&[0x00c7_4ed0])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_do_grab_ik_replaces_the_vectors_and_solves_with_the_record(e),
            1 => prepare_do_grab_ik_blends_towards_the_new_vectors_when_the_weight_is_positive(e),
            2 => prepare_do_grab_ik_releases_a_held_entry_whose_weight_falls_below_the_limit(e),
            3 => prepare_do_grab_ik_keeps_solving_a_held_entry_above_the_limit(e),
            4 => prepare_do_grab_ik_only_steps_the_active_entries(e, 0),
            5 => prepare_do_grab_ik_only_steps_the_active_entries(e, 1),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x00cd_bae0])
        .run()
        .assert_same();
}

#[test]
fn motion_update_ragdoll_rigid_bodies() {
    Diff::new(entry!(0x00c7_d030, ragdoll_motion::update_ragdoll_rigid_bodies(Ptr, u32)))
       .goes_by_address(MOTION_CALLS)
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2,3,4,5,6])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_update_ragdoll_rigid_bodies_maps_the_local_pose_and_applies_it_in_mode_one(e, 0),
1=>prepare_update_ragdoll_rigid_bodies_maps_the_local_pose_and_applies_it_in_mode_one(e, 1),
2=>prepare_update_ragdoll_rigid_bodies_copies_a_given_pose_and_handles_the_flags(e, 0),
3=>prepare_update_ragdoll_rigid_bodies_copies_a_given_pose_and_handles_the_flags(e, 1),
4=>prepare_update_ragdoll_rigid_bodies_mode_two_drives_the_controller_and_checks_the_bodies(e, 0),
5=>prepare_update_ragdoll_rigid_bodies_mode_two_drives_the_controller_and_checks_the_bodies(e, 1),
6=>prepare_update_ragdoll_rigid_bodies_mode_two_drives_the_controller_and_checks_the_bodies(e, 2),
_=>unreachable!(),
})
       .goes_by_address(&[0x00ce_3a00, 0x00ce_1ad0, 0x00cd_b7c0])
       .run().assert_same();
}

#[test]
fn motion_do_ragdoll_anim() {
    Diff::new(entry!(
        0x00c7_d630,
        ragdoll_motion::do_ragdoll_anim(Ptr, u32)
    ))
    .goes_by_address(MOTION_CALLS)
    .goes_by_address(&[0x00c7_4ed0, UPDATE_SYNC_TRANSFORM])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_do_ragdoll_anim_clears_the_flags_when_nothing_needs_the_pose(e, 0),
        1 => prepare_do_ragdoll_anim_clears_the_flags_when_nothing_needs_the_pose(e, 1),
        2 => prepare_do_ragdoll_anim_builds_the_transform_and_runs_the_enabled_passes(e),
        3 => {
            prepare_do_ragdoll_anim_runs_the_local_pose_passes_when_the_controller_is_not_frozen(e)
        }
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn motion_init_bone_params() {
    Diff::new(entry!(0x00c7_9340, ragdoll_motion::init_bone_params(Ptr, u32, u32, u32) -> bool))
        .goes_by_address(MOTION_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_a_missing_bone_only_clears_the_byte(e),
            1 => prepare_a_missing_parent_stores_the_index_and_stops(e),
            2 => prepare_the_bone_and_parent_axes_are_turned_by_their_quaternions(e),
            3 => prepare_the_world_transform_is_multiplied_and_converted(e),
            4 => prepare_a_flagged_parent_uses_the_calculated_transform(e),
            5 => prepare_the_first_record_takes_the_vectors_of_the_extra_object(e, 0),
            6 => prepare_the_first_record_takes_the_vectors_of_the_extra_object(e, 1),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x00cd_a180, 0x00cd_d390])
        .run()
        .assert_same();
}

#[test]
fn motion_get_sg_pose_local_space() {
    Diff::new(entry!(
        0x00c7_9680,
        ragdoll_motion::get_sg_pose_local_space(Ptr)
    ))
    .goes_by_address(MOTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| {
        prepare_get_sg_pose_local_space_converts_the_bodies_and_composes_flagged_children(e)
    })
    .goes_by_address(&[0x00cd_a340])
    .run()
    .assert_same();
}

#[test]
fn motion_do_pose_matching() {
    Diff::new(entry!(
        0x00c7_ba50,
        ragdoll_motion::do_pose_matching(Ptr, u32, u32, u32)
    ))
    .goes_by_address(MOTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_do_pose_matching_waits_until_the_timer_or_the_distance_asks_for_a_run(e, 0),
        1 => prepare_do_pose_matching_waits_until_the_timer_or_the_distance_asks_for_a_run(e, 1),
        2 => prepare_do_pose_matching_waits_until_the_timer_or_the_distance_asks_for_a_run(e, 2),
        3 => prepare_do_pose_matching_applies_the_best_candidate_and_renews_the_timer(e, 0),
        4 => prepare_do_pose_matching_applies_the_best_candidate_and_renews_the_timer(e, 1),
        5 => prepare_do_pose_matching_without_a_new_best_candidate_resets_the_mode(e, 0),
        6 => prepare_do_pose_matching_without_a_new_best_candidate_resets_the_mode(e, 1),
        7 => prepare_do_pose_matching_applies_a_stored_index_first(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00ce_18f0, 0x00ce_11f0])
    .goes_by_address(&[0x00aa_4d80])
    .run()
    .assert_same();
}

#[test]
fn motion_destroy_controller_members() {
    Diff::new(entry!(
        0x00c7_d900,
        ragdoll_motion::destroy_controller_members(Ptr)
    ))
    .goes_by_address(&[0x00e9_1fd0])
    .goes_by_address(MOTION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_destroy_controller_members_destroys_the_members_in_order(e))
    .goes_by_address(&[0x00cd_b6f0])
    .run()
    .assert_same();
}

#[test]
fn motion_initialize_rigid_body() {
    Diff::new(entry!(
        0x00c8_d650,
        ragdoll_motion::initialize_rigid_body(Ptr<BhkRigidBody>, Ptr<BhkRigidBodyCinfo>)
    ))
    .goes_by_address(&[0x0057_7b50])
    .goes_by_address(MOTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_init_clamps_the_cinfo_and_keeps_a_keyframed_motion_for_later(e),
        1 => prepare_init_picks_the_quality_of_a_dynamic_body_from_its_box(e, 0),
        2 => prepare_init_picks_the_quality_of_a_dynamic_body_from_its_box(e, 1),
        3 => prepare_init_picks_the_quality_of_a_dynamic_body_from_its_box(e, 2),
        4 => prepare_init_picks_the_quality_of_a_dynamic_body_from_its_box(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn motion_check_mappers_for_warnings() {
    Diff::new(entry!(0x00c7_9e20, ragdoll_motion::check_mappers_for_warnings(Ptr) -> bool))
        .goes_by_address(&[0x00cc_0320])
        .goes_by_address(MOTION_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_check_mappers_for_warnings_answers_true_without_mappers(e, 0),
            1 => prepare_check_mappers_for_warnings_answers_true_without_mappers(e, 1),
            2 => prepare_check_mappers_for_warnings_answers_true_without_mappers(e, 2),
            3 => prepare_check_mappers_for_warnings_logs_misaligned_first_mapper_records(e, 0),
            4 => prepare_check_mappers_for_warnings_logs_misaligned_first_mapper_records(e, 1),
            5 => prepare_check_mappers_for_warnings_logs_misaligned_first_mapper_records(e, 2),
            6 => {
                prepare_check_mappers_for_warnings_walks_the_type_chain_for_the_second_mapper(e, 0)
            }
            7 => {
                prepare_check_mappers_for_warnings_walks_the_type_chain_for_the_second_mapper(e, 1)
            }
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn motion_init_pose_matching() {
    Diff::new(entry!(
        0x00c7_b1f0,
        ragdoll_motion::init_pose_matching(Ptr, u32, u16, u16, u16)
    ))
    .goes_by_address(MOTION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_init_pose_matching_builds_the_matching_object_and_adds_each_candidate_pose(e),
        1 => {
            prepare_init_pose_matching_does_nothing_when_all_bones_are_given_and_it_is_not_powered(
                e, 0,
            )
        }
        2 => {
            prepare_init_pose_matching_does_nothing_when_all_bones_are_given_and_it_is_not_powered(
                e, 1,
            )
        }
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00cd_d390])
    .goes_by_address(&[0x00ce_1420])
    .run()
    .assert_same();
}

#[test]
fn motion_get_viewer_strings() {
    Diff::new(entry!(
        0x00c8_f870,
        ragdoll_motion::get_viewer_strings(Ptr<BhkRigidBody>, Ptr)
    ))
    .goes_by_address(MOTION_CALLS)
    .translation_calls_plainly(&[0x00c8_d0d0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_get_viewer_strings_describes_the_body_and_its_actions(e))
    .goes_by_address(&[
        0x00a7_d330,
        0x00a7_d510,
        0x00a7_d550,
        0x00a7_d5e0,
        0x00c9_d6b0,
    ])
    .goes_by_address(&[0x00c8_ee20, 0x00c8_d4a0])
    .run()
    .assert_same();
}

#[test]
fn motion_do_foot_ik() {
    Diff::new(entry!(0x00c7_6350, ragdoll_motion::do_foot_ik(Ptr, u32)))
        .goes_by_address(MOTION_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => {
                prepare_do_foot_ik_lifts_the_root_runs_the_solver_per_foot_and_blends_the_offset(e)
            }
            1 => prepare_do_foot_ik_limits_and_blends_the_foot_rotation(e, 0),
            2 => prepare_do_foot_ik_limits_and_blends_the_foot_rotation(e, 1),
            3 => prepare_do_foot_ik_limits_the_offset_and_counts_down_the_decay(e, 0),
            4 => prepare_do_foot_ik_limits_the_offset_and_counts_down_the_decay(e, 1),
            5 => prepare_do_foot_ik_limits_the_offset_and_counts_down_the_decay(e, 2),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x00cd_a180])
        .run()
        .assert_same();
}

#[test]
fn motion_do_ragdoll_feedback() {
    Diff::new(entry!(
        0x00c7_c870,
        ragdoll_motion::do_ragdoll_feedback(Ptr)
    ))
    .goes_by_address(MOTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_do_ragdoll_feedback_blends_the_listed_bodies_and_maps_the_poses(e),
        1 => prepare_do_ragdoll_feedback_switches_the_feedback_off_when_the_time_is_up(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00ce_18f0, 0x00ce_3a00])
    .goes_by_address(&[0x00aa_4d80])
    .run()
    .assert_same();
}

#[test]
fn motion_set_ragdoll_feedback_active() {
    Diff::new(entry!(
        0x00c7_b6a0,
        ragdoll_motion::set_ragdoll_feedback_active(Ptr, u8)
    ))
    .goes_by_address(MOTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_set_ragdoll_feedback_active_needs_the_feedback_flag(e, 0),
        1 => prepare_set_ragdoll_feedback_active_needs_the_feedback_flag(e, 1),
        2 => prepare_set_ragdoll_feedback_active_restarts_the_timer_when_it_is_already_on(e),
        3 => prepare_set_ragdoll_feedback_active_stores_the_poses_and_switches_the_motion_types(e),
        4 => prepare_set_ragdoll_feedback_active_switches_back_when_it_is_turned_off(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00aa_4d80])
    .run()
    .assert_same();
}

#[test]
fn motion_update_debug_lines() {
    Diff::new(entry!(
        0x00c7_cb50,
        ragdoll_motion::update_debug_lines(Ptr, u32)
    ))
    .goes_by_address(MOTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => {
            prepare_update_debug_lines_does_nothing_without_the_owner_or_when_the_entry_is_flagged(
                e, 0,
            )
        }
        1 => {
            prepare_update_debug_lines_does_nothing_without_the_owner_or_when_the_entry_is_flagged(
                e, 1,
            )
        }
        2 => prepare_update_debug_lines_places_the_bone_lines_and_colours_them(e, 0),
        3 => prepare_update_debug_lines_places_the_bone_lines_and_colours_them(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00ce_18f0])
    .run()
    .assert_same();
}

#[test]
fn motion_init_foot_ik() {
    Diff::new(entry!(0x00c7_c3a0, ragdoll_motion::init_foot_ik(Ptr, u32)))
        .goes_by_address(MOTION_CALLS)
        .goes_by_address(&[0x00c7_7ac0])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_init_foot_ik_builds_one_element_per_foot_name(e),
            1 => prepare_init_foot_ik_gives_the_solver_the_ray_lengths_of_the_exe(e),
            2 => prepare_init_foot_ik_destroys_the_elements_when_one_foot_fails(e),
            3 => prepare_init_foot_ik_stops_without_names_flag_or_record(e, 0),
            4 => prepare_init_foot_ik_stops_without_names_flag_or_record(e, 1),
            5 => prepare_init_foot_ik_stops_without_names_flag_or_record(e, 2),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x00c8_02d0, 0x00cd_d390])
        .goes_by_address(&[0x00cd_8920, 0x00cd_8820])
        .run()
        .assert_same();
}

#[test]
fn motion_initialize_controller() {
    Diff::new(entry!(
        0x00c7_e9a0,
        ragdoll_motion::initialize_controller(Ptr, u32, u32)
    ))
    .goes_by_address(MOTION_CALLS)
    .translation_calls_plainly(&[0x00c7_4910])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_bhk_ragdoll_controller_init_builds_the_skeleton_instance_and_mappings(e),
        1 => {
            prepare_bhk_ragdoll_controller_init_releases_grown_arrays_when_reordering_answers_one(e)
        }
        2 => prepare_bhk_ragdoll_controller_init_keeps_existing_data(e),
        3 => prepare_bhk_ragdoll_controller_init_skips_the_rotation_without_a_cast_object(e),
        4 => prepare_bhk_ragdoll_controller_init_allocates_the_share_data(e, 0),
        5 => prepare_bhk_ragdoll_controller_init_allocates_the_share_data(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00c8_02d0, 0x00ce_5310])
    .goes_by_address(&[0x00a5_d3a0])
    .goes_by_address(&[
        0x00ce_a030,
        0x00ce_b2c0,
        0x00ce_a810,
        0x00cd_b400,
        0x00ce_61c0,
    ])
    .goes_by_address(&[0x00b5_82b0])
    .goes_by_address(&[0x0062_4ad0])
    .run()
    .assert_same();
}
