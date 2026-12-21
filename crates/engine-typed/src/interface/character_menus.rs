//! Character appearance, surgery and rendered menu state.
use super::{
    blackjack_menu::load_model, control::component_set_hidden as set_hidden, narrow, word,
};
use engine_core::args;
use engine_core::prelude::*;
use engine_core::x87::x87_step;
layout! {




    pub struct RaceSexMenu: 0x1a4 {

        0x04 pMenu: u32,

        0x28 pOptionListsA: u32,

        0x78 pTiles: u32,

        0x90 strProjectorFile: u32,

        0x98 strConfirmationMsg: u32,

        0xA0 ptZoomBound: f32,

        0xB8 fDragStartX: f32,

        0xBC iDragStartSliderVal: i32,

        0xC0 pSliderElem: u32,

        0xC4 pSliderOpt: u32,

        0xC8 fZoomTarget: f32,

        0xCC fZoomVelocity: f32,


        0xD0 fZoomPct: f32,

        0xD4 spPlayerNode: u32,

        0xD8 pPlayerBase: u32,

        0xEC uiFlags: u32,

        0x120 eLastList: i32,
    }



    pub struct MenuOption: 0xc {

        0x00 pTile: u32,

        0x04 iId: u32,

        0x08 pData: u32,
    }


    pub struct MenuOptionList: 0x24 {


        0x00 m_pkHead: u32,

        0x04 m_pkTail: u32,


        0x0C iBackTarget: u32,


        0x10 iParentTarget: u32,

        0x14 pTemplateTile: u32,


        0x18 fScrollDelta: f32,

        0x1C pCallback: u32,

        0x20 pHighlighted: u32,
    }
}
layout! {







    pub struct HeadPart: 0x50 {

        0x28 modelPath: u32,

        0x48 extraPart: u32,

        0x4C extraPartNext: u32,
    }





    pub struct RaceHeads: 0x524 {

        0xB4 maleHeadPath: u32,

        0x174 femaleHeadPath: u32,
    }
}
layout! {


    pub struct SlotMachineMenu: 0x158 {

        0x28 eSlotState: i32,

        0x9c eSpinResult: i32,

        0xc8 iLuckSkill: i32,

        0xcc iCurrentBet: i32,

        0xd0 iNumActiveSymbols: i32,

        0xd4 iChipCount: i32,

        0xd8 bLucky: bool,

        0xf4 uiPrevIdleTick: u32,

        0xf8 bSwapTextures: bool,

        0xfc iNextSoundIndex: i32,

        0x100 bRunScriptOnExit: bool,

        0x104 pSlotMachineGeometry: u32,

        0x134 pSlotAnimManager: u32,

        0x138 pSlotLeverAnim: u32,

        0x13c pSlotCoinAnim: u32,
    }
}

#[derive(Clone, Copy)]
enum Float {
    Zero,
    Setting(u32),
    Global(u32),
}
#[derive(Clone, Copy)]
enum Build {
    Button(u32, u32, u32, i32),

    Text(u32, u32, u32, u32, i32),

    Value(u32, u32, u32, u32, i32),

    Copy(i32, i32),

    Add(u32, i32),
}
#[derive(Clone, Copy)]
enum ImagePath {
    Language(u32),

    Platform(u32),
}
type ShapeRow = (u32, u32, Float, Float);
const ACTIVATE_NOTHING_SOUND: u32 = 0x0107_47e0;
const ACTIVE_SYMBOLS: u32 = 0x2c;
const ADD_DECAL: u32 = 0x004a_10d0;
const ANIM_FINISHED: u32 = 0x54;
const AUDIO_GET_SOUND_HANDLE_BY_NAME: u32 = 0x00ad_7550;
const AVAILABLE_POINTS: u32 = 0x58;
const AXIS_LIMIT_NEGATIVE: u32 = 0x011a_07ac;
const AXIS_LIMIT_POSITIVE: u32 = 0x011a_07b0;
const BACKWARD_ANIMATIONS: u32 = 0x011a_0858;
const BAD_DECAL_NAME: u32 = 0x0107_77d0;
const BANNED_FORMAT: u32 = 0x0107_0c58;
const BET_SOUND_FORMAT: u32 = 0x0107_67a8;
const BLANK_FOLDER: u32 = 0x0107_66d8;
const BLANK_FORMAT: u32 = 0x0107_66b8;
const BLANK_NAME: u32 = 0x0106_3dd4;
const BONE_FORMAT: u32 = 0x0107_77c8;
const BOOK_ANGLE: u32 = 0x0101_ff38;
const BOOK_BUILD: [Build; 164] = [
    Build::Button(0x007c_abb0, 0x007c_a860, 0x0107_4a9c, -0x30),
    Build::Add(0x60, -0x30),
    Build::Text(0x007c_a4d0, 0x0107_6c84, 0, 0x5, -0x14),
    Build::Text(0x007c_a530, 0x0107_6c74, 0, 0xffff_ffff, -0x10),
    Build::Text(0x007c_a5f0, 0x0107_4ab0, 0x0107_4ac8, 0xffff_ffff, -0x4c),
    Build::Value(0x007c_a960, 0x007c_a700, 0x0107_4b68, 0x5, -0x38),
    Build::Value(0x007c_aa80, 0x007c_a7a0, 0x0107_4b54, 0x5, -0x34),
    Build::Button(0x007c_abb0, 0x007c_a860, 0x0107_4b48, -0x30),
    Build::Button(0x007c_abf0, 0x007c_a8a0, 0x0107_4b3c, -0x2c),
    Build::Add(0x90, -0x14),
    Build::Add(0x90, -0x10),
    Build::Add(0x90, -0x4c),
    Build::Copy(-0xf4, -0x38),
    Build::Add(0x80, -0xf4),
    Build::Copy(-0xf8, -0x34),
    Build::Add(0x80, -0xf8),
    Build::Add(0x80, -0x30),
    Build::Add(0x80, -0x2c),
    Build::Text(0x007c_a4d0, 0x0107_6c64, 0, 0x6, -0x14),
    Build::Text(0x007c_a530, 0x0107_6c54, 0, 0xffff_ffff, -0x10),
    Build::Text(0x007c_a5f0, 0x0107_6c24, 0x0107_6c3c, 0xffff_ffff, -0x4c),
    Build::Value(0x007c_a960, 0x007c_a700, 0x0107_6c10, 0x6, -0x38),
    Build::Value(0x007c_aa80, 0x007c_a7a0, 0x0107_6bfc, 0x6, -0x34),
    Build::Button(0x007c_abb0, 0x007c_a860, 0x0107_6bf0, -0x30),
    Build::Button(0x007c_abf0, 0x007c_a8a0, 0x0107_6be4, -0x2c),
    Build::Add(0xb0, -0x14),
    Build::Add(0xb0, -0x10),
    Build::Add(0xb0, -0x4c),
    Build::Copy(-0x134, -0x38),
    Build::Add(0xa0, -0x134),
    Build::Copy(-0x138, -0x34),
    Build::Add(0xa0, -0x138),
    Build::Add(0xa0, -0x30),
    Build::Add(0xa0, -0x2c),
    Build::Text(0x007c_a4d0, 0x0107_6bd4, 0, 0x7, -0x14),
    Build::Text(0x007c_a530, 0x0107_6bc4, 0, 0xffff_ffff, -0x10),
    Build::Text(0x007c_a5f0, 0x0107_6b94, 0x0107_6bac, 0xffff_ffff, -0x4c),
    Build::Value(0x007c_a960, 0x007c_a700, 0x0107_6b80, 0x7, -0x38),
    Build::Value(0x007c_aa80, 0x007c_a7a0, 0x0107_6b6c, 0x7, -0x34),
    Build::Button(0x007c_abb0, 0x007c_a860, 0x0107_6b60, -0x30),
    Build::Button(0x007c_abf0, 0x007c_a8a0, 0x0107_6b54, -0x2c),
    Build::Add(0xd0, -0x14),
    Build::Add(0xd0, -0x10),
    Build::Add(0xd0, -0x4c),
    Build::Copy(-0x174, -0x38),
    Build::Add(0xc0, -0x174),
    Build::Copy(-0x178, -0x34),
    Build::Add(0xc0, -0x178),
    Build::Add(0xc0, -0x30),
    Build::Add(0xc0, -0x2c),
    Build::Text(0x007c_a4d0, 0x0107_6b44, 0, 0x8, -0x14),
    Build::Text(0x007c_a530, 0x0107_6b34, 0, 0xffff_ffff, -0x10),
    Build::Text(0x007c_a5f0, 0x0107_6b04, 0x0107_6b1c, 0xffff_ffff, -0x4c),
    Build::Value(0x007c_a960, 0x007c_a700, 0x0107_6af0, 0x8, -0x38),
    Build::Value(0x007c_aa80, 0x007c_a7a0, 0x0107_6adc, 0x8, -0x34),
    Build::Button(0x007c_abb0, 0x007c_a860, 0x0107_6ad0, -0x30),
    Build::Button(0x007c_abf0, 0x007c_a8a0, 0x0107_6ac4, -0x2c),
    Build::Add(0xf0, -0x14),
    Build::Add(0xf0, -0x10),
    Build::Add(0xf0, -0x4c),
    Build::Copy(-0x1b4, -0x38),
    Build::Add(0xe0, -0x1b4),
    Build::Copy(-0x1b8, -0x34),
    Build::Add(0xe0, -0x1b8),
    Build::Add(0xe0, -0x30),
    Build::Add(0xe0, -0x2c),
    Build::Text(0x007c_a4d0, 0x0107_6ab4, 0, 0x9, -0x14),
    Build::Text(0x007c_a530, 0x0107_6aa4, 0, 0xffff_ffff, -0x10),
    Build::Text(0x007c_a5f0, 0x0107_6a74, 0x0107_6a8c, 0xffff_ffff, -0x4c),
    Build::Value(0x007c_a960, 0x007c_a700, 0x0107_6a60, 0x9, -0x38),
    Build::Value(0x007c_aa80, 0x007c_a7a0, 0x0107_6a4c, 0x9, -0x34),
    Build::Button(0x007c_abb0, 0x007c_a860, 0x0107_6a40, -0x30),
    Build::Button(0x007c_abf0, 0x007c_a8a0, 0x0107_6a34, -0x2c),
    Build::Add(0x110, -0x14),
    Build::Add(0x110, -0x10),
    Build::Add(0x110, -0x4c),
    Build::Copy(-0x1f4, -0x38),
    Build::Add(0x100, -0x1f4),
    Build::Copy(-0x1f8, -0x34),
    Build::Add(0x100, -0x1f8),
    Build::Add(0x100, -0x30),
    Build::Add(0x100, -0x2c),
    Build::Text(0x007c_a4d0, 0x0107_6a24, 0, 0xa, -0x14),
    Build::Text(0x007c_a530, 0x0107_6a14, 0, 0xffff_ffff, -0x10),
    Build::Text(0x007c_a5f0, 0x0107_69e4, 0x0107_69fc, 0xffff_ffff, -0x4c),
    Build::Value(0x007c_a960, 0x007c_a700, 0x0107_69d0, 0xa, -0x38),
    Build::Value(0x007c_aa80, 0x007c_a7a0, 0x0107_69bc, 0xa, -0x34),
    Build::Button(0x007c_abb0, 0x007c_a860, 0x0107_69b0, -0x30),
    Build::Button(0x007c_abf0, 0x007c_a8a0, 0x0107_69a4, -0x2c),
    Build::Add(0x130, -0x14),
    Build::Add(0x130, -0x10),
    Build::Add(0x130, -0x4c),
    Build::Copy(-0x234, -0x38),
    Build::Add(0x120, -0x234),
    Build::Copy(-0x238, -0x34),
    Build::Add(0x120, -0x238),
    Build::Add(0x120, -0x30),
    Build::Add(0x120, -0x2c),
    Build::Text(0x007c_a4d0, 0x0107_6994, 0, 0xb, -0x14),
    Build::Text(0x007c_a530, 0x0107_6984, 0, 0xffff_ffff, -0x10),
    Build::Text(0x007c_a5f0, 0x0107_6954, 0x0107_696c, 0xffff_ffff, -0x4c),
    Build::Value(0x007c_a960, 0x007c_a700, 0x0107_6940, 0xb, -0x38),
    Build::Value(0x007c_aa80, 0x007c_a7a0, 0x0107_692c, 0xb, -0x34),
    Build::Button(0x007c_abb0, 0x007c_a860, 0x0107_6920, -0x30),
    Build::Button(0x007c_abf0, 0x007c_a8a0, 0x0107_6914, -0x2c),
    Build::Add(0x150, -0x14),
    Build::Add(0x150, -0x10),
    Build::Add(0x150, -0x4c),
    Build::Copy(-0x274, -0x38),
    Build::Add(0x140, -0x274),
    Build::Copy(-0x278, -0x34),
    Build::Add(0x140, -0x278),
    Build::Add(0x140, -0x30),
    Build::Add(0x140, -0x2c),
    Build::Text(0x007c_a4d0, 0x0107_4a80, 0, 0x5, -0x14),
    Build::Add(0x170, -0x14),
    Build::Value(0x007c_a960, 0x007c_a700, 0x0107_4a60, 0x5, -0x28c),
    Build::Add(0x160, -0x28c),
    Build::Value(0x007c_aa80, 0x007c_a7a0, 0x0107_4a40, 0x5, -0x298),
    Build::Add(0x160, -0x298),
    Build::Text(0x007c_a4d0, 0x0107_4a24, 0, 0x6, -0x14),
    Build::Add(0x170, -0x14),
    Build::Value(0x007c_a960, 0x007c_a700, 0x0107_4a04, 0x6, -0x2ac),
    Build::Add(0x160, -0x2ac),
    Build::Value(0x007c_aa80, 0x007c_a7a0, 0x0107_49e4, 0x6, -0x2b8),
    Build::Add(0x160, -0x2b8),
    Build::Text(0x007c_a4d0, 0x0107_49c8, 0, 0x7, -0x14),
    Build::Add(0x170, -0x14),
    Build::Value(0x007c_a960, 0x007c_a700, 0x0107_49a8, 0x7, -0x2cc),
    Build::Add(0x160, -0x2cc),
    Build::Value(0x007c_aa80, 0x007c_a7a0, 0x0107_4988, 0x7, -0x2d8),
    Build::Add(0x160, -0x2d8),
    Build::Text(0x007c_a4d0, 0x0107_496c, 0, 0x8, -0x14),
    Build::Add(0x170, -0x14),
    Build::Value(0x007c_a960, 0x007c_a700, 0x0107_494c, 0x8, -0x2ec),
    Build::Add(0x160, -0x2ec),
    Build::Value(0x007c_aa80, 0x007c_a7a0, 0x0107_492c, 0x8, -0x2f8),
    Build::Add(0x160, -0x2f8),
    Build::Text(0x007c_a4d0, 0x0107_490c, 0, 0x9, -0x14),
    Build::Add(0x170, -0x14),
    Build::Value(0x007c_a960, 0x007c_a700, 0x0107_48e8, 0x9, -0x30c),
    Build::Add(0x160, -0x30c),
    Build::Value(0x007c_aa80, 0x007c_a7a0, 0x0107_48c4, 0x9, -0x318),
    Build::Add(0x160, -0x318),
    Build::Text(0x007c_a4d0, 0x0107_48ac, 0, 0xa, -0x14),
    Build::Add(0x170, -0x14),
    Build::Value(0x007c_a960, 0x007c_a700, 0x0107_4890, 0xa, -0x32c),
    Build::Add(0x160, -0x32c),
    Build::Value(0x007c_aa80, 0x007c_a7a0, 0x0107_4874, 0xa, -0x338),
    Build::Add(0x160, -0x338),
    Build::Text(0x007c_a4d0, 0x0107_485c, 0, 0xb, -0x14),
    Build::Add(0x170, -0x14),
    Build::Value(0x007c_a960, 0x007c_a700, 0x0107_4840, 0xb, -0x34c),
    Build::Add(0x160, -0x34c),
    Build::Value(0x007c_aa80, 0x007c_a7a0, 0x0107_4824, 0xb, -0x358),
    Build::Add(0x160, -0x358),
    Build::Text(0x007c_a530, 0x0107_6904, 0, 0xffff_ffff, -0x10),
    Build::Add(0x170, -0x10),
    Build::Text(0x007c_a5f0, 0x0107_68cc, 0x0107_68e8, 0xffff_ffff, -0x4c),
    Build::Add(0x170, -0x4c),
    Build::Button(0x007c_ac30, 0x007c_a8e0, 0x0107_4814, -0x30),
    Build::Add(0x160, -0x30),
    Build::Button(0x007c_abf0, 0x007c_a8a0, 0x0107_68bc, -0x2c),
    Build::Add(0x160, -0x2c),
];
const BOOK_CAMERA_VALUE: u32 = 0x0103_0ff4;
const BOOK_CONTROLLER_RTTI: u32 = 0x011f_36ac;
const BOOK_GEOMETRY: u32 = 0x5c;
const BOOK_GET_CONTROLLER: u32 = 0x00a5_c570;
const BOOK_MODEL_PATH: u32 = 0x0107_689c;
const BOOK_PLAYER: u32 = 0x011d_ea3c;
const BOOK_ROTATION_Z: u32 = 0x0106_503c;
const BOOK_SCALE: u32 = 0x0101_81bc;
const BOOK_SEQUENCE_UPDATE: u32 = 0x00a3_4ba0;
const BOUND_SCALE_DOUBLE: u32 = 0x0102_fc70;
const BUTTON_IMAGES: [(ImagePath, u32); 10] = [
    (ImagePath::Platform(0x0107_4c38), 0x1c0),
    (ImagePath::Language(0x0107_4c24), 0x1bc),
    (ImagePath::Platform(0x0107_4c1c), 0x1c4),
    (ImagePath::Language(0x0107_4c14), 0x1c8),
    (ImagePath::Platform(0x0107_4c00), 0x1cc),
    (ImagePath::Platform(0x0107_4bf8), 0x1d0),
    (ImagePath::Language(0x0107_4be8), 0x1d4),
    (ImagePath::Language(0x0107_4bd8), 0x1d8),
    (ImagePath::Language(0x0107_4bc8), 0x1dc),
    (ImagePath::Language(0x0107_4bb8), 0x1e0),
];
const MENU_CAMERA: u32 = 0x011d_a9d0;
const CAMERA_DEGREES: u32 = 0x0102_3128;
const CAMERA_FAR_SETTING: u32 = 0x0120_3144;
const CAMERA_FOV_SETTING: u32 = 0x0120_3150;
const CAMERA_HALF: u32 = 0x0107_0c80;
const CAMERA_HOLDER: u32 = 0x011d_adb4;
const CAMERA_NAME: u32 = 0x0107_0c70;
const CAMERA_NAME_TEXT: u32 = 0x0107_0c70;
const CAMERA_POINTER: u32 = POINTER;
const CAMERA_SCALE: u32 = 0x0101_6264;
const CAMERA_VALUE: u32 = 0x0103_0ff4;
const CAPTION_A: u32 = 0x011d_a70c;
const CAPTION_B: u32 = 0x011d_a700;
const CAPTION_C: u32 = 0x011d_a6f4;
const CASINO: u32 = 0x011d_a9ac;
const CASINO_DATA: u32 = 0x011d_a9a8;
const CAST_SOURCE: u32 = 0x0118_3028;
const CAST_TARGET: u32 = 0x0118_7788;
const CENTER_NODE_NAME: u32 = 0x0107_7774;
const CHECK_MENU_BUTTON: u32 = 0x0071_7a40;
const CHIPS_FORMAT: u32 = 0x0107_0e80;
const CHIP_CHILD_NAME: u32 = 0x0107_65d8;
const CLICK_TRAIT_GUARD: u32 = 0x011d_ae98;
const CLOCK: u32 = 0x011f_6394;
const CLOSE_CALLBACK: u32 = 0x007a_da40;
const SECOND_CLOSING_RATE: u32 = 0x0107_76d0;
const FIRST_CLOSING_RATE: u32 = 0x0107_76d8;
const COIN_SEQUENCE: u32 = 0x0104_844c;
const COLOR_DIVISOR: u32 = 0x0101_e568;
const CONDITION_75: u32 = 0x0102_f0f8;
const CONTROLLER_RTTI: u32 = 0x011f_36ac;
const CONTROLLER_TYPE: u32 = 0x011f_36ac;
const CONTROLS_HOLDER: u32 = 0x011d_ea0c;
const CREATION_FAILED_TEXT: u32 = 0x0107_6618;
const CURSOR_FADE: u32 = 0x0102_3cd8;
const DEBUG_MESSAGE: u32 = 0x005b_5e40;
const DECAL_DATA_CONSTRUCT: u32 = 0x004a_37b0;
const DEFAULT_EYE_TEXTURE: u32 = 0x0106_5804;
const DEFAULT_HIT: u32 = 0x011f_426c;
const DEGREES_TO_RADIANS_DOUBLE: u32 = 0x0102_3128;
const DIGIT_TEXTURES: u32 = 0x180;
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const EH_VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
const EIGHTY_FIVE: u32 = 0x0107_2ff0;
const ENGLISH_TERMINALS_PATH: u32 = 0x0107_6ca4;
const EXTRA_SLIDERS: [(u32, usize); 12] = [
    (0x1d, 92),
    (0x1c, 91),
    (0x1e, 93),
    (0x1f, 94),
    (8, 71),
    (9, 72),
    (0x12, 81),
    (0x1b, 90),
    (0x16, 85),
    (5, 68),
    (6, 69),
    (3, 66),
];
const FACE_COORD_CONSTRUCT: u32 = 0x0044_9610;
const FACE_COORD_DESTRUCT: u32 = 0x0044_9680;
const FACE_GEN_ACCESSORY: u32 = 0x0106_57e4;
const FACE_GEN_EYE_LEFT: u32 = 0x0104_aac0;
const FACE_GEN_EYE_RIGHT: u32 = 0x0104_aab0;
const FACE_GEN_FACE: u32 = 0x0104_b3b4;
const FACE_GEN_HAIR: u32 = 0x0104_aad0;
const FACE_SHAPE_VALUE: u32 = 0x0065_2230;
const FIFTY_DOUBLE: u32 = 0x0101_e2c0;
const FIVE: u32 = 0x0102_0998;
const FIVE_HUNDRED: u32 = 0x0101_3d84;
const FORMAT: u32 = 0x0040_6d00;
const FORMAT_HAIR_COLOR_INT: u32 = 0x0107_5b40;
const FORMAT_HAIR_COLOR_NAME: u32 = 0x0107_5b30;
const FORM_BY_EDITOR_ID: u32 = 0x0048_3a00;
const FORWARD_ANIMATIONS: u32 = 0x011a_0878;
const FORWARD_NAME: u32 = 0x0104_8458;
const FORWARD_TEXT: u32 = 0x0104_8458;
const FOV_FACTOR_DOUBLE: u32 = 0x0107_0c80;
const FOV_SETTING: u32 = 0x0120_3150;
const FRAME_ANIM_TIMER: u32 = 0x50;
const FRAME_NODE_NAME: u32 = 0x0107_7768;
const FRAME_TIMER: u32 = 0x011f_6394;
const FRENCH_TEXT: u32 = 0x0101_fd00;
const FRUSTUM_SCALE: u32 = 0x0101_6264;
const GET_CLAMPED_ACTOR_VALUE: u32 = 0x0066_ef20;
const GET_CONTROLLER: u32 = 0x00a5_c570;
const GET_PICK_UP_SOUND_NAME: u32 = 0x008a_dcf0;
const GET_SCREEN_HEIGHT: u32 = 0x0071_5da0;
const GET_SCREEN_WIDTH: u32 = 0x0071_5d40;
const GET_SOUND_HANDLE_BY_NAME_ON_AUDIO: u32 = 0x00ad_7550;

const GOOD_DECAL_NAME: u32 = 0x0107_77e0;
const HALF: u32 = 0x0101_6248;
const HEALTH_FORMAT: u32 = 0x0107_14ec;
const HUNDRED: u32 = 0x0101_6410;
const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
const IDENTITY_MATRIX: u32 = 0x011f_4248;
const IMAGE_FORMAT: u32 = 0x0107_4c08;
const INDEX_STATE: u32 = 0x4c;
const INPUT_GLOBAL: u32 = 0x011d_ea0c;
const INPUT_HOLDER: u32 = 0x011d_ea0c;
const IS_TOP_MENU_NAME: u32 = 0x0107_768c;
const LANGUAGE_SETTING: u32 = 0x011c_3cb4;
const LARGEST: u32 = 0x0101_6970;
const LAST_STATE: u32 = 0x011d_aa2c;
const LAST_TIME: u32 = 0x011d_a740;
const LAST_TIME_GUARD: u32 = 0x011d_a744;
const LEFT_NAME: u32 = 0x0104_8444;
const LEVER_SEQUENCE: u32 = 0x0104_8458;
const LIGHT_AMBIENT: u32 = 0x0044_0460;
const LIGHT_COLOUR: u32 = 0x0101_9de0;
const LIGHT_DIFFUSE: u32 = 0x004b_c2e0;
const LIGHT_POSITION: u32 = 0x0050_dd50;
const LIGHT_SCALE: u32 = 0x0102_1928;
const LIMB_WOUNDS: u32 = 0x011d_ae48;
const LIST_COUNT: u32 = 0x005a_e380;
const LOST_FORMAT: u32 = 0x0101_c178;
const LOST_ICON: u32 = 0x0102_08a0;
const LUCK: u32 = 0x007c_58f0;
const MAGIC_TARGET_IS_SPELL_TARGET: u32 = 0x0082_2b90;
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
const MATRIX_SET_ROTATION: u32 = 0x004a_0c90;
const MAX_BET: u32 = 0x011a_0828;
const MENU_FILE: u32 = 0x0107_59bc;
const MENU_FILE_TEXT: u32 = 0x0107_6670;
const MESSAGE_ICON: u32 = 0x0104_9638;
const MESSAGE_IMAGE: u32 = 0x0107_4c40;
const MESSAGE_VALUE: u32 = 0x0101_62c0;
const MILLISECONDS_DOUBLE: u32 = 0x0101_7b70;
const MINUS_HALF: u32 = 0x0102_295c;
const MIN_BET: u32 = 0x011a_082c;
const MODEL: u32 = 0x011d_a9fc;
const MODEL_LOADER: u32 = 0x011c_3b3c;
const MODEL_ROTATION: u32 = 0x0101_ff38;
const MODEL_X: u32 = 0x0105_478c;
const MODEL_Y: u32 = 0x0107_678c;
const MORPHINE_COUNT_NAME: u32 = 0x0107_7654;
const MORPHINE_COUNT_TRAIT: u32 = 0x011d_ae90;
const MOUSE_AXIS: u32 = 0x00a2_39e0;
const MOVEMENT_CAP: u32 = 0x0101_7b78;
const NAME_FORMAT: u32 = 0x0101_2058;
const NEAR_SETTING: u32 = 0x0120_3144;
const NO_DATA_MESSAGE: u32 = 0x0107_6694;
const NO_SYMBOLS_MESSAGE: u32 = 0x0107_6700;
const NUMBERED_FORMAT: u32 = 0x0107_4c4c;
const NUMBER_IMAGE: u32 = 0x0107_4c6c;
const ONE: u32 = 0x0101_2070;
const ONE_DOUBLE: u32 = 0x0101_2070;
const OPTION_LIST_ADD_SLIDER: u32 = 0x007b_3ca0;
const PADDED_FORMAT: u32 = 0x0102_9ca8;
const PAGES: u32 = 0x60;
const PAGE_TEXT_ITEMS: u32 = 0x70;
const PAGE_TURN_SOUND: u32 = 0x0107_4ba0;
const PAIN_CHANGE_PER_SECOND: u32 = 0x0064_8e10;
const PAIN_SOUND_ONE: u32 = 0x0107_76b8;
const PAIN_SOUND_THREE: u32 = 0x0107_7698;
const PAIN_SOUND_TWO: u32 = 0x0107_76a8;
const PALETTE_TABLE: u32 = 0x011f_4a04;
const PAYOUT_ANIMATIONS: u32 = 0x140;
const SECOND_PAYOUT_SEQUENCE: u32 = 0x0107_6774;
const FIRST_PAYOUT_SEQUENCE: u32 = 0x0107_6780;
const PAYOUT_STEP: u32 = 0x0102_90b0;
const PC_TEXT: u32 = 0x0101_fd24;
const PERCENT_FORMAT: u32 = 0x0107_7674;
const PLATFORM_FORMAT: u32 = 0x0107_6c94;
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
const POINT2_SCALED: u32 = 0x0053_2fd0;
const POINT2_SCALE: u32 = 0x004a_4f40;
const POINTER: u32 = 0x011d_aa9c;
const POINTER_X: u32 = 0x0076_97f0;
const POINT_DIFFERENCE: u32 = 0x004e_8880;
const QUARTER: u32 = 0x0101_622c;
const RACE_SEX_MENU_ME: u32 = 0x011d_a634;
const REEL_ANIMATIONS: u32 = 0x148;
const REEL_FACE_FORMAT: u32 = 0x0107_681c;
const REEL_GEOMETRY: u32 = 0x108;
const RIGHT_REEL_MODEL_PATH: u32 = 0x0107_6524;
const MIDDLE_REEL_MODEL_PATH: u32 = 0x0107_6560;
const LEFT_REEL_MODEL_PATH: u32 = 0x0107_659c;
const REEL_RESULTS: u32 = 0xe8;
const REEL_START: u32 = 0xdc;
const REEL_TEXTURES: u32 = 0x114;
const REFERENCE_GET_INVENTORY_ITEM: u32 = 0x0057_6260;
const RENDERED_MENU_SETTING: u32 = 0x0040_8d60;
const RENDERED_MENU_SETTING_OBJECT: u32 = 0x011d_b620;
const RESULT_FORMAT: u32 = 0x0107_0d0c;
const RIGHT_NAME: u32 = 0x0104_843c;
const ROTATE_RATE_DOUBLE: u32 = 0x0107_5af0;
const ROTATE_WIDTH: u32 = 0x011d_a738;
const ROTATE_WIDTH_GUARD: u32 = 0x011d_a73c;
const ROTATION: u32 = 0x004a_0c90;
const CONTROLLER_SOURCE_RTTI: u32 = 0x011f_36bc;
const SAVED_PLAYER_FLAG: u32 = 0x011d_a688;
const SAVED_WORN_ITEMS: u32 = 0x011d_a638;
const SCREEN_TOLERANCE: u32 = 0x0107_18c0;
const SEQUENCE_BY_NAME: u32 = 0x0047_a520;
const SEQUENCE_LOOKUP: u32 = 0x0047_a520;
const SEQUENCE_UPDATE: u32 = 0x00a3_4ba0;
const CHIP_SETTING: u32 = 0x011d_3e08;
const SETTING_3528: u32 = 0x011d_3528;
const SETTING_FOR_CAPTION_A: u32 = 0x011d_35c4;
const SETTING_FOR_CAPTION_B: u32 = 0x011d_34b0;
const SETTING_FOR_CAPTION_C: u32 = 0x011d_1fec;
const SETTING_POPUP_A: u32 = 0x011d_34f8;
const SETTING_POPUP_B: u32 = 0x011d_3684;
const SET_ACTOR_BASE_VALUE: u32 = 0x0093_a7c0;
const SET_CURRENT_FOCUS_TARGET: u32 = 0x0071_5860;
const SET_CURSOR_POSITION: u32 = 0x0071_51b0;

const SET_ROTATION: u32 = 0x004b_c1f0;
const SET_TRANSLATE: u32 = 0x004b_c1f0;
const SEVENTY_FIVE_DOUBLE: u32 = 0x0107_31a8;
const SHAPE_ROWS: [ShapeRow; 87] = [
    (
        0xc,
        0x011d_1ecc,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 0
    (
        0xc,
        0x011d_3504,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 1
    (
        0xc,
        0x011d_3840,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 2
    (
        0x10,
        0x011d_4b34,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 3
    (
        0x10,
        0x011d_228c,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 4
    (0x14, 0, Float::Zero, Float::Zero), // 5
    (
        0x10,
        0x011d_32dc,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 6
    (0x14, 0, Float::Zero, Float::Zero), // 7
    (
        0x12,
        0x011d_46f0,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 8
    (
        0x12,
        0x011d_4714,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 9
    (0x14, 0, Float::Zero, Float::Zero), // 10
    (
        0x12,
        0x011d_3150,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 11
    (0x14, 0, Float::Zero, Float::Zero), // 12
    (
        0x12,
        0x011d_3a8c,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 13
    (0x14, 0, Float::Zero, Float::Zero), // 14
    (
        0xd,
        0x011d_4384,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 15
    (
        0xd,
        0x011d_4e88,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 16
    (0x14, 0, Float::Zero, Float::Zero), // 17
    (
        0xd,
        0x011d_49f0,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 18
    (0x14, 0, Float::Zero, Float::Zero), // 19
    (0x14, 0, Float::Zero, Float::Zero), // 20
    (
        0xa,
        0x011d_2ca0,
        Float::Global(0x0104_a494),
        Float::Global(0x0101_62c0),
    ), // 21
    (0x14, 0, Float::Zero, Float::Zero), // 22
    (
        0xa,
        0x011d_35a0,
        Float::Global(0x0104_a494),
        Float::Global(0x0101_62c0),
    ), // 23
    (
        0xb,
        0x011d_4e88,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 24
    (
        0xb,
        0x011d_3a8c,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 25
    (
        0xb,
        0x011d_3720,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 26
    (
        0x11,
        0x011d_240c,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 27
    (
        0x11,
        0x011d_2514,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 28
    (
        0x11,
        0x011d_2778,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 29
    (
        0x11,
        0x011d_32dc,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 30
    (0x14, 0, Float::Zero, Float::Zero), // 31
    (0x14, 0, Float::Zero, Float::Zero), // 32
    (0x14, 0, Float::Zero, Float::Zero), // 33
    (0x14, 0, Float::Zero, Float::Zero), // 34
    (
        0xf,
        0x011d_34a4,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 35
    (0x14, 0, Float::Zero, Float::Zero), // 36
    (0x14, 0, Float::Zero, Float::Zero), // 37
    (0x14, 0, Float::Zero, Float::Zero), // 38
    (
        0xf,
        0x011d_22e0,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 39
    (0x14, 0, Float::Zero, Float::Zero), // 40
    (
        0xe,
        0x011d_3660,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 41
    (0x14, 0, Float::Zero, Float::Zero), // 42
    (
        0xe,
        0x011d_4384,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 43
    (
        0xe,
        0x011d_2e44,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 44
    (
        0xe,
        0x011d_2dfc,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 45
    (0x14, 0, Float::Zero, Float::Zero), // 46
    (
        0xe,
        0x011d_4900,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 47
    (0x14, 0, Float::Zero, Float::Zero), // 48
    (
        0xe,
        0x011d_23e8,
        Float::Setting(0x011d_a6a4),
        Float::Global(0x0101_7718),
    ), // 49
    (0x14, 0, Float::Zero, Float::Zero), // 50
    (0x14, 0, Float::Zero, Float::Zero), // 51
    (0x14, 0, Float::Zero, Float::Zero), // 52
    (
        0xe,
        0x011d_32a0,
        Float::Setting(0x011d_a6a4),
        Float::Global(0x0101_7718),
    ), // 53
    (0x14, 0, Float::Zero, Float::Zero), // 54
    (0x14, 0, Float::Zero, Float::Zero), // 63
    (0x14, 0, Float::Zero, Float::Zero), // 64
    (0x14, 0, Float::Zero, Float::Zero), // 65
    (
        0x13,
        0x011d_2b80,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 66
    (0x14, 0, Float::Zero, Float::Zero), // 67
    (
        0x13,
        0x011d_3b80,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 68
    (
        0x13,
        0x011d_3078,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 69
    (0x14, 0, Float::Zero, Float::Zero), // 70
    (
        0x13,
        0x011d_4174,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 71
    (
        0x13,
        0x011d_2304,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 72
    (0x14, 0, Float::Zero, Float::Zero), // 73
    (0x14, 0, Float::Zero, Float::Zero), // 74
    (0x14, 0, Float::Zero, Float::Zero), // 75
    (0x14, 0, Float::Zero, Float::Zero), // 76
    (0x14, 0, Float::Zero, Float::Zero), // 77
    (0x14, 0, Float::Zero, Float::Zero), // 78
    (0x14, 0, Float::Zero, Float::Zero), // 79
    (0x14, 0, Float::Zero, Float::Zero), // 80
    (
        0x13,
        0x011d_4300,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 81
    (0x14, 0, Float::Zero, Float::Zero), // 82
    (0x14, 0, Float::Zero, Float::Zero), // 83
    (0x14, 0, Float::Zero, Float::Zero), // 84
    (
        0x13,
        0x011d_4c30,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 85
    (0x14, 0, Float::Zero, Float::Zero), // 86
    (0x14, 0, Float::Zero, Float::Zero), // 87
    (0x14, 0, Float::Zero, Float::Zero), // 88
    (0x14, 0, Float::Zero, Float::Zero), // 89
    (
        0x13,
        0x011d_4d20,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 90
    (
        0x13,
        0x011d_5104,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 91
    (
        0x13,
        0x011d_33e4,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 92
    (
        0x13,
        0x011d_2928,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 93
    (
        0x13,
        0x011d_5098,
        Float::Setting(0x011d_a6a4),
        Float::Setting(0x011d_a6dc),
    ), // 94
];
const SHOW_MESSAGE: u32 = 0x0070_52f0;
const SIXTY: u32 = 0x0101_2638;
const SKIN_HOLDER: u32 = 0x011d_ae5c;
const SKIN_ROOT_HOLDER: u32 = 0x011d_ade8;
const SLIDER_RELEASE: u32 = 0x007b_4b50;
const SLIDER_STEP_QUARTER: u32 = 0x0101_622c;
const SLOTS_CAMERA_VALUE: u32 = 0x0103_0ff4;
const SLOTS_GET_CONTROLLER: u32 = 0x00a5_c570;
const SLOTS_GET_SOUND_HANDLE_BY_NAME: u32 = 0x00ad_7550;
const SLOTS_MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
const SLOTS_ONE_DOUBLE: u32 = 0x0101_2070;
const SLOTS_SPRINTF_S: u32 = 0x0040_6d00;
const SLOTS_THOUSAND_DOUBLE: u32 = 0x0101_7b70;
const SLOTS_ZERO_DOUBLE: u32 = 0x0101_2060;
const SLOT_MENU: u32 = 0x011d_a9a4;
const SOUND_LOWER: u32 = 0x0107_6790;
const SOUND_LUCKY_LOSS: u32 = 0x0107_67c0;
const SOUND_MENU_OK: u32 = 0x0106_f380;
const SOUND_OPEN: u32 = 0x0107_6600;
const SOUND_PIPBOY_MODE: u32 = 0x0107_5b00;
const SOUND_REFUSE: u32 = 0x0102_5cc4;
const SOUND_SPIN: u32 = 0x0107_6808;
const SOUND_WIN_4: u32 = 0x0107_67f4;
const SOUND_WIN_5: u32 = 0x0107_67e4;
const SOUND_WIN_6: u32 = 0x0107_67d0;
const SPACE_STRING: u32 = 0x0102_0770;
const SPECIAL_BOOK_MENU: u32 = 0x011d_aa38;
const SPECIAL_BOOK_MENU_CLASS: u32 = 0x424;
const SPECIAL_FOCUS_SOUND: u32 = 0x0107_4798;
const SPECIAL_NUMBER_SOUND: u32 = 0x0107_47ac;
const SPIN_TIME: u32 = 0x011d_aa30;
const SPRINTF: u32 = 0x00ec_623a;
const SPRINTF_S: u32 = 0x0040_6d00;
const STATE: u32 = 0x48;
const STICK_SPEED_SETTING: u32 = 0x011d_8c5c;
const STIMPAK_COUNT_NAME: u32 = 0x0107_7664;
const STIMPAK_COUNT_TRAIT: u32 = 0x011d_ae94;
const SURGERY_GET_SOUND_HANDLE_BY_NAME: u32 = 0x00ad_7550;
const SURGERY_MENU_CLASS: u32 = 0x41e;
const SURGERY_MENU_ME: u32 = 0x011d_ada4;
const SURGERY_PLAYER: u32 = 0x011d_ea3c;
const SURGERY_SET_TRANSLATE: u32 = 0x004b_c1f0;
const SURGERY_ZERO_DOUBLE: u32 = 0x0101_2060;
const TENTH_DIVISOR: u32 = 0x0102_0758;
const TENTH_DOUBLE: u32 = 0x0101_ffa0;
const TEN_DOUBLE: u32 = 0x0102_0758;
const TERMINALS_PATH: u32 = 0x0107_6cc0;
const TES_OBJECT: u32 = 0x011d_ea10;
const TEXTURES: u32 = 0x011d_ea10;
const TEXTURE_FOLDER: u32 = 0x0101_d7fc;
const TEXTURE_FORMAT: u32 = 0x0101_996c;
const TEXTURE_LOADER: u32 = 0x011d_ea10;
const TEXTURE_PATH_FORMAT: u32 = 0x0106_57f8;
const THIRTY: u32 = 0x0101_db88;
const THOUSAND: u32 = 0x0101_3974;
const THOUSAND_DOUBLE: u32 = 0x0101_7b70;
const TICKS: u32 = 0x0103_56c0;
const TILES: u32 = 0xa0;
const TILE_CHILD_BY_NAME: u32 = 0x00a0_8b20;
const TILE_VALUE_SET_FLOAT: u32 = 0x00a0_a270;
const TIMER: u32 = 0x011f_6394;
const TOOL_TRAITS: [(u32, u32); 8] = [
    (0x0107_7754, 0x011d_aeb8),
    (0x0107_7740, 0x011d_aeb4),
    (0x0107_7730, 0x011d_aeb0),
    (0x0107_7720, 0x011d_aeac),
    (0x0107_7714, 0x011d_aea8),
    (0x0107_7708, 0x011d_aea4),
    (0x0107_76f4, 0x011d_aea0),
    (0x0107_76e0, 0x011d_ae9c),
];
const TOOL_TRAIT_GUARD: u32 = 0x011d_aebc;
const TABLE_TRAIT: u32 = 0x011d_a998;
const LABEL_TRAIT: u32 = 0x011d_a99c;
const WOUND_TRAIT: u32 = 0x011d_ad9c;
const TRAIT_0X1004: u32 = 0x0000_1004;
const TRAIT_0X1772: u32 = 0x0000_1772;
const TRAIT_STRING: u32 = 0x0000_0fc4;
const TRAIT_VISIBLE: u32 = 0x0000_0fa3;
const TRAIT_WIDTH: u32 = 0x0000_0fb1;
const TURNED_FORWARD: u32 = 0x011a_0854;
const TWENTY: u32 = 0x0101_7868;
const TWENTY_FIVE_DOUBLE: u32 = 0x0104_f2f0;
const TWO_DOUBLE: u32 = 0x0101_1590;
const TWO_PI_DOUBLE: u32 = 0x0101_ff48;
const CONTROLLER_CLASS: u32 = 0x011f_36bc;
const UNNAMED_FORMAT: u32 = 0x0107_65f0;
const VALUE_102_DOUBLE: u32 = 0x0107_04e8;
const VALUE_6006_DOUBLE: u32 = 0x0107_04f0;
const VALUE_TRAIT_NAME: u32 = 0x0106_ed18;
const VIEWPORT: u32 = 0x011a_d840;
const VIEWPORT_BOTTOM: u32 = 0x011a_d84c;
const VIEWPORT_FLAG: u32 = 0x011f_9426;
const VIEWPORT_TOP: u32 = 0x011a_d848;
const VIEWPORT_WIDTH: u32 = 0x011f_9434;
const WHEEL_ZOOM_STEP: u32 = 0x0107_5aec;
const WHEEL_ZOOM_STEP_BACK: u32 = 0x0105_559c;
const WIDTH: u32 = 0x011f_9434;
const WINDOWED: u32 = 0x011f_9426;
const WOBBLE_RATE: u32 = 0x0107_76c8;
const WON_FORMAT: u32 = 0x0107_0d8c;
const WON_ICON: u32 = 0x0103_a830;
const XBOX_TEXT: u32 = 0x0101_fd1c;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const ZOOM_RATE_DOUBLE: u32 = 0x0107_5af8;

fn activate(e: &mut Engine, this: Ptr<SlotMachineMenu>, sequence: u32) {
    let manager = e.get(this, SlotMachineMenu::pSlotAnimManager);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_aab0, crate::forms::components::bgsopencloseform_invoke_sequence_activate(e, crate::word_as(manager), crate::word_as(sequence), 0u8, 0u8, crate::word_as(1.0f32.to_bits()), crate::word_as(0.0f32.to_bits()), 0u32); words manager, sequence, 0u32, 0u32, 1.0f32.to_bits(), 0.0f32.to_bits(), 0u32);
}

fn activate_on(e: &mut Engine, manager: u32, sequence: u32) {
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_aab0, crate::forms::components::bgsopencloseform_invoke_sequence_activate(e, crate::word_as(manager), crate::word_as(sequence), 0u8, 1u8, crate::word_as(1.0f32.to_bits()), crate::word_as(0.0f32.to_bits()), 0u32); words manager, sequence, 0u32, 1u32, 1.0f32.to_bits(), 0.0f32.to_bits(), 0u32);
}

fn add_book_light(e: &mut Engine, distance: u32) {
    let size = if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
        e.site(0x007c_6f86, &[]).unwrap_or(0xfc)
    } else {
        0xfc
    };
    let memory = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(size))
    );
    let light = if memory != 0 {
        engine_core::typed_call!(
            crate::geometry::FAMILY,
            0x00a7_d670,
            crate::geometry::nimain_objects::point_light_construct(e, crate::word_as(memory))
        )
        .addr()
    } else {
        0
    };
    let colour = x87_quiet_bits(e.mem.u32(LIGHT_COLOUR));
    let zero = 0.0f32.to_bits();
    for (setter, point) in [
        (LIGHT_AMBIENT, [zero, zero, zero]),
        (LIGHT_DIFFUSE, [colour, colour, colour]),
        (LIGHT_POSITION, [x87_quiet_bits(distance), zero, zero]),
    ] {
        e.with_stack(0xc, |e, local| {
            let made = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, local, point[0], point[1], point[2])
            );
            match setter {
                LIGHT_AMBIENT => engine_core::typed_call!(
                    crate::animation::FAMILY,
                    0x0044_0460,
                    crate::animation::bone::set_translate(e, crate::word_as(light), Ptr::new(made))
                ),
                LIGHT_DIFFUSE => engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x004b_c2e0,
                    crate::game_update::cell_frame::light_set_color(e, crate::word_as(light), made)
                ),
                _ => {
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0050_dd50, crate::forms::file_records::update_after_change(e, crate::word_as(light), crate::word_as(made)); words light, made);
                }
            }
        });
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_dd20,
        crate::forms::methods::update_after_change(
            e,
            crate::word_as(light),
            crate::word_as(1.0f32.to_bits())
        )
    );
    place_at_origin(e, |_| light);
    let scene = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 1u32)
    );
    e.vcall(scene, 0xdc, &args![light, 1u32]);
    let scene = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 1u32)
    );
    engine_core::typed_call!(crate::scene_node::FAMILY, 0x00b5_c940, crate::scene_node::lists::add_light(e, crate::word_as(scene), crate::word_as(light), 0u8); words scene, light, 0u32);
}

fn add_face_slider(
    e: &mut Engine,
    this: Ptr<RaceSexMenu>,
    entry: u32,
    value: f32,
    slider_id: u32,
    data: u32,
) {
    let lower = e.mem.f32(entry + 8);
    let upper = e.mem.f32(entry + 0xc);
    let capped = engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_ebd0,
        crate::draw_f::helpers::float_min(e, crate::word_as(value), crate::word_as(upper))
    );
    let value = engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, crate::word_as(capped), crate::word_as(lower))
    );
    let step = x87_copy_f32(e, SLIDER_STEP_QUARTER);
    let ten: f64 = e.global(TENTH_DIVISOR);

    let scaled = |value: f32| x87_mul(x87_load32(value.to_bits()), ten);
    let value_scaled = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, scaled(value))
    ))
    .i32();
    let upper_scaled = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, scaled(upper))
    ))
    .i32();
    let lower_scaled = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, scaled(lower))
    ))
    .i32();
    let text = e.mem.u32(entry + 4);
    let list_index = e.mem.u32(entry);
    let list = e.mem.u32(this.addr() + 0x28 + 4 * list_index);
    let option = e
        .call(
            OPTION_LIST_ADD_SLIDER,
            &args![
                list,
                text,
                slider_id,
                lower_scaled,
                upper_scaled,
                value_scaled,
                step
            ],
        )
        .u32();
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007b_3810,
        crate::interface::methods::racesexmenu_invoke_set_string_trait(
            e,
            crate::word_as(Ptr::<()>::new(option)),
            crate::word_as(SPACE_STRING)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_3550,
        crate::cell_refs::extra_list::set_next(e, crate::word_as(option), crate::word_as(data))
    );
}

fn animation_sequence(e: &mut Engine, this: Ptr, manager: u32, local: u32) -> u32 {
    let name = match e.mem.u32(this.addr() + 0x28) {
        1 => FORWARD_NAME,
        2 => RIGHT_NAME,
        3 => LEFT_NAME,
        _ => return 0,
    };
    let fixed = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_8170,
        crate::cell_refs::methods::fixed_string_construct(
            e,
            crate::word_as(local),
            crate::word_as(name)
        )
    )
    .addr();
    let sequence = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_a520,
        crate::forms::bgsopencloseform::fn_0047a520(
            e,
            crate::word_as(manager),
            crate::word_as(fixed)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_81b0,
        crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(local))
    );
    sequence
}

fn array_item(e: &mut Engine, array: u32, index: u32) -> u32 {
    let slot = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_7ad0,
        crate::pathing::search::element(e, crate::word_as(array), crate::word_as(index))
    );
    e.mem.u32(slot)
}

fn book(e: &Engine) -> u32 {
    e.global(SPECIAL_BOOK_MENU)
}

fn book_child(e: &mut Engine, name: u32) -> u32 {
    with_fixed_string(e, name, |e, string| {
        let geometry = e.mem.u32(book(e) + BOOK_GEOMETRY);
        e.vcall(geometry, 0x9c, &args![string]).u32()
    })
}

fn book_play_sound(e: &mut Engine, name: u32) {
    e.with_stack(0xc, |e, local| {
        let audio = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        let handle = e
            .call(
                AUDIO_GET_SOUND_HANDLE_BY_NAME,
                &args![audio, local, name, 0x121u32],
            )
            .u32();
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(local))
        );
    });
}

fn book_points_used(e: &mut Engine) -> u32 {
    let this = Ptr::<()>::new(book(e));
    e.inline_helper()
        .call(0x0079_4d80, &engine_core::args![this])
        .u32()
}

fn build_step(e: &mut Engine, this: u32, ebp: u32, step: Build) {
    let make = |e: &mut Engine, size: u32, builder: &dyn Fn(&mut Engine, u32) -> u32| {
        let memory = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(size))
        )
        .addr();
        if memory != 0 {
            builder(e, memory)
        } else {
            0
        }
    };
    match step {
        Build::Button(click, refresh, name, slot) => {
            let made = make(e, 0x14, &|e, memory| {
                typed_call!(crate::interface::FAMILY, 0x007c_a080, crate::interface::character_menus::create_book_button(e, Ptr::new(memory), click, refresh, name); inline).addr()
            });
            e.mem.set_u32(local(ebp, slot), made);
        }
        Build::Text(callback, first, second, value, slot) => {
            let made = make(e, 0x18, &|e, memory| {
                typed_call!(crate::interface::FAMILY, 0x007c_a2c0, crate::interface::character_menus::create_text_item(e, Ptr::new(memory), callback, first, second, value); inline).addr()
            });
            e.mem.set_u32(local(ebp, slot), made);
        }
        Build::Value(click, refresh, name, value, slot) => {
            let made = make(e, 0x28, &|e, memory| {
                // The inline caller supplies two consecutive words of the variable argument list.
                let first = e.mem.u32(local(ebp, -0x14));
                let second = e.mem.u32(local(ebp, -0x4c));
                let pair = u64::from(first) | (u64::from(second) << 32);
                typed_call!(crate::interface::FAMILY, 0x007c_a200, crate::interface::character_menus::build_actor_value_button(e,memory,click,refresh,name,value,2,pair); inline)
            });
            e.mem.set_u32(local(ebp, slot), made);
        }
        Build::Copy(target, source) => {
            let value = e.mem.u32(local(ebp, source));
            e.mem.set_u32(local(ebp, target), value);
        }
        Build::Add(offset, slot) => {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x007c_b2e0,
                crate::ai::components::hitdata_update_array_reserve_slot(
                    e,
                    crate::word_as(this.wrapping_add(offset)),
                    crate::word_as(local(ebp, slot))
                )
            );
        }
    }
}

fn casino_model_path(e: &mut Engine, index: u32) -> u32 {
    let casino = e.global::<u32>(CASINO);
    let model = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_4e00,
        crate::forms::methods::get_shift(e, crate::word_as(casino), crate::word_as(index))
    );
    e.vcall(model, 0x14, &args![]).u32()
}

fn change_value(
    e: &mut Engine,
    this: Ptr,
    index: impl Fn(&mut Engine) -> u32,
    value: i32,
    increase: bool,
) {
    if increase {
        if (e
            .inline_helper()
            .call(0x0079_4d80, &engine_core::args![this])
            .u32() as i32)
            < e.mem.i32(this.addr() + AVAILABLE_POINTS)
        {
            let changed = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004a_8f20,
                crate::forms::methods::object_get_2(
                    e,
                    crate::word_as(value.wrapping_add(1)),
                    crate::word_as(10u32)
                )
            ))
            .u32();
            let index = index(e);
            let player = e.mem.u32(BOOK_PLAYER);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0093_a7c0,
                crate::ai::player_character::player_character_set_actor_base_value(
                    e,
                    crate::word_as(player),
                    crate::word_as(index),
                    crate::word_as(changed)
                )
            );
        }
    } else {
        let changed = super::bits(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0064_7b70,
            crate::forms::methods::object_get_3(e, crate::word_as(value.wrapping_sub(1)), 1i32)
        ));
        let index = index(e);
        let player = e.mem.u32(BOOK_PLAYER);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0093_a7c0,
            crate::ai::player_character::player_character_set_actor_base_value(
                e,
                crate::word_as(player),
                crate::word_as(index),
                crate::word_as(changed)
            )
        );
    }
}

fn child_named(e: &mut Engine, child: u32, name: u32) -> bool {
    let length = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_a670,
        crate::forms::debug_string::text_length(e, crate::word_as(name))
    );
    let object = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3f40,
        crate::extra_data::records::plane_center(e, crate::word_as(child))
    );
    let hash = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b1b0,
        crate::dispatch::forward::modelloader_forward(e, crate::word_as(object))
    );
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_64f0,
        crate::game_update::tes_helpers::strnicmp(
            e,
            crate::word_as(hash),
            crate::word_as(name),
            crate::word_as(length)
        )
    ))
    .u32()
        == 0
}

fn close_wound(e: &mut Engine, this: Ptr, wound: u32, cursor: u32) {
    let base = this.addr();
    let list = e.mem.u32(wound);
    let first_record = node_item(e, list);
    let list = e.mem.u32(wound);
    let second_node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list));
    let second_record = node_item(e, second_node);
    let list = e.mem.u32(wound);
    let first_record_again = node_item(e, list);
    let list = e.mem.u32(wound);
    let second_node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list));
    let second_record_again = node_item(e, second_node);
    let sequences = [e.mem.u32(first_record), e.mem.u32(second_record)];
    let records = [first_record_again, second_record_again];
    let mut phases = [0u32; 2];
    for (phase, &sequence) in phases.iter_mut().zip(sequences.iter()) {
        let value = engine_core::typed_call!(crate::forms::FAMILY, 0x0050_8120, crate::forms::fields::read_f32_at_34(e, crate::word_as(sequence)); registers sequence).f64();
        *phase = x87_store32(value);
    }
    if e.mem.u32(base + 0x8c) == 0 {
        let now = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(CLOCK))
        );
        e.mem.set_u32(base + 0x8c, now);
    } else {
        for (k, rate) in [FIRST_CLOSING_RATE, SECOND_CLOSING_RATE].iter().enumerate() {
            let sequence = sequences[k];
            let length = engine_core::typed_call!(crate::forms::FAMILY, 0x0050_8100, crate::forms::fields::read_f32_at_30(e, crate::word_as(sequence)); registers sequence).f64();
            let start = engine_core::typed_call!(crate::interface::FAMILY, 0x0075_9450, crate::interface::fields::computersmenu_read_f32_at_2c(e, crate::word_as(sequence)); registers sequence).f64();
            let left = x87_store32(x87_sub(length, start));
            let size = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0040_8840,
                crate::pathing::point::abs(e, f32::from_bits(x87_quiet_bits(left)))
            ))
            .f64();
            let speed = x87_mul(size, e.global::<f64>(*rate));
            let since = milliseconds_since(e, e.mem.u32(base + 0x8c));
            let step = x87_mul(x87_div(since, e.global::<f64>(TICKS)), speed);
            phases[k] = x87_store32(x87_sub(x87_m32(phases[k]), step));
        }
    }
    for k in 0..2 {
        engine_core::typed_call!(crate::animation::FAMILY, 0x00a3_28b0, crate::animation::sequence_update::set_phase(e, crate::word_as(sequences[k]), crate::word_as(x87_quiet_bits(phases[k])), 1u8); words sequences[k], x87_quiet_bits(phases[k]), 1u32);
        e.mem.set_u32(records[k] + 8, x87_quiet_bits(phases[k]));
    }

    e.with_stack(0xc, |e, data| {
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(data), crate::word_as(x87_store32(0.0)), 1u8, 0u8); words data, x87_store32(0.0), 1u32, 0u32);
        let limb = e.mem.u32(wound + 4);
        let me = e.global::<u32>(SURGERY_MENU_ME);
        let skin = limb_skin(e, this, me, limb);
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(skin), crate::word_as(data)));
    });
    let me = e.global::<u32>(SURGERY_MENU_ME);
    if e.mem.u32(me + 0xe8) != 0 {
        let mean = x87_div(
            x87_add(x87_load32(phases[0]), x87_m32(phases[1])),
            e.global::<f64>(TWO_DOUBLE),
        );

        if mean < e.global::<f64>(TENTH_DOUBLE) {
            let (x, y) = (e.mem.u32(cursor), e.mem.u32(cursor + 4));
            typed_call!(crate::interface::FAMILY, 0x007e_5ff0, crate::interface::character_menus::surgery_menu_place_decal(e, this, f32::from_bits(x), f32::from_bits(y), 1); inline);
        }
    }
}

fn deactivate(e: &mut Engine, this: Ptr<SlotMachineMenu>, sequence: u32) {
    let manager = e.get(this, SlotMachineMenu::pSlotAnimManager);
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0047_b220,
        crate::game_update::cell_frame::manager_finish_sequence(
            e,
            crate::word_as(manager),
            crate::word_as(sequence),
            crate::word_as(0.0f32.to_bits())
        )
    );
}

fn first_extra(e: &mut Engine, entry: u32) -> u32 {
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry)) != 0 {
        let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
        node_item(e, list)
    } else {
        0
    }
}

fn draw_reel_scene(e: &mut Engine) {
    let object = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_48c0,
        crate::interface::methods::interfacemanager_invoke_object_is_kind(
            e,
            crate::word_as(object),
            0u32,
            4u32
        )
    );
    let source = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    );
    let accumulator = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_80e0,
        crate::ai::operations::dialogue_package_get_target_of_conversation(
            e,
            crate::word_as(source)
        )
    )
    .addr();
    engine_core::typed_call!(
        crate::culling::FAMILY,
        0x00c4_f270,
        crate::culling::bscullingprocess::fn_00c4f270(
            e,
            crate::word_as(accumulator),
            crate::word_as(1u32)
        )
    );
    let camera = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, MENU_CAMERA));
    let value = x87_quiet_bits(e.global::<u32>(SLOTS_CAMERA_VALUE));
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_9d50,
        crate::interface::interface_cpp_p3::fn_00709d50(
            e,
            crate::word_as(camera),
            crate::word_as(value)
        )
    );
    let interface = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    let target = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_d640,
        crate::interface::operations::ni_pointer_get_offset(e, crate::word_as(interface))
    );
    e.with_stack(4, |e, local| {
        engine_core::typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(local), crate::word_as(target)));
        let pointer = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, local));
        engine_core::typed_call!(crate::scene::FAMILY, 0x004a_0fd0, crate::scene::frame::set_accumulator(e, crate::word_as(accumulator), crate::word_as(pointer)));
        let scene = if camera != 0 {
            camera
        } else {
            engine_core::typed_call!(crate::multibound::FAMILY, 0x0066_29f0, crate::multibound::getters::multibound_of(e, crate::word_as(source)))
        };
        let node = engine_core::typed_call!(crate::multibound::FAMILY, 0x0045_0b80, crate::multibound::getters::shadow_scene_node(e, 1u32));
        engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_bee0, crate::shader::shader_util::accumulate_scene(e, crate::word_as(scene), crate::word_as(node), crate::word_as(accumulator)));
        let pointer = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, local));
        engine_core::typed_call!(crate::draw::FAMILY, 0x00b6_c0d0, crate::draw::drivers::scene_draw(e, crate::word_as(scene), crate::word_as(pointer)); words scene, pointer; unused 0u32);
        engine_core::typed_call!(crate::scene::FAMILY, 0x004a_0fd0, crate::scene::frame::set_accumulator(e, crate::word_as(accumulator), engine_core::Ptr::new(0)));
        engine_core::typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(local), engine_core::Ptr::new(0)));
        engine_core::typed_call!(crate::culling::FAMILY, 0x00c4_f2d0, crate::culling::bscullingprocess::fn_00c4f2d0(e,crate::word_as(accumulator)));
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(local)));
    });
}

fn draw_book_scene(e: &mut Engine) {
    if e.global::<u32>(SPECIAL_BOOK_MENU) == 0 {
        return;
    }
    if typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, CAMERA_POINTER)
    ) == 0
    {
        return;
    }
    let renderer = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_48c0,
        crate::interface::methods::interfacemanager_invoke_object_is_kind(
            e,
            crate::word_as(renderer),
            0u32,
            4u32
        )
    );
    let scene = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    );
    let culler = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_80e0,
        crate::ai::operations::dialogue_package_get_target_of_conversation(
            e,
            crate::word_as(scene)
        )
    )
    .addr();
    engine_core::typed_call!(
        crate::culling::FAMILY,
        0x00c4_f270,
        crate::culling::bscullingprocess::fn_00c4f270(
            e,
            crate::word_as(culler),
            crate::word_as(1u32)
        )
    );
    let camera = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, CAMERA_POINTER)
    );
    let value = x87_quiet_bits(e.global::<u32>(BOOK_CAMERA_VALUE));
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_9d50,
        crate::interface::interface_cpp_p3::fn_00709d50(
            e,
            crate::word_as(camera),
            crate::word_as(value)
        )
    );
    let manager = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    let object = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_d640,
        crate::interface::operations::ni_pointer_get_offset(e, crate::word_as(manager))
    );
    e.with_stack(4, |e, held| {
        engine_core::typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(held), crate::word_as(object)));
        let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, held));
        engine_core::typed_call!(crate::scene::FAMILY, 0x004a_0fd0, crate::scene::frame::set_accumulator(e, crate::word_as(culler), crate::word_as(object)));
        let accumulator = engine_core::typed_call!(crate::multibound::FAMILY, 0x0045_0b80, crate::multibound::getters::shadow_scene_node(e, 1u32));
        engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_bee0, crate::shader::shader_util::accumulate_scene(e, crate::word_as(camera), crate::word_as(accumulator), crate::word_as(culler)));
        let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, held));
        engine_core::typed_call!(crate::draw::FAMILY, 0x00b6_c0d0, crate::draw::drivers::scene_draw(e, crate::word_as(camera), crate::word_as(object)); words camera, object; unused 0u32);
        engine_core::typed_call!(crate::scene::FAMILY, 0x004a_0fd0, crate::scene::frame::set_accumulator(e, crate::word_as(culler), engine_core::Ptr::new(0)));
        engine_core::typed_call!(crate::culling::FAMILY, 0x00c4_f2d0, crate::culling::bscullingprocess::fn_00c4f2d0(e,crate::word_as(culler)));
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(held)));
    });
}

fn draw_surgery_scene(e: &mut Engine) {
    if typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, SKIN_ROOT_HOLDER)
    ) == 0
        || typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, SKIN_HOLDER)) == 0
    {
        return;
    }
    let renderer = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_48c0,
        crate::interface::methods::interfacemanager_invoke_object_is_kind(
            e,
            crate::word_as(renderer),
            0u32,
            4u32
        )
    );
    let object = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    );
    let culler = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_80e0,
        crate::ai::operations::dialogue_package_get_target_of_conversation(
            e,
            crate::word_as(object)
        )
    )
    .addr();
    engine_core::typed_call!(
        crate::culling::FAMILY,
        0x00c4_f270,
        crate::culling::bscullingprocess::fn_00c4f270(
            e,
            crate::word_as(culler),
            crate::word_as(1u32)
        )
    );
    let camera = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, CAMERA_HOLDER));
    let value = x87_quiet_bits(e.global::<u32>(CAMERA_VALUE));
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_9d50,
        crate::interface::interface_cpp_p3::fn_00709d50(
            e,
            crate::word_as(camera),
            crate::word_as(value)
        )
    );
    let scene = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 1u32)
    );
    let manager = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    let texture = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_d640,
        crate::interface::operations::ni_pointer_get_offset(e, crate::word_as(manager))
    );

    e.with_stack(4, |e, pointer| {
        engine_core::typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(pointer), crate::word_as(texture)));
        let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
        engine_core::typed_call!(crate::scene::FAMILY, 0x004a_0fd0, crate::scene::frame::set_accumulator(e, crate::word_as(culler), crate::word_as(held)));
        engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_bee0, crate::shader::shader_util::accumulate_scene(e, crate::word_as(camera), crate::word_as(scene), crate::word_as(culler)));
        let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
        engine_core::typed_call!(crate::draw::FAMILY, 0x00b6_c0d0, crate::draw::drivers::scene_draw(e, crate::word_as(camera), crate::word_as(held)); words camera, held; unused 0u32);
        let skin = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, SKIN_HOLDER)
        );
        engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(skin), 0u8); words skin, 0u32);
        let scene = engine_core::typed_call!(crate::multibound::FAMILY, 0x0045_0b80, crate::multibound::getters::shadow_scene_node(e, 3u32));
        engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_bee0, crate::shader::shader_util::accumulate_scene(e, crate::word_as(camera), crate::word_as(scene), crate::word_as(culler)));
        let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
        engine_core::typed_call!(crate::draw::FAMILY, 0x00b6_c0d0, crate::draw::drivers::scene_draw(e, crate::word_as(camera), crate::word_as(held)); words camera, held; unused 0u32);
        engine_core::typed_call!(crate::scene::FAMILY, 0x004a_0fd0, crate::scene::frame::set_accumulator(e, crate::word_as(culler), engine_core::Ptr::new(0)));
        engine_core::typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(pointer), engine_core::Ptr::new(0)));
        engine_core::typed_call!(crate::culling::FAMILY, 0x00c4_f2d0, crate::culling::bscullingprocess::fn_00c4f2d0(e,crate::word_as(culler)));
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(pointer)));
    });
}

fn frame_object(e: &mut Engine, this: Ptr, name: u32, local: u32) -> u32 {
    let fixed = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_8170,
        crate::cell_refs::methods::fixed_string_construct(
            e,
            crate::word_as(local),
            crate::word_as(name)
        )
    )
    .addr();
    let frame = e.mem.u32(this.addr() + 0xe0);
    let object = e.vcall(frame, 0x9c, &args![fixed]).u32();
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_81b0,
        crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(local))
    );
    object
}

fn gamepad_to_list(e: &mut Engine, this: Ptr<RaceSexMenu>, button: i32) -> bool {
    let index = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_cc00,
        crate::interface::stats_menu::fn_007dcc00(e, crate::word_as(this))
    ))
    .u32();
    let list = option_list(e, this.addr(), index);
    engine_core::typed_call!(
        super::FAMILY,
        0x007b_4260,
        super::option_list::navigate(e, list, button)
    )
}

fn hide_message_after_a_second(e: &mut Engine, this: Ptr<SlotMachineMenu>) {
    let one: f64 = e.global(SLOTS_ONE_DOUBLE);
    if spin_time(e) > one {
        let message = e.mem.u32(this.addr() + 0xc4);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(message),
                crate::word_as(0xfa3u32),
                crate::word_as(0u32)
            )
        );
    }
}

fn idle_betting(e: &mut Engine, this: Ptr<SlotMachineMenu>) {
    hide_message_after_a_second(e, this);
    if e.get(this, SlotMachineMenu::iChipCount) < e.get(this, SlotMachineMenu::iCurrentBet) {
        e.set(this, SlotMachineMenu::iCurrentBet, 1);
        show_number(e, TILES, 1);
    }
    if e.get(this, SlotMachineMenu::iChipCount) == 0 {
        let text = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, 0x011d_2424u32)
        );
        refuse_with(e, text);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007c_2420,
            crate::interface::components::slotmachinemenu_initialize_globals(e)
        );
    }
}

fn idle_closing(e: &mut Engine, this: Ptr<SlotMachineMenu>) {
    if crate::forms::unplaced_a_005::read_word_24(e, this) == 2 {
        return;
    }
    let fade = x87_quiet_bits(e.global::<u32>(CURSOR_FADE));
    set_cursor_fade(e, fade);
    let root = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(root),
            crate::word_as(0x1772u32),
            crate::word_as(1u32)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_d910,
        crate::dispatch::menu_archive::start_fade_out(e, crate::word_as(this))
    );
    let casino = e.global::<u32>(CASINO);
    let item = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0073_16d0,
        crate::interface::interface_ranges::fn_007316d0(e, crate::word_as(casino))
    );
    let player = e.global::<u32>(PLAYER_CHARACTER);
    let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0057_5610,
        crate::ai::actor_core::item_count_in_container(
            e,
            crate::word_as(player),
            crate::word_as(item)
        )
    ))
    .i32();
    let difference = e.get(this, SlotMachineMenu::iChipCount).wrapping_sub(count);
    if difference < 0 {
        let casino = e.global::<u32>(CASINO);
        let item = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0073_16d0,
            crate::interface::interface_ranges::fn_007316d0(e, crate::word_as(casino))
        );
        let player = e.global::<u32>(PLAYER_CHARACTER);
        e.vcall(
            player,
            0x17c,
            &args![
                item,
                0u32,
                difference.wrapping_neg() as u32,
                0u32,
                0u32,
                0u32,
                0u32,
                0u32,
                1u32,
                0u32
            ],
        );
        e.with_stack(8, |e, text| {
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_37b0,
                crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(text))
            );
            let last = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, 0x011d_3db4u32)
            );
            let middle = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, 0x011d_3114u32)
            );
            let casino = e.global::<u32>(CASINO);
            let item = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0073_16d0,
                crate::interface::interface_ranges::fn_007316d0(e, crate::word_as(casino))
            );
            let name = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_2720,
                crate::forms::methods::tes_full_name_get_full_name(e, crate::word_as(item))
            )
            .addr();
            engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![text.addr(), LOST_FORMAT, difference.wrapping_neg() as u32, name, middle, last]); words text.addr(), LOST_FORMAT, difference.wrapping_neg() as u32, name, middle, last);
            let casino = e.global::<u32>(CASINO);
            let item = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0073_16d0,
                crate::interface::interface_ranges::fn_007316d0(e, crate::word_as(casino))
            );
            let player = e.global::<u32>(PLAYER_CHARACTER);
            let sound = e
                .call(GET_PICK_UP_SOUND_NAME, &args![player, item, 1u32, 0u32])
                .u32();
            let chars = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text));
            show_message(e, chars, LOST_ICON, sound);
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_37d0,
                crate::magic::lifecycle::destruct(e, crate::word_as(text))
            );
        });
    } else if difference > 0 {
        e.with_stack(0xc, |e, container| {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_1610,
                crate::forms::lifecycle::tes_container_tes_container(e, crate::word_as(container))
            );
            let casino = e.global::<u32>(CASINO);
            let item = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0073_16d0,
                crate::interface::interface_ranges::fn_007316d0(e, crate::word_as(casino))
            );
            let arg0 = difference as u32;
            engine_core::typed_call!(crate::forms::FAMILY, 0x0048_18e0, crate::forms::actor_inventory::merge_container_item(e, crate::word_as(container), crate::word_as(item), crate::word_as(arg0), crate::word_as(0u32)); registers container, item, arg0, 0u32);
            let casino = e.global::<u32>(CASINO);
            let limit = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0073_7e30,
                crate::interface::blackjack_menu::fn_00737e30(e, crate::word_as(casino))
            ))
            .i32();
            let data = e.global::<u32>(CASINO_DATA);
            if (e.mem.u32(data.wrapping_add(4)) as i32) < limit {
                let player = e.global::<u32>(PLAYER_CHARACTER);
                engine_core::typed_call!(crate::forms::FAMILY, 0x0048_21a0, crate::forms::actor_inventory::give_items(e, crate::word_as(container), crate::word_as(player), crate::word_as(0u32)); registers container, player, 0u32);
            } else {
                let player = e.global::<u32>(PLAYER_CHARACTER);
                engine_core::typed_call!(crate::forms::FAMILY, 0x0048_21a0, crate::forms::actor_inventory::give_items(e, crate::word_as(container), crate::word_as(player), crate::word_as(1u32)); registers container, player, 1u32);
                e.with_stack(8, |e, text| {
                    engine_core::typed_call!(
                        crate::magic::FAMILY,
                        0x0040_37b0,
                        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(text))
                    );
                    let last = engine_core::typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3df0,
                        crate::game_update::readers::setting_string(e, 0x011d_3abcu32)
                    );
                    let fourth = engine_core::typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3df0,
                        crate::game_update::readers::setting_string(e, 0x011d_4e7cu32)
                    );
                    let third = engine_core::typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3df0,
                        crate::game_update::readers::setting_string(e, 0x011d_3114u32)
                    );
                    let casino = e.global::<u32>(CASINO);
                    let item = engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x0073_16d0,
                        crate::interface::interface_ranges::fn_007316d0(e, crate::word_as(casino))
                    );
                    let name = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0048_2720,
                        crate::forms::methods::tes_full_name_get_full_name(e, crate::word_as(item))
                    )
                    .addr();
                    engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![text.addr(), WON_FORMAT, difference as u32, name, third, fourth, last]); words text.addr(), WON_FORMAT, difference as u32, name, third, fourth, last);
                    let casino = e.global::<u32>(CASINO);
                    let item = engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x0073_16d0,
                        crate::interface::interface_ranges::fn_007316d0(e, crate::word_as(casino))
                    );
                    let player = e.global::<u32>(PLAYER_CHARACTER);
                    let sound = e
                        .call(GET_PICK_UP_SOUND_NAME, &args![player, item, 1u32, 0u32])
                        .u32();
                    let chars = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text));
                    show_message(e, chars, WON_ICON, sound);
                    engine_core::typed_call!(
                        crate::magic::FAMILY,
                        0x0040_37d0,
                        crate::magic::lifecycle::destruct(e, crate::word_as(text))
                    );
                });
            }
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_1680,
                crate::forms::operations::tescontainer_destruct(e, crate::word_as(container))
            );
        });
    }
    if e.get(this, SlotMachineMenu::bRunScriptOnExit) {
        let casino = e.global::<u32>(CASINO);
        let script = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_4e40,
            crate::forms::lifecycle::query_lookup_form(e, crate::word_as(casino))
        );
        if script != 0 {
            engine_core::typed_call!(crate::scripts::FAMILY, 0x0060_c9c0, crate::scripts::quest::fn_0060c9c0(e, crate::word_as(script), 1u8); words script, 1u32);
        }
    }
}

fn idle_coins(e: &mut Engine, this: Ptr<SlotMachineMenu>) {
    let coin = e.get(this, SlotMachineMenu::pSlotCoinAnim);
    if coin == 0 {
        e.set(this, SlotMachineMenu::eSlotState, 6);
        return;
    }
    activate(e, this, coin);
    let lever = e.get(this, SlotMachineMenu::pSlotLeverAnim);
    if lever != 0 {
        deactivate(e, this, lever);
    }
    translate_child_by_time(e, 0);
    let zero: f64 = e.global(SLOTS_ZERO_DOUBLE);
    if spin_time(e) == zero {
        match e.get(this, SlotMachineMenu::eSpinResult) {
            4 => play_sound(e, SOUND_WIN_4),
            5 => play_sound(e, SOUND_WIN_5),
            6 => play_sound(e, SOUND_WIN_6),
            _ => {}
        }
    }
    hide_message_after_a_second(e, this);
    let coin = e.get(this, SlotMachineMenu::pSlotCoinAnim);
    let length = engine_core::typed_call!(crate::forms::FAMILY, 0x0050_8100, crate::forms::fields::read_f32_at_30(e, crate::word_as(coin)); registers coin).f64();
    if !matches!(
        spin_time(e).partial_cmp(&length),
        Some(std::cmp::Ordering::Equal | std::cmp::Ordering::Greater)
    ) {
        return;
    }
    let coin = e.get(this, SlotMachineMenu::pSlotCoinAnim);
    deactivate(e, this, coin);
    let lever = e.get(this, SlotMachineMenu::pSlotLeverAnim);
    if lever != 0 {
        activate(e, this, lever);
    }
    let casino = e.global::<u32>(CASINO);
    let limits = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_4e60,
        crate::forms::fields::member_address_at_1e8(e, crate::word_as(casino))
    );
    let limit = e.mem.u32(limits.wrapping_add(0x28)) as i32;
    let data = e.global::<u32>(CASINO_DATA);
    let won_total = e.mem.u32(data.wrapping_add(4)) as i32;
    let level = i32::from(e.mem.u16(data.wrapping_add(8)) as i16);
    let step: f64 = e.global(PAYOUT_STEP);
    for index in 1..5i32 {
        if index <= level {
            e.set(this, SlotMachineMenu::bRunScriptOnExit, false);
        } else {
            let threshold = x87_mul(f64::from(limit), x87_mul(f64::from(index), step));

            if f64::from(won_total) >= threshold {
                let data = e.global::<u32>(CASINO_DATA);
                e.mem
                    .set_u16(data.wrapping_add(8), u16::try_from(index).unwrap());
                e.set(this, SlotMachineMenu::bRunScriptOnExit, true);
            }
        }
    }
    if e.get(this, SlotMachineMenu::bRunScriptOnExit) {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007c_2420,
            crate::interface::components::slotmachinemenu_initialize_globals(e)
        );
    } else {
        e.set(this, SlotMachineMenu::eSlotState, 6);
    }
}

fn idle_paying(e: &mut Engine, this: Ptr<SlotMachineMenu>) {
    let base = this.addr();
    let mut winnings = 0i32;
    let result = typed_call!(crate::interface::FAMILY, 0x007c_5760, crate::interface::character_menus::slot_machine_menu_interpret_spin(e, this); inline);
    e.set(this, SlotMachineMenu::eSpinResult, result as i32);
    let bet = e.get(this, SlotMachineMenu::iCurrentBet);
    let result = e.get(this, SlotMachineMenu::eSpinResult);
    if result == 6 {
        let multiplier = match e.mem.u32(base + REEL_RESULTS) {
            0 | 0xc => Some(10),
            2 => Some(0x14),
            4 => Some(0x1e),
            6 => Some(0x28),
            8 => Some(0x3c),
            10 => Some(0x64),
            _ => None,
        };
        match multiplier {
            Some(multiplier) => {
                winnings = bet.wrapping_mul(multiplier);
                let chips = e
                    .get(this, SlotMachineMenu::iChipCount)
                    .wrapping_add(winnings);
                e.set(this, SlotMachineMenu::iChipCount, chips);
            }
            None => {
                let chips = e.get(this, SlotMachineMenu::iChipCount).wrapping_sub(bet);
                e.set(this, SlotMachineMenu::iChipCount, chips);
            }
        }
    } else {
        winnings = if result == 5 {
            bet.wrapping_mul(5)
        } else if result == 4 {
            bet.wrapping_shl(1)
        } else {
            bet.wrapping_neg()
        };
        let chips = e
            .get(this, SlotMachineMenu::iChipCount)
            .wrapping_add(winnings);
        e.set(this, SlotMachineMenu::iChipCount, chips);
    }
    let trait_id = e.global::<u32>(TABLE_TRAIT);
    let tile = e.mem.u32(base + TILES + 4);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1290,
        crate::dispatch::tile::poke(
            e,
            crate::word_as(tile),
            crate::word_as(trait_id),
            crate::word_as(1.0f32.to_bits())
        )
    );
    let chips = e.get(this, SlotMachineMenu::iChipCount) as u32;
    let trait_id = e.global::<u32>(TABLE_TRAIT);
    let tile = e.mem.u32(base + TILES + 4);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(trait_id),
            crate::word_as(chips)
        )
    );
    let data = e.global::<u32>(CASINO_DATA);
    let total = (e.mem.u32(data.wrapping_add(4)) as i32).wrapping_add(winnings);
    e.mem.set_u32(data.wrapping_add(4), total as u32);
    typed_call!(crate::interface::FAMILY, 0x007c_5e60, crate::interface::character_menus::settle_idle_chips(e, this); inline);
    let won = e.get(this, SlotMachineMenu::eSpinResult) > 3;
    e.with_stack(0x104, |e, buffer| {
        let buffer = buffer.addr();
        let lucky = e.get(this, SlotMachineMenu::bLucky);
        if won {
            let last = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3df0, crate::game_update::readers::setting_string(e, 0x011d_3114u32));
            let third = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3df0, crate::game_update::readers::setting_string(e, 0x011d_5050u32));
            let setting = if lucky { 0x011d_3a98u32 } else { 0x011d_2ff4 };
            let first = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3df0, crate::game_update::readers::setting_string(e, crate::word_as(setting)));
            e.call(
                SLOTS_SPRINTF_S,
                &[
                    buffer,
                    0x104,
                    RESULT_FORMAT,
                    first,
                    winnings as u32,
                    third,
                    last,
                ],
            );
        } else {
            if lucky {
                play_sound(e, SOUND_LUCKY_LOSS);
            }
            let last = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3df0, crate::game_update::readers::setting_string(e, 0x011d_3114u32));
            let third = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3df0, crate::game_update::readers::setting_string(e, 0x011d_5050u32));
            let setting = if lucky { 0x011d_25e0u32 } else { 0x011d_3474 };
            let first = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3df0, crate::game_update::readers::setting_string(e, crate::word_as(setting)));
            e.call(
                SLOTS_SPRINTF_S,
                &[
                    buffer,
                    0x104,
                    RESULT_FORMAT,
                    first,
                    winnings.wrapping_neg() as u32,
                    third,
                    last,
                ],
            );
        }
        let message = e.mem.u32(slot_menu(e) + 0xc4);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1290, crate::dispatch::tile::poke(e, crate::word_as(message), crate::word_as(0xfc4u32), crate::word_as(1.0f32.to_bits())));
        let message = e.mem.u32(slot_menu(e) + 0xc4);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(message), crate::word_as(0xfc4u32), crate::word_as(buffer), 1u8); words message, 0xfc4u32, buffer, 1u32);
        let message = e.mem.u32(slot_menu(e) + 0xc4);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0070_0320, crate::dispatch::tile::set_int(e, crate::word_as(message), crate::word_as(0xfa3u32), crate::word_as(1u32)));
    });
    e.set(this, SlotMachineMenu::eSlotState, if won { 3 } else { 6 });
}

fn idle_payout_list(e: &mut Engine, this: Ptr<SlotMachineMenu>, offset: u32, first: bool) {
    let base = this.addr();
    if e.mem.u32(base + offset) == 0 {
        return;
    }
    let zero: f64 = e.global(SLOTS_ZERO_DOUBLE);
    if spin_time(e) == zero {
        let message = e.mem.u32(base + 0xc4);
        if first {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(message),
                    crate::word_as(0xfa3u32),
                    crate::word_as(1u32)
                )
            );
            let text = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, 0x011d_387cu32)
            );
            let message = e.mem.u32(base + 0xc4);
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(message), crate::word_as(0xfc4u32), crate::word_as(text), 1u8); words message, 0xfc4u32, text, 1u32);
        } else {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(message),
                    crate::word_as(0xfa3u32),
                    crate::word_as(0u32)
                )
            );
        }
        let manager = e.get(this, SlotMachineMenu::pSlotAnimManager);
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0048_fef0,
            crate::animation::anim_object::deactivate_all(
                e,
                crate::word_as(manager),
                crate::word_as(0.0f32.to_bits())
            )
        );
        let sequence = e.mem.u32(base + offset);
        activate(e, this, sequence);
    }
    let sequence = e.mem.u32(base + offset);
    let length = engine_core::typed_call!(crate::forms::FAMILY, 0x0050_8100, crate::forms::fields::read_f32_at_30(e, crate::word_as(sequence)); registers sequence).f64();

    if spin_time(e) <= length {
        translate_child_by_time(e, 0);
    } else {
        let sequence = e.mem.u32(base + offset);
        deactivate(e, this, sequence);
        if !first {
            let lever = e.get(this, SlotMachineMenu::pSlotLeverAnim);
            activate(e, this, lever);
            e.set(this, SlotMachineMenu::eSlotState, 6);
        }
    }
}

fn idle_spinning(e: &mut Engine, this: Ptr<SlotMachineMenu>) {
    let base = this.addr();
    if e.get(this, SlotMachineMenu::pSlotLeverAnim) == 0 || e.mem.u32(base + REEL_ANIMATIONS) == 0 {
        return;
    }
    let coin = e.get(this, SlotMachineMenu::pSlotCoinAnim);
    if coin != 0 {
        deactivate(e, this, coin);
    }
    hide_message_after_a_second(e, this);
    e.with_stack(0x30, |e, points| {
        let time = x87_quiet_bits(e.global::<u32>(SPIN_TIME));
        for index in 0..4u32 {
            engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(points.addr() + 0xc * index), crate::word_as(time), 1u8, 0u8); words points.addr() + 0xc * index, time, 1u32, 0u32);
        }
        let machine = model_child(e, 0);
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(machine), crate::word_as(points)));
        let zero: f64 = e.global(SLOTS_ZERO_DOUBLE);

        if spin_time(e) == zero {
            let trait_id = e.global::<u32>(TABLE_TRAIT);
            let chips = e.mem.u32(base + TILES + 4);
            let shown = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(chips), crate::word_as(trait_id)); registers chips, trait_id).f64();
            if shown > zero {
                play_sound(e, SOUND_SPIN);
                e.set(this, SlotMachineMenu::bSwapTextures, true);
            }
        }

        let moves = spin_time(e) == zero || {
            let trait_id = e.global::<u32>(TABLE_TRAIT);
            let chips = e.mem.u32(base + TILES + 4);
            let shown = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(chips), crate::word_as(trait_id)); registers chips, trait_id).f64();
            shown > zero
        };
        if moves {
            for index in 1..4u32 {
                let reel = model_child(e, index);
                engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(reel), crate::word_as(points.addr() + 0xc * index)));
            }
        }
    });
    let lever = e.get(this, SlotMachineMenu::pSlotLeverAnim);
    let length = engine_core::typed_call!(crate::forms::FAMILY, 0x0050_8100, crate::forms::fields::read_f32_at_30(e, crate::word_as(lever)); registers lever).f64();

    if spin_time(e) >= length && e.mem.u8(base + 0xf8) == 1 {
        e.set(this, SlotMachineMenu::bSwapTextures, false);
        typed_call!(crate::interface::FAMILY, 0x007c_4d70, crate::interface::character_menus::refresh_reel_faces(e, this); inline);
    }
    let lever = e.get(this, SlotMachineMenu::pSlotLeverAnim);
    let length = engine_core::typed_call!(crate::forms::FAMILY, 0x0050_8100, crate::forms::fields::read_f32_at_30(e, crate::word_as(lever)); registers lever).f64();
    if spin_time(e) >= length {
        let reels = e.mem.u32(base + REEL_ANIMATIONS);
        let length = engine_core::typed_call!(crate::forms::FAMILY, 0x0050_8100, crate::forms::fields::read_f32_at_30(e, crate::word_as(reels)); registers reels).f64();
        if spin_time(e) >= length {
            e.set(this, SlotMachineMenu::eSlotState, 2);
            typed_call!(crate::interface::FAMILY, 0x007c_40b0, crate::interface::character_menus::set_reel_faces(e, this); inline);
        }
    }
}

fn interpolate_between(e: &mut Engine, from: u32, to: u32, low: u32, high: u32, x: u32) -> f64 {
    engine_core::typed_call!(crate::scene::FAMILY, 0x004b_3ab0, crate::scene::maths::lerp(e, crate::word_as(from), crate::word_as(to), crate::word_as(low), crate::word_as(high), crate::word_as(x)); registers from, to, low, high, x)
        .f64()
}

fn lazy_trait(e: &mut Engine, guard: u32, bit: u32, name: u32, holder: u32) {
    let flags = e.global::<u32>(guard);
    if flags & bit == 0 {
        e.set_global(guard, flags | bit);
        let id = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_0940,
                crate::dispatch::tile_graph::add_user_trait(
                    e,
                    crate::word_as(name),
                    crate::word_as(0xffff_ffffu32)
                )
            )
            .to_ne_bytes(),
        );
        e.set_global(holder, id);
    }
}

fn limb_condition(e: &mut Engine, limb: u32) -> i32 {
    let value = limb_condition_value(e, limb);
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    ))
    .i32()
}

fn limb_condition_value(e: &mut Engine, limb: u32) -> f64 {
    let player = e.global::<u32>(SURGERY_PLAYER);
    e.vcall(player + 0xa4, 0xc, &args![limb]).f64()
}

fn limb_skin(e: &mut Engine, this: Ptr, owner: u32, limb: u32) -> u32 {
    let index = e
        .inline_helper()
        .call(0x007e_5e30, &engine_core::args![this, limb as i32])
        .u32();
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(
            e,
            owner.wrapping_add(0xc8).wrapping_add(index.wrapping_mul(4))
        )
    )
}

fn local(ebp: u32, offset: i32) -> u32 {
    ebp.wrapping_add(offset as u32)
}

fn menu_trait_float(e: &mut Engine, this: Ptr, holder: u32) -> f64 {
    let which = e.global::<u32>(holder);
    let tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this.addr()));
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(which)); registers tile, which).f64()
}

fn milliseconds_since(e: &mut Engine, start: u32) -> f64 {
    let now = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(CLOCK))
    );
    f64::from(now.wrapping_sub(start))
}

fn model(e: &mut Engine) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, MODEL))
}

fn model_child(e: &mut Engine, index: u32) -> u32 {
    let node = model(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b4a0,
        crate::dispatch::scene::child(e, crate::word_as(node), crate::word_as(index))
    )
    .addr()
}

fn named_child(e: &mut Engine, scratch: u32, fixed: u32, node: u32, index: u32) -> u32 {
    let text = engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0065_7820,
        crate::facegen::model_files::hair_name(e, crate::word_as(scratch), crate::word_as(index))
    );
    let name = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_8170,
        crate::cell_refs::methods::fixed_string_construct(
            e,
            crate::word_as(fixed),
            crate::word_as(text)
        )
    )
    .addr();
    let found = e.vcall(node, 0x9c, &args![name]).u32();
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_81b0,
        crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(fixed))
    );
    found
}

fn neighbour_limb(limb: i32, next: bool) -> Option<i32> {
    let order = [0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e];
    let at = if limb == -1 {
        0
    } else {
        order.iter().position(|&l| l == limb)?
    };
    let to = if next { (at + 1) % 6 } else { (at + 5) % 6 };
    Some(order[to])
}

fn new_list(e: &mut Engine) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 8u32)
    )
    .addr();
    if block != 0 {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_a2d0,
            crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    }
}

fn node_distance(e: &mut Engine, node: u32, point: u32, cursor: u32, scratch: u32) -> f64 {
    let object = node_item(e, node);
    screen_point(e, object, point, point + 4);
    let flipped = x87_store32(x87_sub(1.0, x87_load32(e.mem.u32(point + 4))));
    e.mem.set_u32(point + 4, flipped);
    let delta = e
        .call(POINT_DIFFERENCE, &args![point, scratch, cursor])
        .u32();
    engine_core::typed_call!(crate::pathing::FAMILY, 0x0058_9850, crate::pathing::point::length_2d(e, crate::word_as(delta)); registers delta).f64()
}

pub(crate) fn node_item(e: &mut Engine, node: u32) -> u32 {
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(slot)
}

fn option_list(e: &Engine, base: u32, index: u32) -> u32 {
    e.mem
        .u32(base.wrapping_add(0x28).wrapping_add(index.wrapping_mul(4)))
}

fn page_array(e: &Engine, this: u32, text: bool) -> u32 {
    let page = e.mem.u32(this + STATE) << 5;
    let base = if text { PAGE_TEXT_ITEMS } else { PAGES };
    this.wrapping_add(page).wrapping_add(base)
}

fn pain_floor(e: &mut Engine, this: Ptr) -> f64 {
    let value = menu_trait_float(e, this, WOUND_TRAIT);
    let value = x87_store32(x87_div(value, e.global::<f64>(HUNDRED_DOUBLE)));
    let pain = f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_8e30,
        crate::forms::forms_016::game_play_formulas_get_pain_caused_by_wound(
            e,
            crate::word_as(x87_quiet_bits(value))
        )
    ));
    x87_mul(pain, e.global::<f64>(HUNDRED_DOUBLE))
}

fn pick_button(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let manager = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    let value = engine_core::typed_call!(crate::ai::FAMILY, 0x009a_9350, crate::ai::combat_utilities::sectors::float_at_38(e, crate::word_as(manager)); registers manager).f64();
    let x = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    ))
    .u32();
    let value = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0079_2760,
        crate::interface::control::lovetestermenu_run(e, crate::word_as(manager))
    );
    let mut y = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    ))
    .u32();
    if e.mem.u8(VIEWPORT_FLAG) != 0 {
        let renderer = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c4b0,
            crate::cell_refs::fields::model_loader_renderer(e)
        );

        let bottom = x87_load32(e.mem.u32(VIEWPORT_BOTTOM));
        let object = e.vcall(renderer, 0xd4, &args![]).u32();
        let height = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, object));
        let scaled = x87_mul(f64::from(height), bottom);
        let span = x87_sub(
            x87_m32(e.mem.u32(VIEWPORT_TOP)),
            x87_load32(e.mem.u32(VIEWPORT_BOTTOM)),
        );
        let offset = x87_mul(span, f64::from(y as i32));
        y = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, x87_add(scaled, offset))
        ))
        .u32();
    }
    let mut index = 0u32;
    loop {
        let buttons = page_array(e, base, false);
        if index >= typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, buttons)) {
            return;
        }
        let hit = e.with_stack(0x58, |e, locals| {
            let origin = locals.addr();
            let direction = origin + 0xc;
            let pick = origin + 0x18;
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, origin));
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, direction));
            typed_call!(
                crate::collision::FAMILY,
                0x00e9_8f20,
                crate::collision::pick_results::pick_construct(e, Ptr::new(pick), 0u32, 8u32)
            );
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_8b30, crate::cell_refs::tes_p2::fn_00458b30(e, crate::word_as(pick), 1u8); words pick, 1u32);
            let buttons = page_array(e, base, false);
            let button = array_item(e, buttons, index);
            let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, button + 8));
            engine_core::typed_call!(crate::interface::FAMILY, 0x0070_5fc0, crate::interface::interface_ranges::fn_00705fc0(e, crate::word_as(pick), crate::word_as(node)));
            engine_core::typed_call!(crate::ai::FAMILY, 0x006e_cd40, crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(e, crate::word_as(pick), 0u32));
            engine_core::typed_call!(crate::interface::FAMILY, 0x0079_2780, crate::interface::fields::lovetestermenu_write_u8_at_30(e, crate::word_as(pick), 1u8); words pick, 1u32);
            let camera = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, POINTER)
            );
            { let arg0 = camera; let arg1 = x; let arg2 = y; let arg3 = origin; let arg4 = direction; let arg5 = 0u32; engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_1080, crate::nimain::camera::window_point_to_ray(e, crate::word_as(arg0), crate::word_as(arg1), crate::word_as(arg2), crate::word_as(arg3), crate::word_as(arg4), crate::word_as(arg5)); registers arg0, arg1, arg2, arg3, arg4, arg5) };
            let mut hit = false;
            if typed_call!(
                crate::collision::FAMILY,
                0x00e9_8e20,
                crate::collision::pick_results::pick_objects(
                    e,
                    Ptr::new(pick),
                    origin,
                    direction,
                    false,
                );
                words pick, origin, direction, 0u32
            ) {
                let results = engine_core::typed_call!(crate::scripts::FAMILY, 0x0050_0940, crate::scripts::run::plus_18(e, crate::word_as(pick)));
                if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0096_8670, crate::dispatch::refs::array_item(e, crate::word_as(results), 0u32)) != 0 {
                    let buttons = page_array(e, base, false);
                    let item = array_item(e, buttons, index);
                    let holder = array_item(e, buttons, index);
                    let callback = e.mem.u32(holder);
                    e.call(callback, &args![item]);
                    hit = true;
                }
            }
            typed_call!(
                crate::collision::FAMILY,
                0x00e9_8fa0,
                crate::collision::pick_results::pick_destruct(e, Ptr::new(pick))
            );
            hit
        });
        if hit {
            return;
        }
        index += 1;
    }
}

fn place_at_origin(e: &mut Engine, of: impl FnOnce(&mut Engine) -> u32) {
    e.with_stack(0xc, |e, translation| {
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(translation), crate::word_as(0.0f32.to_bits()), 0u8, 0u8); words translation, 0.0f32.to_bits(), 0u32, 0u32);
        let object = of(e);
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(object), crate::word_as(translation)));
    });
}

fn play_bet_sound(e: &mut Engine, this: Ptr<SlotMachineMenu>) {
    e.with_stack(0x104, |e, name| {
        let index = e.get(this, SlotMachineMenu::iNextSoundIndex) as u32;
        e.call(
            SLOTS_SPRINTF_S,
            &[name.addr(), 0x104, BET_SOUND_FORMAT, index],
        );
        play_sound(e, name.addr());
    });
    let next = e
        .get(this, SlotMachineMenu::iNextSoundIndex)
        .wrapping_add(1);
    let next = if next > 3 { 1 } else { next };
    e.set(this, SlotMachineMenu::iNextSoundIndex, next);
}

fn play_named_sound(e: &mut Engine, name: u32) {
    e.with_stack(0x18, |e, frame| {
        let (sound, found) = (frame.addr() + 0xc, frame.addr());
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_a250,
            crate::extra_data::access::sound_handle_init(e, crate::word_as(sound))
        );
        let audio = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        let handle = e
            .call(
                SURGERY_GET_SOUND_HANDLE_BY_NAME,
                &args![audio, found, name, 0x121u32],
            )
            .u32();
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8900,
            crate::extra_data::access::sound_handle_copy(
                e,
                crate::word_as(sound),
                crate::word_as(handle)
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(found))
        );
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(sound), crate::word_as(0u32))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(sound))
        );
    });
}

fn play_sound(e: &mut Engine, name: u32) {
    e.with_stack(0xc, |e, handle| {
        let audio = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        let found = e
            .call(
                SLOTS_GET_SOUND_HANDLE_BY_NAME,
                &args![audio, handle, name, 0x121u32],
            )
            .u32();
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(found), crate::word_as(0u32))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );
    });
}

fn play_sound_held(e: &mut Engine, name: u32) {
    e.with_stack(0x18, |e, locals| {
        let handle = locals.addr();
        let temporary = handle + 0xc;
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_a250,
            crate::extra_data::access::sound_handle_init(e, crate::word_as(handle))
        );
        let audio = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        let made = e
            .call(
                AUDIO_GET_SOUND_HANDLE_BY_NAME,
                &args![audio, temporary, name, 0x121u32],
            )
            .u32();
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8900,
            crate::extra_data::access::sound_handle_copy(
                e,
                crate::word_as(handle),
                crate::word_as(made)
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
        );
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );
    });
}

fn play_ui_sound(e: &mut Engine, name: u32) {
    e.with_stack(0xc, |e, handle| {
        let audio = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        let found = e
            .call(
                GET_SOUND_HANDLE_BY_NAME_ON_AUDIO,
                &args![audio, handle, name, 0x121u32],
            )
            .u32();
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(found), crate::word_as(0u32))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );
    });
}

fn player_base_value(e: &mut Engine, index: u32) -> i32 {
    let player = e.mem.u32(BOOK_PLAYER);
    e.vcall(player.wrapping_add(0xa4), 0, &args![index]).i32()
}

fn player_value(e: &mut Engine, index: u32) -> i32 {
    let player = e.mem.u32(BOOK_PLAYER);
    e.vcall(player.wrapping_add(0xa4), 0x1c, &args![index])
        .i32()
}

fn property_in_world_range(e: &mut Engine, object: u32, low: i32, high: i32) -> u32 {
    let property = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(e, crate::word_as(object), crate::word_as(3u32))
    );
    if property == 0 {
        return 0;
    }
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0044_1110,
        crate::pathing::location::world_space(e, crate::word_as(property))
    ))
    .i32()
        < low
    {
        return 0;
    }
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0044_1110,
        crate::pathing::location::world_space(e, crate::word_as(property))
    ))
    .i32()
        > high
    {
        return 0;
    }
    property
}

pub(crate) fn quiet_f32(value: f32) -> f32 {
    let bits = value.to_bits();
    if bits & 0x7f80_0000 == 0x7f80_0000 && bits & 0x007f_ffff != 0 {
        f32::from_bits(bits | 0x0040_0000)
    } else {
        value
    }
}

fn refuse_with(e: &mut Engine, text: u32) {
    e.with_stack(0x104, |e, buffer| {
        e.call(SLOTS_SPRINTF_S, &args![buffer, 0x104u32, text]);
        show_message(e, buffer.addr(), MESSAGE_ICON, 0);
    });
    play_sound(e, SOUND_REFUSE);
}

fn reset_model_translate(e: &mut Engine) {
    e.with_stack(0xc, |e, point| {
        let made = engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(point), crate::word_as(0.0f32.to_bits()), 0u8, 0u8); words point, 0.0f32.to_bits(), 0u32, 0u32);
        let node = model(e);
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(node), crate::word_as(made)));
    });
}

fn run_items(e: &mut Engine, get_items: impl Fn(&Engine) -> u32, offset: u32) {
    let mut index = 0u32;
    loop {
        let list = get_items(e);
        if index >= typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list)) {
            return;
        }
        let item = array_item(e, list, index);
        let holder = array_item(e, list, index);
        let callback = e.mem.u32(holder + offset);
        e.call(callback, &args![item]);
        index += 1;
    }
}

fn screen_point(e: &mut Engine, object: u32, x: u32, y: u32) {
    let tolerance = x87_quiet_bits(e.global::<u32>(SCREEN_TOLERANCE));
    let point = engine_core::typed_call!(
        crate::draw::FAMILY,
        0x0045_bb80,
        crate::draw::packet::world_translate(e, crate::word_as(object))
    );
    let camera = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, CAMERA_HOLDER));
    {
        let arg0 = camera;
        let arg1 = point;
        let arg2 = x;
        let arg3 = y;
        let arg4 = tolerance;
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_fc50, crate::nimain::camera::world_pt_to_screen_pt(e, crate::word_as(arg0), crate::word_as(arg1), crate::word_as(arg2), crate::word_as(arg3), crate::word_as(arg4)); registers arg0, arg1, arg2, arg3, arg4)
    };
}

fn sequence_by_name(e: &mut Engine, manager: u32, name: u32) -> u32 {
    e.with_stack(4, |e, fixed| {
        let made = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(fixed),
                crate::word_as(name)
            )
        )
        .addr();
        let sequence = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_a520,
            crate::forms::bgsopencloseform::fn_0047a520(
                e,
                crate::word_as(manager),
                crate::word_as(made)
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(fixed))
        );
        sequence
    })
}

fn set_cursor_fade(e: &mut Engine, value: u32) {
    let interface = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    let cursor = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, interface));
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(cursor), crate::word_as(0xfa9u32), crate::word_as(value), 1u8); words cursor, 0xfa9u32, value, 1u32);
}

fn set_property_color(e: &mut Engine, scratch: u32, property: u32, color: u32) {
    let divisor: f64 = e.global(COLOR_DIVISOR);
    let channel = |value: u32| narrow(value as f64 / divisor);
    let red = channel(color & 0xff);
    let green = channel((color & 0xffff) >> 8 & 0xff);
    let blue = channel(color >> 16 & 0xff);
    let made = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_4430,
        crate::extra_data::records::color_new(
            e,
            crate::word_as(scratch),
            crate::word_as(red),
            crate::word_as(green),
            crate::word_as(blue),
            1.0f32
        )
    );
    crate::dispatch::copy_words(e, made, property + 0x84, 4);
}

fn set_reel_face(e: &mut Engine, this: Ptr<SlotMachineMenu>, reel: u32, face: i32, texture: i32) {
    let base = this.addr();
    let object = e.with_stack(0x104, |e, name| {
        e.call(
            SLOTS_SPRINTF_S,
            &[
                name.addr(),
                0x104,
                REEL_FACE_FORMAT,
                6u32.wrapping_sub(reel),
                face as u32,
            ],
        );
        let geometry = e.mem.u32(base + REEL_GEOMETRY + 4 * reel);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_ae30,
            crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                e,
                crate::word_as(geometry),
                crate::word_as(name)
            )
        )
        .addr()
    });
    let usable = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(e, crate::word_as(object), crate::word_as(3u32))
    ) != 0
        && {
            let property = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x00a5_9d30,
                crate::cell_refs::scenegraph::get_property(
                    e,
                    crate::word_as(object),
                    crate::word_as(3u32)
                )
            );
            let kind = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0044_1110,
                crate::pathing::location::world_space(e, crate::word_as(property))
            ))
            .i32();
            kind >= 8 && {
                let property = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x00a5_9d30,
                    crate::cell_refs::scenegraph::get_property(
                        e,
                        crate::word_as(object),
                        crate::word_as(3u32)
                    )
                );
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x0044_1110,
                    crate::pathing::location::world_space(e, crate::word_as(property))
                ))
                .i32()
                    <= 0xc
            }
        };
    let property = if usable {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x00a5_9d30,
            crate::cell_refs::scenegraph::get_property(
                e,
                crate::word_as(object),
                crate::word_as(3u32)
            )
        )
    } else {
        0
    };
    if property != 0 {
        let slots_slot = base
            .wrapping_add(REEL_TEXTURES)
            .wrapping_add((texture as u32).wrapping_mul(4));
        let image = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slots_slot));
        e.vcall(property, 0xf0, &args![0u32, 0u32, image]);
    }
}

fn setting_float(e: &mut Engine, setting: u32) -> f64 {
    let value = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    x87_load32(e.mem.u32(value))
}

fn shape_bound(e: &mut Engine, source: Float) -> f32 {
    match source {
        Float::Zero => 0.0,
        Float::Setting(setting) => engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_0410,
            crate::cell_refs::methods::tes_query_setting_value_address_float(
                e,
                crate::word_as(setting)
            )
        ),
        Float::Global(address) => x87_copy_f32(e, address),
    }
}

fn show_chosen_limb(e: &mut Engine, this: Ptr, old: i32) {
    let base = this.addr();
    let limb = e.mem.u32(base + 0xc0);
    let player = e.global::<u32>(SURGERY_PLAYER);
    let condition = e.vcall(player + 0xa4, 0xc, &args![limb]).f64();
    let pain = f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_8e30,
        crate::forms::forms_016::game_play_formulas_get_pain_caused_by_wound(
            e,
            crate::word_as(x87_store32(condition))
        )
    ));
    e.mem.set_u32(base + 0xac, x87_store32(pain));
    let limb = e.mem.u32(base + 0xc0);
    let player = e.global::<u32>(SURGERY_PLAYER);
    let condition = e.vcall(player + 0xa4, 0xc, &args![limb]).f64();
    let shown = x87_store32(x87_div(condition, e.global::<f64>(HUNDRED_DOUBLE)));
    let which = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(VALUE_TRAIT_NAME))
        )
        .to_ne_bytes(),
    );
    let tile = e.mem.u32(base + 0x70);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(which), crate::word_as(x87_quiet_bits(shown)), 1u8); words tile, which, x87_quiet_bits(shown), 1u32);
    let limb = e.mem.u32(base + 0xc0);
    let name = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0066_e950,
        crate::forms::actorvalue::actor_value_get_actor_value_name(e, crate::word_as(limb))
    );
    let tile = e.mem.u32(base + 0x4c);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(0xfc4u32), crate::word_as(name), 1u8); words tile, 0xfc4u32, name, 1u32);
    let limb = e.mem.u32(base + 0xc0) as i32;
    e.inline_helper()
        .call(0x007e_5ee0, &engine_core::args![this, old, limb]);
    let limb = e.mem.u32(base + 0xc0) as i32;
    let index = e
        .inline_helper()
        .call(0x007e_5e30, &engine_core::args![this, limb])
        .u32();
    let me = e.global::<u32>(SURGERY_MENU_ME);
    let skin = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, me.wrapping_add(0xc8).wrapping_add(index.wrapping_mul(4)))
    );
    typed_call!(crate::interface::FAMILY, 0x007e_4920, crate::interface::character_menus::surgery_menu_prepare_sequences(e, skin); inline);
}

fn show_confirmation(e: &mut Engine, string: u32, callback: u32, flag: u32) {
    let first = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(SETTING_POPUP_A))
    );
    let second = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(SETTING_POPUP_B))
    );
    let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, string));
    engine_core::typed_call!(crate::interface::FAMILY,0x0070_3e80,crate::interface::interface_cpp::fn_00703e80(e,&args![text, 0u32, 0u32, callback, flag, 0x12u32, 0.0f32, 0.0f32, second, first, 0u32]); words text, 0u32, 0u32, callback, flag, 0x12u32, 0.0f32, 0.0f32, second, first, 0u32);
}

fn show_message(e: &mut Engine, text: u32, icon: u32, sound: u32) {
    let value = x87_quiet_bits(e.global::<u32>(MESSAGE_VALUE));
    e.call(SHOW_MESSAGE, &args![text, 0u32, icon, sound, value, 0u32]);
}

fn show_number(e: &mut Engine, offset: u32, value: u32) {
    let trait_id = e.global::<u32>(TABLE_TRAIT);
    let tile = e.mem.u32(slot_menu(e).wrapping_add(offset));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1290,
        crate::dispatch::tile::poke(
            e,
            crate::word_as(tile),
            crate::word_as(trait_id),
            crate::word_as(1.0f32.to_bits())
        )
    );
    let trait_id = e.global::<u32>(TABLE_TRAIT);
    let tile = e.mem.u32(slot_menu(e).wrapping_add(offset));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(trait_id),
            crate::word_as(value)
        )
    );
}

fn show_texture(e: &mut Engine, node: u32, texture: u32) {
    e.vcall(node, 0xf0, &args![0u32, 0u32, texture]);
}

fn signed_by(sign: u32, value: u32) -> u32 {
    if x87_load32(sign) >= 0.0 {
        x87_quiet_bits(value)
    } else {
        x87_store32(-x87_load32(value))
    }
}

fn slot_menu(e: &Engine) -> u32 {
    e.global(SLOT_MENU)
}

fn slots_node_item(e: &mut Engine, node: u32) -> u32 {
    let slots_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(slots_slot)
}

fn spin_time(e: &Engine) -> f64 {
    x87_load32(e.global::<u32>(SPIN_TIME))
}

fn start_sequence(e: &mut Engine, controller: u32, sequence: u32) {
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0048_fef0,
        crate::animation::anim_object::deactivate_all(
            e,
            crate::word_as(controller),
            crate::word_as(0.0f32.to_bits())
        )
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_aab0, crate::forms::components::bgsopencloseform_invoke_sequence_activate(e, crate::word_as(controller), crate::word_as(sequence), 0u8, 1u8, crate::word_as(1.0f32.to_bits()), crate::word_as(0.0f32.to_bits()), 0u32); words controller, sequence, 0u32, 1u32, 1.0f32.to_bits(), 0.0f32.to_bits(), 0u32);
    engine_core::typed_call!(crate::game_update::FAMILY, 0x0047_aa40, crate::game_update::cell_frame::manager_set_active(e, crate::word_as(controller), 1u8); words controller, 1u32);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_54c0,
        crate::animation::anim_object::reset_last_scaled_time(e, crate::word_as(sequence))
    );
}

fn stick_step(e: &mut Engine, amount: i32) -> i32 {
    let speed = setting_float(e, STICK_SPEED_SETTING);
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, x87_mul(speed, f64::from(amount)))
    ))
    .i32()
}

fn sync_loop_sound(e: &mut Engine, this: Ptr<RaceSexMenu>, bit: u32, handle: u32) {
    let wanted = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007a_dc30,
        crate::interface::methods::race_sex_menu_get_flag(
            e,
            crate::word_as(this),
            crate::word_as(bit)
        )
    );
    if wanted {
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8930,
            crate::bs_audio::handle::is_playing(e, crate::word_as(handle))
        ))
        .u8()
            == 0
        {
            engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8830,
                crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
            );
        }
    } else if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8930,
        crate::bs_audio::handle::is_playing(e, crate::word_as(handle))
    ))
    .u8()
        != 0
    {
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_88f0,
            crate::bs_audio::handle::stop(e, crate::word_as(handle))
        );
    }
}

fn texturing_property(e: &mut Engine, node: u32) -> u32 {
    let kept = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(e, crate::word_as(node), crate::word_as(3u32))
    ) != 0
        && {
            let property = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x00a5_9d30,
                crate::cell_refs::scenegraph::get_property(
                    e,
                    crate::word_as(node),
                    crate::word_as(3u32)
                )
            );
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0044_1110,
                crate::pathing::location::world_space(e, crate::word_as(property))
            ))
            .i32()
                >= 8
                && {
                    let property = engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x00a5_9d30,
                        crate::cell_refs::scenegraph::get_property(
                            e,
                            crate::word_as(node),
                            crate::word_as(3u32)
                        )
                    );
                    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x0044_1110,
                        crate::pathing::location::world_space(e, crate::word_as(property))
                    ))
                    .i32()
                        <= 0xc
                }
        };
    if kept {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x00a5_9d30,
            crate::cell_refs::scenegraph::get_property(
                e,
                crate::word_as(node),
                crate::word_as(3u32)
            )
        )
    } else {
        0
    }
}

fn translate_child_by_time(e: &mut Engine, index: u32) {
    e.with_stack(0xc, |e, point| {
        let time = x87_quiet_bits(e.global::<u32>(SPIN_TIME));
        let made = engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(point), crate::word_as(time), 1u8, 0u8); words point, time, 1u32, 0u32);
        let child = model_child(e, index);
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(child), crate::word_as(made)));
    });
}

fn turn_sequence(e: &mut Engine, this: u32, controller: u32) -> u32 {
    let table = if e.mem.u8(TURNED_FORWARD) != 0 {
        FORWARD_ANIMATIONS
    } else {
        BACKWARD_ANIMATIONS
    };
    let page = e.mem.u32(this + STATE);
    let name = e.mem.u32(table.wrapping_add(page.wrapping_mul(4)));
    with_fixed_string(e, name, |e, string| {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_a520,
            crate::forms::bgsopencloseform::fn_0047a520(
                e,
                crate::word_as(controller),
                crate::word_as(string)
            )
        )
    })
}

pub(crate) fn walk_list(
    e: &mut Engine,
    mut node: u32,
    mut visit: impl FnMut(&mut Engine, u32) -> bool,
) {
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        if !visit(e, node) {
            return;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

fn with_fixed_string<R>(e: &mut Engine, name: u32, body: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(4, |e, local| {
        let string = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(local),
                crate::word_as(name)
            )
        )
        .addr();
        let answer = body(e, string);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(local))
        );
        answer
    })
}

pub(super) fn word_at_four(e: &mut Engine, object: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, object))
}

fn wrap_face(face: i32) -> i32 {
    if face > 0xd {
        face - 14
    } else if face < 0 {
        face + 14
    } else {
        face
    }
}

fn x87_copy_f32(e: &Engine, address: u32) -> f32 {
    quiet_f32(f32::from_bits(e.global::<u32>(address)))
}

// Typed from 007ac730
pub fn race_sex_menu_create(e: &mut Engine, mode: u32) -> u32 {
    let class = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007a_c9c0,
        crate::interface::fields::get_class_return_constant(e)
    );
    let existing = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(class))
    );
    if existing != 0 {
        return existing;
    }
    let interface = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    let reader = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(interface))
    )
    .addr();
    let root = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1b00,
        crate::dispatch::tile_graph::read_file(
            e,
            crate::word_as(reader),
            crate::word_as(MENU_FILE)
        )
    )
    .addr();
    if root == 0 {
        return root;
    }
    let menu = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3c90,
        crate::dispatch::tile_graph::get_menu(e, crate::word_as(root))
    )
    .addr();
    e.set_global(RACE_SEX_MENU_ME, menu);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_dc70,
        crate::dispatch::menu_archive::set_tile(
            e,
            crate::word_as(menu),
            crate::word_as(root),
            crate::word_as(0u32)
        );
        words menu, root, 0u32
    );
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, CAPTION_A)) == 0 {
        for (caption, setting) in [
            (CAPTION_A, SETTING_FOR_CAPTION_A),
            (CAPTION_B, SETTING_FOR_CAPTION_B),
            (CAPTION_C, SETTING_FOR_CAPTION_C),
        ] {
            let text = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(setting))
            );
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0043_8390,
                crate::extra_data::object_templates::fn_00438390(
                    e,
                    crate::word_as(caption),
                    crate::word_as(text)
                )
            );
        }
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004b_7220,
            crate::dispatch::forward::get_current_tex_language(e)
        ))
        .i32()
            != 3
        {
            for caption in [CAPTION_A, CAPTION_B, CAPTION_C] {
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x007b_52a0,
                    crate::dispatch::unplaced_a_011::bs_string_to_upper(e, Ptr::new(caption))
                );
            }
        }
    }
    let player: u32 = e.global(PLAYER);
    let flag = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008a_6970,
        crate::ai::actor_packages::is_weapon_out(e, crate::word_as(player))
    );
    e.mem.set_u8(SAVED_PLAYER_FLAG, flag);
    engine_core::typed_call!(crate::ai::FAMILY, 0x008a_6840, crate::ai::actor_packages::set_weapon_out(e, crate::word_as(player), 0u8); words player, 0u32);
    let changes = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_f220,
        crate::forms::component_queries::inventory_changes_get_inventory_changes(
            e,
            crate::word_as(player)
        )
    ))
    .u32();
    for slot in 0..0x14u32 {
        if matches!(slot, 0 | 1 | 5 | 7 | 8 | 9 | 10 | 11 | 14 | 15) {
            let worn = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004c_8c10,
                crate::forms::inventory_stacks::worn_item_at_slot(
                    e,
                    crate::word_as(changes),
                    crate::word_as(slot),
                    crate::word_as(0u32)
                )
            ; words changes, slot, 0u32))
            .u32();
            e.mem.set_u32(SAVED_WORN_ITEMS + 4 * slot, worn);
            if worn != 0 {
                let item = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, worn));
                engine_core::typed_call!(crate::ai::FAMILY, 0x0088_d7d0, crate::ai::actor_p2_equip::un_equip_object(e, crate::word_as(player), crate::word_as(item), crate::word_as(1u32), engine_core::Ptr::new(0), 0u8, 0u8, 1u8); words player, item, 1u32, 0u32, 0u32, 0u32, 1u32);
            }
        }
    }

    e.call(0x007a_cb60, &args![menu, mode as i32]);
    let setting = e
        .call(RENDERED_MENU_SETTING, &args![RENDERED_MENU_SETTING_OBJECT])
        .u32();
    if e.mem.u8(setting) != 0 {
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_4200, crate::dispatch::tile_graph::update_all(e, crate::word_as(0u32)); words 0u32);
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x170u32)
        )
        .addr();
        let rendered = if block != 0 {
            e.inline_helper()
                .call(0x007a_c9f0, &engine_core::args![Ptr::<()>::new(block)])
                .u32()
        } else {
            0
        };
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x007a_c9d0,
            crate::ai::fields::middle_high_process_set_weapon_enchantment_visuals(
                e,
                crate::word_as(rendered),
                crate::word_as(mode)
            )
        );
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_4f60,
            crate::ai::fields::write_u32_at_18(e, crate::word_as(rendered), crate::word_as(root))
        );
        let name = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0056_c7f0,
            crate::scene::helpers::held_at_2c(e, crate::word_as(root))
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_5fc0,
            crate::interface::interface_ranges::fn_00705fc0(
                e,
                crate::word_as(rendered),
                crate::word_as(name)
            )
        );
        let interface = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::platform_swap_word(e)
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_81d0,
            crate::interface::framed::interface_manager_enter_rendered_menu(
                e,
                crate::word_as(interface),
                crate::word_as(rendered)
            )
        );
    }
    root
}

// Typed from 007ada40
pub fn race_sex_menu_close(e: &mut Engine) {
    let me: u32 = e.global(RACE_SEX_MENU_ME);
    if me == 0 {
        return;
    }
    let this = Ptr::<RaceSexMenu>::new(me);
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007a_dc30,
        crate::interface::methods::race_sex_menu_get_flag(e, crate::word_as(this), 9u32)
    ) {
        e.inline_helper()
            .call(0x007b_25a0, &engine_core::args![this]);
        engine_core::typed_call!(crate::interface::FAMILY, 0x007a_dc60, crate::interface::methods::race_sex_menu_set_flag(e, crate::word_as(this), 9u32, false); words this, 9u32, false);
    }
    let result = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_3fa0,
        crate::interface::interface_cpp::interface_get_message_menu_result(e)
    ) as i8;
    if result == 1 {
        if engine_core::typed_call!(crate::game_update::FAMILY, 0x004b_71d0, crate::game_update::readers::platform_swap(e); registers ).u8() != 0 {
            let me: u32 = e.global(RACE_SEX_MENU_ME);
            let index = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::interface::FAMILY, 0x007d_cc00, crate::interface::stats_menu::fn_007dcc00(e, crate::word_as(me)))).u32();
            let list = e.mem.u32(me + 0x28 + 4 * index);
            if engine_core::typed_call!(crate::interface::FAMILY, 0x007b_3fd0, crate::interface::methods::menu_option_list_focus(e, crate::word_as(list), true); words list, 1u32) == 0 {
                let me: u32 = e.global(RACE_SEX_MENU_ME);
                let tile = e.mem.u32(me + 0x8c);
                if engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_40a0, crate::dispatch::tile_graph::is_visible(e, crate::word_as(tile)); registers tile).u8() != 0 {
                    let tile = e.mem.u32(e.global::<u32>(RACE_SEX_MENU_ME) + 0x8c);
                    let interface = engine_core::typed_call!(crate::game_update::FAMILY, 0x004b_7210, crate::game_update::readers::platform_swap_word(e));
                    engine_core::typed_call!(crate::interface::FAMILY, 0x0071_5860, crate::interface::interface_manager::interface_manager_set_current_focus_target(e, crate::word_as(interface), crate::word_as(tile), crate::word_as(0xfc3u32), crate::word_as(1u32)));
                } else {
                    let me: u32 = e.global(RACE_SEX_MENU_ME);
                    let index = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::interface::FAMILY, 0x007d_cc00, crate::interface::stats_menu::fn_007dcc00(e, crate::word_as(me)))).u32();
                    let list = e.mem.u32(me + 0x28 + 4 * index);
                    engine_core::typed_call!(crate::interface::FAMILY, 0x007b_4410, crate::interface::lanes::racesexmenu_update_gamepad_in_use(e, crate::word_as(list)));
                    typed_call!(crate::interface::FAMILY, 0x007a_f6b0, crate::interface::character_menus::race_sex_menu_update_scroll_arrows(e, Ptr::new(me)); inline);
                }
            }
        }
    } else {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_f4e0,
            crate::interface::stats_menu::stats_menu_update_player_name(e)
        );
        let me: u32 = e.global(RACE_SEX_MENU_ME);
        let tile = word_at_four(e, me);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(TRAIT_0X1772),
                crate::word_as(1u32)
            )
        );
        let me: u32 = e.global(RACE_SEX_MENU_ME);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_d9e0,
            crate::dispatch::menu_archive::hide_now(e, crate::word_as(me))
        );
        e.set_global(RACE_SEX_MENU_ME, 0u32);
        if engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_5100,
            crate::interface::interface_cpp::fn_00705100(e)
        ) != 0
        {
            let topic = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0061_a2d0, crate::forms::record_values::tes_topic_get_topic(e, crate::word_as(5u32), crate::word_as(4u32)); words 5u32, 4u32)).u32();
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0076_40a0,
                crate::interface::framed::dialog_menu_service_end(e, crate::word_as(topic))
            );
        }
        let player: u32 = e.global(PLAYER);
        for slot in 0..0x14u32 {
            let worn = e.mem.u32(SAVED_WORN_ITEMS + 4 * slot);
            if worn != 0 {
                let item = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, worn));
                engine_core::typed_call!(crate::ai::FAMILY, 0x0088_c830, crate::ai::actor_p2_equip::equip_object(e, crate::word_as(player), crate::word_as(item), crate::word_as(1u32), engine_core::Ptr::new(0), 1u8, 0u8, 1u8); words player, item, 1u32, 0u32, 1u32, 0u32, 1u32);
                let again = e.mem.u32(SAVED_WORN_ITEMS + 4 * slot);
                if again != 0 {
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_59e0,
                        crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                            e,
                            crate::word_as(again),
                            1u32
                        )
                    );
                }
                e.mem.set_u32(SAVED_WORN_ITEMS + 4 * slot, 0);
            }
        }
        let flag = e.mem.u8(SAVED_PLAYER_FLAG);
        engine_core::typed_call!(crate::ai::FAMILY, 0x008a_6840, crate::ai::actor_packages::set_weapon_out(e, crate::word_as(player), crate::word_as(u32::from(flag))); words player, u32::from(flag));
        engine_core::typed_call!(crate::interface::FAMILY, 0x007a_dcc0, crate::interface::fields::racesexmenu_write_u8_at_75d(e, crate::word_as(Ptr::<()>::new(player)), crate::word_as(1u8)); words Ptr::<()>::new(player), 1u8);
    }
}

// Typed from 007ae240
pub fn race_sex_menu_do_still_down(e: &mut Engine, this: Ptr<RaceSexMenu>, button: i32, tile: u32) {
    let base = this.addr();
    let interface = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    let x = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0076_97f0,
        crate::interface::hacking_menu::fn_007697f0(e, crate::word_as(interface))
    ))
    .f32();
    let delta = narrow((x87_step(x as f64) - e.mem.f32(base + 0xb8) as f64).value());
    if delta as f64 == e.global::<f64>(ZERO_DOUBLE) {
        return;
    }
    if button == 0x69 && tile != 0 {
        let list_index = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_cc00,
            crate::interface::stats_menu::fn_007dcc00(e, crate::word_as(this))
        ))
        .u32();
        let tile_word = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, tile));
        let list = option_list(e, base, list_index);
        let option = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007b_41c0,
            crate::interface::control::racesexmenu_update_list_advance(
                e,
                crate::word_as(list),
                crate::word_as(tile_word)
            )
        );
        if option != 0 {
            let (min, max) = e.with_stack(8, |e, range| {
                e.inline_helper().call(
                    0x007b_3840,
                    &engine_core::args![Ptr::<()>::new(option), range.addr(), range.addr() + 4],
                );
                (e.mem.i32(range.addr()), e.mem.i32(range.addr() + 4))
            });
            let tile_word = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, tile));
            let child = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_3eb0,
                crate::dispatch::tile_graph::get_child_by_id(
                    e,
                    crate::word_as(tile_word),
                    crate::word_as(0x65u32)
                )
            )
            .addr();
            let width = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(child),
                    crate::word_as(TRAIT_WIDTH)
                )
            );
            let scale = narrow((x87_step(delta as f64) / width as f64).value());
            let span = max.wrapping_sub(min);
            let start = e.mem.i32(base + 0xbc);

            let product = x87_mul(span as f64, x87_m32(scale.to_bits()));
            let target = narrow(x87_add(start as f64, product));
            let rounded = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_d510,
                crate::forms::inventory_stacks::round_to_multiple(
                    e,
                    crate::word_as(target),
                    crate::word_as(1.0f32)
                )
            ))
            .f32();
            let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, rounded as f64)
            ))
            .i32();
            if typed_call!(crate::interface::FAMILY, 0x007b_3760, crate::interface::character_menus::menu_option_set_value(e, Ptr::new(option), value); inline)
            {
                e.mem.set_u32(base + 0xc4, option);
                e.mem.set_u32(base + 0xc0, tile);
                e.call(SLIDER_RELEASE, &args![this]);
            }
        }
    } else if button == 1 {
        if e.global::<u32>(ROTATE_WIDTH_GUARD) & 1 == 0 {
            let flags: u32 = e.global(ROTATE_WIDTH_GUARD);
            e.set_global(ROTATE_WIDTH_GUARD, flags | 1);
            let rotate_tile = e.mem.u32(base + 0x7c);
            let width = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(rotate_tile),
                    crate::word_as(TRAIT_WIDTH)
                )
            );
            e.set_global(ROTATE_WIDTH, width);
        }
        let width: f32 = e.global(ROTATE_WIDTH);

        let ratio = x87_div(x87_load32(delta.to_bits()), x87_m32(width.to_bits()));
        let angle = narrow(x87_mul(ratio, e.global::<f64>(TWO_PI_DOUBLE)));
        let moved = typed_call!(crate::interface::FAMILY, 0x007b_1970, crate::interface::character_menus::race_sex_menu_rotate_player(e, this, angle, 0); inline);
        engine_core::typed_call!(crate::interface::FAMILY, 0x007a_dc60, crate::interface::methods::race_sex_menu_set_flag(e, crate::word_as(this), 5u32, crate::word_as(moved != 0)); words this, 5u32, moved != 0);
        let interface = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::platform_swap_word(e)
        );
        let x = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0076_97f0,
            crate::interface::hacking_menu::fn_007697f0(e, crate::word_as(interface))
        ))
        .f32();
        e.mem.set_f32(base + 0xb8, x);
    }
}

// Typed from 007ae420
pub fn race_sex_menu_do_idle(e: &mut Engine, this: Ptr<RaceSexMenu>) {
    let base = this.addr();
    let class = e.vcall(base, 0x34, &args![]).u32();
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_2450,
        crate::interface::interface_cpp::interface_is_top_menu_id(e, crate::word_as(class))
    ) == 0
    {
        for index in 0..4u32 {
            let handle = base + 0xf0 + index * 0xc;
            if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, handle))
                .into_ret()
                .i32()
                == 1
            {
                engine_core::typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_88b0,
                    crate::bs_audio::handle::pause(e, crate::word_as(handle))
                );
            }
        }
        return;
    }
    for index in 0..4u32 {
        let handle = base + 0xf0 + index * 0xc;
        if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, handle))
            .into_ret()
            .i32()
            == 3
        {
            engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8830,
                crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
            );
        }
    }
    if e.global::<u32>(LAST_TIME_GUARD) & 1 == 0 {
        let flags: u32 = e.global(LAST_TIME_GUARD);
        e.set_global(LAST_TIME_GUARD, flags | 1);
        let now = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_7fe0,
            crate::game_update::readers::ticks(e)
        );
        e.set_global(LAST_TIME, now);
    }
    let now = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_7fe0,
        crate::game_update::readers::ticks(e)
    );
    let last: u32 = e.global(LAST_TIME);
    let elapsed_ms = now.wrapping_sub(last) as f64;
    let zero: f64 = e.global(ZERO_DOUBLE);
    if engine_core::typed_call!(crate::game_update::FAMILY, 0x004b_71d0, crate::game_update::readers::platform_swap(e); registers ).u8() != 0 {
        let input: u32 = e.global(INPUT_GLOBAL);
        let device = engine_core::typed_call!(crate::game_update::FAMILY, 0x0087_7720, crate::game_update::readers::controls(e, crate::word_as(input)));
        let turn = engine_core::typed_call!(crate::game_update::FAMILY, 0x00a2_3390, crate::game_update::controls::axis_value(e, crate::word_as(device), crate::word_as(0u32), 9u32));
        let input: u32 = e.global(INPUT_GLOBAL);
        let device = engine_core::typed_call!(crate::game_update::FAMILY, 0x0087_7720, crate::game_update::readers::controls(e, crate::word_as(input)));
        let zoom = engine_core::typed_call!(crate::game_update::FAMILY, 0x00a2_3390, crate::game_update::controls::axis_value(e, crate::word_as(device), crate::word_as(0u32), 10u32));
        let turn_size = engine_core::typed_call!(crate::interface::FAMILY, 0x0072_fa60, crate::interface::barter_menu::fn_0072fa60(e, crate::word_as(turn)));
        let zoom_size = engine_core::typed_call!(crate::interface::FAMILY, 0x0072_fa60, crate::interface::barter_menu::fn_0072fa60(e, crate::word_as(zoom)));
        engine_core::typed_call!(crate::interface::FAMILY, 0x007a_dc60, crate::interface::methods::race_sex_menu_set_flag(e, crate::word_as(this), 5u32, false); words this, 5u32, false);
        engine_core::typed_call!(crate::interface::FAMILY, 0x007a_dc60, crate::interface::methods::race_sex_menu_set_flag(e, crate::word_as(this), 6u32, false); words this, 6u32, false);
        let limit: i32 = e.global(AXIS_LIMIT_POSITIVE);


        let dead_zone = e.pad_dead_zone_right();
        if zoom_size > dead_zone && zoom_size > turn_size {
            let denominator = limit.wrapping_sub(dead_zone);
            let reduced = engine_core::typed_call!(crate::forms::FAMILY, 0x004a_8f20, crate::forms::methods::object_get_2(e, crate::word_as(zoom_size), crate::word_as(limit as u32)));
            let numerator = denominator.wrapping_sub(limit.wrapping_sub(reduced));


            let product = x87_mul(numerator as f64, e.global::<f64>(ZOOM_RATE_DOUBLE));
            let rate = x87_div(product, denominator as f64);
            let velocity = x87_m32(e.mem.u32(base + 0xcc));
            let velocity = narrow(x87_add(x87_mul(rate, elapsed_ms), velocity));
            e.mem.set_f32(base + 0xcc, velocity);
            let direction: i32 = if zoom as f64 > zero { -1 } else { 1 };

            let velocity = x87_m32(e.mem.u32(base + 0xcc));
            let step = narrow(x87_mul(x87_mul(direction as f64, velocity), elapsed_ms));
            let moved = typed_call!(crate::interface::FAMILY, 0x007b_1b60, crate::interface::character_menus::race_sex_menu_zoom_player(e, this, step, 0); inline);
            engine_core::typed_call!(crate::interface::FAMILY, 0x007a_dc60, crate::interface::methods::race_sex_menu_set_flag(e, crate::word_as(this), 6u32, crate::word_as(moved != 0)); words this, 6u32, moved != 0);
        } else {
            if turn_size > dead_zone && turn_size > zoom_size {
                let ratio = if turn > 0 {
                    let denominator = limit.wrapping_sub(dead_zone);
                    narrow(turn.wrapping_sub(dead_zone) as f64 / denominator as f64)
                } else {
                    let negative_limit: i32 = e.global(AXIS_LIMIT_NEGATIVE);
                    let denominator = negative_limit.wrapping_add(dead_zone);
                    narrow(turn.wrapping_neg().wrapping_sub(dead_zone) as f64 / denominator as f64)
                };


                let rotated = x87_mul(
                    x87_load32(ratio.to_bits()),
                    e.global::<f64>(ROTATE_RATE_DOUBLE),
                );
                let angle = narrow(x87_div(
                    x87_mul(rotated, elapsed_ms),
                    e.global::<f64>(MILLISECONDS_DOUBLE),
                ));
                let moved = typed_call!(crate::interface::FAMILY, 0x007b_1970, crate::interface::character_menus::race_sex_menu_rotate_player(e, this, angle, 0); inline);
                engine_core::typed_call!(crate::interface::FAMILY, 0x007a_dc60, crate::interface::methods::race_sex_menu_set_flag(e, crate::word_as(this), 5u32, crate::word_as(moved != 0)); words this, 5u32, moved != 0);
            }
            e.mem.set_f32(base + 0xcc, 0.0);
        }
        sync_loop_sound(e, this, 5, base + 0x114);
        sync_loop_sound(e, this, 6, base + 0x108);
        if e.mem.u32(base + 0xc4) != 0
            && engine_core::typed_call!(crate::interface::FAMILY, 0x007a_dc30, crate::interface::methods::race_sex_menu_get_flag(e, crate::word_as(this), 4u32))
        {
            e.call(SLIDER_RELEASE, &args![this]);
            e.mem.set_u32(base + 0xc4, 0);
            e.mem.set_u32(base + 0xc0, 0);
        }
    } else {
        engine_core::typed_call!(crate::interface::FAMILY, 0x007a_dc60, crate::interface::methods::race_sex_menu_set_flag(e, crate::word_as(this), 6u32, false); words this, 6u32, false);
        let interface = engine_core::typed_call!(crate::game_update::FAMILY, 0x004b_7210, crate::game_update::readers::platform_swap_word(e));
        let wheel = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_ec70,
            super::unplaced_a_012::truncated_float_at_44(e, Ptr::new(interface))
        );
        if wheel != 0 {
            let interface = engine_core::typed_call!(crate::game_update::FAMILY, 0x004b_7210, crate::game_update::readers::platform_swap_word(e));
            if e.mem.u32(interface + 0xcc) != 0 {
                let interface = engine_core::typed_call!(crate::game_update::FAMILY, 0x004b_7210, crate::game_update::readers::platform_swap_word(e));
                let wheel = engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0070_ec70,
                    super::unplaced_a_012::truncated_float_at_44(e, Ptr::new(interface))
                );
                let forward = wheel as f64 > zero;
                let interface = engine_core::typed_call!(crate::game_update::FAMILY, 0x004b_7210, crate::game_update::readers::platform_swap_word(e));
                if e.mem.u32(interface + 0xcc) == e.mem.u32(base + 0x7c) {
                    let step = if forward {
                        x87_copy_f32(e, WHEEL_ZOOM_STEP)
                    } else {
                        x87_copy_f32(e, WHEEL_ZOOM_STEP_BACK)
                    };
                    let target = narrow(e.mem.f32(base + 0xc8) as f64 + step as f64);
                    e.mem.set_f32(base + 0xc8, target);
                    let limited = engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_ebd0, crate::draw_f::helpers::float_min(e, crate::word_as(target), 1.0f32));
                    let clamped = engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(limited), 0.0f32));
                    e.mem.set_f32(base + 0xc8, clamped);
                } else if forward {
                    e.vcall(base, 0xc, &args![2i32, 0u32]);
                } else {
                    e.vcall(base, 0xc, &args![3i32, 0u32]);
                }
            }
        }
        let target = e.mem.f32(base + 0xc8);
        let rest = e.mem.f32(base + 0xd0);
        if target > rest {


            let velocity = x87_m32(e.mem.u32(base + 0xcc));
            let moved = x87_mul(elapsed_ms, e.global::<f64>(ZOOM_RATE_DOUBLE));
            e.mem.set_f32(base + 0xcc, narrow(x87_add(moved, velocity)));
            let mut step = narrow(x87_mul(elapsed_ms, x87_m32(e.mem.u32(base + 0xcc))));
            if (target as f64) < rest as f64 + step as f64 {
                step = narrow(target as f64 - rest as f64);
            }
            let moved = typed_call!(crate::interface::FAMILY, 0x007b_1b60, crate::interface::character_menus::race_sex_menu_zoom_player(e, this, step, 0); inline);
            engine_core::typed_call!(crate::interface::FAMILY, 0x007a_dc60, crate::interface::methods::race_sex_menu_set_flag(e, crate::word_as(this), 6u32, crate::word_as(moved != 0)); words this, 6u32, moved != 0);
        } else if (target as f64) < rest as f64 {


            let velocity = x87_m32(e.mem.u32(base + 0xcc));
            let moved = x87_mul(elapsed_ms, e.global::<f64>(ZOOM_RATE_DOUBLE));
            e.mem.set_f32(base + 0xcc, narrow(x87_sub(velocity, moved)));
            let mut step = narrow(x87_mul(elapsed_ms, x87_m32(e.mem.u32(base + 0xcc))));
            if target as f64 > rest as f64 + step as f64 {
                step = narrow(target as f64 - rest as f64);
            }
            let moved = typed_call!(crate::interface::FAMILY, 0x007b_1b60, crate::interface::character_menus::race_sex_menu_zoom_player(e, this, step, 0); inline);
            engine_core::typed_call!(crate::interface::FAMILY, 0x007a_dc60, crate::interface::methods::race_sex_menu_set_flag(e, crate::word_as(this), 6u32, crate::word_as(moved != 0)); words this, 6u32, moved != 0);
        } else {
            e.mem.set_f32(base + 0xcc, 0.0);
        }
        sync_loop_sound(e, this, 6, base + 0x108);
        sync_loop_sound(e, this, 5, base + 0x114);
        engine_core::typed_call!(crate::interface::FAMILY, 0x007a_dc60, crate::interface::methods::race_sex_menu_set_flag(e, crate::word_as(this), 5u32, false); words this, 5u32, false);
        if e.mem.u32(base + 0xc4) != 0 {
            let owner: u32 = e.global(INPUT_GLOBAL);
            if engine_core::typed_call!(crate::game_update::FAMILY, 0x0087_7720, crate::game_update::readers::controls(e, crate::word_as(owner))) != 0 {
                let owner: u32 = e.global(INPUT_GLOBAL);
                let device = engine_core::typed_call!(crate::game_update::FAMILY, 0x0087_7720, crate::game_update::readers::controls(e, crate::word_as(owner)));
                if engine_core::typed_call!(crate::game_update::FAMILY, 0x00a2_3a50, crate::game_update::controls::mouse_state(e, crate::word_as(device), crate::word_as(0u32), 2u32); registers device, 0u32, 2u32).u32() != 0 {
                    engine_core::typed_call!(crate::interface::FAMILY, 0x007b_4930, crate::interface::control::racesexmenu_update_get_float_trait_2(e, crate::word_as(this)));
                }
            }
        }
    }
    e.set_global(LAST_TIME, now);
}

// Typed from 007aecb0
pub fn race_sex_menu_do_gamepad(
    e: &mut Engine,
    this: Ptr<RaceSexMenu>,
    button: i32,
    _unused_1: u32,
) -> bool {
    let base = this.addr();
    let class = e.vcall(base, 0x34, &args![]).u32();
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_2450,
        crate::interface::interface_cpp::interface_is_top_menu_id(e, crate::word_as(class))
    ) == 0
    {
        return false;
    }
    if button >= 0 {
        let device = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0087_7720,
            crate::game_update::readers::controls(e, crate::word_as(e.global::<u32>(INPUT_GLOBAL)))
        );
        let stick = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x00a2_3390,
            crate::game_update::controls::axis_value(
                e,
                crate::word_as(device),
                crate::word_as(0u32),
                7u32
            )
        );
        let inside = if button == 4 || button == 3 {
            false
        } else {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0072_fa60,
                crate::interface::barter_menu::fn_0072fa60(e, crate::word_as(stick))
            ) < e.pad_dead_zone_left()
        };
        engine_core::typed_call!(crate::interface::FAMILY, 0x007a_dc60, crate::interface::methods::race_sex_menu_set_flag(e, crate::word_as(this), 4u32, crate::word_as(inside)); words this, 4u32, inside);
    }
    let case = (button as u32).wrapping_sub(1);
    let entry = if case > 0xf {
        5
    } else {
        [0u8, 1, 2, 2, 5, 5, 5, 5, 5, 3, 5, 5, 4, 4, 2, 2][case as usize]
    };
    match entry {
        0 => gamepad_to_list(e, this, button),
        1 => {
            let interface = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x004b_7210,
                crate::game_update::readers::platform_swap_word(e)
            );
            let focus = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0097_ae90,
                crate::ai::fields::combatactions_read_u32_at_bc(e, crate::word_as(interface))
            );
            if focus == e.mem.u32(base + 0x88) {
                return true;
            }
            let interface = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x004b_7210,
                crate::game_update::readers::platform_swap_word(e)
            );
            let focus = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0097_ae90,
                crate::ai::fields::combatactions_read_u32_at_bc(e, crate::word_as(interface))
            );
            if focus == e.mem.u32(base + 0x8c) {
                return true;
            }
            if gamepad_to_list(e, this, button) {
                return true;
            }
            for arrow in [0x88u32, 0x8c] {
                let tile = e.mem.u32(base + arrow);
                if engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_40a0, crate::dispatch::tile_graph::is_visible(e, crate::word_as(tile)); registers tile).u8() != 0 {
                    let index = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x007d_cc00,
                        crate::interface::stats_menu::fn_007dcc00(e, crate::word_as(this))
                    ))
                    .u32();
                    let list = option_list(e, base, index);
                    engine_core::typed_call!(crate::interface::FAMILY, 0x007b_3fd0, crate::interface::methods::menu_option_list_focus(e, crate::word_as(list), false); words list, 0u32);
                    let tile = e.mem.u32(base + arrow);
                    engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x0070_6ff0,
                        crate::interface::interface_cpp_p2::interface_set_current_focus_target(
                            e,
                            crate::word_as(tile)
                        )
                    );
                    return true;
                }
            }
            false
        }
        2 => {
            let interface = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x004b_7210,
                crate::game_update::readers::platform_swap_word(e)
            );
            let mut focus = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0097_ae90,
                crate::ai::fields::combatactions_read_u32_at_bc(e, crate::word_as(interface))
            );
            if focus == 0 && engine_core::typed_call!(crate::game_update::FAMILY, 0x004b_71d0, crate::game_update::readers::platform_swap(e); registers ).u8() == 0 {
                let interface = engine_core::typed_call!(crate::game_update::FAMILY, 0x004b_7210, crate::game_update::readers::platform_swap_word(e));
                focus = e.mem.u32(interface + 0xcc);
                while focus != 0 {
                    if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, focus))
                        == e.mem.u32(base + 0x78)
                    {
                        break;
                    }
                    focus = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, focus));
                }
            }
            if focus == e.mem.u32(base + 0x88) && button == 3 {
                let tile = e.mem.u32(base + 0x8c);
                if engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_40a0, crate::dispatch::tile_graph::is_visible(e, crate::word_as(tile)); registers tile).u8() != 0 {
                    let tile = e.mem.u32(base + 0x8c);
                    engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x0070_6ff0,
                        crate::interface::interface_cpp_p2::interface_set_current_focus_target(
                            e,
                            crate::word_as(tile)
                        )
                    );
                    return true;
                }
            }
            if focus == e.mem.u32(base + 0x8c) && button == 4 {
                let tile = e.mem.u32(base + 0x88);
                if engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_40a0, crate::dispatch::tile_graph::is_visible(e, crate::word_as(tile)); registers tile).u8() != 0 {
                    let tile = e.mem.u32(base + 0x88);
                    engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x0070_6ff0,
                        crate::interface::interface_cpp_p2::interface_set_current_focus_target(
                            e,
                            crate::word_as(tile)
                        )
                    );
                    return true;
                }
            }
            if focus != 0 {
                let child_id = match button {
                    0xf => 0x66u32,
                    0x10 => 0x67,
                    3 => 0x68,
                    4 => 0x64,
                    _ => return false,
                };
                let child = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_3eb0,
                    crate::dispatch::tile_graph::get_child_by_id(
                        e,
                        crate::word_as(focus),
                        crate::word_as(child_id)
                    )
                )
                .addr();
                if child != 0 {
                    e.vcall(base, 0xc, &args![child_id, child]);
                    return true;
                }
            }
            gamepad_to_list(e, this, button)
        }
        3 => {
            let index = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007d_cc00,
                crate::interface::stats_menu::fn_007dcc00(e, crate::word_as(this))
            ))
            .u32();
            let list = option_list(e, base, index);
            let target = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, list));
            if typed_call!(crate::interface::FAMILY, 0x007a_f180, crate::interface::character_menus::race_sex_menu_set_active_list(e, this, target as i32); inline)
                != 0
            {
                play_ui_sound(e, SOUND_MENU_OK);
            }
            true
        }
        4 => {
            let mut index = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007d_cc00,
                crate::interface::stats_menu::fn_007dcc00(e, crate::word_as(this))
            );
            while index >= 4 {
                let list = option_list(e, base, index as u32);
                index = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, list))
                    .into_ret()
                    .i32();
            }
            let list = option_list(e, base, index as u32);
            let handled = if button == 0xd {
                let target = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, list));
                typed_call!(crate::interface::FAMILY, 0x007a_f180, crate::interface::character_menus::race_sex_menu_set_active_list(e, this, target as i32); inline)
            } else {
                let target = engine_core::typed_call!(
                    crate::facegen::FAMILY,
                    0x0044_edb0,
                    crate::facegen::keyframe::word_at_10(e, crate::word_as(list))
                );
                typed_call!(crate::interface::FAMILY, 0x007a_f180, crate::interface::character_menus::race_sex_menu_set_active_list(e, this, target as i32); inline)
            };
            if handled != 0 {
                play_ui_sound(e, SOUND_PIPBOY_MODE);
            } else if button == 0xe {
                show_confirmation(e, base + 0x98, CLOSE_CALLBACK, 1);
            }
            true
        }
        _ => false,
    }
}

// Typed from 007af180
pub fn race_sex_menu_set_active_list(e: &mut Engine, this: Ptr<RaceSexMenu>, list: i32) -> u8 {
    if list >= 0x14 {
        return 0;
    }
    let base = this.addr();
    let tile = e.mem.u32(base + 4);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(TRAIT_0X1004),
            crate::word_as(list)
        )
    );
    let current = option_list(e, base, list as u32);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007b_4410,
        crate::interface::lanes::racesexmenu_update_gamepad_in_use(e, crate::word_as(current))
    );
    if list == 5
        && engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007a_dc30,
            crate::interface::methods::race_sex_menu_get_flag(e, crate::word_as(this), 0u32)
        )
    {
        e.inline_helper()
            .call(0x007a_f300, &engine_core::args![this]);
    } else if list == 8
        && engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007a_dc30,
            crate::interface::methods::race_sex_menu_get_flag(e, crate::word_as(this), 1u32)
        )
    {
        e.inline_helper()
            .call(0x007a_f450, &engine_core::args![this]);
    } else if list == 3 {
        e.inline_helper()
            .call(0x007a_f520, &engine_core::args![this]);
    }
    typed_call!(crate::interface::FAMILY, 0x007a_f6b0, crate::interface::character_menus::race_sex_menu_update_scroll_arrows(e, this); inline);
    let interface = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_7af0,
        crate::interface::interface_cpp_p2::fn_00707af0(e, crate::word_as(interface))
    ) != 0
        && list < 4
    {
        let interface = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::platform_swap_word(e)
        );
        let rendered = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_7af0,
            crate::interface::interface_cpp_p2::fn_00707af0(e, crate::word_as(interface))
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007f_e950,
            crate::interface::framed::forendered_menu_race_sex_light_button(
                e,
                crate::word_as(rendered),
                crate::word_as(list)
            )
        );
    }
    let current = option_list(e, base, list as u32);
    let back = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, current))
        .into_ret()
        .i32();
    let tile = e.mem.u32(base + 0x88);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(TRAIT_VISIBLE),
            crate::word_as((back < 0x14) as u32)
        )
    );
    let current = option_list(e, base, list as u32);
    let parent = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(current))
    ))
    .i32();
    let shown = parent < 0x14 || list == e.mem.i32(base + 0x120);
    let tile = e.mem.u32(base + 0x8c);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(TRAIT_VISIBLE),
            crate::word_as(shown as u32)
        )
    );
    let caption = if list == e.mem.i32(base + 0x120) {
        CAPTION_A
    } else {
        CAPTION_B
    };
    let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, caption));
    let tile = e.mem.u32(base + 0x8c);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(TRAIT_STRING), crate::word_as(text), 1u8); words tile, TRAIT_STRING, text, 1u32);
    1
}

// Typed from 007af6b0
pub fn race_sex_menu_update_scroll_arrows(e: &mut Engine, this: Ptr<RaceSexMenu>) {
    let base = this.addr();
    let index = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_cc00,
        crate::interface::stats_menu::fn_007dcc00(e, crate::word_as(this))
    ))
    .u32();
    let list = option_list(e, base, index);
    let head = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, list));
    let mut above = false;
    let mut below = false;
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_4200, crate::dispatch::tile_graph::update_all(e, crate::word_as(0u32)); words 0u32);
    e.with_stack(4, |e, cursor| {
        e.mem.set_u32(cursor.addr(), head);
        while e.mem.u32(cursor.addr()) != 0 && (!above || !below) {
            let slot = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0057_cbe0,
                crate::scene::frame::list_step(e, crate::word_as(list), crate::word_as(cursor))
            );
            let option = e.mem.u32(slot);
            match e
                .inline_helper()
                .call(0x007b_39b0, &engine_core::args![Ptr::<()>::new(option)])
                .i32()
            {
                -1 => above = true,
                1 => below = true,
                _ => {}
            }
        }
    });
    let tile = e.mem.u32(base + 0x80);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(TRAIT_VISIBLE),
            crate::word_as(above as u32)
        )
    );
    let tile = e.mem.u32(base + 0x84);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(TRAIT_VISIBLE),
            crate::word_as(below as u32)
        )
    );
}

// Typed from 007af900
pub fn race_sex_menu_on_hair_color_slider_change(
    e: &mut Engine,
    this: Ptr<RaceSexMenu>,
    option: u32,
) {
    let base = this.addr();
    if option == 0 {
        return;
    }
    if word_at_four(e, option) == 0x1d {
        e.with_stack(0x28, |e, frame| {
            let text = frame.addr() + 8;
            let found = Ptr::<()>::new(frame.addr() + 0x10);
            let (color_setting, name_setting) = {
                e.mem.set_u32(found.addr(), 0);
                e.mem.set_u32(found.addr() + 4, 0);
                engine_core::typed_call!(crate::magic::FAMILY, 0x0040_37b0, crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(text)));
                let value = e
                    .inline_helper()
                    .call(0x007b_3740, &engine_core::args![Ptr::<()>::new(option)])
                    .i32();
                engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![text, FORMAT_HAIR_COLOR_INT, value]); words text, FORMAT_HAIR_COLOR_INT, value);
                let name = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text));
                let settings = engine_core::typed_call!(crate::magic::FAMILY, 0x0040_4a70, crate::magic::methods::effectitem_read_global(e)).addr();
                engine_core::typed_call!(crate::forms::FAMILY, 0x004f_8a90, crate::forms::unplaced_a_004::addon_map_get_at(e, crate::word_as(settings), crate::word_as(name), crate::word_as(found.addr() + 4)));
                let value = e
                    .inline_helper()
                    .call(0x007b_3740, &engine_core::args![Ptr::<()>::new(option)])
                    .i32();
                engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![text, FORMAT_HAIR_COLOR_NAME, value]); words text, FORMAT_HAIR_COLOR_NAME, value);
                let name = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text));
                let settings = engine_core::typed_call!(crate::magic::FAMILY, 0x0040_4a70, crate::magic::methods::effectitem_read_global(e)).addr();
                engine_core::typed_call!(crate::forms::FAMILY, 0x004f_8a90, crate::forms::unplaced_a_004::addon_map_get_at(e, crate::word_as(settings), crate::word_as(name), crate::word_as(found.addr())));
                (e.mem.u32(found.addr() + 4), e.mem.u32(found.addr()))
            };
            let caption = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3df0, crate::game_update::readers::setting_string(e, crate::word_as(name_setting)));
            engine_core::typed_call!(crate::interface::FAMILY, 0x007b_3810, crate::interface::methods::racesexmenu_invoke_set_string_trait(e, crate::word_as(Ptr::<()>::new(option)), crate::word_as(caption)));
            let slot = engine_core::typed_call!(crate::multibound::FAMILY, 0x0043_d4d0, crate::multibound::getters::setting_value(e, crate::word_as(color_setting)));
            let color = e.mem.u32(slot);
            typed_call!(crate::interface::FAMILY, 0x007a_fa40, crate::interface::character_menus::race_sex_menu_set_hair_color_sliders(e, this, color); inline);
            engine_core::typed_call!(crate::magic::FAMILY, 0x0040_37d0, crate::magic::lifecycle::destruct(e, crate::word_as(text)));
        });
    } else {
        let caption = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(SETTING_3528))
        );
        let list = e.mem.u32(base + 0x40);
        let colour_option = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007b_4210,
            crate::interface::control::racesexmenu_update_list_advance_2(
                e,
                crate::word_as(list),
                0x1du32
            )
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007b_3810,
            crate::interface::methods::racesexmenu_invoke_set_string_trait(
                e,
                crate::word_as(Ptr::<()>::new(colour_option)),
                crate::word_as(caption)
            )
        );
    }
    typed_call!(crate::interface::FAMILY, 0x007b_3660, crate::interface::character_menus::pack_hair_color(e, this); inline);
}

// Typed from 007afa40
pub fn race_sex_menu_set_hair_color_sliders(e: &mut Engine, this: Ptr<RaceSexMenu>, color: u32) {
    let list = e.mem.u32(this.addr() + 0x40);
    let head = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, list));
    e.with_stack(4, |e, cursor| {
        e.mem.set_u32(cursor.addr(), head);
        while e.mem.u32(cursor.addr()) != 0 {
            let slot = engine_core::typed_call!(crate::scene::FAMILY, 0x0057_cbe0, crate::scene::frame::list_step(e, crate::word_as(list), crate::word_as(cursor)));
            let option = e.mem.u32(slot);
            let value = match word_at_four(e, option) {
                0x1e => color & 0xff,
                0x1f => (color & 0xffff) >> 8 & 0xff,
                0x20 => color >> 16 & 0xff,
                _ => continue,
            };
            typed_call!(crate::interface::FAMILY, 0x007b_3760, crate::interface::character_menus::menu_option_set_value(e, Ptr::new(option), value as i32); inline);
        }
    });
}

// Typed from 007afaf0
pub fn race_sex_menu_add_face_sliders(e: &mut Engine, this: Ptr<RaceSexMenu>) {
    e.with_stack(0x670, |e, frame| {
        let frame = frame.addr();
        let slot_address = |slot: usize| frame + 0x74 + 16 * word(slot);
        for (index, (list, text, lower, upper)) in SHAPE_ROWS.iter().enumerate() {
            let slot = if index < 55 { index } else { index + 8 };
            let entry = slot_address(slot);
            e.mem.set_u32(entry, *list);
            let caption = if *text != 0 {
                engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3df0, crate::game_update::readers::setting_string(e, crate::word_as(*text)))
            } else {
                0
            };
            e.mem.set_u32(entry + 4, caption);
            let value = shape_bound(e, *lower);
            e.mem.set_f32(entry + 8, value);
            let value = shape_bound(e, *upper);
            e.mem.set_f32(entry + 0xc, value);
        }
        let coords = frame + 0x3e4;
        e.call(
            EH_VECTOR_CONSTRUCTOR_ITERATOR,
            &args![
                coords,
                0x20u32,
                4u32,
                FACE_COORD_CONSTRUCT,
                FACE_COORD_DESTRUCT
            ],
        );
        let player_base = e.mem.u32(this.addr() + 0xd8);
        let first = engine_core::typed_call!(crate::forms::FAMILY, 0x0060_1800, crate::forms::methods::race_face_offset_coord_get_p_alternate_face_offset_coord(e, crate::word_as(player_base))).addr();
        let player_base = e.mem.u32(this.addr() + 0xd8);
        let sex = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x005f_0cc0, crate::forms::actor_base::get_sex(e, crate::word_as(player_base)))).u32();
        let player_base = e.mem.u32(this.addr() + 0xd8);
        let race_word = word_at_four(e, player_base + 0x10c);
        let race = engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_9fb0, crate::scripts::methods::tesscriptfunctions_get_offset_4(e, crate::word_as(race_word), crate::word_as(sex)));
        engine_core::typed_call!(crate::facegen::FAMILY, 0x0065_2af0, crate::facegen::coords::sum_coordinates(e, crate::word_as(race), crate::word_as(first), crate::word_as(coords), 0u8, 0.0f32); words race, first, coords, 0u32, 0.0f32);
        let mut shape = 0i32;
        loop {
            engine_core::typed_call!(crate::facegen::FAMILY, 0x0065_1b30, crate::facegen::manager::get_instance(e));
            let count = engine_core::typed_call!(crate::facegen::FAMILY, 0x0065_21b0, crate::facegen::coords::last_statistic(e, 0u32, 0u32));
            if shape >= count {
                break;
            }
            let entry = frame
                .wrapping_add(0x74)
                .wrapping_add((shape as u32).wrapping_mul(16));
            if (e.mem.i32(entry)) < 0x14 && e.mem.u32(entry + 4) != 0 {
                let value = e
                    .call(FACE_SHAPE_VALUE, &args![coords, 0u32, 0u32, shape])
                    .f32();
                add_face_slider(e, this, entry, value, 0x22, shape as u32);
            }
            shape += 1;
        }
        for (selector, slot) in EXTRA_SLIDERS {
            let value = e
                .call(FACE_SHAPE_VALUE, &args![coords, 1u32, 0u32, selector])
                .f32();
            add_face_slider(e, this, slot_address(slot), value, 0x23, selector);
        }
        typed_call!(crate::interface::FAMILY, 0x007b_18f0, crate::interface::character_menus::refresh_face_sliders(e, this, 0x22); inline);
        typed_call!(crate::interface::FAMILY, 0x007b_18f0, crate::interface::character_menus::refresh_face_sliders(e, this, 0x23); inline);
        if engine_core::typed_call!(crate::interface::FAMILY, 0x007a_dc30, crate::interface::methods::race_sex_menu_get_flag(e, crate::word_as(this), 8u32)) {
            typed_call!(crate::interface::FAMILY, 0x007b_1e70, crate::interface::character_menus::update_head(e, this, true, true, false); inline);
            engine_core::typed_call!(crate::interface::FAMILY, 0x007a_dc60, crate::interface::methods::race_sex_menu_set_flag(e, crate::word_as(this), 8u32, false); words this, 8u32, false);
        }
        if engine_core::typed_call!(crate::interface::FAMILY, 0x007a_dc30, crate::interface::methods::race_sex_menu_get_flag(e, crate::word_as(this), 9u32)) {
            e.inline_helper()
                .call(0x007b_25a0, &engine_core::args![this]);
            engine_core::typed_call!(crate::interface::FAMILY, 0x007a_dc60, crate::interface::methods::race_sex_menu_set_flag(e, crate::word_as(this), 9u32, false); words this, 9u32, false);
        }
        engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_5fce, crate::crt::runtime::eh_vector_destructor_iterator(e, crate::word_as(coords), 0x20u32, crate::word_as(4u32), crate::word_as(FACE_COORD_DESTRUCT)));
    });
}

// Typed from 007b16d0
pub fn refresh_face_slider(
    e: &mut Engine,
    this: Ptr<RaceSexMenu>,
    from: i32,
    to: i32,
    selector: u32,
) -> bool {
    let base = this.addr();

    e.with_stack(0xb0, |e, frame| {
        let mut changed = false;
        let mut list_index = from;
        while list_index < to {
            let list = option_list(e, base, list_index as u32);
            let mut cursor = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, list));
            while cursor != 0 {
                let option = {
                    let slot = frame.addr() + 0x98;
                    e.mem.set_u32(slot, cursor);
                    let found = engine_core::typed_call!(crate::scene::FAMILY, 0x0057_cbe0, crate::scene::frame::list_step(e, crate::word_as(list), crate::word_as(slot)));
                    cursor = e.mem.u32(slot);
                    e.mem.u32(found)
                };
                if option == 0 {
                    continue;
                }
                if word_at_four(e, option) != 0x22 && word_at_four(e, option) != 0x23 {
                    continue;
                }
                let coords = frame.addr() + 0x14;
                e.call(
                    EH_VECTOR_CONSTRUCTOR_ITERATOR,
                    &args![
                        coords,
                        0x20u32,
                        4u32,
                        FACE_COORD_CONSTRUCT,
                        FACE_COORD_DESTRUCT
                    ],
                );
                let player_base = e.mem.u32(base + 0xd8);
                let first = engine_core::typed_call!(crate::forms::FAMILY, 0x0060_1800, crate::forms::methods::race_face_offset_coord_get_p_alternate_face_offset_coord(e, crate::word_as(player_base))).addr();
                let player_base = e.mem.u32(base + 0xd8);
                let sex = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x005f_0cc0, crate::forms::actor_base::get_sex(e, crate::word_as(player_base)))).u32();
                let player_base = e.mem.u32(base + 0xd8);
                let race_word = word_at_four(e, player_base + 0x10c);
                let race = engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_9fb0, crate::scripts::methods::tesscriptfunctions_get_offset_4(e, crate::word_as(race_word), crate::word_as(sex)));
                engine_core::typed_call!(crate::facegen::FAMILY, 0x0065_2af0, crate::facegen::coords::sum_coordinates(e, crate::word_as(race), crate::word_as(first), crate::word_as(coords), 0u8, 0.0f32); words race, first, coords, 0u32, 0.0f32);
                let shape = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, option));
                let value = e
                    .call(FACE_SHAPE_VALUE, &args![coords, selector, 0u32, shape])
                    .f32();
                let ten: f64 = e.global(TENTH_DIVISOR);

                let scaled = x87_mul(f64::from(value), ten);
                let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, scaled))).i32();
                let (min, max) = {
                    let range = frame.addr() + 0xc;
                    e.inline_helper().call(
                        0x007b_3840,
                        &engine_core::args![Ptr::<()>::new(option), range, range + 4],
                    );
                    (e.mem.i32(range), e.mem.i32(range + 4))
                };
                if value < min {
                    typed_call!(crate::interface::FAMILY, 0x007b_3760, crate::interface::character_menus::menu_option_set_value(e, Ptr::new(option), min); inline);
                    changed = true;
                } else if value > max {
                    typed_call!(crate::interface::FAMILY, 0x007b_3760, crate::interface::character_menus::menu_option_set_value(e, Ptr::new(option), max); inline);
                    changed = true;
                } else if option != e.mem.u32(base + 0xc4) {
                    typed_call!(crate::interface::FAMILY, 0x007b_3760, crate::interface::character_menus::menu_option_set_value(e, Ptr::new(option), value); inline);
                }
                engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_5fce, crate::crt::runtime::eh_vector_destructor_iterator(e, crate::word_as(coords), 0x20u32, crate::word_as(4u32), crate::word_as(FACE_COORD_DESTRUCT)));
            }
            list_index += 1;
        }
        changed
    })
}

// Typed from 007b18f0
pub fn refresh_face_sliders(e: &mut Engine, this: Ptr<RaceSexMenu>, which: u32) {
    let (from, to, selector) = match which {
        0x22 => (0xa, 0x13, 0),
        0x23 => (0x13, 0x14, 1),
        _ => return,
    };
    let mut counter = 0u32;
    loop {
        if !typed_call!(crate::interface::FAMILY, 0x007b_16d0, crate::interface::character_menus::refresh_face_slider(e, this, from, to, selector); inline)
        {
            break;
        }
        let before = counter;
        counter += 1;
        if before >= 3 {
            break;
        }
    }
}

// Typed from 007b1970
pub fn race_sex_menu_rotate_player(
    e: &mut Engine,
    this: Ptr<RaceSexMenu>,
    angle: f32,
    force: u32,
) -> u8 {
    let base = this.addr();
    let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0xd4));
    let rotation = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_9540,
        crate::pathing::search::at_34(e, crate::word_as(node))
    );

    e.with_stack(0x88, |e, frame| {
        let matrix = frame.addr() + 0x64;
        let scale = frame.addr() + 0x30;
        let product = frame.addr() + 0xc;
        let angles = [0x54, 0x5c, 0x58].map(|offset| frame.addr() + offset);
        crate::dispatch::copy_words(e, rotation, matrix, 9);
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_92c0, crate::nimain::matrix3::to_euler_angles_xyz(e, crate::word_as(matrix), crate::word_as(angles[0]), crate::word_as(angles[1]), crate::word_as(angles[2])); registers matrix, angles[0], angles[1], angles[2]);
        let current = e.mem.f32(angles[2]);
        let two_pi: f64 = e.global(TWO_PI_DOUBLE);
        let zero: f64 = e.global(ZERO_DOUBLE);
        let mut wrapped = narrow((x87_step(current as f64) - angle as f64).value());
        if (wrapped as f64) < zero {
            wrapped = narrow((x87_step(wrapped as f64) + two_pi).value());
        } else if wrapped as f64 > two_pi {
            wrapped = narrow((x87_step(wrapped as f64) - two_pi).value());
        }
        if current == wrapped && force & 0xff == 0 {
            0
        } else {
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_0c90, crate::cell_refs::bgsdecalmanager::fn_004a0c90(e, crate::word_as(matrix), crate::word_as(wrapped)));
            crate::dispatch::copy_words(e, IDENTITY_MATRIX, scale, 9);
            for row in 0..3u32 {
                let player_base = e.mem.u32(base + 0xd8);
                let value = if row == 2 {
                    engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0094_4300,
                        crate::ai::records::get_player_character_f_time_since_last_ammo_regen_tick(
                            e,
                            Ptr::new(player_base)
                        )
                    )
                } else {
                    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0060_4250, crate::forms::entry_conditions::tesnpc_get_weight(e, crate::word_as(player_base)))).f32()
                };
                engine_core::typed_call!(crate::forms::FAMILY, 0x0064_2660, crate::forms::unplaced_a_006::matrix3_set_entry(e, crate::word_as(scale), crate::word_as(row), crate::word_as(row), crate::word_as(value)); registers scale, row, row, value);
            }
            let multiplied = e
                .call(MATRIX_MULTIPLY, &args![matrix, product, scale])
                .u32();
            crate::dispatch::copy_words(e, multiplied, matrix, 9);
            let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0xd4));
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_fa80, crate::cell_refs::reference_lifecycle::modelloader_initialize_count(e, crate::word_as(node), crate::word_as(matrix)); words node, matrix);
            e.inline_helper()
                .call(0x007b_1ae0, &engine_core::args![this]);
            1
        }
    })
}

// Typed from 007b1b60
pub fn race_sex_menu_zoom_player(
    e: &mut Engine,
    this: Ptr<RaceSexMenu>,
    delta: f32,
    force: u32,
) -> u8 {
    let base = this.addr();
    let old = e.mem.f32(base + 0xd0);
    let sum = narrow((x87_step(old as f64) + delta as f64).value());
    let limited = engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_ebd0,
        crate::draw_f::helpers::float_min(e, 1.0f32, crate::word_as(sum))
    );
    let zoom = engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, 0.0f32, crate::word_as(limited))
    );
    e.mem.set_f32(base + 0xd0, zoom);
    if old == zoom && force & 0xff == 0 {
        return 0;
    }
    let player: u32 = e.global(PLAYER);
    let height = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0088_53a0,
        crate::ai::actor_update::height(e, crate::word_as(player))
    );

    let place = |e: &Engine, high: u32, low: u32| {
        let low = x87_m32(e.mem.u32(base + low));
        let range = x87_sub(x87_load32(e.mem.u32(base + high)), low);
        x87_add(x87_mul(range, x87_m32(e.mem.u32(base + 0xd0))), low)
    };
    let z = narrow(x87_mul(f64::from(height), place(e, 0xb4, 0xa8)));
    let y = narrow(place(e, 0xb0, 0xa4));
    let x = narrow(place(e, 0xac, 0xa0));
    let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0xd4));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_c1f0,
        crate::forms::run_004baf10::fn_004bc1f0(
            e,
            crate::word_as(node),
            crate::word_as(x),
            crate::word_as(y),
            crate::word_as(z)
        )
    );
    e.inline_helper()
        .call(0x007b_1ae0, &engine_core::args![this]);
    1
}

// Typed from 007b1e70
pub fn update_head(
    e: &mut Engine,
    this: Ptr<RaceSexMenu>,
    reset: bool,
    apply: bool,
    retexture: bool,
) {
    let base = this.addr();
    let player: u32 = e.global(PLAYER);
    if e.vcall(player, 0x1ac, &args![0u32]).u32() == 0
        || e.vcall(player, 0x1b0, &args![0u32]).u32() == 0
    {
        return;
    }
    let player_base = e.mem.u32(base + 0xd8);
    e.vcall(player_base, 0x48, &args![0x800u32]);

    e.with_stack(0x18c, |e, frame| {
        if reset {
            let root = engine_core::typed_call!(crate::ai::FAMILY, 0x0095_0bb0, crate::ai::actor_update::player_3d(e, crate::word_as(player), 0u8); words player, 0u32);
            let object = if root != 0 {
                e.vcall(root, 0xc, &args![]).u32()
            } else {
                0
            };
            if object != 0 {
                let mut palette = 0u32;
                let animation = engine_core::typed_call!(crate::game_update::FAMILY, 0x0095_0a60, crate::game_update::player_steps::animation(e, crate::word_as(player), 0u8); words player, 0u32);
                if animation != 0 {
                    let animation = engine_core::typed_call!(crate::game_update::FAMILY, 0x0095_0a60, crate::game_update::player_steps::animation(e, crate::word_as(player), 0u8); words player, 0u32);
                    let held = engine_core::typed_call!(crate::animation::FAMILY, 0x0049_6940, crate::animation::helpers::manager_of(e, crate::word_as(animation)));
                    if held != 0 {
                        let animation = engine_core::typed_call!(crate::game_update::FAMILY, 0x0095_0a60, crate::game_update::player_steps::animation(e, crate::word_as(player), 0u8); words player, 0u32);
                        let held = engine_core::typed_call!(crate::animation::FAMILY, 0x0049_6940, crate::animation::helpers::manager_of(e, crate::word_as(animation)));
                        palette = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_7bd0, crate::cell_refs::tesland::fn_00537bd0(e, crate::word_as(held)));
                    }
                }
                let third = e.vcall(player, 0x1b0, &args![0u32]).u32();
                if third != 0 && engine_core::typed_call!(crate::ai::FAMILY, 0x0096_11e0, crate::ai::actor_frame::word_at_18(e, crate::word_as(third))) != 0 {
                    { let arg0 = third; let arg1 = palette; engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_e8e0, crate::nimain::default_av_object_palette::recurse_and_remove_objects(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1) };
                    let saved = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
                    e.vcall(saved, 0x79c, &args![0u32]);
                    let owner = engine_core::typed_call!(crate::ai::FAMILY, 0x0096_11e0, crate::ai::actor_frame::word_at_18(e, crate::word_as(third)));
                    e.vcall(owner, 0xe8, &args![third]);
                }
                let first = e.vcall(player, 0x1ac, &args![0u32]).u32();
                if first != 0 && engine_core::typed_call!(crate::ai::FAMILY, 0x0096_11e0, crate::ai::actor_frame::word_at_18(e, crate::word_as(first))) != 0 {
                    { let arg0 = first; let arg1 = palette; engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_e8e0, crate::nimain::default_av_object_palette::recurse_and_remove_objects(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1) };
                    let saved = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
                    e.vcall(saved, 0x794, &args![0u32]);
                    let saved = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
                    e.vcall(saved, 0x7a4, &args![0u32]);
                    let owner = engine_core::typed_call!(crate::ai::FAMILY, 0x0096_11e0, crate::ai::actor_frame::word_at_18(e, crate::word_as(first)));
                    e.vcall(owner, 0xe8, &args![first]);
                }
            }
            if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player)) != 0 {
                let saved = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
                e.vcall(saved, 0x58, &args![]);
            }
            let player_base = e.mem.u32(base + 0xd8);
            engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_d560, crate::scripts::lifecycle::tes_npc_clear_head(e, crate::word_as(player_base)));
            let (first, second) = {
                let (first_at, second_at) = (frame.addr() + 0x170, frame.addr() + 0x17c);
                e.mem.set_u32(second_at, 0);
                e.mem.set_u32(first_at, 0);
                let player_base = e.mem.u32(base + 0xd8);
                engine_core::typed_call!(crate::forms::FAMILY, 0x0060_7370, crate::forms::methods::tesnpc_init_head(e, crate::word_as(player_base), crate::word_as(first_at), crate::word_as(second_at)));
                (e.mem.u32(first_at), e.mem.u32(second_at))
            };
            let biped = engine_core::typed_call!(crate::ai::FAMILY, 0x0095_0b00, crate::ai::methods::player_character_get_biped(e, crate::word_as(player), 0u8); words player, 0u32);
            let player_base = e.mem.u32(base + 0xd8);
            engine_core::typed_call!(crate::forms::FAMILY, 0x0060_7420, crate::forms::component_queries::tesnpc_invoke_log_message(e, crate::word_as(player_base), crate::word_as(player), crate::word_as(biped), crate::word_as(first), crate::word_as(second)));
        } else {
            let coords = frame.addr() + 0x60;
            let applied = frame.addr() + 0xe0;
            e.call(
                EH_VECTOR_CONSTRUCTOR_ITERATOR,
                &args![
                    coords,
                    0x20u32,
                    4u32,
                    FACE_COORD_CONSTRUCT,
                    FACE_COORD_DESTRUCT
                ],
            );
            e.call(
                EH_VECTOR_CONSTRUCTOR_ITERATOR,
                &args![
                    applied,
                    0x20u32,
                    4u32,
                    FACE_COORD_CONSTRUCT,
                    FACE_COORD_DESTRUCT
                ],
            );
            let player_base = e.mem.u32(base + 0xd8);
            engine_core::typed_call!(crate::forms::FAMILY, 0x0060_3ad0, crate::forms::methods::tesnpc_get_face_coord(e, crate::word_as(player_base), crate::word_as(coords)));
            if apply {
                engine_core::typed_call!(crate::facegen::FAMILY, 0x0065_2e00, crate::facegen::coords::difference(e, crate::word_as(base + 0x124), crate::word_as(coords), crate::word_as(applied), 0u8); words base + 0x124, coords, applied, 0u32);
            }
            let mut root = e.vcall(player, 0x1ac, &args![0u32]).u32();
            for _ in 0..2 {
                if apply {
                    engine_core::typed_call!(crate::interface::FAMILY, 0x007b_2550, crate::interface::fields::racesexmenu_write_u8_at_e4(e, crate::word_as(root), crate::word_as(1u8)); words root, 1u8);
                }
                let count = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(root)); registers root).u32();
                for index in 0..count {
                    let child = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(root), crate::word_as(index))).addr();
                    let object = if child != 0 {
                        e.vcall(child, 0x1c, &args![]).u32()
                    } else {
                        0
                    };
                    if object == 0 {
                        continue;
                    }
                    let cast = engine_core::typed_call!(crate::forms::FAMILY, 0x0060_7310, crate::forms::methods::tesnpc_get_extra_data(e, crate::word_as(object)));
                    let head = if cast != 0 {
                        e.vcall(cast, 0x94, &args![]).u32()
                    } else {
                        0
                    };
                    if head == 0 {
                        continue;
                    }
                    if apply {
                        engine_core::typed_call!(crate::facegen::FAMILY, 0x0065_a970, crate::facegen::head::apply_coordinates(e, crate::word_as(head), crate::word_as(applied), crate::word_as(object), 0u8); words head, applied, object, 0u32);
                    }
                    if retexture {
                        let length = engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6130, crate::crt::string::strlen(e, crate::word_as(FACE_GEN_FACE)));
                        let name = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_3f40, crate::extra_data::records::plane_center(e, crate::word_as(object)));
                        let hash = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b1b0, crate::dispatch::forward::modelloader_forward(e, crate::word_as(name)));
                        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_64f0, crate::game_update::tes_helpers::strnicmp(e, crate::word_as(hash), crate::word_as(FACE_GEN_FACE), crate::word_as(length))))
                            .u32()
                            != 0
                        {
                            continue;
                        }
                        let property = property_in_world_range(e, child, 8, 12);
                        if property == 0 {
                            continue;
                        }
                        let texture = frame.addr() + 0x38;
                        engine_core::typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(texture), engine_core::Ptr::new(0)));
                        if engine_core::typed_call!(crate::interface::FAMILY, 0x007b_2570, crate::interface::methods::racesexmenu_get_offset_2(e, crate::word_as(head))) == 0 {
                            engine_core::typed_call!(crate::facegen::FAMILY, 0x0065_a840, crate::facegen::model::texture_from_mesh_name(e, crate::word_as(head)));
                        }
                        let language = engine_core::typed_call!(crate::forms::FAMILY, 0x0061_51d0, crate::forms::methods::query_record(e));
                        engine_core::typed_call!(crate::facegen::FAMILY, 0x0065_b410, crate::facegen::head::apply_coordinate_texturing(e, crate::word_as(head), crate::word_as(coords), crate::word_as(texture), crate::word_as(language)));
                        let image =
                            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, texture));
                        e.vcall(property, 0xfc, &args![1u32, image]);
                        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(texture)));
                    }
                }
                root = e.vcall(player, 0x1b0, &args![0u32]).u32();
            }
            engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_5fce, crate::crt::runtime::eh_vector_destructor_iterator(e, crate::word_as(applied), 0x20u32, crate::word_as(4u32), crate::word_as(FACE_COORD_DESTRUCT)));
            engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_5fce, crate::crt::runtime::eh_vector_destructor_iterator(e, crate::word_as(coords), 0x20u32, crate::word_as(4u32), crate::word_as(FACE_COORD_DESTRUCT)));
        }
    });
    e.inline_helper()
        .call(0x007b_1ae0, &engine_core::args![this]);
}

// Typed from 007b27c0
pub fn update_eyes(e: &mut Engine, this: Ptr<RaceSexMenu>) -> bool {
    let base = this.addr();
    let player: u32 = e.global(PLAYER);

    e.with_stack(0x50, |e, frame| {
        let left = frame.addr() + 0x3c;
        let right = frame.addr() + 0x40;
        engine_core::typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(left), engine_core::Ptr::new(0)));
        engine_core::typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(right), engine_core::Ptr::new(0)));
        let result = if e.vcall(player, 0x1ac, &args![0u32]).u32() == 0 {
            false
        } else {
            let player_base = e.mem.u32(base + 0xd8);
            e.vcall(player_base, 0x48, &args![0x800u32]);
            let root = e.vcall(player, 0x1ac, &args![0u32]).u32();
            let count = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(root)); registers root).u32();
            for index in 0..count {
                let root = e.vcall(player, 0x1ac, &args![0u32]).u32();
                let child = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(root), crate::word_as(index))).addr();
                for (name, slot) in [(FACE_GEN_EYE_LEFT, left), (FACE_GEN_EYE_RIGHT, right)] {
                    let found = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_3f40, crate::extra_data::records::plane_center(e, crate::word_as(child)));
                    let hash = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b1b0, crate::dispatch::forward::modelloader_forward(e, crate::word_as(found)));
                    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_8b20, crate::dispatch::forward::forward_strcmp(e, crate::word_as(hash), crate::word_as(name)))).u32() == 0 {
                        let object = e.vcall(child, 0x1c, &args![]).u32();
                        engine_core::typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(slot), crate::word_as(object)));
                    }
                }
            }
            if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, left)) != 0
                && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, right)) != 0
            {
                let path = frame.addr() + 0x24;
                engine_core::typed_call!(crate::magic::FAMILY, 0x0040_37b0, crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(path)));
                let player_base = e.mem.u32(base + 0xd8);
                let eyes = engine_core::typed_call!(crate::ai::FAMILY, 0x0060_2150, crate::ai::actor_frame::process_animation(e, crate::word_as(player_base)));
                if eyes != 0 {
                    let player_base = e.mem.u32(base + 0xd8);
                    let eyes = engine_core::typed_call!(crate::ai::FAMILY, 0x0060_2150, crate::ai::actor_frame::process_animation(e, crate::word_as(player_base)));
                    let name = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0040_8da0, crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(eyes + 0x24)));
                    engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![path, TEXTURE_PATH_FORMAT, name]); words path, TEXTURE_PATH_FORMAT, name);
                } else {
                    engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![path, DEFAULT_EYE_TEXTURE]); words path, DEFAULT_EYE_TEXTURE);
                }
                let texture = frame.addr() + 0x2c;
                engine_core::typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(texture), engine_core::Ptr::new(0)));
                let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, path));
                let renderer: u32 = e.global(TEXTURE_LOADER);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_68c0, crate::cell_refs::tes::tes_create_texture_image(e, crate::word_as(renderer), crate::word_as(text), crate::word_as(texture), 0u8, 0u8); words renderer, text, texture, 0u32, 0u32);
                if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, texture)) != 0 {
                    for slot in [left, right] {
                        let object =
                            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
                        let property = property_in_world_range(e, object, 8, 12);
                        if property != 0 {
                            let image =
                                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, texture));
                            e.vcall(property, 0xf0, &args![0u32, 0u32, image]);
                        }
                    }
                }
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(texture)));
                engine_core::typed_call!(crate::magic::FAMILY, 0x0040_37d0, crate::magic::lifecycle::destruct(e, crate::word_as(path)));
            }
            e.inline_helper()
                .call(0x007b_1ae0, &engine_core::args![this]);
            true
        };
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(right)));
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(left)));
        result
    })
}

// Typed from 007b2b50
pub fn recolor_hair(e: &mut Engine, this: Ptr<RaceSexMenu>, rebuild: bool) -> bool {
    let base = this.addr();
    let player: u32 = e.global(PLAYER);

    e.with_stack(0x29c, |e, frame| {
        let local = |offset: u32| frame.addr() + offset;
        let unused_pointer = local(0x24c);
        let held_pointer = local(0x284);
        engine_core::typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(unused_pointer), engine_core::Ptr::new(0)));
        engine_core::typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(held_pointer), engine_core::Ptr::new(0)));

        let strings = [0x250, 0x288, 0x27c, 0x274, 0x268].map(local);
        for string in strings {
            engine_core::typed_call!(crate::magic::FAMILY, 0x0040_37b0, crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(string)));
        }
        let result = if e.vcall(player, 0x1ac, &args![0u32]).u32() == 0 {
            false
        } else {
            let player_base = e.mem.u32(base + 0xd8);
            e.vcall(player_base, 0x48, &args![0x800u32]);
            if rebuild {
                let face_data = local(0x128);
                engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_d590, crate::scripts::lifecycle::tesscriptfunctions_construct_2(e, crate::word_as(face_data)));
                let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::ai::FAMILY, 0x0087_f4c0, crate::ai::actor_core_values::base_sex(e, crate::word_as(player)))).u32();
                let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, player));
                let race = e.vcall(player, 0x37c, &args![]).u32();
                engine_core::typed_call!(crate::forms::FAMILY, 0x0061_41f0, crate::forms::impact_records::tes_race_get_face_gen_data(e, crate::word_as(race), crate::word_as(form), crate::word_as(face_data), crate::word_as(value), crate::word_as(0u32)); registers race, form, face_data, value, 0u32);
                let (first_slot, second_slot) = (local(0x220), local(0x124));
                let first = e.vcall(player, 0x1ac, &args![0u32]).u32();
                e.mem.set_u32(first_slot, first);
                let second = e.vcall(player, 0x1b0, &args![0u32]).u32();
                e.mem.set_u32(second_slot, second);
                for index in 0..2u32 {
                    let found = named_child(e, local(0x224), local(0xd8), first, index);
                    if found != 0 {
                        e.vcall(first, 0xe8, &args![found]);
                    }
                }
                engine_core::typed_call!(
                    crate::facegen::FAMILY,
                    0x0065_5320,
                    crate::facegen::unplaced_a_009::attach_hair_parts(
                        e,
                        crate::word_as(first_slot),
                        crate::word_as(second_slot),
                        crate::word_as(face_data),
                        0u8
                    );
                    words first_slot, second_slot, face_data, 0u32
                );
                let first = e.mem.u32(first_slot);
                let animation = engine_core::typed_call!(crate::game_update::FAMILY, 0x0095_0a60, crate::game_update::player_steps::animation(e, crate::word_as(player), 0u8); words player, 0u32);
                let held = engine_core::typed_call!(crate::animation::FAMILY, 0x0049_6940, crate::animation::helpers::manager_of(e, crate::word_as(animation)));
                let palette = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_7bd0, crate::cell_refs::tesland::fn_00537bd0(e, crate::word_as(held)));
                if palette != 0 {
                    let entry = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_3270, crate::dispatch::scene::cast_if(e, crate::word_as(PALETTE_TABLE), crate::word_as(palette)));
                    if entry != 0 {
                        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a6_e960, crate::dispatch::methods::ni_default_av_object_palette_invoke_map_remove_all(e, crate::word_as(entry)));
                    }
                }
                let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, player));
                engine_core::typed_call!(crate::forms::FAMILY, 0x0060_62e0, crate::forms::actor_inventory::update_face_visibility(e, crate::word_as(form), crate::word_as(player), crate::word_as(0u32)); registers form, player, 0u32);
                for index in 0..2u32 {
                    let found = named_child(e, local(0x224), local(0xd4), first, index);
                    if found != 0 {
                        engine_core::typed_call!(crate::shader::FAMILY, 0x00b5_7e30, crate::shader::manager::prepare_object(e, crate::word_as(found), crate::word_as(0u32), crate::word_as(0u32)); words found, 0u32, 0u32);
                        let property = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x00a5_9d30, crate::cell_refs::scenegraph::get_property(e, crate::word_as(found), crate::word_as(3u32)));
                        let eight = if property != 0
                            && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::pathing::FAMILY, 0x0044_1110, crate::pathing::location::world_space(e, crate::word_as(property)))).i32() == 8
                        {
                            property
                        } else {
                            0
                        };
                        let player_base = e.mem.u32(base + 0xd8);
                        let color = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_69d0, crate::extra_data::records::word_1d8(e, crate::word_as(player_base)));
                        if eight != 0 {
                            set_property_color(e, local(0xc4), eight, color);
                        } else {
                            let twelve = if property != 0
                                && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::pathing::FAMILY, 0x0044_1110, crate::pathing::location::world_space(e, crate::word_as(property)))).i32() == 0xc
                            {
                                property
                            } else {
                                0
                            };
                            if twelve != 0 {
                                set_property_color(e, local(0xb4), twelve, color);
                            }
                        }
                    }
                }
                engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_a040, crate::scene::properties::update_properties(e, crate::word_as(first)));
                engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_d6f0, crate::scripts::operations::tesscriptfunctions_destruct(e, crate::word_as(face_data)));
            } else {
                let root = e.vcall(player, 0x1ac, &args![0u32]).u32();
                let count = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(root)); registers root).u32();
                for index in 0..count {
                    let root = e.vcall(player, 0x1ac, &args![0u32]).u32();
                    let child = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(root), crate::word_as(index))).addr();
                    let hair = child != 0 && child_named(e, child, FACE_GEN_HAIR);
                    let accessory =
                        !hair && child != 0 && child_named(e, child, FACE_GEN_ACCESSORY);
                    if !(hair || accessory) {
                        continue;
                    }
                    let object = e.vcall(child, 0x1c, &args![]).u32();
                    engine_core::typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(held_pointer), crate::word_as(object)));
                    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, held_pointer)) == 0
                    {
                        continue;
                    }
                    if hair {
                        let player_base = e.mem.u32(base + 0xd8);
                        let value = engine_core::typed_call!(crate::forms::FAMILY, 0x0060_2130, crate::forms::records::get_tesnpc_f_hair_length(e, crate::word_as(player_base)));
                        let held = typed_call!(
                            leaf::FAMILY,
                            0x0055_9450,
                            leaf::word_at_0(e, held_pointer)
                        );
                        engine_core::typed_call!(crate::facegen::FAMILY, 0x0065_3470, crate::facegen::model_files::apply_weighted(e, crate::word_as(held), crate::word_as(value)));
                    }
                    let held =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, held_pointer));
                    let property = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x00a5_9d30, crate::cell_refs::scenegraph::get_property(e, crate::word_as(held), crate::word_as(3u32)));
                    let eight =
                        if property != 0 && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::pathing::FAMILY, 0x0044_1110, crate::pathing::location::world_space(e, crate::word_as(property)))).i32() == 8 {
                            property
                        } else {
                            0
                        };
                    if eight != 0 {
                        let player_base = e.mem.u32(base + 0xd8);
                        let color = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_69d0, crate::extra_data::records::word_1d8(e, crate::word_as(player_base)));
                        set_property_color(e, local(0xa4), eight, color);
                    } else {
                        let twelve = if property != 0
                            && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::pathing::FAMILY, 0x0044_1110, crate::pathing::location::world_space(e, crate::word_as(property)))).i32() == 0xc
                        {
                            property
                        } else {
                            0
                        };
                        if twelve != 0 {
                            let player_base = e.mem.u32(base + 0xd8);
                            let color = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_69d0, crate::extra_data::records::word_1d8(e, crate::word_as(player_base)));
                            set_property_color(e, local(0x94), twelve, color);
                        }
                    }
                }
            }
            let point = local(0x258);
            engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(point), 0.0f32, 0u8, 0u8); words point, 0.0f32, 0u32, 0u32);
            let root = e.vcall(player, 0x1ac, &args![0u32]).u32();
            engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(root), crate::word_as(point)));
            e.inline_helper()
                .call(0x007b_1ae0, &engine_core::args![this]);
            true
        };
        for string in strings.into_iter().rev() {
            engine_core::typed_call!(crate::magic::FAMILY, 0x0040_37d0, crate::magic::lifecycle::destruct(e, crate::word_as(string)));
        }

        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(held_pointer)));
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(unused_pointer)));
        result
    })
}

// Typed from 007b3660
pub fn pack_hair_color(e: &mut Engine, this: Ptr<RaceSexMenu>) {
    let base = this.addr();
    let mut red = u32::MAX;
    let mut green = u32::MAX;
    let mut blue = u32::MAX;
    let list = e.mem.u32(base + 0x40);
    let head = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, list));
    e.with_stack(4, |e, cursor| {
        e.mem.set_u32(cursor.addr(), head);
        while e.mem.u32(cursor.addr()) != 0 {
            let slot = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0057_cbe0,
                crate::scene::frame::list_step(e, crate::word_as(list), crate::word_as(cursor))
            );
            let option = e.mem.u32(slot);
            match word_at_four(e, option) {
                0x1e => {
                    red = e
                        .inline_helper()
                        .call(0x007b_3740, &engine_core::args![Ptr::<()>::new(option)])
                        .i32() as u32
                }
                0x1f => {
                    green = e
                        .inline_helper()
                        .call(0x007b_3740, &engine_core::args![Ptr::<()>::new(option)])
                        .i32() as u32
                }
                0x20 => {
                    blue = e
                        .inline_helper()
                        .call(0x007b_3740, &engine_core::args![Ptr::<()>::new(option)])
                        .i32() as u32
                }
                _ => {}
            }
        }
    });
    let color = (red & 0xff) | (green & 0xff) << 8 | (blue & 0xff) << 16;
    let player_base = e.mem.u32(base + 0xd8);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007b_3720,
        crate::interface::fields::racesexmenu_write_u32_at_1d8(
            e,
            crate::word_as(player_base),
            crate::word_as(color)
        )
    );
    typed_call!(crate::interface::FAMILY, 0x007b_2b50, crate::interface::character_menus::recolor_hair(e, this, false); inline);
}

// Typed from 007b3760
pub fn menu_option_set_value(e: &mut Engine, this: Ptr<MenuOption>, value: i32) -> bool {
    let tile = e.mem.u32(this.addr());
    if tile == 0 {
        return false;
    }
    let current = e
        .inline_helper()
        .call(0x007b_3740, &engine_core::args![this])
        .i32();
    let (min, max) = e.with_stack(8, |e, range| {
        e.inline_helper().call(
            0x007b_3840,
            &engine_core::args![this, range.addr(), range.addr() + 4],
        );
        (e.mem.i32(range.addr()), e.mem.i32(range.addr() + 4))
    });
    let mut value = value;
    if value < min {
        value = min;
    }
    if value > max {
        value = max;
    }
    if current == value {
        return false;
    }
    let tile = e.mem.u32(this.addr());
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(0x1005u32),
            crate::word_as(value)
        )
    );
    let tile = e.mem.u32(this.addr());
    let tile_value = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_0f30,
        crate::dispatch::tile::get_value(e, crate::word_as(tile), crate::word_as(0x1009u32))
    )
    .addr();
    if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, tile_value)) == 0 {
        e.call(TILE_VALUE_SET_FLOAT, &args![tile_value, value as f32, 1u32]);
    }
    true
}

// Typed from 007b3900
pub fn option_step_count(e: &mut Engine, this: Ptr<MenuOption>) -> i32 {
    let tile = e.mem.u32(this.addr());
    if tile == 0 {
        return 0;
    }
    let value = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0x100au32))
    );
    let limit: f64 = e.global(ONE_DOUBLE);
    if (value as f64) <= limit {
        1
    } else {
        super::low_dword_signed(engine_core::x87::fistp_chop64(f64::from(value)))
    }
}

// Typed from 007c0a40
pub fn slot_machine_menu_create(
    e: &mut Engine,
    casino: u32,
    minimum: i32,
    maximum: i32,
    needed: i32,
) -> u32 {
    let existing = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(0x438u32))
    );
    let interface = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    e.set_global(MAX_BET, maximum);
    e.set_global(MIN_BET, minimum);
    e.set_global(CASINO, casino);
    e.set_global(CASINO_DATA, 0u32);
    let player = e.global::<u32>(PLAYER_CHARACTER);
    let mut node = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005a_6260,
        crate::forms::globals::player_list(e, crate::word_as(player))
    );
    while node != 0 && slots_node_item(e, node) != 0 {
        let data = slots_node_item(e, node);
        let valid = e.mem.u32(data) != 0 && {
            let data = slots_node_item(e, node);
            let key = e.mem.u32(data);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(key))
            ) != 0
        };
        if !valid {
            show_message(e, NO_DATA_MESSAGE, MESSAGE_ICON, 0);
            return 0;
        }
        let casino = e.global::<u32>(CASINO);
        let key = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, casino));
        let data = slots_node_item(e, node);
        if key == e.mem.u32(data) {
            let data = slots_node_item(e, node);
            e.set_global(CASINO_DATA, data);
            break;
        }
        if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node)) == 0 {
            break;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    if e.global::<u32>(CASINO_DATA) == 0 {
        e.with_stack(4, |e, local| {
            let block = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, 0xcu32)
            )
            .addr();
            let data = if block != 0 {
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0073_3f50,
                    crate::interface::blackjack_menu::fn_00733f50(e, crate::word_as(block))
                )
                .addr()
            } else {
                0
            };
            e.mem.set_u32(local.addr(), data);
            let casino = e.global::<u32>(CASINO);
            let key = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, casino));
            let data = e.mem.u32(local.addr());
            e.mem.set_u32(data, key);
            e.mem.set_u32(data.wrapping_add(4), 0);
            let player = e.global::<u32>(PLAYER_CHARACTER);
            let list = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005a_6260,
                crate::forms::globals::player_list(e, crate::word_as(player))
            );
            if list == 0 || typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0072_6c60,
                    crate::interface::small_units::fn_00726c60(
                        e,
                        crate::word_as(list),
                        crate::word_as(local)
                    )
                );
            } else {
                crate::forms::unplaced_a_005::prepend(e, list, local);
            }
            let data = e.mem.u32(local.addr());
            e.set_global(CASINO_DATA, data);
        });
    }
    let player = e.global::<u32>(PLAYER_CHARACTER);
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_9b80,
        crate::ai::playercharacter_p4::fn_00969b80(e, crate::word_as(player))
    ) {
        e.with_stack(0x104, |e, buffer| {
            let player = e.global::<u32>(PLAYER_CHARACTER);
            let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_9b40,
                crate::ai::playercharacter_p4::fn_00969b40(e, crate::word_as(player))
            ))
            .u32();
            let setting = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, 0x011d_2ac0u32)
            );
            e.call(
                SLOTS_SPRINTF_S,
                &[buffer.addr(), 0x104, BANNED_FORMAT, setting, count],
            );
            show_message(e, buffer.addr(), MESSAGE_ICON, 0);
        });
        play_sound(e, SOUND_REFUSE);
        return 0;
    }
    let casino = e.global::<u32>(CASINO);
    let limits = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_4e60,
        crate::forms::fields::member_address_at_1e8(e, crate::word_as(casino))
    );
    let data = e.global::<u32>(CASINO_DATA);
    if e.mem.u32(data.wrapping_add(4)) as i32 >= e.mem.u32(limits.wrapping_add(0x28)) as i32 {
        let text = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, 0x011d_3abcu32)
        );
        refuse_with(e, text);
        return 0;
    }
    let casino = e.global::<u32>(CASINO);
    let item = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0073_16d0,
        crate::interface::interface_ranges::fn_007316d0(e, crate::word_as(casino))
    );
    let player = e.global::<u32>(PLAYER_CHARACTER);
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0057_5610,
        crate::ai::actor_core::item_count_in_container(
            e,
            crate::word_as(player),
            crate::word_as(item)
        )
    ))
    .i32()
        < e.global::<u32>(MIN_BET) as i32
    {
        let text = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, 0x011d_2424u32)
        );
        refuse_with(e, text);
        return 0;
    }
    let data = e.global::<u32>(CASINO_DATA);
    if (e.mem.u32(data.wrapping_add(4)) as i32) < needed && needed != 0 {
        let text = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, 0x011d_3594u32)
        );
        refuse_with(e, text);
        return 0;
    }
    if existing != 0 {
        e.vcall(existing, 0, &args![1u32]);
    }
    let root = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(interface))
    )
    .addr();
    let tile = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1b00,
        crate::dispatch::tile_graph::read_file(
            e,
            crate::word_as(root),
            crate::word_as(MENU_FILE_TEXT)
        )
    )
    .addr();
    let menu = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3c90,
        crate::dispatch::tile_graph::get_menu(e, crate::word_as(tile))
    )
    .addr();
    e.set_global(SLOT_MENU, menu);
    let created = slot_menu(e) != 0
        && {
            let menu = slot_menu(e);
            let class = e.vcall(menu, 0x34, &args![]).u32();
            class
                == engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x007c_1440,
                    crate::interface::fields::slotmachinemenu_return_constant(e)
                )
        }
        && e.global::<u32>(CASINO) != 0;
    if !created {
        let menu = slot_menu(e);
        if menu != 0 && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, menu)) != 0 {
            let menu = slot_menu(e);
            e.vcall(menu, 0, &args![1u32]);
        }
        return 0;
    }
    let menu = slot_menu(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_dc70,
        crate::dispatch::menu_archive::set_tile(
            e,
            crate::word_as(menu),
            crate::word_as(tile),
            crate::word_as(0u32)
        );
        words menu, tile, 0u32
    );
    let me = Ptr::<SlotMachineMenu>::new(slot_menu(e));
    if !typed_call!(crate::interface::FAMILY, 0x007c_1450, crate::interface::character_menus::slot_tiles_ready(e, me); inline)
    {
        e.call(DEBUG_MESSAGE, &args![CREATION_FAILED_TEXT]);
        return 0;
    }
    let depth = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfa7u32)); registers tile, 0xfa7u32).f64();
    let high: f64 = e.global(VALUE_6006_DOUBLE);
    let depth_matches = depth == high
        || {
            let depth = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfa7u32)); registers tile, 0xfa7u32).f64();
            let low: f64 = e.global(VALUE_102_DOUBLE);
            depth == low
        };
    if depth_matches {
        let maximum_depth = f64::from(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1530,
            crate::dispatch::tile_graph::get_maximum_depth(e)
        ));
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(0xfadu32), crate::word_as(x87_store32(maximum_depth)), 1u8); words tile, 0xfadu32, x87_store32(maximum_depth), 1u32);
    }
    play_sound(e, SOUND_OPEN);
    let player = e.global::<u32>(PLAYER_CHARACTER);
    let luck = e
        .call(
            GET_CLAMPED_ACTOR_VALUE,
            &args![player.wrapping_add(0xa4), 0xbu32],
        )
        .i32();
    let me = Ptr::<SlotMachineMenu>::new(slot_menu(e));
    e.set(me, SlotMachineMenu::iLuckSkill, luck);
    let minimum = e.global::<u32>(MIN_BET) as i32;
    e.set(me, SlotMachineMenu::iCurrentBet, minimum);
    let text = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, 0x011d_3804u32)
    );
    let trait_id = e.global::<u32>(LABEL_TRAIT);
    let target = e.mem.u32(slot_menu(e) + TILES);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(target), crate::word_as(trait_id), crate::word_as(text), 1u8); words target, trait_id, text, 1u32);
    let minimum = e.global::<u32>(MIN_BET);
    show_number(e, TILES, minimum);
    let text = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, 0x011d_3300u32)
    );
    let trait_id = e.global::<u32>(LABEL_TRAIT);
    let target = e.mem.u32(slot_menu(e) + TILES + 4);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(target), crate::word_as(trait_id), crate::word_as(text), 1u8); words target, trait_id, text, 1u32);
    let trait_id = e.global::<u32>(TABLE_TRAIT);
    let target = e.mem.u32(slot_menu(e) + TILES + 4);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1290,
        crate::dispatch::tile::poke(
            e,
            crate::word_as(target),
            crate::word_as(trait_id),
            crate::word_as(1.0f32.to_bits())
        )
    );
    let casino = e.global::<u32>(CASINO);
    let item = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0073_16d0,
        crate::interface::interface_ranges::fn_007316d0(e, crate::word_as(casino))
    );
    let player = e.global::<u32>(PLAYER_CHARACTER);
    let chips = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0057_5610,
        crate::ai::actor_core::item_count_in_container(
            e,
            crate::word_as(player),
            crate::word_as(item)
        )
    );
    let trait_id = e.global::<u32>(TABLE_TRAIT);
    let target = e.mem.u32(slot_menu(e) + TILES + 4);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(target),
            crate::word_as(trait_id),
            crate::word_as(chips)
        )
    );
    e.with_stack(0x40, |e, title| {
        let casino = e.global::<u32>(CASINO);
        let name = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0040_8da0, crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(casino.wrapping_add(0x18))));
        if engine_core::typed_call!(crate::forms::FAMILY, 0x0044_a670, crate::forms::debug_string::text_length(e, crate::word_as(name))) != 0 {
            let setting = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3df0, crate::game_update::readers::setting_string(e, crate::word_as(CHIP_SETTING)));
            let casino = e.global::<u32>(CASINO);
            let name = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0040_8da0, crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(casino.wrapping_add(0x18))));
            e.call(
                SLOTS_SPRINTF_S,
                &[title.addr(), 0x40, NAME_FORMAT, name, setting],
            );
        } else {
            let casino = e.global::<u32>(CASINO);
            let name = e.vcall(casino, 0x130, &args![]).u32();
            e.call(
                SLOTS_SPRINTF_S,
                &[title.addr(), 0x40, UNNAMED_FORMAT, name],
            );
        }
        let trait_id = e.global::<u32>(LABEL_TRAIT);
        let target = e.mem.u32(slot_menu(e) + TILES + 8);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(target), crate::word_as(trait_id), crate::word_as(title), 1u8); words target, trait_id, title, 1u32);
    });
    let target = e.mem.u32(slot_menu(e) + TILES + 8);
    let child = e
        .call(TILE_CHILD_BY_NAME, &args![target, CHIP_CHILD_NAME])
        .u32();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(child),
            crate::word_as(0xfa3u32),
            crate::word_as(0u32)
        )
    );
    let me = Ptr::<SlotMachineMenu>::new(slot_menu(e));
    typed_call!(crate::interface::FAMILY, 0x007c_5e60, crate::interface::character_menus::settle_idle_chips(e, me); inline);
    for (offset, setting) in [
        (0xacu32, 0x011d_2fd0u32),
        (0xb0, 0x011d_3354),
        (0xb4, 0x011d_487c),
        (0xb8, 0x011d_4054),
        (0xbc, 0x011d_37f8),
        (0xc4, 0x011d_387c),
    ] {
        let text = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(setting))
        );
        let target = e.mem.u32(slot_menu(e) + offset);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(target), crate::word_as(0xfc4u32), crate::word_as(text), 1u8); words target, 0xfc4u32, text, 1u32);
    }
    if e.mem.u32(slot_menu(e) + 0xc0) != 0 {
        let text = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, 0x011d_33fcu32)
        );
        let target = e.mem.u32(slot_menu(e) + 0xc0);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(target), crate::word_as(0xfc4u32), crate::word_as(text), 1u8); words target, 0xfc4u32, text, 1u32);
    }
    let me = Ptr::<SlotMachineMenu>::new(slot_menu(e));
    if !typed_call!(crate::interface::FAMILY, 0x007c_1490, crate::interface::character_menus::slot_machine_menu_initialize_casino_data(e, me); inline)
    {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007c_2420,
            crate::interface::components::slotmachinemenu_initialize_globals(e)
        );
        return 0;
    }
    let me = Ptr::<SlotMachineMenu>::new(slot_menu(e));
    typed_call!(crate::interface::FAMILY, 0x007c_1af0, crate::interface::character_menus::slot_machine_menu_prepare_3d_elements(e, me); inline);
    let menu = slot_menu(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_dc20,
        crate::dispatch::menu_archive::prepare_visibility(
            e,
            crate::word_as(menu),
            crate::word_as(0u32)
        );
        words menu, 0u32
    );
    tile
}

// Typed from 007c1450
pub fn slot_tiles_ready(e: &mut Engine, this: Ptr<SlotMachineMenu>) -> bool {
    (0..0xau32).all(|index| e.mem.u32(this.addr() + TILES + 4 * index) != 0)
}

// Typed from 007c1490
pub fn slot_machine_menu_initialize_casino_data(
    e: &mut Engine,
    this: Ptr<SlotMachineMenu>,
) -> bool {
    let base = this.addr();
    if e.global::<u32>(CASINO) == 0 {
        return false;
    }
    e.with_stack(0x208, |e, frame| {
        let path = frame.addr();
        let swapped = frame.addr() + 0x108;
        for index in 0..7u32 {
            let casino = e.global::<u32>(CASINO);
            if casino == 0 {
                continue;
            }
            let texture = engine_core::typed_call!(crate::forms::FAMILY, 0x0050_4e20, crate::forms::methods::get_stride_2(e, crate::word_as(casino), crate::word_as(index)));
            let name = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0040_8da0, crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(texture)));
            e.call(
                SLOTS_SPRINTF_S,
                &[
                    path,
                    0x104,
                    TEXTURE_FORMAT,
                    TEXTURE_FOLDER,
                    name,
                ],
            );
            engine_core::typed_call!(crate::forms::FAMILY, 0x004b_7240, crate::forms::impact_records::swap_platform_language_texture_path(e, crate::word_as(path), crate::word_as(swapped), crate::word_as(0x104u32)); registers path, swapped, 0x104u32);
            let maker = e.global::<u32>(TEXTURES);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_68c0, crate::cell_refs::tes::tes_create_texture_image(e, crate::word_as(maker), crate::word_as(swapped), crate::word_as(base + REEL_TEXTURES + 4 * index), 0u8, 0u8); words maker, swapped, base + REEL_TEXTURES + 4 * index, 0u32, 0u32);
        }
        e.call(
            SLOTS_SPRINTF_S,
            &[
                path,
                0x104,
                BLANK_FORMAT,
                BLANK_FOLDER,
                BLANK_NAME,
            ],
        );
        engine_core::typed_call!(crate::forms::FAMILY, 0x004b_7240, crate::forms::impact_records::swap_platform_language_texture_path(e, crate::word_as(path), crate::word_as(swapped), crate::word_as(0x104u32)); registers path, swapped, 0x104u32);
        let maker = e.global::<u32>(TEXTURES);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_68c0, crate::cell_refs::tes::tes_create_texture_image(e, crate::word_as(maker), crate::word_as(swapped), crate::word_as(base + 0x130), 0u8, 0u8); words maker, swapped, base + 0x130, 0u32, 0u32);
    });
    let path = casino_model_path(e, 7);
    let machine = load_model(e, path);
    e.set(this, SlotMachineMenu::pSlotMachineGeometry, machine);
    for (reel, path) in [
        LEFT_REEL_MODEL_PATH,
        MIDDLE_REEL_MODEL_PATH,
        RIGHT_REEL_MODEL_PATH,
    ]
    .into_iter()
    .enumerate()
    {
        let geometry = load_model(e, path);
        e.mem
            .set_u32(base + REEL_GEOMETRY + 4 * word(reel), geometry);
    }
    e.set(this, SlotMachineMenu::bRunScriptOnExit, false);
    typed_call!(crate::interface::FAMILY, 0x007c_16b0, crate::interface::character_menus::slot_machine_menu_setup_active_reels(e, this); inline)
}

// Typed from 007c16b0
pub fn slot_machine_menu_setup_active_reels(e: &mut Engine, this: Ptr<SlotMachineMenu>) -> bool {
    let base = this.addr();
    let mut placed = 0u32;
    for index in 0..0x1cu32 {
        e.mem.set_u32(base + ACTIVE_SYMBOLS + 4 * index, 0xe);
    }
    let mut counts = [0i32; 7];
    for (index, count) in counts.iter_mut().enumerate() {
        let casino = e.global::<u32>(CASINO);
        let limits = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_4e60,
            crate::forms::fields::member_address_at_1e8(e, crate::word_as(casino))
        );
        *count = e.mem.u32(limits.wrapping_add(8 + 4 * word(index))) as i32;
    }
    e.set(this, SlotMachineMenu::iNumActiveSymbols, 7);
    for count in counts {
        if count == 0 {
            let active = e.get(this, SlotMachineMenu::iNumActiveSymbols) - 1;
            e.set(this, SlotMachineMenu::iNumActiveSymbols, active);
        }
    }
    while (placed as i32) < 0x1c {
        let start = placed;
        let mut symbol = 0u32;
        for count in counts.iter_mut() {
            if *count != 0 {
                e.mem.set_u32(base + ACTIVE_SYMBOLS + 4 * placed, symbol);
                placed += 1;
                symbol += 1;
                e.mem.set_u32(base + ACTIVE_SYMBOLS + 4 * placed, symbol);
                placed += 1;
                *count -= 1;
            }
            symbol += 1;
        }
        if start == placed {
            e.with_stack(0x104, |e, buffer| {
                e.call(
                    SLOTS_SPRINTF_S,
                    &args![buffer, 0x104u32, NO_SYMBOLS_MESSAGE],
                );
                show_message(e, buffer.addr(), MESSAGE_ICON, 0);
            });
            play_sound(e, SOUND_REFUSE);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007c_2420,
                crate::interface::components::slotmachinemenu_initialize_globals(e)
            );
            return false;
        }
    }
    for reel in 0..3u32 {
        e.mem.set_u32(base + REEL_RESULTS + 4 * reel, reel * 2);
        e.mem.set_u32(base + REEL_START + 4 * reel, 0xe);
    }
    true
}

// Typed from 007c19c0
pub fn render_slot_machine(e: &mut Engine) {
    engine_core::native_draw::pass(e, engine_core::native_draw::Pass::Menu, draw_reel_scene);
}

// Typed from 007c1af0
pub fn slot_machine_menu_prepare_3d_elements(e: &mut Engine, this: Ptr<SlotMachineMenu>) {
    let base = this.addr();
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xacu32)
    );
    let node = if block != 0 {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x00a5_ecb0,
            crate::scene::node::node_new(e, crate::word_as(block), 0u32)
        )
        .addr()
    } else {
        0
    };
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(MODEL), crate::word_as(node))
    );
    for offset in [0x104u32, 0x108, 0x10c, 0x110] {
        let node = model(e);
        let child = e.mem.u32(base + offset);
        e.vcall(node, 0xdc, &args![child, 1u32]);
    }
    e.with_stack(0x6c, |e, frame| {
        let first = frame.addr();
        let second = frame.addr() + 0x24;
        let product = frame.addr() + 0x48;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, first));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, second));
        let angle = x87_quiet_bits(e.global::<u32>(MODEL_ROTATION));
        engine_core::typed_call!(crate::forms::FAMILY, 0x0052_4ac0, crate::forms::impact_records::nimatrix3_make_x_rotation(e, crate::word_as(first), crate::word_as(angle)); registers first, angle);
        let angle = x87_quiet_bits(e.global::<u32>(MODEL_ROTATION));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_0c90, crate::cell_refs::bgsdecalmanager::fn_004a0c90(e, crate::word_as(second), crate::word_as(angle)));
        let made = e
            .call(SLOTS_MATRIX_MULTIPLY, &args![first, product, second])
            .u32();
        let node = model(e);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_fa80, crate::cell_refs::reference_lifecycle::modelloader_initialize_count(e, crate::word_as(node), crate::word_as(made)); words node, made);
    });
    let x = x87_quiet_bits(e.global::<u32>(MODEL_X));
    let y = x87_quiet_bits(e.global::<u32>(MODEL_Y));
    let node = model(e);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_c1f0,
        crate::forms::run_004baf10::fn_004bc1f0(
            e,
            crate::word_as(node),
            crate::word_as(x),
            crate::word_as(y),
            crate::word_as(0.0f32.to_bits())
        )
    );
    reset_model_translate(e);
    let machine = e.get(this, SlotMachineMenu::pSlotMachineGeometry);
    let manager = e
        .call(SLOTS_GET_CONTROLLER, &args![machine, CONTROLLER_RTTI])
        .u32();
    if manager != 0 {
        e.set(this, SlotMachineMenu::pSlotAnimManager, manager);
        for (offset, name) in [
            (0x138u32, LEVER_SEQUENCE),
            (0x13c, COIN_SEQUENCE),
            (0x140, FIRST_PAYOUT_SEQUENCE),
            (0x144, SECOND_PAYOUT_SEQUENCE),
        ] {
            let manager = e.get(this, SlotMachineMenu::pSlotAnimManager);
            let sequence = sequence_by_name(e, manager, name);
            e.mem.set_u32(base + offset, sequence);
        }
        let manager = e.get(this, SlotMachineMenu::pSlotAnimManager);
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0048_fef0,
            crate::animation::anim_object::deactivate_all(
                e,
                crate::word_as(manager),
                crate::word_as(0.0f32.to_bits())
            )
        );
        let lever = e.get(this, SlotMachineMenu::pSlotLeverAnim);
        if lever != 0 {
            activate_on(e, manager, lever);
        }
        let machine = e.get(this, SlotMachineMenu::pSlotMachineGeometry);
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_d2d0, crate::nimain::time_controller::start_animations(e, crate::word_as(machine)); registers machine);
    }
    let mut managers = [0u32; 3];
    for (reel, manager) in managers.iter_mut().enumerate() {
        let geometry = e.mem.u32(base + REEL_GEOMETRY + 4 * word(reel));
        *manager = e
            .call(SLOTS_GET_CONTROLLER, &args![geometry, CONTROLLER_RTTI])
            .u32();
    }
    for (reel, manager) in managers.into_iter().enumerate() {
        let reel = word(reel);
        if manager == 0 {
            continue;
        }
        let sequence = sequence_by_name(e, manager, LEVER_SEQUENCE);
        e.mem.set_u32(base + REEL_ANIMATIONS + 4 * reel, sequence);
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0048_fef0,
            crate::animation::anim_object::deactivate_all(
                e,
                crate::word_as(manager),
                crate::word_as(0.0f32.to_bits())
            )
        );
        let sequence = e.mem.u32(base + REEL_ANIMATIONS + 4 * reel);
        if sequence != 0 {
            activate_on(e, manager, sequence);
        }
        let geometry = e.mem.u32(base + REEL_GEOMETRY + 4 * reel);
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_d2d0, crate::nimain::time_controller::start_animations(e, crate::word_as(geometry)); registers geometry);
    }
    reset_model_translate(e);
    let camera = typed_call!(crate::interface::FAMILY, 0x007c_2180, crate::interface::character_menus::create_slot_camera(e, this.cast()); inline);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(MENU_CAMERA),
            crate::word_as(camera)
        )
    );
    let scene = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 1u32)
    );
    let node = model(e);
    e.vcall(scene, 0xdc, &args![node, 1u32]);
    let node = model(e);
    let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, node));
    let radius = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(bound))
    );
    let scale: f64 = e.global(LIGHT_SCALE);
    let radius = x87_store32(x87_mul(radius, scale));
    let node = model(e);
    let scene = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 1u32)
    );
    engine_core::typed_call!(
        crate::scene_node::FAMILY,
        0x00b5_ca70,
        crate::scene_node::lists::add_all_lights_from_node(
            e,
            crate::word_as(scene),
            crate::word_as(node),
            crate::word_as(radius)
        )
    );
    typed_call!(crate::interface::FAMILY, 0x007c_4d70, crate::interface::character_menus::refresh_reel_faces(e, this); inline);
    typed_call!(crate::interface::FAMILY, 0x007c_40b0, crate::interface::character_menus::set_reel_faces(e, this); inline);
}

// Typed from 007c2180
pub fn create_slot_camera(e: &mut Engine, _this: Ptr) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x114u32)
    );
    let camera = if block != 0 {
        engine_core::typed_call!(
            crate::culling::FAMILY,
            0x00a7_12f0,
            crate::culling::camera::camera_new(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };

    e.with_stack(0x94, |e, frame| {
        let at = |offset: i32| frame.addr().wrapping_add((0x94 + offset) as u32);
        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_4430, crate::extra_data::records::color_new(e, crate::word_as(at(-0x28)), crate::word_as(0.0f32.to_bits()), crate::word_as(1.0f32.to_bits()), crate::word_as(1.0f32.to_bits()), crate::word_as(0.0f32.to_bits())));
        engine_core::typed_call!(crate::scene::FAMILY, 0x0071_2e60, crate::scene::frame::set_viewport(e, crate::word_as(camera), crate::word_as(at(-0x28))));
        engine_core::typed_call!(crate::culling::FAMILY, 0x00a7_1b70, crate::culling::camera::frustum_new(e, crate::word_as(at(-0x4c)), 0u32));
        let object = engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_c670, crate::game_update::readers::world_root(e));
        let far = e.vcall(object, 0x100, &args![]).f64();
        e.mem.set_u32(at(-0x38), x87_store32(far));
        let near = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3e20, crate::game_update::readers::setting_float(e, crate::word_as(NEAR_SETTING)));
        let near = x87_quiet_bits(e.mem.u32(near));
        e.mem.set_u32(at(-0x3c), near);
        let ratio = x87_store32(x87_div(
            x87_load32(e.mem.u32(at(-0x38))),
            x87_m32(e.mem.u32(at(-0x3c))),
        ));
        engine_core::typed_call!(crate::forms::FAMILY, 0x0050_7700, crate::forms::unplaced_a_004::set_float_fc(e, crate::word_as(camera), crate::word_as(x87_quiet_bits(ratio))));
        let width = if e.global::<u8>(WINDOWED) != 0 {
            e.global::<u32>(WIDTH) as i32
        } else {
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004d_c200, crate::cell_refs::fields::renderer_read_render_height(e))
        };
        let height = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004d_c1f0, crate::cell_refs::fields::renderer_read_render_width(e));
        let aspect = x87_store32(x87_div(f64::from(width), f64::from(height)));
        let scale = x87_quiet_bits(e.global::<u32>(CAMERA_SCALE));
        let fov = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3e20, crate::game_update::readers::setting_float(e, crate::word_as(FOV_SETTING)));
        let degrees: f64 = e.global(CAMERA_DEGREES);
        let half: f64 = e.global(CAMERA_HALF);
        let fov = x87_store32(x87_mul(x87_mul(x87_load32(e.mem.u32(fov)), degrees), half));
        let tangent = |e: &mut Engine| engine_core::typed_call!(crate::forms::FAMILY, 0x0057_dd70, crate::forms::fallout_shared::sqrt_estimate(e, crate::word_as(x87_quiet_bits(fov))); registers x87_quiet_bits(fov)).f64();
        let value = tangent(e);
        let left = x87_store32(x87_mul(-value, x87_m32(scale)));
        e.mem.set_u32(at(-0x4c), left);
        let value = tangent(e);
        let right = x87_store32(x87_mul(value, x87_m32(scale)));
        e.mem.set_u32(at(-0x48), right);
        let value = tangent(e);
        let bottom = x87_store32(x87_mul(x87_mul(-value, x87_m32(aspect)), x87_m32(scale)));
        e.mem.set_u32(at(-0x40), bottom);
        let value = tangent(e);
        let top = x87_store32(x87_mul(x87_mul(value, x87_m32(aspect)), x87_m32(scale)));
        e.mem.set_u32(at(-0x44), top);
        e.mem.set_u8(at(-0x34), 0);
        engine_core::typed_call!(crate::culling::FAMILY, 0x00a6_faf0, crate::culling::camera::set_view_frustum(e, crate::word_as(camera), crate::word_as(at(-0x4c))));
        let up = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(
                e,
                at(-0x68),
                0.0f32.to_bits(),
                0.0f32.to_bits(),
                1.0f32.to_bits()
            )
        );
        let target = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(
                e,
                at(-0x74),
                0.0f32.to_bits(),
                0.0f32.to_bits(),
                1.0f32.to_bits()
            )
        );
        { let arg0 = camera; let arg1 = target; let arg2 = up; engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_01b0, crate::nimain::camera::look_at_world_point(e, crate::word_as(arg0), crate::word_as(arg1), crate::word_as(arg2)); registers arg0, arg1, arg2) };
        engine_core::typed_call!(crate::interface::FAMILY, 0x0073_3fd0, crate::interface::blackjack_menu::fn_00733fd0(e, crate::word_as(camera), crate::word_as(1.0f32.to_bits())));
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(at(-0x18)), crate::word_as(0.0f32.to_bits()), 0u8, 0u8); words at(-0x18), 0.0f32.to_bits(), 0u32, 0u32);
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(camera), crate::word_as(at(-0x18))));
        let name = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_8170, crate::cell_refs::methods::fixed_string_construct(e, crate::word_as(at(-0x78)), crate::word_as(CAMERA_NAME))).addr();
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(camera), crate::word_as(name)); registers camera, name);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_81b0, crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(at(-0x78))));
    });
    camera
}

// Typed from 007c2460
pub fn slot_machine_menu_do_click(
    e: &mut Engine,
    this: Ptr<SlotMachineMenu>,
    id: u32,
    _unused_2: u32,
) {
    if e.get(this, SlotMachineMenu::eSlotState) != 6 {
        if e.get(this, SlotMachineMenu::eSlotState) == 4 {
            e.set(this, SlotMachineMenu::eSlotState, 5);
        }
        return;
    }
    let max_bet = |e: &Engine| e.global::<u32>(MAX_BET) as i32;
    match id.wrapping_sub(3) {
        0 => {
            if e.get(this, SlotMachineMenu::iChipCount) < e.get(this, SlotMachineMenu::iCurrentBet)
            {
                return;
            }
            e.set(this, SlotMachineMenu::iNextSoundIndex, 1);
            let drawn = e
                .inline_helper()
                .call(0x007c_56e0, &engine_core::args![this])
                .u32();
            e.set(this, SlotMachineMenu::eSpinResult, drawn as i32);
            let result = e.get(this, SlotMachineMenu::eSpinResult) as u32;
            let lucky = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007c_58f0,
                crate::interface::run_007c58f0::fn_007c58f0(
                    e,
                    crate::word_as(this),
                    crate::word_as(result)
                )
            );
            e.set(this, SlotMachineMenu::bLucky, lucky);
            let result = typed_call!(crate::interface::FAMILY, 0x007c_5760, crate::interface::character_menus::slot_machine_menu_interpret_spin(e, this); inline);
            e.set(this, SlotMachineMenu::eSpinResult, result as i32);
            e.set(this, SlotMachineMenu::eSlotState, 1);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004d_5c60,
                crate::forms::operations::misc_stat_manager_increment(e, crate::word_as(0x2au32))
            );
        }
        1 => {
            let previous = e.get(this, SlotMachineMenu::iCurrentBet);
            let bet = e.get(this, SlotMachineMenu::iCurrentBet);
            let step = if bet < 10 {
                1
            } else if bet < 0x28 {
                5
            } else if bet < 0x64 {
                10
            } else if bet < 0x1f4 {
                0x19
            } else {
                0x64
            };
            e.set(this, SlotMachineMenu::iCurrentBet, bet.wrapping_add(step));
            if e.get(this, SlotMachineMenu::iCurrentBet) > e.get(this, SlotMachineMenu::iChipCount)
            {
                let chips = e.get(this, SlotMachineMenu::iChipCount);
                e.set(this, SlotMachineMenu::iCurrentBet, chips);
            }
            if e.get(this, SlotMachineMenu::iCurrentBet) > max_bet(e) {
                let maximum = max_bet(e);
                e.set(this, SlotMachineMenu::iCurrentBet, maximum);
            }
            let bet = e.get(this, SlotMachineMenu::iCurrentBet) as u32;
            show_number(e, TILES, bet);
            if previous != e.get(this, SlotMachineMenu::iCurrentBet) {
                play_bet_sound(e, this);
            }
        }
        2 => {
            let previous = e.get(this, SlotMachineMenu::iCurrentBet);
            let bet = e.get(this, SlotMachineMenu::iCurrentBet);
            let lowered = if bet <= 10 {
                bet.wrapping_sub(1)
            } else {
                let step = if bet <= 0x28 {
                    5
                } else if bet <= 0x64 {
                    10
                } else if bet <= 0x1f4 {
                    0x19
                } else {
                    0x64
                };
                if bet % step != 0 {
                    bet / step * step
                } else {
                    bet - step
                }
            };
            e.set(this, SlotMachineMenu::iCurrentBet, lowered);
            let minimum = e.global::<u32>(MIN_BET) as i32;
            if e.get(this, SlotMachineMenu::iCurrentBet) < minimum {
                e.set(this, SlotMachineMenu::iCurrentBet, minimum);
            }
            let bet = e.get(this, SlotMachineMenu::iCurrentBet) as u32;
            show_number(e, TILES, bet);
            if previous != e.get(this, SlotMachineMenu::iCurrentBet) {
                play_sound(e, SOUND_LOWER);
                e.set(this, SlotMachineMenu::iNextSoundIndex, 1);
            }
        }
        3 => e.set(this, SlotMachineMenu::eSlotState, 4),
        4 => {
            if e.get(this, SlotMachineMenu::iCurrentBet) == max_bet(e) {
                return;
            }
            let maximum = max_bet(e);
            e.set(this, SlotMachineMenu::iCurrentBet, maximum);
            if e.get(this, SlotMachineMenu::iCurrentBet) > e.get(this, SlotMachineMenu::iChipCount)
            {
                let chips = e.get(this, SlotMachineMenu::iChipCount);
                e.set(this, SlotMachineMenu::iCurrentBet, chips);
            }
            let bet = e.get(this, SlotMachineMenu::iCurrentBet) as u32;
            show_number(e, TILES, bet);
            play_bet_sound(e, this);
        }
        5 => {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007c_2420,
                crate::interface::components::slotmachinemenu_initialize_globals(e)
            );
        }
        _ => {}
    }
}

// Typed from 007c2c70
pub fn slot_machine_menu_do_idle(e: &mut Engine, this: Ptr<SlotMachineMenu>) {
    let base = this.addr();
    let class = e.vcall(base, 0x34, &args![]).u32();
    let on_top = (engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_2450,
        crate::interface::interface_cpp::interface_is_top_menu_id(e, crate::word_as(class))
    ) != 0);
    if e.get(this, SlotMachineMenu::uiPrevIdleTick) == 0 {
        e.set_global(SPIN_TIME, 0.0f32.to_bits());
        e.set_global(LAST_STATE, 0u32);
    } else if on_top {
        let now = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(TIMER))
        );
        let elapsed = now.wrapping_sub(e.get(this, SlotMachineMenu::uiPrevIdleTick)) as i32;
        if e.global::<u32>(LAST_STATE) as i32 != e.get(this, SlotMachineMenu::eSlotState) {
            e.set_global(SPIN_TIME, 0.0f32.to_bits());
        } else {
            let thousand: f64 = e.global(SLOTS_THOUSAND_DOUBLE);
            let time = x87_add(
                x87_div(f64::from(elapsed), thousand),
                x87_m32(e.global::<u32>(SPIN_TIME)),
            );
            e.set_global(SPIN_TIME, x87_store32(time));
        }
    }
    let now = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(TIMER))
    );
    e.set(this, SlotMachineMenu::uiPrevIdleTick, now);
    let state = e.get(this, SlotMachineMenu::eSlotState);
    e.set_global(LAST_STATE, state as u32);
    if !on_top {
        let fade = x87_quiet_bits(e.global::<u32>(CURSOR_FADE));
        set_cursor_fade(e, fade);
    }
    match state {
        0 => e.set(this, SlotMachineMenu::eSlotState, 6),
        1 => idle_spinning(e, this),
        2 => idle_paying(e, this),
        3 => idle_coins(e, this),
        4 => idle_payout_list(e, this, PAYOUT_ANIMATIONS, true),
        5 => idle_payout_list(e, this, PAYOUT_ANIMATIONS + 4, false),
        6 => idle_betting(e, this),
        7 => idle_closing(e, this),
        _ => {}
    }
}

// Typed from 007c40b0
pub fn set_reel_faces(e: &mut Engine, this: Ptr<SlotMachineMenu>) {
    let base = this.addr();
    for reel in 0..3u32 {
        let result = e.mem.u32(base + REEL_RESULTS + 4 * reel) as i32;
        let start = e.mem.u32(base + REEL_START + 4 * reel) as i32;
        if result.wrapping_sub(start) == 0 {
            continue;
        }
        let wrap = |value: i32| if value > 6 { value - 7 } else { value };
        let textures: [i32; 8] = if result % 2 == 0 {
            let half = result / 2;
            [
                wrap(half + 3),
                7,
                wrap(half + 4),
                7,
                wrap(half + 5),
                7,
                wrap(half + 6),
                7,
            ]
        } else {
            [
                7,
                wrap((result + 3) / 2),
                7,
                wrap((result + 4) / 2),
                7,
                wrap((result + 5) / 2),
                7,
                wrap((result + 6) / 2),
            ]
        };
        for (step, texture) in textures.into_iter().enumerate() {
            let face = wrap_face(2 * reel as i32 + 4 + word(step) as i32);
            set_reel_face(e, this, reel, face, texture);
        }
    }
}

// Typed from 007c4d70
pub fn refresh_reel_faces(e: &mut Engine, this: Ptr<SlotMachineMenu>) {
    let base = this.addr();
    for reel in 0..3u32 {
        let result = e.mem.u32(base + REEL_RESULTS + 4 * reel) as i32;
        let start = e.mem.u32(base + REEL_START + 4 * reel) as i32;
        if result.wrapping_sub(start) == 0 {
            continue;
        }
        let (first, second, third, fourth, fifth, sixth) = if result % 2 == 0 {
            let half = result / 2;
            let mut above = half + 1;
            let mut below = half - 1;
            if above > 6 {
                above -= 7;
            }
            if below < 0 {
                below += 7;
            }
            (7, above, 7, half, 7, below)
        } else {
            let mut above = (result + 1) / 2;
            let mut top = (result + 3) / 2;
            let mut below = (result - 1) / 2;
            if above > 6 {
                above -= 7;
            }
            if top > 6 {
                top -= 7;
            }
            if below < 0 {
                below += 7;
            }
            (top, 7, above, 7, below, 7)
        };
        let reel_face = 2 * reel as i32;
        for (offset, texture) in [
            (3, first),
            (2, second),
            (1, third),
            (0, fourth),
            (-1, fifth),
            (-2, sixth),
        ] {
            set_reel_face(e, this, reel, wrap_face(reel_face + offset), texture);
        }
    }
}

// Typed from 007c5760
pub fn slot_machine_menu_interpret_spin(e: &mut Engine, this: Ptr<SlotMachineMenu>) -> u32 {
    let base = this.addr();
    let result = |e: &Engine, reel: u32| e.mem.u32(base + REEL_RESULTS + 4 * reel) as i32;
    let wild = (0..3u32).filter(|reel| result(e, *reel) == 0xc).count();
    let (left, middle, right) = (result(e, 0), result(e, 1), result(e, 2));
    if left == middle && left == right && middle % 2 == 0 {
        return 6;
    }
    if wild == 2 {
        return 5;
    }
    if wild == 1 {
        return 4;
    }
    if left == 0xc || middle == 0xc || right == 0xc {
        return 2;
    }
    if (middle == right && middle % 2 == 0)
        || (left == right && left % 2 == 0)
        || (middle == left && left % 2 == 0)
    {
        return 1;
    }
    0
}

// Typed from 007c5e60
pub fn settle_idle_chips(e: &mut Engine, this: Ptr<SlotMachineMenu>) {
    e.with_stack(0x110, |e, frame| {
        let counter = frame.addr() + 4;
        let buffer = frame.addr() + 8;
        e.mem.set_u32(frame.addr(), this.addr());
        let data = e.global::<u32>(CASINO_DATA);
        let count = e.mem.u32(data.wrapping_add(4));
        let setting = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3df0, crate::game_update::readers::setting_string(e, crate::word_as(CHIP_SETTING)));
        let casino = e.global::<u32>(CASINO);
        let name = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0040_8da0, crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(casino.wrapping_add(0x18))));
        e.call(
            SLOTS_SPRINTF_S,
            &[buffer, 0x104, CHIPS_FORMAT, name, setting, count],
        );
        let length = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0044_a670, crate::forms::debug_string::text_length(e, crate::word_as(buffer)))).i32();
        if length < 0x17 {
            let setting = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3df0, crate::game_update::readers::setting_string(e, crate::word_as(CHIP_SETTING)));
            let casino = e.global::<u32>(CASINO);
            let name = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0040_8da0, crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(casino.wrapping_add(0x18))));
            e.call(
                SLOTS_SPRINTF_S,
                &[buffer, 0x104, NAME_FORMAT, name, setting],
            );
            e.mem.set_u32(counter, 0);
            while (e.mem.u32(counter) as i32) < 0x17i32.wrapping_sub(length) {
                let step = e.mem.u32(counter);
                let at = buffer
                    .wrapping_add(length as u32)
                    .wrapping_add(step)
                    .wrapping_sub(1);
                e.mem.set_u8(at, 0x20);
                let step = e.mem.u32(counter);
                let at = buffer.wrapping_add(length as u32).wrapping_add(step);
                e.mem.set_u8(at, 0);
                let step = e.mem.u32(counter).wrapping_add(1);
                e.mem.set_u32(counter, step);
            }
            let data = e.global::<u32>(CASINO_DATA);
            let count = e.mem.u32(data.wrapping_add(4));
            e.call(
                SLOTS_SPRINTF_S,
                &[buffer, 0x104, PADDED_FORMAT, buffer, count],
            );
        }
        let trait_id = e.global::<u32>(LABEL_TRAIT);
        let menu_tile = e.mem.u32(this.addr() + 0xa8);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(menu_tile), crate::word_as(trait_id), crate::word_as(buffer), 1u8); words menu_tile, trait_id, buffer, 1u32);
    });
}

// Typed from 007c6120
pub fn special_book_menu_close(e: &mut Engine) {
    let class = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007c_6110,
        crate::interface::fields::specialbookmenu_return_constant(e)
    );
    let menu = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(class))
    );
    if menu == 0 {
        return;
    }
    let loader: u32 = e.global(MODEL_LOADER);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_a5e0,
        crate::cell_refs::tes_p2::fn_0045a5e0(
            e,
            crate::word_as(loader),
            crate::word_as(BOOK_MODEL_PATH)
        )
    );
    let object = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 1u32)
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004d_ef90,
        crate::scene::unplaced_a_004::node_clear_temp_effects(e, crate::word_as(object))
    );
    let object = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 1u32)
    );
    engine_core::typed_call!(
        crate::scene_node::FAMILY,
        0x00b5_d180,
        crate::scene_node::lists::queue_all_removals(e, crate::word_as(object))
    );
    let book: u32 = e.global(SPECIAL_BOOK_MENU);
    e.mem.set_u32(book.wrapping_add(0x5c), 0);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(POINTER), engine_core::Ptr::new(0))
    );
    let mut page = 0i32;
    while page < 9 {
        let offset = (page as u32) << 5;
        let book: u32 = e.global(SPECIAL_BOOK_MENU);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(book.wrapping_add(offset).wrapping_add(0x60)), 1u8); words book.wrapping_add(offset).wrapping_add(0x60), 1u32);
        let book: u32 = e.global(SPECIAL_BOOK_MENU);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(book.wrapping_add(offset).wrapping_add(0x70)), 1u8); words book.wrapping_add(offset).wrapping_add(0x70), 1u32);
        page += 1;
    }
    if e.global::<u32>(SPECIAL_BOOK_MENU) != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(menu),
                crate::word_as(0x1772u32),
                crate::word_as(1u32)
            )
        );
        let book: u32 = e.global(SPECIAL_BOOK_MENU);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_d910,
            crate::dispatch::menu_archive::start_fade_out(e, crate::word_as(book))
        );
    }
}

// Typed from 007c6200
pub fn special_book_menu_do_idle(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if !(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_2450,
        crate::interface::interface_cpp::interface_is_top_menu_id(
            e,
            crate::word_as(SPECIAL_BOOK_MENU_CLASS)
        )
    ) != 0)
    {
        return;
    }
    let holder: u32 = e.global(CONTROLS_HOLDER);
    let controls = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0087_7720,
        crate::game_update::readers::controls(e, crate::word_as(holder))
    );
    let language = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(LANGUAGE_SETTING))
    );
    let control = if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_8b20,
        crate::dispatch::forward::forward_strcmp(
            e,
            crate::word_as(language),
            crate::word_as(FRENCH_TEXT)
        )
    ))
    .u32()
        == 0
    {
        0x10u32
    } else {
        0x1e
    };
    if engine_core::typed_call!(crate::game_update::FAMILY, 0x00a2_4180, crate::game_update::controls::keyboard_state(e, crate::word_as(controls), crate::word_as(control), 1u32); registers controls, control, 1u32)
        .u32()
        != 0
    {
        e.vcall(base, 0xc, &args![4u32, 0u32]);
        return;
    }
    let geometry = e.mem.u32(base + BOOK_GEOMETRY);
    let mut node = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b230,
        crate::dispatch::scene::first_controller(e, crate::word_as(geometry))
    )
    .addr();
    if node != 0 {
        let root = node;
        let mut sequence = 0u32;
        if e.mem.u8(TURNED_FORWARD) == 0 || e.mem.i32(base + STATE) > 0 {
            sequence = turn_sequence(e, base, root);
        }
        let seconds = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x0084_d030,
            crate::scripts::run::float_at_c(e, crate::word_as(FRAME_TIMER))
        );
        let timer = x87_store32(x87_add(
            seconds,
            x87_m32(e.mem.u32(base + FRAME_ANIM_TIMER)),
        ));
        e.mem.set_u32(base + FRAME_ANIM_TIMER, timer);
        if sequence != 0 {
            let timer = x87_quiet_bits(e.mem.u32(base + FRAME_ANIM_TIMER));
            e.call(BOOK_SEQUENCE_UPDATE, &args![sequence, timer, 1u32]);
            let end = engine_core::typed_call!(crate::forms::FAMILY, 0x0050_8120, crate::forms::fields::read_f32_at_34(e, crate::word_as(sequence)); registers sequence).f64();
            let now = engine_core::typed_call!(crate::forms::FAMILY, 0x0050_8100, crate::forms::fields::read_f32_at_30(e, crate::word_as(sequence)); registers sequence).f64();

            let running = now > end && e.mem.i32(base + STATE) > 0;
            e.mem.set_u8(base + ANIM_FINISHED, u8::from(!running));
        } else {
            e.mem.set_u8(base + ANIM_FINISHED, 1);
        }
        while node != 0 {
            if engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0065_3270,
                crate::dispatch::scene::cast_if(
                    e,
                    crate::word_as(CONTROLLER_SOURCE_RTTI),
                    crate::word_as(node)
                )
            ) != 0
            {
                let timer = x87_quiet_bits(e.mem.u32(base + FRAME_ANIM_TIMER));
                e.with_stack(0xc, |e, translation| {
                    engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(translation), crate::word_as(timer), 0u8, 0u8); words translation, timer, 0u32, 0u32);
                    e.vcall(node, 0x94, &args![translation]);
                });
                break;
            }
            node = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x004a_8a90,
                crate::dispatch::scene::next_controller(e, crate::word_as(node))
            );
        }
    }
    e.with_stack(0xc, |e, translation| {
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(translation), crate::word_as(0.0f32.to_bits()), 0u8, 0u8); words translation, 0.0f32.to_bits(), 0u32, 0u32);
        let geometry = e.mem.u32(base + BOOK_GEOMETRY);
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(geometry), crate::word_as(translation)));
    });
}

// Typed from 007c6550
pub fn special_book_menu_do_click(e: &mut Engine, this: Ptr, button: u32, _unused_2: u32) {
    let base = this.addr();
    match button {
        0 | 1 => {
            if e.mem.u8(base + ANIM_FINISHED) != 0 {
                typed_call!(crate::interface::FAMILY, 0x007c_9dc0, crate::interface::character_menus::special_book_menu_turn_page(e, this, u8::from(button == 0)); inline);
                typed_call!(crate::interface::FAMILY, 0x007c_acd0, crate::interface::character_menus::special_book_menu_refresh_page(e, this); inline);
            }
        }
        2 | 3 => {
            let increase = button == 2;
            let mut value = 0i32;
            let mut base_value = 0i32;
            if {
                let parameters = args![this];
                e.inline_helper().call(0x007c_a030, &parameters).i32()
            } != -1
            {
                let index = {
                    let parameters = args![this];
                    e.inline_helper().call(0x007c_a030, &parameters).i32()
                } as u32;
                value = player_value(e, index);
                change_value(
                    e,
                    this,
                    |e| {
                        let parameters = args![this];
                        e.inline_helper().call(0x007c_a030, &parameters).i32()
                    } as u32,
                    value,
                    increase,
                );
                let index = {
                    let parameters = args![this];
                    e.inline_helper().call(0x007c_a030, &parameters).i32()
                } as u32;
                base_value = player_base_value(e, index);
            } else if engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x004b_71d0,
                crate::game_update::readers::platform_swap(e)
            ) && e.mem.i32(base + STATE) == 8
            {
                let index = e.mem.u32(base + INDEX_STATE).wrapping_add(4);
                value = player_value(e, index);
                change_value(e, this, |_| index, value, increase);
                base_value = player_base_value(e, index);
            }
            if value != base_value {
                play_sound_held(e, SPECIAL_NUMBER_SOUND);
            }
            typed_call!(crate::interface::FAMILY, 0x007c_acd0, crate::interface::character_menus::special_book_menu_refresh_page(e, this); inline);
        }
        4 => {
            if e.inline_helper()
                .call(0x0079_4d80, &engine_core::args![this])
                .u32()
                == e.mem.u32(base + AVAILABLE_POINTS)
            {
                typed_call!(crate::interface::FAMILY, 0x007c_6120, crate::interface::character_menus::special_book_menu_close(e); inline);
            } else {
                book_play_sound(e, ACTIVATE_NOTHING_SOUND);
            }
        }
        5 => {
            if e.mem.i32(base + STATE) < 9 {
                pick_button(e, this);
            }
        }
        6 => {
            if e.mem.i32(base + STATE) == 8 && e.mem.i32(base + INDEX_STATE) > 1 {
                let index = e.mem.u32(base + INDEX_STATE).wrapping_sub(1);
                e.mem.set_u32(base + INDEX_STATE, index);
                book_play_sound(e, SPECIAL_FOCUS_SOUND);
            }
            typed_call!(crate::interface::FAMILY, 0x007c_acd0, crate::interface::character_menus::special_book_menu_refresh_page(e, this); inline);
        }
        7 => {
            if e.mem.i32(base + STATE) == 8 && e.mem.i32(base + INDEX_STATE) < 7 {
                let index = e.mem.u32(base + INDEX_STATE).wrapping_add(1);
                e.mem.set_u32(base + INDEX_STATE, index);
                book_play_sound(e, SPECIAL_FOCUS_SOUND);
            }
            typed_call!(crate::interface::FAMILY, 0x007c_acd0, crate::interface::character_menus::special_book_menu_refresh_page(e, this); inline);
        }
        _ => {}
    }
}

// Typed from 007c6ce0
pub fn special_book_menu_init_book(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let loader: u32 = e.global(MODEL_LOADER);
    let model = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_7080,
        crate::cell_refs::model_requests::model_loader_load_file(
            e,
            crate::word_as(loader),
            crate::word_as(BOOK_MODEL_PATH),
            crate::word_as(0u32),
            crate::word_as(1u32),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    ; words loader, BOOK_MODEL_PATH, 0u32, 1u32, 0u32, 0u32, 0u32))
    .u32();
    e.mem.set_u32(book(e) + BOOK_GEOMETRY, model);
    let geometry = e.mem.u32(book(e) + BOOK_GEOMETRY);
    engine_core::typed_call!(crate::forms::FAMILY, 0x004b_7660, crate::forms::impact_records::swap_platform_language_textures(e, crate::word_as(geometry)); registers geometry);
    let geometry = e.mem.u32(book(e) + BOOK_GEOMETRY);
    let scale = x87_quiet_bits(e.mem.u32(BOOK_SCALE));
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0044_0490,
        crate::animation::bone::set_scale(e, crate::word_as(geometry), crate::word_as(scale))
    );
    let geometry = e.mem.u32(book(e) + BOOK_GEOMETRY);
    let z = x87_quiet_bits(e.mem.u32(BOOK_ROTATION_Z));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_c1f0,
        crate::forms::run_004baf10::fn_004bc1f0(
            e,
            crate::word_as(geometry),
            crate::word_as(0.0f32.to_bits()),
            crate::word_as(0.0f32.to_bits()),
            crate::word_as(z)
        )
    );
    let geometry = e.mem.u32(book(e) + BOOK_GEOMETRY);
    let angle = x87_quiet_bits(e.mem.u32(BOOK_ANGLE));
    engine_core::typed_call!(
        crate::sky::FAMILY,
        0x0064_04b0,
        crate::sky::runs::extra_data_floats(
            e,
            crate::word_as(geometry),
            crate::word_as(angle),
            1.0f32.to_bits(),
            0.0f32.to_bits(),
            0.0f32.to_bits()
        )
    );
    place_at_origin(e, |e| e.mem.u32(book(e) + BOOK_GEOMETRY));
    let seconds = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(FRAME_TIMER))
    );
    let timer = x87_store32(x87_add(
        seconds,
        x87_m32(e.mem.u32(book(e) + FRAME_ANIM_TIMER)),
    ));
    e.mem.set_u32(book(e) + FRAME_ANIM_TIMER, timer);
    let geometry = e.mem.u32(book(e) + BOOK_GEOMETRY);
    let mut node = e
        .call(BOOK_GET_CONTROLLER, &args![geometry, BOOK_CONTROLLER_RTTI])
        .u32();
    if node != 0 {
        let controller = node;
        let sequence = with_fixed_string(e, FORWARD_TEXT, |e, string| {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_a520,
                crate::forms::bgsopencloseform::fn_0047a520(
                    e,
                    crate::word_as(controller),
                    crate::word_as(string)
                )
            )
        });
        if sequence != 0 {
            start_sequence(e, controller, sequence);
        }
    }
    let geometry = e.mem.u32(base + BOOK_GEOMETRY);
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_d2d0, crate::nimain::time_controller::start_animations(e, crate::word_as(geometry)); registers geometry);
    while node != 0 {
        if engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3270,
            crate::dispatch::scene::cast_if(
                e,
                crate::word_as(CONTROLLER_SOURCE_RTTI),
                crate::word_as(node)
            )
        ) != 0
        {
            e.with_stack(0xc, |e, translation| {
                engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(translation), crate::word_as(0.0f32.to_bits()), 0u8, 0u8); words translation, 0.0f32.to_bits(), 0u32, 0u32);
                e.vcall(node, 0x94, &args![translation]);
            });
            break;
        }
        node = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_8a90,
            crate::dispatch::scene::next_controller(e, crate::word_as(node))
        );
    }
    place_at_origin(e, |e| e.mem.u32(base + BOOK_GEOMETRY));
    let geometry = e.mem.u32(book(e) + BOOK_GEOMETRY);
    let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, geometry));
    let radius = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(bound))
    );
    let factor: f64 = e.global(BOUND_SCALE_DOUBLE);
    let distance = x87_store32(x87_mul(radius, factor));
    let geometry = e.mem.u32(book(e) + BOOK_GEOMETRY);
    let object = e.vcall(geometry, 0xc, &args![]).u32();
    let scene = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 1u32)
    );
    let light = engine_core::typed_call!(
        crate::scene_node::FAMILY,
        0x00b5_ca70,
        crate::scene_node::lists::add_all_lights_from_node(
            e,
            crate::word_as(scene),
            crate::word_as(object),
            crate::word_as(x87_quiet_bits(distance))
        )
    );
    if light == 0 {
        add_book_light(e, distance);
    }
    let scene = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 1u32)
    );
    let geometry = e.mem.u32(book(e) + BOOK_GEOMETRY);
    e.vcall(scene, 0xdc, &args![geometry, 1u32]);
    e.with_stack(0x4b0, |e, frame| {
        let ebp = frame.addr() + 0x4b0;
        for step in BOOK_BUILD {
            build_step(e, base, ebp, step);
        }
    });
    typed_call!(crate::interface::FAMILY, 0x007c_add0, crate::interface::character_menus::special_book_menu_load_button_and_text_images(e, this); inline);
    for page in 0..9u32 {
        let texts = base + (page << 5) + PAGE_TEXT_ITEMS;
        run_items(e, |_| texts, 0);
        let buttons = base + (page << 5) + PAGES;
        run_items(e, |_| buttons, 4);
    }
}

// Typed from 007c99c0
pub fn special_book_menu_init_camera(e: &mut Engine, _this: Ptr) -> u32 {
    let memory = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x114u32)
    );
    let camera = if memory != 0 {
        engine_core::typed_call!(
            crate::culling::FAMILY,
            0x00a7_12f0,
            crate::culling::camera::camera_new(e, crate::word_as(memory))
        )
        .addr()
    } else {
        0
    };
    e.with_stack(0x78, |e, frame| {
        let ebp = frame.addr() + 0x78;
        let viewport = local(ebp, -0x28);
        let frustum = local(ebp, -0x4c);
        let one = 1.0f32.to_bits();
        let zero = 0.0f32.to_bits();
        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_4430, crate::extra_data::records::color_new(e, crate::word_as(viewport), crate::word_as(zero), crate::word_as(one), crate::word_as(one), crate::word_as(zero)));
        if e.mem.u8(VIEWPORT_FLAG) != 0 {
            for word in 0..4u32 {
                let value = e.mem.u32(VIEWPORT + 4 * word);
                e.mem.set_u32(viewport + 4 * word, value);
            }
        }
        engine_core::typed_call!(crate::scene::FAMILY, 0x0071_2e60, crate::scene::frame::set_viewport(e, crate::word_as(camera), crate::word_as(viewport)));
        engine_core::typed_call!(crate::culling::FAMILY, 0x00a7_1b70, crate::culling::camera::frustum_new(e, crate::word_as(frustum), 0u32));
        let scene = engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_c670, crate::game_update::readers::world_root(e));
        let far = x87_store32(e.vcall(scene, 0x100, &args![]).f64());
        e.mem.set_u32(local(ebp, -0x38), far);
        let setting = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3e20, crate::game_update::readers::setting_float(e, crate::word_as(CAMERA_FAR_SETTING)));
        let near = x87_quiet_bits(e.mem.u32(setting));
        e.mem.set_u32(local(ebp, -0x3c), near);
        let quotient = x87_store32(x87_div(
            x87_load32(e.mem.u32(local(ebp, -0x38))),
            x87_m32(e.mem.u32(local(ebp, -0x3c))),
        ));
        engine_core::typed_call!(crate::forms::FAMILY, 0x0050_7700, crate::forms::unplaced_a_004::set_float_fc(e, crate::word_as(camera), crate::word_as(x87_quiet_bits(quotient))));
        let width = if e.mem.u8(VIEWPORT_FLAG) != 0 {
            e.mem.u32(VIEWPORT_WIDTH)
        } else {
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004d_c200, crate::cell_refs::fields::renderer_read_render_height(e))).u32()
        };
        let height = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004d_c1f0, crate::cell_refs::fields::renderer_read_render_width(e))).u32();

        let aspect = x87_store32(x87_div(f64::from(width as i32), f64::from(height as i32)));
        let scale = x87_quiet_bits(e.mem.u32(FRUSTUM_SCALE));
        let setting = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3e20, crate::game_update::readers::setting_float(e, crate::word_as(CAMERA_FOV_SETTING)));
        let radians: f64 = e.global(DEGREES_TO_RADIANS_DOUBLE);
        let factor: f64 = e.global(FOV_FACTOR_DOUBLE);
        let fov = x87_store32(x87_mul(
            x87_mul(x87_load32(e.mem.u32(setting)), radians),
            factor,
        ));
        let half = |e: &mut Engine| {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0057_dd70, crate::forms::fallout_shared::sqrt_estimate(e, crate::word_as(x87_quiet_bits(fov))); registers x87_quiet_bits(fov))
                .f64()
        };
        let value = half(e);
        let left = x87_store32(x87_mul(-value, x87_m32(scale)));
        e.mem.set_u32(local(ebp, -0x4c), left);
        let value = half(e);
        let right = x87_store32(x87_mul(value, x87_m32(scale)));
        e.mem.set_u32(local(ebp, -0x48), right);
        let value = half(e);
        let bottom = x87_store32(x87_mul(x87_mul(-value, x87_m32(aspect)), x87_m32(scale)));
        e.mem.set_u32(local(ebp, -0x40), bottom);
        let value = half(e);
        let top = x87_store32(x87_mul(x87_mul(value, x87_m32(aspect)), x87_m32(scale)));
        e.mem.set_u32(local(ebp, -0x44), top);
        e.mem.set_u8(local(ebp, -0x34), 0);
        engine_core::typed_call!(crate::culling::FAMILY, 0x00a6_faf0, crate::culling::camera::set_view_frustum(e, crate::word_as(camera), crate::word_as(frustum)));
        engine_core::typed_call!(crate::forms::FAMILY, 0x004b_c1f0, crate::forms::run_004baf10::fn_004bc1f0(e, crate::word_as(camera), crate::word_as(zero), crate::word_as(zero), crate::word_as(one)));
        let translation = local(ebp, -0x18);
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(translation), crate::word_as(zero), 0u8, 0u8); words translation, zero, 0u32, 0u32);
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(camera), crate::word_as(translation)));
        let up = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, local(ebp, -0x68), zero, one, zero)
        );
        let target = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, local(ebp, -0x74), zero, zero, zero)
        );
        { let arg0 = camera; let arg1 = target; let arg2 = up; engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_01b0, crate::nimain::camera::look_at_world_point(e, crate::word_as(arg0), crate::word_as(arg1), crate::word_as(arg2)); registers arg0, arg1, arg2) };
        engine_core::typed_call!(crate::interface::FAMILY, 0x0073_3fd0, crate::interface::blackjack_menu::fn_00733fd0(e, crate::word_as(camera), crate::word_as(one)));
    });
    with_fixed_string(e, CAMERA_NAME_TEXT, |e, name| {
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(camera), crate::word_as(name)); registers camera, name);
    });
    camera
}

// Typed from 007c9ca0
pub fn render_book_scene(e: &mut Engine) {
    engine_core::native_draw::pass(e, engine_core::native_draw::Pass::Menu, draw_book_scene);
}

// Typed from 007c9dc0
pub fn special_book_menu_turn_page(e: &mut Engine, this: Ptr, forward: u8) -> bool {
    let base = this.addr();
    let page = e.mem.i32(base + STATE);
    if forward != 0 {
        e.mem.set_u8(TURNED_FORWARD, 1);
        if page >= 9 {
            return false;
        }
        e.mem.set_u32(base + STATE, page.wrapping_add(1) as u32);
    } else {
        e.mem.set_u8(TURNED_FORWARD, 0);
        if page < 1 {
            return false;
        }
        e.mem.set_u32(base + STATE, page.wrapping_sub(1) as u32);
    }
    play_sound_held(e, PAGE_TURN_SOUND);
    let geometry = e.mem.u32(book(e) + BOOK_GEOMETRY);
    let controller = e
        .call(BOOK_GET_CONTROLLER, &args![geometry, BOOK_CONTROLLER_RTTI])
        .u32();
    if controller != 0 {
        let mut sequence = 0u32;
        if e.mem.u8(TURNED_FORWARD) == 0 || e.mem.i32(base + STATE) > 0 {
            sequence = turn_sequence(e, base, controller);
        }
        if sequence != 0 {
            start_sequence(e, controller, sequence);
        }
    }
    true
}

// Typed from 007ca080
pub fn create_book_button(e: &mut Engine, this: Ptr, click: u32, refresh: u32, name: u32) -> Ptr {
    let base = this.addr();
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + 8),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u32(base, click);
    e.mem.set_u32(base + 4, refresh);
    let node = book_child(e, name);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(base + 8), crate::word_as(node))
    );
    let node = book_child(e, name);
    let property = texturing_property(e, node);
    e.mem.set_u32(base + 0xc, property);
    this
}

// Typed from 007ca200
#[allow(clippy::too_many_arguments)] // The executable's vararg constructor ABI.
pub fn build_actor_value_button(
    e: &mut Engine,
    this: u32,
    click: u32,
    refresh: u32,
    name: u32,
    value: u32,
    count: i32,
    items: impl engine_core::abi::Arg,
) -> u32 {
    typed_call!(crate::interface::FAMILY, 0x007c_a080, crate::interface::character_menus::create_book_button(e, Ptr::new(this), click, refresh, name); inline);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_3f00,
        crate::interface::menu_manager_p2::fn_00723f00(e, crate::word_as(this + 0x14))
    );
    e.mem.set_u32(this + 0x24, value);
    let items = args![items];
    let size = word(items.len()) * 4;
    e.with_stack(size.max(4), |e, slots| {
        for (index, word) in items.iter().enumerate() {
            e.mem.set_u32(slots.addr() + 4 * super::word(index), *word);
        }
        let mut index = 0i32;
        while index < count {
            let slot = slots.addr().wrapping_add((index as u32).wrapping_mul(4));
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x007c_b2e0,
                crate::ai::components::hitdata_update_array_reserve_slot(
                    e,
                    crate::word_as(this + 0x14),
                    crate::word_as(slot)
                )
            );
            index += 1;
        }
    });
    this
}

// Typed from 007ca2c0
pub fn create_text_item(
    e: &mut Engine,
    this: Ptr,
    callback: u32,
    first: u32,
    second: u32,
    value: u32,
) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, callback);
    e.mem.set_u32(base + 0x14, value);
    let node = book_child(e, first);
    e.mem.set_u32(base + 0xc, node);
    let node = e.mem.u32(base + 0xc);
    let property = texturing_property(e, node);
    e.mem.set_u32(base + 4, property);
    if second != 0 {
        let node = book_child(e, second);
        e.mem.set_u32(base + 0x10, node);
        let node = e.mem.u32(base + 0x10);
        let property = texturing_property(e, node);
        e.mem.set_u32(base + 8, property);
    }
    this
}

// Typed from 007ca5f0
pub fn show_remaining_points(e: &mut Engine, item: u32) {
    if e.mem.u32(item + 4) == 0 || e.mem.u32(item + 8) == 0 {
        return;
    }
    let used = book_points_used(e);
    let left = e.mem.u32(book(e) + AVAILABLE_POINTS).wrapping_sub(used) as i32;
    if left == 0 {
        let node = e.mem.u32(item + 0xc);
        set_hidden(e, node, 1);
        let node = e.mem.u32(item + 0x10);
        set_hidden(e, node, 1);
        return;
    }
    let tens = left.wrapping_div(10);
    let ones = left.wrapping_rem(10);
    if tens > 0 {
        let node = e.mem.u32(item + 0xc);
        set_hidden(e, node, 0);
        let slot = book(e)
            .wrapping_add((tens as u32).wrapping_mul(4))
            .wrapping_add(DIGIT_TEXTURES);
        let digit = super::components::component_pointer(e, slot);
        let property = e.mem.u32(item + 4);
        show_texture(e, property, digit);
    } else {
        let node = e.mem.u32(item + 0xc);
        set_hidden(e, node, 1);
    }
    let node = e.mem.u32(item + 0x10);
    set_hidden(e, node, 0);
    let slot = book(e)
        .wrapping_add((ones as u32).wrapping_mul(4))
        .wrapping_add(DIGIT_TEXTURES);
    let digit = super::components::component_pointer(e, slot);
    let property = e.mem.u32(item + 8);
    show_texture(e, property, digit);
}

// Typed from 007cacd0
pub fn special_book_menu_refresh_page(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.i32(base + STATE) >= 9 {
        return;
    }
    run_items(e, |e| page_array(e, base, true), 0);
    run_items(e, |e| page_array(e, base, false), 4);
}

// Typed from 007cadd0
pub fn special_book_menu_load_button_and_text_images(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(0x22c, |e, frame| {
        let ebp = frame.addr() + 0x22c;
        let name = local(ebp, -0x218);
        let path = local(ebp, -0x110);
        let platform = local(ebp, -0x220);
        let create = |e: &mut Engine, slot: u32| {
            let tes: u32 = e.global(TES_OBJECT);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_68c0, crate::cell_refs::tes::tes_create_texture_image(e, crate::word_as(tes), crate::word_as(path), crate::word_as(slot), 0u8, 0u8); words tes, path, slot, 0u32, 0u32);
        };
        let swap = |e: &mut Engine| {
            engine_core::typed_call!(crate::forms::FAMILY, 0x004b_7240, crate::forms::impact_records::swap_platform_language_texture_path(e, crate::word_as(name), crate::word_as(path), crate::word_as(0x104u32)); registers name, path, 0x104u32);
        };
        for index in 0..0xbu32 {
            e.call(
                FORMAT,
                &args![
                    name,
                    0x104u32,
                    NUMBERED_FORMAT,
                    TERMINALS_PATH,
                    NUMBER_IMAGE,
                    index
                ],
            );
            swap(e);
            create(e, base + DIGIT_TEXTURES + 4 * index);
        }
        for index in 1..5u32 {
            e.call(
                FORMAT,
                &args![
                    name,
                    0x104u32,
                    NUMBERED_FORMAT,
                    ENGLISH_TERMINALS_PATH,
                    MESSAGE_IMAGE,
                    index
                ],
            );
            swap(e);
            create(e, base + 0x1a8 + 4 * index);
        }
        let folder = if engine_core::typed_call!(crate::interface::FAMILY, 0x0070_9d40, crate::interface::interface_cpp_p3::fn_00709d40(e)) {
            XBOX_TEXT
        } else {
            PC_TEXT
        };
        engine_core::typed_call!(crate::crt::FAMILY, 0x0040_6d30, crate::crt::game_wrappers::strcpy_s(e, crate::word_as(platform), 5u32, crate::word_as(folder)));
        for (image, slot) in BUTTON_IMAGES {
            match image {
                ImagePath::Platform(file) => {
                    e.call(
                        FORMAT,
                        &args![
                            path,
                            0x104u32,
                            PLATFORM_FORMAT,
                            TERMINALS_PATH,
                            platform,
                            file
                        ],
                    );
                }
                ImagePath::Language(file) => {
                    e.call(
                        FORMAT,
                        &args![name, 0x104u32, IMAGE_FORMAT, TERMINALS_PATH, file],
                    );
                    swap(e);
                }
            }
            create(e, base + slot);
        }
    });
}

// Typed from 007e1b10
pub fn surgery_menu_do_click(e: &mut Engine, this: Ptr, tile: u32, _unused: u32) {
    let base = this.addr();
    lazy_trait(
        e,
        CLICK_TRAIT_GUARD,
        1,
        STIMPAK_COUNT_NAME,
        STIMPAK_COUNT_TRAIT,
    );
    lazy_trait(
        e,
        CLICK_TRAIT_GUARD,
        2,
        MORPHINE_COUNT_NAME,
        MORPHINE_COUNT_TRAIT,
    );
    let id = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_0010,
        crate::interface::menu_manager::fn_00720010(e, crate::word_as(base), crate::word_as(tile))
    );
    let q = x87_quiet_bits;
    match id {
        1 => {
            let parameters = args![];
            e.inline_helper().call(0x007e_1980, &parameters);
        }
        2 => {
            let object = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0058_db10,
                crate::forms::bgs_default_object_manager::get_default_object(e, 4u32)
            );
            let effects = if object != 0 { object + 0x30 } else { 0 };
            let player = e.global::<u32>(SURGERY_PLAYER);
            let affected = e
                .call(
                    MAGIC_TARGET_IS_SPELL_TARGET,
                    &args![player + 0x94, effects, 1u32],
                )
                .u8();
            let limb = e.mem.u32(base + 0xc0);
            let player = e.global::<u32>(SURGERY_PLAYER);
            let condition = e.vcall(player + 0xa4, 0xc, &args![limb]).f64();
            let condition = x87_store32(condition);
            let player = e.global::<u32>(SURGERY_PLAYER);
            let luck = e.vcall(player + 0xa4, 8, &args![0x25u32]).u32();
            e.with_stack(0x20, |e, frame| {
                let ebp = frame.addr() + 0x20;
                let (success, damage) = (ebp - 0x14, ebp - 0x1c);
                engine_core::typed_call!(crate::forms::FAMILY, 0x00648fa0, crate::forms::forms_016::game_play_formulas_get_surgery_auto_attempt_percentages(e, crate::word_as(success), crate::word_as(damage), crate::word_as(luck), crate::word_as(u32::from(affected)), crate::word_as(condition)));
                let hundred = q(e.global::<u32>(HUNDRED));
                let percent = typed_call!(crate::interface::FAMILY, 0x007e_58e0, crate::interface::character_menus::surgery_menu_get_limb_percent_from_sequences(e, this); inline);
                let healed = x87_add(
                    x87_mul(f64::from(percent), e.global::<f64>(HUNDRED_DOUBLE)),
                    x87_m32(e.mem.u32(success)),
                );
                let healed = x87_store32(healed);
                let capped = engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_ebd0, crate::draw_f::helpers::float_min(e, crate::word_as(q(healed)), crate::word_as(hundred)); registers q(healed), hundred).f64();
                let capped = x87_store32(capped);
                let left = x87_store32(x87_sub(
                    1.0,
                    x87_div(x87_load32(capped), e.global::<f64>(HUNDRED_DOUBLE)),
                ));
                typed_call!(crate::interface::FAMILY, 0x007e_59f0, crate::interface::character_menus::surgery_menu_set_limb_sequences(e, this, f32::from_bits(q(left))); inline);
                let shown = e
                    .inline_helper()
                    .call(0x007e_5590, &engine_core::args![this])
                    .i32();
                let limb = e.mem.u32(base + 0xc0);
                let player = e.global::<u32>(SURGERY_PLAYER);
                let current = e.vcall(player + 0xa4, 8, &args![limb]).i32();
                let change = x87_store32(f64::from(shown.wrapping_sub(current)));
                let limb = e.mem.u32(base + 0xc0);
                let player = e.global::<u32>(SURGERY_PLAYER);
                engine_core::typed_call!(crate::ai::FAMILY, 0x0088_b740, crate::ai::actor_p2_sight::restore_actor_value(e, crate::word_as(player), crate::word_as(limb), crate::word_as(change)));
                let hurt = x87_store32(-x87_load32(e.mem.u32(damage)));
                let player = e.global::<u32>(SURGERY_PLAYER);
                e.vcall(player, 0x3ac, &args![0x10u32, hurt, 0u32]);
            });
            let me = e.global::<u32>(SURGERY_MENU_ME);
            let wound = typed_call!(crate::interface::FAMILY, 0x007e_5720, crate::interface::character_menus::surgery_menu_get_current_limb_wound(e, Ptr::new(me)); inline);
            e.mem.set_u8(wound + 0xc, 1);
        }
        4 => {
            let me = e.global::<u32>(SURGERY_MENU_ME);
            let stimpaks = e.mem.u32(me + 0xbc);
            if stimpaks != 0
                && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, stimpaks))
                    .into_ret()
                    .i32()
                    > 0
            {
                let count = menu_trait_float(e, this, STIMPAK_COUNT_TRAIT);
                let count = x87_store32(x87_sub(count, e.global::<f64>(ONE)));
                let which = e.global::<u32>(STIMPAK_COUNT_TRAIT);
                let tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, base));
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(which), crate::word_as(q(count)), 1u8); words tile, which, q(count), 1u32);
                let me = e.global::<u32>(SURGERY_MENU_ME);
                let stimpaks = e.mem.u32(me + 0xbc);
                let extra = first_extra(e, stimpaks);
                let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, stimpaks));
                let item = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, stimpaks));
                let player = e.global::<u32>(SURGERY_PLAYER);
                engine_core::typed_call!(crate::ai::FAMILY, 0x0088_c650, crate::ai::actor_p2_equip::queue_equip_object(e, crate::word_as(player), crate::word_as(item), crate::word_as(count), crate::word_as(extra), 0u8, 0u8, 1u8); words player, item, count, extra, 0u32, 0u32, 1u32);
            }
            {
                let parameters = args![this, 3];
                e.inline_helper().call(0x007e_5c80, &parameters);
            };
        }
        5 => {
            let count = menu_trait_float(e, this, MORPHINE_COUNT_TRAIT);
            if count > e.global::<f64>(SURGERY_ZERO_DOUBLE) {
                let object = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0058_db10,
                    crate::forms::bgs_default_object_manager::get_default_object(e, 4u32)
                );
                let player = e.global::<u32>(SURGERY_PLAYER);
                let entry = e
                    .call(REFERENCE_GET_INVENTORY_ITEM, &args![player, object, 0u32])
                    .u32();
                let count = menu_trait_float(e, this, MORPHINE_COUNT_TRAIT);
                let count = x87_store32(x87_sub(count, e.global::<f64>(ONE)));
                let which = e.global::<u32>(MORPHINE_COUNT_TRAIT);
                let tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, base));
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(which), crate::word_as(q(count)), 1u8); words tile, which, q(count), 1u32);
                let extra = first_extra(e, entry);
                let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry));
                let object = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0058_db10,
                    crate::forms::bgs_default_object_manager::get_default_object(e, 4u32)
                );
                let player = e.global::<u32>(SURGERY_PLAYER);
                engine_core::typed_call!(crate::ai::FAMILY, 0x0088_c650, crate::ai::actor_p2_equip::queue_equip_object(e, crate::word_as(player), crate::word_as(object), crate::word_as(count), crate::word_as(extra), 0u8, 0u8, 1u8); words player, object, count, extra, 0u32, 0u32, 1u32);
                if entry != 0 {
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_59e0,
                        crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                            e,
                            crate::word_as(entry),
                            1u32
                        )
                    );
                }
                let pain = x87_sub(
                    x87_load32(e.mem.u32(base + 0xac)),
                    e.global::<f64>(TWENTY_FIVE_DOUBLE),
                );
                e.mem.set_u32(base + 0xac, x87_store32(pain));
                let wound = menu_trait_float(e, this, WOUND_TRAIT);
                if wound >= e.global::<f64>(TWENTY_FIVE_DOUBLE) {
                    let wound = menu_trait_float(e, this, WOUND_TRAIT);
                    let wound = x87_store32(x87_sub(wound, e.global::<f64>(TWENTY_FIVE_DOUBLE)));
                    let which = e.global::<u32>(WOUND_TRAIT);
                    let tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, base));
                    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(which), crate::word_as(q(wound)), 1u8); words tile, which, q(wound), 1u32);
                } else {
                    let which = e.global::<u32>(WOUND_TRAIT);
                    let tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, base));
                    engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x0070_0320,
                        crate::dispatch::tile::set_int(
                            e,
                            crate::word_as(tile),
                            crate::word_as(which),
                            crate::word_as(0u32)
                        )
                    );
                }
            }
            {
                let parameters = args![this, 2];
                e.inline_helper().call(0x007e_5c80, &parameters);
            };
        }
        14 | 15 => {
            let old = e.mem.u32(base + 0xc0) as i32;
            if let Some(limb) = neighbour_limb(old, id == 14) {
                e.mem.set_u32(base + 0xc0, limb as u32);
            }
            show_chosen_limb(e, this, old);
        }
        _ => {}
    }
}

// Typed from 007e23c0
pub fn surgery_menu_do_idle(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if !(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_2450,
        crate::interface::interface_cpp::interface_is_top_menu_id(
            e,
            crate::word_as(SURGERY_MENU_CLASS)
        )
    ) != 0)
    {
        let which = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(IS_TOP_MENU_NAME))
            )
            .to_ne_bytes(),
        );
        let tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, base));
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(which),
                crate::word_as(0u32)
            )
        );
        return;
    }
    let which = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(IS_TOP_MENU_NAME))
        )
        .to_ne_bytes(),
    );
    let tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, base));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(which),
            crate::word_as(1u32)
        )
    );
    typed_call!(crate::interface::FAMILY, 0x007e_5a90, crate::interface::character_menus::surgery_menu_update_animations(e, this); inline);
    let mut idle = false;
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    ) {
        if engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_7a40,
            crate::interface::interface_manager_p2::interface_manager_check_menu_button(
                e,
                crate::word_as(9u32),
                crate::word_as(1u32)
            )
        ) == 2
        {
            let tile = e.mem.u32(base + 0x44);
            let x = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfa1u32)); registers tile, 0xfa1u32).f64();
            e.mem.set_u32(base + 0x74, x87_store32(x));
            let tile = e.mem.u32(base + 0x44);
            let y = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfa2u32)); registers tile, 0xfa2u32).f64();
            e.mem.set_u32(base + 0x78, x87_store32(y));
        }
        if engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_7a40,
            crate::interface::interface_manager_p2::interface_manager_check_menu_button(
                e,
                crate::word_as(9u32),
                crate::word_as(1u32)
            )
        ) == 0
        {
            typed_call!(crate::interface::FAMILY, 0x007e_3890, crate::interface::character_menus::surgery_menu_update_tool_location(e, this, true); inline);
            typed_call!(crate::interface::FAMILY, 0x007e_28b0, crate::interface::character_menus::surgery_menu_burn_flesh(e, this); inline);
        } else {
            idle = true;
        }
    } else {
        let holder = e.global::<u32>(INPUT_HOLDER);
        let device = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0087_7720,
            crate::game_update::readers::controls(e, crate::word_as(holder))
        );
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x00a2_4660,
            crate::game_update::controls::control_state(
                e,
                crate::word_as(device),
                crate::word_as(4u32),
                1u32
            )
        ))
        .u32()
            != 0
        {
            let manager = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x004b_7210,
                crate::game_update::readers::platform_swap_word(e)
            );
            let x = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0074_7d00,
                crate::interface::caravan_menu::fn_00747d00(e, crate::word_as(manager))
            );
            e.mem.set_u32(base + 0x74, x87_store32(f64::from(x)));
            let y = engine_core::typed_call!(crate::interface::FAMILY,0x0073_b020,crate::interface::book::cursor_y(e,crate::word_as(manager)); registers manager).i32();
            e.mem.set_u32(base + 0x78, x87_store32(f64::from(y)));
        }
        let inside = typed_call!(crate::interface::FAMILY, 0x007e_4540, crate::interface::character_menus::is_surgery_window_open(e, this); inline);
        let alpha = if inside { 0u32 } else { 0xff };
        let manager = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::platform_swap_word(e)
        );
        let menu_tile = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, manager));
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(menu_tile),
                crate::word_as(0xfa9u32),
                crate::word_as(alpha)
            )
        );
        let held = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x00a2_4660,
            crate::game_update::controls::control_state(
                e,
                crate::word_as(device),
                crate::word_as(4u32),
                0u32
            )
        ))
        .u32()
            != 0
            && e.mem.u8(base + 0x91) != 0;
        let buried = held
            || (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x00a2_4660,
                crate::game_update::controls::control_state(
                    e,
                    crate::word_as(device),
                    crate::word_as(4u32),
                    1u32
                )
            ))
            .u32()
                != 0
                && inside);
        e.mem.set_u8(base + 0x91, u8::from(buried));
        if buried {
            typed_call!(crate::interface::FAMILY, 0x007e_3890, crate::interface::character_menus::surgery_menu_update_tool_location(e, this, true); inline);
            typed_call!(crate::interface::FAMILY, 0x007e_28b0, crate::interface::character_menus::surgery_menu_burn_flesh(e, this); inline);
        } else {
            idle = true;
        }
    }
    if idle {
        let rate = e
            .call(PAIN_CHANGE_PER_SECOND, &args![x87_store32(1.0)])
            .f64();
        let rate = x87_store32(rate);
        let now = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(CLOCK))
        );
        let elapsed = f64::from(now.wrapping_sub(e.mem.u32(base + 0xb0)));
        let fall = x87_mul(
            x87_div(elapsed, e.global::<f64>(THOUSAND_DOUBLE)),
            x87_m32(rate),
        );
        let pain = x87_sub(x87_m32(e.mem.u32(base + 0xac)), fall);
        e.mem.set_u32(base + 0xac, x87_store32(pain));
        let floor = pain_floor(e, this);
        if x87_load32(e.mem.u32(base + 0xac)) < floor {
            let floor = pain_floor(e, this);
            e.mem.set_u32(base + 0xac, x87_store32(floor));
        }
        let now = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(CLOCK))
        );
        e.mem.set_u32(base + 0xb0, now);
        e.mem.set_u32(base + 0x8c, now);
        typed_call!(crate::interface::FAMILY, 0x007e_3890, crate::interface::character_menus::surgery_menu_update_tool_location(e, this, false); inline);
        for offset in [0x94u32, 0xa0] {
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8930,
                crate::bs_audio::handle::is_playing(e, crate::word_as(base + offset))
            ))
            .bool()
            {
                engine_core::typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_88f0,
                    crate::bs_audio::handle::stop(e, crate::word_as(base + offset))
                );
            }
        }
    }
    e.inline_helper()
        .call(0x007e_3750, &engine_core::args![this]);
    let shown = x87_store32(x87_div(
        x87_load32(e.mem.u32(base + 0xac)),
        e.global::<f64>(HUNDRED_DOUBLE),
    ));
    let tile = e.mem.u32(base + 0x54);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(0x1004u32), crate::word_as(x87_quiet_bits(shown)), 1u8); words tile, 0x1004u32, x87_quiet_bits(shown), 1u32);
    let player = e.global::<u32>(SURGERY_PLAYER);
    let most = e.vcall(player + 0xa4, 0x1c, &args![0x10u32]).u32();
    let player = e.global::<u32>(SURGERY_PLAYER);
    let health = e.vcall(player + 0xa4, 8, &args![0x10u32]).u32();
    e.with_stack(0x100, |e, buffer| {
        let text = buffer.addr();
        e.call(
            SPRINTF_S,
            &args![text, 0x100u32, HEALTH_FORMAT, health, most],
        );
        let which = u32::from_ne_bytes(engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1860, crate::dispatch::text_traits::lookup(e, crate::word_as(VALUE_TRAIT_NAME))).to_ne_bytes());
        let tile = e.mem.u32(base + 0x48);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(which), crate::word_as(text), 1u8); words tile, which, text, 1u32);
    });
}

// Typed from 007e28b0
pub fn surgery_menu_burn_flesh(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let _flesh = typed_call!(crate::interface::FAMILY, 0x007e_2de0, crate::interface::character_menus::surgery_menu_update_flesh(e, this); inline);
    let movement = x87_quiet_bits(e.mem.u32(base + 0x84));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_8e10,
        crate::forms::entry_conditions::game_play_formulas_pain_change_per_second(
            e,
            crate::word_as(movement)
        )
    );
    let old = x87_quiet_bits(e.mem.u32(base + 0xac));
    let now = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(CLOCK))
    );
    let elapsed = f64::from(now.wrapping_sub(e.mem.u32(base + 0xb0)));
    let rise = x87_mul(
        x87_div(elapsed, e.global::<f64>(THOUSAND_DOUBLE)),
        e.global::<f64>(THIRTY),
    );
    let pain = x87_add(rise, x87_m32(e.mem.u32(base + 0xac)));
    e.mem.set_u32(base + 0xac, x87_store32(pain));
    if x87_load32(e.mem.u32(base + 0xac)) > e.global::<f64>(HUNDRED_DOUBLE) {
        let most = x87_quiet_bits(e.global::<u32>(HUNDRED));
        e.mem.set_u32(base + 0xac, most);
    }
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0094_4460,
        crate::ai::operations::playercharacter_query_in_order(
            e,
            crate::word_as(0u32),
            crate::word_as(5u32)
        )
    ) == 1
    {
        let before = x87_load32(old);
        let sixty = e.global::<f64>(SIXTY);
        let eighty_five = e.global::<f64>(EIGHTY_FIVE);
        let hundred = e.global::<f64>(HUNDRED_DOUBLE);
        let pain = x87_load32(e.mem.u32(base + 0xac));
        let sound = if before < sixty && pain > sixty {
            Some(PAIN_SOUND_ONE)
        } else if before < eighty_five && pain > eighty_five {
            Some(PAIN_SOUND_TWO)
        } else if before < hundred && pain == hundred {
            Some(PAIN_SOUND_THREE)
        } else {
            None
        };
        if let Some(name) = sound {
            play_named_sound(e, name);
        }
    }
    let now = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(CLOCK))
    );
    e.mem.set_u32(base + 0xb0, now);
    let shown = e
        .inline_helper()
        .call(0x007e_5590, &engine_core::args![this])
        .i32();
    let limb = e.mem.u32(base + 0xc0);
    let player = e.global::<u32>(SURGERY_PLAYER);
    let current = e.vcall(player + 0xa4, 8, &args![limb]).i32();
    let change = x87_store32(f64::from(shown.wrapping_sub(current)));
    let limb = e.mem.u32(base + 0xc0);
    let player = e.global::<u32>(SURGERY_PLAYER);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0088_b740,
        crate::ai::actor_p2_sight::restore_actor_value(
            e,
            crate::word_as(player),
            crate::word_as(limb),
            crate::word_as(change)
        )
    );
    let now = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(CLOCK))
    );
    let since = f64::from(now.wrapping_sub(e.mem.u32(base + 0xb4)));
    let q = x87_quiet_bits;
    let pain = q(e.mem.u32(base + 0xac));
    let zero = x87_store32(0.0);
    let hundred = q(e.global::<u32>(HUNDRED));
    let thousand = q(e.global::<u32>(THOUSAND));
    let player = e.global::<u32>(SURGERY_PLAYER);
    let luck = e.vcall(player + 0xa4, 8, &args![0x25u32]).i32();
    let five_hundred = q(e.global::<u32>(FIVE_HUNDRED));
    let luck = x87_store32(f64::from(luck));
    let quickest = interpolate_between(e, hundred, five_hundred, zero, hundred, luck);
    let threshold = interpolate_between(e, x87_store32(quickest), thousand, hundred, zero, pain);
    if threshold < since {
        let player = e.global::<u32>(SURGERY_PLAYER);
        e.vcall(player, 0x3b0, &args![0x10u32, 0xffff_ffffu32, 0u32]);
        let now = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(CLOCK))
        );
        e.mem.set_u32(base + 0xb4, now);
    }
    let player = e.global::<u32>(SURGERY_PLAYER);
    let luck = e.vcall(player + 0xa4, 8, &args![0x25u32]).u32();
    e.with_stack(0x100, |e, buffer| {
        let text = buffer.addr();
        e.call(SPRINTF_S, &args![text, 0x100u32, PERCENT_FORMAT, luck]);
        let which = u32::from_ne_bytes(engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1860, crate::dispatch::text_traits::lookup(e, crate::word_as(VALUE_TRAIT_NAME))).to_ne_bytes());
        let tile = e.mem.u32(base + 0x50);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(which), crate::word_as(text), 1u8); words tile, which, text, 1u32);
    });
}

// Typed from 007e2de0
pub fn surgery_menu_update_flesh(e: &mut Engine, this: Ptr) -> f32 {
    let base = this.addr();
    let wound = typed_call!(crate::interface::FAMILY, 0x007e_5720, crate::interface::character_menus::surgery_menu_get_current_limb_wound(e, this); inline);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, CAMERA_HOLDER)) == 0 || wound == 0
    {
        return 0.0;
    }

    e.with_stack(0x2a0, |e, frame| {
        let ebp = frame.addr() + 0x2a0;
        let local = |offset: u32| ebp - offset;
        let list = e.mem.u32(wound);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0083_fd60,
            crate::dispatch::unplaced_b_g1::vats_camera::bs_simple_list_sort(
                e,
                Ptr::new(list),
                0x007e_5250u32
            )
        );
        let mut burning = false;
        let cursor = local(0x18);
        let list = e.mem.u32(wound);
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::ai::FAMILY, 0x005a_e380, crate::ai::vats::vats_get_count(e, crate::word_as(list)))).u32() > 1 {
            let list = e.mem.u32(wound);
            let _corners = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::ai::FAMILY, 0x005a_e380, crate::ai::vats::vats_get_count(e, crate::word_as(list)))).u32()
                .wrapping_shl(1);
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, cursor));
            let (x, y) = (e.mem.u32(base + 0x74), e.mem.u32(base + 0x78));
            e.mem.set_u32(cursor, x);
            e.mem.set_u32(cursor + 4, y);
            let width = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::interface::FAMILY, 0x0071_5d40, crate::interface::interface_manager::interface_manager_get_screen_width(e))).f64();
            let x = x87_store32(x87_div(x87_m32(e.mem.u32(cursor)), width));
            e.mem.set_u32(cursor, x);
            let height = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::interface::FAMILY, 0x0071_5da0, crate::interface::interface_manager::fn_00715da0(e))).f64();
            let y = x87_store32(x87_div(x87_m32(e.mem.u32(cursor + 4)), height));
            e.mem.set_u32(cursor + 4, y);


            let quad = local(0x1b0);
            let point = local(0x28);
            let mut node = e.mem.u32(wound);
            while node != 0
                && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
            {
                let (a, b) = (local(0x30), local(0x1b8));
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, a));
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, b));
                let record = node_item(e, node);
                let objects = e.mem.u32(record + 4);
                let object = node_item(e, objects);
                screen_point(e, object, a, a + 4);
                let record = node_item(e, node);
                let objects = e.mem.u32(record + 4);
                let second = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, objects));
                let object = node_item(e, second);
                screen_point(e, object, b, b + 4);
                for corner in [a, b] {
                    let flipped = x87_store32(x87_sub(1.0, x87_load32(e.mem.u32(corner + 4))));
                    e.mem.set_u32(corner + 4, flipped);
                }
                let store_double = |e: &mut Engine, at: u32, bits: u32| {
                    e.mem.set_u64(at, x87_load32(bits).to_bits());
                };
                let words = [
                    e.mem.u32(a),
                    e.mem.u32(a + 4),
                    e.mem.u32(b),
                    e.mem.u32(b + 4),
                ];
                for (i, &word) in words.iter().enumerate() {
                    store_double(e, quad + 8 * super::word(i), word);
                }
                let (cx, cy) = (e.mem.u32(cursor), e.mem.u32(cursor + 4));
                store_double(e, point, cx);
                store_double(e, point + 8, cy);
                if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node)) != 0 {
                    let (c, d) = (local(0x1c0), local(0x1c8));
                    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, c));
                    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, d));
                    let next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                    let record = node_item(e, next);
                    let objects = e.mem.u32(record + 4);
                    let object = node_item(e, objects);
                    screen_point(e, object, c, c + 4);
                    let next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                    let record = node_item(e, next);
                    let objects = e.mem.u32(record + 4);
                    let second =
                        typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, objects));
                    let object = node_item(e, second);
                    screen_point(e, object, d, d + 4);
                    for corner in [c, d] {
                        let flipped = x87_store32(x87_sub(1.0, x87_load32(e.mem.u32(corner + 4))));
                        e.mem.set_u32(corner + 4, flipped);
                    }
                    let words = [
                        e.mem.u32(c),
                        e.mem.u32(c + 4),
                        e.mem.u32(d),
                        e.mem.u32(d + 4),
                    ];
                    for (i, &word) in words.iter().enumerate() {
                        store_double(e, quad + 0x20 + 8 * super::word(i), word);
                    }
                    if typed_call!(crate::interface::FAMILY, 0x007e_5420, crate::interface::character_menus::find_closest_point(e, quad, 4, point); inline) != 0 {
                        burning = true;
                    }
                }
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
            if burning && e.mem.u32(base + 0x88) == 0 {
                let now = engine_core::typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(CLOCK)));
                e.mem.set_u32(base + 0x88, now);
            }
            if burning {
                if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8930, crate::bs_audio::handle::is_playing(e,crate::word_as(base + 0xa0)))).bool() {
                    engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8830, crate::bs_audio::handle::play(e,crate::word_as(base + 0xa0),crate::word_as(0u32)));
                }
                if e.mem.u32(base + 0x88) != 0 {
                    let now = engine_core::typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(CLOCK)));
                    let held = now.wrapping_sub(e.mem.u32(base + 0x88));
                    let player = e.global::<u32>(SURGERY_PLAYER);
                    let luck = e.vcall(player + 0xa4, 8, &args![0x25u32]).i32();
                    let hundred = x87_quiet_bits(e.global::<u32>(HUNDRED));
                    let five_hundred = x87_quiet_bits(e.global::<u32>(FIVE_HUNDRED));
                    let zero = x87_store32(0.0);
                    let delay = engine_core::typed_call!(crate::scene::FAMILY, 0x004b_3ab0, crate::scene::maths::lerp(e, crate::word_as(five_hundred), crate::word_as(zero), crate::word_as(zero), crate::word_as(hundred), crate::word_as(x87_store32(f64::from(luck)))); registers five_hundred, zero, zero, hundred, x87_store32(f64::from(luck)))
                        .f64();
                    let delay = super::bits(super::low_dword_signed(engine_core::x87::fistp_chop64(delay)));
                    if held > delay {
                        close_wound(e, this, wound, cursor);
                    }
                }
            } else {
                let (x, y) = (e.mem.u32(cursor), e.mem.u32(cursor + 4));
                typed_call!(crate::interface::FAMILY, 0x007e_5ff0, crate::interface::character_menus::surgery_menu_place_decal(e, this, f32::from_bits(x), f32::from_bits(y), 0); inline);
                if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8930, crate::bs_audio::handle::is_playing(e,crate::word_as(base + 0x94)))).bool() {
                    engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8830, crate::bs_audio::handle::play(e,crate::word_as(base + 0x94),crate::word_as(0u32)));
                }
                if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8930, crate::bs_audio::handle::is_playing(e,crate::word_as(base + 0xa0)))).bool() {
                    engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_88f0, crate::bs_audio::handle::stop(e,crate::word_as(base + 0xa0)));
                }
                e.mem.set_u32(base + 0x88, 0);
            }
        }
        let now = engine_core::typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(CLOCK)));
        e.mem.set_u32(base + 0x8c, now);

        let player = e.global::<u32>(SURGERY_PLAYER);
        let luck = e.vcall(player + 0xa4, 8, &args![0x25u32]).u32();
        let pain = x87_store32(x87_div(
            x87_load32(e.mem.u32(base + 0xac)),
            e.global::<f64>(HUNDRED_DOUBLE),
        ));
        let which = e.global::<u32>(WOUND_TRAIT);
        let menu_tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, base));
        let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(menu_tile), crate::word_as(which)); registers menu_tile, which).f64();
        let value = x87_store32(x87_div(value, e.global::<f64>(HUNDRED_DOUBLE)));
        engine_core::typed_call!(crate::forms::FAMILY, 0x00648d70, crate::forms::forms_016::fn_00648d70(e, crate::word_as(local(0x20c)), crate::word_as(local(0x218)), crate::word_as(local(0x21c)), crate::word_as(x87_quiet_bits(value)), crate::word_as(x87_quiet_bits(pain)), crate::word_as(luck)));
        let wobble = local(0x214);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, wobble));
        let rate = e.global::<f64>(WOBBLE_RATE);
        let now = engine_core::typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(CLOCK)));
        let angle = x87_store32(x87_mul(f64::from(now), rate));
        let x = f64::from(engine_core::typed_call!(crate::geometry::FAMILY, 0x00c5_d320, crate::geometry::noise::sample(e, crate::word_as(x87_quiet_bits(angle)))));
        e.mem.set_u32(wobble, x87_store32(x));
        let now = engine_core::typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(CLOCK)));
        let angle = x87_store32(x87_mul(f64::from(now.wrapping_add(0x3039)), rate));
        let y = f64::from(engine_core::typed_call!(crate::geometry::FAMILY, 0x00c5_d320, crate::geometry::noise::sample(e, crate::word_as(x87_quiet_bits(angle)))));
        e.mem.set_u32(wobble + 4, x87_store32(y));
        let limb = e.mem.u32(wound + 4);
        let skin = limb_skin(e, this, base, limb);
        let position = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_c490, crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(skin))).addr();
        for i in 0..3 {
            let word = e.mem.u32(position + 4 * i);
            e.mem.set_u32(local(0x208) + 4 * i, word);
        }
        let x = x87_quiet_bits(e.mem.u32(wobble));
        let y = x87_quiet_bits(e.mem.u32(wobble + 4));
        let limb = e.mem.u32(wound + 4);
        let skin = limb_skin(e, this, base, limb);
        engine_core::typed_call!(crate::forms::FAMILY, 0x004b_c1f0, crate::forms::run_004baf10::fn_004bc1f0(e, crate::word_as(skin), crate::word_as(x), crate::word_as(y), crate::word_as(x87_store32(1.0))));
        let data = local(0x1fc);
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(data), crate::word_as(x87_store32(0.0)), 0u8, 0u8); words data, x87_store32(0.0), 0u32, 0u32);
        let limb = e.mem.u32(wound + 4);
        let skin = limb_skin(e, this, base, limb);
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(skin), crate::word_as(data)));
        if burning {
            0.0
        } else {
            f32::from_bits(x87_quiet_bits(e.global::<u32>(HUNDRED)))
        }
    })
}

// Typed from 007e3890
pub fn surgery_menu_update_tool_location(e: &mut Engine, this: Ptr, burning: bool) {
    let base = this.addr();
    let manager = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    for (i, &(name, holder)) in TOOL_TRAITS.iter().enumerate() {
        lazy_trait(e, TOOL_TRAIT_GUARD, 1 << i, name, holder);
    }
    let mut range = [0u32; 8];
    for (i, &(_, holder)) in TOOL_TRAITS.iter().enumerate() {
        let value = menu_trait_float(e, this, holder);
        range[i] = if i >= 6 {
            x87_store32(x87_div(value, e.global::<f64>(HUNDRED_DOUBLE)))
        } else {
            x87_store32(value)
        };
    }
    let q = x87_quiet_bits;

    e.with_stack(0x80, |e, frame| {
        let ebp = frame.addr() + 0x80;
        let local = |offset: u32| ebp - offset;
        let (resistance, magnitude, pull) = (local(0x3c), local(0x50), local(0x54));
        let point = local(0x4c);
        if burning {
            e.mem.set_u8(base + 0x90, 1);
            let tile = e.mem.u32(base + 0x5c);
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x0070_0320, crate::dispatch::tile::set_int(e, crate::word_as(tile), crate::word_as(0xfa3u32), crate::word_as(1u32)));
            let player = e.global::<u32>(SURGERY_PLAYER);
            let luck = e.vcall(player + 0xa4, 8, &args![0x25u32]).u32();
            let pain = x87_store32(x87_div(
                x87_load32(e.mem.u32(base + 0xac)),
                e.global::<f64>(HUNDRED_DOUBLE),
            ));
            let value = menu_trait_float(e, this, WOUND_TRAIT);
            let value = x87_store32(x87_div(value, e.global::<f64>(HUNDRED_DOUBLE)));
            engine_core::typed_call!(crate::forms::FAMILY, 0x00648d70, crate::forms::forms_016::fn_00648d70(e, crate::word_as(resistance), crate::word_as(magnitude), crate::word_as(pull), crate::word_as(q(value)), crate::word_as(q(pain)), crate::word_as(luck)));
            let (zero, one) = (x87_store32(0.0), x87_store32(1.0));
            let x = q(e.mem.u32(resistance));
            let v = interpolate_between(e, q(range[0]), q(range[1]), zero, one, x);
            e.mem.set_u32(resistance, x87_store32(v));
            let rate = e.global::<f64>(WOBBLE_RATE);
            let now = engine_core::typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(CLOCK)));
            let angle = x87_store32(x87_mul(f64::from(now), rate));
            let wobble_x = x87_store32(f64::from(engine_core::typed_call!(crate::geometry::FAMILY, 0x00c5_d320, crate::geometry::noise::sample(e, crate::word_as(q(angle))))));
            let now = engine_core::typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(CLOCK)));
            let angle = x87_store32(x87_mul(f64::from(now.wrapping_add(0x3039)), rate));
            let wobble_y = x87_store32(f64::from(engine_core::typed_call!(crate::geometry::FAMILY, 0x00c5_d320, crate::geometry::noise::sample(e, crate::word_as(q(angle))))));
            let x = q(e.mem.u32(magnitude));
            let v = interpolate_between(e, q(range[2]), q(range[3]), zero, one, x);
            e.mem.set_u32(magnitude, x87_store32(v));
            let minus_half = q(e.global::<u32>(MINUS_HALF));
            let half = q(e.global::<u32>(HALF));
            let high = signed_by(wobble_x, range[3]);
            let low = signed_by(wobble_x, range[2]);
            let v = interpolate_between(e, low, high, minus_half, half, q(wobble_x));
            let resist_x = x87_store32(x87_mul(v, x87_m32(e.mem.u32(magnitude))));
            let high = signed_by(wobble_y, range[3]);
            let low = signed_by(wobble_y, range[2]);
            let v = interpolate_between(e, low, high, minus_half, half, q(wobble_y));
            let resist_y = x87_store32(x87_mul(v, x87_m32(e.mem.u32(magnitude))));
            let x = q(e.mem.u32(pull));
            let v = interpolate_between(e, q(range[6]), q(range[7]), zero, one, x);
            e.mem.set_u32(pull, x87_store32(v));

            e.mem.set_u32(base + 0x7c, q(resist_x));
            e.mem.set_u32(base + 0x80, q(resist_y));
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004e_88d0, crate::cell_refs::reference_updates::teswater_get_offset_3(e, crate::word_as(base + 0x74), crate::word_as(base + 0x7c)));
            let holder = e.global::<u32>(INPUT_HOLDER);
            let device = engine_core::typed_call!(crate::game_update::FAMILY, 0x0087_7720, crate::game_update::readers::controls(e, crate::word_as(holder)));
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
            engine_core::typed_call!(crate::game_update::FAMILY, 0x004b_7210, crate::game_update::readers::platform_swap_word(e));
            if engine_core::typed_call!(crate::game_update::FAMILY, 0x004b_71d0, crate::game_update::readers::platform_swap(e)) {
                let x = engine_core::typed_call!(crate::game_update::FAMILY, 0x00a2_3390, crate::game_update::controls::axis_value(e, crate::word_as(device), crate::word_as(0u32), 7u32));
                let y = engine_core::typed_call!(crate::game_update::FAMILY, 0x00a2_3390, crate::game_update::controls::axis_value(e, crate::word_as(device), crate::word_as(0u32), 8u32));
                let step = stick_step(e, x);
                e.mem.set_u32(point, x87_store32(f64::from(step)));
                let step = stick_step(e, y.wrapping_neg());
                e.mem.set_u32(point + 4, x87_store32(f64::from(step)));
                let quarter = q(e.global::<u32>(QUARTER));
                let x = q(e.mem.u32(pull));
                let scale = interpolate_between(e, quarter, half, zero, one, x);
                let scaled = e
                    .call(
                        POINT2_SCALE,
                        &args![point, local(0x70), x87_store32(scale)],
                    )
                    .u32();
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004e_88d0, crate::cell_refs::reference_updates::teswater_get_offset_3(e, crate::word_as(base + 0x74), crate::word_as(scaled)));
            } else {
                let x = e.call(MOUSE_AXIS, &args![device, 1u32]).i32();
                e.mem.set_u32(point, x87_store32(f64::from(x)));
                let y = e.call(MOUSE_AXIS, &args![device, 2u32]).i32();
                e.mem.set_u32(point + 4, x87_store32(f64::from(y)));
                let scaled = e
                    .call(
                        POINT2_SCALED,
                        &args![local(0x78), q(e.mem.u32(pull)), point],
                    )
                    .u32();
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004e_88d0, crate::cell_refs::reference_updates::teswater_get_offset_3(e, crate::word_as(base + 0x74), crate::word_as(scaled)));
            }
            let product = x87_mul(x87_load32(e.mem.u32(magnitude)), x87_m32(e.mem.u32(pull)));
            let length = engine_core::typed_call!(crate::pathing::FAMILY, 0x0058_9850, crate::pathing::point::length_2d(e, crate::word_as(point)); registers point).f64();
            e.mem
                .set_u32(base + 0x84, x87_store32(x87_mul(length, product)));
            if x87_load32(e.mem.u32(base + 0x84)) > e.global::<f64>(TEN_DOUBLE) {
                let cap = q(e.global::<u32>(MOVEMENT_CAP));
                e.mem.set_u32(base + 0x84, cap);
            }
            let movement = x87_div(
                x87_load32(e.mem.u32(base + 0x84)),
                e.global::<f64>(FIVE),
            );
            e.mem.set_u32(base + 0x84, x87_store32(movement));
            let y = x87_load32(e.mem.u32(base + 0x78));
            let y = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, y))).i32();
            let x = x87_load32(e.mem.u32(base + 0x74));
            let x = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, x))).i32();
            typed_call!(crate::interface::FAMILY, 0x007e_42c0, crate::interface::character_menus::surgery_menu_place_tool_in_window(e, this, x, y); inline);
            let scale = x87_store32(f64::from(engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_ecb0,
                super::unplaced_a_012::cursor_scale_ratio(e)
            )));
            let tile = e.mem.u32(base + 0x44);
            let width = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1440, crate::dispatch::tile::absolute_y(e, crate::word_as(tile)); registers tile).f64();
            let screen = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004d_c200, crate::cell_refs::fields::renderer_read_render_height(e));
            let across = x87_store32(x87_mul(x87_div(width, f64::from(screen)), x87_m32(scale)));
            let tile = e.mem.u32(base + 0x44);
            let height = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_13d0, crate::dispatch::tile::absolute_x(e, crate::word_as(tile)); registers tile).f64();
            let screen = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004d_c1f0, crate::cell_refs::fields::renderer_read_render_width(e));
            let down = x87_store32(x87_mul(x87_div(height, f64::from(screen)), x87_m32(scale)));
            engine_core::typed_call!(crate::interface::FAMILY, 0x0071_51b0, crate::interface::interface_manager::fn_007151b0(e, crate::word_as(manager), crate::word_as(q(down)), crate::word_as(q(across))));
        } else {
            e.mem.set_u8(base + 0x90, 0);
            e.mem.set_u32(base + 0x84, x87_store32(0.0));
            let tile = e.mem.u32(base + 0x5c);
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x0070_0320, crate::dispatch::tile::set_int(e, crate::word_as(tile), crate::word_as(0xfa3u32), crate::word_as(0u32)));
            engine_core::typed_call!(crate::game_update::FAMILY, 0x004b_7210, crate::game_update::readers::platform_swap_word(e));
            if engine_core::typed_call!(crate::game_update::FAMILY, 0x004b_71d0, crate::game_update::readers::platform_swap(e)) {
                let holder = e.global::<u32>(INPUT_HOLDER);
                let device = engine_core::typed_call!(crate::game_update::FAMILY, 0x0087_7720, crate::game_update::readers::controls(e, crate::word_as(holder)));
                let x = engine_core::typed_call!(crate::game_update::FAMILY, 0x00a2_3390, crate::game_update::controls::axis_value(e, crate::word_as(device), crate::word_as(0u32), 7u32));
                let y = engine_core::typed_call!(crate::game_update::FAMILY, 0x00a2_3390, crate::game_update::controls::axis_value(e, crate::word_as(device), crate::word_as(0u32), 8u32));
                let step_x = stick_step(e, x);
                let step_y = stick_step(e, y.wrapping_neg());
                let tile = e.mem.u32(base + 0x44);
                let top = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfa2u32)); registers tile, 0xfa2u32).f64();
                let top = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, top))).i32().wrapping_add(step_y);
                let tile = e.mem.u32(base + 0x44);
                let left = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfa1u32)); registers tile, 0xfa1u32).f64();
                let left = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, left))).i32().wrapping_add(step_x);
                typed_call!(crate::interface::FAMILY, 0x007e_42c0, crate::interface::character_menus::surgery_menu_place_tool_in_window(e, this, left, top); inline);
            } else {
                let y = engine_core::typed_call!(crate::interface::FAMILY,0x0073_b020,crate::interface::book::cursor_y(e,crate::word_as(manager)); registers manager).i32();
                let x = engine_core::typed_call!(crate::interface::FAMILY, 0x0074_7d00, crate::interface::caravan_menu::fn_00747d00(e, crate::word_as(manager)));
                typed_call!(crate::interface::FAMILY, 0x007e_42c0, crate::interface::character_menus::surgery_menu_place_tool_in_window(e, this, x, y); inline);
            }
        }
    });
}

// Typed from 007e42c0
pub fn surgery_menu_place_tool_in_window(e: &mut Engine, this: Ptr, x: i32, y: i32) {
    e.with_stack(0x80, |e, frame| {
        let ebp = frame.addr() + 0x80;
        let local = |offset: u32| ebp - offset;
        let center = frame_object(e, this, CENTER_NODE_NAME, local(0x3c));
        let edge = frame_object(e, this, FRAME_NODE_NAME, local(0x40));
        let (center_x, edge_x, difference) = (local(0x30), local(0x38), local(0x48));
        let (left, top, radius) = if center != 0 && edge != 0 {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, center_x));
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, edge_x));
            screen_point(e, center, center_x, center_x + 4);
            screen_point(e, edge, edge_x, edge_x + 4);
            for point in [center_x, edge_x] {
                let width = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::interface::FAMILY, 0x0071_5d40, crate::interface::interface_manager::interface_manager_get_screen_width(e))).f64();
                let x = x87_store32(x87_mul(width, x87_m32(e.mem.u32(point))));
                e.mem.set_u32(point, x);
                let flipped = x87_sub(1.0, x87_load32(e.mem.u32(point + 4)));
                let height = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::interface::FAMILY, 0x0071_5da0, crate::interface::interface_manager::fn_00715da0(e))).f64();
                e.mem
                    .set_u32(point + 4, x87_store32(x87_mul(height, flipped)));
            }
            let x = x87_load32(e.mem.u32(center_x));
            let left = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, x))).i32();
            let y = x87_load32(e.mem.u32(center_x + 4));
            let top = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, y))).i32();
            let delta = e
                .call(
                    POINT_DIFFERENCE,
                    &args![center_x, difference, edge_x],
                )
                .u32();
            let length = engine_core::typed_call!(crate::pathing::FAMILY, 0x0058_9850, crate::pathing::point::length_2d(e, crate::word_as(delta)); registers delta).f64();
            let radius = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, length))).i32();
            (left, top, radius)
        } else {
            (0x320, 0x1db, 0x145)
        };
        let offset = local(0x18);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, offset));
        e.mem
            .set_u32(offset, x87_store32(f64::from(x.wrapping_sub(left))));
        e.mem
            .set_u32(offset + 4, x87_store32(f64::from(y.wrapping_sub(top))));
        let distance = engine_core::typed_call!(crate::pathing::FAMILY, 0x0058_9850, crate::pathing::point::length_2d(e, crate::word_as(offset)); registers offset).f64();

        if f64::from(radius) < distance {
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004e_7560, crate::cell_refs::reference_updates::teswater_unitize(e, crate::word_as(offset)));
            let scale = x87_store32(f64::from(radius));
            engine_core::typed_call!(crate::pathing::FAMILY, 0x006a_d180, crate::pathing::navsearch::scale_point_2d(e, crate::word_as(offset), crate::word_as(scale)));
        }
        let tool_x = x87_store32(x87_add(f64::from(left), x87_m32(e.mem.u32(offset))));
        let tool = e.mem.u32(this.addr() + 0x44);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tool), crate::word_as(0xfa1u32), crate::word_as(x87_quiet_bits(tool_x)), 1u8); words tool, 0xfa1u32, x87_quiet_bits(tool_x), 1u32);
        let tool_y = x87_store32(x87_add(f64::from(top), x87_m32(e.mem.u32(offset + 4))));
        let tool = e.mem.u32(this.addr() + 0x44);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tool), crate::word_as(0xfa2u32), crate::word_as(x87_quiet_bits(tool_y)), 1u8); words tool, 0xfa2u32, x87_quiet_bits(tool_y), 1u32);
    });
}

// Typed from 007e4540
pub fn is_surgery_window_open(e: &mut Engine, this: Ptr) -> bool {
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    ) {
        return true;
    }

    e.with_stack(0x80, |e, frame| {
        let ebp = frame.addr() + 0x80;
        let local = |offset: u32| ebp - offset;
        let center = frame_object(e, this, CENTER_NODE_NAME, local(0x40));
        let edge = frame_object(e, this, FRAME_NODE_NAME, local(0x44));
        let (center_x, edge_x, difference) = (local(0x34), local(0x3c), local(0x4c));
        let (left, top, radius) = if center != 0 && edge != 0 {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, center_x));
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, edge_x));
            screen_point(e, center, center_x, center_x + 4);
            screen_point(e, edge, edge_x, edge_x + 4);
            for point in [center_x, edge_x] {
                let width = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::interface::FAMILY, 0x0071_5d40, crate::interface::interface_manager::interface_manager_get_screen_width(e))).f64();
                let x = x87_store32(x87_mul(width, x87_m32(e.mem.u32(point))));
                e.mem.set_u32(point, x);
                let flipped = x87_sub(1.0, x87_load32(e.mem.u32(point + 4)));
                let height = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::interface::FAMILY, 0x0071_5da0, crate::interface::interface_manager::fn_00715da0(e))).f64();
                e.mem
                    .set_u32(point + 4, x87_store32(x87_mul(height, flipped)));
            }
            let x = x87_load32(e.mem.u32(center_x));
            let left = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, x))).i32();
            let y = x87_load32(e.mem.u32(center_x + 4));
            let top = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, y))).i32();
            let delta = e
                .call(
                    POINT_DIFFERENCE,
                    &args![center_x, difference, edge_x],
                )
                .u32();
            let length = engine_core::typed_call!(crate::pathing::FAMILY, 0x0058_9850, crate::pathing::point::length_2d(e, crate::word_as(delta)); registers delta).f64();
            let radius = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, length))).i32();
            (left, top, radius)
        } else {
            (0x320, 0x1db, 0x145)
        };
        let manager = engine_core::typed_call!(crate::game_update::FAMILY, 0x004b_7210, crate::game_update::readers::platform_swap_word(e));
        let cursor = local(0x1c);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, cursor));
        let x = engine_core::typed_call!(crate::interface::FAMILY, 0x0074_7d00, crate::interface::caravan_menu::fn_00747d00(e, crate::word_as(manager)))
            .wrapping_sub(left);
        e.mem.set_u32(cursor, x87_store32(f64::from(x)));
        let y = engine_core::typed_call!(crate::interface::FAMILY,0x0073_b020,crate::interface::book::cursor_y(e,crate::word_as(manager)); registers manager).i32()
            .wrapping_sub(top);
        e.mem.set_u32(cursor + 4, x87_store32(f64::from(y)));
        let distance = engine_core::typed_call!(crate::pathing::FAMILY, 0x0058_9850, crate::pathing::point::length_2d(e, crate::word_as(cursor)); registers cursor).f64();

        f64::from(radius).partial_cmp(&distance) != Some(std::cmp::Ordering::Less)
    })
}

// Typed from 007e47a0
pub fn render_surgery_skin(e: &mut Engine) {
    engine_core::native_draw::pass(e, engine_core::native_draw::Pass::Menu, draw_surgery_scene);
}

// Typed from 007e4920
pub fn surgery_menu_prepare_sequences(e: &mut Engine, root: u32) {
    if root == 0 {
        return;
    }

    e.with_stack(0xb0, |e, frame| {
        let ebp = frame.addr() + 0xb0;
        let local = |offset: u32| ebp - offset;
        let me = |e: &Engine| e.global::<u32>(SURGERY_MENU_ME);
        let controller = e
            .call(GET_CONTROLLER, &args![root, CONTROLLER_TYPE])
            .u32();
        let mut existed = true;
        if controller != 0 {
            e.mem.set_u32(me(e) + 0xe4, controller);
            let wound = typed_call!(crate::interface::FAMILY, 0x007e_5720, crate::interface::character_menus::surgery_menu_get_current_limb_wound(e, Ptr::new(me(e))); inline);
            let holder = local(0x30);
            if wound == 0 {
                existed = false;
                let created = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, 0x10u32)).addr();
                e.mem.set_u32(holder, created);
                let limb = e.mem.u32(me(e) + 0xc0);
                e.mem.set_u32(created + 4, limb);
                let limb = e.mem.u32(created + 4);
                let condition = limb_condition(e, limb);
                let level = {
                    let words = engine_core::args![Ptr::<()>::new(me(e)), condition];
                    e.inline_helper().call(0x007e_5540, &words)
                }
                .u32();
                e.mem.set_u32(created + 8, level);
                let list = new_list(e);
                e.mem.set_u32(created, list);
                e.mem.set_u8(created + 0xc, 0);
                crate::forms::unplaced_a_005::prepend(e, LIMB_WOUNDS, holder);
            } else {
                e.mem.set_u32(holder, wound);
            }
            let fresh = |e: &Engine| wound == 0 || e.mem.u8(wound + 0xc) == 1;
            let mut index = 0u32;
            loop {
                let manager = e.mem.u32(me(e) + 0xe4);
                if index >= engine_core::typed_call!(crate::animation::FAMILY, 0x0049_5d00, crate::animation::controllers::sequence_count(e, crate::word_as(manager))) {
                    break;
                }
                let manager = e.mem.u32(me(e) + 0xe4);
                let sequence = engine_core::typed_call!(crate::game_update::FAMILY, 0x0049_5d20, crate::game_update::cell_frame::manager_sequence_at(e, crate::word_as(manager), crate::word_as(index)));
                let source = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_3f40, crate::extra_data::records::plane_center(e, crate::word_as(sequence)));
                let name = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b1b0, crate::dispatch::forward::modelloader_forward(e, crate::word_as(source)));
                let bone = local(0x68);
                e.call(SPRINTF, &args![bone, BONE_FORMAT, name]);
                let record_holder = local(0x44);
                e.mem.set_u32(record_holder, 0);
                if fresh(e) {
                    let record = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, 0xcu32)).addr();
                    e.mem.set_u32(record_holder, record);
                    let list = new_list(e);
                    let record = e.mem.u32(record_holder);
                    e.mem.set_u32(record + 4, list);
                    e.mem.set_u32(record, sequence);
                }
                let mut block = 0u32;
                while block < typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sequence)) {
                    let entry = e
                        .call(
                            0x007e_4fc0,
                            &engine_core::args![Ptr::<()>::new(sequence), block],
                        )
                        .u32();
                    if engine_core::typed_call!(crate::forms::FAMILY, 0x0049_37a0, crate::forms::components::get_shift(e, crate::word_as(sequence), crate::word_as(block))) != 0 {
                        let text =
                            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, entry));
                        let block_name = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b1b0, crate::dispatch::forward::modelloader_forward(e, crate::word_as(text)));
                        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_7ec0, crate::crt::string::strnicmp(e, crate::word_as(bone), crate::word_as(block_name), 6u32))).u32() != 0 {
                            engine_core::typed_call!(crate::animation::FAMILY, 0x00a3_2b80, crate::animation::controller_sequence::fn_00a32b80(e, crate::word_as(sequence), crate::word_as(block)));
                        } else if fresh(e) {
                            let owner = engine_core::typed_call!(crate::forms::FAMILY, 0x005f_5f80, crate::forms::fields::read_u32_at_60_2(e, crate::word_as(sequence)));
                            let key =
                                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, entry));
                            let object = e.vcall(owner, 0x9c, &args![key]).u32();
                            let object_holder = local(0x98);
                            e.mem.set_u32(object_holder, object);
                            let record = e.mem.u32(record_holder);
                            let list = e.mem.u32(record + 4);
                            crate::forms::unplaced_a_005::prepend(e, list, object_holder);
                        }
                    }
                    block += 1;
                }
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, local(0x3c)));
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, local(0x70)));
                if e.mem.u32(record_holder) != 0 {
                    let wound = e.mem.u32(holder);
                    let list = e.mem.u32(wound);
                    crate::forms::unplaced_a_005::prepend(e, list, record_holder);
                }
                index += 1;
            }
        }
        let mut fraction = x87_store32(0.0);
        let limb = e.mem.u32(me(e) + 0xc0);
        let condition = limb_condition(e, limb);
        let level = {
            let words = engine_core::args![Ptr::<()>::new(me(e)), condition];
            e.inline_helper().call(0x007e_5540, &words)
        }
        .u32();
        e.mem.set_u32(me(e) + 0xc4, level);
        let quarter = e.global::<f64>(TWENTY_FIVE_DOUBLE);
        let half = e.global::<f64>(FIFTY_DOUBLE);
        let three_quarters = e.global::<f64>(SEVENTY_FIVE_DOUBLE);

        match e.mem.u32(me(e) + 0xc4) {
            1 => {
                let limb = e.mem.u32(me(e) + 0xc0);
                let value = limb_condition_value(e, limb);
                let left = x87_sub(quarter, x87_sub(value, three_quarters));
                fraction = x87_store32(x87_div(left, quarter));
            }
            2 => {
                let limb = e.mem.u32(me(e) + 0xc0);
                let value = limb_condition_value(e, limb);
                let left = x87_add(x87_sub(quarter, x87_sub(value, half)), quarter);
                fraction = x87_store32(x87_div(left, half));
            }
            3 => {
                let limb = e.mem.u32(me(e) + 0xc0);
                let value = limb_condition_value(e, limb);
                let left = x87_add(x87_sub(quarter, x87_sub(value, quarter)), half);
                fraction = x87_store32(x87_div(left, three_quarters));
            }
            4 => {
                let limb = e.mem.u32(me(e) + 0xc0);
                let value = limb_condition_value(e, limb);
                let left = x87_add(x87_sub(quarter, value), three_quarters);
                fraction = x87_store32(x87_div(left, e.global::<f64>(HUNDRED_DOUBLE)));
            }
            _ => {}
        }
        let wound = typed_call!(crate::interface::FAMILY, 0x007e_5720, crate::interface::character_menus::surgery_menu_get_current_limb_wound(e, Ptr::new(me(e))); inline);
        if wound != 0 && e.mem.u32(me(e) + 0xc4) != 0 {
            let list = e.mem.u32(wound);
            walk_list(e, list, |e, node| {
                let record = node_item(e, node);
                let sequence = e.mem.u32(record);
                let manager = engine_core::typed_call!(crate::ai_queries::FAMILY, 0x008d_6f30, crate::ai_queries::queries::word_at_40(e, crate::word_as(sequence)));
                if manager == e.mem.u32(me(e) + 0xe4) {
                    let record = node_item(e, node);
                    let sequence = e.mem.u32(record);
                    let manager = e.mem.u32(me(e) + 0xe4);
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_aab0, crate::forms::components::bgsopencloseform_invoke_sequence_activate(e, crate::word_as(manager), crate::word_as(sequence), 0u8, 1u8, crate::word_as(x87_store32(1.0)), crate::word_as(x87_store32(0.0)), 0u32); words manager, sequence, 0u32, 1u32, x87_store32(1.0), x87_store32(0.0), 0u32);
                }
                let record = node_item(e, node);
                let sequence = e.mem.u32(record);
                e.call(SEQUENCE_UPDATE, &args![sequence, x87_store32(0.0), 1u32]);
                if !existed || e.mem.u8(wound + 0xc) != 0 {
                    let record = node_item(e, node);
                    let sequence = e.mem.u32(record);
                    let length = engine_core::typed_call!(crate::forms::FAMILY, 0x0050_8100, crate::forms::fields::read_f32_at_30(e, crate::word_as(sequence)); registers sequence).f64();
                    let phase = x87_store32(x87_mul(length, x87_m32(fraction)));
                    let record = node_item(e, node);
                    let sequence = e.mem.u32(record);
                    engine_core::typed_call!(crate::animation::FAMILY, 0x00a3_28b0, crate::animation::sequence_update::set_phase(e, crate::word_as(sequence), crate::word_as(x87_quiet_bits(phase)), 1u8); words sequence, x87_quiet_bits(phase), 1u32);
                    let record = node_item(e, node);
                    let sequence = e.mem.u32(record);
                    let length = engine_core::typed_call!(crate::forms::FAMILY, 0x0050_8100, crate::forms::fields::read_f32_at_30(e, crate::word_as(sequence)); registers sequence).f64();
                    let kept = x87_mul(length, x87_m32(fraction));
                    let record = node_item(e, node);
                    e.mem.set_u32(record + 8, x87_store32(kept));
                } else {
                    let record = node_item(e, node);
                    let phase = x87_quiet_bits(e.mem.u32(record + 8));
                    let record = node_item(e, node);
                    let sequence = e.mem.u32(record);
                    engine_core::typed_call!(crate::animation::FAMILY, 0x00a3_28b0, crate::animation::sequence_update::set_phase(e, crate::word_as(sequence), crate::word_as(phase), 1u8); words sequence, phase, 1u32);
                }
                true
            });
            e.mem.set_u8(wound + 0xc, 0);
        }
        let data = local(0x20);
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(data), crate::word_as(x87_store32(0.0)), 1u8, 0u8); words data, x87_store32(0.0), 1u32, 0u32);
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(root), crate::word_as(data)));
    });
}

// Typed from 007e5250
pub fn surgery_menu_sort_sequence_by_cursor_distance(
    e: &mut Engine,
    first: u32,
    second: u32,
) -> i32 {
    if e.global::<u32>(SURGERY_MENU_ME) == 0 {
        return 0;
    }

    e.with_stack(0x30, |e, frame| {
        let ebp = frame.addr() + 0x30;
        let local = |offset: u32| ebp - offset;
        let best = local(0x18);
        let max = x87_quiet_bits(e.global::<u32>(LARGEST));
        e.mem.set_u32(best, max);
        let point = local(8);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
        let cursor = local(0x10);
        let me = e.global::<u32>(SURGERY_MENU_ME);
        let (x, y) = (e.mem.u32(me + 0x74), e.mem.u32(me + 0x78));
        e.mem.set_u32(cursor, x);
        e.mem.set_u32(cursor + 4, y);
        let width = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::interface::FAMILY, 0x0071_5d40, crate::interface::interface_manager::interface_manager_get_screen_width(e))).f64();
        let x = x87_store32(x87_div(x87_m32(e.mem.u32(cursor)), width));
        e.mem.set_u32(cursor, x);
        let height = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::interface::FAMILY, 0x0071_5da0, crate::interface::interface_manager::fn_00715da0(e))).f64();
        let y = x87_store32(x87_div(x87_m32(e.mem.u32(cursor + 4)), height));
        e.mem.set_u32(cursor + 4, y);
        let camera_set = |e: &mut Engine| {
            typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, CAMERA_HOLDER)
            ) != 0
        };
        let mut node = e.mem.u32(first + 4);
        while camera_set(e)
            && node != 0
            && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
        {
            let distance = node_distance(e, node, point, cursor, local(0x20));

            if x87_load32(e.mem.u32(best)) > distance {
                let delta = e
                    .call(
                        POINT_DIFFERENCE,
                        &args![point, local(0x28), cursor],
                    )
                    .u32();
                let length = engine_core::typed_call!(crate::pathing::FAMILY, 0x0058_9850, crate::pathing::point::length_2d(e, crate::word_as(delta)); registers delta).f64();
                e.mem.set_u32(best, x87_store32(length));
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        let mut node = e.mem.u32(second + 4);
        while camera_set(e)
            && node != 0
            && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
        {
            let distance = node_distance(e, node, point, cursor, local(0x30));
            if x87_load32(e.mem.u32(best)) > distance {
                return 1;
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        -1
    })
}

// Typed from 007e5420
pub fn find_closest_point(e: &mut Engine, points: u32, count: u32, point: u32) -> u32 {
    let double = |e: &Engine, at: u32| f64::from_bits(e.mem.u64(at));
    let x = x87_load64(e.mem.u64(point));
    let y = x87_load64(e.mem.u64(point + 8));
    let mut previous = count.wrapping_sub(1).wrapping_shl(4).wrapping_add(points);

    let mut previous_below = y <= double(e, previous + 8);
    let mut current = points;
    let mut inside = 0u32;
    let mut left = count.wrapping_add(1);
    loop {
        left = left.wrapping_sub(1);
        if left == 0 {
            break;
        }
        let current_below = y <= double(e, current + 8);
        if previous_below != current_below {
            let across = x87_mul(
                x87_sub(x87_load64(e.mem.u64(current + 8)), y),
                x87_sub(x87_load64(e.mem.u64(previous)), double(e, current)),
            );
            let along = x87_mul(
                x87_sub(x87_load64(e.mem.u64(current)), x),
                x87_sub(x87_load64(e.mem.u64(previous + 8)), double(e, current + 8)),
            );
            if (along <= across) == current_below {
                inside = u32::from(inside == 0);
            }
        }
        previous_below = current_below;
        previous = current;
        current = current.wrapping_add(0x10);
    }
    inside
}

// Typed from 007e5720
pub fn surgery_menu_get_current_limb_wound(e: &mut Engine, _this: Ptr) -> u32 {
    let mut found = 0;
    walk_list(e, LIMB_WOUNDS, |e, node| {
        let wound = node_item(e, node);
        let me = e.global::<u32>(SURGERY_MENU_ME);
        if e.mem.u32(wound + 4) == e.mem.u32(me + 0xc0) {
            found = node_item(e, node);
            return false;
        }
        true
    });
    found
}

// Typed from 007e5780
pub fn surgery_menu_limb_wound_reset_limb(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u8(base + 0xc, 1);
    let list = e.mem.u32(base);
    walk_list(e, list, |e, node| {
        let item = node_item(e, node);
        let inner = e.mem.u32(item + 4);
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(inner))
        );
        true
    });
    let list = e.mem.u32(base);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(list))
    );
    let limb = e.mem.u32(base + 4);
    let player = e.global::<u32>(SURGERY_PLAYER);
    let condition = e.vcall(player + 0xa4, 8, &args![limb]).i32();
    let me = e.global::<u32>(SURGERY_MENU_ME);
    let level = e
        .inline_helper()
        .call(
            0x007e_5540,
            &engine_core::args![Ptr::<()>::new(me), condition],
        )
        .u32();
    e.mem.set_u32(base + 8, level);
}

// Typed from 007e5810
pub fn surgery_menu_reset_limb(e: &mut Engine, limb: u32) {
    if e.global::<u32>(SURGERY_MENU_ME) == 0
        || (engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_2450,
            crate::interface::interface_cpp::interface_is_top_menu_id(
                e,
                crate::word_as(SURGERY_MENU_CLASS)
            )
        ) != 0)
    {
        return;
    }
    walk_list(e, LIMB_WOUNDS, |e, node| {
        let wound = node_item(e, node);
        if e.mem.u32(wound + 4) == limb {
            let wound = node_item(e, node);
            typed_call!(crate::interface::FAMILY, 0x007e_5780, crate::interface::character_menus::surgery_menu_limb_wound_reset_limb(e, Ptr::new(wound)); inline);
            return false;
        }
        true
    });
}

// Typed from 007e5890
pub fn surgery_menu_reset_all_limbs(e: &mut Engine) {
    if e.global::<u32>(SURGERY_MENU_ME) == 0 {
        return;
    }
    walk_list(e, LIMB_WOUNDS, |e, node| {
        let wound = node_item(e, node);
        typed_call!(crate::interface::FAMILY, 0x007e_5780, crate::interface::character_menus::surgery_menu_limb_wound_reset_limb(e, Ptr::new(wound)); inline);
        true
    });
}

// Typed from 007e58e0
pub fn surgery_menu_get_limb_percent_from_sequences(e: &mut Engine, this: Ptr) -> f32 {
    let base = this.addr();
    let wound = typed_call!(crate::interface::FAMILY, 0x007e_5720, crate::interface::character_menus::surgery_menu_get_current_limb_wound(e, this); inline);
    if wound == 0 {
        let which = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(VALUE_TRAIT_NAME))
            )
            .to_ne_bytes(),
        );
        let tile = e.mem.u32(base + 0x70);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(which), crate::word_as(x87_store32(1.0)), 1u8); words tile, which, x87_store32(1.0), 1u32);
        let limb = e.mem.u32(base + 0xc0);
        let name = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0066_e950,
            crate::forms::actorvalue::actor_value_get_actor_value_name(e, crate::word_as(limb))
        );
        let tile = e.mem.u32(base + 0x4c);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(0xfc4u32), crate::word_as(name), 1u8); words tile, 0xfc4u32, name, 1u32);
        return 0.0;
    }
    let mut done = x87_store32(0.0);
    let mut total = x87_store32(0.0);
    let list = e.mem.u32(wound);
    walk_list(e, list, |e, node| {
        let item = node_item(e, node);
        let sequence = e.mem.u32(item);
        let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0049_3770,
            crate::forms::inventory_updates::query_first_value(e, crate::word_as(sequence))
        ))
        .f64();
        done = x87_store32(x87_add(value, x87_m32(done)));
        let length = engine_core::typed_call!(crate::forms::FAMILY, 0x0050_8100, crate::forms::fields::read_f32_at_30(e, crate::word_as(sequence)); registers sequence).f64();
        let start = engine_core::typed_call!(crate::interface::FAMILY, 0x0075_9450, crate::interface::fields::computersmenu_read_f32_at_2c(e, crate::word_as(sequence)); registers sequence).f64();
        total = x87_store32(x87_add(x87_sub(length, start), x87_m32(total)));
        true
    });

    if x87_load32(done) < e.global::<f64>(SURGERY_ZERO_DOUBLE) {
        done = x87_store32(0.0);
    }
    done = x87_store32(x87_div(x87_load32(done), x87_m32(total)));
    let left = x87_store32(x87_sub(1.0, x87_load32(done)));
    f32::from_bits(x87_quiet_bits(left))
}

// Typed from 007e59f0
pub fn surgery_menu_set_limb_sequences(e: &mut Engine, _this: Ptr, fraction: f32) {
    let me = e.global::<u32>(SURGERY_MENU_ME);
    let wound = typed_call!(crate::interface::FAMILY, 0x007e_5720, crate::interface::character_menus::surgery_menu_get_current_limb_wound(e, Ptr::new(me)); inline);
    let list = e.mem.u32(wound);
    walk_list(e, list, |e, node| {
        let item = node_item(e, node);
        let sequence = e.mem.u32(item);
        let length = engine_core::typed_call!(crate::forms::FAMILY, 0x0050_8100, crate::forms::fields::read_f32_at_30(e, crate::word_as(sequence)); registers sequence).f64();
        let phase = x87_store32(x87_mul(length, x87_m32(fraction.to_bits())));
        let item = node_item(e, node);
        let sequence = e.mem.u32(item);
        engine_core::typed_call!(crate::animation::FAMILY, 0x00a3_28b0, crate::animation::sequence_update::set_phase(e, crate::word_as(sequence), crate::word_as(x87_quiet_bits(phase)), 1u8); words sequence, x87_quiet_bits(phase), 1u32);
        true
    });

    e.with_stack(0xc, |e, data| {
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(data), crate::word_as(x87_store32(0.0)), 1u8, 0u8); words data, x87_store32(0.0), 1u32, 0u32);
        let root = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, SKIN_ROOT_HOLDER)
        );
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(root), crate::word_as(data)));
    });
}

// Typed from 007e5a90
pub fn surgery_menu_update_animations(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let frame = e.mem.u32(base + 0xe0);
    let manager = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b230,
        crate::dispatch::scene::first_controller(e, crate::word_as(frame))
    )
    .addr();

    e.with_stack(0x30, |e, locals| {
        let (name, data, final_data) = (locals.addr(), locals.addr() + 0xc, locals.addr() + 0x1c);
        if manager != 0 {
            let sequence = animation_sequence(e, this, manager, name);
            let elapsed = engine_core::typed_call!(crate::scripts::FAMILY, 0x0084_d030, crate::scripts::run::float_at_c(e, crate::word_as(CLOCK)));
            let time = x87_store32(x87_add(elapsed, x87_m32(e.mem.u32(base + 0xec))));
            e.mem.set_u32(base + 0xec, time);
            if sequence != 0 {
                let time = x87_quiet_bits(e.mem.u32(base + 0xec));
                e.call(SEQUENCE_UPDATE, &args![sequence, time, 1u32]);
                let mut node = manager;
                while node != 0 {
                    if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_3270, crate::dispatch::scene::cast_if(e, crate::word_as(CONTROLLER_CLASS), crate::word_as(node)))
                        != 0
                    {
                        let time = x87_quiet_bits(e.mem.u32(base + 0xec));
                        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(data), crate::word_as(time), 0u8, 0u8); words data, time, 0u32, 0u32);
                        e.vcall(node, 0x94, &args![data]);
                        break;
                    }
                    node = engine_core::typed_call!(crate::dispatch::FAMILY, 0x004a_8a90, crate::dispatch::scene::next_controller(e, crate::word_as(node)));
                }
            }
        }
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(final_data), crate::word_as(x87_store32(0.0)), 0u8, 0u8); words final_data, x87_store32(0.0), 0u32, 0u32);
        let frame = e.mem.u32(base + 0xe0);
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(frame), crate::word_as(final_data)));
    });
}

// Typed from 007e5ff0
pub fn surgery_menu_place_decal(e: &mut Engine, _this: Ptr, x: f32, y: f32, good: u8) {
    e.with_stack(0x120, |e, frame| {
        let ebp = frame.addr() + 0x120;
        let local = |offset: u32| ebp - offset;
        let (origin, direction, pick) = (local(0xe8), local(0xa8), local(0xdc));
        let (hit, decal) = (local(0x9c), local(0x8c));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, origin));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, direction));
        let width = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004d_c1f0, crate::cell_refs::fields::renderer_read_render_width(e));
        let pixel_x = x87_store32(x87_mul(f64::from(width), x87_m32(x.to_bits())));
        let height = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004d_c200, crate::cell_refs::fields::renderer_read_render_height(e));
        let pixel_y = x87_store32(x87_mul(f64::from(height), x87_m32(y.to_bits())));
        let row = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, x87_load32(pixel_y)))).u32();
        let column = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, x87_load32(pixel_x)))).u32();
        let camera = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, CAMERA_HOLDER)
        );
        { let arg0 = camera; let arg1 = column; let arg2 = row; let arg3 = origin; let arg4 = direction; let arg5 = 0u32; engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_1080, crate::nimain::camera::window_point_to_ray(e, crate::word_as(arg0), crate::word_as(arg1), crate::word_as(arg2), crate::word_as(arg3), crate::word_as(arg4), crate::word_as(arg5)); registers arg0, arg1, arg2, arg3, arg4, arg5) };
        for i in 0..3 {
            let word = e.global::<u32>(DEFAULT_HIT + 4 * i);
            e.mem.set_u32(hit + 4 * i, word);
        }
        typed_call!(
            crate::collision::FAMILY,
            0x00e9_8f20,
            crate::collision::pick_results::pick_construct(e, Ptr::new(pick), 0u32, 8u32)
        );
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_8b30, crate::cell_refs::tes_p2::fn_00458b30(e, crate::word_as(pick), 0u8); words pick, 0u32);
        let me = e.global::<u32>(SURGERY_MENU_ME);
        let scar = e.mem.u32(me + 0xe8);
        engine_core::typed_call!(crate::interface::FAMILY, 0x0070_5fc0, crate::interface::interface_ranges::fn_00705fc0(e, crate::word_as(pick), crate::word_as(scar)));
        if typed_call!(
            crate::collision::FAMILY,
            0x00e9_8e20,
            crate::collision::pick_results::pick_objects(
                e,
                Ptr::new(pick),
                origin,
                direction,
                false,
            );
            words pick, origin, direction, 0u32
        ) {
            let results = engine_core::typed_call!(crate::scripts::FAMILY, 0x0050_0940, crate::scripts::run::plus_18(e, crate::word_as(pick)));
            let record = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0096_8670, crate::dispatch::refs::array_item(e, crate::word_as(results), 0u32));
            if record != 0 {
                let point = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_3f40, crate::extra_data::records::plane_center(e, crate::word_as(record)));
                for i in 0..3 {
                    let word = e.mem.u32(point + 4 * i);
                    e.mem.set_u32(hit + 4 * i, word);
                }
                let raised = x87_store32(x87_add(
                    x87_load32(e.mem.u32(hit + 8)),
                    e.global::<f64>(TEN_DOUBLE),
                ));
                e.mem.set_u32(hit + 8, raised);
            }
        }
        let name = if good != 0 {
            GOOD_DECAL_NAME
        } else {
            BAD_DECAL_NAME
        };
        let form = e.call(FORM_BY_EDITOR_ID, &args![name]).u32();
        let texture_set = e
            .call(
                DYNAMIC_CAST,
                &args![form, 0u32, CAST_SOURCE, CAST_TARGET, 0u32],
            )
            .u32();
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_37b0, crate::cell_refs::bgsdecalmanager::fn_004a37b0(e, crate::word_as(decal)));
        for i in 0..3 {
            let word = e.mem.u32(hit + 4 * i);
            e.mem.set_u32(decal + 4 * i, word);
        }
        let (zero, one) = (x87_store32(0.0), x87_store32(1.0));
        let up = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, local(0x104), zero, zero, one)
        );
        for i in 0..3 {
            let word = e.mem.u32(up + 4 * i);
            e.mem.set_u32(local(0x80) + 4 * i, word);
        }
        let me = e.global::<u32>(SURGERY_MENU_ME);
        let scar = e.mem.u32(me + 0xe8);
        e.mem.set_u32(local(0x64), scar);
        let value = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_4240, crate::cell_refs::operations::query_elapsed_time_owner(e); registers ).f64();
        e.mem.set_u32(local(0x48), x87_store32(value));
        e.mem.set_u32(local(0x5c), texture_set);
        e.mem.set_u8(local(0x1a), 0);
        let player = e.global::<u32>(SURGERY_PLAYER);
        let word = engine_core::typed_call!(crate::ai_queries::FAMILY, 0x008d_6f30, crate::ai_queries::queries::word_at_40(e, crate::word_as(player)));
        e.mem.set_u32(local(0x44), word);
        let half = x87_quiet_bits(e.global::<u32>(HALF));
        e.mem.set_u32(local(0x54), half);
        e.mem.set_u32(local(0x50), half);
        let twenty = x87_quiet_bits(e.global::<u32>(TWENTY));
        e.mem.set_u32(local(0x4c), twenty);
        e.mem.set_u32(local(0x30), zero);
        let side = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, local(0x110), one, zero, zero)
        );
        for i in 0..3 {
            let word = e.mem.u32(side + 4 * i);
            e.mem.set_u32(local(0x2c) + 4 * i, word);
        }
        let seventy_five = x87_quiet_bits(e.global::<u32>(CONDITION_75));
        e.mem.set_u32(local(0x34), seventy_five);
        e.mem.set_u8(local(0x18), 1);
        e.mem.set_u8(local(0x17), 1);
        e.mem.set_u8(local(0x15), 0);
        let manager = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0049_fef0, crate::cell_refs::operations::initialize_globals(e)).addr();
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_10d0, crate::cell_refs::bgsdecalmanager::bgs_decal_manager_add_decal(e, crate::word_as(manager), crate::word_as(decal), crate::word_as(1u32), crate::word_as(1u32)));
        typed_call!(
            crate::collision::FAMILY,
            0x00e9_8fa0,
            crate::collision::pick_results::pick_destruct(e, Ptr::new(pick))
        );
    });
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0075_3770, character_tiles_ready(Ptr) -> bool),
        entry!(0x007a_c730, race_sex_menu_create(u32) -> u32),
        entry!(0x007a_da40, race_sex_menu_close()),
        entry!(
            0x007a_e240,
            race_sex_menu_do_still_down(Ptr<RaceSexMenu>, i32, u32)
        ),
        entry!(0x007a_e420, race_sex_menu_do_idle(Ptr<RaceSexMenu>)),
        entry!(
            0x007a_ecb0,
            race_sex_menu_do_gamepad(Ptr<RaceSexMenu>, i32, u32) -> bool
        ),
        entry!(
            0x007a_f180,
            race_sex_menu_set_active_list(Ptr<RaceSexMenu>, i32) -> u8
        ),
        entry!(
            0x007a_f6b0,
            race_sex_menu_update_scroll_arrows(Ptr<RaceSexMenu>)
        ),
        entry!(
            0x007a_f900,
            race_sex_menu_on_hair_color_slider_change(Ptr<RaceSexMenu>, u32)
        ),
        entry!(
            0x007a_fa40,
            race_sex_menu_set_hair_color_sliders(Ptr<RaceSexMenu>, u32)
        ),
        entry!(
            0x007a_faf0,
            race_sex_menu_add_face_sliders(Ptr<RaceSexMenu>)
        ),
        entry!(
            0x007b_16d0,
            refresh_face_slider(Ptr<RaceSexMenu>, i32, i32, u32) -> bool
        ),
        entry!(0x007b_18f0, refresh_face_sliders(Ptr<RaceSexMenu>, u32)),
        entry!(
            0x007b_1970,
            race_sex_menu_rotate_player(Ptr<RaceSexMenu>, f32, u32) -> u8
        ),
        entry!(
            0x007b_1b60,
            race_sex_menu_zoom_player(Ptr<RaceSexMenu>, f32, u32) -> u8
        ),
        entry!(0x007b_1e70, update_head(Ptr<RaceSexMenu>, bool, bool, bool)),
        entry!(0x007b_27c0, update_eyes(Ptr<RaceSexMenu>) -> bool),
        entry!(0x007b_2b50, recolor_hair(Ptr<RaceSexMenu>, bool) -> bool),
        entry!(0x007b_3660, pack_hair_color(Ptr<RaceSexMenu>)),
        entry!(
            0x007b_3760,
            menu_option_set_value(Ptr<MenuOption>, i32) -> bool
        ),
        entry!(0x007b_3900, option_step_count(Ptr<MenuOption>) -> i32),
        entry!(0x007c_0a40, slot_machine_menu_create(u32, i32, i32, i32) -> u32),
        entry!(0x007c_1450, slot_tiles_ready(Ptr<SlotMachineMenu>) -> bool),
        entry!(
            0x007c_1490,
            slot_machine_menu_initialize_casino_data(Ptr<SlotMachineMenu>) -> bool
        ),
        entry!(
            0x007c_16b0,
            slot_machine_menu_setup_active_reels(Ptr<SlotMachineMenu>) -> bool
        ),
        entry!(0x007c_19c0, render_slot_machine()),
        entry!(
            0x007c_1af0,
            slot_machine_menu_prepare_3d_elements(Ptr<SlotMachineMenu>)
        ),
        entry!(0x007c_2180, create_slot_camera(Ptr) -> u32),
        entry!(
            0x007c_2460,
            slot_machine_menu_do_click(Ptr<SlotMachineMenu>, u32, u32)
        ),
        entry!(0x007c_2c70, slot_machine_menu_do_idle(Ptr<SlotMachineMenu>)),
        entry!(0x007c_40b0, set_reel_faces(Ptr<SlotMachineMenu>)),
        entry!(0x007c_4d70, refresh_reel_faces(Ptr<SlotMachineMenu>)),
        entry!(
            0x007c_5760,
            slot_machine_menu_interpret_spin(Ptr<SlotMachineMenu>) -> u32
        ),
        entry!(0x007c_5e60, settle_idle_chips(Ptr<SlotMachineMenu>)),
        entry!(0x007c_6120, special_book_menu_close()),
        entry!(0x007c_6200, special_book_menu_do_idle(Ptr)),
        entry!(0x007c_6550, special_book_menu_do_click(Ptr, u32, u32)),
        entry!(0x007c_6ce0, special_book_menu_init_book(Ptr)),
        entry!(0x007c_99c0, special_book_menu_init_camera(Ptr) -> u32),
        entry!(0x007c_9ca0, render_book_scene()),
        entry!(0x007c_9dc0, special_book_menu_turn_page(Ptr, u8) -> bool),
        entry!(0x007c_a080, create_book_button(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x007c_a200,build_actor_value_button(u32,u32,u32,u32,u32,i32,crate::scripts::run_manager::VarArgs) -> u32),
        entry!(0x007c_a2c0, create_text_item(Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x007c_a5f0, show_remaining_points(u32)),
        entry!(0x007c_acd0, special_book_menu_refresh_page(Ptr)),
        entry!(
            0x007c_add0,
            special_book_menu_load_button_and_text_images(Ptr)
        ),
        entry!(0x007e_1b10, surgery_menu_do_click(Ptr, u32, u32)),
        entry!(0x007e_23c0, surgery_menu_do_idle(Ptr)),
        entry!(0x007e_28b0, surgery_menu_burn_flesh(Ptr)),
        entry!(0x007e_2de0, surgery_menu_update_flesh(Ptr) -> f32),
        entry!(0x007e_3890, surgery_menu_update_tool_location(Ptr, bool)),
        entry!(
            0x007e_42c0,
            surgery_menu_place_tool_in_window(Ptr, i32, i32)
        ),
        entry!(0x007e_4540, is_surgery_window_open(Ptr) -> bool),
        entry!(0x007e_47a0, render_surgery_skin()),
        entry!(0x007e_4920, surgery_menu_prepare_sequences(u32)),
        entry!(0x007e_5250, surgery_menu_sort_sequence_by_cursor_distance(u32, u32) -> i32),
        entry!(0x007e_5420, find_closest_point(u32, u32, u32) -> u32),
        entry!(0x007e_5720, surgery_menu_get_current_limb_wound(Ptr) -> u32),
        entry!(0x007e_5780, surgery_menu_limb_wound_reset_limb(Ptr)),
        entry!(0x007e_5810, surgery_menu_reset_limb(u32)),
        entry!(0x007e_5890, surgery_menu_reset_all_limbs()),
        entry!(0x007e_58e0, surgery_menu_get_limb_percent_from_sequences(Ptr) -> f32),
        entry!(0x007e_59f0, surgery_menu_set_limb_sequences(Ptr, f32)),
        entry!(0x007e_5a90, surgery_menu_update_animations(Ptr)),
        entry!(0x007e_5ff0, surgery_menu_place_decal(Ptr, f32, f32, u8)),
    ]
}

// Typed from 00753770
pub fn character_tiles_ready(e: &mut Engine, menu: Ptr) -> bool {
    let tiles = menu.addr().wrapping_add(0x2c);
    (0..7).all(|index| e.mem.u32(tiles.wrapping_add(4 * index)) != 0)
}
