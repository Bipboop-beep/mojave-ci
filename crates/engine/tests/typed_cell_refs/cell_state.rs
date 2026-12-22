use cell_state::{LoadedCellData, TESObjectCELL};
use engine_core::abi::RetVal;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::Layout;
use engine_core::{args, entry, Engine, Ptr, Ret};
use engine_typed::cell_refs::cell_state;
use std::{cell::RefCell, collections::VecDeque, rc::Rc};
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const ACTOR_VTABLE: u32 = 0x0130_8000;
const ADD_ADDON_NODES: u32 = 0x0057_8060;
const ALLOCATE: u32 = 0x0040_1000;
const ALLOCATE_CDECL: u32 = 0x00aa_13e0;
const BASE_FORM: u32 = 0x114;
const BASE_FORM_FLAG_40: u32 = 0x0054_9580;
const BELONGS: u32 = 0xf8;
const BOUND_BASE_CONSTRUCT: u32 = 0x0062_40d0;
const BOUND_SET_CENTER_AND_RADIUS: u32 = 0x004a_51d0;
const BOUND_SET_RADIUS: u32 = 0x0063_f790;
const BROAD_PHASE_CONSTRUCT: u32 = 0x0062_d5c0;
const BROAD_PHASE_SIZE: u32 = 0x0102_efc0;
const BUFFER_FLAGS_GET: u32 = 0x0042_8110;
const BUFFER_FLAGS_GET_OTHER: u32 = 0x0042_ce30;
const BUFFER_LOAD_BYTES: u32 = 0x0086_4980;
const BUFFER_LOAD_FORM_ID: u32 = 0x0086_48e0;
const BUFFER_LOAD_STRING: u32 = 0x0086_49a0;
const BUFFER_POSITION: u32 = 0x0082_5c00;
const BUFFER_READ: u32 = 0x0085_79e0;
const BUFFER_SAVE_BYTES: u32 = 0x0086_5e50;
const BUFFER_SAVE_FORM_ID: u32 = 0x0086_5df0;
const BUFFER_SAVE_STRING: u32 = 0x0086_5e70;
const BUFFER_VERSION: u32 = 0x008d_f040;
const BUFFER_WRITE: u32 = 0x0085_79b0;
const BYTE_HOLDER_GET: u32 = 0x0040_8d60;
const CACHED_NODE: u32 = 0x128;
const CELL_ADD_REFERENCE: u32 = 0x0054_8230;
const CELL_AFTER_ATTACH_A: u32 = 0x0055_7470;
const CELL_AFTER_ATTACH_B: u32 = 0x0055_75d0;
const CELL_BEFORE_DETACH: u32 = 0x0055_7c40;
const CELL_CHILD_NODE: u32 = 0x0045_6fc0;
const CELL_CLEAR_LOADED_STATE: u32 = 0x0054_6c70;
const CELL_CLEAR_REFERENCES: u32 = 0x0054_5030;
const CELL_CLEAR_SEEN_DATA: u32 = 0x0055_5be0;
const CELL_CLEAR_STATE: u32 = 0x0054_5c10;
const CELL_COLLISION_WORLD: u32 = 0x0053_7b30;
const CELL_CREATE_CELL_DATA: u32 = 0x0054_4630;
const CELL_DETACH_LOADED_3D: u32 = 0x0054_5c10;
const CELL_DETACH_STEP_A: u32 = 0x0055_74d0;
const CELL_DETACH_STEP_B: u32 = 0x0055_76c0;
const CELL_DETACH_TIME: u32 = 0x0054_6af0;
const CELL_EMPTY_CALL: u32 = 0x0045_34f0;
const CELL_ERASE: u32 = 0x0055_10b0;
const CELL_EXTERIOR_DATA: u32 = 0x0054_45d0;
const CELL_EXTRA_DATA_LIST: u32 = 0x0046_10d0;
const CELL_FINISH_3D: u32 = 0x0055_2dc0;
const CELL_FLAG_2: u32 = 0x0045_18e0;
const CELL_FLAG_20: u32 = 0x0050_2180;
const CELL_FLAG_80: u32 = 0x0045_4b10;
const CELL_FULL_NAME_CONSTRUCT: u32 = 0x0040_2d00;
const CELL_FULL_NAME_DESTRUCT: u32 = 0x0059_1300;
const CELL_GET_DATA_X: u32 = 0x0054_4c30;
const CELL_GET_DATA_Y: u32 = 0x0054_4c60;
const CELL_GET_INHERITANCE_FLAGS: u32 = 0x0049_7280;
const CELL_GET_LIGHTING_TEMPLATE: u32 = 0x0055_8b40;
const CELL_GET_STATE: u32 = 0x0045_0fd0;
const CELL_GET_WATER_HEIGHT: u32 = 0x0054_71e0;
const CELL_GET_WORLD_SPACE: u32 = 0x0054_ddd0;
const CELL_HAVOK_WORLD: u32 = 0x0045_43c0;
const CELL_INTERIOR_DATA: u32 = 0x0054_4600;
const CELL_IS_INTERIOR: u32 = 0x0042_5fd0;
const CELL_LOADED_DATA: u32 = 0x0070_58c0;
const CELL_LOAD_3D: u32 = 0x0054_5cf0;
const CELL_LOCK_ENTER: u32 = 0x0054_1ac0;
const CELL_LOCK_LEAVE: u32 = 0x0054_1ae0;
const CELL_NAME_POINTER: u32 = 0x0040_1280;
const CELL_NAV_MESHES: u32 = 0x0070_ec90;
const CELL_NAV_MESH_ARRAY: u32 = 0x0070_ec90;
const CELL_NODE_A: u32 = 0x0054_97a0;
const CELL_NODE_B: u32 = 0x0054_a050;
const CELL_NODE_C: u32 = 0x0054_aa60;
const CELL_NODE_D: u32 = 0x0052_4cf0;
const CELL_NODE_OF_CELL: u32 = 0x0054_5cb0;
const CELL_OPTIONS: u32 = 0x009d_9f20;
const CELL_OWNER: u32 = 0x0054_6a40;
const CELL_PERSISTENT_FLAG: u32 = 0x0055_16c0;
const CELL_PORTAL_GRAPH: u32 = 0x0054_6930;
const CELL_PRIORITY: u32 = 0x0045_8be0;
const CELL_REFERENCES: u32 = 0x0096_04f0;
const CELL_REFERENCE_CENTER: u32 = 0x0054_c030;
const CELL_REFERENCE_LIST: u32 = 0x0096_04f0;
const CELL_RELEASE_STATE: u32 = 0x0054_cd20;
const CELL_RESET_DETACH_TIME: u32 = 0x0054_6b10;
const CELL_SEEN_DATA: u32 = 0x0055_5bc0;
const CELL_SEEN_FLAG: u32 = 0x0055_6850;
const CELL_SET_ADDON_NODES_ATTACHED: u32 = 0x0055_77b0;
const CELL_SET_ATTACHED_FLAG: u32 = 0x0054_b950;
const CELL_SET_CELL_FLAGS: u32 = 0x0046_1310;
const CELL_SET_LAND: u32 = 0x0054_70a0;
const CELL_SET_LIGHTING_TEMPLATE: u32 = 0x0055_8b60;
const CELL_SET_LIGHTS_ATTACHED: u32 = 0x0054_ba80;
const CELL_SET_LOADED_MASTER_DATA: u32 = 0x0054_def0;
const CELL_SET_NAV_MESHES: u32 = 0x0055_7760;
const CELL_SET_OWNER: u32 = 0x0054_6bf0;
const CELL_SET_STATE: u32 = 0x0045_12a0;
const CELL_SET_TERRAIN_UPDATE: u32 = 0x0054_af40;
const CELL_SET_WATER_HEIGHT: u32 = 0x0054_7440;
const CINFO_BASE_DESTRUCT: u32 = 0x0053_8e10;
const CINFO_CONSTRUCT: u32 = 0x00c6_81c0;
const CINFO_MEMBER_DESTRUCT: u32 = 0x0055_8e80;
const CINFO_SET_BROAD_PHASE_SIZE: u32 = 0x00c9_0db0;
const CINFO_SET_GRAVITY: u32 = 0x004a_3f10;
const CLEAR_BUFFER: u32 = 0x0040_3d30;
const CLONE_MATERIAL_PROPERTY: u32 = 0x00b5_7c60;
const COLLISION_WORLD_CONSTRUCT: u32 = 0x0062_1d10;
const COLOUR_BYTE_SCALE: u32 = 0x0101_e568;
const CONTROLLER_UPDATE: u32 = 0x00a5_9c60;
const CREATE_DIRECTORY: u32 = 0x00b0_0800;
const CRT_MEMCMP: u32 = 0x00ec_4835;
const CRT_STRLEN: u32 = 0x00ec_6130;
const DATA: u32 = u32::from_le_bytes(*b"DATA");
const DEALLOCATE: u32 = 0x0040_1030;
const DEBUG_PRINT: u32 = 0x005b_5e40;
const DEBUG_PRINT_LINE: u32 = 0x005b_5e40;
const DEFAULT_WATER_HEIGHT: u32 = 0x0101_6970;
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
const DELETE_FILE: u32 = 0x00af_f0b0;
const DISTANCE_SOURCE_SINGLETON: u32 = 0x011d_ea3c;
const DUPLICATE: u32 = 0xf0;
const EDITOR_ID: u32 = u32::from_le_bytes(*b"EDID");
const EDITOR_ID_WORD: u32 = 0xec;
const EMITTANCE_SOURCE: u32 = 0x12c;
const EMPTY_FUNCTION: u32 = 0x0048_3710;
const ENDIAN_SWAP_ENABLED: u32 = 0x0040_1500;
const ERRORS: u32 = 0x011c_c700;
const ERRORS_RAISED: u32 = 0x011c_c704;
const ERROR_COUNT_GET: u32 = 0x0046_e8a0;
const ERROR_COUNT_SET: u32 = 0x004f_ffe0;
const ERROR_REPORT: u32 = 0x0040_fbe0;
const EXTERIOR_BROAD_PHASE_SIZE: u32 = 0x0102_f104;
const EXTERIOR_COORDINATES: u32 = u32::from_le_bytes(*b"XCLC");
const EXTERIOR_DATA_CONSTRUCT: u32 = 0x0054_0720;
const EXTERIOR_PARENT_LABEL: u32 = 0x0118_7314;
const EXTERIOR_SEEN_DATA_CONSTRUCT: u32 = 0x0087_9940;
const EXTERIOR_WORLD_CONSTRUCT: u32 = 0x00c9_9ff0;
const EXTERIOR_WORLD_EXTENT: u32 = 0x0102_f100;
const EXTERIOR_WORLD_LIMIT: u32 = 0x0102_f0fc;
const EXTRA_DATA_GET_PRIMITIVE: u32 = 0x0041_fbe0;
const EXTRA_DATA_GET_ROOM: u32 = 0x0042_0ed0;
const EXTRA_LIST_COMPARE_LIST: u32 = 0x0041_27e0;
const EXTRA_LIST_CONSTRUCT: u32 = 0x0041_0360;
const EXTRA_LIST_COPY_LIST: u32 = 0x0041_1ec0;
const EXTRA_LIST_DESTRUCT: u32 = 0x0041_03b0;
const EXTRA_LIST_GET_IMPACT_SWAP: u32 = 0x0041_c460;
const EXTRA_LIST_GET_REGION_LIST: u32 = 0x0041_bce0;
const EXTRA_LIST_INIT_ITEM: u32 = 0x0041_6be0;
const EXTRA_LIST_LOAD: u32 = 0x0041_44a0;
const EXTRA_LIST_REMOVE_NON_PERSISTENT: u32 = 0x0041_20b0;
const EXTRA_LIST_SAVE: u32 = 0x0041_2970;
const EXTRA_LIST_SET_COLLISION_WORLD: u32 = 0x0041_ba60;
const EXTRA_LIST_SET_FIELD: u32 = 0x0042_1850;
const EXTRA_LIST_SET_HAVOK_WORLD: u32 = 0x0041_b8d0;
const EXTRA_LIST_SET_IMPACT_SWAP: u32 = 0x0041_c390;
const EXTRA_LIST_SET_NORTH_ROTATION: u32 = 0x0042_1a70;
const EXTRA_LIST_SET_SEEN_DATA: u32 = 0x0042_1940;
const FILE_ADD_FORM: u32 = 0x0047_2fe0;
const FILE_CHUNK_SIZE: u32 = 0x0040_1660;
const FILE_CONSTRUCT: u32 = 0x00b0_0260;
const FILE_GET_CHUNK: u32 = 0x0047_26b0;
const FILE_GET_CHUNK_DATA: u32 = 0x0047_27f0;
const FILE_GET_CHUNK_DATA_SIZED: u32 = 0x0047_2890;
const FILE_GET_FORM_TYPE: u32 = 0x0047_2660;
const FILE_IS_MASTER: u32 = 0x0047_1c20;
const FILE_MASTER_DATA: u32 = 0x0046_7bb0;
const FILE_NEXT_CHUNK: u32 = 0x0047_26f0;
const FILE_SEEK_ORIGIN: u32 = 0x010a_2480;
const FILE_START_GROUP: u32 = 0x0047_3310;
const FILE_SWAP_ENDIAN: u32 = 0x0040_1680;
const FILTER_CONSTRUCT: u32 = 0x0061_f460;
const FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;
const FIXED_STRING_DESTRUCT: u32 = 0x0043_81b0;
const FLAGS_TEST: u32 = 0x0042_80f0;
const FLOAT_TO_INT: u32 = 0x0040_6d90;
const FORMAT_TEXT: u32 = 0x0040_6d00;
const FORM_ADD_CHUNK_ARRAY: u32 = 0x0048_56f0;
const FORM_ADD_CHUNK_BYTE: u32 = 0x0048_58f0;
const FORM_ADD_CHUNK_DATA: u32 = 0x0048_5990;
const FORM_ADD_CHUNK_WORD: u32 = 0x0048_5910;
const FORM_ADD_COMPILE_INDEX: u32 = 0x0048_5d50;
const FORM_CLOSE_FORM: u32 = 0x0048_5680;
const FORM_COMPARE_ALL_COMPONENTS: u32 = 0x0048_5270;
const FORM_COMPARE_FALLBACK: u32 = 0x0048_4020;
const FORM_CONSTRUCT: u32 = 0x0048_3370;
const FORM_COPY_ALL_COMPONENTS: u32 = 0x0048_51b0;
const FORM_DESTRUCT: u32 = 0x0048_3630;
const FORM_DUPLICATE: u32 = 0x0048_67a0;
const FORM_FLAGS: u32 = 0x0044_ddc0;
const FORM_FLAG_2: u32 = 0x0046_0340;
const FORM_FLAG_20: u32 = 0x0044_0d80;
const FORM_FLAG_4000: u32 = 0x0040_77c0;
const FORM_FLAG_8: u32 = 0x0040_13e0;
const FORM_GET_BOUND_SIZE: u32 = 0x0050_ebf0;
const FORM_GET_FILE: u32 = 0x0048_4e60;
const FORM_HAS_CHANGES: u32 = 0x0046_9860;
const FORM_ID: u32 = 0x0084_e3a0;
const FORM_LOAD_FORM: u32 = 0x0048_5110;
const FORM_LOAD_FROM_BUFFER: u32 = 0x0048_4da0;
const FORM_LOAD_GAME: u32 = 0x0048_4c50;
const FORM_LOAD_GAME_DATA: u32 = 0x0048_4d00;
const FORM_LOAD_NUMERIC_ID: u32 = 0x0048_4d40;
const FORM_LOOK_UP: u32 = 0x0048_39c0;
const FORM_SAVE_BASE: u32 = 0x0048_4c20;
const FORM_SAVE_GAME_DATA: u32 = 0x0048_4ce0;
const FORM_SAVE_NUMERIC_ID: u32 = 0x0048_4d20;
const FORM_SAVE_SIZE: u32 = 0x0048_4bf0;
const FORM_SAVE_TO_BUFFER: u32 = 0x0048_4d60;
const FORM_SAVE_TO_FILE: u32 = 0x0048_3d20;
const FORM_SET_FLAG_8: u32 = 0x0048_4ab0;
const FORM_SET_FORM_TYPE: u32 = 0x004f_15a0;
const FORM_START_FORM: u32 = 0x0048_55a0;
const FORM_TYPE: u32 = 0x0040_1170;
const FULL_NAME: u32 = u32::from_le_bytes(*b"FULL");
const FULL_NAME_LENGTH: u32 = 0x0048_cee0;
const FULL_NAME_LOAD: u32 = 0x0048_7050;
const FULL_NAME_SAVE: u32 = 0x0048_7010;
const FULL_NAME_SET: u32 = 0x0048_9100;
const GAME_FINISH_A: u32 = 0x0085_9690;
const GAME_FINISH_B: u32 = 0x0085_8af0;
const GAME_FINISH_C: u32 = 0x0085_f850;
const GAME_FLAG_READ: u32 = 0x0047_c850;
const GAME_FLAG_TEST: u32 = 0x0087_27b0;
const GAME_FLAG_WRITE: u32 = 0x0045_34f0;
const GAME_LOADER_FLAG_SETTER: u32 = 0x0046_23f0;
const GAME_LOADER_POINTER: u32 = 0x011d_df38;
const GAME_LOAD_FORM: u32 = 0x0084_95d0;
const GAME_LOAD_NOTIFY: u32 = 0x0085_8730;
const GET_OPEN_STATE: u32 = 0x0047_b250;
const GRAVITY_Z: u32 = 0x011c_a158;
const GROUP_TAG: u32 = 0x0118_7020;
const HAS_WATER_TEST: u32 = 0x0045_18e0;
const HOLDER_FIELD_70_ADD: u32 = 0x0062_99c0;
const HOLDER_GET_WORLD: u32 = 0x0054_1c80;
const IMPACT_SWAP_CONSTRUCT: u32 = 0x0058_efd0;
const IMPACT_SWAP_FIRST: u32 = u32::from_le_bytes(*b"IMPF");
const IMPACT_SWAP_LOAD: u32 = 0x0058_f180;
const IMPACT_SWAP_SAVE: u32 = 0x0058_f080;
const IMPACT_SWAP_SECOND: u32 = u32::from_le_bytes(*b"IMPS");
const INC_DISABLE_WARNING_COUNT: u32 = 0x0043_b2b0;
const INHERITANCE_FLAGS: u32 = u32::from_le_bytes(*b"LNAM");
const INTERIOR_DATA_CONSTRUCT: u32 = 0x0052_6640;
const INTERIOR_LIGHTING: u32 = u32::from_le_bytes(*b"XCLL");
const INTERIOR_PARENT_LABEL: u32 = 0x0118_72b4;
const INTERIOR_SEEN_DATA_CONSTRUCT: u32 = 0x0087_a100;
const IS_ACTIVATING: u32 = 0x10c;
const IS_MARKER: u32 = 0x100;
const IS_SCRIPTED: u32 = 0x108;
const IS_SLIDING_DOOR: u32 = 0x0051_8080;
const KEY: u32 = 0xe8;
const LAND_SET_CELL: u32 = 0x0053_40e0;
const LARGE_BOUND_SIZE: u32 = 0x0102_ed48;
const LAST_RENDER_FAILURE_CELL: u32 = 0x011c_a218;
const LIGHTING_TEMPLATE_ID: u32 = u32::from_le_bytes(*b"LTMP");
const LINKED_OWNER: u32 = 0x104;
const LISTENER_CONSTRUCT: u32 = 0x0062_4150;
const LISTENER_OBJECT_CONSTRUCT: u32 = 0x0062_a460;
const LISTENER_REGISTER: u32 = 0x0062_42a0;
const LISTENER_SINGLETON: u32 = 0x011c_a088;
const LIST_CLEAR: u32 = 0x0047_0470;
const LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const LIST_COUNT: u32 = 0x005a_e380;
const LIST_DESTRUCT: u32 = 0x0046_ffb0;
const LIST_INSERT_AFTER: u32 = 0x0090_5820;
const LIST_IS_END: u32 = 0x0082_56d0;
const LIST_ITEM_ADDRESS: u32 = 0x0068_15c0;
const LIST_NEXT: u32 = 0x0072_6070;
const LIST_NODE_IS_END: u32 = 0x0082_56d0;
const LIST_NODE_ITEM_ADDRESS: u32 = 0x0068_15c0;
const LIST_NODE_NEXT: u32 = 0x0072_6070;
const LIST_POP_FRONT: u32 = 0x0063_f7b0;
const LIST_PUSH_FRONT: u32 = 0x005a_e3d0;
const LIST_REMOVE_ITEM: u32 = 0x0090_5330;
const LOADED_CELL_CHILD_NODE: u32 = 0x0045_6fc0;
const LOADED_CELL_GET_DATA_X: u32 = 0x0054_4c30;
const LOADED_CELL_GET_DATA_Y: u32 = 0x0054_4c60;
const LOADED_CELL_GET_WORLD_SPACE: u32 = 0x0054_ddd0;
const LOADED_CELL_IS_INTERIOR: u32 = 0x0042_5fd0;
const LOADED_CELL_SET_STATE: u32 = 0x0045_12a0;
const LOADED_FORM_ID: u32 = 0x0084_e3a0;
const LOADED_FORM_TYPE: u32 = 0x0040_1170;
const LOADED_NAV_MESH_ARRAY_COUNT: u32 = 0x0062_0b80;
const LOADED_NODE_CHILD_AT: u32 = 0x0043_b4a0;
const LOADED_NODE_SET_ROTATION: u32 = 0x0043_fa80;
const LOADED_NODE_SET_TRANSLATION: u32 = 0x0044_0460;
const LOADED_REFERENCES: u32 = 0x011c_95c8;
const LOADED_REFERENCES_ADD: u32 = 0x0052_70b0;
const LOADED_REFERENCES_REMOVE: u32 = 0x0052_6f20;
const LOADED_TEST_VTABLE: u32 = 0x7f00_0000;
const LOADER_AFTER_LOAD: u32 = 0x0084_92b0;
const LOADER_FLAG_244_2: u32 = 0x0042_ce10;
const LOADER_SINGLETON: u32 = 0x011d_df38;
const LOADER_STATE_FLAG_61D: u32 = 0x0042_26e0;
const LOADER_STATE_POINTER: u32 = 0x011c_3f2c;
const LOADER_STATE_SINGLETON: u32 = 0x011c_3f2c;
const LOADING_FORM_INFO: u32 = 0x004f_d3c0;
const LOCK_ENTER: u32 = 0x0040_fbf0;
const LOCK_LEAVE: u32 = 0x0040_fba0;
const LOD_FADE_VALUE: u32 = 0x0118_b694;
const LOOKED_UP: u32 = 0x011c_c708;
const LOOKUP_TABLE: u32 = 0x011c_c800;
const LOWEST_FLOAT: u32 = 0x0101_5f5c;
const MAKE_X_ROTATION: u32 = 0x0052_4ac0;
const MAP_CONSTRUCT_FORM_REFERENCE: u32 = 0x0055_8d70;
const MAP_CONSTRUCT_MULTI_BOUND: u32 = 0x0055_8da0;
const MAP_CONSTRUCT_REFERENCE_NODE: u32 = 0x0055_8d40;
const MAP_DESTRUCT_FORM_REFERENCE: u32 = 0x0055_9020;
const MAP_DESTRUCT_MULTI_BOUND: u32 = 0x0055_91d0;
const MAP_DESTRUCT_REFERENCE_NODE: u32 = 0x0055_8f20;
const MAP_FIRST_POSITION: u32 = 0x004b_9ba0;
const MAP_GET_AT: u32 = 0x006c_62d0;
const MAP_GET_NEXT: u32 = 0x0055_9120;
const MAP_REMOVE_AT: u32 = 0x0040_5430;
const MAP_SET_AT: u32 = 0x0084_4700;
const MAP_SET_AT_MULTI_BOUND: u32 = 0x006c_6920;
const MARKER_FORM_FIRST: u32 = 0x011c_a230;
const MARKER_FORM_SECOND: u32 = 0x011c_a238;
const MATRIX_PRODUCT: u32 = 0x0043_f8d0;
const MATRIX_TO_EULER: u32 = 0x00a5_92c0;
const MEMORY_COPY: u32 = 0x0040_1460;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
const MEMORY_MANAGER_GET: u32 = 0x0040_1020;
const MINUS_ONE: u32 = 0x0101_a6b0;
const MODEL_DETACH_STEP: u32 = 0x0054_b800;
const MODEL_DISTANCE: u32 = 0x0099_e040;
const MODEL_DISTANCE_LIMIT: u32 = 0x0102_f168;
const MODEL_LOADER_CANCEL_FOR_CELL: u32 = 0x0044_5670;
const MODEL_LOADER_QUEUE_REFERENCE: u32 = 0x0044_4850;
const MODEL_LOADER_SINGLETON: u32 = 0x011c_3b3c;
const MODEL_PREPARE: u32 = 0x0047_6ab0;
const MODEL_TYPE: u32 = 0x0070_58c0;
const MULTI_BOUND_AABB_CONSTRUCT: u32 = 0x00c3_7ec0;
const MULTI_BOUND_CONSTRUCT: u32 = 0x00c3_5e00;
const MULTI_BOUND_DATA: u32 = 0x11c;
const MULTI_BOUND_DATA_OF_ROOM: u32 = 0x0066_29f0;
const MULTI_BOUND_NODE_CONSTRUCT: u32 = 0x00c4_6970;
const MULTI_BOUND_PRIMITIVE_SLOT: u32 = 0x0043_b230;
const MULTI_BOUND_ROOM: u32 = 0x118;
const MULTI_BOUND_SET_DATA: u32 = 0x0043_9920;
const MULTI_BOUND_SET_PRIMITIVE: u32 = 0x004a_ddc0;
const NAV_MESH_ARRAY_ADD: u32 = 0x0046_9500;
const NAV_MESH_ARRAY_BASE_DESTRUCT: u32 = 0x0042_f830;
const NAV_MESH_ARRAY_CLEAR: u32 = 0x0069_bca0;
const NAV_MESH_ARRAY_CONSTRUCT: u32 = 0x0046_94e0;
const NAV_MESH_ARRAY_COUNT: u32 = 0x0062_0b80;
const NAV_MESH_ARRAY_GET: u32 = 0x0046_4f60;
const NAV_MESH_BY_INDEX: u32 = 0x0046_4f60;
const NAV_MESH_RENDER_ADD: u32 = 0x006a_37a0;
const NAV_MESH_RENDER_REMOVE: u32 = 0x006a_5bb0;
const NAV_MESH_SLOT_RELEASE: u32 = 0x0042_fa40;
const NAV_MESH_SLOT_TEST: u32 = 0x0045_8b50;
const NAV_MESH_VERTEX: u32 = 0x0068_f0a0;
const NAV_POINTER_ASSIGN: u32 = 0x0042_f4c0;
const NAV_POINTER_CONSTRUCT: u32 = 0x0042_fb00;
const NAV_POINTER_COPY: u32 = 0x0042_fa20;
const NAV_POINTER_FROM_RAW: u32 = 0x0046_4fc0;
const NAV_POINTER_GET: u32 = 0x0045_8b50;
const NAV_POINTER_RELEASE: u32 = 0x0042_fa40;
const NI_ARRAY_ADD: u32 = 0x0099_38d0;
const NI_ARRAY_COMPACT: u32 = 0x0060_0bc0;
const NI_ARRAY_CONSTRUCT: u32 = 0x0055_94b0;
const NI_ARRAY_COUNT: u32 = 0x0099_38b0;
const NI_ARRAY_DESTRUCT: u32 = 0x0055_9460;
const NI_ARRAY_ELEMENT_ADDRESS: u32 = 0x0087_7a30;
const NI_ARRAY_SET_AT: u32 = 0x0096_ae90;
const NI_ARRAY_SET_GROW_BY: u32 = 0x0055_9490;
const NI_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const NODE_ALLOCATE: u32 = 0x00aa_13e0;
const NODE_CHILD_AT: u32 = 0x0043_b4a0;
const NODE_CHILD_COUNT: u32 = 0x0043_b480;
const NODE_CONSTRUCT: u32 = 0x00a5_ecb0;
const NODE_GET_CONTROLLER: u32 = 0x00a5_c570;
const NODE_GET_PROPERTY: u32 = 0x00a5_9d30;
const NODE_LOCAL_ROTATION: u32 = 0x006a_9540;
const NODE_LOCAL_TRANSLATION: u32 = 0x0043_c490;
const NODE_POSITION_POINTER: u32 = 0x0045_bb80;
const NODE_SET_FLAG: u32 = 0x0045_0f90;
const NODE_SET_FLAG_BITS: u32 = 0x0043_b370;
const NODE_SET_NAME: u32 = 0x00a5_b950;
const NODE_SET_ROTATION: u32 = 0x0043_fa80;
const NODE_SET_TRANSLATION: u32 = 0x0044_0460;
const NODE_UPDATE: u32 = 0x00a5_9c60;
const NODE_UPDATE_PROPERTIES: u32 = 0x00a5_a040;
const OBJECT_BOUNDS: u32 = u32::from_le_bytes(*b"OBND");
const OBSTACLE_ADD: u32 = 0x006c_0c30;
const OBSTACLE_DOOR_CLOSED: u32 = 0x006c_0f10;
const OBSTACLE_DOOR_REMOVE: u32 = 0x006c_1060;
const OBSTACLE_MANAGER_GET: u32 = 0x006c_0720;
const OBSTACLE_MANAGER_RUN: u32 = 0x006c_1170;
const OBSTACLE_REMOVE: u32 = 0x006c_0c80;
const ONE_THIRD: u32 = 0x0102_f200;
const OPERATOR_NEW: u32 = 0x0040_1000;
const PACK_BLOCK_COORDINATES: u32 = 0x0058_7410;
const PLAYER_HELPER_FORM: u32 = 0x011c_a254;
const PLAYER_OBJECT: u32 = 0x011d_ea3c;
const PORTAL_ALWAYS_RENDER_ADD: u32 = 0x00c5_b1c0;
const PORTAL_ALWAYS_RENDER_COUNT: u32 = 0x00c5_b5d0;
const PORTAL_ALWAYS_RENDER_REMOVE: u32 = 0x00c5_ba50;
const PORTAL_ALWAYS_RENDER_SET: u32 = 0x00c5_b9a0;
const PORTAL_GRAPH_CONSTRUCT: u32 = 0x00c5_a9d0;
const PRIMITIVE: u32 = 0x120;
const PRIMITIVE_PART: u32 = 0x0048_d150;
const PRIMITIVE_SET_ROTATION: u32 = 0x0043_96b0;
const RADIANS_TO_DEGREES: u32 = 0x0102_f248;
const RAY_TEST_NODE: u32 = 0x004b_2780;
const REFERENCE_ADDON_TEST: u32 = 0x0045_23e0;
const REFERENCE_BASE_OBJECT: u32 = 0x007a_f430;
const REFERENCE_CLEAR_MULTI_BOUND: u32 = 0x0056_9990;
const REFERENCE_EMITTANCE_SOURCE: u32 = 0x0056_9580;
const REFERENCE_EXTRA_DATA_LIST: u32 = 0x005d_43c0;
const REFERENCE_FLAG_TEST_A: u32 = 0x0044_0da0;
const REFERENCE_FLAG_TEST_B: u32 = 0x0044_0d80;
const REFERENCE_FLAG_TEST_C: u32 = 0x0056_b250;
const REFERENCE_GET_BASE_FORM: u32 = 0x007a_f430;
const REFERENCE_GET_MULTI_BOUND: u32 = 0x0056_9920;
const REFERENCE_GET_MULTI_BOUND_ROOM: u32 = 0x0056_99b0;
const REFERENCE_GET_ORIENTATION: u32 = 0x0056_fa00;
const REFERENCE_GET_PERSISTS: u32 = 0x0056_53d0;
const REFERENCE_IS_ACTIVATING_CHILDREN: u32 = 0x0056_a250;
const REFERENCE_IS_MARKER_FORM: u32 = 0x0043_9f90;
const REFERENCE_IS_SCRIPTED: u32 = 0x0056_56d0;
const REFERENCE_LINKED_NODE_OWNER: u32 = 0x0056_9ac0;
const REFERENCE_MODEL: u32 = 0x0043_fcd0;
const REFERENCE_PARENT_CELL: u32 = 0x008d_6f30;
const REFERENCE_ROTATION: u32 = 0x0043_0830;
const REFERENCE_SET_PERSISTS: u32 = 0x0056_5480;
const REFERENCE_TEST: u32 = 0x0056_51e0;
const REFERENCE_WORLD_SPACE: u32 = 0x0057_5d70;
const REGION_LIST_RELEASE: u32 = 0x004f_6640;
const REMOVE_ADDON_NODES: u32 = 0x0057_8170;
const REMOVE_CHANGES: u32 = 0x0084_a7c0;
const RENDER_FRAME_OBJECT: u32 = 0x011d_ea0c;
const RENDER_FRAME_STEP: u32 = 0x0086_ff70;
const RENDER_HANDLE: u32 = 0x0045_c670;
const RENDER_SINGLETON: u32 = 0x011d_6e2c;
const ROOM: u32 = 0x110;
const ROTATION_MATRIX_BUILD: u32 = 0x004a_0c90;
const RTTI_LIGHTING_TEMPLATE: u32 = 0x0118_a8d0;
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const SAVE_FORM_BUFFER_GET_FORM: u32 = 0x007a_f430;
const SAVE_GAME_POINTER: u32 = 0x011d_e45c;
const SAVE_LOAD_CELL: u32 = 0x0084_9b10;
const SAVING_FORM_INFO: u32 = 0x004f_d3e0;
const SCALE_FLOAT: u32 = 0x004a_3e90;
const SCENE_ATTACH_EXTERIOR: u32 = 0x0045_5130;
const SCENE_ATTACH_INTERIOR: u32 = 0x0045_4c20;
const SCENE_CELL: u32 = 0x005f_36f0;
const SCENE_HAVOK_SETTING: u32 = 0x0045_3720;
const SCENE_NODE_ATTACH: u32 = 0x00b5_ddf0;
const SCENE_NODE_CHILD: u32 = 0x0045_bc00;
const SCENE_REFRESH: u32 = 0x0045_2e50;
const SCENE_SINGLETON: u32 = 0x011d_ea10;
const SCENE_WORLD_SPACE: u32 = 0x004f_d3e0;
const SCOPE_ENTER: u32 = 0x0040_4eb0;
const SCOPE_GUARD_CONSTRUCT: u32 = 0x0040_4eb0;
const SCOPE_GUARD_DESTRUCT: u32 = 0x0040_4ee0;
const SCOPE_LEAVE: u32 = 0x0040_4ee0;
const SCRATCH: u32 = 0x011c_c600;
const SEEN_BIT_IS_SET: u32 = 0x0087_99c0;
const SEEN_DATA_INDEX: u32 = 0x0087_9da0;
const SETTING_LIMIT_DOUBLE: u32 = 0x0101_6968;
const SETTING_LIMIT_FLOAT: u32 = 0x0101_8bfc;
const SET_PROPERTY_FADE_ALPHA: u32 = 0x00b6_bb30;
const SHADER_APPLY_PROPERTY: u32 = 0x00b5_5480;
const SHADOW_SCENE_VALUE: u32 = 0x00b5_ac60;
const SHAPE: u32 = 0x124;
const SLOT_94_RESULT: u32 = 0xfc;
const SLOT_ANSWERS: u32 = 0x200;
const SLOT_ASSIGN: u32 = 0x0066_b0d0;
const SLOT_CONSTRUCT: u32 = 0x0063_3c90;
const SLOT_GET: u32 = 0x0055_9450;
const SLOT_GET_POINTER: u32 = 0x0055_9450;
const SLOT_RELEASE: u32 = 0x0045_cec0;
const SLOT_ZERO_RESULT: u32 = 0xf4;
const STATE_OBJECT_SINGLETON: u32 = 0x011d_e134;
const STATIC_FLAG: u32 = 0x011c_a08c;
const STATIC_OBJECT: u32 = 0x011c_a088;
const STATIC_POINTER_SLOT: u32 = 0x011c_a0d8;
const STATIC_RELEASE_HELPER: u32 = 0x0062_42f0;
const STATIC_RESET_WORD: u32 = 0x011c_c54c;
const STATIC_SETTINGS_SOURCE: u32 = 0x011f_426c;
const STATIC_SETTING_BUILDER: u32 = 0x0055_4010;
const STATIC_SETTING_GET: u32 = 0x0040_3e20;
const STATIC_SETTING_SET: u32 = 0x004e_d780;
const STATISTICS_HOLDER: u32 = 0x0043_c4b0;
const STATISTICS_SOURCES: [u32; 11] = [
    0x011f_9fc8,
    0x011f_9fcc,
    0x011f_9fd8,
    0x011f_9fdc,
    0x011f_9fe0,
    0x011f_9fe4,
    0x011f_9fd0,
    0x011f_9fd4,
    0x011f_9fe8,
    0x011f_9ff0,
    0x011f_9fec,
];
const STRING_LENGTH: u32 = 0x0044_a670;
const SWAP_EXTERIOR_DATA: u32 = 0x0046_2230;
const SWAP_INTERIOR_DATA: u32 = 0x0052_6790;
const TABLE_ENTRY: u32 = 0x0045_0b80;
const TEMPLATE_CAST: u32 = 0x011c_c70c;
const TERRAIN_HIDE_TREE: u32 = 0x006f_cfa0;
const TERRAIN_SET_FLAG: u32 = 0x0092_9260;
const TERRAIN_UPDATE_TREE: u32 = 0x006f_d010;
const TEST_FLAG_BITS: u32 = 0x0045_6630;
const TEST_VTABLE: u32 = 0x0130_0000;
const TEXTURE_CONSTRUCT: u32 = 0x0048_e270;
const TEXTURE_DESTRUCT: u32 = 0x0048_e2e0;
const TEXT_GET_STRING: u32 = 0x0040_8da0;
const TICK_COUNT: u32 = 0x0045_7fe0;
const TRIANGLE_COUNT: u32 = 0x0044_ddc0;
const TRIANGLE_LIFT: u32 = 0x0102_f1d8;
const UNSET_WATER_HEIGHT_DOUBLE: u32 = 0x0102_31b0;
const UPDATE_DATA_CONSTRUCT: u32 = 0x0043_d410;
const UPDATE_RECORD_CONSTRUCT: u32 = 0x0043_d410;
const UPDATE_TIME: u32 = 0x011c_3c08;
const USE_SAVE_GAME_BLOCKS: u32 = 0x0086_2110;
const VECTOR_ADD_ASSIGN: u32 = 0x0063_c8a0;
const VECTOR_COMPONENT: u32 = 0x0056_0d30;
const VECTOR_SCALE: u32 = 0x0043_9180;
const VISUAL_DEBUGGER_SETTING: u32 = 0x0045_4ae0;
const VISUAL_DEBUGGER_SUPPRESSED: u32 = 0x0045_6c70;
const WATER_CONSTRUCT: u32 = 0x0062_e630;
const WATER_HEIGHT: u32 = u32::from_le_bytes(*b"XCLW");
const WATER_HEIGHT_TOLERANCE: u32 = 0x0101_7d00;
const WATER_LISTENER_GET: u32 = 0x0062_f3d0;
const WATER_NOISE_TEXTURE: u32 = u32::from_le_bytes(*b"XNAM");
const WIDE_SIZE: u32 = 0x400;
const WIDE_VTABLE: u32 = 0x0130_4000;
const WIND_LISTENER_BASE_CONSTRUCT: u32 = 0x00c7_4760;
const WORD_AT_0C: u32 = 0x0084_e3a0;
const WORD_AT_18: u32 = 0x0096_11e0;
const WORD_AT_4: u32 = 0x0072_6070;
const WORLD_BOUND: u32 = 0x0043_d450;
const WORLD_CONSTRUCT: u32 = 0x00c6_9010;
const WORLD_GET_TERRAIN_MANAGER: u32 = 0x0058_6170;
const WORLD_SET_CENTER: u32 = 0x00c6_8750;
const WORLD_SET_FIELD_A: u32 = 0x00c9_3a20;
const WORLD_SET_FIELD_B: u32 = 0x00c9_3860;
const WORLD_SET_GRAVITY_SCALE: u32 = 0x00c6_a620;
const WORLD_SET_GRAVITY_VECTOR: u32 = 0x00c9_3820;
const WORLD_SET_VISUAL_DEBUGGER: u32 = 0x00c6_a640;
const WORLD_SET_VISUAL_DEBUGGER_ENABLED: u32 = 0x0045_4380;
const WORLD_SPACE_CELL_REFERENCES: u32 = 0x0058_7870;
const WORLD_SPACE_GET_CELL: u32 = 0x0058_75a0;
const WORLD_SPACE_RELEASE_CELL: u32 = 0x0058_7760;
const WORLD_SPACE_WATER_HEIGHT: u32 = 0x0045_36e0;
const STATE_CALLS: &[u32] = &[
    WATER_LISTENER_GET,
    WATER_CONSTRUCT,
    BROAD_PHASE_CONSTRUCT,
    COLLISION_WORLD_CONSTRUCT,
    LISTENER_OBJECT_CONSTRUCT,
    LISTENER_CONSTRUCT,
    PORTAL_GRAPH_CONSTRUCT,
    PORTAL_ALWAYS_RENDER_ADD,
    PORTAL_ALWAYS_RENDER_REMOVE,
    PORTAL_ALWAYS_RENDER_SET,
    CREATE_DIRECTORY,
    0x0040_1000,
    0x0040_1020,
    0x0040_1030,
    0x0040_1170,
    0x0040_1280,
    0x0040_13e0,
    0x0040_1500,
    0x0040_1660,
    0x0040_1680,
    0x0040_2d00,
    0x0040_3d30,
    0x0040_3e20,
    0x0040_4eb0,
    0x0040_4ee0,
    0x0040_5430,
    0x0040_6d00,
    0x0040_6d90,
    0x0040_77c0,
    0x0040_8d60,
    0x0040_8da0,
    0x0040_fbe0,
    0x0041_0360,
    0x0041_03b0,
    0x0041_27e0,
    0x0041_2970,
    0x0041_44a0,
    0x0041_6be0,
    0x0041_b8d0,
    0x0041_ba60,
    0x0041_bce0,
    0x0041_c390,
    0x0041_c460,
    0x0041_fbe0,
    0x0042_0ed0,
    0x0042_1850,
    0x0042_1940,
    0x0042_1a70,
    0x0042_26e0,
    0x0042_5fd0,
    0x0042_80f0,
    0x0042_ce10,
    0x0042_f4c0,
    0x0042_fa20,
    0x0042_fa40,
    0x0042_fb00,
    0x0043_0830,
    0x0043_8170,
    0x0043_81b0,
    0x0043_96b0,
    0x0043_9920,
    0x0043_9f90,
    0x0043_b230,
    0x0043_b2b0,
    0x0043_b480,
    0x0043_b4a0,
    0x0043_c490,
    0x0043_c4b0,
    0x0043_d410,
    0x0043_d450,
    0x0043_f8d0,
    0x0043_fa80,
    0x0043_fcd0,
    0x0044_0460,
    0x0044_0d80,
    0x0044_0da0,
    0x0044_4850,
    0x0044_a670,
    0x0044_ddc0,
    0x0045_0b80,
    0x0045_0f90,
    0x0045_0fd0,
    0x0045_12a0,
    0x0045_18e0,
    0x0045_23e0,
    0x0045_2e50,
    0x0045_34f0,
    0x0045_3720,
    0x0045_4380,
    0x0045_43c0,
    0x0045_4ae0,
    0x0045_4c20,
    0x0045_5130,
    0x0045_6630,
    0x0045_6c70,
    0x0045_6fc0,
    0x0045_7fe0,
    0x0045_8b50,
    0x0045_8be0,
    0x0045_bb80,
    0x0045_bc00,
    0x0045_c670,
    0x0045_cec0,
    0x0046_0340,
    0x0046_10d0,
    0x0046_2230,
    0x0046_4f60,
    0x0046_4fc0,
    0x0046_7bb0,
    0x0046_94e0,
    0x0046_9500,
    0x0046_9860,
    0x0046_ffb0,
    0x0047_0470,
    0x0047_1c20,
    0x0047_2660,
    0x0047_26b0,
    0x0047_26f0,
    0x0047_27f0,
    0x0047_2fe0,
    0x0047_3310,
    0x0047_6ab0,
    0x0047_b250,
    0x0047_c850,
    0x0048_3370,
    0x0048_3630,
    0x0048_3710,
    0x0048_39c0,
    0x0048_3d20,
    0x0048_4020,
    0x0048_4150,
    0x0048_4ab0,
    0x0048_4bf0,
    0x0048_4c20,
    0x0048_4c50,
    0x0048_4ce0,
    0x0048_4d00,
    0x0048_4d20,
    0x0048_4d40,
    0x0048_4d60,
    0x0048_4da0,
    0x0048_4e60,
    0x0048_5110,
    0x0048_5270,
    0x0048_55a0,
    0x0048_5680,
    0x0048_56f0,
    0x0048_58f0,
    0x0048_5910,
    0x0048_5990,
    0x0048_5d50,
    0x0048_67a0,
    0x0048_7010,
    0x0048_7050,
    0x0048_9100,
    0x0048_cee0,
    0x0048_d150,
    0x0048_e270,
    0x0048_e2e0,
    0x0049_7280,
    0x004a_3e90,
    0x004a_ddc0,
    0x004b_9ba0,
    0x004e_d780,
    0x004f_6640,
    0x004f_d3c0,
    0x004f_d3e0,
    0x0050_ebf0,
    0x0051_8080,
    0x0052_4cf0,
    0x0052_6f20,
    0x0052_70b0,
    0x0053_40e0,
    0x0053_7b30,
    0x0054_1a30,
    0x0054_1ac0,
    0x0054_1ae0,
    0x0054_1b00,
    0x0054_1c80,
    0x0054_1cd0,
    0x0054_2040,
    0x0054_2d20,
    0x0054_3c30,
    0x0054_41b0,
    0x0054_4210,
    0x0054_4280,
    0x0054_42c0,
    0x0054_45d0,
    0x0054_4600,
    0x0054_4630,
    0x0054_4c30,
    0x0054_4c60,
    0x0054_4ce0,
    0x0054_4f60,
    0x0054_5030,
    0x0054_51d0,
    0x0054_5740,
    0x0054_5960,
    0x0054_5a30,
    0x0054_5b30,
    0x0054_5c10,
    0x0054_5cb0,
    0x0054_5cf0,
    0x0054_67c0,
    0x0054_68b0,
    0x0054_68d0,
    0x0054_68f0,
    0x0054_6910,
    0x0054_6930,
    0x0054_6950,
    0x0054_6a40,
    0x0054_6af0,
    0x0054_6bf0,
    0x0054_6c70,
    0x0054_70a0,
    0x0054_7440,
    0x0054_9580,
    0x0054_97a0,
    0x0054_a050,
    0x0054_aa60,
    0x0054_af40,
    0x0054_b800,
    0x0054_ddd0,
    0x0054_def0,
    0x0055_10b0,
    0x0055_16c0,
    0x0055_2790,
    0x0055_2ba0,
    0x0055_2bb0,
    0x0055_2da0,
    0x0055_2dc0,
    0x0055_32a0,
    0x0055_3300,
    0x0055_33c0,
    0x0055_33f0,
    0x0055_3440,
    0x0055_3480,
    0x0055_34f0,
    0x0055_3520,
    0x0055_4010,
    0x0055_4590,
    0x0055_5bc0,
    0x0055_5be0,
    0x0055_6850,
    0x0055_7470,
    0x0055_74d0,
    0x0055_75d0,
    0x0055_76c0,
    0x0055_7760,
    0x0055_77b0,
    0x0055_7c40,
    0x0055_7da0,
    0x0055_8200,
    0x0055_8220,
    0x0055_8310,
    0x0055_8330,
    0x0055_8430,
    0x0055_85e0,
    0x0055_8600,
    0x0055_8690,
    0x0055_8b40,
    0x0055_8b60,
    0x0055_8d40,
    0x0055_8d70,
    0x0055_8da0,
    0x0055_8f20,
    0x0055_9020,
    0x0055_9120,
    0x0055_91d0,
    0x0055_9450,
    0x0055_9460,
    0x0055_94b0,
    0x0056_0d30,
    0x0056_51e0,
    0x0056_53d0,
    0x0056_5480,
    0x0056_56d0,
    0x0056_b250,
    0x0056_fa00,
    0x0058_6170,
    0x0058_7410,
    0x0058_efd0,
    0x0059_1300,
    0x005b_5e40,
    0x005d_43c0,
    0x005f_36f0,
    0x0062_0b80,
    0x0063_3c90,
    0x0063_f7b0,
    0x0066_29f0,
    0x0066_b0d0,
    0x0068_15c0,
    0x006a_37a0,
    0x006a_5bb0,
    0x006a_9540,
    0x006c_0720,
    0x006c_0c30,
    0x006c_0c80,
    0x006c_0f10,
    0x006c_1060,
    0x006c_1170,
    0x006c_62d0,
    0x006c_6920,
    0x006f_cfa0,
    0x006f_d010,
    0x0070_58c0,
    0x0070_ec90,
    0x0072_6070,
    0x007a_f430,
    0x0082_56d0,
    0x0082_5c00,
    0x0084_4700,
    0x0084_95d0,
    0x0084_9b10,
    0x0084_a7c0,
    0x0084_e3a0,
    0x0085_79b0,
    0x0085_79e0,
    0x0085_f850,
    0x0086_2110,
    0x0086_48e0,
    0x0086_4980,
    0x0086_49a0,
    0x0086_5df0,
    0x0086_5e50,
    0x0086_5e70,
    0x0086_ff70,
    0x0087_27b0,
    0x0087_7a30,
    0x0087_9940,
    0x0087_99c0,
    0x0087_9da0,
    0x0087_a100,
    0x008d_6f30,
    0x008d_f040,
    0x0092_9260,
    0x0096_04f0,
    0x0096_11e0,
    0x0096_a2d0,
    0x0096_ae90,
    0x0099_38b0,
    0x0099_e040,
    0x009d_9f20,
    0x00a5_9c60,
    0x00a5_c570,
    0x00a5_ecb0,
    0x00aa_13e0,
    0x00af_f0b0,
    0x00b0_0260,
    0x00b5_ac60,
    0x00b5_ddf0,
    0x00c4_6970,
    0x00c5_b5d0,
    0x00c6_a620,
    0x00c9_9ff0,
    0x00ec_43fb,
    0x00ec_4835,
    0x00ec_6130,
];

