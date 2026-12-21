use engine_core::abi::TailWords;
use engine_core::prelude::*;
use engine_core::types::BSSimpleArray;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `StartMenu::UserOption` (Xbox PDB), 0x30 bytes; its base `Option`
    /// fields are those of [`StartMenuOption`].
    pub struct StartMenuUserOption: 0x30 {
        /// `pDisplayText` (Xbox PDB).
        0x04 pDisplayText: u32,
        /// `pfChooseFn` (Xbox PDB).
        0x08 pfChooseFn: u32,
        /// `iModes` (Xbox PDB).
        0x0C iModes: u32,
        /// `pTemplate` (Xbox PDB): `const char*`.
        0x10 pTemplate: u32,
        /// `iVal` (Xbox PDB).
        0x14 iVal: i32,
        /// `iDefaultVal` (Xbox PDB).
        0x18 iDefaultVal: i32,
        /// `eType` (Xbox PDB): 0 and 1 toggles, 2 meter.
        0x1C eType: i32,
        /// `iNumSettings` (Xbox PDB).
        0x20 iNumSettings: u32,
        /// `iArrowSpacing` (Xbox PDB).
        0x24 iArrowSpacing: u32,
        /// `pValueStrings` (Xbox PDB): `const char**`.
        0x28 pValueStrings: u32,
        /// `pfChangeFn` (Xbox PDB).
        0x2C pfChangeFn: u32,
    }
}

layout! {
    /// `StartMenu` (Xbox PDB), 0x1CC bytes on the Xbox; the PC build has two
    /// more words before `ENABLED_TRAIT`. Only the fields used here are
    /// declared; the tiles (`pTiles`, +0x28, one pointer per `TileIndex`)
    /// and the list boxes are read through the offsets below.
    pub struct StartMenu: 0x1d4 {
        /// `uiFlags` (Xbox PDB): the `StartMenu::Flag` bits.
        0x1A8 uiFlags: u32,
        /// `fSaveLoadThreshold` (Xbox PDB).
        0x1AC fSaveLoadThreshold: f32,
        /// `pSaveGame` (Xbox PDB): `BGSSaveLoadFileEntry*`.
        0x1B0 pSaveGame: Ptr,
        /// `pBrightnessOption` (Xbox PDB): `UserOption*`.
        0x1B4 pBrightnessOption: Ptr,
        /// `spAlphaMap` (Xbox PDB): `NiPointer<NiSourceTexture>`.
        0x1B8 spAlphaMap: Ptr,
        /// `pDownloadsOption` (Xbox PDB): `Tile*`.
        0x1BC pDownloadsOption: Ptr,
        /// PC only (not in the Xbox PDB): a selector the key-remap code
        /// compares with 0, 1, 2, 3 and 0xFF.
        0x1C8 field_1c8: i32,
        /// PC only (not in the Xbox PDB): the tile `007d42b0` adds for the
        /// option whose change function is `007d30e0`.
        0x1CC field_1cc: Ptr,
        /// `ENABLED_TRAIT` (Xbox PDB, `const u32`; +0x1C8 there).
        0x1D0 ENABLED_TRAIT: u32,
    }
}

layout! {
    /// `ListBox<T>` / `StartMenu::OptionListBox` (Xbox PDB), 0x30 bytes. The
    /// `BSSimpleList` of items is embedded at +4 (head item +4, next +8).
    pub struct ListBoxLayout: 0x30 {
        /// The embedded list's head item (`m_item`).
        0x04 m_item: Ptr,
        /// The embedded list's next node (`m_pkNext`).
        0x08 m_pkNext: Ptr,
        /// `pContainerRect` (Xbox PDB): `Tile*`.
        0x0C pContainerRect: Ptr,
        /// `pHighlightedItem` (Xbox PDB): `Tile*`.
        0x10 pHighlightedItem: Ptr,
        /// `pScrollBar` (Xbox PDB): `Tile*`.
        0x14 pScrollBar: Ptr,
        /// `pTemplateName` (Xbox PDB): `const char*`.
        0x18 pTemplateName: u32,
        /// `usNextIndex` (Xbox PDB).
        0x1C usNextIndex: u16,
        /// `fTotalListHeight` (Xbox PDB).
        0x20 fTotalListHeight: f32,
        /// `usFlags` (Xbox PDB).
        0x2C usFlags: u16,
    }
}

layout! {
    /// `StartMenu::Option` (Xbox PDB), 0x10 bytes.
    pub struct StartMenuOption: 0x10 {
        /// `pDisplayText` (Xbox PDB): `const char*`.
        0x04 pDisplayText: u32,
        /// `pfChooseFn` (Xbox PDB).
        0x08 pfChooseFn: u32,
        /// `iModes` (Xbox PDB).
        0x0C iModes: u32,
    }
}

// ---- globals ---------------------------------------------------------------

/// `StartMenu::pMe` (Xbox PDB static): the game's start menu.
const START_MENU_INSTANCE: u32 = 0x011d_aac0;
/// The `BSSimpleArray<StartMenu::UserOption*>` of user options
/// (`StartMenu::pUserOptionsA` in the Xbox PDB; the elements have a
/// `UserOption`'s layout: type at +0x1C, change function at +0x2C).
const USER_OPTIONS_ARRAY: u32 = 0x011d_ab50;
/// The `BSSimpleArray<StartMenu::Option*>` of options
/// (`StartMenu::pOptionsA` in the Xbox PDB; `Option`'s layout).
const OPTIONS_ARRAY: u32 = 0x011d_ab88;
/// The save/load manager singleton.
const SAVE_LOAD_MANAGER: u32 = 0x011d_e134;
/// The loading menu singleton (null while it does not exist).
const LOADING_MENU: u32 = 0x011d_a0c0;
/// The object whose `00877720` returns the controls object.
const CONTROLS_OWNER: u32 = 0x011d_ea0c;
/// A pointer to an object with a flags byte at +0x680 (`005a03f0` tests it).
const OBJECT_POINTER_011DEA3C: u32 = 0x011d_ea3c;
/// A `TESGlobal*` (read with the global value getter `00526ac0`).
const TES_GLOBAL_POINTER: u32 = 0x011c_3f3c;
/// The object `00463070`, `00465040`, `004614e0`, `0046fdf0` and `0046fe10`
/// act on (`fallout shared/tesdatahandler.cpp` in the engine map).
const DATA_HANDLER_OBJECT: u32 = 0x011c_3f2c;
/// Tick count at which the save wait ends (`007d5af0`).
const SAVE_WAIT_DEADLINE: u32 = 0x011d_ac68;
/// Tick count before which more key-remap input is ignored (`007d52a0`).
const REMAP_INPUT_DEADLINE: u32 = 0x011d_ac64;
/// A byte `007d5830` clears after it rewrites the seed cell.
const SEED_DIRTY_BYTE: u32 = 0x011a_0294;
/// The `GetTickCount` import slot (called through `[00fdf060]`).
const GET_TICK_COUNT_IMPORT: u32 = 0x00fd_f060;
/// The object `00454af0` reads a byte of.
const FLAG_SETTING_OBJECT: u32 = 0x011d_abb0;
/// The object whose `0043d4d0` returns a pointer to the cell `007d5830` reads
/// and rewrites.
const SEED_CELL_OBJECT: u32 = 0x011d_0c60;

// ---- constants read from the exe -----------------------------------------------

/// `float` every `Fade` call in this unit passes as its rate (`01012054`).
const FADE_TARGET_VALUE: u32 = 0x0101_2054;
/// `double` compared with in the fade and tile code (`01012060`).
const COMPARE_ZERO: u32 = 0x0101_2060;
/// `double` compared with in `007d5830` and `007d61e0` (`0101e568`).
const COMPARE_ONE: u32 = 0x0101_e568;
/// `float` the confirm-dialog fade uses as its rate (`0105559c`).
const FADE_CONFIRM_VALUE: u32 = 0x0105_559c;

// ---- vtables and function pointers ----------------------------------------------

/// Vtable stored by `StartMenu::UserOption`'s constructor (RTTI:
/// `StartMenu::UserOption`).
const USER_OPTION_VTABLE: u32 = 0x0107_704c;
/// Template name of the toggle options (`lb_toggle_template`).
const USER_OPTION_TOGGLE_TEMPLATE: u32 = 0x0107_7034;
/// Template name of the meter options and the plain options
/// (`lb_meter_template`).
const USER_OPTION_METER_TEMPLATE: u32 = 0x0107_6ff8;
/// Change function of the brightness option (`pBrightnessOption`).
const BRIGHTNESS_CHANGE_FN: u32 = 0x007d_19c0;
/// The change functions `007d42b0` guards with the controller query.
const CONTROLLER_OPTION_CHANGE_FN_A: u32 = 0x007d_2fc0;
const CONTROLLER_OPTION_CHANGE_FN_B: u32 = 0x007d_30e0;
/// The change function `007d42b0` greys out while the XUI is up.
const GAMEPAD_OPTION_CHANGE_FN: u32 = 0x007d_13a0;
/// The save/load list's filter (`007d4040`).
const SAVE_LOAD_FILTER_FN: u32 = 0x007d_4040;
/// The per-item initializer (`007d67b0`) the save/load list runs over a range.
const SAVE_LOAD_ITEM_INIT_FN: u32 = 0x007d_67b0;
/// Item refresh callback run over the options list (`007cfe40`).
const OPTION_LIST_REFRESH_FN: u32 = 0x007c_fe40;
/// The message callback `007d5f50` (`FailedSaveCallbackFunction`).
const FAILED_SAVE_CALLBACK: u32 = 0x007d_5f50;
/// `"%s %u/%i %s"`.
const FORMAT_SAVE_COUNT: u32 = 0x0107_6fb0;
/// `"_alpha"`.
const TRAIT_NAME_ALPHA: u32 = 0x0107_702c;
/// `"_current_value"`.
const TRAIT_NAME_CURRENT_VALUE: u32 = 0x0107_02d8;
/// `"_SetInCode "`.
const TRAIT_NAME_SET_IN_CODE: u32 = 0x0107_6fd0;
/// `"_text_offset"`.
const TRAIT_NAME_TEXT_OFFSET: u32 = 0x0107_6fdc;
/// `"_center_x"`.
const TRAIT_NAME_CENTER_X: u32 = 0x0107_6fec;
/// `"_target"`.
const TRAIT_NAME_TARGET: u32 = 0x0107_700c;
/// `"%s %d%s: %s"`.
const FORMAT_LEVEL: u32 = 0x0107_7020;
/// `"%s%s: %s"`.
const FORMAT_TWO_STRINGS: u32 = 0x0107_7014;
/// `"FRENCH"`.
const LANGUAGE_FRENCH: u32 = 0x0101_fd00;
/// An empty string, passed as the last word of the DLC message (`01011584`).
const MESSAGE_FOOTER: u32 = 0x0101_1584;

// ---- trait ids (names unconfirmed) ----------------------------------------------

/// "use the `_alpha` trait" marker `Fade` takes as its trait.
const TRAIT_DEFAULT: u32 = 0x8000_0000;
const TRAIT_0FA1: u32 = 0x0fa1;
const TRAIT_0FA3: u32 = 0x0fa3;
const TRAIT_0FA9: u32 = 0x0fa9;
const TRAIT_0FAF: u32 = 0x0faf;
const TRAIT_0FB0: u32 = 0x0fb0;
const TRAIT_0FB1: u32 = 0x0fb1;
const TRAIT_0FC3: u32 = 0x0fc3;
const TRAIT_0FC4: u32 = 0x0fc4;
const TRAIT_1004: u32 = 0x1004;
const TRAIT_1005: u32 = 0x1005;
const TRAIT_1006: u32 = 0x1006;
const TRAIT_1007: u32 = 0x1007;
const TRAIT_1008: u32 = 0x1008;
/// Defaults-button text of the save/load screen.
const SETTING_011D29E8: u32 = 0x011d_29e8;
/// Text for the list's single tile when `007d3c70` is not in save mode.
const SETTING_011D39F0: u32 = 0x011d_39f0;
/// Parts of the `"%s %u/%i %s"` save-count line (`007d3c70`).
const SETTING_011D25D4: u32 = 0x011d_25d4;
const SETTING_011D2C4C: u32 = 0x011d_2c4c;
/// Confirm-dialog question in delete mode (`007d40a0`).
const SETTING_011D4FB4: u32 = 0x011d_4fb4;
/// Confirm-dialog question in save mode (`007d40a0`).
const SETTING_011D3294: u32 = 0x011d_3294;
/// Confirm-dialog question otherwise (`007d40a0`).
const SETTING_011D3F28: u32 = 0x011d_3f28;
/// Defaults-button text of the options screen (`007d42b0`).
const SETTING_011D42F4: u32 = 0x011d_42f4;
/// Text of a corrupt save in the info panel.
const SETTING_011D1F14: u32 = 0x011d_1f14;
/// The setting `007d4df0` compares with `"FRENCH"`.
const SETTING_011C3CB4: u32 = 0x011c_3cb4;
/// Parts of the info panel lines (`007d4df0`).
const SETTING_011D3B2C: u32 = 0x011d_3b2c;
const SETTING_011D3954: u32 = 0x011d_3954;
const SETTING_011D21B4: u32 = 0x011d_21b4;
/// The text the message boxes pass (as their ninth word) next to the icon.
const MESSAGE_ICON_SETTING: u32 = 0x011d_38b8;
/// Remap failure message (`007d52a0`).
const SETTING_011D4750: u32 = 0x011d_4750;
/// Stick-moved message (`007d52a0`).
const SETTING_011D3108: u32 = 0x011d_3108;
/// DLC message while the DLC menu is missing (`007d5830`).
const SETTING_011D3E2C: u32 = 0x011d_3e2c;
/// DLC-corrupt message (`007d5830`).
const SETTING_011D2F7C: u32 = 0x011d_2f7c;
/// Save-failed message (`007d5af0`).
const SETTING_011D4420: u32 = 0x011d_4420;
/// Table of four game-setting pointers indexed by `field_1c8`.
const REMAP_PROMPT_TABLE: u32 = 0x011d_5730;
/// `StartMenu::Close(flag)` (cdecl, name from the engine map).
const START_MENU_CLOSE: u32 = 0x007c_e7a0;
/// `StartMenu::WaitingForControlRemapButtonPress` (name from the engine map).
const WAITING_FOR_REMAP_PRESS: u32 = 0x007c_e8f0;
/// Unnamed startmenu.cpp function called by `007d52a0` (no arguments but
/// `this`).
const FN_007D01B0: u32 = 0x007d_01b0;
/// `StartMenu::IdleTimer` singleton accessor (`007cb710`).
const IDLE_TIMER_GET: u32 = 0x007c_b710;
/// Resets a `StartMenu::IdleTimer` (`007cf5c0`).
const IDLE_TIMER_RESET: u32 = 0x007c_f5c0;
/// `StartMenu::Option::Option(this, text, choose function, modes)`
/// (`007ce620`).
const OPTION_CONSTRUCT: u32 = 0x007c_e620;
/// `(option, modes) -> bool`: `option.iModes & modes != 0` (`007cc5d0`).
const OPTION_MATCHES_MODES: u32 = 0x007c_c5d0;

