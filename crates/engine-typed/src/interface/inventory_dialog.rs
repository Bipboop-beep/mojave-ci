//! Inventory, container, dialog and terminal menu state.

use super::bits;
use super::character_menus::node_item;
use super::character_menus::word_at_four;
use super::components::component_is_visible as is_visible;
use super::components::component_set_int as dialog_set_int;
use super::components::component_set_int as set_int;
use super::components::component_set_trait_from_int as inventory_set_trait_from_int;
use super::components::component_set_trait_from_int as set_trait_from_int;
use super::control::component_float_trait as get_float;
use super::control::component_ftol as ftol;
use super::control::component_get_value as get_value;
use super::control::component_set_string as set_string;
use super::framed::component_now as now;
use super::map_menu_p3::above;
use super::map_menu_p3::field as inventory_tile_at;
use super::map_menu_p3::field as word;
use super::map_menu_p3::field as tile_at;
use super::menu_navigation::component_get_value_q as get_value_q;
use crate::interface::menu_lists::node_item as dialog_node_item;
use crate::interface::menu_lists::node_next;
use engine_core::args;
use engine_core::prelude::*;
layout! {


    pub struct ContainerMenu: 0x10c {

        0x74 pContainerRef: u32,

        0x80 eContainerMode: i32,

        0x84 iValueStolen: i32,

        0x88 bPickPocketTallied: u8,

        0x89 bPickpocketFail: u8,

        0x8C eItemsFilterMode: i32,

        0x90 eContainerFilterMode: i32,

        0x94 eFilterSound: i32,

        0xF8 plbCurrListbox: u32,

        0xFC m_nTimeToClearSubtitle: u32,
    }
}
layout! {


    pub struct InventoryMenu: 0x124 {

        0x84 iCurrTab: i32,
    }
}
layout! {


    pub struct DialogMenu: 0x13c {

        0x28 eDialogState: u32,

        0x2C eGoodbyeState: u32,

        0x30 pTiles: u32,

        0x40 lbResponseList: u32,

        0x70 pTopicManager: u32,

        0x74 hSpeechFile: u32,

        0x80 pSpeaker: u32,

        0x84 strCurrTopicID: u8,

        0x104 bResponseShown: u8,

        0x108 fElapsedSecs: f32,

        0x10C uiIgnoreInputStartTime: u32,

        0x128 fPercentZoomed: f32,

        0x12C pDepthOfFieldInstance: u32,

        0x130 bIsIn3rdPerson: u8,

        0x131 bPaused: u8,

        0x134 ePausedState: u32,

        0x138 bInServiceMenu: u8,

        0x139 bShowingTutorial: u8,

        0x13A bDoServiceLoad: u8,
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
#[derive(Clone, Copy)]
pub(super) struct StaticTrait {
    pub(super) guard: u32,
    pub(super) bit: u32,
    pub(super) cache: u32,
    pub(super) name: u32,
}
const ACTIVE_MINE_LIST: u32 = 0x78;
const ACTOR_VOICE_SOUND: u32 = 0x0093_3150;
const AMMO_IMAGE_SIZE: u32 = 0x0107_3ae0;
const AMMO_IMAGE_SIZE_OFFSET: u32 = 0x0104_f754;
const AMMO_IMAGE_X: u32 = 0x0107_3ae8;
const AMMO_IMAGE_X_OFFSET: u32 = 0x0107_3af0;
const APPAREL_LABEL_SETTING: u32 = 0x011d_478c;
const AUDIO_SOUND_BY_NAME: u32 = 0x00ad_7550;
const BADGE_FORMAT: u32 = 0x0102_0764;
const BLINK_GUARD: u32 = 0x011d_93d0;
const BLINK_INTERVAL: u32 = 0x011d_93cc;
const BLINK_INTERVAL_TEXT: u32 = 0x0107_2108;
const BLINK_TIME: u32 = 0x011d_93c8;
const BOTTOM_TEXT: u32 = 0x0106_f88c;
const BROKEN_ITEM_SETTING: u32 = 0x011d_3810;
const CAPS_LIMIT_FORMAT: u32 = 0x0107_3b1c;
const CAPS_LIMIT_SETTING: u32 = 0x011d_3a08;
const CHALLENGE_FORMAT: u32 = 0x0107_285c;
const CLOSE_SOUND: u32 = 0x0107_2278;
const COLOR_CONSTRUCT: u32 = 0x0041_4430;
const COMPANION_FULL_TOPIC: u32 = 0x0107_22dc;
const COMPARE_FUNC: u32 = 0x0075_d130;
const CONTAINER: u32 = 0xc8;
const CONTAINER_MENU: u32 = 0x011d_93f8;
const CONTAINER_MENU_CLASS: u32 = 0x3f0;
const COUNTDOWN: u32 = 0x011d_951c;
const COUNT_FORMAT: u32 = 0x0106_eb00;
const CREATION_FAILED_TEXT: u32 = 0x0107_2618;
const CURRENT_ITEM: u32 = 0x011d_93fc;
const CURRENT_VALUE_TEXT: u32 = 0x0107_02d8;
const CURRENT_VALUE_TRAIT: u32 = 0x011d_9504;
const DEBUG_MESSAGE: u32 = 0x005b_5e40;
const DEFAULT_ICON_SETTING: u32 = 0x011d_33f0;
const DEPTH_STACKING_A: u32 = 0x0107_04f0;
const DEPTH_STACKING_B: u32 = 0x0107_04e8;
const DIALOGUE_ITEM_CURRENT_RESPONSE: u32 = 0x0083_c820;
const DIALOG_ENABLED_TEXT: u32 = 0x0107_0244;
const DIALOG_GET_CLAMPED_ACTOR_VALUE: u32 = 0x0066_ef20;
const DIALOG_MENU_CLASS: u32 = 0x3f1;
const DIALOG_TWO_STRINGS_FORMAT: u32 = 0x0101_2058;
const DIALOG_VALUE_CALCULATE: u32 = 0x00a0_9410;
const DIALOG_VISIBLE_TEXT: u32 = 0x0107_25e4;
const DIALOG_VISIBLE_TRAIT: u32 = 0x011d_9508;
const DIALOG_ZERO_DOUBLE: u32 = 0x0101_2060;
const DISABLED_VALUE: u32 = 0x0102_e430;
const DOF_TRIGGER: u32 = 0x0052_a150;
const DOUBLE_ZERO: u32 = 0x0101_2060;
const DROPPED_ALPHA: u32 = 0x0101_e704;
const DROP_LABEL_SETTING_POINTER: u32 = 0x011d_5178;
const ELLIPSIS: u32 = 0x0107_2308;
const EMPTY_ICON: u32 = 0x0107_3aac;
const EMPTY_TEXT: u32 = 0x0101_1584;
const ENABLED_TEXT: u32 = 0x0107_0244;
const ENABLED_TRAIT: StaticTrait = StaticTrait {
    guard: 0x011d_959c,
    bit: 1,
    cache: 0x011d_9598,
    name: DIALOG_ENABLED_TEXT,
};
const EQUIP_LABEL_SETTING: u32 = 0x011d_3cdc;
const EXTRA_ENTRY_SETTING: u32 = 0x011d_3b20;
const FILE_TEMPLATE: u32 = 0x0107_204c;
const FILTER_MODE_FUNC: u32 = 0x0075_e650;
const FIRST_PASS_FILTER: u32 = 0x0075_cfc0;
const FIVE_HUNDRED_DOUBLE: u32 = 0x0103_01a8;
const IN_DIALOG_FLAG: u32 = 0x011d_9514;
const VATS_ENDED_FLAG: u32 = 0x011f_21d0;
const VATS_ENDED_THIRD_PERSON: u32 = 0x011f_21d1;
const FLOAT_PAIR: u32 = 0x0040_ebd0;
const FORMAT: u32 = 0x0040_6d00;
const FORM_BY_EDITOR_ID: u32 = 0x0048_3a00;
const FULL_HEALTH: u32 = 0x0101_7a40;
const GET_CLAMPED_ACTOR_FLOAT_VALUE: u32 = 0x0066_ef50;
const GET_CURRENT_AMMO: u32 = 0x0052_5980;
const GET_ITEM_GROUP: u32 = 0x004d_4b00;
const GET_REPAIR_ITEM_GROUP: u32 = 0x004d_4bd0;
const GET_STOLEN_VALUE: u32 = 0x0075_e240;
const HEALTH_CAP_SETTING: u32 = 0x011d_1020;
const HEALTH_THRESHOLD: u32 = 0x0102_f0f8;
const HEALTH_THRESHOLD_ARMOR: u32 = 0x0101_b268;
const HEIGHT_TEXT: u32 = 0x0107_27b0;
const HIGHLIGHT_BOX_TEXT: u32 = 0x0106_f898;
const HIGHLIGHT_Y_TEXT: u32 = 0x0106_f8c0;
const HIGHLIGHT_Y_TRAIT: StaticTrait = StaticTrait {
    guard: 0x011d_95a8,
    bit: 1,
    cache: 0x011d_95a4,
    name: HIGHLIGHT_Y_TEXT,
};
const HOT_KEY_WHEEL: u32 = 0xe8;
const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
const ICON_FOLDER: u32 = 0x0106_eb24;
const IMAGE_SIZE: u32 = 0x0107_2e3c;
const IMAGE_SPACE_GET_GET_HIT: u32 = 0x005d_2860;
const IMAGE_X: u32 = 0x0105_0280;
const INFO_RUN_RESULT: u32 = 0x0061_f170;
const INIT_FUNC: u32 = 0x0075_d160;
const INPUT_CONTROLS: u32 = 0x0087_7720;
const INPUT_GLOBALS: u32 = 0x011d_ea0c;
const INVALID_CHOICE_TEXT: u32 = 0x0107_2710;
const INVENTORY_COUNT_FORMAT: u32 = 0x0106_eb00;
const INVENTORY_CURRENT_ITEM: u32 = 0x011d_9ea8;
const INVENTORY_GET_INVENTORY_CHANGES: u32 = 0x004b_f220;
const INVENTORY_GET_ITEM_GROUP: u32 = 0x004d_4b00;
const INVENTORY_ITEM_GET_WORN: u32 = 0x004b_ddd0;
const INVENTORY_ITEM_TEMPLATE_NAME: u32 = 0x0107_39fc;
const INVENTORY_LIST: u32 = 0xb8;
const INVENTORY_MENU: u32 = 0x011d_9ea4;
const INVENTORY_MENU_CLASS: u32 = 0x3ea;
const INVENTORY_MENU_FILE: u32 = 0x0107_3a70;
const INVENTORY_MESSAGE_TIME: u32 = 0x0101_62c0;
const INVENTORY_MISSING_TILE_MESSAGE: u32 = 0x0107_3a18;
const INVENTORY_PLAYER: u32 = 0x011d_ea3c;
const INVENTORY_PLAY_MENU_SOUND: u32 = 0x0071_7280;
const INVENTORY_PRINT_MESSAGE: u32 = 0x005b_5e40;
const INVENTORY_SET_ITEM_CARD: u32 = 0x0071_9790;
const INVENTORY_SHOW_MESSAGE: u32 = 0x0070_52f0;
const INVENTORY_STACKING_TYPE_ONE: u32 = 0x0107_04f0;
const INVENTORY_STACKING_TYPE_TWO: u32 = 0x0107_04e8;
const INVENTORY_TAB_LABEL_TRAIT_NAME: u32 = 0x0106_ed20;
const INVENTORY_TRAIT_0XFA9: i32 = 0xfa9;
const INVENTORY_TRAIT_DEPTH: i32 = 0xfad;
const INVENTORY_TRAIT_STACKING_TYPE: i32 = 0xfa7;
const INVENTORY_TRAIT_STRING: i32 = 0xfc4;
const INVENTORY_TRAIT_VISIBLE: i32 = 0xfa3;
const INVENTORY_WEIGHT_FORMAT: u32 = 0x0107_3b20;
const INVENTORY_ZERO_DOUBLE: u32 = 0x0101_2060;
const ITEMS: u32 = 0x98;
const ITEM_BUTTONS: [u32; 5] = [0x40, 0x44, 0x4c, 0x74, 0x48];
const ITEM_ENTERED: u32 = 0x011a_002c;
const ITEM_GET_HEALTH: u32 = 0x004b_cdb0;
const ITEM_GET_ICON_ONE: u32 = 0x004b_e200;
const ITEM_GET_MOD_SLOTS: u32 = 0x004b_d820;
const ITEM_NAME_FORMAT: u32 = 0x0101_2058;
const ITEM_SELECT_CALLBACK: u32 = 0x0075_dc80;
const ITEM_TEMPLATE_NAME: u32 = 0x0107_04d4;
const ITEM_UPDATE_LIST: u32 = 0x11c;
const KEEP_ITEM_TILES: u32 = 0x011d_8909;
const KNOB_STEP_SETTING: u32 = 0x011d_b2f0;
const KNOB_TIME_SETTING: u32 = 0x011d_b358;
const LABEL_CHILD_NAME: u32 = 0x0107_3b00;
const LABEL_TRAIT_NAME: u32 = 0x0106_ed20;
const LANGUAGE_DEFAULT: u32 = 0x0101_8348;
const LANGUAGE_SETTING: u32 = 0x011c_3cb4;
const LARGEST_FLOAT: u32 = 0x0101_6970;
const LAST_INFO: u32 = 0x011d_9518;
const LAST_ROW: u32 = 0x011d_9f34;
const LEFT_TEXT: u32 = 0x0106_f884;
const LINE_ALPHA_TEXT: u32 = 0x0107_27cc;
const LIST_BOX_ITEM_OF: u32 = 0x007e_1110;
const LIST_BOX_SLOT_4: u32 = 0x4;
const LIST_GET_TILE_FOR: u32 = 0x007a_22d0;
const MENU_FILE: u32 = 0x0107_2258;
const MENU_FILE_TEXT: u32 = 0x0107_266c;
const MENU_SINGLETON: u32 = 0x011d_9334;
const MESSAGE_TEXT_ONE: u32 = 0x0102_08a0;
const MESSAGE_TEXT_TWO: u32 = 0x0107_3a94;
const MESSAGE_TIME: u32 = 0x0101_62c0;
const MISSING_INDEX_MESSAGE: u32 = 0x0107_20a8;
const MISSING_TERMINAL_MESSAGE: u32 = 0x0107_2068;
const MISSING_TILE_MESSAGE: u32 = 0x0107_2200;
const MODDED_SUFFIX: u32 = 0x0103_45e8;
const MOD_COUNT_FORMAT: u32 = 0x0107_3af4;
const NAME_CAST_SOURCE: u32 = 0x0118_3108;
const NAME_CAST_TARGET: u32 = 0x0118_3158;
const NEXT_ITEM_TIME: u32 = 0x011d_93d4;
const NOTE_ICON: u32 = 0x0101_c140;
const NOTE_SHOWN: u32 = 0x011d_93c0;
const NO_HOTKEY_SETTING: u32 = 0x011d_1e18;
const NO_ITEM_LABEL_SETTING_POINTER: u32 = 0x011d_5168;
const NO_RESPONSES_TEXT: u32 = 0x0107_2760;
const NO_TOPIC_ID_TEXT: u32 = 0x0107_27a8;
const NO_TOPIC_TEXT_ERROR: u32 = 0x0107_27e8;
const NPC_INIT_WORN: u32 = 0x0060_6540;
const NULL_SPEAKER_TEXT: u32 = 0x0107_2690;
const NULL_TEXT: u32 = 0x0101_f7a8;
const NUMBER_OF_ITEMS_TEXT: u32 = 0x0106_f8f8;
const NUMBER_OF_VISIBLE_ITEMS_TEXT: u32 = 0x0106_f860;
const NUM_FILTERED_GUARD: u32 = 0x011d_93f0;
const NUM_FILTERED_TEXT: u32 = 0x0106_f8d0;
const NUM_FILTERED_TRAIT: StaticTrait = StaticTrait {
    guard: 0x011d_95b0,
    bit: 1,
    cache: 0x011d_95ac,
    name: NUM_FILTERED_TEXT,
};
const TERMINAL_FILTERED_TRAIT: u32 = 0x011d_93ec;
const ONE: u32 = 0x0101_2070;
const ONE_DOUBLE: u32 = 0x0101_2070;
const ONE_STRING_FORMAT: u32 = 0x0101_9f08;
const OPEN_MENU: u32 = 0x011d_9510;
const PAIR_FORMAT: u32 = 0x0107_3b14;
const PERCENT_TEXT: u32 = 0x0101_2320;
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_MODEL_SWITCH: u32 = 0x0095_1a10;
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
const PLAYER_FOCUS_ON_ACTOR: u32 = 0x0095_3060;
const PLAYER_UPDATE_CAMERA: u32 = 0x0094_ae40;
const POSITION: u32 = 0x0043_9ef0;
const PRINT_BOUNDED: u32 = 0x0040_6d00;
const PRINT_MESSAGE: u32 = 0x005b_5e40;
const PROMPT_CLOSE_FORMAT: u32 = 0x0107_2848;
const PROMPT_FORMAT: u32 = 0x0107_2864;
const PROMPT_TEXT: u32 = 0x0107_2118;
const REACTIVITY_BARK: u32 = 0x100;
const REFERENCE_NAME: u32 = 0x0055_d520;
const REMOVE_ROCK_IT_AMMO: u32 = 0x0096_8be0;
const REPAIR_LABEL_SETTING: u32 = 0x011d_3dcc;
const REPAIR_LABEL_SETTING_LOW: u32 = 0x011d_1f2c;
const RIGHT_TEXT: u32 = 0x0106_f87c;
const ROUND_TO: u32 = 0x004b_d510;
const SAVE_COLOR: u32 = 0x011d_934c;
const SCROLLBAR_HEIGHT_TEXT: u32 = 0x0107_27b8;
const SCROLLBAR_TEXT: u32 = 0x0107_25f4;
const SCROLL_DELTA_TEXT: u32 = 0x0106_f90c;
const SCROLL_ROUND: u32 = 0x004b_d510;
const SELECTED_HEIGHT_TEXT: u32 = 0x0106_f8ac;
const SELECTED_HEIGHT_TRAIT: StaticTrait = StaticTrait {
    guard: 0x011d_95a8,
    bit: 2,
    cache: 0x011d_95a0,
    name: SELECTED_HEIGHT_TEXT,
};
const DIALOG_CLOSE_DELAY: u32 = 0x011c_d450;
const CHALLENGE_DIFFICULTY_SETTING: u32 = 0x011d_0a24;
const ZOOM_OUT_SPEED: u32 = 0x011d_243c;
const FIRST_DIALOG_LINE: u32 = 0x011d_27fc;
const DIALOG_IDLE_DELAY: u32 = 0x011d_318c;
const ZOOM_IN_SPEED: u32 = 0x011d_3ee0;
const SECOND_DIALOG_LINE: u32 = 0x011d_3fe8;
const DIALOG_START_DISTANCE: u32 = 0x011d_46fc;
const SETTING_BACK: u32 = 0x011d_2cb8;
const SETTING_CHAR_RATE_A: u32 = 0x011d_3de4;
const SETTING_CHAR_RATE_B: u32 = 0x011d_4e4c;
const SETTING_INTRO_A: u32 = 0x011d_3a38;
const SETTING_INTRO_B: u32 = 0x011d_2ee0;
const SETTING_INTRO_C: u32 = 0x011d_430c;
const SETTING_NOTE_ADDED: u32 = 0x011d_3ca0;
const SETTING_NOTE_RATE: u32 = 0x011d_4bb8;
const SETTING_RESULT_TIME: u32 = 0x011d_3e50;
const SETTING_SUBTITLE_SPEED: u32 = 0x011d_2178;
const SETTING_WELCOME_A: u32 = 0x011d_3d78;
const SETTING_WELCOME_B: u32 = 0x011d_4978;
const SET_FOCUS_TARGET: u32 = 0x0071_5860;
const SHOWING_TEXT_TEXT: u32 = 0x0107_25d4;
const SHOWING_TEXT_TRAIT: u32 = 0x011d_9500;
const SHOW_MESSAGE: u32 = 0x0070_52f0;
const SHOW_SUBTITLES_TEXT: u32 = 0x0107_25c4;
const SKILL_FORMAT: u32 = 0x0104_700c;
const SKILL_SHORT_FORMAT: u32 = 0x0107_2850;
const SOUND_CHAR_SINGLE: u32 = 0x0107_2130;
const SPACE_TEXT: u32 = 0x0102_0770;
const SPRINTF_S: u32 = 0x0040_6d00;
const STACKING_TYPE_ONE: u32 = 0x0107_04f0;
const STACKING_TYPE_TWO: u32 = 0x0107_04e8;
const START_TIME: u32 = 0x011d_9594;
const STRING_OWNER: u32 = 0x011d_8934;
const SUBTITLES_SETTING: u32 = 0x011d_8928;
const SUBTITLE_TILE: u32 = 0x0107_21f4;
const SUBTITLE_TILE_NAME: u32 = 0x0107_21f4;
const TAB_LABEL_TRAIT_NAME: u32 = 0x0106_ed20;
const TAKE_ALL_FUNC: u32 = 0x0075_da60;
const TAKE_ALL_SOUND: u32 = 0x0107_22c0;
const TENTH_DOUBLE: u32 = 0x0107_2758;
const TERMINAL_HACK_VALUE: u32 = 0x0050_1270;
const TERMINAL_IS_UNLOCKED: u32 = 0x0050_1ae0;
const TERMINAL_MENU_FILE: u32 = 0x0107_20e8;
const TERMINAL_MESSAGE_TIME: u32 = 0x0101_62c0;
const TERMINAL_PLAYER: u32 = 0x011d_ea3c;
const TERMINAL_PRINT_MESSAGE: u32 = 0x005b_5e40;
const TERMINAL_SETTING_STRING: u32 = 0x004c_69f0;
const TERMINAL_SHOW_MESSAGE: u32 = 0x0070_52f0;
const TERMINAL_TRAIT_0XFA9: u32 = 0xfa9;
const TERMINAL_TRAIT_DEPTH: u32 = 0xfad;
const TERMINAL_TRAIT_STACKING_TYPE: u32 = 0xfa7;
const TERMINAL_TRAIT_STRING: u32 = 0xfc4;
const TERMINAL_TRAIT_VISIBLE: u32 = 0xfa3;
const TEXT_NUM_FILTERED: u32 = 0x0106_f8d0;
const TEXT_SCROLL_DELTA: u32 = 0x0106_f90c;
const TEXT_SPEED: u32 = 0x0119_f278;
const TEXT_WIDTH_TEXT: u32 = 0x0107_2124;
const TEXT_Y_TEXT: u32 = 0x0107_211c;
const THOUSAND: u32 = 0x0101_7b70;
const TILE_FIND_BY_NAME: u32 = 0x00a0_8b20;
const TILE_FIND_CHILD: u32 = 0x00a0_8b20;
const TILE_LIST_LOOKUP: u32 = 0x0063_17a0;
const TIMER: u32 = 0x011f_6394;
const TITLE_FONT_SCALE: u32 = 0x0102_1928;
const TITLE_ICON_MARGIN: u32 = 0x0103_56b0;
const TITLE_MARGIN: u32 = 0x0107_2310;
const TOPIC_ID_FORMAT: u32 = 0x0106_eb00;
const TOPIC_NAME_FORMAT: u32 = 0x0107_27d8;
const TOPIC_TEMPLATE_TEXT: u32 = 0x0107_2604;
const TOP_TEXT: u32 = 0x0106_f894;
const TRAIT_0X1004: u32 = 0x1004;
const TRAIT_0XFA9: i32 = 0xfa9;
const TRAIT_0XFAF: u32 = 0xfaf;
const TRAIT_0XFB0: i32 = 0xfb0;
const TRAIT_0XFB9: u32 = 0xfb9;
const TRAIT_0XFBA: u32 = 0xfba;
const TRAIT_0XFBC: u32 = 0xfbc;
const TRAIT_0XFD6: u32 = 0xfd6;
const TRAIT_DEPTH: i32 = 0xfad;
const STATUS_TRAIT_NAME: u32 = 0x011d_9eb4;
const ITEM_TRAIT_NAME: u32 = 0x011d_9ebc;
const HOT_KEY_TRAIT_NAME: u32 = 0x011d_9eb8;
const TRAIT_HEIGHT: u32 = 0xfb0;
const TRAIT_IMAGE: i32 = 0xfcc;
const TRAIT_LIST_INDEX: u32 = 0xfac;
const TRAIT_STACKING_TYPE: i32 = 0xfa7;
const TRAIT_STRING: i32 = 0xfc4;
const TRAIT_VISIBLE: i32 = 0xfa3;
const TRAIT_WIDTH: u32 = 0xfb1;
const TRAIT_X: u32 = 0xfa1;
const TRAIT_Y: u32 = 0xfa2;
const TUTORIAL: u32 = 0x0071_8840;
const TUTORIAL_SHOW: u32 = 0x0071_8630;
const TUTORIAL_SHOW_MESSAGE: u32 = 0x0071_8630;
const TWO: u32 = 0x0101_1590;
const TWO_STRINGS_FORMAT: u32 = 0x0101_996c;
const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
const TYPE_ACTOR: u32 = 0x0118_46d4;
const TYPE_FORM: u32 = 0x0118_3028;
const TYPE_TOPIC: u32 = 0x0118_4720;
const UNEQUIP_LABEL_SETTING: u32 = 0x011d_460c;
const UNKNOWN_TEXT: u32 = 0x0107_2840;
const VALUE_102_DOUBLE: u32 = 0x0107_04e8;
const VALUE_6006_DOUBLE: u32 = 0x0107_04f0;
const VALUE_SET_FLOAT: u32 = 0x00a0_a270;
const WEAPON_AMMO_FOR: u32 = 0x0052_5a90;
const WEAPON_CURRENT_AMMO: u32 = 0x0052_5980;
const WEIGHT_FORMAT: u32 = 0x0107_22d0;
const WHEEL_HIGHLIGHTED: u32 = 0x011d_9f38;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const ZOOM_PERCENT: u32 = 0x011a_008c;

fn add_active_mines(e: &mut Engine, this: Ptr<ContainerMenu>, form: u32) {
    let me_addr = this.addr();
    let mut node = me_addr + ACTIVE_MINE_LIST;
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let mine = e.mem.u32(slot);
        if mine == 0 {
            break;
        }
        if form == 0 || form == mine {
            let block = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, 0xcu32)
            )
            .addr();
            let item = if block != 0 {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let mine = e.mem.u32(slot);
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004b_c550,
                    crate::forms::component_queries::item_change_item_change(
                        e,
                        crate::word_as(block),
                        crate::word_as(mine),
                        crate::word_as(1i32)
                    )
                ))
                .u32()
            } else {
                0
            };
            e.with_stack(8, |e, text| {
                engine_core::typed_call!(crate::magic::FAMILY, 0x0040_37b0, crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(text)));
                let name = engine_core::typed_call!(crate::forms::FAMILY, 0x004b_e2d0, crate::forms::operations::item_change_get_full_name(e, crate::word_as(item)));
                let setting = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3df0, crate::game_update::readers::setting_string(e, 0x011d_3f70u32));
                engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![text, ITEM_NAME_FORMAT, setting, name]); words text, ITEM_NAME_FORMAT, setting, name);
                let c_str = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text));
                let added = engine_core::typed_call!(crate::interface::FAMILY, 0x0071_a320, crate::interface::item_list_box::list_box_add_item(e, crate::word_as(me_addr + CONTAINER), crate::word_as(item), crate::word_as(c_str), 0u32, engine_core::Ptr::new(0))).addr();
                let alpha = x87_quiet_bits(e.global::<u32>(DROPPED_ALPHA));
                let slot = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x007b_5370,
                    crate::dispatch::unplaced_a_011::list_tail_item_ptr(
                        e,
                        Ptr::new(added.wrapping_add(4))
                    )
                );
                let tile = e.mem.u32(slot);
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(TRAIT_0XFA9), crate::word_as(alpha), crate::word_as(true)); words tile, TRAIT_0XFA9, alpha, true);
                engine_core::typed_call!(crate::magic::FAMILY, 0x0040_37d0, crate::magic::lifecycle::destruct(e, crate::word_as(text)));
            });
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

fn add_dropped_weapon(e: &mut Engine, this: Ptr<ContainerMenu>, form: u32) {
    let me_addr = this.addr();
    if e.get(this, ContainerMenu::pContainerRef) == 0 {
        return;
    }
    let reference = e.get(this, ContainerMenu::pContainerRef);
    if !is_actor(e, reference) {
        return;
    }
    let reference = e.get(this, ContainerMenu::pContainerRef);
    if !e.vcall(reference, 0x22c, &args![0u32]).bool() {
        return;
    }
    let reference = e.get(this, ContainerMenu::pContainerRef);
    let extra = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    );
    let dropped = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_df00,
        crate::extra_data::links::first_dropped_of_type_28(e, crate::word_as(extra))
    );
    if dropped == 0
        || engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_7b90,
            crate::cell_refs::fields::extradataobjects_test_u32_at_8(e, crate::word_as(dropped))
        )
    {
        return;
    }
    if form != 0 && form != typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, dropped)) {
        return;
    }
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0xcu32)
    )
    .addr();
    let item = if block != 0 {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, dropped));
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_c550,
            crate::forms::component_queries::item_change_item_change(
                e,
                crate::word_as(block),
                crate::word_as(base),
                crate::word_as(1i32)
            )
        ))
        .u32()
    } else {
        0
    };
    let name = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_e2d0,
        crate::forms::operations::item_change_get_full_name(e, crate::word_as(item))
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_a320,
        crate::interface::item_list_box::list_box_add_item(
            e,
            crate::word_as(me_addr + CONTAINER),
            crate::word_as(item),
            crate::word_as(name),
            0u32,
            engine_core::Ptr::new(0)
        )
    );
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item)) != 0 {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 8u32)
        )
        .addr();
        let list = if block != 0 {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_a2d0,
                crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(block))
            )
            .addr()
        } else {
            0
        };
        e.mem.set_u32(item, list);
    }
    let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
    if e.mem.u32(slot) == 0 {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x20u32)
        )
        .addr();
        let extra_list = if block != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0041_0360,
                crate::cell_refs::extra_list::data_list_new(e, crate::word_as(block))
            )
        } else {
            0
        };
        e.with_stack(4, |e, holder| {
            e.mem.set_u32(holder.addr(), extra_list);
            let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
            crate::forms::unplaced_a_005::prepend(e, list, holder);
        });
    }
    let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
    let extra_list = e.mem.u32(slot);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_de40,
        crate::extra_data::links::add_dropped_item(
            e,
            crate::word_as(extra_list),
            crate::word_as(dropped)
        )
    );
    let health = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8ad0,
        crate::cell_refs::reference_streams::tesobjectrefr_query_actor_field_108(
            e,
            crate::word_as(dropped)
        )
    ))
    .f64();
    let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
    let extra_list = e.mem.u32(slot);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_9970,
        crate::extra_data::access::set_health(
            e,
            crate::word_as(extra_list),
            crate::word_as(x87_store32(health))
        )
    );
}

fn add_text(e: &mut Engine, this: u32, text: u32, value: u32, visible: u32, index: i32) {
    let manager = text_manager(e, this);
    engine_core::typed_call!(crate::interface::FAMILY, 0x0075_9da0, crate::interface::framed::computers_menu_animating_text_manager_add_item(e, crate::word_as(manager), crate::word_as(text), crate::word_as(value), crate::word_as(visible), crate::word_as(index)); registers manager, text, value, visible, index);
}

fn add_user_trait(e: &mut Engine, name: u32) -> u32 {
    u32::from_ne_bytes(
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
    )
}

fn advance_zoom(e: &mut Engine, this: Ptr<DialogMenu>, setting: u32, out: bool) {
    let seconds = frame_seconds(e);
    let elapsed_bits = e.mem.u32(this.addr() + 0x108);
    let elapsed = x87_store32(x87_add(seconds, x87_m32(elapsed_bits)));
    e.mem.set_u32(this.addr() + 0x108, elapsed);
    let duration = setting_float_bits(e, setting);
    let elapsed_bits = e.mem.u32(this.addr() + 0x108);
    let ratio = x87_store32(x87_div(x87_load32(elapsed_bits), x87_m32(duration)));
    let clamped = e
        .call(FLOAT_PAIR, &args![x87_quiet_bits(ratio), 1.0f32.to_bits()])
        .f64();
    let zoom = if out {
        x87_store32(x87_sub(1.0, clamped))
    } else {
        x87_store32(clamped)
    };
    e.mem.set_u32(this.addr() + 0x128, zoom);
}

fn centre_tile(e: &mut Engine, this: u32, offset: u32, measured: impl FnOnce(&mut Engine) -> u32) {
    let tile = word(e, this, offset);
    let parent = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, tile));
    let width = get_float(e, parent, TRAIT_WIDTH);
    let text = measured(e);
    let length = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_a670,
        crate::forms::debug_string::text_length(e, crate::word_as(text))
    );
    let advance = f64::from(length.wrapping_mul(0x11));
    let x = x87_store32(x87_div(x87_sub(width, advance), e.global::<f64>(TWO)));
    let tile = word(e, this, offset);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(TRAIT_X), crate::word_as(x), 1u8); words tile, TRAIT_X, x, 1u32);
}

fn click_item(e: &mut Engine, this: Ptr<ContainerMenu>) {
    if current_item(e) == 0 {
        return;
    }
    e.set_global(ITEM_ENTERED, 0u8);
    let object = typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, current_item(e))
    );

    let light = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_1f10,
        crate::forms::methods::tes_container_is_gold(e, crate::word_as(object))
    ) || (!(e.jip_patches() & engine_core::extend::jip_patches::QTT_SELECT_SHORT_KEYS
        != 0
        && e.site(0x0075_bf18, &[]).is_some())
        && {
            let player = player_actor(e);
            let flag = engine_core::typed_call!(crate::game_update::FAMILY, 0x004d_1360, crate::game_update::readers::weight_mode_one(e, crate::word_as(player)); registers player).u8();
            let object = typed_call!(
                leaf::FAMILY,
                0x0044_ddc0,
                leaf::word_at_8(e, current_item(e))
            );
            let weight = engine_core::typed_call!(
                crate::forms::FAMILY, 0x0048_ebc0,
                crate::forms::record_values::form_weight(e, crate::word_as(object), crate::word_as(flag));
                registers object, flag
            ).f64();

            let zero = e.global::<f64>(ZERO_DOUBLE);
            weight <= zero
        });
    let companion_take = light
        && matches!(e.get(this, ContainerMenu::eContainerMode), 1 | 2)
        && e.get(this, ContainerMenu::plbCurrListbox) == this.addr() + CONTAINER;
    let count = typed_call!(
        leaf::FAMILY,
        0x0072_6070,
        leaf::word_at_4(e, current_item(e))
    )
    .into_ret()
    .i32();

    let chosen = if e.jip_patches() & engine_core::extend::jip_patches::QTT_SELECT_SHORT_KEYS != 0 {
        e.site(0x0075_bf97, &[count as u32])
    } else {
        None
    };
    if let Some(chosen) = chosen {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0075_dc80,
            crate::interface::inventory_dialog::container_menu_item_select_callback(
                e,
                crate::word_as(chosen)
            )
        );
        return;
    }
    let setting = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, engine_core::Ptr::new(0x011d_2418))
    );
    if count > e.mem.i32(setting) {
        let reference = e.get(this, ContainerMenu::pContainerRef);
        let player = player_actor(e);
        let item = current_item(e);
        if !e
            .call(
                0x0075_d510,
                &engine_core::args![this, item, player, reference],
            )
            .bool()
            && !companion_take
        {
            let list = e.get(this, ContainerMenu::plbCurrListbox);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0073_12e0,
                crate::interface::map_menu::list_box_bgs_note_save_list_state(
                    e,
                    crate::word_as(list)
                )
            );
            let list = e.get(this, ContainerMenu::plbCurrListbox);
            e.vcall(list, 0, &args![0u32]);
            let count = typed_call!(
                leaf::FAMILY,
                0x0072_6070,
                leaf::word_at_4(e, current_item(e))
            );
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007a_ba00,
                crate::interface::quantity_menu::quantity_menu_create(
                    e,
                    crate::word_as(count),
                    crate::word_as(ITEM_SELECT_CALLBACK),
                    0x7fff_ffffu32
                )
            );
            return;
        }
    }
    if companion_take {
        let count = typed_call!(
            leaf::FAMILY,
            0x0072_6070,
            leaf::word_at_4(e, current_item(e))
        )
        .into_ret()
        .i32();
        typed_call!(
            crate::interface::FAMILY,
            0x0075_dc80,
            crate::interface::inventory_dialog::container_menu_item_select_callback(e, count)
        );
    } else {
        typed_call!(
            crate::interface::FAMILY,
            0x0075_dc80,
            crate::interface::inventory_dialog::container_menu_item_select_callback(e, 1)
        );
    }
}