struct Script {
    queue: VecDeque<(u32, Vec<u8>)>,
    current: Vec<u8>,
}
#[derive(Default)]
struct WorldTrace {
    allocations: Vec<(u32, u32)>,

    gravity: Vec<f32>,

    scale: f32,
    cinfo: u32,
}
#[derive(Default)]
struct WorldSeen {
    cinfo: u32,
    gravity: Vec<f32>,
    scale_args: Vec<f32>,
    constructor: Vec<u32>,
    extent: Vec<f32>,
    limit: Vec<f32>,
    scale_one: f32,
    centre: Vec<f32>,
}
struct Cells {
    seen: Rc<RefCell<std::collections::HashMap<u32, u32>>>,
    flagged: Rc<RefCell<std::collections::HashSet<u32>>>,
}
type DataLog = Rc<RefCell<Vec<(u32, Vec<u8>)>>>;
type BitQueries = Rc<RefCell<Vec<(u32, u32, u32)>>>;
type BitSet = Rc<RefCell<std::collections::HashSet<(u32, u32, u32)>>>;
type Reports = Rc<RefCell<Vec<(Vec<u32>, u32)>>>;
fn actor_slot(slot: u32) -> u32 {
    0x7300_0000 + slot
}

fn answer(e: &mut Engine, object: Ptr, slot: u32, value: u32) {
    e.mem.set_u32(object.addr() + SLOT_ANSWERS + slot, value);
}

fn array_doubles(e: &mut Engine) {
    quiet(
        e,
        &[LOCK_ENTER, LOCK_LEAVE, FORM_SAVE_TO_FILE, NI_ARRAY_DESTRUCT],
    );
    e.register_double(NI_ARRAY_CONSTRUCT, |e, a| {
        e.mem.write(a[0], &[0; 0x10]);
        a[0].into_ret()
    });
    e.register_double(NI_ARRAY_SET_SIZE, |e, a| {
        let base = e.mem.alloc(4 * a[1]);
        e.mem.set_u32(a[0] + 4, base);
        e.mem.set_u16(a[0] + 8, a[1] as u16);
        Ret::default()
    });
    e.register_double(NI_ARRAY_SET_GROW_BY, |e, a| {
        e.mem.set_u16(a[0] + 0xe, a[1] as u16);
        Ret::default()
    });
    e.register_double(NI_ARRAY_ADD, |e, a| {
        let size = e.mem.u16(a[0] + 0xa);
        let base = e.mem.u32(a[0] + 4);
        let value = e.mem.u32(a[1]);
        e.mem.set_u32(base + 4 * size as u32, value);
        e.mem.set_u16(a[0] + 0xa, size + 1);
        e.mem.set_u16(a[0] + 0xc, e.mem.u16(a[0] + 0xc) + 1);
        (size as u32).into_ret()
    });
    quiet(e, &[NI_ARRAY_COMPACT]);
    e.register_double(NI_ARRAY_COUNT, |e, a| {
        (e.mem.u16(a[0] + 0xc) as u32).into_ret()
    });
    e.register_double(NI_ARRAY_ELEMENT_ADDRESS, |e, a| {
        (e.mem.u32(a[0] + 4) + 4 * a[1]).into_ret()
    });
    e.register_double(NI_ARRAY_SET_AT, |e, a| {
        let value = e.mem.u32(a[2]);
        e.mem.set_u32(e.mem.u32(a[0] + 4) + 4 * a[1], value);
        Ret::default()
    });
}

fn attach_setup(e: &mut Engine) -> (Ptr<TESObjectCELL>, u32, u32, u32) {
    guard_doubles(e);
    let cell = e.new_object::<TESObjectCELL>();
    e.set(cell, TESObjectCELL::bCellDetached, true);
    let parent = loaded_object(e, 0x40);
    let world = loaded_object(e, 0x40);
    let render = e.mem.alloc(0x300);
    e.set_global(RENDER_SINGLETON, render);
    loaded_quiet(
        e,
        &[
            LOADED_CELL_SET_STATE,
            CELL_SET_LIGHTS_ATTACHED,
            CELL_SET_ADDON_NODES_ATTACHED,
            CELL_SET_ATTACHED_FLAG,
            NAV_MESH_RENDER_ADD,
            CELL_AFTER_ATTACH_A,
            CELL_AFTER_ATTACH_B,
            OBSTACLE_MANAGER_RUN,
            SCENE_NODE_ATTACH,
            PORTAL_ALWAYS_RENDER_ADD,
            PORTAL_ALWAYS_RENDER_SET,
            WORLD_SET_VISUAL_DEBUGGER_ENABLED,
            WORLD_SET_VISUAL_DEBUGGER,
            loaded_fake(0xdc),
        ],
    );
    loaded_returns(e, CELL_LOAD_3D, 0xa3d);
    loaded_returns(e, CELL_HAVOK_WORLD, world);
    loaded_returns(e, LOADED_CELL_IS_INTERIOR, 1);
    loaded_returns(e, VISUAL_DEBUGGER_SUPPRESSED, 0);
    loaded_returns(e, VISUAL_DEBUGGER_SETTING, 1);
    loaded_returns(e, OBSTACLE_MANAGER_GET, 0x0b57);
    loaded_returns(e, CELL_OPTIONS, 0x0905);
    loaded_returns(e, TABLE_ENTRY, 0x7ab1);
    loaded_returns(e, PORTAL_ALWAYS_RENDER_COUNT, 0);
    loaded_returns(e, CELL_NODE_A, 0xa);
    loaded_returns(e, CELL_NODE_B, 0xb);
    loaded_returns(e, CELL_NODE_C, 0xc);
    loaded_returns(e, CELL_NODE_D, 0xd);
    loaded_returns(e, SCENE_NODE_CHILD, 0x5c);
    loaded_returns(e, CELL_PORTAL_GRAPH, 0x96);
    let child = loaded_object(e, 0x40);
    loaded_returns(e, LOADED_CELL_CHILD_NODE, child);
    (cell, parent, render, child)
}

fn buffer_flag_doubles(e: &mut Engine, flags: u32, other_flags: u32) -> u32 {
    let buffer = e.mem.alloc(0x40);
    e.mem.set_u32(buffer + 0x17, flags);
    e.mem.set_u32(buffer + 0x2c, other_flags);
    e.register_double(BUFFER_FLAGS_GET, |e, a| {
        let word = e.mem.u32(a[0] + 0x17);
        e.mem.set_u32(a[1], word);
        a[1].into_ret()
    });
    e.register_double(BUFFER_FLAGS_GET_OTHER, |e, a| {
        let word = e.mem.u32(a[0] + 0x2c);
        e.mem.set_u32(a[1], word);
        a[1].into_ret()
    });
    e.register_double(FLAGS_TEST, |e, a| {
        u32::from(e.mem.u32(a[0]) & a[1] != 0).into_ret()
    });
    buffer
}

fn calls(e: &Engine) -> Vec<(u32, Vec<u32>)> {
    e.call_log.clone().unwrap().into_iter().skip(1).collect()
}

fn calls_to(log: &[(u32, Vec<u32>)], address: u32) -> Vec<Vec<u32>> {
    log.iter()
        .filter(|(a, _)| *a == address)
        .map(|(_, args)| args.clone())
        .collect()
}

fn capture_reports(e: &mut Engine, callback: u32) -> Reports {
    let seen = Rc::new(RefCell::new(vec![]));
    let store = seen.clone();
    e.register_double(callback, move |e, a| {
        let words = (0..19).map(|index| e.mem.u32(a[0] + 4 * index)).collect();
        store.borrow_mut().push((words, a[1]));
        Ret::default()
    });
    seen
}

fn capture_translations(e: &mut Engine) -> Rc<RefCell<Vec<Vec<f32>>>> {
    let seen = Rc::new(RefCell::new(vec![]));
    let store = seen.clone();
    e.register_double(LOADED_NODE_SET_TRANSLATION, move |e, a| {
        store.borrow_mut().push(floats(e, a[1], 3));
        Ret::default()
    });
    seen
}

fn cell(e: &mut Engine, interior: bool) -> Ptr<TESObjectCELL> {
    let cell = object(e);
    e.mem.set_u8(cell.addr() + 0x24, interior as u8);
    cell.cast()
}

fn cell_interior_with(e: &mut Engine, items: &[Ptr]) -> Ptr<TESObjectCELL> {
    let interior = cell(e, true);
    set_references(e, interior, items);
    interior
}

fn cell_with(e: &mut Engine, interior: bool, items: &[Ptr]) -> Ptr<TESObjectCELL> {
    let cell = cell(e, interior);
    set_references(e, cell, items);
    cell
}

fn centre_setup(e: &mut Engine) -> (u32, u32) {
    let vertices = e.mem.alloc(36);
    put_floats(e, vertices, &[0.0, 0.0, 0.0, 3.0, 0.0, 0.0, 0.0, 6.0, 9.0]);
    let records = e.mem.alloc(32);

    for (index, vertex) in [(0u32, 1u16), (1, 2), (2, 0), (8, 0), (9, 0), (10, 1)] {
        e.mem.set_u16(records + 2 * index, vertex);
    }
    let mesh = e.mem.alloc(0x100);
    e.mem.set_u32(mesh + 0x3c, records);
    e.register_double(NAV_MESH_VERTEX, move |_, a| {
        (vertices + 12 * a[1]).into_ret()
    });
    e.register_double(VECTOR_ADD_ASSIGN, |e, a| {
        for index in 0..3 {
            let sum = e.mem.f32(a[0] + 4 * index) + e.mem.f32(a[1] + 4 * index);
            e.mem.set_f32(a[0] + 4 * index, sum);
        }
        Ret::default()
    });
    e.register_double(VECTOR_SCALE, |e, a| {
        for index in 0..3 {
            let scaled = e.mem.f32(a[0] + 4 * index) * f32::from_bits(a[1]);
            e.mem.set_f32(a[0] + 4 * index, scaled);
        }
        Ret::default()
    });
    e.set_global(ONE_THIRD, 0.5f32);
    (mesh, records)
}

fn component_double(e: &mut Engine) {
    e.register_double(VECTOR_COMPONENT, |_, a| (a[0] + 4 * a[1]).into_ret());
}

fn copy_pair(e: &mut Engine, interior: bool) -> (Ptr<TESObjectCELL>, Ptr<TESObjectCELL>) {
    engine(e);
    quiet(
        e,
        &[
            FORM_COPY_ALL_COMPONENTS,
            EXTRA_LIST_COPY_LIST,
            CELL_CREATE_CELL_DATA,
        ],
    );
    let size = if interior { 0x2c } else { 0xc };
    let source = cell(e, interior);
    let this = cell(e, interior);
    for (c, fill) in [(source, 0xa5u8), (this, 0x11)] {
        let data = e.mem.alloc(size);
        e.mem.write(data, &vec![fill; size as usize]);
        e.mem.set_u32(c.addr() + 0x48, data);
    }
    e.mem.set_u8(source.addr() + 0x24, 0x80 | interior as u8);
    e.mem.set_f32(source.addr() + 0x50, 42.5);
    e.mem.set_u32(source.addr() + 0xd8, 0x7000);
    e.mem.set_u32(source.addr() + 0xdc, 0x33);

    for (c, table) in [(source, 0x0132_0000u32), (this, 0x0132_0100)] {
        e.put_vtable(table, &[0, 0, fake(0x1002), fake(0x1003)]);
        e.mem.set_u32(c.addr() + 0x58, table);
    }
    quiet(e, &[fake(0x1002)]);
    e.register_double(fake(0x1003), |e, _| e.mem.u32(SCRATCH + 0x40).into_ret());
    (this, source)
}

fn data_recorder(e: &mut Engine, address: u32) -> DataLog {
    let log = Rc::new(RefCell::new(vec![]));
    let recorder = log.clone();
    e.register_double(address, move |e, a| {
        recorder
            .borrow_mut()
            .push((a[2], e.mem.bytes(a[1], a[2].min(8))));
        Ret::default()
    });
    log
}

fn destructor_engine(e: &mut Engine) -> Ptr<TESObjectCELL> {
    engine(e);
    quiet(
        e,
        &[
            CELL_CLEAR_STATE,
            CELL_RELEASE_STATE,
            REGION_LIST_RELEASE,
            WORLD_SPACE_RELEASE_CELL,
            CELL_CLEAR_REFERENCES,
            CELL_ERASE,
            EXTRA_LIST_REMOVE_NON_PERSISTENT,
            LIST_DESTRUCT,
            TEXTURE_DESTRUCT,
            EXTRA_LIST_DESTRUCT,
            CELL_FULL_NAME_DESTRUCT,
            FORM_DESTRUCT,
            NAV_MESH_ARRAY_CLEAR,
            NAV_MESH_ARRAY_BASE_DESTRUCT,
        ],
    );
    let cell = cell(e, false);
    let land = object(e);
    let nav_meshes = e.mem.alloc(0x10);
    let region = object(e);
    let world = object(e);
    e.set(cell, TESObjectCELL::pCellLand, land);
    e.set(cell, TESObjectCELL::pNavMeshes, Ptr::new(nav_meshes));
    e.set(cell, TESObjectCELL::pWorldSpace, world);
    let data = e.mem.alloc(0xc);
    e.set(cell, TESObjectCELL::pCellData, Ptr::new(data));

    e.mem.set_u32(SCRATCH, region.addr());
    e.register_double(EXTRA_LIST_GET_REGION_LIST, |e, _| {
        e.mem.u32(SCRATCH).into_ret()
    });

    let loader = e.mem.alloc(0x700);
    e.set_global(LOADER_STATE_POINTER, loader);
    e.register_double(LOADER_STATE_FLAG_61D, |e, a| {
        (e.mem.u8(a[0] + 0x61d) as u32).into_ret()
    });
    cell
}

fn detach_setup(e: &mut Engine, state: u32) -> Ptr<TESObjectCELL> {
    guard_doubles(e);
    let cell = e.new_object::<TESObjectCELL>();
    let render = e.mem.alloc(0x300);
    e.set_global(RENDER_SINGLETON, render);
    e.set_global(SCENE_SINGLETON, 0x5c00u32);
    e.set_global(LOADER_SINGLETON, 0x1d00u32);
    e.set_global(LOADER_STATE_SINGLETON, 0x1500u32);
    e.set_global(MODEL_LOADER_SINGLETON, 0x3d00u32);
    let state_object = e.mem.alloc(0x40);
    e.set_global(STATE_OBJECT_SINGLETON, state_object);
    loaded_quiet(
        e,
        &[
            CELL_LOCK_ENTER,
            CELL_LOCK_LEAVE,
            LOADED_CELL_SET_STATE,
            CELL_BEFORE_DETACH,
            MODEL_LOADER_CANCEL_FOR_CELL,
            SCENE_REFRESH,
            CELL_SET_LIGHTS_ATTACHED,
            SCENE_ATTACH_EXTERIOR,
            SCENE_ATTACH_INTERIOR,
            CELL_SET_ADDON_NODES_ATTACHED,
            CELL_DETACH_STEP_A,
            CELL_DETACH_STEP_B,
            CELL_SET_TERRAIN_UPDATE,
            CELL_CLEAR_LOADED_STATE,
            CELL_SET_ATTACHED_FLAG,
            NAV_MESH_RENDER_REMOVE,
            REMOVE_CHANGES,
            PORTAL_ALWAYS_RENDER_REMOVE,
            loaded_fake(0xe8),
        ],
    );
    loaded_returns(e, CELL_GET_STATE, state);
    loaded_returns(e, LOADED_CELL_IS_INTERIOR, 0);
    loaded_returns(e, CELL_LOAD_3D, 0x3d);
    let parent = loaded_object(e, 0x40);

    let cell_address = cell.addr();
    e.register_double(WORD_AT_0C, move |_, a| {
        if a[0] == cell_address { 0xf0f0 } else { parent }.into_ret()
    });
    loaded_returns(e, FORM_HAS_CHANGES, 1);
    loaded_returns(e, CELL_OPTIONS, 0x0905);
    loaded_returns(e, CELL_NODE_B, 0xb);
    loaded_returns(e, CELL_NODE_C, 0xc);
    loaded_returns(e, CELL_NODE_D, 0xd);
    loaded_returns(e, LOADED_CELL_CHILD_NODE, 0x2c);
    cell
}

fn duplicate_engine(e: &mut Engine) {
    engine(e);
    quiet(
        e,
        &[
            LOCK_ENTER,
            LOCK_LEAVE,
            CELL_SET_LAND,
            LAND_SET_CELL,
            CELL_ADD_REFERENCE,
            REFERENCE_SET_PERSISTS,
            NAV_POINTER_CONSTRUCT,
            NAV_POINTER_RELEASE,
            NAV_MESH_ARRAY_ADD,
            LIST_CLEAR,
            LIST_DESTRUCT,
        ],
    );
    e.register_double(FORM_DUPLICATE, |e, a| {
        e.mem.u32(a[0] + DUPLICATE).into_ret()
    });
    e.register_double(NAV_MESH_ARRAY_CONSTRUCT, |_, a| a[0].into_ret());
    e.register_double(CELL_SET_NAV_MESHES, |e, a| {
        e.mem.set_u32(a[0] + 0x64, a[1]);
        Ret::default()
    });
    e.register_double(NAV_MESH_ARRAY_COUNT, |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register_double(NAV_MESH_ARRAY_GET, |e, a| {
        let mesh = e.mem.u32(a[0] + 0x10 + 4 * a[2]);
        e.mem.set_u32(a[1], mesh);
        a[1].into_ret()
    });
    e.register_double(NAV_POINTER_FROM_RAW, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    e.register_double(NAV_POINTER_ASSIGN, |e, a| {
        let value = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], value);
        a[0].into_ret()
    });
    e.register_double(NAV_POINTER_COPY, |e, a| {
        let value = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], value);
        a[0].into_ret()
    });
    e.register_double(LIST_CONSTRUCT, |e, a| {
        e.mem.write(a[0], &[0; 8]);
        a[0].into_ret()
    });

    e.register_double(LIST_PUSH_FRONT, |e, a| {
        let value = e.mem.u32(a[1]);
        let mut node = a[0];
        if e.mem.u32(node) != 0 {
            while e.mem.u32(node + 4) != 0 {
                node = e.mem.u32(node + 4);
            }
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
        e.mem.set_u32(node, value);
        Ret::default()
    });
}