// ListBox<StartMenu::Option*> and ListBox<BGSSaveLoadFileEntry*> functions.
const OPTION_LIST_SET_ENABLED: u32 = 0x007d_74f0;
const OPTION_LIST_DESELECT_ALL: u32 = 0x007d_7b50;
const SAVE_LOAD_LIST_SET_ENABLED: u32 = 0x007d_8810;
const SAVE_LOAD_LIST_IS_ENABLED: u32 = 0x007d_88a0;
const SAVE_LOAD_LIST_DESELECT_ALL: u32 = 0x007d_8da0;
const SAVE_LOAD_LIST_SET_SELECTION: u32 = 0x007d_8d60;
const SAVE_LOAD_LIST_FILTER: u32 = 0x007d_8450;
/// `(list, index, 0) -> data` (`007d86c0`).
const LIST_DATA_AT: u32 = 0x007d_86c0;
/// `(list, index, 0)` (`007d80f0`).
const LIST_REMOVE_AT: u32 = 0x007d_80f0;
/// `(list) -> item count` (`007d87b0`).
const LIST_ITEM_COUNT: u32 = 0x007d_87b0;
/// `(list)`: `GetTileAt(0, 0)` through the vtable (`007d6e90`).
const LIST_FIRST_TILE: u32 = 0x007d_6e90;
/// `(list) -> count` of the embedded list (`00726c40`).
const LIST_COUNT: u32 = 0x0072_6c40;
/// `(list) -> bool`: the list has a container tile that passes `00a040a0`
/// (`007d7630`).
const LIST_CONTAINER_VALID: u32 = 0x007d_7630;
/// `(list) -> pScrollBar` (`00825c00`).
const LIST_SCROLL_BAR: u32 = 0x0082_5c00;
/// `(list) -> data of the highlighted item` (`007a1910`).
const LIST_SELECTED_DATA: u32 = 0x007a_1910;
/// `(list, function, start, end)`: runs `function` over the items from
/// `start` to `end` (`007314c0`).
const LIST_FOR_RANGE: u32 = 0x0073_14c0;
/// `(list, node) -> node ? [node] : 0` (`007b52d0`).
const LIST_NEXT_NODE: u32 = 0x007b_52d0;
/// `(list, node) -> &item` (`006317a0`, node + 8).
const LIST_NODE_ITEM_SLOT: u32 = 0x0063_17a0;
/// `(list) -> [list] + 8` (`0073ac90`).
const LIST_HEAD_ITEM_SLOT: u32 = 0x0073_ac90;

// Tiles.
/// `Tile::GetChildByID(tile, id)` (name from the engine map).
const TILE_GET_CHILD_BY_ID: u32 = 0x00a0_3eb0;
/// `Tile::Value::SetFloat(value, float, notify)` (name from the engine map).
const TILE_VALUE_SET_FLOAT: u32 = 0x00a0_a270;
/// `BGSSaveLoadFileEntry::IsAutosave` (name from the engine map).
const FILE_ENTRY_IS_AUTOSAVE: u32 = 0x0084_6af0;
/// `(entry) -> bool`: asks the save/load manager about the entry's file name
/// (`00851b00`); unnamed.
const FILE_ENTRY_NAME_TEST_B10: u32 = 0x0084_6b10;
/// `BGSSaveLoadFileEntry::IsCorrupt` (name from the engine map).
const FILE_ENTRY_IS_CORRUPT: u32 = 0x0084_6b30;
/// `BGSSaveLoadFileEntry::SaveGame` (name from the engine map).
const FILE_ENTRY_SAVE_GAME: u32 = 0x0084_6710;
/// Loads the entry's data, returns `pPlayerName` (+0x0C, `0075f8c0`).
const FILE_ENTRY_PLAYER_NAME: u32 = 0x0075_f8c0;
/// Returns the address `entry + 0x3C` (`pcLanguage`, `005a8080`).
const FILE_ENTRY_LANGUAGE: u32 = 0x005a_8080;
/// `BGSSaveLoadManager::SaveGame` (name from the engine map).
const SAVE_LOAD_MANAGER_SAVE_GAME: u32 = 0x0085_03b0;

// Controls (roles read from the decompiled bodies; unconfirmed).
/// Keyboard key state query `(controls, key, mode)` (`00a24180`).
const KEY_STATE: u32 = 0x00a2_4180;
/// Binds an input to an action `(controls, action, device, input) -> bool`
/// (`00a24fc0`).
const BIND_INPUT: u32 = 0x00a2_4fc0;
/// Clears an action's binding `(controls, action, device, 0xFF)`
/// (`00a25180`).
const CLEAR_BINDING: u32 = 0x00a2_5180;
/// "Cancel" query `(controls, 0x1C, 1)` (`00a24660`).
const BINDING_CANCEL: u32 = 0x00a2_4660;
/// Mouse button count (`00a23a30`).
const MOUSE_BUTTON_COUNT: u32 = 0x00a2_3a30;
/// Mouse button state `(controls, button, mode)` (`00a23a50`).
const MOUSE_BUTTON_STATE: u32 = 0x00a2_3a50;
/// Gamepad button count `(controls, pad)` (`00a236b0`).
const GAMEPAD_BUTTON_COUNT: u32 = 0x00a2_36b0;
/// Gamepad button state `(controls, pad, button, mode)` (`00a234c0`).
const GAMEPAD_BUTTON_STATE: u32 = 0x00a2_34c0;
/// Gamepad axis count `(controls, pad)` (`00a236d0`).
const GAMEPAD_AXIS_COUNT: u32 = 0x00a2_36d0;
/// Gamepad axis source `(controls, pad, axis)` (`00a235f0`).
const GAMEPAD_AXIS_SOURCE: u32 = 0x00a2_35f0;
/// Gamepad axis value `(controls, pad, axis)` (`00a23390`).
const GAMEPAD_AXIS_VALUE: u32 = 0x00a2_3390;
/// `abs`-like wrapper (`0072fa60`, cdecl): calls `00ec7d40`.
const ABSOLUTE_VALUE: u32 = 0x0072_fa60;
/// Windows import thunk `009f996e` (jumps through the import slot
/// `00fdf394`); called with `(0, &16-byte buffer)` and 0 means success. The
/// shape matches `XInputGetState`; unconfirmed.
const CONTROLLER_STATE_IMPORT: u32 = 0x009f_996e;
/// `(object, mask) -> bool`: `byte [object + 0x680] & mask` (`005a03f0`).
const OBJECT_FLAG_BYTE_TEST: u32 = 0x005a_03f0;
/// `(tile menu) -> state` (`0059bb30`).
const DLC_ENUMERATION_STATE: u32 = 0x0059_bb30;
const DLC_FINISH: u32 = 0x00af_59f0;
const DATA_HANDLER_COUNT: u32 = 0x0046_fe10;
/// Returns a pointer to the int cell of the object it is called on
/// (`0043d4d0`).
const SEED_CELL: u32 = 0x0043_d4d0;
/// `max(a, b)` of two ints (`00647b70`, cdecl).
const MAX_INT: u32 = 0x0064_7b70;
/// `min(a, b)` of two ints (`004a8f20`, cdecl).
const MIN_INT: u32 = 0x004a_8f20;
/// `max(a, b)` of two floats, result in `ST0` (`00404010`, cdecl).
const FLOAT_MAX: u32 = 0x0040_4010;
/// `(object) -> bool`: a flags byte test (`00454af0`).
const FLAG_SETTING_BYTE: u32 = 0x0045_4af0;
/// `(loading menu)` (`0078aa90`).
const LOADING_MENU_FN_078AA90: u32 = 0x0078_aa90;
/// `(flag)` (cdecl, `0078d2d0`).
const FN_0078D2D0: u32 = 0x0078_d2d0;
/// `XUserInterface::XUIIsUp` (name from the engine map).
const XUI_IS_UP: u32 = 0x0070_edf0;

/// The save/load list box inside the start menu (`lbSaveLoad`).
const LIST_SAVE_LOAD: u32 = 0x174;
/// `lbMain` (Xbox PDB).
const LIST_MAIN: u32 = 0x84;
/// `lbConfirm` (Xbox PDB).
const LIST_CONFIRM: u32 = 0xE4;
/// `lbOptions` (Xbox PDB).
const LIST_OPTIONS: u32 = 0x114;

/// `StartMenu::pTiles` (Xbox PDB) starts at +0x28; the tile for a
/// `TileIndex` is at `0x28 + 4 * index`.
const TILES: u32 = 0x28;
// `StartMenu::TileIndex` (Xbox PDB) values used here.
const TILE_MAIN_CONTAINER: u32 = 0;
const TILE_OPTIONS_CONTAINER: u32 = 2;
const TILE_MAIN_TITLE: u32 = 3;
const TILE_DEFAULTS_BUTTON: u32 = 4;
const TILE_BACK_BUTTON: u32 = 5;
const TILE_SAVE_LOAD_CONTAINER: u32 = 6;
const TILE_CONFIRM_QUESTION: u32 = 8;
const TILE_SCREENSHOT: u32 = 11;
const TILE_PLAYER_NAME: u32 = 12;
const TILE_DEVICE_BUTTON: u32 = 15;
const TILE_CONTROLS_HEADER: u32 = 16;
const TILE_PLAYER_LEVEL: u32 = 18;
const TILE_PLAY_TIME: u32 = 19;
const TILE_SAVE_VERSION: u32 = 22;

// `StartMenu::Flag` (Xbox PDB) values used here.
const FLAG_INGAME: u32 = 0x1;
const FLAG_OPTIONS_DIRTY: u32 = 0x2;
const FLAG_SAVE_MODE: u32 = 0x8;
const FLAG_FADE_IN: u32 = 0x10;
const FLAG_SAVE_OPTIONS: u32 = 0x20;
const FLAG_NEW_DLC_INSTALLED: u32 = 0x100;
const FLAG_DLC_WAIT_MESSAGE: u32 = 0x400;
const FLAG_ACTION_MAPPING: u32 = 0x1000;
const FLAG_DELETE_MODE: u32 = 0x2000;
const FLAG_SAVE_WAIT_MESSAGE: u32 = 0x4000;
const FLAG_SAVE_WAIT_SAVING: u32 = 0x8000;
const FLAG_SAVELOAD_BACKOUT: u32 = 0x4_0000;
const FLAG_IIS_PREFADE: u32 = 0x8_0000;
const FLAG_LOADING_SAVEGAMES: u32 = 0x10_0000;
const FLAG_DLC_CORRUPT_MESSAGE: u32 = 0x100_0000;
const FLAG_MEM_CARD_REMOVED: u32 = 0x800_0000;
const FLAG_SAVE_SAVING: u32 = 0x1000_0000;

// ---- callees ------------------------------------------------------------------

