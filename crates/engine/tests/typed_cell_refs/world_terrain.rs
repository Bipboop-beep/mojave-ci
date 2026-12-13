use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::{args, entry, Engine, Ptr, Ret};
use engine_typed::cell_refs::world_terrain;
use std::cell::RefCell;
use std::rc::Rc;
use world_terrain::{CoordData, LoadedLandData, OffsetData, TESObjectLAND, TESWorldSpace};
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const ADD_CELL: u32 = 0x0058_7670;
const ADD_CHUNK_ARRAY: u32 = 0x0048_5710;
const ADD_CHUNK_BLOCK: u32 = 0x0048_56f0;
const ADD_CHUNK_DATA: u32 = 0x0048_5990;
const ADD_CHUNK_U16: u32 = 0x0048_5950;
const ADD_CHUNK_U32: u32 = 0x0048_5910;
const ADD_CHUNK_U8: u32 = 0x0048_58f0;
const ALLOCATE: u32 = 0x0040_1000;
const ARRAY_ELEMENT_ADDRESS: u32 = 0x0087_7a30;
const BASE_OFFSET: u32 = 0x1_0000;
const BLEND_BLOCK_WORDS: u32 = 0x011a_9bd0;
const BORDER_EVEN_BLUE: u32 = 0x011c_9fac;
const BORDER_EVEN_GREEN: u32 = 0x011c_a024;
const BORDER_EVEN_RED: u32 = 0x011c_9ff4;
const BORDER_ODD_BLUE: u32 = 0x011c_9fc8;
const BORDER_ODD_GREEN: u32 = 0x011c_9f9c;
const BORDER_ODD_RED: u32 = 0x011c_9f20;
const BORDER_OWNER_SLOT: u32 = 0xe8;
const BOUND_COMPUTE_FROM_DATA: u32 = 0x00a7_ee30;
const BYTE_RANGE_NOTHING: u32 = 0x0040_fbe0;
const CELL_ADD_REFERENCE: u32 = 0x0054_8230;
const CELL_CONTAINS_POINT: u32 = 0x0055_0200;
const CELL_DISTANCE_TO_POINT: u32 = 0x0054_fb70;
const CELL_DUPLICATE: u32 = 0x0054_f300;
const CELL_FILL_LIST_FIRST: u32 = 0x0054_b830;
const CELL_FILL_LIST_SECOND: u32 = 0x0054_b8c0;
const CELL_FIND_LAND_DATA_IN_FILE: u32 = 0x0055_0f60;
const CELL_FLAG_24_BIT_0: u32 = 0x0042_5fd0;
const CELL_FOR_REFERENCES_IN_RANGE: u32 = 0x0054_da20;
const CELL_GET_3D: u32 = 0x0054_5cb0;
const CELL_GET_DATA_X: u32 = 0x0054_4c30;
const CELL_GET_DATA_Y: u32 = 0x0054_4c60;
const CELL_GET_LAND: u32 = 0x0054_6fb0;
const CELL_GET_NODE: u32 = 0x0045_c9a0;
const CELL_GET_REGION_LIST: u32 = 0x0054_7110;
const CELL_GET_WORLD_SPACE: u32 = 0x0054_ddd0;
const CELL_SET_ALTERED: u32 = 0x0054_f400;
const CELL_SET_WORLD_SPACE: u32 = 0x0054_de10;
const CELL_TAG: u32 = 0x0118_72b4;
const CHILD_OWNER: u32 = 0x0058_5200;
const CHUNK_DATA: u32 = u32::from_le_bytes(*b"DATA");
const CHUNK_EDITOR_ID: u32 = u32::from_le_bytes(*b"EDID");
const CHUNK_MAX_COORDS: u32 = u32::from_le_bytes(*b"NAM9");
const CHUNK_MIN_COORDS: u32 = u32::from_le_bytes(*b"NAM0");
const COLOR_ADD: u32 = 0x0053_2e40;
const COLOR_SCALED: u32 = 0x0053_2f40;
const COLOR_TIMES_SCALAR: u32 = 0x0053_2f60;
const CREATE_OFFSET_DATA: u32 = 0x0058_8b00;
const CREATE_TANGENT_SPACE_SIMPLE: u32 = 0x00b5_4b60;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const DATA_HANDLER_CELL_FROM_COORD: u32 = 0x0046_1bc0;
const DATA_HANDLER_POINTER: u32 = 0x011c_3f2c;
const DATA_HANDLER_REGION_MANAGER: u32 = 0x0074_0940;
const DATA_HANDLER_WORD_AT_4: u32 = 0x0072_6070;
const DATA_HANDLER_WORLD_LIST: u32 = 0x0046_0140;
const DEALLOCATE: u32 = 0x0040_1030;
const DEFAULT_COLOR_WORDS: u32 = 0x011a_9be0;
const DEFAULT_LAND_TEXTURE: u32 = 0x011c_9f04;
const DEFAULT_NORMAL_WORDS: u32 = 0x011f_426c;
const DEFAULT_TRIANGLE_LIST: u32 = 0x011c_9ee8;
const DEFAULT_WATER: u32 = 0x011c_a53c;
const DOUBLE_FLOAT_MAX: u32 = 0x0102_31b0;
const DOUBLE_HUNDRED: u32 = 0x0101_7a40;
const DOUBLE_TWO: u32 = 0x0101_1590;
const DOUBLE_ZERO: u32 = 0x0101_2060;
const EDITOR_ID_COMPARE: u32 = 0x0040_4dc0;
const EDITOR_ID_LENGTH: u32 = 0x0047_4cb0;
const EH_VECTOR_CONSTRUCT: u32 = 0x00ec_782f;
const EXTERIOR_LOADER: u32 = 0x011d_ea10;
const EXTERIOR_LOADER_FLAG: u32 = 0x0052_8790;
const EXTRA_DATA_KEY: u32 = 0x011f_94bc;
const F32_1024: u32 = 0x0102_36e0;
const F32_128: u32 = 0x0101_e704;
const F32_4096: u32 = 0x0101_7a3c;
const F32_HALF: u32 = 0x0101_6248;
const F32_MINUS_2048: u32 = 0x0102_dcc4;
const F64_1024: u32 = 0x0101_ecb8;
const F64_127: u32 = 0x0102_dfe0;
const F64_128: u32 = 0x0102_e430;
const F64_2048: u32 = 0x0101_6968;
const F64_255: u32 = 0x0101_e568;
const F64_289: u32 = 0x0102_e428;
const F64_4096: u32 = 0x0101_7a10;
const F64_FIVE: u32 = 0x0102_0998;
const F64_FOUR: u32 = 0x0101_db80;
const F64_HALF: u32 = 0x0101_1588;
const F64_HUNDRED: u32 = 0x0101_7a40;
const F64_LARGEST: u32 = 0x0102_31b0;
const F64_LOWEST: u32 = 0x0102_41b0;
const F64_MILLIONTH: u32 = 0x0101_7cf8;
const F64_NINE: u32 = 0x0102_e438;
const F64_ONE: u32 = 0x0101_2070;
const F64_POINT_NINE: u32 = 0x0102_e440;
const F64_TENTH: u32 = 0x0101_ffa0;
const F64_THOUSANDTH: u32 = 0x0101_6978;
const F64_TWO: u32 = 0x0101_1590;
const F64_ZERO: u32 = 0x0101_2060;
const FILE: u32 = 0xf11e;
const FILE_ADVANCE_CHUNK: u32 = 0x0047_26f0;
const FILE_CHUNK_SIZE: u32 = 0x0040_1660;
const FILE_CURRENT_FORM_ID: u32 = 0x008d_8ac0;
const FILE_CURRENT_OFFSET: u32 = 0x0046_7bb0;
const FILE_IS_MASTER: u32 = 0x0047_1c20;
const FILE_MASTER: u32 = 0x0047_3c70;
const FILE_NEEDS_SWAP: u32 = 0x0040_1680;
const FILE_NEXT_CHUNK: u32 = 0x0047_26b0;
const FILE_READ_CHUNK: u32 = 0x0047_2890;
const FILE_READ_CHUNK_U16: u32 = 0x0047_2840;
const FILE_READ_CHUNK_U32: u32 = 0x0047_27f0;
const FILE_RECORD_TYPE: u32 = 0x0047_2660;
const FILE_SET_OFFSET: u32 = 0x0047_23a0;
const FILE_THREAD_SAFE: u32 = 0x0047_39b0;
const FINISH_DUPLICATE: u32 = 0x0058_8120;
const FLAG_FROM_WORLD_SPACE: u32 = 0x400;
const FLAG_HEIGHTS: u32 = 0x1;
const FLAG_LOADED: u32 = 0x8;
const FLOAT_MAX: u32 = 0x0040_4010;
const FLOAT_MAX_VALUE: u32 = 0x0101_6970;
const FLOAT_MIN: u32 = 0x0040_ebd0;
const FLOAT_MIN_VALUE: u32 = 0x0101_5f5c;
const FLOAT_MODULO: u32 = 0x004b_1520;
const FLOAT_ROUND: u32 = 0x0040_6d90;
const FLOAT_TO_INT: u32 = 0x0040_6d90;
const FORM_ADD_COMPILE_INDEX: u32 = 0x0048_5d50;
const FORM_BY_ID: u32 = 0x0048_39c0;
const FORM_CLOSE: u32 = 0x0048_5680;
const FORM_COMPARE_COMPONENTS: u32 = 0x0048_5270;
const FORM_COPY_COMPONENTS: u32 = 0x0048_51b0;
const FORM_CREATE_DUPLICATE: u32 = 0x0048_67a0;
const FORM_FILE_COUNT: u32 = 0x0055_04e0;
const FORM_FLAG_400: u32 = 0x0055_16c0;
const FORM_FLAG_4000: u32 = 0x0040_77c0;
const FORM_FLAG_8: u32 = 0x0040_13e0;
const FORM_GET_FILE: u32 = 0x0048_4e60;
const FORM_ID: u32 = 0x0084_e3a0;
const FORM_NAME_TEXT: u32 = 0x0050_a550;
const FORM_SAVES_BEFORE_FORM: u32 = 0x0048_4020;
const FORM_SAVES_BEFORE_HEADER: u32 = 0x0048_4150;
const FORM_SET_STATE: u32 = 0x0048_4ab0;
const FORM_START: u32 = 0x0048_55a0;
const FORM_TYPE: u32 = 0x0040_1170;
const FULL_NAME_SAVE: u32 = 0x0048_7010;
const GEOMETRY_DATA_LOCKED_POINTER: u32 = 0x0059_bb30;
const GEOMETRY_DATA_MARK_CHANGED: u32 = 0x00a6_7090;
const GEOMETRY_DATA_SET_SHARED: u32 = 0x00a6_7260;
const GEOMETRY_DATA_UNLOCK: u32 = 0x00a6_6a60;
const GEOMETRY_GET_DATA: u32 = 0x0054_95f0;
const GEOMETRY_GET_POSITIONS: u32 = 0x0049_ec60;
const GETTER_00460140: u32 = 0x0046_0140;
const GET_IMAGE_SPACE_RAW: u32 = 0x0080_41a0;
const GET_LOD_WATER_HEIGHT: u32 = 0x0045_cd80;
const GET_PERSISTENT_CELL: u32 = 0x005f_36f0;
const GRASS_DENSITY_SETTING: u32 = 0x011c_8dcc;
const GRASS_FORM_NAME: u32 = 0x0050_a550;
const GRASS_MAP_GET_AT: u32 = 0x0085_3130;
const GRASS_MAP_SET_AT: u32 = 0x0084_4700;
const GRASS_RECORD_CONSTRUCT: u32 = 0x00b6_00e0;
const GRASS_SAMPLE_OFFSETS: [i32; 9] = [-0x12, -0x11, -0x10, -1, 0, 1, 0x10, 0x11, 0x12];
const GRASS_SETTING_FLOAT: u32 = 0x0053_ca40;
const GRASS_SETTING_MAXIMUM: u32 = 0x011c_9f74;
const GRASS_SETTING_STEP: u32 = 0x011c_9fb8;
const GRASS_SETTING_THRESHOLD: u32 = 0x011c_9f38;
const GROUP_TAG: u32 = 0x0118_7020;
const HK_ARRAY_CAPACITY: u32 = 0x0062_a100;
const IMPACT_SWAP_COMPARE: u32 = 0x0058_f5c0;
const IMPACT_SWAP_INIT_ITEM: u32 = 0x0058_f210;
const IMPACT_SWAP_SAVE: u32 = 0x0058_f080;
const IS_FINITE: u32 = 0x00ec_7595;
const IS_MULTIBOUND_REF: u32 = 0x0043_9f90;
const IS_NAN: u32 = 0x00ec_75b1;
const LAND_FOLLOW_UP: u32 = 0x0053_fa40;
const LAND_HAS_VERTEX_ARRAYS: u32 = 0x0045_cb90;
const LAND_TEXTURE_FLAG_BYTE: u32 = 0x0054_1590;
const LARGEST_F32: u32 = 0x0101_6970;
const LIST_ADD: u32 = 0x005a_e3d0;
const LIST_CLEAR: u32 = 0x0047_0470;
const LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const LIST_DESTROY: u32 = 0x0047_02f0;
const LIST_FIRST_POSITION: u32 = 0x0089_1170;
const LIST_IS_EMPTY: u32 = 0x0082_56d0;
const LIST_MAP_CONSTRUCT: u32 = 0x0058_8fa0;
const LIST_NEXT: u32 = 0x0072_6070;
const LIST_NEXT_POSITION: u32 = 0x0072_6070;
const LIST_NODE_ITEM: u32 = 0x0068_15c0;
const LIST_REMOVE: u32 = 0x0090_5330;
const LOADING_MENU_VISIBLE: u32 = 0x0070_5e80;
const LOCAL_STRUCT_CONSTRUCT: u32 = 0x0068_15c0;
const LOCK_ENTER: u32 = 0x0045_38a0;
const LOCK_LEAVE: u32 = 0x0045_38c0;
const LOG: u32 = 0x005b_5e40;
const LOWEST_F32: u32 = 0x0101_5f5c;
const MAP_FIRST_POS: u32 = 0x004b_9ba0;
const MAP_GET: u32 = 0x0085_3130;
const MAP_GET_NEXT: u32 = 0x006b_7f20;
const MAP_REMOVE_ALL: u32 = 0x0043_8af0;
const MAP_REMOVE_AT: u32 = 0x0040_5430;
const MAP_SET_AT: u32 = 0x0084_4700;
const MEMORY_COPY: u32 = 0x0040_1460;
const MEMORY_FREE: u32 = 0x0040_1030;
const MEMORY_SET: u32 = 0x0040_3d30;
const MULTIBOUND_INTERSECTS_CELL: u32 = 0x0043_9940;
const MULTIBOUND_RADIUS: u32 = 0x0045_7990;
const NI_ALLOCATE_OBJECT: u32 = 0x00aa_13e0;
const NI_COLOR_CONSTRUCT: u32 = 0x0041_4430;
const NI_COLOR_DEFAULT_CONSTRUCT: u32 = 0x004a_7800;
const NI_LINES_CONSTRUCT: u32 = 0x00a7_46e0;
const NI_POINT2_CONSTRUCT: u32 = 0x0045_2dc0;
const NI_POINT2_LENGTH: u32 = 0x0058_9850;
const NI_POINT2_SUBTRACT: u32 = 0x004e_8880;
const NI_POINT3_ADD: u32 = 0x0043_9e90;
const NI_POINT3_ADD_IN_PLACE: u32 = 0x0063_c8a0;
const NI_POINT3_CONSTRUCT: u32 = 0x0041_6870;
const NI_POINT3_CROSS: u32 = 0x004b_3800;
const NI_POINT3_DEFAULT_CONSTRUCT: u32 = 0x0068_15c0;
const NI_POINT3_LENGTH: u32 = 0x0045_7990;
const NI_POINT3_NORMALIZE: u32 = 0x004a_0c10;
const NI_POINT3_SAME_XY: u32 = 0x0043_90c0;
const NI_POINT3_SCALE_BY: u32 = 0x004a_3760;
const NI_POINT3_SUBTRACT: u32 = 0x0043_9ef0;
const NI_POINT3_SUBTRACT_IN_PLACE: u32 = 0x0045_78c0;
const NI_POINT3_TIMES_SCALAR: u32 = 0x0045_bb20;
const NI_POINT3_UNITIZE_VECTORS: u32 = 0x00a7_e960;
const NI_POINT3_UNIT_VECTOR: u32 = 0x0052_5340;
const NODE_ATTACH_BORDER_SLOT: u32 = 0xdc;
const NODE_ATTACH_PROPERTY: u32 = 0x0043_9410;
const NODE_FIRST_GEOMETRY: u32 = 0x0045_bc00;
const NODE_SET_TRANSLATE: u32 = 0x0044_0460;
const NODE_SLOT_AS_GEOMETRY: u32 = 0x18;
const NODE_UPDATE: u32 = 0x00a5_9c60;
const NODE_UPDATE_PROPERTIES: u32 = 0x00a5_a040;
const NO_LIGHTING_PROPERTY_CONSTRUCT: u32 = 0x00b6_fc90;
const OBJECT_ADD_EXTRA_DATA: u32 = 0x00a5_bc40;
const OBJECT_FIELD_0X18: u32 = 0x0096_11e0;
const OBJECT_GET_PROPERTY: u32 = 0x00a5_9d30;
const OFFSET_DATA_CONSTRUCT: u32 = 0x0058_8c50;
const OFFSET_DATA_OF_FILE: u32 = 0x0058_8a90;
const OFFSET_DATA_SIZE: u32 = 0x18;
const PAGES: [u32; 24] = [
    0x0101_1000,
    0x0101_2000,
    0x0101_5000,
    0x0101_6000,
    0x0101_7000,
    0x0101_d000,
    0x0101_e000,
    0x0102_3000,
    0x0102_d000,
    0x0102_e000,
    0x0118_7000,
    0x011f_9000,
    0x0118_3000,
    0x0118_a000,
    0x0118_b000,
    0x011a_9000,
    0x011c_3000,
    0x011c_9000,
    0x011c_a000,
    0x011f_4000,
    0x011f_5000,
    0x0101_f000,
    0x011c_8000,
    0x011d_e000,
];
const PARENT_CELL: u32 = 0x007a_f430;
const PARENT_FOR: u32 = 0x0058_6390;
const PERCENT_EXTRA_DATA_CONSTRUCT: u32 = 0x0053_9f50;
const PREPARE_OBJECT: u32 = 0x00b5_7e30;
const PROPERTY_GET_TYPE: u32 = 0x0044_1110;
const PROPERTY_SLOT_BLEND_FIRST: u32 = 0xfc;
const PROPERTY_SLOT_BLEND_SECOND: u32 = 0x100;
const PROPERTY_SLOT_TANGENT_SPACE: u32 = 0xd4;
const RECORD_TYPE_CELL: u32 = 0x39;
const REFERENCE_BASE_FORM: u32 = 0x007a_f430;
const REFERENCE_MULTIBOUND_HALF_EXTENT: u32 = 0x0056_9880;
const REFERENCE_WORD_40: u32 = 0x008d_6f30;
const REGION_LIST_GET_DERIVED_DATA: u32 = 0x004f_6800;
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const SAVING_SWAPPED: u32 = 0x0040_1500;
const SCOPE_GUARD_ENTER: u32 = 0x0040_4eb0;
const SCOPE_GUARD_LEAVE: u32 = 0x0040_4ee0;
const SETTING_GET_FLOAT_ADDRESS: u32 = 0x0040_3e20;
const SETTING_GET_INT_ADDRESS: u32 = 0x0043_d4d0;
const SET_CLIMATE: u32 = 0x0087_ce80;
const SET_IMAGE_SPACE: u32 = 0x008d_8040;
const SET_LOD_WATER: u32 = 0x0044_2a80;
const SET_MUSIC_TYPE: u32 = 0x0081_0570;
const SET_PARENT_WORLD: u32 = 0x0058_63d0;
const SET_WATER: u32 = 0x004f_ebb0;
const SHADER_PROPERTY_CONSTRUCT: u32 = 0x00b6_6f50;
const SHADER_PROPERTY_FREE_RENDER_PASSES: u32 = 0x00ba_a000;
const SHADER_PROPERTY_SET_FLAGS: u32 = 0x00b6_6640;
const SHADER_PROPERTY_SET_TEXTURE_SET: u32 = 0x00b6_8660;
const SHADER_PROPERTY_SET_WORD_0X58: u32 = 0x005a_8060;
const SHADER_PROPERTY_SLOT_UPDATE: u32 = 0x9c;
const SIXTEEN_F32: u32 = 0x0101_e57c;
const SKIPPED_RECORD_TAG_01187338: u32 = 0x0118_7338;
const SLOT_EDITOR_ID: u32 = 0x130;
const SLOT_POSITION: u32 = 0x1f4;
const SMART_POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const SMART_POINTER_GET: u32 = 0x0055_9450;
const SPRINTF_S: u32 = 0x0040_6d00;
const SWAP_DWORD: u32 = 0x0040_1080;
const SWAP_MAP_OFFSET_BLOCK: u32 = 0x005a_6b10;
const SWAP_PAIR: u32 = 0x0046_2230;
const SWAP_WORD: u32 = 0x0040_7a90;
const TERRAIN_BLEND_FIRST: u32 = 0x006f_ce30;
const TERRAIN_BLEND_OBJECT: u32 = 0x006f_ceb0;
const TERRAIN_BLEND_SECOND: u32 = 0x006f_ce70;
const TERRAIN_CELL_GET_WORLD_SPACE: u32 = 0x0054_ddd0;
const TERRAIN_FLOAT_MAX: u32 = 0x0040_4010;
const TERRAIN_FLOAT_MIN: u32 = 0x0040_ebd0;
const TERRAIN_MANAGER_CONSTRUCT: u32 = 0x006f_c490;
const TERRAIN_NI_POINT2_CONSTRUCT: u32 = 0x0045_2dc0;
const TERRAIN_OBJECT_SHORT_FIRST: u32 = 0x004a_8ae0;
const TERRAIN_OBJECT_SHORT_SECOND: u32 = 0x0047_d3f0;
const TERRAIN_RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TES_GET_CELL: u32 = 0x0046_1c20;
const TES_GET_WORLD_SPACE: u32 = 0x004f_d3e0;
const TEXTURES_DIFFER: u32 = 0x0048_e4f0;
const TEXTURE_COMPARE: u32 = 0x0054_f600;
const TEXTURE_COPY: u32 = 0x0054_f500;
const TEXTURE_NAME_LENGTH: u32 = 0x0048_cee0;
const TEXTURE_NAME_TEXT: u32 = 0x0040_8da0;
const TEXTURE_SAVE: u32 = 0x0048_e370;
const TEXTURE_SET_AS_SHADER_SET: u32 = 0x0059_2cf0;
const TEXTURING_PROPERTY_AFTER_MAP: u32 = 0x00a6_a150;
const TEXTURING_PROPERTY_CONSTRUCT: u32 = 0x00a6_aa40;
const TEXTURING_PROPERTY_SET: u32 = 0x0066_b0d0;
const TRI_STRIPS_VERTEX_COUNT: u32 = 0x0045_6650;
const TYPE_TES_OBJECT_CELL: u32 = 0x0118_3fb4;
const UPDATE_DATA_CONSTRUCT: u32 = 0x0043_d410;
const VECTOR_CONSTRUCT: u32 = 0x0040_1050;
const VECTOR_CONSTRUCTOR: u32 = 0x0040_1050;
const WORD_AT_0C: u32 = 0x0084_e3a0;
const WORLD_SAVES_BEFORE: u32 = 0x0058_5100;
const WORLD_SPACE_GET_TERRAIN_MANAGER: u32 = 0x0058_6170;
const WORLD_SPACE_RECORD_TYPE: u32 = 0x0118_730c;
const TERRAIN_CALLS: &[u32] = &[
    0x0040_1000,
    0x0040_1030,
    0x0040_1050,
    0x0040_1080,
    0x0040_1170,
    0x0040_13e0,
    0x0040_1460,
    0x0040_1500,
    0x0040_1660,
    0x0040_1680,
    0x0040_3d30,
    0x0040_3e20,
    0x0040_4010,
    0x0040_4eb0,
    0x0040_4ee0,
    0x0040_5430,
    0x0040_6d00,
    0x0040_6d90,
    0x0040_77c0,
    0x0040_8da0,
    0x0040_ebd0,
    0x0040_f2a0,
    0x0040_fbe0,
    0x0041_4430,
    0x0041_6870,
    0x0042_5fd0,
    0x0043_9e90,
    0x0043_9ef0,
    0x0043_9f90,
    0x0043_d410,
    0x0043_d4d0,
    0x0044_0460,
    0x0044_1110,
    0x0044_2a80,
    0x0045_2dc0,
    0x0045_38a0,
    0x0045_38c0,
    0x0045_6650,
    0x0045_78c0,
    0x0045_7990,
    0x0045_bb20,
    0x0045_bc00,
    0x0045_cb90,
    0x0045_cd80,
    0x0046_0140,
    0x0046_1bc0,
    0x0046_1c20,
    0x0046_2230,
    0x0046_7bb0,
    0x0047_02f0,
    0x0047_0470,
    0x0047_1c20,
    0x0047_2660,
    0x0047_26b0,
    0x0047_26f0,
    0x0047_d3f0,
    0x0048_39c0,
    0x0048_4020,
    0x0048_4150,
    0x0048_4ab0,
    0x0048_4e60,
    0x0048_51b0,
    0x0048_5270,
    0x0048_55a0,
    0x0048_5680,
    0x0048_56f0,
    0x0048_5710,
    0x0048_58f0,
    0x0048_5910,
    0x0048_5950,
    0x0048_5990,
    0x0048_5d50,
    0x0048_67a0,
    0x0048_7010,
    0x0048_cee0,
    0x0048_e370,
    0x0048_e4f0,
    0x0049_ec60,
    0x004a_0c10,
    0x004a_3760,
    0x004a_8ae0,
    0x004b_9ba0,
    0x004f_6800,
    0x004f_d3e0,
    0x004f_ebb0,
    0x0050_a550,
    0x0052_8790,
    0x0053_2e40,
    0x0053_2f40,
    0x0053_2f60,
    0x0053_3f40,
    0x0053_3fd0,
    0x0053_4010,
    0x0053_4050,
    0x0053_4080,
    0x0053_40b0,
    0x0053_4140,
    0x0053_4200,
    0x0053_4240,
    0x0053_4390,
    0x0053_45c0,
    0x0053_5ae0,
    0x0053_5af0,
    0x0053_5b90,
    0x0053_6d80,
    0x0053_74f0,
    0x0053_7b10,
    0x0053_94a0,
    0x0053_94c0,
    0x0053_9500,
    0x0053_9ef0,
    0x0053_9f20,
    0x0053_9f40,
    0x0053_9f50,
    0x0053_a550,
    0x0053_a630,
    0x0053_a7a0,
    0x0053_a830,
    0x0053_abb0,
    0x0053_ace0,
    0x0053_ae30,
    0x0053_b450,
    0x0053_b550,
    0x0053_ca40,
    0x0053_ca60,
    0x0053_d1a0,
    0x0053_d280,
    0x0053_d330,
    0x0053_d8f0,
    0x0053_da60,
    0x0053_df00,
    0x0053_df30,
    0x0053_f120,
    0x0053_f180,
    0x0053_f390,
    0x0053_fa40,
    0x0054_0540,
    0x0054_0570,
    0x0054_1590,
    0x0054_4c30,
    0x0054_4c60,
    0x0054_5cb0,
    0x0054_7110,
    0x0054_95f0,
    0x0054_da20,
    0x0054_ddd0,
    0x0054_de10,
    0x0054_fb70,
    0x0055_0200,
    0x0055_04e0,
    0x0055_0f60,
    0x0055_16c0,
    0x0055_9450,
    0x0058_40b0,
    0x0058_4150,
    0x0058_4530,
    0x0058_4bc0,
    0x0058_5ee0,
    0x0058_5fe0,
    0x0058_6020,
    0x0058_6070,
    0x0058_60c0,
    0x0058_6150,
    0x0058_6170,
    0x0058_6390,
    0x0058_63d0,
    0x0058_6400,
    0x0058_7410,
    0x0058_75a0,
    0x0058_7670,
    0x0058_7c80,
    0x0058_8120,
    0x0058_82a0,
    0x0058_83c0,
    0x0058_8a90,
    0x0058_8b00,
    0x0058_8c50,
    0x0058_8fa0,
    0x0058_9850,
    0x0058_efd0,
    0x0059_2cf0,
    0x005a_8060,
    0x005b_5e40,
    0x005f_36f0,
    0x0063_3c90,
    0x0063_c8a0,
    0x0066_b0d0,
    0x0068_15c0,
    0x006b_7f20,
    0x006f_c490,
    0x006f_ce30,
    0x006f_ce70,
    0x006f_ceb0,
    0x0072_6070,
    0x0074_0940,
    0x007a_f430,
    0x0080_41a0,
    0x0081_0570,
    0x0082_56d0,
    0x0084_4700,
    0x0084_e3a0,
    0x0085_3130,
    0x0087_ce80,
    0x0089_1170,
    0x008d_6f30,
    0x008d_8040,
    0x0096_11e0,
    0x0096_a2d0,
    0x00a5_9c60,
    0x00a5_9d30,
    0x00a5_a040,
    0x00a6_6a60,
    0x00a6_7090,
    0x00a7_e960,
    0x00a7_ee30,
    0x00aa_13e0,
    0x00b5_4b60,
    0x00ec_43fb,
    0x00ec_4835,
    0x00ec_62c0,
];

#[derive(Default)]
struct Reader {
    chunks: Vec<(u32, Vec<u8>)>,
    position: usize,
    swapped: bool,
}
#[derive(Default)]
struct Positioned {
    offset: u32,

