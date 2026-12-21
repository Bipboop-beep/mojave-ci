use engine_core::prelude::*;
use engine_core::types::BSStringT;
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `MessageMenu` (Xbox PDB), 0x94 bytes: a `Menu` with its tiles at
    /// +0x28 (six pointers), the button `ListBox<int>` at +0x40 and a timer
    /// at +0x70.
    pub struct MessageMenu: 0x94 {
        /// `Menu::pMenu` (Xbox PDB): the `TileMenu *`.
        0x04 pMenu: Ptr,
        /// `Menu::xFadeState` (Xbox PDB).
        0x24 xFadeState: u32,
        /// `uiMessageStartTime` (Xbox PDB).
        0x90 uiMessageStartTime: u32,
    }
}

layout! {
    /// `MessageMenu::MessageMenuEntry` (Xbox PDB), 0x50 bytes.
    pub struct MessageMenuEntry: 0x50 {
        /// `strIconFilename` (Xbox PDB).
        0x00 strIconFilename: Inline<BSStringT>,
        /// `strTitle` (Xbox PDB): `char *`.
        0x08 strTitle: Ptr,
        /// `strMessageText` (Xbox PDB).
        0x0C strMessageText: Inline<BSStringT>,
        /// `strButtonsText` (Xbox PDB).
        0x14 strButtonsText: Inline<BSStringT>,
        /// `cFirstButtonResult` (Xbox PDB).
        0x1C cFirstButtonResult: u8,
        /// `strHotkeys` (Xbox PDB).
        0x20 strHotkeys: Inline<BSStringT>,
        /// `fpResultCallback` (Xbox PDB).
        0x28 fpResultCallback: u32,
        /// `iWarningContext` (Xbox PDB).
        0x2C iWarningContext: u32,
        /// `strAudioOverride` (Xbox PDB).
        0x30 strAudioOverride: Inline<BSStringT>,
        /// `bIsModal` (Xbox PDB).
        0x38 bIsModal: u8,
        /// `iXPosOverride` (Xbox PDB).
        0x3C iXPosOverride: i32,
        /// `iYPosOverride` (Xbox PDB).
        0x40 iYPosOverride: i32,
        /// `fMillisecondsVisible` (Xbox PDB).
        0x44 fMillisecondsVisible: f32,
        /// `fBackgroundTextureOpacity` (Xbox PDB).
        0x48 fBackgroundTextureOpacity: f32,
        /// `uiWidthOverride` (Xbox PDB).
        0x4C uiWidthOverride: u32,
    }
}

/// `MessageMenu::pMe` (Xbox PDB static): the menu singleton.
const MESSAGE_MENU: u32 = 0x011d_a4f0;
/// `MessageMenu::xEntryList` (Xbox PDB static): the queued messages.
const ENTRY_LIST: u32 = 0x011d_a53c;
/// `MessageMenu::xPerkActivations` (Xbox PDB static).
const PERK_ACTIVATIONS: u32 = 0x011d_a524;
/// `MessageMenu::bDisableMessageMenu` (Xbox PDB static order, byte).
const DISABLE_MESSAGE_MENU: u32 = 0x011d_a4ec;
/// `MessageMenu::bCheckForDeletion` (byte).
const CHECK_FOR_DELETION: u32 = 0x011d_a4ed;
/// `MessageMenu::bDeletedDuringCheck` (byte).
const DELETED_DURING_CHECK: u32 = 0x011d_a4ee;
/// `MessageMenu::bDeferredCreation` (byte; named by the Xbox PDB's static
/// order, the address is the next one after the two flags above).
const DEFERRED_CREATION: u32 = 0x011d_a4ef;
/// `MessageMenu::iStartIndex` (Xbox PDB static): index of the current entry.
const START_INDEX: u32 = 0x011d_a4f4;
/// `DoIdle`'s function-local static: guard word (bit 0) and the time of the
/// previous check.
const IDLE_GUARD: u32 = 0x011d_a590;
const IDLE_LAST_TIME: u32 = 0x011d_a58c;
/// A byte the destructor sets and `LoadNextMessage` sets to whether the
/// entry's warning context is `0x17` (its reader is not in this unit).
const WARNING_STATE_FLAG_0119F348: u32 = 0x0119_f348;
/// The object `fn_007aa5c0` calls `00aa4c40` on (a pointer to it is stored
/// here).
const OBJECT_POINTER_01202D74: u32 = 0x0120_2d74;

// Callees outside this unit, by address.
const OPERATOR_NEW: u32 = 0x0040_1000;
const INTERFACE_SINGLETON: u32 = 0x004b_7210;
const TILE_READER: u32 = 0x0058_6150;
/// `Tile::ReadFile` (engine map): reader, path.
const TILE_READ_FILE: u32 = 0x00a0_1b00;
/// `Tile::GetMenu` (engine map).
const TILE_GET_MENU: u32 = 0x00a0_3c90;
/// `Tile::GetMenuByClass` (engine map), cdecl.
const TILE_GET_MENU_BY_CLASS: u32 = 0x00a0_9030;
/// `Tile::GetChildByName` (engine map).
const GET_CHILD_BY_NAME: u32 = 0x00a0_3da0;
/// `Tile::TextToTrait` (engine map), cdecl.
const TEXT_TO_TRAIT: u32 = 0x00a0_1860;
const GET_FLOAT_TRAIT: u32 = 0x00a0_11b0;
/// `Tile::GetString` (engine map): tile, trait id.
const GET_STRING_TRAIT: u32 = 0x00a0_11f0;
/// `Tile::IsTrue` (engine map): tile, trait id.
const IS_TRUE_TRAIT: u32 = 0x00a0_1230;
const SET_FLOAT_TRAIT: u32 = 0x00a0_12d0;
const SET_STRING_TRAIT: u32 = 0x00a0_1350;
/// Sets a float trait from an integer: tile, trait id, integer.
const SET_TRAIT_FROM_INT: u32 = 0x0070_0320;
/// `Tile::GetMaximumDepth` (engine map).
const GET_MAXIMUM_DEPTH: u32 = 0x00a0_1530;
const MENU_SET_MENU_TILE: u32 = 0x00a1_dc70;
const MENU_PREP_FOR_VISIBILITY: u32 = 0x00a1_dc20;
const MENU_START_FADE_OUT: u32 = 0x00a1_d910;
const MENU_START_FADE_IN: u32 = 0x00a1_db20;
/// `ListBox<..>::Initialize` (engine map): list, container tile, template.
const LIST_BOX_INITIALIZE: u32 = 0x0075_a0d0;
/// `ListBox<int>::AddItem` (engine map): list, value, text, 0, 0; returns
/// the item's tile.
const LIST_BOX_ADD_ITEM: u32 = 0x0076_4430;
/// `ListBox<int>::Synchronize` (engine map).
const LIST_BOX_SYNCHRONIZE: u32 = 0x0076_4930;
/// The result of the list item selected (reader `007e1110`): list, tile.
const LIST_BOX_VALUE_OF_TILE: u32 = 0x007e_1110;
/// `BSTimer` update at the menu's +0x70.
const TIMER_UPDATE: u32 = 0x0077_1520;
/// Returns the word at +0x14 of its object (the timer's last time, a
/// string's size).
const WORD_AT_0X14: u32 = 0x0082_5c00;
/// Returns the word at +0x24 of its object (the menu's fade state).
const WORD_AT_0X24: u32 = 0x0059_bb30;
/// The same body under another name (a second template instance).
const ARRAY_ELEMENT_ALIAS: u32 = 0x006a_7ad0;
/// `BSSimpleArray` last element address.
const ARRAY_LAST_ELEMENT: u32 = 0x006f_2270;
/// `BSSimpleArray::Remove` (engine map): list, index, flag.
const ARRAY_REMOVE: u32 = 0x006b_f8f0;
/// `BSSimpleArray` insert (list, index, address of the item).
const ARRAY_INSERT: u32 = 0x006f_23d0;
/// `BSSimpleArray::AddUninitialized` (engine map name): list, address of
/// the item to append.
const ARRAY_ADD: u32 = 0x007c_b2e0;
const STRING_DESTROY: u32 = 0x0040_37d0;
/// Constructs a `BSStringT` from a C string.
const STRING_FROM_C_STRING: u32 = 0x0040_c0e0;
/// `BSStringT` assignment of a C string.
const STRING_ASSIGN: u32 = 0x0043_8390;
/// `BSStringT<char>::operator+=` of a C string.
const STRING_APPEND: u32 = 0x0040_4820;
const STRING_LENGTH: u32 = 0x0040_48e0;
/// Copies a C string: destination, size, source (cdecl).
const COPY_C_STRING: u32 = 0x0040_6d30;
/// Compares two C strings (cdecl, zero when equal).
const COMPARE_C_STRINGS: u32 = 0x0040_8b20;
/// Length of a C string (cdecl).
const C_STRING_LENGTH: u32 = 0x0044_a670;
const STD_STRING_FROM_C_STRING: u32 = 0x0044_a4c0;
const STD_STRING_DESTROY: u32 = 0x0044_a540;
const STD_STRING_C_STR: u32 = 0x0044_a560;
const STD_STRING_DATA: u32 = 0x0044_a970;
const STD_STRING_FIND_C_STRING: u32 = 0x0051_03a0;
const STD_STRING_GROW: u32 = 0x0044_a8d0;
const STD_STRING_SET_SIZE: u32 = 0x0044_a880;
/// Move and copy with a destination size (cdecl: dest, size, src, count).
const MEMORY_MOVE: u32 = 0x0044_d580;
const MEMORY_COPY: u32 = 0x0044_ccd0;
/// Throws `std::out_of_range` / `std::length_error` (never returns).
const THROW_OUT_OF_RANGE: u32 = 0x00ec_30e8;
const THROW_LENGTH_ERROR: u32 = 0x00ec_30b0;
/// The value of a game setting object (word at +4, null object gives 0).
const SETTING_VALUE: u32 = 0x0040_3df0;
/// A pointer to the `int` value of an ini-style setting (word at +4).
const SETTING_INT_POINTER: u32 = 0x0043_d4d0;
/// A pointer to the `float` value of a setting (word at +4).
const SETTING_FLOAT_POINTER: u32 = 0x0040_3e20;
/// `Interface::GetTopMenuID` (engine map).
const GET_TOP_MENU_ID: u32 = 0x0070_23c0;
/// `Interface::InDialog` (engine map).
const IN_DIALOG: u32 = 0x0070_50d0;
/// `Interface::SetDialogPause` (engine map), cdecl.
const SET_DIALOG_PAUSE: u32 = 0x0070_5110;
/// The check whether a menu class is on the enter stack.
const ENTER_STACK_CONTAINS: u32 = 0x0071_4f90;
/// `Interface::AddToEnterStack` (engine map), cdecl.
const ADD_TO_ENTER_STACK: u32 = 0x0070_6fb0;
/// `Interface::PopFromEnterStack` (engine map), cdecl.
const POP_FROM_ENTER_STACK: u32 = 0x0070_6fd0;
/// `Interface::QueueMenuCreate` (engine map), cdecl.
const QUEUE_MENU_CREATE: u32 = 0x0070_9470;
/// `Interface::SetGunScopeVisible` (engine map), cdecl.
const SET_GUN_SCOPE_VISIBLE: u32 = 0x0070_9c40;
/// The check `Create` makes on the new menu object.
const MENU_INITIALIZED_CHECK: u32 = 0x007a_bdb0;
/// The sound system instance getter.
const SOUND_SYSTEM: u32 = 0x0045_3a70;
/// `BSAudio::GetSoundHandleByName` (engine map): handle, name, flags.
const GET_SOUND_HANDLE_BY_NAME: u32 = 0x00ad_7550;
/// `BSSoundHandle::Play` (engine map): handle, flag.
const SOUND_HANDLE_PLAY: u32 = 0x00ad_8830;
/// Whether the handle's first word differs from the argument.
const SOUND_HANDLE_DIFFERS: u32 = 0x0076_a3b0;
const SOUND_HANDLE_DESTROY: u32 = 0x0048_3710;
/// The font manager instance getter.
const FONT_MANAGER: u32 = 0x005b_d5b0;
/// `FontManager::CalculateStringDimensions` (engine map): out (3 floats),
/// text, font, maximum width, flag.
const CALCULATE_STRING_DIMENSIONS: u32 = 0x00a1_b020;
/// Float helpers (cdecl, two `float`s, result in `ST0`).
const FLOAT_MAX_OF: u32 = 0x0040_4010;
const FLOAT_MIN_OF: u32 = 0x0040_ebd0;
/// Signed integer maximum (cdecl).
const INT_MAX_OF: u32 = 0x0064_7b70;
/// `_ftol2_sse`: the value is a leading `f64` argument.
const FTOL: u32 = 0x00ec_62c0;
/// `InterfaceManager` screen sizes: width/height as floats and integers.
const SCREEN_WIDTH_FLOAT: u32 = 0x0071_5d40;
const SCREEN_HEIGHT_FLOAT: u32 = 0x0071_5da0;
const SCREEN_WIDTH_INT: u32 = 0x0070_6e50;
const SCREEN_HEIGHT_INT: u32 = 0x0070_6e20;
const MARGIN_WIDTH: u32 = 0x0071_77c0;
const MARGIN_HEIGHT: u32 = 0x0071_7820;
const REFR_GET_TARGET_TYPE: u32 = 0x0057_9280;
const FORM_TYPE: u32 = 0x0040_1170;
const REFR_GET_LOCK: u32 = 0x0056_9160;
const REFR_CHECK_0057_9690: u32 = 0x0057_9690;
const LOCK_CHECK: u32 = 0x0050_21a0;
const REFR_IS_AN_OWNER: u32 = 0x0057_85e0;
const DOOR_CAN_IGNORE_LOCK: u32 = 0x0051_8f00;
const OPEN_CLOSE_STATE: u32 = 0x0047_b250;
const SCRIPT_OF_ITEM: u32 = 0x0041_3f40;
/// The player reference pointer.
const PLAYER: u32 = 0x011d_ea3c;

