use engine_core::abi::RetVal;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::{args, entry, Engine, Ptr, Ret};
use engine_typed::interface::menu_selection;
use menu_selection::{HackingMenu, ListBox, StartMenu};
use std::{cell::RefCell, collections::HashMap, rc::Rc};
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const ACTOR_GET_CLASS: u32 = 0x0088_4350;
const ACTOR_UPDATE_MAGIC: u32 = 0x008c_3c40;
const ACTOR_VALUE_BADGE: u32 = 0x0066_ea20;
const ACTOR_VALUE_DESC: u32 = 0x0066_e9b0;
const ACTOR_VALUE_ICON: u32 = 0x0066_e9f0;
const ACTOR_VALUE_NAME: u32 = 0x0066_e950;
const ACTOR_VALUE_OWNER_00648BC0: u32 = 0x0064_8bc0;
const ACTOR_VALUE_SECTION_COUNT: u32 = 0x0066_ecf0;
const ACTOR_VALUE_TO_INDEX: u32 = 0x0066_ec10;
const ADD_USER_TRAIT: u32 = 0x00a0_0940;
const ALLOCATE: u32 = 0x0040_1000;
const ANIMATING_TEXT_BUFFER: u32 = 0x0045_8b50;
const ANIMATING_TEXT_CONNECT: u32 = 0x006f_fe80;
const ANIMATING_TEXT_CONSTRUCTOR: u32 = 0x0072_6c90;
const ANIMATING_TEXT_CONSTRUCTOR_WITH_ARGUMENT: u32 = 0x0075_9eb0;
const ANIMATING_TEXT_DESTRUCTOR: u32 = 0x0072_6cf0;
const ANIMATING_TEXT_FINISHED: u32 = 0x0075_9d80;
const ANIMATING_TEXT_FORCE_FINISH: u32 = 0x0070_0110;
const ANIMATING_TEXT_RESET_BUFFER: u32 = 0x0075_9f20;
const ANIMATING_TEXT_UPDATE: u32 = 0x006f_fea0;
const ARCHIVE_CLEANUP: u32 = 0x00af_59e0;
const ARRAY_ADD: u32 = 0x007c_b2e0;
const ARRAY_CLEAR: u32 = 0x0084_54f0;
const ARRAY_CLEAR_008454F0: u32 = 0x0084_54f0;
const ARRAY_DESTROY_00788390: u32 = 0x0078_8390;
const ARRAY_ELEMENT: u32 = 0x0087_7a30;
const ARRAY_ELEMENT_006B3160: u32 = 0x006b_3160;
const ARRAY_IS_FULL: u32 = 0x0043_8b90;
const ARRAY_SIZE: u32 = 0x0044_ddc0;
const ARRAY_SIZE_0044DDC0: u32 = 0x0044_ddc0;
const ASPECT_LIMIT: u32 = 0x0107_6e60;
const AUDIO_INSTANCE: u32 = 0x0045_3a70;
const AUDIO_MANAGER: u32 = 0x00ad_9060;
const AUDIO_ON_MENU_DESTROYED: u32 = 0x0070_bc00;
const AVAILABLE_PERKS: u32 = 0xc4;
const BASE_PATH_GETTER: u32 = 0x004d_c110;
const BIND_CONTROL: u32 = 0x00a2_4fc0;
const BYTE_FLAG_00408D60: u32 = 0x0040_8d60;
const CALCULATE_STRING_DIMENSIONS: u32 = 0x00a1_b020;
const CALLBACK_OWNER: u32 = 0x011d_e134;
const CHARACTERS_PER_ROW: u32 = 0x0103_5710;
const CHILD_MENU: u32 = 0x011d_aac8;
const CHILD_MENU_DONE: u32 = 0x007e_6760;
const CHOOSE_007D0440: u32 = 0x007d_0440;
const CHOOSE_007D0550: u32 = 0x007d_0550;
const CHOOSE_007D0680: u32 = 0x007d_0680;
const CHOOSE_007D06C0: u32 = 0x007d_06c0;
const CHOOSE_007D0C50: u32 = 0x007d_0c50;
const CHOOSE_007D4C50: u32 = 0x007d_4c50;
const CHOOSE_BACK: u32 = 0x007d_0e40;
const CHOOSE_HELP: u32 = 0x007d_0770;
const CLASS_TAGS_005A5F40: u32 = 0x005a_5f40;
const CLEAR_MENU_BUTTON: u32 = 0x0071_7de0;
const CLOSE_ALL_SUPPORT_MENUS: u32 = 0x0070_6320;
const CLOSE_FADE: u32 = 0x0101_6264;
const CLOSE_MESSAGE_MENU: u32 = 0x0070_4000;
const CLOSE_PAUSE_HELPER: u32 = 0x0070_3fe0;
const COMPARE_STRINGS_00408B20: u32 = 0x0040_8b20;
const CONDITION_IS_TRUE: u32 = 0x0068_0c60;
const CONFIRM_SAVE_LOAD: u32 = 0x007d_40a0;
const CONTROL_CHOOSE: u32 = 0x007d_0cb0;
const CONTROL_COUNT: u32 = 0x00a2_36b0;
const CONTROL_MODE_LABELS: u32 = 0x011d_5730;
const COPIED_GLOBAL_ONE: u32 = 0x0119_f27c;
const CREATE_TEXTURE_IMAGE: u32 = 0x0045_68c0;
const CREDITS_MENU_CREATE: u32 = 0x0075_f2a0;
const CREDITS_SETTING: u32 = 0x011c_3f3c;
const CURRENT_PAGE: u32 = 0x28;
const CURRENT_RENDERED_MENU: u32 = 0x0070_7ad0;
const CURR_POINTS: u32 = 0x54;
const CURSOR_HAS_FLOAT_POSITION: u32 = 0x0070_79f0;
const CURSOR_INT_POSITION: u32 = 0x0074_7d00;
const DATA_PAGES: &[u32] = &[
    0x011a_0000,
    0x011c_3000,
    0x011d_1000,
    0x011d_2000,
    0x011d_3000,
    0x011d_4000,
    0x011d_5000,
    0x011d_9000,
    0x011d_a000,
    0x011d_b000,
    0x011d_c000,
    0x011d_d000,
    0x011d_e000,
    0x0101_1000,
    0x0101_2000,
    0x0101_6000,
    0x0102_3000,
    0x0102_9000,
    0x0104_f000,
    0x0107_0000,
    0x0107_3000,
    0x0107_4000,
    0x0107_6000,
    0x0106_f000,
];
const DEFAULT_INTERVAL: u32 = 0x0101_3974;
const DISPLAY_OPTION: u32 = 0x007d_4ce0;
const DLC_CALL_WITH_CALLBACK: u32 = 0x00af_2b10;
const DLC_GETTER: u32 = 0x00a2_5920;
const DLC_INSTANCE: u32 = 0x00af_2640;
const DLC_OPEN: u32 = 0x00af_28f0;
const DLC_STEP_A: u32 = 0x008d_8520;
const DLC_STEP_B: u32 = 0x005d_fa10;
const DOUBLE_ONE: u32 = 0x0101_2070;
const DOUBLE_ZERO: u32 = 0x0101_2060;
const DOWNLOADS_LIST_DESTRUCTOR: u32 = 0x0076_43c0;
const EFFECT_ACTOR_VALUE_00403EA0: u32 = 0x0040_3ea0;
const EFFECT_GET_MAGNITUDE: u32 = 0x0040_4390;
const EFFECT_SETTING_00825C00: u32 = 0x0082_5c00;
const ELEMENTS_MISSING: u32 = 0x0076_b610;
const ELEMENT_CONSTRUCT: u32 = 0x0040_3ba0;
const ERROR_CALL: u32 = 0x0040_fbe0;
const EXTERNAL: &[u32] = &[
    FIND_FIRST_FILE,
    FIND_CLOSE,
    START_TILE_GET_VALUE,
    TILE_SET_VALUE,
    START_TILE_SET_STRING,
    START_TILE_GET_STRING,
    START_TILE_IS_TRUE,
    TILE_POKE,
    START_TILE_ADD_USER_TRAIT,
    TILE_TEXT_TO_TRAIT,
    START_TILE_GET_MENU,
    START_TILE_GET_MENU_BY_CLASS,
    START_TILE_GET_MAXIMUM_DEPTH,
    TILE_LOCK,
    TILE_UNLOCK,
    START_TILE_READ_FILE,
    START_TILE_SET_INT,
    NODE_ITEM,
    NODE_NEXT,
    LIST_IS_EMPTY,
    POINTER_LIST_STEP,
    POINTER_LIST_STEP_GLOBAL,
    FONT_MANAGER_GET,
    CALCULATE_STRING_DIMENSIONS,
    FLOAT_TO_INT,
    LOG_MESSAGE,
    MENU_FLAGS_TEST,
    MENU_FLAGS_SET,
    TICK_COUNT,
    START_OPERATOR_NEW,
    START_OPERATOR_DELETE,
    INTERFACE_MANAGER_GETTER,
    MENUS_ROOT_GETTER,
    FIRST_WORD,
    MENU_FADE_STATE,
    START_MENU_SET_MENU_TILE,
    START_MENU_CLASS_GETTER,
    XUI_IS_UP,
    SCOPE_GUARD_NEW,
    SCOPE_GUARD_DESTROY,
    SETUP_FOR_MAIN_MENU,
    OWNER_SET_CALLBACK_A,
    OWNER_SET_CALLBACK_B,
    MENU_CALLBACK,
    ELEMENTS_MISSING,
    AUDIO_INSTANCE,
    AUDIO_ON_MENU_DESTROYED,
    FLOAT_AT_OBJECT,
    HUD_SET_VALUE,
    SET_DIALOG_FLAG,
    FADE_MUSIC,
    SAVE_MANAGER_RELEASE,
    LIST_REMOVE_ALL,
    NI_POINTER_DESTRUCTOR,
    SAVE_LOAD_LIST_DESTRUCTOR,
    DOWNLOADS_LIST_DESTRUCTOR,
    MENU_BASE_DESTRUCTOR,
    LAZY_OBJECT_NEW,
    LIST_BOX_BASE_NEW,
    LIST_BOX_BASE_DESTROY,
    CREATE_TEXTURE_IMAGE,
    LIST_BOX_INITIALIZE,
    SAVE_MANAGER_PATH,
    BASE_PATH_GETTER,
    STRING_COPY,
    STRING_APPEND,
    START_IDENTITY,
    START_SETTING_STRING,
    ARRAY_SIZE,
    ARRAY_ELEMENT,
    LIST_BOX_ADD_ITEM,
    SAVE_MANAGER_CAN_SAVE,
    LIST_BOX_COUNT,
    TILE_SET_COUNT,
    SCREEN_WIDTH,
    SCREEN_ASPECT_RATIO,
    FADE,
    LIST_BOX_SET_ENABLED,
    TILE_MODEL,
    MODEL_SET_SCALE,
    GET_ENTER_STACK,
    POINTER_LIST_ADD,
    IS_IN_RENDERED_MENU,
    RENDER_MENU_BACKGROUND,
    VATS_SET_MODE,
    START_IS_TOP_MENU_ID,
    CLOSE_PAUSE_HELPER,
    SET_PAUSE_MENU_MODE,
    IN_DIALOG,
    SET_DIALOG_PAUSE,
    SETTING_FLOAT,
    START_MEMSET,
    STRING_COPY_NARROW,
    MEDIA_PLAY,
    MEDIA_FINISH,
    PREP_FOR_VISIBILITY,
    NETWORK_UTILITY_INSTANCE,
    NETWORK_UTILITY_SET_CALLBACK,
    NETWORK_CALLBACK,
    FN_007D3AA0,
    ARRAY_ADD,
    OPTION_TEXT,
    USER_OPTION_NEW,
    START_STRING_SET,
    STRING_UPDATE,
    ARRAY_CLEAR,
    SAVE_LOAD_ENTRIES_CLEAR,
    SAVE_LOAD_LIST_IS_ENABLED,
    SAVE_LOAD_LIST_SET_ENABLED,
    SAVE_LOAD_LIST_SET_SELECTION,
    LIST_BOX_IS_SELECTED,
    LIST_BOX_DESELECT_ALL,
    INT_LIST_SET_ENABLED,
    INT_LIST_IS_ENABLED,
    CONFIRM_SAVE_LOAD,
    UPDATE_HIGHLIGHTED_SAVE_GAME_INFO,
    HIDE_OPTIONS_CONTAINER,
    LIST_BOX_FOR_EACH,
    LIST_BOX_GET_ITEM,
    LIST_BOX_HAS_TILE,
    LIST_BOX_SELECT,
    OPTIONS_LIST_HAS_SELECTION,
    MENU_REFRESH_A,
    MENU_REFRESH_B,
    SHOW_MESSAGE,
    MESSAGE_CALLBACK,
    SAVE_ENTRY_IS_CORRUPT,
    DLC_GETTER,
    DLC_STEP_A,
    DLC_INSTANCE,
    DLC_STEP_B,
    DLC_OPEN,
    START_RT_DYNAMIC_CAST,
    TILE_GET_CHILD_BY_ID,
    TILE_IS_VISIBLE,
    TILE_PLAY_TILE_SOUND,
    LIST_BOX_IS_ENABLED,
    LIST_BOX_HIGHLIGHTED_ITEM,
    GAMEPAD_BUTTON_TO_KEY,
    INPUT_OBJECT_GETTER,
    BIND_CONTROL,
    GAMEPAD_ACTIVE,
    PLAY_MENU_SOUND,
    LOADING_MENU_HANDLER,
    SLIDER_STEP,
    TILE_GET_FADE_FINISHED,
    TILE_POSITION_A,
    TILE_POSITION_B,
    MANAGER_WIDTH,
    ROUND_FLOAT,
    CLEAR_MENU_BUTTON,
    CHOOSE_BACK,
    CHOOSE_007D0C50,
    START_TILE_PARENT,
    FORM_LIST_HEAD,
    LOOKUP_FORM,
    IS_MENU_ID_VISIBLE,
    TUTORIAL_MENU_CREATE,
    MENU_REQUEST,
    PREP_SAVE_LOAD,
    DISPLAY_OPTION,
    INT_LIST_ADD_ITEM,
    MOD_LIST_HEAD,
    MOD_IS_ACTIVE,
    CHILD_MENU_DONE,
    LOADING_MENU_UPDATE,
    LOADING_MENU_CHECK,
    MAKE_LOAD_SCREEN_LIST,
    IDLE_STEP_A,
    IDLE_STEP_B,
    SAVE_LOAD_IDLE,
    MESSAGE_MENU_ACTIVE,
    CLOSE_MESSAGE_MENU,
    MENU_REFRESH_D,
    RESUME_BACKGROUND_THREAD,
    CREDITS_MENU_CREATE,
    DLC_CALL_WITH_CALLBACK,
    CHOOSE_007D4C50,
    STRING_NEW,
    STRING_DESTROY,
    STRING_FORMAT,
    KEY_LOOKUP,
    CONTROL_COUNT,
    INCREMENT,
    CONTROL_CHOOSE,
    SET_TILE_LABEL,
    HIDE_MENUS,
    CLOSE_ALL_SUPPORT_MENUS,
    KILL_ALL_OF_TYPE,
    MEDIA_CLEAR,
    OBJECT_CALL_009698A0,
    TEXTURE_OWNER_CALL,
    START_MENU_FLAG_1,
    CURRENT_RENDERED_MENU,
    GET_PIPBOY,
    PIPBOY_RESET_COLORS,
    START_MENU_START_FADE_OUT,
    MENU_REFRESH_C,
    MANAGER_ROW_COUNT,
    FN_00450F90,
    FN_00713FB0,
    FN_005B6CB0,
    FN_007D6030,
    POPULATE_OPTIONS_LIST_BOX,
    SETTING_VALUE_SLOT,
    FN_005BE4D0,
    FN_0093E770,
    FN_005D1530,
    FN_005D14D0,
    FN_007ADCC0,
    SET_HARDCORE,
    FN_004D1360,
    SETTING_SET_BOOL,
    SETTING_GET_BOOL,
    SETTING_GET_VALUE,
    FLOAT_SLOT,
    FLOAT_SET,
    FLOAT_TABLE_SET,
    FLOAT_SINK,
    SYSTEM_COLOR_INSTANCE,
    SYSTEM_COLOR_SET,
    SYSTEM_COLOR_GET,
    FN_00A0B350,
    SETTING_SET_INT,
    FN_00719740,
    FN_005407B0,
    FN_00A24B70,
    FN_00851330,
    FN_008467B0,
    ARCHIVE_CLEANUP,
    FN_0075F8C0,
    FN_00408DA0,
    FN_00408B20,
    STRTOL,
    FN_00401170,
    GET_FORM,
    FN_0060C9C0,
    FN_004581C0,
    ERROR_CALL,
    MEDIA_CLOSE,
    FN_00788A90,
    TUTORIAL_SHOW_MESSAGE,
    SET_STRING_FIELD,
    REMOVE_SAVE_GAME,
    IS_AUTOSAVE,
    FN_00846B10,
    FN_007D8040,
    FN_007D8700,
    FN_007D87B0,
    FN_007D62E0,
    FN_007D86C0,
    FN_007D80F0,
    FN_00825C00,
    FN_007D6E90,
    TILE_ADD_NEEDS_UPDATE,
    MESSAGE_MENU_RESULT,
];
const FADE: u32 = 0x007d_61e0;
const FADE_DEADLINE: u32 = 0x011d_ac60;
const FADE_MUSIC: u32 = 0x0083_0680;
const FILE_FINDER_GET_FILE: u32 = 0x00af_df20;
const FIND_CLOSE: u32 = 0x00fd_f064;
const FIND_FIRST_FILE: u32 = 0x00fd_f070;
const FIRST_WORD: u32 = 0x0055_9450;
const FLAG_004A4040: u32 = 0x004a_4040;
const FLAG_004B71D0: u32 = 0x004b_71d0;
const FLAG_TEST_00403E60: u32 = 0x0040_3e60;
const FLAG_TEST_00406D70: u32 = 0x0040_6d70;
const FLASH_PERIOD: u32 = 0x011d_96a4;
const FLASH_PERIOD_INITIALIZED: u32 = 0x011d_96a8;
const FLOAT_255: u32 = 0x0102_3cd8;
const FLOAT_AT_OBJECT: u32 = 0x0045_0410;
const FLOAT_MINUS_ONE: u32 = 0x0101_2054;
const FLOAT_MODEL_SCALE: u32 = 0x0107_3f20;
const FLOAT_PAIR_0040EBD0: u32 = 0x0040_ebd0;
const FLOAT_SET: u32 = 0x004e_d780;
const FLOAT_SINK: u32 = 0x004d_c2d0;
const FLOAT_SLOT: u32 = 0x0040_3e20;
const FLOAT_TABLE_SET: u32 = 0x0045_04f0;
const FLOAT_TO_INT: u32 = 0x00ec_62c0;
const FN_00401170: u32 = 0x0040_1170;
const FN_00408B20: u32 = 0x0040_8b20;
const FN_00408DA0: u32 = 0x0040_8da0;
const FN_00450F90: u32 = 0x0045_0f90;
const FN_004581C0: u32 = 0x0045_81c0;
const FN_004D1360: u32 = 0x004d_1360;
const FN_005407B0: u32 = 0x0054_07b0;
const FN_005B6CB0: u32 = 0x005b_6cb0;
const FN_005BE4D0: u32 = 0x005b_e4d0;
const FN_005D14D0: u32 = 0x005d_14d0;
const FN_005D1530: u32 = 0x005d_1530;
const FN_0060C9C0: u32 = 0x0060_c9c0;
const FN_00713FB0: u32 = 0x0071_3fb0;
const FN_00719740: u32 = 0x0071_9740;
const FN_0075F8C0: u32 = 0x0075_f8c0;
const FN_00788A90: u32 = 0x0078_8a90;
const FN_007ADCC0: u32 = 0x007a_dcc0;
const FN_007D3AA0: u32 = 0x007d_3aa0;
const FN_007D6030: u32 = 0x007d_6030;
const FN_007D62E0: u32 = 0x007d_62e0;
const FN_007D6E90: u32 = 0x007d_6e90;
const FN_007D8040: u32 = 0x007d_8040;
const FN_007D80F0: u32 = 0x007d_80f0;
const FN_007D86C0: u32 = 0x007d_86c0;
const FN_007D8700: u32 = 0x007d_8700;
const FN_007D87B0: u32 = 0x007d_87b0;
const FN_00825C00: u32 = 0x0082_5c00;
const FN_008467B0: u32 = 0x0084_67b0;
const FN_00846B10: u32 = 0x0084_6b10;
const FN_00851330: u32 = 0x0085_1330;
const FN_0093E770: u32 = 0x0093_e770;
const FN_00A0B350: u32 = 0x00a0_b350;
const FN_00A24B70: u32 = 0x00a2_4b70;
const FOCUS_OWNER_004B7210: u32 = 0x004b_7210;
const FONT_MANAGER_GET: u32 = 0x005b_d5b0;
const FORM_LIST_HEAD: u32 = 0x0050_0940;
const FORM_WANTS_WHITE: u32 = 0x0075_7e80;
const FREE: u32 = 0x0040_1030;
const FTOL: u32 = 0x00ec_62c0;
const FTOL2: u32 = 0x00ec_62c0;
const FULL_ALPHA_DOUBLE: u32 = 0x0101_e568;
const FULL_ALPHA_FLOAT: u32 = 0x0102_3cd8;
const FULL_NAME_GET: u32 = 0x0040_8da0;
const GAMEPAD_ACTIVE: u32 = 0x004b_71d0;
const GAMEPAD_BUTTON_TO_KEY: u32 = 0x0071_89c0;
const GAMEPAD_IN_USE: u32 = 0x004b_71d0;
const GAME_TIME: u32 = 0x0045_7fe0;
const GET_ENTER_STACK: u32 = 0x0071_4f70;
const GET_FORM: u32 = 0x007a_f430;
const GET_PIPBOY: u32 = 0x0070_5990;
const GET_SOUND_HANDLE_BY_NAME: u32 = 0x00ae_5680;
const GLOBAL_OBJECT_011DEA3C: u32 = 0x011d_ea3c;
const HACKING_MENU: u32 = 0x011d_95b8;
const HALF_ALPHA_FLOAT: u32 = 0x0101_e704;
const HANDLE_ENTRY_POINT: u32 = 0x005e_58f0;
const HEX_PREFIX: u32 = 0x0107_2a50;
const HIDE_MENUS: u32 = 0x0070_3610;
const HIDE_OPTIONS_CONTAINER: u32 = 0x007d_5f80;
const HIGHLIGHT_Y_TEXT: u32 = 0x0106_f8c0;
const HUD_CLEAR_XP_METER: u32 = 0x0077_da30;
const HUD_SET_VALUE: u32 = 0x0077_e430;
const IDENTITY: u32 = 0x0068_15c0;
const IDLE_GATE_OBJECT: u32 = 0x011d_a0c4;
const IDLE_STEP_A: u32 = 0x007d_5830;
const IDLE_STEP_B: u32 = 0x007d_52a0;
const INCREMENT: u32 = 0x007d_c0a0;
const INIT_TILE_POSITION: u32 = 0x0072_69d0;
const INPUT_OBJECT_GETTER: u32 = 0x0087_7720;
const INTERFACE_MANAGER: u32 = 0x011d_95bc;
const INTERFACE_MANAGER_GETTER: u32 = 0x004b_7210;
const INTERFACE_SINGLETON: u32 = 0x004b_7210;
const INTERFACE_TILE_00586150: u32 = 0x0058_6150;
const INTERVAL_SCALE: u32 = 0x0101_7b70;
const INTRO_NEXT_TIME: u32 = 0x011d_969c;
const INT_LIST_ADD_ITEM: u32 = 0x0076_4430;
const INT_LIST_IS_ENABLED: u32 = 0x0076_4e40;
const INT_LIST_SET_ENABLED: u32 = 0x007d_7bd0;
const INT_PAIR_00647B70: u32 = 0x0064_7b70;
const IN_DIALOG: u32 = 0x0070_50d0;
const IO_LINES: u32 = 0x28;
const IO_LINE_COUNT: u32 = 0x2e;
const ISALPHA: u32 = 0x00ec_86e1;
const IS_AUTOSAVE: u32 = 0x0084_6af0;
const IS_IN_RENDERED_MENU: u32 = 0x0070_79b0;
const IS_MENU_ID_VISIBLE: u32 = 0x0070_2680;
const IS_TOP_MENU_ID: u32 = 0x0070_2450;
const ITEM_CONSTRUCT: u32 = 0x007a_62e0;
const ITEM_DATA_DELETE: u32 = 0x0044_59e0;
const KEY_LOOKUP: u32 = 0x0070_3be0;
const KEY_NAMES_KEYBOARD: u32 = 0x011d_52f0;
const KEY_NAMES_MOUSE: u32 = 0x011d_5240;
const KEY_NAMES_PAD: u32 = 0x011d_5130;
const KILL_ALL_OF_TYPE: u32 = 0x00ad_84e0;
const LAZY_OBJECT: u32 = 0x011d_aac4;
const LAZY_OBJECT_NEW: u32 = 0x0041_43c0;
const LEVEL_UP_MENU_ME: u32 = 0x011d_9fdc;
const LEVEL_UP_PLAYER: u32 = 0x011d_ea3c;
const LIST_APPEND: u32 = 0x0090_5820;
const LIST_APPEND_00905820: u32 = 0x0090_5820;
const LIST_BOX_ADD_ITEM: u32 = 0x007d_6ff0;
const LIST_BOX_BASE_DESTROY: u32 = 0x007d_6f80;
const LIST_BOX_BASE_NEW: u32 = 0x007d_6eb0;
const LIST_BOX_BELONGS_TO: u32 = 0x0072_42f0;
const LIST_BOX_COUNT: u32 = 0x0072_6c40;
const LIST_BOX_COUNT_00726C40: u32 = 0x0072_6c40;
const LIST_BOX_DESELECT_ALL: u32 = 0x007d_7b50;
const LIST_BOX_FOR_EACH: u32 = 0x0073_14c0;
const LIST_BOX_GET_ITEM: u32 = 0x007e_1110;
const LIST_BOX_HAS_FLAG: u32 = 0x0072_42c0;
const LIST_BOX_HAS_TILE: u32 = 0x0072_42f0;
const LIST_BOX_HIGHLIGHTED_ITEM: u32 = 0x007a_1910;
const LIST_BOX_INITIALIZE: u32 = 0x0075_a0d0;
const LIST_BOX_IS_ENABLED: u32 = 0x007d_7580;
const LIST_BOX_IS_SELECTED: u32 = 0x007d_7aa0;
const LIST_BOX_ITEM_DATA_007E1110: u32 = 0x007e_1110;
const LIST_BOX_SAVE_LIST_STATE: u32 = 0x0073_12e0;
const LIST_BOX_SELECT: u32 = 0x007d_7a80;
const LIST_BOX_SET_ENABLED: u32 = 0x007d_74f0;
const LIST_BOX_UNREGISTER: u32 = 0x0072_11c0;
const LIST_COUNT_005AE380: u32 = 0x005a_e380;
const LIST_DESTRUCT: u32 = 0x0046_ffb0;
const LIST_INSERT_SORTED: u32 = 0x007a_7eb0;
const LIST_IS_EMPTY: u32 = 0x0082_56d0;
const LIST_REMOVE_ALL: u32 = 0x004e_d900;
const LIST_VTABLE: u32 = 0x0f13_0000;
const LOADING_BYTE: u32 = 0x011a_0294;
const LOADING_MENU: u32 = 0x011d_a0c0;
const LOADING_MENU_CHECK: u32 = 0x0045_8110;
const LOADING_MENU_HANDLER: u32 = 0x0078_aa90;
const LOADING_MENU_UPDATE: u32 = 0x0078_9820;
const LOG_MESSAGE: u32 = 0x005b_5e40;
const LOOKUP_FORM: u32 = 0x0048_39c0;
const MAIN_OBJECT: u32 = 0x011d_ea0c;
const MAKE_LOAD_SCREEN_LIST: u32 = 0x0078_a5a0;
const MANAGER_ROW_COUNT: u32 = 0x0073_b020;
const MANAGER_TERMINAL_REFERENCE: u32 = 0x0070_7af0;
const MANAGER_WIDTH: u32 = 0x0074_7d00;
const MAX_OF_TWO: u32 = 0x0040_3940;
const MAX_POINTS: u32 = 0x5c;
const MEDIA_CLEAR: u32 = 0x0082_fa30;
const MEDIA_CLOSE: u32 = 0x0083_04a0;
const MEDIA_FINISH: u32 = 0x0083_04c0;
const MEDIA_PLAY: u32 = 0x0083_00c0;
const MEMCPY: u32 = 0x0040_1460;
const MEMSET: u32 = 0x0040_3d30;
const MENUS_ROOT_GETTER: u32 = 0x0058_6150;
const MENU_BASE_DESTRUCTOR: u32 = 0x00a1_c520;
const MENU_CALLBACK: u32 = 0x007d_69d0;
const MENU_DESTROY: u32 = 0x00a1_c520;
const MENU_DESTRUCTOR: u32 = 0x00a1_c520;
const MENU_FADE_STATE: u32 = 0x0059_bb30;
const MENU_FLAGS_SET: u32 = 0x0075_f6f0;
const MENU_FLAGS_TEST: u32 = 0x004a_4080;
const MENU_PREP_FOR_VISIBILITY: u32 = 0x00a1_dc20;
const MENU_REFRESH_A: u32 = 0x007d_6160;
const MENU_REFRESH_B: u32 = 0x007d_6d70;
const MENU_REFRESH_C: u32 = 0x007d_6550;
const MENU_REFRESH_D: u32 = 0x007d_6d70;
const MENU_RENDER_TEMPLATE: u32 = 0x00a1_ddb0;
const MENU_REQUEST: u32 = 0x007d_48a0;
const MENU_SET_MENU_TILE: u32 = 0x00a1_dc70;
const MENU_START_FADE_OUT: u32 = 0x00a1_d910;
const MENU_TILES: u32 = 0x2c;
const MENU_VTABLE: u32 = 0x0f12_0000;
const MESSAGE_CALLBACK: u32 = 0x007d_3a30;
const MESSAGE_MENU_ACTIVE: u32 = 0x007a_92a0;
const MESSAGE_MENU_RESULT: u32 = 0x0070_3fa0;
const MIN_004A8F20: u32 = 0x004a_8f20;
const MIN_OF_TWO: u32 = 0x0042_f5a0;
const MODEL_SET_SCALE: u32 = 0x0044_0490;
const MOD_IS_ACTIVE: u32 = 0x0046_4db0;
const MOD_LIST_HEAD: u32 = 0x0045_dfc0;
const NETWORK_CALLBACK: u32 = 0x007d_6990;
const NETWORK_UTILITY_INSTANCE: u32 = 0x00af_2c90;
const NETWORK_UTILITY_SET_CALLBACK: u32 = 0x00af_2d70;
const NEXT_FLASH_TIME: u32 = 0x011d_96a0;
const NI_POINTER_DESTRUCTOR: u32 = 0x0045_cec0;
const NODE_DELETE: u32 = 0x0047_02f0;
const NODE_ITEM: u32 = 0x0068_15c0;
const NODE_NEXT: u32 = 0x0072_6070;
const NODE_SELF: u32 = 0x0068_15c0;
const NODE_SET_NEXT: u32 = 0x006e_cd40;
const OBJECT_CALL_009698A0: u32 = 0x0096_98a0;
const ONE_DOUBLE: u32 = 0x0101_2070;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPTIONS_LIST_HAS_SELECTION: u32 = 0x007d_7630;
const OPTION_LABELS: u32 = 0x011d_51d0;
const OPTION_TEXT: u32 = 0x004c_69f0;
const OUTSIDE: [u32; 77] = [
    FREE,
    ARRAY_IS_FULL,
    ELEMENT_CONSTRUCT,
    LIST_DESTRUCT,
    LIST_BOX_UNREGISTER,
    SKILL_LIST_DESTROY_00721150,
    MENU_DESTROY,
    TILE_GET_MENU_BY_CLASS,
    FOCUS_OWNER_004B7210,
    INTERFACE_TILE_00586150,
    TILE_READ_FILE,
    TILE_GET_MENU,
    MENU_SET_MENU_TILE,
    REPORT_005B5E40,
    TILE_GET_FLOAT,
    TILE_GET_MAXIMUM_DEPTH,
    TILE_SET_FLOAT,
    TILE_SET_INT,
    TILE_SET_STRING,
    TILE_POKE,
    TEXT_TO_TRAIT,
    SHOW_TUTORIAL,
    SETTING_STRING,
    SETTING_INT,
    PRINT_FORMATTED,
    STRING_COPY,
    STRING_LENGTH,
    PLAYER_LEVEL,
    ACTOR_VALUE_OWNER_00648BC0,
    HANDLE_ENTRY_POINT,
    PERK_LIST_FIRST_00460FB0,
    LIST_COUNT_005AE380,
    LIST_BOX_INITIALIZE,
    LIST_BOX_FOR_EACH,
    LIST_BOX_SAVE_LIST_STATE,
    LIST_BOX_ITEM_DATA_007E1110,
    HUD_CLEAR_XP_METER,
    PROGRESSION_00464E10,
    PROGRESSION_008D5270,
    PROGRESSION_READY_TO_LEVEL_UP,
    ACTOR_UPDATE_MAGIC,
    STATS_UPDATE_PLAYER_NAME,
    STATS_UPDATE_PLAYER_TITLE,
    MENU_START_FADE_OUT,
    ACTOR_VALUE_ICON,
    ACTOR_VALUE_DESC,
    ACTOR_VALUE_BADGE,
    PLAY_MENU_SOUND,
    FULL_NAME_GET,
    PERK_DESCRIPTION,
    TILE_GET_STRING,
    TILE_PARENT_0045CD60,
    TILE_IS_TRUE,
    ADD_USER_TRAIT,
    FTOL2,
    MIN_004A8F20,
    INT_PAIR_00647B70,
    SOUND_CHECK_00525430,
    FLAG_004A4040,
    AUDIO_INSTANCE,
    GET_SOUND_HANDLE_BY_NAME,
    SOUND_HANDLE_PLAY,
    SOUND_HANDLE_DESTROY,
    MENU_PREP_FOR_VISIBILITY,
    TILE_GET_CHILD_BY_ID,
    TILE_PLAY_TILE_SOUND,
    ACTOR_GET_CLASS,
    CLASS_TAGS_005A5F40,
    ARRAY_SIZE_0044DDC0,
    ARRAY_ELEMENT_006B3160,
    ARRAY_CLEAR_008454F0,
    PERK_ENTRY_005EB900,
    COMPARE_STRINGS_00408B20,
    PERK_LEVEL_006AABF0,
    PERK_NUM_RANKS_005D4EE0,
    ARRAY_DESTROY_00788390,
    POINT_PERCENT_004BD510,
];
const OWNER_SET_CALLBACK_A: u32 = 0x0061_cc40;
const OWNER_SET_CALLBACK_B: u32 = 0x0086_cf00;
const PERKS_LIST: u32 = 0x94;
const PERK_DESCRIPTION: u32 = 0x005e_bac0;
const PERK_EFFECT_LIST: u32 = 0x011d_a050;
const PERK_ENTRY_005EB900: u32 = 0x005e_b900;
const PERK_FLAG_005EB5E0: u32 = 0x005e_b5e0;
const PERK_FLAG_007A9280: u32 = 0x007a_9280;
const PERK_IS_ATTAINABLE: u32 = 0x005e_ba00;
const PERK_LEVEL_006AABF0: u32 = 0x006a_abf0;
const PERK_LIST_FIRST_00460FB0: u32 = 0x0046_0fb0;
const PERK_NUM_RANKS_005D4EE0: u32 = 0x005d_4ee0;
const PIPBOY_RESET_COLORS: u32 = 0x007f_7f40;
const PLACEMENT_NEW: u32 = 0x006e_6da0;
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_LEVEL: u32 = 0x0087_f9f0;
const PLAYER_TERMINAL_ACCESS: u32 = 0x0096_6c60;
const PLAYER_VALUES_VTABLE: u32 = 0x0f11_0000;
const PLAYER_VTABLE: u32 = 0x0f10_0000;
const PLAY_MENU_SOUND: u32 = 0x0071_7280;
const PLAY_SHUTDOWN_SOUND: u32 = 0x007f_fe40;
const POINTER_LIST_ADD: u32 = 0x004e_d8c0;
const POINTER_LIST_ADD_TAIL: u32 = 0x004e_d8c0;
const POINTER_LIST_COUNT: u32 = 0x0044_ddc0;
const POINTER_LIST_DESTRUCTOR: u32 = 0x004a_1a30;
const POINTER_LIST_IS_EMPTY: u32 = 0x0076_b610;
const POINTER_LIST_NEXT: u32 = 0x0057_cbe0;
const POINTER_LIST_REMOVE_ALL: u32 = 0x004e_d900;
const POINTER_LIST_REMOVE_HEAD: u32 = 0x007b_5390;
const POINTER_LIST_REMOVE_TAIL: u32 = 0x004e_df00;
const POINTER_LIST_STEP: u32 = 0x0068_3520;
const POINTER_LIST_STEP_GLOBAL: u32 = 0x0057_cbe0;
const POINT_PERCENT_004BD510: u32 = 0x004b_d510;
const POPULATE_OPTIONS_LIST_BOX: u32 = 0x007d_42b0;
const PREP_FOR_VISIBILITY: u32 = 0x00a1_dc20;
const PREP_SAVE_LOAD: u32 = 0x007d_3b60;
const PRINT_FORMATTED: u32 = 0x0040_6d00;
const PRINT_MESSAGE: u32 = 0x005b_5e40;
const PROGRESSION_00464E10: u32 = 0x0046_4e10;
const PROGRESSION_008D5270: u32 = 0x008d_5270;
const PROGRESSION_READY_TO_LEVEL_UP: u32 = 0x008d_51f0;
const RANDOM_BELOW: u32 = 0x005a_00a0;
const REFERENCE_FORM: u32 = 0x007a_f430;
const REMOVE_SAVE_GAME: u32 = 0x0084_67e0;
const RENDER_MENU_BACKGROUND: u32 = 0x0087_1dc0;
const REPORT_005B5E40: u32 = 0x005b_5e40;
const RESUME_BACKGROUND_THREAD: u32 = 0x0078_d020;
const RETRY_TIME: u32 = 0x011d_95c0;
const ROOT: u32 = 0x5000;
const ROOT_VALUE_010704E8: u32 = 0x0107_04e8;
const ROOT_VALUE_010704F0: u32 = 0x0107_04f0;
const ROUND_FLOAT: u32 = 0x004e_4430;
const ROUND_TO_MULTIPLE: u32 = 0x004b_d510;
const ROWS_PER_COLUMN: u32 = 0x0103_56f8;
const ROW_ARRAY_DELETE: u32 = 0x0070_21b0;
const SAVE_ENTRY_IS_CORRUPT: u32 = 0x0084_6b30;
const SAVE_LOAD_ENTRIES_CLEAR: u32 = 0x007d_8e20;
const SAVE_LOAD_IDLE: u32 = 0x007d_5af0;
const SAVE_LOAD_LIST_DESTRUCTOR: u32 = 0x007d_7d30;
const SAVE_LOAD_LIST_IS_ENABLED: u32 = 0x007d_88a0;
const SAVE_LOAD_LIST_SET_ENABLED: u32 = 0x007d_8810;
const SAVE_LOAD_LIST_SET_SELECTION: u32 = 0x007d_8d60;
const SAVE_MANAGER_CAN_SAVE: u32 = 0x0085_0fe0;
const SAVE_MANAGER_PATH: u32 = 0x0084_ff30;
const SAVE_MANAGER_RELEASE: u32 = 0x0085_1540;
const SCOPE_GUARD_DESTROY: u32 = 0x0040_4ee0;
const SCOPE_GUARD_NEW: u32 = 0x0040_4eb0;
const SCREEN_ASPECT_RATIO: u32 = 0x0070_6e70;
const SCREEN_WIDTH: u32 = 0x0070_6e50;
const SELECTED_TEXT: u32 = 0x0107_1b64;
const SETTING_FLOAT: u32 = 0x0052_6ac0;
const SETTING_GET_BOOL: u32 = 0x0045_4af0;
const SETTING_GET_VALUE: u32 = 0x0045_03f0;
const SETTING_INT: u32 = 0x0043_d4d0;
const SETTING_MAXIMUM_011DAB60: u32 = 0x011d_ab60;
const SETTING_MINIMUM_011DAB98: u32 = 0x011d_ab98;
const SETTING_SET_BOOL: u32 = 0x004d_e2d0;
const SETTING_SET_INT: u32 = 0x0045_ce80;
const SETTING_STRING: u32 = 0x0040_3df0;
const SETTING_STRING_004C69F0: u32 = 0x004c_69f0;
const SETTING_VALUE: u32 = 0x0043_d4d0;
const SETTING_VALUE_SLOT: u32 = 0x0043_d4d0;
const SETUP_FOR_MAIN_MENU: u32 = 0x0078_d280;
const SET_CURRENT_FOCUS_TARGET: u32 = 0x0071_5860;
const SET_DIALOG_FLAG: u32 = 0x0076_1460;
const SET_DIALOG_PAUSE: u32 = 0x0070_5110;
const SET_HARDCORE: u32 = 0x0096_9e90;
const SET_PAUSE_MENU_MODE: u32 = 0x007a_af20;
const SET_STRING_FIELD: u32 = 0x0048_9100;
const SET_TILE_LABEL: u32 = 0x0070_7e10;
const SHOW_MESSAGE: u32 = 0x0070_3e80;
const SHOW_TUTORIAL: u32 = 0x0071_8630;
const SIGN_IN_OBJECT: u32 = 0x011d_df38;
const SIMPLE_LIST_DESTRUCTOR: u32 = 0x0046_ffb0;
const SIMPLE_LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
const SKILLS_LIST: u32 = 0x64;
const SKILL_LIST_ADD_ITEM: u32 = 0x0075_4690;
const SKILL_LIST_DESTROY_00721150: u32 = 0x0072_1150;
const SKILL_LIST_NUM_UNFILTERED: u32 = 0x0072_6660;
const SLIDER_STEP: u32 = 0x004b_d510;
const SOUNDS_TO_PLAY: u32 = 0x011d_9604;
const SOUND_CHECK_00525430: u32 = 0x0052_5430;
const SOUND_HANDLE_DESTROY: u32 = 0x0048_3710;
const SOUND_HANDLE_DESTRUCTOR: u32 = 0x0048_3710;
const SOUND_HANDLE_PLAY: u32 = 0x00ad_8830;
const SOUND_HANDLE_PLAY_AFTER: u32 = 0x00ad_8870;
const SOUND_HANDLE_RELEASE: u32 = 0x00ad_8d10;
const SOUND_HANDLE_STOP: u32 = 0x00ad_88f0;
const SOUND_LIST_ADD: u32 = 0x0076_b6a0;
const SOUND_LIST_CLEAR: u32 = 0x0076_b7a0;
const SOUND_LIST_NEXT: u32 = 0x0084_e3a0;
const STACKING_TYPE_ONE: u32 = 0x0107_04f0;
const START_FLOAT_MAX: u32 = 0x0101_6970;
const START_IDENTITY: u32 = 0x0046_4f30;
const START_IS_TOP_MENU_ID: u32 = 0x0070_2450;
const START_MEMSET: u32 = 0x0040_3d30;
const START_MENU: u32 = 0x011d_aac0;
const START_MENU_CLASS_GETTER: u32 = 0x0070_ede0;
const START_MENU_FLAG_1: u32 = 0x004a_4040;
const START_MENU_SET_MENU_TILE: u32 = 0x00a1_dc70;
const START_MENU_START_FADE_OUT: u32 = 0x00a1_d910;
const START_OPERATOR_DELETE: u32 = 0x0040_1030;
const START_OPERATOR_NEW: u32 = 0x0040_1000;
const START_RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const START_SETTING_STRING: u32 = 0x0040_3df0;
const START_STRING_SET: u32 = 0x0040_37f0;
const START_TILE_ADD_USER_TRAIT: u32 = 0x00a0_0940;
const START_TILE_GET_MAXIMUM_DEPTH: u32 = 0x00a0_1530;
const START_TILE_GET_MENU: u32 = 0x00a0_3c90;
const START_TILE_GET_MENU_BY_CLASS: u32 = 0x00a0_9030;
const START_TILE_GET_STRING: u32 = 0x00a0_11f0;
const START_TILE_GET_VALUE: u32 = 0x00a0_11b0;
const START_TILE_IS_TRUE: u32 = 0x00a0_1230;
const START_TILE_PARENT: u32 = 0x0045_cd60;
const START_TILE_READ_FILE: u32 = 0x00a0_1b00;
const START_TILE_SET_INT: u32 = 0x0070_0320;
const START_TILE_SET_STRING: u32 = 0x00a0_1350;
const START_TRAIT_Y: u32 = 4002;
const STATS_UPDATE_PLAYER_NAME: u32 = 0x007d_f4e0;
const STATS_UPDATE_PLAYER_TITLE: u32 = 0x007d_f5d0;
const STRING_APPEND: u32 = 0x0040_6d50;
const STRING_COMPARE: u32 = 0x0040_8b20;
const STRING_CONSTRUCTOR: u32 = 0x0040_37b0;
const STRING_COPY: u32 = 0x0040_6d30;
const STRING_COPY_NARROW: u32 = 0x0040_6d00;
const STRING_DESTROY: u32 = 0x0040_37d0;
const STRING_DESTRUCTOR: u32 = 0x0040_37d0;
const STRING_FORMAT: u32 = 0x0040_6f60;
const STRING_LENGTH: u32 = 0x0040_48e0;
const STRING_NEW: u32 = 0x0040_37b0;
const STRING_SET: u32 = 0x0043_8390;
const STRING_SPRINTF: u32 = 0x0040_6f60;
const STRING_UPDATE: u32 = 0x007b_52a0;
const STRLEN: u32 = 0x0044_a670;
const STRTOL: u32 = 0x00ec_8d08;
const SYSTEM_COLOR_GET: u32 = 0x0071_90a0;
const SYSTEM_COLOR_GET_COLOR: u32 = 0x0071_9060;
const SYSTEM_COLOR_GET_INSTANCE: u32 = 0x0071_8b60;
const SYSTEM_COLOR_INSTANCE: u32 = 0x0071_8b60;
const SYSTEM_COLOR_SET: u32 = 0x0071_9120;
const SYSTEM_COLOR_SET_COLOR: u32 = 0x0071_90e0;
const TEST_TARGET_00700270: u32 = 0x0070_0270;
const TEXTURE_OWNER: u32 = 0x011d_ea10;
const TEXTURE_OWNER_CALL: u32 = 0x0045_7d70;
const TEXT_CURRENT_VALUE: u32 = 0x0107_02d8;
const TEXT_TO_TRAIT: u32 = 0x00a0_1860;
const TICK_COUNT: u32 = 0x0045_7fe0;
const TICK_CREATED: u32 = 0x011d_aab4;
const TILES: u32 = 0x10c;
const TILE_ADD_NEEDS_UPDATE: u32 = 0x00a0_7530;
const TILE_ADD_USER_TRAIT: u32 = 0x00a0_0940;
const TILE_BOTTOM_00A01440: u32 = 0x00a0_1440;
const TILE_FIND_BY_NAME: u32 = 0x00a0_8b20;
const TILE_FLAG_GETTER_0071AA80: u32 = 0x0071_aa80;
const TILE_FLAG_SETTER_0071AA60: u32 = 0x0071_aa60;
const TILE_GET_CHILD_BY_ID: u32 = 0x00a0_3eb0;
const TILE_GET_CHILD_BY_NAME: u32 = 0x00a0_3da0;
const TILE_GET_FADE_FINISHED: u32 = 0x00a0_7fc0;
const TILE_GET_FLOAT: u32 = 0x00a0_11b0;
const TILE_GET_MAXIMUM_DEPTH: u32 = 0x00a0_1530;
const TILE_GET_MENU: u32 = 0x00a0_3c90;
const TILE_GET_MENU_BY_CLASS: u32 = 0x00a0_9030;
const TILE_GET_MENU_TILE: u32 = 0x00a0_3d40;
const TILE_GET_STRING: u32 = 0x00a0_11f0;
const TILE_GET_VALUE: u32 = 0x00a0_0f30;
const TILE_GET_VALUE_Q: u32 = 0x00a0_0e90;
const TILE_IS_TRUE: u32 = 0x00a0_1230;
const TILE_IS_VISIBLE: u32 = 0x00a0_40a0;
const TILE_LOCK: u32 = 0x00a0_44f0;
const TILE_MODEL: u32 = 0x0056_c7f0;
const TILE_PARENT: u32 = 0x0045_cd60;
const TILE_PARENT_0045CD60: u32 = 0x0045_cd60;
const TILE_PLAY_TILE_SOUND: u32 = 0x00a0_b110;
const TILE_POKE: u32 = 0x00a0_1290;
const TILE_POSITION_A: u32 = 0x00a0_13d0;
const TILE_POSITION_B: u32 = 0x00a0_1440;
const TILE_READER: u32 = 0x0058_6150;
const TILE_READ_FILE: u32 = 0x00a0_1b00;
const TILE_SCREEN_X: u32 = 0x00a0_13d0;
const TILE_SET_COUNT: u32 = 0x0071_5c60;
const TILE_SET_FLOAT: u32 = 0x00a0_12d0;
const TILE_SET_INT: u32 = 0x0070_0320;
const TILE_SET_INT_FROM_VALUE: u32 = 0x0071_5c60;
const TILE_SET_LABEL_00707E10: u32 = 0x0070_7e10;
const TILE_SET_STRING: u32 = 0x00a0_1350;
const TILE_SET_TEXT: u32 = 0x0070_7e10;
const TILE_SET_VALUE: u32 = 0x00a0_12d0;
const TILE_TEXT_TO_TRAIT: u32 = 0x00a0_1860;
const TILE_UNLOCK: u32 = 0x00a0_4500;
const TILE_VALUE_00700300: u32 = 0x0070_0300;
const TILE_VALUE_SET_FLOAT: u32 = 0x00a0_a270;
const TOP_TEXT: u32 = 0x0106_f894;
const TRAITS: [(u32, u32); 9] = [
    (UT_MAX_POINTS, 0x101),
    (UT_CURR_POINTS, 0x102),
    (UT_SELECTED, 0x103),
    (UT_BASE_VALUE, 0x104),
    (UT_CURRENT_PAGE, 0x105),
    (UT_EXTRA_VALUE, 0x106),
    (UT_ADDED_VALUE, 0x107),
    (UT_TEXT_ALPHA, 0x108),
    (UT_RANK, 0x109),
];
const TRAIT_ALPHA: u32 = 4009;
const TRAIT_FONT: u32 = 4025;
const TRAIT_HEIGHT: u32 = 4016;
const TRAIT_LIST_INDEX: u32 = 4012;
const TRAIT_WRAP_WIDTH: u32 = 4026;
const TUTORIAL_MENU_CREATE: u32 = 0x007e_8890;
const TUTORIAL_SHOW_MESSAGE: u32 = 0x0071_8630;
const TYPE_DESCRIPTOR_FORM_DERIVED_A: u32 = 0x0118_6130;
const TYPING_SOUND_SCALE: u32 = 0x0101_6ff0;
const UPDATE_HIGHLIGHTED_SAVE_GAME_INFO: u32 = 0x007d_4df0;
const USER_OPTION_NEW: u32 = 0x007d_6350;
const UT_ADDED_VALUE: u32 = 0x011d_9ff0;
const UT_BASE_VALUE: u32 = 0x011d_9fe4;
const UT_CURRENT_PAGE: u32 = 0x011d_9fe8;
const UT_CURR_POINTS: u32 = 0x011d_9fd8;
const UT_EXTRA_VALUE: u32 = 0x011d_9fec;
const UT_MAX_POINTS: u32 = 0x011d_9fd4;
const UT_RANK: u32 = 0x011d_9ff8;
const UT_SELECTED: u32 = 0x011d_9fe0;
const UT_TEXT_ALPHA: u32 = 0x011d_9ff4;
const VALUE_ADD_ACTION_FLOAT: u32 = 0x00a0_9080;
const VALUE_ADD_ACTION_TILE: u32 = 0x00a0_9130;
const VALUE_CALCULATE: u32 = 0x00a0_9410;
const VALUE_CLEAR_ACTIONS: u32 = 0x00a0_9200;
const VATS_SET_MODE: u32 = 0x009c_6c30;
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
const VECTOR_DESTRUCTOR_ITERATOR: u32 = 0x00ec_5fce;
const WIDTH_LIMIT: u32 = 0x0107_4b88;
const WORD_AT_0X10: u32 = 0x0044_edb0;
const WORD_AT_FOUR: u32 = 0x0072_6070;
const WORD_AT_ZERO: u32 = 0x0055_9450;
const WORD_LIST: u32 = 0x180;
const WORD_LIST_CONSTRUCTOR: u32 = 0x0068_0890;
const WORD_LIST_REMOVE: u32 = 0x0090_5330;
const XUI_IS_UP: u32 = 0x0070_edf0;
const Y_OFFSET_SMALL_SCREEN: u32 = 0x0104_f2f0;
const ZERO_DOUBLE: u32 = 0x0101_2060;

