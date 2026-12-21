use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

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

/// `CaravanMenu::pMe` (Xbox PDB static): the menu singleton.
const CARAVAN_MENU: u32 = 0x011d_917c;
/// `CaravanMenu::iUT_CurrentValue` (user trait `_current_value`, read at
/// `010702d8`), `iUT_Value` (`_Value`, `0106ed18`) and `iUT_X` (`_x`,
/// `0106ec90`): the statics the constructor fills (Xbox PDB names, matched
/// by the trait names).
const UT_CURRENT_VALUE: u32 = 0x011d_9170;
const UT_VALUE: u32 = 0x011d_9174;
/// `CaravanMenu::pim` (Xbox PDB static name; the object whose float at
/// +0x2c `00747d00` reads).
const CARAVAN_INTERFACE: u32 = 0x011d_9180;
/// The player (`PlayerCharacter *` global).
const PLAYER: u32 = 0x011d_ea3c;
/// The global `0074a270` hands to `00877720` (whose result's
/// `Controls::ClearUserActions` it calls).
const CONTROLS_OWNER: u32 = 0x011d_ea0c;
/// `InterfaceManager::GetScreenWidth` (no arguments; result in ST0).
const SCREEN_WIDTH: u32 = 0x0071_5d40;
/// Sets an object's local translation (`this`, x, y, z): `004bc1f0`.
const SET_LOCAL_TRANSLATE: u32 = 0x004b_c1f0;
/// `Interface::IsTopMenuID` (cdecl, one word).
const IS_TOP_MENU_ID: u32 = 0x0070_2450;

/// Offsets in `CaravanMenu` (Xbox PDB names; the PC code uses the PDB's
/// offsets up to +0xe7c).
const TILES: u32 = 0x30;
const TRACK_GEOMETRY: u32 = 0x198;
const DECK_ARRAY: u32 = 0xa6c;
const CARD_TRACKS: u32 = 0xb44;
const CURSORS: u32 = 0xe6c;
/// The word at +0xe80 `DoKey` stores a key in (PC only; the Xbox PDB has
/// `bClickedScrollbar` there).
const PENDING_KEY: u32 = 0xe80;
const BYTE_E85: u32 = 0xe85;
const BYTE_E86: u32 = 0xe86;

/// `CaravanMenu::enumFlags` (Xbox PDB enum).
const CAF_DISABLE_ALLCONTROLS: u32 = 1;
const CAF_MARKFORCLOSE: u32 = 0x20000;

fn me(e: &Engine) -> Ptr<CaravanMenu> {
    Ptr::new(e.global::<u32>(CARAVAN_MENU))
}

fn word_at(e: &Engine, base: u32, offset: u32) -> u32 {
    e.mem.u32(base.wrapping_add(offset))
}

/// `pTiles[index]` of a menu.
fn tile(e: &Engine, menu: Ptr<CaravanMenu>, index: u32) -> u32 {
    word_at(e, menu.addr(), TILES + 4 * index)
}

/// The size of a `BSSimpleArray` (`0044ddc0`).
fn array_size(e: &mut Engine, array: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
}

/// The address of element `index` of a `BSSimpleArray` (`006a7ad0`).
fn array_slot(e: &mut Engine, array: u32, index: u32) -> u32 {
    typed_call!(
        crate::pathing::FAMILY,
        0x006a_7ad0,
        crate::pathing::search::element(e, crate::word_as(array), crate::word_as(index))
    )
    .into_ret()
    .u32()
}

/// Element `index` of a `BSSimpleArray` (the word at [`array_slot`]).
fn array_element(e: &mut Engine, array: u32, index: u32) -> u32 {
    let slot = array_slot(e, array, index);
    e.mem.u32(slot)
}

/// `pCardTracks[track][row]` (seven rows of 0x10 bytes per track).
fn card_track(menu: u32, track: u32, row: u32) -> u32 {
    menu.wrapping_add(track.wrapping_mul(0x70))
        .wrapping_add(CARD_TRACKS)
        .wrapping_add(row << 4)
}

/// `pTrackGeometry[track][row]` (seven words per track).
fn track_geometry(e: &Engine, menu: u32, track: u32, row: u32) -> u32 {
    let base = menu
        .wrapping_add(track.wrapping_mul(0x1c))
        .wrapping_add(TRACK_GEOMETRY);
    e.mem.u32(base.wrapping_add(row.wrapping_mul(4)))
}

/// A float trait of a tile (`00a011b0`, result in ST0).
fn float_trait(e: &mut Engine, tile: u32, trait_id: u32) -> f64 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(trait_id))
    )
    .into_ret()
    .f64()
}

/// `00a012d0(tile, trait, value, 1)` with the float's bit pattern.
fn set_float_bits(e: &mut Engine, tile: u32, trait_id: u32, bits: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(tile),
            crate::word_as(trait_id),
            crate::word_as(bits),
            crate::word_as(1u32)
        )
    );
}

/// `004bc1f0(object, 0.0, 0.0, z)`: the object's local translation.
fn set_translate(e: &mut Engine, object: u32, z_bits: u32) {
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

/// `0043d410(block, 0.0, 0, 0)` on a stack block, then `00a59c60(object,
/// block)`.
fn update_object(e: &mut Engine, object: u32) {
    e.with_stack(0xc, |e, block| {
        let data = typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(block),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(object), crate::word_as(data))
        );
    });
}
/// `double` 100.0 (`01017a40`).
const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
/// `NiControllerManager`'s RTTI record (`011f36ac`).
const CONTROLLER_MANAGER_RTTI: u32 = 0x011f_36ac;
/// The controller manager's sequence by name (`this`, name slot): `0047a520`.
const GET_SEQUENCE: u32 = 0x0047_a520;
/// The node pointer the coins and bills are attached to (`011d91e4`, read
/// through `00559450`).
const MONEY_ROOT: u32 = 0x011d_91e4;
const TRACK_ALPHA: u32 = 0x0102_3cd8;
/// `double` 0.0 (`01012060`).
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// The bounded `sprintf` (cdecl: buffer, size, format, ...).
const PRINT_BOUNDED: u32 = 0x0040_6d00;

/// More `CaravanMenu` offsets (Xbox PDB names).
const BET_PERCENTAGE: u32 = 0x10c;
const NPC_TOTAL_FUNDS: u32 = 0x110;
const LIST_OF_COINS: u32 = 0x134;
const LIST_OF_BILLS: u32 = 0x14c;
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
const CAF_TRACK_SETUP: u32 = 0x800;

/// `trackInfo[track]` fields (`CaravanMenu::TrackInfo`, Xbox PDB):
/// `eDirection` +0, `eCardSuit` +4, `iValue` +8.
fn track_info(menu: u32, track: u32) -> u32 {
    menu.wrapping_add(TRACK_INFO)
        .wrapping_add(track.wrapping_mul(0xc))
}

/// The word +0xb4 of element `index` of a card array (`008d80e0`).
fn card_b4(e: &mut Engine, array: u32, index: u32) -> u32 {
    let card = array_element(e, array, index);
    typed_call!(
        crate::ai::FAMILY,
        0x008d_80e0,
        crate::ai::operations::dialogue_package_get_target_of_conversation(e, crate::word_as(card))
    )
    .addr()
}

/// The word +0xb8 of element `index` of a card array (`004036b0`).
fn card_b8(e: &mut Engine, array: u32, index: u32) -> u32 {
    let card = array_element(e, array, index);
    typed_call!(
        crate::magic::FAMILY,
        0x0040_36b0,
        crate::magic::alchemy_item::cost_override(e, crate::word_as(card))
    )
    .into_ret()
    .u32()
}

/// `MIN_OF(MAX_OF(low, value), high)`, as the exe calls them.
fn clamp_calls(e: &mut Engine, low: i32, value: i32, high: i32) -> i32 {
    let raised = typed_call!(
        crate::forms::FAMILY,
        0x0064_7b70,
        crate::forms::methods::object_get_3(e, crate::word_as(low), crate::word_as(value))
    )
    .into_ret()
    .i32();
    typed_call!(
        crate::forms::FAMILY,
        0x004a_8f20,
        crate::forms::methods::object_get_2(e, crate::word_as(raised), crate::word_as(high))
    )
    .into_ret()
    .i32()
}
/// The format and prefix the texture path is built with (`%s%s`,
/// `Textures\`).
const PATH_FORMAT: u32 = 0x0101_996c;
/// The model loader global (`011c3b3c`).
const MODEL_LOADER: u32 = 0x011c_3b3c;
/// The camera pointer (`CaravanMenu::sp3DCamera`, Xbox PDB static name;
/// `011d91a8`).
const CAMERA_POINTER: u32 = 0x011d_91a8;

/// `CaravanMenu::enumFlags` (Xbox PDB enum).
const CAF_DISABLE_Y: u32 = 2;
const CAF_DISABLE_X: u32 = 0x10;
const CAF_DISABLE_LB: u32 = 0x20;
const CAF_DISABLE_RB: u32 = 0x40;
const CAF_DISABLE_LT: u32 = 0x80;
const CAF_DISABLE_RT: u32 = 0x100;
const CAF_SELECT_TRACK: u32 = 0x1000;
const CAF_DESTROY_TRACK: u32 = 0x2000;
const CAMERA_ANIM_MANAGER: u32 = 0x240;
const CAMERA_ANIMATIONS: u32 = 0x244;
const NEXT_PLAYER_CARD: u32 = 0xe40;
const NEXT_NPC_CARD: u32 = 0xe44;

/// `Interface::IsTopMenuID` of the menu's class (`this` slot +0x34).
fn is_top_menu(e: &mut Engine, this: Ptr<CaravanMenu>) -> bool {
    let class = e.vcall(this.addr(), 0x34, &args![]).u32();
    e.call(IS_TOP_MENU_ID, &args![class]).bool()
}

/// `0047a520(manager, name)` with the name as a stack `NiFixedString`
/// (made with `00438170`, released with `004381b0`).
fn sequence_by_name(e: &mut Engine, manager: u32, name: u32) -> u32 {
    e.with_stack(4, |e, fixed| {
        let slot = typed_call!(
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
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(fixed))
        );
        sequence
    })
}
/// `BSAudio::GetSoundHandleByName` (`this`, out handle, name, flags; RET 0xc).
const SOUND_HANDLE_BY_NAME: u32 = 0x00ad_7550;
/// `double` 150.0, added to an info rectangle's trait `0xfb1`.
const INFO_RECT_GROWTH: u32 = 0x0106_c948;
/// The won/lost games format (`%i/%i`).
const GAMES_FORMAT: u32 = 0x0107_14ec;
/// Sets a float trait from an unsigned integer (`this`, trait, value):
/// `00715c60`.
const SET_TRAIT_FROM_UNSIGNED: u32 = 0x0071_5c60;
/// The trait the meter is poked with (`_SetInCode`).
const SET_IN_CODE_TRAIT_NAME: u32 = 0x0107_0250;
/// A byte global `Create` clears (`011d9184`).
const CREATE_BYTE: u32 = 0x011d_9184;
/// `TESForm::GetFormByEditorID` (cdecl, one word), the help message's
/// editor ID (`HelpCaravanBetting`), `__RTDynamicCast` (cdecl, five words)
/// and its two type records.
const FORM_BY_EDITOR_ID: u32 = 0x0048_3a00;
const CAST_SOURCE_TYPE: u32 = 0x0118_3028;
const CAST_TARGET_TYPE: u32 = 0x0118_6130;
/// `TutorialMenu::Create` (cdecl, message, 0).
const TUTORIAL_MENU_CREATE: u32 = 0x007e_8890;
/// The money model paths (format, folder) of `PrepareAnteMenu`.
const MONEY_FOLDER: u32 = 0x0107_12b4;

/// More `CaravanMenu` offsets (Xbox PDB names).
const DECK_PARAM: u32 = 0x104;
const DIFF_LEVEL: u32 = 0x108;
const COIN_INDEX_TO_ANIM: u32 = 0x148;
const BILL_INDEX_TO_ANIM: u32 = 0x160;
const ANTE: u32 = 0xae8;
const TUTORIAL_INDEX: u32 = 0xe7c;

/// Plays the sound `name` (`BSAudio::GetSoundHandleByName` into a stack
/// handle with flags 0x121, `BSSoundHandle::Play`, then the handle's
/// release).
fn play_sound(e: &mut Engine, name: u32) {
    e.with_stack(0xc, |e, handle| {
        let audio = typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        )
        .into_ret()
        .u32();
        // 00740a6b: `00ad7550` takes three words (RET 0xc); the pushed 0 is the word of
        // `00ad8830` (RET 4).
        let sound = e
            .call(SOUND_HANDLE_BY_NAME, &args![audio, handle, name, 0x121u32])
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

/// Pokes `_Value`'s trait of tile `index` with 1.0 (`Tile::Poke`).
fn poke_value(e: &mut Engine, this: Ptr<CaravanMenu>, index: u32) {
    let value_trait = e.global::<u32>(UT_VALUE);
    let target = tile(e, this, index);
    typed_call!(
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

/// Sets the `_Value` trait of tile `index` from an integer.
fn set_value(e: &mut Engine, this: Ptr<CaravanMenu>, index: u32, value: u32) {
    let value_trait = e.global::<u32>(UT_VALUE);
    let target = tile(e, this, index);
    typed_call!(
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

/// Sets string trait `0xfc4` of tile `index` to setting `setting`'s text.
fn set_caption(e: &mut Engine, this: Ptr<CaravanMenu>, index: u32, setting: u32) {
    let text = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    let target = tile(e, this, index);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(target),
            crate::word_as(0xfc4u32),
            crate::word_as(text),
            crate::word_as(1u32)
        )
    );
}

/// The opponent's betting limit: its funds times `fBetPercentage` plus that
/// times the player's actor value 0x20 (clamped, `0066ef50`) over 100.0,
/// truncated; all read from the singleton.
fn opponent_limit(e: &mut Engine) -> i32 {
    let menu = me(e).addr();
    let funds = f64::from(e.mem.i32(menu + NPC_TOTAL_FUNDS));
    let base = x87_mul(funds, x87_m32(e.mem.u32(menu + BET_PERCENTAGE)));
    let menu = me(e).addr();
    let funds = f64::from(e.mem.i32(menu + NPC_TOTAL_FUNDS));
    let scale = x87_mul(funds, x87_m32(e.mem.u32(menu + BET_PERCENTAGE)));
    let player = e.global::<u32>(PLAYER);
    let skill = typed_call!(
        crate::forms::FAMILY,
        0x0066_ef50,
        crate::forms::actorvalue::actor_value_owner_get_clamped_actor_float_value(
            e,
            crate::word_as(player.wrapping_add(0xa4)),
            crate::word_as(0x20u32)
        )
    )
    .into_ret()
    .f64();
    let bonus = x87_mul(x87_div(skill, e.global::<f64>(HUNDRED_DOUBLE)), scale);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, x87_add(bonus, base))
    )
    .into_ret()
    .i32()
}
/// The sounds of a valid and an invalid track selection.
const TOGGLE_TRACK_SOUND: u32 = 0x0107_1728;

/// More `CaravanMenu` offsets (Xbox PDB names).
const TRACK_GRIDS: u32 = 0xe54;
/// The constructor and destructor of the `BSSimpleArray<int,1024>`
/// instance (`intlistbills`, `intlistcoins`, `jokerLocations`).
const INT_ARRAY_CONSTRUCT: u32 = 0x0069_4de0;
const INT_ARRAY_DESTRUCT: u32 = 0x0069_4e10;
const GAME_MENU_FOLDER_MODELS: [u32; 4] = [0x0107_113c, 0x0107_1124, 0x0107_1114, 0x0107_1100];
/// The track models (folder, track + 1, row + 1) of the player's and the
/// opponent's tracks.
const PLAYER_TRACK_FORMAT: u32 = 0x0107_10ec;
const NPC_TRACK_FORMAT: u32 = 0x0107_10d4;

/// More `CaravanMenu` offsets (Xbox PDB names).
const INACTIVE_DECK_GEOMETRY: u32 = 0x188;
const ACTIVE_DECK_GEOMETRY: u32 = 0x18c;
const INACTIVE_DECK_ANIM_MANAGER: u32 = 0x254;
const INACTIVE_DECK_ANIMATIONS: u32 = 0x258;
const ACTIVE_DECK_ANIM_MANAGER: u32 = 0x270;
const ACTIVE_DECK_ANIMATIONS: u32 = 0x274;
const HAND_ANIM_MANAGER: u32 = 0x28c;
const TRACK_ANIM_MANAGER: u32 = 0x304;
const TRACK_ANIMATIONS: u32 = 0x3ac;
const DECK_FACE_SHADERS: u32 = 0x8ec;
const JOKER_LOCATIONS: u32 = 0xa7c;

/// `ModelLoader`'s release of the model at `path` (`0045a5e0`).
fn release_model(e: &mut Engine, path: u32) {
    let loader = e.global::<u32>(MODEL_LOADER);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_a5e0,
        crate::cell_refs::tes_p2::fn_0045a5e0(e, crate::word_as(loader), crate::word_as(path))
    );
}

/// `008454f0(array, 1)` when the array has elements.
fn release_if_filled(e: &mut Engine, array: u32) {
    if array_size(e, array) > 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0084_54f0,
            crate::dispatch::refs::array_clear(e, crate::word_as(array), crate::word_as(1u32))
        );
    }
}

/// Culls `node` (`00450f90(node, 1)`) and updates it with a zeroed stack
/// update-data block (`0043d410`, then `00a59c60(node, block)`).
fn cull_and_update(e: &mut Engine, node: u32) {
    typed_call!(
        crate::scene::FAMILY,
        0x0045_0f90,
        crate::scene::trees::set_app_culled(e, crate::word_as(node), crate::word_as(1u32))
    );
    e.with_stack(0xc, |e, block| {
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(block),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(node), crate::word_as(block))
        );
    });
}

/// The active and inactive deck models and their animation names.
const ACTIVE_DECK_MODEL: u32 = 0x0107_121c;
const INACTIVE_DECK_MODEL: u32 = 0x0107_11e4;
/// `CaravanMenu::ItemSelectCallback`, the quantity menu's callback.
const ITEM_SELECT_CALLBACK: u32 = 0x0074_a090;
/// The sounds of `DoGamepad`.
const ADD_TO_TRACK_SOUND: u32 = 0x0107_1954;
const MENU_OK_SOUND: u32 = 0x0106_f380;
/// The objects culled when the player's deck runs out
/// (`Player-Deck_06_Back:0`, `Player-Deck_06:5` twice,
/// `Player-Deck_Back:0`, `Player-Deck_Back_Shadow:0`).
const EMPTY_DECK_OBJECTS: [u32; 5] = [
    0x0107_193c,
    0x0107_1928,
    0x0107_1928,
    0x0107_1914,
    0x0107_18f8,
];

/// `CaravanMenu::enumFlags` (Xbox PDB enum).
const CAF_AI: u32 = 0x4000;
const CAF_ISONTOP: u32 = 0x10000;
/// `CaravanMenu::CaravanState` values (Xbox PDB enum).
const CA_DECK_FLIP_ANIM: i32 = 7;
const CA_DECK_WIPE_ANIM: i32 = 0xa;
const CA_GAME_PLACECARD_ANIM: i32 = 0xd;
const CA_GAME_INTRO_DEAL_ANIM: i32 = 0xb;
const CA_GAME_DISCARDTRACK_ANIM: i32 = 0xf;

/// The results-menu test the gamepad cases share: in the results menu the
/// button counts as handled and closes the menu when it is on top.
fn results_close(e: &mut Engine, this: Ptr<CaravanMenu>, handled: &mut bool) {
    if e.get(this, CaravanMenu::eActiveMenu) == 3 {
        *handled = true;
        if is_top_menu(e, this) {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0073_ca50,
                crate::interface::caravan_menu::caravan_menu_close(e)
            );
        }
    }
}

/// Sets byte +0x98 of the deck meter's card (`_current_value`, truncated)
/// in `pDeckArray`.
fn mark_meter_card(e: &mut Engine, this: Ptr<CaravanMenu>, value: u32) {
    let trait_id = e.global::<u32>(UT_CURRENT_VALUE);
    let meter = tile(e, this, 0xf);
    let current = float_trait(e, meter, trait_id);
    let index = typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, current)
    )
    .into_ret()
    .u32();
    let card = array_element(e, this.addr() + DECK_ARRAY, index);
    typed_call!(
        crate::pathing::FAMILY,
        0x006e_2b50,
        crate::pathing::requests::set_cant_open_doors(
            e,
            crate::word_as(card),
            crate::word_as(value)
        )
    );
}

/// Shows `iCardsInDeck` on tile 8 (`Tile::Poke` 1.0, then the value).
fn show_cards_in_deck(e: &mut Engine, this: Ptr<CaravanMenu>) {
    poke_value(e, this, 8);
    let in_deck = e.get(this, CaravanMenu::iCardsInDeck);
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
}

/// Appends `value` to the array at `array` through a stack slot (the exe
/// passes the address of its local).
fn append_word(e: &mut Engine, array: u32, value: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        typed_call!(
            crate::ai::FAMILY,
            0x007c_b2e0,
            crate::ai::components::hitdata_update_array_reserve_slot(
                e,
                crate::word_as(array),
                crate::word_as(slot)
            )
        );
    });
}

/// The selected hand card (`pPlayerHand[iSelectedDeckCard]`), taken out of
/// the hand.
fn take_selected_hand_card(e: &mut Engine, this: Ptr<CaravanMenu>) -> u32 {
    let menu = this.addr();
    let deck_card = e.get(this, CaravanMenu::iSelectedDeckCard) as u32;
    let card = array_element(e, menu + PLAYER_HAND, deck_card);
    let deck_card = e.get(this, CaravanMenu::iSelectedDeckCard) as u32;
    typed_call!(
        crate::ai::FAMILY,
        0x006b_f8f0,
        crate::ai::methods::bs_simple_array_item_change_remove(
            e,
            crate::word_as(menu + PLAYER_HAND),
            crate::word_as(deck_card),
            crate::word_as(1u32)
        )
    );
    card
}

/// Replaces the selected hand card with the deck's `iNextPlayerCard`: the
/// next card is read, the hand card taken out, the next card appended to
/// the hand and removed from the deck. Answers the taken hand card.
fn draw_into_hand(e: &mut Engine, this: Ptr<CaravanMenu>) -> u32 {
    let menu = this.addr();
    let next_index = word_at(e, menu, NEXT_PLAYER_CARD);
    let next = array_element(e, menu + PLAYER_DECK, next_index);
    let card = take_selected_hand_card(e, this);
    append_word(e, menu + PLAYER_HAND, next);
    let next_index = word_at(e, menu, NEXT_PLAYER_CARD);
    typed_call!(
        crate::ai::FAMILY,
        0x006b_f8f0,
        crate::ai::methods::bs_simple_array_item_change_remove(
            e,
            crate::word_as(menu + PLAYER_DECK),
            crate::word_as(next_index),
            crate::word_as(1u32)
        )
    );
    card
}

/// Picks the next deck card (-1 for an empty deck, else random in the
/// deck) and refreshes the player's hand and deck textures (`0074d190`).
fn next_player_card(e: &mut Engine, this: Ptr<CaravanMenu>) {
    let menu = this.addr();
    if array_size(e, menu + PLAYER_DECK) == 0 {
        e.mem.set_i32(menu + NEXT_PLAYER_CARD, -1);
    } else {
        let size = array_size(e, menu + PLAYER_DECK);
        let next = typed_call!(
            crate::ai::FAMILY,
            0x0094_4460,
            crate::ai::operations::playercharacter_query_in_order(
                e,
                crate::word_as(0u32),
                crate::word_as(size)
            )
        )
        .into_ret()
        .u32();
        e.mem.set_u32(menu + NEXT_PLAYER_CARD, next);
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0074_d190,
        crate::interface::caravan_menu::fn_0074d190(e, crate::word_as(this), crate::word_as(1u8))
    );
}

/// `pCardTracks[iSelectedTrack][iSelectedRow]`.
fn selected_track_row(e: &Engine, this: Ptr<CaravanMenu>) -> u32 {
    let track = e.get(this, CaravanMenu::iSelectedTrack) as u32;
    let row = e.get(this, CaravanMenu::iSelectedRow) as u32;
    card_track(this.addr(), track, row)
}

/// Button 9 (A) of [`caravan_menu_do_gamepad`] after its flag test. Answers
/// true when the exe answers 1 at once (a track was discarded).
fn gamepad_accept(e: &mut Engine, this: Ptr<CaravanMenu>, handled: &mut bool) -> bool {
    let menu = this.addr();
    results_close(e, this, handled);
    match e.get(this, CaravanMenu::eActiveMenu) {
        0 => {
            let old = e.get(this, CaravanMenu::iPlayerAnte);
            let npc_ante = e.get(this, CaravanMenu::iNPCAnte);
            let funds = e.get(this, CaravanMenu::iTotalFunds);
            let ante = typed_call!(
                crate::forms::FAMILY,
                0x004a_8f20,
                crate::forms::methods::object_get_2(
                    e,
                    crate::word_as(npc_ante),
                    crate::word_as(funds)
                )
            )
            .into_ret()
            .i32();
            e.set(this, CaravanMenu::iPlayerAnte, ante);
            poke_value(e, this, 5);
            let ante = e.get(me(e), CaravanMenu::iPlayerAnte) as u32;
            set_value(e, this, 5, ante);
            *handled = true;
            let limit = opponent_limit(e);
            let change = e.get(this, CaravanMenu::iPlayerAnte).wrapping_sub(old);
            typed_call!(
                crate::interface::FAMILY,
                0x0074_a2c0,
                crate::interface::caravan_menu::caravan_menu_update_betting_ui(
                    e,
                    crate::word_as(this),
                    crate::word_as(limit),
                    crate::word_as(change)
                )
            );
            typed_call!(
                crate::interface::FAMILY,
                0x0074_9740,
                crate::interface::caravan_menu::caravan_menu_update_caravan_flags(
                    e,
                    crate::word_as(this)
                )
            );
            typed_call!(
                crate::interface::FAMILY,
                0x0074_9a40,
                crate::interface::caravan_menu::caravan_menu_update_tile_alpha(
                    e,
                    crate::word_as(this),
                    crate::word_as(-1i32)
                )
            );
        }
        1 => {
            let in_deck = e.get(this, CaravanMenu::iCardsInDeck).wrapping_add(1);
            e.set(this, CaravanMenu::iCardsInDeck, in_deck);
            show_cards_in_deck(e, this);
            mark_meter_card(e, this, 1);
            *handled = true;
            e.set(this, CaravanMenu::eGameState, CA_DECK_FLIP_ANIM);
        }
        2 => {
            if typed_call!(
                crate::interface::FAMILY,
                0x0074_0f10,
                crate::interface::caravan_menu::caravan_menu_has_flag(
                    e,
                    crate::word_as(this),
                    crate::word_as(CAF_TRACK_SETUP)
                )
            )
            .into_ret()
            .bool()
                && !typed_call!(
                    crate::interface::FAMILY,
                    0x0074_0f10,
                    crate::interface::caravan_menu::caravan_menu_has_flag(
                        e,
                        crate::word_as(this),
                        crate::word_as(CAF_SELECT_TRACK)
                    )
                )
                .into_ret()
                .bool()
            {
                e.set(this, CaravanMenu::iSelectedTrack, 0);
                e.set(this, CaravanMenu::iSelectedRow, 0);
                e.set(this, CaravanMenu::iSelectedColumn, 0);
                loop {
                    let track = e.get(this, CaravanMenu::iSelectedTrack) as u32;
                    if array_size(e, card_track(menu, track, 0)) == 0 {
                        break;
                    }
                    let track = e.get(this, CaravanMenu::iSelectedTrack);
                    e.set(this, CaravanMenu::iSelectedTrack, track.wrapping_add(1));
                }
                if e.get(this, CaravanMenu::iSelectedTrack) < 3 {
                    let track = e.get(this, CaravanMenu::iSelectedTrack);
                    let row = e.get(this, CaravanMenu::iSelectedRow);
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0074_e6d0,
                        crate::interface::caravan_menu::caravan_menu_select_track_card(
                            e,
                            crate::word_as(this),
                            crate::word_as(track),
                            crate::word_as(row)
                        )
                    );
                }
                typed_call!(
                    crate::interface::FAMILY,
                    0x0074_e480,
                    crate::interface::caravan_menu::caravan_menu_select_deck_card(
                        e,
                        crate::word_as(this),
                        crate::word_as(1u8)
                    )
                );
                play_sound(e, ADD_TO_TRACK_SOUND);
                typed_call!(
                    crate::interface::FAMILY,
                    0x0074_9a40,
                    crate::interface::caravan_menu::caravan_menu_update_tile_alpha(
                        e,
                        crate::word_as(this),
                        crate::word_as(-1i32)
                    )
                );
                typed_call!(
                    crate::interface::FAMILY,
                    0x0073_bab0,
                    crate::interface::caravan_menu::caravan_menu_set_flag(
                        e,
                        crate::word_as(this),
                        crate::word_as(CAF_SELECT_TRACK),
                        crate::word_as(1u8)
                    )
                );
                *handled = true;
            } else if !typed_call!(
                crate::interface::FAMILY,
                0x0074_0f10,
                crate::interface::caravan_menu::caravan_menu_has_flag(
                    e,
                    crate::word_as(this),
                    crate::word_as(CAF_SELECT_TRACK)
                )
            )
            .into_ret()
            .bool()
            {
                play_sound(e, ADD_TO_TRACK_SOUND);
                typed_call!(
                    crate::interface::FAMILY,
                    0x0073_bab0,
                    crate::interface::caravan_menu::caravan_menu_set_flag(
                        e,
                        crate::word_as(this),
                        crate::word_as(CAF_SELECT_TRACK),
                        crate::word_as(1u8)
                    )
                );
                e.set(this, CaravanMenu::iSelectedTrack, 0);
                e.set(this, CaravanMenu::iSelectedRow, 0);
                e.set(this, CaravanMenu::iSelectedColumn, 0);
                typed_call!(
                    crate::interface::FAMILY,
                    0x0074_f360,
                    crate::interface::caravan_menu::caravan_menu_handle_track_selection(
                        e,
                        crate::word_as(this),
                        crate::word_as(0i32),
                        crate::word_as(0i32)
                    )
                );
                *handled = true;
            } else if typed_call!(
                crate::interface::FAMILY,
                0x0074_0f10,
                crate::interface::caravan_menu::caravan_menu_has_flag(
                    e,
                    crate::word_as(this),
                    crate::word_as(CAF_DESTROY_TRACK)
                )
            )
            .into_ret()
            .bool()
            {
                let track = e.get(this, CaravanMenu::iSelectedTrack) as u32;
                typed_call!(
                    crate::interface::FAMILY,
                    0x0074_ed40,
                    crate::interface::caravan_menu::caravan_menu_deselect_whole_track(
                        e,
                        crate::word_as(this),
                        crate::word_as(track)
                    )
                );
                let track = e.get(this, CaravanMenu::iSelectedTrack) as u32;
                e.mem.set_u32(track_info(menu, track) + 8, 0);
                e.set(this, CaravanMenu::eGameState, CA_GAME_DISCARDTRACK_ANIM);
                return true;
            } else if typed_call!(
                crate::interface::FAMILY,
                0x0074_0f10,
                crate::interface::caravan_menu::caravan_menu_has_flag(
                    e,
                    crate::word_as(this),
                    crate::word_as(CAF_SELECT_TRACK)
                )
            )
            .into_ret()
            .bool()
            {
                if typed_call!(
                    crate::interface::FAMILY,
                    0x0074_0f10,
                    crate::interface::caravan_menu::caravan_menu_has_flag(
                        e,
                        crate::word_as(this),
                        crate::word_as(CAF_TRACK_SETUP)
                    )
                )
                .into_ret()
                .bool()
                {
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0073_bab0,
                        crate::interface::caravan_menu::caravan_menu_set_flag(
                            e,
                            crate::word_as(this),
                            crate::word_as(CAF_SELECT_TRACK),
                            crate::word_as(0u8)
                        )
                    );
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0074_edd0,
                        crate::interface::caravan_menu::caravan_menu_deselect_track_card(
                            e,
                            crate::word_as(this)
                        )
                    );
                    e.set(this, CaravanMenu::eGameState, CA_GAME_INTRO_DEAL_ANIM);
                    let card = take_selected_hand_card(e, this);
                    let row = selected_track_row(e, this);
                    append_word(e, row, card);
                } else {
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0073_bab0,
                        crate::interface::caravan_menu::caravan_menu_set_flag(
                            e,
                            crate::word_as(this),
                            crate::word_as(CAF_SELECT_TRACK),
                            crate::word_as(0u8)
                        )
                    );
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0074_edd0,
                        crate::interface::caravan_menu::caravan_menu_deselect_track_card(
                            e,
                            crate::word_as(this)
                        )
                    );
                    e.set(this, CaravanMenu::eGameState, CA_GAME_PLACECARD_ANIM);
                    if e.mem.i32(menu + NEXT_PLAYER_CARD) == -1 {
                        for name in EMPTY_DECK_OBJECTS {
                            let hand = word_at(e, menu, HAND_GEOMETRY);
                            let node = typed_call!(
                                crate::dispatch::FAMILY,
                                0x004a_ae30,
                                crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                                    e,
                                    crate::word_as(hand),
                                    crate::word_as(name)
                                )
                            )
                            .addr();
                            if node != 0 {
                                cull_and_update(e, node);
                            }
                        }
                    }
                    if e.mem.i32(menu + NEXT_PLAYER_CARD) != -1 {
                        let card = draw_into_hand(e, this);
                        let row = selected_track_row(e, this);
                        append_word(e, row, card);
                        next_player_card(e, this);
                    } else {
                        let card = take_selected_hand_card(e, this);
                        let row = selected_track_row(e, this);
                        append_word(e, row, card);
                    }
                }
                *handled = true;
            }
        }
        _ => {}
    }
    false
}