    records: Vec<(u32, u32, u32, &'static str)>,
    set_offsets: Vec<u32>,
}
struct Blending {
    properties: Vec<u32>,
    property_type: Rc<std::cell::Cell<i32>>,
    object: Rc<std::cell::Cell<u32>>,
    shorts: Rc<std::cell::Cell<(i16, i16)>>,
}
type MapTable = Rc<RefCell<Vec<(u32, u32, u32)>>>;
type FillLog = Rc<RefCell<Vec<(u32, u32)>>>;
type VisitLog = Rc<RefCell<Vec<u32>>>;
type ListLog = Rc<RefCell<Vec<(&'static str, u32, u32)>>>;
type NodeCall = (u32, Vec<u32>);
pub(crate) fn element(e: &Engine, array: Ptr, index: u32) -> u32 {
    e.mem.u32(array.addr().wrapping_add(index.wrapping_mul(4)))
}

fn layer_array(e: &Engine, data: Ptr<LoadedLandData>, quadrant: u32) -> u32 {
    e.mem.u32(
        data.addr()
            .wrapping_add(LoadedLandData::pQuadTextureArray.off)
            .wrapping_add(4u32.wrapping_mul(quadrant)),
    )
}

pub(crate) fn loaded_data(e: &Engine, this: Ptr<TESObjectLAND>) -> Ptr<LoadedLandData> {
    e.get(this, TESObjectLAND::pLoadedData).cast()
}

fn percent_array(e: &Engine, data: Ptr<LoadedLandData>, quadrant: u32) -> u32 {
    e.mem.u32(
        data.addr()
            .wrapping_add(LoadedLandData::ppPercentArrays.off)
            .wrapping_add(4u32.wrapping_mul(quadrant)),
    )
}

fn percent_row(e: &Engine, percent: u32, vertex: u32) -> u32 {
    e.mem.u32(percent.wrapping_add(4u32.wrapping_mul(vertex)))
}

fn arguments_of(log: &[(u32, Vec<u32>)], address: u32) -> Vec<Vec<u32>> {
    log.iter()
        .filter(|(a, _)| *a == address)
        .map(|(_, words)| words.clone())
        .collect()
}

fn blending_setup(e: &mut Engine) -> (Ptr<TESObjectLAND>, Blending) {
    vector_doubles(e);
    fourth_session_data(e);
    let (this, data) = terrain(e);
    e.set(data, LoadedLandData::iCellX, 2);
    e.set(data, LoadedLandData::iCellY, 3);
    let nodes = [0x100u32, 0x200, 0x300, 0x400];
    let meshes = e.mem.alloc(16);
    for (i, node) in nodes.iter().enumerate() {
        e.mem.set_u32(meshes + 4 * i as u32, *node);
    }
    e.set(data, LoadedLandData::ppMesh, Ptr::new(meshes));
    e.set_global(EXTERIOR_LOADER, 0x5000u32);
    e.set_global(DEFAULT_NORMAL_WORDS + 8, 7.0f32);
    e.set_global(BLEND_BLOCK_WORDS + 8, 0x1234u32);
    e.set_global(BLEND_BLOCK_WORDS + 12, 0x5678u32);
    e.register_double(TES_GET_WORLD_SPACE, |_, _| terrain_ret(0x6000));
    e.register_double(WORLD_SPACE_GET_TERRAIN_MANAGER, |_, _| terrain_ret(0x7000));
    e.register_double(NODE_FIRST_GEOMETRY, |_, a| terrain_ret(a[0] + 1));

    let mut properties = vec![];
    for _ in nodes {
        let property = object_with_vtable(
            e,
            0xc0,
            &[
                (PROPERTY_SLOT_BLEND_FIRST, 0x00a0_0011),
                (PROPERTY_SLOT_BLEND_SECOND, 0x00a0_0012),
            ],
        );
        for table_offset in [0xacu32, 0xb0] {
            let table = e.mem.alloc(0x40);
            e.mem.set_u32(property + table_offset, table);
        }
        properties.push(property);
    }
    let by_geometry = properties.clone();
    e.register_double(OBJECT_GET_PROPERTY, move |_, a| {
        terrain_ret(by_geometry[(a[0] as usize - 1) / 0x100 - 1])
    });
    let calls = recorder();
    for (address, slot) in [(0x00a0_0011u32, 0xfcu32), (0x00a0_0012, 0x100)] {
        let calls = calls.clone();
        e.register_double(address, move |_, a| {
            calls.borrow_mut().push((slot, a[0], a[1..].to_vec()));
            Ret::default()
        });
    }
    let property_type = Rc::new(std::cell::Cell::new(10));
    let shared_type = property_type.clone();
    e.register_double(PROPERTY_GET_TYPE, move |_, _| {
        terrain_ret(shared_type.get() as u32)
    });
    let object = Rc::new(std::cell::Cell::new(0u32));
    let shorts = Rc::new(std::cell::Cell::new((0i16, 0i16)));
    let positions = recorder();
    let recorded = positions.clone();
    e.register_double(TERRAIN_BLEND_FIRST, move |e, a| {
        recorded.borrow_mut().push(v3(e, a[1]));
        terrain_ret(0xaaa1)
    });
    e.register_double(TERRAIN_BLEND_SECOND, |_, _| terrain_ret(0xaaa2));
    let shared_object = object.clone();
    e.register_double(TERRAIN_BLEND_OBJECT, move |_, _| {
        terrain_ret(shared_object.get())
    });
    let shared_shorts = shorts.clone();
    e.register_double(TERRAIN_OBJECT_SHORT_FIRST, move |_, _| {
        terrain_ret(shared_shorts.get().0 as u16 as u32)
    });
    let shared_shorts = shorts.clone();
    e.register_double(TERRAIN_OBJECT_SHORT_SECOND, move |_, _| {
        terrain_ret(shared_shorts.get().1 as u16 as u32)
    });
    e.register_double(DATA_HANDLER_WORD_AT_4, |_, _| terrain_ret(4));
    (
        this,
        Blending {
            properties,
            property_type,
            object,
            shorts,
        },
    )
}

fn border_doubles(e: &mut Engine) -> (u32, Rc<RefCell<Vec<NodeCall>>>) {
    let node_calls = recorder();
    let node = object_with_vtable(
        e,
        0x20,
        &[
            (BORDER_OWNER_SLOT, 0x00a0_0001),
            (NODE_ATTACH_BORDER_SLOT, 0x00a0_0002),
        ],
    );
    for (address, slot) in [
        (0x00a0_0001u32, BORDER_OWNER_SLOT),
        (0x00a0_0002, NODE_ATTACH_BORDER_SLOT),
    ] {
        let node_calls = node_calls.clone();
        e.register_double(address, move |_, a| {
            node_calls.borrow_mut().push((slot, a.to_vec()));
            Ret::default()
        });
    }
    e.register_double(CELL_GET_3D, move |_, _| terrain_ret(node));
    e.register_double(NI_ALLOCATE_OBJECT, |e, a| {
        terrain_ret(e.mem.alloc(a[0].max(0x200)))
    });
    e.register_double(TEXTURING_PROPERTY_SET, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(NI_LINES_CONSTRUCT, |_, a| terrain_ret(a[0]));
    e.register_double(TEXTURING_PROPERTY_CONSTRUCT, |_, a| terrain_ret(a[0]));
    e.register_double(NO_LIGHTING_PROPERTY_CONSTRUCT, |_, a| terrain_ret(a[0]));
    let slot = e.mem.alloc(4);
    e.register_double(ARRAY_ELEMENT_ADDRESS, move |_, _| terrain_ret(slot));
    for address in [
        NODE_SET_TRANSLATE,
        NODE_ATTACH_PROPERTY,
        PREPARE_OBJECT,
        NODE_UPDATE_PROPERTIES,
        UPDATE_DATA_CONSTRUCT,
        NODE_UPDATE,
        TEXTURING_PROPERTY_AFTER_MAP,
        SHADER_PROPERTY_SET_WORD_0X58,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    e.register_double(SETTING_GET_INT_ADDRESS, |_, a| terrain_ret(a[0] + 4));
    for (setting, value) in [
        (BORDER_ODD_RED, 51),
        (BORDER_ODD_GREEN, 102),
        (BORDER_ODD_BLUE, 153),
        (BORDER_EVEN_RED, 204),
        (BORDER_EVEN_GREEN, 255),
        (BORDER_EVEN_BLUE, 0),
    ] {
        e.mem.set_i32(setting + 4, value);
    }
    (node, node_calls)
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

fn color_doubles(e: &mut Engine) {
    fn read(e: &Engine, at: u32) -> [f32; 4] {
        terrain_floats(e, at, 4).try_into().unwrap()
    }
    fn write(e: &mut Engine, at: u32, value: [f32; 4]) {
        for (i, component) in value.iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, *component);
        }
    }
    e.register_double(COLOR_SCALED, |e, a| {
        let color = read(e, a[2]);
        let scalar = f32::from_bits(a[1]);
        write(e, a[0], color.map(|c| c * scalar));
        terrain_ret(a[0])
    });
    e.register_double(COLOR_TIMES_SCALAR, |e, a| {
        let color = read(e, a[0]);
        let scalar = f32::from_bits(a[2]);
        write(e, a[1], color.map(|c| c * scalar));
        terrain_ret(a[1])
    });
    e.register_double(COLOR_ADD, |e, a| {
        let (p, q) = (read(e, a[0]), read(e, a[2]));
        write(
            e,
            a[1],
            [p[0] + q[0], p[1] + q[1], p[2] + q[2], p[3] + q[3]],
        );
        terrain_ret(a[1])
    });
}

fn compare_engine(e: &mut Engine) {
    copy_engine(e);
    stub(e, FORM_COMPARE_COMPONENTS, 0);
    stub(e, IMPACT_SWAP_COMPARE, 0);
    stub(e, TEXTURE_COMPARE, 0);
}

fn coord_info(e: &mut Engine) -> Ptr<CoordData> {
    e.new_object()
}

fn copy_engine(e: &mut Engine) {
    engine(e);
    install_parents(e, vec![]);
    set_word(e, DEFAULT_WATER, 0x00dd_0001);
    e.register_double(GET_IMAGE_SPACE_RAW, |e, a| ret(e.mem.u32(a[0] + 0x44)));
    e.register_double(GET_LOD_WATER_HEIGHT, |e, a| {
        ret_float(e.mem.f32(a[0] + 0x7C))
    });
}

fn corner_world(e: &mut Engine) -> Ptr<TESWorldSpace> {
    let w = world(e);
    e.set(w, TESWorldSpace::MinimumCoords_x, f32::MAX);
    e.set(w, TESWorldSpace::MinimumCoords_y, f32::MAX);
    e.set(w, TESWorldSpace::MaximumCoords_x, -f32::MAX);
    e.set(w, TESWorldSpace::MaximumCoords_y, -f32::MAX);
    w
}

fn embed_list(e: &mut Engine, at: u32, head: u32) {
    e.mem.set_u32(at, e.mem.u32(head));
    e.mem.set_u32(at + 4, e.mem.u32(head + 4));
}

fn end_log(e: &mut Engine) -> Vec<(u32, Vec<u32>)> {
    e.call_log.take().unwrap().into_iter().skip(1).collect()
}

fn engine(e: &mut Engine) {
    e.register_double(RT_DYNAMIC_CAST, |_, a| ret(a[0]));
    e.register_double(WORD_AT_0C, |e, a| ret(e.mem.u32(a[0] + 0xC)));
    for (addr, value) in [
        (GROUP_TAG, 0x5055_5247u32),
        (CELL_TAG, 0x4c4c_4543),
        (SKIPPED_RECORD_TAG_01187338, 0x4552_4652),
        (WORLD_SPACE_RECORD_TYPE, 0x41),
    ] {
        set_word(e, addr, value);
    }
}

fn expected_blend(colors: [[f32; 4]; 3], s: f32, t: f32, odd: bool, second: bool) -> [f32; 4] {
    let [c1, c2, c3] = colors;
    let mix = |p: [f32; 4], q: [f32; 4], w: f32, scale: f32, last: [f32; 4], lw: f32| {
        let mut out = [0.0; 4];
        for i in 0..4 {
            out[i] = ((1.0 - w) * p[i] + w * q[i]) * scale + lw * last[i];
        }
        out
    };
    match (odd, second) {
        (false, false) => mix(c2, c1, s, 1.0 - t, c3, t),
        (false, true) => mix(c1, c3, s, t, c2, 1.0 - t),
        (true, false) => mix(c1, c2, s, 1.0 - t, c3, t),
        (true, true) => mix(c3, c1, s, t, c2, 1.0 - t),
    }
}

fn fake_cell(e: &mut Engine, x: i32, y: i32, flags24: u8, form_flags: u32) -> u32 {
    let cell = fake_object(
        e,
        0x100,
        &[(SLOT_EDITOR_ID, 0x7300_0130), (0x10, 0x7300_0010)],
    );
    e.mem.set_u8(cell + 0x24, flags24);
    e.mem.set_u32(cell + 8, form_flags);
    e.mem.set_i32(cell + 0x80, x);
    e.mem.set_i32(cell + 0x84, y);
    cell
}

fn fake_object(e: &mut Engine, size: u32, targets: &[(u32, u32)]) -> u32 {
    let object = e.mem.alloc(size);
    give_vtable(e, object, targets);
    object
}

fn fake_reference(e: &mut Engine, position: [f32; 3], form_flags: u32) -> u32 {
    let reference = fake_object(e, 0x80, &[(SLOT_POSITION, 0x7400_01f4)]);
    for (i, v) in position.iter().enumerate() {
        e.mem.set_f32(reference + 0x40 + i as u32 * 4, *v);
    }
    e.mem.set_u32(reference + 8, form_flags);
    reference
}

fn file_chain(e: &mut Engine, length: usize) -> Vec<u32> {
    e.register_double(FILE_MASTER, |e, a| ret(e.mem.u32(a[0] + 0x10)));
    let files: Vec<u32> = (0..length).map(|_| e.mem.alloc(0x20)).collect();
    for pair in files.windows(2) {
        e.mem.set_u32(pair[0] + 0x10, pair[1]);
    }
    files
}

fn filled_world(e: &mut Engine, salt: u32) -> Ptr<TESWorldSpace> {
    let w = world(e);
    e.set(w, TESWorldSpace::cFlags, 0x11);
    e.set(w, TESWorldSpace::sParentUseFlags, 0x22);
    e.set(w, TESWorldSpace::pParentWorld, Ptr::new(0x70 + salt));
    e.set(w, TESWorldSpace::pEncounterZone, Ptr::new(0xd0 + salt));
    e.set(w, TESWorldSpace::pClimate, Ptr::new(0x40 + salt));
    e.set(w, TESWorldSpace::pImageSpace, Ptr::new(0x44 + salt));
    e.set(w, TESWorldSpace::pWorldWater, Ptr::new(0x74 + salt));
    e.set(w, TESWorldSpace::pLODWater, Ptr::new(0x78 + salt));
    e.set(w, TESWorldSpace::fLODWaterHeight, 5.0 + salt as f32);
    e.set(w, TESWorldSpace::fDefaultLandHeight, -1.0 + salt as f32);
    e.set(w, TESWorldSpace::fDefaultWaterHeight, 2.0 + salt as f32);
    e.set(w, TESWorldSpace::pMusicType, Ptr::new(0x9c + salt));
    e.mem.write(w.addr() + 0x80, &[salt as u8 + 1; 0x10]);
    e.mem.write(w.addr() + 0x90, &[salt as u8 + 2; 0xC]);
    give_vtable(
        e,
        w.addr() + 0xD4,
        &[(8, TEXTURE_COPY), (0xC, TEXTURE_COMPARE)],
    );
    give_vtable(
        e,
        w.addr() + 0xE0,
        &[(8, TEXTURE_COPY), (0xC, TEXTURE_COMPARE)],
    );
    w
}

fn float_ret(value: f32) -> Ret {
    Ret {
        st0: value as f64,
        ..Ret::default()
    }
}

fn floats(values: &[f32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

fn form_with_id(e: &mut Engine, id: u32) -> Ptr {
    let form = e.mem.alloc(0x20);
    e.mem.set_u32(form + 0xC, id);
    Ptr::new(form)
}

fn fourth_session_data(e: &mut Engine) {
    for page in [0x0102_0000u32, 0x0102_4000] {
        e.map(page, 0x1000);
    }
    e.set_global(F64_FIVE, 5.0f64);
    e.set_global(F64_LARGEST, f32::MAX as f64);
    e.set_global(F64_LOWEST, -(f32::MAX as f64));
    e.set_global(F32_HALF, 0.5f32);
}

fn give_vtable(e: &mut Engine, object: u32, targets: &[(u32, u32)]) {
    let size = targets.iter().map(|(s, _)| s + 4).max().unwrap_or(4);
    let table = e.mem.alloc(size);
    for (slot, target) in targets {
        e.mem.set_u32(table + slot, *target);
    }
    e.mem.set_u32(object, table);
}

fn grass_doubles(e: &mut Engine) {
    e.register_double(SETTING_GET_FLOAT_ADDRESS, |_, a| terrain_ret(a[0] + 4));
    e.register_double(SETTING_GET_INT_ADDRESS, |_, a| terrain_ret(a[0] + 4));
    e.register_double(LIST_FIRST_POSITION, |_, a| terrain_ret(a[0] + 0x20));
    e.register_double(LIST_NEXT_POSITION, |e, a| terrain_ret(e.mem.u32(a[0] + 4)));
    e.register_double(GRASS_RECORD_CONSTRUCT, |_, a| terrain_ret(a[0]));
    e.register_double(GRASS_FORM_NAME, |_, _| terrain_ret(0x1234));
    e.register_double(0x0900_01b0, |_, _| float_ret(1.5));
    e.register_double(0x0900_01b8, |_, _| float_ret(2.5));
    e.register_double(0x0900_01c0, |_, _| float_ret(3.25));
    e.register_double(0x0900_01c8, |_, _| float_ret(4.5));
    e.register_double(0x0900_01d0, |_, _| terrain_ret(1));
    e.register_double(0x0900_01d8, |_, _| terrain_ret(3));
    e.register_double(0x0900_01e0, |_, _| terrain_ret(2));
    e.register_double(0x0900_0180, |_, _| terrain_ret(100));
    e.set_global(GRASS_DENSITY_SETTING + 4, 3.5f32);
}

fn grass_engine(e: &mut Engine) -> (Ptr<TESWorldSpace>, u32, u32) {
    engine(e);
    let handler = e.mem.alloc(0x700);
    set_word(e, DATA_HANDLER_POINTER, handler);
    set_double(e, DOUBLE_TWO, 2.0);
    set_double(e, DOUBLE_ZERO, 0.0);
    set_double(e, DOUBLE_HUNDRED, 100.0);
    install_grass_slots(e);
    install_lists(e);
    e.register_double(LOCAL_STRUCT_CONSTRUCT, |_, a| ret(a[0]));
    e.register_double(VECTOR_CONSTRUCTOR, |_, _| Ret::default());
    e.register_double(DATA_HANDLER_CELL_FROM_COORD, |_, _| ret(0x5000));
    e.register_double(CELL_GET_REGION_LIST, |_, _| ret(0x1000));
    e.register_double(REGION_LIST_GET_DERIVED_DATA, |_, _| ret(0x2000));
    let holder = e.mem.alloc(0x10);
    let region_data = fake_object(e, 0x10, &[(0x28, 0x7100_0028)]);
    e.register_double(0x7100_0028, move |_, _| ret(holder));
    let manager = fake_object(e, 0x40, &[(0x18, 0x7100_1018)]);
    e.register_double(0x7100_1018, move |_, _| ret(region_data));
    e.register_double(DATA_HANDLER_REGION_MANAGER, move |_, _| ret(manager));

    e.register_double(FORM_NAME_TEXT, |_, a| ret(a[0]));
    e.register_double(SPRINTF_S, |e, a| {
        let text = format!("data/meshes/{:x}", a[3]);
        e.mem.set_cstr(a[0], text.as_bytes());
        ret(text.len() as u32)
    });
    e.register_double(GRASS_SETTING_FLOAT, |_, _| ret_float(0.5));
    let w = world(e);
    (w, handler, holder)
}

fn grass_entry(e: &mut Engine, form: u32, slot_c: u32, weight: f32) -> u32 {
    let entry = grass_object(e);
    e.mem.set_u32(entry + 0x10, form);
    e.mem.set_u32(entry + 0x14, slot_c);
    e.mem.set_f32(entry + 0x18, weight);
    entry
}

fn grass_form(e: &mut Engine, form_id: u32, percent: u8, floats: [f32; 4], bytes: [u8; 3]) -> u32 {
    let form = grass_object(e);
    e.mem.set_u32(form + 0xc, form_id);
    e.mem.set_u8(form + 0x1c, percent);
    for (i, value) in floats.iter().enumerate() {
        e.mem.set_f32(form + 0x20 + i as u32 * 4, *value);
    }
    for (i, value) in bytes.iter().enumerate() {
        e.mem.set_u8(form + 0x30 + i as u32, *value);
    }
    form
}

fn grass_object(e: &mut Engine) -> u32 {
    fake_object(
        e,
        0x60,
        &[
            (4, 0x7100_0004),
            (0xc, 0x7100_000c),
            (0x18, 0x7100_0018),
            (0x180, 0x7100_0180),
            (0x1b0, 0x7100_01b0),
            (0x1b8, 0x7100_01b8),
            (0x1c0, 0x7100_01c0),
            (0x1c8, 0x7100_01c8),
            (0x1d0, 0x7100_01d0),
            (0x1d8, 0x7100_01d8),
            (0x1e0, 0x7100_01e0),
        ],
    )
}

fn grass_texture(e: &mut Engine, forms: &[u32]) -> u32 {
    let texture = e.mem.alloc(0x40);
    let mut node = texture + 0x20;
    for (i, form) in forms.iter().enumerate() {
        e.mem.set_u32(node, *form);
        if i + 1 < forms.len() {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
    texture
}

fn grid_engine(e: &mut Engine) -> (Ptr<TESWorldSpace>, Ptr<OffsetData>) {
    engine(e);
    let w = world(e);
    let data: Ptr<OffsetData> = e.new_object();
    e.set(data, OffsetData::OffsetMinCoords_x, -8192.0);
    e.set(data, OffsetData::OffsetMinCoords_y, -4096.0);
    e.set(data, OffsetData::OffsetMaxCoords_x, 4096.0 + 100.0);
    e.set(data, OffsetData::OffsetMaxCoords_y, 8192.0);
    e.set(data, OffsetData::iFileOffset, BASE_OFFSET);
    let table = e.mem.alloc(16 * 4);
    e.mem.set_u32(table + 6 * 4, 0x500);
    e.mem.set_u32(table + 15 * 4, 0x900);
    e.set(data, OffsetData::pCellFileOffsets, Ptr::new(table));
    let at = data.addr();
    e.register_double(OFFSET_DATA_OF_FILE, move |_, a| {
        ret(if a[1] == FILE { at } else { 0 })
    });
    (w, data)
}

fn group_header(e: &mut Engine, group_type: u32, label: u32) -> u32 {
    let header = e.mem.alloc(0x20);
    e.mem.set_u32(header, e.global::<u32>(GROUP_TAG));
    e.mem.set_u32(header + 8, label);
    e.mem.set_u32(header + 0xC, group_type);
    header
}

fn init_engine(e: &mut Engine, known: Vec<(u32, u32)>) -> Ptr<TESWorldSpace> {
    engine(e);
    let w = world(e);
    stub(e, FORM_FLAG_8, 0);
    stub(e, FORM_GET_FILE, 0xf11e);
    e.register_double(FORM_ADD_COMPILE_INDEX, |e, a| {
        let id = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], id | 0x0100_0000);
        Ret::default()
    });
    e.register_double(FORM_BY_ID, move |_, a| {
        ret(known
            .iter()
            .find(|(id, _)| *id == a[0])
            .map_or(0, |(_, form)| *form))
    });
    for addr in [
        SET_CLIMATE,
        SET_IMAGE_SPACE,
        SET_WATER,
        SET_LOD_WATER,
        SET_MUSIC_TYPE,
        SET_PARENT_WORLD,
        IMPACT_SWAP_INIT_ITEM,
        FORM_SET_STATE,
        LOG,
    ] {
        noop(e, addr);
    }
    stub(e, EDITOR_ID_LENGTH, 0);
    e.register_double(GET_PERSISTENT_CELL, |e, a| ret(e.mem.u32(a[0] + 0x34)));
    e.register_double(TERRAIN_MANAGER_CONSTRUCT, |_, a| ret(a[0]));
    install_cell_map(e, vec![]);
    let map: Ptr<engine_core::types::NiTPointerMap> = e.new_object();
    e.set(w, TESWorldSpace::pCellMap, map.cast());
    e.mem.set_u32(w.addr() + 0xC, 0x3c);
    give_vtable(e, w.addr(), &[(SLOT_EDITOR_ID, 0x0058_5000)]);
    stub(e, 0x0058_5000, 0x7777);
    w
}

fn install_cell_functions(e: &mut Engine) {
    e.register_double(CELL_FLAG_24_BIT_0, |e, a| {
        ret((e.mem.u8(a[0] + 0x24) & 1) as u32)
    });
    e.register_double(FORM_FLAG_400, |e, a| {
        ret((e.mem.u32(a[0] + 8) & 0x400 != 0) as u32)
    });
    e.register_double(FORM_FLAG_4000, |e, a| {
        ret((e.mem.u32(a[0] + 8) & 0x4000 != 0) as u32)
    });
    e.register_double(CELL_GET_DATA_X, |e, a| ret(e.mem.u32(a[0] + 0x80)));
    e.register_double(CELL_GET_DATA_Y, |e, a| ret(e.mem.u32(a[0] + 0x84)));
    e.register_double(0x7300_0130, |_, a| ret(a[0] + 0x90));
}

fn install_cell_map(e: &mut Engine, cells: Vec<u32>) {
    let count = cells.len() as u32;
    e.register_double(MAP_FIRST_POS, move |_, _| ret((count > 0) as u32));
    e.register_double(MAP_GET_NEXT, move |e, a| {
        let position = e.mem.u32(a[1]);
        let index = position - 1;
        let next = if position < count { position + 1 } else { 0 };
        e.mem.set_u32(a[1], next);
        e.mem.set_u32(a[2], index);
        e.mem.set_u32(a[3], cells[index as usize]);
        Ret::default()
    });
}

fn install_float_helpers(e: &mut Engine) {
    fn double(a: &[u32]) -> f64 {
        f64::from_bits(a[0] as u64 | (a[1] as u64) << 32)
    }
    e.register_double(IS_FINITE, |_, a| ret(double(a).is_finite() as u32));
    e.register_double(IS_NAN, |_, a| ret(double(a).is_nan() as u32));
    e.register_double(FLOAT_ROUND, |_, a| {
        ret(f32::from_bits(a[0]).round_ties_even() as i32 as u32)
    });
}

fn install_grass_slots(e: &mut Engine) {
    e.register_double(0x7100_0004, |e, a| ret(e.mem.u32(a[0] + 0x10)));
    e.register_double(0x7100_000c, |e, a| ret(e.mem.u32(a[0] + 0x14)));

    e.register_double(0x7100_0018, |e, a| {
        let stored = e.mem.f32(a[0] + 0x18);
        if a[3] == 1 {
            ret_float(e.mem.f32(a[1]) + stored)
        } else {
            ret_float(stored)
        }
    });
    e.register_double(0x7100_0180, |e, a| ret(e.mem.u8(a[0] + 0x1c) as u32));
    e.register_double(0x7100_01b0, |e, a| ret_float(e.mem.f32(a[0] + 0x20)));
    e.register_double(0x7100_01b8, |e, a| ret_float(e.mem.f32(a[0] + 0x24)));
    e.register_double(0x7100_01c0, |e, a| ret_float(e.mem.f32(a[0] + 0x28)));
    e.register_double(0x7100_01c8, |e, a| ret_float(e.mem.f32(a[0] + 0x2c)));
    e.register_double(0x7100_01d0, |e, a| ret(e.mem.u8(a[0] + 0x30) as u32));
    e.register_double(0x7100_01d8, |e, a| ret(e.mem.u8(a[0] + 0x31) as u32));
    e.register_double(0x7100_01e0, |e, a| ret(e.mem.u8(a[0] + 0x32) as u32));
}

fn install_lists(e: &mut Engine) -> ListLog {
    e.register_double(LIST_NODE_ITEM, |_, a| ret(a[0]));
    e.register_double(LIST_NEXT, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register_double(LIST_IS_EMPTY, |e, a| {
        ret((e.mem.u32(a[0]) == 0 && e.mem.u32(a[0] + 4) == 0) as u32)
    });
    e.register_double(LIST_CONSTRUCT, |_, a| ret(a[0]));
    let log: ListLog = Rc::default();
    let l = log.clone();

    e.register_double(LIST_ADD, move |e, a| {
        let item = e.mem.u32(a[1]);
        l.borrow_mut().push(("add", a[0], item));
        if item != 0 {
            if e.mem.u32(a[0]) != 0 {
                let node = e.mem.alloc(8);
                e.mem.set_u32(node, e.mem.u32(a[0]));
                e.mem.set_u32(node + 4, e.mem.u32(a[0] + 4));
                e.mem.set_u32(a[0] + 4, node);
            }
            e.mem.set_u32(a[0], item);
        }
        Ret::default()
    });
    let l = log.clone();
    e.register_double(LIST_REMOVE, move |e, a| {
        l.borrow_mut().push(("remove", a[0], e.mem.u32(a[1])));
        Ret::default()
    });
    let l = log.clone();
    e.register_double(LIST_CLEAR, move |_, a| {
        l.borrow_mut().push(("clear", a[0], 0));
        Ret::default()
    });
    let l = log.clone();
    e.register_double(LIST_DESTROY, move |_, a| {
        l.borrow_mut().push(("destroy", a[0], a[1]));
        ret(a[0])
    });
    log
}

fn install_maps(e: &mut Engine) -> MapTable {
    let table: MapTable = Rc::default();
    let t = table.clone();
    e.register_double(MAP_GET, move |e, a| {
        let found = t
            .borrow()
            .iter()
            .find(|m| m.0 == a[0] && m.1 == a[1])
            .map(|m| m.2);
        if let Some(value) = found {
            e.mem.set_u32(a[2], value);
        }
        ret(found.is_some() as u32)
    });
    let t = table.clone();
    e.register_double(MAP_SET_AT, move |_, a| {
        let mut t = t.borrow_mut();
        if let Some(m) = t.iter_mut().find(|m| m.0 == a[0] && m.1 == a[1]) {
            m.2 = a[2];
        } else {
            t.push((a[0], a[1], a[2]));
        }
        Ret::default()
    });
    let t = table.clone();
    e.register_double(MAP_REMOVE_AT, move |_, a| {
        t.borrow_mut().retain(|m| !(m.0 == a[0] && m.1 == a[1]));
        Ret::default()
    });
    let t = table.clone();
    e.register_double(MAP_REMOVE_ALL, move |_, a| {
        t.borrow_mut().retain(|m| m.0 != a[0]);
        Ret::default()
    });
    let t = table.clone();
    e.register_double(MAP_FIRST_POS, move |_, a| {
        ret(t.borrow().iter().any(|m| m.0 == a[0]) as u32)
    });
    let t = table.clone();
    e.register_double(MAP_GET_NEXT, move |e, a| {
        let t = t.borrow();
        let entries: Vec<_> = t.iter().filter(|m| m.0 == a[0]).collect();
        let index = e.mem.u32(a[1]) as usize - 1;
        e.mem.set_u32(a[2], entries[index].1);
        e.mem.set_u32(a[3], entries[index].2);
        let next = if index + 1 < entries.len() {
            index as u32 + 2
        } else {
            0
        };
        e.mem.set_u32(a[1], next);
        Ret::default()
    });
    table
}

fn install_min_max(e: &mut Engine) {
    e.register_double(FLOAT_MIN, |_, a| {
        let (x, y) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
        ret_float(if y <= x { y } else { x })
    });
    e.register_double(FLOAT_MAX, |_, a| {
        let (x, y) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
        ret_float(if x <= y { y } else { x })
    });
}

fn install_parents(e: &mut Engine, table: Vec<(u32, u32, u32)>) {
    e.register_double(PARENT_FOR, move |_, a| {
        ret(table
            .iter()
            .find(|(w, n, _)| *w == a[0] && *n == a[1])
            .map_or(0, |(_, _, p)| *p))
    });
}

fn install_positioned(
    e: &mut Engine,
    records: Vec<(u32, u32, u32, &'static str)>,
) -> Rc<RefCell<Positioned>> {
    let state = Rc::new(RefCell::new(Positioned {
        records,
        ..Positioned::default()
    }));
    let s = state.clone();
    e.register_double(FILE_SET_OFFSET, move |_, a| {
        let mut s = s.borrow_mut();
        s.offset = a[1];
        s.set_offsets.push(a[1]);
        ret(1)
    });
    let s = state.clone();
    e.register_double(FILE_RECORD_TYPE, move |_, _| {
        let s = s.borrow();
        ret(s
            .records
            .iter()
            .find(|r| r.0 == s.offset)
            .map_or(0, |r| r.1))
    });
    let s = state.clone();
    e.register_double(FILE_CURRENT_FORM_ID, move |_, _| {
        let s = s.borrow();
        ret(s
            .records
            .iter()
            .find(|r| r.0 == s.offset)
            .map_or(0, |r| r.2))
    });
    let s = state.clone();
    e.register_double(FILE_NEXT_CHUNK, move |_, _| {
        let s = s.borrow();
        ret(
            if s.records.iter().any(|r| r.0 == s.offset && !r.3.is_empty()) {
                CHUNK_EDITOR_ID
            } else {
                CHUNK_DATA
            },
        )
    });
    let s = state.clone();
    e.register_double(FILE_CHUNK_SIZE, move |_, _| {
        let s = s.borrow();
        ret(s
            .records
            .iter()
            .find(|r| r.0 == s.offset)
            .map_or(0, |r| r.3.len() as u32 + 1))
    });
    let s = state.clone();
    e.register_double(FILE_READ_CHUNK, move |e, a| {
        let s = s.borrow();
        if let Some(r) = s.records.iter().find(|r| r.0 == s.offset) {
            e.mem.write(a[1], r.3.as_bytes());
        }
        Ret::default()
    });
    state
}

fn install_reader(e: &mut Engine, chunks: Vec<(u32, Vec<u8>)>) -> Rc<RefCell<Reader>> {
    let reader = Rc::new(RefCell::new(Reader {
        chunks,
        ..Reader::default()
    }));
    let r = reader.clone();
    e.register_double(FILE_NEXT_CHUNK, move |_, _| {
        let r = r.borrow();
        ret(r.chunks.get(r.position).map_or(0, |c| c.0))
    });
    let r = reader.clone();
    e.register_double(FILE_ADVANCE_CHUNK, move |_, _| {
        let mut r = r.borrow_mut();
        r.position += 1;
        ret((r.position < r.chunks.len()) as u32)
    });
    let r = reader.clone();
    e.register_double(FILE_CHUNK_SIZE, move |_, _| {
        let r = r.borrow();
        ret(r.chunks[r.position].1.len() as u32)
    });
    let r = reader.clone();
    e.register_double(FILE_READ_CHUNK, move |e, a| {
        let r = r.borrow();
        let data = &r.chunks[r.position].1;

        let size = if a[2] == 0 {
            data.len()
        } else {
            (a[2] as usize).min(data.len())
        };
        e.mem.write(a[1], &data[..size]);
        ret(size as u32)
    });
    let r = reader.clone();
    e.register_double(FILE_READ_CHUNK_U32, move |e, a| {
        let r = r.borrow();
        let data = &r.chunks[r.position].1;
        e.mem.write(a[1], &data[..4]);
        Ret::default()
    });
    let r = reader.clone();
    e.register_double(FILE_READ_CHUNK_U16, move |e, a| {
        let r = r.borrow();
        let data = &r.chunks[r.position].1;
        e.mem.write(a[1], &data[..2]);
        Ret::default()
    });
    let r = reader.clone();
    e.register_double(FILE_NEEDS_SWAP, move |_, _| ret(r.borrow().swapped as u32));
    reader
}

fn install_swaps(e: &mut Engine) {
    e.register_double(SWAP_DWORD, |e, a| {
        let v = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], v.swap_bytes());
        Ret::default()
    });
    e.register_double(SWAP_WORD, |e, a| {
        let v = e.mem.u16(a[0]);
        e.mem.set_u16(a[0], v.swap_bytes());
        Ret::default()
    });
}

fn key(x: i16, y: i16) -> u32 {
    ((x as i32 as u32) << 16) | (y as u16 as u32)
}

fn land(e: &mut Engine) -> Ptr<TESObjectLAND> {
    e.new_object()
}

fn land_with_data(e: &mut Engine) -> (Ptr<TESObjectLAND>, Ptr<LoadedLandData>) {
    let this = land(e);
    let data: Ptr<LoadedLandData> = e.new_object();
    e.set(this, TESObjectLAND::pLoadedData, data.cast());
    for (field, size) in [
        (LoadedLandData::ppVertices.off, 0xd8cu32),
        (LoadedLandData::ppNormals.off, 0xd8c),
        (LoadedLandData::ppColorsA.off, 0x1210),
        (LoadedLandData::ppNormalsSet.off, 0x121),
    ] {
        let array = e.mem.alloc(16);
        for quadrant in 0..4 {
            let block = e.mem.alloc(size);
            e.mem.set_u32(array + 4 * quadrant, block);
        }
        e.mem.set_u32(data.addr() + field, array);
    }
    for quadrant in 0..4 {
        let layers = e.mem.alloc(0x18);
        e.mem.set_u32(
            data.addr() + LoadedLandData::pQuadTextureArray.off + 4 * quadrant,
            layers,
        );
        let percent = e.mem.alloc(4);
        let block = e.mem.alloc(0x2420);
        e.mem.set_u32(percent, block);
        e.mem.set_u32(
            data.addr() + LoadedLandData::ppPercentArrays.off + 4 * quadrant,
            percent,
        );
    }
    (this, data)
}

fn logged(e: &mut Engine) {
    e.call_log = Some(vec![]);
}

fn lower(text: &[u8]) -> Vec<u8> {
    text.to_ascii_lowercase()
}

fn make_list(e: &mut Engine, items: &[u32]) -> u32 {
    let nodes: Vec<u32> = (0..items.len().max(1)).map(|_| e.mem.alloc(8)).collect();
    for (i, node) in nodes.iter().enumerate() {
        e.mem.set_u32(*node, items.get(i).copied().unwrap_or(0));
        e.mem
            .set_u32(*node + 4, nodes.get(i + 1).copied().unwrap_or(0));
    }
    nodes[0]
}

fn marker_engine(e: &mut Engine) -> (FillLog, FillLog) {
    engine(e);
    install_lists(e);
    let handler = e.mem.alloc(0x700);
    set_word(e, DATA_HANDLER_POINTER, handler);
    e.register_double(DATA_HANDLER_WORLD_LIST, |_, a| ret(a[0] + 0x10));
    e.register_double(GET_PERSISTENT_CELL, |_, a| ret(a[0]));
    let first = Rc::new(RefCell::new(Vec::new()));
    let f = first.clone();
    e.register_double(CELL_FILL_LIST_FIRST, move |_, a| {
        f.borrow_mut().push((a[0], a[1]));
        Ret::default()
    });
    let second = Rc::new(RefCell::new(Vec::new()));
    let s = second.clone();
    e.register_double(CELL_FILL_LIST_SECOND, move |_, a| {
        s.borrow_mut().push((a[0], a[1]));
        Ret::default()
    });
    (first, second)
}

fn material_world(e: &mut Engine) -> (Ptr<TESObjectLAND>, Ptr<LoadedLandData>, Vec<u32>) {
    let (this, data) = land_with_data(e);
    e.set_global(DEFAULT_LAND_TEXTURE, 0xdefu32);
    let meshes = e.mem.alloc(16);
    let nodes: Vec<u32> = (0..4).map(|_| e.mem.alloc(0x20)).collect();
    for (i, node) in nodes.iter().enumerate() {
        e.mem.set_u32(meshes + 4 * i as u32, *node);
    }
    e.set(data, LoadedLandData::ppMesh, Ptr::new(meshes));
    let tangent_slot = 0x0900_000b;
    e.register_double(tangent_slot, |_, _| terrain_ret(0x7777));
    let vtable = e.mem.alloc(0x200);
    e.mem
        .set_u32(vtable + PROPERTY_SLOT_TANGENT_SPACE, tangent_slot);
    e.register_double(NI_ALLOCATE_OBJECT, |e, a| terrain_ret(e.mem.alloc(a[0])));
    e.register_double(SHADER_PROPERTY_CONSTRUCT, move |e, a| {
        e.mem.set_u32(a[0], vtable);
        terrain_ret(a[0])
    });
    e.register_double(PERCENT_EXTRA_DATA_CONSTRUCT, |_, a| terrain_ret(a[0]));
    e.set_global(EXTRA_DATA_KEY, 0x4b4bu32);
    terrain_noop(
        e,
        &[
            OBJECT_ADD_EXTRA_DATA,
            SHADER_PROPERTY_SET_WORD_0X58,
            SHADER_PROPERTY_SET_TEXTURE_SET,
            SHADER_PROPERTY_SET_FLAGS,
            TEXTURING_PROPERTY_SET,
            GEOMETRY_DATA_SET_SHARED,
            NODE_ATTACH_PROPERTY,
            PREPARE_OBJECT,
        ],
    );

    e.register_double(OBJECT_FIELD_0X18, |_, a| {
        terrain_ret(if a[0] == 0x0bad { 0 } else { a[0] + 0x100 })
    });
    e.register_double(TEXTURE_SET_AS_SHADER_SET, |_, a| terrain_ret(a[0] + 1));
    e.register_double(LAND_TEXTURE_FLAG_BYTE, |_, a| {
        terrain_ret(0x100 | (a[0] & 0xff))
    });

    e.register_double(NODE_FIRST_GEOMETRY, |e, _| {
        let geometry = e.mem.alloc(0x100);
        e.mem.set_u32(geometry + 0xb8, 0x3030);
        terrain_ret(geometry)
    });
    e.register_double(CREATE_TANGENT_SPACE_SIMPLE, |_, a| terrain_ret(a[0] + 1));
    (this, data, nodes)
}

fn merge_doubles(e: &mut Engine) {
    e.register_double(TEXTURES_DIFFER, |_, a| {
        terrain_ret(((a[0] & 0xf000) != (a[1] & 0xf000)) as u32)
    });
    e.register_double(TERRAIN_FLOAT_MAX, |_, a| {
        float_ret(f32::from_bits(a[0]).max(f32::from_bits(a[1])))
    });
    e.register_double(TERRAIN_FLOAT_MIN, |_, a| {
        float_ret(f32::from_bits(a[0]).min(f32::from_bits(a[1])))
    });
}

fn neighbour_world(e: &mut Engine) -> (Ptr<TESObjectLAND>, Vec<u32>) {
    let (this, data) = terrain(e);
    e.set(data, LoadedLandData::iCellX, 5);
    e.set(data, LoadedLandData::iCellY, 7);
    e.set(this, TESObjectLAND::pParentCell, Ptr::new(0xce11));
    e.register_double(TERRAIN_CELL_GET_WORLD_SPACE, |_, _| terrain_ret(0x5a5a));
    e.set_global(DATA_HANDLER, 0x0900_0000u32);
    e.register_double(LOADING_MENU_VISIBLE, |_, _| terrain_ret(0));

    let (north_west, _) = terrain(e);
    let (east, _) = terrain(e);
    let (north, north_data) = terrain(e);
    e.set(north_data, LoadedLandData::ppVertices, Ptr::NULL);
    let (west, west_data) = terrain(e);
    e.set(west_data, LoadedLandData::ppVertices, Ptr::NULL);
    let lands = vec![north_west.addr(), east.addr(), north.addr(), west.addr()];
    let cells = lands.clone();
    e.register_double(TES_GET_CELL, move |_, a| {
        let (x, y) = (a[1] as i32, a[2] as i32);
        terrain_ret(match (x, y) {
            (4, 8) => 0xc000,
            (5, 8) => 0xc001,
            (4, 7) => 0xc002,
            (6, 7) => 0xc003,
            _ => 0,
        })
    });
    e.register_double(CELL_GET_LAND, move |_, a| {
        terrain_ret(match a[0] {
            0xc000 => cells[0],
            0xc001 => cells[2],
            0xc002 => cells[3],
            _ => cells[1],
        })
    });
    (this, lands)
}

fn noop(e: &mut Engine, addr: u32) {
    e.register_double(addr, |_, _| Ret::default());
}

fn normal_world(e: &mut Engine, odd: u8, second: u8) -> (Ptr<TESObjectLAND>, Ptr<CoordData>) {
    vector_doubles(e);
    let (this, data) = terrain(e);
    set_normal(e, data, 0, 19, [1.0, 0.0, 0.0]);
    set_normal(e, data, 0, 20, [0.0, 1.0, 0.0]);
    set_normal(e, data, 0, 36, [0.0, 0.0, 1.0]);
    let info = coord_info(e);
    e.set(info, CoordData::Quadrant, 0);
    e.set(info, CoordData::NearestVertex, 19);
    e.set(info, CoordData::TriangleVertex2, 19);
    e.set(info, CoordData::TriangleVertex0, 20);
    e.set(info, CoordData::TriangleVertex1, 36);
    e.set(info, CoordData::OddBlock, odd);
    e.set(info, CoordData::SecondTriangle, second);
    (this, info)
}

fn normalize_v3(value: [f32; 3]) -> [f32; 3] {
    let length = (value[0] * value[0] + value[1] * value[1] + value[2] * value[2]).sqrt();
    if length > 0.0 {
        [value[0] / length, value[1] / length, value[2] / length]
    } else {
        value
    }
}

fn object_with_vtable(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x800);
    for (offset, target) in slots {
        e.mem.set_u32(vtable + offset, *target);
    }
    let object = e.mem.alloc(size);
    e.mem.set_u32(object, vtable);
    object
}

fn opacity_row(e: &Engine, data: Ptr<LoadedLandData>, quadrant: u32, vertex: u32) -> u32 {
    let percent = percent_array(e, data, quadrant);
    percent_row(e, percent, vertex)
}

fn percent_land(e: &mut Engine) -> (Ptr<TESObjectLAND>, Ptr<LoadedLandData>) {
    let (this, data) = land_with_data(e);
    for quadrant in 0..4u32 {
        let percent = e.mem.alloc(0x484);
        let rows = e.mem.alloc(0x2420);
        for vertex in 0..0x121u32 {
            e.mem.set_u32(percent + 4 * vertex, rows + 0x20 * vertex);
        }
        e.mem.set_u32(
            data.addr() + LoadedLandData::ppPercentArrays.off + 4 * quadrant,
            percent,
        );
    }
    (this, data)
}

fn persistent_engine(e: &mut Engine) -> (Ptr<TESWorldSpace>, MapTable, ListLog) {
    engine(e);
    install_cell_functions(e);
    install_float_helpers(e);
    let table = install_maps(e);
    let lists = install_lists(e);
    e.register_double(LOCK_ENTER, |_, _| Ret::default());
    e.register_double(LOCK_LEAVE, |_, _| Ret::default());
    e.register_double(REFERENCE_BASE_FORM, |e, a| ret(e.mem.u32(a[0] + 0x20)));
    e.register_double(FORM_TYPE, |e, a| ret(e.mem.u8(a[0] + 4) as u32));
    e.register_double(0x7400_01f4, |_, a| ret(a[0] + 0x40));
    let w = world(e);
    (w, table, lists)
}

fn persistent_reference(e: &mut Engine, position: [f32; 3], fixed: bool, flags: u32) -> u32 {
    let reference = fake_reference(e, position, flags);
    let base = e.mem.alloc(0x10);
    e.mem.set_u8(base + 4, if fixed { 0x20 } else { 0x30 });
    e.mem.set_u32(reference + 0x20, base);
    reference
}

fn position(e: &mut Engine, x: f32, y: f32) -> Ptr {
    let at = e.mem.alloc(8);
    e.mem.set_f32(at, x);
    e.mem.set_f32(at + 4, y);
    Ptr::new(at)
}

fn put_v3(e: &mut Engine, at: u32, value: [f32; 3]) {
    for (i, component) in value.iter().enumerate() {
        e.mem.set_f32(at + 4 * i as u32, *component);
    }
}

fn recorder<T: 'static>() -> Rc<RefCell<Vec<T>>> {
    Rc::new(RefCell::new(Vec::new()))
}

fn ret(v: u32) -> Ret {
    Ret {
        eax: v,
        ..Ret::default()
    }
}

fn ret_float(v: f32) -> Ret {
    Ret {
        st0: v as f64,
        ..Ret::default()
    }
}

fn ring_engine(e: &mut Engine, cells: &[(i16, i16)]) -> (Ptr<TESWorldSpace>, VisitLog, Vec<u32>) {
    engine(e);
    install_float_helpers(e);
    noop(e, LOG);
    let entries: Vec<(i16, i16, u32)> = cells
        .iter()
        .map(|(x, y)| (*x, *y, e.mem.alloc(0x20)))
        .collect();
    for (x, _, cell) in &entries {
        e.mem.set_i32(*cell, *x as i32);
    }
    let addresses = entries.iter().map(|c| c.2).collect();
    let (w, _) = world_with_cells(e, &entries);
    set_double(e, DOUBLE_FLOAT_MAX, f32::MAX as f64);
    e.register_double(CELL_DISTANCE_TO_POINT, |e, a| {
        ret_float(e.mem.i32(a[0]) as f32 * 100.0)
    });
    let visits = Rc::new(RefCell::new(Vec::new()));
    let v = visits.clone();
    e.register_double(CELL_FOR_REFERENCES_IN_RANGE, move |_, a| {
        v.borrow_mut().push(a[0]);
        ret(1)
    });
    e.register_double(GET_PERSISTENT_CELL, |e, a| ret(e.mem.u32(a[0] + 0x34)));
    (w, visits, addresses)
}

fn ring_point(e: &mut Engine, x: f32, y: f32) -> u32 {
    let point = e.mem.alloc(12);
    e.mem.set_f32(point, x);
    e.mem.set_f32(point + 4, y);
    point
}

fn save_engine(e: &mut Engine) {
    engine(e);
    install_parents(e, vec![]);
    for addr in [
        FORM_START,
        FORM_CLOSE,
        FULL_NAME_SAVE,
        ADD_CHUNK_U32,
        ADD_CHUNK_U16,
        ADD_CHUNK_U8,
        ADD_CHUNK_DATA,
        ADD_CHUNK_BLOCK,
        ADD_CHUNK_ARRAY,
        TEXTURE_SAVE,
        SWAP_PAIR,
        SWAP_MAP_OFFSET_BLOCK,
        IMPACT_SWAP_SAVE,
    ] {
        noop(e, addr);
    }
    stub(e, SAVING_SWAPPED, 0);
    stub(e, TEXTURE_NAME_LENGTH, 4);
    stub(e, TEXTURE_NAME_TEXT, 0xbeef);
    e.register_double(GET_LOD_WATER_HEIGHT, |_, _| ret_float(7.25));
    install_swaps(e);
    set_word(e, DEFAULT_WATER, 0);
}

fn set_default_texture(e: &mut Engine, data: Ptr<LoadedLandData>, quadrant: u32, texture: u32) {
    e.mem.set_u32(
        data.addr() + LoadedLandData::pDefQuadTexture.off + 4 * quadrant,
        texture,
    );
}

fn set_double(e: &mut Engine, addr: u32, value: f64) {
    if !e.mem.is_mapped(addr) {
        e.map(addr & !0xfff, 0x1000);
    }
    e.set_global(addr, value);
}

fn set_grass_entries(e: &mut Engine, holder: u32, entries: &[u32]) {
    let head = make_list(e, entries);
    embed_list(e, holder + 4, head);
}

fn set_layers(e: &mut Engine, data: Ptr<LoadedLandData>, quadrant: u32, textures: &[u32]) {
    let layers = layer_array(e, data, quadrant);
    for (i, texture) in textures.iter().enumerate() {
        e.mem.set_u32(layers + 4 * i as u32, *texture);
    }
}

fn set_normal(
    e: &mut Engine,
    data: Ptr<LoadedLandData>,
    quadrant: u32,
    vertex: u32,
    value: [f32; 3],
) {
    let normals = e.get(data, LoadedLandData::ppNormals);
    let at = element(e, normals, quadrant) + 12 * vertex;
    put_v3(e, at, value);
}

fn set_normal_flag(e: &mut Engine, data: Ptr<LoadedLandData>, quadrant: u32, vertex: u32, on: u8) {
    let set = e.get(data, LoadedLandData::ppNormalsSet);
    let at = element(e, set, quadrant) + vertex;
    e.mem.set_u8(at, on);
}

fn set_opacities(
    e: &mut Engine,
    data: Ptr<LoadedLandData>,
    quadrant: u32,
    vertex: u32,
    values: &[f32],
) {
    let row = opacity_row(e, data, quadrant, vertex);
    for (i, value) in values.iter().enumerate() {
        e.mem.set_f32(row + 4 * i as u32, *value);
    }
}

fn set_vertex_color(
    e: &mut Engine,
    data: Ptr<LoadedLandData>,
    quadrant: u32,
    vertex: u32,
    color: [f32; 4],
) {
    let colors = e.get(data, LoadedLandData::ppColorsA);
    let block = element(e, colors, quadrant);
    for (i, component) in color.iter().enumerate() {
        e.mem
            .set_f32(block + 16 * vertex + 4 * i as u32, *component);
    }
}

fn set_vertex_height(
    e: &mut Engine,
    data: Ptr<LoadedLandData>,
    quadrant: u32,
    vertex: u32,
    height: f32,
) {
    let vertices = e.get(data, LoadedLandData::ppVertices);
    let block = element(e, vertices, quadrant);
    e.mem.set_f32(block + 12 * vertex + 8, height);
}

fn set_word(e: &mut Engine, addr: u32, value: u32) {
    if !e.mem.is_mapped(addr) {
        e.map(addr & !0xfff, 0x1000);
    }
    e.set_global(addr, value);
}

fn set_world_list(e: &mut Engine, items: &[u32]) {
    let handler = e.global::<u32>(DATA_HANDLER_POINTER);
    let head = make_list(e, items);
    e.mem.set_u32(handler + 0x10, e.mem.u32(head));
    e.mem.set_u32(handler + 0x14, e.mem.u32(head + 4));
}

fn start_log(e: &mut Engine) {
    e.call_log = Some(vec![]);
}

fn stub(e: &mut Engine, addr: u32, value: u32) {
    e.register_double(addr, move |_, _| ret(value));
}

fn terrain(e: &mut Engine) -> (Ptr<TESObjectLAND>, Ptr<LoadedLandData>) {
    let (this, data) = percent_land(e);
    e.set(this, TESObjectLAND::Data, FLAG_LOADED);
    let vertices = e.get(data, LoadedLandData::ppVertices);
    let normals = e.get(data, LoadedLandData::ppNormals);
    for quadrant in 0..4u32 {
        let block = element(e, vertices, quadrant);
        let normal_block = element(e, normals, quadrant);
        for vertex in 0..0x121u32 {
            put_v3(
                e,
                block + 12 * vertex,
                [
                    128.0 * (vertex % 17) as f32,
                    128.0 * (vertex / 17) as f32,
                    0.0,
                ],
            );
            put_v3(e, normal_block + 12 * vertex, [0.0, 0.0, 1.0]);
        }
    }
    (this, data)
}

fn terrain_engine(e: &mut Engine) {
    e.register_double(TERRAIN_RT_DYNAMIC_CAST, |_, a| terrain_ret(a[0]));
    for page in PAGES {
        e.map(page, 0x1000);
    }
    e.set_global(LARGEST_F32, f32::MAX);
    e.set_global(LOWEST_F32, -f32::MAX);
    e.set_global(SIXTEEN_F32, 16.0f32);
    e.set_global(F32_1024, 1024.0f32);
    e.set_global(F32_MINUS_2048, -2048.0f32);
    e.set_global(F64_ZERO, 0.0f64);
    e.set_global(F64_ONE, 1.0f64);
    e.set_global(F64_HALF, 0.5f64);
    e.set_global(F64_TWO, 2.0f64);
    e.set_global(F64_FOUR, 4.0f64);
    e.set_global(F64_HUNDRED, 100.0f64);
    e.set_global(F64_127, 127.0f64);
    e.set_global(F64_255, 255.0f64);
    e.set_global(F64_1024, 1024.0f64);
    e.set_global(F64_2048, 2048.0f64);
    e.set_global(F64_4096, 4096.0f64);
    e.set_global(F32_4096, 4096.0f32);
    e.set_global(F32_128, 128.0f32);
    e.set_global(F64_289, 289.0f64);
    e.set_global(F64_128, 128.0f64);
    e.set_global(F64_NINE, 9.0f64);
    e.set_global(F64_POINT_NINE, 0.9f64);
    e.set_global(F64_TENTH, 0.1f32 as f64);
    e.set_global(F64_THOUSANDTH, 0.001f32 as f64);
    e.set_global(F64_MILLIONTH, 1e-6f32 as f64);
    for (i, value) in [1.0f32, 1.0, 1.0, 1.0].into_iter().enumerate() {
        e.set_global(DEFAULT_COLOR_WORDS + 4 * i as u32, value);
    }
    e.register_double(ALLOCATE, |e, a| terrain_ret(e.mem.alloc(a[0])));
    e.register_double(DEALLOCATE, |e, a| {
        e.mem.free(a[0]);
        Ret::default()
    });
    e.register_double(MEMORY_COPY, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        terrain_ret(a[0])
    });
    e.register_double(MEMORY_SET, |e, a| {
        let bytes = vec![a[1] as u8; a[2] as usize];
        e.mem.write(a[0], &bytes);
        terrain_ret(a[0])
    });
    e.register_double(SCOPE_GUARD_ENTER, |_, _| Ret::default());
    e.register_double(SCOPE_GUARD_LEAVE, |_, _| Ret::default());
    e.register_double(SMART_POINTER_GET, |e, a| terrain_ret(e.mem.u32(a[0])));
    e.register_double(NI_POINT3_CONSTRUCT, |e, a| {
        for i in 0..3 {
            e.mem.set_u32(a[0] + 4 * i, a[1 + i as usize]);
        }
        terrain_ret(a[0])
    });
    e.register_double(TERRAIN_NI_POINT2_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u32(a[0] + 4, a[2]);
        terrain_ret(a[0])
    });
    e.register_double(NI_COLOR_CONSTRUCT, |e, a| {
        for i in 0..4 {
            e.mem.set_u32(a[0] + 4 * i, a[1 + i as usize]);
        }
        terrain_ret(a[0])
    });
    e.register_double(NI_POINT3_DEFAULT_CONSTRUCT, |_, a| terrain_ret(a[0]));
    e.register_double(NI_COLOR_DEFAULT_CONSTRUCT, |_, a| terrain_ret(a[0]));
    e.register_double(VECTOR_CONSTRUCT, |e, a| {
        for i in 0..a[2] {
            e.call(a[3], &args![a[0] + i * a[1]]);
        }
        terrain_ret(a[0])
    });

    e.register_double(LAND_HAS_VERTEX_ARRAYS, |e, a| {
        let data = e.mem.u32(a[0] + 0x28);
        terrain_ret((data != 0 && e.mem.u32(data + 4) != 0) as u32)
    });
    e.register_double(PARENT_CELL, |e, a| terrain_ret(e.mem.u32(a[0] + 0x20)));
    e.register_double(FORM_ID, |e, a| terrain_ret(e.mem.u32(a[0] + 0xc)));
}

fn terrain_floats(e: &Engine, address: u32, count: u32) -> Vec<f32> {
    (0..count).map(|i| e.mem.f32(address + 4 * i)).collect()
}

fn terrain_grass_form(e: &mut Engine, id: u32) -> u32 {
    let vtable = e.mem.alloc(0x200);
    for slot in [0x1b0u32, 0x1b8, 0x1c0, 0x1c8, 0x1d0, 0x1d8, 0x1e0, 0x180] {
        e.mem.set_u32(vtable + slot, 0x0900_0000 + slot);
    }
    let form = e.mem.alloc(0x20);
    e.mem.set_u32(form, vtable);
    e.mem.set_u32(form + 0xc, id);
    form
}

fn terrain_noop(e: &mut Engine, addresses: &[u32]) {
    for address in addresses {
        e.register_double(*address, |_, _| Ret::default());
    }
}

fn terrain_ret(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn triangle_list(e: &mut Engine, triangles: &[[u16; 3]]) {
    let list = e.mem.alloc(512 * 6);
    for (i, triangle) in triangles.iter().enumerate() {
        for (j, index) in triangle.iter().enumerate() {
            e.mem.set_u16(list + 6 * i as u32 + 2 * j as u32, *index);
        }
    }
    e.set_global(DEFAULT_TRIANGLE_LIST, list);
    for (i, component) in [0.0f32, 0.0, 0.0].iter().enumerate() {
        e.set_global(DEFAULT_NORMAL_WORDS + 4 * i as u32, *component);
    }
}

fn update_world(
    e: &mut Engine,
    kind: u32,
) -> (Ptr<TESObjectLAND>, Ptr<LoadedLandData>, u32, u32, u32) {
    let (this, data) = percent_land(e);
    e.set(this, TESObjectLAND::pParentCell, Ptr::new(0xce11));
    let meshes = e.mem.alloc(16);
    e.set(data, LoadedLandData::ppMesh, Ptr::new(meshes));
    e.set_global(DEFAULT_LAND_TEXTURE, 0xdefu32);
    let node = e.mem.alloc(0x20);
    let geometry = e.mem.alloc(0x100);
    e.mem.set_u32(geometry + 0xb8, 0x3030);
    let child_vtable = e.mem.alloc(0x40);
    e.mem
        .set_u32(child_vtable + NODE_SLOT_AS_GEOMETRY, 0x0900_0018);
    let child = e.mem.alloc(0x20);
    e.mem.set_u32(child, child_vtable);
    e.register_double(0x0900_0018, move |_, _| terrain_ret(geometry));
    e.register_double(CELL_GET_NODE, move |_, a| {
        terrain_ret(if a[1] == 1 { node } else { 0 })
    });
    e.register_double(NODE_FIRST_GEOMETRY, move |_, _| terrain_ret(child));
    let property_vtable = e.mem.alloc(0x100);
    e.mem
        .set_u32(property_vtable + SHADER_PROPERTY_SLOT_UPDATE, 0x0900_009c);
    let property = e.mem.alloc(0x20);
    e.mem.set_u32(property, property_vtable);
    let locked = e.mem.alloc(0xd8c);
    e.register_double(TRI_STRIPS_VERTEX_COUNT, |_, _| terrain_ret(0x121));
    e.register_double(GEOMETRY_GET_POSITIONS, |_, _| terrain_ret(0x5000));
    e.register_double(GETTER_00460140, |_, _| terrain_ret(0x6000));
    e.register_double(GEOMETRY_GET_DATA, |_, _| terrain_ret(0x7000));
    e.register_double(OBJECT_GET_PROPERTY, move |_, _| terrain_ret(property));
    e.register_double(PROPERTY_GET_TYPE, move |_, _| terrain_ret(kind));
    e.register_double(GEOMETRY_DATA_LOCKED_POINTER, move |_, _| {
        terrain_ret(locked)
    });
    e.register_double(OBJECT_FIELD_0X18, |_, a| {
        terrain_ret(if a[0] == 0x0bad { 0 } else { a[0] + 0x100 })
    });
    e.register_double(TEXTURE_SET_AS_SHADER_SET, |_, a| terrain_ret(a[0] + 1));
    e.register_double(LAND_TEXTURE_FLAG_BYTE, |_, a| {
        terrain_ret(0x100 | (a[0] & 0xff))
    });
    e.register_double(EXTERIOR_LOADER_FLAG, |_, _| terrain_ret(0x1fe));
    e.set_global(EXTERIOR_LOADER, 0x0777u32);
    terrain_noop(
        e,
        &[
            BOUND_COMPUTE_FROM_DATA,
            GEOMETRY_DATA_MARK_CHANGED,
            GEOMETRY_DATA_UNLOCK,
            0x0900_009c,
            SHADER_PROPERTY_SET_TEXTURE_SET,
            SHADER_PROPERTY_SET_FLAGS,
            SHADER_PROPERTY_FREE_RENDER_PASSES,
            UPDATE_DATA_CONSTRUCT,
            NODE_UPDATE,
            NODE_UPDATE_PROPERTIES,
            LAND_FOLLOW_UP,
        ],
    );
    (this, data, node, property, locked)
}

fn v3(e: &Engine, at: u32) -> [f32; 3] {
    [e.mem.f32(at), e.mem.f32(at + 4), e.mem.f32(at + 8)]
}

fn vector_doubles(e: &mut Engine) {
    e.register_double(NI_POINT3_ADD, |e, a| {
        let (p, q) = (v3(e, a[0]), v3(e, a[2]));
        put_v3(e, a[1], [p[0] + q[0], p[1] + q[1], p[2] + q[2]]);
        terrain_ret(a[1])
    });
    e.register_double(NI_POINT3_SUBTRACT, |e, a| {
        let (p, q) = (v3(e, a[0]), v3(e, a[2]));
        put_v3(e, a[1], [p[0] - q[0], p[1] - q[1], p[2] - q[2]]);
        terrain_ret(a[1])
    });
    e.register_double(NI_POINT3_ADD_IN_PLACE, |e, a| {
        let (p, q) = (v3(e, a[0]), v3(e, a[1]));
        put_v3(e, a[0], [p[0] + q[0], p[1] + q[1], p[2] + q[2]]);
        Ret::default()
    });
    e.register_double(NI_POINT3_SUBTRACT_IN_PLACE, |e, a| {
        let (p, q) = (v3(e, a[0]), v3(e, a[1]));
        put_v3(e, a[0], [p[0] - q[0], p[1] - q[1], p[2] - q[2]]);
        Ret::default()
    });
    e.register_double(NI_POINT3_SCALE_BY, |e, a| {
        let (s, q) = (f32::from_bits(a[1]), v3(e, a[2]));
        put_v3(e, a[0], [s * q[0], s * q[1], s * q[2]]);
        terrain_ret(a[0])
    });
    e.register_double(NI_POINT3_TIMES_SCALAR, |e, a| {
        let (p, s) = (v3(e, a[0]), f32::from_bits(a[2]));
        put_v3(e, a[1], [s * p[0], s * p[1], s * p[2]]);
        terrain_ret(a[1])
    });
    e.register_double(NI_POINT3_CROSS, |e, a| {
        let (p, q) = (v3(e, a[0]), v3(e, a[2]));
        put_v3(
            e,
            a[1],
            [
                p[1] * q[2] - p[2] * q[1],
                p[2] * q[0] - p[0] * q[2],
                p[0] * q[1] - p[1] * q[0],
            ],
        );
        terrain_ret(a[1])
    });
    e.register_double(NI_POINT3_LENGTH, |e, a| {
        let p = v3(e, a[0]);
        float_ret((p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt())
    });
    e.register_double(NI_POINT3_UNIT_VECTOR, |e, a| {
        let p = normalize_v3(v3(e, a[0]));
        put_v3(e, a[0], p);
        Ret::default()
    });
    e.register_double(NI_POINT3_NORMALIZE, |e, a| {
        let p = normalize_v3(v3(e, a[0]));
        put_v3(e, a[0], p);
        Ret::default()
    });
    e.register_double(NI_POINT3_UNITIZE_VECTORS, |e, a| {
        for i in 0..a[1] {
            let at = a[0] + i * a[2];
            let p = normalize_v3(v3(e, at));
            put_v3(e, at, p);
        }
        Ret::default()
    });
    e.register_double(NI_POINT2_SUBTRACT, |e, a| {
        let x = e.mem.f32(a[0]) - e.mem.f32(a[2]);
        let y = e.mem.f32(a[0] + 4) - e.mem.f32(a[2] + 4);
        e.mem.set_f32(a[1], x);
        e.mem.set_f32(a[1] + 4, y);
        terrain_ret(a[1])
    });
    e.register_double(NI_POINT2_LENGTH, |e, a| {
        float_ret((e.mem.f32(a[0]).powi(2) + e.mem.f32(a[0] + 4).powi(2)).sqrt())
    });
    e.register_double(FLOAT_MODULO, |_, a| {
        float_ret(f32::from_bits(a[0]) % f32::from_bits(a[1]))
    });
    e.register_double(FLOAT_TO_INT, |_, a| {
        terrain_ret(f32::from_bits(a[0]) as i32 as u32)
    });
    e.register_double(NI_POINT3_SAME_XY, |_, _| terrain_ret(0));
}

fn words(values: &[u32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

fn world(e: &mut Engine) -> Ptr<TESWorldSpace> {
    e.new_object()
}

fn world_family(e: &mut Engine) -> [Ptr<TESWorldSpace>; 4] {
    let root = world(e);
    let child = world(e);
    let unrelated = world(e);
    let grandchild = world(e);
    e.set(child, TESWorldSpace::pParentWorld, root.cast());
    e.set(child, TESWorldSpace::sParentUseFlags, 0b100);
    e.set(grandchild, TESWorldSpace::pParentWorld, root.cast());
    [root, child, unrelated, grandchild]
}

fn world_with_cells(e: &mut Engine, cells: &[(i16, i16, u32)]) -> (Ptr<TESWorldSpace>, MapTable) {
    let table = install_maps(e);
    let w = world(e);
    let map = e.mem.alloc(0x10);
    e.set(w, TESWorldSpace::pCellMap, Ptr::new(map));
    for (x, y, cell) in cells {
        table.borrow_mut().push((map, key(*x, *y), *cell));
    }
    (w, table)
}

fn prepare_the_second_marker_list_builder_uses_the_other_filler(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (_first, second) = marker_engine(e);
    let [root, child, _, _] = world_family(e);
    set_world_list(e, &[root.addr(), child.addr()]);
    if stage == 0 {
        return args![root, 0u32].to_vec();
    }

    let _ = e.call(0x0058_83c0, &args![root, 0u32]).u32();

    second.borrow_mut().clear();
    if stage == 1 {
        return args![root, 7u32].to_vec();
    }

    e.call(0x0058_83c0, &args![root, 7u32]);

    second.borrow_mut().clear();
    args![child, 0u32].to_vec()
}

fn prepare_the_map_marker_list_gathers_the_world_space_and_those_that_use_its_values(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (filled, _) = marker_engine(e);
    let [root, child, unrelated, grandchild] = world_family(e);
    set_world_list(
        e,
        &[
            root.addr(),
            child.addr(),
            unrelated.addr(),
            0,
            grandchild.addr(),
        ],
    );
    if stage == 0 {
        return args![root, 0u32].to_vec();
    }

    let _list = e.call(0x0058_82a0, &args![root, 0u32]).u32();

    filled.borrow_mut().clear();
    if stage == 1 {
        return args![root, 1u32].to_vec();
    }

    let _list = e.call(0x0058_82a0, &args![root, 1u32]).u32();

    filled.borrow_mut().clear();
    if stage == 2 {
        return args![child, 0u32].to_vec();
    }

    let _list = e.call(0x0058_82a0, &args![child, 0u32]).u32();

    filled.borrow_mut().clear();
    if stage == 3 {
        return args![child, 1u32].to_vec();
    }

    let _ = e.call(0x0058_82a0, &args![child, 1u32]).u32();

    filled.borrow_mut().clear();
    args![grandchild, 0u32].to_vec()
}

fn prepare_cell_key_splits_into_the_coordinates(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let out = e.mem.alloc(8);
    args![0xfffe_0007u32, out, out + 4].to_vec()
}

fn prepare_cell_from_key_reads_the_cell_map(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let (w, _) = world_with_cells(e, &[(5, 6, 0xCE11)]);
    if stage == 0 {
        return args![w, key(5, 6)].to_vec();
    }

    e.call(0x0058_7630, &args![w, key(5, 6)]);
    args![w, key(6, 5)].to_vec()
}

fn prepare_mesh_of_a_position_is_the_first_geometry_of_its_quadrant_node(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    terrain_engine(e);
    vector_doubles(e);
    let (this, data) = terrain(e);
    let meshes = e.mem.alloc(16);
    e.mem.set_u32(meshes, 0x7000);
    e.set(data, LoadedLandData::ppMesh, Ptr::new(meshes));
    e.register_double(NODE_FIRST_GEOMETRY, |_, _| terrain_ret(0x7777));
    let inside = position(e, 300.0, 200.0);
    start_log(e);
    if stage == 0 {
        return args![this, inside].to_vec();
    }

    e.call(0x0053_f0e0, &args![this, inside]);
    let _ = end_log(e);

    let outside = position(e, -5.0, 200.0);
    start_log(e);
    args![this, outside].to_vec()
}

fn prepare_offset_data_is_looked_up_under_the_first_file_of_the_chain(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let table = install_maps(e);
    let files = file_chain(e, 3);
    let w = world(e);
    if stage == 0 {
        return args![w, files[0]].to_vec();
    }

    e.call(0x0058_8a90, &args![w, files[0]]);

    let map = w.addr() + 0xB0;
    table.borrow_mut().push((map, files[2], 0xDA7A));
    if stage == 1 {
        return args![w, files[0]].to_vec();
    }

    e.call(0x0058_8a90, &args![w, files[0]]);
    if stage == 2 {
        return args![w, files[2]].to_vec();
    }

    e.call(0x0058_8a90, &args![w, files[2]]);
    if stage == 3 {
        return args![w, files[1]].to_vec();
    }

    e.call(0x0058_8a90, &args![w, files[1]]);
    args![w, 0u32].to_vec()
}

fn prepare_overlapped_multibound_list_of_a_cell(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    install_cell_functions(e);
    let table = install_maps(e);
    let w = world(e);
    let cell = fake_cell(e, 4, 9, 0, 0);
    if stage == 0 {
        return args![w, cell].to_vec();
    }

    e.call(0x0058_7870, &args![w, cell]);
    let map = e.mem.alloc(0x10);
    e.set(w, TESWorldSpace::pOverlappedMultiboundMap, Ptr::new(map));
    if stage == 1 {
        return args![w, cell].to_vec();
    }

    e.call(0x0058_7870, &args![w, cell]);
    table.borrow_mut().push((map, key(4, 9), 0xA157));
    args![w, cell].to_vec()
}

fn prepare_layer_total_sums_the_opacity_of_a_textured_layer(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    terrain_engine(e);
    let (this, data) = percent_land(e);
    set_layers(e, data, 1, &[0xa, 0, 0, 0, 0, 0]);
    for vertex in 0..0x121 {
        set_opacities(e, data, 1, vertex, &[0.5, 0.25]);
    }
    if stage == 0 {
        return args![this, 1u32, 0u32].to_vec();
    }

    e.call(0x0053_ae30, &args![this, 1u32, 0u32]);
    if stage == 1 {
        return args![this, 1u32, 1u32].to_vec();
    }

    e.call(0x0053_ae30, &args![this, 1u32, 1u32]);
    if stage == 2 {
        return args![this, 1u32, 6u32].to_vec();
    }

    e.call(0x0053_ae30, &args![this, 1u32, 6u32]);
    args![this, 4u32, 0u32].to_vec()
}

fn prepare_inherited_getters_follow_the_parent_that_owns_the_value(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let child = world(e);
    let parent = world(e);
    let default_water = 0x00dd_0001;
    set_word(e, DEFAULT_WATER, default_water);
    install_parents(
        e,
        vec![
            (child.addr(), 4, parent.addr()),
            (child.addr(), 5, parent.addr()),
            (child.addr(), 3, parent.addr()),
            (child.addr(), 1, parent.addr()),
        ],
    );
    e.set(child, TESWorldSpace::pClimate, Ptr::new(0xc1));
    e.set(parent, TESWorldSpace::pClimate, Ptr::new(0xc2));
    if stage == 0 {
        return args![child].to_vec();
    }

    e.call(0x0058_5fe0, &args![child]);
    if stage == 1 {
        return args![parent].to_vec();
    }

    e.call(0x0058_5fe0, &args![parent]);

    e.set(child, TESWorldSpace::pImageSpace, Ptr::new(0x15));
    e.set(parent, TESWorldSpace::pImageSpace, Ptr::new(0x25));
    if stage == 2 {
        return args![child].to_vec();
    }

    e.call(0x0058_6020, &args![child]);
    e.set(child, TESWorldSpace::pImageSpace, Ptr::NULL);
    if stage == 3 {
        return args![child].to_vec();
    }

    e.call(0x0058_6020, &args![child]);
    e.set(parent, TESWorldSpace::pImageSpace, Ptr::NULL);
    if stage == 4 {
        return args![child].to_vec();
    }

    e.call(0x0058_6020, &args![child]);

    e.set(parent, TESWorldSpace::pWorldWater, Ptr::new(0x31));
    if stage == 5 {
        return args![child].to_vec();
    }

    e.call(0x0058_6070, &args![child]);
    e.set(parent, TESWorldSpace::pWorldWater, Ptr::NULL);
    if stage == 6 {
        return args![child].to_vec();
    }

    e.call(0x0058_6070, &args![child]);
    e.set(parent, TESWorldSpace::pWorldWater, Ptr::new(0x32));
    if stage == 7 {
        return args![parent].to_vec();
    }

    e.call(0x0058_6070, &args![parent]);
    e.set(parent, TESWorldSpace::pLODWater, Ptr::new(0x41));
    if stage == 8 {
        return args![child].to_vec();
    }

    e.call(0x0058_60c0, &args![child]);
    e.set(parent, TESWorldSpace::pLODWater, Ptr::NULL);
    if stage == 9 {
        return args![child].to_vec();
    }

    e.call(0x0058_60c0, &args![child]);
    e.set(parent, TESWorldSpace::pLODWater, Ptr::new(0x42));
    args![parent].to_vec()
}

fn prepare_a_world_without_a_parent_reads_its_own_values(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let w = world(e);
    install_parents(e, vec![]);
    e.set(w, TESWorldSpace::pClimate, Ptr::new(0xc1));
    e.set(w, TESWorldSpace::pTerrainManager, Ptr::new(0x51));
    args![w].to_vec()
}

fn prepare_land_height_is_the_plane_of_the_triangle(e: &mut Engine, stage: u32) -> Vec<u32> {
    terrain_engine(e);
    vector_doubles(e);
    e.set_global(F32_MINUS_2048, -2048.0f32);
    let (this, data) = terrain(e);

    for (vertex, height) in [(19, 10.0), (20, 30.0), (36, 50.0)] {
        set_vertex_height(e, data, 0, vertex, height);
    }
    let at = position(e, 300.0, 200.0);
    let out = e.mem.alloc(4);
    if stage == 0 {
        return args![this, at, out].to_vec();
    }

    e.call(0x0053_f180, &args![this, at, out]);

    let outside = position(e, 5000.0, 200.0);
    args![this, outside, out].to_vec()
}

fn prepare_load_partial_widens_the_corners_and_records_them_for_a_master(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    install_min_max(e);
    noop(e, LOCAL_STRUCT_CONSTRUCT);
    stub(e, FILE_IS_MASTER, 1);
    let data: Ptr<OffsetData> = e.new_object();
    stub(e, CREATE_OFFSET_DATA, data.addr());
    let w = corner_world(e);
    install_reader(
        e,
        vec![
            (CHUNK_MIN_COORDS, floats(&[-10.0, -20.0])),
            (CHUNK_DATA, words(&[1])),
            (CHUNK_MAX_COORDS, floats(&[30.0, 40.0])),
        ],
    );
    logged(e);
    args![w, 0xf11eu32].to_vec()
}

fn prepare_load_partial_keeps_a_wider_world_and_ignores_the_offset_data_of_a_plugin(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    install_min_max(e);
    noop(e, LOCAL_STRUCT_CONSTRUCT);
    stub(e, FILE_IS_MASTER, 0);
    let w = corner_world(e);
    e.set(w, TESWorldSpace::MinimumCoords_x, -50.0);
    e.set(w, TESWorldSpace::MinimumCoords_y, 5.0);
    e.set(w, TESWorldSpace::MaximumCoords_x, 100.0);
    e.set(w, TESWorldSpace::MaximumCoords_y, 6.0);
    install_reader(
        e,
        vec![
            (CHUNK_MIN_COORDS, floats(&[-10.0, -20.0])),
            (CHUNK_MAX_COORDS, floats(&[30.0, 40.0])),
        ],
    );
    logged(e);
    args![w, 0xf11eu32].to_vec()
}

fn prepare_load_partial_swaps_the_corners_of_a_big_endian_file(e: &mut Engine) -> Vec<u32> {
    engine(e);
    install_min_max(e);
    install_swaps(e);
    noop(e, LOCAL_STRUCT_CONSTRUCT);
    stub(e, FILE_IS_MASTER, 0);
    let w = corner_world(e);
    let reader = install_reader(
        e,
        vec![(
            CHUNK_MIN_COORDS,
            [(-10.0f32).to_be_bytes(), 7.0f32.to_be_bytes()].concat(),
        )],
    );
    reader.borrow_mut().swapped = true;
    args![w, 0xf11eu32].to_vec()
}

fn prepare_load_partial_of_an_empty_record_does_nothing(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let w = corner_world(e);
    install_reader(e, vec![]);
    args![w, 0xf11eu32].to_vec()
}

fn prepare_opacity_getters(e: &mut Engine, stage: u32) -> Vec<u32> {
    terrain_engine(e);
    let (this, data) = percent_land(e);
    set_opacities(e, data, 2, 7, &[0.25, 0.125, 0.0, 0.0, 0.0, 0.5]);
    if stage == 0 {
        return args![this, 2u32, 7u32, 5u32].to_vec();
    }

    e.call(0x0053_a830, &args![this, 2u32, 7u32, 5u32]);
    if stage == 1 {
        return args![this, 2u32, 7u32, 6u32].to_vec();
    }

    e.call(0x0053_a830, &args![this, 2u32, 7u32, 6u32]);
    if stage == 2 {
        return args![this, 2u32, 0x121u32, 0u32].to_vec();
    }

    e.call(0x0053_a830, &args![this, 2u32, 0x121u32, 0u32]);
    if stage == 3 {
        return args![this, 4u32, 7u32, 0u32].to_vec();
    }

    e.call(0x0053_a830, &args![this, 4u32, 7u32, 0u32]);
    if stage == 4 {
        return args![this, 2u32, 7u32].to_vec();
    }

    e.call(0x0053_a7a0, &args![this, 2u32, 7u32]);
    if stage == 5 {
        return args![this, 2u32, 0x121u32].to_vec();
    }

    e.call(0x0053_a7a0, &args![this, 2u32, 0x121u32]);

    e.mem
        .set_u32(data.addr() + LoadedLandData::ppPercentArrays.off + 12, 0);
    if stage == 6 {
        return args![this, 3u32, 7u32, 0u32].to_vec();
    }

    e.call(0x0053_a830, &args![this, 3u32, 7u32, 0u32]);
    args![this, 3u32, 7u32].to_vec()
}

fn prepare_world_map_data_comes_from_the_ancestor_that_owns_it(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let root = world(e);
    let child = world(e);
    let grandchild = world(e);
    e.set(child, TESWorldSpace::pParentWorld, root.cast());
    e.set(child, TESWorldSpace::sParentUseFlags, 0b100);
    e.set(grandchild, TESWorldSpace::pParentWorld, child.cast());
    e.set(grandchild, TESWorldSpace::sParentUseFlags, 0b100);
    if stage == 0 {
        return args![root].to_vec();
    }

    e.call(0x0058_6400, &args![root]);
    if stage == 1 {
        return args![child].to_vec();
    }

    e.call(0x0058_6400, &args![child]);
    if stage == 2 {
        return args![grandchild].to_vec();
    }

    e.call(0x0058_6400, &args![grandchild]);

    e.set(grandchild, TESWorldSpace::sParentUseFlags, 0);
    args![grandchild].to_vec()
}

fn prepare_grid_index_case_0(e: &mut Engine) -> Vec<u32> {
    let (w, _) = grid_engine(e);
    args![w, FILE, -2i32, -1i32].to_vec()
}

fn prepare_grid_index_case_1(e: &mut Engine) -> Vec<u32> {
    let (w, _) = grid_engine(e);
    args![w, FILE, 1i32, -1i32].to_vec()
}

fn prepare_grid_index_case_2(e: &mut Engine) -> Vec<u32> {
    let (w, _) = grid_engine(e);
    args![w, FILE, -2i32, 0i32].to_vec()
}

fn prepare_grid_index_case_3(e: &mut Engine) -> Vec<u32> {
    let (w, _) = grid_engine(e);
    args![w, FILE, 0i32, 0i32].to_vec()
}

fn prepare_grid_index_case_4(e: &mut Engine) -> Vec<u32> {
    let (w, _) = grid_engine(e);
    args![w, FILE, 1i32, 2i32].to_vec()
}

fn prepare_grid_index_case_5(e: &mut Engine) -> Vec<u32> {
    let (w, _) = grid_engine(e);
    args![w, FILE, 2i32, 0i32].to_vec()
}

fn prepare_grid_index_case_6(e: &mut Engine) -> Vec<u32> {
    let (w, _) = grid_engine(e);
    args![w, FILE, -3i32, 0i32].to_vec()
}

fn prepare_grid_index_case_7(e: &mut Engine) -> Vec<u32> {
    let (w, _) = grid_engine(e);
    args![w, FILE, 0i32, 3i32].to_vec()
}

fn prepare_grid_index_case_8(e: &mut Engine) -> Vec<u32> {
    let (w, _) = grid_engine(e);
    args![w, FILE, 0i32, -2i32].to_vec()
}

fn prepare_grid_index_unknown_file(e: &mut Engine) -> Vec<u32> {
    let (w, _) = grid_engine(e);
    args![w, 0x9999u32, 0, 0].to_vec()
}

fn prepare_grass_helpers(e: &mut Engine, stage: u32) -> Vec<u32> {
    terrain_engine(e);
    e.register_double(SETTING_GET_FLOAT_ADDRESS, |_, a| terrain_ret(a[0] + 4));
    e.set_global(GRASS_DENSITY_SETTING + 4, 7.25f32);
    e.call(0x0053_ca40, &args![]);

    e.register_double(GRASS_RECORD_CONSTRUCT, |_, a| terrain_ret(a[0] + 1));
    start_log(e);
    e.call(0x0053_ca60, &args![0x5000u32]);

    let (this, _data) = terrain(e);
    e.register_double(GRASS_MAP_GET_AT, |e, a| {
        if a[1] == 144 {
            e.mem.set_u32(a[2], 0xbeef);
            terrain_ret(1)
        } else {
            terrain_ret(0)
        }
    });
    start_log(e);
    if stage == 0 {
        return args![this, 2i32, 144i32].to_vec();
    }

    e.call(0x0053_ca80, &args![this, 2i32, 144i32]);
    let _ = end_log(e);

    start_log(e);
    if stage == 1 {
        return args![this, 2i32, 145i32].to_vec();
    }

    e.call(0x0053_ca80, &args![this, 2i32, 145i32]);
    if stage == 2 {
        return args![this, 4i32, 144i32].to_vec();
    }

    e.call(0x0053_ca80, &args![this, 4i32, 144i32]);
    if stage == 3 {
        return args![this, 0i32, 0x11_i32].to_vec();
    }

    e.call(0x0053_ca80, &args![this, 0i32, 0x11_i32]);
    if stage == 4 {
        return args![this, 0i32, 0x10f_i32].to_vec();
    }

    e.call(0x0053_ca80, &args![this, 0i32, 0x10f_i32]);
    if stage == 5 {
        return args![this, 0i32, 0x10e_i32].to_vec();
    }

    e.call(0x0053_ca80, &args![this, 0i32, 0x10e_i32]);

    let _ = arguments_of(&end_log(e), GRASS_MAP_GET_AT);

    let bare = land(e);
    args![bare, 0i32, 144i32].to_vec()
}

fn prepare_release_cell_removes_only_the_stored_cell(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    install_cell_functions(e);
    let (w, table) = world_with_cells(e, &[]);
    noop(e, CELL_SET_WORLD_SPACE);
    let cell = fake_cell(e, 2, 3, 0, 0);
    let impostor = fake_cell(e, 2, 3, 0, 0);
    let map = e.get(w, TESWorldSpace::pCellMap).addr();
    table.borrow_mut().push((map, key(2, 3), cell));
    logged(e);
    if stage == 0 {
        return args![w, impostor].to_vec();
    }

    e.call(0x0058_7760, &args![w, impostor]);

    if stage == 1 {
        return args![w, 0u32].to_vec();
    }

    e.call(0x0058_7760, &args![w, 0u32]);
    let flagged = fake_cell(e, 2, 3, 1, 0);
    if stage == 2 {
        return args![w, flagged].to_vec();
    }

    e.call(0x0058_7760, &args![w, flagged]);
    args![w, cell].to_vec()
}

fn prepare_texture_at_a_position(e: &mut Engine, stage: u32) -> Vec<u32> {
    terrain_engine(e);
    vector_doubles(e);
    let (this, data) = terrain(e);

    set_default_texture(e, data, 3, 0xd0);
    set_layers(e, data, 3, &[0x100, 0x101, 0x102, 0, 0, 0]);
    set_opacities(e, data, 3, 19, &[0.1, 0.6, 0.2]);
    let at = position(e, 256.0, 128.0);
    if stage == 0 {
        return args![this, at].to_vec();
    }

    e.call(0x0053_a5e0, &args![this, at]);

    let outside = position(e, -5.0, 128.0);
    args![this, outside].to_vec()
}

fn prepare_clearing_the_offset_data_map_frees_every_table_and_record(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let table = install_maps(e);
    noop(e, MEMORY_FREE);
    let w = world(e);
    let map = w.addr() + 0xB0;
    let mut blocks = vec![];
    for key in [0x10u32, 0x20] {
        let data = e.mem.alloc(OFFSET_DATA_SIZE);
        let cells = e.mem.alloc(16);
        e.mem.set_u32(data, cells);
        table.borrow_mut().push((map, key, data));
        blocks.push((cells, data));
    }
    logged(e);
    args![w].to_vec()
}

fn prepare_clearing_an_empty_offset_data_map_only_removes_all(e: &mut Engine) -> Vec<u32> {
    engine(e);
    install_maps(e);
    noop(e, MEMORY_FREE);
    let w = world(e);
    logged(e);
    args![w].to_vec()
}

fn prepare_deleting_all_cells_calls_every_destructor_and_empties_the_map(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    install_cell_functions(e);
    let (w, table) = world_with_cells(e, &[]);
    let map = e.get(w, TESWorldSpace::pCellMap).addr();
    e.register_double(0x7300_0010, |_, _| Ret::default());
    let a = fake_cell(e, 0, 0, 0, 0);
    let b = fake_cell(e, 1, 0, 0, 0);
    table
        .borrow_mut()
        .extend([(map, 1, a), (map, 2, b), (map, 3, 0)]);
    logged(e);
    if stage == 0 {
        return args![w].to_vec();
    }

    e.call(0x0058_77e0, &args![w]);
    let _destroyed: Vec<_> = calls_to(&e, 0x7300_0010);

    table.borrow_mut().extend([(map, 1, a)]);
    e.mem.set_u32(w.addr() + 8, 0x4000);
    logged(e);
    args![w].to_vec()
}

fn prepare_dominant_texture_follows_the_highest_opacity(e: &mut Engine, stage: u32) -> Vec<u32> {
    terrain_engine(e);
    let (this, data) = percent_land(e);
    set_default_texture(e, data, 0, 0xd0);
    set_layers(e, data, 0, &[0x100, 0x101, 0x102, 0x103, 0x104, 0x105]);

    set_opacities(e, data, 0, 5, &[0.1, 0.0, 0.5, 0.7, 0.0, 0.0]);
    if stage == 0 {
        return args![this, 0u32, 5u32].to_vec();
    }

    e.call(0x0053_a630, &args![this, 0u32, 5u32]);

    set_opacities(e, data, 0, 6, &[0.7, 0.0, 0.0, 0.7, 0.0, 0.0]);
    if stage == 1 {
        return args![this, 0u32, 6u32].to_vec();
    }

    e.call(0x0053_a630, &args![this, 0u32, 6u32]);
    if stage == 2 {
        return args![this, 0u32, 7u32].to_vec();
    }

    e.call(0x0053_a630, &args![this, 0u32, 7u32]);
    if stage == 3 {
        return args![this, 4u32, 5u32].to_vec();
    }

    e.call(0x0053_a630, &args![this, 4u32, 5u32]);
    args![this, 0u32, 0x121u32].to_vec()
}

fn prepare_fixed_ref_depends_on_the_type_of_the_base_form(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    e.register_double(REFERENCE_BASE_FORM, |e, a| ret(e.mem.u32(a[0] + 0x20)));
    e.register_double(FORM_TYPE, |e, a| ret(e.mem.u8(a[0] + 4) as u32));
    let reference = e.mem.alloc(0x40);
    let base = e.mem.alloc(0x10);
    e.mem.set_u32(reference + 0x20, base);
    let _ = [
        0xd, 0x15, 0x1b, 0x1c, 0x20, 0x21, 0x25, 0x26, 0x27, 0x2c, 0x2d,
    ];
    for form_type in 0..0x80u8 {
        e.mem.set_u8(base + 4, form_type);
        e.call(0x0058_7c80, &args![reference]);
    }
    if stage == 0 {
        return args![0u32].to_vec();
    }

    e.call(0x0058_7c80, &args![0u32]);
    e.mem.set_u32(reference + 0x20, 0);
    args![reference].to_vec()
}

fn prepare_cell_from_cell_coord_finds_cells_in_range(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let (w, _) = world_with_cells(e, &[(3, -2, 0xCE11), (-0x8000, 0x7fff, 0xED6E)]);
    noop(e, LOG);
    if stage == 0 {
        return args![w, 3u32, -2i32].to_vec();
    }

    e.call(0x0058_75a0, &args![w, 3u32, -2i32]);
    if stage == 1 {
        return args![w, 4u32, -2i32].to_vec();
    }

    e.call(0x0058_75a0, &args![w, 4u32, -2i32]);
    args![w, -0x8000i32, 0x7fffi32].to_vec()
}

fn prepare_opacity_setter_stores_positive_values_and_clears_the_rest(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    terrain_engine(e);
    let (this, data) = percent_land(e);
    if stage == 0 {
        return args![this, 1u32, 9u32, 2u32, 0.75f32].to_vec();
    }

    e.call(0x0053_a8a0, &args![this, 1u32, 9u32, 2u32, 0.75f32]);
    if stage == 1 {
        return args![this, 1u32, 9u32, 2u32, 0.0f32].to_vec();
    }

    e.call(0x0053_a8a0, &args![this, 1u32, 9u32, 2u32, 0.0f32]);
    if stage == 2 {
        return args![this, 1u32, 9u32, 3u32, 0.5f32].to_vec();
    }

    e.call(0x0053_a8a0, &args![this, 1u32, 9u32, 3u32, 0.5f32]);
    if stage == 3 {
        return args![this, 1u32, 9u32, 3u32, -1.0f32].to_vec();
    }

    e.call(0x0053_a8a0, &args![this, 1u32, 9u32, 3u32, -1.0f32]);
    if stage == 4 {
        return args![this, 1u32, 9u32, 6u32, 0.5f32].to_vec();
    }

    e.call(0x0053_a8a0, &args![this, 1u32, 9u32, 6u32, 0.5f32]);
    if stage == 5 {
        return args![this, 4u32, 9u32, 0u32, 0.5f32].to_vec();
    }

    e.call(0x0053_a8a0, &args![this, 4u32, 9u32, 0u32, 0.5f32]);
    if stage == 6 {
        return args![this, 1u32, 0x121u32, 0u32, 0.5f32].to_vec();
    }

    e.call(0x0053_a8a0, &args![this, 1u32, 0x121u32, 0u32, 0.5f32]);

    e.mem
        .set_u32(data.addr() + LoadedLandData::ppPercentArrays.off + 4, 0);
    args![this, 1u32, 9u32, 0u32, 0.0f32].to_vec()
}

fn prepare_a_cell_is_found_by_editor_id(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    install_cell_functions(e);
    let (w, table) = world_with_cells(e, &[]);
    let map = e.get(w, TESWorldSpace::pCellMap).addr();
    let a = fake_cell(e, 0, 0, 0, 0);
    let b = fake_cell(e, 1, 0, 0, 0);
    let c = fake_cell(e, 2, 0, 0, 0);
    table
        .borrow_mut()
        .extend([(map, 1, a), (map, 2, 0), (map, 3, b), (map, 4, c)]);

    e.register_double(EDITOR_ID_COMPARE, move |_, args| {
        ret(if args[0] == b + 0x90 || args[0] == c + 0x90 {
            0
        } else {
            1
        })
    });
    if stage == 0 {
        return args![w, 0x6000u32].to_vec();
    }

    e.call(0x0058_8560, &args![w, 0x6000u32]);
    if stage == 1 {
        return args![w, 0u32].to_vec();
    }

    e.call(0x0058_8560, &args![w, 0u32]);

    e.register_double(EDITOR_ID_COMPARE, |_, _| ret(1));
    args![w, 0x6000u32].to_vec()
}

fn prepare_byte_array_resize_runs_the_range_functions(e: &mut Engine) -> Vec<u32> {
    terrain_engine(e);
    e.register_double(HK_ARRAY_CAPACITY, |_, _| terrain_ret(100));
    e.register_double(BYTE_RANGE_NOTHING, |_, _| Ret::default());
    let array = e.mem.alloc(12);
    e.mem.set_u32(array, 0x1000);
    e.mem.set_i32(array + 4, 10);
    start_log(e);
    args![array, 0xa110u32, 3u32].to_vec()
}

fn prepare_adjusting_the_offsets_moves_the_cells_that_have_one(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (w, data) = grid_engine(e);
    if stage == 0 {
        return args![w, FILE, 0x40u32].to_vec();
    }

    e.call(0x0058_57b0, &args![w, FILE, 0x40u32]);
    let _ = e.get(data, OffsetData::pCellFileOffsets).addr();

    if stage == 1 {
        return args![w, FILE, 0u32].to_vec();
    }

    e.call(0x0058_57b0, &args![w, FILE, 0u32]);
    if stage == 2 {
        return args![w, 0x9999u32, 0x40u32].to_vec();
    }

    e.call(0x0058_57b0, &args![w, 0x9999u32, 0x40u32]);

    e.set(data, OffsetData::pCellFileOffsets, Ptr::NULL);
    args![w, FILE, 0x40u32].to_vec()
}

fn prepare_bounds_test_adds_the_cell_centre(e: &mut Engine) -> Vec<u32> {
    terrain_engine(e);
    vector_doubles(e);
    let (this, _data) = terrain(e);
    let bounds = e.mem.alloc(16);
    for (i, value) in [0i32, 5000, 4000, 100].iter().enumerate() {
        e.mem.set_i32(bounds + 4 * i as u32, *value);
    }
    let vertex = e.mem.alloc(12);
    for (point, _expected) in [
        ([0.0, 0.0, 0.0], 1),
        ([2500.0, 0.0, 0.0], 0),
        ([-2100.0, 0.0, 0.0], 0),
        ([0.0, -2000.0, 0.0], 0),
        ([0.0, 2900.0, 0.0], 1),
        ([0.0, 3500.0, 0.0], 0),
    ] {
        put_v3(e, vertex, point);
        let _ = e.call(0x0053_da60, &args![this, bounds, vertex]).u32() & 0xff;
    }
    args![this, 0u32, vertex].to_vec()
}

fn prepare_clearing_the_persistent_data_empties_the_lists_and_the_map(e: &mut Engine) -> Vec<u32> {
    let (w, table, _lists) = persistent_engine(e);
    let map = w.addr() + 0x50;
    table
        .borrow_mut()
        .extend([(map, 1, 0xA1), (map, 2, 0), (map, 3, 0xA3)]);
    logged(e);
    args![w].to_vec()
}

fn prepare_multibound_data_is_deleted_with_its_lists(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let table = install_maps(e);
    let _ = install_lists(e);
    let w = world(e);
    if stage == 0 {
        return args![w].to_vec();
    }

    e.call(0x0058_7bb0, &args![w]);

    let map = fake_object(e, 0x10, &[(0, 0x7500_0000)]);
    e.register_double(0x7500_0000, |_, _| Ret::default());
    e.set(w, TESWorldSpace::pOverlappedMultiboundMap, Ptr::new(map));
    table
        .borrow_mut()
        .extend([(map, 1, 0xAA), (map, 2, 0), (map, 3, 0xBB)]);
    logged(e);
    args![w].to_vec()
}

fn prepare_saves_before_a_group_header_depends_on_the_group_type(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let w = world(e);
    give_vtable(e, w.addr(), &[(0x3C, WORLD_SAVES_BEFORE)]);
    e.register_double(WORLD_SAVES_BEFORE, |_, a| ret((a[1] == 0x7001) as u32));

    e.register_double(FORM_BY_ID, |_, a| ret(a[0] + 0x6000));
    stub(e, FORM_SAVES_BEFORE_HEADER, 1);
    let _ = |e: &mut Engine, kind: u32, label: u32| {
        let header = group_header(e, kind, label);
        e.call(0x0058_4d40, &args![w, header]).bool()
    };

    logged(e);

    let _casts: Vec<u32> = calls_to(&e, RT_DYNAMIC_CAST).iter().map(|c| c[3]).collect();

    e.register_double(FORM_BY_ID, |_, _| ret(0));

    for _kind in [2, 3, 4, 5, 8, 9, 10] {}

    let record = e.mem.alloc(0x20);
    e.mem.set_u32(record, 0x1234);
    if stage == 0 {
        return args![w, record].to_vec();
    }

    e.call(0x0058_4d40, &args![w, record]);
    args![w, 0u32].to_vec()
}

fn prepare_removing_a_layer_moves_the_others_down(e: &mut Engine, stage: u32) -> Vec<u32> {
    terrain_engine(e);
    let (this, data) = percent_land(e);
    set_layers(e, data, 2, &[0xa, 0xb, 0xc, 0xd, 0xe, 0xf]);
    set_opacities(
        e,
        data,
        2,
        0,
        &[0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625],
    );
    set_opacities(e, data, 2, 288, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    if stage == 0 {
        return args![this, 2u32, 1u32].to_vec();
    }

    e.call(0x0053_abb0, &args![this, 2u32, 1u32]);

    if stage == 1 {
        return args![this, 2u32, 6u32].to_vec();
    }

    e.call(0x0053_abb0, &args![this, 2u32, 6u32]);
    args![this, 4u32, 0u32].to_vec()
}

fn prepare_quadrant_extents_are_the_lowest_and_highest_vertex(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    terrain_engine(e);
    vector_doubles(e);
    e.register_double(TERRAIN_NI_POINT2_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u32(a[0] + 4, a[2]);
        terrain_ret(a[0])
    });
    let (this, data) = terrain(e);
    set_vertex_height(e, data, 1, 17, -7.0);
    set_vertex_height(e, data, 1, 200, 99.0);
    let out = e.mem.alloc(8);
    if stage == 0 {
        return args![this, out, 1u32].to_vec();
    }

    e.call(0x0053_f390, &args![this, out, 1u32]);
    args![this, out, 16u32].to_vec()
}

fn prepare_materials_are_built_for_every_quadrant(e: &mut Engine) -> Vec<u32> {
    terrain_engine(e);
    let (this, data, _nodes) = material_world(e);
    e.set(this, TESObjectLAND::Data, 0x1);

    let base = data.addr() + LoadedLandData::pDefQuadTexture.off;
    e.mem.set_u32(base, 0xa0);
    e.mem.set_u32(base + 4, 0x0bad);
    let layers = e
        .mem
        .u32(data.addr() + LoadedLandData::pQuadTextureArray.off);
    e.mem.set_u32(layers + 4, 0x31);
    e.mem.set_u32(layers + 12, 0x33);
    start_log(e);
    args![this].to_vec()
}

fn prepare_materials_keep_the_colors_of_a_land_with_vertex_colors(e: &mut Engine) -> Vec<u32> {
    terrain_engine(e);
    let (this, data, _nodes) = material_world(e);
    e.set(this, TESObjectLAND::Data, 0x2);
    let colors = e.get(data, LoadedLandData::ppColorsA);
    e.mem.set_f32(element(&e, colors, 0), 0.25);
    args![this].to_vec()
}

fn prepare_materials_need_loaded_meshes(e: &mut Engine, stage: u32) -> Vec<u32> {
    terrain_engine(e);
    let (this, data, _nodes) = material_world(e);
    let meshes = e.get(data, LoadedLandData::ppMesh);
    e.mem.set_u32(meshes.addr(), 0);
    start_log(e);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0053_9960, &args![this]);

    e.set(data, LoadedLandData::ppMesh, Ptr::NULL);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x0053_9960, &args![this]);
    e.set(this, TESObjectLAND::pLoadedData, Ptr::NULL);
    args![this].to_vec()
}

fn prepare_a_mobile_persistent_ref_goes_in_the_mobile_list(e: &mut Engine) -> Vec<u32> {
    let (w, _table, _lists) = persistent_engine(e);
    let reference = persistent_reference(e, [0.0; 3], false, 0);
    logged(e);
    args![w, reference].to_vec()
}

fn prepare_a_fixed_persistent_ref_goes_in_the_list_of_its_cell(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (w, table, _lists) = persistent_engine(e);
    let reference = persistent_reference(e, [4097.0, -1.0, 0.0], true, 0);
    if stage == 0 {
        return args![w, reference].to_vec();
    }

    e.call(0x0058_7d10, &args![w, reference]);
    let _ = w.addr() + 0x50;
    let _ = key(1, -1);

    let _ = table.borrow().clone();

    let other = persistent_reference(e, [4100.0, -2.0, 0.0], true, 0);
    args![w, other].to_vec()
}

fn prepare_persistent_refs_with_form_flag_0x4000_are_left_out(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (w, _table, _lists) = persistent_engine(e);
    let reference = persistent_reference(e, [0.0; 3], true, 0x4000);
    logged(e);
    if stage == 0 {
        return args![w, reference].to_vec();
    }

    e.call(0x0058_7d10, &args![w, reference]);
    if stage == 1 {
        return args![w, reference].to_vec();
    }

    e.call(0x0058_7e40, &args![w, reference]);
    e.call(0x0058_7ff0, &args![w, reference]);
    args![w, 0u32].to_vec()
}

fn prepare_unit_cross_product(e: &mut Engine, stage: u32) -> Vec<u32> {
    terrain_engine(e);
    vector_doubles(e);
    let (a, b, out) = (e.mem.alloc(12), e.mem.alloc(12), e.mem.alloc(12));
    put_v3(e, a, [3.0, 0.0, 0.0]);
    put_v3(e, b, [0.0, 2.0, 0.0]);
    if stage == 0 {
        return args![a, out, b].to_vec();
    }

    let _ = e.call(0x0053_d1a0, &args![a, out, b]);

    if stage == 1 {
        return args![b, out, a].to_vec();
    }

    e.call(0x0053_d1a0, &args![b, out, a]);

    put_v3(e, b, [6.0, 0.0, 0.0]);
    put_v3(e, out, [9.0, 9.0, 9.0]);
    args![a, out, b].to_vec()
}

fn prepare_removing_a_persistent_ref_empties_and_deletes_the_cells_list(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (w, table, lists) = persistent_engine(e);
    let reference = persistent_reference(e, [4097.0, -1.0, 0.0], true, 0);
    let map = w.addr() + 0x50;

    let busy = make_list(e, &[0x1111, 0x2222]);
    table.borrow_mut().push((map, key(1, -1), busy));
    if stage == 0 {
        return args![w, reference].to_vec();
    }

    e.call(0x0058_7e40, &args![w, reference]);

    lists.borrow_mut().clear();
    let empty = make_list(e, &[]);
    table.borrow_mut()[0].2 = empty;
    if stage == 1 {
        return args![w, reference].to_vec();
    }

    e.call(0x0058_7e40, &args![w, reference]);

    lists.borrow_mut().clear();
    if stage == 2 {
        return args![w, reference].to_vec();
    }

    e.call(0x0058_7e40, &args![w, reference]);

    let mobile = persistent_reference(e, [0.0; 3], false, 0);
    args![w, mobile].to_vec()
}

fn prepare_update_mesh_refreshes_the_materials_of_a_quadrant(e: &mut Engine) -> Vec<u32> {
    terrain_engine(e);
    let (this, data, _node, _property, _locked) = update_world(e, 9);

    let normals = e.get(data, LoadedLandData::ppNormals);
    let block = element(&e, normals, 1);
    e.mem.set_u32(block, 0xabcd_0123);
    e.mem.set_u32(block + 0xd88, 0x7777_8888);
    set_default_texture(e, data, 1, 0xa0);
    set_layers(e, data, 1, &[0xb0, 0, 0x0bad, 0, 0, 0xb5]);
    start_log(e);
    args![this, 1u32, 0u32].to_vec()
}

fn prepare_update_mesh_uses_the_default_land_texture_without_a_quadrant_texture(
    e: &mut Engine,
) -> Vec<u32> {
    terrain_engine(e);
    let (this, data, _node, _property, _locked) = update_world(e, 12);
    set_default_texture(e, data, 1, 0);
    start_log(e);
    args![this, 1u32, 0u32].to_vec()
}

fn prepare_update_mesh_leaves_other_property_types_alone(e: &mut Engine, stage: u32) -> Vec<u32> {
    terrain_engine(e);
    let (this, _data, _node, _property, _locked) = update_world(e, 7);
    start_log(e);
    if stage == 0 {
        return args![this, 1u32, 0u32].to_vec();
    }

    e.call(0x0053_a090, &args![this, 1u32, 0u32]);
    let _ = end_log(e);

    terrain_engine(e);
    let (this, _data, _node, _property, _locked) = update_world(e, 13);
    start_log(e);
    args![this, 1u32, 0u32].to_vec()
}

fn prepare_update_mesh_without_materials_only_updates_the_nodes(e: &mut Engine) -> Vec<u32> {
    terrain_engine(e);
    let (this, _data, _node, _property, _locked) = update_world(e, 9);
    start_log(e);
    args![this, 0u32, 0u32].to_vec()
}

fn prepare_update_mesh_without_meshes_allocates_the_data_instead(e: &mut Engine) -> Vec<u32> {
    terrain_engine(e);

    let (this, _data) = land_with_data(e);

    start_log(e);
    args![this, 1u32, 0u32].to_vec()
}

fn prepare_find_land_data_searches_the_files_from_the_last_and_reports_the_first_hit(
    e: &mut Engine,
) -> Vec<u32> {
    let (w, data) = grid_engine(e);
    e.set(data, OffsetData::OffsetMinCoords_x, 0.0);
    e.set(data, OffsetData::OffsetMinCoords_y, 0.0);
    e.set(data, OffsetData::OffsetMaxCoords_x, 0.0);
    e.set(data, OffsetData::OffsetMaxCoords_y, 0.0);
    let table = e.get(data, OffsetData::pCellFileOffsets).addr();
    e.mem.set_u32(table, 0x500);
    let at = data.addr();

    e.register_double(OFFSET_DATA_OF_FILE, move |_, _| ret(at));
    install_parents(e, vec![]);
    stub(e, FORM_FILE_COUNT, 3);
    e.register_double(FORM_GET_FILE, |_, a| ret(0xf000 + a[1]));
    e.register_double(FILE_THREAD_SAFE, |_, a| ret(a[0]));
    stub(e, FILE_IS_MASTER, 1);
    stub(e, FILE_SET_OFFSET, 1);

    e.register_double(CELL_FIND_LAND_DATA_IN_FILE, |_, a| {
        ret((a[0] != 0xf002) as u32)
    });
    stub(e, FILE_CURRENT_OFFSET, 0x777);
    let out_file = e.mem.alloc(4);
    let out_offset = e.mem.alloc(4);
    e.mem.set_u32(out_file, 0xdead);
    logged(e);
    args![w, 0i32, 0i32, out_file, out_offset].to_vec()
}

fn prepare_find_land_data_that_nothing_has_leaves_the_outputs_zeroed(e: &mut Engine) -> Vec<u32> {
    let (w, _) = grid_engine(e);
    install_parents(e, vec![]);
    stub(e, FORM_FILE_COUNT, 1);
    e.register_double(FORM_GET_FILE, |_, _| ret(FILE));
    e.register_double(FILE_THREAD_SAFE, |_, a| ret(a[0]));
    stub(e, FILE_IS_MASTER, 1);
    let out = e.mem.alloc(8);
    e.mem.set_u32(out, 0xdead);
    e.mem.set_u32(out + 4, 0xbeef);
    args![w, 7i32, 7i32, out, out + 4].to_vec()
}

fn prepare_find_land_data_of_a_world_that_uses_its_parents_cells_asks_the_parent(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let child = world(e);
    let parent = world(e);
    install_parents(e, vec![(child.addr(), 0, parent.addr())]);

    e.register_double(FORM_FILE_COUNT, |_, a| ret((a[0] == 0) as u32));
    let out = e.mem.alloc(8);
    e.mem.set_u32(out, 0xdead);
    logged(e);
    args![child, 1i32, 2i32, out, out + 4].to_vec()
}

fn prepare_find_land_data_asks_for_the_parent_twice_before_recursing(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let child = world(e);
    let parent = world(e);
    install_parents(e, vec![(child.addr(), 0, parent.addr())]);
    e.register_double(FORM_FILE_COUNT, |_, _| ret(0));
    let out = e.mem.alloc(8);
    logged(e);
    args![child, 1i32, 2i32, out, out + 4].to_vec()
}

fn prepare_saves_before_a_form_orders_cells_references_and_worlds(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let w = world(e);
    give_vtable(e, w.addr(), &[(0x3C, WORLD_SAVES_BEFORE)]);

    e.register_double(WORLD_SAVES_BEFORE, |_, a| ret((a[1] == 0x7001) as u32));
    e.mem.set_u32(w.addr() + 0xC, 0x20);
    let form = e.mem.alloc(0x20);

    stub(e, FORM_TYPE, 0x39);
    stub(e, CELL_GET_WORLD_SPACE, w.addr());
    logged(e);
    if stage == 0 {
        return args![w, form].to_vec();
    }

    e.call(0x0058_4be0, &args![w, form]);

    stub(e, CELL_GET_WORLD_SPACE, 0x7001);
    if stage == 1 {
        return args![w, form].to_vec();
    }

    e.call(0x0058_4be0, &args![w, form]);
    stub(e, CELL_GET_WORLD_SPACE, 0x7002);
    if stage == 2 {
        return args![w, form].to_vec();
    }

    e.call(0x0058_4be0, &args![w, form]);

    stub(e, CELL_GET_WORLD_SPACE, 0);
    if stage == 3 {
        return args![w, form].to_vec();
    }

    e.call(0x0058_4be0, &args![w, form]);

    e.register_double(RT_DYNAMIC_CAST, |_, _| ret(0));
    if stage == 4 {
        return args![w, form].to_vec();
    }

    e.call(0x0058_4be0, &args![w, form]);
    e.register_double(RT_DYNAMIC_CAST, |_, a| ret(a[0]));

    let child = e.mem.alloc(0x20);
    give_vtable(e, child, &[(0, CHILD_OWNER)]);
    e.register_double(CHILD_OWNER, |_, _| ret(0x7001));
    e.register_double(RT_DYNAMIC_CAST, move |_, _| ret(child));
    for form_type in [0x3a, 0x40, 0x42, 0x43, 0x69] {
        stub(e, FORM_TYPE, form_type);
        e.call(0x0058_4be0, &args![w, form]);
    }

    stub(e, FORM_SAVES_BEFORE_FORM, 0);
    for form_type in [0x38, 0x44, 0x68, 0x6a] {
        stub(e, FORM_TYPE, form_type);
        e.call(0x0058_4be0, &args![w, form]);
    }
    e.register_double(RT_DYNAMIC_CAST, |_, a| ret(a[0]));

    stub(e, FORM_TYPE, 0x41);
    e.mem.set_u32(form + 0xC, 0x21);
    if stage == 5 {
        return args![w, form].to_vec();
    }

    e.call(0x0058_4be0, &args![w, form]);
    e.mem.set_u32(form + 0xC, 0x20);
    if stage == 6 {
        return args![w, form].to_vec();
    }

    e.call(0x0058_4be0, &args![w, form]);
    e.mem.set_u32(form + 0xC, 0x1f);
    if stage == 7 {
        return args![w, form].to_vec();
    }

    e.call(0x0058_4be0, &args![w, form]);

    stub(e, FORM_TYPE, 0x2a);
    stub(e, FORM_SAVES_BEFORE_FORM, 1);
    args![w, form].to_vec()
}

fn prepare_vertex_world_position_from_the_cell_and_quadrant(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    terrain_engine(e);
    let (this, data) = terrain(e);
    e.set(data, LoadedLandData::iCellX, 2);
    e.set(data, LoadedLandData::iCellY, -1);
    let out = e.mem.alloc(12);
    if stage == 0 {
        return args![this, out, 3u32, 20u32, 0u32, 0u32].to_vec();
    }

    let _ = e.call(0x0053_b450, &args![this, out, 3u32, 20u32, 0u32, 0u32]);

    let (cell_x, cell_y) = (e.mem.alloc(4), e.mem.alloc(4));
    e.mem.set_i32(cell_x, 5);
    e.mem.set_i32(cell_y, 6);
    args![this, out, 0u32, 0u32, cell_x, cell_y].to_vec()
}

fn prepare_assigning_persistent_refs_to_a_cell_uses_the_fixed_list_and_the_mobile_ones_inside(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (w, table, _) = persistent_engine(e);
    noop(e, CELL_ADD_REFERENCE);
    let cell = fake_cell(e, 3, 4, 0, 0);

    let fixed = make_list(e, &[0xF1, 0xF2]);
    table.borrow_mut().push((w.addr() + 0x50, key(3, 4), fixed));

    let inside = fake_reference(e, [1.0, 2.0, 0.0], 0);
    let outside = fake_reference(e, [9.0, 9.0, 0.0], 0);
    let owned = fake_reference(e, [1.0, 2.0, 0.0], 0);
    for (r, parent) in [(inside, 0), (outside, 0), (owned, cell)] {
        e.mem.set_u32(r + 0x40 + 0x20, parent);
    }
    e.register_double(REFERENCE_WORD_40, |e, a| ret(e.mem.u32(a[0] + 0x60)));
    e.register_double(CELL_CONTAINS_POINT, |e, a| {
        ret((e.mem.f32(a[1]) < 5.0) as u32)
    });
    let mobile = make_list(e, &[inside, outside, owned]);

    let head = w.addr() + 0x60;
    e.mem.set_u32(head, e.mem.u32(mobile));
    e.mem.set_u32(head + 4, e.mem.u32(mobile + 4));
    logged(e);
    if stage == 0 {
        return args![w, cell].to_vec();
    }

    e.call(0x0058_8150, &args![w, cell]);
    let _added: Vec<u32> = calls_to(&e, CELL_ADD_REFERENCE)
        .iter()
        .map(|a| a[1])
        .collect();

    logged(e);
    args![w, 0u32].to_vec()
}

fn prepare_swapping_a_layer_with_the_default_texture_recomputes_its_opacity(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    terrain_engine(e);
    let (this, data) = percent_land(e);
    set_default_texture(e, data, 0, 0xd0);
    set_layers(e, data, 0, &[0xa, 0xb, 0, 0, 0, 0]);
    set_opacities(e, data, 0, 3, &[0.25, 0.5, 0.0, 0.0, 0.0, 0.0]);

    set_opacities(e, data, 0, 4, &[0.75, 0.75, 0.0, 0.0, 0.0, 0.0]);
    if stage == 0 {
        return args![this, 0u32, 1u32].to_vec();
    }

    e.call(0x0053_ace0, &args![this, 0u32, 1u32]);

    if stage == 1 {
        return args![this, 0u32, 6u32].to_vec();
    }

    e.call(0x0053_ace0, &args![this, 0u32, 6u32]);
    args![this, 4u32, 0u32].to_vec()
}

fn prepare_grass_records_are_built_for_the_default_texture_and_the_layers(
    e: &mut Engine,
) -> Vec<u32> {
    terrain_engine(e);
    grass_doubles(e);

    e.set_global(GRASS_SETTING_THRESHOLD + 4, 2.0f32);
    e.set_global(GRASS_SETTING_MAXIMUM + 4, 2i32);
    e.set_global(GRASS_SETTING_STEP + 4, 8i32);
    let (this, data) = terrain(e);
    let (form1, form2, form3) = (
        terrain_grass_form(e, 0x111),
        terrain_grass_form(e, 0x222),
        terrain_grass_form(e, 0x333),
    );

    let default = grass_texture(e, &[form1, form2]);
    set_default_texture(e, data, 0, default);
    let layer = grass_texture(e, &[form3]);
    set_layers(e, data, 1, &[layer]);
    for offset in GRASS_SAMPLE_OFFSETS {
        set_opacities(e, data, 1, (144 + offset) as u32, &[0.95]);
    }
    let sets = recorder::<(u32, u32, u32)>();
    let sink = sets.clone();
    e.register_double(GRASS_MAP_SET_AT, move |_, a| {
        sink.borrow_mut().push((a[0], a[1], a[2]));
        Ret::default()
    });
    start_log(e);
    args![this].to_vec()
}

fn prepare_grass_samples_that_average_below_the_threshold_are_cleared(e: &mut Engine) -> Vec<u32> {
    terrain_engine(e);
    grass_doubles(e);
    e.set_global(GRASS_SETTING_THRESHOLD + 4, 0.5f32);
    e.set_global(GRASS_SETTING_MAXIMUM + 4, 0i32);
    e.set_global(GRASS_SETTING_STEP + 4, 8i32);
    let (this, data) = terrain(e);
    let form = terrain_grass_form(e, 0x444);

    let layer = grass_texture(e, &[form]);
    set_layers(e, data, 2, &[layer]);
    set_opacities(e, data, 2, 144, &[0.9]);
    let sets = recorder::<u32>();
    let sink = sets.clone();
    e.register_double(GRASS_MAP_SET_AT, move |_, a| {
        sink.borrow_mut().push(a[2]);
        Ret::default()
    });
    args![this].to_vec()
}

fn prepare_grass_step_defaults_to_two(e: &mut Engine, stage: u32) -> Vec<u32> {
    terrain_engine(e);
    grass_doubles(e);
    e.set_global(GRASS_SETTING_THRESHOLD + 4, 0.5f32);
    e.set_global(GRASS_SETTING_MAXIMUM + 4, 0i32);
    e.set_global(GRASS_SETTING_STEP + 4, 3i32);
    let (this, _data) = terrain(e);
    start_log(e);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0053_bc10, &args![this]);
    let _ = end_log(e);

    let bare = land(e);
    start_log(e);
    args![bare].to_vec()
}

fn prepare_add_cell_puts_an_exterior_cell_in_the_map(e: &mut Engine) -> Vec<u32> {
    engine(e);
    install_cell_functions(e);
    let (w, _table) = world_with_cells(e, &[]);
    let _ = e.get(w, TESWorldSpace::pCellMap).addr();
    noop(e, CELL_SET_WORLD_SPACE);
    logged(e);
    let cell = fake_cell(e, 4, -5, 0, 0);
    args![w, cell].to_vec()
}

fn prepare_add_cell_refuses_nothing_flagged_or_taken(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    install_cell_functions(e);
    let (w, _table) = world_with_cells(e, &[]);
    noop(e, CELL_SET_WORLD_SPACE);
    noop(e, LOG);
    if stage == 0 {
        return args![w, 0u32].to_vec();
    }

    e.call(0x0058_7670, &args![w, 0u32]);

    let flagged = fake_cell(e, 1, 1, 1, 0);
    if stage == 1 {
        return args![w, flagged].to_vec();
    }

    e.call(0x0058_7670, &args![w, flagged]);

    let first = fake_cell(e, 7, 8, 0, 0);
    e.mem.set_u32(first + 0xC, 0x00AB_CDEF);
    if stage == 2 {
        return args![w, first].to_vec();
    }

    e.call(0x0058_7670, &args![w, first]);
    let second = fake_cell(e, 7, 8, 0, 0);
    logged(e);
    args![w, second].to_vec()
}

fn prepare_add_cell_makes_a_persistent_cell_the_persistent_cell_once(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    install_cell_functions(e);
    let (w, _table) = world_with_cells(e, &[]);
    noop(e, CELL_SET_WORLD_SPACE);
    let persistent = fake_cell(e, 0, 0, 0, 0x400);
    if stage == 0 {
        return args![w, persistent].to_vec();
    }

    e.call(0x0058_7670, &args![w, persistent]);

    let another = fake_cell(e, 0, 0, 0, 0x400);
    logged(e);
    args![w, another].to_vec()
}

fn prepare_neighbours_are_found_through_the_data_handler(e: &mut Engine) -> Vec<u32> {
    terrain_engine(e);
    let (this, _lands) = neighbour_world(e);
    let (found, loaded) = (e.mem.alloc(0x20), e.mem.alloc(8));
    start_log(e);
    args![this, found, 0u32, loaded].to_vec()
}

fn prepare_neighbours_without_arrays_are_loaded_on_request(e: &mut Engine, stage: u32) -> Vec<u32> {
    terrain_engine(e);
    let (this, _lands) = neighbour_world(e);
    let (found, loaded) = (e.mem.alloc(0x20), e.mem.alloc(8));
    if stage == 0 {
        return args![this, found, 1u32, loaded].to_vec();
    }

    e.call(0x0053_d330, &args![this, found, 1u32, loaded]);
    let _entries: Vec<u32> = (0..8).map(|i| e.mem.u32(found + 4 * i)).collect();

    let found = e.mem.alloc(0x20);
    if stage == 1 {
        return args![this, found, 1u32, 0u32].to_vec();
    }

    e.call(0x0053_d330, &args![this, found, 1u32, 0u32]);
    let _entries: Vec<u32> = (0..8).map(|i| e.mem.u32(found + 4 * i)).collect();

    start_log(e);
    args![this, 0u32, 1u32, loaded].to_vec()
}

fn prepare_border_normals_are_computed_for_the_border_vertices(e: &mut Engine) -> Vec<u32> {
    terrain_engine(e);
    vector_doubles(e);
    let (this, _data) = terrain(e);
    let lands = e.mem.alloc(0x20);
    args![this, lands, 0u32].to_vec()
}

fn prepare_border_normals_find_the_neighbours_when_none_are_given(e: &mut Engine) -> Vec<u32> {
    terrain_engine(e);
    vector_doubles(e);
    let (this, _data) = terrain(e);
    e.set_global(DATA_HANDLER, 0x0900_0000u32);
    e.register_double(TES_GET_CELL, |_, _| terrain_ret(0));
    start_log(e);
    args![this, 0u32, 0u32].to_vec()
}

fn prepare_border_normals_respect_the_bounds_and_report_a_complete_ring(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    terrain_engine(e);
    vector_doubles(e);
    let (this, _data) = terrain(e);

    let lands = e.mem.alloc(0x20);
    for i in 0..8 {
        e.mem.set_u32(lands + 4 * i, 0xaaaa);
    }
    let bounds = e.mem.alloc(16);
    for (i, value) in [10000i32, 10000, 10001, 10000].iter().enumerate() {
        e.mem.set_i32(bounds + 4 * i as u32, *value);
    }
    if stage == 0 {
        return args![this, lands, bounds].to_vec();
    }

    e.call(0x0053_d8f0, &args![this, lands, bounds]);

    let (other, _other_data) = terrain(e);
    e.set(other, TESObjectLAND::Data, 0);
    args![other, lands, 0u32].to_vec()
}

fn prepare_creating_offset_data_makes_it_once_with_the_widest_bounds(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let _ = install_maps(e);
    let files = file_chain(e, 2);
    set_word(e, FLOAT_MAX_VALUE, f32::MAX.to_bits());
    set_word(e, FLOAT_MIN_VALUE, (-f32::MAX).to_bits());
    e.register_double(OFFSET_DATA_CONSTRUCT, |_, a| ret(a[0]));

    e.register_double(NI_POINT2_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u32(a[0] + 4, a[2]);
        ret(a[0])
    });
    let w = world(e);
    if stage == 0 {
        return args![w, files[0]].to_vec();
    }

    let _ = e.call(0x0058_8b00, &args![w, files[0]]).ptr::<OffsetData>();

    if stage == 1 {
        return args![w, files[1]].to_vec();
    }

    e.call(0x0058_8b00, &args![w, files[1]]);
    args![w, files[0]].to_vec()
}

fn prepare_create_duplicate_form_copies_the_cells_into_the_new_world_space(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let w = world(e);
    let copy = world(e);
    e.register_double(FORM_CREATE_DUPLICATE, move |_, _| ret(copy.addr()));
    let copy_map = e.mem.alloc(0x10);
    e.mem.set_u32(copy.addr() + 0x30, copy_map);
    noop(e, MAP_REMOVE_ALL);
    noop(e, ADD_CELL);
    noop(e, FINISH_DUPLICATE);
    e.register_double(GET_PERSISTENT_CELL, |e, a| ret(e.mem.u32(a[0] + 0x34)));

    e.register_double(CELL_DUPLICATE, |e, _| {
        let duplicate = e.mem.alloc(0x20);
        give_vtable(e, duplicate, &[(0xC8, CELL_SET_ALTERED)]);
        ret(duplicate)
    });
    noop(e, CELL_SET_ALTERED);
    let sources: Vec<u32> = (0..3)
        .map(|_| {
            let cell = e.mem.alloc(0x20);
            give_vtable(e, cell, &[(0x40, CELL_DUPLICATE)]);
            cell
        })
        .collect();
    install_cell_map(e, vec![sources[0], 0, sources[1]]);
    e.set(w, TESWorldSpace::pPersistentCell, Ptr::new(sources[2]));
    logged(e);
    let other = 0xcafeu32;
    args![w, 1u32, other].to_vec()
}

fn prepare_create_duplicate_form_skips_duplicates_that_are_not_cells_and_a_missing_persistent_cell(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let w = world(e);
    let copy = world(e);
    e.register_double(FORM_CREATE_DUPLICATE, move |_, _| ret(copy.addr()));
    let copy_map = e.mem.alloc(0x10);
    e.mem.set_u32(copy.addr() + 0x30, copy_map);
    noop(e, MAP_REMOVE_ALL);
    noop(e, ADD_CELL);
    noop(e, FINISH_DUPLICATE);
    e.register_double(GET_PERSISTENT_CELL, |e, a| ret(e.mem.u32(a[0] + 0x34)));

    e.register_double(CELL_DUPLICATE, |_, _| ret(0x9999));
    e.register_double(RT_DYNAMIC_CAST, |_, a| {
        ret(if a[3] == TYPE_TES_OBJECT_CELL {
            0
        } else {
            a[0]
        })
    });
    let cell = e.mem.alloc(0x20);
    give_vtable(e, cell, &[(0x40, CELL_DUPLICATE)]);
    install_cell_map(e, vec![cell]);
    logged(e);
    args![w, 0u32, 0u32].to_vec()
}

fn prepare_position_and_normal_on_a_vertex(e: &mut Engine) -> Vec<u32> {
    terrain_engine(e);
    let (this, info) = normal_world(e, 0, 0);
    let compared = recorder::<([f32; 3], [f32; 3])>();
    let sink = compared.clone();
    e.register_double(NI_POINT3_SAME_XY, move |e, a| {
        sink.borrow_mut().push((v3(e, a[0]), v3(e, a[1])));
        terrain_ret(1)
    });
    let (position, normal) = (e.mem.alloc(12), e.mem.alloc(12));
    args![this, info, position, normal].to_vec()
}

fn prepare_fractional_position_weighs_the_vertex_normals(e: &mut Engine) -> Vec<u32> {
    terrain_engine(e);
    let (this, info) = normal_world(e, 0, 0);

    e.register_double(FLOAT_MODULO, |_, a| {
        float_ret(if f32::from_bits(a[0]) == 256.0 {
            32.0
        } else {
            64.0
        })
    });
    let (position, normal) = (e.mem.alloc(12), e.mem.alloc(12));
    args![this, info, position, normal].to_vec()
}

fn prepare_cell_by_editor_id_searches_each_file_of_the_world_space(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (w, _) = grid_engine(e);

    const NO_TABLE: u32 = 0x5555;
    stub(e, FORM_FILE_COUNT, 2);
    e.register_double(FORM_GET_FILE, |_, a| {
        ret(if a[1] == 0 { NO_TABLE } else { FILE })
    });
    e.register_double(FILE_THREAD_SAFE, |_, a| ret(a[0]));
    let _ = install_positioned(
        e,
        vec![
            (BASE_OFFSET + 0x500, RECORD_TYPE_CELL, 1, "OtherCell"),
            (BASE_OFFSET + 0x900, RECORD_TYPE_CELL, 2, "GoodspringsCell"),
        ],
    );
    e.register_double(EDITOR_ID_COMPARE, |e, a| {
        let (x, y) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
        ret((lower(&x) != lower(&y)) as u32)
    });
    let out_x = e.mem.alloc(4);
    let out_y = e.mem.alloc(4);
    let name = e.mem.alloc(32);
    e.mem.set_cstr(name, b"GOODSPRINGSCELL");
    if stage == 0 {
        return args![w, name, out_x, out_y].to_vec();
    }

    let _ = e.call(0x0058_5940, &args![w, name, out_x, out_y]).bool();

    e.mem.set_i32(out_x, -77);
    e.mem.set_i32(out_y, -78);
    e.mem.set_cstr(name, b"NoSuchCell");
    args![w, name, out_x, out_y].to_vec()
}

fn prepare_cell_by_editor_id_ignores_records_that_are_not_cells_or_have_no_editor_id(
    e: &mut Engine,
) -> Vec<u32> {
    let (w, _) = grid_engine(e);
    stub(e, FORM_FILE_COUNT, 1);
    e.register_double(FORM_GET_FILE, |_, _| ret(FILE));
    e.register_double(FILE_THREAD_SAFE, |_, a| ret(a[0]));
    install_positioned(
        e,
        vec![
            (BASE_OFFSET + 0x500, 0x41, 1, "Match"),
            (BASE_OFFSET + 0x900, RECORD_TYPE_CELL, 2, ""),
        ],
    );
    e.register_double(EDITOR_ID_COMPARE, |_, _| ret(0));
    let out = e.mem.alloc(8);
    let name = e.mem.alloc(8);
    e.mem.set_cstr(name, b"Match");
    args![w, name, out, out + 4].to_vec()
}

fn prepare_loaded_land_data_constructor_clears_the_data(e: &mut Engine) -> Vec<u32> {
    terrain_engine(e);
    e.set_global(DEFAULT_LAND_TEXTURE, 0x1111u32);
    for address in [
        SMART_POINTER_CONSTRUCT,
        EH_VECTOR_CONSTRUCT,
        TEXTURING_PROPERTY_SET,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    e.register_double(TERRAIN_NI_POINT2_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u32(a[0] + 4, a[2]);
        terrain_ret(a[0])
    });
    let this: Ptr<LoadedLandData> = e.new_object();
    e.mem.write(this.addr(), &[0xff; 0xa4]);
    start_log(e);
    args![this].to_vec()
}

fn prepare_height_extents_of_the_land(e: &mut Engine, stage: u32) -> Vec<u32> {
    terrain_engine(e);
    vector_doubles(e);
    fourth_session_data(e);
    e.set_global(F32_MINUS_2048, -2048.0f32);
    e.register_double(TERRAIN_NI_POINT2_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u32(a[0] + 4, a[2]);
        terrain_ret(a[0])
    });
    let out = e.mem.alloc(8);

