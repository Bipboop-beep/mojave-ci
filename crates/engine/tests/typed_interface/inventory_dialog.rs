use engine_core::abi::RetVal;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::{args, entry, Engine, Ptr, Ret};
use engine_typed::interface::inventory_dialog;
use inventory_dialog::{ContainerMenu, DialogMenu, InventoryMenu, ListBox};

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const ACTOR: u32 = 0x0049_3bb0;
const ACTOR_ALWAYS_SHOW_SUBTITLES: u32 = 0x008c_1bc0;
const ACTOR_END_INTERRUPT_PACKAGE: u32 = 0x0088_1680;
const ACTOR_GET_CURRENT_WEAPON: u32 = 0x008a_1710;
const ACTOR_PROCESS: u32 = 0x008d_8520;
const ACTOR_SET_IRON_SIGHTS: u32 = 0x008b_b650;
const ACTOR_STOP_MOVING: u32 = 0x008b_3ab0;
const ACTOR_VOICE_SOUND: u32 = 0x0093_3150;
const ADD_USER_TRAIT: u32 = 0x00a0_0940;
const ADVANCE: u32 = 0x0042_f5a0;
const ALIGNMENT_FOR_KARMA: u32 = 0x0047_e040;
const ALLOCATE: u32 = 0x0040_1000;
const ALWAYS_SHOW_SUBTITLES: u32 = 0x008c_1bc0;
const ANIMATING_TEXT_CONSTRUCT: u32 = 0x0075_9eb0;
const ANIMATING_TEXT_DELAY: u32 = 0x0044_edb0;
const ANIMATING_TEXT_FORCE_FINISH: u32 = 0x0070_0110;
const ANIMATING_TEXT_SET: u32 = 0x0072_6db0;
const ANIMATING_TEXT_SET_UP: u32 = 0x006f_fe80;
const ANIMATING_TEXT_SHOWN: u32 = 0x0059_bb30;
const ANIMATING_TEXT_TEXT: u32 = 0x0045_8b50;
const ANIMATING_TEXT_TILE: u32 = 0x0070_01f0;
const ANIMATING_TEXT_UPDATE: u32 = 0x006f_fea0;
const APPEND: u32 = 0x0040_6d50;
const APPEND_BOUNDED: u32 = 0x0040_6d50;
const AUDIO_INSTANCE: u32 = 0x0045_3a70;
const AUDIO_MANAGER: u32 = 0x00ad_9060;
const AUDIO_SOUND_BY_NAME: u32 = 0x00ad_7550;
const BLINK_TIME: u32 = 0x011d_93c8;
const BS_AUDIO_ENTER_DIALOGUE: u32 = 0x00ad_85a0;
const BS_AUDIO_EXIT_DIALOGUE: u32 = 0x00ad_8650;
const BS_AUDIO_INSTANCE: u32 = 0x0045_3a70;
const CALCULATE_STRING_DIMENSIONS: u32 = 0x00a1_b020;
const COLOR_CONSTRUCT: u32 = 0x0041_4430;
const COLOR_GET: u32 = 0x0071_9060;
const COLOR_MANAGER: u32 = 0x0071_8b60;
const COLOR_SET: u32 = 0x0071_90e0;
const COMPARE_TEXT: u32 = 0x0040_8b20;
const CONDITIONS: u32 = 0x0050_0940;
const CONDITION_DATA: u32 = 0x0041_3f40;
const CONDITION_IS_TRUE: u32 = 0x0068_0c30;
const CONDITION_VALUE: u32 = 0x0068_1490;
const CONTAINER: u32 = 0xc8;
const CONTAINER_MENU: u32 = 0x011d_93f8;
const CONTROL_PRESSED: u32 = 0x00a2_3a50;
const CONTROL_STATE: u32 = 0x00a2_4660;
const COPY: u32 = 0x0040_6d30;
const COPY_BOUNDED: u32 = 0x0040_6d30;
const COUNTDOWN: u32 = 0x011d_951c;
const CURRENT_ITEM: u32 = 0x011d_93fc;
const CURRENT_TIME: u32 = 0x0045_7fe0;
const CURRENT_VALUE_TRAIT: u32 = 0x011d_9504;
const DEBUG_MESSAGE: u32 = 0x005b_5e40;
const DEPTH_STACKING_A: u32 = 0x0107_04f0;
const DEPTH_STACKING_B: u32 = 0x0107_04e8;
const DIALOGUE_ITEM_CONSTRUCT: u32 = 0x0083_c520;
const DIALOGUE_ITEM_CURRENT_RESPONSE: u32 = 0x0083_c820;
const DIALOGUE_ITEM_DESTRUCT: u32 = 0x0083_c670;
const DIALOGUE_ITEM_FIRST_RESPONSE: u32 = 0x0083_c7b0;
const DIALOG_ALLOCATE: u32 = 0x0040_1000;
const DIALOG_FTOL2: u32 = 0x00ec_62c0;
const DIALOG_LIST_APPEND: u32 = 0x0090_5820;
const DIALOG_MENU_RENDER_TEMPLATE: u32 = 0x00a1_ddb0;
const DIALOG_NODE_DELETE: u32 = 0x0047_02f0;
const DIALOG_NODE_SET_NEXT: u32 = 0x006e_cd40;
const DIALOG_TILE_ADD_NEEDS_UPDATE: u32 = 0x00a0_7530;
const DIALOG_TILE_GET_CHILD_BY_NAME: u32 = 0x00a0_3da0;
const DIALOG_TILE_GET_FLOAT: u32 = 0x00a0_11b0;
const DIALOG_TILE_GET_MENU: u32 = 0x00a0_3c90;
const DIALOG_TILE_GET_VALUE: u32 = 0x00a0_0f30;
const DIALOG_TILE_GET_VALUE_Q: u32 = 0x00a0_0e90;
const DIALOG_TILE_IS_TRUE: u32 = 0x00a0_1230;
const DIALOG_TILE_SET_FLOAT: u32 = 0x00a0_12d0;
const DIALOG_TILE_SET_INT: u32 = 0x0070_0320;
const DIALOG_TILE_SET_STRING: u32 = 0x00a0_1350;
const DIALOG_VALUE_ADD_ACTION_TILE: u32 = 0x00a0_9130;
const DIALOG_VALUE_CALCULATE: u32 = 0x00a0_9410;
const DIALOG_VALUE_CLEAR_ACTIONS: u32 = 0x00a0_9200;
const DIALOG_ZERO_DOUBLE: u32 = 0x0101_2060;
const DISABLED_VALUE: u32 = 0x0102_e430;
const DOF: u32 = 0x0063_f790;
const DOF_TRIGGER: u32 = 0x0052_a150;
const DROP_POSITION: u32 = 0x011f_426c;
const EH_VECTOR_CONSTRUCTOR: u32 = 0x00ec_782f;
const EH_VECTOR_DESTRUCTOR: u32 = 0x00ec_5fce;
const EXTERNAL: &[u32] = &[
    INTERFACE_IS_TOP_MENU_ID,
    WORD_AT_4,
    TILE_IS_TRUE,
    TOPICS_GET_CURRENT_TOPIC,
    TOPIC_GET_CURRENT_RESPONSE,
    TOPICS_FIRST_TOPIC,
    TOPICS_NEXT_TOPIC,
    MENU_START_FADE_OUT,
    LIST_SORT_LIST_SORT,
    TILE_GET_FLOAT,
    TEXT_TO_TRAIT,
    SCROLL_ROUND,
    FTOL2,
    ADD_USER_TRAIT,
    NODE_SELF,
    FREE,
    LIST_DESTRUCT,
    LIST_BOX_UNREGISTER,
    LIST_BOX_REGISTER,
    LIST_BOX_HAS_FLAG,
    LIST_BOX_BELONGS_TO,
    TILE_SET_FLOAT,
    TILE_GET_VALUE,
    TILE_SET_INT,
    TILE_FIND_BY_NAME,
    TILE_GET_CHILD_BY_NAME,
    TILE_ADD_NEEDS_UPDATE,
    TILE_FLAG_GETTER,
    TILE_FLAG_SETTER,
    NODE_SET_NEXT,
    NODE_DELETE,
    ITEM_DATA_DELETE,
    VALUE_CLEAR_ACTIONS,
    VALUE_ADD_ACTION_TILE,
    VALUE_ADD_ACTION_FLOAT,
    VALUE_CALCULATE,
    ROUND_FLOAT,
    LIST_BOX_COUNT,
    INT_PAIR,
    INIT_TILE_POSITION,
];
const EXTRA_GET_COUNT: u32 = 0x0041_8770;
const EXTRA_GET_ITEM_DROPPER: u32 = 0x0041_de00;
const EXTRA_GET_PACKAGE: u32 = 0x0041_cb10;
const EXTRA_LIST: u32 = 0x005d_43c0;
const EXTRA_OWNER: u32 = 0x0041_8660;
const FIRST_WORD: u32 = 0x0055_9450;
const FIRST_WORD_ADDRESS: u32 = 0x0068_15c0;
const FIVE_HUNDRED_DOUBLE: u32 = 0x0103_01a8;
const NEIGHBOUR_CHECK: u32 = 0x005d_4a40;
const TOPIC_BIT_0: u32 = 0x0061_9df0;
const IN_DIALOG_FLAG: u32 = 0x011d_9514;
const DIALOGUE_MENU_BYTE: u32 = 0x011d_cfa4;
const FLAG_HOLDER: u32 = 0x011d_8a80;
const FLOAT_PAIR: u32 = 0x0040_ebd0;
const FLOAT_TO_INT: u32 = 0x0040_6d90;
const FONT_MANAGER: u32 = 0x005b_d5b0;
const FONT_MANAGER_FONT: u32 = 0x005b_d5c0;
const FONT_PREP_TEXT: u32 = 0x00a1_2fb0;
const FOREIGN: &[u32] = &[
    IS_TOP_MENU,
    LIST_SAVE_STATE,
    LIST_RESTORE_STATE,
    LIST_COUNT,
    INTERFACE_SINGLETON,
    WHEEL_DIRECTION,
    FIRST_WORD,
    FIRST_WORD_ADDRESS,
    EXTRA_GET_ITEM_DROPPER,
    FORM_FLAG_800,
    FORM_FLAG_20,
    LIST_ITEM_TILE,
    GET_FLOAT_TRAIT,
    WORD_AT_FOUR,
    ITEM_OBJECT,
    GET_CLAMPED_ACTOR_VALUE,
    PICKPOCKET_CHANCE,
    RANDOM,
    RANDOM_UNSIGNED,
    MISC_STAT_INCREMENT,
    PLAYER_CAUGHT,
    SETTING_STRING,
    SHOW_MESSAGE,
    REFERENCE_BASE_DATA,
    ALIGNMENT_FOR_KARMA,
    SETTING_FLOAT_ADDRESS,
    REWARD_KARMA,
    ITEM_GET_VALUE,
    FLOAT_TO_INT,
    REFERENCE_OWNER,
    EXTRA_OWNER,
    EXTRA_GET_COUNT,
    RT_DYNAMIC_CAST,
    TOPIC_GET_MATCHING_INFO,
    INFO_QUEST,
    DIALOGUE_ITEM_CONSTRUCT,
    DIALOGUE_ITEM_DESTRUCT,
    DIALOGUE_ITEM_FIRST_RESPONSE,
    DIALOGUE_ITEM_CURRENT_RESPONSE,
    FORM_OF,
    VALUE_STRING,
    ACTOR_VOICE_SOUND,
    SOUND_HANDLE_ASSIGN,
    SOUND_HANDLE_DESTRUCTOR,
    SOUND_HANDLE_FADE_OUT,
    MATRIX_COLUMNS,
    PROCEDURE_TYPE,
    EFFECTITEM_QUERY_OFFSET,
    DATA_HANDLER_FIRST_WORLD_SPACE,
    STRING_COPY_CONSTRUCT,
    SUBTITLES_STRING,
    ALWAYS_SHOW_SUBTITLES,
    TILE_FIND_CHILD,
    SET_STRING_TRAIT,
    SOUND_HANDLE_GET_DURATION,
    STRLEN,
    CURRENT_TIME,
    STRING_DESTROY,
];
const FORMAT: u32 = 0x0040_6d00;
const FORM_OF: u32 = 0x007a_f430;
const FORM_FLAG_20: u32 = 0x0044_0d80;
const FORM_FLAG_800: u32 = 0x0044_0da0;
const FORM_TYPE: u32 = 0x0040_1170;
const FRAME_SECONDS: u32 = 0x0084_d030;
const FREE: u32 = 0x0040_1030;
const FTOL: u32 = 0x00ec_62c0;
const FTOL2: u32 = 0x00ec_62c0;
const FULL_HEALTH: u32 = 0x0101_7a40;
const GAMEPAD_IN_USE: u32 = 0x004b_71d0;
const GET_CLAMPED_ACTOR_VALUE: u32 = 0x0066_ef20;
const GET_FLOAT_TRAIT: u32 = 0x00a0_11b0;
const GET_INVENTORY_CHANGES: u32 = 0x004b_f220;
const GET_ITEM_GROUP: u32 = 0x004d_4b00;
const GET_PIPBOY: u32 = 0x0070_5990;
const GET_PROCESS: u32 = 0x008d_8520;
const GET_REPAIR_ITEM_GROUP: u32 = 0x004d_4bd0;
const HEALTH_ROUND: u32 = 0x0047_6b20;
const HIGHLIGHT_Y_TEXT: u32 = 0x0106_f8c0;
const HUD_REFRESH_INFO: u32 = 0x0077_8b10;
const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
const IDENTITY: u32 = 0x0068_15c0;
const IMAGE_SPACE: u32 = 0x005b_bd60;
const IMAGE_SPACE_FORM_STOP: u32 = 0x0052_9c90;
const IMAGE_SPACE_GET_GET_HIT: u32 = 0x005d_2860;
const TESOBJECTREFR_TEST_BIT_3_AT_25: u32 = 0x0057_9200;
const NEXT_DIALOG_INFO: u32 = 0x0061_af30;
const INFO_ADD_TOPIC_LIST: u32 = 0x0061_f150;
const INFO_QUEST: u32 = 0x0067_33e0;
const INFO_RUN_RESULT: u32 = 0x0061_f170;
const INITIALIZE_TABLINE: u32 = 0x0070_7be0;
const INIT_TILE_POSITION: u32 = 0x0072_69d0;
const INPUT_CONTROLS: u32 = 0x0087_7720;
const INPUT_GLOBALS: u32 = 0x011d_ea0c;
const INTERFACE_IS_CONSOLE_VISIBLE: u32 = 0x0070_3d50;
const INTERFACE_IS_TOP_MENU_ID: u32 = 0x0070_2450;
const INTERFACE_MANAGER: u32 = 0x004b_7210;
const INTERFACE_SET_GUN_SCOPE_VISIBLE: u32 = 0x0070_9c40;
const INTERFACE_SINGLETON: u32 = 0x004b_7210;
const INTERFACE_TERMINAL: u32 = 0x0070_7af0;
const INT_PAIR: u32 = 0x0064_7b70;
const INVENTORY_CURRENT_ITEM: u32 = 0x011d_9ea8;
const INVENTORY_FORM_TYPE: u32 = 0x0040_1170;
const INVENTORY_GAMEPAD_IN_USE: u32 = 0x004b_71d0;
const INVENTORY_GET_FLOAT_TRAIT: u32 = 0x00a0_11b0;
const INVENTORY_INTERFACE_SINGLETON: u32 = 0x004b_7210;
const INVENTORY_ITEM_OBJECT: u32 = 0x0044_ddc0;
const INVENTORY_LIST_BOX_INITIALIZE: u32 = 0x0075_a0d0;
const INVENTORY_MENU: u32 = 0x011d_9ea4;
const INVENTORY_MENU_PREP_FOR_VISIBILITY: u32 = 0x00a1_dc20;
const INVENTORY_MENU_SET_MENU_TILE: u32 = 0x00a1_dc70;
const INVENTORY_MESSAGE_TIME: u32 = 0x0101_62c0;
const STAT_DR: u32 = 0x004b_e060;
const STAT_DT: u32 = 0x004b_e180;
const INVENTORY_PLAYER: u32 = 0x011d_ea3c;
const INVENTORY_PRINT_MESSAGE: u32 = 0x005b_5e40;
const INVENTORY_SETTING_STRING: u32 = 0x0040_3df0;
const INVENTORY_SET_FLOAT_TRAIT: u32 = 0x00a0_12d0;
const INVENTORY_SET_ITEM_CARD: u32 = 0x0071_9790;
const INVENTORY_SET_STRING_TRAIT: u32 = 0x00a0_1350;
const INVENTORY_SET_TRAIT_FROM_INT: u32 = 0x0070_0320;
const INVENTORY_SHOW_MESSAGE: u32 = 0x0070_52f0;
const INVENTORY_SHOW_TUTORIAL: u32 = 0x0071_8630;
const INVENTORY_STACKING_TYPE_TWO: u32 = 0x0107_04e8;
const INVENTORY_TILE_GET_MAXIMUM_DEPTH: u32 = 0x00a0_1530;
const INVENTORY_TILE_GET_MENU: u32 = 0x00a0_3c90;
const INVENTORY_TILE_GET_MENU_BY_CLASS: u32 = 0x00a0_9030;
const INVENTORY_TILE_IS_TRUE: u32 = 0x00a0_1230;
const INVENTORY_TILE_READER: u32 = 0x0058_6150;
const INVENTORY_TILE_READ_FILE: u32 = 0x00a0_1b00;
const INVENTORY_TILE_TEXT_TO_TRAIT: u32 = 0x00a0_1860;
const INVENTORY_WORD_AT_FOUR: u32 = 0x0072_6070;
const INVENTORY_ZERO_DOUBLE: u32 = 0x0101_2060;
const IS_GOLD: u32 = 0x0048_1f10;
const IS_IN_MENU_MODE: u32 = 0x0070_2360;
const IS_TOP_MENU: u32 = 0x0070_2450;
const IS_TOP_MENU_ID: u32 = 0x0070_2450;
const ITEMS: u32 = 0x98;
const ITEM_CONSTRUCT: u32 = 0x007a_62e0;
const ITEM_DATA_DELETE: u32 = 0x0044_59e0;
const ITEM_DELETE: u32 = 0x0044_59e0;
const ITEM_ENTERED: u32 = 0x011a_002c;
const ITEM_FULL_NAME: u32 = 0x004b_e2d0;
const ITEM_GET_FULL_NAME: u32 = 0x004b_e2d0;
const ITEM_GET_HEALTH: u32 = 0x004b_cdb0;
const ITEM_GET_ICON: u32 = 0x004b_e200;
const ITEM_GET_MOD_SLOTS: u32 = 0x004b_d820;
const ITEM_GET_VALUE: u32 = 0x004b_d400;
const ITEM_GET_WORN: u32 = 0x004b_ddd0;
const ITEM_OBJECT: u32 = 0x0044_ddc0;
const ITEM_SELECT_CALLBACK: u32 = 0x0075_dc80;
const KEEP_ITEM_TILES: u32 = 0x011d_8909;
const LAST_INFO: u32 = 0x011d_9518;
const LIST_ADD_ITEM: u32 = 0x0071_a320;
const LIST_ADD_OBJECT: u32 = 0x005a_e3d0;
const LIST_APPEND: u32 = 0x0090_5820;
const LIST_APPEND_ADDRESS: u32 = 0x005a_e3d0;
const LIST_BOX_BASE_CONSTRUCT: u32 = 0x0072_40c0;
const LIST_BOX_BELONGS_TO: u32 = 0x0072_42f0;
const LIST_BOX_COUNT: u32 = 0x0072_6c40;
const LIST_BOX_FLAG: u32 = 0x0072_42c0;
const LIST_BOX_FOR_EACH: u32 = 0x0073_14c0;
const LIST_BOX_HAS_FLAG: u32 = 0x0072_42c0;
const LIST_BOX_HAS_TILE: u32 = 0x0072_42f0;
const LIST_BOX_INITIALIZE: u32 = 0x0075_a0d0;
const LIST_BOX_INIT_TILE_POSITION: u32 = 0x0072_69d0;
const LIST_BOX_ITEM_CONSTRUCT: u32 = 0x007a_62e0;
const LIST_BOX_ITEM_OF: u32 = 0x007e_1110;
const LIST_BOX_REGISTER: u32 = 0x0072_1130;
const LIST_BOX_SET_UP: u32 = 0x007a_1950;
const LIST_BOX_UNREGISTER: u32 = 0x0072_11c0;
const LIST_BOX_WITH_FLAG: u32 = 0x007a_1930;
const LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const LIST_COUNT: u32 = 0x0072_6c40;
const LIST_DESTROY: u32 = 0x0046_ffb0;
const LIST_DESTRUCT: u32 = 0x0046_ffb0;
const LIST_FILL: u32 = 0x0071_9ef0;
const LIST_FILTER: u32 = 0x0073_0bb0;
const LIST_GET_TILE_FOR: u32 = 0x007a_22d0;
const LIST_INSERT_AFTER: u32 = 0x007a_7eb0;
const LIST_INSERT_SORTED: u32 = 0x007a_7eb0;
const LIST_ITEM_TILE: u32 = 0x007b_5370;
const LIST_ITEM_TILE_INIT: u32 = 0x0073_ac90;
const LIST_NUM_UNFILTERED: u32 = 0x0071_ae60;
const LIST_POP_FRONT: u32 = 0x0063_f7b0;
const LIST_REMOVE_ALL: u32 = 0x0047_0470;
const LIST_REMOVE_ITEM_GROUP: u32 = 0x0071_a200;
const LIST_RESTORE_STATE: u32 = 0x0073_1360;
const LIST_SAVE_STATE: u32 = 0x0073_12e0;
const LIST_SELECTED_ITEM: u32 = 0x007a_1910;
const LIST_SORT: u32 = 0x0073_14c0;
const LIST_SORT_LIST_SORT: u32 = 0x0083_fd60;
const MEMSET: u32 = 0x0040_3d30;
const MENU_CONSTRUCTOR: u32 = 0x00a1_c4a0;
const MENU_DESTRUCTOR: u32 = 0x00a1_c520;
const MENU_PREP_FOR_VISIBILITY: u32 = 0x00a1_dc20;
const MENU_REMOVE_FROM_XML_ARCHIVE: u32 = 0x00a1_ca20;
const MENU_RENDER_TEMPLATE: u32 = 0x00a1_ddb0;
const MENU_SET_MENU_TILE: u32 = 0x00a1_dc70;
const MENU_SINGLETON: u32 = 0x011d_9334;
const MENU_START_FADE_OUT: u32 = 0x00a1_d910;
const MENU_TEST: u32 = 0x0070_9d40;
const MESSAGE_TIME: u32 = 0x0101_62c0;
const MISC_STAT_INCREMENT: u32 = 0x004d_5c60;
const MOBILE_GET_CURRENT_PACKAGE: u32 = 0x0093_44a0;
const MOBILE_IS_IN_DIALOGUE_WITH_PLAYER: u32 = 0x0093_3840;
const MOBILE_STOP_CURRENT_DIALOGUE: u32 = 0x0093_4250;
const N053_FOREIGN: &[u32] = &[
    LIST_REMOVE_ALL,
    LIST_DESTROY,
    STRING_DESTROY,
    MENU_CONSTRUCTOR,
    MENU_DESTRUCTOR,
    SIMPLE_LIST_CONSTRUCTOR,
    STRING_CONSTRUCT,
    STRING_FROM_TEXT,
    STRING_ASSIGN,
    STRING_SET,
    FIRST_WORD,
    STRING_LENGTH,
    STRING_FORMAT,
    EH_VECTOR_CONSTRUCTOR,
    EH_VECTOR_DESTRUCTOR,
    SOUND_HANDLE_ASSIGN,
    SOUND_HANDLE_DESTRUCTOR,
    SOUND_HANDLE_PLAY,
    SOUND_HANDLE_PLAY_AFTER,
    SOUND_HANDLE_STOP,
    SOUND_HANDLE_RELEASE,
    AUDIO_MANAGER,
    AUDIO_SOUND_BY_NAME,
    MEMSET,
    ALLOCATE,
    OPERATOR_DELETE,
    COLOR_MANAGER,
    COLOR_GET,
    COLOR_SET,
    COLOR_CONSTRUCT,
    TILE_GET_MENU_BY_CLASS,
    TILE_GET_MAXIMUM_DEPTH,
    TILE_READ_FILE,
    TILE_GET_MENU,
    INTERFACE_MANAGER,
    TILE_READER,
    MENU_SET_MENU_TILE,
    MENU_PREP_FOR_VISIBILITY,
    MENU_START_FADE_OUT,
    IS_TOP_MENU,
    PRINT_MESSAGE,
    TILE_GET_FLOAT,
    TILE_SET_FLOAT,
    TILE_SET_INT,
    TILE_SET_STRING,
    TILE_GET_VALUE,
    TILE_GET_VALUE_Q,
    TILE_IS_VISIBLE,
    TILE_ADD_USER_TRAIT,
    TILE_IS_TRUE,
    TILE_TEXT_TO_TRAIT,
    TILE_UPDATE,
    TILE_UPDATE_CHILDREN,
    TILE_FIND,
    TILE_GET_CHILD_BY_NAME,
    TILE_ADD_NEEDS_UPDATE,
    WORD_AT_0X28,
    WORD_AT_FOUR,
    VALUE_TEXT,
    VALUE_CURRENT,
    VALUE_SET_FLOAT,
    VALUE_CLEAR_ACTIONS,
    VALUE_ADD_ACTION,
    VALUE_ADD_ACTION_TILE,
    VALUE_CALCULATE,
    TUTORIAL_SHOW,
    TUTORIAL_READY,
    LIST_BOX_INITIALIZE,
    TERMINAL_IS_UNLOCKED,
    TERMINAL_HACK_VALUE,
    RUN_RESULT_SCRIPT,
    FORM_OF,
    PLAY_SHUTDOWN_SOUND,
    RENDERED_TERMINAL_FADE_OUT,
    INTERFACE_TERMINAL,
    TERMINAL_REFERENCE,
    TILE_REFERENCE,
    RT_DYNAMIC_CAST,
    CURRENT_TIME,
    SETTING_VALUE_ADDRESS,
    SETTING_STRING,
    CREATE_MESSAGE_ALT,
    TEXT_LENGTH,
    LIST_BOX_FOR_EACH,
    LIST_BOX_HAS_TILE,
    LIST_BOX_ITEM_OF,
    LIST_BOX_FLAG,
    LIST_BOX_COUNT,
    LIST_BOX_BASE_CONSTRUCT,
    LIST_BOX_SET_UP,
    LIST_BOX_REGISTER,
    LIST_BOX_UNREGISTER,
    LIST_BOX_INIT_TILE_POSITION,
    TILE_FLAG,
    TILE_MARK,
    SCROLL_STEPS,
    STEP_LIMIT,
    SCROLL_ROUND,
    LIST_BOX_ITEM_CONSTRUCT,
    LIST_INSERT_AFTER,
    LIST_APPEND,
    MENU_RENDER_TEMPLATE,
    NODE_ITEM,
    NODE_SET_NEXT,
    NODE_DELETE,
    OBJECT_RELEASE,
    LIST_SORT,
    LIST_POP_FRONT,
    LIST_APPEND_ADDRESS,
    CONDITION_IS_TRUE,
    TERMINAL_ITEMS,
    COMPARE_TEXT,
    PLAYER_HAS_NOTE,
    PLAYER_ADD_NOTE,
    NOTE_TYPE,
    NOTE_DESCRIPTION,
    NOTE_NAME_OBJECT,
    NAME_OF,
    SHOW_MESSAGE,
    FONT_MANAGER,
    FONT_MANAGER_FONT,
    FONT_PREP_TEXT,
    TEXT_DATA_CONSTRUCT,
    ADVANCE,
    ANIMATING_TEXT_CONSTRUCT,
    ANIMATING_TEXT_SET_UP,
    ANIMATING_TEXT_SET,
    ANIMATING_TEXT_UPDATE,
    ANIMATING_TEXT_FORCE_FINISH,
    ANIMATING_TEXT_TILE,
    ANIMATING_TEXT_TEXT,
    ANIMATING_TEXT_SHOWN,
    ANIMATING_TEXT_DELAY,
    TEXT_LIST_IS_EMPTY,
    TEXT_LIST_HEAD,
    TEXT_LIST_REMOVE_HEAD,
    TEXT_LIST_COUNT,
    TEXT_LIST_APPEND,
    TEXT_LIST_NEXT,
    TEXT_LIST_INSERT_BEFORE,
    TEXT_LIST_STEP,
    TEXT_LIST_SET_UP,
    TEXT_LIST_DESTRUCT,
    TEXT_ITEM_DESTRUCT,
];
const NAME_OF: u32 = 0x0040_8da0;
const NODE_DELETE: u32 = 0x0047_02f0;
const NODE_ITEM: u32 = 0x0068_15c0;
const NODE_SELF: u32 = 0x0068_15c0;
const NODE_SET_NEXT: u32 = 0x006e_cd40;
const NOTE_DESCRIPTION: u32 = 0x005e_91d0;
const NOTE_NAME_OBJECT: u32 = 0x005e_9160;
const NOTE_TYPE: u32 = 0x005e_8d40;
const NO_ITEM_LABEL_SETTING_POINTER: u32 = 0x011d_5168;
const WORD_AT_C: u32 = 0x0084_e3a0;
const OBJECT_RELEASE: u32 = 0x0044_59e0;
const ONE: u32 = 0x0101_2070;
const ONE_DOUBLE: u32 = 0x0101_2070;
const OPEN_MENU: u32 = 0x011d_9510;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const OPERATOR_NEW: u32 = 0x0040_1000;
const PACKAGE_TYPE: u32 = 0x0041_ca90;
const PAGES: &[u32] = &[
    0x0101_1000,
    0x0101_2000,
    0x0101_6000,
    0x0107_0000,
    0x0107_2000,
    0x0118_9000,
    0x0119_f000,
    0x011d_8000,
    0x011d_9000,
    0x011d_e000,
];
const PICKPOCKET_CHANCE: u32 = 0x0064_3400;
const PIPBOY_READY: u32 = 0x0097_4d90;
const PLAYER: u32 = 0x011d_ea3c;
const FIRST_PERSON: u32 = 0x004e_af60;
const PLAYER_MODEL_SWITCH: u32 = 0x0095_1a10;
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
const PLAYER_ADD_NOTE: u32 = 0x0096_6a70;
const PLAYER_CAUGHT: u32 = 0x008c_00e0;
const PLAYER_EQUIP_STATE: u32 = 0x008a_ded0;
const PLAYER_FOCUS_ON_ACTOR: u32 = 0x0095_3060;
const PLAYER_HAS_NOTE: u32 = 0x0096_6c10;
const PLAYER_MOD_LIST: u32 = 0x0075_cc70;
const PLAYER_RESET_GREET_FLAG: u32 = 0x0095_3ce0;
const PLAYER_STOP_IRON_SIGHTS_IMAGE_SPACE: u32 = 0x0096_55a0;
const PLAYER_UPDATE_CAMERA: u32 = 0x0094_ae40;
const PLAYER_WEIGHTS: u32 = 0x0093_abe0;
const PLAY_MENU_SOUND: u32 = 0x0070_6f30;
const PLAY_SHUTDOWN_SOUND: u32 = 0x007f_fe40;
const POPULATE_ITEM_STATS: u32 = 0x0070_7e30;
const POINT_DIFFERENCE: u32 = 0x0043_9ef0;
const POINT_LENGTH: u32 = 0x0045_7990;
const PRINT_BOUNDED: u32 = 0x0040_6d00;
const PRINT_MESSAGE: u32 = 0x005b_5e40;
const PROMPT_TEXT: u32 = 0x0107_2118;
const QUANTITY_MENU_CREATE: u32 = 0x007a_ba00;
const RADIO: u32 = 0x0083_3c20;
const RANDOM: u32 = 0x0047_6c00;
const RANDOM_UNSIGNED: u32 = 0x00aa_5230;
const REFERENCE_BASE_DATA: u32 = 0x0041_81e0;
const REFERENCE_NAME: u32 = 0x0055_d520;
const REFERENCE_OWNER: u32 = 0x0056_7790;
const RENDERED_TERMINAL_FADE_OUT: u32 = 0x007f_faf0;
const MATRIX_COLUMNS: u32 = 0x0044_1110;
const DATA_HANDLER_FIRST_WORLD_SPACE: u32 = 0x0046_0140;
const PROCEDURE_TYPE: u32 = 0x0096_11e0;
const REWARD_KARMA: u32 = 0x0094_fd30;
const ROUND_FLOAT: u32 = 0x004e_4430;
const ROUND_TO: u32 = 0x004b_d510;
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const RUN_RESULT_SCRIPT: u32 = 0x0050_1830;
const SCROLL_ROUND: u32 = 0x004b_d510;
const SCROLL_STEPS: u32 = 0x004e_4430;
const DIALOG_CLOSE_DELAY: u32 = 0x011c_d450;
const ZOOM_OUT_SPEED: u32 = 0x011d_243c;
const DIALOG_IDLE_DELAY: u32 = 0x011d_318c;
const ZOOM_IN_SPEED: u32 = 0x011d_3ee0;
const DIALOG_START_DISTANCE: u32 = 0x011d_46fc;
const SETTING_FLOAT_ADDRESS: u32 = 0x0040_3e20;
const SETTING_STRING: u32 = 0x0040_3df0;
const CREATE_MESSAGE: u32 = 0x0040_3df0;
const CREATE_MESSAGE_ALT: u32 = 0x004c_69f0;
const SETTING_VALUE: u32 = 0x0040_3e20;
const SETTING_VALUE_ADDRESS: u32 = 0x0043_d4d0;
const SET_BYTE_AT_0X1C: u32 = 0x0086_7a20;
const SET_FLOAT_TRAIT: u32 = 0x00a0_12d0;
const SET_STATS_MENU_VISIBLE: u32 = 0x0070_4c10;
const SET_STRING_TRAIT: u32 = 0x00a0_1350;
const SET_TRAIT_FROM_INT: u32 = 0x0070_0320;
const SHOWING_TEXT_TRAIT: u32 = 0x011d_9500;
const SHOW_MESSAGE: u32 = 0x0070_52f0;
const SHOW_TUTORIAL: u32 = 0x0071_8630;
const SIMPLE_LIST_CLEAR: u32 = 0x0047_0470;
const SIMPLE_LIST_CONSTRUCTOR: u32 = 0x0096_a2d0;
const SIMPLE_LIST_DESTRUCTOR: u32 = 0x0046_ffb0;
const SIMPLE_LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
const SLOT: u32 = 0x0e10_0000;
const SOUND_HANDLE_ASSIGN: u32 = 0x0041_8900;
const SOUND_HANDLE_DESTROY: u32 = 0x0048_3710;
const SOUND_HANDLE_DESTRUCTOR: u32 = 0x0048_3710;
const SOUND_HANDLE_FADE_OUT: u32 = 0x00ad_8da0;
const SOUND_HANDLE_GET_DURATION: u32 = 0x00ad_8b30;
const SOUND_HANDLE_PLAY: u32 = 0x00ad_8830;
const SOUND_HANDLE_PLAY_AFTER: u32 = 0x00ad_8870;
const SOUND_HANDLE_RELEASE: u32 = 0x00ad_8d10;
const SOUND_HANDLE_STOP: u32 = 0x00ad_88f0;
const SPRINTF_S: u32 = 0x0040_6d00;
const STACKING_TYPE_ONE: u32 = 0x0107_04f0;
const STEAL_ALARM: u32 = 0x008b_fa40;
const STEP_LIMIT: u32 = 0x0064_7b70;
const EFFECTITEM_QUERY_OFFSET: u32 = 0x0040_48e0;
const STRING_SETTING_VALUE_ADDRESS: u32 = 0x0040_8d60;
const STRING_ASSIGN: u32 = 0x0040_4820;
const STRING_CHARS: u32 = 0x0040_8da0;
const STRING_COMPARE: u32 = 0x0040_8b20;
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
const STRING_COPY_CONSTRUCT: u32 = 0x0040_47f0;
const STRING_DESTROY: u32 = 0x0040_37d0;
const STRING_FORMAT: u32 = 0x0040_6f60;
const STRING_FROM_TEXT: u32 = 0x0040_c0e0;
const STRING_LENGTH: u32 = 0x0040_48e0;
const STRING_OWNER: u32 = 0x011d_8934;
const STRING_SET: u32 = 0x0040_37f0;
const STRLEN: u32 = 0x00ec_6130;
const SUBTITLES_STRING: u32 = 0x0040_8d60;
const TENTH_DOUBLE: u32 = 0x0107_2758;
const TERMINAL_HACK_VALUE: u32 = 0x0050_1270;
const TERMINAL_IS_UNLOCKED: u32 = 0x0050_1ae0;
const TERMINAL_ITEMS: u32 = 0x0046_1150;
const TERMINAL_REFERENCE: u32 = 0x0063_d040;
const TES_TOPIC_GET_TOPIC: u32 = 0x0061_a2d0;
const TEXT_DATA_CONSTRUCT: u32 = 0x0075_9330;
const TEXT_ITEM_DESTRUCT: u32 = 0x0072_6cf0;
const TEXT_LENGTH: u32 = 0x0044_a670;
const TEXT_LIST_APPEND: u32 = 0x004e_d8c0;
const TEXT_LIST_COUNT: u32 = 0x0062_0b80;
const TEXT_LIST_DESTRUCT: u32 = 0x004a_1a30;
const TEXT_LIST_HEAD: u32 = 0x0073_ac90;
const TEXT_LIST_INSERT_BEFORE: u32 = 0x007b_5330;
const TEXT_LIST_IS_EMPTY: u32 = 0x0076_b610;
const TEXT_LIST_NEXT: u32 = 0x007b_52d0;
const TEXT_LIST_REMOVE_HEAD: u32 = 0x007b_5390;
const TEXT_LIST_SET_UP: u32 = 0x0048_f200;
const TEXT_LIST_STEP: u32 = 0x0057_cbe0;
const TEXT_TO_TRAIT: u32 = 0x00a0_1860;
const THOUSAND: u32 = 0x0101_7b70;
const TILE_ADD_NEEDS_UPDATE: u32 = 0x00a0_7530;
const TILE_ADD_USER_TRAIT: u32 = 0x00a0_0940;
const TILE_FIND: u32 = 0x00a0_8b20;
const TILE_FIND_BY_NAME: u32 = 0x00a0_8b20;
const TILE_FIND_CHILD: u32 = 0x00a0_8b20;
const TILE_FLAG: u32 = 0x0071_aa80;
const TILE_FLAG_GETTER: u32 = 0x0071_aa80;
const TILE_FLAG_SETTER: u32 = 0x0071_aa60;
const TILE_GET_CHILD_BY_NAME: u32 = 0x00a0_3da0;
const TILE_GET_FLOAT: u32 = 0x00a0_11b0;
const TILE_GET_MAXIMUM_DEPTH: u32 = 0x00a0_1530;
const TILE_GET_MENU: u32 = 0x00a0_3c90;
const TILE_GET_MENU_BY_CLASS: u32 = 0x00a0_9030;
const TILE_GET_STRING: u32 = 0x00a0_11f0;
const TILE_GET_VALUE: u32 = 0x00a0_0f30;
const TILE_GET_VALUE_Q: u32 = 0x00a0_0e90;
const TILE_IS_TRUE: u32 = 0x00a0_1230;
const TILE_IS_VISIBLE: u32 = 0x00a0_40a0;
const TILE_LIST_LOOKUP: u32 = 0x0063_17a0;
const TILE_MARK: u32 = 0x0071_aa60;
const TILE_READER: u32 = 0x0058_6150;
const TILE_READ_FILE: u32 = 0x00a0_1b00;
const TILE_REFERENCE: u32 = 0x0056_c7f0;
const TILE_SET_FLOAT: u32 = 0x00a0_12d0;
const TILE_SET_INT: u32 = 0x0070_0320;
const TILE_SET_NAME: u32 = 0x0070_7e10;
const TILE_SET_STRING: u32 = 0x00a0_1350;
const TILE_SET_TEXT: u32 = 0x0070_7e10;
const TILE_TEXT_TO_TRAIT: u32 = 0x00a0_1860;
const TILE_UPDATE: u32 = 0x00a0_4640;
const TILE_UPDATE_CHILDREN: u32 = 0x00a0_4620;
const TIMER: u32 = 0x011f_6394;
const TITLE_FONT_SCALE: u32 = 0x0102_1928;
const TITLE_MARGIN: u32 = 0x0107_2310;
const TOPICS_DO_SPEECH_CHALLENGE_CHECK: u32 = 0x0083_e850;
const TOPICS_FIRST_TOPIC: u32 = 0x0083_e370;
const TOPICS_GET_CURRENT_TOPIC: u32 = 0x0083_e4c0;
const TOPICS_GET_GREETING: u32 = 0x0083_e4f0;
const TOPICS_INITIALIZE: u32 = 0x0083_e620;
const TOPICS_LOAD_NEXT_TOPIC_LIST: u32 = 0x0083_ec30;
const TOPICS_NEXT_TOPIC: u32 = 0x0083_e3e0;
const TOPICS_PROCESS_CURRENT_TOPIC: u32 = 0x0083_ebb0;
const TOPICS_SELECT: u32 = 0x0083_e430;
const TOPICS_SET_LIST: u32 = 0x0083_f1a0;
const TOPIC_CONSTRUCT: u32 = 0x0083_db00;
const TOPIC_GET_CURRENT_RESPONSE: u32 = 0x0083_e170;
const TOPIC_GET_MATCHING_INFO: u32 = 0x0061_a720;
const TOP_TEXT: u32 = 0x0106_f894;
const TO_UPPER: u32 = 0x0073_0490;
const TRAIT_0XFB9: u32 = 0xfb9;
const TRAIT_0XFBC: u32 = 0xfbc;
const TRAIT_HEIGHT: u32 = 0xfb0;
const TRAIT_X: u32 = 0xfa1;
const TRAIT_Y: u32 = 0xfa2;
const TUTORIAL: u32 = 0x0071_8840;
const TUTORIAL_READY: u32 = 0x0071_8840;
const TUTORIAL_SHOW: u32 = 0x0071_8630;
const TWO: u32 = 0x0101_1590;
const UPDATE_INVENTORY_MENU: u32 = 0x0078_2a90;
const UPDATE_PLAYER_3D: u32 = 0x0095_0030;
const VALUE_102_DOUBLE: u32 = 0x0107_04e8;
const VALUE_6006_DOUBLE: u32 = 0x0107_04f0;
const VALUE_ADD_ACTION: u32 = 0x00a0_9080;
const VALUE_ADD_ACTION_FLOAT: u32 = 0x00a0_9080;
const VALUE_ADD_ACTION_TILE: u32 = 0x00a0_9130;
const VALUE_CALCULATE: u32 = 0x00a0_9410;
const VALUE_CLEAR_ACTIONS: u32 = 0x00a0_9200;
const VALUE_CURRENT: u32 = 0x0048_8d50;
const VALUE_SET_FLOAT: u32 = 0x00a0_a270;
const VALUE_STRING: u32 = 0x0084_e3a0;
const VALUE_TEXT: u32 = 0x0084_e3a0;
const VTABLE: u32 = 0x0e00_0000;
const WHEEL_ASSIGN: u32 = 0x0070_19e0;
const WHEEL_COUNT: u32 = 0x006e_4ba0;
const WHEEL_DIRECTION: u32 = 0x0070_ec70;
const WHEEL_GET_VISIBLE: u32 = 0x0070_1740;
const WHEEL_HIGHLIGHTED: u32 = 0x011d_9f38;
const WHEEL_INITIALIZE: u32 = 0x0070_1610;
const WHEEL_MOVE_HIGHLIGHT: u32 = 0x0070_1bd0;
const WHEEL_SET_VISIBLE: u32 = 0x0070_1760;
const WORD_AT_0X28: u32 = 0x0045_cd60;
const WORD_AT_0: u32 = 0x0055_9450;
const WORD_AT_14: u32 = 0x0082_5c00;
const WORD_AT_18: u32 = 0x0096_11e0;
const WORD_AT_28: u32 = 0x0045_cd60;
const WORD_AT_4: u32 = 0x0072_6070;
const WORD_AT_9C: u32 = 0x0058_6150;
const WORD_AT_FOUR: u32 = 0x0072_6070;
const WORD_AT_ZERO: u32 = 0x0055_9450;
const ENTER_AND_LEAVE_WORD_AT_ZERO: u32 = 0x0073_ac90;
const ZERO: u32 = 0x0101_2060;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const ZOOM_PERCENT: u32 = 0x011a_008c;
const INTERACTION_CALLS: &[u32] = &[
    0x0040_1000,
    0x0040_1030,
    0x0040_1170,
    0x0040_37b0,
    0x0040_37d0,
    0x0040_3d30,
    0x0040_3df0,
    0x0040_3e20,
    0x0040_47f0,
    0x0040_48e0,
    0x0040_6d00,
    0x0040_6d30,
    0x0040_6d50,
    0x0040_6d90,
    0x0040_8b20,
    0x0040_8d60,
    0x0040_8da0,
    0x0040_ebd0,
    0x0041_0360,
    0x0041_3f40,
    0x0041_4430,
    0x0041_8770,
    0x0041_8900,
    0x0041_8ba0,
    0x0041_9970,
    0x0041_ca90,
    0x0041_cb10,
    0x0041_de00,
    0x0041_de40,
    0x0041_df00,
    0x0042_f5a0,
    0x0043_7b90,
    0x0043_9ef0,
    0x0043_d4d0,
    0x0044_0d80,
    0x0044_0da0,
    0x0044_1110,
    0x0044_59e0,
    0x0044_a670,
    0x0044_ddc0,
    0x0044_edb0,
    0x0045_3a70,
    0x0045_7990,
    0x0045_7fe0,
    0x0045_8b50,
    0x0045_cd60,
    0x0046_0140,
    0x0046_1150,
    0x0046_ffb0,
    0x0047_02f0,
    0x0047_0470,
    0x0047_9430,
    0x0047_9540,
    0x0048_1f10,
    0x0048_3710,
    0x0048_39c0,
    0x0048_8d50,
    0x0049_3bb0,
    0x004a_8f20,
    0x004b_71d0,
    0x004b_7210,
    0x004b_e060,
    0x004b_e180,
    0x004b_e2d0,
    0x004c_69f0,
    0x004c_8f30,
    0x004d_1360,
    0x004d_5c60,
    0x004e_4430,
    0x004e_af60,
    0x0050_0940,
    0x0050_1270,
    0x0050_1830,
    0x0051_6bf0,
    0x0052_5430,
    0x0055_9450,
    0x0056_7790,
    0x0057_9200,
    0x0057_cbe0,
    0x0058_6150,
    0x005b_5e40,
    0x005b_bd60,
    0x005b_d5b0,
    0x005b_d5c0,
    0x005d_43c0,
    0x005d_4a40,
    0x005e_3fa0,
    0x005e_58f0,
    0x005e_8d40,
    0x005e_91d0,
    0x0061_f150,
    0x0063_17a0,
    0x0063_f790,
    0x0063_f7b0,
    0x0064_7b70,
    0x0066_ea20,
    0x0066_ef20,
    0x0066_ef50,
    0x0067_2850,
    0x0067_33e0,
    0x0068_0c30,
    0x0068_1490,
    0x0068_15c0,
    0x006a_7ad0,
    0x006e_4ba0,
    0x006e_cd40,
    0x0070_0110,
    0x0070_01f0,
    0x0070_0320,
    0x0070_1610,
    0x0070_1740,
    0x0070_1760,
    0x0070_19e0,
    0x0070_1bd0,
    0x0070_2140,
    0x0070_2360,
    0x0070_2450,
    0x0070_3d50,
    0x0070_4170,
    0x0070_4370,
    0x0070_4c10,
    0x0070_52f0,
    0x0070_5990,
    0x0070_6f30,
    0x0070_7be0,
    0x0070_7e10,
    0x0070_7e30,
    0x0070_9c40,
    0x0070_9d40,
    0x0071_8b60,
    0x0071_9060,
    0x0071_90e0,
    0x0071_9ef0,
    0x0071_a200,
    0x0071_a320,
    0x0071_a670,
    0x0071_aa60,
    0x0071_aa80,
    0x0071_ae60,
    0x0072_42c0,
    0x0072_42f0,
    0x0072_6070,
    0x0072_6c40,
    0x0073_0490,
    0x0073_0bb0,
    0x0073_12e0,
    0x0073_1360,
    0x0073_14c0,
    0x0073_ac90,
    0x0075_7e20,
    0x0075_7e30,
    0x0075_7e80,
    0x0075_8350,
    0x0075_8390,
    0x0075_83b0,
    0x0075_86e0,
    0x0075_8a60,
    0x0075_8a80,
    0x0075_8ad0,
    0x0075_8d30,
    0x0075_90c0,
    0x0075_93e0,
    0x0075_9450,
    0x0075_98a0,
    0x0075_9d80,
    0x0075_9f50,
    0x0075_a0d0,
    0x0075_ab20,
    0x0075_b6e0,
    0x0075_b700,
    0x0075_b710,
    0x0075_b750,
    0x0075_c280,
    0x0075_cc70,
    0x0075_cc90,
    0x0075_d6b0,
    0x0075_dc80,
    0x0075_e0b0,
    0x0075_e240,
    0x0075_e380,
    0x0075_e8c0,
    0x0075_ec60,
    0x0075_eea0,
    0x0076_20e0,
    0x0076_20f0,
    0x0076_2130,
    0x0076_2150,
    0x0076_2160,
    0x0076_24c0,
    0x0076_27c0,
    0x0076_27e0,
    0x0076_2820,
    0x0076_2860,
    0x0076_2ff0,
    0x0076_38b0,
    0x0076_3fd0,
    0x0076_40a0,
    0x0076_4430,
    0x0076_4930,
    0x0076_4e40,
    0x0076_4ef0,
    0x0076_5210,
    0x0076_5340,
    0x0076_b610,
    0x0077_8b10,
    0x0077_ff80,
    0x0077_ff90,
    0x0078_1680,
    0x0078_1860,
    0x0078_2a90,
    0x007a_1910,
    0x007a_1930,
    0x007a_22d0,
    0x007a_62e0,
    0x007a_7eb0,
    0x007a_ba00,
    0x007a_f430,
    0x007e_1110,
    0x0082_56d0,
    0x0082_5c00,
    0x0083_3c20,
    0x0083_c520,
    0x0083_c670,
    0x0083_c7b0,
    0x0083_c820,
    0x0083_e0c0,
    0x0083_e170,
    0x0083_e370,
    0x0083_e3e0,
    0x0083_e430,
    0x0083_e4c0,
    0x0083_e4f0,
    0x0083_e620,
    0x0083_e850,
    0x0083_ebb0,
    0x0083_ec30,
    0x0083_f1a0,
    0x0084_d030,
    0x0084_e3a0,
    0x0086_7a20,
    0x0087_7720,
    0x0088_1680,
    0x0089_1d70,
    0x008a_0c20,
    0x008a_1710,
    0x008a_6840,
    0x008a_6970,
    0x008a_ded0,
    0x008b_3ab0,
    0x008b_b650,
    0x008b_c590,
    0x008b_fa40,
    0x008c_1bc0,
    0x008d_8160,
    0x008d_8520,
    0x008d_85e0,
    0x0093_3150,
    0x0093_3840,
    0x0093_4250,
    0x0093_44a0,
    0x0095_0030,
    0x0095_3ce0,
    0x0096_11e0,
    0x0096_55a0,
    0x0096_6a70,
    0x0096_6c10,
    0x0096_7b70,
    0x0096_87b0,
    0x0096_8be0,
    0x0096_a2d0,
    0x0097_4d90,
    0x009b_d5c0,
    0x00a0_0e90,
    0x00a0_0f30,
    0x00a0_11b0,
    0x00a0_11f0,
    0x00a0_1230,
    0x00a0_12d0,
    0x00a0_1350,
    0x00a0_3da0,
    0x00a0_8b20,
    0x00a0_9200,
    0x00a0_9410,
    0x00a2_3a50,
    0x00a2_4660,
    0x00ad_7550,
    0x00ad_85a0,
    0x00ad_8650,
    0x00ad_9060,
    0x00ec_43fb,
    0x00ec_6130,
    0x00ec_62c0,
];

