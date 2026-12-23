//! Tile trees, XML templates, trait actions, clipping and fade controls.
use super::FAMILY;
use engine_core::prelude::*;

pub use super::{
    menu_archive::{BuildStorage, TileTemplate, XmlStorage},
    widget::Tile,
};
use engine_core::types::{BSSimpleArray, BSSimpleList, BSStringT, NiTPointerList, NiTPointerMap};
use engine_core::units::platform::MEMORY_MANAGER;
crate::image! {
    /// `TileValue` (Xbox PDB), using PC field offsets.
    pub struct TileValue / TileValueImage: 0x14 {
        0x00 eIndex: i32,
        0x04 pParent: Ptr<Tile>,
        0x08 fValue: f32,
        0x0c strValue: Ptr,
        0x10 pActionListA: Ptr,
    }
}

crate::image! {
    /// `TileTemplateItem` (Xbox PDB), using PC field offsets.
    pub struct TileTemplateItem / TileTemplateItemImage: 0x18 {
        0x00 iCmd: i32,
        0x04 fVal: f32,
        0x08 xStr: Inline<BSStringT> = [u8; 8],
        0x10 u: u32,
        0x14 iLine: i32,
    }
}

crate::image! {
    /// `FadeControl` (Xbox PDB), using PC field offsets.
    pub struct FadeControl / FadeControlImage: 0x1c {
        0x00 fStartValue: f32,
        0x04 fEndValue: f32,
        0x08 uiStartTime: u32,
        0x0c fDurationMillis: f32,
        0x10 iTrait: i32,
        0x14 pParent: Ptr<Tile>,
        0x18 eFadeType: i32,
    }
}

crate::image! {
    /// `ValueAction` (Xbox PDB), using PC field offsets.
    pub struct ValueAction / ValueActionImage: 0x10 {
        0x00 vtable: u32,
        0x04 eActionType: i32,
        0x08 pnext: Ptr,
        0x0c fValue: f32,
    }
}

crate::image! {
    /// `Extra` (Xbox PDB), using PC field offsets.
    pub struct Extra / ExtraImage: 0x14 {
        0x00 bytes_00: [u8; 12],
        0x0c pTile: Ptr<Tile>,
        0x10 pNode: Ptr,
    }
}

pub(crate) const TILE_CRITICAL_SECTION: u32 = 0x011f_3330;

pub(crate) const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

pub(crate) const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

pub(crate) const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

pub(crate) const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const VALUE_DESTROY: u32 = 0x00a0_9330;

const VALUE_CALCULATE_VALUE: u32 = 0x00a0_9410;

const DIRTY_TILES_LIST: u32 = 0x011f_3318;

const HIBERNATING_TILES_LIST: u32 = 0x011f_3324;

const HIBERNATING_TILE_COUNT: u32 = 0x011f_32d8;

const HAS_360_CONTROLLER: u32 = 0x011d_8a84;

const CONSOLE_UI_BYTE: u32 = 0x011d_8c50;

const STRING_FORMAT: u32 = 0x0040_6f60;

const PRINT_ERROR: u32 = 0x005b_5e40;

const TILE_EXTRA_DATA_KEY: u32 = 0x011f_34cc;

pub const UIO_READ_FILE_SITE: u32 = 0x00a0_1b87;

pub const UIO_FINAL_POST_PARSE_SITE: u32 = 0x00a0_3923;

const TEXT_TABLE: u32 = 0x011f_32f4;

const TEXT_TABLE_BUCKET_COUNT: u32 = 0x011f_32f8;

const TEXT_TABLE_BUCKETS: u32 = 0x011f_32fc;

const TRAIT_EXTRA_DATA_MAP: u32 = 0x011f_3308;

const TEXT_TABLE_USER_NEXT_ID: u32 = 0x011a_6d74;

const FIRST_USER_TEXT_ID: i32 = 10000;

const TEXTURE_ENTRY_LIST: u32 = 0x011f_3350;

const FADE_CONTROLS_LIST: u32 = 0x011f_3348;

const XML_ERROR_FLAG: u32 = 0x011f_32c8;

const INTERFACE_LOCK_OWNER: u32 = 0x011f_4748;

const VTABLE_TILE: u32 = 0x0106_ed9c;

const VTABLE_TILE_RECT: u32 = 0x0106_ed70;

const VTABLE_TILE_TEXT: u32 = 0x0109_4878;

const VTABLE_TILE_MENU: u32 = 0x0106_ed44;

const EMPTY_NAME: u32 = 0x0101_1584;

const SOLID_TEXTURE_NAME: u32 = 0x0109_4a70;

const DEFAULT_ATLAS_NAME: u32 = 0x011f_336c;

const XML_ERROR_FORMAT: u32 = 0x0109_4a08;

const MSG_BASE_TILE_NOT_RELEASED: u32 = 0x0109_3f44;

const MSG_UNABLE_TO_CREATE_TILE: u32 = 0x0109_4a88;

const MSG_EMPTY_TAG_NAME: u32 = 0x0109_4a3c;

const MSG_ATTRIBUTE_NO_VALUE: u32 = 0x0109_49f0;

const MSG_MISSING_ATTRIBUTE_NAME: u32 = 0x0109_49d8;

const MSG_UNEXPECTED_WORD: u32 = 0x0109_49b0;

const MSG_MISSING_ATTRIBUTE_VALUE: u32 = 0x0109_4970;

const MSG_CLOSE_TAG_MARKER: u32 = 0x0109_4934;

const MSG_UNBALANCED_CLOSE_PAIR: u32 = 0x0109_4904;

const MSG_UNBALANCED_END_OF_TAG: u32 = 0x0109_48dc;

const MSG_BUFFER_TOO_SMALL: u32 = 0x0109_498c;

const MSG_TRAIT_OUTSIDE_TILE: u32 = 0x0109_4b78;

const MSG_ACTION_OUTSIDE_TRAIT: u32 = 0x0109_4b4c;

const MSG_ACTION_LINK_OUTSIDE_TRAIT: u32 = 0x0109_4b18;

const MSG_ACTION_BEGUN_OUTSIDE_TRAIT: u32 = 0x0109_4aec;

const MSG_ACTION_ENDED_OUTSIDE_TRAIT: u32 = 0x0109_4ac0;

const ZERO: u32 = 0x0101_2060;

const NO_TRAIT_VALUE: u32 = 0x0109_4ba8;

const HOT_RECT_TYPE_VALUE: u32 = 0x0109_4a80;

const MINUS_ONE: u32 = 0x0101_2054;

const TWO_FIFTY_FIVE: u32 = 0x0102_3cd8;

const INCLUDE_TAG: u32 = 0x0109_4a64;

const QUOTE_DELIMITER: u32 = 0x0102_1184;

const PREFAB_PATH_FORMAT: u32 = 0x0109_4a4c;

const READ_BUFFER_LIMIT: i32 = 0x1000;

const FRAME_BELOW_EBP: u32 = 0x2114;

const NAME_BUFFER_SIZE: u32 = 0x104;

const TLS_CURRENT_LINE: u32 = 0x2b4;

const XENON_NAME: u32 = 0x0106_f490;

const XBOX_NAME: u32 = 0x0106_f488;

const WIDESCREEN_NAME: u32 = 0x0109_47c8;

pub(crate) const TYPE_RECT: u32 = 0x385;

pub(crate) const TYPE_IMAGE: u32 = 0x386;

pub(crate) const TYPE_TEXT: u32 = 0x387;

pub(crate) const TYPE_3D: u32 = 0x388;

pub(crate) const TYPE_MENU: u32 = 0x389;

pub(crate) const TYPE_HOT_RECT: u32 = 0x38a;

pub(crate) const TYPE_RADIAL: u32 = 0x38c;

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

pub(crate) const FLAG_TILE_LOADING: u32 = 0x10000;

pub(crate) const TRAIT_NONE: i32 = i32::MIN;

pub(crate) const TRAIT_X: i32 = 0xfa1;

pub(crate) const TRAIT_Y: i32 = 0xfa2;

pub(crate) const TRAIT_VISIBLE: i32 = 0xfa3;

pub(crate) const TRAIT_CLASS: i32 = 0xfa4;

pub(crate) const TRAIT_CLIP_WINDOW: i32 = 0xfa6;

pub(crate) const TRAIT_LOCUS: i32 = 0xfa8;

pub(crate) const TRAIT_ALPHA: i32 = 0xfa9;

pub(crate) const TRAIT_ID: i32 = 0xfaa;

pub(crate) const TRAIT_DEPTH: i32 = 0xfad;

pub(crate) const TRAIT_CLIPS: i32 = 0xfae;

pub(crate) const TRAIT_TARGET: i32 = 0xfaf;

pub(crate) const TRAIT_HEIGHT: i32 = 0xfb0;

pub(crate) const TRAIT_WIDTH: i32 = 0xfb1;

pub(crate) const TRAIT_RED: i32 = 0xfb2;

pub(crate) const TRAIT_GREEN: i32 = 0xfb3;

pub(crate) const TRAIT_BLUE: i32 = 0xfb4;

pub(crate) const TRAIT_JUSTIFY: i32 = 0xfb7;

pub(crate) const TRAIT_FONT: i32 = 0xfb9;

pub(crate) const TRAIT_WRAP_WIDTH: i32 = 0xfba;

pub(crate) const TRAIT_WRAP_LIMIT: i32 = 0xfbb;

pub(crate) const TRAIT_WRAP_LINES: i32 = 0xfbc;

pub(crate) const TRAIT_PAGE_NUM: i32 = 0xfbd;

pub(crate) const TRAIT_IS_HTML: i32 = 0xfbe;

pub(crate) const TRAIT_CROP_Y: i32 = 0xfbf;

pub(crate) const TRAIT_CROP_X: i32 = 0xfc0;

pub(crate) const TRAIT_STRING: i32 = 0xfc4;

pub(crate) const TRAIT_FILENAME: i32 = 0xfcc;

pub(crate) const TRAIT_SYSTEM_COLOR: i32 = 0xff4;

pub(crate) const TRAIT_BRIGHTNESS: i32 = 0xff5;

pub(crate) const TRAIT_LINE_GAP: i32 = 0xff7;

pub(crate) const TRAIT_TEX_ATLAS: i32 = 0xff9;

pub(crate) const TRAIT_ROTATE_ANGLE: i32 = 0xffa;

pub(crate) const TRAIT_ROTATE_AXIS_X: i32 = 0xffb;

pub(crate) const TRAIT_ROTATE_AXIS_Y: i32 = 0xffc;

const TAG_VALUE: i32 = 0xbb9;

const TAG_NAME: i32 = 0xbba;

const ACTION_LEFT_PAREN: i32 = 0x7e8;

const ACTION_RIGHT_PAREN: i32 = 0x7e9;

const TI_ACTION_START: i32 = 2;

const TI_ACTION_END: i32 = 3;

const TI_TRAIT_START: i32 = 4;

const TI_TRAIT_END: i32 = 5;

const TI_TILE_START: i32 = 6;

const TI_TILE_END: i32 = 7;

const TI_SIMPLE_TRAIT: i32 = 8;

const TI_SIMPLE_ACTION: i32 = 9;

const TI_TRAIT_LINK: i32 = 10;

pub(crate) const UPDATE_MASK: u32 = 0x3ff;

pub(crate) const TRAIT_STACKING_TYPE: i32 = 0xfa7;

pub(crate) const TRAIT_CHILD_COUNT: i32 = 0xfb6;

pub(crate) const TRAIT_ZOOM: i32 = 0xfb8;

pub(crate) const TRAIT_FILE_WIDTH: i32 = 0xfcd;

pub(crate) const TRAIT_FILE_HEIGHT: i32 = 0xfce;

const VA_REF: i32 = 2023;

const FADE_STANDARD: i32 = 0;

const FADE_NONLINEAR_LONG_DARK_REPEATING: i32 = 1;

const FADE_BLINK_THRICE: i32 = 2;

const FADE_BLINK_FAST_FADE: i32 = 3;

const FADE_IN_HOLD_FADE_OUT: i32 = 4;

const FLASH_COUNT_NAME: u32 = 0x0109_4c00;

const TOTAL_FLASH_COUNT_NAME: u32 = 0x0109_4bec;

const NEEDS_CHECK_HIBERNATE: u32 = 0x011f_32c9;

const TILES_UPDATED_THIS_FRAME: u32 = 0x011f_32d4;

const INTERFACE_MANAGER: u32 = 0x011d_8a80;

const VTABLE_FLOAT_ACTION: u32 = 0x0109_4c2c;

const VTABLE_REF_VALUE_ACTION: u32 = 0x0109_4c44;

const TICK_COUNT_IMPORT: u32 = 0x00fd_f060;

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

const MENU_CLASS_FIRST: i32 = 0x3e9;

const MENU_CLASS_LAST: i32 = 0x43c;

const MENU_CLASS_TABLE: u32 = 0x011f_350c;

const MENU_CLASS_COUNT: u32 = 0x011f_3512;

pub(crate) const TRAIT_TILE: i32 = 0xfb5;

pub(crate) const FLAG_MANUAL_UPDATE_TRIS: u32 = 0x8000;

const EMPTY_TEXTURE_NAME: u32 = 0x0109_4bc8;

const HUNDRED_FLOAT: u32 = 0x0101_6410;

const HUNDRED_DOUBLE: u32 = 0x0101_7a40;

const DEFAULT_TRANSLATION: u32 = 0x011f_426c;

const DEPTH_SCALE: u32 = 0x0106_f290;

const SHAPE_RTTI: u32 = 0x011f_4a40;

const ID_VALUE_111: u32 = 0x0106_ebc0;

const HIGHLIGHT_BOX_NAME: u32 = 0x0106_f898;

const HIGHLIGHT_RED: u32 = 0x0109_4bc4;

const HIGHLIGHT_ALPHA: u32 = 0x0101_df44;

const TEXTURE_DIRECTORY: u32 = 0x0103_3e9c;

const ATLAS_DELIMITERS: u32 = 0x0109_4be8;

const ATLAS_DELIMITERS_NO_TAB: u32 = 0x0109_4be4;

const STD_STRING_NPOS: u32 = 0x0101_73f0;

const UNDERSCORE_NAME_FORMAT: u32 = 0x0109_4c50;

const FLOAT_SCAN_FORMAT: u32 = 0x0109_4cf0;

const NO_VALUE_FLOAT: u32 = 0x0109_4cf4;

const TEMPLATE_MARKER_VALUE: u32 = 0x0109_4ce8;

const TILE_TYPE_FIRST_DOUBLE: u32 = 0x0109_4ca0;

const TILE_TYPE_LAST_DOUBLE: u32 = 0x0109_4c98;

const TRAIT_ID_FIRST_DOUBLE: u32 = 0x0109_4c90;

const TRAIT_ID_LAST_DOUBLE: u32 = 0x0109_4c88;

const ACTION_ID_FIRST_DOUBLE: u32 = 0x0107_3490;

const ACTION_ID_LAST_DOUBLE: u32 = 0x0109_4c80;

const MSG_NESTED_TEMPLATES: u32 = 0x0109_4ca8;

const MSG_BAD_TRAIT_OR_ACTION: u32 = 0x0109_4c58;

const TAG_SRC: i32 = 0xbbb;

const TAG_TRAIT: i32 = 0xbbc;

const TRAIT_ID_FIRST: i32 = 0xfa1;

const TRAIT_ID_LAST: i32 = 0x101d;

const ACTION_ID_FIRST: i32 = 2000;

const ACTION_ID_LAST: i32 = 0x7e9;

const TI_BAD: i32 = -1;

const ITEM_POOL: u32 = 0x011f_329c;

const ITEM_POOL_COUNT: u32 = 0x011f_32dc;

const VTABLE_EXTRA: u32 = 0x0109_4cfc;

const AUDIO_MANAGER: u32 = 0x011f_6d98;

const TILE_SOUND_FLAGS: u32 = 0x121;

const VTABLE_TILE_3D: u32 = 0x0109_48ac;

const MAP_SLOT_HASH: u32 = 0x4;

const MAP_SLOT_KEYS_EQUAL: u32 = 0x8;

const MAP_SLOT_INIT_NODE: u32 = 0xc;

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

const JIP_FADE_TYPE_5: u32 = 0x00a0_8718;

const JIP_FADE_TYPE_6: u32 = 0x00a0_871c;
fn not_less(a: f64, b: f64) -> bool {
    a.partial_cmp(&b) != Some(std::cmp::Ordering::Less)
}

fn not_greater(a: f64, b: f64) -> bool {
    a.partial_cmp(&b) != Some(std::cmp::Ordering::Greater)
}

fn enter_critical_section(e: &mut Engine, section: u32) {
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
}

fn leave_critical_section(e: &mut Engine, section: u32) {
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
}

pub(crate) fn allocate(e: &mut Engine, size: u32) -> Ptr {
    e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, size]).ptr()
}

fn differs_from_zero(e: &Engine, value: f32) -> bool {
    f64::from(value) != e.global::<f64>(ZERO)
}

fn float_to_int_rounded(value: f32) -> i32 {
    engine_core::x87::fistp(f64::from(value))
}

fn float_to_int(e: &mut Engine, value: f32) -> i32 {
    typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, f64::from(value)); registers f64::from(value)).i32()
}

fn tile_type(e: &mut Engine, tile: Ptr<Tile>) -> u32 {
    e.vcall(tile.addr(), 0xc, &[]).u32()
}

fn storage_template(e: &Engine, storage: Ptr<BuildStorage>) -> Ptr<TileTemplate> {
    let current = e.get(storage, BuildStorage::pCurrentTemplate);
    if current.is_null() {
        e.get(storage, BuildStorage::pTemplate)
    } else {
        current
    }
}

fn release_reference(e: &mut Engine, object: u32) {
    if object == 0 {
        return;
    }
    if e.call(INTERLOCKED_DECREMENT, &args![object + 4]).i32() == 0 {
        e.vcall(object, 4, &[]);
    }
}

fn remove_from_list(e: &mut Engine, list: u32, tile: Ptr<Tile>) -> bool {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), tile.addr());
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_c730,
            crate::cell_refs::reference_lifecycle::tesobjectrefr_update_frame_bytes_3(
                e,
                crate::word_as(list),
                crate::word_as(slot)
            )
        ) != 0
    })
}

fn add_pair(
    e: &mut Engine,
    storage: Ptr<BuildStorage>,
    command: i32,
    text: u32,
    line: i32,
    flag: u32,
) {
    let template = storage_template(e, storage);
    typed_call!(crate::dispatch::FAMILY, 0x00a0_a410, crate::dispatch::tile_graph::template_add_pair(e, crate::word_as(template), crate::word_as(command), crate::word_as(text), crate::word_as(line), crate::word_as(flag)); words template, command, text, line, flag);
}

fn xml_error(e: &mut Engine, path: Ptr, line: i32, message: u32) {
    e.call(PRINT_ERROR, &args![XML_ERROR_FORMAT, message, path, line]);
    e.set_global(XML_ERROR_FLAG, 1u8);
}

fn push_text_char(e: &mut Engine, buffer: u32, length: &mut u32, c: u8) {
    e.mem.set_u8(buffer + *length, c);
    *length += 1;
    e.mem.set_u8(buffer + *length, 0);
    if i32::from_ne_bytes((*length).to_ne_bytes()) > READ_BUFFER_LIMIT {
        e.call(PRINT_ERROR, &args![MSG_BUFFER_TOO_SMALL]);
    }
}

fn parse_xml(
    e: &mut Engine,
    path: Ptr,
    (data, length): (u32, u32),
    storage: Ptr<BuildStorage>,
    (tag, text, converted): (u32, u32, u32),
) -> bool {
    let mut state = 0;
    let mut trait_id = 0;
    let mut index: u32 = 0;
    let mut used: u32 = 0;
    let mut line: i32 = 1;

    let mut after_word = false;
    let mut in_quote = false;
    let mut closing = false;
    e.mem.set_u8(text, 0);
    while index < length {
        let c = e.mem.u8(data + index);
        let next = |e: &Engine, offset: u32| e.mem.u8(data + index.wrapping_add(offset));
        let ends_tag = |e: &Engine| {
            c == b'>' || (index.wrapping_add(1) < length && c == b'/' && next(e, 1) == b'>')
        };
        let starts_comment = |e: &Engine| {
            index.wrapping_add(3) < length
                && next(e, 1) == b'!'
                && next(e, 2) == b'-'
                && next(e, 3) == b'-'
        };
        match state {
            0 => {
                if c == b'<' {
                    if starts_comment(e) {
                        after_word = false;
                        state = 4;
                    } else {
                        state = 1;
                        e.mem.set_u8(tag, 0);
                        closing = false;
                        used = 0;
                    }
                }
            }
            1 => {
                let tag_empty = e.mem.i8(tag) == 0;
                if tag_empty && c == b'/' {
                    closing = true;
                } else if ends_tag(e) {
                    if !tag_empty {
                        add_pair(e, storage, i32::from(closing), tag, line, 0);
                    } else if !after_word {
                        xml_error(e, path, line, MSG_EMPTY_TAG_NAME);
                        return false;
                    }
                    used = 0;
                    state = if c == b'/' { 2 } else { 3 };
                    after_word = false;
                    line += 1;
                } else if c <= 0x20 {
                    if !tag_empty {
                        add_pair(e, storage, i32::from(closing), tag, line, 0);
                        used = 0;
                        after_word = true;
                        line += 1;
                    }
                } else if after_word {
                    index = index.wrapping_sub(1);
                    state = 5;
                    after_word = false;
                } else {
                    e.mem.set_u8(tag + used, c);
                    used += 1;
                    e.mem.set_u8(tag + used, 0);
                }
            }
            4 => {
                if index.wrapping_add(2) < length
                    && c == b'-'
                    && next(e, 1) == b'-'
                    && next(e, 2) == b'>'
                {
                    index += 2;
                    state = 3;
                    after_word = false;
                }
            }
            5 => {
                if ends_tag(e) {
                    xml_error(e, path, line, MSG_ATTRIBUTE_NO_VALUE);
                    return false;
                }
                if c == b'=' {
                    if e.mem.i8(text) == 0 {
                        xml_error(e, path, line, MSG_MISSING_ATTRIBUTE_NAME);
                        return false;
                    }
                    trait_id = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_1860,
                        crate::dispatch::text_traits::lookup(e, crate::word_as(text))
                    );
                    e.mem.set_u8(text, 0);
                    used = 0;
                    state = 6;
                    after_word = false;
                } else if c <= 0x20 {
                    if e.mem.i8(text) != 0 {
                        trait_id = typed_call!(
                            crate::dispatch::FAMILY,
                            0x00a0_1860,
                            crate::dispatch::text_traits::lookup(e, crate::word_as(text))
                        );
                        e.mem.set_u8(text, 0);
                        used = 0;
                        after_word = true;
                    }
                } else {
                    if after_word {
                        xml_error(e, path, line, MSG_UNEXPECTED_WORD);
                        return false;
                    }
                    push_text_char(e, text, &mut used, c);
                }
            }
            6 => {
                if c == b'"' {
                    in_quote = !in_quote;
                } else if in_quote {
                    push_text_char(e, text, &mut used, c);
                } else if ends_tag(e) {
                    if e.mem.i8(text) != 0 {
                        add_pair(e, storage, trait_id, text, line, 0);
                    } else if !after_word {
                        xml_error(e, path, line, MSG_MISSING_ATTRIBUTE_VALUE);
                        return false;
                    }
                    e.mem.set_u8(text, 0);
                    used = 0;
                    state = if c == b'/' { 2 } else { 3 };
                    after_word = false;
                } else if c <= 0x20 {
                    if e.mem.i8(text) != 0 {
                        add_pair(e, storage, trait_id, text, line, 0);
                        e.mem.set_u8(text, 0);
                        used = 0;
                        after_word = true;
                    }
                } else if after_word {
                    index = index.wrapping_sub(1);
                    state = 5;
                    after_word = false;
                } else {
                    push_text_char(e, text, &mut used, c);
                }
            }
            2 => {
                if c != b'>' {
                    xml_error(e, path, line, MSG_CLOSE_TAG_MARKER);
                    return false;
                }
                add_pair(e, storage, 1, tag, line, 0);
                state = 3;
                e.mem.set_u8(tag, 0);
            }
            _ => {
                if c == b'<' {
                    if starts_comment(e) {
                        state = 4;
                    } else {
                        if e.mem.i8(text) != 0 {
                            let mut last = typed_call!(
                                crate::crt::FAMILY,
                                0x00ec_6130,
                                crate::crt::string::strlen(e, crate::word_as(text))
                            )
                            .wrapping_sub(1);
                            while e.mem.u8(text + last) <= 0x20 {
                                last = last.wrapping_sub(1);
                            }
                            e.mem.set_u8(text + last + 1, 0);
                            if e.mem.i8(text) == i8::from_ne_bytes(b'&'.to_ne_bytes()) {
                                if e.mem.i8(text + 1) == i8::from_ne_bytes(b'-'.to_ne_bytes()) {
                                    let known = typed_call!(
                                        crate::interface::FAMILY,
                                        0x0070_73d0,
                                        crate::interface::interface_cpp_p2::fn_007073d0(
                                            e,
                                            crate::word_as(text),
                                            crate::word_as(converted)
                                        )
                                    );
                                    if known {
                                        add_pair(e, storage, TAG_VALUE, converted, line, 0);
                                    }
                                } else {
                                    add_pair(e, storage, TAG_VALUE, text, line, 0);
                                }
                            } else if e.mem.i8(text) != 0 {
                                add_pair(e, storage, TAG_VALUE, text, line, 1);
                            }
                        }
                        e.mem.set_u8(text, 0);
                        used = 0;
                        closing = false;
                        state = 1;
                        e.mem.set_u8(tag, 0);
                    }
                    after_word = false;
                } else {
                    if index.wrapping_add(1) < length && c == b'/' && next(e, 1) == b'>' {
                        xml_error(e, path, line, MSG_UNBALANCED_CLOSE_PAIR);
                        return false;
                    }
                    if c == b'>' {
                        xml_error(e, path, line, MSG_UNBALANCED_END_OF_TAG);
                        return false;
                    }
                    if c > 0x20 || after_word {
                        push_text_char(e, text, &mut used, c);
                        after_word = true;
                    }
                }
            }
        }
        index = index.wrapping_add(1);
    }
    true
}

