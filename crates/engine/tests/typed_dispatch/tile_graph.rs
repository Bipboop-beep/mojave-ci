use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::dispatch::{tile_graph, DISPATCH};

use engine_core::types::{BSSimpleList, BSStringT, NiTPointerList, NiTPointerMap};
use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;
use tile_graph::Extra;
use tile_graph::TileTemplateItem;
use tile_graph::TileValue;
use tile_graph::{BuildStorage, Tile, TileTemplate, XmlStorage};
pub(crate) const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

pub(crate) const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

pub(crate) const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

pub(crate) const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

pub(crate) const TILE_LOCK: u32 = 0x00a0_44f0;

pub(crate) const TILE_UNLOCK: u32 = 0x00a0_4500;

const TILE_SET_PARENT: u32 = 0x00a0_87d0;

const TILE_REMOVE_FADE_CONTROL: u32 = 0x00a0_7dc0;

pub(crate) const TILE_ADD_NEEDS_UPDATE: u32 = 0x00a0_7530;

const TILE_UPDATE_CHILDREN: u32 = 0x00a0_4620;

const VALUE_DESTROY: u32 = 0x00a0_9330;

const VALUE_SET_FLOAT: u32 = 0x00a0_a270;

const VALUE_SET_STRING: u32 = 0x00a0_a300;

const VALUE_ADD_ACTION: u32 = 0x00a0_9080;

const VALUE_ADD_ACTION_OV2: u32 = 0x00a0_9130;

const VALUE_CALCULATE_VALUE: u32 = 0x00a0_9410;

const VALUES_SORTED_FIND: u32 = 0x00a0_cb90;

const VALUES_SORTED_INSERT: u32 = 0x00a0_caf0;

const VALUES_CLEAR: u32 = 0x0084_54f0;

const VALUES_DESTROY: u32 = 0x0070_9eb0;

const LIST_REMOVE_HEAD: u32 = 0x007b_5390;

const LIST_REMOVE_ALL: u32 = 0x004e_d900;

const LIST_REMOVE_ITEM: u32 = 0x0057_c730;

const DIRTY_TILES_LIST: u32 = 0x011f_3318;

const HIBERNATING_TILES_LIST: u32 = 0x011f_3324;

const HIBERNATING_TILE_COUNT: u32 = 0x011f_32d8;

const INTERFACE_TILE_IS_BEING_DELETED: u32 = 0x0070_6c20;

const INTERFACE_GET_MENUS_ROOT: u32 = 0x0070_6cd0;

const INTERFACE_TEST_CONSTANT_FOR_GAME_SETTINGS: u32 = 0x0070_73d0;

const INTERFACE_IS_WIDESCREEN: u32 = 0x0070_7b40;

const HAS_360_CONTROLLER: u32 = 0x011d_8a84;

const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;

const STRING_SET: u32 = 0x0040_37f0;

const STRING_APPEND: u32 = 0x0040_4820;

const STRING_ASSIGN: u32 = 0x0043_8470;

const STRING_FORMAT: u32 = 0x0040_6f60;

const PRINT_ERROR: u32 = 0x005b_5e40;

const NI_OBJECT_GET_EXTRA_DATA: u32 = 0x00a5_bdd0;

const TILE_EXTRA_DATA_KEY: u32 = 0x011f_34cc;

const MENU_GET_XML: u32 = 0x00a1_c9b0;

pub const UIO_READ_FILE_SITE: u32 = 0x00a0_1b87;

const MENU_GET_MAX_DEPTH: u32 = 0x00a1_dfb0;

const MENU_ADD_TEMPLATE: u32 = 0x00a1_dd80;

const XML_STORAGE_DESTROY: u32 = 0x00a0_be70;

const XML_STORAGE_SCALAR_DELETING_DESTRUCTOR: u32 = 0x00a0_be10;

const BUILD_STORAGE_CONSTRUCT: u32 = 0x00a0_ac80;

const BUILD_STORAGE_DESTROY: u32 = 0x00a0_ad40;

const TEMPLATE_ADD_PAIR: u32 = 0x00a0_a410;

const TILE_FIND_BY_PATH: u32 = 0x00a0_8b20;

const TEXT_TABLE_BUCKET_COUNT: u32 = 0x011f_32f8;

const TEXT_TABLE_BUCKETS: u32 = 0x011f_32fc;

const TEXT_TABLE_USER_NEXT_ID: u32 = 0x011a_6d74;

const TEXT_TABLE_FIND: u32 = 0x00a1_e380;

const TEXT_TABLE_ADD: u32 = 0x00a0_c900;

const TRAIT_EXTRA_DATA_ADD: u32 = 0x00a0_c6c0;

const TEXT_TABLE_NEXT: u32 = 0x00a0_c850;

const TEXT_IS_USER_NAME: u32 = 0x00a0_bb00;

const TEXTURE_ATLAS_ENTRY_DESTROY: u32 = 0x00a0_bb50;

const MAP_REMOVE_ALL: u32 = 0x00ae_91f0;

const SIMPLE_LIST_REMOVE_ALL: u32 = 0x00ae_83e0;

const TEXTURE_ENTRY_LIST: u32 = 0x011f_3350;

const FADE_CONTROLS_LIST: u32 = 0x011f_3348;

const XML_ERROR_FLAG: u32 = 0x011f_32c8;

const INTERFACE_LOCK_OWNER: u32 = 0x011f_4748;

const ATEXIT: u32 = 0x00ec_658f;

const VTABLE_TILE_RECT: u32 = 0x0106_ed70;

const TILE_BASE_CONSTRUCT: u32 = 0x0070_9860;

const TILE_IMAGE_CONSTRUCT: u32 = 0x0070_b5d0;

const TILE_3D_CONSTRUCT: u32 = 0x00a0_bc80;

const RADIAL_TILE_CONSTRUCT: u32 = 0x00a2_1660;

const DEFAULT_ATLAS_NAME: u32 = 0x011f_336c;

const ZERO: u32 = 0x0101_2060;

const NO_TRAIT_VALUE: u32 = 0x0109_4ba8;

const HOT_RECT_TYPE_VALUE: u32 = 0x0109_4a80;

const MINUS_ONE: u32 = 0x0101_2054;

const TWO_FIFTY_FIVE: u32 = 0x0102_3cd8;

const INCLUDE_TAG: u32 = 0x0109_4a64;

const QUOTE_DELIMITER: u32 = 0x0102_1184;

const PREFAB_PATH_FORMAT: u32 = 0x0109_4a4c;

const NAME_BUFFER_SIZE: u32 = 0x104;

const STRSTR: u32 = 0x00ec_7750;

const STRRCHR: u32 = 0x00ec_6e30;

const STRCMP: u32 = 0x00ec_6da0;

const STRTOK_S: u32 = 0x00ec_c5f8;

const MEMSET: u32 = 0x00ec_61c0;

const TLS_CURRENT_LINE: u32 = 0x2b4;

const XENON_NAME: u32 = 0x0106_f490;

const XBOX_NAME: u32 = 0x0106_f488;

const WIDESCREEN_NAME: u32 = 0x0109_47c8;

pub(crate) const TYPE_RECT: u32 = 0x385;

pub(crate) const TYPE_IMAGE: u32 = 0x386;

pub(crate) const TYPE_TEXT: u32 = 0x387;

pub(crate) const TYPE_3D: u32 = 0x388;

pub(crate) const TYPE_MENU: u32 = 0x389;

pub(crate) const UPDATE_POSITION: u32 = 0x1;

pub(crate) const UPDATE_CREATE: u32 = 0x2;

pub(crate) const UPDATE_VISIBILITY: u32 = 0x4;

pub(crate) const UPDATE_COLOR: u32 = 0x8;

pub(crate) const UPDATE_GEOMETRY: u32 = 0x10;

pub(crate) const UPDATE_TEXTURE: u32 = 0x20;

pub(crate) const UPDATE_NIF_FILE: u32 = 0x40;

pub(crate) const UPDATE_SCISSOR_WINDOW: u32 = 0x80;

pub(crate) const UPDATE_SCISSOR: u32 = 0x100;

pub(crate) const UPDATE_LOCUS: u32 = 0x200;

pub(crate) const FLAG_DIRTY: u32 = 0x400;

pub(crate) const FLAG_HIBERNATED: u32 = 0x800;

pub(crate) const FLAG_PROMOTED: u32 = 0x1000;

pub(crate) const FLAG_RELEASED: u32 = 0x2000;

pub(crate) const FLAG_MENU_DELETING: u32 = 0x4000;

pub(crate) const TRAIT_X: i32 = 0xfa1;

pub(crate) const TRAIT_Y: i32 = 0xfa2;

pub(crate) const TRAIT_VISIBLE: i32 = 0xfa3;

pub(crate) const TRAIT_CLIP_WINDOW: i32 = 0xfa6;

pub(crate) const TRAIT_LOCUS: i32 = 0xfa8;

pub(crate) const TRAIT_ALPHA: i32 = 0xfa9;

pub(crate) const TRAIT_ID: i32 = 0xfaa;

pub(crate) const TRAIT_DEPTH: i32 = 0xfad;

pub(crate) const TRAIT_CLIPS: i32 = 0xfae;

pub(crate) const TRAIT_HEIGHT: i32 = 0xfb0;

pub(crate) const TRAIT_WIDTH: i32 = 0xfb1;

pub(crate) const TRAIT_RED: i32 = 0xfb2;

pub(crate) const TRAIT_GREEN: i32 = 0xfb3;

pub(crate) const TRAIT_BLUE: i32 = 0xfb4;

pub(crate) const TRAIT_CROP_Y: i32 = 0xfbf;

pub(crate) const TRAIT_CROP_X: i32 = 0xfc0;

pub(crate) const TRAIT_STRING: i32 = 0xfc4;

pub(crate) const TRAIT_FILENAME: i32 = 0xfcc;

pub(crate) const TRAIT_SYSTEM_COLOR: i32 = 0xff4;

pub(crate) const TRAIT_BRIGHTNESS: i32 = 0xff5;

pub(crate) const TRAIT_TEX_ATLAS: i32 = 0xff9;

pub(crate) const TRAIT_ROTATE_ANGLE: i32 = 0xffa;

pub(crate) const TRAIT_ROTATE_AXIS_X: i32 = 0xffb;

pub(crate) const TRAIT_ROTATE_AXIS_Y: i32 = 0xffc;

const TAG_NAME: i32 = 0xbba;
const TAG_VALUE: i32 = 0xbb9;
const TAG_SRC: i32 = 0xbbb;
const TAG_TRAIT: i32 = 0xbbc;
const TI_ACTION_START: i32 = 2;
const TI_ACTION_END: i32 = 3;
const TI_TRAIT_START: i32 = 4;
const TI_TRAIT_END: i32 = 5;
const TI_SIMPLE_ACTION: i32 = 9;
const TI_TRAIT_LINK: i32 = 10;

const TI_TILE_START: i32 = 6;

const TI_TILE_END: i32 = 7;

const TI_SIMPLE_TRAIT: i32 = 8;

pub(crate) const TRAIT_CHILD_COUNT: i32 = 0xfb6;

pub(crate) const TRAIT_ZOOM: i32 = 0xfb8;

const VA_REF: i32 = 2023;

const FADE_STANDARD: i32 = 0;
const FADE_IN_HOLD_FADE_OUT: i32 = 4;

const FADE_BLINK_THRICE: i32 = 2;

const FLASH_COUNT_NAME: u32 = 0x0109_4c00;

const TOTAL_FLASH_COUNT_NAME: u32 = 0x0109_4bec;

const TILES_UPDATED_THIS_FRAME: u32 = 0x011f_32d4;

const INTERFACE_MANAGER: u32 = 0x011d_8a80;

const ADD_TILE_TO_UPDATE_LIST: u32 = 0x0071_3da0;

const INTERFACE_MANAGER_END_OF_UPDATE: u32 = 0x0071_3e20;

const INTERFACE_GET_FIRST_CHANCE_TEXTURE_RELEASE: u32 = 0x0070_6d70;

const INTERFACE_PREPARE_TEXTURE_RELEASE: u32 = 0x0070_6db0;

const TEXTURE_PALETTE_PURGE_UNUSED: u32 = 0x00a6_1cd0;

const SCREEN_REAL_WIDTH: u32 = 0x0070_6e40;

const SCREEN_REAL_HEIGHT: u32 = 0x0070_6e10;

const RENDERED_MENU_WIDTH: u32 = 0x0070_6e80;

const RENDERED_MENU_HEIGHT: u32 = 0x0070_6e90;

const INTERFACE_00706CF0: u32 = 0x0070_6cf0;

const NI_OBJECT_GET_PROPERTY: u32 = 0x00a5_9d30;

const NI_ARRAY_COMPACT: u32 = 0x004a_fc80;

const NI_ARRAY_UPDATE_SIZE: u32 = 0x004a_fe50;

const SHADER_PROPERTY_REFRESH: u32 = 0x00bb_79d0;

const LIST_REMOVE_NODE: u32 = 0x0049_f590;

const LIST_ADD_TAIL: u32 = 0x004e_d8c0;

const LIST_NEW_NODE: u32 = 0x0043_a010;

const LIST_ADD_NODE_TAIL: u32 = 0x0055_9a70;

const LIST_ADD_HEAD: u32 = 0x00a0_c9f0;

const LIST_ADD_AFTER: u32 = 0x00a0_ca70;

const FADE_LIST_ADD_HEAD: u32 = 0x00a0_c7c0;

const FADE_LIST_REMOVE: u32 = 0x00a0_cbe0;

const REACTION_MAP_REMOVE: u32 = 0x00a1_e240;

const ADD_REACTION: u32 = 0x00a0_a130;

const TICK_COUNT_IMPORT: u32 = 0x00fd_f060;

const STRICMP: u32 = 0x00ec_68e4;

const FABS: u32 = 0x00ec_6cde;

const THOUSAND: u32 = 0x0101_7b70;

const HALF: u32 = 0x0101_1588;

const TWO: u32 = 0x0101_1590;

const ONE_DOUBLE: u32 = 0x0101_2070;

const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;

const THREE_DOUBLE: u32 = 0x0102_1928;

const TWO_FIFTY_FIVE_DOUBLE: u32 = 0x0101_e568;

const ID_VALUE_110: u32 = 0x0106_ebc8;

const STACKING_TYPE_102: u32 = 0x0107_04e8;

const STACKING_TYPE_103: u32 = 0x0109_4bb8;

const STACKING_VALUE_6000: u32 = 0x0109_4bc0;

const STACKING_VALUE_6001: u32 = 0x0109_4bb0;

const FADE_RISE_END_DOUBLE: u32 = 0x0109_4c20;

const FADE_FALL_START_DOUBLE: u32 = 0x0109_4c10;

const FADE_RISE_END_FLOAT: u32 = 0x0109_4c18;

const FADE_FALL_START_FLOAT: u32 = 0x0109_4c0c;

const LINK_PARENT: i32 = 0x1389;

const LINK_SELF: i32 = 0x138a;

const LINK_SIBLING: i32 = 0x138c;

const LINK_CHILD: i32 = 0x138d;

const LINK_MENUS_ROOT: i32 = 0x138e;

const LINK_00706CF0: i32 = 0x138f;

const LINK_MENU: i32 = 0x1390;

const LINK_GRANDPARENT: i32 = 0x1391;

const MENU_CLASS_TABLE: u32 = 0x011f_350c;

const MENU_CLASS_COUNT: u32 = 0x011f_3512;

pub(crate) const TRAIT_TILE: i32 = 0xfb5;

const VA_COPY: i32 = 2000;

const VA_ADD: i32 = 2001;

const FLOAT_STACK_CONSTRUCT: u32 = 0x006b_3eb0;

const FLOAT_STACK_PUSH: u32 = 0x006d_c320;

const FLOAT_STACK_DESTROY: u32 = 0x006d_b720;

const VALUE_CHANGE_EVENT: u32 = 0x00a0_a220;

const TILE_GET_UNDERSCORE_VALUE: u32 = 0x00a0_a0b0;

const SPRINTF_S: u32 = 0x0040_6d00;

const FORMAT_INTEGER: u32 = 0x0102_0764;

const FLOOR: u32 = 0x00ec_6940;

const CEIL: u32 = 0x00ec_9e10;

const TEXT_TILE_CREATED: u32 = 0x0070_6dd0;

const SET_TILE_TEXTURE: u32 = 0x00bb_7a10;

const ADD_TO_TES_TEXTURES: u32 = 0x00a1_fa20;

const BSSTRING_CONSTRUCT: u32 = 0x0040_c0e0;

const GEOMETRY_DATA_MARK_AS_CHANGED: u32 = 0x00a6_7090;

const GEOMETRY_DATA_SET_CONSISTENCY: u32 = 0x00a6_7050;

const BOUND_COMPUTE_FROM_DATA: u32 = 0x00a7_ee30;

const TILE_3D_UPDATE_NIF: u32 = 0x00a2_0980;

const EMPTY_TEXTURE_NAME: u32 = 0x0109_4bc8;

const HUNDRED_FLOAT: u32 = 0x0101_6410;

const HUNDRED_DOUBLE: u32 = 0x0101_7a40;

const DEFAULT_TRANSLATION: u32 = 0x011f_426c;

const DEPTH_SCALE: u32 = 0x0106_f290;

const SHAPE_RTTI: u32 = 0x011f_4a40;

const SCREEN_WIDTH: u32 = 0x0070_6e00;

const SCREEN_HEIGHT: u32 = 0x0070_6df0;

const SCREEN_ASPECT_RATIO: u32 = 0x0070_6e70;

const INTERFACE_IS_RENDERED_MENU: u32 = 0x0070_7a30;

const MATRIX_TIMES_POINT: u32 = 0x004b_4500;

const POINT_ADD: u32 = 0x0043_9e90;

const POINT_SUBTRACT: u32 = 0x0043_9ef0;

const SYSTEM_COLOR_MANAGER_GET_INSTANCE: u32 = 0x0071_8b60;

const SYSTEM_COLOR_MANAGER_GET_COLOR: u32 = 0x0071_9060;

const COLOR_SCALE: u32 = 0x0053_21d0;

const ID_VALUE_111: u32 = 0x0106_ebc0;

const HIGHLIGHT_BOX_NAME: u32 = 0x0106_f898;

const HIGHLIGHT_RED: u32 = 0x0109_4bc4;

const HIGHLIGHT_ALPHA: u32 = 0x0101_df44;

const TEXTURE_DIRECTORY: u32 = 0x0103_3e9c;

const ATLAS_DELIMITERS: u32 = 0x0109_4be8;

const ATLAS_DELIMITERS_NO_TAB: u32 = 0x0109_4be4;

const FILE_FINDER_GET_FILE: u32 = 0x00af_df00;

const STRTOK: u32 = 0x00ec_c6e6;

const STD_STRING_TIDY: u32 = 0x0044_a730;

const STD_STRING_ASSIGN: u32 = 0x0044_a7f0;

const STD_STRING_RFIND: u32 = 0x00a0_c300;

const STD_STRING_SUBSTR: u32 = 0x007a_b000;

const STD_STRING_ASSIGN_STRING: u32 = 0x0044_a580;

const STD_STRING_APPEND: u32 = 0x00a0_c430;

const STD_STRING_NPOS: u32 = 0x0101_73f0;

const TEXTURE_ATLAS_ENTRY_CONSTRUCT: u32 = 0x00a0_beb0;

const UNDERSCORE_NAME_FORMAT: u32 = 0x0109_4c50;

const SSCANF: u32 = 0x00ec_a4a6;

const NO_VALUE_FLOAT: u32 = 0x0109_4cf4;

const TEMPLATE_MARKER_VALUE: u32 = 0x0109_4ce8;

const TILE_TYPE_FIRST_DOUBLE: u32 = 0x0109_4ca0;

const TILE_TYPE_LAST_DOUBLE: u32 = 0x0109_4c98;

const TRAIT_ID_FIRST_DOUBLE: u32 = 0x0109_4c90;

const TRAIT_ID_LAST_DOUBLE: u32 = 0x0109_4c88;

const ACTION_ID_FIRST_DOUBLE: u32 = 0x0107_3490;

const ACTION_ID_LAST_DOUBLE: u32 = 0x0109_4c80;

const TEMPLATE_LIST_ADD_NODE_TAIL: u32 = 0x00a1_1db0;

const TEMPLATE_LIST_POP_HEAD: u32 = 0x00ae_7f90;

const TEMPLATE_LIST_POP_TAIL: u32 = 0x00ae_8010;

const TEMPLATE_ITEM_CONSTRUCT: u32 = 0x00a0_c220;

const TEMPLATE_CONSTRUCT: u32 = 0x00a0_c0c0;

const TEMPLATE_DESTROY: u32 = 0x00a0_c190;

const SUB_TEMPLATE_LIST_ADD_HEAD: u32 = 0x00af_25b0;

const NI_FIXED_STRING_CREATE: u32 = 0x00a5_b690;

const EMPTY_FIXED_STRING: u32 = 0x0109_b220;

const NI_EXTRA_DATA_DESTROY: u32 = 0x00a7_b300;

const AUDIO_MANAGER: u32 = 0x011f_6d98;

const GET_SOUND_HANDLE_BY_NAME: u32 = 0x00ad_7550;

const SOUND_HANDLE_PLAY: u32 = 0x00ad_8830;

const MATRIX_MAKE_Y_ROTATION: u32 = 0x0043_f850;

const TILE_3D_DESTROY: u32 = 0x00a2_0650;

const MEMCMP: u32 = 0x00ec_4835;

const NI_OPERATOR_DELETE: u32 = 0x00aa_1460;

const ALLOC_BYTES: u32 = 0x00aa_1070;

const FREE_BYTES: u32 = 0x00aa_10f0;

const LIST_DESTROY: u32 = 0x00ae_8370;

const STD_STRING_INSIDE: u32 = 0x0044_ab90;

const STD_STRING_GROW: u32 = 0x0044_a8d0;

const STD_LENGTH_ERROR: u32 = 0x00ec_30b0;

const STD_OUT_OF_RANGE: u32 = 0x00ec_30e8;

const MEMCPY_S: u32 = 0x00ec_7c66;

const MEMMOVE: u32 = 0x00ec_7230;

const BSEARCH: u32 = 0x00ec_716d;

const TOLOWER: u32 = 0x00ec_67aa;

const MAP_FREE_NODE: u32 = 0x0045_cee0;

