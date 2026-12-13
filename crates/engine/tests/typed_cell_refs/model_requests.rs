use engine_core::abi::RetVal;
use engine_core::typed::diff::{Case, Diff, Input};

use engine_core::{args, entry, Engine, Ptr, Ret};
use engine_typed::cell_refs::model_requests;
use model_requests::{
    BackgroundCloneThread, IOTask, KFModel, Model, ModelLoader, QueuedChildren, QueuedFileLoad,
    QueuedHelmet, QueuedKF, QueuedMagicItem, QueuedModel, QueuedReference, QueuedTexture,
    QueuedTreeBillboard, TreeBillboardData,
};

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const ACTOR_GET_CURRENT_WEAPON: u32 = 0x008a_1710;
const ACTOR_GET_SEX: u32 = 0x0087_f4c0;
const ADD_KF_ANSWER: u32 = SCRATCH + 0x24;
const ADD_KF_MODEL: u32 = 0x0044_7040;
const ADD_ROOT_IDLE_ARRAY: u32 = 0x0060_0170;
const ANIMATION_TEST: u32 = 0x005f_26c0;
const ANIM_IDLE_LOADED: u32 = 0x0049_6cd0;
const ANIM_IDLE_MAP_CONSTRUCT: u32 = 0x0044_ba10;
const ANIM_MAP_OBJECT: u32 = LOADER + 0x400;
const ANIM_MAP_SLOT: u32 = 0x0ff0_0121;
const ANIM_MAP_VTABLE: u32 = 0x0ff6_2000;
const ANSWERS_NO: u32 = 0x0ff0_0000;
const ANSWERS_YES: u32 = 0x0ff0_0001;
const ANSWER_A: u32 = 0x0ff0_0100;
const ANSWER_B: u32 = 0x0ff0_0101;
const APPLY_ANSWER: u32 = HELMET_DATA + 0x100;
const ARRAY_ELEMENT_ADDRESS: u32 = 0x0087_7a30;
const ARRAY_SIZE: u32 = 0x0065_8930;
const ASSOCIATED_ITEM_COUNT_DOWN: u32 = 0x0040_8790;
const ASSOCIATED_ITEM_IS_LOADED: u32 = 0x0040_8880;
const ASSOCIATED_ITEM_IS_QUEUED: u32 = 0x0040_88a0;
const ATTACH_HOOK: u32 = 0x0ff0_0134;
const ATTACH_TASK_QUEUE_CONSTRUCT: u32 = 0x0044_b500;
const BACKGROUND_CLONE_QUEUE_ADD: u32 = 0x0044_2580;
const BIPED_ANIM_ATTACH_HELMET: u32 = 0x004a_eb20;
const BIPED_ANIM_CLONE_HELMET: u32 = 0x004a_e910;
const BIPED_ANIM_LOAD_FACE_GEN_MODEL: u32 = 0x004a_e790;
const BIPED_ANIM_SLOT_IN_USE: u32 = 0x004a_e8a0;
const BIPED_NODE: u32 = 0x6a01;
const BOUND_RADIUS: u32 = 0x0084_d030;
const BS_STREAM_LOAD: u32 = 0x00c3_a8a0;
const BS_STREAM_VTABLE: u32 = 0x0101_6904;
const BUILD_DEFAULT_MODEL_LIST: u32 = 0x0060_af90;
const BUILD_DISTANT_3D: u32 = 0x0051_cba0;
const BUILD_FILE_LIST: u32 = 0x00af_e420;
const BYTE_AT_0: u32 = 0x0093_73f0;
const CAST_RESULT_POINTER: u32 = 0x0053_7bd0;
const CELL_COUNT_SETTING: u32 = 0x011c_63cc;
const CHECK_FINISHED: u32 = 0x0ff0_0103;
const CHILD_IDLE_DIRECTORY: u32 = 0x0101_6f58;
const CHILD_MARKED_SLOT: u32 = 0x0ff0_0130;
const CHILD_SET_PART_SLOT: u32 = 0x0ff0_0131;
const CHILD_VTABLE: u32 = 0x0ff7_1000;
const CLONE_ANSWERS: u32 = HELMET_DATA;
const CLONE_QUEUE_CONSTRUCT: u32 = 0x0044_b350;
const CLONE_QUEUE_POP: u32 = 0x0044_9280;
const CONTEXT: u32 = 0x31;
const COUNT_UNLOADED_ASSOCIATED_ITEM: u32 = 0x0040_ab50;
const CREATE_BILLBOARD_INSTANCES: u32 = 0x00b5_9ae0;
const CREATE_DEEP_COPY: u32 = 0x00a5_d510;
const CREATE_TEXTURE_FROM_FILE: u32 = 0x00a5_fe30;
const CREATE_TEXTURE_FROM_FIXED_NAME: u32 = 0x00a6_1040;
const DATA_HANDLER: u32 = 0x011d_df38;
const DATA_HANDLER_FLAG_BIT_2: u32 = 0x0042_ce10;
const DATA_HANDLER_GET_ADDON_NODE: u32 = 0x0046_17e0;
const DATA_MESHES_DIRECTORY: u32 = 0x0101_70c4;
const DATA_PREFIX: u32 = 0x0101_6fb4;
const DEATH_FILE: u32 = 0x0101_6f74;
const DEFAULT_TEXTURE_SETTING: u32 = 0x011f_4748;
const DESTRUCTIBLE_QUEUE_FILES: u32 = 0x0047_7640;
const DYNAMIC_CAST: u32 = 0x0065_3270;
const EDITOR_SLOT: u32 = 0x0ff0_0020;
const EDITOR_VTABLE: u32 = 0x0ff1_6000;
const EFFECT_ASSOCIATED_ITEM: u32 = 0x005f_5f80;
const EFFECT_COUNT_DOWN: u32 = 0x0040_8970;
const EFFECT_IS_QUEUED: u32 = 0x0040_8a20;
const EFFECT_ITEM_SETTING: u32 = 0x0082_5c00;
const EFFECT_SETTING_HAS_FLAG: u32 = 0x0040_3e60;
const EFFECT_SETTING_IN_TABLE: u32 = 0x0040_64b0;
const EMPTY_FUNCTION: u32 = 0x0040_fbe0;
const EMPTY_MAP_VTABLE: u32 = 0x0ff2_1000;
const ENVIRONMENT_MAP_SUFFIX: u32 = 0x0101_6838;
const EXTRA_GET_DECAL_REFS: u32 = 0x0041_f050;
const FACE_ANSWERS: u32 = HELMET_DATA + 0x80;
const FACE_GEN_CACHE_LOOKUP: u32 = 0x0065_02f0;
const FACE_GEN_GET_AS_EGM_FILE: u32 = 0x0065_3520;
const FACE_GEN_GET_AS_TRI_FILE: u32 = 0x0065_36d0;
const FACE_GEN_GET_MODEL_CACHE: u32 = 0x0065_2110;
const FACE_GEN_MODEL_APPLY_COORDS: u32 = 0x0065_a970;
const FACE_GEN_SECTION_ENTER: u32 = 0x0065_2140;
const FACE_GEN_SECTION_LEAVE: u32 = 0x0065_2190;
const FADE_CAST: u32 = 0x0ff0_0114;
const FADE_NODE_SET_RANGE: u32 = 0x00b4_dfd0;
const FADE_RANGE_SCALE_SETTING: u32 = 0x011c_3bb8;
const FEMALE_IDLE_DIRECTORY: u32 = 0x0101_6f38;
const FILE_DELETE: u32 = 0x0ff0_0100;
const FILE_ENTRY_GET_SIZE: u32 = 0x0062_a100;
const FILE_INDEX_OF_KIND: u32 = 0x0044_9050;
const FILE_MAP_ADD_LOADED_FILE: u32 = 0x0044_8330;
const FILE_MAP_ADD_QUEUED_TEXTURE: u32 = 0x0044_8ed0;
const FILE_MAP_OWNER: u32 = 0x011c_3b3c;
const FILE_MAP_REMOVE_LOADED_FILE: u32 = 0x0044_8370;
const FILE_MAP_REMOVE_QUEUED_TEXTURE: u32 = 0x0044_8f50;
const FILE_NAME_SLOT: u32 = 0x0ff0_0101;
const FILE_VTABLE: u32 = 0x0ff2_0000;
const FIND_FILE_ENTRY: u32 = 0x00af_6540;
const FIND_KF_ANSWER: u32 = SCRATCH + 0x20;
const FIND_KF_MODEL: u32 = 0x0044_83e0;
const FINISHED_COUNT_GETTER: u32 = 0x0044_edb0;
const FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;
const FIXED_STRING_DESTRUCT: u32 = 0x0043_81b0;
const FIXED_STRING_REFCOUNT: u32 = 0x0043_8210;
const FIXED_STRING_RELEASE: u32 = 0x0043_81d0;
const FORMAT_STRING: u32 = 0x0040_6d00;
const GEOMETRY_VTABLE: u32 = 0x0ff1_1000;
const GET_BIPED_TES_MODEL: u32 = 0x0048_1150;
const GET_BOUND_MAX: u32 = 0x0056_fc30;
const GET_DESTRUCTION_FORM: u32 = 0x0047_5400;
const GET_DISTANT_MODEL_NAME: u32 = 0x0048_9190;
const GET_PROPERTY: u32 = 0x00a5_9d30;
const GET_ROOT_FILENAME_LIST: u32 = 0x0060_0700;
const GUN_WOBBLE_FLAG: u32 = 0x0118_5520;
const HALF: u32 = 0x0101_1588;
const HAS_MORPHER_CONTROLLER: u32 = 0x004b_5bf0;
const HELMET_DATA: u32 = 0x0ff7_0000;
const HELMET_MAP_CONSTRUCT: u32 = 0x0044_be80;
const HELMET_MAP_OBJECT: u32 = LOADER + 0x500;
const HELMET_MAP_SLOT: u32 = 0x0ff0_0132;
const HELMET_MAP_VTABLE: u32 = 0x0ff7_2000;
const HELMET_ROTATION_ANGLE: u32 = 0x0101_6b78;
const HELMET_ROTATION_SETTING: u32 = 0x011d_5a44;
const HOLSTER_FORMAT: u32 = 0x0101_6f90;
const HOLSTER_INDEX_TABLE: u32 = 0x0118_a838;
const HOLSTER_PREFIX_TABLE: u32 = 0x0119_77a4;
const HURT_DIRECTORY: u32 = 0x0101_70f8;
const ICON_DIRECTORY: u32 = LOADER + 0x800;
const ICON_DIRECTORY_SLOT: u32 = 0x0ff0_0120;
const ICON_VTABLE: u32 = 0x0ff6_1000;
const IDLE_ANIMS_WORD: u32 = 0x0101_70ec;
const IDLE_MANAGER: u32 = 0x011c_b6a0;
const INTERLOCKED_COMPARE_EXCHANGE: u32 = 0x00fd_f1bc;
const IOMANAGER_ADD_POST_PROCESS_TASK: u32 = 0x0043_d690;
const IO_MANAGER: u32 = 0x0ff5_0000;
const IO_MANAGER_REGISTER_FIFTH: u32 = 0x004f_ebd0;
const IO_MANAGER_REGISTER_FIRST: u32 = 0x0057_bd60;
const IO_MANAGER_REGISTER_FOURTH: u32 = 0x004f_bf00;
const IO_MANAGER_REGISTER_SECOND: u32 = 0x004f_ebb0;
const IO_MANAGER_REGISTER_SIXTH: u32 = 0x008a_c890;
const IO_MANAGER_WAKE: u32 = 0x0044_adb0;
const IS_KIND_OF: u32 = 0x0065_32c0;
const JOB_FADE_NODE_SET_LOD_MULT_TYPE: u32 = 0x00b4_dec0;
const JOB_FORM_TYPE: u32 = 0x0040_1170;
const JOB_GET_LOD_MULT: u32 = 0x0045_c6b0;
const JOB_INTERLOCKED_DECREMENT: u32 = 0x0040_19a0;
const JOB_INTERLOCKED_INCREMENT: u32 = 0x0040_b460;
const JOB_MODEL_LOADER_FIND_MODEL: u32 = 0x0044_72a0;
const JOB_MODEL_POINTER_RELEASE: u32 = 0x0040_c110;
const JOB_NI_ALLOC: u32 = 0x00aa_13e0;
const JOB_NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;
const JOB_NI_POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const JOB_NI_POINTER_DESTRUCT: u32 = 0x0045_cec0;
const JOB_NI_POINTER_GET: u32 = 0x0055_9450;
const JOB_OBJECT_VTABLE: u32 = 0x0ff1_2000;
const JOB_QUEUED_FILE_ENTRY_CONSTRUCT: u32 = 0x00c3_ce60;
const JOB_QUEUED_FILE_ENTRY_DESTRUCT: u32 = 0x00c3_cea0;
const JOB_QUEUED_FILE_ENTRY_GET_FILE: u32 = 0x00c3_cff0;
const JOB_QUEUED_MODEL_GET_MODEL: u32 = 0x004a_8a90;
const JOB_QUEUE_TABLE_ADD: u32 = 0x0044_9210;
const JOB_QUEUE_TEXTURE_SET: u32 = 0x0059_30e0;
const JOB_REFERENCE_CELL: u32 = 0x008d_6f30;
const JOB_TASK_QUEUE: u32 = 0x0120_2d98;
const JOB_TASK_STATE_AT_LEAST_4: u32 = 0x0044_9110;
const JOB_TASK_STATE_IS_6: u32 = 0x0044_9130;
const JOB_TASK_VTABLE: u32 = 0x0ff1_1000;
const JOB_TES_GLOBAL: u32 = 0x011d_ea10;
const JOB_TES_MODEL_VTABLE: u32 = 0x0ff1_5000;
const KEY_COUNTER_FIRST: u32 = 0x0120_2d9c;
const KEY_COUNTER_SECOND: u32 = 0x0120_2da0;
const KF_ITERATOR_BASE_DESTRUCT: u32 = 0x0044_99a0;
const KF_LIST_MAP_OBJECT: u32 = LOADER + 0x600;
const KF_LIST_MAP_SLOT: u32 = 0x0ff0_0133;
const KF_LIST_MAP_VTABLE: u32 = 0x0ff7_3000;
const KF_MODEL_ADD_MANUAL_REFERENCE: u32 = 0x0043_be10;
const KF_MODEL_ANIMATION: u32 = 0x0055_85e0;
const KF_MODEL_DESTRUCTOR_BODY: u32 = 0x0043_b750;
const KF_MODEL_MAP_CONSTRUCT: u32 = 0x0044_96a0;
const KF_MODEL_OWNER_NUMBER: u32 = 0x005f_2420;
const KF_MODEL_PREPARE: u32 = 0x0043_bac0;
const KF_MODEL_REFERENCE_TOTAL: u32 = 0x0044_31b0;
const KF_MODEL_RELEASE: u32 = 0x0044_3240;
const KF_MODEL_SEQUENCE: u32 = 0x007f_a950;
const KF_POINTER_ASSIGN: u32 = 0x0044_b070;
const KF_POINTER_CONSTRUCT: u32 = 0x0044_afe0;
const KF_POINTER_RELEASE: u32 = 0x0044_b030;
const KF_TASK_VTABLE: u32 = 0x0ff6_0000;
const KF_WILDCARD: u32 = 0x0101_7124;
const KILL_EGT_DATA: u32 = 0x0061_3fd0;
const LINK_ID_SLOT: u32 = 0x0ff0_0116;
const LINK_STREAM_VTABLE: u32 = 0x0ff2_9000;
const LIST_BLOCK: u32 = 0x0ff6_4000;
const LIST_CLEAR: u32 = 0x0047_0470;
const LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const LIST_FIRST_NODE: u32 = 0x0050_0940;
const LIST_HEAD_OF_OBJECT: u32 = 0x0071_7e50;
const LIST_NEXT_NODE: u32 = 0x0072_6070;
const LIST_PUSH_BACK: u32 = 0x005a_e3d0;
const LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
const LOADED_AREA_MARGIN: u32 = 0x0101_6968;
const LOADED_FILE_CONSTRUCT: u32 = 0x0043_baf0;
const LOADED_FILE_MAP_CONSTRUCT: u32 = 0x0044_97c0;
const LOADED_FILE_POINTER_ASSIGN: u32 = 0x0044_b220;
const LOADER: u32 = 0x0ff6_3000;
const LOADER_QUEUED_TEXTURE: u32 = 0x0044_8f80;
const LOADING_FILE_NAME: u32 = 0x011f_94c0;
const LOAD_ANIM_GROUP: u32 = 0x005f_3a20;
const LOAD_KF_SEQUENCE: u32 = 0x004e_eb60;
const LOCAL_ROTATE_ADDRESS: u32 = 0x006a_9540;
const LOCOMOTION_DIRECTORY: u32 = 0x0101_7114;
const LOCOMOTION_HURT_KF_WILDCARD: u32 = 0x0101_70d4;
const LOCOMOTION_KF_WILDCARD: u32 = 0x0101_7100;
const LOG_MESSAGE: u32 = 0x005b_5e40;
const MAGIC_ITEM_FINISHED_LOADING: u32 = 0x0040_ab70;
const MAIN_LOOP_FLAG_OBJECT: u32 = 0x011d_df38;
const MALE_IDLE_DIRECTORY: u32 = 0x0101_6f1c;
const MAP_COUNT_ONE: u32 = 0x0ff0_0032;
const MAP_DELETE: u32 = 0x0ff0_0030;
const MAP_ITERATOR_IS_DONE: u32 = 0x006e_bde0;
const MAP_OBJECT: u32 = 0x0ff3_1000;
const MAP_REMOVE: u32 = 0x0ff0_0031;
const MAP_VTABLE: u32 = 0x0ff2_0000;
const MATCHES_PATTERN: u32 = 0x00af_3bd0;
const MEMORY_COPY: u32 = 0x0040_1460;
const MESHES_PREFIX: u32 = 0x0101_6fac;
const MESH_DATA_POINTER_ASSIGN: u32 = 0x0044_b300;
const MESH_DATA_POINTER_CONSTRUCT: u32 = 0x0044_b270;
const MESH_DATA_POINTER_DESTRUCT: u32 = 0x0044_b2c0;
const MODEL_DESTROY: u32 = 0x0043_acb0;
const MODEL_ITERATOR_BASE_DESTRUCT: u32 = 0x0044_9940;
const MODEL_LOADER: u32 = 0x011c_3b3c;
const MODEL_LOADER_ADD_MODEL: u32 = 0x0044_7010;
const MODEL_LOADER_BUILD_KF_FILE_LIST: u32 = 0x0044_7330;
const MODEL_LOADER_COPY_FILENAME_LIST: u32 = 0x0044_7850;
const MODEL_LOADER_FIND_LOADED_FILE: u32 = 0x0044_83a0;
const MODEL_LOADER_LOAD_FILE: u32 = 0x0044_7080;
const MODEL_LOADER_QUEUE_ANIMATIONS: u32 = 0x0044_5a10;
const MODEL_LOADER_QUEUE_EGM_FILE: u32 = 0x0044_7bf0;
const MODEL_LOADER_QUEUE_HELMET_MODEL: u32 = 0x0044_3dc0;
const MODEL_LOADER_QUEUE_KF: u32 = 0x0044_46a0;
const MODEL_LOADER_QUEUE_MODEL: u32 = 0x0044_3d30;
const MODEL_LOADER_QUEUE_MODEL_LIST: u32 = 0x0044_63b0;
const MODEL_LOADER_QUEUE_MODEL_WITH_ENTRY: u32 = 0x0044_42c0;
const MODEL_LOADER_QUEUE_REFERENCE_MODEL: u32 = 0x0044_4dc0;
const MODEL_LOADER_QUEUE_TEXTURE: u32 = 0x0044_3af0;
const MODEL_LOADER_QUEUE_TEXTURE_BY_NAME: u32 = 0x0044_36c0;
const MODEL_LOADER_QUEUE_TREE_MODEL: u32 = 0x0044_4540;
const MODEL_MAP_CONSTRUCT: u32 = 0x0044_92c0;
const MODEL_MAP_NEXT_ENTRY: u32 = 0x0044_c640;
const MODEL_NAME_LENGTH: u32 = 0x0048_cee0;
const MODEL_OBJECT_3D: u32 = 0x0043_b230;
const MODEL_REFERENCE_TOTAL: u32 = 0x0044_3190;
const MODEL_RELEASE: u32 = 0x0044_31f0;
const MODEL_TASK_VTABLE: u32 = 0x0ff2_5000;
const MTIDLE_FILE: u32 = 0x0101_6fa0;
const NAME_OBJECT_CONSTRUCT: u32 = 0x0040_37b0;
const NAME_OBJECT_DESTRUCT: u32 = 0x0040_37d0;
const NAME_OBJECT_STRING: u32 = 0x0040_8da0;
const NAME_SLOT: u32 = 0x0041_3f40;
const NI_AV_OBJECT_UPDATE: u32 = 0x00a5_9c60;
const NI_NODE_CONSTRUCT: u32 = 0x00a5_ecb0;
const NI_OBJECT_CLONE: u32 = 0x00a5_d680;
const NI_POINTER_ASSIGN_POINTER: u32 = 0x0092_c820;
const NI_STREAM_CONSTRUCT: u32 = 0x00a6_6150;
const NI_STREAM_DESTRUCT: u32 = 0x00a6_5300;
const NI_STREAM_SAVE_BINARY_U32: u32 = 0x0044_adf0;
const NO: u32 = 0x0ff0_0000;
const NODE_ADDON_INDEX: u32 = 0x009e_e040;
const NODE_CHILD_AT: u32 = 0x0043_b4a0;
const NODE_CHILD_COUNT: u32 = 0x0043_b480;
const NODE_VTABLE: u32 = 0x0ff1_0000;
const NORMALIZE_PATH: u32 = 0x00af_4200;
const NOTHING: u32 = 0x0ff0_0010;
const NPC_GET_FACE_COORD: u32 = 0x0060_3ad0;
const NPC_INIT_HEAD: u32 = 0x0060_7370;
const NPC_SETUP_HEAD: u32 = 0x0060_7420;
const OBJECT_DELETE: u32 = 0x0ff0_0113;
const OBJECT_IS_OF_TYPE: u32 = 0x0043_b300;
const OBJECT_POINTER_AT_B8: u32 = 0x0054_95f0;
const OBJECT_RELEASE: u32 = 0x0040_1970;
const OBJECT_VTABLE: u32 = 0x0ff2_7000;
const OPEN_FILE: u32 = 0x0ff4_0000;
const OTHER_VTABLE: u32 = 0x0ff1_3000;
const OUTPUT_MODEL_MAP_CONTENTS: u32 = 0x0044_3270;
const OVERRIDDEN_VISUAL_DISTANCE: u32 = 0x0079_2760;
const OWNER_OBJECT: u32 = 0x0ff3_0000;
const PART_IO_MANAGER: u32 = 0x0ff6_5000;
const PLAIN_VTABLE: u32 = 0x0ff1_2000;
const PLAYER: u32 = 0x7ee0_0001;
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
const POWER_ARMOR_HOLSTER_FORMAT: u32 = 0x0101_6f80;
const PREPARE_OBJECT: u32 = 0x00b5_7e30;
const PRIORITY: u8 = 7;
const PROPERTY_TYPE_FIRST: u32 = 0xb;
const PROPERTY_TYPE_SECOND_GETTER: u32 = 0x0070_2440;
const QUEUED_FACE_GEN_FROM_FILE: u32 = 0x0044_20b0;
const QUEUED_FACE_GEN_FROM_NAME: u32 = 0x0044_1f80;
const QUEUED_FACE_GEN_FROM_PAIR: u32 = 0x0044_2130;
const QUEUED_FILE_ADD_ADDITIONAL_PARENT: u32 = 0x00c3_c7e0;
const QUEUED_FILE_ADD_CHILD: u32 = 0x00c3_c700;
const QUEUED_FILE_CANCEL: u32 = 0x00c3_cb70;
const QUEUED_FILE_CHECK_FINISHED: u32 = 0x00c3_c930;
const QUEUED_FILE_DESTRUCT: u32 = 0x00c3_c620;
const QUEUED_FILE_ENTRY_FIND_FILE_ENTRY: u32 = 0x00c3_cf60;
const QUEUED_FILE_ENTRY_GENERATE_KEY: u32 = 0x00c3_d440;
const QUEUED_FILE_ENTRY_GET_DESCRIPTION: u32 = 0x00c3_d0e0;
const QUEUED_FILE_ENTRY_GET_FILE_ENTRY: u32 = 0x0055_b980;
const QUEUED_FILE_ENTRY_GET_FILE_NAME: u32 = 0x0045_cd60;
const QUEUED_FILE_ENTRY_SET_FILE_ENTRY: u32 = 0x00c3_cf40;
const QUEUED_FILE_ENTRY_SET_FILE_NAME: u32 = 0x00c3_cee0;
const QUEUED_FILE_POINTER_ASSIGN: u32 = 0x006f_74f0;
const QUEUED_FILE_SET_PARENT: u32 = 0x0044_3aa0;
const QUEUED_HEAD_FORMAT: u32 = 0x0101_6b30;
const QUEUED_HELMET_CONSTRUCT: u32 = 0x0043_ef10;
const QUEUED_HELMET_FORMAT: u32 = 0x0101_6b7c;
const QUEUED_KF_CONSTRUCT: u32 = 0x0043_e0f0;
const QUEUED_KF_DESTRUCT: u32 = 0x0043_e1b0;
const QUEUED_KF_FINISH: u32 = 0x0043_e4b0;
const QUEUED_KF_FROM_MODEL: u32 = 0x0043_e210;
const QUEUED_KF_QUEUE_ME: u32 = 0x0044_1e10;
const QUEUED_KF_RUN: u32 = 0x0043_e2a0;
const QUEUED_MODEL_CONSTRUCT: u32 = 0x0043_c6e0;
const QUEUED_MODEL_DESTRUCT: u32 = 0x0043_c830;
const QUEUED_MODEL_FINISH: u32 = 0x0043_d180;
const QUEUED_MODEL_FROM_MODEL: u32 = 0x0043_c960;
const QUEUED_MODEL_FROM_TES_MODEL: u32 = 0x0043_c890;
const QUEUED_MODEL_RUN: u32 = 0x0043_ccf0;
const QUEUED_MODEL_SET_FLAG_20: u32 = 0x0044_3ff0;
const QUEUED_MODEL_SET_FLAG_BIT_20: u32 = 0x0044_afb0;
const QUEUED_NAMED_FILE_CONSTRUCT: u32 = 0x0043_d540;
const QUEUED_PATH: u32 = SCRATCH + 0x40;
const QUEUED_REPLACEMENT_KF_CONSTRUCT: u32 = 0x0043_e8b0;
const QUEUED_REPLACEMENT_KF_LIST_VTABLE: u32 = 0x0101_6fc0;
const QUEUED_TEXTURE_FLAG_SET: u32 = 0x0043_c0d0;
const QUEUED_TEXTURE_FLAG_TEST: u32 = 0x0043_c3d0;
const QUEUED_TEXTURE_FROM_ENTRY: u32 = 0x0043_be60;
const QUEUED_TEXTURE_FROM_NAME: u32 = 0x0043_bd10;
const QUEUED_TEXTURE_FROM_TEXTURE: u32 = 0x0043_bef0;
const QUEUED_TEXTURE_STATE: u32 = 0x0043_c430;
const QUEUED_TREE_MODEL_CONSTRUCT: u32 = 0x0043_d850;
const QUEUE_ADD: u32 = 0x0ff0_0104;
const QUEUE_ME_HOOK: u32 = 0x0ff0_0110;
const QUEUE_NPC_FACE_GEN: u32 = 0x0065_7150;
const QUEUE_TASK_VTABLE: u32 = 0x0ff1_4000;
const QUEUE_VTABLE: u32 = 0x0ff2_3000;
const REFERENCE_BASE_FORM: u32 = 0x007a_f430;
const REFERENCE_EXTRA_LIST: u32 = 0x005d_43c0;
const REFERENCE_GET_TES_MODEL: u32 = 0x0057_1630;
const REFERENCE_HELMET_KEY: u32 = 0x0043_f010;
const REFERENCE_MAP_CONSTRUCT: u32 = 0x0044_b750;
const REFERENCE_SET_3D: u32 = 0x0057_0f70;
const REFERENCE_TASK_VTABLE: u32 = 0x0ff7_4000;
const REFERENCE_TEST_00564E60: u32 = 0x0056_4e60;
const REFERENCE_TEST_00564F00: u32 = 0x0056_4f00;
const REFERENCE_VTABLE: u32 = 0x0ff1_0000;
const REF_MAP_DELETE: u32 = 0x0ff0_0115;
const REF_MAP_VTABLE: u32 = 0x0ff2_8000;
const REMOVE_EDITOR_MARKERS: u32 = 0x004b_5d10;
const REMOVE_PROPERTY: u32 = 0x00a5_b230;
const REPLACEMENT_KF_LIST_MAP_CONSTRUCT: u32 = 0x0044_bbe0;
const ROOT_LIST_COUNT: u32 = 0xc;
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const SCRATCH: u32 = 0x011f_9100;
const SECOND_TYPE: u32 = 0x20;
const SETTING_BYTE_POINTER: u32 = 0x0040_8d60;
const SETTING_VALUE_POINTER: u32 = 0x0040_3e20;
const SET_AT: u32 = 0x0ff0_0010;
const SET_FLAG_BIT_1: u32 = 0x0044_ae20;
const SET_FLAG_BIT_10: u32 = 0x0044_af70;
const SET_FLAG_BIT_2: u32 = 0x0044_ae60;
const SET_FLAG_BIT_4: u32 = 0x0044_aea0;
const SET_FLAG_BIT_8: u32 = 0x0044_af30;
const SET_REFERENCE_ID_ON_SCENEGRAPH: u32 = 0x004b_6dc0;
const SET_STARTS_DEAD: u32 = 0x0056_5210;
const SHARED_PROPERTY_FIRST: u32 = 0x011f_4444;
const SHARED_PROPERTY_SECOND: u32 = 0x011f_4438;
const SIMPLE_LIST_IS_EMPTY: u32 = 0x0082_56d0;
const SINK_REPORT: u32 = 0x0ff0_0102;
const SINK_VTABLE: u32 = 0x0ff2_1000;
const SIN_COS: u32 = 0x0041_69a0;
const SKELETON_WORD: u32 = 0x0101_3458;
const SKINNED_NODE: u32 = 0x6a02;
const SLEEP: u32 = 0x0040_fca0;
const SLOT_A: u32 = 0x0ff0_0020;
const SLOT_B: u32 = 0x0ff0_0021;
const SLOT_C: u32 = 0x0ff0_0022;
const SLOT_D: u32 = 0x0ff0_0023;
const SMALL_RADIUS: u32 = 0x0101_6978;
const SPECIAL_ANIMS_DIRECTORY: u32 = 0x0101_6f0c;
const SPECIAL_REFERENCE: u32 = 0x011d_ea3c;
const SPLIT_FILE_PATH: u32 = 0x00af_d270;
const STRCHR: u32 = 0x00ec_7690;
const STREAM_FREE_ALL_OBJECTS: u32 = 0x00c3_b370;
const STREAM_LOADING_VTABLE: u32 = 0x0ff1_7000;
const STREAM_LOADS_A_NODE: u32 = 0x0ff0_0030;
const STREAM_NO_VTABLE: u32 = 0x0ff1_4000;
const STRING_APPEND: u32 = 0x0040_6d50;
const STRING_COUNTER: u32 = 0x0118_5700;
const STRNICMP: u32 = 0x00ec_7ec0;
const STRRCHR: u32 = 0x0040_ab30;
const STRSTR: u32 = 0x00ec_7750;
const TASKS_ADD_REFERENCE: u32 = 0x0092_c870;
const TASKS_ANIMATION_KF_LOADED: u32 = 0x0049_0fa0;
const TASKS_DATA_HANDLER: u32 = 0x011c_3f2c;
const TASKS_FIELD_AT_8: u32 = 0x0044_ddc0;
const TASKS_KF_ITERATOR_CONSTRUCT: u32 = 0x0044_9960;
const TASKS_KF_ITERATOR_DESTRUCT: u32 = 0x0044_3220;
const TASKS_LIST_DELETE: u32 = 0x0047_02f0;
const TASKS_LIST_NODE_ITEM_ADDRESS: u32 = 0x0068_15c0;
const TASKS_LOADED_FILE_POINTER_CONSTRUCT: u32 = 0x0044_b0c0;
const TASKS_LOADED_FILE_POINTER_DESTRUCT: u32 = 0x0044_b160;
const TASKS_LOADER: u32 = 0x011c_3b3c;
const TASKS_MEMORY_ALLOC: u32 = 0x0040_1000;
const TASKS_MEMORY_CONTEXT_ENTER: u32 = 0x0040_4eb0;
const TASKS_MEMORY_CONTEXT_LEAVE: u32 = 0x0040_4ee0;
const TASKS_MEMORY_FREE: u32 = 0x0040_1030;
const TASKS_MODEL_ITERATOR_CONSTRUCT: u32 = 0x0044_98e0;
const TASKS_MODEL_ITERATOR_DESTRUCT: u32 = 0x0044_31d0;
const TASKS_MODEL_LOADER_QUEUE_MODEL: u32 = 0x0044_4040;
const TASKS_MODEL_POINTER_ASSIGN: u32 = 0x0044_aed0;
const TASKS_QUEUED_FILE_CONSTRUCT: u32 = 0x00c3_c590;
const TASKS_SLOT_A: u32 = 0x7000_0001;
const TASKS_SLOT_B: u32 = 0x7000_0002;
const TASKS_SLOT_C: u32 = 0x7000_0003;
const TASKS_SPRINTF: u32 = 0x00ec_623a;
const TASKS_STRING_COPY: u32 = 0x0040_6d30;
const TASKS_STRLEN: u32 = 0x0044_a670;
const TASKS_TASK_POINTER_CONSTRUCT: u32 = 0x0052_8cb0;
const TASKS_TASK_POINTER_DESTRUCT: u32 = 0x0044_cbf0;
const TASKS_TASK_SET_DONE: u32 = 0x0044_9150;
const TASK_CHANGE_STATE: u32 = 0x0044_9190;
const TASK_CONSTRUCT_0043DB30: u32 = 0x0043_db30;
const TASK_CONSTRUCT_0043E580: u32 = 0x0043_e580;
const TASK_CONSTRUCT_0043EAF0: u32 = 0x0043_eaf0;
const TASK_GET_STATE: u32 = 0x0084_e3a0;
const TASK_QUEUE: u32 = 0x0120_2d98;
const TASK_STATE_IS_0: u32 = 0x0069_b080;
const TASK_THREAD_CONSTRUCT: u32 = 0x00c4_2dd0;
const TASK_THREAD_DESTRUCT: u32 = 0x00c4_2f00;
const TASK_VTABLE: u32 = 0x0ff2_2000;
const TESANIMATION_HAS_KF_FILES: u32 = 0x0047_fd90;
const TEST_FLAG_BIT_1: u32 = 0x0044_ae10;
const TEST_FLAG_BIT_10: u32 = 0x0044_af60;
const TEST_FLAG_BIT_2: u32 = 0x0044_ae50;
const TEST_FLAG_BIT_20: u32 = 0x0044_afa0;
const TEST_FLAG_BIT_4: u32 = 0x0044_ae90;
const TEST_FLAG_BIT_8: u32 = 0x0044_af20;
const TES_GLOBAL: u32 = 0x011d_ea10;
const TES_IS_CELL_LOADED: u32 = 0x0045_11e0;
const TES_LIST_SLOT: u32 = 0x0ff0_0112;
const TES_LOAD_REFERENCE: u32 = 0x0045_1ef0;
const TES_MODEL_NAME: u32 = 0x0000_7100;
const TES_MODEL_TEXTURE_BLOCK: u32 = 0x0048_d150;
const TES_MODEL_VTABLE: u32 = 0x0ff2_6000;
const TES_NAME_SLOT: u32 = 0x0ff0_0111;
const TES_OBJECT: u32 = 0x7ee0_0002;
const TES_REFERENCE_PREDICATE: u32 = 0x0045_1e40;
const TEXTURE_GET_SURFACE: u32 = 0x0059_bb30;
const TEXTURE_HOOK: u32 = 0x0ff0_0105;
const TEXTURE_MAP: u32 = 0x011f_4468;
const TEXTURE_MAP_CONSTRUCT: u32 = 0x0044_c760;
const TEXTURE_MAP_FIND: u32 = 0x00a6_1a60;
const TEXTURE_PALETTE_GET_TEXTURE_BY_ENTRY: u32 = 0x0043_c4c0;
const TEXTURE_PALETTE_GET_TEXTURE_BY_NAME: u32 = 0x00a6_1b90;
const TEXTURE_PALETTE_SET_TEXTURE: u32 = 0x00a6_1c50;
const TEXTURE_VTABLE: u32 = 0x0ff2_4000;
const THREAD_AFTER_TASK: u32 = 0x0044_2530;
const THREAD_BEFORE_TASK: u32 = 0x0044_2510;
const THREAD_QUEUED_FLAG_TEST: u32 = 0x0043_c130;
const THREAD_START: u32 = 0x00c4_2f50;
const THREAD_WAIT_FOR_WORK: u32 = 0x0044_24c0;
const TLS_QUEUED_VALUE: u32 = 0x29c;
const TREE_BILLBOARD_DATA_DESTRUCT: u32 = 0x0051_d400;
const TREE_MANAGER: u32 = 0x011d_5c48;
const TREE_MANAGER_BUILD_TREE: u32 = 0x0066_4f50;
const TREE_MANAGER_REMOVE_BACKGROUND_TREE: u32 = 0x0066_5be0;
const TREE_MANAGER_STORE_TREE: u32 = 0x0066_5b80;
const TREE_NODE: u32 = 0x7771;
const UNLOADED_ASSOCIATED_COUNT: u32 = 0x011c_3438;
const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;
const VECTOR_DESTRUCT: u32 = 0x00ec_5fce;
const VISUAL_DISTANCE_SCALE_SETTING: u32 = 0x011c_3be4;
const WRAPPER_VTABLE: u32 = 0x0ff1_5000;
const YES: u32 = 0x0ff0_0001;
const ZERO: u32 = 0x0101_2060;
const ZERO_THREE_WORDS: u32 = 0x00b5_7e70;
const LOADER_CALLS: &[u32] = &[
    0x0040_1000,
    0x0040_1030,
    0x0040_1170,
    0x0040_1460,
    0x0040_1970,
    0x0040_19a0,
    0x0040_37b0,
    0x0040_37d0,
    0x0040_3e20,
    0x0040_3e60,
    0x0040_4eb0,
    0x0040_4ee0,
    0x0040_64b0,
    0x0040_6d30,
    0x0040_6d50,
    0x0040_8790,
    0x0040_8880,
    0x0040_88a0,
    0x0040_8970,
    0x0040_8a20,
    0x0040_ab30,
    0x0040_ab50,
    0x0040_b460,
    0x0040_c110,
    0x0040_fbe0,
    0x0041_3f40,
    0x0041_69a0,
    0x0041_f050,
    0x0042_ce10,
    0x0043_8170,
    0x0043_81b0,
    0x0043_aaf0,
    0x0043_acb0,
    0x0043_b1b0,
    0x0043_b1e0,
    0x0043_b200,
    0x0043_b230,
    0x0043_b250,
    0x0043_b260,
    0x0043_b290,
    0x0043_b2a0,
    0x0043_b2b0,
    0x0043_b300,
    0x0043_b480,
    0x0043_b4a0,
    0x0043_b640,
    0x0043_b9d0,
    0x0043_b9f0,
    0x0043_baa0,
    0x0043_bac0,
    0x0043_be10,
    0x0043_be60,
    0x0043_bef0,
    0x0043_c0d0,
    0x0043_c3b0,
    0x0043_c3d0,
    0x0043_c430,
    0x0043_c4b0,
    0x0043_c4c0,
    0x0043_c610,
    0x0043_c6e0,
    0x0043_c830,
    0x0043_c890,
    0x0043_c960,
    0x0043_caa0,
    0x0043_cc60,
    0x0043_cc80,
    0x0043_cca0,
    0x0043_ccc0,
    0x0043_ccf0,
    0x0043_cf40,
    0x0043_cf60,
    0x0043_cf90,
    0x0043_cfb0,
    0x0043_cfd0,
    0x0043_d090,
    0x0043_d180,
    0x0043_d410,
    0x0043_d450,
    0x0043_d490,
    0x0043_d4b0,
    0x0043_d4d0,
    0x0043_d540,
    0x0043_d690,
    0x0043_d850,
    0x0043_db30,
    0x0043_dbb0,
    0x0043_dc10,
    0x0043_dc30,
    0x0043_e0f0,
    0x0043_e1b0,
    0x0043_e210,
    0x0043_e2a0,
    0x0043_e480,
    0x0043_e4b0,
    0x0043_e580,
    0x0043_e8b0,
    0x0043_eaf0,
    0x0043_f010,
    0x0043_f1f0,
    0x0043_f220,
    0x0043_f850,
    0x0043_f8d0,
    0x0043_fab0,
    0x0043_fad0,
    0x0043_faf0,
    0x0043_fb50,
    0x0043_fcd0,
    0x0044_08d0,
    0x0044_1f80,
    0x0044_20b0,
    0x0044_2130,
    0x0044_21d0,
    0x0044_24c0,
    0x0044_2510,
    0x0044_2530,
    0x0044_2a80,
    0x0044_3190,
    0x0044_31b0,
    0x0044_31d0,
    0x0044_31f0,
    0x0044_3220,
    0x0044_3240,
    0x0044_3540,
    0x0044_3aa0,
    0x0044_3af0,
    0x0044_3dc0,
    0x0044_3ff0,
    0x0044_4020,
    0x0044_46a0,
    0x0044_5a10,
    0x0044_6390,
    0x0044_63b0,
    0x0044_6500,
    0x0044_6990,
    0x0044_69c0,
    0x0044_7080,
    0x0044_7190,
    0x0044_72a0,
    0x0044_7300,
    0x0044_7330,
    0x0044_7a40,
    0x0044_7bf0,
    0x0044_8a90,
    0x0044_8bf0,
    0x0044_8f80,
    0x0044_9050,
    0x0044_9110,
    0x0044_9130,
    0x0044_9150,
    0x0044_9190,
    0x0044_9210,
    0x0044_9280,
    0x0044_98e0,
    0x0044_9960,
    0x0044_a670,
    0x0044_aed0,
    0x0044_b070,
    0x0044_b0c0,
    0x0044_b160,
    0x0044_b220,
    0x0044_b270,
    0x0044_b2c0,
    0x0044_c640,
    0x0044_cbf0,
    0x0045_11e0,
    0x0045_1e40,
    0x0045_c6b0,
    0x0045_cd60,
    0x0045_cec0,
    0x0046_17e0,
    0x0047_02f0,
    0x0047_0470,
    0x0047_fd90,
    0x0048_1150,
    0x0048_9190,
    0x0048_cee0,
    0x0049_0fa0,
    0x004a_8a90,
    0x004a_e8a0,
    0x004f_bf00,
    0x004f_ebb0,
    0x004f_ebd0,
    0x0050_0940,
    0x0052_8cb0,
    0x0053_7bd0,
    0x0054_95f0,
    0x0055_85e0,
    0x0055_9450,
    0x0055_b980,
    0x0056_4e60,
    0x0056_4f00,
    0x0056_fc30,
    0x0057_1630,
    0x0057_bd60,
    0x005b_5e40,
    0x005d_43c0,
    0x005f_2420,
    0x005f_26c0,
    0x005f_5f80,
    0x0060_3ad0,
    0x0063_3c90,
    0x0063_f7b0,
    0x0065_2110,
    0x0065_3270,
    0x0065_3520,
    0x0065_36d0,
    0x0065_a970,
    0x0066_b0d0,
    0x0068_15c0,
    0x0069_b080,
    0x006a_9540,
    0x006e_bde0,
    0x006f_74f0,
    0x0070_2440,
    0x0072_6070,
    0x0079_2760,
    0x007a_f430,
    0x007f_a950,
    0x0082_56d0,
    0x0082_5c00,
    0x0084_d030,
    0x0084_e3a0,
    0x0087_f4c0,
    0x008a_1710,
    0x008a_1760,
    0x008a_c890,
    0x008d_6f30,
    0x0092_c820,
    0x0092_c870,
    0x0093_73f0,
    0x0096_a2d0,
    0x009e_e040,
    0x00a5_9c60,
    0x00a5_9d30,
    0x00a5_ecb0,
    0x00a6_1b90,
    0x00aa_13e0,
    0x00af_4200,
    0x00af_6540,
    0x00af_d270,
    0x00ec_43fb,
    0x00ec_5fce,
    0x00ec_623a,
    0x00ec_7ec0,
];