fn first_child_object(e: &Engine, model: u32) -> u32 {
    if e.mem.u16(model + 0xa6) == 0 {
        0
    } else {
        e.mem.u32(e.mem.u32(model + 0xa0))
    }
}

fn is_blank_name(e: &Engine, name: u32) -> bool {
    name == 0 || e.mem.i8(name) == 0 || (e.mem.i8(name) == 0x20 && e.mem.i8(name + 1) == 0)
}

fn clear_update_bit(e: &mut Engine, this: Ptr<Tile>, flag: bool, bit: u32) {
    let flags = e.get(this, Tile::uiFlags);
    if flag && flags & bit != 0 {
        e.set(this, Tile::uiFlags, flags ^ bit);
    }
}

fn update_tile_create(e: &mut Engine, this: Ptr<Tile>, flag: bool, result: &mut bool) {
    if e.get(this, Tile::uiFlags) & UPDATE_CREATE == 0 {
        return;
    }
    typed_call!(FAMILY, 0x00a0_8a20, delete_model(e, this));
    if e.vcall(this.addr(), 8, &[]).u32() != 0 {
        if tile_type(e, this) == TYPE_TEXT {
            typed_call!(crate::interface::FAMILY, 0x0070_6dd0, crate::interface::interface_cpp_p2::fn_00706dd0(e, crate::word_as(1u32)); words 1u32);
        }
        *result = true;
        clear_update_bit(e, this, flag, UPDATE_CREATE);
    }
}

fn update_tile_visibility(e: &mut Engine, this: Ptr<Tile>, flag: bool, result: &mut bool) {
    if e.get(this, Tile::uiFlags) & UPDATE_VISIBILITY == 0 {
        return;
    }
    let model = e.get(this, Tile::spModel).addr();
    if model == 0 {
        return;
    }
    let was_culled = e.mem.u32(model + 0x30) & 1 != 0;
    let visible = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(this), crate::word_as(TRAIT_VISIBLE))
    );
    let hidden = f64::from(visible) == e.global::<f64>(ZERO);
    let model = e.get(this, Tile::spModel).addr();
    let object_flags = e.mem.u32(model + 0x30);
    e.mem.set_u32(
        model + 0x30,
        if hidden {
            object_flags | 1
        } else {
            object_flags & !1
        },
    );
    *result = true;
    if was_culled {
        let model = e.get(this, Tile::spModel).addr();
        if e.mem.u32(model + 0x30) & 1 == 0 {
            e.set_global(NEEDS_CHECK_HIBERNATE, 1u8);
        }
    }
    clear_update_bit(e, this, flag, UPDATE_VISIBILITY);
}

fn update_tile_release_texture(e: &mut Engine, this: Ptr<Tile>) {
    if typed_call!(
        crate::interface::FAMILY,
        0x0070_6d70,
        crate::interface::interface_cpp_p2::interface_get_first_chance_texture_release(e)
    ) == 0
    {
        return;
    }
    let model = e.get(this, Tile::spModel).addr();
    if model == 0 {
        return;
    }
    let child = first_child_object(e, model);
    if tile_type(e, this) == TYPE_IMAGE && child != 0 {
        let property = typed_call!(
            crate::cell_refs::FAMILY,
            0x00a5_9d30,
            crate::cell_refs::scenegraph::get_property(
                e,
                crate::word_as(child),
                crate::word_as(3u32)
            )
        );
        if property != 0 {
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00bb_7a10,
                crate::shader::tile_property::set_texture(e, crate::word_as(property), 0)
            );
            typed_call!(
                FAMILY,
                0x00a0_7530,
                add_needs_update(e, this, UPDATE_TEXTURE)
            );
        }
    }
}

fn counted_copy_of_texture(e: &mut Engine, this: Ptr<Tile>) -> u32 {
    let texture = e.mem.u32(this.addr() + 0x3c);
    if texture != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![texture + 4]);
    }
    texture
}

fn update_tile_texture(
    e: &mut Engine,
    this: Ptr<Tile>,
    flag: bool,
    is_image: bool,
    rect: Ptr,
    result: &mut bool,
) {
    if !is_image || e.get(this, Tile::uiFlags) & UPDATE_TEXTURE == 0 {
        return;
    }
    let model = e.get(this, Tile::spModel).addr();
    if model == 0 {
        return;
    }
    let child = first_child_object(e, model);
    if child == 0 {
        return;
    }
    if e.get(this, Tile::uiFlags) & FLAG_PROMOTED == 0
        && !typed_call!(FAMILY, 0x00a0_40a0, is_visible(e, this))
    {
        return;
    }
    let property = typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(e, crate::word_as(child), crate::word_as(3u32))
    );
    if property == 0 {
        return;
    }

    let mut texture = 0u32;
    let value: Ptr<TileValue> = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_0f30,
        crate::dispatch::tile::get_value(e, crate::word_as(this), crate::word_as(TRAIT_FILENAME))
    )
    .cast::<()>()
    .cast();
    let mut actions = 0u32;
    let mut text = 0u32;
    let mut used_placeholder = false;
    if !value.is_null() {
        actions = e.get(value, TileValue::pActionListA).addr();
        text = e.get(value, TileValue::strValue).addr();
    }
    if (text == 0 || e.mem.i8(text) == 0) && actions == 0 {
        typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(this), crate::word_as(TRAIT_FILENAME), crate::word_as(EMPTY_TEXTURE_NAME), crate::word_as(1u32)); words this, TRAIT_FILENAME, EMPTY_TEXTURE_NAME, 1u32);
        text = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11f0,
            crate::dispatch::tile::get_string(
                e,
                crate::word_as(this),
                crate::word_as(TRAIT_FILENAME)
            )
        )
        .cast::<()>()
        .addr();
        used_placeholder = true;
    }
    if text != 0 && e.mem.i8(text) != 0 {
        if used_placeholder
            || !typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_0f30,
                crate::dispatch::tile::get_value(
                    e,
                    crate::word_as(this),
                    crate::word_as(TRAIT_TEX_ATLAS)
                )
            )
            .cast::<()>()
            .is_null()
        {
            e.with_stack(8, |e, atlas_texture_name| {
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_c0e0,
                    crate::magic::lifecycle::construct(
                        e,
                        crate::word_as(atlas_texture_name),
                        crate::word_as(EMPTY_NAME)
                    )
                );
                let atlas = if used_placeholder {
                    e.global::<u32>(DEFAULT_ATLAS_NAME)
                } else {
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_11f0,
                        crate::dispatch::tile::get_string(
                            e,
                            crate::word_as(this),
                            crate::word_as(TRAIT_TEX_ATLAS)
                        )
                    )
                    .cast::<()>()
                    .addr()
                };
                let subtexture = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_11f0,
                    crate::dispatch::tile::get_string(
                        e,
                        crate::word_as(this),
                        crate::word_as(TRAIT_FILENAME)
                    )
                )
                .cast::<()>();
                typed_call!(
                    FAMILY,
                    0x00a0_6dd0,
                    get_texture_atlas_info(
                        e,
                        Ptr::new(atlas),
                        subtexture,
                        atlas_texture_name,
                        rect
                    )
                );
                let copy = counted_copy_of_texture(e, this);
                let name = e.mem.u32(atlas_texture_name.addr());
                let zoom = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_11b0,
                    crate::dispatch::tile::get_float(
                        e,
                        crate::word_as(this),
                        crate::word_as(TRAIT_ZOOM)
                    )
                );
                e.with_stack(4, |e, slot| {
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a1_fa20,
                        crate::dispatch::tile_image::register_texture(
                            e,
                            crate::word_as(name),
                            crate::word_as(this.addr() + 0x38),
                            crate::word_as(slot),
                            crate::word_as(zoom),
                            crate::word_as(copy)
                        )
                    );
                    texture = e.mem.u32(slot.addr());
                });
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_37f0,
                    crate::magic::effect_processing::bs_string_set(
                        e,
                        crate::word_as(atlas_texture_name),
                        Ptr::new(0),
                        0
                    )
                );
            });
        }
        if texture == 0 {
            let copy = counted_copy_of_texture(e, this);
            let zoom = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(this),
                    crate::word_as(TRAIT_ZOOM)
                )
            );
            e.with_stack(4, |e, slot| {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a1_fa20,
                    crate::dispatch::tile_image::register_texture(
                        e,
                        crate::word_as(text),
                        crate::word_as(this.addr() + 0x38),
                        crate::word_as(slot),
                        crate::word_as(zoom),
                        crate::word_as(copy)
                    )
                );
                texture = e.mem.u32(slot.addr());
            });
        }
    }
    if texture != 0 {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00bb_7a10,
            crate::shader::tile_property::set_texture(
                e,
                crate::word_as(property),
                crate::word_as(texture)
            )
        );
        let tiled = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1230,
            crate::dispatch::tile::is_true(e, crate::word_as(this), crate::word_as(TRAIT_TILE))
        );
        e.mem.set_u32(property + 0x8c, if tiled { 2 } else { 0 });
        let mut zoom = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(this), crate::word_as(TRAIT_ZOOM))
        );
        let name = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11f0,
            crate::dispatch::tile::get_string(
                e,
                crate::word_as(this),
                crate::word_as(TRAIT_FILENAME)
            )
        )
        .cast::<()>()
        .addr();

        let width = crate::native::to_float(f64::from(e.vcall(texture, 0x94, &[]).u32()));
        let height = crate::native::to_float(f64::from(e.vcall(texture, 0x98, &[]).u32()));
        let divisor = f64::from(e.mem.f32(this.addr() + 0x38));
        if f64::from(typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(this), crate::word_as(TRAIT_TILE))
        )) == e.global::<f64>(MINUS_ONE_DOUBLE)
        {
            if is_blank_name(e, name) {
                typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(this), crate::word_as(TRAIT_FILE_WIDTH), crate::word_as(width), crate::word_as(1u32)); words this, TRAIT_FILE_WIDTH, width, 1u32);
                typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(this), crate::word_as(TRAIT_FILE_HEIGHT), crate::word_as(height), crate::word_as(1u32)); words this, TRAIT_FILE_HEIGHT, height, 1u32);
            } else {
                let file_width = crate::native::to_float(x87_div(f64::from(width), divisor));
                typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(this), crate::word_as(TRAIT_FILE_WIDTH), crate::word_as(file_width), crate::word_as(1u32)); words this, TRAIT_FILE_WIDTH, file_width, 1u32);
                let file_height = crate::native::to_float(x87_div(f64::from(height), divisor));
                typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(this), crate::word_as(TRAIT_FILE_HEIGHT), crate::word_as(file_height), crate::word_as(1u32)); words this, TRAIT_FILE_HEIGHT, file_height, 1u32);
            }
            typed_call!(
                FAMILY,
                0x00a0_7530,
                add_needs_update(e, this, UPDATE_GEOMETRY)
            );
            zoom = e.global::<f32>(MINUS_ONE);
        }
        if zoom >= 0.0 {
            if f64::from(zoom) == e.global::<f64>(ZERO) {
                zoom = e.global::<f32>(HUNDRED_FLOAT);
            }
            let scale = x87_div(f64::from(zoom), e.global::<f64>(HUNDRED_DOUBLE));
            if is_blank_name(e, name) {
                typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(this), crate::word_as(TRAIT_FILE_WIDTH), crate::word_as(crate::native::to_float(x87_mul(f64::from(width),scale))), crate::word_as(1u32)); words this, TRAIT_FILE_WIDTH, crate::native::to_float(x87_mul(f64::from(width),scale)), 1u32);
                typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(this), crate::word_as(TRAIT_FILE_HEIGHT), crate::word_as(crate::native::to_float(x87_mul(f64::from(height),scale))), crate::word_as(1u32)); words this, TRAIT_FILE_HEIGHT, crate::native::to_float(x87_mul(f64::from(height),scale)), 1u32);
            } else {
                let file_width =
                    crate::native::to_float(x87_div(x87_mul(f64::from(width), scale), divisor));
                typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(this), crate::word_as(TRAIT_FILE_WIDTH), crate::word_as(file_width), crate::word_as(1u32)); words this, TRAIT_FILE_WIDTH, file_width, 1u32);
                let file_height =
                    crate::native::to_float(x87_div(x87_mul(f64::from(height), scale), divisor));
                typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(this), crate::word_as(TRAIT_FILE_HEIGHT), crate::word_as(file_height), crate::word_as(1u32)); words this, TRAIT_FILE_HEIGHT, file_height, 1u32);
            }
            typed_call!(
                FAMILY,
                0x00a0_7530,
                add_needs_update(e, this, UPDATE_GEOMETRY)
            );
        }
        *result = true;
        clear_update_bit(e, this, flag, UPDATE_TEXTURE);
    } else if flag
        && !typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1230,
            crate::dispatch::tile::is_true(e, crate::word_as(this), crate::word_as(TRAIT_VISIBLE))
        )
        && e.get(this, Tile::uiFlags) & UPDATE_TEXTURE != 0
    {
        clear_update_bit(e, this, flag, UPDATE_TEXTURE);
    }
    if texture != 0 {
        release_reference(e, texture);
    }
}

fn update_tile_geometry(
    e: &mut Engine,
    this: Ptr<Tile>,
    flag: bool,
    is_image: bool,
    rect: Ptr,
    result: &mut bool,
) {
    let mut static_geometry = false;
    if e.get(this, Tile::uiFlags) & UPDATE_GEOMETRY != 0 {
        let model = e.get(this, Tile::spModel).addr();
        if model != 0 {
            let child = first_child_object(e, model);

            let geometry = if child != 0 {
                e.vcall(child, 0x1c, &[]).u32()
            } else {
                0
            };
            let data = if geometry != 0 {
                e.mem.u32(geometry + 0xb8)
            } else {
                0
            };
            if data != 0 && e.mem.u16(data + 0xe) & 0x7000 == 0x4000 {
                static_geometry = true;
            }
        }
    }
    if e.get(this, Tile::uiFlags) & UPDATE_GEOMETRY != 0 {
        let model = e.get(this, Tile::spModel).addr();
        if model != 0 {
            let child = first_child_object(e, model);
            let width = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(this),
                    crate::word_as(TRAIT_WIDTH)
                )
            );
            let height = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(this),
                    crate::word_as(TRAIT_HEIGHT)
                )
            );
            let crop_x = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(this),
                    crate::word_as(TRAIT_CROP_X)
                )
            );
            let crop_y = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(this),
                    crate::word_as(TRAIT_CROP_Y)
                )
            );
            if child != 0 && tile_type(e, this) == TYPE_IMAGE {
                update_image_geometry(
                    e,
                    this,
                    is_image,
                    rect,
                    child,
                    static_geometry,
                    [width, height, crop_x, crop_y],
                );
                *result = true;
                let data = e.mem.u32(child + 0xb8);
                if data != 0 {
                    typed_call!(
                        crate::nimain::FAMILY,
                        0x00a6_7050,
                        crate::nimain::geometry_data::set_consistency(e, crate::word_as(data), 0)
                    );
                }
            }
            clear_update_bit(e, this, flag, UPDATE_GEOMETRY);
        }
    }
}

fn update_image_geometry(
    e: &mut Engine,
    this: Ptr<Tile>,
    is_image: bool,
    rect: Ptr,
    child: u32,
    static_geometry: bool,
    size: [f32; 4],
) {
    let [width, height, crop_x, crop_y] = size;
    if !static_geometry {
        let data = e.mem.u32(child + 0xb8);
        if data != 0 && e.mem.u32(data + 0x20) != 0 {
            let vertices = e.mem.u32(data + 0x20);
            let corners = [
                [0.0, 0.0, 0.0],
                [0.0, 0.0, -height],
                [width, 0.0, 0.0],
                [width, 0.0, -height],
            ];
            for (index, corner) in (0u32..).zip(corners.iter()) {
                for (axis, value) in (0u32..).zip(corner.iter()) {
                    e.mem.set_f32(vertices + index * 12 + axis * 4, *value);
                }
            }
        }
    }

    let mut texture_width = width;
    let mut texture_height = height;
    let property = typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(e, crate::word_as(child), crate::word_as(3u32))
    );
    if property != 0 && is_image && e.mem.u32(property + 0x60) != 0 {
        let tiled = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(this), crate::word_as(TRAIT_TILE))
        );
        e.mem.set_u32(
            property + 0x8c,
            if f64::from(tiled) == e.global::<f64>(ZERO) {
                0
            } else {
                2
            },
        );
        let mut zoom = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(this), crate::word_as(TRAIT_ZOOM))
        );
        if f64::from(typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(this), crate::word_as(TRAIT_TILE))
        )) == e.global::<f64>(MINUS_ONE_DOUBLE)
        {
            let texture = e.mem.u32(property + 0x60);
            let file_height = f64::from(e.vcall(texture, 0x98, &[]).u32());
            let ratio = x87_div(f64::from(height), file_height);
            let file_width = f64::from(e.vcall(texture, 0x94, &[]).u32());
            texture_width = crate::native::to_float(x87_mul(file_width, ratio));
        } else if zoom >= 0.0 {
            if f64::from(zoom) == e.global::<f64>(ZERO) {
                zoom = e.global::<f32>(HUNDRED_FLOAT);
            }
            let scale = x87_div(f64::from(zoom), e.global::<f64>(HUNDRED_DOUBLE));
            let name = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11f0,
                crate::dispatch::tile::get_string(
                    e,
                    crate::word_as(this),
                    crate::word_as(TRAIT_FILENAME)
                )
            )
            .cast::<()>()
            .addr();
            let texture = e.mem.u32(property + 0x60);
            if is_blank_name(e, name) {
                let file_width = f64::from(e.vcall(texture, 0x94, &[]).u32());
                texture_width = crate::native::to_float(x87_mul(file_width, scale));
                let file_height = f64::from(e.vcall(texture, 0x98, &[]).u32());
                texture_height = crate::native::to_float(x87_mul(file_height, scale));
            } else {
                let divisor = f64::from(e.mem.f32(this.addr() + 0x38));
                let file_width = f64::from(e.vcall(texture, 0x94, &[]).u32());
                texture_width =
                    crate::native::to_float(x87_div(x87_mul(file_width, scale), divisor));
                let divisor = f64::from(e.mem.f32(this.addr() + 0x38));
                let file_height = f64::from(e.vcall(texture, 0x98, &[]).u32());
                texture_height =
                    crate::native::to_float(x87_div(x87_mul(file_height, scale), divisor));
            }
        }
    }
    let data = e.mem.u32(child + 0xb8);
    let coordinates = e.mem.u32(data + 0x2c);
    if coordinates != 0 {
        let mut left =
            crate::native::to_float(x87_div(f64::from(crop_x), f64::from(texture_width)));
        let mut top =
            crate::native::to_float(x87_div(f64::from(crop_y), f64::from(texture_height)));
        let mut span_x =
            crate::native::to_float(x87_div(f64::from(width), f64::from(texture_width)));
        let mut span_y =
            crate::native::to_float(x87_div(f64::from(height), f64::from(texture_height)));
        if !typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0f30,
            crate::dispatch::tile::get_value(
                e,
                crate::word_as(this),
                crate::word_as(TRAIT_TEX_ATLAS)
            )
        )
        .cast::<()>()
        .is_null()
        {
            let minus_one = e.global::<f64>(MINUS_ONE_DOUBLE);
            e.with_stack(0x10, |e, atlas_rect| {
                let known = f64::from(e.mem.f32(rect.addr() + 4)) != minus_one
                    && f64::from(e.mem.f32(rect.addr() + 12)) != minus_one;
                if known {
                    for index in 0..4 {
                        let value = e.mem.f32(rect.addr() + index * 4);
                        e.mem.set_f32(atlas_rect.addr() + index * 4, value);
                    }
                } else {
                    let subtexture = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_11f0,
                        crate::dispatch::tile::get_string(
                            e,
                            crate::word_as(this),
                            crate::word_as(TRAIT_FILENAME)
                        )
                    )
                    .cast::<()>();
                    let atlas = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_11f0,
                        crate::dispatch::tile::get_string(
                            e,
                            crate::word_as(this),
                            crate::word_as(TRAIT_TEX_ATLAS)
                        )
                    )
                    .cast::<()>();
                    typed_call!(
                        FAMILY,
                        0x00a0_6dd0,
                        get_texture_atlas_info(e, atlas, subtexture, Ptr::NULL, atlas_rect)
                    );
                }
                let rect_left = e.mem.f32(atlas_rect.addr());
                let rect_right = e.mem.f32(atlas_rect.addr() + 4);
                let rect_top = e.mem.f32(atlas_rect.addr() + 8);
                let rect_bottom = e.mem.f32(atlas_rect.addr() + 12);
                let atlas_width =
                    crate::native::to_float(x87_sub(f64::from(rect_right), f64::from(rect_left)));
                let atlas_height =
                    crate::native::to_float(x87_sub(f64::from(rect_bottom), f64::from(rect_top)));
                if atlas_width > 0.0 && atlas_height > 0.0 {
                    left = crate::native::to_float(x87_add(
                        x87_mul(f64::from(left), f64::from(atlas_width)),
                        f64::from(rect_left),
                    ));
                    top = crate::native::to_float(x87_add(
                        x87_mul(f64::from(top), f64::from(atlas_height)),
                        f64::from(rect_top),
                    ));
                    span_x = atlas_width;
                    span_y = atlas_height;
                }
                let mut zoom = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_11b0,
                    crate::dispatch::tile::get_float(
                        e,
                        crate::word_as(this),
                        crate::word_as(TRAIT_ZOOM)
                    )
                );
                if zoom > 0.0 {
                    zoom = crate::native::to_float(x87_div(
                        f64::from(zoom),
                        e.global::<f64>(HUNDRED_DOUBLE),
                    ));
                    let tile_width = f64::from(typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_11b0,
                        crate::dispatch::tile::get_float(
                            e,
                            crate::word_as(this),
                            crate::word_as(TRAIT_WIDTH)
                        )
                    ));
                    let file_width = f64::from(typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_11b0,
                        crate::dispatch::tile::get_float(
                            e,
                            crate::word_as(this),
                            crate::word_as(TRAIT_FILE_WIDTH)
                        )
                    ));
                    span_x = crate::native::to_float(x87_mul(
                        x87_div(tile_width, file_width),
                        f64::from(zoom),
                    ));
                    let tile_height = f64::from(typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_11b0,
                        crate::dispatch::tile::get_float(
                            e,
                            crate::word_as(this),
                            crate::word_as(TRAIT_HEIGHT)
                        )
                    ));
                    let file_height = f64::from(typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_11b0,
                        crate::dispatch::tile::get_float(
                            e,
                            crate::word_as(this),
                            crate::word_as(TRAIT_FILE_HEIGHT)
                        )
                    ));
                    span_y = crate::native::to_float(x87_mul(
                        x87_div(tile_height, file_height),
                        f64::from(zoom),
                    ));
                }
            });
        }
        let right = crate::native::to_float(x87_add(f64::from(span_x), f64::from(left)));
        let bottom = crate::native::to_float(x87_add(f64::from(span_y), f64::from(top)));
        let coordinate_values = [left, top, left, bottom, right, top, right, bottom];
        for (index, value) in (0u32..).zip(coordinate_values.iter()) {
            e.mem.set_f32(coordinates + index * 4, *value);
        }
    }
    if !static_geometry {
        let data = e.mem.u32(child + 0xb8);
        if data != 0 {
            typed_call!(
                crate::particles::FAMILY,
                0x00a6_7090,
                crate::particles::data::mark_as_changed(e, crate::word_as(data), 9)
            );
        }
        let data = e.mem.u32(child + 0xb8);
        let vertices = e.mem.u32(data + 0x20);
        let count = u32::from(e.mem.u16(data + 8));
        typed_call!(
            crate::geometry::FAMILY,
            0x00a7_ee30,
            crate::geometry::bound::compute_from_data(
                e,
                crate::word_as(data + 0x10),
                crate::word_as(count),
                crate::word_as(vertices)
            )
        );
    }
}

fn update_tile_nif(e: &mut Engine, this: Ptr<Tile>, flag: bool, result: &mut bool) {
    if e.get(this, Tile::uiFlags) & UPDATE_NIF_FILE == 0 || e.get(this, Tile::spModel).is_null() {
        return;
    }
    if tile_type(e, this) == TYPE_3D {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a2_0980,
            crate::dispatch::tile_3d::update_nif(e, crate::word_as(this))
        );
    }
    *result = true;
    clear_update_bit(e, this, flag, UPDATE_NIF_FILE);
}

fn default_translation(e: &Engine) -> [f32; 3] {
    [
        e.global::<f32>(DEFAULT_TRANSLATION),
        e.global::<f32>(DEFAULT_TRANSLATION + 4),
        e.global::<f32>(DEFAULT_TRANSLATION + 8),
    ]
}

fn set_translation(e: &mut Engine, object: u32, translation: [f32; 3]) {
    for (axis, value) in (0u32..).zip(translation.iter()) {
        e.mem.set_f32(object + 0x58 + axis * 4, *value);
    }
}

