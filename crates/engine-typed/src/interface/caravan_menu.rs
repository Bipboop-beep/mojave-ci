//! The caravan menu's unit (the translation is engine-fallout-interface's
//! `units/fallout_interface/caravanmenu.rs`, which these functions replace at the same
//! addresses): the `CaravanMenu` itself (its life, the card game's set-up, the hands and
//! tracks, the betting and the draw) and the `BSSimpleArray` instances and small helpers
//! emitted around it.
//!
//! Native as the rest of the family is: the singleton and the unit's statics, the
//! `CaravanMenu` fields and the plain getters and setters are read and written in place,
//! the family's own functions are called with `typed_call!`, the other families' typed
//! ones through their `typed_call!`, and every other call the exe makes stays a call by
//! address, in the exe's order.
//!
//! **Floats.** The menu runs on the main thread ([`Threads::Main`]) at plain `f32`
//! precision, as the exe's main thread computes once Direct3D set its control word. The
//! x87 steps the translation keeps in `engine_core::x87` (the half screen width, the
//! track raise, a trait's bits) are the same helpers here, each result stored where the
//! exe stores one, and `_ftol2` stays a call.

use engine_core::prelude::*;

use crate::{
    animation, cell_refs, crt, dispatch, game_update, magic, multibound, pathing, scene,
    scene_node, scripts,
};

/// The vtable of the `BSSimpleArray` instance with RTTI name `.?AV?$BSSimpleArray@PAVNiAVObject@@$0EAA@@` (read at the word before the vtable: its complete object locator, then the type descriptor).
const NI_OBJECT_ARRAY_VTABLE: u32 = 0x0107_1aec;
/// The vtable of the `BSSimpleArray` instance with RTTI name `.?AV?$BSSimpleArray@PAVTESCaravanCard@@$0EAA@@` (read at the word before the vtable: its complete object locator, then the type descriptor).
const CARAVAN_CARD_ARRAY_VTABLE: u32 = 0x0107_1b00;
/// The vtable of the `BSSimpleArray` instance with RTTI name `.?AV?$BSSimpleArray@PAVCaravanAIPackage@@$0EAA@@` (read at the word before the vtable: its complete object locator, then the type descriptor).
const AI_PACKAGE_ARRAY_VTABLE: u32 = 0x0107_1b14;

/// `CaravanMenu::pMe` (Xbox PDB static): the menu singleton.
const CARAVAN_MENU: u32 = 0x011d_917c;
/// The menu class number of `CaravanMenu` (`GetClass`).
const CARAVAN_MENU_CLASS: u32 = 0x43b;
/// The vtable the constructor stores (`CaravanMenu`'s).
const CARAVAN_MENU_VTABLE: u32 = 0x0107_108c;
/// `CaravanMenu::iUT_CurrentValue` (user trait `_current_value`, read at `010702d8`),
/// `iUT_Value` (`_Value`, `0106ed18`) and `iUT_X` (`_x`, `0106ec90`): the statics the
/// constructor fills (Xbox PDB names, matched by the trait names).
const UT_CURRENT_VALUE: u32 = 0x011d_9170;
const UT_VALUE: u32 = 0x011d_9174;
const UT_X: u32 = 0x011d_916c;
/// `CaravanMenu::pim` (Xbox PDB static name; the object whose float at +0x2c
/// `00747d00` reads).
const CARAVAN_INTERFACE: u32 = 0x011d_9180;
/// The player (`PlayerCharacter *` global).
const PLAYER: u32 = 0x011d_ea3c;
/// The global `0074a270` hands to `00877720`.
const CONTROLS_OWNER: u32 = 0x011d_ea0c;

/// The two formats `Print_WhatIsHeThinking` prints with (with and without the card's name).
const THINKING_WITH_CARD_FORMAT: u32 = 0x0107_1040;
const THINKING_FORMAT: u32 = 0x0107_1004;
/// `InterfaceManager::GetScreenWidth` (no arguments; result in ST0).
const SCREEN_WIDTH: u32 = 0x0071_5d40;
/// `double` 2.0 (`01011590`).
const TWO_DOUBLE: u32 = 0x0101_1590;
/// `Controls::ClearUserActions` (`this` only).
/// Sets an object's local translation (`this`, x, y, z): `004bc1f0`.
const SET_LOCAL_TRANSLATE: u32 = 0x004b_c1f0;
/// The lift of a selected track's cards (`float` 3.0 at `01017718`).
const TRACK_RAISE: u32 = 0x0101_7718;
/// The height the track cursors are moved to when deselected (`float` at `01024100`).
const CURSOR_HIDDEN_HEIGHT: u32 = 0x0102_4100;

/// The data handler (`TESDataHandler *` global, `011c3f2c`).
const DATA_HANDLER: u32 = 0x011c_3f2c;
/// The smaller of two integers (cdecl).
/// `NiObject::Clone_ov2` (`this` only).
/// A random integer in `[low, high)` (cdecl: low, high): `00944460`.
/// `NiControllerManager`'s RTTI record (`011f36ac`).
const CONTROLLER_MANAGER_RTTI: u32 = 0x011f_36ac;
/// Makes an `NiFixedString` in a stack slot (`this` = slot, text): `00438170`.
/// Releases an `NiFixedString` stack slot (`this` = slot): `004381b0`.
/// The controller manager's sequence by name (`this`, name slot): `0047a520`.
const GET_SEQUENCE: u32 = 0x0047_a520;
/// Activates a sequence (`this` = manager, sequence, 0, 0, 1.0, 0.0, 0): `0047aab0`.
/// `NiTimeController::StartAnimations` (cdecl, one word).
/// `BSSimpleArray::AddUninitialized`-like append (`this`, address of the element): `007cb2e0`.
/// The node pointer the coins and bills are attached to (`011d91e4`, read through `00559450`).
const MONEY_ROOT: u32 = 0x011d_91e4;
/// The sequence names a coin or bill is animated with (`Top_Place`, `Bottom_Place`, `Alt_Place`).
const TOP_PLACE: u32 = 0x0107_1adc;
const BOTTOM_PLACE: u32 = 0x0107_1acc;
const ALT_PLACE: u32 = 0x0107_1ac0;

/// `iAnte` (Xbox PDB): the bet.
const ANTE: u32 = 0xae8;
/// `BSAudio::GetSoundHandleByName` (`this`, handle slot, name, flags).
const SOUND_HANDLE_BY_NAME: u32 = 0x00ad_7550;
/// `BSSoundHandle::Play` (`this`, one word): `00ad8830`.
/// The win and lose sounds.
const WIN_SOUND: u32 = 0x0107_16a4;
const LOSE_SOUND: u32 = 0x0107_1694;
/// The results info rectangle's setting, and the growth added to its height (`double` at
/// `0106c948`).
const RESULTS_INFO_RECT: u32 = 0x0107_1684;
const INFO_RECT_GROWTH: u32 = 0x0106_c948;
/// The games-won/lost format (`%i / %i` at `010714ec`).
const GAMES_FORMAT: u32 = 0x0107_14ec;
/// Sets an unsigned integer trait of a tile (cdecl: tile, trait, value).
const SET_TRAIT_FROM_UNSIGNED: u32 = 0x0071_5c60;
/// The settings of the result caption and of the four caption lines (`011d4b58` won,
/// `011d1e6c` lost).
const RESULT_WON_SETTING: u32 = 0x011d_4b58;
const RESULT_LOST_SETTING: u32 = 0x011d_1e6c;
const RESULTS_CAPTION_SETTINGS: [u32; 4] = [0x011d_309c, 0x011d_4f3c, 0x011d_2ab4, 0x011d_3360];
/// The caps form's id.
const CAPS_FORM_ID: u32 = 0xf;

/// The destructor's model and scene calls: the model loader and its release (`0045a5e0`), the
/// scene node by index (`004a9130`), its refresh (`00b5d180`), a root's release (`00572160`) and
/// the child count (`00453470`), a pointer assignment (`0066b0d0`), the menu destructor
/// (`00a1c520`), the vector destructor (`00a1f8a0`) and the integer array destructor
/// (`00a1f810`), the last slot of an array (`006f2270`), and a list's head removal and delete
/// (`007a2ca0`, `004702f0`).
const MODEL_LOADER: u32 = 0x011c_3b3c;
/// `pCamera` (`011d91a8`): cleared by the destructor.
const CAMERA_POINTER: u32 = 0x011d_91a8;
/// The table model's path (`010712d4`).
const TABLE_MODEL_PATH: u32 = 0x0107_12d4;
/// The money folder and its grid/bill/coin model formats.
const MONEY_FOLDER: u32 = 0x0107_12b4;
const BILL_GRID_FORMAT: u32 = 0x0107_1298;
const COIN_GRID_FORMAT: u32 = 0x0107_127c;
const BILL_FORMAT: u32 = 0x0107_1264;
const COIN_FORMAT: u32 = 0x0107_124c;
/// The deck menu's two models.
const DECK_MENU_MODELS: [u32; 2] = [0x0107_121c, 0x0107_11e4];
/// The game menu's eight models and its four folder models.
const GAME_MENU_MODELS: [u32; 8] = [
    0x0107_11d0,
    0x0107_11bc,
    0x0107_11a8,
    0x0107_1198,
    0x0107_1188,
    0x0107_1178,
    0x0107_1168,
    0x0107_1154,
];
const GAME_MENU_FOLDER_MODELS: [u32; 4] = [0x0107_113c, 0x0107_1124, 0x0107_1114, 0x0107_1100];
/// The player's and the opponent's track model formats (track + 1, row + 1).
const PLAYER_TRACK_FORMAT: u32 = 0x0107_10ec;
const NPC_TRACK_FORMAT: u32 = 0x0107_10d4;

/// More `CaravanMenu` offsets (Xbox PDB names).
const DECK_PARAM: u32 = 0x104;
const DIFF_LEVEL: u32 = 0x108;
const INACTIVE_DECK_ANIM_MANAGER: u32 = 0x254;
const INACTIVE_DECK_ANIMATIONS: u32 = 0x258;
const ACTIVE_DECK_ANIM_MANAGER: u32 = 0x270;
const ACTIVE_DECK_ANIMATIONS: u32 = 0x274;
const HAND_ANIM_MANAGER: u32 = 0x28c;
const TRACK_ANIM_MANAGER: u32 = 0x304;
const TRACK_ANIMATIONS: u32 = 0x3ac;
const DECK_FACE_SHADERS: u32 = 0x8ec;
const TRACK_GRIDS: u32 = 0xe54;

/// The deck menu's two models and their six sequences each.
const ACTIVE_DECK_MODEL: u32 = 0x0107_121c;
const INACTIVE_DECK_MODEL: u32 = 0x0107_11e4;
const ACTIVE_DECK_SEQUENCES: [u32; 6] = [
    0x0107_14c8,
    0x0107_14b4,
    0x0107_14a8,
    0x0107_1494,
    0x0107_1480,
    0x0107_1474,
];
const INACTIVE_DECK_SEQUENCES: [u32; 6] = [
    0x0107_145c,
    0x0107_1444,
    0x0107_1430,
    0x0107_1418,
    0x0107_1400,
    0x0107_13f0,
];
/// The deck menu's captions (tile, setting), its title and subtitle settings, the two strings
/// format (`%s%s`), and the PC button's text with its trait name.
const DECK_CAPTIONS: [(u32, u32); 7] = [
    (42, 0x011d_2e68),
    (43, 0x011d_2f70),
    (11, 0x011d_2160),
    (39, 0x011d_2ec8),
    (12, 0x011d_3ea4),
    (13, 0x011d_354c),
    (14, 0x011d_2784),
];
const DECK_TITLE_SETTING: u32 = 0x011d_2e68;
const DECK_SUBTITLE_SETTING: u32 = 0x011d_3d48;
const TWO_STRINGS_FORMAT: u32 = 0x0101_2058;
const PC_BUTTON_TEXT_NAME: u32 = 0x0107_1358;
const PC_BUTTON_TEXT: u32 = 0x0106_33a0;

/// Offsets in `CaravanMenu` (Xbox PDB names; the PC code uses the PDB's offsets up to
/// +0xe7c).
const TILES: u32 = 0x30;
const TRACK_GEOMETRY: u32 = 0x198;
const DECK_ARRAY: u32 = 0xa6c;
const CARD_TRACKS: u32 = 0xb44;
const CURSORS: u32 = 0xe6c;
/// The word at +0xe80 `DoKey` stores a key in (PC only).
const PENDING_KEY: u32 = 0xe80;
/// The bytes at +0xe84, +0xe85 and +0xe86 (PC only).
const BYTE_E84: u32 = 0xe84;
const BYTE_E85: u32 = 0xe85;
const BYTE_E86: u32 = 0xe86;
/// Number of tiles (`NUM_TILES`, Xbox PDB enum).
const NUM_TILES: i32 = 0x33;

/// `pChallenger` (Xbox PDB): the opponent.
const CHALLENGER: u32 = 0x100;
/// `iNPCTotalFunds` (Xbox PDB).
const NPC_TOTAL_FUNDS: u32 = 0x110;
/// `pCoinGeometry` and `pBillGeometry` (Xbox PDB): the coin and bill models.
const COIN_GEOMETRY: u32 = 0x11c;
const BILL_GEOMETRY: u32 = 0x128;
/// `pListOfCoins`, `pListOfCoinAnimations`, `pListOfBills` and `pListOfBillAnimations`.
const LIST_OF_COINS: u32 = 0x134;
const LIST_OF_COIN_ANIMATIONS: u32 = 0x144;
const LIST_OF_BILLS: u32 = 0x14c;
const LIST_OF_BILL_ANIMATIONS: u32 = 0x15c;

/// `CaravanMenu::enumFlags` (Xbox PDB enum).
const CAF_DISABLE_ALLCONTROLS: u32 = 1;
const CAF_MARKFORCLOSE: u32 = 0x20000;
/// `CaravanMenu::CaravanState::CA_CLOSING_MENU` (Xbox PDB enum).
const CA_CLOSING_MENU: i32 = 0x17;

layout! {
    /// `CaravanMenu` (Xbox PDB, 0xe84 bytes; 0xe88 on PC, whose code makes
    /// +0xe80 a word and adds bytes at +0xe84 to +0xe86).
    pub struct CaravanMenu: 0xe88 {
        /// `eActiveMenu` (Xbox PDB): 0 ante, 1 deck, 2 game, 3 results.
        0x28 eActiveMenu: i32,
        /// `eGameState` (Xbox PDB).
        0x2c eGameState: i32,
        /// `uiPrevIdleTick` (Xbox PDB).
        0xfc uiPrevIdleTick: u32,
        /// `iPlayerAnte` (Xbox PDB).
        0xadc iPlayerAnte: i32,
        /// `iNPCAnte` (Xbox PDB).
        0xae0 iNPCAnte: i32,
        /// `iTotalFunds` (Xbox PDB).
        0xae4 iTotalFunds: i32,
        /// `iCardsInDeck` (Xbox PDB).
        0xaec iCardsInDeck: u32,
        /// `iTotalCards` (Xbox PDB).
        0xaf0 iTotalCards: u32,
        /// `iJumpAmount` (Xbox PDB).
        0xaf4 iJumpAmount: u32,
        /// `iPrevValue` (Xbox PDB).
        0xaf8 iPrevValue: i32,
        /// `iNumSteps` (Xbox PDB).
        0xafc iNumSteps: i32,
        /// `iPrevXLocation` (Xbox PDB).
        0xb00 iPrevXLocation: i32,
        /// `iSelectedDeckCard` (Xbox PDB).
        0xe2c iSelectedDeckCard: i32,
        /// `iSelectedTrack` (Xbox PDB).
        0xe30 iSelectedTrack: i32,
        /// `iSelectedRow` (Xbox PDB).
        0xe34 iSelectedRow: i32,
        /// `iSelectedColumn` (Xbox PDB).
        0xe38 iSelectedColumn: i32,
        /// `iFlags` (Xbox PDB).
        0xe74 iFlags: u32,
        /// `bTutorial` (Xbox PDB).
        0xe78 bTutorial: u8,
    }
}

/// The menu singleton.
pub(crate) fn me(e: &Engine) -> Ptr<CaravanMenu> {
    Ptr::new(e.global::<u32>(CARAVAN_MENU))
}

pub(crate) fn word_at(e: &Engine, base: u32, offset: u32) -> u32 {
    e.mem.u32(base.wrapping_add(offset))
}

/// `pTiles[index]` of a menu.
pub(crate) fn tile(e: &Engine, menu: Ptr<CaravanMenu>, index: u32) -> u32 {
    word_at(e, menu.addr(), TILES + 4 * index)
}

/// The size of a `BSSimpleArray` (`0044ddc0`).
pub(crate) fn array_size(e: &mut Engine, array: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
}

/// The address of element `index` of a `BSSimpleArray` (`006a7ad0`).
fn array_slot(e: &mut Engine, array: u32, index: u32) -> u32 {
    typed_call!(
        pathing::FAMILY,
        0x006a_7ad0,
        pathing::search::element(e, Ptr::new(array), index)
    )
}

/// Element `index` of a `BSSimpleArray` (the word at [`array_slot`]).
pub(crate) fn array_element(e: &mut Engine, array: u32, index: u32) -> u32 {
    let slot = array_slot(e, array, index);
    e.mem.u32(slot)
}

/// `pCardTracks[track][row]` (seven rows of 0x10 bytes per track).
pub(crate) fn card_track(menu: u32, track: u32, row: u32) -> u32 {
    menu.wrapping_add(track.wrapping_mul(0x70))
        .wrapping_add(CARD_TRACKS)
        .wrapping_add(row << 4)
}

/// `pTrackGeometry[track][row]` (seven words per track).
pub(crate) fn track_geometry(e: &Engine, menu: u32, track: u32, row: u32) -> u32 {
    let base = menu
        .wrapping_add(track.wrapping_mul(0x1c))
        .wrapping_add(TRACK_GEOMETRY);
    e.mem.u32(base.wrapping_add(row.wrapping_mul(4)))
}

/// A float trait of a tile (`00a011b0`, result in ST0).
pub(super) fn float_trait(e: &mut Engine, tile: u32, trait_id: u32) -> f64 {
    f64::from(typed_call!(
        dispatch::FAMILY,
        0x00a0_11b0,
        dispatch::tile::get_float(e, Ptr::new(tile), trait_id as i32)
    ))
}

/// `00a012d0(tile, trait, value, 1)` with the float's bit pattern.
fn set_float_bits(e: &mut Engine, tile: u32, trait_id: u32, bits: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x00a0_12d0,
        dispatch::tile::set_float(e, Ptr::new(tile), trait_id as i32, f32::from_bits(bits), 1)
    );
}

/// `004bc1f0(object, 0.0, 0.0, z)`: the object's local translation.
pub(crate) fn set_translate(e: &mut Engine, object: u32, z_bits: u32) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_c1f0,
        crate::forms::run_004baf10::fn_004bc1f0(
            e,
            crate::word_as(object),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(z_bits)
        )
    );
}

/// `0043d410(block, 0.0, 0, 0)` on a stack block, then `00a59c60(object, block)`.
fn update_object(e: &mut Engine, object: u32) {
    e.with_stack(0xc, |e, block| {
        let data = typed_call!(
            game_update::FAMILY,
            0x0043_d410,
            game_update::frame::update_data_new(e, block.addr(), 0.0, 0, 0)
        );
        typed_call!(
            scene::FAMILY,
            0x00a5_9c60,
            scene::walk::update(e, Ptr::new(object), data)
        );
    });
}

/// Plays the sound `name` (`BSAudio::GetSoundHandleByName` into a stack handle with flags 0x121,
/// `BSSoundHandle::Play`, then the handle's release).
fn play_sound(e: &mut Engine, name: u32) {
    e.with_stack(0xc, |e, handle| {
        let audio = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        let sound = e
            .call(SOUND_HANDLE_BY_NAME, &args![audio, handle, name, 0x121u32])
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

/// Adds the growth to trait `0xfb1` of `parent`'s child `name` and marks it for update (flags
/// 0x10), when the child is there.
fn grow_info_rect(e: &mut Engine, parent: u32, name: u32) {
    let child = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3da0,
        crate::dispatch::tile::child_by_name(e, crate::word_as(parent), crate::word_as(name))
    )
    .addr();
    if child == 0 {
        return;
    }
    let value = float_trait(e, child, 0xfb1);
    let value = x87_store32(x87_add(value, e.global::<f64>(INFO_RECT_GROWTH)));
    set_float_bits(e, child, 0xfb1, x87_quiet_bits(value));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_7530,
        crate::dispatch::tile_graph::add_needs_update(e, crate::word_as(child), 0x10)
    );
}

/// Pokes `_Value`'s trait of tile `index` with 1.0 (`Tile::Poke`).
fn poke_value(e: &mut Engine, this: Ptr<CaravanMenu>, index: u32) {
    let value_trait = e.global::<u32>(UT_VALUE);
    let target = tile(e, this, index);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1290,
        crate::dispatch::tile::poke(
            e,
            crate::word_as(target),
            crate::word_as(value_trait),
            crate::word_as(1.0f32.to_bits())
        )
    );
}

/// Sets string trait `0xfc4` of tile `index` to setting `setting`'s text.
fn set_caption(e: &mut Engine, this: Ptr<CaravanMenu>, index: u32, setting: u32) {
    let text = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(setting))
    );
    let target = tile(e, this, index);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(target),
            crate::word_as(0xfc4u32),
            crate::word_as(text),
            1u8
        )
    );
}

/// The money entries of an inventory-change list (form type 0x74, positive count): calls
/// `pay(form, count, entry, value)` with each entry's count lowered to `remaining / value` when
/// it would pay more than `remaining`, for counts above 0, and takes `count * value` off
/// `remaining` after.
fn pay_from_entries(
    e: &mut Engine,
    changes: u32,
    remaining: &mut i32,
    mut pay: impl FnMut(&mut Engine, u32, i32, u32),
) {
    let mut node = e.mem.u32(changes);
    while node != 0 {
        let data = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(data) == 0 {
            break;
        }
        let data = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(data);
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
        if form != 0
            && u32::from(engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
            )) == 0x74
        {
            let data = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let entry = e.mem.u32(data);
            if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry))
                .into_ret()
                .i32()
                > 0
            {
                let value = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_e8a0,
                    crate::forms::inventory_updates::tes_value_form_get_form_value(
                        e,
                        crate::word_as(form)
                    )
                );
                let data = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let entry = e.mem.u32(data);
                let mut count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry))
                    .into_ret()
                    .i32();
                if value.wrapping_mul(count) > *remaining {
                    // IDIV: a zero value (or i32::MIN / -1) faults as in the exe.
                    count = *remaining / value;
                }
                if count > 0 {
                    pay(e, form, count, node);
                    *remaining = remaining.wrapping_sub(count.wrapping_mul(value));
                }
            }
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

/// The `0x17c` slot call of an actor that hands over `count` of `form`
/// (`form, 0, count, 0, 0, 0, 0, 0, 1, 0`).
fn actor_remove_item(e: &mut Engine, actor: u32, form: u32, count: u32) {
    e.vcall(
        actor,
        0x17c,
        &args![form, 0u32, count, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32],
    );
}

/// `ModelLoader`'s release of the model at `path` (`0045a5e0`).
fn release_model(e: &mut Engine, path: u32) {
    let loader = e.global::<u32>(MODEL_LOADER);
    typed_call!(
        cell_refs::FAMILY,
        0x0045_a5e0,
        cell_refs::tes_p2::fn_0045a5e0(e, Ptr::new(loader), path)
    );
}

/// Formats `words` into `buffer` (`00406d00(buffer, 0x104, ...)`) and releases the model of that
/// path.
fn release_formatted_model(e: &mut Engine, buffer: u32, words: &[u32]) {
    let mut call = vec![buffer, 0x104];
    call.extend_from_slice(words);
    e.call(PRINT_BOUNDED, &call);
    release_model(e, buffer);
}

/// Empties a pointer array from its end (`006f2270` gives the last slot, which is read;
/// `00753140` removes it) while its size is above 0.
fn empty_pointer_array(e: &mut Engine, array: u32) {
    while array_size(e, array) > 0 {
        let last = typed_call!(
            crate::pathing::FAMILY,
            0x006f_2270,
            crate::pathing::unplaced_a_011::array_last_element(e, Ptr::new(array))
        );
        e.mem.u32(last);
        typed_call!(super::FAMILY, 0x0075_3140, fn_00753140(e, Ptr::new(array)));
    }
}

/// Empties the animation list at `offset` (removing heads while the list and its head's data are
/// set), deletes it (`004702f0(list, 1)`) and clears the pointer.
fn delete_animation_list(e: &mut Engine, menu: u32, offset: u32) {
    loop {
        let list = word_at(e, menu, offset);
        if list == 0 {
            break;
        }
        let data = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        if e.mem.u32(data) == 0 {
            break;
        }
        let list = word_at(e, menu, offset);
        let data = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        e.mem.u32(data);
        let list = word_at(e, menu, offset);
        engine_core::typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(list))
        );
    }
    let list = word_at(e, menu, offset);
    if list != 0 {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_02f0,
            crate::scene::containers::list_delete(e, crate::word_as(list), 1u32)
        );
    }
    e.mem.set_u32(menu + offset, 0);
}

/// `008454f0(array, 1)` when the array has elements.
fn release_if_filled(e: &mut Engine, array: u32) {
    if array_size(e, array) > 0 {
        typed_call!(
            dispatch::FAMILY,
            0x0084_54f0,
            dispatch::refs::array_clear(e, Ptr::new(array), 1)
        );
    }
}

// Typed from 007530a0
pub fn fn_007530a0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), NI_OBJECT_ARRAY_VTABLE);
    typed_call!(
        dispatch::FAMILY,
        0x0084_54f0,
        dispatch::refs::array_clear(e, this, 1)
    );
}

// Typed from 007530f0
pub fn fn_007530f0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), CARAVAN_CARD_ARRAY_VTABLE);
    typed_call!(
        dispatch::FAMILY,
        0x0084_54f0,
        dispatch::refs::array_clear(e, this, 1)
    );
}

// Typed from 00753210
pub fn fn_00753210(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), AI_PACKAGE_ARRAY_VTABLE);
    typed_call!(
        dispatch::FAMILY,
        0x0084_54f0,
        dispatch::refs::array_clear(e, this, 1)
    );
}