type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
type LabelLog = Rc<RefCell<Vec<(u32, u32)>>>;
type Values = Rc<RefCell<HashMap<(u32, u32), f32>>>;
struct Rig<'a> {
    e: &'a mut Engine,
    calls: Calls,
    values: Values,
}
impl Rig<'_> {
    fn with(&mut self, addr: u32, mut f: impl FnMut(&mut Engine, &[u32]) -> Ret + 'static) {
        let calls = self.calls.clone();
        self.e.register_double(addr, move |e, a| {
            calls.borrow_mut().push((addr, a.to_vec()));
            f(e, a)
        });
    }

    fn stub(&mut self, addr: u32, value: u32) {
        self.with(addr, move |_, _| eax(value));
    }

    fn stub_float(&mut self, addr: u32, value: f32) {
        self.with(addr, move |_, _| st0(value));
    }

    fn calls_to(&self, addr: u32) -> Vec<Vec<u32>> {
        self.calls
            .borrow()
            .iter()
            .filter(|(a, _)| *a == addr)
            .map(|(_, args)| args.clone())
            .collect()
    }

    fn order(&self) -> Vec<u32> {
        self.calls.borrow().iter().map(|(a, _)| *a).collect()
    }
    fn clear_calls(&self) {
        self.calls.borrow_mut().clear();
    }
    fn alloc(&mut self, size: u32) -> u32 {
        self.e.mem.alloc(size)
    }

    fn menu(&mut self) -> Ptr<StartMenu> {
        let menu = self.e.new_object::<StartMenu>();
        self.e.set_global(START_MENU, menu.addr());
        menu
    }
    fn set_tile(&self, tile: u32, id: u32, value: f32) {
        self.values.borrow_mut().insert((tile, id), value);
    }

    fn nodes(&mut self, items: &[u32]) -> u32 {
        let mut next = 0;
        for item in items.iter().rev() {
            let node = self.alloc(8);
            self.e.mem.set_u32(node, *item);
            self.e.mem.set_u32(node + 4, next);
            next = node;
        }
        next
    }

    fn list_box(&mut self, items: &[u32]) -> Ptr<ListBox> {
        let list = self.e.new_object::<ListBox>();
        if let Some((first, rest)) = items.split_first() {
            let rest = self.nodes(rest);
            self.e.mem.set_u32(list.addr() + 4, *first);
            self.e.mem.set_u32(list.addr() + 8, rest);
        }
        list
    }

    fn item(&mut self, tile: u32, key: u32) -> u32 {
        let item = self.alloc(0x10);
        self.e.mem.set_u32(item, tile);
        self.e.mem.set_u32(item + 4, key);
        item
    }
}
impl Rig<'_> {
    fn real_flags(&mut self) {
        self.with(MENU_FLAGS_TEST, |e, a| {
            eax(u32::from(e.mem.u32(a[0] + 0x1a8) & a[1] != 0))
        });
        self.with(MENU_FLAGS_SET, |e, a| {
            let flags = e.mem.u32(a[0] + 0x1a8);
            let flags = if a[2] as u8 != 0 {
                flags | a[1]
            } else {
                flags & !a[1]
            };
            e.mem.set_u32(a[0] + 0x1a8, flags);
            eax(0)
        });
    }

    fn vtable_with(&mut self, slot: u32, value: u32) -> u32 {
        let vtable = self.alloc(0x100);
        let target = 0x0eee_0000 + vtable + slot;
        self.e.mem.set_u32(vtable + slot, target);
        self.stub(target, value);
        vtable
    }

    fn object(&mut self, vtable: u32) -> u32 {
        let object = self.alloc(0x40);
        self.e.mem.set_u32(object, vtable);
        object
    }
}
impl Rig<'_> {
    fn list_vtable(&mut self, menu: Ptr<StartMenu>, offset: u32, highlight: u32) -> [u32; 3] {
        let vtable = self.alloc(0x40);
        let base = 0x0eee_2000 + offset * 0x10;
        let targets = [base, base + 4, base + 0x1c];
        self.e.mem.set_u32(vtable, targets[0]);
        self.e.mem.set_u32(vtable + 4, targets[1]);
        self.e.mem.set_u32(vtable + 0x1c, targets[2]);
        self.e.mem.set_u32(menu.addr() + offset, vtable);
        self.stub(targets[0], 0);
        self.stub(targets[1], highlight);
        self.stub(targets[2], 0);
        targets
    }
}
impl Rig<'_> {
    fn option(&mut self, value: u32, second: u32, count: u32) -> u32 {
        let option = self.alloc(0x30);
        self.e.mem.set_u32(option + 0x14, value);
        self.e.mem.set_u32(option + 0x18, second);
        self.e.mem.set_u32(option + 0x20, count);
        option
    }

    fn flags(&mut self, set: u32) {
        self.with(MENU_FLAGS_TEST, move |_, a| eax(u32::from(a[1] & set != 0)));
    }

    fn vtable_slots(&mut self, slots: &[(u32, u32)]) -> u32 {
        let vtable = self.alloc(0x100);
        for (slot, value) in slots {
            let target = 0x0eee_0000 + vtable + slot;
            self.e.mem.set_u32(vtable + slot, target);
            self.stub(target, *value);
        }
        vtable
    }

    fn float_settings(&mut self, values: &[(u32, f32)]) -> HashMap<u32, u32> {
        let mut slots = HashMap::new();
        for (setting, value) in values {
            let slot = self.alloc(4);
            self.e.mem.set_f32(slot, *value);
            slots.insert(*setting, slot);
        }
        let table = slots.clone();
        self.with(FLOAT_SLOT, move |_, a| {
            eax(table.get(&a[0]).copied().unwrap_or(0))
        });
        slots
    }

    fn slider_math(&mut self) {
        self.with(SLIDER_STEP, |_, a| st0(f32::from_bits(a[0])));
        self.with(FLOAT_TO_INT, |_, a| {
            let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
            eax(value as i32 as u32)
        });
    }

    fn running_menu(&mut self) -> u32 {
        let menu = self.menu().addr();
        self.flags(0x20);
        menu
    }
}
fn row(e: &mut Engine, bytes: &[u8]) -> u32 {
    let row = e.mem.alloc(8);
    let data = e.mem.alloc(bytes.len().max(1) as u32);
    e.mem.write(data, bytes);
    e.mem.set_u32(row, data);
    e.mem.set_u32(row + 4, bytes.len() as u32);
    row
}
fn menu(e: &mut Engine) -> Ptr<HackingMenu> {
    pages(e, &[HACKING_MENU]);
    let this = e.new_object::<HackingMenu>();
    for i in 0..8 {
        e.mem.set_u32(this.addr() + TILES + 4 * i, 0x100 + 4 * i);
    }
    e.set_global(HACKING_MENU, this.addr());
    this
}
fn pages(e: &mut Engine, addresses: &[u32]) {
    for &address in addresses {
        if !e.mem.is_mapped(address) {
            e.map(address & !0xfff, 0x1000);
        }
    }
}
fn n054_menu_stub(e: &mut Engine, addresses: &[u32]) {
    for &address in addresses {
        e.register_double(address, |_, _| Ret::default());
    }
}
fn next_frame(e: &mut Engine, size: u32) -> u32 {
    e.next_stack_local(size)
}
fn elements_scene(r: &mut Rig) -> Rc<RefCell<Vec<(u32, u32)>>> {
    let added = Rc::new(RefCell::new(Vec::new()));
    let log = added.clone();
    r.with(ARRAY_ADD, move |e, a| {
        log.borrow_mut().push((a[0], e.mem.u32(a[1])));
        eax(0)
    });
    r.with(START_OPERATOR_NEW, |e, a| eax(e.mem.alloc(a[0])));
    r.with(OPTION_TEXT, |_, a| eax(a[0] + 1));
    r.with(START_SETTING_STRING, |_, a| eax(a[0] + 2));
    r.with(USER_OPTION_NEW, |_, a| eax(a[0]));
    r.stub(FIRST_WORD, 0);
    added
}
fn eax(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}
fn n054_menu_idle_ready(e: &mut Engine, this: Ptr<HackingMenu>) {
    e.mem.set_u32(this.addr() + 0x24, 1);
    n054_menu_answer(e, IS_TOP_MENU_ID, 1);
    n054_menu_stub(e, &[INTERFACE_SINGLETON, ANIMATING_TEXT_UPDATE]);
    n054_menu_answer(e, GAMEPAD_IN_USE, 0);
    n054_menu_pages(e, &[FLASH_PERIOD]);
    e.set_global(FLASH_PERIOD_INITIALIZED, 1u32);
    e.set_global(NEXT_FLASH_TIME, u32::MAX);
    n054_menu_answer(e, GAME_TIME, 0);
    e.set(this, HackingMenu::pCursorVis, 0x77);
    let manager = e.mem.alloc(0x100);
    e.set_global(INTERFACE_MANAGER, manager);
}
fn n054_menu_answer(e: &mut Engine, address: u32, eax: u32) {
    e.register_double(address, move |_, _| Ret {
        eax,
        ..Ret::default()
    });
}
fn n054_menu_pages(e: &mut Engine, addresses: &[u32]) {
    for &address in addresses {
        if !e.mem.is_mapped(address) {
            e.map(address & !0xfff, 0x1000);
        }
    }
}
fn scroll_scene(r: &mut Rig, container: f32, y: f32, height: f32) -> Ptr<ListBox> {
    let list = r.e.new_object::<ListBox>();
    r.e.set(list, ListBox::pContainerRect, Ptr::new(0x100));
    r.e.set(list, ListBox::pHighlightedItem, Ptr::new(0x200));
    r.e.set(list, ListBox::pScrollBar, Ptr::new(0x300));
    r.set_tile(0x100, TRAIT_HEIGHT, container);
    r.set_tile(0x200, START_TRAIT_Y, y);
    r.set_tile(0x200, TRAIT_HEIGHT, height);
    r.set_tile(0x200, TRAIT_LIST_INDEX, 0.0);
    r.set_tile(0x300, TEXT_CURRENT_VALUE, 0.0);
    list
}
fn n054_flow_stub(e: &mut Engine, addresses: &[u32]) {
    for &address in addresses {
        e.register_double(address, |_, _| Ret::default());
    }
}
fn help_scene(r: &mut Rig, enter_stack: Vec<u32>, companion_list: &[u32]) -> Ptr<StartMenu> {
    let menu = r.menu();
    r.e.mem.set_u32(menu.addr() + 0x50, 0x5000);
    let manager = r.alloc(0x600);
    for i in 0..0x29u32 {
        r.e.mem.set_u32(manager + 0x4d4 + 4 * i, i << 2);
    }
    r.stub(INTERFACE_MANAGER_GETTER, manager);
    r.stub(START_MENU_CLASS_GETTER, 0x3f5);
    r.with(GET_ENTER_STACK, move |_, a| {
        eax(enter_stack.get(a[1] as usize).copied().unwrap_or(0x3f5))
    });
    r.with(LOOKUP_FORM, |_, a| {
        eax(match a[0] {
            0x163 | 0x165 => 0xf1d,
            id if (0x168..0x168 + 0x29).contains(&id) => 0xf000 + (id - 0x168),
            _ => 0,
        })
    });
    r.with(START_RT_DYNAMIC_CAST, |_, a| {
        let derived_a = a[3] == TYPE_DESCRIPTOR_FORM_DERIVED_A;
        eax(if derived_a && (0xf000..0xf029).contains(&a[0]) {
            0xc000 + (a[0] - 0xf000)
        } else if !derived_a && a[0] == 0xf1d {
            0xbeef
        } else {
            0
        })
    });
    let list = r.nodes(companion_list);
    r.stub(FORM_LIST_HEAD, list);
    menu
}
fn select_engine(e: &mut Engine) {
    engine(e);
    e.register_double(ADD_USER_TRAIT, |_, a| {
        perk_list_box_eax(if a[0] == SELECTED_TEXT { 0x88 } else { 0x66 })
    });
    e.register_double(LIST_BOX_BELONGS_TO, |_, _| perk_list_box_eax(1));
    e.register_double(TILE_IS_TRUE, |e, a| {
        if a[1] == 0x88 {
            perk_list_box_eax(e.mem.u32(0x011d_af00))
        } else {
            perk_list_box_eax(1)
        }
    });
    perk_list_box_stub(e, &[TILE_SET_INT]);
}
fn perk_list_box_stub(e: &mut Engine, addrs: &[u32]) {
    for &addr in addrs {
        e.register_double(addr, |_, _| Ret::default());
    }
}
fn engine(e: &mut Engine) {
    e.map(0x011d_a000, 0x1000);
    e.map(0x011d_8000, 0x1000);
    e.map(0x0101_2000, 0x1000);
    e.set_global(ZERO_DOUBLE, 0.0f64);
    e.set_global(ONE_DOUBLE, 1.0f64);
    e.register_double(NODE_SELF, |_, a| perk_list_box_eax(a[0]));
    e.register_double(NODE_NEXT, |e, a| perk_list_box_eax(e.mem.u32(a[0] + 4)));
    e.register_double(ADD_USER_TRAIT, |_, _| perk_list_box_eax(0x66));
}
fn perk_list_box_eax(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}
fn level_up_menu_eax(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}
fn stub(e: &mut Engine, addresses: &[u32]) {
    for &address in addresses {
        e.register_double(address, |_, _| Ret::default());
    }
}
fn user_option(r: &mut Rig, value: u32, count: u32, kind: u32) -> u32 {
    let object = r.alloc(0x30);
    r.e.mem.set_u32(object + 0x14, value);
    r.e.mem.set_u32(object + 0x1c, kind);
    r.e.mem.set_u32(object + 0x20, count);
    object
}
fn n054_flow_list_doubles(e: &mut Engine) {
    e.register_double(IDENTITY, |_, a| a[0].into_ret());
    e.register_double(WORD_AT_FOUR, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(WORD_AT_ZERO, |e, a| e.mem.u32(a[0]).into_ret());
    e.register_double(STRLEN, |e, a| (e.mem.cstr(a[0]).len() as u32).into_ret());
    e.register_double(MIN_OF_TWO, |_, a| a[0].min(a[1]).into_ret());
    e.register_double(MAX_OF_TWO, |_, a| a[0].max(a[1]).into_ret());
    e.register_double(STRING_COMPARE, |e, a| {
        u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])).into_ret()
    });
    e.register_double(MEMCPY, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        Ret::default()
    });
}
fn add_item_engine(e: &mut Engine) {
    engine(e);
    e.register_double(TILE_GET_MENU, |_, _| perk_list_box_eax(0x5000));
    e.register_double(MENU_RENDER_TEMPLATE, |_, _| perk_list_box_eax(0x6000));
    e.register_double(TILE_GET_VALUE, |_, _| perk_list_box_eax(0));
    e.register_double(ALLOCATE, |e, a| perk_list_box_eax(e.mem.alloc(a[0])));
    e.register_double(ITEM_CONSTRUCT, |e, a| {
        let data = e.mem.u32(a[2]);
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u32(a[0] + 4, data);
        perk_list_box_eax(a[0])
    });
    e.register_double(LIST_BOX_HAS_FLAG, |_, _| perk_list_box_eax(1));
    e.register_double(LIST_BOX_COUNT_00726C40, |_, _| perk_list_box_eax(1));
    e.register_double(ADD_USER_TRAIT, |_, _| perk_list_box_eax(0x77));
    e.register_double(TILE_GET_FLOAT, |_, _| perk_list_box_st0(3.0));
    e.register_double(TILE_GET_VALUE_Q, |_, _| perk_list_box_eax(0x9000));
    perk_list_box_stub(
        e,
        &[
            TILE_SET_INT,
            TILE_SET_STRING,
            LIST_INSERT_SORTED,
            LIST_APPEND,
            INIT_TILE_POSITION,
            VALUE_CLEAR_ACTIONS,
            VALUE_ADD_ACTION_TILE,
            VALUE_ADD_ACTION_FLOAT,
            VALUE_CALCULATE,
            TILE_SET_FLOAT,
            TEXT_TO_TRAIT,
        ],
    );
}
fn perk_list_box_st0(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}
fn click_handler(vtable_of: Ptr<StartMenu>, r: &Rig) -> u32 {
    0x0eee_0000 + r.e.mem.u32(vtable_of.addr()) + 0xc
}
fn answer_st0(e: &mut Engine, address: u32, st0: f64) {
    e.register_double(address, move |_, _| Ret {
        st0,
        ..Ret::default()
    });
}
fn grid_doubles(e: &mut Engine) {
    e.register_double(OPERATOR_NEW, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    stub(e, &[OPERATOR_DELETE, ROW_ARRAY_DELETE]);
    e.register_double(VECTOR_CONSTRUCTOR_ITERATOR, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u64(a[0] + 8 * i, 0);
        }
        Ret::default()
    });
    e.register_double(WORD_AT_ZERO, |e, a| e.mem.u32(a[0]).into_ret());
    e.register_double(WORD_AT_FOUR, |e, a| e.mem.u32(a[0] + 4).into_ret());
    copy_memory(e);
}
fn copy_memory(e: &mut Engine) {
    e.register_double(MEMCPY, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        Ret::default()
    });
}
fn n054_flow_word_list(e: &mut Engine, this: Ptr<HackingMenu>, words: &[&[u8]]) -> Vec<u32> {
    let mut node = this.addr() + WORD_LIST;
    let mut texts = vec![];
    for (i, word) in words.iter().enumerate() {
        let text = e.mem.alloc(16);
        e.mem.set_cstr(text, word);
        texts.push(text);
        e.mem.set_u32(node, text);
        let next = if i + 1 < words.len() {
            e.mem.alloc(8)
        } else {
            0
        };
        e.mem.set_u32(node + 4, next);
        node = next;
    }
    texts
}
fn list_doubles(e: &mut Engine) {
    e.register_double(IDENTITY, |_, a| a[0].into_ret());
    e.register_double(WORD_AT_FOUR, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(WORD_AT_ZERO, |e, a| e.mem.u32(a[0]).into_ret());
    e.register_double(STRLEN, |e, a| (e.mem.cstr(a[0]).len() as u32).into_ret());
    e.register_double(MIN_OF_TWO, |_, a| a[0].min(a[1]).into_ret());
    e.register_double(MAX_OF_TWO, |_, a| a[0].max(a[1]).into_ret());
    e.register_double(STRING_COMPARE, |e, a| {
        u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])).into_ret()
    });
    e.register_double(MEMCPY, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        Ret::default()
    });
}
fn n054_menu_real_ftol(e: &mut Engine) {
    e.register_double(FTOL, |_, a| {
        let value = f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32));
        (value as i32).into_ret()
    });
}
fn click_scene(r: &mut Rig) -> Ptr<StartMenu> {
    r.real_flags();
    let menu = r.menu();
    r.list_vtable(menu, 0x114, 0x4040);
    r.list_vtable(menu, 0x174, 0x4041);
    r.e.mem.set_u32(menu.addr() + 4, 0x4400);
    r.e.mem.set_u32(menu.addr() + 0x40, 0x4500);
    r.stub(TICK_COUNT, 2000);
    r.e.set_global(TICK_CREATED, 1000u32);
    r.stub(0x0eee_7000, 0);
    menu
}
fn effect_array(e: &mut Engine) -> u32 {
    let buffer = e.mem.alloc(0x50);
    e.mem.set_u32(PERK_EFFECT_LIST + 4, buffer);
    e.mem.set_u32(PERK_EFFECT_LIST + 0xc, 4);
    e.register_double(PLACEMENT_NEW, |_, a| level_up_menu_eax(a[1]));
    buffer
}
fn highlight_list(e: &mut Engine, count: u32) -> Ptr<ListBox> {
    let list = Ptr::<ListBox>::new(e.mem.alloc(0x30));
    e.put_vtable(0x0f16_0000, &[0, 0, 0, 0, 0, 0x0000_8c14]);
    e.mem.set_u32(list.addr(), 0x0f16_0000);
    e.register_double(0x0000_8c14, |_, a| level_up_menu_eax(0x7000 + a[1]));
    e.set(list, ListBox::pContainerRect, Ptr::new(0x3000));
    e.set(list, ListBox::usNextIndex, count as u16);
    let mut node = list.addr() + 4;
    for index in 0..count {
        let item = e.mem.alloc(0xc);
        e.mem.set_u32(item, 0x7000 + index);
        e.mem.set_u32(node, item);
        if index + 1 < count {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
    e.register_double(TILE_GET_FLOAT, |_, a| {
        level_up_menu_st0(f64::from(a[0] - 0x7000))
    });
    list
}
fn level_up_menu_st0(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}
fn answer(e: &mut Engine, address: u32, eax: u32) {
    e.register_double(address, move |_, _| Ret {
        eax,
        ..Ret::default()
    });
}
fn level_up_menu_engine(e: &mut Engine) {
    for &addr in OUTSIDE.iter() {
        e.register_double(addr, |_, _| Ret::default());
    }
    e.map(0x011d_9000, 0x2000);
    e.map(0x011d_e000, 0x1000);
    e.map(0x011c_3000, 0x1000);
    e.map(0x0101_2000, 0x1000);
    e.map(0x0101_e000, 0x1000);
    e.map(0x0102_3000, 0x1000);
    e.map(0x0107_0000, 0x1000);
    e.set_global(ZERO_DOUBLE, 0.0f64);
    e.set_global(ONE_DOUBLE, 1.0f64);
    e.set_global(FULL_ALPHA_DOUBLE, 255.0f64);
    e.set_global(FULL_ALPHA_FLOAT, 255.0f32);
    e.set_global(HALF_ALPHA_FLOAT, 128.0f32);
    e.set_global(ROOT_VALUE_010704F0, 6006.0f64);
    e.set_global(ROOT_VALUE_010704E8, 102.0f64);
    for (address, id) in TRAITS {
        e.mem.set_u32(address, id);
    }
    e.register_double(NODE_SELF, |_, a| level_up_menu_eax(a[0]));
    e.register_double(NODE_NEXT, |e, a| level_up_menu_eax(e.mem.u32(a[0] + 4)));
    e.register_double(TEXT_TO_TRAIT, |_, a| level_up_menu_eax(a[0] & 0xffff));
    e.register_double(FTOL2, |_, a| {
        level_up_menu_eax(f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32) as i32 as u32)
    });

    let mut slots = vec![0u32; 0x4a4 / 4];
    slots[0x394 / 4] = 0x0000_8394;
    slots[0x48c / 4] = 0x0000_848c;
    slots[0x498 / 4] = 0x0000_8498;
    slots[0x4a0 / 4] = 0x0000_84a0;
    e.put_vtable(PLAYER_VTABLE, &slots);
    let mut values = vec![0u32; 8];
    values[7] = 0x0000_801c;
    e.put_vtable(PLAYER_VALUES_VTABLE, &values);
    let player = e.mem.alloc(0x100);
    e.mem.set_u32(player, PLAYER_VTABLE);
    e.mem.set_u32(player + 0xa4, PLAYER_VALUES_VTABLE);
    e.mem.set_u32(LEVEL_UP_PLAYER, player);
    e.register_double(0x0000_8394, |_, _| Ret::default());
    e.register_double(0x0000_848c, |_, _| level_up_menu_st0(40.0));
    e.register_double(0x0000_8498, |_, _| Ret::default());
    e.register_double(0x0000_84a0, |_, _| level_up_menu_eax(0x0000_0102));
    e.register_double(0x0000_801c, |_, a| level_up_menu_eax(a[1] + 10));
}
fn label_scene(r: &mut Rig, mode: u32, key: u32) -> (Ptr<StartMenu>, u32, u32) {
    let menu = r.menu();
    r.e.mem.set_u32(menu.addr() + 0x1c8, mode);
    let item = r.alloc(0x10);
    r.e.mem.set_u32(item + 0xc, 0x66);
    r.stub(INPUT_OBJECT_GETTER, 0x7e7e);
    r.stub(KEY_LOOKUP, key);
    r.stub(FIRST_WORD, 0xc4c4);
    r.with(START_SETTING_STRING, |_, a| eax(a[0] + 2));
    (menu, 0x9000, item)
}
fn remap_scene(r: &mut Rig) -> Ptr<StartMenu> {
    let menu = gamepad_scene(r);
    r.e.mem.set_u32(menu.addr() + 0x1c8, 3);
    r.e.set(menu, StartMenu::uiFlags, 0x1000);
    r.stub(LIST_BOX_IS_SELECTED, 1);
    let item = r.alloc(0x10);
    r.e.mem.set_u32(item + 0xc, 0x66);
    r.stub(LIST_BOX_HIGHLIGHTED_ITEM, item);
    r.stub(GAMEPAD_BUTTON_TO_KEY, 0x1ff);
    r.stub(INPUT_OBJECT_GETTER, 0x7e7e);
    r.e.mem.set_u32(menu.addr() + 0x68, 0x4800);
    r.e.mem.set_u32(menu.addr() + 0x3c, 0x4900);
    r.e.mem.set_u32(CONTROL_MODE_LABELS + 12, 0x5100);
    r.with(START_SETTING_STRING, |_, a| eax(a[0] + 2));
    menu
}
fn gamepad_scene(r: &mut Rig) -> Ptr<StartMenu> {
    r.real_flags();
    let menu = r.menu();
    let vtable = r.vtable_with(0xc, 0);
    r.e.mem.set_u32(menu.addr(), vtable);
    r.list_vtable(menu, 0x114, 0x4040);
    r.stub(START_IS_TOP_MENU_ID, 1);
    menu
}
fn delete_scene(r: &mut Rig) -> (u32, u32) {
    let menu = r.menu().addr();
    let vtable = r.vtable_slots(&[(4, 0x777), (0x14, 0x888)]);
    r.e.mem.set_u32(menu + 0x174, vtable);
    r.stub(LIST_BOX_HIGHLIGHTED_ITEM, 0x800);
    r.stub(OPTIONS_LIST_HAS_SELECTION, 0);
    r.with(START_SETTING_STRING, |_, a| eax(a[0]));
    r.with(FN_007D86C0, |_, a| eax(0x900 + a[1]));
    r.with(FN_007D6E90, |_, _| eax(0x6e90));
    (menu, vtable)
}
fn level_up_menu_menu(e: &mut Engine) -> u32 {
    let level_up_menu_menu = e.mem.alloc(0xcc);
    e.mem.set_u32(level_up_menu_menu, MENU_VTABLE);
    e.mem.set_u32(level_up_menu_menu + 4, ROOT);
    for index in 0..10 {
        e.mem.set_u32(
            level_up_menu_menu + MENU_TILES + 4 * index,
            0x6000 + 0x10 * index,
        );
    }
    e.mem.set_u32(level_up_menu_menu + SKILLS_LIST, LIST_VTABLE);
    e.mem.set_u32(level_up_menu_menu + PERKS_LIST, LIST_VTABLE);
    let mut slots = vec![0u32; 0x40 / 4];
    for (index, slot) in slots.iter_mut().enumerate() {
        *slot = 0x0000_9000 + 4 * index as u32;
    }
    e.put_vtable(MENU_VTABLE, &slots);
    let mut slots = vec![0u32; 0x24 / 4];
    for (index, slot) in slots.iter_mut().enumerate() {
        *slot = 0x0000_9100 + 4 * index as u32;
    }
    e.put_vtable(LIST_VTABLE, &slots);
    for index in 0..0x10 {
        e.register_double(0x0000_9000 + 4 * index, |_, _| Ret::default());
    }
    for index in 0..9 {
        e.register_double(0x0000_9100 + 4 * index, |_, _| Ret::default());
    }
    level_up_menu_menu
}
fn n054_flow_menu(e: &mut Engine) -> Ptr<HackingMenu> {
    n054_flow_pages(e, &[HACKING_MENU]);
    let this = e.new_object::<HackingMenu>();
    for i in 0..8 {
        e.mem.set_u32(this.addr() + TILES + 4 * i, 0x100 + 4 * i);
    }
    e.set_global(HACKING_MENU, this.addr());
    this
}
fn n054_flow_pages(e: &mut Engine, addresses: &[u32]) {
    for &address in addresses {
        if !e.mem.is_mapped(address) {
            e.map(address & !0xfff, 0x1000);
        }
    }
}
fn n054_menu_answer_st0(e: &mut Engine, address: u32, st0: f64) {
    e.register_double(address, move |_, _| Ret {
        st0,
        ..Ret::default()
    });
}
fn idle_scene(r: &mut Rig) -> Ptr<StartMenu> {
    r.real_flags();
    let menu = r.menu();
    let gate = r.alloc(0x60);
    r.e.mem.set_u8(gate + 0x49, 1);
    r.e.set_global(IDLE_GATE_OBJECT, gate);
    r.e.mem.set_u32(menu.addr() + 0x34, 0x3400);
    menu
}
fn word_list(e: &mut Engine, this: Ptr<HackingMenu>, words: &[&[u8]]) -> Vec<u32> {
    let mut node = this.addr() + WORD_LIST;
    let mut texts = vec![];
    for (i, word) in words.iter().enumerate() {
        let text = e.mem.alloc(16);
        e.mem.set_cstr(text, word);
        texts.push(text);
        e.mem.set_u32(node, text);
        let next = if i + 1 < words.len() {
            e.mem.alloc(8)
        } else {
            0
        };
        e.mem.set_u32(node + 4, next);
        node = next;
    }
    texts
}
fn line_doubles(e: &mut Engine, value: u32) {
    pages(e, &[INTERVAL_SCALE, DEFAULT_INTERVAL]);
    e.mem.set_f64(INTERVAL_SCALE, 1000.0);
    e.mem.set_f32(DEFAULT_INTERVAL, 1000.0);
    let setting = e.mem.alloc(4);
    e.mem.set_u32(setting, value);
    answer(e, SETTING_VALUE, setting);
    e.register_double(ROUND_TO_MULTIPLE, |_, a| Ret {
        st0: f64::from(f32::from_bits(a[0])).round(),
        ..Ret::default()
    });
    e.register_double(MAX_OF_TWO, |_, a| a[0].max(a[1]).into_ret());
    stub(
        e,
        &[
            ANIMATING_TEXT_CONSTRUCTOR_WITH_ARGUMENT,
            ANIMATING_TEXT_CONNECT,
            TILE_SET_STRING,
            TILE_SET_INT,
            TILE_SET_INT_FROM_VALUE,
        ],
    );
    answer(e, TILE_GET_VALUE_Q, 0x71);
    answer(e, TILE_GET_VALUE, 0x72);
    answer(e, WORD_AT_FOUR, 0x4000);
    answer_st0(e, TILE_GET_FLOAT, 40.0);
    answer(e, STRLEN, 2);
    real_ftol(e);
}
fn real_ftol(e: &mut Engine) {
    e.register_double(FTOL, |_, a| {
        let value = f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32));
        (value as i32).into_ret()
    });
}
fn item(e: &mut Engine, tile: u32, data: u32, filtered: u8) -> u32 {
    let item = e.mem.alloc(0xc);
    e.mem.set_u32(item, tile);
    e.mem.set_u32(item + 4, data);
    e.mem.set_u8(item + 8, filtered);
    item
}
fn inner_scene(r: &mut Rig) -> Ptr<StartMenu> {
    r.real_flags();
    let menu = r.menu();
    for index in 0..0x17u32 {
        r.e.mem
            .set_u32(menu.addr() + 0x28 + 4 * index, 0x8000 + 0x28 + 4 * index);
    }
    r.e.set(menu, StartMenu::ENABLED_TRAIT, 0x5a5a);
    r.e.mem.set_f64(WIDTH_LIMIT, 640.0);
    r.e.mem.set_f64(ASPECT_LIMIT, 1.3333);
    r.e.mem.set_f64(Y_OFFSET_SMALL_SCREEN, 25.0);
    r.e.mem.set_f32(FLOAT_255, 255.0);
    r.stub(START_TILE_ADD_USER_TRAIT, 0x6006);
    menu
}
fn list_box(e: &mut Engine) -> Ptr<ListBox> {
    Ptr::new(e.mem.alloc(0x30))
}
fn load_scene(r: &mut Rig) -> u32 {
    let menu = r.menu().addr();
    r.e.mem.set_u32(menu + 0x1b0, 0x5a5a);
    r.stub(OPTIONS_LIST_HAS_SELECTION, 0);
    menu
}
fn n054_flow_answer_st0(e: &mut Engine, address: u32, st0: f64) {
    e.register_double(address, move |_, _| Ret {
        st0,
        ..Ret::default()
    });
}
fn controls_scene(r: &mut Rig, mode: u32) -> (Ptr<StartMenu>, LabelLog) {
    let menu = r.menu();
    r.e.mem.set_u32(menu.addr() + 0x1c8, mode);
    r.e.mem.set_u32(menu.addr() + 0x68, 0x6800);
    r.list_vtable(menu, 0x114, 0);
    r.with(START_OPERATOR_NEW, |e, a| eax(e.mem.alloc(a[0])));
    r.with(START_SETTING_STRING, |_, a| eax(a[0] + 2));
    for index in 0..0x1c {
        r.e.mem.set_u32(OPTION_LABELS + 4 * index, 0x6000 + index);
    }
    r.e.mem.set_u32(CONTROL_MODE_LABELS + 4 * mode, 0x5200);
    let added = Rc::new(RefCell::new(Vec::new()));
    let log = added.clone();
    r.with(LIST_BOX_ADD_ITEM, move |e, a| {
        log.borrow_mut().push((a[1], e.mem.u32(a[1] + 0xc)));
        eax(0x7000 + a[1] % 0x1000)
    });
    (menu, added)
}
fn idle_ready(e: &mut Engine, this: Ptr<HackingMenu>) {
    e.mem.set_u32(this.addr() + 0x24, 1);
    answer(e, IS_TOP_MENU_ID, 1);
    stub(e, &[INTERFACE_SINGLETON, ANIMATING_TEXT_UPDATE]);
    answer(e, GAMEPAD_IN_USE, 0);
    pages(e, &[FLASH_PERIOD]);
    e.set_global(FLASH_PERIOD_INITIALIZED, 1u32);
    e.set_global(NEXT_FLASH_TIME, u32::MAX);
    answer(e, GAME_TIME, 0);
    e.set(this, HackingMenu::pCursorVis, 0x77);
    let manager = e.mem.alloc(0x100);
    e.set_global(INTERFACE_MANAGER, manager);
}
fn n054_menu_menu(e: &mut Engine) -> Ptr<HackingMenu> {
    n054_menu_pages(e, &[HACKING_MENU]);
    let this = e.new_object::<HackingMenu>();
    for i in 0..8 {
        e.mem.set_u32(this.addr() + TILES + 4 * i, 0x100 + 4 * i);
    }
    e.set_global(HACKING_MENU, this.addr());
    this
}
fn n054_flow_real_ftol(e: &mut Engine) {
    e.register_double(FTOL, |_, a| {
        let value = f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32));
        (value as i32).into_ret()
    });
}
fn player(e: &Engine) -> u32 {
    e.mem.u32(LEVEL_UP_PLAYER)
}
fn back_scene(r: &mut Rig, enabled: &[u32], flags: u32, save_selected: bool) -> u32 {
    let menu = r.menu().addr();

    r.flags(flags);
    let enabled: Vec<u32> = enabled.iter().map(|o| menu + o).collect();
    for addr in [
        LIST_BOX_IS_ENABLED,
        INT_LIST_IS_ENABLED,
        SAVE_LOAD_LIST_IS_ENABLED,
    ] {
        let enabled = enabled.clone();
        r.with(addr, move |_, a| eax(u32::from(enabled.contains(&a[0]))));
    }
    r.with(OPTIONS_LIST_HAS_SELECTION, move |_, a| {
        eax(u32::from(
            a[0] == menu + 0x84 || (save_selected && a[0] == menu + 0x174),
        ))
    });
    r.e.mem.set_u32(menu + 0x50, 0x5000);
    menu
}
fn rig(e: &mut Engine, real_back: bool) -> Rig<'_> {
    let mut r = Rig {
        e,
        calls: Calls::default(),
        values: Values::default(),
    };
    for page in DATA_PAGES {
        r.e.map(*page, 0x1000);
    }
    for addr in EXTERNAL {
        if real_back && *addr == CHOOSE_BACK {
            continue;
        }
        r.stub(*addr, 0);
    }
    let values = r.values.clone();
    r.with(START_TILE_GET_VALUE, move |_, a| {
        st0(values.borrow().get(&(a[0], a[1])).copied().unwrap_or(0.0))
    });
    for setter in [TILE_SET_VALUE, START_TILE_SET_INT, TILE_POKE] {
        let values = r.values.clone();
        r.with(setter, move |_, a| {
            let value = if setter == START_TILE_SET_INT {
                a[2] as i32 as f32
            } else {
                f32::from_bits(a[2])
            };
            values.borrow_mut().insert((a[0], a[1]), value);
            eax(0)
        });
    }
    r.with(TILE_TEXT_TO_TRAIT, |_, a| eax(a[0]));
    r.with(INCREMENT, |e, a| {
        let value = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], value.wrapping_add(1));
        eax(a[0])
    });
    r.with(NODE_ITEM, |_, a| eax(a[0]));
    r.with(NODE_NEXT, |e, a| eax(e.mem.u32(a[0] + 4)));
    r.e.mem.set_f32(FLOAT_MINUS_ONE, -1.0);
    r
}
fn st0(value: f32) -> Ret {
    Ret {
        st0: f64::from(value),
        ..Ret::default()
    }
}
fn n054_flow_answer(e: &mut Engine, address: u32, eax: u32) {
    e.register_double(address, move |_, _| Ret {
        eax,
        ..Ret::default()
    });
}
fn options_array(r: &mut Rig, options: &[(u32, u32, u32)]) -> Vec<u32> {
    let mut objects = Vec::new();
    let mut slots = Vec::new();
    for (text, choose, modes) in options {
        let object = r.alloc(0x10);
        r.e.mem.set_u32(object + 4, *text);
        r.e.mem.set_u32(object + 8, *choose);
        r.e.mem.set_u32(object + 0xc, *modes);
        let slot = r.alloc(4);
        r.e.mem.set_u32(slot, object);
        objects.push(object);
        slots.push(slot);
    }
    r.stub(ARRAY_SIZE, options.len() as u32);
    r.with(ARRAY_ELEMENT, move |_, a| eax(slots[a[1] as usize]));
    r.with(LIST_BOX_ADD_ITEM, |_, a| eax(0x7000 + a[1] % 0x1000));
    objects
}
fn perk_effects(e: &mut Engine, entries: &[(i32, u32)]) -> u32 {
    let buffer = e.mem.alloc(0x14 * entries.len() as u32);
    for (index, &(magnitude, value)) in entries.iter().enumerate() {
        let entry = buffer + 0x14 * index as u32;
        e.mem.set_u32(entry, magnitude as u32);
        e.mem.set_u32(entry + 0x10, value);
    }
    let count = entries.len() as u32;
    e.register_double(ARRAY_SIZE_0044DDC0, move |_, _| level_up_menu_eax(count));
    e.register_double(ARRAY_ELEMENT_006B3160, move |_, a| {
        level_up_menu_eax(buffer + 0x14 * a[1])
    });
    buffer
}
fn items(r: &mut Rig, table: &[(u32, u32, u32)]) {
    let table = table.to_vec();
    r.with(LIST_BOX_GET_ITEM, move |_, a| {
        eax(table
            .iter()
            .find(|(list, tile, _)| *list == a[0] && *tile == a[1])
            .map_or(0, |(_, _, item)| *item))
    });
}