fn update_tile_position(e: &mut Engine, this: Ptr<Tile>, flag: bool, result: &mut bool) {
    if e.get(this, Tile::uiFlags) & UPDATE_POSITION == 0 || e.get(this, Tile::spModel).is_null() {
        return;
    }
    let child_of_root = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(this), crate::word_as(TRAIT_LOCUS))
    ) || {
        let root: Ptr<Tile> = Ptr::new(typed_call!(
            crate::interface::FAMILY,
            0x0070_6cd0,
            crate::interface::interface_cpp_p2::interface_get_menus_root(e)
        ));
        e.get(this, Tile::pParent) == root
    };
    if child_of_root {
        let depth = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(this), crate::word_as(TRAIT_DEPTH))
        );
        let mut translation = default_translation(e);
        translation[0] = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(this), crate::word_as(TRAIT_X))
        );
        translation[2] = -typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(this), crate::word_as(TRAIT_Y))
        );
        translation[1] =
            crate::native::to_float(x87_mul(f64::from(depth), e.global::<f64>(DEPTH_SCALE)));
        let root: Ptr<Tile> = Ptr::new(typed_call!(
            crate::interface::FAMILY,
            0x0070_6cd0,
            crate::interface::interface_cpp_p2::interface_get_menus_root(e)
        ));
        if e.get(this, Tile::pParent) == root {
            let screen_width = typed_call!(
                crate::interface::FAMILY,
                0x0070_6e00,
                crate::interface::interface_cpp_p2::interface_get_screen_width(e)
            );
            translation[0] = crate::native::to_float(x87_sub(
                f64::from(translation[0]),
                x87_div(f64::from(screen_width), e.global::<f64>(TWO)),
            ));
            let screen_height = typed_call!(
                crate::interface::FAMILY,
                0x0070_6df0,
                crate::interface::interface_cpp_p2::interface_get_screen_height(e)
            );
            let sum = x87_add(f64::from(screen_height), f64::from(translation[2]));
            let screen_height = typed_call!(
                crate::interface::FAMILY,
                0x0070_6df0,
                crate::interface::interface_cpp_p2::interface_get_screen_height(e)
            );
            translation[2] = crate::native::to_float(x87_sub(
                sum,
                x87_div(f64::from(screen_height), e.global::<f64>(TWO)),
            ));
        }
        let model = e.get(this, Tile::spModel).addr();
        set_translation(e, model, translation);
        if e.get(this, Tile::uiFlags) & UPDATE_LOCUS != 0 {
            let model = e.get(this, Tile::spModel).addr();
            let mut index = 0u32;
            while model != 0 && index < u32::from(e.mem.u16(model + 0xa8)) {
                let object = if index < u32::from(e.mem.u16(model + 0xa6)) {
                    e.mem.u32(e.mem.u32(model + 0xa0) + index * 4)
                } else {
                    0
                };

                let shape = if object != 0 {
                    e.vcall(object, 0x24, &[]).u32()
                } else {
                    0
                };
                if shape != 0 && e.get(this, Tile::uiFlags) & FLAG_MANUAL_UPDATE_TRIS == 0 {
                    let translation = default_translation(e);
                    set_translation(e, shape, translation);
                }
                index += 1;
            }
        }
        typed_call!(FAMILY, 0x00a0_79d0, update_clipwindows(e, this));
    } else {
        let depth = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(this), crate::word_as(TRAIT_DEPTH))
        );
        let mut translation = default_translation(e);
        let model = e.get(this, Tile::spModel).addr();
        set_translation(e, model, translation);
        translation[0] = crate::native::to_float(x87_add(
            f64::from(typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(e, crate::word_as(this), crate::word_as(TRAIT_X))
            )),
            f64::from(translation[0]),
        ));
        translation[2] = crate::native::to_float(x87_add(
            f64::from(-typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(e, crate::word_as(this), crate::word_as(TRAIT_Y))
            )),
            f64::from(translation[2]),
        ));
        translation[1] = crate::native::to_float(x87_add(
            x87_mul(f64::from(depth), e.global::<f64>(DEPTH_SCALE)),
            f64::from(translation[1]),
        ));
        let model = e.get(this, Tile::spModel).addr();
        let mut index = 0u32;
        while model != 0 && index < u32::from(e.mem.u16(model + 0xa8)) {
            let object = e.mem.u32(e.mem.u32(model + 0xa0) + index * 4);
            let shape = if object == 0 {
                0
            } else {
                let mut rtti = e.vcall(object, 8, &[]).u32();
                while rtti != 0 && rtti != SHAPE_RTTI {
                    rtti = e.mem.u32(rtti + 4);
                }
                if rtti != 0 {
                    object
                } else {
                    0
                }
            };
            let axis_x = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(this),
                    crate::word_as(TRAIT_ROTATE_AXIS_X)
                )
            );
            let axis_z = -typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(this),
                    crate::word_as(TRAIT_ROTATE_AXIS_Y)
                )
            );
            let angle = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(this),
                    crate::word_as(TRAIT_ROTATE_ANGLE)
                )
            );
            let (sine, cosine) = (
                crate::native::to_float((f64::from(angle)).sin()),
                crate::native::to_float((f64::from(angle)).cos()),
            );
            let rotation = [cosine, 0.0, -sine, 0.0, 1.0, 0.0, sine, 0.0, cosine];
            if shape != 0 {
                for (slot, value) in (0u32..).zip(rotation.iter()) {
                    e.mem.set_f32(shape + 0x34 + slot * 4, *value);
                }
                let moved = rotate_about_axis(e, rotation, [axis_x, 0.0, axis_z], translation);
                set_translation(e, shape, moved);
            }
            index += 1;
        }
    }
    *result = true;
    clear_update_bit(e, this, flag, UPDATE_POSITION);
}

fn rotate_about_axis(
    e: &mut Engine,
    rotation: [f32; 9],
    axis: [f32; 3],
    translation: [f32; 3],
) -> [f32; 3] {
    e.with_stack(0x24 + 5 * 12, |e, scratch| {
        let matrix = scratch.addr();
        let axis_at = matrix + 0x24;
        let translation_at = axis_at + 12;
        let rotated_at = translation_at + 12;
        let sum_at = rotated_at + 12;
        let result_at = sum_at + 12;
        for (slot, value) in (0u32..).zip(rotation.iter()) {
            e.mem.set_f32(matrix + slot * 4, *value);
        }
        for (slot, value) in (0u32..).zip(axis.iter()) {
            e.mem.set_f32(axis_at + slot * 4, *value);
        }
        for (slot, value) in (0u32..).zip(translation.iter()) {
            e.mem.set_f32(translation_at + slot * 4, *value);
        }
        let rotated = typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4500,
            crate::dispatch::math::rotate(
                e,
                crate::word_as(matrix),
                crate::word_as(rotated_at),
                crate::word_as(axis_at)
            )
        )
        .addr();
        let sum = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(translation_at),
                crate::word_as(sum_at),
                crate::word_as(axis_at)
            )
        )
        .addr();
        let moved = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(sum),
                crate::word_as(result_at),
                crate::word_as(rotated)
            )
        )
        .addr();
        [e.mem.f32(moved), e.mem.f32(moved + 4), e.mem.f32(moved + 8)]
    })
}

fn scissor_scale(e: &mut Engine, this: Ptr<Tile>) -> (f32, f32, f32, f32) {
    let mut width = typed_call!(
        crate::interface::FAMILY,
        0x0070_6e40,
        crate::interface::interface_cpp_p2::interface_get_real_screen_width(e)
    );
    let mut height = typed_call!(
        crate::interface::FAMILY,
        0x0070_6e10,
        crate::interface::interface_cpp_p2::interface_get_real_screen_height(e)
    );
    if typed_call!(FAMILY, 0x00a0_3c60, get_rendered_menu(e, this)) != 0 {
        width = typed_call!(
            crate::interface::FAMILY,
            0x0070_6e80,
            crate::interface::interface_cpp_p2::fn_00706e80(e)
        );
        height = typed_call!(
            crate::interface::FAMILY,
            0x0070_6e90,
            crate::interface::interface_cpp_p2::fn_00706e90(e)
        );
    }
    let screen_width = typed_call!(
        crate::interface::FAMILY,
        0x0070_6e00,
        crate::interface::interface_cpp_p2::interface_get_screen_width(e)
    );
    let mut scale_x = crate::native::to_float(x87_div(f64::from(width), f64::from(screen_width)));
    let screen_height = typed_call!(
        crate::interface::FAMILY,
        0x0070_6df0,
        crate::interface::interface_cpp_p2::interface_get_screen_height(e)
    );
    let scale_y = crate::native::to_float(x87_div(f64::from(height), f64::from(screen_height)));
    let menu = typed_call!(FAMILY, 0x00a0_3c90, get_menu(e, this));
    if typed_call!(crate::interface::FAMILY, 0x0070_7a30, crate::interface::interface_cpp_p2::interface_is_rendered_menu(e, crate::word_as(menu)); registers menu).u8() != 0 {
        let aspect = typed_call!(crate::interface::FAMILY, 0x0070_6e70, crate::interface::interface_cpp_p2::interface_get_screen_aspect_ratio(e));
        scale_x = crate::native::to_float(x87_mul(f64::from(aspect),f64::from(scale_x)));
    }
    (scale_x, scale_y, width, height)
}

fn scissor_rectangle(
    e: &mut Engine,
    tile: Ptr<Tile>,
    scale_x: f32,
    scale_y: f32,
) -> (f32, f32, f32, f32) {
    let left = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_13d0,
        crate::dispatch::tile::absolute_x(e, crate::word_as(tile))
    );
    let top = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1440,
        crate::dispatch::tile::absolute_y(e, crate::word_as(tile))
    );
    let width = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(TRAIT_WIDTH))
    );
    let right = crate::native::to_float(x87_mul(
        x87_add(f64::from(width), f64::from(left)),
        f64::from(scale_x),
    ));
    let height = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(TRAIT_HEIGHT))
    );
    let bottom = crate::native::to_float(x87_mul(
        x87_add(f64::from(height), f64::from(top)),
        f64::from(scale_y),
    ));
    let left = crate::native::to_float(x87_mul(f64::from(left), f64::from(scale_x)));
    let top = crate::native::to_float(x87_mul(f64::from(top), f64::from(scale_y)));
    (left, top, right, bottom)
}

fn update_tile_scissor_window(e: &mut Engine, this: Ptr<Tile>, flag: bool, result: &mut bool) {
    if e.get(this, Tile::spModel).is_null()
        || e.get(this, Tile::uiFlags) & UPDATE_SCISSOR_WINDOW == 0
    {
        return;
    }
    let (scale_x, scale_y, _, _) = scissor_scale(e, this);
    let (left, top, right, bottom) = scissor_rectangle(e, this, scale_x, scale_y);
    typed_call!(
        FAMILY,
        0x00a0_7a40,
        re_clip_children(e, this, left, top, right, bottom)
    );
    *result = true;
    clear_update_bit(e, this, flag, UPDATE_SCISSOR_WINDOW);
}

fn update_tile_scissor(e: &mut Engine, this: Ptr<Tile>, flag: bool, result: &mut bool) {
    if e.get(this, Tile::spModel).is_null() || e.get(this, Tile::uiFlags) & UPDATE_SCISSOR == 0 {
        return;
    }

    let mut window = e.get(this, Tile::pParent);
    while !window.is_null()
        && !typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1230,
            crate::dispatch::tile::is_true(
                e,
                crate::word_as(window),
                crate::word_as(TRAIT_CLIP_WINDOW)
            )
        )
    {
        window = e.get(window, Tile::pParent);
    }
    if !window.is_null() {
        let (scale_x, scale_y, width, height) = scissor_scale(e, this);
        let (left, top, right, bottom) = scissor_rectangle(e, window, scale_x, scale_y);
        let model = e.get(this, Tile::spModel).addr();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_fc80,
            crate::cell_refs::biped_anim::fn_004afc80(e, crate::word_as(model + 0x9c))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_fe50,
            crate::cell_refs::reference_streams::bipedanim_update_ni_pointer_differs(
                e,
                crate::word_as(model + 0x9c)
            )
        );
        let mut index = 0u32;
        loop {
            let model = e.get(this, Tile::spModel).addr();
            if index >= u32::from(e.mem.u16(model + 0xa8)) {
                break;
            }
            let model = e.get(this, Tile::spModel).addr();
            let object = e.mem.u32(e.mem.u32(model + 0xa0) + index * 4);
            let property = typed_call!(
                crate::cell_refs::FAMILY,
                0x00a5_9d30,
                crate::cell_refs::scenegraph::get_property(
                    e,
                    crate::word_as(object),
                    crate::word_as(3u32)
                )
            );
            if property != 0 {
                let x0 = float_to_int(e, if 0.0 < left { left } else { 0.0 });
                let y0 = float_to_int(e, if 0.0 < top { top } else { 0.0 });
                let x1 = float_to_int(e, if right < width { right } else { width });
                let y1 = float_to_int(e, if bottom < height { bottom } else { height });
                e.mem.set_i32(property + 0x9c, x0);
                e.mem.set_i32(property + 0xa0, y0);
                e.mem.set_i32(property + 0xa4, x1);
                e.mem.set_i32(property + 0xa8, y1);
                typed_call!(crate::dispatch::FAMILY, 0x00bb_79d0, crate::dispatch::fields::set_tree_flag(e, crate::word_as(property), crate::word_as(1u32)); words property, 1u32);
            }
            index += 1;
        }
    }
    *result = true;
    clear_update_bit(e, this, flag, UPDATE_SCISSOR);
}

fn update_tile_color(e: &mut Engine, this: Ptr<Tile>, flag: bool) {
    if e.get(this, Tile::uiFlags) & UPDATE_COLOR == 0 {
        return;
    }
    let two_fifty_five = e.global::<f64>(TWO_FIFTY_FIVE_DOUBLE);
    let mut color = [1.0f32; 4];
    let alpha = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(this), crate::word_as(TRAIT_ALPHA))
    );
    let mut alpha = crate::native::to_float(x87_div(f64::from(alpha), two_fifty_five));
    let mut brightness = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(this), crate::word_as(TRAIT_BRIGHTNESS))
    );
    if brightness >= 0.0 {
        brightness = crate::native::to_float(x87_div(f64::from(brightness), two_fifty_five));
    }
    if brightness >= 0.0 {
        let mut entry = 0i32;
        let mut tile = this;
        while !tile.is_null() {
            if !typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_0f30,
                crate::dispatch::tile::get_value(
                    e,
                    crate::word_as(tile),
                    crate::word_as(TRAIT_SYSTEM_COLOR)
                )
            )
            .cast::<()>()
            .is_null()
                || f64::from(typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_11b0,
                    crate::dispatch::tile::get_float(
                        e,
                        crate::word_as(tile),
                        crate::word_as(TRAIT_ID)
                    )
                )) == e.global::<f64>(ID_VALUE_111)
            {
                break;
            }
            let parent = e.get(tile, Tile::pParent);
            if !parent.is_null()
                && !e.get(parent, Tile::pParent).is_null()
                && e.get(e.get(parent, Tile::pParent), Tile::pParent).is_null()
                && f64::from(typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_11b0,
                    crate::dispatch::tile::get_float(
                        e,
                        crate::word_as(tile),
                        crate::word_as(TRAIT_ID)
                    )
                )) == e.global::<f64>(ID_VALUE_110)
            {
                let system_color = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_11b0,
                    crate::dispatch::tile::get_float(
                        e,
                        crate::word_as(tile),
                        crate::word_as(TRAIT_SYSTEM_COLOR)
                    )
                );
                entry = float_to_int(e, system_color);
                if entry == 0 {
                    let system_color = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_11b0,
                        crate::dispatch::tile::get_float(
                            e,
                            crate::word_as(parent),
                            crate::word_as(TRAIT_SYSTEM_COLOR)
                        )
                    );
                    entry = float_to_int(e, system_color);
                }
                if entry == 0 {
                    entry = 1;
                }
                tile = Ptr::NULL;
                break;
            }
            tile = parent;
        }
        if !tile.is_null() {
            let system_color = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(tile),
                    crate::word_as(TRAIT_SYSTEM_COLOR)
                )
            );
            entry = float_to_int(e, system_color);
        }
        let found = e.with_stack(0x10, |e, rgba| {
            for (slot, value) in (0u32..).zip(color.iter()) {
                e.mem.set_f32(rgba.addr() + slot * 4, *value);
            }
            let manager = typed_call!(crate::interface::FAMILY, 0x0071_8b60, crate::interface::operations::system_color_manager_get_instance(e)).addr();
            let found = typed_call!(crate::interface::FAMILY, 0x0071_9060, crate::interface::operations::system_color_manager_get_color(e, crate::word_as(manager), crate::word_as(entry), crate::word_as(rgba)); registers manager, entry, rgba)
                .u8()
                != 0;
            if found {
                typed_call!(crate::game_update::FAMILY, 0x0053_21d0, crate::game_update::image_space::scale_color(e, crate::word_as(rgba), crate::word_as(brightness)));
            }
            for (slot, value) in (0u32..).zip(color.iter_mut()) {
                *value = e.mem.f32(rgba.addr() + slot * 4);
            }
            found
        });
        if !found {
            brightness = e.global::<f32>(MINUS_ONE);
        }
    }
    if f64::from(brightness) == e.global::<f64>(MINUS_ONE_DOUBLE) {
        for (slot, trait_id) in [TRAIT_RED, TRAIT_GREEN, TRAIT_BLUE].into_iter().enumerate() {
            let channel = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(e, crate::word_as(this), crate::word_as(trait_id))
            );
            color[slot] = crate::native::to_float(x87_div(f64::from(channel), two_fifty_five));
        }
    }
    if e.mem.u8(this.addr() + 0x35) != 0 {
        let name = e.mem.u32(this.addr() + 0x20);
        let is_box = typed_call!(
            crate::crt::FAMILY,
            0x00ec_6da0,
            crate::crt::string::strcmp(e, crate::word_as(name), crate::word_as(HIGHLIGHT_BOX_NAME))
        ) == 0;
        let parent = e.get(this, Tile::pParent);
        if is_box {
            color[0] = e.global::<f32>(HIGHLIGHT_RED);
            color[1] = 0.0;
            color[2] = 0.0;
            alpha = e.global::<f32>(HIGHLIGHT_ALPHA);
        } else if !parent.is_null() {
            let parent_name = e.mem.u32(parent.addr() + 0x20);
            if typed_call!(
                crate::crt::FAMILY,
                0x00ec_6da0,
                crate::crt::string::strcmp(
                    e,
                    crate::word_as(parent_name),
                    crate::word_as(HIGHLIGHT_BOX_NAME)
                )
            ) == 0
            {
                color[0] = e.global::<f32>(HIGHLIGHT_RED);
                color[1] = 0.0;
                color[2] = 0.0;
                alpha = 1.0;
            }
        }
    }
    let model = e.get(this, Tile::spModel).addr();
    e.with_stack(0x10, |e, rgba| {
        for (slot, value) in (0u32..).zip(color.iter()) {
            e.mem.set_f32(rgba.addr() + slot * 4, *value);
        }

        e.vcall(this.addr(), 0x24, &args![model, alpha, rgba]);
    });
    clear_update_bit(e, this, flag, UPDATE_COLOR);
}

fn copy_atlas_entry(e: &mut Engine, entry: u32, out_texture: Ptr, out_rect: Ptr) {
    if !out_texture.is_null() {
        let texture_name = e.mem.u32(entry + 0x10);
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(out_texture),
                crate::word_as(texture_name),
                0
            )
        );
    }
    if !out_rect.is_null() {
        let rect = out_rect.addr();

        let left = e.mem.f32(entry + 0x18);
        e.mem.set_f32(rect, left);
        let bottom = e.mem.f32(entry + 0x24);
        e.mem.set_f32(rect + 12, bottom);
        let top = e.mem.f32(entry + 0x20);
        e.mem.set_f32(rect + 8, top);
        let right = e.mem.f32(entry + 0x1c);
        e.mem.set_f32(rect + 4, right);
    }
}

fn read_atlas_line(
    e: &mut Engine,
    atlas: Ptr,
    subtexture: u32,
    out_texture: Ptr,
    out_rect: Ptr,
    line: Ptr,
) {
    e.with_stack(0x1c, |e, text| {
        typed_call!(crate::forms::FAMILY, 0x0044_a730, crate::forms::debug_string::tidy(e, crate::word_as(text), crate::word_as(0u32), 0); words text, 0u32, 0u32);
        typed_call!(crate::crt::FAMILY, 0x00ec_c6e6, crate::crt::string_b::strtok(e, crate::word_as(line), crate::word_as(ATLAS_DELIMITERS)));
        let first = e.mem.i8(line.addr());
        if matches!(first, 0x23 | 0x0a | 0x09 | 0x0d | 0x20) {
            typed_call!(crate::forms::FAMILY, 0x0044_a730, crate::forms::debug_string::tidy(e, crate::word_as(text), crate::word_as(1u32), 0); words text, 1u32, 0u32);
            return;
        }
        let block = allocate(e, 0x28);
        let entry = typed_call!(crate::dispatch::FAMILY, 0x00a0_beb0, crate::dispatch::templates::init_atlas_entry(e, crate::word_as(block))).addr();
        typed_call!(crate::magic::FAMILY, 0x0040_37f0, crate::magic::effect_processing::bs_string_set(e, crate::word_as(entry), crate::word_as(atlas), 0));
        typed_call!(crate::magic::FAMILY, 0x0040_37f0, crate::magic::effect_processing::bs_string_set(e, crate::word_as(entry + 8), crate::word_as(line), 0));
        let atlas_length = typed_call!(crate::crt::FAMILY, 0x00ec_6130, crate::crt::string::strlen(e, crate::word_as(atlas)));
        typed_call!(crate::forms::FAMILY, 0x0044_a7f0, crate::forms::debug_string::assign_chars(e, crate::word_as(text), crate::word_as(atlas), crate::word_as(atlas_length)));
        let npos = e.global::<u32>(STD_STRING_NPOS);


        let directory_length = e.with_stack(4, |e, backslash| {
            e.mem.set_u8(backslash.addr(), 0x5c);
            let position = typed_call!(crate::facegen::FAMILY, 0x00a0_c300, crate::facegen::text::find_last_text(e, crate::word_as(text), crate::word_as(backslash), crate::word_as(npos), 1));
            position.wrapping_add(1)
        });
        e.with_stack(0x1c, |e, directory| {
            let sub = typed_call!(crate::interface::FAMILY, 0x007a_b000, crate::interface::framed::messagemenu_query_frame_bytes(e, crate::word_as(text), crate::word_as(directory), 0, crate::word_as(directory_length)));
            typed_call!(crate::forms::FAMILY, 0x0044_a580, crate::forms::debug_string::assign_range(e, crate::word_as(text), crate::word_as(sub), 0, crate::word_as(npos)));
            typed_call!(crate::forms::FAMILY, 0x0044_a730, crate::forms::debug_string::tidy(e, crate::word_as(directory), crate::word_as(1u32), 0); words directory, 1u32, 0u32);
        });
        let texture_token = typed_call!(crate::crt::FAMILY, 0x00ec_c6e6, crate::crt::string_b::strtok(e, Ptr::new(0), crate::word_as(ATLAS_DELIMITERS))).addr();
        let token_length = typed_call!(crate::crt::FAMILY, 0x00ec_6130, crate::crt::string::strlen(e, crate::word_as(texture_token)));
        typed_call!(crate::facegen::FAMILY, 0x00a0_c430, crate::facegen::text::append_text_range(e, crate::word_as(text), crate::word_as(texture_token), crate::word_as(token_length)));
        let data = if e.mem.u32(text.addr() + 0x18) >= 0x10 {
            e.mem.u32(text.addr() + 4)
        } else {
            text.addr() + 4
        };
        typed_call!(crate::magic::FAMILY, 0x0040_37f0, crate::magic::effect_processing::bs_string_set(e, crate::word_as(entry + 0x10), crate::word_as(data), 0));
        for _ in 0..2 {
            typed_call!(crate::crt::FAMILY, 0x00ec_c6e6, crate::crt::string_b::strtok(e, Ptr::new(0), crate::word_as(ATLAS_DELIMITERS)));
        }

        let token = typed_call!(crate::crt::FAMILY, 0x00ec_c6e6, crate::crt::string_b::strtok(e, Ptr::new(0), crate::word_as(ATLAS_DELIMITERS))).addr();
        let x = crate::native::to_float(typed_call!(crate::crt::FAMILY, 0x00ec_a573, crate::crt::str2::atof(e, crate::word_as(token))));
        e.mem.set_f32(entry + 0x18, x);
        let token = typed_call!(crate::crt::FAMILY, 0x00ec_c6e6, crate::crt::string_b::strtok(e, Ptr::new(0), crate::word_as(ATLAS_DELIMITERS))).addr();
        let y = crate::native::to_float(typed_call!(crate::crt::FAMILY, 0x00ec_a573, crate::crt::str2::atof(e, crate::word_as(token))));
        e.mem.set_f32(entry + 0x20, y);
        typed_call!(crate::crt::FAMILY, 0x00ec_c6e6, crate::crt::string_b::strtok(e, Ptr::new(0), crate::word_as(ATLAS_DELIMITERS_NO_TAB)));
        let token = typed_call!(crate::crt::FAMILY, 0x00ec_c6e6, crate::crt::string_b::strtok(e, Ptr::new(0), crate::word_as(ATLAS_DELIMITERS))).addr();
        let width = crate::native::to_float(typed_call!(crate::crt::FAMILY, 0x00ec_a573, crate::crt::str2::atof(e, crate::word_as(token))));
        e.mem.set_f32(entry + 0x1c, width);
        let token = typed_call!(crate::crt::FAMILY, 0x00ec_c6e6, crate::crt::string_b::strtok(e, Ptr::new(0), crate::word_as(ATLAS_DELIMITERS))).addr();
        let height = crate::native::to_float(typed_call!(crate::crt::FAMILY, 0x00ec_a573, crate::crt::str2::atof(e, crate::word_as(token))));
        e.mem.set_f32(entry + 0x24, height);
        let right = crate::native::to_float(x87_add(f64::from(e.mem.f32(entry + 0x1c)), f64::from(e.mem.f32(entry + 0x18))));
        e.mem.set_f32(entry + 0x1c, right);
        let bottom = crate::native::to_float(x87_add(f64::from(e.mem.f32(entry + 0x24)), f64::from(e.mem.f32(entry + 0x20))));
        e.mem.set_f32(entry + 0x24, bottom);
        let entry_subtexture = e.mem.u32(entry + 8);
        if typed_call!(crate::crt::FAMILY, 0x00ec_6da0, crate::crt::string::strcmp(e, crate::word_as(entry_subtexture), crate::word_as(subtexture))) == 0 {
            copy_atlas_entry(e, entry, out_texture, out_rect);
        }
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), entry);
            typed_call!(crate::dispatch::FAMILY, 0x00a0_c7c0, crate::dispatch::menu_arrays::prepend_item(e, crate::word_as(TEXTURE_ENTRY_LIST), crate::word_as(slot)));
        });
        typed_call!(crate::forms::FAMILY, 0x0044_a730, crate::forms::debug_string::tidy(e, crate::word_as(text), crate::word_as(1u32), 0); words text, 1u32, 0u32);
    });
}