const TEXT_TABLE_ENTRIES: &[(u32, i32)] = &[
    (0x0109_4868, -0x1),
    (0x0106_ec74, 0x0),
    (0x0106_ec7c, 0x1),
    (0x0109_4860, 0x1),
    (0x0109_4854, 0x2),
    (0x0109_484c, 0x4),
    (0x0109_4844, 0x5),
    (0x0109_483c, 0x6),
    (0x0109_4834, -0x1),
    (0x0109_4824, 0x65),
    (0x0109_4814, 0x66),
    (0x0109_4800, 0x1778),
    (0x0109_47f0, 0x67),
    (XENON_NAME, 0),
    (0x0109_47e4, 0x0),
    (XBOX_NAME, 0),
    (0x0109_47d8, 0x1),
    (WIDESCREEN_NAME, 0),
    (0x0109_47b8, 0x6e),
    (0x0109_47a8, 0x6f),
    (0x0109_4798, 0x70),
    (0x0109_4788, -0x1),
    (0x0109_4778, 0x0),
    (0x0109_476c, -0x1),
    (0x0109_4758, 0x9),
    (0x0109_474c, 0x9),
    (0x0109_4740, 0xa),
    (0x0109_4734, 0xb),
    (0x0109_4728, 0xc),
    (0x0109_471c, 0xd),
    (0x0109_4710, 0xe),
    (0x0109_4704, 0xf),
    (0x0109_46f8, 0x10),
    (0x0107_7c78, 0x11),
    (0x0107_7c6c, 0x12),
    (0x0109_46ec, 0x11),
    (0x0109_46e0, 0x12),
    (0x0109_46d8, 0x386),
    (0x0109_46d0, 0x389),
    (0x0109_46cc, 0x388),
    (0x0109_46c8, 0x388),
    (0x0109_46c0, 0x385),
    (0x0109_46b8, 0x38a),
    (0x0109_46ac, 0x3e7),
    (0x0103_c83c, 0x387),
    (0x0109_46a4, 0x38b),
    (0x0109_469c, 0x38c),
    (0x0109_4690, 0x3f9),
    (0x0109_4684, 0x402),
    (0x0109_4674, 0x418),
    (0x0109_4664, 0x3f0),
    (0x0109_4654, 0x3f1),
    (0x0109_4644, 0x3fc),
    (0x0109_4634, 0x3ec),
    (0x0109_4624, 0x3ea),
    (0x0109_4614, 0x3ef),
    (0x0109_4604, 0x3f6),
    (0x0109_45f8, 0x3ff),
    (0x0109_45e8, 0x3e9),
    (0x0109_45d8, 0x423),
    (0x0109_45c8, 0x41b),
    (0x0109_45bc, 0x3f5),
    (0x0109_45ac, 0x3f8),
    (0x0109_459c, 0x40c),
    (0x0109_458c, 0x3f4),
    (0x0109_4580, 0x3eb),
    (0x0109_4574, 0x3fa),
    (0x0109_4564, 0x403),
    (0x0109_4554, 0x40b),
    (0x0109_4544, 0x425),
    (0x0109_452c, 0x422),
    (0x0109_451c, 0x417),
    (0x0109_450c, 0x41d),
    (0x0109_44fc, 0x41e),
    (0x0109_44ec, 0x41f),
    (0x0109_44dc, 0x421),
    (0x0109_44d0, 0x420),
    (0x0109_44bc, 0x424),
    (0x0109_44a4, 0x433),
    (0x0109_4490, 0x432),
    (0x0109_447c, 0x434),
    (0x0109_4468, 0x438),
    (0x0109_4458, 0x439),
    (0x0109_4448, 0x43a),
    (0x0109_4438, 0x435),
    (0x0109_4428, 0x43b),
    (0x0109_441c, 0x43c),
    (0x0109_4418, 0x7da),
    (0x0109_4414, 0x7d1),
    (0x0109_4410, 0x7e2),
    (0x0109_4408, 0x7d9),
    (0x0109_4400, 0x7d0),
    (0x0109_43fc, 0x7d4),
    (0x0109_43f8, 0x7de),
    (0x0109_43f0, 0x7d8),
    (0x0109_43ec, 0x7dc),
    (0x0109_43e8, 0x7dd),
    (0x0107_6f38, 0x7e0),
    (0x0109_43e4, 0x7e1),
    (0x0109_43e0, 0x7d6),
    (0x0109_43dc, 0x7d5),
    (0x0109_43d8, 0x7d7),
    (0x0109_43d4, 0x7d3),
    (0x0109_43cc, 0x7d3),
    (0x0109_43c8, 0x7df),
    (0x0109_43c4, 0x7e4),
    (0x0109_43bc, 0x7e5),
    (0x0109_43b0, 0x7e6),
    (0x0109_43ac, 0x7e3),
    (0x0104_4c0c, 0x7e7),
    (0x0109_43a4, 0x7db),
    (0x0109_43a0, 0x7d2),
    (0x0109_4398, 0xbba),
    (0x0109_4394, 0xbbb),
    (0x0109_438c, 0xbbc),
    (0x0109_4384, 0xbb9),
    (0x0103_a454, 0xfa9),
    (0x0109_4378, 0xfd2),
    (0x0109_4370, 0xfb4),
    (0x0109_4364, 0xff5),
    (0x0109_4358, 0xfb6),
    (0x0109_434c, 0xfb6),
    (0x0109_4344, 0xfa4),
    (0x0109_433c, 0xfc7),
    (0x0109_4330, 0xfcb),
    (0x0109_4320, 0xfe8),
    (0x0109_4314, 0xfab),
    (0x0109_4308, 0xfc0),
    (0x0109_42fc, 0xfbf),
    (0x0109_42f4, 0xfc0),
    (0x0109_42ec, 0xfbf),
    (0x0109_42e4, 0xfae),
    (0x0109_42d8, 0xfa6),
    (0x0103_c034, 0xfad),
    (0x0109_42cc, 0xfe9),
    (0x0109_42c0, 0xfee),
    (0x0109_42b4, 0xfef),
    (0x0109_42a8, 0xfea),
    (0x0109_429c, 0xfeb),
    (0x0109_4290, 0xfec),
    (0x0109_4284, 0xfed),
    (0x0109_427c, 0xff0),
    (0x0109_4274, 0xff1),
    (0x0109_4268, 0xfc2),
    (0x0109_425c, 0xfce),
    (0x0109_4250, 0xfcc),
    (0x0109_4244, 0xfcd),
    (0x0109_423c, 0xfb9),
    (0x0109_4234, 0xfb3),
    (0x0109_422c, 0xfb0),
    (0x0109_4228, 0xfaa),
    (0x0109_4220, 0xfbe),
    (0x0109_4218, 0xfb7),
    (0x0109_420c, 0xfd4),
    (0x0109_4204, 0xff7),
    (0x0109_41f8, 0xfac),
    (0x0109_41f0, 0xfa8),
    (0x0109_41e4, 0xfc1),
    (0x0109_41d8, 0xfc3),
    (0x0109_41cc, 0xfd5),
    (0x0109_41c4, 0xfbd),
    (0x0109_41c0, 0xfb2),
    (0x0109_41b0, 0xfcf),
    (0x0109_419c, 0xfd0),
    (0x0109_4190, 0xffa),
    (0x0109_4184, 0xffb),
    (0x0109_4178, 0xffc),
    (0x0109_4168, 0xfc5),
    (0x0109_4158, 0xfa7),
    (0x0109_4150, 0xfc4),
    (0x0109_4144, 0xff4),
    (0x0108_dff8, 0xfaf),
    (0x0109_4138, 0xff9),
    (0x0109_4130, 0xfb5),
    (0x0109_4128, 0x1004),
    (0x0109_4120, 0x1005),
    (0x0109_4118, 0x1006),
    (0x0109_4110, 0x1007),
    (0x0109_4108, 0x1008),
    (0x0109_4100, 0x1009),
    (0x0109_40f8, 0x100a),
    (0x0109_40f0, 0x100b),
    (0x0109_40e8, 0x100c),
    (0x0109_40e0, 0x100d),
    (0x0109_40d8, 0x100e),
    (0x0109_40d0, 0x100f),
    (0x0109_40c8, 0x1010),
    (0x0109_40c0, 0x1011),
    (0x0109_40b8, 0x1012),
    (0x0109_40b0, 0x1013),
    (0x0109_40a8, 0x1014),
    (0x0106_fc9c, 0xfa3),
    (0x0109_409c, 0xff2),
    (0x0109_4090, 0xff3),
    (0x0109_4088, 0xfb1),
    (0x0109_407c, 0xfbb),
    (0x0109_4070, 0xfbc),
    (0x0109_4064, 0xfba),
    (0x0109_4058, 0xfdd),
    (0x0109_404c, 0xfde),
    (0x0109_4040, 0xfdf),
    (0x0109_4034, 0xfe0),
    (0x0109_4028, 0xfe1),
    (0x0109_401c, 0xfe2),
    (0x0109_4010, 0xfe3),
    (0x0109_4004, 0xfe4),
    (0x0109_3ff4, 0xfe7),
    (0x0109_3fe8, 0xfd6),
    (0x0109_3fe4, 0xfd7),
    (0x0109_3fdc, 0xfd8),
    (0x0109_3fd4, 0xfd9),
    (0x0109_3fcc, 0xfda),
    (0x0103_45e4, 0xfa1),
    (0x0107_6f20, 0xfa2),
    (0x0109_3fc4, 0xfb8),
    (0x0109_3fb0, 0xff8),
    (0x0108_6f50, 0x138d),
    (0x0109_3fac, 0x138a),
    (0x0109_3fa8, 0x1390),
    (0x0109_3fa0, 0x1389),
    (0x0107_8bc0, 0x138e),
    (0x0109_3f98, 0x138c),
    (0x0109_3f8c, 0x1391),
    (0x0109_3f84, 0x138f),
];

const MODEL_HOOK_00C45830: u32 = 0x00c4_5830;

const OUTSIDE_CALLEES: &[u32] = &[
    ATEXIT,
    ENTER_CRITICAL_SECTION,
    LEAVE_CRITICAL_SECTION,
    TILE_LOCK,
    TILE_UNLOCK,
    TILE_SET_PARENT,
    TILE_REMOVE_FADE_CONTROL,
    TILE_ADD_NEEDS_UPDATE,
    TILE_UPDATE_CHILDREN,
    VALUE_DESTROY,
    VALUE_SET_FLOAT,
    VALUE_SET_STRING,
    VALUE_ADD_ACTION,
    VALUE_ADD_ACTION_OV2,
    VALUE_CALCULATE_VALUE,
    VALUES_CLEAR,
    VALUES_DESTROY,
    LIST_REMOVE_HEAD,
    LIST_REMOVE_ALL,
    LIST_REMOVE_ITEM,
    INTERFACE_TILE_IS_BEING_DELETED,
    INTERFACE_GET_MENUS_ROOT,
    INTERFACE_TEST_CONSTANT_FOR_GAME_SETTINGS,
    INTERFACE_IS_WIDESCREEN,
    NI_POINTER_ASSIGN,
    STRING_SET,
    STRING_APPEND,
    STRING_ASSIGN,
    STRING_FORMAT,
    PRINT_ERROR,
    NI_OBJECT_GET_EXTRA_DATA,
    MENU_GET_XML,
    MENU_GET_MAX_DEPTH,
    MENU_ADD_TEMPLATE,
    XML_STORAGE_DESTROY,
    XML_STORAGE_SCALAR_DELETING_DESTRUCTOR,
    BUILD_STORAGE_DESTROY,
    TEMPLATE_ADD_PAIR,
    TILE_FIND_BY_PATH,
    TEXT_TABLE_FIND,
    TEXT_TABLE_ADD,
    TRAIT_EXTRA_DATA_ADD,
    TEXT_TABLE_NEXT,
    TEXT_IS_USER_NAME,
    TEXTURE_ATLAS_ENTRY_DESTROY,
    MAP_REMOVE_ALL,
    SIMPLE_LIST_REMOVE_ALL,
    MODEL_HOOK_00C45830,
    STRSTR,
    STRRCHR,
    STRCMP,
    STRTOK_S,
    ADD_TILE_TO_UPDATE_LIST,
    INTERFACE_MANAGER_END_OF_UPDATE,
    INTERFACE_GET_FIRST_CHANCE_TEXTURE_RELEASE,
    INTERFACE_PREPARE_TEXTURE_RELEASE,
    TEXTURE_PALETTE_PURGE_UNUSED,
    SCREEN_REAL_WIDTH,
    SCREEN_REAL_HEIGHT,
    RENDERED_MENU_WIDTH,
    RENDERED_MENU_HEIGHT,
    INTERFACE_00706CF0,
    NI_OBJECT_GET_PROPERTY,
    NI_ARRAY_COMPACT,
    NI_ARRAY_UPDATE_SIZE,
    SHADER_PROPERTY_REFRESH,
    LIST_REMOVE_NODE,
    LIST_ADD_TAIL,
    LIST_NEW_NODE,
    LIST_ADD_NODE_TAIL,
    LIST_ADD_HEAD,
    LIST_ADD_AFTER,
    FADE_LIST_ADD_HEAD,
    FADE_LIST_REMOVE,
    REACTION_MAP_REMOVE,
    ADD_REACTION,
    TICK_COUNT_IMPORT,
    FABS,
    FLOOR,
    CEIL,
    TEXT_TILE_CREATED,
    SET_TILE_TEXTURE,
    ADD_TO_TES_TEXTURES,
    BSSTRING_CONSTRUCT,
    GEOMETRY_DATA_MARK_AS_CHANGED,
    GEOMETRY_DATA_SET_CONSISTENCY,
    BOUND_COMPUTE_FROM_DATA,
    TILE_3D_UPDATE_NIF,
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    SCREEN_ASPECT_RATIO,
    INTERFACE_IS_RENDERED_MENU,
    MATRIX_TIMES_POINT,
    POINT_ADD,
    POINT_SUBTRACT,
    SYSTEM_COLOR_MANAGER_GET_INSTANCE,
    SYSTEM_COLOR_MANAGER_GET_COLOR,
    COLOR_SCALE,
    VALUE_CHANGE_EVENT,
    TILE_GET_UNDERSCORE_VALUE,
    FLOAT_STACK_CONSTRUCT,
    FLOAT_STACK_PUSH,
    FLOAT_STACK_DESTROY,
    SPRINTF_S,
    STD_STRING_TIDY,
    STD_STRING_ASSIGN,
    STD_STRING_RFIND,
    STD_STRING_SUBSTR,
    STD_STRING_ASSIGN_STRING,
    STD_STRING_APPEND,
    TEXTURE_ATLAS_ENTRY_CONSTRUCT,
    FILE_FINDER_GET_FILE,
    STRTOK,
    SSCANF,
    TEMPLATE_LIST_ADD_NODE_TAIL,
    TEMPLATE_LIST_POP_HEAD,
    TEMPLATE_LIST_POP_TAIL,
    TEMPLATE_ITEM_CONSTRUCT,
    TEMPLATE_CONSTRUCT,
    TEMPLATE_DESTROY,
    SUB_TEMPLATE_LIST_ADD_HEAD,
    NI_FIXED_STRING_CREATE,
    NI_EXTRA_DATA_DESTROY,
    GET_SOUND_HANDLE_BY_NAME,
    SOUND_HANDLE_PLAY,
    MATRIX_MAKE_Y_ROTATION,
    TILE_3D_DESTROY,
    NI_OPERATOR_DELETE,
    LIST_DESTROY,
    STD_STRING_INSIDE,
    STD_STRING_GROW,
    STD_LENGTH_ERROR,
    STD_OUT_OF_RANGE,
    MEMCPY_S,
    MEMMOVE,
    BSEARCH,
    TOLOWER,
    MAP_FREE_NODE,
    ALLOC_BYTES,
    FREE_BYTES,
];

fn tile_engine(e: &mut Engine, target: u32) {
    for &addr in OUTSIDE_CALLEES {
        if addr == target {
            continue;
        }
        e.register(addr, |_, _| Ret::default());
    }

    for addr in [
        TILE_BASE_CONSTRUCT,
        TILE_IMAGE_CONSTRUCT,
        TILE_3D_CONSTRUCT,
        RADIAL_TILE_CONSTRUCT,
        BUILD_STORAGE_CONSTRUCT,
    ] {
        if addr != target {
            e.register(addr, |_, a| a[0].into_ret());
        }
    }

    e.register(0x00ec_8d08, |e, a| {
        let text = String::from_utf8_lossy(&e.mem.cstr(a[0])).to_string();
        let text = text.trim_start();
        let end = text
            .char_indices()
            .find(|&(i, c)| !(c.is_ascii_digit() || (i == 0 && (c == '-' || c == '+'))))
            .map_or(text.len(), |(i, _)| i);
        text[..end].parse::<i32>().unwrap_or(0).into_ret()
    });
    e.register(0x00ec_a4c8, |e, a| {
        let text = String::from_utf8_lossy(&e.mem.cstr(a[0])).to_string();
        let text = text.trim_start();
        let end = text
            .char_indices()
            .find(|&(i, c)| !(c.is_ascii_digit() || c == '.' || (i == 0 && (c == '-' || c == '+'))))
            .map_or(text.len(), |(i, _)| i);
        Ret {
            st0: text[..end].parse::<f64>().unwrap_or(0.0),
            ..Ret::default()
        }
    });
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let count = e.mem.i32(a[0]).wrapping_add(1);
        e.mem.set_i32(a[0], count);
        count.into_ret()
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let count = e.mem.i32(a[0]).wrapping_sub(1);
        e.mem.set_i32(a[0], count);
        count.into_ret()
    });
    for page in [
        0x011a_6000,
        0x011d_8000,
        0x011f_3000,
        0x011f_4000,
        0x0101_2000,
        0x0102_3000,
        0x0109_4000,
    ] {
        e.map(page, 0x1000);
    }
}

fn install_value_array_doubles(e: &mut Engine) {
    e.register(VALUES_SORTED_FIND, |e, a| {
        let key = e.mem.i32(e.mem.u32(a[1]));
        let (buffer, size) = (e.mem.u32(a[0] + 4), e.mem.u32(a[0] + 8));
        for index in 0..size {
            if e.mem.i32(e.mem.u32(buffer + 4 * index)) == key {
                return (index as i32).into_ret();
            }
        }
        (-1i32).into_ret()
    });
    e.register(VALUES_SORTED_INSERT, |e, a| {
        let value = e.mem.u32(a[1]);
        insert_value(e, a[0], value);
        Ret::default()
    });
}

fn insert_value(e: &mut Engine, array: u32, value: u32) {
    let id = e.mem.i32(value);
    let mut buffer = e.mem.u32(array + 4);
    if buffer == 0 {
        buffer = e.mem.alloc(0x80);
        e.mem.set_u32(array + 4, buffer);
        e.mem.set_u32(array + 0xc, 32);
    }
    let size = e.mem.u32(array + 8);
    let mut at = 0;
    while at < size && e.mem.i32(e.mem.u32(buffer + 4 * at)) < id {
        at += 1;
    }
    for index in (at..size).rev() {
        let moved = e.mem.u32(buffer + 4 * index);
        e.mem.set_u32(buffer + 4 * (index + 1), moved);
    }
    e.mem.set_u32(buffer + 4 * at, value);
    e.mem.set_u32(array + 8, size + 1);
}

fn give_trait(e: &mut Engine, tile: Ptr<Tile>, id: i32, value: f32) -> Ptr<TileValue> {
    let trait_value: Ptr<TileValue> = Ptr::new(e.mem.alloc(0x14));
    e.set(trait_value, TileValue::eIndex, id);
    e.set(trait_value, TileValue::pParent, tile);
    e.set(trait_value, TileValue::fValue, value);
    insert_value(e, tile.addr() + 0x10, trait_value.addr());
    trait_value
}

fn cstring(e: &mut Engine, text: &str) -> u32 {
    let block = e.mem.alloc(text.len() as u32 + 1);
    e.mem.set_cstr(block, text.as_bytes());
    block
}

fn string_at(e: &Engine, address: u32) -> String {
    String::from_utf8(e.mem.cstr(address)).unwrap()
}

fn add_child(e: &mut Engine, parent: Ptr<Tile>, child: Ptr<Tile>) {
    let list = parent.at(Tile::xChildren);
    let node = e.mem.alloc(12);
    let tail = e.get(list, NiTPointerList::m_pkTail);
    e.mem.set_u32(node + 4, tail);
    e.mem.set_u32(node + 8, child.addr());
    if tail == 0 {
        e.set(list, NiTPointerList::m_pkHead, node);
    } else {
        e.mem.set_u32(tail, node);
    }
    e.set(list, NiTPointerList::m_pkTail, node);
    let count = e.get(list, NiTPointerList::m_uiCount);
    e.set(list, NiTPointerList::m_uiCount, count + 1);
    e.set(child, Tile::pParent, parent);
}

fn typed_tile(e: &mut Engine, kind: u32) -> Ptr<Tile> {
    let vtable = 0x0400_0000 + kind * 0x20;
    let function = 0x0500_0000 + kind;
    e.put_vtable(vtable, &[0, 0, 0, function]);
    e.register_double(function, move |_, _| kind.into_ret());
    let tile: Ptr<Tile> = e.new_object();
    e.mem.set_u32(tile.addr(), vtable);
    tile
}

fn make_menu_tile(e: &mut Engine, depth: i32) -> (Ptr<Tile>, Ptr) {
    let tile = typed_tile(e, TYPE_MENU);
    let menu: Ptr = Ptr::new(e.mem.alloc(0x28));
    e.mem.set_i32(menu.addr() + 0x18, depth);
    e.mem.set_u32(tile.addr() + 0x3c, menu.addr());
    (tile, menu)
}

fn provide_text_table_words(e: &mut Engine) {
    for &(name, _) in TEXT_TABLE_ENTRIES {
        e.map(name, 1);
        e.mem.set_u8(name, b'x');
    }
}

fn chain(e: &mut Engine, traits: [[f32; 4]; 3]) -> [Ptr<Tile>; 3] {
    install_value_array_doubles(e);
    let tiles = [
        typed_tile(e, TYPE_RECT),
        typed_tile(e, TYPE_RECT),
        typed_tile(e, TYPE_RECT),
    ];
    add_child(e, tiles[0], tiles[1]);
    add_child(e, tiles[1], tiles[2]);
    for (tile, values) in tiles.iter().zip(traits) {
        for (id, value) in [TRAIT_X, TRAIT_Y, TRAIT_DEPTH, TRAIT_LOCUS]
            .into_iter()
            .zip(values)
        {
            give_trait(e, *tile, id, value);
        }
    }
    tiles
}

fn extra_data(e: &mut Engine, count: i32, tile: u32) -> u32 {
    let extra = e.mem.alloc(0x20);
    e.mem.set_i32(extra + 4, count);
    e.mem.set_u32(extra + 0xc, tile);
    e.put_vtable(0x0600_3000, &[0, 0x0600_3100]);
    e.mem.set_u32(extra, 0x0600_3000);
    extra
}