    let bare = land(e);
    if stage == 0 {
        return args![bare, out].to_vec();
    }

    e.call(0x0053_f440, &args![bare, out]);

    let (this, data) = terrain(e);
    e.set(data, LoadedLandData::HeightExtentsMin, -3.0);
    e.set(data, LoadedLandData::HeightExtentsMax, 9.0);
    start_log(e);
    if stage == 1 {
        return args![this, out].to_vec();
    }

    e.call(0x0053_f440, &args![this, out]);

    e.set(data, LoadedLandData::HeightExtentsMin, f32::MAX);
    e.set(data, LoadedLandData::HeightExtentsMax, -f32::MAX);
    e.set(this, TESObjectLAND::Data, FLAG_LOADED | FLAG_HEIGHTS);
    set_vertex_height(e, data, 0, 5, -4.0);
    set_vertex_height(e, data, 3, 6, 12.0);
    if stage == 2 {
        return args![this, out].to_vec();
    }

    e.call(0x0053_f440, &args![this, out]);

    e.set(data, LoadedLandData::HeightExtentsMin, f32::MAX);
    e.set(data, LoadedLandData::HeightExtentsMax, -f32::MAX);
    e.set(this, TESObjectLAND::Data, FLAG_LOADED);
    args![this, out].to_vec()
}