// Typed from 0073b730
pub fn caravan_ai_package_print_what_is_he_thinking(e: &mut Engine, this: Ptr, hand: u32) {
    let package = this.addr();
    // CaravanAIPackage (Xbox PDB): iValueGoal +0, iCalcResults +4, iTrack +0xc, iRow
    // +0x10, iDeckCard +0x14, iPriority +0x18.
    if hand != 0 {
        let deck_card = word_at(e, package, 0x14);
        let card = array_element(e, hand, deck_card);
        let name = e.vcall(card, 0x130, &args![]).u32();
        typed_call!(
            leaf::FAMILY,
            0x0040_fbe0,
            leaf::nothing(e);
            words THINKING_WITH_CARD_FORMAT,
            word_at(e, package, 0xc),
            word_at(e, package, 0x10),
            word_at(e, package, 0x14),
            word_at(e, package, 0),
            word_at(e, package, 4),
            word_at(e, package, 0x18),
            name
        );
    } else {
        typed_call!(
            leaf::FAMILY,
            0x0040_fbe0,
            leaf::nothing(e);
            words THINKING_FORMAT,
            word_at(e, package, 0xc),
            word_at(e, package, 0x10),
            word_at(e, package, 0x14),
            word_at(e, package, 0),
            word_at(e, package, 4),
            word_at(e, package, 0x18)
        );
    }
}

// Typed from 0073bab0
/// Sets (`set` non-zero) or clears the bits `mask` of `iFlags` (+0xe74).
pub fn caravan_menu_set_flag(e: &mut Engine, this: Ptr<CaravanMenu>, mask: u32, set: u8) {
    let flags = e.get(this, CaravanMenu::iFlags);
    if set != 0 {
        e.set(this, CaravanMenu::iFlags, flags | mask);
    } else {
        e.set(this, CaravanMenu::iFlags, !mask & flags);
    }
}

// Typed from 0073bb10
/// Clears `iFlags` (+0xe74).
pub fn caravan_menu_clear_flags(e: &mut Engine, this: Ptr<CaravanMenu>) {
    e.set(this, CaravanMenu::iFlags, 0);
}

// Typed from 0073bb30
/// `CaravanMenu::GetClass` (Xbox PDB): the class number `0x43b`.
pub fn caravan_menu_get_class(_e: &mut Engine, _this: Ptr<CaravanMenu>) -> u32 {
    CARAVAN_MENU_CLASS
}

// Typed from 0073bb40
pub fn caravan_menu_attach_tile_by_id(e: &mut Engine, this: Ptr<CaravanMenu>, id: i32, tile: u32) {
    if (0..NUM_TILES).contains(&id) {
        e.mem
            .set_u32(this.addr().wrapping_add(TILES + 4 * id as u32), tile);
    }
}

// Typed from 0073bb70
pub fn caravan_menu_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<CaravanMenu>,
    flags: u32,
) -> Ptr<CaravanMenu> {
    typed_call!(super::FAMILY, 0x0073_bba0, caravan_menu_destructor(e, this));
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 0073ca50
pub fn caravan_menu_close(e: &mut Engine) {
    if me(e).addr() == 0 {
        return;
    }
    let menu = me(e);
    e.set(menu, CaravanMenu::eGameState, CA_CLOSING_MENU);
    let class = typed_call!(super::FAMILY, 0x0073_cbe0, fn_0073cbe0(e));
    let open = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(class))
    );
    if open == 0 || e.get(me(e), CaravanMenu::eActiveMenu) != 1 {
        return;
    }
    let player = e.global::<u32>(PLAYER);
    let second = typed_call!(super::FAMILY, 0x0073_cbc0, fn_0073cbc0(e, Ptr::new(player)));
    let player = e.global::<u32>(PLAYER);
    let first = typed_call!(super::FAMILY, 0x0073_cba0, fn_0073cba0(e, Ptr::new(player)));
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(second))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(first))
    );
    let mut index = 0u32;
    loop {
        let deck = me(e).addr() + DECK_ARRAY;
        if index >= array_size(e, deck) {
            break;
        }
        let card = array_element(e, deck, index);
        let list = if typed_call!(super::FAMILY, 0x0073_cb80, fn_0073cb80(e, Ptr::new(card))) != 0 {
            second
        } else {
            first
        };
        let deck = me(e).addr() + DECK_ARRAY;
        let slot = array_slot(e, deck, index);
        crate::forms::unplaced_a_005::prepend(e, list, slot);
        index = index.wrapping_add(1);
    }
}

// Typed from 0073cba0
pub fn fn_0073cba0(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x614)
}

// Typed from 0073cbc0
pub fn fn_0073cbc0(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x618)
}

// Typed from 0073cbe0
/// The menu class number `0x43b`, without an object (no `this`).
pub fn fn_0073cbe0(_e: &mut Engine) -> u32 {
    CARAVAN_MENU_CLASS
}

// Typed from 0073cb80
/// No Xbox PDB name: returns the byte at `this + 0x98` (in `AL`).
pub fn fn_0073cb80(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0x98)
}

// Typed from 007408d0
pub fn fn_007408d0(e: &mut Engine, this: Ptr, value: i32) -> bool {
    if value == 2 || value == 0 {
        e.mem.set_i32(this.addr() + 0x24, value);
        true
    } else {
        false
    }
}

// Typed from 00740900
/// No Xbox PDB name: returns the word at `this + 0x61c`.
pub fn fn_00740900(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x61c)
}

// Typed from 00740920
/// No Xbox PDB name: returns the word at `this + 0x620`.
pub fn fn_00740920(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x620)
}

// Typed from 00740940
/// No Xbox PDB name: returns the word at `this + 0x624`.
pub fn fn_00740940(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x624)
}

// Typed from 00740960
/// No Xbox PDB name: returns the word at `this + 0x628`.
pub fn fn_00740960(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x628)
}

// Typed from 00740e50
/// No Xbox PDB name: returns the word at `this + 0x62c`.
pub fn fn_00740e50(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x62c)
}

// Typed from 00740e70
/// No Xbox PDB name: stores `value` at `this + 0x61c`.
pub fn fn_00740e70(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr() + 0x61c, value);
}

// Typed from 00740e90
/// No Xbox PDB name: stores `value` at `this + 0x620`.
pub fn fn_00740e90(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr() + 0x620, value);
}

// Typed from 00740eb0
/// No Xbox PDB name: stores `value` at `this + 0x624`.
pub fn fn_00740eb0(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr() + 0x624, value);
}

// Typed from 00740ed0
/// No Xbox PDB name: stores `value` at `this + 0x628`.
pub fn fn_00740ed0(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr() + 0x628, value);
}

// Typed from 00740ef0
/// No Xbox PDB name: stores `value` at `this + 0x62c`.
pub fn fn_00740ef0(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr() + 0x62c, value);
}

// Typed from 00740f10
/// Whether any bit of `mask` is set in `iFlags` (+0xe74): 1 or 0.
pub fn caravan_menu_has_flag(e: &mut Engine, this: Ptr<CaravanMenu>, mask: u32) -> bool {
    e.get(this, CaravanMenu::iFlags) & mask != 0
}

// Typed from 007414c0
/// Whether all 0x33 tiles of `pTiles` are set.
pub fn caravan_menu_has_all_tiles(e: &mut Engine, this: Ptr<CaravanMenu>) -> bool {
    (0..NUM_TILES as u32).all(|index| tile(e, this, index) != 0)
}

// Typed from 00747d00
pub fn fn_00747d00(e: &mut Engine, this: Ptr) -> i32 {
    let width = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_5d40,
        crate::interface::interface_manager::interface_manager_get_screen_width(e)
    ))
    .f64();
    let half = x87_div(width, e.global::<f64>(TWO_DOUBLE));
    let value = x87_add(half, x87_m32(e.mem.u32(this.addr() + 0x2c)));
    let wide = typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, value));
    super::low_dword_signed(i64::from_ne_bytes(wide.to_ne_bytes()))
}

// Typed from 007492f0
pub fn caravan_menu_do_down_click(e: &mut Engine, this: Ptr<CaravanMenu>, id: i32, _unused_2: u32) {
    e.mem.set_u8(this.addr() + BYTE_E85, 0);
    if e.get(this, CaravanMenu::eActiveMenu) != 1
        || id != 0xf
        || e.get(this, CaravanMenu::eGameState) != 0
    {
        return;
    }
    let trait_id = e.global::<u32>(UT_CURRENT_VALUE);
    let meter = tile(e, this, 0xf);
    let value = float_trait(e, meter, trait_id);
    let value = typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, value));
    e.set(
        this,
        CaravanMenu::iPrevValue,
        super::low_dword_signed(value as i64),
    );
    e.mem.set_u8(this.addr() + BYTE_E85, 1);
    let interface = e.global::<u32>(CARAVAN_INTERFACE);
    let location = typed_call!(
        super::FAMILY,
        0x0074_7d00,
        fn_00747d00(e, Ptr::new(interface))
    );
    e.set(this, CaravanMenu::iPrevXLocation, location);
}

// Typed from 00749360
pub fn caravan_menu_do_key(e: &mut Engine, this: Ptr<CaravanMenu>, key: i32) -> bool {
    e.mem.set_u32(this.addr() + PENDING_KEY, 0);
    if typed_call!(
        game_update::FAMILY,
        0x004b_71d0,
        game_update::readers::platform_swap(e)
    ) {
        return false;
    }
    if e.get(this, CaravanMenu::eActiveMenu) == 3 {
        let class = e.vcall(this.addr(), 0x34, &args![]).u32();
        if typed_call!(
            super::FAMILY,
            0x0070_2450,
            super::interface_cpp::interface_is_top_menu_id(e, class as i32)
        ) != 0
        {
            typed_call!(super::FAMILY, 0x0073_ca50, caravan_menu_close(e));
            return true;
        }
    }
    let zero = 0u32;
    let gamepad = |e: &mut Engine, slot: u32, button: u32| {
        e.vcall(this.addr(), slot, &args![button, zero]).bool()
    };
    match key {
        0x41 => gamepad(e, 0x38, 0xb),
        0x45 | 0x65 => gamepad(e, 0x38, 0xe),
        0x46 | 0x66 => gamepad(e, 0x38, 0xc),
        0x51 | 0x71 => gamepad(e, 0x38, 0xd),
        0x52 | 0x72 => gamepad(e, 0x3c, 0xa),
        0x53 | 0x73 => gamepad(e, 0x38, 0x10),
        0x57 | 0x77 => gamepad(e, 0x38, 9),
        0x61 => gamepad(e, 0x38, 0xb),
        -0x7fff_ffff..=-0x7fff_fffc => {
            if e.get(this, CaravanMenu::eGameState) == 0 {
                e.mem.set_i32(this.addr() + PENDING_KEY, key);
            }
            false
        }
        _ => false,
    }
}

// Typed from 0074a000
pub fn fn_0074a000(e: &mut Engine, _this: Ptr<CaravanMenu>, index: u32, value: u32) {
    let list = tile(e, me(e), index).wrapping_add(4);
    let mut node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, list));
    loop {
        if node == 0 || list == 0 {
            break;
        }
        let head = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0073_ac90,
            crate::interface::interface_ranges::fn_0073ac90(e, crate::word_as(list))
        );
        if e.mem.u32(head) == 0 {
            break;
        }
        let data = typed_call!(
            multibound::FAMILY,
            0x0063_17a0,
            multibound::getters::item_address(e, Ptr::new(list), Ptr::new(node))
        );
        let child = e.mem.u32(data);
        set_float_bits(e, child, 0xfa9, x87_quiet_bits(value));
        node = typed_call!(
            multibound::FAMILY,
            0x007b_52d0,
            multibound::getters::next_position(e, Ptr::new(list), Ptr::new(node))
        );
    }
}

// Typed from 0074a270
pub fn caravan_menu_cancel_confirm_func(e: &mut Engine) {
    if typed_call!(
        super::FAMILY,
        0x0070_3fa0,
        super::interface_cpp::interface_get_message_menu_result(e)
    ) == 0
    {
        typed_call!(
            super::FAMILY,
            0x0073_bab0,
            caravan_menu_set_flag(e, me(e), CAF_MARKFORCLOSE, 1)
        );
        let owner = e.global::<u32>(CONTROLS_OWNER);
        let controls = typed_call!(
            game_update::FAMILY,
            0x0087_7720,
            game_update::readers::controls(e, owner)
        );
        engine_core::typed_call!(
            crate::bs_core::FAMILY,
            0x00a2_53d0,
            crate::bs_core::xcontrols::controls_clear_user_actions(e, crate::word_as(controls))
        );
    } else {
        typed_call!(
            super::FAMILY,
            0x0073_bab0,
            caravan_menu_set_flag(e, me(e), CAF_DISABLE_ALLCONTROLS, 0)
        );
    }
}

// Typed from 0074ecb0
pub fn caravan_menu_select_whole_track(e: &mut Engine, this: Ptr<CaravanMenu>, track: u32) {
    for row in 0..7 {
        let object = track_geometry(e, this.addr(), track, row);
        let raise = x87_quiet_bits(e.global::<u32>(TRACK_RAISE));
        set_translate(e, object, raise);
        let object = track_geometry(e, this.addr(), track, row);
        update_object(e, object);
    }
}

// Typed from 0074ed40
pub fn caravan_menu_deselect_whole_track(e: &mut Engine, this: Ptr<CaravanMenu>, track: u32) {
    for row in 0..7 {
        let object = track_geometry(e, this.addr(), track, row);
        set_translate(e, object, 0);
        let object = track_geometry(e, this.addr(), track, row);
        update_object(e, object);
    }
}

// Typed from 0074edd0
pub fn caravan_menu_deselect_track_card(e: &mut Engine, this: Ptr<CaravanMenu>) {
    let hidden = x87_quiet_bits(e.global::<u32>(CURSOR_HIDDEN_HEIGHT));
    let cursor = word_at(e, this.addr(), CURSORS);
    set_translate(e, cursor, hidden);
    let hidden = x87_quiet_bits(e.global::<u32>(CURSOR_HIDDEN_HEIGHT));
    let cursor = word_at(e, this.addr(), CURSORS + 4);
    set_translate(e, cursor, hidden);
    let cursor = word_at(e, this.addr(), CURSORS);
    update_object(e, cursor);
    let cursor = word_at(e, this.addr(), CURSORS + 4);
    update_object(e, cursor);
}

// Typed from 0074f600
pub fn fn_0074f600(e: &mut Engine, this: Ptr<CaravanMenu>, track: u32, row: u32) -> i32 {
    let array = card_track(this.addr(), track, row);
    let size = array_size(e, array) as i32;
    if size <= 0 {
        return 0;
    }
    let first = array_element(e, array, 0);
    let mut value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_80e0,
        crate::ai::operations::dialogue_package_get_target_of_conversation(
            e,
            crate::word_as(first)
        )
    ))
    .i32();
    let mut index = 1i32;
    while index < size {
        let card = array_element(e, array, index as u32);
        if engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_80e0,
            crate::ai::operations::dialogue_package_get_target_of_conversation(
                e,
                crate::word_as(card)
            )
        )
        .addr()
            == 0xe
        {
            value = value.wrapping_shl(1);
        }
        index += 1;
    }
    value
}

// Typed from 00752cb0
pub fn fn_00752cb0(e: &mut Engine, this: Ptr<CaravanMenu>, track: u32, value: i32) -> i32 {
    let mut count = 0i32;
    let mut row = 0u32;
    while row < 7 {
        let array = card_track(this.addr(), track, row);
        if array_size(e, array) == 0 {
            break;
        }
        let card = array_element(e, array, 0);
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_80e0,
            crate::ai::operations::dialogue_package_get_target_of_conversation(
                e,
                crate::word_as(card)
            )
        ))
        .i32()
            == value
        {
            count += 1;
        }
        row += 1;
    }
    count.wrapping_mul(value)
}

// Typed from 00752d40
pub fn fn_00752d40(e: &mut Engine, this: Ptr<CaravanMenu>, track: u32, suit: u32) -> u32 {
    let mut sum = 0u32;
    let mut row = 0u32;
    while row < 7 {
        let array = card_track(this.addr(), track, row);
        if array_size(e, array) == 0 {
            break;
        }
        let card = array_element(e, array, 0);
        if super::bits(typed_call!(
            magic::FAMILY,
            0x0040_36b0,
            magic::alchemy_item::cost_override(e, Ptr::new(card))
        )) == suit
        {
            let card = array_element(e, array, 0);
            let value = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008d_80e0,
                crate::ai::operations::dialogue_package_get_target_of_conversation(
                    e,
                    crate::word_as(card)
                )
            )
            .addr();
            sum = value.wrapping_add(sum);
        }
        row += 1;
    }
    sum
}

// Typed from 00752df0
pub fn fn_00752df0(_e: &mut Engine, _this: Ptr<CaravanMenu>, value: i32) -> i32 {
    if value < 0x15 {
        -1
    } else if value > 0x1a {
        1
    } else {
        0
    }
}

// Typed from 00753070
pub fn fn_00753070(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), NI_OBJECT_ARRAY_VTABLE);
    typed_call!(
        pathing::FAMILY,
        0x006b_3eb0,
        pathing::search::init_vertices(e, this.cast(), 0, 0)
    );
    this
}

// Typed from 007530c0
pub fn fn_007530c0(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), CARAVAN_CARD_ARRAY_VTABLE);
    typed_call!(
        pathing::FAMILY,
        0x006b_3eb0,
        pathing::search::init_vertices(e, this.cast(), 0, 0)
    );
    this
}

// Typed from 00753110
pub fn fn_00753110(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), AI_PACKAGE_ARRAY_VTABLE);
    typed_call!(
        pathing::FAMILY,
        0x006b_3eb0,
        pathing::search::init_vertices(e, this.cast(), 0, 0)
    );
    this
}

// Typed from 00753140
pub fn fn_00753140(e: &mut Engine, this: Ptr) {
    let size = e.mem.u32(this.addr() + 8);
    if size == 0 {
        return;
    }
    let buffer = e.mem.u32(this.addr() + 4);
    let last = buffer.wrapping_add(size.wrapping_mul(4)).wrapping_sub(4);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_ba80,
        crate::interface::fields::recipemenu_empty_callback(
            e,
            crate::word_as(this),
            crate::word_as(last),
            1u32
        )
    );
    let size = e.mem.u32(this.addr() + 8);
    e.mem.set_u32(this.addr() + 8, size.wrapping_sub(1));
}

// Typed from 00753180
pub fn fn_00753180(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x0075_30a0, fn_007530a0(e, this));
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 007531b0
pub fn fn_007531b0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x0075_30f0, fn_007530f0(e, this));
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 007531e0
pub fn fn_007531e0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x0075_3210, fn_00753210(e, this));
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

/// `005ae380` (`this` only): the number of entries of a card list.
const CARD_LIST_COUNT: u32 = 0x005a_e380;
/// `BSSimpleArray::AddUninitialized`-like append (`this`, address of the element): `007cb2e0`.
/// Sorts a `BSSimpleArray` with `qsort` (`this`, compare function): `00729970`.
/// The compare function the deck is sorted with.
const DECK_COMPARE: u32 = 0x0059_ae10;
/// The data handler (`TESDataHandler *` global, `011c3f2c`).
/// `0046f310` (`this` = data handler, actor): fills the barter container with the actor's items.
/// `InventoryChanges::GetGoldAmount` (`this` only).
/// The byte at +4 of a form (its type; `00401170`).
/// `TESValueForm::GetFormValue` (cdecl, one word).
/// `NiObject::Clone_ov2` (`this` only).
/// A random integer in `[low, high)` (cdecl: low, high): `00944460`.
/// `NiObjectNET::GetController` (`this`, RTTI).
/// `NiControllerManager`'s RTTI record (`011f36ac`).
/// Makes an `NiFixedString` in a stack slot (`this` = slot, text): `00438170`.
/// Releases an `NiFixedString` stack slot (`this` = slot): `004381b0`.
/// The controller manager's sequence by name (`this`, name slot): `0047a520`.
/// Activates a sequence (`this` = manager, sequence, 0, 0, 1.0, 0.0, 0): `0047aab0`.
/// `NiTimeController::StartAnimations` (cdecl, one word).
/// The node pointer the coins and bills are attached to (`011d91e4`).
/// The sequence names a coin or bill is animated with.
/// The float trait values `UpdateTrackValue` gives a total's tile (`float` 126.0 at `01071abc`, 255.0 at `01023cd8`).
const TRACK_LOW_ALPHA: u32 = 0x0107_1abc;
const TRACK_ALPHA: u32 = 0x0102_3cd8;
/// `double` 0.0 (`01012060`).
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// The bounded `sprintf` (cdecl: buffer, size, format, ...).
const PRINT_BOUNDED: u32 = 0x0040_6d00;
/// The names of the selected hand card and its shadow (`Player-Deck_0%i:%i`, `Player-Deck_0%i_Shadow`).
const HAND_CARD_FORMAT: u32 = 0x0107_1a58;
const HAND_SHADOW_FORMAT: u32 = 0x0107_1a24;

/// More `CaravanMenu` offsets (Xbox PDB names).
const BET_PERCENTAGE: u32 = 0x10c;
const HAND_GEOMETRY: u32 = 0x190;
const PLAYER_DECK: u32 = 0xb04;
const NPC_DECK: u32 = 0xb14;
const PLAYER_HAND: u32 = 0xb24;
const NPC_HAND: u32 = 0xb34;
const TRACK_INFO: u32 = 0xde4;
const SELECTED_CARD: u32 = 0xe48;
const SELECTED_OBJECT: u32 = 0xe4c;
const SELECTED_SHADOW: u32 = 0xe50;

/// `CaravanMenu::enumFlags` (Xbox PDB enum).
const CAF_DISABLE_A: u32 = 4;
const CAF_PLAYERWIN: u32 = 0x400;
const CAF_TRACK_SETUP: u32 = 0x800;

/// `trackInfo[track]` fields (`CaravanMenu::TrackInfo`, Xbox PDB): `eDirection` +0,
/// `eCardSuit` +4, `iValue` +8.
pub(crate) fn track_info(menu: u32, track: u32) -> u32 {
    menu.wrapping_add(TRACK_INFO)
        .wrapping_add(track.wrapping_mul(0xc))
}

/// The word +0xb4 of element `index` of a card array (`008d80e0`).
fn card_b4(e: &mut Engine, array: u32, index: u32) -> u32 {
    let card = array_element(e, array, index);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_80e0,
        crate::ai::operations::dialogue_package_get_target_of_conversation(e, crate::word_as(card))
    )
    .addr()
}

/// The word +0xb8 of element `index` of a card array (`004036b0`).
fn card_b8(e: &mut Engine, array: u32, index: u32) -> u32 {
    let card = array_element(e, array, index);
    super::bits(typed_call!(
        magic::FAMILY,
        0x0040_36b0,
        magic::alchemy_item::cost_override(e, Ptr::new(card))
    ))
}

/// `MIN_OF(MAX_OF(low, value), high)`, as the exe calls them.
fn clamp_calls(e: &mut Engine, low: i32, value: i32, high: i32) -> i32 {
    let raised = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_7b70,
        crate::forms::methods::object_get_3(e, crate::word_as(low), crate::word_as(value))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_8f20,
        crate::forms::methods::object_get_2(e, crate::word_as(raised), crate::word_as(high))
    )
}

// Typed from 0073ced0
pub fn caravan_menu_prepare_caravan_data(e: &mut Engine, this: Ptr<CaravanMenu>) -> bool {
    let player = e.global::<u32>(PLAYER);
    let first = typed_call!(super::FAMILY, 0x0073_cba0, fn_0073cba0(e, Ptr::new(player)));
    let player = e.global::<u32>(PLAYER);
    let second = typed_call!(super::FAMILY, 0x0073_cbc0, fn_0073cbc0(e, Ptr::new(player)));
    let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(second))
    ))
    .u32();
    e.set(this, CaravanMenu::iCardsInDeck, count);
    let in_first = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(first))
    ))
    .u32();
    let in_second = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(second))
    ))
    .u32();
    e.set(
        this,
        CaravanMenu::iTotalCards,
        in_first.wrapping_add(in_second),
    );
    for (list, in_second_list) in [(first, 0u32), (second, 1)] {
        let mut node = list;
        while node != 0 {
            let data = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if e.mem.u32(data) == 0 {
                break;
            }
            let data = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let card = e.mem.u32(data);
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), card);
                engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x006e_2b50,
                    crate::pathing::requests::set_cant_open_doors(
                        e,
                        crate::word_as(card),
                        crate::word_as(in_second_list)
                    )
                );
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x007c_b2e0,
                    crate::ai::components::hitdata_update_array_reserve_slot(
                        e,
                        crate::word_as(this.addr() + DECK_ARRAY),
                        crate::word_as(slot)
                    )
                );
            });
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_9970,
        crate::interface::lifecycle::recipemenu_invoke_qsort(
            e,
            crate::word_as(this.addr() + DECK_ARRAY),
            crate::word_as(DECK_COMPARE)
        )
    );
    let total = e.get(this, CaravanMenu::iTotalCards);
    let jump = if total / 10 > 10 { total / 10 } else { 10 };
    e.set(this, CaravanMenu::iJumpAmount, jump);
    true
}

/// The gold of an inventory-change list plus the value times the count of each entry of
/// form type 0x74 with a positive count (one of the two halves of
/// [`caravan_menu_prepare_betting_currency`]).
fn add_money(e: &mut Engine, this: Ptr<CaravanMenu>, actor: u32, total: u32) {
    let handler = e.global::<u32>(DATA_HANDLER);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0046_f310, crate::forms::plugin_loading::create_barter_container(e, crate::word_as(handler), crate::word_as(actor)); registers handler, actor);
    let handler = e.global::<u32>(DATA_HANDLER);
    let changes = typed_call!(
        super::FAMILY,
        0x0074_0960,
        fn_00740960(e, Ptr::new(handler))
    );
    let gold = crate::geometry::word_of(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004c_b320,
        crate::forms::inventory_stacks::inventory_changes_get_gold_amount(
            e,
            crate::word_as(changes)
        )
    ));
    e.mem.set_u32(this.addr() + total, gold);
    let mut node = e.mem.u32(changes);
    while node != 0 {
        let data = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(data) == 0 {
            break;
        }
        let data = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(data);
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
        if form != 0
            && u32::from(engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
            )) == 0x74
        {
            let data = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let entry = e.mem.u32(data);
            let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry));
            if signed(count) > 0 {
                let data = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let entry = e.mem.u32(data);
                let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry));
                let value = u32::from_ne_bytes(
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0048_e8a0,
                        crate::forms::inventory_updates::tes_value_form_get_form_value(
                            e,
                            crate::word_as(form)
                        )
                    )
                    .to_ne_bytes(),
                );
                let sum = value
                    .wrapping_mul(count)
                    .wrapping_add(e.mem.u32(this.addr() + total));
                e.mem.set_u32(this.addr() + total, sum);
            }
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

/// A word as a signed integer, the bits kept.
fn signed(value: u32) -> i32 {
    i32::from_ne_bytes(value.to_ne_bytes())
}

// Typed from 0073d650
pub fn caravan_menu_prepare_betting_currency(e: &mut Engine, this: Ptr<CaravanMenu>) {
    e.set(this, CaravanMenu::iTotalFunds, 0);
    let player = e.global::<u32>(PLAYER);
    add_money(e, this, player, 0xae4);
    e.mem.set_u32(this.addr() + NPC_TOTAL_FUNDS, 0);
    let challenger = word_at(e, this.addr(), CHALLENGER);
    add_money(e, this, challenger, NPC_TOTAL_FUNDS);
}