fn install_extra_data(e: &mut Engine, map: Vec<(u32, u32)>) {
    e.register_double(NI_OBJECT_GET_EXTRA_DATA, move |e, a| {
        assert_eq!(a[1], e.global::<u32>(TILE_EXTRA_DATA_KEY));
        map.iter()
            .find(|(node, _)| *node == a[0])
            .map_or(0, |(_, extra)| *extra)
            .into_ret()
    });

    e.register(NI_POINTER_ASSIGN, |e, a| {
        if a[1] != 0 {
            let count = e.mem.i32(a[1] + 4);
            e.mem.set_i32(a[1] + 4, count + 1);
        }
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
}

fn table_node(e: &mut Engine, next: u32, key: u32, value: i32) -> u32 {
    let node = e.mem.alloc(12);
    e.mem.set_u32(node, next);
    e.mem.set_u32(node + 4, key);
    e.mem.set_i32(node + 8, value);
    node
}

type Pair = (i32, String, i32, u32);

fn install_reader_doubles(e: &mut Engine) -> Rc<RefCell<Vec<Pair>>> {
    let pairs = Rc::new(RefCell::new(vec![]));
    let record = pairs.clone();
    e.register_double(TEMPLATE_ADD_PAIR, move |e, a| {
        record
            .borrow_mut()
            .push((a[1] as i32, string_at(e, a[2]), a[3] as i32, a[4]));
        Ret::default()
    });
    e.register(TEXT_TABLE_FIND, |e, a| {
        let id = match e.mem.cstr(a[1]).as_slice() {
            b"x" => TRAIT_X,
            b"y" => TRAIT_Y,
            b"width" => TRAIT_WIDTH,
            _ => return 0u32.into_ret(),
        };
        e.mem.set_i32(a[2], id);
        1u32.into_ret()
    });
    e.set_global(XML_ERROR_FLAG, 0u8);
    pairs
}

fn parse(e: &mut Engine, text: &str) -> (Vec<Pair>, Ptr<BuildStorage>) {
    let pairs = install_reader_doubles(e);
    let buffer = cstring(e, text);
    let path = cstring(e, "menu.xml");
    let storage: Ptr<BuildStorage> = e
        .call(
            0x00a0_1e20,
            &args![
                Ptr::<()>::new(path),
                Ptr::<()>::new(buffer),
                text.len() as u32
            ],
        )
        .ptr();
    let pairs = pairs.borrow().clone();
    (pairs, storage)
}

fn install_xml_files(
    e: &mut Engine,
    files: Vec<(&'static str, &'static str)>,
) -> Rc<RefCell<Vec<String>>> {
    let asked = Rc::new(RefCell::new(vec![]));
    let record = asked.clone();
    e.register_double(MENU_GET_XML, move |e, a| {
        let path = string_at(e, a[0]);
        record.borrow_mut().push(path.clone());
        let Some((_, text)) = files.iter().find(|(name, _)| *name == path) else {
            return 0u32.into_ret();
        };
        xml_storage(e, text).into_ret()
    });
    asked
}

fn xml_storage(e: &mut Engine, text: &str) -> u32 {
    let xml = e.mem.alloc(8);
    let data = cstring(e, text);
    e.mem.set_u32(xml, text.len() as u32);
    e.mem.set_u32(xml + 4, data);
    xml
}

fn install_string_doubles(e: &mut Engine, length_unknown: bool) {
    e.map(QUOTE_DELIMITER, 4);
    e.mem.set_cstr(QUOTE_DELIMITER, b"\"");
    e.mem.set_cstr(INCLUDE_TAG, b"<include");
    e.mem
        .set_cstr(PREFAB_PATH_FORMAT, br"Data\Menus\Prefabs\%s");
    e.register(STRSTR, |e, a| {
        let haystack = e.mem.cstr(a[0]);
        let needle = e.mem.cstr(a[1]);
        haystack
            .windows(needle.len())
            .position(|window| window == needle.as_slice())
            .map_or(0, |at| a[0] + at as u32)
            .into_ret()
    });
    e.register(STRTOK_S, |e, a| {
        let delimiters = e.mem.cstr(a[1]);
        let mut at = if a[0] != 0 { a[0] } else { e.mem.u32(a[2]) };
        while e.mem.u8(at) != 0 && delimiters.contains(&e.mem.u8(at)) {
            at += 1;
        }
        if e.mem.u8(at) == 0 {
            e.mem.set_u32(a[2], at);
            return 0u32.into_ret();
        }
        let start = at;
        while e.mem.u8(at) != 0 && !delimiters.contains(&e.mem.u8(at)) {
            at += 1;
        }
        if e.mem.u8(at) != 0 {
            e.mem.set_u8(at, 0);
            at += 1;
        }
        e.mem.set_u32(a[2], at);
        start.into_ret()
    });
    e.register_double(STRING_SET, move |e, a| {
        set_string(
            e,
            a[0],
            &if a[1] == 0 { vec![] } else { e.mem.cstr(a[1]) },
            length_unknown,
        );
        Ret::default()
    });
    e.register_double(STRING_APPEND, move |e, a| {
        if a[1] != 0 {
            let mut text = if e.mem.u32(a[0]) == 0 {
                vec![]
            } else {
                e.mem.cstr(e.mem.u32(a[0]))
            };
            text.extend(e.mem.cstr(a[1]));
            set_string(e, a[0], &text, length_unknown);
        }
        Ret::default()
    });
    e.register(STRING_FORMAT, |e, a| {
        assert_eq!(a[1], PREFAB_PATH_FORMAT);
        let mut text = b"Data\\Menus\\Prefabs\\".to_vec();
        text.extend(e.mem.cstr(a[2]));
        set_string(e, a[0], &text, false);
        Ret::default()
    });
}

fn set_string(e: &mut Engine, string: u32, text: &[u8], length_unknown: bool) {
    let old = e.mem.u32(string);
    if old != 0 {
        e.mem.free(old);
    }
    if text.is_empty() {
        e.mem.set_u32(string, 0);
        e.mem.set_u16(string + 4, 0);
        return;
    }
    let block = e.mem.alloc(text.len() as u32 + 1);
    e.mem.set_cstr(block, text);
    e.mem.set_u32(string, block);
    let length = if length_unknown {
        0xffff
    } else {
        text.len() as u16
    };
    e.mem.set_u16(string + 4, length);
}

fn push_list(e: &mut Engine, list: Ptr<NiTPointerList>, element: u32) {
    let node = e.mem.alloc(12);
    let tail = e.get(list, NiTPointerList::m_pkTail);
    e.mem.set_u32(node + 4, tail);
    e.mem.set_u32(node + 8, element);
    if tail == 0 {
        e.set(list, NiTPointerList::m_pkHead, node);
    } else {
        e.mem.set_u32(tail, node);
    }
    e.set(list, NiTPointerList::m_pkTail, node);
    let count = e.get(list, NiTPointerList::m_uiCount);
    e.set(list, NiTPointerList::m_uiCount, count + 1);
}

fn make_template(e: &mut Engine) -> Ptr<TileTemplate> {
    Ptr::new(e.mem.alloc(0x14))
}

fn add_item(
    e: &mut Engine,
    template: Ptr<TileTemplate>,
    command: i32,
    value: f32,
    text: &str,
    argument: u32,
) -> Ptr<TileTemplateItem> {
    let item: Ptr<TileTemplateItem> = Ptr::new(e.mem.alloc(0x18));
    e.set(item, TileTemplateItem::iCmd, command);
    e.set(item, TileTemplateItem::fVal, value);
    if !text.is_empty() {
        let string = cstring(e, text);
        e.mem.set_u32(item.addr() + 8, string);
        e.mem.set_u16(item.addr() + 0xc, text.len() as u16);
    }
    e.set(item, TileTemplateItem::u, argument);
    push_list(e, template.at(TileTemplate::xList), item.addr());
    item
}

fn record_value_calls(e: &mut Engine, addr: u32) -> Rc<RefCell<Vec<(i32, u32, u32)>>> {
    let calls = Rc::new(RefCell::new(vec![]));
    let record = calls.clone();
    e.register_double(addr, move |e, a| {
        record.borrow_mut().push((e.mem.i32(a[0]), a[1], a[2]));
        Ret::default()
    });
    calls
}

fn record_updates(e: &mut Engine) -> Rc<RefCell<Vec<(u32, u32)>>> {
    let updates = Rc::new(RefCell::new(vec![]));
    let record = updates.clone();
    e.register_double(TILE_ADD_NEEDS_UPDATE, move |_, a| {
        record.borrow_mut().push((a[0], a[1]));
        Ret::default()
    });
    updates
}

fn connect_template(e: &mut Engine, tile: Ptr<Tile>) -> Ptr<TileTemplate> {
    let template = make_template(e);
    add_item(e, template, TI_TILE_START, 0.0, "", tile.addr());
    template
}

fn menu_with_virtual_slot(e: &mut Engine) -> (Ptr, Rc<RefCell<Vec<Vec<u32>>>>) {
    let menu = Ptr::new(e.mem.alloc(0x28));
    e.put_vtable(0x0600_5000, &[0, 0x0600_5100]);
    e.mem.set_u32(menu.addr(), 0x0600_5000);
    let calls = Rc::new(RefCell::new(vec![]));
    let record = calls.clone();
    e.register_double(0x0600_5100, move |_, a| {
        record.borrow_mut().push(a.to_vec());
        Ret::default()
    });
    (menu, calls)
}

struct ReadSetup {
    parent: Ptr<Tile>,
    path: u32,
    menu: u32,
    storage: Rc<Cell<u32>>,
}

fn read_setup(e: &mut Engine, xml_text: &'static str) -> ReadSetup {
    install_value_array_doubles(e);
    install_xml_files(e, vec![("menu.xml", xml_text)]);
    install_reader_doubles(e);
    let parent = typed_tile(e, TYPE_RECT);
    let menu = e.mem.alloc(0x28);

    e.put_vtable(VTABLE_TILE_RECT, &[0, 0x0600_6000, 0, 0x0600_6100]);
    e.register(0x0600_6000, |_, _| Ret::default());
    e.register(0x0600_6100, |_, _| TYPE_MENU.into_ret());
    e.register_double(TILE_BASE_CONSTRUCT, move |e, a| {
        e.mem.set_u32(a[0] + 0x3c, menu);
        a[0].into_ret()
    });

    let storage = Rc::new(Cell::new(0));
    let made = storage.clone();
    e.register_double(BUILD_STORAGE_CONSTRUCT, move |e, a| {
        let template = make_template(e);
        add_item(e, template, TI_TILE_START, 901.0, "", 0);
        add_item(e, template, TI_TILE_END, 0.0, "", 0);
        e.mem.set_u32(a[0], template.addr());
        e.mem.set_u32(a[0] + 4, 0xcafe);
        made.set(a[0]);
        a[0].into_ret()
    });
    let path = cstring(e, "menu.xml");
    ReadSetup {
        parent,
        path,
        menu,
        storage,
    }
}

fn uio_storage(e: &mut Engine, a: &[u32]) -> Option<u32> {
    assert_eq!(e.mem.bytes(a[0], 9), b"menu.xml\0");
    let block = e.mem.alloc(0x14);
    Some(e.call(BUILD_STORAGE_CONSTRUCT, &args![block]).u32())
}

fn uio_kept(e: &mut Engine, a: &[u32]) -> Option<u32> {
    assert_eq!(e.mem.u8(a[1]), 0, "the byte starts cleared");
    e.mem.set_u8(a[1], 1);
    uio_storage(e, a)
}

fn provide_constants(e: &mut Engine) {
    for page in [
        0x0101_1000,
        0x0101_6000,
        0x0101_7000,
        0x0101_a000,
        0x0101_d000,
        0x0101_e000,
        0x0102_0000,
        0x0102_1000,
        0x0103_3000,
        0x0106_e000,
        0x0106_f000,
        0x0107_0000,
    ] {
        e.map(page, 0x1000);
    }
    e.set_global(ZERO, 0.0f64);
    e.set_global(ONE_DOUBLE, 1.0f64);
    e.set_global(HALF, 0.5f64);
    e.set_global(TWO, 2.0f64);
    e.set_global(THREE_DOUBLE, 3.0f64);
    e.set_global(THOUSAND, 1000.0f64);
    e.set_global(HUNDRED_DOUBLE, 100.0f64);
    e.set_global(HUNDRED_FLOAT, 100.0f32);
    e.set_global(TWO_FIFTY_FIVE_DOUBLE, 255.0f64);
    e.set_global(MINUS_ONE_DOUBLE, -1.0f64);
    e.set_global(MINUS_ONE, -1.0f32);
    e.set_global(ID_VALUE_110, 110.0f64);
    e.set_global(ID_VALUE_111, 111.0f64);
    e.set_global(STACKING_TYPE_102, 102.0f64);
    e.set_global(STACKING_TYPE_103, 103.0f64);
    e.set_global(STACKING_VALUE_6000, 6000.0f32);
    e.set_global(STACKING_VALUE_6001, 6001.0f32);
    e.set_global(DEPTH_SCALE, -0.008f64);
    e.set_global(FADE_RISE_END_DOUBLE, 0.16666f64);
    e.set_global(FADE_FALL_START_DOUBLE, 0.83334f64);
    e.set_global(FADE_RISE_END_FLOAT, 0.16666f32);
    e.set_global(FADE_FALL_START_FLOAT, 0.83334f32);
    e.set_global(HIGHLIGHT_RED, 0.545f32);
    e.set_global(HIGHLIGHT_ALPHA, 0.2f32);
    e.set_global(STD_STRING_NPOS, u32::MAX);
    e.mem.set_cstr(HIGHLIGHT_BOX_NAME, b"lb_highlight_box");
    e.mem.set_cstr(FORMAT_INTEGER, b"%d");
}

fn install_strcmp(e: &mut Engine) {
    e.register(STRCMP, |e, a| {
        let first = e.mem.cstr(a[0]);
        let second = e.mem.cstr(a[1]);
        (first.cmp(&second) as i32).into_ret()
    });
}

fn install_clock(e: &mut Engine) -> Rc<Cell<u32>> {
    let now = Rc::new(Cell::new(0));
    let seen = now.clone();
    e.register_double(TICK_COUNT_IMPORT, move |_, _| seen.get().into_ret());
    now
}

fn answer_float(e: &mut Engine, addr: u32, value: f32) {
    e.register_double(addr, move |_, _| value.into_ret());
}

fn make_model(e: &mut Engine, children: &[u32]) -> u32 {
    let node = e.mem.alloc(0xc0);
    let buffer = e.mem.alloc(4 * children.len().max(1) as u32);
    for (index, child) in children.iter().enumerate() {
        e.mem.set_u32(buffer + 4 * index as u32, *child);
    }
    e.mem.set_u32(node + 0xa0, buffer);
    e.mem.set_u16(node + 0xa6, children.len() as u16);
    e.mem.set_u16(node + 0xa8, children.len() as u16);
    node
}

fn action_vtable(e: &mut Engine, amount: f32, referenced: u32) -> u32 {
    let vtable = e.mem.alloc(8);
    e.mem.set_u32(vtable, 0x7000_0000 + vtable);
    e.mem.set_u32(vtable + 4, 0x7000_0004 + vtable);
    e.register_double(0x7000_0000 + vtable, move |_, _| amount.into_ret());
    e.register_double(0x7000_0004 + vtable, move |_, _| referenced.into_ret());
    vtable
}

fn make_action(e: &mut Engine, vtable: u32, kind: i32, next: u32) -> u32 {
    let action = e.mem.alloc(0x10);
    e.mem.set_u32(action, vtable);
    e.mem.set_i32(action + 4, kind);
    e.mem.set_u32(action + 8, next);
    action
}

fn deletable_tile(e: &mut Engine, log: &Rc<RefCell<Vec<(u32, u32)>>>) -> Ptr<Tile> {
    let vtable = e.mem.alloc(0x10);
    let function = 0x7100_0000 + vtable;
    e.mem.set_u32(vtable, function);
    let seen = log.clone();
    e.register_double(function, move |_, a| {
        seen.borrow_mut().push((a[0], a[1]));
        Ret::default()
    });
    let tile: Ptr<Tile> = e.new_object();
    e.mem.set_u32(tile.addr(), vtable);
    tile
}

type ColorCall = (u32, f32, [f32; 4]);

struct TileLog {
    make_node: Rc<Cell<u32>>,

    made: Rc<Cell<u32>>,

    colors: Rc<RefCell<Vec<ColorCall>>>,

    post_parses: Rc<RefCell<Vec<(i32, f32, u32)>>>,

    post_parse_answer: Rc<Cell<u32>>,
}

fn updating_tile(e: &mut Engine, kind: u32) -> (Ptr<Tile>, TileLog) {
    let vtable = e.mem.alloc(0x30);
    let base = 0x7200_0000 + vtable;
    for slot in [8u32, 0xc, 0x18, 0x24] {
        e.mem.set_u32(vtable + slot, base + slot);
    }
    let log = TileLog {
        make_node: Rc::new(Cell::new(1)),
        made: Rc::new(Cell::new(0)),
        colors: Rc::new(RefCell::new(vec![])),
        post_parses: Rc::new(RefCell::new(vec![])),
        post_parse_answer: Rc::new(Cell::new(1)),
    };
    let (answer, made) = (log.make_node.clone(), log.made.clone());
    e.register_double(base + 8, move |_, _| {
        made.set(made.get() + 1);
        answer.get().into_ret()
    });
    e.register_double(base + 0xc, move |_, _| kind.into_ret());
    let (post_parses, answer) = (log.post_parses.clone(), log.post_parse_answer.clone());
    e.register_double(base + 0x18, move |_, a| {
        post_parses
            .borrow_mut()
            .push((a[1] as i32, f32::from_bits(a[2]), a[3]));
        answer.get().into_ret()
    });
    let colors = log.colors.clone();
    e.register_double(base + 0x24, move |e, a| {
        let rgba = [
            e.mem.f32(a[3]),
            e.mem.f32(a[3] + 4),
            e.mem.f32(a[3] + 8),
            e.mem.f32(a[3] + 12),
        ];
        colors.borrow_mut().push((a[1], f32::from_bits(a[2]), rgba));
        Ret::default()
    });
    let tile: Ptr<Tile> = e.new_object();
    e.mem.set_u32(tile.addr(), vtable);
    (tile, log)
}

fn dirty_list_with(e: &mut Engine, tiles: Vec<Ptr<Tile>>) {
    e.mem.set_u32(DIRTY_TILES_LIST + 8, tiles.len() as u32);
    let mut queue = std::collections::VecDeque::from(tiles);
    e.register_double(LIST_REMOVE_HEAD, move |e, _| {
        let count = e.mem.u32(DIRTY_TILES_LIST + 8);
        e.mem.set_u32(DIRTY_TILES_LIST + 8, count - 1);
        queue.pop_front().map_or(0, |tile| tile.addr()).into_ret()
    });
}

fn hibernating_list_with(e: &mut Engine, tiles: &[Ptr<Tile>]) {
    let nodes: Vec<u32> = tiles.iter().map(|_| e.mem.alloc(12)).collect();
    for (index, tile) in tiles.iter().enumerate() {
        e.mem.set_u32(nodes[index] + 8, tile.addr());
        if let Some(next) = nodes.get(index + 1) {
            e.mem.set_u32(nodes[index], *next);
        }
    }
    e.mem
        .set_u32(HIBERNATING_TILES_LIST, nodes.first().copied().unwrap_or(0));
    e.mem
        .set_u32(HIBERNATING_TILES_LIST + 8, tiles.len() as u32);
    e.register_double(LIST_REMOVE_NODE, |e, a| {
        let node = e.mem.u32(a[1]);
        let next = e.mem.u32(node);
        e.mem.set_u32(a[1], next);
        e.mem.u32(node + 8).into_ret()
    });
}

fn give_string(e: &mut Engine, tile: Ptr<Tile>, id: i32, text: &str) -> Ptr<TileValue> {
    let value = give_trait(e, tile, id, 0.0);
    let string = cstring(e, text);
    e.set(value, TileValue::strValue, Ptr::new(string));
    value
}

fn record_float_sets(e: &mut Engine) -> Rc<RefCell<Vec<(i32, f32, u32)>>> {
    let sets = Rc::new(RefCell::new(vec![]));
    let seen = sets.clone();
    e.register_double(VALUE_SET_FLOAT, move |e, a| {
        seen.borrow_mut()
            .push((e.mem.i32(a[0]), f32::from_bits(a[1]), a[2]));
        Ret::default()
    });
    sets
}

fn install_point_math(e: &mut Engine) {
    fn read(e: &Engine, at: u32, count: u32) -> Vec<f32> {
        (0..count).map(|index| e.mem.f32(at + 4 * index)).collect()
    }
    e.register(MATRIX_TIMES_POINT, |e, a| {
        let (m, v) = (read(e, a[0], 9), read(e, a[2], 3));
        for row in 0..3 {
            let value = m[row * 3] * v[0] + m[row * 3 + 1] * v[1] + m[row * 3 + 2] * v[2];
            e.mem.set_f32(a[1] + 4 * row as u32, value);
        }
        a[1].into_ret()
    });
    e.register(POINT_ADD, |e, a| {
        let (x, y) = (read(e, a[0], 3), read(e, a[2], 3));
        for axis in 0..3 {
            e.mem.set_f32(a[1] + 4 * axis as u32, x[axis] + y[axis]);
        }
        a[1].into_ret()
    });
    e.register(POINT_SUBTRACT, |e, a| {
        let (x, y) = (read(e, a[0], 3), read(e, a[2], 3));
        for axis in 0..3 {
            e.mem.set_f32(a[1] + 4 * axis as u32, x[axis] - y[axis]);
        }
        a[1].into_ret()
    });
}

fn install_node_allocation(e: &mut Engine) {
    e.register(LIST_NEW_NODE, |e, _| e.mem.alloc(12).into_ret());
}

fn colored_tile(e: &mut Engine) -> (Ptr<Tile>, TileLog) {
    let (tile, log) = updating_tile(e, TYPE_RECT);
    give_trait(e, tile, TRAIT_ALPHA, 127.5);
    give_trait(e, tile, TRAIT_RED, 255.0);
    give_trait(e, tile, TRAIT_GREEN, 51.0);
    give_trait(e, tile, TRAIT_BLUE, 0.0);
    e.set(tile, Tile::uiFlags, UPDATE_COLOR);
    (tile, log)
}

struct ImageParts {
    tile: Ptr<Tile>,
    data: u32,
    vertices: u32,
    coordinates: u32,
    property: u32,
    geometry: u32,
}

fn image_tile(e: &mut Engine, flags: u32, data_flags: u16) -> ImageParts {
    let (tile, _) = updating_tile(e, TYPE_IMAGE);
    let vertices = e.mem.alloc(48);
    let coordinates = e.mem.alloc(32);
    let data = e.mem.alloc(0x40);
    e.mem.set_u16(data + 8, 4);
    e.mem.set_u16(data + 0xe, data_flags);
    e.mem.set_u32(data + 0x20, vertices);
    e.mem.set_u32(data + 0x2c, coordinates);

    let geometry = e.mem.alloc(0xc0);
    let vtable = e.mem.alloc(0x30);
    e.mem.set_u32(vtable + 0x1c, 0x7500_0000);
    e.register_double(0x7500_0000, |_, a| a[0].into_ret());
    e.mem.set_u32(geometry, vtable);
    e.mem.set_u32(geometry + 0xb8, data);

    let texture = e.mem.alloc(0x20);
    let texture_vtable = e.mem.alloc(0xa0);
    e.mem.set_u32(texture_vtable + 0x94, 0x7500_0094);
    e.mem.set_u32(texture_vtable + 0x98, 0x7500_0098);
    e.register_double(0x7500_0094, |_, _| 128u32.into_ret());
    e.register_double(0x7500_0098, |_, _| 64u32.into_ret());
    e.mem.set_u32(texture, texture_vtable);
    let property = e.mem.alloc(0xb0);
    e.mem.set_u32(property + 0x60, texture);
    e.register_double(NI_OBJECT_GET_PROPERTY, move |_, a| {
        if a[1] == 3 {
            property.into_ret()
        } else {
            0u32.into_ret()
        }
    });
    let model = make_model(e, &[geometry]);
    e.set(tile, Tile::spModel, Ptr::new(model));
    e.set(tile, Tile::uiFlags, flags);
    ImageParts {
        tile,
        data,
        vertices,
        coordinates,
        property,
        geometry,
    }
}

fn cached_atlas_entry(
    e: &mut Engine,
    atlas: &str,
    subtexture: &str,
    texture: &str,
    rect: [f32; 4],
) -> u32 {
    let entry = e.mem.alloc(0x28);
    let atlas = cstring(e, atlas);
    let subtexture = cstring(e, subtexture);
    let texture = cstring(e, texture);
    e.mem.set_u32(entry, atlas);
    e.mem.set_u32(entry + 8, subtexture);
    e.mem.set_u32(entry + 0x10, texture);
    for (slot, value) in rect.iter().enumerate() {
        e.mem.set_f32(entry + 0x18 + 4 * slot as u32, *value);
    }
    let node = e.mem.alloc(8);
    e.mem.set_u32(node, entry);

    e.mem.set_u32(TEXTURE_ENTRY_LIST, entry);
    e.mem.set_u32(TEXTURE_ENTRY_LIST + 4, 0);
    entry
}

fn scissor_scene(e: &mut Engine) -> (Ptr<Tile>, Ptr<Tile>) {
    provide_constants(e);
    install_value_array_doubles(e);
    answer_float(e, SCREEN_REAL_WIDTH, 1920.0);
    answer_float(e, SCREEN_REAL_HEIGHT, 1080.0);
    answer_float(e, SCREEN_WIDTH, 1280.0);
    answer_float(e, SCREEN_HEIGHT, 720.0);
    let root = typed_tile(e, TYPE_RECT);
    let (menu_tile, _) = make_menu_tile(e, 0);
    add_child(e, root, menu_tile);
    let (tile, _) = updating_tile(e, TYPE_RECT);
    add_child(e, menu_tile, tile);
    (menu_tile, tile)
}

fn clipped_child(e: &mut Engine, parent: Ptr<Tile>, property: u32) -> Ptr<Tile> {
    let child = typed_tile(e, TYPE_RECT);
    add_child(e, parent, child);
    give_trait(e, child, TRAIT_CLIPS, 1.0);
    let model = make_model(e, &[0x1234_0000 + property]);
    e.set(child, Tile::spModel, Ptr::new(model));
    e.register_double(NI_OBJECT_GET_PROPERTY, move |_, a| {
        if a[1] == 3 {
            property.into_ret()
        } else {
            0u32.into_ret()
        }
    });
    child
}

fn install_simple_list_doubles(e: &mut Engine) {
    e.register(FADE_LIST_ADD_HEAD, |e, a| {
        let item = e.mem.u32(a[1]);
        if item == 0 {
            return Ret::default();
        }
        if e.mem.u32(a[0]) == 0 {
            e.mem.set_u32(a[0], item);
        } else {
            let node = e.mem.alloc(8);
            let (head_item, head_next) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
            e.mem.set_u32(node, head_item);
            e.mem.set_u32(node + 4, head_next);
            e.mem.set_u32(a[0] + 4, node);
            e.mem.set_u32(a[0], item);
        }
        Ret::default()
    });
    e.register(FADE_LIST_REMOVE, |e, a| {
        let item = e.mem.u32(a[1]);
        if item == 0 || (e.mem.u32(a[0]) == 0 && e.mem.u32(a[0] + 4) == 0) {
            return Ret::default();
        }
        let (mut previous, mut node) = (a[0], a[0]);
        while node != 0 && e.mem.u32(node) != item {
            previous = node;
            node = e.mem.u32(node + 4);
        }
        if node == 0 {
            return Ret::default();
        }
        if node == a[0] {
            let next = e.mem.u32(node + 4);
            if next == 0 {
                e.mem.set_u32(node, 0);
            } else {
                let (next_item, next_next) = (e.mem.u32(next), e.mem.u32(next + 4));
                e.mem.set_u32(node, next_item);
                e.mem.set_u32(node + 4, next_next);
                e.mem.free(next);
            }
        } else {
            let next = e.mem.u32(node + 4);
            e.mem.set_u32(previous + 4, next);
            e.mem.free(node);
        }
        Ret::default()
    });
    e.register(SIMPLE_LIST_REMOVE_ALL, |e, a| {
        let mut node = e.mem.u32(a[0] + 4);
        while node != 0 {
            let next = e.mem.u32(node + 4);
            e.mem.free(node);
            node = next;
        }
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, 0);
        Ret::default()
    });
}

fn add_fade(
    e: &mut Engine,
    tile: Ptr<Tile>,
    trait_id: i32,
    range: (f32, f32),
    duration_millis: f32,
    kind: i32,
) -> u32 {
    let control = e.mem.alloc(0x1c);
    e.mem.set_f32(control, range.0);
    e.mem.set_f32(control + 4, range.1);
    e.mem.set_f32(control + 0xc, duration_millis);
    e.mem.set_i32(control + 0x10, trait_id);
    e.mem.set_u32(control + 0x14, tile.addr());
    e.mem.set_i32(control + 0x18, kind);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), control);
        e.call(FADE_LIST_ADD_HEAD, &args![FADE_CONTROLS_LIST, slot]);
    });
    control
}