// Data.
const NPOS: u32 = 0x0101_73f0;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const ONE_DOUBLE: u32 = 0x0101_2070;
const TWO_DOUBLE: u32 = 0x0101_1590;
const THOUSAND_DOUBLE: u32 = 0x0101_7b70;
const TWO_FIFTY_FIVE_DOUBLE: u32 = 0x0101_e568;
const ONE_TWENTY_DOUBLE: u32 = 0x0107_18b8;
const EIGHTY_DOUBLE: u32 = 0x0107_2310;
const KIND_ONE_DOUBLE: u32 = 0x0107_04f0;
const KIND_TWO_DOUBLE: u32 = 0x0107_04e8;
const FLOAT_MAX: u32 = 0x0101_6970;
const HUNDRED_FLOAT: u32 = 0x0101_6410;
/// `"Data\Menus\message_menu.xml"`.
const MENU_FILE: u32 = 0x0107_5724;
/// `"Message Menu Creation Failed... Are your menu and art resources up to
/// date?"`.
const CREATION_FAILED: u32 = 0x0107_56d8;
/// `"MM_ButtonTemplate"`, `"MM_Background"`.
const BUTTON_TEMPLATE: u32 = 0x0107_56c4;
const BACKGROUND_TILE_NAME: u32 = 0x0107_56b4;
/// `"_horbuf"`, `"UIPopUpMessageWindow"`, `"ListItemText"`,
/// `"_MaxMenuWidth"`, `"_MinMenuWidth"`.
const HORIZONTAL_BUFFER_NAME: u32 = 0x0107_5788;
const POPUP_SOUND_NAME: u32 = 0x0107_5770;
const LIST_ITEM_TEXT_NAME: u32 = 0x0107_5760;
const MAX_MENU_WIDTH_NAME: u32 = 0x0107_5750;
const MIN_MENU_WIDTH_NAME: u32 = 0x0107_5740;
/// `""`, `" "`, `";"`.
const EMPTY_STRING: u32 = 0x0101_1584;
const SPACE_STRING: u32 = 0x0102_0770;
const SEMICOLON_STRING: u32 = 0x0106_3d7c;
/// Game setting objects used by the activation choices.
const SETTING_ACTIVATE_TITLE_011D2280: u32 = 0x011d_2280;
const SETTING_011D3708: u32 = 0x011d_3708;
const SETTING_011D4F48: u32 = 0x011d_4f48;
const SETTING_011D38DC: u32 = 0x011d_38dc;
const SETTING_011D45A0: u32 = 0x011d_45a0;
const SETTING_011D22B0: u32 = 0x011d_22b0;
const SETTING_011D29F4: u32 = 0x011d_29f4;
/// Table of setting object pointers indexed by target type.
const SETTING_TABLE: u32 = 0x011d_5160;
/// The setting objects `Create`/`DisableMessageMenu` read.
const SETTING_011C3EA4: u32 = 0x011c_3ea4;
const SETTING_011D3BC8: u32 = 0x011d_3bc8;

// Trait ids (the `Tile::enumTrait` numbers the PC build uses).
const TRAIT_STACKING_TYPE: u32 = 0xfa7;
const TRAIT_DEPTH: u32 = 0xfad;
const TRAIT_VISIBLE: u32 = 0xfa3;
const TRAIT_ALPHA: u32 = 0xfa9;
const TRAIT_STRING: u32 = 0xfc4;
const TRAIT_ICON_STRING: u32 = 0xfcc;
const TRAIT_WIDTH: u32 = 0xfba;
const TRAIT_HEIGHT: u32 = 0xfb0;
const TRAIT_0FB1: u32 = 0xfb1;
const TRAIT_0FB7: u32 = 0xfb7;
const TRAIT_0FAA: u32 = 0xfaa;
const TRAIT_X: u32 = 0xfa1;
const TRAIT_Y: u32 = 0xfa2;
const TRAIT_FADE: u32 = 0x1772;

/// `FLD float; FSTP float`: a copy through the FPU quiets a signalling NaN.
fn fld_fstp(value: f32) -> f32 {
    if value.is_nan() {
        f32::from_bits(value.to_bits() | 0x0040_0000)
    } else {
        value
    }
}

/// `FISTP qword` with truncation: NaN and out-of-range values give the
/// "integer indefinite" `i64::MIN`.
fn fistp_truncate(value: f32) -> i64 {
    if value.is_nan() || value.abs() >= 9.223_372e18 {
        i64::MIN
    } else {
        value.trunc() as i64
    }
}

fn menu_object(e: &Engine) -> u32 {
    e.global(MESSAGE_MENU)
}

/// `pTiles[index]`: the tile pointer at `this + 0x28 + 4 * index`.
fn tile_of(e: &Engine, this: u32, index: u32) -> u32 {
    e.mem.u32(this + 0x28 + 4 * index)
}

fn get_float(e: &mut Engine, tile: u32, id: u32) -> f32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(id))
    )
    .into_ret()
    .f32()
}

/// The menu tile's `max_menu_width` trait (`id`), read at `site` (`0x7A9AEE`: the room for the text;
/// `0x7A9C45`: the menu's widest). JIP's seam there (words: the tile, the trait): answered, its
/// answer (an `f32`'s bits) in place of the trait's value, which is then not read.
fn max_menu_width(e: &mut Engine, site: u32, tile: u32, id: u32) -> f32 {
    match e.site(site, &[tile, id]) {
        Some(bits) => f32::from_bits(bits),
        None => get_float(e, tile, id),
    }
}

fn set_float(e: &mut Engine, tile: u32, id: u32, value: f32, flag: bool) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(tile),
            crate::word_as(id),
            crate::word_as(value),
            crate::word_as(flag)
        )
    );
}

fn set_int(e: &mut Engine, tile: u32, id: u32, value: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(id),
            crate::word_as(value)
        )
    );
}

fn set_string(e: &mut Engine, tile: u32, id: u32, text: u32, flag: bool) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(tile),
            crate::word_as(id),
            crate::word_as(text),
            crate::word_as(flag)
        )
    );
}

fn c_str(e: &mut Engine, string: Ptr<BSStringT>) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, string))
}

/// A new entry: `operator new(0x50)` and the constructor.
fn new_entry(e: &mut Engine) -> Ptr<MessageMenuEntry> {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x50u32))
    )
    .into_ret()
    .u32();
    if object != 0 {
        typed_call!(
            crate::interface::FAMILY,
            0x007a_8850,
            crate::interface::components::messagemenu_message_menu_entry(
                e,
                crate::word_as(Ptr::<()>::new(object))
            )
        )
        .into_ret()
        .ptr()
    } else {
        Ptr::NULL
    }
}

// Typed from 007a8ba0
/// `MessageMenu::Create` (Xbox PDB): builds the menu from
/// `Data\Menus\message_menu.xml`, shows the first queued message and
/// returns whether the menu was created.
///
/// An existing menu of the class is deleted first. When the file does not
/// give a message menu the new object is deleted (if it exists) and the
/// result is false; a menu failing its check prints an error and returns
/// false.
pub fn message_menu_create(e: &mut Engine) -> bool {
    let singleton = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    )
    .into_ret()
    .u32();
    let mut top_menu_set = false;
    let class = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007a_8de0,
        crate::interface::fields::messagemenu_return_constant(e)
    );
    let old = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(class))
    )
    .into_ret()
    .u32();
    if old != 0 {
        e.vcall(old, 0, &args![1u32]);
    }
    if e.call(GET_TOP_MENU_ID, &args![]).u32() != 0 {
        top_menu_set = true;
    }
    let reader = typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(singleton))
    )
    .addr();
    let root = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1b00,
        crate::dispatch::tile_graph::read_file(
            e,
            crate::word_as(reader),
            crate::word_as(MENU_FILE)
        )
    )
    .addr();
    let found = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3c90,
        crate::dispatch::tile_graph::get_menu(e, crate::word_as(root))
    )
    .addr();
    e.set_global(MESSAGE_MENU, found);
    if menu_object(e) != 0 {
        let me = menu_object(e);
        let class_of = e.vcall(me, 0x34, &args![]).u32();
        if class_of
            == engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007a_8de0,
                crate::interface::fields::messagemenu_return_constant(e)
            )
        {
            return create_finish(e, root, top_menu_set);
        }
    }
    if menu_object(e) != 0 {
        let me = menu_object(e);
        if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, me)) != 0 {
            let me = menu_object(e);
            e.vcall(me, 0, &args![1u32]);
        }
    }
    false
}