// Typed from 0074cc70
pub fn fn_0074cc70(e: &mut Engine, this: Ptr<CaravanMenu>, won: u8) {
    let menu = this.addr();
    let mut remaining = e.mem.i32(menu + ANTE);
    let handler = e.global::<u32>(DATA_HANDLER);
    if won != 0 {
        let challenger = word_at(e, menu, CHALLENGER);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0046_f310, crate::forms::plugin_loading::create_barter_container(e, crate::word_as(handler), crate::word_as(challenger)); registers handler, challenger);
        let changes = typed_call!(
            super::FAMILY,
            0x0074_0960,
            fn_00740960(e, Ptr::new(e.global::<u32>(DATA_HANDLER)))
        );
        pay_from_entries(e, changes, &mut remaining, |e, form, count, node| {
            e.with_stack(0xc, |e, entry| {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_1610,
                    crate::forms::lifecycle::tes_container_tes_container(e, crate::word_as(entry))
                );
                engine_core::typed_call!(crate::forms::FAMILY, 0x0048_18e0, crate::forms::actor_inventory::merge_container_item(e, crate::word_as(entry), crate::word_as(form), crate::word_as(count), crate::word_as(0u32)); registers entry, form, count, 0u32);
                let player = e.global::<u32>(PLAYER);
                engine_core::typed_call!(crate::forms::FAMILY, 0x0048_21a0, crate::forms::actor_inventory::give_items(e, crate::word_as(entry), crate::word_as(player), crate::word_as(0u32)); registers entry, player, 0u32);
                let challenger = word_at(e, menu, CHALLENGER);
                let owner = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, challenger));
                let data = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let item = e.mem.u32(data);
                let handler = e.global::<u32>(DATA_HANDLER);
                engine_core::typed_call!(crate::forms::FAMILY, 0x0046_f640, crate::forms::plugin_loading::remove_item_barter_container(e, crate::word_as(handler), crate::word_as(item), crate::word_as(count), crate::word_as(owner)); registers handler, item, count, owner);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_1680,
                    crate::forms::operations::tescontainer_destruct(e, crate::word_as(entry))
                );
            });
        });
        if remaining != 0 {
            e.with_stack(0x18, |e, frame| {
                let entry = frame.addr();
                let change = frame.addr() + 0xc;
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_1610,
                    crate::forms::lifecycle::tes_container_tes_container(e, crate::word_as(entry))
                );
                let caps = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_39c0,
                    crate::forms::tesform::form_by_id(e, crate::word_as(CAPS_FORM_ID))
                );
                engine_core::typed_call!(crate::forms::FAMILY, 0x0048_18e0, crate::forms::actor_inventory::merge_container_item(e, crate::word_as(entry), crate::word_as(caps), crate::word_as(remaining), crate::word_as(0u32)); registers entry, caps, remaining, 0u32);
                let player = e.global::<u32>(PLAYER);
                engine_core::typed_call!(crate::forms::FAMILY, 0x0048_21a0, crate::forms::actor_inventory::give_items(e, crate::word_as(entry), crate::word_as(player), crate::word_as(0u32)); registers entry, player, 0u32);
                let caps = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_39c0,
                    crate::forms::tesform::form_by_id(e, crate::word_as(CAPS_FORM_ID))
                );
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004b_c550,
                    crate::forms::component_queries::item_change_item_change(
                        e,
                        crate::word_as(change),
                        crate::word_as(caps),
                        crate::word_as(0u32)
                    )
                );
                let gold = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004c_b320,
                    crate::forms::inventory_stacks::inventory_changes_get_gold_amount(
                        e,
                        crate::word_as(changes)
                    )
                );
                if gold > remaining {
                    let challenger = word_at(e, menu, CHALLENGER);
                    let owner =
                        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, challenger));
                    let handler = e.global::<u32>(DATA_HANDLER);
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0046_f640, crate::forms::plugin_loading::remove_item_barter_container(e, crate::word_as(handler), crate::word_as(change), crate::word_as(remaining), crate::word_as(owner)); registers handler, change, remaining, owner);
                } else {
                    let challenger = word_at(e, menu, CHALLENGER);
                    let owner =
                        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, challenger));
                    let gold = crate::geometry::word_of(engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x004c_b320,
                        crate::forms::inventory_stacks::inventory_changes_get_gold_amount(
                            e,
                            crate::word_as(changes)
                        )
                    ));
                    let handler = e.global::<u32>(DATA_HANDLER);
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0046_f640, crate::forms::plugin_loading::remove_item_barter_container(e, crate::word_as(handler), crate::word_as(change), crate::word_as(gold), crate::word_as(owner)); registers handler, change, gold, owner);
                    let gold = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x004c_b320,
                        crate::forms::inventory_stacks::inventory_changes_get_gold_amount(
                            e,
                            crate::word_as(changes)
                        )
                    );
                    let rest = remaining.wrapping_sub(gold) as u32;
                    let caps = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0048_39c0,
                        crate::forms::tesform::form_by_id(e, crate::word_as(CAPS_FORM_ID))
                    );
                    let challenger = word_at(e, menu, CHALLENGER);
                    actor_remove_item(e, challenger, caps, rest);
                }
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004b_c5f0,
                    crate::forms::inventory_stacks::release_extra_list(e, crate::word_as(change))
                );
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_1680,
                    crate::forms::operations::tescontainer_destruct(e, crate::word_as(entry))
                );
            });
        }
    } else {
        let player = e.global::<u32>(PLAYER);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0046_f310, crate::forms::plugin_loading::create_barter_container(e, crate::word_as(handler), crate::word_as(player)); registers handler, player);
        let changes = typed_call!(
            super::FAMILY,
            0x0074_0960,
            fn_00740960(e, Ptr::new(e.global::<u32>(DATA_HANDLER)))
        );
        pay_from_entries(e, changes, &mut remaining, |e, form, count, _node| {
            e.with_stack(0xc, |e, entry| {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_1610,
                    crate::forms::lifecycle::tes_container_tes_container(e, crate::word_as(entry))
                );
                engine_core::typed_call!(crate::forms::FAMILY, 0x0048_18e0, crate::forms::actor_inventory::merge_container_item(e, crate::word_as(entry), crate::word_as(form), crate::word_as(count), crate::word_as(0u32)); registers entry, form, count, 0u32);
                let challenger = e.mem.u32(menu + CHALLENGER);
                engine_core::typed_call!(crate::forms::FAMILY, 0x0048_21a0, crate::forms::actor_inventory::give_items(e, crate::word_as(entry), crate::word_as(challenger), crate::word_as(0u32)); registers entry, challenger, 0u32);
                let player = e.global::<u32>(PLAYER);
                actor_remove_item(e, player, form, count as u32);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_1680,
                    crate::forms::operations::tescontainer_destruct(e, crate::word_as(entry))
                );
            });
        });
        if remaining != 0 {
            e.with_stack(0xc, |e, entry| {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_1610,
                    crate::forms::lifecycle::tes_container_tes_container(e, crate::word_as(entry))
                );
                let caps = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_39c0,
                    crate::forms::tesform::form_by_id(e, crate::word_as(CAPS_FORM_ID))
                );
                engine_core::typed_call!(crate::forms::FAMILY, 0x0048_18e0, crate::forms::actor_inventory::merge_container_item(e, crate::word_as(entry), crate::word_as(caps), crate::word_as(remaining), crate::word_as(0u32)); registers entry, caps, remaining, 0u32);
                let challenger = e.mem.u32(menu + CHALLENGER);
                engine_core::typed_call!(crate::forms::FAMILY, 0x0048_21a0, crate::forms::actor_inventory::give_items(e, crate::word_as(entry), crate::word_as(challenger), crate::word_as(0u32)); registers entry, challenger, 0u32);
                let player = e.global::<u32>(PLAYER);
                let count = if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0089_1d70,
                    crate::ai::actor_p3::actor_get_gold_amount(e, crate::word_as(player))
                ))
                .i32()
                    > remaining
                {
                    remaining as u32
                } else {
                    let player = e.global::<u32>(PLAYER);
                    engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0089_1d70,
                        crate::ai::actor_p3::actor_get_gold_amount(e, crate::word_as(player))
                    )
                };
                let caps = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_39c0,
                    crate::forms::tesform::form_by_id(e, crate::word_as(CAPS_FORM_ID))
                );
                let player = e.global::<u32>(PLAYER);
                actor_remove_item(e, player, caps, count);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_1680,
                    crate::forms::operations::tescontainer_destruct(e, crate::word_as(entry))
                );
            });
        }
    }
}

// Typed from 00740980
/// `CaravanMenu::PrepareResultsMenu` (Xbox PDB name from the call graph): sets the game state to
/// 3 and, on a win, adds the ante to the player's winnings, counts a win and keeps the biggest,
/// increments the misc stat 0x25 and plays the win sound (on a loss the losses, the loss count,
/// stat 0x26 and the lose sound). Then fills the results tile's info rectangle, writes
/// `won / lost` into tile 31's text traits, pokes tiles 31 to 34 with the winnings, losses and
/// biggest win, sets the result caption and hides all but the results tile, sets the four
/// caption lines and pays the ante.
pub fn caravan_menu_prepare_results_menu(e: &mut Engine, this: Ptr<CaravanMenu>) {
    let menu = this.addr();
    e.set(this, CaravanMenu::eGameState, 3);
    if typed_call!(
        super::FAMILY,
        0x0074_0f10,
        caravan_menu_has_flag(e, this, CAF_PLAYERWIN)
    ) {
        let player = Ptr::new(e.global::<u32>(PLAYER));
        let winnings = typed_call!(super::FAMILY, 0x0074_0900, fn_00740900(e, player))
            .wrapping_add(e.mem.u32(menu + ANTE));
        typed_call!(
            super::FAMILY,
            0x0074_0e70,
            fn_00740e70(e, Ptr::new(e.global::<u32>(PLAYER)), winnings)
        );
        let won = typed_call!(
            super::FAMILY,
            0x0074_0940,
            fn_00740940(e, Ptr::new(e.global::<u32>(PLAYER)))
        )
        .wrapping_add(1);
        typed_call!(
            super::FAMILY,
            0x0074_0eb0,
            fn_00740eb0(e, Ptr::new(e.global::<u32>(PLAYER)), won)
        );
        let biggest = typed_call!(
            super::FAMILY,
            0x0074_0e50,
            fn_00740e50(e, Ptr::new(e.global::<u32>(PLAYER)))
        );
        if e.mem.u32(menu + ANTE) > biggest {
            let ante = e.mem.u32(menu + ANTE);
            typed_call!(
                super::FAMILY,
                0x0074_0ef0,
                fn_00740ef0(e, Ptr::new(e.global::<u32>(PLAYER)), ante)
            );
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004d_5c60,
            crate::forms::operations::misc_stat_manager_increment(e, crate::word_as(0x25u32))
        );
        play_sound(e, WIN_SOUND);
    } else {
        let losses = typed_call!(
            super::FAMILY,
            0x0074_0920,
            fn_00740920(e, Ptr::new(e.global::<u32>(PLAYER)))
        )
        .wrapping_add(e.mem.u32(menu + ANTE));
        typed_call!(
            super::FAMILY,
            0x0074_0e90,
            fn_00740e90(e, Ptr::new(e.global::<u32>(PLAYER)), losses)
        );
        let lost = typed_call!(
            super::FAMILY,
            0x0074_0960,
            fn_00740960(e, Ptr::new(e.global::<u32>(PLAYER)))
        )
        .wrapping_add(1);
        typed_call!(
            super::FAMILY,
            0x0074_0ed0,
            fn_00740ed0(e, Ptr::new(e.global::<u32>(PLAYER)), lost)
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004d_5c60,
            crate::forms::operations::misc_stat_manager_increment(e, crate::word_as(0x26u32))
        );
        play_sound(e, LOSE_SOUND);
    }
    let results = tile(e, this, 3);
    grow_info_rect(e, results, RESULTS_INFO_RECT);
    e.with_stack(0x104, |e, buffer| {
        let lost = typed_call!(
            super::FAMILY,
            0x0074_0960,
            fn_00740960(e, Ptr::new(e.global::<u32>(PLAYER)))
        );
        let won = typed_call!(
            super::FAMILY,
            0x0074_0940,
            fn_00740940(e, Ptr::new(e.global::<u32>(PLAYER)))
        );
        e.call(
            PRINT_BOUNDED,
            &args![buffer, 0x104u32, GAMES_FORMAT, won, lost],
        );
        poke_value(e, this, 31);
        let winnings = typed_call!(
            super::FAMILY,
            0x0074_0900,
            fn_00740900(e, Ptr::new(e.global::<u32>(PLAYER)))
        );
        let value_trait = e.global::<u32>(UT_VALUE);
        let target = tile(e, this, 31);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_5c60,
            crate::interface::interface_manager::fn_00715c60(
                e,
                crate::word_as(target),
                crate::word_as(value_trait),
                crate::word_as(winnings)
            )
        );
        poke_value(e, this, 32);
        let losses = typed_call!(
            super::FAMILY,
            0x0074_0920,
            fn_00740920(e, Ptr::new(e.global::<u32>(PLAYER)))
        );
        let value_trait = e.global::<u32>(UT_VALUE);
        let target = tile(e, this, 32);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_5c60,
            crate::interface::interface_manager::fn_00715c60(
                e,
                crate::word_as(target),
                crate::word_as(value_trait),
                crate::word_as(losses)
            )
        );
        poke_value(e, this, 33);
        let value_trait = e.global::<u32>(UT_VALUE);
        let target = tile(e, this, 33);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(target),
                crate::word_as(value_trait),
                crate::word_as(buffer),
                1u8
            )
        );
    });
    poke_value(e, this, 34);
    let biggest = typed_call!(
        super::FAMILY,
        0x0074_0e50,
        fn_00740e50(e, Ptr::new(e.global::<u32>(PLAYER)))
    );
    let value_trait = e.global::<u32>(UT_VALUE);
    let target = tile(e, this, 34);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_5c60,
        crate::interface::interface_manager::fn_00715c60(
            e,
            crate::word_as(target),
            crate::word_as(value_trait),
            crate::word_as(biggest)
        )
    );
    let status = if typed_call!(
        super::FAMILY,
        0x0074_0f10,
        caravan_menu_has_flag(e, this, CAF_PLAYERWIN)
    ) {
        RESULT_WON_SETTING
    } else {
        RESULT_LOST_SETTING
    };
    set_caption(e, this, 35, status);
    for (index, visible) in [(0u32, 0u32), (1, 0), (2, 0), (3, 1)] {
        let target = tile(e, this, index);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(target),
                crate::word_as(0xfa3u32),
                crate::word_as(visible)
            )
        );
    }
    for (index, setting) in (47..).zip(RESULTS_CAPTION_SETTINGS) {
        set_caption(e, this, index, setting);
    }
    let won = typed_call!(
        super::FAMILY,
        0x0074_0f10,
        caravan_menu_has_flag(e, this, CAF_PLAYERWIN)
    );
    typed_call!(
        super::FAMILY,
        0x0074_cc70,
        fn_0074cc70(e, this, u8::from(won))
    );
}

// Typed from 0073bba0
pub fn caravan_menu_destructor(e: &mut Engine, this: Ptr<CaravanMenu>) {
    let menu = this.addr();
    e.mem.set_u32(menu, CARAVAN_MENU_VTABLE);
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(CAMERA_POINTER), Ptr::new(0))
    );
    release_model(e, TABLE_MODEL_PATH);
    let scene = typed_call!(
        multibound::FAMILY,
        0x0045_0b80,
        multibound::getters::shadow_scene_node(e, 1)
    );
    let root = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, MONEY_ROOT));
    e.vcall(scene, 0xe8, &args![root]);
    let scene = typed_call!(
        multibound::FAMILY,
        0x0045_0b80,
        multibound::getters::shadow_scene_node(e, 1)
    );
    typed_call!(
        scene_node::FAMILY,
        0x00b5_d180,
        scene_node::lists::queue_all_removals(e, Ptr::new(scene))
    );
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, MONEY_ROOT)) != 0 {
        let root = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, MONEY_ROOT));
        if typed_call!(
            dispatch::FAMILY,
            0x0045_3470,
            dispatch::scene::esize_of_children(e, Ptr::new(root))
        ) != 0
        {
            let root = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, MONEY_ROOT));
            engine_core::typed_call!(
                crate::refr_3d::FAMILY,
                0x0057_2160,
                crate::refr_3d::queries::fn_00572160(e, crate::word_as(root))
            );
        }
    }
    e.mem.set_u32(menu + TABLE_GEOMETRY, 0);
    e.mem.set_u32(menu + CAMERA_ANIM_MANAGER, 0);
    for index in 0..4 {
        e.mem.set_u32(menu + CAMERA_ANIMATIONS + 4 * index, 0);
    }
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(MONEY_ROOT), Ptr::new(0))
    );
    e.set_global(CARAVAN_MENU, 0u32);
    e.mem.set_u32(menu + CHALLENGER, 0);
    e.mem.set_u32(menu + DECK_PARAM, 0);
    e.with_stack(0x104, |e, buffer| {
        let buffer = buffer.addr();
        release_formatted_model(e, buffer, &[BILL_GRID_FORMAT, MONEY_FOLDER]);
        release_formatted_model(e, buffer, &[COIN_GRID_FORMAT, MONEY_FOLDER]);
        e.mem.set_u32(menu + BILLS_GRID, 0);
        e.mem.set_u32(menu + COINS_GRID, 0);
        for index in 0..3u32 {
            release_formatted_model(e, buffer, &[BILL_FORMAT, MONEY_FOLDER, index + 1]);
            release_formatted_model(e, buffer, &[COIN_FORMAT, MONEY_FOLDER, index + 1]);
            e.mem.set_u32(menu + BILL_GEOMETRY + 4 * index, 0);
            e.mem.set_u32(menu + COIN_GEOMETRY + 4 * index, 0);
        }
    });
    empty_pointer_array(e, menu + LIST_OF_COINS);
    empty_pointer_array(e, menu + LIST_OF_BILLS);
    delete_animation_list(e, menu, LIST_OF_BILL_ANIMATIONS);
    delete_animation_list(e, menu, LIST_OF_COIN_ANIMATIONS);
    typed_call!(
        dispatch::FAMILY,
        0x0084_54f0,
        dispatch::refs::array_clear(e, Ptr::new(menu + INT_LIST_COINS), 1)
    );
    typed_call!(
        dispatch::FAMILY,
        0x0084_54f0,
        dispatch::refs::array_clear(e, Ptr::new(menu + INT_LIST_BILLS), 1)
    );
    let handler = e.global::<u32>(DATA_HANDLER);
    if handler != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_faf0,
            crate::forms::methods::tes_data_handler_clear_barter_container(
                e,
                crate::word_as(handler)
            )
        );
    }
    match e.get(this, CaravanMenu::eActiveMenu) {
        1 => {
            for path in DECK_MENU_MODELS {
                release_model(e, path);
            }
            e.mem.set_u32(menu + INACTIVE_DECK_GEOMETRY, 0);
            e.mem.set_u32(menu + ACTIVE_DECK_GEOMETRY, 0);
            e.mem.set_u32(menu + ACTIVE_DECK_ANIM_MANAGER, 0);
            e.mem.set_u32(menu + INACTIVE_DECK_ANIM_MANAGER, 0);
            for index in 0..6 {
                e.mem
                    .set_u32(menu + INACTIVE_DECK_ANIMATIONS + 4 * index, 0);
                e.mem.set_u32(menu + ACTIVE_DECK_ANIMATIONS + 4 * index, 0);
            }
            release_if_filled(e, menu + DECK_ARRAY);
            for index in 0..0x60 {
                e.mem.set_u32(menu + DECK_FACE_SHADERS + 4 * index, 0);
            }
        }
        2 | 3 => {
            for index in 0..2 {
                e.mem.set_u32(menu + HAND_ANIM_MANAGER + 4 * index, 0);
            }
            for track in 0..6u32 {
                for row in 0..7u32 {
                    e.mem
                        .set_u32(menu + TRACK_ANIM_MANAGER + track * 0x1c + row * 4, 0);
                }
            }
            for track in 0..6u32 {
                let mut row = 0u32;
                while row < 7 {
                    let column = 0u32;
                    while row < 4 {
                        for lane in 0..2u32 {
                            let address = menu
                                + TRACK_ANIMATIONS
                                + track * 0xe0
                                + (row << 5)
                                + column * 8
                                + lane * 4;
                            e.mem.set_u32(address, 0);
                        }
                        // The exe steps the row counter here, not the column.
                        row += 1;
                    }
                    row += 1;
                }
            }
            for deck in [PLAYER_DECK, NPC_DECK, PLAYER_HAND, NPC_HAND] {
                release_if_filled(e, menu + deck);
            }
            for track in 0..6u32 {
                for row in 0..7u32 {
                    let array = card_track(menu, track, row);
                    if array_size(e, array) != 0 {
                        typed_call!(
                            dispatch::FAMILY,
                            0x0084_54f0,
                            dispatch::refs::array_clear(e, Ptr::new(array), 1)
                        );
                    }
                }
            }
            e.with_stack(0x104, |e, buffer| {
                let buffer = buffer.addr();
                for path in GAME_MENU_MODELS {
                    engine_core::typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d30,
                        crate::crt::game_wrappers::strcpy_s(
                            e,
                            crate::word_as(buffer),
                            0x104u32,
                            crate::word_as(path)
                        )
                    );
                    release_model(e, buffer);
                }
                e.mem.set_u32(menu + CURSORS, 0);
                e.mem.set_u32(menu + CURSORS + 4, 0);
                for name in GAME_MENU_FOLDER_MODELS {
                    release_formatted_model(e, buffer, &[PATH_FORMAT, MONEY_FOLDER, name]);
                }
                e.mem.set_u32(menu + HAND_GEOMETRY, 0);
                e.mem.set_u32(menu + HAND_GEOMETRY + 4, 0);
                for index in 0..6 {
                    e.mem.set_u32(menu + TRACK_GRIDS + 4 * index, 0);
                }
                for track in 0..3u32 {
                    for row in 0..7u32 {
                        release_formatted_model(
                            e,
                            buffer,
                            &[PLAYER_TRACK_FORMAT, MONEY_FOLDER, track + 1, row + 1],
                        );
                        e.mem
                            .set_u32(menu + TRACK_GEOMETRY + track * 0x1c + row * 4, 0);
                        release_formatted_model(
                            e,
                            buffer,
                            &[NPC_TRACK_FORMAT, MONEY_FOLDER, track + 1, row + 1],
                        );
                        e.mem.set_u32(
                            menu + TRACK_GEOMETRY + (track + 3) * 0x1c + row * 4 + 0xc,
                            0,
                        );
                    }
                }
            });
        }
        _ => {}
    }
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(menu + CARD_TRACKS),
            0x10u32,
            crate::word_as(0x2au32),
            0x0075_30f0u32
        )
    );
    for deck in [NPC_HAND, PLAYER_HAND, NPC_DECK, PLAYER_DECK] {
        typed_call!(
            super::FAMILY,
            0x0075_30f0,
            fn_007530f0(e, Ptr::new(menu + deck))
        );
    }
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(menu + JOKER_LOCATIONS),
            0x10u32,
            crate::word_as(6u32),
            crate::word_as(INT_ARRAY_DESTRUCT)
        )
    );
    typed_call!(
        super::FAMILY,
        0x0075_30f0,
        fn_007530f0(e, Ptr::new(menu + DECK_ARRAY))
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0069_4e10,
        crate::pathing::navmesh_loadsave::int_array_dtor(e, crate::word_as(menu + INT_LIST_COINS))
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0069_4e10,
        crate::pathing::navmesh_loadsave::int_array_dtor(e, crate::word_as(menu + INT_LIST_BILLS))
    );
    typed_call!(
        super::FAMILY,
        0x0075_30a0,
        fn_007530a0(e, Ptr::new(menu + LIST_OF_BILLS))
    );
    typed_call!(
        super::FAMILY,
        0x0075_30a0,
        fn_007530a0(e, Ptr::new(menu + LIST_OF_COINS))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c520,
        crate::dispatch::menu_lifetime::destroy(e, crate::word_as(this))
    );
}

// Typed from 00749560
pub fn caravan_menu_do_click(e: &mut Engine, this: Ptr<CaravanMenu>, id: i32, _unused_2: u32) {
    if e.get(this, CaravanMenu::eGameState) != 0
        || typed_call!(
            super::FAMILY,
            0x0074_0f10,
            caravan_menu_has_flag(e, this, CAF_DISABLE_ALLCONTROLS)
        )
    {
        return;
    }
    let (slot, button) = match id {
        7 | 14 => (0x38, 0xcu32),
        10 => (0x38, 0x10),
        12 | 19 | 37 => (0x38, 9),
        13 | 36 => (0x38, 0xb),
        20 => (0x38, 0xd),
        21 => (0x38, 0xe),
        22 | 38 => (0x3c, 0xa),
        _ => return,
    };
    e.vcall(this.addr(), slot, &args![button, 0u32]);
}

/// The body shared by `LoadNewBill` (`0074f9b0`) and `0074fc00`: clones geometry
/// `min(kind, 2)` of the table at `geometry`, picks a random placement in `[0, choices)`,
/// plays the clone's controller-manager sequence of that placement's name (when it has a
/// manager) and starts its animations, appends the clone to the array at `list` and the
/// sequence to the list at `animations`, and attaches the clone to the money root (slot
/// +0xdc, flag 1).
///
/// When no sequence was looked up (no manager, or a placement without a name) the exe hands
/// the list the address of its uninitialised stack slot; the model's slot holds 0 there.
fn load_new_money(
    e: &mut Engine,
    this: Ptr<CaravanMenu>,
    kind: i32,
    geometry: u32,
    names: &[u32],
    list: u32,
    animations: u32,
) {
    let kind = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_8f20,
        crate::forms::methods::object_get_2(e, crate::word_as(kind), crate::word_as(2i32))
    ))
    .u32();
    let source = word_at(e, this.addr(), geometry.wrapping_add(kind.wrapping_mul(4)));
    let clone = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d680, crate::nimain::object::clone_default(e, crate::word_as(source)); registers source).u32();
    let choice = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0094_4460,
        crate::ai::operations::playercharacter_query_in_order(
            e,
            crate::word_as(0u32),
            crate::word_as(super::word(names.len()))
        )
    ))
    .u32();
    let manager = typed_call!(
        scene::FAMILY,
        0x00a5_c570,
        scene::passes::get_controller(e, Ptr::new(clone), Ptr::new(CONTROLLER_MANAGER_RTTI))
    );
    e.with_stack(8, |e, slots| {
        let clone_slot = slots.addr();
        let sequence_slot = slots.addr() + 4;
        e.mem.set_u32(clone_slot, clone);
        if let Some(&name) = names.get(choice as usize) {
            if manager.addr() != 0 {
                let sequence = e.with_stack(4, |e, fixed| {
                    let name_slot = engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0043_8170,
                        crate::cell_refs::methods::fixed_string_construct(
                            e,
                            crate::word_as(fixed),
                            crate::word_as(name)
                        )
                    )
                    .addr();
                    let sequence = engine_core::typed_call!(crate::forms::FAMILY, 0x0047_a520, crate::forms::bgsopencloseform::fn_0047a520(e, crate::word_as(manager.addr()), crate::word_as(name_slot)));
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0043_81b0,
                        crate::cell_refs::operations::fixed_string_destruct(
                            e,
                            crate::word_as(fixed)
                        )
                    );
                    sequence
                });
                e.mem.set_u32(sequence_slot, sequence);
                let one = 1.0f32.to_bits();
                engine_core::typed_call!(crate::forms::FAMILY, 0x0047_aab0, crate::forms::components::bgsopencloseform_invoke_sequence_activate(e, crate::word_as(manager.addr()), crate::word_as(sequence), 0u8, 0u8, crate::word_as(one), crate::word_as(0u32), 0u32); words manager.addr(), sequence, 0u32, 0u32, one, 0u32, 0u32);
                engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_d2d0, crate::nimain::time_controller::start_animations(e, crate::word_as(clone)); registers clone);
            }
        }
        engine_core::typed_call!(crate::ai::FAMILY, 0x007c_b2e0, crate::ai::components::hitdata_update_array_reserve_slot(e, crate::word_as(this.addr() + list), crate::word_as(clone_slot)));
        let animation_list = word_at(e, this.addr(), animations);
        crate::forms::unplaced_a_005::prepend(e, animation_list, sequence_slot);
    });
    let root = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, MONEY_ROOT));
    e.vcall(root, 0xdc, &args![clone, 1u32]);
}