fn engine(e: &mut Engine) {
    start_log(e);
    for page in [
        0x0101_6000,
        0x0101_8000,
        0x0101_a000,
        0x0118_7000,
        0x011c_3000,
        0x011c_a000,
        0x011c_c000,
        0x011d_d000,
        0x011d_e000,
        0x011f_4000,
    ] {
        e.map(page, 0x1000);
    }
    let slots: Vec<u32> = (0..=0x134 / 4).map(|i| fake(4 * i)).collect();
    e.put_vtable(TEST_VTABLE, &slots);

    quiet(
        e,
        &[
            fake(0x10),
            fake(0x20),
            fake(0x2c),
            fake(0x48),
            fake(0x88),
            fake(0xc8),
            fake(0xe0),
            fake(0x134),
        ],
    );
    e.register_double(fake(0x3c), |e, a| {
        u32::from(e.mem.u32(a[0] + KEY) < e.mem.u32(a[1] + KEY)).into_ret()
    });
    e.register_double(fake(0x40), |e, a| e.mem.u32(a[0] + DUPLICATE).into_ret());
    e.register_double(fake(0), |e, a| {
        e.mem.u32(a[0] + SLOT_ZERO_RESULT).into_ret()
    });
    e.register_double(fake(0x94), |e, a| {
        e.mem.u32(a[0] + SLOT_94_RESULT).into_ret()
    });
    e.register_double(fake(0x110), |e, a| e.mem.u32(a[0] + BELONGS).into_ret());
    e.register_double(fake(0x130), |e, a| {
        e.mem.u32(a[0] + EDITOR_ID_WORD).into_ret()
    });

    e.register_double(FORM_TYPE, |e, a| (e.mem.u8(a[0] + 4) as u32).into_ret());
    e.register_double(FORM_ID, |e, a| e.mem.u32(a[0] + 0xc).into_ret());
    e.register_double(FORM_FLAGS, |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register_double(FORM_FLAG_4000, |e, a| {
        u32::from(e.mem.u32(a[0] + 8) & 0x4000 != 0).into_ret()
    });
    e.register_double(FORM_FLAG_20, |e, a| {
        u32::from(e.mem.u32(a[0] + 8) & 0x20 != 0).into_ret()
    });
    e.register_double(FORM_FLAG_2, |e, a| {
        u32::from(e.mem.u32(a[0] + 8) & 0x2 != 0).into_ret()
    });
    e.register_double(FORM_FLAG_8, |e, a| {
        u32::from(e.mem.u32(a[0] + 8) & 0x8 != 0).into_ret()
    });
    e.register_double(CELL_IS_INTERIOR, |e, a| {
        u32::from(e.mem.u8(a[0] + 0x24) & 1 != 0).into_ret()
    });
    e.register_double(CELL_PERSISTENT_FLAG, |e, a| {
        u32::from(e.mem.u32(a[0] + 8) & 0x400 != 0).into_ret()
    });
    e.register_double(CELL_GET_WORLD_SPACE, |e, a| {
        if e.mem.u8(a[0] + 0x24) & 1 != 0 {
            0u32.into_ret()
        } else {
            e.mem.u32(a[0] + 0xc0).into_ret()
        }
    });
    e.register_double(CELL_EXTERIOR_DATA, |e, a| {
        if e.mem.u8(a[0] + 0x24) & 1 != 0 {
            0u32.into_ret()
        } else {
            e.mem.u32(a[0] + 0x48).into_ret()
        }
    });
    e.register_double(CELL_INTERIOR_DATA, |e, a| {
        if e.mem.u8(a[0] + 0x24) & 1 != 0 {
            e.mem.u32(a[0] + 0x48).into_ret()
        } else {
            0u32.into_ret()
        }
    });
    e.register_double(CELL_GET_DATA_X, |e, a| {
        let data = e.mem.u32(a[0] + 0x48);
        if data == 0 {
            0u32.into_ret()
        } else {
            e.mem.u32(data).into_ret()
        }
    });
    e.register_double(CELL_GET_DATA_Y, |e, a| {
        let data = e.mem.u32(a[0] + 0x48);
        if data == 0 {
            0u32.into_ret()
        } else {
            e.mem.u32(data + 4).into_ret()
        }
    });
    e.register_double(CELL_GET_LIGHTING_TEMPLATE, |e, a| {
        e.mem.u32(a[0] + 0xd8).into_ret()
    });
    e.register_double(CELL_SET_LIGHTING_TEMPLATE, |e, a| {
        e.mem.set_u32(a[0] + 0xd8, a[1]);
        Ret::default()
    });
    e.register_double(CELL_GET_INHERITANCE_FLAGS, |e, a| {
        e.mem.u32(a[0] + 0xdc).into_ret()
    });
    e.register_double(CELL_EXTRA_DATA_LIST, |_, a| (a[0] + 0x28).into_ret());
    e.register_double(CELL_SET_CELL_FLAGS, |e, a| {
        e.mem.set_u8(a[0] + 0x24, a[1] as u8);
        Ret::default()
    });
    e.register_double(SLOT_GET, |e, a| e.mem.u32(a[0]).into_ret());
    for store in [SLOT_ASSIGN, SLOT_CONSTRUCT] {
        e.register_double(store, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            a[0].into_ret()
        });
    }
    e.register_double(SLOT_RELEASE, |_, _| Ret::default());
    e.register_double(ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(DEALLOCATE, |e, a| {
        e.mem.free(a[0]);
        Ret::default()
    });
    e.register_double(MEMORY_COPY, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        a[0].into_ret()
    });
    e.register_double(CRT_MEMCMP, |e, a| {
        let (x, y) = (e.mem.bytes(a[0], a[2]), e.mem.bytes(a[1], a[2]));
        (x.cmp(&y) as i32).into_ret()
    });
    e.register_double(CRT_STRLEN, |e, a| {
        (e.mem.cstr(a[0]).len() as u32).into_ret()
    });
    e.register_double(RT_DYNAMIC_CAST, |_, a| a[0].into_ret());

    e.register_double(CELL_REFERENCE_LIST, |_, a| (a[0] + 0xac).into_ret());
    e.register_double(LIST_IS_END, |e, a| {
        u32::from(e.mem.u32(a[0]) == 0 && e.mem.u32(a[0] + 4) == 0).into_ret()
    });
    e.register_double(LIST_ITEM_ADDRESS, |_, a| a[0].into_ret());
    e.register_double(LIST_NEXT, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(CELL_PERSISTENT_FLAG, |e, a| {
        u32::from(e.mem.u32(a[0] + 8) & 0x400 != 0).into_ret()
    });
    e.register_double(REFERENCE_GET_PERSISTS, |e, a| {
        u32::from(e.mem.u32(a[0] + 8) & 0x800 != 0).into_ret()
    });
    e.register_double(FORM_GET_FILE, |e, a| {
        if a[1] == 0xffff_ffff {
            e.mem.u32(a[0] + 0x80).into_ret()
        } else {
            e.mem.u32(a[0] + 0x84).into_ret()
        }
    });
    e.register_double(FILE_IS_MASTER, |e, a| {
        u32::from(e.mem.u8(a[0] + 0x10) != 0).into_ret()
    });
    e.register_double(PACK_BLOCK_COORDINATES, |_, a| {
        ((a[0] as i16 as i32 as u32) << 16 | (a[1] & 0xffff)).into_ret()
    });
    e.set_global(GROUP_TAG, 0x5055_5247u32);
}

fn exterior_cells(e: &mut Engine, coordinates: &[(i32, i32)]) -> (Cells, Vec<u32>) {
    let cells: Vec<u32> = coordinates.iter().map(|_| e.mem.alloc(0x10)).collect();
    let by_coordinates: std::collections::HashMap<(i32, i32), u32> = coordinates
        .iter()
        .copied()
        .zip(cells.iter().copied())
        .collect();
    let asked = Rc::new(RefCell::new(vec![]));
    let recorder = asked.clone();
    e.register_double(WORLD_SPACE_GET_CELL, move |_, a| {
        assert_eq!(a[0], 0x7777);
        recorder.borrow_mut().push((a[1], a[2]));
        by_coordinates
            .get(&(a[1] as i32, a[2] as i32))
            .copied()
            .unwrap_or(0)
            .into_ret()
    });
    let seen: Rc<RefCell<std::collections::HashMap<u32, u32>>> = Default::default();
    let lookup = seen.clone();
    e.register_double(CELL_SEEN_DATA, move |_, a| {
        lookup.borrow().get(&a[0]).copied().unwrap_or(0).into_ret()
    });
    let flagged: Rc<RefCell<std::collections::HashSet<u32>>> = Default::default();
    let lookup = flagged.clone();
    e.register_double(CELL_SEEN_FLAG, move |_, a| {
        u32::from(lookup.borrow().contains(&a[0])).into_ret()
    });
    (Cells { seen, flagged }, cells)
}

fn exterior_position(e: &mut Engine) -> u32 {
    let position = e.mem.alloc(12);
    put_floats(
        e,
        position,
        &[2.0 * 4096.0 + 100.0, 3.0 * 4096.0 + 7.0, 0.0],
    );
    position
}

fn exterior_world_setup(e: &mut Engine) -> Rc<RefCell<WorldSeen>> {
    let seen = Rc::new(RefCell::new(WorldSeen::default()));
    guard_doubles(e);
    component_double(e);
    loaded_quiet(
        e,
        &[
            CINFO_CONSTRUCT,
            CINFO_SET_BROAD_PHASE_SIZE,
            EMPTY_FUNCTION,
            WIND_LISTENER_BASE_CONSTRUCT,
            WORLD_SET_GRAVITY_VECTOR,
            WORLD_SET_FIELD_A,
            WORLD_SET_FIELD_B,
            HOLDER_FIELD_70_ADD,
            WORLD_SET_GRAVITY_SCALE,
            LISTENER_REGISTER,
            WORLD_SET_VISUAL_DEBUGGER_ENABLED,
            WORLD_SET_VISUAL_DEBUGGER,
            CINFO_MEMBER_DESTRUCT,
            CINFO_BASE_DESTRUCT,
            loaded_fake(0xc4),
            LIST_NODE_ITEM_ADDRESS,
        ],
    );
    e.register_double(MEMORY_MANAGER_GET, |_, _| 0x1111u32.into_ret());
    e.register_double(MEMORY_MANAGER_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register_double(OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    for address in [
        BROAD_PHASE_CONSTRUCT,
        FILTER_CONSTRUCT,
        LISTENER_OBJECT_CONSTRUCT,
        LISTENER_CONSTRUCT,
    ] {
        e.register_double(address, |_, a| a[0].into_ret());
    }
    loaded_returns(e, HOLDER_GET_WORLD, 0x5000);
    loaded_returns(e, WATER_LISTENER_GET, 0xaa00);
    loaded_returns(e, SCENE_HAVOK_SETTING, 0x77);
    loaded_returns(e, VISUAL_DEBUGGER_SUPPRESSED, 1);
    e.register_double(SCALE_FLOAT, |_, a| (f32::from_bits(a[0]) * 2.0).into_ret());
    let recorder = seen.clone();
    e.register_double(CINFO_SET_GRAVITY, move |e, a| {
        recorder.borrow_mut().gravity = floats(e, a[1], 4);
        Ret::default()
    });
    let recorder = seen.clone();
    e.register_double(EXTERIOR_WORLD_CONSTRUCT, move |e, a| {
        let mut seen = recorder.borrow_mut();
        seen.constructor = a.to_vec();
        seen.cinfo = a[1];
        seen.extent = floats(e, a[2], 3);
        seen.limit = floats(e, a[3], 3);
        seen.scale_one = e.mem.f32(a[1] + 0x54);
        e.mem.set_u32(a[0], LOADED_TEST_VTABLE);
        a[0].into_ret()
    });
    let recorder = seen.clone();
    e.register_double(WORLD_SET_CENTER, move |e, a| {
        recorder.borrow_mut().centre = floats(e, a[1], 3);
        Ret::default()
    });
    let recorder = seen.clone();
    e.register_double(SCALE_FLOAT, move |_, a| {
        let value = f32::from_bits(a[0]);
        recorder.borrow_mut().scale_args.push(value);
        (value * 2.0).into_ret()
    });
    e.set_global(GRAVITY_Z, -9.5f32);
    e.set_global(EXTERIOR_BROAD_PHASE_SIZE, 100.0f32);
    e.set_global(EXTERIOR_WORLD_EXTENT, 10.0f32);
    e.set_global(EXTERIOR_WORLD_LIMIT, 3.0f32);
    seen
}

fn failure_setup(e: &mut Engine, interior: bool, name: &[u8]) -> (u32, u32, u32) {
    e.register_double(LOADED_CELL_IS_INTERIOR, |e, a| {
        e.mem.u8(a[0] + 0x30).into_ret()
    });
    e.register_double(LOADED_CELL_GET_WORLD_SPACE, |e, a| {
        e.mem.u32(a[0] + 0x34).into_ret()
    });
    e.register_double(CELL_NAME_POINTER, |e, a| e.mem.u32(a[0] + 0x38).into_ret());
    e.register_double(LOADED_CELL_GET_DATA_X, |e, a| {
        e.mem.u32(a[0] + 0x40).into_ret()
    });
    e.register_double(LOADED_CELL_GET_DATA_Y, |e, a| {
        e.mem.u32(a[0] + 0x44).into_ret()
    });
    e.register_double(LOADED_FORM_ID, |e, a| e.mem.u32(a[0] + 0x0c).into_ret());
    e.register_double(loaded_fake(0x130), |e, a| e.mem.u32(a[0] + 0x3c).into_ret());
    e.register_double(FORMAT_TEXT, |e, a| {
        e.mem.set_cstr(a[0], b"0123456789");
        Ret::default()
    });
    e.register_double(STRING_LENGTH, |e, a| {
        (e.mem.cstr(a[0]).len() as u32).into_ret()
    });
    e.register_double(OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(FILE_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], LOADED_TEST_VTABLE);
        a[0].into_ret()
    });
    e.register_double(MATRIX_TO_EULER, |e, a| {
        e.mem.set_f32(a[1], 0.5);
        e.mem.set_f32(a[2], 1.0);
        e.mem.set_f32(a[3], 2.0);
        Ret::default()
    });
    loaded_quiet(
        e,
        &[
            CREATE_DIRECTORY,
            DELETE_FILE,
            loaded_fake(0x20),
            loaded_fake(0x14),
            loaded_fake(0x48),
            loaded_fake(0),
        ],
    );
    e.set_global(RADIANS_TO_DEGREES, 2.0f64);
    e.set_global(FILE_SEEK_ORIGIN, 0x42u32);
    let text = e.mem.alloc(0x40);
    e.mem.set_cstr(text, name);
    let world = loaded_object(e, 0x40);
    e.mem.set_u32(world + 0x3c, text);
    let cell = loaded_object(e, 0x80);
    e.mem.set_u8(cell + 0x30, u8::from(interior));
    e.mem.set_u32(cell + 0x34, world);
    e.mem.set_u32(cell + 0x38, text);
    e.mem.set_u32(cell + 0x3c, text);
    e.mem.set_u32(cell + 0x40, 7);
    e.mem.set_u32(cell + 0x44, 9);
    e.mem.set_u32(cell + 0x0c, 0xabcd);
    let record = e.mem.alloc(0x80);
    for (index, count) in [11u32, 12, 13, 14, 15].iter().enumerate() {
        e.mem.set_u32(record + 4 * index as u32, *count);
    }
    e.mem.set_u32(record + 0x18, cell);
    put_floats(e, record + 0x1c, &[1.0, 2.0, 3.0]);
    (record, cell, world)
}

fn fake(slot: u32) -> u32 {
    0x7000_0000 + slot
}

fn fill_list(e: &mut Engine, head: u32, items: &[Ptr]) {
    let mut node = head;
    for (i, item) in items.iter().enumerate() {
        e.mem.set_u32(node, item.addr());
        if i + 1 < items.len() {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
}

fn floats(e: &Engine, at: u32, count: u32) -> Vec<f32> {
    (0..count).map(|index| e.mem.f32(at + 4 * index)).collect()
}

fn guard_doubles(e: &mut Engine) {
    loaded_quiet(e, &[SCOPE_GUARD_CONSTRUCT, SCOPE_GUARD_DESTRUCT]);
}

fn header(e: &mut Engine, group_type: u32, label: u32) -> Ptr {
    let header = e.mem.alloc(0x14);
    e.mem.set_u32(header, 0x5055_5247);
    e.mem.set_u32(header + 8, label);
    e.mem.set_u32(header + 0xc, group_type);
    Ptr::new(header)
}

fn init_cell(e: &mut Engine, interior: bool, full_name: &str) -> Ptr<TESObjectCELL> {
    let cell = cell(e, interior);
    e.mem.set_u32(cell.addr() + 0xc, 0x1234);
    let editor_id = text(e, "CellEditorId");
    e.mem
        .set_u32(cell.addr() + EDITOR_ID_WORD, editor_id.addr());
    let name = text(e, full_name);
    e.mem.set_u32(cell.addr() + 0x1c, name.addr());
    cell
}

fn init_engine(e: &mut Engine) {
    engine(e);
    quiet(
        e,
        &[
            INC_DISABLE_WARNING_COUNT,
            DEBUG_PRINT,
            GAME_LOAD_FORM,
            GAME_LOAD_NOTIFY,
            EXTRA_LIST_SET_NORTH_ROTATION,
            GAME_FINISH_A,
            GAME_FINISH_B,
            GAME_FINISH_C,
            GAME_FLAG_WRITE,
            NAV_POINTER_RELEASE,
            FORM_ADD_COMPILE_INDEX,
        ],
    );
    e.register_double(FULL_NAME_SET, |e, a| {
        e.mem.set_u32(a[0] + 4, a[1]);
        Ret::default()
    });
    e.register_double(FORM_SET_FLAG_8, |e, a| {
        let flags = e.mem.u32(a[0] + 8);
        e.mem
            .set_u32(a[0] + 8, if a[1] != 0 { flags | 8 } else { flags & !8 });
        Ret::default()
    });
    e.register_double(TEXT_GET_STRING, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(ERROR_COUNT_GET, |e, _| e.mem.u32(ERRORS).into_ret());
    e.register_double(ERROR_COUNT_SET, |e, a| {
        e.mem.set_u32(ERRORS, a[0]);
        Ret::default()
    });

    e.register_double(EXTRA_LIST_INIT_ITEM, |e, _| {
        let raised = e.mem.u32(ERRORS_RAISED);
        e.mem.set_u32(ERRORS, raised);
        Ret::default()
    });
    e.register_double(FORM_LOOK_UP, |e, _| e.mem.u32(LOOKED_UP).into_ret());
    e.register_double(RT_DYNAMIC_CAST, |e, a| {
        if a[3] == RTTI_LIGHTING_TEMPLATE {
            e.mem.u32(TEMPLATE_CAST).into_ret()
        } else {
            a[0].into_ret()
        }
    });
    returns(e, GAME_LOADER_FLAG_SETTER, 1);
    returns(e, GAME_FLAG_READ, 0);
    returns(e, GAME_FLAG_TEST, 0);

    let loader = e.mem.alloc(0x40);
    let save_game = e.mem.alloc(0x40);
    e.set_global(GAME_LOADER_POINTER, loader);
    e.set_global(SAVE_GAME_POINTER, save_game);
    e.set_global(PLAYER_HELPER_FORM, 0x1111u32);
    e.set_global(MINUS_ONE, -1.0f64);

    e.register_double(CELL_NAV_MESHES, |e, a| e.mem.u32(a[0] + 0x64).into_ret());
    e.register_double(NAV_MESH_ARRAY_COUNT, |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register_double(NAV_MESH_ARRAY_GET, |e, a| {
        let mesh = e.mem.u32(a[0] + 0x10 + 4 * a[2]);
        e.mem.set_u32(a[1], mesh);
        a[1].into_ret()
    });
    e.register_double(NAV_POINTER_GET, |e, a| e.mem.u32(a[0]).into_ret());
    e.register_double(REFERENCE_PARENT_CELL, |e, a| {
        e.mem.u32(a[0] + 0x78).into_ret()
    });
    e.register_double(SAVE_FORM_BUFFER_GET_FORM, |e, a| {
        e.mem.u32(a[0] + 0x70).into_ret()
    });
    e.register_double(REFERENCE_ROTATION, |_, a| (a[0] + 0x20).into_ret());
}

fn interior_position(e: &mut Engine) -> u32 {
    let position = e.mem.alloc(12);
    put_floats(
        e,
        position,
        &[
            0x800 as f32 + 2.0 * 4096.0 + 100.0,
            0x800 as f32 + 3.0 * 4096.0 + 7.0,
            0.0,
        ],
    );
    position
}

fn interior_sections(e: &mut Engine, cell: Ptr<TESObjectCELL>, present: [bool; 4]) -> [u32; 4] {
    loaded_returns(e, LOADED_CELL_IS_INTERIOR, 1);
    e.register_double(RT_DYNAMIC_CAST, |_, a| a[0].into_ret());
    let coordinates = [(2, 3), (2, 4), (3, 3), (3, 4)];
    let mut sections = [0; 4];
    for index in 0..4 {
        if present[index] {
            sections[index] = section(e, coordinates[index].0, coordinates[index].1);
        }
    }
    let chain: Vec<u32> = sections.iter().copied().filter(|s| *s != 0).collect();
    for pair in chain.windows(2) {
        e.mem.set_u32(pair[0] + 0x28, pair[1]);
    }
    loaded_returns(e, CELL_SEEN_DATA, chain.first().copied().unwrap_or(0));
    let _ = cell;
    sections
}

fn list_doubles(e: &mut Engine) {
    e.register_double(LIST_NODE_ITEM_ADDRESS, |_, a| a[0].into_ret());
    e.register_double(LIST_NODE_NEXT, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(LIST_NODE_IS_END, |e, a| {
        u32::from(e.mem.u32(a[0]) == 0 && e.mem.u32(a[0] + 4) == 0).into_ret()
    });
}

fn list_of(e: &mut Engine, items: &[u32]) -> u32 {
    let mut next = 0;
    for item in items.iter().rev() {
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, *item);
        e.mem.set_u32(node + 4, next);
        next = node;
    }
    next
}

fn load_data_queue(e: &mut Engine, chunks: Vec<Vec<u8>>) {
    let queue = Rc::new(RefCell::new(std::collections::VecDeque::from(chunks)));
    e.register_double(FORM_LOAD_GAME_DATA, move |e, a| {
        let bytes = queue.borrow_mut().pop_front().unwrap();
        assert_eq!(bytes.len() as u32, a[2]);
        for (index, byte) in bytes.into_iter().enumerate() {
            e.mem.set_u8(a[1] + index as u32, byte);
        }
        Ret::default()
    });
}

fn load_doubles(e: &mut Engine) -> (Rc<RefCell<Vec<u32>>>, Ptr) {
    let created = Rc::new(RefCell::new(vec![]));
    let record = created.clone();
    e.register_double(NODE_CONSTRUCT, move |e, a| {
        e.mem.set_u32(a[0], WIDE_VTABLE);
        record.borrow_mut().push(a[0]);
        a[0].into_ret()
    });
    quiet(
        e,
        &[
            SCOPE_ENTER,
            SCOPE_LEAVE,
            CELL_SET_STATE,
            NODE_SET_TRANSLATION,
            NODE_SET_ROTATION,
            NODE_SET_FLAG_BITS,
            NODE_SET_FLAG,
            BOUND_SET_RADIUS,
            BOUND_SET_CENTER_AND_RADIUS,
            BOUND_BASE_CONSTRUCT,
            UPDATE_DATA_CONSTRUCT,
            NODE_UPDATE,
            CELL_FINISH_3D,
            SAVE_LOAD_CELL,
            LOADER_AFTER_LOAD,
            FIXED_STRING_DESTRUCT,
            NODE_SET_NAME,
        ],
    );
    for constructor in [MULTI_BOUND_CONSTRUCT, MULTI_BOUND_AABB_CONSTRUCT] {
        e.register_double(constructor, |_, a| a[0].into_ret());
    }
    e.register_double(PORTAL_GRAPH_CONSTRUCT, |_, a| a[0].into_ret());
    e.register_double(FIXED_STRING_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });

    e.register_double(wide(0x78), |e, a| {
        e.mem.set_u32(a[0] + 0x20, a[1]);
        Ret::default()
    });
    e.register_double(CELL_CHILD_NODE, |_, _| 0u32.into_ret());
    e.register_double(GAME_LOADER_FLAG_SETTER, |_, _| 0x5au32.into_ret());
    let loader = wide_object(e);
    e.set_global(GAME_LOADER_POINTER, loader.addr());

    e.set_global(STATIC_FLAG, 0b10_0100_1010u32);
    (created, loader)
}

fn load_engine(
    e: &mut Engine,
    form_type: u8,
    chunks: &[(u32, Vec<u8>)],
    swap: bool,
) -> Rc<RefCell<Script>> {
    engine(e);
    let script = Rc::new(RefCell::new(Script {
        queue: chunks.iter().cloned().collect(),
        current: vec![],
    }));
    e.register_double(FILE_GET_FORM_TYPE, move |_, _| {
        (form_type as u32).into_ret()
    });
    returns(e, FILE_MASTER_DATA, 0x5150);
    returns(e, FILE_SWAP_ENDIAN, swap as u32);
    let s = script.clone();
    e.register_double(FILE_GET_CHUNK, move |_, _| {
        let mut s = s.borrow_mut();
        match s.queue.pop_front() {
            Some((tag, bytes)) => {
                s.current = bytes;
                tag.into_ret()
            }
            None => 0u32.into_ret(),
        }
    });
    let s = script.clone();
    e.register_double(FILE_NEXT_CHUNK, move |_, _| {
        u32::from(!s.borrow().queue.is_empty()).into_ret()
    });
    let s = script.clone();
    e.register_double(FILE_CHUNK_SIZE, move |_, _| {
        (s.borrow().current.len() as u32).into_ret()
    });
    let s = script.clone();
    e.register_double(FILE_GET_CHUNK_DATA, move |e, a| {
        e.mem.write(a[1], &s.borrow().current);
        Ret::default()
    });
    let s = script.clone();
    e.register_double(FILE_GET_CHUNK_DATA_SIZED, move |e, a| {
        let s = s.borrow();
        let count = (a[2] as usize).min(s.current.len());
        e.mem.write(a[1], &s.current[..count]);
        Ret::default()
    });
    quiet(
        e,
        &[
            FORM_LOAD_FORM,
            FORM_SET_FLAG_8,
            CELL_CREATE_CELL_DATA,
            CELL_SET_WATER_HEIGHT,
            CELL_SET_LOADED_MASTER_DATA,
            FULL_NAME_LOAD,
            FULL_NAME_SET,
            EXTRA_LIST_LOAD,
            EXTRA_LIST_SET_IMPACT_SWAP,
            IMPACT_SWAP_LOAD,
            SWAP_INTERIOR_DATA,
            SWAP_EXTERIOR_DATA,
        ],
    );
    returns(e, EXTRA_LIST_GET_IMPACT_SWAP, 0);
    e.register_double(IMPACT_SWAP_CONSTRUCT, |_, a| a[0].into_ret());
    e.set_global(DEFAULT_WATER_HEIGHT, f32::MAX);
    let loader = e.mem.alloc(0x700);
    e.set_global(LOADER_STATE_POINTER, loader);
    script
}

fn load_setup(e: &mut Engine, version: u32, blocks: bool, length: u16) -> Ptr<TESObjectCELL> {
    let (cell, _) = save_setup(e);
    loaded_returns(e, BUFFER_VERSION, version);
    loaded_returns(e, USE_SAVE_GAME_BLOCKS, u32::from(blocks));
    loaded_quiet(e, &[FORM_LOAD_GAME, EXTRA_LIST_SET_FIELD, DEBUG_PRINT]);
    e.register_double(BUFFER_READ, move |e, a| {
        if a[2] == 4 {
            e.mem.set_u32(a[1], 0x424c_4f4b);
        } else {
            e.mem.set_u16(a[1], length);
        }
        Ret::default()
    });
    let list = cell.addr() + 0x28;
    e.register_double(CELL_EXTRA_DATA_LIST, move |_, _| list.into_ret());
    cell
}

fn loaded_calls_to(log: &[(u32, Vec<u32>)], address: u32) -> Vec<Vec<u32>> {
    log.iter()
        .filter(|(a, _)| *a == address)
        .map(|(_, args)| args.clone())
        .collect()
}

fn loaded_cell(e: &mut Engine, interior: bool) -> (Ptr<TESObjectCELL>, Ptr<LoadedCellData>) {
    let cell = cell(e, interior);
    let loaded = e.new_object::<LoadedCellData>();
    e.set(cell, TESObjectCELL::pLoadedData, loaded.cast());
    (cell, loaded)
}

fn loaded_engine(e: &mut Engine) {
    start_log(e);
    e.map(0x0100_0000, 0x0030_0000);
    e.map(LOADED_TEST_VTABLE, 0x1000);
    for slot in (0..0x300).step_by(4) {
        e.mem.set_u32(LOADED_TEST_VTABLE + slot, loaded_fake(slot));
    }
}

fn loaded_fake(slot: u32) -> u32 {
    0x7e00_0000 + slot
}

fn loaded_object(e: &mut Engine, size: u32) -> u32 {
    let at = e.mem.alloc(size);
    e.mem.set_u32(at, LOADED_TEST_VTABLE);
    at
}

fn loaded_quiet(e: &mut Engine, addresses: &[u32]) {
    for address in addresses {
        e.register_double(*address, |_, _| Ret::default());
    }
}

fn loaded_returns(e: &mut Engine, address: u32, value: u32) {
    e.register_double(address, move |_, _| value.into_ret());
}

fn loading_cell(e: &mut Engine, interior: bool) -> Ptr<TESObjectCELL> {
    let cell = cell(e, interior);
    e.mem.set_u8(cell.addr() + 4, 0x39);
    cell
}

fn manager_doubles(e: &mut Engine) {
    loaded_returns(e, MEMORY_MANAGER_GET, 0x44);
    e.register_double(MEMORY_MANAGER_ALLOCATE, |e, a| {
        assert_eq!(a[0], 0x44);
        e.mem.alloc(a[1]).into_ret()
    });
    e.register_double(MEMORY_MANAGER_DEALLOCATE, |e, a| {
        assert_eq!(a[0], 0x44);
        e.mem.free(a[1]);
        Ret::default()
    });
}

fn marker_reference(e: &mut Engine) -> (Ptr, Ptr, Ptr, Ptr) {
    let reference = wide_object(e);
    let room = wide_object(e);
    let data = wide_object(e);
    let primitive = wide_object(e);
    word(e, reference, IS_MARKER, 1);
    word(e, reference, ROOM, room.addr());
    word(e, room, MULTI_BOUND_DATA, data.addr());
    word(e, data, PRIMITIVE, primitive.addr());
    (reference, room, data, primitive)
}

fn model_reference(e: &mut Engine, node_type: Option<(u32, f32)>) -> (u32, u32) {
    let node = e.mem.alloc(0x10);
    if let Some((kind, distance)) = node_type {
        e.mem.set_u32(node, kind);
        e.mem.set_f32(node + 4, distance);
    }
    let model = loaded_object(e, 0x40);
    e.mem
        .set_u32(model + 0x30, if node_type.is_some() { node } else { 0 });
    let reference = e.mem.alloc(0x40);
    e.mem.set_u32(reference + 0x30, model);
    (reference, node)
}

fn model_setup(e: &mut Engine) {
    e.register_double(REFERENCE_MODEL, |e, a| e.mem.u32(a[0] + 0x30).into_ret());
    e.register_double(loaded_fake(0x10), |e, a| e.mem.u32(a[0] + 0x30).into_ret());
    e.register_double(MODEL_TYPE, |e, a| e.mem.u32(a[0]).into_ret());
    e.register_double(MODEL_DISTANCE, |e, a| e.mem.f32(a[0] + 4).into_ret());
    loaded_quiet(
        e,
        &[MODEL_PREPARE, SET_PROPERTY_FADE_ALPHA, MODEL_DETACH_STEP],
    );
}

fn morph_doubles(e: &mut Engine) {
    e.register_double(UPDATE_RECORD_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    loaded_quiet(e, &[CONTROLLER_UPDATE, loaded_fake(0x94)]);
    e.register_double(NODE_CHILD_COUNT, |e, a| e.mem.u32(a[0]).into_ret());
    e.register_double(LOADED_NODE_CHILD_AT, |e, a| {
        e.mem.u32(a[0] + 4 + 4 * a[1]).into_ret()
    });
}

fn new_file(e: &mut Engine, master: bool) -> Ptr {
    let file = e.mem.alloc(0x300);
    e.mem.set_u8(file + 0x10, master as u8);
    Ptr::new(file)
}

fn object(e: &mut Engine) -> Ptr {
    let block = e.mem.alloc(0x100);
    e.mem.set_u32(block, TEST_VTABLE);
    Ptr::new(block)
}

fn object_with_answer(e: &mut Engine, answer: u32) -> Ptr {
    let target = object(e);
    e.mem.set_u32(target.addr() + SLOT_94_RESULT, answer);
    target
}

fn obstacle_cell(e: &mut Engine) -> (Ptr<TESObjectCELL>, [u32; 6]) {
    obstacle_setup(e);
    let plain = obstacle_reference(e, false, 5, 0, false);
    let flagged = obstacle_reference(e, true, 5, 0, false);
    let door_flagged = obstacle_reference(e, true, 0x1c, 1, true);
    let open_door = obstacle_reference(e, false, 0x1c, 1, false);
    let open_sliding = obstacle_reference(e, false, 0x1c, 1, true);
    let closed = obstacle_reference(e, false, 0x1c, 0, false);
    let cell = reference_list_setup(
        e,
        &[
            0,
            plain,
            flagged,
            door_flagged,
            open_door,
            open_sliding,
            closed,
        ],
    );
    (
        cell,
        [
            flagged,
            door_flagged,
            open_door,
            open_sliding,
            closed,
            plain,
        ],
    )
}

fn obstacle_reference(
    e: &mut Engine,
    obstacle: bool,
    base_type: u8,
    open_state: u32,
    sliding: bool,
) -> u32 {
    let base = e.mem.alloc(0x10);
    e.mem.set_u8(base + 4, base_type);
    e.mem.set_u8(base + 8, u8::from(sliding));
    let at = loaded_object(e, 0x60);
    e.mem.set_u8(at + 0x30, u8::from(obstacle));
    e.mem.set_u32(at + 0x34, base);
    e.mem.set_u32(at + 0x38, open_state);
    at
}

fn obstacle_setup(e: &mut Engine) {
    e.register_double(loaded_fake(0x15c), |e, a| e.mem.u8(a[0] + 0x30).into_ret());
    e.register_double(REFERENCE_BASE_OBJECT, |e, a| {
        e.mem.u32(a[0] + 0x34).into_ret()
    });
    e.register_double(LOADED_FORM_TYPE, |e, a| {
        u32::from(e.mem.u8(a[0] + 4)).into_ret()
    });
    e.register_double(GET_OPEN_STATE, |e, a| e.mem.u32(a[0] + 0x38).into_ret());
    e.register_double(IS_SLIDING_DOOR, |e, a| e.mem.u8(a[0] + 8).into_ret());
    e.register_double(OBSTACLE_MANAGER_GET, |_, a| {
        assert!(a.is_empty());
        0x0b5au32.into_ret()
    });
    loaded_quiet(
        e,
        &[
            OBSTACLE_ADD,
            OBSTACLE_REMOVE,
            OBSTACLE_DOOR_CLOSED,
            OBSTACLE_DOOR_REMOVE,
        ],
    );
}

fn ordered_cell(
    e: &mut Engine,
    interior: bool,
    coordinates: (i32, i32),
    id: u32,
    world: Ptr,
) -> Ptr<TESObjectCELL> {
    let cell = cell(e, interior);
    e.mem.set_u8(cell.addr() + 4, 0x39);
    e.mem.set_u32(cell.addr() + 0xc, id);
    let data = e.mem.alloc(12);
    e.mem.set_i32(data, coordinates.0);
    e.mem.set_i32(data + 4, coordinates.1);
    e.mem.set_u32(cell.addr() + 0x48, data);
    e.mem.set_u32(cell.addr() + 0xc0, world.addr());
    cell
}

fn position_double(e: &mut Engine, positions: Vec<u32>) {
    let remaining = Rc::new(RefCell::new(positions.into_iter()));
    e.register_double(BUFFER_POSITION, move |_, _| {
        remaining.borrow_mut().next().unwrap().into_ret()
    });
}

fn put_floats(e: &mut Engine, at: u32, values: &[f32]) {
    for (index, value) in values.iter().enumerate() {
        e.mem.set_f32(at + 4 * index as u32, *value);
    }
}

fn queue_reference(e: &mut Engine, base: u32, owner: u32, flags: [u32; 4]) -> u32 {
    let at = loaded_object(e, 0x60);
    e.mem.set_u32(at + 0x20, base);
    e.mem.set_u32(at + 0x34, owner);
    for (index, flag) in flags.into_iter().enumerate() {
        e.mem.set_u32(at + 0x44 + 4 * index as u32, flag);
    }
    at
}

fn quiet(e: &mut Engine, addresses: &[u32]) {
    for address in addresses {
        e.register_double(*address, |_, _| Ret::default());
    }
}

fn record_groups(e: &mut Engine) -> Rc<RefCell<Vec<Vec<u32>>>> {
    let headers = Rc::new(RefCell::new(vec![]));
    let seen = headers.clone();
    e.register_double(FILE_START_GROUP, move |e, a| {
        let words = (0..5).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
        seen.borrow_mut().push(words);
        Ret::default()
    });
    headers
}

fn reference(e: &mut Engine, flags: u32, file: Ptr, first_file: Ptr, key: u32) -> Ptr {
    let reference = object(e);
    e.mem.set_u32(reference.addr() + 8, flags);
    e.mem.set_u32(reference.addr() + 0x80, file.addr());
    e.mem.set_u32(reference.addr() + 0x84, first_file.addr());
    e.mem.set_u32(reference.addr() + KEY, key);
    reference
}

fn reference_list_setup(e: &mut Engine, items: &[u32]) -> Ptr<TESObjectCELL> {
    let cell = e.new_object::<TESObjectCELL>();
    list_doubles(e);
    loaded_quiet(e, &[CELL_LOCK_ENTER, CELL_LOCK_LEAVE]);
    let first = list_of(e, items);
    loaded_returns(e, CELL_REFERENCES, first);
    cell
}

fn reference_object(e: &mut Engine) -> u32 {
    let at = loaded_object(e, 0x60);
    e.register_double(loaded_fake(0x1d0), |e, a| e.mem.u32(a[0] + 0x34).into_ret());
    e.register_double(loaded_fake(0x100), |e, a| e.mem.u32(a[0] + 0x38).into_ret());
    e.register_double(loaded_fake(0x14), |e, a| e.mem.u32(a[0] + 0x3c).into_ret());
    at
}

fn render_config(e: &mut Engine, callback: u32, user_data: u32) -> u32 {
    let at = e.mem.alloc(0x20);
    e.call(0x0055_7da0, &args![at]);
    e.mem.set_u32(at + 0x18, callback);
    e.mem.set_u32(at + 0x1c, user_data);
    at
}

fn render_setup(e: &mut Engine) -> u32 {
    let camera = e.mem.alloc(0x60);
    put_floats(e, camera + 0x10, &[1.0, 2.0, 3.0]);
    put_floats(
        e,
        camera + 0x20,
        &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0],
    );
    let holder = e.mem.alloc(0x20);
    e.mem.set_u32(holder + 8, 0xaaaa);
    e.set_global(RENDER_FRAME_OBJECT, 0x7000u32);
    e.set_global(DEGREES_TO_RADIANS, 0.017453292519943295f64);
    e.register_double(LIST_NODE_ITEM_ADDRESS, |_, a| a[0].into_ret());
    loaded_returns(e, RENDER_HANDLE, 0x6000);
    loaded_returns(e, SCENE_NODE_CHILD, camera);
    loaded_returns(e, STATISTICS_HOLDER, holder);
    loaded_returns(e, TABLE_ENTRY, 0x5100);
    loaded_returns(e, SHADOW_SCENE_VALUE, 0x1_0004);
    e.register_double(NODE_LOCAL_TRANSLATION, |_, a| (a[0] + 0x10).into_ret());
    e.register_double(NODE_LOCAL_ROTATION, |_, a| (a[0] + 0x20).into_ret());
    e.register_double(SLOT_GET_POINTER, |e, a| e.mem.u32(a[0]).into_ret());
    let ticks = Rc::new(RefCell::new(0u32));
    e.register_double(TICK_COUNT, move |_, _| {
        *ticks.borrow_mut() += 7;
        (*ticks.borrow()).into_ret()
    });
    loaded_quiet(
        e,
        &[
            LOADED_NODE_SET_TRANSLATION,
            LOADED_NODE_SET_ROTATION,
            UPDATE_RECORD_CONSTRUCT,
            CONTROLLER_UPDATE,
            DEBUG_PRINT_LINE,
            MAKE_X_ROTATION,
            ROTATION_MATRIX_BUILD,
            MATRIX_PRODUCT,
            RENDER_FRAME_STEP,
        ],
    );
    camera
}

fn returns(e: &mut Engine, address: u32, value: u32) {
    e.register_double(address, move |_, _| value.into_ret());
}

fn save_engine(e: &mut Engine) {
    engine(e);
    quiet(
        e,
        &[
            FORM_START_FORM,
            FULL_NAME_SAVE,
            FORM_ADD_CHUNK_BYTE,
            FORM_ADD_CHUNK_DATA,
            FORM_ADD_CHUNK_WORD,
            FORM_ADD_CHUNK_ARRAY,
            EXTRA_LIST_SAVE,
            FORM_CLOSE_FORM,
            SWAP_INTERIOR_DATA,
            SWAP_EXTERIOR_DATA,
            IMPACT_SWAP_SAVE,
        ],
    );
    returns(e, ENDIAN_SWAP_ENABLED, 0);
    returns(e, EXTRA_LIST_GET_IMPACT_SWAP, 0);
    returns(e, FULL_NAME_LENGTH, 4);
    returns(e, TEXT_GET_STRING, 0x0900_0000);
}

fn save_setup(e: &mut Engine) -> (Ptr<TESObjectCELL>, u32) {
    let cell = e.new_object::<TESObjectCELL>();
    let buffer = e.mem.alloc(0x40);
    e.set_global(SAVE_GAME_POINTER, buffer);
    let holder = e.mem.alloc(4);
    loaded_returns(e, BYTE_HOLDER_GET, holder);
    (cell, holder)
}

fn scene_engine(e: &mut Engine) {
    wide_engine(e);

    for page in [0x0101_5000, 0x0101_7000, 0x0102_3000, 0x011c_9000] {
        e.map(page, 0x1000);
    }
    e.set_global(LOWEST_FLOAT, f32::MIN);
    e.set_global(UNSET_WATER_HEIGHT_DOUBLE, f64::from(f32::MAX));
    e.set_global(WATER_HEIGHT_TOLERANCE, 0.001f32);
    e.set_global(DEFAULT_WATER_HEIGHT, f32::MAX);

    let slots: Vec<u32> = (0..=0x304 / 4).map(|i| actor_slot(4 * i)).collect();
    e.put_vtable(ACTOR_VTABLE, &slots);
    for slot in [0x218, 0x304] {
        e.register_double(actor_slot(slot), move |e, a| {
            e.mem.u32(a[0] + slot).into_ret()
        });
    }
    e.register_double(CELL_FLAG_20, |e, a| {
        u32::from(e.mem.u8(a[0] + 0x24) & 0x20 != 0).into_ret()
    });
    e.register_double(CELL_FLAG_2, |e, a| {
        u32::from(e.mem.u8(a[0] + 0x24) & 2 != 0).into_ret()
    });
    e.register_double(CELL_FLAG_80, |e, a| {
        u32::from(e.mem.u8(a[0] + 0x24) & 0x80 != 0).into_ret()
    });
    e.register_double(WORD_AT_18, |e, a| e.mem.u32(a[0] + 0x18).into_ret());
}

fn section(e: &mut Engine, x: i8, y: i8) -> u32 {
    let at = e.mem.alloc(0x30);
    e.mem.set_i8(at + 0x24, x);
    e.mem.set_i8(at + 0x25, y);
    at
}

fn seen_value_setup(
    e: &mut Engine,
    cell: Ptr<TESObjectCELL>,
    bits: (u32, u32),
    interior: bool,
) -> (BitSet, BitQueries) {
    e.set_global(PLAYER_OBJECT, 0x5000u32);
    loaded_returns(e, REFERENCE_PARENT_CELL, cell.addr());
    loaded_returns(e, LOADED_CELL_IS_INTERIOR, u32::from(interior));
    e.register_double(FLOAT_TO_INT, |_, a| {
        (f32::from_bits(a[0]) as i32).into_ret()
    });
    e.register_double(SEEN_DATA_INDEX, move |e, a| {
        assert_eq!(a[1], u32::from(interior));
        e.mem.set_u32(a[2], bits.0);
        e.mem.set_u32(a[3], bits.1);
        Ret::default()
    });
    let set: BitSet = Default::default();
    let asked = Rc::new(RefCell::new(vec![]));
    let (lookup, recorder) = (set.clone(), asked.clone());
    e.register_double(SEEN_BIT_IS_SET, move |_, a| {
        recorder.borrow_mut().push((a[0], a[1], a[2]));
        u32::from(lookup.borrow().contains(&(a[0], a[1], a[2]))).into_ret()
    });
    (set, asked)
}

fn sequence(log: &[(u32, Vec<u32>)]) -> Vec<u32> {
    log.iter().skip(1).map(|(a, _)| *a).collect()
}

fn set_references(e: &mut Engine, cell: Ptr<TESObjectCELL>, items: &[Ptr]) {
    fill_list(e, cell.addr() + 0xac, items);
}

fn start_log(e: &mut Engine) {
    e.call_log = Some(vec![]);
}

fn take_log(e: &mut Engine) -> Vec<(u32, Vec<u32>)> {
    std::mem::take(e.call_log.as_mut().unwrap())
}

fn terrain_setup(e: &mut Engine) {
    e.set_global(LOADED_REFERENCES, 0xc0deu32);
    e.set_global(SCENE_SINGLETON, 0x9900u32);
    loaded_quiet(
        e,
        &[
            LOADED_REFERENCES_ADD,
            TERRAIN_HIDE_TREE,
            TERRAIN_UPDATE_TREE,
            TERRAIN_SET_FLAG,
        ],
    );
    loaded_returns(e, SCENE_CELL, 0);
    loaded_returns(e, SCENE_WORLD_SPACE, 1);
    loaded_returns(e, REFERENCE_BASE_OBJECT, 0xba5e);
    loaded_returns(e, BASE_FORM_FLAG_40, 1);
    loaded_returns(e, REFERENCE_WORLD_SPACE, 0x3300);
    loaded_returns(e, WORLD_GET_TERRAIN_MANAGER, 0x7a);
    e.register_double(REFERENCE_FLAG_TEST_A, |e, a| {
        e.mem.u32(a[0] + 0x30).into_ret()
    });
}

fn text(e: &mut Engine, string: &str) -> Ptr {
    let block = e.mem.alloc(string.len() as u32 + 1);
    e.mem.set_cstr(block, string.as_bytes());
    Ptr::new(block)
}

fn walked_reference(e: &mut Engine, flags: u32, parent: Ptr, form: u32, rotation: f32) -> Ptr {
    let reference = object(e);
    e.mem.set_u32(reference.addr() + 8, flags);
    e.mem.set_u32(reference.addr() + 0x78, parent.addr());
    e.mem.set_u32(reference.addr() + 0x70, form);
    e.mem.set_f32(reference.addr() + 0x28, rotation);
    reference
}

fn water_reference(e: &mut Engine, contains: bool, top: f32) -> (Ptr, Ptr, Ptr) {
    let reference = wide_object(e);
    let node_3d = wide_object(e);
    let holder = wide_object(e);
    let child = wide_object(e);
    let shape = wide_object(e);
    let data = wide_object(e);
    let primitive = wide_object(e);
    let result = wide_object(e);
    answer(e, reference, 0x1d0, node_3d.addr());
    answer(e, node_3d, 0xc, holder.addr());
    word(e, holder, 0x7c, child.addr());
    answer(e, child, 0x14, shape.addr());
    word(e, shape, MULTI_BOUND_DATA, data.addr());
    word(e, data, PRIMITIVE, primitive.addr());
    answer(e, shape, 0x108, u32::from(contains));
    answer(e, reference, 0x1f4, result.addr());
    e.mem.set_f32(result.addr() + 8, top);
    (reference, shape, primitive)
}

fn wide(slot: u32) -> u32 {
    0x7200_0000 + slot
}

fn wide_engine(e: &mut Engine) {
    engine(e);
    e.map(0x0102_e000, 0x1000);
    e.map(0x0101_e000, 0x1000);
    let slots: Vec<u32> = (0..=0x1f4 / 4).map(|i| wide(4 * i)).collect();
    e.put_vtable(WIDE_VTABLE, &slots);
    for i in 0..=0x1f4u32 / 4 {
        e.register_double(wide(4 * i), move |e, a| {
            e.mem.u32(a[0] + SLOT_ANSWERS + 4 * i).into_ret()
        });
    }
    let readers: [(u32, u32); 9] = [
        (REFERENCE_IS_MARKER_FORM, IS_MARKER),
        (REFERENCE_LINKED_NODE_OWNER, LINKED_OWNER),
        (REFERENCE_IS_SCRIPTED, IS_SCRIPTED),
        (REFERENCE_IS_ACTIVATING_CHILDREN, IS_ACTIVATING),
        (REFERENCE_GET_BASE_FORM, BASE_FORM),
        (REFERENCE_GET_MULTI_BOUND_ROOM, MULTI_BOUND_ROOM),
        (REFERENCE_GET_MULTI_BOUND, MULTI_BOUND_DATA),
        (MULTI_BOUND_DATA_OF_ROOM, MULTI_BOUND_DATA),
        (MULTI_BOUND_PRIMITIVE_SLOT, PRIMITIVE),
    ];
    for (address, word) in readers {
        e.register_double(address, move |e, a| e.mem.u32(a[0] + word).into_ret());
    }
    e.register_double(REFERENCE_EMITTANCE_SOURCE, |e, a| {
        e.mem.u32(a[0] + EMITTANCE_SOURCE).into_ret()
    });
    e.register_double(REFERENCE_EXTRA_DATA_LIST, |_, a| (a[0] + 0x44).into_ret());
    e.register_double(EXTRA_DATA_GET_ROOM, |e, a| {
        e.mem.u32(a[0] - 0x44 + ROOM).into_ret()
    });
    e.register_double(EXTRA_DATA_GET_PRIMITIVE, |e, a| {
        e.mem.u32(a[0] - 0x44 + SHAPE).into_ret()
    });
    e.register_double(NODE_ALLOCATE, |e, _| e.mem.alloc(WIDE_SIZE).into_ret());
    e.register_double(MULTI_BOUND_NODE_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], WIDE_VTABLE);
        a[0].into_ret()
    });
    e.register_double(MAP_GET_AT, |e, a| {
        let cached = e.mem.u32(a[1] + CACHED_NODE);
        if cached != 0 {
            e.mem.set_u32(a[2], cached);
        }
        u32::from(cached != 0).into_ret()
    });
    e.register_double(REFERENCE_GET_ORIENTATION, |_, a| a[1].into_ret());
    e.register_double(LOADER_FLAG_244_2, |e, a| {
        u32::from(e.mem.u32(a[0] + 0x244) & 2 != 0).into_ret()
    });
    quiet(
        e,
        &[
            LOCK_ENTER,
            LOCK_LEAVE,
            LIST_CONSTRUCT,
            LIST_CLEAR,
            LIST_DESTRUCT,
            MULTI_BOUND_SET_DATA,
            MULTI_BOUND_SET_PRIMITIVE,
            PRIMITIVE_SET_ROTATION,
            MAP_SET_AT,
            MAP_SET_AT_MULTI_BOUND,
            MAP_REMOVE_AT,
            MAP_CONSTRUCT_REFERENCE_NODE,
            MAP_CONSTRUCT_FORM_REFERENCE,
            MAP_CONSTRUCT_MULTI_BOUND,
            MAP_DESTRUCT_REFERENCE_NODE,
            MAP_DESTRUCT_FORM_REFERENCE,
            MAP_DESTRUCT_MULTI_BOUND,
            REFERENCE_CLEAR_MULTI_BOUND,
            CELL_DETACH_LOADED_3D,
            CLONE_MATERIAL_PROPERTY,
            NODE_UPDATE_PROPERTIES,
            NODE_GET_PROPERTY,
            SHADER_APPLY_PROPERTY,
            LIST_REMOVE_ITEM,
            LIST_INSERT_AFTER,
        ],
    );

    e.register_double(LIST_PUSH_FRONT, |e, a| {
        let value = e.mem.u32(a[1]);
        let (item, next) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
        if item == 0 && next == 0 {
            e.mem.set_u32(a[0], value);
        } else {
            let node = e.mem.alloc(8);
            e.mem.set_u32(node, item);
            e.mem.set_u32(node + 4, next);
            e.mem.set_u32(a[0], value);
            e.mem.set_u32(a[0] + 4, node);
        }
        Ret::default()
    });
    e.register_double(LIST_POP_FRONT, |e, a| {
        let next = e.mem.u32(a[0] + 4);
        if next != 0 {
            let (item, after) = (e.mem.u32(next), e.mem.u32(next + 4));
            e.mem.set_u32(a[0], item);
            e.mem.set_u32(a[0] + 4, after);
            e.mem.free(next);
        } else {
            e.mem.set_u32(a[0], 0);
        }
        Ret::default()
    });
    e.set_global(COLOUR_BYTE_SCALE, 255.0f64);
    e.set_global(LARGE_BOUND_SIZE, 3000.0f64);
}

fn wide_object(e: &mut Engine) -> Ptr {
    let block = e.mem.alloc(WIDE_SIZE);
    e.mem.set_u32(block, WIDE_VTABLE);
    Ptr::new(block)
}

fn with_duplicate(e: &mut Engine, original: Ptr) -> Ptr {
    let copy = object(e);
    e.mem.set_u32(original.addr() + DUPLICATE, copy.addr());
    copy
}

fn word(e: &mut Engine, object: Ptr, offset: u32, value: u32) {
    e.mem.set_u32(object.addr() + offset, value);
}

fn world_creation_setup(e: &mut Engine) -> (Ptr<TESObjectCELL>, Rc<RefCell<WorldTrace>>) {
    guard_doubles(e);
    manager_doubles(e);
    let trace = Rc::new(RefCell::new(WorldTrace::default()));
    let cell = e.new_object::<TESObjectCELL>();
    loaded_quiet(
        e,
        &[
            CINFO_CONSTRUCT,
            CINFO_MEMBER_DESTRUCT,
            CINFO_BASE_DESTRUCT,
            EMPTY_FUNCTION,
            WORLD_SET_GRAVITY_VECTOR,
            WORLD_SET_FIELD_A,
            WORLD_SET_FIELD_B,
            HOLDER_FIELD_70_ADD,
            WORLD_SET_GRAVITY_SCALE,
            LISTENER_REGISTER,
            LIST_NODE_ITEM_ADDRESS,
            CELL_REFERENCE_CENTER,
            WORLD_SET_CENTER,
            WORLD_SET_VISUAL_DEBUGGER,
            WORLD_SET_VISUAL_DEBUGGER_ENABLED,
            EXTRA_LIST_SET_HAVOK_WORLD,
            EXTRA_LIST_SET_COLLISION_WORLD,
            CINFO_SET_BROAD_PHASE_SIZE,
            loaded_fake(0xc4),
        ],
    );
    loaded_returns(e, CELL_HAVOK_WORLD, 0);
    loaded_returns(e, LOADED_CELL_IS_INTERIOR, 1);
    loaded_returns(e, CELL_COLLISION_WORLD, 0);
    loaded_returns(e, HAS_WATER_TEST, 0);
    loaded_returns(e, SCENE_HAVOK_SETTING, 0x42);
    loaded_returns(e, VISUAL_DEBUGGER_SETTING, 1);
    loaded_returns(e, VISUAL_DEBUGGER_SUPPRESSED, 1);
    e.register_double(HOLDER_GET_WORLD, |_, a| a[0].into_ret());
    let noted = trace.clone();
    e.register_double(OPERATOR_NEW, move |e, a| {
        let block = e.mem.alloc(a[0]);
        noted.borrow_mut().allocations.push((a[0], block));
        block.into_ret()
    });
    e.register_double(ALLOCATE_CDECL, |e, a| e.mem.alloc(a[0]).into_ret());
    for constructor in [
        BROAD_PHASE_CONSTRUCT,
        FILTER_CONSTRUCT,
        LISTENER_OBJECT_CONSTRUCT,
        LISTENER_CONSTRUCT,
        COLLISION_WORLD_CONSTRUCT,
    ] {
        e.register_double(constructor, |_, a| a[0].into_ret());
    }
    e.register_double(WATER_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    let noted = trace.clone();
    e.register_double(CINFO_SET_GRAVITY, move |e, a| {
        noted.borrow_mut().gravity = (0..4).map(|i| e.mem.f32(a[1] + 4 * i)).collect();
        Ret::default()
    });
    let noted = trace.clone();
    e.register_double(WORLD_CONSTRUCT, move |e, a| {
        let mut trace = noted.borrow_mut();
        trace.scale = e.mem.f32(a[1] + 0x54);
        trace.cinfo = a[1];

        e.mem.set_u32(a[0], LOADED_TEST_VTABLE);
        a[0].into_ret()
    });
    e.set_global(GRAVITY_Z, -9.5f32);
    e.set_global(BROAD_PHASE_SIZE, 3250.0f32);
    (cell, trace)
}

fn world_with_key(e: &mut Engine, key: u32) -> Ptr {
    let world = object(e);
    e.mem.set_u32(world.addr() + KEY, key);
    world
}

fn prepare_a_static_flag_is_tested_by_index(e: &mut Engine, stage: u32) -> Vec<u32> {
    scene_engine(e);
    e.set_global(STATIC_FLAG, 0b101u32);
    if stage == 0 {
        return args![0u8].to_vec();
    }

    e.call(0x0054_68f0, &args![0u8]);
    if stage == 1 {
        return args![1u8].to_vec();
    }

    e.call(0x0054_68f0, &args![1u8]);
    if stage == 2 {
        return args![2u8].to_vec();
    }

    e.call(0x0054_68f0, &args![2u8]);
    if stage == 3 {
        return args![0x20u32].to_vec();
    }

    e.call(0x0054_68f0, &args![0x20u32]);
    args![0x21u32].to_vec()
}

fn prepare_flag_100000_is_tested_through_the_flag_word_helper(e: &mut Engine) -> Vec<u32> {
    loaded_engine(e);
    loaded_returns(e, TEST_FLAG_BITS, 1);
    start_log(e);
    args![0x1234u32].to_vec()
}

fn prepare_the_render_limits_default_to_the_game_values(e: &mut Engine) -> Vec<u32> {
    loaded_engine(e);
    let at = e.mem.alloc(0x40);
    args![at].to_vec()
}

fn prepare_vector4_constructor_stores_the_floats_in_order(e: &mut Engine) -> Vec<u32> {
    loaded_engine(e);
    let at = e.mem.alloc(16);
    args![at, 1.0f32, 2.0f32, -3.5f32, 4.25f32].to_vec()
}

fn prepare_the_statistics_words_are_stored_through_the_pointers_in_order(
    e: &mut Engine,
) -> Vec<u32> {
    loaded_engine(e);
    for (index, source) in STATISTICS_SOURCES.iter().enumerate() {
        e.set_global(*source, 100 + index as u32);
    }
    let words = e.mem.alloc(48);

    let mut pointers = [0u32; 11];
    for (index, slot) in pointers.iter_mut().enumerate() {
        *slot = words + 4 * index as u32;
    }
    pointers[10] = pointers[3];
    let mut call_words = vec![0x1234u32];
    call_words.extend(pointers);
    (call_words).to_vec()
}

fn prepare_block_keys_shift_arithmetically_and_pack_16_bits(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    if stage == 0 {
        return args![64i32, 33i32].to_vec();
    }

    e.call(0x0054_4280, &args![64i32, 33i32]);
    if stage == 1 {
        return args![-1i32, -33i32].to_vec();
    }

    e.call(0x0054_4280, &args![-1i32, -33i32]);
    args![17i32, 8i32].to_vec()
}

fn prepare_references_of_the_cell_are_handed_to_the_loaded_collection(e: &mut Engine) -> Vec<u32> {
    loaded_engine(e);
    e.set_global(LOADED_REFERENCES, 0xc0deu32);
    loaded_quiet(e, &[LOADED_REFERENCES_REMOVE]);
    let cell = reference_list_setup(e, &[0, 0x31, 0x32]);
    start_log(e);
    args![cell].to_vec()
}

fn prepare_removing_an_activating_reference_always_calls_slot_0x4c(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    wide_engine(e);
    let (cell, _loaded) = loaded_cell(e, false);
    let reference = wide_object(e);
    let removed = std::rc::Rc::new(RefCell::new(vec![]));
    let seen = removed.clone();
    e.register_double(LIST_REMOVE_ITEM, move |e, a| {
        seen.borrow_mut().push((a[0], e.mem.u32(a[1])));
        Ret::default()
    });
    if stage == 0 {
        return args![cell, reference].to_vec();
    }

    e.call(0x0054_5670, &args![cell, reference]);
    let _ = take_log(e);

    e.set(cell, TESObjectCELL::pLoadedData, Ptr::NULL);
    args![cell, reference].to_vec()
}

fn prepare_block_and_sub_block_keys_of_a_cell(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);

    let exterior = cell(e, false);
    let data = e.mem.alloc(12);
    e.mem.set_i32(data, 70);
    e.mem.set_i32(data + 4, -40);
    e.mem.set_u32(exterior.addr() + 0x48, data);
    if stage == 0 {
        return args![exterior].to_vec();
    }

    let _ = e.call(0x0054_41b0, &args![exterior]).u32();
    let _ = e.call_log.take().unwrap();

    if stage == 1 {
        return args![exterior].to_vec();
    }

    let _ = e.call(0x0054_4210, &args![exterior]).u32();

    let interior = cell(e, true);
    e.mem.set_u32(interior.addr() + 0xc, 0xff00_1234);
    if stage == 2 {
        return args![interior].to_vec();
    }

    e.call(0x0054_41b0, &args![interior]);
    args![interior].to_vec()
}

fn prepare_buffer_functions_for_the_owner_and_the_cleared_data(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    loaded_engine(e);
    let cell = e.new_object::<TESObjectCELL>();
    loaded_quiet(
        e,
        &[
            CELL_EMPTY_CALL,
            CELL_SET_OWNER,
            CELL_CLEAR_SEEN_DATA,
            CELL_RESET_DETACH_TIME,
        ],
    );
    loaded_returns(e, CELL_OWNER, 0x7001);
    loaded_returns(e, FORM_LOOK_UP, 0x8002);
    let buffer = buffer_flag_doubles(e, 8, 0xc000_0000);
    start_log(e);
    if stage == 0 {
        return args![cell, buffer].to_vec();
    }

    e.call(0x0055_59d0, &args![cell, buffer]);
    let _log = calls(e);

    e.mem.set_u32(buffer + 0x17, 7);
    start_log(e);
    if stage == 1 {
        return args![cell, buffer].to_vec();
    }

    e.call(0x0055_59d0, &args![cell, buffer]);

    e.mem.set_u32(buffer + 0x17, 8);
    loaded_returns(e, CELL_OWNER, 0);
    start_log(e);
    if stage == 2 {
        return args![cell, buffer].to_vec();
    }

    e.call(0x0055_59d0, &args![cell, buffer]);

    e.set(cell, TESObjectCELL::cCellGameFlags, 9);
    start_log(e);
    if stage == 3 {
        return args![cell, buffer].to_vec();
    }

    e.call(0x0055_5a50, &args![cell, buffer]);
    let _ = calls(e);

    e.mem.set_u32(buffer + 0x2c, 0);
    start_log(e);
    args![cell, buffer].to_vec()
}

fn prepare_vector_addition_adds_the_four_components(e: &mut Engine) -> Vec<u32> {
    loaded_engine(e);
    let a = e.mem.alloc(16);
    let b = e.mem.alloc(16);
    put_floats(e, a, &[1.0, 2.0, 3.0, 4.0]);
    put_floats(e, b, &[0.5, -2.0, 10.0, 0.25]);
    args![a, b].to_vec()
}

fn prepare_removing_an_emittance_reference_clears_the_map_and_the_list(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    wide_engine(e);
    let (cell, _loaded) = loaded_cell(e, false);
    let reference = wide_object(e);
    let removed = std::rc::Rc::new(RefCell::new(vec![]));
    let seen = removed.clone();
    e.register_double(LIST_REMOVE_ITEM, move |e, a| {
        seen.borrow_mut().push((a[0], e.mem.u32(a[1])));
        Ret::default()
    });
    if stage == 0 {
        return args![cell, reference].to_vec();
    }

    e.call(0x0054_5360, &args![cell, reference]);

    e.set(cell, TESObjectCELL::pLoadedData, Ptr::NULL);
    args![cell, reference].to_vec()
}

fn prepare_models_of_the_references_are_prepared_and_made_opaque(e: &mut Engine) -> Vec<u32> {
    loaded_engine(e);
    e.register_double(REFERENCE_MODEL, |e, a| e.mem.u32(a[0] + 0x30).into_ret());
    e.register_double(loaded_fake(0x10), |e, a| e.mem.u32(a[0] + 0x30).into_ret());
    loaded_quiet(e, &[MODEL_PREPARE, SET_PROPERTY_FADE_ALPHA]);
    let model_off = loaded_object(e, 0x40);
    let model_on = loaded_object(e, 0x40);
    e.mem.set_u32(model_on + 0x30, 1);
    let reference = |e: &mut Engine, model: u32| {
        let at = e.mem.alloc(0x40);
        e.mem.set_u32(at + 0x30, model);
        at
    };
    let items = [
        0,
        reference(e, 0),
        reference(e, model_off),
        reference(e, model_on),
    ];
    let cell = reference_list_setup(e, &items);
    start_log(e);
    args![cell].to_vec()
}

fn prepare_aligned_allocation_aligns_and_remembers_the_distance(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    loaded_engine(e);
    manager_doubles(e);
    start_log(e);
    if stage == 0 {
        return args![16u32, 40u32].to_vec();
    }

    let aligned = e.call(0x0055_3320, &args![16u32, 40u32]).u32();

    let _ = loaded_calls_to(&calls(e), MEMORY_MANAGER_ALLOCATE);

    let _ = e.mem.u8(aligned - 1) as u32;

    let _ = e.call(0x0055_3300, &args![0xa0u32]).u32();

    args![4u32, 8u32].to_vec()
}

fn prepare_aligned_free_gives_back_the_original_block(e: &mut Engine) -> Vec<u32> {
    loaded_engine(e);
    manager_doubles(e);
    args![16u32, 24u32].to_vec()
}

fn prepare_seen_value_without_a_player_cell_is_zero(e: &mut Engine) -> Vec<u32> {
    loaded_engine(e);
    loaded_returns(e, REFERENCE_PARENT_CELL, 0);
    let position = e.mem.alloc(12);
    args![position].to_vec()
}

fn prepare_interior_seen_value_inside_a_tile_asks_one_section(e: &mut Engine) -> Vec<u32> {
    loaded_engine(e);
    let cell = e.new_object::<TESObjectCELL>();
    let (set, _asked) = seen_value_setup(e, cell, (3, 4), true);
    let sections = interior_sections(e, cell, [true, false, false, false]);
    let position = interior_position(e);
    set.borrow_mut().insert((sections[0], 3, 4));
    set.borrow_mut().insert((sections[0], 4, 5));
    set.borrow_mut().insert((sections[0], 3, 5));
    args![position].to_vec()
}

fn prepare_interior_seen_value_at_the_corner_of_a_tile_asks_four_sections(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    loaded_engine(e);
    let cell = e.new_object::<TESObjectCELL>();
    let (set, _asked) = seen_value_setup(e, cell, (15, 15), true);
    let sections = interior_sections(e, cell, [true; 4]);
    let position = interior_position(e);
    for query in [
        (sections[0], 15, 15),
        (sections[1], 15, 0),
        (sections[3], 0, 0),
    ] {
        set.borrow_mut().insert(query);
    }
    if stage == 0 {
        return args![position].to_vec();
    }

    e.call(0x0055_6870, &args![position]);

    let (_, _asked) = seen_value_setup(e, cell, (15, 15), true);
    let _ = interior_sections(e, cell, [true, true, false, false]);
    args![position].to_vec()
}

fn prepare_interior_seen_value_at_one_edge_asks_two_sections(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    loaded_engine(e);
    let cell = e.new_object::<TESObjectCELL>();
    let position = interior_position(e);

    let (_, _asked) = seen_value_setup(e, cell, (15, 2), true);
    let _sections = interior_sections(e, cell, [true, false, true, false]);
    if stage == 0 {
        return args![position].to_vec();
    }

    e.call(0x0055_6870, &args![position]);

    let (set, _asked) = seen_value_setup(e, cell, (2, 15), true);
    let sections = interior_sections(e, cell, [true, true, false, false]);
    set.borrow_mut().insert((sections[1], 3, 0));
    args![position].to_vec()
}

fn prepare_exterior_seen_value_counts_seen_bits_and_flagged_cells(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    loaded_engine(e);
    let cell = e.new_object::<TESObjectCELL>();
    loaded_returns(e, LOADED_CELL_GET_WORLD_SPACE, 0x7777);
    let (set, _asked) = seen_value_setup(e, cell, (3, 4), false);
    let (cells, ids) = exterior_cells(e, &[(2, 3)]);
    let seen_object = 0x6000u32;
    cells.seen.borrow_mut().insert(ids[0], seen_object);
    set.borrow_mut().insert((seen_object, 3, 5));
    set.borrow_mut().insert((seen_object, 4, 4));
    let position = exterior_position(e);
    if stage == 0 {
        return args![position].to_vec();
    }

    e.call(0x0055_6870, &args![position]);

    cells.seen.borrow_mut().clear();
    cells.flagged.borrow_mut().insert(ids[0]);
    args![position].to_vec()
}

fn prepare_exterior_seen_value_at_the_corner_asks_the_four_neighbour_cells(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    loaded_engine(e);
    let cell = e.new_object::<TESObjectCELL>();
    loaded_returns(e, LOADED_CELL_GET_WORLD_SPACE, 0x7777);
    let (set, _asked) = seen_value_setup(e, cell, (15, 15), false);
    let (cells, ids) = exterior_cells(e, &[(2, 3), (2, 4), (3, 3), (3, 4)]);

    cells.flagged.borrow_mut().insert(ids[0]);
    cells.flagged.borrow_mut().insert(ids[3]);
    cells.seen.borrow_mut().insert(ids[2], 0x6003);
    set.borrow_mut().insert((0x6003, 0, 15));
    let position = exterior_position(e);
    if stage == 0 {
        return args![position].to_vec();
    }

    e.call(0x0055_6870, &args![position]);

    let (_cells, _) = exterior_cells(e, &[(2, 3)]);
    args![position].to_vec()
}

fn prepare_exterior_seen_value_at_one_edge_asks_the_neighbour_cell(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    loaded_engine(e);
    let cell = e.new_object::<TESObjectCELL>();
    loaded_returns(e, LOADED_CELL_GET_WORLD_SPACE, 0x7777);
    let position = exterior_position(e);

    let (set, _asked) = seen_value_setup(e, cell, (15, 2), false);
    let (cells, ids) = exterior_cells(e, &[(2, 3), (3, 3)]);
    cells.seen.borrow_mut().insert(ids[0], 0x6001);
    cells.seen.borrow_mut().insert(ids[1], 0x6002);
    set.borrow_mut().insert((0x6002, 0, 3));
    if stage == 0 {
        return args![position].to_vec();
    }

    e.call(0x0055_6870, &args![position]);

    let (set, _asked) = seen_value_setup(e, cell, (2, 15), false);
    let (cells, ids) = exterior_cells(e, &[(2, 3), (2, 4)]);
    cells.seen.borrow_mut().insert(ids[0], 0x6001);
    cells.seen.borrow_mut().insert(ids[1], 0x6002);
    set.borrow_mut().insert((0x6002, 3, 0));
    if stage == 1 {
        return args![position].to_vec();
    }

    e.call(0x0055_6870, &args![position]);

    loaded_returns(e, LOADED_CELL_GET_WORLD_SPACE, 0);
    args![position].to_vec()
}

fn prepare_mask_selects_the_child_nodes_that_are_ray_tested(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    loaded_engine(e);
    let cell = e.new_object::<TESObjectCELL>();
    e.register_double(LOADED_CELL_CHILD_NODE, |_, a| (0x1000 + a[1]).into_ret());
    e.register_double(RAY_TEST_NODE, |_, a| u32::from(a[4] == 0x1007).into_ret());
    let object_pointer = e.mem.alloc(0x40);
    if stage == 0 {
        return args![cell, object_pointer, 7u32, 8u32, 10.0f32, 0x09u32].to_vec();
    }

    e.call(
        0x0055_3d00,
        &args![cell, object_pointer, 7u32, 8u32, 10.0f32, 0x09u32],
    );
    if stage == 1 {
        return args![cell, object_pointer, 7u32, 8u32, 10.0f32, 0x02u32].to_vec();
    }

    e.call(
        0x0055_3d00,
        &args![cell, object_pointer, 7u32, 8u32, 10.0f32, 0x02u32],
    );
    if stage == 2 {
        return args![cell, object_pointer, 7u32, 8u32, 10.0f32, 0x04u32].to_vec();
    }

    e.call(
        0x0055_3d00,
        &args![cell, object_pointer, 7u32, 8u32, 10.0f32, 0x04u32],
    );
    if stage == 3 {
        return args![cell, object_pointer, 7u32, 8u32, 10.0f32, 0x10u32].to_vec();
    }

    e.call(
        0x0055_3d00,
        &args![cell, object_pointer, 7u32, 8u32, 10.0f32, 0x10u32],
    );
    if stage == 4 {
        return args![cell, object_pointer, 7u32, 8u32, 10.0f32, 0x01u32].to_vec();
    }

    e.call(
        0x0055_3d00,
        &args![cell, object_pointer, 7u32, 8u32, 10.0f32, 0x01u32],
    );
    if stage == 5 {
        return args![cell, object_pointer, 7u32, 8u32, 10.0f32, 0x1fu32].to_vec();
    }

    e.call(
        0x0055_3d00,
        &args![cell, object_pointer, 7u32, 8u32, 10.0f32, 0x1fu32],
    );
    args![cell, object_pointer, 7u32, 8u32, 10.0f32, 0x00u32].to_vec()
}

fn prepare_releasing_the_statics(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let held = object(e).addr();
    e.set_global(STATIC_OBJECT, held);
    e.set_global(STATIC_RESET_WORD, 5u32);
    quiet(e, &[STATIC_RELEASE_HELPER]);
    let target = object_with_answer(e, 0x77);
    e.mem.set_u32(STATIC_POINTER_SLOT, target.addr());
    if stage == 0 {
        return ([]).to_vec();
    }

    e.call(0x0054_1c00, &[]);
    let _ = e.call_log.take().unwrap();

    e.set_global(STATIC_RESET_WORD, 5u32);
    e.mem.set_u32(STATIC_POINTER_SLOT, target.addr());
    ([]).to_vec()
}

fn prepare_creating_cell_data_replaces_the_old_data_by_kind(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    e.register_double(EXTERIOR_DATA_CONSTRUCT, |_, a| a[0].into_ret());
    e.register_double(INTERIOR_DATA_CONSTRUCT, |_, a| a[0].into_ret());
    let exterior = cell(e, false);
    let old = e.mem.alloc(0xc);
    e.set(exterior, TESObjectCELL::pCellData, Ptr::new(old));
    if stage == 0 {
        return args![exterior].to_vec();
    }

    e.call(0x0054_4630, &args![exterior]);
    let _log = take_log(e);
    let _fresh = e.get(exterior, TESObjectCELL::pCellData);

    let interior = cell(e, true);
    if stage == 1 {
        return args![interior].to_vec();
    }

    e.call(0x0054_4630, &args![interior]);
    let _ = take_log(e);
    let _ = e.get(interior, TESObjectCELL::pCellData);

    returns(e, ALLOCATE, 0);
    args![interior].to_vec()
}

fn prepare_activating_references_are_linked_after_the_last_one(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    wide_engine(e);
    let (cell, loaded) = loaded_cell(e, false);
    let (first, second, third) = (wide_object(e), wide_object(e), wide_object(e));
    let inserted = std::rc::Rc::new(RefCell::new(vec![]));
    let seen = inserted.clone();
    e.register_double(LIST_INSERT_AFTER, move |e, a| {
        seen.borrow_mut().push((a[0], e.mem.u32(a[1])));
        Ret::default()
    });

    if stage == 0 {
        return args![cell, first].to_vec();
    }

    e.call(0x0054_55c0, &args![cell, first]);
    let _ = take_log(e);

    if stage == 1 {
        return args![cell, first].to_vec();
    }

    e.call(0x0054_55c0, &args![cell, first]);

    let head = loaded.addr() + 0x54;
    e.mem.set_u32(head + 4, 0);
    if stage == 2 {
        return args![cell, second].to_vec();
    }

    e.call(0x0054_55c0, &args![cell, second]);

    let node = e.mem.alloc(8);
    e.mem.set_u32(node, third.addr());
    e.mem.set_u32(head + 4, node);
    inserted.borrow_mut().clear();
    if stage == 3 {
        return args![cell, second].to_vec();
    }

    e.call(0x0054_55c0, &args![cell, second]);

    e.set(cell, TESObjectCELL::pLoadedData, Ptr::NULL);
    args![cell, first].to_vec()
}

fn prepare_obstacles_are_removed_for_flagged_references_and_doors(e: &mut Engine) -> Vec<u32> {
    loaded_engine(e);
    let (cell, [_flagged, _door_flagged, _open_door, _open_sliding, _closed, _]) = obstacle_cell(e);
    start_log(e);
    args![cell].to_vec()
}

fn prepare_reference_owner_objects_are_called_for_the_references_of_form_type_0x25(
    e: &mut Engine,
) -> Vec<u32> {
    loaded_engine(e);

    let owner_target = reference_object(e);
    let owner = reference_object(e);
    e.mem.set_u32(owner + 0x38, owner_target);
    let calls_on_target = Rc::new(RefCell::new(vec![]));
    let recorder = calls_on_target.clone();
    e.register_double(loaded_fake(0x08), move |_, a| {
        recorder.borrow_mut().push(a.to_vec());
        Ret::default()
    });
    let make = |e: &mut Engine, form_type: u32, owner: u32, rejected: u32| {
        let at = reference_object(e);
        e.mem.set_u32(at + 0x34, owner);
        e.mem.set_u32(at + 0x3c, form_type);
        e.mem.set_u32(at + 0x40, rejected);
        at
    };
    let skipped_by_test = make(e, 0x25, owner, 1);
    let wrong_type = make(e, 0x24, owner, 0);
    let without_owner = make(e, 0x25, 0, 0);
    let working = make(e, 0x25, owner, 0);
    let cell = reference_list_setup(e, &[0, skipped_by_test, wrong_type, without_owner, working]);
    e.register_double(REFERENCE_TEST, |e, a| e.mem.u32(a[0] + 0x40).into_ret());
    e.register_double(REFERENCE_BASE_OBJECT, |_, a| a[0].into_ret());
    e.register_double(LOADED_FORM_TYPE, |e, a| e.mem.u32(a[0] + 0x3c).into_ret());
    start_log(e);
    args![cell].to_vec()
}

fn prepare_marker_registration_needs_loaded_data_a_reference_and_a_marker_form(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    wide_engine(e);
    let (cell, _) = loaded_cell(e, false);
    let (reference, _, _, _) = marker_reference(e);

    word(e, reference, IS_MARKER, 0);
    if stage == 0 {
        return args![cell, reference].to_vec();
    }

    e.call(0x0054_5740, &args![cell, reference]);
    if stage == 1 {
        return args![cell, reference].to_vec();
    }

    e.call(0x0054_5960, &args![cell, reference]);
    if stage == 2 {
        return args![cell, Ptr::<()>::NULL].to_vec();
    }

    e.call(0x0054_5740, &args![cell, Ptr::<()>::NULL]);
    if stage == 3 {
        return args![cell, Ptr::<()>::NULL].to_vec();
    }

    e.call(0x0054_5960, &args![cell, Ptr::<()>::NULL]);

    word(e, reference, IS_MARKER, 1);
    e.set(cell, TESObjectCELL::pLoadedData, Ptr::NULL);
    if stage == 4 {
        return args![cell, reference].to_vec();
    }

    e.call(0x0054_5740, &args![cell, reference]);
    args![cell, reference].to_vec()
}

fn prepare_the_node_of_a_marker_reference_is_cached_or_built(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    wide_engine(e);
    let (cell, _loaded) = loaded_cell(e, false);
    let (reference, _room, _, _) = marker_reference(e);
    let cached = wide_object(e);

    word(e, reference, CACHED_NODE, cached.addr());
    if stage == 0 {
        return args![cell, reference].to_vec();
    }

    let _result = e.call(0x0054_5960, &args![cell, reference]);

    let _log = take_log(e);

    word(e, reference, CACHED_NODE, 0);
    if stage == 1 {
        return args![cell, reference].to_vec();
    }

    let _ = e.call(0x0054_5960, &args![cell, reference]);

    let _ = take_log(e);

    e.register_double(MAP_GET_AT, |_, _| 1u32.into_ret());
    args![cell, reference].to_vec()
}

fn prepare_morph_walk_updates_every_node_with_a_controller(e: &mut Engine, stage: u32) -> Vec<u32> {
    loaded_engine(e);
    morph_doubles(e);
    e.set_global(UPDATE_TIME, 2.0f32);
    let array = e.mem.alloc(16);
    let root = loaded_object(e, 0x40);
    let child = loaded_object(e, 0x40);
    let controller = loaded_object(e, 0x40);
    e.mem.set_u32(array, 1);
    e.mem.set_u32(array + 4, child);
    e.mem.set_u32(root + 0x38, array);
    e.mem.set_u32(child + 0x3c, controller);
    e.register_double(loaded_fake(0x0c), |e, a| e.mem.u32(a[0] + 0x38).into_ret());

    e.register_double(NODE_GET_CONTROLLER, |e, a| {
        e.mem.u32(a[0] + 0x3c).into_ret()
    });
    start_log(e);
    if stage == 0 {
        return args![root].to_vec();
    }

    e.call(0x0055_2790, &args![root]);
    let _ = calls(e);

    start_log(e);
    args![0u32].to_vec()
}

fn prepare_addon_nodes_are_added_or_removed_for_references_with_a_3d(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    loaded_engine(e);
    e.register_double(REFERENCE_ADDON_TEST, |_, a| u32::from(a[1] == 2).into_ret());
    e.register_double(loaded_fake(0x1d0), |e, a| e.mem.u32(a[0] + 0x34).into_ret());
    e.register_double(loaded_fake(0x0c), |e, a| e.mem.u32(a[0] + 0x34).into_ret());
    loaded_quiet(e, &[ADD_ADDON_NODES, REMOVE_ADDON_NODES]);
    let node = loaded_object(e, 0x40);
    e.mem.set_u32(node + 0x34, 0xabc);
    let with_3d = loaded_object(e, 0x60);
    e.mem.set_u32(with_3d + 0x34, node);
    let without_3d = loaded_object(e, 0x60);
    let cell = reference_list_setup(e, &[0, without_3d, with_3d]);
    start_log(e);
    if stage == 0 {
        return args![cell, 1u32].to_vec();
    }

    e.call(0x0055_77b0, &args![cell, 1u32]);
    let _ = calls(e);

    start_log(e);
    args![cell, 0u32].to_vec()
}

fn prepare_the_loaded_data_members_are_destroyed_in_reverse_order(e: &mut Engine) -> Vec<u32> {
    wide_engine(e);
    let block = e.mem.alloc(LoadedCellData::SIZE);
    args![Ptr::<()>::new(block)].to_vec()
}

fn prepare_building_the_loaded_data_constructs_every_member(e: &mut Engine) -> Vec<u32> {
    wide_engine(e);
    let block = e.mem.alloc(LoadedCellData::SIZE);
    let loaded = Ptr::<()>::new(block);
    args![loaded].to_vec()
}

fn prepare_the_detach_preparation_clears_the_fade_and_detaches_type_6_nodes(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    loaded_engine(e);
    model_setup(e);
    e.set_global(LOD_FADE_VALUE, 1.5f32);
    let player = e.mem.alloc(0x40);
    e.set_global(DISTANCE_SOURCE_SINGLETON, player);
    let (type_six, _node_six) = model_reference(e, Some((6, 0.0)));
    let (other, _) = model_reference(e, Some((3, 900.0)));
    let (no_node, _) = model_reference(e, None);
    let cell = reference_list_setup(e, &[player, other, 0, no_node, type_six]);
    e.set(cell, TESObjectCELL::bFadingToHighDetail, true);
    e.set(cell, TESObjectCELL::bDisplayHighDetail, true);
    e.set(cell, TESObjectCELL::bFadingToLowDetail, true);
    start_log(e);
    if stage == 0 {
        return args![cell].to_vec();
    }

    e.call(0x0055_7c40, &args![cell]);
    let _ = calls(e);

    e.set(cell, TESObjectCELL::bFadingToLowDetail, false);
    args![cell].to_vec()
}

fn prepare_emittance_references_are_mapped_and_large_ones_listed(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    wide_engine(e);
    let (cell, loaded) = loaded_cell(e, false);
    let reference = wide_object(e);
    let node = wide_object(e);
    let form = object(e);
    word(e, reference, BASE_FORM, form.addr());
    answer(e, node, 0xc, 0x77);
    returns(e, FORM_GET_BOUND_SIZE, 0);
    let bound = |e: &mut Engine, size: f64| {
        e.register_double(FORM_GET_BOUND_SIZE, move |_, _| size.into_ret());
    };

    if stage == 0 {
        return args![cell, reference].to_vec();
    }

    e.call(0x0054_52c0, &args![cell, reference]);

    answer(e, reference, 0x1d0, node.addr());
    bound(e, 3000.0);
    if stage == 1 {
        return args![cell, reference].to_vec();
    }

    e.call(0x0054_52c0, &args![cell, reference]);
    let _ = take_log(e);

    bound(e, 3000.5);
    if stage == 2 {
        return args![cell, reference].to_vec();
    }

    e.call(0x0054_52c0, &args![cell, reference]);

    e.mem.set_u32(loaded.addr() + 4, 0);
    bound(e, f64::NAN);
    if stage == 3 {
        return args![cell, reference].to_vec();
    }

    e.call(0x0054_52c0, &args![cell, reference]);

    e.set(cell, TESObjectCELL::pLoadedData, Ptr::NULL);
    if stage == 4 {
        return args![cell, reference].to_vec();
    }

    e.call(0x0054_52c0, &args![cell, reference]);
    let (cell, _) = loaded_cell(e, false);
    args![cell, Ptr::<()>::NULL].to_vec()
}

fn prepare_init_statics_raises_a_setting_above_2048_variant_0(e: &mut Engine) -> Vec<u32> {
    let (value, _raised) = [
        (3000.0f32, true),
        (2048.0, false),
        (1000.0, false),
        (f32::NAN, false),
    ][0];

    engine(e);

    for (i, word) in [0x1111u32, 0x2222, 0x3333].iter().enumerate() {
        e.set_global(STATIC_SETTINGS_SOURCE + 4 * i as u32, *word);
    }
    e.set_global(STATIC_FLAG, 7u32);
    e.set_global(SETTING_LIMIT_DOUBLE, 2048.0f64);
    e.set_global(SETTING_LIMIT_FLOAT, 2048.0f32);

    let given = Rc::new(RefCell::new(vec![]));
    let seen = given.clone();
    e.register_double(STATIC_SETTING_BUILDER, move |e, a| {
        *seen.borrow_mut() = e.mem.bytes(a[0], 12);
        0x4444u32.into_ret()
    });
    let setting = e.mem.alloc(4);
    e.mem.set_f32(setting, value);
    returns(e, STATIC_SETTING_GET, setting);
    quiet(e, &[STATIC_SETTING_SET]);
    ([]).to_vec()
}

fn prepare_init_statics_raises_a_setting_above_2048_variant_1(e: &mut Engine) -> Vec<u32> {
    let (value, _raised) = [
        (3000.0f32, true),
        (2048.0, false),
        (1000.0, false),
        (f32::NAN, false),
    ][1];

    engine(e);

    for (i, word) in [0x1111u32, 0x2222, 0x3333].iter().enumerate() {
        e.set_global(STATIC_SETTINGS_SOURCE + 4 * i as u32, *word);
    }
    e.set_global(STATIC_FLAG, 7u32);
    e.set_global(SETTING_LIMIT_DOUBLE, 2048.0f64);
    e.set_global(SETTING_LIMIT_FLOAT, 2048.0f32);

    let given = Rc::new(RefCell::new(vec![]));
    let seen = given.clone();
    e.register_double(STATIC_SETTING_BUILDER, move |e, a| {
        *seen.borrow_mut() = e.mem.bytes(a[0], 12);
        0x4444u32.into_ret()
    });
    let setting = e.mem.alloc(4);
    e.mem.set_f32(setting, value);
    returns(e, STATIC_SETTING_GET, setting);
    quiet(e, &[STATIC_SETTING_SET]);
    ([]).to_vec()
}

fn prepare_init_statics_raises_a_setting_above_2048_variant_2(e: &mut Engine) -> Vec<u32> {
    let (value, _raised) = [
        (3000.0f32, true),
        (2048.0, false),
        (1000.0, false),
        (f32::NAN, false),
    ][2];

    engine(e);

    for (i, word) in [0x1111u32, 0x2222, 0x3333].iter().enumerate() {
        e.set_global(STATIC_SETTINGS_SOURCE + 4 * i as u32, *word);
    }
    e.set_global(STATIC_FLAG, 7u32);
    e.set_global(SETTING_LIMIT_DOUBLE, 2048.0f64);
    e.set_global(SETTING_LIMIT_FLOAT, 2048.0f32);

    let given = Rc::new(RefCell::new(vec![]));
    let seen = given.clone();
    e.register_double(STATIC_SETTING_BUILDER, move |e, a| {
        *seen.borrow_mut() = e.mem.bytes(a[0], 12);
        0x4444u32.into_ret()
    });
    let setting = e.mem.alloc(4);
    e.mem.set_f32(setting, value);
    returns(e, STATIC_SETTING_GET, setting);
    quiet(e, &[STATIC_SETTING_SET]);
    ([]).to_vec()
}

fn prepare_init_statics_raises_a_setting_above_2048_variant_3(e: &mut Engine) -> Vec<u32> {
    let (value, _raised) = [
        (3000.0f32, true),
        (2048.0, false),
        (1000.0, false),
        (f32::NAN, false),
    ][3];

    engine(e);

    for (i, word) in [0x1111u32, 0x2222, 0x3333].iter().enumerate() {
        e.set_global(STATIC_SETTINGS_SOURCE + 4 * i as u32, *word);
    }
    e.set_global(STATIC_FLAG, 7u32);
    e.set_global(SETTING_LIMIT_DOUBLE, 2048.0f64);
    e.set_global(SETTING_LIMIT_FLOAT, 2048.0f32);

    let given = Rc::new(RefCell::new(vec![]));
    let seen = given.clone();
    e.register_double(STATIC_SETTING_BUILDER, move |e, a| {
        *seen.borrow_mut() = e.mem.bytes(a[0], 12);
        0x4444u32.into_ret()
    });
    let setting = e.mem.alloc(4);
    e.mem.set_f32(setting, value);
    returns(e, STATIC_SETTING_GET, setting);
    quiet(e, &[STATIC_SETTING_SET]);
    ([]).to_vec()
}

fn prepare_save_to_buffer_writes_the_parts_the_buffer_asks_for(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    loaded_engine(e);
    let cell = e.new_object::<TESObjectCELL>();
    loaded_quiet(
        e,
        &[FORM_SAVE_TO_BUFFER, BUFFER_SAVE_STRING, BUFFER_SAVE_FORM_ID],
    );
    let saved_flags = Rc::new(RefCell::new(vec![]));
    let recorder = saved_flags.clone();
    e.register_double(BUFFER_SAVE_BYTES, move |e, a| {
        recorder.borrow_mut().push((a[2], a[3], e.mem.u8(a[1])));
        Ret::default()
    });
    let seen = loaded_object(e, 0x20);
    let seen_calls = Rc::new(RefCell::new(vec![]));
    let recorder = seen_calls.clone();
    e.register_double(loaded_fake(0x0c), move |_, a| {
        recorder.borrow_mut().push(a.to_vec());
        Ret::default()
    });
    loaded_returns(e, CELL_SEEN_DATA, seen);
    loaded_returns(e, TEXT_GET_STRING, 0x9000);
    loaded_returns(e, CELL_OWNER, 0x7001);
    e.set(cell, TESObjectCELL::cCellFlags, 0x41);
    e.set(cell, TESObjectCELL::cCellGameFlags, 0x03);
    let buffer = buffer_flag_doubles(e, 0xffff_ffff, 0);
    start_log(e);
    if stage == 0 {
        return args![cell, buffer].to_vec();
    }

    e.call(0x0055_5630, &args![cell, buffer]);
    let _ = calls(e);

    e.mem.set_u32(buffer + 0x17, 0);
    start_log(e);
    args![cell, buffer].to_vec()
}

fn prepare_obstacles_are_added_for_flagged_references_and_open_doors(e: &mut Engine) -> Vec<u32> {
    loaded_engine(e);
    let (cell, [_flagged, _door_flagged, _open_door, _open_sliding, _closed, _]) = obstacle_cell(e);
    start_log(e);
    args![cell].to_vec()
}

fn prepare_the_test_cell_is_rendered_from_24_orientations(e: &mut Engine) -> Vec<u32> {
    loaded_engine(e);
    let _ = render_setup(e);
    let config = render_config(e, 0, 0);
    let position = e.mem.alloc(16);
    start_log(e);
    args![0x1234u32, position, config].to_vec()
}

fn prepare_every_orientation_is_tried_even_after_a_failure(e: &mut Engine) -> Vec<u32> {
    loaded_engine(e);
    render_setup(e);
    let config = render_config(e, 0, 0);
    let products = Rc::new(RefCell::new(0u32));
    let counter = products.clone();
    e.register_double(MATRIX_PRODUCT, move |e, _| {
        *counter.borrow_mut() += 1;
        let failing = *counter.borrow() == 5;
        e.set_global(STATISTICS_SOURCES[0], if failing { 99_999u32 } else { 0 });
        Ret::default()
    });
    start_log(e);
    args![1u32, 0x100u32, config].to_vec()
}

fn prepare_load_from_buffer_reads_the_parts_the_buffer_asks_for(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    loaded_engine(e);
    let cell = e.new_object::<TESObjectCELL>();
    loaded_quiet(
        e,
        &[
            FORM_LOAD_FROM_BUFFER,
            CELL_SET_OWNER,
            EXTRA_LIST_SET_SEEN_DATA,
        ],
    );
    e.register_double(BUFFER_LOAD_BYTES, |e, a| {
        e.mem.set_u8(a[1], 0xff);
        Ret::default()
    });
    e.register_double(BUFFER_LOAD_STRING, |e, a| {
        e.mem.set_cstr(a[1], b"Foo");
        Ret::default()
    });
    e.register_double(BUFFER_LOAD_FORM_ID, |e, a| {
        e.mem.set_u32(a[1], 0x1234);
        Ret::default()
    });
    let names = Rc::new(RefCell::new(vec![]));
    let recorder = names.clone();
    e.register_double(FULL_NAME_SET, move |e, a| {
        recorder.borrow_mut().push((a[0], e.mem.cstr(a[1])));
        Ret::default()
    });
    let loads = Rc::new(RefCell::new(vec![]));
    let recorder = loads.clone();
    e.register_double(loaded_fake(0x14), move |_, a| {
        recorder.borrow_mut().push(a.to_vec());
        Ret::default()
    });
    loaded_returns(e, CELL_SEEN_DATA, 0);
    loaded_returns(e, LOADED_CELL_IS_INTERIOR, 0);
    e.register_double(OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(EXTERIOR_SEEN_DATA_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], LOADED_TEST_VTABLE);
        a[0].into_ret()
    });
    loaded_returns(e, CELL_EXTRA_DATA_LIST, 0x6100);
    e.set(cell, TESObjectCELL::cCellFlags, 0x01);
    let buffer = buffer_flag_doubles(e, 0xffff_ffff, 0);
    start_log(e);
    if stage == 0 {
        return args![cell, buffer].to_vec();
    }

    e.call(0x0055_5740, &args![cell, buffer]);
    let log = calls(e);

    let _ = loaded_calls_to(&log, EXTERIOR_SEEN_DATA_CONSTRUCT)[0][0];

    e.mem.set_u32(buffer + 0x17, 0);
    start_log(e);
    args![cell, buffer].to_vec()
}