// Typed from 00747d30
/// `CaravanMenu::DoGamepad` (vtable slot +0x38, Xbox PDB). With the
/// controls disabled, a tutorial up or the menu not on top
/// (`CAF_ISONTOP`) it answers whether the state is
/// `CA_CAMERA_TO_RESULTS_ANIM`; during the AI's turn or any animation it
/// answers 0. Otherwise by button (each refused, answering 0, while its
/// disable flag is set; the results menu closes when on top for every
/// handled button):
/// - 9 (A): ante: bet up to the opponent's ante (at most the funds) and show
///   the pile; deck: add the meter's card to the deck; game: start the track
///   set-up selection, start selecting a track, discard the selected track
///   (answers at once), or place the selected hand card on the selected
///   track row (drawing the next deck card into the hand);
/// - 11 (X): ante: disable the controls and ask for an amount
///   (`QuantityMenu`, `ItemSelectCallback`) when there are funds left above
///   the bet; deck: take the meter's card out of the deck;
/// - 12 (Y): ante: go to the deck menu (with a bet, or when the opponent
///   bet nothing) and play `UIMenuOK`; deck: wipe with 30 cards or more;
/// - 15 (LB), 16 (RB): deck: handled; RB also deals a random caravan deck
///   (30 cards, or a random number from 30 up to all of them);
/// - 13 (LT): game, not selecting a track and with cards in the deck:
///   discard the selected hand card (state `0xc` while setting up, else
///   `0xe`), drawing the next card when there is one;
/// - 14 (RT): game, not selecting and not setting up: select the first
///   track for destroying;
/// - 5, 6, 17, 18: only the results test.
///
/// Then the tile alphas are updated. The float word is not read.
pub fn caravan_menu_do_gamepad(
    e: &mut Engine,
    this: Ptr<CaravanMenu>,
    button: i32,
    _unused_2: u32,
) -> bool {
    let menu = this.addr();
    let mut handled = false;
    if typed_call!(
        crate::interface::FAMILY,
        0x0074_0f10,
        crate::interface::caravan_menu::caravan_menu_has_flag(
            e,
            crate::word_as(this),
            crate::word_as(CAF_DISABLE_ALLCONTROLS)
        )
    )
    .into_ret()
    .bool()
        || e.get(this, CaravanMenu::bTutorial) != 0
        || !typed_call!(
            crate::interface::FAMILY,
            0x0074_0f10,
            crate::interface::caravan_menu::caravan_menu_has_flag(
                e,
                crate::word_as(this),
                crate::word_as(CAF_ISONTOP)
            )
        )
        .into_ret()
        .bool()
    {
        return e.get(this, CaravanMenu::eGameState) == 3;
    }
    if typed_call!(
        crate::interface::FAMILY,
        0x0074_0f10,
        crate::interface::caravan_menu::caravan_menu_has_flag(
            e,
            crate::word_as(this),
            crate::word_as(CAF_AI)
        )
    )
    .into_ret()
    .bool()
        || e.get(this, CaravanMenu::eGameState) != 0
    {
        return false;
    }
    match button {
        9 => {
            if typed_call!(
                crate::interface::FAMILY,
                0x0074_0f10,
                crate::interface::caravan_menu::caravan_menu_has_flag(
                    e,
                    crate::word_as(this),
                    crate::word_as(CAF_DISABLE_A)
                )
            )
            .into_ret()
            .bool()
            {
                return false;
            }
            if gamepad_accept(e, this, &mut handled) {
                return true;
            }
        }
        11 => {
            if typed_call!(
                crate::interface::FAMILY,
                0x0074_0f10,
                crate::interface::caravan_menu::caravan_menu_has_flag(
                    e,
                    crate::word_as(this),
                    crate::word_as(CAF_DISABLE_X)
                )
            )
            .into_ret()
            .bool()
            {
                return false;
            }
            results_close(e, this, &mut handled);
            match e.get(this, CaravanMenu::eActiveMenu) {
                0 => {
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0073_bab0,
                        crate::interface::caravan_menu::caravan_menu_set_flag(
                            e,
                            crate::word_as(this),
                            crate::word_as(CAF_DISABLE_ALLCONTROLS),
                            crate::word_as(1u8)
                        )
                    );
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0074_9740,
                        crate::interface::caravan_menu::caravan_menu_update_caravan_flags(
                            e,
                            crate::word_as(this)
                        )
                    );
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0074_9a40,
                        crate::interface::caravan_menu::caravan_menu_update_tile_alpha(
                            e,
                            crate::word_as(this),
                            crate::word_as(-1i32)
                        )
                    );
                    let left = e
                        .get(this, CaravanMenu::iTotalFunds)
                        .wrapping_sub(e.get(this, CaravanMenu::iPlayerAnte));
                    if left > 0 {
                        typed_call!(
                            crate::interface::FAMILY,
                            0x007a_ba00,
                            crate::interface::quantity_menu::quantity_menu_create(
                                e,
                                crate::word_as(left),
                                crate::word_as(ITEM_SELECT_CALLBACK),
                                crate::word_as(0x7fff_ffffu32)
                            )
                        );
                    }
                    handled = true;
                }
                1 => {
                    let in_deck = e.get(this, CaravanMenu::iCardsInDeck).wrapping_sub(1);
                    e.set(this, CaravanMenu::iCardsInDeck, in_deck);
                    show_cards_in_deck(e, this);
                    mark_meter_card(e, this, 0);
                    handled = true;
                    e.set(this, CaravanMenu::eGameState, CA_DECK_FLIP_ANIM);
                }
                _ => {}
            }
        }
        12 => {
            if typed_call!(
                crate::interface::FAMILY,
                0x0074_0f10,
                crate::interface::caravan_menu::caravan_menu_has_flag(
                    e,
                    crate::word_as(this),
                    crate::word_as(CAF_DISABLE_Y)
                )
            )
            .into_ret()
            .bool()
            {
                return false;
            }
            results_close(e, this, &mut handled);
            match e.get(this, CaravanMenu::eActiveMenu) {
                0 => {
                    if e.get(this, CaravanMenu::iPlayerAnte) > 0
                        || e.get(this, CaravanMenu::iNPCAnte) == 0
                    {
                        typed_call!(
                            crate::interface::FAMILY,
                            0x0073_d850,
                            crate::interface::caravan_menu::caravan_menu_prepare_deck_menu(
                                e,
                                crate::word_as(this)
                            )
                        );
                        play_sound(e, MENU_OK_SOUND);
                    }
                    handled = true;
                }
                1 => {
                    if e.get(this, CaravanMenu::iCardsInDeck) >= 0x1e {
                        e.set(this, CaravanMenu::eGameState, CA_DECK_WIPE_ANIM);
                    }
                    handled = true;
                }
                _ => {}
            }
        }
        15 => {
            results_close(e, this, &mut handled);
            if typed_call!(
                crate::interface::FAMILY,
                0x0074_0f10,
                crate::interface::caravan_menu::caravan_menu_has_flag(
                    e,
                    crate::word_as(this),
                    crate::word_as(CAF_DISABLE_LB)
                )
            )
            .into_ret()
            .bool()
            {
                return false;
            }
            if e.get(this, CaravanMenu::eActiveMenu) == 1 {
                handled = true;
            }
        }
        16 => {
            results_close(e, this, &mut handled);
            if typed_call!(
                crate::interface::FAMILY,
                0x0074_0f10,
                crate::interface::caravan_menu::caravan_menu_has_flag(
                    e,
                    crate::word_as(this),
                    crate::word_as(CAF_DISABLE_RB)
                )
            )
            .into_ret()
            .bool()
            {
                return false;
            }
            if e.get(this, CaravanMenu::eActiveMenu) == 1 {
                gamepad_random_deck(e, this);
                handled = true;
            }
        }
        13 => {
            results_close(e, this, &mut handled);
            if typed_call!(
                crate::interface::FAMILY,
                0x0074_0f10,
                crate::interface::caravan_menu::caravan_menu_has_flag(
                    e,
                    crate::word_as(this),
                    crate::word_as(CAF_DISABLE_LT)
                )
            )
            .into_ret()
            .bool()
            {
                return false;
            }
            let active = e.get(this, CaravanMenu::eActiveMenu);
            if active == 2
                && !typed_call!(
                    crate::interface::FAMILY,
                    0x0074_0f10,
                    crate::interface::caravan_menu::caravan_menu_has_flag(
                        e,
                        crate::word_as(this),
                        crate::word_as(CAF_SELECT_TRACK)
                    )
                )
                .into_ret()
                .bool()
                && array_size(e, menu + PLAYER_DECK) > 0
            {
                let state = if typed_call!(
                    crate::interface::FAMILY,
                    0x0074_0f10,
                    crate::interface::caravan_menu::caravan_menu_has_flag(
                        e,
                        crate::word_as(this),
                        crate::word_as(CAF_TRACK_SETUP)
                    )
                )
                .into_ret()
                .bool()
                {
                    0xc
                } else {
                    0xe
                };
                e.set(this, CaravanMenu::eGameState, state);
                if e.mem.i32(menu + NEXT_PLAYER_CARD) != -1 {
                    draw_into_hand(e, this);
                    next_player_card(e, this);
                } else {
                    take_selected_hand_card(e, this);
                }
            }
        }
        14 => {
            results_close(e, this, &mut handled);
            if typed_call!(
                crate::interface::FAMILY,
                0x0074_0f10,
                crate::interface::caravan_menu::caravan_menu_has_flag(
                    e,
                    crate::word_as(this),
                    crate::word_as(CAF_DISABLE_RT)
                )
            )
            .into_ret()
            .bool()
            {
                return false;
            }
            let active = e.get(this, CaravanMenu::eActiveMenu);
            if active == 2
                && !typed_call!(
                    crate::interface::FAMILY,
                    0x0074_0f10,
                    crate::interface::caravan_menu::caravan_menu_has_flag(
                        e,
                        crate::word_as(this),
                        crate::word_as(CAF_SELECT_TRACK)
                    )
                )
                .into_ret()
                .bool()
                && !typed_call!(
                    crate::interface::FAMILY,
                    0x0074_0f10,
                    crate::interface::caravan_menu::caravan_menu_has_flag(
                        e,
                        crate::word_as(this),
                        crate::word_as(CAF_TRACK_SETUP)
                    )
                )
                .into_ret()
                .bool()
            {
                typed_call!(
                    crate::interface::FAMILY,
                    0x0073_bab0,
                    crate::interface::caravan_menu::caravan_menu_set_flag(
                        e,
                        crate::word_as(this),
                        crate::word_as(CAF_DESTROY_TRACK),
                        crate::word_as(1u8)
                    )
                );
                typed_call!(
                    crate::interface::FAMILY,
                    0x0073_bab0,
                    crate::interface::caravan_menu::caravan_menu_set_flag(
                        e,
                        crate::word_as(this),
                        crate::word_as(CAF_SELECT_TRACK),
                        crate::word_as(1u8)
                    )
                );
                e.set(this, CaravanMenu::iSelectedTrack, 0);
                let track = e.get(this, CaravanMenu::iSelectedTrack) as u32;
                typed_call!(
                    crate::interface::FAMILY,
                    0x0074_ecb0,
                    crate::interface::caravan_menu::caravan_menu_select_whole_track(
                        e,
                        crate::word_as(this),
                        crate::word_as(track)
                    )
                );
            }
        }
        5 | 6 | 17 | 18 => results_close(e, this, &mut handled),
        _ => {}
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0074_9a40,
        crate::interface::caravan_menu::caravan_menu_update_tile_alpha(
            e,
            crate::word_as(this),
            crate::word_as(-1i32)
        )
    );
    handled
}

/// Button 16 (RB) in the deck menu: takes every card out of the caravan
/// deck (byte +0x98 cleared, `iCardsInDeck` 0) and puts back a random
/// choice: 30 draws (or a random number from 30 up to the card count when
/// there are more than 30) from a temporary `BSSimpleArray<int>` of the
/// indexes, each drawn index taken out and its card, unless already in,
/// added (`iCardsInDeck` counted). Then the count is shown, the flags and
/// alphas updated and the deck slots shown from the meter's card.
fn gamepad_random_deck(e: &mut Engine, this: Ptr<CaravanMenu>) {
    let menu = this.addr();
    e.with_stack(0x18, |e, frame| {
        let indexes = frame.addr();
        let counter = frame.addr() + 0x10;
        e.call(INT_ARRAY_CONSTRUCT, &args![indexes]);
        let count = array_size(e, menu + DECK_ARRAY) as i32;
        let mut index = 0i32;
        while index < count {
            e.mem.set_i32(counter, index);
            typed_call!(
                crate::ai::FAMILY,
                0x007c_b2e0,
                crate::ai::components::hitdata_update_array_reserve_slot(
                    e,
                    crate::word_as(indexes),
                    crate::word_as(counter)
                )
            );
            let card = array_element(e, menu + DECK_ARRAY, index as u32);
            typed_call!(
                crate::pathing::FAMILY,
                0x006e_2b50,
                crate::pathing::requests::set_cant_open_doors(
                    e,
                    crate::word_as(card),
                    crate::word_as(0u32)
                )
            );
            e.set(this, CaravanMenu::iCardsInDeck, 0);
            index += 1;
        }
        let draws = if count > 0x1e {
            typed_call!(
                crate::ai::FAMILY,
                0x0094_4460,
                crate::ai::operations::playercharacter_query_in_order(
                    e,
                    crate::word_as(0x1eu32),
                    crate::word_as(count)
                )
            )
            .into_ret()
            .i32()
        } else {
            0x1e
        };
        for _ in 0..draws.max(0) {
            let size = array_size(e, indexes);
            let pick = typed_call!(
                crate::ai::FAMILY,
                0x0094_4460,
                crate::ai::operations::playercharacter_query_in_order(
                    e,
                    crate::word_as(0u32),
                    crate::word_as(size)
                )
            )
            .into_ret()
            .u32();
            let drawn = array_element(e, indexes, pick);
            typed_call!(
                crate::ai::FAMILY,
                0x006b_f8f0,
                crate::ai::methods::bs_simple_array_item_change_remove(
                    e,
                    crate::word_as(indexes),
                    crate::word_as(pick),
                    crate::word_as(1u32)
                )
            );
            let card = array_element(e, menu + DECK_ARRAY, drawn);
            if typed_call!(
                crate::interface::FAMILY,
                0x0073_cb80,
                crate::interface::caravan_menu::fn_0073cb80(
                    e,
                    crate::word_as(Ptr::<()>::new(card))
                )
            )
            .into_ret()
            .u8()
                == 0
            {
                let in_deck = e.get(this, CaravanMenu::iCardsInDeck).wrapping_add(1);
                e.set(this, CaravanMenu::iCardsInDeck, in_deck);
                let card = array_element(e, menu + DECK_ARRAY, drawn);
                typed_call!(
                    crate::pathing::FAMILY,
                    0x006e_2b50,
                    crate::pathing::requests::set_cant_open_doors(
                        e,
                        crate::word_as(card),
                        crate::word_as(1u32)
                    )
                );
            }
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0084_54f0,
            crate::dispatch::refs::array_clear(e, crate::word_as(indexes), crate::word_as(1u32))
        );
        show_cards_in_deck(e, this);
        typed_call!(
            crate::interface::FAMILY,
            0x0074_9740,
            crate::interface::caravan_menu::caravan_menu_update_caravan_flags(
                e,
                crate::word_as(this)
            )
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0074_9a40,
            crate::interface::caravan_menu::caravan_menu_update_tile_alpha(
                e,
                crate::word_as(this),
                crate::word_as(-1i32)
            )
        );
        let trait_id = e.global::<u32>(UT_CURRENT_VALUE);
        let meter = tile(e, this, 0xf);
        let current = float_trait(e, meter, trait_id);
        let first = typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, current)
        )
        .into_ret()
        .i32();
        typed_call!(
            crate::interface::FAMILY,
            0x0074_b700,
            crate::interface::caravan_menu::caravan_menu_swap_deck_building_textures(
                e,
                crate::word_as(this),
                crate::word_as(first),
                crate::word_as(0u8)
            )
        );
        e.call(INT_ARRAY_DESTRUCT, &args![indexes]);
    });
}

/// The game models: the track grids (folder + number; player and
/// opponent), the cursors and the selection height of the cursors (`float`
/// at `0102caf8`).
const PLAYER_GRID_FORMAT: u32 = 0x0107_1670;
const NPC_GRID_FORMAT: u32 = 0x0107_165c;
const CURSOR_ADD_MODEL_FORMAT: u32 = 0x0107_1648;
const CURSOR_REMOVE_MODEL_FORMAT: u32 = 0x0107_1634;
const CURSOR_START_HEIGHT: u32 = 0x0102_caf8;
/// The hand animation names (six per hand) and the start animation names
/// (eight per hand).
const HAND_SEQUENCES: [u32; 6] = [
    0x0107_1624,
    0x0107_1614,
    0x0107_1604,
    0x0107_15f4,
    0x0107_15e4,
    0x0107_15d4,
];
const START_SEQUENCES: [u32; 8] = [
    0x0107_15c4,
    0x0107_15b4,
    0x0107_15a4,
    0x0107_1594,
    0x0107_1584,
    0x0107_1574,
    0x0107_1564,
    0x0107_1554,
];
/// The track animation names with their offsets in a track row's eight
/// sequences.
const TRACK_SEQUENCES: [(u32, u32); 8] = [
    (0x0107_1548, 0),
    (0x0107_153c, 8),
    (0x0107_1530, 0x10),
    (0x0107_1524, 0x18),
    (0x0107_1518, 4),
    (0x0107_150c, 0xc),
    (0x0107_1500, 0x14),
    (0x0107_14f4, 0x1c),
];
/// The game menu's info rectangle, its button setting and its captions.
const GAME_INFO_RECT: u32 = 0x0107_14dc;
const GAME_BUTTON_SETTING: u32 = 0x011d_1fec;
const GAME_CAPTIONS: [(u32, u32); 7] = [
    (44, 0x011d_2964),
    (45, 0x011d_24b4),
    (46, 0x011d_41f8),
    (19, 0x011d_4204),
    (20, 0x011d_4d80),
    (21, 0x011d_4198),
    (22, 0x011d_29f4),
];
/// `CaravanMenu::CaravanState::CA_CAMERA_TO_GAME_ANIM` (Xbox PDB enum).
const CA_CAMERA_TO_GAME_ANIM: i32 = 2;
/// More `CaravanMenu` offsets (Xbox PDB names).
const HAND_ANIMATIONS: u32 = 0x294;
const START_ANIMATIONS_OFFSET: u32 = 0x2c4;

/// Loads the model at the path formatted from `words` (`00406d00` into a
/// 0x104-byte stack buffer, then `ModelLoader::LoadFile(.., 0, 1, 0, 0,
/// 0)`).
fn load_formatted_model(e: &mut Engine, words: &[u32]) -> u32 {
    e.with_stack(0x104, |e, buffer| {
        let mut call = vec![buffer.addr(), 0x104];
        call.extend_from_slice(words);
        e.call(PRINT_BOUNDED, &call);
        let loader = e.global::<u32>(MODEL_LOADER);
        typed_call!(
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
        )
        .addr()
    })
}

/// Attaches the object at `offset` to the money root (slot +0xdc, flag 1).
fn attach_to_root(e: &mut Engine, menu: u32, offset: u32) {
    let root = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, MONEY_ROOT));
    let child = word_at(e, menu, offset);
    e.vcall(root, 0xdc, &args![child, 1u32]);
}

/// Detaches the money root's last child (slot +0xf0 with the child count
/// less one).
fn detach_last_child(e: &mut Engine) {
    let root = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, MONEY_ROOT));
    let root_again = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, MONEY_ROOT));
    let count = typed_call!(
        crate::dispatch::FAMILY,
        0x0045_3470,
        crate::dispatch::scene::esize_of_children(e, crate::word_as(root_again))
    )
    .into_ret()
    .u32();
    e.vcall(root, 0xf0, &args![count.wrapping_sub(1)]);
}