fn close_companion(e: &mut Engine) {
    let mut reset_state = false;
    let reference = e.get(menu(e), ContainerMenu::pContainerRef);
    if is_actor(e, reference) {
        let reference = e.get(menu(e), ContainerMenu::pContainerRef);
        if e.vcall(reference, 0x1e4, &args![]).u32() != 0 {
            let reference = e.get(menu(e), ContainerMenu::pContainerRef);
            if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, reference)) != 0 {
                let reference = e.get(menu(e), ContainerMenu::pContainerRef);
                let process =
                    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, reference));
                if e.vcall(process, 0x148, &args![]).u32() != 0 {
                    reset_state = true;
                }
            }
        }
    }
    let reference = e.get(menu(e), ContainerMenu::pContainerRef);
    if e.vcall(reference, 0x21c, &args![]).bool() {
        let reference = e.get(menu(e), ContainerMenu::pContainerRef);
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        let reference = e.get(menu(e), ContainerMenu::pContainerRef);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_9e00,
            crate::forms::creature::init_default_worn(
                e,
                crate::word_as(base),
                crate::word_as(reference),
                crate::word_as(1u32),
                crate::word_as(1u32),
                crate::word_as(1u32)
            )
        );
    } else {
        let reference = e.get(menu(e), ContainerMenu::pContainerRef);
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        let reference = e.get(menu(e), ContainerMenu::pContainerRef);
        let word = e.vcall(reference, 0x1e8, &args![]).u32();
        let reference = e.get(menu(e), ContainerMenu::pContainerRef);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_6540,
            crate::forms::npc::fn_00606540(
                e,
                crate::word_as(base),
                crate::word_as(reference),
                crate::word_as(word),
                crate::word_as(1u32)
            )
        );
    }
    if reset_state {
        let reference = e.get(menu(e), ContainerMenu::pContainerRef);
        if (engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008a_6970,
            crate::ai::actor_packages::is_weapon_out(e, crate::word_as(reference))
        ) != 0)
        {
            let reference = e.get(menu(e), ContainerMenu::pContainerRef);
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, reference));
            if e.vcall(process, 0x148, &args![]).u32() == 0 {
                let reference = e.get(menu(e), ContainerMenu::pContainerRef);
                engine_core::typed_call!(crate::ai::FAMILY, 0x008a_6840, crate::ai::actor_packages::set_weapon_out(e, crate::word_as(reference), 0u8); words reference, 0u32);
            }
        }
    }
    play_named_sound(e, CLOSE_SOUND);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0076_40a0,
        crate::interface::framed::dialog_menu_service_end(e, 0u32)
    );
}

fn close_from_idle(e: &mut Engine, this: Ptr<DialogMenu>) {
    typed_call!(
        crate::interface::FAMILY,
        0x0076_2160,
        crate::interface::inventory_dialog::dialog_menu_close(e)
    );
    e.set(this, DialogMenu::fElapsedSecs, 0.0);
    e.set(this, DialogMenu::eDialogState, 4);
}

fn companion_is_full(e: &mut Engine, actor: u32, count: i32) -> bool {
    let carried = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_7250,
        crate::cell_refs::reference_updates::tesobjectrefr_query_get_extra_list(
            e,
            crate::word_as(actor),
            crate::word_as(0u32)
        )
    ; words actor, 0u32))
    .f64();
    let player = player_actor(e);
    let flag = engine_core::typed_call!(crate::game_update::FAMILY, 0x004d_1360, crate::game_update::readers::weight_mode_one(e, crate::word_as(player)); registers player).u8();
    let object = typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, current_item(e))
    );
    let weight = engine_core::typed_call!(
        crate::forms::FAMILY, 0x0048_ebc0,
        crate::forms::record_values::form_weight(e, crate::word_as(object), crate::word_as(flag));
        registers object, flag
    )
    .f64();
    let total = x87_add(x87_mul(weight, f64::from(count)), carried);
    let capacity = engine_core::typed_call!(crate::ai::FAMILY, 0x008a_0c20, crate::ai::actor_p3::fn_008a0c20(e, crate::word_as(actor)); registers actor).f64();

    capacity <= total
}

fn container_actor(e: &mut Engine) -> u32 {
    let reference = e.mem.u32(me(e).wrapping_add(0x74));
    if reference != 0 && is_actor(e, reference) {
        let reference = e.mem.u32(me(e).wrapping_add(0x74));
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(reference),
                0u32,
                crate::word_as(TYPE_TES_OBJECT_REFR),
                crate::word_as(TYPE_ACTOR),
                0u32
            )
        )
    } else {
        0
    }
}

fn current_item(e: &Engine) -> u32 {
    e.global::<u32>(CURRENT_ITEM)
}

fn current_item_type(e: &mut Engine) -> u8 {
    let item = inventory_current_item(e);
    let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(object))
    )
}

pub(super) fn delete_item<T>(e: &mut Engine, this: Ptr<T>, item: impl Fn(&mut Engine) -> u32) {
    if e.global::<u8>(KEEP_ITEM_TILES) == 0 {
        let entry = item(e);
        let tile = e.mem.u32(entry);
        if tile != 0 {
            e.vcall(tile, 0, &args![1u32]);
        }
    }
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_42c0,
        crate::interface::menu_manager_p2::fn_007242c0(e, crate::word_as(this), 1u32)
    ) {
        let entry = item(e);
        let data = e.mem.u32(entry + 4);
        if data != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_59e0,
                crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                    e,
                    crate::word_as(data),
                    1u32
                )
            );
        }
    }
    let entry = item(e);
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(entry))
    );
}

fn dialog_now(e: &mut Engine) -> u32 {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(TIMER))
    )
}

fn dialog_page_step(e: &mut Engine, this: Ptr<ListBox>, negate: bool) -> i32 {
    let container = e.get(this, ListBox::pContainerRect);
    if container.is_null() {
        return 0;
    }
    let height = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(container), crate::word_as(0xfb0u32)); registers container, 0xfb0u32).f64();
    let height = if negate { -height } else { height };
    let delta_trait = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(SCROLL_DELTA_TEXT))
        )
        .to_ne_bytes(),
    );
    let container = e.get(this, ListBox::pContainerRect);
    let delta = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(container), crate::word_as(delta_trait)); registers container, delta_trait).f64();
    let quotient = x87_store32(x87_div(height, delta));
    let steps = e
        .call(
            SCROLL_ROUND,
            &args![x87_quiet_bits(quotient), 1.0f32.to_bits()],
        )
        .f64();
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, steps)
    ))
    .i32()
}

fn enabled_tile(e: &mut Engine, tile: u32) -> bool {
    let enabled = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0940,
            crate::dispatch::tile_graph::add_user_trait(
                e,
                crate::word_as(DIALOG_ENABLED_TEXT),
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

fn enter_item(e: &mut Engine, this: Ptr<InventoryMenu>) {
    let base = this.addr();
    let list = base + INVENTORY_LIST;
    let tile = e.vcall(list, 4, &args![]).u32();
    let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfacu32)); registers tile, 0xfacu32).f64();
    let row = ftol(e, value);
    if e.global::<i32>(LAST_ROW) != row {
        let step = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(KNOB_STEP_SETTING))
        );
        let step = if e.global::<i32>(LAST_ROW) < row {
            x87_quiet_bits(e.mem.u32(step))
        } else {
            x87_store32(-x87_load32(e.mem.u32(step)))
        };
        let time = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(KNOB_TIME_SETTING))
        );
        let time = x87_quiet_bits(e.mem.u32(time));
        let manager = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::platform_swap_word(e)
        );
        let pipboy = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_4370,
            crate::interface::interface_ranges::fn_00704370(e, crate::word_as(manager))
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007f_8610,
            crate::interface::pipboy::move_knob(
                e,
                crate::word_as(pipboy),
                0u32,
                crate::word_as(step),
                crate::word_as(time),
                1u8
            )
        );
        e.set_global(LAST_ROW, row);
    }
    let mut threshold = x87_quiet_bits(e.global::<u32>(HEALTH_THRESHOLD));
    if current_item_type(e) == 0x18 {
        threshold = x87_quiet_bits(e.global::<u32>(HEALTH_THRESHOLD_ARMOR));
    }
    let health = e
        .call(ITEM_GET_HEALTH, &args![inventory_current_item(e), 1u32])
        .f64();

    let threshold = x87_load32(threshold);
    let label = if threshold <= health {
        REPAIR_LABEL_SETTING
    } else {
        REPAIR_LABEL_SETTING_LOW
    };
    let text = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(label))
    );
    let button = inventory_tile_at(e, base, 0x48);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(button), crate::word_as(INVENTORY_TRAIT_STRING), crate::word_as(text), 1u8); words button, INVENTORY_TRAIT_STRING, text, 1u32);
    let stats = inventory_tile_at(e, base, 0x58);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_7e30,
        crate::interface::interface_cpp_p2::interface_populate_item_stats_display(
            e,
            crate::word_as(inventory_current_item(e)),
            crate::word_as(stats)
        )
    );
    let stats = inventory_tile_at(e, base, 0x58);
    inventory_set_trait_from_int(e, stats, INVENTORY_TRAIT_VISIBLE, 1);
    let player = e.global::<u32>(INVENTORY_PLAYER);
    let usable = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_7b70,
        crate::ai::playercharacter_p4::fn_00967b70(
            e,
            crate::word_as(player),
            crate::word_as(inventory_current_item(e))
        )
    );
    let keyring = e.global::<u32>(ITEM_TRAIT_NAME);
    let tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(keyring),
            crate::word_as(u32::from(usable))
        )
    );
    let icon = e
        .call(ITEM_GET_ICON_ONE, &args![inventory_current_item(e), 0u32])
        .u32();
    let image = inventory_tile_at(e, base, 0x54);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(image), crate::word_as(0xfccu32), crate::word_as(icon), 1u8); words image, 0xfccu32, icon, 1u32);
    if current_item_type(e) == 0x28 {
        let object = typed_call!(
            leaf::FAMILY,
            0x0044_ddc0,
            leaf::word_at_8(e, inventory_current_item(e))
        );
        let weapon = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_85e0,
            crate::ai::actor_steps::word_15c(e, crate::word_as(object))
        );
        let badge = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0066_ea20,
            crate::forms::actorvalue::actor_value_get_item_weapon_type_badge(
                e,
                crate::word_as(weapon)
            )
        );
        let card = inventory_tile_at(e, base, 0x78);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(card), crate::word_as(0xfccu32), crate::word_as(badge), 1u8); words card, 0xfccu32, badge, 1u32);
        let name = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_8160,
            crate::ai::records::middle_high_process_get_desired_target(e, crate::word_as(object))
        )
        .addr();
        e.with_stack(0x80, |e, buffer| {
            e.call(SPRINTF_S, &args![buffer, 0x80u32, BADGE_FORMAT, name]);
            if inventory_tile_at(e, base, 0x80) != 0 {
                let tile = inventory_tile_at(e, base, 0x80);
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(INVENTORY_TRAIT_STRING), crate::word_as(buffer), 1u8); words tile, INVENTORY_TRAIT_STRING, buffer, 1u32);
            }
        });
    }
    let default_icon = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(DEFAULT_ICON_SETTING))
    );
    let image = inventory_tile_at(e, base, 0x54);
    let shown = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11f0,
        crate::dispatch::tile::get_string(e, crate::word_as(image), crate::word_as(0xfccu32))
    )
    .addr();
    let same = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_8b20,
        crate::dispatch::forward::forward_strcmp(
            e,
            crate::word_as(shown),
            crate::word_as(default_icon)
        )
    ) == 0;
    let image_x = x87_quiet_bits(e.global::<u32>(IMAGE_X));
    let image_size = x87_quiet_bits(e.global::<u32>(IMAGE_SIZE));
    if same {
        place_image(e, base, image_x, image_size, image_size);
    } else if current_item_type(e) == 0x29 {
        let x_offset = x87_quiet_bits(e.global::<u32>(AMMO_IMAGE_X_OFFSET));
        let size_offset = x87_quiet_bits(e.global::<u32>(AMMO_IMAGE_SIZE_OFFSET));
        let x = x87_store32(x87_add(x87_load32(x_offset), e.global::<f64>(AMMO_IMAGE_X)));
        let size = x87_store32(x87_add(
            x87_load32(size_offset),
            e.global::<f64>(AMMO_IMAGE_SIZE),
        ));
        place_image(e, base, x, size, size);
    } else {
        place_image(e, base, image_x, image_size, image_size);
    }
    let image = inventory_tile_at(e, base, 0x54);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_7530,
        crate::dispatch::tile_graph::add_needs_update(e, crate::word_as(image), 0x11)
    );
    e.with_stack(0x104, |e, path| {
        engine_core::typed_call!(crate::crt::FAMILY, 0x0040_6d30, crate::crt::game_wrappers::strcpy_s(e, crate::word_as(path), 0x104u32, crate::word_as(ICON_FOLDER)));
        let folder_length = engine_core::typed_call!(crate::forms::FAMILY, 0x0044_a670, crate::forms::debug_string::text_length(e, crate::word_as(path)));
        let object = typed_call!(
            leaf::FAMILY,
            0x0044_ddc0,
            leaf::word_at_8(e, inventory_current_item(e))
        );
        let equip_type = equip_type_for_hotkey_icon(e, object);
        let icon = engine_core::typed_call!(crate::forms::FAMILY, 0x0047_9540, crate::forms::bgs_equip_type::get_equip_type_icon_filename(e, crate::word_as(equip_type)));
        engine_core::typed_call!(crate::crt::FAMILY, 0x0040_6d50, crate::crt::game_wrappers::strcat_s(e, crate::word_as(path), 0x104u32, crate::word_as(icon)));
        let equip_tile = |e: &mut Engine| {
            let tile = inventory_tile_at(e, base, 0x3c);
            let slot = engine_core::typed_call!(crate::interface::FAMILY, 0x0073_ac90, crate::interface::interface_ranges::fn_0073ac90(e, crate::word_as(tile.wrapping_add(4))));
            e.mem.u32(slot)
        };
        if engine_core::typed_call!(crate::forms::FAMILY, 0x0044_a670, crate::forms::debug_string::text_length(e, crate::word_as(path))) > folder_length {
            let tile = equip_tile(e);
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(0xfccu32), crate::word_as(path), 1u8); words tile, 0xfccu32, path, 1u32);
            let tile = equip_tile(e);
            inventory_set_trait_from_int(e, tile, INVENTORY_TRAIT_VISIBLE, 1);
        } else {
            let tile = equip_tile(e);
            inventory_set_trait_from_int(e, tile, INVENTORY_TRAIT_VISIBLE, 0);
        }
    });
    if !engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_1740,
        crate::interface::hotkeys_wheel::hotkeys_wheel_get_visible(
            e,
            crate::word_as(base + HOT_KEY_WHEEL)
        )
    ) {
        let image = inventory_tile_at(e, base, 0x54);
        inventory_set_trait_from_int(e, image, INVENTORY_TRAIT_VISIBLE, 1);
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0078_1680,
        crate::interface::inventory_dialog::inventory_menu_update_buttons(e, this)
    );
}

fn equal(a: f64, b: f64) -> bool {
    a == b
}

pub(crate) fn equip_type_for_hotkey_icon(e: &mut Engine, form: u32) -> u32 {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_9430,
        crate::forms::bgs_equip_type::get_equip_type(e, crate::word_as(form))
    )
}

fn fill_list(e: &mut Engine, list: u32, reference: u32) {
    engine_core::typed_call!(crate::interface::FAMILY, 0x0071_9ef0, crate::interface::item_list_box::fn_00719ef0(e, crate::word_as(list), crate::word_as(reference), crate::word_as(FIRST_PASS_FILTER), 0u32, 0u32, 0u8, 0u8); words list, reference, FIRST_PASS_FILTER, 0u32, 0u32, 0u32, 0u32);
}

fn finish_create(e: &mut Engine, root: u32, interface: u32, reference: u32, mode: i32) -> u32 {
    let this = me(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_dc70,
        crate::dispatch::menu_archive::set_tile(
            e,
            crate::word_as(this),
            crate::word_as(root),
            crate::word_as(0u32)
        );
        words this, root, 0u32
    );
    if !typed_call!(
        crate::interface::FAMILY,
        0x0075_b710,
        crate::interface::inventory_dialog::container_tiles_ready(e, menu(e))
    ) {
        e.call(PRINT_MESSAGE, &args![MISSING_TILE_MESSAGE]);
        return 0;
    }
    let kind = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(root), crate::word_as(TRAIT_STACKING_TYPE)); registers root, TRAIT_STACKING_TYPE)
        .f64();
    let matches = kind == e.global::<f64>(STACKING_TYPE_ONE)
        || {
            let again = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(root), crate::word_as(TRAIT_STACKING_TYPE)); registers root, TRAIT_STACKING_TYPE)
            .f64();
            again == e.global::<f64>(STACKING_TYPE_TWO)
        };
    if matches {
        let depth = f64::from(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1530,
            crate::dispatch::tile_graph::get_maximum_depth(e)
        ));
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(root), crate::word_as(TRAIT_DEPTH), crate::word_as(x87_store32(depth)), crate::word_as(true)); words root, TRAIT_DEPTH, x87_store32(depth), true);
    }
    let class = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_b700,
        crate::interface::fields::containermenu_return_constant(e)
    );
    engine_core::typed_call!(crate::interface::FAMILY, 0x0071_8630, crate::interface::menu_navigation::tutorial_manager_show_message(e, crate::word_as(interface.wrapping_add(0x4d4)), crate::word_as(0x16u32), crate::word_as(class), crate::word_as(0x200u32)); registers interface.wrapping_add(0x4d4), 0x16u32, class, 0x200u32);
    for (list, container) in [(ITEMS, 0x38u32), (CONTAINER, 0x48)] {
        let tile = tile_at(e, me(e), container);
        let list = me(e).wrapping_add(list);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0075_a0d0,
            crate::interface::methods::list_box_unsigned_int_initialize(
                e,
                crate::word_as(list),
                crate::word_as(tile),
                crate::word_as(ITEM_TEMPLATE_NAME)
            )
        );
    }
    for (offset, setting) in [
        (0x2cu32, 0x011d_4378u32),
        (0x50, 0x011d_2d0c),
        (0x54, 0x011d_33fc),
    ] {
        let text = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(setting))
        );
        let tile = tile_at(e, me(e), offset);
        set_string(e, tile, TRAIT_STRING, text);
    }
    let menu_tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, me(e)));
    let subtitle = e
        .call(TILE_FIND_CHILD, &args![menu_tile, SUBTITLE_TILE_NAME])
        .u32();
    if subtitle != 0 {
        set_string(e, subtitle, TRAIT_STRING, EMPTY_TEXT);
    }
    e.set(menu(e), ContainerMenu::pContainerRef, reference);
    e.set(menu(e), ContainerMenu::eContainerMode, mode);
    {
        let parameters = args![menu(e)];
        engine_core::typed_call!(crate::interface::FAMILY, 0x0075_bc80, crate::interface::menu_navigation::container_menu_init_container_mode(e, crate::word_as(parameters[0])); registers parameters[0]);
    };
    let label_trait = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1860,
        crate::dispatch::text_traits::lookup(e, crate::word_as(TAB_LABEL_TRAIT_NAME))
    );
    for (offset, setting) in [
        (0x60u32, 0x011d_2c7cu32),
        (0x64, 0x011d_412c),
        (0x68, 0x011d_330c),
        (0x6c, 0x011d_20c4),
        (0x70, 0x011d_396c),
    ] {
        if tile_at(e, me(e), offset) != 0 {
            let text = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(setting))
            );
            let tile = tile_at(e, me(e), offset);
            set_string(e, tile, label_trait, text);
        }
    }
    let this = me(e);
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
    typed_call!(
        crate::interface::FAMILY,
        0x0075_c280,
        crate::interface::inventory_dialog::container_menu_update_lists(e, menu(e), 0)
    );
    root
}

fn finish_idle(e: &mut Engine, this: Ptr<InventoryMenu>) {
    let me_addr = this.addr();
    let list = me_addr + INVENTORY_LIST;
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_2360,
        crate::interface::interface_cpp::interface_is_in_menu_mode(e)
    ) {
        let controls = e
            .call(INPUT_CONTROLS, &args![e.global::<u32>(INPUT_GLOBALS)])
            .u32();
        if engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x00a2_3a50,
            crate::game_update::controls::mouse_state(
                e,
                crate::word_as(controls),
                crate::word_as(1i32),
                1u32
            )
        ) && e.vcall(list, 4, &args![]).u32() != 0
        {
            let controls = e
                .call(INPUT_CONTROLS, &args![e.global::<u32>(INPUT_GLOBALS)])
                .u32();
            if engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x00a2_4660,
                crate::game_update::controls::control_state(
                    e,
                    crate::word_as(controls),
                    crate::word_as(0xei32),
                    1u32
                )
            ) == 0
            {
                e.vcall(me_addr, 0xc, &args![7u32, 0u32]);
            }
        }
    }
    let tab = e
        .get(
            Ptr::<InventoryMenu>::new(inventory_me(e)),
            InventoryMenu::iCurrTab,
        )
        .wrapping_add(0x18);
    if tab == 0x18 {
        let first = inventory_tile_at(e, me_addr, 0x60);
        let second = inventory_tile_at(e, me_addr, 0x64);
        let third = inventory_tile_at(e, me_addr, 0x68);
        let item = inventory_current_item(e);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_9790,
            crate::interface::interface_manager_p2::fn_00719790(
                e,
                crate::word_as(first),
                crate::word_as(second),
                crate::word_as(third),
                crate::word_as(item),
                crate::word_as(0u32)
            )
        );
    } else if tab == 0x19 {
        let has_dt = inventory_current_item(e) != 0
            && {
                let item = inventory_current_item(e);
                let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
                let value = engine_core::typed_call!(crate::forms::FAMILY, 0x004b_e180, crate::forms::fields::inventorychanges_read_f32_at_17c(e, crate::word_as(object)); registers object).f64();
                value != e.global::<f64>(INVENTORY_ZERO_DOUBLE)
            };
        let second = if has_dt {
            inventory_tile_at(e, me_addr, 0x70)
        } else {
            0
        };
        let has_dr = inventory_current_item(e) != 0
            && {
                let item = inventory_current_item(e);
                let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
                let value = engine_core::typed_call!(crate::forms::FAMILY, 0x004b_e060, crate::forms::operations::inventorychanges_query(e, crate::word_as(object)); registers object).f64();
                value != e.global::<f64>(INVENTORY_ZERO_DOUBLE)
            };
        let first = if has_dr {
            inventory_tile_at(e, me_addr, 0x6c)
        } else {
            0
        };
        let item = inventory_current_item(e);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_9790,
            crate::interface::interface_manager_p2::fn_00719790(
                e,
                crate::word_as(first),
                crate::word_as(second),
                crate::word_as(0u32),
                crate::word_as(item),
                crate::word_as(0u32)
            )
        );
    }
    let tile = inventory_tile_at(e, me_addr, 0x30);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(INVENTORY_TRAIT_0XFA9), 0.0f32, crate::word_as(true)); words tile, INVENTORY_TRAIT_0XFA9, 0.0f32, true);
    let player = e.global::<u32>(INVENTORY_PLAYER);

    let value = e
        .vcall(player.wrapping_add(0xa4), 0xc, &args![0x12u32])
        .f64();
    let first = if value == e.global::<f64>(INVENTORY_ZERO_DOUBLE) {
        0
    } else {
        inventory_tile_at(e, me_addr, 0x30)
    };
    let last = inventory_tile_at(e, me_addr, 0x7c);
    let item = inventory_current_item(e);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_9790,
        crate::interface::interface_manager_p2::fn_00719790(
            e,
            crate::word_as(first),
            crate::word_as(last),
            crate::word_as(0u32),
            crate::word_as(item),
            crate::word_as(0u32)
        )
    );
}

fn first_extra_list(e: &mut Engine, item: u32) -> u32 {
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item)) == 0 {
        return 0;
    }
    let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(slot)
}

pub(super) fn first_node<T>(this: Ptr<T>) -> u32 {
    if this.is_null() {
        0
    } else {
        this.addr() + 4
    }
}

fn first_word(e: &mut Engine, object: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, object))
}

fn frame_seconds(e: &mut Engine) -> f64 {
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(TIMER))
    )
}

fn gamepad_wheel_shown(e: &mut Engine, this: Ptr<InventoryMenu>) {
    let me_addr = this.addr();
    let wheel = me_addr + HOT_KEY_WHEEL;
    show_card_tiles(e, me_addr, 0);
    let highlight = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_1bd0,
        crate::interface::hotkeys_wheel::hotkeys_wheel_move_highlight(
            e,
            crate::word_as(wheel),
            crate::word_as(-1i32)
        )
    );
    if highlight >= 0 {
        e.set_global(WHEEL_HIGHLIGHTED, 1u8);
        return;
    }
    if e.global::<u8>(WHEEL_HIGHLIGHTED) == 0 {
        return;
    }
    let broken = inventory_current_item(e) != 0 && {
        let item = inventory_current_item(e);
        let health = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_cdb0,
            crate::forms::component_queries::item_change_get_item_health(
                e,
                crate::word_as(item),
                crate::word_as(true)
            )
        ; words item, true))
        .f64();
        health == e.global::<f64>(INVENTORY_ZERO_DOUBLE)
    };
    if broken {
        show_message(e, BROKEN_ITEM_SETTING);
    } else {
        let keyring_trait = e.global::<u32>(ITEM_TRAIT_NAME);
        let tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
        let refused = !engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1230,
            crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(keyring_trait))
        ) || (inventory_current_item(e) != 0 && current_item_type(e) == 0x19);
        if refused {
            show_message(e, NO_HOTKEY_SETTING);
        } else {
            let item = inventory_current_item(e);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_19e0,
                crate::interface::hotkeys_wheel::fn_007019e0(
                    e,
                    crate::word_as(wheel),
                    crate::word_as(item)
                )
            );
            let item = inventory_current_item(e);
            let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), object);
                crate::forms::unplaced_a_005::prepend(e, me_addr + ITEM_UPDATE_LIST, slot);
            });
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0078_2a90,
                crate::interface::inventory_dialog::inventory_menu_update_inventory_menu(e)
            );
            engine_core::typed_call!(crate::interface::FAMILY, 0x0070_1760, crate::interface::hotkeys_wheel::hotkeys_wheel_set_visible(e, crate::word_as(wheel), true); words wheel, 1u32);
            let tile = inventory_tile_at(e, me_addr, 0x54);
            inventory_set_trait_from_int(e, tile, INVENTORY_TRAIT_VISIBLE, 0);
        }
    }
    e.set_global(WHEEL_HIGHLIGHTED, 0u8);
}

fn head_item(e: &mut Engine, this: Ptr) -> u32 {
    let head = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0073_ac90,
        crate::interface::interface_ranges::fn_0073ac90(e, crate::word_as(this))
    );
    e.mem.u32(head)
}

fn highlight_search(e: &mut Engine, this: Ptr<ListBox>, step: i32) -> u32 {
    let last = i32::from(e.get(this, ListBox::usNextIndex)) - 1;
    let highlighted = e.get(this, ListBox::pHighlightedItem);
    let mut index = if !highlighted.is_null() {
        let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(highlighted), crate::word_as(0xfacu32)); registers highlighted, 0xfacu32).f64();
        let current = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, value)
        ))
        .i32();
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
            let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfacu32)); registers tile, 0xfacu32).f64();

            if f64::from(index) == value {
                let item = dialog_node_item(e, node);
                found = e.mem.u32(item);
            }
            node = node_next(e, node);
        }
        if found == 0 || enabled_tile(e, found) {
            return found;
        }
        found = 0;
        if step > 0 {
            index = index.wrapping_add(1);
            if index > last {
                index = last - 1;
                loop {
                    if found != 0 && enabled_tile(e, found) {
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
                    if found != 0 && enabled_tile(e, found) {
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

fn inventory_current_item(e: &Engine) -> u32 {
    e.global::<u32>(INVENTORY_CURRENT_ITEM)
}

fn inventory_finish_create(e: &mut Engine, root: u32) -> u32 {
    let menu = inventory_me(e);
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
    let menu = inventory_me(e);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_7a20,
        crate::save::calendar::fn_00867a20(e, crate::word_as(menu))
    );
    if !typed_call!(
        crate::interface::FAMILY,
        0x0077_ff90,
        crate::interface::inventory_dialog::inventory_tiles_ready(e, Ptr::new(inventory_me(e)))
    ) {
        e.call(
            INVENTORY_PRINT_MESSAGE,
            &args![INVENTORY_MISSING_TILE_MESSAGE],
        );
        return 0;
    }
    let kind = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(root), crate::word_as(INVENTORY_TRAIT_STACKING_TYPE)); registers root, INVENTORY_TRAIT_STACKING_TYPE)
        .f64();
    let matches = kind == e.global::<f64>(INVENTORY_STACKING_TYPE_ONE)
        || {
            let again = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(root), crate::word_as(INVENTORY_TRAIT_STACKING_TYPE)); registers root, INVENTORY_TRAIT_STACKING_TYPE)
            .f64();
            again == e.global::<f64>(INVENTORY_STACKING_TYPE_TWO)
        };
    if matches {
        let depth = f64::from(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1530,
            crate::dispatch::tile_graph::get_maximum_depth(e)
        ));
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(root), crate::word_as(INVENTORY_TRAIT_DEPTH), crate::word_as(x87_store32(depth)), crate::word_as(true)); words root, INVENTORY_TRAIT_DEPTH, x87_store32(depth), true);
    }
    let class = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0077_ff80,
        crate::interface::fields::inventorymenu_return_constant(e)
    );
    let interface = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    engine_core::typed_call!(crate::interface::FAMILY, 0x0071_8630, crate::interface::menu_navigation::tutorial_manager_show_message(e, crate::word_as(interface.wrapping_add(0x4d4)), crate::word_as(0x22u32), crate::word_as(class), crate::word_as(0x200u32)); registers interface.wrapping_add(0x4d4), 0x22u32, class, 0x200u32);
    let container = inventory_tile_at(e, inventory_me(e), 0x38);
    let list = inventory_me(e).wrapping_add(INVENTORY_LIST);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_a0d0,
        crate::interface::methods::list_box_unsigned_int_initialize(
            e,
            crate::word_as(list),
            crate::word_as(container),
            crate::word_as(INVENTORY_ITEM_TEMPLATE_NAME)
        )
    );
    let list = inventory_me(e).wrapping_add(INVENTORY_LIST);
    engine_core::typed_call!(crate::interface::FAMILY, 0x007a_1930, crate::interface::map_menu::fn_007a1930(e, crate::word_as(list), 0u8); words list, 0u32);

    let mut labels = [0u32; 5];
    for (label, setting) in labels.iter_mut().zip([
        0x011d_3258u32,
        0x011d_2acc,
        0x011d_40b4,
        0x011d_4d50,
        0x011d_29b8,
    ]) {
        *label = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(setting))
        );
    }
    let tab_line = inventory_tile_at(e, inventory_me(e), 0x5c);
    engine_core::typed_call!(crate::interface::FAMILY,0x0070_7be0,crate::interface::interface_cpp_p2::interface_initialize_tabline(e,&args![tab_line, 0x18u32, labels[4], labels[3], labels[2], labels[1], labels[0], 0u32]); words tab_line, 0x18u32, labels[4], labels[3], labels[2], labels[1], labels[0], 0u32);
    let wheel_tile = inventory_tile_at(e, inventory_me(e), 0x3c);
    let wheel = inventory_me(e).wrapping_add(HOT_KEY_WHEEL);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_1610,
        crate::interface::hotkeys_wheel::hotkeys_wheel_initialize(
            e,
            crate::word_as(wheel),
            crate::word_as(wheel_tile)
        )
    );
    let text = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, 0x011d_29f4u32)
    );
    let tile = inventory_tile_at(e, inventory_me(e), 0x50);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(INVENTORY_TRAIT_STRING), crate::word_as(text), crate::word_as(true)); words tile, INVENTORY_TRAIT_STRING, text, true);
    let label_trait = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(INVENTORY_TAB_LABEL_TRAIT_NAME))
        )
        .to_ne_bytes(),
    );
    for (offset, setting) in [
        (0x60u32, 0x011d_2c7cu32),
        (0x64, 0x011d_412c),
        (0x68, 0x011d_330c),
        (0x6c, 0x011d_20c4),
        (0x70, 0x011d_396c),
    ] {
        if inventory_tile_at(e, inventory_me(e), offset) != 0 {
            let text = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(setting))
            );
            let tile = inventory_tile_at(e, inventory_me(e), offset);
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(label_trait), crate::word_as(text), crate::word_as(true)); words tile, label_trait, text, true);
        }
    }
    let menu = inventory_me(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_dc20,
        crate::dispatch::menu_archive::prepare_visibility(
            e,
            crate::word_as(menu),
            crate::word_as(1u32)
        );
        words menu, 1u32
    );
    root
}

fn inventory_first_extra_list(e: &mut Engine, item: u32) -> u32 {
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item)) == 0 {
        return 0;
    }
    let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
    let node = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
    e.mem.u32(node)
}

fn inventory_me(e: &Engine) -> u32 {
    e.global::<u32>(INVENTORY_MENU)
}

fn is_actor(e: &mut Engine, reference: u32) -> bool {
    e.vcall(reference, 0x100, &args![]).bool()
}

fn item_tile(e: &mut Engine, tile: u32) -> u32 {
    let slot = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x007b_5370,
        crate::dispatch::unplaced_a_011::list_tail_item_ptr(e, Ptr::new(tile.wrapping_add(4)))
    );
    e.mem.u32(slot)
}

pub(super) fn mark_tile(e: &mut Engine, tile: u32, flag: u32) {
    engine_core::typed_call!(crate::interface::FAMILY, 0x0071_aa60, crate::interface::item_list_box::fn_0071aa60(e, crate::word_as(tile), crate::word_as(flag)); words tile, flag);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_7530,
        crate::dispatch::tile_graph::add_needs_update(e, crate::word_as(tile), 8)
    );
}