fn prepare_the_fade_to_high_detail_finishes_the_nodes_that_qualify(e: &mut Engine) -> Vec<u32> {
    loaded_engine(e);
    model_setup(e);
    e.set_global(LOD_FADE_VALUE, 1.25f32);
    e.set_global(MODEL_DISTANCE_LIMIT, 599.9000244140625f64);
    let player = e.mem.alloc(0x40);
    e.set_global(DISTANCE_SOURCE_SINGLETON, player);
    let (type_six, _node_six) = model_reference(e, Some((6, 0.0)));
    let (far, _node_far) = model_reference(e, Some((3, 700.0)));
    let (near, _) = model_reference(e, Some((3, 500.0)));
    let (no_node, _) = model_reference(e, None);
    let no_model = e.mem.alloc(0x40);
    let cell = reference_list_setup(e, &[0, player, no_model, no_node, near, type_six, far]);
    e.set(cell, TESObjectCELL::bFadingToLowDetail, true);
    start_log(e);
    args![cell].to_vec()
}

fn prepare_saving_a_cell_in_a_master_file(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    array_doubles(e);
    quiet(e, &[FILE_ADD_FORM]);
    let _ = record_groups(e);
    let master = new_file(e, true);
    let cell = cell(e, false);
    e.mem.set_u32(cell.addr() + 0xc, 0x0100_00ab);

    e.mem.set_u32(cell.addr() + 0x84, master.addr());
    let reference = reference(e, 0, master, Ptr::NULL, 1);
    set_references(e, cell, &[reference]);
    if stage == 0 {
        return args![cell, master].to_vec();
    }

    e.call(0x0054_1e80, &args![cell, master]);
    let _ = e.call_log.take().unwrap();

    let elsewhere = new_file(e, false);
    e.mem.set_u32(cell.addr() + 0x84, elsewhere.addr());
    args![cell, master].to_vec()
}