fn remove_listed_fade_controls(e: &mut Engine, matches: Ptr) {
    let mut node = matches.addr();
    while node != 0 && e.mem.u32(node) != 0 {
        e.with_stack(4, |e, slot| {
            let control = e.mem.u32(node);
            e.mem.set_u32(slot.addr(), control);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_cbe0,
                crate::dispatch::tile_graph::bs_simple_list_fade_control_remove(
                    e,
                    crate::word_as(FADE_CONTROLS_LIST),
                    crate::word_as(slot)
                )
            );
            let control = e.mem.u32(slot.addr());
            super::tile::deallocate(e, control);
        });
        node = e.mem.u32(node + 4);
    }
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ae_83e0,
        crate::bs_audio::bsaudiomanager::fn_00ae83e0(e, crate::word_as(matches))
    );
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ae_83e0,
        crate::bs_audio::bsaudiomanager::fn_00ae83e0(e, crate::word_as(matches))
    );
}

fn fade_controls(e: &Engine) -> Vec<Ptr<FadeControl>> {
    let mut controls = vec![];
    let mut node = FADE_CONTROLS_LIST;
    while node != 0 && e.mem.u32(node) != 0 {
        controls.push(Ptr::new(e.mem.u32(node)));
        node = e.mem.u32(node + 4);
    }
    controls
}

fn find_fade_control(e: &Engine, tile: Ptr<Tile>, trait_id: i32) -> Option<Ptr<FadeControl>> {
    fade_controls(e).into_iter().find(|&control| {
        e.get(control, FadeControl::iTrait) == trait_id
            && e.get(control, FadeControl::pParent) == tile
    })
}

fn tick_count(e: &mut Engine) -> u32 {
    e.call(TICK_COUNT_IMPORT, &args![]).u32()
}

fn update_fade_control(e: &mut Engine, node: u32, control: Ptr<FadeControl>, finished: Ptr) {
    let end = e.get(control, FadeControl::fEndValue);
    let start = e.get(control, FadeControl::fStartValue);
    let trait_id = e.get(control, FadeControl::iTrait);
    let tile = e.get(control, FadeControl::pParent);
    let fade_type = e.get(control, FadeControl::eFadeType);

    let mix = |progress: f32| {
        x87_add(
            x87_mul(
                x87_sub(f64::from(end), f64::from(start)),
                f64::from(progress),
            ),
            f64::from(start),
        )
    };
    let progress_now = |e: &mut Engine| {
        let now = tick_count(e);
        let elapsed = now.wrapping_sub(e.get(control, FadeControl::uiStartTime));
        let duration = e.get(control, FadeControl::fDurationMillis);
        crate::native::to_float(x87_div(f64::from(elapsed), f64::from(duration)))
    };
    match fade_type {
        FADE_STANDARD => {
            let mut progress = progress_now(e);
            if not_less(f64::from(progress), 1.0) {
                progress = 1.0;
            }
            if tile_type(e, tile) == TYPE_3D && trait_id == TRAIT_ALPHA {
                let model = e.get(tile, Tile::spModel);
                let alpha = crate::native::to_float(x87_div(
                    mix(progress),
                    e.global::<f64>(TWO_FIFTY_FIVE_DOUBLE),
                ));
                typed_call!(FAMILY, 0x00a0_8720, fade_in_3d(e, tile, model, alpha));
            }
            typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(trait_id), crate::word_as(crate::native::to_float(mix(progress))), crate::word_as(1u32)); words tile, trait_id, crate::native::to_float(mix(progress)), 1u32);
            if progress >= 1.0 {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_c7c0,
                    crate::dispatch::menu_arrays::prepend_item(
                        e,
                        crate::word_as(finished),
                        crate::word_as(node)
                    )
                );
            }
        }
        FADE_NONLINEAR_LONG_DARK_REPEATING | FADE_BLINK_THRICE | FADE_BLINK_FAST_FADE => {
            let flash_id = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(FLASH_COUNT_NAME))
            );
            let flash = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(flash_id))
            );
            let total_id = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(TOTAL_FLASH_COUNT_NAME))
            );
            let total = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(total_id))
            );
            let mut progress = progress_now(e);
            let three = e.global::<f64>(THREE_DOUBLE);
            if progress >= 1.0 {
                if (fade_type == FADE_BLINK_THRICE && (f64::from(flash)) < three)
                    || (fade_type == FADE_BLINK_FAST_FADE && flash < total)
                    || fade_type == FADE_NONLINEAR_LONG_DARK_REPEATING
                {
                    let now = tick_count(e);
                    e.set(control, FadeControl::uiStartTime, now);
                    progress = 0.0;
                }
                if fade_type == FADE_BLINK_THRICE || fade_type == FADE_BLINK_FAST_FADE {
                    let next = crate::native::to_float(x87_add(
                        f64::from(flash),
                        e.global::<f64>(ONE_DOUBLE),
                    ));
                    let flash_id = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_1860,
                        crate::dispatch::text_traits::lookup(e, crate::word_as(FLASH_COUNT_NAME))
                    );
                    typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(flash_id), crate::word_as(next), crate::word_as(1u32)); words tile, flash_id, next, 1u32);
                    if fade_type == FADE_BLINK_THRICE && f64::from(flash) > three {
                        typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(trait_id), crate::word_as(end), crate::word_as(1u32)); words tile, trait_id, end, 1u32);
                    } else if fade_type == FADE_BLINK_FAST_FADE && total < flash {
                        typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(trait_id), crate::word_as(start), crate::word_as(1u32)); words tile, trait_id, start, 1u32);
                        typed_call!(
                            crate::dispatch::FAMILY,
                            0x00a0_c7c0,
                            crate::dispatch::menu_arrays::prepend_item(
                                e,
                                crate::word_as(finished),
                                crate::word_as(node)
                            )
                        );
                    }
                }
            }
            if fade_type == FADE_BLINK_THRICE && f64::from(flash) >= three {
                let value = crate::native::to_float(mix(progress));
                let limited = if end < value { end } else { value };
                typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(trait_id), crate::word_as(limited), crate::word_as(1u32)); words tile, trait_id, limited, 1u32);
                if end <= value {
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_c7c0,
                        crate::dispatch::menu_arrays::prepend_item(
                            e,
                            crate::word_as(finished),
                            crate::word_as(node)
                        )
                    );
                }
            } else {
                let swing = crate::native::to_float(x87_sub(
                    x87_mul(f64::from(progress), e.global::<f64>(TWO)),
                    e.global::<f64>(ONE_DOUBLE),
                ));
                let magnitude = crate::native::to_float(typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_6cde,
                    crate::crt::math::fabs(e, f64::from(swing))
                ));
                let weight = crate::native::to_float(x87_sub(
                    e.global::<f64>(ONE_DOUBLE),
                    f64::from(magnitude),
                ));
                typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(trait_id), crate::word_as(crate::native::to_float(mix(weight))), crate::word_as(1u32)); words tile, trait_id, crate::native::to_float(mix(weight)), 1u32);
            }
        }
        FADE_IN_HOLD_FADE_OUT => {
            let progress = progress_now(e);
            if (f64::from(progress)) < e.global::<f64>(FADE_RISE_END_DOUBLE) {
                let rise = e.global::<f32>(FADE_RISE_END_FLOAT);
                let ratio = x87_div(
                    x87_sub(f64::from(progress), 0.0),
                    x87_sub(f64::from(rise), 0.0),
                );
                let value = crate::native::to_float(x87_add(
                    f64::from(start),
                    x87_mul(x87_sub(f64::from(end), f64::from(start)), ratio),
                ));
                typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(trait_id), crate::word_as(value), crate::word_as(1u32)); words tile, trait_id, value, 1u32);
            } else if (f64::from(progress)) < e.global::<f64>(FADE_FALL_START_DOUBLE) {
                typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(trait_id), crate::word_as(end), crate::word_as(1u32)); words tile, trait_id, end, 1u32);
            } else if progress >= 1.0 {
                typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(trait_id), crate::word_as(start), crate::word_as(1u32)); words tile, trait_id, start, 1u32);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_c7c0,
                    crate::dispatch::menu_arrays::prepend_item(
                        e,
                        crate::word_as(finished),
                        crate::word_as(node)
                    )
                );
            } else {
                let fall = f64::from(e.global::<f32>(FADE_FALL_START_FLOAT));
                let ratio = x87_div(
                    x87_sub(f64::from(progress), fall),
                    x87_sub(e.global::<f64>(ONE_DOUBLE), fall),
                );
                let value = crate::native::to_float(x87_add(
                    f64::from(end),
                    x87_mul(x87_sub(f64::from(start), f64::from(end)), ratio),
                ));
                typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(trait_id), crate::word_as(value), crate::word_as(1u32)); words tile, trait_id, value, 1u32);
            }
        }

        _ => {
            if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
                let at = [control.addr(), u32::from_ne_bytes(fade_type.to_ne_bytes())];
                let completed = match fade_type {
                    5 => e.site(JIP_FADE_TYPE_5, &at),
                    6 => e.site(JIP_FADE_TYPE_6, &at),
                    _ => return,
                };
                if completed.unwrap_or(0) != 0 {
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_c7c0,
                        crate::dispatch::menu_arrays::prepend_item(
                            e,
                            crate::word_as(finished),
                            crate::word_as(node)
                        )
                    );
                }
            }
        }
    }
}

fn append_action(e: &mut Engine, value: Ptr<TileValue>, node: u32) {
    let mut tail = e.get(value, TileValue::pActionListA).addr();
    if tail == 0 {
        e.set(value, TileValue::pActionListA, Ptr::new(node));
        return;
    }
    while e.mem.u32(tail + 8) != 0 {
        tail = e.mem.u32(tail + 8);
    }
    e.mem.set_u32(tail + 8, node);
}

fn template_push_item(e: &mut Engine, this: Ptr<TileTemplate>, item: Ptr<TileTemplateItem>) {
    let list = this.at(TileTemplate::xList).addr();
    let node = typed_call!(
        crate::draw_f::FAMILY,
        0x0043_a010,
        crate::draw_f::helpers::allocate_node(e, crate::word_as(list + 8))
    )
    .addr();
    e.mem.set_u32(node + 8, item.addr());
    typed_call!(
        crate::shader::FAMILY,
        0x00a1_1db0,
        crate::shader::d3d_renderer_misc::pointer_list_add_node_tail(
            e,
            crate::word_as(list),
            crate::word_as(node)
        )
    );
}

fn template_drop_last_item(e: &mut Engine, this: Ptr<TileTemplate>) {
    let list = this.at(TileTemplate::xList).addr();
    let last = typed_call!(
        crate::dispatch::FAMILY,
        0x00ae_8010,
        crate::dispatch::methods::remove_tail_update_free_node(e, crate::word_as(list))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_b8d0,
        crate::dispatch::templates::recycle_item(e, crate::word_as(last))
    );
}

fn scan_float(e: &mut Engine, text: Ptr, value: &mut f32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_f32(slot.addr(), *value);
        typed_call!(crate::crt::FAMILY, 0x00ec_a4a6, crate::crt::scanf::sscanf_entry(e,&args![text, FLOAT_SCAN_FORMAT, slot]); words text, FLOAT_SCAN_FORMAT, slot);
        *value = e.mem.f32(slot.addr());
    });
}

fn first_child(e: &Engine, model: Ptr) -> Ptr {
    if model.is_null() || e.mem.u16(model.addr() + 0xa6) == 0 {
        Ptr::NULL
    } else {
        Ptr::new(e.mem.u32(e.mem.u32(model.addr() + 0xa0)))
    }
}

fn system_color_or(e: &mut Engine, tile: Ptr<Tile>, fallback: f32) -> f32 {
    let value = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(
            e,
            crate::word_as(tile),
            crate::word_as(TRAIT_SYSTEM_COLOR)
        )
    );
    if differs_from_zero(e, value) {
        value
    } else {
        fallback
    }
}

fn turn_model_shapes(e: &mut Engine, child: Ptr<Tile>) {
    let depth = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(child), crate::word_as(TRAIT_DEPTH))
    );
    let mut translation = default_translation(e);
    let model = e.get(child, Tile::spModel);
    set_translation(e, model.addr(), translation);
    translation[0] = crate::native::to_float(x87_add(
        f64::from(typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(child), crate::word_as(TRAIT_X))
        )),
        f64::from(translation[0]),
    ));
    translation[2] = crate::native::to_float(x87_add(
        f64::from(-typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(child), crate::word_as(TRAIT_Y))
        )),
        f64::from(translation[2]),
    ));
    translation[1] = crate::native::to_float(x87_add(
        x87_mul(f64::from(depth), e.global::<f64>(DEPTH_SCALE)),
        f64::from(translation[1]),
    ));
    let model = e.get(child, Tile::spModel).addr();
    let mut index = 0u32;
    while model != 0 && index < u32::from(e.mem.u16(model + 0xa8)) {
        let object = e.mem.u32(e.mem.u32(model + 0xa0) + index * 4);
        let shape = if object == 0 {
            0
        } else {
            let mut rtti = e.vcall(object, 8, &[]).u32();
            while rtti != 0 && rtti != SHAPE_RTTI {
                rtti = e.mem.u32(rtti + 4);
            }
            if rtti != 0 {
                object
            } else {
                0
            }
        };
        let axis_x = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(
                e,
                crate::word_as(child),
                crate::word_as(TRAIT_ROTATE_AXIS_X)
            )
        );
        let axis_z = -typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(
                e,
                crate::word_as(child),
                crate::word_as(TRAIT_ROTATE_AXIS_Y)
            )
        );
        let angle = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(
                e,
                crate::word_as(child),
                crate::word_as(TRAIT_ROTATE_ANGLE)
            )
        );

        e.with_stack(0x24 + 5 * 12, |e, scratch| {
            let matrix = scratch.addr();
            let axis_at = matrix + 0x24;
            let translation_at = axis_at + 12;
            let rotated_at = translation_at + 12;
            let sum_at = rotated_at + 12;
            let result_at = sum_at + 12;
            for (slot, value) in (0u32..).zip([axis_x, 0.0, axis_z].iter()) {
                e.mem.set_f32(axis_at + slot * 4, *value);
            }
            for (slot, value) in (0u32..).zip(translation.iter()) {
                e.mem.set_f32(translation_at + slot * 4, *value);
            }
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_f850,
                crate::cell_refs::model_requests::ni_matrix3_make_y_rotation(
                    e,
                    crate::word_as(matrix),
                    crate::word_as(angle)
                )
            );
            if shape != 0 {
                for slot in 0..9 {
                    let value = e.mem.u32(matrix + slot * 4);
                    e.mem.set_u32(shape + 0x34 + slot * 4, value);
                }
                let rotated = typed_call!(
                    crate::dispatch::FAMILY,
                    0x004b_4500,
                    crate::dispatch::math::rotate(
                        e,
                        crate::word_as(matrix),
                        crate::word_as(rotated_at),
                        crate::word_as(axis_at)
                    )
                )
                .addr();
                let sum = typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9e90,
                    crate::pathing::point::add(
                        e,
                        crate::word_as(translation_at),
                        crate::word_as(sum_at),
                        crate::word_as(axis_at)
                    )
                )
                .addr();
                let moved = typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9ef0,
                    crate::pathing::point::subtract(
                        e,
                        crate::word_as(sum),
                        crate::word_as(result_at),
                        crate::word_as(rotated)
                    )
                )
                .addr();
                for slot in 0..3 {
                    let value = e.mem.u32(moved + slot * 4);
                    e.mem.set_u32(shape + 0x58 + slot * 4, value);
                }
            }
        });
        index += 1;
    }
}

// Typed from 009ff340
pub fn destructor(e: &mut Engine, this: Ptr<Tile>) {
    engine_core::hitch::one(engine_core::hitch::Count::TilesDeleted);
    e.mem.set_u32(this.addr(), VTABLE_TILE);
    enter_critical_section(e, TILE_CRITICAL_SECTION);
    typed_call!(
        crate::interface::FAMILY,
        0x0070_6c20,
        crate::interface::interface_cpp_p2::interface_tile_is_being_deleted(
            e,
            crate::word_as(this)
        )
    );
    if e.get(this, Tile::uiFlags) & FLAG_RELEASED == 0 {
        e.call(PRINT_ERROR, &args![MSG_BASE_TILE_NOT_RELEASED]);
        typed_call!(FAMILY, 0x009f_f690, release(e, this));
    }
    if e.get(this, Tile::uiFlags) & FLAG_DIRTY != 0 {
        remove_from_list(e, DIRTY_TILES_LIST, this);
    }
    let flags = e.get(this, Tile::uiFlags);
    e.set(this, Tile::uiFlags, flags & !FLAG_DIRTY);
    if remove_from_list(e, HIBERNATING_TILES_LIST, this)
        && e.get(this, Tile::uiFlags) & FLAG_HIBERNATED != 0
    {
        let count: u32 = e.global(HIBERNATING_TILE_COUNT);
        e.set_global(HIBERNATING_TILE_COUNT, count.wrapping_sub(1));
    }
    let flags = e.get(this, Tile::uiFlags);
    e.set(this, Tile::uiFlags, flags & !FLAG_HIBERNATED);
    let flags = e.get(this, Tile::uiFlags);
    e.set(this, Tile::uiFlags, flags & !FLAG_PROMOTED);
    let model = e.get(this, Tile::spModel);
    typed_call!(
        crate::garbage::FAMILY,
        0x00c4_5830,
        crate::garbage::deferred::enqueue(e, crate::word_as(model))
    );
    leave_critical_section(e, TILE_CRITICAL_SECTION);
    release_reference(e, e.get(this, Tile::spModel).addr());
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(this.at(Tile::xName)),
            Ptr::new(0),
            0
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0070_9eb0,
        crate::interface::interface_cpp_p3::fn_00709eb0(e, crate::word_as(this.at(Tile::xTraits)))
    );
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x004e_d900,
        crate::main_unit::script_profiler::ni_t_pointer_list_base_remove_all(
            e,
            crate::word_as(this.at(Tile::xChildren))
        )
    );
}

// Typed from 009ff600
pub fn init(e: &mut Engine, this: Ptr<Tile>, parent: Ptr<Tile>, name: Ptr, set_parent_arg: u32) {
    engine_core::hitch::one(engine_core::hitch::Count::TilesMade);
    e.set(this, Tile::pParent, Ptr::NULL);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(this.byte_add(0x2c)), Ptr::new(0))
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(this.at(Tile::xName)),
            crate::word_as(EMPTY_NAME),
            0
        )
    );
    e.set(this, Tile::bSpeechChallengeFailure, false);
    e.set(this, Tile::uiFlags, 0);
    if !parent.is_null() {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_87d0,
            crate::dispatch::tile_graph::set_parent(
                e,
                crate::word_as(this),
                crate::word_as(parent),
                crate::word_as(set_parent_arg)
            )
        );
    }
    if !name.is_null() {
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(this.at(Tile::xName)),
                crate::word_as(name),
                0
            )
        );
    }
}

// Typed from 009ff690
pub fn release(e: &mut Engine, this: Ptr<Tile>) {
    let tls = e.tls() + TLS_CURRENT_LINE;
    let saved_line = e.mem.u32(tls);
    e.mem.set_u32(tls, 0xd);
    typed_call!(FAMILY, 0x00a0_44f0, super::tile::lock(e));
    typed_call!(FAMILY, 0x00a0_0b50, set_menu_deleting(e, this));
    typed_call!(
        crate::interface::FAMILY,
        0x0070_6c20,
        crate::interface::interface_cpp_p2::interface_tile_is_being_deleted(
            e,
            crate::word_as(this)
        )
    );
    let flags = e.get(this, Tile::uiFlags);
    e.set(this, Tile::uiFlags, flags | FLAG_RELEASED);
    typed_call!(FAMILY, 0x00a0_1750, sever_extra_data(e, this));
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_87d0,
        crate::dispatch::tile_graph::set_parent(e, crate::word_as(this), Ptr::new(0), Ptr::new(0))
    );

    let traits = this.at(Tile::xTraits);
    let mut index = 0;
    while index < e.get(traits, BSSimpleArray::iSize) {
        let buffer = e.get(traits, BSSimpleArray::pBuffer);
        let value = e.mem.u32(buffer + index * 4);
        if value != 0 {
            e.call(VALUE_DESTROY, &args![value]);
            super::tile::deallocate(e, value);
        }
        index += 1;
    }
    typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(traits), crate::word_as(1u32)); words traits, 1u32);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_7dc0,
        crate::dispatch::tile_graph::remove_fade_control(
            e,
            crate::word_as(this),
            crate::word_as(0x8000_0000u32)
        )
    );

    let model = e.get(this, Tile::spModel);
    if !model.is_null() {
        let parent_node = e.mem.u32(model.addr() + 0x18);
        if parent_node != 0 {
            e.vcall(parent_node, 0xe8, &args![model]);
        }
    }

    let children = this.at(Tile::xChildren);
    while e.get(children, NiTPointerList::m_uiCount) != 0 {
        let child = typed_call!(
            FAMILY,
            0x007b_5390,
            super::unplaced_a_011::list_pop_head(e, crate::word_as(children))
        );
        if child != 0 {
            e.vcall(child, 0, &args![1u32]);
        }
    }
    typed_call!(FAMILY, 0x00a0_4500, super::tile::unlock(e));
    e.mem.set_u32(tls, saved_line);
}

// Typed from 009ff8a0
pub fn register_name(e: &mut Engine, name: Ptr, id: i32) {
    if name.is_null() || e.mem.i8(name.addr()) == 0 {
        return;
    }
    typed_call!(FAMILY, 0x00a0_44f0, super::tile::lock(e));
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_c900,
        crate::dispatch::tile_graph::set_at(
            e,
            crate::word_as(TEXT_TABLE),
            crate::word_as(name),
            crate::word_as(id)
        )
    );
    if typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_bb00,
        crate::dispatch::templates::is_user_name(e, crate::word_as(name))
    ) && id >= FIRST_USER_TEXT_ID
    {
        if e.global::<i32>(TEXT_TABLE_USER_NEXT_ID) <= id {
            e.set_global(TEXT_TABLE_USER_NEXT_ID, id.wrapping_add(1));
        }
        let suffix = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1a20,
            crate::dispatch::text_traits::suffix(e, crate::word_as(name))
        );
        if suffix != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_c6c0,
                crate::dispatch::tile::map_set_at(
                    e,
                    crate::word_as(TRAIT_EXTRA_DATA_MAP),
                    crate::word_as(id),
                    crate::word_as(suffix)
                )
            );
        }
    }
    typed_call!(FAMILY, 0x00a0_4500, super::tile::unlock(e));
}

// Typed from 009ff970
pub fn load_text_table(e: &mut Engine) {
    for &(name, value) in TEXT_TABLE_ENTRIES {
        let value = match name {
            XENON_NAME | XBOX_NAME => i32::from(
                e.global::<u8>(HAS_360_CONTROLLER) != 0 && e.global::<u8>(CONSOLE_UI_BYTE) == 0,
            ),
            WIDESCREEN_NAME => i32::from(typed_call!(
                crate::interface::FAMILY,
                0x0070_7b40,
                crate::interface::interface_cpp_p2::fn_00707b40(e)
            )),
            _ => value,
        };
        typed_call!(FAMILY, 0x009f_f8a0, register_name(e, Ptr::new(name), value));
    }
}

// Typed from 00a00940
pub fn add_user_trait(e: &mut Engine, name: Ptr, id: i32) -> i32 {
    typed_call!(FAMILY, 0x00a0_44f0, super::tile::lock(e));
    let (found, existing) = e.with_stack(4, |e, out| {
        let found = (typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_e380,
            crate::dispatch::refs::map_lookup(
                e,
                crate::word_as(TEXT_TABLE),
                crate::word_as(name),
                crate::word_as(out)
            )
        ) != 0);
        (found, e.mem.i32(out.addr()))
    });
    if found {
        typed_call!(FAMILY, 0x00a0_4500, super::tile::unlock(e));
        return existing;
    }
    let mut id = id;
    if id == -1 {
        id = e.global(TEXT_TABLE_USER_NEXT_ID);
        e.set_global(TEXT_TABLE_USER_NEXT_ID, id.wrapping_add(1));
    }
    let result = if id >= FIRST_USER_TEXT_ID
        && typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_bb00,
            crate::dispatch::templates::is_user_name(e, crate::word_as(name))
        ) {
        typed_call!(FAMILY, 0x009f_f8a0, register_name(e, name, id));
        id
    } else {
        TRAIT_NONE
    };
    typed_call!(FAMILY, 0x00a0_4500, super::tile::unlock(e));
    result
}

// Typed from 00a00a30
pub fn free_trait_list(e: &mut Engine) {
    typed_call!(FAMILY, 0x00a0_44f0, super::tile::lock(e));
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ae_91f0,
        crate::bs_audio::audio_maps::fn_00ae91f0(e, crate::word_as(TEXT_TABLE))
    );
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ae_91f0,
        crate::bs_audio::audio_maps::fn_00ae91f0(e, crate::word_as(TRAIT_EXTRA_DATA_MAP))
    );
    let mut node = TEXTURE_ENTRY_LIST;
    while node != 0 && e.mem.u32(node) != 0 {
        let item = e.mem.u32(node);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_bb50,
            crate::dispatch::templates::clear_atlas_entry(e, crate::word_as(item))
        );
        super::tile::deallocate(e, item);
        node = e.mem.u32(node + 4);
    }
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ae_83e0,
        crate::bs_audio::bsaudiomanager::fn_00ae83e0(e, crate::word_as(TEXTURE_ENTRY_LIST))
    );
    let mut node = FADE_CONTROLS_LIST;
    while node != 0 && e.mem.u32(node) != 0 {
        let item = e.mem.u32(node);
        super::tile::deallocate(e, item);
        node = e.mem.u32(node + 4);
    }
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ae_83e0,
        crate::bs_audio::bsaudiomanager::fn_00ae83e0(e, crate::word_as(FADE_CONTROLS_LIST))
    );
    typed_call!(FAMILY, 0x00a0_4500, super::tile::unlock(e));
}

// Typed from 00a00b50
pub fn set_menu_deleting(e: &mut Engine, this: Ptr<Tile>) {
    typed_call!(FAMILY, 0x00a0_44f0, super::tile::lock(e));
    let flags = e.get(this, Tile::uiFlags);
    if flags & FLAG_RELEASED == 0 && flags & FLAG_MENU_DELETING == 0 {
        e.set(this, Tile::uiFlags, flags | FLAG_MENU_DELETING);
        let mut node = e.get(this.at(Tile::xChildren), NiTPointerList::m_pkHead);
        while node != 0 {
            let child = e.mem.u32(node + 8);
            node = e.mem.u32(node);
            typed_call!(FAMILY, 0x00a0_0b50, set_menu_deleting(e, Ptr::new(child)));
        }
    }
    typed_call!(FAMILY, 0x00a0_4500, super::tile::unlock(e));
}