fn me(e: &Engine) -> u32 {
    e.global::<u32>(CONTAINER_MENU)
}

fn menu(e: &Engine) -> Ptr<ContainerMenu> {
    Ptr::new(me(e))
}

pub(super) fn menu_tile(e: &mut Engine, menu: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, menu))
}

fn menu_word(e: &Engine, offset: u32) -> u32 {
    let me = e.global::<u32>(MENU_SINGLETON);
    word(e, me, offset)
}

fn mouse_hot_keys(e: &mut Engine, this: Ptr<InventoryMenu>) {
    let me_addr = this.addr();
    let wheel = me_addr + HOT_KEY_WHEEL;
    let mut done = false;
    if inventory_current_item(e) != 0 && current_item_type(e) == 0x28 {
        show_card_tiles(e, me_addr, 1);
    }
    let mut slot = 0i32;
    loop {
        if done {
            break;
        }
        let keyring_open = e.global::<u32>(HOT_KEY_TRAIT_NAME);
        let tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
        if engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1230,
            crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(keyring_open))
        ) {
            break;
        }
        if slot
            >= engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006e_4ba0,
                crate::pathing::covered_move::get_type_4ba0(e, crate::word_as(wheel))
            ))
            .i32()
        {
            break;
        }
        let controls = e
            .call(INPUT_CONTROLS, &args![e.global::<u32>(INPUT_GLOBALS)])
            .u32();
        let key = slot.wrapping_add(0x11);
        let pressed = if engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x00a2_4660,
            crate::game_update::controls::control_state(
                e,
                crate::word_as(controls),
                crate::word_as(key),
                1u32
            )
        ) != 0
        {
            true
        } else {
            let controls = e
                .call(INPUT_CONTROLS, &args![e.global::<u32>(INPUT_GLOBALS)])
                .u32();
            engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x00a2_4660,
                crate::game_update::controls::control_state(
                    e,
                    crate::word_as(controls),
                    crate::word_as(key),
                    0u32
                )
            ) != 0
                && slot != 1
        };
        if pressed && slot != 1 {
            if !engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_1740,
                crate::interface::hotkeys_wheel::hotkeys_wheel_get_visible(
                    e,
                    crate::word_as(wheel)
                )
            ) {
                engine_core::typed_call!(crate::interface::FAMILY, 0x0070_1760, crate::interface::hotkeys_wheel::hotkeys_wheel_set_visible(e, crate::word_as(wheel), true); words wheel, 1u32);
                let tile = inventory_tile_at(e, me_addr, 0x54);
                inventory_set_trait_from_int(e, tile, INVENTORY_TRAIT_VISIBLE, 0);
            } else {
                show_card_tiles(e, me_addr, 0);
            }
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_1bd0,
                crate::interface::hotkeys_wheel::hotkeys_wheel_move_highlight(
                    e,
                    crate::word_as(wheel),
                    crate::word_as(slot)
                )
            );
            done = true;
        }
        slot = slot.wrapping_add(1);
    }
    if !done
        && engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_1740,
            crate::interface::hotkeys_wheel::hotkeys_wheel_get_visible(e, crate::word_as(wheel))
        )
    {
        engine_core::typed_call!(crate::interface::FAMILY, 0x0070_1760, crate::interface::hotkeys_wheel::hotkeys_wheel_set_visible(e, crate::word_as(wheel), false); words wheel, 0u32);
        let list = me_addr + INVENTORY_LIST;
        if e.vcall(list, 4, &args![]).u32() != 0 {
            let tile = inventory_tile_at(e, me_addr, 0x54);
            inventory_set_trait_from_int(e, tile, INVENTORY_TRAIT_VISIBLE, 1);
        }
    }
}

fn move_rock_it_ammo(e: &mut Engine, item: u32, from: u32, to: u32, count: i32) {
    let mut left = count;
    let mut node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
    while left > 0 {
        let extra = if node != 0 {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            e.mem.u32(slot)
        } else {
            0
        };
        let stack = if extra != 0 {
            i32::from(engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8770,
                crate::extra_data::access::count(e, crate::word_as(extra))
            ) as i16)
        } else {
            left
        };
        let taken = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004a_8f20,
            crate::forms::methods::object_get_2(e, crate::word_as(stack), crate::word_as(left))
        );
        let player = player_actor(e);
        if from == player {
            let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
            let player = player_actor(e);
            let removed = e
                .call(
                    REMOVE_ROCK_IT_AMMO,
                    &args![player, object, extra, taken, 1u32],
                )
                .u32();
            let removed_extra =
                if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, removed)) != 0 {
                    let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, removed));
                    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
                    e.mem.u32(slot)
                } else {
                    0
                };
            let removed_count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, removed));
            let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, removed));
            let player = player_actor(e);
            e.vcall(player, 0x190, &args![object, removed_extra, removed_count]);
            if removed != 0 {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_59e0,
                    crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                        e,
                        crate::word_as(removed),
                        1u32
                    )
                );
            }
            node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
        } else if to == player {
            let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_87b0,
                crate::ai::playercharacter_p4::player_character_add_rock_it_ammo(
                    e,
                    crate::word_as(player),
                    crate::word_as(object),
                    crate::word_as(extra),
                    crate::word_as(taken)
                )
            );
            let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
            e.vcall(
                to,
                0x17c,
                &args![object, extra, taken, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32],
            );
            node = if node != 0 {
                typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
            } else {
                0
            };
        }
        left = left.wrapping_sub(taken);
    }
}

pub(super) fn not_above(a: f64, b: f64) -> bool {
    a.partial_cmp(&b) != Some(std::cmp::Ordering::Greater)
}

fn open_menu(e: &Engine) -> u32 {
    e.global(OPEN_MENU)
}

fn page_step(e: &mut Engine, this: Ptr<ListBox>, negate: bool) -> i32 {
    if e.get(this, ListBox::pContainerRect).is_null() {
        return 0;
    }
    let container = e.get(this, ListBox::pContainerRect).addr();
    let extent = get_float(e, container, TRAIT_HEIGHT);
    let numerator = if negate { -extent } else { extent };
    let id = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(TEXT_SCROLL_DELTA))
        )
        .to_ne_bytes(),
    );
    let container = e.get(this, ListBox::pContainerRect).addr();
    let delta = get_float(e, container, id);
    let step = x87_store32(x87_div(numerator, delta));
    let rounded = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_d510,
        crate::forms::inventory_stacks::round_to_multiple(
            e,
            crate::word_as(step),
            crate::word_as(1.0f32.to_bits())
        )
    ))
    .f64();
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, rounded)
    ))
    .i32()
}

fn place_image(e: &mut Engine, menu: u32, x: u32, width: u32, height: u32) {
    for (trait_id, value) in [(0xfa1u32, x), (0xfb1, width), (0xfb0, height)] {
        let tile = inventory_tile_at(e, menu, 0x54);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(trait_id), crate::word_as(value), 1u8); words tile, trait_id, value, 1u32);
    }
}

fn play_bark(e: &mut Engine, editor_id: u32) {
    let form = e.call(FORM_BY_EDITOR_ID, &args![editor_id]).u32();
    let topic = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            crate::word_as(0i32),
            crate::word_as(TYPE_FORM),
            crate::word_as(TYPE_TOPIC),
            crate::word_as(0i32)
        )
    );
    let menu = me(e);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_ec60,
        crate::interface::inventory_dialog::container_menu_play_reactivity_bark(
            e,
            crate::word_as(menu),
            crate::word_as(topic)
        )
    );
}

fn play_named_sound(e: &mut Engine, name: u32) {
    e.with_stack(0xc, |e, handle| {
        let audio = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        let sound = e
            .call(AUDIO_SOUND_BY_NAME, &args![audio, handle, name, 0x121u32])
            .u32();
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(sound), crate::word_as(0u32))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );
    });
}

fn player(e: &Engine) -> u32 {
    e.global(PLAYER_CHARACTER)
}

fn player_actor(e: &Engine) -> u32 {
    e.global::<u32>(PLAYER)
}

fn player_float_value(e: &mut Engine, id: u32) -> f64 {
    let player = e.global::<u32>(INVENTORY_PLAYER);
    e.vcall(player.wrapping_add(0xa4), 0xc, &args![id]).f64()
}

fn player_value(e: &mut Engine, slot: u32, id: u32) -> i32 {
    let player = e.global::<u32>(INVENTORY_PLAYER);
    e.vcall(player.wrapping_add(0xa4), slot, &args![id]).i32()
}

fn rate_of(e: &mut Engine, setting: u32) -> u32 {
    let value = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(setting))
    );
    if e.mem.u32(value) == 0 {
        1000
    } else {
        let value = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, crate::word_as(setting))
        );
        1000 / e.mem.u32(value)
    }
}

fn rebuild_group(e: &mut Engine, changes: u32, node: u32) {
    e.with_stack(8, |e, group| {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_a2d0,
            crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(group))
        );
        let object = node_item(e, node);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004d_4b00,
            crate::forms::inventorychanges::inventory_changes_get_item_group(
                e,
                crate::word_as(changes),
                crate::word_as(object),
                crate::word_as(group)
            )
        );
        let object = node_item(e, node);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_a200,
            crate::interface::item_list_box::list_box_remove_item_group(
                e,
                crate::word_as(inventory_me(e) + INVENTORY_LIST),
                crate::word_as(object)
            )
        );
        let mut entry_node = group.addr();
        while entry_node != 0 {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, entry_node));
            if e.mem.u32(slot) == 0 {
                break;
            }
            let item = node_item(e, entry_node);
            let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
            let named = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(object),
                    0u32,
                    crate::word_as(NAME_CAST_SOURCE),
                    crate::word_as(NAME_CAST_TARGET),
                    0u32
                )
            );
            let name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(named))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0044_a670,
                crate::forms::debug_string::text_length(e, crate::word_as(name))
            );
            e.with_stack(0x80, |e, text| {
                let name = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0040_8da0,
                    crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(named))
                );
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d30,
                    crate::crt::game_wrappers::strcpy_s(
                        e,
                        crate::word_as(text),
                        0x80u32,
                        crate::word_as(name)
                    )
                );
                let item = node_item(e, entry_node);
                if e.call(ITEM_GET_MOD_SLOTS, &args![item]).bool() {
                    engine_core::typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d50,
                        crate::crt::game_wrappers::strcat_s(
                            e,
                            crate::word_as(text),
                            0x80u32,
                            crate::word_as(MODDED_SUFFIX)
                        )
                    );
                }
                let item = node_item(e, entry_node);
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0071_a320,
                    crate::interface::item_list_box::list_box_add_item(
                        e,
                        crate::word_as(inventory_me(e) + INVENTORY_LIST),
                        crate::word_as(item),
                        crate::word_as(text),
                        0x0078_24e0u32,
                        engine_core::Ptr::new(0)
                    )
                );
            });
            entry_node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry_node));
        }
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0046_ffb0,
            crate::scene::containers::list_destruct(e, crate::word_as(group))
        );
    });
}

fn relabel(e: &mut Engine) {
    let label = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(LABEL_TRAIT_NAME))
        )
        .to_ne_bytes(),
    );
    for (offset, setting) in [
        (0x44u32, 0x011d_2a18u32),
        (0x48, 0x011d_4f60),
        (0x4c, 0x011d_35d0),
        (0x74, 0x011d_2eb0),
    ] {
        let text = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(setting))
        );
        let tile = inventory_tile_at(e, inventory_me(e), offset);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(INVENTORY_TRAIT_STRING), crate::word_as(text), 1u8); words tile, INVENTORY_TRAIT_STRING, text, 1u32);
    }
    let text = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, 0x011d_4378u32)
    );
    let menu_tile = typed_call!(
        leaf::FAMILY,
        0x0072_6070,
        leaf::word_at_4(e, inventory_me(e))
    );
    let child = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3da0,
        crate::dispatch::tile::child_by_name(
            e,
            crate::word_as(menu_tile),
            crate::word_as(LABEL_CHILD_NAME)
        )
    )
    .addr();
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(child), crate::word_as(INVENTORY_TRAIT_STRING), crate::word_as(text), 1u8); words child, INVENTORY_TRAIT_STRING, text, 1u32);
    for (offset, setting) in [
        (0x30u32, 0x011d_20c4u32),
        (0x7c, 0x011d_396c),
        (0x28, 0x011d_25b0),
        (0x34, 0x011d_1e60),
        (0x2c, 0x011d_300c),
    ] {
        let text = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(setting))
        );
        let tile = inventory_tile_at(e, inventory_me(e), offset);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(label), crate::word_as(text), 1u8); words tile, label, text, 1u32);
    }
}

fn release_list_item(e: &mut Engine, this: Ptr<ListBox>, item_of: impl Fn(&mut Engine) -> u32) {
    if e.global::<u8>(KEEP_ITEM_TILES) == 0 {
        let item = item_of(e);
        let tile = e.mem.u32(item);
        if tile != 0 {
            e.vcall(tile, 0, &args![1u32]);
        }
    }
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_42c0,
        crate::interface::menu_manager_p2::fn_007242c0(e, crate::word_as(this), 1u32)
    ) {
        let item = item_of(e);
        let object = e.mem.u32(item.wrapping_add(4));
        if object != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_59e0,
                crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                    e,
                    crate::word_as(object),
                    1u32
                )
            );
        }
    }
    let item = item_of(e);
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(item))
    );
}

fn restore_current_list(e: &mut Engine, this: Ptr<ContainerMenu>) {
    let me_addr = this.addr();
    if e.get(this, ContainerMenu::plbCurrListbox) == 0
        && engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004b_71d0,
            crate::game_update::readers::platform_swap(e)
        )
    {
        e.set(this, ContainerMenu::plbCurrListbox, me_addr + CONTAINER);
    }
    if e.get(this, ContainerMenu::plbCurrListbox) == 0 {
        return;
    }
    let current = e.get(this, ContainerMenu::plbCurrListbox);
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_ae60,
        crate::interface::item_list_box::list_box_num_unfiltered(e, crate::word_as(current))
    ))
    .u32()
        != 0
    {
        let current = e.get(this, ContainerMenu::plbCurrListbox);
        engine_core::typed_call!(crate::interface::FAMILY, 0x0073_1360, crate::interface::barter_menu::list_box_item_change_restore_list_state(e, crate::word_as(current), 1u8); words current, 1u32);
        return;
    }
    e.set(this, ContainerMenu::eFilterSound, -1);
    let id = if e.get(this, ContainerMenu::plbCurrListbox) != me_addr + ITEMS {
        7u32
    } else {
        2
    };
    e.vcall(me_addr, 0xc, &args![id, 0u32]);
    e.set(this, ContainerMenu::eFilterSound, 3);
    let current = e.get(this, ContainerMenu::plbCurrListbox);
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_ae60,
        crate::interface::item_list_box::list_box_num_unfiltered(e, crate::word_as(current))
    ))
    .u32()
        != 0
    {
        let current = e.get(this, ContainerMenu::plbCurrListbox);
        engine_core::typed_call!(crate::interface::FAMILY, 0x0073_1360, crate::interface::barter_menu::list_box_item_change_restore_list_state(e, crate::word_as(current), 1u8); words current, 1u32);
        return;
    }
    let id = u32::from(e.get(this, ContainerMenu::plbCurrListbox) == me_addr + ITEMS) + 0x15;
    e.vcall(me_addr, 0x10, &args![id, 0u32]);
    if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    ) {
        let current = e.get(this, ContainerMenu::plbCurrListbox);
        let highlighted = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x007d_6e90,
            crate::dispatch::unplaced_a_011::vcall_slot_14_zero_zero(e, Ptr::new(current))
        );
        let interface = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::platform_swap_word(e)
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_5860,
            crate::interface::interface_manager::interface_manager_set_current_focus_target(
                e,
                crate::word_as(interface),
                crate::word_as(highlighted),
                crate::word_as(0xfc3u32),
                crate::word_as(1u32)
            )
        );
    }
}

fn rounded_health(e: &mut Engine, item: u32) -> f64 {
    let health = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_cdb0,
        crate::forms::component_queries::item_change_get_item_health(
            e,
            crate::word_as(item),
            crate::word_as(1u32)
        )
    ; words item, 1u32))
    .f64();
    let arg0 = x87_store32(health);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_6b20, crate::forms::impact_records::round_health_up(e, crate::word_as(arg0)); registers arg0).f64()
}

fn set_entry_flag(e: &mut Engine, tile: u32, flag: u32) {
    let word = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, tile.wrapping_add(4))
    );
    let slot = e
        .call(TILE_LIST_LOOKUP, &args![tile.wrapping_add(4), word])
        .u32();
    let target = e.mem.u32(slot);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(target),
            crate::word_as(INVENTORY_TRAIT_VISIBLE),
            crate::word_as(flag)
        )
    );
}

fn set_word(e: &mut Engine, object: u32, offset: u32, value: u32) {
    e.mem.set_u32(object.wrapping_add(offset), value);
}

fn setting_float_bits(e: &mut Engine, setting: u32) -> u32 {
    let value = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    e.mem.u32(value)
}

fn show_card_tiles(e: &mut Engine, menu: u32, visible: i32) {
    for offset in [0x78u32, 0x80] {
        let tile = inventory_tile_at(e, menu, offset);
        inventory_set_trait_from_int(e, tile, INVENTORY_TRAIT_VISIBLE, visible);
    }
}

fn show_message(e: &mut Engine, setting: u32) {
    let time = x87_quiet_bits(e.global::<u32>(INVENTORY_MESSAGE_TIME));
    let text = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(setting))
    );
    e.call(
        INVENTORY_SHOW_MESSAGE,
        &args![text, 0u32, MESSAGE_TEXT_ONE, MESSAGE_TEXT_TWO, time, 0u32],
    );
}

fn show_weights(e: &mut Engine) {
    e.with_stack(0x4c, |e, frame| {
        let carried = frame.addr() + 4;
        let capacity = frame.addr();
        let text = frame.addr() + 8;
        let player = player_actor(e);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0093_abe0,
            crate::ai::process_actions::actor_value_owner_update_actor_value_owner_base(
                e,
                crate::word_as(player),
                crate::word_as(carried),
                crate::word_as(capacity)
            )
        );
        let rounded = e
            .call(
                ROUND_TO,
                &args![x87_quiet_bits(e.mem.u32(capacity)), 1.0f32],
            )
            .f64();
        let capacity_text = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d90,
            crate::crt::game_wrappers::round_to_int(e, crate::word_as(x87_store32(rounded)))
        ))
        .u32();
        let rounded = e
            .call(ROUND_TO, &args![x87_quiet_bits(e.mem.u32(carried)), 1.0f32])
            .f64();
        let carried_text = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d90,
            crate::crt::game_wrappers::round_to_int(e, crate::word_as(x87_store32(rounded)))
        ))
        .u32();
        let label = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, 0x011d_1e60u32)
        );
        e.call(
            PRINT_BOUNDED,
            &args![
                text,
                0x40u32,
                WEIGHT_FORMAT,
                label,
                carried_text,
                capacity_text
            ],
        );
        let tile = tile_at(e, me(e), 0x34);
        set_string(e, tile, TRAIT_STRING, text);
    });
}

fn skill_check(e: &mut Engine, topic: u32, failed: bool) {
    let info = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(topic))
    );
    let list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, crate::word_as(info))
    );
    let mut node = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
    let data = loop {
        if node == 0 || dialog_node_item(e, node) == 0 {
            return;
        }
        let item = dialog_node_item(e, node);
        let data = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_3f40,
            crate::extra_data::records::plane_center(e, crate::word_as(item))
        );
        if data != 0 && e.mem.u16(data) == 0xe {
            break data;
        }
        node = node_next(e, node);
    };
    let actor_value = e.mem.u32(data + 4);
    let item = dialog_node_item(e, node);
    let value = engine_core::typed_call!(crate::scripts::FAMILY, 0x0068_1490, crate::scripts::condition::condition_value(e, crate::word_as(item)); registers item).f64();
    let required = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    ))
    .i32();
    let values = player(e).wrapping_add(0xa4);
    let current = e
        .call(DIALOG_GET_CLAMPED_ACTOR_VALUE, &args![values, actor_value])
        .i32();
    if current < required {
        if failed {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004d_5c60,
                crate::forms::operations::misc_stat_manager_increment(e, crate::word_as(0x1fu32))
            );
        }
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004d_5c60,
            crate::forms::operations::misc_stat_manager_increment(e, crate::word_as(0xcu32))
        );
    }
}

pub(super) fn static_trait(e: &mut Engine, which: StaticTrait) -> u32 {
    if e.mem.u32(which.guard) & which.bit == 0 {
        let guard = e.mem.u32(which.guard);
        e.mem.set_u32(which.guard, guard | which.bit);
        let id = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_0940,
                crate::dispatch::tile_graph::add_user_trait(
                    e,
                    crate::word_as(which.name),
                    crate::word_as(0xffff_ffffu32)
                )
            )
            .to_ne_bytes(),
        );
        e.mem.set_u32(which.cache, id);
    }
    e.mem.u32(which.cache)
}

fn status_line(e: &mut Engine, buffer: Ptr, offset: u32, format: u32, words: &[u32]) {
    let mut call = vec![buffer.addr(), 0x40, format];
    call.extend_from_slice(words);
    e.call(SPRINTF_S, &call);
    let trait_id = e.global::<u32>(STATUS_TRAIT_NAME);
    let tile = inventory_tile_at(e, inventory_me(e), offset);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(trait_id), crate::word_as(buffer), 1u8); words tile, trait_id, buffer, 1u32);
}

fn step_filter(
    e: &mut Engine,
    this: Ptr<ContainerMenu>,
    forward: bool,
    field: Field<ContainerMenu, i32>,
    title: u32,
    list: u32,
) {
    loop {
        let step = if forward { 1i32 } else { -1 };
        let mut mode = e.get(this, field).wrapping_add(step);
        if mode < 0 {
            mode = 5;
        } else if mode > 5 {
            mode = 0;
        }
        e.set(this, field, mode);
        let tile = tile_at(e, this.addr(), title);
        typed_call!(
            crate::interface::FAMILY,
            0x0075_e380,
            crate::interface::inventory_dialog::container_menu_set_filter_mode_title(e, this, tile)
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0073_0bb0,
            crate::interface::barter_menu::list_box_item_change_filter(
                e,
                crate::word_as(this.addr() + list),
                crate::word_as(FILTER_MODE_FUNC)
            )
        );
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_ae60,
            crate::interface::item_list_box::list_box_num_unfiltered(
                e,
                crate::word_as(this.addr() + list)
            )
        ))
        .u32()
            != 0
        {
            break;
        }
        if e.get(this, field) == 0 {
            break;
        }
    }
}

pub(crate) fn terminal_node_item(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node))
}

fn text_manager(e: &Engine, this: u32) -> Ptr {
    Ptr::new(word(e, this, 0xe8))
}

fn tile_enabled(e: &mut Engine, tile: u32) -> bool {
    let id = add_user_trait(e, ENABLED_TEXT);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(id))
    )
}

fn write_status_line(e: &mut Engine, buffer: Ptr) {
    let health = player_float_value(e, 0x12);
    let health = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d90,
        crate::crt::game_wrappers::round_to_int(e, crate::word_as(x87_store32(health)))
    );
    let cap = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(HEALTH_CAP_SETTING))
    );
    let cap = ftol(e, x87_load32(e.mem.u32(cap)));
    let health = if health > cap { cap } else { health };
    status_line(e, buffer, 0x30, BADGE_FORMAT, &[bits(health)]);
    let weight = player_float_value(e, 0x4c);
    let weight = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d90,
        crate::crt::game_wrappers::round_to_int(e, crate::word_as(x87_store32(weight)))
    );
    let weight = x87_store32(f64::from(weight));
    let player = e.global::<u32>(INVENTORY_PLAYER);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
    let held = e.vcall(process, 0x148, &args![]).u32();
    let form = if held != 0 {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, held))
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, 0x1f4u32)
        )
    };
    let bonus = e.with_stack(4, |e, bonus| {
        e.mem.set_u32(bonus.addr(), 0.0f32.to_bits());
        let player = e.global::<u32>(INVENTORY_PLAYER);
        engine_core::typed_call!(crate::forms::FAMILY,0x005e_58f0,crate::forms::bgs_entry_point::handle_entry_point_words(e,&args![0x38u32, player, player, form, bonus]); words 0x38u32, player, player, form, bonus);
        e.mem.u32(bonus.addr())
    });
    let total = x87_add(x87_load32(weight), x87_m32(bonus));
    status_line(e, buffer, 0x7c, INVENTORY_WEIGHT_FORMAT, &args![total]);
    let player = e.global::<u32>(INVENTORY_PLAYER);
    let gold = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0089_1d70,
        crate::ai::actor_p3::actor_get_gold_amount(e, crate::word_as(player))
    ))
    .i32();
    let limit = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(CAPS_LIMIT_SETTING))
    );
    if gold > e.mem.i32(limit) {
        let limit = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, crate::word_as(CAPS_LIMIT_SETTING))
        );
        let limit = e.mem.u32(limit);
        status_line(e, buffer, 0x28, CAPS_LIMIT_FORMAT, &[limit]);
    } else {
        let player = e.global::<u32>(INVENTORY_PLAYER);
        let gold = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0089_1d70,
            crate::ai::actor_p3::actor_get_gold_amount(e, crate::word_as(player))
        );
        status_line(e, buffer, 0x28, BADGE_FORMAT, &[gold]);
    }
    let player = e.global::<u32>(INVENTORY_PLAYER);
    let value = engine_core::typed_call!(crate::ai::FAMILY, 0x008a_0c20, crate::ai::actor_p3::fn_008a0c20(e, crate::word_as(player)); registers player).f64();
    let value = ftol(e, value);
    let current = player_value(e, 8, 0x2e);
    status_line(e, buffer, 0x34, PAIR_FORMAT, &[bits(current), bits(value)]);
    let base = player_value(e, 0x1c, 0x10);
    let current = player_value(e, 8, 0x10);
    status_line(e, buffer, 0x2c, PAIR_FORMAT, &[current as u32, base as u32]);
}

// Typed from 00757b70
pub fn computers_menu_create(e: &mut Engine, reference: u32) -> u32 {
    let class = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_7e20,
        crate::interface::fields::computersmenu_return_constant(e)
    );
    let old = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(class))
    );
    if old != 0 {
        e.vcall(old, 0, &args![1u32]);
    }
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
    let terminal = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_7e80,
        crate::interface::fields::computersmenu_test_bit_2_at_a5(
            e,
            crate::word_as(Ptr::<()>::new(terminal))
        )
    ) {
        e.with_stack(0x10, |e, color| {
            let one = 1.0f32.to_bits();
            let made = e
                .call(
                    COLOR_CONSTRUCT,
                    &args![color, one, one, one, 0.0f32.to_bits()],
                )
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
                    crate::word_as(made)
                )
            );
        });
    }
    let depth = f64::from(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1530,
        crate::dispatch::tile_graph::get_maximum_depth(e)
    ));
    let depth = x87_store32(depth);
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
    let tile = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1b00,
        crate::dispatch::tile_graph::read_file(
            e,
            crate::word_as(reader),
            crate::word_as(TERMINAL_MENU_FILE)
        )
    )
    .addr();
    let menu = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3c90,
        crate::dispatch::tile_graph::get_menu(e, crate::word_as(tile))
    )
    .addr();
    if menu != 0
        && e.vcall(menu, 0x34, &args![]).u32()
            == engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0075_7e20,
                crate::interface::fields::computersmenu_return_constant(e)
            )
    {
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
        e.set_global(MENU_SINGLETON, menu);
        let missing = e.with_stack(4, |e, index| {
            let me = e.global::<u32>(MENU_SINGLETON);
            if typed_call!(
                crate::interface::FAMILY,
                0x0075_7e30,
                crate::interface::inventory_dialog::first_empty_slot(e, Ptr::new(me), index)
            ) {
                None
            } else {
                Some(e.mem.u32(index.addr()))
            }
        });
        if let Some(index) = missing {
            e.call(TERMINAL_PRINT_MESSAGE, &args![MISSING_INDEX_MESSAGE, index]);
            return 0;
        }
        if reference == 0 {
            e.call(TERMINAL_PRINT_MESSAGE, &args![MISSING_TERMINAL_MESSAGE]);
            return 0;
        }

        let stacking = get_float(e, tile, TERMINAL_TRAIT_STACKING_TYPE);
        let set_depth = stacking == e.global::<f64>(DEPTH_STACKING_A)
            || get_float(e, tile, TERMINAL_TRAIT_STACKING_TYPE)
                == e.global::<f64>(DEPTH_STACKING_B);
        if set_depth {
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(TERMINAL_TRAIT_DEPTH), crate::word_as(depth), 1u8); words tile, TERMINAL_TRAIT_DEPTH, depth, 1u32);
        }
        let class = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0075_7e20,
            crate::interface::fields::computersmenu_return_constant(e)
        );
        let interface = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::platform_swap_word(e)
        );
        let shown = e
            .call(
                TUTORIAL_SHOW,
                &args![interface.wrapping_add(0x4d4), 0x18u32, class, 0x200u32],
            )
            .u8();
        let me = e.global::<u32>(MENU_SINGLETON);
        e.mem.set_u8(me.wrapping_add(0xc0), shown);
        set_word(e, me, 0xac, reference);
        set_word(e, me, 0xa8, terminal);
        let list_tile = word(e, me, 0x2c);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0075_a0d0,
            crate::interface::methods::list_box_unsigned_int_initialize(
                e,
                crate::word_as(me.wrapping_add(0x68)),
                crate::word_as(list_tile),
                crate::word_as(FILE_TEMPLATE)
            )
        );
        let me = e.global::<u32>(MENU_SINGLETON);
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(
                e,
                crate::word_as(me.wrapping_add(0xc4)),
                crate::word_as(0u32)
            )
        );
        let me = e.global::<u32>(MENU_SINGLETON);
        let reference = word(e, me, 0xac);
        let terminal = word(e, me, 0xa8);
        let unlocked = e
            .call(TERMINAL_IS_UNLOCKED, &args![terminal, reference])
            .bool();
        let me = Ptr::new(e.global::<u32>(MENU_SINGLETON));
        if unlocked {
            typed_call!(
                crate::interface::FAMILY,
                0x0075_8d30,
                crate::interface::inventory_dialog::computers_menu_finish_intro(e, me)
            );
        } else {
            typed_call!(
                crate::interface::FAMILY,
                0x0075_8ad0,
                crate::interface::inventory_dialog::computers_menu_display_intro(e, me)
            );
        }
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
        return tile;
    }
    if menu != 0 && word_at_four(e, menu) != 0 && menu != 0 {
        e.vcall(menu, 0, &args![1u32]);
    }
    0
}

// Typed from 00757e30
pub fn first_empty_slot(e: &mut Engine, this: Ptr, index: Ptr) -> bool {
    e.mem.set_u32(index.addr(), 0);
    loop {
        let i = e.mem.u32(index.addr());
        if i as i32 >= 0x10 {
            return true;
        }
        let slot = this
            .addr()
            .wrapping_add(i.wrapping_mul(4))
            .wrapping_add(0x28);
        if e.mem.u32(slot) == 0 {
            return false;
        }
        let next = e.mem.u32(index.addr()).wrapping_add(1);
        e.mem.set_u32(index.addr(), next);
    }
}