fn n054_stub(e: &mut Engine, addresses: &[u32]) {
    for &address in addresses {
        e.register_double(address, |_, _| Ret::default());
    }
}

fn globals(e: &mut Engine) {
    for page in [
        CONTAINER_MENU,
        ITEM_ENTERED,
        FLAG_HOLDER,
        PLAYER,
        0x0101_2000,
        0x0101_6000,
        0x0101_e000,
        0x0102_1000,
        0x0102_e000,
        0x0103_5000,
        0x0107_0000,
        0x0107_2000,
    ] {
        e.map(page & !0xfff, 0x1000);
    }
}

fn st0(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

fn n054_answer(e: &mut Engine, address: u32, eax: u32) {
    e.register_double(address, move |_, _| Ret {
        eax,
        ..Ret::default()
    });
}

fn item(e: &mut Engine, tile: u32, data: u32, filtered: u8) -> u32 {
    let item = e.mem.alloc(0xc);
    e.mem.set_u32(item, tile);
    e.mem.set_u32(item + 4, data);
    e.mem.set_u8(item + 8, filtered);
    item
}

fn pickpocket_target(e: &mut Engine, target: u32) {
    e.put_vtable(0x0f15_0000, &[0, 0, 0x0f15_0100]);
    e.register_double(0x0f15_0100, |_, _| 30u32.into_ret());
    e.mem.set_u32(target + 0xa4, 0x0f15_0000);
    let base = e.mem.alloc(0x110);
    e.put_vtable(0x0f15_1000, &[0, 0, 0, 0x0f15_1100]);
    e.register_double(0x0f15_1100, |_, _| float_ret(-5.0));
    e.mem.set_u32(base + 0x100, 0x0f15_1000);
    e.register_double(REFERENCE_BASE_DATA, move |_, _| base.into_ret());
    let karma = e.mem.alloc(4);
    e.mem.set_u32(karma, (-2.5f32).to_bits());
    e.register_double(SETTING_FLOAT_ADDRESS, move |_, _| karma.into_ret());
}

fn float_ret(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

fn calls_to(e: &Engine, callee: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(address, _)| *address == callee)
        .map(|(_, words)| words.clone())
        .collect()
}

fn idle_menu(e: &mut Engine) -> Ptr<InventoryMenu> {
    inventory_globals(e);
    let this = e.new_object::<InventoryMenu>();
    e.set_global(INVENTORY_MENU, this.addr());
    for i in 0..23 {
        e.mem.set_u32(this.addr() + 0x28 + 4 * i, 0x100 + 4 * i);
    }
    let vtable = e.mem.alloc(0x40);
    e.mem.set_u32(this.addr(), vtable);
    e.mem.set_u32(vtable + 0xc, 0x00c0_000c);
    let list_vtable = e.mem.alloc(0x40);
    e.mem.set_u32(this.addr() + 0xb8, list_vtable);
    e.mem.set_u32(list_vtable + 4, 0x00c0_0004);
    e.map(INVENTORY_PLAYER & !0xfff, 0x1000);
    let player = e.mem.alloc(0x100);
    e.set_global(INVENTORY_PLAYER, player);
    let owner_vtable = e.mem.alloc(0x40);
    e.mem.set_u32(player + 0xa4, owner_vtable);
    e.mem.set_u32(owner_vtable + 0xc, 0x00c0_00a4);
    inventory_answer(e, IS_TOP_MENU_ID, 1);
    inventory_answer(e, PIPBOY_READY, 1);
    inventory_stub(
        e,
        &[
            GET_PIPBOY,
            INVENTORY_SET_TRAIT_FROM_INT,
            INVENTORY_SET_FLOAT_TRAIT,
            INVENTORY_SET_ITEM_CARD,
            IS_IN_MENU_MODE,
            0x00c0_00a4,
            0x00c0_000c,
        ],
    );
    this
}

fn inventory_globals(e: &mut Engine) {
    e.map(INVENTORY_MENU & !0xfff, 0x1000);
    e.map(INPUT_GLOBALS & !0xfff, 0x1000);
    e.map(INVENTORY_ZERO_DOUBLE & !0xfff, 0x1000);
    e.map(INVENTORY_MESSAGE_TIME & !0xfff, 0x1000);
    e.map(0x0107_0000, 0x1000);
}

fn inventory_stub(e: &mut Engine, addresses: &[u32]) {
    for &address in addresses {
        e.register_double(address, |_, _| Ret::default());
    }
}

fn inventory_answer(e: &mut Engine, address: u32, eax: u32) {
    e.register_double(address, move |_, _| Ret {
        eax,
        ..Ret::default()
    });
}

fn dialog_menu_st0(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

fn n087_calls(e: &Engine, address: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(a, _)| *a == address)
        .map(|(_, w)| w.clone())
        .collect()
}

fn calls(e: &Engine, addr: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(a, _)| *a == addr)
        .map(|(_, w)| w.clone())
        .collect()
}