fn prepare_the_ring_walk_does_nothing_without_a_visitor(e: &mut Engine) -> Vec<u32> {
    let (w, _visits, _) = ring_engine(e, &[(0, 0)]);
    let point = ring_point(e, 10.0, 10.0);
    let f = f32::MAX;
    logged(e);
    args![w, point, f, point, f, 0u32, 0u32].to_vec()
}

fn prepare_the_ring_walk_visits_the_cell_then_the_rings_then_the_persistent_cell(
    e: &mut Engine,
) -> Vec<u32> {
    let cells = [(0, 0), (1, 0), (-1, 1), (0, -1), (3, 3)];
    let (w, _visits, _c) = ring_engine(e, &cells);
    let persistent = e.mem.alloc(0x20);
    e.set(w, TESWorldSpace::pPersistentCell, Ptr::new(persistent));
    let point = ring_point(e, 100.0, 100.0);
    let f = f32::MAX;
    logged(e);
    args![w, point, f, point, f, 0x4000u32, 0x77u32].to_vec()
}

fn prepare_the_ring_walk_without_a_centre_cell_starts_with_the_ring(e: &mut Engine) -> Vec<u32> {
    let (w, _visits, _c) = ring_engine(e, &[(1, 1)]);
    let point = ring_point(e, 100.0, 100.0);
    let f = f32::MAX;
    args![w, point, f, point, f, 1u32, 0u32].to_vec()
}