// Typed from 00757f70
pub fn computers_menu_do_click(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    let this = this.addr();
    let mut tile = tile;
    if tile == 0 && (0..0x10).contains(&id) {
        tile = word(e, this, (id as u32).wrapping_mul(4).wrapping_add(0x28));
    }
    let mut note_shown = false;
    if id == 2 {
        typed_call!(
            crate::interface::FAMILY,
            0x0075_9f50,
            crate::interface::inventory_dialog::computers_menu_animating_text_manager_force_finish(
                e,
                text_manager(e, this)
            )
        );
        if word(e, this, 0xbc) != 0 {
            typed_call!(
                crate::interface::FAMILY,
                0x0075_90c0,
                crate::interface::inventory_dialog::show_note_page(e, Ptr::new(this), 0)
            );
            note_shown = true;
        } else {
            let hidden = word(e, this, 0x30);
            set_int(e, hidden, TERMINAL_TRAIT_VISIBLE, 0);
            let shown = word(e, this, 0x2c);
            set_int(e, shown, TERMINAL_TRAIT_VISIBLE, 1);
            if e.global::<u8>(NOTE_SHOWN) != 0 {
                typed_call!(
                    crate::interface::FAMILY,
                    0x0075_86e0,
                    crate::interface::inventory_dialog::list_available_items(e, Ptr::new(this), 0)
                );
            } else {
                let prompt = word(e, this, 0x44);
                if !is_visible(e, prompt) {
                    let cursor = word(e, this, 0x64);
                    set_int(e, cursor, TERMINAL_TRAIT_VISIBLE, 0);
                    let prompt = word(e, this, 0x44);
                    let value = get_value(e, prompt, TERMINAL_TRAIT_STRING);
                    let prompt = word(e, this, 0x44);
                    let visible = get_value_q(e, prompt, TERMINAL_TRAIT_VISIBLE);
                    let text = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, value));
                    add_text(e, this, text, value, visible, -1);
                }
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0073_14c0,
                    crate::interface::barter_menu::fn_007314c0(
                        e,
                        crate::word_as(this.wrapping_add(0x68)),
                        0x0075_9560u32,
                        crate::word_as(0u32),
                        crate::word_as(0x7fff_ffffu32)
                    )
                );
                e.mem.set_u8(this.wrapping_add(0xc1), 1);
            }
        }
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(
                e,
                crate::word_as(this.wrapping_add(0xdc)),
                crate::word_as(0u32)
            )
        );
    } else if id == 0xd && (word(e, this, 0xb0) as i32) < 2 {
        typed_call!(
            crate::interface::FAMILY,
            0x0075_8d30,
            crate::interface::inventory_dialog::computers_menu_finish_intro(e, Ptr::new(this))
        );
    } else if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_42f0,
        crate::interface::menu_manager_p2::fn_007242f0(
            e,
            crate::word_as(this.wrapping_add(0x68)),
            crate::word_as(tile)
        )
    ) {
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(
                e,
                crate::word_as(this.wrapping_add(0xdc)),
                crate::word_as(0u32)
            )
        );
        let item = e
            .call(LIST_BOX_ITEM_OF, &args![this.wrapping_add(0x68), tile])
            .u32();
        if item == 0 {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0075_8a80,
                crate::interface::operations::computers_menu_display_previous_terminal(
                    e,
                    crate::word_as(Ptr::<()>::new(this))
                )
            );
        } else if word(e, item, 0x70) != 0 {
            engine_core::typed_call!(crate::interface::FAMILY, 0x0075_83b0, crate::interface::methods::computersmenu_clear_step(e, crate::word_as(Ptr::<()>::new(item)), crate::word_as(1u8)); words Ptr::<()>::new(item), 1u8);
            let reference = word(e, this, 0xac);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0050_1830,
                crate::forms::operations::terminal_menu_item_run_result_script(
                    e,
                    crate::word_as(item),
                    crate::word_as(reference)
                )
            );
            let sub_menu = word(e, item, 0x70);
            set_word(e, this, 0xa8, sub_menu);
            typed_call!(
                crate::interface::FAMILY,
                0x0075_86e0,
                crate::interface::inventory_dialog::list_available_items(e, Ptr::new(this), 1)
            );
        } else {
            engine_core::typed_call!(crate::interface::FAMILY, 0x0075_83b0, crate::interface::methods::computersmenu_clear_step(e, crate::word_as(Ptr::<()>::new(item)), crate::word_as(1u8)); words Ptr::<()>::new(item), 1u8);
            let reference = word(e, this, 0xac);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0050_1830,
                crate::forms::operations::terminal_menu_item_run_result_script(
                    e,
                    crate::word_as(item),
                    crate::word_as(reference)
                )
            );
            if first_word(e, item.wrapping_add(8)) != 0 {
                let result = word(e, this, 0x3c);
                let visible = get_value_q(e, result, TERMINAL_TRAIT_VISIBLE);
                let result = word(e, this, 0x3c);
                let value = get_value(e, result, TERMINAL_TRAIT_STRING);
                let text = first_word(e, item.wrapping_add(8));
                add_text(e, this, text, value, visible, 0);
                let time = now(e);
                let seconds = engine_core::typed_call!(
                    crate::multibound::FAMILY,
                    0x0043_d4d0,
                    crate::multibound::getters::setting_value(
                        e,
                        crate::word_as(SETTING_RESULT_TIME)
                    )
                );
                let seconds = e.mem.u32(seconds);
                set_word(e, this, 0xa0, time.wrapping_add(seconds.wrapping_mul(1000)));
            }
            if word(e, item, 0x6c) != 0 {
                if engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0075_8350,
                    crate::interface::operations::computersmenu_get_bool(
                        e,
                        crate::word_as(Ptr::<()>::new(item))
                    )
                ) {
                    let note = word(e, item, 0x6c);
                    let player = e.global::<u32>(TERMINAL_PLAYER);
                    if !engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0096_6c10,
                        crate::ai::playercharacter_p3::fn_00966c10(
                            e,
                            crate::word_as(player),
                            crate::word_as(note)
                        )
                    ) {
                        let note = word(e, item, 0x6c);
                        let player = e.global::<u32>(TERMINAL_PLAYER);
                        engine_core::typed_call!(crate::ai::FAMILY, 0x0096_6a70, crate::ai::playercharacter_p3::player_character_add_note(e, crate::word_as(player), crate::word_as(note), 0u8); words player, note, 0u32);
                        e.with_stack(8, |e, message| {
                            engine_core::typed_call!(
                                crate::magic::FAMILY,
                                0x0040_37b0,
                                crate::magic::lifecycle::calendar_get_date_string(
                                    e,
                                    crate::word_as(message)
                                )
                            );
                            let note = word(e, item, 0x6c);
                            let name = engine_core::typed_call!(
                                crate::cell_refs::FAMILY,
                                0x0040_8da0,
                                crate::cell_refs::methods::mapmarkerdata_get_offset(
                                    e,
                                    crate::word_as(note.wrapping_add(0x48))
                                )
                            );
                            let format = engine_core::typed_call!(
                                crate::game_update::FAMILY,
                                0x0040_3df0,
                                crate::game_update::readers::setting_string(
                                    e,
                                    crate::word_as(SETTING_NOTE_ADDED)
                                )
                            );
                            engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![message, format, name]); words message, format, name);
                            let time = x87_quiet_bits(e.global::<u32>(TERMINAL_MESSAGE_TIME));
                            let text = first_word(e, message.addr());
                            e.call(
                                TERMINAL_SHOW_MESSAGE,
                                &args![text, 0u32, NOTE_ICON, 0u32, time, 0u32],
                            );
                            engine_core::typed_call!(
                                crate::magic::FAMILY,
                                0x0040_37d0,
                                crate::magic::lifecycle::destruct(e, crate::word_as(message))
                            );
                        });
                    }
                }
                let note = word(e, item, 0x6c);
                let kind = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x005e_8d40,
                    crate::forms::methods::bgsnote_address_of_c_type(e, crate::word_as(note))
                ))
                .u32();
                if word(e, this, kind.wrapping_mul(4).wrapping_add(0xec)) != 0 {
                    let note = word(e, item, 0x6c);
                    let note_again = word(e, item, 0x6c);
                    let kind = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x005e_8d40,
                        crate::forms::methods::bgsnote_address_of_c_type(
                            e,
                            crate::word_as(note_again)
                        )
                    ))
                    .u32();
                    let function = word(e, this, kind.wrapping_mul(4).wrapping_add(0xec));
                    e.call(function, &args![this, note]);
                }
                let shows = e
                    .call(0x0075_8390, &engine_core::args![Ptr::<()>::new(item)])
                    .bool();
                e.set_global(NOTE_SHOWN, u8::from(shows));
                note_shown = true;
            } else if e
                .call(0x0075_8390, &engine_core::args![Ptr::<()>::new(item)])
                .bool()
            {
                typed_call!(
                    crate::interface::FAMILY,
                    0x0075_86e0,
                    crate::interface::inventory_dialog::list_available_items(e, Ptr::new(this), 0)
                );
            }
        }
    }
    if !note_shown {
        e.set_global(NOTE_SHOWN, 0u8);
    }
}

// Typed from 007585a0
pub fn blink_cursor(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    if e.global::<u32>(BLINK_GUARD) & 1 == 0 {
        let guard = e.global::<u32>(BLINK_GUARD) | 1;
        e.set_global(BLINK_GUARD, guard);
        let id = add_user_trait(e, BLINK_INTERVAL_TEXT);
        let cursor = word(e, this, 0x40);
        let interval = get_float(e, cursor, id);
        e.set_global(BLINK_INTERVAL, x87_store32(interval));
    }
    let time = now(e);
    if time > e.global::<u32>(BLINK_TIME) && word(e, this, 0xa4) != 0 {
        let value = word(e, this, 0xa4);
        let current = engine_core::typed_call!(
            crate::facegen::FAMILY,
            0x0048_8d50,
            crate::facegen::keyframe::get_time(e, crate::word_as(value))
        );

        let next = if current == e.global::<f64>(ONE) {
            0.0f32
        } else {
            1.0f32
        };
        let value = word(e, this, 0xa4);
        e.call(VALUE_SET_FLOAT, &args![value, next.to_bits(), 1u32]);
        let time = now(e);
        let sum = x87_add(f64::from(time), x87_m32(e.global::<u32>(BLINK_INTERVAL)));
        let next_time = super::bits(super::low_dword_signed(engine_core::x87::fistp_chop64(sum)));
        e.set_global(BLINK_TIME, next_time);
    } else if word(e, this, 0xa4) == 0 {
        let cursor = word(e, this, 0x40);
        let value = get_value_q(e, cursor, TERMINAL_TRAIT_VISIBLE);
        set_word(e, this, 0xa4, value);
    }
}

// Typed from 007586e0
pub fn list_available_items(e: &mut Engine, this: Ptr, push: u8) {
    let this = this.addr();
    if word(e, this, 0xa8) == 0 {
        return;
    }
    e.with_stack(8, |e, line| {
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_37b0, crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(line)));
        typed_call!(crate::interface::FAMILY, 0x0075_9f50, crate::interface::inventory_dialog::computers_menu_animating_text_manager_force_finish(e, text_manager(e, this)));
        e.vcall(this.wrapping_add(0x68), 0x1c, &args![]);
        if push != 0 {
            crate::forms::unplaced_a_005::prepend(e, this.wrapping_add(0x98), this.wrapping_add(0xa8));
        }
        let speed = rate_of(e, SETTING_CHAR_RATE_A);
        e.set_global(TEXT_SPEED, speed);
        let terminal = word(e, this, 0xa8);
        let description = e
            .vcall(
                terminal.wrapping_add(0x90),
                0x10,
                &args![terminal, 0x4353_4544u32],
            )
            .u32();
        let screen = word(e, this, 0x44);
        let value = get_value(e, screen, TERMINAL_TRAIT_STRING);
        if description != 0 && e.mem.u8(description) != 0 {
            let screen = word(e, this, 0x44);
            let same = if is_visible(e, screen) {
                let shown = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, value));
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_8b20, crate::dispatch::forward::forward_strcmp(e, crate::word_as(description), crate::word_as(shown)))).u32() == 0
            } else {
                false
            };
            if !same {
                let cursor = word(e, this, 0x64);
                set_int(e, cursor, TERMINAL_TRAIT_VISIBLE, 0);
                let screen = word(e, this, 0x44);
                let visible = get_value_q(e, screen, TERMINAL_TRAIT_VISIBLE);
                add_text(e, this, description, value, visible, -1);
            }
        }
        let terminal = word(e, this, 0xa8);
        let mut node = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_1150, crate::forms::unplaced_members::member_98(e, crate::word_as(terminal)));
        while node != 0 {
            let slot = terminal_node_item(e, node);
            if e.mem.u32(slot) == 0 {
                break;
            }
            let reference = word(e, this, 0xac);
            let slot = terminal_node_item(e, node);
            let item = e.mem.u32(slot);
            if engine_core::typed_call!(crate::scripts::FAMILY, 0x0068_0c30, crate::scripts::condition::condition_is_true(e, crate::word_as(item.wrapping_add(0x64)), crate::word_as(reference), 0u32))
            {
                let slot = terminal_node_item(e, node);
                let item = e.mem.u32(slot);
                let tile = {let parameters=args![Ptr::<()>::new(this.wrapping_add(0x68)), item, 0, 0, 0]; engine_core::typed_call!(crate::interface::FAMILY, 0x0075_a110, crate::interface::menu_navigation::computersmenu_update_tile_get_menu(e, crate::word_as(parameters[0]), crate::word_as(parameters[1]), crate::word_as(parameters[2]), crate::word_as(parameters[3]), crate::word_as(parameters[4])); registers parameters[0], parameters[1], parameters[2], parameters[3], parameters[4]).u32()};
                let enabled = add_user_trait(e, ENABLED_TEXT);
                set_int(e, tile, enabled, 0);
                let slot = terminal_node_item(e, node);
                let item = e.mem.u32(slot);
                let visited = e
                    .call(0x0075_8a60, &engine_core::args![Ptr::<()>::new(item)])
                    .bool();
                set_int(e, tile, TRAIT_0XFD6, u32::from(visited) + 1);
                let slot = terminal_node_item(e, node);
                let item = e.mem.u32(slot);
                let name = first_word(e, item);
                engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![line, TWO_STRINGS_FORMAT, PROMPT_TEXT, name]); words line, TWO_STRINGS_FORMAT, PROMPT_TEXT, name);
                let visible = get_value(e, tile, TERMINAL_TRAIT_VISIBLE);
                let value = get_value(e, tile, TRAIT_0X1004);
                let text = first_word(e, line.addr());
                add_text(e, this, text, value, visible, -1);
            }
            let slot = terminal_node_item(e, node);
            let item = e.mem.u32(slot);
            engine_core::typed_call!(crate::interface::FAMILY, 0x0075_83b0, crate::interface::methods::computersmenu_clear_step(e, crate::word_as(Ptr::<()>::new(item)), crate::word_as(0u8)); words Ptr::<()>::new(item), 0u8);
            node = word_at_four(e, node);
        }
        if word_at_four(e, this.wrapping_add(0x98)) != 0 {
            let tile = {let parameters=args![Ptr::<()>::new(this.wrapping_add(0x68)), 0, 0, 0, 0]; engine_core::typed_call!(crate::interface::FAMILY, 0x0075_a110, crate::interface::menu_navigation::computersmenu_update_tile_get_menu(e, crate::word_as(parameters[0]), crate::word_as(parameters[1]), crate::word_as(parameters[2]), crate::word_as(parameters[3]), crate::word_as(parameters[4])); registers parameters[0], parameters[1], parameters[2], parameters[3], parameters[4]).u32()};
            let enabled = add_user_trait(e, ENABLED_TEXT);
            set_int(e, tile, enabled, 0);
            let back = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3df0, crate::game_update::readers::setting_string(e, crate::word_as(SETTING_BACK)));
            engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![line, TWO_STRINGS_FORMAT, PROMPT_TEXT, back]); words line, TWO_STRINGS_FORMAT, PROMPT_TEXT, back);
            let visible = get_value(e, tile, TERMINAL_TRAIT_VISIBLE);
            let value = get_value(e, tile, TRAIT_0X1004);
            let text = first_word(e, line.addr());
            add_text(e, this, text, value, visible, -1);
        }
        e.mem.set_u8(this.wrapping_add(0xc1), 1);
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_37d0, crate::magic::lifecycle::destruct(e, crate::word_as(line)));
    });
}

// Typed from 00758ad0
pub fn computers_menu_display_intro(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    e.with_stack(0x18, |e, locals| {
        let line = locals.addr();
        let stars = line.wrapping_add(8);
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37b0,
            crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(line))
        );
        let fast = rate_of(e, SETTING_CHAR_RATE_A);
        let slow = rate_of(e, SETTING_CHAR_RATE_B);
        e.set_global(TEXT_SPEED, fast);
        let tile = word(e, this, 0x4c);
        let visible = get_value_q(e, tile, TERMINAL_TRAIT_VISIBLE);
        let value = get_value(e, tile, TERMINAL_TRAIT_STRING);
        let text = e
            .call(TERMINAL_SETTING_STRING, &args![SETTING_INTRO_A])
            .u32();
        add_text(e, this, text, value, visible, -1);
        e.set_global(TEXT_SPEED, slow);
        let setting = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(SETTING_INTRO_B))
        );
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![line, TWO_STRINGS_FORMAT, PROMPT_TEXT, setting]); words line, TWO_STRINGS_FORMAT, PROMPT_TEXT, setting);
        let tile = word(e, this, 0x50);
        let visible = get_value_q(e, tile, TERMINAL_TRAIT_VISIBLE);
        let value = get_value(e, tile, TERMINAL_TRAIT_STRING);
        let text = first_word(e, line);
        add_text(e, this, text, value, visible, -1);
        e.set_global(TEXT_SPEED, fast);
        let tile = word(e, this, 0x54);
        let visible = get_value_q(e, tile, TERMINAL_TRAIT_VISIBLE);
        let value = get_value(e, tile, TERMINAL_TRAIT_STRING);
        let text = e
            .call(TERMINAL_SETTING_STRING, &args![SETTING_INTRO_C])
            .u32();
        add_text(e, this, text, value, visible, -1);
        e.set_global(TEXT_SPEED, slow);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(stars),
                crate::word_as(0u32),
                0x10u32
            )
        );
        let reference = word(e, this, 0xac);
        let terminal = word(e, this, 0xa8);
        let count = e
            .call(TERMINAL_HACK_VALUE, &args![terminal, reference])
            .u32();
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(stars),
                crate::word_as(0x2au32),
                crate::word_as(count)
            )
        );
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![line, TWO_STRINGS_FORMAT, PROMPT_TEXT, stars]); words line, TWO_STRINGS_FORMAT, PROMPT_TEXT, stars);
        let tile = word(e, this, 0x58);
        let visible = get_value_q(e, tile, TERMINAL_TRAIT_VISIBLE);
        let value = get_value(e, tile, TERMINAL_TRAIT_STRING);
        let text = first_word(e, line);
        add_text(e, this, text, value, visible, -1);
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(line))
        );
    });
}

// Typed from 00758d30
pub fn computers_menu_finish_intro(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    let tile = word(e, this, 0x5c);
    set_int(e, tile, TRAIT_0XFAF, 0);
    typed_call!(
        crate::interface::FAMILY,
        0x0075_9f50,
        crate::interface::inventory_dialog::computers_menu_animating_text_manager_force_finish(
            e,
            text_manager(e, this)
        )
    );
    for offset in [0x4cu32, 0x50, 0x54, 0x58] {
        let tile = word(e, this, offset);
        set_int(e, tile, TERMINAL_TRAIT_VISIBLE, 0);
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0075_86e0,
        crate::interface::inventory_dialog::list_available_items(e, Ptr::new(this), 1)
    );
    let tile = word(e, this, 0x34);
    let visible = get_value_q(e, tile, TERMINAL_TRAIT_VISIBLE);
    let tile = word(e, this, 0x34);
    let value = get_value(e, tile, TERMINAL_TRAIT_STRING);
    let text = e
        .call(TERMINAL_SETTING_STRING, &args![SETTING_WELCOME_A])
        .u32();
    add_text(e, this, text, value, visible, 0);
    centre_tile(e, this, 0x34, |e| {
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(SETTING_WELCOME_A))
        )
    });
    let tile = word(e, this, 0x38);
    let visible = get_value_q(e, tile, TERMINAL_TRAIT_VISIBLE);
    let tile = word(e, this, 0x38);
    let value = get_value(e, tile, TERMINAL_TRAIT_STRING);
    let text = e
        .call(TERMINAL_SETTING_STRING, &args![SETTING_WELCOME_B])
        .u32();
    add_text(e, this, text, value, visible, 1);
    centre_tile(e, this, 0x38, |e| {
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(SETTING_WELCOME_B))
        )
    });
    let tile = word(e, this, 0x28);
    let visible = get_value_q(e, tile, TERMINAL_TRAIT_VISIBLE);
    let tile = word(e, this, 0x28);
    let value = get_value(e, tile, TERMINAL_TRAIT_STRING);
    let terminal = word(e, this, 0xa8);
    let text = e
        .call(0x0075_8fe0, &engine_core::args![Ptr::<()>::new(terminal)])
        .u32();
    add_text(e, this, text, value, visible, 2);
    centre_tile(e, this, 0x28, |e| {
        let terminal = word(e, this, 0xa8);
        engine_core::typed_call!(crate::interface::FAMILY, 0x0075_8fe0, crate::interface::lanes::computersmenu_query_setting_string(e, crate::word_as(Ptr::<()>::new(terminal))); registers Ptr::<()>::new(terminal))
            .u32()
    });
    let tile = word(e, this, 0x48);
    let visible = get_value_q(e, tile, TERMINAL_TRAIT_VISIBLE);
    let tile = word(e, this, 0x48);
    let value = get_value(e, tile, TERMINAL_TRAIT_STRING);
    add_text(e, this, PROMPT_TEXT, value, visible, -1);
    set_word(e, this, 0xb0, 2);
}

// Typed from 007590c0
pub fn show_note_page(e: &mut Engine, this: Ptr, note: u32) {
    let this = this.addr();
    typed_call!(
        crate::interface::FAMILY,
        0x0075_9f50,
        crate::interface::inventory_dialog::computers_menu_animating_text_manager_force_finish(
            e,
            text_manager(e, this)
        )
    );
    let speed = rate_of(e, SETTING_NOTE_RATE);
    e.set_global(TEXT_SPEED, speed);
    let tile = word(e, this, 0x2c);
    set_int(e, tile, TERMINAL_TRAIT_VISIBLE, 0);
    let tile = word(e, this, 0x30);
    set_int(e, tile, TERMINAL_TRAIT_0XFA9, 0);
    let tile = word(e, this, 0x30);
    set_int(e, tile, TERMINAL_TRAIT_VISIBLE, 1);
    if word(e, this, 0xbc) == 0 {
        let description = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005e_91d0,
            crate::forms::components::bgsnote_query_2(e, crate::word_as(note))
        );
        let text = e
            .vcall(description, 0x10, &args![note, 0x4d41_4e54u32])
            .u32();
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(this.wrapping_add(0xb4)),
                crate::word_as(text),
                crate::word_as(0u32)
            ); registers this.wrapping_add(0xb4), text, 0u32
        );
        let text = first_word(e, this.wrapping_add(0xb4));
        set_word(e, this, 0xbc, text);
    }
    let page = word(e, this, 0x60);
    let available = get_float(e, page, TRAIT_0XFBC);
    let screen = word(e, this, 0x44);
    let extent = get_float(e, screen, TRAIT_HEIGHT);
    let screen = word(e, this, 0x44);
    let font_number = get_float(e, screen, TRAIT_0XFB9);
    let font_index = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, font_number)
    ))
    .u32()
    .wrapping_sub(1);
    let fonts = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_d5b0,
        crate::scripts::fields::tesscriptfunctions_read_debug_line_array(e)
    );
    let font = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_d5c0,
        crate::scripts::components::tesscriptfunctions_get_stride(
            e,
            crate::word_as(fonts),
            crate::word_as(font_index)
        )
    );
    let line_height = f64::from(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_9450,
        crate::interface::fields::computersmenu_read_f32_at_2c(
            e,
            crate::word_as(Ptr::<()>::new(font))
        )
    ));

    let lines = x87_sub(available, x87_div(extent, line_height));
    let lines = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, lines)
    ))
    .u32()
    .wrapping_add(1);
    let page = word(e, this, 0x60);
    let page_width = get_float(e, page, TRAIT_0XFBA);
    let page_width = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, page_width)
    ))
    .u32();
    e.with_stack(0x28, |e, text_data| {
        engine_core::typed_call!(
            super::FAMILY,
            0x0075_9330,
            super::unplaced_a_012::font_text_data_ctor(
                e, text_data, page_width, 0u32, 0u32, lines, 10u32,
            )
        );
        let text = word(e, this, 0xbc);
        let page = word(e, this, 0x60);
        let font_number = get_float(e, page, TRAIT_0XFB9);
        let font_index = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, font_number)
        ))
        .u32()
        .wrapping_sub(1);
        let fonts = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005b_d5b0,
            crate::scripts::fields::tesscriptfunctions_read_debug_line_array(e)
        );
        let font = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005b_d5c0,
            crate::scripts::components::tesscriptfunctions_get_stride(
                e,
                crate::word_as(fonts),
                crate::word_as(font_index)
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_2fb0,
            crate::dispatch::text_layout::prep_text(
                e,
                crate::word_as(font),
                crate::word_as(text),
                crate::word_as(text_data)
            )
        );
        let page = word(e, this, 0x60);
        let visible = get_value_q(e, page, TERMINAL_TRAIT_VISIBLE);
        let page = word(e, this, 0x60);
        let value = get_value(e, page, TERMINAL_TRAIT_STRING);
        let laid_out = first_word(e, text_data.addr());
        add_text(e, this, laid_out, value, visible, -1);
        let length = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_48e0,
            crate::magic::methods::effectitem_query_offset(
                e,
                crate::word_as(this.wrapping_add(0xb4))
            )
        );
        let used = e.mem.u32(text_data.addr().wrapping_add(0x18));
        let step = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_f5a0,
            crate::extra_data::arrays::min_word(e, crate::word_as(used), crate::word_as(length))
        );
        let next = step.wrapping_add(word(e, this, 0xbc));
        set_word(e, this, 0xbc, next);
        let next = word(e, this, 0xbc);
        if e.mem.u8(next) == 0 {
            set_word(e, this, 0xbc, 0);
        }
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0075_93e0,
            crate::interface::lifecycle::font_text_data_destructor(e, crate::word_as(text_data))
        );
    });
}

// Typed from 007598d0
pub fn computers_menu_animating_text_manager_update(e: &mut Engine, this: Ptr) {
    let mut stretched = false;
    let mut reached_item = false;
    while !engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0076_b610,
        crate::scene::helpers::word_8_is_zero(e, crate::word_as(this))
    ) && now(e) > e.global::<u32>(NEXT_ITEM_TIME)
    {
        let item = head_item(e, this);
        if engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0075_9d80,
            crate::interface::fields::computersmenu_read_u8_at_29(
                e,
                crate::word_as(Ptr::<()>::new(item))
            )
        ) == 0
        {
            reached_item = true;
            break;
        }
        let removed = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x007b_5390,
            crate::dispatch::unplaced_a_011::list_pop_head(e, crate::word_as(this))
        );
        if menu_word(e, 0xb0) == 0 {
            if removed != 0 {
                let text = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_8b50,
                    crate::cell_refs::tes_p2::fn_00458b50(e, crate::word_as(removed))
                );
                if e.mem.u8(text) == e.mem.u8(PROMPT_TEXT) {
                    let me = e.global::<u32>(MENU_SINGLETON);
                    engine_core::typed_call!(
                        crate::bs_audio::FAMILY,
                        0x00ad_8830,
                        crate::bs_audio::handle::play(
                            e,
                            crate::word_as(me.wrapping_add(0xdc)),
                            crate::word_as(0u32)
                        )
                    );
                }
            }
            let next = now(e).wrapping_add(500);
            e.set_global(NEXT_ITEM_TIME, next);
        } else if removed != 0 {
            let tile = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_01f0,
                crate::interface::interface_ranges::fn_007001f0(e, crate::word_as(removed))
            );
            if tile == menu_word(e, 0x44) {
                let cursor = menu_word(e, 0x64);
                set_int(e, cursor, TERMINAL_TRAIT_VISIBLE, 1);
            }
        }
        if removed != 0 {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0075_98a0,
                crate::interface::methods::animating_text_destruct(
                    e,
                    crate::word_as(Ptr::<()>::new(removed)),
                    1u32
                )
            );
        }
    }
    if reached_item {
        let prompt = if menu_word(e, 0xb0) == 0 {
            let item = head_item(e, this);
            let text = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_8b50,
                crate::cell_refs::tes_p2::fn_00458b50(e, crate::word_as(item))
            );
            e.mem.u8(text) == e.mem.u8(PROMPT_TEXT)
        } else {
            false
        };
        if prompt {
            let item = head_item(e, this);
            let shown = crate::forms::unplaced_a_005::read_word_24(e, item);
            let before = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0044_a670,
                crate::forms::debug_string::text_length(e, crate::word_as(shown))
            );
            let item = head_item(e, this);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x006f_fea0,
                super::records::update_text(e, crate::word_as(item))
            );
            let item = head_item(e, this);
            let shown = crate::forms::unplaced_a_005::read_word_24(e, item);
            let after = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0044_a670,
                crate::forms::debug_string::text_length(e, crate::word_as(shown))
            );
            let mut i = 0u32;
            while i < after.wrapping_sub(before) {
                let item = head_item(e, this);
                let delay = engine_core::typed_call!(
                    crate::facegen::FAMILY,
                    0x0044_edb0,
                    crate::facegen::keyframe::word_at_10(e, crate::word_as(item))
                );
                let delay = delay.wrapping_mul(i) / after.wrapping_sub(before);
                e.with_stack(0xc, |e, handle| {
                    let audio = engine_core::typed_call!(
                        crate::audio::FAMILY,
                        0x00ad_9060,
                        crate::audio::bsaudiomanager::bs_audio_manager_q_instance(e)
                    )
                    .addr();
                    let sound = engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ae_5680, crate::bs_audio::bsaudiomanager::bs_audio_manager_get_sound_handle_by_name(e,crate::word_as(audio),crate::word_as(handle),crate::word_as(SOUND_CHAR_SINGLE),crate::word_as(0x121u32)); registers audio, handle, SOUND_CHAR_SINGLE, 0x121u32)
                        .u32();
                    engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8870, crate::bs_audio::handle::play_after(e,crate::word_as(sound),crate::word_as(delay),crate::word_as(0u32)));
                    engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x0048_3710,
                        crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
                    );
                });
                i = i.wrapping_add(1);
            }
        } else {
            let item = head_item(e, this);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x006f_fea0,
                super::records::update_text(e, crate::word_as(item))
            );
            let me = e.global::<u32>(MENU_SINGLETON);
            engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8830,
                crate::bs_audio::handle::play(
                    e,
                    crate::word_as(me.wrapping_add(0xd0)),
                    crate::word_as(0u32)
                )
            );
        }
        let mut x = 0i32;
        let mut y = 0i32;
        let item = head_item(e, this);
        let tile = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_01f0,
            crate::interface::interface_ranges::fn_007001f0(e, crate::word_as(item))
        );
        stretched = get_value(e, tile, TRAIT_0XFBA) != 0;
        let mut ancestor = tile;
        while ancestor != 0 {
            let cursor = menu_word(e, 0x40);
            let stop = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, cursor));
            if ancestor == stop {
                break;
            }
            let value = get_float(e, ancestor, TRAIT_X);
            x = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, value)
            ))
            .i32()
            .wrapping_add(x);
            let value = get_float(e, ancestor, TRAIT_Y);
            y = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, value)
            ))
            .i32()
            .wrapping_add(y);
            ancestor = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, ancestor));
        }
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_4640, crate::dispatch::tile_graph::update_tile(e, crate::word_as(tile), crate::word_as(0u32)); words tile, 0u32);
        let me = e.global::<u32>(MENU_SINGLETON);
        if engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_42f0,
            crate::interface::menu_manager_p2::fn_007242f0(
                e,
                crate::word_as(me.wrapping_add(0x68)),
                crate::word_as(tile)
            )
        ) {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_4620,
                crate::dispatch::tile_graph::update_children(e, crate::word_as(tile), 0)
            );
            let id = add_user_trait(e, TEXT_WIDTH_TEXT);
            let width = get_float(e, tile, id);
            let value = x87_store32(x87_add(width, f64::from(x)));
            let cursor = menu_word(e, 0x40);
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(cursor), crate::word_as(TRAIT_X), crate::word_as(value), 1u8); words cursor, TRAIT_X, value, 1u32);
            let id = add_user_trait(e, TEXT_Y_TEXT);
            let height = get_float(e, tile, id);
            let value = x87_store32(x87_add(height, f64::from(y)));
            let cursor = menu_word(e, 0x40);
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(cursor), crate::word_as(TRAIT_Y), crate::word_as(value), 1u8); words cursor, TRAIT_Y, value, 1u32);
        } else if !stretched {
            let width = get_float(e, tile, TRAIT_WIDTH);
            let value = x87_store32(x87_add(width, f64::from(x)));
            let cursor = menu_word(e, 0x40);
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(cursor), crate::word_as(TRAIT_X), crate::word_as(value), 1u8); words cursor, TRAIT_X, value, 1u32);
            let cursor = menu_word(e, 0x40);
            set_int(e, cursor, TRAIT_Y, bits(y));
        }
    }
    if engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0076_b610,
        crate::scene::helpers::word_8_is_zero(e, crate::word_as(this))
    ) || stretched
    {
        let result = menu_word(e, 0x3c);
        let width = if is_visible(e, result) {
            let result = menu_word(e, 0x3c);
            x87_store32(get_float(e, result, TRAIT_WIDTH))
        } else {
            0.0f32.to_bits()
        };
        let result = menu_word(e, 0x3c);
        let x = get_float(e, result, TRAIT_X);
        let x = x87_store32(x87_add(x, x87_m32(width)));
        let cursor = menu_word(e, 0x40);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(cursor), crate::word_as(TRAIT_X), crate::word_as(x), 1u8); words cursor, TRAIT_X, x, 1u32);
        let result = menu_word(e, 0x3c);
        let y = x87_store32(get_float(e, result, TRAIT_Y));
        let cursor = menu_word(e, 0x40);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(cursor), crate::word_as(TRAIT_Y), crate::word_as(y), 1u8); words cursor, TRAIT_Y, y, 1u32);
    }
}

// Typed from 00759f50
pub fn computers_menu_animating_text_manager_force_finish(e: &mut Engine, this: Ptr) {
    e.with_stack(4, |e, iterator| {
        let first = first_word(e, this.addr());
        e.mem.set_u32(iterator.addr(), first);
        while e.mem.u32(iterator.addr()) != 0 {
            let slot = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0057_cbe0,
                crate::scene::frame::list_step(e, crate::word_as(this), crate::word_as(iterator))
            );
            let item = e.mem.u32(slot);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_0110,
                crate::interface::components::animating_text_force_finish(e, crate::word_as(item))
            );
        }
    });
}

// Typed from 0075a3b0
pub fn list_box_terminal_menu_item_remove_all(e: &mut Engine, this: Ptr<ListBox>) {
    let base = this.addr();
    loop {
        let node = word(e, base, 8);
        if node == 0 {
            break;
        }
        let slot = terminal_node_item(e, node);
        if e.mem.u32(slot) == 0 {
            break;
        }
        let node = word(e, base, 8);
        let next = word_at_four(e, node);
        release_list_item(e, this, |e| {
            let node = word(e, base, 8);
            let slot = terminal_node_item(e, node);
            e.mem.u32(slot)
        });
        let node = word(e, base, 8);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x006e_cd40,
            crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                e,
                crate::word_as(node),
                0u32
            )
        );
        let node = word(e, base, 8);
        if node != 0 {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0047_02f0,
                crate::scene::containers::list_delete(e, crate::word_as(node), 1u32)
            );
        }
        set_word(e, base, 8, next);
    }
    if word(e, base, 4) != 0 {
        release_list_item(e, this, |e| word(e, base, 4));
    }
    set_word(e, base, 4, 0);
    e.set(this, ListBox::usNextIndex, 0);
    e.set(this, ListBox::fTotalListHeight, 0.0);
    if !e.get(this, ListBox::pContainerRect).is_null() {
        let id = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(TEXT_NUM_FILTERED))
            )
            .to_ne_bytes(),
        );
        let container = e.get(this, ListBox::pContainerRect).addr();
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(container), crate::word_as(id), crate::word_as(0.0f32.to_bits()), 1u8); words container, id, 0.0f32.to_bits(), 1u32);
    }
    {
        let parameters = args![this];
        engine_core::typed_call!(crate::interface::FAMILY, 0x0075_aef0, crate::interface::menu_navigation::list_box_terminal_menu_item_set_total_list_height(e, crate::word_as(parameters[0])); registers parameters[0]);
    };
    e.set(this, ListBox::pHighlightedItem, Ptr::NULL);
    {
        let parameters = args![this];
        engine_core::typed_call!(crate::interface::FAMILY, 0x0075_abd0, crate::interface::menu_navigation::list_box_terminal_menu_item_update_highlight_box_pos(e, crate::word_as(parameters[0])); registers parameters[0]);
    };
}

// Typed from 0075a680
pub fn list_box_terminal_menu_item_get_highlight_target(
    e: &mut Engine,
    this: Ptr<ListBox>,
    direction: u32,
) -> u32 {
    let step = match direction {
        1 => -1,
        2 => 1,
        0xf => page_step(e, this, true),
        0x10 => page_step(e, this, false),
        _ => 0,
    };
    let mut target = 0u32;
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_ab20,
        crate::interface::components::list_box_terminal_menu_item_is_enabled(
            e,
            crate::word_as(this)
        )
    ) && step != 0
        && e.get(this, ListBox::usNextIndex) != 0
    {
        let last = i32::from(e.get(this, ListBox::usNextIndex)) - 1;
        let mut index = if !e.get(this, ListBox::pHighlightedItem).is_null() {
            let highlighted = e.get(this, ListBox::pHighlightedItem).addr();
            let value = get_float(e, highlighted, TRAIT_LIST_INDEX);
            let moved = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, value)
            ))
            .i32()
            .wrapping_add(step);
            if moved < 0 {
                0
            } else if moved > last {
                last
            } else {
                moved
            }
        } else if step > 0 {
            0
        } else {
            last
        };
        'search: loop {
            let mut node = if this.is_null() {
                0
            } else {
                this.addr().wrapping_add(4)
            };
            while target == 0 && node != 0 {
                let slot = terminal_node_item(e, node);
                if e.mem.u32(slot) == 0 {
                    break;
                }
                let slot = terminal_node_item(e, node);
                let tile = e.mem.u32(e.mem.u32(slot));
                let value = get_float(e, tile, TRAIT_LIST_INDEX);

                if f64::from(index) == value {
                    let slot = terminal_node_item(e, node);
                    target = e.mem.u32(e.mem.u32(slot));
                }
                node = word_at_four(e, node);
            }
            if target == 0 || tile_enabled(e, target) {
                break;
            }
            target = 0;
            if step > 0 {
                index = index.wrapping_add(1);
                if index > last {
                    index = last - 1;
                    loop {
                        if target != 0 && tile_enabled(e, target) {
                            break 'search;
                        }
                        if index < 0 {
                            break 'search;
                        }
                        target = e.vcall(this.addr(), 0x14, &args![index, 0u32]).u32();
                        index = index.wrapping_sub(1);
                    }
                }
            } else if step < 0 {
                index = index.wrapping_sub(1);
                if index < 0 {
                    index = 1;
                    loop {
                        if target != 0 && tile_enabled(e, target) {
                            break 'search;
                        }
                        if index > last {
                            break 'search;
                        }
                        target = e.vcall(this.addr(), 0x14, &args![index, 0u32]).u32();
                        index = index.wrapping_add(1);
                    }
                }
            }
        }
    }
    if target != e.get(this, ListBox::pHighlightedItem).addr() {
        target
    } else {
        0
    }
}