// Typed from 0073ea90
/// `CaravanMenu::PrepareGameMenu` (Xbox PDB): saves the deck building
/// (the player's two card lists emptied and refilled from `pDeckArray`, the
/// caravan-deck cards also appended to `pPlayerDeck`), fills `pNPCDeck`
/// from the deck parameter's list, deals eight random cards to each hand,
/// picks each side's next card, clears `pDeckArray`, the face shaders and
/// the deck managers and sequences, detaches the deck models and releases
/// them, loads and attaches the 42 track row models, the six track grids
/// (culled), the two cursors (moved to the height at `0102caf8`) and the
/// two hands, keeps the hand and track controller managers with their
/// sequences (the track rows' first four pairs set to cycle type 2 through
/// `007408d0`, their card arrays released), updates the root, resets and
/// updates the six track values, starts the track set-up
/// (`CAF_TRACK_SETUP`), shows both hands, clears the selection, sets the
/// flags (cleared, then `CAF_AI` and `CAF_DISABLE_ALLCONTROLS`), shows the
/// pot (twice `iAnte`), the net winnings, the won/lost games, the six
/// track totals (0) and the deck sizes, makes the game menu active (state
/// `CA_CAMERA_TO_GAME_ANIM`), grows the info rectangle, sets the captions,
/// shows only the game tile set and updates the flags.
pub fn caravan_menu_prepare_game_menu(e: &mut Engine, this: Ptr<CaravanMenu>) {
    let menu = this.addr();
    let player = e.global::<u32>(PLAYER);
    let second = typed_call!(
        crate::interface::FAMILY,
        0x0073_cbc0,
        crate::interface::caravan_menu::fn_0073cbc0(e, crate::word_as(Ptr::<()>::new(player)))
    )
    .into_ret()
    .u32();
    let player = e.global::<u32>(PLAYER);
    let first = typed_call!(
        crate::interface::FAMILY,
        0x0073_cba0,
        crate::interface::caravan_menu::fn_0073cba0(e, crate::word_as(Ptr::<()>::new(player)))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(second))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(first))
    );
    let mut index = 0u32;
    while index < array_size(e, menu + DECK_ARRAY) {
        let card = array_element(e, menu + DECK_ARRAY, index);
        if typed_call!(
            crate::interface::FAMILY,
            0x0073_cb80,
            crate::interface::caravan_menu::fn_0073cb80(e, crate::word_as(Ptr::<()>::new(card)))
        )
        .into_ret()
        .u8()
            != 0
        {
            let slot = array_slot(e, menu + DECK_ARRAY, index);
            typed_call!(
                crate::forms::FAMILY,
                0x005a_e3d0,
                crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                    e,
                    crate::word_as(second),
                    crate::word_as(slot)
                )
            );
            let slot = array_slot(e, menu + DECK_ARRAY, index);
            typed_call!(
                crate::ai::FAMILY,
                0x007c_b2e0,
                crate::ai::components::hitdata_update_array_reserve_slot(
                    e,
                    crate::word_as(menu + PLAYER_DECK),
                    crate::word_as(slot)
                )
            );
        } else {
            let slot = array_slot(e, menu + DECK_ARRAY, index);
            typed_call!(
                crate::forms::FAMILY,
                0x005a_e3d0,
                crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                    e,
                    crate::word_as(first),
                    crate::word_as(slot)
                )
            );
        }
        index += 1;
    }
    loop {
        let node = word_at(e, menu, DECK_PARAM);
        if node == 0 {
            break;
        }
        let data = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(data) == 0 {
            break;
        }
        let node = word_at(e, menu, DECK_PARAM);
        let data = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        typed_call!(
            crate::ai::FAMILY,
            0x007c_b2e0,
            crate::ai::components::hitdata_update_array_reserve_slot(
                e,
                crate::word_as(menu + NPC_DECK),
                crate::word_as(data)
            )
        );
        let node = word_at(e, menu, DECK_PARAM);
        let next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        e.mem.set_u32(menu + DECK_PARAM, next);
    }
    for _ in 0..8 {
        for (deck, hand) in [(PLAYER_DECK, PLAYER_HAND), (NPC_DECK, NPC_HAND)] {
            let size = array_size(e, menu + deck);
            let pick = typed_call!(
                crate::ai::FAMILY,
                0x0094_4460,
                crate::ai::operations::playercharacter_query_in_order(
                    e,
                    crate::word_as(0u32),
                    crate::word_as(size)
                )
            )
            .into_ret()
            .u32();
            let slot = array_slot(e, menu + deck, pick);
            typed_call!(
                crate::ai::FAMILY,
                0x007c_b2e0,
                crate::ai::components::hitdata_update_array_reserve_slot(
                    e,
                    crate::word_as(menu + hand),
                    crate::word_as(slot)
                )
            );
            typed_call!(
                crate::ai::FAMILY,
                0x009a_4320,
                crate::ai::methods::bs_simple_array_body_part_move_items(
                    e,
                    crate::word_as(menu + deck),
                    crate::word_as(pick),
                    crate::word_as(1u32)
                )
            );
        }
    }
    for (deck, next) in [(PLAYER_DECK, NEXT_PLAYER_CARD), (NPC_DECK, NEXT_NPC_CARD)] {
        let size = array_size(e, menu + deck);
        let pick = typed_call!(
            crate::ai::FAMILY,
            0x0094_4460,
            crate::ai::operations::playercharacter_query_in_order(
                e,
                crate::word_as(0u32),
                crate::word_as(size)
            )
        )
        .into_ret()
        .u32();
        e.mem.set_u32(menu + next, pick);
    }
    e.mem.set_u32(menu + DECK_PARAM, 0);
    release_if_filled(e, menu + DECK_ARRAY);
    for index in 0..0x60 {
        e.mem.set_u32(menu + DECK_FACE_SHADERS + 4 * index, 0);
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(
            e,
            crate::word_as(menu + DECK_ARRAY),
            crate::word_as(1u32)
        )
    );
    e.mem.set_u32(menu + INACTIVE_DECK_ANIM_MANAGER, 0);
    e.mem.set_u32(menu + ACTIVE_DECK_ANIM_MANAGER, 0);
    for index in 0..6 {
        e.mem
            .set_u32(menu + INACTIVE_DECK_ANIMATIONS + 4 * index, 0);
        e.mem.set_u32(menu + ACTIVE_DECK_ANIMATIONS + 4 * index, 0);
    }
    for index in 0..0x60 {
        e.mem.set_u32(menu + DECK_FACE_SHADERS + 4 * index, 0);
    }
    detach_last_child(e);
    detach_last_child(e);
    release_model(e, ACTIVE_DECK_MODEL);
    release_model(e, INACTIVE_DECK_MODEL);
    e.mem.set_u32(menu + INACTIVE_DECK_GEOMETRY, 0);
    e.mem.set_u32(menu + ACTIVE_DECK_GEOMETRY, 0);
    for track in 0..3u32 {
        for row in 0..7u32 {
            for (format, side) in [(PLAYER_TRACK_FORMAT, track), (NPC_TRACK_FORMAT, track + 3)] {
                let model = load_formatted_model(e, &[format, MONEY_FOLDER, track + 1, row + 1]);
                let offset = TRACK_GEOMETRY + side * 0x1c + row * 4;
                e.mem.set_u32(menu + offset, model);
                attach_to_root(e, menu, offset);
            }
        }
    }
    for grid in 0..3u32 {
        let model = load_formatted_model(e, &[PLAYER_GRID_FORMAT, MONEY_FOLDER, grid + 1]);
        e.mem.set_u32(menu + TRACK_GRIDS + 4 * grid, model);
        let model = load_formatted_model(e, &[NPC_GRID_FORMAT, MONEY_FOLDER, grid + 1]);
        e.mem.set_u32(menu + TRACK_GRIDS + 0xc + 4 * grid, model);
    }
    for (format, cursor) in [
        (CURSOR_ADD_MODEL_FORMAT, CURSORS),
        (CURSOR_REMOVE_MODEL_FORMAT, CURSORS + 4),
    ] {
        let model = load_formatted_model(e, &[format, MONEY_FOLDER]);
        e.mem.set_u32(menu + cursor, model);
        attach_to_root(e, menu, cursor);
    }
    for (name, hand) in [
        (GAME_MENU_FOLDER_MODELS[2], HAND_GEOMETRY),
        (GAME_MENU_FOLDER_MODELS[3], HAND_GEOMETRY + 4),
    ] {
        let model = load_formatted_model(e, &[PATH_FORMAT, MONEY_FOLDER, name]);
        e.mem.set_u32(menu + hand, model);
    }
    attach_to_root(e, menu, HAND_GEOMETRY);
    attach_to_root(e, menu, HAND_GEOMETRY + 4);
    for grid in 0..6 {
        let object = word_at(e, menu, TRACK_GRIDS + 4 * grid);
        typed_call!(
            crate::scene::FAMILY,
            0x0045_0f90,
            crate::scene::trees::set_app_culled(e, crate::word_as(object), crate::word_as(1u32))
        );
        let object = word_at(e, menu, TRACK_GRIDS + 4 * grid);
        update_object(e, object);
    }
    for cursor in [CURSORS, CURSORS + 4] {
        let object = word_at(e, menu, cursor);
        update_object(e, object);
    }
    for cursor in [CURSORS, CURSORS + 4] {
        let height = x87_quiet_bits(e.global::<u32>(CURSOR_START_HEIGHT));
        let object = word_at(e, menu, cursor);
        set_translate(e, object, height);
    }
    for cursor in [CURSORS, CURSORS + 4] {
        let object = word_at(e, menu, cursor);
        update_object(e, object);
    }
    for hand in 0..2u32 {
        let model = word_at(e, menu, HAND_GEOMETRY + 4 * hand);
        let manager = typed_call!(
            crate::scene::FAMILY,
            0x00a5_c570,
            crate::scene::passes::get_controller(
                e,
                crate::word_as(model),
                crate::word_as(CONTROLLER_MANAGER_RTTI)
            )
        )
        .addr();
        if manager == 0 {
            continue;
        }
        let manager_offset = HAND_ANIM_MANAGER + 4 * hand;
        e.mem.set_u32(menu + manager_offset, manager);
        for (index, name) in HAND_SEQUENCES.into_iter().enumerate() {
            let manager = word_at(e, menu, manager_offset);
            let sequence = sequence_by_name(e, manager, name);
            let offset = HAND_ANIMATIONS + hand * 0x18 + 4 * index as u32;
            e.mem.set_u32(menu + offset, sequence);
        }
        for (index, name) in START_SEQUENCES.into_iter().enumerate() {
            let manager = word_at(e, menu, manager_offset);
            let sequence = sequence_by_name(e, manager, name);
            let offset = START_ANIMATIONS_OFFSET + (hand << 5) + 4 * index as u32;
            e.mem.set_u32(menu + offset, sequence);
        }
        let manager = word_at(e, menu, manager_offset);
        typed_call!(
            crate::animation::FAMILY,
            0x0048_fef0,
            crate::animation::anim_object::deactivate_all(
                e,
                crate::word_as(manager),
                crate::word_as(0u32)
            )
        );
        let model = word_at(e, menu, HAND_GEOMETRY + 4 * hand);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_d2d0,
            crate::nimain::time_controller::start_animations(e, crate::word_as(model))
        );
    }
    for track in 0..6u32 {
        for row in 0..7u32 {
            let model = track_geometry(e, menu, track, row);
            let manager = typed_call!(
                crate::scene::FAMILY,
                0x00a5_c570,
                crate::scene::passes::get_controller(
                    e,
                    crate::word_as(model),
                    crate::word_as(CONTROLLER_MANAGER_RTTI)
                )
            )
            .addr();
            if manager == 0 {
                continue;
            }
            let manager_offset = TRACK_ANIM_MANAGER + track * 0x1c + row * 4;
            e.mem.set_u32(menu + manager_offset, manager);
            let sequences = menu + TRACK_ANIMATIONS + track * 0xe0 + (row << 5);
            for (name, offset) in TRACK_SEQUENCES {
                let manager = word_at(e, menu, manager_offset);
                let sequence = sequence_by_name(e, manager, name);
                e.mem.set_u32(sequences + offset, sequence);
            }
            let manager = word_at(e, menu, manager_offset);
            typed_call!(
                crate::animation::FAMILY,
                0x0048_fef0,
                crate::animation::anim_object::deactivate_all(
                    e,
                    crate::word_as(manager),
                    crate::word_as(0u32)
                )
            );
            for pair in 0..4u32 {
                let sequence = e.mem.u32(sequences + pair * 8);
                typed_call!(
                    crate::interface::FAMILY,
                    0x0074_08d0,
                    crate::interface::caravan_menu::fn_007408d0(
                        e,
                        crate::word_as(Ptr::<()>::new(sequence)),
                        crate::word_as(2i32)
                    )
                );
                let sequence = e.mem.u32(sequences + pair * 8 + 4);
                typed_call!(
                    crate::interface::FAMILY,
                    0x0074_08d0,
                    crate::interface::caravan_menu::fn_007408d0(
                        e,
                        crate::word_as(Ptr::<()>::new(sequence)),
                        crate::word_as(2i32)
                    )
                );
            }
            let model = track_geometry(e, menu, track, row);
            typed_call!(
                crate::nimain::FAMILY,
                0x00a6_d2d0,
                crate::nimain::time_controller::start_animations(e, crate::word_as(model))
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0084_54f0,
                crate::dispatch::refs::array_clear(
                    e,
                    crate::word_as(card_track(menu, track, row)),
                    crate::word_as(1u32)
                )
            );
        }
    }
    e.with_stack(0xc, |e, block| {
        let data = typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(block),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        let root = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, MONEY_ROOT));
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(root), crate::word_as(data))
        );
    });
    for track in 0..6u32 {
        let info = track_info(menu, track);
        e.mem.set_u32(info + 8, 0);
        e.mem.set_u32(info + 4, 5);
        e.mem.set_u32(info, 0);
        typed_call!(
            crate::interface::FAMILY,
            0x0074_ee70,
            crate::interface::caravan_menu::caravan_menu_update_track_value(
                e,
                crate::word_as(this),
                crate::word_as(track)
            )
        );
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0073_bab0,
        crate::interface::caravan_menu::caravan_menu_set_flag(
            e,
            crate::word_as(this),
            crate::word_as(CAF_TRACK_SETUP),
            crate::word_as(1u8)
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0074_d730,
        crate::interface::caravan_menu::caravan_menu_update_game_hand_textures(
            e,
            crate::word_as(this),
            crate::word_as(1u8),
            crate::word_as(1u32)
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0074_d730,
        crate::interface::caravan_menu::caravan_menu_update_game_hand_textures(
            e,
            crate::word_as(this),
            crate::word_as(0u8),
            crate::word_as(1u32)
        )
    );
    e.mem.set_u32(menu + SELECTED_CARD, 0);
    e.mem.set_u32(menu + SELECTED_OBJECT, 0);
    e.mem.set_u32(menu + SELECTED_SHADOW, 0);
    typed_call!(
        crate::interface::FAMILY,
        0x0073_bb10,
        crate::interface::caravan_menu::caravan_menu_clear_flags(e, crate::word_as(this))
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0073_bab0,
        crate::interface::caravan_menu::caravan_menu_set_flag(
            e,
            crate::word_as(this),
            crate::word_as(CAF_AI),
            crate::word_as(1u8)
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0073_bab0,
        crate::interface::caravan_menu::caravan_menu_set_flag(
            e,
            crate::word_as(this),
            crate::word_as(CAF_DISABLE_ALLCONTROLS),
            crate::word_as(1u8)
        )
    );
    e.with_stack(0x104, |e, buffer| {
        let lost = typed_call!(
            crate::interface::FAMILY,
            0x0074_0960,
            crate::interface::caravan_menu::fn_00740960(
                e,
                crate::word_as(Ptr::<()>::new(e.global::<u32>(PLAYER)))
            )
        )
        .into_ret()
        .u32();
        let won = typed_call!(
            crate::interface::FAMILY,
            0x0074_0940,
            crate::interface::caravan_menu::fn_00740940(
                e,
                crate::word_as(Ptr::<()>::new(e.global::<u32>(PLAYER)))
            )
        )
        .into_ret()
        .u32();
        e.call(
            PRINT_BOUNDED,
            &args![buffer, 0x104u32, GAMES_FORMAT, won, lost],
        );
        poke_value(e, this, 16);
        let pot = e.mem.u32(menu + ANTE).wrapping_shl(1);
        set_value(e, this, 16, pot);
        poke_value(e, this, 17);
        let winnings = typed_call!(
            crate::interface::FAMILY,
            0x0074_0900,
            crate::interface::caravan_menu::fn_00740900(
                e,
                crate::word_as(Ptr::<()>::new(e.global::<u32>(PLAYER)))
            )
        )
        .into_ret()
        .u32();
        let losses = typed_call!(
            crate::interface::FAMILY,
            0x0074_0920,
            crate::interface::caravan_menu::fn_00740920(
                e,
                crate::word_as(Ptr::<()>::new(e.global::<u32>(PLAYER)))
            )
        )
        .into_ret()
        .u32();
        set_value(e, this, 17, winnings.wrapping_sub(losses));
        poke_value(e, this, 18);
        let value_trait = e.global::<u32>(UT_VALUE);
        let target = tile(e, this, 18);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(target),
                crate::word_as(value_trait),
                crate::word_as(buffer),
                crate::word_as(1u32)
            )
        );
    });
    for index in [26u32, 27, 28, 23, 24, 25] {
        poke_value(e, this, index);
        set_value(e, this, index, 0);
    }
    for (index, deck) in [(29u32, PLAYER_DECK), (30, NPC_DECK)] {
        poke_value(e, this, index);
        let size = array_size(e, menu + deck);
        let value_trait = e.global::<u32>(UT_VALUE);
        let target = tile(e, this, index);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_5c60,
            crate::interface::interface_manager::fn_00715c60(
                e,
                crate::word_as(target),
                crate::word_as(value_trait),
                crate::word_as(size)
            )
        );
    }
    e.set(this, CaravanMenu::eActiveMenu, 2);
    e.set(this, CaravanMenu::eGameState, CA_CAMERA_TO_GAME_ANIM);
    let game_tiles = tile(e, this, 2);
    let child = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3da0,
        crate::dispatch::tile::child_by_name(
            e,
            crate::word_as(game_tiles),
            crate::word_as(GAME_INFO_RECT)
        )
    )
    .addr();
    if child != 0 {
        let value = float_trait(e, child, 0xfb1);
        let value = x87_store32(x87_add(value, e.global::<f64>(INFO_RECT_GROWTH)));
        set_float_bits(e, child, 0xfb1, x87_quiet_bits(value));
        let width = float_trait(e, child, 0xfa1);
        let width = x87_store32(x87_sub(width, e.global::<f64>(INFO_RECT_GROWTH)));
        set_float_bits(e, child, 0xfa1, x87_quiet_bits(width));
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_7530,
            crate::dispatch::tile_graph::add_needs_update(
                e,
                crate::word_as(child),
                crate::word_as(0x11u32)
            )
        );
    }
    set_caption(e, this, 22, GAME_BUTTON_SETTING);
    for (index, visible) in [(0u32, 0u32), (1, 0), (2, 1), (3, 0)] {
        let target = tile(e, this, index);
        typed_call!(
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
    for (index, setting) in GAME_CAPTIONS {
        set_caption(e, this, index, setting);
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0074_9740,
        crate::interface::caravan_menu::caravan_menu_update_caravan_flags(e, crate::word_as(this))
    );
}

/// The `CaravanAIPackage` setters the opponent's move code uses (`this`,
/// value): `iTrack` (+0xc), `iRow` (+0x10), `iDeckCard` (+0x14),
/// `iPriority` (+0x18) and `iActionType` (+8).
const PACKAGE_SET_TRACK: u32 = 0x0041_fd00;
const PACKAGE_SET_ROW: u32 = 0x0043_7730;
const PACKAGE_SET_DECK_CARD: u32 = 0x0060_0ab0;
const PACKAGE_SET_PRIORITY: u32 = 0x0098_4f60;
const PACKAGE_SET_ACTION: u32 = 0x0040_3550;
/// The package compare function the candidates are sorted with.
const PACKAGE_COMPARE: u32 = 0x0073_b6e0;

/// `CaravanAIPackage::ActionType` (Xbox PDB enum).
const BUILDTRACK: u32 = 0;
const SHIFTDDIRECTION: u32 = 1;
const SAVETRACK: u32 = 2;
const USEJOKER: u32 = 3;
const SETUPTRACK: u32 = 4;
const DESTROYTRACK: u32 = 5;
const DISCARDCARD: u32 = 6;
const DESTROYPLAYER: u32 = 7;

/// The state of the opponent's move search: the candidate array and the
/// stack slot holding the package being filled.
struct MoveSearch {
    candidates: u32,
    slot: u32,
}

/// The value of the opponent's hand card `index` (`pNPCHand`, word +0xb4).
fn npc_card(e: &mut Engine, this: Ptr<CaravanMenu>, index: u32) -> i32 {
    card_b4(e, this.addr() + NPC_HAND, index) as i32
}

/// `trackInfo[track].iValue`.
fn track_total(e: &Engine, this: Ptr<CaravanMenu>, track: u32) -> i32 {
    e.mem.i32(track_info(this.addr(), track) + 8)
}

/// The first row of a track without cards (7 when all have cards).
fn first_empty_row(e: &mut Engine, this: Ptr<CaravanMenu>, track: u32) -> u32 {
    let mut row = 0u32;
    while row < 7 && array_size(e, card_track(this.addr(), track, row)) != 0 {
        row += 1;
    }
    row
}

/// The opponent's track-setup move (`CAF_TRACK_SETUP`): which hand card to
/// lay (`iDeckCard`) or discard (`DISCARDCARD`), by the AI level.
fn setup_move(e: &mut Engine, this: Ptr<CaravanMenu>, package: u32) {
    let menu = this.addr();
    let hand = menu + NPC_HAND;
    let level = e.mem.i32(menu + DIFF_LEVEL);
    let set = |e: &mut Engine, setter: u32, value: u32| {
        e.call(setter, &args![package, value]);
    };
    // A discard of the highest face card: a joker at once, else the first
    // face card, replaced by a later one while the kept one is a jack, or
    // a king and the later one no jack.
    let discard_face = |e: &mut Engine| {
        let mut kept = 0i32;
        let mut index = 0u32;
        while index < array_size(e, hand) {
            if npc_card(e, this, index) > 10 {
                if npc_card(e, this, index) == 0xf {
                    set(e, PACKAGE_SET_DECK_CARD, index);
                    return;
                }
                let replaces = match kept {
                    0 | 0xc => true,
                    0xe => npc_card(e, this, index) != 0xc,
                    _ => false,
                };
                if replaces {
                    set(e, PACKAGE_SET_DECK_CARD, index);
                    kept = npc_card(e, this, index);
                }
            }
            index += 1;
        }
    };
    set(e, PACKAGE_SET_ACTION, SETUPTRACK);
    if level < 1 {
        let mut numbers = 0u32;
        let mut face = 0u32;
        let mut number = 0u32;
        let mut index = 0u32;
        while index < array_size(e, hand) {
            if npc_card(e, this, index) <= 10 {
                numbers += 1;
                number = index;
            } else {
                face = index;
            }
            index += 1;
        }
        if array_size(e, hand).wrapping_sub(numbers) > 5 {
            set(e, PACKAGE_SET_ACTION, DISCARDCARD);
            set(e, PACKAGE_SET_DECK_CARD, face);
        } else {
            set(e, PACKAGE_SET_DECK_CARD, number);
        }
    } else if level < 3 {
        let mut middle = 0u32;
        let mut small = 0u32;
        let mut index = 0u32;
        while index < array_size(e, hand) {
            let value = npc_card(e, this, index);
            if value > 5 && npc_card(e, this, index) <= 10 {
                middle += 1;
            } else if npc_card(e, this, index) < 4 {
                small += 1;
            }
            index += 1;
        }
        if array_size(e, hand).wrapping_sub(small).wrapping_sub(middle) > 5 {
            set(e, PACKAGE_SET_ACTION, DISCARDCARD);
            discard_face(e);
        } else {
            let mut index = 0u32;
            while index < array_size(e, hand) {
                if middle > small {
                    if npc_card(e, this, index) > 5 && npc_card(e, this, index) <= 10 {
                        set(e, PACKAGE_SET_DECK_CARD, index);
                        break;
                    }
                } else if small != 0 && npc_card(e, this, index) < 4 {
                    set(e, PACKAGE_SET_DECK_CARD, index);
                    break;
                }
                index += 1;
            }
        }
    } else {
        let mut numbers = 0u32;
        let mut index = 0u32;
        while index < array_size(e, hand) {
            if npc_card(e, this, index) <= 10 {
                numbers += 1;
            }
            index += 1;
        }
        if array_size(e, hand).wrapping_sub(numbers) > 5 {
            set(e, PACKAGE_SET_ACTION, DISCARDCARD);
            discard_face(e);
        } else {
            let first = npc_card(e, this, 0).wrapping_sub(6);
            let mut closest = typed_call!(
                crate::dispatch::FAMILY,
                0x00ec_7d40,
                crate::dispatch::methods::object_get_2(e, crate::word_as(first))
            )
            .into_ret()
            .i32();
            set(e, PACKAGE_SET_DECK_CARD, 0);
            let mut index = 0u32;
            while index < array_size(e, hand) {
                let value = npc_card(e, this, index).wrapping_sub(6);
                if typed_call!(
                    crate::dispatch::FAMILY,
                    0x00ec_7d40,
                    crate::dispatch::methods::object_get_2(e, crate::word_as(value))
                )
                .into_ret()
                .i32()
                    < closest
                {
                    set(e, PACKAGE_SET_DECK_CARD, index);
                    let value = npc_card(e, this, index).wrapping_sub(6);
                    closest = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00ec_7d40,
                        crate::dispatch::methods::object_get_2(e, crate::word_as(value))
                    )
                    .into_ret()
                    .i32();
                }
                index += 1;
            }
        }
    }
}

// Typed from 0074fdc0
/// The opponent's next move (no Xbox PDB name; returns a `CaravanAIPackage`
/// by value through `out`, which it answers). The six track values are
/// updated first.
///
/// While setting up the tracks the package says which hand card to lay
/// (`SETUPTRACK`) or to discard (`DISCARDCARD`) by the AI level
/// ([`setup_move`]). The exe fills only those two fields of its stack
/// package; the rest is copied out as the stack held it (the model's stack
/// block is zeroed).
///
/// Otherwise it collects candidate packages (each a new zeroed 0x1c-byte
/// block appended to a new `BSSimpleArray<CaravanAIPackage *>`) for every
/// opponent track (3 to 5) by its value: below 21 (kings doubling a row,
/// number cards on the first empty row, when the result is not over 26),
/// sold with the facing player track ahead (jacks against it, jokers
/// scored from the per-track joker sums `0074f600`/`00752cb0`/`00752d40`
/// by the AI level, number cards that beat or match it), sold otherwise
/// (kings, number cards), or over 26 (jacks taking a row off); then for
/// every player track (jacks and kings against the player, queens
/// reversing a two-row run). Without candidates it discards its highest
/// card and adds a track discard (`DESTROYTRACK`) for each opponent track
/// that is not sold, prioritised by the AI level. The candidates are
/// sorted (`0073b6e0`), the first one's priority counted among the
/// leaders, the first copied to `out`, every candidate freed and the array
/// deleted.
pub fn fn_0074fdc0(e: &mut Engine, this: Ptr<CaravanMenu>, out: u32) -> u32 {
    for track in 0..6 {
        typed_call!(
            crate::interface::FAMILY,
            0x0074_ee70,
            crate::interface::caravan_menu::caravan_menu_update_track_value(
                e,
                crate::word_as(this),
                crate::word_as(track)
            )
        );
    }
    if typed_call!(
        crate::interface::FAMILY,
        0x0074_0f10,
        crate::interface::caravan_menu::caravan_menu_has_flag(
            e,
            crate::word_as(this),
            crate::word_as(CAF_TRACK_SETUP)
        )
    )
    .into_ret()
    .bool()
    {
        e.with_stack(0x1c, |e, package| {
            setup_move(e, this, package.addr());
            for word in 0..7 {
                let value = e.mem.u32(package.addr() + 4 * word);
                e.mem.set_u32(out + 4 * word, value);
            }
        });
        return out;
    }
    e.with_stack(0x24, |e, frame| {
        let slot = frame.addr();
        let result = frame.addr() + 4;
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(0x10u32))
        )
        .into_ret()
        .u32();
        let candidates = if block != 0 {
            typed_call!(
                crate::interface::FAMILY,
                0x0075_3110,
                crate::interface::caravan_menu::fn_00753110(
                    e,
                    crate::word_as(Ptr::<()>::new(block))
                )
            )
            .addr()
        } else {
            0
        };
        let search = MoveSearch { candidates, slot };
        search.new_package(e);
        for track in 3..6u32 {
            search.set(e, PACKAGE_SET_TRACK, track);
            npc_track_moves(e, this, &search, track);
        }
        for track in 0..3u32 {
            search.set(e, PACKAGE_SET_TRACK, track);
            player_track_moves(e, this, &search, track);
        }
        if array_size(e, candidates) == 0 {
            fallback_moves(e, this, &search);
        }
        typed_call!(
            crate::interface::FAMILY,
            0x0072_9970,
            crate::interface::lifecycle::recipemenu_invoke_qsort(
                e,
                crate::word_as(candidates),
                crate::word_as(PACKAGE_COMPARE)
            )
        );
        let first = array_element(e, candidates, 0);
        let top = typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(first))
        )
        .into_ret()
        .u32();
        let mut index = 0u32;
        while index < array_size(e, candidates) {
            let package = array_element(e, candidates, index);
            if typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(package))
            )
            .into_ret()
            .u32()
                != top
            {
                break;
            }
            index += 1;
        }
        let best = array_element(e, candidates, 0);
        for word in 0..7 {
            let value = e.mem.u32(best + 4 * word);
            e.mem.set_u32(result + 4 * word, value);
        }
        while !typed_call!(
            crate::scene::FAMILY,
            0x0076_b610,
            crate::scene::helpers::word_8_is_zero(e, crate::word_as(candidates))
        )
        .into_ret()
        .bool()
        {
            let last = typed_call!(
                crate::pathing::FAMILY,
                0x006f_2270,
                crate::pathing::unplaced_a_011::array_last_element(e, crate::word_as(candidates))
            )
            .into_ret()
            .u32();
            let package = e.mem.u32(last);
            typed_call!(
                crate::interface::FAMILY,
                0x0075_3140,
                crate::interface::caravan_menu::fn_00753140(
                    e,
                    crate::word_as(Ptr::<()>::new(candidates))
                )
            );
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(package))
            );
        }
        if candidates != 0 {
            e.vcall(candidates, 0, &args![1u32]);
        }
        for word in 0..7 {
            let value = e.mem.u32(result + 4 * word);
            e.mem.set_u32(out + 4 * word, value);
        }
    });
    out
}

/// The candidates of one opponent track (3 to 5) of [`fn_0074fdc0`].
fn npc_track_moves(e: &mut Engine, this: Ptr<CaravanMenu>, search: &MoveSearch, track: u32) {
    let menu = this.addr();
    let hand = menu + NPC_HAND;
    let level = e.mem.i32(menu + DIFF_LEVEL);
    let value = track_total(e, this, track);
    if typed_call!(
        crate::interface::FAMILY,
        0x0075_2df0,
        crate::interface::caravan_menu::fn_00752df0(e, crate::word_as(this), crate::word_as(value))
    )
    .into_ret()
    .i32()
        < 0
    {
        let mut index = 0u32;
        while index < array_size(e, hand) {
            search.set(e, PACKAGE_SET_DECK_CARD, index);
            if npc_card(e, this, index) > 10 {
                if npc_card(e, this, index) == 0xe {
                    let mut row = 0u32;
                    while row < 7 && array_size(e, card_track(menu, track, row)) != 0 {
                        search.set(e, PACKAGE_SET_ROW, row);
                        if array_size(e, card_track(menu, track, row)) > 3 {
                            row += 1;
                            continue;
                        }
                        let doubled = typed_call!(
                            crate::interface::FAMILY,
                            0x0074_f600,
                            crate::interface::caravan_menu::fn_0074f600(
                                e,
                                crate::word_as(this),
                                crate::word_as(track),
                                crate::word_as(row)
                            )
                        )
                        .into_ret()
                        .i32()
                        .wrapping_add(track_total(e, this, track));
                        if typed_call!(crate::interface::FAMILY, 0x0075_2df0, crate::interface::caravan_menu::fn_00752df0(e, crate::word_as(this), crate::word_as(doubled))).into_ret().i32()
                            < 1
                            && typed_call!(crate::interface::FAMILY, 0x0074_f6c0, crate::interface::caravan_menu::caravan_menu_is_valid_card_placement(e, crate::word_as(this), crate::word_as(track as i32), crate::word_as(row as i32), crate::word_as(index as i32), crate::word_as(1u8))).into_ret().bool()
                        {
                            search.set_goal(e, this, doubled);
                            let level = e.mem.i32(menu + DIFF_LEVEL);
                            let bonus: i32 = if level != 2 { 1 } else { -5 };
                            search.set(e, PACKAGE_SET_PRIORITY, bonus.wrapping_add(doubled) as u32);
                            search.set(e, PACKAGE_SET_ACTION, BUILDTRACK);
                            search.keep(e, row, index, track);
                        }
                        row += 1;
                    }
                }
            } else {
                let row = first_empty_row(e, this, track);
                search.set(e, PACKAGE_SET_ROW, row);
                if row != 7 {
                    let total = npc_card(e, this, index).wrapping_add(track_total(e, this, track));
                    if typed_call!(
                        crate::interface::FAMILY,
                        0x0075_2df0,
                        crate::interface::caravan_menu::fn_00752df0(
                            e,
                            crate::word_as(this),
                            crate::word_as(total)
                        )
                    )
                    .into_ret()
                    .i32()
                        < 1
                        && typed_call!(
                            crate::interface::FAMILY,
                            0x0074_f6c0,
                            crate::interface::caravan_menu::caravan_menu_is_valid_card_placement(
                                e,
                                crate::word_as(this),
                                crate::word_as(track as i32),
                                crate::word_as(row as i32),
                                crate::word_as(index as i32),
                                crate::word_as(1u8)
                            )
                        )
                        .into_ret()
                        .bool()
                    {
                        search.set_goal(e, this, total);
                        search.set(e, PACKAGE_SET_PRIORITY, total as u32);
                        search.set(e, PACKAGE_SET_ACTION, BUILDTRACK);
                        search.keep(e, row, index, track);
                    }
                }
            }
            index += 1;
        }
        return;
    }
    if typed_call!(
        crate::interface::FAMILY,
        0x0075_2df0,
        crate::interface::caravan_menu::fn_00752df0(e, crate::word_as(this), crate::word_as(value))
    )
    .into_ret()
    .i32()
        == 0
    {
        let facing = track_total(e, this, 5 - track);
        if value < facing && facing < 0x1b {
            contested_track_moves(e, this, search, track, value, level);
        } else {
            sold_track_moves(e, this, search, track, value);
        }
        return;
    }
    if typed_call!(
        crate::interface::FAMILY,
        0x0075_2df0,
        crate::interface::caravan_menu::fn_00752df0(e, crate::word_as(this), crate::word_as(value))
    )
    .into_ret()
    .i32()
        > 0
    {
        let mut index = 0u32;
        while index < array_size(e, hand) {
            search.set(e, PACKAGE_SET_DECK_CARD, index);
            let card = npc_card(e, this, index);
            if card > 10 && card == 0xc {
                for row in 0..7u32 {
                    search.set(e, PACKAGE_SET_ROW, row);
                    let row_value = typed_call!(
                        crate::interface::FAMILY,
                        0x0074_f600,
                        crate::interface::caravan_menu::fn_0074f600(
                            e,
                            crate::word_as(this),
                            crate::word_as(track),
                            crate::word_as(row)
                        )
                    )
                    .into_ret()
                    .i32();
                    if value.wrapping_sub(row_value) < 0x1b
                        && typed_call!(
                            crate::interface::FAMILY,
                            0x0074_f6c0,
                            crate::interface::caravan_menu::caravan_menu_is_valid_card_placement(
                                e,
                                crate::word_as(this),
                                crate::word_as(track as i32),
                                crate::word_as(row as i32),
                                crate::word_as(index as i32),
                                crate::word_as(1u8)
                            )
                        )
                        .into_ret()
                        .bool()
                    {
                        let lowered = value.wrapping_sub(row_value);
                        search.set_goal(e, this, lowered);
                        let priority = 0x64i32
                            .wrapping_sub(0x1ai32.wrapping_sub(value).wrapping_add(row_value));
                        search.set(e, PACKAGE_SET_PRIORITY, priority as u32);
                        search.set(e, PACKAGE_SET_ACTION, SAVETRACK);
                        search.keep(e, row, index, track);
                    }
                }
            }
            index += 1;
        }
    }
}

/// An opponent track that is sold while the facing player track is ahead
/// and not over 26 ([`npc_track_moves`]).
fn contested_track_moves(
    e: &mut Engine,
    this: Ptr<CaravanMenu>,
    search: &MoveSearch,
    track: u32,
    value: i32,
    level: i32,
) {
    let menu = this.addr();
    let hand = menu + NPC_HAND;
    let mut index = 0u32;
    while index < array_size(e, hand) {
        search.set(e, PACKAGE_SET_DECK_CARD, index);
        let card = npc_card(e, this, index);
        if card > 10 {
            let gap = track_total(e, this, 5 - track).wrapping_sub(value);
            if card == 0xc {
                for row in 0..7u32 {
                    search.set(e, PACKAGE_SET_ROW, row);
                    if array_size(e, card_track(menu, 5 - track, row)) == 0 {
                        break;
                    }
                    let row_value = typed_call!(
                        crate::interface::FAMILY,
                        0x0074_f600,
                        crate::interface::caravan_menu::fn_0074f600(
                            e,
                            crate::word_as(this),
                            crate::word_as(5 - track),
                            crate::word_as(row)
                        )
                    )
                    .into_ret()
                    .i32();
                    if row_value <= gap {
                        continue;
                    }
                    let remaining = track_total(e, this, 5 - track).wrapping_sub(row_value);
                    let lowered = value.wrapping_sub(remaining);
                    let priority = if track_total(e, this, 5 - track).wrapping_sub(row_value) > 0x15
                    {
                        0x64i32.wrapping_sub(lowered)
                    } else {
                        lowered.wrapping_add(0x4b)
                    };
                    search.set(e, PACKAGE_SET_PRIORITY, priority as u32);
                    if typed_call!(
                        crate::interface::FAMILY,
                        0x0074_f6c0,
                        crate::interface::caravan_menu::caravan_menu_is_valid_card_placement(
                            e,
                            crate::word_as(this),
                            crate::word_as(track as i32),
                            crate::word_as(row as i32),
                            crate::word_as(index as i32),
                            crate::word_as(1u8)
                        )
                    )
                    .into_ret()
                    .bool()
                    {
                        search.set_goal(e, this, value);
                        search.set(e, PACKAGE_SET_ACTION, DESTROYPLAYER);
                        search.keep(e, row, index, track);
                    }
                }
            } else if level >= 1 && card == 0xf {
                joker_moves(e, this, search, track, index, level);
            }
        } else {
            let row = first_empty_row(e, this, track);
            search.set(e, PACKAGE_SET_ROW, row);
            let total = card.wrapping_add(track_total(e, this, track));
            if total < 0x1b && total > track_total(e, this, 5 - track) {
                let over = total.wrapping_sub(track_total(e, this, 5 - track));
                search.set(e, PACKAGE_SET_PRIORITY, 0x64i32.wrapping_sub(over) as u32);
                search.set(e, PACKAGE_SET_ACTION, BUILDTRACK);
            } else if total < 0x1b && total == track_total(e, this, 5 - track) {
                search.set(e, PACKAGE_SET_PRIORITY, 0x32);
                search.set(e, PACKAGE_SET_ACTION, BUILDTRACK);
            } else if total < 0x1b {
                let priority = 0x19i32.wrapping_sub(0x1ai32.wrapping_sub(total));
                search.set(e, PACKAGE_SET_PRIORITY, priority as u32);
                search.set(e, PACKAGE_SET_ACTION, BUILDTRACK);
            }
            if typed_call!(
                crate::interface::FAMILY,
                0x0074_f6c0,
                crate::interface::caravan_menu::caravan_menu_is_valid_card_placement(
                    e,
                    crate::word_as(this),
                    crate::word_as(track as i32),
                    crate::word_as(row as i32),
                    crate::word_as(index as i32),
                    crate::word_as(1u8)
                )
            )
            .into_ret()
            .bool()
            {
                search.set_goal(e, this, total);
                search.keep(e, row, index, track);
            }
        }
        index += 1;
    }
}