fn n053_new_menu(e: &mut Engine) -> u32 {
    let this = e.mem.alloc(0x100);
    for slot in 0..16u32 {
        e.mem.set_u32(this + 0x28 + 4 * slot, 0x6000 + 0x10 * slot);
    }
    let manager = e.mem.alloc(0xc);
    e.mem.set_u32(this + 0xe8, manager);
    this
}

fn screen_engine(e: &mut Engine) -> (Ptr<DialogMenu>, u32, u32) {
    dialog_menu_engine(e);
    stub_close(e);
    dialog_menu_stub(
        e,
        &[
            FORMAT,
            COPY,
            SOUND_HANDLE_ASSIGN,
            SOUND_HANDLE_DESTROY,
            TILE_SET_STRING,
            TILE_SET_INT,
            DEBUG_MESSAGE,
            STRING_CHARS,
            WORD_AT_C,
            TOPICS_LOAD_NEXT_TOPIC_LIST,
            TOPICS_FIRST_TOPIC,
            RADIO,
            CREATE_MESSAGE,
        ],
    );
    e.register_double(TOPICS_GET_CURRENT_TOPIC, |e, _| {
        e.mem.u32(0x011d_8f10).into_ret()
    });
    e.register_double(TOPIC_GET_CURRENT_RESPONSE, |e, _| {
        e.mem.u32(0x011d_8f14).into_ret()
    });
    let speaker = fake_object(e, 1);
    let process = fake_object(e, 3);
    e.set_global(0x011d_8f00, process);
    e.register_double(GET_PROCESS, |e, _| e.mem.u32(0x011d_8f00).into_ret());
    e.register_double(slot(3, 0x48c), |_, _| 0x4800u32.into_ret());
    let form = fake_object(e, 4);
    e.register_double(slot(4, 0x130), |_, _| 0x0101_0130u32.into_ret());
    let topic = e.mem.alloc(0x2c);
    e.mem.set_u32(topic + 0x28, form);
    let this = dialog_menu_menu(e);
    e.mem.set_u32(this.addr() + 4, 0x6100);
    e.mem.set_u32(this.addr() + 0x38, 0x6038);
    e.set(this, DialogMenu::pSpeaker, speaker);
    e.map(0x6000, 0x1000);
    e.set(this, DialogMenu::pTopicManager, 0x6200);
    (this, topic, speaker)
}

fn dialog_menu_stub(e: &mut Engine, addrs: &[u32]) {
    for &addr in addrs {
        e.register_double(addr, |_, _| Ret::default());
    }
}

fn stub_close(e: &mut Engine) {
    dialog_menu_stub(e, &[BS_AUDIO_INSTANCE, BS_AUDIO_EXIT_DIALOGUE]);
}

fn dialog_menu_engine(e: &mut Engine) {
    for page in [
        0x011d_9000,
        0x011d_8000,
        0x011d_c000,
        0x011d_e000,
        0x011a_0000,
        0x011f_2000,
        0x0101_2000,
        0x0101_7000,
        0x0103_0000,
        0x0107_0000,
        0x0107_2000,
    ] {
        e.map(page, 0x1000);
    }
    e.set_global(ZERO_DOUBLE, 0.0f64);
    e.set_global(ONE_DOUBLE, 1.0f64);
    e.set_global(TENTH_DOUBLE, 0.1f64);
    e.set_global(FIVE_HUNDRED_DOUBLE, 500.0f64);
    e.set_global(HUNDRED_DOUBLE, 100.0f64);
    e.set_global(VALUE_6006_DOUBLE, 6006.0f64);
    e.set_global(VALUE_102_DOUBLE, 102.0f64);
    e.register_double(NODE_SELF, |_, a| a[0].into_ret());
    e.register_double(WORD_AT_4, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(WORD_AT_18, |e, a| e.mem.u32(a[0] + 0x18).into_ret());
    e.register_double(WORD_AT_28, |e, a| e.mem.u32(a[0] + 0x28).into_ret());
    e.register_double(WORD_AT_14, |e, a| e.mem.u32(a[0] + 0x14).into_ret());
    e.register_double(WORD_AT_0, |e, a| e.mem.u32(a[0]).into_ret());
    e.register_double(FORM_TYPE, |e, a| u32::from(e.mem.u8(a[0] + 4)).into_ret());
    e.register_double(FTOL2, |_, a| {
        (f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32) as i32 as u32).into_ret()
    });
}

fn slot(index: u32, slot: u32) -> u32 {
    0x0e00_0000 + index * 0x1000 + slot
}

fn fake_object(e: &mut Engine, index: u32) -> u32 {
    let vtable = e.mem.alloc(0x700);
    for offset in (0..0x700).step_by(4) {
        let target = slot(index, offset);
        e.mem.set_u32(vtable + offset, target);
        e.register_double(target, |_, _| Ret::default());
    }
    let object = e.mem.alloc(0x200);
    e.mem.set_u32(object, vtable);
    object
}

fn dialog_menu_menu(e: &mut Engine) -> Ptr<DialogMenu> {
    let dialog_menu_menu = e.mem.alloc(0x13c);
    Ptr::new(dialog_menu_menu)
}

fn container(e: &mut Engine) -> Ptr<ContainerMenu> {
    globals(e);
    let this = object_with_vtable(e, 0x10c, 0x00c0_0000);
    for i in 0..19 {
        e.mem.set_u32(this + 0x28 + 4 * i, 0x100 + 4 * i);
    }
    let items = e.mem.alloc(0x500);
    e.mem.set_u32(this + 0x98, items);
    for slot in (0..0x500).step_by(4) {
        e.mem.set_u32(items + slot, 0x00c2_0000 + slot);
    }
    let list = e.mem.alloc(0x500);
    e.mem.set_u32(this + 0xc8, list);
    for slot in (0..0x500).step_by(4) {
        e.mem.set_u32(list + slot, 0x00c3_0000 + slot);
    }
    e.set_global(CONTAINER_MENU, this);
    Ptr::new(this)
}

fn object_with_vtable(e: &mut Engine, size: u32, base: u32) -> u32 {
    let object = e.mem.alloc(size);
    let vtable = e.mem.alloc(0x500);
    e.mem.set_u32(object, vtable);
    for slot in (0..0x500).step_by(4) {
        e.mem.set_u32(vtable + slot, base + slot);
    }
    object
}

fn with_terminal(e: &mut Engine, this: u32) -> u32 {
    let terminal = e.mem.alloc(0xb0);
    e.mem.set_u8(terminal + 0xa6, 0xff);
    e.put_vtable(0x0f00_3000, &[0, 0, 0, 0, 0x0f00_3100]);
    e.register_double(0x0f00_3100, |_, _| Ret::default());
    e.mem.set_u32(terminal + 0x90, 0x0f00_3000);
    e.put_vtable(0x0f00_3200, &[0, 0, 0, 0, 0, 0, 0, 0x0f00_3300]);
    e.register_double(0x0f00_3300, |_, _| Ret::default());
    e.mem.set_u32(this + 0x68, 0x0f00_3200);
    e.mem.set_u32(this + 0xa8, terminal);
    terminal
}

fn setting_value(e: &mut Engine, value: u32) {
    let word = e.mem.alloc(4);
    e.mem.set_u32(word, value);
    e.register_double(SETTING_VALUE_ADDRESS, move |_, _| word.into_ret());
}

fn big_stack(e: &mut Engine, gold: u32) -> Ptr<ContainerMenu> {
    let this = container(e);
    e.set_global(CURRENT_ITEM, 0x7000u32);
    e.set_global(ITEM_ENTERED, 1u8);
    e.set(this, ContainerMenu::eContainerMode, 1);
    e.set(this, ContainerMenu::plbCurrListbox, this.addr() + 0x98);
    let setting = e.mem.alloc(4);
    e.mem.set_i32(setting, 1);
    answer(e, SETTING_VALUE_ADDRESS, setting);
    answer(e, ITEM_OBJECT, 0x7100);
    answer(e, IS_GOLD, gold);
    answer(e, WORD_AT_FOUR, 5);
    stub(
        e,
        &[
            LIST_SAVE_STATE,
            0x00c2_0000,
            QUANTITY_MENU_CREATE,
            ITEM_SELECT_CALLBACK,
        ],
    );
    this
}

fn answer(e: &mut Engine, address: u32, eax: u32) {
    e.register_double(address, move |_, _| Ret {
        eax,
        ..Ret::default()
    });
}

fn stub(e: &mut Engine, addresses: &[u32]) {
    for &address in addresses {
        e.register_double(address, |_, _| Ret::default());
    }
}

fn n054_answer_st0(e: &mut Engine, address: u32, st0: f64) {
    e.register_double(address, move |_, _| Ret {
        st0,
        ..Ret::default()
    });
}

fn dialog_engine(e: &mut Engine) {
    e.map(0x011d_9000, 0x1000);
    e.map(0x011d_8000, 0x1000);
    e.map(0x0101_2000, 0x1000);
    e.set_global(DIALOG_ZERO_DOUBLE, 0.0f64);
    e.set_global(ONE_DOUBLE, 1.0f64);
    e.register_double(NODE_SELF, |_, a| a[0].into_ret());
    e.register_double(WORD_AT_4, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(ADD_USER_TRAIT, |_, _| 0x66u32.into_ret());
}

fn pages(e: &mut Engine, addresses: &[u32]) {
    for &address in addresses {
        if !e.mem.is_mapped(address) {
            e.map(address & !0xfff, 0x1000);
        }
    }
}

fn n053_engine(e: &mut Engine) {
    for &callee in N053_FOREIGN {
        e.register_double(callee, |_, _| Ret::default());
    }

    e.register_double(FTOL, |_, a| {
        let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        (value as i32).into_ret()
    });
    for &page in PAGES {
        e.map(page, 0x1000);
    }
    e.set_global(ONE, 1.0f64);
    e.set_global(TWO, 2.0f64);
    e.set_global(ZERO, 0.0f64);
}

fn dialog_stub(e: &mut Engine, addrs: &[u32]) {
    for &addr in addrs {
        e.register_double(addr, |_, _| Ret::default());
    }
}

fn n054_menu(e: &mut Engine) -> Ptr<InventoryMenu> {
    pages(
        e,
        &[
            INVENTORY_MENU,
            PLAYER,
            ZERO_DOUBLE,
            MESSAGE_TIME,
            DROP_POSITION,
        ],
    );
    let this = e.new_object::<InventoryMenu>();
    for i in 0..23 {
        e.mem.set_u32(this.addr() + 0x28 + 4 * i, 0x100 + 4 * i);
    }
    let vtable = e.mem.alloc(0x40);
    e.mem.set_u32(this.addr(), vtable);
    for slot in 0..0x10 {
        e.mem.set_u32(vtable + 4 * slot, 0x00c0_0000 + 4 * slot);
    }
    let list_vtable = e.mem.alloc(0x40);
    e.mem.set_u32(this.addr() + 0xb8, list_vtable);
    for slot in 0..0x10 {
        e.mem
            .set_u32(list_vtable + 4 * slot, 0x00c1_0000 + 4 * slot);
    }
    e.set_global(INVENTORY_MENU, this.addr());
    this
}

fn reference(e: &mut Engine, vtable: u32, actor: bool) -> u32 {
    let mut slots = vec![0u32; 0x480 / 4];
    slots[0x100 / 4] = vtable + 0x100;
    slots[0x17c / 4] = vtable + 0x17c;
    slots[0x230 / 4] = vtable + 0x230;
    slots[0x284 / 4] = vtable + 0x284;
    slots[0x3d0 / 4] = vtable + 0x3d0;
    slots[0x47c / 4] = vtable + 0x47c;
    e.put_vtable(vtable, &slots);
    if actor {
        e.register_double(vtable + 0x100, |_, _| 1u32.into_ret());
    } else {
        e.register_double(vtable + 0x100, |_, _| Ret::default());
    }
    for slot in [0x17c, 0x230, 0x284, 0x3d0, 0x47c] {
        e.register_double(vtable + slot, |_, _| Ret::default());
    }
    let object = e.mem.alloc(0x100);
    e.mem.set_u32(object, vtable);
    object
}

fn idle_engine(e: &mut Engine) -> (Ptr<DialogMenu>, u32, u32) {
    dialog_menu_engine(e);
    dialog_menu_stub(
        e,
        &[
            INTERFACE_IS_CONSOLE_VISIBLE,
            MOBILE_IS_IN_DIALOGUE_WITH_PLAYER,
            PLAYER_FOCUS_ON_ACTOR,
            PLAYER_UPDATE_CAMERA,
            DOF,
            TILE_SET_INT,
        ],
    );
    e.register_double(SETTING_VALUE, |_, a| (a[0] + 0x100).into_ret());
    e.map(0x011d_0000, 0x4000);
    e.mem.set_u32(DIALOG_IDLE_DELAY + 0x100, 2.0f32.to_bits());
    e.mem.set_u32(ZOOM_OUT_SPEED + 0x100, 0.5f32.to_bits());
    e.mem.set_u32(ZOOM_IN_SPEED + 0x100, 0.5f32.to_bits());
    e.register_double(FRAME_SECONDS, |_, _| dialog_menu_st0(0.25));
    e.register_double(FLOAT_PAIR, |_, a| {
        dialog_menu_st0(f64::from(f32::from_bits(a[0]).min(f32::from_bits(a[1]))))
    });
    let speaker = fake_object(e, 1);
    let process = fake_object(e, 3);
    e.set_global(0x011d_8f00, process);
    e.register_double(GET_PROCESS, |e, _| e.mem.u32(0x011d_8f00).into_ret());
    e.register_double(slot(3, 0x610), |_, _| 1u32.into_ret());
    let player = e.mem.alloc(0x100);
    e.set_global(PLAYER_CHARACTER, player);
    let this = dialog_menu_menu(e);
    e.set(this, DialogMenu::pSpeaker, speaker);
    e.set(this, DialogMenu::pDepthOfFieldInstance, 0x5150);
    (this, speaker, player)
}

fn engine(e: &mut Engine) {
    for &callee in FOREIGN {
        e.register_double(callee, |_, _| Ret::default());
    }
    e.register_double(FTOL2, |_, a| {
        let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        (value as i32).into_ret()
    });
    for page in [
        0x0101_2000u32,
        0x0101_6000,
        0x0101_7000,
        0x0102_e000,
        0x011d_9000,
        0x011d_e000,
    ] {
        e.map(page, 0x1000);
    }
    e.set_global(DISABLED_VALUE, 128.0f64);
    e.set_global(ZERO_DOUBLE, 0.0f64);
    e.set_global(THOUSAND, 1000.0f64);
}

fn list_box(e: &mut Engine) -> Ptr<ListBox> {
    Ptr::new(e.mem.alloc(0x30))
}

fn file_menu(e: &mut Engine, class: u32) -> u32 {
    let menu = n053_new_menu(e);
    e.put_vtable(
        0x0f00_0000,
        &[0x0f00_0100, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x0f00_0200],
    );
    e.register_double(0x0f00_0100, |_, _| Ret::default());
    e.register_double(0x0f00_0200, move |_, _| class.into_ret());
    e.mem.set_u32(menu, 0x0f00_0000);
    e.register_double(TILE_GET_MENU, move |_, _| menu.into_ret());
    e.register_double(TILE_READ_FILE, |_, _| 0x6600u32.into_ret());
    let terminal = e.mem.alloc(0xb0);
    e.register_double(FORM_OF, move |_, _| terminal.into_ret());
    menu
}

fn add_item_engine(e: &mut Engine) {
    dialog_engine(e);
    e.register_double(DIALOG_TILE_GET_MENU, |_, _| 0x5000u32.into_ret());
    e.register_double(DIALOG_MENU_RENDER_TEMPLATE, |_, _| 0x6000u32.into_ret());
    e.register_double(DIALOG_TILE_GET_VALUE, |_, _| Ret::default());
    e.register_double(DIALOG_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(ITEM_CONSTRUCT, |e, a| {
        let data = e.mem.u32(a[2]);
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u32(a[0] + 4, data);
        a[0].into_ret()
    });
    e.register_double(LIST_BOX_HAS_FLAG, |_, _| 1u32.into_ret());
    e.register_double(LIST_BOX_COUNT, |_, _| 1u32.into_ret());
    e.register_double(ADD_USER_TRAIT, |_, _| 0x77u32.into_ret());
    e.register_double(DIALOG_TILE_GET_FLOAT, |_, _| st0(3.0));
    e.register_double(DIALOG_TILE_GET_VALUE_Q, |_, _| 0x9000u32.into_ret());
    dialog_stub(
        e,
        &[
            DIALOG_TILE_SET_INT,
            DIALOG_TILE_SET_STRING,
            LIST_INSERT_SORTED,
            DIALOG_LIST_APPEND,
            INIT_TILE_POSITION,
            DIALOG_VALUE_CLEAR_ACTIONS,
            DIALOG_VALUE_ADD_ACTION_TILE,
            VALUE_ADD_ACTION_FLOAT,
            DIALOG_VALUE_CALCULATE,
            DIALOG_TILE_SET_FLOAT,
            TEXT_TO_TRAIT,
            ROUND_FLOAT,
            DIALOG_FTOL2,
            INT_PAIR,
        ],
    );
}

fn inventory_answer_st0(e: &mut Engine, address: u32, st0: f64) {
    e.register_double(address, move |_, _| Ret {
        st0,
        ..Ret::default()
    });
}

fn tile(offset: u32) -> u32 {
    0x100 + offset - 0x28
}

fn new_menu(e: &mut Engine) -> u32 {
    e.put_vtable(0x0f10_0000, &[0, 0, 0, 0x0f10_0100, 0x0f10_0200]);
    e.register_double(0x0f10_0100, |_, _| Ret::default());
    e.register_double(0x0f10_0200, |_, _| Ret::default());
    let this = e.mem.alloc(0x110);
    e.mem.set_u32(this, 0x0f10_0000);
    e.set_global(CONTAINER_MENU, this);
    this
}

fn list_with(e: &mut Engine, count: u32, disabled: &'static [u32]) -> u32 {
    let list = object(e, 0x30);
    e.mem.set_u16(list + 0x1c, count as u16);
    e.mem.set_u32(list + 0xc, 0x0d00_0100);
    let mut node = list + 4;
    for index in 0..count {
        let item = e.mem.alloc(8);
        e.mem.set_u32(item, 0x0d00_0000 + index);
        e.mem.set_u32(node, item);
        let next = if index + 1 < count { e.mem.alloc(8) } else { 0 };
        e.mem.set_u32(node + 4, next);
        node = next;
    }
    e.register_double(NODE_SELF, |_, a| a[0].into_ret());
    e.register_double(WORD_AT_4, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(TILE_GET_FLOAT, |_, a| f64::from(a[0] & 0xff).into_ret());
    e.register_double(ADD_USER_TRAIT, |_, _| 0x55u32.into_ret());
    e.register_double(TILE_IS_TRUE, move |_, a| {
        if a[1] == 0x55 {
            u32::from(!disabled.contains(&(a[0] & 0xff))).into_ret()
        } else {
            1u32.into_ret()
        }
    });
    e.register_double(SLOT + 0x14, |_, a| (0x0d00_0000 + a[1]).into_ret());
    list
}

fn object(e: &mut Engine, size: u32) -> u32 {
    let object = e.mem.alloc(size);
    e.mem.set_u32(object, VTABLE);
    object
}

fn n053_float_ret(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

fn dialog_menu_calls_to(e: &Engine, addr: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(a, _)| *a == addr)
        .map(|(_, words)| words.clone())
        .collect()
}

fn answer_st0(e: &mut Engine, address: u32, st0: f64) {
    e.register_double(address, move |_, _| Ret {
        st0,
        ..Ret::default()
    });
}

fn rig(e: &mut Engine) {
    e.map(0x0101_0000, 0x8_0000);
    e.map(0x011d_0000, 0x2_0000);
    for &callee in EXTERNAL {
        e.register_double(callee, |_, _| Ret::default());
    }
    e.register_double(FTOL2, |_, a| {
        let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        (value as i32).into_ret()
    });
    let slots: Vec<u32> = (0..0x100).map(|i| SLOT + 4 * i).collect();
    e.put_vtable(VTABLE, &slots);
    for slot in slots {
        e.register_double(slot, |_, _| Ret::default());
    }
}

fn n053_calls(e: &Engine, addr: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(a, _)| *a == addr)
        .map(|(_, w)| w.clone())
        .collect()
}

fn create_engine(e: &mut Engine) -> (u32, u32, Ptr<DialogMenu>) {
    dialog_menu_engine(e);
    dialog_menu_stub(
        e,
        &[
            INTERFACE_MANAGER,
            TILE_GET_MENU_BY_CLASS,
            DEBUG_MESSAGE,
            WORD_AT_9C,
            MENU_SET_MENU_TILE,
            TILE_SET_FLOAT,
            IMAGE_SPACE_GET_GET_HIT,
            IMAGE_SPACE_FORM_STOP,
            MOBILE_GET_CURRENT_PACKAGE,
            EXTRA_LIST,
            EXTRA_GET_PACKAGE,
            PACKAGE_TYPE,
            ACTOR_END_INTERRUPT_PACKAGE,
            ACTOR_STOP_MOVING,
            TOPICS_INITIALIZE,
            TOPICS_GET_GREETING,
            GET_PROCESS,
            FIRST_PERSON,
            PLAYER_MODEL_SWITCH,
            PLAYER_FOCUS_ON_ACTOR,
            POINT_DIFFERENCE,
            IMAGE_SPACE,
            ACTOR_SET_IRON_SIGHTS,
            PLAYER_STOP_IRON_SIGHTS_IMAGE_SPACE,
            LIST_BOX_INITIALIZE,
            TILE_GET_CHILD_BY_NAME,
            TILE_SET_INT,
            ACTOR_ALWAYS_SHOW_SUBTITLES,
            REFERENCE_NAME,
            TILE_SET_STRING,
            TUTORIAL,
            MENU_PREP_FOR_VISIBILITY,
            BS_AUDIO_INSTANCE,
            BS_AUDIO_ENTER_DIALOGUE,
            INTERFACE_SET_GUN_SCOPE_VISIBLE,
        ],
    );
    e.register_double(TILE_READ_FILE, |_, _| 0x7700u32.into_ret());
    e.register_double(TILE_GET_FLOAT, |_, _| dialog_menu_st0(102.0));
    e.register_double(TILE_GET_MAXIMUM_DEPTH, |_, _| dialog_menu_st0(8.0));
    e.register_double(POINT_LENGTH, |_, _| dialog_menu_st0(150.0));
    e.register_double(SETTING_VALUE, |_, a| (a[0] + 0x100).into_ret());
    e.register_double(DOF_TRIGGER, |_, _| 0x5150u32.into_ret());
    e.register_double(TEXT_TO_TRAIT, |_, a| (a[0] & 0xfff).into_ret());
    e.register_double(NEIGHBOUR_CHECK, |_, _| 1u32.into_ret());
    let speaker = fake_object(e, 1);
    let player = fake_object(e, 2);
    e.set_global(PLAYER_CHARACTER, player);
    let process = fake_object(e, 3);
    e.set_global(0x011d_8f04, process);
    e.register_double(GET_PROCESS, |e, _| e.mem.u32(0x011d_8f04).into_ret());
    let menu_vtable = e.mem.alloc(0x40);
    e.mem.set_u32(menu_vtable + 0x34, 0x00ab_0034);
    e.mem.set_u32(menu_vtable, 0x00ab_0000);
    e.register_double(0x00ab_0034, |_, _| 0x3f1u32.into_ret());
    e.register_double(0x00ab_0000, |_, _| Ret::default());
    let this = dialog_menu_menu(e);
    e.mem.set_u32(this.addr(), menu_vtable);
    for offset in [0x30u32, 0x34, 0x38, 0x3c] {
        e.mem.set_u32(this.addr() + offset, 0x6000 + offset);
    }
    e.mem.set_u32(this.addr() + 4, 0x6100);
    e.set(this, DialogMenu::pTopicManager, 0x6200);
    e.mem.set_u32(STRING_OWNER, 0);
    e.register_double(STRING_SETTING_VALUE_ADDRESS, |_, _| {
        0x011d_8934u32.into_ret()
    });
    let setting_page = 0x011d_4000;
    e.map(setting_page, 0x1000);
    e.mem
        .set_u32(DIALOG_START_DISTANCE + 0x100, 2.5f32.to_bits());
    (speaker, player, this)
}

fn prepare_class_tiles_and_deleting_destructor(e: &mut Engine, stage: u32) -> Vec<u32> {
    let this = container(e);
    e.call(0x0075_b200, &args![this]);
    e.call(0x0075_b700, &args![]);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0075_b710, &args![this]);
    e.call(0x0075_b210, &args![this, 18i32, 0u32]);
    args![this].to_vec()
}

fn prepare_class_tiles_and_current_tab_byte(e: &mut Engine, stage: u32) -> Vec<u32> {
    inventory_globals(e);
    e.call(0x0077_fb40, &args![0u32]);
    e.call(0x0077_ff80, &args![]);
    let this = e.new_object::<InventoryMenu>();
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0077_ff90, &args![this]);
    for i in 0..23 {
        e.mem.set_u32(this.addr() + 0x28 + 4 * i, 1);
    }
    args![this].to_vec()
}