/// `(menu, mask) -> bool`: `uiFlags & mask != 0` (`[+0x1A8]`, decompiled).
const MENU_GET_FLAG: u32 = 0x004a_4080;
/// `(menu, mask, on)`: sets or clears the `mask` bits of `uiFlags`.
const MENU_SET_FLAG: u32 = 0x0075_f6f0;
/// `(tile, trait, text, notify)`: sets a string value under the tile lock
/// (calls `Tile::Value::SetString`, decompiled).
const TILE_SET_STRING: u32 = 0x00a0_1350;
/// `(tile, trait, value, notify)`: sets a float value under the tile lock
/// (calls `Tile::Value::SetFloat`, decompiled).
const TILE_SET_FLOAT: u32 = 0x00a0_12d0;
/// `(tile, trait, int)`: the same with `(float) int` and notify set.
const TILE_SET_INT: u32 = 0x0070_0320;
/// `(tile, trait) -> float` in `ST0`: the tile's value for the trait, 0
/// when it has none (`Tile::GetValue` then `[value + 8]`, decompiled).
const TILE_GET_FLOAT: u32 = 0x00a0_11b0;
/// `Tile::Poke(tile, trait, value)` (name from the engine map).
const TILE_POKE: u32 = 0x00a0_1290;
/// `Tile::AddUserTrait(name, id) -> trait id` (name from the engine map).
const TILE_ADD_USER_TRAIT: u32 = 0x00a0_0940;
/// `Tile::GetValue(tile, trait)` (name from the engine map): the value
/// record or null.
const TILE_GET_VALUE: u32 = 0x00a0_0f30;
/// `Tile::GetValueQ(tile, trait)` (name from the engine map).
const TILE_GET_VALUE_Q: u32 = 0x00a0_0e90;
/// `Tile::Value::ClearActions(value)` (name from the engine map).
const TILE_VALUE_CLEAR_ACTIONS: u32 = 0x00a0_9200;
/// `Tile::GetMenu(tile)` (name from the engine map).
const TILE_GET_MENU: u32 = 0x00a0_3c90;
/// `Tile::AddNeedsUpdate(tile, flags)` (name from the engine map).
const TILE_ADD_NEEDS_UPDATE: u32 = 0x00a0_7530;
/// `Tile::UpdateTile(tile, flag)` (name from the engine map).
const TILE_UPDATE_TILE: u32 = 0x00a0_4640;
/// `Tile::HasFadeControl(tile, trait) -> bool` (name from the engine map).
const TILE_HAS_FADE_CONTROL: u32 = 0x00a0_7ed0;
/// `Tile::GetFadeFinished(tile, trait) -> bool` (name from the engine map).
const TILE_GET_FADE_FINISHED: u32 = 0x00a0_7fc0;
/// `Tile::GetMenuByClass(class) -> Menu*` (cdecl, name from the engine map).
const TILE_GET_MENU_BY_CLASS: u32 = 0x00a0_9030;
/// `(tile, trait, int)` (`fallout/interface/interfacemanager.cpp`): sets a
/// whole-number value.
const TILE_SET_INTEGER_VALUE: u32 = 0x0071_5c60;
/// `(tile, string)` (`fallout/interface/interface.cpp`).
const TILE_SET_TEXT_SOURCE: u32 = 0x0070_7e10;
/// `(tile)`: the sum of trait 0xFA1 over the tile and the chain of next
/// siblings that have trait 0xFA8 set (`00a013d0`, decompiled).
const TILE_CHAIN_SUM_FA1: u32 = 0x00a0_13d0;
/// Same for trait 0xFA2 (`00a01440`, decompiled).
const TILE_CHAIN_SUM_FA2: u32 = 0x00a0_1440;
/// `InterfaceManager::SetCurrentFocusTarget(manager, tile, trait, flag)`
/// (name from the engine map).
const SET_CURRENT_FOCUS_TARGET: u32 = 0x0071_5860;
/// Returns the interface manager singleton (`[011d8a80]`).
const INTERFACE_MANAGER: u32 = 0x004b_7210;
/// `bool` (`004b71d0`): a byte flag is set and `004b9930` holds on the
/// object at `011d8c4c`.
const INTERFACE_ACTIVE: u32 = 0x004b_71d0;
/// The interface's message box (`fallout/interface/interface.cpp`): cdecl,
/// the first word is the text, the number of words varies with the call.
const SHOW_MESSAGE: u32 = 0x0070_3e80;
/// `Interface::IsConsoleVisible` (name from the engine map).
const IS_CONSOLE_VISIBLE: u32 = 0x0070_3d50;
/// `InterfaceManager::PlayMenuSound(id)` (cdecl, name from the engine map).
const PLAY_MENU_SOUND: u32 = 0x0071_7280;
/// Static, no arguments: returns a float in `ST0` (`007177c0`).
const INTERFACE_UNIT_SIZE: u32 = 0x0071_77c0;
/// `(setting) -> text`: 0 for null, else `[setting + 4]` (`00403df0`,
/// decompiled). The settings the menu passes are game-setting objects.
const SETTING_STRING: u32 = 0x0040_3df0;
/// Same body as [`SETTING_STRING`] (`004c69f0`).
const SETTING_STRING_ALT: u32 = 0x004c_69f0;
/// String constructor on an 8-byte object (`004037b0`).
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
/// String destructor (`004037d0`).
const STRING_DESTRUCT: u32 = 0x0040_37d0;
/// `(string object, format, ...)` (`00406f60`, cdecl): formats into the
/// string object.
const STRING_FORMAT: u32 = 0x0040_6f60;
/// `sprintf_s(buffer, size, format, ...)` (`00406d00`, cdecl).
const SPRINTF_S: u32 = 0x0040_6d00;
/// `(a, b) -> int` string comparison (`00408b20`, cdecl).
const STRING_COMPARE: u32 = 0x0040_8b20;
/// `operator new(size)` (`00401000`, cdecl).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `_ftol2_sse` (`00ec62c0`): the `f64` is the `ST0` value.
const FTOL: u32 = 0x00ec_62c0;
/// `TESGlobal` value getter (`00526ac0`, returns the `float` in `ST0`).
const TES_GLOBAL_GET_VALUE: u32 = 0x0052_6ac0;
/// `GetTickCount` wrapper (`00457fe0`).
const TICK_COUNT: u32 = 0x0045_7fe0;
/// Called on `[011dea0c]` it returns the controls object (`00877720`, named
/// `Controls::GetInstance` by the decompiler).
const CONTROLS_GET: u32 = 0x0087_7720;

// ---- small helpers over the game's calls ---------------------------------------

/// `StartMenu::pMe` as a typed pointer (null before the menu exists).
fn instance(e: &Engine) -> Ptr<StartMenu> {
    Ptr::new(e.global::<u32>(START_MENU_INSTANCE))
}

fn get_flag(e: &mut Engine, menu: Ptr<StartMenu>, mask: u32) -> bool {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4080,
        crate::cell_refs::methods::get_offset_2(e, crate::word_as(menu), crate::word_as(mask))
    )
    .into_ret()
    .bool()
}

fn set_flag(e: &mut Engine, menu: Ptr<StartMenu>, mask: u32, on: bool) {
    typed_call!(
        crate::interface::FAMILY,
        0x0075_f6f0,
        crate::interface::methods::creditsmenu_set_step(
            e,
            crate::word_as(menu),
            crate::word_as(mask),
            crate::word_as(on)
        )
    );
}

fn set_int(e: &mut Engine, tile: Ptr, trait_id: u32, value: i32) {
    typed_call!(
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

fn set_float(e: &mut Engine, tile: Ptr, trait_id: u32, value: f32, notify: bool) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(tile),
            crate::word_as(trait_id),
            crate::word_as(value),
            crate::word_as(notify)
        )
    );
}

fn set_string(e: &mut Engine, tile: Ptr, trait_id: u32, text: u32, notify: bool) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(tile),
            crate::word_as(trait_id),
            crate::word_as(text),
            crate::word_as(notify)
        )
    );
}

/// The tile's value for a trait as the `ST0` value the getter returns.
fn tile_value(e: &mut Engine, tile: Ptr, trait_id: u32) -> f64 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(trait_id))
    )
    .into_ret()
    .f64()
}

/// The text of the game setting object at `setting`.
fn setting_text(e: &mut Engine, setting: u32) -> u32 {
    typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(setting))
    )
    .into_ret()
    .u32()
}

/// `Tile::AddUserTrait(name, -1)`: the trait id for a trait name.
fn user_trait(e: &mut Engine, name: u32) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_0940,
        crate::dispatch::tile_graph::add_user_trait(e, crate::word_as(name), crate::word_as(-1i32))
    )
    .into_ret()
    .u32()
}

/// The menu's tile for a `TileIndex` (`pTiles[index]`).
fn tile_of(e: &Engine, menu: Ptr<StartMenu>, index: u32) -> Ptr {
    Ptr::new(e.mem.u32(menu.addr() + TILES + 4 * index))
}

/// A list box embedded in the menu.
fn list_at(menu: Ptr<StartMenu>, offset: u32) -> Ptr<ListBoxLayout> {
    menu.byte_add(offset).cast()
}

/// `_ftol2_sse`: the integer the game truncates a value to.
fn float_to_int(e: &mut Engine, value: f64) -> i32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    )
    .into_ret()
    .i32()
}

fn array_count(e: &mut Engine, array: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
}

/// `array[index]` of a `BSSimpleArray` of pointers: `00877a30` returns the
/// element's address, the code then reads the pointer.
fn array_item(e: &mut Engine, array: u32, index: u32) -> u32 {
    let slot = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, array, index)
    );
    e.mem.u32(slot)
}

/// The controls object (`[011dea0c]` through `00877720`).
fn controls(e: &mut Engine) -> u32 {
    let owner = e.global::<u32>(CONTROLS_OWNER);
    typed_call!(
        crate::game_update::FAMILY,
        0x0087_7720,
        crate::game_update::readers::controls(e, crate::word_as(owner))
    )
    .into_ret()
    .u32()
}

/// A list box's virtual `GetTileAt(index, 0)` (slot +0x14).
fn list_tile_at(e: &mut Engine, list: Ptr<ListBoxLayout>, index: i32) -> u32 {
    e.vcall(list.addr(), 0x14, &args![index, 0u32]).u32()
}

/// A list box's virtual `GetHighlightedItem()` (slot +4).
fn list_highlighted(e: &mut Engine, list: Ptr<ListBoxLayout>) -> u32 {
    e.vcall(list.addr(), 0x04, &[]).u32()
}

// Typed from 007d3aa0
/// Calls the change function (`pfChangeFn`, +0x2C) of every user option, with
/// `FLAG_SAVE_OPTIONS` cleared meanwhile and set again afterwards, and
/// remembers in `pBrightnessOption` the option whose change function is
/// `007d19c0`.
///
/// The change function is called with the option as its only argument; the
/// array element is fetched again for every use, as the code does.
pub fn fn_007d3aa0(e: &mut Engine, this: Ptr<StartMenu>) {
    set_flag(e, this, FLAG_SAVE_OPTIONS, false);
    let mut index = 0;
    while index < array_count(e, USER_OPTIONS_ARRAY) {
        let option = Ptr::<StartMenuUserOption>::new(array_item(e, USER_OPTIONS_ARRAY, index));
        if e.get(option, StartMenuUserOption::pfChangeFn) != 0 {
            let argument = array_item(e, USER_OPTIONS_ARRAY, index);
            let callee = Ptr::<StartMenuUserOption>::new(array_item(e, USER_OPTIONS_ARRAY, index));
            let change_fn = e.get(callee, StartMenuUserOption::pfChangeFn);
            e.call(change_fn, &args![argument]);
        }
        let option = Ptr::<StartMenuUserOption>::new(array_item(e, USER_OPTIONS_ARRAY, index));
        if e.get(option, StartMenuUserOption::pfChangeFn) == BRIGHTNESS_CHANGE_FN {
            let brightness = array_item(e, USER_OPTIONS_ARRAY, index);
            e.set(this, StartMenu::pBrightnessOption, Ptr::new(brightness));
        }
        index += 1;
    }
    set_flag(e, this, FLAG_SAVE_OPTIONS, true);
}