/// A joker in hand against a contested track ([`contested_track_moves`]):
/// for each row with cards where the joker may go, the per-track sums of
/// the cards the joker would take (`00752cb0` for an ace, else `00752d40`
/// with the row's first card's value), scored by the AI level.
fn joker_moves(
    e: &mut Engine,
    this: Ptr<CaravanMenu>,
    search: &MoveSearch,
    track: u32,
    index: u32,
    level: i32,
) {
    let menu = this.addr();
    for row in 0..7u32 {
        search.set(e, PACKAGE_SET_ROW, row);
        if array_size(e, card_track(menu, track, row)) == 0 {
            break;
        }
        if !typed_call!(
            crate::interface::FAMILY,
            0x0074_f6c0,
            crate::interface::caravan_menu::caravan_menu_is_valid_card_placement(
                e,
                crate::word_as(this),
                crate::word_as(track as i32),
                crate::word_as(row as i32),
                crate::word_as(index as i32),
                crate::word_as(1u8)
            )
        )
        .into_ret()
        .bool()
        {
            continue;
        }
        let joker_value = card_b4(e, card_track(menu, track, row), 0) as i32;
        let mut sums = [0i32; 6];
        if joker_value == 1 {
            for (other, sum) in sums.iter_mut().enumerate() {
                *sum = typed_call!(
                    crate::interface::FAMILY,
                    0x0075_2cb0,
                    crate::interface::caravan_menu::fn_00752cb0(
                        e,
                        crate::word_as(this),
                        crate::word_as(other as u32),
                        crate::word_as(joker_value)
                    )
                )
                .into_ret()
                .i32();
            }
        } else {
            for (other, sum) in sums.iter_mut().enumerate() {
                let first = card_b4(e, card_track(menu, track, row), 0);
                *sum = typed_call!(
                    crate::interface::FAMILY,
                    0x0075_2d40,
                    crate::interface::caravan_menu::fn_00752d40(
                        e,
                        crate::word_as(this),
                        crate::word_as(other as u32),
                        crate::word_as(first)
                    )
                )
                .into_ret()
                .u32() as i32;
            }
        }
        sums[track as usize] = sums[track as usize].wrapping_add(joker_value);
        let total = |e: &Engine, track: u32| track_total(e, this, track);
        if level < 3 {
            let score = total(e, track)
                .wrapping_sub(sums[track as usize])
                .wrapping_sub(total(e, 5 - track))
                .wrapping_sub(sums[5 - track as usize]);
            if score > 0
                && typed_call!(
                    crate::interface::FAMILY,
                    0x0074_f6c0,
                    crate::interface::caravan_menu::caravan_menu_is_valid_card_placement(
                        e,
                        crate::word_as(this),
                        crate::word_as(track as i32),
                        crate::word_as(row as i32),
                        crate::word_as(index as i32),
                        crate::word_as(1u8)
                    )
                )
                .into_ret()
                .bool()
            {
                search.set(e, PACKAGE_SET_PRIORITY, score.wrapping_add(0x32) as u32);
                search.set(e, PACKAGE_SET_ACTION, USEJOKER);
                search.keep(e, row, index, track);
            }
            continue;
        }
        let mut leads = [0i32; 3];
        for (pair, lead) in leads.iter_mut().enumerate() {
            let pair = pair as u32;
            *lead = total(e, pair + 3)
                .wrapping_sub(sums[pair as usize + 3])
                .wrapping_sub(total(e, pair))
                .wrapping_sub(sums[pair as usize]);
        }
        let mut score = 0i32;
        if leads[5 - track as usize] > 0 {
            score += 0x4b;
        }
        for pair in 0..3u32 {
            let own = total(e, pair + 3);
            let own_sum = sums[pair as usize + 3];
            let player_sum = sums[pair as usize];
            if own > 0x14 && own < 0x1b && own.wrapping_sub(own_sum) < 0x15 {
                score = score.wrapping_sub(
                    0x19i32.wrapping_sub(0x15i32.wrapping_sub(own.wrapping_sub(own_sum))),
                );
            }
            if typed_call!(
                crate::interface::FAMILY,
                0x0075_2df0,
                crate::interface::caravan_menu::fn_00752df0(
                    e,
                    crate::word_as(this),
                    crate::word_as(own)
                )
            )
            .into_ret()
            .i32()
                >= 0
            {
                if own < 0x1b && own.wrapping_sub(own_sum) < 0x15 {
                    score = score.wrapping_sub(0x15i32.wrapping_sub(own).wrapping_sub(own_sum));
                }
                if own < 0x1b && leads[pair as usize] < 0 {
                    let player = total(e, pair).wrapping_sub(player_sum);
                    if typed_call!(
                        crate::interface::FAMILY,
                        0x0075_2df0,
                        crate::interface::caravan_menu::fn_00752df0(
                            e,
                            crate::word_as(this),
                            crate::word_as(player)
                        )
                    )
                    .into_ret()
                    .i32()
                        == 0
                    {
                        score = score.wrapping_sub(leads[pair as usize].wrapping_add(0x19));
                    }
                }
                if typed_call!(
                    crate::interface::FAMILY,
                    0x0075_2df0,
                    crate::interface::caravan_menu::fn_00752df0(
                        e,
                        crate::word_as(this),
                        crate::word_as(own)
                    )
                )
                .into_ret()
                .i32()
                    > 0
                {
                    let lowered = own.wrapping_sub(own_sum);
                    if typed_call!(
                        crate::interface::FAMILY,
                        0x0075_2df0,
                        crate::interface::caravan_menu::fn_00752df0(
                            e,
                            crate::word_as(this),
                            crate::word_as(lowered)
                        )
                    )
                    .into_ret()
                    .i32()
                        <= 0
                    {
                        score = score.wrapping_add(lowered);
                    }
                }
            }
            if typed_call!(
                crate::interface::FAMILY,
                0x0075_2df0,
                crate::interface::caravan_menu::fn_00752df0(
                    e,
                    crate::word_as(this),
                    crate::word_as(own)
                )
            )
            .into_ret()
            .i32()
                > 0
                && own_sum > 0
            {
                let lowered = own.wrapping_sub(own_sum);
                if typed_call!(
                    crate::interface::FAMILY,
                    0x0075_2df0,
                    crate::interface::caravan_menu::fn_00752df0(
                        e,
                        crate::word_as(this),
                        crate::word_as(lowered)
                    )
                )
                .into_ret()
                .i32()
                    == 0
                {
                    score = score.wrapping_add(lowered).wrapping_add(0x19);
                } else if typed_call!(
                    crate::interface::FAMILY,
                    0x0075_2df0,
                    crate::interface::caravan_menu::fn_00752df0(
                        e,
                        crate::word_as(this),
                        crate::word_as(lowered)
                    )
                )
                .into_ret()
                .i32()
                    < 0
                {
                    score = score.wrapping_add(lowered);
                } else {
                    score = score.wrapping_add(own_sum);
                }
            }
            let player = total(e, pair);
            if typed_call!(
                crate::interface::FAMILY,
                0x0075_2df0,
                crate::interface::caravan_menu::fn_00752df0(
                    e,
                    crate::word_as(this),
                    crate::word_as(player)
                )
            )
            .into_ret()
            .i32()
                == 0
                && typed_call!(
                    crate::interface::FAMILY,
                    0x0075_2df0,
                    crate::interface::caravan_menu::fn_00752df0(
                        e,
                        crate::word_as(this),
                        crate::word_as(player.wrapping_sub(player_sum))
                    )
                )
                .into_ret()
                .i32()
                    < 0
            {
                score = 0x2ei32
                    .wrapping_sub(player)
                    .wrapping_add(player_sum)
                    .wrapping_add(score);
            }
            if score > 0
                && typed_call!(
                    crate::interface::FAMILY,
                    0x0074_f6c0,
                    crate::interface::caravan_menu::caravan_menu_is_valid_card_placement(
                        e,
                        crate::word_as(this),
                        crate::word_as(track as i32),
                        crate::word_as(row as i32),
                        crate::word_as(index as i32),
                        crate::word_as(1u8)
                    )
                )
                .into_ret()
                .bool()
            {
                search.set(e, PACKAGE_SET_PRIORITY, score as u32);
                search.set(e, PACKAGE_SET_ACTION, USEJOKER);
                search.keep(e, row, index, track);
            }
        }
    }
}

/// A sold opponent track that is not behind ([`npc_track_moves`]): kings
/// doubling a row and number cards on the first empty row, when the result
/// is not over 26.
fn sold_track_moves(
    e: &mut Engine,
    this: Ptr<CaravanMenu>,
    search: &MoveSearch,
    track: u32,
    value: i32,
) {
    let menu = this.addr();
    let hand = menu + NPC_HAND;
    let mut index = 0u32;
    while index < array_size(e, hand) {
        search.set(e, PACKAGE_SET_DECK_CARD, index);
        let card = npc_card(e, this, index);
        if card > 10 {
            if npc_card(e, this, index) == 0xe {
                for row in 0..7u32 {
                    search.set(e, PACKAGE_SET_ROW, row);
                    let row_value = typed_call!(
                        crate::interface::FAMILY,
                        0x0074_f600,
                        crate::interface::caravan_menu::fn_0074f600(
                            e,
                            crate::word_as(this),
                            crate::word_as(track),
                            crate::word_as(row)
                        )
                    )
                    .into_ret()
                    .i32();
                    let doubled = value.wrapping_add(row_value.wrapping_mul(2));
                    if typed_call!(
                        crate::interface::FAMILY,
                        0x0075_2df0,
                        crate::interface::caravan_menu::fn_00752df0(
                            e,
                            crate::word_as(this),
                            crate::word_as(doubled)
                        )
                    )
                    .into_ret()
                    .i32()
                        < 1
                        && typed_call!(
                            crate::interface::FAMILY,
                            0x0074_f6c0,
                            crate::interface::caravan_menu::caravan_menu_is_valid_card_placement(
                                e,
                                crate::word_as(this),
                                crate::word_as(track as i32),
                                crate::word_as(row as i32),
                                crate::word_as(index as i32),
                                crate::word_as(1u8)
                            )
                        )
                        .into_ret()
                        .bool()
                    {
                        search.set_goal(e, this, doubled);
                        search.set(e, PACKAGE_SET_PRIORITY, doubled as u32);
                        search.set(e, PACKAGE_SET_ACTION, BUILDTRACK);
                        search.keep(e, row, index, track);
                    }
                }
            }
        } else {
            let row = first_empty_row(e, this, track);
            search.set(e, PACKAGE_SET_ROW, row);
            if typed_call!(
                crate::interface::FAMILY,
                0x0074_f6c0,
                crate::interface::caravan_menu::caravan_menu_is_valid_card_placement(
                    e,
                    crate::word_as(this),
                    crate::word_as(track as i32),
                    crate::word_as(row as i32),
                    crate::word_as(index as i32),
                    crate::word_as(1u8)
                )
            )
            .into_ret()
            .bool()
            {
                let total = card.wrapping_add(track_total(e, this, track));
                if typed_call!(
                    crate::interface::FAMILY,
                    0x0075_2df0,
                    crate::interface::caravan_menu::fn_00752df0(
                        e,
                        crate::word_as(this),
                        crate::word_as(total)
                    )
                )
                .into_ret()
                .i32()
                    < 1
                {
                    let total = card.wrapping_add(track_total(e, this, track));
                    search.set_goal(e, this, total);
                    search.set(e, PACKAGE_SET_PRIORITY, total as u32);
                    search.set(e, PACKAGE_SET_ACTION, BUILDTRACK);
                    search.keep(e, row, index, track);
                }
            }
        }
        index += 1;
    }
}

/// The candidates against one player track (0 to 2) of [`fn_0074fdc0`]:
/// for each face card in hand and each row (from the first, while it has
/// cards, skipping rows with more than 3), a jack taking the row off a sold
/// or short track, a king pushing the track over, or a queen on a row two
/// or more down reversing a short run (sum below 8) that rises or a long
/// one (above 16) that falls (`00877a30` reads those rows' first cards).
fn player_track_moves(e: &mut Engine, this: Ptr<CaravanMenu>, search: &MoveSearch, track: u32) {
    let menu = this.addr();
    let hand = menu + NPC_HAND;
    let mut index = 0u32;
    while index < array_size(e, hand) {
        search.set(e, PACKAGE_SET_DECK_CARD, index);
        if npc_card(e, this, index) > 10 {
            let mut row = 0u32;
            while row < 7 && array_size(e, card_track(menu, track, row)) != 0 {
                search.set(e, PACKAGE_SET_ROW, row);
                if array_size(e, card_track(menu, track, row)) > 3 {
                    row += 1;
                    continue;
                }
                match npc_card(e, this, index) {
                    0xc => {
                        let row_value = typed_call!(
                            crate::interface::FAMILY,
                            0x0074_f600,
                            crate::interface::caravan_menu::fn_0074f600(
                                e,
                                crate::word_as(this),
                                crate::word_as(track),
                                crate::word_as(row)
                            )
                        )
                        .into_ret()
                        .i32();
                        let left = track_total(e, this, track).wrapping_sub(row_value);
                        let side = typed_call!(
                            crate::interface::FAMILY,
                            0x0075_2df0,
                            crate::interface::caravan_menu::fn_00752df0(
                                e,
                                crate::word_as(this),
                                crate::word_as(track_total(e, this, track))
                            )
                        )
                        .into_ret()
                        .i32();
                        if side == 0 {
                            let priority = 0x1ai32.wrapping_sub(left).wrapping_add(0x19);
                            search.set(e, PACKAGE_SET_PRIORITY, priority as u32);
                            search.set(e, PACKAGE_SET_ACTION, DESTROYPLAYER);
                            search.keep(e, row, index, track);
                        } else if typed_call!(
                            crate::interface::FAMILY,
                            0x0075_2df0,
                            crate::interface::caravan_menu::fn_00752df0(
                                e,
                                crate::word_as(this),
                                crate::word_as(track_total(e, this, track))
                            )
                        )
                        .into_ret()
                        .i32()
                            < 0
                        {
                            let priority = 0x1ai32.wrapping_sub(left);
                            search.set(e, PACKAGE_SET_PRIORITY, priority as u32);
                            search.set(e, PACKAGE_SET_ACTION, DESTROYPLAYER);
                            search.keep(e, row, index, track);
                        }
                    }
                    0xe => {
                        let pushed = typed_call!(
                            crate::interface::FAMILY,
                            0x0074_f600,
                            crate::interface::caravan_menu::fn_0074f600(
                                e,
                                crate::word_as(this),
                                crate::word_as(track),
                                crate::word_as(row)
                            )
                        )
                        .into_ret()
                        .i32()
                        .wrapping_add(track_total(e, this, track));
                        if typed_call!(
                            crate::interface::FAMILY,
                            0x0075_2df0,
                            crate::interface::caravan_menu::fn_00752df0(
                                e,
                                crate::word_as(this),
                                crate::word_as(pushed)
                            )
                        )
                        .into_ret()
                        .i32()
                            == 1
                        {
                            search.set(e, PACKAGE_SET_PRIORITY, pushed.wrapping_sub(1) as u32);
                            search.set(e, PACKAGE_SET_ACTION, DESTROYPLAYER);
                            search.keep(e, row, index, track);
                        }
                    }
                    0xd => queen_move(e, this, search, track, row, index),
                    _ => {}
                }
                row += 1;
            }
        }
        index += 1;
    }
}

/// The queen case of [`player_track_moves`]: only for a row past 1 without
/// cards, which the row loop never reaches (it stops at the first empty
/// row); kept as the exe has it.
fn queen_move(
    e: &mut Engine,
    this: Ptr<CaravanMenu>,
    search: &MoveSearch,
    track: u32,
    row: u32,
    index: u32,
) {
    let menu = this.addr();
    if row <= 1 || array_size(e, card_track(menu, track, row)) != 0 {
        return;
    }
    let first_of = |e: &mut Engine, row: u32| {
        let slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, card_track(menu, track, row), 0u32)
        );
        let card = e.mem.u32(slot);
        typed_call!(
            crate::ai::FAMILY,
            0x008d_80e0,
            crate::ai::operations::dialogue_package_get_target_of_conversation(
                e,
                crate::word_as(card)
            )
        )
        .into_ret()
        .i32()
    };
    let last = first_of(e, row - 1);
    let before = first_of(e, row - 2);
    let sum = last.wrapping_add(before);
    if sum < 8 {
        let last = first_of(e, row - 1);
        let before = first_of(e, row - 2);
        if last > before {
            search.set(e, PACKAGE_SET_ROW, row - 1);
            search.set(e, PACKAGE_SET_PRIORITY, 0x23i32.wrapping_sub(sum) as u32);
            search.set(e, PACKAGE_SET_ACTION, SHIFTDDIRECTION);
            search.keep(e, row, index, track);
        }
    } else if sum > 0x10 {
        let last = first_of(e, row - 1);
        let before = first_of(e, row - 2);
        if last < before {
            search.set(e, PACKAGE_SET_ROW, row - 1);
            search.set(e, PACKAGE_SET_PRIORITY, sum.wrapping_add(0x19) as u32);
            search.set(e, PACKAGE_SET_ACTION, SHIFTDDIRECTION);
            search.keep(e, row, index, track);
        }
    }
}

/// No candidates ([`fn_0074fdc0`]): discard the highest hand card (its
/// index also as the priority), then a track discard for each opponent
/// track that is not sold: priority the total less 26 (AI level 0), twice
/// that (levels 1 and 2), or less 5 per jack in the opponent's deck (level
/// 3 and above).
fn fallback_moves(e: &mut Engine, this: Ptr<CaravanMenu>, search: &MoveSearch) {
    let menu = this.addr();
    let hand = menu + NPC_HAND;
    let mut best = 0u32;
    let mut index = 0u32;
    while index < array_size(e, hand) {
        if npc_card(e, this, index) > npc_card(e, this, best) {
            best = index;
        }
        index += 1;
    }
    search.set(e, PACKAGE_SET_DECK_CARD, best);
    search.set(e, PACKAGE_SET_ACTION, DISCARDCARD);
    search.set(e, PACKAGE_SET_PRIORITY, best);
    search.append(e);
    search.new_package(e);
    for track in 3..6u32 {
        let total = track_total(e, this, track);
        if typed_call!(
            crate::interface::FAMILY,
            0x0075_2df0,
            crate::interface::caravan_menu::fn_00752df0(
                e,
                crate::word_as(this),
                crate::word_as(total)
            )
        )
        .into_ret()
        .i32()
            == 0
        {
            continue;
        }
        search.set(e, PACKAGE_SET_TRACK, track);
        search.set(e, PACKAGE_SET_ACTION, DESTROYTRACK);
        let level = e.mem.i32(menu + DIFF_LEVEL);
        let total = track_total(e, this, track);
        let priority = if level < 1 {
            total.wrapping_sub(0x1a)
        } else if level < 3 {
            total.wrapping_mul(2).wrapping_sub(0x34)
        } else {
            let mut jacks = 0i32;
            let mut card = 0u32;
            while card < array_size(e, menu + NPC_DECK) {
                if card_b4(e, menu + NPC_DECK, card) == 0xc {
                    jacks += 1;
                }
                card += 1;
            }
            let total = track_total(e, this, track);
            total
                .wrapping_mul(2)
                .wrapping_sub(0x34)
                .wrapping_sub(jacks.wrapping_mul(5))
        };
        search.set(e, PACKAGE_SET_PRIORITY, priority as u32);
        search.append(e);
        search.new_package(e);
        search.set(e, PACKAGE_SET_TRACK, track);
    }
}

/// `CaravanMenu::DoIdle`'s timer (`float` at `011d9208`): seconds the
/// current game state has run; and the game state it was counted for
/// (`011d9204`).
const IDLE_TIME: u32 = 0x011d_9208;
const IDLE_TIME_STATE: u32 = 0x011d_9204;
/// The object whose word +0x14 (`00825c00`) `DoIdle` reads as its tick
/// (`011f6394`).
const IDLE_TICK_SOURCE: u32 = 0x011f_6394;
/// A byte global `DoIdle` sets when the menu fades out on closing; when it
/// was already set the fade is instant (`011d9200`).
const CLOSE_FADED_BYTE: u32 = 0x011d_9200;
/// The divisor of the elapsed ticks (`double` 1000.0 at `01017b70`).
const TICKS_PER_SECOND: u32 = 0x0101_7b70;
/// The stick dead zone and range (`double` 7849.0 at `010718f0`, 32767.0 at
/// `01029790`).
const STICK_DEAD_ZONE: u32 = 0x0107_18f0;
const STICK_RANGE: u32 = 0x0102_9790;

/// The double a left-stick dead zone test compares with (`FCOMP double ptr [operand]`): the exe's
/// 7849.0 at `010718f0` (`exe`, each file's name for it), or, with JIP LN NVSE installed, what the seam at `site` (the `FCOMP`'s
/// operand, which JIP's `DeferredInit` points at its `s_deadZoneLSg`; step 3.9 D04) answers. The
/// word is tested first; with JIP not installed nothing else runs. The four menus' seven seams
/// (caravan, lockpick, map, roulette) ask here; the free camera's (group GP, engine-fallout-ai)
/// test the word in their own file.
pub(crate) fn left_stick_dead_zone(e: &mut Engine, site: u32, exe: u32) -> u32 {
    if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
        e.site(site, &[]).unwrap_or(exe)
    } else {
        exe
    }
}
/// `double` 1.0 (`01012070`).
const ONE_DOUBLE: u32 = 0x0101_2070;
/// The repeat delay of the pad and key selection (`double` 0.25 at
/// `010290b0`) and the stick threshold of the game menu (`double` 0.01 at
/// `01031148`).
const SELECTION_REPEAT: u32 = 0x0102_90b0;
const STICK_THRESHOLD: u32 = 0x0103_1148;
/// `float` -1.0 (`01012054`).
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
/// The deal intro's screen layout: the tolerance of the screen projection
/// (`float` at `010718c0`), the left edge offset (`double` 120.0 at
/// `010718b8`) and the step between the track rectangles (`double` 265.0 at
/// `010718b0`).
const PROJECTION_TOLERANCE: u32 = 0x0107_18c0;
const TRACK_RECT_LEFT: u32 = 0x0107_18b8;
const TRACK_RECT_STEP: u32 = 0x0107_18b0;
/// The node name the track rectangles are placed by (`Select1_01:0`) and
/// the two track rectangle tiles (`CGM_NPCTrackRect`,
/// `CGM_PlayerTrackRect`).
const FIRST_SELECT_NAME: u32 = 0x0107_18c4;
const NPC_TRACK_RECT_NAME: u32 = 0x0107_189c;
const PLAYER_TRACK_RECT_NAME: u32 = 0x0107_1888;
/// The opponent's deck objects hidden when it plays its last card
/// (`Opponent-Deck_06:5`, `Opponent-Deck_Back:0` and their shadows).
const NPC_DECK_OBJECTS: [u32; 4] = [0x0107_17a8, 0x0107_1790, 0x0107_1774, 0x0107_1758];
/// The sounds of the idle states (`GAMECaravanStartMatch`, `FundsDrop`,
/// `Navigate`, `ChangeDeck`, `AddRemove`, `ConfirmAddtoDeck`,
/// `RemoveCard`, `ConfirmAddToTrack`, `AddRemoveCard`, `SwitchCard`).
const START_MATCH_SOUND: u32 = 0x0107_18d4;
const FUNDS_DROP_SOUND: u32 = 0x0107_1870;
const NAVIGATE_SOUND: u32 = 0x0107_185c;
const CHANGE_DECK_SOUND: u32 = 0x0107_1844;
const ADD_REMOVE_SOUND: u32 = 0x0107_182c;
const CONFIRM_ADD_TO_DECK_SOUND: u32 = 0x0107_1810;
const REMOVE_CARD_SOUND: u32 = 0x0107_17f8;
const CONFIRM_ADD_TO_TRACK_SOUND: u32 = 0x0107_17d8;
const ADD_REMOVE_CARD_SOUND: u32 = 0x0107_17bc;
const SWITCH_CARD_SOUND: u32 = 0x0107_1740;
/// The help messages' editor IDs (`HelpCaravanDeckBuilding`,
/// `HelpCaravanStartingCaravans`, `HelpCaravanContractWar`).
const HELP_DECK_BUILDING: u32 = 0x0101_8dd4;
const HELP_STARTING_CARAVANS: u32 = 0x0101_8db8;
const HELP_CONTRACT_WAR: u32 = 0x0101_8da0;
/// The setting whose string the results menu's caption (tile 35) gets.
const RESULTS_CAPTION_SETTING: u32 = 0x011d_372c;
/// The `fSelectionDelay` field (Xbox PDB, `float` at +0xe3c).
const SELECTION_DELAY: u32 = 0xe3c;
/// The keys `DoKey` leaves in `PENDING_KEY` (up, down, right, left).
const KEY_UP: u32 = 0x8000_0003;
const KEY_DOWN: u32 = 0x8000_0004;
const KEY_RIGHT: u32 = 0x8000_0002;
const KEY_LEFT: u32 = 0x8000_0001;
/// `CaravanMenu::enumFlags` (Xbox PDB enum).
const CAF_JOKER: u32 = 0x8000;
/// `CaravanMenu`'s frame size below `EBP` (`SUB ESP,0x56c` under the three
/// words of the exception frame).
const DO_IDLE_FRAME: u32 = 0x578;

/// The idle timer as `FLD float` loads it.
fn idle_time(e: &Engine) -> f64 {
    x87_load32(e.global::<u32>(IDLE_TIME))
}

/// The idle timer's bits as an `FLD`/`FSTP` pair pushes them.
fn idle_time_bits(e: &Engine) -> u32 {
    x87_quiet_bits(e.global::<u32>(IDLE_TIME))
}

/// `FLD [idle timer]; FCOMP 0.0; TEST AH,0x44; JP`: the timer is 0.0.
fn idle_time_is_zero(e: &Engine) -> bool {
    idle_time(e) == e.global::<f64>(ZERO_DOUBLE)
}

/// `FLDZ; FSTP [idle timer]`.
fn reset_idle_time(e: &mut Engine) {
    e.set_global::<u32>(IDLE_TIME, 0);
}

/// `0047aab0(manager, sequence, 0, 0, 1.0, 0.0, 0)`.
fn idle_activate(e: &mut Engine, manager: u32, sequence: u32) {
    typed_call!(
        crate::forms::FAMILY,
        0x0047_aab0,
        crate::forms::components::bgsopencloseform_invoke_sequence_activate(
            e,
            crate::word_as(manager),
            crate::word_as(sequence),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(1.0f32.to_bits()),
            crate::word_as(0.0f32.to_bits()),
            crate::word_as(0u32)
        )
    );
}

/// `0047b220(manager, sequence, 0.0)`.
fn idle_deactivate(e: &mut Engine, manager: u32, sequence: u32) {
    typed_call!(
        crate::game_update::FAMILY,
        0x0047_b220,
        crate::game_update::cell_frame::manager_finish_sequence(
            e,
            crate::word_as(manager),
            crate::word_as(sequence),
            crate::word_as(0u32)
        )
    );
}

/// `0043d410(block, time, 1, 0)`: an update-data block; answers the block.
fn idle_update_data(e: &mut Engine, block: u32, time_bits: u32) -> u32 {
    typed_call!(
        crate::game_update::FAMILY,
        0x0043_d410,
        crate::game_update::frame::update_data_new(
            e,
            crate::word_as(block),
            crate::word_as(time_bits),
            crate::word_as(1u32),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32()
}

/// `00a59c60(object, block)`.
fn idle_update(e: &mut Engine, object: u32, block: u32) {
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_9c60,
        crate::scene::walk::update(e, crate::word_as(object), crate::word_as(block))
    );
}

/// `00a59c60(0043b4a0(00559450(011d91e4), 0), block)`.
fn idle_update_model(e: &mut Engine, block: u32) {
    let root = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, MONEY_ROOT));
    let node = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b4a0,
        crate::dispatch::scene::child(e, crate::word_as(root), crate::word_as(0u32))
    )
    .addr();
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_9c60,
        crate::scene::walk::update(e, crate::word_as(node), crate::word_as(block))
    );
}

/// `00508100(sequence)`, then `FLD [idle timer]; FCOMPP; TEST AH,1`: the
/// timer has reached the sequence's float (ordered, not below).
fn idle_sequence_reached(e: &mut Engine, sequence: u32) -> bool {
    let end = typed_call!(
        crate::forms::FAMILY,
        0x0050_8100,
        crate::forms::fields::read_f32_at_30(e, crate::word_as(sequence))
    )
    .into_ret()
    .f64();
    idle_time(e) >= end
}

/// The same with `TEST AH,0x41`: the timer is past the sequence's float.
fn idle_sequence_passed(e: &mut Engine, sequence: u32) -> bool {
    let end = typed_call!(
        crate::forms::FAMILY,
        0x0050_8100,
        crate::forms::fields::read_f32_at_30(e, crate::word_as(sequence))
    )
    .into_ret()
    .f64();
    idle_time(e) > end
}

/// Shows the tutorial `index` with the message of `editor_id` unless the
/// interface manager's tutorials (+0x4d4) have shown it (`00718840`):
/// `TutorialMenu::Create` of the message (`__RTDynamicCast` of the form),
/// its result in `bTutorial`, marks it shown (`007185e0`) and keeps the
/// index in `iTutorial`.
fn idle_tutorial(e: &mut Engine, this: Ptr<CaravanMenu>, index: u32, editor_id: u32) {
    let interface = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    )
    .into_ret()
    .u32();
    if typed_call!(
        crate::interface::FAMILY,
        0x0071_8840,
        crate::interface::menu_navigation::interfacemanager_get_tutorial_message_count(
            e,
            crate::word_as(interface.wrapping_add(0x4d4)),
            crate::word_as(index)
        )
    )
    .into_ret()
    .bool()
    {
        return;
    }
    let form = e.call(FORM_BY_EDITOR_ID, &args![editor_id]).u32();
    let message = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            crate::word_as(0u32),
            crate::word_as(CAST_SOURCE_TYPE),
            crate::word_as(CAST_TARGET_TYPE),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    if message == 0 {
        return;
    }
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
    e.set(this, CaravanMenu::bTutorial, shown);
    let interface = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::interface::FAMILY,
        0x0071_85e0,
        crate::interface::menu_navigation::interfacemanager_clear_tutorial_message_count(
            e,
            crate::word_as(interface.wrapping_add(0x4d4)),
            crate::word_as(index)
        )
    );
    e.mem.set_u32(this.addr() + TUTORIAL_INDEX, index);
}

/// `00a012d0(interface tile, 0xfa9, 255.0, 1)`: the trait of the interface
/// manager's tile (`004b7210`, its word +0x28).
fn idle_reset_interface_tile(e: &mut Engine) {
    let full = x87_quiet_bits(e.global::<u32>(TRACK_ALPHA));
    let interface = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    )
    .into_ret()
    .u32();
    let target = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, interface));
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(target),
            crate::word_as(0xfa9u32),
            crate::word_as(full),
            crate::word_as(1u32)
        )
    );
}

/// Sets the deck meter (tile 15) to `index` (`00a012d0` with flag 0) and
/// pokes its `_SetInCode` trait with 1.0.
fn idle_set_meter(e: &mut Engine, this: Ptr<CaravanMenu>, index: i32) {
    let value = x87_store32(f64::from(index));
    let trait_id = e.global::<u32>(UT_CURRENT_VALUE);
    let meter = tile(e, this, 0xf);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(meter),
            crate::word_as(trait_id),
            crate::word_as(value),
            crate::word_as(0u32)
        )
    );
    let set_in_code = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1860,
        crate::dispatch::text_traits::lookup(e, crate::word_as(SET_IN_CODE_TRAIT_NAME))
    )
    .into_ret()
    .u32();
    let meter = tile(e, this, 0xf);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1290,
        crate::dispatch::tile::poke(
            e,
            crate::word_as(meter),
            crate::word_as(set_in_code),
            crate::word_as(1.0f32.to_bits())
        )
    );
}