fn prepare_saving_a_cell_depends_on_its_references(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    array_doubles(e);
    quiet(e, &[FILE_ADD_FORM, FILE_START_GROUP]);
    let target = new_file(e, false);
    let other = new_file(e, false);

    let cell = cell(e, false);
    let foreign = reference(e, 0, other, Ptr::NULL, 1);
    set_references(e, cell, &[foreign]);
    if stage == 0 {
        return args![cell, target].to_vec();
    }

    e.call(0x0054_1e80, &args![cell, target]);
    let _ = e.call_log.take().unwrap();

    let nowhere = reference(e, 0, Ptr::NULL, Ptr::NULL, 1);
    let cell2 = cell_with(e, false, &[foreign, nowhere]);
    if stage == 1 {
        return args![cell2, target].to_vec();
    }

    e.call(0x0054_1e80, &args![cell2, target]);

    let ours = reference(e, 0, target, Ptr::NULL, 1);
    let cell3 = cell_with(e, false, &[ours]);
    if stage == 2 {
        return args![cell3, target].to_vec();
    }

    e.call(0x0054_1e80, &args![cell3, target]);
    let cell4 = cell_with(e, false, &[foreign]);
    e.mem.set_u32(cell4.addr() + 8, 2);
    if stage == 3 {
        return args![cell4, target].to_vec();
    }

    e.call(0x0054_1e80, &args![cell4, target]);

    let deleted = cell_with(e, false, &[ours]);
    e.mem.set_u32(deleted.addr() + 8, 0x20);
    args![deleted, target].to_vec()
}

fn prepare_multibound_nodes_without_a_parent_are_attached_to_the_cells_child(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    scene_engine(e);
    let (cell, _) = loaded_cell(e, false);
    let parent = wide_object(e);
    let parent_address = parent.addr();
    e.register_double(CELL_CHILD_NODE, move |_, _a| parent_address.into_ret());
    let (free, taken, other_free) = (wide_object(e), wide_object(e), wide_object(e));
    word(e, taken, 0x18, 0x1234);
    let entries = Rc::new(RefCell::new(VecDeque::from(vec![
        free.addr(),
        taken.addr(),
        0,
        other_free.addr(),
    ])));
    returns(e, MAP_FIRST_POSITION, 1);
    let queue = entries.clone();
    e.register_double(MAP_GET_NEXT, move |e, a| {
        let node = queue.borrow_mut().pop_front().unwrap();
        e.mem.set_u32(a[3], node);
        e.mem.set_u32(a[1], u32::from(!queue.borrow().is_empty()));
        Ret::default()
    });
    if stage == 0 {
        return args![cell].to_vec();
    }

    e.call(0x0054_5a30, &args![cell]);
    let _ = take_log(e);

    e.register_double(CELL_CHILD_NODE, |_, _| 0u32.into_ret());
    if stage == 1 {
        return args![cell].to_vec();
    }

    e.call(0x0054_5a30, &args![cell]);

    e.register_double(CELL_CHILD_NODE, move |_, _| parent_address.into_ret());
    e.set(cell, TESObjectCELL::pLoadedData, Ptr::NULL);
    args![cell].to_vec()
}

fn prepare_save_size_sums_the_parts_for_the_flags(e: &mut Engine, stage: u32) -> Vec<u32> {
    loaded_engine(e);
    let (cell, _holder) = save_setup(e);
    loaded_returns(e, FORM_SAVE_SIZE, 3);
    loaded_returns(e, USE_SAVE_GAME_BLOCKS, 0);
    if stage == 0 {
        return args![cell, 0u32].to_vec();
    }

    e.call(0x0055_4b90, &args![cell, 0u32]);

    loaded_returns(e, USE_SAVE_GAME_BLOCKS, 1);
    let seen = loaded_object(e, 0x20);
    e.register_double(loaded_fake(0x08), |_, _a| 5u32.into_ret());
    loaded_returns(e, CELL_SEEN_DATA, seen);
    loaded_returns(e, TEXT_GET_STRING, 0x9000);
    loaded_returns(e, STRING_LENGTH, 7);
    start_log(e);
    let flags = 0x4000_0000u32 | 0x8000_0000 | 2 | 4 | 8;
    if stage == 1 {
        return args![cell, flags].to_vec();
    }

    e.call(0x0055_4b90, &args![cell, flags]);
    let _ = calls(e);

    let _ = e.global::<u32>(SAVE_GAME_POINTER);

    loaded_returns(e, FORM_SAVE_SIZE, 0xfffe);
    args![cell, 4u32].to_vec()
}

fn prepare_save_size_reports_what_it_added_when_the_trace_is_on(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    loaded_engine(e);
    let (cell, holder) = save_setup(e);
    loaded_returns(e, FORM_SAVE_SIZE, 3);
    loaded_returns(e, USE_SAVE_GAME_BLOCKS, 0);
    loaded_quiet(e, &[ERROR_REPORT]);
    e.mem.set_u8(holder, 1);

    loaded_returns(e, SAVING_FORM_INFO, 0);
    start_log(e);
    if stage == 0 {
        return args![cell, 8u32].to_vec();
    }

    e.call(0x0055_4b90, &args![cell, 8u32]);

    let info = e.mem.alloc(16);
    e.mem.set_u32(info, 0xf00d);
    e.mem.set_u32(info + 5, 0x1234_5678);
    loaded_returns(e, SAVING_FORM_INFO, info);
    let form = loaded_object(e, 0x20);
    loaded_returns(e, FORM_LOOK_UP, form);
    e.register_double(loaded_fake(0x130), |_, _| 0x7777u32.into_ret());
    start_log(e);
    args![cell, 8u32].to_vec()
}

fn prepare_cells_order_against_group_headers(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let world = world_with_key(e, 1);
    e.register_double(FORM_LOOK_UP, |e, a| {
        e.mem.u32(LOOKUP_TABLE + 4 * (a[0] & 0xf)).into_ret()
    });

    let exterior = ordered_cell(e, false, (0, 0), 0x105, world);
    let _ = ordered_cell(e, true, (0, 0), 0x105, Ptr::NULL);
    if stage == 0 {
        return args![exterior, Ptr::<()>::NULL].to_vec();
    }

    let bad = header(e, 7, 0);
    e.mem.set_u32(bad.addr(), 0x1234);
    args![exterior, bad].to_vec()
}

fn prepare_terrain_is_told_about_every_reference_of_an_exterior_scene(e: &mut Engine) -> Vec<u32> {
    loaded_engine(e);
    terrain_setup(e);
    let plain = e.mem.alloc(0x40);
    let hidden = e.mem.alloc(0x40);
    e.mem.set_u32(hidden + 0x30, 1);
    let cell = reference_list_setup(e, &[0, plain, hidden]);
    start_log(e);
    args![cell].to_vec()
}

fn prepare_terrain_is_left_alone_when_the_scene_or_the_reference_does_not_qualify_variant_0(
    e: &mut Engine,
) -> Vec<u32> {
    let reference_at = |e: &mut Engine| e.mem.alloc(0x40);
    let step = 0;

    loaded_engine(e);
    terrain_setup(e);
    match step {
        0 => loaded_returns(e, SCENE_CELL, 0x44),
        1 => loaded_returns(e, SCENE_WORLD_SPACE, 0),
        2 => loaded_returns(e, BASE_FORM_FLAG_40, 0),
        _ => loaded_returns(e, REFERENCE_WORLD_SPACE, 0),
    }
    let reference = reference_at(e);
    let cell = reference_list_setup(e, &[reference]);
    start_log(e);
    args![cell].to_vec()
}

fn prepare_terrain_is_left_alone_when_the_scene_or_the_reference_does_not_qualify_variant_1(
    e: &mut Engine,
) -> Vec<u32> {
    let reference_at = |e: &mut Engine| e.mem.alloc(0x40);
    let step = 1;

    loaded_engine(e);
    terrain_setup(e);
    match step {
        0 => loaded_returns(e, SCENE_CELL, 0x44),
        1 => loaded_returns(e, SCENE_WORLD_SPACE, 0),
        2 => loaded_returns(e, BASE_FORM_FLAG_40, 0),
        _ => loaded_returns(e, REFERENCE_WORLD_SPACE, 0),
    }
    let reference = reference_at(e);
    let cell = reference_list_setup(e, &[reference]);
    start_log(e);
    args![cell].to_vec()
}

fn prepare_terrain_is_left_alone_when_the_scene_or_the_reference_does_not_qualify_variant_2(
    e: &mut Engine,
) -> Vec<u32> {
    let reference_at = |e: &mut Engine| e.mem.alloc(0x40);
    let step = 2;

    loaded_engine(e);
    terrain_setup(e);
    match step {
        0 => loaded_returns(e, SCENE_CELL, 0x44),
        1 => loaded_returns(e, SCENE_WORLD_SPACE, 0),
        2 => loaded_returns(e, BASE_FORM_FLAG_40, 0),
        _ => loaded_returns(e, REFERENCE_WORLD_SPACE, 0),
    }
    let reference = reference_at(e);
    let cell = reference_list_setup(e, &[reference]);
    start_log(e);
    args![cell].to_vec()
}

fn prepare_terrain_is_left_alone_when_the_scene_or_the_reference_does_not_qualify_variant_3(
    e: &mut Engine,
) -> Vec<u32> {
    let reference_at = |e: &mut Engine| e.mem.alloc(0x40);
    let step = 3;

    loaded_engine(e);
    terrain_setup(e);
    match step {
        0 => loaded_returns(e, SCENE_CELL, 0x44),
        1 => loaded_returns(e, SCENE_WORLD_SPACE, 0),
        2 => loaded_returns(e, BASE_FORM_FLAG_40, 0),
        _ => loaded_returns(e, REFERENCE_WORLD_SPACE, 0),
    }
    let reference = reference_at(e);
    let cell = reference_list_setup(e, &[reference]);
    start_log(e);
    args![cell].to_vec()
}

fn prepare_init_item_of_an_initialized_cell_only_walks_the_children(e: &mut Engine) -> Vec<u32> {
    init_engine(e);
    let cell = init_cell(e, false, "Name");
    e.mem.set_u32(cell.addr() + 8, 0x8);
    args![cell].to_vec()
}

fn prepare_init_item_of_an_interior_warns_about_a_long_name_and_errors(e: &mut Engine) -> Vec<u32> {
    init_engine(e);
    let long_name = "N".repeat(40);
    let cell = init_cell(e, true, &long_name);
    e.mem.set_u32(ERRORS, 5);
    e.mem.set_u32(ERRORS_RAISED, 2);

    e.mem.set_u32(cell.addr() + 0xd8, 0x0100_0007);
    let template = object(e);
    e.mem.set_u32(LOOKED_UP, template.addr());
    e.mem.set_u32(TEMPLATE_CAST, template.addr());
    args![cell].to_vec()
}

fn prepare_init_item_of_an_exterior_names_its_world_and_missing_template(
    e: &mut Engine,
) -> Vec<u32> {
    init_engine(e);
    let cell = init_cell(e, false, "Goodsprings");
    let data = e.mem.alloc(12);
    e.mem.set_i32(data, 3);
    e.mem.set_i32(data + 4, -4);
    e.mem.set_u32(cell.addr() + 0x48, data);
    let world = object(e);
    e.mem.set_u32(world.addr() + 0xc, 0x55);
    let world_editor_id = text(e, "WastelandNV");
    e.mem
        .set_u32(world.addr() + EDITOR_ID_WORD, world_editor_id.addr());
    e.mem.set_u32(cell.addr() + 0xc0, world.addr());
    e.mem.set_u32(ERRORS_RAISED, 1);
    e.mem.set_u32(cell.addr() + 0xd8, 0x0100_0007);

    e.mem.set_u32(LOOKED_UP, 0x4000);
    e.mem.set_u32(TEMPLATE_CAST, 0);
    args![cell].to_vec()
}

fn prepare_init_item_of_an_exterior_without_a_world_space(e: &mut Engine) -> Vec<u32> {
    init_engine(e);
    let cell = init_cell(e, false, "Lost");
    let data = e.mem.alloc(12);
    e.mem.set_i32(data, 7);
    e.mem.set_i32(data + 4, 9);
    e.mem.set_u32(cell.addr() + 0x48, data);
    e.mem.set_u32(ERRORS_RAISED, 1);
    args![cell].to_vec()
}

fn prepare_init_item_without_errors_prints_nothing(e: &mut Engine, stage: u32) -> Vec<u32> {
    init_engine(e);
    let cell = init_cell(e, true, "Short");
    if stage == 0 {
        return args![cell].to_vec();
    }

    e.call(0x0054_2d40, &args![cell]);
    let _ = e.call_log.take().unwrap();

    init_engine(e);
    let cell = init_cell(e, true, &"N".repeat(33));
    args![cell].to_vec()
}

fn prepare_init_item_initializes_every_reference_and_follows_the_ones_that_move(
    e: &mut Engine,
) -> Vec<u32> {
    init_engine(e);
    let cell = init_cell(e, false, "Name");
    e.mem.set_u32(cell.addr() + 8, 0x8);
    let elsewhere = cell_with(e, false, &[]);
    let r1 = walked_reference(e, 0, cell.cast(), 0, 0.0);

    let r2 = walked_reference(e, 8, elsewhere.cast(), 0, 0.0);
    let r3 = walked_reference(e, 0, cell.cast(), 0, 0.0);
    set_references(e, cell, &[r1, r2, r3]);

    let node1 = cell.addr() + 0xac;
    let node2 = e.mem.u32(node1 + 4);
    let node3 = e.mem.u32(node2 + 4);
    e.mem.set_u32(SCRATCH, node1);
    e.mem.set_u32(SCRATCH + 4, node3);
    e.register_double(REFERENCE_PARENT_CELL, move |e, a| {
        let parent = e.mem.u32(a[0] + 0x78);
        if parent != e.mem.u32(SCRATCH + 8) {
            let (first, third) = (e.mem.u32(SCRATCH), e.mem.u32(SCRATCH + 4));
            e.mem.set_u32(first + 4, third);
        }
        parent.into_ret()
    });
    e.mem.set_u32(SCRATCH + 8, cell.addr());
    args![cell].to_vec()
}

fn prepare_init_item_derives_the_north_rotation_from_the_player_helper(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    init_engine(e);
    let cell = init_cell(e, true, "Name");
    e.mem.set_u32(cell.addr() + 8, 0x8);
    let helper = walked_reference(e, 8, cell.cast(), 0x1111, 1.5);
    let other = walked_reference(e, 8, cell.cast(), 0x2222, 9.0);
    set_references(e, cell, &[other, helper]);
    if stage == 0 {
        return args![cell].to_vec();
    }

    e.call(0x0054_2d40, &args![cell]);
    let _ = e.call_log.take().unwrap();

    init_engine(e);
    let cell = init_cell(e, false, "Name");
    e.mem.set_u32(cell.addr() + 8, 0x8);
    let helper = walked_reference(e, 8, cell.cast(), 0x1111, 1.5);
    set_references(e, cell, &[helper]);
    args![cell].to_vec()
}

fn prepare_init_item_initializes_the_nav_meshes(e: &mut Engine) -> Vec<u32> {
    init_engine(e);
    let cell = init_cell(e, false, "Name");
    e.mem.set_u32(cell.addr() + 8, 0x8);
    let array = e.mem.alloc(0x20);
    e.mem.set_u32(array + 8, 2);
    let mesh_a = object(e);
    let mesh_b = object(e);
    e.mem.set_u32(array + 0x10, mesh_a.addr());
    e.mem.set_u32(array + 0x14, mesh_b.addr());
    e.set(cell, TESObjectCELL::pNavMeshes, Ptr::new(array));
    args![cell].to_vec()
}

fn prepare_init_item_finishes_a_pending_save_game_load(e: &mut Engine) -> Vec<u32> {
    init_engine(e);
    let cell = init_cell(e, false, "Name");
    e.mem.set_u32(cell.addr() + 8, 0x8);

    let reads = Rc::new(RefCell::new(VecDeque::from([1u32, 0, 5])));
    let queue = reads.clone();
    e.register_double(GAME_FLAG_READ, move |_, _| {
        queue.borrow_mut().pop_front().unwrap_or(0).into_ret()
    });
    returns(e, GAME_FLAG_TEST, 1);
    args![cell].to_vec()
}

fn prepare_cells_build_the_header_of_their_group(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    e.set_global(EXTERIOR_PARENT_LABEL, 0xe0e0u32);
    e.set_global(INTERIOR_PARENT_LABEL, 0xa1a1u32);
    let world = world_with_key(e, 1);
    e.mem.set_u32(world.addr() + 0xc, 0x3c);
    let exterior = ordered_cell(e, false, (64, 0), 0x105, world);
    let interior = ordered_cell(e, true, (0, 0), 0x105, Ptr::NULL);

    let block_key = 2u32 << 16;
    let sub_key = 8u32 << 16;
    if stage == 0 {
        return args![exterior, Ptr::<()>::NULL, Ptr::<()>::NULL].to_vec();
    }

    e.call(
        0x0054_3f50,
        &args![exterior, Ptr::<()>::NULL, Ptr::<()>::NULL],
    );

    let out = e.mem.alloc(0x14);
    e.mem.write(out, &[0xee; 0x14]);
    if stage == 1 {
        return args![exterior, Ptr::<()>::new(out), Ptr::<()>::NULL].to_vec();
    }
    e.call(
        0x0054_3f50,
        &args![exterior, Ptr::<()>::new(out), Ptr::<()>::NULL],
    );

    let top = header(e, 0, 0xe0e0);
    let out = e.mem.alloc(0x14);
    e.mem.write(out, &[0xee; 0x14]);
    if stage == 2 {
        return args![exterior, Ptr::<()>::new(out), top].to_vec();
    }
    e.call(0x0054_3f50, &args![exterior, Ptr::<()>::new(out), top]);
    let wrong = header(e, 0, 0x1);
    let out = e.mem.alloc(0x14);
    e.mem.write(out, &[0xee; 0x14]);
    if stage == 3 {
        return args![exterior, Ptr::<()>::new(out), wrong].to_vec();
    }
    e.call(0x0054_3f50, &args![exterior, Ptr::<()>::new(out), wrong]);
    let children = header(e, 1, 0x3c);
    let out = e.mem.alloc(0x14);
    e.mem.write(out, &[0xee; 0x14]);
    if stage == 4 {
        return args![exterior, Ptr::<()>::new(out), children].to_vec();
    }
    e.call(0x0054_3f50, &args![exterior, Ptr::<()>::new(out), children]);
    let other_world = header(e, 1, 0x3d);
    let out = e.mem.alloc(0x14);
    e.mem.write(out, &[0xee; 0x14]);
    if stage == 5 {
        return args![exterior, Ptr::<()>::new(out), other_world].to_vec();
    }
    e.call(
        0x0054_3f50,
        &args![exterior, Ptr::<()>::new(out), other_world],
    );
    let blocks = header(e, 4, block_key);
    let out = e.mem.alloc(0x14);
    e.mem.write(out, &[0xee; 0x14]);
    if stage == 6 {
        return args![exterior, Ptr::<()>::new(out), blocks].to_vec();
    }
    e.call(0x0054_3f50, &args![exterior, Ptr::<()>::new(out), blocks]);
    let wrong_block = header(e, 4, 1);
    let out = e.mem.alloc(0x14);
    e.mem.write(out, &[0xee; 0x14]);
    if stage == 7 {
        return args![exterior, Ptr::<()>::new(out), wrong_block].to_vec();
    }
    e.call(
        0x0054_3f50,
        &args![exterior, Ptr::<()>::new(out), wrong_block],
    );

    e.mem.set_u32(exterior.addr() + 8, 0x400);
    let out = e.mem.alloc(0x14);
    e.mem.write(out, &[0xee; 0x14]);
    if stage == 8 {
        return args![exterior, Ptr::<()>::new(out), children].to_vec();
    }
    e.call(0x0054_3f50, &args![exterior, Ptr::<()>::new(out), children]);
    let out = e.mem.alloc(0x14);
    e.mem.write(out, &[0xee; 0x14]);
    if stage == 9 {
        return args![exterior, Ptr::<()>::new(out), blocks].to_vec();
    }
    e.call(0x0054_3f50, &args![exterior, Ptr::<()>::new(out), blocks]);

    let sub_blocks = header(e, 5, sub_key);
    let out = e.mem.alloc(0x14);
    e.mem.write(out, &[0xee; 0x14]);
    if stage == 10 {
        return args![exterior, Ptr::<()>::new(out), sub_blocks].to_vec();
    }
    e.call(
        0x0054_3f50,
        &args![exterior, Ptr::<()>::new(out), sub_blocks],
    );

    let out = e.mem.alloc(0x14);
    e.mem.write(out, &[0xee; 0x14]);
    if stage == 11 {
        return args![interior, Ptr::<()>::new(out), Ptr::<()>::NULL].to_vec();
    }
    e.call(
        0x0054_3f50,
        &args![interior, Ptr::<()>::new(out), Ptr::<()>::NULL],
    );
    let interior_top = header(e, 0, 0xa1a1);

    let out = e.mem.alloc(0x14);
    e.mem.write(out, &[0xee; 0x14]);
    if stage == 12 {
        return args![interior, Ptr::<()>::new(out), interior_top].to_vec();
    }
    e.call(
        0x0054_3f50,
        &args![interior, Ptr::<()>::new(out), interior_top],
    );
    let wrong_top = header(e, 0, 0xa1a2);
    let out = e.mem.alloc(0x14);
    e.mem.write(out, &[0xee; 0x14]);
    if stage == 13 {
        return args![interior, Ptr::<()>::new(out), wrong_top].to_vec();
    }
    e.call(
        0x0054_3f50,
        &args![interior, Ptr::<()>::new(out), wrong_top],
    );
    let interior_blocks = header(e, 2, 1);
    let out = e.mem.alloc(0x14);
    e.mem.write(out, &[0xee; 0x14]);
    if stage == 14 {
        return args![interior, Ptr::<()>::new(out), interior_blocks].to_vec();
    }
    e.call(
        0x0054_3f50,
        &args![interior, Ptr::<()>::new(out), interior_blocks],
    );
    let wrong_blocks = header(e, 2, 2);
    let out = e.mem.alloc(0x14);
    e.mem.write(out, &[0xee; 0x14]);
    if stage == 15 {
        return args![interior, Ptr::<()>::new(out), wrong_blocks].to_vec();
    }
    e.call(
        0x0054_3f50,
        &args![interior, Ptr::<()>::new(out), wrong_blocks],
    );
    let sub = header(e, 3, 6);
    let out = e.mem.alloc(0x14);
    e.mem.write(out, &[0xee; 0x14]);
    args![interior, Ptr::<()>::new(out), sub].to_vec()
}

fn prepare_releasing_the_loaded_data_clears_what_it_holds(e: &mut Engine, stage: u32) -> Vec<u32> {
    wide_engine(e);
    let (cell, loaded) = loaded_cell(e, false);

    let (data_a, data_b) = (wide_object(e), wide_object(e));
    word(e, data_a, 4, 2);
    word(e, data_b, 4, 3);
    let (node_a, node_b, node_c) = (wide_object(e), wide_object(e), wide_object(e));
    word(e, node_a, MULTI_BOUND_DATA, data_a.addr());
    word(e, node_b, MULTI_BOUND_DATA, data_b.addr());
    word(e, node_c, MULTI_BOUND_DATA, data_a.addr());
    let entries = std::rc::Rc::new(RefCell::new(VecDeque::from(vec![
        (0xa0u32, node_a.addr()),
        (0xb0, node_b.addr()),
        (0, node_c.addr()),
        (0xd0, 0),
    ])));
    returns(e, MAP_FIRST_POSITION, 1);
    let queue = entries.clone();
    e.register_double(MAP_GET_NEXT, move |e, a| {
        let (key, node) = queue.borrow_mut().pop_front().unwrap();
        e.mem.set_u32(a[2], key);
        e.mem.set_u32(a[3], node);
        e.mem.set_u32(a[1], u32::from(!queue.borrow().is_empty()));
        Ret::default()
    });
    e.register_double(WORD_AT_4, |e, a| e.mem.u32(a[0] + 4).into_ret());

    let node_3d = wide_object(e);
    let owner = wide_object(e);
    e.mem.set_u32(loaded.addr(), node_3d.addr());
    returns(e, WORD_AT_18, owner.addr());
    if stage == 0 {
        return args![cell].to_vec();
    }

    e.call(0x0054_5030, &args![cell]);
    let _log = take_log(e);

    let (cell, _loaded) = loaded_cell(e, false);
    returns(e, MAP_FIRST_POSITION, 0);
    if stage == 1 {
        return args![cell].to_vec();
    }

    e.call(0x0054_5030, &args![cell]);
    let _ = take_log(e);

    args![cell].to_vec()
}

fn prepare_queue_references_goes_through_the_marker_forms_first(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    loaded_engine(e);
    e.set_global(MARKER_FORM_FIRST, 0xaaa1u32);
    e.set_global(MARKER_FORM_SECOND, 0xaaa2u32);
    e.set_global(SCENE_SINGLETON, 0x9900u32);
    e.set_global(MODEL_LOADER_SINGLETON, 0x9a00u32);
    loaded_returns(e, CELL_PRIORITY, 0x55);
    e.register_double(REFERENCE_BASE_OBJECT, |e, a| {
        e.mem.u32(a[0] + 0x20).into_ret()
    });
    e.register_double(loaded_fake(0x1d0), |e, a| e.mem.u32(a[0] + 0x34).into_ret());
    e.register_double(REFERENCE_FLAG_TEST_A, |e, a| {
        e.mem.u32(a[0] + 0x44).into_ret()
    });
    e.register_double(REFERENCE_FLAG_TEST_B, |e, a| {
        e.mem.u32(a[0] + 0x48).into_ret()
    });
    e.register_double(REFERENCE_FLAG_TEST_C, |e, a| {
        e.mem.u32(a[0] + 0x4c).into_ret()
    });
    e.register_double(REFERENCE_TEST, |e, a| e.mem.u32(a[0] + 0x50).into_ret());
    loaded_quiet(e, &[MODEL_LOADER_QUEUE_REFERENCE]);
    let deferred = Rc::new(RefCell::new(vec![]));
    let recorder = deferred.clone();
    e.register_double(loaded_fake(0x1cc), move |_, a| {
        recorder.borrow_mut().push(a.to_vec());
        Ret::default()
    });

    let r1 = queue_reference(e, 0xaaa1, 0, [0, 0, 1, 0]);
    let r2 = queue_reference(e, 0x1, 0, [1, 0, 1, 0]);
    let r3 = queue_reference(e, 0x1, 5, [0, 1, 0, 0]);
    let r4 = queue_reference(e, 0xaaa2, 7, [1, 0, 0, 0]);
    let r5 = queue_reference(e, 0x1, 0, [0, 0, 0, 0]);
    let r6 = queue_reference(e, 0x1, 5, [0, 0, 0, 1]);
    let cell = reference_list_setup(e, &[r1, r2, r3, r4, r5, 0, r6]);
    start_log(e);
    if stage == 0 {
        return args![cell, 1u32].to_vec();
    }

    e.call(0x0055_71a0, &args![cell, 1u32]);
    let log = calls(e);

    let _queued: Vec<u32> = loaded_calls_to(&log, MODEL_LOADER_QUEUE_REFERENCE)
        .iter()
        .map(|call| call[1])
        .collect();

    for _call in loaded_calls_to(&log, MODEL_LOADER_QUEUE_REFERENCE) {}

    deferred.borrow_mut().clear();
    start_log(e);
    args![cell, 0u32].to_vec()
}