// Typed from 00a00c20
pub fn build_tile(e: &mut Engine, kind: u32) -> Ptr {
    let size = match kind {
        TYPE_RECT => 0x3c,
        TYPE_IMAGE | TYPE_HOT_RECT | TYPE_RADIAL => 0x48,
        TYPE_TEXT => 0x4c,
        TYPE_3D => 0x50,
        TYPE_MENU => 0x40,
        _ => return Ptr::NULL,
    };
    let block = allocate(e, size);
    if block.is_null() {
        return Ptr::NULL;
    }
    match kind {
        TYPE_RECT => {
            typed_call!(
                crate::interface::FAMILY,
                0x0070_9860,
                crate::interface::interface_cpp_p2::fn_00709860(e, crate::word_as(block))
            );
            e.mem.set_u32(block.addr(), VTABLE_TILE_RECT);
            block
        }
        TYPE_IMAGE | TYPE_HOT_RECT => typed_call!(
            crate::interface::FAMILY,
            0x0070_b5d0,
            crate::interface::lifecycle::tile_image_construct(e, crate::word_as(block))
        )
        .cast(),
        TYPE_TEXT => {
            typed_call!(
                crate::interface::FAMILY,
                0x0070_9860,
                crate::interface::interface_cpp_p2::fn_00709860(e, crate::word_as(block))
            );
            e.mem.set_u32(block.addr(), VTABLE_TILE_TEXT);
            e.mem.set_u8(block.addr() + 0x48, 0);
            block
        }
        TYPE_3D => typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_bc80,
            crate::dispatch::tile_graph::construct_3d(e, crate::word_as(block))
        )
        .cast(),
        TYPE_MENU => {
            typed_call!(
                crate::interface::FAMILY,
                0x0070_9860,
                crate::interface::interface_cpp_p2::fn_00709860(e, crate::word_as(block))
            );

            e.mem.set_u32(block.addr(), VTABLE_TILE_RECT);
            e.mem.set_u32(block.addr(), VTABLE_TILE_MENU);
            e.mem.set_u32(block.addr() + 0x3c, 0);
            block
        }
        _ => typed_call!(
            crate::dispatch::FAMILY,
            0x00a2_1660,
            crate::dispatch::radial_tile::construct(e, crate::word_as(block))
        )
        .cast(),
    }
}

// Typed from 00a014b0
pub fn depth(e: &mut Engine, this: Ptr<Tile>) -> f32 {
    let mut sum = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(this), crate::word_as(TRAIT_DEPTH))
    );
    let mut ancestor = e.get(this, Tile::pParent);
    while !ancestor.is_null() {
        let locus = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(
                e,
                crate::word_as(ancestor),
                crate::word_as(TRAIT_LOCUS)
            )
        );
        let counts = if differs_from_zero(e, locus) {
            true
        } else {
            let parent = e.get(ancestor, Tile::pParent);
            let root: Ptr<Tile> = Ptr::new(typed_call!(
                crate::interface::FAMILY,
                0x0070_6cd0,
                crate::interface::interface_cpp_p2::interface_get_menus_root(e)
            ));
            parent == root
        };
        if counts {
            let term = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(ancestor),
                    crate::word_as(TRAIT_DEPTH)
                )
            );
            sum = crate::native::to_float(x87_add(f64::from(term), f64::from(sum)));
        }
        ancestor = e.get(ancestor, Tile::pParent);
    }
    sum
}

// Typed from 00a01530
pub fn get_maximum_depth(e: &mut Engine) -> f32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_dfb0,
        crate::dispatch::menu_archive::max_depth(e)
    )
}

// Typed from 00a01540
pub fn subtree_depth(e: &mut Engine, tile: Ptr<Tile>) -> f32 {
    let mut deepest = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(TRAIT_DEPTH))
    );
    let mut node = e.get(tile.at(Tile::xChildren), NiTPointerList::m_pkHead);
    while node != 0 {
        let child: Ptr<Tile> = Ptr::new(e.mem.u32(node + 8));
        node = e.mem.u32(node);
        let locus = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(TRAIT_LOCUS))
        );
        let candidate = if differs_from_zero(e, locus) {
            let own_depth = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(tile),
                    crate::word_as(TRAIT_DEPTH)
                )
            );
            let below = typed_call!(FAMILY, 0x00a0_1540, subtree_depth(e, child));
            crate::native::to_float(x87_add(f64::from(below), f64::from(own_depth)))
        } else {
            typed_call!(FAMILY, 0x00a0_1540, subtree_depth(e, child))
        };

        deepest = if candidate < deepest {
            deepest
        } else {
            candidate
        };
    }
    deepest
}

// Typed from 00a01630
pub fn get_tile_from_node(e: &mut Engine, node: Ptr) -> Ptr<Tile> {
    typed_call!(FAMILY, 0x00a0_44f0, super::tile::lock(e));
    let mut result = 0;
    if !node.is_null() {
        let key = e.global::<u32>(TILE_EXTRA_DATA_KEY);
        let extra = typed_call!(
            crate::scene::FAMILY,
            0x00a5_bdd0,
            crate::scene::extra::get_extra_data(e, crate::word_as(node), crate::word_as(key))
        )
        .addr();
        if extra != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![extra + 4]);
        }
        e.with_stack(4, |e, held| {
            e.mem.set_u32(held.addr(), extra);
            let parent_node = e.mem.u32(node.addr() + 0x18);
            if extra == 0 && parent_node != 0 {
                let key = e.global::<u32>(TILE_EXTRA_DATA_KEY);
                let found = typed_call!(
                    crate::scene::FAMILY,
                    0x00a5_bdd0,
                    crate::scene::extra::get_extra_data(
                        e,
                        crate::word_as(parent_node),
                        crate::word_as(key)
                    )
                )
                .addr();
                typed_call!(
                    crate::scene::FAMILY,
                    0x0066_b0d0,
                    crate::scene::helpers::pointer_assign(
                        e,
                        crate::word_as(held),
                        crate::word_as(found)
                    )
                );
            }
            let held_now = e.mem.u32(held.addr());
            if held_now != 0 {
                result = e.mem.u32(held_now + 0xc);
            }
            release_reference(e, held_now);
        });
    }
    typed_call!(FAMILY, 0x00a0_4500, super::tile::unlock(e));
    Ptr::new(result)
}

// Typed from 00a01750
pub fn sever_extra_data(e: &mut Engine, this: Ptr<Tile>) {
    typed_call!(FAMILY, 0x00a0_44f0, super::tile::lock(e));
    let model = e.get(this, Tile::spModel);
    if !model.is_null() && e.mem.u16(model.addr() + 0x14) != 0 {
        let key = e.global::<u32>(TILE_EXTRA_DATA_KEY);
        let extra = typed_call!(
            crate::scene::FAMILY,
            0x00a5_bdd0,
            crate::scene::extra::get_extra_data(e, crate::word_as(model), crate::word_as(key))
        )
        .addr();
        if extra != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![extra + 4]);
            e.mem.set_u32(extra + 0xc, 0);
            release_reference(e, extra);
        }
    }
    typed_call!(FAMILY, 0x00a0_4500, super::tile::unlock(e));
}

// Typed from 00a018d0
pub fn split_argument(e: &mut Engine, name: Ptr, argument: Ptr) -> i32 {
    if name.is_null() || e.mem.i8(name.addr()) == 0 || argument.is_null() {
        return TRAIT_NONE;
    }
    e.with_stack(NAME_BUFFER_SIZE, |e, outside| {
        let mut inside_at: i32 = -1;
        e.mem.set_u8(argument.addr(), 0);
        e.mem.set_u8(outside.addr(), 0);
        let mut index: i32 = 0;
        while index < 0xff
            && e.mem
                .i8(name.addr() + u32::from_ne_bytes(index.to_ne_bytes()))
                != 0
        {
            e.mem.set_u8(
                argument.addr() + u32::from_ne_bytes(index.to_ne_bytes()) + 1,
                0,
            );
            e.mem.set_u8(
                outside.addr() + u32::from_ne_bytes(index.to_ne_bytes()) + 1,
                0,
            );
            let c = e
                .mem
                .u8(name.addr() + u32::from_ne_bytes(index.to_ne_bytes()));
            if c == b'(' {
                inside_at = 0;
            } else if c == b')' {
                index = 0x100;
            } else if inside_at < 0 {
                e.mem
                    .set_u8(outside.addr() + u32::from_ne_bytes(index.to_ne_bytes()), c);
            } else {
                e.mem.set_u8(
                    argument.addr() + u32::from_ne_bytes(inside_at.to_ne_bytes()),
                    c,
                );
                inside_at += 1;
            }
            index += 1;
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(outside))
        )
    })
}

// Typed from 00a01a70
pub fn name_for_trait(e: &mut Engine, value: i32) -> Ptr {
    let bucket_count: u32 = e.global(TEXT_TABLE_BUCKET_COUNT);
    let buckets: u32 = e.global(TEXT_TABLE_BUCKETS);
    let mut first = 0;
    for index in 0..bucket_count {
        let bucket = e.mem.u32(buckets + index * 4);
        if bucket != 0 {
            first = bucket;
            break;
        }
    }
    e.with_stack(12, |e, slots| {
        let (node, key, entry_value) = (slots.addr(), slots.addr() + 4, slots.addr() + 8);
        e.mem.set_u32(node, first);
        while e.mem.u32(node) != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_c850,
                crate::dispatch::tile_graph::next_entry(
                    e,
                    crate::word_as(TEXT_TABLE),
                    crate::word_as(node),
                    crate::word_as(key),
                    crate::word_as(entry_value)
                )
            );
            if e.mem.i32(entry_value) == value {
                return Ptr::new(e.mem.u32(key));
            }
        }
        Ptr::NULL
    })
}

// Typed from 00a01b00
pub fn read_file(e: &mut Engine, this: Ptr<Tile>, path: Ptr) -> Ptr<Tile> {
    let line_word = e.tls() + TLS_CURRENT_LINE;
    let saved_line = e.mem.u32(line_word);
    e.mem.set_u32(line_word, 0xd);
    e.set_global(XML_ERROR_FLAG, 0u8);

    let (uio, keep) = if e.uio() {
        e.with_stack(4, |e, keep| {
            e.mem.set_u8(keep.addr(), 0);
            let storage = e.site(UIO_READ_FILE_SITE, &[path.addr(), keep.addr()]);
            (storage, storage.is_some() && e.mem.u8(keep.addr()) != 0)
        })
    } else {
        (None, false)
    };
    let storage = match uio {
        Some(storage) => Ptr::new(storage),
        None => typed_call!(FAMILY, 0x00a0_1e20, parse_file(e, path, Ptr::NULL, 0)),
    };
    let failed = |e: &mut Engine| {
        let failed = e.global::<u8>(XML_ERROR_FLAG) != 0;
        if failed {
            e.mem.set_u32(line_word, saved_line);
        }
        failed
    };
    if failed(e) {
        return Ptr::NULL;
    }
    let template = storage_template(e, storage);
    let tile = typed_call!(FAMILY, 0x00a0_31b0, build_and_name_tree(e, this, template));
    if failed(e) {
        return Ptr::NULL;
    }
    let template = storage_template(e, storage);
    typed_call!(
        FAMILY,
        0x00a0_33b0,
        connect_traits_to_tree(e, tile, template)
    );
    if failed(e) {
        return Ptr::NULL;
    }
    let menu = typed_call!(FAMILY, 0x00a0_3c90, get_menu(e, tile));
    if !menu.is_null() {
        let mut node = storage.addr() + 4;
        while node != 0 && e.mem.u32(node) != 0 {
            let sub_template = e.mem.u32(node);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_dd80,
                crate::dispatch::menu_arrays::prepend_template(
                    e,
                    crate::word_as(menu),
                    crate::word_as(sub_template)
                )
            );

            e.mem.set_u8(menu.addr() + 0x1d, u8::from(!keep));
            e.set(storage, BuildStorage::bDeleteTemplates, keep);
            if failed(e) {
                return Ptr::NULL;
            }
            node = e.mem.u32(node + 4);
        }
    }

    if !keep && !storage.is_null() {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_ad40,
            crate::dispatch::templates::destroy_build(e, crate::word_as(storage))
        );
        super::tile::deallocate(e, storage.addr());
    }
    let lock_owner: u32 = e.global(INTERFACE_LOCK_OWNER);
    enter_critical_section(e, lock_owner + 0x80);
    if !tile.is_null() {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_4620,
            crate::dispatch::tile_graph::update_children(e, crate::word_as(tile), 0)
        );
    }
    let lock_owner: u32 = e.global(INTERFACE_LOCK_OWNER);
    leave_critical_section(e, lock_owner + 0x80);
    e.set_global(XML_ERROR_FLAG, 0u8);
    e.mem.set_u32(line_word, saved_line);
    tile
}

// Typed from 00a01e20
pub fn parse_file(e: &mut Engine, path: Ptr, buffer: Ptr, length: u32) -> Ptr<BuildStorage> {
    let block = allocate(e, 0x14);
    let storage: Ptr<BuildStorage> = if block.is_null() {
        Ptr::NULL
    } else {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_ac80,
            crate::dispatch::templates::init_build(e, crate::word_as(block))
        )
        .cast()
    };
    let mut xml: Ptr<XmlStorage> = Ptr::NULL;
    let (data, size) = if buffer.is_null() {
        xml = typed_call!(crate::dispatch::FAMILY, 0x00a1_c9b0, crate::dispatch::menu_archive::get_xml(e, crate::word_as(path), crate::word_as(0u32)); words path, 0u32).cast();
        if xml.is_null() {
            (0, 0)
        } else {
            typed_call!(FAMILY, 0x00a0_2d40, insert_included_files(e, xml));
            (
                e.get(xml, XmlStorage::pXMLData).addr(),
                e.get(xml, XmlStorage::iFileSize),
            )
        }
    } else {
        (buffer.addr(), length)
    };

    let complete = e.with_stack(FRAME_BELOW_EBP, |e, frame| {
        let ebp = frame.addr() + FRAME_BELOW_EBP;
        let (tag, text, converted) = (ebp - 0x94, ebp - 0x10bc, ebp - 0x20cc);
        parse_xml(e, path, (data, size), storage, (tag, text, converted))
    });
    if !complete {
        return Ptr::NULL;
    }
    if !xml.is_null() {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_be10,
            crate::dispatch::templates::delete_xml(e, crate::word_as(xml), 1)
        );
    }
    storage
}

// Typed from 00a02d40
pub fn insert_included_files(e: &mut Engine, xml: Ptr<XmlStorage>) -> bool {
    let old_text = e.get(xml, XmlStorage::pXMLData).addr();
    let mut include = (engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_7750,
        crate::crt::unplaced_b_g5::strstr(e, crate::word_as(old_text), crate::word_as(INCLUDE_TAG))
    ))
    .addr();
    if include == 0 {
        return false;
    }
    e.with_stack(8, |e, result| {
        let size = e.get(xml, XmlStorage::iFileSize) + 1;
        let buffer = allocate(e, size).addr();
        typed_call!(crate::crt::FAMILY, 0x00ec_61c0, crate::crt::mem::memset(e, crate::word_as(buffer), 0, crate::word_as(size)));
        let head = include - old_text;
        typed_call!(crate::crt::FAMILY, 0x00ec_8d5f, crate::crt::string::strncpy_s(e, crate::word_as(buffer), crate::word_as(head + 1), crate::word_as(old_text), crate::word_as(head)));
        typed_call!(crate::magic::FAMILY, 0x0040_37f0, crate::magic::effect_processing::bs_string_set(e, crate::word_as(result), crate::word_as(buffer), 0x4000));
        let mut last = false;
        while !last {
            e.with_stack(8, |e, path_string| {
                let tag_length = typed_call!(crate::crt::FAMILY, 0x00ec_7690, crate::crt::string::strchr(e, crate::word_as(include), 0x3e)) - include + 1;
                typed_call!(crate::crt::FAMILY, 0x00ec_61c0, crate::crt::mem::memset(e, crate::word_as(buffer), 0, crate::word_as(size)));
                let name = e.with_stack(4, |e, context| {
                    typed_call!(crate::crt::FAMILY, 0x00ec_c5f8, crate::crt::stdio_b::strtok_s(e, crate::word_as(include), crate::word_as(QUOTE_DELIMITER), crate::word_as(context)));
                    typed_call!(crate::crt::FAMILY, 0x00ec_c5f8, crate::crt::stdio_b::strtok_s(e, Ptr::new(0), crate::word_as(QUOTE_DELIMITER), crate::word_as(context))).addr()
                });
                e.call(STRING_FORMAT, &args![path_string, PREFAB_PATH_FORMAT, name]);
                let path = e.mem.u32(path_string.addr());
                let prefab: Ptr<XmlStorage> = typed_call!(crate::dispatch::FAMILY, 0x00a1_c9b0, crate::dispatch::menu_archive::get_xml(e, crate::word_as(path), crate::word_as(0u32)); words path, 0u32).cast();
                let prefab_text = e.get(prefab, XmlStorage::pXMLData);
                typed_call!(crate::magic::FAMILY, 0x0040_4820, crate::magic::operations::bs_string_append(e, crate::word_as(result), crate::word_as(prefab_text)));
                if !prefab.is_null() {
                    typed_call!(crate::dispatch::FAMILY, 0x00a0_be70, crate::dispatch::templates::destroy_xml(e, crate::word_as(prefab)));
                    super::tile::deallocate(e, prefab.addr());
                }
                let after_tag = include + tag_length;
                let next = (engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_7750, crate::crt::unplaced_b_g5::strstr(e, crate::word_as(after_tag), crate::word_as(INCLUDE_TAG)))).addr();
                typed_call!(crate::crt::FAMILY, 0x00ec_61c0, crate::crt::mem::memset(e, crate::word_as(buffer), 0, crate::word_as(size)));
                if next != 0 {
                    let between = next - after_tag;
                    typed_call!(crate::crt::FAMILY, 0x00ec_8d5f, crate::crt::string::strncpy_s(e, crate::word_as(buffer), crate::word_as(between + 1), crate::word_as(after_tag), crate::word_as(between)));
                    include = next;
                } else {
                    typed_call!(crate::crt::FAMILY, 0x00ec_65a6, crate::crt::string_b::strcpy_s(e, crate::word_as(buffer), crate::word_as(size), crate::word_as(after_tag)));
                    last = true;
                }
                typed_call!(crate::magic::FAMILY, 0x0040_4820, crate::magic::operations::bs_string_append(e, crate::word_as(result), crate::word_as(buffer)));
                typed_call!(crate::magic::FAMILY, 0x0040_37f0, crate::magic::effect_processing::bs_string_set(e, crate::word_as(path_string), Ptr::new(0), 0));
            });
        }
        super::tile::deallocate(e, old_text);


        let result_length = |e: &mut Engine| {
            if e.mem.u16(result.addr() + 4) == 0xffff {
                let text = e.mem.u32(result.addr());
                typed_call!(crate::crt::FAMILY, 0x00ec_6130, crate::crt::string::strlen(e, crate::word_as(text)))
            } else {
                u32::from(e.mem.u16(result.addr() + 4))
            }
        };
        let length = result_length(e);
        let new_text = allocate(e, length + 1);
        e.set(xml, XmlStorage::pXMLData, new_text);
        let length = result_length(e);
        let text = e.mem.u32(result.addr());
        typed_call!(crate::crt::FAMILY, 0x00ec_65a6, crate::crt::string_b::strcpy_s(e, crate::word_as(new_text), crate::word_as(length + 1), crate::word_as(text)));
        let length = result_length(e);
        e.set(xml, XmlStorage::iFileSize, length);
        super::tile::deallocate(e, buffer);
        typed_call!(FAMILY,0x00a0_2d40,insert_included_files(e,xml));
        typed_call!(crate::magic::FAMILY, 0x0040_37f0, crate::magic::effect_processing::bs_string_set(e, crate::word_as(result), Ptr::new(0), 0));
    });
    true
}

// Typed from 00a031b0
pub fn build_and_name_tree(
    e: &mut Engine,
    this: Ptr<Tile>,
    template: Ptr<TileTemplate>,
) -> Ptr<Tile> {
    let mut first: Ptr<Tile> = Ptr::NULL;
    let mut parent = this;
    let mut node = e.get(template.at(TileTemplate::xList), NiTPointerList::m_pkHead);
    while node != 0 {
        let item: Ptr<TileTemplateItem> = Ptr::new(e.mem.u32(node + 8));
        node = e.mem.u32(node);
        match e.get(item, TileTemplateItem::iCmd) {
            TI_TILE_START => {
                let type_number = e.get(item, TileTemplateItem::fVal);
                let kind = float_to_int(e, type_number);
                let tile: Ptr<Tile> = typed_call!(
                    FAMILY,
                    0x00a0_0c20,
                    build_tile(e, u32::from_ne_bytes(kind.to_ne_bytes()))
                )
                .cast();
                if tile.is_null() {
                    e.call(PRINT_ERROR, &args![MSG_UNABLE_TO_CREATE_TILE]);
                    return Ptr::NULL;
                }
                let name = e.mem.u32(item.addr() + 8);
                e.vcall(tile.addr(), 4, &args![parent, name, 0u32]);
                let is_hot_rect = f64::from(type_number) == e.global::<f64>(HOT_RECT_TYPE_VALUE);
                if is_hot_rect {
                    let minus_one: f32 = e.global(MINUS_ONE);
                    let full: f32 = e.global(TWO_FIFTY_FIVE);
                    typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(TRAIT_ID), crate::word_as(minus_one), crate::word_as(1u32)); words tile, TRAIT_ID, minus_one, 1u32);
                    typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), TRAIT_TARGET, 1.0f32, 1u8); words tile, TRAIT_TARGET, 1.0f32, 1u32);
                    typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(TRAIT_BRIGHTNESS), crate::word_as(minus_one), crate::word_as(1u32)); words tile, TRAIT_BRIGHTNESS, minus_one, 1u32);
                    typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(TRAIT_RED), crate::word_as(full), crate::word_as(1u32)); words tile, TRAIT_RED, full, 1u32);
                    typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(TRAIT_GREEN), crate::word_as(full), crate::word_as(1u32)); words tile, TRAIT_GREEN, full, 1u32);
                    typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(TRAIT_BLUE), crate::word_as(full), crate::word_as(1u32)); words tile, TRAIT_BLUE, full, 1u32);
                    typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), TRAIT_ALPHA, 0.0f32, 1u8); words tile, TRAIT_ALPHA, 0.0f32, 1u32);
                    typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(TRAIT_FILENAME), crate::word_as(SOLID_TEXTURE_NAME), crate::word_as(1u32)); words tile, TRAIT_FILENAME, SOLID_TEXTURE_NAME, 1u32);
                    let atlas: u32 = e.global(DEFAULT_ATLAS_NAME);
                    typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(TRAIT_TEX_ATLAS), crate::word_as(atlas), crate::word_as(1u32)); words tile, TRAIT_TEX_ATLAS, atlas, 1u32);
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_7530,
                        crate::dispatch::tile_graph::add_needs_update(
                            e,
                            crate::word_as(tile),
                            crate::word_as(UPDATE_TEXTURE)
                        )
                    );
                }
                if first.is_null() {
                    first = tile;
                }
                e.set(item, TileTemplateItem::u, tile.addr());
                parent = tile;
            }
            TI_TILE_END => {
                parent = e.get(parent, Tile::pParent);
            }
            _ => {}
        }
    }
    first
}