fn prepare_the_small_accessors(e: &mut Engine, stage: u32) -> Vec<u32> {
    dialog_menu_engine(e);
    let this = dialog_menu_menu(e);
    e.call(0x0076_18f0, &args![this]);
    e.call(0x0076_20e0, &args![]);
    let (id, expected) = [(-1i32, None), (0, Some(0x30)), (3, Some(0x3c)), (4, None)][0];
    if stage == 0 {
        return args![this, id, 0x7000u32.wrapping_add(id as u32)].to_vec();
    }

    e.call(
        0x0076_1900,
        &args![this, id, 0x7000u32.wrapping_add(id as u32)],
    );
    if let Some(_offset) = expected {}

    let (id, expected) = [(-1i32, None), (0, Some(0x30)), (3, Some(0x3c)), (4, None)][1];
    if stage == 1 {
        return args![this, id, 0x7000u32.wrapping_add(id as u32)].to_vec();
    }

    e.call(
        0x0076_1900,
        &args![this, id, 0x7000u32.wrapping_add(id as u32)],
    );
    if let Some(_offset) = expected {}

    let (id, expected) = [(-1i32, None), (0, Some(0x30)), (3, Some(0x3c)), (4, None)][2];
    if stage == 2 {
        return args![this, id, 0x7000u32.wrapping_add(id as u32)].to_vec();
    }

    e.call(
        0x0076_1900,
        &args![this, id, 0x7000u32.wrapping_add(id as u32)],
    );
    if let Some(_offset) = expected {}

    let (id, expected) = [(-1i32, None), (0, Some(0x30)), (3, Some(0x3c)), (4, None)][3];
    if stage == 3 {
        return args![this, id, 0x7000u32.wrapping_add(id as u32)].to_vec();
    }

    e.call(
        0x0076_1900,
        &args![this, id, 0x7000u32.wrapping_add(id as u32)],
    );
    if let Some(_offset) = expected {}

    if stage == 4 {
        return args![this].to_vec();
    }

    e.call(0x0076_20f0, &args![this]);
    for offset in [0x34u32, 0x38] {
        e.mem.set_u32(this.addr() + offset, 1);
    }
    args![this].to_vec()
}

fn prepare_the_object_word_accessors(e: &mut Engine, stage: u32) -> Vec<u32> {
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const VALUE_OFFSET: u32 = 0xe18;
    let object = e.mem.alloc(VALUE_OFFSET + 4);
    e.map(ZERO_DOUBLE & !0xfff, 0x1000);
    e.mem.set_f64(ZERO_DOUBLE, 0.0);
    let values = [1.0, 0.0, -1.0, f32::NAN, f32::INFINITY];
    e.mem.set_f32(object + VALUE_OFFSET, values[stage as usize]);
    args![object].to_vec()
}

fn prepare_the_response_iteration(e: &mut Engine, stage: u32) -> Vec<u32> {
    dialog_menu_engine(e);
    let topic = e.mem.alloc(0x2c);
    if stage == 0 {
        return args![topic].to_vec();
    }

    e.call(0x0083_e0c0, &args![topic]);

    e.mem.set_u32(topic + 0xc, 0x5000);
    args![topic].to_vec()
}

fn prepare_highlight_and_is_enabled_need_an_enabled_container(e: &mut Engine) -> Vec<u32> {
    dialog_engine(e);
    e.register_double(ADD_USER_TRAIT, |_, _| 0x44u32.into_ret());
    e.register_double(DIALOG_TILE_IS_TRUE, |_, a| {
        u32::from(a[0] != 0x6100).into_ret()
    });
    e.register_double(LIST_BOX_BELONGS_TO, |_, a| {
        u32::from(a[1] != 0x6200).into_ret()
    });
    dialog_stub(
        e,
        &[
            DIALOG_TILE_GET_VALUE,
            DIALOG_VALUE_ADD_ACTION_TILE,
            DIALOG_VALUE_CALCULATE,
            DIALOG_TILE_SET_INT,
        ],
    );
    e.register_double(TILE_FLAG_GETTER, |_, _| Ret::default());
    e.register_double(TILE_FIND_BY_NAME, |_, _| Ret::default());
    let this = list_box(e);
    args![this].to_vec()
}

fn prepare_force_finish_finishes_every_item(e: &mut Engine) -> Vec<u32> {
    n053_engine(e);
    e.register_double(FIRST_WORD, |_, _| 0x5600u32.into_ret());
    let item_slot = e.mem.alloc(4);
    e.mem.set_u32(item_slot, 0x5700);
    e.register_double(TEXT_LIST_STEP, move |e, a| {
        e.mem.set_u32(a[1], 0);
        item_slot.into_ret()
    });
    args![0x5000u32].to_vec()
}

fn prepare_first_empty_slot_finds_the_first_empty_slot(e: &mut Engine, stage: u32) -> Vec<u32> {
    n053_engine(e);
    let this = n053_new_menu(e);
    let index = e.mem.alloc(4);
    if stage == 0 {
        return args![this, index].to_vec();
    }

    e.call(0x0075_7e30, &args![this, index]);

    e.mem.set_u32(this + 0x28 + 4 * 7, 0);
    args![this, index].to_vec()
}

fn prepare_num_unfiltered_subtracts_the_filtered_count(e: &mut Engine, stage: u32) -> Vec<u32> {
    dialog_engine(e);
    e.register_double(ADD_USER_TRAIT, |_, _| 0x99u32.into_ret());
    e.register_double(LIST_BOX_COUNT, |_, _| 7u32.into_ret());
    e.register_double(DIALOG_TILE_GET_FLOAT, |_, _| st0(2.9));
    let this = list_box(e);
    e.set(this, ListBox::pContainerRect, Ptr::new(0x3000));
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0076_5340, &args![this]);

    e.register_double(DIALOG_TILE_GET_FLOAT, |_, _| st0(9.5));
    args![this].to_vec()
}

fn prepare_highlight_target_steps_and_skips_disabled_items(e: &mut Engine, stage: u32) -> Vec<u32> {
    rig(e);
    let list = list_with(e, 4, &[2]);
    e.mem.set_u32(list + 0x10, 0x0d00_0001);
    if stage == 0 {
        return args![list, 2u32].to_vec();
    }

    e.call(0x0076_4a70, &args![list, 2u32]);
    if stage == 1 {
        return args![list, 1u32].to_vec();
    }

    e.call(0x0076_4a70, &args![list, 1u32]);
    if stage == 2 {
        return args![list, 3u32].to_vec();
    }

    e.call(0x0076_4a70, &args![list, 3u32]);

    e.mem.set_u32(list + 0x10, 0x0d00_0003);
    args![list, 2u32].to_vec()
}

fn prepare_highlight_target_pages_by_the_scroll_delta(e: &mut Engine, stage: u32) -> Vec<u32> {
    rig(e);
    let list = list_with(e, 6, &[]);
    e.mem.set_u32(list + 0xc, 0x0d00_0100);
    e.register_double(SCROLL_ROUND, |_, a| {
        f64::from(f32::from_bits(a[0])).into_ret()
    });
    e.register_double(TILE_GET_FLOAT, |_, a| {
        let value = match a[1] {
            0xfb0 => 30.0,
            0xfac => f64::from(a[0] & 0xff),
            _ => 10.0,
        };
        value.into_ret()
    });
    e.mem.set_u32(list + 0x10, 0x0d00_0001);
    if stage == 0 {
        return args![list, 16u32].to_vec();
    }

    e.call(0x0076_4a70, &args![list, 16u32]);
    let _ = n087_calls(&e, SCROLL_ROUND);
    args![list, 15u32].to_vec()
}

fn prepare_num_unfiltered_subtracts_the_truncated_filtered_count(e: &mut Engine) -> Vec<u32> {
    n053_engine(e);
    let this = e.mem.alloc(0x30);
    e.mem.set_u32(this + 0xc, 0x6100);
    e.register_double(LIST_BOX_COUNT, |_, _| 7u32.into_ret());
    e.register_double(TILE_GET_FLOAT, |_, _| n053_float_ret(2.9));
    e.register_double(TILE_ADD_USER_TRAIT, |_, _| 0x44u32.into_ret());
    args![this].to_vec()
}

fn prepare_synchronize_numbers_the_unfiltered_items(e: &mut Engine) -> Vec<u32> {
    dialog_engine(e);
    dialog_stub(e, &[DIALOG_TILE_SET_INT, INIT_TILE_POSITION]);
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
    args![this].to_vec()
}

fn prepare_do_idle_does_nothing_unless_on_top(e: &mut Engine) -> Vec<u32> {
    let this = idle_menu(e);
    inventory_answer(e, IS_TOP_MENU_ID, 0);
    args![this].to_vec()
}

fn prepare_do_idle_fills_the_card_for_the_first_tab(e: &mut Engine) -> Vec<u32> {
    let this = idle_menu(e);
    e.set_global(INVENTORY_CURRENT_ITEM, 0x7000u32);
    inventory_answer(e, INVENTORY_GAMEPAD_IN_USE, 1);
    inventory_answer(e, WHEEL_GET_VISIBLE, 0);
    inventory_answer(e, INVENTORY_ITEM_OBJECT, 0x7100);
    inventory_answer(e, INVENTORY_FORM_TYPE, 0x28);
    inventory_answer_st0(e, 0x00c0_00a4, 5.0);
    args![this].to_vec()
}

fn prepare_do_idle_assigns_the_item_when_the_wheel_highlight_ends(e: &mut Engine) -> Vec<u32> {
    let this = idle_menu(e);
    e.set_global(INVENTORY_CURRENT_ITEM, 0x7000u32);
    e.set_global(WHEEL_HIGHLIGHTED, 1u8);
    e.set(this, InventoryMenu::iCurrTab, 5);
    inventory_answer(e, INVENTORY_GAMEPAD_IN_USE, 1);
    inventory_answer(e, WHEEL_GET_VISIBLE, 1);
    inventory_answer(e, WHEEL_MOVE_HIGHLIGHT, u32::MAX);
    inventory_answer_st0(e, ITEM_GET_HEALTH, 0.5);
    inventory_answer(e, INVENTORY_WORD_AT_FOUR, 0x900);
    inventory_answer(e, INVENTORY_TILE_IS_TRUE, 1);
    inventory_answer(e, INVENTORY_ITEM_OBJECT, 0x7100);
    inventory_answer(e, INVENTORY_FORM_TYPE, 0x1f);
    e.register_double(LIST_ADD_OBJECT, |_e, _a| Ret::default());
    inventory_stub(e, &[WHEEL_ASSIGN, UPDATE_INVENTORY_MENU, WHEEL_SET_VISIBLE]);
    args![this].to_vec()
}

fn prepare_do_idle_refuses_a_broken_item(e: &mut Engine) -> Vec<u32> {
    let this = idle_menu(e);
    e.set_global(INVENTORY_CURRENT_ITEM, 0x7000u32);
    e.set_global(WHEEL_HIGHLIGHTED, 1u8);
    e.set_global(INVENTORY_MESSAGE_TIME, 2.0f32.to_bits());
    e.set(this, InventoryMenu::iCurrTab, 5);
    inventory_answer(e, INVENTORY_GAMEPAD_IN_USE, 1);
    inventory_answer(e, WHEEL_GET_VISIBLE, 1);
    inventory_answer(e, WHEEL_MOVE_HIGHLIGHT, u32::MAX);
    inventory_answer_st0(e, ITEM_GET_HEALTH, 0.0);
    inventory_answer(e, INVENTORY_SETTING_STRING, 0x5100);
    inventory_stub(e, &[INVENTORY_SHOW_MESSAGE]);
    args![this].to_vec()
}

fn prepare_do_idle_number_key_opens_the_wheel_on_its_slot(e: &mut Engine) -> Vec<u32> {
    let this = idle_menu(e);
    e.set(this, InventoryMenu::iCurrTab, 1);
    inventory_answer(e, INVENTORY_GAMEPAD_IN_USE, 0);
    inventory_answer(e, INVENTORY_WORD_AT_FOUR, 0x900);
    inventory_answer(e, INVENTORY_TILE_IS_TRUE, 0);
    inventory_answer(e, WHEEL_COUNT, 8);
    inventory_answer(e, INPUT_CONTROLS, 0x6000);

    e.register_double(CONTROL_STATE, |_, a| Ret {
        eax: u32::from(a[1] == 0x13 && a[2] == 0),
        ..Ret::default()
    });
    inventory_answer(e, WHEEL_GET_VISIBLE, 0);
    inventory_answer(e, INVENTORY_ITEM_OBJECT, 0x7100);
    inventory_answer_st0(e, STAT_DT, 1.0);
    inventory_answer_st0(e, STAT_DR, 0.0);
    e.set_global(INVENTORY_CURRENT_ITEM, 0x7000u32);
    inventory_answer(e, INVENTORY_FORM_TYPE, 0x1f);
    inventory_stub(e, &[WHEEL_SET_VISIBLE, WHEEL_MOVE_HIGHLIGHT]);
    args![this].to_vec()
}

fn prepare_do_idle_closes_the_wheel_without_a_key_and_clicks_on_control_1(
    e: &mut Engine,
) -> Vec<u32> {
    let this = idle_menu(e);
    e.set(this, InventoryMenu::iCurrTab, 4);
    inventory_answer(e, INVENTORY_GAMEPAD_IN_USE, 0);
    inventory_answer(e, INVENTORY_WORD_AT_FOUR, 0x900);
    inventory_answer(e, INVENTORY_TILE_IS_TRUE, 0);
    inventory_answer(e, WHEEL_COUNT, 3);
    inventory_answer(e, INPUT_CONTROLS, 0x6000);
    inventory_stub(e, &[CONTROL_STATE, WHEEL_SET_VISIBLE]);
    inventory_answer(e, WHEEL_GET_VISIBLE, 1);
    inventory_answer(e, 0x00c0_0004, 0x55);
    inventory_answer(e, IS_IN_MENU_MODE, 1);
    inventory_answer(e, CONTROL_PRESSED, 1);
    args![this].to_vec()
}

fn prepare_do_click_steps_the_items_filter_until_something_shows(e: &mut Engine) -> Vec<u32> {
    let this = container(e);
    e.set(this, ContainerMenu::pContainerRef, 0);
    e.set(this, ContainerMenu::eItemsFilterMode, 3);
    e.set(this, ContainerMenu::eFilterSound, 3);
    let mut asked = 0;
    e.register_double(LIST_NUM_UNFILTERED, move |_, _| {
        asked += 1;
        Ret {
            eax: u32::from(asked == 2),
            ..Ret::default()
        }
    });
    stub(
        e,
        &[PLAY_MENU_SOUND, LIST_FILTER, SETTING_STRING, COMPARE_TEXT],
    );
    args![this, 1i32, 0u32].to_vec()
}

fn prepare_do_click_take_all_and_close(e: &mut Engine, stage: u32) -> Vec<u32> {
    let this = container(e);
    e.set_global(CONTAINER_MENU, 0u32);
    answer(e, AUDIO_INSTANCE, 0x2400);
    answer(e, AUDIO_SOUND_BY_NAME, 0x2600);
    stub(
        e,
        &[
            LIST_BOX_FOR_EACH,
            SOUND_HANDLE_PLAY,
            SOUND_HANDLE_DESTRUCTOR,
        ],
    );
    if stage == 0 {
        return args![this, 10i32, 0u32].to_vec();
    }

    e.call(0x0075_be80, &args![this, 10i32, 0u32]);

    args![this, 3i32, 0u32].to_vec()
}

fn prepare_do_click_on_a_big_stack_opens_the_quantity_menu(e: &mut Engine) -> Vec<u32> {
    let this = container(e);
    e.set_global(CURRENT_ITEM, 0x7000u32);
    e.set_global(ITEM_ENTERED, 1u8);
    e.set(this, ContainerMenu::eContainerMode, 1);
    e.set(this, ContainerMenu::plbCurrListbox, this.addr() + 0x98);
    let setting = e.mem.alloc(4);
    e.mem.set_i32(setting, 1);
    answer(e, SETTING_VALUE_ADDRESS, setting);
    answer(e, ITEM_OBJECT, 0x7100);
    answer(e, IS_GOLD, 1);
    answer(e, WORD_AT_FOUR, 5);
    stub(e, &[LIST_SAVE_STATE, 0x00c2_0000, QUANTITY_MENU_CREATE]);
    args![this, 20i32, 0u32].to_vec()
}