// Typed from 007d3c70
/// `StartMenu::FinishPrepSaveLoad` (Xbox PDB): prepares the save/load list
/// once its entries are loaded. Drops the autosave entries (and, in save mode,
/// the ones the user cannot overwrite) from the list, shows the entry count
/// as `"%s %u/%i %s"` in the title tile, re-filters the list, sets the
/// "initial focus" traits, and fades the container in (or marks the back
/// button when the list is still being loaded).
///
/// Translation incomplete: 007d3c70 - the /GS stack-cookie check at the end
/// (for the 64-byte count buffer) is not translated.
pub fn start_menu_finish_prep_save_load(e: &mut Engine, this: Ptr<StartMenu>) {
    let list = list_at(this, LIST_SAVE_LOAD);
    let enabled_trait = e.get(this, StartMenu::ENABLED_TRAIT);
    let mut count: u32;
    if get_flag(e, this, FLAG_SAVE_MODE) {
        count = typed_call!(
            crate::interface::FAMILY,
            0x0072_6c40,
            crate::interface::small_units::fn_00726c40(e, crate::word_as(list))
        )
        .into_ret()
        .u32();
        if count > 0 {
            let tile = typed_call!(
                crate::dispatch::FAMILY,
                0x007d_6e90,
                crate::dispatch::unplaced_a_011::vcall_slot_14_zero_zero(e, crate::word_as(list))
            )
            .into_ret()
            .ptr::<()>();
            set_int(e, tile, enabled_trait, 1);
        }
        let mut index = typed_call!(
            crate::interface::FAMILY,
            0x0072_6c40,
            crate::interface::small_units::fn_00726c40(e, crate::word_as(list))
        )
        .into_ret()
        .i32()
        .wrapping_sub(1);
        while index >= 0 {
            let tile = list_tile_at(e, list, index);
            let entry = typed_call!(
                crate::interface::FAMILY,
                0x007d_86c0,
                crate::interface::methods::startmenu_query_file_entry_list_get_at(
                    e,
                    crate::word_as(list),
                    crate::word_as(index),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            if tile != 0 && entry != 0 {
                // The exe tests the name only when the entry is not an autosave.
                if typed_call!(
                    crate::save::FAMILY,
                    0x0084_6af0,
                    crate::save::save_file::is_autosave(e, crate::word_as(entry))
                )
                .into_ret()
                .bool()
                    || typed_call!(
                        crate::save::FAMILY,
                        0x0084_6b10,
                        crate::save::save_file::fn_00846b10(e, crate::word_as(entry))
                    )
                    .into_ret()
                    .bool()
                {
                    engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x007d_80f0,
                        crate::interface::menu_lists::remove_file_at(
                            e,
                            crate::word_as(list),
                            crate::word_as(index),
                            crate::word_as(0u32)
                        )
                    );
                    count = count.wrapping_sub(1);
                }
            }
            index -= 1;
        }
        if count >= 1000 {
            let tile = typed_call!(
                crate::dispatch::FAMILY,
                0x007d_6e90,
                crate::dispatch::unplaced_a_011::vcall_slot_14_zero_zero(e, crate::word_as(list))
            )
            .into_ret()
            .ptr::<()>();
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_7530,
                crate::dispatch::tile_graph::add_needs_update(
                    e,
                    crate::word_as(tile),
                    crate::word_as(8u32)
                )
            );
            let second = list_tile_at(e, list, 1);
            e.vcall(list.addr(), 0x00, &args![second]);
            e.vcall(list.addr(), 0x10, &[]);
        }
        if count != 0 {
            let suffix = setting_text(e, SETTING_011D25D4);
            let prefix = setting_text(e, SETTING_011D2C4C);
            e.with_stack(0x40, |e, buffer| {
                e.call(
                    SPRINTF_S,
                    &args![
                        buffer,
                        0x40u32,
                        FORMAT_SAVE_COUNT,
                        prefix,
                        count.wrapping_sub(1),
                        1000u32,
                        suffix
                    ],
                );
                let tile = typed_call!(
                    crate::dispatch::FAMILY,
                    0x007d_6e90,
                    crate::dispatch::unplaced_a_011::vcall_slot_14_zero_zero(
                        e,
                        crate::word_as(list)
                    )
                )
                .into_ret()
                .ptr::<()>();
                set_string(e, tile, TRAIT_0FC4, buffer.addr(), true);
            });
        }
    } else if typed_call!(
        crate::dispatch::FAMILY,
        0x007d_6e90,
        crate::dispatch::unplaced_a_011::vcall_slot_14_zero_zero(e, crate::word_as(list))
    )
    .into_ret()
    .u32()
        != 0
    {
        let text = setting_text(e, SETTING_011D39F0);
        let tile = typed_call!(
            crate::dispatch::FAMILY,
            0x007d_6e90,
            crate::dispatch::unplaced_a_011::vcall_slot_14_zero_zero(e, crate::word_as(list))
        )
        .into_ret()
        .ptr::<()>();
        set_string(e, tile, TRAIT_0FC4, text, true);
        let tile = typed_call!(
            crate::dispatch::FAMILY,
            0x007d_6e90,
            crate::dispatch::unplaced_a_011::vcall_slot_14_zero_zero(e, crate::word_as(list))
        )
        .into_ret()
        .ptr::<()>();
        set_int(e, tile, enabled_trait, 0);
    }
    typed_call!(
        crate::interface::FAMILY,
        0x007d_8810,
        crate::interface::menu_lists::file_entry_set_enabled(
            e,
            crate::word_as(list),
            crate::word_as(true)
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x007d_8da0,
        crate::interface::menu_lists::file_entry_deselect_all(
            e,
            crate::word_as(list),
            crate::word_as(true)
        )
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_8450,
        crate::interface::menu_lists::filter_files(
            e,
            crate::word_as(list),
            crate::word_as(SAVE_LOAD_FILTER_FN)
        )
    );
    if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    ) {
        let tile = typed_call!(
            crate::dispatch::FAMILY,
            0x007d_6e90,
            crate::dispatch::unplaced_a_011::vcall_slot_14_zero_zero(e, crate::word_as(list))
        )
        .into_ret()
        .ptr::<()>();
        let manager = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::platform_swap_word(e)
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0071_5860,
            crate::interface::interface_manager::interface_manager_set_current_focus_target(
                e,
                crate::word_as(manager),
                crate::word_as(tile),
                crate::word_as(TRAIT_0FC3),
                crate::word_as(true)
            )
        );
        let current_value = user_trait(e, TRAIT_NAME_CURRENT_VALUE);
        let scroll_bar = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(list))
        )
        .into_ret()
        .ptr::<()>();
        set_float(e, scroll_bar, current_value, 0.0, false);
        let set_in_code = user_trait(e, TRAIT_NAME_SET_IN_CODE);
        let scroll_bar = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(list))
        )
        .into_ret()
        .ptr::<()>();
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1290,
            crate::dispatch::tile::poke(
                e,
                crate::word_as(scroll_bar),
                crate::word_as(set_in_code),
                crate::word_as(1.0f32)
            )
        );
    }
    e.set(this, StartMenu::fSaveLoadThreshold, 0.0);
    let item_count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_87b0,
        crate::interface::menu_lists::file_visible_rows(e, crate::word_as(list))
    ))
    .u32();
    typed_call!(
        crate::interface::FAMILY,
        0x0073_14c0,
        crate::interface::barter_menu::fn_007314c0(
            e,
            crate::word_as(list),
            crate::word_as(SAVE_LOAD_ITEM_INIT_FN),
            crate::word_as(0u32),
            crate::word_as(item_count)
        )
    );
    let container = tile_of(e, this, TILE_SAVE_LOAD_CONTAINER);
    set_int(e, container, TRAIT_1004, 1);
    if get_flag(e, this, FLAG_LOADING_SAVEGAMES) {
        let back_button = tile_of(e, this, TILE_BACK_BUTTON);
        set_int(e, back_button, TRAIT_0FAF, 1);
    } else {
        let fade_value = e.global::<f32>(FADE_TARGET_VALUE);
        e.inline_helper().call(
            0x007d_61e0,
            &engine_core::args![
                this,
                TILE_SAVE_LOAD_CONTAINER,
                true,
                TRAIT_DEFAULT,
                fade_value
            ],
        );
        e.inline_helper().call(
            0x007d_61e0,
            &engine_core::args![this, TILE_BACK_BUTTON, true, TRAIT_DEFAULT, fade_value],
        );
        let text = setting_text(e, SETTING_011D29E8);
        let defaults_button = tile_of(e, this, TILE_DEFAULTS_BUTTON);
        set_string(e, defaults_button, TRAIT_0FC4, text, true);
    }
}

// Typed from 007d40a0
/// Opens the confirm dialog for the highlighted save/load entry: picks the
/// question text (delete mode, save mode, otherwise load, with the
/// "in game" button layout when `FLAG_INGAME` is set), selects the entry,
/// disables the list, shows the question, and opens the dialog with
/// `007d4950`; its two offsets are built from the highlighted tile's 0xFB0
/// value and 0xFA2 sum, the container and question tiles' 0xFA1 and 0xFB1
/// values, the scroll bar's 0xFB1 value and the container's `_text_offset`.
pub fn fn_007d40a0(e: &mut Engine, this: Ptr<StartMenu>) {
    let mut buttons = 0u8;
    let question_mode;
    let question;
    if get_flag(e, this, FLAG_DELETE_MODE) {
        question_mode = 0x800u32;
        question = setting_text(e, SETTING_011D4FB4);
    } else if get_flag(e, this, FLAG_SAVE_MODE) {
        question_mode = 0x400;
        question = setting_text(e, SETTING_011D3294);
    } else {
        question_mode = 0x200;
        question = setting_text(e, SETTING_011D3F28);
        if get_flag(e, this, FLAG_INGAME) {
            buttons = 2;
        }
    }
    let list = list_at(this, LIST_SAVE_LOAD);
    if list_highlighted(e, list) == 0 {
        return;
    }
    let highlighted = list_highlighted(e, list);
    typed_call!(
        crate::interface::FAMILY,
        0x007d_8d60,
        crate::interface::operations::list_box_file_entry_set_selection(
            e,
            crate::word_as(list),
            crate::word_as(highlighted)
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x007d_8810,
        crate::interface::menu_lists::file_entry_set_enabled(
            e,
            crate::word_as(list),
            crate::word_as(false)
        )
    );
    let container = tile_of(e, this, TILE_SAVE_LOAD_CONTAINER);
    set_int(e, container, TRAIT_1004, 0);
    let confirm_question = tile_of(e, this, TILE_CONFIRM_QUESTION);
    set_string(e, confirm_question, TRAIT_0FC4, question, true);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_4640,
        crate::dispatch::tile_graph::update_tile(
            e,
            crate::word_as(confirm_question),
            crate::word_as(false)
        )
    );
    let tile = list_highlighted(e, list);
    let sum_fa2 = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1440,
        crate::dispatch::tile::absolute_y(e, crate::word_as(tile))
    )
    .into_ret()
    .f64();
    let scale = if buttons & 2 != 0 { 2.0 } else { 1.0 };
    let tile = list_highlighted(e, list);
    let tile_fb0 = tile_value(e, Ptr::new(tile), TRAIT_0FB0);
    let first = float_to_int(e, tile_fb0 * scale + sum_fa2);
    let container = tile_of(e, this, TILE_SAVE_LOAD_CONTAINER);
    let container_sum = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_13d0,
        crate::dispatch::tile::absolute_x(e, crate::word_as(container))
    )
    .into_ret()
    .f64();
    let confirm_question = tile_of(e, this, TILE_CONFIRM_QUESTION);
    let question_fa1 = tile_value(e, confirm_question, TRAIT_0FA1);
    let difference = container_sum - question_fa1;
    let question_fb1 = tile_value(e, confirm_question, TRAIT_0FB1);
    let sum = question_fb1 + difference;
    let scroll_bar = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(list))
    )
    .into_ret()
    .ptr::<()>();
    let scroll_fb1 = tile_value(e, scroll_bar, TRAIT_0FB1);
    let total = scroll_fb1 + sum;
    let trait_id = user_trait(e, TRAIT_NAME_TEXT_OFFSET);
    let container = tile_of(e, this, TILE_SAVE_LOAD_CONTAINER);
    let offset = tile_value(e, container, trait_id);
    let second = float_to_int(e, offset + total);
    typed_call!(
        crate::interface::FAMILY,
        0x007d_4950,
        crate::interface::operations::startmenu_invoke(
            e,
            crate::word_as(this),
            crate::word_as(question_mode),
            crate::word_as(second as u32),
            crate::word_as(first as u32),
            crate::word_as(buttons)
        )
    );
}