// Typed from 0074f9b0
pub fn caravan_menu_load_new_bill(e: &mut Engine, this: Ptr<CaravanMenu>, kind: i32) {
    load_new_money(
        e,
        this,
        kind,
        BILL_GEOMETRY,
        &[TOP_PLACE, BOTTOM_PLACE, ALT_PLACE],
        LIST_OF_BILLS,
        LIST_OF_BILL_ANIMATIONS,
    );
}

// Typed from 0074fc00
pub fn fn_0074fc00(e: &mut Engine, this: Ptr<CaravanMenu>, kind: i32) {
    load_new_money(
        e,
        this,
        kind,
        COIN_GEOMETRY,
        &[TOP_PLACE, BOTTOM_PLACE],
        LIST_OF_COINS,
        LIST_OF_COIN_ANIMATIONS,
    );
}

// Typed from 0074ee70
pub fn caravan_menu_update_track_value(e: &mut Engine, this: Ptr<CaravanMenu>, track: u32) {
    let menu = this.addr();
    let mut total = 0u32;
    let mut rows = 0u32;
    while rows < 7 {
        let mut value = 0u32;
        let array = card_track(menu, track, rows);
        if array_size(e, array) == 0 {
            break;
        }
        let mut index = 0u32;
        while index < array_size(e, array) {
            let card = array_element(e, array, index);
            let address = typed_call!(
                pathing::FAMILY,
                0x006a_b360,
                pathing::point::member_b4(e, Ptr::new(card))
            )
            .addr();
            if index == 0 {
                value = e.mem.u32(address);
            } else if e.mem.u32(address) == 0xe {
                value <<= 1;
            }
            index += 1;
        }
        total = total.wrapping_add(value);
        rows += 1;
    }
    let info = track_info(menu, track);
    e.mem.set_u32(info + 8, total);
    match rows {
        0 => {
            e.mem.set_u32(info + 4, 5);
            e.mem.set_u32(info, 0);
        }
        1 => {
            let first = card_track(menu, track, 0);
            let suit = card_b8(e, first, 0);
            e.mem.set_u32(info + 4, suit);
            let last = card_track(menu, track, rows - 1);
            let mut index = 1u32;
            while index < array_size(e, last) {
                if card_b4(e, last, index) == 0xd {
                    let suit = card_b8(e, last, index);
                    e.mem.set_u32(info + 4, suit);
                }
                index += 1;
            }
            e.mem.set_u32(info, 0);
        }
        _ => {
            let last = card_track(menu, track, rows - 1);
            let before = card_track(menu, track, rows - 2);
            let last_value = signed(card_b4(e, last, 0));
            let before_value = signed(card_b4(e, before, 0));
            let direction = if last_value > before_value {
                1u32
            } else {
                u32::MAX
            };
            e.mem.set_u32(info, direction);
            let suit = card_b8(e, last, 0);
            e.mem.set_u32(info + 4, suit);
            let mut index = 1u32;
            while index < array_size(e, last) {
                if card_b4(e, last, index) == 0xd {
                    let suit = card_b8(e, last, index);
                    e.mem.set_u32(info + 4, suit);
                    let direction = e.mem.u32(info);
                    e.mem.set_u32(info, direction.wrapping_neg());
                }
                index += 1;
            }
        }
    }
    let value_trait = e.global::<u32>(UT_VALUE);
    let total_tile = tile(e, this, 0x17 + track);
    typed_call!(
        dispatch::FAMILY,
        0x00a0_1290,
        dispatch::tile::poke(e, Ptr::new(total_tile), value_trait as i32, 1.0)
    );
    let value_trait = e.global::<u32>(UT_VALUE);
    let value = e.mem.u32(info + 8);
    let total_tile = tile(e, this, 0x17 + track);
    typed_call!(
        dispatch::FAMILY,
        0x0070_0320,
        dispatch::tile::set_int(e, Ptr::new(total_tile), value_trait as i32, signed(value))
    );
    if signed(e.mem.u32(info + 8)) < 0x15 {
        let total_tile = tile(e, this, 0x17 + track);
        typed_call!(
            dispatch::FAMILY,
            0x0070_0320,
            dispatch::tile::set_int(e, Ptr::new(total_tile), 0xff4, 0xff4)
        );
        let alpha = x87_quiet_bits(e.global::<u32>(TRACK_LOW_ALPHA));
        let total_tile = tile(e, this, 0x17 + track);
        set_float_bits(e, total_tile, 0xfa9, alpha);
    }
    let state = if signed(e.mem.u32(info + 8)) > 0x1a {
        2u32
    } else {
        1
    };
    let total_tile = tile(e, this, 0x17 + track);
    typed_call!(
        dispatch::FAMILY,
        0x0070_0320,
        dispatch::tile::set_int(e, Ptr::new(total_tile), 0xff4, signed(state))
    );
    let alpha = x87_quiet_bits(e.global::<u32>(TRACK_ALPHA));
    let total_tile = tile(e, this, 0x17 + track);
    set_float_bits(e, total_tile, 0xfa9, alpha);
}

// Typed from 0074f360
#[allow(clippy::if_same_then_else)] // both sides of the exe's crossing test store 5 - track
pub fn caravan_menu_handle_track_selection(
    e: &mut Engine,
    this: Ptr<CaravanMenu>,
    track_step: i32,
    row_step: i32,
) {
    let old_track = e.get(this, CaravanMenu::iSelectedTrack);
    let old_row = e.get(this, CaravanMenu::iSelectedRow);
    let deck_card = e.get(this, CaravanMenu::iSelectedDeckCard) as u32;
    card_b4(e, this.addr() + PLAYER_HAND, deck_card);
    if track_step != 0 {
        let track = e.get(this, CaravanMenu::iSelectedTrack);
        let track = if old_track < 3 {
            let track = track.wrapping_add(track_step);
            e.set(this, CaravanMenu::iSelectedTrack, track);
            clamp_calls(e, 0, track, 2)
        } else {
            let track = track.wrapping_sub(track_step);
            e.set(this, CaravanMenu::iSelectedTrack, track);
            clamp_calls(e, 3, track, 5)
        };
        e.set(this, CaravanMenu::iSelectedTrack, track);
    }
    if row_step != 0 && old_row == e.get(this, CaravanMenu::iSelectedRow) {
        let row = e.get(this, CaravanMenu::iSelectedRow);
        let row = if e.get(this, CaravanMenu::iSelectedTrack) < 3 {
            row.wrapping_add(row_step)
        } else {
            row.wrapping_sub(row_step)
        };
        e.set(this, CaravanMenu::iSelectedRow, row);
        if row == -1 {
            if e.get(this, CaravanMenu::iSelectedTrack) < 3 {
                e.set(
                    this,
                    CaravanMenu::iSelectedTrack,
                    5i32.wrapping_sub(old_track),
                );
            } else {
                e.set(
                    this,
                    CaravanMenu::iSelectedTrack,
                    5i32.wrapping_sub(old_track),
                );
            }
            e.set(this, CaravanMenu::iSelectedRow, 0);
        } else if row == 7 {
            e.set(this, CaravanMenu::iSelectedRow, 6);
        }
    }
    if track_step == row_step && track_step == 0 {
        e.set(this, CaravanMenu::iSelectedTrack, 0);
        e.set(this, CaravanMenu::iSelectedRow, 0);
        e.set(this, CaravanMenu::iSelectedColumn, 0);
    }
    let track = e.get(this, CaravanMenu::iSelectedTrack) as u32;
    let row = e.get(this, CaravanMenu::iSelectedRow) as u32;
    let count = array_size(e, card_track(this.addr(), track, row));
    e.set(this, CaravanMenu::iSelectedColumn, signed(count));
    let track = e.get(this, CaravanMenu::iSelectedTrack);
    let row = e.get(this, CaravanMenu::iSelectedRow);
    typed_call!(
        super::FAMILY,
        0x0074_e6d0,
        caravan_menu_select_track_card(e, this, track, row)
    );
    let track = e.get(this, CaravanMenu::iSelectedTrack);
    let row = e.get(this, CaravanMenu::iSelectedRow);
    let deck_card = e.get(this, CaravanMenu::iSelectedDeckCard);
    let valid = typed_call!(
        super::FAMILY,
        0x0074_f6c0,
        caravan_menu_is_valid_card_placement(e, this, track, row, deck_card, 0)
    );
    typed_call!(
        super::FAMILY,
        0x0073_bab0,
        caravan_menu_set_flag(e, this, CAF_DISABLE_A, u8::from(!valid))
    );
    typed_call!(
        super::FAMILY,
        0x0074_9a40,
        caravan_menu_update_tile_alpha(e, this, -1)
    );
}

// Typed from 0074f6c0
pub fn caravan_menu_is_valid_card_placement(
    e: &mut Engine,
    this: Ptr<CaravanMenu>,
    track: i32,
    row: i32,
    card: i32,
    npc: u8,
) -> bool {
    if !(0..=5).contains(&track) || !(0..=6).contains(&row) || card < 0 {
        return false;
    }
    let menu = this.addr();
    let hand = menu + if npc != 0 { NPC_HAND } else { PLAYER_HAND };
    let last = array_size(e, hand).wrapping_sub(1);
    if card as u32 > last {
        return false;
    }
    let value = signed(card_b4(e, hand, card as u32));
    let suit = card_b8(e, hand, card as u32);
    let (track, row) = (track as u32, row as u32);
    if typed_call!(
        super::FAMILY,
        0x0074_0f10,
        caravan_menu_has_flag(e, this, CAF_TRACK_SETUP)
    ) {
        return array_size(e, card_track(menu, track, row)) == 0 && value <= 10;
    }
    if value > 10 {
        let count = signed(array_size(e, card_track(menu, track, row)));
        if !(1..=3).contains(&count) {
            return false;
        }
        if row < 6 && array_size(e, card_track(menu, track, row + 1)) != 0 && value == 0xd {
            return false;
        }
        return true;
    }
    if array_size(e, card_track(menu, track, row)) != 0 {
        return false;
    }
    if npc != 0 && track < 3 {
        return false;
    }
    if npc == 0 && track > 2 {
        return false;
    }
    if row == 0 {
        return true;
    }
    let previous_row = card_track(menu, track, row - 1);
    if array_size(e, previous_row) == 0 {
        return false;
    }
    let previous = signed(card_b4(e, previous_row, 0));
    if previous == value {
        return false;
    }
    let info = track_info(menu, track);
    let direction = e.mem.i32(info);
    let track_suit = e.mem.u32(info + 4);
    if direction == 1 && previous >= value && track_suit != suit {
        return false;
    }
    let direction = e.mem.i32(info);
    let track_suit = e.mem.u32(info + 4);
    !(direction == -1 && previous <= value && track_suit != suit)
}

// Typed from 00752e20
pub fn caravan_menu_is_game_over(e: &mut Engine, this: Ptr<CaravanMenu>) -> bool {
    let menu = this.addr();
    for track in 0..6 {
        typed_call!(
            super::FAMILY,
            0x0074_ee70,
            caravan_menu_update_track_value(e, this, track)
        );
    }
    let mut player_pairs = 0i32;
    let mut decided = 0i32;
    let mut npc_pairs = 0i32;
    let mut player_wins = false;
    let mut npc_wins = false;
    for track in 0..3u32 {
        let value = |e: &Engine, track: u32| e.mem.i32(track_info(menu, track) + 8);
        let own = value(e, track);
        if typed_call!(super::FAMILY, 0x0075_2df0, fn_00752df0(e, this, own)) == 0 {
            let facing = value(e, 5 - track);
            if typed_call!(super::FAMILY, 0x0075_2df0, fn_00752df0(e, this, facing)) != 0
                || value(e, track) > value(e, 5 - track)
            {
                player_pairs += 1;
                decided += 1;
            }
        }
        let facing = value(e, 5 - track);
        if typed_call!(super::FAMILY, 0x0075_2df0, fn_00752df0(e, this, facing)) == 0 {
            let own = value(e, track);
            if typed_call!(super::FAMILY, 0x0075_2df0, fn_00752df0(e, this, own)) != 0
                || value(e, track) < value(e, 5 - track)
            {
                npc_pairs += 1;
                decided += 1;
            }
        }
        if player_pairs > npc_pairs && decided == 3 {
            player_wins = true;
        }
        if player_pairs < npc_pairs && decided == 3 {
            npc_wins = true;
        }
    }
    if player_wins {
        typed_call!(
            super::FAMILY,
            0x0073_bab0,
            caravan_menu_set_flag(e, this, CAF_PLAYERWIN, 1)
        );
        return true;
    }
    if npc_wins {
        typed_call!(
            super::FAMILY,
            0x0073_bab0,
            caravan_menu_set_flag(e, this, CAF_PLAYERWIN, 0)
        );
        return true;
    }
    if array_size(e, menu + PLAYER_DECK) == 0 && array_size(e, menu + PLAYER_HAND) == 0 {
        typed_call!(
            super::FAMILY,
            0x0073_bab0,
            caravan_menu_set_flag(e, this, CAF_PLAYERWIN, 0)
        );
        return true;
    }
    if array_size(e, menu + NPC_DECK) == 0 && array_size(e, menu + NPC_HAND) == 0 {
        typed_call!(
            super::FAMILY,
            0x0073_bab0,
            caravan_menu_set_flag(e, this, CAF_PLAYERWIN, 1)
        );
        return true;
    }
    false
}

/// `004bc1f0(object, 0.0, y, z)` with `y` the float at +4 of the selected object's local
/// translation (`0043c490`), then the object's update.
fn place_at_selected_height(
    e: &mut Engine,
    this: Ptr<CaravanMenu>,
    object_offset: u32,
    z_bits: u32,
) {
    let selected = word_at(e, this.addr(), SELECTED_OBJECT);
    let translate = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c490,
        crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(selected))
    )
    .addr();
    let y = x87_quiet_bits(e.mem.u32(translate + 4));
    let object = word_at(e, this.addr(), object_offset);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_c1f0,
        crate::forms::run_004baf10::fn_004bc1f0(
            e,
            crate::word_as(object),
            crate::word_as(0u32),
            crate::word_as(y),
            crate::word_as(z_bits)
        )
    );
    let object = word_at(e, this.addr(), object_offset);
    update_object(e, object);
}

// Typed from 0074e480
pub fn caravan_menu_select_deck_card(e: &mut Engine, this: Ptr<CaravanMenu>, deselect_only: u8) {
    let selected = word_at(e, this.addr(), SELECTED_OBJECT);
    if selected != 0 {
        let translate = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c490,
            crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(selected))
        )
        .addr();
        let z = x87_load32(e.mem.u32(translate + 8));
        // FCOMP; TEST AH,0x41; JNZ: only strictly above 0.0 (NaN skips).
        if z > e.global::<f64>(ZERO_DOUBLE) {
            place_at_selected_height(e, this, SELECTED_OBJECT, 0);
            place_at_selected_height(e, this, SELECTED_SHADOW, 0);
        }
    }
    if deselect_only != 0 {
        return;
    }
    e.with_stack(0x20, |e, buffer| {
        let deck_card = e.get(this, CaravanMenu::iSelectedDeckCard);
        e.call(
            PRINT_BOUNDED,
            &args![
                buffer,
                0x1eu32,
                HAND_CARD_FORMAT,
                deck_card.wrapping_add(1),
                deck_card
            ],
        );
        let hand = word_at(e, this.addr(), HAND_GEOMETRY);
        let object = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_ae30,
            crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                e,
                crate::word_as(hand),
                crate::word_as(buffer)
            )
        )
        .addr();
        e.mem.set_u32(this.addr() + SELECTED_OBJECT, object);
        let deck_card = e.get(this, CaravanMenu::iSelectedDeckCard);
        e.call(
            PRINT_BOUNDED,
            &args![
                buffer,
                0x1eu32,
                HAND_SHADOW_FORMAT,
                deck_card.wrapping_add(1)
            ],
        );
        let hand = word_at(e, this.addr(), HAND_GEOMETRY);
        let shadow = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_ae30,
            crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                e,
                crate::word_as(hand),
                crate::word_as(buffer)
            )
        )
        .addr();
        e.mem.set_u32(this.addr() + SELECTED_SHADOW, shadow);
    });
    let deck_card = e.get(this, CaravanMenu::iSelectedDeckCard) as u32;
    let card = array_element(e, this.addr() + PLAYER_HAND, deck_card);
    e.mem.set_u32(this.addr() + SELECTED_CARD, card);
    let one = 1.0f32.to_bits();
    place_at_selected_height(e, this, SELECTED_OBJECT, one);
    place_at_selected_height(e, this, SELECTED_SHADOW, one);
}

/// The dimmed and the full alpha of a tile (`float` 128.0 at `0101e704`, 255.0 at `01023cd8`).
const DIM_ALPHA: u32 = 0x0101_e704;
/// `double` 100.0 (`01017a40`).
const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
/// `ActorValueOwner::GetClampedActorFloatValue` (`this`, actor value; result in ST0).
const CLAMPED_ACTOR_VALUE: u32 = 0x0066_ef50;
/// `CaravanMenu::enumFlags` (Xbox PDB enum).
const CAF_DISABLE_Y: u32 = 2;
const CAF_DISABLE_B: u32 = 8;
const CAF_DISABLE_X: u32 = 0x10;
const CAF_DISABLE_LB: u32 = 0x20;
const CAF_DISABLE_RB: u32 = 0x40;
const CAF_DISABLE_LT: u32 = 0x80;
const CAF_DISABLE_RT: u32 = 0x100;
const CAF_SELECT_TRACK: u32 = 0x1000;
const CAF_DESTROY_TRACK: u32 = 0x2000;

/// More `CaravanMenu` offsets (Xbox PDB names).
const TABLE_GEOMETRY: u32 = 0x184;
const CAMERA_ANIM_MANAGER: u32 = 0x240;
const CAMERA_ANIMATIONS: u32 = 0x244;
const NEXT_PLAYER_CARD: u32 = 0xe40;
const NEXT_NPC_CARD: u32 = 0xe44;

/// The opponent's betting limit: its funds times `fBetPercentage` plus that times the
/// player's actor value 0x20 (clamped, `0066ef50`) over 100.0, truncated; all read from the
/// singleton.
fn opponent_limit(e: &mut Engine) -> i32 {
    let menu = me(e).addr();
    let funds = f64::from(e.mem.i32(menu + NPC_TOTAL_FUNDS));
    let base = x87_mul(funds, x87_m32(e.mem.u32(menu + BET_PERCENTAGE)));
    let menu = me(e).addr();
    let funds = f64::from(e.mem.i32(menu + NPC_TOTAL_FUNDS));
    let scale = x87_mul(funds, x87_m32(e.mem.u32(menu + BET_PERCENTAGE)));
    let player = e.global::<u32>(PLAYER);
    let skill = e
        .call(
            CLAMPED_ACTOR_VALUE,
            &args![player.wrapping_add(0xa4), 0x20u32],
        )
        .f64();
    let bonus = x87_mul(x87_div(skill, e.global::<f64>(HUNDRED_DOUBLE)), scale);
    let wide = typed_call!(
        crt::FAMILY,
        0x00ec_62c0,
        crt::math::ftol2_sse(e, x87_add(bonus, base))
    );
    super::low_dword_signed(wide as i64)
}

// Typed from 0074a090
pub fn caravan_menu_item_select_callback(e: &mut Engine, amount: i32) {
    let menu = me(e);
    let mut change = amount.wrapping_sub(e.get(menu, CaravanMenu::iPlayerAnte));
    let ante = e.get(menu, CaravanMenu::iPlayerAnte).wrapping_add(amount);
    e.set(menu, CaravanMenu::iPlayerAnte, ante);
    let value_trait = e.global::<u32>(UT_VALUE);
    let bet_tile = tile(e, me(e), 5);
    typed_call!(
        dispatch::FAMILY,
        0x00a0_1290,
        dispatch::tile::poke(e, Ptr::new(bet_tile), value_trait as i32, 1.0)
    );
    let ante = e.get(me(e), CaravanMenu::iPlayerAnte);
    let value_trait = e.global::<u32>(UT_VALUE);
    let bet_tile = tile(e, me(e), 5);
    typed_call!(
        dispatch::FAMILY,
        0x0070_0320,
        dispatch::tile::set_int(e, Ptr::new(bet_tile), value_trait as i32, ante)
    );
    typed_call!(
        super::FAMILY,
        0x0073_bab0,
        caravan_menu_set_flag(e, me(e), CAF_DISABLE_ALLCONTROLS, 0)
    );
    let limit = opponent_limit(e);
    let funds = e.mem.i32(me(e).addr() + NPC_TOTAL_FUNDS);
    let limit = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_8f20,
        crate::forms::methods::object_get_2(e, crate::word_as(limit), crate::word_as(funds))
    );
    let menu = me(e);
    if e.get(menu, CaravanMenu::iPlayerAnte) > e.get(menu, CaravanMenu::iNPCAnte) {
        let ante = e.get(menu, CaravanMenu::iPlayerAnte);
        let raised = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004a_8f20,
            crate::forms::methods::object_get_2(e, crate::word_as(limit), crate::word_as(ante))
        );
        e.set(me(e), CaravanMenu::iNPCAnte, raised);
        let value_trait = e.global::<u32>(UT_VALUE);
        let npc_tile = tile(e, me(e), 4);
        typed_call!(
            dispatch::FAMILY,
            0x00a0_1290,
            dispatch::tile::poke(e, Ptr::new(npc_tile), value_trait as i32, 1.0)
        );
        let ante = e.get(me(e), CaravanMenu::iNPCAnte);
        let value_trait = e.global::<u32>(UT_VALUE);
        let npc_tile = tile(e, me(e), 4);
        typed_call!(
            dispatch::FAMILY,
            0x0070_0320,
            dispatch::tile::set_int(e, Ptr::new(npc_tile), value_trait as i32, ante)
        );
    }
    let ante = e.get(me(e), CaravanMenu::iPlayerAnte);
    let smaller = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_8f20,
        crate::forms::methods::object_get_2(e, crate::word_as(ante), crate::word_as(limit))
    );
    let above = smaller.wrapping_sub(e.get(me(e), CaravanMenu::iNPCAnte));
    let above = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_7b70,
        crate::forms::methods::object_get_3(e, crate::word_as(above), crate::word_as(0i32))
    );
    change = above.wrapping_add(change);
    typed_call!(
        super::FAMILY,
        0x0074_9740,
        caravan_menu_update_caravan_flags(e, me(e))
    );
    typed_call!(
        super::FAMILY,
        0x0074_9a40,
        caravan_menu_update_tile_alpha(e, me(e), -1)
    );
    typed_call!(
        super::FAMILY,
        0x0074_a2c0,
        caravan_menu_update_betting_ui(e, me(e), limit, change)
    );
}

