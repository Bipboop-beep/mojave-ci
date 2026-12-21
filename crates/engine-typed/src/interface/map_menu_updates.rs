use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `MapMenu` (Xbox PDB), 0x230 bytes; the PC constructor and destructor
    /// use the Xbox offsets. `pTiles` (22 tile pointers) starts at +0x28 and
    /// is read through [`map_tile`].
    pub struct MapMenu: 0x230 {
        /// `iCurrentPage` (Xbox PDB): the tab (0x20 to 0x24).
        0x80 iCurrentPage: i32,
        /// `pMapTile` (Xbox PDB).
        0x84 pMapTile: u32,
        /// `fWaveformAnimationStartTime` (Xbox PDB).
        0x88 fWaveformAnimationStartTime: f32,
        /// `bShowingAllNotes` (Xbox PDB).
        0x8C bShowingAllNotes: u8,
        /// `pSelectedNote` (Xbox PDB).
        0x90 pSelectedNote: u32,
        /// `uiNoteEnterStartTime` (Xbox PDB).
        0x94 uiNoteEnterStartTime: u32,
        /// `pCurrentSound` (Xbox PDB): a `BSSimpleList<BSSoundHandle>` node.
        0xB8 pCurrentSound: u32,
        /// `bSoundsLoading` (Xbox PDB).
        0xBC bSoundsLoading: u8,
        /// `iSoundPlayStartTime` (Xbox PDB).
        0xC4 iSoundPlayStartTime: u32,
        /// `fOldPipboyRadioVolume` (Xbox PDB).
        0xC8 fOldPipboyRadioVolume: f32,
        /// `pDisplayedQuest` (Xbox PDB).
        0xCC pDisplayedQuest: u32,
        /// `pDisplayedQuestTarget` (Xbox PDB).
        0xD0 pDisplayedQuestTarget: u32,
        /// `pHighlightedMapMarker` (Xbox PDB).
        0xD4 pHighlightedMapMarker: u32,
        /// `PlayerMarkerSpace` (Xbox PDB).
        0xF8 PlayerMarkerSpace: u32,
        /// `PlayerMarkerPos` (Xbox PDB): `NiPoint3`, x (y at +0x100, z at
        /// +0x104).
        0xFC PlayerMarkerPos: f32,
        /// `pMapSpace` (Xbox PDB).
        0x108 pMapSpace: u32,
        /// `pRootMapSpace` (Xbox PDB).
        0x10C pRootMapSpace: u32,
        /// `bRootSpaceChanged` (Xbox PDB).
        0x110 bRootSpaceChanged: u8,
        /// `pMapPlayerRef` (Xbox PDB).
        0x114 pMapPlayerRef: u32,
        /// `pFastTravelMarker` (Xbox PDB).
        0x118 pFastTravelMarker: u32,
        /// `pAdjustNorthRotationCell` (Xbox PDB).
        0x11C pAdjustNorthRotationCell: u32,
        /// `WorldMapDragStart` (Xbox PDB): `NiPoint2`, x (y at +0x124).
        0x120 WorldMapDragStart: f32,
        /// `uiNextLocalMapGrid` (Xbox PDB).
        0x128 uiNextLocalMapGrid: u32,
        /// `bFogOfWarEnabled` (Xbox PDB).
        0x12C bFogOfWarEnabled: u8,
    }
}

/// `MapMenu::pMe` (Xbox PDB static): the open map menu, or 0.
const MAP_MENU_SINGLETON: u32 = 0x011d_a368;
/// A byte that selects the challenge list over the notes list (the Xbox PDB
/// has a static `bNotesChallengeMode` in `MapMenu`).
const CHALLENGE_MODE_011DA36D: u32 = 0x011d_a36d;
/// A signed byte the challenge filter steps through 0, 1, 2 (the Xbox PDB has
/// a static `cChallengeTypeDisplayed`).
const CHALLENGE_TYPE_011DA36E: u32 = 0x011d_a36e;
/// The table of 403df0 objects (one per challenge type) at `011a03e4`.
const CHALLENGE_TYPE_NAMES_011A03E4: u32 = 0x011a_03e4;
/// The player (`PlayerCharacter *` the code passes to `SetActiveQuest`).
const PLAYER_011DEA3C: u32 = 0x011d_ea3c;
/// The object `00877720` is called on in `DoIdle`.
const OBJECT_011DEA0C: u32 = 0x011d_ea0c;
/// The timer object `00825c00` is called on.
const TIMER_011F6394: u32 = 0x011f_6394;
const TRAIT_CURRENT_TAB: u32 = 0x011d_a360;
const TRAIT_SELECTED: u32 = 0x011d_a348;
const TRAIT_TEXT_ALPHA: u32 = 0x011d_a344;
const TRAIT_X: u32 = 0x011d_a350;
const TRAIT_Y: u32 = 0x011d_a34c;
/// `"UIPipBoyHolotapeStart"`.
const HOLOTAPE_START_SOUND: u32 = 0x0107_4e78;
/// `"UIPopUpMapMarkerAdded "`.
const MARKER_ADDED_SOUND: u32 = 0x0107_4e4c;
/// `"_ShowingAllNotes"`.
const SHOWING_ALL_NOTES_TEXT: u32 = 0x0107_4e64;
/// `"_MarkerIndex"`.
const MARKER_INDEX_TEXT: u32 = 0x0107_4e3c;
/// `"%s %s?"`.
const FAST_TRAVEL_FORMAT: u32 = 0x0107_4e34;
/// `"Companion"`.
const COMPANION_TEXT: u32 = 0x0107_4e28;
/// `"_LocationName"`.
const LOCATION_NAME_TEXT: u32 = 0x0107_4e18;
/// `"_current_value"` (`ListBox`).
const CURRENT_VALUE_TEXT: u32 = 0x0107_02d8;
/// `-1.0` (`float`).
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
/// `0.0` (`double`).
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// `2.0` (`double`).
const TWO_DOUBLE: u32 = 0x0101_1590;
/// `255.0` (`float`).
const FULL_ALPHA_FLOAT: u32 = 0x0102_3cd8;
/// `255.0` (`double`).
const FULL_ALPHA_DOUBLE: u32 = 0x0101_e568;
/// `128.0` (`float`).
const HALF_ALPHA_FLOAT: u32 = 0x0101_e704;
/// `0.9` (`float`): the note sound volume.
const NOTE_VOLUME_FLOAT: u32 = 0x0101_77e8;
/// `2.0` (`float`).
const TWO_FLOAT: u32 = 0x0101_62c0;
/// `0.5` (`float`).
const HALF_FLOAT: u32 = 0x0101_6248;
/// The two floats `DoClick` reads through `00403e20` for the tab burst.
const BURST_SETTING_A: u32 = 0x011d_b37c;
const BURST_SETTING_B: u32 = 0x011d_b458;

/// `Interface::IsTopMenuID` (engine map), cdecl (menu id): `AL`.
const IS_TOP_MENU_ID: u32 = 0x0070_2450;
/// `Interface::GetPipboy` (engine map), cdecl: an object.
const GET_PIPBOY: u32 = 0x0070_5990;
/// `Tile::Value::CalculateValue` (engine map), thiscall (word), `RET 4`.
const VALUE_CALCULATE: u32 = 0x00a0_9410;
/// Cdecl (buffer, size, format, ...): formats into a character buffer.
const BUFFER_FORMAT: u32 = 0x0040_6d00;
/// `BSAudio::GetSoundHandleByName` (engine map), thiscall (result, name,
/// flags), `RET 0xC`: the result.
const AUDIO_SOUND_BY_NAME: u32 = 0x00ad_7550;
/// `BSAudio::GetSoundHandleByNumericID` (engine map), thiscall (result, id,
/// flags), `RET 0xC`.
const AUDIO_SOUND_BY_ID: u32 = 0x00ad_73b0;
/// `BSAudio::GetSoundHandleByFilename` (engine map), thiscall (result, name,
/// flags, word), `RET 0x10`.
const AUDIO_SOUND_BY_FILENAME: u32 = 0x00ad_7480;
/// `BSAudio::EnterDialogue` (engine map), thiscall.
const AUDIO_ENTER_DIALOGUE: u32 = 0x00ad_85a0;
/// `BSSoundHandle::SetVolume` (engine map), thiscall (float), `RET 4`.
const SOUND_SET_VOLUME: u32 = 0x00ad_89e0;
/// Thiscall on a note (word), `RET 4` (`bgsnote.cpp`).
const NOTE_SET_READ_005E9300: u32 = 0x005e_9300;
/// `Interface::PlayMenuSound` (engine map), cdecl (sound).
const PLAY_MENU_SOUND: u32 = 0x0070_6f30;
/// The radio list filter callback the code passes (`0079be80`).
const RADIO_FILTER_CALLBACK: u32 = 0x0079_be80;
const NOTE_FILTER_CALLBACK: u32 = 0x0079_b390;
const CHALLENGE_FILTER_CALLBACK: u32 = 0x0079_b720;
/// Cdecl (text, word, word, callback, word, word, float, float, ...): the
/// message box the map shows (`interface.cpp`).
const SHOW_MESSAGE_BOX: u32 = 0x0070_3e80;
/// The callbacks the message boxes get (`SetPlayerMarkerCallback` and the
/// fast travel one).
const SET_PLAYER_MARKER_CALLBACK: u32 = 0x0079_8840;
const FAST_TRAVEL_CALLBACK: u32 = 0x0079_8710;
/// Thiscall on the player: `AL` (`playercharacter.cpp`).
const PLAYER_FLAG_0093D660: u32 = 0x0093_d660;
/// Cdecl (text, word, word, word, float, word) (`interface.cpp`).
const SHOW_MESSAGE_007052F0: u32 = 0x0070_52f0;
/// Cdecl: `AL` (`interface.cpp`).
const FLAG_00709D40: u32 = 0x0070_9d40;

/// The tile pointer `index` of the menu at `menu` (`pTiles`, +0x28).
fn map_tile(e: &Engine, menu: u32, index: u32) -> u32 {
    e.mem.u32(menu + 0x28 + 4 * index)
}

/// `MapMenu::pMe`.
fn map_menu(e: &Engine) -> u32 {
    e.mem.u32(MAP_MENU_SINGLETON)
}

/// The `float` argument a `PUSH ECX; FLD float ptr [..]; FSTP float ptr
/// [ESP]` pair passes: the constant's bits, a signalling NaN quieted.
fn float_constant(e: &Engine, addr: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(addr))
}

/// `FCOMP; FNSTSW AX; TEST AH,5; JNP` (jump taken): `a` below `b`, ordered.
fn below(a: f64, b: f64) -> bool {
    a.partial_cmp(&b) == Some(std::cmp::Ordering::Less)
}

/// `TEST AH,0x44; JP` not taken: `a` equal to `b`, ordered.
fn equal(a: f64, b: f64) -> bool {
    a.partial_cmp(&b) == Some(std::cmp::Ordering::Equal)
}

/// A sound by name played once: `BSAudio::GetSoundHandleByName(name, 0x121)`
/// into a stack handle, `Play(0)`, then the handle destroyed.
fn play_named_sound(e: &mut Engine, name: u32) {
    e.with_stack(0xc, |e, handle| {
        let audio = typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        )
        .into_ret()
        .u32();
        let sound = e
            .call(AUDIO_SOUND_BY_NAME, &args![audio, handle, name, 0x121u32])
            .u32();
        typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(sound), crate::word_as(0u32))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );
    });
}

/// `a011b0(tile, trait)` as the `float` an `FSTP float` stores.
fn tile_float_bits(e: &mut Engine, tile: u32, id: u32) -> u32 {
    x87_store32(
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(id))
        )
        .into_ret()
        .f64(),
    )
}