// Typed from 0075aa50
pub fn list_box_terminal_menu_item_synchronize(e: &mut Engine, this: Ptr<ListBox>) {
    e.set(this, ListBox::usNextIndex, 0);
    e.set(this, ListBox::fTotalListHeight, 0.0);
    let mut node = if this.is_null() {
        0
    } else {
        this.addr().wrapping_add(4)
    };
    while node != 0 {
        let slot = terminal_node_item(e, node);
        if e.mem.u32(slot) == 0 {
            break;
        }
        let slot = terminal_node_item(e, node);
        if e.mem.u8(e.mem.u32(slot).wrapping_add(8)) == 0 {
            let index = u32::from(e.get(this, ListBox::usNextIndex));
            let next = e.get(this, ListBox::usNextIndex).wrapping_add(1);
            e.set(this, ListBox::usNextIndex, next);
            let slot = terminal_node_item(e, node);
            let tile = e.mem.u32(e.mem.u32(slot));
            set_int(e, tile, TRAIT_LIST_INDEX, index);
            let slot = terminal_node_item(e, node);
            let tile = e.mem.u32(e.mem.u32(slot));
            engine_core::typed_call!(crate::interface::FAMILY, 0x0072_69d0, crate::interface::menu_selection::list_box_init_tile_position(e, crate::word_as(this), crate::word_as(tile)); registers this, tile);
        }
        node = word_at_four(e, node);
    }
    {
        let parameters = args![this];
        engine_core::typed_call!(crate::interface::FAMILY, 0x0075_aef0, crate::interface::menu_navigation::list_box_terminal_menu_item_set_total_list_height(e, crate::word_as(parameters[0])); registers parameters[0]);
    };
    {
        let parameters = args![this];
        engine_core::typed_call!(crate::interface::FAMILY, 0x0075_abd0, crate::interface::menu_navigation::list_box_terminal_menu_item_update_highlight_box_pos(e, crate::word_as(parameters[0])); registers parameters[0]);
    };
}

// Typed from 0075b020
pub fn list_box_terminal_menu_item_num_unfiltered(e: &mut Engine, this: Ptr<ListBox>) -> i32 {
    if e.global::<u32>(NUM_FILTERED_GUARD) & 1 == 0 {
        let guard = e.global::<u32>(NUM_FILTERED_GUARD) | 1;
        e.set_global(NUM_FILTERED_GUARD, guard);
        let id = add_user_trait(e, TEXT_NUM_FILTERED);
        e.set_global(TERMINAL_FILTERED_TRAIT, id);
    }
    let count = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_6c40,
        crate::interface::small_units::fn_00726c40(e, crate::word_as(this))
    );
    let id = e.global::<u32>(TERMINAL_FILTERED_TRAIT);
    let container = e.get(this, ListBox::pContainerRect).addr();
    let filtered = get_float(e, container, id);
    let filtered = super::bits(super::low_dword_signed(engine_core::x87::fistp_chop64(
        filtered,
    )));
    count.wrapping_sub(filtered) as i32
}

// Typed from 0075b310
pub fn container_menu_create(e: &mut Engine, reference: u32, mode: i32) -> u32 {
    let interface = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    engine_core::typed_call!(crate::interface::FAMILY, 0x0075_b6e0, crate::interface::methods::containermenu_set_flag_holder(e, crate::word_as(0u8)); words 0u8);
    if reference == 0 && mode != 4 {
        return 0;
    }
    let class = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_b700,
        crate::interface::fields::containermenu_return_constant(e)
    );
    let old = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(class))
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
    let found = if root != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_3c90,
            crate::dispatch::tile_graph::get_menu(e, crate::word_as(root))
        )
        .addr()
    } else {
        0
    };
    e.set_global(CONTAINER_MENU, found);
    if me(e) != 0 {
        let class = e.vcall(me(e), 0x34, &args![]).u32();
        if class
            == engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0075_b700,
                crate::interface::fields::containermenu_return_constant(e)
            )
        {
            return finish_create(e, root, interface, reference, mode);
        }
    }
    if me(e) != 0 && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, me(e))) != 0 {
        let old = me(e);
        e.vcall(old, 0, &args![1u32]);
    }
    0
}

// Typed from 0075b710
pub fn container_tiles_ready(e: &mut Engine, this: Ptr<ContainerMenu>) -> bool {
    (0..0x13).all(|i| tile_at(e, this.addr(), 0x28 + 4 * i) != 0)
}

// Typed from 0075b750
pub fn container_menu_close(e: &mut Engine) {
    if me(e) == 0 {
        return;
    }
    let bark = me(e).wrapping_add(REACTIVITY_BARK);
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8da0,
        crate::bs_audio::handle::fade_out_and_release(
            e,
            crate::word_as(bark),
            crate::word_as(0x64u32)
        )
    );
    match e.get(menu(e), ContainerMenu::eContainerMode) {
        1 => {
            let reference = e.get(menu(e), ContainerMenu::pContainerRef);
            {
                let parameters = args![menu(e), reference, 0];
                engine_core::typed_call!(crate::interface::FAMILY, 0x0075_baf0, crate::interface::menu_navigation::container_menu_play_container_sound(e, crate::word_as(parameters[0]), crate::word_as(parameters[1]), crate::word_as(parameters[2])); registers parameters[0], parameters[1], parameters[2]);
            };
        }
        2 => {
            let reference = e.get(menu(e), ContainerMenu::pContainerRef);
            let actor = if is_actor(e, reference) {
                e.get(menu(e), ContainerMenu::pContainerRef)
            } else {
                0
            };
            if actor == 0 && e.get(menu(e), ContainerMenu::iValueStolen) > 0 {
                let reference = e.get(menu(e), ContainerMenu::pContainerRef);
                let owner = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7790,
                    crate::cell_refs::refr_ownership::owner(e, crate::word_as(reference))
                );
                let stolen = e.get(menu(e), ContainerMenu::iValueStolen);
                let reference = e.get(menu(e), ContainerMenu::pContainerRef);
                let player = player_actor(e);
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x008b_fa40,
                    crate::ai::actor_p7::steal_alarm(
                        e,
                        crate::word_as(player),
                        crate::word_as(reference),
                        0u32,
                        0u32,
                        crate::word_as(stolen),
                        crate::word_as(owner)
                    )
                );
            }
            let reference = e.get(menu(e), ContainerMenu::pContainerRef);
            {
                let parameters = args![menu(e), reference, 0];
                engine_core::typed_call!(crate::interface::FAMILY, 0x0075_baf0, crate::interface::menu_navigation::container_menu_play_container_sound(e, crate::word_as(parameters[0]), crate::word_as(parameters[1]), crate::word_as(parameters[2])); registers parameters[0], parameters[1], parameters[2]);
            };
        }
        4 => {
            if !engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0052_5430,
                crate::game_update::readers::word_8_set(e, 0x011f_2250u32)
            ) {
                let player = player_actor(e);
                e.vcall(player, 0x340, &args![9u32]);
            }
        }
        3 => close_companion(e),
        _ => {}
    }
    let list = me(e).wrapping_add(ACTIVE_MINE_LIST);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(list))
    );
    let tile = tile_at(e, me(e), 4);
    set_trait_from_int(e, tile, 0x1772, 1);
    let this = me(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_d910,
        crate::dispatch::menu_archive::start_fade_out(e, crate::word_as(this))
    );
    let player = player_actor(e);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
    if e.vcall(process, 0x474, &args![1u32]).bool() {
        let player = player_actor(e);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0095_0030,
            crate::ai::operations::player_character_update_player_3d(e, crate::word_as(player))
        );
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0077_8b10,
        crate::interface::operations::hud_main_menu_refresh_info_for_ref(e)
    );
}

// Typed from 0075be80
pub fn container_menu_do_click(e: &mut Engine, this: Ptr<ContainerMenu>, id: i32, tile: u32) {
    if tile == 0 && (0..0x13).contains(&id) {
        let _ = tile_at(e, this.addr(), 0x28 + 4 * id as u32);
    }
    match id {
        0..=2 => {
            let sound = e.get(this, ContainerMenu::eFilterSound);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_6f30,
                crate::interface::interface_cpp_p2::interface_play_menu_sound(
                    e,
                    crate::word_as(sound)
                )
            );
            step_filter(
                e,
                this,
                id != 0,
                ContainerMenu::eItemsFilterMode,
                0x2c,
                ITEMS,
            );
        }
        5..=7 => {
            let sound = e.get(this, ContainerMenu::eFilterSound);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_6f30,
                crate::interface::interface_cpp_p2::interface_play_menu_sound(
                    e,
                    crate::word_as(sound)
                )
            );
            step_filter(
                e,
                this,
                id != 5,
                ContainerMenu::eContainerFilterMode,
                0x40,
                CONTAINER,
            );
        }
        10 => {
            let list = this.addr() + CONTAINER;
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0073_14c0,
                crate::interface::barter_menu::fn_007314c0(
                    e,
                    crate::word_as(list),
                    crate::word_as(TAKE_ALL_FUNC),
                    crate::word_as(0u32),
                    crate::word_as(0x7fff_ffffu32)
                )
            );
            play_named_sound(e, TAKE_ALL_SOUND);
            typed_call!(
                crate::interface::FAMILY,
                0x0075_b750,
                crate::interface::inventory_dialog::container_menu_close(e)
            );
        }
        11 => {
            typed_call!(
                crate::interface::FAMILY,
                0x0075_b750,
                crate::interface::inventory_dialog::container_menu_close(e)
            )
        }
        20 => click_item(e, this),
        _ => {}
    }
}

// Typed from 0075c280
pub fn container_menu_update_lists(e: &mut Engine, this: Ptr<ContainerMenu>, form: u32) {
    let me_addr = this.addr();
    let current = e.get(this, ContainerMenu::plbCurrListbox);
    if current != 0 && e.vcall(current, 4, &args![]).u32() != 0 {
        let current = e.get(this, ContainerMenu::plbCurrListbox);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0073_12e0,
            crate::interface::map_menu::list_box_bgs_note_save_list_state(
                e,
                crate::word_as(current)
            )
        );
    }
    if e.get(this, ContainerMenu::eContainerMode) == 4 {
        let player = player_actor(e);
        let mods = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0075_cc70,
            crate::interface::fields::containermenu_member_address_at_df4(
                e,
                crate::word_as(player)
            )
        );
        e.vcall(me_addr + CONTAINER, 0x1c, &args![]);
        let mut index = 0u32;
        while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, mods)) {
            let slot = engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006a_7ad0,
                crate::pathing::search::element(e, crate::word_as(mods), crate::word_as(index))
            );
            let item = e.mem.u32(slot);
            let name = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_e2d0,
                crate::forms::operations::item_change_get_full_name(e, crate::word_as(item))
            );
            let slot = engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006a_7ad0,
                crate::pathing::search::element(e, crate::word_as(mods), crate::word_as(index))
            );
            let item = e.mem.u32(slot);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_a320,
                crate::interface::item_list_box::list_box_add_item(
                    e,
                    crate::word_as(me_addr + CONTAINER),
                    crate::word_as(item),
                    crate::word_as(name),
                    0u32,
                    engine_core::Ptr::new(0)
                )
            );
            index = index.wrapping_add(1);
        }
        if form != 0 {
            let player = player_actor(e);
            let changes = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_f220,
                crate::forms::component_queries::inventory_changes_get_inventory_changes(
                    e,
                    crate::word_as(player)
                )
            ))
            .u32();
            typed_call!(
                crate::interface::FAMILY,
                0x0075_cc90,
                crate::interface::inventory_dialog::container_menu_update_item_in_list(
                    e,
                    this,
                    form,
                    changes,
                    me_addr + ITEMS
                )
            );
        } else {
            let player = player_actor(e);
            fill_list(e, me_addr + ITEMS, player);
        }
    } else if form != 0 {
        let player = player_actor(e);
        let player_changes = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_f220,
            crate::forms::component_queries::inventory_changes_get_inventory_changes(
                e,
                crate::word_as(player)
            )
        ))
        .u32();
        let reference = e.get(this, ContainerMenu::pContainerRef);
        let container_changes = if reference != 0 {
            let reference = e.get(this, ContainerMenu::pContainerRef);
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_f220,
                crate::forms::component_queries::inventory_changes_get_inventory_changes(
                    e,
                    crate::word_as(reference)
                )
            ))
            .u32()
        } else {
            0
        };
        let ammo = if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32() == 0x28 {
            let reference = e.get(this, ContainerMenu::pContainerRef);
            let actor = if is_actor(e, reference) {
                e.get(this, ContainerMenu::pContainerRef)
            } else {
                0
            };
            e.call(WEAPON_CURRENT_AMMO, &args![form, actor]).u32()
        } else {
            0
        };
        typed_call!(
            crate::interface::FAMILY,
            0x0075_cc90,
            crate::interface::inventory_dialog::container_menu_update_item_in_list(
                e,
                this,
                form,
                player_changes,
                me_addr + ITEMS
            )
        );
        if ammo != 0 {
            typed_call!(
                crate::interface::FAMILY,
                0x0075_cc90,
                crate::interface::inventory_dialog::container_menu_update_item_in_list(
                    e,
                    this,
                    ammo,
                    player_changes,
                    me_addr + ITEMS
                )
            );
        }
        if e.get(this, ContainerMenu::eContainerMode) == 3 {
            let reference = e.get(this, ContainerMenu::pContainerRef);
            fill_list(e, me_addr + CONTAINER, reference);
        } else {
            typed_call!(
                crate::interface::FAMILY,
                0x0075_cc90,
                crate::interface::inventory_dialog::container_menu_update_item_in_list(
                    e,
                    this,
                    form,
                    container_changes,
                    me_addr + CONTAINER
                )
            );
            if ammo != 0 {
                typed_call!(
                    crate::interface::FAMILY,
                    0x0075_cc90,
                    crate::interface::inventory_dialog::container_menu_update_item_in_list(
                        e,
                        this,
                        ammo,
                        container_changes,
                        me_addr + CONTAINER
                    )
                );
            }
        }
    } else {
        let player = player_actor(e);
        fill_list(e, me_addr + ITEMS, player);
        let reference = e.get(this, ContainerMenu::pContainerRef);
        fill_list(e, me_addr + CONTAINER, reference);
    }
    add_active_mines(e, this, form);
    add_dropped_weapon(e, this, form);
    for list in [ITEMS, CONTAINER] {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0073_14c0,
            crate::interface::barter_menu::fn_007314c0(
                e,
                crate::word_as(me_addr + list),
                crate::word_as(INIT_FUNC),
                crate::word_as(0u32),
                crate::word_as(0x7fff_ffffu32)
            )
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0073_0bb0,
            crate::interface::barter_menu::list_box_item_change_filter(
                e,
                crate::word_as(me_addr + list),
                crate::word_as(FILTER_MODE_FUNC)
            )
        );
        e.vcall(me_addr + list, 0x20, &args![COMPARE_FUNC]);
    }
    show_weights(e);
    restore_current_list(e, this);
}

// Typed from 0075cc90
pub fn container_menu_update_item_in_list(
    e: &mut Engine,
    _this: Ptr<ContainerMenu>,
    form: u32,
    changes: u32,
    list: u32,
) {
    e.with_stack(8, |e, group| {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_a2d0,
            crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(group))
        );
        if changes != 0 && form != 0 && list != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004d_4b00,
                crate::forms::inventorychanges::inventory_changes_get_item_group(
                    e,
                    crate::word_as(changes),
                    crate::word_as(form),
                    crate::word_as(group)
                )
            );
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_a200,
                crate::interface::item_list_box::list_box_remove_item_group(
                    e,
                    crate::word_as(list),
                    crate::word_as(form)
                )
            );
            let mut node = group.addr();
            while node != 0 {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                if e.mem.u32(slot) == 0 {
                    break;
                }
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let name = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004b_e2d0,
                    crate::forms::operations::item_change_get_full_name(
                        e,
                        crate::word_as(e.mem.u32(slot))
                    )
                );
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let item = e.mem.u32(slot);
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0071_a320,
                    crate::interface::item_list_box::list_box_add_item(
                        e,
                        crate::word_as(list),
                        crate::word_as(item),
                        crate::word_as(name),
                        0u32,
                        engine_core::Ptr::new(0)
                    )
                );
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0047_0470,
                crate::scene::containers::list_clear(e, crate::word_as(group))
            );
        }
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0046_ffb0,
            crate::scene::containers::list_destruct(e, crate::word_as(group))
        );
    });
}

// Typed from 0075cd70
pub fn container_menu_do_enter(e: &mut Engine, this: Ptr<ContainerMenu>, id: i32, tile: u32) {
    let me_addr = this.addr();
    let tile = if tile == 0 && (0..0x13).contains(&id) {
        tile_at(e, me_addr, 0x28 + 4 * id as u32)
    } else {
        tile
    };
    match id {
        0x15 | 0x16 => {
            let (cleared, current) = if id == 0x15 {
                (CONTAINER, ITEMS)
            } else {
                (ITEMS, CONTAINER)
            };
            e.vcall(me_addr, 0x14, &args![0x14u32, 0u32]);
            e.vcall(me_addr + cleared, 0, &args![0u32]);
            e.set(this, ContainerMenu::plbCurrListbox, me_addr + current);
        }
        0x14 => {
            if tile == 0 {
                return;
            }
            e.set_global(ITEM_ENTERED, 1u8);
            let on_items = e.get(this, ContainerMenu::plbCurrListbox) == me_addr + ITEMS;
            let switched = !on_items && {
                let parent = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, tile));
                parent == tile_at(e, me_addr, 0x38)
            };
            if switched {
                e.vcall(me_addr, 0x10, &args![0x15u32, 0u32]);
            } else if e.get(this, ContainerMenu::plbCurrListbox) != me_addr + CONTAINER {
                let parent = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, tile));
                if parent == tile_at(e, me_addr, 0x48) {
                    e.vcall(me_addr, 0x10, &args![0x16u32, 0u32]);
                }
            }
            let current = e.get(this, ContainerMenu::plbCurrListbox);
            let item = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007a_1910,
                crate::interface::map_menu::fn_007a1910(e, crate::word_as(current))
            );
            e.set_global(CURRENT_ITEM, item);
            if current_item(e) == 0 {
                return;
            }
            let stats = tile_at(e, me_addr, 0x5c);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_7e30,
                crate::interface::interface_cpp_p2::interface_populate_item_stats_display(
                    e,
                    crate::word_as(current_item(e)),
                    crate::word_as(stats)
                )
            );
            set_trait_from_int(e, stats, TRAIT_VISIBLE, 1);
            let icon = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_e200,
                crate::forms::component_queries::item_change_get_icon_one(
                    e,
                    crate::word_as(current_item(e)),
                    crate::word_as(0u32)
                )
            ))
            .u32();
            let icon_tile = tile_at(e, me_addr, 0x58);
            set_string(e, icon_tile, TRAIT_IMAGE, icon);
            set_trait_from_int(e, icon_tile, TRAIT_VISIBLE, 1);
            let side = i32::from(e.get(this, ContainerMenu::plbCurrListbox) != me_addr + ITEMS) + 1;
            let marker = tile_at(e, me_addr, 0x4c);
            set_trait_from_int(e, marker, 0x1004, side);
            let marker = tile_at(e, me_addr, 0x4c);
            set_trait_from_int(e, marker, TRAIT_VISIBLE, 1);
        }
        _ => {}
    }
}

// Typed from 0075d160
pub fn container_menu_init_func(e: &mut Engine, tile: u32, item: u32) {
    if engine_core::typed_call!(crate::forms::FAMILY, 0x004b_ddd0, crate::forms::record_streams::item_change_get_worn(e, crate::word_as(item), crate::word_as(0u32)); registers item, 0u32).bool() {
        let slot = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0073_ac90,
            crate::interface::interface_ranges::fn_0073ac90(
                e,
                crate::word_as(tile.wrapping_add(4))
            )
        );
        let marker = e.mem.u32(slot);
        set_trait_from_int(e, marker, TRAIT_VISIBLE, 1);
    }
    let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item))
        .into_ret()
        .i32();

    let named = e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0
        && e.site(0x0075_d1a5, &[tile, item, count as u32]).is_some();
    if !named && count > 1 {
        e.with_stack(0x80, |e, text| {
            let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item));
            let name = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_e2d0,
                crate::forms::operations::item_change_get_full_name(e, crate::word_as(item))
            );
            e.call(
                PRINT_BOUNDED,
                &args![text, 0x80u32, COUNT_FORMAT, name, count],
            );
            set_string(e, tile, TRAIT_STRING, text.addr());
        });
    }
    let name = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_e2d0,
        crate::forms::operations::item_change_get_full_name(e, crate::word_as(item))
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_7e10,
        crate::interface::interface_cpp_p2::fn_00707e10(
            e,
            crate::word_as(tile),
            crate::word_as(name)
        )
    );
    let text = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11f0,
        crate::dispatch::tile::get_string(e, crate::word_as(tile), crate::word_as(TRAIT_STRING))
    )
    .addr();
    let slot = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x007b_5370,
        crate::dispatch::unplaced_a_011::list_tail_item_ptr(e, Ptr::new(tile.wrapping_add(4)))
    );
    let second = e.mem.u32(slot);
    set_string(e, second, TRAIT_STRING, text);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(TRAIT_0XFB0), 0.0f32, crate::word_as(true)); words tile, TRAIT_0XFB0, 0.0f32, true);
}

// Typed from 0075d250
pub fn container_menu_do_gamepad(
    e: &mut Engine,
    this: Ptr<ContainerMenu>,
    button: i32,
    _unused_2: u32,
) -> bool {
    let base = this.addr();
    if !(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_2450,
        crate::interface::interface_cpp::interface_is_top_menu_id(
            e,
            crate::word_as(CONTAINER_MENU_CLASS)
        )
    ) != 0)
    {
        return false;
    }
    match button {
        3 | 4 => {
            if e.get(this, ContainerMenu::eContainerMode) == 4 {
                return false;
            }
            if e.get(this, ContainerMenu::plbCurrListbox) == base.wrapping_add(ITEMS) {
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0073_12e0,
                    crate::interface::map_menu::list_box_bgs_note_save_list_state(
                        e,
                        crate::word_as(base.wrapping_add(ITEMS))
                    )
                );
                let id = if button != 4 { 2u32 } else { 0 };
                e.vcall(base, 0xc, &args![id, 0u32]);
                engine_core::typed_call!(crate::interface::FAMILY, 0x0073_1360, crate::interface::barter_menu::list_box_item_change_restore_list_state(e, crate::word_as(base.wrapping_add(ITEMS)), 0u8); words base.wrapping_add(ITEMS), 0u32);
            } else {
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0073_12e0,
                    crate::interface::map_menu::list_box_bgs_note_save_list_state(
                        e,
                        crate::word_as(base.wrapping_add(CONTAINER))
                    )
                );
                let id = if button != 4 { 7u32 } else { 5 };
                e.vcall(base, 0xc, &args![id, 0u32]);
                engine_core::typed_call!(crate::interface::FAMILY, 0x0073_1360, crate::interface::barter_menu::list_box_item_change_restore_list_state(e, crate::word_as(base.wrapping_add(CONTAINER)), 0u8); words base.wrapping_add(CONTAINER), 0u32);
            }
            true
        }
        0xd | 0xe => {
            let (from, to, id) = if button == 0xd {
                (ITEMS, CONTAINER, 0x15u32)
            } else {
                (CONTAINER, ITEMS, 0x16)
            };
            if e.vcall(base.wrapping_add(from), LIST_BOX_SLOT_4, &args![])
                .u32()
                == 0
                && engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0072_6c40,
                    crate::interface::small_units::fn_00726c40(
                        e,
                        crate::word_as(base.wrapping_add(from))
                    )
                ) != 0
            {
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0073_12e0,
                    crate::interface::map_menu::list_box_bgs_note_save_list_state(
                        e,
                        crate::word_as(base.wrapping_add(to))
                    )
                );
                e.vcall(base, 0x10, &args![id, 0u32]);
                engine_core::typed_call!(crate::interface::FAMILY, 0x0073_1360, crate::interface::barter_menu::list_box_item_change_restore_list_state(e, crate::word_as(base.wrapping_add(from)), 1u8); words base.wrapping_add(from), 1u32);
                true
            } else {
                false
            }
        }
        _ => false,
    }
}

// Typed from 0075d6b0
pub fn container_menu_switch_container(
    e: &mut Engine,
    this: Ptr<ContainerMenu>,
    tile: u32,
    item: u32,
    count: i32,
) {
    if item == 0 || tile == 0 {
        return;
    }
    let on_items = e.get(this, ContainerMenu::plbCurrListbox) == this.addr() + ITEMS;
    let from = if on_items {
        e.get(this, ContainerMenu::pContainerRef)
    } else {
        player_actor(e)
    };
    let on_items = e.get(this, ContainerMenu::plbCurrListbox) == this.addr() + ITEMS;
    let to = if on_items {
        player_actor(e)
    } else {
        e.get(this, ContainerMenu::pContainerRef)
    };
    let special = e
        .call(0x0075_d510, &engine_core::args![this, item, to, from])
        .bool();
    let extra = if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item)) != 0 {
        let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        e.mem.u32(slot)
    } else {
        0
    };
    if special {
        let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
        let weapon = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
        let ammo = e.call(WEAPON_AMMO_FOR, &args![weapon, 0u32]).u32();
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009b_d5c0,
            crate::ai::projectile::fn_009bd5c0(
                e,
                crate::word_as(ammo),
                crate::word_as(to),
                crate::word_as(from),
                crate::word_as(object)
            )
        );
        let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), object);
            crate::forms::unplaced_a_005::prepend(e, this.addr() + ACTIVE_MINE_LIST, slot);
        });
        let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
        e.vcall(
            to,
            0x17c,
            &args![object, extra, count, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32],
        );
        return;
    }
    if extra != 0
        && engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_de00,
            crate::extra_data::links::item_dropper(e, crate::word_as(extra))
        ) != 0
    {
        let dropper = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_de00,
            crate::extra_data::links::item_dropper(e, crate::word_as(extra))
        );
        if !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, dropper)) {
            let dropper = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_de00,
                crate::extra_data::links::item_dropper(e, crate::word_as(extra))
            );
            if !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, dropper)) {
                let dropper = engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_de00,
                    crate::extra_data::links::item_dropper(e, crate::word_as(extra))
                );
                let player = player_actor(e);
                e.vcall(player, 0x3d0, &args![dropper, 1u32, 0u32]);
                return;
            }
        }
    }
    if e.get(this, ContainerMenu::eContainerMode) == 4 {
        move_rock_it_ammo(e, item, from, to, count);
        return;
    }
    let pickpocket = u32::from(e.get(this, ContainerMenu::eContainerMode) == 2);
    let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
    e.vcall(
        to,
        0x17c,
        &args![object, extra, count, pickpocket, 0u32, from, 0u32, 0u32, 1u32, 0u32],
    );
}

// Typed from 0075da60
pub fn container_menu_take_all_fn(e: &mut Engine, tile: u32, item: u32) {
    if item == 0 || me(e) == 0 || tile == 0 || e.mem.u8(me(e).wrapping_add(0x89)) != 0 {
        return;
    }
    let extra = first_extra_list(e, item);
    if extra != 0
        && engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_de00,
            crate::extra_data::links::item_dropper(e, crate::word_as(extra))
        ) != 0
    {
        let dropper = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_de00,
            crate::extra_data::links::item_dropper(e, crate::word_as(extra))
        );
        if !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, dropper)) {
            let dropper = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_de00,
                crate::extra_data::links::item_dropper(e, crate::word_as(extra))
            );
            if !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, dropper)) {
                let dropper = engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_de00,
                    crate::extra_data::links::item_dropper(e, crate::word_as(extra))
                );
                let player = player_actor(e);
                e.vcall(player, 0x3d0, &args![dropper, 1u32, 0u32]);
                return;
            }
        }
    }
    let shown = item_tile(e, tile);
    let alpha = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(shown), crate::word_as(TRAIT_0XFA9)); registers shown, TRAIT_0XFA9).f64();

    if alpha == e.global::<f64>(DISABLED_VALUE) {
        return;
    }
    let menu = menu(e);
    if e.get(menu, ContainerMenu::eContainerMode) == 2 {
        let reference = e.get(menu, ContainerMenu::pContainerRef);
        let actor = if is_actor(e, reference) {
            e.get(menu, ContainerMenu::pContainerRef)
        } else {
            0
        };
        let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item))
            .into_ret()
            .i32();
        let value = e
            .call(0x0075_e240, &engine_core::args![menu, item, count, 1u8])
            .i32();
        let total = e.get(menu, ContainerMenu::iValueStolen).wrapping_add(value);
        e.set(menu, ContainerMenu::iValueStolen, total);
        let passed = e
            .call(0x0075_e0b0, &engine_core::args![menu, actor, value])
            .bool();
        e.set(menu, ContainerMenu::bPickpocketFail, u8::from(!passed));
    }
    let extra = first_extra_list(e, item);
    let stolen = u32::from(e.get(menu, ContainerMenu::eContainerMode) == 2);
    let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item));
    let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
    let player = player_actor(e);
    let container = e.get(menu, ContainerMenu::pContainerRef);
    e.vcall(
        container,
        0x17c,
        &args![object, extra, count, stolen, 0u32, player, 0u32, 0u32, 1u32, 0u32],
    );
}

// Typed from 0075dc80
pub fn container_menu_item_select_callback(e: &mut Engine, count: i32) {
    let current = e.get(menu(e), ContainerMenu::plbCurrListbox);
    let tile = e
        .call(LIST_GET_TILE_FOR, &args![current, CURRENT_ITEM])
        .u32();
    let reference = e.get(menu(e), ContainerMenu::pContainerRef);
    let actor = if reference != 0 && is_actor(e, reference) {
        e.get(menu(e), ContainerMenu::pContainerRef)
    } else {
        0
    };
    let mut refused = false;
    let target = if e.get(menu(e), ContainerMenu::plbCurrListbox) == me(e).wrapping_add(ITEMS) {
        player_actor(e)
    } else {
        e.get(menu(e), ContainerMenu::pContainerRef)
    };
    if count == 0 || current_item(e) == 0 || tile == 0 {
        refused = true;
    }
    let slot = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x007b_5370,
        crate::dispatch::unplaced_a_011::list_tail_item_ptr(e, Ptr::new(tile.wrapping_add(4)))
    );
    let value = f64::from(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(
            e,
            crate::word_as(e.mem.u32(slot)),
            crate::word_as(TRAIT_0XFA9)
        )
    ));
    if value == e.global::<f64>(DISABLED_VALUE) {
        refused = true;
    }
    if e.get(menu(e), ContainerMenu::eContainerMode) == 3
        && e.get(menu(e), ContainerMenu::plbCurrListbox) == me(e).wrapping_add(ITEMS)
        && actor != 0
        && companion_is_full(e, actor, count)
    {
        e.with_stack(0x104, |e, text| {
            let setting = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, 0x011d_2628u32)
            );
            let name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
            );
            e.call(
                PRINT_BOUNDED,
                &args![text, 0x104u32, ITEM_NAME_FORMAT, name, setting],
            );
            let time = x87_quiet_bits(e.global::<u32>(MESSAGE_TIME));
            e.call(SHOW_MESSAGE, &args![text, 2u32, 0u32, 0u32, time, 0u32]);
        });
        refused = true;
        play_bark(e, COMPANION_FULL_TOPIC);
    }
    if me(e) != 0 && e.get(menu(e), ContainerMenu::eContainerMode) == 2 {
        let player = player_actor(e);
        let counts = if target == player && actor != 0 {
            true
        } else if target == player {
            false
        } else {
            let owner = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_d740,
                crate::forms::component_queries::item_change_get_item_ownership(
                    e,
                    crate::word_as(current_item(e))
                )
            ))
            .u32();
            let player = player_actor(e);
            owner != typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, player))
        };
        if counts {
            let taking =
                e.get(menu(e), ContainerMenu::plbCurrListbox) == me(e).wrapping_add(CONTAINER);
            let stolen = e
                .call(
                    GET_STOLEN_VALUE,
                    &args![me(e), current_item(e), count, taking],
                )
                .i32();
            let sign = if taking { 1i32 } else { -1 };
            let mut value = stolen.wrapping_mul(sign);
            let total = e
                .get(menu(e), ContainerMenu::iValueStolen)
                .wrapping_add(value);
            e.set(menu(e), ContainerMenu::iValueStolen, total);
            if !taking {
                value = 1;
            }
            if actor != 0
                && !engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0075_e0b0,
                    crate::interface::control::container_menu_pickpocket_check(
                        e,
                        crate::word_as(me(e)),
                        crate::word_as(actor),
                        crate::word_as(value)
                    )
                )
            {
                refused = true;
                typed_call!(
                    crate::interface::FAMILY,
                    0x0075_b750,
                    crate::interface::inventory_dialog::container_menu_close(e)
                );
            }
        }
    }
    if refused {
        return;
    }
    let object = typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, current_item(e))
    );
    let player = player_actor(e);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
    let weapon = e.vcall(process, 0x14c, &args![]).u32();
    let player = player_actor(e);
    engine_core::typed_call!(crate::ai::FAMILY, 0x008a_ded0, crate::ai::actor_melee::play_pickup_sound(e, crate::word_as(player), crate::word_as(object), 1u8, 0u8); words player, object, 1u32, 0u32);
    typed_call!(
        crate::interface::FAMILY,
        0x0075_d6b0,
        crate::interface::inventory_dialog::container_menu_switch_container(
            e,
            menu(e),
            tile,
            current_item(e),
            count
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0075_c280,
        crate::interface::inventory_dialog::container_menu_update_lists(e, menu(e), object)
    );
    if weapon != 0 {
        let weapon_object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, weapon));
        let player = player_actor(e);
        let changes = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_f220,
            crate::forms::component_queries::inventory_changes_get_inventory_changes(
                e,
                crate::word_as(player)
            )
        ))
        .u32();
        if engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004c_8f30,
            crate::dispatch::refs::item_count(
                e,
                crate::word_as(changes),
                crate::word_as(weapon_object)
            )
        ) == 0
        {
            let player = player_actor(e);
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
            e.vcall(process, 0x168, &args![0u32]);
        }
    }
}