// Typed from 007d42b0
/// `StartMenu::PopulateOptionsListBox` (Xbox PDB): empties and enables the
/// options list, shows its title, and adds one list item for every user
/// option and every plain option whose modes match `modes`.
///
/// The user options whose change function is `007d2fc0` or `007d30e0` are
/// skipped (and `field_1cc` cleared) when the import behind `009f996e`
/// fails for user 0; the one whose change function is `007d13a0` is greyed
/// out while the XUI is up or `[011dea3c]` has bit 4 set. Meter options get
/// their last step as the `0x1007` value, their arrow spacing as `0x1008`.
/// The menu tile's `_center_x` trait is set to the largest of its 0x1005 ..
/// 0x1008 values selected by `modes` (bits 0x08, 0x10, 0x20, 0x40).
pub fn start_menu_populate_options_list_box(e: &mut Engine, this: Ptr<StartMenu>, modes: u32) {
    let options = list_at(this, LIST_OPTIONS);
    e.vcall(options.addr(), 0x1c, &[]);
    typed_call!(
        crate::interface::FAMILY,
        0x007d_74f0,
        crate::interface::menu_lists::option_set_enabled(
            e,
            crate::word_as(options),
            crate::word_as(true)
        )
    );
    let fade_value = e.global::<f32>(FADE_TARGET_VALUE);
    e.inline_helper().call(
        0x007d_61e0,
        &engine_core::args![
            this,
            TILE_OPTIONS_CONTAINER,
            true,
            TRAIT_DEFAULT,
            fade_value
        ],
    );
    let text = setting_text(e, SETTING_011D42F4);
    let defaults_button = tile_of(e, this, TILE_DEFAULTS_BUTTON);
    set_string(e, defaults_button, TRAIT_0FC4, text, true);

    let mut index = 0;
    while index < array_count(e, USER_OPTIONS_ARRAY) {
        let option = array_item(e, USER_OPTIONS_ARRAY, index);
        if !typed_call!(
            crate::interface::FAMILY,
            0x007c_c5d0,
            crate::interface::methods::startmenu_option(
                e,
                crate::word_as(option),
                crate::word_as(modes)
            )
        )
        .into_ret()
        .bool()
        {
            index += 1;
            continue;
        }
        let option = Ptr::<StartMenuUserOption>::new(array_item(e, USER_OPTIONS_ARRAY, index));
        let mut change_fn = e.get(option, StartMenuUserOption::pfChangeFn);
        if change_fn != CONTROLLER_OPTION_CHANGE_FN_A {
            let option = Ptr::<StartMenuUserOption>::new(array_item(e, USER_OPTIONS_ARRAY, index));
            change_fn = e.get(option, StartMenuUserOption::pfChangeFn);
        }
        if change_fn == CONTROLLER_OPTION_CHANGE_FN_A || change_fn == CONTROLLER_OPTION_CHANGE_FN_B
        {
            // The import's result 0 lets the option be added; any other
            // result clears `field_1cc` and skips it.
            let result = e.with_stack(0x10, |e, state| {
                e.call(CONTROLLER_STATE_IMPORT, &args![0u32, state]).u32()
            });
            if result != 0 {
                e.set(this, StartMenu::field_1cc, Ptr::new(0));
                index += 1;
                continue;
            }
        }
        let template_option =
            Ptr::<StartMenuUserOption>::new(array_item(e, USER_OPTIONS_ARRAY, index));
        let template = e.get(template_option, StartMenuUserOption::pTemplate);
        let text_option = Ptr::<StartMenuUserOption>::new(array_item(e, USER_OPTIONS_ARRAY, index));
        let text = e.get(text_option, StartMenuUserOption::pDisplayText);
        let data = array_item(e, USER_OPTIONS_ARRAY, index);
        let item = e
            .call(0x007d_6ff0, &args![options, data, text, 0u32, template])
            .ptr::<()>();
        let user_option = Ptr::<StartMenuUserOption>::new(array_item(e, USER_OPTIONS_ARRAY, index));
        if e.get(user_option, StartMenuUserOption::pfChangeFn) == CONTROLLER_OPTION_CHANGE_FN_B {
            e.set(this, StartMenu::field_1cc, item);
            let active = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x004b_71d0,
                crate::game_update::readers::platform_swap(e)
            ))
            .u8();
            let menu = instance(e);
            let enabled_trait = e.get(menu, StartMenu::ENABLED_TRAIT);
            set_int(e, item, enabled_trait, active as i32);
        }
        let user_option = Ptr::<StartMenuUserOption>::new(array_item(e, USER_OPTIONS_ARRAY, index));
        if e.get(user_option, StartMenuUserOption::pfChangeFn) == GAMEPAD_OPTION_CHANGE_FN {
            let xui_up = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0070_edf0,
                crate::dispatch::xui::xui_up(e)
            );
            let setting_pointer = e.global::<u32>(OBJECT_POINTER_011DEA3C);
            let usable = !xui_up
                && setting_pointer != 0
                && !typed_call!(
                    crate::game_update::FAMILY,
                    0x005a_03f0,
                    crate::game_update::readers::controls_disabled(
                        e,
                        crate::word_as(setting_pointer),
                        crate::word_as(4u32)
                    )
                )
                .into_ret()
                .bool();
            set_int(e, item, TRAIT_0FAF, usable as i32);
            let menu = instance(e);
            let enabled_trait = e.get(menu, StartMenu::ENABLED_TRAIT);
            set_int(e, item, enabled_trait, usable as i32);
            let children_list = item.byte_add(4);
            let mut node =
                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, children_list));
            while node != 0 && !children_list.is_null() {
                let head_slot = typed_call!(
                    crate::interface::FAMILY,
                    0x0073_ac90,
                    crate::interface::interface_ranges::fn_0073ac90(
                        e,
                        crate::word_as(children_list)
                    )
                )
                .into_ret()
                .u32();
                if e.mem.u32(head_slot) == 0 {
                    break;
                }
                let menu = instance(e);
                let enabled_trait = e.get(menu, StartMenu::ENABLED_TRAIT);
                let slot = typed_call!(
                    crate::multibound::FAMILY,
                    0x0063_17a0,
                    crate::multibound::getters::item_address(
                        e,
                        crate::word_as(children_list),
                        crate::word_as(node)
                    )
                )
                .into_ret()
                .u32();
                let child = Ptr::<()>::new(e.mem.u32(slot));
                set_int(e, child, enabled_trait, usable as i32);
                let slot = typed_call!(
                    crate::multibound::FAMILY,
                    0x0063_17a0,
                    crate::multibound::getters::item_address(
                        e,
                        crate::word_as(children_list),
                        crate::word_as(node)
                    )
                )
                .into_ret()
                .u32();
                let child = Ptr::<()>::new(e.mem.u32(slot));
                set_int(e, child, TRAIT_0FAF, usable as i32);
                node = typed_call!(
                    crate::multibound::FAMILY,
                    0x007b_52d0,
                    crate::multibound::getters::next_position(
                        e,
                        crate::word_as(children_list),
                        crate::word_as(node)
                    )
                )
                .into_ret()
                .u32();
            }
        }
        let user_option = Ptr::<StartMenuUserOption>::new(array_item(e, USER_OPTIONS_ARRAY, index));
        if e.get(user_option, StartMenuUserOption::eType) == 2 {
            let steps = e.get(user_option, StartMenuUserOption::iNumSettings);
            typed_call!(
                crate::interface::FAMILY,
                0x0071_5c60,
                crate::interface::interface_manager::fn_00715c60(
                    e,
                    crate::word_as(item),
                    crate::word_as(TRAIT_1007),
                    crate::word_as(steps.wrapping_sub(1))
                )
            );
        }
        let user_option = Ptr::<StartMenuUserOption>::new(array_item(e, USER_OPTIONS_ARRAY, index));
        let spacing = e.get(user_option, StartMenuUserOption::iArrowSpacing);
        if spacing != 0 {
            typed_call!(
                crate::interface::FAMILY,
                0x0071_5c60,
                crate::interface::interface_manager::fn_00715c60(
                    e,
                    crate::word_as(item),
                    crate::word_as(TRAIT_1008),
                    crate::word_as(spacing)
                )
            );
        }
        let option = array_item(e, USER_OPTIONS_ARRAY, index);
        e.inline_helper()
            .call(0x007d_4ce0, &engine_core::args![this, option, item.addr()]);
        index += 1;
    }

    let mut index = 0;
    while index < array_count(e, OPTIONS_ARRAY) {
        let option = array_item(e, OPTIONS_ARRAY, index);
        if typed_call!(
            crate::interface::FAMILY,
            0x007c_c5d0,
            crate::interface::methods::startmenu_option(
                e,
                crate::word_as(option),
                crate::word_as(modes)
            )
        )
        .into_ret()
        .bool()
        {
            let text_option = Ptr::<StartMenuOption>::new(array_item(e, OPTIONS_ARRAY, index));
            let text = e.get(text_option, StartMenuOption::pDisplayText);
            let data = array_item(e, OPTIONS_ARRAY, index);
            let item = e
                .call(
                    0x007d_6ff0,
                    &args![options, data, text, 0u32, USER_OPTION_METER_TEMPLATE],
                )
                .ptr::<()>();
            let text_option = Ptr::<StartMenuOption>::new(array_item(e, OPTIONS_ARRAY, index));
            let text = e.get(text_option, StartMenuOption::pDisplayText);
            e.call(TILE_SET_TEXT_SOURCE, &args![item, text]);
            set_int(e, item, TRAIT_1007, 0x10);
            for (child_id, visible) in [(0x64u32, 0.0f32), (0x66, 0.0), (0x65, 1.0)] {
                let child = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_3eb0,
                    crate::dispatch::tile_graph::get_child_by_id(
                        e,
                        crate::word_as(item),
                        crate::word_as(child_id)
                    )
                )
                .into_ret()
                .ptr::<()>();
                let value = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_0e90,
                    crate::dispatch::tile::get_value_q(
                        e,
                        crate::word_as(child),
                        crate::word_as(TRAIT_0FA3)
                    )
                )
                .addr();
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_9200,
                    crate::dispatch::tile::clear_actions(e, crate::word_as(value))
                );
                e.call(TILE_VALUE_SET_FLOAT, &args![value, visible, true]);
                let value = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_0f30,
                    crate::dispatch::tile::get_value(
                        e,
                        crate::word_as(child),
                        crate::word_as(TRAIT_0FAF)
                    )
                )
                .addr();
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_9200,
                    crate::dispatch::tile::clear_actions(e, crate::word_as(value))
                );
                e.call(TILE_VALUE_SET_FLOAT, &args![value, 0.0f32, true]);
            }
        }
        index += 1;
    }

    let menu_tile = Ptr::<()>::new(e.mem.u32(this.addr() + 4));
    let mut widest = 0.0f32;
    for (mask, trait_id) in [
        (0x08u32, TRAIT_1005),
        (0x10, TRAIT_1006),
        (0x20, TRAIT_1007),
        (0x40, TRAIT_1008),
    ] {
        if modes & mask != 0 {
            let value = tile_value(e, menu_tile, trait_id) as f32;
            widest = typed_call!(
                crate::draw_f::FAMILY,
                0x0040_4010,
                crate::draw_f::helpers::float_max(e, crate::word_as(widest), crate::word_as(value))
            )
            .into_ret()
            .f32();
        }
    }
    let center_trait = user_trait(e, TRAIT_NAME_CENTER_X);
    set_float(e, menu_tile, center_trait, widest, true);
}

// Typed from 007d48a0
/// Opens the confirm dialog (`007d49a0`) for the main list. `top` is `0xA8`
/// when `layout & 1`, else `0x50`. The first offset is the main container's
/// 0xFA1 chain sum, truncated, less `top`, taken as an unsigned value and
/// less the interface unit size (`007177c0`), truncated again; the second is
/// the highlighted main-list tile's 0xFA2 chain sum, truncated, less `0x3c`.
/// `top` becomes the dialog's spacing and `layout & 2` selects the warning.
pub fn fn_007d48a0(e: &mut Engine, this: Ptr<StartMenu>, dialog_mode: u32, layout: u8) {
    let top = if layout & 1 != 0 { 0xA8 } else { 0x50 };
    let container = tile_of(e, this, TILE_MAIN_CONTAINER);
    let sum = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_13d0,
        crate::dispatch::tile::absolute_x(e, crate::word_as(container))
    )
    .into_ret()
    .f64();
    let sum = float_to_int(e, sum);
    let low = sum.wrapping_sub(top);
    let unit = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_77c0,
        crate::interface::interface_manager_p2::fn_007177c0(e)
    );
    // The difference is converted as a 64-bit integer whose high word is 0,
    // i.e. as an unsigned 32-bit value.
    let first = float_to_int(e, f64::from(low as u32) - unit);
    let main_list = list_at(this, LIST_MAIN);
    let tile = list_highlighted(e, main_list);
    let sum = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1440,
        crate::dispatch::tile::absolute_y(e, crate::word_as(tile))
    )
    .into_ret()
    .f64();
    let second = float_to_int(e, sum).wrapping_sub(0x3c);
    e.inline_helper().call(
        0x007d_49a0,
        &args![
            this,
            dialog_mode,
            first as u32,
            second as u32,
            top as u32,
            layout & 2 != 0
        ],
    );
}

// Typed from 007d4df0
/// `StartMenu::UpdateHighlightedSaveGameInfo` (Xbox PDB): refreshes the
/// panel that shows the highlighted save. A pending `FLAG_SAVELOAD_BACKOUT`
/// is just cleared. Otherwise, for the highlighted entry: the screenshot
/// (or, while the idle timer is armed for it, restarts that timer and hides
/// the screenshot), then for a corrupt entry only the name tile with the
/// corrupt text, else the player name, `"%s %d%s: %s"` level line, play time
/// and `"%s%s: %s"` language line. The tiles' visibility (0xFA3) follows what
/// was filled; the defaults button's `_target` trait follows whether an entry
/// is highlighted.
///
/// The language line passes a blank for the French language setting
/// (`FRENCH` from `0101fd00`) and the empty string otherwise.
///
/// Translation incomplete: 007d4df0 - the exception-unwinding frame (the
/// formatted string temporary's destructor on unwind) is not translated.
pub fn start_menu_update_highlighted_save_game_info(e: &mut Engine, this: Ptr<StartMenu>) {
    if get_flag(e, this, FLAG_SAVELOAD_BACKOUT) {
        set_flag(e, this, FLAG_SAVELOAD_BACKOUT, false);
        return;
    }
    let mut screenshot_shown = false;
    let mut name_shown = false;
    let mut level_shown = false;
    let mut time_shown = false;
    let mut language_shown = false;
    let list = list_at(this, LIST_SAVE_LOAD);
    let entry = typed_call!(
        crate::interface::FAMILY,
        0x007a_1910,
        crate::interface::map_menu::fn_007a1910(e, crate::word_as(list))
    )
    .into_ret()
    .u32();
    if entry != 0 {
        let screenshot_tile = tile_of(e, this, TILE_SCREENSHOT);
        let name_tile = tile_of(e, this, TILE_PLAYER_NAME);
        if engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004b_71d0,
            crate::game_update::readers::platform_swap(e)
        ) && typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_4af0,
            crate::cell_refs::tes::fn_00454af0(e, crate::word_as(FLAG_SETTING_OBJECT))
        )
        .into_ret()
        .bool()
        {
            let timer = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007c_b710,
                crate::interface::methods::startmenu_construct(e)
            )
            .addr();
            typed_call!(
                crate::interface::FAMILY,
                0x007d_5120,
                crate::interface::lifecycle::startmenu_idle_timer(
                    e,
                    crate::word_as(Ptr::<()>::new(timer))
                )
            );
            screenshot_shown = true;
            set_float(e, screenshot_tile, TRAIT_0FA9, 0.0, true);
        } else {
            screenshot_shown = e
                .inline_helper()
                .call(0x007d_51a0, &engine_core::args![this, entry])
                .bool();
        }
        if typed_call!(
            crate::save::FAMILY,
            0x0084_6b30,
            crate::save::save_file::is_corrupt(e, crate::word_as(entry))
        )
        .into_ret()
        .bool()
        {
            let text = setting_text(e, SETTING_011D1F14);
            set_string(e, name_tile, TRAIT_0FC4, text, true);
            name_shown = true;
        } else {
            let player_name = typed_call!(
                crate::interface::FAMILY,
                0x0075_f8c0,
                crate::interface::lifecycle::creditsmenu_query_entry_load_data(
                    e,
                    crate::word_as(entry)
                )
            )
            .into_ret()
            .u32();
            let mut blank = [0u8, 0u8];
            let language = setting_text(e, SETTING_011C3CB4);
            if typed_call!(
                crate::dispatch::FAMILY,
                0x0040_8b20,
                crate::dispatch::forward::forward_strcmp(
                    e,
                    crate::word_as(language),
                    crate::word_as(LANGUAGE_FRENCH)
                )
            )
            .into_ret()
            .i32()
                == 0
            {
                blank[0] = 0x20;
            }
            set_string(e, name_tile, TRAIT_0FC4, player_name, true);
            name_shown = player_name != 0;
            // The exe's frame (`SUB ESP,0x20` under the exception record, then the record
            // link): the text at `EBP-0x20` (+0x10), the blank at `EBP-0x28` (+8).
            e.with_stack(0x30, |e, frame| {
                let text_object = frame.addr() + 0x10;
                let blank_text = frame.addr() + 8;
                e.mem.write(blank_text, &blank);
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_37b0,
                    crate::magic::lifecycle::calendar_get_date_string(
                        e,
                        crate::word_as(text_object)
                    )
                );
                let title = typed_call!(
                    crate::interface::FAMILY,
                    0x007d_5140,
                    crate::interface::lifecycle::startmenu_query_file_entry_load_data(
                        e,
                        crate::word_as(Ptr::<()>::new(entry))
                    )
                )
                .into_ret()
                .u32();
                let level = typed_call!(
                    crate::interface::FAMILY,
                    0x007d_5160,
                    crate::interface::lifecycle::startmenu_query_file_entry_load_data_2(
                        e,
                        crate::word_as(Ptr::<()>::new(entry))
                    )
                )
                .into_ret()
                .u32();
                let level_text = setting_text(e, SETTING_011D3B2C);
                e.call(
                    STRING_FORMAT,
                    &args![
                        text_object,
                        FORMAT_LEVEL,
                        level_text,
                        level,
                        blank_text,
                        title
                    ],
                );
                let level_tile = tile_of(e, this, TILE_PLAYER_LEVEL);
                let characters =
                    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text_object));
                set_string(e, level_tile, TRAIT_0FC4, characters, true);
                level_shown = true;
                let play_time = typed_call!(
                    crate::interface::FAMILY,
                    0x007d_5180,
                    crate::interface::lifecycle::startmenu_query_file_entry_load_data_3(
                        e,
                        crate::word_as(Ptr::<()>::new(entry))
                    )
                )
                .into_ret()
                .u32();
                let play_time_text = setting_text(e, SETTING_011D3954);
                e.call(
                    STRING_FORMAT,
                    &args![
                        text_object,
                        FORMAT_TWO_STRINGS,
                        play_time_text,
                        blank_text,
                        play_time
                    ],
                );
                let time_tile = tile_of(e, this, TILE_PLAY_TIME);
                let characters =
                    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text_object));
                set_string(e, time_tile, TRAIT_0FC4, characters, true);
                time_shown = true;
                let language_name = typed_call!(
                    crate::multibound::FAMILY,
                    0x005a_8080,
                    crate::multibound::getters::address_3c(e, crate::word_as(entry))
                )
                .into_ret()
                .u32();
                let language_text = setting_text(e, SETTING_011D21B4);
                e.call(
                    STRING_FORMAT,
                    &args![
                        text_object,
                        FORMAT_TWO_STRINGS,
                        language_text,
                        blank_text,
                        language_name
                    ],
                );
                let version_tile = tile_of(e, this, TILE_SAVE_VERSION);
                let characters =
                    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text_object));
                set_string(e, version_tile, TRAIT_0FC4, characters, true);
                language_shown = true;
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_37d0,
                    crate::magic::lifecycle::destruct(e, crate::word_as(text_object))
                );
            });
        }
    } else if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    ) {
        let timer = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007c_b710,
            crate::interface::methods::startmenu_construct(e)
        )
        .addr();
        typed_call!(
            crate::interface::FAMILY,
            0x007c_f5c0,
            crate::interface::lifecycle::startmenu_clear_field_4(e, crate::word_as(timer))
        );
    }
    let target_trait = user_trait(e, TRAIT_NAME_TARGET);
    let defaults_button = tile_of(e, this, TILE_DEFAULTS_BUTTON);
    set_int(e, defaults_button, target_trait, (entry != 0) as i32);
    let screenshot_tile = tile_of(e, this, TILE_SCREENSHOT);
    set_int(e, screenshot_tile, TRAIT_0FA3, screenshot_shown as i32);
    let name_tile = tile_of(e, this, TILE_PLAYER_NAME);
    set_int(e, name_tile, TRAIT_0FA3, name_shown as i32);
    let level_tile = tile_of(e, this, TILE_PLAYER_LEVEL);
    set_int(e, level_tile, TRAIT_0FA3, level_shown as i32);
    let time_tile = tile_of(e, this, TILE_PLAY_TIME);
    set_int(e, time_tile, TRAIT_0FA3, time_shown as i32);
    let version_tile = tile_of(e, this, TILE_SAVE_VERSION);
    set_int(e, version_tile, TRAIT_0FA3, language_shown as i32);
}