// Typed from 00796fd0
/// `MapMenu::DoClick` (Xbox PDB): with no tile, a click on id 0..0x16 uses
/// `pTiles[id]`. Then by id: 2 and 4 click the highlighted map marker (id
/// 0x1a through the vtable); 0xc acts on the current page (sets the player
/// marker on the world or local map, centres the map on the displayed quest
/// target, or switches the notes filter or the challenge type); 0x12 toggles
/// the notes/challenge mode on the notes page; 0x17 makes the highlighted
/// quest active; 0x18 opens the clicked note (and plays its sound or its
/// conversation); 0x19 switches the highlighted radio station; 0x1a asks
/// for a fast travel to the clicked marker (or shows a companion message);
/// 0x20 to 0x24 switch the page. See the body for the exact order.
pub fn map_menu_do_click(e: &mut Engine, this: Ptr<MapMenu>, id: i32, tile: u32) {
    let base = this.addr();
    let mut tile = tile;
    if tile == 0 && (0..0x16).contains(&id) {
        tile = map_tile(e, base, id as u32);
    }
    // The compiler's switch: a byte table (`00798388`) maps `id - 2` (0 to
    // 0x22, compared unsigned) to the cases of `00798364`.
    match id.wrapping_sub(2) as u32 {
        0 | 2 => {
            let marker = e.get(this, MapMenu::pHighlightedMapMarker);
            if marker != 0 {
                let marker = e.get(this, MapMenu::pHighlightedMapMarker);
                e.vcall(base, 0xc, &args![0x1au32, marker]);
            }
        }
        0xa => do_click_current_page(e, this),
        0x10 => {
            if e.get(this, MapMenu::iCurrentPage) == 0x23 {
                typed_call!(
                    crate::interface::FAMILY,
                    0x0079_b460,
                    crate::interface::map_menu_p2::map_menu_toggle_notes_challenge_mode(
                        e,
                        crate::word_as(this),
                        crate::word_as(1u32)
                    )
                );
            }
        }
        0x15 => {
            let quests = base + 0x130;
            if typed_call!(
                crate::interface::FAMILY,
                0x007a_1910,
                crate::interface::map_menu::fn_007a1910(e, crate::word_as(quests))
            )
            .into_ret()
            .u32()
                != 0
            {
                let quest = typed_call!(
                    crate::interface::FAMILY,
                    0x007a_1910,
                    crate::interface::map_menu::fn_007a1910(e, crate::word_as(quests))
                )
                .into_ret()
                .u32();
                if !typed_call!(
                    crate::scripts::FAMILY,
                    0x0059_e400,
                    crate::scripts::conditions::fn_0059e400(e, crate::word_as(quest))
                )
                .into_ret()
                .bool()
                {
                    let quest = typed_call!(
                        crate::interface::FAMILY,
                        0x007a_1910,
                        crate::interface::map_menu::fn_007a1910(e, crate::word_as(quests))
                    )
                    .into_ret()
                    .u32();
                    let player = e.mem.u32(PLAYER_011DEA3C);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0095_29d0,
                        crate::ai::methods::player_character_set_active_quest(
                            e,
                            crate::word_as(player),
                            crate::word_as(quest)
                        )
                    );
                    e.call(PLAY_MENU_SOUND, &args![3u32]);
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0079_af30,
                        crate::interface::map_menu_p2::map_menu_update_current_page(
                            e,
                            crate::word_as(this)
                        )
                    );
                }
            }
        }
        0x16 => {
            if e.mem.u8(CHALLENGE_MODE_011DA36D) == 0 {
                do_click_note(e, this, tile);
            }
        }
        0x17 => {
            let radio = base + 0x190;
            let highlighted = e.vcall(radio, 4, &args![]).u32();
            let alpha_trait = e.mem.u32(TRAIT_TEXT_ALPHA);
            let alpha = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(highlighted),
                    crate::word_as(alpha_trait)
                )
            )
            .into_ret()
            .f64();
            let full: f64 = e.global(FULL_ALPHA_DOUBLE);
            if equal(alpha, full) {
                let selected_trait = e.mem.u32(TRAIT_SELECTED);
                let selected = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1230,
                    crate::dispatch::tile::is_true(
                        e,
                        crate::word_as(highlighted),
                        crate::word_as(selected_trait)
                    )
                )
                .into_ret()
                .bool();
                let turn_on = !selected;
                typed_call!(
                    crate::interface::FAMILY,
                    0x0079_c090,
                    crate::interface::map_menu_p2::fn_0079c090(e, crate::word_as(this))
                );
                typed_call!(
                    crate::interface::FAMILY,
                    0x0073_14c0,
                    crate::interface::barter_menu::fn_007314c0(
                        e,
                        crate::word_as(radio),
                        crate::word_as(RADIO_FILTER_CALLBACK),
                        crate::word_as(0u32),
                        crate::word_as(0x7fff_ffffu32)
                    )
                );
                if typed_call!(
                    crate::interface::FAMILY,
                    0x0079_8440,
                    crate::interface::map_menu_p2::fn_00798440(e)
                )
                .into_ret()
                .bool()
                {
                    typed_call!(
                        crate::audio::FAMILY,
                        0x0083_24e0,
                        crate::audio::radio::fallout_radio_pipboy_radio_enable(
                            e,
                            crate::word_as(0u32)
                        )
                    );
                }
                if turn_on {
                    typed_call!(
                        crate::audio::FAMILY,
                        0x0083_24e0,
                        crate::audio::radio::fallout_radio_pipboy_radio_enable(
                            e,
                            crate::word_as(1u32)
                        )
                    );
                    let station = typed_call!(
                        crate::interface::FAMILY,
                        0x007a_1910,
                        crate::interface::map_menu::fn_007a1910(e, crate::word_as(radio))
                    )
                    .into_ret()
                    .u32();
                    typed_call!(
                        crate::audio::FAMILY,
                        0x0083_2240,
                        crate::audio::radio::fn_00832240(
                            e,
                            crate::word_as(station),
                            crate::word_as(0u32)
                        )
                    );
                    let selected_trait = e.mem.u32(TRAIT_SELECTED);
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0070_0320,
                        crate::dispatch::tile::set_int(
                            e,
                            crate::word_as(highlighted),
                            crate::word_as(selected_trait),
                            crate::word_as(1u32)
                        )
                    );
                }
                typed_call!(
                    crate::interface::FAMILY,
                    0x0079_af30,
                    crate::interface::map_menu_p2::map_menu_update_current_page(
                        e,
                        crate::word_as(this)
                    )
                );
            }
        }
        0x18 => do_click_marker(e, this, id, tile),
        0x1e..=0x22 => {
            let tabline = map_tile(e, base, 17);
            let tab_trait = e.mem.u32(TRAIT_CURRENT_TAB);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(tabline),
                    crate::word_as(tab_trait),
                    crate::word_as(id.wrapping_sub(0x20))
                )
            );
            e.set(this, MapMenu::iCurrentPage, id);
            let third = float_constant(e, HALF_FLOAT);
            let second_ptr = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(e, crate::word_as(BURST_SETTING_A))
            )
            .into_ret()
            .u32();
            let second = x87_quiet_bits(e.mem.u32(second_ptr));
            let first_ptr = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(e, crate::word_as(BURST_SETTING_B))
            )
            .into_ret()
            .u32();
            let first = x87_quiet_bits(e.mem.u32(first_ptr));
            let interface = typed_call!(
                crate::game_update::FAMILY,
                0x004b_7210,
                crate::game_update::readers::platform_swap_word(e)
            )
            .into_ret()
            .u32();
            let rendered = typed_call!(
                crate::interface::FAMILY,
                0x0070_4370,
                crate::interface::interface_ranges::fn_00704370(e, crate::word_as(interface))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::interface::FAMILY,
                0x007f_b150,
                crate::interface::streams::fo_rendered_menu_trigger_burst(
                    e,
                    crate::word_as(rendered),
                    crate::word_as(first),
                    crate::word_as(second),
                    crate::word_as(third)
                )
            );
            if !e.call(FLAG_00709D40, &args![]).bool() && id != 0x20 && id != 0x21 {
                let alpha = float_constant(e, FULL_ALPHA_FLOAT);
                let interface = typed_call!(
                    crate::game_update::FAMILY,
                    0x004b_7210,
                    crate::game_update::readers::platform_swap_word(e)
                )
                .into_ret()
                .u32();
                let pipboy_tile =
                    typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, interface));
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_12d0,
                    crate::dispatch::tile::set_float(
                        e,
                        crate::word_as(pipboy_tile),
                        crate::word_as(0xfa9u32),
                        crate::word_as(alpha),
                        crate::word_as(1u32)
                    )
                );
            }
            let tile_13 = map_tile(e, base, 13);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(tile_13),
                    crate::word_as(0xfa3u32),
                    crate::word_as(0u32)
                )
            );
            let tile_12 = map_tile(e, base, 12);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(tile_12),
                    crate::word_as(0xfafu32),
                    crate::word_as(1u32)
                )
            );
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0079_aba0,
                crate::interface::map_menu_p2::map_menu_update_menu(e)
            );
            let interface = typed_call!(
                crate::game_update::FAMILY,
                0x004b_7210,
                crate::game_update::readers::platform_swap_word(e)
            )
            .into_ret()
            .u32();
            let rendered = typed_call!(
                crate::interface::FAMILY,
                0x0070_4370,
                crate::interface::interface_ranges::fn_00704370(e, crate::word_as(interface))
            )
            .into_ret()
            .u32();
            if typed_call!(
                crate::ai::FAMILY,
                0x0097_4d90,
                crate::ai::movement::byte_at_28(e, crate::word_as(rendered))
            )
            .into_ret()
            .bool()
            {
                typed_call!(
                    crate::interface::FAMILY,
                    0x0079_c340,
                    crate::interface::map_menu_p2::fn_0079c340(e, crate::word_as(1u32))
                );
            }
        }
        _ => {}
    }
}

/// `DoClick` id 0xC: by `iCurrentPage` (a switch on `page - 0x20`, 0 to 3).
fn do_click_current_page(e: &mut Engine, this: Ptr<MapMenu>) {
    let base = this.addr();
    match e.get(this, MapMenu::iCurrentPage).wrapping_sub(0x20) as u32 {
        0 | 1 => {
            if e.get(this, MapMenu::pMapTile) == 0 {
                return;
            }
            set_player_marker(e, this);
        }
        2 => {
            if e.get(this, MapMenu::pDisplayedQuestTarget) == 0 {
                return;
            }
            e.vcall(base, 0xc, &args![0x21u32, 0u32]);
            let target = e.get(this, MapMenu::pDisplayedQuestTarget);
            let quest_part = typed_call!(
                crate::dispatch::FAMILY,
                0x0046_0140,
                crate::dispatch::refs::at_10(e, crate::word_as(target))
            )
            .addr();
            let target = e.get(this, MapMenu::pDisplayedQuestTarget);
            let reference = typed_call!(
                crate::scripts::FAMILY,
                0x0061_01b0,
                crate::scripts::quest_records::quest_target_get_reference(
                    e,
                    crate::word_as(target),
                    crate::word_as(1u32)
                )
            )
            .addr();
            let tracked = typed_call!(
                crate::interface::FAMILY,
                0x0079_f7e0,
                crate::interface::map_menu_p3::map_menu_get_world_map_tracking_ref(
                    e,
                    crate::word_as(this),
                    crate::word_as(reference),
                    crate::word_as(quest_part)
                )
            )
            .into_ret()
            .u32();
            if tracked == 0 || e.get(this, MapMenu::pMapTile) == 0 {
                return;
            }
            let world = typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5d70,
                crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                    e,
                    crate::word_as(tracked)
                )
            )
            .into_ret()
            .u32();
            let position = e.vcall(tracked, 0x1f4, &args![]).u32();
            let x = e.mem.u32(position);
            let y = e.mem.u32(position + 4);
            let z = e.mem.u32(position + 8);
            // 0079c380 writes a whole 12-byte point (x, y, z) at EBP-0x4c in the exe.
            e.with_stack(0xc, |e, map_point| {
                typed_call!(
                    crate::interface::FAMILY,
                    0x0079_c380,
                    crate::interface::map_menu_p3::map_menu_world_to_map_coord(
                        e,
                        crate::word_as(this),
                        crate::word_as(map_point),
                        crate::word_as(x),
                        crate::word_as(y),
                        crate::word_as(z),
                        crate::word_as(world)
                    )
                );
                for (size_trait, position_trait, offset) in
                    [(0xfb1u32, 0xfa1u32, 0u32), (0xfb0, 0xfa2, 4)]
                {
                    let map = e.get(this, MapMenu::pMapTile);
                    let owner = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, map));
                    let size = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_11b0,
                        crate::dispatch::tile::get_float(
                            e,
                            crate::word_as(owner),
                            crate::word_as(size_trait)
                        )
                    )
                    .into_ret()
                    .f64();
                    let two: f64 = e.global(TWO_DOUBLE);
                    let half = x87_div(size, two);
                    let map = e.get(this, MapMenu::pMapTile);
                    let scale = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_11b0,
                        crate::dispatch::tile::get_float(
                            e,
                            crate::word_as(map),
                            crate::word_as(size_trait)
                        )
                    )
                    .into_ret()
                    .f64();
                    let point = e.mem.u32(map_point.addr() + offset);
                    let scaled = x87_mul(scale, x87_m32(point));
                    let value = x87_store32(x87_sub(half, scaled));
                    let map = e.get(this, MapMenu::pMapTile);
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_12d0,
                        crate::dispatch::tile::set_float(
                            e,
                            crate::word_as(map),
                            crate::word_as(position_trait),
                            crate::word_as(x87_quiet_bits(value)),
                            crate::word_as(0u32)
                        )
                    );
                }
            });
        }
        3 => {
            if e.mem.u8(CHALLENGE_MODE_011DA36D) == 0 {
                let showing = e.get(this, MapMenu::bShowingAllNotes);
                e.set(this, MapMenu::bShowingAllNotes, u8::from(showing == 0));
                typed_call!(
                    crate::interface::FAMILY,
                    0x007a_2e30,
                    crate::interface::map_menu::list_box_bgs_note_filter(
                        e,
                        crate::word_as(base + 0x160),
                        crate::word_as(NOTE_FILTER_CALLBACK)
                    )
                );
                let tile_13 = map_tile(e, base, 13);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0070_0320,
                    crate::dispatch::tile::set_int(
                        e,
                        crate::word_as(tile_13),
                        crate::word_as(0xfa3u32),
                        crate::word_as(0u32)
                    )
                );
                let showing = e.get(this, MapMenu::bShowingAllNotes);
                let showing_trait = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1860,
                    crate::dispatch::text_traits::lookup(e, crate::word_as(SHOWING_ALL_NOTES_TEXT))
                )
                .into_ret()
                .u32();
                let tile_12 = map_tile(e, base, 12);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0070_0320,
                    crate::dispatch::tile::set_int(
                        e,
                        crate::word_as(tile_12),
                        crate::word_as(showing_trait),
                        crate::word_as(u32::from(showing))
                    )
                );
            } else {
                let kind = e.mem.u8(CHALLENGE_TYPE_011DA36E).wrapping_add(1);
                e.mem.set_u8(CHALLENGE_TYPE_011DA36E, kind);
                if (e.mem.u8(CHALLENGE_TYPE_011DA36E) as i8) > 2 {
                    e.mem.set_u8(CHALLENGE_TYPE_011DA36E, 0);
                }
                typed_call!(
                    crate::interface::FAMILY,
                    0x007a_5730,
                    crate::interface::map_menu::list_box_tes_challenge_filter(
                        e,
                        crate::word_as(base + 0x1f0),
                        crate::word_as(CHALLENGE_FILTER_CALLBACK)
                    )
                );
                let kind = e.mem.u8(CHALLENGE_TYPE_011DA36E) as i8 as i32;
                let entry = e
                    .mem
                    .u32(CHALLENGE_TYPE_NAMES_011A03E4.wrapping_add((kind as u32).wrapping_mul(4)));
                let name = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3df0,
                    crate::game_update::readers::setting_string(e, crate::word_as(entry))
                )
                .into_ret()
                .u32();
                let tile_21 = map_tile(e, base, 21);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1350,
                    crate::dispatch::tile::set_string(
                        e,
                        crate::word_as(tile_21),
                        crate::word_as(0xfc4u32),
                        crate::word_as(name),
                        crate::word_as(1u32)
                    )
                );
                let tile_20 = map_tile(e, base, 20);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0070_0320,
                    crate::dispatch::tile::set_int(
                        e,
                        crate::word_as(tile_20),
                        crate::word_as(0xfa3u32),
                        crate::word_as(0u32)
                    )
                );
                let tile_13 = map_tile(e, base, 13);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0070_0320,
                    crate::dispatch::tile::set_int(
                        e,
                        crate::word_as(tile_13),
                        crate::word_as(0xfa3u32),
                        crate::word_as(0u32)
                    )
                );
            }
        }
        _ => {}
    }
}