// Typed from 00749740
pub fn caravan_menu_update_caravan_flags(e: &mut Engine, this: Ptr<CaravanMenu>) {
    let menu = this.addr();
    match e.get(this, CaravanMenu::eActiveMenu) {
        0 => {
            let ante = e.get(this, CaravanMenu::iPlayerAnte);
            let disable_y = !(ante > 0 || e.get(this, CaravanMenu::iNPCAnte) == 0);
            typed_call!(
                super::FAMILY,
                0x0073_bab0,
                caravan_menu_set_flag(e, this, CAF_DISABLE_Y, u8::from(disable_y))
            );
            if e.get(this, CaravanMenu::iTotalFunds) == 0 {
                typed_call!(
                    super::FAMILY,
                    0x0073_bab0,
                    caravan_menu_set_flag(e, this, CAF_DISABLE_A, 1)
                );
                typed_call!(
                    super::FAMILY,
                    0x0073_bab0,
                    caravan_menu_set_flag(e, this, CAF_DISABLE_X, 1)
                );
            } else if e.get(this, CaravanMenu::iPlayerAnte) > 0 {
                typed_call!(
                    super::FAMILY,
                    0x0073_bab0,
                    caravan_menu_set_flag(e, this, CAF_DISABLE_A, 0)
                );
                typed_call!(
                    super::FAMILY,
                    0x0073_bab0,
                    caravan_menu_set_flag(e, this, CAF_DISABLE_X, 0)
                );
                let ante = e.get(this, CaravanMenu::iPlayerAnte);
                let disable_a = if ante >= e.get(this, CaravanMenu::iNPCAnte) {
                    true
                } else if ante < e.get(this, CaravanMenu::iTotalFunds) {
                    false
                } else {
                    ante < e.get(this, CaravanMenu::iNPCAnte)
                };
                if disable_a {
                    typed_call!(
                        super::FAMILY,
                        0x0073_bab0,
                        caravan_menu_set_flag(e, this, CAF_DISABLE_A, 1)
                    );
                }
                let ante = e.get(this, CaravanMenu::iPlayerAnte);
                if ante >= e.get(this, CaravanMenu::iTotalFunds) {
                    typed_call!(
                        super::FAMILY,
                        0x0073_bab0,
                        caravan_menu_set_flag(e, this, CAF_DISABLE_X, 1)
                    );
                }
            } else {
                typed_call!(
                    super::FAMILY,
                    0x0073_bab0,
                    caravan_menu_set_flag(e, this, CAF_DISABLE_A, 0)
                );
                typed_call!(
                    super::FAMILY,
                    0x0073_bab0,
                    caravan_menu_set_flag(e, this, CAF_DISABLE_X, 0)
                );
            }
        }
        1 => {
            let trait_id = e.global::<u32>(UT_CURRENT_VALUE);
            let meter = tile(e, this, 0xf);
            let value = float_trait(e, meter, trait_id);
            let index = super::low_dword(typed_call!(
                crt::FAMILY,
                0x00ec_62c0,
                crt::math::ftol2_sse(e, value)
            ));
            let card = array_element(e, menu + DECK_ARRAY, index);
            if typed_call!(super::FAMILY, 0x0073_cb80, fn_0073cb80(e, Ptr::new(card))) != 0 {
                typed_call!(
                    super::FAMILY,
                    0x0073_bab0,
                    caravan_menu_set_flag(e, this, CAF_DISABLE_A, 1)
                );
                typed_call!(
                    super::FAMILY,
                    0x0073_bab0,
                    caravan_menu_set_flag(e, this, CAF_DISABLE_X, 0)
                );
            } else {
                typed_call!(
                    super::FAMILY,
                    0x0073_bab0,
                    caravan_menu_set_flag(e, this, CAF_DISABLE_A, 0)
                );
                typed_call!(
                    super::FAMILY,
                    0x0073_bab0,
                    caravan_menu_set_flag(e, this, CAF_DISABLE_X, 1)
                );
            }
            let alpha = if e.get(this, CaravanMenu::iCardsInDeck) < 0x1e {
                typed_call!(
                    super::FAMILY,
                    0x0073_bab0,
                    caravan_menu_set_flag(e, this, CAF_DISABLE_Y, 1)
                );
                DIM_ALPHA
            } else {
                typed_call!(
                    super::FAMILY,
                    0x0073_bab0,
                    caravan_menu_set_flag(e, this, CAF_DISABLE_Y, 0)
                );
                TRACK_ALPHA
            };
            let bits = x87_quiet_bits(e.global::<u32>(alpha));
            let cards_tile = tile(e, this, 8);
            set_float_bits(e, cards_tile, 0xfa9, bits);
            if e.get(this, CaravanMenu::iCardsInDeck) < 1 {
                typed_call!(
                    super::FAMILY,
                    0x0073_bab0,
                    caravan_menu_set_flag(e, this, CAF_DISABLE_X, 1)
                );
            }
            if e.get(this, CaravanMenu::iCardsInDeck) >= 0x6c {
                typed_call!(
                    super::FAMILY,
                    0x0073_bab0,
                    caravan_menu_set_flag(e, this, CAF_DISABLE_A, 1)
                );
            }
            typed_call!(
                super::FAMILY,
                0x0073_bab0,
                caravan_menu_set_flag(e, this, CAF_DISABLE_LB, 1)
            );
        }
        2 => {
            if array_size(e, menu + PLAYER_DECK) == 0 {
                e.mem.set_i32(menu + NEXT_PLAYER_CARD, -1);
                typed_call!(
                    super::FAMILY,
                    0x0073_bab0,
                    caravan_menu_set_flag(e, this, CAF_DISABLE_LT, 1)
                );
            }
            if array_size(e, menu + NPC_DECK) == 0 {
                e.mem.set_i32(menu + NEXT_NPC_CARD, -1);
            }
            let has_cards = array_size(e, card_track(menu, 0, 0)) != 0
                || array_size(e, card_track(menu, 1, 0)) != 0
                || array_size(e, card_track(menu, 2, 0)) != 0;
            let disable = !has_cards
                || typed_call!(
                    super::FAMILY,
                    0x0074_0f10,
                    caravan_menu_has_flag(e, this, CAF_TRACK_SETUP)
                );
            typed_call!(
                super::FAMILY,
                0x0073_bab0,
                caravan_menu_set_flag(e, this, CAF_DISABLE_RT, u8::from(disable))
            );
        }
        _ => {}
    }
}

// Typed from 00749a40
pub fn caravan_menu_update_tile_alpha(e: &mut Engine, this: Ptr<CaravanMenu>, index: i32) {
    let index = if index == -1 {
        e.get(this, CaravanMenu::eActiveMenu)
    } else {
        index
    };
    let fade = |e: &mut Engine, alpha: u32| {
        let bits = x87_quiet_bits(e.global::<u32>(alpha));
        typed_call!(
            super::FAMILY,
            0x0074_a000,
            fn_0074a000(e, this, index as u32, bits)
        );
    };
    let by_flag = |e: &mut Engine, mask: u32| {
        let dim = typed_call!(
            super::FAMILY,
            0x0074_0f10,
            caravan_menu_has_flag(e, this, mask)
        ) || typed_call!(
            super::FAMILY,
            0x0074_0f10,
            caravan_menu_has_flag(e, this, CAF_DISABLE_ALLCONTROLS)
        );
        fade(e, if dim { DIM_ALPHA } else { TRACK_ALPHA });
    };
    match index {
        0 => {
            for child in [7, 0x25, 0x24] {
                typed_call!(
                    super::FAMILY,
                    0x0074_9a40,
                    caravan_menu_update_tile_alpha(e, this, child)
                );
            }
        }
        1 => {
            for child in [8, 9, 0xb, 0xa, 0xc, 0xd, 0xe] {
                typed_call!(
                    super::FAMILY,
                    0x0074_9a40,
                    caravan_menu_update_tile_alpha(e, this, child)
                );
            }
        }
        2 => {
            for child in [0x14, 0x15, 0x13, 0x16] {
                typed_call!(
                    super::FAMILY,
                    0x0074_9a40,
                    caravan_menu_update_tile_alpha(e, this, child)
                );
            }
        }
        7 => by_flag(e, CAF_DISABLE_Y),
        8 => {
            if typed_call!(
                super::FAMILY,
                0x0074_0f10,
                caravan_menu_has_flag(e, this, CAF_DISABLE_Y)
            ) {
                fade(e, DIM_ALPHA);
            } else {
                fade(e, TRACK_ALPHA);
                let alpha = if e.get(this, CaravanMenu::iCardsInDeck) < 0x1e {
                    DIM_ALPHA
                } else {
                    TRACK_ALPHA
                };
                let bits = x87_quiet_bits(e.global::<u32>(alpha));
                let list = tile(e, this, index as u32).wrapping_add(4);
                let head = engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0073_ac90,
                    crate::interface::interface_ranges::fn_0073ac90(e, crate::word_as(list))
                );
                let child = e.mem.u32(head);
                set_float_bits(e, child, 0xfa9, bits);
            }
        }
        9 | 0xb => fade(e, TRACK_ALPHA),
        0xa => {
            let dim = typed_call!(
                super::FAMILY,
                0x0074_0f10,
                caravan_menu_has_flag(e, this, CAF_DISABLE_RB)
            );
            fade(e, if dim { DIM_ALPHA } else { TRACK_ALPHA });
        }
        0xc | 0x13 | 0x25 => by_flag(e, CAF_DISABLE_A),
        0xd | 0x24 => by_flag(e, CAF_DISABLE_X),
        0xe => by_flag(e, CAF_DISABLE_Y),
        0x14 => by_flag(e, CAF_DISABLE_LT),
        0x15 => by_flag(e, CAF_DISABLE_RT),
        0x16 => by_flag(e, CAF_DISABLE_B),
        _ => {}
    }
}

/// A setting's string value (`ECX` = the setting): `00403df0`.
/// The message box shower (cdecl, 11 words): `00703e80`.
const SHOW_MESSAGE: u32 = 0x0070_3e80;
/// The three settings of the forfeit question (message, then the two buttons, as pushed).
const FORFEIT_MESSAGE_SETTING: u32 = 0x011d_43b4;
const FORFEIT_YES_SETTING: u32 = 0x011d_34f8;
const FORFEIT_NO_SETTING: u32 = 0x011d_3684;
/// `CaravanMenu::CancelConfirmFunc`, the message box callback.
const CANCEL_CONFIRM_CALLBACK: u32 = 0x0074_a270;
/// The address of a form's texture name (`0050d100`: `this + 0x9c`).
const TEXTURE_NAME_ADDRESS: u32 = 0x0050_d100;
/// The format and prefix the texture path is built with (`%s%s`, `Textures\`).
const PATH_FORMAT: u32 = 0x0101_996c;
const TEXTURES_PREFIX: u32 = 0x0101_d7fc;
/// `SwapPlatformLanguageTexturePath` (cdecl: path, out, size).
/// The `TES` global (`011dea10`).
const TES: u32 = 0x011d_ea10;
/// The name of a track card object (`Card_0%i:%i`).
const TRACK_CARD_FORMAT: u32 = 0x0107_1a6c;

/// `Interface::IsTopMenuID` of the menu's class (`this` slot +0x34).
fn is_top_menu(e: &mut Engine, this: Ptr<CaravanMenu>) -> bool {
    let class = e.vcall(this.addr(), 0x34, &args![]).u32();
    typed_call!(
        super::FAMILY,
        0x0070_2450,
        super::interface_cpp::interface_is_top_menu_id(e, class as i32)
    ) != 0
}

/// `Controls::ClearUserActions` on the instance of `011dea0c`.
fn clear_user_actions(e: &mut Engine) {
    let owner = e.global::<u32>(CONTROLS_OWNER);
    let controls = typed_call!(
        game_update::FAMILY,
        0x0087_7720,
        game_update::readers::controls(e, owner)
    );
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00a2_53d0,
        crate::bs_core::xcontrols::controls_clear_user_actions(e, crate::word_as(controls))
    );
}

// Typed from 007490e0
pub fn caravan_menu_do_gamepad_up_event(
    e: &mut Engine,
    this: Ptr<CaravanMenu>,
    button: i32,
    _unused_2: u32,
) -> bool {
    if typed_call!(
        super::FAMILY,
        0x0074_0f10,
        caravan_menu_has_flag(e, this, CAF_DISABLE_ALLCONTROLS)
    ) || button != 0xa
    {
        return false;
    }
    if e.get(this, CaravanMenu::eActiveMenu) == 3 && is_top_menu(e, this) {
        typed_call!(super::FAMILY, 0x0073_ca50, caravan_menu_close(e));
    }
    match e.get(this, CaravanMenu::eActiveMenu) {
        0 | 1 => {
            if is_top_menu(e, this) {
                typed_call!(super::FAMILY, 0x0073_ca50, caravan_menu_close(e));
            }
            clear_user_actions(e);
        }
        2 => {
            if typed_call!(
                super::FAMILY,
                0x0074_0f10,
                caravan_menu_has_flag(e, this, CAF_SELECT_TRACK)
            ) {
                if typed_call!(
                    super::FAMILY,
                    0x0074_0f10,
                    caravan_menu_has_flag(e, this, CAF_DESTROY_TRACK)
                ) {
                    let track = e.get(this, CaravanMenu::iSelectedTrack) as u32;
                    typed_call!(
                        super::FAMILY,
                        0x0074_ed40,
                        caravan_menu_deselect_whole_track(e, this, track)
                    );
                } else {
                    typed_call!(
                        super::FAMILY,
                        0x0074_edd0,
                        caravan_menu_deselect_track_card(e, this)
                    );
                }
                typed_call!(
                    super::FAMILY,
                    0x0073_bab0,
                    caravan_menu_set_flag(e, this, CAF_DESTROY_TRACK, 0)
                );
                typed_call!(
                    super::FAMILY,
                    0x0073_bab0,
                    caravan_menu_set_flag(e, this, CAF_SELECT_TRACK, 0)
                );
                typed_call!(
                    super::FAMILY,
                    0x0073_bab0,
                    caravan_menu_set_flag(e, this, CAF_DISABLE_A, 0)
                );
                typed_call!(
                    super::FAMILY,
                    0x0073_bab0,
                    caravan_menu_set_flag(e, this, CAF_DISABLE_X, 1)
                );
                typed_call!(
                    super::FAMILY,
                    0x0074_9a40,
                    caravan_menu_update_tile_alpha(e, this, -1)
                );
            } else if is_top_menu(e, this) {
                let no = typed_call!(
                    game_update::FAMILY,
                    0x0040_3df0,
                    game_update::readers::setting_string(e, FORFEIT_NO_SETTING)
                );
                let yes = typed_call!(
                    game_update::FAMILY,
                    0x0040_3df0,
                    game_update::readers::setting_string(e, FORFEIT_YES_SETTING)
                );
                let message = typed_call!(
                    game_update::FAMILY,
                    0x0040_3df0,
                    game_update::readers::setting_string(e, FORFEIT_MESSAGE_SETTING)
                );
                e.call(
                    SHOW_MESSAGE,
                    &args![
                        message,
                        0u32,
                        0u32,
                        CANCEL_CONFIRM_CALLBACK,
                        0u32,
                        0x17u32,
                        0u32,
                        0u32,
                        yes,
                        no,
                        0u32
                    ],
                );
                typed_call!(
                    super::FAMILY,
                    0x0073_bab0,
                    caravan_menu_set_flag(e, this, CAF_DISABLE_ALLCONTROLS, 1)
                );
            }
        }
        _ => {}
    }
    super::interface_cpp::in_place::manager(e);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_7de0,
        crate::interface::operations::interface_manager_clear_menu_button(
            e,
            crate::word_as(0xau32)
        )
    );
    true
}

/// The property type the texture property is asked for.
fn get_property(e: &mut Engine, node: u32) -> u32 {
    typed_call!(
        cell_refs::FAMILY,
        0x00a5_9d30,
        cell_refs::scenegraph::get_property(e, node, 3)
    )
}

/// The word at +0x1c of a property (`00441110`), as the exe reads it.
fn word_at_1c(e: &mut Engine, property: u32) -> i32 {
    typed_call!(
        pathing::FAMILY,
        0x0044_1110,
        pathing::location::world_space(e, Ptr::new(property))
    ) as i32
}

/// The texture property (type 3) of `node` when its word +0x1c is 8 to 12, else 0 (the exe
/// asks `GetProperty` again for each test).
fn texture_property(e: &mut Engine, node: u32) -> u32 {
    let has_property = get_property(e, node) != 0 && {
        let property = get_property(e, node);
        word_at_1c(e, property) >= 8 && {
            let property = get_property(e, node);
            word_at_1c(e, property) <= 0xc
        }
    };
    if has_property {
        get_property(e, node)
    } else {
        0
    }
}

/// Loads the texture whose path is in `name` (`SwapPlatformLanguageTexturePath` into
/// `path`, `TES::CreateTextureImage` into the `NiPointer` slot `texture`) and, when one was
/// made, gives it to `property` (slot +0xf0 with 0, 0).
fn load_property_texture(e: &mut Engine, property: u32, name: u32, path: u32, texture: u32) {
    {
        let arg0 = name;
        let arg1 = path;
        let arg2 = 0x104u32;
        engine_core::typed_call!(crate::forms::FAMILY, 0x004b_7240, crate::forms::impact_records::swap_platform_language_texture_path(e, crate::word_as(arg0), crate::word_as(arg1), crate::word_as(arg2)); registers arg0, arg1, arg2)
    };
    let tes = e.global::<u32>(TES);
    typed_call!(
        cell_refs::FAMILY,
        0x0045_68c0,
        cell_refs::tes::tes_create_texture_image(
            e,
            Ptr::new(tes),
            Ptr::new(path),
            Ptr::new(texture),
            0,
            0
        )
    );
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, texture)) != 0 {
        let image = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, texture));
        e.vcall(property, 0xf0, &args![0u32, 0u32, image]);
    }
}

/// The text of the texture name at `field` of `card` (`0050d100`: +0x9c, or `00503650`:
/// +0xa8; then `00408da0`).
fn card_texture_text(e: &mut Engine, field: u32, card: u32) -> u32 {
    let texture_name = e.call(field, &args![card]).u32();
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(texture_name))
    )
}

/// The texture part shared by `0074df90`, `0074e220` and `SelectTrackCard`: when `node`
/// has a texture property ([`texture_property`]), loads the card's texture (`Textures\` +
/// its texture name at +0x9c) into it ([`load_property_texture`]); the texture goes through
/// a stack `NiPointer`. The card is read only when there is a property.
fn apply_card_texture(e: &mut Engine, node: u32, card: impl FnOnce(&mut Engine) -> u32) {
    let property = texture_property(e, node);
    e.with_stack(0x20c, |e, frame| {
        let name = frame.addr();
        let path = frame.addr() + 0x104;
        let texture = frame.addr() + 0x208;
        typed_call!(
            animation::FAMILY,
            0x0063_3c90,
            animation::queued::pointer_init(e, Ptr::new(texture), Ptr::new(0))
        );
        if property != 0 {
            let card = card(e);
            let text = card_texture_text(e, TEXTURE_NAME_ADDRESS, card);
            e.call(
                PRINT_BOUNDED,
                &args![name, 0x104u32, PATH_FORMAT, TEXTURES_PREFIX, text],
            );
            load_property_texture(e, property, name, path, texture);
        }
        typed_call!(
            dispatch::FAMILY,
            0x0045_cec0,
            dispatch::refs::release_held(e, Ptr::new(texture))
        );
    });
}

/// The body shared by `0074df90` and `0074e220`: finds the card object `Card_0%i:%i`
/// (number `4 - column` on the opponent's tracks 3 to 5, `column + 1` on the player's;
/// then the column) under the track row's object and puts the card's texture on it
/// ([`apply_card_texture`]).
fn swap_track_card_texture(
    e: &mut Engine,
    this: Ptr<CaravanMenu>,
    track: u32,
    row: u32,
    column: u32,
    card: impl FnOnce(&mut Engine) -> u32,
) {
    let object = track_geometry(e, this.addr(), track, row);
    let number = if signed(track) >= 3 {
        4u32.wrapping_sub(column)
    } else {
        column.wrapping_add(1)
    };
    let node = e.with_stack(0x104, |e, name| {
        e.call(
            PRINT_BOUNDED,
            &args![name, 0x104u32, TRACK_CARD_FORMAT, number, column],
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_ae30,
            crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                e,
                crate::word_as(object),
                crate::word_as(name)
            )
        )
        .addr()
    });
    apply_card_texture(e, node, card);
}

// Typed from 0074df90
pub fn fn_0074df90(e: &mut Engine, this: Ptr<CaravanMenu>) {
    let track = e.get(this, CaravanMenu::iSelectedTrack) as u32;
    let row = e.get(this, CaravanMenu::iSelectedRow) as u32;
    let column = e.get(this, CaravanMenu::iSelectedColumn) as u32;
    swap_track_card_texture(e, this, track, row, column, |e| {
        word_at(e, this.addr(), SELECTED_CARD)
    });
}

// Typed from 0074e220
pub fn fn_0074e220(e: &mut Engine, this: Ptr<CaravanMenu>, track: u32, row: u32, column: u32) {
    swap_track_card_texture(e, this, track, row, column, |e| {
        array_element(e, card_track(this.addr(), track, row), column)
    });
}

/// The address of a form's back texture name (`00503650`: `this + 0xa8`).
const BACK_TEXTURE_NAME_ADDRESS: u32 = 0x0050_3650;

/// Loads one face texture of the deck's card on a shader group: builds the path from the
/// card's texture name at `field`, makes the texture and gives it to the shader (slot
/// +0xf0 with 0, 0).
fn deck_face_texture(
    e: &mut Engine,
    menu: u32,
    slot: u32,
    group: u32,
    field: u32,
    index: u32,
    texture: u32,
) {
    e.with_stack(0x208, |e, frame| {
        let name = frame.addr();
        let path = frame.addr() + 0x104;
        let card = array_element(e, menu + DECK_ARRAY, index);
        let text = card_texture_text(e, field, card);
        e.call(
            PRINT_BOUNDED,
            &args![name, 0x104u32, PATH_FORMAT, TEXTURES_PREFIX, text],
        );
        { let arg0 = name; let arg1 = path; let arg2 = 0x104u32; engine_core::typed_call!(crate::forms::FAMILY, 0x004b_7240, crate::forms::impact_records::swap_platform_language_texture_path(e, crate::word_as(arg0), crate::word_as(arg1), crate::word_as(arg2)); registers arg0, arg1, arg2) };
        let tes = e.global::<u32>(TES);
        typed_call!(
            cell_refs::FAMILY,
            0x0045_68c0,
            cell_refs::tes::tes_create_texture_image(
                e,
                Ptr::new(tes),
                Ptr::new(path),
                Ptr::new(texture),
                0,
                0
            )
        );
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, texture)) != 0 {
            let image = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, texture));
            let shader = word_at(e, menu, group.wrapping_add(slot.wrapping_mul(4)));
            e.vcall(shader, 0xf0, &args![0u32, 0u32, image]);
        }
    });
}

// Typed from 0074af70
pub fn fn_0074af70(e: &mut Engine, this: Ptr<CaravanMenu>, slot: u32) {
    let menu = this.addr();
    for group in [0x91c, 0x97c, 0x9dc, 0xa3c] {
        if word_at(e, menu, group) == 0 {
            return;
        }
    }
    let trait_id = e.global::<u32>(UT_CURRENT_VALUE);
    let meter = tile(e, this, 0xf);
    let value = float_trait(e, meter, trait_id);
    let index = super::low_dword(typed_call!(
        crt::FAMILY,
        0x00ec_62c0,
        crt::math::ftol2_sse(e, value)
    ));
    let card = array_element(e, menu + DECK_ARRAY, index);
    let order = if typed_call!(super::FAMILY, 0x0073_cb80, fn_0073cb80(e, Ptr::new(card))) != 0 {
        [
            (0x8ec, TEXTURE_NAME_ADDRESS),
            (0x94c, BACK_TEXTURE_NAME_ADDRESS),
            (0x9ac, BACK_TEXTURE_NAME_ADDRESS),
            (0xa0c, TEXTURE_NAME_ADDRESS),
        ]
    } else {
        let card = array_element(e, menu + DECK_ARRAY, index);
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_d100,
            crate::forms::fields::teslight_member_address_at_9c(e, crate::word_as(card))
        ) == 0
        {
            return;
        }
        [
            (0x9ac, TEXTURE_NAME_ADDRESS),
            (0xa0c, BACK_TEXTURE_NAME_ADDRESS),
            (0x8ec, BACK_TEXTURE_NAME_ADDRESS),
            (0x94c, TEXTURE_NAME_ADDRESS),
        ]
    };
    e.with_stack(4, |e, texture| {
        typed_call!(
            animation::FAMILY,
            0x0063_3c90,
            animation::queued::pointer_init(e, texture, Ptr::new(0))
        );
        for (group, field) in order {
            deck_face_texture(e, menu, slot, group, field, index, texture.addr());
        }
        typed_call!(
            dispatch::FAMILY,
            0x0045_cec0,
            dispatch::refs::release_held(e, texture)
        );
    });
}

/// The sixth hand slot object and the deck back object names (player, opponent).
const PLAYER_SLOT_6_NAME: u32 = 0x0107_1928;
const NPC_SLOT_6_NAME: u32 = 0x0107_17a8;
const PLAYER_DECK_BACK_NAME: u32 = 0x0107_1914;
const NPC_DECK_BACK_NAME: u32 = 0x0107_1790;
/// The texture path format of the deck's back (`Textures\%s`).
const TEXTURES_FORMAT: u32 = 0x0106_57f8;

/// Culls `node` (`00450f90(node, 1)`) and updates it with a zeroed stack update-data block
/// (`0043d410`, then `00a59c60(node, block)`).
fn cull_and_update(e: &mut Engine, node: u32) {
    typed_call!(
        scene::FAMILY,
        0x0045_0f90,
        scene::trees::set_app_culled(e, Ptr::new(node), 1)
    );
    e.with_stack(0xc, |e, block| {
        typed_call!(
            game_update::FAMILY,
            0x0043_d410,
            game_update::frame::update_data_new(e, block.addr(), 0.0, 0, 0)
        );
        typed_call!(
            scene::FAMILY,
            0x00a5_9c60,
            scene::walk::update(e, Ptr::new(node), block.addr())
        );
    });
}

// Typed from 0074d190
pub fn fn_0074d190(e: &mut Engine, this: Ptr<CaravanMenu>, player: u8) {
    let menu = this.addr();
    let root = word_at(
        e,
        menu,
        if player != 0 {
            HAND_GEOMETRY
        } else {
            HAND_GEOMETRY + 4
        },
    );
    e.with_stack(0x20c, |e, frame| {
        let name = frame.addr();
        let path = frame.addr() + 0x104;
        let texture = frame.addr() + 0x208;
        let slot_name = if player != 0 {
            PLAYER_SLOT_6_NAME
        } else {
            NPC_SLOT_6_NAME
        };
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(name),
                0x104u32,
                crate::word_as(slot_name)
            )
        );
        let node = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_ae30,
            crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                e,
                crate::word_as(root),
                crate::word_as(name)
            )
        )
        .addr();
        let property = texture_property(e, node);
        typed_call!(
            animation::FAMILY,
            0x0063_3c90,
            animation::queued::pointer_init(e, Ptr::new(texture), Ptr::new(0))
        );
        if property != 0 {
            let hand = menu + if player != 0 { PLAYER_HAND } else { NPC_HAND };
            if array_size(e, hand) > 4 {
                let card = array_element(e, hand, 4);
                let field = if player != 0 {
                    TEXTURE_NAME_ADDRESS
                } else {
                    BACK_TEXTURE_NAME_ADDRESS
                };
                let text = card_texture_text(e, field, card);
                e.call(
                    PRINT_BOUNDED,
                    &args![name, 0x104u32, PATH_FORMAT, TEXTURES_PREFIX, text],
                );
                load_property_texture(e, property, name, path, texture);
            }
        }
        let back = if player != 0 {
            PLAYER_DECK_BACK_NAME
        } else {
            NPC_DECK_BACK_NAME
        };
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(name),
                0x104u32,
                crate::word_as(back)
            )
        );
        let node = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_ae30,
            crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                e,
                crate::word_as(root),
                crate::word_as(name)
            )
        )
        .addr();
        let property = texture_property(e, node);
        typed_call!(
            scene::FAMILY,
            0x0066_b0d0,
            scene::helpers::pointer_assign(e, Ptr::new(texture), Ptr::new(0))
        );
        let deck = menu + if player != 0 { PLAYER_DECK } else { NPC_DECK };
        if property != 0 && array_size(e, deck) != 0 {
            let next = word_at(
                e,
                menu,
                if player != 0 {
                    NEXT_PLAYER_CARD
                } else {
                    NEXT_NPC_CARD
                },
            );
            let card = array_element(e, deck, next);
            let text = card_texture_text(e, BACK_TEXTURE_NAME_ADDRESS, card);
            e.call(PRINT_BOUNDED, &args![name, 0x104u32, TEXTURES_FORMAT, text]);
            load_property_texture(e, property, name, path, texture);
        } else {
            cull_and_update(e, node);
        }
        typed_call!(
            dispatch::FAMILY,
            0x0045_cec0,
            dispatch::refs::release_held(e, Ptr::new(texture))
        );
    });
}