fn prepare_jip_o9_keys_take_straight_to_the_callback(e: &mut Engine, stage: u32) -> Vec<u32> {
    use engine_core::extend::jip_patches::{FIXES, INSTALLED, QTT_SELECT_SHORT_KEYS};
    let on = INSTALLED | FIXES | QTT_SELECT_SHORT_KEYS;
    let (word, handler) = [
        (0, never as engine_core::extend::SiteFn),
        (INSTALLED | FIXES, never),
        (on, nothing),
    ][0];

    let this = big_stack(e, 1);
    e.set_jip_patches(word);
    e.on_site_for_test(0x0075_bf97, handler);
    if stage == 0 {
        return args![this, 20i32, 0u32].to_vec();
    }

    e.call(0x0075_be80, &args![this, 20i32, 0u32]);

    let (word, handler) = [
        (0, never as engine_core::extend::SiteFn),
        (INSTALLED | FIXES, never),
        (on, nothing),
    ][1];

    let this = big_stack(e, 1);
    e.set_jip_patches(word);
    e.on_site_for_test(0x0075_bf97, handler);
    if stage == 1 {
        return args![this, 20i32, 0u32].to_vec();
    }

    e.call(0x0075_be80, &args![this, 20i32, 0u32]);

    let (word, handler) = [
        (0, never as engine_core::extend::SiteFn),
        (INSTALLED | FIXES, never),
        (on, nothing),
    ][2];

    let this = big_stack(e, 1);
    e.set_jip_patches(word);
    e.on_site_for_test(0x0075_bf97, handler);
    if stage == 2 {
        return args![this, 20i32, 0u32].to_vec();
    }

    e.call(0x0075_be80, &args![this, 20i32, 0u32]);

    let this = big_stack(e, 1);
    e.set_jip_patches(on);
    e.on_site_for_test(0x0075_bf97, keyed);
    args![this, 20i32, 0u32].to_vec()
}

fn prepare_jip_o9_skips_the_weightless_test(e: &mut Engine) -> Vec<u32> {
    use engine_core::extend::jip_patches::{FIXES, INSTALLED, QTT_SELECT_SHORT_KEYS};
    for word in [0, INSTALLED | FIXES] {
        e.set_jip_patches(word);
        e.on_site_for_test(0x0075_bf18, never);
    }

    let this = big_stack(e, 0);
    e.set_jip_patches(INSTALLED | FIXES | QTT_SELECT_SHORT_KEYS);
    e.on_site_for_test(0x0075_bf18, skip);
    args![this, 20i32, 0u32].to_vec()
}

fn prepare_inventory_create_sets_up_the_menu(e: &mut Engine) -> Vec<u32> {
    inventory_globals(e);
    e.set_global(INVENTORY_STACKING_TYPE_TWO, 103.0f64);
    let this = e.new_object::<InventoryMenu>();
    let vtable = e.mem.alloc(0x40);
    e.mem.set_u32(this.addr(), vtable);
    e.mem.set_u32(vtable + 0x34, 0x0077_fb40);
    for i in 0..23 {
        e.mem.set_u32(this.addr() + 0x28 + 4 * i, 0x100 + 4 * i);
    }
    inventory_answer(e, INVENTORY_TILE_GET_MENU_BY_CLASS, 0);
    inventory_answer(e, INVENTORY_TILE_READ_FILE, 0x4444);
    inventory_answer(e, INVENTORY_TILE_GET_MENU, this.addr());
    inventory_answer_st0(e, INVENTORY_GET_FLOAT_TRAIT, 103.0);
    inventory_answer_st0(e, INVENTORY_TILE_GET_MAXIMUM_DEPTH, 8.0);
    inventory_answer(e, INVENTORY_TILE_TEXT_TO_TRAIT, 0x99);
    e.register_double(INVENTORY_SETTING_STRING, |_, a| Ret {
        eax: a[0] & 0xffff,
        ..Ret::default()
    });
    inventory_stub(
        e,
        &[
            INVENTORY_INTERFACE_SINGLETON,
            INVENTORY_TILE_READER,
            MENU_REMOVE_FROM_XML_ARCHIVE,
            INVENTORY_MENU_SET_MENU_TILE,
            SET_BYTE_AT_0X1C,
            INVENTORY_SET_FLOAT_TRAIT,
            INVENTORY_SHOW_TUTORIAL,
            INVENTORY_LIST_BOX_INITIALIZE,
            LIST_BOX_WITH_FLAG,
            INITIALIZE_TABLINE,
            WHEEL_INITIALIZE,
            INVENTORY_SET_STRING_TRAIT,
            INVENTORY_MENU_PREP_FOR_VISIBILITY,
        ],
    );
    args![].to_vec()
}

fn prepare_inventory_create_reports_missing_tiles(e: &mut Engine) -> Vec<u32> {
    inventory_globals(e);
    let this = e.new_object::<InventoryMenu>();
    let vtable = e.mem.alloc(0x40);
    e.mem.set_u32(this.addr(), vtable);
    e.mem.set_u32(vtable + 0x34, 0x0077_fb40);
    inventory_answer(e, INVENTORY_TILE_GET_MENU_BY_CLASS, 0);
    inventory_answer(e, INVENTORY_TILE_GET_MENU, this.addr());
    inventory_stub(
        e,
        &[
            INVENTORY_INTERFACE_SINGLETON,
            INVENTORY_TILE_GET_MAXIMUM_DEPTH,
            INVENTORY_TILE_READER,
            INVENTORY_TILE_READ_FILE,
            MENU_REMOVE_FROM_XML_ARCHIVE,
            INVENTORY_MENU_SET_MENU_TILE,
            SET_BYTE_AT_0X1C,
            INVENTORY_PRINT_MESSAGE,
        ],
    );
    args![].to_vec()
}

fn prepare_enter_and_leave_the_list(e: &mut Engine, stage: u32) -> Vec<u32> {
    let this = n054_menu(e);
    n054_answer(e, LIST_SELECTED_ITEM, 0);
    if stage == 0 {
        return args![this, 0x1di32, 0u32].to_vec();
    }

    e.call(0x0078_0ff0, &args![this, 0x1di32, 0u32]);

    e.set_global(CURRENT_ITEM, 0x7000u32);
    n054_stub(e, &[SET_TRAIT_FROM_INT, SET_FLOAT_TRAIT, SET_STRING_TRAIT]);
    n054_answer(e, SETTING_STRING, 0x5100);
    n054_answer(e, ENTER_AND_LEAVE_WORD_AT_ZERO, 0x5000);
    e.mem.map(0x5000, 0x1000);
    e.mem.set_u32(0x5000, 0x5200);
    pages(e, &[NO_ITEM_LABEL_SETTING_POINTER]);
    e.set_global(NO_ITEM_LABEL_SETTING_POINTER, 0x0aaau32);
    n054_answer(e, WHEEL_GET_VISIBLE, 0);
    args![this, 0x1ei32, 0u32].to_vec()
}

fn prepare_update_item_in_list_re_adds_the_group(e: &mut Engine, stage: u32) -> Vec<u32> {
    let this = container(e);

    e.register_double(GET_ITEM_GROUP, |e, a| {
        e.mem.set_u32(a[2], 0x7000);
        Ret::default()
    });
    e.register_double(FIRST_WORD_ADDRESS, |_, a| Ret {
        eax: a[0],
        ..Ret::default()
    });
    answer(e, ITEM_FULL_NAME, 0x7100);
    answer(e, WORD_AT_FOUR, 0);
    stub(
        e,
        &[
            SIMPLE_LIST_CONSTRUCTOR,
            LIST_REMOVE_ITEM_GROUP,
            LIST_ADD_ITEM,
            SIMPLE_LIST_CLEAR,
            SIMPLE_LIST_DESTRUCTOR,
        ],
    );
    if stage == 0 {
        return args![this, 0x2100u32, 0x2200u32, 0x2300u32].to_vec();
    }

    e.call(0x0075_cc90, &args![this, 0x2100u32, 0x2200u32, 0x2300u32]);

    args![this, 0x2100u32, 0u32, 0x2300u32].to_vec()
}

fn prepare_create_needs_a_reference_except_in_mode_4(e: &mut Engine) -> Vec<u32> {
    globals(e);
    stub(e, &[INTERFACE_SINGLETON]);
    args![0u32, 1i32].to_vec()
}

fn prepare_create_sets_up_the_menu(e: &mut Engine) -> Vec<u32> {
    let this = container(e);
    let me_addr = this.addr();
    let vtable = e.mem.u32(me_addr);
    e.mem.set_u32(vtable + 0x34, 0x0075_b200);
    e.set_global(STACKING_TYPE_ONE, 102.0f64);
    answer(e, INTERFACE_SINGLETON, 0x1000);
    answer(e, TILE_GET_MENU_BY_CLASS, 0);
    answer(e, TILE_READ_FILE, 0x4444);
    answer(e, TILE_GET_MENU, me_addr);
    answer_st0(e, GET_FLOAT_TRAIT, 102.0);
    answer_st0(e, TILE_GET_MAXIMUM_DEPTH, 6.0);
    answer(e, WORD_AT_FOUR, 0x900);
    answer(e, TILE_FIND_CHILD, 0x950);
    answer(e, TILE_TEXT_TO_TRAIT, 0x99);
    answer(e, SETTING_STRING, 0x5000);

    answer(e, ACTOR_GET_CURRENT_WEAPON, 0);

    answer(e, PLAYER_MOD_LIST, 0x6000);
    answer(e, ITEM_OBJECT, 0);
    stub(
        e,
        &[
            TILE_READER,
            MENU_SET_MENU_TILE,
            SET_FLOAT_TRAIT,
            SHOW_TUTORIAL,
            LIST_BOX_INITIALIZE,
            SET_STRING_TRAIT,
            SET_TRAIT_FROM_INT,
            MENU_PREP_FOR_VISIBILITY,
            0x00c3_001c,
            0x00c2_0020,
            0x00c3_0020,
            LIST_FILL,
            LIST_BOX_FOR_EACH,
            LIST_FILTER,
            FIRST_WORD_ADDRESS,
            PLAYER_WEIGHTS,
            ROUND_TO,
            FLOAT_TO_INT,
            PRINT_BOUNDED,
            GAMEPAD_IN_USE,
        ],
    );

    e.register_double(FIRST_WORD_ADDRESS, |_, a| Ret {
        eax: a[0],
        ..Ret::default()
    });
    args![0u32, 4i32].to_vec()
}

fn prepare_create_reports_missing_tiles(e: &mut Engine) -> Vec<u32> {
    let this = container(e);
    let vtable = e.mem.u32(this.addr());
    e.mem.set_u32(vtable + 0x34, 0x0075_b200);
    e.mem.set_u32(this.addr() + 0x28, 0);
    answer(e, TILE_GET_MENU_BY_CLASS, 0);
    answer(e, TILE_READ_FILE, 0x4444);
    answer(e, TILE_GET_MENU, this.addr());
    stub(
        e,
        &[
            INTERFACE_SINGLETON,
            TILE_READER,
            MENU_SET_MENU_TILE,
            PRINT_MESSAGE,
        ],
    );
    args![0x2000u32, 1i32].to_vec()
}

fn prepare_synchronize_numbers_the_unfiltered_tiles(e: &mut Engine) -> Vec<u32> {
    n053_engine(e);
    let this = e.mem.alloc(0x30);
    let item_a = e.mem.alloc(0xc);
    e.mem.set_u32(item_a, 0x6a00);
    e.mem.set_u8(item_a + 8, 1);
    let item_b = e.mem.alloc(0xc);
    e.mem.set_u32(item_b, 0x6b00);
    let second = e.mem.alloc(8);
    e.mem.set_u32(second, item_b);
    e.mem.set_u32(this + 4, item_a);
    e.mem.set_u32(this + 8, second);
    e.mem.set_u16(this + 0x1c, 9);
    e.register_double(NODE_ITEM, |_, a| a[0].into_ret());
    e.register_double(WORD_AT_FOUR, |e, a| e.mem.u32(a[0] + 4).into_ret());
    args![this].to_vec()
}

fn prepare_sort_by_name_then_health_then_worn(e: &mut Engine, stage: u32) -> Vec<u32> {
    let a = e.mem.alloc(8);
    let b = e.mem.alloc(8);
    e.mem.set_u32(a + 4, 0xa000);
    e.mem.set_u32(b + 4, 0xb000);
    e.register_double(ITEM_GET_FULL_NAME, |_, a| a[0].into_ret());
    e.register_double(STRING_COMPARE, |_, a| {
        (a[0] as i32 - a[1] as i32).signum().into_ret()
    });
    if stage == 0 {
        return args![a, b].to_vec();
    }

    e.call(0x0078_24e0, &args![a, b]);
    e.register_double(STRING_COMPARE, |_, _| 0u32.into_ret());
    e.register_double(ITEM_GET_HEALTH, |_, a| Ret {
        st0: if a[0] == 0xa000 { 80.0 } else { 20.0 },
        ..Ret::default()
    });
    if stage == 1 {
        return args![a, b].to_vec();
    }

    e.call(0x0078_24e0, &args![a, b]);
    n054_answer_st0(e, ITEM_GET_HEALTH, 50.0);
    e.register_double(ITEM_GET_WORN, |_, a| u32::from(a[0] == 0xb000).into_ret());
    if stage == 2 {
        return args![a, b].to_vec();
    }

    e.call(0x0078_24e0, &args![a, b]);
    e.mem.set_u32(a + 4, 0);
    args![a, b].to_vec()
}

fn prepare_remove_all_deletes_every_item_and_resets(e: &mut Engine) -> Vec<u32> {
    dialog_engine(e);
    dialog_stub(
        e,
        &[
            FREE,
            DIALOG_NODE_SET_NEXT,
            DIALOG_NODE_DELETE,
            ITEM_DATA_DELETE,
            DIALOG_TILE_SET_FLOAT,
            DIALOG_TILE_SET_INT,
            DIALOG_TILE_GET_VALUE,
            DIALOG_VALUE_ADD_ACTION_TILE,
            DIALOG_VALUE_CALCULATE,
        ],
    );
    e.register_double(LIST_BOX_HAS_FLAG, |_, a| u32::from(a[1] == 1).into_ret());
    e.register_double(TEXT_TO_TRAIT, |_, _| 0x55u32.into_ret());
    e.register_double(DIALOG_TILE_GET_FLOAT, |_, _| st0(0.0));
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
    args![this].to_vec()
}

fn prepare_the_cursor_blinks_on_its_interval(e: &mut Engine, stage: u32) -> Vec<u32> {
    n053_engine(e);
    let this = n053_new_menu(e);
    e.register_double(TILE_GET_FLOAT, |_, _| n053_float_ret(250.75));
    e.register_double(CURRENT_TIME, |_, _| 1000u32.into_ret());
    e.register_double(TILE_GET_VALUE_Q, |_, _| 0x7a00u32.into_ret());
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0075_85a0, &args![this]);

    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x0075_85a0, &args![this]);

    e.register_double(VALUE_CURRENT, |_, _| n053_float_ret(1.0));
    e.set_global(BLINK_TIME, 0u32);
    args![this].to_vec()
}

fn prepare_remove_all_deletes_the_items_and_their_tiles(e: &mut Engine, stage: u32) -> Vec<u32> {
    n053_engine(e);
    let this = e.mem.alloc(0x30);
    e.put_vtable(0x0f00_5000, &[0x0f00_5100]);
    e.register_double(0x0f00_5100, |_, _| Ret::default());
    let tile = e.mem.alloc(4);
    e.mem.set_u32(tile, 0x0f00_5000);
    let item = e.mem.alloc(0xc);
    e.mem.set_u32(item, tile);
    e.mem.set_u32(item + 4, 0x7100);
    let first = e.mem.alloc(0xc);
    let node = e.mem.alloc(8);
    e.mem.set_u32(node, item);
    e.mem.set_u32(this + 4, first);
    e.mem.set_u32(this + 8, node);
    e.mem.set_u32(this + 0x10, 0x6300);
    e.register_double(NODE_ITEM, |_, a| a[0].into_ret());
    e.register_double(WORD_AT_FOUR, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(LIST_BOX_FLAG, |_, _| 1u32.into_ret());
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0075_a3b0, &args![this]);

    e.set_global(KEEP_ITEM_TILES, 1u8);
    e.mem.set_u32(this + 4, first);
    args![this].to_vec()
}

fn prepare_init_func_marks_worn_items_and_counts(e: &mut Engine) -> Vec<u32> {
    let marker = e.mem.alloc(4);
    e.mem.set_u32(marker, 0x880);
    answer(e, ITEM_GET_WORN, 1);
    answer(e, LIST_ITEM_TILE_INIT, marker);
    answer(e, LIST_ITEM_TILE, marker);
    answer(e, WORD_AT_FOUR, 3);
    answer(e, ITEM_FULL_NAME, 0x7100);
    answer(e, TILE_GET_STRING, 0x7200);
    stub(
        e,
        &[
            SET_TRAIT_FROM_INT,
            PRINT_BOUNDED,
            SET_STRING_TRAIT,
            TILE_SET_TEXT,
            SET_FLOAT_TRAIT,
        ],
    );
    args![0x600u32, 0x7000u32].to_vec()
}

fn prepare_set_filter_mode_title_upper_cases_and_writes(e: &mut Engine, stage: u32) -> Vec<u32> {
    let this = container(e);
    e.set(this, ContainerMenu::pContainerRef, 0x2000);
    e.set(this, ContainerMenu::eContainerFilterMode, 2);
    answer(e, SETTING_STRING, 0x5000);
    answer(e, COMPARE_TEXT, 0);
    stub(e, &[COPY_BOUNDED, TO_UPPER, SET_STRING_TRAIT]);
    if stage == 0 {
        return args![this, tile(0x40)].to_vec();
    }

    e.call(0x0075_e380, &args![this, tile(0x40)]);

    let _ = calls_to(&e, COPY_BOUNDED);

    e.set(this, ContainerMenu::pContainerRef, 0);
    args![this, tile(0x40)].to_vec()
}

fn prepare_do_gamepad_clicks_filters_and_enters_the_other_list(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let this = new_menu(e);
    if stage == 0 {
        return args![this, 3u32, 0u32].to_vec();
    }

    e.call(0x0075_d250, &args![this, 3u32, 0u32]);
    e.register_double(IS_TOP_MENU, |_, _| 1u32.into_ret());
    e.mem.set_u32(this + 0xf8, this + ITEMS);
    if stage == 1 {
        return args![this, 3u32, 0u32].to_vec();
    }

    e.call(0x0075_d250, &args![this, 3u32, 0u32]);
    if stage == 2 {
        return args![this, 4u32, 0u32].to_vec();
    }

    e.call(0x0075_d250, &args![this, 4u32, 0u32]);
    e.mem.set_u32(this + 0xf8, this + CONTAINER);
    if stage == 3 {
        return args![this, 3u32, 0u32].to_vec();
    }

    e.call(0x0075_d250, &args![this, 3u32, 0u32]);
    if stage == 4 {
        return args![this, 4u32, 0u32].to_vec();
    }

    e.call(0x0075_d250, &args![this, 4u32, 0u32]);
    let _ids: Vec<_> = calls(&e, 0x0f10_0100).iter().map(|w| w[1]).collect();

    e.mem.set_u32(this + 0x80, 4);
    if stage == 5 {
        return args![this, 3u32, 0u32].to_vec();
    }

    e.call(0x0075_d250, &args![this, 3u32, 0u32]);

    e.put_vtable(0x0f10_1000, &[0, 0x0f10_1100]);
    e.register_double(0x0f10_1100, |_, _| Ret::default());
    e.mem.set_u32(this + ITEMS, 0x0f10_1000);
    if stage == 6 {
        return args![this, 0xdu32, 0u32].to_vec();
    }

    e.call(0x0075_d250, &args![this, 0xdu32, 0u32]);
    e.register_double(LIST_COUNT, |_, _| 2u32.into_ret());
    if stage == 7 {
        return args![this, 0xdu32, 0u32].to_vec();
    }

    e.call(0x0075_d250, &args![this, 0xdu32, 0u32]);

    args![this, 5u32, 0u32].to_vec()
}

fn prepare_gamepad_buttons(e: &mut Engine, stage: u32) -> Vec<u32> {
    let this = n054_menu(e);
    n054_answer(e, IS_TOP_MENU_ID, 1);
    n054_stub(e, &[GET_PIPBOY, PLAY_MENU_SOUND, SET_STATS_MENU_VISIBLE]);
    n054_answer(e, PIPBOY_READY, 1);
    n054_answer(e, MENU_TEST, 0);
    if stage == 0 {
        return args![this, 0xdi32, 0u32].to_vec();
    }

    e.call(0x0078_2190, &args![this, 0xdi32, 0u32]);

    n054_answer(e, WHEEL_GET_VISIBLE, 0);
    n054_stub(e, &[0x00c0_0014, 0x00c0_000c]);
    if stage == 1 {
        return args![this, 4i32, 0u32].to_vec();
    }

    e.call(0x0078_2190, &args![this, 4i32, 0u32]);

    if stage == 2 {
        return args![this, 5i32, 0u32].to_vec();
    }

    e.call(0x0078_2190, &args![this, 5i32, 0u32]);
    n054_answer(e, IS_TOP_MENU_ID, 0);
    args![this, 0xdi32, 0u32].to_vec()
}

fn prepare_set_total_list_height_counts_scroll_steps(e: &mut Engine, stage: u32) -> Vec<u32> {
    dialog_engine(e);
    e.register_double(DIALOG_TILE_GET_FLOAT, |_, a| {
        st0(if a[1] == 0xfb0 { 25.0 } else { 0.0 })
    });
    e.register_double(ADD_USER_TRAIT, |_, _| 0x99u32.into_ret());
    e.register_double(LIST_BOX_COUNT, |_, _| 8u32.into_ret());
    e.register_double(ROUND_FLOAT, |_, a| {
        st0(f64::from(f32::from_bits(a[0])).ceil())
    });
    e.register_double(DIALOG_FTOL2, |_, a| {
        (f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32) as i32 as u32).into_ret()
    });
    e.register_double(INT_PAIR, |_, a| {
        ((a[0] as i32).max(a[1] as i32) as u32).into_ret()
    });
    e.register_double(TEXT_TO_TRAIT, |_, a| (a[0] & 0xfff).into_ret());
    dialog_stub(e, &[DIALOG_TILE_SET_FLOAT, DIALOG_TILE_SET_INT]);
    let this = list_box(e);
    e.set(this, ListBox::pContainerRect, Ptr::new(0x3000));
    e.set(this, ListBox::pScrollBar, Ptr::new(0x3400));
    e.set(this, ListBox::fTotalListHeight, 100.0);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0076_5210, &args![this]);

    e.set(this, ListBox::fTotalListHeight, 20.0);
    args![this].to_vec()
}

fn prepare_buttons_for_a_selected_weapon(e: &mut Engine) -> Vec<u32> {
    let this = n054_menu(e);
    e.set_global(CURRENT_ITEM, 0x7000u32);
    n054_answer(e, ITEM_OBJECT, 0x7100);
    n054_answer(e, FORM_TYPE, 0x29);
    n054_answer(e, ITEM_GET_WORN, 1);
    n054_answer(e, SETTING_STRING, 0x5100);
    n054_answer(e, WORD_AT_FOUR, 0x4000);
    n054_answer_st0(e, GET_FLOAT_TRAIT, 1.0);

    pages(e, &[FULL_HEALTH]);
    e.mem.set_f64(FULL_HEALTH, 100.0);
    n054_answer_st0(e, ITEM_GET_HEALTH, 100.0);
    e.register_double(HEALTH_ROUND, |_, a| Ret {
        st0: f64::from(f32::from_bits(a[0])),
        ..Ret::default()
    });
    n054_stub(e, &[SET_STRING_TRAIT, SET_FLOAT_TRAIT, SET_TRAIT_FROM_INT]);
    args![this].to_vec()
}

fn prepare_the_subtitle_time_comes_from_the_sound_or_the_text(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let this = new_menu(e);
    let on = e.mem.alloc(4);
    e.mem.set_u8(on, b'1');
    e.register_double(SUBTITLES_STRING, move |_, _| on.into_ret());
    e.register_double(EFFECTITEM_QUERY_OFFSET, |_, _| 5u32.into_ret());
    e.register_double(WORD_AT_FOUR, |_, _| 0x6000u32.into_ret());
    e.register_double(TILE_FIND_CHILD, |_, _| 0x6100u32.into_ret());
    e.register_double(FIRST_WORD, |e, a| e.mem.u32(a[0]).into_ret());
    e.register_double(CURRENT_TIME, |_, _| 1000u32.into_ret());
    e.register_double(SOUND_HANDLE_GET_DURATION, |_, _| 2500u32.into_ret());
    if stage == 0 {
        return args![this, 0x9000u32, 5u32, 1u32, 0u32, 0u32].to_vec();
    }

    e.call(0x0075_eea0, &args![this, 0x9000u32, 5u32, 1u32, 0u32, 0u32]);

    let _ = calls(&e, STRING_DESTROY)[0][0];

    e.register_double(SOUND_HANDLE_GET_DURATION, |_, _| Ret::default());
    e.register_double(STRLEN, |_, _| 4u32.into_ret());
    let speed = e.mem.alloc(4);
    e.mem.set_u32(speed, 0.25f32.to_bits());
    e.register_double(SETTING_FLOAT_ADDRESS, move |_, _| speed.into_ret());
    if stage == 1 {
        return args![this, 0x9000u32, 5u32, 1u32, 0u32, 0u32].to_vec();
    }

    e.call(0x0075_eea0, &args![this, 0x9000u32, 5u32, 1u32, 0u32, 0u32]);

    e.mem.set_u32(this + 0xfc, 0);
    e.register_double(EFFECTITEM_QUERY_OFFSET, |_, _| Ret::default());
    args![this, 0x9000u32, 5u32, 1u32, 0u32, 0u32].to_vec()
}