/// Copies the three words at `from` to `to`.
fn copy_point(e: &mut Engine, to: u32, from: u32) {
    for word in 0..3 {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}

/// `DoClick` id 0xC on the world map (0x20) and the local map (0x21): the
/// marker position from the map tile's centre (`004b71d0` set) or from the
/// cursor, the world position (`MapToWorldCoord`), its world space, the
/// north-rotation adjustment, the sound and the confirmation message box.
fn set_player_marker(e: &mut Engine, this: Ptr<MapMenu>) {
    let base = this.addr();
    let position = base + 0xfc;
    if typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
    .into_ret()
    .bool()
    {
        let z = 0.0f32.to_bits();
        let mut coords = [0u32; 2];
        for (i, (size_trait, offset_trait)) in
            [(0xfb0u32, 0xfa2u32), (0xfb1, 0xfa1)].iter().enumerate()
        {
            let map = e.get(this, MapMenu::pMapTile);
            let owner = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, map));
            let size = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(owner),
                    crate::word_as(*size_trait)
                )
            )
            .into_ret()
            .f64();
            let two: f64 = e.global(TWO_DOUBLE);
            let half = x87_div(size, two);
            let map = e.get(this, MapMenu::pMapTile);
            let offset = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(map),
                    crate::word_as(*offset_trait)
                )
            )
            .into_ret()
            .f64();
            coords[i] = x87_quiet_bits(x87_store32(x87_sub(half, offset)));
        }
        e.with_stack(0xc, |e, point| {
            let result = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, point, coords[1], coords[0], z)
            );
            copy_point(e, position, result);
        });
    } else {
        let z = 0.0f32.to_bits();
        let interface = typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::platform_swap_word(e)
        )
        .into_ret()
        .u32();
        let y = x87_store32(
            typed_call!(
                crate::interface::FAMILY,
                0x0079_83c0,
                crate::interface::map_menu_p2::fn_007983c0(e, crate::word_as(interface))
            )
            .into_ret()
            .f64(),
        );
        let interface = typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::platform_swap_word(e)
        )
        .into_ret()
        .u32();
        let x = x87_store32(
            typed_call!(
                crate::interface::FAMILY,
                0x0076_97f0,
                crate::interface::hacking_menu::fn_007697f0(e, crate::word_as(interface))
            )
            .into_ret()
            .f64(),
        );
        e.with_stack(0xc, |e, point| {
            let result = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, point, x, y, z)
            );
            copy_point(e, position, result);
        });
        let map = e.get(this, MapMenu::pMapTile);
        let left = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_13d0,
            crate::dispatch::tile::absolute_x(e, crate::word_as(map))
        )
        .into_ret()
        .f64();
        let x = e.mem.u32(position);
        e.mem
            .set_u32(position, x87_store32(x87_sub(x87_m32(x), left)));
        let map = e.get(this, MapMenu::pMapTile);
        let top = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1440,
            crate::dispatch::tile::absolute_y(e, crate::word_as(map))
        )
        .into_ret()
        .f64();
        let y = e.mem.u32(position + 4);
        e.mem
            .set_u32(position + 4, x87_store32(x87_sub(x87_m32(y), top)));
    }
    if e.get(this, MapMenu::iCurrentPage) == 0x20 {
        let space = e.get(this, MapMenu::pMapSpace);
        e.set(this, MapMenu::PlayerMarkerSpace, space);
        let space = e.get(this, MapMenu::PlayerMarkerSpace);
        let world = if typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(space))
        )
        .into_ret()
        .u32()
            == 0x41
        {
            e.get(this, MapMenu::PlayerMarkerSpace)
        } else {
            0
        };
        let map = e.get(this, MapMenu::pMapTile);
        let scale = tile_float_bits(e, map, 0xfb1);
        e.with_stack(0x18, |e, temps| {
            let scaled = typed_call!(
                crate::dispatch::FAMILY,
                0x0053_d280,
                crate::dispatch::math::divided(
                    e,
                    crate::word_as(position),
                    crate::word_as(temps),
                    crate::word_as(scale)
                )
            )
            .addr();
            let x = e.mem.u32(scaled);
            let y = e.mem.u32(scaled + 4);
            let z = e.mem.u32(scaled + 8);
            let result = typed_call!(
                crate::interface::FAMILY,
                0x0079_c450,
                crate::interface::map_menu_p3::map_menu_map_to_world_coord(
                    e,
                    crate::word_as(this),
                    crate::word_as(temps.addr() + 0xc),
                    crate::word_as(x),
                    crate::word_as(y),
                    crate::word_as(z),
                    crate::word_as(world)
                )
            )
            .into_ret()
            .u32();
            copy_point(e, position, result);
            copy_point(e, position, position);
        });
    } else {
        let map = e.get(this, MapMenu::pMapTile);
        let scale = tile_float_bits(e, map, 0xfb1);
        e.with_stack(0x18, |e, temps| {
            let scaled = typed_call!(
                crate::dispatch::FAMILY,
                0x0053_d280,
                crate::dispatch::math::divided(
                    e,
                    crate::word_as(position),
                    crate::word_as(temps),
                    crate::word_as(scale)
                )
            )
            .addr();
            let x = e.mem.u32(scaled);
            let y = e.mem.u32(scaled + 4);
            let z = e.mem.u32(scaled + 8);
            let result = typed_call!(
                crate::interface::FAMILY,
                0x0079_c450,
                crate::interface::map_menu_p3::map_menu_map_to_world_coord(
                    e,
                    crate::word_as(this),
                    crate::word_as(temps.addr() + 0xc),
                    crate::word_as(x),
                    crate::word_as(y),
                    crate::word_as(z),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            copy_point(e, position, result);
        });
        let x = e.mem.u32(position);
        let y = e.mem.u32(position + 4);
        let z = e.mem.u32(position + 8);
        let space = typed_call!(
            crate::interface::FAMILY,
            0x0079_84d0,
            crate::interface::map_menu_p3::map_menu_calculate_player_marker_space(
                e,
                crate::word_as(this),
                crate::word_as(x),
                crate::word_as(y),
                crate::word_as(z)
            )
        )
        .into_ret()
        .u32();
        e.set(this, MapMenu::PlayerMarkerSpace, space);
        if e.get(this, MapMenu::PlayerMarkerSpace) != 0 {
            let space = e.get(this, MapMenu::PlayerMarkerSpace);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_8e40,
                crate::cell_refs::worldspace::tes_world_space_adjust_map_marker_coord(
                    e,
                    crate::word_as(space),
                    crate::word_as(position),
                    crate::word_as(1u32)
                )
            );
        }
    }
    if e.get(this, MapMenu::pAdjustNorthRotationCell) != 0 {
        let cell = e.get(this, MapMenu::pAdjustNorthRotationCell);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_5b10,
            crate::cell_refs::reference_queries::tes_object_cell_adjust_coord_for_north_rotation(
                e,
                crate::word_as(cell),
                crate::word_as(position),
                crate::word_as(position),
                crate::word_as(0u32)
            )
        );
    }
    let tile_6 = map_tile(e, base, 6);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile_6),
            crate::word_as(0xfa3u32),
            crate::word_as(0u32)
        )
    );
    play_named_sound(e, MARKER_ADDED_SOUND);
    let player = e.mem.u32(PLAYER_011DEA3C);
    let zero = 0.0f32.to_bits();
    if typed_call!(
        crate::interface::FAMILY,
        0x0079_8400,
        crate::interface::map_menu_p2::fn_00798400(e, crate::word_as(player))
    )
    .into_ret()
    .u32()
        != 0
    {
        let fourth = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(0x011d_4f54u32))
        )
        .into_ret()
        .u32();
        let third = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(0x011d_33a8u32))
        )
        .into_ret()
        .u32();
        let second = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(0x011d_4960u32))
        )
        .into_ret()
        .u32();
        let text = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(0x011d_4438u32))
        )
        .into_ret()
        .u32();
        e.call(
            SHOW_MESSAGE_BOX,
            &args![
                text,
                0u32,
                0u32,
                SET_PLAYER_MARKER_CALLBACK,
                0u32,
                0x17u32,
                zero,
                zero,
                second,
                third,
                fourth,
                0u32
            ],
        );
    } else {
        let third = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(0x011d_3684u32))
        )
        .into_ret()
        .u32();
        let second = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(0x011d_34f8u32))
        )
        .into_ret()
        .u32();
        let text = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(0x011d_3a2cu32))
        )
        .into_ret()
        .u32();
        e.call(
            SHOW_MESSAGE_BOX,
            &args![
                text,
                0u32,
                0u32,
                SET_PLAYER_MARKER_CALLBACK,
                3u32,
                0x17u32,
                zero,
                zero,
                second,
                third,
                0u32
            ],
        );
    }
}

/// `DoClick` id 0x18 (notes page, not in challenge mode): the clicked note
/// is opened or closed; an audio note (type 0) or a conversation note (type
/// 3) queues its sound (`BSSimpleList<BSSoundHandle>::AddTail`) or runs its
/// conversation through a temporary `Character`, then the holotape sound
/// plays and the audio enters dialogue.
fn do_click_note(e: &mut Engine, this: Ptr<MapMenu>, tile: u32) {
    let base = this.addr();
    e.with_stack(0xc, |e, handle| {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_a250,
            crate::extra_data::access::sound_handle_init(e, crate::word_as(handle))
        );
        let note = typed_call!(
            crate::interface::FAMILY,
            0x007e_1110,
            crate::interface::stats_menu::fn_007e1110(
                e,
                crate::word_as(base + 0x160),
                crate::word_as(tile)
            )
        )
        .into_ret()
        .u32();
        let audio_note = typed_call!(
            crate::forms::FAMILY,
            0x005e_8d40,
            crate::forms::methods::bgsnote_address_of_c_type(e, crate::word_as(note))
        )
        .into_ret()
        .u32()
            == 0
            || typed_call!(
                crate::forms::FAMILY,
                0x005e_8d40,
                crate::forms::methods::bgsnote_address_of_c_type(e, crate::word_as(note))
            )
            .into_ret()
            .u32()
                == 3;
        if note != 0
            && (!typed_call!(
                crate::game_update::FAMILY,
                0x004b_71d0,
                crate::game_update::readers::platform_swap(e)
            )
            .into_ret()
            .bool()
                || audio_note)
        {
            let same = note == e.get(this, MapMenu::pSelectedNote);
            let mut stopped = false;
            let previous = typed_call!(
                crate::interface::FAMILY,
                0x007a_22d0,
                crate::interface::lanes::list_box_get_tile_for(
                    e,
                    crate::word_as(base + 0x160),
                    crate::word_as(base + 0x90)
                )
            )
            .addr();
            if previous != 0 {
                let selected = e.mem.u32(TRAIT_SELECTED);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0070_0320,
                    crate::dispatch::tile::set_int(
                        e,
                        crate::word_as(previous),
                        crate::word_as(selected),
                        crate::word_as(0u32)
                    )
                );
            }
            if !same || (audio_note && e.get(this, MapMenu::pCurrentSound) == 0) {
                typed_call!(
                    crate::interface::FAMILY,
                    0x0079_93d0,
                    crate::interface::map_menu_p3::map_menu_load_note(
                        e,
                        crate::word_as(this),
                        crate::word_as(note)
                    )
                );
                let selected = e.mem.u32(TRAIT_SELECTED);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0070_0320,
                    crate::dispatch::tile::set_int(
                        e,
                        crate::word_as(tile),
                        crate::word_as(selected),
                        crate::word_as(1u32)
                    )
                );
                e.set(this, MapMenu::pSelectedNote, note);
                let tile_13 = map_tile(e, base, 13);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0070_0320,
                    crate::dispatch::tile::set_int(
                        e,
                        crate::word_as(tile_13),
                        crate::word_as(0x1004u32),
                        crate::word_as(1u32)
                    )
                );
            } else {
                e.set(this, MapMenu::pSelectedNote, 0);
                let tile_13 = map_tile(e, base, 13);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0070_0320,
                    crate::dispatch::tile::set_int(
                        e,
                        crate::word_as(tile_13),
                        crate::word_as(0x1004u32),
                        crate::word_as(0u32)
                    )
                );
            }
            if e.get(this, MapMenu::pCurrentSound) != 0 {
                typed_call!(
                    crate::interface::FAMILY,
                    0x0079_8ad0,
                    crate::interface::map_menu_p3::map_menu_stop_note_sound(
                        e,
                        crate::word_as(this)
                    )
                );
                stopped = true;
            }
            if audio_note
                && !typed_call!(
                    crate::interface::FAMILY,
                    0x0079_8420,
                    crate::interface::map_menu_p2::fn_00798420(e, crate::word_as(note))
                )
                .into_ret()
                .bool()
            {
                let alpha = float_constant(e, HALF_ALPHA_FLOAT);
                let alpha_trait = e.mem.u32(TRAIT_TEXT_ALPHA);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_12d0,
                    crate::dispatch::tile::set_float(
                        e,
                        crate::word_as(tile),
                        crate::word_as(alpha_trait),
                        crate::word_as(alpha),
                        crate::word_as(1u32)
                    )
                );
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x005e_9300,
                    crate::forms::bgsnote::fn_005e9300(
                        e,
                        crate::word_as(note),
                        crate::word_as(1u32)
                    )
                );
            }
            if audio_note && (!same || !stopped) {
                play_note(e, this, note, handle.addr());
            }
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );
    });
}