fn prepare_cells_save_in_a_fixed_order(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let world = world_with_key(e, 1);
    let interior = ordered_cell(e, true, (0, 0), 0x100, Ptr::NULL);
    let exterior = ordered_cell(e, false, (0, 0), 0x100, world);
    if stage == 0 {
        return args![interior, exterior].to_vec();
    }

    e.call(0x0054_3230, &args![interior, exterior]);
    if stage == 1 {
        return args![exterior, interior].to_vec();
    }

    e.call(0x0054_3230, &args![exterior, interior]);

    let later_world = world_with_key(e, 2);
    let in_later = ordered_cell(e, false, (0, 0), 0x100, later_world);
    if stage == 2 {
        return args![exterior, in_later].to_vec();
    }

    e.call(0x0054_3230, &args![exterior, in_later]);
    if stage == 3 {
        return args![in_later, exterior].to_vec();
    }

    e.call(0x0054_3230, &args![in_later, exterior]);

    let persistent = ordered_cell(e, false, (99, 99), 0x200, world);
    e.mem.set_u32(persistent.addr() + 8, 0x400);
    if stage == 4 {
        return args![persistent, exterior].to_vec();
    }

    e.call(0x0054_3230, &args![persistent, exterior]);
    if stage == 5 {
        return args![exterior, persistent].to_vec();
    }

    e.call(0x0054_3230, &args![exterior, persistent]);

    let near = ordered_cell(e, false, (0, 0), 0x100, world);
    let other_block = ordered_cell(e, false, (64, 0), 0x050, world);
    if stage == 6 {
        return args![near, other_block].to_vec();
    }

    e.call(0x0054_3230, &args![near, other_block]);
    if stage == 7 {
        return args![other_block, near].to_vec();
    }

    e.call(0x0054_3230, &args![other_block, near]);
    let other_sub_block = ordered_cell(e, false, (8, 0), 0x050, world);
    if stage == 8 {
        return args![near, other_sub_block].to_vec();
    }

    e.call(0x0054_3230, &args![near, other_sub_block]);
    if stage == 9 {
        return args![other_sub_block, near].to_vec();
    }

    e.call(0x0054_3230, &args![other_sub_block, near]);
    let same_place = ordered_cell(e, false, (1, 1), 0x300, world);
    if stage == 10 {
        return args![near, same_place].to_vec();
    }

    e.call(0x0054_3230, &args![near, same_place]);
    if stage == 11 {
        return args![same_place, near].to_vec();
    }

    e.call(0x0054_3230, &args![same_place, near]);

    let twin = ordered_cell(e, false, (1, 1), 0x100, world);
    if stage == 12 {
        return args![near, twin].to_vec();
    }

    e.call(0x0054_3230, &args![near, twin]);

    let first = ordered_cell(e, true, (0, 0), 0x1_0001, Ptr::NULL);
    let second = ordered_cell(e, true, (0, 0), 0x1_0002, Ptr::NULL);
    if stage == 13 {
        return args![first, second].to_vec();
    }

    e.call(0x0054_3230, &args![first, second]);
    args![second, first].to_vec()
}

fn prepare_a_form_that_does_not_cast_to_a_cell_is_not_after_it(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let cell = ordered_cell(e, false, (0, 0), 1, Ptr::NULL);
    let other = ordered_cell(e, false, (0, 0), 2, Ptr::NULL);
    e.register_double(RT_DYNAMIC_CAST, |_, _| 0u32.into_ret());
    args![cell, other].to_vec()
}

fn prepare_cells_order_against_forms_of_other_types(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let world = world_with_key(e, 1);
    let cell = ordered_cell(e, false, (0, 0), 1, world);

    let owned = object(e);
    e.mem.set_u8(owned.addr() + 4, 0x3a);
    e.mem.set_u32(owned.addr() + SLOT_ZERO_RESULT, cell.addr());
    if stage == 0 {
        return args![cell, owned].to_vec();
    }

    e.call(0x0054_3230, &args![cell, owned]);
    let owner = ordered_cell(e, false, (0, 0), 1, world);
    e.mem.set_u32(owner.addr() + KEY, 5);
    e.mem.set_u32(cell.addr() + KEY, 2);
    e.mem.set_u32(owned.addr() + SLOT_ZERO_RESULT, owner.addr());
    if stage == 1 {
        return args![cell, owned].to_vec();
    }

    e.call(0x0054_3230, &args![cell, owned]);
    e.mem.set_u32(cell.addr() + KEY, 9);
    if stage == 2 {
        return args![cell, owned].to_vec();
    }

    e.call(0x0054_3230, &args![cell, owned]);
    let form_type = [0x3b, 0x3f, 0x40, 0x42, 0x43, 0x69][0];

    e.mem.set_u8(owned.addr() + 4, form_type);
    e.mem.set_u32(owned.addr() + SLOT_ZERO_RESULT, cell.addr());
    if stage == 3 {
        return args![cell, owned].to_vec();
    }

    e.call(0x0054_3230, &args![cell, owned]);

    let form_type = [0x3b, 0x3f, 0x40, 0x42, 0x43, 0x69][1];

    e.mem.set_u8(owned.addr() + 4, form_type);
    e.mem.set_u32(owned.addr() + SLOT_ZERO_RESULT, cell.addr());
    if stage == 4 {
        return args![cell, owned].to_vec();
    }

    e.call(0x0054_3230, &args![cell, owned]);

    let form_type = [0x3b, 0x3f, 0x40, 0x42, 0x43, 0x69][2];

    e.mem.set_u8(owned.addr() + 4, form_type);
    e.mem.set_u32(owned.addr() + SLOT_ZERO_RESULT, cell.addr());
    if stage == 5 {
        return args![cell, owned].to_vec();
    }

    e.call(0x0054_3230, &args![cell, owned]);

    let form_type = [0x3b, 0x3f, 0x40, 0x42, 0x43, 0x69][3];

    e.mem.set_u8(owned.addr() + 4, form_type);
    e.mem.set_u32(owned.addr() + SLOT_ZERO_RESULT, cell.addr());
    if stage == 6 {
        return args![cell, owned].to_vec();
    }

    e.call(0x0054_3230, &args![cell, owned]);

    let form_type = [0x3b, 0x3f, 0x40, 0x42, 0x43, 0x69][4];

    e.mem.set_u8(owned.addr() + 4, form_type);
    e.mem.set_u32(owned.addr() + SLOT_ZERO_RESULT, cell.addr());
    if stage == 7 {
        return args![cell, owned].to_vec();
    }

    e.call(0x0054_3230, &args![cell, owned]);

    let form_type = [0x3b, 0x3f, 0x40, 0x42, 0x43, 0x69][5];

    e.mem.set_u8(owned.addr() + 4, form_type);
    e.mem.set_u32(owned.addr() + SLOT_ZERO_RESULT, cell.addr());
    if stage == 8 {
        return args![cell, owned].to_vec();
    }

    e.call(0x0054_3230, &args![cell, owned]);

    let marker = object(e);
    e.mem.set_u8(marker.addr() + 4, 0x41);
    e.mem.set_u32(marker.addr() + KEY, 3);
    let interior = ordered_cell(e, true, (0, 0), 1, Ptr::NULL);
    if stage == 9 {
        return args![interior, marker].to_vec();
    }

    e.call(0x0054_3230, &args![interior, marker]);
    if stage == 10 {
        return args![cell, marker].to_vec();
    }

    e.call(0x0054_3230, &args![cell, marker]);
    let late_world = world_with_key(e, 4);
    let late_cell = ordered_cell(e, false, (0, 0), 1, late_world);
    if stage == 11 {
        return args![late_cell, marker].to_vec();
    }

    e.call(0x0054_3230, &args![late_cell, marker]);

    let other = object(e);
    e.mem.set_u8(other.addr() + 4, 0x10);
    returns(e, FORM_COMPARE_FALLBACK, 1);
    args![cell, other].to_vec()
}

fn prepare_comparing_cells_finds_every_kind_of_difference_variant_0(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let interior = [false, true][0];

    let (this, source) = copy_pair(e, interior);
    quiet(e, &[FORM_COMPARE_ALL_COMPONENTS, EXTRA_LIST_COMPARE_LIST]);
    let size = if interior { 0x2c } else { 0xc };

    let from = e.mem.u32(source.addr() + 0x48);
    let to = e.mem.u32(this.addr() + 0x48);
    let bytes = e.mem.bytes(from, size);
    e.mem.write(to, &bytes);
    for (offset, width) in [(0x24u32, 1u32), (0x50, 4), (0xd8, 4), (0xdc, 4)] {
        let value = e.mem.bytes(source.addr() + offset, width);
        e.mem.write(this.addr() + offset, &value);
    }
    if stage == 0 {
        return args![this, source].to_vec();
    }

    e.call(0x0054_3c50, &args![this, source]);

    let flags = e.mem.u8(this.addr() + 0x24);
    e.mem.set_u8(this.addr() + 0x24, flags ^ 0x40);
    if stage == 1 {
        return args![this, source].to_vec();
    }

    e.call(0x0054_3c50, &args![this, source]);
    e.mem.set_u8(this.addr() + 0x24, flags);
    e.mem.set_u32(this.addr() + 0xdc, 0x44);
    if stage == 2 {
        return args![this, source].to_vec();
    }

    e.call(0x0054_3c50, &args![this, source]);
    e.mem.set_u32(this.addr() + 0xdc, 0x33);
    e.mem.set_u32(this.addr() + 0xd8, 0x7001);
    if stage == 3 {
        return args![this, source].to_vec();
    }

    e.call(0x0054_3c50, &args![this, source]);
    e.mem.set_u32(this.addr() + 0xd8, 0x7000);
    e.mem.set_f32(this.addr() + 0x50, 1.0);
    if stage == 4 {
        return args![this, source].to_vec();
    }

    e.call(0x0054_3c50, &args![this, source]);
    e.mem.set_f32(this.addr() + 0x50, f32::NAN);
    e.mem.set_f32(source.addr() + 0x50, f32::NAN);
    if stage == 5 {
        return args![this, source].to_vec();
    }

    e.call(0x0054_3c50, &args![this, source]);
    e.mem.set_f32(this.addr() + 0x50, 42.5);
    e.mem.set_f32(source.addr() + 0x50, 42.5);
    if stage == 6 {
        return args![this, source].to_vec();
    }

    e.call(0x0054_3c50, &args![this, source]);
    e.mem.set_u8(to, e.mem.u8(to) ^ 1);
    if stage == 7 {
        return args![this, source].to_vec();
    }

    e.call(0x0054_3c50, &args![this, source]);
    e.mem.set_u8(to, e.mem.u8(to) ^ 1);

    e.mem.set_u32(this.addr() + 0x48, 0);
    if stage == 8 {
        return args![this, source].to_vec();
    }

    e.call(0x0054_3c50, &args![this, source]);
    e.mem.set_u32(this.addr() + 0x48, to);
    returns(e, FORM_COMPARE_ALL_COMPONENTS, 1);
    if stage == 9 {
        return args![this, source].to_vec();
    }

    e.call(0x0054_3c50, &args![this, source]);
    returns(e, FORM_COMPARE_ALL_COMPONENTS, 0);
    returns(e, EXTRA_LIST_COMPARE_LIST, 1);
    if stage == 10 {
        return args![this, source].to_vec();
    }

    e.call(0x0054_3c50, &args![this, source]);
    returns(e, EXTRA_LIST_COMPARE_LIST, 0);

    e.mem.set_u32(SCRATCH + 0x40, 1);
    if stage == 11 {
        return args![this, source].to_vec();
    }

    e.call(0x0054_3c50, &args![this, source]);
    e.mem.set_u32(SCRATCH + 0x40, 0);

    e.register_double(RT_DYNAMIC_CAST, |_, _| 0u32.into_ret());
    args![this, source].to_vec()
}

fn prepare_comparing_cells_finds_every_kind_of_difference_variant_1(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let interior = [false, true][1];

    let (this, source) = copy_pair(e, interior);
    quiet(e, &[FORM_COMPARE_ALL_COMPONENTS, EXTRA_LIST_COMPARE_LIST]);
    let size = if interior { 0x2c } else { 0xc };

    let from = e.mem.u32(source.addr() + 0x48);
    let to = e.mem.u32(this.addr() + 0x48);
    let bytes = e.mem.bytes(from, size);
    e.mem.write(to, &bytes);
    for (offset, width) in [(0x24u32, 1u32), (0x50, 4), (0xd8, 4), (0xdc, 4)] {
        let value = e.mem.bytes(source.addr() + offset, width);
        e.mem.write(this.addr() + offset, &value);
    }
    if stage == 0 {
        return args![this, source].to_vec();
    }

    e.call(0x0054_3c50, &args![this, source]);

    let flags = e.mem.u8(this.addr() + 0x24);
    e.mem.set_u8(this.addr() + 0x24, flags ^ 0x40);
    if stage == 1 {
        return args![this, source].to_vec();
    }

    e.call(0x0054_3c50, &args![this, source]);
    e.mem.set_u8(this.addr() + 0x24, flags);
    e.mem.set_u32(this.addr() + 0xdc, 0x44);
    if stage == 2 {
        return args![this, source].to_vec();
    }

    e.call(0x0054_3c50, &args![this, source]);
    e.mem.set_u32(this.addr() + 0xdc, 0x33);
    e.mem.set_u32(this.addr() + 0xd8, 0x7001);
    if stage == 3 {
        return args![this, source].to_vec();
    }

    e.call(0x0054_3c50, &args![this, source]);
    e.mem.set_u32(this.addr() + 0xd8, 0x7000);
    e.mem.set_f32(this.addr() + 0x50, 1.0);
    if stage == 4 {
        return args![this, source].to_vec();
    }

    e.call(0x0054_3c50, &args![this, source]);
    e.mem.set_f32(this.addr() + 0x50, f32::NAN);
    e.mem.set_f32(source.addr() + 0x50, f32::NAN);
    if stage == 5 {
        return args![this, source].to_vec();
    }

    e.call(0x0054_3c50, &args![this, source]);
    e.mem.set_f32(this.addr() + 0x50, 42.5);
    e.mem.set_f32(source.addr() + 0x50, 42.5);
    if stage == 6 {
        return args![this, source].to_vec();
    }

    e.call(0x0054_3c50, &args![this, source]);
    e.mem.set_u8(to, e.mem.u8(to) ^ 1);
    if stage == 7 {
        return args![this, source].to_vec();
    }

    e.call(0x0054_3c50, &args![this, source]);
    e.mem.set_u8(to, e.mem.u8(to) ^ 1);

    e.mem.set_u32(this.addr() + 0x48, 0);
    if stage == 8 {
        return args![this, source].to_vec();
    }

    e.call(0x0054_3c50, &args![this, source]);
    e.mem.set_u32(this.addr() + 0x48, to);
    returns(e, FORM_COMPARE_ALL_COMPONENTS, 1);
    if stage == 9 {
        return args![this, source].to_vec();
    }

    e.call(0x0054_3c50, &args![this, source]);
    returns(e, FORM_COMPARE_ALL_COMPONENTS, 0);
    returns(e, EXTRA_LIST_COMPARE_LIST, 1);
    if stage == 10 {
        return args![this, source].to_vec();
    }

    e.call(0x0054_3c50, &args![this, source]);
    returns(e, EXTRA_LIST_COMPARE_LIST, 0);

    e.mem.set_u32(SCRATCH + 0x40, 1);
    if stage == 11 {
        return args![this, source].to_vec();
    }

    e.call(0x0054_3c50, &args![this, source]);
    e.mem.set_u32(SCRATCH + 0x40, 0);

    e.register_double(RT_DYNAMIC_CAST, |_, _| 0u32.into_ret());
    args![this, source].to_vec()
}

fn prepare_destructor_releases_everything_of_a_live_exterior_cell(e: &mut Engine) -> Vec<u32> {
    let cell = destructor_engine(e);
    let _ = e.get(cell, TESObjectCELL::pCellLand);
    let _ = e.get(cell, TESObjectCELL::pNavMeshes);
    let _ = Ptr::<()>::new(e.mem.u32(SCRATCH));
    let _ = e.get(cell, TESObjectCELL::pWorldSpace);
    let _ = e.get(cell, TESObjectCELL::pCellData);
    args![cell].to_vec()
}

fn prepare_destructor_skips_the_release_work_for_a_flagged_form(e: &mut Engine) -> Vec<u32> {
    let cell = destructor_engine(e);
    e.mem.set_u32(cell.addr() + 8, 0x4000);

    let loader = e.global::<u32>(LOADER_STATE_POINTER);
    e.mem.set_u8(loader + 0x61d, 1);
    args![cell].to_vec()
}

fn prepare_destructor_without_a_world_space_does_not_release_the_cell(e: &mut Engine) -> Vec<u32> {
    let cell = destructor_engine(e);
    e.set(cell, TESObjectCELL::pWorldSpace, Ptr::NULL);
    args![cell].to_vec()
}

fn prepare_saving_references_filters_sorts_and_saves(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    array_doubles(e);
    let target = new_file(e, false);
    let other = new_file(e, false);
    let master = new_file(e, true);
    let none = Ptr::NULL;

    let r_a = reference(e, 0, target, none, 3);
    let r_b = reference(e, 0, target, none, 1);
    let r_deleted_master = reference(e, 0x20, target, master, 2);
    let r_other_flag2 = reference(e, 2, other, none, 0);

    let r_4000 = reference(e, 0x4000, target, none, 9);
    let r_deleted_other = reference(e, 0x20, target, other, 9);
    let r_other = reference(e, 0, other, none, 9);
    let r_persistent = reference(e, 0x800, target, none, 9);
    let cell = cell(e, false);
    set_references(
        e,
        cell,
        &[
            r_a,
            r_4000,
            r_b,
            r_deleted_other,
            r_other,
            r_persistent,
            r_deleted_master,
            r_other_flag2,
        ],
    );
    if stage == 0 {
        return args![cell, target].to_vec();
    }

    e.call(0x0054_2040, &args![cell, target]);
    let log = e.call_log.take().unwrap();
    let _saved: Vec<Vec<u32>> = calls_to(&log, FORM_SAVE_TO_FILE);

    let seq = sequence(&log);
    let _ = seq.iter().position(|a| *a == LOCK_ENTER).unwrap();
    let _ = seq.iter().position(|a| *a == LOCK_LEAVE).unwrap();
    let _ = seq.iter().position(|a| *a == NI_ARRAY_COMPACT).unwrap();
    let _ = seq.iter().position(|a| *a == FORM_SAVE_TO_FILE).unwrap();

    let interior = cell_interior_with(e, &[r_persistent]);
    args![interior, target].to_vec()
}

fn prepare_duplicating_an_interior_gives_nothing(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let cell = cell(e, true);
    args![cell, 0u32, 7u32].to_vec()
}

fn prepare_duplicating_an_exterior_cell_duplicates_land_nav_meshes_and_references(
    e: &mut Engine,
) -> Vec<u32> {
    duplicate_engine(e);
    let cell = cell(e, false);
    let new_cell = with_duplicate(e, cell.cast());

    let land = object(e);
    e.set(cell, TESObjectCELL::pCellLand, land);
    let _ = with_duplicate(e, land);

    let array = e.mem.alloc(0x20);
    e.mem.set_u32(array + 8, 2);
    let mesh = object(e);
    let deleted_mesh = object(e);
    e.mem.set_u32(deleted_mesh.addr() + 8, 0x20);
    e.mem.set_u32(array + 0x10, mesh.addr());
    e.mem.set_u32(array + 0x14, deleted_mesh.addr());
    e.set(cell, TESObjectCELL::pNavMeshes, Ptr::new(array));
    let _ = with_duplicate(e, mesh);
    let new_array = e.mem.alloc(0x10);

    e.register_double(ALLOCATE, move |_, _| new_array.into_ret());

    let kept = reference(e, 0, Ptr::NULL, Ptr::NULL, 0);
    let _ = with_duplicate(e, kept);
    let flagged = reference(e, 0x4000, Ptr::NULL, Ptr::NULL, 0);
    let persistent = reference(e, 0x800, Ptr::NULL, Ptr::NULL, 0);
    let kept2 = reference(e, 0, Ptr::NULL, Ptr::NULL, 0);
    let _ = with_duplicate(e, kept2);
    set_references(e, cell, &[kept, flagged, persistent, kept2]);

    e.mem.set_u32(new_cell.addr() + 8, 0x400);
    args![cell, 0u32, 7u32].to_vec()
}

fn prepare_duplicating_a_persistent_exterior_cell_keeps_persistent_references(
    e: &mut Engine,
) -> Vec<u32> {
    duplicate_engine(e);
    let cell = cell(e, false);
    e.mem.set_u32(cell.addr() + 8, 0x400);
    let _ = with_duplicate(e, cell.cast());
    let persistent = reference(e, 0x800, Ptr::NULL, Ptr::NULL, 0);
    let _ = with_duplicate(e, persistent);
    set_references(e, cell, &[persistent]);
    args![cell, 0u32, 0u32].to_vec()
}

fn prepare_saving_the_interior_record(e: &mut Engine) -> Vec<u32> {
    save_engine(e);
    returns(e, ENDIAN_SWAP_ENABLED, 1);
    returns(e, EXTRA_LIST_GET_IMPACT_SWAP, 0x6000);
    let cell = cell(e, true);
    e.set(cell, TESObjectCELL::cCellFlags, 0x81);
    let data = e.mem.alloc(0x2c);
    e.set(cell, TESObjectCELL::pCellData, Ptr::new(data));
    let template = object(e);
    e.mem.set_u32(template.addr() + 0xc, 0xab);
    e.set(cell, TESObjectCELL::pLightingTemplate, template);
    e.set(cell, TESObjectCELL::iLightingTemplateInheritanceFlags, 0x9f);
    e.set(cell, TESObjectCELL::fWaterHeight, 12.5);
    args![cell].to_vec()
}

fn prepare_saving_the_exterior_record(e: &mut Engine, stage: u32) -> Vec<u32> {
    save_engine(e);
    let cell = cell(e, false);
    let data = e.mem.alloc(0xc);
    e.set(cell, TESObjectCELL::pCellData, Ptr::new(data));
    if stage == 0 {
        return args![cell].to_vec();
    }

    e.call(0x0054_1ce0, &args![cell]);
    let _ = e.call_log.take().unwrap();

    returns(e, ENDIAN_SWAP_ENABLED, 1);
    args![cell].to_vec()
}

fn prepare_the_water_height_at_a_position_takes_the_highest_containing_reference(
    e: &mut Engine,
) -> Vec<u32> {
    scene_engine(e);

    e.register_double(NODE_CHILD_AT, |e, a| e.mem.u32(a[0] + 0x7c).into_ret());
    e.register_double(CELL_LOADED_DATA, |e, a| e.mem.u32(a[0] + 0xc4).into_ret());
    e.register_double(REFERENCE_ROTATION, |_, a| (a[0] + 0x24).into_ret());
    e.register_double(PRIMITIVE_PART, |_, a| (a[0] + 0xc).into_ret());
    e.register_double(WORLD_SPACE_WATER_HEIGHT, |_, _| Ret {
        st0: 10.0,
        ..Ret::default()
    });

    let asked = Rc::new(RefCell::new(vec![]));
    let record = asked.clone();
    e.register_double(wide(0x108), move |e, a| {
        record
            .borrow_mut()
            .push((e.mem.f32(a[1]), e.mem.f32(a[1] + 4), e.mem.f32(a[1] + 8)));
        e.mem.u32(a[0] + SLOT_ANSWERS + 0x108).into_ret()
    });
    let (cell, loaded) = loaded_cell(e, false);
    e.mem.set_u8(cell.addr() + 0x24, 2);
    e.set(cell, TESObjectCELL::fWaterHeight, f32::MAX);
    let world = wide_object(e);
    e.set(cell, TESObjectCELL::pWorldSpace, world);

    let (low, _, low_primitive) = water_reference(e, true, 20.0);
    answer(e, low_primitive, 0x8c, 1);
    e.mem.set_f32(low_primitive.addr() + 0x14, 7.5);
    let (outside, _, _) = water_reference(e, false, 99.0);
    let (high, _, high_primitive) = water_reference(e, true, 35.0);
    answer(e, high_primitive, 0x8c, 2);
    e.mem.set_f32(high_primitive.addr() + 0x14, 8.5);
    let (lower, _, _) = water_reference(e, true, 5.0);
    fill_list(e, loaded.addr() + 0x5c, &[low, outside, high, lower]);

    let position = e.mem.alloc(12);
    e.mem.set_f32(position, 1.0);
    e.mem.set_f32(position + 4, 2.0);
    e.mem.set_f32(position + 8, 3.0);
    let height = e.mem.alloc(4);
    args![cell, position, height].to_vec()
}

fn prepare_the_water_height_at_a_position_without_water_references(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    scene_engine(e);
    e.register_double(CELL_LOADED_DATA, |e, a| e.mem.u32(a[0] + 0xc4).into_ret());
    e.register_double(WORLD_SPACE_WATER_HEIGHT, |_, _| Ret {
        st0: 10.0,
        ..Ret::default()
    });
    let position = e.mem.alloc(12);
    let height = e.mem.alloc(4);

    let interior = cell(e, true);
    e.mem.set_f32(height, 1.0);
    if stage == 0 {
        return args![interior, position, height].to_vec();
    }

    let exterior = cell(e, false);
    e.mem.set_u8(exterior.addr() + 0x24, 2);
    e.set(exterior, TESObjectCELL::fWaterHeight, 4.5);
    if stage == 1 {
        return args![exterior, position, height].to_vec();
    }

    let (with_data, _) = loaded_cell(e, false);
    e.mem.set_u8(with_data.addr() + 0x24, 2);
    e.set(with_data, TESObjectCELL::fWaterHeight, 6.0);
    args![with_data, position, height].to_vec()
}

fn prepare_one_frame_is_rendered_and_checked_against_the_limits(e: &mut Engine) -> Vec<u32> {
    loaded_engine(e);
    let _ = render_setup(e);
    e.set_global(STATISTICS_SOURCES[0], 3u32);
    e.set_global(STATISTICS_SOURCES[2], 4u32);
    let _ = capture_reports(e, 0x7777_0000);
    let config = render_config(e, 0x7777_0000, 0x55);
    let position = e.mem.alloc(16);
    let rotation = e.mem.alloc(48);
    start_log(e);
    args![0x1234u32, position, rotation, config].to_vec()
}

fn prepare_a_failing_frame_without_a_callback_only_fails(e: &mut Engine) -> Vec<u32> {
    loaded_engine(e);
    render_setup(e);
    e.set_global(STATISTICS_SOURCES[0], 5000u32);
    let config = render_config(e, 0, 0);
    args![1u32, 0x100u32, 0x200u32, config].to_vec()
}

fn prepare_a_frame_over_a_limit_reports_the_record_limit_0(e: &mut Engine) -> Vec<u32> {
    type Setup = fn(&mut Engine, u32);
    let cases: [(&str, Setup); 6] = [
        ("geometry", |e, _| {
            e.set_global(STATISTICS_SOURCES[0], 5000u32)
        }),
        ("triangles", |e, _| {
            e.set_global(STATISTICS_SOURCES[2], 900_000u32)
        }),
        ("passes", |e, config| e.mem.set_u32(config + 8, 50)),
        ("lights", |e, config| e.mem.set_u32(config + 0x0c, 3)),
        ("last count", |e, config| e.mem.set_u32(config + 0x14, 4)),
        ("time", |e, config| e.mem.set_u32(config + 0x10, 6)),
    ];
    let (_what, setup) = cases[0];

    loaded_engine(e);
    render_setup(e);
    let _ = capture_reports(e, 0x7777_0000);
    let config = render_config(e, 0x7777_0000, 0x55);
    setup(e, config);
    let position = e.mem.alloc(16);
    put_floats(e, position, &[10.0, 20.0, 30.0]);
    let rotation = e.mem.alloc(48);
    put_floats(e, rotation, &[9.0, 8.0, 7.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0]);
    args![0x1234u32, position, rotation, config].to_vec()
}

fn prepare_a_frame_over_a_limit_reports_the_record_limit_1(e: &mut Engine) -> Vec<u32> {
    type Setup = fn(&mut Engine, u32);
    let cases: [(&str, Setup); 6] = [
        ("geometry", |e, _| {
            e.set_global(STATISTICS_SOURCES[0], 5000u32)
        }),
        ("triangles", |e, _| {
            e.set_global(STATISTICS_SOURCES[2], 900_000u32)
        }),
        ("passes", |e, config| e.mem.set_u32(config + 8, 50)),
        ("lights", |e, config| e.mem.set_u32(config + 0x0c, 3)),
        ("last count", |e, config| e.mem.set_u32(config + 0x14, 4)),
        ("time", |e, config| e.mem.set_u32(config + 0x10, 6)),
    ];
    let (_what, setup) = cases[1];

    loaded_engine(e);
    render_setup(e);
    let _ = capture_reports(e, 0x7777_0000);
    let config = render_config(e, 0x7777_0000, 0x55);
    setup(e, config);
    let position = e.mem.alloc(16);
    put_floats(e, position, &[10.0, 20.0, 30.0]);
    let rotation = e.mem.alloc(48);
    put_floats(e, rotation, &[9.0, 8.0, 7.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0]);
    args![0x1234u32, position, rotation, config].to_vec()
}

fn prepare_a_frame_over_a_limit_reports_the_record_limit_2(e: &mut Engine) -> Vec<u32> {
    type Setup = fn(&mut Engine, u32);
    let cases: [(&str, Setup); 6] = [
        ("geometry", |e, _| {
            e.set_global(STATISTICS_SOURCES[0], 5000u32)
        }),
        ("triangles", |e, _| {
            e.set_global(STATISTICS_SOURCES[2], 900_000u32)
        }),
        ("passes", |e, config| e.mem.set_u32(config + 8, 50)),
        ("lights", |e, config| e.mem.set_u32(config + 0x0c, 3)),
        ("last count", |e, config| e.mem.set_u32(config + 0x14, 4)),
        ("time", |e, config| e.mem.set_u32(config + 0x10, 6)),
    ];
    let (_what, setup) = cases[2];

    loaded_engine(e);
    render_setup(e);
    let _ = capture_reports(e, 0x7777_0000);
    let config = render_config(e, 0x7777_0000, 0x55);
    setup(e, config);
    let position = e.mem.alloc(16);
    put_floats(e, position, &[10.0, 20.0, 30.0]);
    let rotation = e.mem.alloc(48);
    put_floats(e, rotation, &[9.0, 8.0, 7.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0]);
    args![0x1234u32, position, rotation, config].to_vec()
}

fn prepare_a_frame_over_a_limit_reports_the_record_limit_3(e: &mut Engine) -> Vec<u32> {
    type Setup = fn(&mut Engine, u32);
    let cases: [(&str, Setup); 6] = [
        ("geometry", |e, _| {
            e.set_global(STATISTICS_SOURCES[0], 5000u32)
        }),
        ("triangles", |e, _| {
            e.set_global(STATISTICS_SOURCES[2], 900_000u32)
        }),
        ("passes", |e, config| e.mem.set_u32(config + 8, 50)),
        ("lights", |e, config| e.mem.set_u32(config + 0x0c, 3)),
        ("last count", |e, config| e.mem.set_u32(config + 0x14, 4)),
        ("time", |e, config| e.mem.set_u32(config + 0x10, 6)),
    ];
    let (_what, setup) = cases[3];

    loaded_engine(e);
    render_setup(e);
    let _ = capture_reports(e, 0x7777_0000);
    let config = render_config(e, 0x7777_0000, 0x55);
    setup(e, config);
    let position = e.mem.alloc(16);
    put_floats(e, position, &[10.0, 20.0, 30.0]);
    let rotation = e.mem.alloc(48);
    put_floats(e, rotation, &[9.0, 8.0, 7.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0]);
    args![0x1234u32, position, rotation, config].to_vec()
}

fn prepare_a_frame_over_a_limit_reports_the_record_limit_4(e: &mut Engine) -> Vec<u32> {
    type Setup = fn(&mut Engine, u32);
    let cases: [(&str, Setup); 6] = [
        ("geometry", |e, _| {
            e.set_global(STATISTICS_SOURCES[0], 5000u32)
        }),
        ("triangles", |e, _| {
            e.set_global(STATISTICS_SOURCES[2], 900_000u32)
        }),
        ("passes", |e, config| e.mem.set_u32(config + 8, 50)),
        ("lights", |e, config| e.mem.set_u32(config + 0x0c, 3)),
        ("last count", |e, config| e.mem.set_u32(config + 0x14, 4)),
        ("time", |e, config| e.mem.set_u32(config + 0x10, 6)),
    ];
    let (_what, setup) = cases[4];

    loaded_engine(e);
    render_setup(e);
    let _ = capture_reports(e, 0x7777_0000);
    let config = render_config(e, 0x7777_0000, 0x55);
    setup(e, config);
    let position = e.mem.alloc(16);
    put_floats(e, position, &[10.0, 20.0, 30.0]);
    let rotation = e.mem.alloc(48);
    put_floats(e, rotation, &[9.0, 8.0, 7.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0]);
    args![0x1234u32, position, rotation, config].to_vec()
}

fn prepare_a_frame_over_a_limit_reports_the_record_limit_5(e: &mut Engine) -> Vec<u32> {
    type Setup = fn(&mut Engine, u32);
    let cases: [(&str, Setup); 6] = [
        ("geometry", |e, _| {
            e.set_global(STATISTICS_SOURCES[0], 5000u32)
        }),
        ("triangles", |e, _| {
            e.set_global(STATISTICS_SOURCES[2], 900_000u32)
        }),
        ("passes", |e, config| e.mem.set_u32(config + 8, 50)),
        ("lights", |e, config| e.mem.set_u32(config + 0x0c, 3)),
        ("last count", |e, config| e.mem.set_u32(config + 0x14, 4)),
        ("time", |e, config| e.mem.set_u32(config + 0x10, 6)),
    ];
    let (_what, setup) = cases[5];

    loaded_engine(e);
    render_setup(e);
    let _ = capture_reports(e, 0x7777_0000);
    let config = render_config(e, 0x7777_0000, 0x55);
    setup(e, config);
    let position = e.mem.alloc(16);
    put_floats(e, position, &[10.0, 20.0, 30.0]);
    let rotation = e.mem.alloc(48);
    put_floats(e, rotation, &[9.0, 8.0, 7.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0]);
    args![0x1234u32, position, rotation, config].to_vec()
}

fn prepare_constructor_sets_the_default_state(e: &mut Engine) -> Vec<u32> {
    engine(e);
    e.set_global(DEFAULT_WATER_HEIGHT, f32::MAX);

    quiet(
        e,
        &[
            FORM_CONSTRUCT,
            CELL_FULL_NAME_CONSTRUCT,
            EXTRA_LIST_CONSTRUCT,
            LIST_CONSTRUCT,
            FORM_SET_FLAG_8,
            fake(0x1000),
        ],
    );
    e.register_double(FORM_SET_FORM_TYPE, |e, a| {
        e.mem.set_u8(a[0] + 4, a[1] as u8);
        Ret::default()
    });
    e.put_vtable(0x0131_0000, &[fake(0x1000)]);
    e.register_double(TEXTURE_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], 0x0131_0000);
        Ret::default()
    });

    let cell: Ptr<TESObjectCELL> = e.new_object();
    e.mem.write(cell.addr(), &[0xff; 0xe0]);
    args![cell].to_vec()
}

fn prepare_building_the_loaded_data_sorts_the_references(e: &mut Engine, stage: u32) -> Vec<u32> {
    wide_engine(e);
    let cell = cell(e, false);
    let loader = e.mem.alloc(0x250);
    e.set_global(GAME_LOADER_POINTER, loader);
    let world = wide_object(e);
    e.set(cell, TESObjectCELL::pWorldSpace, world);

    let plain = wide_object(e);
    word(e, plain, IS_SCRIPTED, 1);
    word(e, plain, IS_ACTIVATING, 1);
    let actor = wide_object(e);
    answer(e, actor, 0x100, 1);
    word(e, actor, IS_SCRIPTED, 1);
    let hidden = wide_object(e);
    word(e, hidden, 8, 0x20);
    word(e, hidden, IS_SCRIPTED, 1);
    word(e, hidden, IS_ACTIVATING, 1);

    let (linked, _linked_room, _, _) = marker_reference(e);
    let (owner, owner_room, _, _) = marker_reference(e);
    word(e, linked, LINKED_OWNER, owner.addr());
    word(e, owner, CACHED_NODE, owner_room.addr());

    let (lonely, _, _, _) = marker_reference(e);

    let (from_world, _, _, _) = marker_reference(e);
    let world_list = e.mem.alloc(8);
    e.mem.set_u32(world_list, from_world.addr());
    e.register_double(WORLD_SPACE_CELL_REFERENCES, move |_, _| {
        world_list.into_ret()
    });

    set_references(e, cell, &[plain, actor, hidden, linked, lonely]);
    if stage == 0 {
        return args![cell].to_vec();
    }

    e.call(0x0054_4ce0, &args![cell]);
    let log = take_log(e);

    let _ = e.get(cell, TESObjectCELL::pLoadedData);

    let order = sequence(&log);
    let _ = order.iter().position(|a| *a == LOCK_ENTER).unwrap();
    let _ = order.iter().position(|a| *a == LOCK_LEAVE).unwrap();

    let stored: Vec<Vec<u32>> = calls_to(&log, MAP_SET_AT_MULTI_BOUND);
    let _stored_refs: Vec<u32> = stored.iter().map(|call| call[1]).collect();

    let _ = calls_to(&log, wide(0xdc));

    let _ = order.iter().position(|a| *a == wide(0xdc)).unwrap();

    e.mem.set_u32(loader + 0x244, 2);
    let _ = e.get(cell, TESObjectCELL::pLoadedData);
    args![cell].to_vec()
}