// Typed from 007d52a0
/// The per-frame handling of the action-mapping (key remapping) state
/// (`FLAG_ACTION_MAPPING`): returns false when the flag is not set, true
/// otherwise.
///
/// Once the options container's fade has finished: when its alpha reads
/// zero the container is faded back in (and the `0x1004` value of the DLC
/// container follows whether the interface is active); otherwise, while the
/// menu waits for a remap press (`007ce8f0`) and the console is hidden, the
/// selector `field_1c8` picks the device to scan: 0 the keyboard (keys 0 ..
/// 0xFF, each queried with mode 1), 1 the mouse buttons, 2 the gamepad
/// (buttons, then its two analogue sources). A press is bound with
/// `00a24fc0`; a refused binding shows the message box. `field_1c8` index
/// into the prompt table gives the text for the header tile. Independent of
/// that, a gamepad stick pushed past 0x21F1 on either axis shows another
/// message.
pub fn fn_007d52a0(e: &mut Engine, this: Ptr<StartMenu>) -> bool {
    if !get_flag(e, this, FLAG_ACTION_MAPPING) {
        return false;
    }
    let alpha = user_trait(e, TRAIT_NAME_ALPHA);
    let options_container = tile_of(e, this, TILE_OPTIONS_CONTAINER);
    if !typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_7fc0,
        crate::dispatch::tile_graph::get_fade_finished(
            e,
            crate::word_as(options_container),
            crate::word_as(alpha)
        )
    )
    .into_ret()
    .bool()
    {
        return true;
    }
    let alpha = user_trait(e, TRAIT_NAME_ALPHA);
    let options_container = tile_of(e, this, TILE_OPTIONS_CONTAINER);
    let alpha_value = tile_value(e, options_container, alpha);
    let zero: f64 = e.global(COMPARE_ZERO);
    if alpha_value == zero {
        typed_call!(
            crate::interface::FAMILY,
            0x007d_01b0,
            crate::interface::menu_selection::populate_keyboard_controls(e, crate::word_as(this))
        );
        let alpha = user_trait(e, TRAIT_NAME_ALPHA);
        let confirm_value = e.global::<f32>(FADE_CONFIRM_VALUE);
        e.inline_helper().call(
            0x007d_61e0,
            &engine_core::args![this, TILE_OPTIONS_CONTAINER, true, alpha, confirm_value],
        );
        let active = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004b_71d0,
            crate::game_update::readers::platform_swap(e)
        );
        let device_button = tile_of(e, this, TILE_DEVICE_BUTTON);
        set_int(e, device_button, TRAIT_1004, !active as i32);
    } else if remap_waiting(e, this) && !e.call(IS_CONSOLE_VISIBLE, &[]).bool() {
        let mut bound = false;
        let selected = typed_call!(
            crate::interface::FAMILY,
            0x007a_1910,
            crate::interface::map_menu::fn_007a1910(e, crate::word_as(list_at(this, LIST_OPTIONS)))
        )
        .into_ret()
        .u32();
        let action = e.mem.u32(selected + 0xc);
        match e.get(this, StartMenu::field_1c8) {
            0 => {
                let mut key = 0u32;
                while key & 0x100 == 0 {
                    let controls_object = controls(e);
                    if typed_call!(
                        crate::game_update::FAMILY,
                        0x00a2_4180,
                        crate::game_update::controls::keyboard_state(
                            e,
                            crate::word_as(controls_object),
                            crate::word_as(key),
                            crate::word_as(1u32)
                        )
                    )
                    .into_ret()
                    .bool()
                    {
                        let controls_object = controls(e);
                        let accepted = typed_call!(
                            crate::dispatch::FAMILY,
                            0x00a2_4fc0,
                            crate::dispatch::unplaced_b_g2::controls_swap_bind_key(
                                e,
                                crate::word_as(controls_object),
                                crate::word_as(action),
                                crate::word_as(0u32),
                                crate::word_as(key as u8)
                            )
                        )
                        .into_ret()
                        .bool();
                        bound = accepted || key == 1;
                        typed_call!(crate::interface::FAMILY, 0x0071_7280, crate::interface::interface_manager_p2::interface_manager_play_menu_sound(e, crate::word_as(0xau32)));
                        if !bound {
                            show_message_with_icon(e, SETTING_011D4750);
                        }
                        break;
                    }
                    key += 1;
                }
            }
            1 => {
                let mut button = 0i32;
                while !bound {
                    let controls_object = controls(e);
                    let count = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a2_3a30,
                        crate::dispatch::lifecycle::get_word_1b08(
                            e,
                            crate::word_as(controls_object)
                        )
                    )
                    .into_ret()
                    .i32();
                    if button >= count {
                        break;
                    }
                    let controls_object = controls(e);
                    if typed_call!(
                        crate::game_update::FAMILY,
                        0x00a2_3a50,
                        crate::game_update::controls::mouse_state(
                            e,
                            crate::word_as(controls_object),
                            crate::word_as(button),
                            crate::word_as(1u32)
                        )
                    )
                    .into_ret()
                    .bool()
                    {
                        typed_call!(crate::interface::FAMILY, 0x0071_7280, crate::interface::interface_manager_p2::interface_manager_play_menu_sound(e, crate::word_as(0xau32)));
                        let controls_object = controls(e);
                        bound = typed_call!(
                            crate::dispatch::FAMILY,
                            0x00a2_4fc0,
                            crate::dispatch::unplaced_b_g2::controls_swap_bind_key(
                                e,
                                crate::word_as(controls_object),
                                crate::word_as(action),
                                crate::word_as(1u32),
                                crate::word_as(button as u8)
                            )
                        )
                        .into_ret()
                        .bool();
                    }
                    button += 1;
                }
                let controls_object = controls(e);
                if typed_call!(
                    crate::game_update::FAMILY,
                    0x00a2_4660,
                    crate::game_update::controls::control_state(
                        e,
                        crate::word_as(controls_object),
                        crate::word_as(0x1cu32),
                        crate::word_as(1u32)
                    )
                )
                .into_ret()
                .bool()
                {
                    bound = true;
                    let controls_object = controls(e);
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a2_5180,
                        crate::dispatch::unplaced_b_g2::controls_assign_key(
                            e,
                            crate::word_as(controls_object),
                            crate::word_as(action),
                            crate::word_as(1u32),
                            crate::word_as(0xffu32)
                        )
                    );
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0071_7280,
                        crate::interface::interface_manager_p2::interface_manager_play_menu_sound(
                            e,
                            crate::word_as(0xau32)
                        )
                    );
                }
            }
            2 => {
                let mut button = 0i32;
                while !bound {
                    let controls_object = controls(e);
                    let count = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a2_36b0,
                        crate::dispatch::components::get_u32_2(
                            e,
                            crate::word_as(controls_object),
                            crate::word_as(0u32)
                        )
                    )
                    .into_ret()
                    .i32();
                    if button >= count {
                        break;
                    }
                    let controls_object = controls(e);
                    if typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a2_34c0,
                        crate::dispatch::object_callbacks::joystick_state_transition(
                            e,
                            crate::word_as(controls_object),
                            crate::word_as(0u32),
                            crate::word_as(button),
                            crate::word_as(1u32)
                        )
                    )
                    .into_ret()
                    .bool()
                    {
                        let controls_object = controls(e);
                        bound = typed_call!(
                            crate::dispatch::FAMILY,
                            0x00a2_4fc0,
                            crate::dispatch::unplaced_b_g2::controls_swap_bind_key(
                                e,
                                crate::word_as(controls_object),
                                crate::word_as(action),
                                crate::word_as(2u32),
                                crate::word_as(button as u8)
                            )
                        )
                        .into_ret()
                        .bool();
                        typed_call!(crate::interface::FAMILY, 0x0071_7280, crate::interface::interface_manager_p2::interface_manager_play_menu_sound(e, crate::word_as(0xau32)));
                    }
                    button += 1;
                }
                let mut axis = 0i32;
                while !bound {
                    let controls_object = controls(e);
                    let count = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a2_36d0,
                        crate::dispatch::components::get_u32_3(
                            e,
                            crate::word_as(controls_object),
                            crate::word_as(0u32)
                        )
                    )
                    .into_ret()
                    .i32();
                    if axis >= count {
                        break;
                    }
                    let controls_object = controls(e);
                    let source = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a2_35f0,
                        crate::dispatch::unplaced_b_g2::joystick_bound_hat_key(
                            e,
                            crate::word_as(controls_object),
                            crate::word_as(0u32),
                            crate::word_as(axis)
                        )
                    )
                    .into_ret()
                    .i32();
                    let mut accepted = false;
                    if source != -1 {
                        let now = engine_core::typed_call!(
                            crate::game_update::FAMILY,
                            0x0045_7fe0,
                            crate::game_update::readers::ticks(e)
                        );
                        if now >= e.global::<u32>(REMAP_INPUT_DEADLINE) {
                            let controls_object = controls(e);
                            accepted = typed_call!(
                                crate::dispatch::FAMILY,
                                0x00a2_4fc0,
                                crate::dispatch::unplaced_b_g2::controls_swap_bind_key(
                                    e,
                                    crate::word_as(controls_object),
                                    crate::word_as(action),
                                    crate::word_as(2u32),
                                    crate::word_as(source as u8)
                                )
                            )
                            .into_ret()
                            .bool();
                        }
                    }
                    bound = accepted;
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0071_7280,
                        crate::interface::interface_manager_p2::interface_manager_play_menu_sound(
                            e,
                            crate::word_as(0xau32)
                        )
                    );
                    if bound {
                        let now = e.call(GET_TICK_COUNT_IMPORT, &[]).u32();
                        e.set_global(REMAP_INPUT_DEADLINE, now.wrapping_add(0x64));
                    }
                    axis += 1;
                }
                let controls_object = controls(e);
                if typed_call!(
                    crate::game_update::FAMILY,
                    0x00a2_4660,
                    crate::game_update::controls::control_state(
                        e,
                        crate::word_as(controls_object),
                        crate::word_as(0x1cu32),
                        crate::word_as(1u32)
                    )
                )
                .into_ret()
                .bool()
                {
                    bound = true;
                    let controls_object = controls(e);
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a2_5180,
                        crate::dispatch::unplaced_b_g2::controls_assign_key(
                            e,
                            crate::word_as(controls_object),
                            crate::word_as(action),
                            crate::word_as(2u32),
                            crate::word_as(0xffu32)
                        )
                    );
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0071_7280,
                        crate::interface::interface_manager_p2::interface_manager_play_menu_sound(
                            e,
                            crate::word_as(0xau32)
                        )
                    );
                }
            }
            _ => {}
        }
        if bound {
            let options = list_at(this, LIST_OPTIONS);
            typed_call!(
                crate::interface::FAMILY,
                0x007d_74f0,
                crate::interface::menu_lists::option_set_enabled(
                    e,
                    crate::word_as(options),
                    crate::word_as(true)
                )
            );
            typed_call!(
                crate::interface::FAMILY,
                0x007d_7b50,
                crate::interface::menu_lists::option_deselect_all(
                    e,
                    crate::word_as(options),
                    crate::word_as(true)
                )
            );
            typed_call!(
                crate::interface::FAMILY,
                0x0073_14c0,
                crate::interface::barter_menu::fn_007314c0(
                    e,
                    crate::word_as(options),
                    crate::word_as(OPTION_LIST_REFRESH_FN),
                    crate::word_as(0u32),
                    crate::word_as(0x7fff_ffffu32)
                )
            );
            let selector = e.get(this, StartMenu::field_1c8);
            let prompt_setting = e.mem.u32(REMAP_PROMPT_TABLE + 4 * selector as u32);
            let text = setting_text(e, prompt_setting);
            let header = tile_of(e, this, TILE_CONTROLS_HEADER);
            set_string(e, header, TRAIT_0FC4, text, true);
            set_flag(e, this, FLAG_OPTIONS_DIRTY, true);
        }
    }
    if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    ) && typed_call!(
        crate::interface::FAMILY,
        0x007c_e8f0,
        crate::interface::control::start_menu_waiting_for_control_remap_button_press(
            e,
            crate::word_as(this)
        )
    )
    .into_ret()
    .bool()
    {
        let controls_object = controls(e);
        let axis_a = typed_call!(
            crate::game_update::FAMILY,
            0x00a2_3390,
            crate::game_update::controls::axis_value(
                e,
                crate::word_as(controls_object),
                crate::word_as(0u32),
                crate::word_as(9u32)
            )
        )
        .into_ret()
        .i32();
        let controls_object = controls(e);
        let axis_b = typed_call!(
            crate::game_update::FAMILY,
            0x00a2_3390,
            crate::game_update::controls::axis_value(
                e,
                crate::word_as(controls_object),
                crate::word_as(0u32),
                crate::word_as(0xau32)
            )
        )
        .into_ret()
        .i32();
        // The dead zone: the exe's `0x21f1` (immediates `0x7D57C0`, `0x7D57D3`) unless JIP LN NVSE's
        // `SetDeadZoneRS` rewrote them.
        let dead_zone = e.pad_dead_zone_right();
        let over_a = typed_call!(
            crate::interface::FAMILY,
            0x0072_fa60,
            crate::interface::barter_menu::fn_0072fa60(e, crate::word_as(axis_a))
        )
        .into_ret()
        .i32()
            > dead_zone;
        if over_a
            || typed_call!(
                crate::interface::FAMILY,
                0x0072_fa60,
                crate::interface::barter_menu::fn_0072fa60(e, crate::word_as(axis_b))
            )
            .into_ret()
            .i32()
                > dead_zone
        {
            typed_call!(
                crate::interface::FAMILY,
                0x0071_7280,
                crate::interface::interface_manager_p2::interface_manager_play_menu_sound(
                    e,
                    crate::word_as(0xau32)
                )
            );
            show_message_with_icon(e, SETTING_011D3108);
        }
    }
    true
}