/// The sound part of `DoClick` id 0x18 (`handle` is its sound handle).
fn play_note(e: &mut Engine, this: Ptr<MapMenu>, note: u32, handle: u32) {
    let base = this.addr();
    if typed_call!(
        crate::forms::FAMILY,
        0x005e_8d40,
        crate::forms::methods::bgsnote_address_of_c_type(e, crate::word_as(note))
    )
    .into_ret()
    .u32()
        == 0
        && typed_call!(
            crate::forms::FAMILY,
            0x005e_9100,
            crate::forms::components::bgsnote_query(e, crate::word_as(note))
        )
        .into_ret()
        .u32()
            != 0
    {
        let sound = typed_call!(
            crate::forms::FAMILY,
            0x005e_9100,
            crate::forms::components::bgsnote_query(e, crate::word_as(note))
        )
        .into_ret()
        .u32();
        let sound_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
        e.with_stack(0xc, |e, temp| {
            let audio = typed_call!(
                crate::game_update::FAMILY,
                0x0045_3a70,
                crate::game_update::readers::audio(e)
            )
            .into_ret()
            .u32();
            let found = e
                .call(AUDIO_SOUND_BY_ID, &args![audio, temp, sound_id, 0x101u32])
                .u32();
            typed_call!(
                crate::interface::FAMILY,
                0x007a_19a0,
                crate::interface::map_menu_p3::fn_007a19a0(
                    e,
                    crate::word_as(base + 0x98),
                    crate::word_as(found)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(temp))
            );
        });
        e.set(this, MapMenu::bSoundsLoading, 1);
    } else if typed_call!(
        crate::forms::FAMILY,
        0x005e_8d40,
        crate::forms::methods::bgsnote_address_of_c_type(e, crate::word_as(note))
    )
    .into_ret()
    .u32()
        == 3
        && typed_call!(
            crate::forms::FAMILY,
            0x005e_9240,
            crate::forms::components::bgsnote_query_argument_2(e, crate::word_as(note))
        )
        .into_ret()
        .u32()
            != 0
        && typed_call!(
            crate::forms::FAMILY,
            0x005e_92a0,
            crate::forms::operations::bgs_note_get_note_speaker(e, crate::word_as(note))
        )
        .into_ret()
        .u32()
            != 0
    {
        run_note_conversation(e, this, note, handle);
    }
    if e.get(this, MapMenu::bSoundsLoading) != 0 {
        play_named_sound(e, HOLOTAPE_START_SOUND);
        typed_call!(
            crate::interface::FAMILY,
            0x0076_2150,
            crate::interface::methods::dialogmenu_initialize_globals_flag(e)
        );
        let audio = typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        )
        .into_ret()
        .u32();
        e.call(AUDIO_ENTER_DIALOGUE, &args![audio]);
    }
}

/// The sound flags of a conversation note's voice line: the exe's `PUSH 0x105` (`0x7974C9`).
/// JIP's `bVoiceModulationFix` (group GE's row O13: `SafeWrite8(0x7974CC, 8)`, the flags'
/// third byte, so 0x80105) is asked only with that switch's bit; no answer keeps 0x105.
fn note_voice_flags(e: &mut Engine) -> u32 {
    let flags = 0x105u32;
    if e.jip_patches() & engine_core::extend::jip_patches::VOICE_MODULATION_FIX != 0 {
        e.site(JIP_NOTE_VOICE_FLAGS, &[flags]).unwrap_or(flags)
    } else {
        flags
    }
}

/// JIP's O13 seam in the note's voice line (the `PUSH 0x105` operand's third byte).
const JIP_NOTE_VOICE_FLAGS: u32 = 0x0079_74cc;
/// JIP's G87 seam (`RefreshMapMenuHook`, a jump at `0x79DF73`) in
/// [`map_menu_add_map_icons`]: before the map tile is centred.
const JIP_MAP_SKIP_CENTRING: u32 = 0x0079_df73;

/// A conversation note: a temporary `Character` (0x1c8 bytes) of the note's
/// speaker, a `Conversation` (0xc bytes) with the player and the note's
/// topic, and for each response its subtitle, its result script (before and
/// after), its sound at volume 0.9 queued; then both are deleted.
fn run_note_conversation(e: &mut Engine, this: Ptr<MapMenu>, note: u32, handle: u32) {
    let base = this.addr();
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x1c8u32))
    )
    .into_ret()
    .u32();
    let speaker = if block != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x008d_1f40,
            crate::ai::character::construct_2(e, crate::word_as(block), crate::word_as(0u32))
        )
        .addr()
    } else {
        0
    };
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4490,
        crate::forms::tesform::set_temporary(e, crate::word_as(speaker))
    );
    let base_form = typed_call!(
        crate::forms::FAMILY,
        0x005e_92a0,
        crate::forms::operations::bgs_note_get_note_speaker(e, crate::word_as(note))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5690,
        crate::cell_refs::operations::tes_object_refr_set_object_reference(
            e,
            crate::word_as(speaker),
            crate::word_as(base_form)
        )
    );
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0xcu32))
    )
    .into_ret()
    .u32();
    let conversation = if block != 0 {
        let topic = typed_call!(
            crate::forms::FAMILY,
            0x005e_9240,
            crate::forms::components::bgsnote_query_argument_2(e, crate::word_as(note))
        )
        .into_ret()
        .u32();
        let player = e.mem.u32(PLAYER_011DEA3C);
        typed_call!(
            crate::interface::FAMILY,
            0x0083_b850,
            crate::interface::conversation::conversation_conversation_ov2(
                e,
                crate::word_as(block),
                crate::word_as(speaker),
                crate::word_as(player),
                crate::word_as(topic)
            )
        )
        .addr()
    } else {
        0
    };
    typed_call!(
        crate::interface::FAMILY,
        0x0083_b9a0,
        crate::interface::conversation::conversation_first_item(e, crate::word_as(conversation))
    );
    let has_item = typed_call!(
        crate::interface::FAMILY,
        0x0083_c820,
        crate::interface::dialogue_item::dialogue_item_get_current_response(
            e,
            crate::word_as(conversation)
        )
    )
    .into_ret()
    .u32()
        != 0
        && {
            let item = typed_call!(
                crate::interface::FAMILY,
                0x0083_c820,
                crate::interface::dialogue_item::dialogue_item_get_current_response(
                    e,
                    crate::word_as(conversation)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::interface::FAMILY,
                0x0083_c7b0,
                crate::interface::dialogue_item::dialogue_item_first_response(
                    e,
                    crate::word_as(item)
                )
            )
            .into_ret()
            .bool()
        };
    if has_item {
        loop {
            let item = typed_call!(
                crate::interface::FAMILY,
                0x0083_c820,
                crate::interface::dialogue_item::dialogue_item_get_current_response(
                    e,
                    crate::word_as(conversation)
                )
            )
            .into_ret()
            .u32();
            let response = typed_call!(
                crate::interface::FAMILY,
                0x0083_c820,
                crate::interface::dialogue_item::dialogue_item_get_current_response(
                    e,
                    crate::word_as(item)
                )
            )
            .into_ret()
            .u32();
            let text = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, response));
            typed_call!(
                crate::interface::FAMILY,
                0x007a_1ac0,
                crate::interface::map_menu::fn_007a1ac0(
                    e,
                    crate::word_as(base + 0xa8),
                    crate::word_as(text)
                )
            );
            let item = typed_call!(
                crate::interface::FAMILY,
                0x0083_c820,
                crate::interface::dialogue_item::dialogue_item_get_current_response(
                    e,
                    crate::word_as(conversation)
                )
            )
            .into_ret()
            .u32();
            let info = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item));
            typed_call!(
                crate::forms::FAMILY,
                0x0061_f170,
                crate::forms::topic_info::run_result(
                    e,
                    crate::word_as(info),
                    crate::word_as(0u32),
                    crate::word_as(speaker)
                )
            );
            let item = typed_call!(
                crate::interface::FAMILY,
                0x0083_c820,
                crate::interface::dialogue_item::dialogue_item_get_current_response(
                    e,
                    crate::word_as(conversation)
                )
            )
            .into_ret()
            .u32();
            let response = typed_call!(
                crate::interface::FAMILY,
                0x0083_c820,
                crate::interface::dialogue_item::dialogue_item_get_current_response(
                    e,
                    crate::word_as(item)
                )
            )
            .into_ret()
            .u32();
            let file = typed_call!(
                crate::dispatch::FAMILY,
                0x0046_0140,
                crate::dispatch::refs::at_10(e, crate::word_as(response))
            )
            .addr();
            let file_name = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, file));
            e.with_stack(0xc, |e, temp| {
                let audio = typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_3a70,
                    crate::game_update::readers::audio(e)
                )
                .into_ret()
                .u32();
                let flags = note_voice_flags(e);
                let found = e
                    .call(
                        AUDIO_SOUND_BY_FILENAME,
                        &args![audio, temp, file_name, flags, 0u32],
                    )
                    .u32();
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8900,
                    crate::extra_data::access::sound_handle_copy(
                        e,
                        crate::word_as(handle),
                        crate::word_as(found)
                    )
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0048_3710,
                    crate::dispatch::refs::nothing_1(e, crate::word_as(temp))
                );
            });
            let volume = float_constant(e, NOTE_VOLUME_FLOAT);
            e.call(SOUND_SET_VOLUME, &args![handle, volume]);
            typed_call!(
                crate::interface::FAMILY,
                0x007a_19a0,
                crate::interface::map_menu_p3::fn_007a19a0(
                    e,
                    crate::word_as(base + 0x98),
                    crate::word_as(handle)
                )
            );
            let item = typed_call!(
                crate::interface::FAMILY,
                0x0083_c820,
                crate::interface::dialogue_item::dialogue_item_get_current_response(
                    e,
                    crate::word_as(conversation)
                )
            )
            .into_ret()
            .u32();
            let info = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item));
            typed_call!(
                crate::forms::FAMILY,
                0x0061_f170,
                crate::forms::topic_info::run_result(
                    e,
                    crate::word_as(info),
                    crate::word_as(1u32),
                    crate::word_as(speaker)
                )
            );
            e.set(this, MapMenu::bSoundsLoading, 1);
            let item = typed_call!(
                crate::interface::FAMILY,
                0x0083_c820,
                crate::interface::dialogue_item::dialogue_item_get_current_response(
                    e,
                    crate::word_as(conversation)
                )
            )
            .into_ret()
            .u32();
            if !typed_call!(
                crate::interface::FAMILY,
                0x0083_c7e0,
                crate::interface::dialogue_item::dialogue_item_next_response(
                    e,
                    crate::word_as(item)
                )
            )
            .into_ret()
            .bool()
            {
                break;
            }
        }
    }
    if conversation != 0 {
        typed_call!(
            crate::interface::FAMILY,
            0x0079_8450,
            crate::interface::map_menu_p2::fn_00798450(
                e,
                crate::word_as(conversation),
                crate::word_as(1)
            )
        );
    }
    if speaker != 0 {
        e.vcall(speaker, 0x10, &args![1u32]);
    }
}