/// The deck meter's `_current_value` (tile 15), in ST0.
fn idle_meter_value(e: &mut Engine, this: Ptr<CaravanMenu>) -> f64 {
    let trait_id = e.global::<u32>(UT_CURRENT_VALUE);
    let meter = tile(e, this, 0xf);
    float_trait(e, meter, trait_id)
}

/// `pStartAnimations[player][index]` (+0x2c4, 8 per side).
fn start_animation(menu: u32, side: u32, index: u32) -> u32 {
    menu.wrapping_add(side.wrapping_mul(0x20))
        .wrapping_add(0x2c4)
        .wrapping_add(index.wrapping_mul(4))
}

/// `pHandAnimations[player][index]` (+0x294, 6 per side).
fn hand_animation(menu: u32, side: u32, index: u32) -> u32 {
    menu.wrapping_add(side.wrapping_mul(0x18))
        .wrapping_add(0x294)
        .wrapping_add(index.wrapping_mul(4))
}

/// `pTrackAnimations[track][row][column][which]` (+0x3ac).
fn track_animation(menu: u32, track: u32, row: u32, column: u32, which: u32) -> u32 {
    menu.wrapping_add(track.wrapping_mul(0xe0))
        .wrapping_add(0x3ac)
        .wrapping_add(row << 5)
        .wrapping_add(column.wrapping_mul(8))
        .wrapping_add(which.wrapping_mul(4))
}

/// `pTrackAnimManager[track][row]` (+0x304).
fn track_manager(e: &Engine, menu: u32, track: u32, row: u32) -> u32 {
    let base = menu
        .wrapping_add(track.wrapping_mul(0x1c))
        .wrapping_add(0x304);
    e.mem.u32(base.wrapping_add(row.wrapping_mul(4)))
}

/// `pHandAnimManager[side]` (+0x28c) and `pHandGeometry[side]` (+0x190).
fn hand_manager(e: &Engine, menu: u32, side: u32) -> u32 {
    e.mem
        .u32(menu.wrapping_add(side.wrapping_mul(4)).wrapping_add(0x28c))
}

fn hand_geometry(e: &Engine, menu: u32, side: u32) -> u32 {
    e.mem.u32(
        menu.wrapping_add(side.wrapping_mul(4))
            .wrapping_add(HAND_GEOMETRY),
    )
}

/// The selected track card's sequence (`pTrackAnimations[iSelectedTrack]
/// [iSelectedRow][iSelectedColumn][0]`).
fn selected_track_animation(e: &Engine, menu: u32) -> u32 {
    let track = e.mem.u32(menu + 0xe30);
    let row = e.mem.u32(menu + 0xe34);
    let column = e.mem.u32(menu + 0xe38);
    e.mem.u32(track_animation(menu, track, row, column, 0))
}

/// `pTrackAnimManager[iSelectedTrack][iSelectedRow]`.
fn selected_track_manager(e: &Engine, menu: u32) -> u32 {
    let track = e.mem.u32(menu + 0xe30);
    let row = e.mem.u32(menu + 0xe34);
    track_manager(e, menu, track, row)
}

/// Pokes tile 29 + `side` with `_Value` 1.0 and sets its `_Value` from the
/// size of the side's deck (`00715c60`).
fn idle_show_deck_count(e: &mut Engine, this: Ptr<CaravanMenu>, side: u32) {
    let menu = this.addr();
    let value_trait = e.global::<u32>(UT_VALUE);
    let target = e.mem.u32(menu.wrapping_add(side.wrapping_mul(4)) + 0xa4);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1290,
        crate::dispatch::tile::poke(
            e,
            crate::word_as(target),
            crate::word_as(value_trait),
            crate::word_as(1.0f32.to_bits())
        )
    );
    let count = if side == 0 {
        array_size(e, menu + PLAYER_DECK)
    } else {
        array_size(e, menu + NPC_DECK)
    };
    let value_trait = e.global::<u32>(UT_VALUE);
    let target = e.mem.u32(menu.wrapping_add(side.wrapping_mul(4)) + 0xa4);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_5c60,
        crate::interface::interface_manager::fn_00715c60(
            e,
            crate::word_as(target),
            crate::word_as(value_trait),
            crate::word_as(count)
        )
    );
}

/// Selects the player's last hand card (`SelectDeckCard(0)` with
/// `iSelectedDeckCard` the hand's size - 1).
fn idle_select_last_hand_card(e: &mut Engine, this: Ptr<CaravanMenu>) {
    let menu = this.addr();
    let size = array_size(e, menu + PLAYER_HAND);
    e.mem.set_u32(menu + 0xe2c, size.wrapping_sub(1));
    typed_call!(
        crate::interface::FAMILY,
        0x0074_e480,
        crate::interface::caravan_menu::caravan_menu_select_deck_card(
            e,
            crate::word_as(this),
            crate::word_as(0u8)
        )
    );
}

/// With `CAF_TRACK_SETUP`, sets `CAF_DISABLE_A` when the selected hand
/// card's word +0xb4 is over 10.
fn idle_check_hand_card(e: &mut Engine, this: Ptr<CaravanMenu>) {
    let menu = this.addr();
    if typed_call!(
        crate::interface::FAMILY,
        0x0074_0f10,
        crate::interface::caravan_menu::caravan_menu_has_flag(
            e,
            crate::word_as(this),
            crate::word_as(CAF_TRACK_SETUP)
        )
    )
    .into_ret()
    .bool()
    {
        let selected = e.mem.u32(menu + 0xe2c);
        if card_b4(e, menu + PLAYER_HAND, selected) as i32 > 10 {
            typed_call!(
                crate::interface::FAMILY,
                0x0073_bab0,
                crate::interface::caravan_menu::caravan_menu_set_flag(
                    e,
                    crate::word_as(this),
                    crate::word_as(CAF_DISABLE_A),
                    crate::word_as(1u8)
                )
            );
        }
    }
}

/// `UpdateCaravanFlags`, then `UpdateTileAlpha(-1)`.
fn idle_refresh(e: &mut Engine, this: Ptr<CaravanMenu>) {
    typed_call!(
        crate::interface::FAMILY,
        0x0074_9740,
        crate::interface::caravan_menu::caravan_menu_update_caravan_flags(e, crate::word_as(this))
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0074_9a40,
        crate::interface::caravan_menu::caravan_menu_update_tile_alpha(
            e,
            crate::word_as(this),
            crate::word_as(-1i32)
        )
    );
}

/// The stick and key input of one `DoIdle` call (`[EBP-0x14]`,
/// `[EBP-0x28]` and their floats `[EBP-0x24]`, `[EBP-0x20]`).
struct IdleInput {
    x: i32,
    y: i32,
    x_bits: u32,
    y_bits: u32,
}

/// `0043d410` on three blocks (with the idle timer, or 0.0), then the
/// model with the first, the active deck (+0x18c) with the second and the
/// inactive deck (+0x188) with the third.
fn idle_update_decks(e: &mut Engine, this: Ptr<CaravanMenu>, blocks: [u32; 3], timed: bool) {
    for block in blocks {
        let bits = if timed { idle_time_bits(e) } else { 0 };
        idle_update_data(e, block, bits);
    }
    idle_update_model(e, blocks[0]);
    let active = e.mem.u32(this.addr() + ACTIVE_DECK_GEOMETRY);
    idle_update(e, active, blocks[1]);
    let inactive = e.mem.u32(this.addr() + INACTIVE_DECK_GEOMETRY);
    idle_update(e, inactive, blocks[2]);
}

/// `pActiveDeckAnimations[slot]` or `pInactiveDeckAnimations[slot]` is set.
fn idle_decks_present(e: &Engine, menu: u32, slot: u32) -> bool {
    e.mem.u32(menu + ACTIVE_DECK_ANIMATIONS + 4 * slot) != 0
        || e.mem.u32(menu + INACTIVE_DECK_ANIMATIONS + 4 * slot) != 0
}

/// Activates the two deck sequences of `slot` (active, then inactive).
fn idle_activate_decks(e: &mut Engine, menu: u32, slot: u32) {
    let manager = e.mem.u32(menu + ACTIVE_DECK_ANIM_MANAGER);
    let sequence = e.mem.u32(menu + ACTIVE_DECK_ANIMATIONS + 4 * slot);
    idle_activate(e, manager, sequence);
    let manager = e.mem.u32(menu + INACTIVE_DECK_ANIM_MANAGER);
    let sequence = e.mem.u32(menu + INACTIVE_DECK_ANIMATIONS + 4 * slot);
    idle_activate(e, manager, sequence);
}

/// Stops the two deck sequences of `slot` (active, then inactive).
fn idle_deactivate_decks(e: &mut Engine, menu: u32, slot: u32) {
    let manager = e.mem.u32(menu + ACTIVE_DECK_ANIM_MANAGER);
    let sequence = e.mem.u32(menu + ACTIVE_DECK_ANIMATIONS + 4 * slot);
    idle_deactivate(e, manager, sequence);
    let manager = e.mem.u32(menu + INACTIVE_DECK_ANIM_MANAGER);
    let sequence = e.mem.u32(menu + INACTIVE_DECK_ANIMATIONS + 4 * slot);
    idle_deactivate(e, manager, sequence);
}

/// The active deck sequence of `slot` has run.
fn idle_decks_reached(e: &mut Engine, menu: u32, slot: u32) -> bool {
    let sequence = e.mem.u32(menu + ACTIVE_DECK_ANIMATIONS + 4 * slot);
    idle_sequence_reached(e, sequence)
}

/// `SwapDeckBuildingTextures(ftol(meter value + offset), 0)`.
fn idle_swap_deck_textures(e: &mut Engine, this: Ptr<CaravanMenu>, value: f64) {
    let index = typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    )
    .into_ret()
    .i32();
    typed_call!(
        crate::interface::FAMILY,
        0x0074_b700,
        crate::interface::caravan_menu::caravan_menu_swap_deck_building_textures(
            e,
            crate::word_as(this),
            crate::word_as(index),
            crate::word_as(0u8)
        )
    );
}

/// The deck building states' end: state 0, both deck sequences of `slot`
/// stopped, `CAF_DISABLE_ALLCONTROLS` cleared, flags and alpha refreshed.
fn idle_finish_decks(e: &mut Engine, this: Ptr<CaravanMenu>, slot: u32) {
    e.set(this, CaravanMenu::eGameState, 0);
    idle_deactivate_decks(e, this.addr(), slot);
    typed_call!(
        crate::interface::FAMILY,
        0x0073_bab0,
        crate::interface::caravan_menu::caravan_menu_set_flag(
            e,
            crate::word_as(this),
            crate::word_as(CAF_DISABLE_ALLCONTROLS),
            crate::word_as(0u8)
        )
    );
    idle_refresh(e, this);
}

/// The deck building states' start: both sequences of `slot` activated,
/// `CAF_DISABLE_ALLCONTROLS` set, alpha refreshed.
fn idle_start_decks(e: &mut Engine, this: Ptr<CaravanMenu>, slot: u32) {
    idle_activate_decks(e, this.addr(), slot);
    typed_call!(
        crate::interface::FAMILY,
        0x0073_bab0,
        crate::interface::caravan_menu::caravan_menu_set_flag(
            e,
            crate::word_as(this),
            crate::word_as(CAF_DISABLE_ALLCONTROLS),
            crate::word_as(1u8)
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0074_9a40,
        crate::interface::caravan_menu::caravan_menu_update_tile_alpha(
            e,
            crate::word_as(this),
            crate::word_as(-1i32)
        )
    );
}

/// Decrements `iNumSteps`.
fn idle_step_down(e: &mut Engine, this: Ptr<CaravanMenu>) {
    let steps = e.get(this, CaravanMenu::iNumSteps);
    e.set(this, CaravanMenu::iNumSteps, steps.wrapping_sub(1));
}

// Typed from 00741500
/// `CaravanMenu::DoIdle` (vtable slot +0x2c, Xbox PDB): the menu's frame.
///
/// While a tutorial message is up (`bTutorial`) nothing runs unless the
/// menu is on top and the tutorial (`iTutorial`) has been shown, which
/// clears it. The idle timer (`011d9208`) adds the ticks since
/// `uiPrevIdleTick` (the word +0x14 of `011f6394`) over 1000.0 while the
/// game state stays the one it was counted for (`011d9204`), else restarts
/// at 0.0; off top the menu clears `CAF_ISONTOP` and stops (on top it sets
/// it). When the controls are read (`004b71d0`), the stick (controls
/// `00a23390` with 7 and 8) gives the x and y steps, zero within 7849.0, as
/// floats over 32767.0 (y negated). Off top or in the deck menu the
/// interface tile's trait `0xfa9` is set to 255.0. `CAF_MARKFORCLOSE`
/// moves an on-top menu to state 0x16 and stops; in the results menu a
/// timer past 1.0 in state 0 clears `CAF_DISABLE_ALLCONTROLS`.
///
/// Then each `eGameState` runs its step: 0 the input of the active menu
/// (deck meter steps, the hand card and track selection by keys and stick,
/// the results menu's buttons), 1 to 3 the camera intros (deck, game with
/// the track rectangles placed on screen, results), 4 the money drop, 5 to
/// 10 the deck building animations (navigate, add and remove, change deck,
/// wipe into the game), 11 to 14 dealing, discarding and placing cards,
/// 15, 17 and 18 track discards and jokers, 19 the next joker, 21 the turn
/// change (the opponent's move from `0074fdc0`), 22 the results, 23 the
/// closing fade. Each animation state starts its sequences when the timer
/// is 0.0, updates the animated objects with the timer, and ends when the
/// timer reaches the sequence's float (`00508100`).
///
/// The compiler left one block that never runs in state 0's deck meter
/// (behind `XOR EDX,EDX; JZ`); it is translated behind a constant
/// condition.
pub fn caravan_menu_do_idle(e: &mut Engine, this: Ptr<CaravanMenu>) {
    e.with_stack(DO_IDLE_FRAME, |e, frame| {
        do_idle_frame(e, this, frame.addr() + DO_IDLE_FRAME);
    });
}

/// `DoIdle`'s body; `ebp` is the frame base its stack locals sit under.
fn do_idle_frame(e: &mut Engine, this: Ptr<CaravanMenu>, ebp: u32) {
    let menu = this.addr();
    let on_top = is_top_menu(e, this);
    if e.get(this, CaravanMenu::bTutorial) != 0 {
        if !on_top {
            return;
        }
        let index = e.mem.u32(menu + TUTORIAL_INDEX);
        let interface = typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::platform_swap_word(e)
        )
        .into_ret()
        .u32();
        if !typed_call!(
            crate::interface::FAMILY,
            0x0071_8840,
            crate::interface::menu_navigation::interfacemanager_get_tutorial_message_count(
                e,
                crate::word_as(interface.wrapping_add(0x4d4)),
                crate::word_as(index)
            )
        )
        .into_ret()
        .bool()
        {
            return;
        }
        e.set(this, CaravanMenu::bTutorial, 0);
    }
    if e.get(this, CaravanMenu::uiPrevIdleTick) == 0 {
        reset_idle_time(e);
        e.set_global::<u32>(IDLE_TIME_STATE, 0);
        e.mem.set_u32(menu + SELECTION_DELAY, 0);
    } else if on_top {
        typed_call!(
            crate::interface::FAMILY,
            0x0073_bab0,
            crate::interface::caravan_menu::caravan_menu_set_flag(
                e,
                crate::word_as(this),
                crate::word_as(CAF_ISONTOP),
                crate::word_as(1u8)
            )
        );
        let tick = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(IDLE_TICK_SOURCE))
        )
        .into_ret()
        .u32();
        let elapsed = tick.wrapping_sub(e.get(this, CaravanMenu::uiPrevIdleTick)) as i32;
        if e.global::<u32>(IDLE_TIME_STATE) == e.get(this, CaravanMenu::eGameState) as u32 {
            let seconds = x87_div(f64::from(elapsed), e.global::<f64>(TICKS_PER_SECOND));
            let time = x87_add(seconds, x87_m32(e.global::<u32>(IDLE_TIME)));
            e.set_global::<u32>(IDLE_TIME, x87_store32(time));
        } else {
            reset_idle_time(e);
        }
    } else {
        typed_call!(
            crate::interface::FAMILY,
            0x0073_bab0,
            crate::interface::caravan_menu::caravan_menu_set_flag(
                e,
                crate::word_as(this),
                crate::word_as(CAF_ISONTOP),
                crate::word_as(0u8)
            )
        );
        return;
    }
    let mut input = IdleInput {
        x: 0,
        y: 0,
        x_bits: 0,
        y_bits: 0,
    };
    typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    let pad = typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
    .into_ret()
    .bool();
    if pad {
        let owner = e.global::<u32>(CONTROLS_OWNER);
        let controls = typed_call!(
            crate::game_update::FAMILY,
            0x0087_7720,
            crate::game_update::readers::controls(e, crate::word_as(owner))
        )
        .into_ret()
        .u32();
        input.x = typed_call!(
            crate::game_update::FAMILY,
            0x00a2_3390,
            crate::game_update::controls::axis_value(
                e,
                crate::word_as(controls),
                crate::word_as(0u32),
                crate::word_as(7u32)
            )
        )
        .into_ret()
        .i32();
        let owner = e.global::<u32>(CONTROLS_OWNER);
        let controls = typed_call!(
            crate::game_update::FAMILY,
            0x0087_7720,
            crate::game_update::readers::controls(e, crate::word_as(owner))
        )
        .into_ret()
        .u32();
        input.y = typed_call!(
            crate::game_update::FAMILY,
            0x00a2_3390,
            crate::game_update::controls::axis_value(
                e,
                crate::word_as(controls),
                crate::word_as(0u32),
                crate::word_as(8u32)
            )
        )
        .into_ret()
        .i32();
        let x_float = x87_store32(f64::from(input.x));
        let magnitude = typed_call!(
            crate::animation::FAMILY,
            0x0040_8820,
            crate::animation::bone::abs_of(e, crate::word_as(x_float))
        )
        .into_ret()
        .f64();
        let dead_zone = left_stick_dead_zone(e, 0x0074_16d6, STICK_DEAD_ZONE);
        if magnitude <= e.global::<f64>(dead_zone) {
            input.x = 0;
        }
        let range = e.global::<f64>(STICK_RANGE);
        input.x_bits = x87_store32(x87_div(f64::from(input.x), range));
        let y_float = x87_store32(f64::from(input.y));
        let magnitude = typed_call!(
            crate::animation::FAMILY,
            0x0040_8820,
            crate::animation::bone::abs_of(e, crate::word_as(y_float))
        )
        .into_ret()
        .f64();
        let dead_zone = left_stick_dead_zone(e, 0x0074_1705, STICK_DEAD_ZONE);
        if magnitude <= e.global::<f64>(dead_zone) {
            input.y = 0;
        }
        let range = e.global::<f64>(STICK_RANGE);
        input.y_bits = x87_store32(x87_div(f64::from(input.y.wrapping_neg()), range));
    }
    let tick = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(IDLE_TICK_SOURCE))
    )
    .into_ret()
    .u32();
    e.set(this, CaravanMenu::uiPrevIdleTick, tick);
    let state = e.get(this, CaravanMenu::eGameState);
    e.set_global::<u32>(IDLE_TIME_STATE, state as u32);
    if !on_top || e.get(this, CaravanMenu::eActiveMenu) == 1 {
        idle_reset_interface_tile(e);
    }
    if typed_call!(
        crate::interface::FAMILY,
        0x0074_0f10,
        crate::interface::caravan_menu::caravan_menu_has_flag(
            e,
            crate::word_as(this),
            crate::word_as(CAF_MARKFORCLOSE)
        )
    )
    .into_ret()
    .bool()
    {
        if on_top {
            typed_call!(
                crate::interface::FAMILY,
                0x0073_bab0,
                crate::interface::caravan_menu::caravan_menu_set_flag(
                    e,
                    crate::word_as(this),
                    crate::word_as(CAF_MARKFORCLOSE),
                    crate::word_as(0u8)
                )
            );
            e.set(this, CaravanMenu::eGameState, 0x16);
        }
        return;
    }
    if e.get(this, CaravanMenu::eActiveMenu) == 3
        && e.get(this, CaravanMenu::eGameState) == 0
        && idle_time(e) > e.global::<f64>(ONE_DOUBLE)
    {
        typed_call!(
            crate::interface::FAMILY,
            0x0073_bab0,
            crate::interface::caravan_menu::caravan_menu_set_flag(
                e,
                crate::word_as(this),
                crate::word_as(CAF_DISABLE_ALLCONTROLS),
                crate::word_as(0u8)
            )
        );
    }
    match e.get(this, CaravanMenu::eGameState) as u32 {
        0 => idle_input(e, this, &mut input),
        1 => idle_deck_intro(e, this, ebp),
        2 => idle_game_intro(e, this, ebp),
        3 => idle_results_intro(e, this, ebp),
        4 => idle_money_drop(e, this, ebp),
        5 => idle_navigate_forward(e, this, ebp),
        6 => idle_navigate_back(e, this, ebp),
        7 => idle_add_remove(e, this, ebp),
        8 => idle_change_deck_forward(e, this, ebp),
        9 => idle_change_deck_back(e, this, ebp),
        0xa => idle_deck_wipe(e, this, ebp),
        0xb => idle_intro_deal(e, this, ebp),
        0xc => idle_discard_card(e, this, ebp),
        0xd => idle_place_card(e, this, ebp),
        0xe => idle_redraw_card(e, this, ebp),
        0xf => idle_discard_track(e, this, ebp),
        0x11 => idle_remove_row(e, this, ebp),
        0x12 => idle_restore_row(e, this, ebp),
        0x13 => idle_next_joker(e, this),
        0x15 => idle_next_turn(e, this, ebp),
        0x16 => {
            typed_call!(
                crate::interface::FAMILY,
                0x0073_bab0,
                crate::interface::caravan_menu::caravan_menu_set_flag(
                    e,
                    crate::word_as(this),
                    crate::word_as(CAF_DISABLE_ALLCONTROLS),
                    crate::word_as(1u8)
                )
            );
            typed_call!(
                crate::interface::FAMILY,
                0x0074_0980,
                crate::interface::caravan_menu::caravan_menu_prepare_results_menu(
                    e,
                    crate::word_as(this)
                )
            );
            e.set(this, CaravanMenu::eGameState, 3);
        }
        0x17 => idle_closing(e, this),
        _ => {}
    }
}

/// State 0x17 (`CA_CLOSING_MENU`): unless the fade state (`0059bb30`, the
/// word +0x24) is 2, sets the interface tile's trait `0xfa9` to 255.0, the
/// menu tile's trait `0x1772` to 1 (`00700320`), starts the fade-out,
/// clears `pMe`, fades out at once when `011d9200` was set, and sets it.
fn idle_closing(e: &mut Engine, this: Ptr<CaravanMenu>) {
    if typed_call!(
        crate::forms::FAMILY,
        0x0059_bb30,
        crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(e, crate::word_as(this))
    )
    .into_ret()
    .u32()
        == 2
    {
        return;
    }
    idle_reset_interface_tile(e);
    let menu_tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(menu_tile),
            crate::word_as(0x1772u32),
            crate::word_as(1u32)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_d910,
        crate::dispatch::menu_archive::start_fade_out(e, crate::word_as(this))
    );
    e.set_global::<u32>(CARAVAN_MENU, 0);
    if e.global::<u8>(CLOSE_FADED_BYTE) != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_d9e0,
            crate::dispatch::menu_archive::hide_now(e, crate::word_as(this))
        );
    }
    e.set_global::<u8>(CLOSE_FADED_BYTE, 1);
}

/// State 1: the deck menu's camera intro (`pCameraAnimations[0]`), then
/// state 0 and the deck building help (tutorial 0x1f).
fn idle_deck_intro(e: &mut Engine, this: Ptr<CaravanMenu>, ebp: u32) {
    let menu = this.addr();
    if e.mem.u32(menu + CAMERA_ANIMATIONS) == 0 {
        return;
    }
    if idle_time_is_zero(e) {
        let manager = e.mem.u32(menu + CAMERA_ANIM_MANAGER);
        let sequence = e.mem.u32(menu + CAMERA_ANIMATIONS);
        idle_activate(e, manager, sequence);
        typed_call!(
            crate::interface::FAMILY,
            0x0073_bab0,
            crate::interface::caravan_menu::caravan_menu_set_flag(
                e,
                crate::word_as(this),
                crate::word_as(CAF_DISABLE_ALLCONTROLS),
                crate::word_as(1u8)
            )
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0074_9a40,
            crate::interface::caravan_menu::caravan_menu_update_tile_alpha(
                e,
                crate::word_as(this),
                crate::word_as(-1i32)
            )
        );
    }
    let block = ebp - 0x38;
    let bits = idle_time_bits(e);
    idle_update_data(e, block, bits);
    idle_update_model(e, block);
    let sequence = e.mem.u32(menu + CAMERA_ANIMATIONS);
    if !idle_sequence_reached(e, sequence) {
        return;
    }
    e.set(this, CaravanMenu::eGameState, 0);
    let manager = e.mem.u32(menu + CAMERA_ANIM_MANAGER);
    let sequence = e.mem.u32(menu + CAMERA_ANIMATIONS);
    idle_deactivate(e, manager, sequence);
    typed_call!(
        crate::interface::FAMILY,
        0x0073_bab0,
        crate::interface::caravan_menu::caravan_menu_set_flag(
            e,
            crate::word_as(this),
            crate::word_as(CAF_DISABLE_ALLCONTROLS),
            crate::word_as(0u8)
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0074_9a40,
        crate::interface::caravan_menu::caravan_menu_update_tile_alpha(
            e,
            crate::word_as(this),
            crate::word_as(-1i32)
        )
    );
    idle_tutorial(e, this, 0x1f, HELP_DECK_BUILDING);
}

/// Sets trait `0xfa1` of tile `index` to the float at `slot` (flag 1).
fn idle_place_track_rect(e: &mut Engine, this: Ptr<CaravanMenu>, index: u32, slot: u32) {
    let bits = x87_quiet_bits(e.mem.u32(slot));
    let target = tile(e, this, index);
    set_float_bits(e, target, 0xfa1, bits);
}

/// State 2: the game menu's intro (`pCameraAnimations[1]` with the two
/// hands' first sequences). At its start the flags are cleared, the
/// selection delay zeroed and the match sound played. At its end the
/// sequences stop, `CAF_TRACK_SETUP` is set and the six track value tiles
/// (23 to 28) are placed at the screen position of `Select1_01:0` of
/// `pTrackGrids[0]` (`WorldPtToScreenPt` on `sp3DCamera`) times the menu's
/// trait `0xfb1` (truncated) less 120.0, 265.0 apart; the track rectangles
/// get trait `0xfa3` 1, then state 0x15 and the starting caravans help
/// (tutorial 0x20).
fn idle_game_intro(e: &mut Engine, this: Ptr<CaravanMenu>, ebp: u32) {
    let menu = this.addr();
    if e.mem.u32(menu + CAMERA_ANIMATIONS + 4) == 0
        || e.mem.u32(menu + 0x294) == 0
        || e.mem.u32(menu + 0x2ac) == 0
    {
        return;
    }
    if idle_time_is_zero(e) {
        let manager = e.mem.u32(menu + CAMERA_ANIM_MANAGER);
        let sequence = e.mem.u32(menu + CAMERA_ANIMATIONS + 4);
        idle_activate(e, manager, sequence);
        typed_call!(
            crate::interface::FAMILY,
            0x0073_bb10,
            crate::interface::caravan_menu::caravan_menu_clear_flags(e, crate::word_as(this))
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0073_bab0,
            crate::interface::caravan_menu::caravan_menu_set_flag(
                e,
                crate::word_as(this),
                crate::word_as(CAF_DISABLE_ALLCONTROLS),
                crate::word_as(1u8)
            )
        );
        let manager = e.mem.u32(menu + HAND_ANIM_MANAGER);
        let sequence = e.mem.u32(menu + 0x294);
        idle_activate(e, manager, sequence);
        let manager = e.mem.u32(menu + HAND_ANIM_MANAGER + 4);
        let sequence = e.mem.u32(menu + 0x2ac);
        idle_activate(e, manager, sequence);
        e.mem.set_u32(menu + SELECTION_DELAY, 0);
        play_sound(e, START_MATCH_SOUND);
        typed_call!(
            crate::interface::FAMILY,
            0x0074_9a40,
            crate::interface::caravan_menu::caravan_menu_update_tile_alpha(
                e,
                crate::word_as(this),
                crate::word_as(-1i32)
            )
        );
    }
    let blocks = [ebp - 0x54, ebp - 0x48, ebp - 0x60];
    for block in blocks {
        let bits = idle_time_bits(e);
        idle_update_data(e, block, bits);
    }
    let hand = e.mem.u32(menu + HAND_GEOMETRY);
    idle_update(e, hand, blocks[1]);
    let hand = e.mem.u32(menu + HAND_GEOMETRY + 4);
    idle_update(e, hand, blocks[2]);
    idle_update_model(e, blocks[0]);
    let camera_sequence = e.mem.u32(menu + CAMERA_ANIMATIONS + 4);
    if !idle_sequence_reached(e, camera_sequence) {
        return;
    }
    let sequence = e.mem.u32(menu + 0x294);
    if !idle_sequence_reached(e, sequence) {
        return;
    }
    let sequence = e.mem.u32(menu + 0x2ac);
    if !idle_sequence_reached(e, sequence) {
        return;
    }
    let manager = e.mem.u32(menu + CAMERA_ANIM_MANAGER);
    let sequence = e.mem.u32(menu + CAMERA_ANIMATIONS + 4);
    idle_deactivate(e, manager, sequence);
    let manager = e.mem.u32(menu + HAND_ANIM_MANAGER);
    let sequence = e.mem.u32(menu + 0x294);
    idle_deactivate(e, manager, sequence);
    let manager = e.mem.u32(menu + HAND_ANIM_MANAGER + 4);
    let sequence = e.mem.u32(menu + 0x2ac);
    idle_deactivate(e, manager, sequence);
    typed_call!(
        crate::interface::FAMILY,
        0x0073_bab0,
        crate::interface::caravan_menu::caravan_menu_set_flag(
            e,
            crate::word_as(this),
            crate::word_as(CAF_TRACK_SETUP),
            crate::word_as(1u8)
        )
    );
    let x_slot = ebp - 0x68;
    let y_slot = ebp - 0x64;
    e.mem.set_u32(x_slot, 0);
    e.mem.set_u32(y_slot, 0);
    let root = tile(e, this, 2);
    let width = float_trait(e, root, 0xfb1);
    let width = typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, width)
    )
    .into_ret()
    .i32();
    let grids = e.mem.u32(menu + TRACK_GRIDS);
    let node = typed_call!(
        crate::dispatch::FAMILY,
        0x004a_ae30,
        crate::dispatch::forward::bipedanim_forward_find_object_by_name(
            e,
            crate::word_as(grids),
            crate::word_as(FIRST_SELECT_NAME)
        )
    )
    .addr();
    let tolerance = x87_quiet_bits(e.global::<u32>(PROJECTION_TOLERANCE));
    let point = typed_call!(
        crate::draw::FAMILY,
        0x0045_bb80,
        crate::draw::packet::world_translate(e, crate::word_as(node))
    )
    .into_ret()
    .u32();
    let camera = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, CAMERA_POINTER)
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_fc50,
        crate::nimain::camera::world_pt_to_screen_pt(
            e,
            crate::word_as(camera),
            crate::word_as(point),
            crate::word_as(x_slot),
            crate::word_as(y_slot),
            crate::word_as(tolerance)
        )
    );
    let left = x87_sub(
        x87_mul(f64::from(width), x87_m32(e.mem.u32(x_slot))),
        e.global::<f64>(TRACK_RECT_LEFT),
    );
    e.mem.set_u32(x_slot, x87_store32(left));
    idle_place_track_rect(e, this, 0x17, x_slot);
    idle_place_track_rect(e, this, 0x1c, x_slot);
    let next = x87_add(x87_m32(e.mem.u32(x_slot)), e.global::<f64>(TRACK_RECT_STEP));
    e.mem.set_u32(x_slot, x87_store32(next));
    idle_place_track_rect(e, this, 0x18, x_slot);
    idle_place_track_rect(e, this, 0x1b, x_slot);
    let next = x87_add(x87_m32(e.mem.u32(x_slot)), e.global::<f64>(TRACK_RECT_STEP));
    e.mem.set_u32(x_slot, x87_store32(next));
    idle_place_track_rect(e, this, 0x19, x_slot);
    idle_place_track_rect(e, this, 0x1a, x_slot);
    for name in [NPC_TRACK_RECT_NAME, PLAYER_TRACK_RECT_NAME] {
        let root = tile(e, this, 2);
        let rect = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_8b20,
            crate::dispatch::tile::find_by_path(e, crate::word_as(root), crate::word_as(name))
        )
        .addr();
        typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(rect),
                crate::word_as(0xfa3u32),
                crate::word_as(1u32)
            )
        );
    }
    idle_refresh(e, this);
    e.set(this, CaravanMenu::eGameState, 0x15);
    idle_tutorial(e, this, 0x20, HELP_STARTING_CARAVANS);
}