/// The message box `007d52a0` shows: the text of `text_setting`, the icon
/// setting's text (`004c69f0` on `011d38b8`) as the ninth word, style 0x12,
/// no callback.
fn show_message_with_icon(e: &mut Engine, text_setting: u32) {
    let icon = typed_call!(
        crate::dispatch::FAMILY,
        0x004c_69f0,
        crate::dispatch::forward::inventorychanges_forward_string_object_to_chars(
            e,
            crate::word_as(MESSAGE_ICON_SETTING)
        )
    )
    .into_ret()
    .u32();
    let text = setting_text(e, text_setting);
    e.call(
        SHOW_MESSAGE,
        &args![text, 0u32, 0u32, 0u32, 1u32, 0x12u32, 0.0f32, 0.0f32, icon, 0u32],
    );
}

// Typed from 007d5830
/// Per-frame work of the start menu outside the save/load screen: returns
/// false at once when `FLAG_INGAME` is set, true otherwise.
///
/// * `FLAG_IIS_PREFADE` with a loading menu present: when the mouse query
///   `00a23a50(controls, 0, 2)` holds, calls `0078aa90` on the loading menu.
/// * `FLAG_FADE_IN`, while the main title tile has no fade control and the
///   global at `011c3f3c` is missing or not above zero: a title `0xFA9` value
///   of 0 starts the fade (`Fade(3, …, 1.0)` and `0078d2d0(1)`); a value equal
///   to the constant at `0101e568` rebuilds the menu (`007d6550`), rewrites
///   the seed cell of `0043d4d0` (`min(max(cell + 5 * count, 30), 50)`, the
///   count from `0046fe10`) and clears `FLAG_FADE_IN`.
/// * `FLAG_DLC_WAIT_MESSAGE`: shows a message while the menu of class `0x3e9`
///   is missing, otherwise ends the wait once `0059bb30` reports 1.
/// * `FLAG_NEW_DLC_INSTALLED`: moves to `FLAG_DLC_WAIT_MESSAGE` on the global
///   start menu.
/// * `FLAG_DLC_CORRUPT_MESSAGE`: shows a message and clears itself when the
///   menu of class `0x3e9` is gone.
pub fn fn_007d5830(e: &mut Engine, this: Ptr<StartMenu>) -> bool {
    if get_flag(e, this, FLAG_INGAME) {
        return false;
    }
    let loading_menu = e.global::<u32>(LOADING_MENU);
    if get_flag(e, this, FLAG_IIS_PREFADE) && loading_menu != 0 {
        let controls_object = controls(e);
        if typed_call!(
            crate::game_update::FAMILY,
            0x00a2_3a50,
            crate::game_update::controls::mouse_state(
                e,
                crate::word_as(controls_object),
                crate::word_as(0u32),
                crate::word_as(2u32)
            )
        )
        .into_ret()
        .bool()
        {
            let loading_menu = e.global::<u32>(LOADING_MENU);
            typed_call!(
                crate::interface::FAMILY,
                0x0078_aa90,
                crate::interface::lanes::loadingmenu_clear(e, crate::word_as(loading_menu))
            );
        }
    }
    if get_flag(e, this, FLAG_FADE_IN) {
        let title = tile_of(e, this, TILE_MAIN_TITLE);
        let fading = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_7ed0,
            crate::dispatch::tile_graph::has_fade_control(
                e,
                crate::word_as(title),
                crate::word_as(TRAIT_0FA9)
            )
        )
        .into_ret()
        .bool();
        let zero: f64 = e.global(COMPARE_ZERO);
        let global = e.global::<u32>(TES_GLOBAL_POINTER);
        let global_positive = global != 0
            && typed_call!(
                crate::multibound::FAMILY,
                0x0052_6ac0,
                crate::multibound::bsmultiboundcapsule::fn_00526ac0(e, crate::word_as(global))
            )
            .into_ret()
            .f64()
                > zero;
        if !fading && !global_positive {
            let title = tile_of(e, this, TILE_MAIN_TITLE);
            let alpha = tile_value(e, title, TRAIT_0FA9) as f32;
            let one: f64 = e.global(COMPARE_ONE);
            if f64::from(alpha) == zero {
                e.inline_helper().call(
                    0x007d_61e0,
                    &engine_core::args![this, TILE_MAIN_TITLE, true, TRAIT_0FA9, 1.0f32],
                );
                engine_core::typed_call!(crate::interface::FAMILY, 0x0078_d2d0, crate::interface::operations::loadingmenu_read_global(e); words 1u32);
            } else if f64::from(alpha) == one {
                e.inline_helper().call(0x007d_6550, &args![this]);
                let cell = typed_call!(
                    crate::multibound::FAMILY,
                    0x0043_d4d0,
                    crate::multibound::getters::setting_value(e, crate::word_as(SEED_CELL_OBJECT))
                )
                .into_ret()
                .u32();
                let seed = e.mem.u32(cell);
                let count = typed_call!(
                    crate::forms::FAMILY,
                    0x0046_fe10,
                    crate::forms::plugin_loading::count_low_bits(
                        e,
                        crate::word_as(e.global::<u32>(DATA_HANDLER_OBJECT))
                    )
                )
                .into_ret()
                .u32();
                let seed = (seed as i32).wrapping_add((count as i32).wrapping_mul(5));
                let larger = typed_call!(
                    crate::forms::FAMILY,
                    0x0064_7b70,
                    crate::forms::methods::object_get_3(
                        e,
                        crate::word_as(seed),
                        crate::word_as(0x1eu32)
                    )
                )
                .into_ret()
                .i32();
                let clamped = typed_call!(
                    crate::forms::FAMILY,
                    0x004a_8f20,
                    crate::forms::methods::object_get_2(
                        e,
                        crate::word_as(larger),
                        crate::word_as(0x32u32)
                    )
                )
                .into_ret()
                .i32();
                let cell = typed_call!(
                    crate::multibound::FAMILY,
                    0x0043_d4d0,
                    crate::multibound::getters::setting_value(e, crate::word_as(SEED_CELL_OBJECT))
                )
                .into_ret()
                .u32();
                e.mem.set_u32(cell, clamped as u32);
                e.mem.set_u8(SEED_DIRTY_BYTE, 0);
                set_flag(e, this, FLAG_FADE_IN, false);
            }
        }
    }
    let dlc_wait = get_flag(e, this, FLAG_DLC_WAIT_MESSAGE);
    if dlc_wait {
        let menu = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_9030,
            crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(0x3e9u32))
        )
        .into_ret()
        .u32();
        if menu == 0 {
            let text = typed_call!(
                crate::dispatch::FAMILY,
                0x004c_69f0,
                crate::dispatch::forward::inventorychanges_forward_string_object_to_chars(
                    e,
                    crate::word_as(SETTING_011D3E2C)
                )
            )
            .into_ret()
            .u32();
            e.call(
                SHOW_MESSAGE,
                &args![
                    text,
                    0u32,
                    0u32,
                    0u32,
                    0u32,
                    0x12u32,
                    0.0f32,
                    0.0f32,
                    MESSAGE_FOOTER
                ],
            );
        } else {
            let tile_menu = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_3c90,
                crate::dispatch::tile_graph::get_menu(e, crate::word_as(menu))
            )
            .addr();
            if typed_call!(
                crate::forms::FAMILY,
                0x0059_bb30,
                crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(
                    e,
                    crate::word_as(tile_menu)
                )
            )
            .into_ret()
            .u32()
                == 1
            {
                set_flag(e, this, FLAG_DLC_WAIT_MESSAGE, false);
                engine_core::typed_call!(
                    crate::archives::FAMILY,
                    0x00af_59f0,
                    crate::archives::registry::build_name_tables(e)
                );
                e.inline_helper().call(0x007d_69f0, &args![]);
            }
        }
    }
    if get_flag(e, this, FLAG_NEW_DLC_INSTALLED) {
        let menu = instance(e);
        set_flag(e, menu, FLAG_DLC_WAIT_MESSAGE, true);
        let menu = instance(e);
        set_flag(e, menu, FLAG_NEW_DLC_INSTALLED, false);
    }
    if get_flag(e, this, FLAG_DLC_CORRUPT_MESSAGE)
        && typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_9030,
            crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(0x3e9u32))
        )
        .into_ret()
        .u32()
            == 0
    {
        set_flag(e, this, FLAG_DLC_CORRUPT_MESSAGE, false);
        let icon = setting_text(e, MESSAGE_ICON_SETTING);
        let text = setting_text(e, SETTING_011D2F7C);
        e.call(
            SHOW_MESSAGE,
            &args![text, 0u32, 0u32, 0u32, 0u32, 0x12u32, 0.0f32, 0.0f32, icon, 0u32],
        );
    }
    true
}