fn prepare_the_ring_walk_stops_when_a_visit_returns_false(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (w, _, _) = ring_engine(e, &[(0, 0), (1, 0)]);
    let count = Rc::new(RefCell::new(0u32));
    let c = count.clone();
    e.register_double(CELL_FOR_REFERENCES_IN_RANGE, move |_, _| {
        *c.borrow_mut() += 1;
        ret(0)
    });
    let point = ring_point(e, 10.0, 10.0);
    let f = f32::MAX;
    if stage == 0 {
        return args![w, point, f, point, f, 1u32, 0u32].to_vec();
    }

    e.call(0x0058_85f0, &args![w, point, f, point, f, 1u32, 0u32]);

    let (w, _, _) = ring_engine(e, &[(0, 0), (1, 0), (-1, 1)]);
    let count = Rc::new(RefCell::new(0u32));
    let c = count.clone();
    e.register_double(CELL_FOR_REFERENCES_IN_RANGE, move |_, _| {
        *c.borrow_mut() += 1;
        ret((*c.borrow() < 2) as u32)
    });
    let point = ring_point(e, 10.0, 10.0);
    args![w, point, f, point, f, 1u32, 0u32].to_vec()
}

fn prepare_the_ring_walk_skips_cells_outside_the_radii(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (w, visits, _c) = ring_engine(e, &[(0, 0), (1, 0), (-1, 0), (0, 1)]);
    let point = ring_point(e, 10.0, 10.0);
    let f = f32::MAX;
    if stage == 0 {
        return args![w, point, 50.0f32, point, f, 1u32, 0u32].to_vec();
    }

    e.call(0x0058_85f0, &args![w, point, 50.0f32, point, f, 1u32, 0u32]);

    visits.borrow_mut().clear();
    if stage == 1 {
        return args![w, point, f, point, 50.0f32, 1u32, 0u32].to_vec();
    }

    e.call(0x0058_85f0, &args![w, point, f, point, 50.0f32, 1u32, 0u32]);

    visits.borrow_mut().clear();
    args![w, point, f32::NAN, point, f, 1u32, 0u32].to_vec()
}