/// The part of `Create` after the menu of the right class was read.
fn create_finish(e: &mut Engine, root: u32, top_menu_set: bool) -> bool {
    let me = menu_object(e);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_dc70,
        crate::dispatch::menu_archive::set_tile(
            e,
            crate::word_as(me),
            crate::word_as(root),
            crate::word_as(0u32)
        )
    );
    let me = menu_object(e);
    if !typed_call!(
        crate::interface::FAMILY,
        0x007a_bdb0,
        crate::interface::quantity_menu::fn_007abdb0(e, crate::word_as(me))
    )
    .into_ret()
    .bool()
    {
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words CREATION_FAILED);
        return false;
    }
    let kind = get_float(e, root, TRAIT_STACKING_TYPE) as f64;
    let matches = kind == e.global::<f64>(KIND_ONE_DOUBLE) || {
        let again = get_float(e, root, TRAIT_STACKING_TYPE) as f64;
        again == e.global::<f64>(KIND_TWO_DOUBLE)
    };
    if matches {
        let depth = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1530,
            crate::dispatch::tile_graph::get_maximum_depth(e)
        )
        .into_ret()
        .f32();
        set_float(e, root, TRAIT_DEPTH, depth, true);
    }
    let me = menu_object(e);
    let container = e.mem.u32(me + 0x38);
    typed_call!(
        crate::interface::FAMILY,
        0x0075_a0d0,
        crate::interface::methods::list_box_unsigned_int_initialize(
            e,
            crate::word_as(me + 0x40),
            crate::word_as(container),
            crate::word_as(BUTTON_TEMPLATE)
        )
    );
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007a_92a0,
        crate::interface::components::messagemenu_read_global_entry_list(e)
    ))
    .ptr::<()>()
    .is_null()
    {
        let me = menu_object(e);
        typed_call!(
            crate::interface::FAMILY,
            0x007a_92e0,
            crate::interface::messagemenu::message_menu_load_next_message(
                e,
                crate::word_as(Ptr::<()>::new(me))
            )
        );
    }
    if top_menu_set {
        let setting = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(SETTING_011D3BC8))
        )
        .into_ret()
        .u32();
        let value = e.mem.f32(setting);
        let opacity = (fld_fstp(value) as f64 * e.global::<f64>(TWO_FIFTY_FIVE_DOUBLE)) as f32;
        let me = menu_object(e);
        let tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, me));
        let background = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_3da0,
            crate::dispatch::tile::child_by_name(
                e,
                crate::word_as(tile),
                crate::word_as(BACKGROUND_TILE_NAME)
            )
        )
        .addr();
        set_float(e, background, TRAIT_ALPHA, opacity, true);
    }
    if e.call(IN_DIALOG, &args![]).bool() {
        e.call(SET_DIALOG_PAUSE, &args![1u32]);
    }
    let me = menu_object(e);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_dc20,
        crate::dispatch::menu_archive::prepare_visibility(
            e,
            crate::word_as(me),
            crate::word_as(0u32)
        )
    );
    e.call(SET_GUN_SCOPE_VISIBLE, &args![0u32]);
    true
}

// Typed from 007a8e60
/// Queues a message (not named in the engine map; by its body the message
/// box adder). A cdecl function of 15 words: message text, icon file, title
/// (copied), audio override, result callback, first button's result,
/// warning context, first button text, the address of a cursor into the
/// array of further button texts (advanced by 4 for each text read), modal
/// flag, x and y override, seconds visible, background opacity and width
/// override.
///
/// Button texts are `;`-terminated entries with `&` marking a hotkey
/// (moved into the hotkey string). A modal entry goes in front of the first
/// non-modal one, else at the end. Without an open menu (and when not
/// disabled) the menu is created now or queued; otherwise the deferred
/// creation flag is set. Returns true.
#[allow(clippy::too_many_arguments)]
pub fn fn_007a8e60(
    e: &mut Engine,
    message_text: u32,
    icon_filename: u32,
    title: u32,
    audio_override: u32,
    result_callback: u32,
    first_button_result: u8,
    warning_context: u32,
    first_button_text: u32,
    button_cursor: u32,
    is_modal: bool,
    x_position: i32,
    y_position: i32,
    seconds_visible: f32,
    background_opacity: f32,
    width_override: f32,
) -> bool {
    // The exe's frame (`SUB ESP,0x84` under the exception record, then `ESI` and the record
    // link): the buttons string at `EBP-0x18` (+0x80), the button text at `EBP-0x3c` (+0x5c),
    // the hotkey at `EBP-0x6c` (+0x2c) and the queued entry at `EBP-0x10` (+0x88).
    e.with_stack(0x98, |e, frame| {
        let entry = new_entry(e);
        let buttons = frame.addr() + 0x80;
        typed_call!(
            crate::magic::FAMILY,
            0x0040_c0e0,
            crate::magic::lifecycle::construct(
                e,
                crate::word_as(buttons),
                crate::word_as(first_button_text)
            )
        );
        e.set(entry, MessageMenuEntry::fpResultCallback, result_callback);
        e.set(
            entry,
            MessageMenuEntry::cFirstButtonResult,
            first_button_result,
        );
        e.set(entry, MessageMenuEntry::iWarningContext, warning_context);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0043_8390,
            crate::extra_data::object_templates::fn_00438390(
                e,
                crate::word_as(entry),
                crate::word_as(icon_filename)
            )
        );
        typed_call!(
            crate::extra_data::FAMILY,
            0x0043_8390,
            crate::extra_data::object_templates::fn_00438390(
                e,
                crate::word_as(entry.at(MessageMenuEntry::strHotkeys)),
                crate::word_as(EMPTY_STRING)
            )
        );
        typed_call!(
            crate::extra_data::FAMILY,
            0x0043_8390,
            crate::extra_data::object_templates::fn_00438390(
                e,
                crate::word_as(entry.at(MessageMenuEntry::strMessageText)),
                crate::word_as(message_text)
            )
        );
        typed_call!(
            crate::extra_data::FAMILY,
            0x0043_8390,
            crate::extra_data::object_templates::fn_00438390(
                e,
                crate::word_as(entry.at(MessageMenuEntry::strAudioOverride)),
                crate::word_as(audio_override)
            )
        );
        e.set(entry, MessageMenuEntry::bIsModal, is_modal as u8);
        e.set(entry, MessageMenuEntry::iXPosOverride, x_position);
        e.set(entry, MessageMenuEntry::iYPosOverride, y_position);
        let milliseconds = (seconds_visible as f64 * e.global::<f64>(THOUSAND_DOUBLE)) as f32;
        e.set(entry, MessageMenuEntry::fMillisecondsVisible, milliseconds);
        if background_opacity as f64 > e.global::<f64>(ZERO_DOUBLE) {
            let scaled =
                (background_opacity as f64 * e.global::<f64>(TWO_FIFTY_FIVE_DOUBLE)) as f32;
            e.set(entry, MessageMenuEntry::fBackgroundTextureOpacity, scaled);
        }
        let width = fistp_truncate(width_override) as u32;
        e.set(entry, MessageMenuEntry::uiWidthOverride, width);

        let title_length = if title != 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x0044_a670,
                crate::forms::debug_string::text_length(e, crate::word_as(title))
            )
            .into_ret()
            .i32()
        } else {
            0
        };
        if title_length > 0 {
            let copy = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as((title_length + 1) as u32))
            )
            .into_ret()
            .u32();
            e.set(entry, MessageMenuEntry::strTitle, Ptr::new(copy));
            let destination = e.get(entry, MessageMenuEntry::strTitle);
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(destination),
                    crate::word_as((title_length + 1) as u32),
                    crate::word_as(title)
                )
            );
        } else {
            e.set(entry, MessageMenuEntry::strTitle, Ptr::NULL);
        }

        while typed_call!(
            crate::magic::FAMILY,
            0x0040_48e0,
            crate::magic::methods::effectitem_query_offset(e, crate::word_as(buttons))
        )
        .into_ret()
        .u32()
            > 0
        {
            let text = c_str(e, Ptr::new(buttons));
            let work = frame.addr() + 0x5c;
            typed_call!(
                crate::forms::FAMILY,
                0x0044_a4c0,
                crate::forms::debug_string::construct_from_text(
                    e,
                    crate::word_as(work),
                    crate::word_as(text)
                )
            );
            parse_button_text(e, entry, work, frame.addr() + 0x2c);
            typed_call!(
                crate::magic::FAMILY,
                0x0040_4820,
                crate::magic::operations::bs_string_append(
                    e,
                    crate::word_as(entry.at(MessageMenuEntry::strButtonsText)),
                    crate::word_as(SEMICOLON_STRING)
                )
            );
            let cursor = e.mem.u32(button_cursor);
            e.mem.set_u32(button_cursor, cursor.wrapping_add(4));
            let current = e.mem.u32(button_cursor);
            let next = e.mem.u32(current.wrapping_sub(4));
            typed_call!(
                crate::extra_data::FAMILY,
                0x0043_8390,
                crate::extra_data::object_templates::fn_00438390(
                    e,
                    crate::word_as(buttons),
                    crate::word_as(next)
                )
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0044_a540,
                crate::forms::debug_string::destruct(e, crate::word_as(work))
            );
        }

        queue_entry(e, entry, frame.addr() + 0x88);

        if menu_object(e) == 0 && e.global::<u8>(DISABLE_MESSAGE_MENU) == 0 {
            if !e.call(IN_DIALOG, &args![]).bool() || is_modal {
                let setting = typed_call!(
                    crate::multibound::FAMILY,
                    0x0043_d4d0,
                    crate::multibound::getters::setting_value(e, crate::word_as(SETTING_011C3EA4))
                )
                .into_ret()
                .u32();
                if e.mem.i32(setting) > 1 {
                    let not_modal = typed_call!(
                        crate::interface::FAMILY,
                        0x007a_9280,
                        crate::interface::records::get_message_menu_entry_b_is_modal(
                            e,
                            crate::word_as(entry)
                        )
                    )
                    .into_ret()
                    .u8()
                        == 0;
                    e.call(
                        QUEUE_MENU_CREATE,
                        &args![7u32, 0u32, 0u32, 0u32, 1u32, not_modal as u32],
                    );
                } else {
                    typed_call!(
                        crate::interface::FAMILY,
                        0x007a_8ba0,
                        crate::interface::messagemenu::message_menu_create(e)
                    )
                    .into_ret()
                    .bool();
                }
            } else {
                e.set_global(DEFERRED_CREATION, 1u8);
            }
        } else {
            e.set_global(DEFERRED_CREATION, 1u8);
        }
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(buttons))
        );
        true
    })
}