// Typed from 007d5af0
/// `StartMenu::SaveLoadIdle` (Xbox PDB): the per-frame work of the
/// save/load screen. Returns false when the save/load list has no valid
/// container, true otherwise.
///
/// * `FLAG_SAVE_WAIT_MESSAGE`: arms the 3 second (`0xBB8`) wait and switches
///   to `FLAG_SAVE_WAIT_SAVING`.
/// * `FLAG_SAVE_WAIT_SAVING`: starts the save (`FLAG_SAVE_SAVING`) when the
///   chosen entry accepts it (`00846710`) or, without an entry, when the
///   manager's save call (`008503b0`) does; if neither works and nothing has
///   started, shows the "saving" message and leaves the wait. After 1 second
///   of waiting past the deadline the deadline is renewed; once it passes the
///   menu closes (`StartMenu::Close(1)`).
/// * `FLAG_LOADING_SAVEGAMES`: once the list tile has no fade control,
///   populates and finishes the list.
/// * `FLAG_SAVELOAD_BACKOUT`: goes back (`007d62e0`) when the confirm list is
///   not showing.
/// * Otherwise, with the list enabled: re-initializes the items the scroll
///   position newly exposes and clicks (`DoClick(4, 0)`) on the mouse press.
///   Last, with the interface active, a highlight idle of 500 ms or more
///   refreshes the screenshot.
pub fn start_menu_save_load_idle(e: &mut Engine, this: Ptr<StartMenu>) -> bool {
    let list = list_at(this, LIST_SAVE_LOAD);
    if !typed_call!(
        crate::interface::FAMILY,
        0x007d_7630,
        crate::interface::methods::startmenu_is_visible(e, crate::word_as(list))
    )
    .into_ret()
    .bool()
    {
        return false;
    }
    if get_flag(e, this, FLAG_SAVE_WAIT_MESSAGE) {
        let now = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_7fe0,
            crate::game_update::readers::ticks(e)
        );
        e.set_global(SAVE_WAIT_DEADLINE, now.wrapping_add(0xbb8));
        set_flag(e, this, FLAG_SAVE_WAIT_MESSAGE, false);
        set_flag(e, this, FLAG_SAVE_WAIT_SAVING, true);
        return true;
    }
    if get_flag(e, this, FLAG_SAVE_WAIT_SAVING) {
        if !get_flag(e, this, FLAG_SAVE_SAVING) {
            let save_game = e.get(this, StartMenu::pSaveGame);
            let mut started = false;
            if !save_game.is_null() {
                started = typed_call!(
                    crate::save::FAMILY,
                    0x0084_6710,
                    crate::save::save_file::entry_save_game(e, crate::word_as(save_game))
                )
                .into_ret()
                .bool();
            }
            if !started && e.get(this, StartMenu::pSaveGame).is_null() {
                let manager = e.global::<u32>(SAVE_LOAD_MANAGER);
                started = typed_call!(
                    crate::save::FAMILY,
                    0x0085_03b0,
                    crate::save::manager_ops::bgssaveloadmanager_save_game(
                        e,
                        crate::word_as(manager),
                        crate::word_as(0u32),
                        crate::word_as(-1i32),
                        crate::word_as(0u32)
                    )
                )
                .into_ret()
                .bool();
            }
            if started {
                set_flag(e, this, FLAG_SAVE_SAVING, true);
            } else {
                let icon = setting_text(e, MESSAGE_ICON_SETTING);
                let text = setting_text(e, SETTING_011D4420);
                e.call(
                    SHOW_MESSAGE,
                    &args![
                        text,
                        0u32,
                        0u32,
                        FAILED_SAVE_CALLBACK,
                        1u32,
                        0u32,
                        0.0f32,
                        0.0f32,
                        icon,
                        0u32
                    ],
                );
                set_flag(e, this, FLAG_MEM_CARD_REMOVED, true);
                set_flag(e, this, FLAG_SAVE_WAIT_SAVING, false);
                set_flag(e, this, FLAG_SAVE_SAVING, false);
            }
        }
        let now = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_7fe0,
            crate::game_update::readers::ticks(e)
        );
        let deadline = e.global::<u32>(SAVE_WAIT_DEADLINE);
        if now >= deadline && now.wrapping_sub(deadline) >= 0x3e8 {
            let renewed = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_7fe0,
                crate::game_update::readers::ticks(e)
            );
            e.set_global(SAVE_WAIT_DEADLINE, renewed.wrapping_add(0x3e8));
        }
        if now >= e.global::<u32>(SAVE_WAIT_DEADLINE) {
            typed_call!(
                crate::interface::FAMILY,
                0x007c_e7a0,
                crate::interface::menu_selection::start_close(e, crate::word_as(1u32))
            );
            set_flag(e, this, FLAG_SAVE_WAIT_SAVING, false);
            set_flag(e, this, FLAG_SAVE_SAVING, false);
        }
        return true;
    }
    if get_flag(e, this, FLAG_LOADING_SAVEGAMES) {
        let alpha = user_trait(e, TRAIT_NAME_ALPHA);
        let container = tile_of(e, this, TILE_SAVE_LOAD_CONTAINER);
        if !typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_7ed0,
            crate::dispatch::tile_graph::has_fade_control(
                e,
                crate::word_as(container),
                crate::word_as(alpha)
            )
        )
        .into_ret()
        .bool()
        {
            e.inline_helper()
                .call(0x007d_4b40, &engine_core::args![this]);
            typed_call!(
                crate::interface::FAMILY,
                0x007d_3c70,
                crate::interface::startmenu_p2::start_menu_finish_prep_save_load(
                    e,
                    crate::word_as(this)
                )
            );
            set_flag(e, this, FLAG_LOADING_SAVEGAMES, false);
            return true;
        }
    }
    if get_flag(e, this, FLAG_SAVELOAD_BACKOUT)
        && !typed_call!(
            crate::interface::FAMILY,
            0x007d_7630,
            crate::interface::methods::startmenu_is_visible(
                e,
                crate::word_as(list_at(this, LIST_CONFIRM))
            )
        )
        .into_ret()
        .bool()
    {
        e.inline_helper()
            .call(0x007d_62e0, &engine_core::args![this]);
        return true;
    }
    if typed_call!(
        crate::interface::FAMILY,
        0x007d_88a0,
        crate::interface::menu_lists::file_entry_is_enabled(e, crate::word_as(list))
    )
    .into_ret()
    .bool()
    {
        let current_value = user_trait(e, TRAIT_NAME_CURRENT_VALUE);
        let scroll_bar = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(list))
        )
        .into_ret()
        .ptr::<()>();
        let scroll = tile_value(e, scroll_bar, current_value) as f32;
        let threshold = e.get(this, StartMenu::fSaveLoadThreshold);
        if threshold < scroll {
            let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007d_87b0,
                crate::interface::menu_lists::file_visible_rows(e, crate::word_as(list))
            ))
            .u32();
            let start = float_to_int(e, f64::from(count) + f64::from(threshold));
            let end = float_to_int(e, f64::from(scroll) - f64::from(threshold)).wrapping_add(start);
            typed_call!(
                crate::interface::FAMILY,
                0x0073_14c0,
                crate::interface::barter_menu::fn_007314c0(
                    e,
                    crate::word_as(list),
                    crate::word_as(SAVE_LOAD_ITEM_INIT_FN),
                    crate::word_as(start),
                    crate::word_as(end)
                )
            );
            e.set(this, StartMenu::fSaveLoadThreshold, scroll);
        }
        let controls_object = controls(e);
        if typed_call!(
            crate::game_update::FAMILY,
            0x00a2_3a50,
            crate::game_update::controls::mouse_state(
                e,
                crate::word_as(controls_object),
                crate::word_as(1u32),
                crate::word_as(2u32)
            )
        )
        .into_ret()
        .bool()
            && typed_call!(
                crate::interface::FAMILY,
                0x007a_1910,
                crate::interface::map_menu::fn_007a1910(e, crate::word_as(list))
            )
            .into_ret()
            .u32()
                != 0
        {
            e.vcall(this.addr(), 0x0c, &args![4u32, 0u32]);
        }
    }
    if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    ) {
        let timer = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007c_b710,
            crate::interface::methods::startmenu_construct(e)
        )
        .addr();
        if typed_call!(
            crate::interface::FAMILY,
            0x007d_5eb0,
            crate::interface::methods::startmenu_idle_timer(
                e,
                crate::word_as(Ptr::<()>::new(timer))
            )
        )
        .into_ret()
        .u32()
            >= 0x1f4
        {
            if e.inline_helper()
                .call(0x007d_51a0, &engine_core::args![this, 0u32])
                .bool()
            {
                let fade_value = e.global::<f32>(FADE_TARGET_VALUE);
                e.inline_helper().call(
                    0x007d_61e0,
                    &engine_core::args![this, TILE_SCREENSHOT, true, TRAIT_0FA9, fade_value],
                );
            }
            let timer = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007c_b710,
                crate::interface::methods::startmenu_construct(e)
            )
            .addr();
            typed_call!(
                crate::interface::FAMILY,
                0x007c_f5c0,
                crate::interface::lifecycle::startmenu_clear_field_4(e, crate::word_as(timer))
            );
        }
    }
    true
}

// Typed from 007d6160
/// Advances the device selector `field_1c8` (`007d61b0`) up to four times,
/// stopping at the first selector `007d6030` accepts.
pub fn fn_007d6160(e: &mut Engine, this: Ptr<StartMenu>) {
    let mut remaining = 4u8;
    while remaining != 0 {
        typed_call!(
            crate::interface::FAMILY,
            0x007d_61b0,
            crate::interface::methods::startmenu_initialize_limit(
                e,
                crate::word_as(this.byte_add(0x1c8))
            )
        );
        if typed_call!(
            crate::interface::FAMILY,
            0x007d_6030,
            crate::interface::components::startmenu_test_interface_active(e, crate::word_as(this))
        )
        .into_ret()
        .bool()
        {
            break;
        }
        remaining -= 1;
    }
}

// Typed from 007d6350
/// `StartMenu::UserOption::UserOption` (Xbox PDB), cdecl with `this` as the
/// first stack word: builds the `Option` base (`007ce620` with the display
/// text, no choose function, `modes`), installs the `UserOption` vtable,
/// zeroes the value and default, and stores the type, setting count, arrow
/// spacing and change function. For the toggle types (0 and 1) it stores the
/// toggle template name and copies `num_settings` value-string pointers from
/// the trailing arguments into a new array of that many words (a size that
/// overflows 32 bits becomes `0xFFFFFFFF`); for the meter type (2) it stores
/// the meter template name and no array. Returns `this`.
///
/// The trailing arguments are the value strings; a call with fewer than
/// `num_settings` of them panics here (the game reads whatever is on the
/// stack).
///
/// Translation incomplete: 007d6350 - the exception-unwinding frame (the
/// base class destructor if the array allocation throws) is not translated.
#[allow(clippy::too_many_arguments)]
pub fn start_menu_user_option_user_option(
    e: &mut Engine,
    this: Ptr<StartMenuUserOption>,
    display_text: u32,
    change_fn: u32,
    modes: u32,
    kind: i32,
    num_settings: u32,
    arrow_spacing: u32,
    value_strings: TailWords,
) -> Ptr<StartMenuUserOption> {
    typed_call!(
        crate::interface::FAMILY,
        0x007c_e620,
        crate::interface::lifecycle::startmenu_option(
            e,
            crate::word_as(this),
            crate::word_as(display_text),
            crate::word_as(0u32),
            crate::word_as(modes)
        )
    );
    e.mem.set_u32(this.addr(), USER_OPTION_VTABLE);
    e.set(this, StartMenuUserOption::iVal, 0);
    e.set(this, StartMenuUserOption::iDefaultVal, 0);
    e.set(this, StartMenuUserOption::eType, kind);
    e.set(this, StartMenuUserOption::iNumSettings, num_settings);
    e.set(this, StartMenuUserOption::iArrowSpacing, arrow_spacing);
    e.set(this, StartMenuUserOption::pfChangeFn, change_fn);
    match kind {
        0 | 1 => {
            e.set(
                this,
                StartMenuUserOption::pTemplate,
                USER_OPTION_TOGGLE_TEMPLATE,
            );
            let size = num_settings.saturating_mul(4); // operator new[] overflow passes 0xffffffff
            let array = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(size))
            )
            .into_ret()
            .u32();
            e.set(this, StartMenuUserOption::pValueStrings, array);
            for index in 0..num_settings {
                e.mem
                    .set_u32(array + 4 * index, value_strings[index as usize]);
            }
        }
        2 => {
            e.set(
                this,
                StartMenuUserOption::pTemplate,
                USER_OPTION_METER_TEMPLATE,
            );
            e.set(this, StartMenuUserOption::pValueStrings, 0);
        }
        _ => {}
    }
    this
}

/// `StartMenu::IsInActionMapping` (`007ce8f0`) at `0x7D5365`.
fn remap_waiting(e: &mut Engine, this: Ptr<StartMenu>) -> bool {
    typed_call!(
        crate::interface::FAMILY,
        0x007c_e8f0,
        crate::interface::control::start_menu_waiting_for_control_remap_button_press(
            e,
            crate::word_as(this)
        )
    )
    .into_ret()
    .bool()
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x007d_3aa0, fn_007d3aa0(Ptr<StartMenu>)),
        entry!(
            0x007d_3c70,
            start_menu_finish_prep_save_load(Ptr<StartMenu>)
        ),
        entry!(0x007d_40a0, fn_007d40a0(Ptr<StartMenu>)),
        entry!(
            0x007d_42b0,
            start_menu_populate_options_list_box(Ptr<StartMenu>, u32)
        ),
        entry!(0x007d_48a0, fn_007d48a0(Ptr<StartMenu>, u32, u8)),
        entry!(
            0x007d_4df0,
            start_menu_update_highlighted_save_game_info(Ptr<StartMenu>)
        ),
        entry!(0x007d_52a0, fn_007d52a0(Ptr<StartMenu>) -> bool),
        entry!(0x007d_5830, fn_007d5830(Ptr<StartMenu>) -> bool),
        entry!(
            0x007d_5af0,
            start_menu_save_load_idle(Ptr<StartMenu>) -> bool
        ),
        entry!(0x007d_6160, fn_007d6160(Ptr<StartMenu>)),
        entry!(
            0x007d_6350,
            start_menu_user_option_user_option(
                Ptr<StartMenuUserOption>,
                u32,
                u32,
                u32,
                i32,
                u32,
                u32,
                TailWords,
            ) -> Ptr<StartMenuUserOption>
        ),
    ]
}