fn prepare_has_all_tiles_needs_the_ten(e: &mut Engine, stage: u32) -> Vec<u32> {
    level_up_menu_engine(e);
    let this = level_up_menu_menu(e);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0078_5190, &args![this]);
    e.mem.set_u32(this + MENU_TILES + 4 * 4, 0);
    args![this].to_vec()
}
fn prepare_the_help_table_search_finds_the_menu_class_or_29(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let table = r.alloc(0x100);
    for i in 0..0x29u32 {
        r.e.mem.set_u32(table + 4 * i, (i << 2) | 0xffff_ff03);
    }
    if stage == 0 {
        return args![Ptr::<()>::new(table), 0x3e9u32].to_vec();
    }

    r.e.call(0x007d_09c0, &args![Ptr::<()>::new(table), 0x3e9u32]);
    if stage == 1 {
        return args![Ptr::<()>::new(table), 0x3eeu32].to_vec();
    }

    r.e.call(0x007d_09c0, &args![Ptr::<()>::new(table), 0x3eeu32]);
    if stage == 2 {
        return args![Ptr::<()>::new(table), 0x411u32].to_vec();
    }

    r.e.call(0x007d_09c0, &args![Ptr::<()>::new(table), 0x411u32]);
    args![Ptr::<()>::new(table), 0x500u32].to_vec()
}
fn prepare_word_list_destructor_frees_words_then_the_list(e: &mut Engine) -> Vec<u32> {
    let list = e.mem.alloc(8);
    e.mem.set_u32(list, 0x5000);

    e.register_double(SIMPLE_LIST_REMOVE_HEAD, |e, a| {
        e.mem.set_u32(a[0], 0);
        Ret::default()
    });
    stub(e, &[OPERATOR_DELETE, SIMPLE_LIST_DESTRUCTOR]);

    e.call(0x0076_5810, &args![list]);

    args![list].to_vec()
}
fn prepare_is_perk_selected_and_007878d0_count_selected_tiles(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    e.register_double(ADD_USER_TRAIT, |_, _| perk_list_box_eax(0x88));
    e.register_double(TILE_IS_TRUE, |_, a| {
        perk_list_box_eax(u32::from(a[0] >= 0x6100))
    });
    let this = list_box(e);
    if stage == 0 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x0078_77a0, &args![this, 0u32]);
    if stage == 1 {
        return args![this, 0x6000u32].to_vec();
    }

    e.call(0x0078_77a0, &args![this, 0x6000u32]);
    if stage == 2 {
        return args![this, 0x6100u32].to_vec();
    }

    e.call(0x0078_77a0, &args![this, 0x6100u32]);

    let first = item(e, 0x6100, 0, 0);
    let second = item(e, 0x6000, 0, 0);
    let third = item(e, 0x6200, 0, 0);
    let node2 = e.mem.alloc(8);
    let node3 = e.mem.alloc(8);
    e.mem.set_u32(this.addr() + 4, first);
    e.mem.set_u32(this.addr() + 8, node2);
    e.mem.set_u32(node2, second);
    e.mem.set_u32(node2 + 4, node3);
    e.mem.set_u32(node3, third);
    e.call(0x0078_78d0, &args![this]);

    engine(e);
    e.register_double(ADD_USER_TRAIT, |_, _| perk_list_box_eax(0));

    let this = list_box(e);
    args![this, 0x6100u32].to_vec()
}
fn prepare_create_inner_sets_the_flags_and_initialises_the_six_lists(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = inner_scene(&mut r);
    let _frame = next_frame(r.e, 0x2e0);
    args![menu, 1u32, 0u32].to_vec()
}
fn prepare_create_inner_main_menu_look_sets_vats_off_and_the_alpha(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = inner_scene(&mut r);
    r.e.set_global(LOADING_BYTE, 1u8);
    args![menu, 0u32, 1u32].to_vec()
}
fn prepare_create_inner_main_menu_look_hides_the_alpha_over_the_top_menu(
    e: &mut Engine,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = inner_scene(&mut r);
    r.stub(START_IS_TOP_MENU_ID, 1);
    args![menu, 0u32, 0u32].to_vec()
}
fn prepare_create_inner_in_game_look_fades_and_hides_the_menus_underneath(
    e: &mut Engine,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = inner_scene(&mut r);
    r.e.mem.set_f32(FLOAT_MODEL_SCALE, 1.5);
    r.stub(TILE_MODEL, 0x9900);

    r.with(GET_ENTER_STACK, |_, a| {
        eax(if a[1] == 0 { 0x3f0 } else { 0x3f5 })
    });
    r.stub(START_TILE_GET_MENU_BY_CLASS, 0x7a00);
    r.stub(START_TILE_GET_MENU, 0x7b00);
    r.stub(MENU_FADE_STATE, 1);
    r.stub(IS_IN_RENDERED_MENU, 1);
    r.stub(START_MENU_CLASS_GETTER, 0x3f5);
    r.e.set_global(MAIN_OBJECT, 0x4d41u32);
    let added = Rc::new(RefCell::new(Vec::new()));
    let log = added.clone();
    r.with(POINTER_LIST_ADD, move |e, a| {
        log.borrow_mut().push((a[0], e.mem.u32(a[1])));
        eax(0)
    });
    args![menu, 1u32, 0u32].to_vec()
}
fn prepare_create_inner_logs_a_missing_background_model(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = inner_scene(&mut r);
    args![menu, 1u32, 0u32].to_vec()
}
fn prepare_create_inner_adds_the_options_its_modes_allow(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = inner_scene(&mut r);
    r.stub(SAVE_MANAGER_CAN_SAVE, 1);
    let _objects = options_array(
        &mut r,
        &[
            (0xaa01, CHOOSE_007D0440, 2),
            (0xaa02, 0x1234, 4),
            (0xaa03, CHOOSE_007D0550, 1),
            (0xaa04, CHOOSE_007D0680, 3),
        ],
    );
    args![menu, 1u32, 1u32].to_vec()
}
fn prepare_create_inner_main_menu_modes_use_bit_one(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = inner_scene(&mut r);
    r.stub(SAVE_MANAGER_CAN_SAVE, 1);
    let _objects = options_array(
        &mut r,
        &[
            (0xbb01, 0x1111, 1),
            (0xbb02, 0x2222, 2),
            (0xbb03, CHOOSE_007D0550, 4),
        ],
    );
    args![menu, 0u32, 0u32].to_vec()
}
fn prepare_create_inner_greys_options_that_cannot_run(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = inner_scene(&mut r);

    r.stub(SAVE_MANAGER_CAN_SAVE, 0);
    r.stub(FIND_FIRST_FILE, 0xffff_ffff);
    r.stub(START_TILE_GET_MENU_BY_CLASS, 0x7a00);
    let _ = options_array(
        &mut r,
        &[
            (0xcc01, CHOOSE_007D06C0, 1),
            (0xcc02, CHOOSE_007D0440, 1),
            (0xcc03, CHOOSE_007D0680, 1),
            (0xcc04, CHOOSE_HELP, 1),
            (0xcc05, 0x3333, 1),
        ],
    );
    args![menu, 0u32, 0u32].to_vec()
}
fn prepare_create_inner_builds_the_save_path_without_a_save_manager(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = inner_scene(&mut r);
    r.stub(BASE_PATH_GETTER, 0x1202fa0);
    r.stub(START_SETTING_STRING, 0xf01d);
    r.with(START_IDENTITY, |_, a| eax(a[0] + 1));
    r.with(FIND_FIRST_FILE, |_, _| eax(7));
    args![menu, 0u32, 0u32].to_vec()
}
fn prepare_create_inner_asks_the_save_manager_for_the_path_when_there_is_one(
    e: &mut Engine,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = inner_scene(&mut r);
    r.e.set_global(CALLBACK_OWNER, 0x6100u32);
    args![menu, 0u32, 0u32].to_vec()
}
fn prepare_create_inner_labels_and_counts(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = inner_scene(&mut r);
    r.stub(LIST_BOX_COUNT, 4);
    r.with(START_SETTING_STRING, |_, a| eax(a[0] + 1));
    args![menu, 0u32, 0u32].to_vec()
}
fn prepare_create_inner_adapts_to_the_screen(e: &mut Engine, stage: u32) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = inner_scene(&mut r);
    let menu_tile = 0x8000 + 4;
    r.e.mem.set_u32(menu.addr() + 4, menu_tile);

    r.stub_float(SCREEN_WIDTH, 600.0);
    r.stub_float(SCREEN_ASPECT_RATIO, 1.7);
    r.set_tile(0x8000 + 0x34, START_TRAIT_Y, 10.0);
    if stage == 0 {
        return args![menu, 0u32, 0u32].to_vec();
    }

    r.e.call(0x007c_baf0, &args![menu, 0u32, 0u32]);

    let mut r = rig(e, false);
    let menu = inner_scene(&mut r);
    r.e.mem.set_u32(menu.addr() + 4, menu_tile);
    r.stub_float(SCREEN_WIDTH, 1920.0);
    r.stub_float(SCREEN_ASPECT_RATIO, 1.0);
    r.set_tile(0x8000 + 0x34, START_TRAIT_Y, 10.0);
    args![menu, 0u32, 0u32].to_vec()
}
fn prepare_create_inner_plays_the_credits_music_when_the_setting_is_nonzero(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = inner_scene(&mut r);
    r.e.set_global(CREDITS_SETTING, 0x9a00u32);
    r.stub_float(SETTING_FLOAT, 1.0);
    if stage == 0 {
        return args![menu, 0u32, 0u32].to_vec();
    }

    r.e.call(0x007c_baf0, &args![menu, 0u32, 0u32]);
    let _flags = r.e.get(menu, StartMenu::uiFlags);

    let _copy = &r.calls_to(STRING_COPY_NARROW)[0];

    let _ = &r.calls_to(MEDIA_PLAY)[0];

    let mut r = rig(e, false);
    let menu = inner_scene(&mut r);
    r.e.set_global(CREDITS_SETTING, 0x9a00u32);
    r.stub_float(SETTING_FLOAT, 0.0);
    args![menu, 0u32, 0u32].to_vec()
}
fn prepare_create_inner_closes_with_the_pause_mode_the_dialog_pause_and_the_hooks(
    e: &mut Engine,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = inner_scene(&mut r);
    r.stub(XUI_IS_UP, 1);
    r.stub(IN_DIALOG, 1);
    r.stub(NETWORK_UTILITY_INSTANCE, 0xee00);
    let sign_in = r.alloc(0x300);
    r.e.set_global(SIGN_IN_OBJECT, sign_in);
    r.e.mem.set_u32(sign_in + 0x244, 0xff);
    args![menu, 0u32, 0u32].to_vec()
}
fn prepare_create_inner_uses_the_pause_menu_mode_without_the_xui(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = inner_scene(&mut r);
    args![menu, 0u32, 0u32].to_vec()
}
fn prepare_tile_check_reports_the_missing_index(e: &mut Engine, stage: u32) -> Vec<u32> {
    let this = menu(e);
    let index = e.mem.alloc(4);
    if stage == 0 {
        return args![this, index].to_vec();
    }

    e.call(0x0076_6a50, &args![this, index]);

    e.mem.set_u32(this.addr() + TILES + 4 * 5, 0);
    args![this, index].to_vec()
}
fn prepare_is_enabled_asks_the_container_once_the_static_is_set(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    e.register_double(ADD_USER_TRAIT, |_, _| perk_list_box_eax(0x44));
    e.register_double(TILE_IS_TRUE, |_, a| {
        perk_list_box_eax(u32::from(a[1] == 0x44))
    });
    let this = list_box(e);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0078_7b70, &args![this]);
    e.set(this, ListBox::pContainerRect, Ptr::new(0x3000));
    args![this].to_vec()
}
fn prepare_perk_update_cuts_entries_at_the_limits(e: &mut Engine, stage: u32) -> Vec<u32> {
    level_up_menu_engine(e);
    let buffer = perk_effects(e, &[(30, 0x26), (5, 0x27)]);

    e.register_double(TILE_GET_FLOAT, |_, a| {
        level_up_menu_st0(match a[1] {
            0x104 => 50.0,
            0x106 => 10.0,
            0x107 => 5.0,
            0x3df8 => 80.0,
            0x3dec => 0.0,
            _ => 0.0,
        })
    });
    if stage == 0 {
        return args![0x7400u32, 0x26u32].to_vec();
    }

    e.call(0x0078_6240, &args![0x7400u32, 0x26u32]);

    e.mem.set_u32(buffer, (-10i32) as u32);
    e.register_double(TILE_GET_FLOAT, |_, a| {
        level_up_menu_st0(match a[1] {
            0x104 => 50.0,
            0x106 => 10.0,
            0x107 => 5.0,
            0x3e04 => 3.0,
            0x3df8 => 100.0,
            0x3dec => 70.0,
            _ => 0.0,
        })
    });
    args![0x7400u32, 0x26u32].to_vec()
}
fn prepare_hexadecimal_address(e: &mut Engine) -> Vec<u32> {
    pages(e, &[HEX_PREFIX]);
    e.mem.write(HEX_PREFIX, b"0x");
    copy_memory(e);
    let buffer = e.mem.alloc(8);
    args![0u32, 0xf4a9u32, buffer].to_vec()
}
fn prepare_prepare_closes_without_the_word_file(e: &mut Engine) -> Vec<u32> {
    let this = menu(e);
    e.set(this, HackingMenu::iWordLength, 5);
    stub(
        e,
        &[
            STRING_CONSTRUCTOR,
            STRING_DESTRUCTOR,
            WORD_LIST_CONSTRUCTOR,
            SIMPLE_LIST_DESTRUCTOR,
            GAME_TIME,
            STRING_SET,
            PRINT_MESSAGE,
            PLAY_SHUTDOWN_SOUND,
            TILE_SET_FLOAT,
            TILE_SET_INT,
            MENU_START_FADE_OUT,
        ],
    );
    answer(e, WORD_AT_ZERO, 0x5000);
    answer(e, FILE_FINDER_GET_FILE, 0);
    answer(e, WORD_AT_FOUR, 0);
    answer(e, MANAGER_TERMINAL_REFERENCE, 0);
    pages(e, &[CLOSE_FADE, RETRY_TIME]);
    args![this, 8u32].to_vec()
}
fn prepare_n054_menu_prepare_closes_without_the_word_file(e: &mut Engine) -> Vec<u32> {
    let this = n054_menu_menu(e);
    e.set(this, HackingMenu::iWordLength, 5);
    n054_menu_stub(
        e,
        &[
            STRING_CONSTRUCTOR,
            STRING_DESTRUCTOR,
            WORD_LIST_CONSTRUCTOR,
            SIMPLE_LIST_DESTRUCTOR,
            GAME_TIME,
            STRING_SET,
            PRINT_MESSAGE,
            PLAY_SHUTDOWN_SOUND,
            TILE_SET_FLOAT,
            TILE_SET_INT,
            MENU_START_FADE_OUT,
        ],
    );
    n054_menu_answer(e, WORD_AT_ZERO, 0x5000);
    n054_menu_answer(e, FILE_FINDER_GET_FILE, 0);
    n054_menu_answer(e, WORD_AT_FOUR, 0);
    n054_menu_answer(e, MANAGER_TERMINAL_REFERENCE, 0);
    n054_menu_pages(e, &[CLOSE_FADE, RETRY_TIME]);
    args![this, 8u32].to_vec()
}
fn prepare_grid_construct_copy_and_destroy(e: &mut Engine, stage: u32) -> Vec<u32> {
    grid_doubles(e);
    let grid = e.mem.alloc(8);
    if stage == 0 {
        return args![grid, 2u32].to_vec();
    }

    e.call(0x0076_8810, &args![grid, 2u32]);

    let rows = e.mem.u32(grid);

    let data = e.mem.u32(rows + 8);
    e.mem.write(data, &[5, 6]);
    let copy = e.mem.alloc(8);
    e.mem.set_u32(copy, 0x1234);
    e.call(0x0076_b090, &args![copy, grid]);
    let _ = e.mem.u32(copy);

    args![copy, grid].to_vec()
}
fn prepare_permuted_grid_takes_the_ordered_cells(e: &mut Engine, stage: u32) -> Vec<u32> {
    grid_doubles(e);
    let grid = e.mem.alloc(8);
    if stage == 0 {
        return args![grid, 3u32].to_vec();
    }

    e.call(0x0076_8810, &args![grid, 3u32]);
    let rows = e.mem.u32(grid);
    for (i, bytes) in [[0u8, 1, 2], [3, 4, 5], [6, 7, 8]].iter().enumerate() {
        let data = e.mem.u32(rows + 8 * i as u32);
        e.mem.write(data, bytes);
    }
    let order_bytes = e.mem.alloc(2);
    e.mem.write(order_bytes, &[2, 0]);
    let result = e.mem.alloc(8);
    args![grid, result, order_bytes, 2u32].to_vec()
}
fn prepare_grid_measure_counts_the_rounds(e: &mut Engine, stage: u32) -> Vec<u32> {
    grid_doubles(e);
    e.register_double(MAX_OF_TWO, |_, a| a[0].max(a[1]).into_ret());
    e.register_double(MIN_OF_TWO, |_, a| a[0].min(a[1]).into_ret());
    let grid = e.mem.alloc(8);
    if stage == 0 {
        return args![grid, 3u32].to_vec();
    }

    e.call(0x0076_8810, &args![grid, 3u32]);
    let rows = e.mem.u32(grid);
    for (i, bytes) in [[0xffu8, 1, 1], [1, 0xff, 1], [1, 1, 0xff]]
        .iter()
        .enumerate()
    {
        let data = e.mem.u32(rows + 8 * i as u32);
        e.mem.write(data, bytes);
    }
    if stage == 1 {
        return args![0u32, grid].to_vec();
    }

    e.call(0x0076_9520, &args![0u32, grid]);
    let empty = e.mem.alloc(8);
    args![0u32, empty].to_vec()
}
fn prepare_text_alpha_follows_the_perk_conditions(e: &mut Engine, stage: u32) -> Vec<u32> {
    level_up_menu_engine(e);
    e.register_double(CONDITION_IS_TRUE, |_, _| level_up_menu_eax(1));
    e.register_double(PERK_LEVEL_006AABF0, |_, _| level_up_menu_eax(4));
    e.register_double(PLAYER_LEVEL, |_, _| level_up_menu_eax(4));
    if stage == 0 {
        return args![0x7400u32, 0x7a00u32].to_vec();
    }

    e.call(0x0078_64e0, &args![0x7400u32, 0x7a00u32]);

    e.register_double(PERK_LEVEL_006AABF0, |_, _| level_up_menu_eax(5));
    args![0x7400u32, 0x7a00u32].to_vec()
}
fn prepare_num_unfiltered_subtracts_the_filtered_count(e: &mut Engine, value: f64) -> Vec<u32> {
    engine(e);
    e.register_double(ADD_USER_TRAIT, |_, _| perk_list_box_eax(0x99));
    e.register_double(LIST_BOX_COUNT_00726C40, |_, _| perk_list_box_eax(7));
    e.register_double(TILE_GET_FLOAT, move |_, _| perk_list_box_st0(value));
    let this = list_box(e);
    e.set(this, ListBox::pContainerRect, Ptr::new(0x3000));
    args![this].to_vec()
}
fn prepare_row_positions_and_largest_count(e: &mut Engine) -> Vec<u32> {
    let row = row(e, &[3, 1, 3, 0x40, 3, 1]);
    let out = e.mem.alloc(8);
    e.call(0x0076_ae30, &args![row, 3i32, out]);
    args![row].to_vec()
}
fn prepare_highlight_target_steps_over_disabled_items(e: &mut Engine, stage: u32) -> Vec<u32> {
    level_up_menu_engine(e);
    let list = highlight_list(e, 4);

    e.register_double(TILE_IS_TRUE, |_, _| level_up_menu_eax(1));
    e.set(list, ListBox::pHighlightedItem, Ptr::new(0x7001));
    if stage == 0 {
        return args![list, 2u32].to_vec();
    }

    e.call(0x0078_7260, &args![list, 2u32]);
    if stage == 1 {
        return args![list, 1u32].to_vec();
    }

    e.call(0x0078_7260, &args![list, 1u32]);
    if stage == 2 {
        return args![list, 3u32].to_vec();
    }

    e.call(0x0078_7260, &args![list, 3u32]);

    e.set(list, ListBox::pHighlightedItem, Ptr::NULL);
    if stage == 3 {
        return args![list, 2u32].to_vec();
    }

    e.call(0x0078_7260, &args![list, 2u32]);

    e.register_double(TILE_IS_TRUE, |_, a| {
        level_up_menu_eax(u32::from(a[0] != 0x7003 || a[1] != 0x66))
    });
    e.register_double(ADD_USER_TRAIT, |_, _| level_up_menu_eax(0x66));
    e.set(list, ListBox::pHighlightedItem, Ptr::new(0x7002));
    args![list, 2u32].to_vec()
}
fn prepare_highlight_target_scrolls_a_page(e: &mut Engine, stage: u32) -> Vec<u32> {
    level_up_menu_engine(e);
    let list = highlight_list(e, 10);
    e.register_double(TILE_IS_TRUE, |_, _| level_up_menu_eax(1));
    e.register_double(TILE_GET_FLOAT, |_, a| {
        level_up_menu_st0(match a[1] {
            0xfb0 => 300.0,
            0xf90c => 100.0,
            _ => f64::from(a[0] - 0x7000),
        })
    });
    e.register_double(POINT_PERCENT_004BD510, |_, a| {
        level_up_menu_st0(f64::from(f32::from_bits(a[0])))
    });
    e.set(list, ListBox::pHighlightedItem, Ptr::new(0x7005));
    if stage == 0 {
        return args![list, 16u32].to_vec();
    }

    e.call(0x0078_7260, &args![list, 16u32]);
    args![list, 15u32].to_vec()
}
fn prepare_password_file_without_words_stops_after_the_header(e: &mut Engine) -> Vec<u32> {
    let this = menu(e);
    pages(e, &[INTERVAL_SCALE, DEFAULT_INTERVAL]);
    e.mem.set_f32(DEFAULT_INTERVAL, 100.0);
    e.set(this, HackingMenu::iNumGuesses, 4);
    e.set(this, HackingMenu::iTotGuesses, 1);
    e.set(this, HackingMenu::iYInterval, 30);
    e.register_double(OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    let zero = e.mem.alloc(4);
    answer(e, SETTING_VALUE, zero);
    e.register_double(MAX_OF_TWO, |_, a| a[0].max(a[1]).into_ret());
    answer(e, MENU_RENDER_TEMPLATE, 0);
    stub(
        e,
        &[
            MEMSET,
            STRING_CONSTRUCTOR,
            STRING_DESTRUCTOR,
            SETTING_STRING,
            SETTING_STRING_004C69F0,
            STRING_SPRINTF,
            WORD_AT_ZERO,
            ANIMATING_TEXT_CONSTRUCTOR_WITH_ARGUMENT,
            ANIMATING_TEXT_CONSTRUCTOR,
            TILE_SET_FLOAT,
            TILE_GET_VALUE,
            ANIMATING_TEXT_CONNECT,
            STRLEN,
            POINTER_LIST_COUNT,
            TILE_SET_INT_FROM_VALUE,
            POINTER_LIST_ADD_TAIL,
            TILE_VALUE_00700300,
            TILE_SET_TEXT,
            STRING_LENGTH,
        ],
    );
    answer_st0(e, TILE_GET_FLOAT, 40.0);
    args![this].to_vec()
}
fn prepare_n054_menu_password_file_without_words_stops_after_the_header(
    e: &mut Engine,
) -> Vec<u32> {
    let this = n054_menu_menu(e);
    n054_menu_pages(e, &[INTERVAL_SCALE, DEFAULT_INTERVAL]);
    e.mem.set_f32(DEFAULT_INTERVAL, 100.0);
    e.set(this, HackingMenu::iNumGuesses, 4);
    e.set(this, HackingMenu::iTotGuesses, 1);
    e.set(this, HackingMenu::iYInterval, 30);
    e.register_double(OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    let zero = e.mem.alloc(4);
    n054_menu_answer(e, SETTING_VALUE, zero);
    e.register_double(MAX_OF_TWO, |_, a| a[0].max(a[1]).into_ret());
    n054_menu_answer(e, MENU_RENDER_TEMPLATE, 0);
    n054_menu_stub(
        e,
        &[
            MEMSET,
            STRING_CONSTRUCTOR,
            STRING_DESTRUCTOR,
            SETTING_STRING,
            SETTING_STRING_004C69F0,
            STRING_SPRINTF,
            WORD_AT_ZERO,
            ANIMATING_TEXT_CONSTRUCTOR_WITH_ARGUMENT,
            ANIMATING_TEXT_CONSTRUCTOR,
            TILE_SET_FLOAT,
            TILE_GET_VALUE,
            ANIMATING_TEXT_CONNECT,
            STRLEN,
            POINTER_LIST_COUNT,
            TILE_SET_INT_FROM_VALUE,
            POINTER_LIST_ADD_TAIL,
            TILE_VALUE_00700300,
            TILE_SET_TEXT,
            STRING_LENGTH,
        ],
    );
    n054_menu_answer_st0(e, TILE_GET_FLOAT, 40.0);
    args![this].to_vec()
}
fn prepare_hide_models_sets_the_byte_on_both_models_and_calls_the_manager(
    e: &mut Engine,
) -> Vec<u32> {
    let mut r = rig(e, false);
    r.stub(INTERFACE_MANAGER_GETTER, 0x100);
    r.stub(MENUS_ROOT_GETTER, 0x200);
    r.stub(START_TILE_PARENT, 0x300);
    r.with(TILE_MODEL, |_, a| eax(a[0] + 1));
    r.e.set_global(MAIN_OBJECT, 0x5000u32);
    args![].to_vec()
}
fn prepare_find_tile_matches_line_and_column(e: &mut Engine, stage: u32) -> Vec<u32> {
    let this = menu(e);
    for i in 0..IO_LINE_COUNT {
        let line = e.mem.alloc(0x34);
        e.mem.set_u32(line + 0x2c, 0x1000 + i);
        e.mem.set_u32(this.addr() + IO_LINES + 4 * i, line);
    }
    answer(e, TILE_IS_TRUE, 1);
    e.register_double(TILE_GET_FLOAT, |_, a| Ret {
        st0: if a[1] == 0xfac {
            f64::from(a[0] & 0xf)
        } else {
            f64::from((a[0] >> 4) & 1)
        },
        ..Ret::default()
    });
    if stage == 0 {
        return args![this, 3u32, 1u32].to_vec();
    }

    e.call(0x0076_7bb0, &args![this, 3u32, 1u32]);
    args![this, 0x20u32, 0u32].to_vec()
}
fn prepare_get_at_by_position_walks_the_nodes(e: &mut Engine, stage: u32) -> Vec<u32> {
    let mut r = rig(e, false);
    let items: Vec<u32> = (0..3).map(|i| r.item(0xb0 + i, 0)).collect();
    let list = r.list_box(&items);
    r.stub(LIST_IS_EMPTY, 0);
    if stage == 0 {
        return args![list, 2u32, 1u32].to_vec();
    }

    r.e.call(0x007a_6fa0, &args![list, 2u32, 1u32]);
    if stage == 1 {
        return args![list, 0u32, 1u32].to_vec();
    }

    r.e.call(0x007a_6fa0, &args![list, 0u32, 1u32]);
    args![list, 3u32, 1u32].to_vec()
}
fn prepare_get_at_by_list_index_compares_the_tiles_trait(e: &mut Engine, stage: u32) -> Vec<u32> {
    let mut r = rig(e, false);
    let a = r.item(0xc1, 0);
    let b = r.item(0xc2, 0);
    let list = r.list_box(&[a, b]);
    r.stub(LIST_IS_EMPTY, 0);
    r.set_tile(0xc1, TRAIT_LIST_INDEX, 5.0);
    r.set_tile(0xc2, TRAIT_LIST_INDEX, 9.0);
    if stage == 0 {
        return args![list, 9u32, 0u32].to_vec();
    }

    r.e.call(0x007a_6fa0, &args![list, 9u32, 0u32]);
    if stage == 1 {
        return args![list, 5u32, 0u32].to_vec();
    }

    r.e.call(0x007a_6fa0, &args![list, 5u32, 0u32]);
    if stage == 2 {
        return args![list, 6u32, 0u32].to_vec();
    }

    r.e.call(0x007a_6fa0, &args![list, 6u32, 0u32]);

    r.stub(LIST_IS_EMPTY, 1);
    args![list, 5u32, 0u32].to_vec()
}
fn prepare_synchronize_numbers_the_unfiltered_items(e: &mut Engine) -> Vec<u32> {
    engine(e);
    perk_list_box_stub(e, &[TILE_SET_INT, INIT_TILE_POSITION]);
    let this = list_box(e);
    let first = item(e, 0x6100, 0, 0);
    let second = item(e, 0x6200, 0, 1);
    let third = item(e, 0x6300, 0, 0);
    let node2 = e.mem.alloc(8);
    let node3 = e.mem.alloc(8);
    e.mem.set_u32(this.addr() + 4, first);
    e.mem.set_u32(this.addr() + 8, node2);
    e.mem.set_u32(node2, second);
    e.mem.set_u32(node2 + 4, node3);
    e.mem.set_u32(node3, third);
    e.set(this, ListBox::usNextIndex, 9);
    e.set(this, ListBox::fTotalListHeight, 3.0);
    args![this].to_vec()
}
fn prepare_change_perk_selection_changes_the_selection_by_mode(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    select_engine(e);
    let this = list_box(e);
    if stage == 0 {
        return args![this, 0x6000u32, 2u32].to_vec();
    }

    e.call(0x0078_7c40, &args![this, 0x6000u32, 2u32]);
    e.set(this, ListBox::pContainerRect, Ptr::new(0x3000));
    if stage == 1 {
        return args![this, 0u32, 2u32].to_vec();
    }

    e.call(0x0078_7c40, &args![this, 0u32, 2u32]);
    if stage == 2 {
        return args![this, 0x6000u32, 0u32].to_vec();
    }

    e.call(0x0078_7c40, &args![this, 0x6000u32, 0u32]);
    if stage == 3 {
        return args![this, 0x6000u32, 1u32].to_vec();
    }

    e.call(0x0078_7c40, &args![this, 0x6000u32, 1u32]);
    if stage == 4 {
        return args![this, 0x6000u32, 3u32].to_vec();
    }

    e.call(0x0078_7c40, &args![this, 0x6000u32, 3u32]);
    e.set_global(0x011d_af00, 1u32);
    if stage == 5 {
        return args![this, 0x6000u32, 0u32].to_vec();
    }

    e.call(0x0078_7c40, &args![this, 0x6000u32, 0u32]);
    if stage == 6 {
        return args![this, 0x6000u32, 1u32].to_vec();
    }

    e.call(0x0078_7c40, &args![this, 0x6000u32, 1u32]);
    if stage == 7 {
        return args![this, 0x6000u32, 2u32].to_vec();
    }

    e.call(0x0078_7c40, &args![this, 0x6000u32, 2u32]);

    e.register_double(LIST_BOX_BELONGS_TO, |_, _| perk_list_box_eax(0));
    args![this, 0x6000u32, 2u32].to_vec()
}
fn prepare_do_gamepad_clicks_arrows_perks_and_back(e: &mut Engine, stage: u32) -> Vec<u32> {
    level_up_menu_engine(e);
    let this = level_up_menu_menu(e);
    e.register_double(0x0000_9104, |_, _| level_up_menu_eax(0x7a00));
    e.register_double(TILE_GET_CHILD_BY_ID, |_, a| level_up_menu_eax(a[0] + a[1]));
    e.register_double(TILE_IS_TRUE, |_, _| level_up_menu_eax(1));
    if stage == 0 {
        return args![this, 3u32, 1.0f32.to_bits()].to_vec();
    }

    e.call(0x0078_5ed0, &args![this, 3u32, 1.0f32.to_bits()]);

    if stage == 1 {
        return args![this, 4u32, 1.0f32.to_bits()].to_vec();
    }

    e.call(0x0078_5ed0, &args![this, 4u32, 1.0f32.to_bits()]);

    e.register_double(0x0000_9038, |_, _| level_up_menu_eax(1));
    if stage == 2 {
        return args![this, 9u32, 1.0f32.to_bits()].to_vec();
    }

    e.call(0x0078_5ed0, &args![this, 9u32, 1.0f32.to_bits()]);

    e.mem.set_u32(this + CURRENT_PAGE, 1);
    if stage == 3 {
        return args![this, 9u32, 1.0f32.to_bits()].to_vec();
    }

    e.call(0x0078_5ed0, &args![this, 9u32, 1.0f32.to_bits()]);

    if stage == 4 {
        return args![this, 10u32, 1.0f32.to_bits()].to_vec();
    }

    e.call(0x0078_5ed0, &args![this, 10u32, 1.0f32.to_bits()]);

    if stage == 5 {
        return args![this, 3u32, 1.0f32.to_bits()].to_vec();
    }

    e.call(0x0078_5ed0, &args![this, 3u32, 1.0f32.to_bits()]);
    args![this, 5u32, 1.0f32.to_bits()].to_vec()
}
fn prepare_create_builds_the_menu_with_its_perks(e: &mut Engine, stage: u32) -> Vec<u32> {
    level_up_menu_engine(e);
    let this = level_up_menu_menu(e);
    e.mem.set_u32(this + 0xc4, 0);

    let old = level_up_menu_menu(e);
    e.register_double(TILE_GET_MENU_BY_CLASS, move |_, _| level_up_menu_eax(old));
    e.register_double(FOCUS_OWNER_004B7210, |_, _| level_up_menu_eax(0x7000));
    e.register_double(INTERFACE_TILE_00586150, |_, _| level_up_menu_eax(0x7100));
    e.register_double(TILE_READ_FILE, |_, _| level_up_menu_eax(0x7200));
    e.register_double(TILE_GET_MENU, move |_, _| level_up_menu_eax(this));
    e.register_double(0x0000_9034, |_, _| level_up_menu_eax(0x403));
    e.register_double(TILE_GET_FLOAT, |_, a| {
        level_up_menu_st0(if a[1] == 0xfa7 { 102.0 } else { 0.0 })
    });
    e.register_double(TILE_GET_MAXIMUM_DEPTH, |_, _| level_up_menu_st0(3.0));
    e.register_double(PLAYER_LEVEL, |_, _| level_up_menu_eax(0xffff_0004));
    e.register_double(SETTING_STRING, |_, a| level_up_menu_eax(a[0] & 0xffff));
    e.register_double(ACTOR_VALUE_OWNER_00648BC0, |_, _| level_up_menu_eax(12));
    e.register_double(HANDLE_ENTRY_POINT, |e, a| {
        let value = e.mem.f32(a[2]);
        e.mem.set_u32(a[2], (value * 1.5).to_bits());
        Ret::default()
    });
    let every = e.mem.alloc(4);
    e.mem.set_u32(every, 2);
    e.register_double(SETTING_INT, move |_, _| level_up_menu_eax(every));

    let first = e.mem.alloc(8);
    let second = e.mem.alloc(8);
    e.mem.set_u32(first, 0x7a00);
    e.mem.set_u32(first + 4, second);
    e.mem.set_u32(second, 0x7b00);
    e.register_double(PERK_LIST_FIRST_00460FB0, move |_, _| {
        level_up_menu_eax(first)
    });
    e.register_double(PERK_LEVEL_006AABF0, |_, a| {
        level_up_menu_eax(if a[0] == 0x7a00 { 2 } else { 0 })
    });
    e.register_double(PERK_NUM_RANKS_005D4EE0, |_, _| level_up_menu_eax(3));
    e.register_double(PERK_FLAG_007A9280, |_, _| level_up_menu_eax(0));
    e.register_double(PERK_IS_ATTAINABLE, |_, _| level_up_menu_eax(1));
    e.register_double(PERK_FLAG_005EB5E0, |_, _| level_up_menu_eax(1));
    let flag = e.mem.alloc(4);
    e.register_double(BYTE_FLAG_00408D60, move |_, _| level_up_menu_eax(flag));
    e.register_double(LIST_APPEND_00905820, |e, a| {
        let perk = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], perk);
        Ret::default()
    });
    e.register_double(LIST_COUNT_005AE380, |_, _| level_up_menu_eax(0));
    e.register_double(ACTOR_VALUE_SECTION_COUNT, |_, _| level_up_menu_eax(0));
    if stage == 0 {
        return args![].to_vec();
    }

    let _answer = e.call(0x0078_4c80, &args![]).u32();

    e.mem.set_u32(this + MENU_TILES + 4 * 9, 0);
    if stage == 1 {
        return args![].to_vec();
    }

    e.call(0x0078_4c80, &args![]);

    e.register_double(0x0000_9034, |_, _| level_up_menu_eax(0x3ea));
    args![].to_vec()
}
fn prepare_scroll_log_moves_old_lines_and_adds_new_ones(e: &mut Engine) -> Vec<u32> {
    let this = menu(e);
    let node = e.mem.alloc(0xc);
    e.mem.set_u32(node + 8, 0x7100);
    answer(e, WORD_AT_ZERO, node);
    e.register_double(POINTER_LIST_NEXT, |e, a| {
        let node = e.mem.u32(a[1]);
        e.mem.set_u32(a[1], 0);
        (node + 8).into_ret()
    });
    answer_st0(e, TILE_GET_FLOAT, 1.0);
    answer(e, MENU_RENDER_TEMPLATE, 0x9000);
    stub(
        e,
        &[
            TILE_SET_FLOAT,
            TILE_SET_INT_FROM_VALUE,
            TILE_SET_STRING,
            POINTER_LIST_ADD_TAIL,
        ],
    );
    let lines = e.mem.alloc(8);
    e.mem.set_u32(lines, 0x51);
    e.mem.set_u32(lines + 4, 0x52);
    args![this, 2u32, lines].to_vec()
}
fn prepare_char_hit_from_the_gamepad_cursor(e: &mut Engine, stage: u32) -> Vec<u32> {
    let this = menu(e);
    pages(e, &[ONE_DOUBLE]);
    e.mem.set_f64(ONE_DOUBLE, 1.0);
    let manager = e.mem.alloc(0x100);
    e.set_global(INTERFACE_MANAGER, manager);
    e.mem.set_u32(manager + 0xcc, 0x700);
    stub(e, &[INTERFACE_SINGLETON]);
    answer(e, GAMEPAD_IN_USE, 1);
    answer_st0(e, TILE_SCREEN_X, 100.0);
    answer_st0(e, TILE_GET_FLOAT, 204.0);
    real_ftol(e);
    e.set(this, HackingMenu::iCursorX, 100 + 3 * 17 + 5);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0076_9700, &args![this]);
    e.set(this, HackingMenu::iCursorX, 99);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x0076_9700, &args![this]);

    e.set(this, HackingMenu::iCursorX, 304);
    if stage == 2 {
        return args![this].to_vec();
    }

    e.call(0x0076_9700, &args![this]);

    answer(e, GAMEPAD_IN_USE, 0);
    answer(e, CURSOR_HAS_FLOAT_POSITION, 0);
    answer(e, CURSOR_INT_POSITION, 135);
    args![this].to_vec()
}
fn prepare_range_slider_between_two_settings_and_a_float_sink(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let _ = r.float_settings(&[
        (SETTING_MINIMUM_011DAB98, 0.0),
        (SETTING_MAXIMUM_011DAB60, 2.0),
    ]);
    let option = r.option(1, 0, 5);
    let _ = r.running_menu();
    if stage == 0 {
        return args![Ptr::<()>::new(option)].to_vec();
    }

    r.e.call(0x007d_19c0, &args![Ptr::<()>::new(option)]);

    let mut r = rig(e, false);
    r.slider_math();
    let _ = r.float_settings(&[
        (SETTING_MINIMUM_011DAB98, 0.0),
        (SETTING_MAXIMUM_011DAB60, 2.0),
    ]);
    r.stub_float(FLOAT_AT_OBJECT, 0.5);
    let option = r.option(0, 0, 5);
    args![Ptr::<()>::new(option)].to_vec()
}
fn prepare_remove_all_deletes_every_item_and_resets(e: &mut Engine) -> Vec<u32> {
    engine(e);
    perk_list_box_stub(
        e,
        &[
            FREE,
            NODE_SET_NEXT,
            NODE_DELETE,
            ITEM_DATA_DELETE,
            TILE_SET_FLOAT,
            TILE_SET_INT,
            TILE_GET_VALUE,
            VALUE_ADD_ACTION_TILE,
            VALUE_CALCULATE,
        ],
    );
    e.register_double(LIST_BOX_HAS_FLAG, |_, a| {
        perk_list_box_eax(u32::from(a[1] == 1))
    });
    e.register_double(TEXT_TO_TRAIT, |_, _| perk_list_box_eax(0x55));
    e.register_double(ADD_USER_TRAIT, |_, _| perk_list_box_eax(0x66));
    e.register_double(TILE_GET_FLOAT, |_, _| perk_list_box_st0(0.0));
    e.register_double(0x0000_7000, |_, _| Ret::default());
    e.put_vtable(0x0f00_0000, &[0x0000_7000]);
    let this = list_box(e);
    let tile = e.mem.alloc(4);
    e.mem.set_u32(tile, 0x0f00_0000);
    let first = item(e, tile, 0x8000, 0);
    let second = item(e, 0, 0, 0);
    let node = e.mem.alloc(8);
    e.mem.set_u32(node, second);
    e.mem.set_u32(this.addr() + 4, first);
    e.mem.set_u32(this.addr() + 8, node);
    e.set(this, ListBox::pContainerRect, Ptr::new(0x3000));
    e.set(this, ListBox::pHighlightedItem, Ptr::new(0x3100));
    e.set(this, ListBox::usNextIndex, 4);
    e.set(this, ListBox::fTotalListHeight, 9.0);
    args![this].to_vec()
}
fn prepare_perk_compare_orders_alpha_level_then_text(e: &mut Engine, stage: u32) -> Vec<u32> {
    level_up_menu_engine(e);
    let first = e.mem.alloc(8);
    let second = e.mem.alloc(8);
    e.mem.set_u32(first, 0x7400);
    e.mem.set_u32(first + 4, 0x7a00);
    e.mem.set_u32(second, 0x7500);
    e.mem.set_u32(second + 4, 0x7b00);
    e.register_double(TILE_GET_FLOAT, |_, a| {
        level_up_menu_st0(if a[0] == 0x7400 { 128.0 } else { 255.0 })
    });
    if stage == 0 {
        return args![first, second].to_vec();
    }

    e.call(0x0078_65d0, &args![first, second]);
    e.register_double(TILE_GET_FLOAT, |_, a| {
        level_up_menu_st0(if a[0] == 0x7400 { 255.0 } else { 128.0 })
    });
    if stage == 1 {
        return args![first, second].to_vec();
    }

    e.call(0x0078_65d0, &args![first, second]);
    e.register_double(TILE_GET_FLOAT, |_, _| level_up_menu_st0(255.0));
    e.register_double(PERK_LEVEL_006AABF0, |_, a| {
        level_up_menu_eax(if a[0] == 0x7a00 { 2 } else { 4 })
    });
    if stage == 2 {
        return args![first, second].to_vec();
    }

    e.call(0x0078_65d0, &args![first, second]);
    e.register_double(PERK_LEVEL_006AABF0, |_, a| {
        level_up_menu_eax(if a[0] == 0x7a00 { 6 } else { 4 })
    });
    if stage == 3 {
        return args![first, second].to_vec();
    }

    e.call(0x0078_65d0, &args![first, second]);
    e.register_double(PERK_LEVEL_006AABF0, |_, _| level_up_menu_eax(4));
    e.register_double(TILE_GET_STRING, |_, a| level_up_menu_eax(a[0] + 1));
    e.register_double(COMPARE_STRINGS_00408B20, |_, a| {
        level_up_menu_eax(a[0].wrapping_sub(a[1]))
    });
    args![first, second].to_vec()
}
fn prepare_update_point_counter_shows_what_is_left(e: &mut Engine, stage: u32) -> Vec<u32> {
    level_up_menu_engine(e);
    let this = level_up_menu_menu(e);
    e.register_double(SETTING_STRING, |_, a| level_up_menu_eax(a[0] & 0xffff));
    e.mem.set_u32(this + MAX_POINTS, 5);
    e.mem.set_u32(this + CURR_POINTS, 5);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0078_5990, &args![this]);

    e.mem.set_u32(this + CURR_POINTS, 4);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x0078_5990, &args![this]);

    e.mem.set_u32(this + CURRENT_PAGE, 1);
    e.mem.set_u32(this + MAX_POINTS + 4, 9);
    args![this].to_vec()
}
fn prepare_shutdown_scrolls_and_finishes(e: &mut Engine) -> Vec<u32> {
    let this = menu(e);
    pages(e, &[ZERO_DOUBLE]);
    e.mem.set_f64(ZERO_DOUBLE, 0.0);
    e.mem.set_u32(this.addr() + 4, 0x4000);
    e.set(this, HackingMenu::iYInterval, 30);
    e.set(this, HackingMenu::dwAccessTime, 100);
    answer(e, GAME_TIME, 220);
    e.register_double(TILE_GET_FLOAT, |_, a| Ret {
        st0: if a[1] == 0x1005 { 10.0 } else { -50.0 },
        ..Ret::default()
    });
    answer_st0(e, TILE_BOTTOM_00A01440, 20.0);
    stub(e, &[TILE_SET_FLOAT, SOUND_HANDLE_PLAY, TILE_SET_INT]);
    args![this].to_vec()
}
fn prepare_choose_main_menu_tears_down_the_game_state(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let delete_vtable = r.vtable_with(0, 0);
    let menu = r.menu();
    r.e.mem.set_u32(menu.addr(), delete_vtable);
    r.stub(AUDIO_INSTANCE, 0xa0d10);
    let dlc = r.alloc(0x100);
    r.stub(DLC_GETTER, dlc);
    let main = r.alloc(0x10);
    r.e.set_global(MAIN_OBJECT, main);
    r.e.set_global(TEXTURE_OWNER, 0x7777u32);
    r.e.set_global(GLOBAL_OBJECT_011DEA3C, 0x1234u32);
    r.e.mem.set_u8(dlc + 0x88, 0x55);
    args![].to_vec()
}
fn prepare_choose_main_menu_without_menu_or_dlc_object_skips_those_steps(
    e: &mut Engine,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let main = r.alloc(0x10);
    r.e.set_global(MAIN_OBJECT, main);
    args![].to_vec()
}
fn prepare_scroll_to_highlight_does_nothing_without_the_three_tiles(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let list = r.e.new_object::<ListBox>();
    if stage == 0 {
        return args![list].to_vec();
    }

    r.e.call(0x007a_5e70, &args![list]);

    let list = scroll_scene(&mut r, 0.0, 100.0, 20.0);
    if stage == 1 {
        return args![list].to_vec();
    }

    r.e.call(0x007a_5e70, &args![list]);

    let list = scroll_scene(&mut r, f32::NAN, 100.0, 20.0);
    args![list].to_vec()
}
fn prepare_scroll_to_highlight_leaves_a_visible_item_alone(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let list = scroll_scene(&mut r, 100.0, 10.0, 20.0);
    args![list].to_vec()
}
fn prepare_scroll_to_highlight_steps_down_until_the_item_is_visible(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);

    let list = scroll_scene(&mut r, 50.0, 100.0, 20.0);
    let values = r.values.clone();
    r.with(TILE_SET_VALUE, move |_, a| {
        let value = f32::from_bits(a[2]);
        let mut values = values.borrow_mut();
        if a[0] == 0x300 {
            let y = values[&(0x200, START_TRAIT_Y)];
            values.insert((0x200, START_TRAIT_Y), y - 30.0);
        }
        values.insert((a[0], a[1]), value);
        eax(0)
    });
    args![list].to_vec()
}
fn prepare_scroll_to_highlight_steps_up_for_an_item_above_the_area(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let list = scroll_scene(&mut r, 100.0, -5.0, 20.0);
    r.set_tile(0x300, TEXT_CURRENT_VALUE, 4.0);
    let values = r.values.clone();
    r.with(TILE_SET_VALUE, move |_, a| {
        let mut values = values.borrow_mut();
        if a[0] == 0x300 {
            values.insert((0x200, START_TRAIT_Y), 0.0);
        }
        values.insert((a[0], a[1]), f32::from_bits(a[2]));
        eax(0)
    });
    args![list].to_vec()
}
fn prepare_scroll_to_highlight_reports_a_scrollbar_that_does_not_move(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let list = scroll_scene(&mut r, 50.0, 100.0, 20.0);

    r.with(TILE_SET_VALUE, |_, _| eax(0));
    args![list].to_vec()
}
fn prepare_scroll_to_highlight_stops_for_a_negative_list_index(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let list = scroll_scene(&mut r, 50.0, 100.0, 20.0);
    r.set_tile(0x200, TRAIT_LIST_INDEX, -1.0);
    args![list].to_vec()
}
fn prepare_load_selected_save_needs_a_menu_with_a_save_game(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut r = rig(e, false);
    if stage == 0 {
        return args![].to_vec();
    }

    r.e.call(0x007d_3470, &args![]);

    let _ = r.menu();
    args![].to_vec()
}
fn prepare_load_selected_save_closes_the_menu_or_backs_out(e: &mut Engine, stage: u32) -> Vec<u32> {
    let mut r = rig(e, false);
    let _menu = load_scene(&mut r);
    r.flags(1);
    r.stub(FN_008467B0, 1);
    r.stub(START_MENU_FLAG_1, 1);
    if stage == 0 {
        return args![].to_vec();
    }

    r.e.call(0x007d_3470, &args![]);

    let mut r = rig(e, false);
    let _ = load_scene(&mut r);
    r.stub(FN_008467B0, 1);
    if stage == 1 {
        return args![].to_vec();
    }

    r.e.call(0x007d_3470, &args![]);

    let mut r = rig(e, false);
    let _menu = load_scene(&mut r);
    args![].to_vec()
}
fn prepare_load_selected_save_tells_the_texture_owner_when_the_names_match(
    e: &mut Engine,
) -> Vec<u32> {
    for (matched, calls) in [(1u32, 1usize), (0, 0)] {
        let mut r = rig(e, false);
        let _ = load_scene(&mut r);
        r.e.set_global(GLOBAL_OBJECT_011DEA3C, 0x1234u32);
        r.e.set_global(TEXTURE_OWNER, 0x7777u32);
        r.stub(START_MENU_FLAG_1, 1);
        r.stub(GET_FORM, 0x9000);
        r.with(START_RT_DYNAMIC_CAST, |_, a| eax(a[0]));
        r.stub(FN_00408DA0, 0x40);
        r.stub(FN_0075F8C0, 0x50);
        r.stub(FN_00408B20, matched);
        r.e.call(0x007d_3470, &args![]);

        if calls == 1 {}
    }

    let mut r = rig(e, false);
    let _ = load_scene(&mut r);
    r.e.set_global(GLOBAL_OBJECT_011DEA3C, 0x1234u32);
    r.stub(START_MENU_FLAG_1, 1);
    r.stub(GET_FORM, 0x9000);
    r.with(START_RT_DYNAMIC_CAST, |_, a| eax(a[0]));
    args![].to_vec()
}
fn prepare_create_menu_elements_builds_the_23_options_and_34_user_options(
    e: &mut Engine,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let _added = elements_scene(&mut r);
    args![].to_vec()
}
fn prepare_create_menu_elements_passes_the_value_strings_in_reverse(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let _ = elements_scene(&mut r);
    args![].to_vec()
}
fn prepare_create_menu_elements_stores_a_null_option_when_the_allocation_fails(
    e: &mut Engine,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let _added = elements_scene(&mut r);
    r.stub(START_OPERATOR_NEW, 0);
    args![].to_vec()
}
fn prepare_create_menu_elements_fills_the_two_strings_only_when_the_first_is_empty(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let _ = elements_scene(&mut r);
    if stage == 0 {
        return args![].to_vec();
    }

    r.e.call(0x007c_c6e0, &args![]);

    let mut r = rig(e, false);
    let _ = elements_scene(&mut r);
    r.stub(FIRST_WORD, 0x1234);
    args![].to_vec()
}
fn prepare_create_menu_elements_clears_the_old_options_first(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let _ = elements_scene(&mut r);
    args![].to_vec()
}
fn prepare_set_current_page_sets_the_traits_or_closes(e: &mut Engine, stage: u32) -> Vec<u32> {
    level_up_menu_engine(e);
    let this = level_up_menu_menu(e);
    e.mem.set_u32(this + CURR_POINTS + 4, 1);
    e.mem.set_u32(this + MAX_POINTS + 4, 1);
    e.register_double(TILE_GET_FLOAT, |_, _| level_up_menu_st0(1.0));
    if stage == 0 {
        return args![this, 1u32].to_vec();
    }

    e.call(0x0078_5830, &args![this, 1u32]);

    if stage == 1 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x0078_5830, &args![this, 0u32]);

    e.mem.set_u32(LEVEL_UP_MENU_ME, 0);
    args![this, 2u32].to_vec()
}
fn prepare_scrolling_cursor_sits_after_the_line(e: &mut Engine, stage: u32) -> Vec<u32> {
    let this = menu(e);
    let line = e.mem.alloc(0x34);
    e.mem.set_u32(line + 0x2c, 0x600);
    let text = e.mem.alloc(8);
    e.mem.set_cstr(text, b"AB");
    answer(e, TILE_GET_STRING, text);
    answer(e, STRLEN, 2);
    e.register_double(TILE_GET_FLOAT, |_, a| Ret {
        st0: f64::from(a[0] + a[1] - 0xfa1),
        ..Ret::default()
    });
    e.register_double(TILE_PARENT, |_, a| {
        match a[0] {
            0x600 | 0x110 => 0x700u32,
            _ => 0,
        }
        .into_ret()
    });
    real_ftol(e);
    stub(e, &[TILE_SET_INT]);
    if stage == 0 {
        return args![this, line].to_vec();
    }

    e.call(0x0076_ac10, &args![this, line]);

    args![this, 0u32].to_vec()
}
fn prepare_apply_perk_effects_rebuilds_the_effect_list(e: &mut Engine) -> Vec<u32> {
    level_up_menu_engine(e);
    let this = level_up_menu_menu(e);
    e.register_double(LIST_BOX_ITEM_DATA_007E1110, |_, _| {
        level_up_menu_eax(0x7a00)
    });
    e.register_double(TILE_GET_FLOAT, |_, _| level_up_menu_st0(2.9));

    let entry = e.mem.alloc(4);
    let previous = e.mem.alloc(4);
    e.put_vtable(0x0f14_0000, &[0, 0, 0, 0, 0x0000_8a10]);
    e.mem.set_u32(entry, 0x0f14_0000);
    e.register_double(0x0000_8a10, |_, _| level_up_menu_eax(1));
    e.register_double(PERK_ENTRY_005EB900, move |_, a| {
        level_up_menu_eax(if a[1] == 2 { entry } else { previous })
    });

    let effects = e.mem.alloc(0x30);
    let previous_effects = e.mem.alloc(0x30);
    e.mem.set_u32(effects + 0x28, 0x7c00);
    e.mem.set_u32(previous_effects + 0x28, 0x7d00);
    e.register_double(ARRAY_SIZE_0044DDC0, move |_, a| {
        level_up_menu_eax(if a[0] == entry {
            effects
        } else {
            previous_effects
        })
    });
    e.register_double(EFFECT_ACTOR_VALUE_00403EA0, |_, _| level_up_menu_eax(0x26));
    e.register_double(EFFECT_GET_MAGNITUDE, |_, a| {
        level_up_menu_eax(if a[0] == 0x7c00 { 10 } else { 4 })
    });
    e.register_double(ELEMENT_CONSTRUCT, |_, _| Ret::default());
    e.register_double(EFFECT_SETTING_00825C00, |_, _| level_up_menu_eax(0x7e00));
    e.register_double(FLAG_TEST_00403E60, |_, _| level_up_menu_eax(0));
    e.register_double(FLAG_TEST_00406D70, |_, _| level_up_menu_eax(0));
    let _ = effect_array(e);
    args![this, 0x7400u32].to_vec()
}
fn prepare_apply_perk_effects_without_an_entry_only_updates(e: &mut Engine) -> Vec<u32> {
    level_up_menu_engine(e);
    let this = level_up_menu_menu(e);
    e.register_double(TILE_GET_FLOAT, |_, _| level_up_menu_st0(1.0));
    args![this, 0x7400u32].to_vec()
}
fn prepare_flash_cursor_toggles_the_visibility(e: &mut Engine, stage: u32) -> Vec<u32> {
    let this = menu(e);
    pages(e, &[FLASH_PERIOD, ONE_DOUBLE]);
    e.mem.set_f64(ONE_DOUBLE, 1.0);
    answer(e, TILE_ADD_USER_TRAIT, 0x2000);
    answer_st0(e, TILE_GET_FLOAT, 250.0);
    answer(e, GAME_TIME, 1000);
    let value = e.mem.alloc(0x14);
    e.mem.set_f32(value + 8, 1.0);
    e.set(this, HackingMenu::pCursorVis, value);
    stub(e, &[TILE_VALUE_SET_FLOAT]);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0076_a9d0, &args![this]);

    e.set(this, HackingMenu::pCursorVis, 0);
    answer(e, TILE_GET_VALUE_Q, 0x3300);
    args![this].to_vec()
}
fn prepare_controls_list_for_the_keyboard_has_the_accepted_controls(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let (menu, _added) = controls_scene(&mut r, 0);
    args![menu].to_vec()
}
fn prepare_controls_list_for_the_gamepad_has_its_own_eleven_and_no_device_label(
    e: &mut Engine,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let (menu, _added) = controls_scene(&mut r, 3);
    r.stub(GAMEPAD_ACTIVE, 1);
    args![menu].to_vec()
}
fn prepare_scalar_deleting_destructor_tears_down_and_frees(e: &mut Engine) -> Vec<u32> {
    let this = menu(e);
    pages(e, &[RETRY_TIME]);
    e.set(this, HackingMenu::iBufferPos, 0x4440);
    let line = e.mem.alloc(0x34);
    e.mem.set_u32(this.addr() + 0x28 + 4 * 3, line);
    let mut seen = 0u32;
    e.register_double(POINTER_LIST_IS_EMPTY, move |_, _| {
        seen += 1;

        u32::from(seen != 1).into_ret()
    });
    let tile = e.mem.alloc(8);
    let vtable = e.mem.alloc(8);
    e.mem.set_u32(tile, vtable);
    e.mem.set_u32(vtable, 0x00c0_0000);
    answer(e, POINTER_LIST_REMOVE_HEAD, tile);
    answer(e, GAME_TIME, 100);
    let delay = e.mem.alloc(4);
    e.mem.set_u32(delay, 50);
    answer(e, SETTING_VALUE, delay);
    stub(
        e,
        &[
            0x00c0_0000,
            POINTER_LIST_REMOVE_ALL,
            OPERATOR_DELETE,
            SIMPLE_LIST_DESTRUCTOR,
            SOUND_HANDLE_STOP,
            SOUND_HANDLE_RELEASE,
            ANIMATING_TEXT_DESTRUCTOR,
            SYSTEM_COLOR_GET_INSTANCE,
            SYSTEM_COLOR_SET_COLOR,
            POINTER_LIST_DESTRUCTOR,
            VECTOR_DESTRUCTOR_ITERATOR,
            MENU_DESTRUCTOR,
        ],
    );

    e.call(0x0076_58b0, &args![this, 1u32]);

    args![this].to_vec()
}
fn prepare_close_resets_the_pipboy_colours_when_the_pipboy_is_rendered(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut r = rig(e, false);
    r.stub(START_MENU_FLAG_1, 1);
    r.stub(CURRENT_RENDERED_MENU, 0x55);
    r.stub(GET_PIPBOY, 0x55);
    if stage == 0 {
        return args![1u32].to_vec();
    }

    r.e.call(0x007c_e7a0, &args![1u32]);

    let mut r = rig(e, false);
    r.stub(START_MENU_FLAG_1, 1);
    r.stub(CURRENT_RENDERED_MENU, 0x56);
    r.stub(GET_PIPBOY, 0x55);
    args![1u32].to_vec()
}
fn prepare_close_waits_while_a_control_is_being_remapped(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    r.real_flags();
    let menu = r.menu();
    r.e.set(menu, StartMenu::uiFlags, 0x1000);
    r.list_vtable(menu, 0x114, 0x33);
    r.stub(START_IS_TOP_MENU_ID, 1);
    r.stub(LIST_BOX_IS_SELECTED, 1);
    args![1u32].to_vec()
}
fn prepare_close_fades_the_menu_out_and_restores_the_hidden_tiles(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    r.real_flags();
    let menu = r.menu();
    r.e.mem.set_u32(menu.addr() + 4, 0x4400);
    r.stub(IN_DIALOG, 1);
    r.stub(START_MENU_FLAG_1, 1);
    r.stub(FIRST_WORD, 1);
    let slot = r.alloc(4);
    r.e.mem.set_u32(slot, 0x77);
    r.with(POINTER_LIST_STEP_GLOBAL, move |e, a| {
        e.mem.set_u32(a[1], 0);
        eax(slot)
    });
    r.stub(IS_IN_RENDERED_MENU, 1);
    r.e.set_global(MAIN_OBJECT, 0x4d41u32);
    args![1u32].to_vec()
}
fn prepare_close_with_the_remap_flag_deletes_the_list_items_and_passes_the_argument(
    e: &mut Engine,
) -> Vec<u32> {
    let mut r = rig(e, false);
    r.real_flags();
    let menu = r.menu();
    r.e.mem.set_u32(menu.addr() + 4, 0x4400);
    r.e.set(menu, StartMenu::uiFlags, 0x1000);
    args![0u32].to_vec()
}
fn prepare_close_leaves_the_menu_alone_with_flag_4_but_still_redraws(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    r.real_flags();
    let menu = r.menu();
    r.e.set(menu, StartMenu::uiFlags, 4);
    r.stub(IS_IN_RENDERED_MENU, 1);
    args![1u32].to_vec()
}
fn prepare_restore_list_state_focuses_and_scrolls_to_the_saved_item(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    e.register_double(TEXT_TO_TRAIT, |_, a| perk_list_box_eax(a[0] & 0xfff));
    e.register_double(LIST_BOX_COUNT_00726C40, |_, _| perk_list_box_eax(10));
    e.register_double(ADD_USER_TRAIT, |_, _| perk_list_box_eax(0x66));
    e.register_double(TILE_GET_FLOAT, |_, a| {
        perk_list_box_st0(if a[1] == 0xfaa { 7.0 } else { 0.0 })
    });
    e.register_double(FLOAT_PAIR_0040EBD0, |_, a| {
        perk_list_box_st0(f64::from(f32::from_bits(a[0]).min(f32::from_bits(a[1]))))
    });
    e.register_double(FOCUS_OWNER_004B7210, |_, _| perk_list_box_eax(0x7700));
    e.register_double(FLAG_004B71D0, |_, _| perk_list_box_eax(0));
    e.register_double(TILE_GET_MENU_TILE, |_, _| perk_list_box_eax(0x5100));
    e.register_double(TILE_GET_MENU, |_, _| perk_list_box_eax(0x5200));
    e.register_double(FTOL2, |_, a| {
        perk_list_box_eax(f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32) as i32 as u32)
    });
    perk_list_box_stub(e, &[TILE_SET_FLOAT, TILE_POKE, SET_CURRENT_FOCUS_TARGET]);
    e.register_double(0x0000_7014, |_, _| perk_list_box_eax(0x6000));
    e.register_double(0x0000_7000, |_, _| Ret::default());
    e.register_double(0x0000_7114, |_, _| Ret::default());
    let mut slots = vec![0u32; 6];
    slots[0] = 0x0000_7000;
    slots[5] = 0x0000_7014;
    e.put_vtable(0x0f00_0000, &slots);
    let mut menu_slots = vec![0u32; 6];
    menu_slots[5] = 0x0000_7114;
    e.put_vtable(0x0f00_1000, &menu_slots);
    e.mem.map(0x5200, 4);
    e.mem.set_u32(0x5200, 0x0f00_1000);
    let this = list_box(e);
    e.mem.set_u32(this.addr(), 0x0f00_0000);
    e.set(this, ListBox::pContainerRect, Ptr::new(0x3000));
    e.set(this, ListBox::pScrollBar, Ptr::new(0x3400));
    e.set(this, ListBox::fSavedScrollbarValue, 12.5);
    e.set(this, ListBox::fSavedHighlightIndex, 4.75);
    if stage == 0 {
        return args![this, 1u32].to_vec();
    }

    e.call(0x0078_7600, &args![this, 1u32]);

    e.register_double(FLAG_004B71D0, |_, _| perk_list_box_eax(1));
    if stage == 1 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x0078_7600, &args![this, 0u32]);

    e.set(this, ListBox::pScrollBar, Ptr::NULL);
    args![this, 0u32].to_vec()
}
fn prepare_restore_skill_list_state_focuses_the_saved_item(e: &mut Engine, stage: u32) -> Vec<u32> {
    level_up_menu_engine(e);
    let list = e.mem.alloc(0x30);
    e.put_vtable(0x0f15_0000, &[0x0000_8b00, 0, 0, 0, 0, 0x0000_8b14]);
    e.mem.set_u32(list, 0x0f15_0000);
    e.register_double(0x0000_8b00, |_, _| Ret::default());
    e.register_double(0x0000_8b14, |_, _| level_up_menu_eax(0x7f00));
    e.register_double(SKILL_LIST_NUM_UNFILTERED, |_, _| level_up_menu_eax(5));
    e.register_double(FLOAT_PAIR_0040EBD0, |_, a| {
        level_up_menu_st0(f64::from(f32::from_bits(a[0]).min(f32::from_bits(a[1]))))
    });
    e.register_double(FOCUS_OWNER_004B7210, |_, _| level_up_menu_eax(0x7700));
    e.register_double(SET_CURRENT_FOCUS_TARGET, |_, _| Ret::default());
    e.register_double(FLAG_004B71D0, |_, _| level_up_menu_eax(1));
    e.mem.set_u32(list + 0xc, 0x3000);
    e.mem.set_u32(list + 0x14, 0x3400);
    e.mem.set_u32(list + 0x24, 2.5f32.to_bits());
    if stage == 0 {
        return args![list, 1u32].to_vec();
    }

    e.call(0x0078_6a50, &args![list, 1u32]);

    e.mem.set_u32(list + 0x14, 0);
    args![list, 1u32].to_vec()
}
fn prepare_create_for_a_locked_out_terminal_finishes_at_once(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    pages(
        e,
        &[HACKING_MENU, COPIED_GLOBAL_ONE, PLAYER, STACKING_TYPE_ONE],
    );
    let this = e.new_object::<HackingMenu>();
    for i in 0..8 {
        e.mem.set_u32(this.addr() + TILES + 4 * i, 0x100 + 4 * i);
    }
    let vtable = e.mem.alloc(0x40);
    e.mem.set_u32(this.addr(), vtable);
    e.mem.set_u32(vtable + 0x34, 0x0076_5870);
    answer(e, TILE_GET_MENU_BY_CLASS, 0);
    answer(e, INTERFACE_SINGLETON, 0x6000);
    answer_st0(e, TILE_GET_MAXIMUM_DEPTH, 3.0);
    answer(e, REFERENCE_FORM, 0x800);
    answer(e, FORM_WANTS_WHITE, 0);
    let value = e.mem.alloc(4);
    e.mem.set_u32(value, 7);
    answer(e, SETTING_VALUE, value);
    answer(e, TILE_READ_FILE, 0x4444);
    answer(e, TILE_GET_MENU, this.addr());
    answer_st0(e, TILE_GET_FLOAT, 0.0);
    answer(e, PLAYER_TERMINAL_ACCESS, 2);
    stub(
        e,
        &[
            SYSTEM_COLOR_GET_INSTANCE,
            SYSTEM_COLOR_GET_COLOR,
            TILE_READER,
            MENU_SET_MENU_TILE,
            SETTING_STRING,
            TILE_SET_STRING,
            TILE_SET_INT,
            SOUND_HANDLE_PLAY,
            MENU_PREP_FOR_VISIBILITY,
            TILE_SET_FLOAT,
        ],
    );
    if stage == 0 {
        return args![0x900u32].to_vec();
    }

    e.call(0x0076_5b80, &args![0x900u32]);

    let other = e.mem.alloc(8);
    let other_vtable = e.mem.alloc(0x40);
    e.mem.set_u32(other, other_vtable);
    e.mem.set_u32(other_vtable, 0x00c0_0000);
    e.mem.set_u32(other_vtable + 0x34, 0x00c0_0034);
    answer(e, 0x00c0_0034, 0x3f5);
    stub(e, &[0x00c0_0000]);
    answer(e, TILE_GET_MENU, other);
    answer(e, WORD_AT_FOUR, 1);
    args![0x900u32].to_vec()
}
fn prepare_n054_menu_create_for_a_locked_out_terminal_finishes_at_once(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    n054_menu_pages(
        e,
        &[HACKING_MENU, COPIED_GLOBAL_ONE, PLAYER, STACKING_TYPE_ONE],
    );
    let this = e.new_object::<HackingMenu>();
    for i in 0..8 {
        e.mem.set_u32(this.addr() + TILES + 4 * i, 0x100 + 4 * i);
    }
    let vtable = e.mem.alloc(0x40);
    e.mem.set_u32(this.addr(), vtable);
    e.mem.set_u32(vtable + 0x34, 0x0076_5870);
    n054_menu_answer(e, TILE_GET_MENU_BY_CLASS, 0);
    n054_menu_answer(e, INTERFACE_SINGLETON, 0x6000);
    n054_menu_answer_st0(e, TILE_GET_MAXIMUM_DEPTH, 3.0);
    n054_menu_answer(e, REFERENCE_FORM, 0x800);
    n054_menu_answer(e, FORM_WANTS_WHITE, 0);
    let value = e.mem.alloc(4);
    e.mem.set_u32(value, 7);
    n054_menu_answer(e, SETTING_VALUE, value);
    n054_menu_answer(e, TILE_READ_FILE, 0x4444);
    n054_menu_answer(e, TILE_GET_MENU, this.addr());
    n054_menu_answer_st0(e, TILE_GET_FLOAT, 0.0);
    n054_menu_answer(e, PLAYER_TERMINAL_ACCESS, 2);
    n054_menu_stub(
        e,
        &[
            SYSTEM_COLOR_GET_INSTANCE,
            SYSTEM_COLOR_GET_COLOR,
            TILE_READER,
            MENU_SET_MENU_TILE,
            SETTING_STRING,
            TILE_SET_STRING,
            TILE_SET_INT,
            SOUND_HANDLE_PLAY,
            MENU_PREP_FOR_VISIBILITY,
            TILE_SET_FLOAT,
        ],
    );
    if stage == 0 {
        return args![0x900u32].to_vec();
    }

    e.call(0x0076_5b80, &args![0x900u32]);

    let other = e.mem.alloc(8);
    let other_vtable = e.mem.alloc(0x40);
    e.mem.set_u32(other, other_vtable);
    e.mem.set_u32(other_vtable, 0x00c0_0000);
    e.mem.set_u32(other_vtable + 0x34, 0x00c0_0034);
    n054_menu_answer(e, 0x00c0_0034, 0x3f5);
    n054_menu_stub(e, &[0x00c0_0000]);
    n054_menu_answer(e, TILE_GET_MENU, other);
    n054_menu_answer(e, WORD_AT_FOUR, 1);
    args![0x900u32].to_vec()
}
fn prepare_set_total_list_height_counts_scroll_steps(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    e.register_double(TILE_GET_FLOAT, |_, a| {
        perk_list_box_st0(if a[1] == 0xfb0 { 25.0 } else { 0.0 })
    });
    e.register_double(ADD_USER_TRAIT, |_, _| perk_list_box_eax(0x99));
    e.register_double(LIST_BOX_COUNT_00726C40, |_, _| perk_list_box_eax(8));
    e.register_double(ROUND_FLOAT, |_, a| {
        perk_list_box_st0(f64::from(f32::from_bits(a[0])).ceil())
    });
    e.register_double(FTOL2, |_, a| {
        perk_list_box_eax(f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32) as i32 as u32)
    });
    e.register_double(INT_PAIR_00647B70, |_, a| {
        perk_list_box_eax((a[0] as i32).max(a[1] as i32) as u32)
    });
    e.register_double(TEXT_TO_TRAIT, |_, a| perk_list_box_eax(a[0] & 0xfff));
    perk_list_box_stub(e, &[TILE_SET_FLOAT, TILE_SET_INT]);
    let this = list_box(e);
    e.set(this, ListBox::pContainerRect, Ptr::new(0x3000));
    e.set(this, ListBox::pScrollBar, Ptr::new(0x3400));
    e.set(this, ListBox::fTotalListHeight, 100.0);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0078_80a0, &args![this]);

    e.set(this, ListBox::fTotalListHeight, 20.0);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x0078_80a0, &args![this]);

    e.set(this, ListBox::fTotalListHeight, f32::NAN);
    if stage == 2 {
        return args![this].to_vec();
    }

    e.call(0x0078_80a0, &args![this]);

    e.set(this, ListBox::pContainerRect, Ptr::NULL);
    args![this].to_vec()
}
fn prepare_init_tile_position_uses_the_tiles_own_height(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let list = r.e.new_object::<ListBox>();
    r.e.set(list, ListBox::fTotalListHeight, 30.0);
    r.stub(START_TILE_ADD_USER_TRAIT, 0x4242);
    r.set_tile(0x600, TRAIT_HEIGHT, 18.0);
    args![list, 0x600u32].to_vec()
}
fn prepare_init_tile_position_measures_the_text_child_when_the_height_is_zero(
    e: &mut Engine,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let list = r.e.new_object::<ListBox>();
    let tile = r.alloc(0x40);

    let child = r.alloc(8);
    let vtable = r.alloc(0x20);
    r.e.mem.set_u32(child, vtable);
    r.e.mem.set_u32(vtable + 0xc, 0x0ddd_0001);
    r.stub(0x0ddd_0001, 0x387);
    r.stub(NODE_NEXT, 1);
    let slot = r.alloc(4);
    r.e.mem.set_u32(slot, child);
    r.with(POINTER_LIST_STEP, move |e, a| {
        e.mem.set_u32(a[1], 0);
        eax(slot)
    });
    r.set_tile(child, TRAIT_WRAP_WIDTH, 120.0);
    r.set_tile(child, TRAIT_FONT, 3.0);
    r.stub(START_TILE_GET_STRING, 0x9000);
    r.stub(FONT_MANAGER_GET, 0x7777);
    r.with(CALCULATE_STRING_DIMENSIONS, |e, a| {
        e.mem.set_f32(a[1] + 4, 30.0);
        eax(a[1])
    });
    r.stub(FLOAT_TO_INT, 3);
    r.stub(TILE_TEXT_TO_TRAIT, 0x5555);
    r.set_tile(tile, 0x5555, 2.5);
    args![list, tile].to_vec()
}
fn prepare_init_tile_position_without_a_text_child_leaves_the_height_zero(
    e: &mut Engine,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let list = r.e.new_object::<ListBox>();
    let tile = r.alloc(0x40);

    r.stub(NODE_NEXT, 0);
    args![list, tile].to_vec()
}
fn prepare_init_tile_position_uses_the_largest_float_for_a_nonpositive_wrap_width(
    e: &mut Engine,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let list = r.e.new_object::<ListBox>();
    let tile = r.alloc(0x40);
    let child = r.alloc(8);
    let vtable = r.alloc(0x20);
    r.e.mem.set_u32(child, vtable);
    r.e.mem.set_u32(vtable + 0xc, 0x0ddd_0001);
    r.stub(0x0ddd_0001, 0x387);
    r.stub(NODE_NEXT, 1);
    let slot = r.alloc(4);
    r.e.mem.set_u32(slot, child);
    r.with(POINTER_LIST_STEP, move |e, a| {
        e.mem.set_u32(a[1], 0);
        eax(slot)
    });
    r.set_tile(child, TRAIT_WRAP_WIDTH, -4.0);
    r.e.mem.set_f32(START_FLOAT_MAX, f32::MAX);
    r.with(CALCULATE_STRING_DIMENSIONS, |_, a| eax(a[1]));
    args![list, tile].to_vec()
}
fn prepare_help_opens_the_tutorial_of_the_menu_below_the_start_menu(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let _menu = help_scene(&mut r, vec![0x3ee], &[0x1111, 0xc005]);
    args![].to_vec()
}
fn prepare_help_uses_the_gamepad_companion_form(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let _ = help_scene(&mut r, vec![0x3ee], &[0xc005]);
    r.stub(GAMEPAD_ACTIVE, 1);
    args![].to_vec()
}
fn prepare_help_skips_a_tutorial_the_companion_does_not_list(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let _ = help_scene(&mut r, vec![0x3ee, 0x3ef], &[0xc006]);
    if stage == 0 {
        return args![].to_vec();
    }

    r.e.call(0x007d_0770, &args![]);

    let mut r = rig(e, false);
    let _ = help_scene(&mut r, vec![0x3ee, 0x3ef], &[0x1111]);
    args![].to_vec()
}
fn prepare_help_stops_at_the_start_menu_itself_and_ignores_unknown_menus(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let _ = help_scene(&mut r, vec![0x3f5, 0x3ee], &[0xc005]);
    if stage == 0 {
        return args![].to_vec();
    }

    r.e.call(0x007d_0770, &args![]);

    let mut r = rig(e, false);
    let _ = help_scene(&mut r, vec![0x500, 0x3ee], &[0xc005]);
    args![].to_vec()
}
fn prepare_help_entry_one_picks_the_first_visible_of_four_menus(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let _ = help_scene(&mut r, vec![1], &[0xc001]);

    r.with(IS_MENU_ID_VISIBLE, |_, a| eax(u32::from(a[0] == 0x3ea)));
    if stage == 0 {
        return args![].to_vec();
    }

    r.e.call(0x007d_0770, &args![]);

    let _asked: Vec<u32> = r
        .calls_to(IS_MENU_ID_VISIBLE)
        .iter()
        .map(|c| c[0])
        .collect();

    let mut r = rig(e, false);
    let _ = help_scene(&mut r, vec![1], &[0xc001]);
    args![].to_vec()
}
fn prepare_update_highlight_box_pos_follows_the_highlighted_tile(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    e.register_double(ADD_USER_TRAIT, |_, a| {
        perk_list_box_eax(if a[0] == HIGHLIGHT_Y_TEXT { 0x31 } else { 0x32 })
    });
    e.register_double(TILE_GET_VALUE, |_, a| perk_list_box_eax(0x9000 + a[1]));
    e.register_double(TILE_FLAG_GETTER_0071AA80, |_, _| perk_list_box_eax(1));
    e.register_double(TILE_FIND_BY_NAME, |_, _| perk_list_box_eax(0x7100));
    e.register_double(TILE_GET_CHILD_BY_NAME, |_, a| {
        perk_list_box_eax(if a[1] == TOP_TEXT { 0x7200 } else { 0x7300 })
    });
    perk_list_box_stub(
        e,
        &[
            VALUE_ADD_ACTION_TILE,
            VALUE_CALCULATE,
            TILE_FLAG_SETTER_0071AA60,
            TILE_ADD_NEEDS_UPDATE,
            TILE_SET_INT,
        ],
    );
    let this = list_box(e);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0078_7d80, &args![this]);

    e.set(this, ListBox::pContainerRect, Ptr::new(0x3000));
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x0078_7d80, &args![this]);

    e.set(this, ListBox::pHighlightedItem, Ptr::new(0x6000));
    if stage == 2 {
        return args![this].to_vec();
    }

    e.call(0x0078_7d80, &args![this]);

    e.register_double(TILE_FLAG_GETTER_0071AA80, |_, _| perk_list_box_eax(0));
    e.register_double(TILE_GET_CHILD_BY_NAME, |_, _| perk_list_box_eax(0));
    args![this].to_vec()
}
fn prepare_key_label_without_a_start_menu_does_nothing(e: &mut Engine) -> Vec<u32> {
    let _r = rig(e, false);
    args![0x9000u32, 0x1000u32].to_vec()
}
fn prepare_key_label_of_an_unbound_control_is_empty(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let (_, tile, item) = label_scene(&mut r, 0, 0xff);
    let _ = next_frame(r.e, 0x28);
    args![tile, item].to_vec()
}
fn prepare_key_label_of_a_keyboard_key_is_its_name(e: &mut Engine, stage: u32) -> Vec<u32> {
    let mut r = rig(e, false);
    let (_, tile, item) = label_scene(&mut r, 0, 5);
    r.e.mem.set_u32(KEY_NAMES_KEYBOARD + 20, 0x6101);
    if stage == 0 {
        return args![tile, item].to_vec();
    }

    r.e.call(0x007c_fe40, &args![tile, item]);
    let _text = r.calls_to(STRING_NEW)[0][0];

    let mut r = rig(e, false);
    let (_, tile, item) = label_scene(&mut r, 0, 5);
    if stage == 1 {
        return args![tile, item].to_vec();
    }

    r.e.call(0x007c_fe40, &args![tile, item]);
    let _text = r.calls_to(STRING_NEW)[0][0];

    let mut r = rig(e, false);
    let (_, tile, item) = label_scene(&mut r, 0, 0xee);
    args![tile, item].to_vec()
}
fn prepare_key_label_of_a_mouse_button_is_its_name(e: &mut Engine, stage: u32) -> Vec<u32> {
    let mut r = rig(e, false);
    let (_, tile, item) = label_scene(&mut r, 1, 3);
    r.e.mem.set_u32(KEY_NAMES_MOUSE + 12, 0x6201);
    if stage == 0 {
        return args![tile, item].to_vec();
    }

    r.e.call(0x007c_fe40, &args![tile, item]);

    let mut r = rig(e, false);
    let (_, tile, item) = label_scene(&mut r, 1, 9);
    r.e.mem.set_u32(KEY_NAMES_MOUSE + 36, 0x6201);
    args![tile, item].to_vec()
}
fn prepare_key_label_of_the_third_device_is_numbered_or_named(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let (_, tile, item) = label_scene(&mut r, 2, 4);
    r.stub(CONTROL_COUNT, 10);
    if stage == 0 {
        return args![tile, item].to_vec();
    }

    r.e.call(0x007c_fe40, &args![tile, item]);

    let mut r = rig(e, false);
    let (_, tile, item) = label_scene(&mut r, 2, 0x21);
    r.stub(CONTROL_COUNT, 10);
    r.e.mem.set_u32(KEY_NAMES_PAD + 4 * 0x21, 0x6301);
    if stage == 1 {
        return args![tile, item].to_vec();
    }

    r.e.call(0x007c_fe40, &args![tile, item]);

    let mut r = rig(e, false);
    let (_, tile, item) = label_scene(&mut r, 2, 12);
    r.stub(CONTROL_COUNT, 10);
    args![tile, item].to_vec()
}
fn prepare_key_label_of_a_gamepad_button_is_a_glow_button_picture(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let (_, tile, item) = label_scene(&mut r, 3, 8);
    args![tile, item].to_vec()
}
fn prepare_key_label_for_an_unknown_device_is_the_number(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let (_, tile, item) = label_scene(&mut r, 9, 44);
    args![tile, item].to_vec()
}
fn prepare_terminal_line_with_a_prompt(e: &mut Engine) -> Vec<u32> {
    let _this = menu(e);
    line_doubles(e, 8);
    e.register_double(MENU_RENDER_TEMPLATE, |_, a| {
        (0x9000 + (a[2] & 0xfff)).into_ret()
    });
    let line = e.mem.alloc(0x34);
    // Resolving visibility can replace the tile before the string lookup.
    let replacement = e.mem.alloc(0x40);
    e.register_double(TILE_GET_VALUE_Q, move |e, a| {
        assert_eq!(a[0], e.mem.u32(line + 0x2c));
        e.mem.set_u32(line + 0x2c, replacement);
        0x71u32.into_ret()
    });
    e.register_double(TILE_GET_VALUE, move |_, a| {
        assert_eq!(a[0], replacement);
        0x72u32.into_ret()
    });
    e.register_double(ANIMATING_TEXT_CONNECT, move |e, a| {
        assert_eq!(a, &[line, 0x72, 0x71]);
        e.mem.set_u32(line + 8, a[1]);
        e.mem.set_u32(line + 12, a[2]);
        Ret::default()
    });
    args![line, 0x55u32, 0x104u32, 0x0107_2000u32, 30i32, 1u32].to_vec()
}
fn prepare_terminal_line_without_a_prompt_or_a_menu(e: &mut Engine, stage: u32) -> Vec<u32> {
    menu(e);
    line_doubles(e, 1);
    answer(e, MENU_RENDER_TEMPLATE, 0x9000);
    let line = e.mem.alloc(0x34);
    if stage == 0 {
        return args![line, 0x55u32, 0x104u32, 0x0107_2000u32, -1i32, 0u32].to_vec();
    }

    e.call(
        0x0076_b300,
        &args![line, 0x55u32, 0x104u32, 0x0107_2000u32, -1i32, 0u32],
    );

    e.set_global(HACKING_MENU, 0u32);
    args![line, 0x55u32, 0x104u32, 0x0107_2000u32, 3i32, 0u32].to_vec()
}
fn prepare_add_item_needs_a_container_and_a_template(e: &mut Engine, stage: u32) -> Vec<u32> {
    add_item_engine(e);
    let this = list_box(e);
    if stage == 0 {
        return args![this, 1u32, 0u32, 0u32, 0x4000u32].to_vec();
    }

    e.call(0x0078_6cf0, &args![this, 1u32, 0u32, 0u32, 0x4000u32]);
    e.set(this, ListBox::pContainerRect, Ptr::new(0x3000));
    args![this, 1u32, 0u32, 0u32, 0u32].to_vec()
}
fn prepare_add_item_appends_and_sizes_the_container(e: &mut Engine) -> Vec<u32> {
    add_item_engine(e);
    let this = list_box(e);
    e.set(this, ListBox::pContainerRect, Ptr::new(0x3000));
    e.set(this, ListBox::pTemplateName, Ptr::new(0x4100));
    e.set(this, ListBox::usNextIndex, 5);
    args![this, 0x42u32, 0x4200u32, 0u32, 0u32].to_vec()
}
fn prepare_add_item_inserts_sorted_with_a_compare_function(e: &mut Engine) -> Vec<u32> {
    add_item_engine(e);
    e.register_double(LIST_BOX_COUNT_00726C40, |_, _| perk_list_box_eax(2));
    let this = list_box(e);
    e.set(this, ListBox::pContainerRect, Ptr::new(0x3000));
    args![this, 0x42u32, 0u32, 0x00ab_cdefu32, 0x4300u32].to_vec()
}
fn prepare_confirm_new_game_starts_the_quest(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let text = r.alloc(0x10);
    r.with(START_SETTING_STRING, move |_, _| eax(text));
    r.stub(STRTOL, 0x1a2b);
    r.stub(LOOKUP_FORM, 0x6000);
    r.stub(FN_00401170, 0x47);
    r.with(START_RT_DYNAMIC_CAST, |_, a| eax(a[0]));
    r.stub(GET_FORM, 0x9000);
    r.stub(OPTION_TEXT, 0xa000);
    r.stub(INTERFACE_MANAGER_GETTER, 0x100);
    let player = r.alloc(0x100);
    r.e.set_global(GLOBAL_OBJECT_011DEA3C, player);
    let loading = r.alloc(0x100);
    r.e.mem.set_u32(loading + 0x54, 0x5400);
    r.e.set_global(LOADING_MENU, loading);
    let dlc = r.alloc(0x100);
    r.stub(DLC_GETTER, dlc);
    r.e.map(0x011d_8000, 0x1000);
    args![].to_vec()
}
fn prepare_idle_types_the_first_unfinished_line(e: &mut Engine, stage: u32) -> Vec<u32> {
    let this = menu(e);
    idle_ready(e, this);
    e.set(this, HackingMenu::eStage, 1);
    let first = e.mem.alloc(0x34);
    let second = e.mem.alloc(0x34);
    e.mem.set_u32(this.addr() + IO_LINES, first);
    e.mem.set_u32(this.addr() + IO_LINES + 8, second);
    e.register_double(ANIMATING_TEXT_FINISHED, move |_, a| {
        u32::from(a[0] == first).into_ret()
    });
    stub(e, &[SOUND_HANDLE_PLAY]);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0076_7c90, &args![this]);

    answer(e, IS_TOP_MENU_ID, 0);
    args![this].to_vec()
}
fn prepare_idle_starts_the_game_when_all_lines_are_done(e: &mut Engine) -> Vec<u32> {
    let this = menu(e);
    idle_ready(e, this);
    e.set(this, HackingMenu::eStage, 1);
    e.register_double(TILE_PARENT, |_, _| 0u32.into_ret());
    stub(e, &[TILE_SET_INT]);
    answer_st0(e, TILE_GET_FLOAT, 12.0);
    real_ftol(e);
    args![this].to_vec()
}
fn prepare_idle_when_finished_waits_for_the_access_time(e: &mut Engine) -> Vec<u32> {
    let this = menu(e);
    idle_ready(e, this);
    e.set(this, HackingMenu::eStage, 4);
    e.set(this, HackingMenu::iNumGuesses, 2);
    e.set(this, HackingMenu::dwAccessTime, 10);
    answer(e, TILE_IS_TRUE, 0);
    answer(e, WORD_AT_FOUR, 0x4000);

    e.register_double(TILE_PARENT, |_, _| 0u32.into_ret());
    answer_st0(e, TILE_GET_FLOAT, 0.0);
    real_ftol(e);
    stub(e, &[TILE_SET_INT]);
    args![this].to_vec()
}
fn prepare_n054_menu_idle_types_the_first_unfinished_line(e: &mut Engine, stage: u32) -> Vec<u32> {
    let this = n054_menu_menu(e);
    n054_menu_idle_ready(e, this);
    e.set(this, HackingMenu::eStage, 1);
    let first = e.mem.alloc(0x34);
    let second = e.mem.alloc(0x34);
    e.mem.set_u32(this.addr() + IO_LINES, first);
    e.mem.set_u32(this.addr() + IO_LINES + 8, second);
    e.register_double(ANIMATING_TEXT_FINISHED, move |_, a| {
        u32::from(a[0] == first).into_ret()
    });
    n054_menu_stub(e, &[SOUND_HANDLE_PLAY]);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0076_7c90, &args![this]);

    n054_menu_answer(e, IS_TOP_MENU_ID, 0);
    args![this].to_vec()
}
fn prepare_n054_menu_idle_starts_the_game_when_all_lines_are_done(e: &mut Engine) -> Vec<u32> {
    let this = n054_menu_menu(e);
    n054_menu_idle_ready(e, this);
    e.set(this, HackingMenu::eStage, 1);
    e.register_double(TILE_PARENT, |_, _| 0u32.into_ret());
    n054_menu_stub(e, &[TILE_SET_INT]);
    n054_menu_answer_st0(e, TILE_GET_FLOAT, 12.0);
    n054_menu_real_ftol(e);
    args![this].to_vec()
}
fn prepare_n054_menu_idle_when_finished_waits_for_the_access_time(e: &mut Engine) -> Vec<u32> {
    let this = n054_menu_menu(e);
    n054_menu_idle_ready(e, this);
    e.set(this, HackingMenu::eStage, 4);
    e.set(this, HackingMenu::iNumGuesses, 2);
    e.set(this, HackingMenu::dwAccessTime, 10);
    n054_menu_answer(e, TILE_IS_TRUE, 0);
    n054_menu_answer(e, WORD_AT_FOUR, 0x4000);

    e.register_double(TILE_PARENT, |_, _| 0u32.into_ret());
    n054_menu_answer_st0(e, TILE_GET_FLOAT, 0.0);
    n054_menu_real_ftol(e);
    n054_menu_stub(e, &[TILE_SET_INT]);
    args![this].to_vec()
}
fn prepare_init_lists_fills_both_lists(e: &mut Engine) -> Vec<u32> {
    level_up_menu_engine(e);
    let this = level_up_menu_menu(e);
    e.mem.set_u32(this + MAX_POINTS, 300);
    e.register_double(ACTOR_VALUE_SECTION_COUNT, |_, _| level_up_menu_eax(3));
    e.register_double(ACTOR_VALUE_TO_INDEX, |_, a| level_up_menu_eax(0x20 + a[1]));

    e.register_double(FLAG_TEST_00406D70, |_, a| {
        level_up_menu_eax(u32::from(a[0] == 0x21))
    });
    e.register_double(ACTOR_VALUE_NAME, |_, a| level_up_menu_eax(a[0] + 0x300));
    e.register_double(SKILL_LIST_ADD_ITEM, |_, a| level_up_menu_eax(a[1] + 0x1000));
    e.register_double(TILE_SET_LABEL_00707E10, |_, _| Ret::default());
    e.register_double(MIN_004A8F20, |_, a| {
        level_up_menu_eax((a[0] as i32).min(a[1] as i32) as u32)
    });
    e.register_double(INT_PAIR_00647B70, |_, a| {
        level_up_menu_eax((a[0] as i32).max(a[1] as i32) as u32)
    });

    e.mem.set_u32(this + AVAILABLE_PERKS, 0x7a00);
    e.mem.set_u32(this + AVAILABLE_PERKS + 4, 0);
    e.register_double(STRING_LENGTH, |_, _| level_up_menu_eax(0));
    e.register_double(PERK_NUM_RANKS_005D4EE0, |_, _| level_up_menu_eax(3));
    e.register_double(SETTING_STRING, |_, _| level_up_menu_eax(0x7500));

    args![this].to_vec()
}
fn prepare_intro_shows_a_prompt_first(e: &mut Engine) -> Vec<u32> {
    let this = menu(e);
    pages(e, &[RETRY_TIME, INTRO_NEXT_TIME]);
    answer(e, GAME_TIME, 100);
    let first = e.mem.alloc(0x34);
    e.mem.set_u32(first + 0x2c, 0x600);
    e.mem.set_u32(first + 0x30, 0x610);
    e.mem.set_u32(this.addr() + IO_LINES, first);
    answer(e, ANIMATING_TEXT_FINISHED, 0);
    answer(e, TILE_IS_TRUE, 0);
    answer(e, TILE_GET_STRING, 0);
    stub(e, &[TILE_SET_INT]);
    answer_st0(e, TILE_GET_FLOAT, 0.0);
    e.register_double(TILE_PARENT, |_, _| 0u32.into_ret());
    real_ftol(e);
    args![this].to_vec()
}
fn prepare_intro_waits_when_all_lines_are_done(e: &mut Engine) -> Vec<u32> {
    let this = menu(e);
    pages(e, &[RETRY_TIME, INTRO_NEXT_TIME]);
    e.set_global(RETRY_TIME, 1000u32);
    e.set_global(INTRO_NEXT_TIME, 100u32);
    answer(e, GAME_TIME, 100);
    let first = e.mem.alloc(0x34);
    e.mem.set_u32(first + 0x2c, 0x600);
    e.mem.set_u32(this.addr() + IO_LINES, first);
    answer(e, ANIMATING_TEXT_FINISHED, 1);
    stub(e, &[TILE_SET_INT]);
    args![this].to_vec()
}
fn prepare_n054_menu_intro_shows_a_prompt_first(e: &mut Engine) -> Vec<u32> {
    let this = n054_menu_menu(e);
    n054_menu_pages(e, &[RETRY_TIME, INTRO_NEXT_TIME]);
    n054_menu_answer(e, GAME_TIME, 100);
    let first = e.mem.alloc(0x34);
    e.mem.set_u32(first + 0x2c, 0x600);
    e.mem.set_u32(first + 0x30, 0x610);
    e.mem.set_u32(this.addr() + IO_LINES, first);
    n054_menu_answer(e, ANIMATING_TEXT_FINISHED, 0);
    n054_menu_answer(e, TILE_IS_TRUE, 0);
    n054_menu_answer(e, TILE_GET_STRING, 0);
    n054_menu_stub(e, &[TILE_SET_INT]);
    n054_menu_answer_st0(e, TILE_GET_FLOAT, 0.0);
    e.register_double(TILE_PARENT, |_, _| 0u32.into_ret());
    n054_menu_real_ftol(e);
    args![this].to_vec()
}
fn prepare_n054_menu_intro_waits_when_all_lines_are_done(e: &mut Engine) -> Vec<u32> {
    let this = n054_menu_menu(e);
    n054_menu_pages(e, &[RETRY_TIME, INTRO_NEXT_TIME]);
    e.set_global(RETRY_TIME, 1000u32);
    e.set_global(INTRO_NEXT_TIME, 100u32);
    n054_menu_answer(e, GAME_TIME, 100);
    let first = e.mem.alloc(0x34);
    e.mem.set_u32(first + 0x2c, 0x600);
    e.mem.set_u32(this.addr() + IO_LINES, first);
    n054_menu_answer(e, ANIMATING_TEXT_FINISHED, 1);
    n054_menu_stub(e, &[TILE_SET_INT]);
    args![this].to_vec()
}
fn prepare_dud_removal_dots_out_a_word(e: &mut Engine) -> Vec<u32> {
    let this = menu(e);
    list_doubles(e);
    let texts = word_list(e, this, &[b"ABC", b"XYZ"]);
    e.set(this, HackingMenu::pPassword, texts[0]);
    e.set(this, HackingMenu::iWordsHave, 2);
    e.set(this, HackingMenu::iWordLength, 3);
    let positions = e.mem.alloc(8);
    e.mem.set_u32(positions, 5);

    e.mem.set_u32(positions + 4, 0xc + 2);
    e.set(this, HackingMenu::iBufferPos, positions);
    let line = e.mem.alloc(0x34);
    e.mem.set_u32(line + 0x2c, 0x600);
    e.mem.set_u32(this.addr() + IO_LINES + 4 * 5, line);
    let text = e.mem.alloc(0x20);
    e.mem.set_cstr(text, b"0xF000 ..XYZ.......");
    answer(e, TILE_GET_STRING, text);
    let mut picks = vec![0u32, 1];
    e.register_double(RANDOM_BELOW, move |_, _| picks.remove(0).into_ret());
    e.register_double(TILE_SET_STRING, |_e, _a| Ret::default());
    stub(e, &[OPERATOR_DELETE, WORD_LIST_REMOVE]);
    args![this].to_vec()
}
fn prepare_n054_flow_dud_removal_dots_out_a_word(e: &mut Engine) -> Vec<u32> {
    let this = n054_flow_menu(e);
    n054_flow_list_doubles(e);
    let texts = n054_flow_word_list(e, this, &[b"ABC", b"XYZ"]);
    e.set(this, HackingMenu::pPassword, texts[0]);
    e.set(this, HackingMenu::iWordsHave, 2);
    e.set(this, HackingMenu::iWordLength, 3);
    let positions = e.mem.alloc(8);
    e.mem.set_u32(positions, 5);

    e.mem.set_u32(positions + 4, 0xc + 2);
    e.set(this, HackingMenu::iBufferPos, positions);
    let line = e.mem.alloc(0x34);
    e.mem.set_u32(line + 0x2c, 0x600);
    e.mem.set_u32(this.addr() + IO_LINES + 4 * 5, line);
    let text = e.mem.alloc(0x20);
    e.mem.set_cstr(text, b"0xF000 ..XYZ.......");
    n054_flow_answer(e, TILE_GET_STRING, text);
    let mut picks = vec![0u32, 1];
    e.register_double(RANDOM_BELOW, move |_, _| picks.remove(0).into_ret());
    e.register_double(TILE_SET_STRING, |_e, _a| Ret::default());
    n054_flow_stub(e, &[OPERATOR_DELETE, WORD_LIST_REMOVE]);
    args![this].to_vec()
}
fn prepare_choose_back_does_nothing_without_a_menu_or_a_main_list_selection(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut r = rig(e, true);
    if stage == 0 {
        return args![].to_vec();
    }

    r.e.call(0x007d_0e40, &args![]);

    let _menu = r.menu().addr();
    r.stub(OPTIONS_LIST_HAS_SELECTION, 0);
    args![].to_vec()
}
fn prepare_choose_back_from_the_options_list_hides_it_and_chooses_settings(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut r = rig(e, true);
    let _menu = back_scene(&mut r, &[0x114], 0x20000, false);
    r.stub(START_SETTING_STRING, 0x9000);
    if stage == 0 {
        return args![].to_vec();
    }

    r.e.call(0x007d_0e40, &args![]);

    let _ = r.calls_to(MENU_FLAGS_SET);

    let mut r = rig(e, true);
    let _menu = back_scene(&mut r, &[], 0x1000, false);
    args![].to_vec()
}
fn prepare_choose_back_from_the_confirm_list(e: &mut Engine, stage: u32) -> Vec<u32> {
    let mut r = rig(e, true);
    let _menu = back_scene(&mut r, &[0xe4], 0, false);
    if stage == 0 {
        return args![].to_vec();
    }

    r.e.call(0x007d_0e40, &args![]);

    let mut r = rig(e, true);
    let _menu = back_scene(&mut r, &[0xe4], 0, true);
    args![].to_vec()
}
fn prepare_choose_back_from_the_settings_downloads_and_save_load_lists(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut r = rig(e, true);
    let _menu = back_scene(&mut r, &[0xb4], 0, false);
    if stage == 0 {
        return args![].to_vec();
    }

    r.e.call(0x007d_0e40, &args![]);

    let order = r.order();
    let _ = order.iter().position(|a| *a == FADE).unwrap();
    let _ = order
        .iter()
        .position(|a| *a == LIST_BOX_SET_ENABLED)
        .unwrap();

    let mut r = rig(e, true);
    let _menu = back_scene(&mut r, &[0x144], 0, false);
    if stage == 1 {
        return args![].to_vec();
    }

    r.e.call(0x007d_0e40, &args![]);

    let mut r = rig(e, true);
    let menu = back_scene(&mut r, &[0x174], 0, false);
    let vtable = r.vtable_slots(&[(0, 0), (0x1c, 0)]);
    r.e.mem.set_u32(menu + 0x174, vtable);
    args![].to_vec()
}
fn prepare_choose_back_from_the_main_list_closes_the_menu_unless_flag_one_is_missing(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut r = rig(e, true);
    let _ = back_scene(&mut r, &[0x84], 0, false);
    if stage == 0 {
        return args![].to_vec();
    }

    r.e.call(0x007d_0e40, &args![]);

    let mut r = rig(e, true);
    let _ = back_scene(&mut r, &[0x84], 4, false);
    r.stub(START_MENU_FLAG_1, 1);
    if stage == 1 {
        return args![].to_vec();
    }

    r.e.call(0x007d_0e40, &args![]);

    let mut r = rig(e, true);
    let _menu = back_scene(&mut r, &[0x84], 0, false);
    r.stub(START_MENU_FLAG_1, 1);
    args![].to_vec()
}
fn prepare_choose_back_with_nothing_enabled_reselects_the_main_list_unless_flag_40000(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut r = rig(e, true);
    let _ = back_scene(&mut r, &[], 0x40000, false);
    if stage == 0 {
        return args![].to_vec();
    }

    r.e.call(0x007d_0e40, &args![]);

    let mut r = rig(e, true);
    let _ = back_scene(&mut r, &[], 2, false);
    args![].to_vec()
}
fn prepare_do_click_resets_turns_pages_and_picks(e: &mut Engine, stage: u32) -> Vec<u32> {
    level_up_menu_engine(e);
    let this = level_up_menu_menu(e);
    e.mem.set_u32(this + CURR_POINTS, 3);
    if stage == 0 {
        return args![this, 6u32, 0u32].to_vec();
    }

    e.call(0x0078_5aa0, &args![this, 6u32, 0u32]);

    e.register_double(TILE_GET_FLOAT, |_, _| level_up_menu_st0(1.0));
    if stage == 1 {
        return args![this, 7u32, 0u32].to_vec();
    }

    e.call(0x0078_5aa0, &args![this, 7u32, 0u32]);

    if stage == 2 {
        return args![this, 8u32, 0u32].to_vec();
    }

    e.call(0x0078_5aa0, &args![this, 8u32, 0u32]);

    e.mem.set_u32(this + CURRENT_PAGE, 1);
    e.register_double(TILE_GET_FLOAT, |_, _| level_up_menu_st0(255.0));
    args![this, 0xcu32, 0x40u32].to_vec()
}
fn prepare_do_click_arrows_move_points_and_the_skill(e: &mut Engine, stage: u32) -> Vec<u32> {
    level_up_menu_engine(e);
    let this = level_up_menu_menu(e);
    e.mem.set_u32(this + CURR_POINTS, 2);
    e.register_double(TILE_IS_TRUE, |_, _| level_up_menu_eax(1));
    e.register_double(TILE_PARENT_0045CD60, |_, _| level_up_menu_eax(0x7400));
    e.register_double(LIST_BOX_ITEM_DATA_007E1110, |_, _| level_up_menu_eax(0x26));
    e.register_double(ACTOR_GET_CLASS, |_, _| level_up_menu_eax(0x7800));
    e.register_double(CLASS_TAGS_005A5F40, |_, _| level_up_menu_eax(1));
    let tag = e.mem.alloc(4);
    e.mem.set_u32(tag, 2);
    e.register_double(SETTING_INT, move |_, _| level_up_menu_eax(tag));
    e.register_double(TILE_GET_FLOAT, |_, a| {
        level_up_menu_st0(if a[1] == 0x107 { 4.0 } else { 0.0 })
    });
    if stage == 0 {
        return args![this, 0xeu32, 0x40u32].to_vec();
    }

    e.call(0x0078_5aa0, &args![this, 0xeu32, 0x40u32]);

    let _player = player(e);

    e.register_double(TILE_IS_TRUE, |_, _| level_up_menu_eax(0));
    args![this, 0xdu32, 0x40u32].to_vec()
}
fn prepare_idle_does_nothing_while_the_gate_byte_is_clear(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = idle_scene(&mut r);
    let gate = r.e.global::<u32>(IDLE_GATE_OBJECT);
    r.e.mem.set_u8(gate + 0x49, 0);
    args![menu].to_vec()
}
fn prepare_idle_ticks_and_frees_a_finished_child_menu(e: &mut Engine, stage: u32) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = idle_scene(&mut r);
    let vtable = r.vtable_with(0x2c, 0);
    let free = r.alloc(0x10);
    r.e.mem.set_u32(vtable, free);
    r.stub(free, 0);
    let child = r.object(vtable);
    r.e.set_global(CHILD_MENU, child);
    if stage == 0 {
        return args![menu].to_vec();
    }

    r.e.call(0x007c_f9a0, &args![menu]);

    r.stub(CHILD_MENU_DONE, 1);
    args![menu].to_vec()
}
fn prepare_idle_updates_the_loading_menu_and_starts_the_load_screen_list(
    e: &mut Engine,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = idle_scene(&mut r);
    r.e.set_global(LOADING_MENU, 0x9300u32);
    r.e.set(menu, StartMenu::uiFlags, 0x8_0000);
    r.stub(LOADING_MENU_CHECK, 1);
    args![menu].to_vec()
}
fn prepare_idle_stops_when_the_step_functions_say_so(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = idle_scene(&mut r);
    r.stub(IDLE_STEP_B, 1);
    r.e.set(menu, StartMenu::uiFlags, 0x1_0000);
    args![menu].to_vec()
}
fn prepare_idle_with_the_credits_flag_starts_the_credits_once_faded(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = idle_scene(&mut r);
    r.e.set(menu, StartMenu::uiFlags, 0x1_0000);
    r.stub(TILE_GET_FADE_FINISHED, 1);
    r.set_tile(0x3400, TRAIT_ALPHA, 0.0);
    args![menu].to_vec()
}
fn prepare_idle_closes_the_message_after_its_deadline(e: &mut Engine, stage: u32) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = idle_scene(&mut r);
    r.e.set(menu, StartMenu::uiFlags, 0x8000 | 2);
    r.e.set_global(FADE_DEADLINE, 5000u32);
    r.stub(TICK_COUNT, 4999);
    if stage == 0 {
        return args![menu].to_vec();
    }

    r.e.call(0x007c_f9a0, &args![menu]);

    r.stub(TICK_COUNT, 5000);
    args![menu].to_vec()
}
fn prepare_idle_moves_from_the_binding_message_to_its_deadline(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = idle_scene(&mut r);
    r.e.set(menu, StartMenu::uiFlags, 0x4000 | 2);
    r.stub(START_TILE_GET_MENU_BY_CLASS, 0x3e90);
    r.stub(START_TILE_GET_MENU, 0x3e91);
    r.stub(MENU_FADE_STATE, 1);
    r.stub(TICK_COUNT, 1000);
    args![menu].to_vec()
}
fn prepare_idle_abandons_the_binding_message_when_no_message_menu_exists(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = idle_scene(&mut r);
    r.e.set(menu, StartMenu::uiFlags, 0x4000 | 2);
    r.stub(MESSAGE_MENU_ACTIVE, 0);
    if stage == 0 {
        return args![menu].to_vec();
    }

    r.e.call(0x007c_f9a0, &args![menu]);

    let mut r = rig(e, false);
    let menu = idle_scene(&mut r);
    r.e.set(menu, StartMenu::uiFlags, 0x4000 | 2);
    r.stub(MESSAGE_MENU_ACTIVE, 1);
    args![menu].to_vec()
}
fn prepare_idle_skips_the_message_handling_after_the_save_load_idle_handled_it(
    e: &mut Engine,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = idle_scene(&mut r);
    r.e.set(menu, StartMenu::uiFlags, 0x4000);
    r.stub(SAVE_LOAD_IDLE, 1);
    args![menu].to_vec()
}
fn prepare_idle_applies_a_dirty_option(e: &mut Engine, stage: u32) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = idle_scene(&mut r);
    let option = user_option(&mut r, 1, 3, 1);
    r.e.mem.set_u32(option + 0x2c, 0x0eee_7000);
    r.stub(0x0eee_7000, 0);
    r.e.set(menu, StartMenu::pDirtyOption, Ptr::new(option));
    if stage == 0 {
        return args![menu].to_vec();
    }

    r.e.call(0x007c_f9a0, &args![menu]);

    let mut r = rig(e, false);
    let menu = idle_scene(&mut r);
    let option = user_option(&mut r, 1, 3, 1);
    r.e.set(menu, StartMenu::pDirtyOption, Ptr::new(option));
    args![menu].to_vec()
}
fn prepare_idle_opens_the_marketplace_once_the_message_menu_has_faded_in(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = idle_scene(&mut r);
    r.e.set(menu, StartMenu::uiFlags, 0x80_0000);
    r.stub(START_TILE_GET_MENU_BY_CLASS, 0x3e90);
    r.stub(START_TILE_GET_MENU, 0x3e91);
    r.stub(MENU_FADE_STATE, 1);
    r.stub(DLC_INSTANCE, 0xd1);
    r.with(DLC_STEP_B, |_, a| eax(a[0] + 1));
    if stage == 0 {
        return args![menu].to_vec();
    }

    r.e.call(0x007c_f9a0, &args![menu]);

    let mut r = rig(e, false);
    let menu = idle_scene(&mut r);
    r.e.set(menu, StartMenu::uiFlags, 0x80_0000);
    args![menu].to_vec()
}
fn prepare_gamepad_moves_up_a_line(e: &mut Engine, stage: u32) -> Vec<u32> {
    let this = menu(e);
    stub(e, &[INTERFACE_SINGLETON]);
    answer(e, GAMEPAD_IN_USE, 1);
    answer(e, IS_TOP_MENU_ID, 1);
    let manager = e.mem.alloc(0x100);
    e.set_global(INTERFACE_MANAGER, manager);
    e.set(this, HackingMenu::eStage, 2);
    e.set(this, HackingMenu::pOverTile, 0x1003);
    e.set(this, HackingMenu::bSuppressEntry, true);
    for i in 0..IO_LINE_COUNT {
        let line = e.mem.alloc(0x34);
        e.mem.set_u32(line + 0x2c, 0x1000 + i);
        e.mem.set_u32(this.addr() + IO_LINES + 4 * i, line);
    }
    answer(e, TILE_IS_TRUE, 1);
    e.register_double(TILE_GET_FLOAT, |_, a| Ret {
        st0: if a[1] == 0xfac {
            f64::from(a[0] & 0xf)
        } else {
            0.0
        },
        ..Ret::default()
    });
    real_ftol(e);
    if stage == 0 {
        return args![this, 1i32, 0u32].to_vec();
    }

    e.call(0x0076_7610, &args![this, 1i32, 0u32]);

    e.set(this, HackingMenu::pOverTile, 0x1000);
    if stage == 1 {
        return args![this, 1i32, 0u32].to_vec();
    }

    e.call(0x0076_7610, &args![this, 1i32, 0u32]);

    answer(e, GAMEPAD_IN_USE, 0);
    args![this, 2i32, 0u32].to_vec()
}
fn prepare_gamepad_clicks_before_the_game(e: &mut Engine) -> Vec<u32> {
    let this = menu(e);
    stub(e, &[INTERFACE_SINGLETON]);
    answer(e, GAMEPAD_IN_USE, 1);
    answer(e, IS_TOP_MENU_ID, 1);
    let manager = e.mem.alloc(0x100);
    e.set_global(INTERFACE_MANAGER, manager);
    let vtable = e.mem.alloc(0x40);
    e.mem.set_u32(this.addr(), vtable);
    e.mem.set_u32(vtable + 0xc, 0x00c0_000c);
    stub(e, &[0x00c0_000c]);
    args![this, 9i32, 0u32].to_vec()
}
fn prepare_n054_menu_gamepad_moves_up_a_line(e: &mut Engine, stage: u32) -> Vec<u32> {
    let this = n054_menu_menu(e);
    n054_menu_stub(e, &[INTERFACE_SINGLETON]);
    n054_menu_answer(e, GAMEPAD_IN_USE, 1);
    n054_menu_answer(e, IS_TOP_MENU_ID, 1);
    let manager = e.mem.alloc(0x100);
    e.set_global(INTERFACE_MANAGER, manager);
    e.set(this, HackingMenu::eStage, 2);
    e.set(this, HackingMenu::pOverTile, 0x1003);
    e.set(this, HackingMenu::bSuppressEntry, true);
    for i in 0..IO_LINE_COUNT {
        let line = e.mem.alloc(0x34);
        e.mem.set_u32(line + 0x2c, 0x1000 + i);
        e.mem.set_u32(this.addr() + IO_LINES + 4 * i, line);
    }
    n054_menu_answer(e, TILE_IS_TRUE, 1);
    e.register_double(TILE_GET_FLOAT, |_, a| Ret {
        st0: if a[1] == 0xfac {
            f64::from(a[0] & 0xf)
        } else {
            0.0
        },
        ..Ret::default()
    });
    n054_menu_real_ftol(e);
    if stage == 0 {
        return args![this, 1i32, 0u32].to_vec();
    }

    e.call(0x0076_7610, &args![this, 1i32, 0u32]);

    e.set(this, HackingMenu::pOverTile, 0x1000);
    if stage == 1 {
        return args![this, 1i32, 0u32].to_vec();
    }

    e.call(0x0076_7610, &args![this, 1i32, 0u32]);

    n054_menu_answer(e, GAMEPAD_IN_USE, 0);
    args![this, 2i32, 0u32].to_vec()
}
fn prepare_n054_menu_gamepad_clicks_before_the_game(e: &mut Engine) -> Vec<u32> {
    let this = n054_menu_menu(e);
    n054_menu_stub(e, &[INTERFACE_SINGLETON]);
    n054_menu_answer(e, GAMEPAD_IN_USE, 1);
    n054_menu_answer(e, IS_TOP_MENU_ID, 1);
    let manager = e.mem.alloc(0x100);
    e.set_global(INTERFACE_MANAGER, manager);
    let vtable = e.mem.alloc(0x40);
    e.mem.set_u32(this.addr(), vtable);
    e.mem.set_u32(vtable + 0xc, 0x00c0_000c);
    n054_menu_stub(e, &[0x00c0_000c]);
    args![this, 9i32, 0u32].to_vec()
}
fn prepare_delete_save_needs_a_highlighted_item(e: &mut Engine, stage: u32) -> Vec<u32> {
    let mut r = rig(e, false);
    if stage == 0 {
        return args![].to_vec();
    }

    r.e.call(0x007d_3620, &args![]);

    let menu = r.menu().addr();
    let vtable = r.vtable_slots(&[(4, 0)]);
    r.e.mem.set_u32(menu + 0x174, vtable);
    args![].to_vec()
}
fn prepare_delete_save_with_nothing_left_refreshes_and_clears_the_flag(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let (_menu, _vtable) = delete_scene(&mut r);
    r.stub(FN_007D8700, 0);
    r.stub(FN_007D87B0, 4);
    args![].to_vec()
}
fn prepare_delete_save_at_the_threshold_redraws_the_item_after_the_last(
    e: &mut Engine,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let (menu, _vtable) = delete_scene(&mut r);
    r.e.mem.set_f64(DOUBLE_ONE, 1.0);
    r.stub(FN_007D8700, 5);
    r.stub(FN_007D87B0, 3);
    r.stub(START_TILE_ADD_USER_TRAIT, 0x4242);
    r.stub(FN_00825C00, 0x5000);
    r.set_tile(0x5000, 0x4242, 2.0);
    r.e.set(
        Ptr::<StartMenu>::new(menu),
        StartMenu::fSaveLoadThreshold,
        2.0,
    );
    r.with(FLOAT_TO_INT, |_, a| {
        eax(f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32) as i32 as u32)
    });
    r.stub(LIST_BOX_COUNT, 2);

    r.flags(8);
    r.with(IS_AUTOSAVE, |_, a| eax(u32::from(a[0] == 0x900)));
    r.with(FN_00846B10, |_, a| eax(u32::from(a[0] == 0x901)));
    args![].to_vec()
}
fn prepare_delete_save_away_from_the_threshold_lowers_it(
    e: &mut Engine,
    start: Option<f32>,
) -> Vec<u32> {
    if let Some(start) = start {
        let mut r = rig(e, false);
        let (menu, _) = delete_scene(&mut r);
        r.e.mem.set_f64(DOUBLE_ZERO, 0.0);
        r.e.mem.set_f64(DOUBLE_ONE, 1.0);
        r.stub(FN_007D8700, 5);
        r.stub(FN_007D87B0, 3);
        r.stub(START_TILE_ADD_USER_TRAIT, 0x4242);
        r.stub(FN_00825C00, 0x5000);
        r.set_tile(0x5000, 0x4242, 2.0);
        r.e.set(
            Ptr::<StartMenu>::new(menu),
            StartMenu::fSaveLoadThreshold,
            start,
        );
        return args![].to_vec();
    }

    let mut r = rig(e, false);
    let (menu, _) = delete_scene(&mut r);
    r.e.mem.set_f64(DOUBLE_ZERO, 0.0);
    r.e.mem.set_f64(DOUBLE_ONE, 1.0);
    r.stub(FN_007D8700, 2);
    r.stub(FN_007D87B0, 3);
    r.stub(LIST_BOX_COUNT, 3);
    r.flags(8);
    r.with(IS_AUTOSAVE, |_, a| eax(u32::from(a[0] == 0x901)));
    r.e.set(
        Ptr::<StartMenu>::new(menu),
        StartMenu::fSaveLoadThreshold,
        1.0,
    );
    args![].to_vec()
}
fn prepare_gamepad_ignores_everything_unless_the_start_menu_is_on_top(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = gamepad_scene(&mut r);
    r.stub(START_IS_TOP_MENU_ID, 0);
    args![menu, 3i32, 0u32].to_vec()
}
fn prepare_gamepad_swallows_buttons_while_busy(e: &mut Engine, stage: u32) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = gamepad_scene(&mut r);
    r.e.set(menu, StartMenu::uiFlags, 0x400);
    if stage == 0 {
        return args![menu, 3i32, 0u32].to_vec();
    }

    r.e.call(0x007c_efc0, &args![menu, 3i32, 0u32]);
    r.e.set(menu, StartMenu::uiFlags, 0x8000 | 8);
    if stage == 1 {
        return args![menu, 3i32, 0u32].to_vec();
    }

    r.e.call(0x007c_efc0, &args![menu, 3i32, 0u32]);

    r.e.set(menu, StartMenu::uiFlags, 0x8000);
    args![menu, 99i32, 0u32].to_vec()
}
fn prepare_gamepad_buttons_go_to_the_loading_menu_first(e: &mut Engine, stage: u32) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = gamepad_scene(&mut r);
    r.e.set(menu, StartMenu::uiFlags, 0x8_0000);
    r.e.set_global(LOADING_MENU, 0x9300u32);
    r.stub(LOADING_MENU_HANDLER, 1);
    if stage == 0 {
        return args![menu, 1i32, 0u32].to_vec();
    }

    r.e.call(0x007c_efc0, &args![menu, 1i32, 0u32]);
    r.stub(LOADING_MENU_HANDLER, 0);
    if stage == 1 {
        return args![menu, 1i32, 0u32].to_vec();
    }

    r.e.call(0x007c_efc0, &args![menu, 1i32, 0u32]);

    r.stub(LOADING_MENU_HANDLER, 1);
    r.clear_calls();
    args![menu, 0i32, 0u32].to_vec()
}
fn prepare_gamepad_binds_the_pressed_button_in_remap_mode(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = remap_scene(&mut r);
    r.stub(BIND_CONTROL, 1);
    args![menu, 7i32, 0u32].to_vec()
}
fn prepare_gamepad_hides_the_device_label_when_the_pad_is_active(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = remap_scene(&mut r);
    r.stub(BIND_CONTROL, 1);
    r.stub(GAMEPAD_ACTIVE, 1);
    args![menu, 7i32, 0u32].to_vec()
}
fn prepare_gamepad_warns_when_the_button_cannot_be_bound(e: &mut Engine, stage: u32) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = remap_scene(&mut r);
    r.stub(BIND_CONTROL, 0);
    r.with(OPTION_TEXT, |_, a| eax(a[0] + 1));
    if stage == 0 {
        return args![menu, 7i32, 0u32].to_vec();
    }

    r.e.call(0x007c_efc0, &args![menu, 7i32, 0u32]);

    r.clear_calls();
    r.stub(START_TILE_GET_MENU_BY_CLASS, 0x6000);
    args![menu, 7i32, 0u32].to_vec()
}
fn prepare_gamepad_left_and_right_click_the_arrow_tiles(e: &mut Engine, stage: u32) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = gamepad_scene(&mut r);
    let _handler = click_handler(menu, &r);
    r.stub(LIST_BOX_IS_ENABLED, 1);
    r.with(TILE_GET_CHILD_BY_ID, |_, a| eax(0x4100 + a[1]));
    r.stub(TILE_IS_VISIBLE, 1);
    r.stub(START_TILE_IS_TRUE, 1);
    if stage == 0 {
        return args![menu, 4i32, 0u32].to_vec();
    }

    r.e.call(0x007c_efc0, &args![menu, 4i32, 0u32]);

    args![menu, 3i32, 0u32].to_vec()
}
fn prepare_gamepad_right_on_the_back_option_clicks_it_with_minus_one(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = gamepad_scene(&mut r);
    let _handler = click_handler(menu, &r);
    r.stub(LIST_BOX_IS_ENABLED, 1);

    let option = r.alloc(0x10);
    r.e.mem.set_u32(option + 8, CHOOSE_007D0C50);
    r.stub(LIST_BOX_HIGHLIGHTED_ITEM, option);
    if stage == 0 {
        return args![menu, 3i32, 0u32].to_vec();
    }

    r.e.call(0x007c_efc0, &args![menu, 3i32, 0u32]);

    r.clear_calls();
    if stage == 1 {
        return args![menu, 4i32, 0u32].to_vec();
    }

    r.e.call(0x007c_efc0, &args![menu, 4i32, 0u32]);

    r.stub(LIST_BOX_IS_ENABLED, 0);
    args![menu, 3i32, 0u32].to_vec()
}
fn prepare_gamepad_buttons_5_and_9_back_out_of_a_visible_menu(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = gamepad_scene(&mut r);
    r.e.mem.set_u32(menu.addr() + 0x4c, 0x4c00);
    r.stub(START_TILE_IS_TRUE, 1);
    r.set_tile(0x4c00, TRAIT_ALPHA, 255.0);
    let lazy = r.alloc(8);
    r.e.mem.set_u32(lazy, 0x11);
    r.e.mem.set_u32(lazy + 4, 0x22);
    r.e.set_global(LAZY_OBJECT, lazy);
    if stage == 0 {
        return args![menu, 5i32, 0u32].to_vec();
    }

    r.e.call(0x007c_efc0, &args![menu, 5i32, 0u32]);

    r.set_tile(0x4c00, TRAIT_ALPHA, 0.0);
    if stage == 1 {
        return args![menu, 9i32, 0u32].to_vec();
    }

    r.e.call(0x007c_efc0, &args![menu, 9i32, 0u32]);

    r.set_tile(0x4c00, TRAIT_ALPHA, 255.0);
    r.e.set(menu, StartMenu::uiFlags, 1);
    args![menu, 9i32, 0u32].to_vec()
}
fn prepare_gamepad_shoulder_buttons_click_the_load_and_downloads_tiles(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = gamepad_scene(&mut r);
    let handler = click_handler(menu, &r);
    r.e.mem.set_u32(menu.addr() + 0x64, 0x6400);
    r.e.mem.set_u32(menu.addr() + 0x38, 0x3800);
    r.stub(TILE_IS_VISIBLE, 1);
    r.stub(START_TILE_IS_TRUE, 1);
    if stage == 0 {
        return args![menu, 0xbi32, 0u32].to_vec();
    }

    r.e.call(0x007c_efc0, &args![menu, 0xbi32, 0u32]);

    let order = r.order();
    let _ = order
        .iter()
        .position(|a| *a == TILE_PLAY_TILE_SOUND)
        .unwrap();
    let _ = order.iter().position(|a| *a == handler).unwrap();
    if stage == 1 {
        return args![menu, 0xci32, 0u32].to_vec();
    }

    r.e.call(0x007c_efc0, &args![menu, 0xci32, 0u32]);

    r.stub(TILE_IS_VISIBLE, 0);
    args![menu, 0xbi32, 0u32].to_vec()
}
fn prepare_gamepad_triggers_ignore_other_option_types(e: &mut Engine, stage: u32) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = gamepad_scene(&mut r);
    r.stub(LIST_BOX_IS_ENABLED, 1);
    let option = user_option(&mut r, 3, 10, 1);
    r.stub(START_RT_DYNAMIC_CAST, option);
    if stage == 0 {
        return args![menu, 0x10i32, 0u32].to_vec();
    }

    r.e.call(0x007c_efc0, &args![menu, 0x10i32, 0u32]);

    r.stub(START_RT_DYNAMIC_CAST, 0);
    if stage == 1 {
        return args![menu, 0x10i32, 0u32].to_vec();
    }

    r.e.call(0x007c_efc0, &args![menu, 0x10i32, 0u32]);
    r.stub(LIST_BOX_IS_ENABLED, 0);
    if stage == 2 {
        return args![menu, 0x10i32, 0u32].to_vec();
    }

    r.e.call(0x007c_efc0, &args![menu, 0x10i32, 0u32]);
    if stage == 3 {
        return args![menu, 6i32, 0u32].to_vec();
    }

    r.e.call(0x007c_efc0, &args![menu, 6i32, 0u32]);
    args![menu, -3i32, 0u32].to_vec()
}
fn prepare_click_5_chooses_back_and_flag_400_stops_the_rest(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = click_scene(&mut r);
    r.e.set(menu, StartMenu::uiFlags, 0x400);
    args![menu, 5i32, 0x9000u32].to_vec()
}
fn prepare_click_4_confirms_the_selected_save_game(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = click_scene(&mut r);
    r.stub(SAVE_LOAD_LIST_IS_ENABLED, 1);
    args![menu, 4i32, 0u32].to_vec()
}
fn prepare_click_4_in_remap_mode_asks_for_confirmation(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = click_scene(&mut r);
    r.e.set(menu, StartMenu::uiFlags, 0x1000);
    r.with(START_SETTING_STRING, |_, a| eax(a[0] + 2));
    r.with(OPTION_TEXT, |_, a| eax(a[0] + 1));
    args![menu, 4i32, 0u32].to_vec()
}
fn prepare_click_4_otherwise_resets_every_option_to_its_default(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = click_scene(&mut r);
    args![menu, 4i32, 0u32].to_vec()
}
fn prepare_click_0xf_refreshes_the_controls_list_when_something_is_selected(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = click_scene(&mut r);
    r.with(START_OPERATOR_NEW, |e, a| eax(e.mem.alloc(a[0])));
    if stage == 0 {
        return args![menu, 0xfi32, 0u32].to_vec();
    }

    r.e.call(0x007c_e9b0, &args![menu, 0xfi32, 0u32]);

    r.stub(OPTIONS_LIST_HAS_SELECTION, 1);
    args![menu, 0xfi32, 0u32].to_vec()
}
fn prepare_click_1_opens_the_settings(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = click_scene(&mut r);
    args![menu, 1i32, 0u32].to_vec()
}
fn prepare_click_0_goes_back_from_the_save_load_page(e: &mut Engine, stage: u32) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = click_scene(&mut r);
    r.stub(INT_LIST_IS_ENABLED, 1);
    r.e.set(menu, StartMenu::uiFlags, 2);
    if stage == 0 {
        return args![menu, 0i32, 0u32].to_vec();
    }

    r.e.call(0x007c_e9b0, &args![menu, 0i32, 0u32]);
    let watched = [
        HIDE_OPTIONS_CONTAINER,
        INT_LIST_IS_ENABLED,
        FADE,
        INT_LIST_SET_ENABLED,
        LIST_BOX_SET_ENABLED,
        LIST_BOX_DESELECT_ALL,
        SAVE_LOAD_LIST_SET_ENABLED,
        0x0eee_2000 + 0x174 * 0x10,
        UPDATE_HIGHLIGHTED_SAVE_GAME_INFO,
        MENU_REFRESH_B,
    ];
    let _relevant: Vec<u32> = r
        .order()
        .into_iter()
        .filter(|a| watched.contains(a))
        .collect();

    let _kinds: Vec<u32> = r.calls_to(FADE).iter().map(|c| c[1]).collect();

    let _enables: Vec<(u32, u32)> = r
        .calls_to(LIST_BOX_SET_ENABLED)
        .iter()
        .map(|c| (c[0] - menu.addr(), c[1]))
        .collect();

    let mut r = rig(e, false);
    let menu = click_scene(&mut r);
    r.e.set(menu, StartMenu::uiFlags, 0x10_0000);
    args![menu, 0i32, 0u32].to_vec()
}
fn prepare_a_click_runs_the_choose_function_of_its_option(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = click_scene(&mut r);
    let option = r.alloc(0x10);
    r.e.mem.set_u32(option + 8, 0x0eee_7000);
    items(&mut r, &[(menu.addr() + 0xb4, 0x9000, option)]);
    args![menu, 9i32, 0x9000u32].to_vec()
}
fn prepare_a_click_on_the_confirm_list_or_back_option_keeps_the_list_enabled(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = click_scene(&mut r);
    let option = r.alloc(0x10);
    r.e.mem.set_u32(option + 8, CHOOSE_BACK);
    r.stub(CHOOSE_BACK, 0);
    items(&mut r, &[(menu.addr() + 0x84, 0x9000, option)]);
    if stage == 0 {
        return args![menu, 9i32, 0x9000u32].to_vec();
    }

    r.e.call(0x007c_e9b0, &args![menu, 9i32, 0x9000u32]);

    let mut r = rig(e, false);
    let menu = click_scene(&mut r);
    let option = r.alloc(0x10);
    r.e.mem.set_u32(option + 8, 0x0eee_7000);
    items(&mut r, &[(menu.addr() + 0xe4, 0x9000, option)]);
    if stage == 1 {
        return args![menu, 9i32, 0x9000u32].to_vec();
    }

    r.e.call(0x007c_e9b0, &args![menu, 9i32, 0x9000u32]);

    let mut r = rig(e, false);
    let menu = click_scene(&mut r);
    let option = r.alloc(0x10);
    r.e.mem.set_u32(option + 8, CHOOSE_007D0C50);
    r.stub(CHOOSE_007D0C50, 0);
    items(&mut r, &[(menu.addr() + 0x84, 0x9000, option)]);
    args![menu, 9i32, 0x9000u32].to_vec()
}
fn prepare_a_click_within_500_ticks_of_the_menu_opening_is_ignored(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = click_scene(&mut r);
    r.stub(TICK_COUNT, 1500);
    let option = r.alloc(0x10);
    r.e.mem.set_u32(option + 8, 0x0eee_7000);
    items(&mut r, &[(menu.addr() + 0xb4, 0x9000, option)]);
    if stage == 0 {
        return args![menu, 9i32, 0x9000u32].to_vec();
    }

    r.e.call(0x007c_e9b0, &args![menu, 9i32, 0x9000u32]);

    r.stub(TICK_COUNT, 5000);
    args![menu, 9i32, 0u32].to_vec()
}
fn prepare_a_click_on_a_save_game_confirms_it_unless_corrupt(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = click_scene(&mut r);
    items(&mut r, &[(menu.addr() + 0x174, 0x9000, 0x5500)]);
    if stage == 0 {
        return args![menu, 9i32, 0x9000u32].to_vec();
    }

    r.e.call(0x007c_e9b0, &args![menu, 9i32, 0x9000u32]);

    let mut r = rig(e, false);
    let menu = click_scene(&mut r);
    items(&mut r, &[(menu.addr() + 0x174, 0x9000, 0x5500)]);
    r.stub(SAVE_ENTRY_IS_CORRUPT, 1);
    if stage == 1 {
        return args![menu, 9i32, 0x9000u32].to_vec();
    }

    r.e.call(0x007c_e9b0, &args![menu, 9i32, 0x9000u32]);

    let mut r = rig(e, false);
    let menu = click_scene(&mut r);
    r.e.set(menu, StartMenu::uiFlags, 8);
    items(&mut r, &[(menu.addr() + 0x174, 0x9000, 0x5500)]);
    r.stub(SAVE_ENTRY_IS_CORRUPT, 1);
    args![menu, 9i32, 0x9000u32].to_vec()
}
fn prepare_a_click_on_an_empty_save_slot_in_load_mode_selects_it(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = click_scene(&mut r);
    r.e.set(menu, StartMenu::uiFlags, 8);
    r.with(START_SETTING_STRING, |_, a| eax(a[0] + 2));
    r.with(LIST_BOX_HAS_TILE, |_, a| eax(u32::from(a[1] == 0x9000)));
    r.stub(LIST_BOX_COUNT, 10);
    if stage == 0 {
        return args![menu, 9i32, 0x9000u32].to_vec();
    }

    r.e.call(0x007c_e9b0, &args![menu, 9i32, 0x9000u32]);

    let mut r = rig(e, false);
    let menu = click_scene(&mut r);
    r.e.set(menu, StartMenu::uiFlags, 8);
    r.with(LIST_BOX_HAS_TILE, |_, a| eax(u32::from(a[1] == 0x9000)));
    r.stub(LIST_BOX_COUNT, 1001);
    args![menu, 9i32, 0x9000u32].to_vec()
}
fn prepare_a_click_on_the_downloads_placeholder_opens_the_marketplace(e: &mut Engine) -> Vec<u32> {
    let mut r = rig(e, false);
    let menu = click_scene(&mut r);
    let downloads = menu.addr() + 0x144;
    r.with(LIST_BOX_HAS_TILE, move |_, a| {
        eax(u32::from(a[0] == downloads))
    });
    items(&mut r, &[(downloads, 0x9000, 0xffff_ffff)]);
    r.stub(DLC_GETTER, 1);
    r.with(DLC_STEP_A, |_, a| eax(a[0] + 1));
    r.with(DLC_INSTANCE, |_, _a| eax(3));
    r.with(DLC_STEP_B, |_, a| eax(a[0] + 1));
    args![menu, 9i32, 0x9000u32].to_vec()
}
fn prepare_click_in_the_pre_game_finishes_the_lines(e: &mut Engine) -> Vec<u32> {
    let this = menu(e);
    stub(e, &[INTERFACE_SINGLETON, ANIMATING_TEXT_FORCE_FINISH]);
    answer(e, GAMEPAD_IN_USE, 0);
    e.set(this, HackingMenu::eStage, 1);
    let line = e.mem.alloc(0x34);
    e.mem.set_u32(this.addr() + IO_LINES + 8, line);
    args![this, 0i32, 0u32].to_vec()
}
fn prepare_click_on_a_wrong_word_costs_a_try(e: &mut Engine) -> Vec<u32> {
    let this = menu(e);
    stub(e, &[INTERFACE_SINGLETON, ANIMATING_TEXT_FORCE_FINISH]);
    answer(e, GAMEPAD_IN_USE, 0);
    e.set(this, HackingMenu::eStage, 2);
    e.set(this, HackingMenu::iNumGuesses, 3);
    e.set(this, HackingMenu::iWordLength, 4);
    answer(e, TILE_PARENT, 0x108);
    let entry = e.mem.alloc(8);
    e.mem.set_cstr(entry, b"WORD");
    answer(e, ANIMATING_TEXT_BUFFER, entry);
    let password = e.mem.alloc(8);
    e.mem.set_cstr(password, b"WARM");
    e.set(this, HackingMenu::pPassword, password);
    e.register_double(STRLEN, |e, a| (e.mem.cstr(a[0]).len() as u32).into_ret());
    e.register_double(MIN_OF_TWO, |_, a| a[0].min(a[1]).into_ret());
    e.register_double(ISALPHA, |_, a| {
        u32::from((a[0] as u8).is_ascii_alphabetic()).into_ret()
    });
    stub(
        e,
        &[
            SOUND_HANDLE_PLAY,
            SOUND_HANDLE_PLAY_AFTER,
            VECTOR_CONSTRUCTOR_ITERATOR,
            VECTOR_DESTRUCTOR_ITERATOR,
            STRING_SPRINTF,
            SETTING_STRING,
            STRING_CONSTRUCTOR,
            STRING_DESTRUCTOR,
            ANIMATING_TEXT_RESET_BUFFER,
            TILE_SET_INT,
        ],
    );

    answer(e, WORD_AT_ZERO, 0);
    answer(e, MENU_RENDER_TEMPLATE, 0x9000);
    stub(
        e,
        &[
            TILE_SET_INT_FROM_VALUE,
            TILE_SET_STRING,
            POINTER_LIST_ADD_TAIL,
        ],
    );
    answer(e, POINTER_LIST_REMOVE_TAIL, 0);
    args![this, -1i32, 0x700u32].to_vec()
}
fn prepare_n054_menu_click_in_the_pre_game_finishes_the_lines(e: &mut Engine) -> Vec<u32> {
    let this = n054_menu_menu(e);
    n054_menu_stub(e, &[INTERFACE_SINGLETON, ANIMATING_TEXT_FORCE_FINISH]);
    n054_menu_answer(e, GAMEPAD_IN_USE, 0);
    e.set(this, HackingMenu::eStage, 1);
    let line = e.mem.alloc(0x34);
    e.mem.set_u32(this.addr() + IO_LINES + 8, line);
    args![this, 0i32, 0u32].to_vec()
}
fn prepare_n054_menu_click_on_a_wrong_word_costs_a_try(e: &mut Engine) -> Vec<u32> {
    let this = n054_menu_menu(e);
    n054_menu_stub(e, &[INTERFACE_SINGLETON, ANIMATING_TEXT_FORCE_FINISH]);
    n054_menu_answer(e, GAMEPAD_IN_USE, 0);
    e.set(this, HackingMenu::eStage, 2);
    e.set(this, HackingMenu::iNumGuesses, 3);
    e.set(this, HackingMenu::iWordLength, 4);
    n054_menu_answer(e, TILE_PARENT, 0x108);
    let entry = e.mem.alloc(8);
    e.mem.set_cstr(entry, b"WORD");
    n054_menu_answer(e, ANIMATING_TEXT_BUFFER, entry);
    let password = e.mem.alloc(8);
    e.mem.set_cstr(password, b"WARM");
    e.set(this, HackingMenu::pPassword, password);
    e.register_double(STRLEN, |e, a| (e.mem.cstr(a[0]).len() as u32).into_ret());
    e.register_double(MIN_OF_TWO, |_, a| a[0].min(a[1]).into_ret());
    e.register_double(ISALPHA, |_, a| {
        u32::from((a[0] as u8).is_ascii_alphabetic()).into_ret()
    });
    n054_menu_stub(
        e,
        &[
            SOUND_HANDLE_PLAY,
            SOUND_HANDLE_PLAY_AFTER,
            VECTOR_CONSTRUCTOR_ITERATOR,
            VECTOR_DESTRUCTOR_ITERATOR,
            STRING_SPRINTF,
            SETTING_STRING,
            STRING_CONSTRUCTOR,
            STRING_DESTRUCTOR,
            ANIMATING_TEXT_RESET_BUFFER,
            TILE_SET_INT,
        ],
    );

    n054_menu_answer(e, WORD_AT_ZERO, 0);
    n054_menu_answer(e, MENU_RENDER_TEMPLATE, 0x9000);
    n054_menu_stub(
        e,
        &[
            TILE_SET_INT_FROM_VALUE,
            TILE_SET_STRING,
            POINTER_LIST_ADD_TAIL,
        ],
    );
    n054_menu_answer(e, POINTER_LIST_REMOVE_TAIL, 0);
    args![this, -1i32, 0x700u32].to_vec()
}
fn prepare_hover_picks_the_word_and_sets_the_highlight(e: &mut Engine, stage: u32) -> Vec<u32> {
    let this = menu(e);
    list_doubles(e);
    pages(
        e,
        &[ROWS_PER_COLUMN, CHARACTERS_PER_ROW, ONE_DOUBLE, ZERO_DOUBLE],
    );
    e.mem.set_f64(ROWS_PER_COLUMN, 17.0);
    e.mem.set_f64(CHARACTERS_PER_ROW, 12.0);
    e.mem.set_f64(ONE_DOUBLE, 1.0);
    e.mem.set_f64(ZERO_DOUBLE, 0.0);
    let texts = word_list(e, this, &[b"CAT"]);
    e.set(this, HackingMenu::iWordsHave, 1);
    e.set(this, HackingMenu::iWordLength, 3);
    let positions = e.mem.alloc(4);
    e.mem.set_u32(positions, 2);
    e.set(this, HackingMenu::iBufferPos, positions);
    e.set(this, HackingMenu::iLastOffset, -1);
    let manager = e.mem.alloc(0x100);
    e.set_global(INTERFACE_MANAGER, manager);
    e.mem.set_u32(manager + 0xcc, 0x700);

    answer(e, GAMEPAD_IN_USE, 1);
    stub(e, &[INTERFACE_SINGLETON]);
    e.set(this, HackingMenu::iCursorX, 3 * 17);
    answer_st0(e, TILE_SCREEN_X, 0.0);
    let line_text = e.mem.alloc(0x20);
    e.mem.set_cstr(line_text, b"0xF000 ..CAT.......");
    answer(e, TILE_GET_STRING, line_text);
    e.register_double(TILE_GET_FLOAT, |_, a| Ret {
        st0: match a[1] {
            0xfb1 => 400.0,
            0xfa1 => 10.0,
            0xfa2 => 20.0,
            _ => 0.0,
        },
        ..Ret::default()
    });
    real_ftol(e);

    e.register_double(TEST_TARGET_00700270, |_, _| 1u32.into_ret());
    e.register_double(ISALPHA, |_, a| {
        u32::from((a[0] as u8).is_ascii_alphabetic()).into_ret()
    });
    stub(
        e,
        &[
            MEMSET,
            ANIMATING_TEXT_RESET_BUFFER,
            SOUND_LIST_CLEAR,
            AUDIO_MANAGER,
            GET_SOUND_HANDLE_BY_NAME,
            SOUND_LIST_ADD,
            SOUND_HANDLE_PLAY_AFTER,
            SOUND_HANDLE_PLAY,
            SOUND_HANDLE_DESTRUCTOR,
            TILE_SET_STRING,
            TILE_SET_INT,
        ],
    );
    answer(e, WORD_AT_0X10, 20);
    pages(e, &[SOUNDS_TO_PLAY, TYPING_SOUND_SCALE]);
    e.mem.set_f64(TYPING_SOUND_SCALE, 1.5);
    stub(e, &[SOUND_HANDLE_RELEASE, TILE_SET_FLOAT]);
    e.register_double(ANIMATING_TEXT_RESET_BUFFER, |_e, _a| Ret::default());
    answer(e, SOUND_LIST_NEXT, 0);
    e.set(this, HackingMenu::iCursorX, 9 * 17);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0076_9b50, &args![this]);

    let _ = texts;

    args![this].to_vec()
}
fn prepare_n054_flow_hover_picks_the_word_and_sets_the_highlight(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let this = n054_flow_menu(e);
    n054_flow_list_doubles(e);
    n054_flow_pages(
        e,
        &[ROWS_PER_COLUMN, CHARACTERS_PER_ROW, ONE_DOUBLE, ZERO_DOUBLE],
    );
    e.mem.set_f64(ROWS_PER_COLUMN, 17.0);
    e.mem.set_f64(CHARACTERS_PER_ROW, 12.0);
    e.mem.set_f64(ONE_DOUBLE, 1.0);
    e.mem.set_f64(ZERO_DOUBLE, 0.0);
    let texts = n054_flow_word_list(e, this, &[b"CAT"]);
    e.set(this, HackingMenu::iWordsHave, 1);
    e.set(this, HackingMenu::iWordLength, 3);
    let positions = e.mem.alloc(4);
    e.mem.set_u32(positions, 2);
    e.set(this, HackingMenu::iBufferPos, positions);
    e.set(this, HackingMenu::iLastOffset, -1);
    let manager = e.mem.alloc(0x100);
    e.set_global(INTERFACE_MANAGER, manager);
    e.mem.set_u32(manager + 0xcc, 0x700);

    n054_flow_answer(e, GAMEPAD_IN_USE, 1);
    n054_flow_stub(e, &[INTERFACE_SINGLETON]);
    e.set(this, HackingMenu::iCursorX, 3 * 17);
    n054_flow_answer_st0(e, TILE_SCREEN_X, 0.0);
    let line_text = e.mem.alloc(0x20);
    e.mem.set_cstr(line_text, b"0xF000 ..CAT.......");
    n054_flow_answer(e, TILE_GET_STRING, line_text);
    e.register_double(TILE_GET_FLOAT, |_, a| Ret {
        st0: match a[1] {
            0xfb1 => 400.0,
            0xfa1 => 10.0,
            0xfa2 => 20.0,
            _ => 0.0,
        },
        ..Ret::default()
    });
    n054_flow_real_ftol(e);

    e.register_double(TEST_TARGET_00700270, |_, _| 1u32.into_ret());
    e.register_double(ISALPHA, |_, a| {
        u32::from((a[0] as u8).is_ascii_alphabetic()).into_ret()
    });
    n054_flow_stub(
        e,
        &[
            MEMSET,
            ANIMATING_TEXT_RESET_BUFFER,
            SOUND_LIST_CLEAR,
            AUDIO_MANAGER,
            GET_SOUND_HANDLE_BY_NAME,
            SOUND_LIST_ADD,
            SOUND_HANDLE_PLAY_AFTER,
            SOUND_HANDLE_PLAY,
            SOUND_HANDLE_DESTRUCTOR,
            TILE_SET_STRING,
            TILE_SET_INT,
        ],
    );
    n054_flow_answer(e, WORD_AT_0X10, 20);
    n054_flow_pages(e, &[SOUNDS_TO_PLAY, TYPING_SOUND_SCALE]);
    e.mem.set_f64(TYPING_SOUND_SCALE, 1.5);
    n054_flow_stub(e, &[SOUND_HANDLE_RELEASE, TILE_SET_FLOAT]);
    e.register_double(ANIMATING_TEXT_RESET_BUFFER, |_e, _a| Ret::default());
    n054_flow_answer(e, SOUND_LIST_NEXT, 0);
    e.set(this, HackingMenu::iCursorX, 9 * 17);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0076_9b50, &args![this]);

    let _ = texts;

    args![this].to_vec()
}