/// The `&` hotkey handling shared by the two button text parsers: the
/// character after `&` goes to the hotkey string and the `&` is erased;
/// the text (unless it is a single space) is appended to the buttons text;
/// the caller appends the `;`. `key` is the caller's local for the hotkey.
fn parse_button_text(e: &mut Engine, entry: Ptr<MessageMenuEntry>, work: u32, key: u32) {
    let amp = e
        .inline_helper()
        .call(0x007a_afe0, &engine_core::args![work, 0x26u32, 0u32])
        .u32();
    if amp != e.global::<u32>(NPOS) {
        let sub = e
            .inline_helper()
            .call(
                0x007a_b000,
                &engine_core::args![work, key, amp.wrapping_add(1), 1u32],
            )
            .u32();
        let key_text = typed_call!(
            crate::forms::FAMILY,
            0x0044_a560,
            crate::forms::debug_string::c_str(e, crate::word_as(sub))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::magic::FAMILY,
            0x0040_4820,
            crate::magic::operations::bs_string_append(
                e,
                crate::word_as(entry.at(MessageMenuEntry::strHotkeys)),
                crate::word_as(key_text)
            )
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0044_a540,
            crate::forms::debug_string::destruct(e, crate::word_as(key))
        );
        typed_call!(
            crate::interface::FAMILY,
            0x007a_af80,
            crate::interface::operations::messagemenu_query_c_string_length(
                e,
                crate::word_as(work),
                crate::word_as(amp),
                crate::word_as(1u32),
                crate::word_as(EMPTY_STRING)
            )
        );
    }
    let current = typed_call!(
        crate::forms::FAMILY,
        0x0044_a560,
        crate::forms::debug_string::c_str(e, crate::word_as(work))
    )
    .into_ret()
    .u32();
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0040_8b20,
        crate::dispatch::forward::forward_strcmp(
            e,
            crate::word_as(current),
            crate::word_as(SPACE_STRING)
        )
    )
    .into_ret()
    .i32()
        != 0
    {
        let again = typed_call!(
            crate::forms::FAMILY,
            0x0044_a560,
            crate::forms::debug_string::c_str(e, crate::word_as(work))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::magic::FAMILY,
            0x0040_4820,
            crate::magic::operations::bs_string_append(
                e,
                crate::word_as(entry.at(MessageMenuEntry::strButtonsText)),
                crate::word_as(again)
            )
        );
    }
}

/// Puts the entry into the queue: in front of the first non-modal entry
/// when it is modal, else at the end (`007a8e60`). `slot` is the caller's local for the entry.
fn queue_entry(e: &mut Engine, entry: Ptr<MessageMenuEntry>, slot: u32) {
    e.mem.set_u32(slot, entry.addr());
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, ENTRY_LIST)) != 0 {
        let mut index = 0u32;
        while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, ENTRY_LIST)) {
            let element = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, ENTRY_LIST, index)
            );
            let existing = e.mem.u32(element);
            if typed_call!(
                crate::interface::FAMILY,
                0x007a_9280,
                crate::interface::records::get_message_menu_entry_b_is_modal(
                    e,
                    crate::word_as(Ptr::<()>::new(existing))
                )
            )
            .into_ret()
            .u8()
                == 0
                && typed_call!(
                    crate::interface::FAMILY,
                    0x007a_9280,
                    crate::interface::records::get_message_menu_entry_b_is_modal(
                        e,
                        crate::word_as(entry)
                    )
                )
                .into_ret()
                .u8()
                    != 0
            {
                typed_call!(
                    crate::ai::FAMILY,
                    0x006f_23d0,
                    crate::ai::actor_state::bs_simple_array_update_append(
                        e,
                        crate::word_as(ENTRY_LIST),
                        crate::word_as(index),
                        crate::word_as(slot)
                    )
                );
                break;
            }
            let element = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, ENTRY_LIST, index)
            );
            let last = typed_call!(
                crate::pathing::FAMILY,
                0x006f_2270,
                crate::pathing::unplaced_a_011::array_last_element(e, crate::word_as(ENTRY_LIST))
            )
            .into_ret()
            .u32();
            if e.mem.u32(element) == e.mem.u32(last) {
                typed_call!(
                    crate::ai::FAMILY,
                    0x007c_b2e0,
                    crate::ai::components::hitdata_update_array_reserve_slot(
                        e,
                        crate::word_as(ENTRY_LIST),
                        crate::word_as(slot)
                    )
                );
                break;
            }
            index += 1;
        }
    } else {
        typed_call!(
            crate::ai::FAMILY,
            0x007c_b2e0,
            crate::ai::components::hitdata_update_array_reserve_slot(
                e,
                crate::word_as(ENTRY_LIST),
                crate::word_as(slot)
            )
        );
    }
}