// Typed from 0075e380
pub fn container_menu_set_filter_mode_title(e: &mut Engine, this: Ptr<ContainerMenu>, tile: u32) {
    let mode = if tile == tile_at(e, this.addr(), 0x2c) {
        e.get(this, ContainerMenu::eItemsFilterMode)
    } else {
        e.get(this, ContainerMenu::eContainerFilterMode)
    };
    let language = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, 0x011c_3cb4u32)
    );
    let keep_case = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_8b20,
        crate::dispatch::forward::forward_strcmp(e, crate::word_as(language), 0x0101_8348u32)
    ))
    .u32()
        != 0;
    if e.get(this, ContainerMenu::pContainerRef) == 0 || tile == 0 {
        return;
    }
    e.with_stack(0x104, |e, text| {
        let setting = match mode {
            0 => {
                if tile == tile_at(e, this.addr(), 0x2c) {
                    Some(0x011d_4378u32)
                } else {
                    let reference = e.get(this, ContainerMenu::pContainerRef);
                    let name = engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0055_d520,
                        crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(reference))
                    );
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0075_e8c0,
                        crate::interface::inventory_dialog::container_menu_set_container_title(
                            e, this, name
                        )
                    );
                    None
                }
            }
            1 => Some(0x011d_29b8),
            2 => Some(0x011d_4d50),
            3 => Some(0x011d_40b4),
            4 => Some(0x011d_2acc),
            5 => Some(0x011d_4918),
            _ => None,
        };
        if let Some(setting) = setting {
            let source = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(setting))
            );
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(text),
                    0x104u32,
                    crate::word_as(source)
                )
            );
            if !keep_case {
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0073_0490,
                    crate::interface::barter_menu::fn_00730490(e, crate::word_as(text), 0x104u32)
                );
            }
            if mode == 0 {
                set_string(e, tile, TRAIT_STRING, text.addr());
            }
        }
        if mode != 0 {
            set_string(e, tile, TRAIT_STRING, text.addr());
        }
    });
}

// Typed from 0075e8c0
pub fn container_menu_set_container_title(e: &mut Engine, this: Ptr<ContainerMenu>, text: u32) {
    if text == 0 || e.mem.i8(text) == 0 {
        return;
    }
    let title = tile_at(e, this.addr(), 0x40);
    let font_value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(title), crate::word_as(0xfb9u32)); registers title, 0xfb9u32).f64();
    let font = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, font_value)
    ))
    .i32();
    let dimensions = e.with_stack(0xc, |e, size| {
        let largest = x87_quiet_bits(e.global::<u32>(LARGEST_FLOAT));
        let fonts = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005b_d5b0,
            crate::scripts::fields::tesscriptfunctions_read_debug_line_array(e)
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_b020,
            crate::dispatch::text_layout::manager_calculate_string_dimensions(
                e,
                crate::word_as(fonts),
                crate::word_as(size),
                crate::word_as(text),
                crate::word_as(font),
                crate::word_as(largest),
                crate::word_as(0u32)
            )
        );
        e.mem.u32(size.addr())
    });
    let parent = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, title));
    let width = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(parent), crate::word_as(0xfb1u32)); registers parent, 0xfb1u32).f64();
    let mut room = x87_store32(x87_sub(width, e.global::<f64>(TITLE_MARGIN)));
    let icon = tile_at(e, this.addr(), 0x3c);
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(icon), crate::word_as(TRAIT_VISIBLE))
    ) {
        room = x87_store32(x87_sub(x87_m32(room), e.global::<f64>(TITLE_ICON_MARGIN)));
    }
    let needed = x87_m32(dimensions);
    let room_value = x87_m32(room);

    if room_value.partial_cmp(&needed) != Some(std::cmp::Ordering::Less) {
        set_string(e, title, TRAIT_STRING, text);
        return;
    }
    let buffer = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x104u32)
    )
    .addr();
    let fonts = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_d5b0,
        crate::scripts::fields::tesscriptfunctions_read_debug_line_array(e)
    );
    let small = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_d5c0,
        crate::scripts::components::tesscriptfunctions_get_stride(
            e,
            crate::word_as(fonts),
            crate::word_as(font.wrapping_sub(1))
        )
    );
    let glyphs = e.mem.u32(small.wrapping_add(0x38)).wrapping_add(0x128);
    let mut used = 0u32;
    let mut index = 0i32;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(e, crate::word_as(buffer), crate::word_as(0i32), 0x104u32)
    );
    let dots = x87_add(
        x87_add(
            x87_m32(e.mem.u32(glyphs.wrapping_add(0xa3c))),
            x87_m32(e.mem.u32(glyphs.wrapping_add(0xa34))),
        ),
        x87_m32(e.mem.u32(glyphs.wrapping_add(0xa40))),
    );
    let dots = x87_mul(dots, e.global::<f64>(TITLE_FONT_SCALE));
    used = x87_store32(x87_add(dots, x87_m32(used)));
    loop {
        let room_value = x87_m32(room);
        let width = x87_m32(used);
        if room_value < width || room_value.is_nan() || width.is_nan() {
            break;
        }
        if index >= 0x104 {
            break;
        }
        let byte = e.mem.u8(text.wrapping_add(index as u32));
        e.mem.set_u8(buffer.wrapping_add(index as u32), byte);
        let glyph = i32::from(byte as i8).wrapping_mul(0x38) as u32;
        let base = glyphs.wrapping_add(glyph);
        let sum = x87_add(
            x87_add(
                x87_m32(e.mem.u32(base.wrapping_add(0x2c))),
                x87_m32(e.mem.u32(base.wrapping_add(0x24))),
            ),
            x87_m32(e.mem.u32(base.wrapping_add(0x30))),
        );
        used = x87_store32(x87_add(sum, x87_m32(used)));
        index += 1;
    }
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d50,
        crate::crt::game_wrappers::strcat_s(
            e,
            crate::word_as(buffer),
            0x104u32,
            crate::word_as(ELLIPSIS)
        )
    );
    let title = tile_at(e, this.addr(), 0x40);
    set_string(e, title, TRAIT_STRING, buffer);
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(buffer))
    );
}

// Typed from 0075ec60
pub fn container_menu_play_reactivity_bark(e: &mut Engine, this: Ptr<ContainerMenu>, topic: u32) {
    use crate::interface::dialogue_item::DialogueItem;
    let base = this.addr();
    let player = player_actor(e);
    let actor = container_actor(e);
    let info = if topic != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_a720,
            crate::forms::operations::matching_info(
                e,
                crate::word_as(topic),
                crate::word_as(actor),
                crate::word_as(player)
            )
        )
    } else {
        0
    };
    if info == 0 {
        return;
    }
    let quest = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0067_33e0,
        crate::multibound::getters::word_at_48(e, crate::word_as(info))
    );
    e.with_stack(DialogueItem::SIZE, |e, dialogue| {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0083_c520,
            crate::interface::dialogue_item::dialogue_item_constructor(
                e,
                crate::word_as(dialogue),
                crate::word_as(quest),
                crate::word_as(topic),
                crate::word_as(info),
                crate::word_as(actor)
            )
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0083_c7b0,
            crate::interface::dialogue_item::dialogue_item_first_response(
                e,
                crate::word_as(dialogue)
            )
        );
        let response = e
            .call(DIALOGUE_ITEM_CURRENT_RESPONSE, &args![dialogue])
            .u32();
        if response != 0 {
            if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, response)) != 0 {
                let voice = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, response));
                let file = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, voice));
                e.with_stack(0xc, |e, handle| {
                    let sound = e
                        .call(
                            ACTOR_VOICE_SOUND,
                            &args![actor, handle, file, 0u32, 0x102u32, 1u32],
                        )
                        .u32();
                    engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_8900,
                        crate::extra_data::access::sound_handle_copy(
                            e,
                            crate::word_as(base.wrapping_add(REACTIVITY_BARK)),
                            crate::word_as(sound)
                        )
                    );
                    engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x0048_3710,
                        crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
                    );
                });
            } else {
                let first = engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x0044_1110,
                    crate::pathing::location::world_space(e, crate::word_as(response))
                );
                let second = engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0096_11e0,
                    crate::ai::actor_frame::word_at_18(e, crate::word_as(response))
                );
                let field = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, response));
                let third = engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0040_48e0,
                    crate::magic::methods::effectitem_query_offset(e, crate::word_as(field))
                );
                let fourth = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, response));
                let fifth = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, response));
                let holder = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0046_0140,
                    crate::dispatch::refs::at_10(e, crate::word_as(response))
                )
                .addr();
                let sixth = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
                e.vcall(
                    actor,
                    0x284,
                    &args![
                        sixth,
                        base.wrapping_add(REACTIVITY_BARK),
                        fifth,
                        fourth,
                        third,
                        second,
                        first,
                        player,
                        1u32,
                        1u32,
                        0u32,
                        0u32,
                        1u32
                    ],
                );
            }

            let words = e.with_stack(0x14, |e, arguments| {
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8900,
                    crate::extra_data::access::sound_handle_copy(
                        e,
                        crate::word_as(arguments.addr().wrapping_add(8)),
                        crate::word_as(base.wrapping_add(REACTIVITY_BARK))
                    )
                );
                let text = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, response));
                engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0040_47f0,
                    crate::magic::methods::effectitem_query_in_order(
                        e,
                        crate::word_as(arguments),
                        crate::word_as(text)
                    )
                );
                let mut words = [0u32; 5];
                for (i, word) in (0u32..).zip(words.iter_mut()) {
                    *word = e.mem.u32(arguments.addr().wrapping_add(4 * i));
                }
                words
            });
            typed_call!(
                crate::interface::FAMILY,
                0x0075_eea0,
                crate::interface::inventory_dialog::container_menu_display_container_menu_subtitle(
                    e, this, words[0], words[1], words[2], words[3], words[4]
                )
            );
        }
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0083_c670,
            crate::interface::dialogue_item::dialogue_item_destructor(e, crate::word_as(dialogue))
        );
    });
}

// Typed from 0075eea0
pub fn container_menu_display_container_menu_subtitle(
    e: &mut Engine,
    this: Ptr<ContainerMenu>,
    text_0: u32,
    text_1: u32,
    sound_0: u32,
    sound_1: u32,
    sound_2: u32,
) {
    e.with_stack(0x14, |e, arguments| {
        let text = arguments.addr();
        let sound = text.wrapping_add(8);
        for (i, word) in (0u32..).zip([text_0, text_1, sound_0, sound_1, sound_2]) {
            e.mem.set_u32(text.wrapping_add(4 * i), word);
        }
        let actor = container_actor(e);
        if engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_48e0,
            crate::magic::methods::effectitem_query_offset(e, crate::word_as(text))
        ) != 0
        {
            let subtitles = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_8d60,
                crate::game_update::readers::setting_byte(e, crate::word_as(SUBTITLES_SETTING))
            );
            let shown = e.mem.u8(subtitles) != 0
                || (actor != 0
                    && engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x008c_1bc0,
                        crate::ai::actor_p7::always_show_subtitles(e, crate::word_as(actor))
                    ));
            if shown {
                let menu_tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, me(e)));
                let tile = e
                    .call(TILE_FIND_CHILD, &args![menu_tile, SUBTITLE_TILE])
                    .u32();
                if tile != 0 {
                    let string = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text));
                    set_string(e, tile, TRAIT_STRING, string);
                }
                let duration = engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8b30, crate::bs_audio::handle::get_duration(e,crate::word_as(sound)); registers sound).i32();
                let mut time = x87_store32(f64::from(duration));

                if x87_m32(time) == e.global::<f64>(ZERO_DOUBLE) {
                    let string = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text));
                    let length = engine_core::typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_6130,
                        crate::crt::string::strlen(e, crate::word_as(string))
                    );
                    let speed = engine_core::typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3e20,
                        crate::game_update::readers::setting_float(
                            e,
                            crate::word_as(SETTING_SUBTITLE_SPEED)
                        )
                    );
                    let speed = x87_load32(e.mem.u32(speed));
                    let product = x87_mul(speed, f64::from(length));
                    time = x87_store32(x87_mul(product, e.global::<f64>(THOUSAND)));
                }
                let now = engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_7fe0,
                    crate::game_update::readers::ticks(e)
                );
                let clear = x87_add(f64::from(now), x87_m32(time));
                let clear = super::bits(super::low_dword_signed(engine_core::x87::fistp_chop64(
                    clear,
                )));
                e.set(this, ContainerMenu::m_nTimeToClearSubtitle, clear);
            }
        }
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(text))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(sound))
        );
    });
}

// Typed from 00761900
pub fn dialog_menu_attach_tile_by_id(e: &mut Engine, this: Ptr<DialogMenu>, id: i32, tile: u32) {
    if (0..4).contains(&id) {
        e.mem.set_u32(this.addr() + 0x30 + 4 * id as u32, tile);
    }
}

// Typed from 00761a20
pub fn dialog_menu_create(e: &mut Engine, speaker: u32, passed: u32, target: u32) -> u32 {
    let interface = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    let existing = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(DIALOG_MENU_CLASS))
    );
    if existing != 0 {
        return existing;
    }
    if speaker == 0 {
        e.call(DEBUG_MESSAGE, &args![NULL_SPEAKER_TEXT]);
        return 0;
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
    e.set_global(OPEN_MENU, menu);
    let fail = |e: &mut Engine| {
        let menu = open_menu(e);
        if menu != 0 && menu_tile(e, menu) != 0 {
            let menu = open_menu(e);
            if menu != 0 {
                e.vcall(menu, 0, &args![1u32]);
            }
        }
        0
    };
    if menu == 0 {
        return fail(e);
    }
    let class = e.vcall(menu, 0x34, &args![]).u32();
    if class
        != engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0076_20e0,
            crate::interface::fields::dialogmenu_return_constant(e)
        )
    {
        return fail(e);
    }
    let menu = open_menu(e);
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
    let menu = open_menu(e);
    if !typed_call!(
        crate::interface::FAMILY,
        0x0076_20f0,
        crate::interface::inventory_dialog::dialog_tiles_ready(e, Ptr::new(menu))
    ) {
        e.call(DEBUG_MESSAGE, &args![CREATION_FAILED_TEXT]);
        return 0;
    }
    let first: f64 = e.global(VALUE_6006_DOUBLE);
    let second: f64 = e.global(VALUE_102_DOUBLE);
    let matches = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfa7u32)); registers tile, 0xfa7u32).f64() == first
        || engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfa7u32)); registers tile, 0xfa7u32).f64() == second;
    if matches {
        let depth = f64::from(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1530,
            crate::dispatch::tile_graph::get_maximum_depth(e)
        ));
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(0xfadu32), crate::word_as(x87_store32(depth)), 1u8); words tile, 0xfadu32, x87_store32(depth), 1u32);
    }
    let menu = open_menu(e);
    e.mem.set_u32(menu + 0x80, speaker);
    let get_hit = e.call(IMAGE_SPACE_GET_GET_HIT, &args![]).u32();
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0052_9c90, crate::cell_refs::scene_effects::form_stop(e, crate::word_as(get_hit)); registers get_hit);
    for slot in [0x1acu32, 0x1b0] {
        if e.vcall(speaker, slot, &args![0u32]).u32() != 0 {
            let object = e.vcall(speaker, slot, &args![0u32]).u32();
            engine_core::typed_call!(crate::interface::FAMILY, 0x0076_2130, crate::interface::fields::dialogmenu_write_u8_at_e2(e, crate::word_as(Ptr::<()>::new(object)), crate::word_as(1u8)); words Ptr::<()>::new(object), 1u8);
        }
    }
    let package = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x0093_44a0,
        crate::ai_queries::queries::current_package(e, crate::word_as(speaker))
    );
    if e.vcall(speaker, 0x100, &args![]).bool() {
        let extra_list = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(speaker)
            )
        );
        let extra = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_cb10,
            crate::extra_data::packages::package(e, crate::word_as(extra_list))
        );
        if extra != 0
            && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x0041_ca90,
                crate::ai_queries::queries::package_type(e, crate::word_as(extra))
            ))
            .u32()
                == 0xf
        {
            let value = engine_core::typed_call!(crate::forms::FAMILY, 0x0067_2850, crate::forms::package::dialogue_fov(e, crate::word_as(extra)); registers extra).f64();
            e.set_global(ZOOM_PERCENT, x87_store32(value));
        }
    }
    let aimed_at_player = package != 0
        && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(package))
        ))
        .u32()
            == 0x1c
        && e.vcall(speaker, 0x2c8, &args![]).u32() == player(e);
    if !aimed_at_player {
        if e.vcall(speaker, 0x100, &args![]).bool() && !e.vcall(speaker, 0x274, &args![1u32]).bool()
        {
            engine_core::typed_call!(crate::ai::FAMILY, 0x0088_1680, crate::ai::actor_core_packages::end_interrupt_package(e, crate::word_as(speaker), false); words speaker, 0u32);
        }
        if e.vcall(speaker, 0x274, &args![1u32]).bool() {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008b_3ab0,
                crate::ai::actor_pathing::stop_moving(e, crate::word_as(speaker))
            );
        }
        let player = player(e);
        e.vcall(
            speaker,
            0x280,
            &args![player, 0u32, 0u32, 1u32, 0u32, 1u32, 0u32, 0u32, 0u32],
        );
    }
    let topics_for = if target != 0 { target } else { speaker };
    let menu = open_menu(e);
    let topics = e.mem.u32(menu + 0x70);
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0083_e620,
        crate::interface::menutopic::menu_topic_manager_initialize(
            e,
            crate::word_as(topics),
            crate::word_as(topics_for),
            crate::word_as(passed)
        )
    ) {
        let menu = open_menu(e);
        let greeting = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0083_e4f0,
            crate::interface::menutopic::menu_topic_manager_get_greeting(
                e,
                crate::word_as(e.mem.u32(menu + 0x70))
            )
        );
        let menu = open_menu(e);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0076_2860,
            crate::interface::methods::dialog_menu_set_goodbye_state(
                e,
                crate::word_as(Ptr::<()>::new(menu)),
                crate::word_as(greeting)
            )
        );
    }
    let menu = open_menu(e);
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0083_e4f0,
        crate::interface::menutopic::menu_topic_manager_get_greeting(
            e,
            crate::word_as(e.mem.u32(menu + 0x70))
        )
    ) != 0
    {
        let menu = open_menu(e);
        let greeting = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0083_e4f0,
            crate::interface::menutopic::menu_topic_manager_get_greeting(
                e,
                crate::word_as(e.mem.u32(menu + 0x70))
            )
        );
        let info = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(greeting))
        );
        e.set_global(LAST_INFO, info);
    }
    e.vcall(player(e), 0x278, &args![1u32]);
    if e.vcall(speaker, 0x100, &args![]).bool() {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker));
        e.vcall(process, 0x288, &args![speaker, 2u32]);
        e.vcall(speaker, 0x278, &args![1u32]);
    }
    let third_person = engine_core::typed_call!(crate::game_update::FAMILY, 0x004e_af60, crate::game_update::readers::third_person(e, crate::word_as(player(e))); registers player(e)).u8();
    let menu = open_menu(e);
    e.mem.set_u8(menu + 0x130, third_person);
    let menu = open_menu(e);
    if e.mem.u32(menu + 0x2c) != 2 {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0095_1a10,
            crate::ai::player_character_p2::fn_00951a10(
                e,
                crate::word_as(player(e)),
                crate::word_as(1u32)
            )
        );
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0095_3060,
            crate::ai::player_character_p2::player_character_focus_on_actor(
                e,
                crate::word_as(player(e)),
                crate::word_as(speaker),
                crate::word_as(0.0f32.to_bits()),
                crate::word_as(1u32)
            )
        );
    }
    let menu = open_menu(e);
    if e.mem.u32(menu + 0x12c) == 0 {
        let distance = e.with_stack(0xc, |e, local| {
            let player_position = e.vcall(player(e), 0x1f4, &args![]).u32();
            let speaker_position = e.vcall(speaker, 0x1f4, &args![]).u32();
            let offset = e
                .call(
                    POSITION,
                    &args![speaker_position, local, player_position],
                )
                .u32();
            x87_store32(engine_core::typed_call!(crate::pathing::FAMILY, 0x0045_7990, crate::pathing::point::length(e, crate::word_as(offset)); registers offset).f64())
        });
        let setting = setting_float_bits(e, DIALOG_START_DISTANCE);
        let instance = e
            .call(
                DOF_TRIGGER,
                &args![
                    x87_quiet_bits(distance),
                    x87_quiet_bits(setting),
                    2u32,
                    0.0f32.to_bits(),
                    0.0f32.to_bits(),
                    0.0f32.to_bits()
                ],
            )
            .u32();
        let menu = open_menu(e);
        e.mem.set_u32(menu + 0x12c, instance);
        let menu = open_menu(e);
        let instance = e.mem.u32(menu + 0x12c);
        engine_core::typed_call!(crate::scripts::FAMILY, 0x005b_bd60, crate::scripts::methods::tesscriptfunctions_clear_offset(e, crate::word_as(instance), 1u8); words instance, 1u32);
    }
    engine_core::typed_call!(crate::ai::FAMILY, 0x008b_b650, crate::ai::actor_p6::set_iron_sights(e, crate::word_as(player(e)), 0u8, 0u8, 0u8); words player(e), 0u32, 0u32, 0u32);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_55a0,
        crate::ai::playercharacter_p3::player_character_stop_iron_sights_image_space(
            e,
            crate::word_as(player(e))
        )
    );
    let menu = open_menu(e);
    let container = e.mem.u32(menu + 0x3c);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_a0d0,
        crate::interface::methods::list_box_unsigned_int_initialize(
            e,
            crate::word_as(menu + 0x40),
            crate::word_as(container),
            crate::word_as(TOPIC_TEMPLATE_TEXT)
        )
    );
    for (name, trait_id, value) in [
        (SCROLLBAR_TEXT, 0xfa2u32, 0x28u32),
        (HIGHLIGHT_BOX_TEXT, 0xfa1, 0x28),
        (HIGHLIGHT_BOX_TEXT, 0xfb1, 0x3c0),
    ] {
        let menu = open_menu(e);
        let container = e.mem.u32(menu + 0x3c);
        let child = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_3da0,
            crate::dispatch::tile::child_by_name(
                e,
                crate::word_as(container),
                crate::word_as(name)
            )
        )
        .addr();
        dialog_set_int(e, child, trait_id, value);
    }
    let id = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(DIALOG_VISIBLE_TEXT))
        )
        .to_ne_bytes(),
    );
    e.set_global(DIALOG_VISIBLE_TRAIT, id);
    let id = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(SHOWING_TEXT_TEXT))
        )
        .to_ne_bytes(),
    );
    e.set_global(SHOWING_TEXT_TRAIT, id);
    let id = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(CURRENT_VALUE_TEXT))
        )
        .to_ne_bytes(),
    );
    e.set_global(CURRENT_VALUE_TRAIT, id);
    let text = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(STRING_OWNER))
    );
    let show = e.mem.u8(text) != 0
        || (e.vcall(speaker, 0x100, &args![]).bool()
            && engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008c_1bc0,
                crate::ai::actor_p7::always_show_subtitles(e, crate::word_as(speaker))
            ));
    let subtitles = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(SHOW_SUBTITLES_TEXT))
        )
        .to_ne_bytes(),
    );
    let menu = open_menu(e);
    let root = menu_tile(e, menu);
    dialog_set_int(e, root, subtitles, u32::from(show));
    let name = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_d520,
        crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(speaker))
    );
    let menu = open_menu(e);
    let name_tile = e.mem.u32(menu + 0x34);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(name_tile), crate::word_as(0xfc4u32), crate::word_as(name), 1u8); words name_tile, 0xfc4u32, name, 1u32);
    let mut load = true;
    if (engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_4a40,
        crate::scripts::commands::fn_005d4a40(e)
    ) != 0)
    {
        let interface = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::platform_swap_word(e)
        );
        if !e
            .call(TUTORIAL, &args![interface.wrapping_add(0x4d4), 0x11u32])
            .bool()
        {
            let menu = open_menu(e);
            e.mem.set_u8(menu + 0x139, 1);
            load = false;
        }
    }
    if load {
        let menu = open_menu(e);
        typed_call!(
            crate::interface::FAMILY,
            0x0076_2ff0,
            crate::interface::inventory_dialog::dialog_menu_load_next_screen(e, Ptr::new(menu), 0)
        );
    }
    let menu = open_menu(e);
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
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0076_2150,
        crate::interface::methods::dialogmenu_initialize_globals_flag(e)
    );
    let audio = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    engine_core::typed_call!(
        crate::audio::FAMILY,
        0x00ad_85a0,
        crate::audio::bsaudio::bs_audio_enter_dialogue(e, crate::word_as(audio))
    );
    e.vcall(speaker, 0xd0, &args![1u32]);
    engine_core::typed_call!(crate::interface::FAMILY, 0x0070_9c40, crate::interface::interface_cpp_p3::interface_set_gun_scope_visible(e, 0u8); words 0u32);
    tile
}

// Typed from 007620f0
pub fn dialog_tiles_ready(e: &mut Engine, this: Ptr<DialogMenu>) -> bool {
    (0..4u32).all(|index| e.mem.u32(this.addr() + 0x30 + 4 * index) != 0)
}

// Typed from 00762160
pub fn dialog_menu_close(e: &mut Engine) {
    if open_menu(e) != 0 {
        let speaker = e.mem.u32(open_menu(e) + 0x80);
        let actor = if e.vcall(speaker, 0x100, &args![]).bool() {
            speaker
        } else {
            0
        };
        let info: u32 = e.global(LAST_INFO);
        let state = e.mem.u32(open_menu(e) + 0x2c);
        let ending = state == 2 || e.mem.u32(open_menu(e) + 0x2c) == 3;
        if e.mem.u32(open_menu(e) + 0x2c) == 3 {
            e.call(DEBUG_MESSAGE, &args![INVALID_CHOICE_TEXT]);
        }
        for slot in [0x1acu32, 0x1b0] {
            if e.vcall(speaker, slot, &args![0u32]).u32() != 0 {
                let object = e.vcall(speaker, slot, &args![0u32]).u32();
                engine_core::typed_call!(crate::interface::FAMILY, 0x0076_2130, crate::interface::fields::dialogmenu_write_u8_at_e2(e, crate::word_as(Ptr::<()>::new(object)), crate::word_as(0u8)); words Ptr::<()>::new(object), 0u8);
            }
        }
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0093_4250,
            crate::ai::mobile_object_dialogue::stop_current_dialogue(e, crate::word_as(speaker))
        );
        e.vcall(speaker, 0x278, &args![0u32]);
        let player = player(e);
        e.vcall(player, 0x278, &args![0u32]);
        e.vcall(speaker, 0x288, &args![]);
        e.set_global(IN_DIALOG_FLAG, 0u8);
        if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker)) != 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker));
            e.vcall(process, 0x2ec, &args![0u32]);
            if actor != 0
                && !(engine_core::typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0049_3bb0,
                    crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))
                ) != 0)
            {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                e.vcall(process, 0x24, &args![actor, 1u32]);
            }
        }
        if actor != 0 && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            e.vcall(process, 0x650, &args![1u32]);
        }
        if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker)) != 0
            && actor != 0
            && !e.vcall(actor, 0x22c, &args![0u32]).bool()
            && !e.vcall(actor, 0x2e8, &args![]).bool()
        {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, speaker));
            let value = setting_float_bits(e, DIALOG_CLOSE_DELAY);
            e.vcall(process, 0x4b4, &args![x87_quiet_bits(value)]);
        }
        if actor != 0 {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008b_3ab0,
                crate::ai::actor_pathing::stop_moving(e, crate::word_as(actor))
            );
        }
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0095_3ce0,
            crate::game_update::player_steps::reset_greet(e, crate::word_as(player))
        );
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
        e.vcall(process, 0x650, &args![1u32]);
        if info != 0
            && ending
            && !engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_9200,
                crate::cell_refs::fields::tesobjectrefr_test_bit_3_at_25(e, crate::word_as(info))
            )
        {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0061_f170,
                crate::forms::topic_info::run_result(
                    e,
                    crate::word_as(info),
                    crate::word_as(1u32),
                    crate::word_as(speaker)
                )
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0061_f150,
                crate::forms::lifecycle::tes_topic_info_add_topic_list(e, crate::word_as(info))
            );
            if actor != 0
                && !(engine_core::typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0049_3bb0,
                    crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))
                ) != 0)
                && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0
            {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                if e.vcall(process, 0x24, &args![actor, 1u32]).bool() {
                    let process =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                    e.vcall(process, 0x524, &args![actor]);
                }
            }
        }
        let menu = open_menu(e);
        let root = menu_tile(e, menu);
        dialog_set_int(e, root, 0xfa3, 1);
        let menu = open_menu(e);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_d910,
            crate::dispatch::menu_archive::start_fade_out(e, crate::word_as(menu))
        );
    }
    let audio = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    engine_core::typed_call!(
        crate::audio::FAMILY,
        0x00ad_8650,
        crate::audio::bsaudio::bs_audio_exit_dialogue(e, crate::word_as(audio))
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0076_24c0,
        crate::interface::methods::dialogmenu_initialize_globals_flag_2(e)
    );
}

// Typed from 007624f0
pub fn dialog_menu_do_click(e: &mut Engine, this: Ptr<DialogMenu>, id: i32, tile: u32) {
    let mut challenged = 0u8;
    let state = e.get(this, DialogMenu::eDialogState);
    if state == 0 || e.get(this, DialogMenu::eDialogState) == 4 {
        return;
    }
    if e.get(this, DialogMenu::uiIgnoreInputStartTime) != 0 {
        let elapsed = dialog_now(e).wrapping_sub(e.get(this, DialogMenu::uiIgnoreInputStartTime));
        if elapsed < 500 {
            return;
        }
        e.set(this, DialogMenu::uiIgnoreInputStartTime, 0);
    }
    if id == -1
        && engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_42f0,
            crate::interface::menu_manager_p2::fn_007242f0(
                e,
                crate::word_as(this.addr() + 0x40),
                crate::word_as(tile)
            )
        )
    {
        let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfacu32)); registers tile, 0xfacu32).f64();
        let index = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, value)
        ))
        .u32();
        let topics = e.get(this, DialogMenu::pTopicManager);
        if engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0083_e430,
            crate::interface::menutopic::fn_0083e430(
                e,
                crate::word_as(topics),
                crate::word_as(index)
            )
        ) {
            let mut topic = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0083_e4c0,
                crate::interface::menutopic::menu_topic_manager_get_current_topic(
                    e,
                    crate::word_as(e.get(this, DialogMenu::pTopicManager))
                )
            );
            let said = e.mem.u8(topic + 0x25);
            e.mem.set_u8(topic + 0x25, 0);
            let info = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(topic))
            );
            if engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0076_27c0,
                crate::interface::methods::dialogmenu_get_step(
                    e,
                    crate::word_as(Ptr::<()>::new(info))
                )
            ) {
                challenged = 1;
                let topics = e.get(this, DialogMenu::pTopicManager);
                if (engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0083_e850,
                    crate::interface::menutopic::menu_topic_manager_do_speech_challenge_check(
                        e,
                        crate::word_as(topics),
                        crate::word_as(topic)
                    )
                ) != 0)
                {
                    topic = engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x0083_e4c0,
                        crate::interface::menutopic::menu_topic_manager_get_current_topic(
                            e,
                            crate::word_as(e.get(this, DialogMenu::pTopicManager))
                        )
                    );
                } else {
                    let topics = e.mem.u32(open_menu(e) + 0x70);
                    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::scene::FAMILY,
                        0x0082_5c00,
                        crate::scene::frame::word_at_14(e, crate::word_as(topics))
                    ))
                    .i32()
                        > 0
                    {
                        let topics = e.mem.u32(open_menu(e) + 0x70);
                        let count = engine_core::typed_call!(
                            crate::scene::FAMILY,
                            0x0082_5c00,
                            crate::scene::frame::word_at_14(e, crate::word_as(topics))
                        );
                        let player = player(e);
                        e.vcall(player, 0x488, &args![count]);
                        engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x004d_5c60,
                            crate::forms::operations::misc_stat_manager_increment(
                                e,
                                crate::word_as(0xcu32)
                            )
                        );
                    } else {
                        engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x004d_5c60,
                            crate::forms::operations::misc_stat_manager_increment(
                                e,
                                crate::word_as(0xcu32)
                            )
                        );
                    }
                }
            } else {
                let info = engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0096_11e0,
                    crate::ai::actor_frame::word_at_18(e, crate::word_as(topic))
                );
                let prompt = e
                    .call(0x0076_27e0, &engine_core::args![Ptr::<()>::new(info)])
                    .u32()
                    != 0
                    || {
                        let info = engine_core::typed_call!(
                            crate::ai::FAMILY,
                            0x0096_11e0,
                            crate::ai::actor_frame::word_at_18(e, crate::word_as(topic))
                        );
                        engine_core::typed_call!(
                            crate::interface::FAMILY,
                            0x0076_2820,
                            crate::interface::methods::dialogmenu_query_form_type_2(
                                e,
                                crate::word_as(Ptr::<()>::new(info))
                            )
                        ) != 0
                    };
                if prompt {
                    skill_check(e, topic, said != 0);
                }
            }
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0076_2860,
                crate::interface::methods::dialog_menu_set_goodbye_state(
                    e,
                    crate::word_as(this),
                    crate::word_as(topic)
                )
            );
            let topics = e.get(this, DialogMenu::pTopicManager);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0083_ebb0,
                crate::interface::menutopic::menu_topic_manager_process_current_topic(
                    e,
                    crate::word_as(topics)
                )
            );
            e.set(this, DialogMenu::bResponseShown, 0);
            let info = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(topic))
            );
            e.set_global(LAST_INFO, info);
            let state = typed_call!(
                crate::interface::FAMILY,
                0x0076_2ff0,
                crate::interface::inventory_dialog::dialog_menu_load_next_screen(
                    e, this, challenged
                )
            );
            e.set(this, DialogMenu::eDialogState, state);
            return;
        }
    }
    let showing = e.global::<u32>(SHOWING_TEXT_TRAIT);
    let root = menu_tile(e, this.addr());
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(root), crate::word_as(showing))
    ) && id == 0
    {
        e.set(this, DialogMenu::eDialogState, 1);
    }
}