/// `DoClick` id 0x1a: on the local map (0x21), when the map was not dragged
/// (the map tile still at `WorldMapDragStart`, or `004b71d0` set), fast
/// travel is offered (trait `0xfaf` of tile 11 and `0093d660` on the player)
/// to the marker the clicked tile's `"_MarkerIndex"` picks from the world map
/// marker list (+0xd8); otherwise a tile whose `"_LocationName"` is not
/// `"Companion"` shows the message `007052f0`.
fn do_click_marker(e: &mut Engine, this: Ptr<MapMenu>, id: i32, tile: u32) {
    let base = this.addr();
    if e.get(this, MapMenu::iCurrentPage) == 0x21 {
        let not_dragged = if typed_call!(
            crate::game_update::FAMILY,
            0x004b_71d0,
            crate::game_update::readers::platform_swap(e)
        )
        .into_ret()
        .bool()
        {
            true
        } else if e.get(this, MapMenu::pMapTile) == 0 {
            false
        } else {
            let map = e.get(this, MapMenu::pMapTile);
            let x = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(e, crate::word_as(map), crate::word_as(0xfa1u32))
            )
            .into_ret()
            .f64();
            let start_x = x87_load32(e.mem.u32(base + 0x120));
            equal(start_x, x) && {
                let map = e.get(this, MapMenu::pMapTile);
                let y = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_11b0,
                    crate::dispatch::tile::get_float(
                        e,
                        crate::word_as(map),
                        crate::word_as(0xfa2u32)
                    )
                )
                .into_ret()
                .f64();
                let start_y = x87_load32(e.mem.u32(base + 0x124));
                equal(start_y, y)
            }
        };
        if not_dragged {
            let tile_11 = map_tile(e, base, 11);
            if typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1230,
                crate::dispatch::tile::is_true(
                    e,
                    crate::word_as(tile_11),
                    crate::word_as(0xfafu32)
                )
            )
            .into_ret()
            .bool()
            {
                // xNVSE's `MaybePreventFastTravel` (a jump at 00798020, before the player's check)
                // is meant to end DoClick there (00798348) with the mods' fast travel disabled;
                // the shipped 6.4.9 DLL reads the flag word as a byte (`movzx eax, byte`, then
                // `and eax, 4000h`), so it never does and the click still travels. The shipped
                // DLL is matched: nothing here (the intended blocking is a candidate fixes row).
                let player = e.mem.u32(PLAYER_011DEA3C);
                if engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0093_d660,
                    crate::ai::player_character::fn_0093d660(e, crate::word_as(player))
                ) {
                    offer_fast_travel(e, this, id, tile);
                    return;
                }
            }
        }
    }
    if e.get(this, MapMenu::iCurrentPage) == 0x21 {
        let tile_11 = map_tile(e, base, 11);
        if !typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1230,
            crate::dispatch::tile::is_true(e, crate::word_as(tile_11), crate::word_as(0xfafu32))
        )
        .into_ret()
        .bool()
        {
            let name_trait = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_0940,
                crate::dispatch::tile_graph::add_user_trait(
                    e,
                    crate::word_as(LOCATION_NAME_TEXT),
                    crate::word_as(0xffff_ffffu32)
                )
            )
            .into_ret()
            .u32();
            let name = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11f0,
                crate::dispatch::tile::get_string(
                    e,
                    crate::word_as(tile),
                    crate::word_as(name_trait)
                )
            )
            .addr();
            if typed_call!(
                crate::crt::FAMILY,
                0x00ec_68e4,
                crate::crt::string::stricmp(
                    e,
                    crate::word_as(name),
                    crate::word_as(COMPANION_TEXT)
                )
            )
            .into_ret()
            .u32()
                != 0
            {
                let text = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3df0,
                    crate::game_update::readers::setting_string(e, crate::word_as(0x011d_48e8u32))
                )
                .into_ret()
                .u32();
                let two = float_constant(e, TWO_FLOAT);
                e.call(
                    SHOW_MESSAGE_007052F0,
                    &args![text, 2u32, 0u32, 0u32, two, 0u32],
                );
            }
        }
    }
}

/// The fast travel offer of `DoClick` id 0x1a.
fn offer_fast_travel(e: &mut Engine, this: Ptr<MapMenu>, id: i32, tile: u32) {
    let base = this.addr();
    let mut index = 0i32;
    let mut node = base + 0xd8;
    while node != 0 {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(item) == 0 {
            break;
        }
        let wanted = f64::from(index);
        let marker_trait = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0940,
            crate::dispatch::tile_graph::add_user_trait(
                e,
                crate::word_as(MARKER_INDEX_TEXT),
                crate::word_as(0xffff_ffffu32)
            )
        )
        .into_ret()
        .u32();
        let value = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(marker_trait))
        )
        .into_ret()
        .f64();
        // `FCOMP; TEST AH,1; JNZ`: stops when the value is below the index or
        // unordered.
        if value.partial_cmp(&wanted).map_or(true, |o| o.is_lt()) {
            break;
        }
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let marker = e.mem.u32(item);
        e.set(this, MapMenu::pFastTravelMarker, marker);
        index = index.wrapping_add(1);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let marker = e.get(this, MapMenu::pFastTravelMarker);
    let data = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_9060,
        crate::cell_refs::reference_streams::tes_object_refr_get_map_marker_data(
            e,
            crate::word_as(marker)
        )
    )
    .into_ret()
    .u32();
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_8ef0,
        crate::cell_refs::operations::map_marker_data_get_travel_loc(e, crate::word_as(data))
    )
    .into_ret()
    .bool()
    {
        e.vcall(base, 0x14, &args![id, tile]);
        let marker = e.get(this, MapMenu::pFastTravelMarker);
        let data = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9060,
            crate::cell_refs::reference_streams::tes_object_refr_get_map_marker_data(
                e,
                crate::word_as(marker)
            )
        )
        .into_ret()
        .u32();
        let name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8eb0,
            crate::cell_refs::operations::mapmarkerdata_query(e, crate::word_as(data))
        )
        .into_ret()
        .u32();
        let question = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(0x011d_4a38u32))
        )
        .into_ret()
        .u32();
        e.with_stack(0x100, |e, text| {
            e.call(
                BUFFER_FORMAT,
                &args![text, 0x100u32, FAST_TRAVEL_FORMAT, question, name],
            );
            let tile_6 = map_tile(e, base, 6);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(tile_6),
                    crate::word_as(0xfa3u32),
                    crate::word_as(0u32)
                )
            );
            let third = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(0x011d_3684u32))
            )
            .into_ret()
            .u32();
            let second = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(0x011d_34f8u32))
            )
            .into_ret()
            .u32();
            let zero = 0.0f32.to_bits();
            e.call(
                SHOW_MESSAGE_BOX,
                &args![
                    text,
                    0u32,
                    0u32,
                    FAST_TRAVEL_CALLBACK,
                    0u32,
                    0x17u32,
                    zero,
                    zero,
                    second,
                    third,
                    0u32
                ],
            );
        });
    } else {
        e.set(this, MapMenu::pFastTravelMarker, 0);
    }
}

/// The item word of a list node, reached through `006815c0` as the code
/// does.
fn node_item(e: &mut Engine, node: u32) -> u32 {
    let node = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(node)
}
const SET_IN_CODE_TEXT: u32 = 0x0107_0250;
const TEXT_SCROLLBAR_NAME: u32 = 0x0107_4ec8;
/// The `double`s `DoGamepad` uses: the zoom stick's dead zone (`010718f0`),
/// the axis range (`01029790`), the zoom factor (`01074f38`), the pan
/// sticks' dead zone (`010745f8`) and the pan speeds (`01074f30`,
/// `0102fc70`).
const ZOOM_DEAD_ZONE_DOUBLE: u32 = 0x0107_18f0;
const AXIS_RANGE_DOUBLE: u32 = 0x0102_9790;
const ZOOM_FACTOR_DOUBLE: u32 = 0x0107_4f38;
const PAN_DEAD_ZONE_DOUBLE: u32 = 0x0107_45f8;
const PAN_SPEED_Y_DOUBLE: u32 = 0x0107_4f30;
const PAN_SPEED_X_DOUBLE: u32 = 0x0102_fc70;
/// The `float` the zoom buttons zoom by (`01018204`).
const ZOOM_STEP_FLOAT: u32 = 0x0101_8204;
/// The time `DoGamepad` last scrolled a text with the stick (`011da404`),
/// and the setting whose float (`00403e20`) is the repeat delay.
const SCROLL_TIME_011DA404: u32 = 0x011d_a404;
const SCROLL_DELAY_SETTING: u32 = 0x011d_8b88;
/// `InterfaceManager::PlayMenuSound` (engine map), cdecl (sound).
const INTERFACE_PLAY_MENU_SOUND: u32 = 0x0071_7280;
/// `Interface::SetInventoryMenuVisible` (cdecl, three words) and
/// `Interface::SetStatsMenuVisible` (cdecl, two words) (engine map).
const SET_INVENTORY_MENU_VISIBLE: u32 = 0x0070_48f0;
const SET_STATS_MENU_VISIBLE: u32 = 0x0070_4c10;

/// `FILD`, `FSTP float [ESP]`, `00408820`: whether the result is above
/// `limit` or unordered (`FCOMP; TEST AH,0x41; JP` taken).
fn axis_beyond(e: &mut Engine, axis: i32, limit: u32) -> bool {
    let bits = x87_store32(f64::from(axis));
    let value = typed_call!(
        crate::animation::FAMILY,
        0x0040_8820,
        crate::animation::bone::abs_of(e, crate::word_as(bits))
    )
    .into_ret()
    .f64();
    let limit: f64 = e.global(limit);
    !matches!(
        value.partial_cmp(&limit),
        Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
    )
}

/// An axis value read from the input object (`00877720` on `011dea0c`,
/// then `00a23390(0, axis)`).
fn input_axis(e: &mut Engine, axis: u32) -> i32 {
    let owner = e.mem.u32(OBJECT_011DEA0C);
    let input = typed_call!(
        crate::game_update::FAMILY,
        0x0087_7720,
        crate::game_update::readers::controls(e, crate::word_as(owner))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::game_update::FAMILY,
        0x00a2_3390,
        crate::game_update::controls::axis_value(
            e,
            crate::word_as(input),
            crate::word_as(0u32),
            crate::word_as(axis)
        )
    )
    .into_ret()
    .i32()
}

/// `DoGamepad`'s stick scrolling on pages 0x22 and 0x23: with the scroll
/// bar enabled (trait `0xfa3` not 0.0) and axis 10 moved, once the repeat
/// delay has passed since the last step (`011da404`, 0 for none), the
/// scroll bar's `"_current_value"` moves by one (down for a negative axis),
/// `"_SetInCode"` is poked when the value changed, and the time is kept.
fn gamepad_scroll(e: &mut Engine, scroll_bar: u32, axis_x: i32) -> bool {
    let enabled = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(scroll_bar), crate::word_as(0xfa3u32))
    )
    .into_ret()
    .f64();
    let zero: f64 = e.global(ZERO_DOUBLE);
    if equal(enabled, zero) {
        return false;
    }
    let step = match axis_x {
        0 => 0,
        x if x < 0 => 1,
        _ => -1,
    };
    if step == 0 {
        return false;
    }
    let last = e.mem.u32(SCROLL_TIME_011DA404);
    if last != 0 {
        let now = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(TIMER_011F6394))
        )
        .into_ret()
        .u32();
        let elapsed = f64::from(now.wrapping_sub(last));
        let delay = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(SCROLL_DELAY_SETTING))
        )
        .into_ret()
        .u32();
        let delay = x87_load32(e.mem.u32(delay));
        if !below(delay, elapsed) {
            return false;
        }
    }
    let current_value = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1860,
        crate::dispatch::text_traits::lookup(e, crate::word_as(CURRENT_VALUE_TEXT))
    )
    .into_ret()
    .u32();
    let value = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(
            e,
            crate::word_as(scroll_bar),
            crate::word_as(current_value)
        )
    )
    .into_ret()
    .f64();
    let current = typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    )
    .into_ret()
    .i32();
    let next = x87_store32(f64::from(current.wrapping_add(step)));
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(scroll_bar),
            crate::word_as(current_value),
            crate::word_as(next),
            crate::word_as(0u32)
        )
    );
    let value = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(
            e,
            crate::word_as(scroll_bar),
            crate::word_as(current_value)
        )
    )
    .into_ret()
    .f64();
    if !equal(f64::from(current), value) {
        let set_in_code = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(SET_IN_CODE_TEXT))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1290,
            crate::dispatch::tile::poke(
                e,
                crate::word_as(scroll_bar),
                crate::word_as(set_in_code),
                crate::word_as(1.0f32.to_bits())
            )
        );
    }
    let now = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(TIMER_011F6394))
    )
    .into_ret()
    .u32();
    e.mem.set_u32(SCROLL_TIME_011DA404, now);
    true
}