// Typed from 007a92e0
/// `MessageMenu::LoadNextMessage` (Xbox PDB): lays out the current entry:
/// plays its sound, sets the title, message, icon and button texts, builds
/// the button list, measures the texts to size the tiles, places the menu
/// (at the entry's override or centered) and sets the background opacity.
///
/// Measured widths come from `FontManager::CalculateStringDimensions`
/// (first float of its 3-float result); the modal entries are put on the
/// enter stack, the others taken off it.
pub fn message_menu_load_next_message(e: &mut Engine, this: Ptr<MessageMenu>) {
    let cur = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007a_92a0,
        crate::interface::components::messagemenu_read_global_entry_list(e)
    ))
    .ptr();
    if cur.is_null() {
        return;
    }
    let this = this.addr();
    // The exe's frame (`SUB ESP,0x1d8` under the exception record, then the record link): the
    // sound handles at `EBP-0xc0` (+0x128, the custom check), `EBP-0xcc` (+0x11c, the custom
    // sound) and `EBP-0xd8` (+0x110, the default one), the measured sizes at `EBP-0xe4`
    // (+0x104, the title), `EBP-0x10c` (+0xdc, a button) and `EBP-0x38` (+0x1b0, the text), the
    // button list at `EBP-0x6c` (+0x17c), the piece at `EBP-0x88` (+0x160) and its copy at
    // `EBP-0x100` (+0xe8).
    e.with_stack(0x1e8, |e, frame| {
        let local = |offset: u32| frame.addr() + offset;
        let mut title_width = 0.0f32;
        let mut height_sum = 0.0f32;
        let id = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(HORIZONTAL_BUFFER_NAME))
        )
        .into_ret()
        .u32();
        let menu_tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
        let margin = get_float(e, menu_tile, id);
        let margin_twice = (x87_step(margin as f64) * 2.0).value();
        let width_override = e.get(cur, MessageMenuEntry::uiWidthOverride);
        let override_float = width_override as f32;
        let audio = cur.at(MessageMenuEntry::strAudioOverride);

        // The sound.
        let mut custom_valid = false;
        if typed_call!(
            crate::magic::FAMILY,
            0x0040_48e0,
            crate::magic::methods::effectitem_query_offset(e, crate::word_as(audio))
        )
        .into_ret()
        .u32()
            > 0
        {
            let handle = local(0x128);
            let name = c_str(e, audio);
            let system = typed_call!(
                crate::game_update::FAMILY,
                0x0045_3a70,
                crate::game_update::readers::audio(e)
            )
            .into_ret()
            .u32();
            let made = e
                .call(
                    GET_SOUND_HANDLE_BY_NAME,
                    &args![system, handle, name, 0x121u32],
                )
                .u32();
            custom_valid = typed_call!(
                crate::interface::FAMILY,
                0x0076_a3b0,
                crate::interface::methods::hackingmenu_get(
                    e,
                    crate::word_as(made),
                    crate::word_as(u32::MAX)
                )
            )
            .into_ret()
            .bool();
            typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
            );
        }
        let handle = if custom_valid {
            local(0x11c)
        } else {
            local(0x110)
        };
        let name = if custom_valid {
            c_str(e, audio)
        } else {
            POPUP_SOUND_NAME
        };
        let system = typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        )
        .into_ret()
        .u32();
        let made = e
            .call(
                GET_SOUND_HANDLE_BY_NAME,
                &args![system, handle, name, 0x121u32],
            )
            .u32();
        typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(made), crate::word_as(0u32))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );

        // The message text.
        let text = c_str(e, cur.at(MessageMenuEntry::strMessageText));
        let me = menu_object(e);
        let message_tile = e.mem.u32(me + 0x34);
        set_string(e, message_tile, TRAIT_STRING, text, true);

        // The title.
        let out = local(0x104);
        let title = e.get(cur, MessageMenuEntry::strTitle);
        if !title.is_null() {
            let title_tile = tile_of(e, menu_object(e), 1);
            set_string(e, title_tile, TRAIT_STRING, title.addr(), true);
            let title_tile = tile_of(e, menu_object(e), 1);
            set_int(e, title_tile, TRAIT_VISIBLE, 1);
            let measured = if width_override > 0 {
                override_float
            } else {
                let title_tile = tile_of(e, menu_object(e), 1);
                get_float(e, title_tile, TRAIT_WIDTH)
            };
            let maximum = if measured as f64 == 0.0 {
                e.global::<f32>(FLOAT_MAX)
            } else {
                measured
            };
            let font = typed_call!(
                crate::scripts::FAMILY,
                0x005b_d5b0,
                crate::scripts::fields::tesscriptfunctions_read_debug_line_array(e)
            )
            .into_ret()
            .u32();
            let _title_tile = e.mem.u32(e.global::<u32>(MESSAGE_MENU) + 0x2c);
            let font_id = 6;
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_b020,
                crate::dispatch::text_layout::manager_calculate_string_dimensions(
                    e,
                    crate::word_as(font),
                    crate::word_as(out),
                    crate::word_as(title.addr()),
                    crate::word_as(font_id),
                    crate::word_as(maximum),
                    crate::word_as(0u32)
                )
            );
            title_width = e.mem.f32(out);
            let extra = if width_override > 0 {
                0.0
            } else {
                e.global::<f32>(HUNDRED_FLOAT)
            };
            title_width = (title_width as f64 + extra as f64) as f32;
        } else {
            let title_tile = tile_of(e, menu_object(e), 1);
            set_int(e, title_tile, TRAIT_VISIBLE, 0);
        }

        // The buttons. The list is emptied first on every message (007a9648..007a9654, slot
        // 0x1c, unguarded): an empty list only has its counts and highlight cleared.
        let mut widest = 0i32;
        let mut button_heights = 0.0f32;
        e.vcall(this + 0x40, 0x1c, &args![]);
        let buttons_text = c_str(e, cur.at(MessageMenuEntry::strButtonsText));
        if buttons_text != 0 {
            let list = local(0x17c);
            typed_call!(
                crate::forms::FAMILY,
                0x0044_a4c0,
                crate::forms::debug_string::construct_from_text(
                    e,
                    crate::word_as(list),
                    crate::word_as(buttons_text)
                )
            );
            let mut position = 0u32;
            let mut index = 0u32;
            loop {
                let size = typed_call!(
                    crate::scene::FAMILY,
                    0x0082_5c00,
                    crate::scene::frame::word_at_14(e, crate::word_as(list))
                )
                .into_ret()
                .u32();
                if position >= size.wrapping_sub(1) {
                    break;
                }
                let semicolon = typed_call!(
                    crate::forms::FAMILY,
                    0x0051_03a0,
                    crate::forms::operations::query_c_string_length(
                        e,
                        crate::word_as(list),
                        crate::word_as(SEMICOLON_STRING),
                        crate::word_as(position)
                    )
                )
                .into_ret()
                .u32();
                let piece = local(0x160);
                e.inline_helper().call(
                    0x007a_b000,
                    &engine_core::args![list, piece, position, semicolon.wrapping_sub(position)],
                );
                if typed_call!(
                    crate::scene::FAMILY,
                    0x0082_5c00,
                    crate::scene::frame::word_at_14(e, crate::word_as(piece))
                )
                .into_ret()
                .u32()
                    > 0
                {
                    let semicolon = typed_call!(
                        crate::forms::FAMILY,
                        0x0051_03a0,
                        crate::forms::operations::query_c_string_length(
                            e,
                            crate::word_as(list),
                            crate::word_as(SEMICOLON_STRING),
                            crate::word_as(position)
                        )
                    )
                    .into_ret()
                    .u32();
                    let copy = local(0xe8);
                    e.inline_helper().call(
                        0x007a_b000,
                        &engine_core::args![list, copy, position, semicolon.wrapping_sub(position)],
                    );
                    let item_text = typed_call!(
                        crate::forms::FAMILY,
                        0x0044_a560,
                        crate::forms::debug_string::c_str(e, crate::word_as(copy))
                    )
                    .into_ret()
                    .u32();
                    let value = (e.get(cur, MessageMenuEntry::cFirstButtonResult) as i8 as i32)
                        .wrapping_add(index as i32);
                    let me = menu_object(e);
                    let line_tile = typed_call!(
                        crate::interface::FAMILY,
                        0x0076_4430,
                        crate::interface::inventory_dialog::list_box_int_add_item(
                            e,
                            crate::word_as(me + 0x40),
                            crate::word_as(value),
                            crate::word_as(item_text),
                            crate::word_as(0u32),
                            crate::word_as(0u32)
                        )
                    )
                    .into_ret()
                    .u32();
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0044_a540,
                        crate::forms::debug_string::destruct(e, crate::word_as(copy))
                    );
                    let text_tile = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_3da0,
                        crate::dispatch::tile::child_by_name(
                            e,
                            crate::word_as(line_tile),
                            crate::word_as(LIST_ITEM_TEXT_NAME)
                        )
                    )
                    .addr();
                    set_int(e, line_tile, TRAIT_0FAA, 7);
                    if text_tile != 0 {
                        let measured = if width_override > 0 {
                            override_float
                        } else {
                            get_float(e, text_tile, TRAIT_WIDTH)
                        };
                        let measured = if measured as f64 == 0.0 {
                            e.global::<f32>(FLOAT_MAX)
                        } else {
                            measured
                        };
                        let string = typed_call!(
                            crate::dispatch::FAMILY,
                            0x00a0_11f0,
                            crate::dispatch::tile::get_string(
                                e,
                                crate::word_as(text_tile),
                                crate::word_as(TRAIT_STRING)
                            )
                        )
                        .addr();
                        let font = typed_call!(
                            crate::scripts::FAMILY,
                            0x005b_d5b0,
                            crate::scripts::fields::tesscriptfunctions_read_debug_line_array(e)
                        )
                        .into_ret()
                        .u32();
                        let font_id = 2;
                        typed_call!(
                            crate::dispatch::FAMILY,
                            0x00a1_b020,
                            crate::dispatch::text_layout::manager_calculate_string_dimensions(
                                e,
                                crate::word_as(font),
                                crate::word_as(local(0xdc)),
                                crate::word_as(string),
                                crate::word_as(font_id),
                                crate::word_as(measured),
                                crate::word_as(0u32)
                            )
                        );
                        let width = e.mem.f32(local(0xdc));
                        let truncated = typed_call!(
                            crate::crt::FAMILY,
                            0x00ec_62c0,
                            crate::crt::math::ftol2_sse(e, width as f64)
                        )
                        .into_ret()
                        .i32();
                        widest = typed_call!(
                            crate::forms::FAMILY,
                            0x0064_7b70,
                            crate::forms::methods::object_get_3(
                                e,
                                crate::word_as(widest),
                                crate::word_as(truncated)
                            )
                        )
                        .into_ret()
                        .i32();
                    }
                    let height = get_float(e, line_tile, TRAIT_HEIGHT);
                    button_heights = (height as f64 + button_heights as f64) as f32;
                }
                position = typed_call!(
                    crate::forms::FAMILY,
                    0x0051_03a0,
                    crate::forms::operations::query_c_string_length(
                        e,
                        crate::word_as(list),
                        crate::word_as(SEMICOLON_STRING),
                        crate::word_as(position)
                    )
                )
                .into_ret()
                .u32();
                let size = typed_call!(
                    crate::scene::FAMILY,
                    0x0082_5c00,
                    crate::scene::frame::word_at_14(e, crate::word_as(list))
                )
                .into_ret()
                .u32();
                if position < size.wrapping_sub(1) {
                    position += 1;
                }
                typed_call!(
                    crate::forms::FAMILY,
                    0x0044_a540,
                    crate::forms::debug_string::destruct(e, crate::word_as(piece))
                );
                index += 1;
            }
            typed_call!(
                crate::forms::FAMILY,
                0x0044_a540,
                crate::forms::debug_string::destruct(e, crate::word_as(list))
            );
        }

        // The icon.
        if typed_call!(
            crate::magic::FAMILY,
            0x0040_48e0,
            crate::magic::methods::effectitem_query_offset(e, crate::word_as(cur))
        )
        .into_ret()
        .u32()
            > 0
        {
            let icon = c_str(e, cur.at(MessageMenuEntry::strIconFilename));
            let icon_tile = tile_of(e, menu_object(e), 2);
            set_string(e, icon_tile, TRAIT_ICON_STRING, icon, true);
            let icon_tile = tile_of(e, menu_object(e), 2);
            set_int(e, icon_tile, TRAIT_VISIBLE, 1);
            let plus = (x87_step(height_sum as f64) + e.global::<f64>(ONE_TWENTY_DOUBLE)).single();
            height_sum = if width_override > 0 {
                typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_ebd0,
                    crate::draw_f::helpers::float_min(
                        e,
                        crate::word_as(plus),
                        crate::word_as(override_float)
                    )
                )
                .into_ret()
                .f32()
            } else {
                plus
            };
        } else {
            let icon_tile = tile_of(e, menu_object(e), 2);
            set_int(e, icon_tile, TRAIT_VISIBLE, 0);
        }

        // The width of the button list.
        let wide = (x87_step(widest as f64) + e.global::<f64>(EIGHTY_DOUBLE)).single();
        let list_width = if width_override > 0 {
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_ebd0,
                crate::draw_f::helpers::float_min(
                    e,
                    crate::word_as(wide),
                    crate::word_as(override_float)
                )
            )
            .into_ret()
            .f32()
        } else {
            wide
        };
        let button_tile = tile_of(e, menu_object(e), 4);
        set_float(e, button_tile, TRAIT_HEIGHT, button_heights, false);
        let button_tile = tile_of(e, menu_object(e), 4);
        set_float(e, button_tile, TRAIT_0FB1, list_width, false);
        let me = menu_object(e);
        typed_call!(
            crate::interface::FAMILY,
            0x0076_4930,
            crate::interface::inventory_dialog::list_box_int_synchronize(
                e,
                crate::word_as(me + 0x40)
            )
        );
        let sum = (margin_twice + list_width as f64) as f32;
        let list_width = if width_override > 0 {
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_ebd0,
                crate::draw_f::helpers::float_min(
                    e,
                    crate::word_as(sum),
                    crate::word_as(override_float)
                )
            )
            .into_ret()
            .f32()
        } else {
            sum
        };

        // The room for the message text.
        let room = if width_override > 0 {
            let screen = typed_call!(
                crate::interface::FAMILY,
                0x0071_5d40,
                crate::interface::interface_manager::interface_manager_get_screen_width(e)
            )
            .into_ret()
            .f64();
            let divisor = e.call(SCREEN_WIDTH_INT, &args![]).f64();
            ((x87_step(width_override as f64) / divisor) * screen).single()
        } else {
            let id = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(MAX_MENU_WIDTH_NAME))
            )
            .into_ret()
            .u32();
            let menu_tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
            max_menu_width(e, 0x007a_9aee, menu_tile, id)
        };
        let mut room = (room as f64 - margin_twice) as f32;
        let icon_tile = tile_of(e, menu_object(e), 2);
        if typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1230,
            crate::dispatch::tile::is_true(
                e,
                crate::word_as(icon_tile),
                crate::word_as(TRAIT_VISIBLE)
            )
        )
        .into_ret()
        .bool()
        {
            room = (x87_step(room as f64) - e.global::<f64>(ONE_TWENTY_DOUBLE)).single();
        }
        let message_tile = tile_of(e, menu_object(e), 3);
        set_float(e, message_tile, TRAIT_WIDTH, room, true);
        let message_tile = tile_of(e, menu_object(e), 3);
        let room_now = get_float(e, message_tile, TRAIT_WIDTH);
        let text = c_str(e, cur.at(MessageMenuEntry::strMessageText));
        let font = typed_call!(
            crate::scripts::FAMILY,
            0x005b_d5b0,
            crate::scripts::fields::tesscriptfunctions_read_debug_line_array(e)
        )
        .into_ret()
        .u32();
        let _message_text = e.mem.u32(e.global::<u32>(MESSAGE_MENU) + 0x34);
        let font_id = 2;
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_b020,
            crate::dispatch::text_layout::manager_calculate_string_dimensions(
                e,
                crate::word_as(font),
                crate::word_as(local(0x1b0)),
                crate::word_as(text),
                crate::word_as(font_id),
                crate::word_as(room_now),
                crate::word_as(0u32)
            )
        );
        let measured_width = e.mem.f32(local(0x1b0));
        let lines = e.mem.f32(local(0x1b0) + 8);
        height_sum =
            ((x87_step(margin_twice) + measured_width as f64) + height_sum as f64).single();
        let style = if lines as f64 > e.global::<f64>(ONE_DOUBLE) {
            1
        } else {
            2
        };
        let title_tile = tile_of(e, menu_object(e), 1);
        set_int(e, title_tile, TRAIT_0FB7, style);
        let message_tile = tile_of(e, menu_object(e), 3);
        set_int(e, message_tile, TRAIT_0FB7, style);

        // The menu's width.
        let menu_width = if e.get(cur, MessageMenuEntry::uiWidthOverride) == 0 {
            let wider = typed_call!(
                crate::draw_f::FAMILY,
                0x0040_4010,
                crate::draw_f::helpers::float_max(
                    e,
                    crate::word_as(title_width),
                    crate::word_as(height_sum)
                )
            )
            .into_ret()
            .f32();
            let menu_width = typed_call!(
                crate::draw_f::FAMILY,
                0x0040_4010,
                crate::draw_f::helpers::float_max(
                    e,
                    crate::word_as(wider),
                    crate::word_as(list_width)
                )
            )
            .into_ret()
            .f32();
            let id = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(MAX_MENU_WIDTH_NAME))
            )
            .into_ret()
            .u32();
            let menu_tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
            let maximum = max_menu_width(e, 0x007a_9c45, menu_tile, id);
            let menu_width = typed_call!(
                crate::draw_f::FAMILY,
                0x0040_ebd0,
                crate::draw_f::helpers::float_min(
                    e,
                    crate::word_as(menu_width),
                    crate::word_as(maximum)
                )
            )
            .into_ret()
            .f32();
            let id = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(MIN_MENU_WIDTH_NAME))
            )
            .into_ret()
            .u32();
            let menu_tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
            let minimum = get_float(e, menu_tile, id);
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_4010,
                crate::draw_f::helpers::float_max(
                    e,
                    crate::word_as(menu_width),
                    crate::word_as(minimum)
                )
            )
            .into_ret()
            .f32()
        } else {
            let screen = typed_call!(
                crate::interface::FAMILY,
                0x0071_5d40,
                crate::interface::interface_manager::interface_manager_get_screen_width(e)
            )
            .into_ret()
            .f64();
            let divisor = e.call(SCREEN_WIDTH_INT, &args![]).f64();
            let width = e.get(cur, MessageMenuEntry::uiWidthOverride) as f64;
            let menu_width = ((x87_step(width) / divisor) * screen).single();
            let screen = typed_call!(
                crate::interface::FAMILY,
                0x0071_5d40,
                crate::interface::interface_manager::interface_manager_get_screen_width(e)
            )
            .into_ret()
            .f64();
            let border = typed_call!(
                crate::interface::FAMILY,
                0x0071_77c0,
                crate::interface::interface_manager_p2::fn_007177c0(e)
            )
            .into_ret()
            .f64();
            let limit = (x87_step(screen) - x87_step(border) * 2.0).single();
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_ebd0,
                crate::draw_f::helpers::float_min(
                    e,
                    crate::word_as(menu_width),
                    crate::word_as(limit)
                )
            )
            .into_ret()
            .f32()
        };
        let outer = tile_of(e, menu_object(e), 0);
        set_float(e, outer, TRAIT_0FB1, menu_width, true);
        e.set_global(
            WARNING_STATE_FLAG_0119F348,
            (e.get(cur, MessageMenuEntry::iWarningContext) == 0x17) as u8,
        );
        let menu_tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
        set_int(e, menu_tile, TRAIT_FADE, 0);
        let menu_tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
        set_int(e, menu_tile, TRAIT_VISIBLE, 1);

        if typed_call!(
            crate::interface::FAMILY,
            0x007a_9280,
            crate::interface::records::get_message_menu_entry_b_is_modal(e, crate::word_as(cur))
        )
        .into_ret()
        .u8()
            == 0
        {
            place_message(e, this, cur);
        } else {
            let outer = tile_of(e, menu_object(e), 0);
            set_float(e, outer, TRAIT_ALPHA, 1.0, true);
            let class = e.vcall(this, 0x34, &args![]).u32();
            let singleton = typed_call!(
                crate::game_update::FAMILY,
                0x004b_7210,
                crate::game_update::readers::platform_swap_word(e)
            )
            .into_ret()
            .u32();
            if !typed_call!(
                crate::interface::FAMILY,
                0x0071_4f90,
                crate::interface::interface_manager::fn_00714f90(
                    e,
                    crate::word_as(singleton),
                    crate::word_as(class)
                )
            )
            .into_ret()
            .bool()
            {
                let class = e.vcall(this, 0x34, &args![]).u32();
                e.call(ADD_TO_ENTER_STACK, &args![class, 0u32]);
            }
        }
        let background = tile_of(e, menu_object(e), 5);
        let opacity = fld_fstp(e.get(cur, MessageMenuEntry::fBackgroundTextureOpacity));
        set_float(e, background, TRAIT_ALPHA, opacity, true);
    });
}