// Typed from 00762950
pub fn dialog_menu_do_idle(e: &mut Engine, this: Ptr<DialogMenu>) {
    if e.get(this, DialogMenu::bPaused) != 0 {
        return;
    }
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_3d50,
        crate::interface::interface_cpp::interface_is_console_visible(e)
    ) {
        return;
    }
    let speaker_of = |e: &Engine| e.get(this, DialogMenu::pSpeaker);
    if e.get(this, DialogMenu::eDialogState) != 4 {
        let close = typed_call!(
            leaf::FAMILY,
            0x008d_8520,
            leaf::word_at_68(e, speaker_of(e))
        ) == 0
            || {
                let process = typed_call!(
                    leaf::FAMILY,
                    0x008d_8520,
                    leaf::word_at_68(e, speaker_of(e))
                );
                e.vcall(process, 0x610, &args![]).u32() == 2 || {
                    let process = typed_call!(
                        leaf::FAMILY,
                        0x008d_8520,
                        leaf::word_at_68(e, speaker_of(e))
                    );
                    e.vcall(process, 0x610, &args![]).i32() >= 4
                }
            };
        if close {
            close_from_idle(e, this);
        }
    }
    if typed_call!(
        leaf::FAMILY,
        0x008d_8520,
        leaf::word_at_68(e, speaker_of(e))
    ) != 0
    {
        let process = typed_call!(
            leaf::FAMILY,
            0x008d_8520,
            leaf::word_at_68(e, speaker_of(e))
        );
        if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) != 0
            && e.get(this, DialogMenu::eDialogState) != 4
        {
            close_from_idle(e, this);
        }
    }
    let zero: f64 = e.global(DIALOG_ZERO_DOUBLE);
    let one: f64 = e.global(ONE_DOUBLE);
    match e.get(this, DialogMenu::eDialogState) {
        0 => {
            let elapsed_bits = e.mem.u32(this.addr() + 0x108);
            if e.get(this, DialogMenu::bShowingTutorial) != 0
                && equal(x87_load32(elapsed_bits), zero)
            {
                let value = setting_float_bits(e, ZOOM_IN_SPEED);
                let whole = super::low_dword_signed(engine_core::x87::fistp_chop64(f64::from(
                    f32::from_bits(value),
                )));
                let id = whole.wrapping_mul(0x578);
                let class = engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0076_20e0,
                    crate::interface::fields::dialogmenu_return_constant(e)
                );
                let interface = engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x004b_7210,
                    crate::game_update::readers::platform_swap_word(e)
                );
                let shown = e
                    .call(
                        TUTORIAL_SHOW_MESSAGE,
                        &args![interface.wrapping_add(0x4d4), 0x11u32, class, id],
                    )
                    .u8();
                e.set(this, DialogMenu::bShowingTutorial, shown);
                if e.get(this, DialogMenu::bShowingTutorial) == 0 {
                    let speaker = speaker_of(e);
                    if speaker != 0 {
                        e.mem.set_u8(speaker + 0x7c, 1);
                    }
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0076_2ff0,
                        crate::interface::inventory_dialog::dialog_menu_load_next_screen(
                            e, this, 0
                        )
                    );
                }
            } else if e.get(this, DialogMenu::bShowingTutorial) == 0 {
                let tenth: f64 = e.global(TENTH_DOUBLE);
                let zoom_bits = e.mem.u32(this.addr() + 0x128);

                if !matches!(
                    x87_load32(zoom_bits).partial_cmp(&tenth),
                    Some(std::cmp::Ordering::Less) | None
                ) {
                    let visible = e.global::<u32>(DIALOG_VISIBLE_TRAIT);
                    let root = menu_tile(e, this.addr());
                    dialog_set_int(e, root, visible, 1);
                }
            }
            advance_zoom(e, this, ZOOM_IN_SPEED, false);
            let zoom_bits = e.mem.u32(this.addr() + 0x128);
            if equal(x87_load32(zoom_bits), one) {
                if e.get(this, DialogMenu::bShowingTutorial) == 0 {
                    e.set(this, DialogMenu::fElapsedSecs, 0.0);
                    e.set(this, DialogMenu::eDialogState, 3);
                } else {
                    let interface = engine_core::typed_call!(
                        crate::game_update::FAMILY,
                        0x004b_7210,
                        crate::game_update::readers::platform_swap_word(e)
                    );
                    if engine_core::typed_call!(crate::interface::FAMILY, 0x0071_8840, crate::interface::menu_navigation::interfacemanager_get_tutorial_message_count(e, crate::word_as(interface.wrapping_add(0x4d4)), crate::word_as(0x11u32)); registers interface.wrapping_add(0x4d4), 0x11u32)
                        .bool()
                        && (engine_core::typed_call!(
                            crate::interface::FAMILY,
                            0x0070_2450,
                            crate::interface::interface_cpp::interface_is_top_menu_id(
                                e,
                                crate::word_as(DIALOG_MENU_CLASS)
                            )
                        ) != 0)
                    {
                        e.set(this, DialogMenu::fElapsedSecs, 0.0);
                        let visible = e.global::<u32>(DIALOG_VISIBLE_TRAIT);
                        let root = menu_tile(e, this.addr());
                        dialog_set_int(e, root, visible, 1);
                        let speaker = speaker_of(e);
                        if speaker != 0 {
                            e.mem.set_u8(speaker + 0x7c, 1);
                        }
                        typed_call!(crate::interface::FAMILY, 0x0076_2ff0, crate::interface::inventory_dialog::dialog_menu_load_next_screen(e, this, 0));
                        e.set(this, DialogMenu::eDialogState, 3);
                    }
                }
            }
        }
        1 => {
            let speaker = speaker_of(e);
            if e.mem.u8(speaker + 0x7c) == 0 {
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0093_4250,
                    crate::ai::mobile_object_dialogue::stop_current_dialogue(
                        e,
                        crate::word_as(speaker)
                    )
                );
                if e.global::<u32>(START_TIME) == 0 {
                    let time = dialog_now(e);
                    e.set_global(START_TIME, time);
                }
                let elapsed = dialog_now(e).wrapping_sub(e.global::<u32>(START_TIME));
                let limit: f64 = e.global(FIVE_HUNDRED_DOUBLE);

                if !matches!(
                    f64::from(elapsed).partial_cmp(&limit),
                    Some(std::cmp::Ordering::Less) | None
                ) {
                    let object =
                        typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, speaker_of(e)));
                    engine_core::typed_call!(crate::ai::FAMILY, 0x008b_c590, crate::ai::actor_p6b::reset_tracked_actor(e, crate::word_as(object), 1u8); words object, 1u32);
                }
            } else {
                e.set(this, DialogMenu::fElapsedSecs, 0.0);
                let state = typed_call!(
                    crate::interface::FAMILY,
                    0x0076_2ff0,
                    crate::interface::inventory_dialog::dialog_menu_load_next_screen(e, this, 0)
                );
                e.set(this, DialogMenu::eDialogState, state);
                e.set_global(START_TIME, 0u32);
            }
        }
        2 => {
            if e.get(this, DialogMenu::bInServiceMenu) != 0
                && e.get(this, DialogMenu::bDoServiceLoad) != 0
            {
                e.set(this, DialogMenu::eDialogState, 5);
            }
        }
        3 => {
            let countdown_bits: u32 = e.global(COUNTDOWN);
            if above(x87_load32(countdown_bits), zero) {
                let seconds = frame_seconds(e);
                let countdown_bits: u32 = e.global(COUNTDOWN);
                let left = x87_store32(x87_sub(x87_m32(countdown_bits), seconds));
                e.set_global(COUNTDOWN, left);
            } else {
                let speaker = speaker_of(e);
                if speaker != 0 && e.mem.u8(speaker + 0x7c) != 0 {
                    e.set(this, DialogMenu::fElapsedSecs, 0.0);
                    e.set(this, DialogMenu::eDialogState, 1);
                    let time = dialog_now(e);
                    e.set(this, DialogMenu::uiIgnoreInputStartTime, time);
                }
            }
        }
        4 => {
            advance_zoom(e, this, ZOOM_OUT_SPEED, true);
            let zoom_bits = e.mem.u32(this.addr() + 0x128);
            if equal(x87_load32(zoom_bits), zero) {
                e.set_global(VATS_ENDED_FLAG, 1u8);
                let first_person = u8::from(e.get(this, DialogMenu::bIsIn3rdPerson) == 0);
                e.set_global(VATS_ENDED_THIRD_PERSON, first_person);
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0095_3060,
                    crate::ai::player_character_p2::player_character_focus_on_actor(
                        e,
                        crate::word_as(player(e)),
                        crate::word_as(speaker_of(e)),
                        crate::word_as(0.0f32.to_bits()),
                        crate::word_as(1u32)
                    )
                );
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0094_ae40,
                    crate::ai::player_character::player_character_update_camera(
                        e,
                        crate::word_as(player(e)),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                );
                let instance = e.get(this, DialogMenu::pDepthOfFieldInstance);
                engine_core::typed_call!(
                    crate::sky::FAMILY,
                    0x0063_f790,
                    crate::sky::runs::store_float_at_0c(
                        e,
                        crate::word_as(instance),
                        crate::word_as(0.0f32.to_bits())
                    )
                );
                let root = menu_tile(e, this.addr());
                if root != 0 {
                    e.vcall(root, 0, &args![1u32]);
                }
                return;
            }
        }
        5 if e.get(this, DialogMenu::bDoServiceLoad) != 0 && e.mem.u32(this.addr() + 0x24) == 4 => {
            typed_call!(
                crate::interface::FAMILY,
                0x0076_2ff0,
                crate::interface::inventory_dialog::dialog_menu_load_next_screen(e, this, 0)
            );
            e.set(this, DialogMenu::bDoServiceLoad, 0);
            e.set(this, DialogMenu::eDialogState, 2);
        }
        _ => {}
    }
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0093_3840,
        crate::ai::mobile_object::in_dialogue_with_player(e, crate::word_as(player(e)))
    ) {
        let seconds = x87_store32(frame_seconds(e));
        let speaker = speaker_of(e);
        e.vcall(speaker, 0x264, &args![seconds, 0u32, 0u32]);
    }
    let percent_bits: u32 = e.global(ZOOM_PERCENT);
    let scale = if equal(x87_load32(percent_bits), zero) {
        1.0
    } else {
        let hundred: f64 = e.global(HUNDRED_DOUBLE);
        x87_div(x87_load32(percent_bits), hundred)
    };
    let closing = u32::from(e.get(this, DialogMenu::eDialogState) == 4);
    let zoom_bits = e.mem.u32(this.addr() + 0x128);
    let zoom = x87_store32(x87_mul(x87_load32(zoom_bits), scale));
    let speaker = speaker_of(e);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0095_3060,
        crate::ai::player_character_p2::player_character_focus_on_actor(
            e,
            crate::word_as(player(e)),
            crate::word_as(speaker),
            crate::word_as(x87_quiet_bits(zoom)),
            crate::word_as(closing)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0094_ae40,
        crate::ai::player_character::player_character_update_camera(
            e,
            crate::word_as(player(e)),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    let setting = setting_float_bits(e, DIALOG_IDLE_DELAY);
    let zoom_bits = e.mem.u32(this.addr() + 0x128);
    let value = x87_store32(x87_mul(x87_load32(setting), x87_m32(zoom_bits)));
    let instance = e.get(this, DialogMenu::pDepthOfFieldInstance);
    engine_core::typed_call!(
        crate::sky::FAMILY,
        0x0063_f790,
        crate::sky::runs::store_float_at_0c(
            e,
            crate::word_as(instance),
            crate::word_as(x87_quiet_bits(value))
        )
    );
}

// Typed from 00762ff0
pub fn dialog_menu_load_next_screen(e: &mut Engine, this: Ptr<DialogMenu>, challenged: u8) -> u32 {
    let topics_of = |e: &Engine| e.get(this, DialogMenu::pTopicManager);
    let topic = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0083_e4c0,
        crate::interface::menutopic::menu_topic_manager_get_current_topic(
            e,
            crate::word_as(topics_of(e))
        )
    );
    let response = if topic != 0 {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0083_e170,
            crate::interface::menutopic::menu_topic_get_current_response(e, crate::word_as(topic))
        )
    } else {
        0
    };
    let mut state = 2u32;
    let topic_id = this.addr() + 0x84;
    if topic != 0 {
        let form = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, topic));
        let form_again = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, topic));
        let number = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form_again));
        let name = e.vcall(form, 0x130, &args![]).u32();
        e.call(
            FORMAT,
            &args![topic_id, 0x80u32, TOPIC_ID_FORMAT, name, number],
        );
    } else {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(topic_id),
                0x80u32,
                crate::word_as(NO_TOPIC_ID_TEXT)
            )
        );
    }
    e.with_stack(0x220, |e, frame| {
        let buffer = frame.addr();
        let sound = buffer + 0x200;
        let found_byte = buffer + 0x20c;
        let greeting_slot = buffer + 0x210;
        let topic_slot = buffer + 0x214;
        if response != 0 {
            e.set(this, DialogMenu::bResponseShown, 1);
            engine_core::typed_call!(crate::interface::FAMILY, 0x0083_e110, crate::interface::lanes::dialogmenu_get_step(e, crate::word_as(Ptr::<()>::new(topic))); registers Ptr::<()>::new(topic));
            let speaker = e.get(this, DialogMenu::pSpeaker);
            e.vcall(speaker, 0x264, &args![0.0f32.to_bits(), response, 1u32]);
            let process = typed_call!(
                leaf::FAMILY,
                0x008d_8520,
                leaf::word_at_68(e, e.get(this, DialogMenu::pSpeaker))
            );
            let handle = e.vcall(process, 0x48c, &args![sound, 0u32]).u32();
            engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_8900, crate::extra_data::access::sound_handle_copy(e, crate::word_as(this.addr() + 0x74), crate::word_as(handle)));
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x0048_3710, crate::dispatch::refs::nothing_1(e, crate::word_as(sound)));
            if e.get(this, DialogMenu::bInServiceMenu) == 0 {
                let response_text = |e: &mut Engine| {
                    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, response));
                    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
                };
                if challenged != 0 {
                    let setting = if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::audio::FAMILY, 0x0083_3c20, crate::audio::radio::fn_00833c20(e, crate::word_as(topics_of(e))))).bool() {
                        FIRST_DIALOG_LINE
                    } else {
                        SECOND_DIALOG_LINE
                    };
                    if response_text(e) != 0 {
                        let text = response_text(e);
                        let prefix = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3df0, crate::game_update::readers::setting_string(e, crate::word_as(setting)));
                        e.call(
                            FORMAT,
                            &args![buffer, 0x200u32, DIALOG_TWO_STRINGS_FORMAT, prefix, text],
                        );
                    } else {
                        let prefix = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3df0, crate::game_update::readers::setting_string(e, crate::word_as(setting)));
                        e.call(
                            FORMAT,
                            &args![buffer, 0x200u32, ONE_STRING_FORMAT, prefix],
                        );
                    }
                } else if response_text(e) != 0 {
                    let text = response_text(e);
                    engine_core::typed_call!(crate::crt::FAMILY, 0x0040_6d30, crate::crt::game_wrappers::strcpy_s(e, crate::word_as(buffer), 0x200u32, crate::word_as(text)));
                } else {
                    engine_core::typed_call!(crate::crt::FAMILY, 0x0040_6d30, crate::crt::game_wrappers::strcpy_s(e, crate::word_as(buffer), 0x200u32, crate::word_as(SPACE_TEXT)));
                }
                let text_tile = e.mem.u32(this.addr() + 0x38);
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(text_tile), crate::word_as(0xfc4u32), crate::word_as(buffer), 1u8); words text_tile, 0xfc4u32, buffer, 1u32);
                let showing = e.global::<u32>(SHOWING_TEXT_TRAIT);
                let root = menu_tile(e, this.addr());
                dialog_set_int(e, root, showing, 1);
                state = 3;
            }
        } else {
            if e.get(this, DialogMenu::bResponseShown) == 0 {
                let name = if topic != 0 {
                    let form = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, topic));
                    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0040_8da0, crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(form.wrapping_add(0x18))))
                } else {
                    NULL_TEXT
                };
                e.call(DEBUG_MESSAGE, &args![NO_RESPONSES_TEXT, name]);
            }
            let info: u32 = e.global(LAST_INFO);
            if info != 0
                && e.get(this, DialogMenu::eGoodbyeState) != 2
                && !engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_9200, crate::cell_refs::fields::tesobjectrefr_test_bit_3_at_25(e, crate::word_as(e.global::<u32>(LAST_INFO))))
            {
                let speaker = e.get(this, DialogMenu::pSpeaker);
                let info: u32 = e.global(LAST_INFO);
                engine_core::typed_call!(crate::forms::FAMILY, 0x0061_f170, crate::forms::topic_info::run_result(e, crate::word_as(info), crate::word_as(1u32), crate::word_as(speaker)));
                let object =
                    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, topics_of(e)));
                let player = player(e);
                let info: u32 = e.global(LAST_INFO);
                let next = engine_core::typed_call!(crate::forms::FAMILY,0x0061_af30,crate::forms::dialogue_selection::pick_linked_info(e,crate::word_as(info),crate::word_as(found_byte),object,player,0u8,0u32));
                if next != 0 && topic != 0 {
                    let block = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, 8u32)).addr();
                    let list = if block != 0 {
                        engine_core::typed_call!(crate::ai::FAMILY, 0x0096_a2d0, crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(block))).addr()
                    } else {
                        0
                    };
                    let block = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, 0x2cu32)).addr();
                    let new_topic = if block != 0 {
                        let speaker = e.get(this, DialogMenu::pSpeaker);
                        let form =
                            typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, topic));
                        let count = engine_core::typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(topic)));
                        engine_core::typed_call!(
                            crate::dispatch::FAMILY,
                            0x0083_db00,
                            crate::dispatch::unplaced_b_g1::vats_camera::menu_topic_construct(
                                e,
                                Ptr::new(block),
                                count,
                                form,
                                next,
                                speaker,
                                false
                            )
                        )
                        .addr()
                    } else {
                        0
                    };
                    e.mem.set_u32(topic_slot, new_topic);
                    typed_call!(crate::interface::FAMILY, 0x0083_e0c0, crate::interface::inventory_dialog::advance_response(e, Ptr::new(new_topic)));
                    let greeting = engine_core::typed_call!(crate::interface::FAMILY, 0x0083_e4f0, crate::interface::menutopic::menu_topic_manager_get_greeting(e, crate::word_as(topics_of(e))));
                    e.mem.set_u32(greeting_slot, greeting);
                    engine_core::typed_call!(crate::ai::FAMILY, 0x0090_5820, crate::ai::actor_state::highprocess_update_operator_new(e, crate::word_as(list), crate::word_as(greeting_slot)));
                    engine_core::typed_call!(crate::ai::FAMILY, 0x0090_5820, crate::ai::actor_state::highprocess_update_operator_new(e, crate::word_as(list), crate::word_as(topic_slot)));
                    engine_core::typed_call!(crate::interface::FAMILY, 0x0083_f1a0, crate::interface::menutopic::fn_0083f1a0(e, crate::word_as(topics_of(e)), crate::word_as(list)));
                    engine_core::typed_call!(crate::interface::FAMILY, 0x0083_e370, crate::interface::menutopic::menu_topic_manager_first_topic(e, crate::word_as(topics_of(e)), 1u8); words topics_of(e), 1u32);
                    let current = e.mem.u32(topic_slot);
                    let info = engine_core::typed_call!(crate::ai::FAMILY, 0x0096_11e0, crate::ai::actor_frame::word_at_18(e, crate::word_as(current)));
                    if engine_core::typed_call!(crate::interface::FAMILY, 0x0076_27c0, crate::interface::methods::dialogmenu_get_step(e, crate::word_as(Ptr::<()>::new(info))))
                    {
                        let current = e.mem.u32(topic_slot);
                        if (engine_core::typed_call!(crate::interface::FAMILY, 0x0083_e850, crate::interface::menutopic::menu_topic_manager_do_speech_challenge_check(e, crate::word_as(topics_of(e)), crate::word_as(current))) != 0)
                        {
                            let current =
                                engine_core::typed_call!(crate::interface::FAMILY, 0x0083_e4c0, crate::interface::menutopic::menu_topic_manager_get_current_topic(e, crate::word_as(topics_of(e))));
                            e.mem.set_u32(topic_slot, current);
                        } else if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(topics_of(e))))).i32() > 0 {
                            let count = engine_core::typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(topics_of(e))));
                            let player = self::player(e);
                            e.vcall(player, 0x488, &args![count]);
                            engine_core::typed_call!(crate::forms::FAMILY, 0x004d_5c60, crate::forms::operations::misc_stat_manager_increment(e, crate::word_as(0xcu32)));
                        } else {
                            engine_core::typed_call!(crate::forms::FAMILY, 0x004d_5c60, crate::forms::operations::misc_stat_manager_increment(e, crate::word_as(0xcu32)));
                        }
                    } else {
                        let current = e.mem.u32(topic_slot);
                        let info = engine_core::typed_call!(crate::ai::FAMILY, 0x0096_11e0, crate::ai::actor_frame::word_at_18(e, crate::word_as(current)));
                        let prompt = e
                            .call(0x0076_27e0, &engine_core::args![Ptr::<()>::new(info)])
                            .u32()
                            != 0
                            || {
                                let info = engine_core::typed_call!(crate::ai::FAMILY, 0x0096_11e0, crate::ai::actor_frame::word_at_18(e, crate::word_as(current)));
                                engine_core::typed_call!(crate::interface::FAMILY, 0x0076_2820, crate::interface::methods::dialogmenu_query_form_type_2(e, crate::word_as(Ptr::<()>::new(info))))
                                    != 0
                            };
                        if prompt {
                            skill_check(e, current, true);
                        }
                    }
                    let current = e.mem.u32(topic_slot);
                    engine_core::typed_call!(crate::interface::FAMILY, 0x0076_2860, crate::interface::methods::dialog_menu_set_goodbye_state(e, crate::word_as(this), crate::word_as(current)));
                    engine_core::typed_call!(crate::interface::FAMILY, 0x0083_ebb0, crate::interface::menutopic::menu_topic_manager_process_current_topic(e, crate::word_as(topics_of(e))));
                    e.set(this, DialogMenu::bResponseShown, 0);
                    let current = e.mem.u32(topic_slot);
                    let info = engine_core::typed_call!(crate::ai::FAMILY, 0x0096_11e0, crate::ai::actor_frame::word_at_18(e, crate::word_as(current)));
                    e.set_global(LAST_INFO, info);
                    return Some(typed_call!(crate::interface::FAMILY, 0x0076_2ff0, crate::interface::inventory_dialog::dialog_menu_load_next_screen(e, this, challenged)));
                }
                e.set_global(LAST_INFO, 0u32);
            }
            if e.get(this, DialogMenu::bInServiceMenu) == 0
                || e.get(this, DialogMenu::eDialogState) == 5
            {
                engine_core::typed_call!(crate::interface::FAMILY, 0x0083_ec30, crate::interface::menutopic::menu_topic_manager_load_next_topic_list(e, crate::word_as(topics_of(e))));
                if !engine_core::typed_call!(crate::interface::FAMILY, 0x0083_e370, crate::interface::menutopic::menu_topic_manager_first_topic(e, crate::word_as(topics_of(e)), 1u8); words topics_of(e), 1u32)
                    && e.get(this, DialogMenu::eGoodbyeState) == 0
                {
                    e.set(this, DialogMenu::eGoodbyeState, 3);
                }
                if e.get(this, DialogMenu::eGoodbyeState) != 0 {
                    typed_call!(crate::interface::FAMILY, 0x0076_2160, crate::interface::inventory_dialog::dialog_menu_close(e));
                    e.set(this, DialogMenu::fElapsedSecs, 0.0);
                    state = 4;
                    e.set(this, DialogMenu::eDialogState, 4);
                } else {
                    let showing = e.global::<u32>(SHOWING_TEXT_TRAIT);
                    let root = menu_tile(e, this.addr());
                    dialog_set_int(e, root, showing, 0);
                    typed_call!(crate::interface::FAMILY, 0x0076_38b0, crate::interface::inventory_dialog::dialog_menu_load_topics_list(e, this));
                    state = 2;
                }
            }
        }
        None
    })
    .unwrap_or_else(|| {
        if e.get(this, DialogMenu::bPaused) != 0 {
            e.set(this, DialogMenu::ePausedState, state);
        }
        state
    })
}

// Typed from 007638b0
pub fn dialog_menu_load_topics_list(e: &mut Engine, this: Ptr<DialogMenu>) {
    let list = this.addr() + 0x40;
    e.vcall(list, 0x1c, &args![]);
    let topics_of = |e: &Engine| e.get(this, DialogMenu::pTopicManager);
    let mut index = 0i32;
    let mut height = 0i32;
    let mut more = engine_core::typed_call!(crate::interface::FAMILY, 0x0083_e370, crate::interface::menutopic::menu_topic_manager_first_topic(e, crate::word_as(topics_of(e)), 1u8); words topics_of(e), 1u32);
    e.with_stack(0x200, |e, buffer| {
        let buffer = buffer.addr();
        while more {
            let topic = engine_core::typed_call!(crate::interface::FAMILY, 0x0083_e4c0, crate::interface::menutopic::menu_topic_manager_get_current_topic(e, crate::word_as(topics_of(e))));
            let mut marked = false;
            let info = engine_core::typed_call!(crate::ai::FAMILY, 0x0096_11e0, crate::ai::actor_frame::word_at_18(e, crate::word_as(topic)));
            let prompt = if e
                .call(0x0076_27e0, &engine_core::args![Ptr::<()>::new(info)])
                .u32()
                != 0
            {
                let info = engine_core::typed_call!(crate::ai::FAMILY, 0x0096_11e0, crate::ai::actor_frame::word_at_18(e, crate::word_as(topic)));
                let form = e
                    .call(0x0076_27e0, &engine_core::args![Ptr::<()>::new(info)])
                    .u32();
                if form != 0 {
                    form + 0x18
                } else {
                    0
                }
            } else {
                let info = engine_core::typed_call!(crate::ai::FAMILY, 0x0096_11e0, crate::ai::actor_frame::word_at_18(e, crate::word_as(topic)));
                let form = engine_core::typed_call!(crate::interface::FAMILY, 0x0076_2820, crate::interface::methods::dialogmenu_query_form_type_2(e, crate::word_as(Ptr::<()>::new(info))));
                if form != 0 {
                    form + 0x18
                } else {
                    0
                }
            };
            let topic_text = |e: &mut Engine| {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, topic));
                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
            };
            if prompt != 0 {
                let text = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0040_8da0, crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(prompt)));
                e.call(
                    FORMAT,
                    &args![buffer, 0x200u32, PROMPT_FORMAT, text],
                );
                let info = engine_core::typed_call!(crate::ai::FAMILY, 0x0096_11e0, crate::ai::actor_frame::word_at_18(e, crate::word_as(topic)));
                if engine_core::typed_call!(crate::interface::FAMILY, 0x0076_27c0, crate::interface::methods::dialogmenu_get_step(e, crate::word_as(Ptr::<()>::new(info))))
                {
                    let speaker = e.get(this, DialogMenu::pSpeaker);

                    if !e.vcall(speaker, 0x100, &args![]).bool()
                        && (crate::forms::unplaced_a_005::read_byte_81(e, speaker) != 0)
                    {
                        let object = engine_core::typed_call!(crate::forms::FAMILY, 0x005e_3fa0, crate::forms::run_005e::explosion_id(e, crate::word_as(speaker)));
                        let form =
                            typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, object));
                        engine_core::typed_call!(crate::forms::FAMILY, 0x0051_6bf0, crate::forms::fields::tesobjectcont_read_u32_at_90(e, crate::word_as(form)));
                    }
                    let speaker = e.get(this, DialogMenu::pSpeaker);
                    let disposition = if e.vcall(speaker, 0x100, &args![]).bool() {
                        let player = player(e);
                        let value = e.vcall(speaker, 0x344, &args![player, 0u32]).i32();
                        x87_store32(f64::from(value))
                    } else {
                        x87_quiet_bits(setting_float_bits(e, CHALLENGE_DIFFICULTY_SETTING))
                    };
                    let info = engine_core::typed_call!(crate::ai::FAMILY, 0x0096_11e0, crate::ai::actor_frame::word_at_18(e, crate::word_as(topic)));
                    let difficulty = engine_core::typed_call!(crate::forms::FAMILY, 0x0061_f2b0, crate::forms::unplaced_a_006::topic_info_difficulty_threshold(e, crate::word_as(info)); registers info).u32();
                    let values = player(e).wrapping_add(0xa4);
                    let speech = e
                        .call(GET_CLAMPED_ACTOR_FLOAT_VALUE, &args![values, 0x2bu32])
                        .f64();
                    let chance = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0064_8ea0,
                        crate::forms::forms_016::fn_00648ea0(
                            e,
                            crate::word_as(x87_store32(speech)),
                            crate::word_as(x87_quiet_bits(disposition)),
                            crate::word_as(difficulty)
                        )
                    ) as u32;
                    e.call(
                        FORMAT,
                        &args![buffer, 0x200u32, CHALLENGE_FORMAT, buffer, chance],
                    );
                    engine_core::typed_call!(crate::crt::FAMILY, 0x0040_6d50, crate::crt::game_wrappers::strcat_s(e, crate::word_as(buffer), 0x200u32, crate::word_as(PERCENT_TEXT)));
                } else {
                    let info = engine_core::typed_call!(crate::ai::FAMILY, 0x0096_11e0, crate::ai::actor_frame::word_at_18(e, crate::word_as(topic)));
                    let conditions = engine_core::typed_call!(crate::scripts::FAMILY, 0x0050_0940, crate::scripts::run::plus_18(e, crate::word_as(info)));
                    let mut node =
                        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, conditions));
                    while node != 0 && dialog_node_item(e, node) != 0 {
                        let item = dialog_node_item(e, node);
                        let data = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_3f40, crate::extra_data::records::plane_center(e, crate::word_as(item)));
                        if data != 0 && e.mem.u16(data) == 0xe {
                            let actor_value = e.mem.u32(data + 4);
                            let item = dialog_node_item(e, node);
                            let value = engine_core::typed_call!(crate::scripts::FAMILY, 0x0068_1490, crate::scripts::condition::condition_value(e, crate::word_as(item)); registers item).f64();
                            let required = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, value))).i32();
                            let values = player(e).wrapping_add(0xa4);
                            let current = e
                                .call(DIALOG_GET_CLAMPED_ACTOR_VALUE, &args![values, actor_value])
                                .i32();
                            if current < required {
                                e.call(
                                    FORMAT,
                                    &args![
                                        buffer,
                                        0x200u32,
                                        SKILL_SHORT_FORMAT,
                                        buffer,
                                        current,
                                        required
                                    ],
                                );
                                marked = true;
                            } else {
                                e.call(
                                    FORMAT,
                                    &args![buffer, 0x200u32, SKILL_FORMAT, buffer, required],
                                );
                            }
                            break;
                        }
                        node = node_next(e, node);
                    }
                }
                let text = topic_text(e);
                e.call(
                    FORMAT,
                    &args![buffer, 0x200u32, PROMPT_CLOSE_FORMAT, buffer, text],
                );
            } else if topic_text(e) != 0 {
                let text = topic_text(e);
                engine_core::typed_call!(crate::crt::FAMILY, 0x0040_6d30, crate::crt::game_wrappers::strcpy_s(e, crate::word_as(buffer), 0x200u32, crate::word_as(text)));
            } else {
                e.mem.set_u8(buffer, 0);
                let form = e.mem.u32(topic + 0x28);
                let name = if form != 0 {
                    let form = e.mem.u32(topic + 0x28);
                    e.vcall(form, 0x130, &args![]).u32()
                } else {
                    UNKNOWN_TEXT
                };
                e.call(DEBUG_MESSAGE, &args![NO_TOPIC_TEXT_ERROR, name]);
            }
            let tile = typed_call!(crate::interface::FAMILY, 0x0076_4430, crate::interface::inventory_dialog::list_box_int_add_item(e, Ptr::new(list), index as u32, buffer, 0, 0));
            e.call(
                FORMAT,
                &args![buffer, 0x200u32, TOPIC_NAME_FORMAT, index],
            );
            engine_core::typed_call!(crate::interface::FAMILY, 0x0070_7e10, crate::interface::interface_cpp_p2::fn_00707e10(e, crate::word_as(tile), crate::word_as(buffer)));
            dialog_set_int(e, tile, 0xfac, index as u32);
            let bright = e.mem.u8(topic + 0x25) != 0 && {
                let info = engine_core::typed_call!(crate::ai::FAMILY, 0x0096_11e0, crate::ai::actor_frame::word_at_18(e, crate::word_as(topic)));
                !engine_core::typed_call!(crate::interface::FAMILY, 0x0076_3fd0, crate::interface::methods::dialogmenu_get_step_2(e, crate::word_as(Ptr::<()>::new(info))))
            };
            let alpha = if bright { 0xffu32 } else { 0x80 };
            let line_alpha = u32::from_ne_bytes(engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1860, crate::dispatch::text_traits::lookup(e, crate::word_as(LINE_ALPHA_TEXT))).to_ne_bytes());
            dialog_set_int(e, tile, line_alpha, alpha);
            if marked {
                engine_core::typed_call!(crate::interface::FAMILY, 0x0071_aa60, crate::interface::item_list_box::fn_0071aa60(e, crate::word_as(tile), 1u8); words tile, 1u32);
            }
            if index <= 2 {
                let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfb0u32)); registers tile, 0xfb0u32).f64();
                let whole = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, value))).i32();
                height = whole.wrapping_add(height);
            }
            more = engine_core::typed_call!(crate::interface::FAMILY, 0x0083_e3e0, crate::interface::menutopic::menu_topic_manager_next_topic(e, crate::word_as(topics_of(e))));
            index = index.wrapping_add(1);
        }
    });
    let container = e.mem.u32(this.addr() + 0x3c);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(container), crate::word_as(0xfb0u32), crate::word_as(x87_store32(f64::from(height))), 0u8); words container, 0xfb0u32, x87_store32(f64::from(height)), 0u32);
    let scrollbar_height = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(SCROLLBAR_HEIGHT_TEXT))
        )
        .to_ne_bytes(),
    );
    let root = menu_tile(e, this.addr());
    let value = x87_store32(engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(root), crate::word_as(scrollbar_height)); registers root, scrollbar_height).f64());
    let height_trait = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(HEIGHT_TEXT))
        )
        .to_ne_bytes(),
    );
    let scroll_bar = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(list))
    );
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(scroll_bar), crate::word_as(height_trait), crate::word_as(value), 1u8); words scroll_bar, height_trait, value, 1u32);
    let current_value = e.global::<u32>(CURRENT_VALUE_TRAIT);
    let scroll_bar = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(list))
    );
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(scroll_bar), crate::word_as(current_value), crate::word_as(0.0f32.to_bits()), 0u8); words scroll_bar, current_value, 0.0f32.to_bits(), 0u32);
    typed_call!(
        crate::interface::FAMILY,
        0x0076_4930,
        crate::interface::inventory_dialog::list_box_int_synchronize(e, Ptr::new(list))
    );
    let time = dialog_now(e);
    e.set(this, DialogMenu::uiIgnoreInputStartTime, time);
}

// Typed from 00764430
pub fn list_box_int_add_item(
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
            typed_call!(
                crate::interface::FAMILY,
                0x0076_4930,
                crate::interface::inventory_dialog::list_box_int_synchronize(e, this)
            );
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
            engine_core::typed_call!(crate::interface::FAMILY, 0x0072_69d0, crate::interface::menu_selection::list_box_init_tile_position(e, crate::word_as(this), crate::word_as(tile)); registers this, tile);
            typed_call!(
                crate::interface::FAMILY,
                0x0076_5210,
                crate::interface::inventory_dialog::list_box_int_set_total_list_height(e, this)
            );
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
        let zero: f64 = e.global(DIALOG_ZERO_DOUBLE);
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
            e.call(DIALOG_VALUE_CALCULATE, &args![value, 0u32]);
        }
    }
    tile
}