fn prepare_weak_layers_are_dropped_and_the_strongest_becomes_the_default(
    e: &mut Engine,
) -> Vec<u32> {
    terrain_engine(e);
    let (this, data) = percent_land(e);
    set_default_texture(e, data, 0, 0x400);

    set_layers(e, data, 0, &[0x500, 0x501, 0, 0, 0, 0]);
    for vertex in 0..0x121 {
        set_opacities(e, data, 0, vertex, &[0.9]);
    }
    start_log(e);
    args![this].to_vec()
}

fn prepare_dropping_weak_layers_keeps_a_stronger_default(e: &mut Engine, stage: u32) -> Vec<u32> {
    terrain_engine(e);
    let (this, data) = percent_land(e);
    set_default_texture(e, data, 1, 0x400);
    set_layers(e, data, 1, &[0x500, 0, 0, 0, 0, 0]);

    set_opacities(e, data, 1, 0, &[0.01]);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0053_a940, &args![this]);

    let bare = land(e);
    args![bare].to_vec()
}

fn prepare_normals_are_rebuilt_from_the_triangles(e: &mut Engine) -> Vec<u32> {
    terrain_engine(e);
    vector_doubles(e);
    let (this, data) = terrain(e);
    triangle_list(e, &[[0, 1, 17]]);
    let unitized = recorder::<(u32, u32, u32)>();
    let sink = unitized.clone();
    e.register_double(NI_POINT3_UNITIZE_VECTORS, move |_, a| {
        sink.borrow_mut().push((a[0], a[1], a[2]));
        Ret::default()
    });
    for quadrant in 0..4 {
        for vertex in 0..0x121 {
            set_normal(e, data, quadrant, vertex, [9.0, 9.0, 9.0]);
            set_normal_flag(e, data, quadrant, vertex, 1);
        }
    }
    args![this, 0u32].to_vec()
}

fn prepare_normals_in_bounds_only_are_rebuilt(e: &mut Engine, stage: u32) -> Vec<u32> {
    terrain_engine(e);
    vector_doubles(e);
    let (this, data) = terrain(e);
    triangle_list(e, &[[0, 1, 17]]);
    e.register_double(NI_POINT3_UNITIZE_VECTORS, |_, _| Ret::default());
    for vertex in 0..0x121 {
        set_normal(e, data, 1, vertex, [9.0, 9.0, 9.0]);
        set_normal_flag(e, data, 1, vertex, 1);
    }

    let bounds = e.mem.alloc(16);
    for (i, value) in [2048i32, 2048, 2176, 0].iter().enumerate() {
        e.mem.set_i32(bounds + 4 * i as u32, *value);
    }
    if stage == 0 {
        return args![this, bounds].to_vec();
    }

    e.call(0x0053_df30, &args![this, bounds]);

    let (other, other_data) = terrain(e);
    e.set(other, TESObjectLAND::Data, 0);
    set_normal(e, other_data, 0, 0, [7.0, 7.0, 7.0]);
    args![other, 0u32].to_vec()
}

fn prepare_multibound_ref_is_added_to_every_overlapped_cell_but_its_own(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    install_cell_functions(e);
    install_float_helpers(e);
    let _ = install_maps(e);
    let _ = install_lists(e);
    e.register_double(0x7400_01f4, |_, a| ret(a[0] + 0x40));
    let w = world(e);
    let reference = fake_reference(e, [5000.0, 5000.0, 0.0], 0);
    e.register_double(IS_MULTIBOUND_REF, |_, _| ret(1));
    let extent = e.mem.alloc(12);
    e.register_double(REFERENCE_MULTIBOUND_HALF_EXTENT, move |_, _| ret(extent));
    e.register_double(MULTIBOUND_RADIUS, |_, _| ret_float(4096.0));

    e.register_double(MULTIBOUND_INTERSECTS_CELL, |_, a| ret((a[1] != 0) as u32));
    e.register_double(LIST_MAP_CONSTRUCT, |_, a| ret(a[0]));
    logged(e);
    args![w, reference].to_vec()
}

fn prepare_multibound_ref_ignores_references_that_are_not_multibound(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    install_lists(e);
    let w = world(e);
    e.register_double(IS_MULTIBOUND_REF, |_, _| ret(0));
    logged(e);
    if stage == 0 {
        return args![w, 0x1000u32].to_vec();
    }

    e.call(0x0058_78d0, &args![w, 0x1000u32]);
    args![w, 0u32].to_vec()
}

fn prepare_colour_at_a_position_blends_the_triangle(e: &mut Engine) -> Vec<u32> {
    terrain_engine(e);
    vector_doubles(e);
    color_doubles(e);
    let (this, data) = terrain(e);

    for vertex in 0..0x121u32 {
        let value = vertex as f32 / 400.0;
        set_vertex_color(e, data, 0, vertex, [value, 1.0 - value, 0.5 * value, 1.0]);
    }
    let out = e.mem.alloc(16);

    let mut seen = vec![];
    for (x, y) in [
        (158.0, 138.0),
        (138.0, 158.0),
        (10.0, 170.0),
        (100.0, 170.0),
    ] {
        let at = position(e, x, y);
        let info = coord_info(e);
        e.call(0x0053_b550, &args![this, info, at, 0u32]);
        let odd = e.get(info, CoordData::OddBlock) != 0;
        let second = e.get(info, CoordData::SecondTriangle) != 0;
        seen.push((odd, second));
        let colors = [
            CoordData::TriangleVertex2,
            CoordData::TriangleVertex0,
            CoordData::TriangleVertex1,
        ]
        .map(|field| {
            let vertex = e.get(info, field) as u32;
            let value = vertex as f32 / 400.0;
            [value, 1.0 - value, 0.5 * value, 1.0]
        });
        let _ = e.call(0x0053_f570, &args![this, at, out]);

        let _ = expected_blend(
            colors,
            (x % 128.0) / 128.0,
            (y % 128.0) / 128.0,
            odd,
            second,
        );
        let _ = terrain_floats(&e, out, 4);
        for _i in 0..4 {}
    }
    seen.sort();

    let outside = position(e, -1.0, 5.0);
    e.mem.set_f32(out, 77.0);
    args![this, outside, out].to_vec()
}

fn prepare_normals_are_recomputed_for_the_neighbours_and_restored(e: &mut Engine) -> Vec<u32> {
    terrain_engine(e);
    vector_doubles(e);
    let (this, data) = terrain(e);
    triangle_list(e, &[[0, 1, 17]]);

    e.set(data, LoadedLandData::iCellX, 5);
    e.set(data, LoadedLandData::iCellY, 7);
    e.set(this, TESObjectLAND::pParentCell, Ptr::new(0xce11));
    e.register_double(TERRAIN_CELL_GET_WORLD_SPACE, |_, _| terrain_ret(0x5a5a));
    e.set_global(DATA_HANDLER, 0x0900_0000u32);
    let (west, west_data) = terrain(e);
    e.set(west_data, LoadedLandData::iCellX, 4);
    e.set(west_data, LoadedLandData::iCellY, 7);
    for quadrant in 0..4 {
        for vertex in 0..0x121 {
            set_normal(e, west_data, quadrant, vertex, [1.0, 0.0, 0.0]);
        }
    }
    let west_addr = west.addr();
    e.register_double(TES_GET_CELL, |_, a| {
        terrain_ret(if (a[1], a[2]) == (4, 7) { 0xc000 } else { 0 })
    });
    e.register_double(CELL_GET_LAND, move |_, _| terrain_ret(west_addr));
    start_log(e);
    args![this].to_vec()
}

fn prepare_normals_pass_is_skipped_for_unloaded_lands_and_world_space_land_files(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    terrain_engine(e);
    vector_doubles(e);
    let (this, _data) = terrain(e);
    e.set(this, TESObjectLAND::Data, 0);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0053_db20, &args![this]);
    e.set(
        this,
        TESObjectLAND::Data,
        FLAG_LOADED | FLAG_FROM_WORLD_SPACE,
    );
    start_log(e);
    args![this].to_vec()
}