/// The non-modal placement of `LoadNextMessage`: hides the menu's alpha,
/// takes the class off the enter stack and centers the outer tile, or puts
/// it at the entry's x/y override (a fraction of the screen, kept on screen).
fn place_message(e: &mut Engine, this: u32, cur: Ptr<MessageMenuEntry>) {
    let outer = tile_of(e, menu_object(e), 0);
    set_float(e, outer, TRAIT_ALPHA, 0.0, true);
    let class = e.vcall(this, 0x34, &args![]).u32();
    let singleton = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    )
    .into_ret()
    .u32();
    if typed_call!(
        crate::interface::FAMILY,
        0x0071_4f90,
        crate::interface::interface_manager::fn_00714f90(
            e,
            crate::word_as(singleton),
            crate::word_as(class)
        )
    )
    .into_ret()
    .bool()
    {
        let class = e.vcall(this, 0x34, &args![]).u32();
        e.call(POP_FROM_ENTER_STACK, &args![class, 1u32]);
    }
    let screen_x = typed_call!(
        crate::interface::FAMILY,
        0x0071_5d40,
        crate::interface::interface_manager::interface_manager_get_screen_width(e)
    )
    .into_ret()
    .f32();
    let outer = tile_of(e, menu_object(e), 0);
    let width = get_float(e, outer, TRAIT_0FB1);
    let screen_y = typed_call!(
        crate::interface::FAMILY,
        0x0071_5da0,
        crate::interface::interface_manager::fn_00715da0(e)
    )
    .into_ret()
    .f32();
    let outer = tile_of(e, menu_object(e), 0);
    let height = get_float(e, outer, TRAIT_HEIGHT);
    let two = e.global::<f64>(TWO_DOUBLE);
    let mut x = ((x87_step(screen_x as f64) - width as f64) / two).single();
    let mut y = ((x87_step(screen_y as f64) - height as f64) / two).single();
    let x_override = e.get(cur, MessageMenuEntry::iXPosOverride);
    if x_override > -1 {
        let divisor = e.call(SCREEN_WIDTH_INT, &args![]).f64();
        let wanted = ((x87_step(x_override as f64) / divisor) * screen_x as f64).single();
        let border = typed_call!(
            crate::interface::FAMILY,
            0x0071_77c0,
            crate::interface::interface_manager_p2::fn_007177c0(e)
        )
        .into_ret()
        .f32();
        x = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_4010,
            crate::draw_f::helpers::float_max(e, crate::word_as(wanted), crate::word_as(border))
        )
        .into_ret()
        .f32();
        let border = typed_call!(
            crate::interface::FAMILY,
            0x0071_77c0,
            crate::interface::interface_manager_p2::fn_007177c0(e)
        )
        .into_ret()
        .f64();
        let limit = ((x87_step(screen_x as f64) - width as f64) - border).single();
        x = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_ebd0,
            crate::draw_f::helpers::float_min(e, crate::word_as(x), crate::word_as(limit))
        )
        .into_ret()
        .f32();
    }
    let y_override = e.get(cur, MessageMenuEntry::iYPosOverride);
    if y_override > -1 {
        let divisor = e.call(SCREEN_HEIGHT_INT, &args![]).f64();
        let wanted = ((x87_step(y_override as f64) / divisor) * screen_y as f64).single();
        let border = typed_call!(
            crate::interface::FAMILY,
            0x0071_7820,
            crate::interface::control::interfacemanager_query_record(e)
        )
        .into_ret()
        .f32();
        y = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_4010,
            crate::draw_f::helpers::float_max(e, crate::word_as(wanted), crate::word_as(border))
        )
        .into_ret()
        .f32();
        let border = typed_call!(
            crate::interface::FAMILY,
            0x0071_7820,
            crate::interface::control::interfacemanager_query_record(e)
        )
        .into_ret()
        .f64();
        let limit = ((x87_step(screen_y as f64) - height as f64) - border).single();
        y = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_ebd0,
            crate::draw_f::helpers::float_min(e, crate::word_as(y), crate::word_as(limit))
        )
        .into_ret()
        .f32();
    }
    let outer = tile_of(e, menu_object(e), 0);
    set_float(e, outer, TRAIT_X, x, true);
    let outer = tile_of(e, menu_object(e), 0);
    set_float(e, outer, TRAIT_Y, y, true);
}

// Typed from 007aa070
/// `MessageMenu::DoClick` (Xbox PDB): a click on button `id` (a tile pointer
/// is taken from `pTiles[id]` for ids 0..6 when none is given). Id 7 is a
/// button of the list: its value goes to the interface's message menu
/// result, the current entry's callback runs and the queue head is cleared
/// (unless the callback deleted the menu).
pub fn message_menu_do_click(e: &mut Engine, this: Ptr<MessageMenu>, id: i32, tile: u32) {
    let mut tile = tile;
    if tile == 0 && (0..6).contains(&id) {
        tile = e.mem.u32(this.addr() + 0x28 + 4 * id as u32);
    }
    if id == 7 && tile != 0 {
        let value = typed_call!(
            crate::interface::FAMILY,
            0x007e_1110,
            crate::interface::stats_menu::fn_007e1110(
                e,
                crate::word_as(this.addr() + 0x40),
                crate::word_as(tile)
            )
        )
        .into_ret()
        .u32();
        let singleton = typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::platform_swap_word(e)
        )
        .into_ret()
        .u32();
        e.mem.set_u8(singleton + 0xe4, value as u8);
        e.set_global(CHECK_FOR_DELETION, 1u8);
        if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007a_92a0,
            crate::interface::components::messagemenu_read_global_entry_list(e)
        ))
        .ptr::<()>()
        .is_null()
        {
            let current = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007a_92a0,
                crate::interface::components::messagemenu_read_global_entry_list(e)
            ))
            .ptr();
            if e.get(current, MessageMenuEntry::fpResultCallback) != 0 {
                let current = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x007a_92a0,
                    crate::interface::components::messagemenu_read_global_entry_list(e)
                ))
                .ptr();
                let callback = e.get(current, MessageMenuEntry::fpResultCallback);
                e.call(callback, &args![]);
            }
        }
        e.set_global(CHECK_FOR_DELETION, 0u8);
        if e.global::<u8>(DELETED_DURING_CHECK) != 0 {
            e.set_global(DELETED_DURING_CHECK, 0u8);
        } else {
            e.inline_helper().call(0x007a_a530, &[]);
        }
    }
}

// Typed from 007aa2a0
/// `MessageMenu::DoIdle` (Xbox PDB): every 200 ms of the menu timer, when
/// the current entry is not modal and the outer tile is visible: fully
/// faded-out menus move on to the next message (or fade in when no start
/// time is set); fully faded-in ones record the start time and, once the
/// entry's visible time has passed, clear the queue head (last entry) or
/// start fading out.
pub fn message_menu_do_idle(e: &mut Engine, this: Ptr<MessageMenu>) {
    let timer = this.addr() + 0x70;
    typed_call!(
        crate::interface::FAMILY,
        0x0077_1520,
        crate::interface::lifecycle::hudmainmenu_invoke_in_order(e, crate::word_as(timer))
    );
    if e.global::<u32>(IDLE_GUARD) & 1 == 0 {
        let guard = e.global::<u32>(IDLE_GUARD);
        e.set_global(IDLE_GUARD, guard | 1);
        let now = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(timer))
        )
        .into_ret()
        .u32();
        e.set_global(IDLE_LAST_TIME, now);
    }
    let now = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(timer))
    )
    .into_ret()
    .u32();
    if now.wrapping_sub(e.global::<u32>(IDLE_LAST_TIME)) < 200 {
        return;
    }
    let now = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(timer))
    )
    .into_ret()
    .u32();
    e.set_global(IDLE_LAST_TIME, now);
    let current: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007a_92a0,
        crate::interface::components::messagemenu_read_global_entry_list(e)
    ))
    .ptr();
    if current.is_null() {
        return;
    }
    let current: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007a_92a0,
        crate::interface::components::messagemenu_read_global_entry_list(e)
    ))
    .ptr();
    if typed_call!(
        crate::interface::FAMILY,
        0x007a_9280,
        crate::interface::records::get_message_menu_entry_b_is_modal(e, crate::word_as(current))
    )
    .into_ret()
    .u8()
        != 0
    {
        return;
    }
    let outer = e.mem.u32(this.addr() + 0x28);
    if !typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(outer), crate::word_as(TRAIT_VISIBLE))
    )
    .into_ret()
    .bool()
    {
        return;
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0059_bb30,
        crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(e, crate::word_as(this))
    )
    .into_ret()
    .u32()
        == 4
    {
        if e.get(this, MessageMenu::uiMessageStartTime) == 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_db20,
                crate::dispatch::menu_archive::start_fade_in(e, crate::word_as(this))
            );
        } else {
            e.inline_helper().call(0x007a_a530, &[]);
            e.set(this, MessageMenu::uiMessageStartTime, 0);
        }
    } else if typed_call!(
        crate::forms::FAMILY,
        0x0059_bb30,
        crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(e, crate::word_as(this))
    )
    .into_ret()
    .u32()
        == 1
    {
        let entry = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007a_92a0,
            crate::interface::components::messagemenu_read_global_entry_list(e)
        ))
        .ptr();
        if e.get(this, MessageMenu::uiMessageStartTime) == 0 {
            let now = typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(timer))
            )
            .into_ret()
            .u32();
            e.set(this, MessageMenu::uiMessageStartTime, now);
        }
        let visible = e.get(entry, MessageMenuEntry::fMillisecondsVisible);
        if visible as f64 > e.global::<f64>(ZERO_DOUBLE) {
            let now = typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(timer))
            )
            .into_ret()
            .u32();
            let elapsed = now.wrapping_sub(e.get(this, MessageMenu::uiMessageStartTime));
            if visible as f64 <= elapsed as f64 {
                let last = typed_call!(
                    crate::pathing::FAMILY,
                    0x006f_2270,
                    crate::pathing::unplaced_a_011::array_last_element(
                        e,
                        crate::word_as(ENTRY_LIST)
                    )
                )
                .into_ret()
                .u32();
                if entry.addr() == e.mem.u32(last) {
                    let menu_tile =
                        typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
                    set_int(e, menu_tile, TRAIT_FADE, 1);
                    e.inline_helper().call(0x007a_a530, &[]);
                } else {
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a1_d910,
                        crate::dispatch::menu_archive::start_fade_out(e, crate::word_as(this))
                    );
                }
            }
        }
    }
}