fn prepare_close_in_mode_1_plays_the_close_sound_and_fades_out(e: &mut Engine) -> Vec<u32> {
    let this = container(e);
    e.set(this, ContainerMenu::eContainerMode, 1);
    e.set(this, ContainerMenu::pContainerRef, 0);
    let process = object_with_vtable(e, 0x10, 0x00c4_0000);
    answer(e, ACTOR_PROCESS, process);
    answer(e, 0x00c4_0474, 1);
    stub(
        e,
        &[
            SOUND_HANDLE_FADE_OUT,
            SIMPLE_LIST_CLEAR,
            SET_TRAIT_FROM_INT,
            MENU_START_FADE_OUT,
            UPDATE_PLAYER_3D,
            HUD_REFRESH_INFO,
        ],
    );
    e.mem.set_u32(this.addr() + 4, 0x904);
    args![].to_vec()
}

fn prepare_close_while_pickpocketing_raises_the_alarm(e: &mut Engine) -> Vec<u32> {
    let this = container(e);
    let reference = object_with_vtable(e, 0x10, 0x00c5_0000);
    e.set(this, ContainerMenu::eContainerMode, 2);
    e.set(this, ContainerMenu::pContainerRef, reference);
    e.set(this, ContainerMenu::iValueStolen, 30);
    e.set_global(PLAYER, 0x3000u32);
    answer(e, 0x00c5_0100, 0);
    answer(e, REFERENCE_OWNER, 0x77);
    answer(e, FORM_OF, 0x2100);
    answer(e, FORM_TYPE, 0x10);
    let process = object_with_vtable(e, 0x10, 0x00c4_0000);
    answer(e, ACTOR_PROCESS, process);
    stub(
        e,
        &[
            SOUND_HANDLE_FADE_OUT,
            STEAL_ALARM,
            SIMPLE_LIST_CLEAR,
            SET_TRAIT_FROM_INT,
            MENU_START_FADE_OUT,
            HUD_REFRESH_INFO,
            0x00c4_0474,
        ],
    );
    args![].to_vec()
}

fn prepare_finish_intro_centres_the_welcome_lines(e: &mut Engine) -> Vec<u32> {
    n053_engine(e);
    let this = n053_new_menu(e);
    with_terminal(e, this);
    setting_value(e, 0);
    e.register_double(TILE_GET_FLOAT, |_, _| n053_float_ret(100.0));
    e.register_double(TEXT_LENGTH, |_, _| 2u32.into_ret());
    args![this].to_vec()
}

fn prepare_the_highlight_target_moves_to_the_next_enabled_tile(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    n053_engine(e);
    let this = e.mem.alloc(0x30);
    e.mem.set_u32(this + 0xc, 0x6100);
    e.mem.set_u16(this + 0x1c, 2);
    let item_a = e.mem.alloc(0xc);
    e.mem.set_u32(item_a, 0x6a00);
    let item_b = e.mem.alloc(0xc);
    e.mem.set_u32(item_b, 0x6b00);
    let second = e.mem.alloc(8);
    e.mem.set_u32(second, item_b);
    e.mem.set_u32(this + 4, item_a);
    e.mem.set_u32(this + 8, second);
    e.mem.set_u32(this + 0x10, 0x6a00);
    e.register_double(NODE_ITEM, |_, a| a[0].into_ret());
    e.register_double(WORD_AT_FOUR, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(TILE_IS_TRUE, |_, _| 1u32.into_ret());
    e.register_double(TILE_GET_FLOAT, |_, a| {
        n053_float_ret(if a[0] == 0x6b00 { 1.0 } else { 0.0 })
    });
    if stage == 0 {
        return args![this, 2u32].to_vec();
    }

    e.call(0x0075_a680, &args![this, 2u32]);
    if stage == 1 {
        return args![this, 1u32].to_vec();
    }

    e.call(0x0075_a680, &args![this, 1u32]);
    args![this, 5u32].to_vec()
}

fn prepare_do_enter_switches_lists_and_shows_the_item(e: &mut Engine, stage: u32) -> Vec<u32> {
    let this = container(e);
    let me_addr = this.addr();
    e.set(this, ContainerMenu::plbCurrListbox, me_addr + 0x98);
    stub(e, &[0x00c0_0014, 0x00c3_0000]);
    if stage == 0 {
        return args![this, 0x15i32, 0u32].to_vec();
    }

    e.call(0x0075_cd70, &args![this, 0x15i32, 0u32]);

    answer(e, WORD_AT_0X28, tile(0x40));
    answer(e, LIST_SELECTED_ITEM, 0x7000);
    answer(e, ITEM_GET_ICON, 0x7300);
    stub(
        e,
        &[POPULATE_ITEM_STATS, SET_TRAIT_FROM_INT, SET_STRING_TRAIT],
    );
    args![this, 0x14i32, 0x600u32].to_vec()
}

fn prepare_display_intro_writes_one_star_per_hack_point(e: &mut Engine) -> Vec<u32> {
    n053_engine(e);
    let this = n053_new_menu(e);
    e.mem.set_u32(this + 0xa8, 0x7400);
    e.mem.set_u32(this + 0xac, 0x8000);
    e.register_double(TERMINAL_HACK_VALUE, |_, _| 6u32.into_ret());
    setting_value(e, 0);
    args![this].to_vec()
}

fn prepare_init_names_a_stack_and_marks_a_worn_item(e: &mut Engine) -> Vec<u32> {
    n054_menu(e);
    n054_answer(e, WORD_AT_FOUR, 3);
    n054_answer(e, ITEM_GET_MOD_SLOTS, 0);
    n054_answer(e, ITEM_GET_FULL_NAME, 0x5500);
    n054_answer(e, ITEM_OBJECT, 0x7100);
    n054_answer(e, FORM_TYPE, 0x1f);
    n054_answer(e, ITEM_GET_WORN, 1);
    n054_answer(e, WORD_AT_ZERO, 0x66);
    let slot = e.mem.alloc(4);
    e.mem.set_u32(slot, 0x5600);
    n054_answer(e, TILE_LIST_LOOKUP, slot);
    n054_stub(e, &[SPRINTF_S, SET_STRING_TRAIT, SET_TRAIT_FROM_INT]);
    args![0x700u32, 0x7000u32].to_vec()
}

fn prepare_update_highlight_box_pos_follows_the_highlighted_tile(e: &mut Engine) -> Vec<u32> {
    dialog_engine(e);
    e.register_double(ADD_USER_TRAIT, |_, a| {
        if a[0] == HIGHLIGHT_Y_TEXT {
            0x31u32.into_ret()
        } else {
            0x32u32.into_ret()
        }
    });
    e.register_double(DIALOG_TILE_GET_VALUE, |_, a| (0x9000 + a[1]).into_ret());
    e.register_double(TILE_FLAG_GETTER, |_, _| 1u32.into_ret());
    e.register_double(TILE_FIND_BY_NAME, |_, _| 0x7100u32.into_ret());
    e.register_double(DIALOG_TILE_GET_CHILD_BY_NAME, |_, a| {
        if a[1] == TOP_TEXT {
            0x7200u32.into_ret()
        } else {
            0x7300u32.into_ret()
        }
    });
    dialog_stub(
        e,
        &[
            DIALOG_VALUE_ADD_ACTION_TILE,
            DIALOG_VALUE_CALCULATE,
            TILE_FLAG_SETTER,
            DIALOG_TILE_ADD_NEEDS_UPDATE,
            DIALOG_TILE_SET_INT,
        ],
    );
    let this = list_box(e);
    e.set(this, ListBox::pContainerRect, Ptr::new(0x3000));
    e.set(this, ListBox::pHighlightedItem, Ptr::new(0x6000));
    args![this].to_vec()
}

fn prepare_take_all_moves_an_item_and_checks_a_pickpocket(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let this = new_menu(e);
    let player = reference(e, 0x0f19_0000, true);
    e.set_global(PLAYER, player);
    let container = reference(e, 0x0f11_0000, true);
    pickpocket_target(e, container);
    e.mem.set_u32(this + 0x74, container);
    e.mem.set_u32(this + 0x80, 2);
    e.mem.set_u32(this + 0x84, 5);
    let shown = e.mem.alloc(4);
    e.mem.set_u32(shown, 0x6100);
    e.register_double(LIST_ITEM_TILE, move |_, _| shown.into_ret());
    e.register_double(WORD_AT_FOUR, |_, _| 3u32.into_ret());
    e.register_double(ITEM_OBJECT, |_, _| 0x7300u32.into_ret());

    e.register_double(FLOAT_TO_INT, |_, _| 4u32.into_ret());
    if stage == 0 {
        return args![0x6000u32, 0x7200u32].to_vec();
    }

    e.call(0x0075_da60, &args![0x6000u32, 0x7200u32]);

    args![0x6000u32, 0x7200u32].to_vec()
}

fn prepare_take_all_returns_a_dropped_item_and_skips_a_disabled_one(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let this = new_menu(e);
    let player = reference(e, 0x0f12_0000, true);
    e.set_global(PLAYER, player);
    e.mem.set_u32(this + 0x80, 1);
    let extra_slot = e.mem.alloc(4);
    e.mem.set_u32(extra_slot, 0x7400);
    e.register_double(FIRST_WORD, |_, _| 0x7500u32.into_ret());
    e.register_double(FIRST_WORD_ADDRESS, move |_, _| extra_slot.into_ret());
    e.register_double(EXTRA_GET_ITEM_DROPPER, |_, _| 0x7600u32.into_ret());
    if stage == 0 {
        return args![0x6000u32, 0x7200u32].to_vec();
    }

    e.call(0x0075_da60, &args![0x6000u32, 0x7200u32]);

    e.register_double(FORM_FLAG_20, |_, _| 1u32.into_ret());
    let shown = e.mem.alloc(4);
    e.register_double(LIST_ITEM_TILE, move |_, _| shown.into_ret());
    e.register_double(GET_FLOAT_TRAIT, |_, _| float_ret(128.0));
    args![0x6000u32, 0x7200u32].to_vec()
}

fn prepare_repairable_stack_and_group(e: &mut Engine, stage: u32) -> Vec<u32> {
    let this = n054_menu(e);
    pages(e, &[FULL_HEALTH]);
    e.mem.set_f64(FULL_HEALTH, 100.0);
    n054_answer(e, ITEM_OBJECT, 0x7100);
    n054_answer(e, FORM_TYPE, 0x28);
    n054_answer_st0(e, ITEM_GET_HEALTH, 50.0);
    e.register_double(HEALTH_ROUND, |_, a| Ret {
        st0: f64::from(f32::from_bits(a[0])),
        ..Ret::default()
    });
    n054_answer(e, WORD_AT_FOUR, 2);
    if stage == 0 {
        return args![this, 0x7000u32].to_vec();
    }

    e.call(0x0078_1860, &args![this, 0x7000u32]);
    if stage == 1 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x0078_1860, &args![this, 0u32]);

    e.register_double(WORD_AT_FOUR, |_, a| u32::from(a[0] == 0x7000).into_ret());
    e.register_double(IDENTITY, |_, a| a[0].into_ret());
    n054_answer(e, WORD_AT_ZERO, 0);
    n054_stub(
        e,
        &[
            SIMPLE_LIST_CONSTRUCTOR,
            GET_INVENTORY_CHANGES,
            SIMPLE_LIST_DESTRUCTOR,
            ITEM_DELETE,
        ],
    );
    e.register_double(GET_REPAIR_ITEM_GROUP, |e, a| {
        e.mem.set_u32(a[2], 0x7400);
        Ret::default()
    });
    e.register_double(SIMPLE_LIST_REMOVE_HEAD, |e, a| {
        e.mem.set_u32(a[0], 0);
        Ret::default()
    });
    e.register_double(ITEM_OBJECT, |_, a| {
        (if a[0] == 0x7400 { 0x7500u32 } else { 0x7100 }).into_ret()
    });
    n054_answer(e, ITEM_GET_WORN, 0);
    if stage == 2 {
        return args![this, 0x7000u32].to_vec();
    }

    e.call(0x0078_1860, &args![this, 0x7000u32]);

    n054_answer_st0(e, ITEM_GET_HEALTH, 100.0);
    args![this, 0x7000u32].to_vec()
}

fn prepare_switch_container_moves_with_the_receivers_slot(e: &mut Engine, stage: u32) -> Vec<u32> {
    let this = container(e);
    let player = object_with_vtable(e, 0x10, 0x00c6_0000);
    e.set_global(PLAYER, player);
    e.set(this, ContainerMenu::eContainerMode, 2);
    e.set(this, ContainerMenu::pContainerRef, 0x2000);
    e.set(this, ContainerMenu::plbCurrListbox, this.addr() + 0xc8);
    answer(e, FIRST_WORD, 0);
    answer(e, ITEM_OBJECT, 0x7100);
    stub(e, &[0x00c6_017c]);

    let reference = object_with_vtable(e, 0x10, 0x00c7_0000);
    e.set(this, ContainerMenu::pContainerRef, reference);
    stub(e, &[0x00c7_017c]);
    if stage == 0 {
        return args![this, 0x600u32, 0x7000u32, 2i32].to_vec();
    }

    e.call(0x0075_d6b0, &args![this, 0x600u32, 0x7000u32, 2i32]);

    args![this, 0u32, 0x7000u32, 2i32].to_vec()
}

fn prepare_set_container_title_fits_or_truncates(e: &mut Engine, stage: u32) -> Vec<u32> {
    let this = container(e);
    e.set_global(TITLE_MARGIN, 10.0f64);
    e.set_global(TITLE_FONT_SCALE, 1.0f64);
    let text = e.mem.alloc(8);
    e.mem.set_cstr(text, b"ABCDEFG");
    answer_st0(e, GET_FLOAT_TRAIT, 40.0);
    answer(e, FTOL, 2);
    answer(e, FONT_MANAGER, 0x9000);
    e.register_double(CALCULATE_STRING_DIMENSIONS, |e, a| {
        e.mem.set_f32(a[1], 20.0);
        Ret::default()
    });
    answer(e, WORD_AT_0X28, 0x700);
    answer(e, TILE_IS_TRUE, 0);
    stub(e, &[SET_STRING_TRAIT]);
    if stage == 0 {
        return args![this, text].to_vec();
    }

    e.call(0x0075_e8c0, &args![this, text]);

    e.register_double(CALCULATE_STRING_DIMENSIONS, |e, a| {
        e.mem.set_f32(a[1], 50.0);
        Ret::default()
    });
    let font = e.mem.alloc(0x40);
    let glyphs = e.mem.alloc(0x2000);
    e.mem.set_u32(font + 0x38, glyphs - 0x128);

    e.mem.set_f32(glyphs + 0xa3c, 6.0);
    for letter in b'A'..=b'G' {
        e.mem
            .set_f32(glyphs + 0x38 * u32::from(letter) + 0x24, 10.0);
    }
    answer(e, FONT_MANAGER_FONT, font);
    let buffer = e.mem.alloc(0x104);
    answer(e, OPERATOR_NEW, buffer);
    e.register_double(MEMSET, |e, a| {
        e.mem.write(a[0], &[0u8; 0x104]);
        Ret::default()
    });
    stub(e, &[APPEND_BOUNDED, OPERATOR_DELETE]);
    args![this, text].to_vec()
}

fn prepare_a_reactivity_bark_speaks_and_shows_its_subtitle(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let this = new_menu(e);
    e.set_global(PLAYER, 0x7100u32);
    let container = reference(e, 0x0f17_0000, true);
    e.mem.set_u32(this + 0x74, container);
    let actor = reference(e, 0x0f18_0000, true);
    e.register_double(RT_DYNAMIC_CAST, move |_, _| actor.into_ret());
    e.register_double(TOPIC_GET_MATCHING_INFO, |_, _| 0x7c00u32.into_ret());
    e.register_double(INFO_QUEST, |_, _| 0x7d00u32.into_ret());
    e.register_double(DIALOGUE_ITEM_CURRENT_RESPONSE, |_, _| 0x7e00u32.into_ret());
    e.register_double(DATA_HANDLER_FIRST_WORLD_SPACE, |_, _| 0x7f00u32.into_ret());
    e.register_double(FIRST_WORD, |_, a| (a[0] + 1).into_ret());
    e.register_double(FIRST_WORD_ADDRESS, |_, a| (a[0] + 8).into_ret());
    e.register_double(STRING_COPY_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], 0xaaaa);
        e.mem.set_u32(a[0] + 4, 0xbbbb);
        Ret::default()
    });
    e.register_double(SOUND_HANDLE_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], 0xcccc);
        Ret::default()
    });
    if stage == 0 {
        return args![this, 0x7b00u32].to_vec();
    }

    e.call(0x0075_ec60, &args![this, 0x7b00u32]);

    e.register_double(TOPIC_GET_MATCHING_INFO, |_, _| Ret::default());
    args![this, 0x7b00u32].to_vec()
}

fn prepare_a_reactivity_bark_with_a_voice_file_takes_the_actor_sound(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let this = new_menu(e);
    e.register_double(TOPIC_GET_MATCHING_INFO, |_, _| 0x7c00u32.into_ret());
    e.register_double(DIALOGUE_ITEM_CURRENT_RESPONSE, |_, _| 0x7e00u32.into_ret());
    e.register_double(FORM_OF, |_, _| 0x8100u32.into_ret());
    e.register_double(VALUE_STRING, |_, _| 0x8200u32.into_ret());
    e.register_double(ACTOR_VOICE_SOUND, |_, _| 0x8300u32.into_ret());
    args![this, 0x7b00u32].to_vec()
}

fn prepare_update_does_nothing_without_a_ready_pipboy(e: &mut Engine, stage: u32) -> Vec<u32> {
    n054_menu(e);
    n054_stub(e, &[GET_PIPBOY]);
    n054_answer(e, PIPBOY_READY, 0);
    if stage == 0 {
        return args![].to_vec();
    }

    e.call(0x0078_2a90, &args![]);

    e.set_global(INVENTORY_MENU, 0u32);
    args![].to_vec()
}

fn prepare_add_item_needs_a_container_and_a_template(e: &mut Engine, stage: u32) -> Vec<u32> {
    add_item_engine(e);
    let this = list_box(e);
    if stage == 0 {
        return args![this, 1u32, 0u32, 0u32, 0x4000u32].to_vec();
    }

    e.call(0x0076_4430, &args![this, 1u32, 0u32, 0u32, 0x4000u32]);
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
    e.register_double(LIST_BOX_COUNT, |_, _| 2u32.into_ret());
    let this = list_box(e);
    e.set(this, ListBox::pContainerRect, Ptr::new(0x3000));
    args![this, 0x42u32, 0u32, 0x00ab_cdefu32, 0x4300u32].to_vec()
}

fn prepare_do_click_ignores_closed_states_and_recent_input(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (this, _, _) = screen_engine(e);
    dialog_menu_stub(e, &[TILE_IS_TRUE, LIST_BOX_BELONGS_TO]);
    if stage == 0 {
        return args![this, 0i32, 0u32].to_vec();
    }

    e.call(0x0076_24f0, &args![this, 0i32, 0u32]);

    e.set(this, DialogMenu::eDialogState, 3);
    e.map(TIMER & !0xfff, 0x1000);
    e.mem.set_u32(TIMER + 0x14, 1200);
    e.set(this, DialogMenu::uiIgnoreInputStartTime, 1000);
    if stage == 1 {
        return args![this, 0i32, 0u32].to_vec();
    }

    e.call(0x0076_24f0, &args![this, 0i32, 0u32]);

    e.mem.set_u32(TIMER + 0x14, 1500);
    e.register_double(TILE_IS_TRUE, |_, _| 1u32.into_ret());
    args![this, 0i32, 0u32].to_vec()
}

fn prepare_do_click_on_a_challenge_topic_loads_the_challenged_screen(e: &mut Engine) -> Vec<u32> {
    let (this, topic, _) = screen_engine(e);
    dialog_menu_stub(
        e,
        &[
            TOPICS_PROCESS_CURRENT_TOPIC,
            TOPIC_BIT_0,
            TES_TOPIC_GET_TOPIC,
            MISC_STAT_INCREMENT,
        ],
    );
    e.register_double(LIST_BOX_BELONGS_TO, |_, _| 1u32.into_ret());
    e.register_double(TILE_GET_FLOAT, |_, _| dialog_menu_st0(2.0));
    e.register_double(TOPICS_SELECT, |_, a| u32::from(a[1] == 2).into_ret());
    e.register_double(TOPICS_DO_SPEECH_CHALLENGE_CHECK, |_, _| Ret::default());
    e.register_double(RADIO, |_, _| 1u32.into_ret());
    e.register_double(CREATE_MESSAGE, |_, a| (a[0] + 1).into_ret());
    let info = e.mem.alloc(0x50);
    e.mem.set_u8(info + 0x25, 0x80);
    e.mem.set_u32(topic + 0x18, info);
    e.mem.set_u8(topic + 0x25, 1);
    e.set_global(0x011d_8f10, topic);
    let response = e.mem.alloc(8);
    e.set_global(0x011d_8f14, response);
    e.set(this, DialogMenu::eDialogState, 2);
    e.set_global(OPEN_MENU, this.addr());
    args![this, -1i32, 0x6600u32].to_vec()
}