fn prepare_border_normals_round_to_signed_bytes(e: &mut Engine) -> Vec<u32> {
    terrain_engine(e);
    vector_doubles(e);
    let (this, _data) = terrain(e);
    e.set_global(DATA_HANDLER, 0x0900_0000u32);
    e.register_double(TES_GET_CELL, |_, _| terrain_ret(0));

    let list = e.mem.alloc(512 * 6);
    e.set_global(DEFAULT_TRIANGLE_LIST, list);
    for (i, component) in [0.6f32, 0.0, 0.8].iter().enumerate() {
        e.set_global(DEFAULT_NORMAL_WORDS + 4 * i as u32, *component);
    }
    args![this].to_vec()
}

fn prepare_compare_of_identical_world_spaces_says_they_are_the_same(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    compare_engine(e);
    let a = filled_world(e, 0);
    let b = filled_world(e, 0);
    if stage == 0 {
        return args![a, b].to_vec();
    }

    e.call(0x0058_5250, &args![a, b]);

    e.set(a, TESWorldSpace::pImpactSwap, Ptr::new(0x5151));
    e.set(b, TESWorldSpace::pImpactSwap, Ptr::new(0x5252));
    logged(e);
    args![a, b].to_vec()
}

fn prepare_compare_asks_the_components_the_impact_swaps_and_the_textures(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    compare_engine(e);
    let (a, b) = (filled_world(e, 0), filled_world(e, 0));
    stub(e, FORM_COMPARE_COMPONENTS, 1);
    if stage == 0 {
        return args![a, b].to_vec();
    }

    e.call(0x0058_5250, &args![a, b]);

    compare_engine(e);
    let (a, b) = (filled_world(e, 0), filled_world(e, 0));
    e.set(a, TESWorldSpace::pImpactSwap, Ptr::new(1));
    e.set(b, TESWorldSpace::pImpactSwap, Ptr::new(2));
    stub(e, IMPACT_SWAP_COMPARE, 1);
    if stage == 1 {
        return args![a, b].to_vec();
    }

    e.call(0x0058_5250, &args![a, b]);

    compare_engine(e);
    let (a, b) = (filled_world(e, 0), filled_world(e, 0));
    e.set(a, TESWorldSpace::pImpactSwap, Ptr::new(1));
    if stage == 2 {
        return args![a, b].to_vec();
    }

    e.call(0x0058_5250, &args![a, b]);
    if stage == 3 {
        return args![b, a].to_vec();
    }

    e.call(0x0058_5250, &args![b, a]);

    for (which, _expected_calls) in [(0xD4u32, 1), (0xE0, 2)] {
        compare_engine(e);
        let (a, b) = (filled_world(e, 0), filled_world(e, 0));
        let hit = a.addr() + which;
        e.register_double(TEXTURE_COMPARE, move |_, args| ret((args[0] == hit) as u32));
        logged(e);
        e.call(0x0058_5250, &args![a, b]);
    }

    compare_engine(e);
    let a = filled_world(e, 0);
    e.register_double(RT_DYNAMIC_CAST, |_, _| ret(0));
    args![a, 0x1234u32].to_vec()
}

fn prepare_compare_does_not_equate_nan_heights(e: &mut Engine) -> Vec<u32> {
    compare_engine(e);
    let (a, b) = (filled_world(e, 0), filled_world(e, 0));
    e.set(a, TESWorldSpace::fDefaultLandHeight, f32::NAN);
    e.set(b, TESWorldSpace::fDefaultLandHeight, f32::NAN);
    args![a, b].to_vec()
}

fn prepare_grass_stops_without_a_cell_or_a_region_list(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (w, _, _) = grass_engine(e);
    let out = e.mem.alloc(0x100);
    e.mem.set_u32(out, 0x1234);
    e.register_double(DATA_HANDLER_CELL_FROM_COORD, |_, _| ret(0));
    logged(e);
    if stage == 0 {
        return args![w, 0.0f32, 0.0f32, 8192.0f32, 8192.0f32, out, 1u32].to_vec();
    }

    e.call(
        0x0058_6990,
        &args![w, 0.0f32, 0.0f32, 8192.0f32, 8192.0f32, out, 1u32],
    );

    let (w, _, _) = grass_engine(e);
    let out = e.mem.alloc(0x100);
    e.mem.set_u32(out, 0x1234);
    e.register_double(CELL_GET_REGION_LIST, |_, _| ret(0));
    logged(e);
    args![w, 0.0f32, 0.0f32, 8192.0f32, 8192.0f32, out, 1u32].to_vec()
}

fn prepare_grass_asks_the_cell_in_the_middle_of_the_area(e: &mut Engine) -> Vec<u32> {
    let (w, _handler, _) = grass_engine(e);
    let out = e.mem.alloc(0x100);
    e.register_double(DATA_HANDLER_CELL_FROM_COORD, |_, _| ret(0));
    logged(e);
    args![w, 100.0f32, 200.0f32, 300.0f32, 600.0f32, out, 1u32].to_vec()
}

fn prepare_grass_with_no_wanted_entry_leaves_the_output_alone(e: &mut Engine) -> Vec<u32> {
    let (w, _, holder) = grass_engine(e);
    let out = e.mem.alloc(0x100);
    e.mem.set_u32(out, 0x1234);

    let form = grass_form(e, 1, 10, [0.0; 4], [0; 3]);
    let entry = grass_entry(e, form, 1, 0.0);
    set_grass_entries(e, holder, &[entry]);
    args![w, 0.0f32, 0.0f32, 8192.0f32, 8192.0f32, out, 1u32].to_vec()
}

fn prepare_grass_fills_the_entries_and_the_weights_of_the_sample_points(
    e: &mut Engine,
) -> Vec<u32> {
    let (w, _, holder) = grass_engine(e);
    let form_a = grass_form(e, 0xAAAA, 50, [1.0, 2.0, 3.0, 4.0], [7, 8, 9]);
    let form_b = grass_form(e, 0xBBBB, 25, [5.0, 6.0, 7.0, 8.0], [1, 2, 3]);
    let form_off = grass_form(e, 0xCCCC, 0, [0.0; 4], [0; 3]);
    let form_c = grass_form(e, 0xDDDD, 10, [0.0; 4], [0; 3]);
    let entries = [
        grass_entry(e, form_b, 0, 0.25),
        grass_entry(e, form_a, 1, 0.5),
        grass_entry(e, form_off, 1, 0.5),
        grass_entry(e, form_c, 1, 0.0),
        grass_entry(e, 0, 1, 0.5),
    ];
    set_grass_entries(e, holder, &entries);
    let out = e.mem.alloc(0x44 * 3);

    let stale = e.mem.alloc(8);
    e.mem.set_u32(out + 0x44 * 2, stale);
    e.mem.write(out + 0x44 * 2 + 0x20, &[0xff; 0x24]);
    args![w, 0.0f32, 0.0f32, 8192.0f32, 8192.0f32, out, 3u32].to_vec()
}

fn prepare_grass_weights_use_the_nine_points_of_the_area(e: &mut Engine) -> Vec<u32> {
    let (w, _, holder) = grass_engine(e);
    let form = grass_form(e, 1, 100, [0.0; 4], [0; 3]);
    let entry = grass_entry(e, form, 1, 0.0625);
    set_grass_entries(e, holder, &[entry]);
    let out = e.mem.alloc(0x44);
    args![w, 100.0f32, 10.0f32, 300.0f32, 90.0f32, out, 1u32].to_vec()
}

fn prepare_mergeable_layers_are_combined_and_the_opacities_normalized(e: &mut Engine) -> Vec<u32> {
    terrain_engine(e);
    merge_doubles(e);
    let (this, data) = percent_land(e);

    set_default_texture(e, data, 0, 0x1000);
    set_layers(e, data, 0, &[0x2000, 0x2010, 0, 0, 0, 0]);
    set_opacities(e, data, 0, 1, &[0.25, 0.25]);
    set_opacities(e, data, 0, 2, &[0.75, 0.75]);

    set_default_texture(e, data, 1, 0x1100);
    set_layers(e, data, 1, &[0x1200, 0, 0, 0, 0, 0]);
    set_opacities(e, data, 1, 1, &[0.5]);
    start_log(e);
    args![this].to_vec()
}

fn prepare_opacities_move_up_through_the_x87_stack(e: &mut Engine) -> Vec<u32> {
    terrain_engine(e);
    merge_doubles(e);
    let (this, data) = percent_land(e);

    set_default_texture(e, data, 0, 0x1000);
    set_layers(e, data, 0, &[0x2000, 0, 0, 0, 0, 0]);
    let row = opacity_row(&e, data, 0, 5);
    e.mem.set_u32(row, 0x7f80_0001);
    args![this].to_vec()
}

fn prepare_init_item_resolves_each_form_reference_and_hands_it_to_its_setter(
    e: &mut Engine,
) -> Vec<u32> {
    let forms: Vec<(u32, u32)> = (1..=7)
        .map(|i| (0x0100_0000 | i, 0xf0f0_0000 + i))
        .collect();
    let w = init_engine(e, forms);

    e.set(w, TESWorldSpace::pClimate, Ptr::new(1));
    e.set(w, TESWorldSpace::pImageSpace, Ptr::new(2));
    e.set(w, TESWorldSpace::pEncounterZone, Ptr::new(3));
    e.set(w, TESWorldSpace::pWorldWater, Ptr::new(4));
    e.set(w, TESWorldSpace::pLODWater, Ptr::new(5));
    e.set(w, TESWorldSpace::pMusicType, Ptr::new(6));
    e.set(w, TESWorldSpace::pParentWorld, Ptr::new(7));
    e.set(w, TESWorldSpace::pImpactSwap, Ptr::new(0x5151));
    logged(e);
    args![w].to_vec()
}

fn prepare_init_item_with_form_flag_8_set_only_initializes_the_cells(e: &mut Engine) -> Vec<u32> {
    let w = init_engine(e, vec![]);
    stub(e, FORM_FLAG_8, 1);
    e.set(w, TESWorldSpace::pClimate, Ptr::new(1));
    e.set(w, TESWorldSpace::pImpactSwap, Ptr::new(0x5151));

    const INIT: u32 = 0x0054_f000;
    let cells: Vec<u32> = (0..3)
        .map(|_| {
            let cell = e.mem.alloc(0x20);
            give_vtable(e, cell, &[(0x88, INIT)]);
            cell
        })
        .collect();
    noop(e, INIT);
    install_cell_map(e, vec![cells[0], 0, cells[1]]);
    e.set(w, TESWorldSpace::pPersistentCell, Ptr::new(cells[2]));
    logged(e);
    args![w].to_vec()
}

fn prepare_copy_takes_every_value_of_the_source_world_space(e: &mut Engine) -> Vec<u32> {
    copy_engine(e);
    let this = filled_world(e, 0);
    let source = filled_world(e, 0x10);
    for addr in [
        FORM_COPY_COMPONENTS,
        SET_WATER,
        SET_LOD_WATER,
        SET_MUSIC_TYPE,
        TEXTURE_COPY,
        MAP_REMOVE_ALL,
        MAP_SET_AT,
    ] {
        noop(e, addr);
    }

    install_cell_map(e, vec![0xc1, 0xc2]);
    let source_map = e.mem.alloc(0x10);
    let own_map = e.mem.alloc(0x10);
    e.set(source, TESWorldSpace::pCellMap, Ptr::new(source_map));
    e.set(this, TESWorldSpace::pCellMap, Ptr::new(own_map));
    logged(e);
    args![this, source].to_vec()
}

fn prepare_copy_of_something_that_is_not_a_world_space_does_nothing(e: &mut Engine) -> Vec<u32> {
    copy_engine(e);
    let this = filled_world(e, 0);
    e.register_double(RT_DYNAMIC_CAST, |_, _| ret(0));
    logged(e);
    args![this, 0x1234u32].to_vec()
}

fn prepare_save_writes_every_chunk_of_a_world_space_with_its_own_values(
    e: &mut Engine,
) -> Vec<u32> {
    save_engine(e);
    let w = world(e);
    let zone = form_with_id(e, 0x11);
    let parent = form_with_id(e, 0x12);
    let climate = form_with_id(e, 0x13);
    let water = form_with_id(e, 0x14);
    let lod_water = form_with_id(e, 0x15);
    let image_space = form_with_id(e, 0x16);
    let music = form_with_id(e, 0x17);
    e.set(w, TESWorldSpace::pEncounterZone, zone);
    e.set(w, TESWorldSpace::pParentWorld, parent);
    e.set(w, TESWorldSpace::sParentUseFlags, 0);
    e.set(w, TESWorldSpace::pClimate, climate);
    e.set(w, TESWorldSpace::pWorldWater, water);
    e.set(w, TESWorldSpace::pLODWater, lod_water);
    e.set(w, TESWorldSpace::pMusicType, music);
    e.set(w, TESWorldSpace::cFlags, 0x21);
    e.set(w, TESWorldSpace::fDefaultLandHeight, -2000.0);
    e.set(w, TESWorldSpace::fDefaultWaterHeight, 3.5);
    stub(e, GET_IMAGE_SPACE_RAW, image_space.addr());
    let swap = 0x5151;
    e.set(w, TESWorldSpace::pImpactSwap, Ptr::new(swap));
    logged(e);
    args![w].to_vec()
}

fn prepare_save_leaves_out_the_values_a_child_takes_from_its_parent(e: &mut Engine) -> Vec<u32> {
    save_engine(e);
    let w = world(e);
    let climate = form_with_id(e, 0x13);
    e.set(w, TESWorldSpace::pClimate, climate);
    e.set(w, TESWorldSpace::sParentUseFlags, 0x3f);
    stub(e, GET_IMAGE_SPACE_RAW, 0);
    logged(e);
    args![w].to_vec()
}

fn prepare_save_skips_unset_references_even_when_the_world_has_its_own_values(
    e: &mut Engine,
) -> Vec<u32> {
    save_engine(e);
    let w = world(e);
    e.set(w, TESWorldSpace::sParentUseFlags, 0);

    set_word(e, DEFAULT_WATER, 0);
    stub(e, GET_IMAGE_SPACE_RAW, 0);
    logged(e);
    args![w].to_vec()
}

fn prepare_save_swaps_the_blocks_around_the_write_when_saving_big_endian(
    e: &mut Engine,
) -> Vec<u32> {
    save_engine(e);
    let w = world(e);
    e.set(w, TESWorldSpace::sParentUseFlags, 0);
    set_word(e, DEFAULT_WATER, 0);
    stub(e, GET_IMAGE_SPACE_RAW, 0);
    stub(e, SAVING_SWAPPED, 1);
    logged(e);
    args![w].to_vec()
}

fn prepare_border_builder_does_nothing_without_vertex_arrays_or_a_node(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    terrain_engine(e);
    vector_doubles(e);
    border_doubles(e);
    let bare = land(e);
    start_log(e);
    if stage == 0 {
        return args![bare, 1u32].to_vec();
    }

    e.call(0x0053_fa40, &args![bare, 1u32]);

    let (this, _data) = terrain(e);
    e.register_double(CELL_GET_3D, |_, _| terrain_ret(0));
    start_log(e);
    args![this, 1u32].to_vec()
}

fn prepare_border_builder_detaches_the_old_lines(e: &mut Engine) -> Vec<u32> {
    terrain_engine(e);
    vector_doubles(e);
    let (_node, _node_calls) = border_doubles(e);
    let (this, data) = terrain(e);
    let slot = data.addr() + LoadedLandData::spBorder.off;
    e.mem.set_u32(slot, 0x9000);
    args![this, 0u32].to_vec()
}

fn prepare_border_builder_makes_the_lines_around_the_cell(e: &mut Engine) -> Vec<u32> {
    terrain_engine(e);
    vector_doubles(e);
    fourth_session_data(e);
    let (_node, _node_calls) = border_doubles(e);
    let (this, data) = terrain(e);
    let _ = data.addr() + LoadedLandData::spBorder.off;
    start_log(e);
    args![this, 1u32].to_vec()
}

fn prepare_blending_without_a_terrain_manager_or_meshes_does_nothing(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    terrain_engine(e);
    let (this, _blending) = blending_setup(e);
    e.register_double(WORLD_SPACE_GET_TERRAIN_MANAGER, |_, _| terrain_ret(0));
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0054_00e0, &args![this]);

    e.register_double(TES_GET_WORLD_SPACE, |_, _| terrain_ret(0));
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x0054_00e0, &args![this]);

    e.register_double(TES_GET_WORLD_SPACE, |_, _| terrain_ret(0x6000));
    e.register_double(WORLD_SPACE_GET_TERRAIN_MANAGER, |_, _| terrain_ret(0x7000));
    let data = loaded_data(&e, this);
    e.set(data, LoadedLandData::ppMesh, Ptr::NULL);
    args![this].to_vec()
}

fn prepare_blending_skips_properties_of_other_types_and_with_both_textures(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    terrain_engine(e);
    let (this, blending) = blending_setup(e);
    blending.property_type.set(7);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0054_00e0, &args![this]);

    blending.property_type.set(13);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x0054_00e0, &args![this]);

    blending.property_type.set(8);
    for property in &blending.properties {
        for table_offset in [0xacu32, 0xb0] {
            let table = e.mem.u32(property + table_offset);
            e.mem.set_u32(table + 36, 0x1111);
        }
    }
    if stage == 2 {
        return args![this].to_vec();
    }

    e.call(0x0054_00e0, &args![this]);

    let table = e.mem.u32(blending.properties[2] + 0xb0);
    e.mem.set_u32(table + 36, 0);
    blending.property_type.set(12);
    args![this].to_vec()
}

fn prepare_blending_stores_the_fractions_of_the_cell_in_the_terrain_object(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    terrain_engine(e);
    let (this, blending) = blending_setup(e);
    let object = e.mem.alloc(8);
    let target = e.mem.alloc(8);
    e.mem.set_u32(object, target);
    blending.object.set(object);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0054_00e0, &args![this]);

    let expected = [
        (0.5f32, 0.75f32),
        (0.625, 0.75),
        (0.5, 0.875),
        (0.625, 0.875),
    ];
    for (_property, (_x, _y)) in blending.properties.iter().zip(expected) {}

    blending.shorts.set((-10, 10));
    args![this].to_vec()
}

fn prepare_coord_data_needs_loaded_arrays_and_a_position_in_the_cell(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    terrain_engine(e);
    vector_doubles(e);
    let inside = position(e, 100.0, 100.0);
    let info = coord_info(e);

    let bare = land(e);
    if stage == 0 {
        return args![bare, info, inside, 0u32].to_vec();
    }

    e.call(0x0053_b550, &args![bare, info, inside, 0u32]);

    let (this, data) = terrain(e);
    let _ = e.get(data, LoadedLandData::ppVertices);
    e.set(data, LoadedLandData::ppVertices, Ptr::NULL);
    args![this, info, inside, 0u32].to_vec()
}

fn prepare_coord_data_of_a_position_between_vertices(e: &mut Engine) -> Vec<u32> {
    terrain_engine(e);
    vector_doubles(e);
    let (this, _data) = terrain(e);
    let at = position(e, 300.0, 200.0);
    let info = coord_info(e);
    args![this, info, at, 0u32].to_vec()
}

fn prepare_coord_data_picks_the_nearest_of_the_triangle(e: &mut Engine) -> Vec<u32> {
    terrain_engine(e);
    vector_doubles(e);
    let (this, data) = terrain(e);

    let vertices = e.get(data, LoadedLandData::ppVertices);
    let at = element(&e, vertices, 0) + 12 * 36;
    put_v3(e, at, [0.0, 0.0, 0.0]);
    let at = position(e, 300.0, 200.0);
    let info = coord_info(e);
    args![this, info, at, 0u32].to_vec()
}

fn prepare_coord_data_of_a_position_on_the_grid(e: &mut Engine) -> Vec<u32> {
    terrain_engine(e);
    vector_doubles(e);
    let (this, _data) = terrain(e);
    let at = position(e, 256.0, 128.0);
    let info = coord_info(e);
    args![this, info, at, 0u32].to_vec()
}

fn prepare_coord_data_of_an_even_block(e: &mut Engine, stage: u32) -> Vec<u32> {
    terrain_engine(e);
    vector_doubles(e);
    let (this, _data) = terrain(e);

    let at = position(e, 158.0, 138.0);
    let info = coord_info(e);
    if stage == 0 {
        return args![this, info, at, 0u32].to_vec();
    }

    e.call(0x0053_b550, &args![this, info, at, 0u32]);

    let at = position(e, 138.0, 158.0);
    if stage == 1 {
        return args![this, info, at, 0u32].to_vec();
    }

    e.call(0x0053_b550, &args![this, info, at, 0u32]);

    let at = position(e, 10.0, 170.0);
    if stage == 2 {
        return args![this, info, at, 0u32].to_vec();
    }

    e.call(0x0053_b550, &args![this, info, at, 0u32]);

    let at = position(e, 100.0, 170.0);
    args![this, info, at, 0u32].to_vec()
}

fn prepare_coord_data_can_look_up_the_vertex_position_again(e: &mut Engine) -> Vec<u32> {
    terrain_engine(e);
    vector_doubles(e);
    let (this, _data) = terrain(e);
    let at = position(e, 256.0, 128.0);
    let info = coord_info(e);
    args![this, info, at, 1u32].to_vec()
}