// Typed from 007aa5c0
/// Removes the queued entries from the current one on that have the same
/// warning context as the current entry (not named in the engine map; the
/// object behind `01202d74` is told the context first and `fn_007aa6a0`
/// sets its flag).
pub fn fn_007aa5c0(e: &mut Engine) {
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007a_92a0,
        crate::interface::components::messagemenu_read_global_entry_list(e)
    ))
    .ptr::<()>()
    .is_null()
    {
        return;
    }
    let current = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007a_92a0,
        crate::interface::components::messagemenu_read_global_entry_list(e)
    ))
    .ptr();
    let context = e.get(current, MessageMenuEntry::iWarningContext);
    let object: u32 = e.global(OBJECT_POINTER_01202D74);
    typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_4c40,
        crate::bs_core::pool_map::fn_00aa4c40(e, crate::word_as(object), crate::word_as(context))
    );
    typed_call!(
        crate::interface::FAMILY,
        0x007a_a6a0,
        crate::interface::fields::messagemenu_write_state_flag(e, crate::word_as(1u8))
    );
    let mut index = e.global::<u32>(START_INDEX);
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, ENTRY_LIST)) {
        let element = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, ENTRY_LIST, index)
        );
        let entry = e.mem.u32(element);
        if e.mem.u32(entry + 0x2c) == context {
            let element = typed_call!(
                crate::pathing::FAMILY,
                0x006a_7ad0,
                crate::pathing::search::element(
                    e,
                    crate::word_as(ENTRY_LIST),
                    crate::word_as(index)
                )
            )
            .into_ret()
            .u32();
            let entry = e.mem.u32(element);
            if entry != 0 {
                typed_call!(
                    crate::interface::FAMILY,
                    0x007a_a500,
                    crate::interface::destroy::messagemenu_scalar_deleting_destructor(
                        e,
                        crate::word_as(Ptr::<()>::new(entry)),
                        crate::word_as(1u32)
                    )
                );
            }
            typed_call!(
                crate::ai::FAMILY,
                0x006b_f8f0,
                crate::ai::methods::bs_simple_array_item_change_remove(
                    e,
                    crate::word_as(ENTRY_LIST),
                    crate::word_as(index),
                    crate::word_as(1u32)
                )
            );
            index = index.wrapping_sub(1);
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 007aa720
/// Queues the activation choices of a reference (not named in the engine
/// map): `choices` is a list of items (item kind 4 gives a text and a
/// script, each kept as a `PerkActivation` with the activated object) and
/// `object` the reference being activated. An extra choice with the
/// reference's own activation text (chosen by its target type) is added
/// last. The entry's callback is `fn_007aae70`. Returns true.
///
/// The last choice's display text points at a buffer of the original's
/// stack frame; here it is a block freed on return, the same lifetime.
pub fn fn_007aa720(e: &mut Engine, choices: u32, object: u32) -> bool {
    // The exe's frame (`SUB ESP,0x1dc` under the exception record, then the record link): the
    // text buffer at `EBP-0x124` (+0xc8), the queued words at `EBP-0x138` (+0xb4, a choice),
    // `EBP-0x12c` (+0xc0, the reference's choice) and `EBP-0x10` (+0x1dc, the entry), the
    // choice texts at `EBP-0x154` (+0x98) and `EBP-0x178` (+0x74) with their hotkeys at
    // `EBP-0x1a4` (+0x48) and `EBP-0x1c0` (+0x2c).
    e.with_stack(0x1ec, |e, frame| {
        let local = |offset: u32| frame.addr() + offset;
        let entry = new_entry(e);
        e.set(entry, MessageMenuEntry::fpResultCallback, 0x007a_ae70);
        e.set(entry, MessageMenuEntry::cFirstButtonResult, 0);
        e.set(entry, MessageMenuEntry::iWarningContext, 0);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0043_8390,
            crate::extra_data::object_templates::fn_00438390(
                e,
                crate::word_as(entry),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::extra_data::FAMILY,
            0x0043_8390,
            crate::extra_data::object_templates::fn_00438390(
                e,
                crate::word_as(entry.at(MessageMenuEntry::strHotkeys)),
                crate::word_as(EMPTY_STRING)
            )
        );
        let title = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(
                e,
                crate::word_as(SETTING_ACTIVATE_TITLE_011D2280)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0043_8390,
            crate::extra_data::object_templates::fn_00438390(
                e,
                crate::word_as(entry.at(MessageMenuEntry::strMessageText)),
                crate::word_as(title)
            )
        );
        let buffer = local(0xc8);
        let mut node = choices;
        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            // JIP LN NVSE's G21 at `0x007AA80F` (group GA's row and handler, a fix row: JIP's 11
            // bytes there read the node's item's text and jump to `0x7AA882` when it is null):
            // a non-zero answer goes to the next node (`0x7AA882`: `node = [node+4]`), 0 copies
            // the text as the exe does. One load while JIP's fixes are not in.
            if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0
                && e.site(0x007a_a80f, &[node]).is_some_and(|skip| skip != 0)
            {
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                continue;
            }
            let item = item_of(e, node);
            let text = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item));
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(0x104u32),
                    crate::word_as(text)
                )
            );
            let item = item_of(e, node);
            if e.vcall(item, 4, &args![]).u32() == 4 {
                let item = item_of(e, node);
                let mut usable =
                    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item)) != 0;
                if usable {
                    let item = item_of(e, node);
                    usable = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_3f40,
                        crate::extra_data::records::plane_center(e, crate::word_as(item))
                    )
                    .into_ret()
                    .u32()
                        != 0;
                }
                if usable {
                    let perk = typed_call!(
                        crate::crt::FAMILY,
                        0x0040_1000,
                        crate::crt::crt_a::operator_new(e, crate::word_as(0xcu32))
                    )
                    .into_ret()
                    .u32();
                    let item = item_of(e, node);
                    let text = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item));
                    e.mem.set_u32(perk, text);
                    let item = item_of(e, node);
                    let script = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_3f40,
                        crate::extra_data::records::plane_center(e, crate::word_as(item))
                    )
                    .into_ret()
                    .u32();
                    e.mem.set_u32(perk + 4, script);
                    e.mem.set_u32(perk + 8, object);
                    e.mem.set_u32(local(0xb4), perk);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x007c_b2e0,
                        crate::ai::components::hitdata_update_array_reserve_slot(
                            e,
                            crate::word_as(PERK_ACTIVATIONS),
                            crate::word_as(local(0xb4))
                        )
                    );
                    if typed_call!(
                        crate::forms::FAMILY,
                        0x0044_a670,
                        crate::forms::debug_string::text_length(e, crate::word_as(buffer))
                    )
                    .into_ret()
                    .u32()
                        > 0
                    {
                        let work = local(0x98);
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0044_a4c0,
                            crate::forms::debug_string::construct_from_text(
                                e,
                                crate::word_as(work),
                                crate::word_as(buffer)
                            )
                        );
                        parse_activation_text(e, entry, work, local(0x48));
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0044_a540,
                            crate::forms::debug_string::destruct(e, crate::word_as(work))
                        );
                    }
                }
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }

        // The reference's own choice.
        let target_type = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_9280,
            crate::cell_refs::refr_queries::tes_object_refr_get_target_type(
                e,
                crate::word_as(object)
            )
        ))
        .i32();
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, object));
        let form_type = typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
        )
        .into_ret()
        .u32();
        let lock = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9160,
            crate::cell_refs::components::tes_object_refr_get_lock(e, crate::word_as(object))
        )
        .into_ret()
        .u32();
        let base_form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, object));
        let player: u32 = e.global(PLAYER);
        if target_type == 1
            && typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_9690,
                crate::cell_refs::scene_effects::owned_object_check(e, crate::word_as(object))
            )
            .into_ret()
            .bool()
        {
            let setting = if form_type == 0x2a {
                SETTING_011D3708
            } else {
                SETTING_011D4F48
            };
            copy_setting(e, buffer, setting);
        } else if target_type == 2 && (form_type == 0x2a || form_type == 0x2b) {
            copy_setting(e, buffer, SETTING_011D38DC);
        } else if target_type == 8 && form_type == 0x1c {
            let state = typed_call!(
                crate::forms::FAMILY,
                0x0047_b250,
                crate::forms::file_records::bgs_open_close_form_get_open_state(
                    e,
                    crate::word_as(object)
                )
            )
            .into_ret()
            .i32();
            let open_or_closed = state == 1
                || typed_call!(
                    crate::forms::FAMILY,
                    0x0047_b250,
                    crate::forms::file_records::bgs_open_close_form_get_open_state(
                        e,
                        crate::word_as(object)
                    )
                )
                .into_ret()
                .i32()
                    == 2;
            let locked = lock != 0
                && typed_call!(
                    crate::forms::FAMILY,
                    0x0050_21a0,
                    crate::forms::unplaced_a_004::flag_bit_0_at_8(e, crate::word_as(lock))
                )
                .into_ret()
                .bool()
                && !typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_85e0,
                    crate::cell_refs::scene_effects::tes_object_refr_is_an_owner(
                        e,
                        crate::word_as(object),
                        crate::word_as(player),
                        crate::word_as(1u32)
                    )
                )
                .into_ret()
                .bool()
                && (base_form == 0
                    || !e
                        .call(DOOR_CAN_IGNORE_LOCK, &args![object, player, 0u32, 1u32])
                        .bool());
            if locked {
                copy_setting(e, buffer, SETTING_011D45A0);
            } else if open_or_closed {
                copy_setting(e, buffer, SETTING_011D22B0);
            } else {
                copy_table_setting(e, buffer, target_type);
            }
        } else if target_type != 0 && target_type < 0x14 {
            copy_table_setting(e, buffer, target_type);
        } else if target_type == 0 {
            copy_setting(e, buffer, SETTING_011D29F4);
        }
        if typed_call!(
            crate::forms::FAMILY,
            0x0044_a670,
            crate::forms::debug_string::text_length(e, crate::word_as(buffer))
        )
        .into_ret()
        .u32()
            > 0
        {
            let work = local(0x74);
            typed_call!(
                crate::forms::FAMILY,
                0x0044_a4c0,
                crate::forms::debug_string::construct_from_text(
                    e,
                    crate::word_as(work),
                    crate::word_as(buffer)
                )
            );
            parse_activation_text(e, entry, work, local(0x2c));
            typed_call!(
                crate::forms::FAMILY,
                0x0044_a540,
                crate::forms::debug_string::destruct(e, crate::word_as(work))
            );
        }
        let perk = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(0xcu32))
        )
        .into_ret()
        .u32();
        e.mem.set_u32(perk, buffer);
        e.mem.set_u32(perk + 4, 0);
        e.mem.set_u32(perk + 8, object);
        e.mem.set_u32(local(0xc0), perk);
        typed_call!(
            crate::ai::FAMILY,
            0x007c_b2e0,
            crate::ai::components::hitdata_update_array_reserve_slot(
                e,
                crate::word_as(PERK_ACTIVATIONS),
                crate::word_as(local(0xc0))
            )
        );
        e.mem.set_u32(local(0x1dc), entry.addr());
        typed_call!(
            crate::ai::FAMILY,
            0x007c_b2e0,
            crate::ai::components::hitdata_update_array_reserve_slot(
                e,
                crate::word_as(ENTRY_LIST),
                crate::word_as(local(0x1dc))
            )
        );
        if menu_object(e) == 0 && e.global::<u8>(DISABLE_MESSAGE_MENU) == 0 {
            let setting = typed_call!(
                crate::multibound::FAMILY,
                0x0043_d4d0,
                crate::multibound::getters::setting_value(e, crate::word_as(SETTING_011C3EA4))
            )
            .into_ret()
            .u32();
            if e.mem.i32(setting) > 1 {
                e.call(
                    QUEUE_MENU_CREATE,
                    &args![7u32, 0u32, 0u32, 0u32, 1u32, 0u32],
                );
            } else {
                typed_call!(
                    crate::interface::FAMILY,
                    0x007a_8ba0,
                    crate::interface::messagemenu::message_menu_create(e)
                )
                .into_ret()
                .bool();
            }
        }
        true
    })
}