/// The constructor and destructor of the `BSSimpleArray<int,1024>` instance
/// (`intlistbills`, `intlistcoins`, `jokerLocations`).
const INT_ARRAY_CONSTRUCT: u32 = 0x0069_4de0;
const INT_ARRAY_DESTRUCT: u32 = 0x0069_4e10;
/// The compiler's `eh vector constructor iterator` (stdcall: array, element size, count,
/// constructor, destructor) and `eh vector destructor iterator` (stdcall: array, element
/// size, count, destructor).
const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;
/// The names of the three user traits (`_current_value`, `_Value`, `_x`).
const CURRENT_VALUE_NAME: u32 = 0x0107_02d8;
const VALUE_NAME: u32 = 0x0106_ed18;
const X_NAME: u32 = 0x0106_ec90;
/// The `intlistbills` and `intlistcoins` offsets, and the six `jokerLocations`.
const INT_LIST_BILLS: u32 = 0x164;
const JOKER_LOCATIONS: u32 = 0xa7c;
const INT_LIST_COINS: u32 = 0x174;

// Typed from 0073b7e0
pub fn caravan_menu_constructor(e: &mut Engine, this: Ptr<CaravanMenu>) -> Ptr<CaravanMenu> {
    let menu = this.addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c4a0,
        crate::dispatch::menu_lifetime::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(menu, CARAVAN_MENU_VTABLE);
    typed_call!(
        super::FAMILY,
        0x0075_3070,
        fn_00753070(e, Ptr::new(menu + LIST_OF_COINS))
    );
    typed_call!(
        super::FAMILY,
        0x0075_3070,
        fn_00753070(e, Ptr::new(menu + LIST_OF_BILLS))
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0069_4de0,
        crate::pathing::navmesh_loadsave::int_array_new(e, crate::word_as(menu + INT_LIST_BILLS))
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0069_4de0,
        crate::pathing::navmesh_loadsave::int_array_new(e, crate::word_as(menu + INT_LIST_COINS))
    );
    typed_call!(
        super::FAMILY,
        0x0075_30c0,
        fn_007530c0(e, Ptr::new(menu + DECK_ARRAY))
    );
    e.call(
        VECTOR_CONSTRUCT,
        &args![
            menu + JOKER_LOCATIONS,
            0x10u32,
            6u32,
            INT_ARRAY_CONSTRUCT,
            INT_ARRAY_DESTRUCT
        ],
    );
    for deck in [PLAYER_DECK, NPC_DECK, PLAYER_HAND, NPC_HAND] {
        typed_call!(
            super::FAMILY,
            0x0075_30c0,
            fn_007530c0(e, Ptr::new(menu + deck))
        );
    }
    e.call(
        VECTOR_CONSTRUCT,
        &args![
            menu + CARD_TRACKS,
            0x10u32,
            0x2au32,
            0x0075_30c0u32,
            0x0075_30f0u32
        ],
    );
    for (slot, name) in [
        (UT_CURRENT_VALUE, CURRENT_VALUE_NAME),
        (UT_VALUE, VALUE_NAME),
        (UT_X, X_NAME),
    ] {
        let id = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_0940,
                crate::dispatch::tile_graph::add_user_trait(
                    e,
                    crate::word_as(name),
                    crate::word_as(-1i32)
                )
            )
            .to_ne_bytes(),
        );
        e.set_global(slot, id);
    }
    e.set(this, CaravanMenu::eGameState, 0);
    e.set(this, CaravanMenu::uiPrevIdleTick, 0);
    e.set(this, CaravanMenu::iPlayerAnte, 0);
    e.set(this, CaravanMenu::iNPCAnte, 0);
    e.set(this, CaravanMenu::iTotalFunds, 0x64);
    e.set(this, CaravanMenu::iCardsInDeck, 0x19);
    e.set(this, CaravanMenu::iTotalCards, 0x64);
    e.set(this, CaravanMenu::iSelectedDeckCard, 0);
    e.set(this, CaravanMenu::iSelectedTrack, 0);
    e.set(this, CaravanMenu::iSelectedRow, 0);
    e.set(this, CaravanMenu::iSelectedColumn, 0);
    e.set(this, CaravanMenu::iNumSteps, 0);
    e.mem.set_u8(menu + BYTE_E84, 0);
    e.mem.set_u8(menu + BYTE_E85, 0);
    e.set(this, CaravanMenu::bTutorial, 0);
    e.mem.set_u8(menu + BYTE_E86, 1);
    typed_call!(
        super::FAMILY,
        0x0073_bb10,
        caravan_menu_clear_flags(e, this)
    );
    typed_call!(
        super::FAMILY,
        0x0073_bab0,
        caravan_menu_set_flag(e, this, CAF_DISABLE_ALLCONTROLS, 1)
    );
    for target in [LIST_OF_BILL_ANIMATIONS, LIST_OF_COIN_ANIMATIONS] {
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
        e.mem.set_u32(menu + target, list);
    }
    this
}

/// `double` 1.5 (`01016ff0`): the bill odds of the betting piles.
const BILL_ODDS: u32 = 0x0101_6ff0;
/// The placement names of the bills and coins in their grids.
const BILL_PLACEMENT_FORMAT: u32 = 0x0107_1998;
const COIN_PLACEMENT_FORMAT: u32 = 0x0107_1980;
const COIN_PLACEMENT_WIDE_FORMAT: u32 = 0x0107_196c;
/// `CaravanMenu::CaravanState::CA_ANTE_MONEYIN_ANIM` (Xbox PDB enum).
const CA_ANTE_MONEYIN_ANIM: i32 = 4;
/// The bill and coin grids and the counts of money made so far.
const BILLS_GRID: u32 = 0x114;
const COINS_GRID: u32 = 0x118;
const COIN_INDEX_TO_ANIM: u32 = 0x148;
const BILL_INDEX_TO_ANIM: u32 = 0x160;
/// `double` 2.5 (`01018c00`).
const LIGHT_RADIUS_SCALE: u32 = 0x0101_8c00;

/// One betting tier of [`caravan_menu_update_betting_ui`]: below which limit it applies,
/// whether its money goes to `pMe` (else `this`), the lowest bill kind (`None`: always kind
/// 2, chosen when the bill roll is above the coin roll instead of by the odds), the two coin
/// thresholds and whether the coin kind is then rolled again in `[0, 2)`.
struct BettingTier {
    below: i32,
    on_singleton: bool,
    lowest_bill: Option<u32>,
    coin_thresholds: (i32, i32),
    reroll_coin: bool,
}

const BETTING_TIERS: [BettingTier; 5] = [
    BettingTier {
        below: 0x78,
        on_singleton: true,
        lowest_bill: Some(0),
        coin_thresholds: (0x5a, 0x28),
        reroll_coin: true,
    },
    BettingTier {
        below: 0x190,
        on_singleton: true,
        lowest_bill: Some(0),
        coin_thresholds: (0x4b, 0x21),
        reroll_coin: false,
    },
    BettingTier {
        below: 0x3e8,
        on_singleton: false,
        lowest_bill: Some(1),
        coin_thresholds: (0x42, 0x21),
        reroll_coin: false,
    },
    BettingTier {
        below: 0x7d0,
        on_singleton: false,
        lowest_bill: Some(1),
        coin_thresholds: (0x14, 5),
        reroll_coin: false,
    },
    BettingTier {
        below: i32::MAX,
        on_singleton: false,
        lowest_bill: None,
        coin_thresholds: (0xa, 5),
        reroll_coin: false,
    },
];

/// Places money objects `first..` of the array at `list` on random free placements of the
/// grid at `grid` (the free placement numbers are the int array at `free`; one is taken out
/// per object): each object takes the placement's local rotation and its world bound centre
/// as translation and is updated. Stops when no placement is free.
fn place_money(
    e: &mut Engine,
    menu: u32,
    first: u32,
    list: u32,
    free: u32,
    grid: u32,
    name: impl Fn(u32) -> (u32, u32),
) {
    let mut index = first;
    while index < array_size(e, menu + list) {
        if array_size(e, menu + free) == 0 {
            break;
        }
        let count = array_size(e, menu + free);
        let pick = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0094_4460,
            crate::ai::operations::playercharacter_query_in_order(
                e,
                crate::word_as(0u32),
                crate::word_as(count)
            )
        ))
        .u32();
        let number = array_element(e, menu + free, pick);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_4320,
            crate::ai::methods::bs_simple_array_body_part_move_items(
                e,
                crate::word_as(menu + free),
                crate::word_as(pick),
                1u32
            )
        );
        let (format, shown) = name(number);
        let node = e.with_stack(0x104, |e, buffer| {
            e.call(PRINT_BOUNDED, &args![buffer, 0x104u32, format, shown]);
            let root = word_at(e, menu, grid);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x004a_ae30,
                crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                    e,
                    crate::word_as(root),
                    crate::word_as(buffer)
                )
            )
            .addr()
        });
        e.with_stack(0x3c, |e, frame| {
            let centre = frame.addr();
            let rotation = frame.addr() + 0xc;
            let update = frame.addr() + 0x30;
            let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, node));
            for word in 0..3 {
                let value = e.mem.u32(bound + 4 * word);
                e.mem.set_u32(centre + 4 * word, value);
            }
            let source = typed_call!(
                pathing::FAMILY,
                0x006a_9540,
                pathing::search::at_34(e, Ptr::new(node))
            );
            for word in 0..9 {
                let value = e.mem.u32(source + 4 * word);
                e.mem.set_u32(rotation + 4 * word, value);
            }
            let object = array_element(e, menu + list, index);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_fa80,
                crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                    e,
                    crate::word_as(object),
                    crate::word_as(rotation)
                )
            );
            let x = x87_quiet_bits(e.mem.u32(centre));
            let y = x87_quiet_bits(e.mem.u32(centre + 4));
            let z = x87_quiet_bits(e.mem.u32(centre + 8));
            let object = array_element(e, menu + list, index);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_c1f0,
                crate::forms::run_004baf10::fn_004bc1f0(
                    e,
                    crate::word_as(object),
                    crate::word_as(x),
                    crate::word_as(y),
                    crate::word_as(z)
                )
            );
            let data = typed_call!(
                game_update::FAMILY,
                0x0043_d410,
                game_update::frame::update_data_new(e, update, 0.0, 0, 0)
            );
            let object = array_element(e, menu + list, index);
            typed_call!(
                scene::FAMILY,
                0x00a5_9c60,
                scene::walk::update(e, Ptr::new(object), data)
            );
        });
        index = index.wrapping_add(1);
    }
}

// Typed from 0074a2c0
pub fn caravan_menu_update_betting_ui(
    e: &mut Engine,
    this: Ptr<CaravanMenu>,
    limit: i32,
    amount: i32,
) {
    let menu = this.addr();
    let mut amount = amount;
    let mut bills = 0i32;
    let mut coins = 0i32;
    let tier = BETTING_TIERS
        .iter()
        .position(|tier| limit < tier.below)
        .unwrap_or(BETTING_TIERS.len() - 1);
    let tier = &BETTING_TIERS[tier];
    while amount > 0 && bills < 9 && coins < 0x2a {
        let bill_roll = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0094_4460,
            crate::ai::operations::playercharacter_query_in_order(
                e,
                crate::word_as(0u32),
                crate::word_as(9i32.wrapping_sub(bills))
            )
        );
        let coin_roll = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0094_4460,
            crate::ai::operations::playercharacter_query_in_order(
                e,
                crate::word_as(0u32),
                crate::word_as(0x2ai32.wrapping_sub(coins))
            )
        );
        let takes_bill = match tier.lowest_bill {
            // FCOMPP; TEST AH,5; JP: a bill when the coin roll is below.
            Some(_) => {
                f64::from(coin_roll) < x87_mul(f64::from(bill_roll), e.global::<f64>(BILL_ODDS))
            }
            None => bill_roll > coin_roll,
        };
        if takes_bill {
            let kind = match tier.lowest_bill {
                Some(lowest) => engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0094_4460,
                    crate::ai::operations::playercharacter_query_in_order(
                        e,
                        crate::word_as(lowest),
                        crate::word_as(3u32)
                    )
                ),
                None => 2,
            };
            let target = if tier.on_singleton { me(e) } else { this };
            typed_call!(
                super::FAMILY,
                0x0074_f9b0,
                caravan_menu_load_new_bill(e, target, kind)
            );
            let value = if kind < 2 {
                if kind != 0 {
                    8
                } else {
                    2
                }
            } else {
                0x28
            };
            amount = amount.wrapping_sub(value);
            bills += 1;
        } else {
            let roll = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0094_4460,
                crate::ai::operations::playercharacter_query_in_order(
                    e,
                    crate::word_as(0u32),
                    crate::word_as(0x64u32)
                )
            );
            let (high, low) = tier.coin_thresholds;
            let mut kind = if roll >= high {
                2
            } else {
                i32::from(roll >= low)
            };
            if tier.reroll_coin {
                kind = engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0094_4460,
                    crate::ai::operations::playercharacter_query_in_order(
                        e,
                        crate::word_as(0u32),
                        crate::word_as(2u32)
                    )
                );
            }
            let target = if tier.on_singleton { me(e) } else { this };
            typed_call!(super::FAMILY, 0x0074_fc00, fn_0074fc00(e, target, kind));
            let value = if kind < 2 {
                if kind != 0 {
                    4
                } else {
                    1
                }
            } else {
                0x64
            };
            amount = amount.wrapping_sub(value);
            coins += 1;
        }
    }
    let first_bill = word_at(e, menu, BILL_INDEX_TO_ANIM);
    place_money(
        e,
        menu,
        first_bill,
        LIST_OF_BILLS,
        INT_LIST_BILLS,
        BILLS_GRID,
        |number| (BILL_PLACEMENT_FORMAT, number.wrapping_add(1)),
    );
    let first_coin = word_at(e, menu, COIN_INDEX_TO_ANIM);
    place_money(
        e,
        menu,
        first_coin,
        LIST_OF_COINS,
        INT_LIST_COINS,
        COINS_GRID,
        |number| {
            let shown = number.wrapping_add(1);
            if signed(shown) < 0xa {
                (COIN_PLACEMENT_FORMAT, shown)
            } else {
                (COIN_PLACEMENT_WIDE_FORMAT, shown)
            }
        },
    );
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_7b70,
        crate::forms::methods::object_get_3(e, crate::word_as(coins), crate::word_as(bills))
    ) > 0
    {
        e.set(this, CaravanMenu::eGameState, CA_ANTE_MONEYIN_ANIM);
    }
    e.with_stack(0xc, |e, block| {
        typed_call!(
            game_update::FAMILY,
            0x0043_d410,
            game_update::frame::update_data_new(e, block.addr(), 0.0, 0, 0)
        );
        let root = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, MONEY_ROOT));
        typed_call!(
            scene::FAMILY,
            0x00a5_9c60,
            scene::walk::update(e, Ptr::new(root), block.addr())
        );
    });
    let root = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, MONEY_ROOT));
    let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, root));
    let radius = typed_call!(
        scripts::FAMILY,
        0x0084_d030,
        scripts::run::float_at_c(e, Ptr::new(bound))
    );
    let radius = x87_store32(x87_mul(radius, e.global::<f64>(LIGHT_RADIUS_SCALE)));
    let root = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, MONEY_ROOT));
    let scene = typed_call!(
        multibound::FAMILY,
        0x0045_0b80,
        multibound::getters::shadow_scene_node(e, 1)
    );
    typed_call!(
        scene_node::FAMILY,
        0x00b5_ca70,
        scene_node::lists::add_all_lights_from_node(
            e,
            Ptr::new(scene),
            root,
            f32::from_bits(x87_quiet_bits(radius))
        )
    );
}

/// The opponent's hand card and shadow names (`Opponent-Deck_0%i:%i`,
/// `Opponent-Deck_0%i_Shadow:0`).
const NPC_HAND_CARD_FORMAT: u32 = 0x0107_1a40;
const NPC_HAND_SHADOW_FORMAT: u32 = 0x0107_1a08;
/// The byte that picks the opponent's card texture name (`011d9184`).
const CREATE_BYTE: u32 = 0x011d_9184;

// Typed from 0074d730
pub fn caravan_menu_update_game_hand_textures(
    e: &mut Engine,
    this: Ptr<CaravanMenu>,
    player: u8,
    _unused_2: u32,
) {
    let menu = this.addr();
    let hand = menu + if player != 0 { PLAYER_HAND } else { NPC_HAND };
    let count = array_size(e, hand) as i32;
    let root = word_at(
        e,
        menu,
        if player != 0 {
            HAND_GEOMETRY
        } else {
            HAND_GEOMETRY + 4
        },
    );
    e.with_stack(0x20c, |e, frame| {
        let name = frame.addr();
        let path = frame.addr() + 0x104;
        let texture = frame.addr() + 0x208;
        for index in 0..8i32 {
            let card_format = if player != 0 {
                HAND_CARD_FORMAT
            } else {
                NPC_HAND_CARD_FORMAT
            };
            e.call(
                PRINT_BOUNDED,
                &args![name, 0x104u32, card_format, index + 1, index],
            );
            let node = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x004a_ae30,
                crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                    e,
                    crate::word_as(root),
                    crate::word_as(name)
                )
            )
            .addr();
            if index < count {
                let property = texture_property(e, node);
                typed_call!(
                    animation::FAMILY,
                    0x0063_3c90,
                    animation::queued::pointer_init(e, Ptr::new(texture), Ptr::new(0))
                );
                if property != 0 {
                    let field = if player != 0 || e.mem.u8(CREATE_BYTE) != 0 {
                        TEXTURE_NAME_ADDRESS
                    } else {
                        BACK_TEXTURE_NAME_ADDRESS
                    };
                    let card = array_element(e, hand, index as u32);
                    let text = card_texture_text(e, field, card);
                    e.call(PRINT_BOUNDED, &args![name, 0x104u32, TEXTURES_FORMAT, text]);
                    load_property_texture(e, property, name, path, texture);
                }
                typed_call!(
                    dispatch::FAMILY,
                    0x0045_cec0,
                    dispatch::refs::release_held(e, Ptr::new(texture))
                );
                continue;
            }
            let culls = if typed_call!(
                super::FAMILY,
                0x0074_0f10,
                caravan_menu_has_flag(e, this, CAF_TRACK_SETUP)
            ) && index != 5
            {
                true
            } else {
                !typed_call!(
                    super::FAMILY,
                    0x0074_0f10,
                    caravan_menu_has_flag(e, this, CAF_TRACK_SETUP)
                ) && count < 5
            };
            if culls {
                cull_and_update(e, node);
                let shadow_format = if player != 0 {
                    HAND_SHADOW_FORMAT
                } else {
                    NPC_HAND_SHADOW_FORMAT
                };
                e.call(
                    PRINT_BOUNDED,
                    &args![name, 0x104u32, shadow_format, index + 1],
                );
                let shadow = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x004a_ae30,
                    crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                        e,
                        crate::word_as(root),
                        crate::word_as(name)
                    )
                )
                .addr();
                cull_and_update(e, shadow);
            }
        }
        if typed_call!(
            super::FAMILY,
            0x0074_0f10,
            caravan_menu_has_flag(e, this, CAF_TRACK_SETUP)
        ) {
            return;
        }
        let slot_name = if player != 0 {
            PLAYER_SLOT_6_NAME
        } else {
            NPC_SLOT_6_NAME
        };
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(name),
                0x104u32,
                crate::word_as(slot_name)
            )
        );
        let node = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_ae30,
            crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                e,
                crate::word_as(root),
                crate::word_as(name)
            )
        )
        .addr();
        let property = texture_property(e, node);
        typed_call!(
            animation::FAMILY,
            0x0063_3c90,
            animation::queued::pointer_init(e, Ptr::new(texture), Ptr::new(0))
        );
        let deck = menu + if player != 0 { PLAYER_DECK } else { NPC_DECK };
        if property != 0 && array_size(e, deck) != 0 {
            let next = word_at(
                e,
                menu,
                if player != 0 {
                    NEXT_PLAYER_CARD
                } else {
                    NEXT_NPC_CARD
                },
            );
            let card = array_element(e, deck, next);
            let text = card_texture_text(e, BACK_TEXTURE_NAME_ADDRESS, card);
            e.call(PRINT_BOUNDED, &args![name, 0x104u32, TEXTURES_FORMAT, text]);
            load_property_texture(e, property, name, path, texture);
        }
        typed_call!(
            dispatch::FAMILY,
            0x0045_cec0,
            dispatch::refs::release_held(e, Ptr::new(texture))
        );
    });
}

/// A float of a shader (`00526ae0`, `this` only; ST0), read and dropped.
const SHADER_VALUE: u32 = 0x0052_6ae0;

/// Formats `format` with `words` into a 0x19-byte stack buffer and finds that object under
/// the model at `root` (`004aae30`).
fn deck_object(e: &mut Engine, menu: u32, root: u32, format: u32, words: &[u32]) -> u32 {
    e.with_stack(0x20, |e, buffer| {
        let mut call = vec![buffer.addr(), 0x19, format];
        call.extend_from_slice(words);
        e.call(PRINT_BOUNDED, &call);
        let model = word_at(e, menu, root);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_ae30,
            crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                e,
                crate::word_as(model),
                crate::word_as(buffer)
            )
        )
        .addr()
    })
}

/// Moves a deck slot object to `x, y, z`; with `keep_xy` the object's own x and y (its local
/// translation, `0043c490`) are kept.
fn move_deck_object(e: &mut Engine, object: u32, keep_xy: bool, z_bits: u32) {
    let (x, y) = if keep_xy {
        let translate = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c490,
            crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(object))
        )
        .addr();
        (
            x87_quiet_bits(e.mem.u32(translate)),
            x87_quiet_bits(e.mem.u32(translate + 4)),
        )
    } else {
        (0, 0)
    };
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_c1f0,
        crate::forms::run_004baf10::fn_004bc1f0(
            e,
            crate::word_as(object),
            crate::word_as(x),
            crate::word_as(y),
            crate::word_as(z_bits)
        )
    );
}

/// The slot objects `SwapDeckBuildingTextures` moves, in the exe's order: (model, format,
/// with the slot index as second word, the shadow pair that keeps x and y on slots 11 and
/// 12).
fn deck_slot_objects(slot: u32, hiding: bool) -> Vec<(u32, u32, bool, bool)> {
    if slot < 9 {
        let shadows_first = !hiding;
        let mut objects = vec![
            (ACTIVE_DECK_GEOMETRY, DECK_FACE_FORMAT, true, false),
            (ACTIVE_DECK_GEOMETRY, DECK_BACK_FORMAT, false, false),
        ];
        let available = [
            (INACTIVE_DECK_GEOMETRY, AVAILABLE_FACE_FORMAT, true, false),
            (INACTIVE_DECK_GEOMETRY, AVAILABLE_BACK_FORMAT, false, false),
        ];
        if shadows_first {
            objects.push((ACTIVE_DECK_GEOMETRY, DECK_SHADOW_FORMAT, false, false));
            objects.extend(available);
        } else {
            objects.extend(available);
            objects.push((ACTIVE_DECK_GEOMETRY, DECK_SHADOW_FORMAT, false, false));
        }
        objects.push((
            INACTIVE_DECK_GEOMETRY,
            AVAILABLE_SHADOW_FORMAT,
            false,
            false,
        ));
        objects
    } else {
        let keep = slot == 0xc || slot == 0xb;
        vec![
            (ACTIVE_DECK_GEOMETRY, DECK_FACE_WIDE_FORMAT, true, false),
            (ACTIVE_DECK_GEOMETRY, DECK_BACK_WIDE_FORMAT, false, false),
            (
                INACTIVE_DECK_GEOMETRY,
                AVAILABLE_FACE_WIDE_FORMAT,
                true,
                false,
            ),
            (
                INACTIVE_DECK_GEOMETRY,
                AVAILABLE_BACK_WIDE_FORMAT,
                false,
                false,
            ),
            (ACTIVE_DECK_GEOMETRY, DECK_SHADOW_WIDE_FORMAT, false, keep),
            (
                INACTIVE_DECK_GEOMETRY,
                AVAILABLE_SHADOW_WIDE_FORMAT,
                false,
                keep,
            ),
        ]
    }
}

// Typed from 0074b700
pub fn caravan_menu_swap_deck_building_textures(
    e: &mut Engine,
    this: Ptr<CaravanMenu>,
    first: i32,
    flag: u8,
) {
    let menu = this.addr();
    for slot in 0..0x18u32 {
        let has_shaders = [0x8ecu32, 0x94c, 0x9ac, 0xa0c]
            .iter()
            .all(|&group| word_at(e, menu, group + 4 * slot) != 0);
        if !has_shaders {
            continue;
        }
        let card = first.wrapping_sub(0xb - slot as i32);
        let hidden = card < 0 || card as u32 >= e.get(this, CaravanMenu::iTotalCards);
        let z = if hidden {
            let height = if flag != 0 { 0 } else { -0x32i32 };
            x87_store32(f64::from(height))
        } else {
            0
        };
        for (root, format, with_index, keep_xy) in deck_slot_objects(slot, hidden) {
            let words = if with_index {
                vec![slot + 1, slot]
            } else {
                vec![slot + 1]
            };
            let object = deck_object(e, menu, root, format, &words);
            move_deck_object(e, object, keep_xy, z);
        }
        for model in [INACTIVE_DECK_GEOMETRY, ACTIVE_DECK_GEOMETRY] {
            let object = word_at(e, menu, model);
            update_object(e, object);
        }
        if hidden {
            continue;
        }
        let shader = word_at(e, menu, 0x8ec + 4 * slot);
        e.call(SHADER_VALUE, &args![shader]);
        let index = card as u32;
        let deck_card = array_element(e, menu + DECK_ARRAY, index);
        let order = if typed_call!(
            super::FAMILY,
            0x0073_cb80,
            fn_0073cb80(e, Ptr::new(deck_card))
        ) != 0
        {
            Some([
                (0x8ec, TEXTURE_NAME_ADDRESS),
                (0x94c, BACK_TEXTURE_NAME_ADDRESS),
                (0x9ac, BACK_TEXTURE_NAME_ADDRESS),
                (0xa0c, TEXTURE_NAME_ADDRESS),
            ])
        } else {
            let deck_card = array_element(e, menu + DECK_ARRAY, index);
            if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0050_d100,
                crate::forms::fields::teslight_member_address_at_9c(e, crate::word_as(deck_card))
            ) != 0
            {
                Some([
                    (0x9ac, TEXTURE_NAME_ADDRESS),
                    (0xa0c, BACK_TEXTURE_NAME_ADDRESS),
                    (0x8ec, BACK_TEXTURE_NAME_ADDRESS),
                    (0x94c, TEXTURE_NAME_ADDRESS),
                ])
            } else {
                None
            }
        };
        e.with_stack(4, |e, texture| {
            typed_call!(
                animation::FAMILY,
                0x0063_3c90,
                animation::queued::pointer_init(e, texture, Ptr::new(0))
            );
            match order {
                Some(order) => {
                    for (group, field) in order {
                        deck_face_texture(e, menu, slot, group, field, index, texture.addr());
                    }
                }
                None => e.with_stack(0x208, |e, frame| {
                    let name = frame.addr();
                    let path = frame.addr() + 0x104;
                    let deck_card = array_element(e, menu + DECK_ARRAY, index);
                    let text = card_texture_text(e, BACK_TEXTURE_NAME_ADDRESS, deck_card);
                    e.call(
                        PRINT_BOUNDED,
                        &args![name, 0x104u32, PATH_FORMAT, TEXTURES_PREFIX, text],
                    );
                    { let arg0 = name; let arg1 = path; let arg2 = 0x104u32; engine_core::typed_call!(crate::forms::FAMILY, 0x004b_7240, crate::forms::impact_records::swap_platform_language_texture_path(e, crate::word_as(arg0), crate::word_as(arg1), crate::word_as(arg2)); registers arg0, arg1, arg2) };
                    for group in [0x9acu32, 0x8ec] {
                        let tes = e.global::<u32>(TES);
                        typed_call!(
                            cell_refs::FAMILY,
                            0x0045_68c0,
                            cell_refs::tes::tes_create_texture_image(
                                e,
                                Ptr::new(tes),
                                Ptr::new(path),
                                Ptr::new(texture.addr()),
                                0,
                                0
                            )
                        );
                        if typed_call!(
                            leaf::FAMILY,
                            0x0055_9450,
                            leaf::word_at_0(e, texture.addr())
                        ) != 0
                        {
                            let image = typed_call!(
                                leaf::FAMILY,
                                0x0055_9450,
                                leaf::word_at_0(e, texture.addr())
                            );
                            let shader = word_at(e, menu, group + 4 * slot);
                            e.vcall(shader, 0xf0, &args![0u32, 0u32, image]);
                        }
                    }
                }),
            }
            typed_call!(
                dispatch::FAMILY,
                0x0045_cec0,
                dispatch::refs::release_held(e, texture)
            );
        });
    }
}