fn prepare_marker_references_get_their_room_registered(e: &mut Engine, stage: u32) -> Vec<u32> {
    wide_engine(e);
    let (cell, _loaded) = loaded_cell(e, false);
    let (reference, _room, data, primitive) = marker_reference(e);
    answer(e, reference, 0x1f4, 0x6006);
    if stage == 0 {
        return args![cell, reference].to_vec();
    }

    e.call(0x0054_5740, &args![cell, reference]);

    answer(e, primitive, 0x8c, 2);
    if stage == 1 {
        return args![cell, reference].to_vec();
    }

    e.call(0x0054_5740, &args![cell, reference]);

    answer(e, primitive, 0x8c, 0);

    word(e, data, PRIMITIVE, 0);
    let shape = wide_object(e);
    let made = wide_object(e);
    word(e, reference, SHAPE, shape.addr());
    e.register_double(REFERENCE_ROTATION, |_, a| (a[0] + 0x20).into_ret());
    for (i, value) in [11u32, 22, 33].into_iter().enumerate() {
        word(e, reference, 0x20 + 4 * i as u32, value);
    }
    let seen = std::rc::Rc::new(RefCell::new(vec![]));
    let copy = seen.clone();
    e.register_double(wide(0x14), move |e, a| {
        *copy.borrow_mut() = (0..3).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
        made.addr().into_ret()
    });
    if stage == 2 {
        return args![cell, reference].to_vec();
    }

    e.call(0x0054_5740, &args![cell, reference]);

    word(e, reference, SHAPE, 0);
    args![cell, reference].to_vec()
}

fn prepare_marker_references_without_a_room_get_one_by_form(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    wide_engine(e);
    let (cell, _loaded) = loaded_cell(e, false);
    let reference = wide_object(e);
    let room_from_reference = wide_object(e);
    let data = wide_object(e);
    let primitive = wide_object(e);
    word(e, reference, IS_MARKER, 1);
    word(e, room_from_reference, MULTI_BOUND_DATA, data.addr());
    word(e, data, PRIMITIVE, primitive.addr());
    word(e, reference, MULTI_BOUND_DATA, data.addr());
    let marker_form = 0x5151u32;
    e.set_global(MARKER_FORM_SECOND, marker_form);

    word(e, reference, BASE_FORM, marker_form);
    if stage == 0 {
        return args![cell, reference].to_vec();
    }

    e.call(0x0054_5740, &args![cell, reference]);

    word(e, reference, MULTI_BOUND_ROOM, room_from_reference.addr());
    if stage == 1 {
        return args![cell, reference].to_vec();
    }

    let _ = e.call(0x0054_5740, &args![cell, reference]).ptr::<()>();

    let _ = take_log(e);

    word(e, reference, BASE_FORM, 0x7777);
    args![cell, reference].to_vec()
}

fn prepare_attach_to_world_attaches_the_3d_and_registers_the_nodes(e: &mut Engine) -> Vec<u32> {
    loaded_engine(e);
    let (cell, parent, render, _child) = attach_setup(e);
    e.mem.set_u8(render + 0x210, 1);
    let _ = e.call(CELL_HAVOK_WORLD, &args![cell]).u32();
    start_log(e);
    args![cell, parent].to_vec()
}

fn prepare_attach_to_world_without_world_or_nav_meshes_and_with_a_filled_array(
    e: &mut Engine,
) -> Vec<u32> {
    loaded_engine(e);
    let (cell, parent, _render, _child) = attach_setup(e);
    loaded_returns(e, CELL_HAVOK_WORLD, 0);
    loaded_returns(e, PORTAL_ALWAYS_RENDER_COUNT, 4);
    start_log(e);
    args![cell, parent].to_vec()
}

fn prepare_attach_to_world_builds_the_terrain_of_an_exterior_cell_with_a_world(
    e: &mut Engine,
) -> Vec<u32> {
    loaded_engine(e);
    let (cell, parent, _render, _child) = attach_setup(e);
    loaded_returns(e, CELL_HAVOK_WORLD, 0x5511);
    loaded_returns(e, LOADED_CELL_IS_INTERIOR, 0);
    loaded_returns(e, VISUAL_DEBUGGER_SUPPRESSED, 1);

    loaded_returns(e, LOADED_CELL_GET_DATA_X, 0);
    loaded_returns(e, LOADED_CELL_GET_DATA_Y, 0);
    loaded_returns(e, CELL_COLLISION_WORLD, 0);
    start_log(e);
    args![cell, parent].to_vec()
}

fn prepare_load_rejects_other_records_and_loads_the_base_form_first(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = load_engine(e, 0x3a, &[(DATA, vec![1, 0, 0, 0])], false);
    let cell = loading_cell(e, false);
    let file = new_file(e, false);
    if stage == 0 {
        return args![cell, file].to_vec();
    }

    e.call(0x0054_22d0, &args![cell, file]);

    let _ = load_engine(e, 0x39, &[(u32::from_le_bytes(*b"ZZZZ"), vec![])], false);
    let cell = loading_cell(e, false);
    let file = new_file(e, false);
    args![cell, file].to_vec()
}

fn prepare_load_reads_the_cell_flags_of_an_interior(e: &mut Engine) -> Vec<u32> {
    let _ = load_engine(e, 0x39, &[(DATA, vec![0x81, 0, 0, 0])], false);
    let file = new_file(e, true);
    let cell = loading_cell(e, true);

    let loader = e.global::<u32>(LOADER_STATE_POINTER);
    e.mem.set_u8(loader + 0x619, 1);
    args![cell, file].to_vec()
}

fn prepare_load_reads_the_cell_flags_of_an_exterior(e: &mut Engine) -> Vec<u32> {
    let _ = load_engine(e, 0x39, &[(DATA, vec![0x40])], false);
    let file = new_file(e, false);
    let cell = loading_cell(e, false);
    args![cell, file].to_vec()
}

fn prepare_load_reads_and_swaps_the_cell_data_blocks(e: &mut Engine, stage: u32) -> Vec<u32> {
    let exterior_chunk = vec![(EXTERIOR_COORDINATES, (0..12).collect::<Vec<u8>>())];

    let _ = load_engine(e, 0x39, &exterior_chunk, true);
    let file = new_file(e, false);
    let cell = loading_cell(e, false);
    let data = e.mem.alloc(12);
    e.set(cell, TESObjectCELL::pCellData, Ptr::new(data));
    if stage == 0 {
        return args![cell, file].to_vec();
    }

    e.call(0x0054_22d0, &args![cell, file]);
    let _log = e.call_log.take().unwrap();

    let short = vec![(EXTERIOR_COORDINATES, vec![9; 8])];
    let _ = load_engine(e, 0x39, &short, true);
    let file = new_file(e, false);
    let cell = loading_cell(e, false);
    let data = e.mem.alloc(12);
    e.set(cell, TESObjectCELL::pCellData, Ptr::new(data));
    if stage == 1 {
        return args![cell, file].to_vec();
    }

    e.call(0x0054_22d0, &args![cell, file]);
    let _log = e.call_log.take().unwrap();

    let interior_chunk = vec![(INTERIOR_LIGHTING, vec![7; 44])];
    let _ = load_engine(e, 0x39, &interior_chunk, false);
    let file = new_file(e, false);
    let cell = loading_cell(e, true);
    let data = e.mem.alloc(44);
    e.set(cell, TESObjectCELL::pCellData, Ptr::new(data));
    if stage == 2 {
        return args![cell, file].to_vec();
    }

    e.call(0x0054_22d0, &args![cell, file]);
    let _ = e.call_log.take().unwrap();

    let _ = load_engine(e, 0x39, &interior_chunk, false);
    let file = new_file(e, false);
    let cell = loading_cell(e, true);
    args![cell, file].to_vec()
}

fn prepare_load_reads_the_simple_chunks(e: &mut Engine) -> Vec<u32> {
    let chunks = vec![
        (WATER_HEIGHT, 7.5f32.to_le_bytes().to_vec()),
        (INHERITANCE_FLAGS, 0x1234u32.to_le_bytes().to_vec()),
        (LIGHTING_TEMPLATE_ID, 0x0100_0042u32.to_le_bytes().to_vec()),
    ];
    let _ = load_engine(e, 0x39, &chunks, false);
    let file = new_file(e, false);
    let cell = loading_cell(e, false);
    args![cell, file].to_vec()
}

fn prepare_load_hands_names_bounds_and_textures_to_their_owners(e: &mut Engine) -> Vec<u32> {
    let chunks = vec![
        (EDITOR_ID, b"CellEdid\0".to_vec()),
        (OBJECT_BOUNDS, vec![0; 4]),
        (FULL_NAME, vec![]),
        (WATER_NOISE_TEXTURE, b"water.dds\0".to_vec()),
        (WATER_NOISE_TEXTURE, vec![]),
    ];
    let _ = load_engine(e, 0x39, &chunks, false);

    let seen = Rc::new(RefCell::new(vec![]));
    let strings = seen.clone();
    e.register_double(fake(0x134), move |e, a| {
        strings.borrow_mut().push(e.mem.cstr(a[1]));
        Ret::default()
    });
    let names = Rc::new(RefCell::new(vec![]));
    let texture_names = names.clone();
    e.register_double(FULL_NAME_SET, move |e, a| {
        texture_names.borrow_mut().push((a[0], e.mem.cstr(a[1])));
        Ret::default()
    });
    let file = new_file(e, false);
    let cell = loading_cell(e, false);
    args![cell, file].to_vec()
}

fn prepare_load_creates_the_impact_swap_data_once_and_forwards_extra_data(
    e: &mut Engine,
) -> Vec<u32> {
    let chunks = vec![
        (IMPACT_SWAP_FIRST, vec![1]),
        (u32::from_le_bytes(*b"XOWN"), vec![2]),
        (u32::from_le_bytes(*b"ZZZZ"), vec![3]),
        (IMPACT_SWAP_SECOND, vec![4]),
    ];
    let _ = load_engine(e, 0x39, &chunks, false);

    let stored = Rc::new(RefCell::new(0u32));
    let slot = stored.clone();
    e.register_double(EXTRA_LIST_GET_IMPACT_SWAP, move |_, _| {
        (*slot.borrow()).into_ret()
    });
    let slot = stored.clone();
    e.register_double(EXTRA_LIST_SET_IMPACT_SWAP, move |_, a| {
        *slot.borrow_mut() = a[1];
        Ret::default()
    });
    let file = new_file(e, false);
    let cell = loading_cell(e, false);
    args![cell, file].to_vec()
}

fn prepare_detach_takes_the_cell_out_of_the_scene_in_order(e: &mut Engine) -> Vec<u32> {
    loaded_engine(e);
    let cell = detach_setup(e, 5);
    start_log(e);
    args![cell, 0u32].to_vec()
}

fn prepare_detach_skips_terrain_update_and_changes_when_the_state_object_and_form_say_so(
    e: &mut Engine,
) -> Vec<u32> {
    loaded_engine(e);
    let cell = detach_setup(e, 6);
    let state_object: u32 = e.global(STATE_OBJECT_SINGLETON);
    e.mem.set_u8(state_object + 0x26, 1);
    loaded_returns(e, FORM_HAS_CHANGES, 0);
    loaded_returns(e, LOADED_CELL_IS_INTERIOR, 1);
    start_log(e);
    args![cell, 0u32].to_vec()
}

fn prepare_detach_does_nothing_for_other_states_and_detaches_havok_on_request(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    loaded_engine(e);
    let cell = detach_setup(e, 4);
    start_log(e);
    if stage == 0 {
        return args![cell, 1u32].to_vec();
    }

    e.call(0x0055_2bd0, &args![cell, 1u32]);

    loaded_returns(e, CELL_GET_STATE, 5);
    loaded_returns(e, CELL_HAVOK_WORLD, 0);
    loaded_returns(e, CELL_COLLISION_WORLD, 0);
    loaded_quiet(e, &[CELL_REFERENCES]);
    let state_object = e.mem.alloc(0x40);
    e.set_global(STATE_OBJECT_SINGLETON, state_object);
    start_log(e);
    args![cell, 1u32].to_vec()
}

fn prepare_save_game_writes_every_part_and_fills_the_block_length(e: &mut Engine) -> Vec<u32> {
    loaded_engine(e);
    let (cell, _holder) = save_setup(e);
    loaded_returns(e, USE_SAVE_GAME_BLOCKS, 1);
    loaded_quiet(e, &[FORM_SAVE_BASE, BUFFER_WRITE]);
    let area = e.mem.alloc(0x100);
    position_double(e, vec![area, area + 0x10, area + 0x50]);
    let _ = data_recorder(e, FORM_SAVE_GAME_DATA);
    let _ = data_recorder(e, FORM_SAVE_NUMERIC_ID);
    loaded_returns(e, CELL_DETACH_TIME, 0x0102_0304);
    e.set(cell, TESObjectCELL::cCellFlags, 0x61);
    e.set(cell, TESObjectCELL::cCellGameFlags, 0x05);
    let seen = loaded_object(e, 0x20);
    let seen_calls = Rc::new(RefCell::new(vec![]));
    let recorder = seen_calls.clone();
    e.register_double(loaded_fake(0x10), move |_, a| {
        recorder.borrow_mut().push(a.to_vec());
        Ret::default()
    });
    loaded_returns(e, CELL_SEEN_DATA, seen);
    let name = e.mem.alloc(8);
    e.mem.set_cstr(name, b"Vault");
    loaded_returns(e, TEXT_GET_STRING, name);
    loaded_returns(e, STRING_LENGTH, 5);
    loaded_returns(e, CELL_OWNER, 0x7001);
    loaded_returns(e, LOADED_FORM_ID, 0xabcd);
    let flags = 0x4000_0000u32 | 0x8000_0000 | 2 | 4 | 8;
    start_log(e);
    args![cell, flags].to_vec()
}

fn prepare_save_game_without_owner_writes_a_zero_id(e: &mut Engine) -> Vec<u32> {
    loaded_engine(e);
    let (cell, _holder) = save_setup(e);
    loaded_returns(e, USE_SAVE_GAME_BLOCKS, 0);
    loaded_quiet(e, &[FORM_SAVE_BASE]);
    position_double(e, vec![0]);
    loaded_returns(e, CELL_OWNER, 0);
    let _ = data_recorder(e, FORM_SAVE_NUMERIC_ID);
    args![cell, 8u32].to_vec()
}

fn prepare_save_game_reports_overlong_blocks_and_the_trace(e: &mut Engine, stage: u32) -> Vec<u32> {
    loaded_engine(e);
    let (cell, holder) = save_setup(e);
    loaded_quiet(
        e,
        &[FORM_SAVE_BASE, BUFFER_WRITE, DEBUG_PRINT, ERROR_REPORT],
    );
    loaded_returns(e, USE_SAVE_GAME_BLOCKS, 0);
    position_double(e, vec![0]);
    start_log(e);
    if stage == 0 {
        return args![cell, 0u32].to_vec();
    }

    e.call(0x0055_4d30, &args![cell, 0u32]);
    let _ = calls(e);

    loaded_returns(e, USE_SAVE_GAME_BLOCKS, 1);
    let area = e.mem.alloc(0x20000);
    position_double(e, vec![area, area + 4, area + 4 + 0x1_0000]);
    start_log(e);
    if stage == 1 {
        return args![cell, 0u32].to_vec();
    }

    e.call(0x0055_4d30, &args![cell, 0u32]);

    position_double(e, vec![area, area + 4, area + 4 + 0xffff]);
    start_log(e);
    if stage == 2 {
        return args![cell, 0u32].to_vec();
    }

    e.call(0x0055_4d30, &args![cell, 0u32]);

    e.mem.set_u8(holder, 1);
    loaded_returns(e, USE_SAVE_GAME_BLOCKS, 0);
    loaded_returns(e, SAVING_FORM_INFO, 0);
    position_double(e, vec![area, area, area + 12]);
    start_log(e);
    args![cell, 0u32].to_vec()
}

fn prepare_load_game_reads_every_part_of_a_current_version(e: &mut Engine) -> Vec<u32> {
    loaded_engine(e);
    let cell = load_setup(e, 0x5b, true, 0x30);
    let area = e.mem.alloc(0x100);
    position_double(e, vec![area, area + 0x30]);
    loaded_returns(e, LOADING_FORM_INFO, 0);
    load_data_queue(
        e,
        vec![vec![4, 3, 2, 1], vec![0xff], vec![3], b"abc".to_vec()],
    );
    e.register_double(FORM_LOAD_NUMERIC_ID, |e, a| {
        e.mem.set_u32(a[1], 0x5555);
        Ret::default()
    });
    e.register_double(CLEAR_BUFFER, |e, a| {
        for index in 0..a[2] {
            e.mem.set_u8(a[0] + index, 0);
        }
        Ret::default()
    });
    let names = Rc::new(RefCell::new(vec![]));
    let recorder = names.clone();
    e.register_double(FULL_NAME_SET, move |e, a| {
        recorder.borrow_mut().push((a[0], e.mem.cstr(a[1])));
        Ret::default()
    });
    loaded_quiet(e, &[CELL_SET_OWNER, EXTRA_LIST_SET_SEEN_DATA]);
    loaded_returns(e, CELL_SEEN_DATA, 0);
    loaded_returns(e, LOADED_CELL_IS_INTERIOR, 1);
    e.register_double(OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(INTERIOR_SEEN_DATA_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], LOADED_TEST_VTABLE);
        a[0].into_ret()
    });
    let loads = Rc::new(RefCell::new(vec![]));
    let recorder = loads.clone();
    e.register_double(loaded_fake(0x18), move |_, a| {
        recorder.borrow_mut().push(a.to_vec());
        Ret::default()
    });
    e.set(cell, TESObjectCELL::cCellFlags, 0x81);
    let flags = 0x4000_0000u32 | 0x8000_0000 | 2 | 4 | 8;
    start_log(e);
    args![cell, flags, 0x55u32].to_vec()
}

fn prepare_load_game_of_an_old_version_reads_the_time_after_the_seen_data(
    e: &mut Engine,
) -> Vec<u32> {
    loaded_engine(e);
    let cell = load_setup(e, 0x59, false, 0);
    load_data_queue(e, vec![vec![4, 0, 0, 0]]);
    let seen = loaded_object(e, 0x20);
    loaded_returns(e, CELL_SEEN_DATA, seen);
    e.register_double(loaded_fake(0x18), |_, _| Ret::default());
    start_log(e);
    args![cell, 0xc000_0000u32, 0u32].to_vec()
}

fn prepare_load_game_creates_an_exterior_seen_data_for_an_exterior_cell(
    e: &mut Engine,
) -> Vec<u32> {
    loaded_engine(e);
    let cell = load_setup(e, 0x5b, false, 0);
    loaded_returns(e, CELL_SEEN_DATA, 0);
    loaded_returns(e, LOADED_CELL_IS_INTERIOR, 0);
    loaded_quiet(e, &[EXTRA_LIST_SET_SEEN_DATA]);
    e.register_double(OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(EXTERIOR_SEEN_DATA_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], LOADED_TEST_VTABLE);
        a[0].into_ret()
    });
    loaded_quiet(e, &[loaded_fake(0x18)]);
    start_log(e);
    args![cell, 0x8000_0000u32, 0u32].to_vec()
}

fn prepare_load_game_reports_a_wrong_block_marker(e: &mut Engine, stage: u32) -> Vec<u32> {
    loaded_engine(e);
    let cell = load_setup(e, 0x5b, true, 0);

    e.register_double(BUFFER_READ, |e, a| {
        e.mem.set_u32(a[1], if a[2] == 4 { 0x1111_1111 } else { 0 });
        Ret::default()
    });
    position_double(e, vec![0, 0]);

    loaded_returns(e, LOADING_FORM_INFO, 0);
    start_log(e);
    if stage == 0 {
        return args![cell, 0u32, 0u32].to_vec();
    }

    e.call(0x0055_4fd0, &args![cell, 0u32, 0u32]);

    let info = e.mem.alloc(16);
    e.mem.set_u32(info, 0xf00d);
    e.mem.set_u32(info + 5, 0x1234_5678);
    e.mem.set_u8(info + 9, 0x44);
    loaded_returns(e, LOADING_FORM_INFO, info);
    let form = loaded_object(e, 0x20);
    loaded_returns(e, FORM_LOOK_UP, form);
    e.register_double(loaded_fake(0x130), |_, _| 0x7777u32.into_ret());
    position_double(e, vec![0, 0]);
    start_log(e);
    args![cell, 0u32, 0u32].to_vec()
}

fn prepare_load_game_reports_overruns_and_underruns_of_the_block(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    loaded_engine(e);
    let cell = load_setup(e, 0x5b, true, 0x10);
    loaded_returns(e, LOADING_FORM_INFO, 0);
    let area = 0x4000_0000u32;

    position_double(e, vec![area, area + 0x20]);
    start_log(e);
    if stage == 0 {
        return args![cell, 0u32, 0u32].to_vec();
    }

    e.call(0x0055_4fd0, &args![cell, 0u32, 0u32]);

    position_double(e, vec![area, area + 4]);
    start_log(e);
    if stage == 1 {
        return args![cell, 0u32, 0u32].to_vec();
    }

    e.call(0x0055_4fd0, &args![cell, 0u32, 0u32]);

    position_double(e, vec![area, area + 0x10]);
    start_log(e);
    if stage == 2 {
        return args![cell, 0u32, 0u32].to_vec();
    }

    e.call(0x0055_4fd0, &args![cell, 0u32, 0u32]);

    let info = e.mem.alloc(16);
    e.mem.set_u32(info, 0xf00d);
    e.mem.set_u8(info + 9, 0x44);
    e.mem.set_u32(info + 5, 0x1234_5678);
    loaded_returns(e, LOADING_FORM_INFO, info);
    let form = loaded_object(e, 0x20);
    loaded_returns(e, FORM_LOOK_UP, form);
    e.register_double(loaded_fake(0x130), |_, _| 0x7777u32.into_ret());
    position_double(e, vec![area, area + 0x10]);
    start_log(e);
    if stage == 3 {
        return args![cell, 0u32, 0u32].to_vec();
    }

    e.call(0x0055_4fd0, &args![cell, 0u32, 0u32]);
    let _ = calls(e);

    let _ = e.mem.u8(info + 9) as u32;
    let _ = e.mem.u32(info + 5);
    position_double(e, vec![area, area + 0x18]);
    start_log(e);
    if stage == 4 {
        return args![cell, 0u32, 0u32].to_vec();
    }

    e.call(0x0055_4fd0, &args![cell, 0u32, 0u32]);

    position_double(e, vec![area, area + 8]);
    start_log(e);
    args![cell, 0u32, 0u32].to_vec()
}

fn prepare_load_game_reads_the_time_and_the_seen_data_only_when_flagged(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    loaded_engine(e);
    let cell = load_setup(e, 0x5b, false, 0);
    let seen = loaded_object(e, 0x20);
    loaded_returns(e, CELL_SEEN_DATA, seen);
    loaded_quiet(e, &[loaded_fake(0x18)]);
    start_log(e);
    if stage == 0 {
        return args![cell, 0x8000_0000u32, 0u32].to_vec();
    }

    e.call(0x0055_4fd0, &args![cell, 0x8000_0000u32, 0u32]);
    let _ = calls(e);

    start_log(e);
    args![cell, 0u32, 0u32].to_vec()
}

fn prepare_the_first_failure_of_an_interior_cell_creates_the_file_with_a_header(
    e: &mut Engine,
) -> Vec<u32> {
    loaded_engine(e);
    let (record, _cell, _) = failure_setup(e, true, b"Vault");
    start_log(e);
    args![record].to_vec()
}

fn prepare_a_second_failure_of_the_same_cell_appends_a_line(e: &mut Engine) -> Vec<u32> {
    loaded_engine(e);
    let (record, cell, _) = failure_setup(e, true, b"Vault");
    e.set_global(LAST_RENDER_FAILURE_CELL, cell);
    start_log(e);
    args![record].to_vec()
}

fn prepare_exterior_file_names_carry_the_world_space_the_coordinates_and_the_cell_name(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    loaded_engine(e);
    let (record, cell, world) = failure_setup(e, false, b"Goodsprings");
    let _ = e.mem.u32(cell + 0x3c);
    let _world_name = e.mem.u32(world + 0x3c);
    start_log(e);
    if stage == 0 {
        return args![record].to_vec();
    }

    e.call(0x0055_86e0, &args![record]);
    let log = calls(e);
    let _ = loaded_calls_to(&log, DELETE_FILE)[0][0];

    loaded_engine(e);
    let (record, cell, world) = failure_setup(e, false, b"");
    let _ = e.mem.u32(world + 0x3c);
    let _ = cell;
    start_log(e);
    args![record].to_vec()
}

fn prepare_a_null_failure_record_forgets_the_last_cell(e: &mut Engine) -> Vec<u32> {
    loaded_engine(e);
    e.set_global(LAST_RENDER_FAILURE_CELL, 0x1234u32);
    start_log(e);
    args![0u32].to_vec()
}

fn prepare_the_jg_seam_names_an_exterior_cell_in_the_file_variant_0(e: &mut Engine) -> Vec<u32> {
    use engine_core::extend::{Owner, SiteSlot};
    let with_seam = [true, false][0];

    loaded_engine(e);
    let (record, cell, _) = failure_setup(e, false, b"Goodsprings");
    let empty = e.mem.alloc(4);
    e.mem.set_u8(empty, 0);
    e.mem.set_u32(cell + 0x38, empty);
    if with_seam {
        e.on_site(SiteSlot::new(Owner::JohnnyGuitar, 0x0055_8796), |e, a| {
            Some(e.mem.u32(a[0] + 0x3c))
        });
    }
    start_log(e);
    args![record].to_vec()
}

fn prepare_the_jg_seam_names_an_exterior_cell_in_the_file_variant_1(e: &mut Engine) -> Vec<u32> {
    use engine_core::extend::{Owner, SiteSlot};
    let with_seam = [true, false][1];

    loaded_engine(e);
    let (record, cell, _) = failure_setup(e, false, b"Goodsprings");
    let empty = e.mem.alloc(4);
    e.mem.set_u8(empty, 0);
    e.mem.set_u32(cell + 0x38, empty);
    if with_seam {
        e.on_site(SiteSlot::new(Owner::JohnnyGuitar, 0x0055_8796), |e, a| {
            Some(e.mem.u32(a[0] + 0x3c))
        });
    }
    start_log(e);
    args![record].to_vec()
}

fn prepare_interior_world_is_built_from_its_parts_and_stored_in_the_extra_data(
    e: &mut Engine,
) -> Vec<u32> {
    loaded_engine(e);
    let (cell, _trace) = world_creation_setup(e);
    loaded_returns(e, HAS_WATER_TEST, 1);
    e.register_double(CELL_GET_WATER_HEIGHT, |_, _| 12.5f32.into_ret());
    start_log(e);
    args![cell].to_vec()
}

fn prepare_interior_world_without_water_and_with_an_existing_listener_singleton(
    e: &mut Engine,
) -> Vec<u32> {
    loaded_engine(e);
    let (cell, _trace) = world_creation_setup(e);
    e.set_global(LISTENER_SINGLETON, 0x1357u32);
    loaded_returns(e, CELL_COLLISION_WORLD, 0x777);
    start_log(e);
    args![cell].to_vec()
}

fn prepare_world_creation_is_skipped_for_exterior_cells_and_cells_with_a_world(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    loaded_engine(e);
    let (cell, _trace) = world_creation_setup(e);
    loaded_returns(e, CELL_COLLISION_WORLD, 0x777);
    loaded_returns(e, LOADED_CELL_IS_INTERIOR, 0);
    start_log(e);
    if stage == 0 {
        return args![cell].to_vec();
    }

    e.call(0x0055_2dc0, &args![cell]);

    loaded_returns(e, LOADED_CELL_IS_INTERIOR, 1);
    loaded_returns(e, CELL_HAVOK_WORLD, 0x555);
    start_log(e);
    args![cell].to_vec()
}

fn prepare_exterior_world_is_built_in_the_games_order(e: &mut Engine) -> Vec<u32> {
    loaded_engine(e);
    let _ = exterior_world_setup(e);
    let centre = e.mem.alloc(12);
    put_floats(e, centre, &[100.0, 200.0, 300.0]);
    start_log(e);
    args![centre].to_vec()
}

fn prepare_exterior_world_keeps_an_existing_listener_singleton(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    loaded_engine(e);
    let _ = exterior_world_setup(e);
    e.set_global(LISTENER_SINGLETON, 0x4321u32);
    let centre = e.mem.alloc(12);
    start_log(e);
    if stage == 0 {
        return args![centre].to_vec();
    }

    e.call(0x0055_4010, &args![centre]);
    let _ = calls(e);

    loaded_returns(e, VISUAL_DEBUGGER_SUPPRESSED, 0);
    start_log(e);
    args![centre].to_vec()
}

fn prepare_load_3d_builds_the_node_tree_of_a_cell(e: &mut Engine, stage: u32) -> Vec<u32> {
    scene_engine(e);
    let (created, _loader) = load_doubles(e);
    let cell = cell(e, true);
    if stage == 0 {
        return args![cell].to_vec();
    }

    let root = e.call(0x0054_5cf0, &args![cell]).u32();
    let log = take_log(e);
    let nodes = created.borrow().clone();

    let (n1, n2, n3, n4, n5) = (nodes[1], nodes[2], nodes[3], nodes[4], nodes[5]);
    let (n6, n7, n8, n9, n10, n11) = (nodes[6], nodes[7], nodes[8], nodes[9], nodes[10], nodes[11]);
    let _ = nodes[12];

    let multi_bound: Vec<u32> = calls_to(&log, MULTI_BOUND_NODE_CONSTRUCT)
        .iter()
        .map(|call| call[0])
        .collect();

    let mut expected: Vec<Vec<u32>> = vec![
        vec![root, n1, 1],
        vec![root, n2, 1],
        vec![n2, n3, 1],
        vec![n2, n4, 1],
        vec![root, n5, 1],
    ];
    expected.extend(multi_bound.iter().map(|node| vec![n5, *node, 1]));
    expected.extend([
        vec![root, n6, 1],
        vec![root, n7, 1],
        vec![root, n8, 1],
        vec![root, n9, 1],
        vec![root, n10, 1],
        vec![root, n10, 1],
        vec![root, n11, 1],
        vec![root, n11, 1],
    ]);

    for _node in &multi_bound {}

    let _ = calls_to(&log, ALLOCATE);

    let _flags: Vec<u32> = calls_to(&log, NODE_SET_FLAG)
        .iter()
        .map(|call| call[1])
        .collect();

    let _ = calls_to(&log, NODE_SET_FLAG_BITS);

    let _ = e.get(cell, TESObjectCELL::pLoadedData);

    let _ = calls_to(&log, UPDATE_DATA_CONSTRUCT);

    let _ = e.mem.u32(cell.addr() + TESObjectCELL::spPortalGraph.off);

    let _ = calls_to(&log, FIXED_STRING_CONSTRUCT);

    args![cell].to_vec()
}

fn prepare_load_3d_leaves_the_loader_alone_when_it_says_so(e: &mut Engine, stage: u32) -> Vec<u32> {
    scene_engine(e);
    let (_, loader) = load_doubles(e);

    e.mem.set_u32(loader.addr() + 0x244, 2);
    let first = cell(e, true);
    if stage == 0 {
        return args![first].to_vec();
    }

    e.call(0x0054_5cf0, &args![first]);
    let _ = take_log(e);

    e.mem.set_u32(loader.addr() + 0x244, 0x10);
    let second = cell(e, true);
    args![second].to_vec()
}

fn prepare_the_test_cell_does_nothing_without_a_3d(e: &mut Engine, stage: u32) -> Vec<u32> {
    loaded_engine(e);
    start_log(e);
    if stage == 0 {
        return args![0u32, 0u32, 0u32].to_vec();
    }

    e.call(0x0055_7dd0, &args![0u32, 0u32, 0u32]);

    loaded_returns(e, CELL_NODE_OF_CELL, 0);
    start_log(e);
    args![0x1234u32, 0u32, 1u32].to_vec()
}

fn prepare_the_test_cell_is_rendered_from_the_player_position(e: &mut Engine) -> Vec<u32> {
    loaded_engine(e);
    render_setup(e);
    loaded_returns(e, CELL_NODE_OF_CELL, 0x3d3d);
    let player = loaded_object(e, 0x60);
    e.set_global(PLAYER_OBJECT, player);
    e.register_double(loaded_fake(0x1d0), |_, _| 0x5e00u32.into_ret());
    let position = e.mem.alloc(16);
    loaded_returns(e, NODE_POSITION_POINTER, position);
    let _ = capture_translations(e);
    start_log(e);
    args![0x1234u32, 0u32, 0u32].to_vec()
}

fn prepare_a_failed_test_cell_prints_the_failure_message(e: &mut Engine) -> Vec<u32> {
    loaded_engine(e);
    render_setup(e);
    loaded_returns(e, CELL_NODE_OF_CELL, 0x3d3d);
    let player = loaded_object(e, 0x60);
    e.set_global(PLAYER_OBJECT, player);
    e.register_double(loaded_fake(0x1d0), |_, _| 0x5e00u32.into_ret());
    loaded_returns(e, NODE_POSITION_POINTER, 0x100);
    e.set_global(STATISTICS_SOURCES[0], 5000u32);
    let config = render_config(e, 0, 0);
    start_log(e);
    args![0x1234u32, config, 0u32].to_vec()
}

fn prepare_the_test_cell_is_rendered_from_the_navmesh_triangle_centres(e: &mut Engine) -> Vec<u32> {
    loaded_engine(e);
    render_setup(e);
    loaded_returns(e, CELL_NODE_OF_CELL, 0x3d3d);
    let (first, _) = centre_setup(e);
    e.mem.set_u32(first + 0x60, 2);
    let second = e.mem.alloc(0x100);
    e.mem.set_u32(second + 0x60, 3);
    loaded_returns(e, CELL_NAV_MESH_ARRAY, 0xa000);
    loaded_returns(e, LOADED_NAV_MESH_ARRAY_COUNT, 2);
    e.register_double(TRIANGLE_COUNT, |e, a| {
        e.mem.u32(a[0] - 0x38 + 0x60).into_ret()
    });
    e.register_double(NAV_MESH_BY_INDEX, move |e, a| {
        e.mem.set_u32(a[1], if a[2] == 0 { first } else { second });
        Ret::default()
    });
    e.register_double(NAV_MESH_SLOT_TEST, move |e, a| {
        u32::from(e.mem.u32(a[0]) == first).into_ret()
    });
    loaded_quiet(e, &[NAV_MESH_SLOT_RELEASE]);
    e.set_global(TRIANGLE_LIFT, 118.0f64);
    let _ = capture_translations(e);
    start_log(e);
    args![0x1234u32, 0u32, 1u32].to_vec()
}

fn prepare_the_test_cell_is_rendered_from_the_reference_positions(e: &mut Engine) -> Vec<u32> {
    loaded_engine(e);
    render_setup(e);
    loaded_returns(e, CELL_NODE_OF_CELL, 0x3d3d);
    loaded_returns(e, CELL_NAV_MESH_ARRAY, 0);
    loaded_returns(e, LIST_COUNT, 2);
    list_doubles(e);

    e.register_double(loaded_fake(0x1f4), |e, a| e.mem.u32(a[0] + 0x34).into_ret());
    e.register_double(loaded_fake(0x1d0), |e, a| e.mem.u32(a[0] + 0x38).into_ret());
    e.register_double(WORLD_BOUND, |e, a| e.mem.u32(a[0] + 0x10).into_ret());
    let position_a = e.mem.alloc(16);
    put_floats(e, position_a, &[4.0, 5.0, 6.0]);
    let reference_a = loaded_object(e, 0x60);
    e.mem.set_u32(reference_a + 0x34, position_a);
    let bound = e.mem.alloc(16);
    put_floats(e, bound, &[7.0, 8.0, 9.0]);
    let node = e.mem.alloc(0x40);
    e.mem.set_u32(node + 0x10, bound);
    let reference_b = loaded_object(e, 0x60);
    e.mem.set_u32(reference_b + 0x34, position_a);
    e.mem.set_u32(reference_b + 0x38, node);
    let head = list_of(e, &[reference_a, reference_b]);
    loaded_returns(e, CELL_REFERENCES, head);
    let _ = capture_translations(e);
    start_log(e);
    args![0x1234u32, 0u32, 1u32].to_vec()
}