thread_local! { static REQUESTS:RefCell<Vec<Vec<u32>>> = const { RefCell::new(Vec::new()) };}
type Events = Rc<RefCell<Vec<String>>>;
type Walks = Vec<Vec<(bool, u32, u32)>>;
struct FinishSetup {
    this: Ptr<QueuedModel>,
    model: u32,
    object: u32,
}
struct Finishing {
    this: Ptr<QueuedReference>,
    job_reference: Ptr,
}
struct Replacement {
    this: u32,
    animation: u32,
}
struct FaceGen {
    this: u32,
    model: u32,
}
struct Addons {
    this: u32,
}
fn give_loaded_model(e: &mut Engine, this: Ptr<QueuedHelmet>, slot: u32, node_3d: u32) {
    let queued = e.mem.alloc(0x80);
    let model = e.mem.alloc(0x20);
    e.mem.set_u32(model + 0xc, node_3d);
    e.mem.set_u32(queued + 0x30, model);
    e.mem.set_u32(this.addr() + 0x2c + 4 * slot, queued);
}

fn q_task(e: &mut Engine, priority: u8) -> u32 {
    vtable(
        e,
        QUEUE_TASK_VTABLE,
        &[
            (0x1c, SLOT_A),
            (0x20, SLOT_B),
            (0x28, SLOT_C),
            (0x30, SLOT_D),
        ],
    );
    let task = job_object(e, QUEUE_TASK_VTABLE, 0x60);
    e.set(
        Ptr::<IOTask>::new(task),
        IOTask::Key,
        (priority as u64) << 16,
    );
    task
}

fn job_object(e: &mut Engine, table: u32, size: u32) -> u32 {
    let address = e.mem.alloc(size);
    e.mem.set_u32(address, table);
    address
}

fn vtable(e: &mut Engine, at: u32, slots: &[(u32, u32)]) {
    let mut table = vec![NO; 0x100];
    for (slot, function) in slots {
        table[(slot / 4) as usize] = *function;
    }
    e.put_vtable(at, &table);
}

fn replacement(e: &mut Engine, children: u32, known_model: u32) -> Replacement {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let kf_map = tasks_object(e, 0x0300_0000, &[(8, TASKS_SLOT_A)], 0x10);
    let list_map = tasks_object(
        e,
        0x0301_0000,
        &[(8, TASKS_SLOT_B), (0x10, TASKS_SLOT_C)],
        0x10,
    );
    e.register_double(TASKS_SLOT_A, move |e, a| {
        if known_model != 0 {
            e.mem.set_u32(a[2], known_model);
        }
        u32::from(known_model != 0).into_ret()
    });
    constant(e, TASKS_SLOT_B, 0);
    let log = calls.clone();
    e.register_double(TASKS_SLOT_C, move |_, a| {
        assert_eq!(a[3], 1);
        log.borrow_mut().push("map add");
        Ret::default()
    });
    let this = e.mem.alloc(0x30);
    e.mem.set_u32(this + 4, kf_map);
    e.mem.set_u32(this + 0x14, list_map);
    let animation = e.mem.alloc(0x10);
    let log = calls.clone();
    e.register_double(TASKS_ANIMATION_KF_LOADED, move |_, _| {
        log.borrow_mut().push("animation takes model");
        Ret::default()
    });
    e.register_double(TASKS_QUEUED_FILE_CONSTRUCT, move |e, a| {
        let counter = e.mem.alloc(0x10);
        e.mem.set_u32(counter + 8, children);
        e.mem.set_u32(a[0] + 0x20, counter);
        a[0].into_ret()
    });
    let mut words = vec![0u32; 0x40];
    words[8] = TASKS_SLOT_A + 0x10;
    e.put_vtable(0x0302_0000, &words);
    let log = calls.clone();
    e.register_double(TASKS_SLOT_A + 0x10, move |_, _| {
        log.borrow_mut().push("kf queued");
        Ret::default()
    });
    e.register_double(QUEUED_REPLACEMENT_KF_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], 0x0302_0000);
        a[0].into_ret()
    });
    let log = calls.clone();
    e.register_double(QUEUED_FILE_SET_PARENT, move |_, _| {
        log.borrow_mut().push("set parent");
        Ret::default()
    });
    let log = calls.clone();
    e.register_double(TASKS_TASK_SET_DONE, move |_, _| {
        log.borrow_mut().push("state done");
        Ret::default()
    });
    e.mem.set_u32(
        QUEUED_REPLACEMENT_KF_LIST_VTABLE + 0x28,
        TASKS_SLOT_B + 0x10,
    );
    let log = calls.clone();
    e.register_double(TASKS_SLOT_B + 0x10, move |_, _| {
        log.borrow_mut().push("check finished");
        Ret::default()
    });
    Replacement { this, animation }
}

fn constant(e: &mut Engine, address: u32, value: u32) {
    e.register_double(address, move |_, _| value.into_ret());
}

fn tasks_object(e: &mut Engine, table: u32, slots: &[(u32, u32)], size: u32) -> u32 {
    let mut words = vec![0u32; 0x90];
    for (offset, target) in slots {
        words[(*offset / 4) as usize] = *target;
    }
    e.put_vtable(table, &words);
    let block = e.mem.alloc(size);
    e.mem.set_u32(block, table);
    block
}

fn events() -> Events {
    Rc::new(RefCell::new(Vec::new()))
}

fn answer(e: &mut Engine, addr: u32, value: u32) {
    e.register_double(addr, move |_, _| value.into_ret());
}

fn object(e: &mut Engine, vtable: u32) -> Ptr {
    let block = e.mem.alloc(0x80);
    e.mem.set_u32(block, vtable);
    Ptr::new(block)
}

fn run_scene(e: &mut Engine) -> Ptr<QueuedTexture> {
    e.set_global(TEXTURE_MAP, MAP_OBJECT);
    e.set_global(DEFAULT_TEXTURE_SETTING, 0x5a5a_u32);
    let this = queued_texture(e);
    e.set(this, QueuedTexture::eContext, 0x55);
    this
}

fn queued_texture(e: &mut Engine) -> Ptr<QueuedTexture> {
    let texture: Ptr<QueuedTexture> = e.new_object();
    e.mem.set_u32(texture.addr(), TASK_VTABLE);
    texture
}

fn quiet_init_engine(e: &mut Engine) {
    loader_engine(e);
    e.register_double(REMOVE_EDITOR_MARKERS, |_, _| Ret::default());
    e.register_double(GET_PROPERTY, |_, _| 0u32.into_ret());
    e.register_double(PROPERTY_TYPE_SECOND_GETTER, |_, _| SECOND_TYPE.into_ret());
    e.register_double(MATCHES_PATTERN, |_, _| 0u32.into_ret());
    e.register_double(STREAM_FREE_ALL_OBJECTS, |_, _| Ret::default());
}

fn loader_engine(e: &mut Engine) {
    for page in [
        0x0109_6000,
        0x0109_b000,
        0x0118_5000,
        0x011f_4000,
        0x0120_2000,
    ] {
        e.map(page, 0x1000);
    }
    e.register_double(JOB_NI_POINTER_GET, |e, a| e.mem.u32(a[0]).into_ret());
    e.register_double(JOB_NI_POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    e.register_double(JOB_NI_POINTER_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    e.register_double(JOB_NI_POINTER_DESTRUCT, |_, _| Ret::default());
    e.register_double(TASKS_MEMORY_ALLOC, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(TASKS_MEMORY_FREE, |e, a| {
        e.mem.free(a[0]);
        Ret::default()
    });
    e.register_double(TASKS_STRLEN, |e, a| {
        (e.mem.cstr(a[0]).len() as u32).into_ret()
    });
    e.register_double(TASKS_STRING_COPY, |e, a| {
        let text = e.mem.cstr(a[2]);
        e.mem.set_cstr(a[0], &text);
        Ret::default()
    });
    e.register_double(MEMORY_COPY, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        Ret::default()
    });
    e.register_double(STRCHR, |e, a| {
        let text = e.mem.cstr(a[0]);
        match text.iter().position(|c| *c as u32 == a[1]) {
            Some(i) => (a[0] + i as u32).into_ret(),
            None => 0u32.into_ret(),
        }
    });
    e.register_double(ARRAY_ELEMENT_ADDRESS, |e, a| {
        (e.mem.u32(a[0] + 4) + a[1] * 4).into_ret()
    });
    e.register_double(TASK_GET_STATE, |e, a| e.mem.u32(a[0] + 0xc).into_ret());
    e.register_double(ARRAY_SIZE, |e, a| e.mem.u16(a[0] + 0xa).into_ret());
    e.register_double(NAME_SLOT, |_, a| (a[0] + 8).into_ret());
    e.register_double(JOB_INTERLOCKED_INCREMENT, |e, a| {
        let value = e.mem.i32(a[0]) + 1;
        e.mem.set_i32(a[0], value);
        value.into_ret()
    });
    e.register_double(JOB_INTERLOCKED_DECREMENT, |e, a| {
        let value = e.mem.i32(a[0]) - 1;
        e.mem.set_i32(a[0], value);
        value.into_ret()
    });
    e.register_double(INTERLOCKED_COMPARE_EXCHANGE, |e, a| {
        let current = e.mem.u32(a[0]);
        if current == a[2] {
            e.mem.set_u32(a[0], a[1]);
        }
        current.into_ret()
    });
    e.register_double(SLEEP, |_, _| Ret::default());
    e.register_double(ANSWERS_YES, |_, _| 1u32.into_ret());
    e.register_double(ANSWERS_NO, |_, _| 0u32.into_ret());
    e.register_double(SET_AT, |_, _| Ret::default());
    e.register_double(EDITOR_SLOT, |_, _| Ret::default());
    e.register_double(LOG_MESSAGE, |_, _| Ret::default());
    e.register_double(FIXED_STRING_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    e.register_double(FIXED_STRING_DESTRUCT, |_, _| Ret::default());
    e.register_double(FIXED_STRING_RELEASE, |_, _| Ret::default());
    e.register_double(FIXED_STRING_REFCOUNT, |_, _| STRING_COUNTER.into_ret());

    let table = |is_node: u32, is_geometry: u32, loader: u32, editor: u32| {
        let mut slots = vec![ANSWERS_NO; 0x40];
        slots[3] = is_node;
        slots[6] = is_geometry;
        slots[0x18] = loader;
        slots[0x24] = editor;
        slots[0x3e] = SET_AT;
        slots
    };
    let tables = [
        (
            NODE_VTABLE,
            table(ANSWERS_YES, ANSWERS_NO, ANSWERS_NO, ANSWERS_NO),
        ),
        (
            GEOMETRY_VTABLE,
            table(ANSWERS_NO, ANSWERS_YES, ANSWERS_NO, ANSWERS_NO),
        ),
        (
            PLAIN_VTABLE,
            table(ANSWERS_NO, ANSWERS_NO, ANSWERS_NO, ANSWERS_NO),
        ),
        (
            STREAM_NO_VTABLE,
            table(ANSWERS_NO, ANSWERS_NO, ANSWERS_NO, ANSWERS_NO),
        ),
        (
            STREAM_LOADING_VTABLE,
            table(ANSWERS_NO, ANSWERS_NO, STREAM_LOADS_A_NODE, ANSWERS_NO),
        ),
        (
            WRAPPER_VTABLE,
            table(ANSWERS_YES, ANSWERS_NO, ANSWERS_NO, ANSWERS_NO),
        ),
        (
            EDITOR_VTABLE,
            table(ANSWERS_NO, ANSWERS_NO, ANSWERS_NO, EDITOR_SLOT),
        ),
    ];
    for (address, slots) in tables {
        e.put_vtable(address, &slots);
    }

    e.register_double(JOB_NI_ALLOC, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(NI_NODE_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], WRAPPER_VTABLE);
        a[0].into_ret()
    });
}

fn engine(e: &mut Engine) {
    for page in [0x011c_3000, 0x011d_e000, 0x0118_7000, 0x0120_2000] {
        e.map(page, 0x1000);
    }
    e.register_double(TASKS_MEMORY_ALLOC, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(TASKS_MEMORY_FREE, |e, a| {
        e.mem.free(a[0]);
        Ret::default()
    });
    e.register_double(TASKS_MEMORY_CONTEXT_ENTER, |_, _| Ret::default());
    e.register_double(TASKS_MEMORY_CONTEXT_LEAVE, |_, _| Ret::default());
    e.register_double(JOB_NI_POINTER_GET, |e, a| e.mem.u32(a[0]).into_ret());
    for addr in [
        JOB_NI_POINTER_ASSIGN,
        JOB_NI_POINTER_CONSTRUCT,
        TASKS_TASK_POINTER_CONSTRUCT,
    ] {
        e.register_double(addr, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            a[0].into_ret()
        });
    }
    e.register_double(JOB_NI_POINTER_DESTRUCT, |_, _| Ret::default());
    e.register_double(TASKS_TASK_POINTER_DESTRUCT, |_, _| Ret::default());
    e.register_double(YES, |_, _| 1u32.into_ret());
    e.register_double(NO, |_, _| 0u32.into_ret());
    for addr in [NOTHING, SLOT_A, SLOT_B, SLOT_C, SLOT_D] {
        e.register_double(addr, |_, _| Ret::default());
    }
    let loader = e.mem.alloc(0x40);
    e.set_global(MODEL_LOADER, loader);
}

fn open_file(e: &mut Engine, name: &str) -> Ptr {
    let file = Ptr::new(e.mem.alloc(0x10));
    let text = text(e, name);
    e.mem.set_u32(file.addr(), FILE_VTABLE);
    e.mem.set_u32(file.addr() + 4, text);
    file
}

fn text(e: &mut Engine, s: &str) -> u32 {
    let block = e.mem.alloc(s.len() as u32 + 1);
    e.mem.set_cstr(block, s.as_bytes());
    block
}

fn takeover_setup(e: &mut Engine, state: u32) -> (Ptr<ModelLoader>, u32) {
    let task = q_task(e, 5);
    answer(e, LOADER_QUEUED_TEXTURE, task);
    answer(e, TASK_GET_STATE, state);
    answer(e, TASK_CHANGE_STATE, 1);
    answer(e, QUEUED_TEXTURE_FLAG_TEST, 0);
    answer(e, THREAD_QUEUED_FLAG_TEST, 0);
    noop(
        e,
        &[
            QUEUED_TEXTURE_FLAG_SET,
            QUEUED_FILE_ADD_ADDITIONAL_PARENT,
            IO_MANAGER_WAKE,
        ],
    );
    let this = e.new_object::<ModelLoader>();
    (this, task)
}

fn noop(e: &mut Engine, addrs: &[u32]) {
    for addr in addrs {
        e.register_double(*addr, |_, _| Ret::default());
    }
}

fn cleanup_loader(e: &mut Engine, removed: &Events) -> u32 {
    let this = e.mem.alloc(0x40);
    for (offset, table, label) in [(0u32, 0x0300_b000u32, "model"), (4, 0x0300_c000, "kf")] {
        let address = table + 0x7000_0000;
        let sink = removed.clone();
        e.register_double(address, move |_, a| {
            sink.borrow_mut().push(format!("{label} {}", a[1]));
            Ret::default()
        });
        let map = tasks_object(e, table, &[(0x14, address)], 0x20);
        e.mem.set_u32(this + offset, map);
    }
    this
}

fn actor(e: &mut Engine, table: u32, answers: &[(u32, u32)]) -> u32 {
    let mut slots = Vec::new();
    for (offset, value) in answers {
        let function = 0x7100_0000 + offset;
        constant(e, function, *value);
        slots.push((*offset, function));
    }
    tasks_object(e, table, &slots, 0x20)
}

fn kf_setup(e: &mut Engine, found: Option<u32>) -> (Ptr<ModelLoader>, u32, Ptr) {
    qe(e);
    let task = q_task(e, 5);
    q_constructor(e, QUEUED_KF_CONSTRUCT, task);
    q_constructor(e, QUEUED_KF_FROM_MODEL, task);
    noop(e, &[QUEUED_FILE_ADD_CHILD]);
    let map = q_map(e, 2, found, true);
    let this = q_loader(e, &[(0x4, map)]);
    let parent = block(e, 0x40);
    (this, task, parent)
}

fn qe(e: &mut Engine) {
    engine(e);
    e.map(0x011d_d000, 0x1000);
    e.map(0x0101_6000, 0x1000);
    e.register_double(QUEUED_FILE_POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    e.register_double(NI_POINTER_ASSIGN_POINTER, |e, a| {
        let value = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], value);
        a[0].into_ret()
    });
}

fn q_constructor(e: &mut Engine, addr: u32, task: u32) {
    answer(e, addr, task);
}

fn q_map(e: &mut Engine, id: u32, found: Option<u32>, add_result: bool) -> Ptr {
    e.register_double(find_double(id), move |e, a| match found {
        Some(value) => {
            e.mem.set_u32(a[2], value);
            1u32.into_ret()
        }
        None => 0u32.into_ret(),
    });
    answer(e, add_double(id), add_result as u32);
    e.register_double(remove_double(id), |_, _| Ret::default());
    let table = 0x0ff6_0000 + id * 0x400;
    vtable(
        e,
        table,
        &[
            (0x8, find_double(id)),
            (0x10, add_double(id)),
            (0x14, remove_double(id)),
        ],
    );
    Ptr::new(job_object(e, table, 0x20))
}

fn find_double(id: u32) -> u32 {
    0x0ff5_0000 + id * 0x10
}

fn remove_double(id: u32) -> u32 {
    find_double(id) + 2
}

fn add_double(id: u32) -> u32 {
    find_double(id) + 1
}

fn block(e: &mut Engine, size: u32) -> Ptr {
    Ptr::new(e.mem.alloc(size))
}

fn q_loader(e: &mut Engine, maps: &[(u32, Ptr)]) -> Ptr<ModelLoader> {
    let this = e.new_object::<ModelLoader>();
    for (offset, map) in maps {
        e.mem.set_u32(this.addr() + offset, map.addr());
    }
    this
}

fn queued_kf(e: &mut Engine, name: &str) -> Ptr<QueuedKF> {
    let this: Ptr<QueuedKF> = e.new_object();
    e.mem.set_u32(this.addr(), KF_TASK_VTABLE);
    let name = text(e, name);
    e.set(this, QueuedKF::pFileName, name);
    this
}

fn list_doubles(e: &mut Engine) {
    e.register_double(SIMPLE_LIST_IS_EMPTY, |e, a| {
        ((e.mem.u32(a[0]) == 0 && e.mem.u32(a[0] + 4) == 0) as u32).into_ret()
    });
    e.register_double(TASKS_LIST_NODE_ITEM_ADDRESS, |_, a| a[0].into_ret());
    e.register_double(LIST_NEXT_NODE, |e, a| e.mem.u32(a[0] + 4).into_ret());
    base_form_double(e);
    e.register_double(JOB_FORM_TYPE, |e, a| (e.mem.u8(a[0] + 4) as u32).into_ret());
}

fn base_form_double(e: &mut Engine) {
    e.register_double(REFERENCE_BASE_FORM, |e, a| {
        e.mem.u32(a[0] + 0x20).into_ret()
    });
}

fn disk_doubles(e: &mut Engine) -> Events {
    let seen = events();
    let sink = seen.clone();
    e.register_double(BUILD_FILE_LIST, move |e, a| {
        sink.borrow_mut().push(format!(
            "{} | {} | {}",
            String::from_utf8_lossy(&e.mem.cstr(a[0])),
            String::from_utf8_lossy(&e.mem.cstr(a[1])),
            if a[3] == 0 { "new list" } else { "appended" }
        ));
        make_list(e, &["found.kf"]).into_ret()
    });
    e.register_double(SIMPLE_LIST_IS_EMPTY, |e, a| {
        u32::from(e.mem.u32(a[0]) == 0).into_ret()
    });
    quiet(e, &[ADD_ROOT_IDLE_ARRAY]);
    seen
}

fn quiet(e: &mut Engine, addresses: &[u32]) {
    for address in addresses {
        e.register_double(*address, |_, _| Ret::default());
    }
}

fn make_list(e: &mut Engine, items: &[&str]) -> u32 {
    let head = e.mem.alloc(8);
    build_list(e, head, items);
    head
}

