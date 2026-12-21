//! Terminal grid, start menu options, and level-up selection.

use super::components::{
    component_menu_flag as menu_flag, component_set_int as set_int,
    component_set_tile_value_2 as set_tile_value, component_setting_string as setting_string,
    component_tile_value as tile_value,
};
use super::control::{
    component_float_trait as get_float, component_ftol as advancement_ftol, component_ftol as ftol,
    component_set_float as set_float, component_set_string_2 as set_string,
    component_setting_float as setting_float,
};
use super::inventory_dialog::mark_tile;
use super::inventory_dialog::{
    delete_item, first_node, menu_tile as menu_root, not_above, static_trait, StaticTrait,
};
use super::map_menu_p3::above;
use super::menu_lists::{node_item as dialog_node_item, node_next};
use engine_core::args;
use engine_core::prelude::*;
use engine_core::x87::x87_step;

layout! {


    pub struct HackingMenu: 0x1dc {

        0x194 pTerminal: u32,

        0x198 pTerminalRef: u32,

        0x19c pPassword: u32,

        0x1a0 iNumGuesses: u32,

        0x1a4 iTotGuesses: u32,

        0x1a8 iWordsHave: u32,

        0x1ac iWordLength: u32,

        0x1b0 iBufferPos: u32,

        0x1b4 iYStart: i32,

        0x1b8 iYInterval: i32,

        0x1bc iLastOffset: i32,

        0x1c0 pLastTarget: u32,


        0x1c4 eStage: u32,

        0x1c8 pOverTile: u32,

        0x1cc iCursorX: i32,

        0x1d0 dwAccessTime: u32,

        0x1d4 pCursorVis: u32,

        0x1d8 bSuppressEntry: bool,

        0x1d9 bUsedReset: bool,

        0x1da bTutorial: bool,
    }
}
layout! {




    pub struct ListBox: 0x30 {

        0x0C pContainerRect: Ptr,

        0x10 pHighlightedItem: Ptr,

        0x14 pScrollBar: Ptr,

        0x18 pTemplateName: Ptr,

        0x1C usNextIndex: u16,

        0x20 fTotalListHeight: f32,

        0x24 fSavedHighlightIndex: f32,

        0x28 fSavedScrollbarValue: f32,

        0x2C usFlags: u16,
    }
}
layout! {


    pub struct StartMenu: 0x1d8 {

        0x20 iClass: i32,

        0x84 lbMain: Inline<ListBox>,

        0xB4 lbSettings: Inline<ListBox>,

        0xE4 lbConfirm: Inline<ListBox>,

        0x114 lbOptions: Inline<ListBox>,

        0x144 lbDownloads: Inline<ListBox>,

        0x174 lbSaveLoad: Inline<ListBox>,

        0x1A4 pDirtyOption: Ptr,

        0x1A8 uiFlags: u32,

        0x1AC fSaveLoadThreshold: f32,

        0x1B0 pSaveGame: Ptr,

        0x1B4 pBrightnessOption: Ptr,

        0x1B8 spAlphaMap: Ptr,

        0x1BC pDownloadsOption: Ptr,

        0x1C0 pLoadOption: Ptr,

        0x1C4 pContinueOption: Ptr,



        0x1C8 iRemapDevice: u32,

        0x1D0 ENABLED_TRAIT: u32,
    }
}
enum BackStage {
    Confirm,
    Settings,
    Downloads,
    SaveLoad,
    Main,
    Nothing,
}
const ACTOR_VALUE_TO_INDEX: u32 = 0x0066_ec10;
const ADVANCEMENT_ONE_DOUBLE: u32 = 0x0101_2070;
const ADVANCEMENT_ZERO_DOUBLE: u32 = 0x0101_2060;
const ANIMATING_TEXT_BUFFER: u32 = 0x0045_8b50;
const ASPECT_LIMIT: u32 = 0x0107_6e60;
const AVAILABLE_PERKS: u32 = 0xc4;
const BINDING_MENU_CLASS: u32 = 0x3e9;
const BOTTOM_TEXT: u32 = 0x0106_f88c;
const BYTE_FLAG_HOLDER: u32 = 0x011d_a034;
const CALLBACK_OWNER: u32 = 0x011d_e134;
const CHARACTERS_PER_ROW: u32 = 0x0103_5710;
const CHILD_MENU: u32 = 0x011d_aac8;
const CHOOSE_CONTINUE: u32 = 0x007d_0440;
const CHOOSE_DOWNLOADS: u32 = 0x007d_0550;
const CHOOSE_SAVE: u32 = 0x007d_0680;
const CHOOSE_LOAD: u32 = 0x007d_06c0;
const CHOOSE_CONTROL_REMAP: u32 = 0x007d_0c50;
const ENUMERATE_DOWNLOADS_CALLBACK: u32 = 0x007d_4c50;
const CHOOSE_BACK: u32 = 0x007d_0e40;
const CHOOSE_HELP: u32 = 0x007d_0770;
const CLAMPED_ACTOR_VALUE: u32 = 0x0066_ef50;
const COLOR_SET: u32 = 0x0041_4430;
const CONFIRM_SAVE_LOAD: u32 = 0x007d_40a0;
const CONTROL_CHOOSE: u32 = 0x007d_0cb0;
const CONTROL_MODE_LABELS: u32 = 0x011d_5730;
const COPIED_GLOBAL_ONE: u32 = 0x0119_f27c;
const COPIED_GLOBAL_TWO: u32 = 0x0119_f280;
const COPIED_SETTING_ONE: u32 = 0x011d_42d0;
const COPIED_SETTING_TWO: u32 = 0x011d_2934;
const CREDITS_MENU_CLASS: u32 = 0x417;
const CREDITS_SETTING: u32 = 0x011c_3f3c;
const CURRENT_PAGE: u32 = 0x28;
const CURRENT_PAGE_TEXT: u32 = 0x0107_3cc8;
const CURRENT_VALUE_TEXT: u32 = 0x0107_02d8;
const CURR_POINTS: u32 = 0x54;
const DEFAULT_INTERVAL: u32 = 0x0101_3974;
const DOUBLE_ONE: u32 = 0x0101_2070;
const DOUBLE_ZERO: u32 = 0x0101_2060;
const ENABLED_TEXT: u32 = 0x0107_0244;
const ENABLED_TRAIT: StaticTrait = StaticTrait {
    guard: 0x011d_a0a4,
    bit: 1,
    cache: 0x011d_a0a0,
    name: ENABLED_TEXT,
};
const END_PAGE_TEXT: u32 = 0x0107_3d24;
const ENTRY_TEXT: u32 = 0xe0;
const FADE_DEADLINE: u32 = 0x011d_ac60;
const FILE_CHARACTERS: u32 = 0x198;
const FILE_FINDER_GET_FILE: u32 = 0x00af_df20;
const FILE_LINE_FORMAT: u32 = 0x0101_2058;
const FILE_LINE_TEMPLATE: u32 = 0x0107_2a54;
const FIND_CLOSE: u32 = 0x00fd_f064;
const FIND_FIRST_FILE: u32 = 0x00fd_f070;
const FIRST_WORD: u32 = 0x0055_9450;
const NEW_GAME_STARTED: u32 = 0x011d_8907;
const FLASH_PERIOD: u32 = 0x011d_96a4;
const FLASH_PERIOD_INITIALIZED: u32 = 0x011d_96a8;
const FLASH_PERIOD_TRAIT_NAME: u32 = 0x0107_2108;
const FLOAT_255: u32 = 0x0102_3cd8;
const FLOAT_MINUS_ONE: u32 = 0x0101_2054;
const FLOAT_MODEL_SCALE: u32 = 0x0107_3f20;
const RENDER_INTERFACE_MENUS: u32 = 0x0071_3fb0;
const DELETE_OPTION_CALLBACK: u32 = 0x007c_e970;
const RESET_OPTIONS_CALLBACK: u32 = 0x007c_fdc0;
const SET_KEY_LABEL_CALLBACK: u32 = 0x007c_fe40;
const APPLY_USER_OPTIONS: u32 = 0x007d_3aa0;

const SAVE_LOAD_LIST_DATA_AT: u32 = 0x007d_86c0;

const FORMAT_GLOW_BUTTON: u32 = 0x0107_6ee4;
const FORMAT_NUMBER: u32 = 0x0102_0764;
const FORMAT_SAVE_COUNT: u32 = 0x0107_6fb0;
const FORMAT_STRING: u32 = 0x0101_9f08;
const FORMAT_STRING_NUMBER: u32 = 0x0104_700c;
const FULL_ALPHA_DOUBLE: u32 = 0x0101_e568;
const FULL_ALPHA_FLOAT: u32 = 0x0102_3cd8;
const GAMEPAD_BUTTON_TO_KEY: u32 = 0x0071_89c0;
const GARBAGE_CHARACTERS: u32 = 0x0107_2ae0;
const GLOW_BUTTON_NAMES: [(u32, u32); 11] = [
    (7, 0x0107_6f18),
    (8, 0x0107_6f2c),
    (9, 0x0107_6f28),
    (10, 0x0102_1568),
    (11, 0x0107_6f24),
    (12, 0x0103_45e4),
    (13, 0x0107_6f20),
    (14, 0x0106_e79c),
    (15, 0x0107_6f30),
    (16, 0x0107_6f38),
    (17, 0x0107_6f34),
];
const GRID_ROW_CONSTRUCTOR: u32 = 0x0096_a2d0;
const GRID_ROW_DESTRUCTOR: u32 = 0x0070_2220;
const GUESSES_FORMAT: u32 = 0x0107_29ac;
const GUESSES_SETTING: u32 = 0x011d_2e20;
const GUESS_TILES: u32 = 0x174;
const HACKING_MENU: u32 = 0x011d_95b8;
const HACKING_MENU_CLASS: u32 = 0x41f;
const HACKING_MENU_VTABLE: u32 = 0x0107_28f4;
const HALF_ALPHA_FLOAT: u32 = 0x0101_e704;
const HALF_DOUBLE: u32 = 0x0101_1588;
const HEADER_SETTING_ONE: u32 = 0x011d_33cc;
const HEADER_SETTING_TWO: u32 = 0x011d_430c;
const HELP_TABLE_OFFSET: u32 = 0x4d4;
const HEX_PREFIX: u32 = 0x0107_2a50;
const HIGHLIGHT_BOX_TEXT: u32 = 0x0106_f898;
const HIGHLIGHT_Y_TEXT: u32 = 0x0106_f8c0;
const HIGHLIGHT_Y_TRAIT: StaticTrait = StaticTrait {
    guard: 0x011d_a0b8,
    bit: 1,
    cache: 0x011d_a0b4,
    name: HIGHLIGHT_Y_TEXT,
};
const IDLE_GATE_OBJECT: u32 = 0x011d_a0c4;
const IDLE_STEP_A: u32 = 0x007d_5830;
const IDLE_STEP_B: u32 = 0x007d_52a0;
const INITIALIZE_SAVE_LOAD_LIST_ITEM: u32 = 0x007d_67b0;
const INTERFACE_MANAGER: u32 = 0x011d_95bc;
const INTERVAL_SCALE: u32 = 0x0101_7b70;
const INTRO_LINES: [(u32, i32, u8); 14] = [
    (0x011d_3f58, 0, 0),
    (0x011d_3a38, 2, 0),
    (0x011d_3c64, 4, 1),
    (0x011d_4c00, 6, 0),
    (0x011d_4d5c, 8, 1),
    (0x011d_3030, 9, 1),
    (0x011d_4b94, 0xb, 0),
    (0x011d_1f44, 0xc, 0),
    (0x011d_1d9c, 0xd, 0),
    (0x011d_306c, 0xe, 0),
    (0x011d_484c, 0xf, 0),
    (0x011d_4f18, 0x10, 0),
    (0x011d_4690, 0x11, 0),
    (0x011d_2130, 0x13, 1),
];
const INTRO_NEXT_TIME: u32 = 0x011d_969c;
const IO_LINES: u32 = 0x28;
const IO_LINE_COUNT: u32 = 0x2e;
const KEY_NAMES_KEYBOARD: u32 = 0x011d_52f0;
const KEY_NAMES_MOUSE: u32 = 0x011d_5240;
const KEY_NAMES_PAD: u32 = 0x011d_5130;
const LEFT_TEXT: u32 = 0x0106_f884;
const LEVEL_FORMAT_SETTING: u32 = 0x011d_4048;
const LEVEL_UP_CREATE_FAILED: u32 = 0x0107_3d48;
const LEVEL_UP_MENU_CLASS: u32 = 0x403;
const LEVEL_UP_MENU_FILE: u32 = 0x0107_3d9c;
const LEVEL_UP_MENU_ME: u32 = 0x011d_9fdc;
const LEVEL_UP_PLAYER: u32 = 0x011d_ea3c;
const LIKENESS_FORMAT: u32 = 0x0107_29b4;
const LINE_INTERVAL_SETTINGS: [u32; 3] = [0x011d_3dc0, 0x011d_4e4c, 0x011d_3510];

const LIST_BOX_IS_ENABLED: u32 = 0x007d_7580;
const AVAILABLE_PERKS_COUNT: u32 = 0x005a_e380;
const LOADING_BYTE: u32 = 0x011a_0294;
const LOADING_MENU: u32 = 0x011d_a0c0;
const LOADING_MENU_UPDATE: u32 = 0x0078_9820;
const LOCKOUT_SETTING_ONE: u32 = 0x011d_31bc;
const LOCKOUT_SETTING_TWO: u32 = 0x011d_30e4;
const LOG_FORMAT: u32 = 0x0101_996c;
const LOG_LINE_TEMPLATE: u32 = 0x0107_29c8;
const LOG_MESSAGE: u32 = 0x005b_5e40;
const LOG_TILES: u32 = 0x168;
const MAIN_MENU_BYTE: u32 = 0x011d_aacd;
const MAIN_OBJECT: u32 = 0x011d_ea0c;
const MAKE_LOAD_SCREEN_LIST: u32 = 0x0078_a5a0;
const MAX_POINTS: u32 = 0x5c;
const MAX_VALUE_TEXT: u32 = 0x0107_3df8;
const MENU_FILE: u32 = 0x0107_2990;
const MENU_REFRESH_A: u32 = 0x007d_6160;
const MENU_TILES: u32 = 0x2c;
const MESSAGE_CALLBACK: u32 = 0x007d_3a30;
const MIN_VALUE_TEXT: u32 = 0x0107_3dec;
const MISSING_TILE_MESSAGE: u32 = 0x0107_2954;
const NAME_RANK_FORMAT: u32 = 0x0106_eb00;
const NETWORK_CALLBACK: u32 = 0x007d_6990;
const NEXT_FLASH_TIME: u32 = 0x011d_96a0;
const NUMBER_OF_ITEMS_TEXT: u32 = 0x0106_f8f8;
const NUMBER_OF_VISIBLE_ITEMS_TEXT: u32 = 0x0106_f860;
const NUM_FILTERED_TEXT: u32 = 0x0106_f8d0;
const NUM_FILTERED_TRAIT: StaticTrait = StaticTrait {
    guard: 0x011d_a09c,
    bit: 1,
    cache: 0x011d_a098,
    name: NUM_FILTERED_TEXT,
};
const ONE_DOUBLE: u32 = 0x0101_2070;
const ONE_POINT_SETTING_0: u32 = 0x011d_2a24;
const ONE_POINT_SETTING_1: u32 = 0x011d_2e74;
const OPTIONS_ARRAY: u32 = 0x011d_ab88;
const OPTION_LABELS: u32 = 0x011d_51d0;
const OPTION_ROWS: [(u32, u32, u32); 23] = [
    (0x011d_3564, 0x007d_0440, 3),
    (0x011d_216c, 0x007d_0490, 1),
    (0x011d_3b8c, 0x007d_06c0, 2),
    (0x011d_4888, 0x007d_0680, 3),
    (0x011d_1fe0, 0x007d_0700, 3),
    (0x011d_2580, 0x007d_0770, 2),
    (0x011d_46b4, 0x007d_04d0, 1),
    (0x011d_433c, 0x007d_0550, 1),
    (0x011d_42e8, 0x007d_0a10, 3),
    (0x011d_3d90, 0x007d_0d40, 4),
    (0x011d_375c, 0x007d_0d70, 4),
    (0x011d_219c, 0x007d_0dc0, 4),
    (0x011d_1f50, 0x007d_0df0, 4),
    (0x011d_34f8, 0x007d_32b0, 128),
    (0x011d_34f8, 0x007d_3190, 256),
    (0x011d_34f8, 0x007d_3470, 512),
    (0x011d_34f8, 0x007d_35c0, 1024),
    (0x011d_34f8, 0x007d_3620, 2048),
    (0x011d_3684, 0x007d_0e40, 3968),
    (0x011d_2730, 0x007d_0a70, 8192),
    (0x011d_1e84, 0x007d_0bf0, 12288),
    (0x011d_29f4, 0x007d_0e40, 12288),
    (0x011d_3828, 0x007d_0c50, 64),
];
const OVERFLOW_VALUE_TEXT: u32 = 0x0107_3e04;
const PASSWORD_MESSAGE: u32 = 0x0107_29e8;
const PERKS_LIST: u32 = 0x94;
const PERK_COMPARE: u32 = 0x0078_65d0;
const PERK_EFFECT_LIST: u32 = 0x011d_a050;
const PERK_EVERY_LEVELS_SETTING: u32 = 0x011c_d074;
const PERK_CONDITIONS_MATCH: u32 = 0x005e_b5e0;
const PERK_LIST_HOLDER: u32 = 0x011c_3f2c;
const PERK_TEMPLATE_TEXT: u32 = 0x0107_3db8;
const PERK_UPDATE_CALLBACK: u32 = 0x0078_6240;
const PLAIN_FORMAT: u32 = 0x0101_9f08;
const PLAYER: u32 = 0x011d_ea3c;
const PLAY_MENU_SOUND: u32 = 0x0071_7280;
const POINTER_LIST_REMOVE_ALL: u32 = 0x004e_d900;
const POINTER_LIST_REMOVE_TAIL: u32 = 0x004e_df00;
const POINTS_FORMAT_SETTING_0: u32 = 0x011d_1d48;
const POINTS_FORMAT_SETTING_1: u32 = 0x011d_2a00;
const PRINT_FORMATTED: u32 = 0x0040_6d00;
const PRINT_MESSAGE: u32 = 0x005b_5e40;
const PROMPT_TEMPLATE: u32 = 0x0107_293c;
const PROMPT_TEXT: u32 = 0x0106_92d0;
const RESET_PERK_CALLBACK: u32 = 0x0078_6200;
const RESET_SKILL_CALLBACK: u32 = 0x0078_6170;
const RETRY_DELAY_SETTING: u32 = 0x011d_0b90;
const RETRY_TIME: u32 = 0x011d_95c0;
const RIGHT_TEXT: u32 = 0x0106_f87c;
const ROUND_TO_MULTIPLE: u32 = 0x004b_d510;
const ROWS_PER_COLUMN: u32 = 0x0103_56f8;
const SAVES_FOLDER_SETTING: u32 = 0x011c_3f74;
const SAVE_COLOR: u32 = 0x011d_9674;
const SAVE_LOAD_IDLE: u32 = 0x007d_5af0;
const SCRIPT_LIST: u32 = 0x011d_abd8;
const SCROLL_DELTA_TEXT: u32 = 0x0106_f90c;
const SECOND_COLUMN_OFFSET: u32 = 0x0107_29c0;
const SELECTED_HEIGHT_TEXT: u32 = 0x0106_f8ac;
const SELECTED_HEIGHT_TRAIT: StaticTrait = StaticTrait {
    guard: 0x011d_a0b8,
    bit: 2,
    cache: 0x011d_a0b0,
    name: SELECTED_HEIGHT_TEXT,
};
const SELECTED_TEXT: u32 = 0x0107_1b64;
const PERK_IS_SELECTED_TRAIT: StaticTrait = StaticTrait {
    guard: 0x011d_a094,
    bit: 1,
    cache: 0x011d_a090,
    name: SELECTED_TEXT,
};
const PERK_CHANGE_SELECTION_TRAIT: StaticTrait = StaticTrait {
    guard: 0x011d_a0ac,
    bit: 1,
    cache: 0x011d_a0a8,
    name: SELECTED_TEXT,
};
const SAVE_CAPACITY_SETTING: u32 = 0x011d_25d4;
const CONTROL_REMAP_TITLE_SETTING: u32 = 0x011d_2b14;
const SAVE_COUNT_LABEL_SETTING: u32 = 0x011d_2c4c;
const NEW_GAME_SOUND_SETTING: u32 = 0x011d_4f78;
const NEW_GAME_QUEST_ID_STRING: u32 = 0x011d_ac00;
const SETTING_BINDING_TEXT: u32 = 0x011d_38b8;
const SETTING_BINDING_TITLE: u32 = 0x011d_3108;
const SETTING_KEY_NUMBER: u32 = 0x011d_2e14;
const SETTING_LABEL_A: u32 = 0x011d_2eec;
const SETTING_LABEL_B: u32 = 0x011d_48a0;
const SETTING_LABEL_C: u32 = 0x011d_2070;
const SETTING_LABEL_D: u32 = 0x011d_1fec;
const SLIDER_MAXIMUM_SETTING: u32 = 0x011d_ab60;
const SLIDER_MINIMUM_SETTING: u32 = 0x011d_ab98;
const SETTING_RESET_BUTTON_A: u32 = 0x011d_34f8;
const SETTING_RESET_BUTTON_B: u32 = 0x011d_3684;
const SETTING_RESET_TEXT: u32 = 0x011d_29dc;
const SETTING_SAVE_SELECTED: u32 = 0x011d_4930;
const SETTING_STRING_A: u32 = 0x011d_4630;
const SETTING_STRING_B: u32 = 0x011d_4354;
const SET_CURRENT_FOCUS_TARGET: u32 = 0x0071_5860;
const SET_DISPLAY_STRING_CALLBACK: u32 = 0x0078_6550;
const SET_IN_CODE_TEXT: u32 = 0x0107_0250;
const SHOW_TUTORIAL: u32 = 0x0071_8630;
const SIGN_IN_OBJECT: u32 = 0x011d_df38;
const SKILLS_LIST: u32 = 0x64;
const SKILL_CAP: u32 = 0x0101_6410;
const SKILL_LIST_COMPARE: u32 = 0x007d_a270;
const SKILL_LIST_ADD_ITEM: u32 = 0x0075_4690;
const SKILL_RANGE: u32 = 0x0101_7a40;
const SKILL_TEMPLATE_TEXT: u32 = 0x0107_3dcc;
const SOUNDS: u32 = 0x12c;
const SOUNDS_TO_PLAY: u32 = 0x011d_9604;
const SOUND_HANDLE_DESTRUCTOR: u32 = 0x0048_3710;
const SOUND_ID_CLICK: u32 = 0xfcb;
const SOURCE_FILE_NAME: u32 = 0x0107_6db0;
const STACKING_TYPE_ONE: u32 = 0x0107_04f0;
const STACKING_TYPE_TWO: u32 = 0x0107_04e8;
const START_FLOAT_MAX: u32 = 0x0101_6970;
const START_MENU: u32 = 0x011d_aac0;
const START_MENU_CLASS: u32 = 0x3f5;
const START_RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const START_SETTING_STRING: u32 = 0x0040_3df0;
const START_TRAIT_STRING: u32 = 4036;
const START_TRAIT_VISIBLE: u32 = 4003;
const START_TRAIT_Y: u32 = 4002;
const STRING_A: u32 = 0x011d_abcc;
const STRING_B: u32 = 0x011d_aad0;
const STRING_CONSTRUCTOR: u32 = 0x0040_37b0;
const STRING_COPY_NARROW: u32 = 0x0040_6d00;
const STRING_DESTRUCTOR: u32 = 0x0040_37d0;
const TAG_SKILL_SETTING: u32 = 0x011c_d6c0;
const TERMINAL_HACK_LOCK_LEVEL: u32 = 0x0050_11a0;
const TERMINAL_LOCK_OUT: u32 = 0x0050_1930;
const TERMINAL_MIN_SKILL: u32 = 0x0050_17a0;
const TEXTURE_OWNER: u32 = 0x011d_ea10;
const TEXT_ALPHA_CALLBACK: u32 = 0x0078_64e0;
const TEXT_ALPHA_FRAME: u32 = 0x0107_6ea8;
const TEXT_BACKGROUND_MODEL_NULL: u32 = 0x0107_6e2c;
const TEXT_CURRENT_VALUE: u32 = 0x0107_02d8;
const TEXT_EMPTY: u32 = 0x0104_7008;
const TEXT_END_CREDITS_MUSIC: u32 = 0x0107_6e08;
const TEXT_ITEM_TEMPLATE: u32 = 0x0107_6e94;
const TEXT_MAIN_TITLE_MUSIC: u32 = 0x0107_6f3c;
const TEXT_NUMBER_OF_VISIBLE_ITEMS: u32 = 0x0106_f860;
const TEXT_PATH_SEPARATOR: u32 = 0x0101_ffbc;
const TEXT_QUEST_NOT_FOUND: u32 = 0x0107_6f78;
const TEXT_SAVELOAD_TEMPLATE: u32 = 0x0107_6e7c;
const TEXT_SAVE_PATTERN: u32 = 0x0107_6e74;
const TEXT_SCROLLBAR_LOOP: u32 = 0x0107_0260;
const TEXT_SET_IN_CODE: u32 = 0x0107_0250;
const TEXT_USER_TRAIT_Y: u32 = 0x0106_f8f4;
const TEXT_VERSION: u32 = 0x0107_6e68;
const TEXT_VERTICAL_SPACING: u32 = 0x0106_f8e0;
const TEXT_XBOX_EXTRA: u32 = 0x0107_6dfc;
const TICK_CREATED: u32 = 0x011d_aab4;
const TILES: u32 = 0x10c;
const TILE_COUNT: i32 = 8;
const TILE_FIND_BY_NAME: u32 = 0x00a0_8b20;
const TILE_SET_COUNT: u32 = 0x0071_5c60;
const TILE_SET_INT_FROM_VALUE: u32 = 0x0071_5c60;
const TILE_VALUE_SET_FLOAT: u32 = 0x00a0_a270;
const TITLE_0_TEXT: u32 = 0x0107_3d3c;
const TITLE_1_TEXT: u32 = 0x0107_3d30;
const LEVEL_UP_TITLE_SETTING: u32 = 0x011d_33d8;
const LEVEL_UP_CONTINUE_SETTING: u32 = 0x011d_3564;
const LEVEL_UP_SECOND_PAGE_TITLE_SETTING: u32 = 0x011d_35c4;
const TOP_TEXT: u32 = 0x0106_f894;
const TRAIT_ALPHA: u32 = 4009;
const TRAIT_BRIGHTNESS: u32 = 4085;
const TRAIT_DELETE_ON_FADE: u32 = 6002;
const TRAIT_FONT: u32 = 4025;
const TRAIT_HEIGHT: u32 = 4016;
const TRAIT_LIST_INDEX: u32 = 4012;
const TRAIT_STRING: i32 = 0xfc4;
const TRAIT_TARGET: u32 = 4015;
const TRAIT_USER_0: u32 = 4100;
const TRAIT_USER_1: u32 = 4101;
const TRAIT_VISIBLE: i32 = 0xfa3;
const TRAIT_WIDTH: i32 = 0xfb1;
const TRAIT_WRAP_WIDTH: u32 = 4026;
const TRAIT_X: i32 = 0xfa1;
const TRAIT_Y: i32 = 0xfa2;
const TUTORIAL_IS_SHOWING: u32 = 0x0071_8840;
const TUTORIAL_MENU_CREATE: u32 = 0x007e_8890;
const TYPE_DESCRIPTOR_BOUND_OBJECT: u32 = 0x0118_3108;
const TYPE_DESCRIPTOR_FORM: u32 = 0x0118_3028;
const TYPE_DESCRIPTOR_FORM_DERIVED_A: u32 = 0x0118_6130;
const TYPE_DESCRIPTOR_FORM_DERIVED_B: u32 = 0x0118_63d4;
const TYPE_DESCRIPTOR_NPC: u32 = 0x0118_3a1c;
const TYPE_DESCRIPTOR_OPTION: u32 = 0x011a_0960;
const TYPE_DESCRIPTOR_QUEST: u32 = 0x0118_6500;
const TYPE_DESCRIPTOR_USER_OPTION: u32 = 0x011a_0980;
const TYPING_SOUND: u32 = 0x0107_2130;
const TYPING_SOUND_SCALE: u32 = 0x0101_6ff0;
const TYPING_SPACING: u32 = 0x011d_9694;
const TYPING_SPACING_INITIALIZED: u32 = 0x011d_9698;
const UNNAMED_PERK_SETTING: u32 = 0x011d_35b8;
const UPDATE_HIGHLIGHTED_SAVE_GAME_INFO: u32 = 0x007d_4df0;
const USED_BONUSES: u32 = 0x188;
const USER_OPTIONS_ARRAY: u32 = 0x011d_ab50;
const USER_OPTION_NEW: u32 = 0x007d_6350;
const USER_OPTION_ROWS: [(u32, u32, [u32; 4], &[u32]); 34] = [
    (
        0x011d_366c,
        0x007d_1260,
        [8, 0, 3, 85],
        &[0x011d_4fc0, 0x011d_466c, 0x011d_4ed0],
    ),
    (
        0x011d_1d78,
        0x007d_13a0,
        [8, 0, 2, 0],
        &[0x011d_4dec, 0x011d_258c],
    ),
    (
        0x011d_1e30,
        0x007d_11d0,
        [8, 0, 5, 85],
        &[
            0x011c_39a8,
            0x011c_3a94,
            0x011d_2fc4,
            0x011c_3a70,
            0x011c_39e8,
        ],
    ),
    (
        0x011d_4a20,
        0x007d_1510,
        [8, 0, 2, 0],
        &[0x011d_4dec, 0x011d_258c],
    ),
    (
        0x011d_3bec,
        0x007d_1570,
        [8, 0, 2, 0],
        &[0x011d_4dec, 0x011d_258c],
    ),
    (
        0x011d_3a50,
        0x007d_15d0,
        [8, 0, 2, 0],
        &[0x011d_4dec, 0x011d_258c],
    ),
    (
        0x011d_3ef8,
        0x007d_16f0,
        [8, 0, 2, 0],
        &[0x011d_4dec, 0x011d_258c],
    ),
    (0x011d_2520, 0x007d_19c0, [16, 2, 16, 0], &[]),
    (0x011d_2f34, 0x007d_1750, [16, 2, 16, 0], &[]),
    (
        0x011d_2940,
        0x007d_1840,
        [16, 0, 4, 55],
        &[0x011d_2124, 0x011d_5074, STRING_A, STRING_B],
    ),
    (
        0x011d_23c4,
        0x007d_1900,
        [16, 0, 4, 55],
        &[0x011d_2124, 0x011d_5074, STRING_A, STRING_B],
    ),
    (
        0x011d_21f0,
        0x007d_1b40,
        [16, 0, 3, 55],
        &[0x011d_2430, 0x011d_2cdc, 0x011d_4270],
    ),
    (0x011d_4e40, 0x007d_1bb0, [16, 2, 16, 0], &[]),
    (0x011d_22bc, 0x007d_1d10, [16, 2, 16, 0], &[]),
    (0x011d_31b0, 0x007d_1e60, [16, 2, 16, 0], &[]),
    (0x011d_3b98, 0x007d_1fb0, [16, 2, 16, 0], &[]),
    (0x011d_2610, 0x007d_20f0, [16, 2, 16, 0], &[]),
    (0x011d_34d4, 0x007d_2250, [16, 2, 16, 0], &[]),
    (0x011d_2484, 0x007d_23b0, [16, 2, 16, 0], &[]),
    (0x011d_2bec, 0x007d_2510, [16, 2, 16, 0], &[]),
    (0x011d_2afc, 0x007d_2650, [16, 2, 16, 0], &[]),
    (
        0x011d_28f8,
        0x007d_1440,
        [16, 0, 2, 0],
        &[0x011d_4dec, 0x011d_258c],
    ),
    (
        0x011d_2e5c,
        0x007d_1630,
        [16, 0, 2, 0],
        &[0x011d_4dec, 0x011d_258c],
    ),
    (
        0x011d_3c28,
        0x007d_1690,
        [16, 0, 2, 0],
        &[0x011d_4dec, 0x011d_258c],
    ),
    (0x011d_2e8c, 0x007d_2790, [32, 2, 26, 0], &[]),
    (0x011d_3054, 0x007d_29d0, [32, 2, 26, 0], &[]),
    (0x011d_4abc, 0x007d_28b0, [32, 2, 26, 0], &[]),
    (0x011d_24e4, 0x007d_2af0, [32, 2, 26, 0], &[]),
    (0x011d_399c, 0x007d_2c10, [32, 2, 26, 0], &[]),
    (0x011d_1dc0, 0x007d_2d30, [32, 2, 26, 0], &[]),
    (
        0x011d_4648,
        0x007d_2e50,
        [64, 0, 2, 0],
        &[0x011d_4dec, 0x011d_258c],
    ),
    (0x011d_25c8, 0x007d_2eb0, [64, 2, 16, 0], &[]),
    (
        0x011d_49fc,
        0x007d_2fc0,
        [64, 0, 2, 0],
        &[0x011d_4dec, 0x011d_258c],
    ),
    (
        0x011d_3750,
        0x007d_30e0,
        [64, 0, 2, 0],
        &[0x011d_4dec, 0x011d_258c],
    ),
];
const UT_ADDED_VALUE: u32 = 0x011d_9ff0;
const UT_BASE_VALUE: u32 = 0x011d_9fe4;
const UT_CURRENT_PAGE: u32 = 0x011d_9fe8;
const UT_CURR_POINTS: u32 = 0x011d_9fd8;
const UT_EXTRA_VALUE: u32 = 0x011d_9fec;
const UT_MAX_POINTS: u32 = 0x011d_9fd4;
const UT_RANK: u32 = 0x011d_9ff8;
const UT_SELECTED: u32 = 0x011d_9fe0;
const UT_TEXT_ALPHA: u32 = 0x011d_9ff4;
const VALUE_CALCULATE: u32 = 0x00a0_9410;
const VATS_OBJECT: u32 = 0x011f_2250;
const VATS_SET_MODE: u32 = 0x009c_6c30;
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
const WIDTH_LIMIT: u32 = 0x0107_4b88;
const WORDS_DO_NOT_FIT_MESSAGE: u32 = 0x0107_2a78;
const WORD_COUNT_SETTING_ONE: u32 = 0x011d_3318;
const WORD_COUNT_SETTING_TWO: u32 = 0x011d_3c4c;
const WORD_FILE: u32 = 0x0107_2a34;
const WORD_FILE_MESSAGE: u32 = 0x0107_2a00;
const WORD_LIST: u32 = 0x180;
const Y_OFFSET_SMALL_SCREEN: u32 = 0x0104_f2f0;
const ZERO_DOUBLE: u32 = 0x0101_2060;

fn add_used_bonus(e: &mut Engine, this: Ptr<HackingMenu>, tile: u32) {
    let column = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0x1004u32)); registers tile, 0x1004u32).f64();
    let scaled = x87_mul(column, e.mem.f64(ROWS_PER_COLUMN));
    let line = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfacu32)); registers tile, 0xfacu32).f64();
    let cell = super::bits(super::low_dword_signed(engine_core::x87::fistp_chop64(
        x87_add(line, scaled),
    )));
    let hit = typed_call!(crate::interface::FAMILY, 0x0076_9700, crate::interface::menu_selection::terminal_get_char_hit(e, this); inline)
        as u32;
    let position = cell.wrapping_mul(0xc).wrapping_add(hit).wrapping_sub(7);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), position);
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0076_b660,
            crate::main_unit::methods::ni_t_pointer_list_base_add_head(
                e,
                crate::word_as(this.addr() + USED_BONUSES),
                crate::word_as(slot)
            )
        );
    });
}

fn advancement_text_to_trait(e: &mut Engine, text: u32) -> u32 {
    u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(text))
        )
        .to_ne_bytes(),
    )
}

fn back_stage(e: &mut Engine) -> BackStage {
    let menu = start_menu_global(e);
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_7580,
        crate::interface::menu_lists::option_is_enabled(e, crate::word_as(menu.byte_add(0xe4)))
    ))
    .bool()
    {
        return BackStage::Confirm;
    }
    let menu = start_menu_global(e);
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_7580,
        crate::interface::menu_lists::option_is_enabled(e, crate::word_as(menu.byte_add(0xb4)))
    ))
    .bool()
    {
        return BackStage::Settings;
    }
    let menu = start_menu_global(e);
    if {
        let arg0 = menu.byte_add(0x144);
        engine_core::typed_call!(crate::interface::FAMILY, 0x0076_4e40, crate::interface::inventory_dialog::list_box_int_is_enabled(e, crate::word_as(arg0)); registers arg0)
    }
        .bool()
    {
        return BackStage::Downloads;
    }
    let menu = start_menu_global(e);
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_88a0,
        crate::interface::menu_lists::file_entry_is_enabled(
            e,
            crate::word_as(menu.byte_add(0x174))
        )
    ))
    .bool()
    {
        return BackStage::SaveLoad;
    }
    let menu = start_menu_global(e);
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_7580,
        crate::interface::menu_lists::option_is_enabled(e, crate::word_as(menu.byte_add(0x84)))
    ))
    .bool()
    {
        return BackStage::Main;
    }
    BackStage::Nothing
}

fn collect_available_perks(e: &mut Engine) {
    let holder = e.mem.u32(PERK_LIST_HOLDER);
    let mut node = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_0fb0,
        crate::forms::unplaced_members::member_178(e, crate::word_as(holder))
    );
    e.with_stack(4, |e, local| {
        while node != 0 && dialog_node_item(e, node) != 0 {
            let perk = dialog_node_item(e, node);
            e.mem.set_u32(local.addr(), perk);
            if perk_level(e, perk) > 0 && perk_qualifies(e, perk) {
                let me = level_up_me(e);
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5820,
                    crate::ai::actor_state::highprocess_update_operator_new(
                        e,
                        crate::word_as(me + AVAILABLE_PERKS),
                        crate::word_as(local)
                    )
                );
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    });
}

fn control_mode(e: &Engine, menu: Ptr) -> u32 {
    e.mem.u32(menu.addr() + 0x1c8)
}

pub(crate) fn delete_object(e: &mut Engine, object: u32) {
    if object != 0 {
        e.vcall(object, 0, &args![1u32]);
    }
}

fn fade(e: &mut Engine, menu: Ptr, kind: u32, flag: u32) {
    let minus_one = e.global::<f32>(FLOAT_MINUS_ONE);
    engine_core::typed_call!(crate::interface::FAMILY, 0x007d61e0, crate::interface::control::start_menu_fade(e, crate::word_as(menu), crate::word_as(kind), crate::word_as(flag), crate::word_as(0x8000_0000u32), crate::word_as(minus_one)); registers menu, kind, flag, 0x8000_0000u32, minus_one);
}

fn finish_hacking_create(e: &mut Engine, reference: u32, root: u32, menu: u32, depth: u32) -> u32 {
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
    e.set_global(HACKING_MENU, menu);
    let complete = e.with_stack(4, |e, index| {
        let complete = typed_call!(crate::interface::FAMILY, 0x0076_6a50, crate::interface::menu_selection::check_terminal_tiles(e, Ptr::new(me_hacking(e)), index); inline);
        if !complete {
            let missing = e.mem.u32(index.addr());
            e.call(PRINT_MESSAGE, &args![MISSING_TILE_MESSAGE, missing]);
        }
        complete
    });
    if !complete {
        return 0;
    }
    let kind = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(root), crate::word_as(0xfa7u32)); registers root, 0xfa7u32).f64();
    let matches = kind == e.mem.f64(STACKING_TYPE_ONE)
        || {
            let again = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(root), crate::word_as(0xfa7u32)); registers root, 0xfa7u32).f64();
            again == e.mem.f64(STACKING_TYPE_TWO)
        };
    if matches {
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(root), crate::word_as(0xfadu32), crate::word_as(x87_quiet_bits(depth)), 1u8); words root, 0xfadu32, x87_quiet_bits(depth), 1u32);
    }
    for (index, setting) in [(6u32, LOCKOUT_SETTING_ONE), (7, LOCKOUT_SETTING_TWO)] {
        let text = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(setting))
        );
        let tile = hacking_tile(e, me_hacking(e), index);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(TRAIT_STRING), crate::word_as(text), 1u8); words tile, TRAIT_STRING, text, 1u32);
    }
    let form = if reference != 0 {
        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference))
    } else {
        0
    };
    let locked_out = form != 0 && {
        let player = e.global::<u32>(PLAYER);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_6c60,
            crate::ai::playercharacter_p3::player_character_get_terminal_access(
                e,
                crate::word_as(player),
                crate::word_as(reference)
            )
        ) == 2
    };
    let me = Ptr::<HackingMenu>::new(me_hacking(e));
    if locked_out {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(root),
                crate::word_as(0x1006u32),
                crate::word_as(1u32)
            )
        );
        e.set(
            Ptr::<HackingMenu>::new(me_hacking(e)),
            HackingMenu::eStage,
            4,
        );
        let cursor = hacking_tile(e, me_hacking(e), 4);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(cursor),
                crate::word_as(TRAIT_VISIBLE),
                crate::word_as(0u32)
            )
        );
    } else {
        e.set(me, HackingMenu::pTerminal, form);
        e.set(me, HackingMenu::pTerminalRef, reference);
        let length = if e.get(me, HackingMenu::pTerminal) != 0 {
            let terminal = e.get(me, HackingMenu::pTerminal);
            let reference = e.get(me, HackingMenu::pTerminalRef);
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0050_1270,
                crate::forms::operations::bgs_terminal_get_hack_mini_game_value(
                    e,
                    crate::word_as(terminal),
                    crate::word_as(reference)
                )
            ))
            .u32()
        } else {
            0xc
        };
        e.set(me, HackingMenu::iWordLength, length);
        let length = e.get(me, HackingMenu::iWordLength);
        let length = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_f5a0,
            crate::extra_data::arrays::min_word(e, 0xcu32, crate::word_as(length))
        );
        e.set(me, HackingMenu::iWordLength, length);
        let class = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0076_6a40,
            crate::interface::fields::hackingmenu_return_constant(e)
        );
        let manager = e.global::<u32>(INTERFACE_MANAGER);
        let tutorial = e
            .call(
                SHOW_TUTORIAL,
                &args![manager.wrapping_add(0x4d4), 0x13u32, class, 0x200u32],
            )
            .bool();
        e.set(me, HackingMenu::bTutorial, tutorial);
        let count = word_count(e, me, reference);
        typed_call!(crate::interface::FAMILY, 0x0076_8070, crate::interface::menu_selection::terminal_prepare(e, Ptr::new(me_hacking(e)), count); inline);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(root), crate::word_as(0x1004u32), crate::word_as(PROMPT_TEXT), 1u8); words root, 0x1004u32, PROMPT_TEXT, 1u32);
        let entry = hacking_tile(e, me_hacking(e), 5);
        let visible = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0e90,
            crate::dispatch::tile::get_value_q(
                e,
                crate::word_as(entry),
                crate::word_as(TRAIT_VISIBLE)
            )
        )
        .addr();
        let entry = hacking_tile(e, me_hacking(e), 5);
        let string = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0f30,
            crate::dispatch::tile::get_value(
                e,
                crate::word_as(entry),
                crate::word_as(TRAIT_STRING)
            )
        )
        .addr();
        let text = me_hacking(e).wrapping_add(ENTRY_TEXT);
        engine_core::typed_call!(
            super::FAMILY,
            0x006f_fe80,
            super::unplaced_a_012::animating_text_set_pair(e, Ptr::new(text), string, visible)
        );
        let setting = LINE_INTERVAL_SETTINGS[1];
        let word = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, crate::word_as(setting))
        );
        if e.mem.u32(word) != 0 {
            let word = engine_core::typed_call!(
                crate::multibound::FAMILY,
                0x0043_d4d0,
                crate::multibound::getters::setting_value(e, crate::word_as(setting))
            );
            let value = e.mem.u32(word);
            let ratio = x87_store32(x87_div(e.mem.f64(INTERVAL_SCALE), f64::from(value)));
            let rounded = e
                .call(ROUND_TO_MULTIPLE, &args![ratio, 1.0f32.to_bits()])
                .f64();
            let interval = super::bits(super::low_dword_signed(engine_core::x87::fistp_chop64(
                rounded,
            )));
            let text = me_hacking(e).wrapping_add(ENTRY_TEXT);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0076_6a10,
                crate::interface::lifecycle::animating_text_update_max_of_two(
                    e,
                    crate::word_as(Ptr::<()>::new(text)),
                    crate::word_as(interval)
                )
            );
        }
        for (i, (setting, step, kind)) in INTRO_LINES.into_iter().enumerate() {
            let block = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, 0x34u32)
            )
            .addr();
            let line = if block != 0 {
                let me = Ptr::<HackingMenu>::new(me_hacking(e));
                let y = e
                    .get(me, HackingMenu::iYInterval)
                    .wrapping_mul(step)
                    .wrapping_add(e.get(me, HackingMenu::iYStart));
                let intro = hacking_tile(e, me_hacking(e), 0);
                let text = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x004c_69f0,
                    crate::dispatch::forward::inventorychanges_forward_string_object_to_chars(
                        e,
                        crate::word_as(setting)
                    )
                );
                typed_call!(crate::interface::FAMILY, 0x0076_b300, crate::interface::menu_selection::construct_terminal_io(e,
                    Ptr::new(block),
                    text,
                    intro,
                    PROMPT_TEMPLATE,
                    y,
                    kind); inline)
                .addr()
            } else {
                0
            };
            let slot = me_hacking(e).wrapping_add(IO_LINES + 4 * super::word(i));
            e.mem.set_u32(slot, line);
        }
    }
    let sound = me_hacking(e).wrapping_add(SOUNDS);
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8830,
        crate::bs_audio::handle::play(e, crate::word_as(sound), crate::word_as(0u32))
    );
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
    root
}

fn for_each(e: &mut Engine, list: u32, callback: u32) {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0073_14c0,
        crate::interface::barter_menu::fn_007314c0(
            e,
            crate::word_as(list),
            crate::word_as(callback),
            crate::word_as(0u32),
            crate::word_as(0x7fff_ffffu32)
        )
    );
}

fn format_key_text(e: &mut Engine, text: Ptr, format: u32, argument: u32) {
    engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![text, format, argument]); words text, format, argument);
}

fn gamepad_arrow(e: &mut Engine, base: u32, id: u32) -> bool {
    if e.mem.u32(base + CURRENT_PAGE) != 0 {
        return false;
    }
    if e.vcall(base + SKILLS_LIST, 4, &args![]).u32() == 0 {
        return false;
    }
    let item = e.vcall(base + SKILLS_LIST, 4, &args![]).u32();
    let arrow = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3eb0,
        crate::dispatch::tile_graph::get_child_by_id(e, crate::word_as(item), crate::word_as(id))
    )
    .addr();
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(arrow), crate::word_as(0xfa3u32))
    ) {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_b110,
            crate::dispatch::tile_graph::play_tile_sound(
                e,
                crate::word_as(arrow),
                crate::word_as(0xfcbu32)
            )
        );
        e.vcall(base, 0xc, &args![id, arrow]);
    }
    true
}

fn hacking_tile(e: &Engine, menu: u32, index: u32) -> u32 {
    let table = menu.wrapping_add(TILES);
    e.mem.u32(table.wrapping_add(4 * index))
}

fn highlight_outside(e: &mut Engine, container: Ptr, highlighted: Ptr) -> (bool, bool) {
    let y = tile_value(e, highlighted, START_TRAIT_Y);
    let above = f64::from(y) < 0.0;
    let y = tile_value(e, highlighted, START_TRAIT_Y);
    let height = tile_value(e, highlighted, TRAIT_HEIGHT);
    let bottom = f64::from(height) + f64::from(y);
    let container_height = tile_value(e, container, TRAIT_HEIGHT);
    (above, f64::from(container_height) < bottom)
}

fn highlight_search(e: &mut Engine, this: Ptr<ListBox>, step: i32) -> u32 {
    let last = i32::from(e.get(this, ListBox::usNextIndex)) - 1;
    let highlighted = e.get(this, ListBox::pHighlightedItem);
    let mut index = if !highlighted.is_null() {
        let current = get_float(e, highlighted.addr(), 0xfac);
        let current = advancement_ftol(e, current);
        let index = current.wrapping_add(step);
        if index < 0 {
            0
        } else if index > last {
            last
        } else {
            index
        }
    } else if step > 0 {
        0
    } else {
        last
    };
    let mut found = 0u32;
    loop {
        let mut node = first_node(this);
        while found == 0 && node != 0 && dialog_node_item(e, node) != 0 {
            let item = dialog_node_item(e, node);
            let tile = e.mem.u32(item);
            let value = get_float(e, tile, 0xfac);
            if f64::from(index) == value {
                let item = dialog_node_item(e, node);
                found = e.mem.u32(item);
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        if found == 0 || tile_enabled(e, found) {
            return found;
        }
        found = 0;
        if step > 0 {
            index = index.wrapping_add(1);
            if index > last {
                index = last - 1;
                loop {
                    if found != 0 && tile_enabled(e, found) {
                        return found;
                    }
                    if index < 0 {
                        return found;
                    }
                    found = e.vcall(this.addr(), 0x14, &args![index as u32, 0u32]).u32();
                    index = index.wrapping_sub(1);
                }
            }
        }
        if step < 0 {
            index = index.wrapping_sub(1);
            if index < 0 {
                index = 1;
                loop {
                    if found != 0 && tile_enabled(e, found) {
                        return found;
                    }
                    if index > last {
                        return found;
                    }
                    found = e.vcall(this.addr(), 0x14, &args![index as u32, 0u32]).u32();
                    index = index.wrapping_add(1);
                }
            }
        }
    }
}

fn last_step(e: &Engine, option: Ptr) -> f64 {
    f64::from(e.mem.u32(option.addr() + 0x20).wrapping_sub(1))
}

fn less_or_unordered(a: f64, b: f64) -> bool {
    matches!(a.partial_cmp(&b), Some(std::cmp::Ordering::Less) | None)
}

fn level_up_me(e: &Engine) -> u32 {
    e.mem.u32(LEVEL_UP_MENU_ME)
}

fn level_up_menu_create_body(e: &mut Engine, tile: u32) {
    let first: f64 = e.global(STACKING_TYPE_ONE);
    let second: f64 = e.global(STACKING_TYPE_TWO);
    let deep = get_float(e, tile, 0xfa7) == first || get_float(e, tile, 0xfa7) == second;
    if deep {
        let depth = f64::from(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1530,
            crate::dispatch::tile_graph::get_maximum_depth(e)
        ));
        set_float(e, tile, 0xfad, x87_store32(depth));
    }
    let class = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_5180,
        crate::interface::fields::levelupmenu_return_constant(e)
    );
    let interface = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    engine_core::typed_call!(crate::interface::FAMILY, 0x00718630, crate::interface::menu_navigation::tutorial_manager_show_message(e, crate::word_as(interface.wrapping_add(0x4d4)), crate::word_as(0x10u32), crate::word_as(class), crate::word_as(0x200u32)); registers interface.wrapping_add(0x4d4), 0x10u32, class, 0x200u32);
    e.with_stack(0x40, |e, buffer| {
        let level = player_level(e) as u32;
        let format = setting_string(e, LEVEL_FORMAT_SETTING);
        e.call(PRINT_FORMATTED, &args![buffer, 0x40u32, format, level]);
        let me = level_up_me(e);
        let title = menu_tile(e, me, 0);
        set_string(e, title, 0xfc4, buffer.addr());
    });
    let text = setting_string(e, LEVEL_UP_TITLE_SETTING);
    let me = level_up_me(e);
    let target = menu_tile(e, me, 6);
    set_string(e, target, 0xfc4, text);
    let text = setting_string(e, LEVEL_UP_CONTINUE_SETTING);
    let title = advancement_text_to_trait(e, TITLE_0_TEXT);
    let me = level_up_me(e);
    let target = menu_tile(e, me, 7);
    set_string(e, target, title, text);
    let text = setting_string(e, LEVEL_UP_SECOND_PAGE_TITLE_SETTING);
    let title = advancement_text_to_trait(e, TITLE_1_TEXT);
    let me = level_up_me(e);
    let target = menu_tile(e, me, 7);
    set_string(e, target, title, text);
    let page = advancement_text_to_trait(e, CURRENT_PAGE_TEXT);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1290,
        crate::dispatch::tile::poke(
            e,
            crate::word_as(tile),
            crate::word_as(page),
            crate::word_as(1.0f32.to_bits())
        )
    );
    let text = setting_string(e, SETTING_LABEL_D);
    let me = level_up_me(e);
    let target = menu_tile(e, me, 8);
    set_string(e, target, 0xfc4, text);
    let player = level_up_player(e);
    let owner = if player == 0 {
        0
    } else {
        player.wrapping_add(0xa4)
    };
    let points = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_8bc0,
        crate::forms::operations::gameplayformulas_query_combine_first(e, crate::word_as(owner))
    );
    let points = e.with_stack(4, |e, value| {
        e.mem.set_u32(value.addr(), x87_store32(f64::from(points)));
        let player = level_up_player(e);
        engine_core::typed_call!(crate::forms::FAMILY, 0x005e_58f0, crate::forms::bgs_entry_point::handle_entry_point_words(e,&args![10u32, player, value]); words 10u32, player, value);
        let me = level_up_me(e);
        e.mem.set_u32(me + CURR_POINTS, 0);
        let loaded = x87_m32(e.mem.u32(value.addr()));
        advancement_ftol(e, loaded)
    });
    let me = level_up_me(e);
    e.mem.set_u32(me + MAX_POINTS, points as u32);
    let level = player_level(e);
    let every = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(PERK_EVERY_LEVELS_SETTING))
    );
    let every = e.mem.i32(every);
    if level % every == 0 {
        collect_available_perks(e);
    }
    let me = level_up_me(e);
    e.mem.set_u32(me + CURR_POINTS + 4, 0);
    let me = level_up_me(e);
    e.mem.set_u32(me + MAX_POINTS + 4, 1);
    let me = level_up_me(e);
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(me + AVAILABLE_PERKS))
    ))
    .u32()
        == 0
    {
        let end = advancement_text_to_trait(e, END_PAGE_TEXT);
        let me = level_up_me(e);
        let root = menu_root(e, me);
        set_int(e, root, end, 0);
    }
    let me = level_up_me(e);
    typed_call!(crate::interface::FAMILY, 0x0078_5540, crate::interface::menu_selection::advancement_init_lists(e, Ptr::new(me)); inline);
    let me = level_up_me(e);
    typed_call!(crate::interface::FAMILY, 0x0078_5830, crate::interface::menu_selection::advancement_set_current_page(e, Ptr::new(me), 0); inline);
}

fn level_up_player(e: &Engine) -> u32 {
    e.mem.u32(LEVEL_UP_PLAYER)
}

fn log_line(e: &mut Engine, string: u32, text: u32) {
    engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![string, LOG_FORMAT, PROMPT_TEXT, text]); words string, LOG_FORMAT, PROMPT_TEXT, text);
}

fn log_setting(e: &mut Engine, string: u32, setting: u32) {
    let text = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(setting))
    );
    log_line(e, string, text);
}

fn make_password_file_body(e: &mut Engine, this: Ptr<HackingMenu>, text: Ptr) {
    let base = this.addr();
    let guesses_text = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(GUESSES_SETTING))
    );
    let guesses = e.get(this, HackingMenu::iNumGuesses);
    engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![text, GUESSES_FORMAT, guesses, guesses_text]); words text, GUESSES_FORMAT, guesses, guesses_text);
    let header = hacking_tile(e, base, 1);
    let y = e.get(this, HackingMenu::iYStart);
    let line = new_terminal_line(
        e,
        |e| {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x004c_69f0,
                crate::dispatch::forward::inventorychanges_forward_string_object_to_chars(
                    e,
                    crate::word_as(HEADER_SETTING_ONE)
                )
            )
        },
        header,
        PROMPT_TEMPLATE,
        y,
        0,
    );
    e.mem.set_u32(base + IO_LINES, line);
    let header = hacking_tile(e, base, 1);
    let y = e
        .get(this, HackingMenu::iYStart)
        .wrapping_add(e.get(this, HackingMenu::iYInterval));
    let line = new_terminal_line(
        e,
        |e| {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x004c_69f0,
                crate::dispatch::forward::inventorychanges_forward_string_object_to_chars(
                    e,
                    crate::word_as(HEADER_SETTING_TWO)
                )
            )
        },
        header,
        PROMPT_TEMPLATE,
        y,
        0,
    );
    e.mem.set_u32(base + IO_LINES + 4, line);
    let header = hacking_tile(e, base, 1);
    let y = e
        .get(this, HackingMenu::iYInterval)
        .wrapping_mul(3)
        .wrapping_add(e.get(this, HackingMenu::iYStart));
    let line = new_terminal_line(
        e,
        |e| typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text)),
        header,
        PROMPT_TEMPLATE,
        y,
        0,
    );
    e.mem.set_u32(base + IO_LINES + 8, line);

    let third = e.mem.u32(base + IO_LINES + 8);
    let tile = e.mem.u32(third.wrapping_add(0x2c));
    let left = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(TRAIT_X)); registers tile, TRAIT_X).f64();
    let length = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_48e0,
        crate::magic::methods::effectitem_query_offset(e, crate::word_as(text))
    );
    let x = x87_store32(x87_add(f64::from(length.wrapping_mul(0x11)), left));
    let header = hacking_tile(e, base, 1);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(header), crate::word_as(0x1005u32), crate::word_as(x), 1u8); words header, 0x1005u32, x, 1u32);
    let third = e.mem.u32(base + IO_LINES + 8);
    let tile = e.mem.u32(third.wrapping_add(0x2c));
    let top = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(TRAIT_Y)); registers tile, TRAIT_Y).f64();
    let header = hacking_tile(e, base, 1);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(header), crate::word_as(0x1006u32), crate::word_as(x87_store32(top)), 1u8); words header, 0x1006u32, x87_store32(top), 1u32);
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x34u32)
    )
    .addr();
    let entry = if block != 0 {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0076_94f0,
            crate::interface::lifecycle::animating_text_terminal_io(
                e,
                crate::word_as(Ptr::<()>::new(block))
            )
        )
        .addr()
    } else {
        0
    };
    e.mem.set_u32(base + IO_LINES + 0xc, entry);
    let header = hacking_tile(e, base, 1);
    let value = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_0f30,
        crate::dispatch::tile::get_value(e, crate::word_as(header), crate::word_as(0x1004u32))
    )
    .addr();
    let entry = e.mem.u32(base + IO_LINES + 0xc);
    engine_core::typed_call!(
        super::FAMILY,
        0x006f_fe80,
        super::unplaced_a_012::animating_text_set_pair(e, Ptr::new(entry), 0u32, value)
    );
    let mut line_index = 4u32;
    let mut g = 0u32;
    while g < e.get(this, HackingMenu::iTotGuesses) {
        {
            let parameters = args![this];
            e.inline_helper().call(0x0076_ad50, &parameters);
        };
        g += 1;
    }
    let garbage_count = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_a670,
        crate::forms::debug_string::text_length(e, crate::word_as(GARBAGE_CHARACTERS))
    );
    if e.get(this, HackingMenu::iWordsHave) == 0 {
        return;
    }
    let positions = e.get(this, HackingMenu::iBufferPos);
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(positions))
    );
    let (bytes, overflow) = e.get(this, HackingMenu::iWordsHave).overflowing_mul(4);
    let bytes = if overflow { u32::MAX } else { bytes };
    let positions = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(bytes))
    )
    .addr();
    e.set(this, HackingMenu::iBufferPos, positions);
    e.with_stack(FILE_CHARACTERS + 1, |e, buffer| {
        place_words(e, this, buffer.addr(), garbage_count);
        write_file_lines(e, this, text, buffer.addr(), &mut line_index);
    });
    let intro = hacking_tile(e, base, 0);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(intro),
            crate::word_as(TRAIT_VISIBLE),
            crate::word_as(0u32)
        )
    );
    e.set(this, HackingMenu::eStage, 1);
}

fn me_hacking(e: &Engine) -> u32 {
    e.global::<u32>(HACKING_MENU)
}

fn menu_exists_with_flag(e: &mut Engine, bits: u32) -> bool {
    let menu = start_menu_global(e);
    !menu.is_null() && menu_flag(e, menu, bits)
}

fn menu_tile(e: &Engine, menu: u32, index: u32) -> u32 {
    e.mem.u32(menu + MENU_TILES + 4 * index)
}

fn move_cursor_x(e: &mut Engine, this: Ptr<HackingMenu>, step: i32) {
    let x = e.get(this, HackingMenu::iCursorX);
    e.set(this, HackingMenu::iCursorX, x.wrapping_add(step));
}

fn new_grid_rows(e: &mut Engine, count: u32) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(row_array_size(count)))
    )
    .addr();
    if block == 0 {
        return 0;
    }
    e.mem.set_u32(block, count);
    e.call(
        VECTOR_CONSTRUCTOR_ITERATOR,
        &args![
            block + 4,
            8u32,
            count,
            GRID_ROW_CONSTRUCTOR,
            GRID_ROW_DESTRUCTOR
        ],
    );
    block + 4
}

fn new_terminal_line(
    e: &mut Engine,
    text: impl FnOnce(&mut Engine) -> u32,
    parent: u32,
    template: u32,
    y: i32,
    kind: u8,
) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x34u32)
    )
    .addr();
    if block == 0 {
        return 0;
    }
    let text = text(e);
    typed_call!(crate::interface::FAMILY, 0x0076_b300, crate::interface::menu_selection::construct_terminal_io(e, Ptr::new(block), text, parent, template, y, kind); inline).addr()
}

fn node_item(e: &mut Engine, node: u32) -> Ptr {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node))
        .into_ret()
        .ptr()
}

fn option_at(e: &mut Engine, index: u32) -> u32 {
    option_in(e, OPTIONS_ARRAY, index)
}

pub(crate) fn option_in(e: &mut Engine, array: u32, index: u32) -> u32 {
    let slot = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, array, index)
    );
    e.mem.u32(slot)
}

fn over_tile_chop(e: &mut Engine, this: Ptr<HackingMenu>, trait_id: u32) -> u32 {
    let over = e.get(this, HackingMenu::pOverTile);
    let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(over), crate::word_as(trait_id)); registers over, trait_id).f64();
    super::bits(super::low_dword_signed(engine_core::x87::fistp_chop64(
        value,
    )))
}

fn over_tile_int(e: &mut Engine, this: Ptr<HackingMenu>, trait_id: u32) -> i32 {
    let over = e.get(this, HackingMenu::pOverTile);
    let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(over), crate::word_as(trait_id)); registers over, trait_id).f64();
    ftol(e, value)
}

fn over_tile_letter(e: &mut Engine, this: Ptr<HackingMenu>) -> bool {
    let over = e.get(this, HackingMenu::pOverTile);
    let text = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11f0,
        crate::dispatch::tile::get_string(e, crate::word_as(over), crate::word_as(TRAIT_STRING))
    )
    .addr();
    let hit = typed_call!(crate::interface::FAMILY, 0x0076_9700, crate::interface::menu_selection::terminal_get_char_hit(e, this); inline);
    let character = e.mem.i8(text.wrapping_add(hit as u32));
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_86e1,
        crate::crt::misc5::isalpha(e, crate::word_as(i32::from(character)))
    ))
    .i32()
        != 0
}

fn over_tile_on_letter(e: &mut Engine, this: Ptr<HackingMenu>) -> bool {
    let over = e.get(this, HackingMenu::pOverTile);
    if over == 0 {
        return false;
    }
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11f0,
        crate::dispatch::tile::get_string(e, crate::word_as(over), crate::word_as(TRAIT_STRING))
    )
    .addr()
        == 0
    {
        return false;
    }
    over_tile_letter(e, this)
}

fn page_slot(e: &Engine, this: u32, table: u32) -> u32 {
    let page = e.mem.u32(this + CURRENT_PAGE);
    this.wrapping_add(table).wrapping_add(page.wrapping_mul(4))
}

fn perk_effect(e: &mut Engine, index: u32) -> u32 {
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3160,
        crate::pathing::search::entry_14(
            e,
            crate::word_as(PERK_EFFECT_LIST),
            crate::word_as(index)
        )
    )
}

fn perk_effect_element(e: &mut Engine, tile: u32, node: u32, data: u32, previous_effects: u32) {
    let mut other = if previous_effects != 0 {
        previous_effects + 0x28
    } else {
        0
    };
    while other != 0 && dialog_node_item(e, other) != 0 {
        let effect = dialog_node_item(e, other);
        let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_3ea0,
            crate::magic::operations::effectitem_query_i_actor_value(e, crate::word_as(effect))
        ))
        .u32();
        if value == e.mem.u32(data + 0x10) {
            let effect = dialog_node_item(e, other);
            let magnitude = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_4390,
                crate::magic::operations::effect_item_get_magnitude(e, crate::word_as(effect))
            ))
            .u32();
            let left = e.mem.u32(data).wrapping_sub(magnitude);
            e.mem.set_u32(data, left);
        }
        other = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, other));
    }
    let selected = e.mem.u32(UT_SELECTED);
    if !engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(selected))
    ) {
        let negated = e.mem.i32(data).wrapping_mul(-1);
        e.mem.set_u32(data, negated as u32);
    }
    let value = e.mem.i32(data + 0x10);
    let effect = dialog_node_item(e, node);
    let setting = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(effect))
    );
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_69e0,
        crate::interface::components::levelupmenu_query_flag_test(
            e,
            crate::word_as(Ptr::<()>::new(setting)),
            crate::word_as(value)
        )
    ) != 0
    {
        let negated = e.mem.i32(data).wrapping_mul(-1);
        e.mem.set_u32(data, negated as u32);
    }
    {
        let parameters = args![Ptr::<()>::new(PERK_EFFECT_LIST), data];
        e.inline_helper().call(0x0078_7950, &parameters).u32()
    };
}

fn perk_level(e: &mut Engine, perk: u32) -> i32 {
    i32::from(crate::word_as::<i8>(engine_core::typed_call!(crate::pathing::FAMILY, 0x006a_abf0, crate::pathing::los::flag_byte(e, crate::word_as(perk)); registers perk).u32()))
}

fn perk_qualifies(e: &mut Engine, perk: u32) -> bool {
    let rank = perk_rank(e, perk);
    let ranks = engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_4ee0, crate::scripts::fields::tesscriptfunctions_read_u8_at_3a(e, crate::word_as(perk)); registers perk).u32() & 0xff;
    if rank >= ranks {
        return false;
    }
    if (engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007a_9280,
        crate::interface::records::get_message_menu_entry_b_is_modal(e, crate::word_as(perk))
    ) != 0)
    {
        return false;
    }
    let player = level_up_player(e);
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_ba00,
        crate::forms::entry_conditions::bgs_perk_is_perk_attainable(
            e,
            crate::word_as(perk),
            crate::word_as(player)
        )
    ))
    .bool()
    {
        return false;
    }
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_b5e0,
        crate::forms::perk::player_sex_matches(e, crate::word_as(perk))
    ))
    .bool()
    {
        return false;
    }
    let flag = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(BYTE_FLAG_HOLDER))
    );
    if e.mem.u8(flag) == 0 {
        return true;
    }
    let player = level_up_player(e);
    if !{
        let parameters = args![Ptr::<()>::new(perk), player];
        e.inline_helper().call(0x0078_5150, &parameters).bool()
    } {
        return false;
    }
    let needed = perk_level(e, perk);
    needed <= player_level(e)
}

fn perk_rank(e: &mut Engine, perk: u32) -> u32 {
    let player = level_up_player(e);
    e.vcall(player, 0x4a0, &args![perk, 0u32]).u32() & 0xff
}

fn perk_update_entry(e: &mut Engine, tile: u32, index: u32) {
    let base_trait = e.mem.u32(UT_BASE_VALUE);
    let base_value = get_float(e, tile, base_trait);
    let extra_trait = e.mem.u32(UT_EXTRA_VALUE);
    let extra = get_float(e, tile, extra_trait);
    let partial = x87_add(extra, base_value);
    let added_trait = e.mem.u32(UT_ADDED_VALUE);
    let added = get_float(e, tile, added_trait);
    let total = advancement_ftol(e, x87_add(added, partial));
    let overflow = advancement_text_to_trait(e, OVERFLOW_VALUE_TEXT);
    let pending = get_float(e, tile, overflow);
    let zero: f64 = e.global(ADVANCEMENT_ZERO_DOUBLE);
    if pending != zero {
        let entry = perk_effect(e, index);
        let pending = get_float(e, tile, overflow);
        let pending = advancement_ftol(e, pending);
        let magnitude = pending.wrapping_add(e.mem.i32(entry));
        e.mem.set_u32(entry, super::bits(magnitude));
        set_float(e, tile, overflow, 0.0f32.to_bits());
    }
    let entry = perk_effect(e, index);
    let sum = f64::from(total.wrapping_add(e.mem.i32(entry)));
    let max_trait = advancement_text_to_trait(e, MAX_VALUE_TEXT);
    let max = get_float(e, tile, max_trait);
    if max < sum {
        let entry = perk_effect(e, index);
        let sum = f64::from(total.wrapping_add(e.mem.i32(entry)));
        let max_trait = advancement_text_to_trait(e, MAX_VALUE_TEXT);
        let max = get_float(e, tile, max_trait);
        let cut = advancement_ftol(e, x87_sub(sum, max));
        let overflow = advancement_text_to_trait(e, OVERFLOW_VALUE_TEXT);
        set_int(e, tile, overflow, super::bits(cut));
        let entry = perk_effect(e, index);
        let magnitude = e.mem.i32(entry).wrapping_sub(cut);
        e.mem.set_u32(entry, super::bits(magnitude));
    } else {
        let entry = perk_effect(e, index);
        let sum = f64::from(total.wrapping_add(e.mem.i32(entry)));
        let min_trait = advancement_text_to_trait(e, MIN_VALUE_TEXT);
        let min = get_float(e, tile, min_trait);
        if above(min, sum) {
            let entry = perk_effect(e, index);
            let sum = f64::from(total.wrapping_add(e.mem.i32(entry)));
            let min_trait = advancement_text_to_trait(e, MIN_VALUE_TEXT);
            let min = get_float(e, tile, min_trait);
            let cut = advancement_ftol(e, x87_sub(sum, min));
            let overflow = advancement_text_to_trait(e, OVERFLOW_VALUE_TEXT);
            set_int(e, tile, overflow, super::bits(cut));
            let entry = perk_effect(e, index);
            let magnitude = e.mem.i32(entry).wrapping_sub(cut);
            e.mem.set_u32(entry, super::bits(magnitude));
        }
    }
    let extra_trait = e.mem.u32(UT_EXTRA_VALUE);
    let extra = get_float(e, tile, extra_trait);
    let entry = perk_effect(e, index);
    let magnitude = f64::from(e.mem.i32(entry));
    let extra = x87_store32(x87_add(magnitude, extra));
    let extra_trait = e.mem.u32(UT_EXTRA_VALUE);
    set_float(e, tile, extra_trait, extra);
}

fn place_words(e: &mut Engine, this: Ptr<HackingMenu>, buffer: u32, garbage_count: u32) {
    let base = this.addr();
    let mut restarts = 0u32;
    loop {
        for i in 0..FILE_CHARACTERS {
            let pick = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005a_00a0,
                crate::scripts::conditions::fn_005a00a0(e, crate::word_as(garbage_count))
            );
            let character = e.mem.u8(GARBAGE_CHARACTERS.wrapping_add(pick));
            e.mem.set_u8(buffer + i, character);
        }
        e.mem.set_u8(buffer + FILE_CHARACTERS, 0);
        let mut node = base + WORD_LIST;
        let mut placed = 0u32;
        let mut failures = 0u32;
        while node != 0 && failures < 0x64 {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if e.mem.u32(item) == 0 {
                break;
            }
            let length = e.get(this, HackingMenu::iWordLength);
            let start = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005a_00a0,
                crate::scripts::conditions::fn_005a00a0(
                    e,
                    crate::word_as((0x199u32).wrapping_sub(length).wrapping_sub(2))
                )
            );
            let mut free = true;
            let mut d = -2i32;
            while free && d < (e.get(this, HackingMenu::iWordLength) as i32).wrapping_add(2) {
                let index = (start as i32).wrapping_add(d);
                free = if index < 0 {
                    true
                } else {
                    let character = e.mem.i8(buffer.wrapping_add(index as u32));
                    !(0x41..=0x5a).contains(&character)
                };
                d += 1;
            }
            if free {
                let length = e.get(this, HackingMenu::iWordLength);
                let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let word = e.mem.u32(item);
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1460,
                    crate::crt::mem::memcpy_wrapper(
                        e,
                        crate::word_as(buffer.wrapping_add(start)),
                        crate::word_as(word),
                        crate::word_as(length)
                    )
                );
                let positions = e.get(this, HackingMenu::iBufferPos);
                e.mem.set_u32(positions.wrapping_add(4 * placed), start);
                placed += 1;
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                failures = 0;
            } else {
                failures += 1;
            }
        }
        if failures == 0 {
            return;
        }
        restarts += 1;
        if restarts <= 4 {
            continue;
        }
        e.call(PRINT_MESSAGE, &args![WORDS_DO_NOT_FIT_MESSAGE]);
        loop {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if e.mem.u32(item) == 0 {
                break;
            }
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if e.get(this, HackingMenu::pPassword) == e.mem.u32(item) {
                let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let word = e.mem.u32(item);
                e.set(this, HackingMenu::pPassword, word);
            }
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let word = e.mem.u32(item);
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(word))
            );
            engine_core::typed_call!(
                crate::sky::FAMILY,
                0x0063_f7b0,
                crate::sky::runs::pop_first_node(e, crate::word_as(node))
            );
            let have = e.get(this, HackingMenu::iWordsHave);
            e.set(this, HackingMenu::iWordsHave, have.wrapping_sub(1));
            let positions = e.get(this, HackingMenu::iBufferPos);
            e.mem
                .set_u32(positions.wrapping_add(4 * placed), FILE_CHARACTERS);
            placed += 1;
        }
        let mut other = base + WORD_LIST;
        while other != 0 {
            if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, other)) == node {
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x006e_cd40,
                    crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                        e,
                        crate::word_as(other),
                        0u32
                    )
                );
            }
            other = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, other));
        }
    }
}

fn player_actor_value(e: &mut Engine, index: u32) -> u32 {
    let player = level_up_player(e);
    e.vcall(player.wrapping_add(0xa4), 0x1c, &args![index])
        .u32()
}

fn player_level(e: &mut Engine) -> i32 {
    let player = level_up_player(e);
    i32::from(crate::word_as::<u16>(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0087_f9f0,
        crate::ai::actor_core_values::base_calculated_level(e, crate::word_as(player))
    )))
}

fn prepare_words(e: &mut Engine, this: Ptr<HackingMenu>, count: u32, path: Ptr, candidates: Ptr) {
    let base = this.addr();
    let words = base + WORD_LIST;
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_7fe0,
        crate::game_update::readers::ticks(e)
    );
    let mut attempts = 0u32;

    let mut limit = count.wrapping_sub(2) / e.get(this, HackingMenu::iWordLength) + 1;
    let mut rounds = 0u32;
    if e.get(this, HackingMenu::iWordLength) == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0043_8390,
        crate::extra_data::object_templates::fn_00438390(
            e,
            crate::word_as(path),
            crate::word_as(WORD_FILE)
        )
    );
    let name = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, path));
    let file = e
        .call(
            FILE_FINDER_GET_FILE,
            &args![name, 0u32, 0x4000u32, 0x100u32],
        )
        .u32();
    if file == 0 || !e.vcall(file, 0x20, &args![0u32, 0u32]).bool() {
        let name = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, path));
        e.call(PRINT_MESSAGE, &args![0x12u32, WORD_FILE_MESSAGE, name]);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0076_6aa0,
            crate::interface::operations::hacking_menu_close(e)
        );
        return;
    }
    e.with_stack(0x20, |e, line| loop {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(e, crate::word_as(line), crate::word_as(0u32), 0x20u32)
        );
        if e.vcall(file, 0x34, &args![line, 0x20u32, 0x20u32]).u32() == 0 {
            break;
        }
        if e.mem.i8(line.addr()) == 0 {
            continue;
        }
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0044_a670,
            crate::forms::debug_string::text_length(e, crate::word_as(line))
        ) == e.get(this, HackingMenu::iWordLength)
        {
            {
                let parameters = args![candidates, line.addr()];
                e.inline_helper().call(0x0076_b240, &parameters);
            };
        }
    });
    delete_object(e, file);
    for _ in 0..3 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0076_87b0,
            crate::dispatch::forward::hackingmenu_forward(e, crate::word_as(candidates))
        );
    }
    loop {
        let deadline = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_7fe0,
            crate::game_update::readers::ticks(e)
        )
        .wrapping_add(0x64);
        while engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_7fe0,
            crate::game_update::readers::ticks(e)
        ) < deadline
        {
            attempts = attempts.wrapping_add(1);
            if attempts == 0 {
                break;
            }
            typed_call!(crate::interface::FAMILY, 0x0076_b2a0, crate::interface::menu_selection::destroy_word_list(e, Ptr::new(words)); inline);
            e.set(this, HackingMenu::iWordsHave, 0);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0076_87b0,
                crate::dispatch::forward::hackingmenu_forward(e, crate::word_as(candidates))
            );
            let mut node = candidates.addr();
            while e.get(this, HackingMenu::iWordsHave) < count && node != 0 {
                let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let word = e.mem.u32(item);
                if word == 0 {
                    break;
                }
                let accepted = e.with_stack(8, |e, shared| {
                    let mut accepted = true;
                    engine_core::typed_call!(
                        crate::crt::FAMILY,
                        0x0040_3d30,
                        crate::crt::mem::memset_wrapper(
                            e,
                            crate::word_as(shared),
                            crate::word_as(0u32),
                            8u32
                        )
                    );
                    let mut other = words;
                    while accepted && other != 0 {
                        let item =
                            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, other));
                        let taken = e.mem.u32(item);
                        if taken == 0 {
                            break;
                        }
                        let common = {
                            let parameters = args![Ptr::<()>::new(base), word, taken];
                            e.inline_helper().call(0x0076_8a10, &parameters).u32()
                        };
                        if common == e.get(this, HackingMenu::iWordLength) {
                            accepted = false;
                        } else if e.get(this, HackingMenu::iWordsHave) < count.wrapping_sub(1) {
                            accepted = common > 0
                                || engine_core::typed_call!(
                                    crate::scripts::FAMILY,
                                    0x005a_00a0,
                                    crate::scripts::conditions::fn_005a00a0(e, 0xau32)
                                ) < rounds;
                        } else if common < 8 {
                            let slot = shared.addr() + common;
                            let seen = e.mem.u8(slot).wrapping_add(1);
                            e.mem.set_u8(slot, seen);
                            accepted = u32::from(e.mem.u8(slot)) <= limit;
                        } else {
                            accepted = true;
                        }
                        other = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, other));
                    }
                    accepted
                });
                if accepted {
                    {
                        let parameters = args![Ptr::<()>::new(words), word];
                        e.inline_helper().call(0x0076_b240, &parameters);
                    };
                    let have = e.get(this, HackingMenu::iWordsHave);
                    e.set(this, HackingMenu::iWordsHave, have.wrapping_add(1));
                }
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
            if e.get(this, HackingMenu::iWordsHave) == count {
                break;
            }
        }
        if e.get(this, HackingMenu::iWordsHave) == count {
            break;
        }
        rounds += 1;
        if rounds == 0xa {
            rounds = 0;
            limit = limit.wrapping_add(1);
            if limit > count >> 1 {
                break;
            }
        }
    }
    for _ in 0..4 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0076_87b0,
            crate::dispatch::forward::hackingmenu_forward(e, crate::word_as(Ptr::<()>::new(words)))
        );
    }
    let have = e.get(this, HackingMenu::iWordsHave);
    let pick = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005a_00a0,
        crate::scripts::conditions::fn_005a00a0(e, crate::word_as(have))
    );
    let mut node = words;
    for _ in 0..pick {
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    let password = e.mem.u32(item);
    e.set(this, HackingMenu::pPassword, password);
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words PASSWORD_MESSAGE, password);
    e.with_stack(8, |e, grid| {
        let have = e.get(this, HackingMenu::iWordsHave);
        typed_call!(crate::interface::FAMILY, 0x0076_8810, crate::interface::menu_selection::construct_grid(e, grid, have); inline);
        let mut row = 0u32;
        let mut first = words;
        while first != 0 {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, first));
            if e.mem.u32(item) == 0 {
                break;
            }
            let mut column = 0u32;
            let mut second = words;
            while second != 0 {
                let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, second));
                if e.mem.u32(item) == 0 {
                    break;
                }
                let shared = if first == second {
                    0xff
                } else {
                    let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, second));
                    let b = e.mem.u32(item);
                    let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, first));
                    let a = e.mem.u32(item);
                    {let parameters=args![Ptr::<()>::new(base), a, b]; e.inline_helper().call(0x0076_8a10,&parameters).u32()}
                };
                let rows = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, grid));
                let data = typed_call!(
                    leaf::FAMILY,
                    0x0055_9450,
                    leaf::word_at_0(e, rows.wrapping_add(8 * row))
                );
                e.mem.set_u8(data.wrapping_add(column), crate::word_as(shared));
                column += 1;
                second = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, second));
            }
            row += 1;
            first = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, first));
        }
        let guesses = typed_call!(crate::interface::FAMILY, 0x0076_9520, crate::interface::menu_selection::measure_grid(e, this, grid); inline);
        e.set(this, HackingMenu::iNumGuesses, guesses);
        let guesses = engine_core::typed_call!(crate::magic::FAMILY, 0x0040_3940, crate::magic::methods::object_get(e, 4u32, crate::word_as(guesses)));
        e.set(this, HackingMenu::iNumGuesses, guesses);
        e.set(this, HackingMenu::iTotGuesses, guesses);
        engine_core::typed_call!(crate::interface::FAMILY, 0x0076_87d0, crate::interface::methods::hacking_menu_grid_grid(e, crate::word_as(grid)));
    });
}

fn push_array(e: &mut Engine, array: u32, item: u32) {
    e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), item);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x007c_b2e0,
            crate::ai::components::hitdata_update_array_reserve_slot(
                e,
                crate::word_as(array),
                crate::word_as(cell)
            )
        );
    });
}

fn range_value(min: f32, max: f32, ratio: f32) -> f32 {
    super::narrow(
        ((x87_step(f64::from(max)) - f64::from(min)) * f64::from(ratio) + f64::from(min)).value(),
    )
}

fn row_array_size(count: u32) -> u32 {
    let (bytes, overflow) = count.overflowing_mul(8);
    let bytes = if overflow { u32::MAX } else { bytes };
    let (total, carry) = bytes.overflowing_add(4);
    if carry {
        u32::MAX
    } else {
        total
    }
}

fn save_entry_pair(e: &mut Engine, index: u32) -> (u32, u32) {
    let menu = start_menu_global(e);
    let item = e
        .vcall(menu.addr() + 0x174, 0x14, &args![index, 0u32])
        .u32();
    let menu = start_menu_global(e);
    let entry = e
        .call(
            SAVE_LOAD_LIST_DATA_AT,
            &args![menu.byte_add(0x174), index, 0u32],
        )
        .u32();
    (item, entry)
}

fn scroll_log_strings(
    e: &mut Engine,
    this: Ptr<HackingMenu>,
    strings: u32,
    slots: u32,
    count: u32,
) {
    e.with_stack(4 * slots, |e, pointers| {
        for i in 0..slots {
            let characters = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, strings + 8 * i)
            );
            e.mem.set_u32(pointers.addr() + 4 * i, characters);
        }
        typed_call!(crate::interface::FAMILY, 0x0076_7ef0, crate::interface::menu_selection::terminal_scroll_log(e, this, count, pointers); inline);
    });
}

fn scroll_step(e: &mut Engine, this: Ptr<ListBox>, negate: bool) -> i32 {
    let container = e.get(this, ListBox::pContainerRect);
    if container.is_null() {
        return 0;
    }
    let height = get_float(e, container.addr(), 0xfb0);
    let height = if negate { -height } else { height };
    let delta_trait = advancement_text_to_trait(e, SCROLL_DELTA_TEXT);
    let container = e.get(this, ListBox::pContainerRect);
    let delta = get_float(e, container.addr(), delta_trait);
    let quotient = x87_store32(x87_div(height, delta));
    let steps = e
        .call(ROUND_TO_MULTIPLE, &args![quotient, 1.0f32.to_bits()])
        .f64();
    advancement_ftol(e, steps)
}

fn selection_follows_the_gamepad(e: &mut Engine) -> bool {
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
}

fn show_current_points(e: &mut Engine, base: u32) {
    let points = e.mem.u32(page_slot(e, base, CURR_POINTS));
    let points_trait = e.mem.u32(UT_CURR_POINTS);
    let root = menu_root(e, base);
    set_int(e, root, points_trait, points);
}

fn slider_ratio(e: &Engine, option: Ptr) -> f32 {
    let value = f64::from(e.mem.u32(option.addr() + 0x14) as i32);
    super::narrow((x87_step(value) / last_step(e, option)).value())
}

fn slider_step_index(e: &mut Engine, scaled: f32) -> u32 {
    let stepped = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_d510,
        crate::forms::inventory_stacks::round_to_multiple(
            e,
            crate::word_as(scaled),
            crate::word_as(1.0f32)
        )
    ))
    .f64();
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, stepped)
    ))
    .u32()
}

fn start_menu_create_inner_body(
    e: &mut Engine,
    frame: u32,
    this: Ptr<StartMenu>,
    flag_a: u8,
    flag_b: u8,
) {
    let texture_owner = e.global::<u32>(TEXTURE_OWNER);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_68c0, crate::cell_refs::tes::tes_create_texture_image(e, crate::word_as(texture_owner), crate::word_as(TEXT_ALPHA_FRAME), crate::word_as(this.byte_add(0x1b8)), 0u8, 0u8); words texture_owner, TEXT_ALPHA_FRAME, this.byte_add(0x1b8), 0u32, 0u32);
    engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(this), 1u32, crate::word_as(u32::from(flag_a))); words this, 1u32, u32::from(flag_a));
    engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(this), 4u32, crate::word_as(u32::from(flag_b))); words this, 4u32, u32::from(flag_b));
    let mask: u32 = if e.global::<u8>(LOADING_BYTE) != 0 && flag_a == 0 {
        0x80000
    } else {
        0x10
    };
    engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(this), crate::word_as(mask), 1u8); words this, mask, 1u32);
    let lists = [
        (0x84u32, 0x28u32, TEXT_ITEM_TEMPLATE),
        (0xb4, 0x2c, TEXT_ITEM_TEMPLATE),
        (0xe4, 0x44, TEXT_ITEM_TEMPLATE),
        (0x114, 0x30, 0),
        (0x174, 0x40, TEXT_SAVELOAD_TEMPLATE),
        (0x144, 0x60, TEXT_ITEM_TEMPLATE),
    ];
    for (list, tile, template) in lists {
        let tile = e.mem.u32(this.addr() + tile);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0075_a0d0,
            crate::interface::methods::list_box_unsigned_int_initialize(
                e,
                crate::word_as(this.byte_add(list)),
                crate::word_as(tile),
                crate::word_as(template)
            )
        );
    }
    engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(this), 0x80u32, crate::word_as(u32::from(flag_a == 0))); words this, 0x80u32, u32::from(flag_a == 0));

    let found = {
        let path = frame + 0x1c4;
        let owner = e.global::<u32>(CALLBACK_OWNER);
        if owner != 0 {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0084_ff30,
                crate::dispatch::lifecycle::invoke_base_path(
                    e,
                    crate::word_as(owner),
                    crate::word_as(path)
                )
            );
        } else {
            let base = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_c110,
                crate::cell_refs::fields::renderer_return_constant_1(e)
            );
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(path),
                    0x104u32,
                    crate::word_as(base)
                )
            );
            let folder = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(
                    e,
                    crate::word_as(SAVES_FOLDER_SETTING)
                )
            );
            let folder = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(folder)); words folder; unused 0u32);
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_6d50,
                crate::crt::game_wrappers::strcat_s(
                    e,
                    crate::word_as(path),
                    0x104u32,
                    crate::word_as(folder)
                )
            );
        }
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(
                e,
                crate::word_as(path),
                0x104u32,
                crate::word_as(TEXT_PATH_SEPARATOR)
            )
        );
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(
                e,
                crate::word_as(path),
                0x104u32,
                crate::word_as(TEXT_SAVE_PATTERN)
            )
        );
        let data = frame + 0x7c;
        let handle = e.call(FIND_FIRST_FILE, &args![path, data]).u32();
        e.call(FIND_CLOSE, &args![handle]);
        handle != 0xffff_ffff
    };

    let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, OPTIONS_ARRAY));
    let mut index = 0;
    while index < count {
        let mut item = 0u32;
        let option = option_at(e, index);
        let choose = e.mem.u32(option + 8);
        let owner = e.global::<u32>(CALLBACK_OWNER);
        let help_class = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007c_c6d0,
            crate::interface::fields::startmenu_return_constant(e)
        );
        let grayed = (choose == CHOOSE_LOAD
            && !engine_core::typed_call!(crate::save::FAMILY, 0x0085_0fe0, crate::save::manager_ops::fn_00850fe0(e, crate::word_as(owner), false); words owner, 0u32))
            || (choose == CHOOSE_CONTINUE
                && ((flag_a != 0 && flag_b != 0) || (flag_a == 0 && !found)))
            || (choose == CHOOSE_SAVE && !found)
            || (choose == CHOOSE_HELP
                && engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_9030,
                    crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(help_class))
                ) != 0);
        let in_main_list = if flag_a != 0 {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007c_c5d0,
                crate::interface::methods::startmenu_option(
                    e,
                    crate::word_as(Ptr::<()>::new(option)),
                    2u32
                )
            )
        } else {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007c_c5d0,
                crate::interface::methods::startmenu_option(
                    e,
                    crate::word_as(Ptr::<()>::new(option)),
                    1u32
                )
            )
        };
        if in_main_list {
            item = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007d_6ff0,
                crate::interface::menu_lists::option_add_item(
                    e,
                    crate::word_as(this.byte_add(0x84)),
                    crate::word_as(option),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            )
            .addr();
        } else if engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007c_c5d0,
            crate::interface::methods::startmenu_option(
                e,
                crate::word_as(Ptr::<()>::new(option)),
                4u32
            )
        ) {
            item = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007d_6ff0,
                crate::interface::menu_lists::option_add_item(
                    e,
                    crate::word_as(this.byte_add(0xb4)),
                    crate::word_as(option),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            )
            .addr();
        }
        let choose = e.mem.u32(option + 8);
        if choose == CHOOSE_DOWNLOADS {
            e.mem.set_u32(this.addr() + 0x1bc, item);
        } else if choose == CHOOSE_CONTINUE {
            e.mem.set_u32(this.addr() + 0x1c4, item);
        } else if choose == CHOOSE_SAVE {
            e.mem.set_u32(this.addr() + 0x1c0, item);
        }
        if item != 0 {
            let text = e.mem.u32(option + 4);
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(item), crate::word_as(START_TRAIT_STRING), crate::word_as(text), 1u8); words item, START_TRAIT_STRING, text, 1u32);
            if grayed {
                let enabled_trait = e.get(this, StartMenu::ENABLED_TRAIT);
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0070_0320,
                    crate::dispatch::tile::set_int(
                        e,
                        crate::word_as(item),
                        crate::word_as(enabled_trait),
                        crate::word_as(0u32)
                    )
                );
            }
        }
        index += 1;
    }

    for (list, tile) in [(0x84u32, 0x28u32), (0xb4, 0x2c)] {
        let visible = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_6c40,
            crate::interface::small_units::fn_00726c40(e, crate::word_as(this.byte_add(list)))
        );
        let id = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_0940,
                crate::dispatch::tile_graph::add_user_trait(
                    e,
                    crate::word_as(TEXT_NUMBER_OF_VISIBLE_ITEMS),
                    crate::word_as(0xffff_ffffu32)
                )
            )
            .to_ne_bytes(),
        );
        let tile = e.mem.u32(this.addr() + tile);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_5c60,
            crate::interface::interface_manager::fn_00715c60(
                e,
                crate::word_as(tile),
                crate::word_as(id),
                crate::word_as(visible)
            )
        );
    }
    let version = e.mem.u32(this.addr() + 0x50);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(version), crate::word_as(START_TRAIT_STRING), crate::word_as(TEXT_VERSION), 1u8); words version, START_TRAIT_STRING, TEXT_VERSION, 1u32);
    for (offset, setting) in [
        (0x4cu32, SETTING_LABEL_A),
        (0x78, SETTING_LABEL_B),
        (0x64, SETTING_LABEL_C),
        (0x3c, SETTING_LABEL_D),
    ] {
        let text = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(setting))
        );
        let tile = e.mem.u32(this.addr() + offset);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(START_TRAIT_STRING), crate::word_as(text), 1u8); words tile, START_TRAIT_STRING, text, 1u32);
    }
    let tile = e.mem.u32(this.addr() + 0x7c);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(START_TRAIT_VISIBLE),
            crate::word_as(0u32)
        )
    );
    let width = engine_core::typed_call!(crate::interface::FAMILY, 0x0070_6e50, crate::interface::interface_cpp_p2::fn_00706e50(e); registers ).f64();
    let narrow = width <= e.global::<f64>(WIDTH_LIMIT);
    let tile = e.mem.u32(this.addr() + 0x34);
    if narrow && tile != 0 {
        let y = tile_value(e, Ptr::new(tile), START_TRAIT_Y);
        let offset = e.global::<f64>(Y_OFFSET_SMALL_SCREEN);
        set_tile_value(
            e,
            Ptr::new(tile),
            START_TRAIT_Y,
            super::narrow((x87_step(f64::from(y)) + offset).value()),
            1,
        );
    }
    let aspect = engine_core::typed_call!(crate::interface::FAMILY, 0x0070_6e70, crate::interface::interface_cpp_p2::interface_get_screen_aspect_ratio(e); registers ).f64();
    let wide = aspect > e.global::<f64>(ASPECT_LIMIT);
    let menu_tile = e.mem.u32(this.addr() + 4);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(menu_tile),
            crate::word_as(TRAIT_USER_0),
            crate::word_as(u32::from(wide))
        )
    );

    if flag_a != 0 {
        let tile = e.mem.u32(this.addr() + 0x34);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(START_TRAIT_VISIBLE),
                crate::word_as(0u32)
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(menu_tile),
                crate::word_as(TRAIT_ALPHA),
                crate::word_as(0x40u32)
            )
        );
        let minus_one = e.global::<f32>(FLOAT_MINUS_ONE);
        engine_core::typed_call!(crate::interface::FAMILY, 0x007d61e0, crate::interface::control::start_menu_fade(e, crate::word_as(this), crate::word_as(0u32), crate::word_as(1u32), crate::word_as(0x8000_0000u32), crate::word_as(minus_one)); registers this, 0u32, 1u32, 0x8000_0000u32, minus_one);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_74f0,
            crate::interface::menu_lists::option_set_enabled(
                e,
                crate::word_as(this.byte_add(0x84)),
                crate::word_as(1u32)
            )
        ; words this.byte_add(0x84), 1u32);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_3aa0,
            crate::interface::startmenu_p2::fn_007d3aa0(e, crate::word_as(this))
        );
        let background = e.mem.u32(this.addr() + 0x5c);
        let model = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0056_c7f0,
            crate::scene::helpers::held_at_2c(e, crate::word_as(background))
        );
        if model != 0 {
            let scale = e.global::<f32>(FLOAT_MODEL_SCALE);
            let model = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0056_c7f0,
                crate::scene::helpers::held_at_2c(e, crate::word_as(background))
            );
            engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0044_0490,
                crate::animation::bone::set_scale(e, crate::word_as(model), crate::word_as(scale))
            );
        } else {
            e.call(LOG_MESSAGE, &args![0x12u32, TEXT_BACKGROUND_MODEL_NULL]);
        }
        for depth in 0..10u32 {
            let manager = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x004b_7210,
                crate::game_update::readers::platform_swap_word(e)
            );
            let entry = engine_core::typed_call!(crate::interface::FAMILY, 0x00714f70, crate::interface::framed::interface_manager_get_enter_stack(e, crate::word_as(manager), crate::word_as(depth)); registers manager, depth).u32();
            if engine_core::typed_call!(
                super::FAMILY,
                0x0070_ede0,
                super::unplaced_a_012::constant_menu_id_3f5(e)
            ) == entry
            {
                break;
            }
            let enabled = {
                let parameters = args![entry];
                e.inline_helper().call(0x007c_c5f0, &parameters).bool()
            };
            if enabled {
                let tile = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_9030,
                    crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(entry))
                );
                if tile != 0
                    && engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_3c90,
                        crate::dispatch::tile_graph::get_menu(e, crate::word_as(tile))
                    )
                    .addr()
                        != 0
                {
                    let menu = engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_3c90,
                        crate::dispatch::tile_graph::get_menu(e, crate::word_as(tile))
                    )
                    .addr();
                    if crate::forms::unplaced_a_005::read_word_24(e, menu) == 1 {
                        engine_core::typed_call!(
                            crate::dispatch::FAMILY,
                            0x0070_0320,
                            crate::dispatch::tile::set_int(
                                e,
                                crate::word_as(tile),
                                crate::word_as(START_TRAIT_VISIBLE),
                                crate::word_as(0u32)
                            )
                        );
                        let cell = frame + 0x60;
                        e.mem.set_u32(cell, tile);
                        engine_core::typed_call!(
                            crate::scene::FAMILY,
                            0x004e_d8c0,
                            crate::scene::unplaced_a_004::list_push_item(
                                e,
                                crate::word_as(SCRIPT_LIST),
                                crate::word_as(cell)
                            )
                        );
                    }
                }
            }
        }
        if engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_79b0,
            crate::interface::interface_cpp_p2::interface_is_in_rendered_menu(e)
        ) {
            let main = e.global::<u32>(MAIN_OBJECT);
            engine_core::typed_call!(
                crate::main_unit::FAMILY,
                0x0087_1dc0,
                crate::main_unit::main_p2::main_render_menu_background(e, crate::word_as(main))
            );
        }
    } else {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009c_6c30,
            crate::ai::vats::vats_set_mode(
                e,
                crate::word_as(VATS_OBJECT),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        let tile = e.mem.u32(this.addr() + 0x34);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(START_TRAIT_VISIBLE),
                crate::word_as(1u32)
            )
        );
        let alpha = if (engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_2450,
            crate::interface::interface_cpp::interface_is_top_menu_id(
                e,
                crate::word_as(START_MENU_CLASS)
            )
        ) != 0)
        {
            0.0f32
        } else {
            e.global::<f32>(FLOAT_255)
        };
        set_tile_value(e, Ptr::new(tile), TRAIT_ALPHA, alpha, 1);
        engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(this), 0x20u32, 1u8); words this, 0x20u32, 1u32);
    }

    if menu_flag(e, this.cast(), 4) {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_0680,
            crate::interface::operations::startmenu_read_global_2(e)
        );
    }
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_edf0,
        crate::dispatch::xui::xui_up(e)
    ) {
        engine_core::typed_call!(crate::interface::FAMILY, 0x0070_3fe0, crate::interface::interface_cpp::fn_00703fe0(e, 0u8); words 0u32);
    } else {
        engine_core::typed_call!(crate::interface::FAMILY, 0x007a_af20, crate::interface::operations::message_menu_set_pause_menu_mode(e, 1u8); words 1u32);
    }
    if (engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_50d0,
        crate::interface::interface_cpp::interface_in_dialog(e)
    ) != 0)
    {
        engine_core::typed_call!(crate::interface::FAMILY, 0x0070_5110, crate::interface::interface_cpp::interface_set_dialog_pause(e, 1u8); words 1u32);
    }
    let credits = e.global::<u32>(CREDITS_SETTING);
    if credits != 0 && engine_core::typed_call!(crate::multibound::FAMILY, 0x0052_6ac0, crate::multibound::bsmultiboundcapsule::fn_00526ac0(e,crate::word_as(credits)); registers credits).f64() != 0.0 {
        let menu = e.global::<u32>(START_MENU);
        engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(menu), 0x10000u32, 1u8); words menu, 0x10000u32, 1u32);
        engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(menu), 0x4000_0000u32, 1u8); words menu, 0x4000_0000u32, 1u32);
        {
            let name = frame + 0x1c;
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_3d30,
                crate::crt::mem::memset_wrapper(
                    e,
                    crate::word_as(name),
                    crate::word_as(0u32),
                    0x40u32
                )
            );
            e.call(
                STRING_COPY_NARROW,
                &args![name, 0x40u32, TEXT_END_CREDITS_MUSIC],
            );
            engine_core::typed_call!(crate::audio::FAMILY, 0x0083_00c0, crate::audio::media::fn_008300c0(e, crate::word_as(8u32), crate::word_as(name), 0x7d0u32, 1u8, 1u8, 0.0f32, 0u32); words 8u32, name, 0x7d0u32, 1u32, 1u32, 0.0f32, 0u32);
            engine_core::typed_call!(
                crate::audio::FAMILY,
                0x0083_04c0,
                crate::audio::media::fn_008304c0(e)
            );
        }
    }
    let menu = start_menu_global(e);
    if !menu_flag(e, menu, 1) {
        let id = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_0940,
                crate::dispatch::tile_graph::add_user_trait(
                    e,
                    crate::word_as(TEXT_XBOX_EXTRA),
                    crate::word_as(0xffff_ffffu32)
                )
            )
            .to_ne_bytes(),
        );
        let tile = e.mem.u32(this.addr() + 0x28);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(id),
                crate::word_as(0x19u32)
            )
        );
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_dc20,
        crate::dispatch::menu_archive::prepare_visibility(
            e,
            crate::word_as(this),
            crate::word_as(0u32)
        );
        words this, 0u32
    );
    let network = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00af_2c90,
        crate::crt::platform::network_utility(e)
    )
    .addr();
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00af_2d70,
        crate::crt::platform::set_network_callback(
            e,
            crate::word_as(network),
            crate::word_as(NETWORK_CALLBACK)
        )
    );
    let sign_in = e.global::<u32>(SIGN_IN_OBJECT);
    if sign_in != 0 {
        engine_core::typed_call!(crate::interface::FAMILY, 0x007c_c680, crate::interface::methods::startmenu_clear_offset(e, crate::word_as(Ptr::<()>::new(sign_in)), crate::word_as(0u8)); words Ptr::<()>::new(sign_in), 0u8);
    }
}

fn start_menu_global(e: &Engine) -> Ptr {
    Ptr::new(e.global::<u32>(START_MENU))
}

fn text_to_trait(e: &mut Engine, name: u32) -> u32 {
    u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(name))
        )
        .to_ne_bytes(),
    )
}

fn tile_enabled(e: &mut Engine, tile: u32) -> bool {
    let enabled = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0940,
            crate::dispatch::tile_graph::add_user_trait(
                e,
                crate::word_as(ENABLED_TEXT),
                crate::word_as(0xffff_ffffu32)
            )
        )
        .to_ne_bytes(),
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(enabled))
    )
}

fn typing_spacing(e: &mut Engine) -> i32 {
    let setting = LINE_INTERVAL_SETTINGS[1];
    let word = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(setting))
    );
    let bits = if e.mem.u32(word) > 1 {
        let word = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, crate::word_as(setting))
        );
        let value = e.mem.u32(word);
        let scale = e.mem.f64(INTERVAL_SCALE);
        let ratio = x87_store32(x87_div(scale, f64::from(value)));
        let clamped = e
            .call(ROUND_TO_MULTIPLE, &args![ratio, 1.0f32.to_bits()])
            .f64();
        x87_store32(clamped)
    } else {
        x87_quiet_bits(e.mem.u32(DEFAULT_INTERVAL))
    };
    ftol(e, x87_load32(bits))
}

fn with_strings<R>(e: &mut Engine, count: u32, body: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(8 * count, |e, strings| {
        e.call(
            VECTOR_CONSTRUCTOR_ITERATOR,
            &args![strings, 8u32, count, STRING_CONSTRUCTOR, STRING_DESTRUCTOR],
        );
        let result = body(e, strings.addr());
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_5fce,
            crate::crt::runtime::eh_vector_destructor_iterator(
                e,
                crate::word_as(strings),
                8u32,
                crate::word_as(count),
                crate::word_as(STRING_DESTRUCTOR)
            )
        );
        result
    })
}

fn word_count(e: &mut Engine, me: Ptr<HackingMenu>, reference: u32) -> u32 {
    let player = e.global::<u32>(PLAYER);
    let science = e
        .call(
            CLAMPED_ACTOR_VALUE,
            &args![player.wrapping_add(0xa4), 0x28u32],
        )
        .f64();
    e.with_stack(4, |e, value| {
        e.mem.set_u32(value.addr(), x87_store32(science));
        let player = e.global::<u32>(PLAYER);
        engine_core::typed_call!(crate::forms::FAMILY, 0x005e_58f0, crate::forms::bgs_entry_point::handle_entry_point_words(e,&args![0x1eu32, player, value]); words 0x1eu32, player, value);
        let word = engine_core::typed_call!(crate::multibound::FAMILY, 0x0043_d4d0, crate::multibound::getters::setting_value(e, crate::word_as(WORD_COUNT_SETTING_ONE)));
        let most = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_f5a0, crate::extra_data::arrays::min_word(e, 0x14u32, crate::word_as(e.mem.u32(word))));
        let word = engine_core::typed_call!(crate::multibound::FAMILY, 0x0043_d4d0, crate::multibound::getters::setting_value(e, crate::word_as(WORD_COUNT_SETTING_TWO)));
        let least = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_f5a0, crate::extra_data::arrays::min_word(e, crate::word_as(most), crate::word_as(e.mem.u32(word))));
        let terminal = e.get(me, HackingMenu::pTerminal);
        let required = e
            .call(TERMINAL_MIN_SKILL, &args![terminal, reference])
            .f64();
        let required = engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(0.0f32.to_bits()), crate::word_as(x87_store32(required))); registers 0.0f32.to_bits(), x87_store32(required))
            .f64();
        let cap = x87_quiet_bits(e.mem.u32(SKILL_CAP));
        let required = engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_ebd0, crate::draw_f::helpers::float_min(e, crate::word_as(cap), crate::word_as(x87_store32(required))); registers cap, x87_store32(required)).f64();
        let required = x87_store32(required);
        let above = x87_store32(x87_sub(
            x87_load32(e.mem.u32(value.addr())),
            x87_m32(required),
        ));
        let above = engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(0.0f32.to_bits()), crate::word_as(above)); registers 0.0f32.to_bits(), above).f64();
        let above = x87_store32(above);
        let range = x87_store32(x87_sub(e.mem.f64(SKILL_RANGE), x87_load32(required)));

        let share = if x87_load32(range) == e.mem.f64(ZERO_DOUBLE) {
            e.mem.f64(HALF_DOUBLE)
        } else {
            x87_sub(1.0, x87_div(x87_load32(above), x87_m32(range)))
        };
        let share = x87_store32(share);
        let spread = x87_store32(x87_mul(f64::from(most.wrapping_sub(least)), x87_m32(share)));
        let rounded = e
            .call(ROUND_TO_MULTIPLE, &args![spread, 1.0f32.to_bits()])
            .f64();
        let extra = super::bits(super::low_dword_signed(engine_core::x87::fistp_chop64(rounded)));
        let count = extra.wrapping_add(least);
        if count > 0x14 {
            0x14
        } else {
            count
        }
    })
}

fn write_file_lines(
    e: &mut Engine,
    this: Ptr<HackingMenu>,
    text: Ptr,
    buffer: u32,
    line_index: &mut u32,
) {
    let base = this.addr();
    let end = buffer + FILE_CHARACTERS;
    let mut column = 0i32;
    let mut row = 0i32;
    let mut cursor = buffer;
    while cursor < end {
        let mut saved = 0u8;
        let long = (end.wrapping_sub(cursor) as i32) > 0xc;
        if long {
            saved = e.mem.u8(cursor + 0xc);
            e.mem.set_u8(cursor + 0xc, 0);
        }
        e.with_stack(8, |e, address| {
            typed_call!(crate::interface::FAMILY, 0x0076_8970, crate::interface::menu_selection::write_hex_address(e, Ptr::new(base), crate::word_as(cursor), address); inline);
            engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![text, FILE_LINE_FORMAT, address, cursor]); words text, FILE_LINE_FORMAT, address, cursor);
        });
        let file = hacking_tile(e, base, 2);
        let line = new_terminal_line(
            e,
            |e| typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text)),
            file,
            FILE_LINE_TEMPLATE,
            -1,
            2,
        );
        let slot = base.wrapping_add(IO_LINES + 4 * *line_index);
        e.mem.set_u32(slot, line);
        let tile = e.mem.u32(e.mem.u32(slot).wrapping_add(0x2c));
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_5c60,
            crate::interface::interface_manager::fn_00715c60(
                e,
                crate::word_as(tile),
                crate::word_as(0xfacu32),
                crate::word_as(column)
            )
        );
        let tile = e.mem.u32(e.mem.u32(slot).wrapping_add(0x2c));
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_5c60,
            crate::interface::interface_manager::fn_00715c60(
                e,
                crate::word_as(tile),
                crate::word_as(0x1004u32),
                crate::word_as(row)
            )
        );
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::platform_swap_word(e)
        );
        if selection_follows_the_gamepad(e) && column == 0 && row == 0 {
            let tile = e.mem.u32(e.mem.u32(slot).wrapping_add(0x2c));
            e.set(this, HackingMenu::pOverTile, tile);
            let over = e.get(this, HackingMenu::pOverTile);
            let screen_x = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_13d0, crate::dispatch::tile::absolute_x(e, crate::word_as(over)); registers over).f64();
            let x = ftol(e, x87_add(screen_x, e.mem.f64(SECOND_COLUMN_OFFSET)));
            e.set(this, HackingMenu::iCursorX, x);
        }
        column += 1;
        if column == 0x11 {
            column = 0;
            row += 1;
        }
        *line_index += 1;
        if (end.wrapping_sub(cursor) as i32) > 0xc {
            e.mem.set_u8(cursor + 0xc, saved);
        }
        cursor += 0xc;
    }
}

// Typed from 007269d0
pub fn list_box_init_tile_position(e: &mut Engine, this: Ptr<ListBox>, tile: Ptr) {
    let total = e.get(this, ListBox::fTotalListHeight);
    let user_trait = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0940,
            crate::dispatch::tile_graph::add_user_trait(
                e,
                crate::word_as(TEXT_USER_TRAIT_Y),
                crate::word_as(0xffff_ffffu32)
            )
        )
        .to_ne_bytes(),
    );
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(user_trait), crate::word_as(total), 1u8); words tile, user_trait, total, 1u32);
    let mut height = tile_value(e, tile, TRAIT_HEIGHT);
    if height == 0.0 {
        let children = tile.byte_add(4);
        let first = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, children));
        let found = e.with_stack(4, |e, position| {
            e.mem.set_u32(position.addr(), first);
            let mut found = Ptr::NULL;
            while e.mem.u32(position.addr()) != 0 && found.is_null() {
                let slot = engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0068_3520,
                    crate::magic::methods::bstempeffectdebris_get_step(
                        e,
                        crate::word_as(children),
                        crate::word_as(position)
                    )
                );
                let child = e.mem.u32(slot);

                if e.vcall(child, 0xc, &args![]).u32() == 0x387 {
                    found = Ptr::new(child);
                }
            }
            found
        });
        if !found.is_null() {
            let wrap = tile_value(e, found, TRAIT_WRAP_WIDTH);
            let limit = if not_above(f64::from(wrap), 0.0) {
                e.global::<f32>(START_FLOAT_MAX)
            } else {
                wrap
            };
            let font = tile_value(e, found, TRAIT_FONT);
            let font = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, f64::from(font))
            ))
            .u32();
            let text = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11f0,
                crate::dispatch::tile::get_string(
                    e,
                    crate::word_as(found),
                    crate::word_as(START_TRAIT_STRING)
                )
            )
            .addr();
            let font_manager = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005b_d5b0,
                crate::scripts::fields::tesscriptfunctions_read_debug_line_array(e)
            );
            let text_height = e.with_stack(12, |e, out| {
                let size = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a1_b020,
                    crate::dispatch::text_layout::manager_calculate_string_dimensions(
                        e,
                        crate::word_as(font_manager),
                        crate::word_as(out),
                        crate::word_as(text),
                        crate::word_as(font),
                        crate::word_as(limit),
                        crate::word_as(0u32)
                    )
                )
                .cast::<()>();
                e.mem.f32(size.addr() + 4)
            });
            let spacing_trait = text_to_trait(e, TEXT_VERTICAL_SPACING);
            let spacing = tile_value(e, tile, spacing_trait);
            height = super::narrow(f64::from(spacing) + f64::from(text_height));
        }
    }
    set_tile_value(e, tile, TRAIT_HEIGHT, height, 0);
    let total = e.get(this, ListBox::fTotalListHeight);
    let total = super::narrow(f64::from(total) + f64::from(height));
    e.set(this, ListBox::fTotalListHeight, total);
}

// Typed from 007658e0
pub fn terminal_destructor(e: &mut Engine, this: Ptr<HackingMenu>) {
    let base = this.addr();
    e.mem.set_u32(base, HACKING_MENU_VTABLE);
    for list in [base + LOG_TILES, base + GUESS_TILES] {
        while !engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0076_b610,
            crate::scene::helpers::word_8_is_zero(e, crate::word_as(list))
        ) {
            let tile = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x007b_5390,
                crate::dispatch::unplaced_a_011::list_pop_head(e, Ptr::new(list))
            );
            delete_object(e, tile);
        }
    }
    e.call(POINTER_LIST_REMOVE_ALL, &args![base + USED_BONUSES]);
    let now = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_7fe0,
        crate::game_update::readers::ticks(e)
    );
    let delay = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(RETRY_DELAY_SETTING))
    );
    let delay = e.mem.u32(delay);
    e.set_global(RETRY_TIME, now.wrapping_add(delay));
    typed_call!(crate::interface::FAMILY, 0x0076_b2a0, crate::interface::menu_selection::destroy_word_list(e, Ptr::new(base + WORD_LIST)); inline);
    let buffer = e.get(this, HackingMenu::iBufferPos);
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(buffer))
    );
    e.set_global(HACKING_MENU, 0u32);
    for i in 0..5 {
        let sound = base + SOUNDS + 0xc * i;
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_88f0,
            crate::bs_audio::handle::stop(e, crate::word_as(sound))
        );
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8d10,
            crate::bs_audio::handle::release(e, crate::word_as(sound))
        );
    }
    for i in 0..IO_LINE_COUNT {
        let line = e.mem.u32(base + IO_LINES + 4 * i);
        if line != 0 {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0076_5b50,
                crate::interface::destroy::hacking_menu_terminal_io_scalar_deleting_destructor(
                    e,
                    crate::word_as(Ptr::<()>::new(line)),
                    1u32
                )
            );
        }
    }
    let colors = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_8b60,
        crate::interface::operations::system_color_manager_get_instance(e)
    )
    .addr();

    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_90e0,
        crate::interface::operations::system_color_manager_set_color(
            e,
            crate::word_as(colors),
            3u32,
            crate::word_as(SAVE_COLOR)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_1a30,
        crate::cell_refs::operations::bgsdecalmanager_destruct(
            e,
            crate::word_as(base + USED_BONUSES)
        )
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0076_5810,
        crate::interface::operations::hackingmenu_destruct(
            e,
            crate::word_as(Ptr::<()>::new(base + WORD_LIST))
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_1a30,
        crate::cell_refs::operations::bgsdecalmanager_destruct(
            e,
            crate::word_as(base + GUESS_TILES)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_1a30,
        crate::cell_refs::operations::bgsdecalmanager_destruct(e, crate::word_as(base + LOG_TILES))
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(base + SOUNDS),
            0xcu32,
            crate::word_as(5u32),
            crate::word_as(SOUND_HANDLE_DESTRUCTOR)
        )
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_6cf0,
        crate::interface::small_units::fn_00726cf0(e, crate::word_as(base + ENTRY_TEXT))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c520,
        crate::dispatch::menu_lifetime::destroy(e, crate::word_as(this))
    );
}

// Typed from 00765b80
pub fn terminal_create(e: &mut Engine, reference: u32) -> u32 {
    let class = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0076_6a40,
        crate::interface::fields::hackingmenu_return_constant(e)
    );
    let old = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(class))
    );
    delete_object(e, old);
    let manager = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    e.set_global(INTERFACE_MANAGER, manager);
    let depth = f64::from(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1530,
        crate::dispatch::tile_graph::get_maximum_depth(e)
    ));
    let depth = x87_store32(depth);
    let colors = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_8b60,
        crate::interface::operations::system_color_manager_get_instance(e)
    )
    .addr();

    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_9060,
        crate::interface::operations::system_color_manager_get_color(
            e,
            crate::word_as(colors),
            3u32,
            crate::word_as(SAVE_COLOR)
        )
    );
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_7e80,
        crate::interface::fields::computersmenu_test_bit_2_at_a5(e, crate::word_as(form))
    ) {
        e.with_stack(0x10, |e, color| {
            let one = 1.0f32.to_bits();
            let color = e
                .call(COLOR_SET, &args![color, one, one, one, 0.0f32.to_bits()])
                .u32();

            let colors = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_8b60,
                crate::interface::operations::system_color_manager_get_instance(e)
            )
            .addr();
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_90e0,
                crate::interface::operations::system_color_manager_set_color(
                    e,
                    crate::word_as(colors),
                    3u32,
                    crate::word_as(color)
                )
            );
        });
    }
    let value = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(COPIED_SETTING_ONE))
    );
    let value = e.mem.u32(value);
    e.set_global(COPIED_GLOBAL_ONE, value);
    let value = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(COPIED_SETTING_TWO))
    );
    let value = e.mem.u32(value);
    e.set_global(COPIED_GLOBAL_TWO, value);
    let manager = e.global::<u32>(INTERFACE_MANAGER);
    let reader = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(manager))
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
    let menu = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3c90,
        crate::dispatch::tile_graph::get_menu(e, crate::word_as(root))
    )
    .addr();
    if menu != 0 {
        let menu_class = e.vcall(menu, 0x34, &args![]).u32();
        if menu_class
            == engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0076_6a40,
                crate::interface::fields::hackingmenu_return_constant(e)
            )
        {
            return finish_hacking_create(e, reference, root, menu, depth);
        }
    }
    if menu != 0 && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, menu)) != 0 {
        delete_object(e, menu);
    }
    0
}

// Typed from 00766a50
pub fn check_terminal_tiles(e: &mut Engine, this: Ptr<HackingMenu>, index: Ptr) -> bool {
    e.mem.set_i32(index.addr(), 0);
    loop {
        let i = e.mem.i32(index.addr());
        if i >= TILE_COUNT {
            return true;
        }
        if e.mem.u32(
            this.addr()
                .wrapping_add(TILES)
                .wrapping_add((i as u32).wrapping_mul(4)),
        ) == 0
        {
            return false;
        }
        e.mem.set_i32(index.addr(), i.wrapping_add(1));
    }
}

// Typed from 00766b80
pub fn terminal_do_click(e: &mut Engine, this: Ptr<HackingMenu>, id: i32, tile: u32) {
    let base = this.addr();
    let mut tile = tile;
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
        tile = e.get(this, HackingMenu::pOverTile);
    }
    if tile == 0 && (0..TILE_COUNT).contains(&id) {
        tile = hacking_tile(e, base, id as u32);
    }
    match e.get(this, HackingMenu::eStage) {
        0 => {
            let now = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_7fe0,
                crate::game_update::readers::ticks(e)
            );
            if now > e.global::<u32>(RETRY_TIME) {
                typed_call!(crate::interface::FAMILY, 0x0076_8aa0, crate::interface::menu_selection::terminal_make_password_file(e, this); inline);
            }
            return;
        }
        1 => {
            for i in 0..IO_LINE_COUNT {
                let line = e.mem.u32(base + IO_LINES + 4 * i);
                if line != 0 {
                    engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x0070_0110,
                        crate::interface::components::animating_text_force_finish(
                            e,
                            crate::word_as(line)
                        )
                    );
                }
            }
            return;
        }
        2 => {}
        _ => return,
    }
    if tile == 0
        || typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, tile))
            != hacking_tile(e, base, 2)
    {
        return;
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_0110,
        crate::interface::components::animating_text_force_finish(
            e,
            crate::word_as(base + ENTRY_TEXT)
        )
    );
    let entry = e
        .call(ANIMATING_TEXT_BUFFER, &args![base + ENTRY_TEXT])
        .u32();
    if entry == 0 || e.mem.i8(entry) == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8830,
        crate::bs_audio::handle::play(
            e,
            crate::word_as(base + SOUNDS + 0x30),
            crate::word_as(0u32)
        )
    );
    let password = e.get(this, HackingMenu::pPassword);
    let common = {
        let parameters = args![Ptr::<()>::new(base), entry, password];
        e.inline_helper().call(0x0076_8a10, &parameters).u32()
    };
    let first = i32::from(e.mem.i8(entry));
    let bracket = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_86e1,
        crate::crt::misc5::isalpha(e, crate::word_as(first))
    ))
    .i32()
        == 0
        && engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0044_a670,
            crate::forms::debug_string::text_length(e, crate::word_as(entry))
        ) > 1;
    if bracket {
        with_strings(e, 3, |e, strings| {
            log_line(e, strings, entry);
            let count = if e.get(this, HackingMenu::iWordsHave) == 1 {
                log_setting(e, strings + 8, 0x011d_26dc);
                2
            } else if e.get(this, HackingMenu::bUsedReset)
                || engine_core::typed_call!(
                    crate::scripts::FAMILY,
                    0x005a_00a0,
                    crate::scripts::conditions::fn_005a00a0(e, 4u32)
                ) != 0
            {
                typed_call!(crate::interface::FAMILY, 0x0076_a730, crate::interface::menu_selection::remove_dud(e, this); inline);
                add_used_bonus(e, this, tile);
                log_setting(e, strings + 8, 0x011d_1e78);
                2
            } else {
                if e.get(this, HackingMenu::iNumGuesses) == 1 {
                    let text = engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x004c_69f0,
                        crate::dispatch::forward::inventorychanges_forward_string_object_to_chars(
                            e,
                            crate::word_as(HEADER_SETTING_TWO)
                        )
                    );
                    let second = e.mem.u32(base + IO_LINES + 4);
                    engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x0075_9f20,
                        crate::interface::operations::animating_text_reset_buffer(
                            e,
                            crate::word_as(second),
                            crate::word_as(text)
                        )
                    );
                    let second = e.mem.u32(base + IO_LINES + 4);
                    engine_core::typed_call!(crate::interface::FAMILY, 0x0072_6d50, crate::interface::small_units::fn_00726d50(e, crate::word_as(second), 0u8); words second, 0u32);
                    let second = e.mem.u32(base + IO_LINES + 4);
                    engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x0070_0110,
                        crate::interface::components::animating_text_force_finish(
                            e,
                            crate::word_as(second)
                        )
                    );
                }
                log_setting(e, strings + 8, 0x011d_47e0);
                log_setting(e, strings + 0x10, 0x011d_4f6c);
                let total = e.get(this, HackingMenu::iTotGuesses);
                e.set(this, HackingMenu::iNumGuesses, total);
                e.set(this, HackingMenu::bUsedReset, true);
                add_used_bonus(e, this, tile);
                while typed_call!(
                    leaf::FAMILY,
                    0x0044_ddc0,
                    leaf::word_at_8(e, base + GUESS_TILES)
                ) < e.get(this, HackingMenu::iTotGuesses)
                {
                    {
                        let parameters = args![this];
                        e.inline_helper().call(0x0076_ad50, &parameters);
                    };
                }
                3
            };
            scroll_log_strings(e, this, strings, 3, count);
        });
    } else if common == e.get(this, HackingMenu::iWordLength) {
        with_strings(e, 5, |e, strings| {
            log_line(e, strings, entry);
            for (i, setting) in [0x011d_2604u32, 0x011d_3444, 0x011d_4858, 0x011d_4ae0]
                .into_iter()
                .enumerate()
            {
                log_setting(e, strings + 8 * (super::word(i) + 1), setting);
            }

            e.site(0x0076_717a, &[base]);
            scroll_log_strings(e, this, strings, 5, 5);
            engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8870,
                crate::bs_audio::handle::play_after(
                    e,
                    crate::word_as(base + SOUNDS + 0xc),
                    crate::word_as(0xfau32),
                    crate::word_as(0u32)
                )
            );
            let now = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_7fe0,
                crate::game_update::readers::ticks(e)
            );
            e.set(this, HackingMenu::dwAccessTime, now.wrapping_add(0xbb8));
            e.set(this, HackingMenu::eStage, 4);
            if e.get(this, HackingMenu::pTerminal) != 0 {
                let reference = e.get(this, HackingMenu::pTerminalRef);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0050_18b0,
                    crate::forms::methods::bgs_terminal_set_hacked(
                        e,
                        crate::word_as(reference),
                        1u32
                    )
                );
                let terminal = e.get(this, HackingMenu::pTerminal);
                let reference = e.get(this, HackingMenu::pTerminalRef);
                let level = e
                    .call(TERMINAL_HACK_LOCK_LEVEL, &args![terminal, reference])
                    .u32();
                let points = (engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x006705b0,
                    crate::forms::forms_016::experience_points_get_experience_points(
                        e,
                        crate::word_as(2u32),
                        crate::word_as(level)
                    )
                )) as u32;
                let player = e.global::<u32>(PLAYER);
                e.vcall(player, 0x488, &args![points]);
                let reference = e.get(this, HackingMenu::pTerminalRef);
                let owner = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7790,
                    crate::cell_refs::refr_ownership::owner(e, crate::word_as(reference))
                );
                if owner != 0 {
                    engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x0040_1170,
                        crate::dispatch::form_words::byte_at_4(e, crate::word_as(owner))
                    );
                    let reference = e.get(this, HackingMenu::pTerminalRef);
                    let player = e.global::<u32>(PLAYER);
                    engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x008c_0ec0,
                        crate::ai::actor_p7::faction_attacks_player(
                            e,
                            crate::word_as(player),
                            crate::word_as(reference),
                            crate::word_as(owner),
                            crate::word_as(-1i32)
                        )
                    );
                }
            }
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004d_5c60,
                crate::forms::operations::misc_stat_manager_increment(e, crate::word_as(5u32))
            );
        });
    } else {
        with_strings(e, 4, |e, strings| {
            log_line(e, strings, entry);
            log_setting(e, strings + 8, 0x011d_26dc);
            let guesses = e.get(this, HackingMenu::iNumGuesses).wrapping_sub(1);
            e.set(this, HackingMenu::iNumGuesses, guesses);
            if e.get(this, HackingMenu::iNumGuesses) != 0 {
                let text = engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3df0,
                    crate::game_update::readers::setting_string(e, 0x011d_2b2cu32)
                );
                let length = e.get(this, HackingMenu::iWordLength);
                engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![strings + 0x10, LIKENESS_FORMAT, PROMPT_TEXT, common, length, text]); words strings + 0x10, LIKENESS_FORMAT, PROMPT_TEXT, common, length, text);
                scroll_log_strings(e, this, strings, 3, 3);
                if e.get(this, HackingMenu::iNumGuesses) == 1 {
                    let text = engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x004c_69f0,
                        crate::dispatch::forward::inventorychanges_forward_string_object_to_chars(
                            e,
                            engine_core::Ptr::new(0x011d_1f74)
                        )
                    );
                    let second = e.mem.u32(base + IO_LINES + 4);
                    engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x0075_9f20,
                        crate::interface::operations::animating_text_reset_buffer(
                            e,
                            crate::word_as(second),
                            crate::word_as(text)
                        )
                    );
                    let second = e.mem.u32(base + IO_LINES + 4);
                    engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x0070_0110,
                        crate::interface::components::animating_text_force_finish(
                            e,
                            crate::word_as(second)
                        )
                    );
                    let second = e.mem.u32(base + IO_LINES + 4);
                    engine_core::typed_call!(crate::interface::FAMILY, 0x0072_6d50, crate::interface::small_units::fn_00726d50(e, crate::word_as(second), 1u8); words second, 1u32);
                }
            } else {
                log_setting(e, strings + 0x10, 0x011d_3144);
                let text = engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3df0,
                    crate::game_update::readers::setting_string(e, 0x011d_339cu32)
                );
                engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![strings + 0x18, PLAIN_FORMAT, text]); words strings + 0x18, PLAIN_FORMAT, text);

                e.site(0x0076_74b0, &[base]);
                scroll_log_strings(e, this, strings, 4, 4);
                e.set(this, HackingMenu::eStage, 3);
                if e.get(this, HackingMenu::pTerminal) != 0 {
                    let reference = e.get(this, HackingMenu::pTerminalRef);
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0050_1930,
                        crate::forms::terminal::lock_out(
                            e,
                            crate::word_as(reference),
                            crate::word_as(1u32)
                        )
                    );
                }
            }
            engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8870,
                crate::bs_audio::handle::play_after(
                    e,
                    crate::word_as(base + SOUNDS + 0x18),
                    crate::word_as(0xfau32),
                    crate::word_as(0u32)
                )
            );
            let block = e
                .call(POINTER_LIST_REMOVE_TAIL, &args![base + GUESS_TILES])
                .u32();
            delete_object(e, block);
        });
    }
    e.with_stack(8, |e, text| {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37b0,
            crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(text))
        );
        let label = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(GUESSES_SETTING))
        );
        let guesses = e.get(this, HackingMenu::iNumGuesses);
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![text, GUESSES_FORMAT, guesses, label]); words text, GUESSES_FORMAT, guesses, label);
        let characters = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text));
        let third = e.mem.u32(base + IO_LINES + 8);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0075_9f20,
            crate::interface::operations::animating_text_reset_buffer(
                e,
                crate::word_as(third),
                crate::word_as(characters)
            )
        );
        let third = e.mem.u32(base + IO_LINES + 8);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_0110,
            crate::interface::components::animating_text_force_finish(e, crate::word_as(third))
        );
        {
            let parameters = args![this];
            e.inline_helper().call(0x0076_8020, &parameters);
        };
        e.set(this, HackingMenu::bSuppressEntry, true);
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(text))
        );
    });
}

// Typed from 00767610
pub fn terminal_do_gamepad(
    e: &mut Engine,
    this: Ptr<HackingMenu>,
    button: i32,
    _unused_2: u32,
) -> bool {
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    if !engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    ) {
        return false;
    }
    if !(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_2450,
        crate::interface::interface_cpp::interface_is_top_menu_id(
            e,
            crate::word_as(HACKING_MENU_CLASS)
        )
    ) != 0)
    {
        return false;
    }
    let manager = e.global::<u32>(INTERFACE_MANAGER);
    let over = e.get(this, HackingMenu::pOverTile);
    e.mem.set_u32(manager.wrapping_add(0xcc), over);
    if (e.get(this, HackingMenu::eStage) as i32) < 2 && button == 9 {
        e.vcall(this.addr(), 0xc, &args![-1i32, 0u32]);
        return true;
    }
    if e.get(this, HackingMenu::eStage) != 2 {
        return false;
    }
    match button.wrapping_sub(1) {
        0 => {
            let line = over_tile_int(e, this, 0xfac);
            if line <= 0 {
                return false;
            }
            e.set(this, HackingMenu::bSuppressEntry, false);
            let column = over_tile_chop(e, this, 0x1004);
            let tile = typed_call!(crate::interface::FAMILY, 0x0076_7bb0, crate::interface::menu_selection::terminal_find_tile(e, this, line.wrapping_sub(1) as u32, column); inline);
            e.set(this, HackingMenu::pOverTile, tile);
            true
        }
        1 => {
            let line = over_tile_int(e, this, 0xfac);
            if line >= 0x10 {
                return false;
            }
            e.set(this, HackingMenu::bSuppressEntry, false);
            let column = over_tile_chop(e, this, 0x1004);
            let tile = typed_call!(crate::interface::FAMILY, 0x0076_7bb0, crate::interface::menu_selection::terminal_find_tile(e, this, line.wrapping_add(1) as u32, column); inline);
            e.set(this, HackingMenu::pOverTile, tile);
            true
        }
        2 => {
            let saved = e.get(this, HackingMenu::iCursorX);
            let on_letter = over_tile_on_letter(e, this);
            move_cursor_x(e, this, 0x11);
            while on_letter
                && typed_call!(crate::interface::FAMILY, 0x0076_9700, crate::interface::menu_selection::terminal_get_char_hit(e, this); inline)
                    != -1
                && over_tile_letter(e, this)
            {
                move_cursor_x(e, this, 0x11);
            }
            if typed_call!(crate::interface::FAMILY, 0x0076_9700, crate::interface::menu_selection::terminal_get_char_hit(e, this); inline)
                == -1
            {
                let over = e.get(this, HackingMenu::pOverTile);
                let column = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(over), crate::word_as(0x1004u32)); registers over, 0x1004u32).f64();

                if column < e.mem.f64(ONE_DOUBLE) {
                    let line = over_tile_int(e, this, 0xfac);
                    let column = over_tile_int(e, this, 0x1004).wrapping_add(1);
                    let tile = typed_call!(crate::interface::FAMILY, 0x0076_7bb0, crate::interface::menu_selection::terminal_find_tile(e, this, line as u32, super::bits(column)); inline);
                    if tile != 0 {
                        e.set(this, HackingMenu::bSuppressEntry, false);
                        e.set(this, HackingMenu::pOverTile, tile);
                        let over = e.get(this, HackingMenu::pOverTile);
                        let screen_x = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_13d0, crate::dispatch::tile::absolute_x(e, crate::word_as(over)); registers over).f64();
                        let x = ftol(e, x87_add(screen_x, e.mem.f64(SECOND_COLUMN_OFFSET)));
                        e.set(this, HackingMenu::iCursorX, x);
                    } else {
                        e.set(this, HackingMenu::iCursorX, saved);
                    }
                } else {
                    e.set(this, HackingMenu::iCursorX, saved);
                }
            } else {
                e.set(this, HackingMenu::bSuppressEntry, false);
            }
            true
        }
        3 => {
            let saved = e.get(this, HackingMenu::iCursorX);
            let on_letter = over_tile_on_letter(e, this);
            move_cursor_x(e, this, -0x11);
            while on_letter
                && typed_call!(crate::interface::FAMILY, 0x0076_9700, crate::interface::menu_selection::terminal_get_char_hit(e, this); inline)
                    >= 7
                && over_tile_letter(e, this)
            {
                move_cursor_x(e, this, -0x11);
            }
            if typed_call!(crate::interface::FAMILY, 0x0076_9700, crate::interface::menu_selection::terminal_get_char_hit(e, this); inline)
                < 7
            {
                let over = e.get(this, HackingMenu::pOverTile);
                let column = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(over), crate::word_as(0x1004u32)); registers over, 0x1004u32).f64();

                if column > e.mem.f64(ZERO_DOUBLE) {
                    let line = over_tile_int(e, this, 0xfac);
                    let column = over_tile_int(e, this, 0x1004).wrapping_sub(1);
                    let tile = typed_call!(crate::interface::FAMILY, 0x0076_7bb0, crate::interface::menu_selection::terminal_find_tile(e, this, line as u32, super::bits(column)); inline);
                    if tile != 0 {
                        e.set(this, HackingMenu::bSuppressEntry, false);
                        e.set(this, HackingMenu::pOverTile, tile);
                        let over = e.get(this, HackingMenu::pOverTile);
                        let screen_x = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_13d0, crate::dispatch::tile::absolute_x(e, crate::word_as(over)); registers over).f64();
                        let over = e.get(this, HackingMenu::pOverTile);
                        let width = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(over), crate::word_as(TRAIT_WIDTH)); registers over, TRAIT_WIDTH).f64();
                        let x = x87_sub(x87_add(width, screen_x), e.mem.f64(ROWS_PER_COLUMN));
                        let x = ftol(e, x);
                        e.set(this, HackingMenu::iCursorX, x);
                    } else {
                        e.set(this, HackingMenu::iCursorX, saved);
                    }
                } else {
                    e.set(this, HackingMenu::iCursorX, saved);
                }
            } else {
                e.set(this, HackingMenu::bSuppressEntry, false);
            }
            true
        }
        _ => false,
    }
}

// Typed from 00767bb0
pub fn terminal_find_tile(
    e: &mut Engine,
    this: Ptr<HackingMenu>,
    line_index: u32,
    column: u32,
) -> u32 {
    let base = this.addr();
    for i in 0..IO_LINE_COUNT {
        let line = e.mem.u32(base + IO_LINES + 4 * i);
        let tile = e.mem.u32(line.wrapping_add(0x2c));
        if tile == 0
            || !engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1230,
                crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(0xfafu32))
            )
        {
            continue;
        }
        let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfacu32)); registers tile, 0xfacu32).f64();

        if f64::from(line_index) != value {
            continue;
        }
        let line = e.mem.u32(base + IO_LINES + 4 * i);
        let tile = e.mem.u32(line.wrapping_add(0x2c));
        let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0x1004u32)); registers tile, 0x1004u32).f64();
        if f64::from(column) != value {
            continue;
        }
        let line = e.mem.u32(base + IO_LINES + 4 * i);
        return e.mem.u32(line.wrapping_add(0x2c));
    }
    0
}

// Typed from 00767c90
pub fn terminal_do_idle(e: &mut Engine, this: Ptr<HackingMenu>) {
    let base = this.addr();
    if e.mem.u32(base + 0x24) != 1 {
        return;
    }
    let class = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0076_6a40,
        crate::interface::fields::hackingmenu_return_constant(e)
    );
    if !(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_2450,
        crate::interface::interface_cpp::interface_is_top_menu_id(e, crate::word_as(class))
    ) != 0)
    {
        return;
    }
    if e.get(this, HackingMenu::bTutorial) {
        let manager = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::platform_swap_word(e)
        );
        let showing = e
            .call(
                TUTORIAL_IS_SHOWING,
                &args![manager.wrapping_add(0x4d4), 0x13u32],
            )
            .bool();
        if !showing {
            return;
        }
    }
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
        let manager = e.global::<u32>(INTERFACE_MANAGER);
        let over = e.get(this, HackingMenu::pOverTile);
        e.mem.set_u32(manager.wrapping_add(0xcc), over);
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x006f_fea0,
        super::records::update_text(e, crate::word_as(base + ENTRY_TEXT))
    );
    typed_call!(crate::interface::FAMILY, 0x0076_a9d0, crate::interface::menu_selection::terminal_flash_cursor(e, this); inline);
    match e.get(this, HackingMenu::eStage) {
        0 => {
            typed_call!(crate::interface::FAMILY, 0x0076_9830, crate::interface::menu_selection::terminal_do_intro(e, this); inline)
        }
        1 => {
            let mut i = 0u32;
            while i < IO_LINE_COUNT {
                let line = e.mem.u32(base + IO_LINES + 4 * i);
                if line != 0
                    && !(engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x0075_9d80,
                        crate::interface::fields::computersmenu_read_u8_at_29(
                            e,
                            crate::word_as(line)
                        )
                    ) != 0)
                {
                    engine_core::typed_call!(
                        crate::bs_audio::FAMILY,
                        0x00ad_8830,
                        crate::bs_audio::handle::play(
                            e,
                            crate::word_as(base + SOUNDS + 0x24),
                            crate::word_as(0u32)
                        )
                    );
                    let line = e.mem.u32(base + IO_LINES + 4 * i);
                    engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x006f_fea0,
                        super::records::update_text(e, crate::word_as(line))
                    );
                    let line = e.mem.u32(base + IO_LINES + 4 * i);
                    typed_call!(crate::interface::FAMILY, 0x0076_ac10, crate::interface::menu_selection::terminal_update_scrolling_cursor(e, this, Ptr::new(line)); inline);
                    break;
                }
                i += 1;
            }
            if i == IO_LINE_COUNT {
                let mut y = 0i32;
                let mut tile = hacking_tile(e, base, 5);
                while tile != 0 {
                    let cursor = hacking_tile(e, base, 4);
                    if tile == typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, cursor)) {
                        break;
                    }
                    let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(TRAIT_Y)); registers tile, TRAIT_Y).f64();
                    y = ftol(e, value).wrapping_add(y);
                    tile = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, tile));
                }
                let cursor = hacking_tile(e, base, 4);
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0070_0320,
                    crate::dispatch::tile::set_int(
                        e,
                        crate::word_as(cursor),
                        crate::word_as(TRAIT_Y),
                        crate::word_as(y)
                    )
                );
                e.set(this, HackingMenu::eStage, 2);
            }
        }
        2 => {
            {
                let parameters = args![this];
                e.inline_helper().call(0x0076_ab40, &parameters);
            };
            if e.get(this, HackingMenu::iNumGuesses) == 1 {
                let line = e.mem.u32(base + IO_LINES + 4);
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x006f_fea0,
                    super::records::update_text(e, crate::word_as(line))
                );
            }
            let manager = e.global::<u32>(INTERFACE_MANAGER);
            if e.mem.u32(manager.wrapping_add(0xcc)) != 0 {
                let manager = e.global::<u32>(INTERFACE_MANAGER);
                let selected = e.mem.u32(manager.wrapping_add(0xcc));
                let parent = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, selected));
                if parent == hacking_tile(e, base, 2) {
                    typed_call!(crate::interface::FAMILY, 0x0076_9b50, crate::interface::menu_selection::highlight_hovered_word(e, this); inline);
                }
            }
        }
        3 => {
            {
                let parameters = args![this];
                e.inline_helper().call(0x0076_ab40, &parameters);
            };
            typed_call!(crate::interface::FAMILY, 0x0076_a3f0, crate::interface::menu_selection::terminal_do_shutdown(e, this); inline);
        }
        4 => {
            {
                let parameters = args![this];
                e.inline_helper().call(0x0076_ab40, &parameters);
            };
            if e.get(this, HackingMenu::iNumGuesses) != 0 && e.mem.u32(base + 0x24) != 2 {
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0076_a510,
                    crate::interface::operations::hackingmenu_invoke_game_time(
                        e,
                        crate::word_as(this)
                    )
                );
            }
        }
        _ => {}
    }
}

// Typed from 00767ef0
pub fn terminal_scroll_log(e: &mut Engine, this: Ptr<HackingMenu>, count: u32, lines: Ptr) {
    let base = this.addr();
    let list = base + LOG_TILES;
    e.with_stack(4, |e, node| {
        let head = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, list));
        e.mem.set_u32(node.addr(), head);
        while e.mem.u32(node.addr()) != 0 {
            let element = engine_core::typed_call!(crate::scene::FAMILY, 0x0057_cbe0, crate::scene::frame::list_step(e, crate::word_as(list), crate::word_as(node)));
            let tile = e.mem.u32(element);

            let row = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfacu32)); registers tile, 0xfacu32).f64();
            let row = x87_store32(x87_add(row, f64::from(count)));
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(0xfacu32), crate::word_as(row), 1u8); words tile, 0xfacu32, row, 1u32);
        }
    });
    let mut i = 0u32;
    while i < count {
        let log = hacking_tile(e, base, 3);
        let tile = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_ddb0,
            crate::dispatch::menu_archive::render_template(
                e,
                crate::word_as(this),
                crate::word_as(log),
                crate::word_as(LOG_LINE_TEMPLATE),
                Ptr::new(0)
            )
        )
        .addr();
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_5c60,
            crate::interface::interface_manager::fn_00715c60(
                e,
                crate::word_as(tile),
                crate::word_as(0xfacu32),
                crate::word_as(count.wrapping_sub(i).wrapping_sub(1))
            )
        );
        let text = e.mem.u32(lines.addr().wrapping_add(4 * i));
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(TRAIT_STRING), crate::word_as(text), 1u8); words tile, TRAIT_STRING, text, 1u32);
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), tile);
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x004e_d8c0,
                crate::scene::unplaced_a_004::list_push_item(
                    e,
                    crate::word_as(list),
                    crate::word_as(slot)
                )
            );
        });
        i += 1;
    }
}

// Typed from 00768070
pub fn terminal_prepare(e: &mut Engine, this: Ptr<HackingMenu>, count: u32) {
    e.with_stack(8, |e, path| {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37b0,
            crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(path))
        );
        e.with_stack(8, |e, candidates| {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0068_0890,
                crate::forms::conditions::construct(e, crate::word_as(candidates))
            );
            prepare_words(e, this, count, path, candidates);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0076_5810,
                crate::interface::operations::hackingmenu_destruct(e, crate::word_as(candidates))
            );
        });
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(path))
        );
    });
}

// Typed from 00768810
pub fn construct_grid(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base + 4, size);
    let rows = new_grid_rows(e, size);
    e.mem.set_u32(base, rows);
    let mut i = 0u32;
    while i < e.mem.u32(base + 4) {
        let size = e.mem.u32(base + 4);
        let row = e.mem.u32(base).wrapping_add(8 * i);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0076_8920,
            crate::interface::lifecycle::hackingmenu_grid_row(
                e,
                crate::word_as(Ptr::<()>::new(row)),
                crate::word_as(size)
            )
        );
        i += 1;
    }
    this
}

// Typed from 00768970
pub fn write_hex_address(e: &mut Engine, _this: Ptr, value: u16, buffer: Ptr) {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(buffer),
            crate::word_as(HEX_PREFIX),
            2u32
        )
    );
    for i in 0..4u32 {
        let digit: u8 = crate::word_as((u32::from(value) & (0xf << (4 * i))) >> (4 * i));
        let character = if digit < 10 {
            digit + 0x30
        } else {
            digit + 0x37
        };
        e.mem.set_u8(buffer.addr() + 5 - i, character);
    }
    e.mem.set_u8(buffer.addr() + 6, 0);
}

// Typed from 00768aa0
pub fn terminal_make_password_file(e: &mut Engine, this: Ptr<HackingMenu>) {
    let base = this.addr();
    let mut i = 0u32;
    while i < IO_LINE_COUNT {
        let line = e.mem.u32(base + IO_LINES + 4 * i);
        if line == 0 {
            break;
        }
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0076_5b50,
            crate::interface::destroy::hacking_menu_terminal_io_scalar_deleting_destructor(
                e,
                crate::word_as(Ptr::<()>::new(line)),
                1u32
            )
        );
        i += 1;
    }
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(base + IO_LINES),
            crate::word_as(0u32),
            0xb8u32
        )
    );
    e.with_stack(8, |e, text| {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37b0,
            crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(text))
        );
        make_password_file_body(e, this, text);
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(text))
        );
    });
}

// Typed from 00769520
pub fn measure_grid(e: &mut Engine, this: Ptr<HackingMenu>, grid: Ptr) -> u32 {
    let mut smallest = 0xffu8;
    let mut i = 0u32;
    while i < typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, grid)) {
        let rows = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, grid));
        let largest = typed_call!(crate::interface::FAMILY, 0x0076_ae90, crate::interface::menu_selection::count_row_positions(e, Ptr::new(rows.wrapping_add(8 * i))); inline);
        if largest < smallest {
            smallest = largest;
        }
        i += 1;
    }
    if smallest == 0xff {
        return 0;
    }
    if smallest <= 2 {
        return u32::from(smallest) + 1;
    }
    let mut best = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, grid));
    let mut row = 0u32;
    while row < typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, grid)) {
        let rows = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, grid));
        let largest = typed_call!(crate::interface::FAMILY, 0x0076_ae90, crate::interface::menu_selection::count_row_positions(e, Ptr::new(rows.wrapping_add(8 * row))); inline);
        if largest == smallest {
            let mut deepest = 0u32;
            let mut value = 0u32;
            while value < typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, grid)) {
                deepest = e.with_stack(0x20, |e, positions| {
                    let rows = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, grid));
                    let count = {let parameters=args![Ptr::<()>::new(rows.wrapping_add(8 * row)),
                        value as i32,
                        positions]; e.inline_helper().call(0x0076_ae30,&parameters).u8()};
                    if count != smallest {
                        return deepest;
                    }
                    e.with_stack(8, |e, sub_grid| {
                        typed_call!(crate::interface::FAMILY, 0x0076_af90, crate::interface::menu_selection::permute_grid(e, grid, sub_grid, positions, smallest); inline);
                        let measure = typed_call!(crate::interface::FAMILY, 0x0076_9520, crate::interface::menu_selection::measure_grid(e, this, sub_grid); inline);
                        let deeper = engine_core::typed_call!(crate::magic::FAMILY, 0x0040_3940, crate::magic::methods::object_get(e, crate::word_as(deepest), crate::word_as(measure)));
                        engine_core::typed_call!(crate::interface::FAMILY, 0x0076_87d0, crate::interface::methods::hacking_menu_grid_grid(e, crate::word_as(sub_grid)));
                        deeper
                    })
                });
                value += 1;
            }
            if deepest != 0 {
                best = engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_f5a0,
                    crate::extra_data::arrays::min_word(
                        e,
                        crate::word_as(best),
                        crate::word_as(deepest)
                    )
                );
            }
            if best <= 2 {
                return best + 1;
            }
        }
        row += 1;
    }
    best + 1
}

// Typed from 00769700
pub fn terminal_get_char_hit(e: &mut Engine, this: Ptr<HackingMenu>) -> i32 {
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    let cursor = if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    ) {
        e.get(this, HackingMenu::iCursorX)
    } else {
        let manager = e.global::<u32>(INTERFACE_MANAGER);
        let position = if engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_79f0,
            crate::interface::interface_cpp_p2::fn_007079f0(e, crate::word_as(manager))
        ) {
            let manager = e.global::<u32>(INTERFACE_MANAGER);
            x87_store32({
                let parameters = args![Ptr::<()>::new(manager)];
                e.inline_helper().call(0x0076_97f0, &parameters).f64()
            })
        } else {
            let manager = e.global::<u32>(INTERFACE_MANAGER);
            let position = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0074_7d00,
                crate::interface::caravan_menu::fn_00747d00(e, crate::word_as(manager))
            );
            x87_store32(f64::from(position))
        };
        ftol(e, x87_load32(position))
    };
    let tile = e
        .mem
        .u32(e.global::<u32>(INTERFACE_MANAGER).wrapping_add(0xcc));
    let screen_x = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_13d0, crate::dispatch::tile::absolute_x(e, crate::word_as(tile)); registers tile).f64();
    let left = ftol(e, screen_x);
    let tile = e
        .mem
        .u32(e.global::<u32>(INTERFACE_MANAGER).wrapping_add(0xcc));
    let width = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(TRAIT_WIDTH)); registers tile, TRAIT_WIDTH).f64();
    let one = e.mem.f64(ONE_DOUBLE);
    let right = ftol(e, x87_sub(x87_add(width, f64::from(left)), one));
    if left > cursor || cursor > right {
        -1
    } else {
        cursor.wrapping_sub(left) / 0x11
    }
}

// Typed from 00769830
pub fn terminal_do_intro(e: &mut Engine, this: Ptr<HackingMenu>) {
    let base = this.addr();
    let mut i = 0i32;
    while i < 0xe {
        let now = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_7fe0,
            crate::game_update::readers::ticks(e)
        );
        let visible = u32::from(now <= e.global::<u32>(RETRY_TIME));
        let first = e.mem.u32(base + IO_LINES);
        let tile = e.mem.u32(first.wrapping_add(0x2c));
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(TRAIT_VISIBLE),
                crate::word_as(visible)
            )
        );
        let line_address = base + IO_LINES + 4 * i as u32;
        let line = e.mem.u32(line_address);
        if line == 0
            || (engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0075_9d80,
                crate::interface::fields::computersmenu_read_u8_at_29(e, crate::word_as(line))
            ) != 0)
        {
            i += 1;
            continue;
        }
        if e.mem.u32(e.mem.u32(line_address) + 0x30) != 0 {
            let prompt = e.mem.u32(e.mem.u32(line_address) + 0x30);
            if !engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1230,
                crate::dispatch::tile::is_true(
                    e,
                    crate::word_as(prompt),
                    crate::word_as(TRAIT_VISIBLE)
                )
            ) {
                let prompt = e.mem.u32(e.mem.u32(line_address) + 0x30);
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0070_0320,
                    crate::dispatch::tile::set_int(
                        e,
                        crate::word_as(prompt),
                        crate::word_as(TRAIT_VISIBLE),
                        crate::word_as(1u32)
                    )
                );
                let now = engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_7fe0,
                    crate::game_update::readers::ticks(e)
                );
                e.set_global(INTRO_NEXT_TIME, now.wrapping_add(0x3e8));
            }
            let now = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_7fe0,
                crate::game_update::readers::ticks(e)
            );
            if now > e.global::<u32>(INTRO_NEXT_TIME) {
                let tile = e.mem.u32(e.mem.u32(line_address) + 0x2c);
                let text = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_11f0,
                    crate::dispatch::tile::get_string(
                        e,
                        crate::word_as(tile),
                        crate::word_as(TRAIT_STRING)
                    )
                )
                .addr();
                let before = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0044_a670,
                    crate::forms::debug_string::text_length(e, crate::word_as(text))
                );
                let line = e.mem.u32(line_address);
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x006f_fea0,
                    super::records::update_text(e, crate::word_as(line))
                );
                let tile = e.mem.u32(e.mem.u32(line_address) + 0x2c);
                let text = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_11f0,
                    crate::dispatch::tile::get_string(
                        e,
                        crate::word_as(tile),
                        crate::word_as(TRAIT_STRING)
                    )
                )
                .addr();
                let after = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0044_a670,
                    crate::forms::debug_string::text_length(e, crate::word_as(text))
                );
                let mut k = 0u32;
                while k < after.wrapping_sub(before) {
                    let guard = e.global::<u32>(TYPING_SPACING_INITIALIZED);
                    if guard & 1 == 0 {
                        e.set_global(TYPING_SPACING_INITIALIZED, guard | 1);
                        let spacing = typing_spacing(e);
                        e.set_global(TYPING_SPACING, spacing);
                    }
                    let spacing = e.global::<u32>(TYPING_SPACING);
                    let delay = k.wrapping_mul(spacing) / after.wrapping_sub(before);
                    e.with_stack(0xc, |e, handle| {
                        let manager = engine_core::typed_call!(
                            crate::audio::FAMILY,
                            0x00ad_9060,
                            crate::audio::bsaudiomanager::bs_audio_manager_q_instance(e)
                        )
                        .addr();
                        let found = engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ae_5680, crate::bs_audio::bsaudiomanager::bs_audio_manager_get_sound_handle_by_name(e,crate::word_as(manager),crate::word_as(handle),crate::word_as(TYPING_SOUND),crate::word_as(0x121u32)); registers manager, handle, TYPING_SOUND, 0x121u32)
                            .u32();
                        engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8870, crate::bs_audio::handle::play_after(e,crate::word_as(found),crate::word_as(delay),crate::word_as(0u32)));
                        engine_core::typed_call!(
                            crate::dispatch::FAMILY,
                            0x0048_3710,
                            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
                        );
                    });
                    k += 1;
                }
                let line = e.mem.u32(line_address);
                if (engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0075_9d80,
                    crate::interface::fields::computersmenu_read_u8_at_29(e, crate::word_as(line))
                ) != 0)
                {
                    engine_core::typed_call!(
                        crate::bs_audio::FAMILY,
                        0x00ad_8830,
                        crate::bs_audio::handle::play(
                            e,
                            crate::word_as(base + SOUNDS + 0x30),
                            crate::word_as(0u32)
                        )
                    );
                    let now = engine_core::typed_call!(
                        crate::game_update::FAMILY,
                        0x0045_7fe0,
                        crate::game_update::readers::ticks(e)
                    );
                    e.set_global(INTRO_NEXT_TIME, now.wrapping_add(0x1f4));
                }
            }
        } else {
            let now = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_7fe0,
                crate::game_update::readers::ticks(e)
            );
            if now > e.global::<u32>(INTRO_NEXT_TIME) {
                let line = e.mem.u32(line_address);
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x006f_fea0,
                    super::records::update_text(e, crate::word_as(line))
                );
                engine_core::typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8830,
                    crate::bs_audio::handle::play(
                        e,
                        crate::word_as(base + SOUNDS + 0x24),
                        crate::word_as(0u32)
                    )
                );
            }
        }
        let line = e.mem.u32(line_address);
        typed_call!(crate::interface::FAMILY, 0x0076_ac10, crate::interface::menu_selection::terminal_update_scrolling_cursor(e, this, Ptr::new(line)); inline);
        break;
    }
    if i == 0xe {
        let now = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_7fe0,
            crate::game_update::readers::ticks(e)
        );
        if now > e.global::<u32>(INTRO_NEXT_TIME) {
            typed_call!(crate::interface::FAMILY, 0x0076_8aa0, crate::interface::menu_selection::terminal_make_password_file(e, this); inline);
        }
    }
}

// Typed from 00769b50
pub fn highlight_hovered_word(e: &mut Engine, this: Ptr<HackingMenu>) {
    let base = this.addr();
    let selected = |e: &Engine| {
        let manager = e.global::<u32>(INTERFACE_MANAGER);
        e.mem.u32(manager.wrapping_add(0xcc))
    };
    let mut hit = typed_call!(crate::interface::FAMILY, 0x0076_9700, crate::interface::menu_selection::terminal_get_char_hit(e, this); inline).wrapping_sub(7);
    let unchanged = hit == e.get(this, HackingMenu::iLastOffset)
        && selected(e) == e.get(this, HackingMenu::pLastTarget);
    if unchanged || (hit < 0 && e.get(this, HackingMenu::iLastOffset) < 0) {
        return;
    }
    e.set(this, HackingMenu::iLastOffset, hit);
    let target = selected(e);
    e.set(this, HackingMenu::pLastTarget, target);
    if hit < 0 {
        {
            let parameters = args![this];
            e.inline_helper().call(0x0076_8020, &parameters);
        };
        e.set(this, HackingMenu::bSuppressEntry, false);
        return;
    }
    if e.get(this, HackingMenu::bSuppressEntry) {
        {
            let parameters = args![this];
            e.inline_helper().call(0x0076_8020, &parameters);
        };
        let tile = selected(e);
        let text = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11f0,
            crate::dispatch::tile::get_string(
                e,
                crate::word_as(tile),
                crate::word_as(TRAIT_STRING)
            )
        )
        .addr();
        let character = e.mem.i8(text.wrapping_add(hit as u32).wrapping_add(7));
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_86e1,
            crate::crt::misc5::isalpha(e, crate::word_as(i32::from(character)))
        ))
        .i32()
            == 0
        {
            e.set(this, HackingMenu::bSuppressEntry, false);
            e.set(this, HackingMenu::pLastTarget, 0);
        }
        return;
    }
    let tile = selected(e);
    let row = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0x1004u32)); registers tile, 0x1004u32).f64();
    let rows = x87_mul(row, e.mem.f64(ROWS_PER_COLUMN));
    let tile = selected(e);
    let column = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfacu32)); registers tile, 0xfacu32).f64();
    let cell = x87_mul(x87_add(column, rows), e.mem.f64(CHARACTERS_PER_ROW));
    let position = super::bits(super::low_dword_signed(engine_core::x87::fistp_chop64(
        x87_add(cell, f64::from(hit)),
    )));
    let mut node = base + WORD_LIST;
    let mut k = 0u32;
    while k < e.get(this, HackingMenu::iWordsHave) {
        let positions = e.get(this, HackingMenu::iBufferPos);
        let start = e.mem.u32(positions.wrapping_add(4 * k));
        if position >= start && position < start.wrapping_add(e.get(this, HackingMenu::iWordLength))
        {
            break;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        k += 1;
    }
    e.with_stack(0x20, |e, buffer| {
        engine_core::typed_call!(crate::crt::FAMILY, 0x0040_3d30, crate::crt::mem::memset_wrapper(e, crate::word_as(buffer), crate::word_as(0u32), 0x20u32));
        if node != 0 {
            let length = e.get(this, HackingMenu::iWordLength);
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let word = e.mem.u32(item);
            engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1460, crate::crt::mem::memcpy_wrapper(e, crate::word_as(buffer), crate::word_as(word), crate::word_as(length)));
        } else {
            let found = e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), position);
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x0049_c680, crate::dispatch::refs::list_find(e, crate::word_as(base + USED_BONUSES), crate::word_as(slot), 0u32))
            });
            let tile = selected(e);
            let text = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11f0, crate::dispatch::tile::get_string(e, crate::word_as(tile), crate::word_as(TRAIT_STRING))).addr();
            let column = typed_call!(crate::interface::FAMILY, 0x0076_9700, crate::interface::menu_selection::terminal_get_char_hit(e, this); inline) as u32;
            if found == 0 {
                {let parameters=args![Ptr::<()>::new(base),
                    buffer.addr(),
                    text.wrapping_add(column)]; e.inline_helper().call(0x0076_a670,&parameters);};
            } else {
                let character = e.mem.u8(text.wrapping_add(column));
                e.mem.set_u8(buffer.addr(), character);
            }
        }
        if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0076_a3d0, crate::dispatch::forward::hackingmenu_forward_2(e, crate::word_as(Ptr::<()>::new(base + ENTRY_TEXT)), crate::word_as(buffer)))
        {
            engine_core::typed_call!(crate::interface::FAMILY, 0x0075_9f20, crate::interface::operations::animating_text_reset_buffer(e, crate::word_as(base + ENTRY_TEXT), crate::word_as(buffer)));
            let mut sound = SOUNDS_TO_PLAY;
            while sound != 0 {
                let handle = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, sound));
                if !e
                    .call(
                        0x0076_a3b0,
                        &engine_core::args![Ptr::<()>::new(handle), u32::MAX],
                    )
                    .bool()
                {
                    break;
                }
                let handle = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, sound));
                engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8d10, crate::bs_audio::handle::release(e,crate::word_as(handle)));
                sound = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
            }
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0076_b7a0,
                crate::dispatch::unplaced_a_011::chain_node_clear(e, Ptr::new(SOUNDS_TO_PLAY))
            );
            let mut left = engine_core::typed_call!(crate::forms::FAMILY, 0x0044_a670, crate::forms::debug_string::text_length(e, crate::word_as(buffer)));
            loop {
                let before = left;
                left = left.wrapping_sub(1);
                if before == 0 {
                    break;
                }
                e.with_stack(0xc, |e, handle| {
                    let manager = engine_core::typed_call!(crate::audio::FAMILY, 0x00ad_9060, crate::audio::bsaudiomanager::bs_audio_manager_q_instance(e)).addr();
                    engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ae_5680, crate::bs_audio::bsaudiomanager::bs_audio_manager_get_sound_handle_by_name(e,crate::word_as(manager),crate::word_as(handle),crate::word_as(TYPING_SOUND),crate::word_as(0x121u32)));
                    engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x0076_b6a0,
                        crate::dispatch::unplaced_a_011::hacking_chain_push_and_assign(
                            e,
                            Ptr::new(SOUNDS_TO_PLAY),
                            crate::word_as(handle)
                        )
                    );
                    if left != 0 {
                        let interval = engine_core::typed_call!(crate::facegen::FAMILY, 0x0044_edb0, crate::facegen::keyframe::word_at_10(e, crate::word_as(base + ENTRY_TEXT)));
                        let delay = x87_mul(
                            f64::from(interval.wrapping_mul(left)),
                            e.mem.f64(TYPING_SOUND_SCALE),
                        );
                        let delay = ftol(e, delay);
                        engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8870, crate::bs_audio::handle::play_after(e,crate::word_as(handle),crate::word_as(delay),crate::word_as(0u32)));
                    } else {
                        engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8830, crate::bs_audio::handle::play(e,crate::word_as(handle),crate::word_as(0u32)));
                    }
                    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0048_3710, crate::dispatch::refs::nothing_1(e, crate::word_as(handle)));
                });
            }
        }
        let mut done = false;
        hit = typed_call!(crate::interface::FAMILY, 0x0076_9700, crate::interface::menu_selection::terminal_get_char_hit(e, this); inline);
        if node != 0 {
            let tile = selected(e);
            let text = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11f0, crate::dispatch::tile::get_string(e, crate::word_as(tile), crate::word_as(TRAIT_STRING))).addr();
            loop {
                let character = e.mem.i8(text.wrapping_add(hit as u32).wrapping_sub(1));
                if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_86e1, crate::crt::misc5::isalpha(e, crate::word_as(i32::from(character))))).i32() == 0 {
                    break;
                }
                hit = hit.wrapping_sub(1);
            }
            let mut i = 1u32;
            while !done && i < e.get(this, HackingMenu::iWordLength) {
                let tile = selected(e);
                let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(TRAIT_X)); registers tile, TRAIT_X).f64();
                let mut x = ftol(e, value);
                let tile = selected(e);
                let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(TRAIT_Y)); registers tile, TRAIT_Y).f64();
                let mut y = ftol(e, value);
                let mut second_x = x.wrapping_add(0x77);
                let mut second_y = y;
                let character = e.mem.i8(text.wrapping_add(hit as u32).wrapping_add(i));
                if character == 0 {
                    done = true;
                    x = hit.wrapping_mul(0x11).wrapping_add(x);
                    let tile = selected(e);
                    let column = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfacu32)); registers tile, 0xfacu32).f64();
                    let next = x87_add(column, e.mem.f64(ONE_DOUBLE));

                    if next < e.mem.f64(ROWS_PER_COLUMN) {
                        let tile = selected(e);
                        let height = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfb0u32)); registers tile, 0xfb0u32).f64();
                        second_y = ftol(e, height).wrapping_add(second_y);
                    } else {
                        let tile = selected(e);
                        let row = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0x1004u32)); registers tile, 0x1004u32).f64();
                        let row = super::bits(super::low_dword_signed(engine_core::x87::fistp_chop64(row)));
                        let other = typed_call!(crate::interface::FAMILY, 0x0076_7bb0, crate::interface::menu_selection::terminal_find_tile(e, this, 0, row.wrapping_add(1)); inline);
                        let left = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(other), crate::word_as(TRAIT_X)); registers other, TRAIT_X).f64();
                        second_x = ftol(e, x87_add(left, e.mem.f64(SECOND_COLUMN_OFFSET)));
                        let top = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(other), crate::word_as(TRAIT_Y)); registers other, TRAIT_Y).f64();
                        second_y = ftol(e, top);
                    }
                } else if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_86e1, crate::crt::misc5::isalpha(e, crate::word_as(i32::from(character))))).i32() == 0 {
                    done = true;
                    i = e.get(this, HackingMenu::iWordLength).wrapping_sub(i);
                    let width = 0x13u32.wrapping_sub(i).wrapping_mul(0x11);
                    let tile = selected(e);
                    let column = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfacu32)); registers tile, 0xfacu32).f64();

                    if column != e.mem.f64(ZERO_DOUBLE) {
                        x = (width as i32).wrapping_add(x);
                        let tile = selected(e);
                        let height = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfb0u32)); registers tile, 0xfb0u32).f64();
                        y = y.wrapping_sub(ftol(e, height));
                    } else {
                        let tile = selected(e);
                        let row = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0x1004u32)); registers tile, 0x1004u32).f64();
                        let row = super::bits(super::low_dword_signed(engine_core::x87::fistp_chop64(row)));
                        let other = typed_call!(crate::interface::FAMILY, 0x0076_7bb0, crate::interface::menu_selection::terminal_find_tile(e, this, 0x10, row.wrapping_sub(1)); inline);
                        let left = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(other), crate::word_as(TRAIT_X)); registers other, TRAIT_X).f64();
                        x = ftol(e, x87_add(left, f64::from(width)));
                        let top = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(other), crate::word_as(TRAIT_Y)); registers other, TRAIT_Y).f64();
                        y = ftol(e, top);
                    }
                }
                if done {
                    let file = hacking_tile(e, base, 2);
                    let split = buffer.addr().wrapping_add(i);
                    let saved = e.mem.u8(split);
                    e.mem.set_u8(split, 0);
                    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(file), crate::word_as(0x1004u32), crate::word_as(buffer), 1u8); words file, 0x1004u32, buffer, 1u32);
                    let file = hacking_tile(e, base, 2);
                    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0070_0320, crate::dispatch::tile::set_int(e, crate::word_as(file), crate::word_as(0x1005u32), crate::word_as(x)));
                    let file = hacking_tile(e, base, 2);
                    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0070_0320, crate::dispatch::tile::set_int(e, crate::word_as(file), crate::word_as(0x1006u32), crate::word_as(y)));
                    e.mem.set_u8(split, saved);
                    let file = hacking_tile(e, base, 2);
                    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(file), crate::word_as(0x1007u32), crate::word_as(split), 1u8); words file, 0x1007u32, split, 1u32);
                    let file = hacking_tile(e, base, 2);
                    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0070_0320, crate::dispatch::tile::set_int(e, crate::word_as(file), crate::word_as(0x1008u32), crate::word_as(second_x)));
                    let file = hacking_tile(e, base, 2);
                    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0070_0320, crate::dispatch::tile::set_int(e, crate::word_as(file), crate::word_as(0x1009u32), crate::word_as(second_y)));
                }
                i = i.wrapping_add(1);
            }
        }
        if !done {
            let file = hacking_tile(e, base, 2);
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(file), crate::word_as(0x1004u32), crate::word_as(buffer), 1u8); words file, 0x1004u32, buffer, 1u32);

            let tile = selected(e);
            let left = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(TRAIT_X)); registers tile, TRAIT_X).f64();
            let x = x87_store32(x87_add(left, f64::from(hit.wrapping_mul(0x11))));
            let file = hacking_tile(e, base, 2);
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(file), crate::word_as(0x1005u32), crate::word_as(x), 1u8); words file, 0x1005u32, x, 1u32);
            let tile = selected(e);
            let top = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(TRAIT_Y)); registers tile, TRAIT_Y).f64();
            let file = hacking_tile(e, base, 2);
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(file), crate::word_as(0x1006u32), crate::word_as(x87_store32(top)), 1u8); words file, 0x1006u32, x87_store32(top), 1u32);
            let file = hacking_tile(e, base, 2);
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x0070_0320, crate::dispatch::tile::set_int(e, crate::word_as(file), crate::word_as(0x1008u32), crate::word_as(-1i32)));
        }
    });
}

// Typed from 0076a3f0
pub fn terminal_do_shutdown(e: &mut Engine, this: Ptr<HackingMenu>) {
    let base = this.addr();
    let now = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_7fe0,
        crate::game_update::readers::ticks(e)
    );
    if now > e.get(this, HackingMenu::dwAccessTime) {
        let steps = if e.get(this, HackingMenu::dwAccessTime) != 0 {
            let now = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_7fe0,
                crate::game_update::readers::ticks(e)
            );
            now.wrapping_sub(e.get(this, HackingMenu::dwAccessTime)) / 0x32 + 1
        } else {
            1
        };
        let menu_tile = e.mem.u32(base + 4);

        let current = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(menu_tile), crate::word_as(0x1005u32)); registers menu_tile, 0x1005u32).f64();
        let distance = (e.get(this, HackingMenu::iYInterval) as u32).wrapping_mul(steps);
        let value = x87_store32(x87_add(current, f64::from(distance)));
        let menu_tile = e.mem.u32(base + 4);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(menu_tile), crate::word_as(0x1005u32), crate::word_as(value), 1u8); words menu_tile, 0x1005u32, value, 1u32);
        let now = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_7fe0,
            crate::game_update::readers::ticks(e)
        );
        e.set(this, HackingMenu::dwAccessTime, now.wrapping_add(0x32));
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(
                e,
                crate::word_as(base + SOUNDS + 0x24),
                crate::word_as(0u32)
            )
        );
    }
    let entry = hacking_tile(e, base, 5);
    let position = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1440, crate::dispatch::tile::absolute_y(e, crate::word_as(entry)); registers entry).f64();
    let entry = hacking_tile(e, base, 5);
    let height = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(entry), crate::word_as(0xfb0u32)); registers entry, 0xfb0u32).f64();
    let total = x87_add(height, position);

    if total < e.mem.f64(ZERO_DOUBLE) {
        let menu_tile = e.mem.u32(base + 4);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(menu_tile),
                crate::word_as(0x1006u32),
                crate::word_as(1u32)
            )
        );
        e.set(this, HackingMenu::eStage, 4);
    }
}

// Typed from 0076a730
pub fn remove_dud(e: &mut Engine, this: Ptr<HackingMenu>) {
    let base = this.addr();
    let (index, node) = loop {
        let count = e.get(this, HackingMenu::iWordsHave);
        let index = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005a_00a0,
            crate::scripts::conditions::fn_005a00a0(e, crate::word_as(count))
        );
        let mut steps = index;
        let mut node = base + WORD_LIST;
        loop {
            let left = steps;
            steps = steps.wrapping_sub(1);
            if left == 0 {
                break;
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        let password = e.get(this, HackingMenu::pPassword);
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let word = e.mem.u32(item);
        if engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_8b20,
            crate::dispatch::forward::forward_strcmp(
                e,
                crate::word_as(word),
                crate::word_as(password)
            )
        ) != 0
        {
            break (index, node);
        }
    };
    let positions = e.get(this, HackingMenu::iBufferPos);
    let mut column = e.mem.u32(positions.wrapping_add(4 * index));
    let mut line = 4u32;
    while column > 0xc {
        column -= 0xc;
        line += 1;
    }
    let mut written = 0u32;
    e.with_stack(0x14, |e, buffer| {
        let line_object = e.mem.u32(base + IO_LINES + 4 * line);
        let tile = e.mem.u32(line_object.wrapping_add(0x2c));
        line += 1;
        let text = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11f0, crate::dispatch::tile::get_string(e, crate::word_as(tile), crate::word_as(TRAIT_STRING))).addr();
        engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1460, crate::crt::mem::memcpy_wrapper(e, crate::word_as(buffer), crate::word_as(text), 0x14u32));
        while written < e.get(this, HackingMenu::iWordLength) && column < 0xc {
            e.mem.set_u8(buffer.addr().wrapping_add(column + 7), b'.');
            column += 1;
            written += 1;
        }
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(TRAIT_STRING), crate::word_as(buffer), 1u8); words tile, TRAIT_STRING, buffer, 1u32);
        let next_address = base.wrapping_add(IO_LINES + 4 * line);
        let next = e.mem.u32(next_address);
        if next == 0 || e.mem.u32(next.wrapping_add(0x2c)) == 0 {
            return;
        }
        let next_tile = e.mem.u32(e.mem.u32(next_address).wrapping_add(0x2c));
        if !engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1230, crate::dispatch::tile::is_true(e, crate::word_as(next_tile), crate::word_as(0xfafu32)))
            || written >= e.get(this, HackingMenu::iWordLength)
        {
            return;
        }
        let mut column = 0u32;
        let tile = e.mem.u32(e.mem.u32(next_address).wrapping_add(0x2c));
        let text = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11f0, crate::dispatch::tile::get_string(e, crate::word_as(tile), crate::word_as(TRAIT_STRING))).addr();
        engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1460, crate::crt::mem::memcpy_wrapper(e, crate::word_as(buffer), crate::word_as(text), 0x14u32));
        loop {
            let before = written;
            written = written.wrapping_add(1);
            if before >= e.get(this, HackingMenu::iWordLength) {
                break;
            }

            e.mem.set_u8(buffer.addr().wrapping_add(column + 7), b'.');
            column += 1;
        }
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(TRAIT_STRING), crate::word_as(buffer), 1u8); words tile, TRAIT_STRING, buffer, 1u32);
    });
    let mut i = index;
    while i < e.get(this, HackingMenu::iWordsHave).wrapping_sub(1) {
        let positions = e.get(this, HackingMenu::iBufferPos);
        let next = e.mem.u32(positions.wrapping_add(4 * i + 4));
        e.mem.set_u32(positions.wrapping_add(4 * i), next);
        i += 1;
    }
    let positions = e.get(this, HackingMenu::iBufferPos);
    e.mem.set_u32(positions.wrapping_add(4 * i), 0x198);
    let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    let word = e.mem.u32(item);
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(word))
    );
    let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0090_5330,
        crate::ai::combat_behavior::remove_list_item_by_pointer(
            e,
            crate::word_as(base + WORD_LIST),
            crate::word_as(item)
        )
    );
    let count = e.get(this, HackingMenu::iWordsHave);
    e.set(this, HackingMenu::iWordsHave, count.wrapping_sub(1));
}

// Typed from 0076a9d0
pub fn terminal_flash_cursor(e: &mut Engine, this: Ptr<HackingMenu>) {
    let base = this.addr();
    let guard = e.global::<u32>(FLASH_PERIOD_INITIALIZED);
    if guard & 1 == 0 {
        e.set_global(FLASH_PERIOD_INITIALIZED, guard | 1);
        let trait_id = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_0940,
                crate::dispatch::tile_graph::add_user_trait(
                    e,
                    crate::word_as(FLASH_PERIOD_TRAIT_NAME),
                    crate::word_as(-1i32)
                )
            )
            .to_ne_bytes(),
        );
        let cursor = hacking_tile(e, base, 4);
        let period = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(cursor), crate::word_as(trait_id)); registers cursor, trait_id).f64();
        e.set_global(FLASH_PERIOD, x87_store32(period));
    }
    if e.get(this, HackingMenu::eStage) == 4 {
        let menu_tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
        if engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1230,
            crate::dispatch::tile::is_true(e, crate::word_as(menu_tile), crate::word_as(0x1006u32))
        ) {
            return;
        }
    }
    let now = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_7fe0,
        crate::game_update::readers::ticks(e)
    );
    if now > e.global::<u32>(NEXT_FLASH_TIME) && e.get(this, HackingMenu::pCursorVis) != 0 {
        let value = e.get(this, HackingMenu::pCursorVis);
        let current = x87_load32(e.mem.u32(value + 8));

        let next = if current == e.mem.f64(ONE_DOUBLE) {
            0.0f32
        } else {
            1.0f32
        };
        let value = e.get(this, HackingMenu::pCursorVis);
        e.call(TILE_VALUE_SET_FLOAT, &args![value, next.to_bits(), 1u32]);
        let now = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_7fe0,
            crate::game_update::readers::ticks(e)
        );
        let period = x87_m32(e.global::<u32>(FLASH_PERIOD));
        let next_time = engine_core::x87::fistp_chop64(x87_add(f64::from(now), period));
        e.set_global(
            NEXT_FLASH_TIME,
            super::bits(super::low_dword_signed(next_time)),
        );
    } else if e.get(this, HackingMenu::pCursorVis) == 0 {
        let cursor = hacking_tile(e, base, 4);
        let value = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0e90,
            crate::dispatch::tile::get_value_q(
                e,
                crate::word_as(cursor),
                crate::word_as(TRAIT_VISIBLE)
            )
        )
        .addr();
        e.set(this, HackingMenu::pCursorVis, value);
    }
}

// Typed from 0076ac10
pub fn terminal_update_scrolling_cursor(e: &mut Engine, this: Ptr<HackingMenu>, line: Ptr) {
    let base = this.addr();
    if line.addr() == 0 || e.mem.u32(line.addr() + 0x2c) == 0 {
        return;
    }
    let text_tile = e.mem.u32(line.addr() + 0x2c);
    let text = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11f0,
        crate::dispatch::tile::get_string(
            e,
            crate::word_as(text_tile),
            crate::word_as(TRAIT_STRING)
        )
    )
    .addr();
    let length = if text != 0 && e.mem.i8(text) != 0x20 {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0044_a670,
            crate::forms::debug_string::text_length(e, crate::word_as(text))
        ))
        .i32()
    } else {
        0
    };
    let text_tile = e.mem.u32(line.addr() + 0x2c);
    let left = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(text_tile), crate::word_as(TRAIT_X)); registers text_tile, TRAIT_X).f64();
    let mut x = ftol(e, x87_add(left, f64::from(length.wrapping_mul(0x11))));
    let text_tile = e.mem.u32(line.addr() + 0x2c);
    let top = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(text_tile), crate::word_as(TRAIT_Y)); registers text_tile, TRAIT_Y).f64();
    let mut y = ftol(e, top);
    let text_tile = e.mem.u32(line.addr() + 0x2c);
    let mut tile = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, text_tile));
    while tile != 0 {
        let cursor = hacking_tile(e, base, 4);
        if tile == typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, cursor)) {
            break;
        }
        let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(TRAIT_X)); registers tile, TRAIT_X).f64();
        x = ftol(e, value).wrapping_add(x);
        let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(TRAIT_Y)); registers tile, TRAIT_Y).f64();
        y = ftol(e, value).wrapping_add(y);
        tile = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, tile));
    }
    let cursor = hacking_tile(e, base, 4);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(cursor),
            crate::word_as(TRAIT_X),
            crate::word_as(x)
        )
    );
    let cursor = hacking_tile(e, base, 4);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(cursor),
            crate::word_as(TRAIT_Y),
            crate::word_as(y)
        )
    );
}

// Typed from 0076ae90
pub fn count_row_positions(e: &mut Engine, this: Ptr) -> u8 {
    let mut counts = [0u8; 0x20];
    let mut i = 0u32;
    while i < e.mem.u32(this.addr() + 4) {
        let data = e.mem.u32(this.addr());
        let value = e.mem.u8(data.wrapping_add(i));
        if value < 0x20 {
            counts[value as usize] = counts[value as usize].wrapping_add(1);
        }
        i += 1;
    }
    let mut largest = 0u8;
    for count in counts {
        largest = e
            .call(0x0076_af60, &engine_core::args![largest, count])
            .u8();
    }
    largest
}

// Typed from 0076af90
pub fn permute_grid(e: &mut Engine, this: Ptr, result: Ptr, order: Ptr, size: u8) -> Ptr {
    e.with_stack(8, |e, grid| {
        typed_call!(crate::interface::FAMILY, 0x0076_8810, crate::interface::menu_selection::construct_grid(e, grid, u32::from(size)); inline);
        for i in 0..i32::from(size) {
            for j in 0..i32::from(size) {
                let row_index = e.mem.u8(order.addr().wrapping_add(i as u32));
                let rows = e.mem.u32(this.addr());
                let source_row = rows.wrapping_add(8 * u32::from(row_index));
                let source = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, source_row));
                let column = e.mem.u8(order.addr().wrapping_add(j as u32));
                let target_rows = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, grid));
                let target_row = target_rows.wrapping_add(8 * i as u32);
                let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, target_row));
                let value = e.mem.u8(source.wrapping_add(u32::from(column)));
                e.mem.set_u8(target.wrapping_add(j as u32), value);
            }
        }
        engine_core::typed_call!(crate::interface::FAMILY, 0x0076_b090, crate::interface::operations::hacking_menu_grid_grid(e, crate::word_as(result), crate::word_as(grid)));
        engine_core::typed_call!(crate::interface::FAMILY, 0x0076_87d0, crate::interface::methods::hacking_menu_grid_grid(e, crate::word_as(grid)));
    });
    result
}

// Typed from 0076b0c0
pub fn copy_grid(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let base = this.addr();
    let size = e.mem.u32(source.addr() + 4);
    e.mem.set_u32(base + 4, size);
    let old = e.mem.u32(base);
    if old != 0 {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_21b0,
            crate::interface::interface_ranges::fn_007021b0(e, crate::word_as(old), 3u32)
        );
    }
    let rows = new_grid_rows(e, size);
    e.mem.set_u32(base, rows);
    let mut i = 0u32;
    while i < e.mem.u32(base + 4) {
        let source_row = e.mem.u32(source.addr()).wrapping_add(8 * i);
        let row = e.mem.u32(base).wrapping_add(8 * i);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0076_b200,
            crate::interface::operations::hackingmenu_grid_row(
                e,
                crate::word_as(Ptr::<()>::new(row)),
                crate::word_as(Ptr::<()>::new(source_row))
            )
        );
        i += 1;
    }
    this
}

// Typed from 0076b2a0
pub fn destroy_word_list(e: &mut Engine, this: Ptr) {
    while e.mem.u32(this.addr()) != 0 {
        let word = e.mem.u32(this.addr());
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(word))
        );
        engine_core::typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(this))
        );
    }
}

// Typed from 0076b300
pub fn construct_terminal_io(
    e: &mut Engine,
    this: Ptr,
    text: u32,
    parent: u32,
    template: u32,
    y: i32,
    kind: u8,
) -> Ptr {
    let base = this.addr();
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_9eb0,
        crate::interface::interface_ranges::fn_00759eb0(
            e,
            crate::word_as(this),
            crate::word_as(text)
        )
    );
    e.mem.set_u32(base + 0x30, 0);
    e.mem.set_u32(base + 0x2c, 0);
    if me_hacking(e) == 0 {
        return this;
    }

    let value = e.with_stack(0xc, |e, values| {
        for (i, setting) in LINE_INTERVAL_SETTINGS.into_iter().enumerate() {
            let word = engine_core::typed_call!(
                crate::multibound::FAMILY,
                0x0043_d4d0,
                crate::multibound::getters::setting_value(e, crate::word_as(setting))
            );
            let word = e.mem.u32(word);
            e.mem.set_u32(values.addr() + 4 * super::word(i), word);
        }
        e.mem.u32(values.addr().wrapping_add(4 * u32::from(kind)))
    });
    let interval_bits = if value > 1 {
        let scale = e.mem.f64(INTERVAL_SCALE);
        let ratio = x87_store32(x87_div(scale, f64::from(value)));
        let clamped = e
            .call(ROUND_TO_MULTIPLE, &args![ratio, 1.0f32.to_bits()])
            .f64();
        x87_store32(clamped)
    } else {
        x87_quiet_bits(e.mem.u32(DEFAULT_INTERVAL))
    };
    let interval = super::bits(super::low_dword_signed(engine_core::x87::fistp_chop64(
        x87_load32(interval_bits),
    )));
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0076_6a10,
        crate::interface::lifecycle::animating_text_update_max_of_two(
            e,
            crate::word_as(this),
            crate::word_as(interval)
        )
    );
    let menu = me_hacking(e);
    let tile = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_ddb0,
        crate::dispatch::menu_archive::render_template(
            e,
            crate::word_as(menu),
            crate::word_as(parent),
            crate::word_as(template),
            Ptr::new(0)
        )
    )
    .addr();
    e.mem.set_u32(base + 0x2c, tile);
    if e.mem.u32(base + 0x2c) == 0 {
        return this;
    }
    let tile = e.mem.u32(base + 0x2c);
    let visible = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_0e90,
        crate::dispatch::tile::get_value_q(e, crate::word_as(tile), crate::word_as(TRAIT_VISIBLE))
    )
    .addr();
    let tile = e.mem.u32(base + 0x2c);
    let string = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_0f30,
        crate::dispatch::tile::get_value(e, crate::word_as(tile), crate::word_as(TRAIT_STRING))
    )
    .addr();
    engine_core::typed_call!(
        super::FAMILY,
        0x006f_fe80,
        super::unplaced_a_012::animating_text_set_pair(e, this.cast(), string, visible)
    );
    if kind == 1 {
        let menu = me_hacking(e);
        let intro = hacking_tile(e, menu, 0);
        let prompt = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_ddb0,
            crate::dispatch::menu_archive::render_template(
                e,
                crate::word_as(menu),
                crate::word_as(intro),
                crate::word_as(PROMPT_TEMPLATE),
                Ptr::new(0)
            )
        )
        .addr();
        e.mem.set_u32(base + 0x30, prompt);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(prompt), crate::word_as(TRAIT_STRING), crate::word_as(PROMPT_TEXT), 1u8); words prompt, TRAIT_STRING, PROMPT_TEXT, 1u32);
    }
    if y >= 0 {
        let tile = e.mem.u32(base + 0x2c);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(TRAIT_Y),
                crate::word_as(y)
            )
        );
        let menu_tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, me_hacking(e)));
        let left = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(menu_tile), crate::word_as(0x1007u32)); registers menu_tile, 0x1007u32).f64();
        let x = ftol(e, left);
        let prompt = e.mem.u32(base + 0x30);
        if prompt != 0 {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(prompt),
                    crate::word_as(TRAIT_X),
                    crate::word_as(x)
                )
            );
            let prompt = e.mem.u32(base + 0x30);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(prompt),
                    crate::word_as(TRAIT_Y),
                    crate::word_as(y)
                )
            );
            let width = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0044_a670,
                crate::forms::debug_string::text_length(e, crate::word_as(PROMPT_TEXT))
            ))
            .i32();
            let tile = e.mem.u32(base + 0x2c);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_5c60,
                crate::interface::interface_manager::fn_00715c60(
                    e,
                    crate::word_as(tile),
                    crate::word_as(TRAIT_X),
                    crate::word_as(width.wrapping_mul(0x11).wrapping_add(x))
                )
            );
        } else {
            let tile = e.mem.u32(base + 0x2c);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(tile),
                    crate::word_as(TRAIT_X),
                    crate::word_as(x)
                )
            );
        }
    }
    this
}

// Typed from 00784c80
pub fn advancement_create(e: &mut Engine) -> u32 {
    let old = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(LEVEL_UP_MENU_CLASS))
    );
    let interface = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    if old != 0 {
        e.vcall(old, 0, &args![1u32]);
    }
    let reader = engine_core::typed_call!(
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
            crate::word_as(reader),
            crate::word_as(LEVEL_UP_MENU_FILE)
        )
    )
    .addr();
    let menu = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3c90,
        crate::dispatch::tile_graph::get_menu(e, crate::word_as(tile))
    )
    .addr();
    e.mem.set_u32(LEVEL_UP_MENU_ME, menu);
    if level_up_me(e) != 0 {
        let me = level_up_me(e);
        let class = e.vcall(me, 0x34, &args![]).u32();
        if class
            == engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0078_5180,
                crate::interface::fields::levelupmenu_return_constant(e)
            )
        {
            let me = level_up_me(e);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_dc70,
                crate::dispatch::menu_archive::set_tile(
                    e,
                    crate::word_as(me),
                    crate::word_as(tile),
                    crate::word_as(0u32)
                );
                words me, tile, 0u32
            );
            let me = level_up_me(e);
            if !typed_call!(crate::interface::FAMILY, 0x0078_5190, crate::interface::menu_selection::has_advancement_tiles(e, Ptr::new(me)); inline)
            {
                e.call(LOG_MESSAGE, &args![LEVEL_UP_CREATE_FAILED]);
                return 0;
            }
            level_up_menu_create_body(e, tile);
            return tile;
        }
    }
    if level_up_me(e) != 0 {
        let me = level_up_me(e);
        if menu_root(e, me) != 0 {
            let me = level_up_me(e);
            if me != 0 {
                e.vcall(me, 0, &args![1u32]);
            }
        }
    }
    0
}

// Typed from 00785190
pub fn has_advancement_tiles(e: &mut Engine, this: Ptr) -> bool {
    (0..10).all(|index| e.mem.u32(this.addr() + MENU_TILES + 4 * index) != 0)
}

// Typed from 00785540
pub fn advancement_init_lists(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let mut sum = 0i32;
    let mut count = 0i32;
    let tile = menu_tile(e, base, 1);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_a0d0,
        crate::interface::methods::list_box_unsigned_int_initialize(
            e,
            crate::word_as(base + SKILLS_LIST),
            crate::word_as(tile),
            crate::word_as(SKILL_TEMPLATE_TEXT)
        )
    );
    let mut index = 0u32;
    loop {
        let total = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0066_ecf0,
            crate::forms::actorvalue::actor_value_get_section_count(e, 2u32)
        );
        if index >= total {
            break;
        }
        let value = e
            .call(ACTOR_VALUE_TO_INDEX, &args![2u32, index & 0xff])
            .u32();
        if !engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_6d70,
            crate::magic::effect_item_list::value_has_flag(e, crate::word_as(value), 0x2000u32)
        ) {
            let name = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0066_e950,
                crate::forms::actorvalue::actor_value_get_actor_value_name(
                    e,
                    crate::word_as(value)
                )
            );
            let item = e
                .call(
                    SKILL_LIST_ADD_ITEM,
                    &args![base + SKILLS_LIST, value, name, 0u32, 0u32],
                )
                .u32();
            let name = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0066_e950,
                crate::forms::actorvalue::actor_value_get_actor_value_name(
                    e,
                    crate::word_as(value)
                )
            );
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_7e10,
                crate::interface::interface_cpp_p2::fn_00707e10(
                    e,
                    crate::word_as(item),
                    crate::word_as(name)
                )
            );
            set_int(e, item, 0xfaa, 0xb);
            let added = e.mem.u32(UT_ADDED_VALUE);
            set_float(e, item, added, 0.0f32.to_bits());
            let current = player_actor_value(e, value);
            let base_trait = e.mem.u32(UT_BASE_VALUE);
            set_int(e, item, base_trait, current);
            let current = player_actor_value(e, value) as i32;
            sum = current.wrapping_add(sum);
            count = count.wrapping_add(1);
        }
        index = index.wrapping_add(1);
    }
    e.vcall(base + SKILLS_LIST, 0x20, &args![SKILL_LIST_COMPARE]);
    let max_points = e.mem.u32(base + MAX_POINTS);
    let left = count.wrapping_mul(100).wrapping_sub(sum);
    let low = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_8f20,
        crate::forms::methods::object_get_2(e, crate::word_as(max_points), crate::word_as(left))
    ))
    .u32();
    let points = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_7b70,
        crate::forms::methods::object_get_3(e, crate::word_as(low), crate::word_as(0u32))
    ))
    .u32();
    e.mem.set_u32(base + MAX_POINTS, points);
    let tile = menu_tile(e, base, 2);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_a0d0,
        crate::interface::methods::list_box_unsigned_int_initialize(
            e,
            crate::word_as(base + PERKS_LIST),
            crate::word_as(tile),
            crate::word_as(PERK_TEMPLATE_TEXT)
        )
    );
    e.with_stack(0x40, |e, buffer| {
        let mut node = base + AVAILABLE_PERKS;
        while node != 0 && dialog_node_item(e, node) != 0 {
            let perk = dialog_node_item(e, node);
            let rank = perk_rank(e, perk) as i32;
            let perk = dialog_node_item(e, node);
            let name = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0040_8da0, crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(perk + 0x18)));
            engine_core::typed_call!(crate::crt::FAMILY, 0x0040_6d30, crate::crt::game_wrappers::strcpy_s(e, crate::word_as(buffer), 0x40u32, crate::word_as(name)));
            if engine_core::typed_call!(crate::forms::FAMILY, 0x0044_a670, crate::forms::debug_string::text_length(e, crate::word_as(buffer))) == 0 {
                let unnamed = setting_string(e, UNNAMED_PERK_SETTING);
                engine_core::typed_call!(crate::crt::FAMILY, 0x0040_6d30, crate::crt::game_wrappers::strcpy_s(e, crate::word_as(buffer), 0x40u32, crate::word_as(unnamed)));
            }
            let perk = dialog_node_item(e, node);
            let ranks = engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_4ee0, crate::scripts::fields::tesscriptfunctions_read_u8_at_3a(e, crate::word_as(perk)); registers perk).u32() & 0xff;
            if ranks > 1 && rank > 0 {
                e.call(
                    PRINT_FORMATTED,
                    &args![
                        buffer,
                        0x40u32,
                        NAME_RANK_FORMAT,
                        buffer,
                        rank.wrapping_add(1) as u32
                    ],
                );
            }
            let perk = dialog_node_item(e, node);
            let item = typed_call!(crate::interface::FAMILY, 0x0078_6cf0, crate::interface::menu_selection::list_box_bgs_perk_add_item(e,
                Ptr::new(base + PERKS_LIST),
                perk,
                buffer.addr(),
                0,
                0); inline);
            set_int(e, item, 0xfaa, 0xc);
            let rank_trait = e.mem.u32(UT_RANK);
            set_int(e, item, rank_trait, rank.wrapping_add(1) as u32);
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    });
}

// Typed from 00785830
pub fn advancement_set_current_page(e: &mut Engine, this: Ptr, page: i32) {
    let base = this.addr();
    let wanted = f64::from(page);
    let end = advancement_text_to_trait(e, END_PAGE_TEXT);
    let root = menu_root(e, base);
    let last = get_float(e, root, end);
    if last < wanted {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0078_51d0,
            crate::interface::components::level_up_menu_close(e)
        );
        return;
    }
    e.mem.set_u32(base + CURRENT_PAGE, page as u32);
    let page_trait = e.mem.u32(UT_CURRENT_PAGE);
    let root = menu_root(e, base);
    set_int(e, root, page_trait, page as u32);
    let slot = base
        .wrapping_add(CURR_POINTS)
        .wrapping_add((page as u32).wrapping_mul(4));
    let points = e.mem.u32(slot);
    let points_trait = e.mem.u32(UT_CURR_POINTS);
    let root = menu_root(e, base);
    set_int(e, root, points_trait, points);
    let slot = base
        .wrapping_add(MAX_POINTS)
        .wrapping_add((page as u32).wrapping_mul(4));
    let points = e.mem.u32(slot);
    let max_trait = e.mem.u32(UT_MAX_POINTS);
    let root = menu_root(e, base);
    set_int(e, root, max_trait, points);
    typed_call!(crate::interface::FAMILY, 0x0078_5990, crate::interface::menu_selection::advancement_update_point_counter(e, this); inline);
    match e.mem.u32(base + CURRENT_PAGE) {
        0 => {
            for_each(e, base + SKILLS_LIST, SET_DISPLAY_STRING_CALLBACK);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0073_12e0,
                crate::interface::map_menu::list_box_bgs_note_save_list_state(
                    e,
                    crate::word_as(base + PERKS_LIST)
                )
            );
            typed_call!(crate::interface::FAMILY, 0x0078_6a50, crate::interface::menu_selection::restore_skill_focus(e, Ptr::new(base + SKILLS_LIST), 1); inline);
        }
        1 => {
            for_each(e, base + PERKS_LIST, TEXT_ALPHA_CALLBACK);
            e.vcall(base + PERKS_LIST, 0x20, &args![PERK_COMPARE]);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0073_12e0,
                crate::interface::map_menu::list_box_bgs_note_save_list_state(
                    e,
                    crate::word_as(base + SKILLS_LIST)
                )
            );
            typed_call!(crate::interface::FAMILY, 0x0078_7600, crate::interface::menu_selection::list_box_bgs_perk_restore_list_state(e, Ptr::new(base + PERKS_LIST), 1); inline);
        }
        _ => {}
    }
}

// Typed from 00785990
pub fn advancement_update_point_counter(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(0x4c, |e, locals| {
        let formats = locals.addr();
        let buffer = formats + 0xc;
        let format = setting_string(e, POINTS_FORMAT_SETTING_0);
        e.mem.set_u32(formats, format);
        let format = setting_string(e, POINTS_FORMAT_SETTING_1);
        e.mem.set_u32(formats + 4, format);
        let max = e.mem.u32(page_slot(e, base, MAX_POINTS));
        let current = e.mem.u32(page_slot(e, base, CURR_POINTS));
        let left = max.wrapping_sub(current);
        e.mem.set_u32(formats + 8, left);
        let counter = menu_tile(e, base, 5);
        if left == 0 {
            set_int(e, counter, 0xfa3, 0);
        } else if left == 1 {
            let text = if e.mem.u32(base + CURRENT_PAGE) == 0 {
                setting_string(e, ONE_POINT_SETTING_0)
            } else {
                setting_string(e, ONE_POINT_SETTING_1)
            };
            let counter = menu_tile(e, base, 5);
            set_string(e, counter, 0xfc4, text);
            let counter = menu_tile(e, base, 5);
            set_int(e, counter, 0xfa3, 1);
        } else {
            let page = e.mem.u32(base + CURRENT_PAGE);
            let format = e.mem.u32(formats.wrapping_add(page.wrapping_mul(4)));
            e.call(PRINT_FORMATTED, &args![buffer, 0x40u32, format, left]);
            let counter = menu_tile(e, base, 5);
            set_string(e, counter, 0xfc4, buffer);
            let counter = menu_tile(e, base, 5);
            set_int(e, counter, 0xfa3, 1);
        }
    });
}

// Typed from 00785aa0
pub fn advancement_do_click(e: &mut Engine, this: Ptr, id: u32, tile: u32) {
    let base = this.addr();
    match id {
        6 => {
            if (e.mem.u32(page_slot(e, base, CURR_POINTS)) as i32) > 0 {
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0070_6f30,
                    crate::interface::interface_cpp_p2::interface_play_menu_sound(e, 1u32)
                );
            }
            let slot = page_slot(e, base, CURR_POINTS);
            e.mem.set_u32(slot, 0);
            show_current_points(e, base);
            match e.mem.u32(base + CURRENT_PAGE) {
                0 => for_each(e, base + SKILLS_LIST, RESET_SKILL_CALLBACK),
                1 => for_each(e, base + PERKS_LIST, RESET_PERK_CALLBACK),
                _ => {}
            }
            typed_call!(crate::interface::FAMILY, 0x0078_5990, crate::interface::menu_selection::advancement_update_point_counter(e, this); inline);
        }
        7 => {
            let page = e.mem.i32(base + CURRENT_PAGE).wrapping_add(1);
            typed_call!(crate::interface::FAMILY, 0x0078_5830, crate::interface::menu_selection::advancement_set_current_page(e, this, page); inline);
            let target = menu_tile(e, base, 7);
            set_float(e, target, 0xfc3, 0.0f32.to_bits());
        }
        8 => {
            let page = e.mem.i32(base + CURRENT_PAGE).wrapping_sub(1);
            typed_call!(crate::interface::FAMILY, 0x0078_5830, crate::interface::menu_selection::advancement_set_current_page(e, this, page); inline);
            let target = menu_tile(e, base, 8);
            set_float(e, target, 0xfc3, 0.0f32.to_bits());
        }
        0xc => {
            let perks = Ptr::new(base + PERKS_LIST);
            if typed_call!(crate::interface::FAMILY, 0x0078_77a0, crate::interface::menu_selection::is_perk_selected(e, perks, tile); inline)
            {
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0078_7780,
                    crate::interface::operations::levelupmenu_invoke_argument_3(
                        e,
                        crate::word_as(perks),
                        crate::word_as(tile)
                    )
                );
                typed_call!(crate::interface::FAMILY, 0x0078_67a0, crate::interface::menu_selection::advancement_apply_perk_effects(e, this, tile); inline);
            } else {
                let alpha_trait = e.mem.u32(UT_TEXT_ALPHA);
                let alpha = get_float(e, tile, alpha_trait);
                let full: f64 = e.global(FULL_ALPHA_DOUBLE);
                if alpha == full {
                    {
                        let parameters = args![perks, 1];
                        e.inline_helper().call(0x0078_7850, &parameters);
                    };
                    engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x0078_7760,
                        crate::interface::operations::levelupmenu_invoke(
                            e,
                            crate::word_as(perks),
                            crate::word_as(tile)
                        )
                    );
                    typed_call!(crate::interface::FAMILY, 0x0078_67a0, crate::interface::menu_selection::advancement_apply_perk_effects(e, this, tile); inline);
                }
            }
            let selected = typed_call!(
                super::FAMILY,
                0x0078_78d0,
                super::lanes::levelupmenu_query_offset(e, perks.cast())
            );
            let slot = page_slot(e, base, CURR_POINTS);
            e.mem.set_u32(slot, selected);
            show_current_points(e, base);
            typed_call!(crate::interface::FAMILY, 0x0078_5990, crate::interface::menu_selection::advancement_update_point_counter(e, this); inline);
        }
        0xd | 0xe => {
            if !engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1230,
                crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(0xfa3u32))
            ) {
                return;
            }
            let parent = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, tile));
            let value = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007e_1110,
                crate::interface::stats_menu::fn_007e1110(
                    e,
                    crate::word_as(base + SKILLS_LIST),
                    crate::word_as(parent)
                )
            );
            let mut step: i32 = if id != 0xd { 1 } else { -1 };
            let slot = page_slot(e, base, CURR_POINTS);
            let points = e.mem.i32(slot).wrapping_add(step);
            e.mem.set_u32(slot, points as u32);
            show_current_points(e, base);
            let player = level_up_player(e);
            let class = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0088_4350,
                crate::ai::actor_core_packages::class(e, crate::word_as(player))
            );
            if engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005a_5f40,
                crate::scripts::conditions_p2b::fn_005a5f40(
                    e,
                    crate::word_as(class),
                    crate::word_as(value)
                )
            ) {
                let setting = engine_core::typed_call!(
                    crate::multibound::FAMILY,
                    0x0043_d4d0,
                    crate::multibound::getters::setting_value(e, crate::word_as(TAG_SKILL_SETTING))
                );
                step = step.wrapping_mul(e.mem.i32(setting));
            }
            let added_trait = e.mem.u32(UT_ADDED_VALUE);
            let parent = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, tile));
            let added = get_float(e, parent, added_trait);
            let added = x87_store32(x87_add(added, f64::from(step)));
            let added_trait = e.mem.u32(UT_ADDED_VALUE);
            let parent = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, tile));
            set_float(e, parent, added_trait, added);
            let current = e.with_stack(4, |e, flag| {
                e.mem.set_u8(flag.addr(), 0);
                let player = level_up_player(e);
                e.vcall(player, 0x48c, &args![value, flag]).f64()
            });
            let current = x87_store32(x87_add(current, f64::from(step)));
            let player = level_up_player(e);
            e.vcall(player, 0x394, &args![value, current]);
            let parent = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, tile));
            {
                let parameters = args![this, parent];
                e.inline_helper().call(0x0078_66e0, &parameters);
            };
            typed_call!(crate::interface::FAMILY, 0x0078_5990, crate::interface::menu_selection::advancement_update_point_counter(e, this); inline);
        }
        _ => {}
    }
}

// Typed from 00785ed0
pub fn advancement_do_gamepad(e: &mut Engine, this: Ptr, button: u32, _unused: u32) -> u8 {
    let base = this.addr();
    match button {
        3 => u8::from(gamepad_arrow(e, base, 0xe)),
        4 => u8::from(gamepad_arrow(e, base, 0xd)),
        9 => {
            if e.mem.u32(base + CURRENT_PAGE) == 1
                && e.vcall(base + PERKS_LIST, 4, &args![]).u32() != 0
            {
                let item = e.vcall(base + PERKS_LIST, 4, &args![]).u32();
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_b110,
                    crate::dispatch::tile_graph::play_tile_sound(
                        e,
                        crate::word_as(item),
                        crate::word_as(0xfcbu32)
                    )
                );
                let item = e.vcall(base + PERKS_LIST, 4, &args![]).u32();
                e.vcall(base, 0xc, &args![0xcu32, item]);
                1
            } else if e.mem.u32(base + CURRENT_PAGE) == 0 {
                crate::word_as(e.vcall(base, 0x38, &args![3u32, 1.0f32.to_bits()]).u32())
            } else {
                0
            }
        }
        10 => {
            if e.mem.u32(base + CURRENT_PAGE) == 1 {
                let back = menu_tile(e, base, 8);
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_b110,
                    crate::dispatch::tile_graph::play_tile_sound(
                        e,
                        crate::word_as(back),
                        crate::word_as(0xfcbu32)
                    )
                );
                e.vcall(base, 0xc, &args![8u32, 0u32]);
                1
            } else if e.mem.u32(base + CURRENT_PAGE) == 0 {
                crate::word_as(e.vcall(base, 0x38, &args![4u32, 1.0f32.to_bits()]).u32())
            } else {
                0
            }
        }
        _ => 0,
    }
}

// Typed from 00786240
pub fn advancement_perk_update_func(e: &mut Engine, tile: u32, value: u32) {
    let mut index = 0u32;
    loop {
        let size = typed_call!(
            leaf::FAMILY,
            0x0044_ddc0,
            leaf::word_at_8(e, PERK_EFFECT_LIST)
        );
        if index >= size {
            break;
        }
        let entry = perk_effect(e, index);
        if e.mem.u32(entry + 0x10) == value {
            perk_update_entry(e, tile, index);
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 007864e0
pub fn set_perk_text_alpha(e: &mut Engine, tile: u32, perk: u32) {
    let player = level_up_player(e);
    let full = {
        let parameters = args![Ptr::<()>::new(perk), player];
        e.inline_helper().call(0x0078_5150, &parameters).bool()
    } && {
        let needed = perk_level(e, perk);
        needed <= player_level(e)
    };
    let alpha = if full {
        e.mem.u32(FULL_ALPHA_FLOAT)
    } else {
        e.mem.u32(HALF_ALPHA_FLOAT)
    };
    let alpha_trait = e.mem.u32(UT_TEXT_ALPHA);
    set_float(e, tile, alpha_trait, x87_quiet_bits(alpha));
}

// Typed from 007865d0
pub fn compare_perks(e: &mut Engine, first: u32, second: u32) -> i32 {
    let alpha_trait = e.mem.u32(UT_TEXT_ALPHA);
    let first_tile = e.mem.u32(first);
    let a = get_float(e, first_tile, alpha_trait);
    let alpha_trait = e.mem.u32(UT_TEXT_ALPHA);
    let second_tile = e.mem.u32(second);
    let b = get_float(e, second_tile, alpha_trait);
    if above(b, a) {
        return 1;
    }
    let alpha_trait = e.mem.u32(UT_TEXT_ALPHA);
    let first_tile = e.mem.u32(first);
    let a = get_float(e, first_tile, alpha_trait);
    let alpha_trait = e.mem.u32(UT_TEXT_ALPHA);
    let second_tile = e.mem.u32(second);
    let b = get_float(e, second_tile, alpha_trait);
    if b < a {
        return -1;
    }
    let first_perk = e.mem.u32(first + 4);
    let second_perk = e.mem.u32(second + 4);
    if perk_level(e, first_perk) < perk_level(e, second_perk) {
        return -1;
    }
    let first_perk = e.mem.u32(first + 4);
    let second_perk = e.mem.u32(second + 4);
    if perk_level(e, first_perk) > perk_level(e, second_perk) {
        return 1;
    }
    let second_tile = e.mem.u32(second);
    let second_text = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11f0,
        crate::dispatch::tile::get_string(e, crate::word_as(second_tile), crate::word_as(0xfc4u32))
    )
    .addr();
    let first_tile = e.mem.u32(first);
    let first_text = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11f0,
        crate::dispatch::tile::get_string(e, crate::word_as(first_tile), crate::word_as(0xfc4u32))
    )
    .addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_8b20,
        crate::dispatch::forward::forward_strcmp(
            e,
            crate::word_as(first_text),
            crate::word_as(second_text)
        )
    )
}

// Typed from 007867a0
pub fn advancement_apply_perk_effects(e: &mut Engine, this: Ptr, tile: u32) {
    let base = this.addr();
    let perk = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007e_1110,
        crate::interface::stats_menu::fn_007e1110(
            e,
            crate::word_as(base + PERKS_LIST),
            crate::word_as(tile)
        )
    );
    let rank_trait = e.mem.u32(UT_RANK);
    let rank = get_float(e, tile, rank_trait);
    let rank = super::bits(engine_core::x87::fistp_chop(rank)) & 0xff;
    let entry = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_b900,
        crate::forms::component_queries::bgsperk_query_entry_rank(
            e,
            crate::word_as(perk),
            crate::word_as(rank)
        )
    ; words perk, rank))
    .u32();
    let previous = if rank > 1 {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005e_b900,
            crate::forms::component_queries::bgsperk_query_entry_rank(
                e,
                crate::word_as(perk),
                crate::word_as(rank - 1)
            )
        ; words perk, rank - 1))
        .u32()
    } else {
        0
    };
    if entry != 0 && e.vcall(entry, 0x10, &args![]).u32() == 1 {
        let effects = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
        let previous_effects = if previous != 0 {
            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, previous))
        } else {
            0
        };
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(PERK_EFFECT_LIST), 1u8); words PERK_EFFECT_LIST, 1u32);
        let mut node = if effects != 0 { effects + 0x28 } else { 0 };
        e.with_stack(0x14, |e, data| {
            let data = data.addr();
            while node != 0 && dialog_node_item(e, node) != 0 {
                engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0040_3ba0,
                    crate::magic::lifecycle::effect_item_data_initialize_i_area(
                        e,
                        crate::word_as(data)
                    )
                );
                let effect = dialog_node_item(e, node);
                let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0040_3ea0,
                    crate::magic::operations::effectitem_query_i_actor_value(
                        e,
                        crate::word_as(effect)
                    )
                ))
                .u32();
                e.mem.set_u32(data + 0x10, value);
                let effect = dialog_node_item(e, node);
                let magnitude = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0040_4390,
                    crate::magic::operations::effect_item_get_magnitude(e, crate::word_as(effect))
                ))
                .u32();
                e.mem.set_u32(data, magnitude);
                if e.mem.u32(data + 0x10) != 0xffff_ffff {
                    perk_effect_element(e, tile, node, data, previous_effects);
                }
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
        });
    }
    for_each(e, base + SKILLS_LIST, PERK_UPDATE_CALLBACK);
}

// Typed from 00786a50
pub fn restore_skill_focus(e: &mut Engine, this: Ptr<ListBox>, focus: u8) {
    if e.get(this, ListBox::pContainerRect).is_null() || e.get(this, ListBox::pScrollBar).is_null()
    {
        return;
    }
    let saved_value = e.mem.u32(this.addr() + 0x28);
    let current_value = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(CURRENT_VALUE_TEXT))
        )
        .to_ne_bytes(),
    );
    let scroll_bar = e.get(this, ListBox::pScrollBar);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(scroll_bar), crate::word_as(current_value), crate::word_as(x87_quiet_bits(saved_value)), 0u8); words scroll_bar, current_value, x87_quiet_bits(saved_value), 0u32);
    let set_in_code = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(SET_IN_CODE_TEXT))
        )
        .to_ne_bytes(),
    );
    let scroll_bar = e.get(this, ListBox::pScrollBar);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1290,
        crate::dispatch::tile::poke(
            e,
            crate::word_as(scroll_bar),
            crate::word_as(set_in_code),
            crate::word_as(1.0f32.to_bits())
        )
    );
    let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_6660,
        crate::interface::menu_manager_p2::list_box_actor_value_num_unfiltered(
            e,
            crate::word_as(this)
        )
    ))
    .u32();
    let one: f64 = e.global(ADVANCEMENT_ONE_DOUBLE);
    let last = x87_store32(x87_sub(f64::from(count), one));
    let saved_index = e.mem.u32(this.addr() + 0x24);
    let index = engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_ebd0, crate::draw_f::helpers::float_min(e, crate::word_as(x87_quiet_bits(saved_index)), crate::word_as(x87_quiet_bits(last))); registers x87_quiet_bits(saved_index), x87_quiet_bits(last))
        .f64();
    let index = super::bits(super::low_dword_signed(engine_core::x87::fistp_chop64(
        index,
    )));
    let tile = e.vcall(this.addr(), 0x14, &args![index, 0u32]).u32();
    let owner = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_5860,
        crate::interface::interface_manager::interface_manager_set_current_focus_target(
            e,
            crate::word_as(owner),
            crate::word_as(tile),
            crate::word_as(0xfc3u32),
            crate::word_as(u32::from(focus))
        )
    );
    e.vcall(this.addr(), 0, &args![tile]);
    if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    ) {
        return;
    }
    if tile != 0 {
        let container = e.get(this, ListBox::pContainerRect);
        let menu_tile = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_3d40,
            crate::dispatch::tile_graph::get_menu_tile(e, crate::word_as(container))
        )
        .addr();
        let menu = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_3c90,
            crate::dispatch::tile_graph::get_menu(e, crate::word_as(menu_tile))
        )
        .addr();
        let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfaau32)); registers tile, 0xfaau32).f64();
        let item_index = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, value)
        ))
        .u32();
        e.vcall(menu, 0x14, &args![item_index, tile]);
    }
    e.vcall(this.addr(), 0, &args![0u32]);
}

// Typed from 00786cf0
pub fn list_box_bgs_perk_add_item(
    e: &mut Engine,
    this: Ptr<ListBox>,
    data: u32,
    text: u32,
    compare: u32,
    template: u32,
) -> u32 {
    if e.get(this, ListBox::pContainerRect).is_null() {
        return 0;
    }
    if e.get(this, ListBox::pTemplateName).is_null() && template == 0 {
        return 0;
    }
    let name = if template != 0 {
        template
    } else {
        e.get(this, ListBox::pTemplateName).addr()
    };
    let container = e.get(this, ListBox::pContainerRect);
    let menu = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3c90,
        crate::dispatch::tile_graph::get_menu(e, crate::word_as(container))
    )
    .addr();
    let container = e.get(this, ListBox::pContainerRect);
    let tile = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_ddb0,
        crate::dispatch::menu_archive::render_template(
            e,
            crate::word_as(menu),
            crate::word_as(container),
            crate::word_as(name),
            Ptr::new(0)
        )
    )
    .addr();
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_0f30,
        crate::dispatch::tile::get_value(e, crate::word_as(tile), crate::word_as(0xfaau32))
    )
    .addr()
        == 0
    {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(0xfaau32),
                crate::word_as(0xffff_ffffu32)
            )
        );
    }
    if text != 0 {
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(0xfc4u32), crate::word_as(text), 1u8); words tile, 0xfc4u32, text, 1u32);
    }

    let item = e.with_stack(4, |e, data_slot| {
        e.mem.set_u32(data_slot.addr(), data);
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0xcu32)
        )
        .addr();
        if block != 0 {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007a_62e0,
                crate::interface::map_menu::fn_007a62e0(
                    e,
                    crate::word_as(block),
                    crate::word_as(tile),
                    crate::word_as(data_slot)
                )
            )
            .addr()
        } else {
            0
        }
    });
    if compare != 0 {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x007a_7eb0,
            crate::magic::active_effect::bs_simple_list_active_effect_insert(
                e,
                crate::word_as(this.addr() + 4),
                crate::word_as(item),
                crate::word_as(compare)
            )
        );
        if engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_42c0,
            crate::interface::menu_manager_p2::fn_007242c0(e, crate::word_as(this), 0u32)
        ) {
            typed_call!(crate::interface::FAMILY, 0x0078_7aa0, crate::interface::menu_selection::list_box_bgs_perk_synchronize(e, this); inline);
        }
    } else {
        e.with_stack(4, |e, item_slot| {
            e.mem.set_u32(item_slot.addr(), item);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_5820,
                crate::ai::actor_state::highprocess_update_operator_new(
                    e,
                    crate::word_as(this.addr() + 4),
                    crate::word_as(item_slot)
                )
            );
        });
        if engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_42c0,
            crate::interface::menu_manager_p2::fn_007242c0(e, crate::word_as(this), 0u32)
        ) {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0072_69d0,
                crate::interface::menu_selection::list_box_init_tile_position(
                    e,
                    crate::word_as(this),
                    crate::word_as(tile)
                )
            );
            typed_call!(crate::interface::FAMILY, 0x0078_80a0, crate::interface::menu_selection::list_box_bgs_perk_set_total_list_height(e, this); inline);
        }
        let index = e.get(this, ListBox::usNextIndex);
        e.set(this, ListBox::usNextIndex, index.wrapping_add(1));
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(0xfacu32),
                crate::word_as(u32::from(index))
            )
        );
    }
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_6c40,
        crate::interface::small_units::fn_00726c40(e, crate::word_as(this))
    ) == 1
    {
        let visible = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_0940,
                crate::dispatch::tile_graph::add_user_trait(
                    e,
                    crate::word_as(NUMBER_OF_VISIBLE_ITEMS_TEXT),
                    crate::word_as(0xffff_ffffu32)
                )
            )
            .to_ne_bytes(),
        );
        let container = e.get(this, ListBox::pContainerRect);
        let count = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(container), crate::word_as(visible)); registers container, visible).f64();
        let zero: f64 = e.global(ADVANCEMENT_ZERO_DOUBLE);
        if above(count, zero) {
            let container = e.get(this, ListBox::pContainerRect);
            let value = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_0e90,
                crate::dispatch::tile::get_value_q(
                    e,
                    crate::word_as(container),
                    crate::word_as(0xfb0u32)
                )
            )
            .addr();
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_9200,
                crate::dispatch::tile::clear_actions(e, crate::word_as(value))
            );
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_9130,
                crate::dispatch::tile_graph::add_reference_action(
                    e,
                    crate::word_as(value),
                    crate::word_as(0x7d0u32),
                    crate::word_as(tile),
                    crate::word_as(0xfb0u32)
                )
            );
            let visible = u32::from_ne_bytes(
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_0940,
                    crate::dispatch::tile_graph::add_user_trait(
                        e,
                        crate::word_as(NUMBER_OF_VISIBLE_ITEMS_TEXT),
                        crate::word_as(0xffff_ffffu32)
                    )
                )
                .to_ne_bytes(),
            );
            let container = e.get(this, ListBox::pContainerRect);
            let count = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(container), crate::word_as(visible)); registers container, visible).f64();
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_9080,
                crate::dispatch::tile_graph::value_add_action(
                    e,
                    crate::word_as(value),
                    crate::word_as(0x7d3u32),
                    crate::word_as(x87_store32(count))
                )
            );
            e.call(VALUE_CALCULATE, &args![value, 0u32]);
        }
    }
    tile
}

// Typed from 00786f90
pub fn list_box_bgs_perk_remove_all(e: &mut Engine, this: Ptr<ListBox>) {
    let base = this.addr();
    loop {
        let second = e.mem.u32(base + 8);
        if second == 0 || dialog_node_item(e, second) == 0 {
            break;
        }
        let second = e.mem.u32(base + 8);
        let next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, second));
        delete_item(e, this, |e| {
            let node = e.mem.u32(base + 8);
            dialog_node_item(e, node)
        });
        let second = e.mem.u32(base + 8);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x006e_cd40,
            crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                e,
                crate::word_as(second),
                0u32
            )
        );
        let second = e.mem.u32(base + 8);
        if second != 0 {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0047_02f0,
                crate::scene::containers::list_delete(e, crate::word_as(second), 1u32)
            );
        }
        e.mem.set_u32(base + 8, next);
    }
    if e.mem.u32(base + 4) != 0 {
        delete_item(e, this, |e| e.mem.u32(base + 4));
    }
    e.mem.set_u32(base + 4, 0);
    e.set(this, ListBox::usNextIndex, 0);
    e.set(this, ListBox::fTotalListHeight, 0.0);
    if !e.get(this, ListBox::pContainerRect).is_null() {
        let num_filtered = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(NUM_FILTERED_TEXT))
            )
            .to_ne_bytes(),
        );
        let container = e.get(this, ListBox::pContainerRect);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(container), crate::word_as(num_filtered), crate::word_as(0.0f32.to_bits()), 1u8); words container, num_filtered, 0.0f32.to_bits(), 1u32);
    }
    typed_call!(crate::interface::FAMILY, 0x0078_80a0, crate::interface::menu_selection::list_box_bgs_perk_set_total_list_height(e, this); inline);
    e.set(this, ListBox::pHighlightedItem, Ptr::NULL);
    typed_call!(crate::interface::FAMILY, 0x0078_7d80, crate::interface::menu_selection::list_box_bgs_perk_update_highlight_box_pos(e, this); inline);
}

// Typed from 00787260
pub fn list_box_bgs_perk_get_highlight_target(
    e: &mut Engine,
    this: Ptr<ListBox>,
    direction: u32,
) -> u32 {
    let mut found = 0u32;
    let step = match direction {
        1 => -1,
        2 => 1,
        15 => scroll_step(e, this, true),
        16 => scroll_step(e, this, false),
        _ => 0,
    };
    if typed_call!(crate::interface::FAMILY, 0x0078_7b70, crate::interface::menu_selection::list_box_bgs_perk_is_enabled(e, this); inline)
        && step != 0
        && e.get(this, ListBox::usNextIndex) != 0
    {
        found = highlight_search(e, this, step);
    }
    let highlighted = e.get(this, ListBox::pHighlightedItem).addr();
    if found != highlighted {
        found
    } else {
        0
    }
}

// Typed from 00787600
pub fn list_box_bgs_perk_restore_list_state(e: &mut Engine, this: Ptr<ListBox>, focus: u8) {
    if e.get(this, ListBox::pContainerRect).is_null() || e.get(this, ListBox::pScrollBar).is_null()
    {
        return;
    }
    let saved_value = e.mem.u32(this.addr() + 0x28);
    let current_value = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(CURRENT_VALUE_TEXT))
        )
        .to_ne_bytes(),
    );
    let scroll_bar = e.get(this, ListBox::pScrollBar);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(scroll_bar), crate::word_as(current_value), crate::word_as(x87_quiet_bits(saved_value)), 0u8); words scroll_bar, current_value, x87_quiet_bits(saved_value), 0u32);
    let set_in_code = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(SET_IN_CODE_TEXT))
        )
        .to_ne_bytes(),
    );
    let scroll_bar = e.get(this, ListBox::pScrollBar);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1290,
        crate::dispatch::tile::poke(
            e,
            crate::word_as(scroll_bar),
            crate::word_as(set_in_code),
            crate::word_as(1.0f32.to_bits())
        )
    );
    let count = typed_call!(crate::interface::FAMILY, 0x0078_79f0, crate::interface::menu_selection::list_box_bgs_perk_num_unfiltered(e, this); inline)
        as u32;
    let one: f64 = e.global(ADVANCEMENT_ONE_DOUBLE);
    let last = x87_store32(x87_sub(f64::from(count), one));
    let saved_index = e.mem.u32(this.addr() + 0x24);
    let index = engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_ebd0, crate::draw_f::helpers::float_min(e, crate::word_as(x87_quiet_bits(saved_index)), crate::word_as(x87_quiet_bits(last))); registers x87_quiet_bits(saved_index), x87_quiet_bits(last))
        .f64();
    let index = super::bits(super::low_dword_signed(engine_core::x87::fistp_chop64(
        index,
    )));
    let tile = e.vcall(this.addr(), 0x14, &args![index, 0u32]).u32();
    let owner = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_5860,
        crate::interface::interface_manager::interface_manager_set_current_focus_target(
            e,
            crate::word_as(owner),
            crate::word_as(tile),
            crate::word_as(0xfc3u32),
            crate::word_as(u32::from(focus))
        )
    );
    e.vcall(this.addr(), 0, &args![tile]);
    if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    ) {
        return;
    }
    if tile != 0 {
        let container = e.get(this, ListBox::pContainerRect);
        let menu_tile = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_3d40,
            crate::dispatch::tile_graph::get_menu_tile(e, crate::word_as(container))
        )
        .addr();
        let menu = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_3c90,
            crate::dispatch::tile_graph::get_menu(e, crate::word_as(menu_tile))
        )
        .addr();
        let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfaau32)); registers tile, 0xfaau32).f64();
        let item_index = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, value)
        ))
        .u32();
        e.vcall(menu, 0x14, &args![item_index, tile]);
    }
    e.vcall(this.addr(), 0, &args![0u32]);
}

// Typed from 007877a0
pub fn is_perk_selected(e: &mut Engine, this: Ptr<ListBox>, tile: u32) -> bool {
    let _ = this;
    let selected = static_trait(e, PERK_IS_SELECTED_TRAIT);
    if selected == 0 || tile == 0 {
        return false;
    }
    let selected = e.mem.u32(PERK_IS_SELECTED_TRAIT.cache);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(selected))
    )
}

// Typed from 007879f0
pub fn list_box_bgs_perk_num_unfiltered(e: &mut Engine, this: Ptr<ListBox>) -> i32 {
    static_trait(e, NUM_FILTERED_TRAIT);
    let count = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_6c40,
        crate::interface::small_units::fn_00726c40(e, crate::word_as(this))
    );
    let num_filtered = e.mem.u32(NUM_FILTERED_TRAIT.cache);
    let container = e.get(this, ListBox::pContainerRect);
    let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(container), crate::word_as(num_filtered)); registers container, num_filtered)
        .f64();
    let filtered = super::bits(super::low_dword_signed(engine_core::x87::fistp_chop64(
        value,
    )));
    count.wrapping_sub(filtered) as i32
}

// Typed from 00787aa0
pub fn list_box_bgs_perk_synchronize(e: &mut Engine, this: Ptr<ListBox>) {
    e.set(this, ListBox::usNextIndex, 0);
    e.set(this, ListBox::fTotalListHeight, 0.0);
    let mut node = first_node(this);
    while node != 0 && dialog_node_item(e, node) != 0 {
        let item = dialog_node_item(e, node);
        if e.mem.u8(item + 8) == 0 {
            let index = e.get(this, ListBox::usNextIndex);
            e.set(this, ListBox::usNextIndex, index.wrapping_add(1));
            let item = dialog_node_item(e, node);
            let tile = e.mem.u32(item);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(tile),
                    crate::word_as(0xfacu32),
                    crate::word_as(u32::from(index))
                )
            );
            let item = dialog_node_item(e, node);
            let tile = e.mem.u32(item);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0072_69d0,
                crate::interface::menu_selection::list_box_init_tile_position(
                    e,
                    crate::word_as(this),
                    crate::word_as(tile)
                )
            );
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    typed_call!(crate::interface::FAMILY, 0x0078_80a0, crate::interface::menu_selection::list_box_bgs_perk_set_total_list_height(e, this); inline);
    typed_call!(crate::interface::FAMILY, 0x0078_7d80, crate::interface::menu_selection::list_box_bgs_perk_update_highlight_box_pos(e, this); inline);
}

// Typed from 00787b70
pub fn list_box_bgs_perk_is_enabled(e: &mut Engine, this: Ptr<ListBox>) -> bool {
    static_trait(e, ENABLED_TRAIT);
    let container = e.get(this, ListBox::pContainerRect);
    if container.is_null() {
        return false;
    }
    let enabled = e.mem.u32(ENABLED_TRAIT.cache);
    let container = e.get(this, ListBox::pContainerRect);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(container), crate::word_as(enabled))
    )
}

// Typed from 00787c40
pub fn change_perk_selection(e: &mut Engine, this: Ptr<ListBox>, tile: u32, mode: u32) -> bool {
    if !typed_call!(crate::interface::FAMILY, 0x0078_7b70, crate::interface::menu_selection::list_box_bgs_perk_is_enabled(e, this); inline)
        || tile == 0
    {
        return false;
    }
    if !engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_42f0,
        crate::interface::menu_manager_p2::fn_007242f0(
            e,
            crate::word_as(this),
            crate::word_as(tile)
        )
    ) {
        return false;
    }
    let selected_trait = static_trait(e, PERK_CHANGE_SELECTION_TRAIT);
    let selected = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1230, crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(selected_trait)); registers tile, selected_trait).u8();
    match mode {
        0 => {
            if selected == 0 {
                let id = e.mem.u32(PERK_CHANGE_SELECTION_TRAIT.cache);
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0070_0320,
                    crate::dispatch::tile::set_int(
                        e,
                        crate::word_as(tile),
                        crate::word_as(id),
                        crate::word_as(1u32)
                    )
                );
                return true;
            }
            false
        }
        1 => {
            if selected != 0 {
                let id = e.mem.u32(PERK_CHANGE_SELECTION_TRAIT.cache);
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0070_0320,
                    crate::dispatch::tile::set_int(
                        e,
                        crate::word_as(tile),
                        crate::word_as(id),
                        crate::word_as(0u32)
                    )
                );
                return true;
            }
            false
        }
        2 => {
            let value = u32::from(selected == 0);
            let id = e.mem.u32(PERK_CHANGE_SELECTION_TRAIT.cache);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(tile),
                    crate::word_as(id),
                    crate::word_as(value)
                )
            );
            true
        }
        _ => false,
    }
}

// Typed from 00787d80
pub fn list_box_bgs_perk_update_highlight_box_pos(e: &mut Engine, this: Ptr<ListBox>) {
    static_trait(e, HIGHLIGHT_Y_TRAIT);
    static_trait(e, SELECTED_HEIGHT_TRAIT);
    if e.get(this, ListBox::pContainerRect).is_null() {
        return;
    }
    if e.get(this, ListBox::pHighlightedItem).is_null() {
        let y_trait = e.mem.u32(HIGHLIGHT_Y_TRAIT.cache);
        let container = e.get(this, ListBox::pContainerRect);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(container),
                crate::word_as(y_trait),
                crate::word_as(0xffff_ffffu32)
            )
        );
        let height_trait = e.mem.u32(SELECTED_HEIGHT_TRAIT.cache);
        let container = e.get(this, ListBox::pContainerRect);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(container),
                crate::word_as(height_trait),
                crate::word_as(0u32)
            )
        );
        return;
    }
    let y_trait = e.mem.u32(HIGHLIGHT_Y_TRAIT.cache);
    let container = e.get(this, ListBox::pContainerRect);
    let y_value = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_0f30,
        crate::dispatch::tile::get_value(e, crate::word_as(container), crate::word_as(y_trait))
    )
    .addr();
    let height_trait = e.mem.u32(SELECTED_HEIGHT_TRAIT.cache);
    let container = e.get(this, ListBox::pContainerRect);
    let height_value = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_0f30,
        crate::dispatch::tile::get_value(
            e,
            crate::word_as(container),
            crate::word_as(height_trait)
        )
    )
    .addr();
    let highlighted = e.get(this, ListBox::pHighlightedItem);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9130,
        crate::dispatch::tile_graph::add_reference_action(
            e,
            crate::word_as(y_value),
            crate::word_as(0x7d0u32),
            crate::word_as(highlighted),
            crate::word_as(0xfa2u32)
        )
    );
    e.call(VALUE_CALCULATE, &args![y_value, 0u32]);
    let highlighted = e.get(this, ListBox::pHighlightedItem);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9130,
        crate::dispatch::tile_graph::add_reference_action(
            e,
            crate::word_as(height_value),
            crate::word_as(0x7d0u32),
            crate::word_as(highlighted),
            crate::word_as(0xfb0u32)
        )
    );
    e.call(VALUE_CALCULATE, &args![height_value, 0u32]);
    let highlighted = e.get(this, ListBox::pHighlightedItem);

    let flag = u32::from(
        (engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_aa80,
            crate::interface::item_list_box::fn_0071aa80(e, crate::word_as(highlighted))
        ) != 0),
    );
    let container = e.get(this, ListBox::pContainerRect);
    let box_tile = e
        .call(TILE_FIND_BY_NAME, &args![container, HIGHLIGHT_BOX_TEXT])
        .u32();
    if box_tile == 0 {
        return;
    }
    let top = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3da0,
        crate::dispatch::tile::child_by_name(e, crate::word_as(box_tile), crate::word_as(TOP_TEXT))
    )
    .addr();
    if top != 0 {
        mark_tile(e, top, flag);
        for name in [BOTTOM_TEXT, LEFT_TEXT, RIGHT_TEXT] {
            let edge = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_3da0,
                crate::dispatch::tile::child_by_name(
                    e,
                    crate::word_as(box_tile),
                    crate::word_as(name)
                )
            )
            .addr();
            mark_tile(e, edge, flag);
        }
    }
    mark_tile(e, box_tile, flag);
}

// Typed from 007880a0
pub fn list_box_bgs_perk_set_total_list_height(e: &mut Engine, this: Ptr<ListBox>) {
    let container = e.get(this, ListBox::pContainerRect);
    if container.is_null() {
        return;
    }
    let visible = x87_store32(engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(container), crate::word_as(0xfb0u32)); registers container, 0xfb0u32).f64());
    let mut steps = 1i32;
    let zero: f64 = e.global(ADVANCEMENT_ZERO_DOUBLE);
    let total_bits = e.mem.u32(this.addr() + 0x20);
    if above(x87_load32(total_bits), zero) && above(x87_load32(visible), zero) {
        let total_bits = e.mem.u32(this.addr() + 0x20);
        if x87_load32(visible) < x87_load32(total_bits) {
            let count = typed_call!(crate::interface::FAMILY, 0x0078_79f0, crate::interface::menu_selection::list_box_bgs_perk_num_unfiltered(e, this); inline)
                as u32;
            let total_bits = e.mem.u32(this.addr() + 0x20);
            let difference = x87_sub(x87_load32(total_bits), x87_m32(visible));
            let product = x87_mul(f64::from(count), difference);
            let total_bits = e.mem.u32(this.addr() + 0x20);
            let ratio = x87_store32(x87_div(product, x87_m32(total_bits)));
            let rounded = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004e_4430, crate::cell_refs::operations::teswater_query(e, crate::word_as(x87_quiet_bits(ratio))); registers x87_quiet_bits(ratio)).f64();
            let whole = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, rounded)
            ))
            .i32();
            steps = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0064_7b70,
                crate::forms::methods::object_get_3(
                    e,
                    crate::word_as(whole.wrapping_add(1)),
                    crate::word_as(2i32)
                )
            );
        }
        if steps > 1 {
            let total_bits = e.mem.u32(this.addr() + 0x20);
            let difference = x87_sub(x87_load32(total_bits), x87_m32(visible));
            let delta = x87_store32(x87_div(difference, f64::from(steps - 1)));
            let scroll_delta = u32::from_ne_bytes(
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1860,
                    crate::dispatch::text_traits::lookup(e, crate::word_as(SCROLL_DELTA_TEXT))
                )
                .to_ne_bytes(),
            );
            let container = e.get(this, ListBox::pContainerRect);
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(container), crate::word_as(scroll_delta), crate::word_as(x87_quiet_bits(delta)), 1u8); words container, scroll_delta, x87_quiet_bits(delta), 1u32);
        }
    }
    if !e.get(this, ListBox::pScrollBar).is_null() {
        let number_of_items = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(NUMBER_OF_ITEMS_TEXT))
            )
            .to_ne_bytes(),
        );
        let scroll_bar = e.get(this, ListBox::pScrollBar);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(scroll_bar),
                crate::word_as(number_of_items),
                crate::word_as(steps)
            )
        );
    }
}

// Typed from 007a5e70
pub fn list_box_scroll_to_highlight(e: &mut Engine, this: Ptr<ListBox>) {
    let highlighted = e.get(this, ListBox::pHighlightedItem);
    let scroll_bar = e.get(this, ListBox::pScrollBar);
    let container = e.get(this, ListBox::pContainerRect);
    if highlighted.is_null() || scroll_bar.is_null() || container.is_null() {
        return;
    }
    let container_height = tile_value(e, container, TRAIT_HEIGHT);
    if not_above(f64::from(container_height), 0.0) {
        return;
    }
    let (mut above, mut below) = highlight_outside(e, container, highlighted);
    let outside = above || below;
    loop {
        let index = tile_value(e, highlighted, TRAIT_LIST_INDEX);
        if less_or_unordered(f64::from(index), 0.0) || !(above || below) {
            break;
        }
        let step: i32 = if above { -1 } else { 1 };
        let value_trait = text_to_trait(e, TEXT_CURRENT_VALUE);
        let value = tile_value(e, scroll_bar, value_trait);
        let moved = super::narrow(f64::from(step) + f64::from(value));
        let value_trait = text_to_trait(e, TEXT_CURRENT_VALUE);
        set_tile_value(e, scroll_bar, value_trait, moved, 0);
        let value_trait = text_to_trait(e, TEXT_CURRENT_VALUE);
        let after = tile_value(e, scroll_bar, value_trait);
        if value == after {
            e.call(LOG_MESSAGE, &args![TEXT_SCROLLBAR_LOOP]);
            break;
        }
        (above, below) = highlight_outside(e, container, highlighted);
    }
    if outside {
        let set_in_code = text_to_trait(e, TEXT_SET_IN_CODE);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1290,
            crate::dispatch::tile::poke(
                e,
                crate::word_as(scroll_bar),
                crate::word_as(set_in_code),
                1.0f32
            )
        );
    }
}

// Typed from 007a6fa0
pub fn list_box_get_at(e: &mut Engine, this: Ptr<ListBox>, index: u32, by_position: u8) -> Ptr {
    if typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, this.byte_add(4))
    )
    .into_ret()
    .u8()
        != 0
    {
        return Ptr::NULL;
    }
    let mut node = if this.is_null() { 0 } else { this.addr() + 4 };
    if by_position != 0 {
        let mut count = 0u32;
        while node != 0 {
            let at = count;
            count = count.wrapping_add(1);
            if at == index {
                break;
            }
            node = node_next(e, node);
        }
    } else {
        while node != 0 {
            let slot = node_item(e, node);
            let item = e.mem.u32(slot.addr());
            let tile = e.mem.u32(item);
            let value = tile_value(e, Ptr::new(tile), TRAIT_LIST_INDEX);
            if f64::from(index) == f64::from(value) {
                break;
            }
            node = node_next(e, node);
        }
    }
    if node == 0 {
        Ptr::NULL
    } else {
        let slot = node_item(e, node);
        Ptr::new(e.mem.u32(slot.addr()))
    }
}

// Typed from 007cbaf0
pub fn start_create_inner(e: &mut Engine, this: Ptr<StartMenu>, flag_a: u8, flag_b: u8) {
    e.with_stack(0x2e0, |e, frame| {
        let guard = frame.addr() + 0x1c0;
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), 0xdu32, 1u8, crate::word_as(SOURCE_FILE_NAME), 0x1aau32); words guard, 0xdu32, 1u32, SOURCE_FILE_NAME, 0x1aau32);
        start_menu_create_inner_body(e, frame.addr(), this, flag_a, flag_b);
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
    });
}

// Typed from 007cc6e0
pub fn start_create_menu_elements(e: &mut Engine) {
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, STRING_A)) == 0 {
        let text = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(SETTING_STRING_A))
        );
        engine_core::typed_call!(crate::magic::FAMILY, 0x004037f0, crate::magic::effect_processing::bs_string_set(e, crate::word_as(STRING_A), crate::word_as(text), crate::word_as(0u32)); registers STRING_A, text, 0u32);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x007b_52a0,
            crate::dispatch::unplaced_a_011::bs_string_to_upper(e, Ptr::new(STRING_A))
        );
        let text = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(SETTING_STRING_B))
        );
        engine_core::typed_call!(crate::magic::FAMILY, 0x004037f0, crate::magic::effect_processing::bs_string_set(e, crate::word_as(STRING_B), crate::word_as(text), crate::word_as(0u32)); registers STRING_B, text, 0u32);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x007b_52a0,
            crate::dispatch::unplaced_a_011::bs_string_to_upper(e, Ptr::new(STRING_B))
        );
    }
    {
        let parameters = args![];
        e.inline_helper().call(0x007c_e6b0, &parameters);
    };
    for (text_setting, choose, modes) in OPTION_ROWS {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x10u32)
        )
        .addr();
        let option = if block == 0 {
            0
        } else {
            let text = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x004c_69f0,
                crate::dispatch::forward::inventorychanges_forward_string_object_to_chars(
                    e,
                    crate::word_as(text_setting)
                )
            );
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007c_e620,
                crate::interface::lifecycle::startmenu_option(
                    e,
                    crate::word_as(Ptr::<()>::new(block)),
                    crate::word_as(text),
                    crate::word_as(choose),
                    crate::word_as(modes)
                )
            )
            .addr()
        };
        push_array(e, OPTIONS_ARRAY, option);
    }
    for (text_setting, choose, words, strings) in USER_OPTION_ROWS {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x30u32)
        )
        .addr();
        let option = if block == 0 {
            0
        } else {
            let values: Vec<u32> = strings
                .iter()
                .map(|&s| {
                    let getter = if s == STRING_A || s == STRING_B {
                        FIRST_WORD
                    } else {
                        START_SETTING_STRING
                    };
                    e.call(getter, &args![s]).u32()
                })
                .collect();
            let text = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x004c_69f0,
                crate::dispatch::forward::inventorychanges_forward_string_object_to_chars(
                    e,
                    crate::word_as(text_setting)
                )
            );
            let values: Vec<u32> = values.iter().rev().copied().collect();
            typed_call!(
                crate::interface::FAMILY,
                0x007d_6350,
                crate::interface::startmenu_p2::start_menu_user_option_user_option(
                    e,
                    crate::word_as(block),
                    crate::word_as(text),
                    crate::word_as(choose),
                    crate::word_as(words[0]),
                    crate::word_as(words[1]),
                    crate::word_as(words[2]),
                    crate::word_as(words[3]),
                    engine_core::abi::TailWords::new(&values)
                )
            )
            .addr()
        };
        push_array(e, USER_OPTIONS_ARRAY, option);
    }
}

// Typed from 007ce7a0
pub fn start_close(e: &mut Engine, delete_on_fade: u8) {
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4040,
        crate::cell_refs::operations::interface_manager_read_global(e)
    ) {
        let rendered = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_7ad0,
            crate::interface::interface_cpp_p2::interface_get_current_rendered_menu(e)
        );
        if rendered != 0 {
            let rendered = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_7ad0,
                crate::interface::interface_cpp_p2::interface_get_current_rendered_menu(e)
            );
            let pipboy = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_5990,
                crate::interface::interface_cpp::interface_get_pipboy(e)
            );
            if rendered == pipboy {
                let pipboy = engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0070_5990,
                    crate::interface::interface_cpp::interface_get_pipboy(e)
                );
                engine_core::typed_call!(crate::interface::FAMILY, 0x007f7f40, crate::interface::framed::fo_pipboy_manager_reset_colors(e, crate::word_as(pipboy)); registers pipboy);
            }
        }
    }
    let menu = start_menu_global(e);
    if menu.is_null() || {
        let parameters = args![menu];
        e.inline_helper().call(0x007c_e8f0, &parameters).bool()
    } {
        return;
    }
    if (engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_50d0,
        crate::interface::interface_cpp::interface_in_dialog(e)
    ) != 0)
    {
        engine_core::typed_call!(crate::interface::FAMILY, 0x0070_5110, crate::interface::interface_cpp::interface_set_dialog_pause(e, 0u8); words 0u32);
    }
    let menu = start_menu_global(e);
    if !menu_flag(e, menu, 4) {
        let menu = start_menu_global(e);
        if menu_flag(e, menu, 0x1000) {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0073_14c0,
                crate::interface::barter_menu::fn_007314c0(
                    e,
                    crate::word_as(menu.byte_add(0x114)),
                    crate::word_as(DELETE_OPTION_CALLBACK),
                    crate::word_as(0u32),
                    crate::word_as(0x7fff_ffffu32)
                )
            );
        }
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_4040,
            crate::cell_refs::operations::interface_manager_read_global(e)
        ) {
            engine_core::typed_call!(crate::interface::FAMILY, 0x007a_af20, crate::interface::operations::message_menu_set_pause_menu_mode(e, 0u8); words 0u32);
        }
        let hidden = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, SCRIPT_LIST));
        e.with_stack(4, |e, position| {
            e.mem.set_u32(position.addr(), hidden);
            while e.mem.u32(position.addr()) != 0 {
                let slot = engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x0057_cbe0,
                    crate::scene::frame::list_step(
                        e,
                        crate::word_as(SCRIPT_LIST),
                        crate::word_as(position)
                    )
                );
                let tile = e.mem.u32(slot);
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0070_0320,
                    crate::dispatch::tile::set_int(
                        e,
                        crate::word_as(tile),
                        crate::word_as(START_TRAIT_VISIBLE),
                        crate::word_as(1u32)
                    )
                );
            }
        });
        let menu = start_menu_global(e);
        let menu_tile = e.mem.u32(menu.addr() + 4);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(menu_tile),
                crate::word_as(TRAIT_DELETE_ON_FADE),
                crate::word_as(u32::from(delete_on_fade))
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_d910,
            crate::dispatch::menu_archive::start_fade_out(e, crate::word_as(menu))
        );
        e.set_global(START_MENU, 0u32);
    }
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_79b0,
        crate::interface::interface_cpp_p2::interface_is_in_rendered_menu(e)
    ) {
        let main = e.global::<u32>(MAIN_OBJECT);
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0087_1dc0,
            crate::main_unit::main_p2::main_render_menu_background(e, crate::word_as(main))
        );
    }
}

// Typed from 007ce9b0
pub fn start_do_click(e: &mut Engine, this: Ptr<StartMenu>, code: i32, tile: Ptr) {
    if code == 5 {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_0e40,
            crate::interface::menu_selection::start_choose_back(e)
        );
    }
    if menu_flag(e, this.cast(), 0x400) {
        return;
    }
    if code == 4 {
        let save_load = this.byte_add(0x174);
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_88a0,
            crate::interface::menu_lists::file_entry_is_enabled(e, crate::word_as(save_load))
        ))
        .bool()
        {
            engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(this), 0x2000u32, 1u8); words this, 0x2000u32, 1u32);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007d_40a0,
                crate::interface::startmenu_p2::fn_007d40a0(e, crate::word_as(this))
            );
            engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(this), 0x2000u32, 0u8); words this, 0x2000u32, 0u32);
        } else if menu_flag(e, this.cast(), 0x1000) {
            let button_a = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(
                    e,
                    crate::word_as(SETTING_RESET_BUTTON_A)
                )
            );
            let button_b = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(
                    e,
                    crate::word_as(SETTING_RESET_BUTTON_B)
                )
            );
            let text = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x004c_69f0,
                crate::dispatch::forward::inventorychanges_forward_string_object_to_chars(
                    e,
                    crate::word_as(SETTING_RESET_TEXT)
                )
            );
            engine_core::typed_call!(crate::interface::FAMILY, 0x0070_3e80, crate::interface::interface_cpp::fn_00703e80(e,&args![text,
                    0u32,
                    0u32,
                    MESSAGE_CALLBACK,
                    0u32,
                    0x12u32,
                    0.0f32,
                    0.0f32,
                    button_b,
                    button_a,
                    0u32]); words text,
                    0u32,
                    0u32,
                    MESSAGE_CALLBACK,
                    0u32,
                    0x12u32,
                    0.0f32,
                    0.0f32,
                    button_b,
                    button_a,
                    0u32);
        } else {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0073_14c0,
                crate::interface::barter_menu::fn_007314c0(
                    e,
                    crate::word_as(this.byte_add(0x114)),
                    crate::word_as(RESET_OPTIONS_CALLBACK),
                    crate::word_as(0u32),
                    crate::word_as(0x7fff_ffffu32)
                )
            );
        }
    } else if code == 0xf {
        let options = this.byte_add(0x114);
        if engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_7630,
            crate::interface::methods::startmenu_is_visible(e, crate::word_as(options))
        ) {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0073_14c0,
                crate::interface::barter_menu::fn_007314c0(
                    e,
                    crate::word_as(options),
                    crate::word_as(DELETE_OPTION_CALLBACK),
                    crate::word_as(0u32),
                    crate::word_as(0x7fff_ffffu32)
                )
            );
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007d_6160,
                crate::interface::startmenu_p2::fn_007d6160(e, crate::word_as(this))
            );
            typed_call!(crate::interface::FAMILY, 0x007d_01b0, crate::interface::menu_selection::populate_keyboard_controls(e, this); inline);
        }
    } else if code == 1 {
        engine_core::typed_call!(crate::interface::FAMILY, 0x007d5f80, crate::interface::framed::start_menu_hide_options_container(e, crate::word_as(this)); registers this);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_0700,
            crate::interface::operations::start_menu_choose_settings(e)
        );
    } else if code == 0 && !menu_flag(e, this.cast(), 0x10_0000) {
        engine_core::typed_call!(crate::interface::FAMILY, 0x007d5f80, crate::interface::framed::start_menu_hide_options_container(e, crate::word_as(this)); registers this);
        let pending = start_menu_global(e);
        if {
            let arg0 = pending.byte_add(0x144);
            engine_core::typed_call!(crate::interface::FAMILY, 0x0076_4e40, crate::interface::inventory_dialog::list_box_int_is_enabled(e, crate::word_as(arg0)); registers arg0)
        }
            .bool()
        {
            fade(e, pending.cast(), 0xe, 0);
            engine_core::typed_call!(crate::interface::FAMILY, 0x007d_7bd0, crate::interface::menu_lists::int_set_enabled(e, crate::word_as(pending.byte_add(0x144)), crate::word_as(0u32)); words pending.byte_add(0x144), 0u32);
        }
        fade(e, this.cast(), 1, 0);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_74f0,
            crate::interface::menu_lists::option_set_enabled(
                e,
                crate::word_as(this.byte_add(0xb4)),
                crate::word_as(0u32)
            )
        ; words this.byte_add(0xb4), 0u32);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_7b50,
            crate::interface::menu_lists::option_deselect_all(
                e,
                crate::word_as(this.byte_add(0xb4)),
                crate::word_as(1u32)
            )
        ; words this.byte_add(0xb4), 1u32);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_8810,
            crate::interface::menu_lists::file_entry_set_enabled(
                e,
                crate::word_as(this.byte_add(0x174)),
                crate::word_as(1u32)
            )
        ; words this.byte_add(0x174), 1u32);
        e.vcall(this.addr() + 0x174, 0, &args![0u32]);
        engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(this), 0x4_0000u32, 0u8); words this, 0x4_0000u32, 0u32);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_4df0,
            crate::interface::startmenu_p2::start_menu_update_highlighted_save_game_info(
                e,
                crate::word_as(this)
            )
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_8810,
            crate::interface::menu_lists::file_entry_set_enabled(
                e,
                crate::word_as(this.byte_add(0x174)),
                crate::word_as(0u32)
            )
        ; words this.byte_add(0x174), 0u32);
        fade(e, this.cast(), 6, 0);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_74f0,
            crate::interface::menu_lists::option_set_enabled(
                e,
                crate::word_as(this.byte_add(0xe4)),
                crate::word_as(0u32)
            )
        ; words this.byte_add(0xe4), 0u32);
        fade(e, this.cast(), 7, 0);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_74f0,
            crate::interface::menu_lists::option_set_enabled(
                e,
                crate::word_as(this.byte_add(0x84)),
                crate::word_as(1u32)
            )
        ; words this.byte_add(0x84), 1u32);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_7b50,
            crate::interface::menu_lists::option_deselect_all(
                e,
                crate::word_as(this.byte_add(0x84)),
                crate::word_as(1u32)
            )
        ; words this.byte_add(0x84), 1u32);
        fade(e, this.cast(), 5, 0);
        if menu_flag(e, this.cast(), 2) {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007d_6d70,
                crate::interface::components::startmenu_read_global_8(e)
            );
            engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(this), 2u32, 0u8); words this, 2u32, 0u32);
        }
    }
    if tile.is_null() {
        return;
    }
    let now = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_7fe0,
        crate::game_update::readers::ticks(e)
    );
    if now.wrapping_sub(e.global::<u32>(TICK_CREATED)) <= 500 {
        return;
    }
    let lists = [
        this.addr() + 0x84,
        this.addr() + 0xb4,
        this.addr() + 0xe4,
        this.addr() + 0x114,
    ];
    for list in lists {
        let item = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007e_1110,
            crate::interface::stats_menu::fn_007e1110(
                e,
                crate::word_as(list),
                crate::word_as(tile)
            )
        );
        if item != 0 && e.mem.u32(item + 8) != 0 {
            let choose = e.mem.u32(item + 8);
            if choose != CHOOSE_CONTROL_REMAP {
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x007d_7a80,
                    crate::interface::operations::startmenu_test(
                        e,
                        crate::word_as(list),
                        crate::word_as(tile)
                    )
                );
            }
            if list != this.addr() + 0xe4 && choose != CHOOSE_BACK {
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x007d_74f0,
                    crate::interface::menu_lists::option_set_enabled(
                        e,
                        crate::word_as(list),
                        crate::word_as(0u32)
                    )
                ; words list, 0u32);
            }
            e.call(choose, &args![]);
            let now = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_7fe0,
                crate::game_update::readers::ticks(e)
            );
            e.set_global(TICK_CREATED, now);
            return;
        }
    }
    let save = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007e_1110,
        crate::interface::stats_menu::fn_007e1110(
            e,
            crate::word_as(this.byte_add(0x174)),
            crate::word_as(tile)
        )
    );
    e.set(this, StartMenu::pSaveGame, Ptr::new(save));
    let confirm = save != 0
        && (menu_flag(e, this.cast(), 8)
            || !(engine_core::typed_call!(
                crate::save::FAMILY,
                0x0084_6b30,
                crate::save::save_file::is_corrupt(e, crate::word_as(save))
            ) != 0));
    if confirm {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_40a0,
            crate::interface::startmenu_p2::fn_007d40a0(e, crate::word_as(this))
        );
    } else if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_42f0,
        crate::interface::menu_manager_p2::fn_007242f0(
            e,
            crate::word_as(this.byte_add(0x174)),
            crate::word_as(tile)
        )
    ) && menu_flag(e, this.cast(), 8)
    {
        let count = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_6c40,
            crate::interface::small_units::fn_00726c40(e, crate::word_as(this.byte_add(0x174)))
        );
        if count > 1000
            && engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0072_6c40,
                crate::interface::small_units::fn_00726c40(e, crate::word_as(this.byte_add(0x174)))
            ) != 0
        {
            return;
        }
        let text = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(SETTING_SAVE_SELECTED))
        );
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(START_TRAIT_STRING), crate::word_as(text), 1u8); words tile, START_TRAIT_STRING, text, 1u32);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_8d60,
            crate::interface::operations::list_box_file_entry_set_selection(
                e,
                crate::word_as(this.byte_add(0x174)),
                crate::word_as(tile)
            )
        );
        let container = e.mem.u32(this.addr() + 0x40);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(container),
                crate::word_as(TRAIT_USER_0),
                crate::word_as(0u32)
            )
        );
        let menu = start_menu_global(e);
        engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(menu), 0x4000u32, 1u8); words menu, 0x4000u32, 1u32);
    } else if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_42f0,
        crate::interface::menu_manager_p2::fn_007242f0(
            e,
            crate::word_as(this.byte_add(0x144)),
            crate::word_as(tile)
        )
    ) && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007e_1110,
        crate::interface::stats_menu::fn_007e1110(
            e,
            crate::word_as(this.byte_add(0x144)),
            crate::word_as(tile)
        )
    ))
    .i32()
        == -1
    {
        let getter = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a2_5920,
            crate::dispatch::operations::initialize_globals_3(e)
        );
        let step = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, getter));

        let instance = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00af_2640,
            crate::crt::platform::system_utility(e)
        )
        .addr();
        let next = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x005d_fa10,
            crate::dispatch::forward::tesscriptfunctions_forward_dlc_system_utility_instance(
                e,
                crate::word_as(instance)
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00af_28f0,
            crate::dispatch::platform::open_store(e, crate::word_as(next), crate::word_as(step))
        );
    }
    let parent = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, tile));
    let item = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007e_1110,
        crate::interface::stats_menu::fn_007e1110(
            e,
            crate::word_as(this.byte_add(0x114)),
            crate::word_as(parent)
        )
    );
    let user_option = e
        .call(
            START_RT_DYNAMIC_CAST,
            &args![
                item,
                0u32,
                TYPE_DESCRIPTOR_OPTION,
                TYPE_DESCRIPTOR_USER_OPTION,
                0u32
            ],
        )
        .u32();
    if user_option == 0 {
        return;
    }
    let kind = e.mem.u32(user_option + 0x1c);
    let value = e.mem.u32(user_option + 0x14);
    let settings = e.mem.u32(user_option + 0x20);
    if code == 100 || code == 0x65 || kind == 0 || (kind == 1 && value < settings.wrapping_sub(1)) {
        let step: u32 = if code == 100 { u32::MAX } else { 1 };
        let moved = value.wrapping_add(settings).wrapping_add(step) % settings;
        e.mem.set_u32(user_option + 0x14, moved);
        e.set(this, StartMenu::pDirtyOption, Ptr::new(user_option));
        let menu_tile = e.mem.u32(this.addr() + 4);
        let brightness = tile_value(e, Ptr::new(menu_tile), TRAIT_BRIGHTNESS);
        set_tile_value(e, tile, TRAIT_BRIGHTNESS, brightness, 1);
    }
}

// Typed from 007cefc0
pub fn start_do_gamepad(e: &mut Engine, this: Ptr<StartMenu>, button: i32, _unused_1: u32) -> bool {
    if !(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_2450,
        crate::interface::interface_cpp::interface_is_top_menu_id(
            e,
            crate::word_as(START_MENU_CLASS)
        )
    ) != 0)
    {
        return false;
    }
    if menu_flag(e, this.cast(), 0x400) {
        return true;
    }
    if menu_flag(e, this.cast(), 0x8000) && menu_flag(e, this.cast(), 8) {
        return true;
    }
    let options = this.byte_add(0x114);
    if button > 0 {
        let loading = e.global::<u32>(LOADING_MENU);
        if menu_flag(e, this.cast(), 0x8_0000) && loading != 0 {
            return engine_core::typed_call!(crate::interface::FAMILY, 0x0078aa90, crate::interface::lanes::loadingmenu_clear(e, crate::word_as(loading)); registers loading).bool();
        }
        let mode = e.mem.u32(start_menu_global(e).addr() + 0x1c8);
        if mode == 3 && {
            let parameters = args![this.cast::<()>()];
            e.inline_helper().call(0x007c_e8f0, &parameters).bool()
        } {
            let item = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007a_1910,
                crate::interface::map_menu::fn_007a1910(e, crate::word_as(options))
            );
            let value = e.mem.u32(item + 0xc);
            let key = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_89c0,
                crate::interface::interface_manager_p2::fn_007189c0(e, crate::word_as(button))
            ))
            .u32();
            let key = key & 0xff;
            let main = e.global::<u32>(MAIN_OBJECT);
            let input = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0087_7720,
                crate::game_update::readers::controls(e, crate::word_as(main))
            );
            if engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a2_4fc0,
                crate::dispatch::unplaced_b_g2::controls_swap_bind_key(
                    e, crate::word_as(input), crate::word_as(value), 3, crate::word_as(key)
                ); words input, value, 3u32, key
            ) {
                if engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x004b_71d0,
                    crate::game_update::readers::platform_swap(e)
                ) {
                    let label_tile = e.mem.u32(this.addr() + 0x68);
                    engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x0070_0320,
                        crate::dispatch::tile::set_int(
                            e,
                            crate::word_as(label_tile),
                            crate::word_as(START_TRAIT_VISIBLE),
                            crate::word_as(0u32)
                        )
                    );
                } else {
                    let setting = e
                        .mem
                        .u32(CONTROL_MODE_LABELS + 4 * control_mode(e, this.cast()));
                    let text = engine_core::typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3df0,
                        crate::game_update::readers::setting_string(e, crate::word_as(setting))
                    );
                    let label_tile = e.mem.u32(this.addr() + 0x68);
                    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(label_tile), crate::word_as(START_TRAIT_STRING), crate::word_as(text), 1u8); words label_tile, START_TRAIT_STRING, text, 1u32);
                }
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x007d_74f0,
                    crate::interface::menu_lists::option_set_enabled(
                        e,
                        crate::word_as(options),
                        crate::word_as(1u32)
                    )
                ; words options, 1u32);
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x007d_7b50,
                    crate::interface::menu_lists::option_deselect_all(
                        e,
                        crate::word_as(options),
                        crate::word_as(1u32)
                    )
                ; words options, 1u32);
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0073_14c0,
                    crate::interface::barter_menu::fn_007314c0(
                        e,
                        crate::word_as(options),
                        crate::word_as(SET_KEY_LABEL_CALLBACK),
                        crate::word_as(0u32),
                        crate::word_as(0x7fff_ffffu32)
                    )
                );
                engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(this), 2u32, 1u8); words this, 2u32, 1u32);
                engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(this), 0x400_0000u32, 1u8); words this, 0x400_0000u32, 1u32);
                let tile = e.mem.u32(this.addr() + 0x3c);
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0070_0320,
                    crate::dispatch::tile::set_int(
                        e,
                        crate::word_as(tile),
                        crate::word_as(TRAIT_TARGET),
                        crate::word_as(1u32)
                    )
                );
            } else if engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_9030,
                crate::dispatch::tile_graph::get_menu_by_class(
                    e,
                    crate::word_as(BINDING_MENU_CLASS)
                )
            ) == 0
            {
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0071_7280,
                    crate::interface::interface_manager_p2::interface_manager_play_menu_sound(
                        e,
                        crate::word_as(0xau32)
                    )
                );
                let text = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x004c_69f0,
                    crate::dispatch::forward::inventorychanges_forward_string_object_to_chars(
                        e,
                        crate::word_as(SETTING_BINDING_TEXT)
                    )
                );
                let title = engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3df0,
                    crate::game_update::readers::setting_string(
                        e,
                        crate::word_as(SETTING_BINDING_TITLE)
                    )
                );
                engine_core::typed_call!(crate::interface::FAMILY, 0x0070_3e80, crate::interface::interface_cpp::fn_00703e80(e,&args![title, 0u32, 0u32, 0u32, 1u32, 0x12u32, 0.0f32, 0.0f32, text, 0u32]); words title, 0u32, 0u32, 0u32, 1u32, 0x12u32, 0.0f32, 0.0f32, text, 0u32);
            }
            return true;
        }
    }
    match button {
        3 | 4 => {
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007d_7580,
                crate::interface::menu_lists::option_is_enabled(e, crate::word_as(options))
            ))
            .bool()
                && e.vcall(options.addr(), 4, &args![]).u32() != 0
            {
                let id: u32 = if button != 4 { 101 } else { 100 };
                let highlighted = e.vcall(options.addr(), 4, &args![]).u32();
                let tile = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_3eb0,
                    crate::dispatch::tile_graph::get_child_by_id(
                        e,
                        crate::word_as(highlighted),
                        crate::word_as(id)
                    )
                )
                .addr();
                if tile != 0
                    && engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_40a0,
                        crate::dispatch::tile_graph::is_visible(e, crate::word_as(tile))
                    )
                    && engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_1230,
                        crate::dispatch::tile::is_true(
                            e,
                            crate::word_as(tile),
                            crate::word_as(TRAIT_TARGET)
                        )
                    )
                {
                    e.vcall(this.addr(), 0xc, &args![id, tile]);
                    engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_b110,
                        crate::dispatch::tile_graph::play_tile_sound(
                            e,
                            crate::word_as(tile),
                            crate::word_as(SOUND_ID_CLICK)
                        )
                    );
                    return true;
                }
                if id == 0x65 {
                    let item = engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x007a_1910,
                        crate::interface::map_menu::fn_007a1910(e, crate::word_as(options))
                    );
                    if item != 0 {
                        let item = engine_core::typed_call!(
                            crate::interface::FAMILY,
                            0x007a_1910,
                            crate::interface::map_menu::fn_007a1910(e, crate::word_as(options))
                        );
                        if e.mem.u32(item + 8) == CHOOSE_CONTROL_REMAP {
                            let highlighted = e.vcall(options.addr(), 4, &args![]).u32();
                            e.vcall(this.addr(), 0xc, &args![0xffff_ffffu32, highlighted]);
                            engine_core::typed_call!(
                                crate::dispatch::FAMILY,
                                0x00a0_b110,
                                crate::dispatch::tile_graph::play_tile_sound(
                                    e,
                                    crate::word_as(tile),
                                    crate::word_as(SOUND_ID_CLICK)
                                )
                            );
                            return true;
                        }
                    }
                }
            }
            false
        }
        5 | 9 => {
            let tile = e.mem.u32(this.addr() + 0x4c);
            if !menu_flag(e, this.cast(), 1)
                && engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1230,
                    crate::dispatch::tile::is_true(
                        e,
                        crate::word_as(tile),
                        crate::word_as(START_TRAIT_VISIBLE)
                    )
                )
                && tile_value(e, Ptr::new(tile), TRAIT_ALPHA) != 0.0
            {
                engine_core::typed_call!(crate::interface::FAMILY, 0x007d6550, crate::interface::menu_navigation::startmenu_update_system_utility_instance(e, crate::word_as(this)); registers this);
                let lazy: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x007c_b710,
                    crate::interface::methods::startmenu_construct(e)
                ))
                .ptr();
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x007c_f5c0,
                    crate::interface::lifecycle::startmenu_clear_field_4(e, crate::word_as(lazy))
                );
                return true;
            }
            false
        }
        0xb => {
            let tile = e.mem.u32(this.addr() + 0x64);
            if engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_40a0,
                crate::dispatch::tile_graph::is_visible(e, crate::word_as(tile))
            ) && engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1230,
                crate::dispatch::tile::is_true(
                    e,
                    crate::word_as(tile),
                    crate::word_as(TRAIT_TARGET)
                )
            ) {
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_b110,
                    crate::dispatch::tile_graph::play_tile_sound(
                        e,
                        crate::word_as(tile),
                        crate::word_as(SOUND_ID_CLICK)
                    )
                );
                e.vcall(this.addr(), 0xc, &args![0xfu32, tile]);
                return true;
            }
            false
        }
        0xc => {
            let tile = e.mem.u32(this.addr() + 0x38);
            if engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_40a0,
                crate::dispatch::tile_graph::is_visible(e, crate::word_as(tile))
            ) && engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1230,
                crate::dispatch::tile::is_true(
                    e,
                    crate::word_as(tile),
                    crate::word_as(TRAIT_TARGET)
                )
            ) {
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_b110,
                    crate::dispatch::tile_graph::play_tile_sound(
                        e,
                        crate::word_as(tile),
                        crate::word_as(SOUND_ID_CLICK)
                    )
                );
                e.vcall(this.addr(), 0xc, &args![4u32, tile]);
                return true;
            }
            false
        }
        0xf | 0x10 => {
            if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007d_7580,
                crate::interface::menu_lists::option_is_enabled(e, crate::word_as(options))
            ))
            .bool()
            {
                return false;
            }
            let item = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007a_1910,
                crate::interface::map_menu::fn_007a1910(e, crate::word_as(options))
            );
            let user_option = e
                .call(
                    START_RT_DYNAMIC_CAST,
                    &args![
                        item,
                        0u32,
                        TYPE_DESCRIPTOR_OPTION,
                        TYPE_DESCRIPTOR_USER_OPTION,
                        0u32
                    ],
                )
                .u32();
            if user_option == 0 || e.mem.u32(user_option + 0x1c) != 2 {
                return false;
            }
            let highlighted = e.vcall(options.addr(), 4, &args![]).u32();
            let slider = tile_value(e, Ptr::new(highlighted), TRAIT_USER_1);
            let scaled = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_d510,
                crate::forms::inventory_stacks::round_to_multiple(
                    e,
                    crate::word_as(slider),
                    crate::word_as(1.0f32)
                )
            ))
            .f64();
            let mut delta = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, scaled)
            ))
            .i32();
            let mut id: u32 = 0x65;
            if button == 0xf {
                delta = delta.wrapping_neg();
                id = 100;
            }
            let value = (e.mem.u32(user_option + 0x14) as i32).wrapping_add(delta);
            let count = e.mem.u32(user_option + 0x20);
            let value = if value < 0 {
                0
            } else if (value as u32) >= count {
                count.wrapping_sub(1)
            } else {
                value as u32
            };
            e.mem.set_u32(user_option + 0x14, value);
            e.set(this, StartMenu::pDirtyOption, Ptr::new(user_option));
            let highlighted = e.vcall(options.addr(), 4, &args![]).u32();
            let tile = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_3eb0,
                crate::dispatch::tile_graph::get_child_by_id(
                    e,
                    crate::word_as(highlighted),
                    crate::word_as(id)
                )
            )
            .addr();
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_b110,
                crate::dispatch::tile_graph::play_tile_sound(
                    e,
                    crate::word_as(tile),
                    crate::word_as(SOUND_ID_CLICK)
                )
            );
            true
        }
        _ => false,
    }
}

// Typed from 007cf9a0
pub fn start_do_idle(e: &mut Engine, this: Ptr<StartMenu>) {
    let gate = e.global::<u32>(IDLE_GATE_OBJECT);
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007c_fd00,
        crate::interface::fields::startmenu_read_u8_at_49(e, crate::word_as(Ptr::<()>::new(gate)))
    ) == 0
    {
        return;
    }
    let child = e.global::<u32>(CHILD_MENU);
    if child != 0 {
        e.vcall(child, 0x2c, &args![]);
        let child = e.global::<u32>(CHILD_MENU);
        if engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007e_6760,
            crate::interface::methods::has_entered_name(e, crate::word_as(child))
        ) {
            let child = e.global::<u32>(CHILD_MENU);
            if child != 0 {
                e.vcall(child, 0, &args![1u32]);
            }
            e.set_global(CHILD_MENU, 0u32);
        }
    }
    let loading = e.global::<u32>(LOADING_MENU);
    if loading != 0 {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0078_9820,
            crate::interface::loading_menu::loading_menu_update(e, crate::word_as(loading))
        );
        if menu_flag(e, this.cast(), 0x8_0000)
            && engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_8110,
                crate::cell_refs::tes_p2::fn_00458110(e, crate::word_as(loading), 0u32)
            )
        {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0078_a5a0,
                crate::interface::loading_menu::loading_menu_make_load_screen_list(
                    e,
                    crate::word_as(loading)
                )
            );
            engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(this), 0x8_0000u32, 0u8); words this, 0x8_0000u32, 0u32);
            engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(this), 0x10u32, 1u8); words this, 0x10u32, 1u32);
        }
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_5830,
        crate::interface::startmenu_p2::fn_007d5830(e, crate::word_as(this))
    );
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_52a0,
        crate::interface::startmenu_p2::fn_007d52a0(e, crate::word_as(this))
    ) {
        return;
    }
    if menu_flag(e, this.cast(), 0x1_0000) {
        let tile = e.mem.u32(this.addr() + 0x34);
        if engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_7fc0,
            crate::dispatch::tile_graph::get_fade_finished(
                e,
                crate::word_as(tile),
                crate::word_as(TRAIT_ALPHA)
            )
        ) {
            let alpha = tile_value(e, Ptr::new(tile), TRAIT_ALPHA);
            if alpha == 0.0
                && engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_9030,
                    crate::dispatch::tile_graph::get_menu_by_class(
                        e,
                        crate::word_as(CREDITS_MENU_CLASS)
                    )
                ) == 0
            {
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0078_d020,
                    crate::interface::operations::loading_menu_resume_background_thread(e)
                );
                engine_core::typed_call!(super::FAMILY, 0x0075_f2a0, super::credits::create(e));
            }
        }
        return;
    }
    let idle_handled = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_5af0,
        crate::interface::startmenu_p2::start_menu_save_load_idle(e, crate::word_as(this))
    );
    if !idle_handled && menu_flag(e, this.cast(), 0xc000) {
        if menu_flag(e, this.cast(), 0x4000) {
            let message = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_9030,
                crate::dispatch::tile_graph::get_menu_by_class(
                    e,
                    crate::word_as(BINDING_MENU_CLASS)
                )
            );
            let mut shown = false;
            if message != 0 {
                let menu = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_3c90,
                    crate::dispatch::tile_graph::get_menu(e, crate::word_as(message))
                )
                .addr();
                if crate::forms::unplaced_a_005::read_word_24(e, menu) == 1 {
                    engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(this), 0x4000u32, 0u8); words this, 0x4000u32, 0u32);
                    engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(this), 0x8000u32, 1u8); words this, 0x8000u32, 1u32);
                    let now = engine_core::typed_call!(
                        crate::game_update::FAMILY,
                        0x0045_7fe0,
                        crate::game_update::readers::ticks(e)
                    );
                    e.set_global(FADE_DEADLINE, now.wrapping_add(3000));
                    engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x007d_6d70,
                        crate::interface::components::startmenu_read_global_8(e)
                    );
                    shown = true;
                }
            }
            if !shown
                && engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x007a_92a0,
                    crate::interface::components::messagemenu_read_global_entry_list(e)
                )
                .addr()
                    == 0
            {
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x007d_6d70,
                    crate::interface::components::startmenu_read_global_8(e)
                );
                engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(this), 0x4000u32, 0u8); words this, 0x4000u32, 0u32);
                engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(this), 2u32, 0u8); words this, 2u32, 0u32);
            }
        } else {
            let now = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_7fe0,
                crate::game_update::readers::ticks(e)
            );
            if now >= e.global::<u32>(FADE_DEADLINE) {
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0070_4000,
                    crate::interface::interface_cpp::interface_close_message_menu(e)
                );
                engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(this), 0x8000u32, 0u8); words this, 0x8000u32, 0u32);
                engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(this), 2u32, 0u8); words this, 2u32, 0u32);
            }
        }
    }
    let dirty = e.get(this, StartMenu::pDirtyOption);
    if !dirty.is_null() {
        engine_core::typed_call!(crate::interface::FAMILY, 0x007d4ce0, crate::interface::framed::start_menu_display_option(e, crate::word_as(this), crate::word_as(dirty), crate::word_as(0u32)); registers this, dirty, 0u32);
        let change = e.mem.u32(dirty.addr() + 0x2c);
        if change != 0 {
            e.call(change, &args![dirty]);
            engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(this), 2u32, 1u8); words this, 2u32, 1u32);
        }
        e.set(this, StartMenu::pDirtyOption, Ptr::NULL);
    }
    if menu_flag(e, this.cast(), 0x80_0000) {
        let message = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_9030,
            crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(BINDING_MENU_CLASS))
        );
        let menu = if message == 0 {
            0
        } else {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_3c90,
                crate::dispatch::tile_graph::get_menu(e, crate::word_as(message))
            )
            .addr()
        };
        if menu != 0 && crate::forms::unplaced_a_005::read_word_24(e, menu) == 1 {
            let owner = start_menu_global(e);
            engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(owner), 0x80_0000u32, 0u8); words owner, 0x80_0000u32, 0u32);
            let instance = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00af_2640,
                crate::crt::platform::system_utility(e)
            )
            .addr();
            let next = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x005d_fa10,
                crate::dispatch::forward::tesscriptfunctions_forward_dlc_system_utility_instance(
                    e,
                    crate::word_as(instance)
                )
            );
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00af_2b10,
                crate::dispatch::platform::report_packages(
                    e,
                    crate::word_as(next),
                    0u32,
                    ENUMERATE_DOWNLOADS_CALLBACK
                )
            );
        }
    }
}

// Typed from 007cfe40
pub fn set_key_label(e: &mut Engine, tile: Ptr, item: Ptr) {
    let menu = start_menu_global(e);
    if menu.is_null() {
        return;
    }

    e.with_stack(0x28, |e, frame| {
        let text = Ptr::new(frame.addr() + 0x14);
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_37b0, crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(text)));
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0070_0320, crate::dispatch::tile::set_int(e, crate::word_as(tile), crate::word_as(TRAIT_USER_0), crate::word_as(1u32)));
        let mode = control_mode(e, menu);
        let value = e.mem.u32(item.addr() + 0xc);
        let main = e.global::<u32>(MAIN_OBJECT);
        let input = engine_core::typed_call!(crate::game_update::FAMILY, 0x0087_7720, crate::game_update::readers::controls(e, crate::word_as(main)));
        let key = engine_core::typed_call!(crate::interface::FAMILY, 0x0070_3be0, crate::interface::interface_cpp::fn_00703be0(e, crate::word_as(input), crate::word_as(value), crate::word_as(mode)));
        let key_word = u32::from(key);
        let menu = start_menu_global(e);
        let table_name = |e: &mut Engine, table: u32| -> Option<u32> {
            let setting = e.mem.u32(table + 4 * key_word);
            if setting == 0 {
                None
            } else {
                Some(engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3df0, crate::game_update::readers::setting_string(e, crate::word_as(setting))))
            }
        };
        if key == 0xff {
            engine_core::typed_call!(crate::magic::FAMILY, 0x004037f0, crate::magic::effect_processing::bs_string_set(e, crate::word_as(text), crate::word_as(TEXT_EMPTY), crate::word_as(0u32)); registers text, TEXT_EMPTY, 0u32);
        } else if mode == 0 && key_word < 0xee && e.mem.u32(KEY_NAMES_KEYBOARD + 4 * key_word) != 0
        {
            let name = table_name(e, KEY_NAMES_KEYBOARD).unwrap_or(0);
            format_key_text(e, text, FORMAT_STRING, name);
        } else if control_mode(e, menu) == 1
            && key_word < 9
            && e.mem.u32(KEY_NAMES_MOUSE + 4 * key_word) != 0
        {
            let name = table_name(e, KEY_NAMES_MOUSE).unwrap_or(0);
            format_key_text(e, text, FORMAT_STRING, name);
        } else if control_mode(e, menu) == 2 {
            let input = engine_core::typed_call!(crate::game_update::FAMILY, 0x0087_7720, crate::game_update::readers::controls(e, crate::word_as(main)));
            let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a2_36b0, crate::dispatch::components::get_u32_2(e, crate::word_as(input), crate::word_as(0u32)))).i32();
            if (key_word as i32) < count {
                let name = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3df0, crate::game_update::readers::setting_string(e, crate::word_as(SETTING_KEY_NUMBER)));
                engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![text, FORMAT_STRING_NUMBER, name, key_word + 1]); words text, FORMAT_STRING_NUMBER, name, key_word + 1);
            } else if (0x20..0x28).contains(&key_word)
                && e.mem.u32(KEY_NAMES_PAD + 4 * key_word) != 0
            {
                let name = table_name(e, KEY_NAMES_PAD).unwrap_or(0);
                format_key_text(e, text, FORMAT_STRING, name);
            } else {
                engine_core::typed_call!(crate::magic::FAMILY, 0x004037f0, crate::magic::effect_processing::bs_string_set(e, crate::word_as(text), crate::word_as(TEXT_EMPTY), crate::word_as(0u32)); registers text, TEXT_EMPTY, 0u32);
            }
        } else if control_mode(e, menu) == 3 {
            match GLOW_BUTTON_NAMES.iter().find(|(id, _)| *id == key_word) {
                Some((_, name)) => {
                    format_key_text(e, text, FORMAT_GLOW_BUTTON, *name);
                    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0070_0320, crate::dispatch::tile::set_int(e, crate::word_as(tile), crate::word_as(TRAIT_USER_0), crate::word_as(2u32)));
                }
                None => format_key_text(e, text, FORMAT_NUMBER, key_word),
            }
        } else {
            format_key_text(e, text, FORMAT_NUMBER, key_word);
        }
        let characters = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text));
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(TRAIT_USER_1), crate::word_as(characters), 1u8); words tile, TRAIT_USER_1, characters, 1u32);
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_37d0, crate::magic::lifecycle::destruct(e, crate::word_as(text)));
    });
}

// Typed from 007d01b0
pub fn populate_keyboard_controls(e: &mut Engine, this: Ptr<StartMenu>) {
    let options = this.byte_add(0x114);
    e.vcall(options.addr(), 0x1c, &args![]);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_74f0,
        crate::interface::menu_lists::option_set_enabled(
            e,
            crate::word_as(options),
            crate::word_as(1u32)
        )
    ; words options, 1u32);
    e.with_stack(4, |e, counter| {
        e.mem.set_u32(counter.addr(), 0);
        while (e.mem.u32(counter.addr()) as i32) < 0x1c {
            let index = e.mem.u32(counter.addr());
            let mode = control_mode(e, this.cast());
            let wanted = if mode == 3 {
                matches!(
                    index,
                    0xe | 5 | 4 | 7 | 8 | 0xc | 0xd | 0xf | 6 | 0x10 | 0x1b
                )
            } else {
                typed_call!(crate::interface::FAMILY, 0x007d_03a0, crate::interface::menu_selection::accepts_keyboard_control(e, index); inline)
            };
            if wanted {
                let block = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, 0x10u32)).addr();
                let option = if block == 0 {
                    0
                } else {
                    let setting = e.mem.u32(OPTION_LABELS + 4 * index);
                    let text = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3df0, crate::game_update::readers::setting_string(e, crate::word_as(setting)));
                    engine_core::typed_call!(crate::interface::FAMILY, 0x007c_e620, crate::interface::lifecycle::startmenu_option(e, crate::word_as(Ptr::<()>::new(block)), crate::word_as(text), crate::word_as(CONTROL_CHOOSE), crate::word_as(index))).addr()
                };
                let label = e.mem.u32(option + 4);
                let item = engine_core::typed_call!(crate::interface::FAMILY,0x007d_6ff0,crate::interface::menu_lists::option_add_item(e,crate::word_as(options),crate::word_as(option),crate::word_as(label),crate::word_as(0u32),crate::word_as(TEXT_ITEM_TEMPLATE))).addr();
                let setting = e.mem.u32(OPTION_LABELS + 4 * index);
                let text = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3df0, crate::game_update::readers::setting_string(e, crate::word_as(setting)));
                engine_core::typed_call!(crate::interface::FAMILY, 0x0070_7e10, crate::interface::interface_cpp_p2::fn_00707e10(e, crate::word_as(item), crate::word_as(text)));
            }
            engine_core::typed_call!(crate::interface::FAMILY, 0x007d_c0a0, crate::interface::stats_menu::fn_007dc0a0(e, crate::word_as(counter)));
        }
    });
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0073_14c0,
        crate::interface::barter_menu::fn_007314c0(
            e,
            crate::word_as(options),
            crate::word_as(SET_KEY_LABEL_CALLBACK),
            crate::word_as(0u32),
            crate::word_as(0x7fff_ffffu32)
        )
    );
    if !engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    ) {
        let mode = control_mode(e, this.cast());
        let setting = e.mem.u32(CONTROL_MODE_LABELS + 4 * mode);
        let text = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(setting))
        );
        let tile = e.mem.u32(this.addr() + 0x68);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(START_TRAIT_STRING), crate::word_as(text), 1u8); words tile, START_TRAIT_STRING, text, 1u32);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(START_TRAIT_VISIBLE),
                crate::word_as(1u32)
            )
        );
    }
}

// Typed from 007d03a0
pub fn accepts_keyboard_control(_e: &mut Engine, index: u32) -> bool {
    matches!(index, 0..=0x10 | 0x12 | 0x19 | 0x1a | 0x1b)
}

// Typed from 007d0770
pub fn start_choose_help(e: &mut Engine) {
    let menu = start_menu_global(e);
    let tile = e.mem.u32(menu.addr() + 0x50);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(START_TRAIT_VISIBLE),
            crate::word_as(1u32)
        )
    );
    let mut found = 0u32;
    let mut depth = 0u32;
    while found == 0 && depth < 10 {
        let manager = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::platform_swap_word(e)
        );
        let entry = engine_core::typed_call!(crate::interface::FAMILY, 0x00714f70, crate::interface::framed::interface_manager_get_enter_stack(e, crate::word_as(manager), crate::word_as(depth)); registers manager, depth).u32();
        if entry
            == engine_core::typed_call!(
                super::FAMILY,
                0x0070_ede0,
                super::unplaced_a_012::constant_menu_id_3f5(e)
            )
        {
            break;
        }
        let mut index = 0x29;
        if entry == 1 {
            for class in [0x3ebu32, 0x40b, 0x3ea, 0x3ff] {
                if (engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0070_2680,
                    crate::interface::interface_cpp::interface_is_menu_id_visible(
                        e,
                        crate::word_as(class),
                        0u32
                    )
                ) != 0)
                {
                    let manager = engine_core::typed_call!(
                        crate::game_update::FAMILY,
                        0x004b_7210,
                        crate::game_update::readers::platform_swap_word(e)
                    );
                    index = typed_call!(crate::interface::FAMILY, 0x007d_09c0, crate::interface::menu_selection::find_help_page(e, Ptr::new(manager + HELP_TABLE_OFFSET), class); inline);
                    break;
                }
            }
        } else {
            let manager = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x004b_7210,
                crate::game_update::readers::platform_swap_word(e)
            );
            index = typed_call!(crate::interface::FAMILY, 0x007d_09c0, crate::interface::menu_selection::find_help_page(e, Ptr::new(manager + HELP_TABLE_OFFSET), entry); inline);
        }
        let looked_up = (index as i32) < 0x29;
        if looked_up {
            let form = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(index + 0x168))
            );
            let candidate = e
                .call(
                    START_RT_DYNAMIC_CAST,
                    &args![
                        form,
                        0u32,
                        TYPE_DESCRIPTOR_FORM,
                        TYPE_DESCRIPTOR_FORM_DERIVED_A,
                        0u32
                    ],
                )
                .u32();
            if candidate != 0 {
                let gamepad = u32::from(engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x004b_71d0,
                    crate::game_update::readers::platform_swap(e)
                ));
                let companion_id = 0x163 + gamepad * 2;
                let companion_form = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_39c0,
                    crate::forms::tesform::form_by_id(e, crate::word_as(companion_id))
                );
                let companion = e
                    .call(
                        START_RT_DYNAMIC_CAST,
                        &args![
                            companion_form,
                            0u32,
                            TYPE_DESCRIPTOR_FORM,
                            TYPE_DESCRIPTOR_FORM_DERIVED_B,
                            0u32
                        ],
                    )
                    .u32();
                if companion != 0 {
                    let mut listed = false;
                    let mut node = engine_core::typed_call!(
                        crate::scripts::FAMILY,
                        0x0050_0940,
                        crate::scripts::run::plus_18(e, crate::word_as(companion))
                    );
                    while node != 0 {
                        let slot = node_item(e, node);
                        if e.mem.u32(slot.addr()) == 0 {
                            break;
                        }
                        let slot = node_item(e, node);
                        if e.mem.u32(slot.addr()) == candidate {
                            listed = true;
                            break;
                        }
                        node = node_next(e, node);
                    }
                    if !listed {
                        depth += 1;
                        continue;
                    }
                }
            }
            found = candidate;
        }
        depth += 1;
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007e_8890,
        crate::interface::tutorialmenu::tutorial_menu_create(
            e,
            crate::word_as(found),
            crate::word_as(1u32)
        )
    );
}

// Typed from 007d09c0
pub fn find_help_page(e: &mut Engine, table: Ptr, class: u32) -> u32 {
    let mut index = 0u32;
    while (index as i32) < 0x29
        && ((e.mem.u32(table.addr() + 4 * index) >> 2) & 0x3f) + 0x3e9 != class
    {
        index += 1;
    }
    index
}

// Typed from 007d0a70
pub fn start_choose_main_menu(e: &mut Engine) {
    let menu = start_menu_global(e);
    if !menu.is_null() {
        e.vcall(menu.addr(), 0, &args![1u32]);
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_3610,
        crate::interface::interface_cpp::interface_hide_menus(e)
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_6320,
        crate::interface::interface_cpp_p2::interface_close_all_support_menus(e, 0u32)
    );
    let audio = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    engine_core::typed_call!(
        crate::audio::FAMILY,
        0x00ad_84e0,
        crate::audio::bsaudio::bs_audio_kill_all_of_type(
            e,
            crate::word_as(audio),
            0xffff_ffffu32,
            0u32
        )
    );
    engine_core::typed_call!(
        crate::audio::FAMILY,
        0x0082_fa30,
        crate::audio::media::fallout_audio_media_media_clear(e)
    );
    let object = e.global::<u32>(PLAYER);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_98a0,
        crate::ai::playercharacter_p4::fn_009698a0(e, crate::word_as(object))
    );
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_5920,
        crate::dispatch::operations::initialize_globals_3(e)
    ) != 0
    {
        let object = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a2_5920,
            crate::dispatch::operations::initialize_globals_3(e)
        );
        engine_core::typed_call!(crate::interface::FAMILY, 0x007d_0bd0, crate::interface::fields::startmenu_write_u8_at_88(e, crate::word_as(Ptr::<()>::new(object)), crate::word_as(0u8)); words Ptr::<()>::new(object), 0u8);
        let object = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a2_5920,
            crate::dispatch::operations::initialize_globals_3(e)
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_0bb0,
            crate::interface::fields::startmenu_write_u8_at_87(
                e,
                crate::word_as(Ptr::<()>::new(object))
            )
        );
    }
    e.mem.set_u8(MAIN_MENU_BYTE, 1);
    let main = e.global::<u32>(MAIN_OBJECT);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_0b90,
        crate::interface::fields::startmenu_write_u8_at_2(e, crate::word_as(Ptr::<()>::new(main)))
    );

    e.site(0x007d_0b17, &[]);
    let texture_owner = e.global::<u32>(TEXTURE_OWNER);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_7d70, crate::cell_refs::tes_p2::fn_00457d70(e, crate::word_as(texture_owner), 1u8, engine_core::Ptr::new(0), 0u8); words texture_owner, 1u32, 0u32, 0u32);
    e.with_stack(0x40, |e, name| {
        engine_core::typed_call!(crate::crt::FAMILY, 0x0040_3d30, crate::crt::mem::memset_wrapper(e, crate::word_as(name), crate::word_as(0u32), 0x40u32));
        e.call(
            STRING_COPY_NARROW,
            &args![name, 0x40u32, TEXT_MAIN_TITLE_MUSIC],
        );
        engine_core::typed_call!(crate::interface::FAMILY, 0x0076_1460, crate::interface::fields::creditsmenu_write_global_u8(e, 1u8); words 1u32);
        engine_core::typed_call!(crate::audio::FAMILY, 0x0083_00c0, crate::audio::media::fn_008300c0(e, crate::word_as(8u32), crate::word_as(name), 0x1388u32, 1u8, 1u8, 0.0f32, 0u32); words 8u32, name, 0x1388u32, 1u32, 1u32, 0.0f32, 0u32);
        engine_core::typed_call!(crate::audio::FAMILY, 0x0083_04c0, crate::audio::media::fn_008304c0(e));
    });
}

// Typed from 007d0bf0
pub fn hide_menu_models(e: &mut Engine) {
    let manager = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    let root = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(manager))
    )
    .addr();
    let model = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0056_c7f0,
        crate::scene::helpers::held_at_2c(e, crate::word_as(root))
    );
    engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(model), 1u8); words model, 1u32);
    let word = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, manager));
    let model = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0056_c7f0,
        crate::scene::helpers::held_at_2c(e, crate::word_as(word))
    );
    engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(model), 1u8); words model, 1u32);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_3fb0,
        crate::interface::interface_manager::fn_00713fb0(
            e,
            crate::word_as(manager),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    let main = e.global::<u32>(MAIN_OBJECT);
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_6cb0,
        crate::scripts::fields::tesscriptfunctions_write_u8_at_1(e, crate::word_as(main))
    );

    e.site(0x007d_0c3e, &[]);
}

// Typed from 007d0e40
pub fn start_choose_back(e: &mut Engine) {
    let menu = start_menu_global(e);
    if menu.is_null() {
        return;
    }
    if !engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_7630,
        crate::interface::methods::startmenu_is_visible(e, crate::word_as(menu.byte_add(0x84)))
    ) {
        return;
    }
    let menu = start_menu_global(e);
    if menu_flag(e, menu, 0x20000) {
        let text = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(SETTING_BINDING_TEXT))
        );
        let title = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(
                e,
                crate::word_as(CONTROL_REMAP_TITLE_SETTING)
            )
        );
        engine_core::typed_call!(crate::interface::FAMILY, 0x0070_3e80, crate::interface::interface_cpp::fn_00703e80(e,&args![title, 0u32, 0u32, 0u32, 0u32, 0x12u32, 0.0f32, 0.0f32, text, 0u32]); words title, 0u32, 0u32, 0u32, 0u32, 0x12u32, 0.0f32, 0.0f32, text, 0u32);
    }
    let menu = start_menu_global(e);
    engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(menu), 0x20000u32, 0u8); words menu, 0x20000u32, 0u32);
    let menu = start_menu_global(e);
    engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(menu), 0x20_0000u32, 0u8); words menu, 0x20_0000u32, 0u32);
    let menu = start_menu_global(e);
    let tile = e.mem.u32(menu.addr() + 0x50);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(START_TRAIT_VISIBLE),
            crate::word_as(0u32)
        )
    );
    let menu = start_menu_global(e);
    let mut hide_options = e
        .call(LIST_BOX_IS_ENABLED, &args![menu.byte_add(0x114)])
        .bool();
    if !hide_options {
        let menu = start_menu_global(e);
        hide_options = menu_flag(e, menu, 0x1000);
    }
    if hide_options {
        let menu = start_menu_global(e);
        engine_core::typed_call!(crate::interface::FAMILY, 0x007d5f80, crate::interface::framed::start_menu_hide_options_container(e, crate::word_as(menu)); registers menu);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_0700,
            crate::interface::operations::start_menu_choose_settings(e)
        );
        return;
    }
    match back_stage(e) {
        BackStage::Confirm => {
            let menu = start_menu_global(e);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007d_74f0,
                crate::interface::menu_lists::option_set_enabled(
                    e,
                    crate::word_as(menu.byte_add(0xe4)),
                    crate::word_as(0u32)
                )
            ; words menu.byte_add(0xe4), 0u32);
            let menu = start_menu_global(e);
            fade(e, menu, 7, 0);
            let menu = start_menu_global(e);
            if engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007d_7630,
                crate::interface::methods::startmenu_is_visible(
                    e,
                    crate::word_as(menu.byte_add(0x174))
                )
            ) {
                let menu = start_menu_global(e);
                engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(menu), 0x40000u32, 1u8); words menu, 0x40000u32, 1u32);
                return;
            }
        }
        BackStage::Settings => {
            let menu = start_menu_global(e);
            fade(e, menu, 1, 0);
            let menu = start_menu_global(e);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007d_74f0,
                crate::interface::menu_lists::option_set_enabled(
                    e,
                    crate::word_as(menu.byte_add(0xb4)),
                    crate::word_as(0u32)
                )
            ; words menu.byte_add(0xb4), 0u32);
        }
        BackStage::Downloads => {
            let menu = start_menu_global(e);
            fade(e, menu, 0xe, 0);
            let menu = start_menu_global(e);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007d_7bd0,
                crate::interface::menu_lists::int_set_enabled(
                    e,
                    crate::word_as(menu.byte_add(0x144)),
                    crate::word_as(0u32)
                )
            ; words menu.byte_add(0x144), 0u32);
        }
        BackStage::SaveLoad => {
            let menu = start_menu_global(e);
            {
                let parameters = args![menu.cast::<()>()];
                e.inline_helper().call(0x007c_fd20, &parameters);
            };
            let menu = start_menu_global(e);
            e.vcall(menu.addr() + 0x174, 0, &args![0u32]);
            let menu = start_menu_global(e);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007d_4df0,
                crate::interface::startmenu_p2::start_menu_update_highlighted_save_game_info(
                    e,
                    crate::word_as(menu)
                )
            );
            let menu = start_menu_global(e);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007d_8810,
                crate::interface::menu_lists::file_entry_set_enabled(
                    e,
                    crate::word_as(menu.byte_add(0x174)),
                    crate::word_as(0u32)
                )
            ; words menu.byte_add(0x174), 0u32);
            let menu = start_menu_global(e);
            fade(e, menu, 6, 0);
            let menu = start_menu_global(e);
            e.vcall(menu.addr() + 0x174, 0x1c, &args![]);
        }
        BackStage::Main => {
            if !engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_4040,
                crate::cell_refs::operations::interface_manager_read_global(e)
            ) {
                return;
            }
            let menu = start_menu_global(e);
            if menu_flag(e, menu, 4) {
                return;
            }
            typed_call!(crate::interface::FAMILY, 0x007c_e7a0, crate::interface::menu_selection::start_close(e, 1); inline);
            return;
        }
        BackStage::Nothing => {
            let menu = start_menu_global(e);
            if menu_flag(e, menu, 0x40000) {
                return;
            }
        }
    }
    let menu = start_menu_global(e);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_74f0,
        crate::interface::menu_lists::option_set_enabled(
            e,
            crate::word_as(menu.byte_add(0x84)),
            crate::word_as(1u32)
        )
    ; words menu.byte_add(0x84), 1u32);
    let menu = start_menu_global(e);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_7b50,
        crate::interface::menu_lists::option_deselect_all(
            e,
            crate::word_as(menu.byte_add(0x84)),
            crate::word_as(1u32)
        )
    ; words menu.byte_add(0x84), 1u32);
    let menu = start_menu_global(e);
    fade(e, menu, 5, 0);
    let menu = start_menu_global(e);
    if menu_flag(e, menu, 2) {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_6d70,
            crate::interface::components::startmenu_read_global_8(e)
        );
        let menu = start_menu_global(e);
        engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(menu), 2u32, 0u8); words menu, 2u32, 0u32);
    }
}

// Typed from 007d19c0
pub fn update_range_slider(e: &mut Engine, option: Ptr) {
    if menu_exists_with_flag(e, 0x20) {
        let min = setting_float(e, SLIDER_MINIMUM_SETTING);
        let max = setting_float(e, SLIDER_MAXIMUM_SETTING);
        let ratio = slider_ratio(e, option);
        let value = range_value(min, max, ratio);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c2d0,
            crate::cell_refs::reference_updates::renderer_initialize_gamma(
                e,
                crate::word_as(value)
            )
        );
    } else {
        let current = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x007d_1b30,
            crate::dispatch::forward::startmenu_forward_float_at_object(e)
        );

        let diff = f64::from(current) - f64::from(setting_float(e, SLIDER_MINIMUM_SETTING));
        let max = setting_float(e, SLIDER_MAXIMUM_SETTING);
        let min = setting_float(e, SLIDER_MINIMUM_SETTING);
        let first = super::narrow(diff / (f64::from(max) - f64::from(min)));
        let last = last_step(e, option);
        let value = slider_step_index(e, super::narrow(last * f64::from(first)));
        e.mem.set_u32(option.addr() + 0x14, value);
        let min = setting_float(e, SLIDER_MINIMUM_SETTING);
        let diff = 1.0 - f64::from(min);
        let max = setting_float(e, SLIDER_MAXIMUM_SETTING);
        let min = setting_float(e, SLIDER_MINIMUM_SETTING);
        let second = super::narrow(diff / (f64::from(max) - f64::from(min)));
        let last = last_step(e, option);
        let default = slider_step_index(e, super::narrow(last * f64::from(second)));
        e.mem.set_u32(option.addr() + 0x18, default);
    }
}

// Typed from 007d32b0
pub fn start_confirm_new_game(e: &mut Engine) {
    let text = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(NEW_GAME_QUEST_ID_STRING))
    );
    let value = e.with_stack(4, |e, end| {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_8d08,
            crate::crt::text::strtol(
                e,
                crate::word_as(text),
                crate::word_as(end),
                crate::word_as(0x10u32)
            )
        ))
        .u32()
    });
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(value))
    );
    let mut quest = 0;
    let player = e.global::<u32>(PLAYER);
    if player != 0 {
        engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_1530, crate::scripts::methods::tesscriptfunctions_clear_player_flags_66d_2(e, crate::word_as(player), 0u8); words player, 0u32);
        let player = e.global::<u32>(PLAYER);
        engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_14d0, crate::scripts::methods::tesscriptfunctions_clear_player_flags_66d(e, crate::word_as(player), 1u8); words player, 1u32);
    }
    if form != 0 && engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32() == 0x47 {
        quest = e
            .call(
                START_RT_DYNAMIC_CAST,
                &args![
                    form,
                    0u32,
                    TYPE_DESCRIPTOR_FORM,
                    TYPE_DESCRIPTOR_QUEST,
                    0u32
                ],
            )
            .u32();
    }

    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        if let Some(answer) = e.site(0x007d_333b, &[quest]) {
            quest = answer;
        }
    }
    if quest == 0 {
        let text = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(
                e,
                crate::word_as(NEW_GAME_QUEST_ID_STRING)
            )
        );
        e.call(LOG_MESSAGE, &args![TEXT_QUEST_NOT_FOUND, text]);
        typed_call!(crate::interface::FAMILY, 0x007d_0e40, crate::interface::menu_selection::start_choose_back(e); inline);
        return;
    }
    typed_call!(crate::interface::FAMILY, 0x007c_e7a0, crate::interface::menu_selection::start_close(e, 0); inline);
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00af_59e0,
        crate::archives::registry::cleanup_strings_after_startup(e)
    );
    e.mem.set_u8(NEW_GAME_STARTED, 1);
    let player = e.global::<u32>(PLAYER);
    engine_core::typed_call!(crate::interface::FAMILY, 0x007a_dcc0, crate::interface::fields::racesexmenu_write_u8_at_75d(e, crate::word_as(player), 0u8); words player, 0u32);
    let player = e.global::<u32>(PLAYER);
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, player));
    let npc = e
        .call(
            START_RT_DYNAMIC_CAST,
            &args![
                base,
                0u32,
                TYPE_DESCRIPTOR_BOUND_OBJECT,
                TYPE_DESCRIPTOR_NPC,
                0u32
            ],
        )
        .u32();
    let sound = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004c_69f0,
        crate::dispatch::forward::inventorychanges_forward_string_object_to_chars(
            e,
            crate::word_as(NEW_GAME_SOUND_SETTING)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_9100,
        crate::forms::lifecycle::tessoundfile_set_sound_file(
            e,
            crate::word_as(npc.wrapping_add(0xd0)),
            crate::word_as(sound)
        )
    );
    engine_core::typed_call!(crate::scripts::FAMILY, 0x0060_c9c0, crate::scripts::quest::fn_0060c9c0(e, crate::word_as(quest), 1u8); words quest, 1u32);
    let loading = e.global::<u32>(LOADING_MENU);
    let tile = e.mem.u32(loading + 0x54);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(START_TRAIT_VISIBLE),
            crate::word_as(1u32)
        )
    );
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_81c0, crate::cell_refs::tes_p2::fn_004581c0(e, 1u8); words 1u32);

    e.site(0x007d_33ce, &[]);
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e));
    engine_core::typed_call!(crate::interface::FAMILY, 0x0076_1460, crate::interface::fields::creditsmenu_write_global_u8(e, 0u8); words 0u32);
    engine_core::typed_call!(
        crate::audio::FAMILY,
        0x0083_04a0,
        crate::audio::media::fallout_audio_media_media_close(e)
    );
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_5920,
        crate::dispatch::operations::initialize_globals_3(e)
    ) != 0
    {
        let object = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a2_5920,
            crate::dispatch::operations::initialize_globals_3(e)
        );
        engine_core::typed_call!(crate::interface::FAMILY, 0x007d_0bd0, crate::interface::fields::startmenu_write_u8_at_88(e, crate::word_as(Ptr::<()>::new(object)), crate::word_as(1u8)); words Ptr::<()>::new(object), 1u8);
        let object = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a2_5920,
            crate::dispatch::operations::initialize_globals_3(e)
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_0bb0,
            crate::interface::fields::startmenu_write_u8_at_87(
                e,
                crate::word_as(Ptr::<()>::new(object))
            )
        );
    }
    engine_core::typed_call!(crate::interface::FAMILY, 0x0078_8a90, crate::interface::fields::loadingmenu_write_switch_byte(e, 1u8); words 1u32);
    let manager = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    engine_core::typed_call!(crate::interface::FAMILY, 0x00718630, crate::interface::menu_navigation::tutorial_manager_show_message(e, crate::word_as(manager.wrapping_add(HELP_TABLE_OFFSET)), crate::word_as(0x19u32), crate::word_as(0x3ebu32), crate::word_as(0x200u32)); registers manager.wrapping_add(HELP_TABLE_OFFSET), 0x19u32, 0x3ebu32, 0x200u32);
    let manager = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    engine_core::typed_call!(crate::interface::FAMILY, 0x00718630, crate::interface::menu_navigation::tutorial_manager_show_message(e, crate::word_as(manager.wrapping_add(HELP_TABLE_OFFSET)), crate::word_as(0x1au32), crate::word_as(0x3ffu32), crate::word_as(0x200u32)); registers manager.wrapping_add(HELP_TABLE_OFFSET), 0x1au32, 0x3ffu32, 0x200u32);
}

// Typed from 007d3470
pub fn load_selected_save(e: &mut Engine) {
    let menu = start_menu_global(e);
    if menu.is_null() {
        return;
    }
    if e.mem.u32(menu.addr() + 0x1b0) == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00af_59e0,
        crate::archives::registry::cleanup_strings_after_startup(e)
    );
    let menu = start_menu_global(e);
    let save = e.mem.u32(menu.addr() + 0x1b0);
    let player = e.global::<u32>(PLAYER);
    if player != 0
        && engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_4040,
            crate::cell_refs::operations::interface_manager_read_global(e)
        )
    {
        let player = e.global::<u32>(PLAYER);
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, player));
        let npc = e
            .call(
                START_RT_DYNAMIC_CAST,
                &args![
                    base,
                    0u32,
                    TYPE_DESCRIPTOR_BOUND_OBJECT,
                    TYPE_DESCRIPTOR_NPC,
                    0u32
                ],
            )
            .u32();
        if npc != 0
            && engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(
                    e,
                    crate::word_as(npc.wrapping_add(0xd0))
                )
            ) != 0
        {
            let place = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0075_f8c0,
                crate::interface::lifecycle::creditsmenu_query_entry_load_data(
                    e,
                    crate::word_as(save)
                )
            );
            if place != 0 {
                let place = engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0075_f8c0,
                    crate::interface::lifecycle::creditsmenu_query_entry_load_data(
                        e,
                        crate::word_as(save)
                    )
                );
                let name = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0040_8da0,
                    crate::cell_refs::methods::mapmarkerdata_get_offset(
                        e,
                        crate::word_as(npc.wrapping_add(0xd0))
                    )
                );
                if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_8b20,
                    crate::dispatch::forward::forward_strcmp(
                        e,
                        crate::word_as(name),
                        crate::word_as(place)
                    )
                ))
                .u32()
                    != 0
                {
                    let owner = e.global::<u32>(TEXTURE_OWNER);
                    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_7d70, crate::cell_refs::tes_p2::fn_00457d70(e, crate::word_as(owner), 1u8, engine_core::Ptr::new(0), 0u8); words owner, 1u32, 0u32, 0u32);
                }
            }
        }
    }
    let loaded = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_67b0,
        crate::save::misc_small::fn_008467b0(e, crate::word_as(save))
    ))
    .u8();
    let menu = start_menu_global(e);
    if !menu.is_null() && menu_flag(e, menu, 1) && loaded != 0 {
        typed_call!(crate::interface::FAMILY, 0x007c_e7a0, crate::interface::menu_selection::start_close(e, 1); inline);
        return;
    }
    if loaded == 0 {
        let menu = start_menu_global(e);
        if !menu.is_null() {
            menu_flag(e, menu, 0x2000_0000);
        }
    }
    typed_call!(crate::interface::FAMILY, 0x007d_0e40, crate::interface::menu_selection::start_choose_back(e); inline);
}

// Typed from 007d3620
pub fn delete_highlighted_save(e: &mut Engine) {
    let menu = start_menu_global(e);
    if menu.is_null() {
        return;
    }
    if e.vcall(menu.addr() + 0x174, 4, &args![]).u32() == 0 {
        return;
    }
    let menu = start_menu_global(e);
    let list = menu.addr() + 0x174;
    let entry = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007a_1910,
        crate::interface::map_menu::fn_007a1910(e, crate::word_as(list))
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_67e0,
        crate::save::manager_ops::bgssaveloadmanager_remove_save_game(e, crate::word_as(entry))
    );
    let item = e.vcall(list, 4, &args![]).u32();
    typed_call!(
        crate::interface::FAMILY,
        0x007d_8040,
        crate::interface::menu_lists::remove_file_tile(e, Ptr::new(list), item)
    );
    typed_call!(crate::interface::FAMILY, 0x007d_0e40, crate::interface::menu_selection::start_choose_back(e); inline);
    let mut remaining: i32 = -1;
    let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_8700,
        crate::interface::menu_lists::file_entry_count_unfiltered(e, crate::word_as(list))
    ))
    .u32();
    let limit = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::interface::FAMILY,
        0x007d_87b0,
        crate::interface::menu_lists::file_visible_rows(e, crate::word_as(list))
    ))
    .u32();
    if count == 0 {
        let menu = start_menu_global(e);
        engine_core::typed_call!(crate::interface::FAMILY, 0x007d62e0, crate::interface::control::startmenu_invoke_save_load_list_set_enabled(e, crate::word_as(menu)); registers menu);
        let menu = start_menu_global(e);
        engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(menu), 0x40000u32, 0u8); words menu, 0x40000u32, 0u32);
        typed_call!(crate::interface::FAMILY, 0x007d_0e40, crate::interface::menu_selection::start_choose_back(e); inline);
    } else {
        let mut redrawn = false;
        if count >= limit {
            let trait_id = u32::from_ne_bytes(
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_0940,
                    crate::dispatch::tile_graph::add_user_trait(
                        e,
                        crate::word_as(TEXT_CURRENT_VALUE),
                        crate::word_as(0xffff_ffffu32)
                    )
                )
                .to_ne_bytes(),
            );
            let scrollbar = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(list))
            );
            let current = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(scrollbar), crate::word_as(trait_id)); registers scrollbar, trait_id).f64();
            let menu = start_menu_global(e);
            let threshold = e.get(menu.cast::<StartMenu>(), StartMenu::fSaveLoadThreshold);

            if f64::from(threshold) == current {
                let menu = start_menu_global(e);
                let threshold = e.get(menu.cast::<StartMenu>(), StartMenu::fSaveLoadThreshold);
                let position = (x87_step(f64::from(limit)) + f64::from(threshold)
                    - e.global::<f64>(DOUBLE_ONE))
                .value();
                let index = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_62c0,
                    crate::crt::math::ftol2_sse(e, position)
                ))
                .i32();
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0073_14c0,
                    crate::interface::barter_menu::fn_007314c0(
                        e,
                        crate::word_as(list),
                        crate::word_as(INITIALIZE_SAVE_LOAD_LIST_ITEM),
                        crate::word_as(index as u32),
                        crate::word_as(index.wrapping_add(1) as u32)
                    )
                );
                let menu = start_menu_global(e);
                remaining = engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0072_6c40,
                    crate::interface::small_units::fn_00726c40(
                        e,
                        crate::word_as(menu.byte_add(0x174))
                    )
                ) as i32;
                if menu_exists_with_flag(e, 8) {
                    let mut i = 0u32;
                    loop {
                        let menu = start_menu_global(e);
                        if i >= engine_core::typed_call!(
                            crate::interface::FAMILY,
                            0x0072_6c40,
                            crate::interface::small_units::fn_00726c40(
                                e,
                                crate::word_as(menu.byte_add(0x174))
                            )
                        ) {
                            break;
                        }
                        let (item, entry) = save_entry_pair(e, i);
                        if item != 0 && entry != 0 {
                            let drop_it = (engine_core::typed_call!(
                                crate::save::FAMILY,
                                0x0084_6af0,
                                crate::save::save_file::is_autosave(e, crate::word_as(entry))
                            ) != 0)
                                || (engine_core::typed_call!(
                                    crate::save::FAMILY,
                                    0x0084_6b10,
                                    crate::save::save_file::fn_00846b10(e, crate::word_as(entry))
                                ) != 0);
                            if drop_it {
                                let menu = start_menu_global(e);
                                typed_call!(
                                    crate::interface::FAMILY,
                                    0x007d_80f0,
                                    crate::interface::menu_lists::remove_file_at(
                                        e,
                                        crate::word_as(menu.byte_add(0x174)),
                                        crate::word_as(i),
                                        0u8
                                    )
                                );
                                remaining = remaining.wrapping_sub(1);
                            }
                        }
                        i += 1;
                    }
                }
                redrawn = true;
            }
        }
        if !redrawn {
            let menu = start_menu_global(e);
            let threshold = e.get(menu.cast::<StartMenu>(), StartMenu::fSaveLoadThreshold);

            if f64::from(threshold) != e.global::<f64>(DOUBLE_ZERO) {
                let menu = start_menu_global(e);
                let threshold = e.get(menu.cast::<StartMenu>(), StartMenu::fSaveLoadThreshold);
                let lowered =
                    (x87_step(f64::from(threshold)) - e.global::<f64>(DOUBLE_ONE)).value();
                let menu = start_menu_global(e);
                e.set(
                    menu.cast::<StartMenu>(),
                    StartMenu::fSaveLoadThreshold,
                    super::narrow(lowered),
                );
            }
        }
    }
    if !menu_exists_with_flag(e, 8) {
        return;
    }
    let menu = start_menu_global(e);
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_6c40,
        crate::interface::small_units::fn_00726c40(e, crate::word_as(menu.byte_add(0x174)))
    ) == 0
    {
        return;
    }
    if remaining == -1 {
        let menu = start_menu_global(e);
        remaining = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_6c40,
            crate::interface::small_units::fn_00726c40(e, crate::word_as(menu.byte_add(0x174)))
        ) as i32;
        let mut i = 0u32;
        loop {
            let menu = start_menu_global(e);
            if i >= engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0072_6c40,
                crate::interface::small_units::fn_00726c40(e, crate::word_as(menu.byte_add(0x174)))
            ) {
                break;
            }
            let (item, entry) = save_entry_pair(e, i);
            if item != 0 && entry != 0 {
                let drop_it = (engine_core::typed_call!(
                    crate::save::FAMILY,
                    0x0084_6af0,
                    crate::save::save_file::is_autosave(e, crate::word_as(entry))
                ) != 0)
                    || (engine_core::typed_call!(
                        crate::save::FAMILY,
                        0x0084_6b10,
                        crate::save::save_file::fn_00846b10(e, crate::word_as(entry))
                    ) != 0);
                if drop_it {
                    remaining = remaining.wrapping_sub(1);
                }
            }
            i += 1;
        }
    }
    remaining = remaining.wrapping_sub(1);
    let capacity_text = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(SAVE_CAPACITY_SETTING))
    );
    let label = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(SAVE_COUNT_LABEL_SETTING))
    );
    e.with_stack(0x40, |e, buffer| {
        e.call(
            STRING_COPY_NARROW,
            &args![
                buffer,
                0x40u32,
                FORMAT_SAVE_COUNT,
                label,
                remaining as u32,
                1000u32,
                capacity_text
            ],
        );
        let menu = start_menu_global(e);
        let tile = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x007d_6e90,
            crate::dispatch::unplaced_a_011::vcall_slot_14_zero_zero(
                e,
                crate::word_as(menu.byte_add(0x174))
            )
        );
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(START_TRAIT_STRING), crate::word_as(buffer), 1u8); words tile, START_TRAIT_STRING, buffer, 1u32);
    });
    let menu = start_menu_global(e);
    let tile = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x007d_6e90,
        crate::dispatch::unplaced_a_011::vcall_slot_14_zero_zero(
            e,
            crate::word_as(menu.byte_add(0x174))
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_7530,
        crate::dispatch::tile_graph::add_needs_update(e, crate::word_as(tile), 8)
    );
}

fn show_options(e: &mut Engine, mode: u32) {
    let menu = start_menu_global(e);
    if menu.is_null() {
        return;
    }
    if mode == 0x10 {
        let tile = e.mem.u32(menu.addr() + 0x50);
        set_int(e, tile, 4003, 1);
    }
    let list = start_menu_global(e).byte_add(0xb4);
    typed_call!(
        super::FAMILY,
        0x007d_74f0,
        super::menu_lists::option_set_enabled(e, list, 0u8)
    );
    if mode == 0x40 {
        let menu = start_menu_global(e);
        let tile = e.mem.u32(menu.addr() + 0x64);
        set_int(e, tile, 4100, 0);
    }
    let current = start_menu_global(e);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_42b0,
        crate::interface::startmenu_p2::start_menu_populate_options_list_box(
            e,
            crate::word_as(current),
            crate::word_as(mode)
        )
    );
}

fn save_step(e: &mut Engine, option: Ptr, offset: u32, ratio: f64) {
    let scaled = super::narrow((x87_step(last_step(e, option)) * ratio).value());
    let step = slider_step_index(e, scaled);
    e.mem.set_u32(option.addr() + offset, step);
}

struct RangeSettings {
    low: u32,
    high: u32,
    current: u32,
    default: u32,
    extra: u32,
    copy: u32,
}

fn sync_range(e: &mut Engine, option: Ptr, settings: RangeSettings) {
    let low = setting_float(e, settings.low);
    let high = setting_float(e, settings.high);
    if menu_exists_with_flag(e, 0x20) {
        let value = range_value(low, high, slider_ratio(e, option));
        let slot = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, settings.current)
        );
        e.mem.set_f32(slot, value);
        e.mem.set_f32(settings.copy, value);
        let extra = setting_float(e, settings.extra);
        e.mem.set_f32(
            settings.copy + 4,
            super::narrow((x87_step(f64::from(value)) + f64::from(extra)).value()),
        );
    } else {
        for (addr, offset) in [(settings.current, 0x14), (settings.default, 0x18)] {
            let value = f64::from(setting_float(e, addr));
            let ratio = super::narrow(
                ((x87_step(value) - f64::from(low)) / (x87_step(f64::from(high)) - f64::from(low)))
                    .value(),
            );
            save_step(e, option, offset, f64::from(ratio));
        }
    }
}

fn sync_volume(
    e: &mut Engine,
    option: Ptr,
    setting: u32,
    default: Option<u32>,
    read_channel: fn(&mut Engine, u32) -> f32,
    write_channel: fn(&mut Engine, u32, f32),
) {
    let audio = |e: &mut Engine| {
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        )
    };
    if !option.is_null() && !menu_exists_with_flag(e, 0x20) {
        let instance = audio(e);
        let level = read_channel(e, instance);
        save_step(e, option, 0x14, f64::from(level));
        let initial = default.map_or(1.0, |addr| e.global::<f64>(addr));
        save_step(e, option, 0x18, initial);
        return;
    }
    let object = if option.is_null() {
        setting
    } else {
        let ratio = slider_ratio(e, option);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_d780,
            crate::cell_refs::lifecycle::teswater_query_setting_store_float(e, setting, ratio)
        )
    };
    let value = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0410,
        crate::cell_refs::methods::tes_query_setting_value_address_float(e, Ptr::new(object))
    );
    let instance = audio(e);
    write_channel(e, instance, value);
}

// Typed from 007d0d40
pub fn options_mode_08(e: &mut Engine) {
    show_options(e, 8);
}

// Typed from 007d0d70
pub fn options_mode_10(e: &mut Engine) {
    show_options(e, 16);
}

// Typed from 007d0dc0
pub fn options_mode_20(e: &mut Engine) {
    show_options(e, 32);
}

// Typed from 007d0df0
pub fn options_mode_40(e: &mut Engine) {
    show_options(e, 64);
}

// Typed from 007d20f0
pub fn range_7568(e: &mut Engine, option: Ptr) {
    sync_range(
        e,
        option,
        RangeSettings {
            low: 0x011c_7294,
            high: 0x011c_71b8,
            current: 0x011c_7568,
            default: 0x011c_7278,
            extra: 0x011c_7400,
            copy: 0x011f_944c,
        },
    );
}

// Typed from 007d2250
pub fn range_7740(e: &mut Engine, option: Ptr) {
    sync_range(
        e,
        option,
        RangeSettings {
            low: 0x011c_72ac,
            high: 0x011c_74ec,
            current: 0x011c_7740,
            default: 0x011c_744c,
            extra: 0x011c_76b4,
            copy: 0x011f_9444,
        },
    );
}

// Typed from 007d23b0
pub fn range_7598(e: &mut Engine, option: Ptr) {
    sync_range(
        e,
        option,
        RangeSettings {
            low: 0x011c_7440,
            high: 0x011c_71d0,
            current: 0x011c_7598,
            default: 0x011c_7494,
            extra: 0x011c_7634,
            copy: 0x011f_9454,
        },
    );
}

// Typed from 007d2790
pub fn volume_6e14(e: &mut Engine, option: Ptr) {
    sync_volume(
        e,
        option,
        0x011f_6e14,
        None,
        |e, audio| {
            typed_call!(
                crate::audio::FAMILY,
                0x00ad_79f0,
                crate::audio::bsaudio::fn_00ad79f0(e, Ptr::new(audio))
            )
        },
        |e, audio, value| {
            typed_call!(
                crate::audio::FAMILY,
                0x00ad_7b10,
                crate::audio::bsaudio::fn_00ad7b10(e, Ptr::new(audio), value)
            )
        },
    );
}

// Typed from 007d28b0
pub fn volume_6e20(e: &mut Engine, option: Ptr) {
    sync_volume(
        e,
        option,
        0x011f_6e20,
        Some(0x0101_1588),
        |e, audio| {
            typed_call!(
                crate::audio::FAMILY,
                0x00ad_7a20,
                crate::audio::bsaudio::fn_00ad7a20(e, Ptr::new(audio))
            )
        },
        |e, audio, value| {
            typed_call!(
                crate::audio::FAMILY,
                0x00ad_7b40,
                crate::audio::bsaudio::fn_00ad7b40(e, Ptr::new(audio), value)
            )
        },
    );
}

// Typed from 007d29d0
pub fn volume_6e44(e: &mut Engine, option: Ptr) {
    sync_volume(
        e,
        option,
        0x011f_6e44,
        Some(0x0102_90b8),
        |e, audio| {
            typed_call!(
                crate::audio::FAMILY,
                0x00ad_7ab0,
                crate::audio::bsaudio::fn_00ad7ab0(e, Ptr::new(audio))
            )
        },
        |e, audio, value| {
            typed_call!(
                crate::audio::FAMILY,
                0x00ad_7bd0,
                crate::audio::bsaudio::fn_00ad7bd0(e, Ptr::new(audio), value)
            )
        },
    );
}

// Typed from 007d2af0
pub fn volume_6e2c(e: &mut Engine, option: Ptr) {
    sync_volume(
        e,
        option,
        0x011f_6e2c,
        Some(0x0102_90b8),
        |e, audio| {
            typed_call!(
                crate::audio::FAMILY,
                0x00ad_7a50,
                crate::audio::bsaudio::fn_00ad7a50(e, Ptr::new(audio))
            )
        },
        |e, audio, value| {
            typed_call!(
                crate::audio::FAMILY,
                0x00ad_7b70,
                crate::audio::bsaudio::fn_00ad7b70(e, Ptr::new(audio), value)
            )
        },
    );
}

// Typed from 007d2c10
pub fn volume_6e38(e: &mut Engine, option: Ptr) {
    sync_volume(
        e,
        option,
        0x011f_6e38,
        None,
        |e, audio| {
            typed_call!(
                crate::audio::FAMILY,
                0x00ad_7a80,
                crate::audio::bsaudio::fn_00ad7a80(e, Ptr::new(audio))
            )
        },
        |e, audio, value| {
            typed_call!(
                crate::audio::FAMILY,
                0x00ad_7ba0,
                crate::audio::bsaudio::fn_00ad7ba0(e, Ptr::new(audio), value)
            )
        },
    );
}

// Typed from 007d2d30
pub fn radio_volume(e: &mut Engine, option: Ptr) {
    sync_volume(
        e,
        option,
        0x011f_6e50,
        Some(0x0101_1588),
        |e, audio| {
            typed_call!(
                crate::audio::FAMILY,
                0x00ad_7ae0,
                crate::audio::bsaudio::bs_audio_get_radio_volume(e, Ptr::new(audio))
            )
        },
        |e, audio, value| {
            typed_call!(
                crate::audio::FAMILY,
                0x00ad_7c00,
                crate::audio::bsaudio::bs_audio_set_radio_volume(e, Ptr::new(audio), value)
            )
        },
    );
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x007d_0d40, options_mode_08()),
        entry!(0x007d_0d70, options_mode_10()),
        entry!(0x007d_0dc0, options_mode_20()),
        entry!(0x007d_0df0, options_mode_40()),
        entry!(0x007d_20f0, range_7568(Ptr)),
        entry!(0x007d_2250, range_7740(Ptr)),
        entry!(0x007d_23b0, range_7598(Ptr)),
        entry!(0x007d_2790, volume_6e14(Ptr)),
        entry!(0x007d_28b0, volume_6e20(Ptr)),
        entry!(0x007d_29d0, volume_6e44(Ptr)),
        entry!(0x007d_2af0, volume_6e2c(Ptr)),
        entry!(0x007d_2c10, volume_6e38(Ptr)),
        entry!(0x007d_2d30, radio_volume(Ptr)),
        entry!(0x0072_69d0, list_box_init_tile_position(Ptr<ListBox>, Ptr)),
        entry!(0x0076_58e0, terminal_destructor(Ptr<HackingMenu>)),
        entry!(0x0076_5b80, terminal_create(u32) -> u32),
        entry!(
            0x0076_6a50,
            check_terminal_tiles(Ptr<HackingMenu>, Ptr) -> bool
        ),
        entry!(0x0076_6b80, terminal_do_click(Ptr<HackingMenu>, i32, u32)),
        entry!(
            0x0076_7610,
            terminal_do_gamepad(Ptr<HackingMenu>, i32, u32) -> bool
        ),
        entry!(
            0x0076_7bb0,
            terminal_find_tile(Ptr<HackingMenu>, u32, u32) -> u32
        ),
        entry!(0x0076_7c90, terminal_do_idle(Ptr<HackingMenu>)),
        entry!(0x0076_7ef0, terminal_scroll_log(Ptr<HackingMenu>, u32, Ptr)),
        entry!(0x0076_8070, terminal_prepare(Ptr<HackingMenu>, u32)),
        entry!(0x0076_8810, construct_grid(Ptr, u32) -> Ptr),
        entry!(0x0076_8970, write_hex_address(Ptr, u16, Ptr)),
        entry!(0x0076_8aa0, terminal_make_password_file(Ptr<HackingMenu>)),
        entry!(0x0076_9520, measure_grid(Ptr<HackingMenu>, Ptr) -> u32),
        entry!(0x0076_9700, terminal_get_char_hit(Ptr<HackingMenu>) -> i32),
        entry!(0x0076_9830, terminal_do_intro(Ptr<HackingMenu>)),
        entry!(0x0076_9b50, highlight_hovered_word(Ptr<HackingMenu>)),
        entry!(0x0076_a3f0, terminal_do_shutdown(Ptr<HackingMenu>)),
        entry!(0x0076_a730, remove_dud(Ptr<HackingMenu>)),
        entry!(0x0076_a9d0, terminal_flash_cursor(Ptr<HackingMenu>)),
        entry!(
            0x0076_ac10,
            terminal_update_scrolling_cursor(Ptr<HackingMenu>, Ptr)
        ),
        entry!(0x0076_ae90, count_row_positions(Ptr) -> u8),
        entry!(0x0076_af90, permute_grid(Ptr, Ptr, Ptr, u8) -> Ptr),
        entry!(0x0076_b0c0, copy_grid(Ptr, Ptr) -> Ptr),
        entry!(0x0076_b2a0, destroy_word_list(Ptr)),
        entry!(0x0076_b300, construct_terminal_io(Ptr, u32, u32, u32, i32, u8) -> Ptr),
        entry!(0x0078_4c80, advancement_create() -> u32),
        entry!(0x0078_5190, has_advancement_tiles(Ptr) -> bool),
        entry!(0x0078_5540, advancement_init_lists(Ptr)),
        entry!(0x0078_5830, advancement_set_current_page(Ptr, i32)),
        entry!(0x0078_5990, advancement_update_point_counter(Ptr)),
        entry!(0x0078_5aa0, advancement_do_click(Ptr, u32, u32)),
        entry!(0x0078_5ed0, advancement_do_gamepad(Ptr, u32, u32) -> u8),
        entry!(0x0078_6240, advancement_perk_update_func(u32, u32)),
        entry!(0x0078_64e0, set_perk_text_alpha(u32, u32)),
        entry!(0x0078_65d0, compare_perks(u32, u32) -> i32),
        entry!(0x0078_67a0, advancement_apply_perk_effects(Ptr, u32)),
        entry!(0x0078_6a50, restore_skill_focus(Ptr<ListBox>, u8)),
        entry!(
            0x0078_6cf0,
            list_box_bgs_perk_add_item(Ptr<ListBox>, u32, u32, u32, u32) -> u32
        ),
        entry!(0x0078_6f90, list_box_bgs_perk_remove_all(Ptr<ListBox>)),
        entry!(
            0x0078_7260,
            list_box_bgs_perk_get_highlight_target(Ptr<ListBox>, u32) -> u32
        ),
        entry!(
            0x0078_7600,
            list_box_bgs_perk_restore_list_state(Ptr<ListBox>, u8)
        ),
        entry!(0x0078_77a0, is_perk_selected(Ptr<ListBox>, u32) -> bool),
        entry!(
            0x0078_79f0,
            list_box_bgs_perk_num_unfiltered(Ptr<ListBox>) -> i32
        ),
        entry!(0x0078_7aa0, list_box_bgs_perk_synchronize(Ptr<ListBox>)),
        entry!(
            0x0078_7b70,
            list_box_bgs_perk_is_enabled(Ptr<ListBox>) -> bool
        ),
        entry!(
            0x0078_7c40,
            change_perk_selection(Ptr<ListBox>, u32, u32) -> bool
        ),
        entry!(
            0x0078_7d80,
            list_box_bgs_perk_update_highlight_box_pos(Ptr<ListBox>)
        ),
        entry!(
            0x0078_80a0,
            list_box_bgs_perk_set_total_list_height(Ptr<ListBox>)
        ),
        entry!(0x007a_5e70, list_box_scroll_to_highlight(Ptr<ListBox>)),
        entry!(0x007a_6fa0, list_box_get_at(Ptr<ListBox>, u32, u8) -> Ptr),
        entry!(0x007c_baf0, start_create_inner(Ptr<StartMenu>, u8, u8)),
        entry!(0x007c_c6e0, start_create_menu_elements()),
        entry!(0x007c_e7a0, start_close(u8)),
        entry!(0x007c_e9b0, start_do_click(Ptr<StartMenu>, i32, Ptr)),
        entry!(
            0x007c_efc0,
            start_do_gamepad(Ptr<StartMenu>, i32, u32) -> bool
        ),
        entry!(0x007c_f9a0, start_do_idle(Ptr<StartMenu>)),
        entry!(0x007c_fe40, set_key_label(Ptr, Ptr)),
        entry!(0x007d_01b0, populate_keyboard_controls(Ptr<StartMenu>)),
        entry!(0x007d_03a0, accepts_keyboard_control(u32) -> bool),
        entry!(0x007d_0770, start_choose_help()),
        entry!(0x007d_09c0, find_help_page(Ptr, u32) -> u32),
        entry!(0x007d_0a70, start_choose_main_menu()),
        entry!(0x007d_0bf0, hide_menu_models()),
        entry!(0x007d_0e40, start_choose_back()),
        entry!(0x007d_19c0, update_range_slider(Ptr)),
        entry!(0x007d_32b0, start_confirm_new_game()),
        entry!(0x007d_3470, load_selected_save()),
        entry!(0x007d_3620, delete_highlighted_save()),
    ]
}