// Typed from 00a033b0
pub fn connect_traits_to_tree(e: &mut Engine, _unused_0: Ptr<Tile>, template: Ptr<TileTemplate>) {
    let mut first: Ptr<Tile> = Ptr::NULL;
    let mut current: Ptr<Tile> = Ptr::NULL;
    let mut trait_id: i32 = 0;
    let mut node = e.get(template.at(TileTemplate::xList), NiTPointerList::m_pkHead);
    while node != 0 {
        let item: Ptr<TileTemplateItem> = Ptr::new(e.mem.u32(node + 8));
        node = e.mem.u32(node);
        let value = e.get(item, TileTemplateItem::fVal);
        let argument = e.get(item, TileTemplateItem::u);
        let text = e.mem.u32(item.addr() + 8);
        match e.get(item, TileTemplateItem::iCmd) {
            TI_TILE_START => {
                current = Ptr::new(argument);
                if first.is_null() {
                    first = current;
                }
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_7530,
                    crate::dispatch::tile_graph::add_needs_update(
                        e,
                        crate::word_as(current),
                        crate::word_as(FLAG_TILE_LOADING)
                    )
                );
            }
            TI_TILE_END => {
                let flags = e.get(current, Tile::uiFlags);
                if flags & FLAG_TILE_LOADING != 0 {
                    e.set(current, Tile::uiFlags, flags ^ FLAG_TILE_LOADING);
                }
                enter_critical_section(e, TILE_CRITICAL_SECTION);
                let traits = current.at(Tile::xTraits);
                let mut index = 0;
                while index < e.get(traits, BSSimpleArray::iSize) {
                    let buffer = e.get(traits, BSSimpleArray::pBuffer);
                    let trait_value = e.mem.u32(buffer + index * 4);
                    if e.mem.i32(trait_value) != TRAIT_CLASS {
                        e.call(VALUE_CALCULATE_VALUE, &args![trait_value, 1u32]);
                    }
                    index += 1;
                }
                leave_critical_section(e, TILE_CRITICAL_SECTION);
                current = e.get(current, Tile::pParent);
            }
            TI_SIMPLE_TRAIT => {
                if current.is_null() {
                    e.call(PRINT_ERROR, &args![MSG_TRAIT_OUTSIDE_TILE]);
                    continue;
                }
                let item_trait = i32::from_ne_bytes(argument.to_ne_bytes());
                let mut is_string = false;
                if f64::from(value) == e.global::<f64>(NO_TRAIT_VALUE) {
                    let length = if e.mem.u16(item.addr() + 0xc) == 0xffff {
                        typed_call!(
                            crate::crt::FAMILY,
                            0x00ec_6130,
                            crate::crt::string::strlen(e, crate::word_as(text))
                        )
                    } else {
                        u32::from(e.mem.u16(item.addr() + 0xc))
                    };
                    is_string = length != 0;
                }
                if !is_string && (item_trait == TRAIT_STRING || item_trait == TRAIT_FILENAME) {
                    is_string = true;
                }
                if !is_string {
                    typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(current), crate::word_as(item_trait), crate::word_as(value), crate::word_as(1u32)); words current, item_trait, value, 1u32);
                } else if item_trait == TAG_NAME {
                    typed_call!(
                        crate::extra_data::FAMILY,
                        0x0043_8470,
                        crate::extra_data::object_templates::bs_string_t_set(
                            e,
                            crate::word_as(current.at(Tile::xName)),
                            crate::word_as(item.at(TileTemplateItem::xStr))
                        )
                    );
                } else if item_trait == TRAIT_FILENAME && tile_type(e, current) == TYPE_IMAGE {
                    typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(current), crate::word_as(item_trait), crate::word_as(text), crate::word_as(1u32)); words current, item_trait, text, 1u32);
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_7530,
                        crate::dispatch::tile_graph::add_needs_update(
                            e,
                            crate::word_as(current),
                            crate::word_as(UPDATE_TEXTURE)
                        )
                    );
                } else {
                    typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(current), crate::word_as(item_trait), crate::word_as(text), crate::word_as(1u32)); words current, item_trait, text, 1u32);
                }
            }
            TI_TRAIT_START => {
                trait_id = float_to_int(e, value);
            }
            TI_TRAIT_END => {
                trait_id = 0;
            }
            TI_SIMPLE_ACTION => {
                if trait_id == 0 {
                    e.call(PRINT_ERROR, &args![MSG_ACTION_OUTSIDE_TRAIT]);
                } else {
                    let trait_value = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_1000,
                        crate::dispatch::tile::get_or_create_value(
                            e,
                            crate::word_as(current),
                            crate::word_as(trait_id)
                        )
                    )
                    .cast::<()>();
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_9080,
                        crate::dispatch::tile_graph::value_add_action(
                            e,
                            crate::word_as(trait_value),
                            crate::word_as(argument),
                            crate::word_as(value)
                        )
                    );
                }
            }
            TI_TRAIT_LINK => {
                if trait_id == 0 {
                    e.call(PRINT_ERROR, &args![MSG_ACTION_LINK_OUTSIDE_TRAIT]);
                } else {
                    let link = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_8b20,
                        crate::dispatch::tile::find_by_path(
                            e,
                            crate::word_as(current),
                            crate::word_as(text)
                        )
                    )
                    .addr();
                    if link != 0 {
                        let number = float_to_int_rounded(value);
                        let trait_value = typed_call!(
                            crate::dispatch::FAMILY,
                            0x00a0_1000,
                            crate::dispatch::tile::get_or_create_value(
                                e,
                                crate::word_as(current),
                                crate::word_as(trait_id)
                            )
                        )
                        .cast::<()>();
                        typed_call!(
                            crate::dispatch::FAMILY,
                            0x00a0_9130,
                            crate::dispatch::tile_graph::add_reference_action(
                                e,
                                crate::word_as(trait_value),
                                crate::word_as(argument),
                                crate::word_as(link),
                                crate::word_as(number)
                            )
                        );
                    }
                }
            }
            TI_ACTION_START | TI_ACTION_END => {
                let (action, message) = if e.get(item, TileTemplateItem::iCmd) == TI_ACTION_START {
                    (ACTION_LEFT_PAREN, MSG_ACTION_BEGUN_OUTSIDE_TRAIT)
                } else {
                    (ACTION_RIGHT_PAREN, MSG_ACTION_ENDED_OUTSIDE_TRAIT)
                };
                if trait_id == 0 {
                    e.call(PRINT_ERROR, &args![message]);
                } else {
                    let number = crate::native::to_float(f64::from(float_to_int_rounded(value)));
                    let trait_value = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_1000,
                        crate::dispatch::tile::get_or_create_value(
                            e,
                            crate::word_as(current),
                            crate::word_as(trait_id)
                        )
                    )
                    .cast::<()>();
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_9080,
                        crate::dispatch::tile_graph::value_add_action(
                            e,
                            crate::word_as(trait_value),
                            crate::word_as(action),
                            crate::word_as(number)
                        )
                    );
                }
            }
            _ => {}
        }
    }
}

// Typed from 00a037e0
pub fn final_post_parse(
    e: &mut Engine,
    this: Ptr<Tile>,
    trait_id: i32,
    value: f32,
    _unused_3: u32,
) -> Ptr<Tile> {
    let queue = |e: &mut Engine, flags: u32| {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_7530,
            crate::dispatch::tile_graph::add_needs_update(
                e,
                crate::word_as(this),
                crate::word_as(flags)
            )
        );
    };
    if matches!(trait_id, TRAIT_X | TRAIT_Y | TRAIT_DEPTH) {
        if trait_id == TRAIT_DEPTH {
            let mut total = value;
            let mut ancestor = this;
            loop {
                let parent = e.get(ancestor, Tile::pParent);
                if parent.is_null() || e.get(parent, Tile::pParent).is_null() {
                    break;
                }
                let locus = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_11b0,
                    crate::dispatch::tile::get_float(
                        e,
                        crate::word_as(ancestor),
                        crate::word_as(TRAIT_LOCUS)
                    )
                );
                if differs_from_zero(e, locus) {
                    let own = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_11b0,
                        crate::dispatch::tile::get_float(
                            e,
                            crate::word_as(ancestor),
                            crate::word_as(TRAIT_DEPTH)
                        )
                    );
                    total = crate::native::to_float(x87_add(f64::from(own), f64::from(total)));
                }
                ancestor = parent;
            }
            let menu = typed_call!(FAMILY, 0x00a0_3c90, get_menu(e, this));
            let menu_tile = typed_call!(FAMILY, 0x00a0_3d40, get_menu_tile(e, this));
            if !menu.is_null() && !menu_tile.is_null() && menu_tile != this {
                let menu_depth = e.mem.i32(menu.addr() + 0x18);
                if f64::from(total) > f64::from(menu_depth) {
                    let depth = float_to_int(e, total);
                    e.mem.set_i32(menu.addr() + 0x18, depth);
                }
            }
        }
        let clip_window = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(
                e,
                crate::word_as(this),
                crate::word_as(TRAIT_CLIP_WINDOW)
            )
        );
        if differs_from_zero(e, clip_window) {
            queue(e, UPDATE_SCISSOR_WINDOW);
        }
        queue(e, UPDATE_POSITION);
        return this;
    }

    let kind = tile_type(e, this);
    if kind == TYPE_TEXT
        && (matches!(
            trait_id,
            TRAIT_WRAP_WIDTH
                | TRAIT_WRAP_LIMIT
                | TRAIT_WRAP_LINES
                | TRAIT_LINE_GAP
                | TRAIT_PAGE_NUM
                | TRAIT_IS_HTML
                | TRAIT_FONT
                | TRAIT_JUSTIFY
        ) || (e.uio()
            && e.site(
                UIO_FINAL_POST_PARSE_SITE,
                &[u32::from_ne_bytes(trait_id.to_ne_bytes())],
            )
            .is_some()))
    {
        queue(e, UPDATE_CREATE);
        return this;
    }
    if matches!(
        trait_id,
        TRAIT_WIDTH | TRAIT_HEIGHT | TRAIT_CROP_X | TRAIT_CROP_Y
    ) && tile_type(e, this) == TYPE_IMAGE
    {
        let clip_window = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(
                e,
                crate::word_as(this),
                crate::word_as(TRAIT_CLIP_WINDOW)
            )
        );
        if differs_from_zero(e, clip_window) {
            queue(e, UPDATE_SCISSOR_WINDOW);
        }
        queue(e, UPDATE_GEOMETRY);
        return this;
    }
    if trait_id == TRAIT_CLIP_WINDOW
        && (tile_type(e, this) == TYPE_IMAGE || tile_type(e, this) == TYPE_RECT)
    {
        queue(e, UPDATE_SCISSOR_WINDOW);
        return this;
    }
    if trait_id == TRAIT_CLIPS
        && (tile_type(e, this) == TYPE_IMAGE || tile_type(e, this) == TYPE_TEXT)
    {
        queue(e, UPDATE_SCISSOR);
        let mut node = e.get(this.at(Tile::xChildren), NiTPointerList::m_pkHead);
        while node != 0 {
            let child: Ptr<Tile> = Ptr::new(e.mem.u32(node + 8));
            node = e.mem.u32(node);
            let clips = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(this),
                    crate::word_as(TRAIT_CLIPS)
                )
            );
            typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(child), crate::word_as(TRAIT_CLIPS), crate::word_as(clips), crate::word_as(1u32)); words child, TRAIT_CLIPS, clips, 1u32);
        }
        return this;
    }
    if trait_id == TRAIT_VISIBLE {
        queue(e, UPDATE_VISIBILITY);
        return this;
    }
    if matches!(
        trait_id,
        TRAIT_ALPHA | TRAIT_RED | TRAIT_GREEN | TRAIT_BLUE | TRAIT_SYSTEM_COLOR | TRAIT_BRIGHTNESS
    ) {
        if tile_type(e, this) == TYPE_IMAGE || tile_type(e, this) == TYPE_TEXT {
            queue(e, UPDATE_COLOR);
        }
        return this;
    }
    if trait_id == TRAIT_FILENAME
        && tile_type(e, this) == TYPE_IMAGE
        && !typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11f0,
            crate::dispatch::tile::get_string(
                e,
                crate::word_as(this),
                crate::word_as(TRAIT_FILENAME)
            )
        )
        .cast::<()>()
        .is_null()
    {
        queue(e, UPDATE_TEXTURE);
        return this;
    }
    if trait_id == TRAIT_FILENAME
        && tile_type(e, this) == TYPE_3D
        && !typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11f0,
            crate::dispatch::tile::get_string(
                e,
                crate::word_as(this),
                crate::word_as(TRAIT_FILENAME)
            )
        )
        .cast::<()>()
        .is_null()
    {
        queue(e, UPDATE_NIF_FILE);
        return this;
    }
    if trait_id == TRAIT_LOCUS {
        queue(e, UPDATE_LOCUS);
        return this;
    }
    if trait_id == TRAIT_ID {
        let menu = typed_call!(FAMILY, 0x00a0_3c90, get_menu(e, this));
        if !menu.is_null() {
            let id = float_to_int(e, value);
            e.vcall(menu.addr(), 4, &args![id, this]);
        }
    }
    if matches!(
        trait_id,
        TRAIT_ROTATE_ANGLE | TRAIT_ROTATE_AXIS_X | TRAIT_ROTATE_AXIS_Y
    ) {
        queue(e, UPDATE_POSITION);
        return this;
    }
    Ptr::NULL
}

// Typed from 00a03c60
pub fn get_rendered_menu(e: &mut Engine, this: Ptr<Tile>) -> u8 {
    let menu = typed_call!(FAMILY, 0x00a0_3c90, get_menu(e, this));
    e.mem.u8(menu.addr() + 0x1c)
}

// Typed from 00a03c90
pub fn get_menu(e: &mut Engine, this: Ptr<Tile>) -> Ptr {
    typed_call!(FAMILY, 0x00a0_44f0, super::tile::lock(e));
    let menu_tile = typed_call!(FAMILY, 0x00a0_3d40, get_menu_tile(e, this));
    let menu = if !menu_tile.is_null() && tile_type(e, menu_tile) == TYPE_MENU {
        Ptr::new(e.mem.u32(menu_tile.addr() + 0x3c))
    } else {
        Ptr::NULL
    };
    typed_call!(FAMILY, 0x00a0_4500, super::tile::unlock(e));
    menu
}

// Typed from 00a03d40
pub fn get_menu_tile(e: &mut Engine, this: Ptr<Tile>) -> Ptr<Tile> {
    typed_call!(FAMILY, 0x00a0_44f0, super::tile::lock(e));
    let mut tile = this;
    while !tile.is_null() {
        let parent = e.get(tile, Tile::pParent);
        if parent.is_null() || e.get(parent, Tile::pParent).is_null() {
            break;
        }
        tile = parent;
    }
    typed_call!(FAMILY, 0x00a0_4500, super::tile::unlock(e));
    tile
}

// Typed from 00a03eb0
pub fn get_child_by_id(e: &mut Engine, this: Ptr<Tile>, id: i32) -> Ptr<Tile> {
    typed_call!(FAMILY, 0x00a0_44f0, super::tile::lock(e));
    let mut result = Ptr::NULL;
    let mut node = e.get(this.at(Tile::xChildren), NiTPointerList::m_pkHead);
    while node != 0 {
        let child: Ptr<Tile> = Ptr::new(e.mem.u32(node + 8));
        node = e.mem.u32(node);
        let child_id = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(child), crate::word_as(TRAIT_ID))
        );
        if f64::from(id) == f64::from(child_id) {
            result = child;
            break;
        }
    }
    typed_call!(FAMILY, 0x00a0_4500, super::tile::unlock(e));
    result
}

// Typed from 00a03f70
pub fn get_first_ref_copy(e: &mut Engine, this: Ptr<Tile>, trait_id: i32, out: Ptr) -> u32 {
    typed_call!(FAMILY, 0x00a0_44f0, super::tile::lock(e));
    let value: Ptr<TileValue> = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_0f30,
        crate::dispatch::tile::get_value(e, crate::word_as(this), crate::word_as(trait_id))
    )
    .cast::<()>()
    .cast();
    let mut answer = 0;
    if value.is_null() {
        let parent = e.get(this, Tile::pParent);
        if !parent.is_null() {
            answer = typed_call!(
                FAMILY,
                0x00a0_3f70,
                get_first_ref_copy(e, parent, trait_id, out)
            );
            typed_call!(FAMILY, 0x00a0_4500, super::tile::unlock(e));
            return answer;
        }
    } else {
        let mut action = e.get(value, TileValue::pActionListA).addr();
        let mut found = false;
        while action != 0 && !found {
            if e.mem.i32(action + 4) == VA_REF && e.vcall(action, 4, &[]).u32() != 0 {
                let referenced = e.vcall(action, 4, &[]).u32();
                answer = e.mem.u32(referenced + 4);
                let referenced = e.vcall(action, 4, &[]).u32();
                let referenced_trait = e.mem.u32(referenced);
                e.mem.set_u32(out.addr(), referenced_trait);
                found = true;
            }
            action = e.mem.u32(action + 8);
        }
    }
    typed_call!(FAMILY, 0x00a0_4500, super::tile::unlock(e));
    answer
}

// Typed from 00a040a0
pub fn is_visible(e: &mut Engine, this: Ptr<Tile>) -> bool {
    let mut hidden = false;
    let mut node = e.get(this, Tile::spModel).addr();
    while !hidden && node != 0 {
        hidden |= e.mem.u32(node + 0x30) & 1 != 0;
        node = e.mem.u32(node + 0x18);
    }
    !hidden
}

// Typed from 00a04100
pub fn ancestor_by_id(e: &mut Engine, this: Ptr<Tile>) -> bool {
    let mut tile = e.get(this, Tile::pParent);
    while !tile.is_null() {
        let id = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(TRAIT_ID))
        );
        if f64::from(id) != e.global::<f64>(ID_VALUE_110) {
            panic!("fn_00a04100: the game loops forever on a tile whose id is not 110");
        }
        tile = e.get(tile, Tile::pParent);
    }
    false
}

// Typed from 00a04150
pub fn delete_children(e: &mut Engine, this: Ptr<Tile>) {
    typed_call!(FAMILY, 0x00a0_44f0, super::tile::lock(e));
    let mut node = e.get(this.at(Tile::xChildren), NiTPointerList::m_pkHead);
    while node != 0 {
        let child = e.mem.u32(node + 8);
        node = e.mem.u32(node);
        if child != 0 {
            e.vcall(child, 0, &args![1u32]);
        }
    }
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x004e_d900,
        crate::main_unit::script_profiler::ni_t_pointer_list_base_remove_all(
            e,
            crate::word_as(this.addr() + 4)
        )
    );
    typed_call!(FAMILY, 0x00a0_4500, super::tile::unlock(e));
}

// Typed from 00a04200
pub fn update_all(e: &mut Engine, flag: bool) {
    let line_word = e.tls() + TLS_CURRENT_LINE;
    let saved_line = e.mem.u32(line_word);
    e.mem.set_u32(line_word, 0xd);
    enter_critical_section(e, TILE_CRITICAL_SECTION);
    e.set_global(NEEDS_CHECK_HIBERNATE, 0u8);
    while e.mem.u32(DIRTY_TILES_LIST + 8) != 0 {
        let tile = typed_call!(FAMILY, 0x00a0_7580, get_next_dirty_tile(e, true));
        if tile.is_null() {
            continue;
        }
        let flags = e.get(tile, Tile::uiFlags);
        if flags & (FLAG_RELEASED | FLAG_MENU_DELETING | FLAG_HIBERNATED) != 0
            || flags & UPDATE_MASK == 0
        {
            continue;
        }
        let changed = typed_call!(FAMILY, 0x00a0_4640, update_tile(e, tile, true));
        let needs = e.mem.u8(tile.addr() + 0x34) | u8::from(changed);
        e.mem.set_u8(tile.addr() + 0x34, needs);
        if changed {
            let manager = e.global::<u32>(INTERFACE_MANAGER);
            typed_call!(
                crate::interface::FAMILY,
                0x0071_3da0,
                crate::interface::framed::interface_manager_add_tile_to_update_list(
                    e,
                    crate::word_as(manager),
                    crate::word_as(tile)
                )
            );
        }
        let parent = e.get(tile, Tile::pParent);
        let root: Ptr<Tile> = Ptr::new(typed_call!(
            crate::interface::FAMILY,
            0x0070_6cd0,
            crate::interface::interface_cpp_p2::interface_get_menus_root(e)
        ));
        if parent == root {
            let stacking = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(tile),
                    crate::word_as(TRAIT_STACKING_TYPE)
                )
            );
            if f64::from(stacking) == e.global::<f64>(STACKING_TYPE_102) {
                let value = e.global::<f32>(STACKING_VALUE_6000);
                typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(TRAIT_STACKING_TYPE), crate::word_as(value), crate::word_as(1u32)); words tile, TRAIT_STACKING_TYPE, value, 1u32);
            } else {
                let stacking = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_11b0,
                    crate::dispatch::tile::get_float(
                        e,
                        crate::word_as(tile),
                        crate::word_as(TRAIT_STACKING_TYPE)
                    )
                );
                if f64::from(stacking) == e.global::<f64>(STACKING_TYPE_103) {
                    let value = e.global::<f32>(STACKING_VALUE_6001);
                    typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(TRAIT_STACKING_TYPE), crate::word_as(value), crate::word_as(1u32)); words tile, TRAIT_STACKING_TYPE, value, 1u32);
                }
            }
        }
    }
    if e.global::<u8>(NEEDS_CHECK_HIBERNATE) != 0 {
        typed_call!(FAMILY, 0x00a0_78e0, check_hibernating_tiles(e));
        typed_call!(FAMILY, 0x00a0_4200, update_all(e, flag));
        leave_critical_section(e, TILE_CRITICAL_SECTION);
        e.mem.set_u32(line_word, saved_line);
        return;
    }
    if flag {
        let inner_line = e.mem.u32(line_word);
        e.mem.set_u32(line_word, 0xd);
        let manager = e.global::<u32>(INTERFACE_MANAGER);
        typed_call!(
            crate::interface::FAMILY,
            0x0071_3e20,
            crate::interface::menu_navigation::interfacemanager_invoke_tile_image_node(
                e,
                crate::word_as(manager)
            )
        );
        e.mem.set_u32(line_word, inner_line);
    }
    if typed_call!(
        crate::interface::FAMILY,
        0x0070_6d70,
        crate::interface::interface_cpp_p2::interface_get_first_chance_texture_release(e)
    ) != 0
    {
        let inner_line = e.mem.u32(line_word);
        e.mem.set_u32(line_word, 0xd);
        typed_call!(crate::interface::FAMILY, 0x0070_6db0, crate::interface::interface_cpp_p2::fn_00706db0(e, crate::word_as(0u32)); words 0u32);
        typed_call!(
            crate::render::FAMILY,
            0x00a6_1cd0,
            crate::render::texture_palette::purge_unused_textures(e)
        );
        e.mem.set_u32(line_word, inner_line);
    }
    leave_critical_section(e, TILE_CRITICAL_SECTION);
    e.mem.set_u32(line_word, saved_line);
}

// Typed from 00a04510
pub fn wake_tiles(e: &mut Engine) {
    let used = e
        .global::<i32>(TILES_UPDATED_THIS_FRAME)
        .wrapping_add(i32::from_ne_bytes(
            e.mem.u32(DIRTY_TILES_LIST + 8).to_ne_bytes(),
        ));
    if used > 10 {
        return;
    }
    let mut budget = 11 - used;
    let mut node = e.mem.u32(HIBERNATING_TILES_LIST);
    while node != 0 && budget != 0 {
        let tile: Ptr<Tile> = Ptr::new(e.mem.u32(node + 8));
        if !tile.is_null() {
            let flags = e.get(tile, Tile::uiFlags) & !FLAG_HIBERNATED;
            e.set(tile, Tile::uiFlags, flags | FLAG_PROMOTED);
            typed_call!(FAMILY, 0x00a0_7690, add_dirty_tile(e, tile));
        }
        node = e.with_stack(4, |e, iterator| {
            e.mem.set_u32(iterator.addr(), node);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0049_f590,
                crate::cell_refs::methods::bgsautowater_update_step_2(
                    e,
                    crate::word_as(HIBERNATING_TILES_LIST),
                    crate::word_as(iterator)
                )
            );
            e.mem.u32(iterator.addr())
        });
        budget -= 1;
    }
}

// Typed from 00a04620
pub fn update_children(e: &mut Engine, _this: Ptr<Tile>, _unused_1: u32) {
    typed_call!(FAMILY, 0x00a0_4200, update_all(e, false));
}

// Typed from 00a04640
pub fn update_tile(e: &mut Engine, this: Ptr<Tile>, flag: bool) -> bool {
    enter_critical_section(e, TILE_CRITICAL_SECTION);
    let mut result = false;
    if e.get(this, Tile::uiFlags) & UPDATE_MASK != 0 {
        let line_word = e.tls() + TLS_CURRENT_LINE;
        let saved_line = e.mem.u32(line_word);
        e.mem.set_u32(line_word, 0xd);
        update_tile_create(e, this, flag, &mut result);
        update_tile_visibility(e, this, flag, &mut result);
        update_tile_release_texture(e, this);
        let kind = tile_type(e, this);
        let is_image = kind == TYPE_IMAGE || kind == TYPE_HOT_RECT;

        e.with_stack(0x10, |e, rect| {
            let unknown = e.global::<f32>(MINUS_ONE);
            for index in 0..4 {
                e.mem.set_f32(rect.addr() + index * 4, unknown);
            }
            update_tile_texture(e, this, flag, is_image, rect, &mut result);
            update_tile_geometry(e, this, flag, is_image, rect, &mut result);
        });
        update_tile_nif(e, this, flag, &mut result);
        update_tile_position(e, this, flag, &mut result);
        clear_update_bit(e, this, flag, UPDATE_LOCUS);
        update_tile_scissor_window(e, this, flag, &mut result);
        update_tile_scissor(e, this, flag, &mut result);
        update_tile_color(e, this, flag);
        e.mem.set_u32(line_word, saved_line);
    }
    if flag && e.get(this, Tile::uiFlags) & UPDATE_MASK != 0 {
        typed_call!(FAMILY, 0x00a0_77c0, hibernate(e, this));
    } else {
        let count = e.global::<u32>(TILES_UPDATED_THIS_FRAME);
        e.set_global(TILES_UPDATED_THIS_FRAME, count.wrapping_add(1));
    }
    leave_critical_section(e, TILE_CRITICAL_SECTION);
    result
}

// Typed from 00a06dd0
pub fn get_texture_atlas_info(
    e: &mut Engine,
    atlas: Ptr,
    subtexture: Ptr,
    out_texture: Ptr,
    out_rect: Ptr,
) {
    e.with_stack(NAME_BUFFER_SIZE, |e, path| {
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_65a6,
            crate::crt::string_b::strcpy_s(
                e,
                crate::word_as(path),
                crate::word_as(NAME_BUFFER_SIZE),
                crate::word_as(TEXTURE_DIRECTORY)
            )
        );
        if atlas.is_null() || subtexture.is_null() || (out_texture.is_null() && out_rect.is_null())
        {
            return;
        }
        let last_slash = (engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_6e30,
            crate::crt::unplaced_b_g5::strrchr(
                e,
                crate::word_as(subtexture),
                crate::word_as(0x5cu32)
            )
        ))
        .addr();
        let mut found_subtexture = false;
        let mut found_atlas = false;
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_6bd2,
            crate::crt::string::strcat_s(
                e,
                crate::word_as(path),
                crate::word_as(NAME_BUFFER_SIZE),
                crate::word_as(atlas)
            )
        );
        let subtexture = if last_slash != 0 {
            last_slash + 1
        } else {
            subtexture.addr()
        };
        let mut node = TEXTURE_ENTRY_LIST;
        while node != 0 && e.mem.u32(node) != 0 {
            let entry = e.mem.u32(node);
            let entry_atlas = e.mem.u32(entry);
            if typed_call!(
                crate::crt::FAMILY,
                0x00ec_6da0,
                crate::crt::string::strcmp(e, crate::word_as(entry_atlas), crate::word_as(atlas))
            ) == 0
            {
                found_atlas = true;
            }
            let entry_subtexture = e.mem.u32(entry + 8);
            if typed_call!(
                crate::crt::FAMILY,
                0x00ec_6da0,
                crate::crt::string::strcmp(
                    e,
                    crate::word_as(entry_subtexture),
                    crate::word_as(subtexture)
                )
            ) == 0
            {
                copy_atlas_entry(e, entry, out_texture, out_rect);
                found_subtexture = true;
            }
            node = e.mem.u32(node + 4);
        }
        if found_subtexture || found_atlas {
            return;
        }
        let file = typed_call!(
            crate::archives::FAMILY,
            0x00af_df00,
            crate::archives::finder::get_file(e, crate::word_as(path), 0, 0x4000)
        );
        if file != 0 && e.vcall(file, 0x20, &args![0u32, 0u32]).u8() != 0 {
            e.with_stack(0x404, |e, line| {
                while e.vcall(file, 0x34, &args![line, 0x400u32, 10u32]).u32() != 0 {
                    read_atlas_line(e, atlas, subtexture, out_texture, out_rect, line);
                }
            });
        }
        if file != 0 {
            e.vcall(file, 0, &args![1u32]);
        }
    });
}