/// The active and inactive deck models (their geometry words) and the deck slot object
/// names (`Deck_0%i:%i`, `Deck_0%i_Back:0`, `Available_0%i:%i`, `Available_0%i_Back:0`, the
/// wide forms from slot 9 on, and their shadows).
const ACTIVE_DECK_GEOMETRY: u32 = 0x18c;
const INACTIVE_DECK_GEOMETRY: u32 = 0x188;
const DECK_FACE_FORMAT: u32 = 0x0107_13e4;
const DECK_BACK_FORMAT: u32 = 0x0107_13d4;
const AVAILABLE_FACE_FORMAT: u32 = 0x0107_13c0;
const AVAILABLE_BACK_FORMAT: u32 = 0x0107_13a8;
const DECK_FACE_WIDE_FORMAT: u32 = 0x0107_139c;
const DECK_BACK_WIDE_FORMAT: u32 = 0x0107_138c;
const AVAILABLE_FACE_WIDE_FORMAT: u32 = 0x0107_137c;
const AVAILABLE_BACK_WIDE_FORMAT: u32 = 0x0107_1368;
const DECK_SHADOW_FORMAT: u32 = 0x0107_19f4;
const AVAILABLE_SHADOW_FORMAT: u32 = 0x0107_19dc;
const DECK_SHADOW_WIDE_FORMAT: u32 = 0x0107_19c8;
const AVAILABLE_SHADOW_WIDE_FORMAT: u32 = 0x0107_19b0;

const RENDER_FLOAT: u32 = 0x0103_0ff4;

/// The selection slot name in a track grid (`Select%i_0%i:0`) and the sounds of a valid and an
/// invalid track selection; the height the unused cursor is moved to (`float` -50.0 at
/// `0104f7c4`), the quarter turn added to the cursor's rotation (`float` at `0101ff38`), the
/// rotation matrix call (`004a0c90`), the matrix multiply (`0043f8d0`), the translation vector
/// set (`00440460`) and the cursor children textured with the selected card (`Add:3`,
/// `Remove:3`).
const SELECT_SLOT_FORMAT: u32 = 0x0107_1aac;
const TOGGLE_TRACK_SOUND: u32 = 0x0107_1728;
const INVALID_STACK_SOUND: u32 = 0x0107_1a84;
const CURSOR_AWAY_HEIGHT: u32 = 0x0104_f7c4;
const QUARTER_TURN: u32 = 0x0101_ff38;
const MATRIX_Z_ROTATION: u32 = 0x004a_0c90;
const CURSOR_ADD_NAME: u32 = 0x0107_1aa4;
const CURSOR_REMOVE_NAME: u32 = 0x0107_1a78;

/// The ante menu's calls: the challenger's full name (`0055d520`) and its length
/// (`0044a670`), the child by name (`00a08b20`), the model load of a file (`00447080`), and the
/// ante info rectangle and the challenger's bet value tile name.
const FULL_NAME: u32 = 0x0055_d520;
const TILE_CHILD_NAMED: u32 = 0x00a0_8b20;
const ANTE_INFO_RECT: u32 = 0x0107_1338;
const NPC_BET_VALUE_NAME: u32 = 0x0107_1348;
/// The ante menu's six captions (tile, setting).
const ANTE_CAPTIONS: [(u32, u32); 6] = [
    (40, 0x011d_2a60),
    (41, 0x011d_4954),
    (37, 0x011d_4168),
    (36, 0x011d_2034),
    (7, 0x011d_44ec),
    (38, 0x011d_33fc),
];

/// `Create`'s calls: the message shown with too few cards (`004c69f0` for the setting's text,
/// `007052f0` to show it) with the icon `01049638` and the time `010162c0`; the pop-up sound;
/// the tile reader and file (`00586150`, `00a01b00`) with the menu file `0107170c`, the menu
/// from the root (`00a03c90`), the list of the deck parameter (`0059bb30`), the menu tile set
/// (`00a1dc70`), the missing-tile message (`005b5e40`, its text `010716b8`), the maximum depth
/// (`00a01530`), the meter's start `01018f7c` (a float), the trait by name (`00a01860`, its
/// name `01070250`), the menu's preparation for visibility (`00a1dc20`), the tutorial marks
/// (`00718840`, `007185e0`), the help form (`00483a00`, editor id `01018dec`) and its cast
/// (`00ec43fb`, the types `01183028` and `01186130`), and the tutorial menu (`007e8890`).
const FEW_CARDS_SETTING: u32 = 0x011d_47f8;
const SHOW_CORNER_MESSAGE: u32 = 0x0070_52f0;
const MESSAGE_ICON: u32 = 0x0104_9638;
const MESSAGE_TIME: u32 = 0x0101_62c0;
const POP_UP_SOUND: u32 = 0x0102_5cc4;
const MENU_FILE: u32 = 0x0107_170c;
const PRINT_MESSAGE: u32 = 0x005b_5e40;
const MISSING_TILE_MESSAGE: u32 = 0x0107_16b8;
const STACKING_TYPE_ONE: u32 = 0x0107_04f0;
const STACKING_TYPE_TWO: u32 = 0x0107_04e8;
const METER_START: u32 = 0x0101_8f7c;
const SET_IN_CODE_TRAIT_NAME: u32 = 0x0107_0250;
const FORM_BY_EDITOR_ID: u32 = 0x0048_3a00;
const HELP_EDITOR_ID: u32 = 0x0101_8dec;
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const CAST_SOURCE_TYPE: u32 = 0x0118_3028;
const CAST_TARGET_TYPE: u32 = 0x0118_6130;
const TUTORIAL_MENU_CREATE: u32 = 0x007e_8890;
/// `e7c` `iTutorialIndex` (Xbox PDB).
const TUTORIAL_INDEX: u32 = 0xe7c;

const CAMERA_OBJECT_NAME: u32 = 0x0107_1308;
const BET_TO_DECK: u32 = 0x0107_132c;
const DECK_TO_PLAY: u32 = 0x0107_131c;
const PLAY_TO_BET: u32 = 0x0107_1310;

/// `0047a520(manager, name)` with the name as a stack `NiFixedString` (made with `00438170`,
/// released with `004381b0`).
fn sequence_by_name(e: &mut Engine, manager: u32, name: u32) -> u32 {
    e.with_stack(4, |e, fixed| {
        let slot = engine_core::typed_call!(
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
                crate::word_as(slot)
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

// Typed from 0073cbf0
pub fn caravan_menu_prepare_shared_3d_elements(e: &mut Engine, this: Ptr<CaravanMenu>) {
    let menu = this.addr();
    let loader = e.global::<u32>(MODEL_LOADER);
    let table = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_7080,
        crate::cell_refs::model_requests::model_loader_load_file(
            e,
            crate::word_as(loader),
            crate::word_as(TABLE_MODEL_PATH),
            crate::word_as(0u32),
            crate::word_as(1u32),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    ; words loader, TABLE_MODEL_PATH, 0u32, 1u32, 0u32, 0u32, 0u32))
    .u32();
    e.mem.set_u32(menu + TABLE_GEOMETRY, table);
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
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(MONEY_ROOT), Ptr::new(node))
    );
    let root = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, MONEY_ROOT));
    let table = word_at(e, menu, TABLE_GEOMETRY);
    e.vcall(root, 0xdc, &args![table, 1u32]);
    e.with_stack(0xc, |e, block| {
        let data = typed_call!(
            game_update::FAMILY,
            0x0043_d410,
            game_update::frame::update_data_new(e, block.addr(), 0.0, 0, 0)
        );
        let root = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, MONEY_ROOT));
        typed_call!(
            scene::FAMILY,
            0x00a5_9c60,
            scene::walk::update(e, Ptr::new(root), data)
        );
    });
    let table = word_at(e, menu, TABLE_GEOMETRY);
    let manager = typed_call!(
        scene::FAMILY,
        0x00a5_c570,
        scene::passes::get_controller(e, Ptr::new(table), Ptr::new(CONTROLLER_MANAGER_RTTI))
    )
    .addr();
    if manager != 0 {
        e.mem.set_u32(menu + CAMERA_ANIM_MANAGER, manager);
        for (index, name) in [BET_TO_DECK, DECK_TO_PLAY, PLAY_TO_BET]
            .into_iter()
            .enumerate()
        {
            let manager = word_at(e, menu, CAMERA_ANIM_MANAGER);
            let sequence = sequence_by_name(e, manager, name);
            e.mem
                .set_u32(menu + CAMERA_ANIMATIONS + 4 * super::word(index), sequence);
        }
        let manager = word_at(e, menu, CAMERA_ANIM_MANAGER);
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0048_fef0,
            crate::animation::anim_object::deactivate_all(
                e,
                crate::word_as(manager),
                crate::word_as(0u32)
            )
        );
        let table = word_at(e, menu, TABLE_GEOMETRY);
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_d2d0, crate::nimain::time_controller::start_animations(e, crate::word_as(table)); registers table);
    }
    let table = word_at(e, menu, TABLE_GEOMETRY);
    let camera = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_ae30,
        crate::dispatch::forward::bipedanim_forward_find_object_by_name(
            e,
            crate::word_as(table),
            crate::word_as(CAMERA_OBJECT_NAME)
        )
    )
    .addr();
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(CAMERA_POINTER), Ptr::new(camera))
    );
    if typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, CAMERA_POINTER)
    ) == 0
    {
        let camera = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::interface::FAMILY, 0x007c_2180, crate::interface::character_menus::create_slot_camera(e, crate::word_as(menu)); words menu)).u32();
        typed_call!(
            scene::FAMILY,
            0x0066_b0d0,
            scene::helpers::pointer_assign(e, Ptr::new(CAMERA_POINTER), Ptr::new(camera))
        );
    }
    let scene = typed_call!(
        multibound::FAMILY,
        0x0045_0b80,
        multibound::getters::shadow_scene_node(e, 1)
    );
    let root = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, MONEY_ROOT));
    e.vcall(scene, 0xdc, &args![root, 1u32]);
    let root = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, MONEY_ROOT));
    let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, root));
    let radius = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(bound))
    );
    let radius = x87_store32(x87_mul(radius, e.global::<f64>(LIGHT_RADIUS_SCALE)));
    let root = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, MONEY_ROOT));
    let scene = typed_call!(
        multibound::FAMILY,
        0x0045_0b80,
        multibound::getters::shadow_scene_node(e, 1)
    );
    engine_core::typed_call!(
        crate::scene_node::FAMILY,
        0x00b5_ca70,
        crate::scene_node::lists::add_all_lights_from_node(
            e,
            crate::word_as(scene),
            crate::word_as(root),
            crate::word_as(x87_quiet_bits(radius))
        )
    );
}

// Typed from 00741060
pub fn caravan_menu_create(
    e: &mut Engine,
    challenger: u32,
    deck_param: u32,
    difficulty: u32,
    bet_percentage: u32,
    _overwritten_5: u32,
) -> u32 {
    let old = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(CARAVAN_MENU_CLASS))
    );
    let interface = super::interface_cpp::in_place::manager(e);
    e.set_global(CARAVAN_INTERFACE, interface);
    let first = typed_call!(
        super::FAMILY,
        0x0073_cba0,
        fn_0073cba0(e, Ptr::new(e.global::<u32>(PLAYER)))
    );
    let in_first = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(first))
    ))
    .u32();
    let second = typed_call!(
        super::FAMILY,
        0x0073_cbc0,
        fn_0073cbc0(e, Ptr::new(e.global::<u32>(PLAYER)))
    );
    let in_second = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(second))
    ))
    .u32();
    if (in_first.wrapping_add(in_second) as i32) < 0x1e {
        e.with_stack(0x104, |e, buffer| {
            let text = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x004c_69f0,
                crate::dispatch::forward::inventorychanges_forward_string_object_to_chars(
                    e,
                    crate::word_as(FEW_CARDS_SETTING)
                )
            );
            e.call(PRINT_BOUNDED, &args![buffer, 0x104u32, text]);
            let time = x87_quiet_bits(e.global::<u32>(MESSAGE_TIME));
            e.call(
                SHOW_CORNER_MESSAGE,
                &args![buffer, 0u32, MESSAGE_ICON, 0u32, time, 0u32],
            );
        });
        play_sound(e, POP_UP_SOUND);
        return 0;
    }
    let flag = 0u8;
    if old != 0 {
        e.vcall(old, 0, &args![1u32]);
    }
    let interface = e.global::<u32>(CARAVAN_INTERFACE);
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
    let menu = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3c90,
        crate::dispatch::tile_graph::get_menu(e, crate::word_as(root))
    )
    .addr();
    e.set_global(CARAVAN_MENU, menu);
    if me(e).addr() != 0 {
        let class = e.vcall(me(e).addr(), 0x34, &args![]).u32();
        if class == typed_call!(super::FAMILY, 0x0073_cbe0, fn_0073cbe0(e)) {
            let menu = me(e).addr();
            e.mem.set_u32(menu + CHALLENGER, challenger);
            let list = crate::forms::unplaced_a_005::read_word_24(e, deck_param);
            e.mem.set_u32(me(e).addr() + DECK_PARAM, list);
            e.mem.set_u32(me(e).addr() + DIFF_LEVEL, difficulty);
            e.mem.set_u32(
                me(e).addr() + BET_PERCENTAGE,
                x87_quiet_bits(bet_percentage),
            );
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_dc70,
                crate::dispatch::menu_archive::set_tile(
                    e,
                    crate::word_as(me(e)),
                    crate::word_as(root),
                    crate::word_as(0u32)
                );
                words me(e), root, 0u32
            );
            if !typed_call!(
                super::FAMILY,
                0x0074_14c0,
                caravan_menu_has_all_tiles(e, me(e))
            ) {
                e.call(PRINT_MESSAGE, &args![MISSING_TILE_MESSAGE]);
                typed_call!(super::FAMILY, 0x0073_ca50, caravan_menu_close(e));
                return 0;
            }
            let kind = float_trait(e, root, 0xfa7);
            let matches = kind == e.global::<f64>(STACKING_TYPE_ONE) || {
                let again = float_trait(e, root, 0xfa7);
                again == e.global::<f64>(STACKING_TYPE_TWO)
            };
            if matches {
                let depth = f64::from(engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1530,
                    crate::dispatch::tile_graph::get_maximum_depth(e)
                ));
                set_float_bits(e, root, 0xfad, x87_store32(depth));
            }
            typed_call!(
                super::FAMILY,
                0x0073_ced0,
                caravan_menu_prepare_caravan_data(e, me(e))
            );
            let total = e.get(me(e), CaravanMenu::iTotalCards);
            let total = x87_store32(f64::from(total));
            let meter = tile(e, me(e), 0xf);
            typed_call!(
                dispatch::FAMILY,
                0x00a0_12d0,
                dispatch::tile::set_float(e, Ptr::new(meter), 0x1004, f32::from_bits(total), 0)
            );
            let start = x87_quiet_bits(e.global::<u32>(METER_START));
            let trait_id = e.global::<u32>(UT_CURRENT_VALUE);
            let meter = tile(e, me(e), 0xf);
            typed_call!(
                dispatch::FAMILY,
                0x00a0_12d0,
                dispatch::tile::set_float(
                    e,
                    Ptr::new(meter),
                    trait_id as i32,
                    f32::from_bits(start),
                    0
                )
            );
            let set_in_code = u32::from_ne_bytes(
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1860,
                    crate::dispatch::text_traits::lookup(e, crate::word_as(SET_IN_CODE_TRAIT_NAME))
                )
                .to_ne_bytes(),
            );
            let meter = tile(e, me(e), 0xf);
            typed_call!(
                dispatch::FAMILY,
                0x00a0_1290,
                dispatch::tile::poke(e, Ptr::new(meter), set_in_code as i32, 1.0)
            );
            e.mem.set_u8(CREATE_BYTE, flag);
            typed_call!(
                super::FAMILY,
                0x0073_cbf0,
                caravan_menu_prepare_shared_3d_elements(e, me(e))
            );
            typed_call!(
                super::FAMILY,
                0x0073_d020,
                caravan_menu_prepare_ante_menu(e, me(e))
            );
            typed_call!(
                super::FAMILY,
                0x0073_bab0,
                caravan_menu_set_flag(e, me(e), CAF_DISABLE_ALLCONTROLS, 0)
            );
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_dc20,
                crate::dispatch::menu_archive::prepare_visibility(
                    e,
                    crate::word_as(me(e)),
                    crate::word_as(0u32)
                );
                words me(e), 0u32
            );
            let interface = super::interface_cpp::in_place::manager(e);
            let tutorials = interface.wrapping_add(0x4d4);
            if !engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_8840,
                crate::interface::menu_navigation::interfacemanager_get_tutorial_message_count(
                    e,
                    crate::word_as(tutorials),
                    crate::word_as(0x1eu32)
                )
            ) {
                let form = e.call(FORM_BY_EDITOR_ID, &args![HELP_EDITOR_ID]).u32();
                let message = e
                    .call(
                        DYNAMIC_CAST,
                        &args![form, 0u32, CAST_SOURCE_TYPE, CAST_TARGET_TYPE, 0u32],
                    )
                    .u32();
                if message != 0 {
                    let shown = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x007e_8890,
                        crate::interface::tutorialmenu::tutorial_menu_create(
                            e,
                            crate::word_as(message),
                            crate::word_as(0u32)
                        )
                    ))
                    .u8();
                    e.set(me(e), CaravanMenu::bTutorial, shown);
                    let interface = super::interface_cpp::in_place::manager(e);
                    engine_core::typed_call!(crate::interface::FAMILY, 0x0071_85e0, crate::interface::menu_navigation::interfacemanager_clear_tutorial_message_count(e, crate::word_as(interface.wrapping_add(0x4d4)), crate::word_as(0x1eu32)));
                    e.mem.set_u32(me(e).addr() + TUTORIAL_INDEX, 0x1e);
                }
            }
            return root;
        }
    }
    if me(e).addr() != 0 && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, me(e))) != 0 {
        let menu = me(e).addr();
        e.vcall(menu, 0, &args![1u32]);
    }
    0
}

// Typed from 0073d850
/// `CaravanMenu::PrepareDeckMenu` (Xbox PDB): loads the active and inactive deck models and
/// attaches them to the money root, releases the bill and coin integer lists, updates the root,
/// sets `iAnte` to the smaller of the two antes, keeps each model's controller manager with its
/// six sequences (deactivating them and starting the animations), clears the 96 face shaders,
/// fills each of the 24 slots' four shaders with the texture property of the named face/back
/// objects (wide names from slot 9 on), swaps the deck building textures, makes the deck menu and
/// its idle state current, shows the card counts (total and deck) on tiles 9 and 8, the deck
/// title (tile 10), shrinks the widths of tiles 10 and 11 by the info rectangle's growth, sets
/// their captions (the PC button's text on 10 when keys aren't blocked), shows only the deck
/// tile set, sets the seven deck captions and dims tile 39, then updates the caravan flags.
pub fn caravan_menu_prepare_deck_menu(e: &mut Engine, this: Ptr<CaravanMenu>) {
    let menu = this.addr();
    for (path, target) in [
        (ACTIVE_DECK_MODEL, ACTIVE_DECK_GEOMETRY),
        (INACTIVE_DECK_MODEL, INACTIVE_DECK_GEOMETRY),
    ] {
        let loader = e.global::<u32>(MODEL_LOADER);
        let model = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_7080,
            crate::cell_refs::model_requests::model_loader_load_file(
                e,
                crate::word_as(loader),
                crate::word_as(path),
                crate::word_as(0u32),
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        ; words loader, path, 0u32, 1u32, 0u32, 0u32, 0u32))
        .u32();
        e.mem.set_u32(menu + target, model);
    }
    for model in [INACTIVE_DECK_GEOMETRY, ACTIVE_DECK_GEOMETRY] {
        let root = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, MONEY_ROOT));
        let child = word_at(e, menu, model);
        e.vcall(root, 0xdc, &args![child, 1u32]);
    }
    typed_call!(
        dispatch::FAMILY,
        0x0084_54f0,
        dispatch::refs::array_clear(e, Ptr::new(menu + INT_LIST_BILLS), 1)
    );
    typed_call!(
        dispatch::FAMILY,
        0x0084_54f0,
        dispatch::refs::array_clear(e, Ptr::new(menu + INT_LIST_COINS), 1)
    );
    e.with_stack(0xc, |e, block| {
        let data = typed_call!(
            game_update::FAMILY,
            0x0043_d410,
            game_update::frame::update_data_new(e, block.addr(), 0.0, 0, 0)
        );
        let root = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, MONEY_ROOT));
        typed_call!(
            scene::FAMILY,
            0x00a5_9c60,
            scene::walk::update(e, Ptr::new(root), data)
        );
    });
    let player_ante = e.get(this, CaravanMenu::iPlayerAnte);
    let npc_ante = e.get(this, CaravanMenu::iNPCAnte);
    let ante = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_8f20,
        crate::forms::methods::object_get_2(
            e,
            crate::word_as(player_ante),
            crate::word_as(npc_ante)
        )
    ))
    .u32();
    e.mem.set_u32(menu + ANTE, ante);
    for (model, manager_offset, first_sequence, names) in [
        (
            ACTIVE_DECK_GEOMETRY,
            ACTIVE_DECK_ANIM_MANAGER,
            ACTIVE_DECK_ANIMATIONS,
            ACTIVE_DECK_SEQUENCES,
        ),
        (
            INACTIVE_DECK_GEOMETRY,
            INACTIVE_DECK_ANIM_MANAGER,
            INACTIVE_DECK_ANIMATIONS,
            INACTIVE_DECK_SEQUENCES,
        ),
    ] {
        let object = word_at(e, menu, model);
        let manager = typed_call!(
            scene::FAMILY,
            0x00a5_c570,
            scene::passes::get_controller(e, Ptr::new(object), Ptr::new(CONTROLLER_MANAGER_RTTI))
        )
        .addr();
        if manager == 0 {
            continue;
        }
        e.mem.set_u32(menu + manager_offset, manager);
        for (index, name) in names.into_iter().enumerate() {
            let manager = word_at(e, menu, manager_offset);
            let sequence = sequence_by_name(e, manager, name);
            e.mem
                .set_u32(menu + first_sequence + 4 * super::word(index), sequence);
        }
        let manager = word_at(e, menu, manager_offset);
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0048_fef0,
            crate::animation::anim_object::deactivate_all(
                e,
                crate::word_as(manager),
                crate::word_as(0u32)
            )
        );
        let object = word_at(e, menu, model);
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_d2d0, crate::nimain::time_controller::start_animations(e, crate::word_as(object)); registers object);
    }
    for index in 0..0x60 {
        e.mem.set_u32(menu + DECK_FACE_SHADERS + 4 * index, 0);
    }
    for slot in 0..0x18u32 {
        let number = slot + 1;
        let lookups = if slot < 9 {
            [
                (ACTIVE_DECK_GEOMETRY, DECK_FACE_FORMAT, vec![number, slot]),
                (ACTIVE_DECK_GEOMETRY, DECK_BACK_FORMAT, vec![number]),
                (
                    INACTIVE_DECK_GEOMETRY,
                    AVAILABLE_FACE_FORMAT,
                    vec![number, slot],
                ),
                (INACTIVE_DECK_GEOMETRY, AVAILABLE_BACK_FORMAT, vec![number]),
            ]
        } else {
            [
                (
                    ACTIVE_DECK_GEOMETRY,
                    DECK_FACE_WIDE_FORMAT,
                    vec![number, slot],
                ),
                (ACTIVE_DECK_GEOMETRY, DECK_BACK_WIDE_FORMAT, vec![number]),
                (
                    INACTIVE_DECK_GEOMETRY,
                    AVAILABLE_FACE_WIDE_FORMAT,
                    vec![number, slot],
                ),
                (
                    INACTIVE_DECK_GEOMETRY,
                    AVAILABLE_BACK_WIDE_FORMAT,
                    vec![number],
                ),
            ]
        };
        // The exe formats the four names into four 0x19-byte buffers first, then looks each one
        // up.
        e.with_stack(0x64, |e, buffers| {
            for (index, (_, format, words)) in lookups.iter().enumerate() {
                let buffer = buffers.addr() + 0x19 * super::word(index);
                let mut call = vec![buffer, 0x19, *format];
                call.extend_from_slice(words);
                e.call(PRINT_BOUNDED, &call);
            }
            for (index, ((root, _, _), group)) in lookups
                .iter()
                .zip([0x8ecu32, 0x94c, 0x9ac, 0xa0c])
                .enumerate()
            {
                let buffer = buffers.addr() + 0x19 * super::word(index);
                let model = word_at(e, menu, *root);
                let node = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x004a_ae30,
                    crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                        e,
                        crate::word_as(model),
                        crate::word_as(buffer)
                    )
                )
                .addr();
                let shader = texture_property(e, node);
                e.mem.set_u32(menu + group + 4 * slot, shader);
            }
        });
    }
    typed_call!(
        super::FAMILY,
        0x0074_b700,
        caravan_menu_swap_deck_building_textures(e, this, 0xc, 0)
    );
    e.set(this, CaravanMenu::eActiveMenu, 1);
    e.set(this, CaravanMenu::eGameState, 1);
    poke_value(e, this, 9);
    let total = e.get(this, CaravanMenu::iTotalCards);
    let value_trait = e.global::<u32>(UT_VALUE);
    let total_tile = tile(e, this, 9);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_5c60,
        crate::interface::interface_manager::fn_00715c60(
            e,
            crate::word_as(total_tile),
            crate::word_as(value_trait),
            crate::word_as(total)
        )
    );
    poke_value(e, this, 8);
    let player = e.global::<u32>(PLAYER);
    let second = typed_call!(super::FAMILY, 0x0073_cbc0, fn_0073cbc0(e, Ptr::new(player)));
    let in_deck = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(second))
    ))
    .u32();
    let value_trait = e.global::<u32>(UT_VALUE);
    let deck_tile = tile(e, this, 8);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_5c60,
        crate::interface::interface_manager::fn_00715c60(
            e,
            crate::word_as(deck_tile),
            crate::word_as(value_trait),
            crate::word_as(in_deck)
        )
    );
    e.with_stack(0x104, |e, buffer| {
        let title = typed_call!(
            game_update::FAMILY,
            0x0040_3df0,
            game_update::readers::setting_string(e, DECK_TITLE_SETTING)
        );
        let subtitle = typed_call!(
            game_update::FAMILY,
            0x0040_3df0,
            game_update::readers::setting_string(e, DECK_SUBTITLE_SETTING)
        );
        e.call(
            PRINT_BOUNDED,
            &args![buffer, 0x104u32, TWO_STRINGS_FORMAT, subtitle, title],
        );
        let title_tile = tile(e, this, 10);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(title_tile),
                crate::word_as(0xfc4u32),
                crate::word_as(buffer),
                1u8
            )
        );
    });
    for (index, adds_button_text) in [(10u32, true), (11, false)] {
        let target = tile(e, this, index);
        let width = float_trait(e, target, 0xfa1);
        let width = x87_store32(x87_sub(width, e.global::<f64>(INFO_RECT_GROWTH)));
        let target = tile(e, this, index);
        set_float_bits(e, target, 0xfa1, x87_quiet_bits(width));
        let target = tile(e, this, index);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_7530,
            crate::dispatch::tile_graph::add_needs_update(e, crate::word_as(target), 1)
        );
        if adds_button_text
            && !typed_call!(
                game_update::FAMILY,
                0x004b_71d0,
                game_update::readers::platform_swap(e)
            )
        {
            let text_trait = u32::from_ne_bytes(
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1860,
                    crate::dispatch::text_traits::lookup(e, crate::word_as(PC_BUTTON_TEXT_NAME))
                )
                .to_ne_bytes(),
            );
            let target = tile(e, this, index);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1350,
                crate::dispatch::tile::set_string(
                    e,
                    crate::word_as(target),
                    crate::word_as(text_trait),
                    crate::word_as(PC_BUTTON_TEXT),
                    1u8
                )
            );
        }
    }
    for (index, visible) in [(0u32, 0u32), (1, 1), (2, 0), (3, 0)] {
        let target = tile(e, this, index);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(target),
                crate::word_as(0xfa3u32),
                crate::word_as(visible)
            )
        );
    }
    for (index, setting) in DECK_CAPTIONS {
        set_caption(e, this, index, setting);
    }
    let navigate = tile(e, this, 39);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(navigate),
            crate::word_as(0xfa3u32),
            crate::word_as(0u32)
        )
    );
    let navigate = tile(e, this, 39);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_7530,
        crate::dispatch::tile_graph::add_needs_update(e, crate::word_as(navigate), 4)
    );
    typed_call!(
        super::FAMILY,
        0x0074_9740,
        caravan_menu_update_caravan_flags(e, this)
    );
}