fn build_list(e: &mut Engine, head: u32, items: &[&str]) {
    let mut node = head;
    for (index, item) in items.iter().enumerate() {
        let value = if item.is_empty() {
            0
        } else {
            tasks_text(e, item)
        };
        e.mem.set_u32(node, value);
        if index + 1 < items.len() {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
}

fn tasks_text(e: &mut Engine, value: &str) -> u32 {
    let block = e.mem.alloc(value.len() as u32 + 1);
    e.mem.set_cstr(block, value.as_bytes());
    block
}

fn helmet_scene(e: &mut Engine, used: &[u32]) -> (Ptr<QueuedHelmet>, Ptr, Ptr) {
    let form = Ptr::<()>::new(e.mem.alloc(0x40));
    e.mem.set_u8(form.addr() + 4, 0x2a);
    let subject = reference(e);
    e.mem.set_u32(subject.addr() + 0x20, form.addr());
    let biped = biped_anim(e, subject, used);
    (queued_helmet(e, biped, subject, 4, 1), form, subject)
}

fn biped_anim(e: &mut Engine, reference: Ptr, used: &[u32]) -> Ptr {
    let biped = Ptr::new(e.mem.alloc(0x300));
    e.mem.set_u32(biped.addr() + 0x2b0, reference.addr());
    for slot in used {
        e.mem
            .set_u32(biped.addr() + 0x30 + 0x10 * slot, 0x9000 + slot);
    }
    biped
}

fn queued_helmet(
    e: &mut Engine,
    biped: Ptr,
    reference: Ptr,
    state: i32,
    flags: u8,
) -> Ptr<QueuedHelmet> {
    let this: Ptr<QueuedHelmet> = e.new_object();
    e.mem.set_u32(this.addr(), TASK_VTABLE);
    e.mem.set_i32(this.addr() + 0xc, state);
    e.set(this, QueuedHelmet::pBipedAnim, biped);
    e.set(this, QueuedHelmet::pRef, reference);
    e.set(this, QueuedHelmet::cFlags, flags);
    this
}

fn reference(e: &mut Engine) -> Ptr {
    let reference = Ptr::new(e.mem.alloc(0x100));
    e.mem.set_u32(reference.addr() + 0xc, 0x1234);
    e.mem.set_u32(reference.addr() + 0x20, 0x8000);
    reference
}

fn tree_queue_setup(e: &mut Engine, first: u32, second: u32) -> Ptr<QueuedReference> {
    base_form_double(e);
    answer(e, JOB_GET_LOD_MULT, 3);
    answer(e, REFERENCE_TEST_00564E60, first);
    answer(e, REFERENCE_TEST_00564F00, second);
    e.register_double(MODEL_LOADER_QUEUE_TREE_MODEL, |_, _| Ret::default());
    let job_reference = job_reference(e, &[], 0x5000);
    task(e, job_reference)
}

fn job_reference(e: &mut Engine, slots: &[(u32, u32)], form: u32) -> Ptr {
    vtable(e, REFERENCE_VTABLE, slots);
    let address = job_object(e, REFERENCE_VTABLE, 0x100);
    e.mem.set_u32(address + 0x20, form);
    Ptr::new(address)
}

fn task(e: &mut Engine, job_reference: Ptr) -> Ptr<QueuedReference> {
    vtable(
        e,
        JOB_TASK_VTABLE,
        &[
            (0x28, SLOT_A),
            (0x2c, SLOT_B),
            (0x30, SLOT_C),
            (0x34, SLOT_D),
        ],
    );
    let this = e.new_object::<QueuedReference>();
    e.mem.set_u32(this.addr(), JOB_TASK_VTABLE);
    e.set(this, QueuedReference::eContext, CONTEXT);
    e.set(this, QueuedReference::pRef, job_reference);
    e.set(this.cast::<IOTask>(), IOTask::Key, (PRIORITY as u64) << 16);
    this
}

fn push_back_recorder(e: &mut Engine) -> Rc<RefCell<Vec<(u32, String)>>> {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = seen.clone();
    e.register_double(LIST_PUSH_BACK, move |e, a| {
        let item = e.mem.u32(a[1]);
        sink.borrow_mut().push((
            a[0],
            String::from_utf8_lossy(&e.mem.cstr(item)).into_owned(),
        ));
        Ret::default()
    });
    seen
}

fn idle_manager(e: &mut Engine, known: bool) {
    e.mem.set_u32(IDLE_MANAGER, 0x2222);
    e.register_double(GET_ROOT_FILENAME_LIST, move |e, a| {
        if !known {
            return 0u32.into_ret();
        }
        make_list(e, &[&format!("{}.kf", a[2])]).into_ret()
    });
}

fn magic_item_with(e: &mut Engine, settings: &[u32]) -> Ptr {
    let magic = Ptr::new(e.mem.alloc(0x40));
    let mut node = magic.addr() + 0x10;
    for (i, setting) in settings.iter().enumerate() {
        let effect_item = e.mem.alloc(0x20);
        e.mem.set_u32(effect_item + 0x14, *setting);
        e.mem.set_u32(node, effect_item);
        if i + 1 < settings.len() {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
    magic
}

fn tasks_engine(e: &mut Engine) {
    for page in [
        0x0101_3000,
        0x0101_6000,
        0x0101_7000,
        0x0118_a000,
        0x0119_7000,
        0x011a_2000,
        0x011a_c000,
        0x011c_3000,
        0x011c_7000,
        0x011c_b000,
        0x011d_d000,
        0x011d_e000,
        0x0120_2000,
    ] {
        e.map(page, 0x1000);
    }
    e.register_double(TASKS_MEMORY_ALLOC, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(TASKS_MEMORY_FREE, |e, a| {
        e.mem.free(a[0]);
        Ret::default()
    });
    e.register_double(TASKS_STRING_COPY, |e, a| {
        let tasks_text = e.mem.cstr(a[2]);
        e.mem.set_cstr(a[0], &tasks_text);
        Ret::default()
    });
    e.register_double(STRING_APPEND, |e, a| {
        let mut tasks_text = e.mem.cstr(a[0]);
        tasks_text.extend(e.mem.cstr(a[2]));
        e.mem.set_cstr(a[0], &tasks_text);
        Ret::default()
    });
    e.register_double(STRRCHR, |e, a| {
        let tasks_text = e.mem.cstr(a[0]);
        match tasks_text.iter().rposition(|c| *c as u32 == a[1]) {
            Some(i) => (a[0] + i as u32).into_ret(),
            None => 0u32.into_ret(),
        }
    });
    e.register_double(STRNICMP, |e, a| {
        let lower = |tasks_text: Vec<u8>| -> Vec<u8> {
            tasks_text
                .iter()
                .take(a[2] as usize)
                .map(|c| c.to_ascii_lowercase())
                .collect()
        };
        u32::from(lower(e.mem.cstr(a[0])) != lower(e.mem.cstr(a[1]))).into_ret()
    });
    e.register_double(TASKS_STRLEN, |e, a| {
        (e.mem.cstr(a[0]).len() as u32).into_ret()
    });
    e.register_double(TASKS_SPRINTF, |e, a| {
        let format = String::from_utf8(e.mem.cstr(a[1])).unwrap();
        let argument = String::from_utf8(e.mem.cstr(a[2])).unwrap();
        let tasks_text = format.replacen("%s", &argument, 1);
        e.mem.set_cstr(a[0], tasks_text.as_bytes());
        Ret::default()
    });
    e.register_double(TASKS_LIST_NODE_ITEM_ADDRESS, |_, a| a[0].into_ret());
    e.register_double(LIST_NEXT_NODE, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(LIST_REMOVE_HEAD, |e, a| {
        let next = e.mem.u32(a[0] + 4);
        if next != 0 {
            let (item, after) = (e.mem.u32(next), e.mem.u32(next + 4));
            e.mem.set_u32(a[0], item);
            e.mem.set_u32(a[0] + 4, after);
        } else {
            e.mem.set_u32(a[0], 0);
        }
        Ret::default()
    });
    e.register_double(TASKS_LIST_DELETE, |_, _| Ret::default());
    e.register_double(TASKS_FIELD_AT_8, |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register_double(JOB_NI_POINTER_GET, |e, a| e.mem.u32(a[0]).into_ret());
    e.register_double(TASKS_TASK_POINTER_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    e.register_double(TASKS_TASK_POINTER_DESTRUCT, |_, _| Ret::default());
    e.register_double(QUEUED_FILE_POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    e.register_double(TASKS_MODEL_POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    e.register_double(TASKS_MEMORY_CONTEXT_ENTER, |_, _| Ret::default());
    e.register_double(TASKS_MEMORY_CONTEXT_LEAVE, |_, _| Ret::default());
    e.register_double(RT_DYNAMIC_CAST, |_, _| 0u32.into_ret());
    e.register_double(LIST_CONSTRUCT, |_, a| a[0].into_ret());
    for (address, value) in [
        (SKELETON_WORD, "Skeleton"),
        (DATA_PREFIX, "Data\\"),
        (MESHES_PREFIX, "Meshes\\"),
        (MTIDLE_FILE, "\\MTIdle.KF"),
        (HOLSTER_FORMAT, "\\%sHolster.KF"),
        (POWER_ARMOR_HOLSTER_FORMAT, "\\PA%sHolster.KF"),
        (DEATH_FILE, "\\Death.KF"),
        (CHILD_IDLE_DIRECTORY, "\\Locomotion\\Child\\IdleAnims"),
        (FEMALE_IDLE_DIRECTORY, "\\Locomotion\\Female\\IdleAnims"),
        (MALE_IDLE_DIRECTORY, "\\Locomotion\\Male\\IdleAnims"),
        (SPECIAL_ANIMS_DIRECTORY, "\\SpecialAnims\\"),
        (DATA_MESHES_DIRECTORY, "Data\\Meshes\\"),
        (KF_WILDCARD, "\\*.KF"),
        (LOCOMOTION_DIRECTORY, "\\Locomotion\\"),
        (LOCOMOTION_KF_WILDCARD, "\\Locomotion\\*.KF"),
        (HURT_DIRECTORY, "Hurt\\"),
        (IDLE_ANIMS_WORD, "IdleAnims"),
        (LOCOMOTION_HURT_KF_WILDCARD, "\\Locomotion\\Hurt\\*.KF"),
    ] {
        e.mem.set_cstr(address, value.as_bytes());
    }
}

fn model_setup(e: &mut Engine, found: Option<u32>) -> (Ptr<ModelLoader>, u32, Ptr, Ptr) {
    qe(e);
    let task = q_task(e, 5);
    for constructor in [
        QUEUED_MODEL_FROM_TES_MODEL,
        QUEUED_MODEL_CONSTRUCT,
        QUEUED_MODEL_FROM_MODEL,
    ] {
        q_constructor(e, constructor, task);
    }
    e.register_double(QUEUED_MODEL_SET_FLAG_BIT_20, |_, _| Ret::default());
    noop(e, &[QUEUED_FILE_ADD_CHILD, TASKS_ADD_REFERENCE]);
    answer(e, ANSWER_A, TES_MODEL_NAME);
    vtable(e, JOB_TES_MODEL_VTABLE, &[(0x14, ANSWER_A)]);
    let job_tes_model = Ptr::new(job_object(e, JOB_TES_MODEL_VTABLE, 0x20));
    let map = q_map(e, 1, found, true);
    let this = q_loader(e, &[(0x0, map)]);
    let out = block(e, 4);
    (this, task, job_tes_model, out)
}

fn kf_model_with(e: &mut Engine, sequence: Ptr, sequence_name: &str) -> Ptr<KFModel> {
    let this: Ptr<KFModel> = e.new_object();
    e.set(this, KFModel::spSequence, sequence);
    let name = text(e, sequence_name);
    e.mem.set_u32(sequence.addr() + 8, name);
    this
}

fn clone_task(e: &mut Engine, state: u32) -> u32 {
    let task = job_object(e, JOB_TASK_VTABLE, 0x40);
    e.mem.set_u32(task + 0xc, state);
    task
}

fn kf_engine(e: &mut Engine) -> Ptr {
    loader_engine(e);
    let sequence = object(e, PLAIN_VTABLE);
    e.register_double(LOAD_ANIM_GROUP, |_, _| 0x5555u32.into_ret());
    e.register_double(IS_KIND_OF, |_, _| 0u32.into_ret());
    e.register_double(KF_MODEL_SEQUENCE, |e, a| e.mem.u32(a[0] + 4).into_ret());
    sequence
}

fn file_entry(e: &mut Engine, offset: u32, size: u32) -> Ptr {
    let entry = Ptr::new(e.mem.alloc(0x10));
    e.mem.set_u32(entry.addr() + 8, size);
    e.mem.set_u32(entry.addr() + 0xc, offset);
    entry
}

fn loader_with_members(e: &mut Engine, table: u32) -> (Ptr<ModelLoader>, Vec<u32>) {
    e.register_double(MAP_DELETE, |_, _| Ret::default());
    e.register_double(MAP_REMOVE, |_, _| Ret::default());
    e.register_double(MAP_COUNT_ONE, |_, _| 1u32.into_ret());
    vtable(
        e,
        MAP_VTABLE,
        &[(0x0, MAP_DELETE), (0x14, MAP_REMOVE), (0x44, MAP_COUNT_ONE)],
    );
    vtable(
        e,
        EMPTY_MAP_VTABLE,
        &[(0x0, MAP_DELETE), (0x14, MAP_REMOVE), (0x44, NO)],
    );
    let this = e.new_object::<ModelLoader>();
    let mut members = Vec::new();
    for offset in (0..0x2c).step_by(4) {
        let member = map_object(e, table);
        e.mem.set_u32(this.addr() + offset, member.addr());
        members.push(member.addr());
    }
    (this, members)
}

fn map_object(e: &mut Engine, table: u32) -> Ptr {
    Ptr::new(job_object(e, table, 0x40))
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

fn loader_constructor_doubles(e: &mut Engine) {
    for addr in [
        MODEL_MAP_CONSTRUCT,
        KF_MODEL_MAP_CONSTRUCT,
        REFERENCE_MAP_CONSTRUCT,
        ANIM_IDLE_MAP_CONSTRUCT,
        REPLACEMENT_KF_LIST_MAP_CONSTRUCT,
        HELMET_MAP_CONSTRUCT,
        ATTACH_TASK_QUEUE_CONSTRUCT,
        TEXTURE_MAP_CONSTRUCT,
        LOADED_FILE_MAP_CONSTRUCT,
    ] {
        e.register_double(addr, |_, a| a[0].into_ret());
    }
    thread_doubles(e);
    noop(
        e,
        &[
            THREAD_START,
            IO_MANAGER_REGISTER_FIRST,
            IO_MANAGER_REGISTER_SECOND,
            IO_MANAGER_REGISTER_FOURTH,
            IO_MANAGER_REGISTER_FIFTH,
            IO_MANAGER_REGISTER_SIXTH,
        ],
    );
}

fn thread_doubles(e: &mut Engine) {
    e.register_double(TASK_THREAD_CONSTRUCT, |_, a| a[0].into_ret());
    e.register_double(CLONE_QUEUE_CONSTRUCT, |_, a| a[0].into_ret());
    noop(e, &[TASK_THREAD_DESTRUCT]);
}

fn effect_setting(e: &mut Engine, flags: u32, item: u32, name_length: u16) -> u32 {
    let setting = e.mem.alloc(0x100);
    e.mem.set_u32(setting + 0x58, flags);
    e.mem.set_u32(setting + 0x60, item);
    e.mem.set_u32(setting + 0x98, 1);
    e.mem.set_u16(setting + 0x18 + 8, name_length);
    setting
}

fn associated_item(e: &mut Engine, kind: u8, name_length: u16) -> u32 {
    let item = e.mem.alloc(0x200);
    e.mem.set_u8(item + 4, kind);
    e.mem.set_u16(item + 0x3c + 8, name_length);
    item
}

fn queued_model(e: &mut Engine) -> Ptr<QueuedModel> {
    let model: Ptr<QueuedModel> = e.new_object();
    e.mem.set_u32(model.addr(), MODEL_TASK_VTABLE);
    model
}

fn queue_doubles(e: &mut Engine) {
    for address in [
        TASKS_LOADED_FILE_POINTER_CONSTRUCT,
        JOB_NI_POINTER_CONSTRUCT,
        MESH_DATA_POINTER_CONSTRUCT,
    ] {
        e.register_double(address, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
    }
    quiet(
        e,
        &[
            TASKS_LOADED_FILE_POINTER_DESTRUCT,
            JOB_NI_POINTER_DESTRUCT,
            MESH_DATA_POINTER_DESTRUCT,
            NAME_OBJECT_CONSTRUCT,
            NAME_OBJECT_DESTRUCT,
            QUEUED_FILE_SET_PARENT,
        ],
    );
}

fn tes_model(e: &mut Engine) -> Ptr {
    let tes_model = Ptr::new(e.mem.alloc(0x40));
    e.mem.set_u32(tes_model.addr(), TES_MODEL_VTABLE);
    tes_model
}

fn loader_with_files(e: &mut Engine, table: u32, loaded: u32) -> u32 {
    let lookup = table + 0x7000_0000;
    e.register_double(lookup, move |e, a| {
        if loaded != 0 {
            e.mem.set_u32(a[2], loaded);
        }
        u32::from(loaded != 0).into_ret()
    });
    let map = tasks_object(e, table, &[(8, lookup)], 0x20);
    let this = e.mem.alloc(0x40);
    e.mem.set_u32(this + 0x24, map);
    this
}

fn lookup_map(e: &mut Engine, table: u32, answer: u32) -> u32 {
    let map = tasks_object(e, table, &[(8, TASKS_SLOT_A)], 0x10);
    e.register_double(TASKS_SLOT_A, move |e, a| {
        if answer != 0 {
            e.mem.set_u32(a[2], answer);
        }
        u32::from(answer != 0).into_ret()
    });
    map
}

fn helmet_engine(e: &mut Engine) {
    part_engine(e);
    e.map(HELMET_DATA, 0x1000);
    e.map(0x011d_e000, 0x1000);
    e.mem
        .set_f32(HELMET_ROTATION_ANGLE, -std::f32::consts::FRAC_PI_2);
    e.mem.set_u32(PART_IO_MANAGER, QUEUE_VTABLE);
    e.mem.set_u32(HELMET_MAP_OBJECT, HELMET_MAP_VTABLE);
    e.mem.set_u32(KF_LIST_MAP_OBJECT, KF_LIST_MAP_VTABLE);
    e.mem.set_u32(LOADER + 0x14, KF_LIST_MAP_OBJECT);
    e.mem.set_u32(LOADER + 0x18, HELMET_MAP_OBJECT);
    e.set_global(PLAYER_CHARACTER, PLAYER);
    e.set_global(TES_GLOBAL, TES_OBJECT);
    e.mem
        .set_cstr(QUEUED_HEAD_FORMAT, b"Queued head for NPC %s");
    e.mem
        .set_cstr(QUEUED_HELMET_FORMAT, b"Queued helmet for biped anim %08X");
    e.register_double(FORMAT_STRING, |e, a| {
        let format = String::from_utf8(e.mem.cstr(a[2])).unwrap();
        let text = if format.contains("%s") {
            format.replace("%s", &String::from_utf8(e.mem.cstr(a[3])).unwrap())
        } else {
            format.replace("%08X", &format!("{:08X}", a[3]))
        };
        e.mem.set_cstr(a[0], text.as_bytes());
        Ret::default()
    });
    e.register_double(NAME_OBJECT_STRING, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(TASK_GET_STATE, |e, a| e.mem.u32(a[0] + 0xc).into_ret());
    e.register_double(NPC_INIT_HEAD, |e, a| {
        e.mem.set_u32(a[1], BIPED_NODE);
        e.mem.set_u32(a[2], SKINNED_NODE);
        Ret::default()
    });
    e.register_double(REFERENCE_BASE_FORM, |e, a| {
        e.mem.u32(a[0] + 0x20).into_ret()
    });
    e.register_double(BIPED_ANIM_SLOT_IN_USE, |e, a| {
        (e.mem.u32(a[0] + 0x30 + 0x10 * a[1]) != 0).into_ret()
    });
    e.register_double(BIPED_ANIM_LOAD_FACE_GEN_MODEL, |e, a| {
        e.mem.u32(FACE_ANSWERS + 4 * a[1]).into_ret()
    });
    e.register_double(BIPED_ANIM_CLONE_HELMET, |e, a| {
        e.mem.u32(CLONE_ANSWERS + 4 * a[3]).into_ret()
    });
    e.register_double(JOB_QUEUED_MODEL_GET_MODEL, |e, a| {
        e.mem.u32(a[0] + 0x30).into_ret()
    });
    e.register_double(OBJECT_POINTER_AT_B8, |e, a| {
        e.mem.u32(a[0] + 0xb8).into_ret()
    });
    e.register_double(CREATE_DEEP_COPY, |e, a| {
        e.mem.set_u32(a[1], 0x7d00_0000 + a[0]);
        Ret::default()
    });
    e.register_double(FACE_GEN_MODEL_APPLY_COORDS, |e, _| {
        e.mem.u32(APPLY_ANSWER).into_ret()
    });
    e.register_double(SETTING_BYTE_POINTER, |_, a| (a[0] + 4).into_ret());
    e.register_double(LOCAL_ROTATE_ADDRESS, |_, a| (a[0] + 0x34).into_ret());
    e.register_double(TASKS_LIST_NODE_ITEM_ADDRESS, |_, a| a[0].into_ret());
    e.register_double(SIN_COS, |e, a| {
        let (sin, cos) = (f32::from_bits(a[0]) as f64).sin_cos();
        e.mem.set_f32(a[1], sin as f32);
        e.mem.set_f32(a[2], cos as f32);
        Ret::default()
    });
    e.register_double(JOB_REFERENCE_CELL, |e, a| e.mem.u32(a[0] + 0x40).into_ret());
    e.register_double(CHILD_MARKED_SLOT, |e, a| e.mem.u32(a[0] + 0xb0).into_ret());
    for address in [
        FACE_GEN_SECTION_ENTER,
        FACE_GEN_SECTION_LEAVE,
        KILL_EGT_DATA,
        NPC_SETUP_HEAD,
        QUEUE_NPC_FACE_GEN,
        SET_REFERENCE_ID_ON_SCENEGRAPH,
        VECTOR_CONSTRUCT,
        VECTOR_DESTRUCT,
        BIPED_ANIM_ATTACH_HELMET,
        MODEL_LOADER_QUEUE_HELMET_MODEL,
        MODEL_LOADER_QUEUE_EGM_FILE,
        NPC_GET_FACE_COORD,
        REFERENCE_SET_3D,
        SET_STARTS_DEAD,
        TES_LOAD_REFERENCE,
        CHILD_SET_PART_SLOT,
        HELMET_MAP_SLOT,
        KF_LIST_MAP_SLOT,
        ATTACH_HOOK,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    put_slots(
        e,
        CHILD_VTABLE,
        &[(0x18, CHILD_MARKED_SLOT), (0xe4, CHILD_SET_PART_SLOT)],
    );
    put_slots(e, HELMET_MAP_VTABLE, &[(0x14, HELMET_MAP_SLOT)]);
    put_slots(e, KF_LIST_MAP_VTABLE, &[(0x14, KF_LIST_MAP_SLOT)]);
    put_slots(
        e,
        REFERENCE_TASK_VTABLE,
        &[(0x28, CHECK_FINISHED), (0x3c, ATTACH_HOOK)],
    );
}

fn put_slots(e: &mut Engine, vtable: u32, slots: &[(u32, u32)]) {
    let mut table = vec![ANSWERS_NO; 0x80];
    for (offset, target) in slots {
        table[(*offset / 4) as usize] = *target;
    }
    e.put_vtable(vtable, &table);
}

fn part_engine(e: &mut Engine) {
    model_engine(e);
    for page in [0x011d_5000, LOADER, LIST_BLOCK, PART_IO_MANAGER] {
        e.map(page, 0x1000);
    }
    e.mem.set_cstr(ICON_DIRECTORY, b"textures\\trees\\");
    e.mem.set_u32(LOADER + 0x10, ANIM_MAP_OBJECT);
    e.mem.set_u32(PART_IO_MANAGER + 0x64, 0x7100);
    e.set_global(FILE_MAP_OWNER, LOADER);
    e.set_global(TASK_QUEUE, PART_IO_MANAGER);
    e.set_global(TREE_MANAGER, 0x7000_1000u32);
    e.register_double(NAME_OBJECT_STRING, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(STRING_APPEND, |e, a| {
        let mut text = e.mem.cstr(a[0]);
        text.extend(e.mem.cstr(a[2]));
        e.mem.set_cstr(a[0], &text);
        Ret::default()
    });
    e.register_double(ICON_DIRECTORY_SLOT, |_, _| ICON_DIRECTORY.into_ret());
    e.register_double(MODEL_LOADER_QUEUE_TEXTURE_BY_NAME, |e, a| {
        let path = e.mem.cstr(a[1]);
        e.mem.set_cstr(QUEUED_PATH, &path);
        Ret::default()
    });
    e.register_double(TREE_MANAGER_BUILD_TREE, |_, _| TREE_NODE.into_ret());
    for address in [
        TREE_MANAGER_STORE_TREE,
        TREE_MANAGER_REMOVE_BACKGROUND_TREE,
        MODEL_LOADER_QUEUE_MODEL,
        MODEL_LOADER_QUEUE_MODEL_LIST,
        MODEL_LOADER_QUEUE_ANIMATIONS,
        LIST_CLEAR,
        TASKS_LIST_DELETE,
        MAGIC_ITEM_FINISHED_LOADING,
        TASKS_QUEUED_FILE_CONSTRUCT,
        QUEUED_FILE_DESTRUCT,
        KF_POINTER_RELEASE,
        QUEUED_KF_QUEUE_ME,
        ANIM_IDLE_LOADED,
        TASKS_ANIMATION_KF_LOADED,
        LOAD_KF_SEQUENCE,
        ANIM_MAP_SLOT,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    e.register_double(JOB_GET_LOD_MULT, |_, _| 3u32.into_ret());
    e.register_double(GET_BIPED_TES_MODEL, |_, a| (0x6000 + a[1]).into_ret());
    e.register_double(BUILD_DEFAULT_MODEL_LIST, |_, _| LIST_BLOCK.into_ret());

    e.register_double(MODEL_NAME_LENGTH, |e, a| e.mem.u16(a[0] + 8).into_ret());
    e.register_double(EFFECT_SETTING_HAS_FLAG, |e, a| {
        (e.mem.u32(a[0] + 0x58) & a[1] != 0).into_ret()
    });
    e.register_double(EFFECT_IS_QUEUED, |e, a| {
        (e.mem.i32(a[0] + 0xa8) < 0).into_ret()
    });
    e.register_double(ASSOCIATED_ITEM_IS_QUEUED, |e, a| {
        (e.mem.i32(a[0] + 0xac) < 0).into_ret()
    });
    e.register_double(ASSOCIATED_ITEM_IS_LOADED, |e, a| {
        (e.mem.i32(a[0] + 0xac) > 0).into_ret()
    });
    e.register_double(EFFECT_COUNT_DOWN, |e, a| {
        let value = e.mem.i32(a[0] + 0xa8) - 1;
        e.mem.set_i32(a[0] + 0xa8, value);
        Ret::default()
    });
    e.register_double(ASSOCIATED_ITEM_COUNT_DOWN, |e, a| {
        let value = e.mem.i32(a[0] + 0xac) - 1;
        e.mem.set_i32(a[0] + 0xac, value);
        Ret::default()
    });
    e.register_double(EFFECT_ASSOCIATED_ITEM, |e, a| {
        e.mem.u32(a[0] + 0x60).into_ret()
    });
    e.register_double(JOB_FORM_TYPE, |e, a| e.mem.u8(a[0] + 4).into_ret());
    e.register_double(EFFECT_ITEM_SETTING, |e, a| {
        e.mem.u32(a[0] + 0x14).into_ret()
    });
    e.register_double(EFFECT_SETTING_IN_TABLE, |e, a| {
        (e.mem.u32(a[0] + 0x98) != 0).into_ret()
    });
    e.register_double(SIMPLE_LIST_IS_EMPTY, |e, a| {
        (e.mem.u32(a[0]) == 0 && e.mem.u32(a[0] + 4) == 0).into_ret()
    });
    e.register_double(COUNT_UNLOADED_ASSOCIATED_ITEM, |e, _| {
        let value = e.mem.u32(UNLOADED_ASSOCIATED_COUNT) + 1;
        e.mem.set_u32(UNLOADED_ASSOCIATED_COUNT, value);
        Ret::default()
    });
    e.register_double(JOB_TASK_STATE_AT_LEAST_4, |e, a| {
        (e.mem.i32(a[0] + 0xc) >= 4).into_ret()
    });
    e.register_double(JOB_TASK_STATE_IS_6, |e, a| {
        (e.mem.i32(a[0] + 0xc) == 6).into_ret()
    });
    e.register_double(KF_POINTER_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    e.register_double(KF_POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    e.register_double(FIND_KF_MODEL, |e, _| e.mem.u32(FIND_KF_ANSWER).into_ret());
    e.register_double(ADD_KF_MODEL, |e, _| e.mem.u32(ADD_KF_ANSWER).into_ret());
    put_slots(
        e,
        KF_TASK_VTABLE,
        &[(0, OBJECT_DELETE), (0x28, CHECK_FINISHED)],
    );
    put_slots(e, ICON_VTABLE, &[(0x18, ICON_DIRECTORY_SLOT)]);
    put_slots(e, ANIM_MAP_VTABLE, &[(0x14, ANIM_MAP_SLOT)]);
    e.mem.set_u32(ANIM_MAP_OBJECT, ANIM_MAP_VTABLE);
}

fn model_engine(e: &mut Engine) {
    queue_engine(e);
    for page in [0x0101_1000, 0x0101_2000, 0x011c_6000, 0x011f_9000] {
        e.map(page, 0x1000);
    }
    e.register_double(TEST_FLAG_BIT_1, |_, a| (a[0] & 1 != 0).into_ret());
    e.register_double(TEST_FLAG_BIT_8, |_, a| (a[0] & 8 != 0).into_ret());
    e.register_double(TEST_FLAG_BIT_10, |_, a| (a[0] & 0x10 != 0).into_ret());
    e.register_double(TEST_FLAG_BIT_20, |_, a| (a[0] & 0x20 != 0).into_ret());
    e.register_double(SET_FLAG_BIT_8, |e, a| {
        write_flag(e, a[1], 8, a[0] & 0xff != 0);
        Ret::default()
    });
    e.register_double(TASK_STATE_IS_0, |e, a| {
        (e.mem.u32(a[0] + 0xc) == 0).into_ret()
    });
    e.register_double(TASKS_FIELD_AT_8, |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register_double(LIST_NEXT_NODE, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(BYTE_AT_0, |e, a| e.mem.u8(a[0]).into_ret());
    e.register_double(FINISHED_COUNT_GETTER, |e, a| {
        e.mem.u32(a[0] + 0x10).into_ret()
    });
    e.register_double(LIST_FIRST_NODE, |_, a| (a[0] + 0x18).into_ret());
    e.register_double(TASKS_LIST_NODE_ITEM_ADDRESS, |_, a| a[0].into_ret());
    e.register_double(TES_MODEL_TEXTURE_BLOCK, |_, a| (a[0] + 0xc).into_ret());
    e.register_double(TASKS_MODEL_POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    e.register_double(TASKS_TASK_POINTER_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    e.register_double(ZERO_THREE_WORDS, |e, a| {
        for word in 0..3 {
            e.mem.set_u32(a[0] + word * 4, 0);
        }
        Ret::default()
    });
    e.register_double(JOB_MODEL_LOADER_FIND_MODEL, |_, _| 0u32.into_ret());
    e.register_double(MODEL_LOADER_ADD_MODEL, |_, _| 1u32.into_ret());
    e.register_double(BS_STREAM_LOAD, |_, _| 1u32.into_ret());
    e.register_double(JOB_QUEUED_FILE_ENTRY_GET_FILE, |_, _| OPEN_FILE.into_ret());

    e.register_double(REMOVE_EDITOR_MARKERS, |_, _| Ret::default());
    e.register_double(GET_PROPERTY, |_, _| 0u32.into_ret());
    e.register_double(PROPERTY_TYPE_SECOND_GETTER, |_, _| SECOND_TYPE.into_ret());
    e.register_double(MATCHES_PATTERN, |_, _| 0u32.into_ret());
    e.register_double(STREAM_FREE_ALL_OBJECTS, |_, _| Ret::default());
    e.register_double(HAS_MORPHER_CONTROLLER, |_, _| 0u32.into_ret());
    e.register_double(PREPARE_OBJECT, |_, _| Ret::default());
    e.register_double(SETTING_VALUE_POINTER, |_, a| (a[0] + 4).into_ret());
    e.register_double(BOUND_RADIUS, |e, a| e.mem.f32(a[0] + 0xc).into_ret());
    e.register_double(OVERRIDDEN_VISUAL_DISTANCE, |e, a| {
        e.mem.f32(a[0] + 0x40).into_ret()
    });
    for address in [
        QUEUED_FILE_CHECK_FINISHED,
        QUEUED_FILE_ENTRY_GENERATE_KEY,
        MODEL_LOADER_QUEUE_TEXTURE,
        JOB_QUEUE_TEXTURE_SET,
        NI_STREAM_CONSTRUCT,
        NI_STREAM_DESTRUCT,
        NI_STREAM_SAVE_BINARY_U32,
        TASKS_ADD_REFERENCE,
        NI_AV_OBJECT_UPDATE,
        FADE_NODE_SET_RANGE,
        JOB_FADE_NODE_SET_LOD_MULT_TYPE,
        CREATE_BILLBOARD_INSTANCES,
        TREE_BILLBOARD_DATA_DESTRUCT,
        TASKS_TASK_POINTER_DESTRUCT,
        JOB_QUEUE_TABLE_ADD,
        QUEUE_ME_HOOK,
        OBJECT_DELETE,
        REF_MAP_DELETE,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    e.register_double(FADE_CAST, |_, _| 0u32.into_ret());
    e.register_double(LINK_ID_SLOT, |_, a| (a[1] + 0x100).into_ret());
    put_slots(
        e,
        MODEL_TASK_VTABLE,
        &[(0x28, CHECK_FINISHED), (0x30, QUEUE_ME_HOOK)],
    );
    put_slots(
        e,
        TES_MODEL_VTABLE,
        &[(0x14, TES_NAME_SLOT), (0x1c, TES_LIST_SLOT)],
    );
    put_slots(e, OBJECT_VTABLE, &[(0, OBJECT_DELETE), (0x10, FADE_CAST)]);
    put_slots(e, REF_MAP_VTABLE, &[(0, REF_MAP_DELETE)]);

    put_slots(e, BS_STREAM_VTABLE, &[]);

    e.mem.set_f64(HALF, 0.5);
    e.mem.set_f64(ZERO, 0.0);
    e.mem.set_f64(LOADED_AREA_MARGIN, 2048.0);
    e.mem.set_f64(SMALL_RADIUS, 0.001f32 as f64);
    put_slots(e, LINK_STREAM_VTABLE, &[(0x2c, LINK_ID_SLOT)]);
}

fn queue_engine(e: &mut Engine) {
    loader_engine(e);
    for page in [0x011c_3000, 0x011f_6000] {
        e.map(page, 0x1000);
    }

    e.map(0x0101_6000, 0x1000);
    e.mem.set_cstr(ENVIRONMENT_MAP_SUFFIX, b"_e.dd");
    e.register_double(SET_FLAG_BIT_1, |e, a| {
        write_flag(e, a[1], 1, a[0] & 0xff != 0);
        Ret::default()
    });
    e.register_double(SET_FLAG_BIT_2, |e, a| {
        write_flag(e, a[1], 2, a[0] & 0xff != 0);
        Ret::default()
    });
    e.register_double(SET_FLAG_BIT_4, |e, a| {
        write_flag(e, a[1], 4, a[0] & 0xff != 0);
        Ret::default()
    });
    e.register_double(TEST_FLAG_BIT_2, |_, a| (a[0] & 2 != 0).into_ret());
    e.register_double(TEST_FLAG_BIT_4, |_, a| (a[0] & 4 != 0).into_ret());
    e.register_double(TEST_FLAG_BIT_1, |_, a| (a[0] & 1 != 0).into_ret());
    e.register_double(QUEUED_FILE_ENTRY_GET_FILE_ENTRY, |e, a| {
        e.mem.u32(a[0] + 0x2c).into_ret()
    });
    e.register_double(QUEUED_FILE_ENTRY_GET_FILE_NAME, |e, a| {
        e.mem.u32(a[0] + 0x28).into_ret()
    });
    e.register_double(FILE_ENTRY_GET_SIZE, |e, a| {
        (e.mem.u32(a[0] + 8) & 0x3fff_ffff).into_ret()
    });
    e.register_double(TEXTURE_GET_SURFACE, |e, a| {
        e.mem.u32(a[0] + 0x24).into_ret()
    });
    e.register_double(STRSTR, |e, a| {
        let text = e.mem.cstr(a[0]);
        let pattern = e.mem.cstr(a[1]);
        match text.windows(pattern.len()).position(|w| w == &pattern[..]) {
            Some(i) => (a[0] + i as u32).into_ret(),
            None => 0u32.into_ret(),
        }
    });
    e.register_double(TASKS_SPRINTF, |e, a| {
        e.mem.set_cstr(a[0], b"formatted");
        Ret::default()
    });
    e.register_double(NORMALIZE_PATH, |e, a| {
        let text = e.mem.cstr(a[0]);
        e.mem.set_cstr(a[1], &text);
        Ret::default()
    });
    for address in [
        JOB_QUEUED_FILE_ENTRY_CONSTRUCT,
        JOB_QUEUED_FILE_ENTRY_DESTRUCT,
        QUEUED_FILE_ENTRY_SET_FILE_NAME,
        QUEUED_FILE_ENTRY_FIND_FILE_ENTRY,
        QUEUED_FILE_ENTRY_SET_FILE_ENTRY,
        QUEUED_FILE_CANCEL,
        TASKS_TASK_SET_DONE,
        TASKS_MEMORY_CONTEXT_ENTER,
        TASKS_MEMORY_CONTEXT_LEAVE,
        JOB_MODEL_POINTER_RELEASE,
        FILE_MAP_REMOVE_LOADED_FILE,
        FILE_MAP_REMOVE_QUEUED_TEXTURE,
        TEXTURE_PALETTE_SET_TEXTURE,
        TEXTURE_PALETTE_GET_TEXTURE_BY_NAME,
        FILE_DELETE,
        SINK_REPORT,
        CHECK_FINISHED,
        QUEUE_ADD,
        TEXTURE_HOOK,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    e.register_double(FILE_MAP_ADD_LOADED_FILE, |_, _| 1u32.into_ret());
    e.register_double(FILE_MAP_ADD_QUEUED_TEXTURE, |_, _| 1u32.into_ret());
    e.register_double(QUEUED_FILE_ENTRY_GET_DESCRIPTION, |_, _| 1u32.into_ret());
    e.register_double(FILE_NAME_SLOT, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(TEXTURE_MAP_FIND, |_, _| 0u32.into_ret());
    e.register_double(CREATE_TEXTURE_FROM_FILE, |_, _| 0x7001u32.into_ret());
    e.register_double(CREATE_TEXTURE_FROM_FIXED_NAME, |_, _| 0x7002u32.into_ret());
    put_slots(e, FILE_VTABLE, &[(0, FILE_DELETE), (0x18, FILE_NAME_SLOT)]);
    put_slots(e, SINK_VTABLE, &[(0x14, SINK_REPORT)]);
    put_slots(e, TASK_VTABLE, &[(0x28, CHECK_FINISHED)]);
    put_slots(e, QUEUE_VTABLE, &[(0x48, QUEUE_ADD)]);
    put_slots(e, TEXTURE_VTABLE, &[(0x8c, TEXTURE_HOOK)]);
}

fn write_flag(e: &mut Engine, address: u32, mask: u8, on: bool) {
    let byte = e.mem.u8(address);
    e.mem
        .set_u8(address, if on { byte | mask } else { byte & !mask });
}

fn helmet_setup(e: &mut Engine, found: Option<u32>, add_result: bool) -> (Ptr<ModelLoader>, u32) {
    qe(e);
    let task = q_task(e, 5);
    q_constructor(e, QUEUED_HELMET_CONSTRUCT, task);
    answer(e, REFERENCE_HELMET_KEY, 0x7777);
    noop(e, &[QUEUED_FILE_ADD_CHILD]);
    let map = q_map(e, 5, found, add_result);
    let this = q_loader(e, &[(0x18, map)]);
    (this, task)
}

fn file_load_setup(e: &mut Engine, found: u32, file: u32) -> Ptr<QueuedFileLoad> {
    file_entry_doubles(e);
    e.register_double(QUEUED_FILE_ENTRY_GET_FILE_NAME, |_, _| 0x7777u32.into_ret());
    answer(e, MODEL_LOADER_FIND_LOADED_FILE, found);
    answer(e, JOB_QUEUED_FILE_ENTRY_GET_FILE, file);
    e.register_double(JOB_NI_ALLOC, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(LOADED_FILE_CONSTRUCT, |_, a| a[0].into_ret());
    e.register_double(LOG_MESSAGE, |_, _| Ret::default());
    let this = e.new_object::<QueuedFileLoad>();
    e.set(this, QueuedFileLoad::eContext, CONTEXT);
    e.set(this, QueuedFileLoad::eFileIndex, 1);
    this
}

fn file_entry_doubles(e: &mut Engine) {
    e.register_double(JOB_QUEUED_FILE_ENTRY_CONSTRUCT, |_, a| a[0].into_ret());
    noop(
        e,
        &[
            JOB_QUEUED_FILE_ENTRY_DESTRUCT,
            QUEUED_FILE_ENTRY_SET_FILE_NAME,
            QUEUED_FILE_ENTRY_FIND_FILE_ENTRY,
            MESH_DATA_POINTER_CONSTRUCT,
            MESH_DATA_POINTER_DESTRUCT,
            TASKS_LOADED_FILE_POINTER_DESTRUCT,
            TASKS_TASK_SET_DONE,
        ],
    );
    e.register_double(FILE_INDEX_OF_KIND, |_, a| (a[0] + 100).into_ret());
    for addr in [
        TASKS_LOADED_FILE_POINTER_CONSTRUCT,
        LOADED_FILE_POINTER_ASSIGN,
    ] {
        e.register_double(addr, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            a[0].into_ret()
        });
    }
    e.register_double(MESH_DATA_POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
}

fn stream_loads_a_root(e: &mut Engine) -> Ptr {
    let root = object(e, NODE_VTABLE);
    let root_name = text(e, "Scene Root");
    e.mem.set_u32(root.addr() + 8, root_name);
    e.register_double(BS_STREAM_LOAD, move |e, a| {
        let published = e.global::<u32>(LOADING_FILE_NAME);
        e.mem.set_u32(SCRATCH, published);
        set_stream_objects(e, Ptr::new(a[0]), &[root]);
        1u32.into_ret()
    });
    root
}

fn set_stream_objects(e: &mut Engine, stream: Ptr, objects: &[Ptr]) {
    let base = e.mem.alloc(4 * objects.len() as u32 + 4);
    for (i, object) in objects.iter().enumerate() {
        e.mem.set_u32(base + 4 * i as u32, object.addr());
    }
    e.mem.set_u32(stream.addr() + 0x21c + 4, base);
    e.mem
        .set_u32(stream.addr() + 0x21c + 0xc, objects.len() as u32);
}

fn list_node(e: &mut Engine, form: u32, next: u32) -> u32 {
    let holder = e.mem.alloc(0x30);
    e.mem.set_u32(holder + 0x20, form);
    let item = e.mem.alloc(8);
    e.mem.set_u32(item, holder);
    let node = e.mem.alloc(8);
    e.mem.set_u32(node, item);
    e.mem.set_u32(node + 4, next);
    node
}

fn kf_release_setup(
    e: &mut Engine,
    references: i32,
    manual: i32,
) -> (Ptr<ModelLoader>, Ptr<KFModel>) {
    qe(e);
    noop(e, &[KF_MODEL_PREPARE, KF_MODEL_DESTRUCTOR_BODY]);
    let model = e.new_object::<KFModel>();
    e.set(model, KFModel::iRefCount, references);
    e.set(model, KFModel::iManualRefCount, manual);
    let map = q_map(e, 8, Some(model.addr()), true);
    let this = q_loader(e, &[(0x4, map)]);
    answer(e, DATA_HANDLER_FLAG_BIT_2, 0);
    (this, model)
}

fn log(e: &mut Engine) {
    e.call_log = Some(vec![]);
}

fn finishing_model(e: &mut Engine, radius: f32) -> FinishSetup {
    let this = queued_model(e);
    e.set(this, QueuedModel::eContext, 0x21);
    let name = text(e, "meshes\\a.nif");
    e.mem.set_u32(this.addr() + 0x28, name);
    e.set(this, QueuedModel::eLODFadeMult, 2);
    let model = e.mem.alloc(0x10);
    let object = e.mem.alloc(0x10);
    e.mem.set_u32(object, OBJECT_VTABLE);
    e.mem.set_u32(model + 0xc, object);
    e.set(this, QueuedModel::spModel, Ptr::new(model));

    let fade_node = e.mem.alloc(0x40);
    let bound = e.mem.alloc(0x10);
    e.mem.set_f32(bound + 0xc, radius);
    e.mem.set_u32(fade_node + 0x20, bound);
    e.register_double(FADE_CAST, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.mem.set_u32(object + 4, fade_node);

    e.mem.set_u32(CELL_COUNT_SETTING + 4, 64);
    e.mem.set_f32(VISUAL_DISTANCE_SCALE_SETTING + 4, 10.0);
    e.mem.set_f32(FADE_RANGE_SCALE_SETTING + 4, 0.5);
    e.set_global(FILE_MAP_OWNER, OWNER_OBJECT);
    FinishSetup {
        this,
        model,
        object,
    }
}

fn recorder(e: &mut Engine, address: u32, arg: usize, result: u32) -> Rc<RefCell<Vec<String>>> {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = seen.clone();
    e.register_double(address, move |e, a| {
        sink.borrow_mut()
            .push(String::from_utf8_lossy(&e.mem.cstr(a[arg])).into_owned());
        result.into_ret()
    });
    seen
}

fn runnable_model(e: &mut Engine, name: &str) -> Ptr<QueuedModel> {
    let this = queued_model(e);
    let name = text(e, name);
    e.mem.set_u32(this.addr() + 0x28, name);
    e.set(this, QueuedModel::eContext, 0x21);
    this
}

fn model_with_path(e: &mut Engine, table: u32, path: &str) -> u32 {
    let path = tasks_text(e, path);
    constant(e, TASKS_SLOT_A, path);
    tasks_object(e, table, &[(0x14, TASKS_SLOT_A)], 0x20)
}

fn model_with_counts(e: &mut Engine, references: i32, manual: i32) -> u32 {
    let model = e.new_object::<Model>();
    e.set(model, Model::iRefCount, references);
    e.set(model, Model::iManualRefCount, manual);
    model.addr()
}

fn walk_doubles(e: &mut Engine, walks: Walks) {
    use std::cell::RefCell;
    use std::rc::Rc;
    let state = Rc::new(RefCell::new((walks, 0usize, 0usize)));
    for addr in [TASKS_MODEL_ITERATOR_CONSTRUCT, TASKS_KF_ITERATOR_CONSTRUCT] {
        let state = state.clone();
        e.register_double(addr, move |_, _| {
            let mut state = state.borrow_mut();
            state.1 += 1;
            state.2 = 0;
            Ret::default()
        });
    }
    let at_end = state.clone();
    e.register_double(MAP_ITERATOR_IS_DONE, move |_, _| {
        let state = at_end.borrow();
        ((state.2 >= state.0[state.1 - 1].len()) as u32).into_ret()
    });
    let next = state;
    e.register_double(MODEL_MAP_NEXT_ENTRY, move |e, a| {
        let mut state = next.borrow_mut();
        let (found, key, value) = state.0[state.1 - 1][state.2];
        state.2 += 1;
        if found {
            e.mem.set_u32(a[2], key);
            e.mem.set_u32(a[3], value);
        }
        (found as u32).into_ret()
    });
    noop(
        e,
        &[
            MODEL_ITERATOR_BASE_DESTRUCT,
            KF_ITERATOR_BASE_DESTRUCT,
            MODEL_RELEASE,
            KF_MODEL_RELEASE,
            OUTPUT_MODEL_MAP_CONTENTS,
            LOG_MESSAGE,
        ],
    );
}

fn queued_magic_item(e: &mut Engine, magic: Ptr, effect: u32) -> Ptr<QueuedMagicItem> {
    let this: Ptr<QueuedMagicItem> = e.new_object();
    e.mem.set_u32(this.addr(), KF_TASK_VTABLE);
    e.set(this, QueuedMagicItem::pMagicItem, magic);
    e.set(this, QueuedMagicItem::pEffectSetting, Ptr::new(effect));
    e.mem.set_u64(this.addr() + 0x10, 4 << 16);
    this
}

fn map_doubles(
    e: &mut Engine,
    constructors: &[(u32, u32)],
    next_entry: u32,
    entries: Vec<(u32, Vec<(u32, u32)>)>,
) {
    for (address, tag) in constructors {
        let tag = *tag;
        e.register_double(*address, move |e, a| {
            e.mem.set_u32(a[0], tag);
            Ret::default()
        });
    }
    let pending = Rc::new(RefCell::new(entries));
    let queues = pending.clone();
    e.register_double(MAP_ITERATOR_IS_DONE, move |e, a| {
        let tag = e.mem.u32(a[0]);
        let queues = queues.borrow();
        let left = queues
            .iter()
            .find(|(t, _)| *t == tag)
            .map_or(0, |q| q.1.len());
        u32::from(left == 0).into_ret()
    });
    e.register_double(next_entry, move |e, a| {
        let tag = e.mem.u32(a[1]);
        let mut queues = pending.borrow_mut();
        let queue = &mut queues.iter_mut().find(|(t, _)| *t == tag).unwrap().1;
        let (key, value) = queue.remove(0);
        e.mem.set_u32(a[2], key);
        e.mem.set_u32(a[3], value);
        1u32.into_ret()
    });
}

fn property_scene(e: &mut Engine, with_stream_name: bool) -> (Ptr<Model>, Ptr, u32, Ptr) {
    let shared_first = object(e, PLAIN_VTABLE);
    let shared_second = object(e, PLAIN_VTABLE);
    e.mem.set_u16(shared_first.addr() + 0x18, 5);
    e.mem.set_u16(shared_second.addr() + 0x18, 6);
    e.mem.set_u32(SHARED_PROPERTY_FIRST, shared_first.addr());
    e.mem.set_u32(SHARED_PROPERTY_SECOND, shared_second.addr());
    let root = object(e, NODE_VTABLE);
    let own_first = object(e, PLAIN_VTABLE);
    let own_second = object(e, PLAIN_VTABLE);
    e.mem.set_u16(own_first.addr() + 0x18, 5);
    e.mem.set_u16(own_second.addr() + 0x18, 6);
    let (first, second) = (own_first.addr(), own_second.addr());
    e.register_double(GET_PROPERTY, move |_, a| {
        match a[1] {
            PROPERTY_TYPE_FIRST => first,
            SECOND_TYPE => second,
            _ => 0,
        }
        .into_ret()
    });
    e.register_double(REMOVE_PROPERTY, |_, _| Ret::default());
    let this = model(e);
    let name = text(e, "meshes\\a.nif");
    let stream = stream_with(e, STREAM_NO_VTABLE, &[root]);
    if with_stream_name {
        e.mem.set_cstr(stream.addr() + 8, b"x.nif");
    }
    (this, stream, name, root)
}

fn model(e: &mut Engine) -> Ptr<Model> {
    e.new_object()
}

fn stream_with(e: &mut Engine, vtable: u32, objects: &[Ptr]) -> Ptr {
    let stream = Ptr::new(e.mem.alloc(0x230));
    e.mem.set_u32(stream.addr(), vtable);
    set_stream_objects(e, stream, objects);
    stream
}

fn task_object(e: &mut Engine, table: u32, events: &Events) -> u32 {
    let (run, cached) = (table + 0x7000_0000, table + 0x7000_0001);
    for (address, label) in [(run, "run"), (cached, "cached run")] {
        let sink = events.clone();
        e.register_double(address, move |_, a| {
            sink.borrow_mut().push(format!("{label} {:x}", a[0]));
            Ret::default()
        });
    }
    tasks_object(e, table, &[(0x20, run), (0x28, cached)], 0x40)
}

fn node_with_children(e: &mut Engine, children: &[Ptr]) -> Ptr {
    let node = Ptr::new(e.mem.alloc(0x100));
    let base = e.mem.alloc(4 * children.len() as u32 + 4);
    for (i, child) in children.iter().enumerate() {
        e.mem.set_u32(base + 4 * i as u32, child.addr());
    }
    e.mem.set_u32(node.addr() + 0x9c + 4, base);
    e.mem
        .set_u16(node.addr() + 0x9c + 0xa, children.len() as u16);
    node
}

fn face_gen(e: &mut Engine, cache: u32, hit: bool, field: u32) -> FaceGen {
    queue_doubles(e);
    let seen = events();
    let pair_task = task_object(e, 0x0300_3000, &seen);
    let name_task = task_object(e, 0x0300_5000, &seen);
    constant(e, QUEUED_FACE_GEN_FROM_PAIR, pair_task);
    constant(e, QUEUED_FACE_GEN_FROM_NAME, name_task);
    constant(e, FACE_GEN_GET_MODEL_CACHE, cache);
    let first_object = e.mem.alloc(0x10);
    let second_object = e.mem.alloc(0x10);
    e.mem.set_u32(second_object + 8, field);
    e.register_double(FACE_GEN_CACHE_LOOKUP, move |e, a| {
        if hit {
            e.mem.set_u32(a[2], first_object);
            e.mem.set_u32(a[3], second_object);
        }
        u32::from(hit).into_ret()
    });
    let names = events();
    for (address, name) in [
        (FACE_GEN_GET_AS_EGM_FILE, "EGM"),
        (FACE_GEN_GET_AS_TRI_FILE, "TRI"),
    ] {
        let sink = names.clone();
        e.register_double(address, move |e, a| {
            let file = tasks_text(e, &format!("{name}{}", a[2] as i32));
            e.mem.set_u32(a[0], file);
            sink.borrow_mut().push(format!(
                "{name} {} {}",
                String::from_utf8_lossy(&e.mem.cstr(a[1])),
                a[2] as i32
            ));
            Ret::default()
        });
    }
    let path = tasks_text(e, "Characters\\Head.nif");
    constant(e, 0x7300_0000, path);
    let model = tasks_object(e, 0x0300_6000, &[(0x14, 0x7300_0000)], 0x20);
    let this = loader_with_files(e, 0x0300_4000, 0);
    FaceGen { this, model }
}

fn form(e: &mut Engine, kind: u8) -> u32 {
    let address = e.mem.alloc(0x30);
    e.mem.set_u8(address + 4, kind);
    address
}

fn helmet_child(e: &mut Engine, answer: u32, marker: u32, part: u32) -> Ptr {
    let child = Ptr::new(e.mem.alloc(0x100));
    e.mem.set_u32(child.addr(), CHILD_VTABLE);
    e.mem.set_u32(child.addr() + 0xb0, answer);
    e.mem.set_u32(child.addr() + 0xb8, part);
    e.mem.set_u32(child.addr() + 0xbc, marker);
    for (i, value) in [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]
        .iter()
        .enumerate()
    {
        e.mem.set_f32(child.addr() + 0x34 + 4 * i as u32, *value);
    }
    child
}

fn background_clone_setup(
    e: &mut Engine,
    loaded: bool,
    accepted: bool,
) -> (Ptr<QueuedReference>, u32) {
    answer(e, JOB_REFERENCE_CELL, 0x7000);
    let tes = e.mem.alloc(0x10);
    e.set_global(JOB_TES_GLOBAL, tes);
    answer(e, TES_IS_CELL_LOADED, loaded as u32);
    answer(e, TES_REFERENCE_PREDICATE, accepted as u32);
    e.register_double(OBJECT_RELEASE, |_, _| Ret::default());
    let clone = e.mem.alloc(0x20);
    answer(e, ANSWER_A, clone);
    let job_reference = job_reference(e, &[(0x1c8, ANSWER_A)], 0);
    (task(e, job_reference), clone)
}

fn finishing(e: &mut Engine) -> Finishing {
    answer(e, JOB_TASK_STATE_AT_LEAST_4, 1);
    answer(e, JOB_TASK_STATE_IS_6, 0);
    answer(e, JOB_QUEUED_MODEL_GET_MODEL, 0x6400);
    e.register_double(TASKS_MODEL_POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    answer(e, JOB_REFERENCE_CELL, 0x7000);
    let tes = e.mem.alloc(0x10);
    e.set_global(JOB_TES_GLOBAL, tes);
    answer(e, TES_IS_CELL_LOADED, 1);
    answer(e, TES_REFERENCE_PREDICATE, 1);
    let other = e.mem.alloc(0x10);
    e.set_global(SPECIAL_REFERENCE, other);
    let queue = e.mem.alloc(0x10);
    let loader = loader(e);
    e.mem.set_u32(loader + 0x28, queue);
    e.register_double(BACKGROUND_CLONE_QUEUE_ADD, |_, _| Ret::default());

    let manager = e.mem.alloc(0x80);
    let table = e.mem.alloc(0x10);
    e.mem.set_u32(manager + 0x64, table);
    e.set_global(JOB_TASK_QUEUE, manager);
    e.register_double(JOB_QUEUE_TABLE_ADD, |_, _| Ret::default());
    let job_reference = job_reference(e, &[(0x224, NO), (0x220, NO)], 0x5000);
    let this = task(e, job_reference);
    e.set(this, QueuedReference::spQueuedModel, Ptr::new(0x6300));
    Finishing {
        this,
        job_reference,
    }
}

fn loader(e: &Engine) -> u32 {
    e.global::<u32>(MODEL_LOADER)
}

fn use_distant_3d_setup(
    e: &mut Engine,
    found: bool,
    has_fade_node: bool,
    fade_answer: u32,
) -> (Ptr<QueuedReference>, u32) {
    base_form_double(e);
    e.register_double(GET_DISTANT_MODEL_NAME, |e, a| {
        e.mem.set_cstr(a[0], b"distant.nif");
        Ret::default()
    });
    let model = e.mem.alloc(0x20);
    let root = e.mem.alloc(0x20);
    e.mem.set_u32(model + 0xc, root);
    e.register_double(JOB_MODEL_LOADER_FIND_MODEL, move |e, a| {
        if found {
            e.mem.set_u32(a[2], model);
        }
        Ret::default()
    });
    answer(e, ANSWER_A, fade_answer);
    vtable(e, OTHER_VTABLE, &[(0x10, ANSWER_A)]);
    let fade = if has_fade_node {
        job_object(e, OTHER_VTABLE, 0x20)
    } else {
        0
    };
    answer(e, ANSWER_B, fade);
    vtable(e, JOB_OBJECT_VTABLE, &[(0xc, ANSWER_B)]);
    let clone = job_object(e, JOB_OBJECT_VTABLE, 0x20);
    answer(e, NI_OBJECT_CLONE, clone);
    e.register_double(JOB_FADE_NODE_SET_LOD_MULT_TYPE, |_, _| Ret::default());
    e.register_double(JOB_MODEL_POINTER_RELEASE, |_, _| Ret::default());
    let job_reference = job_reference(e, &[], 0x5000);
    (task(e, job_reference), fade)
}

fn thread_update_setup(e: &mut Engine, tasks: Vec<u32>) -> Ptr<BackgroundCloneThread> {
    let mut waits = 0;
    e.register_double(THREAD_WAIT_FOR_WORK, move |e, a| {
        waits += 1;
        if waits == 2 {
            e.mem.set_u8(a[0] + 0x30, 1);
        }
        Ret::default()
    });
    let mut tasks = tasks.into_iter();
    e.register_double(CLONE_QUEUE_POP, move |e, a| {
        e.mem.set_u32(a[1], tasks.next().unwrap_or(0));
        Ret::default()
    });
    noop(
        e,
        &[
            JOB_INTERLOCKED_INCREMENT,
            THREAD_BEFORE_TASK,
            THREAD_AFTER_TASK,
            EMPTY_FUNCTION,
            IOMANAGER_ADD_POST_PROCESS_TASK,
        ],
    );
    decrement(e);
    e.register_double(TASK_GET_STATE, |e, a| e.mem.u32(a[0] + 0xc).into_ret());
    e.register_double(JOB_TASK_STATE_IS_6, |e, a| {
        ((e.mem.u32(a[0] + 0xc) == 6) as u32).into_ret()
    });
    e.register_double(TASK_CHANGE_STATE, |e, a| {
        let ok = e.mem.u32(a[0] + 0xc) == a[1];
        if ok {
            e.mem.set_u32(a[0] + 0xc, a[2]);
        }
        (ok as u32).into_ret()
    });
    vtable(e, JOB_TASK_VTABLE, &[(0x38, ANSWER_A)]);
    let this = e.new_object::<BackgroundCloneThread>();
    let queue = e.mem.alloc(0x40);
    e.set(
        this,
        BackgroundCloneThread::pCloneReferencesQueue,
        Ptr::<()>::new(queue),
    );
    e.mem.set_u32(this.addr() + 0x34, 5);
    this
}

fn decrement(e: &mut Engine) {
    e.register_double(JOB_INTERLOCKED_DECREMENT, |e, a| {
        let value = e.mem.i32(a[0]) - 1;
        e.mem.set_i32(a[0], value);
        value.into_ret()
    });
}

fn addons(e: &mut Engine, found_on: u32, flags: u8) -> Addons {
    let name = tasks_text(e, "addon.nif");
    constant(e, 0x7600_0000, name);
    let name_holder = tasks_object(e, 0x0300_d000, &[(0x14, 0x7600_0000)], 0x20);
    let addon = e.mem.alloc(0x80);
    let table = e.mem.u32(name_holder);
    e.mem.set_u32(addon + 0x30, table);
    e.mem.set_u8(addon + 0x5a, flags);
    let looked_up = Rc::new(Cell::new(0));
    let counter = looked_up.clone();
    e.register_double(0x7600_0001, move |e, a| {
        counter.set(counter.get() + 1);
        let found = counter.get() >= found_on;
        if found {
            e.mem.set_u32(a[2], 0x8800);
        }
        u32::from(found).into_ret()
    });
    let models = tasks_object(e, 0x0300_e000, &[(8, 0x7600_0001)], 0x20);
    let this = e.mem.alloc(0x40);
    e.mem.set_u32(this, models);
    constant(e, OBJECT_IS_OF_TYPE, 1);
    constant(e, NODE_ADDON_INDEX, 3);
    e.mem.set_u32(TASKS_DATA_HANDLER, 0x9100);
    constant(e, DATA_HANDLER_GET_ADDON_NODE, addon);
    constant(e, NODE_CHILD_COUNT, 0);
    constant(e, MODEL_LOADER_LOAD_FILE, 1);
    quiet(e, &[MODEL_DESTROY]);
    Addons { this }
}

fn job_tes_model(e: &mut Engine, text: &[u8]) -> u32 {
    let name = e.mem.alloc(0x20);
    e.mem.set_cstr(name, text);
    answer(e, ANSWER_B, name);
    vtable(e, JOB_OBJECT_VTABLE, &[(0x14, ANSWER_B)]);
    job_object(e, JOB_OBJECT_VTABLE, 0x40)
}

fn texture_setup(
    e: &mut Engine,
    texture: u32,
    state: u32,
    entry: u32,
) -> (Ptr<ModelLoader>, u32, Ptr) {
    qe(e);
    let task = q_task(e, 5);
    for palette in [
        TEXTURE_PALETTE_GET_TEXTURE_BY_NAME,
        TEXTURE_PALETTE_GET_TEXTURE_BY_ENTRY,
    ] {
        e.register_double(palette, move |e, a| {
            e.mem.set_u32(a[1], texture);
            Ret::default()
        });
    }
    answer(e, QUEUED_TEXTURE_STATE, state);
    answer(e, THREAD_QUEUED_FLAG_TEST, 0);
    answer(e, FIND_FILE_ENTRY, entry);
    noop(
        e,
        &[
            NORMALIZE_PATH,
            SPLIT_FILE_PATH,
            TASKS_LIST_NODE_ITEM_ADDRESS,
            QUEUED_FILE_ENTRY_SET_FILE_NAME,
            QUEUED_FILE_ADD_CHILD,
            QUEUED_FILE_ADD_ADDITIONAL_PARENT,
            QUEUED_TEXTURE_FLAG_SET,
            IO_MANAGER_WAKE,
        ],
    );
    answer(e, QUEUED_TEXTURE_FLAG_TEST, 0);
    answer(e, LOADER_QUEUED_TEXTURE, 0);
    for constructor in [
        QUEUED_TEXTURE_FROM_TEXTURE,
        QUEUED_TEXTURE_FROM_ENTRY,
        QUEUED_TEXTURE_FROM_NAME,
    ] {
        q_constructor(e, constructor, task);
    }
    let this = e.new_object::<ModelLoader>();
    let parent = block(e, 0x40);
    (this, task, parent)
}

fn prepare_palette_bucket_is_the_key_over_16_modulo_1001(e: &mut Engine, stage: u32) -> Vec<u32> {
    queue_engine(e);
    let key = [0u32, 15, 16, 0x1000, 0x0123_4560, 0xffff_ffff][0];
    if stage == 0 {
        return args![key].to_vec();
    }

    e.call(0x0043_c530, &args![key]);

    let key = [0u32, 15, 16, 0x1000, 0x0123_4560, 0xffff_ffff][1];
    if stage == 1 {
        return args![key].to_vec();
    }

    e.call(0x0043_c530, &args![key]);

    let key = [0u32, 15, 16, 0x1000, 0x0123_4560, 0xffff_ffff][2];
    if stage == 2 {
        return args![key].to_vec();
    }

    e.call(0x0043_c530, &args![key]);

    let key = [0u32, 15, 16, 0x1000, 0x0123_4560, 0xffff_ffff][3];
    if stage == 3 {
        return args![key].to_vec();
    }

    e.call(0x0043_c530, &args![key]);

    let key = [0u32, 15, 16, 0x1000, 0x0123_4560, 0xffff_ffff][4];
    if stage == 4 {
        return args![key].to_vec();
    }

    e.call(0x0043_c530, &args![key]);

    let key = [0u32, 15, 16, 0x1000, 0x0123_4560, 0xffff_ffff][5];
    if stage == 5 {
        return args![key].to_vec();
    }

    e.call(0x0043_c530, &args![key]);
    args![1001u32 * 16].to_vec()
}

fn prepare_task_key_is_shifted_arithmetically_by_16(e: &mut Engine, stage: u32) -> Vec<u32> {
    model_engine(e);
    let task = queued_model(e);
    e.mem.set_u64(task.addr() + 0x10, 0x8000_0000_0012_0000);
    if stage == 0 {
        return args![task].to_vec();
    }

    let _ = e.call(0x0043_cc80, &args![task]).u64();
    if stage == 1 {
        return args![task].to_vec();
    }

    e.call(0x0043_cc60, &args![task]);
    args![Ptr::<()>::new(task.addr() + 0x10)].to_vec()
}

fn prepare_biped_slot_entry_address_is_0x2c_plus_0x10_per_slot(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    helmet_engine(e);
    let block = Ptr::<()>::new(0x5000);
    if stage == 0 {
        return args![block, 0u32].to_vec();
    }

    e.call(0x0043_f220, &args![block, 0u32]);
    args![block, 3u32].to_vec()
}

fn prepare_name_model_queueing_builds_a_task_for_a_model_that_is_not_loaded(
    e: &mut Engine,
) -> Vec<u32> {
    let (this, _task, _, out) = model_setup(e, None);
    let parent = block(e, 0x40);
    args![this, 0x7878u32, out, 3u32, parent, 8u32, 1u8, 1u8, 1u8].to_vec()
}

fn prepare_name_model_queueing_handles_a_loaded_model(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (this, _task, _, out) = model_setup(e, Some(0x6060));
    let parent = block(e, 0x40);
    if stage == 0 {
        return args![this, 0x7878u32, out, 3u32, parent, 8u32, 0u8, 1u8, 0u8].to_vec();
    }

    e.call(
        0x0044_40d0,
        &args![this, 0x7878u32, out, 3u32, parent, 8u32, 0u8, 1u8, 0u8],
    );

    args![
        this,
        0x7878u32,
        out,
        3u32,
        Ptr::<()>::new(0),
        8u32,
        0u8,
        0u8,
        0u8
    ]
    .to_vec()
}

fn prepare_model_queueing_with_an_argument_starts_the_task_with_slot_0x30(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, _task, _, out) = model_setup(e, None);
    let parent = block(e, 0x40);
    if stage == 0 {
        return args![this, 0x7878u32, 0x99u32, out, 3u32, parent, 8u32, 1u8, 0u8, 1u8].to_vec();
    }

    e.call(
        0x0044_4350,
        &args![this, 0x7878u32, 0x99u32, out, 3u32, parent, 8u32, 1u8, 0u8, 1u8],
    );

    let (this, _task, _, out) = model_setup(e, Some(0x6060));
    args![this, 0x7878u32, 0x99u32, out, 3u32, parent, 8u32, 0u8, 1u8, 0u8].to_vec()
}

fn prepare_key_packing_takes_the_low_byte_and_word(e: &mut Engine) -> Vec<u32> {
    part_engine(e);
    let this: Ptr<IOTask> = e.new_object();
    args![this, 3u32, 0xdead_beefu32, 0x112u32, 0x1_abcdu32].to_vec()
}

fn prepare_priority_replaces_bits_16_to_23_of_the_key(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let task = e.new_object::<IOTask>();
    e.set(task, IOTask::Key, 0xffff_ffff_ffff_ffff);
    args![task, 0x12u8].to_vec()
}

fn prepare_kf_run_takes_the_loaders_model_and_sets_bit_1(e: &mut Engine) -> Vec<u32> {
    part_engine(e);
    let this = queued_kf(e, "a.kf");
    e.mem.set_u32(FIND_KF_ANSWER, 0x4b40);
    args![this].to_vec()
}

fn prepare_kf_run_reads_the_file_into_a_new_model(e: &mut Engine) -> Vec<u32> {
    part_engine(e);
    let this = queued_kf(e, "a.kf");
    args![this].to_vec()
}

fn prepare_kf_run_logs_a_file_that_cannot_be_opened_or_read(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    part_engine(e);
    let this = queued_kf(e, "a.kf");
    let _ = e.get(this, QueuedKF::pFileName);

    e.register_double(JOB_QUEUED_FILE_ENTRY_GET_FILE, |_, _| 0u32.into_ret());
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0043_e2a0, &args![this]);

    e.register_double(JOB_QUEUED_FILE_ENTRY_GET_FILE, |_, _| OPEN_FILE.into_ret());
    e.register_double(BS_STREAM_LOAD, |_, _| 0u32.into_ret());
    args![this].to_vec()
}

fn prepare_task_0043db30_is_queued_only_with_both_arguments(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    qe(e);
    let task = q_task(e, 5);
    q_constructor(e, TASK_CONSTRUCT_0043DB30, task);
    let this = e.new_object::<ModelLoader>();
    if stage == 0 {
        return args![this, 0u32, 2u32, 3u32].to_vec();
    }

    e.call(0x0044_4f10, &args![this, 0u32, 2u32, 3u32]);
    if stage == 1 {
        return args![this, 1u32, 0u32, 3u32].to_vec();
    }

    e.call(0x0044_4f10, &args![this, 1u32, 0u32, 3u32]);
    args![this, 1u32, 2u32, 3u32].to_vec()
}

fn prepare_run_keeps_a_texture_the_palette_already_has(e: &mut Engine, stage: u32) -> Vec<u32> {
    queue_engine(e);
    let this = run_scene(e);
    let entry = file_entry(e, 0, 0);
    e.set(this, QueuedTexture::pFileEntry, entry);

    let texture = e.mem.alloc(0x40);
    e.mem.set_u32(texture, TEXTURE_VTABLE);
    let surface = e.mem.alloc(0x80);
    e.mem.set_u32(texture + 0x24, surface);
    e.mem.set_u8(surface + 0x58 + 3, 3);
    e.register_double(TEXTURE_MAP_FIND, move |e, a| {
        e.mem.set_u32(a[3], texture);
        1u32.into_ret()
    });
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0043_c150, &args![this]);

    let _ = calls_to(&e, TASKS_MEMORY_CONTEXT_ENTER);

    let _ = (entry.addr() >> 4) % 1001;

    e.set(this, QueuedTexture::cFlags, 2);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x0043_c150, &args![this]);

    e.set(this, QueuedTexture::cFlags, 0);
    e.mem.set_u8(surface + 0x58 + 3, 4);
    args![this].to_vec()
}

fn prepare_run_looks_a_texture_up_by_name_without_a_file_entry(e: &mut Engine) -> Vec<u32> {
    queue_engine(e);
    let this = run_scene(e);
    let name = text(e, "a.dds");
    e.set(this, QueuedTexture::pFileName, name);
    let texture = e.mem.alloc(0x40);
    e.mem.set_u32(texture, TEXTURE_VTABLE);
    e.register_double(TEXTURE_PALETTE_GET_TEXTURE_BY_NAME, move |e, a| {
        e.mem.set_u32(a[1], texture);
        Ret::default()
    });
    args![this].to_vec()
}

fn prepare_run_loads_a_plain_texture_from_its_file(e: &mut Engine) -> Vec<u32> {
    queue_engine(e);
    let this = run_scene(e);
    let entry = file_entry(e, 0, 0);
    e.set(this, QueuedTexture::pFileEntry, entry);
    let file = open_file(e, "textures\\wall.dds");
    let _ = e.mem.u32(file.addr() + 4);
    e.register_double(JOB_QUEUED_FILE_ENTRY_GET_FILE, |e, a| {
        e.mem.u32(a[0] + 0x10).into_ret()
    });
    e.mem.set_u32(this.addr() + 0x10, file.addr());

    let tls = e.tls();
    e.mem.set_u32(tls + TLS_QUEUED_VALUE, 9);
    e.set(this, QueuedTexture::cFlags, 2);
    e.register_double(CREATE_TEXTURE_FROM_FILE, move |e, _| {
        let _tls = e.tls();

        0x7001u32.into_ret()
    });
    args![this].to_vec()
}

fn prepare_run_loads_an_environment_map_through_a_fixed_string(e: &mut Engine) -> Vec<u32> {
    queue_engine(e);
    let this = run_scene(e);
    let entry = file_entry(e, 0, 0);
    e.set(this, QueuedTexture::pFileEntry, entry);
    let file = open_file(e, "textures\\sky_e.dds");
    let _ = e.mem.u32(file.addr() + 4);
    e.register_double(JOB_QUEUED_FILE_ENTRY_GET_FILE, |e, a| {
        e.mem.u32(a[0] + 0x10).into_ret()
    });
    e.mem.set_u32(this.addr() + 0x10, file.addr());
    let tls = e.tls();
    e.mem.set_u32(tls + TLS_QUEUED_VALUE, 9);
    args![this].to_vec()
}

fn prepare_run_logs_why_no_file_could_be_opened(e: &mut Engine, stage: u32) -> Vec<u32> {
    queue_engine(e);
    let this = run_scene(e);
    e.register_double(JOB_QUEUED_FILE_ENTRY_GET_FILE, |_, _| 0u32.into_ret());

    let entry = file_entry(e, 0x8000_1234, 0xc000_0777);
    e.set(this, QueuedTexture::pFileEntry, entry);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0043_c150, &args![this]);

    let this = run_scene(e);
    let name = text(e, "missing.dds");
    e.set(this, QueuedTexture::pFileName, name);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x0043_c150, &args![this]);

    let this = run_scene(e);
    args![this].to_vec()
}

fn prepare_generate_key_packs_kind_counters_and_priority(e: &mut Engine) -> Vec<u32> {
    part_engine(e);
    let this: Ptr<IOTask> = e.new_object();
    e.mem.set_u64(this.addr() + 0x10, 0x0000_0001_0007_1234);
    e.mem.set_u32(KEY_COUNTER_FIRST, 0x1_2344);
    e.mem.set_u32(KEY_COUNTER_SECOND, 0x00ab_cdef);
    args![this].to_vec()
}

fn prepare_model_run_without_a_file_name_does_nothing(e: &mut Engine) -> Vec<u32> {
    model_engine(e);
    let this = runnable_model(e, "");
    args![this].to_vec()
}

fn prepare_model_run_takes_a_model_the_loader_already_has(e: &mut Engine) -> Vec<u32> {
    model_engine(e);
    e.set_global(FILE_MAP_OWNER, OWNER_OBJECT);
    e.register_double(JOB_MODEL_LOADER_FIND_MODEL, |e, a| {
        e.mem.set_u32(a[2], 0x5555);
        1u32.into_ret()
    });
    let this = runnable_model(e, "meshes\\a.nif");
    let _ = e.mem.u32(this.addr() + 0x28);
    args![this].to_vec()
}

fn prepare_model_run_loads_the_file_into_a_stream_and_builds_the_model(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    model_engine(e);
    e.set_global(FILE_MAP_OWNER, OWNER_OBJECT);
    let _ = stream_loads_a_root(e);
    let this = runnable_model(e, "meshes\\a.nif");
    let _ = e.mem.u32(this.addr() + 0x28);

    e.set(this, QueuedModel::cFlags, 0x21);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0043_ccf0, &args![this]);

    let loads = calls_to(&e, BS_STREAM_LOAD);

    let _ = loads[0][0];

    let _ = e.get(this, QueuedModel::spModel);

    e.set(this, QueuedModel::spModel, Ptr::NULL);
    e.set(this, QueuedModel::cFlags, 0x01);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x0043_ccf0, &args![this]);

    e.set(this, QueuedModel::spModel, Ptr::NULL);
    e.set(this, QueuedModel::cFlags, 0x00);
    args![this].to_vec()
}

fn prepare_model_run_logs_a_failed_load_unless_bit_10_allows_a_model(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    model_engine(e);
    e.set_global(FILE_MAP_OWNER, OWNER_OBJECT);
    e.register_double(BS_STREAM_LOAD, |_, _| 0u32.into_ret());
    let this = runnable_model(e, "meshes\\a.nif");
    let _ = e.mem.u32(this.addr() + 0x28);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0043_ccf0, &args![this]);

    e.set(this, QueuedModel::cFlags, 0x10);
    args![this].to_vec()
}

fn prepare_model_run_without_a_file_logs_find_or_builds_with_bit_10(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    model_engine(e);
    e.set_global(FILE_MAP_OWNER, OWNER_OBJECT);
    e.register_double(JOB_QUEUED_FILE_ENTRY_GET_FILE, |_, _| 0u32.into_ret());
    let this = runnable_model(e, "meshes\\a.nif");
    let _ = e.mem.u32(this.addr() + 0x28);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0043_ccf0, &args![this]);

    e.set(this, QueuedModel::cFlags, 0x10);
    args![this].to_vec()
}

fn prepare_model_finish_sets_the_fade_range_from_the_radius(e: &mut Engine) -> Vec<u32> {
    model_engine(e);
    let setup = finishing_model(e, 100.0);
    args![setup.this].to_vec()
}

fn prepare_model_finish_limits_the_range_to_the_world(e: &mut Engine) -> Vec<u32> {
    model_engine(e);
    let setup = finishing_model(e, 100.0);

    e.mem.set_u32(CELL_COUNT_SETTING + 4, 1);
    args![setup.this].to_vec()
}

fn prepare_model_finish_takes_a_tiny_radius_from_the_maximum_bound(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    model_engine(e);
    let setup = finishing_model(e, 0.0005);
    e.register_double(GET_BOUND_MAX, |e, a| {
        e.mem.set_f32(a[0] + 8, 20.0);
        a[0].into_ret()
    });
    if stage == 0 {
        return args![setup.this].to_vec();
    }

    e.call(0x0043_d180, &args![setup.this]);

    let _ = calls_to(&e, GET_BOUND_MAX);

    e.register_double(GET_BOUND_MAX, |e, a| {
        e.mem.set_f32(a[0] + 8, 0.0);
        a[0].into_ret()
    });
    args![setup.this].to_vec()
}

fn prepare_model_finish_uses_the_overridden_visual_distance_when_set(e: &mut Engine) -> Vec<u32> {
    model_engine(e);
    let setup = finishing_model(e, 100.0);
    e.set(setup.this, QueuedModel::mfOverriddenVisualDistance, 77.0);
    args![setup.this].to_vec()
}

fn prepare_model_finish_branches_on_flags_missing_objects_and_the_map(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    model_engine(e);
    let setup = finishing_model(e, 100.0);

    e.set(setup.this, QueuedModel::cFlags, 2);
    if stage == 0 {
        return args![setup.this].to_vec();
    }

    e.call(0x0043_d180, &args![setup.this]);

    e.set(setup.this, QueuedModel::cFlags, 8);
    if stage == 1 {
        return args![setup.this].to_vec();
    }

    e.call(0x0043_d180, &args![setup.this]);

    e.set(setup.this, QueuedModel::cFlags, 0);
    e.mem.set_u32(setup.object + 4, 0);
    if stage == 2 {
        return args![setup.this].to_vec();
    }

    e.call(0x0043_d180, &args![setup.this]);

    e.mem.set_u32(setup.model + 0xc, 0);
    if stage == 3 {
        return args![setup.this].to_vec();
    }

    e.call(0x0043_d180, &args![setup.this]);

    e.set(setup.this, QueuedModel::spModel, Ptr::NULL);
    args![setup.this].to_vec()
}

fn prepare_model_finish_replaces_the_model_when_the_map_has_one(e: &mut Engine) -> Vec<u32> {
    model_engine(e);
    let setup = finishing_model(e, 100.0);
    e.register_double(MODEL_LOADER_ADD_MODEL, |_, _| 0u32.into_ret());
    let _ = e.mem.u32(setup.this.addr() + 0x28);
    args![setup.this].to_vec()
}

fn prepare_queue_texture_queues_a_texture_found_in_the_palette(e: &mut Engine) -> Vec<u32> {
    let (this, _task, parent) = texture_setup(e, 0x5555, 1, 0);
    args![this, 0x7777u32, 4i32, parent].to_vec()
}

fn prepare_queue_texture_reports_false_for_a_found_texture_without_a_parent(
    e: &mut Engine,
) -> Vec<u32> {
    let (this, _, _) = texture_setup(e, 0x5555, 1, 0);
    args![this, 0x7777u32, 4i32, Ptr::<()>::new(0)].to_vec()
}

fn prepare_queue_texture_by_name_builds_a_task_from_the_file_entry(e: &mut Engine) -> Vec<u32> {
    let (this, _task, parent) = texture_setup(e, 0, 0, 0x6666);
    args![this, 0x7777u32, 4i32, parent].to_vec()
}

fn prepare_queue_texture_by_name_lets_a_queued_task_for_the_entry_be_taken_over(
    e: &mut Engine,
) -> Vec<u32> {
    let (this, task, parent) = texture_setup(e, 0, 0, 0x6666);
    answer(e, LOADER_QUEUED_TEXTURE, task);
    answer(e, TASK_GET_STATE, 1);
    answer(e, TASK_CHANGE_STATE, 1);
    args![this, 0x7777u32, 4i32, parent].to_vec()
}

fn prepare_queue_texture_by_name_builds_a_task_from_the_name_without_a_file_entry_variant_0(
    e: &mut Engine,
) -> Vec<u32> {
    let (texture, state) = [(0u32, 0u32), (0x5555, 3)][0];

    let (this, _task, parent) = texture_setup(e, texture, state, 0);
    args![this, 0x7777u32, 4i32, parent].to_vec()
}

fn prepare_queue_texture_by_name_builds_a_task_from_the_name_without_a_file_entry_variant_1(
    e: &mut Engine,
) -> Vec<u32> {
    let (texture, state) = [(0u32, 0u32), (0x5555, 3)][1];

    let (this, _task, parent) = texture_setup(e, texture, state, 0);
    args![this, 0x7777u32, 4i32, parent].to_vec()
}

fn prepare_post_process_body_queues_under_the_priority_byte(e: &mut Engine) -> Vec<u32> {
    model_engine(e);
    e.map(IO_MANAGER, 0x1000);
    e.mem.set_u32(IO_MANAGER + 0x64, 0x7200);
    let task = queued_model(e);

    e.mem.set_u64(task.addr() + 0x10, 0x0000_0001_0012_0000);
    args![Ptr::<()>::new(IO_MANAGER), task].to_vec()
}

fn prepare_find_model_stores_the_model_when_found(e: &mut Engine, stage: u32) -> Vec<u32> {
    tasks_engine(e);
    let this = e.mem.alloc(0x30);
    let out = e.mem.alloc(8);
    e.mem.set_u32(out, 0x1111);
    let map = lookup_map(e, 0x0300_0000, 0x5000);
    e.mem.set_u32(this, map);
    if stage == 0 {
        return args![this, 0x400u32, out].to_vec();
    }

    e.call(0x0044_72a0, &args![this, 0x400u32, out]);

    let map = lookup_map(e, 0x0301_0000, 0);
    e.mem.set_u32(this, map);
    args![this, 0x400u32, out].to_vec()
}

fn prepare_task_0043eaf0_gets_its_parent_and_is_stored(e: &mut Engine) -> Vec<u32> {
    qe(e);
    let task = q_task(e, 5);
    q_constructor(e, TASK_CONSTRUCT_0043EAF0, task);
    noop(e, &[QUEUED_FILE_ADD_CHILD]);
    let this = e.new_object::<ModelLoader>();
    let out = block(e, 4);
    let parent = block(e, 0x40);
    args![this, 0x11u32, out, 0x33u32, parent].to_vec()
}

fn prepare_tree_model_queueing_builds_the_task_and_stores_it(e: &mut Engine) -> Vec<u32> {
    qe(e);
    let task = q_task(e, 5);
    q_constructor(e, QUEUED_TREE_MODEL_CONSTRUCT, task);
    noop(e, &[QUEUED_FILE_ADD_CHILD]);
    let this = e.new_object::<ModelLoader>();
    let parent = block(e, 0x40);
    let out = block(e, 4);
    args![this, 0x1111u32, 0x2222u32, out, 4u32, parent, 6u32].to_vec()
}

fn prepare_drain_file_list_drains_the_list(e: &mut Engine) -> Vec<u32> {
    tasks_engine(e);
    let list = make_list(e, &["x", "y"]);
    let _ = recorder(e, MODEL_LOADER_QUEUE_KF, 1, 0);
    log(e);
    args![0x100u32, list, 4u32, 0x300u32, 0u32].to_vec()
}

fn prepare_drain_file_list_skips_empty_heads_and_applies_the_prefix(e: &mut Engine) -> Vec<u32> {
    tasks_engine(e);
    let list = make_list(e, &["", "z"]);
    let prefix = tasks_text(e, "Dir\\");
    let _ = recorder(e, MODEL_LOADER_QUEUE_KF, 1, 0);
    args![0x100u32, list, 4u32, 0x300u32, prefix].to_vec()
}

fn prepare_animation_idle_queueing_adds_the_task_to_the_idle_map_and_starts_it_variant_0(
    e: &mut Engine,
) -> Vec<u32> {
    let accepted = [true, false][0];

    qe(e);
    let task = q_task(e, 5);
    q_constructor(e, TASK_CONSTRUCT_0043E580, task);
    let map = q_map(e, 6, None, accepted);
    let this = q_loader(e, &[(0x10, map)]);
    args![this, 1u32, 2u32, 3u32, 4u32].to_vec()
}

fn prepare_animation_idle_queueing_adds_the_task_to_the_idle_map_and_starts_it_variant_1(
    e: &mut Engine,
) -> Vec<u32> {
    let accepted = [true, false][1];

    qe(e);
    let task = q_task(e, 5);
    q_constructor(e, TASK_CONSTRUCT_0043E580, task);
    let map = q_map(e, 6, None, accepted);
    let this = q_loader(e, &[(0x10, map)]);
    args![this, 1u32, 2u32, 3u32, 4u32].to_vec()
}

fn prepare_shader_property_flags_are_set_and_cleared_by_bit_number(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let property = e.mem.alloc(0x60);
    let _ = |e: &Engine, word: u32| e.mem.u32(property + 0x20 + 4 * word);
    let this = Ptr::<()>::new(property);
    e.mem.set_u32(property + 0x38, 9);
    if stage == 0 {
        return args![this, 0x23u32, 1u8].to_vec();
    }

    e.call(0x0044_1130, &args![this, 0x23u32, 1u8]);

    e.mem.set_u32(property + 0x38, 9);
    if stage == 1 {
        return args![this, 0x23u32, 1u8].to_vec();
    }

    e.call(0x0044_1130, &args![this, 0x23u32, 1u8]);

    if stage == 2 {
        return args![this, 0x24u32, 0u8].to_vec();
    }

    e.call(0x0044_1130, &args![this, 0x24u32, 0u8]);

    e.mem.set_u32(property + 0x20 + 4 * 2, 0xffff_ffff);
    args![this, 0x5fu32, 0u8].to_vec()
}

fn prepare_helmet_run_loads_the_face_gen_model_of_each_slot_in_use(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    helmet_engine(e);
    let subject = reference(e);
    let biped = biped_anim(e, subject, &[1, 4]);
    e.mem.set_u32(FACE_ANSWERS + 4, 0x5001);
    e.mem.set_u32(FACE_ANSWERS + 16, 0x5004);
    let this = queued_helmet(e, biped, subject, 3, 0);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0043_f240, &args![this]);

    let cancelled = queued_helmet(e, biped, subject, 6, 0);
    args![cancelled].to_vec()
}

fn prepare_begin_queued_file_builds_and_starts_a_queued_file(e: &mut Engine) -> Vec<u32> {
    tasks_engine(e);
    let seen = events();
    let task = task_object(e, 0x0300_3000, &seen);
    constant(e, QUEUED_NAMED_FILE_CONSTRUCT, task);
    log(e);
    args![0x100u32, 0x4000u32, 0x77u32].to_vec()
}

fn prepare_matrix_y_rotation_fills_cos_sin(e: &mut Engine) -> Vec<u32> {
    helmet_engine(e);
    let matrix = Ptr::<()>::new(e.mem.alloc(36));
    for i in 0..9 {
        e.mem.set_f32(matrix.addr() + 4 * i, 7.0);
    }
    args![matrix, 0.5f32].to_vec()
}

fn prepare_queue_models_queues_models_with_and_without_entries(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    tasks_engine(e);
    let list = make_list(e, &["a", "", "c"]);
    let _ = recorder(e, TASKS_MODEL_LOADER_QUEUE_MODEL, 1, 0);
    let _ = recorder(e, MODEL_LOADER_QUEUE_MODEL_WITH_ENTRY, 1, 0);
    log(e);
    if stage == 0 {
        return args![0x100u32, list, 0u32, 5u32, 0x300u32, 0u32].to_vec();
    }

    e.call(
        0x0044_63b0,
        &args![0x100u32, list, 0u32, 5u32, 0x300u32, 0u32],
    );

    let entries = e.mem.alloc(8);
    let array = e.mem.alloc(8);
    e.mem.set_u32(array, 2);
    e.mem.set_u32(array + 4, entries);
    e.mem.set_u32(entries, 0xe0);
    e.mem.set_u32(entries + 4, 0xe1);
    let prefix = tasks_text(e, "P\\");
    log(e);
    args![0x100u32, list, array, 5u32, 0x300u32, prefix].to_vec()
}

fn prepare_helmet_attach_attaches_each_cloned_node(e: &mut Engine) -> Vec<u32> {
    helmet_engine(e);
    let subject = reference(e);
    let biped = biped_anim(e, subject, &[]);
    let this = queued_helmet(e, biped, subject, 4, 1);
    e.mem.set_u32(this.addr() + 0xcc + 8, 0x3c02);
    e.mem.set_u32(this.addr() + 0x7c + 8, 0x5002);
    e.mem.set_u32(this.addr() + 0xcc + 12 * 4, 0x3c0c);
    args![this].to_vec()
}

fn prepare_queue_egm_file_queues_the_cached_pair(e: &mut Engine) -> Vec<u32> {
    tasks_engine(e);
    let g = face_gen(e, 0x5000, true, 1);
    log(e);
    args![g.this, g.model, 5u32, 0x300u32, 3u32].to_vec()
}

fn prepare_queue_egm_file_queues_both_sides_for_kind_nine(e: &mut Engine) -> Vec<u32> {
    tasks_engine(e);
    let g = face_gen(e, 0x5000, true, 1);
    log(e);
    args![g.this, g.model, 5u32, 0x300u32, 9u32].to_vec()
}

fn prepare_queue_egm_file_without_a_parent_queues_nothing_for_a_hit(e: &mut Engine) -> Vec<u32> {
    tasks_engine(e);
    let g = face_gen(e, 0x5000, true, 1);
    log(e);
    args![g.this, g.model, 5u32, 0u32, 3u32].to_vec()
}

fn prepare_queue_egm_file_falls_back_to_the_name_without_a_cache_hit_variant_0(
    e: &mut Engine,
) -> Vec<u32> {
    let (cache, hit, field) = [(0u32, true, 1u32), (0x5000, false, 1), (0x5000, true, 0)][0];

    tasks_engine(e);
    let g = face_gen(e, cache, hit, field);
    log(e);
    args![g.this, g.model, 5u32, 0x300u32, 3u32].to_vec()
}

fn prepare_queue_egm_file_falls_back_to_the_name_without_a_cache_hit_variant_1(
    e: &mut Engine,
) -> Vec<u32> {
    let (cache, hit, field) = [(0u32, true, 1u32), (0x5000, false, 1), (0x5000, true, 0)][1];

    tasks_engine(e);
    let g = face_gen(e, cache, hit, field);
    log(e);
    args![g.this, g.model, 5u32, 0x300u32, 3u32].to_vec()
}

fn prepare_queue_egm_file_falls_back_to_the_name_without_a_cache_hit_variant_2(
    e: &mut Engine,
) -> Vec<u32> {
    let (cache, hit, field) = [(0u32, true, 1u32), (0x5000, false, 1), (0x5000, true, 0)][2];

    tasks_engine(e);
    let g = face_gen(e, cache, hit, field);
    log(e);
    args![g.this, g.model, 5u32, 0x300u32, 3u32].to_vec()
}

fn prepare_kf_queueing_builds_a_task_from_the_name_or_the_loaded_model(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, _task, parent) = kf_setup(e, None);
    if stage == 0 {
        return args![this, 0x7a7au32, 9u32, parent].to_vec();
    }

    let (this, _task, parent) = kf_setup(e, Some(0x6161));
    args![this, 0x7a7au32, 9u32, parent].to_vec()
}

fn prepare_kf_queueing_without_a_parent_ignores_a_loaded_model(e: &mut Engine) -> Vec<u32> {
    let (this, _, _) = kf_setup(e, Some(0x6161));
    args![this, 0x7a7au32, 9u32, Ptr::<()>::new(0)].to_vec()
}

fn prepare_queue_texture_by_entry_queues_a_found_texture_or_none_without_a_parent(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, _task, parent) = texture_setup(e, 0x5555, 2, 0);
    if stage == 0 {
        return args![this, 0x6666u32, 3i32, parent].to_vec();
    }

    let (this, _, _) = texture_setup(e, 0x5555, 2, 0);
    args![this, 0x6666u32, 3i32, Ptr::<()>::new(0)].to_vec()
}

fn prepare_queue_texture_by_entry_builds_a_new_task_when_nothing_is_taken_over(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, _task, parent) = texture_setup(e, 0, 0, 0);
    if stage == 0 {
        return args![this, 0x6666u32, 3i32, parent].to_vec();
    }

    let (this, task, parent) = texture_setup(e, 0, 0, 0);
    answer(e, LOADER_QUEUED_TEXTURE, task);
    answer(e, TASK_GET_STATE, 1);
    answer(e, TASK_CHANGE_STATE, 1);
    args![this, 0x6666u32, 3i32, parent].to_vec()
}

fn prepare_kf_release_removes_and_deletes_an_unreferenced_model(e: &mut Engine) -> Vec<u32> {
    let (this, _model) = kf_release_setup(e, 0, 0);
    args![this, 0x7a7au32, 1u8].to_vec()
}

fn prepare_kf_release_keeps_referenced_models_and_removal_off(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, _) = kf_release_setup(e, 1, 0);
    if stage == 0 {
        return args![this, 0x7a7au32, 1u8].to_vec();
    }

    e.call(0x0044_5370, &args![this, 0x7a7au32, 1u8]);

    let (this, _) = kf_release_setup(e, 0, 0);
    args![this, 0x7a7au32, 0u8].to_vec()
}

fn prepare_kf_release_delays_the_free_while_the_data_handler_flag_is_set(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, _) = kf_release_setup(e, 0, 0);
    let handler = e.mem.alloc(0x250);
    e.set_global(DATA_HANDLER, handler);
    answer(e, DATA_HANDLER_FLAG_BIT_2, 1);
    if stage == 0 {
        return args![this, 0x7a7au32, 1u8].to_vec();
    }

    e.call(0x0044_5370, &args![this, 0x7a7au32, 1u8]);

    let (this, _) = kf_release_setup(e, 0, 0);
    e.set_global(DATA_HANDLER, 0u32);
    answer(e, DATA_HANDLER_FLAG_BIT_2, 1);
    args![this, 0x7a7au32, 1u8].to_vec()
}

fn prepare_kf_release_ignores_unknown_models(e: &mut Engine) -> Vec<u32> {
    qe(e);
    let map = q_map(e, 8, None, true);
    let this = q_loader(e, &[(0x4, map)]);
    args![this, 0x7a7au32, 1u8].to_vec()
}

fn prepare_load_kf_builds_a_queued_kf_when_the_map_has_none(e: &mut Engine) -> Vec<u32> {
    tasks_engine(e);
    let map = lookup_map(e, 0x0300_0000, 0);
    let this = e.mem.alloc(0x30);
    e.mem.set_u32(this + 4, map);
    e.register_double(QUEUED_KF_CONSTRUCT, |_, _| Ret::default());
    e.register_double(QUEUED_KF_RUN, |_, _| Ret::default());
    e.register_double(QUEUED_KF_FINISH, |e, a| {
        e.mem.set_u32(a[0] + 0x30, 0x7000);
        Ret::default()
    });
    e.register_double(QUEUED_KF_DESTRUCT, |_, _| Ret::default());
    e.register_double(KF_MODEL_ADD_MANUAL_REFERENCE, |_, _| Ret::default());
    log(e);
    args![this, 0x400u32].to_vec()
}

fn prepare_load_kf_logs_a_known_model_with_a_zero_reference_total(e: &mut Engine) -> Vec<u32> {
    tasks_engine(e);
    let map = lookup_map(e, 0x0300_0000, 0x7000);
    let this = e.mem.alloc(0x30);
    e.mem.set_u32(this + 4, map);
    constant(e, KF_MODEL_REFERENCE_TOTAL, 0);
    e.register_double(LOG_MESSAGE, |_, _| Ret::default());
    e.register_double(KF_MODEL_ADD_MANUAL_REFERENCE, |_, _| Ret::default());
    log(e);
    args![this, 0x400u32].to_vec()
}

fn prepare_load_kf_returns_zero_without_a_model(e: &mut Engine) -> Vec<u32> {
    tasks_engine(e);
    let map = lookup_map(e, 0x0300_0000, 0);
    let this = e.mem.alloc(0x30);
    e.mem.set_u32(this + 4, map);
    for address in [
        QUEUED_KF_CONSTRUCT,
        QUEUED_KF_RUN,
        QUEUED_KF_FINISH,
        QUEUED_KF_DESTRUCT,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    log(e);
    args![this, 0x400u32].to_vec()
}

fn prepare_helmet_queueing_adds_a_new_task_to_the_map_and_starts_it(e: &mut Engine) -> Vec<u32> {
    let (this, _task) = helmet_setup(e, None, true);
    let out = block(e, 4);
    let parent = block(e, 0x40);
    let job_reference = block(e, 0x100);
    args![this, job_reference, out, 0x55u32, parent, 0x66u32].to_vec()
}

fn prepare_helmet_queueing_clears_a_refused_task_and_keeps_a_known_one(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, _) = helmet_setup(e, None, false);
    let out = block(e, 4);
    let job_reference = block(e, 0x100);
    if stage == 0 {
        return args![
            this,
            job_reference,
            out,
            0x55u32,
            Ptr::<()>::new(0),
            0x66u32
        ]
        .to_vec();
    }

    e.call(
        0x0044_50c0,
        &args![
            this,
            job_reference,
            out,
            0x55u32,
            Ptr::<()>::new(0),
            0x66u32
        ],
    );

    let (this, _) = helmet_setup(e, Some(0x4242), true);
    let out = block(e, 4);
    let job_reference = block(e, 0x100);
    args![
        this,
        job_reference,
        out,
        0x55u32,
        Ptr::<()>::new(0),
        0x66u32
    ]
    .to_vec()
}

fn prepare_queue_face_gen_file_builds_a_file_when_none_is_loaded(e: &mut Engine) -> Vec<u32> {
    tasks_engine(e);
    queue_doubles(e);
    let seen = events();
    let task = task_object(e, 0x0300_3000, &seen);
    constant(e, QUEUED_FACE_GEN_FROM_NAME, task);
    let this = loader_with_files(e, 0x0300_4000, 0);
    log(e);
    args![this, 0x4000u32, 5u32, 0x300u32, 1u32].to_vec()
}

fn prepare_queue_face_gen_file_uses_the_loaded_file_when_there_is_a_parent(
    e: &mut Engine,
) -> Vec<u32> {
    tasks_engine(e);
    queue_doubles(e);
    let seen = events();
    let task = task_object(e, 0x0300_3000, &seen);
    constant(e, QUEUED_FACE_GEN_FROM_FILE, task);
    let this = loader_with_files(e, 0x0300_4000, 0x6000);
    log(e);
    args![this, 0x4000u32, 5u32, 0x300u32, 1u32].to_vec()
}

fn prepare_queue_face_gen_file_does_nothing_for_a_loaded_file_without_parent(
    e: &mut Engine,
) -> Vec<u32> {
    tasks_engine(e);
    queue_doubles(e);
    let this = loader_with_files(e, 0x0300_4000, 0x6000);
    log(e);
    args![this, 0x4000u32, 5u32, 0u32, 1u32].to_vec()
}

fn prepare_helmet_queue_me_queues_each_slot_in_use(e: &mut Engine) -> Vec<u32> {
    helmet_engine(e);
    let subject = reference(e);
    let biped = biped_anim(e, subject, &[2, 5]);
    let this = queued_helmet(e, biped, subject, 0, 0);
    e.mem.set_u64(this.addr() + 0x10, 6 << 16);
    args![this].to_vec()
}

fn prepare_background_clone_stores_and_releases_the_clone_of_a_loaded_cell(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let (this, _clone) = background_clone_setup(e, true, true);
    args![this].to_vec()
}

fn prepare_background_clone_answers_true_for_a_loaded_cell_without_cloning(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let (this, _) = background_clone_setup(e, true, false);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0044_0a90, &args![this]);

    engine(e);
    let (this, _) = background_clone_setup(e, true, true);
    let job_reference = e.get(this, QueuedReference::pRef);
    let tls = e.tls();
    e.mem.set_u32(tls + 0x264, job_reference.addr());
    e.mem.set_u32(tls + 0x260, 0x6500);
    args![this].to_vec()
}

fn prepare_background_clone_answers_false_for_an_unloaded_cell(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let (this, _) = background_clone_setup(e, false, true);
    args![this].to_vec()
}

fn prepare_tree_queue_models_without_a_reference_keeps_the_base_multiplier(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let this = tree_queue_setup(e, 1, 1);
    e.set(this, QueuedReference::pRef, Ptr::NULL);

    answer(e, REFERENCE_BASE_FORM, 0);
    args![this].to_vec()
}

fn prepare_tree_queue_models_picks_the_lod_multiplier_variant_0(e: &mut Engine) -> Vec<u32> {
    let (first, second, _lod) = [(0u32, 0u32, 3u32), (1, 0, 6), (0, 1, 0xa), (1, 1, 0xa)][0];

    engine(e);
    let this = tree_queue_setup(e, first, second);
    let _ = e.get(this, QueuedReference::pRef);
    args![this].to_vec()
}

fn prepare_tree_queue_models_picks_the_lod_multiplier_variant_1(e: &mut Engine) -> Vec<u32> {
    let (first, second, _lod) = [(0u32, 0u32, 3u32), (1, 0, 6), (0, 1, 0xa), (1, 1, 0xa)][1];

    engine(e);
    let this = tree_queue_setup(e, first, second);
    let _ = e.get(this, QueuedReference::pRef);
    args![this].to_vec()
}

fn prepare_tree_queue_models_picks_the_lod_multiplier_variant_2(e: &mut Engine) -> Vec<u32> {
    let (first, second, _lod) = [(0u32, 0u32, 3u32), (1, 0, 6), (0, 1, 0xa), (1, 1, 0xa)][2];

    engine(e);
    let this = tree_queue_setup(e, first, second);
    let _ = e.get(this, QueuedReference::pRef);
    args![this].to_vec()
}

fn prepare_tree_queue_models_picks_the_lod_multiplier_variant_3(e: &mut Engine) -> Vec<u32> {
    let (first, second, _lod) = [(0u32, 0u32, 3u32), (1, 0, 6), (0, 1, 0xa), (1, 1, 0xa)][3];

    engine(e);
    let this = tree_queue_setup(e, first, second);
    let _ = e.get(this, QueuedReference::pRef);
    args![this].to_vec()
}

fn prepare_use_distant_3d_sets_the_lod_type_of_the_fade_node_and_attaches_it(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let (this, _fade) = use_distant_3d_setup(e, true, true, 1);
    args![this].to_vec()
}

fn prepare_use_distant_3d_attaches_a_fade_node_without_the_lod_change_when_slot_10_is_zero(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let (this, _fade) = use_distant_3d_setup(e, true, true, 0);
    args![this].to_vec()
}

fn prepare_use_distant_3d_lets_a_clone_without_fade_node_go(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let (this, _) = use_distant_3d_setup(e, true, false, 0);
    args![this].to_vec()
}

fn prepare_use_distant_3d_without_a_model_only_releases_the_pointer(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let (this, _) = use_distant_3d_setup(e, false, true, 1);
    args![this].to_vec()
}

fn prepare_tree_billboard_creates_the_distant_node_and_deletes_it_again(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    model_engine(e);
    let this: Ptr<QueuedTreeBillboard> = e.new_object();
    let data: Ptr<TreeBillboardData> = e.new_object();
    e.set(this, QueuedTreeBillboard::pBillboardData, data.cast());
    let tree = e.mem.alloc(0x20);
    e.mem.set_u32(tree + 0xc, 9);
    e.set(data, TreeBillboardData::pTree, Ptr::new(tree));
    e.set(data, TreeBillboardData::iCellChunk, 11);
    e.set(data, TreeBillboardData::iCellKey, 12);
    e.set(data, TreeBillboardData::pInstancedNode, Ptr::new(13));

    e.set(data, TreeBillboardData::iArraySize, 0x1_0005);
    e.set(data, TreeBillboardData::pLocArray, Ptr::new(15));
    e.set(data, TreeBillboardData::pColorArray, Ptr::new(16));
    e.register_double(BUILD_DISTANT_3D, |_, _| 0x0ff6_0000u32.into_ret());
    e.map(0x0ff6_0000, 0x1000);
    e.mem.set_u32(0x0ff6_0000, OBJECT_VTABLE);
    e.register_double(CREATE_BILLBOARD_INSTANCES, |e, a| {
        let record: Vec<u32> = (0..3).map(|i| e.mem.u32(a[3] + i * 4)).collect();
        e.mem.set_u32(SCRATCH, record[0]);
        e.mem.set_u32(SCRATCH + 4, record[1]);
        e.mem.set_u32(SCRATCH + 8, record[2]);
        Ret::default()
    });
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0043_d750, &args![this]);

    let _ = calls_to(&e, CREATE_BILLBOARD_INSTANCES);

    e.register_double(BUILD_DISTANT_3D, |_, _| 0u32.into_ret());
    args![this].to_vec()
}

fn prepare_load_file_builds_a_queued_model_when_the_map_has_none(e: &mut Engine) -> Vec<u32> {
    tasks_engine(e);
    let map = lookup_map(e, 0x0300_0000, 0);
    let this = e.mem.alloc(0x30);
    e.mem.set_u32(this, map);
    let model = 0x5000;
    e.register_double(QUEUED_MODEL_CONSTRUCT, |_, _| Ret::default());
    e.register_double(QUEUED_MODEL_SET_FLAG_20, |_, _| Ret::default());
    e.register_double(SET_FLAG_BIT_10, |_, _| Ret::default());
    e.register_double(QUEUED_MODEL_RUN, |_, _| Ret::default());
    e.register_double(QUEUED_MODEL_FINISH, move |e, a| {
        e.mem.set_u32(a[0] + 0x30, model);
        Ret::default()
    });
    e.register_double(QUEUED_MODEL_DESTRUCT, |_, _| Ret::default());
    e.register_double(TASKS_ADD_REFERENCE, |_, _| Ret::default());
    constant(e, MODEL_OBJECT_3D, 0x6000);
    log(e);
    let name = 0x400;
    args![this, name, 3u32, 1u8, 0u32, 1u8, 0u8].to_vec()
}

fn prepare_load_file_uses_a_known_model_and_logs_a_zero_reference_total(
    e: &mut Engine,
) -> Vec<u32> {
    tasks_engine(e);
    let map = lookup_map(e, 0x0300_0000, 0x5000);
    let this = e.mem.alloc(0x30);
    e.mem.set_u32(this, map);
    constant(e, MODEL_REFERENCE_TOTAL, 0);
    e.register_double(LOG_MESSAGE, |_, _| Ret::default());
    e.register_double(TASKS_ADD_REFERENCE, |_, _| Ret::default());
    constant(e, MODEL_OBJECT_3D, 0x6000);
    log(e);
    args![this, 0x400u32, 3u32, 1u8, 0u32, 1u8, 1u8].to_vec()
}

fn prepare_load_file_returns_zero_without_a_model(e: &mut Engine) -> Vec<u32> {
    tasks_engine(e);
    let map = lookup_map(e, 0x0300_0000, 0);
    let this = e.mem.alloc(0x30);
    e.mem.set_u32(this, map);
    for address in [
        QUEUED_MODEL_CONSTRUCT,
        QUEUED_MODEL_SET_FLAG_20,
        SET_FLAG_BIT_10,
        QUEUED_MODEL_RUN,
        QUEUED_MODEL_FINISH,
        QUEUED_MODEL_DESTRUCT,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    args![this, 0x400u32, 3u32, 1u8, 0u32, 1u8, 0u8].to_vec()
}

fn prepare_jip_h06_seam_sees_the_loaded_object_variant_0(e: &mut Engine, stage: u32) -> Vec<u32> {
    use engine_core::extend::{jip_patches, Owner, SiteSlot};
    fn seen(_: &mut Engine, a: &[u32]) -> Option<u32> {
        REQUESTS.with(|v| v.borrow_mut().push(a.to_vec()));
        Some(0x1234)
    }
    let word = [
        0,
        jip_patches::FIXES,
        jip_patches::INSTALLED,
        jip_patches::INSTALLED | jip_patches::FIXES,
    ][0];

    let model = [0x5000u32, 0][0];

    let _installed = word & jip_patches::INSTALLED != 0;
    REQUESTS.with(|v| v.borrow_mut().clear());
    tasks_engine(e);
    let map = lookup_map(e, 0x0300_0000, model);
    let this = e.mem.alloc(0x30);
    e.mem.set_u32(this, map);
    for address in [
        QUEUED_MODEL_CONSTRUCT,
        QUEUED_MODEL_SET_FLAG_20,
        SET_FLAG_BIT_10,
        QUEUED_MODEL_RUN,
        QUEUED_MODEL_FINISH,
        QUEUED_MODEL_DESTRUCT,
        TASKS_ADD_REFERENCE,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    constant(e, MODEL_REFERENCE_TOTAL, 1);
    constant(e, MODEL_OBJECT_3D, 0x6000);
    e.set_jip_patches(word);
    e.on_site(SiteSlot::new(Owner::Jip, 0x0044_7155), seen);
    log(e);
    if stage == 0 {
        return args![this, 0x400u32, 3u32, 1u8, 0u32, 1u8, 0u8].to_vec();
    }

    let _ = e.call(
        0x0044_7080,
        &args![this, 0x400u32, 3u32, 1u8, 0u32, 1u8, 0u8],
    );
    let _ = if model != 0 { 0x6000 } else { 0 };

    if model != 0 {}
    let _ = REQUESTS.with(|v| v.borrow().clone());

    let model = [0x5000u32, 0][1];

    let _ = word & jip_patches::INSTALLED != 0;
    REQUESTS.with(|v| v.borrow_mut().clear());
    tasks_engine(e);
    let map = lookup_map(e, 0x0300_0000, model);
    let this = e.mem.alloc(0x30);
    e.mem.set_u32(this, map);
    for address in [
        QUEUED_MODEL_CONSTRUCT,
        QUEUED_MODEL_SET_FLAG_20,
        SET_FLAG_BIT_10,
        QUEUED_MODEL_RUN,
        QUEUED_MODEL_FINISH,
        QUEUED_MODEL_DESTRUCT,
        TASKS_ADD_REFERENCE,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    constant(e, MODEL_REFERENCE_TOTAL, 1);
    constant(e, MODEL_OBJECT_3D, 0x6000);
    e.set_jip_patches(word);
    e.on_site(SiteSlot::new(Owner::Jip, 0x0044_7155), seen);
    log(e);
    args![this, 0x400u32, 3u32, 1u8, 0u32, 1u8, 0u8].to_vec()
}

fn prepare_jip_h06_seam_sees_the_loaded_object_variant_1(e: &mut Engine, stage: u32) -> Vec<u32> {
    use engine_core::extend::{jip_patches, Owner, SiteSlot};
    fn seen(_: &mut Engine, a: &[u32]) -> Option<u32> {
        REQUESTS.with(|v| v.borrow_mut().push(a.to_vec()));
        Some(0x1234)
    }
    let word = [
        0,
        jip_patches::FIXES,
        jip_patches::INSTALLED,
        jip_patches::INSTALLED | jip_patches::FIXES,
    ][1];

    let model = [0x5000u32, 0][0];

    let _installed = word & jip_patches::INSTALLED != 0;
    REQUESTS.with(|v| v.borrow_mut().clear());
    tasks_engine(e);
    let map = lookup_map(e, 0x0300_0000, model);
    let this = e.mem.alloc(0x30);
    e.mem.set_u32(this, map);
    for address in [
        QUEUED_MODEL_CONSTRUCT,
        QUEUED_MODEL_SET_FLAG_20,
        SET_FLAG_BIT_10,
        QUEUED_MODEL_RUN,
        QUEUED_MODEL_FINISH,
        QUEUED_MODEL_DESTRUCT,
        TASKS_ADD_REFERENCE,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    constant(e, MODEL_REFERENCE_TOTAL, 1);
    constant(e, MODEL_OBJECT_3D, 0x6000);
    e.set_jip_patches(word);
    e.on_site(SiteSlot::new(Owner::Jip, 0x0044_7155), seen);
    log(e);
    if stage == 0 {
        return args![this, 0x400u32, 3u32, 1u8, 0u32, 1u8, 0u8].to_vec();
    }

    let _ = e.call(
        0x0044_7080,
        &args![this, 0x400u32, 3u32, 1u8, 0u32, 1u8, 0u8],
    );
    let _ = if model != 0 { 0x6000 } else { 0 };

    if model != 0 {}
    let _ = REQUESTS.with(|v| v.borrow().clone());

    let model = [0x5000u32, 0][1];

    let _ = word & jip_patches::INSTALLED != 0;
    REQUESTS.with(|v| v.borrow_mut().clear());
    tasks_engine(e);
    let map = lookup_map(e, 0x0300_0000, model);
    let this = e.mem.alloc(0x30);
    e.mem.set_u32(this, map);
    for address in [
        QUEUED_MODEL_CONSTRUCT,
        QUEUED_MODEL_SET_FLAG_20,
        SET_FLAG_BIT_10,
        QUEUED_MODEL_RUN,
        QUEUED_MODEL_FINISH,
        QUEUED_MODEL_DESTRUCT,
        TASKS_ADD_REFERENCE,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    constant(e, MODEL_REFERENCE_TOTAL, 1);
    constant(e, MODEL_OBJECT_3D, 0x6000);
    e.set_jip_patches(word);
    e.on_site(SiteSlot::new(Owner::Jip, 0x0044_7155), seen);
    log(e);
    args![this, 0x400u32, 3u32, 1u8, 0u32, 1u8, 0u8].to_vec()
}

fn prepare_jip_h06_seam_sees_the_loaded_object_variant_2(e: &mut Engine, stage: u32) -> Vec<u32> {
    use engine_core::extend::{jip_patches, Owner, SiteSlot};
    fn seen(_: &mut Engine, a: &[u32]) -> Option<u32> {
        REQUESTS.with(|v| v.borrow_mut().push(a.to_vec()));
        Some(0x1234)
    }
    let word = [
        0,
        jip_patches::FIXES,
        jip_patches::INSTALLED,
        jip_patches::INSTALLED | jip_patches::FIXES,
    ][2];

    let model = [0x5000u32, 0][0];

    let _installed = word & jip_patches::INSTALLED != 0;
    REQUESTS.with(|v| v.borrow_mut().clear());
    tasks_engine(e);
    let map = lookup_map(e, 0x0300_0000, model);
    let this = e.mem.alloc(0x30);
    e.mem.set_u32(this, map);
    for address in [
        QUEUED_MODEL_CONSTRUCT,
        QUEUED_MODEL_SET_FLAG_20,
        SET_FLAG_BIT_10,
        QUEUED_MODEL_RUN,
        QUEUED_MODEL_FINISH,
        QUEUED_MODEL_DESTRUCT,
        TASKS_ADD_REFERENCE,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    constant(e, MODEL_REFERENCE_TOTAL, 1);
    constant(e, MODEL_OBJECT_3D, 0x6000);
    e.set_jip_patches(word);
    e.on_site(SiteSlot::new(Owner::Jip, 0x0044_7155), seen);
    log(e);
    if stage == 0 {
        return args![this, 0x400u32, 3u32, 1u8, 0u32, 1u8, 0u8].to_vec();
    }

    let _ = e.call(
        0x0044_7080,
        &args![this, 0x400u32, 3u32, 1u8, 0u32, 1u8, 0u8],
    );
    let _ = if model != 0 { 0x6000 } else { 0 };

    if model != 0 {}
    let _ = REQUESTS.with(|v| v.borrow().clone());

    let model = [0x5000u32, 0][1];

    let _ = word & jip_patches::INSTALLED != 0;
    REQUESTS.with(|v| v.borrow_mut().clear());
    tasks_engine(e);
    let map = lookup_map(e, 0x0300_0000, model);
    let this = e.mem.alloc(0x30);
    e.mem.set_u32(this, map);
    for address in [
        QUEUED_MODEL_CONSTRUCT,
        QUEUED_MODEL_SET_FLAG_20,
        SET_FLAG_BIT_10,
        QUEUED_MODEL_RUN,
        QUEUED_MODEL_FINISH,
        QUEUED_MODEL_DESTRUCT,
        TASKS_ADD_REFERENCE,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    constant(e, MODEL_REFERENCE_TOTAL, 1);
    constant(e, MODEL_OBJECT_3D, 0x6000);
    e.set_jip_patches(word);
    e.on_site(SiteSlot::new(Owner::Jip, 0x0044_7155), seen);
    log(e);
    args![this, 0x400u32, 3u32, 1u8, 0u32, 1u8, 0u8].to_vec()
}

fn prepare_jip_h06_seam_sees_the_loaded_object_variant_3(e: &mut Engine, stage: u32) -> Vec<u32> {
    use engine_core::extend::{jip_patches, Owner, SiteSlot};
    fn seen(_: &mut Engine, a: &[u32]) -> Option<u32> {
        REQUESTS.with(|v| v.borrow_mut().push(a.to_vec()));
        Some(0x1234)
    }
    let word = [
        0,
        jip_patches::FIXES,
        jip_patches::INSTALLED,
        jip_patches::INSTALLED | jip_patches::FIXES,
    ][3];

    let model = [0x5000u32, 0][0];

    let _installed = word & jip_patches::INSTALLED != 0;
    REQUESTS.with(|v| v.borrow_mut().clear());
    tasks_engine(e);
    let map = lookup_map(e, 0x0300_0000, model);
    let this = e.mem.alloc(0x30);
    e.mem.set_u32(this, map);
    for address in [
        QUEUED_MODEL_CONSTRUCT,
        QUEUED_MODEL_SET_FLAG_20,
        SET_FLAG_BIT_10,
        QUEUED_MODEL_RUN,
        QUEUED_MODEL_FINISH,
        QUEUED_MODEL_DESTRUCT,
        TASKS_ADD_REFERENCE,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    constant(e, MODEL_REFERENCE_TOTAL, 1);
    constant(e, MODEL_OBJECT_3D, 0x6000);
    e.set_jip_patches(word);
    e.on_site(SiteSlot::new(Owner::Jip, 0x0044_7155), seen);
    log(e);
    if stage == 0 {
        return args![this, 0x400u32, 3u32, 1u8, 0u32, 1u8, 0u8].to_vec();
    }

    let _ = e.call(
        0x0044_7080,
        &args![this, 0x400u32, 3u32, 1u8, 0u32, 1u8, 0u8],
    );
    let _ = if model != 0 { 0x6000 } else { 0 };

    if model != 0 {}
    let _ = REQUESTS.with(|v| v.borrow().clone());

    let model = [0x5000u32, 0][1];

    let _ = word & jip_patches::INSTALLED != 0;
    REQUESTS.with(|v| v.borrow_mut().clear());
    tasks_engine(e);
    let map = lookup_map(e, 0x0300_0000, model);
    let this = e.mem.alloc(0x30);
    e.mem.set_u32(this, map);
    for address in [
        QUEUED_MODEL_CONSTRUCT,
        QUEUED_MODEL_SET_FLAG_20,
        SET_FLAG_BIT_10,
        QUEUED_MODEL_RUN,
        QUEUED_MODEL_FINISH,
        QUEUED_MODEL_DESTRUCT,
        TASKS_ADD_REFERENCE,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    constant(e, MODEL_REFERENCE_TOTAL, 1);
    constant(e, MODEL_OBJECT_3D, 0x6000);
    e.set_jip_patches(word);
    e.on_site(SiteSlot::new(Owner::Jip, 0x0044_7155), seen);
    log(e);
    args![this, 0x400u32, 3u32, 1u8, 0u32, 1u8, 0u8].to_vec()
}

fn prepare_helmet_check_finished_without_bit_1_is_the_file_check(e: &mut Engine) -> Vec<u32> {
    helmet_engine(e);
    let this = queued_helmet(e, Ptr::NULL, Ptr::NULL, 4, 0);
    args![this].to_vec()
}

fn prepare_helmet_check_finished_queues_a_new_task(e: &mut Engine) -> Vec<u32> {
    helmet_engine(e);
    let this = queued_helmet(e, Ptr::NULL, Ptr::NULL, 0, 1);
    args![this].to_vec()
}

fn prepare_helmet_check_finished_does_not_clone_for_the_player_or_early(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    helmet_engine(e);
    let (this, _, subject) = helmet_scene(e, &[1]);

    let children: Ptr<QueuedChildren> = e.new_object();
    e.mem.set_u32(children.addr() + 8, 2);
    e.mem.set_u32(this.addr() + 0x20, children.addr());
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0043_f2f0, &args![this]);

    let _ = calls_to(&e, TASKS_MEMORY_CONTEXT_ENTER)[0].clone();

    let _ = calls_to(&e, JOB_NI_POINTER_CONSTRUCT)[0][0];

    e.mem.set_u32(this.addr() + 0x20, 0);
    give_loaded_model(e, this, 1, 0x3d00);
    e.set_global(PLAYER_CHARACTER, subject.addr());
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x0043_f2f0, &args![this]);

    e.set_global(PLAYER_CHARACTER, PLAYER);
    let state = [3, 6][0];

    e.mem.set_i32(this.addr() + 0xc, state);
    if stage == 2 {
        return args![this].to_vec();
    }

    e.call(0x0043_f2f0, &args![this]);

    let state = [3, 6][1];

    e.mem.set_i32(this.addr() + 0xc, state);
    args![this].to_vec()
}

fn prepare_helmet_check_finished_clones_and_turns_the_child(e: &mut Engine) -> Vec<u32> {
    helmet_engine(e);
    let (this, _form, _) = helmet_scene(e, &[1]);
    let _ = e.get(this, QueuedHelmet::pBipedAnim);
    give_loaded_model(e, this, 1, 0x3d00);
    let child = helmet_child(e, 0, 0, 0x1111);
    let clone = node_with_children(e, &[child]);
    e.mem.set_u32(CLONE_ANSWERS + 4, clone.addr());
    e.mem.set_u32(FACE_ANSWERS + 4, 0x5001);
    args![this].to_vec()
}

fn prepare_helmet_check_finished_asks_the_face_gen_model_when_the_setting_is_set(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    helmet_engine(e);
    let (this, _, _) = helmet_scene(e, &[1]);
    give_loaded_model(e, this, 1, 0x3d00);
    let child = helmet_child(e, 0, 0, 0x1111);
    let clone = node_with_children(e, &[child]);
    e.mem.set_u32(CLONE_ANSWERS + 4, clone.addr());

    e.mem.set_u32(this.addr() + 0x7c + 4, 0x5001);
    e.mem.set_u8(HELMET_ROTATION_SETTING + 4, 1);

    e.mem.set_u32(APPLY_ANSWER, 0);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0043_f2f0, &args![this]);

    let _ = calls_to(&e, VECTOR_CONSTRUCT)[0][0];

    e.mem.set_u32(APPLY_ANSWER, 1);
    args![this].to_vec()
}

fn prepare_helmet_check_finished_skips_what_cannot_be_cloned(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    helmet_engine(e);
    let (this, form, _) = helmet_scene(e, &[1, 2, 3, 4]);

    give_loaded_model(e, this, 2, 0);
    give_loaded_model(e, this, 3, 0x3d03);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0043_f2f0, &args![this]);

    let marked = helmet_child(e, 1, 0x6666, 0x1111);
    let clone = node_with_children(e, &[marked]);
    e.mem.set_u32(CLONE_ANSWERS + 12, clone.addr());
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x0043_f2f0, &args![this]);

    let unmarked = helmet_child(e, 1, 0, 0x1111);
    let clone = node_with_children(e, &[unmarked]);
    e.mem.set_u32(CLONE_ANSWERS + 12, clone.addr());
    e.mem.set_u32(FACE_ANSWERS + 12, 0x5003);
    if stage == 2 {
        return args![this].to_vec();
    }

    e.call(0x0043_f2f0, &args![this]);

    let child = helmet_child(e, 0, 0, 0x1111);
    let clone = node_with_children(e, &[child]);
    e.mem.set_u32(CLONE_ANSWERS + 12, clone.addr());
    e.mem.set_u32(FACE_ANSWERS + 12, 0);
    if stage == 3 {
        return args![this].to_vec();
    }

    e.call(0x0043_f2f0, &args![this]);

    let no_part = helmet_child(e, 0, 0, 0);
    let clone = node_with_children(e, &[no_part]);
    e.mem.set_u32(CLONE_ANSWERS + 12, clone.addr());
    e.mem.set_u32(FACE_ANSWERS + 12, 0x5003);
    if stage == 4 {
        return args![this].to_vec();
    }

    e.call(0x0043_f2f0, &args![this]);

    let child = helmet_child(e, 0, 0, 0x1111);
    let clone = node_with_children(e, &[child]);
    e.mem.set_u32(CLONE_ANSWERS + 12, clone.addr());
    e.mem.set_u8(form.addr() + 4, 0x2b);
    if stage == 5 {
        return args![this].to_vec();
    }

    e.call(0x0043_f2f0, &args![this]);

    e.mem.set_u8(form.addr() + 4, 0x2a);
    let biped = e.get(this, QueuedHelmet::pBipedAnim);
    e.mem.set_u32(biped.addr() + 0x2b0, 0);
    args![this].to_vec()
}

fn prepare_model_queue_me_ov2_queues_the_textures_and_texture_sets(e: &mut Engine) -> Vec<u32> {
    model_engine(e);
    e.set_global(FILE_MAP_OWNER, OWNER_OBJECT);
    let this = queued_model(e);

    e.mem.set_u64(this.addr() + 0x10, 0x0007_0000);

    let textures = e.mem.alloc(12);
    e.mem.set_u32(textures, 0xaa);
    e.mem.set_u32(textures + 8, 0xcc);
    let block = e.mem.alloc(8);
    e.mem.set_u8(block, 3);
    e.mem.set_u32(block + 4, textures);

    let tes = tes_model(e);
    e.set(this, QueuedModel::pTESModel, tes);
    let list = e.mem.alloc(0x20);
    e.register_double(TES_LIST_SLOT, |e, _| e.mem.u32(SCRATCH).into_ret());
    e.mem.set_u32(SCRATCH, list);
    let holder = e.mem.alloc(8);
    e.mem.set_u32(holder, 0x5e7);
    let empty_holder = e.mem.alloc(8);
    e.mem.set_u32(empty_holder, 0);
    let third = e.mem.alloc(8);
    e.mem.set_u32(third, 0);
    e.mem.set_u32(third + 4, 0);
    let second = e.mem.alloc(8);
    e.mem.set_u32(second, empty_holder);
    e.mem.set_u32(second + 4, third);
    let first = list + 0x18;
    e.mem.set_u32(first, holder);
    e.mem.set_u32(first + 4, second);
    args![this, block].to_vec()
}

fn prepare_model_queue_me_ov2_without_block_or_tes_model_only_flags_and_checks(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    model_engine(e);
    let this = queued_model(e);
    if stage == 0 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x0043_cb50, &args![this, 0u32]);

    let block = e.mem.alloc(8);
    e.mem.set_u8(block, 0);
    args![this, block].to_vec()
}

fn prepare_file_load_run_keeps_a_file_the_loader_already_has(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let this = file_load_setup(e, 0x4242, 0x1111);
    args![this].to_vec()
}

fn prepare_file_load_run_builds_a_loaded_file_for_the_file_it_finds(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let this = file_load_setup(e, 0, 0x1111);
    args![this].to_vec()
}

fn prepare_file_load_run_stores_nothing_when_the_allocation_fails(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let this = file_load_setup(e, 0, 0x1111);
    e.register_double(JOB_NI_ALLOC, |_, _| 0u32.into_ret());
    e.mem.set_u32(this.addr() + 0x30, 0);
    args![this].to_vec()
}

fn prepare_file_load_run_logs_a_missing_file(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let this = file_load_setup(e, 0, 0);
    args![this].to_vec()
}

fn prepare_load_addons_loads_a_missing_addon_and_destroys_its_model(e: &mut Engine) -> Vec<u32> {
    tasks_engine(e);
    let a = addons(e, 2, 0);
    log(e);
    args![a.this, 0x500u32].to_vec()
}

fn prepare_load_addons_leaves_a_known_or_flagged_addon_alone(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    tasks_engine(e);
    let a = addons(e, 1, 0);
    log(e);
    if stage == 0 {
        return args![a.this, 0x500u32].to_vec();
    }

    e.call(0x0044_8a90, &args![a.this, 0x500u32]);

    tasks_engine(e);
    let a = addons(e, 2, 1);
    log(e);
    if stage == 1 {
        return args![a.this, 0x500u32].to_vec();
    }

    e.call(0x0044_8a90, &args![a.this, 0x500u32]);

    constant(e, OBJECT_IS_OF_TYPE, 0);
    log(e);
    if stage == 2 {
        return args![a.this, 0x500u32].to_vec();
    }

    e.call(0x0044_8a90, &args![a.this, 0x500u32]);
    args![a.this, 0u32].to_vec()
}

fn prepare_load_addons_visits_the_children(e: &mut Engine) -> Vec<u32> {
    tasks_engine(e);
    let a = addons(e, 1, 1);

    e.register_double(NODE_CHILD_COUNT, |_, a| u32::from(a[0] == 0x500).into_ret());
    constant(e, 0x7600_0002, 0x600);
    let child = tasks_object(e, 0x0300_f000, &[(0xc, 0x7600_0002)], 0x20);
    constant(e, NODE_CHILD_AT, child);
    log(e);
    args![a.this, 0x500u32].to_vec()
}

fn prepare_queue_models_queues_the_model_the_lookup_and_the_destruction_files(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let model = job_tes_model(e, b"meshes\\a.nif");
    answer(e, REFERENCE_GET_TES_MODEL, model);
    base_form_double(e);
    e.register_double(MODEL_LOADER_QUEUE_REFERENCE_MODEL, |_, _| Ret::default());
    e.register_double(JOB_MODEL_LOADER_FIND_MODEL, |_, _| Ret::default());
    let destruction = form(e, 9);
    answer(e, GET_DESTRUCTION_FORM, destruction);
    e.register_double(DESTRUCTIBLE_QUEUE_FILES, |_, _| Ret::default());
    let base = form(e, 1);
    let job_reference = job_reference(e, &[], base);
    let this = task(e, job_reference);
    args![this].to_vec()
}

fn prepare_queue_models_skips_the_lookup_when_the_loader_queued_a_model(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let model = job_tes_model(e, b"a");
    answer(e, REFERENCE_GET_TES_MODEL, model);
    base_form_double(e);
    e.register_double(MODEL_LOADER_QUEUE_REFERENCE_MODEL, |e, a| {
        e.mem.set_u32(a[2], 0x1234);
        Ret::default()
    });
    e.register_double(JOB_MODEL_LOADER_FIND_MODEL, |_, _| Ret::default());
    answer(e, GET_DESTRUCTION_FORM, 0);
    e.register_double(DESTRUCTIBLE_QUEUE_FILES, |_, _| Ret::default());
    let job_reference = job_reference(e, &[], 0x5000);
    let this = task(e, job_reference);
    args![this].to_vec()
}

fn prepare_queue_models_does_nothing_without_a_model_name(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    base_form_double(e);
    e.register_double(MODEL_LOADER_QUEUE_REFERENCE_MODEL, |_, _| Ret::default());
    let job_reference = job_reference(e, &[], 0x5000);
    let this = task(e, job_reference);

    answer(e, REFERENCE_GET_TES_MODEL, 0);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0044_0050, &args![this]);

    let model = job_tes_model(e, b"");
    answer(e, REFERENCE_GET_TES_MODEL, model);
    args![this].to_vec()
}

fn prepare_build_kf_file_list_merges_the_twelve_root_lists(e: &mut Engine) -> Vec<u32> {
    tasks_engine(e);
    idle_manager(e, true);
    let _ = push_back_recorder(e);
    let path = tasks_text(e, "Creatures\\Rat");
    log(e);
    args![0x100u32, path, 0u32, 0u32, ROOT_LIST_COUNT].to_vec()
}

fn prepare_build_kf_file_list_appends_the_creature_list_to_the_first(e: &mut Engine) -> Vec<u32> {
    tasks_engine(e);
    idle_manager(e, true);
    let _ = push_back_recorder(e);
    let path = tasks_text(e, "Creatures\\Rat");
    log(e);
    args![0x100u32, path, 0u32, 1u32, 5u32].to_vec()
}

fn prepare_build_kf_file_list_copies_only_the_creature_list_without_the_flag(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    tasks_engine(e);
    idle_manager(e, true);
    let pushed = push_back_recorder(e);
    let path = tasks_text(e, "Creatures\\Rat");
    let (flag, creature) = [(0u32, 5u32), (1, 0)][0];

    pushed.borrow_mut().clear();
    if stage == 0 {
        return args![0x100u32, path, 0u32, flag, creature].to_vec();
    }

    e.call(0x0044_7330, &args![0x100u32, path, 0u32, flag, creature]);

    let (flag, creature) = [(0u32, 5u32), (1, 0)][1];

    pushed.borrow_mut().clear();
    args![0x100u32, path, 0u32, flag, creature].to_vec()
}

fn prepare_build_kf_file_list_searches_the_disk_without_an_idle_manager(
    e: &mut Engine,
) -> Vec<u32> {
    tasks_engine(e);
    e.mem.set_u32(IDLE_MANAGER, 0);
    let _ = disk_doubles(e);
    let path = tasks_text(e, "Creatures\\Rat");
    log(e);
    args![0x100u32, path, 0u32, 0u32, 0u32].to_vec()
}

fn prepare_build_kf_file_list_searches_the_meshes_directory_for_a_bare_name(
    e: &mut Engine,
) -> Vec<u32> {
    tasks_engine(e);
    e.mem.set_u32(IDLE_MANAGER, 0);
    let _ = disk_doubles(e);
    let path = tasks_text(e, "Rat");
    log(e);
    args![0x100u32, path, 1u32, 0u32, 0u32].to_vec()
}

fn prepare_build_kf_file_list_adds_the_locomotion_directories(e: &mut Engine) -> Vec<u32> {
    tasks_engine(e);
    e.mem.set_u32(IDLE_MANAGER, 0);
    let _ = disk_doubles(e);
    let path = tasks_text(e, "Characters\\Male\\Skeleton");
    log(e);
    args![0x100u32, path, 1u32, 0u32, 0u32].to_vec()
}

fn prepare_takeover_requeues_a_task_of_a_higher_priority_number(e: &mut Engine) -> Vec<u32> {
    qe(e);
    let (this, _task) = takeover_setup(e, 1);
    answer(e, QUEUED_TEXTURE_FLAG_TEST, 1);
    let parent = block(e, 0x40);
    args![this, 0x4444u32, 2i32, parent].to_vec()
}

fn prepare_takeover_wakes_the_manager_when_the_priority_is_not_worse(e: &mut Engine) -> Vec<u32> {
    qe(e);
    let (this, _task) = takeover_setup(e, 0);
    args![this, 0x4444u32, 5i32, Ptr::<()>::new(0)].to_vec()
}

fn prepare_takeover_keeps_the_flag_while_the_thread_flag_is_set(e: &mut Engine) -> Vec<u32> {
    qe(e);
    let (this, _) = takeover_setup(e, 0);
    answer(e, QUEUED_TEXTURE_FLAG_TEST, 1);
    answer(e, THREAD_QUEUED_FLAG_TEST, 1);
    args![this, 0x4444u32, 5i32, Ptr::<()>::new(0)].to_vec()
}

fn prepare_takeover_refuses_without_a_task_a_late_state_or_a_state_change(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    qe(e);
    let (this, _) = takeover_setup(e, 1);
    answer(e, LOADER_QUEUED_TEXTURE, 0);
    if stage == 0 {
        return args![this, 1u32, 2i32, Ptr::<()>::new(0)].to_vec();
    }

    qe(e);
    let (this, _) = takeover_setup(e, 3);
    if stage == 1 {
        return args![this, 1u32, 2i32, Ptr::<()>::new(0)].to_vec();
    }

    qe(e);
    let (this, _) = takeover_setup(e, 1);
    answer(e, TASK_CHANGE_STATE, 0);
    args![this, 1u32, 2i32, Ptr::<()>::new(0)].to_vec()
}

fn prepare_takeover_refuses_when_the_state_cannot_be_put_back(e: &mut Engine) -> Vec<u32> {
    qe(e);
    let (this, _) = takeover_setup(e, 1);
    let mut first = true;
    e.register_double(TASK_CHANGE_STATE, move |_, _| {
        let result = first as u32;
        first = false;
        result.into_ret()
    });
    args![this, 1u32, 2i32, Ptr::<()>::new(0)].to_vec()
}

fn prepare_queue_tri_file_queues_the_cached_pair(e: &mut Engine) -> Vec<u32> {
    tasks_engine(e);

    let g = face_gen(e, 0x5000, true, 0);
    log(e);
    args![g.this, g.model, 5u32, 0x300u32, 0u32].to_vec()
}

fn prepare_queue_tri_file_falls_back_to_the_tri_name_variant_0(e: &mut Engine) -> Vec<u32> {
    let (cache, hit) = [(0u32, true), (0x5000, false)][0];

    tasks_engine(e);
    let g = face_gen(e, cache, hit, 1);
    log(e);
    args![g.this, g.model, 5u32, 0x300u32, 0u32].to_vec()
}

fn prepare_queue_tri_file_falls_back_to_the_tri_name_variant_1(e: &mut Engine) -> Vec<u32> {
    let (cache, hit) = [(0u32, true), (0x5000, false)][1];

    tasks_engine(e);
    let g = face_gen(e, cache, hit, 1);
    log(e);
    args![g.this, g.model, 5u32, 0x300u32, 0u32].to_vec()
}

fn prepare_queue_animations_queues_the_skeleton_files_of_an_actor(e: &mut Engine) -> Vec<u32> {
    tasks_engine(e);
    let model = model_with_path(e, 0x0300_0000, "Characters\\Skeleton.nif");
    let actor = actor(e, 0x0301_0000, &[(0x22c, 1), (0x100, 1)]);
    let _ = recorder(e, BUILD_FILE_LIST, 0, 0);
    let weapon = e.mem.alloc(0x100);
    e.mem.set_u8(weapon + 0xf4, 2);
    constant(e, ACTOR_GET_CURRENT_WEAPON, weapon);
    e.mem.set_u32(HOLSTER_INDEX_TABLE + 8, 1);
    let prefix = tasks_text(e, "1HM");
    e.mem.set_u32(HOLSTER_PREFIX_TABLE + 4, prefix);
    args![0x100u32, model, 3u32, 0x200u32, actor, 1u8, 1u8].to_vec()
}

fn prepare_queue_animations_skeleton_actor_with_another_model_does_nothing(
    e: &mut Engine,
) -> Vec<u32> {
    tasks_engine(e);
    let model = model_with_path(e, 0x0300_0000, "Characters\\Body.nif");
    let actor = actor(e, 0x0301_0000, &[(0x22c, 1)]);
    log(e);
    args![0x100u32, model, 3u32, 0x200u32, actor, 1u8, 1u8].to_vec()
}

fn prepare_queue_animations_queues_the_kf_file_list_of_a_skeleton(e: &mut Engine) -> Vec<u32> {
    tasks_engine(e);
    let model = model_with_path(e, 0x0300_0000, "Characters\\Skeleton.nif");
    let list = make_list(e, &["walk.kf"]);
    constant(e, MODEL_LOADER_BUILD_KF_FILE_LIST, list);
    let _ = recorder(e, MODEL_LOADER_QUEUE_KF, 1, 0);
    log(e);
    args![0x100u32, model, 3u32, 0x200u32, 0u32, 1u8, 0u8].to_vec()
}

fn prepare_queue_animations_queues_the_idle_list_of_a_female_actor(e: &mut Engine) -> Vec<u32> {
    tasks_engine(e);
    let model = model_with_path(e, 0x0300_0000, "Characters\\Body.nif");
    let actor = actor(e, 0x0301_0000, &[(0x22c, 0), (0x218, 1), (0x1a0, 0)]);
    constant(e, ACTOR_GET_SEX, 1);
    let _ = recorder(e, GET_ROOT_FILENAME_LIST, 1, 0xabc0);
    e.mem.set_u32(TASKS_LOADER, 0x1111);
    e.mem.set_u32(IDLE_MANAGER, 0x2222);
    e.register_double(MODEL_LOADER_COPY_FILENAME_LIST, |e, a| {
        let item = tasks_text(e, "idle.kf");
        e.mem.set_u32(a[2], item);
        Ret::default()
    });
    let _ = recorder(e, MODEL_LOADER_QUEUE_KF, 1, 0);
    log(e);
    args![0x100u32, model, 3u32, 0x200u32, actor, 0u8, 0u8].to_vec()
}

fn prepare_queue_animations_queues_the_special_animations_of_the_cast(e: &mut Engine) -> Vec<u32> {
    tasks_engine(e);
    let model = model_with_path(e, 0x0300_0000, "Characters\\Body.nif");
    let actor = actor(e, 0x0301_0000, &[(0x22c, 0), (0x218, 0)]);
    let animation = e.mem.alloc(0x20);
    e.register_double(RT_DYNAMIC_CAST, move |_, _a| animation.into_ret());
    constant(e, TESANIMATION_HAS_KF_FILES, 1);
    e.register_double(LIST_HEAD_OF_OBJECT, |_, a| (a[0] + 4).into_ret());
    build_list(e, animation + 4, &["a.kf", "b.kf"]);
    e.register_double(LIST_PUSH_BACK, |e, a| {
        let item = e.mem.u32(a[1]);
        let mut node = a[0];
        if e.mem.u32(node) != 0 {
            while e.mem.u32(node + 4) != 0 {
                node = e.mem.u32(node + 4);
            }
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
        e.mem.set_u32(node, item);
        Ret::default()
    });
    let _ = recorder(e, MODEL_LOADER_QUEUE_KF, 1, 0);
    args![0x100u32, model, 3u32, 0x200u32, actor, 0u8, 0u8].to_vec()
}

fn prepare_queue_animations_picks_the_child_and_male_idle_directories_variant_0(
    e: &mut Engine,
) -> Vec<u32> {
    let (child, _directory) = [
        (1u32, "Characters\\Locomotion\\Child\\IdleAnims"),
        (0, "Characters\\Locomotion\\Male\\IdleAnims"),
    ][0];

    tasks_engine(e);
    let model = model_with_path(e, 0x0300_0000, "Characters\\Body.nif");
    let actor = actor(e, 0x0301_0000, &[(0x22c, 0), (0x218, 1), (0x1a0, child)]);
    constant(e, ACTOR_GET_SEX, 0);
    let _ = recorder(e, GET_ROOT_FILENAME_LIST, 1, 0);
    e.register_double(MODEL_LOADER_COPY_FILENAME_LIST, |_, _| Ret::default());
    args![0x100u32, model, 3u32, 0x200u32, actor, 0u8, 0u8].to_vec()
}

fn prepare_queue_animations_picks_the_child_and_male_idle_directories_variant_1(
    e: &mut Engine,
) -> Vec<u32> {
    let (child, _directory) = [
        (1u32, "Characters\\Locomotion\\Child\\IdleAnims"),
        (0, "Characters\\Locomotion\\Male\\IdleAnims"),
    ][1];

    tasks_engine(e);
    let model = model_with_path(e, 0x0300_0000, "Characters\\Body.nif");
    let actor = actor(e, 0x0301_0000, &[(0x22c, 0), (0x218, 1), (0x1a0, child)]);
    constant(e, ACTOR_GET_SEX, 0);
    let _ = recorder(e, GET_ROOT_FILENAME_LIST, 1, 0);
    e.register_double(MODEL_LOADER_COPY_FILENAME_LIST, |_, _| Ret::default());
    args![0x100u32, model, 3u32, 0x200u32, actor, 0u8, 0u8].to_vec()
}

fn prepare_check_finished_attaches_a_ready_task_through_the_loader(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let f = finishing(e);
    args![f.this].to_vec()
}

fn prepare_check_finished_post_processes_when_a_condition_fails(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let f = finishing(e);
    answer(e, TES_IS_CELL_LOADED, 0);
    if stage == 0 {
        return args![f.this].to_vec();
    }

    e.call(0x0044_0780, &args![f.this]);

    engine(e);
    let f = finishing(e);
    e.set_global(SPECIAL_REFERENCE, f.job_reference.addr());
    if stage == 1 {
        return args![f.this].to_vec();
    }

    e.call(0x0044_0780, &args![f.this]);

    engine(e);
    let f = finishing(e);
    answer(e, TES_REFERENCE_PREDICATE, 0);
    if stage == 2 {
        return args![f.this].to_vec();
    }

    e.call(0x0044_0780, &args![f.this]);

    engine(e);
    let f = finishing(e);
    let tls = e.tls();
    e.mem.set_u32(tls + 0x264, f.job_reference.addr());
    e.mem.set_u32(tls + 0x260, 0x6500);
    if stage == 3 {
        return args![f.this].to_vec();
    }

    e.call(0x0044_0780, &args![f.this]);

    engine(e);
    let f = finishing(e);
    e.set(f.this, QueuedReference::spQueuedModel, Ptr::NULL);
    args![f.this].to_vec()
}

fn prepare_check_finished_does_nothing_for_unready_tasks(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let f = finishing(e);
    answer(e, JOB_TASK_STATE_AT_LEAST_4, 0);
    if stage == 0 {
        return args![f.this].to_vec();
    }

    e.call(0x0044_0780, &args![f.this]);

    engine(e);
    let f = finishing(e);
    let children = e.mem.alloc(0x20);
    e.mem.set_u32(f.this.addr() + 0x20, children);
    answer(e, 0x0044_ddc0, 2);
    answer(e, 0x0044_edb0, 1);
    if stage == 1 {
        return args![f.this].to_vec();
    }

    e.call(0x0044_0780, &args![f.this]);

    engine(e);
    let f = finishing(e);
    answer(e, JOB_TASK_STATE_IS_6, 1);
    args![f.this].to_vec()
}

fn prepare_check_finished_post_processes_when_a_reference_slot_refuses_variant_0(
    e: &mut Engine,
) -> Vec<u32> {
    let slot = [0x224u32, 0x220][0];

    engine(e);
    let f = finishing(e);
    vtable(e, REFERENCE_VTABLE, &[(slot, YES)]);
    args![f.this].to_vec()
}

fn prepare_check_finished_post_processes_when_a_reference_slot_refuses_variant_1(
    e: &mut Engine,
) -> Vec<u32> {
    let slot = [0x224u32, 0x220][1];

    engine(e);
    let f = finishing(e);
    vtable(e, REFERENCE_VTABLE, &[(slot, YES)]);
    args![f.this].to_vec()
}

fn prepare_thread_update_post_processes_a_task_that_wants_it(e: &mut Engine) -> Vec<u32> {
    engine(e);

    let this = thread_update_setup(e, vec![]);
    let task = clone_task(e, 2);

    let mut once = vec![task].into_iter();
    e.register_double(CLONE_QUEUE_POP, move |e, a| {
        e.mem.set_u32(a[1], once.next().unwrap_or(0));
        Ret::default()
    });
    answer(e, ANSWER_A, 1);
    args![this].to_vec()
}

fn prepare_thread_update_skips_finished_and_unchangeable_tasks_and_unwanted_post_processing(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let this = thread_update_setup(e, vec![]);
    let finished = clone_task(e, 6);
    let changed_elsewhere = clone_task(e, 4);
    let quiet = clone_task(e, 2);

    let mut tasks = vec![finished, changed_elsewhere, quiet].into_iter();
    e.register_double(CLONE_QUEUE_POP, move |e, a| {
        e.mem.set_u32(a[1], tasks.next().unwrap_or(0));
        Ret::default()
    });

    e.register_double(TASK_GET_STATE, move |e, a| {
        if a[0] == changed_elsewhere {
            2u32.into_ret()
        } else {
            e.mem.u32(a[0] + 0xc).into_ret()
        }
    });
    answer(e, ANSWER_A, 0);
    args![this].to_vec()
}

fn prepare_thread_update_without_a_flag_change_does_not_run_when_exit_is_set(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let this = thread_update_setup(e, vec![]);
    e.mem.set_u8(this.addr() + 0x30, 1);
    args![this].to_vec()
}

fn prepare_tes_model_queueing_builds_a_task_for_a_model_that_is_not_loaded(
    e: &mut Engine,
) -> Vec<u32> {
    let (this, _task, job_tes_model, out) = model_setup(e, None);
    let parent = block(e, 0x40);
    args![
        this,
        job_tes_model,
        out,
        5u32,
        parent,
        6u32,
        1u8,
        0u8,
        1u8,
        2.5f32
    ]
    .to_vec()
}

fn prepare_tes_model_queueing_uses_a_loaded_model_for_the_wanted_parent(
    e: &mut Engine,
) -> Vec<u32> {
    let (this, _task, job_tes_model, out) = model_setup(e, Some(0x6060));
    let parent = block(e, 0x40);
    args![
        this,
        job_tes_model,
        out,
        5u32,
        parent,
        6u32,
        0u8,
        1u8,
        0u8,
        1.5f32
    ]
    .to_vec()
}

fn prepare_tes_model_queueing_clears_the_result_for_a_loaded_model_without_parent(
    e: &mut Engine,
) -> Vec<u32> {
    let (this, _, job_tes_model, out) = model_setup(e, Some(0x6060));
    e.mem.set_u32(out.addr(), 0x1234);
    args![
        this,
        job_tes_model,
        out,
        5u32,
        Ptr::<()>::new(0),
        6u32,
        0u8,
        0u8,
        0u8,
        0.0f32
    ]
    .to_vec()
}

fn prepare_queue_me_queues_decal_texture_sets_of_type_4_and_runs_the_task_slots(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    list_doubles(e);
    e.register_double(REFERENCE_TEST_00564E60, |_, _| 1u32.into_ret());
    e.register_double(REFERENCE_EXTRA_LIST, |_, a| (a[0] + 0x44).into_ret());
    let texture_set = form(e, 4);
    let other = form(e, 5);
    let second = list_node(e, other, 0);
    let first = list_node(e, texture_set, second);
    answer(e, EXTRA_GET_DECAL_REFS, first);
    e.register_double(JOB_QUEUE_TEXTURE_SET, |_, _| Ret::default());
    e.register_double(TASK_STATE_IS_0, |_, _| 1u32.into_ret());
    e.register_double(TASKS_TASK_SET_DONE, |_, _| Ret::default());
    let base = form(e, 1);
    let job_reference = job_reference(e, &[(0x1d0, NO)], base);
    let this = task(e, job_reference);
    args![this].to_vec()
}

fn prepare_queue_me_without_use_distant_3d_or_decals_only_queues_models(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    e.register_double(REFERENCE_TEST_00564E60, |_, _| 0u32.into_ret());
    e.register_double(REFERENCE_EXTRA_LIST, |_, a| (a[0] + 0x44).into_ret());
    e.register_double(EXTRA_GET_DECAL_REFS, |_, _| 0u32.into_ret());
    e.register_double(TASK_STATE_IS_0, |_, _| 0u32.into_ret());
    e.register_double(TASKS_TASK_SET_DONE, |_, _| Ret::default());
    let job_reference = job_reference(e, &[], 0);
    let this = task(e, job_reference);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0043_fed0, &args![this]);

    e.register_double(REFERENCE_TEST_00564E60, |_, _| 1u32.into_ret());
    answer(e, ANSWER_A, 5);
    let busy = self::job_reference(e, &[(0x1d0, ANSWER_A)], 0);
    e.set(this, QueuedReference::pRef, busy);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x0043_fed0, &args![this]);

    e.set(this, QueuedReference::pRef, Ptr::NULL);
    args![this].to_vec()
}

fn prepare_magic_item_queue_me_queues_the_effect_model_and_a_weapon_model(
    e: &mut Engine,
) -> Vec<u32> {
    part_engine(e);

    let weapon = associated_item(e, 0x28, 2);
    let own = effect_setting(e, 0, 0, 4);
    let listed = effect_setting(e, 0x10000, weapon, 0);
    let magic = magic_item_with(e, &[listed]);
    let this = queued_magic_item(e, magic, own);
    args![this].to_vec()
}

fn prepare_magic_item_queue_me_queues_both_biped_models_of_an_armor(e: &mut Engine) -> Vec<u32> {
    part_engine(e);
    let armor = associated_item(e, 0x18, 0);

    let own = effect_setting(e, 0, 0, 0);
    let listed = effect_setting(e, 0x20000, armor, 0);
    let magic = magic_item_with(e, &[listed]);
    let this = queued_magic_item(e, magic, own);
    args![this].to_vec()
}

fn prepare_magic_item_queue_me_queues_the_default_model_list_of_an_npc(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    part_engine(e);
    let npc = associated_item(e, 0x2a, 0);
    let own = effect_setting(e, 0, 0, 0);
    let listed = effect_setting(e, 0x40000, npc, 0);
    let magic = magic_item_with(e, &[listed]);
    let this = queued_magic_item(e, magic, own);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0043_dc70, &args![this]);

    e.register_double(BUILD_DEFAULT_MODEL_LIST, |_, _| 0u32.into_ret());
    args![this].to_vec()
}

fn prepare_magic_item_queue_me_queues_the_animations_and_model_of_a_creature(
    e: &mut Engine,
) -> Vec<u32> {
    part_engine(e);
    let creature = associated_item(e, 0x2b, 0);
    let own = effect_setting(e, 0, 0, 0);
    let listed = effect_setting(e, 0x40000, creature, 0);

    e.mem.set_i32(listed + 0xac, 1);
    let magic = magic_item_with(e, &[listed]);
    let this = queued_magic_item(e, magic, own);
    args![this].to_vec()
}

fn prepare_magic_item_queue_me_skips_what_the_rules_exclude(e: &mut Engine) -> Vec<u32> {
    part_engine(e);
    let weapon = associated_item(e, 0x28, 2);

    let own = effect_setting(e, 0, 0, 4);
    e.mem.set_i32(own + 0xa8, -1);

    let failing = effect_setting(e, 0x10000, weapon, 0);
    e.mem.set_u32(failing + 0x98, 0);
    let no_item = effect_setting(e, 0x10000, 0, 0);
    let other = associated_item(e, 0x18, 2);
    let wrong_type = effect_setting(e, 0x10000, other, 0);
    let unnamed = associated_item(e, 0x28, 0);
    let no_name = effect_setting(e, 0x10000, unnamed, 0);
    let magic = magic_item_with(e, &[failing, no_item, wrong_type, no_name]);
    let this = queued_magic_item(e, magic, own);
    args![this].to_vec()
}

fn prepare_magic_item_queue_me_leaves_out_effects_whose_item_is_queued(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    part_engine(e);
    let weapon = associated_item(e, 0x28, 2);

    let own = effect_setting(e, 0, 0, 4);
    let listed = effect_setting(e, 0x10000, weapon, 0);
    e.mem.set_i32(listed + 0xac, -1);
    let magic = magic_item_with(e, &[listed]);
    let this = queued_magic_item(e, magic, own);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0043_dc70, &args![this]);

    let empty = Ptr::new(e.mem.alloc(0x40));
    e.set(this, QueuedMagicItem::pMagicItem, empty);
    args![this].to_vec()
}

fn prepare_magic_item_queue_me_walks_every_effect_of_the_list(e: &mut Engine) -> Vec<u32> {
    part_engine(e);
    let weapon = associated_item(e, 0x28, 2);
    let own = effect_setting(e, 0, 0, 0);
    let first = effect_setting(e, 0x10000, weapon, 0);
    let second = effect_setting(e, 0x10000, weapon, 0);
    let third = effect_setting(e, 0, 0, 0);
    let magic = magic_item_with(e, &[first, second, third]);
    let this = queued_magic_item(e, magic, own);
    args![this].to_vec()
}

fn prepare_finishing_a_kf_model_without_a_sequence_does_nothing(e: &mut Engine) -> Vec<u32> {
    let _ = kf_engine(e);
    let this: Ptr<KFModel> = e.new_object();
    let name = text(e, "idle.kf");
    args![this, name].to_vec()
}

fn prepare_finishing_a_kf_model_renames_the_sequence_with_the_part_before_the_underscore(
    e: &mut Engine,
) -> Vec<u32> {
    let sequence = kf_engine(e);
    let this = kf_model_with(e, sequence, "Walk_Fast");
    let _ = e.mem.u32(sequence.addr() + 8);
    let name = text(e, "walk.kf");
    args![this, name].to_vec()
}

fn prepare_finishing_a_kf_model_with_a_plain_name_names_it_once(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let sequence = kf_engine(e);
    let this = kf_model_with(e, sequence, "Walk");
    let name = text(e, "walk.kf");
    if stage == 0 {
        return args![this, name].to_vec();
    }

    e.call(0x0043_b7e0, &args![this, name]);

    e.mem.set_u32(sequence.addr() + 8, 0);
    args![this, name].to_vec()
}

fn prepare_finishing_a_kf_model_stores_the_group_in_sequences_of_the_checked_class(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let sequence = kf_engine(e);
    e.register_double(IS_KIND_OF, |_, _| 1u32.into_ret());
    let this = kf_model_with(e, sequence, "Walk");
    let name = text(e, "walk.kf");
    if stage == 0 {
        return args![this, name].to_vec();
    }

    e.call(0x0043_b7e0, &args![this, name]);

    let sequence = kf_engine(e);
    let this = kf_model_with(e, sequence, "Walk");
    let name = text(e, "walk.kf");
    args![this, name].to_vec()
}

fn prepare_remove_unused_models_removes_the_unused_models_and_kf_models(
    e: &mut Engine,
) -> Vec<u32> {
    tasks_engine(e);
    let removed = events();
    let this = cleanup_loader(e, &removed);
    e.mem.set_u32(this + 0x2c, 0xffff_ffff);
    let totals = |model: u32| u32::from(matches!(model, 0x62 | 0x75));
    e.register_double(MODEL_REFERENCE_TOTAL, move |_, a| totals(a[0]).into_ret());
    e.register_double(KF_MODEL_REFERENCE_TOTAL, move |_, a| {
        totals(a[0]).into_ret()
    });
    e.register_double(KF_MODEL_ANIMATION, |_, a| {
        match a[0] {
            0x72 => 0x500u32,
            0x73 => 0x501,
            0x74 => 0x502,
            _ => 0,
        }
        .into_ret()
    });
    e.register_double(KF_MODEL_OWNER_NUMBER, |_, a| {
        match a[0] {
            0x500 => 0x5cu32,
            0x501 => 0x66,
            _ => 0x50,
        }
        .into_ret()
    });
    quiet(
        e,
        &[
            TASKS_MODEL_ITERATOR_DESTRUCT,
            TASKS_KF_ITERATOR_DESTRUCT,
            MODEL_RELEASE,
            KF_MODEL_RELEASE,
        ],
    );
    map_doubles(
        e,
        &[
            (TASKS_MODEL_ITERATOR_CONSTRUCT, 1),
            (TASKS_KF_ITERATOR_CONSTRUCT, 2),
        ],
        MODEL_MAP_NEXT_ENTRY,
        vec![
            (1, vec![(1, 0x61), (2, 0x62), (3, 0)]),
            (
                2,
                vec![(10, 0x71), (11, 0x72), (12, 0x73), (13, 0x74), (14, 0x75)],
            ),
        ],
    );
    log(e);
    args![this, 1u32].to_vec()
}

fn prepare_remove_unused_models_only_flags_the_loader_while_the_main_loop_is_busy(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    tasks_engine(e);
    let removed = events();
    let this = cleanup_loader(e, &removed);
    e.mem.set_u32(MAIN_LOOP_FLAG_OBJECT, 0x9000);
    constant(e, DATA_HANDLER_FLAG_BIT_2, 1);
    log(e);
    if stage == 0 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x0044_8620, &args![this, 0u32]);

    quiet(
        e,
        &[
            TASKS_MODEL_ITERATOR_CONSTRUCT,
            TASKS_KF_ITERATOR_CONSTRUCT,
            TASKS_MODEL_ITERATOR_DESTRUCT,
            TASKS_KF_ITERATOR_DESTRUCT,
        ],
    );
    constant(e, MAP_ITERATOR_IS_DONE, 1);
    args![this, 1u32].to_vec()
}

fn prepare_model_loader_constructor_builds_the_maps_and_the_thread(e: &mut Engine) -> Vec<u32> {
    engine(e);
    loader_constructor_doubles(e);
    e.set_global(JOB_TASK_QUEUE, 0u32);
    let this = e.new_object::<ModelLoader>();
    e.mem.set_u8(this.addr() + 0x2c, 7);
    args![this].to_vec()
}

fn prepare_model_loader_constructor_registers_the_callbacks_with_the_io_manager(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    loader_constructor_doubles(e);
    let manager = e.mem.alloc(0x100);
    e.set_global(JOB_TASK_QUEUE, manager);
    let this = e.new_object::<ModelLoader>();
    args![this].to_vec()
}

fn prepare_model_loader_constructor_stores_null_for_a_failed_allocation(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    loader_constructor_doubles(e);
    e.set_global(JOB_TASK_QUEUE, 0u32);

    let mut failed = false;
    e.register_double(TASKS_MEMORY_ALLOC, move |e, a| {
        if !failed {
            failed = true;
            0u32.into_ret()
        } else {
            e.mem.alloc(a[0]).into_ret()
        }
    });
    let this = e.new_object::<ModelLoader>();
    e.mem.set_u32(this.addr(), 0x1234);
    args![this].to_vec()
}

fn prepare_model_loader_destructor_counts_and_deletes_the_models_it_still_holds(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let (this, _members) = loader_with_members(e, MAP_VTABLE);
    let used = model_with_counts(e, 1, 0);
    let manual = model_with_counts(e, 0, 2);
    let free = model_with_counts(e, 0, 0);

    walk_doubles(
        e,
        vec![
            vec![
                (true, 0, used),
                (false, 0, 0),
                (true, 0, manual),
                (true, 0, free),
            ],
            vec![],
            vec![],
        ],
    );
    args![this].to_vec()
}

fn prepare_model_loader_destructor_removes_kf_models_without_animation_and_counts_the_rest(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let (this, _members) = loader_with_members(e, MAP_VTABLE);
    let no_animation = model_with_counts(e, 0, 0);
    let kept = model_with_counts(e, 0, 0);
    let rejected = model_with_counts(e, 0, 0);
    let animation_for_kept = e.mem.alloc(8);
    let animation_for_rejected = e.mem.alloc(8);

    let mut table = std::collections::HashMap::new();
    table.insert(no_animation, 0u32);
    table.insert(kept, animation_for_kept);
    table.insert(rejected, animation_for_rejected);
    e.register_double(KF_MODEL_ANIMATION, move |_, a| table[&a[0]].into_ret());
    e.register_double(ANIMATION_TEST, move |_, a| {
        ((a[0] == animation_for_rejected) as u32).into_ret()
    });
    e.register_double(KF_MODEL_REFERENCE_TOTAL, |e, a| {
        e.mem.u32(a[0] + 4).into_ret()
    });
    e.mem.set_u32(kept + 4, 1);
    walk_doubles(
        e,
        vec![
            vec![],
            vec![
                (true, 0xa1, no_animation),
                (true, 0xa2, kept),
                (true, 0xa3, rejected),
                (false, 0, 0),
                (true, 0xa4, 0),
            ],
            vec![(true, 0xb1, kept), (true, 0xb2, no_animation)],
        ],
    );
    args![this].to_vec()
}

fn prepare_model_loader_destructor_skips_maps_without_entries_and_null_members(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let (this, _members) = loader_with_members(e, EMPTY_MAP_VTABLE);

    walk_doubles(e, vec![vec![]]);

    e.mem.set_u32(this.addr() + 0x28, 0);
    e.mem.set_u32(this.addr() + 0x1c, 0);
    args![this].to_vec()
}

fn prepare_deliver_animation_model_hands_a_loaded_model_to_the_animation(
    e: &mut Engine,
) -> Vec<u32> {
    tasks_engine(e);
    let r = replacement(e, 1, 0xabc);
    let list = make_list(e, &["a.kf"]);
    log(e);
    args![r.this, list, r.animation, 2u32, 0x300u32, 0u32].to_vec()
}

fn prepare_deliver_animation_model_queues_a_replacement_list_with_children(
    e: &mut Engine,
) -> Vec<u32> {
    tasks_engine(e);
    let r = replacement(e, 1, 0);
    let list = make_list(e, &["a.kf", "b.kf"]);
    let prefix = tasks_text(e, "Dir\\");
    log(e);
    args![r.this, list, r.animation, 2u32, 0x300u32, prefix].to_vec()
}

fn prepare_deliver_animation_model_drops_a_list_without_children(e: &mut Engine) -> Vec<u32> {
    tasks_engine(e);
    let r = replacement(e, 0, 0);
    let list = make_list(e, &["a.kf"]);
    args![r.this, list, r.animation, 2u32, 0x300u32, 0u32].to_vec()
}

fn prepare_deliver_animation_model_does_nothing_without_a_list_animation_or_item(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    tasks_engine(e);
    let r = replacement(e, 1, 0);
    let empty = make_list(e, &[""]);
    log(e);
    if stage == 0 {
        return args![r.this, 0u32, r.animation, 2u32, 0u32, 0u32].to_vec();
    }

    e.call(
        0x0044_65f0,
        &args![r.this, 0u32, r.animation, 2u32, 0u32, 0u32],
    );
    if stage == 1 {
        return args![r.this, empty, 0u32, 2u32, 0u32, 0u32].to_vec();
    }

    e.call(0x0044_65f0, &args![r.this, empty, 0u32, 2u32, 0u32, 0u32]);
    args![r.this, empty, r.animation, 2u32, 0u32, 0u32].to_vec()
}

fn prepare_init_model_loads_the_error_marker_into_an_empty_stream(e: &mut Engine) -> Vec<u32> {
    quiet_init_engine(e);

    let marker = object(e, NODE_VTABLE);
    e.register_double(STREAM_LOADS_A_NODE, move |e, a| {
        let stream = Ptr::new(a[0]);
        set_stream_objects(e, stream, &[marker]);
        1u32.into_ret()
    });
    let stream = stream_with(e, STREAM_LOADING_VTABLE, &[]);
    let this = model(e);
    let name = text(e, "meshes\\missing.nif");
    args![this, name, stream, 0u8, 0u8].to_vec()
}

fn prepare_init_model_strips_both_properties_and_logs_with_the_stream_name(
    e: &mut Engine,
) -> Vec<u32> {
    quiet_init_engine(e);
    let (this, stream, name, _root) = property_scene(e, true);
    args![this, name, stream, 0u8, 0u8].to_vec()
}

fn prepare_init_model_logs_without_a_stream_name_when_it_has_none(e: &mut Engine) -> Vec<u32> {
    quiet_init_engine(e);
    let (this, stream, name, _) = property_scene(e, false);
    args![this, name, stream, 0u8, 0u8].to_vec()
}

fn prepare_init_model_keeps_properties_that_are_not_the_shared_ones(e: &mut Engine) -> Vec<u32> {
    quiet_init_engine(e);
    let (this, stream, name, _) = property_scene(e, true);

    let first = e.mem.u32(SHARED_PROPERTY_FIRST);
    e.mem.set_u16(first + 0x18, 99);
    let second = e.mem.u32(SHARED_PROPERTY_SECOND);
    e.mem.set_u16(second + 0x18, 98);
    args![this, name, stream, 0u8, 0u8].to_vec()
}

fn prepare_init_model_strips_only_the_second_property_when_the_first_is_missing(
    e: &mut Engine,
) -> Vec<u32> {
    quiet_init_engine(e);
    let (this, stream, name, _root) = property_scene(e, false);
    let own_second = object(e, PLAIN_VTABLE);
    let shared_second = e.mem.u32(SHARED_PROPERTY_SECOND);
    let word = e.mem.u16(shared_second + 0x18);
    e.mem.set_u16(own_second.addr() + 0x18, word);
    let own_second = own_second.addr();

    e.register_double(GET_PROPERTY, move |_, a| {
        if a[1] == SECOND_TYPE { own_second } else { 0 }.into_ret()
    });
    args![this, name, stream, 0u8, 0u8].to_vec()
}

fn prepare_init_model_prepares_the_object_when_asked(e: &mut Engine, stage: u32) -> Vec<u32> {
    quiet_init_engine(e);
    let (this, stream, name, _root) = property_scene(e, false);
    e.register_double(HAS_MORPHER_CONTROLLER, |_, _| 0u32.into_ret());
    e.register_double(PREPARE_OBJECT, |_, _| Ret::default());
    if stage == 0 {
        return args![this, name, stream, 1u8, 0u8].to_vec();
    }

    e.call(0x0043_ace0, &args![this, name, stream, 1u8, 0u8]);

    let (this, stream, name, _root) = property_scene(e, false);
    e.register_double(HAS_MORPHER_CONTROLLER, |_, _| 1u32.into_ret());
    if stage == 1 {
        return args![this, name, stream, 1u8, 0u8].to_vec();
    }

    e.call(0x0043_ace0, &args![this, name, stream, 1u8, 0u8]);

    let (this, stream, name, _root) = property_scene(e, false);
    if stage == 2 {
        return args![this, name, stream, 1u8, 1u8].to_vec();
    }

    e.call(0x0043_ace0, &args![this, name, stream, 1u8, 1u8]);

    let (this, stream, name, _) = property_scene(e, false);
    args![this, name, stream, 0u8, 1u8].to_vec()
}

fn prepare_init_model_runs_the_editor_branch_only_when_the_flag_is_set(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    quiet_init_engine(e);
    let (this, stream, name, root) = property_scene(e, false);

    let controller = 0x7000_1000;
    e.mem.set_u32(root.addr() + 0xc, controller);
    let casted = e.mem.alloc(8);
    let target = object(e, EDITOR_VTABLE);
    e.mem.set_u32(casted, target.addr());
    let editor_name = text(e, "Root");
    e.mem.set_u32(root.addr() + 8, editor_name);
    e.register_double(DYNAMIC_CAST, move |_, _| casted.into_ret());
    e.register_double(CAST_RESULT_POINTER, |e, a| e.mem.u32(a[0]).into_ret());

    if stage == 0 {
        return args![this, name, stream, 0u8, 0u8].to_vec();
    }

    e.call(0x0043_ace0, &args![this, name, stream, 0u8, 0u8]);

    let (this, stream, name, root) = property_scene(e, false);
    e.mem.set_u32(root.addr() + 0xc, controller);
    e.mem.set_u32(root.addr() + 8, editor_name);
    e.mem.set_u8(GUN_WOBBLE_FLAG, 1);
    if stage == 1 {
        return args![this, name, stream, 0u8, 0u8].to_vec();
    }

    e.call(0x0043_ace0, &args![this, name, stream, 0u8, 0u8]);

    let (this, stream, name, root) = property_scene(e, false);
    e.mem.set_u32(root.addr() + 0xc, controller);
    e.register_double(DYNAMIC_CAST, |_, _| 0u32.into_ret());
    args![this, name, stream, 0u8, 0u8].to_vec()
}

#[test]
fn loader_palette_bucket() {
    Diff::new(entry!(0x0043_c530, model_requests::palette_bucket(u32) -> u32))
        .goes_by_address(LOADER_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_palette_bucket_is_the_key_over_16_modulo_1001(e, 0),
            1 => prepare_palette_bucket_is_the_key_over_16_modulo_1001(e, 1),
            2 => prepare_palette_bucket_is_the_key_over_16_modulo_1001(e, 2),
            3 => prepare_palette_bucket_is_the_key_over_16_modulo_1001(e, 3),
            4 => prepare_palette_bucket_is_the_key_over_16_modulo_1001(e, 4),
            5 => prepare_palette_bucket_is_the_key_over_16_modulo_1001(e, 5),
            6 => prepare_palette_bucket_is_the_key_over_16_modulo_1001(e, 6),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn loader_task_priority_byte() {
    Diff::new(entry!(
        0x0043_cc60,
        model_requests::task_priority_byte(Ptr<IOTask>) -> u8
    ))
    .goes_by_address(LOADER_CALLS)
    .translation_calls_plainly(&[0x0043_cc80, 0x0043_cca0])
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_task_key_is_shifted_arithmetically_by_16(e, 1))
    .run()
    .assert_same();
}

#[test]
fn loader_biped_slot() {
    Diff::new(entry!(0x0043_f220, model_requests::biped_slot(Ptr, u32) -> Ptr))
        .goes_by_address(LOADER_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_biped_slot_entry_address_is_0x2c_plus_0x10_per_slot(e, 0),
            1 => prepare_biped_slot_entry_address_is_0x2c_plus_0x10_per_slot(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn loader_task_key() {
    Diff::new(entry!(
        0x0043_cc80,
        model_requests::task_key(Ptr<IOTask>) -> u64
    ))
    .goes_by_address(LOADER_CALLS)
    .translation_calls_plainly(&[0x0043_cca0])
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_task_key_is_shifted_arithmetically_by_16(e, 0))
    .run()
    .assert_same();
}

#[test]
fn loader_shifted_task_key() {
    Diff::new(entry!(0x0043_cca0, model_requests::shifted_task_key(Ptr) -> u64))
        .goes_by_address(LOADER_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_task_key_is_shifted_arithmetically_by_16(e, 2))
        .run()
        .assert_same();
}

#[test]
fn loader_queue_named_model() {
    Diff::new(entry!(
        0x0044_40d0,
        model_requests::queue_named_model(Ptr<ModelLoader>, u32, Ptr, u32, Ptr, u32, u8, u8, u8)
    ))
    .goes_by_address(LOADER_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_name_model_queueing_builds_a_task_for_a_model_that_is_not_loaded(e),
        1 => prepare_name_model_queueing_handles_a_loaded_model(e, 0),
        2 => prepare_name_model_queueing_handles_a_loaded_model(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_queue_model_with_context() {
    Diff::new(entry!(
        0x0044_4350,
        model_requests::queue_model_with_context(
            Ptr<ModelLoader>,
            u32,
            u32,
            Ptr,
            u32,
            Ptr,
            u32,
            u8,
            u8,
            u8,
        )
    ))
    .goes_by_address(LOADER_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_model_queueing_with_an_argument_starts_the_task_with_slot_0x30(e, 0),
        1 => prepare_model_queueing_with_an_argument_starts_the_task_with_slot_0x30(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_pack_task_key() {
    Diff::new(entry!(
        0x0043_dbb0,
        model_requests::pack_task_key(Ptr<IOTask>, i8, u32, u8, u16)
    ))
    .goes_by_address(LOADER_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_key_packing_takes_the_low_byte_and_word(e))
    .run()
    .assert_same();
}

#[test]
fn loader_set_task_priority() {
    Diff::new(entry!(
        0x0044_05d0,
        model_requests::set_task_priority(Ptr<IOTask>, u8)
    ))
    .goes_by_address(LOADER_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_priority_replaces_bits_16_to_23_of_the_key(e))
    .run()
    .assert_same();
}

#[test]
fn loader_queued_kf_run() {
    Diff::new(entry!(
        0x0043_e2a0,
        model_requests::queued_kf_run(Ptr<QueuedKF>)
    ))
    .goes_by_address(LOADER_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_kf_run_takes_the_loaders_model_and_sets_bit_1(e),
        1 => prepare_kf_run_reads_the_file_into_a_new_model(e),
        2 => prepare_kf_run_logs_a_file_that_cannot_be_opened_or_read(e, 0),
        3 => prepare_kf_run_logs_a_file_that_cannot_be_opened_or_read(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_queue_paired_task() {
    Diff::new(entry!(
        0x0044_4f10,
        model_requests::queue_paired_task(Ptr<ModelLoader>, u32, u32, u32)
    ))
    .goes_by_address(LOADER_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_task_0043db30_is_queued_only_with_both_arguments(e, 0),
        1 => prepare_task_0043db30_is_queued_only_with_both_arguments(e, 1),
        2 => prepare_task_0043db30_is_queued_only_with_both_arguments(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_queued_texture_run() {
    Diff::new(entry!(
        0x0043_c150,
        model_requests::queued_texture_run(Ptr<QueuedTexture>)
    ))
    .goes_by_address(LOADER_CALLS)
    .translation_calls_plainly(&[0x0043_c3f0, 0x0043_c410])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_run_keeps_a_texture_the_palette_already_has(e, 0),
        1 => prepare_run_keeps_a_texture_the_palette_already_has(e, 1),
        2 => prepare_run_keeps_a_texture_the_palette_already_has(e, 2),
        3 => prepare_run_looks_a_texture_up_by_name_without_a_file_entry(e),
        4 => prepare_run_loads_a_plain_texture_from_its_file(e),
        5 => prepare_run_loads_an_environment_map_through_a_fixed_string(e),
        6 => prepare_run_logs_why_no_file_could_be_opened(e, 0),
        7 => prepare_run_logs_why_no_file_could_be_opened(e, 1),
        8 => prepare_run_logs_why_no_file_could_be_opened(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_io_task_generate_key() {
    Diff::new(entry!(
        0x0043_db70,
        model_requests::io_task_generate_key(Ptr<IOTask>)
    ))
    .goes_by_address(LOADER_CALLS)
    .translation_calls_plainly(&[0x0043_cc80, 0x0043_cca0, 0x0043_dbb0])
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_generate_key_packs_kind_counters_and_priority(e))
    .run()
    .assert_same();
}

#[test]
fn loader_queued_model_run() {
    Diff::new(entry!(
        0x0043_ccf0,
        model_requests::queued_model_run(Ptr<QueuedModel>)
    ))
    .goes_by_address(LOADER_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_model_run_without_a_file_name_does_nothing(e),
        1 => prepare_model_run_takes_a_model_the_loader_already_has(e),
        2 => prepare_model_run_loads_the_file_into_a_stream_and_builds_the_model(e, 0),
        3 => prepare_model_run_loads_the_file_into_a_stream_and_builds_the_model(e, 1),
        4 => prepare_model_run_loads_the_file_into_a_stream_and_builds_the_model(e, 2),
        5 => prepare_model_run_logs_a_failed_load_unless_bit_10_allows_a_model(e, 0),
        6 => prepare_model_run_logs_a_failed_load_unless_bit_10_allows_a_model(e, 1),
        7 => prepare_model_run_without_a_file_logs_find_or_builds_with_bit_10(e, 0),
        8 => prepare_model_run_without_a_file_logs_find_or_builds_with_bit_10(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_queued_model_finish() {
    Diff::new(entry!(
        0x0043_d180,
        model_requests::queued_model_finish(Ptr<QueuedModel>)
    ))
    .goes_by_address(LOADER_CALLS)
    .translation_calls_plainly(&[0x0043_b230, 0x0043_d450, 0x0043_d4d0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_model_finish_sets_the_fade_range_from_the_radius(e),
        1 => prepare_model_finish_limits_the_range_to_the_world(e),
        2 => prepare_model_finish_takes_a_tiny_radius_from_the_maximum_bound(e, 0),
        3 => prepare_model_finish_takes_a_tiny_radius_from_the_maximum_bound(e, 1),
        4 => prepare_model_finish_uses_the_overridden_visual_distance_when_set(e),
        5 => prepare_model_finish_branches_on_flags_missing_objects_and_the_map(e, 0),
        6 => prepare_model_finish_branches_on_flags_missing_objects_and_the_map(e, 1),
        7 => prepare_model_finish_branches_on_flags_missing_objects_and_the_map(e, 2),
        8 => prepare_model_finish_branches_on_flags_missing_objects_and_the_map(e, 3),
        9 => prepare_model_finish_branches_on_flags_missing_objects_and_the_map(e, 4),
        10 => prepare_model_finish_replaces_the_model_when_the_map_has_one(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_model_loader_queue_texture() {
    Diff::new(entry!(0x0044_36c0, model_requests::model_loader_queue_texture(Ptr<ModelLoader>, u32, i32, Ptr) -> bool))
       .goes_by_address(LOADER_CALLS)
       .translation_calls_plainly(&[0x0043_cc60, 0x0043_cc80, 0x0043_cca0, 0x0044_3540])

       .inputs(&[Input::Of(&[0,1,2,3,4,5])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_queue_texture_queues_a_texture_found_in_the_palette(e),
1=>prepare_queue_texture_reports_false_for_a_found_texture_without_a_parent(e),
2=>prepare_queue_texture_by_name_builds_a_task_from_the_file_entry(e),
3=>prepare_queue_texture_by_name_lets_a_queued_task_for_the_entry_be_taken_over(e),
4=>prepare_queue_texture_by_name_builds_a_task_from_the_name_without_a_file_entry_variant_0(e),
5=>prepare_queue_texture_by_name_builds_a_task_from_the_name_without_a_file_entry_variant_1(e),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn loader_queue_post_process() {
    Diff::new(entry!(
        0x0043_d6b0,
        model_requests::queue_post_process(Ptr, Ptr<IOTask>)
    ))
    .goes_by_address(LOADER_CALLS)
    .translation_calls_plainly(&[0x0043_cc80, 0x0043_cca0])
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_post_process_body_queues_under_the_priority_byte(e))
    .run()
    .assert_same();
}

#[test]
fn loader_model_loader_find_model() {
    Diff::new(entry!(0x0044_72a0, model_requests::model_loader_find_model(Ptr, u32, Ptr) -> bool))
        .goes_by_address(LOADER_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_find_model_stores_the_model_when_found(e, 0),
            1 => prepare_find_model_stores_the_model_when_found(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn loader_queue_child_task() {
    Diff::new(entry!(
        0x0044_4fe0,
        model_requests::queue_child_task(Ptr<ModelLoader>, u32, Ptr, u32, Ptr)
    ))
    .goes_by_address(LOADER_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_task_0043eaf0_gets_its_parent_and_is_stored(e))
    .run()
    .assert_same();
}

#[test]
fn loader_queue_tree_model() {
    Diff::new(entry!(
        0x0044_45c0,
        model_requests::queue_tree_model(Ptr<ModelLoader>, Ptr, Ptr, Ptr, u32, Ptr, u32)
    ))
    .goes_by_address(LOADER_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_tree_model_queueing_builds_the_task_and_stores_it(e))
    .run()
    .assert_same();
}

#[test]
fn loader_drain_file_list() {
    Diff::new(entry!(
        0x0044_6500,
        model_requests::drain_file_list(Ptr, Ptr, u32, Ptr, u32)
    ))
    .goes_by_address(LOADER_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_drain_file_list_drains_the_list(e),
        1 => prepare_drain_file_list_skips_empty_heads_and_applies_the_prefix(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_queue_idle_animation() {
    Diff::new(entry!(
        0x0044_5200,
        model_requests::queue_idle_animation(Ptr<ModelLoader>, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(LOADER_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => {
            prepare_animation_idle_queueing_adds_the_task_to_the_idle_map_and_starts_it_variant_0(e)
        }
        1 => {
            prepare_animation_idle_queueing_adds_the_task_to_the_idle_map_and_starts_it_variant_1(e)
        }
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_bs_shader_property_set_flag() {
    Diff::new(entry!(
        0x0044_1130,
        model_requests::bs_shader_property_set_flag(Ptr, u32, u8)
    ))
    .goes_by_address(LOADER_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_shader_property_flags_are_set_and_cleared_by_bit_number(e, 0),
        1 => prepare_shader_property_flags_are_set_and_cleared_by_bit_number(e, 1),
        2 => prepare_shader_property_flags_are_set_and_cleared_by_bit_number(e, 2),
        3 => prepare_shader_property_flags_are_set_and_cleared_by_bit_number(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_queued_helmet_run() {
    Diff::new(entry!(
        0x0043_f240,
        model_requests::queued_helmet_run(Ptr<QueuedHelmet>)
    ))
    .goes_by_address(LOADER_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_helmet_run_loads_the_face_gen_model_of_each_slot_in_use(e, 0),
        1 => prepare_helmet_run_loads_the_face_gen_model_of_each_slot_in_use(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_begin_queued_file() {
    Diff::new(entry!(
        0x0044_7980,
        model_requests::begin_queued_file(Ptr, u32, u32)
    ))
    .goes_by_address(LOADER_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_begin_queued_file_builds_and_starts_a_queued_file(e))
    .run()
    .assert_same();
}

#[test]
fn loader_ni_matrix3_make_y_rotation() {
    Diff::new(entry!(
        0x0043_f850,
        model_requests::ni_matrix3_make_y_rotation(Ptr, f32)
    ))
    .goes_by_address(LOADER_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_matrix_y_rotation_fills_cos_sin(e))
    .run()
    .assert_same();
}

#[test]
fn loader_queue_models() {
    Diff::new(entry!(
        0x0044_63b0,
        model_requests::queue_models(Ptr, Ptr, Ptr, u32, Ptr, u32)
    ))
    .goes_by_address(LOADER_CALLS)
    .translation_calls_plainly(&[0x0044_64c0])
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_queue_models_queues_models_with_and_without_entries(e, 0),
        1 => prepare_queue_models_queues_models_with_and_without_entries(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_queued_helmet_attach() {
    Diff::new(entry!(
        0x0043_fb80,
        model_requests::queued_helmet_attach(Ptr<QueuedHelmet>)
    ))
    .goes_by_address(LOADER_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_helmet_attach_attaches_each_cloned_node(e))
    .run()
    .assert_same();
}

#[test]
fn loader_model_loader_queue_egm_file() {
    Diff::new(entry!(
        0x0044_7bf0,
        model_requests::model_loader_queue_egm_file(Ptr, Ptr, u32, u32, u32)
    ))
    .goes_by_address(LOADER_CALLS)
    .translation_calls_plainly(&[0x0044_7a40, 0x0044_83a0])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_queue_egm_file_queues_the_cached_pair(e),
        1 => prepare_queue_egm_file_queues_both_sides_for_kind_nine(e),
        2 => prepare_queue_egm_file_without_a_parent_queues_nothing_for_a_hit(e),
        3 => prepare_queue_egm_file_falls_back_to_the_name_without_a_cache_hit_variant_0(e),
        4 => prepare_queue_egm_file_falls_back_to_the_name_without_a_cache_hit_variant_1(e),
        5 => prepare_queue_egm_file_falls_back_to_the_name_without_a_cache_hit_variant_2(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_queue_keyframe() {
    Diff::new(entry!(
        0x0044_46a0,
        model_requests::queue_keyframe(Ptr<ModelLoader>, u32, u32, Ptr) -> bool
    ))
    .goes_by_address(LOADER_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_kf_queueing_builds_a_task_from_the_name_or_the_loaded_model(e, 0),
        1 => prepare_kf_queueing_builds_a_task_from_the_name_or_the_loaded_model(e, 1),
        2 => prepare_kf_queueing_without_a_parent_ignores_a_loaded_model(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_model_loader_queue_texture_ov2() {
    Diff::new(entry!(
        0x0044_3af0,
        model_requests::model_loader_queue_texture_ov2(Ptr<ModelLoader>, u32, i32, Ptr) -> bool
    ))
    .goes_by_address(LOADER_CALLS)
    .translation_calls_plainly(&[0x0043_cc60, 0x0043_cc80, 0x0043_cca0, 0x0044_3540])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_queue_texture_by_entry_queues_a_found_texture_or_none_without_a_parent(e, 0),
        1 => prepare_queue_texture_by_entry_queues_a_found_texture_or_none_without_a_parent(e, 1),
        2 => prepare_queue_texture_by_entry_builds_a_new_task_when_nothing_is_taken_over(e, 0),
        3 => prepare_queue_texture_by_entry_builds_a_new_task_when_nothing_is_taken_over(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_release_keyframe() {
    Diff::new(entry!(
        0x0044_5370,
        model_requests::release_keyframe(Ptr<ModelLoader>, u32, u8)
    ))
    .goes_by_address(LOADER_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_kf_release_removes_and_deletes_an_unreferenced_model(e),
        1 => prepare_kf_release_keeps_referenced_models_and_removal_off(e, 0),
        2 => prepare_kf_release_keeps_referenced_models_and_removal_off(e, 1),
        3 => prepare_kf_release_delays_the_free_while_the_data_handler_flag_is_set(e, 0),
        4 => prepare_kf_release_delays_the_free_while_the_data_handler_flag_is_set(e, 1),
        5 => prepare_kf_release_ignores_unknown_models(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_model_loader_load_kf() {
    Diff::new(entry!(0x0044_71c0, model_requests::model_loader_load_kf(Ptr, u32) -> Ptr))
        .goes_by_address(LOADER_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_load_kf_builds_a_queued_kf_when_the_map_has_none(e),
            1 => prepare_load_kf_logs_a_known_model_with_a_zero_reference_total(e),
            2 => prepare_load_kf_returns_zero_without_a_model(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn loader_queue_helmet() {
    Diff::new(entry!(
        0x0044_50c0,
        model_requests::queue_helmet(Ptr<ModelLoader>, Ptr, Ptr, u32, Ptr, u32)
    ))
    .goes_by_address(LOADER_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_helmet_queueing_adds_a_new_task_to_the_map_and_starts_it(e),
        1 => prepare_helmet_queueing_clears_a_refused_task_and_keeps_a_known_one(e, 0),
        2 => prepare_helmet_queueing_clears_a_refused_task_and_keeps_a_known_one(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_model_loader_queue_face_gen_file() {
    Diff::new(entry!(
        0x0044_7a40,
        model_requests::model_loader_queue_face_gen_file(Ptr, u32, u32, u32, u32)
    ))
    .goes_by_address(LOADER_CALLS)
    .translation_calls_plainly(&[0x0044_83a0])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_queue_face_gen_file_builds_a_file_when_none_is_loaded(e),
        1 => prepare_queue_face_gen_file_uses_the_loaded_file_when_there_is_a_parent(e),
        2 => prepare_queue_face_gen_file_does_nothing_for_a_loaded_file_without_parent(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_queued_helmet_queue_me() {
    Diff::new(entry!(
        0x0043_f120,
        model_requests::queued_helmet_queue_me(Ptr<QueuedHelmet>)
    ))
    .goes_by_address(LOADER_CALLS)
    .translation_calls_plainly(&[0x0043_cc60, 0x0043_cc80, 0x0043_cca0, 0x0043_f220])
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_helmet_queue_me_queues_each_slot_in_use(e))
    .run()
    .assert_same();
}

#[test]
fn loader_queued_reference_background_clone() {
    Diff::new(entry!(
        0x0044_0a90,
        model_requests::queued_reference_background_clone(Ptr<QueuedReference>) -> bool
    ))
    .goes_by_address(LOADER_CALLS)
    .translation_calls_plainly(&[0x0043_fcd0])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_background_clone_stores_and_releases_the_clone_of_a_loaded_cell(e),
        1 => prepare_background_clone_answers_true_for_a_loaded_cell_without_cloning(e, 0),
        2 => prepare_background_clone_answers_true_for_a_loaded_cell_without_cloning(e, 1),
        3 => prepare_background_clone_answers_false_for_an_unloaded_cell(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_queued_tree_queue_models() {
    Diff::new(entry!(
        0x0044_0ed0,
        model_requests::queued_tree_queue_models(Ptr<QueuedReference>)
    ))
    .goes_by_address(LOADER_CALLS)
    .translation_calls_plainly(&[0x0043_cc60, 0x0043_cc80, 0x0043_cca0])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_tree_queue_models_without_a_reference_keeps_the_base_multiplier(e),
        1 => prepare_tree_queue_models_picks_the_lod_multiplier_variant_0(e),
        2 => prepare_tree_queue_models_picks_the_lod_multiplier_variant_1(e),
        3 => prepare_tree_queue_models_picks_the_lod_multiplier_variant_2(e),
        4 => prepare_tree_queue_models_picks_the_lod_multiplier_variant_3(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_queued_reference_use_distant_3d() {
    Diff::new(entry!(
        0x0044_0190,
        model_requests::queued_reference_use_distant_3d(Ptr<QueuedReference>)
    ))
    .goes_by_address(LOADER_CALLS)
    .translation_calls_plainly(&[0x0043_b230])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_use_distant_3d_sets_the_lod_type_of_the_fade_node_and_attaches_it(e),
        1 => {
            prepare_use_distant_3d_attaches_a_fade_node_without_the_lod_change_when_slot_10_is_zero(
                e,
            )
        }
        2 => prepare_use_distant_3d_lets_a_clone_without_fade_node_go(e),
        3 => prepare_use_distant_3d_without_a_model_only_releases_the_pointer(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_queued_tree_billboard_create_billboard() {
    Diff::new(entry!(
        0x0043_d750,
        model_requests::queued_tree_billboard_create_billboard(Ptr<QueuedTreeBillboard>)
    ))
    .goes_by_address(LOADER_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_tree_billboard_creates_the_distant_node_and_deletes_it_again(e, 0),
        1 => prepare_tree_billboard_creates_the_distant_node_and_deletes_it_again(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_model_loader_load_file() {
    Diff::new(entry!(0x0044_7080, model_requests::model_loader_load_file(Ptr, u32, u32, u8, u32, u8, u8) -> Ptr))
       .goes_by_address(LOADER_CALLS)


       .inputs(&[Input::Of(&[0,1,2,3,4,5,6,7,8,9,10])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_load_file_builds_a_queued_model_when_the_map_has_none(e),
1=>prepare_load_file_uses_a_known_model_and_logs_a_zero_reference_total(e),
2=>prepare_load_file_returns_zero_without_a_model(e),
3=>prepare_jip_h06_seam_sees_the_loaded_object_variant_0(e, 0),
4=>prepare_jip_h06_seam_sees_the_loaded_object_variant_0(e, 1),
5=>prepare_jip_h06_seam_sees_the_loaded_object_variant_1(e, 0),
6=>prepare_jip_h06_seam_sees_the_loaded_object_variant_1(e, 1),
7=>prepare_jip_h06_seam_sees_the_loaded_object_variant_2(e, 0),
8=>prepare_jip_h06_seam_sees_the_loaded_object_variant_2(e, 1),
9=>prepare_jip_h06_seam_sees_the_loaded_object_variant_3(e, 0),
10=>prepare_jip_h06_seam_sees_the_loaded_object_variant_3(e, 1),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn loader_queued_helmet_check_finished() {
    Diff::new(entry!(
        0x0043_f2f0,
        model_requests::queued_helmet_check_finished(Ptr<QueuedHelmet>)
    ))
    .goes_by_address(LOADER_CALLS)
    .translation_calls_plainly(&[
        0x0043_b230,
        0x0043_b480,
        0x0043_b4a0,
        0x0043_f850,
        0x0043_f8d0,
        0x0043_fa80,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
    ])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_helmet_check_finished_without_bit_1_is_the_file_check(e),
        1 => prepare_helmet_check_finished_queues_a_new_task(e),
        2 => prepare_helmet_check_finished_does_not_clone_for_the_player_or_early(e, 0),
        3 => prepare_helmet_check_finished_does_not_clone_for_the_player_or_early(e, 1),
        4 => prepare_helmet_check_finished_does_not_clone_for_the_player_or_early(e, 2),
        5 => prepare_helmet_check_finished_does_not_clone_for_the_player_or_early(e, 3),
        6 => prepare_helmet_check_finished_clones_and_turns_the_child(e),
        7 => prepare_helmet_check_finished_asks_the_face_gen_model_when_the_setting_is_set(e, 0),
        8 => prepare_helmet_check_finished_asks_the_face_gen_model_when_the_setting_is_set(e, 1),
        9 => prepare_helmet_check_finished_skips_what_cannot_be_cloned(e, 0),
        10 => prepare_helmet_check_finished_skips_what_cannot_be_cloned(e, 1),
        11 => prepare_helmet_check_finished_skips_what_cannot_be_cloned(e, 2),
        12 => prepare_helmet_check_finished_skips_what_cannot_be_cloned(e, 3),
        13 => prepare_helmet_check_finished_skips_what_cannot_be_cloned(e, 4),
        14 => prepare_helmet_check_finished_skips_what_cannot_be_cloned(e, 5),
        15 => prepare_helmet_check_finished_skips_what_cannot_be_cloned(e, 6),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_queued_model_queue_me_ov2() {
    Diff::new(entry!(
        0x0043_cb50,
        model_requests::queued_model_queue_me_ov2(Ptr<QueuedModel>, u32)
    ))
    .goes_by_address(LOADER_CALLS)
    .translation_calls_plainly(&[0x0043_cc60, 0x0043_cc80, 0x0043_cca0])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_model_queue_me_ov2_queues_the_textures_and_texture_sets(e),
        1 => prepare_model_queue_me_ov2_without_block_or_tes_model_only_flags_and_checks(e, 0),
        2 => prepare_model_queue_me_ov2_without_block_or_tes_model_only_flags_and_checks(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_queued_file_load_run() {
    Diff::new(entry!(
        0x0044_1e40,
        model_requests::queued_file_load_run(Ptr<QueuedFileLoad>)
    ))
    .goes_by_address(LOADER_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_file_load_run_keeps_a_file_the_loader_already_has(e),
        1 => prepare_file_load_run_builds_a_loaded_file_for_the_file_it_finds(e),
        2 => prepare_file_load_run_stores_nothing_when_the_allocation_fails(e),
        3 => prepare_file_load_run_logs_a_missing_file(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_model_loader_load_addons() {
    Diff::new(entry!(
        0x0044_8a90,
        model_requests::model_loader_load_addons(Ptr, u32)
    ))
    .goes_by_address(LOADER_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_load_addons_loads_a_missing_addon_and_destroys_its_model(e),
        1 => prepare_load_addons_leaves_a_known_or_flagged_addon_alone(e, 0),
        2 => prepare_load_addons_leaves_a_known_or_flagged_addon_alone(e, 1),
        3 => prepare_load_addons_leaves_a_known_or_flagged_addon_alone(e, 2),
        4 => prepare_load_addons_leaves_a_known_or_flagged_addon_alone(e, 3),
        5 => prepare_load_addons_visits_the_children(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_queued_reference_queue_models() {
    Diff::new(entry!(
        0x0044_0050,
        model_requests::queued_reference_queue_models(Ptr<QueuedReference>)
    ))
    .goes_by_address(LOADER_CALLS)
    .translation_calls_plainly(&[0x0043_cc60, 0x0043_cc80, 0x0043_cca0])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_queue_models_queues_the_model_the_lookup_and_the_destruction_files(e),
        1 => prepare_queue_models_skips_the_lookup_when_the_loader_queued_a_model(e),
        2 => prepare_queue_models_does_nothing_without_a_model_name(e, 0),
        3 => prepare_queue_models_does_nothing_without_a_model_name(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_model_loader_build_kf_file_list() {
    Diff::new(entry!(0x0044_7330, model_requests::model_loader_build_kf_file_list(Ptr, u32, u8, u8, u32) -> u32))
       .goes_by_address(LOADER_CALLS)
       .translation_calls_plainly(&[0x0044_7850])

       .inputs(&[Input::Of(&[0,1,2,3,4,5,6])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_build_kf_file_list_merges_the_twelve_root_lists(e),
1=>prepare_build_kf_file_list_appends_the_creature_list_to_the_first(e),
2=>prepare_build_kf_file_list_copies_only_the_creature_list_without_the_flag(e, 0),
3=>prepare_build_kf_file_list_copies_only_the_creature_list_without_the_flag(e, 1),
4=>prepare_build_kf_file_list_searches_the_disk_without_an_idle_manager(e),
5=>prepare_build_kf_file_list_searches_the_meshes_directory_for_a_bare_name(e),
6=>prepare_build_kf_file_list_adds_the_locomotion_directories(e),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn loader_take_over_task() {
    Diff::new(entry!(
        0x0044_3540,
        model_requests::take_over_task(Ptr<ModelLoader>, u32, i32, Ptr) -> bool
    ))
    .goes_by_address(LOADER_CALLS)
    .translation_calls_plainly(&[0x0043_cc60, 0x0043_cc80, 0x0043_cca0])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_takeover_requeues_a_task_of_a_higher_priority_number(e),
        1 => prepare_takeover_wakes_the_manager_when_the_priority_is_not_worse(e),
        2 => prepare_takeover_keeps_the_flag_while_the_thread_flag_is_set(e),
        3 => prepare_takeover_refuses_without_a_task_a_late_state_or_a_state_change(e, 0),
        4 => prepare_takeover_refuses_without_a_task_a_late_state_or_a_state_change(e, 1),
        5 => prepare_takeover_refuses_without_a_task_a_late_state_or_a_state_change(e, 2),
        6 => prepare_takeover_refuses_when_the_state_cannot_be_put_back(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_model_loader_queue_tri_file() {
    Diff::new(entry!(
        0x0044_8080,
        model_requests::model_loader_queue_tri_file(Ptr, Ptr, u32, u32, u32)
    ))
    .goes_by_address(LOADER_CALLS)
    .translation_calls_plainly(&[0x0044_7a40, 0x0044_83a0])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_queue_tri_file_queues_the_cached_pair(e),
        1 => prepare_queue_tri_file_falls_back_to_the_tri_name_variant_0(e),
        2 => prepare_queue_tri_file_falls_back_to_the_tri_name_variant_1(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_model_loader_queue_animations() {
    Diff::new(entry!(
        0x0044_5a10,
        model_requests::model_loader_queue_animations(Ptr, Ptr, u32, Ptr, Ptr, u8, u8)
    ))
    .goes_by_address(LOADER_CALLS)
    .translation_calls_plainly(&[0x0044_6500])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_queue_animations_queues_the_skeleton_files_of_an_actor(e),
        1 => prepare_queue_animations_skeleton_actor_with_another_model_does_nothing(e),
        2 => prepare_queue_animations_queues_the_kf_file_list_of_a_skeleton(e),
        3 => prepare_queue_animations_queues_the_idle_list_of_a_female_actor(e),
        4 => prepare_queue_animations_queues_the_special_animations_of_the_cast(e),
        5 => prepare_queue_animations_picks_the_child_and_male_idle_directories_variant_0(e),
        6 => prepare_queue_animations_picks_the_child_and_male_idle_directories_variant_1(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_queued_reference_check_finished() {
    Diff::new(entry!(
        0x0044_0780,
        model_requests::queued_reference_check_finished(Ptr<QueuedReference>)
    ))
    .goes_by_address(LOADER_CALLS)
    .translation_calls_plainly(&[0x0043_fcd0])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_check_finished_attaches_a_ready_task_through_the_loader(e),
        1 => prepare_check_finished_post_processes_when_a_condition_fails(e, 0),
        2 => prepare_check_finished_post_processes_when_a_condition_fails(e, 1),
        3 => prepare_check_finished_post_processes_when_a_condition_fails(e, 2),
        4 => prepare_check_finished_post_processes_when_a_condition_fails(e, 3),
        5 => prepare_check_finished_post_processes_when_a_condition_fails(e, 4),
        6 => prepare_check_finished_does_nothing_for_unready_tasks(e, 0),
        7 => prepare_check_finished_does_nothing_for_unready_tasks(e, 1),
        8 => prepare_check_finished_does_nothing_for_unready_tasks(e, 2),
        9 => prepare_check_finished_post_processes_when_a_reference_slot_refuses_variant_0(e),
        10 => prepare_check_finished_post_processes_when_a_reference_slot_refuses_variant_1(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_background_clone_thread_thread_update() {
    Diff::new(entry!(0x0044_2350, model_requests::background_clone_thread_thread_update(Ptr<BackgroundCloneThread>)))
       .goes_by_address(LOADER_CALLS)


       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_thread_update_post_processes_a_task_that_wants_it(e),
1=>prepare_thread_update_skips_finished_and_unchangeable_tasks_and_unwanted_post_processing(e),
2=>prepare_thread_update_without_a_flag_change_does_not_run_when_exit_is_set(e),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn loader_queue_form_model() {
    Diff::new(entry!(
        0x0044_3dc0,
        model_requests::queue_form_model(
            Ptr<ModelLoader>,
            Ptr,
            Ptr,
            u32,
            Ptr,
            u32,
            u8,
            u8,
            u8,
            f32,
        )
    ))
    .goes_by_address(LOADER_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_tes_model_queueing_builds_a_task_for_a_model_that_is_not_loaded(e),
        1 => prepare_tes_model_queueing_uses_a_loaded_model_for_the_wanted_parent(e),
        2 => prepare_tes_model_queueing_clears_the_result_for_a_loaded_model_without_parent(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_queued_reference_queue_me() {
    Diff::new(entry!(
        0x0043_fed0,
        model_requests::queued_reference_queue_me(Ptr<QueuedReference>)
    ))
    .goes_by_address(LOADER_CALLS)
    .translation_calls_plainly(&[0x0043_cc80, 0x0043_cca0])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_queue_me_queues_decal_texture_sets_of_type_4_and_runs_the_task_slots(e),
        1 => prepare_queue_me_without_use_distant_3d_or_decals_only_queues_models(e, 0),
        2 => prepare_queue_me_without_use_distant_3d_or_decals_only_queues_models(e, 1),
        3 => prepare_queue_me_without_use_distant_3d_or_decals_only_queues_models(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_queued_magic_item_queue_me() {
    Diff::new(entry!(
        0x0043_dc70,
        model_requests::queued_magic_item_queue_me(Ptr<QueuedMagicItem>)
    ))
    .goes_by_address(LOADER_CALLS)
    .translation_calls_plainly(&[0x0043_cc60, 0x0043_cc80, 0x0043_cca0])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_magic_item_queue_me_queues_the_effect_model_and_a_weapon_model(e),
        1 => prepare_magic_item_queue_me_queues_both_biped_models_of_an_armor(e),
        2 => prepare_magic_item_queue_me_queues_the_default_model_list_of_an_npc(e, 0),
        3 => prepare_magic_item_queue_me_queues_the_default_model_list_of_an_npc(e, 1),
        4 => prepare_magic_item_queue_me_queues_the_animations_and_model_of_a_creature(e),
        5 => prepare_magic_item_queue_me_skips_what_the_rules_exclude(e),
        6 => prepare_magic_item_queue_me_leaves_out_effects_whose_item_is_queued(e, 0),
        7 => prepare_magic_item_queue_me_leaves_out_effects_whose_item_is_queued(e, 1),
        8 => prepare_magic_item_queue_me_walks_every_effect_of_the_list(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_finish_keyframe_model() {
    Diff::new(entry!(
        0x0043_b7e0,
        model_requests::finish_keyframe_model(Ptr<KFModel>, u32)
    ))
    .goes_by_address(LOADER_CALLS)
    .translation_calls_plainly(&[0x0043_b300])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_finishing_a_kf_model_without_a_sequence_does_nothing(e),
        1 => {
            prepare_finishing_a_kf_model_renames_the_sequence_with_the_part_before_the_underscore(e)
        }
        2 => prepare_finishing_a_kf_model_with_a_plain_name_names_it_once(e, 0),
        3 => prepare_finishing_a_kf_model_with_a_plain_name_names_it_once(e, 1),
        4 => prepare_finishing_a_kf_model_stores_the_group_in_sequences_of_the_checked_class(e, 0),
        5 => prepare_finishing_a_kf_model_stores_the_group_in_sequences_of_the_checked_class(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_remove_unused_models() {
    Diff::new(entry!(
        0x0044_8620,
        model_requests::remove_unused_models(Ptr, u8)
    ))
    .goes_by_address(LOADER_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_remove_unused_models_removes_the_unused_models_and_kf_models(e),
        1 => prepare_remove_unused_models_only_flags_the_loader_while_the_main_loop_is_busy(e, 0),
        2 => prepare_remove_unused_models_only_flags_the_loader_while_the_main_loop_is_busy(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_model_loader_model_loader() {
    Diff::new(entry!(
        0x0044_2650,
        model_requests::model_loader_model_loader(Ptr<ModelLoader>) -> Ptr<ModelLoader>
    ))
    .goes_by_address(LOADER_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_model_loader_constructor_builds_the_maps_and_the_thread(e),
        1 => prepare_model_loader_constructor_registers_the_callbacks_with_the_io_manager(e),
        2 => prepare_model_loader_constructor_stores_null_for_a_failed_allocation(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_model_loader_destructor() {
    Diff::new(entry!(
        0x0044_2aa0,
        model_requests::model_loader_destructor(Ptr<ModelLoader>)
    ))
    .goes_by_address(LOADER_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_model_loader_destructor_counts_and_deletes_the_models_it_still_holds(e),
        1 => {
            prepare_model_loader_destructor_removes_kf_models_without_animation_and_counts_the_rest(
                e,
            )
        }
        2 => prepare_model_loader_destructor_skips_maps_without_entries_and_null_members(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_deliver_animation_model() {
    Diff::new(entry!(
        0x0044_65f0,
        model_requests::deliver_animation_model(Ptr, Ptr, Ptr, u32, Ptr, u32)
    ))
    .goes_by_address(LOADER_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_deliver_animation_model_hands_a_loaded_model_to_the_animation(e),
        1 => prepare_deliver_animation_model_queues_a_replacement_list_with_children(e),
        2 => prepare_deliver_animation_model_drops_a_list_without_children(e),
        3 => prepare_deliver_animation_model_does_nothing_without_a_list_animation_or_item(e, 0),
        4 => prepare_deliver_animation_model_does_nothing_without_a_list_animation_or_item(e, 1),
        5 => prepare_deliver_animation_model_does_nothing_without_a_list_animation_or_item(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn loader_model_init_model() {
    Diff::new(entry!(
        0x0043_ace0,
        model_requests::model_init_model(Ptr<Model>, u32, Ptr, u8, u8)
    ))
    .goes_by_address(LOADER_CALLS)
    .translation_calls_plainly(&[0x0043_b230])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_init_model_loads_the_error_marker_into_an_empty_stream(e),
        1 => prepare_init_model_strips_both_properties_and_logs_with_the_stream_name(e),
        2 => prepare_init_model_logs_without_a_stream_name_when_it_has_none(e),
        3 => prepare_init_model_keeps_properties_that_are_not_the_shared_ones(e),
        4 => prepare_init_model_strips_only_the_second_property_when_the_first_is_missing(e),
        5 => prepare_init_model_prepares_the_object_when_asked(e, 0),
        6 => prepare_init_model_prepares_the_object_when_asked(e, 1),
        7 => prepare_init_model_prepares_the_object_when_asked(e, 2),
        8 => prepare_init_model_prepares_the_object_when_asked(e, 3),
        9 => prepare_init_model_runs_the_editor_branch_only_when_the_flag_is_set(e, 0),
        10 => prepare_init_model_runs_the_editor_branch_only_when_the_flag_is_set(e, 1),
        11 => prepare_init_model_runs_the_editor_branch_only_when_the_flag_is_set(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}