fn prepare_a_text_note_shows_a_page_and_moves_on(e: &mut Engine, stage: u32) -> Vec<u32> {
    n053_engine(e);
    let this = n053_new_menu(e);
    let text = e.mem.alloc(8);
    e.mem.write(text, b"abcd\0");
    e.put_vtable(0x0f00_4000, &[0, 0, 0, 0, 0x0f00_4100]);
    e.register_double(0x0f00_4100, move |_, _| text.into_ret());
    let description = e.mem.alloc(4);
    e.mem.set_u32(description, 0x0f00_4000);
    e.register_double(NOTE_DESCRIPTION, move |_, _| description.into_ret());
    e.register_double(STRING_SET, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(FIRST_WORD, |e, a| e.mem.u32(a[0]).into_ret());
    e.register_double(TILE_GET_FLOAT, |_, a| {
        n053_float_ret(match a[1] {
            TRAIT_0XFBC => 20.0,
            TRAIT_HEIGHT => 30.0,
            TRAIT_0XFB9 => 2.0,
            _ => 300.0,
        })
    });
    let font = e.mem.alloc(0x30);
    e.mem.set_u32(font + 0x2c, 10.0f32.to_bits());
    e.register_double(FONT_MANAGER_FONT, move |_, _| font.into_ret());
    e.register_double(ADVANCE, |_, _| 3u32.into_ret());
    setting_value(e, 0);
    if stage == 0 {
        return args![this, 0x7500u32].to_vec();
    }

    e.call(0x0075_90c0, &args![this, 0x7500u32]);

    let _ = n053_calls(&e, TEXT_DATA_CONSTRUCT);

    e.register_double(ADVANCE, |_, _| 1u32.into_ret());
    args![this, 0x7500u32].to_vec()
}

fn prepare_update_lists_refills_both_lists_and_restores_the_current_one(
    e: &mut Engine,
) -> Vec<u32> {
    let this = container(e);
    let me_addr = this.addr();
    let reference = object_with_vtable(e, 0x10, 0x00c5_0000);
    answer(e, 0x00c5_0100, 0);
    e.set(this, ContainerMenu::eContainerMode, 1);
    e.set(this, ContainerMenu::pContainerRef, reference);
    e.set(this, ContainerMenu::plbCurrListbox, me_addr + 0x98);
    e.set_global(PLAYER, 0x3000u32);
    e.register_double(FIRST_WORD_ADDRESS, |_, a| Ret {
        eax: a[0],
        ..Ret::default()
    });
    answer(e, 0x00c2_0004, 1);
    answer(e, LIST_NUM_UNFILTERED, 3);
    answer(e, SETTING_STRING, 0x5000);
    answer(e, FLOAT_TO_INT, 12);
    stub(
        e,
        &[
            LIST_SAVE_STATE,
            LIST_FILL,
            LIST_BOX_FOR_EACH,
            LIST_FILTER,
            0x00c2_0020,
            0x00c3_0020,
            PLAYER_WEIGHTS,
            ROUND_TO,
            PRINT_BOUNDED,
            SET_STRING_TRAIT,
            LIST_RESTORE_STATE,
        ],
    );
    args![this, 0u32].to_vec()
}

fn prepare_close_without_an_open_menu_only_leaves_the_dialogue(e: &mut Engine) -> Vec<u32> {
    dialog_menu_engine(e);
    stub_close(e);
    e.set_global(DIALOGUE_MENU_BYTE, 1u8);
    args![].to_vec()
}

fn prepare_close_runs_the_info_result_and_fades_out(e: &mut Engine, stage: u32) -> Vec<u32> {
    dialog_menu_engine(e);
    stub_close(e);
    dialog_menu_stub(
        e,
        &[
            DEBUG_MESSAGE,
            MOBILE_STOP_CURRENT_DIALOGUE,
            ACTOR,
            ACTOR_STOP_MOVING,
            PLAYER_RESET_GREET_FLAG,
            TESOBJECTREFR_TEST_BIT_3_AT_25,
            INFO_RUN_RESULT,
            INFO_ADD_TOPIC_LIST,
            TILE_SET_INT,
            MENU_START_FADE_OUT,
        ],
    );
    let speaker = fake_object(e, 1);
    let player = fake_object(e, 2);
    let process = fake_object(e, 3);
    e.set_global(PLAYER_CHARACTER, player);
    e.set_global(0x011d_8f00, process);
    e.register_double(GET_PROCESS, |e, _| e.mem.u32(0x011d_8f00).into_ret());
    e.register_double(slot(1, 0x100), |_, _| 1u32.into_ret());
    e.register_double(slot(3, 0x24), |_, _| 1u32.into_ret());
    e.register_double(SETTING_VALUE, |_, a| (a[0] + 0x100).into_ret());
    e.map(0x011c_d000, 0x1000);
    e.mem.set_u32(DIALOG_CLOSE_DELAY + 0x100, 4.0f32.to_bits());
    let this = dialog_menu_menu(e);
    e.mem.set_u32(this.addr() + 4, 0x6100);
    e.set(this, DialogMenu::pSpeaker, speaker);
    e.set(this, DialogMenu::eGoodbyeState, 3);
    e.set_global(OPEN_MENU, this.addr());
    e.set_global(LAST_INFO, 0x4400u32);
    e.set_global(IN_DIALOG_FLAG, 1u8);
    if stage == 0 {
        return args![].to_vec();
    }

    e.call(0x0076_2160, &args![]);

    e.set(this, DialogMenu::eGoodbyeState, 0);
    args![].to_vec()
}

fn prepare_create_runs_the_intro_of_a_locked_terminal(e: &mut Engine) -> Vec<u32> {
    n053_engine(e);
    let _ = file_menu(e, 0x421);
    let terminal = e.mem.alloc(0xb0);
    e.register_double(FORM_OF, move |_, _| terminal.into_ret());
    e.set_global(DEPTH_STACKING_A, 6006.0f64);
    e.set_global(DEPTH_STACKING_B, 102.0f64);
    e.register_double(TILE_GET_FLOAT, |_, _| n053_float_ret(6006.0));
    e.register_double(TILE_GET_MAXIMUM_DEPTH, |_, _| n053_float_ret(3.5));
    e.register_double(TUTORIAL_SHOW, |_, _| 1u32.into_ret());
    setting_value(e, 0);
    args![0x8000u32].to_vec()
}

fn prepare_create_reports_a_missing_slot_and_a_missing_reference(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    n053_engine(e);
    let menu = file_menu(e, 0x421);
    e.mem.set_u32(menu + 0x28 + 4 * 5, 0);
    if stage == 0 {
        return args![0x8000u32].to_vec();
    }

    e.call(0x0075_7b70, &args![0x8000u32]);

    e.mem.set_u32(menu + 0x28 + 4 * 5, 1);
    args![0u32].to_vec()
}

fn prepare_create_deletes_a_menu_of_another_class(e: &mut Engine) -> Vec<u32> {
    n053_engine(e);
    let _ = file_menu(e, 0x3f0);
    e.register_double(WORD_AT_FOUR, |_, _| 1u32.into_ret());
    args![0x8000u32].to_vec()
}

fn prepare_list_available_items_lists_the_items_whose_conditions_hold(e: &mut Engine) -> Vec<u32> {
    n053_engine(e);
    let this = n053_new_menu(e);
    let terminal = e.mem.alloc(0xb0);
    e.mem.set_u32(this + 0xa8, terminal);
    e.mem.set_u32(this + 0xac, 0x8000);
    e.put_vtable(0x0f00_3000, &[0, 0, 0, 0, 0x0f00_3100]);
    e.register_double(0x0f00_3100, |_, _| Ret::default());
    e.mem.set_u32(terminal + 0x90, 0x0f00_3000);
    e.put_vtable(0x0f00_3200, &[0, 0, 0, 0, 0, 0, 0, 0x0f00_3300]);
    e.register_double(0x0f00_3300, |_, _| Ret::default());
    e.mem.set_u32(this + 0x68, 0x0f00_3200);
    let item = e.mem.alloc(0x80);
    e.mem.set_u8(item + 0x74, 4);
    let node = e.mem.alloc(8);
    e.mem.set_u32(node, item);
    e.register_double(TERMINAL_ITEMS, move |_, _| node.into_ret());
    e.register_double(NODE_ITEM, |_, a| a[0].into_ret());
    e.register_double(WORD_AT_FOUR, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register_double(CONDITION_IS_TRUE, |_, _| 1u32.into_ret());
    let manager = e.mem.u32(this + 0xe8);
    e.register_double(FIRST_WORD, move |_, a| {
        (if a[0] == manager { 0 } else { a[0] + 0x10_0000 }).into_ret()
    });
    setting_value(e, 40);
    args![this, 1u32].to_vec()
}

fn prepare_item_select_callback_moves_the_item(e: &mut Engine) -> Vec<u32> {
    let this = container(e);
    let me_addr = this.addr();
    let player = object_with_vtable(e, 0x10, 0x00c6_0000);
    e.set_global(PLAYER, player);
    e.set_global(CURRENT_ITEM, 0x7000u32);
    e.set(this, ContainerMenu::eContainerMode, 1);
    e.set(this, ContainerMenu::plbCurrListbox, me_addr + 0x98);
    let tile_slot = e.mem.alloc(4);
    e.mem.set_u32(tile_slot, 0x880);
    answer(e, LIST_GET_TILE_FOR, 0x600);
    answer(e, LIST_ITEM_TILE, tile_slot);
    answer_st0(e, GET_FLOAT_TRAIT, 1.0);
    e.set_global(DISABLED_VALUE, 0.5f64);
    answer(e, ITEM_OBJECT, 0x7100);
    let process = object_with_vtable(e, 0x10, 0x00c4_0000);
    answer(e, ACTOR_PROCESS, process);
    answer(e, 0x00c4_014c, 0);
    answer(e, FIRST_WORD, 0);
    e.register_double(FIRST_WORD_ADDRESS, |_, a| Ret {
        eax: a[0],
        ..Ret::default()
    });

    stub(
        e,
        &[
            PLAYER_EQUIP_STATE,
            0x00c6_017c,
            0x00c2_0004,
            GET_INVENTORY_CHANGES,
            FORM_TYPE,
            SIMPLE_LIST_CONSTRUCTOR,
            SIMPLE_LIST_DESTRUCTOR,
            LIST_BOX_FOR_EACH,
            LIST_FILTER,
            0x00c2_0020,
            0x00c3_0020,
            PLAYER_WEIGHTS,
            ROUND_TO,
            FLOAT_TO_INT,
            SETTING_STRING,
            PRINT_BOUNDED,
            SET_STRING_TRAIT,
            LIST_NUM_UNFILTERED,
            0x00c0_000c,
            0x00c0_0010,
            GAMEPAD_IN_USE,
        ],
    );
    args![3i32].to_vec()
}

fn prepare_item_select_callback_refuses_a_disabled_tile(e: &mut Engine) -> Vec<u32> {
    let this = container(e);
    e.set_global(CURRENT_ITEM, 0x7000u32);
    e.set(this, ContainerMenu::eContainerMode, 1);
    let tile_slot = e.mem.alloc(4);
    answer(e, LIST_GET_TILE_FOR, 0x600);
    answer(e, LIST_ITEM_TILE, tile_slot);
    answer_st0(e, GET_FLOAT_TRAIT, 0.5);
    e.set_global(DISABLED_VALUE, 0.5f64);
    args![3i32].to_vec()
}

fn prepare_clicking_the_screen_redisplays_the_items(e: &mut Engine, stage: u32) -> Vec<u32> {
    n053_engine(e);
    let this = n053_new_menu(e);
    with_terminal(e, this);
    setting_value(e, 0);
    e.register_double(TILE_IS_VISIBLE, |_, _| 1u32.into_ret());
    if stage == 0 {
        return args![this, 2u32, 0u32].to_vec();
    }

    e.call(0x0075_7f70, &args![this, 2u32, 0u32]);

    args![this, 0xdu32, 0u32].to_vec()
}

fn prepare_clicking_an_item_with_a_note_adds_it_and_runs_its_activation(
    e: &mut Engine,
) -> Vec<u32> {
    n053_engine(e);
    let this = n053_new_menu(e);
    e.set_global(PLAYER, 0x7100u32);
    e.set_global(MESSAGE_TIME, 2.0f32.to_bits());
    let item = e.mem.alloc(0x80);
    e.mem.set_u32(item + 0x6c, 0x7300);
    e.mem.set_u8(item + 0x74, 3);
    e.register_double(LIST_BOX_HAS_TILE, |_, _| 1u32.into_ret());
    e.register_double(LIST_BOX_ITEM_OF, move |_, _| item.into_ret());
    e.register_double(NOTE_TYPE, |_, _| 1u32.into_ret());
    e.register_double(FIRST_WORD, |_, a| (a[0] + 0x10_0000).into_ret());
    e.mem.set_u32(this + 0xec + 4, 0x0f00_1000);
    e.register_double(0x0f00_1000, |_, _| Ret::default());
    setting_value(e, 3);
    e.register_double(CURRENT_TIME, |_, _| 500u32.into_ret());
    args![this, 4u32, 0u32].to_vec()
}

fn prepare_update_moves_the_cursor_after_the_current_line(e: &mut Engine) -> Vec<u32> {
    n053_engine(e);
    let menu = n053_new_menu(e);
    e.mem.set_u32(menu + 0xb0, 2);
    e.set_global(MENU_SINGLETON, menu);
    let item = e.mem.alloc(0x2c);
    let head = e.mem.alloc(4);
    e.mem.set_u32(head, item);
    e.register_double(TEXT_LIST_HEAD, move |_, _| head.into_ret());
    e.register_double(CURRENT_TIME, |_, _| 10u32.into_ret());
    e.register_double(ANIMATING_TEXT_TILE, |_, _| 0x6800u32.into_ret());
    e.register_double(TILE_GET_FLOAT, |_, a| {
        n053_float_ret(match a[1] {
            TRAIT_X => 7.9,
            TRAIT_Y => -3.5,
            _ => 40.0,
        })
    });
    args![0x5000u32].to_vec()
}

fn prepare_update_spreads_the_typing_sounds_of_a_prompt_line(e: &mut Engine) -> Vec<u32> {
    n053_engine(e);
    let menu = n053_new_menu(e);
    e.set_global(MENU_SINGLETON, menu);
    e.set_global(PROMPT_TEXT, u32::from(b'>'));
    let item = e.mem.alloc(0x2c);
    let head = e.mem.alloc(4);
    e.mem.set_u32(head, item);
    e.register_double(TEXT_LIST_HEAD, move |_, _| head.into_ret());
    e.register_double(CURRENT_TIME, |_, _| 10u32.into_ret());
    let text = e.mem.alloc(4);
    e.mem.set_u8(text, b'>');
    e.register_double(ANIMATING_TEXT_TEXT, move |_, _| text.into_ret());
    let mut lengths = [1u32, 3].into_iter();
    e.register_double(TEXT_LENGTH, move |_, _| lengths.next().unwrap().into_ret());
    e.register_double(ANIMATING_TEXT_DELAY, |_, _| 100u32.into_ret());
    e.register_double(AUDIO_SOUND_BY_NAME, |_, _| 0x5500u32.into_ret());
    args![0x5000u32].to_vec()
}

fn prepare_load_topics_list_builds_one_item_per_topic(e: &mut Engine) -> Vec<u32> {
    dialog_menu_engine(e);
    dialog_menu_stub(
        e,
        &[
            FORMAT,
            COPY,
            APPEND,
            STRING_CHARS,
            TILE_SET_NAME,
            TILE_SET_INT,
            TILE_SET_FLOAT,
            TILE_FLAG_SETTER,
            ADD_USER_TRAIT,
            MISC_STAT_INCREMENT,
        ],
    );
    e.register_double(TEXT_TO_TRAIT, |_, a| (a[0] & 0xfff).into_ret());
    e.register_double(TILE_GET_FLOAT, |_, _| dialog_menu_st0(30.0));
    e.register_double(GET_CLAMPED_ACTOR_VALUE, |_, _| 40u32.into_ret());
    e.register_double(CONDITION_VALUE, |_, _| dialog_menu_st0(50.0));
    e.register_double(CONDITIONS, |e, a| e.mem.u32(a[0] + 0x30).into_ret());
    e.register_double(CONDITION_DATA, |_, a| a[0].into_ret());

    e.register_double(TOPICS_FIRST_TOPIC, |e, _| {
        e.mem.set_u32(0x011d_8f20, 0);
        1u32.into_ret()
    });
    e.register_double(TOPICS_NEXT_TOPIC, |e, _| {
        let index = e.mem.u32(0x011d_8f20) + 1;
        e.mem.set_u32(0x011d_8f20, index);
        u32::from(index < 2).into_ret()
    });
    e.register_double(TOPICS_GET_CURRENT_TOPIC, |e, _| {
        let index = e.mem.u32(0x011d_8f20);
        e.mem.u32(0x011d_8f24 + 4 * index).into_ret()
    });
    let list_vtable = e.mem.alloc(0x20);
    e.mem.set_u32(list_vtable + 0x1c, 0x00ab_001c);
    e.register_double(0x00ab_001c, |_, _| Ret::default());
    let this = dialog_menu_menu(e);
    e.mem.set_u32(this.addr() + 0x40, list_vtable);
    e.mem.set_u32(this.addr() + 4, 0x6100);
    e.mem.set_u32(this.addr() + 0x3c, 0x603c);
    e.mem.set_u32(this.addr() + 0x40 + 0x14, 0x6014);
    e.set(this, DialogMenu::pTopicManager, 0x6200);
    e.set_global(CURRENT_VALUE_TRAIT, 0x2d8u32);
    e.map(TIMER & !0xfff, 0x1000);
    let player = e.mem.alloc(0x100);
    e.set_global(PLAYER_CHARACTER, player);
    let first = e.mem.alloc(0x30);
    let first_info = e.mem.alloc(0x50);
    let prompt = e.mem.alloc(0x20);
    e.mem.set_u32(first + 0x18, first_info);
    e.mem.set_u32(first_info + 0x40, prompt);
    e.mem.set_u8(prompt + 4, 0x55);
    let condition = e.mem.alloc(8);
    e.mem.set_u16(condition, 0xe);
    e.mem.set_u32(condition + 4, 0x20);
    let node = e.mem.alloc(8);
    e.mem.set_u32(node, condition);
    e.mem.set_u32(first_info + 0x30, node);
    e.mem.set_u8(first + 0x25, 1);
    let second = e.mem.alloc(0x30);
    let second_info = e.mem.alloc(0x50);
    e.mem.set_u32(second + 0x18, second_info);
    e.mem.set_u32(second, 0x0101_2222);
    e.mem.set_u32(0x011d_8f24, first);
    e.mem.set_u32(0x011d_8f28, second);
    args![this].to_vec()
}

fn prepare_do_idle_does_nothing_while_paused_and_moves_services_on(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, _speaker, _player) = idle_engine(e);
    e.set(this, DialogMenu::bPaused, 1);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0076_2950, &args![this]);

    e.set(this, DialogMenu::bPaused, 0);
    e.set(this, DialogMenu::eDialogState, 2);
    e.set(this, DialogMenu::bInServiceMenu, 1);
    e.set(this, DialogMenu::bDoServiceLoad, 1);
    e.set(this, DialogMenu::fPercentZoomed, 0.5);
    args![this].to_vec()
}

fn prepare_do_idle_counts_the_countdown_down_then_waits_for_the_speaker(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, speaker, _) = idle_engine(e);
    e.set(this, DialogMenu::eDialogState, 3);
    e.set_global(COUNTDOWN, 1.0f32);
    e.set_global(ZOOM_PERCENT, 50.0f32);
    e.set(this, DialogMenu::fPercentZoomed, 1.0);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0076_2950, &args![this]);

    e.set_global(COUNTDOWN, 0.0f32);
    e.mem.set_u8(speaker + 0x7c, 1);
    e.map(TIMER & !0xfff, 0x1000);
    e.mem.set_u32(TIMER + 0x14, 777);
    args![this].to_vec()
}

fn prepare_do_idle_closes_when_the_speaker_has_no_process_and_ends_the_fade(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, _speaker, _player) = idle_engine(e);
    dialog_menu_stub(e, &[BS_AUDIO_INSTANCE, BS_AUDIO_EXIT_DIALOGUE]);
    e.set_global(0x011d_8f00, 0u32);
    e.set(this, DialogMenu::eDialogState, 1);
    let root = fake_object(e, 5);
    e.mem.set_u32(this.addr() + 4, root);
    e.set(this, DialogMenu::fElapsedSecs, 0.25);
    e.set(this, DialogMenu::bIsIn3rdPerson, 1);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x0076_2950, &args![this]);

    e.set(this, DialogMenu::fElapsedSecs, 0.5);
    args![this].to_vec()
}

fn prepare_load_next_screen_shows_a_response(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (this, topic, _speaker) = screen_engine(e);
    e.set_global(0x011d_8f10, topic);
    let response = e.mem.alloc(8);
    e.mem.set_u32(response, 0x0101_5000);
    e.set_global(0x011d_8f14, response);
    e.set_global(SHOWING_TEXT_TRAIT, 0x5d4u32);
    if stage == 0 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x0076_2ff0, &args![this, 0u32]);
    let _ = dialog_menu_calls_to(&e, FORMAT);

    let _ = dialog_menu_calls_to(&e, COPY);

    let _ = dialog_menu_calls_to(&e, TILE_SET_STRING);

    e.set(this, DialogMenu::bPaused, 1);
    args![this, 0u32].to_vec()
}

fn prepare_load_next_screen_closes_without_responses_and_a_goodbye(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, _, _) = screen_engine(e);
    e.set(this, DialogMenu::eGoodbyeState, 1);
    if stage == 0 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x0076_2ff0, &args![this, 0u32]);

    e.set(this, DialogMenu::bInServiceMenu, 1);
    e.set(this, DialogMenu::eDialogState, 0);
    args![this, 0u32].to_vec()
}