/// Sets the `_Value` trait of tile `index` from an integer.
fn set_value(e: &mut Engine, this: Ptr<CaravanMenu>, index: u32, value: u32) {
    let value_trait = e.global::<u32>(UT_VALUE);
    let target = tile(e, this, index);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(target),
            crate::word_as(value_trait),
            crate::word_as(value)
        )
    );
}

// Typed from 0073d020
/// `CarMenu::PrepareAnteMenu` (Xbox PDB): loads the money models (`pBillsGrid`, `pCoinsGrid`,
/// three bills and three coins), makes the ante menu active and idle, clears the bill and coin
/// animation indexes, shows only the ante tile set, sets its six captions, counts the money
/// (`PrepareBettingCurrency`), sets the opponent's ante (its funds times `fBetPercentage`,
/// truncated), widens the opponent bet value tile by 15 per letter of the challenger's name past
/// 17, grows the ante info rectangle, shows the challenger's name and the antes and funds (tiles
/// 4 to 6), updates the flags and alphas, fills `intlistbills` with 0 to 8 and `intlistcoins`
/// with 0 to 41, and shows the betting interface with the opponent's limit and ante.
pub fn caravan_menu_prepare_ante_menu(e: &mut Engine, this: Ptr<CaravanMenu>) {
    let menu = this.addr();
    let load = |e: &mut Engine, buffer: Ptr, words: &[u32], target: u32| {
        let mut call = vec![buffer.addr(), 0x104];
        call.extend_from_slice(words);
        e.call(PRINT_BOUNDED, &call);
        let loader = e.global::<u32>(MODEL_LOADER);
        let model = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_7080,
            crate::cell_refs::model_requests::model_loader_load_file(
                e,
                crate::word_as(loader),
                crate::word_as(buffer),
                crate::word_as(0u32),
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        ; words loader, buffer, 0u32, 1u32, 0u32, 0u32, 0u32))
        .u32();
        e.mem.set_u32(target, model);
    };
    e.with_stack(0x104, |e, buffer| {
        load(
            e,
            buffer,
            &[BILL_GRID_FORMAT, MONEY_FOLDER],
            menu + BILLS_GRID,
        );
        load(
            e,
            buffer,
            &[COIN_GRID_FORMAT, MONEY_FOLDER],
            menu + COINS_GRID,
        );
        for index in 0..3u32 {
            let number = index + 1;
            load(
                e,
                buffer,
                &[BILL_FORMAT, MONEY_FOLDER, number],
                menu + BILL_GEOMETRY + 4 * index,
            );
            load(
                e,
                buffer,
                &[COIN_FORMAT, MONEY_FOLDER, number],
                menu + COIN_GEOMETRY + 4 * index,
            );
        }
    });
    e.set(this, CaravanMenu::eActiveMenu, 0);
    e.set(this, CaravanMenu::eGameState, 0);
    e.mem.set_u32(menu + BILL_INDEX_TO_ANIM, 0);
    e.mem.set_u32(menu + COIN_INDEX_TO_ANIM, 0);
    for (index, visible) in [(0u32, 1u32), (1, 0), (2, 0), (3, 0)] {
        let target = tile(e, this, index);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(target),
                crate::word_as(0xfa3u32),
                crate::word_as(visible)
            )
        );
    }
    for (index, setting) in ANTE_CAPTIONS {
        set_caption(e, this, index, setting);
    }
    typed_call!(
        super::FAMILY,
        0x0073_d650,
        caravan_menu_prepare_betting_currency(e, this)
    );
    let funds = f64::from(e.mem.i32(menu + NPC_TOTAL_FUNDS));
    let ante = x87_mul(funds, x87_m32(e.mem.u32(menu + BET_PERCENTAGE)));
    let ante = typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, ante));
    e.set(
        this,
        CaravanMenu::iNPCAnte,
        super::low_dword_signed(i64::from_ne_bytes(ante.to_ne_bytes())),
    );
    let challenger = word_at(e, menu, CHALLENGER);
    let name = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_d520,
        crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(challenger))
    );
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_a670,
        crate::forms::debug_string::text_length(e, crate::word_as(name))
    ) > 0x11
    {
        let challenger = word_at(e, menu, CHALLENGER);
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(challenger))
        );
        let length = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0044_a670,
            crate::forms::debug_string::text_length(e, crate::word_as(name))
        );
        let widen = length.wrapping_sub(0x11).wrapping_mul(0xf) as i32;
        let bet_tile = tile(e, this, 4);
        let value_tile = e
            .call(TILE_CHILD_NAMED, &args![bet_tile, NPC_BET_VALUE_NAME])
            .u32();
        let width = float_trait(e, value_tile, 0xfa1);
        let width = x87_store32(x87_add(width, f64::from(widen)));
        set_float_bits(e, value_tile, 0xfa1, x87_quiet_bits(width));
    }
    let ante_tiles = tile(e, this, 0);
    grow_info_rect(e, ante_tiles, ANTE_INFO_RECT);
    let challenger = word_at(e, menu, CHALLENGER);
    let name = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_d520,
        crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(challenger))
    );
    let bet_tile = tile(e, this, 4);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(bet_tile),
            crate::word_as(0xfc4u32),
            crate::word_as(name),
            1u8
        )
    );
    poke_value(e, this, 4);
    let npc_ante = e.get(this, CaravanMenu::iNPCAnte) as u32;
    set_value(e, this, 4, npc_ante);
    poke_value(e, this, 5);
    let player_ante = e.get(this, CaravanMenu::iPlayerAnte) as u32;
    set_value(e, this, 5, player_ante);
    poke_value(e, this, 6);
    let funds = e.get(this, CaravanMenu::iTotalFunds) as u32;
    set_value(e, this, 6, funds);
    typed_call!(
        super::FAMILY,
        0x0074_9740,
        caravan_menu_update_caravan_flags(e, this)
    );
    typed_call!(
        super::FAMILY,
        0x0074_9a40,
        caravan_menu_update_tile_alpha(e, this, 0)
    );
    e.with_stack(4, |e, counter| {
        for (list, count) in [(INT_LIST_BILLS, 9u32), (INT_LIST_COINS, 0x2a)] {
            for value in 0..count {
                e.mem.set_u32(counter.addr(), value);
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x007c_b2e0,
                    crate::ai::components::hitdata_update_array_reserve_slot(
                        e,
                        crate::word_as(menu + list),
                        crate::word_as(counter)
                    )
                );
            }
        }
    });
    let limit = opponent_limit(e);
    let npc_ante = e.get(this, CaravanMenu::iNPCAnte);
    typed_call!(
        super::FAMILY,
        0x0074_a2c0,
        caravan_menu_update_betting_ui(e, this, limit, npc_ante)
    );
}

// Typed from 00740f30
/// No Xbox PDB name (called from the menu renderer `00709b30`): renders the caravan scene. Clears
/// the render target (`007148c0(0, 4)` on `0043c4b0`), begins the main camera holder's culling
/// scene (`00c4f270(1)`), sets the caravan camera (`011d91a8`) up with 0.15 (`00709d50`), holds
/// the rendered menu node in a stack `NiPointer` which the scene takes (`004a0fd0`), then
/// accumulates (`BSShaderUtil::AccumulateScene` with graph `00450b80(1)`) and renders
/// (`00b6c0d0` with 0) through the caravan camera, or the holder's own camera (`006629f0`) when
/// that is null. The scene drops the node, the pointer is cleared (`0066b0d0(0)`), the scene reset
/// (`00c4f2d0`) and the pointer destroyed.
///
/// Port-added: the whole draw (its clear, its scene) is one native section of a 3D menu when the
/// run asks for them (`NV_NATIVE_DRAW`; `engine_core::native_draw::pass`).
pub fn caravan_menu_render_scene(e: &mut Engine) {
    engine_core::native_draw::pass(
        e,
        engine_core::native_draw::Pass::Menu,
        caravan_menu_render_scene_in,
    );
}

/// [`caravan_menu_render_scene`]'s draw.
fn caravan_menu_render_scene_in(e: &mut Engine) {
    let owner = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_48c0,
        crate::interface::methods::interfacemanager_invoke_object_is_kind(
            e,
            crate::word_as(owner),
            0u32,
            4u32
        )
    );
    let holder = typed_call!(
        game_update::FAMILY,
        0x0045_c670,
        game_update::readers::world_root(e)
    );
    let scene = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_80e0,
        crate::ai::operations::dialogue_package_get_target_of_conversation(
            e,
            crate::word_as(holder)
        )
    )
    .addr();
    engine_core::typed_call!(
        crate::culling::FAMILY,
        0x00c4_f270,
        crate::culling::bscullingprocess::fn_00c4f270(
            e,
            crate::word_as(scene),
            crate::word_as(1u32)
        )
    );
    let caravan_camera = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, CAMERA_POINTER)
    );
    let value = x87_quiet_bits(e.mem.u32(RENDER_FLOAT));
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_9d50,
        crate::interface::interface_cpp_p3::fn_00709d50(
            e,
            crate::word_as(caravan_camera),
            crate::word_as(value)
        )
    );
    e.with_stack(4, |e, node| {
        let global = super::interface_cpp::in_place::manager(e);
        let rendered = engine_core::typed_call!(crate::interface::FAMILY, 0x007f_d640, crate::interface::operations::ni_pointer_get_offset(e, crate::word_as(global)));
        typed_call!(
            animation::FAMILY,
            0x0063_3c90,
            animation::queued::pointer_init(e, node, Ptr::new(rendered))
        );
        let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, node.addr()));
        typed_call!(
            scene::FAMILY,
            0x004a_0fd0,
            scene::frame::set_accumulator(e, Ptr::new(scene), Ptr::new(held))
        );
        let camera = if caravan_camera == 0 {
            typed_call!(
                multibound::FAMILY,
                0x0066_29f0,
                multibound::getters::multibound_of(e, Ptr::new(holder))
            )
        } else {
            caravan_camera
        };
        let graph = typed_call!(
            multibound::FAMILY,
            0x0045_0b80,
            multibound::getters::shadow_scene_node(e, 1)
        );
        engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_bee0, crate::shader::shader_util::accumulate_scene(e, crate::word_as(camera), crate::word_as(graph), crate::word_as(scene)));
        let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, node.addr()));
        // The exe's call pushes a third word the callee never reads: kept, as the translation has it.
        engine_core::typed_call!(crate::draw::FAMILY, 0x00b6_c0d0, crate::draw::drivers::scene_draw(e, crate::word_as(camera), crate::word_as(held)); words camera, held; unused 0u32);
        typed_call!(
            scene::FAMILY,
            0x004a_0fd0,
            scene::frame::set_accumulator(e, Ptr::new(scene), Ptr::new(0))
        );
        typed_call!(
            scene::FAMILY,
            0x0066_b0d0,
            scene::helpers::pointer_assign(e, node, Ptr::new(0))
        );
        engine_core::typed_call!(crate::culling::FAMILY, 0x00c4_f2d0, crate::culling::bscullingprocess::fn_00c4f2d0(e,crate::word_as(scene)));
        typed_call!(
            dispatch::FAMILY,
            0x0045_cec0,
            dispatch::refs::release_held(e, node)
        );
    });
}

// Typed from 0074e6d0
pub fn caravan_menu_select_track_card(
    e: &mut Engine,
    this: Ptr<CaravanMenu>,
    track: i32,
    row: i32,
) {
    let menu = this.addr();
    e.with_stack(0x80, |e, frame| {
        let translate = frame.addr();
        let rotation = frame.addr() + 0x10;
        let turn = frame.addr() + 0x38;
        let product = frame.addr() + 0x5c;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, translate));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, rotation));
        let deck_card = e.get(this, CaravanMenu::iSelectedDeckCard);
        let valid = typed_call!(
            super::FAMILY,
            0x0074_f6c0,
            caravan_menu_is_valid_card_placement(e, this, track, row, deck_card, 0)
        );
        let mut count = array_size(e, card_track(menu, track as u32, row as u32)) as i32;
        if count > 3 {
            count = 3;
        }
        let slot = e.with_stack(0x104, |e, name| {
            e.call(
                PRINT_BOUNDED,
                &args![
                    name,
                    0x104u32,
                    SELECT_SLOT_FORMAT,
                    row.wrapping_add(1),
                    count.wrapping_add(1)
                ],
            );
            let grid = word_at(
                e,
                menu,
                TRACK_GRIDS.wrapping_add((track as u32).wrapping_mul(4)),
            );
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x004a_ae30,
                crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                    e,
                    crate::word_as(grid),
                    crate::word_as(name)
                )
            )
            .addr()
        });
        if slot == 0 {
            return;
        }
        let (sound, used, away, child_name) = if valid {
            (TOGGLE_TRACK_SOUND, CURSORS, CURSORS + 4, CURSOR_ADD_NAME)
        } else {
            (
                INVALID_STACK_SOUND,
                CURSORS + 4,
                CURSORS,
                CURSOR_REMOVE_NAME,
            )
        };
        play_sound(e, sound);
        let cursor = word_at(e, menu, used);
        let height = x87_quiet_bits(e.global::<u32>(CURSOR_AWAY_HEIGHT));
        let other = word_at(e, menu, away);
        set_translate(e, other, height);
        let other = word_at(e, menu, away);
        update_object(e, other);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, turn));
        let angle = x87_quiet_bits(e.global::<u32>(QUARTER_TURN));
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0c90,
            crate::cell_refs::bgsdecalmanager::fn_004a0c90(
                e,
                crate::word_as(turn),
                crate::word_as(angle)
            )
        );
        let source = typed_call!(
            pathing::FAMILY,
            0x006a_9540,
            pathing::search::at_34(e, Ptr::new(slot))
        );
        for index in 0..9 {
            let value = e.mem.u32(source + 4 * index);
            e.mem.set_u32(rotation + 4 * index, value);
        }
        let result = typed_call!(
            dispatch::FAMILY,
            0x0043_f8d0,
            dispatch::math::multiply(e, Ptr::new(rotation), Ptr::new(product), Ptr::new(turn))
        )
        .addr();
        for index in 0..9 {
            let value = e.mem.u32(result + 4 * index);
            e.mem.set_u32(rotation + 4 * index, value);
        }
        let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, slot));
        let centre = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bound));
        for index in 0..3 {
            let value = e.mem.u32(centre + 4 * index);
            e.mem.set_u32(translate + 4 * index, value);
        }
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fa80,
            crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                e,
                crate::word_as(cursor),
                crate::word_as(rotation)
            )
        );
        typed_call!(
            animation::FAMILY,
            0x0044_0460,
            animation::bone::set_translate(e, Ptr::new(cursor), Ptr::new(translate))
        );
        update_object(e, cursor);
        let child = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_ae30,
            crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                e,
                crate::word_as(cursor),
                crate::word_as(child_name)
            )
        )
        .addr();
        apply_card_texture(e, child, |e| word_at(e, menu, SELECTED_CARD));
    });
}

/// Registers this file's functions by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0075_30a0, fn_007530a0(Ptr)),
        entry!(0x0075_30f0, fn_007530f0(Ptr)),
        entry!(0x0075_3210, fn_00753210(Ptr)),
        entry!(
            0x0073_b730,
            caravan_ai_package_print_what_is_he_thinking(Ptr, u32)
        ),
        entry!(
            0x0073_bab0,
            caravan_menu_set_flag(Ptr<CaravanMenu>, u32, u8)
        ),
        entry!(0x0073_bb10, caravan_menu_clear_flags(Ptr<CaravanMenu>)),
        entry!(0x0073_bb30, caravan_menu_get_class(Ptr<CaravanMenu>) -> u32),
        entry!(
            0x0073_bb40,
            caravan_menu_attach_tile_by_id(Ptr<CaravanMenu>, i32, u32)
        ),
        entry!(
            0x0073_bb70,
            caravan_menu_scalar_deleting_destructor(Ptr<CaravanMenu>, u32) -> Ptr<CaravanMenu>
        ),
        entry!(0x0073_ca50, caravan_menu_close()),
        entry!(0x0073_cba0, fn_0073cba0(Ptr) -> u32),
        entry!(0x0073_cbc0, fn_0073cbc0(Ptr) -> u32),
        entry!(0x0073_cbe0, fn_0073cbe0() -> u32),
        entry!(
            0x0073_d650,
            caravan_menu_prepare_betting_currency(Ptr<CaravanMenu>)
        ),
        entry!(
            0x0073_d020,
            caravan_menu_prepare_ante_menu(Ptr<CaravanMenu>)
        ),
        entry!(
            0x0073_cbf0,
            caravan_menu_prepare_shared_3d_elements(Ptr<CaravanMenu>)
        ),
        entry!(
            0x0073_d850,
            caravan_menu_prepare_deck_menu(Ptr<CaravanMenu>)
        ),
        entry!(0x0074_1060, caravan_menu_create(u32, u32, u32, u32, u32) -> u32),
        entry!(0x0073_cb80, fn_0073cb80(Ptr) -> u8),
        entry!(0x0074_08d0, fn_007408d0(Ptr, i32) -> bool),
        entry!(0x0074_0900, fn_00740900(Ptr) -> u32),
        entry!(0x0074_0920, fn_00740920(Ptr) -> u32),
        entry!(0x0074_0940, fn_00740940(Ptr) -> u32),
        entry!(0x0074_0960, fn_00740960(Ptr) -> u32),
        entry!(0x0074_0e50, fn_00740e50(Ptr) -> u32),
        entry!(0x0074_0e70, fn_00740e70(Ptr, u32)),
        entry!(0x0074_0e90, fn_00740e90(Ptr, u32)),
        entry!(0x0074_0eb0, fn_00740eb0(Ptr, u32)),
        entry!(0x0074_0ed0, fn_00740ed0(Ptr, u32)),
        entry!(0x0074_0ef0, fn_00740ef0(Ptr, u32)),
        entry!(
            0x0074_0f10,
            caravan_menu_has_flag(Ptr<CaravanMenu>, u32) -> bool
        ),
        entry!(
            0x0074_14c0,
            caravan_menu_has_all_tiles(Ptr<CaravanMenu>) -> bool
        ),
        entry!(0x0074_7d00, fn_00747d00(Ptr) -> i32),
        entry!(
            0x0074_92f0,
            caravan_menu_do_down_click(Ptr<CaravanMenu>, i32, u32)
        ),
        entry!(
            0x0074_9360,
            caravan_menu_do_key(Ptr<CaravanMenu>, i32) -> bool
        ),
        entry!(0x0074_a000, fn_0074a000(Ptr<CaravanMenu>, u32, u32)),
        entry!(0x0074_a270, caravan_menu_cancel_confirm_func()),
        entry!(
            0x0074_ecb0,
            caravan_menu_select_whole_track(Ptr<CaravanMenu>, u32)
        ),
        entry!(
            0x0074_ed40,
            caravan_menu_deselect_whole_track(Ptr<CaravanMenu>, u32)
        ),
        entry!(
            0x0074_edd0,
            caravan_menu_deselect_track_card(Ptr<CaravanMenu>)
        ),
        entry!(0x0074_f600, fn_0074f600(Ptr<CaravanMenu>, u32, u32) -> i32),
        entry!(0x0075_2cb0, fn_00752cb0(Ptr<CaravanMenu>, u32, i32) -> i32),
        entry!(0x0075_2d40, fn_00752d40(Ptr<CaravanMenu>, u32, u32) -> u32),
        entry!(0x0075_2df0, fn_00752df0(Ptr<CaravanMenu>, i32) -> i32),
        entry!(0x0075_3070, fn_00753070(Ptr) -> Ptr),
        entry!(0x0075_30c0, fn_007530c0(Ptr) -> Ptr),
        entry!(0x0075_3110, fn_00753110(Ptr) -> Ptr),
        entry!(0x0075_3140, fn_00753140(Ptr)),
        entry!(0x0075_3180, fn_00753180(Ptr, u32) -> Ptr),
        entry!(0x0075_31b0, fn_007531b0(Ptr, u32) -> Ptr),
        entry!(0x0075_31e0, fn_007531e0(Ptr, u32) -> Ptr),
        entry!(
            0x0073_ced0,
            caravan_menu_prepare_caravan_data(Ptr<CaravanMenu>) -> bool
        ),
        entry!(
            0x0074_9560,
            caravan_menu_do_click(Ptr<CaravanMenu>, i32, u32)
        ),
        entry!(
            0x0074_f9b0,
            caravan_menu_load_new_bill(Ptr<CaravanMenu>, i32)
        ),
        entry!(0x0074_fc00, fn_0074fc00(Ptr<CaravanMenu>, i32)),
        entry!(
            0x0074_ee70,
            caravan_menu_update_track_value(Ptr<CaravanMenu>, u32)
        ),
        entry!(
            0x0074_f360,
            caravan_menu_handle_track_selection(Ptr<CaravanMenu>, i32, i32)
        ),
        entry!(
            0x0074_f6c0,
            caravan_menu_is_valid_card_placement(Ptr<CaravanMenu>, i32, i32, i32, u8) -> bool
        ),
        entry!(
            0x0075_2e20,
            caravan_menu_is_game_over(Ptr<CaravanMenu>) -> bool
        ),
        entry!(
            0x0074_e480,
            caravan_menu_select_deck_card(Ptr<CaravanMenu>, u8)
        ),
        entry!(0x0074_a090, caravan_menu_item_select_callback(i32)),
        entry!(
            0x0074_9740,
            caravan_menu_update_caravan_flags(Ptr<CaravanMenu>)
        ),
        entry!(
            0x0074_9a40,
            caravan_menu_update_tile_alpha(Ptr<CaravanMenu>, i32)
        ),
        entry!(
            0x0074_0980,
            caravan_menu_prepare_results_menu(Ptr<CaravanMenu>)
        ),
        entry!(0x0074_cc70, fn_0074cc70(Ptr<CaravanMenu>, u8)),
        entry!(0x0073_bba0, caravan_menu_destructor(Ptr<CaravanMenu>)),
        entry!(0x0074_0f30, caravan_menu_render_scene()),
        entry!(
            0x0074_e6d0,
            caravan_menu_select_track_card(Ptr<CaravanMenu>, i32, i32)
        ),
        entry!(
            0x0074_90e0,
            caravan_menu_do_gamepad_up_event(Ptr<CaravanMenu>, i32, u32) -> bool
        ),
        entry!(0x0074_df90, fn_0074df90(Ptr<CaravanMenu>)),
        entry!(0x0074_e220, fn_0074e220(Ptr<CaravanMenu>, u32, u32, u32)),
        entry!(0x0074_af70, fn_0074af70(Ptr<CaravanMenu>, u32)),
        entry!(0x0074_d190, fn_0074d190(Ptr<CaravanMenu>, u8)),
        entry!(
            0x0073_b7e0,
            caravan_menu_constructor(Ptr<CaravanMenu>) -> Ptr<CaravanMenu>
        ),
        entry!(
            0x0074_a2c0,
            caravan_menu_update_betting_ui(Ptr<CaravanMenu>, i32, i32)
        ),
        entry!(
            0x0074_d730,
            caravan_menu_update_game_hand_textures(Ptr<CaravanMenu>, u8, u32)
        ),
        entry!(
            0x0074_b700,
            caravan_menu_swap_deck_building_textures(Ptr<CaravanMenu>, i32, u8)
        ),
    ]
}