fn gamepad_sticks(e: &mut Engine, this: Ptr<MapMenu>) -> bool {
    let base = this.addr();
    let mut handled = false;
    // The code keeps the input object and 0x7FFF in locals it never reads.
    let owner = e.mem.u32(OBJECT_011DEA0C);
    typed_call!(
        crate::game_update::FAMILY,
        0x0087_7720,
        crate::game_update::readers::controls(e, crate::word_as(owner))
    );
    if e.get(this, MapMenu::iCurrentPage) == 0x20 || e.get(this, MapMenu::iCurrentPage) == 0x21 {
        let mut zoom = input_axis(e, 8);
        // JIP LN NVSE's D04 seam (step 3.9): the operand's double.
        let dead_zone =
            super::caravan_menu_play::left_stick_dead_zone(e, 0x0079_9861, ZOOM_DEAD_ZONE_DOUBLE);
        if !axis_beyond(e, zoom, dead_zone) {
            zoom = 0;
        }
        if zoom != 0 {
            let range: f64 = e.global(AXIS_RANGE_DOUBLE);
            let scaled = x87_quiet_bits(x87_store32(x87_div(f64::from(zoom), range)));
            let amount = x87_store32(
                typed_call!(
                    crate::animation::FAMILY,
                    0x0040_8820,
                    crate::animation::bone::abs_of(e, crate::word_as(scaled))
                )
                .into_ret()
                .f64(),
            );
            let factor: f64 = e.global(ZOOM_FACTOR_DOUBLE);
            let amount = x87_add(x87_mul(x87_load32(amount), factor), 1.0);
            let amount = x87_quiet_bits(x87_store32(amount));
            typed_call!(
                crate::interface::FAMILY,
                0x0079_c5a0,
                crate::interface::map_menu_p3::map_menu_zoom_map(
                    e,
                    crate::word_as(this),
                    crate::word_as(u8::from(zoom > 0)),
                    crate::word_as(f32::from_bits(amount))
                )
            );
            handled = true;
        }
    }
    let mut axis_y = input_axis(e, 9);
    let mut axis_x = input_axis(e, 10);
    if !axis_beyond(e, axis_y, PAN_DEAD_ZONE_DOUBLE) {
        axis_y = 0;
    }
    if !axis_beyond(e, axis_x, PAN_DEAD_ZONE_DOUBLE) {
        axis_x = 0;
    }
    match e.get(this, MapMenu::iCurrentPage).wrapping_sub(0x20) as u32 {
        0 | 1 => {
            if e.get(this, MapMenu::pMapTile) != 0 {
                if axis_y != 0 || axis_x != 0 {
                    for id in [0xfeau32, 0xfeb] {
                        let tile = e.get(this, MapMenu::pMapTile);
                        typed_call!(
                            crate::dispatch::FAMILY,
                            0x00a0_12d0,
                            crate::dispatch::tile::set_float(
                                e,
                                crate::word_as(tile),
                                crate::word_as(id),
                                crate::word_as(1.0f32.to_bits()),
                                crate::word_as(1u32)
                            )
                        );
                    }
                    let range: f64 = e.global(AXIS_RANGE_DOUBLE);
                    let speed: f64 = e.global(PAN_SPEED_Y_DOUBLE);
                    let pan_y = x87_div(x87_mul(f64::from(axis_y), speed), range);
                    let pan_y = x87_quiet_bits(x87_store32(pan_y));
                    let tile = e.get(this, MapMenu::pMapTile);
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_1290,
                        crate::dispatch::tile::poke(
                            e,
                            crate::word_as(tile),
                            crate::word_as(0xfeeu32),
                            crate::word_as(pan_y)
                        )
                    );
                    let speed: f64 = e.global(PAN_SPEED_X_DOUBLE);
                    let pan_x = x87_div(x87_mul(f64::from(axis_x), speed), range);
                    let pan_x = x87_quiet_bits(x87_store32(pan_x));
                    let tile = e.get(this, MapMenu::pMapTile);
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_1290,
                        crate::dispatch::tile::poke(
                            e,
                            crate::word_as(tile),
                            crate::word_as(0xfefu32),
                            crate::word_as(pan_x)
                        )
                    );
                    handled = true;
                } else {
                    for id in [0xfeau32, 0xfeb] {
                        let still = float_constant(e, MINUS_ONE_FLOAT);
                        let tile = e.get(this, MapMenu::pMapTile);
                        typed_call!(
                            crate::dispatch::FAMILY,
                            0x00a0_12d0,
                            crate::dispatch::tile::set_float(
                                e,
                                crate::word_as(tile),
                                crate::word_as(id),
                                crate::word_as(still),
                                crate::word_as(1u32)
                            )
                        );
                    }
                }
                typed_call!(
                    crate::interface::FAMILY,
                    0x0079_9dc0,
                    crate::interface::map_menu_p3::fn_00799dc0(e, crate::word_as(this))
                );
            }
        }
        2 | 3 => {
            let scroll_bar = if e.get(this, MapMenu::iCurrentPage) == 0x22 {
                typed_call!(
                    crate::scene::FAMILY,
                    0x0082_5c00,
                    crate::scene::frame::word_at_14(e, crate::word_as(base + 0x1c0))
                )
                .into_ret()
                .u32()
            } else {
                let tile_13 = map_tile(e, base, 13);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_3da0,
                    crate::dispatch::tile::child_by_name(
                        e,
                        crate::word_as(tile_13),
                        crate::word_as(TEXT_SCROLLBAR_NAME)
                    )
                )
                .addr()
            };
            if scroll_bar != 0 && gamepad_scroll(e, scroll_bar, axis_x) {
                handled = true;
            }
        }
        _ => {}
    }
    handled
}

// Typed from 00799790
/// `MapMenu::DoGamepad` (Xbox PDB): false unless the map menu is on top and
/// the pip-boy is up (`00974d90`). With `00709d40`, the sticks: on the maps
/// axis 8 beyond its dead zone zooms (`ZoomMap`); axes 9 and 10 beyond
/// theirs pan the map tile (`0xfea`/`0xfeb` 1.0 and `0xfee`/`0xfef` poked
/// with the scaled axes; -1.0 when both are still) and the position is
/// shown; on pages 0x22 and 0x23 axis 10 scrolls the objective list's (or
/// the text's) scroll bar (see [`gamepad_scroll`]). Then `button` (the
/// compiler's byte table at `00799da4` maps `button - 3`, 0 to 0xD): 3 and
/// 4 step the page (wrapping 0x20..=0x24, vtable +0xC); 9 on the local map
/// clicks the selected marker (id 0x1A); 0xD and 0xE open the inventory or
/// the stats; 0xF and 0x10 zoom on the maps. Returns whether anything was
/// handled. `_unused_1` is not read.
pub fn map_menu_do_gamepad(
    e: &mut Engine,
    this: Ptr<MapMenu>,
    button: i32,
    _unused_1: u32,
) -> bool {
    let base = this.addr();
    if !e.call(IS_TOP_MENU_ID, &args![0x3ffu32]).bool() {
        return false;
    }
    let pipboy = e.call(GET_PIPBOY, &args![]).u32();
    if !typed_call!(
        crate::ai::FAMILY,
        0x0097_4d90,
        crate::ai::movement::byte_at_28(e, crate::word_as(pipboy))
    )
    .into_ret()
    .bool()
    {
        return false;
    }
    let mut handled = false;
    if !e.call(IS_TOP_MENU_ID, &args![0x3ffu32]).bool() {
        return handled;
    }
    if e.call(FLAG_00709D40, &args![]).bool() && gamepad_sticks(e, this) {
        handled = true;
    }
    match button.wrapping_sub(3) as u32 {
        0 | 1 => {
            let step = if button != 4 { 1 } else { -1 };
            let page = e.get(this, MapMenu::iCurrentPage).wrapping_add(step);
            e.set(this, MapMenu::iCurrentPage, page);
            let page = if e.get(this, MapMenu::iCurrentPage) > 0x24 {
                0x20
            } else {
                e.get(this, MapMenu::iCurrentPage)
            };
            e.set(this, MapMenu::iCurrentPage, page);
            let page = if e.get(this, MapMenu::iCurrentPage) < 0x20 {
                0x24
            } else {
                e.get(this, MapMenu::iCurrentPage)
            };
            e.set(this, MapMenu::iCurrentPage, page);
            let page = e.get(this, MapMenu::iCurrentPage);
            e.vcall(base, 0xc, &args![page, 0u32]);
            handled = true;
        }
        6 => {
            if e.get(this, MapMenu::iCurrentPage) == 0x21 {
                e.with_stack(4, |e, node| {
                    let tile_4 = map_tile(e, base, 4);
                    let first =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, tile_4 + 4));
                    e.mem.set_u32(node.addr(), first);
                    while e.mem.u32(node.addr()) != 0 {
                        let tile_4 = map_tile(e, base, 4);
                        let item = typed_call!(
                            crate::scene::FAMILY,
                            0x0057_cbe0,
                            crate::scene::frame::list_step(
                                e,
                                crate::word_as(tile_4 + 4),
                                crate::word_as(node)
                            )
                        )
                        .into_ret()
                        .u32();
                        let marker = e.mem.u32(item);
                        let selected = e.mem.u32(TRAIT_SELECTED);
                        if typed_call!(
                            crate::dispatch::FAMILY,
                            0x00a0_1230,
                            crate::dispatch::tile::is_true(
                                e,
                                crate::word_as(marker),
                                crate::word_as(selected)
                            )
                        )
                        .into_ret()
                        .bool()
                        {
                            e.vcall(base, 0xc, &args![0x1au32, marker]);
                            handled = true;
                            e.mem.set_u32(node.addr(), 0);
                        }
                    }
                });
            }
        }
        10 => {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_7280,
                crate::interface::interface_manager_p2::interface_manager_play_menu_sound(
                    e,
                    crate::word_as(0x24u32)
                )
            );
            e.call(SET_INVENTORY_MENU_VISIBLE, &args![1u32, 0u32, 1u32]);
            handled = true;
        }
        11 => {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_7280,
                crate::interface::interface_manager_p2::interface_manager_play_menu_sound(
                    e,
                    crate::word_as(0x24u32)
                )
            );
            e.call(SET_STATS_MENU_VISIBLE, &args![1u32, 0u32]);
            handled = true;
        }
        12 | 13 => {
            if e.get(this, MapMenu::iCurrentPage) == 0x20
                || e.get(this, MapMenu::iCurrentPage) == 0x21
            {
                let step = float_constant(e, ZOOM_STEP_FLOAT);
                typed_call!(
                    crate::interface::FAMILY,
                    0x0079_c5a0,
                    crate::interface::map_menu_p3::map_menu_zoom_map(
                        e,
                        crate::word_as(this),
                        crate::word_as(u8::from(button == 0x10)),
                        crate::word_as(f32::from_bits(step))
                    )
                );
                handled = true;
            }
        }
        _ => {}
    }
    handled
}
/// The `double` 128.0 (`0102e430`) the challenge sort compares the text
/// alpha with (besides `FULL_ALPHA_DOUBLE`).
const HALF_ALPHA_DOUBLE: u32 = 0x0102_e430;
/// Thiscall on a radio station: its name (`0055d520`).
const STATION_NAME_0055D520: u32 = 0x0055_d520;
/// Thiscall on a tile (text), `RET 4` (`00707e10`).
const TILE_TEXT_SETTER_00707E10: u32 = 0x0070_7e10;
/// `PathingLocation::PathingLocation_ov3` (engine map), thiscall
/// (reference), `RET 4`.
const PATHING_LOCATION_OF_REFERENCE: u32 = 0x006d_cd70;
/// The `double` subtracted from the negated heading (`010290d0`).
const HEADING_OFFSET_DOUBLE: u32 = 0x0102_90d0;

/// `AddMapIcons`' player reference on the local map in an interior: the
/// player's word +0x604; without one, the teleport door path from the
/// player (`Pathing::BuildTeleportDoorPath`) gives the first door's
/// teleport reference (`00568e50`, `00559450`), else the player.
fn local_map_player_reference(e: &mut Engine, this: Ptr<MapMenu>) {
    let player = e.mem.u32(PLAYER_011DEA3C);
    let reference = e.mem.u32(player + 0x604);
    e.set(this, MapMenu::pMapPlayerRef, reference);
    if e.get(this, MapMenu::pMapPlayerRef) != 0 {
        return;
    }
    e.with_stack(0x94, |e, frame| {
        // The frame's locals: the teleport path (+0), the lock data
        // (+0x38) and the two pathing locations (+0x44, +0x6C).
        let path = frame.addr();
        let lock = path + 0x38;
        let from = path + 0x44;
        let to = path + 0x6c;
        typed_call!(
            crate::pathing::FAMILY,
            0x006f_48b0,
            crate::pathing::teleport::teleport_path_new(e, crate::word_as(path))
        );
        let player = e.mem.u32(PLAYER_011DEA3C);
        typed_call!(
            crate::door_lock::FAMILY,
            0x0050_2670,
            crate::door_lock::actor_lock_data_actor_lock_data(
                e,
                crate::word_as(lock),
                crate::word_as(player)
            )
        );
        let from = typed_call!(
            crate::pathing::FAMILY,
            0x006d_cbb0,
            crate::pathing::location::new(e, crate::word_as(from))
        )
        .addr();
        let player = e.mem.u32(PLAYER_011DEA3C);
        let to = e
            .call(PATHING_LOCATION_OF_REFERENCE, &args![to, player])
            .u32();
        let found = typed_call!(
            crate::pathing::FAMILY,
            0x006d_4d20,
            crate::pathing::pathfind_solvers_c::build_teleport_door_path(
                e,
                crate::word_as(to),
                crate::word_as(from),
                crate::word_as(path),
                crate::word_as(3u32),
                crate::word_as(0.0f32.to_bits()),
                crate::word_as(lock),
                crate::word_as(2u32)
            )
        )
        .into_ret()
        .bool();
        typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(path + 0x6c))
        );
        typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(path + 0x44))
        );
        if found {
            if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, path + 0x10)) > 0 {
                let first = typed_call!(
                    crate::pathing::FAMILY,
                    0x006c_edb0,
                    crate::pathing::builder_arrays::last_link(e, crate::word_as(path + 0x10))
                )
                .into_ret()
                .u32();
                let door = e.mem.u32(first);
                let teleport = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_8e50,
                    crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
                        e,
                        crate::word_as(door)
                    )
                )
                .into_ret()
                .u32();
                let reference =
                    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, teleport));
                e.set(this, MapMenu::pMapPlayerRef, reference);
            }
            if e.get(this, MapMenu::pMapPlayerRef) == 0 {
                let player = e.mem.u32(PLAYER_011DEA3C);
                e.set(this, MapMenu::pMapPlayerRef, player);
            }
        }
        typed_call!(
            crate::pathing::FAMILY,
            0x006f_4930,
            crate::pathing::teleport::teleport_path_dtor(e, crate::word_as(path))
        );
    });
}