#[test]
fn selection_accepts_keyboard_control() {
    Diff::new(entry!(0x007d_03a0, menu_selection::accepts_keyboard_control(u32) -> bool))
        .inputs(&[Input::Of(&[
            0u32,
            1u32,
            2u32,
            3u32,
            4u32,
            5u32,
            6u32,
            7u32,
            8u32,
            9u32,
            10u32,
            11u32,
            12u32,
            13u32,
            14u32,
            15u32,
            16u32,
            17u32,
            18u32,
            19u32,
            20u32,
            21u32,
            22u32,
            23u32,
            24u32,
            25u32,
            26u32,
            27u32,
            28u32,
            29u32,
            30u32,
            31u32,
            32u32,
            33u32,
            34u32,
            35u32,
            36u32,
            37u32,
            38u32,
            39u32,
            2147483648u32,
            4294967295u32,
        ])])
        .max_calls(4096)
        .setup(|_, c: &Case| args![c.word(0)].to_vec())
        .run()
        .assert_same();
}

#[test]
fn selection_has_advancement_tiles() {
    Diff::new(entry!(0x0078_5190, menu_selection::has_advancement_tiles(Ptr) -> bool))
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_has_all_tiles_needs_the_ten(e, 0),
            1 => prepare_has_all_tiles_needs_the_ten(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn selection_find_help_page() {
    Diff::new(entry!(0x007d_09c0, menu_selection::find_help_page(Ptr, u32) -> u32))
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_the_help_table_search_finds_the_menu_class_or_29(e, 0),
            1 => prepare_the_help_table_search_finds_the_menu_class_or_29(e, 1),
            2 => prepare_the_help_table_search_finds_the_menu_class_or_29(e, 2),
            3 => prepare_the_help_table_search_finds_the_menu_class_or_29(e, 3),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn selection_destroy_word_list() {
    Diff::new(entry!(0x0076_b2a0, menu_selection::destroy_word_list(Ptr)))
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_word_list_destructor_frees_words_then_the_list(e))
        .run()
        .assert_same();
}

#[test]
fn selection_is_perk_selected() {
    Diff::new(entry!(
        0x0078_77a0,
        menu_selection::is_perk_selected(Ptr<ListBox>, u32) -> bool
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_is_perk_selected_and_007878d0_count_selected_tiles(e, 0),
        1 => prepare_is_perk_selected_and_007878d0_count_selected_tiles(e, 1),
        2 => prepare_is_perk_selected_and_007878d0_count_selected_tiles(e, 2),
        3 => prepare_is_perk_selected_and_007878d0_count_selected_tiles(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_start_create_inner() {
    Diff::new(entry!(
        0x007c_baf0,
        menu_selection::start_create_inner(Ptr<StartMenu>, u8, u8)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
    ])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_create_inner_sets_the_flags_and_initialises_the_six_lists(e),
        1 => prepare_create_inner_main_menu_look_sets_vats_off_and_the_alpha(e),
        2 => prepare_create_inner_main_menu_look_hides_the_alpha_over_the_top_menu(e),
        3 => prepare_create_inner_in_game_look_fades_and_hides_the_menus_underneath(e),
        4 => prepare_create_inner_logs_a_missing_background_model(e),
        5 => prepare_create_inner_adds_the_options_its_modes_allow(e),
        6 => prepare_create_inner_main_menu_modes_use_bit_one(e),
        7 => prepare_create_inner_greys_options_that_cannot_run(e),
        8 => prepare_create_inner_builds_the_save_path_without_a_save_manager(e),
        9 => prepare_create_inner_asks_the_save_manager_for_the_path_when_there_is_one(e),
        10 => prepare_create_inner_labels_and_counts(e),
        11 => prepare_create_inner_adapts_to_the_screen(e, 0),
        12 => prepare_create_inner_adapts_to_the_screen(e, 1),
        13 => prepare_create_inner_plays_the_credits_music_when_the_setting_is_nonzero(e, 0),
        14 => prepare_create_inner_plays_the_credits_music_when_the_setting_is_nonzero(e, 1),
        15 => prepare_create_inner_closes_with_the_pause_mode_the_dialog_pause_and_the_hooks(e),
        16 => prepare_create_inner_uses_the_pause_menu_mode_without_the_xui(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_check_terminal_tiles() {
    Diff::new(entry!(
        0x0076_6a50,
        menu_selection::check_terminal_tiles(Ptr<HackingMenu>, Ptr) -> bool
    ))
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_tile_check_reports_the_missing_index(e, 0),
        1 => prepare_tile_check_reports_the_missing_index(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_list_box_bgs_perk_is_enabled() {
    Diff::new(entry!(
        0x0078_7b70,
        menu_selection::list_box_bgs_perk_is_enabled(Ptr<ListBox>) -> bool
    ))
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_is_enabled_asks_the_container_once_the_static_is_set(e, 0),
        1 => prepare_is_enabled_asks_the_container_once_the_static_is_set(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_advancement_perk_update_func() {
    Diff::new(entry!(
        0x0078_6240,
        menu_selection::advancement_perk_update_func(u32, u32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_perk_update_cuts_entries_at_the_limits(e, 0),
        1 => prepare_perk_update_cuts_entries_at_the_limits(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_write_hex_address() {
    Diff::new(entry!(
        0x0076_8970,
        menu_selection::write_hex_address(Ptr, u16, Ptr)
    ))
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_hexadecimal_address(e))
    .run()
    .assert_same();
}

#[test]
fn selection_terminal_prepare() {
    Diff::new(entry!(
        0x0076_8070,
        menu_selection::terminal_prepare(Ptr<HackingMenu>, u32)
    ))
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_prepare_closes_without_the_word_file(e),
        1 => prepare_n054_menu_prepare_closes_without_the_word_file(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_construct_grid() {
    Diff::new(entry!(0x0076_8810, menu_selection::construct_grid(Ptr, u32) -> Ptr))
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_grid_construct_copy_and_destroy(e, 0),
            1 => prepare_permuted_grid_takes_the_ordered_cells(e, 0),
            2 => prepare_grid_measure_counts_the_rounds(e, 0),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn selection_set_perk_text_alpha() {
    Diff::new(entry!(
        0x0078_64e0,
        menu_selection::set_perk_text_alpha(u32, u32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_text_alpha_follows_the_perk_conditions(e, 0),
        1 => prepare_text_alpha_follows_the_perk_conditions(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_list_box_bgs_perk_num_unfiltered() {
    Diff::new(entry!(
        0x0078_79f0,
        menu_selection::list_box_bgs_perk_num_unfiltered(Ptr<ListBox>) -> i32
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_num_unfiltered_subtracts_the_filtered_count(e, 2.9),
        1 => prepare_num_unfiltered_subtracts_the_filtered_count(e, 9.5),
        2 => prepare_num_unfiltered_subtracts_the_filtered_count(e, f64::NAN),
        3 => prepare_num_unfiltered_subtracts_the_filtered_count(e, f64::from(i32::MAX) + 1.0),
        4 => prepare_num_unfiltered_subtracts_the_filtered_count(e, 2.0_f64.powi(63)),
        5 => prepare_num_unfiltered_subtracts_the_filtered_count(e, 2.0_f64.powi(32) + 3.75),
        6 => prepare_num_unfiltered_subtracts_the_filtered_count(e, -2.9),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_count_row_positions() {
    Diff::new(entry!(0x0076_ae90, menu_selection::count_row_positions(Ptr) -> u8))
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_row_positions_and_largest_count(e))
        .run()
        .assert_same();
}

#[test]
fn selection_list_box_bgs_perk_get_highlight_target() {
    Diff::new(entry!(
        0x0078_7260,
        menu_selection::list_box_bgs_perk_get_highlight_target(Ptr<ListBox>, u32) -> u32
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_highlight_target_steps_over_disabled_items(e, 0),
        1 => prepare_highlight_target_steps_over_disabled_items(e, 1),
        2 => prepare_highlight_target_steps_over_disabled_items(e, 2),
        3 => prepare_highlight_target_steps_over_disabled_items(e, 3),
        4 => prepare_highlight_target_steps_over_disabled_items(e, 4),
        5 => prepare_highlight_target_scrolls_a_page(e, 0),
        6 => prepare_highlight_target_scrolls_a_page(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_terminal_make_password_file() {
    Diff::new(entry!(
        0x0076_8aa0,
        menu_selection::terminal_make_password_file(Ptr<HackingMenu>)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_password_file_without_words_stops_after_the_header(e),
        1 => prepare_n054_menu_password_file_without_words_stops_after_the_header(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_copy_grid() {
    Diff::new(entry!(0x0076_b0c0, menu_selection::copy_grid(Ptr, Ptr) -> Ptr))
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_grid_construct_copy_and_destroy(e, 1))
        .run()
        .assert_same();
}

#[test]
fn selection_hide_menu_models() {
    Diff::new(entry!(0x007d_0bf0, menu_selection::hide_menu_models()))
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_hide_models_sets_the_byte_on_both_models_and_calls_the_manager(e))
        .run()
        .assert_same();
}

#[test]
fn selection_terminal_find_tile() {
    Diff::new(entry!(
        0x0076_7bb0,
        menu_selection::terminal_find_tile(Ptr<HackingMenu>, u32, u32) -> u32
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_find_tile_matches_line_and_column(e, 0),
        1 => prepare_find_tile_matches_line_and_column(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_list_box_get_at() {
    Diff::new(entry!(
        0x007a_6fa0,
        menu_selection::list_box_get_at(Ptr<ListBox>, u32, u8) -> Ptr
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_get_at_by_position_walks_the_nodes(e, 0),
        1 => prepare_get_at_by_position_walks_the_nodes(e, 1),
        2 => prepare_get_at_by_position_walks_the_nodes(e, 2),
        3 => prepare_get_at_by_list_index_compares_the_tiles_trait(e, 0),
        4 => prepare_get_at_by_list_index_compares_the_tiles_trait(e, 1),
        5 => prepare_get_at_by_list_index_compares_the_tiles_trait(e, 2),
        6 => prepare_get_at_by_list_index_compares_the_tiles_trait(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_list_box_bgs_perk_synchronize() {
    Diff::new(entry!(
        0x0078_7aa0,
        menu_selection::list_box_bgs_perk_synchronize(Ptr<ListBox>)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_synchronize_numbers_the_unfiltered_items(e))
    .run()
    .assert_same();
}

#[test]
fn selection_change_perk_selection() {
    Diff::new(entry!(
        0x0078_7c40,
        menu_selection::change_perk_selection(Ptr<ListBox>, u32, u32) -> bool
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_change_perk_selection_changes_the_selection_by_mode(e, 0),
        1 => prepare_change_perk_selection_changes_the_selection_by_mode(e, 1),
        2 => prepare_change_perk_selection_changes_the_selection_by_mode(e, 2),
        3 => prepare_change_perk_selection_changes_the_selection_by_mode(e, 3),
        4 => prepare_change_perk_selection_changes_the_selection_by_mode(e, 4),
        5 => prepare_change_perk_selection_changes_the_selection_by_mode(e, 5),
        6 => prepare_change_perk_selection_changes_the_selection_by_mode(e, 6),
        7 => prepare_change_perk_selection_changes_the_selection_by_mode(e, 7),
        8 => prepare_change_perk_selection_changes_the_selection_by_mode(e, 8),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_advancement_do_gamepad() {
    Diff::new(entry!(0x0078_5ed0, menu_selection::advancement_do_gamepad(Ptr, u32, u32) -> u8))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_do_gamepad_clicks_arrows_perks_and_back(e, 0),
            1 => prepare_do_gamepad_clicks_arrows_perks_and_back(e, 1),
            2 => prepare_do_gamepad_clicks_arrows_perks_and_back(e, 2),
            3 => prepare_do_gamepad_clicks_arrows_perks_and_back(e, 3),
            4 => prepare_do_gamepad_clicks_arrows_perks_and_back(e, 4),
            5 => prepare_do_gamepad_clicks_arrows_perks_and_back(e, 5),
            6 => prepare_do_gamepad_clicks_arrows_perks_and_back(e, 6),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn selection_permute_grid() {
    Diff::new(entry!(0x0076_af90, menu_selection::permute_grid(Ptr, Ptr, Ptr, u8) -> Ptr))
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_permuted_grid_takes_the_ordered_cells(e, 1))
        .run()
        .assert_same();
}

#[test]
fn selection_advancement_create() {
    Diff::new(entry!(0x0078_4c80, menu_selection::advancement_create() -> u32))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_create_builds_the_menu_with_its_perks(e, 0),
            1 => prepare_create_builds_the_menu_with_its_perks(e, 1),
            2 => prepare_create_builds_the_menu_with_its_perks(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn selection_terminal_scroll_log() {
    Diff::new(entry!(
        0x0076_7ef0,
        menu_selection::terminal_scroll_log(Ptr<HackingMenu>, u32, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_scroll_log_moves_old_lines_and_adds_new_ones(e))
    .run()
    .assert_same();
}

#[test]
fn selection_terminal_get_char_hit() {
    Diff::new(entry!(
        0x0076_9700,
        menu_selection::terminal_get_char_hit(Ptr<HackingMenu>) -> i32
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_char_hit_from_the_gamepad_cursor(e, 0),
        1 => prepare_char_hit_from_the_gamepad_cursor(e, 1),
        2 => prepare_char_hit_from_the_gamepad_cursor(e, 2),
        3 => prepare_char_hit_from_the_gamepad_cursor(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_update_range_slider() {
    Diff::new(entry!(
        0x007d_19c0,
        menu_selection::update_range_slider(Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_range_slider_between_two_settings_and_a_float_sink(e, 0),
        1 => prepare_range_slider_between_two_settings_and_a_float_sink(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_list_box_bgs_perk_remove_all() {
    Diff::new(entry!(
        0x0078_6f90,
        menu_selection::list_box_bgs_perk_remove_all(Ptr<ListBox>)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_remove_all_deletes_every_item_and_resets(e))
    .run()
    .assert_same();
}

#[test]
fn selection_compare_perks() {
    Diff::new(entry!(0x0078_65d0, menu_selection::compare_perks(u32, u32) -> i32))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_perk_compare_orders_alpha_level_then_text(e, 0),
            1 => prepare_perk_compare_orders_alpha_level_then_text(e, 1),
            2 => prepare_perk_compare_orders_alpha_level_then_text(e, 2),
            3 => prepare_perk_compare_orders_alpha_level_then_text(e, 3),
            4 => prepare_perk_compare_orders_alpha_level_then_text(e, 4),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn selection_advancement_update_point_counter() {
    Diff::new(entry!(
        0x0078_5990,
        menu_selection::advancement_update_point_counter(Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_update_point_counter_shows_what_is_left(e, 0),
        1 => prepare_update_point_counter_shows_what_is_left(e, 1),
        2 => prepare_update_point_counter_shows_what_is_left(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_terminal_do_shutdown() {
    Diff::new(entry!(
        0x0076_a3f0,
        menu_selection::terminal_do_shutdown(Ptr<HackingMenu>)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_shutdown_scrolls_and_finishes(e))
    .run()
    .assert_same();
}

#[test]
fn selection_start_choose_main_menu() {
    Diff::new(entry!(
        0x007d_0a70,
        menu_selection::start_choose_main_menu()
    ))
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_choose_main_menu_tears_down_the_game_state(e),
        1 => prepare_choose_main_menu_without_menu_or_dlc_object_skips_those_steps(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_list_box_scroll_to_highlight() {
    Diff::new(entry!(
        0x007a_5e70,
        menu_selection::list_box_scroll_to_highlight(Ptr<ListBox>)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_scroll_to_highlight_does_nothing_without_the_three_tiles(e, 0),
        1 => prepare_scroll_to_highlight_does_nothing_without_the_three_tiles(e, 1),
        2 => prepare_scroll_to_highlight_does_nothing_without_the_three_tiles(e, 2),
        3 => prepare_scroll_to_highlight_leaves_a_visible_item_alone(e),
        4 => prepare_scroll_to_highlight_steps_down_until_the_item_is_visible(e),
        5 => prepare_scroll_to_highlight_steps_up_for_an_item_above_the_area(e),
        6 => prepare_scroll_to_highlight_reports_a_scrollbar_that_does_not_move(e),
        7 => prepare_scroll_to_highlight_stops_for_a_negative_list_index(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_load_selected_save() {
    Diff::new(entry!(0x007d_3470, menu_selection::load_selected_save()))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_load_selected_save_needs_a_menu_with_a_save_game(e, 0),
            1 => prepare_load_selected_save_needs_a_menu_with_a_save_game(e, 1),
            2 => prepare_load_selected_save_closes_the_menu_or_backs_out(e, 0),
            3 => prepare_load_selected_save_closes_the_menu_or_backs_out(e, 1),
            4 => prepare_load_selected_save_closes_the_menu_or_backs_out(e, 2),
            5 => prepare_load_selected_save_tells_the_texture_owner_when_the_names_match(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn selection_start_create_menu_elements() {
    Diff::new(entry!(
        0x007c_c6e0,
        menu_selection::start_create_menu_elements()
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_create_menu_elements_builds_the_23_options_and_34_user_options(e),
        1 => prepare_create_menu_elements_passes_the_value_strings_in_reverse(e),
        2 => prepare_create_menu_elements_stores_a_null_option_when_the_allocation_fails(e),
        3 => prepare_create_menu_elements_fills_the_two_strings_only_when_the_first_is_empty(e, 0),
        4 => prepare_create_menu_elements_fills_the_two_strings_only_when_the_first_is_empty(e, 1),
        5 => prepare_create_menu_elements_clears_the_old_options_first(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_advancement_set_current_page() {
    Diff::new(entry!(
        0x0078_5830,
        menu_selection::advancement_set_current_page(Ptr, i32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_set_current_page_sets_the_traits_or_closes(e, 0),
        1 => prepare_set_current_page_sets_the_traits_or_closes(e, 1),
        2 => prepare_set_current_page_sets_the_traits_or_closes(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_terminal_update_scrolling_cursor() {
    Diff::new(entry!(
        0x0076_ac10,
        menu_selection::terminal_update_scrolling_cursor(Ptr<HackingMenu>, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_scrolling_cursor_sits_after_the_line(e, 0),
        1 => prepare_scrolling_cursor_sits_after_the_line(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_advancement_apply_perk_effects() {
    Diff::new(entry!(
        0x0078_67a0,
        menu_selection::advancement_apply_perk_effects(Ptr, u32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_apply_perk_effects_rebuilds_the_effect_list(e),
        1 => prepare_apply_perk_effects_without_an_entry_only_updates(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_terminal_flash_cursor() {
    Diff::new(entry!(
        0x0076_a9d0,
        menu_selection::terminal_flash_cursor(Ptr<HackingMenu>)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_flash_cursor_toggles_the_visibility(e, 0),
        1 => prepare_flash_cursor_toggles_the_visibility(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_measure_grid() {
    Diff::new(entry!(
        0x0076_9520,
        menu_selection::measure_grid(Ptr<HackingMenu>, Ptr) -> u32
    ))
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_grid_measure_counts_the_rounds(e, 1),
        1 => prepare_grid_measure_counts_the_rounds(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_populate_keyboard_controls() {
    Diff::new(entry!(
        0x007d_01b0,
        menu_selection::populate_keyboard_controls(Ptr<StartMenu>)
    ))
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_controls_list_for_the_keyboard_has_the_accepted_controls(e),
        1 => prepare_controls_list_for_the_gamepad_has_its_own_eleven_and_no_device_label(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_terminal_destructor() {
    Diff::new(entry!(
        0x0076_58e0,
        menu_selection::terminal_destructor(Ptr<HackingMenu>)
    ))
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_scalar_deleting_destructor_tears_down_and_frees(e))
    .run()
    .assert_same();
}

#[test]
fn selection_start_close() {
    Diff::new(entry!(0x007c_e7a0, menu_selection::start_close(u8)))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_close_resets_the_pipboy_colours_when_the_pipboy_is_rendered(e, 0),
            1 => prepare_close_resets_the_pipboy_colours_when_the_pipboy_is_rendered(e, 1),
            2 => prepare_close_waits_while_a_control_is_being_remapped(e),
            3 => prepare_close_fades_the_menu_out_and_restores_the_hidden_tiles(e),
            4 => {
                prepare_close_with_the_remap_flag_deletes_the_list_items_and_passes_the_argument(e)
            }
            5 => prepare_close_leaves_the_menu_alone_with_flag_4_but_still_redraws(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn selection_list_box_bgs_perk_restore_list_state() {
    Diff::new(entry!(
        0x0078_7600,
        menu_selection::list_box_bgs_perk_restore_list_state(Ptr<ListBox>, u8)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_restore_list_state_focuses_and_scrolls_to_the_saved_item(e, 0),
        1 => prepare_restore_list_state_focuses_and_scrolls_to_the_saved_item(e, 1),
        2 => prepare_restore_list_state_focuses_and_scrolls_to_the_saved_item(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_restore_skill_focus() {
    Diff::new(entry!(
        0x0078_6a50,
        menu_selection::restore_skill_focus(Ptr<ListBox>, u8)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_restore_skill_list_state_focuses_the_saved_item(e, 0),
        1 => prepare_restore_skill_list_state_focuses_the_saved_item(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_terminal_create() {
    Diff::new(entry!(0x0076_5b80, menu_selection::terminal_create(u32) -> u32))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_create_for_a_locked_out_terminal_finishes_at_once(e, 0),
            1 => prepare_create_for_a_locked_out_terminal_finishes_at_once(e, 1),
            2 => prepare_n054_menu_create_for_a_locked_out_terminal_finishes_at_once(e, 0),
            3 => prepare_n054_menu_create_for_a_locked_out_terminal_finishes_at_once(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn selection_list_box_bgs_perk_set_total_list_height() {
    Diff::new(entry!(
        0x0078_80a0,
        menu_selection::list_box_bgs_perk_set_total_list_height(Ptr<ListBox>)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_set_total_list_height_counts_scroll_steps(e, 0),
        1 => prepare_set_total_list_height_counts_scroll_steps(e, 1),
        2 => prepare_set_total_list_height_counts_scroll_steps(e, 2),
        3 => prepare_set_total_list_height_counts_scroll_steps(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_list_box_init_tile_position() {
    Diff::new(entry!(
        0x0072_69d0,
        menu_selection::list_box_init_tile_position(Ptr<ListBox>, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_init_tile_position_uses_the_tiles_own_height(e),
        1 => prepare_init_tile_position_measures_the_text_child_when_the_height_is_zero(e),
        2 => prepare_init_tile_position_without_a_text_child_leaves_the_height_zero(e),
        3 => prepare_init_tile_position_uses_the_largest_float_for_a_nonpositive_wrap_width(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_start_choose_help() {
    Diff::new(entry!(0x007d_0770, menu_selection::start_choose_help()))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_help_opens_the_tutorial_of_the_menu_below_the_start_menu(e),
            1 => prepare_help_uses_the_gamepad_companion_form(e),
            2 => prepare_help_skips_a_tutorial_the_companion_does_not_list(e, 0),
            3 => prepare_help_skips_a_tutorial_the_companion_does_not_list(e, 1),
            4 => prepare_help_stops_at_the_start_menu_itself_and_ignores_unknown_menus(e, 0),
            5 => prepare_help_stops_at_the_start_menu_itself_and_ignores_unknown_menus(e, 1),
            6 => prepare_help_entry_one_picks_the_first_visible_of_four_menus(e, 0),
            7 => prepare_help_entry_one_picks_the_first_visible_of_four_menus(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn selection_list_box_bgs_perk_update_highlight_box_pos() {
    Diff::new(entry!(
        0x0078_7d80,
        menu_selection::list_box_bgs_perk_update_highlight_box_pos(Ptr<ListBox>)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_update_highlight_box_pos_follows_the_highlighted_tile(e, 0),
        1 => prepare_update_highlight_box_pos_follows_the_highlighted_tile(e, 1),
        2 => prepare_update_highlight_box_pos_follows_the_highlighted_tile(e, 2),
        3 => prepare_update_highlight_box_pos_follows_the_highlighted_tile(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_set_key_label() {
    Diff::new(entry!(0x007c_fe40, menu_selection::set_key_label(Ptr, Ptr)))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_key_label_without_a_start_menu_does_nothing(e),
            1 => prepare_key_label_of_an_unbound_control_is_empty(e),
            2 => prepare_key_label_of_a_keyboard_key_is_its_name(e, 0),
            3 => prepare_key_label_of_a_keyboard_key_is_its_name(e, 1),
            4 => prepare_key_label_of_a_keyboard_key_is_its_name(e, 2),
            5 => prepare_key_label_of_a_mouse_button_is_its_name(e, 0),
            6 => prepare_key_label_of_a_mouse_button_is_its_name(e, 1),
            7 => prepare_key_label_of_the_third_device_is_numbered_or_named(e, 0),
            8 => prepare_key_label_of_the_third_device_is_numbered_or_named(e, 1),
            9 => prepare_key_label_of_the_third_device_is_numbered_or_named(e, 2),
            10 => prepare_key_label_of_a_gamepad_button_is_a_glow_button_picture(e),
            11 => prepare_key_label_for_an_unknown_device_is_the_number(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn selection_construct_terminal_io() {
    Diff::new(entry!(0x0076_b300, menu_selection::construct_terminal_io(Ptr, u32, u32, u32, i32, u8) -> Ptr))

       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_terminal_line_with_a_prompt(e),
1=>prepare_terminal_line_without_a_prompt_or_a_menu(e, 0),
2=>prepare_terminal_line_without_a_prompt_or_a_menu(e, 1),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn selection_list_box_bgs_perk_add_item() {
    Diff::new(entry!(
        0x0078_6cf0,
        menu_selection::list_box_bgs_perk_add_item(Ptr<ListBox>, u32, u32, u32, u32) -> u32
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_add_item_needs_a_container_and_a_template(e, 0),
        1 => prepare_add_item_needs_a_container_and_a_template(e, 1),
        2 => prepare_add_item_appends_and_sizes_the_container(e),
        3 => prepare_add_item_inserts_sorted_with_a_compare_function(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_start_confirm_new_game() {
    Diff::new(entry!(
        0x007d_32b0,
        menu_selection::start_confirm_new_game()
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_confirm_new_game_starts_the_quest(e))
    .run()
    .assert_same();
}

#[test]
fn selection_terminal_do_idle() {
    Diff::new(entry!(
        0x0076_7c90,
        menu_selection::terminal_do_idle(Ptr<HackingMenu>)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_idle_types_the_first_unfinished_line(e, 0),
        1 => prepare_idle_types_the_first_unfinished_line(e, 1),
        2 => prepare_idle_starts_the_game_when_all_lines_are_done(e),
        3 => prepare_idle_when_finished_waits_for_the_access_time(e),
        4 => prepare_n054_menu_idle_types_the_first_unfinished_line(e, 0),
        5 => prepare_n054_menu_idle_types_the_first_unfinished_line(e, 1),
        6 => prepare_n054_menu_idle_starts_the_game_when_all_lines_are_done(e),
        7 => prepare_n054_menu_idle_when_finished_waits_for_the_access_time(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_advancement_init_lists() {
    Diff::new(entry!(
        0x0078_5540,
        menu_selection::advancement_init_lists(Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_init_lists_fills_both_lists(e))
    .run()
    .assert_same();
}

#[test]
fn selection_terminal_do_intro() {
    Diff::new(entry!(
        0x0076_9830,
        menu_selection::terminal_do_intro(Ptr<HackingMenu>)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_intro_shows_a_prompt_first(e),
        1 => prepare_intro_waits_when_all_lines_are_done(e),
        2 => prepare_n054_menu_intro_shows_a_prompt_first(e),
        3 => prepare_n054_menu_intro_waits_when_all_lines_are_done(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_remove_dud() {
    Diff::new(entry!(
        0x0076_a730,
        menu_selection::remove_dud(Ptr<HackingMenu>)
    ))
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_dud_removal_dots_out_a_word(e),
        1 => prepare_n054_flow_dud_removal_dots_out_a_word(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_start_choose_back() {
    Diff::new(entry!(0x007d_0e40, menu_selection::start_choose_back()))
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_choose_back_does_nothing_without_a_menu_or_a_main_list_selection(e, 0),
            1 => prepare_choose_back_does_nothing_without_a_menu_or_a_main_list_selection(e, 1),
            2 => prepare_choose_back_from_the_options_list_hides_it_and_chooses_settings(e, 0),
            3 => prepare_choose_back_from_the_options_list_hides_it_and_chooses_settings(e, 1),
            4 => prepare_choose_back_from_the_confirm_list(e, 0),
            5 => prepare_choose_back_from_the_confirm_list(e, 1),
            6 => prepare_choose_back_from_the_settings_downloads_and_save_load_lists(e, 0),
            7 => prepare_choose_back_from_the_settings_downloads_and_save_load_lists(e, 1),
            8 => prepare_choose_back_from_the_settings_downloads_and_save_load_lists(e, 2),
            9 => prepare_choose_back_from_the_main_list_closes_the_menu_unless_flag_one_is_missing(
                e, 0,
            ),
            10 => {
                prepare_choose_back_from_the_main_list_closes_the_menu_unless_flag_one_is_missing(
                    e, 1,
                )
            }
            11 => {
                prepare_choose_back_from_the_main_list_closes_the_menu_unless_flag_one_is_missing(
                    e, 2,
                )
            }
            12 => {
                prepare_choose_back_with_nothing_enabled_reselects_the_main_list_unless_flag_40000(
                    e, 0,
                )
            }
            13 => {
                prepare_choose_back_with_nothing_enabled_reselects_the_main_list_unless_flag_40000(
                    e, 1,
                )
            }
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn selection_advancement_do_click() {
    Diff::new(entry!(
        0x0078_5aa0,
        menu_selection::advancement_do_click(Ptr, u32, u32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_do_click_resets_turns_pages_and_picks(e, 0),
        1 => prepare_do_click_resets_turns_pages_and_picks(e, 1),
        2 => prepare_do_click_resets_turns_pages_and_picks(e, 2),
        3 => prepare_do_click_resets_turns_pages_and_picks(e, 3),
        4 => prepare_do_click_arrows_move_points_and_the_skill(e, 0),
        5 => prepare_do_click_arrows_move_points_and_the_skill(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_start_do_idle() {
    Diff::new(entry!(
        0x007c_f9a0,
        menu_selection::start_do_idle(Ptr<StartMenu>)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
    ])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_idle_does_nothing_while_the_gate_byte_is_clear(e),
        1 => prepare_idle_ticks_and_frees_a_finished_child_menu(e, 0),
        2 => prepare_idle_ticks_and_frees_a_finished_child_menu(e, 1),
        3 => prepare_idle_updates_the_loading_menu_and_starts_the_load_screen_list(e),
        4 => prepare_idle_stops_when_the_step_functions_say_so(e),
        5 => prepare_idle_with_the_credits_flag_starts_the_credits_once_faded(e),
        6 => prepare_idle_closes_the_message_after_its_deadline(e, 0),
        7 => prepare_idle_closes_the_message_after_its_deadline(e, 1),
        8 => prepare_idle_moves_from_the_binding_message_to_its_deadline(e),
        9 => prepare_idle_abandons_the_binding_message_when_no_message_menu_exists(e, 0),
        10 => prepare_idle_abandons_the_binding_message_when_no_message_menu_exists(e, 1),
        11 => prepare_idle_skips_the_message_handling_after_the_save_load_idle_handled_it(e),
        12 => prepare_idle_applies_a_dirty_option(e, 0),
        13 => prepare_idle_applies_a_dirty_option(e, 1),
        14 => prepare_idle_opens_the_marketplace_once_the_message_menu_has_faded_in(e, 0),
        15 => prepare_idle_opens_the_marketplace_once_the_message_menu_has_faded_in(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_terminal_do_gamepad() {
    Diff::new(entry!(
        0x0076_7610,
        menu_selection::terminal_do_gamepad(Ptr<HackingMenu>, i32, u32) -> bool
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_gamepad_moves_up_a_line(e, 0),
        1 => prepare_gamepad_moves_up_a_line(e, 1),
        2 => prepare_gamepad_moves_up_a_line(e, 2),
        3 => prepare_gamepad_clicks_before_the_game(e),
        4 => prepare_n054_menu_gamepad_moves_up_a_line(e, 0),
        5 => prepare_n054_menu_gamepad_moves_up_a_line(e, 1),
        6 => prepare_n054_menu_gamepad_moves_up_a_line(e, 2),
        7 => prepare_n054_menu_gamepad_clicks_before_the_game(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_delete_highlighted_save() {
    Diff::new(entry!(
        0x007d_3620,
        menu_selection::delete_highlighted_save()
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_delete_save_needs_a_highlighted_item(e, 0),
        1 => prepare_delete_save_needs_a_highlighted_item(e, 1),
        2 => prepare_delete_save_with_nothing_left_refreshes_and_clears_the_flag(e),
        3 => prepare_delete_save_at_the_threshold_redraws_the_item_after_the_last(e),
        4 => prepare_delete_save_away_from_the_threshold_lowers_it(e, None),
        5 => prepare_delete_save_away_from_the_threshold_lowers_it(e, Some(3.0)),
        6 => prepare_delete_save_away_from_the_threshold_lowers_it(e, Some(0.0)),
        7 => prepare_delete_save_away_from_the_threshold_lowers_it(e, Some(f32::NAN)),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_start_do_gamepad() {
    Diff::new(entry!(
        0x007c_efc0,
        menu_selection::start_do_gamepad(Ptr<StartMenu>, i32, u32) -> bool
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26,
    ])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_gamepad_ignores_everything_unless_the_start_menu_is_on_top(e),
        1 => prepare_gamepad_swallows_buttons_while_busy(e, 0),
        2 => prepare_gamepad_swallows_buttons_while_busy(e, 1),
        3 => prepare_gamepad_swallows_buttons_while_busy(e, 2),
        4 => prepare_gamepad_buttons_go_to_the_loading_menu_first(e, 0),
        5 => prepare_gamepad_buttons_go_to_the_loading_menu_first(e, 1),
        6 => prepare_gamepad_buttons_go_to_the_loading_menu_first(e, 2),
        7 => prepare_gamepad_binds_the_pressed_button_in_remap_mode(e),
        8 => prepare_gamepad_hides_the_device_label_when_the_pad_is_active(e),
        9 => prepare_gamepad_warns_when_the_button_cannot_be_bound(e, 0),
        10 => prepare_gamepad_warns_when_the_button_cannot_be_bound(e, 1),
        11 => prepare_gamepad_left_and_right_click_the_arrow_tiles(e, 0),
        12 => prepare_gamepad_left_and_right_click_the_arrow_tiles(e, 1),
        13 => prepare_gamepad_right_on_the_back_option_clicks_it_with_minus_one(e, 0),
        14 => prepare_gamepad_right_on_the_back_option_clicks_it_with_minus_one(e, 1),
        15 => prepare_gamepad_right_on_the_back_option_clicks_it_with_minus_one(e, 2),
        16 => prepare_gamepad_buttons_5_and_9_back_out_of_a_visible_menu(e, 0),
        17 => prepare_gamepad_buttons_5_and_9_back_out_of_a_visible_menu(e, 1),
        18 => prepare_gamepad_buttons_5_and_9_back_out_of_a_visible_menu(e, 2),
        19 => prepare_gamepad_shoulder_buttons_click_the_load_and_downloads_tiles(e, 0),
        20 => prepare_gamepad_shoulder_buttons_click_the_load_and_downloads_tiles(e, 1),
        21 => prepare_gamepad_shoulder_buttons_click_the_load_and_downloads_tiles(e, 2),
        22 => prepare_gamepad_triggers_ignore_other_option_types(e, 0),
        23 => prepare_gamepad_triggers_ignore_other_option_types(e, 1),
        24 => prepare_gamepad_triggers_ignore_other_option_types(e, 2),
        25 => prepare_gamepad_triggers_ignore_other_option_types(e, 3),
        26 => prepare_gamepad_triggers_ignore_other_option_types(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_start_do_click() {
    Diff::new(entry!(
        0x007c_e9b0,
        menu_selection::start_do_click(Ptr<StartMenu>, i32, Ptr)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
    ])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_click_5_chooses_back_and_flag_400_stops_the_rest(e),
        1 => prepare_click_4_confirms_the_selected_save_game(e),
        2 => prepare_click_4_in_remap_mode_asks_for_confirmation(e),
        3 => prepare_click_4_otherwise_resets_every_option_to_its_default(e),
        4 => prepare_click_0xf_refreshes_the_controls_list_when_something_is_selected(e, 0),
        5 => prepare_click_0xf_refreshes_the_controls_list_when_something_is_selected(e, 1),
        6 => prepare_click_1_opens_the_settings(e),
        7 => prepare_click_0_goes_back_from_the_save_load_page(e, 0),
        8 => prepare_click_0_goes_back_from_the_save_load_page(e, 1),
        9 => prepare_a_click_runs_the_choose_function_of_its_option(e),
        10 => prepare_a_click_on_the_confirm_list_or_back_option_keeps_the_list_enabled(e, 0),
        11 => prepare_a_click_on_the_confirm_list_or_back_option_keeps_the_list_enabled(e, 1),
        12 => prepare_a_click_on_the_confirm_list_or_back_option_keeps_the_list_enabled(e, 2),
        13 => prepare_a_click_within_500_ticks_of_the_menu_opening_is_ignored(e, 0),
        14 => prepare_a_click_within_500_ticks_of_the_menu_opening_is_ignored(e, 1),
        15 => prepare_a_click_on_a_save_game_confirms_it_unless_corrupt(e, 0),
        16 => prepare_a_click_on_a_save_game_confirms_it_unless_corrupt(e, 1),
        17 => prepare_a_click_on_a_save_game_confirms_it_unless_corrupt(e, 2),
        18 => prepare_a_click_on_an_empty_save_slot_in_load_mode_selects_it(e, 0),
        19 => prepare_a_click_on_an_empty_save_slot_in_load_mode_selects_it(e, 1),
        20 => prepare_a_click_on_the_downloads_placeholder_opens_the_marketplace(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_terminal_do_click() {
    Diff::new(entry!(
        0x0076_6b80,
        menu_selection::terminal_do_click(Ptr<HackingMenu>, i32, u32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_click_in_the_pre_game_finishes_the_lines(e),
        1 => prepare_click_on_a_wrong_word_costs_a_try(e),
        2 => prepare_n054_menu_click_in_the_pre_game_finishes_the_lines(e),
        3 => prepare_n054_menu_click_on_a_wrong_word_costs_a_try(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn selection_highlight_hovered_word() {
    Diff::new(entry!(
        0x0076_9b50,
        menu_selection::highlight_hovered_word(Ptr<HackingMenu>)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_hover_picks_the_word_and_sets_the_highlight(e, 0),
        1 => prepare_hover_picks_the_word_and_sets_the_highlight(e, 1),
        2 => prepare_n054_flow_hover_picks_the_word_and_sets_the_highlight(e, 0),
        3 => prepare_n054_flow_hover_picks_the_word_and_sets_the_highlight(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

mod option_callbacks {
    use super::*;
    use engine_typed::interface::INTERFACE;

    fn select(e: &mut Engine, c: &Case) -> Vec<u32> {
        e.map(0x011d_a000, 0x1000);
        e.mem.set_u32(0x011d_ac70, c.word(0) & 1);
        e.mem.set_u32(0x011d_ac6c, 4200);
        e.register(0x00a0_0940, |_, _| 4200u32.into_ret());
        e.register(0x0070_0320, |_, _| Ret::default());
        e.register(0x007d_42b0, |_, _| Ret::default());
        if c.word(0) != 0 {
            let menu = e.mem.alloc(0x240);
            e.mem.set_u32(menu + 0x50, 0x1234);
            e.mem.set_u32(menu + 0x64, 0x5678);
            e.mem.set_u32(START_MENU, menu);
        }
        vec![]
    }

    fn slider(e: &mut Engine, c: &Case) -> Vec<u32> {
        for page in [
            0x011d_a000,
            0x011c_7000,
            0x011f_9000,
            0x011f_6000,
            0x0101_1000,
            0x0102_9000,
        ] {
            e.map(page, 0x1000);
        }
        e.mem.set_f64(0x0101_1588, 0.5);
        e.mem.set_f64(0x0102_90b8, 0.6);
        for address in [0x011c_7294, 0x011c_72ac, 0x011c_7440] {
            e.mem.set_f32(address + 4, -2.5);
        }
        for address in [0x011c_71b8, 0x011c_74ec, 0x011c_71d0] {
            e.mem.set_f32(address + 4, 7.5);
        }
        for address in [0x011c_7568, 0x011c_7740, 0x011c_7598] {
            e.mem.set_f32(address + 4, 2.5);
        }
        for address in [0x011c_7278, 0x011c_744c, 0x011c_7494] {
            e.mem.set_f32(address + 4, 5.0);
        }
        for address in [0x011c_7400, 0x011c_76b4, 0x011c_7634] {
            e.mem.set_f32(address + 4, 0.75);
        }
        if c.word(0) != 0 {
            let menu = e.mem.alloc(0x200);
            e.mem.set_u32(START_MENU, menu);
            if c.word(0) == 2 {
                e.mem.set_u32(menu + 0x1a8, 0x20);
            }
        }
        e.register(MENU_FLAGS_TEST, |e, a| {
            ((e.mem.u32(a[0] + 0x1a8) & a[1]) != 0).into_ret()
        });
        e.register(FLOAT_SLOT, |_, a| (a[0] + 4).into_ret());
        e.register(SLIDER_STEP, |_, a| f32::from_bits(a[0]).round().into_ret());
        e.register(FLOAT_TO_INT, |_, a| {
            (f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)) as i32).into_ret()
        });
        e.register(0x0045_3a70, |_, _| 0x9000u32.into_ret());
        e.register(0x004e_d780, |e, a| {
            e.mem.set_u32(a[0] + 4, a[1]);
            a[0].into_ret()
        });
        e.register(FLOAT_AT_OBJECT, |e, a| e.mem.f32(a[0] + 4).into_ret());
        for i in 0..6 {
            e.mem.set_f32(0x011f_6e18 + i * 12, 0.375);
            e.register(0x00ad_79f0 + i * 0x30, |_, _| 0.625f32.into_ret());
            e.register(0x00ad_7b10 + i * 0x30, |_, _| Ret::default());
        }
        if c.word(0) == 3 {
            return vec![0];
        }
        let option = e.mem.alloc(0x24);
        e.mem.set_u32(option + 0x14, c.word(1));
        e.mem.set_u32(option + 0x20, 9);
        vec![option]
    }
    #[test]
    fn options_mode_08() {
        Diff::new(entry!(0x007d_0d40, menu_selection::options_mode_08()))
            .family_with_doubles(&INTERFACE)
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(select)
            .run()
            .assert_same();
    }
    #[test]
    fn options_mode_10() {
        Diff::new(entry!(0x007d_0d70, menu_selection::options_mode_10()))
            .family_with_doubles(&INTERFACE)
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(select)
            .run()
            .assert_same();
    }
    #[test]
    fn options_mode_20() {
        Diff::new(entry!(0x007d_0dc0, menu_selection::options_mode_20()))
            .family_with_doubles(&INTERFACE)
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(select)
            .run()
            .assert_same();
    }
    #[test]
    fn options_mode_40() {
        Diff::new(entry!(0x007d_0df0, menu_selection::options_mode_40()))
            .family_with_doubles(&INTERFACE)
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(select)
            .run()
            .assert_same();
    }
    #[test]
    fn range_7568() {
        Diff::new(entry!(0x007d_20f0, menu_selection::range_7568(Ptr)))
            .family_with_doubles(&INTERFACE)
            .control_words(ROUNDING_BY_THREAD)
            .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 3, 8, u32::MAX])])
            .setup(slider)
            .run()
            .assert_same();
    }
    #[test]
    fn range_7740() {
        Diff::new(entry!(0x007d_2250, menu_selection::range_7740(Ptr)))
            .family_with_doubles(&INTERFACE)
            .control_words(ROUNDING_BY_THREAD)
            .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 3, 8, u32::MAX])])
            .setup(slider)
            .run()
            .assert_same();
    }
    #[test]
    fn range_7598() {
        Diff::new(entry!(0x007d_23b0, menu_selection::range_7598(Ptr)))
            .family_with_doubles(&INTERFACE)
            .control_words(ROUNDING_BY_THREAD)
            .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 3, 8, u32::MAX])])
            .setup(slider)
            .run()
            .assert_same();
    }
    #[test]
    fn volume_6e14() {
        Diff::new(entry!(0x007d_2790, menu_selection::volume_6e14(Ptr)))
            .family_with_doubles(&INTERFACE)
            .control_words(ROUNDING_BY_THREAD)
            .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 3, 8, u32::MAX])])
            .setup(slider)
            .run()
            .assert_same();
    }
    #[test]
    fn volume_6e20() {
        Diff::new(entry!(0x007d_28b0, menu_selection::volume_6e20(Ptr)))
            .family_with_doubles(&INTERFACE)
            .control_words(ROUNDING_BY_THREAD)
            .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 3, 8, u32::MAX])])
            .setup(slider)
            .run()
            .assert_same();
    }
    #[test]
    fn volume_6e44() {
        Diff::new(entry!(0x007d_29d0, menu_selection::volume_6e44(Ptr)))
            .family_with_doubles(&INTERFACE)
            .control_words(ROUNDING_BY_THREAD)
            .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 3, 8, u32::MAX])])
            .setup(slider)
            .run()
            .assert_same();
    }
    #[test]
    fn volume_6e2c() {
        Diff::new(entry!(0x007d_2af0, menu_selection::volume_6e2c(Ptr)))
            .family_with_doubles(&INTERFACE)
            .control_words(ROUNDING_BY_THREAD)
            .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 3, 8, u32::MAX])])
            .setup(slider)
            .run()
            .assert_same();
    }
    #[test]
    fn volume_6e38() {
        Diff::new(entry!(0x007d_2c10, menu_selection::volume_6e38(Ptr)))
            .family_with_doubles(&INTERFACE)
            .control_words(ROUNDING_BY_THREAD)
            .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 3, 8, u32::MAX])])
            .setup(slider)
            .run()
            .assert_same();
    }
    #[test]
    fn radio_volume() {
        Diff::new(entry!(0x007d_2d30, menu_selection::radio_volume(Ptr)))
            .family_with_doubles(&INTERFACE)
            .control_words(ROUNDING_BY_THREAD)
            .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 3, 8, u32::MAX])])
            .setup(slider)
            .run()
            .assert_same();
    }
}