// Typed from 007646d0
pub fn list_box_int_remove_all(e: &mut Engine, this: Ptr<ListBox>) {
    let base = this.addr();
    loop {
        let second = e.mem.u32(base + 8);
        if second == 0 || dialog_node_item(e, second) == 0 {
            break;
        }
        let second = e.mem.u32(base + 8);
        let next = node_next(e, second);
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
    typed_call!(
        crate::interface::FAMILY,
        0x0076_5210,
        crate::interface::inventory_dialog::list_box_int_set_total_list_height(e, this)
    );
    e.set(this, ListBox::pHighlightedItem, Ptr::NULL);
    typed_call!(
        crate::interface::FAMILY,
        0x0076_4ef0,
        crate::interface::inventory_dialog::list_box_int_update_highlight_box_pos(e, this)
    );
}

// Typed from 00764930
pub fn list_box_int_synchronize(e: &mut Engine, this: Ptr<ListBox>) {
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
            engine_core::typed_call!(crate::interface::FAMILY, 0x0072_69d0, crate::interface::menu_selection::list_box_init_tile_position(e, crate::word_as(this), crate::word_as(tile)); registers this, tile);
        }
        node = node_next(e, node);
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0076_5210,
        crate::interface::inventory_dialog::list_box_int_set_total_list_height(e, this)
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0076_4ef0,
        crate::interface::inventory_dialog::list_box_int_update_highlight_box_pos(e, this)
    );
}

// Typed from 00764a70
pub fn list_box_int_get_highlight_target(
    e: &mut Engine,
    this: Ptr<ListBox>,
    direction: u32,
) -> u32 {
    let step = match direction {
        1 => -1,
        2 => 1,
        15 => dialog_page_step(e, this, true),
        16 => dialog_page_step(e, this, false),
        _ => 0,
    };
    let mut found = 0u32;
    if typed_call!(
        crate::interface::FAMILY,
        0x0076_4e40,
        crate::interface::inventory_dialog::list_box_int_is_enabled(e, this)
    ) && step != 0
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

// Typed from 00764e40
pub fn list_box_int_is_enabled(e: &mut Engine, this: Ptr<ListBox>) -> bool {
    static_trait(e, ENABLED_TRAIT);
    if e.get(this, ListBox::pContainerRect).is_null() {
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

// Typed from 00764ef0
pub fn list_box_int_update_highlight_box_pos(e: &mut Engine, this: Ptr<ListBox>) {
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
    e.call(DIALOG_VALUE_CALCULATE, &args![y_value, 0u32]);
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
    e.call(DIALOG_VALUE_CALCULATE, &args![height_value, 0u32]);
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

// Typed from 00765210
pub fn list_box_int_set_total_list_height(e: &mut Engine, this: Ptr<ListBox>) {
    let container = e.get(this, ListBox::pContainerRect);
    if container.is_null() {
        return;
    }
    let visible = x87_store32(engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(container), crate::word_as(0xfb0u32)); registers container, 0xfb0u32).f64());
    let mut steps = 1i32;
    let zero: f64 = e.global(DIALOG_ZERO_DOUBLE);
    let total_bits = e.mem.u32(this.addr() + 0x20);
    if above(x87_load32(total_bits), zero) && above(x87_load32(visible), zero) {
        let total_bits = e.mem.u32(this.addr() + 0x20);
        if x87_load32(visible) < x87_load32(total_bits) {
            let count = typed_call!(
                crate::interface::FAMILY,
                0x0076_5340,
                crate::interface::inventory_dialog::list_box_int_num_unfiltered(e, this)
            ) as u32;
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
                crate::forms::methods::object_get_3(e, whole.wrapping_add(1), 2i32)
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

// Typed from 00765340
pub fn list_box_int_num_unfiltered(e: &mut Engine, this: Ptr<ListBox>) -> i32 {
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

// Typed from 0077fc10
pub fn inventory_menu_create(e: &mut Engine) -> u32 {
    let interface = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1530,
        crate::dispatch::tile_graph::get_maximum_depth(e)
    );
    let class = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0077_ff80,
        crate::interface::fields::inventorymenu_return_constant(e)
    );
    let old = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(class))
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
    let root = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1b00,
        crate::dispatch::tile_graph::read_file(
            e,
            crate::word_as(reader),
            crate::word_as(INVENTORY_MENU_FILE)
        )
    )
    .addr();
    let menu = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3c90,
        crate::dispatch::tile_graph::get_menu(e, crate::word_as(root))
    )
    .addr();
    e.set_global(INVENTORY_MENU, menu);
    let menu = inventory_me(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_ca20,
        crate::dispatch::menu_archive::remove_xml(
            e,
            crate::word_as(INVENTORY_MENU_FILE),
            crate::word_as(menu)
        )
    );
    if inventory_me(e) != 0 {
        let class = e.vcall(inventory_me(e), 0x34, &args![]).u32();
        if class
            == engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0077_ff80,
                crate::interface::fields::inventorymenu_return_constant(e)
            )
        {
            return inventory_finish_create(e, root);
        }
    }
    if inventory_me(e) != 0
        && typed_call!(
            leaf::FAMILY,
            0x0072_6070,
            leaf::word_at_4(e, inventory_me(e))
        ) != 0
    {
        let menu = inventory_me(e);
        e.vcall(menu, 0, &args![1u32]);
    }
    0
}

// Typed from 0077ff90
pub fn inventory_tiles_ready(e: &mut Engine, this: Ptr<InventoryMenu>) -> bool {
    (0..0x17).all(|i| inventory_tile_at(e, this.addr(), 0x28 + 4 * i) != 0)
}

// Typed from 00780ff0
pub fn inventory_menu_do_enter(e: &mut Engine, this: Ptr<InventoryMenu>, id: i32, _unused_2: u32) {
    let base = this.addr();
    if id == 0x1d {
        let item = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007a_1910,
            crate::interface::map_menu::fn_007a1910(e, crate::word_as(base + INVENTORY_LIST))
        );
        e.set_global(INVENTORY_CURRENT_ITEM, item);
        if inventory_current_item(e) == 0 {
            return;
        }
        enter_item(e, this);
    } else if id == 0x1e {
        engine_core::typed_call!(crate::interface::FAMILY, 0x0078_1b10, crate::interface::framed::inventory_menu_clear_current_item(e, crate::word_as(this)); registers this);
        let image = inventory_tile_at(e, base, 0x54);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(image), crate::word_as(0xfccu32), crate::word_as(EMPTY_ICON), 1u8); words image, 0xfccu32, EMPTY_ICON, 1u32);
        if !engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_1740,
            crate::interface::hotkeys_wheel::hotkeys_wheel_get_visible(
                e,
                crate::word_as(base + HOT_KEY_WHEEL)
            )
        ) {
            let image = inventory_tile_at(e, base, 0x54);
            inventory_set_trait_from_int(e, image, INVENTORY_TRAIT_VISIBLE, 1);
        }
        let setting = e.global::<u32>(NO_ITEM_LABEL_SETTING_POINTER);
        let text = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(setting))
        );
        let button = inventory_tile_at(e, base, 0x40);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(button), crate::word_as(INVENTORY_TRAIT_STRING), crate::word_as(text), 1u8); words button, INVENTORY_TRAIT_STRING, text, 1u32);
        let button = inventory_tile_at(e, base, 0x40);
        inventory_set_trait_from_int(e, button, 0xfaf, 1);
    }
}

// Typed from 00781680
pub fn inventory_menu_update_buttons(e: &mut Engine, this: Ptr<InventoryMenu>) {
    let base = this.addr();
    if inventory_current_item(e) != 0 {
        let label = if current_item_type(e) == 0x19 {
            Some(e.global::<u32>(DROP_LABEL_SETTING_POINTER))
        } else if e
            .call(
                INVENTORY_ITEM_GET_WORN,
                &args![inventory_current_item(e), 0u32],
            )
            .bool()
        {
            Some(UNEQUIP_LABEL_SETTING)
        } else {
            None
        };
        if let Some(setting) = label {
            let text = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(setting))
            );
            let button = inventory_tile_at(e, base, 0x40);
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(button), crate::word_as(INVENTORY_TRAIT_STRING), crate::word_as(text), 1u8); words button, INVENTORY_TRAIT_STRING, text, 1u32);
        }
        let keyring = e.global::<u32>(ITEM_TRAIT_NAME);
        let tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
        let usable = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(keyring)); registers tile, keyring).f64();
        let button = inventory_tile_at(e, base, 0x40);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(button), crate::word_as(0xfafu32), crate::word_as(x87_store32(usable)), 1u8); words button, 0xfafu32, x87_store32(usable), 1u32);
        let button = inventory_tile_at(e, base, 0x44);
        inventory_set_trait_from_int(e, button, 0xfaf, 1);
        let not_ammo = current_item_type(e) != 0x29;
        let button = inventory_tile_at(e, base, 0x4c);
        inventory_set_trait_from_int(e, button, 0xfaf, i32::from(not_ammo));
        let button = inventory_tile_at(e, base, 0x74);
        inventory_set_trait_from_int(e, button, 0xfaf, 1);
        let repairable = typed_call!(
            crate::interface::FAMILY,
            0x0078_1860,
            crate::interface::inventory_dialog::inventory_menu_is_item_repairable(
                e,
                this,
                inventory_current_item(e)
            )
        );
        let button = inventory_tile_at(e, base, 0x48);
        inventory_set_trait_from_int(e, button, 0xfaf, i32::from(repairable));
    } else {
        let tab = e.mem.u32(inventory_me(e) + 0x84).wrapping_add(0x18);
        let setting = if tab == 0x1a {
            APPAREL_LABEL_SETTING
        } else {
            EQUIP_LABEL_SETTING
        };
        let text = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(setting))
        );
        let button = inventory_tile_at(e, base, 0x40);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(button), crate::word_as(INVENTORY_TRAIT_STRING), crate::word_as(text), 1u8); words button, INVENTORY_TRAIT_STRING, text, 1u32);
        for offset in ITEM_BUTTONS {
            let button = inventory_tile_at(e, base, offset);
            inventory_set_trait_from_int(e, button, 0xfaf, 0);
        }
    }
}

// Typed from 00781860
pub fn inventory_menu_is_item_repairable(
    e: &mut Engine,
    _this: Ptr<InventoryMenu>,
    item: u32,
) -> bool {
    let full = e.global::<f64>(FULL_HEALTH);
    let object = if item != 0 {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item))
    } else {
        0
    };
    if item != 0 {
        let jip = if e.jip_patches() & engine_core::extend::jip_patches::ENABLE_FO3_REPAIR != 0 {
            e.site(0x0078_18b2, &[item])
        } else {
            None
        };
        let refused = match jip {
            Some(inventory_answer) => inventory_answer == 0,
            None => rounded_health(e, item) == full,
        };
        if refused {
            return false;
        }
    }
    if item == 0 || object == 0 {
        return false;
    }
    let kind = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(object)); registers object).u32();
    if kind != 0x28 && engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(object)); registers object).u32() != 0x18 {
        return false;
    }
    let health = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_cdb0,
        crate::forms::component_queries::item_change_get_item_health(
            e,
            crate::word_as(item),
            crate::word_as(1u32)
        )
    ; words item, 1u32))
    .f64();

    if health.partial_cmp(&full) != Some(std::cmp::Ordering::Less) {
        return false;
    }
    if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item))
        .into_ret()
        .i32()
        > 1
    {
        return true;
    }
    e.with_stack(8, |e, group| {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_a2d0,
            crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(group))
        );
        let player = e.global::<u32>(INVENTORY_PLAYER);
        let changes = e
            .call(INVENTORY_GET_INVENTORY_CHANGES, &args![player])
            .u32();
        let own_extra = inventory_first_extra_list(e, item);
        engine_core::typed_call!(crate::forms::FAMILY, 0x004d_4bd0, crate::forms::inventorychanges::inventory_changes_get_repair_item_group(e, crate::word_as(changes), crate::word_as(object), crate::word_as(group)));
        let mut repairable = false;
        let mut node = group.addr();
        while node != 0 {
            let entry_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if e.mem.u32(entry_slot) == 0 {
                break;
            }
            let entry = node_item(e, node);
            let other = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
            let entry = node_item(e, node);
            let other_extra = inventory_first_extra_list(e, entry);
            let entry = node_item(e, node);
            if !engine_core::typed_call!(crate::forms::FAMILY, 0x004b_ddd0, crate::forms::record_streams::item_change_get_worn(e, crate::word_as(entry), crate::word_as(0u32)); registers entry, 0u32).bool() {
                if other != object {
                    repairable = true;
                } else {
                    let entry = node_item(e, node);
                    if rounded_health(e, entry) < full
                        && other_extra != own_extra
                        && other_extra != 0
                        && !engine_core::typed_call!(
                            crate::extra_data::FAMILY,
                            0x0041_8ba0,
                            crate::extra_data::access::has_weapon_mods(
                                e,
                                crate::word_as(other_extra)
                            )
                        )
                    {
                        repairable = true;
                    }
                }
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        let head = group.addr();
        loop {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, head));
            if e.mem.u32(slot) == 0 {
                break;
            }
            let entry = node_item(e, head);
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
            engine_core::typed_call!(
                crate::sky::FAMILY,
                0x0063_f7b0,
                crate::sky::runs::pop_first_node(e, crate::word_as(head))
            );
        }
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0046_ffb0,
            crate::scene::containers::list_destruct(e, crate::word_as(group))
        );
        repairable
    })
}

// Typed from 00781ba0
pub fn inventory_menu_do_idle(e: &mut Engine, this: Ptr<InventoryMenu>) {
    let me_addr = this.addr();
    if !(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_2450,
        crate::interface::interface_cpp::interface_is_top_menu_id(
            e,
            crate::word_as(INVENTORY_MENU_CLASS)
        )
    ) != 0)
    {
        return;
    }
    let pipboy = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_5990,
        crate::interface::interface_cpp::interface_get_pipboy(e)
    );
    if !(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_4d90,
        crate::ai::movement::byte_at_28(e, crate::word_as(pipboy))
    ) != 0)
    {
        return;
    }
    let wheel = me_addr + HOT_KEY_WHEEL;
    if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    ) {
        if engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_1740,
            crate::interface::hotkeys_wheel::hotkeys_wheel_get_visible(e, crate::word_as(wheel))
        ) {
            gamepad_wheel_shown(e, this);
        } else if inventory_current_item(e) != 0 && current_item_type(e) == 0x28 {
            show_card_tiles(e, me_addr, 1);
            for offset in [0x78u32, 0x80] {
                let tile = inventory_tile_at(e, me_addr, offset);
                let item = inventory_current_item(e);
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0071_9790,
                    crate::interface::interface_manager_p2::fn_00719790(
                        e,
                        crate::word_as(0u32),
                        crate::word_as(0u32),
                        crate::word_as(tile),
                        crate::word_as(item),
                        crate::word_as(1u32)
                    )
                );
            }
        }
    } else {
        mouse_hot_keys(e, this);
    }
    finish_idle(e, this);
}

// Typed from 00782190
pub fn inventory_menu_do_gamepad(
    e: &mut Engine,
    this: Ptr<InventoryMenu>,
    button: i32,
    _unused_2: u32,
) -> bool {
    let base = this.addr();
    if !(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_2450,
        crate::interface::interface_cpp::interface_is_top_menu_id(
            e,
            crate::word_as(INVENTORY_MENU_CLASS)
        )
    ) != 0)
    {
        return false;
    }
    let pipboy = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_5990,
        crate::interface::interface_cpp::interface_get_pipboy(e)
    );
    if !(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_4d90,
        crate::ai::movement::byte_at_28(e, crate::word_as(pipboy))
    ) != 0)
    {
        return false;
    }
    let wheel = base + HOT_KEY_WHEEL;
    let mut handled = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_9d40,
        crate::interface::interface_cpp_p3::fn_00709d40(e)
    ) && engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_1740,
        crate::interface::hotkeys_wheel::hotkeys_wheel_get_visible(e, crate::word_as(wheel))
    ) && button > 0
        && button <= 4
        && engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_2140,
            crate::interface::hotkeys_wheel::hotkeys_wheel_is_d_pad_pressed(e)
        );
    if handled
        || !(engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_2450,
            crate::interface::interface_cpp::interface_is_top_menu_id(
                e,
                crate::word_as(INVENTORY_MENU_CLASS)
            )
        ) != 0)
    {
        return handled;
    }
    match button {
        3 | 4 => {
            let mut tab = e.get(this, InventoryMenu::iCurrTab);
            let wheel_open = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_1740,
                crate::interface::hotkeys_wheel::hotkeys_wheel_get_visible(
                    e,
                    crate::word_as(wheel)
                )
            );
            e.vcall(base, 0x14, &args![0x1du32, 0u32]);
            tab = tab.wrapping_add(if button != 4 { 1 } else { -1 });
            if tab > 4 {
                tab = 0;
            }
            if tab < 0 {
                tab = 4;
            }
            e.vcall(base, 0xc, &args![tab.wrapping_add(0x18), 0u32]);
            if wheel_open {
                engine_core::typed_call!(crate::interface::FAMILY, 0x0070_1760, crate::interface::hotkeys_wheel::hotkeys_wheel_set_visible(e, crate::word_as(wheel), true); words wheel, 1u32);
            }
            handled = true;
        }
        0xd => {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_7280,
                crate::interface::interface_manager_p2::interface_manager_play_menu_sound(
                    e,
                    crate::word_as(0x24u32)
                )
            );
            engine_core::typed_call!(crate::interface::FAMILY, 0x0070_4c10, crate::interface::interface_cpp::interface_set_stats_menu_visible(e, 1u8, 0u8); words 1u32, 0u32);
            handled = true;
        }
        0xe => {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_7280,
                crate::interface::interface_manager_p2::interface_manager_play_menu_sound(
                    e,
                    crate::word_as(0x24u32)
                )
            );
            engine_core::typed_call!(crate::interface::FAMILY, 0x0070_4170, crate::interface::interface_cpp::interface_set_map_menu_visible(e, 1u8, 0u8); words 1u32, 0u32);
            handled = true;
        }
        0xf => {
            e.vcall(base, 0xc, &args![0x13u32, 0u32]);
            handled = true;
        }
        0x10 => {
            let button_tile = inventory_tile_at(e, base, 0x4c);
            let enabled = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(button_tile), crate::word_as(0xfafu32)); registers button_tile, 0xfafu32).f64();

            if enabled != e.global::<f64>(INVENTORY_ZERO_DOUBLE) {
                engine_core::typed_call!(crate::interface::FAMILY, 0x0070_1760, crate::interface::hotkeys_wheel::hotkeys_wheel_set_visible(e, crate::word_as(wheel), true); words wheel, 1u32);
                let image = inventory_tile_at(e, base, 0x54);
                inventory_set_trait_from_int(e, image, INVENTORY_TRAIT_VISIBLE, 0);
            }
            handled = true;
        }
        _ => {}
    }
    handled
}

// Typed from 007824e0
pub fn inventory_menu_sort_func(e: &mut Engine, a: u32, b: u32) -> i32 {
    if e.mem.u32(a + 4) == 0 {
        return 1;
    }
    if e.mem.u32(b + 4) == 0 {
        return -1;
    }
    let compare_names = |e: &mut Engine| {
        let second = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_e2d0,
            crate::forms::operations::item_change_get_full_name(
                e,
                crate::word_as(e.mem.u32(b + 4))
            )
        );
        let first = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_e2d0,
            crate::forms::operations::item_change_get_full_name(
                e,
                crate::word_as(e.mem.u32(a + 4))
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_8b20,
            crate::dispatch::forward::forward_strcmp(
                e,
                crate::word_as(first),
                crate::word_as(second)
            )
        )
    };
    if compare_names(e) != 0 {
        return compare_names(e);
    }
    let health_a = e
        .call(ITEM_GET_HEALTH, &args![e.mem.u32(a + 4), 0u32])
        .f64();
    let health_b = e
        .call(ITEM_GET_HEALTH, &args![e.mem.u32(b + 4), 0u32])
        .f64();

    let mut result = if health_b < health_a {
        -1
    } else {
        let health_a = e
            .call(ITEM_GET_HEALTH, &args![e.mem.u32(a + 4), 0u32])
            .f64();
        let health_b = e
            .call(ITEM_GET_HEALTH, &args![e.mem.u32(b + 4), 0u32])
            .f64();

        i32::from(health_b > health_a)
    };
    if result == 0 {
        if engine_core::typed_call!(crate::forms::FAMILY, 0x004b_ddd0, crate::forms::record_streams::item_change_get_worn(e, crate::word_as(e.mem.u32(a + 4)), crate::word_as(0u32)); registers e.mem.u32(a + 4), 0u32)
            .bool()
        {
            result = -1;
        } else if e
            .call(INVENTORY_ITEM_GET_WORN, &args![e.mem.u32(b + 4), 0u32])
            .bool()
        {
            result = 1;
        }
    }
    result
}

// Typed from 00782850
pub fn inventory_menu_init_func(e: &mut Engine, tile: u32, item: u32) {
    if item == 0 {
        return;
    }
    let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item))
        .into_ret()
        .i32();

    let named = e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0
        && e.site(0x0078_2876, &[tile, item, count as u32]).is_some();
    if !named && count > 1 {
        e.with_stack(0x80, |e, buffer| {
            let format = if e.call(ITEM_GET_MOD_SLOTS, &args![item]).bool() {
                MOD_COUNT_FORMAT
            } else {
                INVENTORY_COUNT_FORMAT
            };
            let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item));
            let name = engine_core::typed_call!(crate::forms::FAMILY, 0x004b_e2d0, crate::forms::operations::item_change_get_full_name(e, crate::word_as(item)));
            e.call(SPRINTF_S, &args![buffer, 0x80u32, format, name, count]);
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(INVENTORY_TRAIT_STRING), crate::word_as(buffer), 1u8); words tile, INVENTORY_TRAIT_STRING, buffer, 1u32);
        });
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(0xfaau32),
            crate::word_as(0x1du32)
        )
    );
    let item_type = |e: &mut Engine| {
        let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(object)); registers object).u32()
    };
    if item_type(e) == 0x29 || item_type(e) == 0x18 || item_type(e) == 0x28 {
        let player = e.global::<u32>(INVENTORY_PLAYER);
        let usable = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_7b70,
            crate::ai::playercharacter_p4::fn_00967b70(
                e,
                crate::word_as(player),
                crate::word_as(item)
            )
        );
        let slot = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x007b_5370,
            crate::dispatch::unplaced_a_011::list_tail_item_ptr(e, Ptr::new(tile.wrapping_add(4)))
        );
        let target = e.mem.u32(slot);
        let alpha = if usable { 0xffu32 } else { 0x7f };
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(target),
                crate::word_as(0xfa9u32),
                crate::word_as(alpha)
            )
        );
    }
    let ammo = item_type(e) == 0x29 && {
        let player = e.global::<u32>(INVENTORY_PLAYER);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008a_1710,
            crate::ai::actor_update::current_weapon(e, crate::word_as(player))
        ) != 0
    };
    let flag = if ammo {
        item != 0 && {
            let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
            let player = e.global::<u32>(INVENTORY_PLAYER);
            let weapon = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008a_1710,
                crate::ai::actor_update::current_weapon(e, crate::word_as(player))
            );
            object == e.call(GET_CURRENT_AMMO, &args![weapon, player]).u32()
        }
    } else {
        item != 0 && engine_core::typed_call!(crate::forms::FAMILY, 0x004b_ddd0, crate::forms::record_streams::item_change_get_worn(e, crate::word_as(item), crate::word_as(0u32)); registers item, 0u32).bool()
    };
    set_entry_flag(e, tile, u32::from(flag));
}

// Typed from 00782a90
pub fn inventory_menu_update_inventory_menu(e: &mut Engine) {
    if inventory_me(e) == 0 {
        return;
    }
    let pipboy = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_5990,
        crate::interface::interface_cpp::interface_get_pipboy(e)
    );
    if !(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_4d90,
        crate::ai::movement::byte_at_28(e, crate::word_as(pipboy))
    ) != 0)
    {
        return;
    }
    let player = e.global::<u32>(INVENTORY_PLAYER);
    let changes = e
        .call(INVENTORY_GET_INVENTORY_CHANGES, &args![player])
        .u32();
    e.with_stack(0x40, |e, buffer| {
        write_status_line(e, buffer);
    });
    let language = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(LANGUAGE_SETTING))
    );
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_8b20,
        crate::dispatch::forward::forward_strcmp(
            e,
            crate::word_as(language),
            crate::word_as(LANGUAGE_DEFAULT)
        )
    ) != 0
    {
        relabel(e);
    }
    let tile = inventory_tile_at(e, inventory_me(e), 0x3c);
    inventory_set_trait_from_int(e, tile, INVENTORY_TRAIT_VISIBLE, 0);
    let keyring = e.global::<u32>(HOT_KEY_TRAIT_NAME);
    let tile = typed_call!(
        leaf::FAMILY,
        0x0072_6070,
        leaf::word_at_4(e, inventory_me(e))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(keyring),
            crate::word_as(0u32)
        )
    );
    e.vcall(inventory_me(e), 0x14, &args![0x1du32, 0u32]);
    let updates = inventory_me(e) + ITEM_UPDATE_LIST;
    if !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, updates)) && changes != 0 {
        {
            engine_core::typed_call!(crate::interface::FAMILY, 0x0077_ffd0, crate::interface::menu_navigation::inventory_menu_save_page_state(e); registers );
        };
        e.vcall(inventory_me(e) + INVENTORY_LIST, 0, &args![0u32]);
        let mut node = inventory_me(e) + ITEM_UPDATE_LIST;
        while node != 0 {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if e.mem.u32(slot) == 0 {
                break;
            }
            rebuild_group(e, changes, node);
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        let list = inventory_me(e) + INVENTORY_LIST;
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0073_14c0,
            crate::interface::barter_menu::fn_007314c0(
                e,
                crate::word_as(list),
                0x0078_2850u32,
                crate::word_as(0u32),
                crate::word_as(0x7fff_ffffu32)
            )
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_a670,
            crate::interface::item_list_box::list_box_synchronize(
                e,
                crate::word_as(inventory_me(e) + INVENTORY_LIST)
            )
        );
        let list = inventory_me(e) + INVENTORY_LIST;
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0073_14c0,
            crate::interface::barter_menu::fn_007314c0(
                e,
                crate::word_as(list),
                0x0078_0c00u32,
                crate::word_as(-1i32),
                crate::word_as(0x7fff_ffffu32)
            )
        );
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(
                e,
                crate::word_as(inventory_me(e) + ITEM_UPDATE_LIST)
            )
        );
    } else {
        let list = inventory_me(e) + INVENTORY_LIST;
        let player = e.global::<u32>(INVENTORY_PLAYER);
        engine_core::typed_call!(crate::interface::FAMILY, 0x0071_9ef0, crate::interface::item_list_box::fn_00719ef0(e, crate::word_as(list), crate::word_as(player), 0u32, 0u32, 0x0078_2850u32, 0u8, 0u8); words list, player, 0u32, 0u32, 0x0078_2850u32, 0u32, 0u32);
        let found = changes != 0
            && e.with_stack(4, |e, slot| {
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004c_6ba0,
                    crate::forms::inventory_stacks::find_form_type(
                        e,
                        crate::word_as(changes),
                        crate::word_as(0x2eu32),
                        crate::word_as(slot)
                    )
                ))
                .u32()
                    != 0
            });
        if found {
            let text = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(EXTRA_ENTRY_SETTING))
            );
            let list = inventory_me(e) + INVENTORY_LIST;
            let entry = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_a320,
                crate::interface::item_list_box::list_box_add_item(
                    e,
                    crate::word_as(list),
                    0u32,
                    crate::word_as(text),
                    0u32,
                    engine_core::Ptr::new(0)
                )
            )
            .addr();
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(entry),
                    crate::word_as(0xfaau32),
                    crate::word_as(0x1eu32)
                )
            );
        }
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0073_0bb0,
            crate::interface::barter_menu::list_box_item_change_filter(
                e,
                crate::word_as(inventory_me(e) + INVENTORY_LIST),
                0x0078_2620u32
            )
        );
        let list = inventory_me(e) + INVENTORY_LIST;
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0073_14c0,
            crate::interface::barter_menu::fn_007314c0(
                e,
                crate::word_as(list),
                0x0078_0c00u32,
                crate::word_as(-1i32),
                crate::word_as(0x7fff_ffffu32)
            )
        );
        e.vcall(
            inventory_me(e) + INVENTORY_LIST,
            0x20,
            &args![0x0078_24e0u32],
        );
    }
    {
        let words = engine_core::args![Ptr::<()>::new(inventory_me(e))];
        engine_core::typed_call!(crate::interface::FAMILY, 0x0078_1b10, crate::interface::framed::inventory_menu_clear_current_item(e, crate::word_as(words[0])); registers words[0])
    };
    {
        engine_core::typed_call!(crate::interface::FAMILY, 0x0078_00c0, crate::interface::menu_navigation::inventory_menu_load_page_state(e); registers );
    };
}

// Typed from 007d1360
pub fn object_value_enabled(e: &mut Engine, this: Ptr) -> bool {
    let value = f64::from(e.mem.f32(this.addr() + 0xe18));
    !not_above(value, e.global::<f64>(DOUBLE_ZERO))
}

// Typed from 0083e0c0
pub fn advance_response(e: &mut Engine, this: Ptr) -> bool {
    let first = this.addr().wrapping_add(0xc);
    e.mem.set_u32(this.addr().wrapping_add(0x20), first);
    let node = e.mem.u32(this.addr().wrapping_add(0x20));
    node != 0 && dialog_node_item(e, node) != 0
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0075_7b70, computers_menu_create(u32) -> u32),
        entry!(0x0075_7e30, first_empty_slot(Ptr, Ptr) -> bool),
        entry!(0x0075_7f70, computers_menu_do_click(Ptr, i32, u32)),
        entry!(0x0075_85a0, blink_cursor(Ptr)),
        entry!(0x0075_86e0, list_available_items(Ptr, u8)),
        entry!(0x0075_8ad0, computers_menu_display_intro(Ptr)),
        entry!(0x0075_8d30, computers_menu_finish_intro(Ptr)),
        entry!(0x0075_90c0, show_note_page(Ptr, u32)),
        entry!(
            0x0075_98d0,
            computers_menu_animating_text_manager_update(Ptr)
        ),
        entry!(
            0x0075_9f50,
            computers_menu_animating_text_manager_force_finish(Ptr)
        ),
        entry!(
            0x0075_a3b0,
            list_box_terminal_menu_item_remove_all(Ptr<ListBox>)
        ),
        entry!(
            0x0075_a680,
            list_box_terminal_menu_item_get_highlight_target(Ptr<ListBox>, u32) -> u32
        ),
        entry!(
            0x0075_aa50,
            list_box_terminal_menu_item_synchronize(Ptr<ListBox>)
        ),
        entry!(
            0x0075_b020,
            list_box_terminal_menu_item_num_unfiltered(Ptr<ListBox>) -> i32
        ),
        entry!(0x0075_b310, container_menu_create(u32, i32) -> u32),
        entry!(
            0x0075_b710,
            container_tiles_ready(Ptr<ContainerMenu>) -> bool
        ),
        entry!(0x0075_b750, container_menu_close()),
        entry!(
            0x0075_be80,
            container_menu_do_click(Ptr<ContainerMenu>, i32, u32)
        ),
        entry!(
            0x0075_c280,
            container_menu_update_lists(Ptr<ContainerMenu>, u32)
        ),
        entry!(
            0x0075_cc90,
            container_menu_update_item_in_list(Ptr<ContainerMenu>, u32, u32, u32)
        ),
        entry!(
            0x0075_cd70,
            container_menu_do_enter(Ptr<ContainerMenu>, i32, u32)
        ),
        entry!(0x0075_d160, container_menu_init_func(u32, u32)),
        entry!(
            0x0075_d250,
            container_menu_do_gamepad(Ptr<ContainerMenu>, i32, u32) -> bool
        ),
        entry!(
            0x0075_d6b0,
            container_menu_switch_container(Ptr<ContainerMenu>, u32, u32, i32)
        ),
        entry!(0x0075_da60, container_menu_take_all_fn(u32, u32)),
        entry!(0x0075_dc80, container_menu_item_select_callback(i32)),
        entry!(
            0x0075_e380,
            container_menu_set_filter_mode_title(Ptr<ContainerMenu>, u32)
        ),
        entry!(
            0x0075_e8c0,
            container_menu_set_container_title(Ptr<ContainerMenu>, u32)
        ),
        entry!(
            0x0075_ec60,
            container_menu_play_reactivity_bark(Ptr<ContainerMenu>, u32)
        ),
        entry!(
            0x0075_eea0,
            container_menu_display_container_menu_subtitle(
                Ptr<ContainerMenu>,
                u32,
                u32,
                u32,
                u32,
                u32,
            )
        ),
        entry!(
            0x0076_1900,
            dialog_menu_attach_tile_by_id(Ptr<DialogMenu>, i32, u32)
        ),
        entry!(0x0076_1a20, dialog_menu_create(u32, u32, u32) -> u32),
        entry!(0x0076_20f0, dialog_tiles_ready(Ptr<DialogMenu>) -> bool),
        entry!(0x0076_2160, dialog_menu_close()),
        entry!(0x0076_24f0, dialog_menu_do_click(Ptr<DialogMenu>, i32, u32)),
        entry!(0x0076_2950, dialog_menu_do_idle(Ptr<DialogMenu>)),
        entry!(
            0x0076_2ff0,
            dialog_menu_load_next_screen(Ptr<DialogMenu>, u8) -> u32
        ),
        entry!(0x0076_38b0, dialog_menu_load_topics_list(Ptr<DialogMenu>)),
        entry!(
            0x0076_4430,
            list_box_int_add_item(Ptr<ListBox>, u32, u32, u32, u32) -> u32
        ),
        entry!(0x0076_46d0, list_box_int_remove_all(Ptr<ListBox>)),
        entry!(0x0076_4930, list_box_int_synchronize(Ptr<ListBox>)),
        entry!(
            0x0076_4a70,
            list_box_int_get_highlight_target(Ptr<ListBox>, u32) -> u32
        ),
        entry!(0x0076_4e40, list_box_int_is_enabled(Ptr<ListBox>) -> bool),
        entry!(
            0x0076_4ef0,
            list_box_int_update_highlight_box_pos(Ptr<ListBox>)
        ),
        entry!(
            0x0076_5210,
            list_box_int_set_total_list_height(Ptr<ListBox>)
        ),
        entry!(
            0x0076_5340,
            list_box_int_num_unfiltered(Ptr<ListBox>) -> i32
        ),
        entry!(0x0077_fc10, inventory_menu_create() -> u32),
        entry!(
            0x0077_ff90,
            inventory_tiles_ready(Ptr<InventoryMenu>) -> bool
        ),
        entry!(
            0x0078_0ff0,
            inventory_menu_do_enter(Ptr<InventoryMenu>, i32, u32)
        ),
        entry!(
            0x0078_1680,
            inventory_menu_update_buttons(Ptr<InventoryMenu>)
        ),
        entry!(
            0x0078_1860,
            inventory_menu_is_item_repairable(Ptr<InventoryMenu>, u32) -> bool
        ),
        entry!(0x0078_1ba0, inventory_menu_do_idle(Ptr<InventoryMenu>)),
        entry!(
            0x0078_2190,
            inventory_menu_do_gamepad(Ptr<InventoryMenu>, i32, u32) -> bool
        ),
        entry!(0x0078_24e0, inventory_menu_sort_func(u32, u32) -> i32),
        entry!(0x0078_2850, inventory_menu_init_func(u32, u32)),
        entry!(0x0078_2a90, inventory_menu_update_inventory_menu()),
        entry!(0x007d_1360, object_value_enabled(Ptr) -> bool),
        entry!(0x0083_e0c0, advance_response(Ptr) -> bool),
    ]
}