/// State 3: the results menu's camera intro (`pCameraAnimations[2]`),
/// then state 0 in the results menu (`eActiveMenu` 3) with `CAF_AI`
/// cleared and tile 35's caption from setting `011d372c`.
fn idle_results_intro(e: &mut Engine, this: Ptr<CaravanMenu>, ebp: u32) {
    let menu = this.addr();
    if e.mem.u32(menu + CAMERA_ANIMATIONS + 8) == 0 {
        return;
    }
    if idle_time_is_zero(e) {
        let manager = e.mem.u32(menu + CAMERA_ANIM_MANAGER);
        let sequence = e.mem.u32(menu + CAMERA_ANIMATIONS + 8);
        idle_activate(e, manager, sequence);
        typed_call!(
            crate::interface::FAMILY,
            0x0073_bab0,
            crate::interface::caravan_menu::caravan_menu_set_flag(
                e,
                crate::word_as(this),
                crate::word_as(CAF_DISABLE_ALLCONTROLS),
                crate::word_as(1u8)
            )
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0074_9a40,
            crate::interface::caravan_menu::caravan_menu_update_tile_alpha(
                e,
                crate::word_as(this),
                crate::word_as(-1i32)
            )
        );
    }
    let block = ebp - 0x80;
    let bits = idle_time_bits(e);
    idle_update_data(e, block, bits);
    idle_update_model(e, block);
    let sequence = e.mem.u32(menu + CAMERA_ANIMATIONS + 8);
    if !idle_sequence_reached(e, sequence) {
        return;
    }
    e.set(this, CaravanMenu::eGameState, 0);
    e.set(this, CaravanMenu::eActiveMenu, 3);
    let manager = e.mem.u32(menu + CAMERA_ANIM_MANAGER);
    let sequence = e.mem.u32(menu + CAMERA_ANIMATIONS + 8);
    idle_deactivate(e, manager, sequence);
    typed_call!(
        crate::interface::FAMILY,
        0x0073_bab0,
        crate::interface::caravan_menu::caravan_menu_set_flag(
            e,
            crate::word_as(this),
            crate::word_as(CAF_AI),
            crate::word_as(0u8)
        )
    );
    set_caption(e, this, 0x23, RESULTS_CAPTION_SETTING);
    idle_refresh(e, this);
}

/// State 4: the money drop. At its start the funds sound plays; the bills
/// and coins from `iBillIndexToAnim` and `iCoinIndexToAnim` on are updated
/// with the timer; past 1.0 the indexes move to the lists' ends and the
/// state returns to 0.
fn idle_money_drop(e: &mut Engine, this: Ptr<CaravanMenu>, ebp: u32) {
    let menu = this.addr();
    if idle_time_is_zero(e) {
        typed_call!(
            crate::interface::FAMILY,
            0x0073_bab0,
            crate::interface::caravan_menu::caravan_menu_set_flag(
                e,
                crate::word_as(this),
                crate::word_as(CAF_DISABLE_ALLCONTROLS),
                crate::word_as(1u8)
            )
        );
        play_sound(e, FUNDS_DROP_SOUND);
    }
    let mut index = e.mem.u32(menu + BILL_INDEX_TO_ANIM);
    while index < array_size(e, menu + LIST_OF_BILLS) {
        let bits = idle_time_bits(e);
        let block = idle_update_data(e, ebp - 0x3c0, bits);
        let bill = array_element(e, menu + LIST_OF_BILLS, index);
        idle_update(e, bill, block);
        index = index.wrapping_add(1);
    }
    let mut index = e.mem.u32(menu + COIN_INDEX_TO_ANIM);
    while index < array_size(e, menu + LIST_OF_COINS) {
        let bits = idle_time_bits(e);
        let block = idle_update_data(e, ebp - 0x3cc, bits);
        let coin = array_element(e, menu + LIST_OF_COINS, index);
        idle_update(e, coin, block);
        index = index.wrapping_add(1);
    }
    if idle_time(e) > e.global::<f64>(ONE_DOUBLE) {
        typed_call!(
            crate::interface::FAMILY,
            0x0073_bab0,
            crate::interface::caravan_menu::caravan_menu_set_flag(
                e,
                crate::word_as(this),
                crate::word_as(CAF_DISABLE_ALLCONTROLS),
                crate::word_as(0u8)
            )
        );
        let bills = array_size(e, menu + LIST_OF_BILLS);
        e.mem.set_u32(menu + BILL_INDEX_TO_ANIM, bills);
        let coins = array_size(e, menu + LIST_OF_COINS);
        e.mem.set_u32(menu + COIN_INDEX_TO_ANIM, coins);
        e.set(this, CaravanMenu::eGameState, 0);
    }
}

/// State 5: the deck navigates forward (`iNumSteps` steps, deck slot 0).
fn idle_navigate_forward(e: &mut Engine, this: Ptr<CaravanMenu>, ebp: u32) {
    let menu = this.addr();
    if !idle_decks_present(e, menu, 0) {
        return;
    }
    if idle_time_is_zero(e) {
        idle_start_decks(e, this, 0);
        idle_step_down(e, this);
        play_sound(e, NAVIGATE_SOUND);
    }
    idle_update_decks(e, this, [ebp - 0xa0, ebp - 0x94, ebp - 0xac], true);
    if !idle_decks_reached(e, menu, 0) {
        return;
    }
    let value = idle_meter_value(e, this);
    let steps = e.get(this, CaravanMenu::iNumSteps);
    idle_swap_deck_textures(e, this, x87_sub(value, f64::from(steps)));
    idle_update_decks(e, this, [ebp - 0xc4, ebp - 0xb8, ebp - 0xd0], false);
    if e.get(this, CaravanMenu::iNumSteps) <= 0 {
        idle_finish_decks(e, this, 0);
    } else {
        reset_idle_time(e);
        idle_step_down(e, this);
    }
    e.mem.set_u32(menu + PENDING_KEY, 0);
}

/// State 6: the deck navigates back (deck slot 1).
fn idle_navigate_back(e: &mut Engine, this: Ptr<CaravanMenu>, ebp: u32) {
    let menu = this.addr();
    if !idle_decks_present(e, menu, 1) {
        return;
    }
    if idle_time_is_zero(e) {
        idle_start_decks(e, this, 1);
        idle_step_down(e, this);
        let value = idle_meter_value(e, this);
        let steps = e.get(this, CaravanMenu::iNumSteps);
        idle_swap_deck_textures(e, this, x87_add(value, f64::from(steps)));
        play_sound(e, NAVIGATE_SOUND);
    }
    idle_update_decks(e, this, [ebp - 0xe8, ebp - 0xdc, ebp - 0xf4], true);
    if !idle_decks_reached(e, menu, 1) {
        return;
    }
    if e.get(this, CaravanMenu::iNumSteps) <= 0 {
        idle_finish_decks(e, this, 1);
    } else {
        reset_idle_time(e);
        // The exe tests iNumSteps again (unchanged, so above 0 here): the
        // first branch, which would stop the forward deck sequences,
        // cannot run.
        if e.get(this, CaravanMenu::iNumSteps) <= 0 {
            idle_finish_decks(e, this, 0);
        } else {
            reset_idle_time(e);
            idle_step_down(e, this);
        }
    }
    e.mem.set_u32(menu + PENDING_KEY, 0);
}

/// State 7: a card is added to or removed from the deck (deck slot 2);
/// at the end `0074af70(0xb)` and the objects updated at 0.0.
fn idle_add_remove(e: &mut Engine, this: Ptr<CaravanMenu>, ebp: u32) {
    let menu = this.addr();
    if !idle_decks_present(e, menu, 2) {
        return;
    }
    if idle_time_is_zero(e) {
        idle_start_decks(e, this, 2);
        play_sound(e, ADD_REMOVE_SOUND);
    }
    idle_update_decks(e, this, [ebp - 0x154, ebp - 0x148, ebp - 0x160], true);
    if !idle_decks_reached(e, menu, 2) {
        return;
    }
    e.set(this, CaravanMenu::eGameState, 0);
    typed_call!(
        crate::interface::FAMILY,
        0x0074_af70,
        crate::interface::caravan_menu::fn_0074af70(
            e,
            crate::word_as(this),
            crate::word_as(0xbu32)
        )
    );
    idle_update_decks(e, this, [ebp - 0x178, ebp - 0x16c, ebp - 0x184], false);
    idle_deactivate_decks(e, menu, 2);
    typed_call!(
        crate::interface::FAMILY,
        0x0073_bab0,
        crate::interface::caravan_menu::caravan_menu_set_flag(
            e,
            crate::word_as(this),
            crate::word_as(CAF_DISABLE_ALLCONTROLS),
            crate::word_as(0u8)
        )
    );
    idle_refresh(e, this);
}

/// State 8: the deck changes forward (deck slot 3; the textures swap at
/// the start).
fn idle_change_deck_forward(e: &mut Engine, this: Ptr<CaravanMenu>, ebp: u32) {
    let menu = this.addr();
    if !idle_decks_present(e, menu, 3) {
        return;
    }
    if idle_time_is_zero(e) {
        let value = idle_meter_value(e, this);
        idle_swap_deck_textures(e, this, value);
        idle_start_decks(e, this, 3);
        play_sound(e, CHANGE_DECK_SOUND);
    }
    idle_update_decks(e, this, [ebp - 0x10c, ebp - 0x100, ebp - 0x118], true);
    if !idle_decks_reached(e, menu, 3) {
        return;
    }
    idle_finish_decks(e, this, 3);
    e.mem.set_u32(menu + PENDING_KEY, 0);
}

/// State 9: the deck changes back (deck slot 4; the textures swap at the
/// end).
fn idle_change_deck_back(e: &mut Engine, this: Ptr<CaravanMenu>, ebp: u32) {
    let menu = this.addr();
    if !idle_decks_present(e, menu, 4) {
        return;
    }
    if idle_time_is_zero(e) {
        idle_start_decks(e, this, 4);
        play_sound(e, CHANGE_DECK_SOUND);
    }
    idle_update_decks(e, this, [ebp - 0x130, ebp - 0x124, ebp - 0x13c], true);
    if !idle_decks_reached(e, menu, 4) {
        return;
    }
    e.set(this, CaravanMenu::eGameState, 0);
    let value = idle_meter_value(e, this);
    idle_swap_deck_textures(e, this, value);
    idle_deactivate_decks(e, menu, 4);
    typed_call!(
        crate::interface::FAMILY,
        0x0073_bab0,
        crate::interface::caravan_menu::caravan_menu_set_flag(
            e,
            crate::word_as(this),
            crate::word_as(CAF_DISABLE_ALLCONTROLS),
            crate::word_as(0u8)
        )
    );
    idle_refresh(e, this);
    e.mem.set_u32(menu + PENDING_KEY, 0);
}

/// State 10: the deck wipes into the game (deck slot 5); at the end
/// `0074af70(0xb)`, the byte +0xe86 set, `CAF_AI` set and
/// `PrepareGameMenu`.
fn idle_deck_wipe(e: &mut Engine, this: Ptr<CaravanMenu>, ebp: u32) {
    let menu = this.addr();
    if !idle_decks_present(e, menu, 5) {
        return;
    }
    if idle_time_is_zero(e) {
        idle_start_decks(e, this, 5);
        play_sound(e, CHANGE_DECK_SOUND);
    }
    idle_update_decks(e, this, [ebp - 0x19c, ebp - 0x190, ebp - 0x1a8], true);
    if !idle_decks_reached(e, menu, 5) {
        return;
    }
    e.set(this, CaravanMenu::eGameState, 0);
    typed_call!(
        crate::interface::FAMILY,
        0x0074_af70,
        crate::interface::caravan_menu::fn_0074af70(
            e,
            crate::word_as(this),
            crate::word_as(0xbu32)
        )
    );
    idle_update_decks(e, this, [ebp - 0x1c0, ebp - 0x1b4, ebp - 0x1cc], true);
    let manager = e.mem.u32(menu + ACTIVE_DECK_ANIM_MANAGER);
    let sequence = e.mem.u32(menu + ACTIVE_DECK_ANIMATIONS + 0x14);
    idle_deactivate(e, manager, sequence);
    let manager = e.mem.u32(menu + INACTIVE_DECK_ANIM_MANAGER);
    let sequence = e.mem.u32(menu + INACTIVE_DECK_ANIMATIONS + 0x14);
    idle_deactivate(e, manager, sequence);
    e.mem.set_u8(menu + BYTE_E86, 1);
    typed_call!(
        crate::interface::FAMILY,
        0x0073_bab0,
        crate::interface::caravan_menu::caravan_menu_set_flag(
            e,
            crate::word_as(this),
            crate::word_as(CAF_AI),
            crate::word_as(1u8)
        )
    );
    idle_refresh(e, this);
    typed_call!(
        crate::interface::FAMILY,
        0x0073_ea90,
        crate::interface::caravan_menu_play::caravan_menu_prepare_game_menu(
            e,
            crate::word_as(this)
        )
    );
}

/// `CAF_AI` as the side index (0 the player, 1 the opponent).
fn idle_side(e: &mut Engine, this: Ptr<CaravanMenu>) -> u32 {
    u32::from(
        typed_call!(
            crate::interface::FAMILY,
            0x0074_0f10,
            crate::interface::caravan_menu::caravan_menu_has_flag(
                e,
                crate::word_as(this),
                crate::word_as(CAF_AI)
            )
        )
        .into_ret()
        .bool(),
    )
}

/// The hand cards' redraw after a deal, discard or placement: when the
/// side's track 2 (player) or track 3 (opponent) list is filled
/// (`(size(+0xc24) != 0 && !CAF_AI) || (size(+0xc94) != 0 && CAF_AI)`)
/// the hand textures are updated with `CAF_TRACK_SETUP` and the side's
/// hand sequence 1 is run to 0.0 (and, from the deal, with both lists
/// filled on the player's side `CAF_TRACK_SETUP` is cleared and the
/// contract war help shown, tutorial 0x21); otherwise the textures are
/// updated with 1 and the side's start sequence 0 is run to 0.0. Then all
/// the side's hand sequences stop.
fn idle_redraw_hand(
    e: &mut Engine,
    this: Ptr<CaravanMenu>,
    side: u32,
    blocks: [u32; 2],
    from_deal: bool,
) {
    let menu = this.addr();
    let filled = if array_size(e, menu + 0xc24) != 0
        && !typed_call!(
            crate::interface::FAMILY,
            0x0074_0f10,
            crate::interface::caravan_menu::caravan_menu_has_flag(
                e,
                crate::word_as(this),
                crate::word_as(CAF_AI)
            )
        )
        .into_ret()
        .bool()
    {
        true
    } else {
        array_size(e, menu + 0xc94) != 0
            && typed_call!(
                crate::interface::FAMILY,
                0x0074_0f10,
                crate::interface::caravan_menu::caravan_menu_has_flag(
                    e,
                    crate::word_as(this),
                    crate::word_as(CAF_AI)
                )
            )
            .into_ret()
            .bool()
    };
    if filled {
        let setup = u32::from(
            typed_call!(
                crate::interface::FAMILY,
                0x0074_0f10,
                crate::interface::caravan_menu::caravan_menu_has_flag(
                    e,
                    crate::word_as(this),
                    crate::word_as(CAF_TRACK_SETUP)
                )
            )
            .into_ret()
            .bool(),
        );
        let player = u8::from(
            !typed_call!(
                crate::interface::FAMILY,
                0x0074_0f10,
                crate::interface::caravan_menu::caravan_menu_has_flag(
                    e,
                    crate::word_as(this),
                    crate::word_as(CAF_AI)
                )
            )
            .into_ret()
            .bool(),
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0074_d730,
            crate::interface::caravan_menu::caravan_menu_update_game_hand_textures(
                e,
                crate::word_as(this),
                crate::word_as(player),
                crate::word_as(setup)
            )
        );
        let manager = hand_manager(e, menu, side);
        let sequence = e.mem.u32(hand_animation(menu, side, 1));
        idle_activate(e, manager, sequence);
        idle_update_data(e, blocks[0], 0);
        let hand = hand_geometry(e, menu, side);
        idle_update(e, hand, blocks[0]);
        let manager = hand_manager(e, menu, side);
        let sequence = e.mem.u32(hand_animation(menu, side, 1));
        idle_deactivate(e, manager, sequence);
        if from_deal
            && !typed_call!(
                crate::interface::FAMILY,
                0x0074_0f10,
                crate::interface::caravan_menu::caravan_menu_has_flag(
                    e,
                    crate::word_as(this),
                    crate::word_as(CAF_AI)
                )
            )
            .into_ret()
            .bool()
            && array_size(e, menu + 0xc24) != 0
            && array_size(e, menu + 0xc94) != 0
        {
            typed_call!(
                crate::interface::FAMILY,
                0x0073_bab0,
                crate::interface::caravan_menu::caravan_menu_set_flag(
                    e,
                    crate::word_as(this),
                    crate::word_as(CAF_TRACK_SETUP),
                    crate::word_as(0u8)
                )
            );
            idle_tutorial(e, this, 0x21, HELP_CONTRACT_WAR);
        }
    } else {
        let player = u8::from(
            !typed_call!(
                crate::interface::FAMILY,
                0x0074_0f10,
                crate::interface::caravan_menu::caravan_menu_has_flag(
                    e,
                    crate::word_as(this),
                    crate::word_as(CAF_AI)
                )
            )
            .into_ret()
            .bool(),
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0074_d730,
            crate::interface::caravan_menu::caravan_menu_update_game_hand_textures(
                e,
                crate::word_as(this),
                crate::word_as(player),
                crate::word_as(1u32)
            )
        );
        let manager = hand_manager(e, menu, side);
        let sequence = e.mem.u32(start_animation(menu, side, 0));
        idle_activate(e, manager, sequence);
        idle_update_data(e, blocks[1], 0);
        let hand = hand_geometry(e, menu, side);
        idle_update(e, hand, blocks[1]);
        let manager = hand_manager(e, menu, side);
        let sequence = e.mem.u32(start_animation(menu, side, 0));
        idle_deactivate(e, manager, sequence);
    }
    let manager = hand_manager(e, menu, side);
    typed_call!(
        crate::animation::FAMILY,
        0x0048_fef0,
        crate::animation::anim_object::deactivate_all(
            e,
            crate::word_as(manager),
            crate::word_as(0u32)
        )
    );
}

/// State 11 (`CA_GAME_INTRO_DEAL_ANIM`): the selected start card is dealt
/// onto the selected track card (`0074df90` first, the player's selection
/// cleared, the confirm sound). At the end the hand is redrawn, the
/// opponent's last hand card selected, the deck count shown, state 0x15.
fn idle_intro_deal(e: &mut Engine, this: Ptr<CaravanMenu>, ebp: u32) {
    let menu = this.addr();
    let side = idle_side(e, this);
    let selected = e.mem.u32(menu + 0xe2c);
    if e.mem.u32(start_animation(menu, side, selected)) == 0
        || selected_track_animation(e, menu) == 0
    {
        return;
    }
    if idle_time_is_zero(e) {
        typed_call!(
            crate::interface::FAMILY,
            0x0074_df90,
            crate::interface::caravan_menu::fn_0074df90(e, crate::word_as(this))
        );
        let manager = hand_manager(e, menu, side);
        let selected = e.mem.u32(menu + 0xe2c);
        let sequence = e.mem.u32(start_animation(menu, side, selected));
        idle_activate(e, manager, sequence);
        let manager = selected_track_manager(e, menu);
        let sequence = selected_track_animation(e, menu);
        idle_activate(e, manager, sequence);
        if side == 0 {
            typed_call!(
                crate::interface::FAMILY,
                0x0074_e480,
                crate::interface::caravan_menu::caravan_menu_select_deck_card(
                    e,
                    crate::word_as(this),
                    crate::word_as(1u8)
                )
            );
        }
        typed_call!(
            crate::interface::FAMILY,
            0x0073_bab0,
            crate::interface::caravan_menu::caravan_menu_set_flag(
                e,
                crate::word_as(this),
                crate::word_as(CAF_DISABLE_ALLCONTROLS),
                crate::word_as(1u8)
            )
        );
        e.mem.set_u32(menu + SELECTION_DELAY, 0);
        play_sound(e, CONFIRM_ADD_TO_DECK_SOUND);
    }
    let bits = idle_time_bits(e);
    idle_update_data(e, ebp - 0x1e8, bits);
    let hand = hand_geometry(e, menu, side);
    idle_update(e, hand, ebp - 0x1e8);
    let bits = idle_time_bits(e);
    idle_update_data(e, ebp - 0x1dc, bits);
    let track = e.mem.u32(menu + 0xe30);
    let row = e.mem.u32(menu + 0xe34);
    let geometry = track_geometry(e, menu, track, row);
    idle_update(e, geometry, ebp - 0x1dc);
    let selected = e.mem.u32(menu + 0xe2c);
    let sequence = e.mem.u32(start_animation(menu, side, selected));
    if !idle_sequence_reached(e, sequence) {
        return;
    }
    let sequence = selected_track_animation(e, menu);
    if !idle_sequence_reached(e, sequence) {
        return;
    }
    let manager = hand_manager(e, menu, side);
    let selected = e.mem.u32(menu + 0xe2c);
    let sequence = e.mem.u32(start_animation(menu, side, selected));
    idle_deactivate(e, manager, sequence);
    let manager = selected_track_manager(e, menu);
    let sequence = selected_track_animation(e, menu);
    idle_deactivate(e, manager, sequence);
    idle_redraw_hand(e, this, side, [ebp - 0x1f4, ebp - 0x204], true);
    if side == 1 {
        idle_select_last_hand_card(e, this);
        idle_check_hand_card(e, this);
    }
    idle_show_deck_count(e, this, side);
    idle_refresh(e, this);
    e.set(this, CaravanMenu::eGameState, 0x15);
}

/// State 12: the selected start card is discarded (the remove sound). At
/// the end the hand is redrawn, the player's last hand card selected
/// (player side), the deck count shown; on the opponent's side state 0x15,
/// else state 0 with `CAF_DISABLE_ALLCONTROLS` cleared.
fn idle_discard_card(e: &mut Engine, this: Ptr<CaravanMenu>, ebp: u32) {
    let menu = this.addr();
    let side = idle_side(e, this);
    let selected = e.mem.u32(menu + 0xe2c);
    if e.mem.u32(start_animation(menu, side, selected)) == 0 {
        return;
    }
    if idle_time_is_zero(e) {
        let manager = hand_manager(e, menu, side);
        let selected = e.mem.u32(menu + 0xe2c);
        let sequence = e.mem.u32(start_animation(menu, side, selected));
        idle_activate(e, manager, sequence);
        if side == 0 {
            typed_call!(
                crate::interface::FAMILY,
                0x0074_e480,
                crate::interface::caravan_menu::caravan_menu_select_deck_card(
                    e,
                    crate::word_as(this),
                    crate::word_as(1u8)
                )
            );
        }
        typed_call!(
            crate::interface::FAMILY,
            0x0073_bab0,
            crate::interface::caravan_menu::caravan_menu_set_flag(
                e,
                crate::word_as(this),
                crate::word_as(CAF_DISABLE_ALLCONTROLS),
                crate::word_as(1u8)
            )
        );
        e.mem.set_u32(menu + SELECTION_DELAY, 0);
        play_sound(e, REMOVE_CARD_SOUND);
    }
    let bits = idle_time_bits(e);
    idle_update_data(e, ebp - 0x214, bits);
    let hand = hand_geometry(e, menu, side);
    idle_update(e, hand, ebp - 0x214);
    let selected = e.mem.u32(menu + 0xe2c);
    let sequence = e.mem.u32(start_animation(menu, side, selected));
    if !idle_sequence_reached(e, sequence) {
        return;
    }
    let manager = hand_manager(e, menu, side);
    let selected = e.mem.u32(menu + 0xe2c);
    let sequence = e.mem.u32(start_animation(menu, side, selected));
    idle_deactivate(e, manager, sequence);
    idle_redraw_hand(e, this, side, [ebp - 0x220, ebp - 0x22c], false);
    if side == 0 {
        idle_select_last_hand_card(e, this);
        idle_check_hand_card(e, this);
    }
    idle_show_deck_count(e, this, side);
    idle_refresh(e, this);
    if typed_call!(
        crate::interface::FAMILY,
        0x0074_0f10,
        crate::interface::caravan_menu::caravan_menu_has_flag(
            e,
            crate::word_as(this),
            crate::word_as(CAF_AI)
        )
    )
    .into_ret()
    .bool()
    {
        e.set(this, CaravanMenu::eGameState, 0x15);
    } else {
        e.set(this, CaravanMenu::eGameState, 0);
        typed_call!(
            crate::interface::FAMILY,
            0x0073_bab0,
            crate::interface::caravan_menu::caravan_menu_set_flag(
                e,
                crate::word_as(this),
                crate::word_as(CAF_DISABLE_ALLCONTROLS),
                crate::word_as(0u8)
            )
        );
    }
}

/// The word +0xb4 of `pSelectedCard` (`008d80e0`).
fn selected_card_b4(e: &mut Engine, menu: u32) -> u32 {
    let card = e.mem.u32(menu + SELECTED_CARD);
    typed_call!(
        crate::ai::FAMILY,
        0x008d_80e0,
        crate::ai::operations::dialogue_package_get_target_of_conversation(e, crate::word_as(card))
    )
    .addr()
}

/// State 13 (`CA_GAME_PLACECARD_ANIM`): the selected hand card (or, with
/// no next card for the side, the start card) is placed onto the selected
/// track card. At the end the hand textures are updated and the side's
/// hand sequence 1 run to 0.0; on the opponent's side, unless the placed
/// card's word +0xb4 is 12 or 15, the player's last hand card is selected.
/// A placed 12 or 15 shows the deck count and moves to state 0x11 (12) or
/// 0x13 (15): for 0x13 every other track card (rows until an empty one)
/// whose word +0xb4 matches the track's first card (or, when that is 1,
/// whose word +0xb8 matches) has its row appended to the track's
/// `jokerLocations`, and `iSelectedTrack` is cleared. Otherwise the deck
/// count is shown and state 0x15 follows.
fn idle_place_card(e: &mut Engine, this: Ptr<CaravanMenu>, ebp: u32) {
    let menu = this.addr();
    let side = idle_side(e, this);
    let selected = e.mem.u32(menu + 0xe2c);
    if e.mem
        .u32(hand_animation(menu, side, selected).wrapping_add(4))
        == 0
        || selected_track_animation(e, menu) == 0
    {
        return;
    }
    if idle_time_is_zero(e) {
        typed_call!(
            crate::interface::FAMILY,
            0x0074_df90,
            crate::interface::caravan_menu::fn_0074df90(e, crate::word_as(this))
        );
        let next = if side == 0 {
            e.mem.u32(menu + NEXT_PLAYER_CARD)
        } else {
            e.mem.u32(menu + NEXT_NPC_CARD)
        };
        let manager = hand_manager(e, menu, side);
        let selected = e.mem.u32(menu + 0xe2c);
        let sequence = if next == u32::MAX {
            e.mem.u32(start_animation(menu, side, selected))
        } else {
            e.mem
                .u32(hand_animation(menu, side, selected).wrapping_add(4))
        };
        idle_activate(e, manager, sequence);
        let manager = selected_track_manager(e, menu);
        let sequence = selected_track_animation(e, menu);
        idle_activate(e, manager, sequence);
        if side == 0 {
            typed_call!(
                crate::interface::FAMILY,
                0x0074_e480,
                crate::interface::caravan_menu::caravan_menu_select_deck_card(
                    e,
                    crate::word_as(this),
                    crate::word_as(1u8)
                )
            );
        }
        typed_call!(
            crate::interface::FAMILY,
            0x0073_bab0,
            crate::interface::caravan_menu::caravan_menu_set_flag(
                e,
                crate::word_as(this),
                crate::word_as(CAF_DISABLE_ALLCONTROLS),
                crate::word_as(1u8)
            )
        );
        e.mem.set_u32(menu + SELECTION_DELAY, 0);
        play_sound(e, CONFIRM_ADD_TO_TRACK_SOUND);
    }
    let bits = idle_time_bits(e);
    idle_update_data(e, ebp - 0x248, bits);
    let hand = hand_geometry(e, menu, side);
    idle_update(e, hand, ebp - 0x248);
    let bits = idle_time_bits(e);
    idle_update_data(e, ebp - 0x23c, bits);
    let track = e.mem.u32(menu + 0xe30);
    let row = e.mem.u32(menu + 0xe34);
    let geometry = track_geometry(e, menu, track, row);
    idle_update(e, geometry, ebp - 0x23c);
    let selected = e.mem.u32(menu + 0xe2c);
    let sequence = e.mem.u32(hand_animation(menu, side, selected));
    if !idle_sequence_reached(e, sequence) {
        return;
    }
    let sequence = selected_track_animation(e, menu);
    if !idle_sequence_reached(e, sequence) {
        return;
    }
    let manager = hand_manager(e, menu, side);
    let selected = e.mem.u32(menu + 0xe2c);
    let sequence = e
        .mem
        .u32(hand_animation(menu, side, selected).wrapping_add(4));
    idle_deactivate(e, manager, sequence);
    let manager = selected_track_manager(e, menu);
    let sequence = selected_track_animation(e, menu);
    idle_deactivate(e, manager, sequence);
    let setup = u32::from(
        typed_call!(
            crate::interface::FAMILY,
            0x0074_0f10,
            crate::interface::caravan_menu::caravan_menu_has_flag(
                e,
                crate::word_as(this),
                crate::word_as(CAF_TRACK_SETUP)
            )
        )
        .into_ret()
        .bool(),
    );
    let player = u8::from(
        !typed_call!(
            crate::interface::FAMILY,
            0x0074_0f10,
            crate::interface::caravan_menu::caravan_menu_has_flag(
                e,
                crate::word_as(this),
                crate::word_as(CAF_AI)
            )
        )
        .into_ret()
        .bool(),
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0074_d730,
        crate::interface::caravan_menu::caravan_menu_update_game_hand_textures(
            e,
            crate::word_as(this),
            crate::word_as(player),
            crate::word_as(setup)
        )
    );
    let manager = hand_manager(e, menu, side);
    let sequence = e.mem.u32(hand_animation(menu, side, 1));
    idle_activate(e, manager, sequence);
    idle_update_data(e, ebp - 0x254, 0);
    let hand = hand_geometry(e, menu, side);
    idle_update(e, hand, ebp - 0x254);
    let manager = hand_manager(e, menu, side);
    let sequence = e.mem.u32(hand_animation(menu, side, 1));
    idle_deactivate(e, manager, sequence);
    if side == 1 && selected_card_b4(e, menu) != 0xc && selected_card_b4(e, menu) != 0xf {
        idle_select_last_hand_card(e, this);
        idle_check_hand_card(e, this);
    } else if selected_card_b4(e, menu) == 0xc || selected_card_b4(e, menu) == 0xf {
        idle_show_deck_count(e, this, side);
        let next = if selected_card_b4(e, menu) != 0xc {
            0x13
        } else {
            0x11
        };
        e.set(this, CaravanMenu::eGameState, next);
        if e.get(this, CaravanMenu::eGameState) == 0x13 {
            idle_collect_jokers(e, this, ebp);
        }
        return;
    }
    idle_show_deck_count(e, this, side);
    idle_refresh(e, this);
    e.set(this, CaravanMenu::eGameState, 0x15);
}