// Typed from 0079dbb0
/// `MapMenu::AddMapIcons` (Xbox PDB): the player icon (tile 5 on page
/// 0x21, else tile 3) starts at (0.5, 0.5); `pMapPlayerRef` is the player,
/// or in an interior on page 0x21 the reference of
/// [`local_map_player_reference`]. With one, the icon shows at its map
/// position (north-rotated in a rotated cell), with the heading (vtable
/// +0x2BC of the player with 0, negated, minus `010290d0`, minus the cell's
/// north rotation in an interior) as trait `0xffa`; without one it is
/// hidden. The icon gets a fade control `0xff5` when it has none; the map
/// tile is moved to centre it; then `AddQuestMarkers`,
/// `AddCompanionMarkers` and, when the player has a map marker
/// (`00798400`), the player marker is deleted and created again.
pub fn map_menu_add_map_icons(e: &mut Engine, this: Ptr<MapMenu>) {
    let base = this.addr();
    let icon = if e.get(this, MapMenu::iCurrentPage) == 0x21 {
        map_tile(e, base, 5)
    } else {
        map_tile(e, base, 3)
    };
    let half = float_constant(e, HALF_FLOAT);
    let half_again = float_constant(e, HALF_FLOAT);
    let mut point = e.with_stack(0xc, |e, point| {
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, point, half_again, half, 0.0f32.to_bits())
        );
        [
            e.mem.u32(point.addr()),
            e.mem.u32(point.addr() + 4),
            e.mem.u32(point.addr() + 8),
        ]
    });
    let player = e.mem.u32(PLAYER_011DEA3C);
    if e.get(this, MapMenu::iCurrentPage) == 0x21
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d10,
            crate::cell_refs::reference_streams::tes_object_refr_get_interior(
                e,
                crate::word_as(player)
            )
        )
        .into_ret()
        .bool()
    {
        local_map_player_reference(e, this);
    } else {
        let player = e.mem.u32(PLAYER_011DEA3C);
        e.set(this, MapMenu::pMapPlayerRef, player);
    }
    if e.get(this, MapMenu::pMapPlayerRef) != 0 {
        let reference = e.get(this, MapMenu::pMapPlayerRef);
        let position = e.vcall(reference, 0x1f4, &args![]).u32();
        let position = [
            e.mem.u32(position),
            e.mem.u32(position + 4),
            e.mem.u32(position + 8),
        ];
        point = e.with_stack(0x18, |e, frame| {
            let world = frame.addr();
            let result = world + 0xc;
            for (index, word) in position.iter().enumerate() {
                e.mem.set_u32(world + 4 * index as u32, *word);
            }
            let north = e.get(this, MapMenu::pAdjustNorthRotationCell);
            if north != 0 {
                typed_call!(crate::cell_refs::FAMILY, 0x0055_5b10, crate::cell_refs::reference_queries::tes_object_cell_adjust_coord_for_north_rotation(e, crate::word_as(north), crate::word_as(world), crate::word_as(world), crate::word_as(1u32)));
            }
            let reference = e.get(this, MapMenu::pMapPlayerRef);
            let space = typed_call!(crate::cell_refs::FAMILY, 0x0057_5d70, crate::cell_refs::reference_streams::tes_object_refr_get_world_space(e, crate::word_as(reference))).into_ret().u32();
            let x = e.mem.u32(world);
            let y = e.mem.u32(world + 4);
            let z = e.mem.u32(world + 8);
            let made = typed_call!(crate::interface::FAMILY, 0x0079_c380, crate::interface::map_menu_p3::map_menu_world_to_map_coord(e, crate::word_as(this), crate::word_as(result), crate::word_as(x), crate::word_as(y), crate::word_as(z), crate::word_as(space))).into_ret().u32();
            [e.mem.u32(made), e.mem.u32(made + 4), e.mem.u32(made + 8)]
        });
        typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(icon),
                crate::word_as(0xfa3u32),
                crate::word_as(1u32)
            )
        );
        let x_id = e.mem.u32(TRAIT_X);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(icon),
                crate::word_as(x_id),
                crate::word_as(x87_quiet_bits(point[0])),
                crate::word_as(1u32)
            )
        );
        let y_id = e.mem.u32(TRAIT_Y);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(icon),
                crate::word_as(y_id),
                crate::word_as(x87_quiet_bits(point[1])),
                crate::word_as(1u32)
            )
        );
        let player = e.mem.u32(PLAYER_011DEA3C);
        let heading = e.vcall(player, 0x2bc, &args![0u32]).f64();
        let offset: f64 = e.global(HEADING_OFFSET_DOUBLE);
        let heading = x87_store32(x87_sub(-heading, offset));
        let player = e.mem.u32(PLAYER_011DEA3C);
        let rotation = if typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d10,
            crate::cell_refs::reference_streams::tes_object_refr_get_interior(
                e,
                crate::word_as(player)
            )
        )
        .into_ret()
        .bool()
        {
            let player = e.mem.u32(PLAYER_011DEA3C);
            let cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
            )
            .into_ret()
            .u32();
            x87_store32(
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_5ad0,
                    crate::cell_refs::reference_streams::tesobjectcell_query_cell_is_interior(
                        e,
                        crate::word_as(cell)
                    )
                )
                .into_ret()
                .f64(),
            )
        } else {
            0.0f32.to_bits()
        };
        let heading = x87_store32(x87_sub(x87_load32(heading), x87_m32(rotation)));
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(icon),
                crate::word_as(0xffau32),
                crate::word_as(x87_quiet_bits(heading)),
                crate::word_as(1u32)
            )
        );
    } else {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(icon),
                crate::word_as(0xfa3u32),
                crate::word_as(0u32)
            )
        );
    }
    if !typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_7ed0,
        crate::dispatch::tile_graph::has_fade_control(
            e,
            crate::word_as(icon),
            crate::word_as(0xff5u32)
        )
    )
    .into_ret()
    .bool()
    {
        let low = float_constant(e, HALF_ALPHA_FLOAT);
        let high = float_constant(e, FULL_ALPHA_FLOAT);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_7c60,
            crate::dispatch::tile_graph::add_fade_control(
                e,
                crate::word_as(icon),
                crate::word_as(0xff5u32),
                crate::word_as(low),
                crate::word_as(high),
                crate::word_as(1.0f32.to_bits()),
                crate::word_as(1u32)
            )
        );
    }
    // JIP's G87 (`0x79DF73`): an answer other than 0 skips the centring (to `0x79E053`); JIP's
    // other path is the exe's (its `fmul 0.5` for the exe's `fdiv 2.0` gives the same float).
    let skip = e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0
        && e.site(JIP_MAP_SKIP_CENTRING, &[]).unwrap_or(0) != 0;
    let two: f64 = e.global(TWO_DOUBLE);
    for (size_id, along, target) in [(0xfb1u32, point[0], 0xfa1u32), (0xfb0, point[1], 0xfa2)] {
        if skip {
            break;
        }
        let map = e.get(this, MapMenu::pMapTile);
        let owner = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, map));
        let size = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(owner), crate::word_as(size_id))
        )
        .into_ret()
        .f64();
        let centre = x87_div(size, two);
        let map = e.get(this, MapMenu::pMapTile);
        let span = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(map), crate::word_as(size_id))
        )
        .into_ret()
        .f64();
        let value = x87_sub(centre, x87_mul(span, x87_m32(along)));
        let value = x87_quiet_bits(x87_store32(value));
        let map = e.get(this, MapMenu::pMapTile);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(map),
                crate::word_as(target),
                crate::word_as(value),
                crate::word_as(0u32)
            )
        );
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0079_e0a0,
        crate::interface::map_menu_p3::map_menu_add_quest_markers(e, crate::word_as(this))
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0079_ea30,
        crate::interface::map_menu_updates::map_menu_add_companion_markers(e, crate::word_as(this))
    );
    let player = e.mem.u32(PLAYER_011DEA3C);
    if typed_call!(
        crate::interface::FAMILY,
        0x0079_8400,
        crate::interface::map_menu_p2::fn_00798400(e, crate::word_as(player))
    )
    .into_ret()
    .u32()
        != 0
    {
        typed_call!(
            crate::interface::FAMILY,
            0x0079_f6f0,
            crate::interface::map_menu_p3::map_menu_delete_player_marker(e, crate::word_as(this))
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0079_f360,
            crate::interface::map_menu_p3::map_menu_create_player_marker(e, crate::word_as(this))
        );
    }
}
/// `"WorldMapQuestMarkerTemplate"`, `"LocalMapQuestMarkerTemplate"` and
/// the marker icon path.
const WORLD_QUEST_MARKER_TEMPLATE: u32 = 0x0107_53a8;
const LOCAL_QUEST_MARKER_TEMPLATE: u32 = 0x0107_538c;

/// Removes and releases every child with id `id` of the map tile (the
/// child list's `0057c730`, `Tile::Release`, then its deleting destructor
/// with 1).
fn remove_map_children(e: &mut Engine, this: Ptr<MapMenu>, id: u32) {
    e.with_stack(4, |e, slot| loop {
        let map = e.get(this, MapMenu::pMapTile);
        let child = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_3eb0,
            crate::dispatch::tile_graph::get_child_by_id(
                e,
                crate::word_as(map),
                crate::word_as(id)
            )
        )
        .addr();
        e.mem.set_u32(slot.addr(), child);
        if child == 0 {
            break;
        }
        let map = e.get(this, MapMenu::pMapTile);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_c730,
            crate::cell_refs::reference_lifecycle::tesobjectrefr_update_frame_bytes_3(
                e,
                crate::word_as(map + 4),
                crate::word_as(slot)
            )
        );
        let child = e.mem.u32(slot.addr());
        typed_call!(
            crate::dispatch::FAMILY,
            0x009f_f690,
            crate::dispatch::tile_graph::release(e, crate::word_as(child))
        );
        let child = e.mem.u32(slot.addr());
        if child != 0 {
            e.vcall(child, 0, &args![1u32]);
        }
    });
}
/// `sprintf` (engine map), cdecl.
const SPRINTF: u32 = 0x00ec_623a;
/// `"%s Marker"` and the companion icon path.
const NAME_MARKER_FORMAT: u32 = 0x0107_53c4;
const COMPANION_ICON_PATH: u32 = 0x0107_53d0;
/// The `double`s the companion label sits above the companion by: on the
/// world map (`0101ecb8`) and on the local map (`HALF_ALPHA_DOUBLE`,
/// 128.0).
const WORLD_LABEL_OFFSET_DOUBLE: u32 = 0x0101_ecb8;
/// The `float`s the companion label tiles get: width `0xfba`
/// (`0102226c`), height `0xfb0` (`01034294`); and the marker's depth `0xfad`
/// (`0101712c`).
const LABEL_WIDTH_FLOAT: u32 = 0x0102_226c;
const LABEL_HEIGHT_FLOAT: u32 = 0x0103_4294;
const MARKER_DEPTH_FLOAT: u32 = 0x0101_712c;
const COMPANION_NEAR_DOUBLE: u32 = 0x0101_6968;

/// The companion's tracked reference: on page 0x21 the path to it is built
/// (`PlayerCharacter::BuildPathToTarget`) and `GetWorldMapTrackingRef`
/// asked, else the companion itself.
fn companion_tracked(e: &mut Engine, this: Ptr<MapMenu>, companion: u32, path: u32) -> u32 {
    if e.get(this, MapMenu::iCurrentPage) == 0x21 {
        let player = e.mem.u32(PLAYER_011DEA3C);
        typed_call!(
            crate::ai::FAMILY,
            0x0095_2d60,
            crate::ai::process_tasks::player_character_build_path_to_target(
                e,
                crate::word_as(player),
                crate::word_as(companion),
                crate::word_as(path),
                crate::word_as(1u32)
            )
        );
    }
    if e.get(this, MapMenu::iCurrentPage) == 0x21 {
        typed_call!(
            crate::interface::FAMILY,
            0x0079_f7e0,
            crate::interface::map_menu_p3::map_menu_get_world_map_tracking_ref(
                e,
                crate::word_as(this),
                crate::word_as(companion),
                crate::word_as(path)
            )
        )
        .into_ret()
        .u32()
    } else {
        companion
    }
}

/// The companion and its label's map positions: the tracked reference's
/// position and the label's (raised by `0101ecb8` on page 0x21, by 128.0
/// otherwise), both through `WorldToMapCoord` (only the first is
/// north-rotated). Returns the marker's x, y and the label's x, y.
fn companion_positions(e: &mut Engine, this: Ptr<MapMenu>, tracked: u32) -> [u32; 4] {
    let position = e.vcall(tracked, 0x1f4, &args![]).u32();
    let position = [
        e.mem.u32(position),
        e.mem.u32(position + 4),
        e.mem.u32(position + 8),
    ];
    let offset: f64 = if e.get(this, MapMenu::iCurrentPage) == 0x21 {
        e.global(WORLD_LABEL_OFFSET_DOUBLE)
    } else {
        e.global(HALF_ALPHA_DOUBLE)
    };
    let label_y = x87_store32(x87_sub(x87_load32(position[1]), offset));
    e.with_stack(0x24, |e, frame| {
        let world = frame.addr();
        let marker = world + 0xc;
        let label = world + 0x18;
        for (index, word) in position.iter().enumerate() {
            e.mem.set_u32(world + 4 * index as u32, *word);
        }
        // The code runs `006815c0` on its two result locals (no-ops).
        let north = e.get(this, MapMenu::pAdjustNorthRotationCell);
        if north != 0 {
            typed_call!(crate::cell_refs::FAMILY, 0x0055_5b10, crate::cell_refs::reference_queries::tes_object_cell_adjust_coord_for_north_rotation(e, crate::word_as(north), crate::word_as(world), crate::word_as(world), crate::word_as(1u32)));
        }
        let space = typed_call!(crate::cell_refs::FAMILY, 0x0057_5d70, crate::cell_refs::reference_streams::tes_object_refr_get_world_space(e, crate::word_as(tracked))).into_ret().u32();
        let x = e.mem.u32(world);
        let y = e.mem.u32(world + 4);
        let z = e.mem.u32(world + 8);
        let made = typed_call!(crate::interface::FAMILY, 0x0079_c380, crate::interface::map_menu_p3::map_menu_world_to_map_coord(e, crate::word_as(this), crate::word_as(marker), crate::word_as(x), crate::word_as(y), crate::word_as(z), crate::word_as(space))).into_ret().u32();
        let marker_x = e.mem.u32(made);
        let marker_y = e.mem.u32(made + 4);
        let space = typed_call!(crate::cell_refs::FAMILY, 0x0057_5d70, crate::cell_refs::reference_streams::tes_object_refr_get_world_space(e, crate::word_as(tracked))).into_ret().u32();
        let made = typed_call!(crate::interface::FAMILY, 0x0079_c380, crate::interface::map_menu_p3::map_menu_world_to_map_coord(e, crate::word_as(this), crate::word_as(label), crate::word_as(position[0]), crate::word_as(label_y), crate::word_as(position[2]), crate::word_as(space))).into_ret().u32();
        [marker_x, marker_y, e.mem.u32(made), e.mem.u32(made + 4)]
    })
}