// Typed from 00a074d0
pub fn set_needs_update(e: &mut Engine, this: Ptr<Tile>, bits: u32) {
    if bits > UPDATE_MASK {
        return;
    }
    let old = e.get(this, Tile::uiFlags);
    let new = (old & !UPDATE_MASK) | bits;
    e.set(this, Tile::uiFlags, new);
    if new != old {
        typed_call!(FAMILY, 0x00a0_7690, add_dirty_tile(e, this));
    }
}

// Typed from 00a07530
pub fn add_needs_update(e: &mut Engine, this: Ptr<Tile>, bits: u32) {
    if bits > UPDATE_MASK {
        return;
    }
    let old = e.get(this, Tile::uiFlags);
    let new = old | bits;
    e.set(this, Tile::uiFlags, new);
    if new != old {
        typed_call!(FAMILY, 0x00a0_7690, add_dirty_tile(e, this));
    }
}

// Typed from 00a07580
pub fn get_next_dirty_tile(e: &mut Engine, remove: bool) -> Ptr<Tile> {
    typed_call!(FAMILY, 0x00a0_44f0, super::tile::lock(e));
    let tile: Ptr<Tile> = if e.mem.u32(DIRTY_TILES_LIST + 8) == 0 {
        Ptr::NULL
    } else if remove {
        let tile: Ptr<Tile> = Ptr::new(typed_call!(
            FAMILY,
            0x007b_5390,
            super::unplaced_a_011::list_pop_head(e, Ptr::new(DIRTY_TILES_LIST))
        ));
        if !tile.is_null() {
            let flags = e.get(tile, Tile::uiFlags);
            e.set(tile, Tile::uiFlags, flags & !FLAG_DIRTY);
        }
        tile
    } else {
        let head = e.mem.u32(DIRTY_TILES_LIST);
        Ptr::new(e.mem.u32(head + 8))
    };
    typed_call!(FAMILY, 0x00a0_4500, super::tile::unlock(e));
    tile
}

// Typed from 00a07690
pub fn add_dirty_tile(e: &mut Engine, tile: Ptr<Tile>) {
    if tile.is_null() {
        return;
    }
    typed_call!(FAMILY, 0x00a0_44f0, super::tile::lock(e));
    if e.get(tile, Tile::uiFlags) & FLAG_DIRTY == 0 {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), tile.addr());
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x004e_d8c0,
                crate::scene::unplaced_a_004::list_push_item(
                    e,
                    crate::word_as(DIRTY_TILES_LIST),
                    crate::word_as(slot)
                )
            );
        });
        let flags = e.get(tile, Tile::uiFlags);
        e.set(tile, Tile::uiFlags, flags | FLAG_DIRTY);
    }
    if e.get(tile, Tile::uiFlags) & FLAG_HIBERNATED != 0 {
        remove_from_list(e, HIBERNATING_TILES_LIST, tile);
        let flags = e.get(tile, Tile::uiFlags);
        e.set(tile, Tile::uiFlags, flags & !FLAG_HIBERNATED);
    }
    typed_call!(FAMILY, 0x00a0_4500, super::tile::unlock(e));
}

// Typed from 00a077c0
pub fn hibernate(e: &mut Engine, tile: Ptr<Tile>) {
    if tile.is_null() || e.get(tile, Tile::uiFlags) & FLAG_HIBERNATED != 0 {
        return;
    }
    if e.mem.u32(HIBERNATING_TILES_LIST + 8) != 0 {
        let tail = e.mem.u32(HIBERNATING_TILES_LIST + 4);
        if tile.addr() == e.mem.u32(tail + 8) {
            return;
        }
    }
    let count = e.global::<u32>(HIBERNATING_TILE_COUNT);
    e.set_global(HIBERNATING_TILE_COUNT, count.wrapping_add(1));
    let node = typed_call!(
        crate::draw_f::FAMILY,
        0x0043_a010,
        crate::draw_f::helpers::allocate_node(e, crate::word_as(HIBERNATING_TILES_LIST + 8))
    )
    .addr();
    e.mem.set_u32(node + 8, tile.addr());
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_9a70,
        crate::cell_refs::cell_queries::fn_00559a70(
            e,
            crate::word_as(HIBERNATING_TILES_LIST),
            crate::word_as(node)
        )
    );
    let flags = e.get(tile, Tile::uiFlags) | FLAG_HIBERNATED;
    e.set(tile, Tile::uiFlags, flags & !FLAG_PROMOTED);
}

// Typed from 00a078e0
pub fn check_hibernating_tiles(e: &mut Engine) {
    let mut node = e.mem.u32(HIBERNATING_TILES_LIST);
    while node != 0 {
        let tile: Ptr<Tile> = Ptr::new(e.mem.u32(node + 8));
        if typed_call!(FAMILY, 0x00a0_40a0, is_visible(e, tile)) {
            let flags = e.get(tile, Tile::uiFlags) & !FLAG_HIBERNATED;
            e.set(tile, Tile::uiFlags, flags & !FLAG_PROMOTED);
            typed_call!(FAMILY, 0x00a0_7690, add_dirty_tile(e, tile));
            node = e.with_stack(4, |e, iterator| {
                e.mem.set_u32(iterator.addr(), node);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0049_f590,
                    crate::cell_refs::methods::bgsautowater_update_step_2(
                        e,
                        crate::word_as(HIBERNATING_TILES_LIST),
                        crate::word_as(iterator)
                    )
                );
                e.mem.u32(iterator.addr())
            });
        } else {
            node = e.mem.u32(node);
        }
    }
}

// Typed from 00a079d0
pub fn update_clipwindows(e: &mut Engine, this: Ptr<Tile>) {
    let mut node = e.get(this.at(Tile::xChildren), NiTPointerList::m_pkHead);
    while node != 0 {
        let child: Ptr<Tile> = Ptr::new(e.mem.u32(node + 8));
        node = e.mem.u32(node);
        if typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1230,
            crate::dispatch::tile::is_true(
                e,
                crate::word_as(child),
                crate::word_as(TRAIT_CLIP_WINDOW)
            )
        ) {
            typed_call!(
                FAMILY,
                0x00a0_7530,
                add_needs_update(e, child, UPDATE_SCISSOR_WINDOW)
            );
        } else {
            typed_call!(FAMILY, 0x00a0_79d0, update_clipwindows(e, child));
        }
    }
}

// Typed from 00a07a40
pub fn re_clip_children(
    e: &mut Engine,
    this: Ptr<Tile>,
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
) {
    let mut node = e.get(this.at(Tile::xChildren), NiTPointerList::m_pkHead);
    while node != 0 {
        let child: Ptr<Tile> = Ptr::new(e.mem.u32(node + 8));
        node = e.mem.u32(node);
        if typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1230,
            crate::dispatch::tile::is_true(e, crate::word_as(child), crate::word_as(TRAIT_CLIPS))
        ) && !e.get(child, Tile::spModel).is_null()
        {
            let model = e.get(child, Tile::spModel).addr();
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_fc80,
                crate::cell_refs::biped_anim::fn_004afc80(e, crate::word_as(model + 0x9c))
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_fe50,
                crate::cell_refs::reference_streams::bipedanim_update_ni_pointer_differs(
                    e,
                    crate::word_as(model + 0x9c)
                )
            );
            let mut index = 0u32;
            loop {
                let model = e.get(child, Tile::spModel).addr();
                if index >= u32::from(e.mem.u16(model + 0xa8)) {
                    break;
                }
                let model = e.get(child, Tile::spModel).addr();
                let object = e.mem.u32(e.mem.u32(model + 0xa0) + index * 4);
                let property = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x00a5_9d30,
                    crate::cell_refs::scenegraph::get_property(
                        e,
                        crate::word_as(object),
                        crate::word_as(3u32)
                    )
                );
                if property != 0 {
                    let mut width = typed_call!(
                        crate::interface::FAMILY,
                        0x0070_6e40,
                        crate::interface::interface_cpp_p2::interface_get_real_screen_width(e)
                    );
                    let mut height = typed_call!(
                        crate::interface::FAMILY,
                        0x0070_6e10,
                        crate::interface::interface_cpp_p2::interface_get_real_screen_height(e)
                    );
                    if typed_call!(FAMILY, 0x00a0_3c60, get_rendered_menu(e, this)) != 0 {
                        width = typed_call!(
                            crate::interface::FAMILY,
                            0x0070_6e80,
                            crate::interface::interface_cpp_p2::fn_00706e80(e)
                        );
                        height = typed_call!(
                            crate::interface::FAMILY,
                            0x0070_6e90,
                            crate::interface::interface_cpp_p2::fn_00706e90(e)
                        );
                    }
                    let left_limited = if 0.0 < left { left } else { 0.0 };
                    let x0 = float_to_int(e, left_limited);
                    let top_limited = if 0.0 < top { top } else { 0.0 };
                    let y0 = float_to_int(e, top_limited);
                    let right_limited = if right < width { right } else { width };
                    let x1 = float_to_int(e, right_limited);
                    let bottom_limited = if bottom < height { bottom } else { height };
                    let y1 = float_to_int(e, bottom_limited);
                    e.mem.set_i32(property + 0x9c, x0);
                    e.mem.set_i32(property + 0xa0, y0);
                    e.mem.set_i32(property + 0xa4, x1);
                    e.mem.set_i32(property + 0xa8, y1);
                    typed_call!(crate::dispatch::FAMILY, 0x00bb_79d0, crate::dispatch::fields::set_tree_flag(e, crate::word_as(property), crate::word_as(1u32)); words property, 1u32);
                }
                index += 1;
            }
        }
        typed_call!(
            FAMILY,
            0x00a0_7a40,
            re_clip_children(e, child, left, top, right, bottom)
        );
    }
}

// Typed from 00a07c60
pub fn add_fade_control(
    e: &mut Engine,
    this: Ptr<Tile>,
    trait_id: i32,
    from: f32,
    to: f32,
    seconds: f32,
    fade_type: i32,
) {
    if from == to || not_greater(f64::from(seconds), e.global::<f64>(ZERO)) {
        return;
    }
    typed_call!(FAMILY, 0x00a0_7dc0, remove_fade_control(e, this, trait_id));
    let control: Ptr<FadeControl> = allocate(e, 0x1c).cast();
    e.set(control, FadeControl::pParent, this);
    e.set(control, FadeControl::iTrait, trait_id);
    e.set(control, FadeControl::fStartValue, from);
    e.set(control, FadeControl::fEndValue, to);
    let millis = crate::native::to_float(x87_mul(f64::from(seconds), e.global::<f64>(THOUSAND)));
    e.set(control, FadeControl::fDurationMillis, millis);
    let now = tick_count(e);
    e.set(control, FadeControl::uiStartTime, now);
    e.set(control, FadeControl::eFadeType, fade_type);
    if fade_type == FADE_BLINK_FAST_FADE {
        let flashes = crate::native::to_float(x87_div(f64::from(seconds), e.global::<f64>(HALF)));
        let flash_count = typed_call!(
            FAMILY,
            0x00a0_0940,
            add_user_trait(e, Ptr::new(FLASH_COUNT_NAME), -1)
        );
        typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(this), flash_count, 0.0f32, 1u8); words this, flash_count, 0.0f32, 1u32);
        let total = crate::native::to_float(x87_sub(f64::from(flashes), e.global::<f64>(TWO)));
        let total_count = typed_call!(
            FAMILY,
            0x00a0_0940,
            add_user_trait(e, Ptr::new(TOTAL_FLASH_COUNT_NAME), -1)
        );
        typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(this), crate::word_as(total_count), crate::word_as(total), crate::word_as(1u32)); words this, total_count, total, 1u32);
        let millis = crate::native::to_float(x87_mul(
            x87_div(f64::from(seconds), f64::from(flashes)),
            e.global::<f64>(THOUSAND),
        ));
        e.set(control, FadeControl::fDurationMillis, millis);
    }
    if fade_type == FADE_BLINK_THRICE {
        let flash_count = typed_call!(
            FAMILY,
            0x00a0_0940,
            add_user_trait(e, Ptr::new(FLASH_COUNT_NAME), -1)
        );
        typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(this), flash_count, 0.0f32, 1u8); words this, flash_count, 0.0f32, 1u32);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), control.addr());
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_c7c0,
            crate::dispatch::menu_arrays::prepend_item(
                e,
                crate::word_as(FADE_CONTROLS_LIST),
                crate::word_as(slot)
            )
        );
    });
}

// Typed from 00a07dc0
pub fn remove_fade_control(e: &mut Engine, this: Ptr<Tile>, trait_id: i32) {
    e.with_stack(8, |e, matches| {
        let mut node = FADE_CONTROLS_LIST;
        while node != 0 && e.mem.u32(node) != 0 {
            let control: Ptr<FadeControl> = Ptr::new(e.mem.u32(node));
            let control_trait = e.get(control, FadeControl::iTrait);
            if (control_trait == trait_id || trait_id == TRAIT_NONE)
                && e.get(control, FadeControl::pParent) == this
            {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_c7c0,
                    crate::dispatch::menu_arrays::prepend_item(
                        e,
                        crate::word_as(matches),
                        crate::word_as(node)
                    )
                );
            }
            node = e.mem.u32(node + 4);
        }
        remove_listed_fade_controls(e, matches);
    });
}

// Typed from 00a07ed0
pub fn has_fade_control(e: &mut Engine, this: Ptr<Tile>, trait_id: i32) -> bool {
    find_fade_control(e, this, trait_id).is_some()
}

// Typed from 00a07f30
pub fn get_fade_end_for(e: &mut Engine, this: Ptr<Tile>, trait_id: i32) -> f32 {
    let mut end: i32 = -1;
    for control in fade_controls(e) {
        if e.get(control, FadeControl::iTrait) == trait_id
            && e.get(control, FadeControl::pParent) == this
        {
            let to = e.get(control, FadeControl::fEndValue);
            end = float_to_int(e, to);
        }
    }
    if f64::from(end) == e.global::<f64>(MINUS_ONE_DOUBLE) {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(this), crate::word_as(trait_id))
        )
    } else {
        crate::native::to_float(f64::from(end))
    }
}

// Typed from 00a07fc0
pub fn get_fade_finished(e: &mut Engine, this: Ptr<Tile>, trait_id: i32) -> bool {
    let Some(control) = find_fade_control(e, this, trait_id) else {
        return true;
    };
    if e.get(control, FadeControl::eFadeType) == FADE_NONLINEAR_LONG_DARK_REPEATING {
        return false;
    }
    let now = tick_count(e);
    let elapsed = now.wrapping_sub(e.get(control, FadeControl::uiStartTime));
    let duration = e.get(control, FadeControl::fDurationMillis);
    let ratio = x87_div(f64::from(elapsed), f64::from(duration));
    ratio >= e.global::<f64>(ONE_DOUBLE)
}

// Typed from 00a08070
pub fn get_fade_type(e: &mut Engine, this: Ptr<Tile>, trait_id: i32) -> i32 {
    match find_fade_control(e, this, trait_id) {
        Some(control) => e.get(control, FadeControl::eFadeType),
        None => 0,
    }
}

// Typed from 00a080d0
pub fn update_fade_controls(e: &mut Engine) {
    if e.mem.u32(FADE_CONTROLS_LIST + 4) == 0 && e.mem.u32(FADE_CONTROLS_LIST) == 0 {
        return;
    }
    e.with_stack(8, |e, finished| {
        let mut node = FADE_CONTROLS_LIST;
        while node != 0 && e.mem.u32(node) != 0 {
            let control: Ptr<FadeControl> = Ptr::new(e.mem.u32(node));
            update_fade_control(e, node, control, finished);
            node = e.mem.u32(node + 4);
        }
        remove_listed_fade_controls(e, finished);
    });
}

// Typed from 00a08720
pub fn fade_in_3d(e: &mut Engine, _this: Ptr<Tile>, node: Ptr, alpha: f32) {
    if node.is_null() {
        return;
    }
    let as_node = e.vcall(node.addr(), 0xc, &[]).u32();
    let mut index = 0;
    while as_node != 0 && index < u32::from(e.mem.u16(as_node + 0xa6)) {
        let child = e.mem.u32(e.mem.u32(as_node + 0xa0) + index * 4);
        typed_call!(
            FAMILY,
            0x00a0_8720,
            fade_in_3d(e, _this, Ptr::new(child), alpha)
        );
        index += 1;
    }
    if e.vcall(node.addr(), 0x18, &[]).u32() != 0 {
        let property = typed_call!(
            crate::cell_refs::FAMILY,
            0x00a5_9d30,
            crate::cell_refs::scenegraph::get_property(e, node.addr(), crate::word_as(3u32))
        );
        if property != 0 {
            e.mem.set_f32(property + 0x78, alpha);
        }
    }
}

// Typed from 00a087d0
pub fn set_parent(e: &mut Engine, this: Ptr<Tile>, parent: Ptr<Tile>, after: Ptr<Tile>) {
    let old_parent = e.get(this, Tile::pParent);
    if !old_parent.is_null() && e.get(old_parent, Tile::uiFlags) & FLAG_RELEASED == 0 {
        let count = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(
                e,
                crate::word_as(old_parent),
                crate::word_as(TRAIT_CHILD_COUNT)
            )
        );
        let count = crate::native::to_float(x87_sub(f64::from(count), e.global::<f64>(ONE_DOUBLE)));
        typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(old_parent), crate::word_as(TRAIT_CHILD_COUNT), crate::word_as(count), crate::word_as(1u32)); words old_parent, TRAIT_CHILD_COUNT, count, 1u32);
        remove_from_list(e, old_parent.addr() + 4, this);
    }
    e.set(this, Tile::pParent, parent);
    if parent.is_null() {
        return;
    }
    let count = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(
            e,
            crate::word_as(parent),
            crate::word_as(TRAIT_CHILD_COUNT)
        )
    );
    let count = crate::native::to_float(x87_add(f64::from(count), e.global::<f64>(ONE_DOUBLE)));
    typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(parent), crate::word_as(TRAIT_CHILD_COUNT), crate::word_as(count), crate::word_as(1u32)); words parent, TRAIT_CHILD_COUNT, count, 1u32);
    let children = parent.addr() + 4;
    let mut placed = false;
    if !after.is_null() {
        let mut node = e.mem.u32(children);
        while node != 0 {
            let behind = node;
            let element = e.mem.u32(node + 8);
            node = e.mem.u32(node);
            if element == after.addr() {
                remove_from_list(e, children, this);
                e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), this.addr());
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_ca70,
                        crate::dispatch::tile_graph::insert_after(
                            e,
                            crate::word_as(children),
                            crate::word_as(behind),
                            crate::word_as(slot)
                        )
                    );
                });
                placed = true;
                break;
            }
        }
    }
    if !placed {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), this.addr());
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_c9f0,
                crate::dispatch::tile_graph::prepend(
                    e,
                    crate::word_as(children),
                    crate::word_as(slot)
                )
            );
        });
    }
}

// Typed from 00a089c0
pub fn get_parent_model(e: &mut Engine, this: Ptr<Tile>) -> Ptr {
    let mut tile = this;
    while !tile.is_null() && e.get(tile, Tile::spModel).is_null() {
        tile = e.get(tile, Tile::pParent);
    }
    if tile.is_null() || e.get(tile, Tile::spModel).is_null() {
        Ptr::NULL
    } else {
        e.get(tile, Tile::spModel)
    }
}

// Typed from 00a08a20
pub fn delete_model(e: &mut Engine, this: Ptr<Tile>) {
    let model = e.get(this, Tile::spModel);
    if model.is_null() {
        return;
    }
    typed_call!(FAMILY, 0x00a0_1750, sever_extra_data(e, this));
    let parent_node = e.mem.u32(model.addr() + 0x18);
    if parent_node != 0 {
        e.vcall(parent_node, 0xe8, &args![model]);
    }

    e.call(INTERLOCKED_INCREMENT, &args![model.addr() + 4]);
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), model.addr());
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(this.addr() + 0x2c),
                Ptr::new(0)
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(e, crate::word_as(local), Ptr::new(0))
        );
        let held = e.mem.u32(local.addr());
        if held != 0 {
            release_reference(e, held);
        }
    });
}

// Typed from 00a08fb0
pub fn find_id(e: &mut Engine, tile: Ptr<Tile>, id: i32) -> Ptr<Tile> {
    if !tile.is_null() {
        let tile_id = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(TRAIT_ID))
        );
        if f64::from(id) == f64::from(tile_id) {
            return tile;
        }
    }
    let mut node = e.mem.u32(tile.addr() + 4);
    while node != 0 {
        let child: Ptr<Tile> = Ptr::new(e.mem.u32(node + 8));
        node = e.mem.u32(node);
        let found = typed_call!(FAMILY, 0x00a0_8fb0, find_id(e, child, id));
        if !found.is_null() {
            return found;
        }
    }
    Ptr::NULL
}

// Typed from 00a09030
pub fn get_menu_by_class(e: &mut Engine, class: i32) -> u32 {
    if !(MENU_CLASS_FIRST..=MENU_CLASS_LAST).contains(&class) {
        return 0;
    }
    let index = u32::from_ne_bytes((class - MENU_CLASS_FIRST).to_ne_bytes());
    if u32::from(e.global::<u16>(MENU_CLASS_COUNT)) <= index {
        return 0;
    }
    let table = e.global::<u32>(MENU_CLASS_TABLE);
    e.mem.u32(table + index * 4)
}

// Typed from 00a09080
pub fn value_add_action(e: &mut Engine, this: Ptr<TileValue>, action: i32, amount: f32) {
    let node: Ptr<ValueAction> = allocate(e, 0x10).cast();
    e.mem.set_u32(node.addr(), VTABLE_FLOAT_ACTION);
    e.set(node, ValueAction::eActionType, action);
    e.set(node, ValueAction::pnext, Ptr::NULL);
    e.set(node, ValueAction::fValue, amount);
    append_action(e, this, node.addr());
}

// Typed from 00a09130
pub fn add_reference_action(
    e: &mut Engine,
    this: Ptr<TileValue>,
    action: i32,
    tile: Ptr<Tile>,
    trait_id: i32,
) {
    let node: Ptr<ValueAction> = allocate(e, 0x10).cast();
    e.mem.set_u32(node.addr(), VTABLE_REF_VALUE_ACTION);
    e.set(node, ValueAction::eActionType, action);
    e.set(node, ValueAction::pnext, Ptr::NULL);
    let referenced = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1000,
        crate::dispatch::tile::get_or_create_value(
            e,
            crate::word_as(tile),
            crate::word_as(trait_id)
        )
    )
    .cast::<()>();
    e.mem.set_u32(node.addr() + 0xc, referenced.addr());
    append_action(e, this, node.addr());
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_a130,
        crate::dispatch::tile::add_reaction(e, crate::word_as(referenced), crate::word_as(this))
    );
}

// Typed from 00a0a0b0
pub fn get_underscore_value(e: &mut Engine, this: Ptr<Tile>, name_id: i32, number: i32) -> Ptr {
    let name = typed_call!(FAMILY, 0x00a0_1a70, name_for_trait(e, name_id));
    e.with_stack(NAME_BUFFER_SIZE, |e, buffer| {
        typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![buffer, NAME_BUFFER_SIZE, UNDERSCORE_NAME_FORMAT, name, number]); words buffer, NAME_BUFFER_SIZE, UNDERSCORE_NAME_FORMAT, name, number);
        let trait_id = typed_call!(crate::dispatch::FAMILY, 0x00a0_1860, crate::dispatch::text_traits::lookup(e, crate::word_as(buffer)));
        typed_call!(crate::dispatch::FAMILY, 0x00a0_0f30, crate::dispatch::tile::get_value(e, crate::word_as(this), crate::word_as(trait_id))).cast::<()>()
    })
}