/// State 13's joker search: the first card of the selected track row
/// gives a suit (its word +0xb4) and a value (+0xb8); for each track and
/// row up to the first empty row, a card other than the selected one whose
/// +0xb4 matches (or, for suit 1, whose +0xb8 matches) has its row (the
/// stack local at `EBP-0x264`) appended to the track's `jokerLocations`.
/// Clears `iSelectedTrack`.
fn idle_collect_jokers(e: &mut Engine, this: Ptr<CaravanMenu>, ebp: u32) {
    let menu = this.addr();
    let track = e.mem.u32(menu + 0xe30);
    let row = e.mem.u32(menu + 0xe34);
    let suit = card_b4(e, card_track(menu, track, row), 0);
    let track = e.mem.u32(menu + 0xe30);
    let row = e.mem.u32(menu + 0xe34);
    let value = card_b8(e, card_track(menu, track, row), 0);
    let row_slot = ebp - 0x264;
    for track in 0..6u32 {
        e.mem.set_u32(row_slot, 0);
        while e.mem.i32(row_slot) < 7 {
            let row = e.mem.u32(row_slot);
            let cards = card_track(menu, track, row);
            if array_size(e, cards) == 0 {
                break;
            }
            let matches = if suit != 1 {
                card_b4(e, cards, 0) == suit
            } else {
                card_b8(e, cards, 0) == value
            };
            if matches && (track != e.mem.u32(menu + 0xe30) || row != e.mem.u32(menu + 0xe34)) {
                let locations = menu.wrapping_add(track << 4) + JOKER_LOCATIONS;
                typed_call!(
                    crate::ai::FAMILY,
                    0x007c_b2e0,
                    crate::ai::components::hitdata_update_array_reserve_slot(
                        e,
                        crate::word_as(locations),
                        crate::word_as(row_slot)
                    )
                );
            }
            let row = e.mem.u32(row_slot);
            e.mem.set_u32(row_slot, row.wrapping_add(1));
        }
    }
    e.mem.set_u32(menu + 0xe30, 0);
}

/// State 14: the selected hand card is redrawn (with no next card for the
/// side the start card, with the remove sound; else the hand card, with
/// the add-remove sound). At the end the hand textures are updated (player
/// side for side 0, flag 0), the side's hand sequence 1 run to 0.0, the
/// deck count shown, state 0x15, the player's last hand card made the
/// selection (selected for the opponent without `CAF_TRACK_SETUP` or the
/// player with it).
fn idle_redraw_card(e: &mut Engine, this: Ptr<CaravanMenu>, ebp: u32) {
    let menu = this.addr();
    let side = idle_side(e, this);
    let selected = e.mem.u32(menu + 0xe2c);
    if e.mem
        .u32(hand_animation(menu, side, selected).wrapping_add(4))
        == 0
    {
        return;
    }
    if idle_time_is_zero(e) {
        let next = if side == 0 {
            e.mem.u32(menu + NEXT_PLAYER_CARD)
        } else {
            e.mem.u32(menu + NEXT_NPC_CARD)
        };
        let manager = hand_manager(e, menu, side);
        let selected = e.mem.u32(menu + 0xe2c);
        if next == u32::MAX {
            let sequence = e.mem.u32(start_animation(menu, side, selected));
            idle_activate(e, manager, sequence);
            play_sound(e, REMOVE_CARD_SOUND);
        } else {
            let sequence = e
                .mem
                .u32(hand_animation(menu, side, selected).wrapping_add(4));
            idle_activate(e, manager, sequence);
            play_sound(e, ADD_REMOVE_CARD_SOUND);
        }
        if side == 0 {
            typed_call!(
                crate::interface::FAMILY,
                0x0074_e480,
                crate::interface::caravan_menu::caravan_menu_select_deck_card(
                    e,
                    crate::word_as(this),
                    crate::word_as(1u8)
                )
            );
        }
        typed_call!(
            crate::interface::FAMILY,
            0x0073_bab0,
            crate::interface::caravan_menu::caravan_menu_set_flag(
                e,
                crate::word_as(this),
                crate::word_as(CAF_DISABLE_ALLCONTROLS),
                crate::word_as(1u8)
            )
        );
        e.mem.set_u32(menu + SELECTION_DELAY, 0);
    }
    let bits = idle_time_bits(e);
    idle_update_data(e, ebp - 0x274, bits);
    let hand = hand_geometry(e, menu, side);
    idle_update(e, hand, ebp - 0x274);
    let selected = e.mem.u32(menu + 0xe2c);
    let sequence = e.mem.u32(hand_animation(menu, side, selected));
    if !idle_sequence_reached(e, sequence) {
        return;
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0074_d730,
        crate::interface::caravan_menu::caravan_menu_update_game_hand_textures(
            e,
            crate::word_as(this),
            crate::word_as(u8::from(side == 0)),
            crate::word_as(0u32)
        )
    );
    let manager = hand_manager(e, menu, side);
    let selected = e.mem.u32(menu + 0xe2c);
    let sequence = e
        .mem
        .u32(hand_animation(menu, side, selected).wrapping_add(4));
    idle_deactivate(e, manager, sequence);
    let manager = hand_manager(e, menu, side);
    let sequence = e.mem.u32(hand_animation(menu, side, 1));
    idle_activate(e, manager, sequence);
    idle_update_data(e, ebp - 0x280, 0);
    let hand = hand_geometry(e, menu, side);
    idle_update(e, hand, ebp - 0x280);
    let manager = hand_manager(e, menu, side);
    let sequence = e.mem.u32(hand_animation(menu, side, 1));
    idle_deactivate(e, manager, sequence);
    idle_refresh(e, this);
    idle_show_deck_count(e, this, side);
    e.set(this, CaravanMenu::eGameState, 0x15);
    let size = array_size(e, menu + PLAYER_HAND);
    e.mem.set_u32(menu + 0xe2c, size.wrapping_sub(1));
    idle_check_hand_card(e, this);
    let opponent_side = side == 1
        && !typed_call!(
            crate::interface::FAMILY,
            0x0074_0f10,
            crate::interface::caravan_menu::caravan_menu_has_flag(
                e,
                crate::word_as(this),
                crate::word_as(CAF_TRACK_SETUP)
            )
        )
        .into_ret()
        .bool();
    if opponent_side
        || (side == 0
            && typed_call!(
                crate::interface::FAMILY,
                0x0074_0f10,
                crate::interface::caravan_menu::caravan_menu_has_flag(
                    e,
                    crate::word_as(this),
                    crate::word_as(CAF_TRACK_SETUP)
                )
            )
            .into_ret()
            .bool())
    {
        typed_call!(
            crate::interface::FAMILY,
            0x0074_e480,
            crate::interface::caravan_menu::caravan_menu_select_deck_card(
                e,
                crate::word_as(this),
                crate::word_as(0u8)
            )
        );
    }
}

/// Activates sequence `which` of column `iSelectedColumn` on every row
/// from `first` of the selected track whose card list holds more cards than
/// the column; answers how many.
fn idle_activate_column(e: &mut Engine, menu: u32, first: u32, which: u32) -> i32 {
    let mut count = 0;
    let mut row = first as i32;
    while row < 7 {
        let track = e.mem.u32(menu + 0xe30);
        let cards = array_size(e, card_track(menu, track, row as u32)) as i32;
        if cards > e.mem.i32(menu + 0xe38) {
            let track = e.mem.u32(menu + 0xe30);
            let column = e.mem.u32(menu + 0xe38);
            let sequence = e
                .mem
                .u32(track_animation(menu, track, row as u32, column, which));
            let manager = track_manager(e, menu, track, row as u32);
            idle_activate(e, manager, sequence);
            count += 1;
        }
        row += 1;
    }
    count
}

/// Stops sequence `which` of column `iSelectedColumn` on every row from
/// `first` of the selected track.
fn idle_deactivate_column(e: &mut Engine, menu: u32, first: u32, which: u32) {
    let mut row = first as i32;
    while row < 7 {
        let track = e.mem.u32(menu + 0xe30);
        let column = e.mem.u32(menu + 0xe38);
        let sequence = e
            .mem
            .u32(track_animation(menu, track, row as u32, column, which));
        let manager = track_manager(e, menu, track, row as u32);
        idle_deactivate(e, manager, sequence);
        row += 1;
    }
}

/// Updates the selected track's geometry with the timer from row `first`
/// until an empty row (`block` the stack block).
fn idle_update_track_rows(e: &mut Engine, menu: u32, first: u32, block: u32) {
    let mut row = first as i32;
    while row < 7 {
        let track = e.mem.u32(menu + 0xe30);
        if array_size(e, card_track(menu, track, row as u32)) == 0 {
            break;
        }
        let bits = idle_time_bits(e);
        let data = idle_update_data(e, block, bits);
        let track = e.mem.u32(menu + 0xe30);
        let geometry = track_geometry(e, menu, track, row as u32);
        idle_update(e, geometry, data);
        row += 1;
    }
}

/// While nothing was activated and `iSelectedColumn` is above 0: one column
/// down, its sequence 1 activated from row `first`.
fn idle_next_column_down(e: &mut Engine, menu: u32, first_row: u32, count: &mut i32) {
    while *count == 0 && e.mem.i32(menu + 0xe38) > 0 {
        let column = e.mem.i32(menu + 0xe38);
        e.mem.set_u32(menu + 0xe38, column.wrapping_sub(1) as u32);
        let first = if first_row == u32::MAX {
            e.mem.u32(menu + 0xe34)
        } else {
            first_row
        };
        *count += idle_activate_column(e, menu, first, 1);
    }
}

/// State 15 (`CA_GAME_DISCARDTRACK_ANIM`): the selected track's cards go,
/// column by column from the top (sequence 1). When none is left the
/// track's seven card lists are released (`008454f0`), state 0x15, the
/// player's last hand card selected on the opponent's turn, the track's
/// value updated and `CAF_DESTROY_TRACK` and `CAF_SELECT_TRACK` cleared.
fn idle_discard_track(e: &mut Engine, this: Ptr<CaravanMenu>, ebp: u32) {
    let menu = this.addr();
    let track = e.mem.u32(menu + 0xe30);
    if e.mem.u32(track_animation(menu, track, 0, 0, 1)) == 0 {
        return;
    }
    let mut count = 0;
    if idle_time_is_zero(e) {
        e.mem.set_u32(menu + 0xe38, 4);
        idle_next_column_down(e, menu, 0, &mut count);
        typed_call!(
            crate::interface::FAMILY,
            0x0073_bab0,
            crate::interface::caravan_menu::caravan_menu_set_flag(
                e,
                crate::word_as(this),
                crate::word_as(CAF_DISABLE_ALLCONTROLS),
                crate::word_as(1u8)
            )
        );
        e.mem.set_u32(menu + SELECTION_DELAY, 0);
        play_sound(e, REMOVE_CARD_SOUND);
    }
    idle_update_track_rows(e, menu, 0, ebp - 0x468);
    let track = e.mem.u32(menu + 0xe30);
    let column = e.mem.u32(menu + 0xe38);
    let sequence = e.mem.u32(track_animation(menu, track, 0, column, 1));
    if !idle_sequence_passed(e, sequence) {
        return;
    }
    idle_deactivate_column(e, menu, 0, 1);
    idle_next_column_down(e, menu, 0, &mut count);
    if count != 0 {
        reset_idle_time(e);
        return;
    }
    for row in 0..7 {
        let track = e.mem.u32(menu + 0xe30);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0084_54f0,
            crate::dispatch::refs::array_clear(
                e,
                crate::word_as(card_track(menu, track, row)),
                crate::word_as(1u32)
            )
        );
    }
    e.set(this, CaravanMenu::eGameState, 0x15);
    if typed_call!(
        crate::interface::FAMILY,
        0x0074_0f10,
        crate::interface::caravan_menu::caravan_menu_has_flag(
            e,
            crate::word_as(this),
            crate::word_as(CAF_AI)
        )
    )
    .into_ret()
    .bool()
    {
        idle_select_last_hand_card(e, this);
    }
    let track = e.mem.u32(menu + 0xe30);
    typed_call!(
        crate::interface::FAMILY,
        0x0074_ee70,
        crate::interface::caravan_menu::caravan_menu_update_track_value(
            e,
            crate::word_as(this),
            crate::word_as(track)
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0073_bab0,
        crate::interface::caravan_menu::caravan_menu_set_flag(
            e,
            crate::word_as(this),
            crate::word_as(CAF_DESTROY_TRACK),
            crate::word_as(0u8)
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0073_bab0,
        crate::interface::caravan_menu::caravan_menu_set_flag(
            e,
            crate::word_as(this),
            crate::word_as(CAF_SELECT_TRACK),
            crate::word_as(0u8)
        )
    );
}

/// Moves the selected track's rows from `first` up by one (rows 0 to 5):
/// each row's list is released and refilled from the next row's cards,
/// `0074e220(track, row, index)` for each.
fn idle_shift_rows(e: &mut Engine, this: Ptr<CaravanMenu>, first: i32) {
    let menu = this.addr();
    let mut row = first;
    while row < 6 {
        let track = e.mem.u32(menu + 0xe30);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0084_54f0,
            crate::dispatch::refs::array_clear(
                e,
                crate::word_as(card_track(menu, track, row as u32)),
                crate::word_as(1u32)
            )
        );
        let track = e.mem.u32(menu + 0xe30);
        let source = card_track(menu, track, row.wrapping_add(1) as u32);
        let mut index = 0u32;
        while index < array_size(e, source) {
            let slot = array_slot(e, source, index);
            let track = e.mem.u32(menu + 0xe30);
            typed_call!(
                crate::ai::FAMILY,
                0x007c_b2e0,
                crate::ai::components::hitdata_update_array_reserve_slot(
                    e,
                    crate::word_as(card_track(menu, track, row as u32)),
                    crate::word_as(slot)
                )
            );
            let track = e.mem.u32(menu + 0xe30);
            typed_call!(
                crate::interface::FAMILY,
                0x0074_e220,
                crate::interface::caravan_menu::fn_0074e220(
                    e,
                    crate::word_as(this),
                    crate::word_as(track),
                    crate::word_as(row as u32),
                    crate::word_as(index)
                )
            );
            index = index.wrapping_add(1);
        }
        row += 1;
    }
}

/// State 17: the selected row and the rows after it go (column by column,
/// sequence 1). When none is left the rows move up: without `CAF_JOKER`
/// once from the selected row (the last row released); with it from each
/// joker location in turn (`jokerLocations` of the track, its first entry
/// removed each round, one lower when past the previous start). Then
/// state 0x12.
fn idle_remove_row(e: &mut Engine, this: Ptr<CaravanMenu>, ebp: u32) {
    let menu = this.addr();
    let track = e.mem.u32(menu + 0xe30);
    let row = e.mem.u32(menu + 0xe34);
    if e.mem.u32(track_animation(menu, track, row, 0, 1)) == 0 {
        return;
    }
    let mut count = 0;
    if idle_time_is_zero(e) {
        e.mem.set_u32(menu + 0xe38, 4);
        idle_next_column_down(e, menu, u32::MAX, &mut count);
        typed_call!(
            crate::interface::FAMILY,
            0x0073_bab0,
            crate::interface::caravan_menu::caravan_menu_set_flag(
                e,
                crate::word_as(this),
                crate::word_as(CAF_DISABLE_ALLCONTROLS),
                crate::word_as(1u8)
            )
        );
    }
    let first = e.mem.u32(menu + 0xe34);
    idle_update_track_rows(e, menu, first, ebp - 0x474);
    let track = e.mem.u32(menu + 0xe30);
    let row = e.mem.u32(menu + 0xe34);
    let column = e.mem.u32(menu + 0xe38);
    let sequence = e.mem.u32(track_animation(menu, track, row, column, 1));
    if !idle_sequence_passed(e, sequence) {
        return;
    }
    let first = e.mem.u32(menu + 0xe34);
    idle_deactivate_column(e, menu, first, 1);
    idle_next_column_down(e, menu, u32::MAX, &mut count);
    if count != 0 {
        reset_idle_time(e);
        return;
    }
    if !typed_call!(
        crate::interface::FAMILY,
        0x0074_0f10,
        crate::interface::caravan_menu::caravan_menu_has_flag(
            e,
            crate::word_as(this),
            crate::word_as(CAF_JOKER)
        )
    )
    .into_ret()
    .bool()
    {
        let first = e.mem.i32(menu + 0xe34);
        idle_shift_rows(e, this, first);
        let track = e.mem.u32(menu + 0xe30);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0084_54f0,
            crate::dispatch::refs::array_clear(
                e,
                crate::word_as(card_track(menu, track, 6)),
                crate::word_as(1u32)
            )
        );
    } else {
        let mut more = true;
        let mut start = e.mem.i32(menu + 0xe34);
        while more {
            idle_shift_rows(e, this, start);
            let track = e.mem.u32(menu + 0xe30);
            let locations = menu.wrapping_add(track << 4) + JOKER_LOCATIONS;
            typed_call!(
                crate::ai::FAMILY,
                0x006b_f8f0,
                crate::ai::methods::bs_simple_array_item_change_remove(
                    e,
                    crate::word_as(locations),
                    crate::word_as(0u32),
                    crate::word_as(1u32)
                )
            );
            let track = e.mem.u32(menu + 0xe30);
            let locations = menu.wrapping_add(track << 4) + JOKER_LOCATIONS;
            if array_size(e, locations) != 0 {
                let previous = start;
                let track = e.mem.u32(menu + 0xe30);
                let locations = menu.wrapping_add(track << 4) + JOKER_LOCATIONS;
                start = array_element(e, locations, 0) as i32;
                if start > previous {
                    start = start.wrapping_sub(1);
                }
            } else {
                more = false;
            }
        }
    }
    e.set(this, CaravanMenu::eGameState, 0x12);
}

/// While nothing was activated and `iSelectedColumn` is below 4: one column
/// up, its sequence 0 activated from the selected row.
fn idle_next_column_up(e: &mut Engine, menu: u32, count: &mut i32) {
    while *count == 0 && e.mem.i32(menu + 0xe38) < 4 {
        let column = e.mem.i32(menu + 0xe38);
        e.mem.set_u32(menu + 0xe38, column.wrapping_add(1) as u32);
        let first = e.mem.u32(menu + 0xe34);
        *count += idle_activate_column(e, menu, first, 0);
    }
}

/// State 18: the moved rows come back, column by column from the bottom
/// (sequence 0; nothing to show skips the animation). When done the
/// track's value is updated and the state is 0x13 with `CAF_JOKER`, else
/// 0x15. The caravan flags are updated each frame.
fn idle_restore_row(e: &mut Engine, this: Ptr<CaravanMenu>, ebp: u32) {
    let menu = this.addr();
    let track = e.mem.u32(menu + 0xe30);
    let row = e.mem.u32(menu + 0xe34);
    if e.mem.u32(track_animation(menu, track, row, 0, 0)) == 0 {
        return;
    }
    let mut count = 0;
    let mut skip = false;
    if idle_time_is_zero(e) {
        e.mem.set_u32(menu + 0xe38, u32::MAX);
        idle_next_column_up(e, menu, &mut count);
        if count == 0 {
            skip = true;
        }
        typed_call!(
            crate::interface::FAMILY,
            0x0073_bab0,
            crate::interface::caravan_menu::caravan_menu_set_flag(
                e,
                crate::word_as(this),
                crate::word_as(CAF_DISABLE_ALLCONTROLS),
                crate::word_as(1u8)
            )
        );
    }
    if !skip {
        let first = e.mem.u32(menu + 0xe34);
        idle_update_track_rows(e, menu, first, ebp - 0x480);
    }
    let done = skip || {
        let track = e.mem.u32(menu + 0xe30);
        let row = e.mem.u32(menu + 0xe34);
        let column = e.mem.u32(menu + 0xe38);
        let sequence = e.mem.u32(track_animation(menu, track, row, column, 0));
        idle_sequence_passed(e, sequence)
    };
    if done {
        if !skip {
            let first = e.mem.u32(menu + 0xe34);
            idle_deactivate_column(e, menu, first, 0);
            idle_next_column_up(e, menu, &mut count);
        }
        if count != 0 {
            reset_idle_time(e);
        } else {
            let track = e.mem.u32(menu + 0xe30);
            typed_call!(
                crate::interface::FAMILY,
                0x0074_ee70,
                crate::interface::caravan_menu::caravan_menu_update_track_value(
                    e,
                    crate::word_as(this),
                    crate::word_as(track)
                )
            );
            if typed_call!(
                crate::interface::FAMILY,
                0x0074_0f10,
                crate::interface::caravan_menu::caravan_menu_has_flag(
                    e,
                    crate::word_as(this),
                    crate::word_as(CAF_JOKER)
                )
            )
            .into_ret()
            .bool()
            {
                e.set(this, CaravanMenu::eGameState, 0x13);
            } else {
                e.set(this, CaravanMenu::eGameState, 0x15);
            }
        }
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0074_9740,
        crate::interface::caravan_menu::caravan_menu_update_caravan_flags(e, crate::word_as(this))
    );
}

/// State 19: the next track with joker locations (from `iSelectedTrack`)
/// becomes the selection (its first location the row) and state 0x11;
/// without one state 0x15 and `CAF_JOKER` cleared.
fn idle_next_joker(e: &mut Engine, this: Ptr<CaravanMenu>) {
    let menu = this.addr();
    typed_call!(
        crate::interface::FAMILY,
        0x0073_bab0,
        crate::interface::caravan_menu::caravan_menu_set_flag(
            e,
            crate::word_as(this),
            crate::word_as(CAF_JOKER),
            crate::word_as(1u8)
        )
    );
    while e.mem.i32(menu + 0xe30) < 6 {
        let track = e.mem.u32(menu + 0xe30);
        let locations = menu.wrapping_add(track << 4) + JOKER_LOCATIONS;
        if array_size(e, locations) != 0 {
            break;
        }
        let track = e.mem.u32(menu + 0xe30);
        e.mem.set_u32(menu + 0xe30, track.wrapping_add(1));
    }
    if e.mem.i32(menu + 0xe30) >= 6 {
        e.set(this, CaravanMenu::eGameState, 0x15);
        typed_call!(
            crate::interface::FAMILY,
            0x0073_bab0,
            crate::interface::caravan_menu::caravan_menu_set_flag(
                e,
                crate::word_as(this),
                crate::word_as(CAF_JOKER),
                crate::word_as(0u8)
            )
        );
    } else {
        let track = e.mem.u32(menu + 0xe30);
        let locations = menu.wrapping_add(track << 4) + JOKER_LOCATIONS;
        let row = array_element(e, locations, 0);
        e.mem.set_u32(menu + 0xe34, row);
        e.set(this, CaravanMenu::eGameState, 0x11);
    }
}

/// The pending key `DoKey` left (`PENDING_KEY`) as a step: up and down
/// set y to -1 and 1, right and left x to 1 and -1 (and, with `floats`,
/// the float steps to the same; -1.0 from `01012054`), clearing the key.
fn idle_pending_key(e: &mut Engine, menu: u32, input: &mut IdleInput, floats: bool) {
    let key = e.mem.u32(menu + PENDING_KEY);
    if key == KEY_UP {
        e.mem.set_u32(menu + PENDING_KEY, 0);
        input.y = -1;
        if floats {
            input.y_bits = x87_quiet_bits(e.global::<u32>(MINUS_ONE_FLOAT));
        }
    } else if key == KEY_DOWN {
        e.mem.set_u32(menu + PENDING_KEY, 0);
        input.y = 1;
        if floats {
            input.y_bits = 1.0f32.to_bits();
        }
    } else if key == KEY_RIGHT {
        e.mem.set_u32(menu + PENDING_KEY, 0);
        input.x = 1;
        if floats {
            input.x_bits = 1.0f32.to_bits();
        }
    } else if key == KEY_LEFT {
        e.mem.set_u32(menu + PENDING_KEY, 0);
        input.x = -1;
        if floats {
            input.x_bits = x87_quiet_bits(e.global::<u32>(MINUS_ONE_FLOAT));
        }
    }
}

/// State 0 (`DoIdle`'s input step) of the active menu, then
/// `UpdateCaravanFlags` and `UpdateTileAlpha(-1)`.
fn idle_input(e: &mut Engine, this: Ptr<CaravanMenu>, input: &mut IdleInput) {
    match e.get(this, CaravanMenu::eActiveMenu) {
        1 => idle_deck_input(e, this, input),
        2 => idle_game_input(e, this, input),
        3 => {
            let owner = e.global::<u32>(CONTROLS_OWNER);
            let controls = typed_call!(
                crate::game_update::FAMILY,
                0x0087_7720,
                crate::game_update::readers::controls(e, crate::word_as(owner))
            )
            .into_ret()
            .u32();
            let mut pressed = typed_call!(
                crate::game_update::FAMILY,
                0x00a2_3a50,
                crate::game_update::controls::mouse_state(
                    e,
                    crate::word_as(controls),
                    crate::word_as(0u32),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .u32()
                != 0;
            if !pressed {
                let owner = e.global::<u32>(CONTROLS_OWNER);
                let controls = typed_call!(
                    crate::game_update::FAMILY,
                    0x0087_7720,
                    crate::game_update::readers::controls(e, crate::word_as(owner))
                )
                .into_ret()
                .u32();
                pressed = typed_call!(
                    crate::game_update::FAMILY,
                    0x00a2_3a50,
                    crate::game_update::controls::mouse_state(
                        e,
                        crate::word_as(controls),
                        crate::word_as(1u32),
                        crate::word_as(1u32)
                    )
                )
                .into_ret()
                .u32()
                    != 0;
            }
            if pressed {
                e.vcall(this.addr(), 0x38, &args![9u32, 0u32]);
            }
        }
        _ => {}
    }
    idle_refresh(e, this);
}

/// The deck menu's input: the stick's x moves the deck meter by its sign
/// (states 5 and 6 with one step); with the controls not read
/// (`004b71d0`), a release of the meter (`pim`'s float +0x48 back to 0.0
/// after a press, `iPrevValue` the value at the press) moves by the
/// difference (states 5 or 6 for 1 to 4 steps, 8 or 9 for more), and a
/// press records the value and `00747d00`'s position. In state 0, only when
/// `004b71d0` is false, the pending key or stick steps the meter by x every 0.25 s.
fn idle_deck_input(e: &mut Engine, this: Ptr<CaravanMenu>, input: &mut IdleInput) {
    let menu = this.addr();
    if input.x != 0 {
        let value = idle_meter_value(e, this);
        let magnitude = typed_call!(
            crate::pathing::FAMILY,
            0x0040_8840,
            crate::pathing::point::abs(e, crate::word_as(x87_quiet_bits(input.x_bits)))
        )
        .into_ret()
        .f64();
        let sum = x87_add(x87_div(x87_m32(input.x_bits), magnitude), value);
        let index = typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, sum)
        )
        .into_ret()
        .i32();
        if index >= 0 && (index as u32) < e.get(this, CaravanMenu::iTotalCards) {
            e.set(this, CaravanMenu::iNumSteps, 1);
            idle_set_meter(e, this, index);
            let next = if x87_m32(input.x_bits) > e.global::<f64>(ZERO_DOUBLE) {
                5
            } else {
                6
            };
            e.set(this, CaravanMenu::eGameState, next);
        }
    }
    if !typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
    .into_ret()
    .bool()
    {
        let interface = e.global::<u32>(CARAVAN_INTERFACE);
        let level = typed_call!(
            crate::sky::FAMILY,
            0x0063_9aa0,
            crate::sky::precipitation::float_at_48(e, crate::word_as(interface))
        )
        .into_ret()
        .f64();
        if level == e.global::<f64>(ZERO_DOUBLE)
            && e.mem.u8(menu + BYTE_E85) != 0
            && e.get(this, CaravanMenu::eActiveMenu) == 1
        {
            e.set(this, CaravanMenu::iNumSteps, 0);
            e.mem.set_u8(menu + BYTE_E85, 0);
            let value = idle_meter_value(e, this);
            let current = typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, value)
            )
            .into_ret()
            .i32();
            let moved = current.wrapping_sub(e.get(this, CaravanMenu::iPrevValue));
            // `XOR EDX,EDX; JZ`: the compiler's jump past this block is
            // always taken, so the block never runs.
            let folded = 0u32;
            if moved == 0 && folded != 0 {
                idle_meter_drag(e, this);
            } else if moved <= -1 {
                if moved > -5 {
                    e.set(this, CaravanMenu::iNumSteps, moved.wrapping_neg());
                    e.set(this, CaravanMenu::eGameState, 6);
                } else {
                    e.set(this, CaravanMenu::eGameState, 9);
                }
            } else if moved >= 1 {
                if moved < 5 {
                    e.set(this, CaravanMenu::iNumSteps, moved);
                    e.set(this, CaravanMenu::eGameState, 5);
                } else {
                    e.set(this, CaravanMenu::eGameState, 8);
                }
            }
            e.set(this, CaravanMenu::iPrevValue, current);
        } else if e.mem.u8(menu + BYTE_E85) == 0 {
            let interface = e.global::<u32>(CARAVAN_INTERFACE);
            let level = typed_call!(
                crate::sky::FAMILY,
                0x0063_9aa0,
                crate::sky::precipitation::float_at_48(e, crate::word_as(interface))
            )
            .into_ret()
            .f64();
            if level > e.global::<f64>(ZERO_DOUBLE) {
                let value = idle_meter_value(e, this);
                let current = typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_62c0,
                    crate::crt::math::ftol2_sse(e, value)
                )
                .into_ret()
                .i32();
                e.set(this, CaravanMenu::iPrevValue, current);
                e.mem.set_u8(menu + BYTE_E85, 1);
                let interface = e.global::<u32>(CARAVAN_INTERFACE);
                let position = typed_call!(
                    crate::interface::FAMILY,
                    0x0074_7d00,
                    crate::interface::caravan_menu::fn_00747d00(
                        e,
                        crate::word_as(Ptr::<()>::new(interface))
                    )
                )
                .into_ret()
                .i32();
                e.set(this, CaravanMenu::iPrevXLocation, position);
            }
        }
    } else {
        // 0074728b JNZ 0074779f: the rest of the deck input is skipped; `idle_input` goes on
        // to `idle_refresh`, the exe's tail at 00747c72.
        return;
    }
    if e.get(this, CaravanMenu::eGameState) != 0 {
        return;
    }
    idle_pending_key(e, menu, input, false);
    if input.x == 0 && input.y == 0 {
        return;
    }
    let tick = f64::from(e.get(this, CaravanMenu::uiPrevIdleTick));
    let since = x87_sub(tick, x87_m32(e.mem.u32(menu + SELECTION_DELAY)));
    if since <= e.global::<f64>(SELECTION_REPEAT) || since.is_nan() {
        return;
    }
    let tick = f64::from(e.get(this, CaravanMenu::uiPrevIdleTick));
    e.mem.set_u32(menu + SELECTION_DELAY, x87_store32(tick));
    if e.get(this, CaravanMenu::eActiveMenu) != 1 || input.x == 0 {
        return;
    }
    let value = idle_meter_value(e, this);
    let index = typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, x87_add(value, f64::from(input.x)))
    )
    .into_ret()
    .i32();
    if index >= 0 && (index as u32) < e.get(this, CaravanMenu::iTotalCards) {
        idle_set_meter(e, this, index);
        let next = i32::from(input.x <= 0) + 5;
        e.set(this, CaravanMenu::eGameState, next);
        e.set(this, CaravanMenu::iNumSteps, 1);
    }
}