fn install_flash_traits(e: &mut Engine) {
    e.mem.set_cstr(FLASH_COUNT_NAME, b"_FlashCount");
    e.mem.set_cstr(TOTAL_FLASH_COUNT_NAME, b"_TotalFlashCount");
    e.register(TEXT_TABLE_FIND, |e, a| {
        let id = match e.mem.cstr(a[1]).as_slice() {
            b"_FlashCount" => 10001,
            b"_TotalFlashCount" => 10002,
            _ => return 0u32.into_ret(),
        };
        e.mem.set_i32(a[2], id);
        1u32.into_ret()
    });
}

fn install_ni_pointer_assign(e: &mut Engine) {
    e.register(NI_POINTER_ASSIGN, |e, a| {
        let old = e.mem.u32(a[0]);
        if a[1] != 0 {
            let count = e.mem.i32(a[1] + 4) + 1;
            e.mem.set_i32(a[1] + 4, count);
        }
        e.mem.set_u32(a[0], a[1]);
        if old != 0 {
            let count = e.mem.i32(old + 4) - 1;
            e.mem.set_i32(old + 4, count);
            if count == 0 {
                e.vcall(old, 4, &[]);
            }
        }
        Ret::default()
    });
}

fn link_scene(e: &mut Engine) -> [Ptr<Tile>; 5] {
    provide_constants(e);
    install_value_array_doubles(e);
    install_strcmp(e);
    let root = typed_tile(e, TYPE_RECT);

    let kind = typed_tile(e, TYPE_MENU);
    let vtable = e.mem.u32(kind.addr());
    let menu_tile: Ptr<Tile> = Ptr::new(e.mem.alloc(0x50));
    e.mem.set_u32(menu_tile.addr(), vtable);
    let menu = e.mem.alloc(0x28);
    e.mem.set_u32(menu_tile.addr() + 0x3c, menu);
    e.mem.set_u32(menu + 4, 0xabcd);
    add_child(e, root, menu_tile);
    let parent = typed_tile(e, TYPE_RECT);
    let first = typed_tile(e, TYPE_RECT);
    let second = typed_tile(e, TYPE_RECT);
    add_child(e, menu_tile, parent);
    add_child(e, parent, first);
    add_child(e, parent, second);
    for (tile, name) in [(parent, "a"), (first, "b"), (second, "Somewhere")] {
        let text = cstring(e, name);
        e.mem.set_u32(tile.addr() + 0x20, text);
    }
    e.register(TEXT_TABLE_FIND, |e, a| {
        let code = match e.mem.cstr(a[1]).as_slice() {
            b"parent" => LINK_PARENT,
            b"self" => LINK_SELF,
            b"sibling" => LINK_SIBLING,
            b"child" => LINK_CHILD,
            b"root" => LINK_MENUS_ROOT,
            b"special" => LINK_00706CF0,
            b"menu" => LINK_MENU,
            b"grandparent" => LINK_GRANDPARENT,
            _ => return 0u32.into_ret(),
        };
        e.mem.set_i32(a[2], code);
        1u32.into_ret()
    });
    e.register_double(INTERFACE_GET_MENUS_ROOT, move |_, _| root.addr().into_ret());
    e.register(INTERFACE_00706CF0, |_, _| 0x77u32.into_ret());
    [root, menu_tile, parent, first, second]
}

fn find(e: &mut Engine, tile: Ptr<Tile>, path: &str) -> u32 {
    let text = cstring(e, path);
    e.call(0x00a0_8b20, &args![tile, text]).ptr::<()>().addr()
}

struct AtlasDoubles {
    opened: Rc<RefCell<Vec<String>>>,

    lines: Rc<RefCell<std::collections::VecDeque<String>>>,

    strings: Rc<RefCell<Vec<(u32, String)>>>,

    deleted: Rc<RefCell<Vec<u32>>>,

    opens: Rc<Cell<bool>>,
}

fn text_of(e: &Engine, string: u32) -> String {
    let (buffer, length) = (e.mem.u32(string + 4), e.mem.u32(string + 0x14));
    String::from_utf8(e.mem.bytes(buffer, length)).unwrap()
}

fn set_text(e: &mut Engine, string: u32, text: &[u8]) {
    let buffer = e.mem.alloc(text.len() as u32 + 1);
    e.mem.write(buffer, text);
    e.mem.set_u32(string + 4, buffer);
    e.mem.set_u32(string + 0x14, text.len() as u32);
    e.mem.set_u32(string + 0x18, 0x1f);
}

fn install_atlas_doubles(e: &mut Engine, lines: &[&str]) -> AtlasDoubles {
    provide_constants(e);
    install_strcmp(e);
    install_simple_list_doubles(e);
    e.mem.set_cstr(TEXTURE_DIRECTORY, b"Data\\Textures\\");
    e.mem.set_cstr(ATLAS_DELIMITERS, b" ,\t");
    e.mem.set_cstr(ATLAS_DELIMITERS_NO_TAB, b" ,");
    e.register(STRRCHR, |e, a| {
        let text = e.mem.cstr(a[0]);
        text.iter()
            .rposition(|&byte| byte as u32 == a[1])
            .map_or(0, |at| a[0] + at as u32)
            .into_ret()
    });
    let saved = Rc::new(Cell::new(0u32));
    e.register_double(STRTOK, move |e, a| {
        let delimiters = e.mem.cstr(a[1]);
        let mut at = if a[0] != 0 { a[0] } else { saved.get() };
        if at == 0 {
            return 0u32.into_ret();
        }
        while e.mem.u8(at) != 0 && delimiters.contains(&e.mem.u8(at)) {
            at += 1;
        }
        if e.mem.u8(at) == 0 {
            saved.set(0);
            return 0u32.into_ret();
        }
        let start = at;
        while e.mem.u8(at) != 0 && !delimiters.contains(&e.mem.u8(at)) {
            at += 1;
        }
        if e.mem.u8(at) != 0 {
            e.mem.set_u8(at, 0);
            at += 1;
        }
        saved.set(at);
        start.into_ret()
    });
    e.register(STD_STRING_TIDY, |e, a| {
        set_text(e, a[0], b"");
        Ret::default()
    });
    e.register(STD_STRING_ASSIGN, |e, a| {
        let text = e.mem.bytes(a[1], a[2]);
        set_text(e, a[0], &text);
        Ret::default()
    });
    e.register(STD_STRING_RFIND, |e, a| {
        let text = text_of(e, a[0]).into_bytes();
        let wanted = e.mem.u8(a[1]);
        text.iter()
            .rposition(|&byte| byte == wanted)
            .map_or(u32::MAX, |at| at as u32)
            .into_ret()
    });
    e.register(STD_STRING_SUBSTR, |e, a| {
        let text = text_of(e, a[0]).into_bytes();
        let end = text.len().min(a[2] as usize + a[3] as usize);
        set_text(e, a[1], &text[a[2] as usize..end]);
        a[1].into_ret()
    });
    e.register(STD_STRING_ASSIGN_STRING, |e, a| {
        let text = text_of(e, a[1]).into_bytes();
        set_text(e, a[0], &text[a[2] as usize..]);
        Ret::default()
    });
    e.register(STD_STRING_APPEND, |e, a| {
        let mut text = text_of(e, a[0]).into_bytes();
        text.extend(e.mem.bytes(a[1], a[2]));
        set_text(e, a[0], &text);
        Ret::default()
    });
    e.register(TEXTURE_ATLAS_ENTRY_CONSTRUCT, |_, a| a[0].into_ret());
    let doubles = AtlasDoubles {
        opened: Rc::new(RefCell::new(vec![])),
        lines: Rc::new(RefCell::new(
            lines.iter().map(|line| line.to_string()).collect(),
        )),
        strings: Rc::new(RefCell::new(vec![])),
        deleted: Rc::new(RefCell::new(vec![])),
        opens: Rc::new(Cell::new(true)),
    };
    let seen = doubles.strings.clone();
    e.register_double(STRING_SET, move |e, a| {
        e.mem.set_u32(a[0], a[1]);
        if a[1] != 0 {
            seen.borrow_mut()
                .push((a[0], String::from_utf8(e.mem.cstr(a[1])).unwrap()));
        }
        Ret::default()
    });

    let file_vtable = e.mem.alloc(0x40);
    e.mem.set_u32(file_vtable, 0x7a00_0000);
    e.mem.set_u32(file_vtable + 0x20, 0x7a00_0020);
    e.mem.set_u32(file_vtable + 0x34, 0x7a00_0034);
    let file = e.mem.alloc(0x10);
    e.mem.set_u32(file, file_vtable);
    let (opened, opens) = (doubles.opened.clone(), doubles.opens.clone());
    e.register_double(FILE_FINDER_GET_FILE, move |e, a| {
        opened
            .borrow_mut()
            .push(String::from_utf8(e.mem.cstr(a[0])).unwrap());
        file.into_ret()
    });
    let opens_now = opens.clone();
    e.register_double(0x7a00_0020, move |_, _| opens_now.get().into_ret());
    let remaining = doubles.lines.clone();
    e.register_double(0x7a00_0034, move |e, a| {
        let Some(line) = remaining.borrow_mut().pop_front() else {
            return 0u32.into_ret();
        };
        e.mem.set_cstr(a[1], line.as_bytes());
        1u32.into_ret()
    });
    let seen = doubles.deleted.clone();
    e.register_double(0x7a00_0000, move |_, a| {
        seen.borrow_mut().push(a[0]);
        Ret::default()
    });
    doubles
}

pub(super) fn pair_engine(e: &mut Engine) -> (Ptr<TileTemplate>, Ptr<BuildStorage>) {
    tile_engine(e, 0x00a0_a410);
    install_strcmp(e);
    for page in [0x0101_1000, 0x0107_3000, 0x0109_b000] {
        e.map(page, 0x1000);
    }
    for (address, value) in [
        (TEMPLATE_MARKER_VALUE, 999.0f64),
        (TILE_TYPE_FIRST_DOUBLE, 901.0),
        (TILE_TYPE_LAST_DOUBLE, 908.0),
        (TRAIT_ID_FIRST_DOUBLE, 4001.0),
        (TRAIT_ID_LAST_DOUBLE, 4125.0),
        (ACTION_ID_FIRST_DOUBLE, 2000.0),
        (ACTION_ID_LAST_DOUBLE, 2025.0),
        (NO_TRAIT_VALUE, -2147483648.0),
    ] {
        e.set_global(address, value);
    }
    e.set_global(NO_VALUE_FLOAT, -2147483648.0f32);
    e.register(STRING_SET, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register(STRING_ASSIGN, |e, a| {
        let text = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], text);
        Ret::default()
    });
    e.register(LIST_NEW_NODE, |e, _| e.mem.alloc(12).into_ret());
    e.register(TEMPLATE_LIST_ADD_NODE_TAIL, |e, a| {
        let (list, node) = (a[0], a[1]);
        let tail = e.mem.u32(list + 4);
        e.mem.set_u32(node, 0);
        e.mem.set_u32(node + 4, tail);
        if tail == 0 {
            e.mem.set_u32(list, node);
        } else {
            e.mem.set_u32(tail, node);
        }
        e.mem.set_u32(list + 4, node);
        let count = e.mem.u32(list + 8);
        e.mem.set_u32(list + 8, count + 1);
        Ret::default()
    });
    e.register(TEMPLATE_LIST_POP_TAIL, |e, a| {
        let list = a[0];
        let tail = e.mem.u32(list + 4);
        let previous = e.mem.u32(tail + 4);
        e.mem.set_u32(list + 4, previous);
        if previous == 0 {
            e.mem.set_u32(list, 0);
        } else {
            e.mem.set_u32(previous, 0);
        }
        let count = e.mem.u32(list + 8);
        e.mem.set_u32(list + 8, count - 1);
        e.mem.u32(tail + 8).into_ret()
    });
    e.register(TEMPLATE_LIST_POP_HEAD, |e, a| {
        let list = a[0];
        let head = e.mem.u32(list);
        let next = e.mem.u32(head);
        e.mem.set_u32(list, next);
        if next == 0 {
            e.mem.set_u32(list + 4, 0);
        } else {
            e.mem.set_u32(next + 4, 0);
        }
        let count = e.mem.u32(list + 8);
        e.mem.set_u32(list + 8, count - 1);
        e.mem.u32(head + 8).into_ret()
    });
    e.register(TEMPLATE_ITEM_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u32(a[0] + 4, a[2]);
        e.mem.set_u32(a[0] + 8, a[3]);
        e.mem.set_u32(a[0] + 0x10, a[4]);
        e.mem.set_u32(a[0] + 0x14, a[5]);
        a[0].into_ret()
    });
    e.register(SSCANF, |e, a| match string_at(e, a[0]).parse::<f32>() {
        Ok(number) => {
            e.mem.set_f32(a[2], number);
            1u32.into_ret()
        }
        Err(_) => 0u32.into_ret(),
    });
    e.register(TEXT_TABLE_FIND, |e, a| {
        let id = match e.mem.cstr(a[1]).as_slice() {
            b"alpha" => TRAIT_ALPHA,
            b"act" => 2001,
            b"bad" => 3000,
            b"_user" => 10005,
            _ => return 0u32.into_ret(),
        };
        e.mem.set_i32(a[2], id);
        1u32.into_ret()
    });

    e.register(NI_FIXED_STRING_CREATE, |e, a| {
        let text = e.mem.cstr(a[0]);
        let block = e.mem.alloc(8 + text.len() as u32 + 1);
        e.mem.set_u32(block, 1);
        e.mem.set_cstr(block + 8, &text);
        (block + 8).into_ret()
    });
    e.register(TEMPLATE_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u32(a[0] + 4, a[2]);
        a[0].into_ret()
    });
    e.register(SUB_TEMPLATE_LIST_ADD_HEAD, |e, a| {
        let (list, template) = (a[0], e.mem.u32(a[1]));
        let old_item = e.mem.u32(list);
        if old_item != 0 {
            let node = e.mem.alloc(8);
            let old_next = e.mem.u32(list + 4);
            e.mem.set_u32(node, old_item);
            e.mem.set_u32(node + 4, old_next);
            e.mem.set_u32(list + 4, node);
        }
        e.mem.set_u32(list, template);
        Ret::default()
    });
    let empty = e.mem.alloc(8);
    e.set_global(EMPTY_FIXED_STRING, empty);
    let storage: Ptr<BuildStorage> = e.new_object();
    let template: Ptr<TileTemplate> = e.new_object();
    e.set(template, TileTemplate::pParent, storage);
    e.set(storage, BuildStorage::pTemplate, template);
    (template, storage)
}

fn extra_for(e: &mut Engine, node: u32, extra: u32) {
    e.register_double(NI_OBJECT_GET_EXTRA_DATA, move |_, a| {
        if a[0] == node {
            extra.into_ret()
        } else {
            0u32.into_ret()
        }
    });
}

fn model_with_shape(e: &mut Engine) -> (u32, u32, u32) {
    let model = e.mem.alloc(0xb0);
    let shape = e.mem.alloc(0x40);
    let children = e.mem.alloc(8);
    e.mem.set_u32(children, shape);
    e.mem.set_u32(model + 0xa0, children);
    e.mem.set_u16(model + 0xa6, 1);
    let property = e.mem.alloc(0x80);
    e.register_double(NI_OBJECT_GET_PROPERTY, move |_, a| {
        assert_eq!((a[0], a[1]), (shape, 3));
        property.into_ret()
    });
    (model, shape, property)
}

fn releasing_tile(e: &mut Engine, kind: u32, log: &Rc<RefCell<Vec<u32>>>) -> Ptr<Tile> {
    let vtable = e.mem.alloc(0x40);
    let base = 0x7300_0000 + vtable;
    e.mem.set_u32(vtable + 0xc, base + 0xc);
    e.mem.set_u32(vtable + 0x1c, base + 0x1c);
    e.register_double(base + 0xc, move |_, _| kind.into_ret());
    let seen = log.clone();
    e.register_double(base + 0x1c, move |_, a| {
        seen.borrow_mut().push(a[0]);
        Ret::default()
    });
    let tile: Ptr<Tile> = e.new_object();
    e.mem.set_u32(tile.addr(), vtable);
    tile
}

fn tile_with_color(e: &mut Engine, color: f32) -> Ptr<Tile> {
    let tile = typed_tile(e, TYPE_RECT);
    give_trait(e, tile, TRAIT_SYSTEM_COLOR, color);
    tile
}

const MAP_VTABLE: u32 = 0x0600_5000;

fn batch4_engine(e: &mut Engine, target: u32) {
    tile_engine(e, target);
    for page in [0x0109_b000, 0x0101_7000] {
        e.map(page, 0x1000);
    }
    e.set_global(STD_STRING_NPOS, u32::MAX);
    e.register(MEMMOVE, |e, a| {
        let data = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &data);
        a[0].into_ret()
    });
    e.register(MEMCMP, |e, a| {
        let (left, right) = (e.mem.bytes(a[0], a[2]), e.mem.bytes(a[1], a[2]));
        (left.cmp(&right) as i32).into_ret()
    });
    e.register(MEMSET, |e, a| {
        e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
        a[0].into_ret()
    });
    e.register(STRICMP, |e, a| {
        let left = e.mem.cstr(a[0]).to_ascii_lowercase();
        let right = e.mem.cstr(a[1]).to_ascii_lowercase();
        (left.cmp(&right) as i32).into_ret()
    });
    e.register(TOLOWER, |_, a| (a[0] as u8).to_ascii_lowercase().into_ret());
    e.register(ALLOC_BYTES, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(LIST_NEW_NODE, |e, _| zeroed_block(e, 12).into_ret());
}

fn zeroed_block(e: &mut Engine, size: u32) -> u32 {
    let block = e.mem.alloc(size.max(1));
    e.mem.write(block, &vec![0; size.max(1) as usize]);
    block
}

fn install_map_vtable(e: &mut Engine) {
    e.put_vtable(
        MAP_VTABLE,
        &[0, 0x0600_5104, 0x0600_5108, 0x0600_510c, 0, 0x0600_5114],
    );
    e.register(0x0600_5104, |e, a| {
        let buckets = e.mem.u32(a[0] + 4);
        (a[1] % buckets).into_ret()
    });
    e.register(0x0600_5108, |_, a| {
        ((a[1] & 0xff) == (a[2] & 0xff)).into_ret()
    });
    e.register(0x0600_510c, |e, a| {
        e.mem.set_u32(a[1] + 4, a[2]);
        e.mem.set_u32(a[1] + 8, a[3]);
        Ret::default()
    });
    e.register(0x0600_5114, |e, _| zeroed_block(e, 12).into_ret());
}

fn make_map(e: &mut Engine, buckets: u32, copy_keys: bool) -> Ptr<NiTPointerMap> {
    let map = zeroed_block(e, 0x14);
    let table = zeroed_block(e, buckets * 4);
    e.mem.set_u32(map, MAP_VTABLE);
    e.mem.set_u32(map + 4, buckets);
    e.mem.set_u32(map + 8, table);
    e.mem.set_u8(map + 0x10, copy_keys as u8);
    Ptr::new(map)
}