/// The item of a list node: the word at the address `006815c0` returns.
fn item_of(e: &mut Engine, node: u32) -> u32 {
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(slot)
}

/// Copies the value of a setting object into the 0x104-byte buffer.
fn copy_setting(e: &mut Engine, buffer: u32, setting: u32) {
    let text = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(buffer),
            crate::word_as(0x104u32),
            crate::word_as(text)
        )
    );
}

/// Copies the value of the setting object `SETTING_TABLE[target_type]`.
fn copy_table_setting(e: &mut Engine, buffer: u32, target_type: i32) {
    let setting = e
        .mem
        .u32(SETTING_TABLE.wrapping_add((target_type as u32).wrapping_mul(4)));
    copy_setting(e, buffer, setting);
}

/// The `&` handling of `fn_007aa720`: like [`parse_button_text`], but the
/// `;` follows the text only when the text is appended. `key` is the caller's local for the
/// hotkey.
fn parse_activation_text(e: &mut Engine, entry: Ptr<MessageMenuEntry>, work: u32, key: u32) {
    let amp = e
        .inline_helper()
        .call(0x007a_afe0, &engine_core::args![work, 0x26u32, 0u32])
        .u32();
    if amp != e.global::<u32>(NPOS) {
        let sub = e
            .inline_helper()
            .call(
                0x007a_b000,
                &engine_core::args![work, key, amp.wrapping_add(1), 1u32],
            )
            .u32();
        let key_text = typed_call!(
            crate::forms::FAMILY,
            0x0044_a560,
            crate::forms::debug_string::c_str(e, crate::word_as(sub))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::magic::FAMILY,
            0x0040_4820,
            crate::magic::operations::bs_string_append(
                e,
                crate::word_as(entry.at(MessageMenuEntry::strHotkeys)),
                crate::word_as(key_text)
            )
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0044_a540,
            crate::forms::debug_string::destruct(e, crate::word_as(key))
        );
        typed_call!(
            crate::interface::FAMILY,
            0x007a_af80,
            crate::interface::operations::messagemenu_query_c_string_length(
                e,
                crate::word_as(work),
                crate::word_as(amp),
                crate::word_as(1u32),
                crate::word_as(EMPTY_STRING)
            )
        );
    }
    let current = typed_call!(
        crate::forms::FAMILY,
        0x0044_a560,
        crate::forms::debug_string::c_str(e, crate::word_as(work))
    )
    .into_ret()
    .u32();
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0040_8b20,
        crate::dispatch::forward::forward_strcmp(
            e,
            crate::word_as(current),
            crate::word_as(SPACE_STRING)
        )
    )
    .into_ret()
    .i32()
        != 0
    {
        let again = typed_call!(
            crate::forms::FAMILY,
            0x0044_a560,
            crate::forms::debug_string::c_str(e, crate::word_as(work))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::magic::FAMILY,
            0x0040_4820,
            crate::magic::operations::bs_string_append(
                e,
                crate::word_as(entry.at(MessageMenuEntry::strButtonsText)),
                crate::word_as(again)
            )
        );
        typed_call!(
            crate::magic::FAMILY,
            0x0040_4820,
            crate::magic::operations::bs_string_append(
                e,
                crate::word_as(entry.at(MessageMenuEntry::strButtonsText)),
                crate::word_as(SEMICOLON_STRING)
            )
        );
    }
}

fn data_of(e: &mut Engine, string: u32) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x0044_a970,
        crate::forms::debug_string::string_characters(e, crate::word_as(string))
    )
    .into_ret()
    .u32()
}

/// `memmove_s` with the offsets of `fn_007ab250`.
fn move_chars(e: &mut Engine, this: u32, to: u32, from_string: u32, from: u32, count: u32) {
    transfer_chars(e, MEMORY_MOVE, this, to, from_string, from, count);
}

/// `memcpy_s` with the offsets of `fn_007ab250`.
fn copy_chars(e: &mut Engine, this: u32, to: u32, from_string: u32, from: u32, count: u32) {
    transfer_chars(e, MEMORY_COPY, this, to, from_string, from, count);
}

fn transfer_chars(
    e: &mut Engine,
    function: u32,
    this: u32,
    to: u32,
    from_string: u32,
    from: u32,
    count: u32,
) {
    // The destination size is the capacity minus the destination offset.
    let capacity = e.mem.u32(this + 0x18);
    let source_base = data_of(e, from_string);
    let source = source_base.wrapping_add(from);
    let base = data_of(e, this);
    let destination = base.wrapping_add(to);
    if function == MEMORY_MOVE {
        // 007ab335 and the other move sites: `0044d580` reads the ECX it is entered with;
        // `0044a970`, called last before each, leaves ECX = this.
        e.call(
            function,
            &args![this, destination, capacity.wrapping_sub(to), source, count],
        );
    } else {
        e.call(
            function,
            &args![destination, capacity.wrapping_sub(to), source, count],
        );
    }
}

// Typed from 007ab250
/// `std::string::replace(pos, n, const string &, pos2, n2)` (by its body):
/// makes room for the new characters (growing when the result is longer)
/// and moves the tail and the inserted characters in the order that is safe
/// when the source is the string itself. Throws for a position past the end
/// or a result that is too long.
pub fn fn_007ab250(
    e: &mut Engine,
    this: u32,
    pos: u32,
    count: u32,
    source: u32,
    source_pos: u32,
    source_len: u32,
) -> u32 {
    let mut count = count;
    let mut source_len = source_len;
    if e.mem.u32(this + 0x14) < pos
        || typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(source))
        )
        .into_ret()
        .u32()
            < source_pos
    {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00ec_30e8,
            crate::dispatch::unplaced_b_g4_c::fn_00ec30e8(e)
        );
    }
    if e.mem.u32(this + 0x14).wrapping_sub(pos) < count {
        count = e.mem.u32(this + 0x14).wrapping_sub(pos);
    }
    let available = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(source))
    )
    .into_ret()
    .u32()
    .wrapping_sub(source_pos);
    if available < source_len {
        source_len = available;
    }
    let room = e.global::<u32>(NPOS).wrapping_sub(source_len);
    if room <= e.mem.u32(this + 0x14).wrapping_sub(count) {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00ec_30b0,
            crate::dispatch::unplaced_b_g4_c::fn_00ec30b0(e)
        );
    }
    let tail = e.mem.u32(this + 0x14).wrapping_sub(count).wrapping_sub(pos);
    let new_size = e
        .mem
        .u32(this + 0x14)
        .wrapping_add(source_len)
        .wrapping_sub(count);
    if e.mem.u32(this + 0x14) < new_size {
        typed_call!(
            crate::forms::FAMILY,
            0x0044_a8d0,
            crate::forms::debug_string::grow_storage(
                e,
                crate::word_as(this),
                crate::word_as(new_size),
                crate::word_as(0u32)
            )
        );
    }
    let after_new = pos.wrapping_add(source_len);
    let after_old = pos.wrapping_add(count);
    if this != source {
        move_chars(e, this, after_new, this, after_old, tail);
        copy_chars(e, this, pos, source, source_pos, source_len);
        typed_call!(
            crate::forms::FAMILY,
            0x0044_a880,
            crate::forms::debug_string::end_string_at(
                e,
                crate::word_as(this),
                crate::word_as(new_size)
            )
        );
        return this;
    }
    if source_len <= count {
        move_chars(e, this, pos, this, source_pos, source_len);
        move_chars(e, this, after_new, this, after_old, tail);
    } else if source_pos <= pos {
        move_chars(e, this, after_new, this, after_old, tail);
        move_chars(e, this, pos, this, source_pos, source_len);
    } else if after_old <= source_pos {
        move_chars(e, this, after_new, this, after_old, tail);
        let from = source_pos.wrapping_add(source_len).wrapping_sub(count);
        move_chars(e, this, pos, this, from, source_len);
    } else {
        move_chars(e, this, pos, this, source_pos, count);
        move_chars(e, this, after_new, this, after_old, tail);
        let from = source_pos.wrapping_add(source_len);
        move_chars(
            e,
            this,
            after_old,
            this,
            from,
            source_len.wrapping_sub(count),
        );
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0044_a880,
        crate::forms::debug_string::end_string_at(
            e,
            crate::word_as(this),
            crate::word_as(new_size)
        )
    );
    this
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x007a_8ba0, message_menu_create() -> bool),
        entry!(0x007a_8e60, fn_007a8e60(u32, u32, u32, u32, u32, u8, u32, u32, u32, bool, i32, i32, f32, f32, f32) -> bool),
        entry!(
            0x007a_92e0,
            message_menu_load_next_message(Ptr<MessageMenu>)
        ),
        entry!(
            0x007a_a070,
            message_menu_do_click(Ptr<MessageMenu>, i32, u32)
        ),
        entry!(0x007a_a2a0, message_menu_do_idle(Ptr<MessageMenu>)),
        entry!(0x007a_a5c0, fn_007aa5c0()),
        entry!(0x007a_a720, fn_007aa720(u32, u32) -> bool),
        entry!(0x007a_b250, fn_007ab250(u32, u32, u32, u32, u32, u32) -> u32),
    ]
}