/// The block of the deck meter's release that the compiler made
/// unreachable (`00747335` to `00747497`): the step is the screen width
/// over `iTotalCards` (truncated); the drag since the press
/// (`00747d00` less `iPrevXLocation`, the first call's result unused)
/// over the negated step moves the meter, clamped to 0 and `iTotalCards`
/// (states 5 or 6 with the steps for under 5, 8 or 9 otherwise).
fn idle_meter_drag(e: &mut Engine, this: Ptr<CaravanMenu>) {
    let width = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_5d40,
        crate::interface::interface_manager::interface_manager_get_screen_width(e)
    ))
    .f64();
    let total = f64::from(e.get(this, CaravanMenu::iTotalCards));
    let step = typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, x87_div(width, total))
    )
    .into_ret()
    .i32();
    let interface = e.global::<u32>(CARAVAN_INTERFACE);
    typed_call!(
        crate::interface::FAMILY,
        0x0074_7d00,
        crate::interface::caravan_menu::fn_00747d00(e, crate::word_as(Ptr::<()>::new(interface)))
    );
    let interface = e.global::<u32>(CARAVAN_INTERFACE);
    let position = typed_call!(
        crate::interface::FAMILY,
        0x0074_7d00,
        crate::interface::caravan_menu::fn_00747d00(e, crate::word_as(Ptr::<()>::new(interface)))
    )
    .into_ret()
    .i32();
    let mut moved = position.wrapping_sub(e.get(this, CaravanMenu::iPrevXLocation));
    moved = moved.wrapping_div(step.wrapping_neg());
    if moved != 0 {
        let total = e.get(this, CaravanMenu::iTotalCards);
        let target = e.get(this, CaravanMenu::iPrevValue).wrapping_add(moved);
        let raised = typed_call!(
            crate::forms::FAMILY,
            0x0064_7b70,
            crate::forms::methods::object_get_3(e, crate::word_as(target), crate::word_as(0u32))
        )
        .into_ret()
        .i32();
        let clamped = typed_call!(
            crate::forms::FAMILY,
            0x004a_8f20,
            crate::forms::methods::object_get_2(e, crate::word_as(raised), crate::word_as(total))
        )
        .into_ret()
        .i32();
        idle_set_meter(e, this, clamped);
        if typed_call!(
            crate::dispatch::FAMILY,
            0x00ec_7d40,
            crate::dispatch::methods::object_get_2(e, crate::word_as(moved))
        )
        .into_ret()
        .i32()
            < 5
        {
            let steps = typed_call!(
                crate::dispatch::FAMILY,
                0x00ec_7d40,
                crate::dispatch::methods::object_get_2(e, crate::word_as(moved))
            )
            .into_ret()
            .i32();
            e.set(this, CaravanMenu::iNumSteps, steps);
            e.set(this, CaravanMenu::eGameState, i32::from(moved <= 0) + 5);
        } else {
            e.set(this, CaravanMenu::eGameState, i32::from(moved <= 0) + 8);
        }
    }
}

/// The step of a stick float: 0.0 within 0.01 (`01031148`), else the
/// float over its magnitude; truncated.
fn idle_stick_step(e: &mut Engine, bits: u32) -> i32 {
    let magnitude = typed_call!(
        crate::pathing::FAMILY,
        0x0040_8840,
        crate::pathing::point::abs(e, crate::word_as(x87_quiet_bits(bits)))
    )
    .into_ret()
    .f64();
    let step = if magnitude < e.global::<f64>(STICK_THRESHOLD) {
        0.0
    } else {
        let magnitude = typed_call!(
            crate::pathing::FAMILY,
            0x0040_8840,
            crate::pathing::point::abs(e, crate::word_as(x87_quiet_bits(bits)))
        )
        .into_ret()
        .f64();
        x87_div(x87_m32(bits), magnitude)
    };
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, step)
    )
    .into_ret()
    .i32()
}

/// The game menu's input: in state 0 the pending key gives the steps; any
/// step past the selection delay (0.25 s of the idle timer) moves, without
/// `CAF_SELECT_TRACK`, the hand card selection by x (wrapping), with the
/// switch sound, `SelectDeckCard(0)` and `CAF_DISABLE_A` from the card's
/// word +0xb4 over 10 under `CAF_TRACK_SETUP`; with it and without
/// `CAF_TRACK_SETUP`, the whole track selection by the stick's x (clamped
/// to 0..2, with the toggle sound) under `CAF_DESTROY_TRACK`, else
/// `HandleTrackSelection`.
fn idle_game_input(e: &mut Engine, this: Ptr<CaravanMenu>, input: &mut IdleInput) {
    let menu = this.addr();
    if e.get(this, CaravanMenu::eGameState) == 0 {
        idle_pending_key(e, menu, input, true);
    }
    if input.x == 0 && input.y == 0 {
        return;
    }
    let since = x87_sub(idle_time(e), x87_m32(e.mem.u32(menu + SELECTION_DELAY)));
    if since <= e.global::<f64>(SELECTION_REPEAT) || since.is_nan() {
        return;
    }
    e.mem.set_u32(menu + SELECTION_DELAY, idle_time_bits(e));
    if !typed_call!(
        crate::interface::FAMILY,
        0x0074_0f10,
        crate::interface::caravan_menu::caravan_menu_has_flag(
            e,
            crate::word_as(this),
            crate::word_as(CAF_SELECT_TRACK)
        )
    )
    .into_ret()
    .bool()
    {
        let magnitude = typed_call!(
            crate::pathing::FAMILY,
            0x0040_8840,
            crate::pathing::point::abs(e, crate::word_as(x87_quiet_bits(input.x_bits)))
        )
        .into_ret()
        .f64();
        let selected = e.mem.i32(menu + 0xe2c);
        let step = x87_add(
            x87_div(x87_m32(input.x_bits), magnitude),
            f64::from(selected),
        );
        let selected = typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, step)
        )
        .into_ret()
        .i32();
        e.mem.set_u32(menu + 0xe2c, selected as u32);
        let size = array_size(e, menu + PLAYER_HAND) as i32;
        if e.mem.i32(menu + 0xe2c) > size.wrapping_sub(1) {
            e.mem.set_u32(menu + 0xe2c, 0);
        } else if e.mem.i32(menu + 0xe2c) < 0 {
            e.mem.set_u32(menu + 0xe2c, size.wrapping_sub(1) as u32);
        }
        play_sound(e, SWITCH_CARD_SOUND);
        typed_call!(
            crate::interface::FAMILY,
            0x0074_e480,
            crate::interface::caravan_menu::caravan_menu_select_deck_card(
                e,
                crate::word_as(this),
                crate::word_as(0u8)
            )
        );
        let high = typed_call!(
            crate::interface::FAMILY,
            0x0074_0f10,
            crate::interface::caravan_menu::caravan_menu_has_flag(
                e,
                crate::word_as(this),
                crate::word_as(CAF_TRACK_SETUP)
            )
        )
        .into_ret()
        .bool()
            && {
                let selected = e.mem.u32(menu + 0xe2c);
                card_b4(e, menu + PLAYER_HAND, selected) as i32 > 10
            };
        typed_call!(
            crate::interface::FAMILY,
            0x0073_bab0,
            crate::interface::caravan_menu::caravan_menu_set_flag(
                e,
                crate::word_as(this),
                crate::word_as(CAF_DISABLE_A),
                crate::word_as(u8::from(high))
            )
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0074_9a40,
            crate::interface::caravan_menu::caravan_menu_update_tile_alpha(
                e,
                crate::word_as(this),
                crate::word_as(-1i32)
            )
        );
        return;
    }
    if typed_call!(
        crate::interface::FAMILY,
        0x0074_0f10,
        crate::interface::caravan_menu::caravan_menu_has_flag(
            e,
            crate::word_as(this),
            crate::word_as(CAF_TRACK_SETUP)
        )
    )
    .into_ret()
    .bool()
    {
        return;
    }
    let x_step = idle_stick_step(e, input.x_bits);
    let y_step = idle_stick_step(e, input.y_bits);
    if typed_call!(
        crate::interface::FAMILY,
        0x0074_0f10,
        crate::interface::caravan_menu::caravan_menu_has_flag(
            e,
            crate::word_as(this),
            crate::word_as(CAF_DESTROY_TRACK)
        )
    )
    .into_ret()
    .bool()
    {
        let track = e.mem.u32(menu + 0xe30);
        typed_call!(
            crate::interface::FAMILY,
            0x0074_ed40,
            crate::interface::caravan_menu::caravan_menu_deselect_whole_track(
                e,
                crate::word_as(this),
                crate::word_as(track)
            )
        );
        let track = e.mem.i32(menu + 0xe30).wrapping_add(x_step);
        e.mem.set_u32(menu + 0xe30, track as u32);
        let track = e.mem.i32(menu + 0xe30);
        let clamped = clamp_calls(e, 0, track, 2);
        e.mem.set_u32(menu + 0xe30, clamped as u32);
        play_sound(e, TOGGLE_TRACK_SOUND);
        let track = e.mem.u32(menu + 0xe30);
        typed_call!(
            crate::interface::FAMILY,
            0x0074_ecb0,
            crate::interface::caravan_menu::caravan_menu_select_whole_track(
                e,
                crate::word_as(this),
                crate::word_as(track)
            )
        );
    } else {
        typed_call!(
            crate::interface::FAMILY,
            0x0074_f360,
            crate::interface::caravan_menu::caravan_menu_handle_track_selection(
                e,
                crate::word_as(this),
                crate::word_as(x_step),
                crate::word_as(y_step)
            )
        );
    }
}

/// State 0x15: the turn change. `CAF_AI` is set; a finished game moves to
/// state 0x16. After the opponent's turn (the byte +0xe86 clear) the
/// player's last hand card is selected (track and selected card and object
/// cleared), the byte toggled and state 0 with the controls enabled and
/// `CAF_AI` cleared. Otherwise the byte is cleared and the opponent's move
/// (`0074fdc0` into the stack package at `EBP-0x31c`: count +8, hand card
/// +0x14, track +0xc, row +0x10) is made: while setting up the tracks
/// (`CAF_TRACK_SETUP`) a discard (count 6: the hand card swapped with the
/// next deck card, a new random next card, state 0xc with the byte set) or
/// the deal onto the highest free opponent track (5 down to 3, state 0xb);
/// otherwise a discard (6: state 0xe, the hand card replaced by the next
/// deck card when there is one), a track discard (5: state 0xf, the
/// track's direction cleared) or a placement (state 0xd; without a next
/// deck card the opponent's deck objects are hidden first). With the debug
/// byte `011d9184` the package is printed.
fn idle_next_turn(e: &mut Engine, this: Ptr<CaravanMenu>, ebp: u32) {
    let menu = this.addr();
    typed_call!(
        crate::interface::FAMILY,
        0x0073_bab0,
        crate::interface::caravan_menu::caravan_menu_set_flag(
            e,
            crate::word_as(this),
            crate::word_as(CAF_AI),
            crate::word_as(1u8)
        )
    );
    if typed_call!(
        crate::interface::FAMILY,
        0x0075_2e20,
        crate::interface::caravan_menu::caravan_menu_is_game_over(e, crate::word_as(this))
    )
    .into_ret()
    .bool()
    {
        e.set(this, CaravanMenu::eGameState, 0x16);
        return;
    }
    if e.mem.u8(menu + BYTE_E86) == 0 {
        let size = array_size(e, menu + PLAYER_HAND);
        e.mem.set_u32(menu + 0xe2c, size.wrapping_sub(1));
        e.mem.set_u32(menu + 0xe30, 0);
        e.mem.set_u32(menu + SELECTED_CARD, 0);
        e.mem.set_u32(menu + SELECTED_OBJECT, 0);
        typed_call!(
            crate::interface::FAMILY,
            0x0074_e480,
            crate::interface::caravan_menu::caravan_menu_select_deck_card(
                e,
                crate::word_as(this),
                crate::word_as(0u8)
            )
        );
        let toggled = u8::from(e.mem.u8(menu + BYTE_E86) == 0);
        e.mem.set_u8(menu + BYTE_E86, toggled);
        e.set(this, CaravanMenu::eGameState, 0);
        typed_call!(
            crate::interface::FAMILY,
            0x0073_bab0,
            crate::interface::caravan_menu::caravan_menu_set_flag(
                e,
                crate::word_as(this),
                crate::word_as(CAF_DISABLE_ALLCONTROLS),
                crate::word_as(0u8)
            )
        );
        idle_refresh(e, this);
        typed_call!(
            crate::interface::FAMILY,
            0x0073_bab0,
            crate::interface::caravan_menu::caravan_menu_set_flag(
                e,
                crate::word_as(this),
                crate::word_as(CAF_AI),
                crate::word_as(0u8)
            )
        );
        return;
    }
    e.mem.set_u8(menu + BYTE_E86, 0);
    let package = ebp - 0x31c;
    typed_call!(
        crate::interface::FAMILY,
        0x0074_fdc0,
        crate::interface::caravan_menu_play::fn_0074fdc0(
            e,
            crate::word_as(this),
            crate::word_as(package)
        )
    )
    .into_ret()
    .u32();
    if typed_call!(
        crate::interface::FAMILY,
        0x0074_0f10,
        crate::interface::caravan_menu::caravan_menu_has_flag(
            e,
            crate::word_as(this),
            crate::word_as(CAF_TRACK_SETUP)
        )
    )
    .into_ret()
    .bool()
    {
        if array_size(e, package) == 6 {
            let card = typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(package))
            )
            .into_ret()
            .u32();
            e.mem.set_u32(menu + 0xe2c, card);
            let selected = e.mem.u32(menu + 0xe2c);
            let chosen = array_element(e, menu + NPC_HAND, selected);
            e.mem.set_u32(menu + SELECTED_CARD, chosen);
            let next = e.mem.u32(menu + NEXT_NPC_CARD);
            let drawn = array_element(e, menu + NPC_DECK, next);
            e.mem.set_u32(ebp - 0x324, drawn);
            let selected = e.mem.u32(menu + 0xe2c);
            let discarded = array_element(e, menu + NPC_HAND, selected);
            e.mem.set_u32(ebp - 0x320, discarded);
            let selected = e.mem.u32(menu + 0xe2c);
            typed_call!(
                crate::ai::FAMILY,
                0x006b_f8f0,
                crate::ai::methods::bs_simple_array_item_change_remove(
                    e,
                    crate::word_as(menu + NPC_HAND),
                    crate::word_as(selected),
                    crate::word_as(1u32)
                )
            );
            typed_call!(
                crate::ai::FAMILY,
                0x007c_b2e0,
                crate::ai::components::hitdata_update_array_reserve_slot(
                    e,
                    crate::word_as(menu + NPC_HAND),
                    crate::word_as(ebp - 0x324)
                )
            );
            let next = e.mem.u32(menu + NEXT_NPC_CARD);
            typed_call!(
                crate::ai::FAMILY,
                0x006b_f8f0,
                crate::ai::methods::bs_simple_array_item_change_remove(
                    e,
                    crate::word_as(menu + NPC_DECK),
                    crate::word_as(next),
                    crate::word_as(1u32)
                )
            );
            let remaining = array_size(e, menu + NPC_DECK);
            let next = typed_call!(
                crate::ai::FAMILY,
                0x0094_4460,
                crate::ai::operations::playercharacter_query_in_order(
                    e,
                    crate::word_as(0u32),
                    crate::word_as(remaining)
                )
            )
            .into_ret()
            .u32();
            e.mem.set_u32(menu + NEXT_NPC_CARD, next);
            typed_call!(
                crate::interface::FAMILY,
                0x0074_d190,
                crate::interface::caravan_menu::fn_0074d190(
                    e,
                    crate::word_as(this),
                    crate::word_as(0u8)
                )
            );
            e.mem.set_u8(menu + BYTE_E86, 1);
            e.set(this, CaravanMenu::eGameState, 0xc);
        } else {
            let mut track = 5i32;
            while track > 2 {
                if array_size(e, card_track(menu, track as u32, 0)) == 0 {
                    break;
                }
                track -= 1;
            }
            e.mem.set_u32(menu + 0xe30, track as u32);
            let card = typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(package))
            )
            .into_ret()
            .u32();
            e.mem.set_u32(menu + 0xe2c, card);
            e.mem.set_u32(menu + 0xe34, 0);
            let row = e.mem.u32(menu + 0xe34);
            let count = array_size(e, card_track(menu, track as u32, row));
            e.mem.set_u32(menu + 0xe38, count);
            let selected = e.mem.u32(menu + 0xe2c);
            let chosen = array_element(e, menu + NPC_HAND, selected);
            e.mem.set_u32(menu + SELECTED_CARD, chosen);
            typed_call!(
                crate::magic::FAMILY,
                0x0041_fd00,
                crate::magic::fields::non_actor_magic_caster_set_current_spell(
                    e,
                    crate::word_as(package),
                    crate::word_as(track as u32)
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_7730,
                crate::cell_refs::records::set_extra_say_to_topic_info_p_topic(
                    e,
                    crate::word_as(package),
                    crate::word_as(0u32)
                )
            );
            if e.global::<u8>(CREATE_BYTE) != 0 {
                typed_call!(
                    crate::interface::FAMILY,
                    0x0073_b730,
                    crate::interface::caravan_menu::caravan_ai_package_print_what_is_he_thinking(
                        e,
                        crate::word_as(Ptr::<()>::new(package)),
                        crate::word_as(menu + NPC_HAND)
                    )
                );
            }
            let selected = e.mem.u32(menu + 0xe2c);
            let placed = array_element(e, menu + NPC_HAND, selected);
            e.mem.set_u32(ebp - 0x328, placed);
            let selected = e.mem.u32(menu + 0xe2c);
            typed_call!(
                crate::ai::FAMILY,
                0x006b_f8f0,
                crate::ai::methods::bs_simple_array_item_change_remove(
                    e,
                    crate::word_as(menu + NPC_HAND),
                    crate::word_as(selected),
                    crate::word_as(1u32)
                )
            );
            let row = e.mem.u32(menu + 0xe34);
            typed_call!(
                crate::ai::FAMILY,
                0x007c_b2e0,
                crate::ai::components::hitdata_update_array_reserve_slot(
                    e,
                    crate::word_as(card_track(menu, track as u32, row)),
                    crate::word_as(ebp - 0x328)
                )
            );
            e.set(this, CaravanMenu::eGameState, 0xb);
        }
        return;
    }
    if array_size(e, package) == 6 {
        if e.mem.u32(menu + NEXT_NPC_CARD) != u32::MAX {
            let card = typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(package))
            )
            .into_ret()
            .u32();
            e.mem.set_u32(menu + 0xe2c, card);
            let next = e.mem.u32(menu + NEXT_NPC_CARD);
            let drawn = array_element(e, menu + NPC_DECK, next);
            e.mem.set_u32(ebp - 0x334, drawn);
            let selected = e.mem.u32(menu + 0xe2c);
            let discarded = array_element(e, menu + NPC_HAND, selected);
            e.mem.set_u32(ebp - 0x330, discarded);
            let selected = e.mem.u32(menu + 0xe2c);
            typed_call!(
                crate::ai::FAMILY,
                0x006b_f8f0,
                crate::ai::methods::bs_simple_array_item_change_remove(
                    e,
                    crate::word_as(menu + NPC_HAND),
                    crate::word_as(selected),
                    crate::word_as(1u32)
                )
            );
            typed_call!(
                crate::ai::FAMILY,
                0x007c_b2e0,
                crate::ai::components::hitdata_update_array_reserve_slot(
                    e,
                    crate::word_as(menu + NPC_HAND),
                    crate::word_as(ebp - 0x334)
                )
            );
            let next = e.mem.u32(menu + NEXT_NPC_CARD);
            typed_call!(
                crate::ai::FAMILY,
                0x006b_f8f0,
                crate::ai::methods::bs_simple_array_item_change_remove(
                    e,
                    crate::word_as(menu + NPC_DECK),
                    crate::word_as(next),
                    crate::word_as(1u32)
                )
            );
            idle_draw_next_npc_card(e, menu);
            typed_call!(
                crate::interface::FAMILY,
                0x0074_d190,
                crate::interface::caravan_menu::fn_0074d190(
                    e,
                    crate::word_as(this),
                    crate::word_as(0u8)
                )
            );
        } else {
            let card = typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(package))
            )
            .into_ret()
            .u32();
            e.mem.set_u32(menu + 0xe2c, card);
            let selected = e.mem.u32(menu + 0xe2c);
            let discarded = array_element(e, menu + NPC_HAND, selected);
            e.mem.set_u32(ebp - 0x338, discarded);
            let selected = e.mem.u32(menu + 0xe2c);
            typed_call!(
                crate::ai::FAMILY,
                0x006b_f8f0,
                crate::ai::methods::bs_simple_array_item_change_remove(
                    e,
                    crate::word_as(menu + NPC_HAND),
                    crate::word_as(selected),
                    crate::word_as(1u32)
                )
            );
            typed_call!(
                crate::interface::FAMILY,
                0x0074_d190,
                crate::interface::caravan_menu::fn_0074d190(
                    e,
                    crate::word_as(this),
                    crate::word_as(0u8)
                )
            );
        }
        e.set(this, CaravanMenu::eGameState, 0xe);
        return;
    }
    if array_size(e, package) == 5 {
        let track = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, package));
        e.mem.set_u32(menu + 0xe30, track);
        let track = e.mem.u32(menu + 0xe30);
        e.mem.set_u32(track_info(menu, track) + 8, 0);
        e.set(this, CaravanMenu::eGameState, 0xf);
        return;
    }
    if e.mem.u32(menu + NEXT_NPC_CARD) != u32::MAX {
        idle_select_package_target(e, this, package);
        let next = e.mem.u32(menu + NEXT_NPC_CARD);
        let drawn = array_element(e, menu + NPC_DECK, next);
        e.mem.set_u32(ebp - 0x340, drawn);
        let selected = e.mem.u32(menu + 0xe2c);
        let placed = array_element(e, menu + NPC_HAND, selected);
        e.mem.set_u32(ebp - 0x33c, placed);
        let selected = e.mem.u32(menu + 0xe2c);
        typed_call!(
            crate::ai::FAMILY,
            0x006b_f8f0,
            crate::ai::methods::bs_simple_array_item_change_remove(
                e,
                crate::word_as(menu + NPC_HAND),
                crate::word_as(selected),
                crate::word_as(1u32)
            )
        );
        typed_call!(
            crate::ai::FAMILY,
            0x007c_b2e0,
            crate::ai::components::hitdata_update_array_reserve_slot(
                e,
                crate::word_as(menu + NPC_HAND),
                crate::word_as(ebp - 0x340)
            )
        );
        if e.global::<u8>(CREATE_BYTE) != 0 {
            typed_call!(
                crate::interface::FAMILY,
                0x0073_b730,
                crate::interface::caravan_menu::caravan_ai_package_print_what_is_he_thinking(
                    e,
                    crate::word_as(Ptr::<()>::new(package)),
                    crate::word_as(menu + NPC_HAND)
                )
            );
        }
        let next = e.mem.u32(menu + NEXT_NPC_CARD);
        typed_call!(
            crate::ai::FAMILY,
            0x006b_f8f0,
            crate::ai::methods::bs_simple_array_item_change_remove(
                e,
                crate::word_as(menu + NPC_DECK),
                crate::word_as(next),
                crate::word_as(1u32)
            )
        );
        idle_draw_next_npc_card(e, menu);
        let track = e.mem.u32(menu + 0xe30);
        let row = e.mem.u32(menu + 0xe34);
        typed_call!(
            crate::ai::FAMILY,
            0x007c_b2e0,
            crate::ai::components::hitdata_update_array_reserve_slot(
                e,
                crate::word_as(card_track(menu, track, row)),
                crate::word_as(ebp - 0x33c)
            )
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0074_d190,
            crate::interface::caravan_menu::fn_0074d190(
                e,
                crate::word_as(this),
                crate::word_as(0u8)
            )
        );
    } else {
        let blocks = [ebp - 0x354, ebp - 0x360, ebp - 0x36c, ebp - 0x378];
        for (name, block) in NPC_DECK_OBJECTS.into_iter().zip(blocks) {
            let root = e.mem.u32(menu + HAND_GEOMETRY + 4);
            let object = typed_call!(
                crate::dispatch::FAMILY,
                0x004a_ae30,
                crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                    e,
                    crate::word_as(root),
                    crate::word_as(name)
                )
            )
            .addr();
            if object != 0 {
                typed_call!(
                    crate::scene::FAMILY,
                    0x0045_0f90,
                    crate::scene::trees::set_app_culled(
                        e,
                        crate::word_as(object),
                        crate::word_as(1u32)
                    )
                );
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0043_d410,
                    crate::game_update::frame::update_data_new(
                        e,
                        crate::word_as(block),
                        crate::word_as(0u32),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                );
                idle_update(e, object, block);
            }
        }
        idle_select_package_target(e, this, package);
        let selected = e.mem.u32(menu + 0xe2c);
        let placed = array_element(e, menu + NPC_HAND, selected);
        e.mem.set_u32(ebp - 0x348, placed);
        let selected = e.mem.u32(menu + 0xe2c);
        typed_call!(
            crate::ai::FAMILY,
            0x006b_f8f0,
            crate::ai::methods::bs_simple_array_item_change_remove(
                e,
                crate::word_as(menu + NPC_HAND),
                crate::word_as(selected),
                crate::word_as(1u32)
            )
        );
        if e.global::<u8>(CREATE_BYTE) != 0 {
            typed_call!(
                crate::interface::FAMILY,
                0x0073_b730,
                crate::interface::caravan_menu::caravan_ai_package_print_what_is_he_thinking(
                    e,
                    crate::word_as(Ptr::<()>::new(package)),
                    crate::word_as(menu + NPC_HAND)
                )
            );
        }
        let track = e.mem.u32(menu + 0xe30);
        let row = e.mem.u32(menu + 0xe34);
        typed_call!(
            crate::ai::FAMILY,
            0x007c_b2e0,
            crate::ai::components::hitdata_update_array_reserve_slot(
                e,
                crate::word_as(card_track(menu, track, row)),
                crate::word_as(ebp - 0x348)
            )
        );
    }
    e.set(this, CaravanMenu::eGameState, 0xd);
}

/// `iNextNPCCard`: -1 for an empty opponent deck, else a random index
/// (`00944460(0, size)`).
fn idle_draw_next_npc_card(e: &mut Engine, menu: u32) {
    if array_size(e, menu + NPC_DECK) == 0 {
        e.mem.set_u32(menu + NEXT_NPC_CARD, u32::MAX);
    } else {
        let remaining = array_size(e, menu + NPC_DECK);
        let next = typed_call!(
            crate::ai::FAMILY,
            0x0094_4460,
            crate::ai::operations::playercharacter_query_in_order(
                e,
                crate::word_as(0u32),
                crate::word_as(remaining)
            )
        )
        .into_ret()
        .u32();
        e.mem.set_u32(menu + NEXT_NPC_CARD, next);
    }
}

/// The package's placement as the selection: track (+0xc), row (+0x10),
/// column the row's card count, hand card (+0x14) and `pSelectedCard`.
fn idle_select_package_target(e: &mut Engine, this: Ptr<CaravanMenu>, package: u32) {
    let menu = this.addr();
    let track = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, package));
    e.mem.set_u32(menu + 0xe30, track);
    let row = typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(package))
    )
    .into_ret()
    .u32();
    e.mem.set_u32(menu + 0xe34, row);
    let track = e.mem.u32(menu + 0xe30);
    let row = e.mem.u32(menu + 0xe34);
    let count = array_size(e, card_track(menu, track, row));
    e.mem.set_u32(menu + 0xe38, count);
    let card = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(package))
    )
    .into_ret()
    .u32();
    e.mem.set_u32(menu + 0xe2c, card);
    let selected = e.mem.u32(menu + 0xe2c);
    let chosen = array_element(e, menu + NPC_HAND, selected);
    e.mem.set_u32(menu + SELECTED_CARD, chosen);
}

impl MoveSearch {
    fn package(&self, e: &Engine) -> u32 {
        e.mem.u32(self.slot)
    }

    fn set(&self, e: &mut Engine, setter: u32, value: u32) {
        let package = self.package(e);
        e.call(setter, &args![package, value]);
    }

    /// A new zeroed package (`operator new(0x1c)`, `memset`), or 0 when the
    /// allocation fails.
    fn new_package(&self, e: &mut Engine) {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(0x1cu32))
        )
        .into_ret()
        .u32();
        let package = if block != 0 {
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_61c0,
                crate::crt::mem::memset(
                    e,
                    crate::word_as(block),
                    crate::word_as(0u32),
                    crate::word_as(0x1cu32)
                )
            );
            block
        } else {
            0
        };
        e.mem.set_u32(self.slot, package);
    }

    /// Writes the goal (`iValueGoal`) and its side (`iCalcResults`).
    fn set_goal(&self, e: &mut Engine, this: Ptr<CaravanMenu>, goal: i32) {
        let package = self.package(e);
        e.mem.set_i32(package, goal);
        let side = typed_call!(
            crate::interface::FAMILY,
            0x0075_2df0,
            crate::interface::caravan_menu::fn_00752df0(
                e,
                crate::word_as(this),
                crate::word_as(goal)
            )
        )
        .into_ret()
        .i32();
        let package = self.package(e);
        e.mem.set_i32(package + 4, side);
    }

    /// Appends the package (through its stack slot) to the candidates.
    fn append(&self, e: &mut Engine) {
        typed_call!(
            crate::ai::FAMILY,
            0x007c_b2e0,
            crate::ai::components::hitdata_update_array_reserve_slot(
                e,
                crate::word_as(self.candidates),
                crate::word_as(self.slot)
            )
        );
    }

    /// Appends the package and starts a new one at the same row, hand card
    /// and track.
    fn keep(&self, e: &mut Engine, row: u32, card: u32, track: u32) {
        self.append(e);
        self.new_package(e);
        self.set(e, PACKAGE_SET_ROW, row);
        self.set(e, PACKAGE_SET_DECK_CARD, card);
        self.set(e, PACKAGE_SET_TRACK, track);
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0073_ea90,
            caravan_menu_prepare_game_menu(Ptr<CaravanMenu>)
        ),
        entry!(0x0074_1500, caravan_menu_do_idle(Ptr<CaravanMenu>)),
        entry!(
            0x0074_7d30,
            caravan_menu_do_gamepad(Ptr<CaravanMenu>, i32, u32) -> bool
        ),
        entry!(0x0074_fdc0, fn_0074fdc0(Ptr<CaravanMenu>, u32) -> u32),
    ]
}