fn make_simple_list(e: &mut Engine, items: &[u32]) -> Ptr<BSSimpleList> {
    let head = zeroed_block(e, 8);
    let mut tail = head;
    for (index, item) in items.iter().enumerate() {
        let node = if index == 0 { head } else { zeroed_block(e, 8) };
        e.mem.set_u32(node, *item);
        if index > 0 {
            e.mem.set_u32(tail + 4, node);
        }
        tail = node;
    }
    Ptr::new(head)
}
pub(super) fn check(diff: Diff) -> Diff {
    diff.control_words(&[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f])
        .family_with_doubles(&leaf::LEAVES)
        .family_with_doubles(&DISPATCH)
        .family_with_doubles(&engine_typed::archives::ARCHIVES)
        .family_with_doubles(&engine_typed::audio::AUDIO)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::draw_f::DRAW_F)
        .family_with_doubles(&engine_typed::extra_data::EXTRA_DATA)
        .family_with_doubles(&engine_typed::facegen::FACEGEN)
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family_with_doubles(&engine_typed::game_update::GAME_UPDATE)
        .family_with_doubles(&engine_typed::garbage::GARBAGE)
        .family_with_doubles(&engine_typed::geometry::GEOMETRY)
        .family_with_doubles(&engine_typed::interface::INTERFACE)
        .family_with_doubles(&engine_typed::magic::MAGIC)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::particles::PARTICLES)
        .family_with_doubles(&engine_typed::pathing::PATHING)
        .family_with_doubles(&engine_typed::render::RENDER)
        .family_with_doubles(&engine_typed::scene::SCENE)
        .family_with_doubles(&engine_typed::shader::SHADER)
}
#[test]
fn destructor() {
    Diff::new(entry!(0x009f_f340, tile_graph::destructor(Ptr<Tile>)))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x009f_f340);
            let tile = typed_tile(e, TYPE_RECT);
            e.set(
                tile,
                Tile::uiFlags,
                FLAG_RELEASED | FLAG_DIRTY | FLAG_HIBERNATED | FLAG_PROMOTED,
            );

            let model = e.mem.alloc(0x20);
            e.mem.set_u32(model + 4, 1);
            e.put_vtable(0x0600_0000, &[0, 0x0600_1000]);
            e.mem.set_u32(model, 0x0600_0000);
            let destroyed = Rc::new(Cell::new(0));
            let seen = destroyed.clone();
            e.register_double(0x0600_1000, move |_, a| {
                seen.set(a[0]);
                Ret::default()
            });
            e.set(tile, Tile::spModel, Ptr::new(model));
            e.set_global(HIBERNATING_TILE_COUNT, 5u32);
            e.register(LIST_REMOVE_ITEM, |_, _| 1u32.into_ret());

            args![tile].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_f340, tile_graph::destructor(Ptr<Tile>)))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x009f_f340);
            let tile = typed_tile(e, TYPE_RECT);
            e.set(tile, Tile::uiFlags, FLAG_RELEASED | FLAG_HIBERNATED);
            e.set_global(HIBERNATING_TILE_COUNT, 5u32);
            e.register(LIST_REMOVE_ITEM, |_, _| 0u32.into_ret());
            args![tile].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_f340, tile_graph::destructor(Ptr<Tile>)))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x009f_f340);
            let tile = typed_tile(e, TYPE_RECT);

            args![tile].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn init() {
    Diff::new(entry!(
        0x009f_f600,
        tile_graph::init(Ptr<Tile>, Ptr<Tile>, Ptr, u32)
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x009f_f600);
        let tile: Ptr<Tile> = e.new_object();
        e.set(tile, Tile::pParent, Ptr::new(0x1234));
        e.set(tile, Tile::uiFlags, 0xffff);
        e.set(tile, Tile::bSpeechChallengeFailure, true);
        let name = cstring(e, "Name");

        args![tile, Ptr::<Tile>::new(0x4000), Ptr::<()>::new(name), 7u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009f_f600,
        tile_graph::init(Ptr<Tile>, Ptr<Tile>, Ptr, u32)
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x009f_f600);
        let tile: Ptr<Tile> = e.new_object();

        args![tile, Ptr::<Tile>::NULL, Ptr::<()>::NULL, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn release() {
    Diff::new(entry!(0x009f_f690, tile_graph::release(Ptr<Tile>)))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x009f_f690);
            let tile = typed_tile(e, TYPE_RECT);

            let _first = give_trait(e, tile, TRAIT_X, 1.0);
            let second = give_trait(e, tile, TRAIT_Y, 2.0);
            let child = typed_tile(e, TYPE_RECT);
            add_child(e, tile, child);
            let model = e.mem.alloc(0x20);
            let parent_node = e.mem.alloc(0x20);
            e.mem.set_u32(model + 0x18, parent_node);
            e.put_vtable(0x0600_0000, &[0; 0x3c]);
            e.mem.set_u32(0x0600_0000 + 0xe8, 0x0600_1000);
            e.mem.set_u32(parent_node, 0x0600_0000);
            let removed = Rc::new(RefCell::new(vec![]));
            let seen = removed.clone();
            e.register_double(0x0600_1000, move |_, a| {
                seen.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            e.set(tile, Tile::spModel, Ptr::new(model));

            let pending = Rc::new(RefCell::new(vec![child.addr()]));
            let queue = pending.clone();
            e.register_double(LIST_REMOVE_HEAD, move |e, a| {
                let list = a[0];
                let child = queue.borrow_mut().pop().unwrap_or(0);
                let count = e.mem.u32(list + 8);
                e.mem.set_u32(list + 8, count - 1);
                child.into_ret()
            });

            let deleted = Rc::new(RefCell::new(vec![]));
            let seen = deleted.clone();
            e.register_double(0x0600_2000, move |_, a| {
                seen.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            e.put_vtable(
                0x0400_0000 + TYPE_RECT * 0x20,
                &[0x0600_2000, 0, 0, 0x0500_0385],
            );

            let line_word = e.tls() + TLS_CURRENT_LINE;
            e.mem.set_u32(line_word, 0x77);
            let during = Rc::new(Cell::new(0));
            let seen = during.clone();
            e.register_double(VALUES_CLEAR, move |e, _| {
                let line_word = e.tls() + TLS_CURRENT_LINE;
                seen.set(e.mem.u32(line_word));
                Ret::default()
            });

            args![tile].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn register_name() {
    Diff::new(entry!(0x009f_f8a0, tile_graph::register_name(Ptr, i32)))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x009f_f8a0);
            e.register(TEXT_IS_USER_NAME, |_, _| 1u32.into_ret());
            e.register(STRRCHR, |e, a| {
                let text = e.mem.cstr(a[0]);
                text.iter()
                    .rposition(|&c| c == a[1] as u8)
                    .map_or(0, |at| a[0] + at as u32)
                    .into_ret()
            });
            e.set_global(TEXT_TABLE_USER_NEXT_ID, 10000i32);
            let name = cstring(e, "user_12");

            args![Ptr::<()>::new(name), 10005i32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_f8a0, tile_graph::register_name(Ptr, i32)))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x009f_f8a0);
            e.register(TEXT_IS_USER_NAME, |_, _| 1u32.into_ret());
            e.set_global(TEXT_TABLE_USER_NEXT_ID, 10000i32);
            let name = cstring(e, "x_12");

            args![Ptr::<()>::new(name), 9999i32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_f8a0, tile_graph::register_name(Ptr, i32)))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x009f_f8a0);
            e.register(TEXT_IS_USER_NAME, |_, _| 1u32.into_ret());
            e.register(STRRCHR, |_, _| 0u32.into_ret());
            e.set_global(TEXT_TABLE_USER_NEXT_ID, 20000i32);
            let name = cstring(e, "plain");

            args![Ptr::<()>::new(name), 10005i32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_f8a0, tile_graph::register_name(Ptr, i32)))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x009f_f8a0);
            let empty = cstring(e, "");

            args![Ptr::<()>::new(empty), 5i32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn load_text_table() {
    Diff::new(entry!(0x009f_f970, tile_graph::load_text_table()))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x009f_f970);
            provide_text_table_words(e);
            e.set_global(HAS_360_CONTROLLER, 1u8);
            e.register(INTERFACE_IS_WIDESCREEN, |_, _| 1u32.into_ret());

            args![].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn add_user_trait() {
    Diff::new(entry!(0x00a0_0940, tile_graph::add_user_trait(Ptr, i32) -> i32))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x00a0_0940);
            e.register(TEXT_TABLE_FIND, |e, a| {
                e.mem.set_i32(a[2], 42);
                1u32.into_ret()
            });
            let name = cstring(e, "known");

            args![Ptr::<()>::new(name), -1i32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_0940, tile_graph::add_user_trait(Ptr, i32) -> i32))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x00a0_0940);
            e.register(TEXT_IS_USER_NAME, |_, _| 1u32.into_ret());
            e.set_global(TEXT_TABLE_USER_NEXT_ID, 10010i32);
            let name = cstring(e, "fresh");

            args![Ptr::<()>::new(name), -1i32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_0940, tile_graph::add_user_trait(Ptr, i32) -> i32))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x00a0_0940);
            e.register(TEXT_IS_USER_NAME, |_, _| 1u32.into_ret());
            let name = cstring(e, "small");
            args![Ptr::<()>::new(name), 500i32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn free_trait_list() {
    Diff::new(entry!(0x00a0_0a30, tile_graph::free_trait_list()))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x00a0_0a30);

            let mut items = vec![];
            for head in [TEXTURE_ENTRY_LIST, FADE_CONTROLS_LIST] {
                let second = e.mem.alloc(8);
                let (first_item, second_item) = (e.mem.alloc(8), e.mem.alloc(8));
                e.mem.set_u32(head, first_item);
                e.mem.set_u32(head + 4, second);
                e.mem.set_u32(second, second_item);
                items.push((first_item, second_item));
            }

            args![].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn set_menu_deleting() {
    Diff::new(entry!(
        0x00a0_0b50,
        tile_graph::set_menu_deleting(Ptr<Tile>)
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_0b50);
        let tile = typed_tile(e, TYPE_RECT);
        let child = typed_tile(e, TYPE_RECT);
        let grandchild = typed_tile(e, TYPE_RECT);
        let released = typed_tile(e, TYPE_RECT);
        let marked = typed_tile(e, TYPE_RECT);
        add_child(e, tile, child);
        add_child(e, child, grandchild);
        add_child(e, tile, released);
        add_child(e, released, marked);
        e.set(released, Tile::uiFlags, FLAG_RELEASED);
        e.set(marked, Tile::uiFlags, FLAG_MENU_DELETING);

        args![tile].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn build_tile() {
    Diff::new(entry!(0x00a0_0c20, tile_graph::build_tile(u32) -> Ptr))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x00a0_0c20);

            e.register(TILE_IMAGE_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0] + 4, 0x1111);
                a[0].into_ret()
            });

            args![TYPE_RECT].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn depth() {
    Diff::new(entry!(0x00a0_14b0, tile_graph::depth(Ptr<Tile>) -> f32))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x00a0_14b0);
            let [root, middle, leaf] = chain(
                e,
                [
                    [0.0, 0.0, 10.0, 0.0],
                    [0.0, 0.0, 2.0, 0.0],
                    [0.0, 0.0, 0.5, 0.0],
                ],
            );
            e.register_double(INTERFACE_GET_MENUS_ROOT, move |_, _| root.addr().into_ret());
            // The middle tile has no locus, but its parent is the menus root.
            args![leaf].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn get_maximum_depth() {
    Diff::new(entry!(0x00a0_1530, tile_graph::get_maximum_depth() -> f32))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x00a0_1530);
            e.register(MENU_GET_MAX_DEPTH, |_, _| 3.5f32.into_ret());
            args![].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn subtree_depth() {
    Diff::new(entry!(
        0x00a0_1540,
        tile_graph::subtree_depth(Ptr<Tile>) -> f32
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_1540);
        install_value_array_doubles(e);
        let top = typed_tile(e, TYPE_RECT);
        let (first, second, grandchild) = (
            typed_tile(e, TYPE_RECT),
            typed_tile(e, TYPE_RECT),
            typed_tile(e, TYPE_RECT),
        );
        add_child(e, top, first);
        add_child(e, top, second);
        add_child(e, second, grandchild);
        for (tile, depth) in [(top, 1.0), (first, 5.0), (second, 3.0), (grandchild, 4.0)] {
            give_trait(e, tile, TRAIT_DEPTH, depth);
        }
        // No locus anywhere: the deepest of 1, 5, 3 and 4.
        args![top].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn get_tile_from_node() {
    Diff::new(entry!(0x00a0_1630, tile_graph::get_tile_from_node(Ptr) -> Ptr<Tile>))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x00a0_1630);
            e.set_global(TILE_EXTRA_DATA_KEY, 0x1234u32);
            let (node, parent_node) = (e.mem.alloc(0x20), e.mem.alloc(0x20));
            e.mem.set_u32(node + 0x18, parent_node);
            let extra = extra_data(e, 1, 0xa000);
            let parent_extra = extra_data(e, 1, 0xb000);
            install_extra_data(e, vec![(node, extra), (parent_node, parent_extra)]);

            args![Ptr::<()>::new(node)].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_1630, tile_graph::get_tile_from_node(Ptr) -> Ptr<Tile>))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x00a0_1630);
            e.set_global(TILE_EXTRA_DATA_KEY, 0x1234u32);
            let (node, parent_node) = (e.mem.alloc(0x20), e.mem.alloc(0x20));
            e.mem.set_u32(node + 0x18, parent_node);
            let parent_extra = extra_data(e, 1, 0xb000);
            install_extra_data(e, vec![(parent_node, parent_extra)]);
            args![Ptr::<()>::new(node)].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_1630, tile_graph::get_tile_from_node(Ptr) -> Ptr<Tile>))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x00a0_1630);
            let node = e.mem.alloc(0x20);

            let extra = extra_data(e, 0, 0xa000);
            install_extra_data(e, vec![(node, extra)]);
            let destroyed = Rc::new(Cell::new(0));
            let seen = destroyed.clone();
            e.register_double(0x0600_3100, move |_, a| {
                seen.set(a[0]);
                Ret::default()
            });
            args![Ptr::<()>::new(node)].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn sever_extra_data() {
    Diff::new(entry!(0x00a0_1750, tile_graph::sever_extra_data(Ptr<Tile>)))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x00a0_1750);
            let tile = typed_tile(e, TYPE_RECT);
            let model = e.mem.alloc(0x20);
            e.mem.set_u16(model + 0x14, 1);
            e.set(tile, Tile::spModel, Ptr::new(model));
            let extra = extra_data(e, 1, 0xa000);
            install_extra_data(e, vec![(model, extra)]);

            args![tile].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn split_argument() {
    Diff::new(entry!(0x00a0_18d0, tile_graph::split_argument(Ptr, Ptr) -> i32))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            tile_engine(e, 0x00a0_18d0);
            let seen = Rc::new(RefCell::new(vec![]));
            let names = seen.clone();
            e.register_double(TEXT_TABLE_FIND, move |e, a| {
                names.borrow_mut().push(string_at(e, a[1]));
                e.mem.set_i32(a[2], 77);
                1u32.into_ret()
            });
            let argument = e.mem.alloc(0x100);
            let name = cstring(
                e,
                match c.word(0) {
                    0 => "_name(arg)",
                    1 => "alpha",
                    _ => "width(",
                },
            );
            vec![name, argument]
        })
        .run()
        .assert_same();
}
#[test]
fn name_for_trait() {
    Diff::new(entry!(0x00a0_1a70, tile_graph::name_for_trait(i32) -> Ptr))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x00a0_1a70);

            e.register(TEXT_TABLE_NEXT, |e, a| {
                let node = e.mem.u32(a[1]);
                let (key, value, next) =
                    (e.mem.u32(node + 4), e.mem.u32(node + 8), e.mem.u32(node));
                e.mem.set_u32(a[2], key);
                e.mem.set_u32(a[3], value);
                e.mem.set_u32(a[1], next);
                Ret::default()
            });
            let third = table_node(e, 0, 0x9003, 33);
            let second = table_node(e, third, 0x9002, 22);
            let first = table_node(e, second, 0x9001, 11);
            let buckets = e.mem.alloc(16);
            e.mem.set_u32(buckets + 4, first);
            e.set_global(TEXT_TABLE_BUCKET_COUNT, 4u32);
            e.set_global(TEXT_TABLE_BUCKETS, buckets);
            args![22i32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn read_file() {
    Diff::new(entry!(
        0x00a0_1b00,
        tile_graph::read_file(Ptr<Tile>, Ptr) -> Ptr<Tile>
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_1b00);
        let setup = read_setup(e, "");
        e.set_global(INTERFACE_LOCK_OWNER, 0x5000_0000u32);
        let line_word = e.tls() + TLS_CURRENT_LINE;
        e.mem.set_u32(line_word, 0x77);
        e.set_global(XML_ERROR_FLAG, 1u8);

        args![setup.parent, Ptr::<()>::new(setup.path)].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_1b00,
        tile_graph::read_file(Ptr<Tile>, Ptr) -> Ptr<Tile>
    ))
    .with(check)
    .setup(|e, _| {
        use engine_core::extend::{Owner, SiteSlot};
        const AT: SiteSlot = SiteSlot::new(Owner::Uio, UIO_READ_FILE_SITE);
        tile_engine(e, 0x00a0_1b00);
        let setup = read_setup(e, "");
        e.on_site(AT, uio_kept);
        e.set_uio(true);

        args![setup.parent, Ptr::<()>::new(setup.path)].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_1b00,
        tile_graph::read_file(Ptr<Tile>, Ptr) -> Ptr<Tile>
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_1b00);
        let setup = read_setup(e, "<>");
        let line_word = e.tls() + TLS_CURRENT_LINE;
        e.mem.set_u32(line_word, 0x77);

        args![setup.parent, Ptr::<()>::new(setup.path)].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_1b00,
        tile_graph::read_file(Ptr<Tile>, Ptr) -> Ptr<Tile>
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_1b00);
        let setup = read_setup(e, "");
        let line_word = e.tls() + TLS_CURRENT_LINE;
        e.mem.set_u32(line_word, 0x77);
        e.register(MENU_ADD_TEMPLATE, |e, _| {
            e.set_global(XML_ERROR_FLAG, 1u8);
            Ret::default()
        });

        args![setup.parent, Ptr::<()>::new(setup.path)].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn parse_file() {
    Diff::new(entry!(0x00a0_1e20, tile_graph::parse_file(Ptr, Ptr, u32) -> Ptr<BuildStorage>))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])])
        .setup(|e, c| {
            tile_engine(e, 0x00a0_1e20);
            install_reader_doubles(e);
            e.register(INTERFACE_TEST_CONSTANT_FOR_GAME_SETTINGS, |e, a| {
                if e.mem.cstr(a[0]) == b"&-known;" {
                    e.mem.set_cstr(a[1], b"7");
                    return 1u32.into_ret();
                }
                0u32.into_ret()
            });
            let text = match c.word(0) {
                0 => r#"<image x="5">hi</image>"#,
                1 => "<!-- skip --><a><!-- inside -->&-known;</a><b>&-other;</b>",
                2 => "<>",
                3 => "<a x>",
                4 => "<a =1>",
                5 => "<a x y=1>",
                6 => "<a x=>",
                7 => "<a>/></a>",
                8 => "<a>></a>",
                9 => "<a>&other;</a>",
                n => &format!("<a>{}</a>", "b".repeat(0x1000 + (n - 10) as usize)),
            };
            let buffer = cstring(e, text);
            let path = cstring(e, "menu.xml");
            args![
                Ptr::<()>::new(path),
                Ptr::<()>::new(buffer),
                text.len() as u32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_1e20, tile_graph::parse_file(Ptr, Ptr, u32) -> Ptr<BuildStorage>))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x00a0_1e20);
            let asked = install_xml_files(e, vec![("menu.xml", "<a/>")]);
            let pairs = install_reader_doubles(e);

            let path = cstring(e, "menu.xml");
            args![Ptr::<()>::new(path), Ptr::<()>::NULL, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_1e20, tile_graph::parse_file(Ptr, Ptr, u32) -> Ptr<BuildStorage>))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x00a0_1e20);
            install_xml_files(e, vec![]);
            let pairs = install_reader_doubles(e);

            let path = cstring(e, "nothing.xml");
            args![Ptr::<()>::new(path), Ptr::<()>::NULL, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn insert_included_files() {
    Diff::new(entry!(
        0x00a0_2d40,
        tile_graph::insert_included_files(Ptr<XmlStorage>) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_2d40);
        install_string_doubles(e, false);
        let xml = xml_storage(e, "<a/>");
        let before = e.mem.u32(xml + 4);
        args![Ptr::<()>::new(xml)].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn build_and_name_tree() {
    Diff::new(entry!(
        0x00a0_31b0,
        tile_graph::build_and_name_tree(Ptr<Tile>, Ptr<TileTemplate>) -> Ptr<Tile>
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_31b0);
        install_value_array_doubles(e);
        e.set_global(HOT_RECT_TYPE_VALUE, 906.0f64);
        e.set_global(MINUS_ONE, -1.0f32);
        e.set_global(TWO_FIFTY_FIVE, 255.0f32);
        e.set_global(DEFAULT_ATLAS_NAME, 0x7777u32);

        let inits = Rc::new(RefCell::new(vec![]));
        let record = inits.clone();
        e.register_double(0x0600_4000, move |e, a| {
            record.borrow_mut().push(a.to_vec());
            e.mem.set_u32(a[0] + 0x28, a[1]);
            Ret::default()
        });
        e.put_vtable(VTABLE_TILE_RECT, &[0, 0x0600_4000]);
        e.put_vtable(0x0600_4100, &[0, 0x0600_4000]);
        e.register(TILE_IMAGE_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], 0x0600_4100);
            a[0].into_ret()
        });
        let floats = record_value_calls(e, VALUE_SET_FLOAT);
        let strings = record_value_calls(e, VALUE_SET_STRING);
        let updates = record_updates(e);

        let top = typed_tile(e, TYPE_RECT);
        let template = make_template(e);
        let (root_name, hot_name, other_name) =
            (cstring(e, "root"), cstring(e, "hot"), cstring(e, "other"));
        let mut items = vec![];
        for (command, number, name) in [
            (TI_TILE_START, 901.0, root_name),
            (TI_TILE_START, 906.0, hot_name),
            (TI_TILE_END, 0.0, 0),
            (TI_TILE_START, 901.0, other_name),
            (TI_TILE_END, 0.0, 0),
            (TI_TILE_END, 0.0, 0),
        ] {
            let item = add_item(e, template, command, number, "", 0);
            e.mem.set_u32(item.addr() + 8, name);
            items.push(item);
        }
        args![top, template].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_31b0,
        tile_graph::build_and_name_tree(Ptr<Tile>, Ptr<TileTemplate>) -> Ptr<Tile>
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_31b0);
        let top = typed_tile(e, TYPE_RECT);
        let template = make_template(e);

        add_item(e, template, TI_TILE_START, 907.0, "", 0);

        args![top, template].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_31b0,
        tile_graph::build_and_name_tree(Ptr<Tile>, Ptr<TileTemplate>) -> Ptr<Tile>
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_31b0);
        let top = typed_tile(e, TYPE_RECT);
        let template = make_template(e);
        args![top, template].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn connect_traits_to_tree() {
    Diff::new(entry!(
        0x00a0_33b0,
        tile_graph::connect_traits_to_tree(Ptr<Tile>, Ptr<TileTemplate>)
    ))
    .with(check)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        tile_engine(e, 0x00a0_33b0);
        install_value_array_doubles(e);
        let tile = typed_tile(e, TYPE_IMAGE);
        let target = typed_tile(e, TYPE_RECT);
        let link = if c.word(0) == 0 { 0 } else { target.addr() };
        e.register_double(TILE_FIND_BY_PATH, move |_, _| link.into_ret());
        e.set(tile, Tile::uiFlags, 0x10000 | UPDATE_COLOR);
        give_trait(e, tile, 0xfa4, 1.0);
        give_trait(e, tile, TRAIT_X, 3.5);
        give_trait(e, tile, TRAIT_Y, 4.5);
        let template = connect_template(e, tile);
        add_item(
            e,
            template,
            TI_SIMPLE_TRAIT,
            1.0,
            "a.dds",
            TRAIT_FILENAME as u32,
        );
        add_item(e, template, TI_TRAIT_START, TRAIT_X as f32, "", 0);
        for command in [
            TI_ACTION_START,
            TI_SIMPLE_ACTION,
            TI_TRAIT_LINK,
            TI_ACTION_END,
        ] {
            let value = if command == TI_ACTION_END { -1.5 } else { 2.5 };
            add_item(e, template, command, value, "parent", 2001);
        }
        add_item(e, template, TI_TRAIT_END, 0.0, "", 0);
        for command in [
            TI_SIMPLE_ACTION,
            TI_TRAIT_LINK,
            TI_ACTION_START,
            TI_ACTION_END,
        ] {
            add_item(e, template, command, 1.0, "", 2001);
        }
        add_item(e, template, TI_TILE_END, 0.0, "", 0);
        add_item(e, template, TI_SIMPLE_TRAIT, 1.0, "", TRAIT_X as u32);
        args![tile, template].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_33b0,
        tile_graph::connect_traits_to_tree(Ptr<Tile>, Ptr<TileTemplate>)
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_33b0);
        install_value_array_doubles(e);
        e.set_global(NO_TRAIT_VALUE, -2147483648.0f64);
        let tile = typed_tile(e, TYPE_RECT);
        let template = connect_template(e, tile);
        let none = -2147483648.0f32;
        add_item(e, template, TI_SIMPLE_TRAIT, 5.0, "", TRAIT_X as u32);

        let with_text = add_item(e, template, TI_SIMPLE_TRAIT, none, "w", TRAIT_WIDTH as u32);
        e.mem.set_u16(with_text.addr() + 0xc, 0xffff);

        add_item(e, template, TI_SIMPLE_TRAIT, none, "", TRAIT_HEIGHT as u32);

        add_item(e, template, TI_SIMPLE_TRAIT, 1.0, "s", TRAIT_STRING as u32);
        add_item(
            e,
            template,
            TI_SIMPLE_TRAIT,
            1.0,
            "f.dds",
            TRAIT_FILENAME as u32,
        );
        let name = add_item(e, template, TI_SIMPLE_TRAIT, none, "nm", TAG_NAME as u32);
        let floats = record_value_calls(e, VALUE_SET_FLOAT);
        let strings = record_value_calls(e, VALUE_SET_STRING);
        let updates = record_updates(e);

        args![typed_tile(e, TYPE_RECT), template].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn final_post_parse() {
    for (kind, ids) in [
        (
            TYPE_TEXT,
            &[
                0xfb7,
                0xfb9,
                0xfba,
                0xfbb,
                0xfbc,
                0xfbd,
                0xfbe,
                0xff7,
                TRAIT_ZOOM,
                TRAIT_CLIPS,
                TRAIT_ALPHA,
            ][..],
        ),
        (
            TYPE_IMAGE,
            &[
                TRAIT_WIDTH,
                TRAIT_HEIGHT,
                TRAIT_CROP_X,
                TRAIT_CROP_Y,
                TRAIT_CLIP_WINDOW,
                TRAIT_CLIPS,
                TRAIT_FILENAME,
                TRAIT_RED,
                TRAIT_GREEN,
                TRAIT_BLUE,
                TRAIT_SYSTEM_COLOR,
                TRAIT_BRIGHTNESS,
            ][..],
        ),
        (TYPE_3D, &[TRAIT_FILENAME][..]),
        (
            TYPE_RECT,
            &[
                TRAIT_X,
                TRAIT_Y,
                TRAIT_CLIP_WINDOW,
                TRAIT_VISIBLE,
                TRAIT_ALPHA,
                TRAIT_LOCUS,
                TRAIT_ROTATE_ANGLE,
                TRAIT_ROTATE_AXIS_X,
                TRAIT_ROTATE_AXIS_Y,
                TRAIT_ZOOM,
            ][..],
        ),
    ] {
        for &id in ids {
            Diff::new(entry!(
                0x00a0_37e0,
                tile_graph::final_post_parse(Ptr<Tile>, i32, f32, u32) -> Ptr<Tile>
            ))
            .with(check)
            .inputs(&[Input::Flag])
            .setup(move |e, c| {
                use engine_core::extend::{Owner, SiteSlot};
                tile_engine(e, 0x00a0_37e0);
                install_value_array_doubles(e);
                let tile = typed_tile(e, kind);
                let enabled = c.word(0) != 0;
                e.on_site(
                    SiteSlot::new(Owner::Uio, tile_graph::UIO_FINAL_POST_PARSE_SITE),
                    |_, a| (a[0] == TRAIT_ZOOM as u32).then_some(1),
                );
                e.set_uio(enabled);
                if enabled {
                    give_trait(e, tile, TRAIT_CLIP_WINDOW, 1.0);
                    if id == TRAIT_FILENAME {
                        give_string(e, tile, TRAIT_FILENAME, "panel");
                    }
                    if id == TRAIT_CLIPS {
                        give_trait(e, tile, TRAIT_CLIPS, 2.5);
                        for child_kind in [TYPE_RECT, TYPE_IMAGE] {
                            let child = typed_tile(e, child_kind);
                            add_child(e, tile, child);
                            give_trait(e, child, TRAIT_CLIPS, 0.0);
                        }
                    }
                }
                args![tile, id, 2.5f32, 0u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
    Diff::new(entry!(
        0x00a0_37e0,
        tile_graph::final_post_parse(Ptr<Tile>, i32, f32, u32) -> Ptr<Tile>
    ))
    .with(check)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        tile_engine(e, 0x00a0_37e0);
        install_value_array_doubles(e);

        let root = typed_tile(e, TYPE_RECT);
        let (menu_tile, menu) = make_menu_tile(e, 1);
        let tile = typed_tile(e, TYPE_RECT);
        add_child(e, root, menu_tile);
        add_child(e, menu_tile, tile);
        give_trait(e, tile, TRAIT_LOCUS, 1.0);
        let (own, depth) = if c.word(0) == 0 {
            (2.0, 3.0f32)
        } else {
            (10.7, 1.3)
        };
        give_trait(e, tile, TRAIT_DEPTH, own);
        record_updates(e);
        args![tile, TRAIT_DEPTH, depth, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_37e0,
        tile_graph::final_post_parse(Ptr<Tile>, i32, f32, u32) -> Ptr<Tile>
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_37e0);
        install_value_array_doubles(e);
        let (menu_tile, menu) = make_menu_tile(e, 0);
        let (hidden, calls) = menu_with_virtual_slot(e);

        e.mem.set_u32(menu_tile.addr() + 0x3c, hidden.addr());
        let _ = menu;
        let updates = record_updates(e);
        args![menu_tile, TRAIT_ID, 42.9f32, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn get_rendered_menu() {
    Diff::new(entry!(
        0x00a0_3c60,
        tile_graph::get_rendered_menu(Ptr<Tile>) -> u8
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_3c60);
        let root = typed_tile(e, TYPE_RECT);
        let (menu_tile, menu) = make_menu_tile(e, 0);
        let leaf = typed_tile(e, TYPE_RECT);
        add_child(e, root, menu_tile);
        add_child(e, menu_tile, leaf);
        e.mem.set_u8(menu.addr() + 0x1c, 1);

        args![leaf].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn get_menu() {
    Diff::new(entry!(0x00a0_3c90, tile_graph::get_menu(Ptr<Tile>) -> Ptr))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x00a0_3c90);
            let root = typed_tile(e, TYPE_RECT);
            let (menu_tile, menu) = make_menu_tile(e, 0);
            let leaf = typed_tile(e, TYPE_RECT);
            add_child(e, root, menu_tile);
            add_child(e, menu_tile, leaf);
            e.mem.set_u8(menu.addr() + 0x1c, 1);

            args![leaf].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn get_menu_tile() {
    Diff::new(entry!(
        0x00a0_3d40,
        tile_graph::get_menu_tile(Ptr<Tile>) -> Ptr<Tile>
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        tile_engine(e, 0x00a0_3d40);
        let root = typed_tile(e, TYPE_RECT);
        let (a, b, c) = (
            typed_tile(e, TYPE_MENU),
            typed_tile(e, TYPE_RECT),
            typed_tile(e, TYPE_RECT),
        );
        add_child(e, root, a);
        add_child(e, a, b);
        add_child(e, b, c);

        vec![match case.word(0) {
            0 => root.addr(),
            1 => c.addr(),
            2 => a.addr(),
            _ => 0,
        }]
    })
    .run()
    .assert_same();
}
#[test]
fn get_child_by_id() {
    Diff::new(entry!(
        0x00a0_3eb0,
        tile_graph::get_child_by_id(Ptr<Tile>, i32) -> Ptr<Tile>
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_3eb0);
        install_value_array_doubles(e);
        let parent = typed_tile(e, TYPE_RECT);
        let mut children = vec![];
        for index in 0..3 {
            let child = typed_tile(e, TYPE_RECT);
            give_trait(e, child, TRAIT_ID, 10.0 + index as f32);
            add_child(e, parent, child);
            children.push(child);
        }

        args![parent, 11i32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn get_first_ref_copy() {
    Diff::new(entry!(
        0x00a0_3f70,
        tile_graph::get_first_ref_copy(Ptr<Tile>, i32, Ptr) -> u32
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_3f70);
        install_value_array_doubles(e);
        let tile = typed_tile(e, TYPE_RECT);
        let other = typed_tile(e, TYPE_RECT);
        let referenced: Ptr<TileValue> = Ptr::new(e.mem.alloc(0x14));
        e.set(referenced, TileValue::eIndex, TRAIT_Y);
        e.set(referenced, TileValue::pParent, other);
        let plain = action_vtable(e, 1.0, 0);
        let reference = action_vtable(e, 0.0, referenced.addr());
        let second = make_action(e, reference, VA_REF, 0);
        let first = make_action(e, plain, VA_COPY, second);
        let value = give_trait(e, tile, TRAIT_X, 0.0);
        e.set(value, TileValue::pActionListA, Ptr::new(first));
        let out = e.mem.alloc(4);

        args![tile, TRAIT_X, out].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_3f70,
        tile_graph::get_first_ref_copy(Ptr<Tile>, i32, Ptr) -> u32
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_3f70);
        install_value_array_doubles(e);
        let parent = typed_tile(e, TYPE_RECT);
        let child = typed_tile(e, TYPE_RECT);
        add_child(e, parent, child);
        let other = typed_tile(e, TYPE_RECT);
        let referenced: Ptr<TileValue> = Ptr::new(e.mem.alloc(0x14));
        e.set(referenced, TileValue::eIndex, TRAIT_HEIGHT);
        e.set(referenced, TileValue::pParent, other);
        let reference = action_vtable(e, 0.0, referenced.addr());
        let action = make_action(e, reference, VA_REF, 0);
        let value = give_trait(e, parent, TRAIT_X, 0.0);
        e.set(value, TileValue::pActionListA, Ptr::new(action));
        let out = e.mem.alloc(4);
        args![child, TRAIT_X, out].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn is_visible() {
    Diff::new(entry!(
        0x00a0_40a0,
        tile_graph::is_visible(Ptr<Tile>) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_40a0);
        let tile = typed_tile(e, TYPE_RECT);
        args![tile].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn ancestor_by_id() {
    Diff::new(entry!(
        0x00a0_4100,
        tile_graph::ancestor_by_id(Ptr<Tile>) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_4100);
        provide_constants(e);
        install_value_array_doubles(e);
        let [root, middle, leaf] = chain(e, [[0.0; 4]; 3]);
        give_trait(e, root, TRAIT_ID, 110.0);
        give_trait(e, middle, TRAIT_ID, 110.0);
        args![leaf].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_4100,
        tile_graph::ancestor_by_id(Ptr<Tile>) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_4100);
        provide_constants(e);
        install_value_array_doubles(e);
        let [root, _, leaf] = chain(e, [[0.0; 4]; 3]);
        give_trait(e, root, TRAIT_ID, 5.0);
        args![leaf].to_vec()
    })
    .expect_stops(|_| true)
    .run()
    .assert_same();
}
#[test]
fn delete_children() {
    Diff::new(entry!(0x00a0_4150, tile_graph::delete_children(Ptr<Tile>)))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x00a0_4150);
            let parent = typed_tile(e, TYPE_RECT);
            let log = Rc::new(RefCell::new(vec![]));
            let first = deletable_tile(e, &log);
            let second = deletable_tile(e, &log);
            add_child(e, parent, first);
            push_list(e, parent.at(Tile::xChildren), 0);
            add_child(e, parent, second);

            args![parent].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn update_all() {
    Diff::new(entry!(0x00a0_4200, tile_graph::update_all(bool)))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x00a0_4200);
            provide_constants(e);
            install_value_array_doubles(e);
            let (tile, log) = updating_tile(e, TYPE_RECT);
            e.set(tile, Tile::uiFlags, UPDATE_CREATE | FLAG_DIRTY);
            dirty_list_with(e, vec![tile]);
            e.set_global(INTERFACE_MANAGER, 0x5000_1000u32);
            let line_word = e.tls() + TLS_CURRENT_LINE;
            e.mem.set_u32(line_word, 0x77);
            let during = Rc::new(Cell::new(0));
            let seen = during.clone();
            e.register_double(INTERFACE_MANAGER_END_OF_UPDATE, move |e, _| {
                let line_word = e.tls() + TLS_CURRENT_LINE;
                seen.set(e.mem.u32(line_word));
                Ret::default()
            });

            args![true].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_4200, tile_graph::update_all(bool)))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x00a0_4200);
            provide_constants(e);
            let mut tiles = vec![];
            let mut logs = vec![];
            for flags in [
                UPDATE_CREATE | FLAG_RELEASED,
                UPDATE_CREATE | FLAG_MENU_DELETING,
                UPDATE_CREATE | FLAG_HIBERNATED,
                FLAG_DIRTY,
            ] {
                let (tile, log) = updating_tile(e, TYPE_RECT);
                e.set(tile, Tile::uiFlags, flags);
                tiles.push(tile);
                logs.push(log);
            }
            dirty_list_with(e, tiles);
            args![false].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_4200, tile_graph::update_all(bool)))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x00a0_4200);
            provide_constants(e);
            install_value_array_doubles(e);
            let (tile, _) = updating_tile(e, TYPE_RECT);

            let model = make_model(e, &[]);
            e.mem.set_u32(model + 0x30, 1);
            e.set(tile, Tile::spModel, Ptr::new(model));
            give_trait(e, tile, TRAIT_VISIBLE, 1.0);
            e.set(tile, Tile::uiFlags, UPDATE_VISIBILITY | FLAG_DIRTY);
            dirty_list_with(e, vec![tile]);
            e.set_global(INTERFACE_MANAGER, 0x5000_1000u32);

            args![true].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_4200, tile_graph::update_all(bool)))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x00a0_4200);
            provide_constants(e);
            e.register(INTERFACE_GET_FIRST_CHANCE_TEXTURE_RELEASE, |_, _| {
                1u32.into_ret()
            });
            let line_word = e.tls() + TLS_CURRENT_LINE;
            e.mem.set_u32(line_word, 0x55);
            let during = Rc::new(Cell::new(0));
            let seen = during.clone();
            e.register_double(TEXTURE_PALETTE_PURGE_UNUSED, move |e, _| {
                let line_word = e.tls() + TLS_CURRENT_LINE;
                seen.set(e.mem.u32(line_word));
                Ret::default()
            });

            args![false].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn wake_tiles() {
    Diff::new(entry!(0x00a0_4510, tile_graph::wake_tiles()))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x00a0_4510);
            let tiles: Vec<Ptr<Tile>> = (0..4)
                .map(|_| {
                    let tile = typed_tile(e, TYPE_RECT);
                    e.set(tile, Tile::uiFlags, FLAG_HIBERNATED);
                    tile
                })
                .collect();
            hibernating_list_with(e, &tiles);

            e.set_global(TILES_UPDATED_THIS_FRAME, 9u32);
            let appended = Rc::new(RefCell::new(vec![]));
            let seen = appended.clone();
            e.register_double(LIST_ADD_TAIL, move |e, a| {
                seen.borrow_mut().push(e.mem.u32(a[1]));
                Ret::default()
            });
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_4510, tile_graph::wake_tiles()))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x00a0_4510);
            let tile = typed_tile(e, TYPE_RECT);
            e.set(tile, Tile::uiFlags, FLAG_HIBERNATED);
            hibernating_list_with(e, &[tile]);

            e.set_global(TILES_UPDATED_THIS_FRAME, 8u32);
            e.mem.set_u32(DIRTY_TILES_LIST + 8, 3);
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn update_children() {
    Diff::new(entry!(
        0x00a0_4620,
        tile_graph::update_children(Ptr<Tile>, u32)
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_4620);
        provide_constants(e);
        let tile = typed_tile(e, TYPE_RECT);

        args![tile, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn update_tile() {
    Diff::new(entry!(
        0x00a0_4640,
        tile_graph::update_tile(Ptr<Tile>, bool) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_4640);
        let (tile, log) = updating_tile(e, TYPE_RECT);
        e.set(tile, Tile::uiFlags, FLAG_DIRTY);
        e.set_global(TILES_UPDATED_THIS_FRAME, 5u32);
        let line_word = e.tls() + TLS_CURRENT_LINE;
        e.mem.set_u32(line_word, 0x77);

        args![tile, true].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_4640,
        tile_graph::update_tile(Ptr<Tile>, bool) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_4640);
        provide_constants(e);
        install_node_allocation(e);
        let (tile, log) = updating_tile(e, TYPE_TEXT);
        e.set(tile, Tile::uiFlags, UPDATE_CREATE | UPDATE_NIF_FILE);
        e.set_global(TILES_UPDATED_THIS_FRAME, 5u32);

        // updating, so it is put to sleep instead of being counted.
        args![tile, true].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_4640,
        tile_graph::update_tile(Ptr<Tile>, bool) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_4640);
        provide_constants(e);
        install_node_allocation(e);
        let (tile, log) = updating_tile(e, TYPE_RECT);
        e.set(tile, Tile::uiFlags, UPDATE_CREATE);
        args![tile, false].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_4640,
        tile_graph::update_tile(Ptr<Tile>, bool) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_4640);
        provide_constants(e);
        install_value_array_doubles(e);
        let (tile, _) = updating_tile(e, TYPE_RECT);
        let model = make_model(e, &[]);
        e.set(tile, Tile::spModel, Ptr::new(model));

        e.set(tile, Tile::uiFlags, UPDATE_VISIBILITY);
        args![tile, true].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_4640,
        tile_graph::update_tile(Ptr<Tile>, bool) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_4640);
        provide_constants(e);
        install_value_array_doubles(e);
        install_strcmp(e);
        let (tile, log) = colored_tile(e);
        args![tile, true].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_4640,
        tile_graph::update_tile(Ptr<Tile>, bool) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_4640);
        provide_constants(e);
        install_value_array_doubles(e);
        install_strcmp(e);
        let (tile, log) = colored_tile(e);
        give_trait(e, tile, TRAIT_SYSTEM_COLOR, 3.0);
        give_trait(e, tile, TRAIT_BRIGHTNESS, 127.5);
        e.register(SYSTEM_COLOR_MANAGER_GET_INSTANCE, |_, _| {
            0x5000_2000u32.into_ret()
        });
        let asked = Rc::new(RefCell::new(vec![]));
        let seen = asked.clone();
        e.register_double(SYSTEM_COLOR_MANAGER_GET_COLOR, move |e, a| {
            seen.borrow_mut().push((a[0], a[1]));
            for (slot, value) in [1.0f32, 0.5, 0.25, 1.0].iter().enumerate() {
                e.mem.set_f32(a[2] + 4 * slot as u32, *value);
            }
            1u32.into_ret()
        });
        e.register(COLOR_SCALE, |e, a| {
            let factor = f32::from_bits(a[1]);
            for slot in 0..4 {
                let value = e.mem.f32(a[0] + 4 * slot);
                e.mem.set_f32(a[0] + 4 * slot, value * factor);
            }
            a[0].into_ret()
        });
        args![tile, true].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_4640,
        tile_graph::update_tile(Ptr<Tile>, bool) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_4640);
        provide_constants(e);
        install_value_array_doubles(e);
        install_strcmp(e);

        let root = typed_tile(e, TYPE_RECT);
        let menu = typed_tile(e, TYPE_RECT);
        let (leaf, _) = colored_tile(e);
        add_child(e, root, menu);
        add_child(e, menu, leaf);
        give_trait(e, leaf, TRAIT_ID, 110.0);
        give_trait(e, menu, TRAIT_SYSTEM_COLOR, 7.0);
        give_trait(e, leaf, TRAIT_BRIGHTNESS, 255.0);
        let asked = Rc::new(RefCell::new(vec![]));
        let seen = asked.clone();
        e.register_double(SYSTEM_COLOR_MANAGER_GET_COLOR, move |_, a| {
            seen.borrow_mut().push(a[1]);
            0u32.into_ret()
        });
        args![leaf, true].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_4640,
        tile_graph::update_tile(Ptr<Tile>, bool) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_4640);
        provide_constants(e);
        install_value_array_doubles(e);
        install_strcmp(e);
        let (tile, log) = colored_tile(e);
        e.set(tile, Tile::bSpeechChallengeFailure, true);
        let name = cstring(e, "lb_highlight_box");
        e.mem.set_u32(tile.addr() + 0x20, name);
        args![tile, true].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_4640,
        tile_graph::update_tile(Ptr<Tile>, bool) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_4640);
        provide_constants(e);
        install_value_array_doubles(e);
        answer_float(e, SCREEN_WIDTH, 1280.0);
        answer_float(e, SCREEN_HEIGHT, 720.0);
        let root = typed_tile(e, TYPE_RECT);
        e.register_double(INTERFACE_GET_MENUS_ROOT, move |_, _| root.addr().into_ret());
        let (tile, _) = updating_tile(e, TYPE_RECT);
        add_child(e, root, tile);
        give_trait(e, tile, TRAIT_X, 100.0);
        give_trait(e, tile, TRAIT_Y, 50.0);
        give_trait(e, tile, TRAIT_DEPTH, 10.0);

        e.set_global(DEFAULT_TRANSLATION, 1.0f32);
        e.set_global(DEFAULT_TRANSLATION + 4, 2.0f32);
        e.set_global(DEFAULT_TRANSLATION + 8, 3.0f32);
        let shape = e.mem.alloc(0xc0);
        let shape_vtable = e.mem.alloc(0x30);
        e.mem.set_u32(shape_vtable + 0x24, 0x7300_0000);
        e.register_double(0x7300_0000, |_, a| a[0].into_ret());
        e.mem.set_u32(shape, shape_vtable);
        let model = make_model(e, &[shape]);
        e.set(tile, Tile::spModel, Ptr::new(model));
        e.set(tile, Tile::uiFlags, UPDATE_POSITION | UPDATE_LOCUS);
        args![tile, true].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_4640,
        tile_graph::update_tile(Ptr<Tile>, bool) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_4640);
        provide_constants(e);
        install_value_array_doubles(e);
        install_point_math(e);
        let parent = typed_tile(e, TYPE_RECT);
        let (tile, _) = updating_tile(e, TYPE_RECT);
        add_child(e, parent, tile);
        give_trait(e, tile, TRAIT_X, 5.0);
        give_trait(e, tile, TRAIT_Y, 7.0);
        give_trait(e, tile, TRAIT_DEPTH, 2.0);
        give_trait(e, tile, TRAIT_ROTATE_AXIS_X, 10.0);
        give_trait(e, tile, TRAIT_ROTATE_AXIS_Y, 4.21);
        give_trait(e, tile, TRAIT_ROTATE_ANGLE, std::f32::consts::FRAC_PI_2);
        e.set_global(DEFAULT_TRANSLATION, 1.0f32);
        e.set_global(DEFAULT_TRANSLATION + 4, 2.0f32);
        e.set_global(DEFAULT_TRANSLATION + 8, 3.0f32);

        let make_object = |e: &mut Engine, rtti: u32| {
            let object = e.mem.alloc(0xc0);
            let vtable = e.mem.alloc(0x10);
            let function = 0x7400_0000 + vtable;
            e.mem.set_u32(vtable + 8, function);
            e.register_double(function, move |_, _| rtti.into_ret());
            e.mem.set_u32(object, vtable);
            object
        };
        let other_rtti = e.mem.alloc(8);
        e.mem.set_u32(other_rtti + 4, SHAPE_RTTI);
        let shape = make_object(e, other_rtti);
        let stranger = make_object(e, 0);
        let model = make_model(e, &[shape, stranger]);
        e.set(tile, Tile::spModel, Ptr::new(model));
        e.set(tile, Tile::uiFlags, UPDATE_POSITION);
        args![tile, true].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_4640,
        tile_graph::update_tile(Ptr<Tile>, bool) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_4640);
        provide_constants(e);
        install_value_array_doubles(e);
        let image = image_tile(e, UPDATE_GEOMETRY, 0);
        give_trait(e, image.tile, TRAIT_WIDTH, 64.0);
        give_trait(e, image.tile, TRAIT_HEIGHT, 32.0);
        give_trait(e, image.tile, TRAIT_TILE, -1.0);

        args![image.tile, true].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_4640,
        tile_graph::update_tile(Ptr<Tile>, bool) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_4640);
        provide_constants(e);
        install_value_array_doubles(e);
        let image = image_tile(e, UPDATE_GEOMETRY, 0x4000);
        e.mem.set_f32(image.vertices, 9.0);
        give_trait(e, image.tile, TRAIT_WIDTH, 64.0);
        give_trait(e, image.tile, TRAIT_HEIGHT, 32.0);
        give_trait(e, image.tile, TRAIT_CROP_X, 32.19);
        give_trait(e, image.tile, TRAIT_CROP_Y, 16.37);

        give_trait(e, image.tile, TRAIT_ZOOM, 53.71);

        args![image.tile, true].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_4640,
        tile_graph::update_tile(Ptr<Tile>, bool) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_4640);
        provide_constants(e);
        install_value_array_doubles(e);
        install_strcmp(e);
        e.register(STRRCHR, |_, _| 0u32.into_ret());
        let image = image_tile(e, UPDATE_GEOMETRY, 0);
        give_trait(e, image.tile, TRAIT_WIDTH, 64.0);
        give_trait(e, image.tile, TRAIT_HEIGHT, 32.0);
        give_trait(e, image.tile, TRAIT_TILE, -1.0);
        give_string(e, image.tile, TRAIT_TEX_ATLAS, "atlas.txt");
        give_string(e, image.tile, TRAIT_FILENAME, "icon");
        cached_atlas_entry(
            e,
            "atlas.txt",
            "icon",
            "Interface\\icons.dds",
            [10.0, 74.0, 20.0, 52.0],
        );
        args![image.tile, true].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_4640,
        tile_graph::update_tile(Ptr<Tile>, bool) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_4640);
        provide_constants(e);
        install_value_array_doubles(e);
        install_node_allocation(e);
        let sets = record_float_sets(e);
        let image = image_tile(e, UPDATE_TEXTURE | FLAG_PROMOTED, 0);
        let tile = image.tile;
        let name = cstring(e, "icon.dds");
        let value = give_trait(e, tile, TRAIT_FILENAME, 0.0);
        e.set(value, TileValue::strValue, Ptr::new(name));
        give_trait(e, tile, TRAIT_TILE, -1.0);
        e.mem.set_f32(tile.addr() + 0x38, 2.0);

        let texture = e.mem.alloc(0x20);
        e.mem.set_u32(texture + 4, 1);
        let texture_vtable = e.mem.alloc(0xa0);
        e.mem.set_u32(texture_vtable + 4, 0x7600_0004);
        e.mem.set_u32(texture_vtable + 0x94, 0x7600_0094);
        e.mem.set_u32(texture_vtable + 0x98, 0x7600_0098);
        e.register_double(0x7600_0094, |_, _| 256u32.into_ret());
        e.register_double(0x7600_0098, |_, _| 128u32.into_ret());
        let destroyed = Rc::new(Cell::new(0));
        let seen = destroyed.clone();
        e.register_double(0x7600_0004, move |_, a| {
            seen.set(a[0]);
            Ret::default()
        });
        e.mem.set_u32(texture, texture_vtable);
        e.register_double(ADD_TO_TES_TEXTURES, move |e, a| {
            e.mem.set_u32(a[2], texture);
            Ret::default()
        });

        args![tile, true].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_4640,
        tile_graph::update_tile(Ptr<Tile>, bool) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_4640);
        provide_constants(e);
        install_value_array_doubles(e);
        install_node_allocation(e);
        e.mem
            .set_cstr(EMPTY_TEXTURE_NAME, b"Interface\\Shared\\empty.dds");
        let image = image_tile(e, UPDATE_TEXTURE | FLAG_PROMOTED, 0);
        give_trait(e, image.tile, TRAIT_FILENAME, 0.0);
        let set_strings = Rc::new(RefCell::new(vec![]));
        let seen = set_strings.clone();
        e.register_double(VALUE_SET_STRING, move |e, a| {
            seen.borrow_mut().push((e.mem.i32(a[0]), a[1], a[2]));
            e.mem.set_u32(a[0] + 0xc, a[1]);
            Ret::default()
        });
        args![image.tile, true].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_4640,
        tile_graph::update_tile(Ptr<Tile>, bool) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_4640);
        let (_, tile) = scissor_scene(e);
        give_trait(e, tile, TRAIT_X, 10.0);
        give_trait(e, tile, TRAIT_Y, 20.0);
        give_trait(e, tile, TRAIT_WIDTH, 100.137);
        give_trait(e, tile, TRAIT_HEIGHT, 50.93);
        let model = make_model(e, &[]);
        e.set(tile, Tile::spModel, Ptr::new(model));
        let property = e.mem.alloc(0xb0);
        clipped_child(e, tile, property);
        e.set(tile, Tile::uiFlags, UPDATE_SCISSOR_WINDOW);

        args![tile, true].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_4640,
        tile_graph::update_tile(Ptr<Tile>, bool) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_4640);
        let (menu_tile, tile) = scissor_scene(e);
        let window = typed_tile(e, TYPE_RECT);

        add_child(e, menu_tile, window);
        give_trait(e, window, TRAIT_CLIP_WINDOW, 1.0);
        give_trait(e, window, TRAIT_X, 10.0);
        give_trait(e, window, TRAIT_Y, 20.0);
        give_trait(e, window, TRAIT_WIDTH, 100.137);
        give_trait(e, window, TRAIT_HEIGHT, 50.93);
        let inner = updating_tile(e, TYPE_RECT).0;
        add_child(e, window, inner);
        let property = e.mem.alloc(0xb0);
        e.register_double(NI_OBJECT_GET_PROPERTY, move |_, a| {
            if a[1] == 3 {
                property.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        let model = make_model(e, &[0x1234_0000]);
        e.set(inner, Tile::spModel, Ptr::new(model));
        e.set(inner, Tile::uiFlags, UPDATE_SCISSOR);
        let _ = tile;
        args![inner, true].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_4640,
        tile_graph::update_tile(Ptr<Tile>, bool) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_4640);
        provide_constants(e);
        let (tile, _) = updating_tile(e, TYPE_3D);
        let model = make_model(e, &[]);
        e.set(tile, Tile::spModel, Ptr::new(model));
        e.set(tile, Tile::uiFlags, UPDATE_NIF_FILE);

        args![tile, true].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_4640,
        tile_graph::update_tile(Ptr<Tile>, bool) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_4640);
        provide_constants(e);
        install_value_array_doubles(e);
        install_node_allocation(e);
        e.register(INTERFACE_GET_FIRST_CHANCE_TEXTURE_RELEASE, |_, _| {
            1u32.into_ret()
        });
        let image = image_tile(e, UPDATE_NIF_FILE, 0);

        let model = e.get(image.tile, Tile::spModel).addr();
        e.mem.set_u32(model + 0x30, 1);

        args![image.tile, false].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn get_texture_atlas_info() {
    Diff::new(entry!(
        0x00a0_6dd0,
        tile_graph::get_texture_atlas_info(Ptr, Ptr, Ptr, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_6dd0);
        let doubles = install_atlas_doubles(e, &[]);
        cached_atlas_entry(
            e,
            "atlas.txt",
            "icon",
            "Interface\\icons.dds",
            [10.0, 74.0, 20.0, 52.0],
        );
        let atlas = Ptr::<()>::new(cstring(e, "atlas.txt"));
        let texture = e.mem.alloc(8);
        let rect = e.mem.alloc(16);

        let subtexture = Ptr::<()>::new(cstring(e, "Interface\\Shared\\icon"));
        args![atlas, subtexture, texture, rect].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_6dd0,
        tile_graph::get_texture_atlas_info(Ptr, Ptr, Ptr, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_6dd0);
        let doubles = install_atlas_doubles(e, &[]);
        let name = Ptr::<()>::new(cstring(e, "x"));
        let rect = Ptr::<()>::new(e.mem.alloc(16));
        args![0u32, name, 0u32, rect].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_6dd0,
        tile_graph::get_texture_atlas_info(Ptr, Ptr, Ptr, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_6dd0);
        let doubles = install_atlas_doubles(
            e,
            &[
                "# a comment",
                " blank start",
                "other other.dds 0 0 1 2 0 3 4",
                "icon  icons.dds, 0 0 16 32 0 64 128",
            ],
        );
        let atlas = Ptr::<()>::new(cstring(e, "Interface\\Shared\\atlas.txt"));
        let subtexture = Ptr::<()>::new(cstring(e, "icon"));
        let texture = e.mem.alloc(8);
        let rect = e.mem.alloc(16);
        args![atlas, subtexture, texture, rect].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_6dd0,
        tile_graph::get_texture_atlas_info(Ptr, Ptr, Ptr, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_6dd0);
        let doubles = install_atlas_doubles(e, &["icon icons.dds 0 0 1 2 0 3 4"]);
        doubles.opens.set(false);
        let atlas = Ptr::<()>::new(cstring(e, "a.txt"));
        let subtexture = Ptr::<()>::new(cstring(e, "icon"));
        let rect = Ptr::<()>::new(e.mem.alloc(16));
        args![atlas, subtexture, 0u32, rect].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn set_needs_update() {
    Diff::new(entry!(
        0x00a0_74d0,
        tile_graph::set_needs_update(Ptr<Tile>, u32)
    ))
    .with(check)
    .inputs(&[
        engine_core::typed::diff::Input::Of(&[UPDATE_POSITION, UPDATE_COLOR, FLAG_PROMOTED]),
        engine_core::typed::diff::Input::Of(&[0, FLAG_DIRTY]),
    ])
    .setup(|e, c| {
        tile_engine(e, 0x00a0_74d0);
        e.register_double(LIST_ADD_TAIL, |_, _| Ret::default());
        let tile = typed_tile(e, TYPE_RECT);
        e.set(tile, Tile::uiFlags, UPDATE_POSITION | c.word(1));
        args![tile, c.word(0)].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn add_needs_update() {
    Diff::new(entry!(
        0x00a0_7530,
        tile_graph::add_needs_update(Ptr<Tile>, u32)
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_7530);
        let queued = Rc::new(RefCell::new(vec![]));
        let seen = queued.clone();
        e.register_double(LIST_ADD_TAIL, move |e, a| {
            assert_eq!(a[0], DIRTY_TILES_LIST);
            seen.borrow_mut().push(e.mem.u32(a[1]));
            Ret::default()
        });
        let tile = typed_tile(e, TYPE_RECT);
        e.set(tile, Tile::uiFlags, UPDATE_POSITION);
        args![tile, UPDATE_COLOR].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn get_next_dirty_tile() {
    Diff::new(entry!(0x00a0_7580, tile_graph::get_next_dirty_tile(bool) -> Ptr<Tile>))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x00a0_7580);
            let tile = typed_tile(e, TYPE_RECT);
            e.set(tile, Tile::uiFlags, FLAG_DIRTY | UPDATE_COLOR);

            // Nothing in the list.
            args![true].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn add_dirty_tile() {
    Diff::new(entry!(0x00a0_7690, tile_graph::add_dirty_tile(Ptr<Tile>)))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x00a0_7690);
            let appended = Rc::new(RefCell::new(vec![]));
            let seen = appended.clone();
            e.register_double(LIST_ADD_TAIL, move |e, a| {
                seen.borrow_mut().push((a[0], e.mem.u32(a[1])));
                Ret::default()
            });
            let removed = Rc::new(RefCell::new(vec![]));
            let seen = removed.clone();
            e.register_double(LIST_REMOVE_ITEM, move |e, a| {
                seen.borrow_mut().push((a[0], e.mem.u32(a[1])));
                1u32.into_ret()
            });

            args![0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn hibernate() {
    Diff::new(entry!(0x00a0_77c0, tile_graph::hibernate(Ptr<Tile>)))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x00a0_77c0);
            let node = e.mem.alloc(12);
            e.register_double(LIST_NEW_NODE, move |_, a| {
                assert_eq!(a[0], HIBERNATING_TILES_LIST + 8);
                node.into_ret()
            });
            let tile = typed_tile(e, TYPE_RECT);
            e.set(tile, Tile::uiFlags, FLAG_PROMOTED | UPDATE_COLOR);

            args![tile].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn check_hibernating_tiles() {
    Diff::new(entry!(0x00a0_78e0, tile_graph::check_hibernating_tiles()))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x00a0_78e0);
            let awake = typed_tile(e, TYPE_RECT);
            let asleep = typed_tile(e, TYPE_RECT);
            let later = typed_tile(e, TYPE_RECT);
            for tile in [awake, asleep, later] {
                e.set(tile, Tile::uiFlags, FLAG_HIBERNATED | FLAG_PROMOTED);
            }
            let culled = make_model(e, &[]);
            e.mem.set_u32(culled + 0x30, 1);
            e.set(asleep, Tile::spModel, Ptr::new(culled));
            hibernating_list_with(e, &[awake, asleep, later]);
            let queued = Rc::new(RefCell::new(vec![]));
            let seen = queued.clone();
            e.register_double(LIST_ADD_TAIL, move |e, a| {
                seen.borrow_mut().push(e.mem.u32(a[1]));
                Ret::default()
            });
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn update_clipwindows() {
    Diff::new(entry!(
        0x00a0_79d0,
        tile_graph::update_clipwindows(Ptr<Tile>)
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_79d0);
        install_value_array_doubles(e);
        let root = typed_tile(e, TYPE_RECT);
        let [window, plain, nested_window, below_window] =
            [(); 4].map(|_| typed_tile(e, TYPE_RECT));
        add_child(e, root, window);
        add_child(e, root, plain);
        add_child(e, plain, nested_window);
        add_child(e, window, below_window);
        give_trait(e, window, TRAIT_CLIP_WINDOW, 1.0);
        give_trait(e, nested_window, TRAIT_CLIP_WINDOW, 1.0);
        args![root].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn re_clip_children() {
    Diff::new(entry!(
        0x00a0_7a40,
        tile_graph::re_clip_children(Ptr<Tile>, f32, f32, f32, f32)
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        tile_engine(e, 0x00a0_7a40);
        let (_, parent) = scissor_scene(e);
        let first = e.mem.alloc(0xb0);
        let child = clipped_child(e, parent, first);
        let second = e.mem.alloc(0xb0);
        clipped_child(e, child, second);

        let objects = [(0x1234_0000 + first, first), (0x1234_0000 + second, second)];
        e.register_double(NI_OBJECT_GET_PROPERTY, move |_, a| {
            objects
                .iter()
                .find(|(object, _)| *object == a[0])
                .map_or(0, |(_, property)| *property)
                .into_ret()
        });
        let [left, top, right, bottom] = match c.word(0) {
            0 => [1.0f32, 2.0, 3.0, 4.0],
            1 => [1.75, -1.5, 12.5, 20.75],
            _ => [f32::NAN, 2.5, f32::NAN, 1200.75],
        };
        args![parent, left, top, right, bottom].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn add_fade_control() {
    Diff::new(entry!(
        0x00a0_7c60,
        tile_graph::add_fade_control(Ptr<Tile>, i32, f32, f32, f32, i32)
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_7c60);
        provide_constants(e);
        install_value_array_doubles(e);
        install_simple_list_doubles(e);
        let clock = install_clock(e);
        clock.set(1000);
        let tile = typed_tile(e, TYPE_RECT);
        let _other = typed_tile(e, TYPE_RECT);
        args![tile, TRAIT_ALPHA, 0.0f32, 255.0f32, 2.0f32, FADE_STANDARD].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_7c60,
        tile_graph::add_fade_control(Ptr<Tile>, i32, f32, f32, f32, i32)
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_7c60);
        provide_constants(e);
        install_value_array_doubles(e);
        install_simple_list_doubles(e);
        install_flash_traits(e);
        install_clock(e);
        let sets = record_float_sets(e);
        let tile = typed_tile(e, TYPE_RECT);
        // Blink thrice: the flash count restarts at 0.
        args![
            tile,
            TRAIT_ALPHA,
            0.0f32,
            255.0f32,
            2.0f32,
            FADE_BLINK_THRICE
        ]
        .to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn remove_fade_control() {
    Diff::new(entry!(
        0x00a0_7dc0,
        tile_graph::remove_fade_control(Ptr<Tile>, i32)
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_7dc0);
        install_simple_list_doubles(e);
        let tile = typed_tile(e, TYPE_RECT);
        let other = typed_tile(e, TYPE_RECT);
        let kept_other = add_fade(e, other, TRAIT_ALPHA, (0.0, 1.0), 10.0, 0);
        let first = add_fade(e, tile, TRAIT_ALPHA, (0.0, 1.0), 10.0, 0);
        let second = add_fade(e, tile, TRAIT_RED, (0.0, 1.0), 10.0, 0);
        let third = add_fade(e, tile, TRAIT_GREEN, (0.0, 1.0), 10.0, 0);

        args![tile, TRAIT_RED].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn has_fade_control() {
    Diff::new(entry!(
        0x00a0_7ed0,
        tile_graph::has_fade_control(Ptr<Tile>, i32) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_7ed0);
        provide_constants(e);
        install_value_array_doubles(e);
        install_simple_list_doubles(e);
        let clock = install_clock(e);
        let tile = typed_tile(e, TYPE_RECT);
        let _other = typed_tile(e, TYPE_RECT);
        args![tile, TRAIT_ALPHA].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn get_fade_end_for() {
    Diff::new(entry!(
        0x00a0_7f30,
        tile_graph::get_fade_end_for(Ptr<Tile>, i32) -> f32
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_7f30);
        provide_constants(e);
        install_value_array_doubles(e);
        install_simple_list_doubles(e);
        let clock = install_clock(e);
        let tile = typed_tile(e, TYPE_RECT);
        let _other = typed_tile(e, TYPE_RECT);

        give_trait(e, tile, TRAIT_ALPHA, 3.5);
        args![tile, TRAIT_ALPHA].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn get_fade_finished() {
    Diff::new(entry!(
        0x00a0_7fc0,
        tile_graph::get_fade_finished(Ptr<Tile>, i32) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_7fc0);
        provide_constants(e);
        install_value_array_doubles(e);
        install_simple_list_doubles(e);
        let clock = install_clock(e);
        let tile = typed_tile(e, TYPE_RECT);
        let _other = typed_tile(e, TYPE_RECT);

        args![tile, TRAIT_ALPHA].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn get_fade_type() {
    Diff::new(entry!(
        0x00a0_8070,
        tile_graph::get_fade_type(Ptr<Tile>, i32) -> i32
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_8070);
        provide_constants(e);
        install_value_array_doubles(e);
        install_simple_list_doubles(e);
        let clock = install_clock(e);
        let tile = typed_tile(e, TYPE_RECT);
        let _other = typed_tile(e, TYPE_RECT);

        args![tile, TRAIT_ALPHA].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn update_fade_controls() {
    Diff::new(entry!(0x00a0_80d0, tile_graph::update_fade_controls()))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x00a0_80d0);

            vec![]
        })
        .run()
        .assert_same();
    for (kind, tick) in [
        (FADE_STANDARD, 165),
        (FADE_STANDARD, 5000),
        (1, 333),
        (1, 1001),
        (FADE_BLINK_THRICE, 333),
        (FADE_BLINK_THRICE, 1001),
        (FADE_BLINK_THRICE, 5000),
        (3, 333),
        (3, 1001),
        (3, 5000),
        (5, 333),
        (6, 1001),
        (FADE_IN_HOLD_FADE_OUT, 103),
        (FADE_IN_HOLD_FADE_OUT, 503),
        (FADE_IN_HOLD_FADE_OUT, 931),
        (FADE_IN_HOLD_FADE_OUT, 1001),
    ] {
        Diff::new(entry!(0x00a0_80d0, tile_graph::update_fade_controls()))
            .with(check)
            .setup(move |e, _| {
                tile_engine(e, 0x00a0_80d0);
                provide_constants(e);
                install_value_array_doubles(e);
                install_simple_list_doubles(e);
                let tile = typed_tile(e, TYPE_RECT);
                e.mem.set_u32(FADE_CONTROLS_LIST, 0);
                e.mem.set_u32(FADE_CONTROLS_LIST + 4, 0);
                install_clock(e).set(tick);
                record_float_sets(e);
                if (1..=3).contains(&kind) {
                    install_flash_traits(e);
                    give_trait(e, tile, 10001, if tick == 5000 { 4.0 } else { 1.0 });
                    give_trait(e, tile, 10002, 3.0);
                    e.register(FABS, |_, a| Ret {
                        st0: f64::take(a, &mut 0).abs(),
                        ..Ret::default()
                    });
                }
                add_fade(e, tile, TRAIT_RED, (13.2, 212.87), 1000.25, kind);
                vec![]
            })
            .run()
            .assert_same();
    }
}
#[test]
fn fade_in_3d() {
    Diff::new(entry!(
        0x00a0_8720,
        tile_graph::fade_in_3d(Ptr<Tile>, Ptr, f32)
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_8720);
        let properties = Rc::new(RefCell::new(std::collections::HashMap::new()));

        let geometry_vtable = e.mem.alloc(0x30);
        e.mem.set_u32(geometry_vtable + 0xc, 0x7800_000c);
        e.mem.set_u32(geometry_vtable + 0x18, 0x7800_0018);
        e.register_double(0x7800_000c, |_, _| 0u32.into_ret());
        e.register_double(0x7800_0018, |_, _| 1u32.into_ret());

        let node_vtable = e.mem.alloc(0x30);
        e.mem.set_u32(node_vtable + 0xc, 0x7800_010c);
        e.mem.set_u32(node_vtable + 0x18, 0x7800_0118);
        e.register_double(0x7800_010c, |_, a| a[0].into_ret());
        e.register_double(0x7800_0118, |_, _| 0u32.into_ret());
        let make = |e: &mut Engine, vtable: u32| {
            let object = e.mem.alloc(0xc0);
            e.mem.set_u32(object, vtable);
            object
        };
        let geometry_a = make(e, geometry_vtable);
        let geometry_b = make(e, geometry_vtable);
        let inner = make_model(e, &[geometry_b]);
        e.mem.set_u32(inner, node_vtable);
        let outer = make_model(e, &[geometry_a, inner]);
        e.mem.set_u32(outer, node_vtable);
        for geometry in [geometry_a, geometry_b] {
            let property = e.mem.alloc(0x90);
            properties.borrow_mut().insert(geometry, property);
        }
        let lookup = properties.clone();
        e.register_double(NI_OBJECT_GET_PROPERTY, move |_, a| {
            assert_eq!(a[1], 3);
            lookup.borrow().get(&a[0]).copied().unwrap_or(0).into_ret()
        });
        let tile = typed_tile(e, TYPE_RECT);
        args![tile, outer, 0.25f32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn set_parent() {
    Diff::new(entry!(
        0x00a0_87d0,
        tile_graph::set_parent(Ptr<Tile>, Ptr<Tile>, Ptr<Tile>)
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_87d0);
        provide_constants(e);
        install_value_array_doubles(e);
        let sets = record_float_sets(e);
        let events = Rc::new(RefCell::new(vec![]));
        for (name, address) in [("remove", LIST_REMOVE_ITEM), ("add_head", LIST_ADD_HEAD)] {
            let seen = events.clone();
            e.register_double(address, move |e, a| {
                seen.borrow_mut().push((name, a[0], e.mem.u32(a[1])));
                1u32.into_ret()
            });
        }
        let seen = events.clone();
        e.register_double(LIST_ADD_AFTER, move |e, a| {
            seen.borrow_mut().push(("add_after", a[0], e.mem.u32(a[2])));
            seen.borrow_mut().push(("after_node", a[1], 0));
            Ret::default()
        });
        let old_parent = typed_tile(e, TYPE_RECT);
        let new_parent = typed_tile(e, TYPE_RECT);
        let tile = typed_tile(e, TYPE_RECT);
        let sibling = typed_tile(e, TYPE_RECT);
        add_child(e, old_parent, tile);
        add_child(e, new_parent, sibling);
        give_trait(e, old_parent, TRAIT_CHILD_COUNT, 3.0);
        give_trait(e, new_parent, TRAIT_CHILD_COUNT, 1.0);
        // No sibling asked for: the tile goes to the head.
        args![tile, new_parent, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn get_parent_model() {
    Diff::new(entry!(
        0x00a0_89c0,
        tile_graph::get_parent_model(Ptr<Tile>) -> Ptr
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_89c0);
        let root = typed_tile(e, TYPE_RECT);
        let middle = typed_tile(e, TYPE_RECT);
        let leaf = typed_tile(e, TYPE_RECT);
        add_child(e, root, middle);
        add_child(e, middle, leaf);
        args![leaf].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn delete_model() {
    Diff::new(entry!(0x00a0_8a20, tile_graph::delete_model(Ptr<Tile>)))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x00a0_8a20);
            install_ni_pointer_assign(e);
            let tile = typed_tile(e, TYPE_RECT);

            let model = e.mem.alloc(0xc0);
            e.mem.set_u32(model + 4, 1);
            let vtable = e.mem.alloc(0x10);
            e.mem.set_u32(vtable + 4, 0x7900_0004);
            e.mem.set_u32(model, vtable);
            let destroyed = Rc::new(RefCell::new(vec![]));
            let seen = destroyed.clone();
            e.register_double(0x7900_0004, move |_, a| {
                seen.borrow_mut().push(a[0]);
                Ret::default()
            });

            let parent_node = e.mem.alloc(0x10);
            let parent_vtable = e.mem.alloc(0x100);
            e.mem.set_u32(parent_vtable + 0xe8, 0x7900_00e8);
            e.mem.set_u32(parent_node, parent_vtable);
            e.mem.set_u32(model + 0x18, parent_node);
            let detached = Rc::new(RefCell::new(vec![]));
            let seen = detached.clone();
            e.register_double(0x7900_00e8, move |_, a| {
                seen.borrow_mut().push((a[0], a[1]));
                Ret::default()
            });
            e.set(tile, Tile::spModel, Ptr::new(model));

            args![tile].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_8a20, tile_graph::delete_model(Ptr<Tile>)))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x00a0_8a20);
            install_ni_pointer_assign(e);
            let tile = typed_tile(e, TYPE_RECT);

            let model = e.mem.alloc(0xc0);
            e.mem.set_u32(model + 4, 2);
            e.set(tile, Tile::spModel, Ptr::new(model));
            args![tile].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn find_id() {
    Diff::new(entry!(
        0x00a0_8fb0,
        tile_graph::find_id(Ptr<Tile>, i32) -> Ptr<Tile>
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_8fb0);
        let [root, menu_tile, parent, first, second] = link_scene(e);
        let find_name = |e: &mut Engine, tile: Ptr<Tile>, name: &str| {
            let text = cstring(e, name);
            e.call(0x00a0_8f20, &args![tile, text]).ptr::<Tile>().addr()
        };

        give_trait(e, parent, TRAIT_ID, 5.0);
        give_trait(e, first, TRAIT_ID, 6.0);
        give_trait(e, second, TRAIT_ID, 6.0);
        args![root, 6i32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn get_menu_by_class() {
    Diff::new(entry!(0x00a0_9030, tile_graph::get_menu_by_class(i32) -> u32))
        .with(check)
        .setup(|e, _| {
            tile_engine(e, 0x00a0_9030);
            let table = e.mem.alloc(4 * 0x60);

            for index in 0..3u32 {
                e.mem.set_u32(table + 4 * index, 0x1000 + index);
            }
            e.set_global(MENU_CLASS_TABLE, table);
            e.set_global(MENU_CLASS_COUNT, 3u16);
            args![1001i32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn value_add_action() {
    Diff::new(entry!(
        0x00a0_9080,
        tile_graph::value_add_action(Ptr<TileValue>, i32, f32)
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_9080);
        let value: Ptr<TileValue> = Ptr::new(e.mem.alloc(0x14));
        args![value, VA_ADD, 2.5f32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn add_reference_action() {
    Diff::new(entry!(
        0x00a0_9130,
        tile_graph::add_reference_action(Ptr<TileValue>, i32, Ptr<Tile>, i32)
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_9130);
        install_value_array_doubles(e);
        let tile = typed_tile(e, TYPE_RECT);
        let other = typed_tile(e, TYPE_RECT);
        let value = give_trait(e, tile, TRAIT_X, 0.0);

        args![value, VA_REF, other, TRAIT_Y].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn get_underscore_value() {
    Diff::new(entry!(
        0x00a0_a0b0,
        tile_graph::get_underscore_value(Ptr<Tile>, i32, i32) -> Ptr
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_a0b0);

        install_value_array_doubles(e);
        e.register(TEXT_TABLE_NEXT, |e, a| {
            let node = e.mem.u32(a[1]);
            let (key, value, next) = (e.mem.u32(node + 4), e.mem.u32(node + 8), e.mem.u32(node));
            e.mem.set_u32(a[2], key);
            e.mem.set_u32(a[3], value);
            e.mem.set_u32(a[1], next);
            Ret::default()
        });
        let key = cstring(e, "_Slot");
        let node = table_node(e, 0, key, 7);
        let buckets = e.mem.alloc(8);
        e.mem.set_u32(buckets, node);
        e.set_global(TEXT_TABLE_BUCKET_COUNT, 1u32);
        e.set_global(TEXT_TABLE_BUCKETS, buckets);
        e.register(SPRINTF_S, |e, a| {
            assert_eq!((a[1], a[2]), (NAME_BUFFER_SIZE, UNDERSCORE_NAME_FORMAT));
            let text = format!("{}{}", string_at(e, a[3]), a[4] as i32);
            e.mem.set_cstr(a[0], text.as_bytes());
            Ret::default()
        });
        e.register(TEXT_TABLE_FIND, |e, a| {
            if e.mem.cstr(a[1]) == b"_Slot3" {
                e.mem.set_i32(a[2], 10003);
                1u32.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        let tile = typed_tile(e, TYPE_RECT);
        let value = give_trait(e, tile, 10003, 2.5);
        args![tile, 7i32, 3i32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn template_add_pair() {
    for (previous, text, id) in [
        (TI_TRAIT_START, "alpha", TRAIT_ALPHA),
        (TI_ACTION_START, "act", 2001),
        (TI_TRAIT_START, "bad", 3000),
        (TI_TRAIT_START, "_user", 10005),
    ] {
        Diff::new(entry!(
            0x00a0_a410,
            tile_graph::template_add_pair(Ptr<TileTemplate>, i32, Ptr, i32, bool)
        ))
        .with(check)
        .setup(move |e, _| {
            let (template, _) = pair_engine(e);
            add_item(e, template, previous, id as f32, text, id as u32);
            add_item(e, template, TAG_VALUE, 2.5, "value", 0);
            let name = cstring(e, text);
            args![template, 1i32, name, 5i32, false].to_vec()
        })
        .run()
        .assert_same();
    }
    Diff::new(entry!(
        0x00a0_a410,
        tile_graph::template_add_pair(Ptr<TileTemplate>, i32, Ptr, i32, bool)
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .setup(|e, c| {
        let (template, storage) = pair_engine(e);
        let (command, text, literal) = match c.word(0) {
            0..=2 => {
                add_item(e, template, 0, 999.0, "", 0);
                if c.word(0) == 1 {
                    let existing = make_template(e);
                    let name = cstring(e, "panel");
                    e.mem.set_u32(existing.addr(), name);
                    e.mem.set_u32(storage.addr() + 4, existing.addr());
                } else if c.word(0) == 2 {
                    e.set(storage, BuildStorage::pCurrentTemplate, template);
                }
                (TAG_NAME, "panel", true)
            }
            3 => {
                e.set(storage, BuildStorage::pCurrentTemplate, template);
                (1, "999", true)
            }
            4 => {
                add_item(e, template, 0, 903.0, "", 0);
                (TAG_NAME, "tile1", true)
            }
            5 => (TAG_NAME, "caption", true),
            6 => {
                add_item(e, template, TI_ACTION_START, 2001.0, "", 2001);
                add_item(e, template, TAG_SRC, 5.0, "parent", 0);
                add_item(e, template, TAG_TRAIT, 7.0, "x", 0);
                (1, "act", false)
            }
            7 => (1, "903", true),
            8 => (1, "alpha", false),
            _ => {
                add_item(e, template, TI_ACTION_START, 2001.0, "", 2001);
                (1, "act", false)
            }
        };
        let name = cstring(e, text);
        args![template, command, name, 5i32, literal].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_a410,
        tile_graph::template_add_pair(Ptr<TileTemplate>, i32, Ptr, i32, bool)
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, c| {
        let (template, _) = pair_engine(e);
        let text = cstring(
            e,
            match c.word(0) {
                0 => "alpha",
                1 => "5",
                _ => "image",
            },
        );
        args![template, 0i32, text, 5i32, c.word(1)].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn extra_destructor() {
    Diff::new(entry!(
        0x00a0_abe0,
        tile_graph::extra_destructor(Ptr<Extra>)
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_abe0);
        let tile = typed_tile(e, TYPE_RECT);
        let parent_tile = typed_tile(e, TYPE_RECT);

        let parent_node = e.mem.alloc(0x40);
        let parent_extra = e.mem.alloc(0x14);
        e.mem.set_u32(parent_extra + 4, 1);
        e.mem.set_u32(parent_extra + 0xc, parent_tile.addr());
        extra_for(e, parent_node, parent_extra);
        let node = e.mem.alloc(0x40);
        e.mem.set_u32(node + 0x18, parent_node);
        let this: Ptr<Extra> = e.new_object();
        e.set(this, Extra::pTile, tile);
        e.set(this, Extra::pNode, Ptr::new(node));

        args![this].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn force_texture_release() {
    Diff::new(entry!(
        0x00a0_b020,
        tile_graph::force_texture_release(Ptr<Tile>)
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_b020);
        let released = Rc::new(RefCell::new(vec![]));
        let tile = releasing_tile(e, TYPE_IMAGE, &released);
        let (model, _, property) = model_with_shape(e);
        e.set(tile, Tile::spModel, Ptr::new(model));

        let plain = releasing_tile(e, TYPE_RECT, &released);
        let (menu_tile, _) = make_menu_tile(e, 1);
        add_child(e, tile, plain);
        add_child(e, tile, menu_tile);

        args![tile].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn play_tile_sound() {
    Diff::new(entry!(
        0x00a0_b110,
        tile_graph::play_tile_sound(Ptr<Tile>, i32)
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_b110);
        e.map(0x011f_6000, 0x1000);
        install_value_array_doubles(e);
        let (menu_tile, menu) = make_menu_tile(e, 1);
        let child = typed_tile(e, TYPE_RECT);
        add_child(e, menu_tile, child);

        let root = typed_tile(e, TYPE_RECT);
        e.set(menu_tile, Tile::pParent, root);
        let name = cstring(e, "UIMenuOK");
        let value = give_trait(e, child, TRAIT_STRING, 0.0);
        e.set(value, TileValue::strValue, Ptr::new(name));
        e.set_global(AUDIO_MANAGER, 0x4444_0000u32);
        let source = e.mem.alloc(12);
        e.mem.set_u32(source, 77);
        e.mem.set_u8(source + 4, 1);
        e.mem.set_u32(source + 8, 99);
        e.register_double(GET_SOUND_HANDLE_BY_NAME, move |_, _| source.into_ret());
        let played = Rc::new(RefCell::new(vec![]));
        let seen = played.clone();
        e.register_double(SOUND_HANDLE_PLAY, move |e, a| {
            seen.borrow_mut().push((
                e.mem.u32(a[0]),
                e.mem.u8(a[0] + 4),
                e.mem.u32(a[0] + 8),
                a[1],
            ));
            Ret::default()
        });
        // The menu does not ask for sounds yet (its word at +0x24 is 0).
        args![child, TRAIT_STRING].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn get_shader_property() {
    Diff::new(entry!(
        0x00a0_b1f0,
        tile_graph::get_shader_property(Ptr<Tile>) -> Ptr
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_b1f0);
        let tile = typed_tile(e, TYPE_IMAGE);
        args![tile].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn set_alpha_and_color() {
    Diff::new(entry!(
        0x00a0_b280,
        tile_graph::set_alpha_and_color(Ptr<Tile>, Ptr, f32, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_b280);
        let tile = typed_tile(e, TYPE_IMAGE);
        let model = e.mem.alloc(0xb0);
        let children = e.mem.alloc(16);

        let property = e.mem.alloc(0x80);
        let mut vtables = vec![];
        for answer in [0u32, 1] {
            let vtable = e.mem.alloc(0x40);
            let function = 0x7400_0000 + vtable;
            e.mem.set_u32(vtable + 0x18, function);
            e.register_double(function, move |_, a| {
                if answer == 0 {
                    0u32.into_ret()
                } else {
                    a[0].into_ret()
                }
            });
            let object = e.mem.alloc(0x40);
            e.mem.set_u32(object, vtable);
            vtables.push(object);
        }
        e.mem.set_u32(children, vtables[0]);
        e.mem.set_u32(children + 4, 0);
        e.mem.set_u32(children + 8, vtables[1]);
        e.mem.set_u32(model + 0xa0, children);
        e.mem.set_u16(model + 0xa6, 3);
        let geometry = vtables[1];
        e.register_double(NI_OBJECT_GET_PROPERTY, move |_, a| {
            assert_eq!((a[0], a[1]), (geometry, 3));
            property.into_ret()
        });
        let color = e.mem.alloc(16);
        for (slot, value) in [0.1f32, 0.2, 0.3, 0.4].iter().enumerate() {
            e.mem.set_f32(color + 4 * slot as u32, *value);
        }
        args![tile, model, 0.5f32, color].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn apply_system_color() {
    Diff::new(entry!(
        0x00a0_b350,
        tile_graph::apply_system_color(Ptr<Tile>, i32, f32)
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_b350);

        install_value_array_doubles(e);
        let parent = tile_with_color(e, 3.0);

        let inheriting = typed_tile(e, TYPE_RECT);
        let other = tile_with_color(e, 4.0);
        add_child(e, parent, inheriting);
        add_child(e, parent, other);
        args![parent, 3i32, 0.0f32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn queue_system_color() {
    Diff::new(entry!(
        0x00a0_b420,
        tile_graph::queue_system_color(Ptr<Tile>, Ptr, f32)
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_b420);

        install_value_array_doubles(e);
        let parent = tile_with_color(e, 3.9);
        let inheriting = typed_tile(e, TYPE_RECT);
        let other = tile_with_color(e, 8.0);
        add_child(e, parent, inheriting);
        add_child(e, parent, other);

        let second = e.mem.alloc(8);
        e.mem.set_i32(second, 3);
        let first = e.mem.alloc(8);
        e.mem.set_i32(first, 2);
        e.mem.set_u32(first + 4, second);
        args![parent, first, 0.0f32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn recursive_rotation_update() {
    Diff::new(entry!(
        0x00a0_b520,
        tile_graph::recursive_rotation_update(Ptr<Tile>)
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_b520);
        install_value_array_doubles(e);
        let sets = Rc::new(RefCell::new(vec![]));
        let seen = sets.clone();
        e.register_double(VALUE_SET_FLOAT, move |e, a| {
            seen.borrow_mut()
                .push((e.mem.i32(a[0]), f32::from_bits(a[1]), a[2]));
            Ret::default()
        });
        let parent = typed_tile(e, TYPE_RECT);
        for (id, value) in [
            (TRAIT_X, 10.0),
            (TRAIT_Y, 20.0),
            (TRAIT_ROTATE_AXIS_X, 3.17),
            (TRAIT_ROTATE_AXIS_Y, 4.21),
            (TRAIT_ROTATE_ANGLE, 0.5),
            (TRAIT_LOCUS, 1.0),
        ] {
            give_trait(e, parent, id, value);
        }
        let child = typed_tile(e, TYPE_RECT);
        give_trait(e, child, TRAIT_X, 1.0);
        give_trait(e, child, TRAIT_Y, 2.0);
        add_child(e, parent, child);

        push_list(e, parent.at(Tile::xChildren), 0);
        args![parent].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a0_b520,
        tile_graph::recursive_rotation_update(Ptr<Tile>)
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_b520);
        provide_constants(e);
        install_value_array_doubles(e);
        e.register(VALUE_SET_FLOAT, |_, _| Ret::default());
        for (address, value) in [
            (DEFAULT_TRANSLATION, 1.0f32),
            (DEFAULT_TRANSLATION + 4, 2.0),
            (DEFAULT_TRANSLATION + 8, 3.0),
        ] {
            e.set_global(address, value);
        }
        e.set_global(DEPTH_SCALE, -0.5f64);

        e.register(MATRIX_MAKE_Y_ROTATION, |e, a| {
            for slot in 0..9u32 {
                e.mem
                    .set_f32(a[0] + slot * 4, if slot % 4 == 0 { 1.0 } else { 0.0 });
            }
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        e.register(MATRIX_TIMES_POINT, |e, a| {
            for axis in 0..3u32 {
                let value = e.mem.f32(a[2] + axis * 4) * 2.0;
                e.mem.set_f32(a[1] + axis * 4, value);
            }
            a[1].into_ret()
        });
        e.register(POINT_ADD, |e, a| {
            for axis in 0..3u32 {
                let value = e.mem.f32(a[0] + axis * 4) + e.mem.f32(a[2] + axis * 4);
                e.mem.set_f32(a[1] + axis * 4, value);
            }
            a[1].into_ret()
        });
        e.register(POINT_SUBTRACT, |e, a| {
            for axis in 0..3u32 {
                let value = e.mem.f32(a[0] + axis * 4) - e.mem.f32(a[2] + axis * 4);
                e.mem.set_f32(a[1] + axis * 4, value);
            }
            a[1].into_ret()
        });
        let parent = typed_tile(e, TYPE_RECT);
        let child = typed_tile(e, TYPE_IMAGE);
        for (id, value) in [
            (TRAIT_X, 10.0),
            (TRAIT_Y, 20.0),
            (TRAIT_DEPTH, 4.0),
            (TRAIT_ROTATE_AXIS_X, 5.0),
            (TRAIT_ROTATE_AXIS_Y, 6.0),
            (TRAIT_ROTATE_ANGLE, 1.5),
            (TRAIT_LOCUS, 1.0),
        ] {
            give_trait(e, child, id, value);
        }
        add_child(e, parent, child);

        let model = e.mem.alloc(0xb0);
        let array = e.mem.alloc(8);
        e.set(child, Tile::spModel, Ptr::new(model));
        e.mem.set_u32(model + 0xa0, array);
        e.mem.set_u16(model + 0xa8, 2);
        let mut objects = vec![];
        for in_chain in [true, false] {
            let record = e.mem.alloc(8);
            let rtti = if in_chain { SHAPE_RTTI } else { 0 };
            e.mem.set_u32(record + 4, rtti);
            let vtable = e.mem.alloc(0x10);
            let function = 0x7500_0000 + vtable;
            e.mem.set_u32(vtable + 8, function);
            e.register_double(function, move |_, _| record.into_ret());
            let object = e.mem.alloc(0x80);
            e.mem.set_u32(object, vtable);
            objects.push(object);
        }
        e.mem.set_u32(array, objects[0]);
        e.mem.set_u32(array + 4, objects[1]);
        args![parent].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn make_item() {
    Diff::new(entry!(0x00a0_b950, tile_graph::make_item(i32, f32, Ptr, i32, i32) -> Ptr<TileTemplateItem>)).with(check).setup(|e,_|{
        tile_engine(e,0x00a0_b950);
        e.register(TEMPLATE_ITEM_CONSTRUCT, |_, a| a[0].into_ret());
        let text = cstring(e, "t");

args![4i32,2.5f32,text,9i32,33i32].to_vec()}).run().assert_same();
}
#[test]
fn text_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00a0_bbf0,
        tile_graph::text_scalar_deleting_destructor(Ptr<Tile>, u32) -> Ptr<Tile>
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_bbf0);
        let tile: Ptr<Tile> = e.new_object();
        e.set(tile, Tile::uiFlags, FLAG_RELEASED);

        // is deleted with bit 0 of the flags.
        args![tile, 1u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn construct_3d() {
    Diff::new(entry!(
        0x00a0_bc80,
        tile_graph::construct_3d(Ptr<Tile>) -> Ptr<Tile>
    ))
    .with(check)
    .setup(|e, _| {
        tile_engine(e, 0x00a0_bc80);
        let tile: Ptr<Tile> = Ptr::new(e.mem.alloc(0x50));
        for offset in (0x38..0x50).step_by(4) {
            e.mem.set_u32(tile.addr() + offset, 0xdead_beef);
        }

        args![tile].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn init_item() {
    Diff::new(entry!(
        0x00a0_c220,
        tile_graph::init_item(
            Ptr<TileTemplateItem>,
            i32,
            f32,
            Ptr,
            u32,
            i32,
        ) -> Ptr<TileTemplateItem>
    ))
    .with(check)
    .setup(|e, _| {
        batch4_engine(e, 0x00a0_c220);

        let item: Ptr<TileTemplateItem> = e.new_object();
        let string = item.at(TileTemplateItem::xStr);
        e.set(string, BSStringT::pString, 0x1111);
        e.set(string, BSStringT::sLen, 9);
        e.set(string, BSStringT::sMaxLen, 9);
        let text = cstring(e, "hello");
        args![item, -1i32, 2.5f32, text, 4001u32, 42i32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn next_entry() {
    Diff::new(entry!(
        0x00a0_c850,
        tile_graph::next_entry(Ptr<NiTPointerMap>, u32, u32, u32)
    ))
    .with(check)
    .inputs(&[engine_core::typed::diff::Input::Of(&[1, 2, 3])])
    .setup(|e, c| {
        batch4_engine(e, 0x00a0_c850);
        install_map_vtable(e);
        let map = make_map(e, 4, false);
        let table = e.get(map, NiTPointerMap::m_ppkHashTable);
        for key in [1u32, 5, 2, 3] {
            let bucket = table + 4 * (key % 4);
            let node = e.mem.alloc(12);
            e.mem.set_u32(node, e.mem.u32(bucket));
            e.mem.set_u32(node + 4, key);
            e.mem.set_u32(node + 8, key * 10);
            e.mem.set_u32(bucket, node);
        }
        e.mem.set_u32(map.addr() + 12, 4);
        let slot = e.mem.alloc(12);
        e.mem.set_u32(slot, e.mem.u32(table + 4 * c.word(0)));
        args![map, slot, slot + 4, slot + 8].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn set_at() {
    Diff::new(entry!(
        0x00a0_c900,
        tile_graph::set_at(Ptr<NiTPointerMap>, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        batch4_engine(e, 0x00a0_c900);
        install_map_vtable(e);

        let replacing = make_map(e, 4, false);
        args![replacing, 5u32, 50u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn prepend() {
    Diff::new(entry!(
        0x00a0_c9f0,
        tile_graph::prepend(Ptr<NiTPointerList>, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        batch4_engine(e, 0x00a0_c9f0);
        let list: Ptr<NiTPointerList> = e.new_object();
        let slot = e.mem.alloc(4);
        e.mem.set_u32(slot, 1);
        args![list, slot].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn insert_after() {
    Diff::new(entry!(
        0x00a0_ca70,
        tile_graph::insert_after(Ptr<NiTPointerList>, u32, Ptr) -> u32
    ))
    .with(check)
    .setup(|e, _| {
        batch4_engine(e, 0x00a0_ca70);
        let list: Ptr<NiTPointerList> = e.new_object();
        let slot = e.mem.alloc(4);
        let first = e.mem.alloc(12);
        e.mem.set_u32(first + 8, 1);
        e.set(list, NiTPointerList::m_pkHead, first);
        e.set(list, NiTPointerList::m_pkTail, first);
        e.set(list, NiTPointerList::m_uiCount, 1);

        e.mem.set_u32(slot, 3);
        args![list, first, slot].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn bs_simple_list_fade_control_remove() {
    Diff::new(entry!(
        0x00a0_cbe0,
        tile_graph::bs_simple_list_fade_control_remove(Ptr<BSSimpleList>, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        batch4_engine(e, 0x00a0_cbe0);

        let list = make_simple_list(e, &[1, 2, 3]);
        let slot = e.mem.alloc(4);
        let second = e.get(list, BSSimpleList::m_pkNext);
        let third = e.mem.u32(second + 4);

        e.mem.set_u32(slot, 2);
        args![list, slot].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn alloc_node() {
    Diff::new(entry!(0x00a0_d280, tile_graph::alloc_node(Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            batch4_engine(e, 0x00a0_d280);

            let map = make_map(e, 7, false);

            args![map].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn free_node() {
    Diff::new(entry!(0x00a0_d7c0, tile_graph::free_node(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            batch4_engine(e, 0x00a0_d7c0);

            let map = make_map(e, 2, false);
            let node = zeroed_block(e, 12);
            e.mem.set_u32(node + 8, 0x55);
            args![map, node].to_vec()
        })
        .run()
        .assert_same();
}

pub(super) fn xml_map(e: &mut Engine) {
    batch4_engine(e, 0x00a0_c900);
    install_map_vtable(e);
    let map = make_map(e, 4, false);
    let image = e.mem.bytes(map.addr(), 0x14);
    e.mem.write(0x011f_34f4, &image);
}