fn prepare_load_next_screen_follows_a_new_info_and_loads_again(e: &mut Engine) -> Vec<u32> {
    let (this, topic, _) = screen_engine(e);
    dialog_menu_stub(
        e,
        &[
            TESOBJECTREFR_TEST_BIT_3_AT_25,
            INFO_RUN_RESULT,
            LIST_APPEND,
            TOPICS_SET_LIST,
            TOPICS_GET_GREETING,
            TOPICS_PROCESS_CURRENT_TOPIC,
            TOPIC_BIT_0,
            TES_TOPIC_GET_TOPIC,
        ],
    );
    e.register_double(NEXT_DIALOG_INFO, |_, _| 0x4500u32.into_ret());
    e.register_double(ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(LIST_CONSTRUCT, |_, a| a[0].into_ret());

    e.register_double(TOPIC_CONSTRUCT, |e, a| {
        let info = e.mem.alloc(0x50);
        e.mem.set_u32(a[0] + 0x18, info);

        let response = e.mem.alloc(8);
        e.mem.set_u32(0x011d_8f14, response);
        a[0].into_ret()
    });
    e.set_global(0x011d_8f10, topic);
    e.set_global(LAST_INFO, 0x4400u32);
    args![this, 0u32].to_vec()
}

fn prepare_create_returns_an_open_menu_or_fails_early(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (speaker, _, this) = create_engine(e);
    e.register_double(TILE_GET_MENU_BY_CLASS, |_, _| 0x9999u32.into_ret());
    if stage == 0 {
        return args![speaker, 0u32, 0u32].to_vec();
    }

    e.call(0x0076_1a20, &args![speaker, 0u32, 0u32]);
    e.register_double(TILE_GET_MENU_BY_CLASS, |_, _| Ret::default());
    if stage == 1 {
        return args![0u32, 0u32, 0u32].to_vec();
    }

    e.call(0x0076_1a20, &args![0u32, 0u32, 0u32]);

    e.register_double(TILE_GET_MENU, move |_, _| this.addr().into_ret());
    e.register_double(0x00ab_0034, |_, _| 0x3f0u32.into_ret());
    if stage == 2 {
        return args![speaker, 0u32, 0u32].to_vec();
    }

    e.call(0x0076_1a20, &args![speaker, 0u32, 0u32]);

    e.register_double(0x00ab_0034, |_, _| 0x3f1u32.into_ret());
    e.mem.set_u32(this.addr() + 0x38, 0);
    args![speaker, 0u32, 0u32].to_vec()
}

fn prepare_create_sets_the_menu_up_and_shows_the_tutorial(e: &mut Engine) -> Vec<u32> {
    let (speaker, _player, this) = create_engine(e);
    e.register_double(TILE_GET_MENU, move |_, _| this.addr().into_ret());

    let object = e.mem.alloc(0x100);
    e.mem.set_u32(0x011d_8f00, object);
    e.register_double(slot(1, 0x1ac), |e, _| e.mem.u32(0x011d_8f00).into_ret());
    e.register_double(slot(1, 0x100), |_, _| 1u32.into_ret());
    e.register_double(slot(1, 0x274), |_, _| 1u32.into_ret());
    args![speaker, 0x55u32, 0u32].to_vec()
}

#[test]
fn interaction_container_tiles_ready() {
    Diff::new(entry!(
        0x0075_b710,
        inventory_dialog::container_tiles_ready(Ptr<ContainerMenu>) -> bool
    ))
    .goes_by_address(INTERACTION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_class_tiles_and_deleting_destructor(e, 0),
        1 => prepare_class_tiles_and_deleting_destructor(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_inventory_tiles_ready() {
    Diff::new(entry!(
        0x0077_ff90,
        inventory_dialog::inventory_tiles_ready(Ptr<InventoryMenu>) -> bool
    ))
    .goes_by_address(INTERACTION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_class_tiles_and_current_tab_byte(e, 0),
        1 => prepare_class_tiles_and_current_tab_byte(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_dialog_tiles_ready() {
    Diff::new(entry!(
        0x0076_20f0,
        inventory_dialog::dialog_tiles_ready(Ptr<DialogMenu>) -> bool
    ))
    .goes_by_address(INTERACTION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_small_accessors(e, 4),
        1 => prepare_the_small_accessors(e, 5),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_dialog_menu_attach_tile_by_id() {
    Diff::new(entry!(
        0x0076_1900,
        inventory_dialog::dialog_menu_attach_tile_by_id(Ptr<DialogMenu>, i32, u32)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_small_accessors(e, 0),
        1 => prepare_the_small_accessors(e, 1),
        2 => prepare_the_small_accessors(e, 2),
        3 => prepare_the_small_accessors(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_object_value_enabled() {
    Diff::new(entry!(0x007d_1360, inventory_dialog::object_value_enabled(Ptr) -> bool))
        .goes_by_address(INTERACTION_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_the_object_word_accessors(e, 0),
            1 => prepare_the_object_word_accessors(e, 1),
            2 => prepare_the_object_word_accessors(e, 2),
            3 => prepare_the_object_word_accessors(e, 3),
            4 => prepare_the_object_word_accessors(e, 4),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn interaction_advance_response() {
    Diff::new(entry!(0x0083_e0c0, inventory_dialog::advance_response(Ptr) -> bool))
        .goes_by_address(INTERACTION_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_the_response_iteration(e, 0),
            1 => prepare_the_response_iteration(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn interaction_list_box_int_is_enabled() {
    Diff::new(entry!(
        0x0076_4e40,
        inventory_dialog::list_box_int_is_enabled(Ptr<ListBox>) -> bool
    ))
    .goes_by_address(INTERACTION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_highlight_and_is_enabled_need_an_enabled_container(e))
    .run()
    .assert_same();
}

#[test]
fn interaction_computers_menu_animating_text_manager_force_finish() {
    Diff::new(entry!(
        0x0075_9f50,
        inventory_dialog::computers_menu_animating_text_manager_force_finish(Ptr)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_force_finish_finishes_every_item(e))
    .run()
    .assert_same();
}

#[test]
fn interaction_first_empty_slot() {
    Diff::new(entry!(0x0075_7e30, inventory_dialog::first_empty_slot(Ptr, Ptr) -> bool))
        .goes_by_address(INTERACTION_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_first_empty_slot_finds_the_first_empty_slot(e, 0),
            1 => prepare_first_empty_slot_finds_the_first_empty_slot(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn interaction_list_box_int_num_unfiltered() {
    Diff::new(entry!(
        0x0076_5340,
        inventory_dialog::list_box_int_num_unfiltered(Ptr<ListBox>) -> i32
    ))
    .goes_by_address(INTERACTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_num_unfiltered_subtracts_the_filtered_count(e, 0),
        1 => prepare_num_unfiltered_subtracts_the_filtered_count(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_list_box_int_get_highlight_target() {
    Diff::new(entry!(
        0x0076_4a70,
        inventory_dialog::list_box_int_get_highlight_target(Ptr<ListBox>, u32) -> u32
    ))
    .goes_by_address(INTERACTION_CALLS)
    .translation_calls_plainly(&[0x0076_4e40])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_highlight_target_steps_and_skips_disabled_items(e, 0),
        1 => prepare_highlight_target_steps_and_skips_disabled_items(e, 1),
        2 => prepare_highlight_target_steps_and_skips_disabled_items(e, 2),
        3 => prepare_highlight_target_steps_and_skips_disabled_items(e, 3),
        4 => prepare_highlight_target_pages_by_the_scroll_delta(e, 0),
        5 => prepare_highlight_target_pages_by_the_scroll_delta(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_list_box_terminal_menu_item_num_unfiltered() {
    Diff::new(entry!(
        0x0075_b020,
        inventory_dialog::list_box_terminal_menu_item_num_unfiltered(Ptr<ListBox>) -> i32
    ))
    .goes_by_address(INTERACTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_num_unfiltered_subtracts_the_truncated_filtered_count(e))
    .run()
    .assert_same();
}

#[test]
fn interaction_list_box_int_synchronize() {
    Diff::new(entry!(
        0x0076_4930,
        inventory_dialog::list_box_int_synchronize(Ptr<ListBox>)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .translation_calls_plainly(&[0x0076_4ef0, 0x0076_5210, 0x0076_5340])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_synchronize_numbers_the_unfiltered_items(e))
    .run()
    .assert_same();
}

#[test]
fn interaction_inventory_menu_do_idle() {
    Diff::new(entry!(
        0x0078_1ba0,
        inventory_dialog::inventory_menu_do_idle(Ptr<InventoryMenu>)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_do_idle_does_nothing_unless_on_top(e),
        1 => prepare_do_idle_fills_the_card_for_the_first_tab(e),
        2 => prepare_do_idle_assigns_the_item_when_the_wheel_highlight_ends(e),
        3 => prepare_do_idle_refuses_a_broken_item(e),
        4 => prepare_do_idle_number_key_opens_the_wheel_on_its_slot(e),
        5 => prepare_do_idle_closes_the_wheel_without_a_key_and_clicks_on_control_1(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_container_menu_do_click() {
    Diff::new(entry!(
        0x0075_be80,
        inventory_dialog::container_menu_do_click(Ptr<ContainerMenu>, i32, u32)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .translation_calls_plainly(&[
        0x0075_b750,
        0x0075_baf0,
        0x0075_c280,
        0x0075_cc90,
        0x0075_d6b0,
        0x0075_dc80,
        0x0075_e380,
        0x0075_e8c0,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_do_click_steps_the_items_filter_until_something_shows(e),
        1 => prepare_do_click_take_all_and_close(e, 0),
        2 => prepare_do_click_take_all_and_close(e, 1),
        3 => prepare_do_click_on_a_big_stack_opens_the_quantity_menu(e),
        4 => prepare_jip_o9_keys_take_straight_to_the_callback(e, 0),
        5 => prepare_jip_o9_keys_take_straight_to_the_callback(e, 1),
        6 => prepare_jip_o9_keys_take_straight_to_the_callback(e, 2),
        7 => prepare_jip_o9_keys_take_straight_to_the_callback(e, 3),
        8 => prepare_jip_o9_skips_the_weightless_test(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_inventory_menu_create() {
    Diff::new(entry!(0x0077_fc10, inventory_dialog::inventory_menu_create() -> u32))
        .goes_by_address(INTERACTION_CALLS)
        .translation_calls_plainly(&[0x0077_ff90])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_inventory_create_sets_up_the_menu(e),
            1 => prepare_inventory_create_reports_missing_tiles(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn interaction_inventory_menu_do_enter() {
    Diff::new(entry!(
        0x0078_0ff0,
        inventory_dialog::inventory_menu_do_enter(Ptr<InventoryMenu>, i32, u32)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .translation_calls_plainly(&[0x0078_1680, 0x0078_1860])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_enter_and_leave_the_list(e, 0),
        1 => prepare_enter_and_leave_the_list(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_container_menu_update_item_in_list() {
    Diff::new(entry!(
        0x0075_cc90,
        inventory_dialog::container_menu_update_item_in_list(Ptr<ContainerMenu>, u32, u32, u32)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_update_item_in_list_re_adds_the_group(e, 0),
        1 => prepare_update_item_in_list_re_adds_the_group(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_container_menu_create() {
    Diff::new(entry!(0x0075_b310, inventory_dialog::container_menu_create(u32, i32) -> u32))
        .goes_by_address(INTERACTION_CALLS)
        .translation_calls_plainly(&[0x0075_b710, 0x0075_bc80, 0x0075_c280, 0x0075_cc90])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_create_needs_a_reference_except_in_mode_4(e),
            1 => prepare_create_sets_up_the_menu(e),
            2 => prepare_create_reports_missing_tiles(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn interaction_list_box_terminal_menu_item_synchronize() {
    Diff::new(entry!(
        0x0075_aa50,
        inventory_dialog::list_box_terminal_menu_item_synchronize(Ptr<ListBox>)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .translation_calls_plainly(&[0x0075_abd0, 0x0075_aef0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_synchronize_numbers_the_unfiltered_tiles(e))
    .run()
    .assert_same();
}

#[test]
fn interaction_inventory_menu_sort_func() {
    Diff::new(entry!(0x0078_24e0, inventory_dialog::inventory_menu_sort_func(u32, u32) -> i32))
        .goes_by_address(INTERACTION_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_sort_by_name_then_health_then_worn(e, 0),
            1 => prepare_sort_by_name_then_health_then_worn(e, 1),
            2 => prepare_sort_by_name_then_health_then_worn(e, 2),
            3 => prepare_sort_by_name_then_health_then_worn(e, 3),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn interaction_list_box_int_remove_all() {
    Diff::new(entry!(
        0x0076_46d0,
        inventory_dialog::list_box_int_remove_all(Ptr<ListBox>)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .translation_calls_plainly(&[0x0076_4ef0, 0x0076_5210, 0x0076_5340])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_remove_all_deletes_every_item_and_resets(e))
    .run()
    .assert_same();
}

#[test]
fn interaction_blink_cursor() {
    Diff::new(entry!(0x0075_85a0, inventory_dialog::blink_cursor(Ptr)))
        .goes_by_address(INTERACTION_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_the_cursor_blinks_on_its_interval(e, 0),
            1 => prepare_the_cursor_blinks_on_its_interval(e, 1),
            2 => prepare_the_cursor_blinks_on_its_interval(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn interaction_list_box_terminal_menu_item_remove_all() {
    Diff::new(entry!(
        0x0075_a3b0,
        inventory_dialog::list_box_terminal_menu_item_remove_all(Ptr<ListBox>)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .translation_calls_plainly(&[0x0075_abd0, 0x0075_aef0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_remove_all_deletes_the_items_and_their_tiles(e, 0),
        1 => prepare_remove_all_deletes_the_items_and_their_tiles(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_container_menu_init_func() {
    Diff::new(entry!(
        0x0075_d160,
        inventory_dialog::container_menu_init_func(u32, u32)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_init_func_marks_worn_items_and_counts(e))
    .run()
    .assert_same();
}

#[test]
fn interaction_container_menu_set_filter_mode_title() {
    Diff::new(entry!(
        0x0075_e380,
        inventory_dialog::container_menu_set_filter_mode_title(Ptr<ContainerMenu>, u32)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .translation_calls_plainly(&[0x0075_e8c0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_set_filter_mode_title_upper_cases_and_writes(e, 0),
        1 => prepare_set_filter_mode_title_upper_cases_and_writes(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_container_menu_do_gamepad() {
    Diff::new(entry!(
        0x0075_d250,
        inventory_dialog::container_menu_do_gamepad(Ptr<ContainerMenu>, i32, u32) -> bool
    ))
    .goes_by_address(INTERACTION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_do_gamepad_clicks_filters_and_enters_the_other_list(e, 0),
        1 => prepare_do_gamepad_clicks_filters_and_enters_the_other_list(e, 1),
        2 => prepare_do_gamepad_clicks_filters_and_enters_the_other_list(e, 2),
        3 => prepare_do_gamepad_clicks_filters_and_enters_the_other_list(e, 3),
        4 => prepare_do_gamepad_clicks_filters_and_enters_the_other_list(e, 4),
        5 => prepare_do_gamepad_clicks_filters_and_enters_the_other_list(e, 5),
        6 => prepare_do_gamepad_clicks_filters_and_enters_the_other_list(e, 6),
        7 => prepare_do_gamepad_clicks_filters_and_enters_the_other_list(e, 7),
        8 => prepare_do_gamepad_clicks_filters_and_enters_the_other_list(e, 8),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_inventory_menu_do_gamepad() {
    Diff::new(entry!(
        0x0078_2190,
        inventory_dialog::inventory_menu_do_gamepad(Ptr<InventoryMenu>, i32, u32) -> bool
    ))
    .goes_by_address(INTERACTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_gamepad_buttons(e, 0),
        1 => prepare_gamepad_buttons(e, 1),
        2 => prepare_gamepad_buttons(e, 2),
        3 => prepare_gamepad_buttons(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_list_box_int_set_total_list_height() {
    Diff::new(entry!(
        0x0076_5210,
        inventory_dialog::list_box_int_set_total_list_height(Ptr<ListBox>)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .translation_calls_plainly(&[0x0076_5340])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_set_total_list_height_counts_scroll_steps(e, 0),
        1 => prepare_set_total_list_height_counts_scroll_steps(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_inventory_menu_update_buttons() {
    Diff::new(entry!(
        0x0078_1680,
        inventory_dialog::inventory_menu_update_buttons(Ptr<InventoryMenu>)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .translation_calls_plainly(&[0x0078_1860])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_buttons_for_a_selected_weapon(e))
    .run()
    .assert_same();
}

#[test]
fn interaction_container_menu_display_container_menu_subtitle() {
    Diff::new(entry!(
        0x0075_eea0,
        inventory_dialog::container_menu_display_container_menu_subtitle(
            Ptr<ContainerMenu>,
            u32,
            u32,
            u32,
            u32,
            u32,
        )
    ))
    .goes_by_address(INTERACTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_subtitle_time_comes_from_the_sound_or_the_text(e, 0),
        1 => prepare_the_subtitle_time_comes_from_the_sound_or_the_text(e, 1),
        2 => prepare_the_subtitle_time_comes_from_the_sound_or_the_text(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_container_menu_close() {
    Diff::new(entry!(
        0x0075_b750,
        inventory_dialog::container_menu_close()
    ))
    .goes_by_address(INTERACTION_CALLS)
    .translation_calls_plainly(&[0x0075_baf0])
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_close_in_mode_1_plays_the_close_sound_and_fades_out(e),
        1 => prepare_close_while_pickpocketing_raises_the_alarm(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_computers_menu_finish_intro() {
    Diff::new(entry!(
        0x0075_8d30,
        inventory_dialog::computers_menu_finish_intro(Ptr)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .translation_calls_plainly(&[0x0075_86e0, 0x0075_9f50, 0x0075_a110])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_finish_intro_centres_the_welcome_lines(e))
    .run()
    .assert_same();
}

#[test]
fn interaction_list_box_terminal_menu_item_get_highlight_target() {
    Diff::new(entry!(
        0x0075_a680,
        inventory_dialog::list_box_terminal_menu_item_get_highlight_target(
            Ptr<ListBox>,
            u32,
        ) -> u32
    ))
    .goes_by_address(INTERACTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_highlight_target_moves_to_the_next_enabled_tile(e, 0),
        1 => prepare_the_highlight_target_moves_to_the_next_enabled_tile(e, 1),
        2 => prepare_the_highlight_target_moves_to_the_next_enabled_tile(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_container_menu_do_enter() {
    Diff::new(entry!(
        0x0075_cd70,
        inventory_dialog::container_menu_do_enter(Ptr<ContainerMenu>, i32, u32)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_do_enter_switches_lists_and_shows_the_item(e, 0),
        1 => prepare_do_enter_switches_lists_and_shows_the_item(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_computers_menu_display_intro() {
    Diff::new(entry!(
        0x0075_8ad0,
        inventory_dialog::computers_menu_display_intro(Ptr)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_display_intro_writes_one_star_per_hack_point(e))
    .run()
    .assert_same();
}

#[test]
fn interaction_inventory_menu_init_func() {
    Diff::new(entry!(
        0x0078_2850,
        inventory_dialog::inventory_menu_init_func(u32, u32)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_init_names_a_stack_and_marks_a_worn_item(e))
    .run()
    .assert_same();
}

#[test]
fn interaction_list_box_int_update_highlight_box_pos() {
    Diff::new(entry!(
        0x0076_4ef0,
        inventory_dialog::list_box_int_update_highlight_box_pos(Ptr<ListBox>)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_update_highlight_box_pos_follows_the_highlighted_tile(e))
    .run()
    .assert_same();
}

#[test]
fn interaction_container_menu_take_all_fn() {
    Diff::new(entry!(
        0x0075_da60,
        inventory_dialog::container_menu_take_all_fn(u32, u32)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_take_all_moves_an_item_and_checks_a_pickpocket(e, 0),
        1 => prepare_take_all_moves_an_item_and_checks_a_pickpocket(e, 1),
        2 => prepare_take_all_returns_a_dropped_item_and_skips_a_disabled_one(e, 0),
        3 => prepare_take_all_returns_a_dropped_item_and_skips_a_disabled_one(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_inventory_menu_is_item_repairable() {
    Diff::new(entry!(
        0x0078_1860,
        inventory_dialog::inventory_menu_is_item_repairable(Ptr<InventoryMenu>, u32) -> bool
    ))
    .goes_by_address(INTERACTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_repairable_stack_and_group(e, 0),
        1 => prepare_repairable_stack_and_group(e, 1),
        2 => prepare_repairable_stack_and_group(e, 2),
        3 => prepare_repairable_stack_and_group(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_container_menu_switch_container() {
    Diff::new(entry!(
        0x0075_d6b0,
        inventory_dialog::container_menu_switch_container(Ptr<ContainerMenu>, u32, u32, i32)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_switch_container_moves_with_the_receivers_slot(e, 0),
        1 => prepare_switch_container_moves_with_the_receivers_slot(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_container_menu_set_container_title() {
    Diff::new(entry!(
        0x0075_e8c0,
        inventory_dialog::container_menu_set_container_title(Ptr<ContainerMenu>, u32)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_set_container_title_fits_or_truncates(e, 0),
        1 => prepare_set_container_title_fits_or_truncates(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_container_menu_play_reactivity_bark() {
    Diff::new(entry!(
        0x0075_ec60,
        inventory_dialog::container_menu_play_reactivity_bark(Ptr<ContainerMenu>, u32)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .translation_calls_plainly(&[0x0075_eea0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_a_reactivity_bark_speaks_and_shows_its_subtitle(e, 0),
        1 => prepare_a_reactivity_bark_speaks_and_shows_its_subtitle(e, 1),
        2 => prepare_a_reactivity_bark_with_a_voice_file_takes_the_actor_sound(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_inventory_menu_update_inventory_menu() {
    Diff::new(entry!(
        0x0078_2a90,
        inventory_dialog::inventory_menu_update_inventory_menu()
    ))
    .goes_by_address(INTERACTION_CALLS)
    .translation_calls_plainly(&[0x0077_ffd0, 0x0078_00c0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_update_does_nothing_without_a_ready_pipboy(e, 0),
        1 => prepare_update_does_nothing_without_a_ready_pipboy(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_list_box_int_add_item() {
    Diff::new(entry!(
        0x0076_4430,
        inventory_dialog::list_box_int_add_item(Ptr<ListBox>, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(INTERACTION_CALLS)
    .translation_calls_plainly(&[0x0076_4930, 0x0076_4ef0, 0x0076_5210, 0x0076_5340])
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
fn interaction_dialog_menu_do_click() {
    Diff::new(entry!(
        0x0076_24f0,
        inventory_dialog::dialog_menu_do_click(Ptr<DialogMenu>, i32, u32)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .translation_calls_plainly(&[
        0x0076_2160,
        0x0076_2ff0,
        0x0076_38b0,
        0x0076_4430,
        0x0076_4930,
        0x0076_4ef0,
        0x0076_5210,
        0x0076_5340,
        0x0083_e0c0,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_do_click_ignores_closed_states_and_recent_input(e, 0),
        1 => prepare_do_click_ignores_closed_states_and_recent_input(e, 1),
        2 => prepare_do_click_ignores_closed_states_and_recent_input(e, 2),
        3 => prepare_do_click_on_a_challenge_topic_loads_the_challenged_screen(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_show_note_page() {
    Diff::new(entry!(
        0x0075_90c0,
        inventory_dialog::show_note_page(Ptr, u32)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .translation_calls_plainly(&[0x0075_9f50])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_a_text_note_shows_a_page_and_moves_on(e, 0),
        1 => prepare_a_text_note_shows_a_page_and_moves_on(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_container_menu_update_lists() {
    Diff::new(entry!(
        0x0075_c280,
        inventory_dialog::container_menu_update_lists(Ptr<ContainerMenu>, u32)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .translation_calls_plainly(&[0x0075_cc90])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_update_lists_refills_both_lists_and_restores_the_current_one(e))
    .run()
    .assert_same();
}

#[test]
fn interaction_dialog_menu_close() {
    Diff::new(entry!(0x0076_2160, inventory_dialog::dialog_menu_close()))
        .goes_by_address(INTERACTION_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_close_without_an_open_menu_only_leaves_the_dialogue(e),
            1 => prepare_close_runs_the_info_result_and_fades_out(e, 0),
            2 => prepare_close_runs_the_info_result_and_fades_out(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn interaction_computers_menu_create() {
    Diff::new(entry!(0x0075_7b70, inventory_dialog::computers_menu_create(u32) -> u32))
        .goes_by_address(INTERACTION_CALLS)
        .translation_calls_plainly(&[
            0x0075_7e30,
            0x0075_86e0,
            0x0075_8ad0,
            0x0075_8d30,
            0x0075_9f50,
            0x0075_a110,
        ])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_create_runs_the_intro_of_a_locked_terminal(e),
            1 => prepare_create_reports_a_missing_slot_and_a_missing_reference(e, 0),
            2 => prepare_create_reports_a_missing_slot_and_a_missing_reference(e, 1),
            3 => prepare_create_deletes_a_menu_of_another_class(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn interaction_list_available_items() {
    Diff::new(entry!(
        0x0075_86e0,
        inventory_dialog::list_available_items(Ptr, u8)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .translation_calls_plainly(&[0x0075_9f50, 0x0075_a110])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_list_available_items_lists_the_items_whose_conditions_hold(e))
    .run()
    .assert_same();
}

#[test]
fn interaction_container_menu_item_select_callback() {
    Diff::new(entry!(
        0x0075_dc80,
        inventory_dialog::container_menu_item_select_callback(i32)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .translation_calls_plainly(&[
        0x0075_b750,
        0x0075_baf0,
        0x0075_c280,
        0x0075_cc90,
        0x0075_d6b0,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_item_select_callback_moves_the_item(e),
        1 => prepare_item_select_callback_refuses_a_disabled_tile(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_computers_menu_do_click() {
    Diff::new(entry!(
        0x0075_7f70,
        inventory_dialog::computers_menu_do_click(Ptr, i32, u32)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .translation_calls_plainly(&[
        0x0075_86e0,
        0x0075_8d30,
        0x0075_90c0,
        0x0075_9f50,
        0x0075_a110,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_clicking_the_screen_redisplays_the_items(e, 0),
        1 => prepare_clicking_the_screen_redisplays_the_items(e, 1),
        2 => prepare_clicking_an_item_with_a_note_adds_it_and_runs_its_activation(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_computers_menu_animating_text_manager_update() {
    Diff::new(entry!(
        0x0075_98d0,
        inventory_dialog::computers_menu_animating_text_manager_update(Ptr)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_update_moves_the_cursor_after_the_current_line(e),
        1 => prepare_update_spreads_the_typing_sounds_of_a_prompt_line(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_dialog_menu_load_topics_list() {
    Diff::new(entry!(
        0x0076_38b0,
        inventory_dialog::dialog_menu_load_topics_list(Ptr<DialogMenu>)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .translation_calls_plainly(&[
        0x0076_4430,
        0x0076_4930,
        0x0076_4ef0,
        0x0076_5210,
        0x0076_5340,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_load_topics_list_builds_one_item_per_topic(e))
    .run()
    .assert_same();
}

#[test]
fn interaction_dialog_menu_do_idle() {
    Diff::new(entry!(
        0x0076_2950,
        inventory_dialog::dialog_menu_do_idle(Ptr<DialogMenu>)
    ))
    .goes_by_address(INTERACTION_CALLS)
    .translation_calls_plainly(&[
        0x0076_2160,
        0x0076_2ff0,
        0x0076_38b0,
        0x0076_4430,
        0x0076_4930,
        0x0076_4ef0,
        0x0076_5210,
        0x0076_5340,
        0x0083_e0c0,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_do_idle_does_nothing_while_paused_and_moves_services_on(e, 0),
        1 => prepare_do_idle_does_nothing_while_paused_and_moves_services_on(e, 1),
        2 => prepare_do_idle_counts_the_countdown_down_then_waits_for_the_speaker(e, 0),
        3 => prepare_do_idle_counts_the_countdown_down_then_waits_for_the_speaker(e, 1),
        4 => prepare_do_idle_closes_when_the_speaker_has_no_process_and_ends_the_fade(e, 0),
        5 => prepare_do_idle_closes_when_the_speaker_has_no_process_and_ends_the_fade(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_dialog_menu_load_next_screen() {
    Diff::new(entry!(
        0x0076_2ff0,
        inventory_dialog::dialog_menu_load_next_screen(Ptr<DialogMenu>, u8) -> u32
    ))
    .goes_by_address(INTERACTION_CALLS)
    .translation_calls_plainly(&[
        0x0076_2160,
        0x0076_38b0,
        0x0076_4430,
        0x0076_4930,
        0x0076_4ef0,
        0x0076_5210,
        0x0076_5340,
        0x0083_e0c0,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_load_next_screen_shows_a_response(e, 0),
        1 => prepare_load_next_screen_shows_a_response(e, 1),
        2 => prepare_load_next_screen_closes_without_responses_and_a_goodbye(e, 0),
        3 => prepare_load_next_screen_closes_without_responses_and_a_goodbye(e, 1),
        4 => prepare_load_next_screen_follows_a_new_info_and_loads_again(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn interaction_dialog_menu_create() {
    Diff::new(entry!(0x0076_1a20, inventory_dialog::dialog_menu_create(u32, u32, u32) -> u32))
        .goes_by_address(INTERACTION_CALLS)
        .translation_calls_plainly(&[
            0x0076_20f0,
            0x0076_2160,
            0x0076_2ff0,
            0x0076_38b0,
            0x0076_4430,
            0x0076_4930,
            0x0076_4ef0,
            0x0076_5210,
            0x0076_5340,
            0x0083_e0c0,
        ])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_create_returns_an_open_menu_or_fails_early(e, 0),
            1 => prepare_create_returns_an_open_menu_or_fails_early(e, 1),
            2 => prepare_create_returns_an_open_menu_or_fails_early(e, 2),
            3 => prepare_create_returns_an_open_menu_or_fails_early(e, 3),
            4 => prepare_create_sets_the_menu_up_and_shows_the_tutorial(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

fn never(_: &mut Engine, _: &[u32]) -> Option<u32> {
    panic!("a seam asked with its bit clear")
}

fn nothing(_: &mut Engine, _: &[u32]) -> Option<u32> {
    None
}

fn keyed(_: &mut Engine, w: &[u32]) -> Option<u32> {
    Some(w[0] - 2)
}

fn skip(_: &mut Engine, _: &[u32]) -> Option<u32> {
    Some(1)
}