#[test]
fn terrain_build_secondary_markers() {
    Diff::new(entry!(
        0x0058_83c0,
        world_terrain::build_secondary_markers(Ptr<TESWorldSpace>, u8) -> Ptr
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[0x0058_83c0])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_second_marker_list_builder_uses_the_other_filler(e, 0),
        1 => prepare_the_second_marker_list_builder_uses_the_other_filler(e, 1),
        2 => prepare_the_second_marker_list_builder_uses_the_other_filler(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_build_map_marker_list() {
    Diff::new(entry!(
        0x0058_82a0,
        world_terrain::build_map_marker_list(Ptr<TESWorldSpace>, u8) -> Ptr
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[0x0058_82a0])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => {
            prepare_the_map_marker_list_gathers_the_world_space_and_those_that_use_its_values(e, 0)
        }
        1 => {
            prepare_the_map_marker_list_gathers_the_world_space_and_those_that_use_its_values(e, 1)
        }
        2 => {
            prepare_the_map_marker_list_gathers_the_world_space_and_those_that_use_its_values(e, 2)
        }
        3 => {
            prepare_the_map_marker_list_gathers_the_world_space_and_those_that_use_its_values(e, 3)
        }
        4 => {
            prepare_the_map_marker_list_gathers_the_world_space_and_those_that_use_its_values(e, 4)
        }
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_split_cell_key() {
    Diff::new(entry!(
        0x0058_7520,
        world_terrain::split_cell_key(u32, Ptr, Ptr)
    ))
    .goes_by_address(TERRAIN_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_cell_key_splits_into_the_coordinates(e))
    .run()
    .assert_same();
}

#[test]
fn terrain_get_cell_from_key() {
    Diff::new(entry!(
        0x0058_7630,
        world_terrain::get_cell_from_key(Ptr<TESWorldSpace>, u32) -> Ptr
    ))
    .goes_by_address(TERRAIN_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_cell_from_key_reads_the_cell_map(e, 0),
        1 => prepare_cell_from_key_reads_the_cell_map(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_mesh_at_position() {
    Diff::new(entry!(
        0x0053_f0e0,
        world_terrain::mesh_at_position(Ptr<TESObjectLAND>, Ptr) -> Ptr
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[0x0053_a510, 0x0053_b550])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_mesh_of_a_position_is_the_first_geometry_of_its_quadrant_node(e, 0),
        1 => prepare_mesh_of_a_position_is_the_first_geometry_of_its_quadrant_node(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_find_file_offsets() {
    Diff::new(entry!(
        0x0058_8a90,
        world_terrain::find_file_offsets(Ptr<TESWorldSpace>, Ptr) -> Ptr
    ))
    .goes_by_address(TERRAIN_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_offset_data_is_looked_up_under_the_first_file_of_the_chain(e, 0),
        1 => prepare_offset_data_is_looked_up_under_the_first_file_of_the_chain(e, 1),
        2 => prepare_offset_data_is_looked_up_under_the_first_file_of_the_chain(e, 2),
        3 => prepare_offset_data_is_looked_up_under_the_first_file_of_the_chain(e, 3),
        4 => prepare_offset_data_is_looked_up_under_the_first_file_of_the_chain(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_overlapping_multibounds() {
    Diff::new(entry!(
        0x0058_7870,
        world_terrain::overlapping_multibounds(Ptr<TESWorldSpace>, Ptr) -> Ptr
    ))
    .goes_by_address(TERRAIN_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_overlapped_multibound_list_of_a_cell(e, 0),
        1 => prepare_overlapped_multibound_list_of_a_cell(e, 1),
        2 => prepare_overlapped_multibound_list_of_a_cell(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_total_layer_opacity() {
    Diff::new(entry!(
        0x0053_ae30,
        world_terrain::total_layer_opacity(Ptr<TESObjectLAND>, u8, u16) -> f32
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[0x0053_a700, 0x0053_a830])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_layer_total_sums_the_opacity_of_a_textured_layer(e, 0),
        1 => prepare_layer_total_sums_the_opacity_of_a_textured_layer(e, 1),
        2 => prepare_layer_total_sums_the_opacity_of_a_textured_layer(e, 2),
        3 => prepare_layer_total_sums_the_opacity_of_a_textured_layer(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_inherited_climate() {
    Diff::new(entry!(
        0x0058_5fe0,
        world_terrain::inherited_climate(Ptr<TESWorldSpace>) -> Ptr
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[0x0058_5fe0])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_inherited_getters_follow_the_parent_that_owns_the_value(e, 0),
        1 => prepare_inherited_getters_follow_the_parent_that_owns_the_value(e, 1),
        2 => prepare_a_world_without_a_parent_reads_its_own_values(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_get_land_height() {
    Diff::new(entry!(
        0x0053_f180,
        world_terrain::get_land_height(Ptr<TESObjectLAND>, Ptr, Ptr) -> bool
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[0x0053_a510, 0x0053_b550, 0x0053_f1e0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_land_height_is_the_plane_of_the_triangle(e, 0),
        1 => prepare_land_height_is_the_plane_of_the_triangle(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_load_partial() {
    Diff::new(entry!(
        0x0058_3360,
        world_terrain::load_partial(Ptr<TESWorldSpace>, Ptr) -> bool
    ))
    .goes_by_address(TERRAIN_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_load_partial_widens_the_corners_and_records_them_for_a_master(e),
        1 => prepare_load_partial_keeps_a_wider_world_and_ignores_the_offset_data_of_a_plugin(e),
        2 => prepare_load_partial_swaps_the_corners_of_a_big_endian_file(e),
        3 => prepare_load_partial_of_an_empty_record_does_nothing(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_layer_opacity() {
    Diff::new(entry!(
        0x0053_a830,
        world_terrain::layer_opacity(Ptr<TESObjectLAND>, u8, u16, u16) -> f32
    ))
    .goes_by_address(TERRAIN_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_opacity_getters(e, 0),
        1 => prepare_opacity_getters(e, 1),
        2 => prepare_opacity_getters(e, 2),
        3 => prepare_opacity_getters(e, 3),
        4 => prepare_opacity_getters(e, 6),
        5 => {
            terrain_engine(e);
            let (land, data) = percent_land(e);
            const SIGNALING_NAN: u32 = 0x7f80_1234;
            let row = opacity_row(e, data, 2, 7);
            e.mem.set_u32(row, SIGNALING_NAN);
            args![land, 2u32, 7u32, 0u32].to_vec()
        }
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_get_world_map_data() {
    Diff::new(entry!(
        0x0058_6400,
        world_terrain::get_world_map_data(Ptr<TESWorldSpace>) -> Ptr
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[0x0058_6400])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_world_map_data_comes_from_the_ancestor_that_owns_it(e, 0),
        1 => prepare_world_map_data_comes_from_the_ancestor_that_owns_it(e, 1),
        2 => prepare_world_map_data_comes_from_the_ancestor_that_owns_it(e, 2),
        3 => prepare_world_map_data_comes_from_the_ancestor_that_owns_it(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_inherited_image_space() {
    Diff::new(entry!(
        0x0058_6020,
        world_terrain::inherited_image_space(Ptr<TESWorldSpace>) -> Ptr
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[0x0058_6020])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_inherited_getters_follow_the_parent_that_owns_the_value(e, 2),
        1 => prepare_inherited_getters_follow_the_parent_that_owns_the_value(e, 3),
        2 => prepare_inherited_getters_follow_the_parent_that_owns_the_value(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_cell_grid_index() {
    Diff::new(entry!(
        0x0058_4530,
        world_terrain::cell_grid_index(Ptr<TESWorldSpace>, Ptr, i32, i32) -> i32
    ))
    .goes_by_address(TERRAIN_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_grid_index_case_0(e),
        1 => prepare_grid_index_case_1(e),
        2 => prepare_grid_index_case_2(e),
        3 => prepare_grid_index_case_3(e),
        4 => prepare_grid_index_case_4(e),
        5 => prepare_grid_index_case_5(e),
        6 => prepare_grid_index_case_6(e),
        7 => prepare_grid_index_case_7(e),
        8 => prepare_grid_index_case_8(e),
        9 => prepare_grid_index_unknown_file(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_lookup_grass_record() {
    Diff::new(entry!(
        0x0053_ca80,
        world_terrain::lookup_grass_record(Ptr<TESObjectLAND>, i32, i32) -> u32
    ))
    .goes_by_address(TERRAIN_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_grass_helpers(e, 0),
        1 => prepare_grass_helpers(e, 1),
        2 => prepare_grass_helpers(e, 2),
        3 => prepare_grass_helpers(e, 3),
        4 => prepare_grass_helpers(e, 4),
        5 => prepare_grass_helpers(e, 5),
        6 => prepare_grass_helpers(e, 6),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_default_opacity() {
    Diff::new(entry!(
        0x0053_a7a0,
        world_terrain::default_opacity(Ptr<TESObjectLAND>, u8, u16) -> f32
    ))
    .goes_by_address(TERRAIN_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_opacity_getters(e, 4),
        1 => prepare_opacity_getters(e, 5),
        2 => prepare_opacity_getters(e, 7),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_inherited_distant_water() {
    Diff::new(entry!(
        0x0058_60c0,
        world_terrain::inherited_distant_water(Ptr<TESWorldSpace>) -> Ptr
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[0x0058_60c0])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_inherited_getters_follow_the_parent_that_owns_the_value(e, 8),
        1 => prepare_inherited_getters_follow_the_parent_that_owns_the_value(e, 9),
        2 => prepare_inherited_getters_follow_the_parent_that_owns_the_value(e, 10),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_release_cell() {
    Diff::new(entry!(
        0x0058_7760,
        world_terrain::release_cell(Ptr<TESWorldSpace>, Ptr)
    ))
    .goes_by_address(TERRAIN_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_release_cell_removes_only_the_stored_cell(e, 0),
        1 => prepare_release_cell_removes_only_the_stored_cell(e, 1),
        2 => prepare_release_cell_removes_only_the_stored_cell(e, 2),
        3 => prepare_release_cell_removes_only_the_stored_cell(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_inherited_water() {
    Diff::new(entry!(
        0x0058_6070,
        world_terrain::inherited_water(Ptr<TESWorldSpace>) -> Ptr
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[0x0058_6070])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_inherited_getters_follow_the_parent_that_owns_the_value(e, 5),
        1 => prepare_inherited_getters_follow_the_parent_that_owns_the_value(e, 6),
        2 => prepare_inherited_getters_follow_the_parent_that_owns_the_value(e, 7),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_texture_at_position() {
    Diff::new(entry!(
        0x0053_a5e0,
        world_terrain::texture_at_position(Ptr<TESObjectLAND>, Ptr) -> u32
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[
        0x0053_a510,
        0x0053_a5a0,
        0x0053_a630,
        0x0053_a700,
        0x0053_a830,
        0x0053_b550,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_texture_at_a_position(e, 0),
        1 => prepare_texture_at_a_position(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_clear_offset_map() {
    Diff::new(entry!(
        0x0058_8c80,
        world_terrain::clear_offset_map(Ptr<TESWorldSpace>)
    ))
    .goes_by_address(TERRAIN_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_clearing_the_offset_data_map_frees_every_table_and_record(e),
        1 => prepare_clearing_an_empty_offset_data_map_only_removes_all(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_delete_world_cells() {
    Diff::new(entry!(
        0x0058_77e0,
        world_terrain::delete_world_cells(Ptr<TESWorldSpace>)
    ))
    .goes_by_address(TERRAIN_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_deleting_all_cells_calls_every_destructor_and_empties_the_map(e, 0),
        1 => prepare_deleting_all_cells_calls_every_destructor_and_empties_the_map(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_dominant_texture() {
    Diff::new(entry!(
        0x0053_a630,
        world_terrain::dominant_texture(Ptr<TESObjectLAND>, u8, u16) -> u32
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[0x0053_a5a0, 0x0053_a700, 0x0053_a830])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_dominant_texture_follows_the_highest_opacity(e, 0),
        1 => prepare_dominant_texture_follows_the_highest_opacity(e, 1),
        2 => prepare_dominant_texture_follows_the_highest_opacity(e, 2),
        3 => prepare_dominant_texture_follows_the_highest_opacity(e, 3),
        4 => prepare_dominant_texture_follows_the_highest_opacity(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_is_fixed_ref() {
    Diff::new(entry!(0x0058_7c80, world_terrain::is_fixed_ref(Ptr) -> bool))
        .goes_by_address(TERRAIN_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_fixed_ref_depends_on_the_type_of_the_base_form(e, 0),
            1 => prepare_fixed_ref_depends_on_the_type_of_the_base_form(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn terrain_get_cell_from_cell_coord() {
    Diff::new(entry!(
        0x0058_75a0,
        world_terrain::get_cell_from_cell_coord(Ptr<TESWorldSpace>, i32, i32) -> Ptr
    ))
    .goes_by_address(TERRAIN_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_cell_from_cell_coord_finds_cells_in_range(e, 0),
        1 => prepare_cell_from_cell_coord_finds_cells_in_range(e, 1),
        2 => prepare_cell_from_cell_coord_finds_cells_in_range(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_set_layer_opacity() {
    Diff::new(entry!(
        0x0053_a8a0,
        world_terrain::set_layer_opacity(Ptr<TESObjectLAND>, u8, u16, u16, f32)
    ))
    .goes_by_address(TERRAIN_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_opacity_setter_stores_positive_values_and_clears_the_rest(e, 0),
        1 => prepare_opacity_setter_stores_positive_values_and_clears_the_rest(e, 1),
        2 => prepare_opacity_setter_stores_positive_values_and_clears_the_rest(e, 2),
        3 => prepare_opacity_setter_stores_positive_values_and_clears_the_rest(e, 3),
        4 => prepare_opacity_setter_stores_positive_values_and_clears_the_rest(e, 4),
        5 => prepare_opacity_setter_stores_positive_values_and_clears_the_rest(e, 5),
        6 => prepare_opacity_setter_stores_positive_values_and_clears_the_rest(e, 6),
        7 => prepare_opacity_setter_stores_positive_values_and_clears_the_rest(e, 7),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_cell_by_editor_id() {
    Diff::new(entry!(
        0x0058_8560,
        world_terrain::cell_by_editor_id(Ptr<TESWorldSpace>, Ptr) -> Ptr
    ))
    .goes_by_address(TERRAIN_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_a_cell_is_found_by_editor_id(e, 0),
        1 => prepare_a_cell_is_found_by_editor_id(e, 1),
        2 => prepare_a_cell_is_found_by_editor_id(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_resize_byte_array() {
    Diff::new(entry!(
        0x0054_0860,
        world_terrain::resize_byte_array(Ptr, u32, i32)
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[0x0054_0bc0])
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_byte_array_resize_runs_the_range_functions(e))
    .run()
    .assert_same();
}

#[test]
fn terrain_adjust_cell_offsets() {
    Diff::new(entry!(
        0x0058_57b0,
        world_terrain::adjust_cell_offsets(Ptr<TESWorldSpace>, Ptr, u32)
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[0x0058_4530])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_adjusting_the_offsets_moves_the_cells_that_have_one(e, 0),
        1 => prepare_adjusting_the_offsets_moves_the_cells_that_have_one(e, 1),
        2 => prepare_adjusting_the_offsets_moves_the_cells_that_have_one(e, 2),
        3 => prepare_adjusting_the_offsets_moves_the_cells_that_have_one(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_contains_world_point() {
    Diff::new(entry!(
        0x0053_da60,
        world_terrain::contains_world_point(Ptr<TESObjectLAND>, Ptr, Ptr) -> bool
    ))
    .goes_by_address(TERRAIN_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_bounds_test_adds_the_cell_centre(e))
    .run()
    .assert_same();
}

#[test]
fn terrain_clear_persistent_references() {
    Diff::new(entry!(
        0x0058_7f40,
        world_terrain::clear_persistent_references(Ptr<TESWorldSpace>)
    ))
    .goes_by_address(TERRAIN_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_clearing_the_persistent_data_empties_the_lists_and_the_map(e))
    .run()
    .assert_same();
}

#[test]
fn terrain_delete_multibound_data() {
    Diff::new(entry!(
        0x0058_7bb0,
        world_terrain::delete_multibound_data(Ptr<TESWorldSpace>)
    ))
    .goes_by_address(TERRAIN_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_multibound_data_is_deleted_with_its_lists(e, 0),
        1 => prepare_multibound_data_is_deleted_with_its_lists(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_save_before_group() {
    Diff::new(entry!(
        0x0058_4d40,
        world_terrain::save_before_group(Ptr<TESWorldSpace>, Ptr) -> bool
    ))
    .goes_by_address(TERRAIN_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_saves_before_a_group_header_depends_on_the_group_type(e, 0),
        1 => prepare_saves_before_a_group_header_depends_on_the_group_type(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_remove_texture_layer() {
    Diff::new(entry!(
        0x0053_abb0,
        world_terrain::remove_texture_layer(Ptr<TESObjectLAND>, u8, u16)
    ))
    .goes_by_address(TERRAIN_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_removing_a_layer_moves_the_others_down(e, 0),
        1 => prepare_removing_a_layer_moves_the_others_down(e, 1),
        2 => prepare_removing_a_layer_moves_the_others_down(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_quadrant_extents() {
    Diff::new(entry!(
        0x0053_f390,
        world_terrain::quadrant_extents(Ptr<TESObjectLAND>, Ptr, i32) -> Ptr
    ))
    .goes_by_address(TERRAIN_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_quadrant_extents_are_the_lowest_and_highest_vertex(e, 0),
        1 => prepare_quadrant_extents_are_the_lowest_and_highest_vertex(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_build_quadrant_materials() {
    Diff::new(entry!(
        0x0053_9960,
        world_terrain::build_quadrant_materials(Ptr<TESObjectLAND>) -> bool
    ))
    .goes_by_address(TERRAIN_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_materials_are_built_for_every_quadrant(e),
        1 => prepare_materials_keep_the_colors_of_a_land_with_vertex_colors(e),
        2 => prepare_materials_need_loaded_meshes(e, 0),
        3 => prepare_materials_need_loaded_meshes(e, 1),
        4 => prepare_materials_need_loaded_meshes(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_add_to_persistent_ref_data() {
    Diff::new(entry!(
        0x0058_7d10,
        world_terrain::add_to_persistent_ref_data(Ptr<TESWorldSpace>, Ptr)
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[0x0058_7440, 0x0058_7c80])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_a_mobile_persistent_ref_goes_in_the_mobile_list(e),
        1 => prepare_a_fixed_persistent_ref_goes_in_the_list_of_its_cell(e, 0),
        2 => prepare_a_fixed_persistent_ref_goes_in_the_list_of_its_cell(e, 1),
        3 => prepare_persistent_refs_with_form_flag_0x4000_are_left_out(e, 0),
        4 => prepare_persistent_refs_with_form_flag_0x4000_are_left_out(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_ni_point3_unit_cross() {
    Diff::new(entry!(0x0053_d1a0, world_terrain::ni_point3_unit_cross(Ptr, Ptr, Ptr) -> Ptr))
        .goes_by_address(TERRAIN_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_unit_cross_product(e, 0),
            1 => prepare_unit_cross_product(e, 1),
            2 => prepare_unit_cross_product(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn terrain_remove_from_persistent_ref_data() {
    Diff::new(entry!(
        0x0058_7e40,
        world_terrain::remove_from_persistent_ref_data(Ptr<TESWorldSpace>, Ptr)
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[0x0058_7440, 0x0058_7c80])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_persistent_refs_with_form_flag_0x4000_are_left_out(e, 1),
        1 => prepare_removing_a_persistent_ref_empties_and_deletes_the_cells_list(e, 0),
        2 => prepare_removing_a_persistent_ref_empties_and_deletes_the_cells_list(e, 1),
        3 => prepare_removing_a_persistent_ref_empties_and_deletes_the_cells_list(e, 2),
        4 => prepare_removing_a_persistent_ref_empties_and_deletes_the_cells_list(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_update_mesh() {
    Diff::new(entry!(
        0x0053_a090,
        world_terrain::update_mesh(Ptr<TESObjectLAND>, u8, u32)
    ))
    .goes_by_address(TERRAIN_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_update_mesh_refreshes_the_materials_of_a_quadrant(e),
        1 => prepare_update_mesh_uses_the_default_land_texture_without_a_quadrant_texture(e),
        2 => prepare_update_mesh_leaves_other_property_types_alone(e, 0),
        3 => prepare_update_mesh_leaves_other_property_types_alone(e, 1),
        4 => prepare_update_mesh_without_materials_only_updates_the_nodes(e),
        5 => prepare_update_mesh_without_meshes_allocates_the_data_instead(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_find_land_data_in_file() {
    Diff::new(entry!(
        0x0058_5ee0,
        world_terrain::find_land_data_in_file(Ptr<TESWorldSpace>, i32, i32, Ptr, Ptr) -> bool
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[0x0058_5ee0])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_find_land_data_searches_the_files_from_the_last_and_reports_the_first_hit(e),
        1 => prepare_find_land_data_that_nothing_has_leaves_the_outputs_zeroed(e),
        2 => prepare_find_land_data_of_a_world_that_uses_its_parents_cells_asks_the_parent(e),
        3 => prepare_find_land_data_asks_for_the_parent_twice_before_recursing(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_save_before_form() {
    Diff::new(entry!(
        0x0058_4be0,
        world_terrain::save_before_form(Ptr<TESWorldSpace>, Ptr) -> bool
    ))
    .goes_by_address(TERRAIN_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_saves_before_a_form_orders_cells_references_and_worlds(e, 0),
        1 => prepare_saves_before_a_form_orders_cells_references_and_worlds(e, 1),
        2 => prepare_saves_before_a_form_orders_cells_references_and_worlds(e, 2),
        3 => prepare_saves_before_a_form_orders_cells_references_and_worlds(e, 3),
        4 => prepare_saves_before_a_form_orders_cells_references_and_worlds(e, 4),
        5 => prepare_saves_before_a_form_orders_cells_references_and_worlds(e, 5),
        6 => prepare_saves_before_a_form_orders_cells_references_and_worlds(e, 6),
        7 => prepare_saves_before_a_form_orders_cells_references_and_worlds(e, 7),
        8 => prepare_saves_before_a_form_orders_cells_references_and_worlds(e, 8),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_vertex_world_position() {
    Diff::new(entry!(
        0x0053_b450,
        world_terrain::vertex_world_position(Ptr<TESObjectLAND>, Ptr, u8, u16, Ptr, Ptr) -> Ptr
    ))
    .goes_by_address(TERRAIN_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_vertex_world_position_from_the_cell_and_quadrant(e, 0),
        1 => prepare_vertex_world_position_from_the_cell_and_quadrant(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_assign_persistent_refs_to_cell() {
    Diff::new(entry!(0x0058_8150, world_terrain::assign_persistent_refs_to_cell(Ptr<TESWorldSpace>, Ptr)))
       .goes_by_address(TERRAIN_CALLS)


       .inputs(&[Input::Of(&[0,1])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_assigning_persistent_refs_to_a_cell_uses_the_fixed_list_and_the_mobile_ones_inside(e, 0),
1=>prepare_assigning_persistent_refs_to_a_cell_uses_the_fixed_list_and_the_mobile_ones_inside(e, 1),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn terrain_swap_default_texture() {
    Diff::new(entry!(
        0x0053_ace0,
        world_terrain::swap_default_texture(Ptr<TESObjectLAND>, u8, u16)
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[0x0053_a830])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_swapping_a_layer_with_the_default_texture_recomputes_its_opacity(e, 0),
        1 => prepare_swapping_a_layer_with_the_default_texture_recomputes_its_opacity(e, 1),
        2 => prepare_swapping_a_layer_with_the_default_texture_recomputes_its_opacity(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_build_grass_records() {
    Diff::new(entry!(
        0x0053_bc10,
        world_terrain::build_grass_records(Ptr<TESObjectLAND>) -> bool
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[0x0053_a7a0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_grass_records_are_built_for_the_default_texture_and_the_layers(e),
        1 => prepare_grass_samples_that_average_below_the_threshold_are_cleared(e),
        2 => prepare_grass_step_defaults_to_two(e, 0),
        3 => prepare_grass_step_defaults_to_two(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_add_cell() {
    Diff::new(entry!(
        0x0058_7670,
        world_terrain::add_cell(Ptr<TESWorldSpace>, Ptr) -> bool
    ))
    .goes_by_address(TERRAIN_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_add_cell_puts_an_exterior_cell_in_the_map(e),
        1 => prepare_add_cell_refuses_nothing_flagged_or_taken(e, 0),
        2 => prepare_add_cell_refuses_nothing_flagged_or_taken(e, 1),
        3 => prepare_add_cell_refuses_nothing_flagged_or_taken(e, 2),
        4 => prepare_add_cell_refuses_nothing_flagged_or_taken(e, 3),
        5 => prepare_add_cell_makes_a_persistent_cell_the_persistent_cell_once(e, 0),
        6 => prepare_add_cell_makes_a_persistent_cell_the_persistent_cell_once(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_find_neighbours() {
    Diff::new(entry!(
        0x0053_d330,
        world_terrain::find_neighbours(Ptr<TESObjectLAND>, Ptr, bool, Ptr)
    ))
    .goes_by_address(TERRAIN_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_neighbours_are_found_through_the_data_handler(e),
        1 => prepare_neighbours_without_arrays_are_loaded_on_request(e, 0),
        2 => prepare_neighbours_without_arrays_are_loaded_on_request(e, 1),
        3 => prepare_neighbours_without_arrays_are_loaded_on_request(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_compute_border_normals() {
    Diff::new(entry!(
        0x0053_d8f0,
        world_terrain::compute_border_normals(Ptr<TESObjectLAND>, Ptr, Ptr)
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[0x0053_d330, 0x0053_da60, 0x0053_e290])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_border_normals_are_computed_for_the_border_vertices(e),
        1 => prepare_border_normals_find_the_neighbours_when_none_are_given(e),
        2 => prepare_border_normals_respect_the_bounds_and_report_a_complete_ring(e, 0),
        3 => prepare_border_normals_respect_the_bounds_and_report_a_complete_ring(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_create_offset_data() {
    Diff::new(entry!(
        0x0058_8b00,
        world_terrain::create_offset_data(Ptr<TESWorldSpace>, Ptr) -> Ptr<OffsetData>
    ))
    .goes_by_address(TERRAIN_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_creating_offset_data_makes_it_once_with_the_widest_bounds(e, 0),
        1 => prepare_creating_offset_data_makes_it_once_with_the_widest_bounds(e, 1),
        2 => prepare_creating_offset_data_makes_it_once_with_the_widest_bounds(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_duplicate_world() {
    Diff::new(entry!(0x0058_4e60, world_terrain::duplicate_world(Ptr<TESWorldSpace>, u8, Ptr) -> Ptr))
       .goes_by_address(TERRAIN_CALLS)


       .inputs(&[Input::Of(&[0,1])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_create_duplicate_form_copies_the_cells_into_the_new_world_space(e),
1=>prepare_create_duplicate_form_skips_duplicates_that_are_not_cells_and_a_missing_persistent_cell(e),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn terrain_vertex_position_and_normal() {
    Diff::new(entry!(
        0x0053_caf0,
        world_terrain::vertex_position_and_normal(
            Ptr<TESObjectLAND>,
            Ptr<CoordData>,
            Ptr,
            Ptr,
        ) -> bool
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[0x0053_b450, 0x0053_d1a0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_position_and_normal_on_a_vertex(e),
        1 => prepare_fractional_position_weighs_the_vertex_normals(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_get_ext_cell_data_from_file_by_editor_id() {
    Diff::new(entry!(
        0x0058_5940,
        world_terrain::get_ext_cell_data_from_file_by_editor_id(
            Ptr<TESWorldSpace>,
            Ptr,
            Ptr,
            Ptr,
        ) -> bool
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[0x0058_4530])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_cell_by_editor_id_searches_each_file_of_the_world_space(e, 0),
        1 => prepare_cell_by_editor_id_searches_each_file_of_the_world_space(e, 1),
        2 => prepare_cell_by_editor_id_ignores_records_that_are_not_cells_or_have_no_editor_id(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_initialize_land_data() {
    Diff::new(entry!(
        0x0054_05a0,
        world_terrain::initialize_land_data(Ptr<LoadedLandData>) -> Ptr<LoadedLandData>
    ))
    .goes_by_address(TERRAIN_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_loaded_land_data_constructor_clears_the_data(e))
    .run()
    .assert_same();
}

#[test]
fn terrain_get_min_max_land_height() {
    Diff::new(entry!(
        0x0053_f440,
        world_terrain::get_min_max_land_height(Ptr<TESObjectLAND>, Ptr) -> Ptr
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[0x0053_f390])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_height_extents_of_the_land(e, 0),
        1 => prepare_height_extents_of_the_land(e, 1),
        2 => prepare_height_extents_of_the_land(e, 2),
        3 => prepare_height_extents_of_the_land(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_visit_cell_rings() {
    Diff::new(entry!(
        0x0058_85f0,
        world_terrain::visit_cell_rings(Ptr<TESWorldSpace>, Ptr, f32, Ptr, f32, u32, u32)
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[0x0058_75a0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_ring_walk_does_nothing_without_a_visitor(e),
        1 => prepare_the_ring_walk_visits_the_cell_then_the_rings_then_the_persistent_cell(e),
        2 => prepare_the_ring_walk_without_a_centre_cell_starts_with_the_ring(e),
        3 => prepare_the_ring_walk_stops_when_a_visit_returns_false(e, 0),
        4 => prepare_the_ring_walk_stops_when_a_visit_returns_false(e, 1),
        5 => prepare_the_ring_walk_skips_cells_outside_the_radii(e, 0),
        6 => prepare_the_ring_walk_skips_cells_outside_the_radii(e, 1),
        7 => prepare_the_ring_walk_skips_cells_outside_the_radii(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_discard_weak_layers() {
    Diff::new(entry!(
        0x0053_a940,
        world_terrain::discard_weak_layers(Ptr<TESObjectLAND>)
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[
        0x0053_a700,
        0x0053_a830,
        0x0053_abb0,
        0x0053_ace0,
        0x0053_ae30,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_weak_layers_are_dropped_and_the_strongest_becomes_the_default(e),
        1 => prepare_dropping_weak_layers_keeps_a_stronger_default(e, 0),
        2 => prepare_dropping_weak_layers_keeps_a_stronger_default(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_rebuild_triangle_normals() {
    Diff::new(entry!(
        0x0053_df30,
        world_terrain::rebuild_triangle_normals(Ptr<TESObjectLAND>, Ptr)
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[0x0053_da60])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_normals_are_rebuilt_from_the_triangles(e),
        1 => prepare_normals_in_bounds_only_are_rebuilt(e, 0),
        2 => prepare_normals_in_bounds_only_are_rebuilt(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_add_multi_bound_ref() {
    Diff::new(entry!(
        0x0058_78d0,
        world_terrain::add_multi_bound_ref(Ptr<TESWorldSpace>, Ptr)
    ))
    .goes_by_address(TERRAIN_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_multibound_ref_is_added_to_every_overlapped_cell_but_its_own(e),
        1 => prepare_multibound_ref_ignores_references_that_are_not_multibound(e, 0),
        2 => prepare_multibound_ref_ignores_references_that_are_not_multibound(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_vertex_colour_at_position() {
    Diff::new(entry!(
        0x0053_f570,
        world_terrain::vertex_colour_at_position(Ptr<TESObjectLAND>, Ptr, Ptr) -> bool
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[0x0053_a510, 0x0053_b550])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_colour_at_a_position_blends_the_triangle(e))
    .run()
    .assert_same();
}

#[test]
fn terrain_update_neighbour_normals() {
    Diff::new(entry!(
        0x0053_db20,
        world_terrain::update_neighbour_normals(Ptr<TESObjectLAND>) -> bool
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[
        0x0053_d330,
        0x0053_d8f0,
        0x0053_da60,
        0x0053_df30,
        0x0053_e290,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_normals_are_recomputed_for_the_neighbours_and_restored(e),
        1 => prepare_normals_pass_is_skipped_for_unloaded_lands_and_world_space_land_files(e, 0),
        2 => prepare_normals_pass_is_skipped_for_unloaded_lands_and_world_space_land_files(e, 1),
        3 => prepare_border_normals_round_to_signed_bytes(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_compare_worlds() {
    Diff::new(entry!(
        0x0058_5250,
        world_terrain::compare_worlds(Ptr<TESWorldSpace>, Ptr) -> bool
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[0x0058_5fe0, 0x0058_6070, 0x0058_60c0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_compare_of_identical_world_spaces_says_they_are_the_same(e, 0),
        1 => prepare_compare_of_identical_world_spaces_says_they_are_the_same(e, 1),
        2 => prepare_compare_asks_the_components_the_impact_swaps_and_the_textures(e, 0),
        3 => prepare_compare_asks_the_components_the_impact_swaps_and_the_textures(e, 1),
        4 => prepare_compare_asks_the_components_the_impact_swaps_and_the_textures(e, 2),
        5 => prepare_compare_asks_the_components_the_impact_swaps_and_the_textures(e, 3),
        6 => prepare_compare_asks_the_components_the_impact_swaps_and_the_textures(e, 4),
        7 => prepare_compare_does_not_equate_nan_heights(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_get_grass_for_location() {
    Diff::new(entry!(
        0x0058_6990,
        world_terrain::get_grass_for_location(Ptr<TESWorldSpace>, f32, f32, f32, f32, Ptr, u32)
    ))
    .goes_by_address(TERRAIN_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_grass_stops_without_a_cell_or_a_region_list(e, 0),
        1 => prepare_grass_stops_without_a_cell_or_a_region_list(e, 1),
        2 => prepare_grass_asks_the_cell_in_the_middle_of_the_area(e),
        3 => prepare_grass_with_no_wanted_entry_leaves_the_output_alone(e),
        4 => prepare_grass_fills_the_entries_and_the_weights_of_the_sample_points(e),
        5 => prepare_grass_weights_use_the_nine_points_of_the_area(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_merge_texture_layers() {
    Diff::new(entry!(
        0x0053_aeb0,
        world_terrain::merge_texture_layers(Ptr<TESObjectLAND>)
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[0x0053_a5a0, 0x0053_a700, 0x0053_a760, 0x0053_abb0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_mergeable_layers_are_combined_and_the_opacities_normalized(e),
        1 => prepare_opacities_move_up_through_the_x87_stack(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_init_item() {
    Diff::new(entry!(
        0x0058_45e0,
        world_terrain::init_item(Ptr<TESWorldSpace>)
    ))
    .goes_by_address(TERRAIN_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_init_item_resolves_each_form_reference_and_hands_it_to_its_setter(e),
        1 => prepare_init_item_with_form_flag_8_set_only_initializes_the_cells(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_copy_world() {
    Diff::new(entry!(
        0x0058_4fa0,
        world_terrain::copy_world(Ptr<TESWorldSpace>, Ptr)
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[0x0058_5fe0, 0x0058_6070, 0x0058_60c0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_copy_takes_every_value_of_the_source_world_space(e),
        1 => prepare_copy_of_something_that_is_not_a_world_space_does_nothing(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_save_world_chunks() {
    Diff::new(entry!(
        0x0058_4170,
        world_terrain::save_world_chunks(Ptr<TESWorldSpace>)
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[0x0058_5fe0, 0x0058_6070, 0x0058_60c0, 0x0058_6340])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_save_writes_every_chunk_of_a_world_space_with_its_own_values(e),
        1 => prepare_save_leaves_out_the_values_a_child_takes_from_its_parent(e),
        2 => prepare_save_skips_unset_references_even_when_the_world_has_its_own_values(e),
        3 => prepare_save_swaps_the_blocks_around_the_write_when_saving_big_endian(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_build_border() {
    Diff::new(entry!(
        0x0053_fa40,
        world_terrain::build_border(Ptr<TESObjectLAND>, bool)
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[0x0053_a510, 0x0053_b550, 0x0053_f180, 0x0053_f1e0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_border_builder_does_nothing_without_vertex_arrays_or_a_node(e, 0),
        1 => prepare_border_builder_does_nothing_without_vertex_arrays_or_a_node(e, 1),
        2 => prepare_border_builder_detaches_the_old_lines(e),
        3 => prepare_border_builder_makes_the_lines_around_the_cell(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_init_distant_texture_blending() {
    Diff::new(entry!(
        0x0054_00e0,
        world_terrain::init_distant_texture_blending(Ptr<TESObjectLAND>)
    ))
    .goes_by_address(TERRAIN_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_blending_without_a_terrain_manager_or_meshes_does_nothing(e, 0),
        1 => prepare_blending_without_a_terrain_manager_or_meshes_does_nothing(e, 1),
        2 => prepare_blending_without_a_terrain_manager_or_meshes_does_nothing(e, 2),
        3 => prepare_blending_skips_properties_of_other_types_and_with_both_textures(e, 0),
        4 => prepare_blending_skips_properties_of_other_types_and_with_both_textures(e, 1),
        5 => prepare_blending_skips_properties_of_other_types_and_with_both_textures(e, 2),
        6 => prepare_blending_skips_properties_of_other_types_and_with_both_textures(e, 3),
        7 => prepare_blending_stores_the_fractions_of_the_cell_in_the_terrain_object(e, 0),
        8 => prepare_blending_stores_the_fractions_of_the_cell_in_the_terrain_object(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn terrain_get_coord_data() {
    Diff::new(entry!(
        0x0053_b550,
        world_terrain::get_coord_data(Ptr<TESObjectLAND>, Ptr<CoordData>, Ptr, bool) -> bool
    ))
    .goes_by_address(TERRAIN_CALLS)
    .translation_calls_plainly(&[0x0053_b550])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_coord_data_needs_loaded_arrays_and_a_position_in_the_cell(e, 0),
        1 => prepare_coord_data_needs_loaded_arrays_and_a_position_in_the_cell(e, 1),
        2 => prepare_coord_data_of_a_position_between_vertices(e),
        3 => prepare_coord_data_picks_the_nearest_of_the_triangle(e),
        4 => prepare_coord_data_of_a_position_on_the_grid(e),
        5 => prepare_coord_data_of_an_even_block(e, 0),
        6 => prepare_coord_data_of_an_even_block(e, 1),
        7 => prepare_coord_data_of_an_even_block(e, 2),
        8 => prepare_coord_data_of_an_even_block(e, 3),
        9 => prepare_coord_data_can_look_up_the_vertex_position_again(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}