// Typed from 00a0a410
pub fn template_add_pair(
    e: &mut Engine,
    this: Ptr<TileTemplate>,
    command: i32,
    text: Ptr,
    line: i32,
    flag: bool,
) {
    let mut value: f32 = e.global(NO_VALUE_FLOAT);
    if !flag {
        value = crate::native::to_float(f64::from(typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(text))
        )));
    }
    let no_value = e.global::<f64>(NO_TRAIT_VALUE);
    let first = e.mem.i8(text.addr());
    if f64::from(value) == no_value
        && (first == i8::from_ne_bytes(b'_'.to_ne_bytes())
            || (first == i8::from_ne_bytes(b'&'.to_ne_bytes())
                && e.mem.i8(text.addr() + 1) == i8::from_ne_bytes(b'_'.to_ne_bytes())))
    {
        value = crate::native::to_float(f64::from(typed_call!(
            FAMILY,
            0x00a0_0940,
            add_user_trait(e, text, -1)
        )));
    }
    let trait_id = float_to_int(e, value);
    let item = typed_call!(
        FAMILY,
        0x00a0_b950,
        make_item(e, command, value, text, trait_id, line)
    );
    let length = typed_call!(
        crate::crt::FAMILY,
        0x00ec_6130,
        crate::crt::string::strlen(e, crate::word_as(text))
    );
    let mut numeric = true;
    for index in 0..length {
        let c = e.mem.i8(text.addr() + index);
        if !(i8::from_ne_bytes(b'0'.to_ne_bytes())..=i8::from_ne_bytes(b'9'.to_ne_bytes()))
            .contains(&c)
            && c != i8::from_ne_bytes(b'-'.to_ne_bytes())
            && c != i8::from_ne_bytes(b'.'.to_ne_bytes())
        {
            numeric = false;
            break;
        }
    }
    if numeric {
        if f64::from(value) == no_value {
            scan_float(e, text, &mut value);
        }
        if f64::from(value) == e.global::<f64>(ZERO) {
            scan_float(e, text, &mut value);
        }
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(item.addr() + 8),
                crate::word_as(EMPTY_NAME),
                0
            )
        );
        e.set(item, TileTemplateItem::fVal, value);
        let number = float_to_int(e, value);
        e.set(
            item,
            TileTemplateItem::u,
            u32::from_ne_bytes(number.to_ne_bytes()),
        );
    }

    let mut node = e.get(this.at(TileTemplate::xList), NiTPointerList::m_pkTail);
    let mut previous = [0u32; 3];
    for slot in previous.iter_mut() {
        if node != 0 {
            *slot = e.mem.u32(node + 8);
            node = e.mem.u32(node + 4);
        }
    }
    let [last, second, third] = previous;
    let storage = e.get(this, TileTemplate::pParent);
    let marker = e.global::<f64>(TEMPLATE_MARKER_VALUE);
    let tile_type_first = e.global::<f64>(TILE_TYPE_FIRST_DOUBLE);
    let tile_type_last = e.global::<f64>(TILE_TYPE_LAST_DOUBLE);
    let command_of = |e: &Engine, item: u32| e.mem.i32(item);
    let number_of = |e: &Engine, item: u32| e.mem.f32(item + 4);
    let item_number = number_of(e, item.addr());
    let item_trait = e.mem.i32(item.addr() + 0x10);
    if command == TAG_NAME
        && last != 0
        && command_of(e, last) == 0
        && f64::from(number_of(e, last)) == marker
    {
        if e.get(storage, BuildStorage::pCurrentTemplate).is_null() {
            let found: Ptr<TileTemplate> = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_af10,
                crate::dispatch::templates::find_template(
                    e,
                    crate::word_as(storage),
                    crate::word_as(text)
                )
            )
            .cast();
            e.set(storage, BuildStorage::pCurrentTemplate, found);
            if found.is_null() {
                let made: Ptr<TileTemplate> = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_ae70,
                    crate::dispatch::templates::add_template(
                        e,
                        crate::word_as(storage),
                        crate::word_as(text)
                    )
                )
                .cast();
                e.set(storage, BuildStorage::pCurrentTemplate, made);
            }
        } else {
            e.call(PRINT_ERROR, &args![MSG_NESTED_TEMPLATES]);
        }
        template_drop_last_item(e, this);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_b8d0,
            crate::dispatch::templates::recycle_item(e, crate::word_as(item))
        );
    } else if command == 1
        && f64::from(value) == marker
        && !e.get(storage, BuildStorage::pCurrentTemplate).is_null()
    {
        e.set(storage, BuildStorage::pCurrentTemplate, Ptr::NULL);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_b8d0,
            crate::dispatch::templates::recycle_item(e, crate::word_as(item))
        );
    } else if command == TAG_NAME
        && last != 0
        && command_of(e, last) == 0
        && f64::from(number_of(e, last)) >= tile_type_first
        && f64::from(number_of(e, last)) <= tile_type_last
    {
        e.mem.set_i32(last, TI_TILE_START);
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(last + 8),
                crate::word_as(text),
                0
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_b8d0,
            crate::dispatch::templates::recycle_item(e, crate::word_as(item))
        );
    } else if command == TAG_NAME {
        e.set(item, TileTemplateItem::iCmd, TI_SIMPLE_TRAIT);
        e.set(
            item,
            TileTemplateItem::u,
            u32::from_ne_bytes(TAG_NAME.to_ne_bytes()),
        );
        template_push_item(e, this, item);
    } else if command == 1
        && last != 0
        && command_of(e, last) == TAG_VALUE
        && second != 0
        && (command_of(e, second) == TI_TRAIT_START || command_of(e, second) == TI_ACTION_START)
        && number_of(e, second) == value
    {
        let number = f64::from(item_number);
        let kind = if (number >= e.global::<f64>(TRAIT_ID_FIRST_DOUBLE)
            && number <= e.global::<f64>(TRAIT_ID_LAST_DOUBLE))
            || item_trait >= FIRST_USER_TEXT_ID
        {
            TI_SIMPLE_TRAIT
        } else if number >= e.global::<f64>(ACTION_ID_FIRST_DOUBLE)
            && number <= e.global::<f64>(ACTION_ID_LAST_DOUBLE)
        {
            TI_SIMPLE_ACTION
        } else {
            TI_BAD
        };
        e.mem.set_i32(second, kind);
        if kind == TI_BAD {
            e.call(PRINT_ERROR, &args![MSG_BAD_TRAIT_OR_ACTION]);
        }
        let second_number = float_to_int(e, number_of(e, second));
        e.mem.set_i32(second + 0x10, second_number);
        let value_number = number_of(e, last);
        e.mem.set_f32(second + 4, value_number);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0043_8470,
            crate::extra_data::object_templates::bs_string_t_set(
                e,
                crate::word_as(second + 8),
                crate::word_as(last + 8)
            )
        );
        template_drop_last_item(e, this);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_b8d0,
            crate::dispatch::templates::recycle_item(e, crate::word_as(item))
        );
    } else if command == 1
        && last != 0
        && command_of(e, last) == TAG_TRAIT
        && second != 0
        && command_of(e, second) == TAG_SRC
        && third != 0
        && command_of(e, third) == TI_ACTION_START
        && number_of(e, third) == value
    {
        e.mem.set_i32(third, TI_TRAIT_LINK);
        let third_number = float_to_int(e, number_of(e, third));
        e.mem.set_i32(third + 0x10, third_number);
        let link_number = number_of(e, last);
        e.mem.set_f32(third + 4, link_number);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0043_8470,
            crate::extra_data::object_templates::bs_string_t_set(
                e,
                crate::word_as(third + 8),
                crate::word_as(second + 8)
            )
        );
        template_drop_last_item(e, this);
        template_drop_last_item(e, this);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_b8d0,
            crate::dispatch::templates::recycle_item(e, crate::word_as(item))
        );
    } else {
        let kind = e.mem.i32(item.addr());
        if (TRAIT_ID_FIRST..=TRAIT_ID_LAST).contains(&item_trait)
            || item_trait >= FIRST_USER_TEXT_ID
        {
            if kind == 0 {
                e.mem.set_i32(item.addr(), TI_TRAIT_START);
            } else if kind == 1 {
                e.mem.set_i32(item.addr(), TI_TRAIT_END);
            }
        } else if (ACTION_ID_FIRST..=ACTION_ID_LAST).contains(&item_trait) {
            if kind == 0 {
                e.mem.set_i32(item.addr(), TI_ACTION_START);
            } else if kind == 1 && last != 0 {
                e.mem.set_i32(item.addr(), TI_ACTION_END);
            }
        } else if kind == 1
            && f64::from(item_number) >= tile_type_first
            && f64::from(item_number) <= tile_type_last
        {
            e.mem.set_i32(item.addr(), TI_TILE_END);
        }
        template_push_item(e, this, item);
    }
}

// Typed from 00a0abe0
pub fn extra_destructor(e: &mut Engine, this: Ptr<Extra>) {
    e.mem.set_u32(this.addr(), VTABLE_EXTRA);
    let tile = e.get(this, Extra::pTile);
    if !tile.is_null() {
        let node = e.get(this, Extra::pNode);
        let parent_node = Ptr::new(e.mem.u32(node.addr() + 0x18));
        let parent_tile = typed_call!(FAMILY, 0x00a0_1630, get_tile_from_node(e, parent_node));
        e.set(tile, Tile::pParent, parent_tile);
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(tile.addr() + 0x2c),
                Ptr::new(0)
            )
        );
    }
    e.set(this, Extra::pTile, Ptr::NULL);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b300,
        crate::nimain::extra_data::destruct(e, crate::word_as(this))
    );
}

// Typed from 00a0b020
pub fn force_texture_release(e: &mut Engine, this: Ptr<Tile>) {
    let model = e.get(this, Tile::spModel);
    if !model.is_null() {
        let shape = first_child(e, model);
        if tile_type(e, this) == TYPE_IMAGE && !shape.is_null() {
            let property = typed_call!(
                crate::cell_refs::FAMILY,
                0x00a5_9d30,
                crate::cell_refs::scenegraph::get_property(
                    e,
                    crate::word_as(shape),
                    crate::word_as(3u32)
                )
            );
            if property != 0 {
                engine_core::typed_call!(
                    crate::shader::FAMILY,
                    0x00bb_7a10,
                    crate::shader::tile_property::set_texture(e, crate::word_as(property), 0)
                );
                typed_call!(
                    FAMILY,
                    0x00a0_7530,
                    add_needs_update(e, this, UPDATE_TEXTURE)
                );
            }
        }
    }
    let mut node = e.get(this.at(Tile::xChildren), NiTPointerList::m_pkHead);
    while node != 0 {
        let child = Ptr::<Tile>::new(e.mem.u32(node + 8));
        node = e.mem.u32(node);
        if typed_call!(FAMILY, 0x00a0_3c90, get_menu(e, child)).is_null() {
            e.vcall(child.addr(), 0x1c, &[]);
        }
    }
}

// Typed from 00a0b110
pub fn play_tile_sound(e: &mut Engine, this: Ptr<Tile>, trait_id: i32) {
    let name = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11f0,
        crate::dispatch::tile::get_string(e, crate::word_as(this), crate::word_as(trait_id))
    )
    .cast::<()>();
    let menu = typed_call!(FAMILY, 0x00a0_3c90, get_menu(e, this));
    if !menu.is_null()
        && e.mem.u32(menu.addr() + 0x24) == 1
        && !name.is_null()
        && e.mem.i8(name.addr()) != 0
    {
        let audio = e.global::<u32>(AUDIO_MANAGER);
        e.with_stack(12, |e, found| {
            e.with_stack(12, |e, handle| {
                e.mem.set_u32(handle.addr(), u32::MAX);
                e.mem.set_u8(handle.addr() + 4, 0);
                e.mem.set_u32(handle.addr() + 8, 0);
                let source = typed_call!(
                    crate::audio::FAMILY,
                    0x00ad_7550,
                    crate::audio::bsaudio::bs_audio_get_sound_handle_by_name(
                        e,
                        crate::word_as(audio),
                        crate::word_as(found),
                        crate::word_as(name),
                        crate::word_as(TILE_SOUND_FLAGS)
                    )
                )
                .addr();
                let (id, flag, extra) = (
                    e.mem.u32(source),
                    e.mem.u8(source + 4),
                    e.mem.u32(source + 8),
                );
                e.mem.set_u32(handle.addr(), id);
                e.mem.set_u8(handle.addr() + 4, flag);
                e.mem.set_u32(handle.addr() + 8, extra);
                engine_core::typed_call!(
                    crate::bs_audio::FAMILY, 0x00ad_8830,
                    crate::bs_audio::handle::play(e,
                        crate::word_as(handle),
                        crate::word_as(0u32)
                    ); registers handle, 0u32
                );
            });
        });
    }
}

// Typed from 00a0b1f0
pub fn get_shader_property(e: &mut Engine, this: Ptr<Tile>) -> Ptr {
    let model = e.get(this, Tile::spModel);
    let shape = first_child(e, model);
    if shape.is_null() {
        Ptr::NULL
    } else {
        Ptr::new(typed_call!(
            crate::cell_refs::FAMILY,
            0x00a5_9d30,
            crate::cell_refs::scenegraph::get_property(
                e,
                crate::word_as(shape),
                crate::word_as(3u32)
            )
        ))
    }
}

// Typed from 00a0b280
pub fn set_alpha_and_color(e: &mut Engine, _this: Ptr<Tile>, model: Ptr, alpha: f32, color: Ptr) {
    if model.is_null() {
        return;
    }
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(model.addr() + 0xa6)) {
        let child = e.mem.u32(e.mem.u32(model.addr() + 0xa0) + index * 4);
        let geometry = if child != 0 {
            e.vcall(child, 0x18, &[]).u32()
        } else {
            0
        };
        if geometry != 0 {
            let property = typed_call!(
                crate::cell_refs::FAMILY,
                0x00a5_9d30,
                crate::cell_refs::scenegraph::get_property(
                    e,
                    crate::word_as(geometry),
                    crate::word_as(3u32)
                )
            );
            e.mem.set_f32(property + 0x78, alpha);
            for word in 0..4 {
                let value = e.mem.u32(color.addr() + word * 4);
                e.mem.set_u32(property + 0x68 + word * 4, value);
            }
        }
        index += 1;
    }
}

// Typed from 00a0b350
pub fn apply_system_color(e: &mut Engine, this: Ptr<Tile>, color: i32, inherited: f32) {
    typed_call!(FAMILY, 0x00a0_44f0, super::tile::lock(e));
    let own = system_color_or(e, this, inherited);
    if f64::from(color) == f64::from(own) {
        typed_call!(FAMILY, 0x00a0_7530, add_needs_update(e, this, UPDATE_COLOR));
    }
    let mut node = e.get(this.at(Tile::xChildren), NiTPointerList::m_pkHead);
    while node != 0 {
        let child = Ptr::<Tile>::new(e.mem.u32(node + 8));
        node = e.mem.u32(node);
        typed_call!(
            FAMILY,
            0x00a0_b350,
            apply_system_color(e, child, color, own)
        );
    }
    typed_call!(FAMILY, 0x00a0_4500, super::tile::unlock(e));
}

// Typed from 00a0b420
pub fn queue_system_color(e: &mut Engine, this: Ptr<Tile>, list: Ptr, inherited: f32) {
    typed_call!(FAMILY, 0x00a0_44f0, super::tile::lock(e));
    let own = system_color_or(e, this, inherited);
    let number = float_to_int(e, own);
    let mut entry = list.addr();
    while entry != 0 && e.mem.i32(entry) != number {
        entry = e.mem.u32(entry + 4);
    }
    if entry != 0 {
        typed_call!(FAMILY, 0x00a0_7530, add_needs_update(e, this, UPDATE_COLOR));
    }
    let mut node = e.get(this.at(Tile::xChildren), NiTPointerList::m_pkHead);
    while node != 0 {
        let child = Ptr::<Tile>::new(e.mem.u32(node + 8));
        node = e.mem.u32(node);
        typed_call!(FAMILY, 0x00a0_b420, queue_system_color(e, child, list, own));
    }
    typed_call!(FAMILY, 0x00a0_4500, super::tile::unlock(e));
}

// Typed from 00a0b520
pub fn recursive_rotation_update(e: &mut Engine, this: Ptr<Tile>) {
    let mut node = e.get(this.at(Tile::xChildren), NiTPointerList::m_pkHead);
    while node != 0 {
        let child = Ptr::<Tile>::new(e.mem.u32(node + 8));
        node = e.mem.u32(node);
        if child.is_null() {
            continue;
        }
        let x = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(this), crate::word_as(TRAIT_X))
        );
        let y = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(this), crate::word_as(TRAIT_Y))
        );
        let axis_x = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(
                e,
                crate::word_as(this),
                crate::word_as(TRAIT_ROTATE_AXIS_X)
            )
        );
        let axis_y = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(
                e,
                crate::word_as(this),
                crate::word_as(TRAIT_ROTATE_AXIS_Y)
            )
        );
        let mut child_x = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(child), crate::word_as(TRAIT_X))
        );
        let mut child_y = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(child), crate::word_as(TRAIT_Y))
        );
        if typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1230,
            crate::dispatch::tile::is_true(e, crate::word_as(this), crate::word_as(TRAIT_LOCUS))
        ) {
            child_x = crate::native::to_float(x87_add(f64::from(child_x), f64::from(x)));
            child_y = crate::native::to_float(x87_add(f64::from(child_y), f64::from(y)));
        }
        let new_axis_x = crate::native::to_float(x87_sub(
            x87_add(f64::from(x), f64::from(axis_x)),
            f64::from(child_x),
        ));
        typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(child), crate::word_as(TRAIT_ROTATE_AXIS_X), crate::word_as(new_axis_x), crate::word_as(1u32)); words child, TRAIT_ROTATE_AXIS_X, new_axis_x, 1u32);
        let new_axis_y = crate::native::to_float(x87_sub(
            x87_add(f64::from(y), f64::from(axis_y)),
            f64::from(child_y),
        ));
        typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(child), crate::word_as(TRAIT_ROTATE_AXIS_Y), crate::word_as(new_axis_y), crate::word_as(1u32)); words child, TRAIT_ROTATE_AXIS_Y, new_axis_y, 1u32);
        let angle = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(
                e,
                crate::word_as(this),
                crate::word_as(TRAIT_ROTATE_ANGLE)
            )
        );
        typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(child), crate::word_as(TRAIT_ROTATE_ANGLE), crate::word_as(angle), crate::word_as(1u32)); words child, TRAIT_ROTATE_ANGLE, angle, 1u32);
        if typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1230,
            crate::dispatch::tile::is_true(e, crate::word_as(child), crate::word_as(TRAIT_LOCUS))
        ) && tile_type(e, child) == TYPE_IMAGE
        {
            turn_model_shapes(e, child);
        }
        typed_call!(FAMILY, 0x00a0_b520, recursive_rotation_update(e, child));
    }
}

// Typed from 00a0b950
pub fn make_item(
    e: &mut Engine,
    command: i32,
    value: f32,
    text: Ptr,
    trait_id: i32,
    line: i32,
) -> Ptr<TileTemplateItem> {
    let count: u32 = e.global(ITEM_POOL_COUNT);
    if count == 0 {
        let block = allocate(e, 0x18);
        if block.is_null() {
            return Ptr::NULL;
        }
        return typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_c220,
            crate::dispatch::tile_graph::init_item(
                e,
                crate::word_as(block),
                crate::word_as(command),
                crate::word_as(value),
                crate::word_as(text),
                crate::word_as(trait_id),
                crate::word_as(line)
            )
        )
        .cast();
    }
    e.set_global(ITEM_POOL_COUNT, count - 1);
    let item: Ptr<TileTemplateItem> = Ptr::new(e.global::<u32>(ITEM_POOL + (count - 1) * 4));
    e.set(item, TileTemplateItem::iCmd, command);
    e.set(item, TileTemplateItem::fVal, value);
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(item.addr() + 8),
            crate::word_as(text),
            0
        )
    );
    e.set(
        item,
        TileTemplateItem::u,
        u32::from_ne_bytes(trait_id.to_ne_bytes()),
    );
    e.set(item, TileTemplateItem::iLine, line);
    item
}

// Typed from 00a0bbf0
pub fn text_scalar_deleting_destructor(e: &mut Engine, this: Ptr<Tile>, flags: u32) -> Ptr<Tile> {
    e.mem.set_u32(this.addr(), VTABLE_TILE_TEXT);
    if e.get(this, Tile::uiFlags) & FLAG_RELEASED == 0 {
        typed_call!(FAMILY, 0x009f_f690, release(e, this));
    }
    typed_call!(FAMILY, 0x009f_f340, destructor(e, this));
    if flags & 1 != 0 {
        super::tile::deallocate(e, this.addr());
    }
    this
}

// Typed from 00a0bc80
pub fn construct_3d(e: &mut Engine, this: Ptr<Tile>) -> Ptr<Tile> {
    typed_call!(
        crate::interface::FAMILY,
        0x0070_9860,
        crate::interface::interface_cpp_p2::fn_00709860(e, crate::word_as(this))
    );
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_TILE_3D);
    for array in [0x40u32, 0x48] {
        e.mem.set_u32(base + array, 0);
        e.mem.set_u16(base + array + 4, 0);
        e.mem.set_u16(base + array + 6, 0);
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(base + 0x2c), Ptr::new(0))
    );
    e.mem.set_u32(base + 0x38, 0);
    e.mem.set_u32(base + 0x3c, 0);
    this
}

// Typed from 00a0c220
pub fn init_item(
    e: &mut Engine,
    this: Ptr<TileTemplateItem>,
    command: i32,
    number: f32,
    text: Ptr,
    trait_number: u32,
    line: i32,
) -> Ptr<TileTemplateItem> {
    let string = this.at(TileTemplateItem::xStr);
    e.set(string, BSStringT::pString, 0);
    e.set(string, BSStringT::sLen, 0);
    e.set(string, BSStringT::sMaxLen, 0);
    e.set(this, TileTemplateItem::iCmd, command);
    e.set(this, TileTemplateItem::fVal, number);
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(string),
            crate::word_as(text),
            0x1f
        )
    );
    e.set(this, TileTemplateItem::u, trait_number);
    e.set(this, TileTemplateItem::iLine, line);
    this
}

// Typed from 00a0c850
pub fn next_entry(
    e: &mut Engine,
    this: Ptr<NiTPointerMap>,
    node_slot: u32,
    key_out: u32,
    value_out: u32,
) {
    let map = this.addr();
    let node = e.mem.u32(node_slot);
    let key = e.mem.u32(node + 4);
    e.mem.set_u32(key_out, key);
    let value = e.mem.u32(node + 8);
    e.mem.set_u32(value_out, value);
    let next = e.mem.u32(node);
    if next != 0 {
        e.mem.set_u32(node_slot, next);
        return;
    }
    let mut index = e
        .vcall(map, MAP_SLOT_HASH, &args![key])
        .u32()
        .wrapping_add(1);
    loop {
        if index >= e.mem.u32(map + 4) {
            e.mem.set_u32(node_slot, 0);
            return;
        }
        let candidate = e.mem.u32(e.mem.u32(map + 8) + index * 4);
        if candidate != 0 {
            e.mem.set_u32(node_slot, candidate);
            return;
        }
        index += 1;
    }
}

// Typed from 00a0c900
pub fn set_at(e: &mut Engine, this: Ptr<NiTPointerMap>, key: u32, value: u32) {
    let map = this.addr();
    let index = e.vcall(map, MAP_SLOT_HASH, &args![key]).u32();
    let mut node = e.mem.u32(e.mem.u32(map + 8) + index * 4);
    while node != 0 {
        let node_key = e.mem.u32(node + 4);
        if e.vcall(map, MAP_SLOT_KEYS_EQUAL, &args![key, node_key])
            .bool()
        {
            if e.mem.u8(map + 0x10) == 0 {
                e.mem.set_u32(node + 4, key);
            }
            e.mem.set_u32(node + 8, value);
            return;
        }
        node = e.mem.u32(node);
    }
    let node = typed_call!(
        crate::draw_f::FAMILY,
        0x0043_a010,
        crate::draw_f::helpers::allocate_node(e, crate::word_as(map + 0xc))
    )
    .addr();
    e.vcall(map, MAP_SLOT_INIT_NODE, &args![node, key, value]);
    let slot = e.mem.u32(map + 8) + index * 4;
    let old_head = e.mem.u32(slot);
    e.mem.set_u32(node, old_head);
    e.mem.set_u32(slot, node);
    let count = e.mem.u32(map + 0xc);
    e.mem.set_u32(map + 0xc, count + 1);
}

// Typed from 00a0c9f0
pub fn prepend(e: &mut Engine, this: Ptr<NiTPointerList>, item: Ptr) {
    let node = typed_call!(
        crate::draw_f::FAMILY,
        0x0043_a010,
        crate::draw_f::helpers::allocate_node(e, crate::word_as(this.addr() + 8))
    )
    .addr();
    let element = e.mem.u32(item.addr());
    e.mem.set_u32(node + 8, element);
    e.mem.set_u32(node + 4, 0);
    let head = e.get(this, NiTPointerList::m_pkHead);
    e.mem.set_u32(node, head);
    if e.get(this, NiTPointerList::m_pkHead) == 0 {
        e.set(this, NiTPointerList::m_pkTail, node);
    } else {
        let head = e.get(this, NiTPointerList::m_pkHead);
        e.mem.set_u32(head + 4, node);
    }
    e.set(this, NiTPointerList::m_pkHead, node);
    let count = e.get(this, NiTPointerList::m_uiCount);
    e.set(this, NiTPointerList::m_uiCount, count + 1);
}

// Typed from 00a0ca70
pub fn insert_after(e: &mut Engine, this: Ptr<NiTPointerList>, after: u32, item: Ptr) -> u32 {
    let node = typed_call!(
        crate::draw_f::FAMILY,
        0x0043_a010,
        crate::draw_f::helpers::allocate_node(e, crate::word_as(this.addr() + 8))
    )
    .addr();
    let element = e.mem.u32(item.addr());
    e.mem.set_u32(node + 8, element);
    e.mem.set_u32(node + 4, after);
    let following = e.mem.u32(after);
    e.mem.set_u32(node, following);
    if e.mem.u32(after) != 0 {
        let following = e.mem.u32(after);
        e.mem.set_u32(following + 4, node);
    } else {
        e.set(this, NiTPointerList::m_pkTail, node);
    }
    e.mem.set_u32(after, node);
    let count = e.get(this, NiTPointerList::m_uiCount);
    e.set(this, NiTPointerList::m_uiCount, count + 1);
    node
}

// Typed from 00a0cbe0
pub fn bs_simple_list_fade_control_remove(e: &mut Engine, this: Ptr<BSSimpleList>, item: Ptr) {
    let wanted = e.mem.u32(item.addr());
    if wanted == 0 {
        return;
    }
    let list = this.addr();
    if e.get(this, BSSimpleList::m_pkNext) == 0 && e.get(this, BSSimpleList::m_item) == 0 {
        return;
    }
    let mut node = list;
    let mut previous = list;
    while node != 0 && e.mem.u32(node) != wanted {
        previous = node;
        node = e.mem.u32(node + 4);
    }
    if node == 0 {
        return;
    }
    if node == list {
        let second = e.get(this, BSSimpleList::m_pkNext);
        if second == 0 {
            e.set(this, BSSimpleList::m_item, 0);
        } else {
            let after_second = e.mem.u32(second + 4);
            e.set(this, BSSimpleList::m_pkNext, after_second);
            let second_item = e.mem.u32(second);
            e.set(this, BSSimpleList::m_item, second_item);
            e.mem.set_u32(second + 4, 0);
            engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ae_83e0,
                crate::bs_audio::bsaudiomanager::fn_00ae83e0(e, crate::word_as(second))
            );
            super::tile::deallocate(e, second);
        }
    } else {
        let following = e.mem.u32(node + 4);
        e.mem.set_u32(previous + 4, following);
        e.mem.set_u32(node + 4, 0);
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ae_83e0,
            crate::bs_audio::bsaudiomanager::fn_00ae83e0(e, crate::word_as(node))
        );
        super::tile::deallocate(e, node);
    }
}

// Typed from 00a0d280
pub fn alloc_node(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        crate::draw_f::FAMILY,
        0x0043_a010,
        crate::draw_f::helpers::allocate_node(e, crate::word_as(this.addr() + 0xc))
    )
    .addr()
}

// Typed from 00a0d7c0
pub fn free_node(e: &mut Engine, this: Ptr, node: u32) {
    e.mem.set_u32(node + 8, 0);
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_cee0,
        crate::game_update::tes_settings::free_node(
            e,
            crate::word_as(this.addr() + 0xc),
            crate::word_as(node)
        )
    );
}