/// The map tile's size along `id` (`0xfb1` or `0xfb0`) times `fraction`,
/// each stored as a `float`.
fn map_extent(e: &mut Engine, this: Ptr<MapMenu>, id: u32, fraction: u32) -> u32 {
    let map = e.get(this, MapMenu::pMapTile);
    let size = x87_store32(
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(map), crate::word_as(id))
        )
        .into_ret()
        .f64(),
    );
    x87_store32(x87_mul(x87_load32(size), x87_m32(fraction)))
}

/// A tile's value `id` made to follow another tile's trait (action
/// `0x7d0`), cleared first and calculated after.
fn follow_trait(e: &mut Engine, tile: u32, id: u32, source: u32) {
    let value = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_0f30,
        crate::dispatch::tile::get_value(e, crate::word_as(tile), crate::word_as(id))
    )
    .addr();
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9200,
        crate::dispatch::tile::clear_actions(e, crate::word_as(value))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9130,
        crate::dispatch::tile_graph::add_reference_action(
            e,
            crate::word_as(value),
            crate::word_as(0x7d0u32),
            crate::word_as(source),
            crate::word_as(id)
        )
    );
    e.call(VALUE_CALCULATE, &args![value, 0u32]);
}

/// The companion label tile's traits (shared by `UpdateCompanionMarkers`
/// and `AddCompanionMarkers`): label position (`0xfa1`, `0xfa2`), the
/// companion's name (`0xfc4`), width, kind 0x26, depth 2.0, shown, the two
/// words 2 (`0xfb7`, `0xfb9`) and height. `UpdateCompanionMarkers` also sets
/// `0xfae` (`refresh`).
fn set_label_traits(e: &mut Engine, label: u32, x: u32, y: u32, companion: u32, refresh: bool) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(label),
            crate::word_as(0xfa1u32),
            crate::word_as(x87_quiet_bits(x)),
            crate::word_as(1u32)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(label),
            crate::word_as(0xfa2u32),
            crate::word_as(x87_quiet_bits(y)),
            crate::word_as(1u32)
        )
    );
    let name = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_d520,
        crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(companion))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(label),
            crate::word_as(0xfc4u32),
            crate::word_as(name),
            crate::word_as(1u32)
        )
    );
    let width = float_constant(e, LABEL_WIDTH_FLOAT);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(label),
            crate::word_as(0xfbau32),
            crate::word_as(width),
            crate::word_as(1u32)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(label),
            crate::word_as(0xfaau32),
            crate::word_as(0x26u32)
        )
    );
    let depth = float_constant(e, TWO_FLOAT);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(label),
            crate::word_as(0xfadu32),
            crate::word_as(depth),
            crate::word_as(1u32)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(label),
            crate::word_as(0xfa3u32),
            crate::word_as(1u32)
        )
    );
    if refresh {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(label),
                crate::word_as(0xfaeu32),
                crate::word_as(1u32)
            )
        );
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(label),
            crate::word_as(0xfb7u32),
            crate::word_as(2u32)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(label),
            crate::word_as(0xfb9u32),
            crate::word_as(2u32)
        )
    );
    let height = float_constant(e, LABEL_HEIGHT_FLOAT);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(label),
            crate::word_as(0xfb0u32),
            crate::word_as(height),
            crate::word_as(1u32)
        )
    );
}

// Typed from 0079ea30
/// `MapMenu::AddCompanionMarkers` (Xbox PDB): removes the map tile's
/// children 0x25 and 0x26, then for each of the player's companions with a
/// tracked reference (see [`companion_tracked`]) that its vtable +0x22C
/// (with 0) does not reject and, on page 0x20, in the player's cell or
/// world space: on page 0x21 a companion nearer than `01016968` is left out;
/// a companion on page 0x21 outside interiors or on page 0x20 in the
/// player's cell is used itself. It gets a marker tile (quest marker
/// template, `"%s Marker"`, the landmark icon, kind 0x1A, depth
/// `0101712c`, `"_LocationName"` `"Companion"`, its fade following the
/// player icon's) and a label tile (`Tile::BuildTile(0x387)` under the map
/// tile, see [`set_label_traits`], following the marker).
pub fn map_menu_add_companion_markers(e: &mut Engine, this: Ptr<MapMenu>) {
    remove_map_children(e, this, 0x25);
    remove_map_children(e, this, 0x26);
    let player = e.mem.u32(PLAYER_011DEA3C);
    // The seam at the companions' call (`0x79EBA1`, ADR-0016): JIP LN NVSE's CreateMapMarkers
    // hook answers its own list of references with map markers instead. While the hook has no
    // user: one load, then the exe's call.
    let jip_list = if e.hook_users(engine_core::extend::Hook::CreateMapMarkers) != 0 {
        e.site(0x0079_eba1, &[player])
    } else {
        None
    };
    let mut node = match jip_list {
        Some(list) => list,
        None => typed_call!(
            crate::forms::FAMILY,
            0x005e_b7e0,
            crate::forms::fields::bgsperk_member_address_at_5fc(e, crate::word_as(player))
        )
        .into_ret()
        .u32(),
    };
    while node != 0 {
        let companion = node_item(e, node);
        e.with_stack(0x38, |e, path| {
            typed_call!(
                crate::pathing::FAMILY,
                0x006f_48b0,
                crate::pathing::teleport::teleport_path_new(e, crate::word_as(path))
            );
            add_companion_marker(e, this, companion, path.addr());
            typed_call!(
                crate::pathing::FAMILY,
                0x006f_4930,
                crate::pathing::teleport::teleport_path_dtor(e, crate::word_as(path))
            );
        });
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

/// Whether `reference` shares the player's cell (`008d6f30`).
fn in_player_cell(e: &mut Engine, reference: u32) -> bool {
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
    )
    .into_ret()
    .u32();
    let player = e.mem.u32(PLAYER_011DEA3C);
    cell == typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
    )
    .into_ret()
    .u32()
}

/// `AddCompanionMarkers`' work on one companion (see there).
fn add_companion_marker(e: &mut Engine, this: Ptr<MapMenu>, companion: u32, path: u32) {
    let base = this.addr();
    let mut tracked = companion_tracked(e, this, companion, path);
    if tracked == 0 || e.vcall(tracked, 0x22c, &args![0u32]).bool() {
        return;
    }
    if e.get(this, MapMenu::iCurrentPage) == 0x20 && !in_player_cell(e, companion) {
        let space = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(companion)
            )
        )
        .into_ret()
        .u32();
        let player = e.mem.u32(PLAYER_011DEA3C);
        if space
            != typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5d70,
                crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                    e,
                    crate::word_as(player)
                )
            )
            .into_ret()
            .u32()
        {
            return;
        }
    }
    let player = e.mem.u32(PLAYER_011DEA3C);
    let distance = typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_23b0,
        crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
            e,
            crate::word_as(companion),
            crate::word_as(player),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .f64();
    let distance = x87_load32(x87_store32(distance));
    let near: f64 = e.global(COMPANION_NEAR_DOUBLE);
    if below(distance, near) && e.get(this, MapMenu::iCurrentPage) == 0x21 {
        return;
    }
    if companion != 0 {
        let take = if e.get(this, MapMenu::iCurrentPage) == 0x21 {
            !typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5d10,
                crate::cell_refs::reference_streams::tes_object_refr_get_interior(
                    e,
                    crate::word_as(companion)
                )
            )
            .into_ret()
            .bool()
        } else {
            e.get(this, MapMenu::iCurrentPage) == 0x20 && in_player_cell(e, companion)
        };
        if take {
            tracked = companion;
        }
    }
    if tracked == 0 {
        return;
    }
    let [marker_x, marker_y, label_x, label_y] = companion_positions(e, this, tracked);
    let icon = if e.get(this, MapMenu::iCurrentPage) == 0x21 {
        map_tile(e, base, 5)
    } else {
        map_tile(e, base, 3)
    };
    let template = if e.get(this, MapMenu::iCurrentPage) == 0x21 {
        WORLD_QUEST_MARKER_TEMPLATE
    } else {
        LOCAL_QUEST_MARKER_TEMPLATE
    };
    let map = e.get(this, MapMenu::pMapTile);
    let menu = map_menu(e);
    let marker = typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_ddb0,
        crate::dispatch::menu_archive::render_template(
            e,
            crate::word_as(menu),
            crate::word_as(map),
            crate::word_as(template),
            crate::word_as(0u32)
        )
    )
    .addr();
    let x_id = e.mem.u32(TRAIT_X);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(marker),
            crate::word_as(x_id),
            crate::word_as(x87_quiet_bits(marker_x)),
            crate::word_as(1u32)
        )
    );
    let y_id = e.mem.u32(TRAIT_Y);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(marker),
            crate::word_as(y_id),
            crate::word_as(x87_quiet_bits(marker_y)),
            crate::word_as(1u32)
        )
    );
    e.with_stack(0x40, |e, text| {
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(tracked))
        );
        e.call(SPRINTF, &args![text, NAME_MARKER_FORMAT, name]);
        e.call(TILE_TEXT_SETTER_00707E10, &args![marker, text]);
    });
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(marker),
            crate::word_as(0xfccu32),
            crate::word_as(COMPANION_ICON_PATH),
            crate::word_as(1u32)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(marker),
            crate::word_as(0xfaau32),
            crate::word_as(0x1au32)
        )
    );
    let depth = float_constant(e, MARKER_DEPTH_FLOAT);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(marker),
            crate::word_as(0xfadu32),
            crate::word_as(depth),
            crate::word_as(1u32)
        )
    );
    let name_id = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_0940,
        crate::dispatch::tile_graph::add_user_trait(
            e,
            crate::word_as(LOCATION_NAME_TEXT),
            crate::word_as(0xffff_ffffu32)
        )
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(marker),
            crate::word_as(name_id),
            crate::word_as(COMPANION_TEXT),
            crate::word_as(1u32)
        )
    );
    follow_trait(e, marker, 0xff5, icon);
    let x = map_extent(e, this, 0xfb1, label_x);
    let y = map_extent(e, this, 0xfb0, label_y);
    let label = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_0c20,
        crate::dispatch::tile_graph::build_tile(e, crate::word_as(0x387u32))
    )
    .addr();
    let name = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_d520,
        crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(companion))
    );
    let map = e.get(this, MapMenu::pMapTile);
    e.vcall(label, 4, &args![map, name, 0u32]);
    let x_id = e.mem.u32(TRAIT_X);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(label),
            crate::word_as(x_id),
            crate::word_as(x87_quiet_bits(label_x)),
            crate::word_as(1u32)
        )
    );
    let y_id = e.mem.u32(TRAIT_Y);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(label),
            crate::word_as(y_id),
            crate::word_as(x87_quiet_bits(label_y)),
            crate::word_as(1u32)
        )
    );
    let name = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_d520,
        crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(tracked))
    );
    e.call(TILE_TEXT_SETTER_00707E10, &args![label, name]);
    set_label_traits(e, label, x, y, companion, false);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_7530,
        crate::dispatch::tile_graph::add_needs_update(
            e,
            crate::word_as(label),
            crate::word_as(2u32)
        )
    );
    follow_marker(e, label, marker);
    follow_trait(e, label, 0xff5, icon);
}

/// The label's position values following the marker tile: both values
/// (`0xfa1`, `0xfa2`) are looked up first, then each is cleared, made to
/// follow the marker's same trait (action `0x7d0`; the second also raised
/// by `01034294`, action `0x7d1`) and calculated.
fn follow_marker(e: &mut Engine, label: u32, marker: u32) {
    let along_x = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_0f30,
        crate::dispatch::tile::get_value(e, crate::word_as(label), crate::word_as(0xfa1u32))
    )
    .addr();
    let along_y = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_0f30,
        crate::dispatch::tile::get_value(e, crate::word_as(label), crate::word_as(0xfa2u32))
    )
    .addr();
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9200,
        crate::dispatch::tile::clear_actions(e, crate::word_as(along_x))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9130,
        crate::dispatch::tile_graph::add_reference_action(
            e,
            crate::word_as(along_x),
            crate::word_as(0x7d0u32),
            crate::word_as(marker),
            crate::word_as(0xfa1u32)
        )
    );
    e.call(VALUE_CALCULATE, &args![along_x, 0u32]);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9200,
        crate::dispatch::tile::clear_actions(e, crate::word_as(along_y))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9130,
        crate::dispatch::tile_graph::add_reference_action(
            e,
            crate::word_as(along_y),
            crate::word_as(0x7d0u32),
            crate::word_as(marker),
            crate::word_as(0xfa2u32)
        )
    );
    let height = float_constant(e, LABEL_HEIGHT_FLOAT);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9080,
        crate::dispatch::tile_graph::value_add_action(
            e,
            crate::word_as(along_y),
            crate::word_as(0x7d1u32),
            crate::word_as(height)
        )
    );
    e.call(VALUE_CALCULATE, &args![along_y, 0u32]);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0079_6fd0, map_menu_do_click(Ptr<MapMenu>, i32, u32)),
        entry!(
            0x0079_9790,
            map_menu_do_gamepad(Ptr<MapMenu>, i32, u32) -> bool
        ),
        entry!(0x0079_dbb0, map_menu_add_map_icons(Ptr<MapMenu>)),
        entry!(0x0079_ea30, map_menu_add_companion_markers(Ptr<MapMenu>)),
    ]
}