#[test]
fn state_cell_static_flag() {
    Diff::new(entry!(0x0054_68f0, cell_state::cell_static_flag(u8) -> bool))
        .goes_by_address(STATE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_a_static_flag_is_tested_by_index(e, 0),
            1 => prepare_a_static_flag_is_tested_by_index(e, 1),
            2 => prepare_a_static_flag_is_tested_by_index(e, 2),
            3 => prepare_a_static_flag_is_tested_by_index(e, 3),
            4 => prepare_a_static_flag_is_tested_by_index(e, 4),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn state_has_cell_world_flag() {
    Diff::new(entry!(0x0055_2470, cell_state::has_cell_world_flag(Ptr) -> bool))
        .goes_by_address(STATE_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_flag_100000_is_tested_through_the_flag_word_helper(e))
        .run()
        .assert_same();
}

#[test]
fn state_initialize_render_limits() {
    Diff::new(entry!(0x0055_7d50, cell_state::initialize_render_limits(Ptr) -> Ptr))
        .goes_by_address(STATE_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_the_render_limits_default_to_the_game_values(e))
        .run()
        .assert_same();
}

#[test]
fn state_create_vector() {
    Diff::new(entry!(0x0055_32a0, cell_state::create_vector(Ptr, f32, f32, f32, f32) -> Ptr))
        .goes_by_address(STATE_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_vector4_constructor_stores_the_floats_in_order(e))
        .run()
        .assert_same();
}

#[test]
fn state_store_render_statistics() {
    Diff::new(entry!(
        0x0055_8600,
        cell_state::store_render_statistics(Ptr, cell_state::StatisticOutputs)
    ))
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_the_statistics_words_are_stored_through_the_pointers_in_order(e))
    .run()
    .assert_same();
}

#[test]
fn state_tes_object_cell_calc_ext_group_block_key() {
    Diff::new(
        entry!(0x0054_4280, cell_state::tes_object_cell_calc_ext_group_block_key(i32, i32) -> u32),
    )
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_block_keys_shift_arithmetically_and_pack_16_bits(e, 0),
        1 => prepare_block_keys_shift_arithmetically_and_pack_16_bits(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_tes_object_cell_calc_ext_group_sub_block_key() {
    Diff::new(entry!(0x0054_42c0, cell_state::tes_object_cell_calc_ext_group_sub_block_key(i32, i32) -> u32))
       .goes_by_address(STATE_CALLS)


       .inputs(&[Input::Of(&[0])])
       .max_calls(4096)
       .setup(|e,_| prepare_block_keys_shift_arithmetically_and_pack_16_bits(e, 2))
       .run().assert_same();
}

#[test]
fn state_submit_reference_models() {
    Diff::new(entry!(
        0x0055_7470,
        cell_state::submit_reference_models(Ptr<TESObjectCELL>)
    ))
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_references_of_the_cell_are_handed_to_the_loaded_collection(e))
    .run()
    .assert_same();
}

#[test]
fn state_remove_activating_reference() {
    Diff::new(entry!(
        0x0054_5670,
        cell_state::remove_activating_reference(Ptr<TESObjectCELL>, Ptr)
    ))
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_removing_an_activating_reference_always_calls_slot_0x4c(e, 0),
        1 => prepare_removing_an_activating_reference_always_calls_slot_0x4c(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_cell_block_key() {
    Diff::new(entry!(
        0x0054_41b0,
        cell_state::cell_block_key(Ptr<TESObjectCELL>) -> u32
    ))
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_block_and_sub_block_keys_of_a_cell(e, 0),
        1 => prepare_block_and_sub_block_keys_of_a_cell(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_resolve_buffer_owner() {
    Diff::new(entry!(
        0x0055_59d0,
        cell_state::resolve_buffer_owner(Ptr<TESObjectCELL>, Ptr)
    ))
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_buffer_functions_for_the_owner_and_the_cleared_data(e, 0),
        1 => prepare_buffer_functions_for_the_owner_and_the_cleared_data(e, 1),
        2 => prepare_buffer_functions_for_the_owner_and_the_cleared_data(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_cell_sub_block_key() {
    Diff::new(entry!(
        0x0054_4210,
        cell_state::cell_sub_block_key(Ptr<TESObjectCELL>) -> u32
    ))
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_block_and_sub_block_keys_of_a_cell(e, 1),
        1 => prepare_block_and_sub_block_keys_of_a_cell(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_add_vectors() {
    Diff::new(entry!(0x0055_3f70, cell_state::add_vectors(Ptr, Ptr)))
        .goes_by_address(STATE_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_vector_addition_adds_the_four_components(e))
        .run()
        .assert_same();
}

#[test]
fn state_tes_object_cell_remove_emittance_ref() {
    Diff::new(entry!(
        0x0054_5360,
        cell_state::tes_object_cell_remove_emittance_ref(Ptr<TESObjectCELL>, Ptr)
    ))
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_removing_an_emittance_reference_clears_the_map_and_the_list(e, 0),
        1 => prepare_removing_an_emittance_reference_clears_the_map_and_the_list(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_prepare_reference_models() {
    Diff::new(entry!(
        0x0055_73e0,
        cell_state::prepare_reference_models(Ptr<TESObjectCELL>)
    ))
    .goes_by_address(&[0x00b6_bb30])
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_models_of_the_references_are_prepared_and_made_opaque(e))
    .run()
    .assert_same();
}

#[test]
fn state_restore_cell_flags() {
    Diff::new(entry!(
        0x0055_5a50,
        cell_state::restore_cell_flags(Ptr<TESObjectCELL>, Ptr)
    ))
    .goes_by_address(&[0x0054_6b10])
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_buffer_functions_for_the_owner_and_the_cleared_data(e, 3),
        1 => prepare_buffer_functions_for_the_owner_and_the_cleared_data(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_allocate_aligned() {
    Diff::new(entry!(0x0055_3320, cell_state::allocate_aligned(u8, u32) -> u32))
        .goes_by_address(STATE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_aligned_allocation_aligns_and_remembers_the_distance(e, 0),
            1 => prepare_aligned_allocation_aligns_and_remembers_the_distance(e, 1),
            2 => prepare_aligned_free_gives_back_the_original_block(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn state_tes_object_cell_get_seen_value() {
    Diff::new(entry!(0x0055_6870, cell_state::tes_object_cell_get_seen_value(Ptr) -> i32))
        .goes_by_address(STATE_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_seen_value_without_a_player_cell_is_zero(e),
            1 => prepare_interior_seen_value_inside_a_tile_asks_one_section(e),
            2 => prepare_interior_seen_value_at_the_corner_of_a_tile_asks_four_sections(e, 0),
            3 => prepare_interior_seen_value_at_the_corner_of_a_tile_asks_four_sections(e, 1),
            4 => prepare_interior_seen_value_at_one_edge_asks_two_sections(e, 0),
            5 => prepare_interior_seen_value_at_one_edge_asks_two_sections(e, 1),
            6 => prepare_exterior_seen_value_counts_seen_bits_and_flagged_cells(e, 0),
            7 => prepare_exterior_seen_value_counts_seen_bits_and_flagged_cells(e, 1),
            8 => prepare_exterior_seen_value_at_the_corner_asks_the_four_neighbour_cells(e, 0),
            9 => prepare_exterior_seen_value_at_the_corner_asks_the_four_neighbour_cells(e, 1),
            10 => prepare_exterior_seen_value_at_one_edge_asks_the_neighbour_cell(e, 0),
            11 => prepare_exterior_seen_value_at_one_edge_asks_the_neighbour_cell(e, 1),
            12 => prepare_exterior_seen_value_at_one_edge_asks_the_neighbour_cell(e, 2),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x0058_75a0])
        .run()
        .assert_same();
}

#[test]
fn state_ray_test_children() {
    Diff::new(entry!(
        0x0055_3d00,
        cell_state::ray_test_children(Ptr<TESObjectCELL>, Ptr, u32, u32, f32, i8) -> bool
    ))
    .goes_by_address(&[0x004b_2780])
    .goes_by_address(STATE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_mask_selects_the_child_nodes_that_are_ray_tested(e, 0),
        1 => prepare_mask_selects_the_child_nodes_that_are_ray_tested(e, 1),
        2 => prepare_mask_selects_the_child_nodes_that_are_ray_tested(e, 2),
        3 => prepare_mask_selects_the_child_nodes_that_are_ray_tested(e, 3),
        4 => prepare_mask_selects_the_child_nodes_that_are_ray_tested(e, 4),
        5 => prepare_mask_selects_the_child_nodes_that_are_ray_tested(e, 5),
        6 => prepare_mask_selects_the_child_nodes_that_are_ray_tested(e, 6),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_release_cell_statics() {
    Diff::new(entry!(0x0054_1c00, cell_state::release_cell_statics()))
        .goes_by_address(STATE_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_releasing_the_statics(e, 0),
            1 => prepare_releasing_the_statics(e, 1),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x0062_42f0])
        .run()
        .assert_same();
}

#[test]
fn state_tes_object_cell_create_cell_data() {
    Diff::new(entry!(
        0x0054_4630,
        cell_state::tes_object_cell_create_cell_data(Ptr<TESObjectCELL>)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_creating_cell_data_replaces_the_old_data_by_kind(e, 0),
        1 => prepare_creating_cell_data_replaces_the_old_data_by_kind(e, 1),
        2 => prepare_creating_cell_data_replaces_the_old_data_by_kind(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_tes_object_cell_add_activating_ref() {
    Diff::new(entry!(
        0x0054_55c0,
        cell_state::tes_object_cell_add_activating_ref(Ptr<TESObjectCELL>, Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_activating_references_are_linked_after_the_last_one(e, 0),
        1 => prepare_activating_references_are_linked_after_the_last_one(e, 1),
        2 => prepare_activating_references_are_linked_after_the_last_one(e, 2),
        3 => prepare_activating_references_are_linked_after_the_last_one(e, 3),
        4 => prepare_activating_references_are_linked_after_the_last_one(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_remove_reference_obstacles() {
    Diff::new(entry!(
        0x0055_76c0,
        cell_state::remove_reference_obstacles(Ptr<TESObjectCELL>)
    ))
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_obstacles_are_removed_for_flagged_references_and_doors(e))
    .run()
    .assert_same();
}

#[test]
fn state_visit_reference_owners() {
    Diff::new(entry!(
        0x0055_70d0,
        cell_state::visit_reference_owners(Ptr<TESObjectCELL>)
    ))
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| {
        prepare_reference_owner_objects_are_called_for_the_references_of_form_type_0x25(e)
    })
    .run()
    .assert_same();
}

#[test]
fn state_register_loaded_marker() {
    Diff::new(entry!(
        0x0054_5960,
        cell_state::register_loaded_marker(Ptr<TESObjectCELL>, Ptr) -> Ptr
    ))
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_marker_registration_needs_loaded_data_a_reference_and_a_marker_form(e, 1),
        1 => prepare_marker_registration_needs_loaded_data_a_reference_and_a_marker_form(e, 3),
        2 => prepare_marker_registration_needs_loaded_data_a_reference_and_a_marker_form(e, 5),
        3 => prepare_the_node_of_a_marker_reference_is_cached_or_built(e, 0),
        4 => prepare_the_node_of_a_marker_reference_is_cached_or_built(e, 1),
        5 => prepare_the_node_of_a_marker_reference_is_cached_or_built(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_tes_object_cell_update_morph_controllers_only() {
    Diff::new(entry!(
        0x0055_2790,
        cell_state::tes_object_cell_update_morph_controllers_only(Ptr)
    ))
    .goes_by_address(STATE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_morph_walk_updates_every_node_with_a_controller(e, 0),
        1 => prepare_morph_walk_updates_every_node_with_a_controller(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_tes_object_cell_process_addon_nodes_for_refs() {
    Diff::new(entry!(
        0x0055_77b0,
        cell_state::tes_object_cell_process_addon_nodes_for_refs(Ptr<TESObjectCELL>, u8)
    ))
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_addon_nodes_are_added_or_removed_for_references_with_a_3d(e, 0),
        1 => prepare_addon_nodes_are_added_or_removed_for_references_with_a_3d(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_destroy_loaded_members() {
    Diff::new(entry!(
        0x0054_5200,
        cell_state::destroy_loaded_members(Ptr<LoadedCellData>)
    ))
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_the_loaded_data_members_are_destroyed_in_reverse_order(e))
    .run()
    .assert_same();
}

#[test]
fn state_construct_loaded_data() {
    Diff::new(entry!(
        0x0054_4f60,
        cell_state::construct_loaded_data(Ptr<LoadedCellData>) -> Ptr<LoadedCellData>
    ))
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_building_the_loaded_data_constructs_every_member(e))
    .run()
    .assert_same();
}

#[test]
fn state_prepare_cell_detach() {
    Diff::new(entry!(
        0x0055_7c40,
        cell_state::prepare_cell_detach(Ptr<TESObjectCELL>)
    ))
    .goes_by_address(STATE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_detach_preparation_clears_the_fade_and_detaches_type_6_nodes(e, 0),
        1 => prepare_the_detach_preparation_clears_the_fade_and_detaches_type_6_nodes(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_map_emittance_references() {
    Diff::new(entry!(
        0x0054_52c0,
        cell_state::map_emittance_references(Ptr<TESObjectCELL>, Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(STATE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_emittance_references_are_mapped_and_large_ones_listed(e, 0),
        1 => prepare_emittance_references_are_mapped_and_large_ones_listed(e, 1),
        2 => prepare_emittance_references_are_mapped_and_large_ones_listed(e, 2),
        3 => prepare_emittance_references_are_mapped_and_large_ones_listed(e, 3),
        4 => prepare_emittance_references_are_mapped_and_large_ones_listed(e, 4),
        5 => prepare_emittance_references_are_mapped_and_large_ones_listed(e, 5),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_tes_object_cell_init_statics() {
    Diff::new(entry!(
        0x0054_1b80,
        cell_state::tes_object_cell_init_statics()
    ))
    .goes_by_address(STATE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_init_statics_raises_a_setting_above_2048_variant_0(e),
        1 => prepare_init_statics_raises_a_setting_above_2048_variant_1(e),
        2 => prepare_init_statics_raises_a_setting_above_2048_variant_2(e),
        3 => prepare_init_statics_raises_a_setting_above_2048_variant_3(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_write_cell_buffer() {
    Diff::new(entry!(
        0x0055_5630,
        cell_state::write_cell_buffer(Ptr<TESObjectCELL>, Ptr)
    ))
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_save_to_buffer_writes_the_parts_the_buffer_asks_for(e, 0),
        1 => prepare_save_to_buffer_writes_the_parts_the_buffer_asks_for(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_add_reference_obstacles() {
    Diff::new(entry!(
        0x0055_75d0,
        cell_state::add_reference_obstacles(Ptr<TESObjectCELL>)
    ))
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_obstacles_are_added_for_flagged_references_and_open_doors(e))
    .run()
    .assert_same();
}

#[test]
fn state_render_test_views() {
    Diff::new(entry!(0x0055_8330, cell_state::render_test_views(Ptr, Ptr, Ptr) -> bool))
        .goes_by_address(STATE_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_the_test_cell_is_rendered_from_24_orientations(e),
            1 => prepare_every_orientation_is_tried_even_after_a_failure(e),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x0052_4ac0])
        .goes_by_address(&[0x004a_0c90])
        .run()
        .assert_same();
}

#[test]
fn state_read_cell_buffer() {
    Diff::new(entry!(
        0x0055_5740,
        cell_state::read_cell_buffer(Ptr<TESObjectCELL>, Ptr)
    ))
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_load_from_buffer_reads_the_parts_the_buffer_asks_for(e, 0),
        1 => prepare_load_from_buffer_reads_the_parts_the_buffer_asks_for(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_finish_detail_fade() {
    Diff::new(entry!(
        0x0055_7ae0,
        cell_state::finish_detail_fade(Ptr<TESObjectCELL>)
    ))
    .goes_by_address(&[0x00b6_bb30])
    .goes_by_address(STATE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_the_fade_to_high_detail_finishes_the_nodes_that_qualify(e))
    .run()
    .assert_same();
}

#[test]
fn state_tes_object_cell_save() {
    Diff::new(entry!(
        0x0054_1e80,
        cell_state::tes_object_cell_save(Ptr<TESObjectCELL>, Ptr) -> bool
    ))
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_saving_a_cell_in_a_master_file(e, 0),
        1 => prepare_saving_a_cell_in_a_master_file(e, 1),
        2 => prepare_saving_a_cell_depends_on_its_references(e, 0),
        3 => prepare_saving_a_cell_depends_on_its_references(e, 1),
        4 => prepare_saving_a_cell_depends_on_its_references(e, 2),
        5 => prepare_saving_a_cell_depends_on_its_references(e, 3),
        6 => prepare_saving_a_cell_depends_on_its_references(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_tes_object_cell_attach_multi_bound_nodes() {
    Diff::new(entry!(
        0x0054_5a30,
        cell_state::tes_object_cell_attach_multi_bound_nodes(Ptr<TESObjectCELL>)
    ))
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_multibound_nodes_without_a_parent_are_attached_to_the_cells_child(e, 0),
        1 => prepare_multibound_nodes_without_a_parent_are_attached_to_the_cells_child(e, 1),
        2 => prepare_multibound_nodes_without_a_parent_are_attached_to_the_cells_child(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_cell_save_size() {
    Diff::new(entry!(
        0x0055_4b90,
        cell_state::cell_save_size(Ptr<TESObjectCELL>, u32) -> u16
    ))
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_save_size_sums_the_parts_for_the_flags(e, 0),
        1 => prepare_save_size_sums_the_parts_for_the_flags(e, 1),
        2 => prepare_save_size_sums_the_parts_for_the_flags(e, 2),
        3 => prepare_save_size_reports_what_it_added_when_the_trace_is_on(e, 0),
        4 => prepare_save_size_reports_what_it_added_when_the_trace_is_on(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_compare_group_order() {
    Diff::new(entry!(
        0x0054_34d0,
        cell_state::compare_group_order(Ptr<TESObjectCELL>, Ptr) -> bool
    ))
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_cells_order_against_group_headers(e, 0),
        1 => prepare_cells_order_against_group_headers(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_update_terrain_references() {
    Diff::new(entry!(0x0055_74d0, cell_state::update_terrain_references(Ptr<TESObjectCELL>)))
       .goes_by_address(&[0x0057_5d70])
       .goes_by_address(STATE_CALLS)


       .inputs(&[Input::Of(&[0,1,2,3,4])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_terrain_is_told_about_every_reference_of_an_exterior_scene(e),
1=>prepare_terrain_is_left_alone_when_the_scene_or_the_reference_does_not_qualify_variant_0(e),
2=>prepare_terrain_is_left_alone_when_the_scene_or_the_reference_does_not_qualify_variant_1(e),
3=>prepare_terrain_is_left_alone_when_the_scene_or_the_reference_does_not_qualify_variant_2(e),
4=>prepare_terrain_is_left_alone_when_the_scene_or_the_reference_does_not_qualify_variant_3(e),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn state_tes_object_cell_init_item() {
    Diff::new(entry!(
        0x0054_2d40,
        cell_state::tes_object_cell_init_item(Ptr<TESObjectCELL>)
    ))
    .goes_by_address(&[
        0x0046_23f0,
        0x0046_e8a0,
        0x0085_8730,
        GAME_FINISH_A,
        GAME_FINISH_B,
    ])
    .goes_by_address(STATE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_init_item_of_an_initialized_cell_only_walks_the_children(e),
        1 => prepare_init_item_of_an_interior_warns_about_a_long_name_and_errors(e),
        2 => prepare_init_item_of_an_exterior_names_its_world_and_missing_template(e),
        3 => prepare_init_item_of_an_exterior_without_a_world_space(e),
        4 => prepare_init_item_without_errors_prints_nothing(e, 0),
        5 => prepare_init_item_without_errors_prints_nothing(e, 1),
        6 => prepare_init_item_initializes_every_reference_and_follows_the_ones_that_move(e),
        7 => prepare_init_item_derives_the_north_rotation_from_the_player_helper(e, 0),
        8 => prepare_init_item_derives_the_north_rotation_from_the_player_helper(e, 1),
        9 => prepare_init_item_initializes_the_nav_meshes(e),
        10 => prepare_init_item_finishes_a_pending_save_game_load(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x004f_ffe0])
    .run()
    .assert_same();
}

#[test]
fn state_build_group_header() {
    Diff::new(entry!(
        0x0054_3f50,
        cell_state::build_group_header(Ptr<TESObjectCELL>, Ptr, Ptr)
    ))
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
    ])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_cells_build_the_header_of_their_group(e, 0),
        1 => prepare_cells_build_the_header_of_their_group(e, 1),
        2 => prepare_cells_build_the_header_of_their_group(e, 2),
        3 => prepare_cells_build_the_header_of_their_group(e, 3),
        4 => prepare_cells_build_the_header_of_their_group(e, 4),
        5 => prepare_cells_build_the_header_of_their_group(e, 5),
        6 => prepare_cells_build_the_header_of_their_group(e, 6),
        7 => prepare_cells_build_the_header_of_their_group(e, 7),
        8 => prepare_cells_build_the_header_of_their_group(e, 8),
        9 => prepare_cells_build_the_header_of_their_group(e, 9),
        10 => prepare_cells_build_the_header_of_their_group(e, 10),
        11 => prepare_cells_build_the_header_of_their_group(e, 11),
        12 => prepare_cells_build_the_header_of_their_group(e, 12),
        13 => prepare_cells_build_the_header_of_their_group(e, 13),
        14 => prepare_cells_build_the_header_of_their_group(e, 14),
        15 => prepare_cells_build_the_header_of_their_group(e, 15),
        16 => prepare_cells_build_the_header_of_their_group(e, 16),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_clear_loaded_data() {
    Diff::new(entry!(
        0x0054_5030,
        cell_state::clear_loaded_data(Ptr<TESObjectCELL>)
    ))
    .goes_by_address(&[0x0056_9990])
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_releasing_the_loaded_data_clears_what_it_holds(e, 0),
        1 => prepare_releasing_the_loaded_data_clears_what_it_holds(e, 1),
        2 => prepare_releasing_the_loaded_data_clears_what_it_holds(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_tes_object_cell_queue_references() {
    Diff::new(entry!(
        0x0055_71a0,
        cell_state::tes_object_cell_queue_references(Ptr<TESObjectCELL>, u8)
    ))
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_queue_references_goes_through_the_marker_forms_first(e, 0),
        1 => prepare_queue_references_goes_through_the_marker_forms_first(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_compare_cell_order() {
    Diff::new(entry!(
        0x0054_3230,
        cell_state::compare_cell_order(Ptr<TESObjectCELL>, Ptr) -> bool
    ))
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27, 28,
    ])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_cells_save_in_a_fixed_order(e, 0),
        1 => prepare_cells_save_in_a_fixed_order(e, 1),
        2 => prepare_cells_save_in_a_fixed_order(e, 2),
        3 => prepare_cells_save_in_a_fixed_order(e, 3),
        4 => prepare_cells_save_in_a_fixed_order(e, 4),
        5 => prepare_cells_save_in_a_fixed_order(e, 5),
        6 => prepare_cells_save_in_a_fixed_order(e, 6),
        7 => prepare_cells_save_in_a_fixed_order(e, 7),
        8 => prepare_cells_save_in_a_fixed_order(e, 8),
        9 => prepare_cells_save_in_a_fixed_order(e, 9),
        10 => prepare_cells_save_in_a_fixed_order(e, 10),
        11 => prepare_cells_save_in_a_fixed_order(e, 11),
        12 => prepare_cells_save_in_a_fixed_order(e, 12),
        13 => prepare_cells_save_in_a_fixed_order(e, 13),
        14 => prepare_cells_save_in_a_fixed_order(e, 14),
        15 => prepare_a_form_that_does_not_cast_to_a_cell_is_not_after_it(e),
        16 => prepare_cells_order_against_forms_of_other_types(e, 0),
        17 => prepare_cells_order_against_forms_of_other_types(e, 1),
        18 => prepare_cells_order_against_forms_of_other_types(e, 2),
        19 => prepare_cells_order_against_forms_of_other_types(e, 3),
        20 => prepare_cells_order_against_forms_of_other_types(e, 4),
        21 => prepare_cells_order_against_forms_of_other_types(e, 5),
        22 => prepare_cells_order_against_forms_of_other_types(e, 6),
        23 => prepare_cells_order_against_forms_of_other_types(e, 7),
        24 => prepare_cells_order_against_forms_of_other_types(e, 8),
        25 => prepare_cells_order_against_forms_of_other_types(e, 9),
        26 => prepare_cells_order_against_forms_of_other_types(e, 10),
        27 => prepare_cells_order_against_forms_of_other_types(e, 11),
        28 => prepare_cells_order_against_forms_of_other_types(e, 12),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_cell_differs() {
    Diff::new(entry!(
        0x0054_3c50,
        cell_state::cell_differs(Ptr<TESObjectCELL>, Ptr) -> bool
    ))
    .goes_by_address(STATE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25,
    ])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_comparing_cells_finds_every_kind_of_difference_variant_0(e, 0),
        1 => prepare_comparing_cells_finds_every_kind_of_difference_variant_0(e, 1),
        2 => prepare_comparing_cells_finds_every_kind_of_difference_variant_0(e, 2),
        3 => prepare_comparing_cells_finds_every_kind_of_difference_variant_0(e, 3),
        4 => prepare_comparing_cells_finds_every_kind_of_difference_variant_0(e, 4),
        5 => prepare_comparing_cells_finds_every_kind_of_difference_variant_0(e, 5),
        6 => prepare_comparing_cells_finds_every_kind_of_difference_variant_0(e, 6),
        7 => prepare_comparing_cells_finds_every_kind_of_difference_variant_0(e, 7),
        8 => prepare_comparing_cells_finds_every_kind_of_difference_variant_0(e, 8),
        9 => prepare_comparing_cells_finds_every_kind_of_difference_variant_0(e, 9),
        10 => prepare_comparing_cells_finds_every_kind_of_difference_variant_0(e, 10),
        11 => prepare_comparing_cells_finds_every_kind_of_difference_variant_0(e, 11),
        12 => prepare_comparing_cells_finds_every_kind_of_difference_variant_0(e, 12),
        13 => prepare_comparing_cells_finds_every_kind_of_difference_variant_1(e, 0),
        14 => prepare_comparing_cells_finds_every_kind_of_difference_variant_1(e, 1),
        15 => prepare_comparing_cells_finds_every_kind_of_difference_variant_1(e, 2),
        16 => prepare_comparing_cells_finds_every_kind_of_difference_variant_1(e, 3),
        17 => prepare_comparing_cells_finds_every_kind_of_difference_variant_1(e, 4),
        18 => prepare_comparing_cells_finds_every_kind_of_difference_variant_1(e, 5),
        19 => prepare_comparing_cells_finds_every_kind_of_difference_variant_1(e, 6),
        20 => prepare_comparing_cells_finds_every_kind_of_difference_variant_1(e, 7),
        21 => prepare_comparing_cells_finds_every_kind_of_difference_variant_1(e, 8),
        22 => prepare_comparing_cells_finds_every_kind_of_difference_variant_1(e, 9),
        23 => prepare_comparing_cells_finds_every_kind_of_difference_variant_1(e, 10),
        24 => prepare_comparing_cells_finds_every_kind_of_difference_variant_1(e, 11),
        25 => prepare_comparing_cells_finds_every_kind_of_difference_variant_1(e, 12),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_destroy_exterior_cell() {
    Diff::new(entry!(
        0x0054_1810,
        cell_state::destroy_exterior_cell(Ptr<TESObjectCELL>)
    ))
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_destructor_releases_everything_of_a_live_exterior_cell(e),
        1 => prepare_destructor_skips_the_release_work_for_a_flagged_form(e),
        2 => prepare_destructor_without_a_world_space_does_not_release_the_cell(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0058_7760, 0x0054_cd20])
    .run()
    .assert_same();
}

#[test]
fn state_tes_object_cell_save_references() {
    Diff::new(entry!(
        0x0054_2040,
        cell_state::tes_object_cell_save_references(Ptr<TESObjectCELL>, Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(&[0x0099_38d0])
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_saving_references_filters_sorts_and_saves(e, 0),
        1 => prepare_saving_references_filters_sorts_and_saves(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}

#[test]
fn state_tes_object_cell_create_duplicate_form() {
    Diff::new(entry!(
        0x0054_36e0,
        cell_state::tes_object_cell_create_duplicate_form(
            Ptr<TESObjectCELL>,
            u32,
            u32,
        ) -> Ptr<TESObjectCELL>
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_duplicating_an_interior_gives_nothing(e),
        1 => prepare_duplicating_an_exterior_cell_duplicates_land_nav_meshes_and_references(e),
        2 => prepare_duplicating_a_persistent_exterior_cell_keeps_persistent_references(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0054_8230])
    .run()
    .assert_same();
}

#[test]
fn state_save_cell_record() {
    Diff::new(entry!(
        0x0054_1ce0,
        cell_state::save_cell_record(Ptr<TESObjectCELL>)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_saving_the_interior_record(e),
        1 => prepare_saving_the_exterior_record(e, 0),
        2 => prepare_saving_the_exterior_record(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0058_f080])
    .run()
    .assert_same();
}

#[test]
fn state_water_height_at_position() {
    Diff::new(entry!(
        0x0054_7250,
        cell_state::water_height_at_position(Ptr<TESObjectCELL>, Ptr, Ptr) -> bool
    ))
    .goes_by_address(STATE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_water_height_at_a_position_takes_the_highest_containing_reference(e),
        1 => prepare_the_water_height_at_a_position_without_water_references(e, 0),
        2 => prepare_the_water_height_at_a_position_without_water_references(e, 1),
        3 => prepare_the_water_height_at_a_position_without_water_references(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_check_test_frame() {
    Diff::new(entry!(0x0055_8430, cell_state::check_test_frame(Ptr, Ptr, Ptr, Ptr) -> bool))
        .goes_by_address(STATE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_one_frame_is_rendered_and_checked_against_the_limits(e),
            1 => prepare_a_failing_frame_without_a_callback_only_fails(e),
            2 => prepare_a_frame_over_a_limit_reports_the_record_limit_0(e),
            3 => prepare_a_frame_over_a_limit_reports_the_record_limit_1(e),
            4 => prepare_a_frame_over_a_limit_reports_the_record_limit_2(e),
            5 => prepare_a_frame_over_a_limit_reports_the_record_limit_3(e),
            6 => prepare_a_frame_over_a_limit_reports_the_record_limit_4(e),
            7 => prepare_a_frame_over_a_limit_reports_the_record_limit_5(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn state_tes_object_cell_tes_object_cell() {
    Diff::new(entry!(
        0x0054_15b0,
        cell_state::tes_object_cell_tes_object_cell(Ptr<TESObjectCELL>) -> Ptr<TESObjectCELL>
    ))
    .goes_by_address(STATE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_constructor_sets_the_default_state(e))
    .run()
    .assert_same();
}

#[test]
fn state_sort_loaded_references() {
    Diff::new(entry!(
        0x0054_4ce0,
        cell_state::sort_loaded_references(Ptr<TESObjectCELL>)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(&[0x0058_7870, 0x0056_9ac0, 0x0056_a250])
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_building_the_loaded_data_sorts_the_references(e, 0),
        1 => prepare_building_the_loaded_data_sorts_the_references(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_register_marker_room() {
    Diff::new(entry!(
        0x0054_5740,
        cell_state::register_marker_room(Ptr<TESObjectCELL>, Ptr) -> Ptr
    ))
    .goes_by_address(&[0x0056_9920])
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_marker_registration_needs_loaded_data_a_reference_and_a_marker_form(e, 0),
        1 => prepare_marker_registration_needs_loaded_data_a_reference_and_a_marker_form(e, 2),
        2 => prepare_marker_registration_needs_loaded_data_a_reference_and_a_marker_form(e, 4),
        3 => prepare_marker_references_get_their_room_registered(e, 0),
        4 => prepare_marker_references_get_their_room_registered(e, 1),
        5 => prepare_marker_references_get_their_room_registered(e, 2),
        6 => prepare_marker_references_get_their_room_registered(e, 3),
        7 => prepare_marker_references_without_a_room_get_one_by_form(e, 0),
        8 => prepare_marker_references_without_a_room_get_one_by_form(e, 1),
        9 => prepare_marker_references_without_a_room_get_one_by_form(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_tes_object_cell_attach_to_world() {
    Diff::new(entry!(
        0x0055_2970,
        cell_state::tes_object_cell_attach_to_world(Ptr<TESObjectCELL>, Ptr)
    ))
    .goes_by_address(STATE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_attach_to_world_attaches_the_3d_and_registers_the_nodes(e),
        1 => prepare_attach_to_world_without_world_or_nav_meshes_and_with_a_filled_array(e),
        2 => prepare_attach_to_world_builds_the_terrain_of_an_exterior_cell_with_a_world(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00c6_a640, 0x0054_b950, 0x0054_ba80])
    .run()
    .assert_same();
}

#[test]
fn state_load_cell_record() {
    Diff::new(entry!(
        0x0054_22d0,
        cell_state::load_cell_record(Ptr<TESObjectCELL>, Ptr) -> bool
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .goes_by_address(STATE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_load_rejects_other_records_and_loads_the_base_form_first(e, 0),
        1 => prepare_load_rejects_other_records_and_loads_the_base_form_first(e, 1),
        2 => prepare_load_reads_the_cell_flags_of_an_interior(e),
        3 => prepare_load_reads_the_cell_flags_of_an_exterior(e),
        4 => prepare_load_reads_and_swaps_the_cell_data_blocks(e, 0),
        5 => prepare_load_reads_and_swaps_the_cell_data_blocks(e, 1),
        6 => prepare_load_reads_and_swaps_the_cell_data_blocks(e, 2),
        7 => prepare_load_reads_and_swaps_the_cell_data_blocks(e, 3),
        8 => prepare_load_reads_the_simple_chunks(e),
        9 => prepare_load_hands_names_bounds_and_textures_to_their_owners(e),
        10 => prepare_load_creates_the_impact_swap_data_once_and_forwards_extra_data(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0047_2890, 0x0058_f180])
    .run()
    .assert_same();
}

#[test]
fn state_tes_object_cell_detach() {
    Diff::new(entry!(
        0x0055_2bd0,
        cell_state::tes_object_cell_detach(Ptr<TESObjectCELL>, bool)
    ))
    .goes_by_address(&[0x0044_5670, 0x0054_b950, 0x0054_ba80])
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_detach_takes_the_cell_out_of_the_scene_in_order(e),
        1 => {
            prepare_detach_skips_terrain_update_and_changes_when_the_state_object_and_form_say_so(e)
        }
        2 => prepare_detach_does_nothing_for_other_states_and_detaches_havok_on_request(e, 0),
        3 => prepare_detach_does_nothing_for_other_states_and_detaches_havok_on_request(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_write_saved_cell() {
    Diff::new(entry!(
        0x0055_4d30,
        cell_state::write_saved_cell(Ptr<TESObjectCELL>, u32)
    ))
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_save_game_writes_every_part_and_fills_the_block_length(e),
        1 => prepare_save_game_without_owner_writes_a_zero_id(e),
        2 => prepare_save_game_reports_overlong_blocks_and_the_trace(e, 0),
        3 => prepare_save_game_reports_overlong_blocks_and_the_trace(e, 1),
        4 => prepare_save_game_reports_overlong_blocks_and_the_trace(e, 2),
        5 => prepare_save_game_reports_overlong_blocks_and_the_trace(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_read_saved_cell() {
    Diff::new(entry!(
        0x0055_4fd0,
        cell_state::read_saved_cell(Ptr<TESObjectCELL>, u32, u32)
    ))
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_load_game_reads_every_part_of_a_current_version(e),
        1 => prepare_load_game_of_an_old_version_reads_the_time_after_the_seen_data(e),
        2 => prepare_load_game_creates_an_exterior_seen_data_for_an_exterior_cell(e),
        3 => prepare_load_game_reports_a_wrong_block_marker(e, 0),
        4 => prepare_load_game_reports_a_wrong_block_marker(e, 1),
        5 => prepare_load_game_reports_overruns_and_underruns_of_the_block(e, 0),
        6 => prepare_load_game_reports_overruns_and_underruns_of_the_block(e, 1),
        7 => prepare_load_game_reports_overruns_and_underruns_of_the_block(e, 2),
        8 => prepare_load_game_reports_overruns_and_underruns_of_the_block(e, 3),
        9 => prepare_load_game_reports_overruns_and_underruns_of_the_block(e, 4),
        10 => prepare_load_game_reports_overruns_and_underruns_of_the_block(e, 5),
        11 => prepare_load_game_reads_the_time_and_the_seen_data_only_when_flagged(e, 0),
        12 => prepare_load_game_reads_the_time_and_the_seen_data_only_when_flagged(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn state_tes_object_cell_save_render_failure_data() {
    Diff::new(entry!(
        0x0055_86e0,
        cell_state::tes_object_cell_save_render_failure_data(Ptr)
    ))
    .goes_by_address(STATE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_first_failure_of_an_interior_cell_creates_the_file_with_a_header(e),
        1 => prepare_a_second_failure_of_the_same_cell_appends_a_line(e),
        2 => prepare_exterior_file_names_carry_the_world_space_the_coordinates_and_the_cell_name(
            e, 0,
        ),
        3 => prepare_exterior_file_names_carry_the_world_space_the_coordinates_and_the_cell_name(
            e, 1,
        ),
        4 => prepare_a_null_failure_record_forgets_the_last_cell(e),
        5 => prepare_the_jg_seam_names_an_exterior_cell_in_the_file_variant_0(e),
        6 => prepare_the_jg_seam_names_an_exterior_cell_in_the_file_variant_1(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00a5_92c0])
    .run()
    .assert_same();
}

#[test]
fn state_build_interior_world() {
    Diff::new(entry!(
        0x0055_2dc0,
        cell_state::build_interior_world(Ptr<TESObjectCELL>)
    ))
    .goes_by_address(STATE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_interior_world_is_built_from_its_parts_and_stored_in_the_extra_data(e),
        1 => prepare_interior_world_without_water_and_with_an_existing_listener_singleton(e),
        2 => prepare_world_creation_is_skipped_for_exterior_cells_and_cells_with_a_world(e, 0),
        3 => prepare_world_creation_is_skipped_for_exterior_cells_and_cells_with_a_world(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[
        0x00c6_81c0,
        0x00c6_9010,
        0x00c6_a640,
        0x0054_71e0,
        0x00c6_8750,
        0x00c9_0db0,
    ])
    .goes_by_address(&[0x0061_f460, 0x0062_42a0])
    .goes_by_address(&[0x004a_3f10, 0x0054_c030])
    .run()
    .assert_same();
}

#[test]
fn state_build_exterior_world() {
    Diff::new(entry!(0x0055_4010, cell_state::build_exterior_world(Ptr) -> Ptr))
        .goes_by_address(STATE_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_exterior_world_is_built_in_the_games_order(e),
            1 => prepare_exterior_world_keeps_an_existing_listener_singleton(e, 0),
            2 => prepare_exterior_world_keeps_an_existing_listener_singleton(e, 1),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x00c6_81c0, 0x00c6_a640, 0x00c6_8750, 0x00c9_0db0])
        .goes_by_address(&[0x0061_f460, 0x0062_42a0])
        .goes_by_address(&[0x004a_3f10])
        .run()
        .assert_same();
}

#[test]
fn state_tes_object_cell_load_3d() {
    Diff::new(entry!(
        0x0054_5cf0,
        cell_state::tes_object_cell_load_3d(Ptr<TESObjectCELL>) -> Ptr
    ))
    .goes_by_address(&[0x0046_23f0])
    .goes_by_address(STATE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_load_3d_builds_the_node_tree_of_a_cell(e, 0),
        1 => prepare_load_3d_builds_the_node_tree_of_a_cell(e, 1),
        2 => prepare_load_3d_leaves_the_loader_alone_when_it_says_so(e, 0),
        3 => prepare_load_3d_leaves_the_loader_alone_when_it_says_so(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00a5_b950])
    .goes_by_address(&[0x00c3_5e00, 0x00c3_7ec0])
    .run()
    .assert_same();
}

#[test]
fn state_tes_object_cell_render_test_cell() {
    Diff::new(entry!(
        0x0055_7dd0,
        cell_state::tes_object_cell_render_test_cell(Ptr, Ptr, u8)
    ))
    .goes_by_address(STATE_CALLS)
    .translation_calls_plainly(&[0x0055_8200, 0x0055_8220])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_test_cell_does_nothing_without_a_3d(e, 0),
        1 => prepare_the_test_cell_does_nothing_without_a_3d(e, 1),
        2 => prepare_the_test_cell_is_rendered_from_the_player_position(e),
        3 => prepare_a_failed_test_cell_prints_the_failure_message(e),
        4 => prepare_the_test_cell_is_rendered_from_the_navmesh_triangle_centres(e),
        5 => prepare_the_test_cell_is_rendered_from_the_reference_positions(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x005a_e380])
    .run()
    .assert_same();
}
