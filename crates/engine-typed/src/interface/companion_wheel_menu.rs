//! The companion wheel menu's unit (the Xbox PDB's `fallout/interface/menus/companionwheelmenu`
//! source; the translation is engine-fallout-interface's `companionwheelmenu.rs`, which these
//! functions replace at the same addresses): the wheel's life (`Create`, its constructor's tile
//! reads, `Close`, the destructor), its input (`DoClick`, `DoIdle`, `DoGamepad`, `DoEnter`), the
//! highlight and context line, the four stance toggles, the talk-to it starts when it closes, and
//! the bark and follower command script it plays.
//!
//! `Do_UseStim` (`00756490`) is left translated: it is an address the crash and leak fixes
//! replace (`overridable.tsv`), so no native code may register there (the family guard), and its
//! caller (`DoClick`) keeps calling it by address.
//!
//! **Native.** The exe's order of work. Calls to functions no family types stay calls by address
//! (the casts, the menu and tile functions, the audio, the dialogue item, the actor and process
//! queries, the formatter). The family's own functions are called through `typed_call!` (this
//! file's, the dialogue item's, the options' and the tiles' setters of the dispatch family). What
//! the exe calls that is a plain read or store is done in place ([`IN_PLACE`]): the interface
//! manager, the menu by class, the menus root, a setting's text, and the words of an object the
//! family's other files read in place.
//!
//! **Floats.** The menu runs on the main thread ([`Threads::Main`]) at plain `f32` precision. The
//! x87 steps the translation keeps in `engine_core::x87` (the stick's angle, the angle bands, the
//! subtitle's time) are the same helpers here, each result stored where the exe stores one.

use super::caravan_menu::float_trait;
use super::interface_cpp::in_place;
use super::interface_cpp_p2::tile_set_int as set_int;
use super::interface_cpp_p2::tile_set_text as set_string;
use super::menu_manager_p2::ftol2;
use crate::dispatch;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::{
    x87_add, x87_div, x87_fistp64_chop, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32,
    X87Ext,
};

layout! {
    /// `CompanionWheelMenu` (Xbox PDB), a `Menu` (0x28 bytes); the PC code uses the PDB's
    /// offsets (sixteen tiles in `pTiles` from +0x28).
    pub struct CompanionWheelMenu: 0x88 {
        /// `pTiles` (Xbox PDB): `Tile*[16]`.
        0x28 pTiles: u32,
        /// `pTiles[9]` (Xbox PDB): the button context tile.
        0x4c pContextTile: u32,
        /// `pTiles[10]` (Xbox PDB): the context text tile.
        0x50 pContextTextTile: u32,
        /// `pTiles[11]` (Xbox PDB): the close button's tile.
        0x54 pCloseTile: u32,
        /// `pTiles[12]` (Xbox PDB): the subtitle tile.
        0x58 pSubtitleTile: u32,
        /// `m_pRelatedCompanion` (Xbox PDB): `Actor*`.
        0x68 m_pRelatedCompanion: u32,
        /// `m_bFollowingLong` (Xbox PDB).
        0x6C m_bFollowingLong: u8,
        /// `m_bAggressiveStance` (Xbox PDB).
        0x6D m_bAggressiveStance: u8,
        /// `m_bRangedCombat` (Xbox PDB).
        0x6E m_bRangedCombat: u8,
        /// `m_bFollowing` (Xbox PDB; set when the companion is waiting).
        0x6F m_bFollowing: u8,
        /// `m_CurrentlySelectedTile` (Xbox PDB): the selected button, -1 for none.
        0x70 m_CurrentlySelectedTile: i32,
        /// `bTalkToOnClose` (Xbox PDB).
        0x74 bTalkToOnClose: u8,
        /// `m_nTimeToClearSubtitle` (Xbox PDB).
        0x78 m_nTimeToClearSubtitle: u32,
        /// `m_hCurrentReactivityBark` (Xbox PDB): a `BSSoundHandle`, 0xc bytes.
        0x7C m_hCurrentReactivityBark: u32,
    }
}

/// The companion wheel menu's class (0x433).
const COMPANION_WHEEL_MENU_CLASS: u32 = 0x433;
const TYPE_MENU: u32 = 0x0119_f34c;
const TYPE_COMPANION_WHEEL_MENU: u32 = 0x0119_ff50;
const TYPE_TILE: u32 = 0x0119_f4cc;
const TYPE_RADIALTILE: u32 = 0x0119_ff74;

/// `CompanionWheelMenu::pMe` (Xbox PDB static; `011d92b8`), the player (`PlayerCharacter *`,
/// `011dea3c`) and the wheel's vtable (`01071d0c`).
const OPEN_WHEEL: u32 = 0x011d_92b8;
const PLAYER: u32 = 0x011d_ea3c;
const COMPANION_WHEEL_MENU_VTABLE: u32 = 0x0107_1d0c;
/// The debug message printer (`005b5e40`, `cdecl`).
const DEBUG_MESSAGE: u32 = 0x005b_5e40;
/// `BSAudio::GetSoundHandleByName` (`00ad7550`, three
/// words: out handle, name, flags), `BSSoundHandle::Play` (`00ad8830`, one word),
/// `BSSoundHandle::FadeOutAndRelease` (`00ad8da0`, one word), `BSSoundHandle::GetDuration`
/// (`00ad8b30`, no words, `ST0`) and `BSAudio::EndAllSoundsOfType` (`00ad8780`, one word).
const AUDIO_GET_SOUND_HANDLE_BY_NAME: u32 = 0x00ad_7550;
/// `Interface::IsTopMenuID` (`00702450`, `cdecl`, one word) and
/// `InterfaceManager::PlayMenuSound` (`00717280`, `cdecl`, one word).
const IS_TOP_MENU_ID: u32 = 0x0070_2450;
const PLAY_MENU_SOUND: u32 = 0x0071_7280;
/// The object at `011ddf38` and its test (`0042ce10`, `thiscall`, a byte), and
/// `ProcessLists::Update3DAfterResting` (`00975d10`) on the process lists (`011e0e80`).
const FLAGGED_OBJECT: u32 = 0x011d_df38;
const PROCESS_LISTS: u32 = 0x011e_0e80;
/// `TESForm::GetFormByEditorID` (`00483a00`, `cdecl`, one word) and
/// `BGSDefaultObjectManager::GetDefaultObject` (`0058db10`, `cdecl`, one word).
const GET_FORM_BY_EDITOR_ID: u32 = 0x0048_3a00;
/// `TESForm` and `TESBoundObject` type descriptors.
const TYPE_TESFORM: u32 = 0x0118_3028;
const TYPE_TESBOUNDOBJECT: u32 = 0x0118_3108;
const TYPE_TESTOPIC: u32 = 0x0118_4720;
/// `CompanionWheelMenu::Do_UseStim` (`00756490`, `thiscall`): the stimpak button's use, kept a
/// call because the crash and leak fixes replace it.
const DO_USE_STIM: u32 = 0x0075_6490;
/// The bounded formatter (`00406d00`, `cdecl`: buffer, size, format, ...).
const FORMAT_STRING: u32 = 0x0040_6d00;
/// `TESTopic::GetMatchingInfo` (`0061a720`, two words), `TESTopicInfo::GetResultScript`
/// (`0061eb60`, one word), `00500940` (the script's data), the companion's extra list
/// (`005d43c0`), `ExtraDataList::GetScriptLocals` (`00418830`) and `Script::Run`
/// (`005ac1e0`, four words).
const INFO_GET_RESULT_SCRIPT: u32 = 0x0061_eb60;
const SCRIPT_RUN: u32 = 0x005a_c1e0;
const DIALOGUE_ITEM_GET_CURRENT_RESPONSE: u32 = 0x0083_c820;
const ACTOR_SPEECH_HANDLE: u32 = 0x0093_3150;
/// The subtitles setting's text (`00408d60` on `011d8928`) and `Actor::AlwaysShowSubtitles`
/// (`008c1bc0`).
const SUBTITLES_SETTING: u32 = 0x011d_8928;

/// The menu file (`Data/Menus/companion_wheel_menu.xml`), the creation failure message,
/// `"UIPopUpMessageGeneral"`, `"UIPipBoyScroll"` and `""`.
const MENU_FILE_TEXT: u32 = 0x0107_1dfc;
const CREATION_FAILED_TEXT: u32 = 0x0107_1d58;
const POP_UP_SOUND_TEXT: u32 = 0x0102_5cc4;
const SCROLL_SOUND_TEXT: u32 = 0x0107_1e30;
const EMPTY_TEXT: u32 = 0x0101_1584;
/// The companion's variables `"FollowerSwitchAggressive"`, `"IsFollowingLong"`,
/// `"CombatStyleRanged"` and `"Waiting"`.
const SWITCH_AGGRESSIVE_TEXT: u32 = 0x0107_1de0;
const FOLLOWING_LONG_TEXT: u32 = 0x0107_1dd0;
const COMBAT_STYLE_RANGED_TEXT: u32 = 0x0107_1dbc;
const WAITING_TEXT: u32 = 0x0107_1db4;
/// The context formats `"%s  %d/%d\n%s  %d"` (`01071e8c`), `"%s"` (`01019f08`) and
/// `"%s  %d/%d"` (`01071e80`).
const STIMPAK_FORMAT: u32 = 0x0107_1e8c;
const NAME_FORMAT: u32 = 0x0101_9f08;
const HEALTH_FORMAT: u32 = 0x0107_1e80;
/// The follower topics' editor ids.
const DISTANCE_LONG_TEXT: u32 = 0x0107_1ec0;
const DISTANCE_DEFAULT_TEXT: u32 = 0x0107_1ea0;
const COMBAT_AGGRESSIVE_TEXT: u32 = 0x0107_1f00;
const COMBAT_PASSIVE_TEXT: u32 = 0x0107_1ee0;
const COMBAT_RANGED_TEXT: u32 = 0x0107_1f40;
const COMBAT_MELEE_TEXT: u32 = 0x0107_1f24;
const FOLLOWERS_WAIT_TEXT: u32 = 0x0107_1f70;
const FOLLOWERS_LETS_GO_TEXT: u32 = 0x0107_1f60;
const FOLLOWERS_TRADE_TEXT: u32 = 0x0107_1f80;
/// `0.0` and `1.0` (`double`s), the `6006` and `102` the menu's trait `0xfa7` is compared
/// with (`double`s).
const ZERO_DOUBLE: u32 = 0x0101_2060;
const ONE_DOUBLE: u32 = 0x0101_2070;
const VALUE_6006_DOUBLE: u32 = 0x0107_04f0;
const VALUE_102_DOUBLE: u32 = 0x0107_04e8;
/// The `double` the subtitle time is scaled by (`01017b70`) and its game setting
/// (`011d2178`, a `float` per character).
const SUBTITLE_SCALE_DOUBLE: u32 = 0x0101_7b70;
const SUBTITLE_SECONDS_SETTING: u32 = 0x011d_2178;
/// The thumbstick words (`011d8a5c`, `011d8a5e`, `011d8a74`; signed 16-bit).
const STICK_X: u32 = 0x011d_8a5c;
const STICK_Y: u32 = 0x011d_8a5e;
const STICK_OTHER: u32 = 0x011d_8a74;
/// The stick angle constants: the angles with an upright or flat stick (`01071e2c`,
/// `01071e28`, `float`s), the half and full turns added (`01071e20`, `0104eea0`, `double`s).
const ANGLE_UP: u32 = 0x0107_1e2c;
const ANGLE_DOWN: u32 = 0x0107_1e28;
const HALF_TURN_DOUBLE: u32 = 0x0107_1e20;
const FULL_TURN_DOUBLE: u32 = 0x0104_eea0;
/// The angle bands `SetButtonAsHighlighted(float)` snaps (`double` bounds, `float` results).
const BAND_1_HIGH: u32 = 0x0107_1e78;
const BAND_1_VALUE: u32 = 0x0104_e2b4;
const BAND_2_LOW: u32 = 0x0107_1e70;
const BAND_2_VALUE: u32 = 0x0107_1e68;
const BAND_3_LOW: u32 = 0x0107_1e60;
const BAND_3_HIGH: u32 = 0x0107_1e58;
const BAND_3_VALUE: u32 = 0x0107_1e50;
const BAND_4_LOW: u32 = 0x0107_1e48;
const BAND_4_VALUE: u32 = 0x0107_1e40;

/// The settings whose strings the buttons' context line shows (`Setting` objects).
const WHEEL_SETTING_8: u32 = 0x011d_3534;
const WHEEL_SETTING_13: u32 = 0x011d_33fc;
const WHEEL_SETTING_14: u32 = 0x011d_3ec8;
const WHEEL_SETTING_15: u32 = 0x011d_27d8;
const BUTTON_3_SETTING: u32 = 0x011d_4288;
const TOGGLE_2_SET: u32 = 0x011d_2d90;
const TOGGLE_2_CLEAR: u32 = 0x011d_4540;
const BUTTON_4_SETTING: u32 = 0x011d_288c;
const TOGGLE_0_SET: u32 = 0x011d_40cc;
const TOGGLE_0_CLEAR: u32 = 0x011d_4fa8;
const BUTTON_1_SETTING: u32 = 0x011d_2268;
const TOGGLE_7_SET: u32 = 0x011d_4660;
const TOGGLE_7_CLEAR: u32 = 0x011d_2c88;
const BUTTON_6_SETTING: u32 = 0x011d_34c8;
const TOGGLE_5_SET: u32 = 0x011d_3ba4;
const TOGGLE_5_CLEAR: u32 = 0x011d_2598;
const STIMPAK_SETTING: u32 = 0x011d_300c;
const STIMPAK_COUNT_SETTING: u32 = 0x011d_2568;
const HEALTH_SETTING: u32 = 0x011d_1e60;

/// The open wheel (`pMe`).
#[inline]
fn open_wheel(e: &Engine) -> u32 {
    e.global(OPEN_WHEEL)
}

/// `pTiles[index]` of `menu` (the code indexes without a bounds check).
#[inline]
fn tile_at(e: &Engine, menu: u32, index: u32) -> u32 {
    e.mem
        .u32(menu.wrapping_add(0x28).wrapping_add(index.wrapping_mul(4)))
}

/// A game setting's string (`00403df0`).
#[inline]
pub(super) fn setting_string(e: &mut Engine, setting: u32) -> u32 {
    in_place::setting_text(e, setting)
}

/// The code's `NEG; SBB; ADD 1` on a byte: 1 when it is 0, else 0.
#[inline]
fn is_zero(byte: u8) -> u32 {
    u32::from(byte == 0)
}

fn audio_instance(e: &mut Engine) -> u32 {
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    )
}

/// A `BSSoundHandle` copy (`00418900` in place: its word, byte and word).
#[inline]
fn copy_sound_handle(e: &mut Engine, to: u32, from: u32) {
    e.mem.set_u32(to, e.mem.u32(from));
    e.mem
        .set_u8(to.wrapping_add(4), e.mem.u8(from.wrapping_add(4)));
    e.mem
        .set_u32(to.wrapping_add(8), e.mem.u32(from.wrapping_add(8)));
}

/// Plays the named interface sound once: `BSAudio::GetSoundHandleByName(local, name, 0x121)`
/// on `BSAudio::QInstance()`, `Play(0)` on the handle it answers, and the local handle's
/// destructor.
fn play_sound(e: &mut Engine, name: u32) {
    e.with_stack(0xc, |e, local| {
        let audio = audio_instance(e);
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
        // The local handle's destructor (`00483710`) does nothing, done in place.
    });
}

/// The `TESTopic` with the editor id `name` (`TESForm::GetFormByEditorID`, cast from
/// `TESForm` to `TESTopic` by `__RTDynamicCast`).
fn topic_by_editor_id(e: &mut Engine, name: u32) -> u32 {
    let form = e.call(GET_FORM_BY_EDITOR_ID, &args![name]).u32();
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TESFORM),
            crate::word_as(TYPE_TESTOPIC),
            0u32
        )
    )
}

/// The shape every follower command of the wheel shares: the topic of `name`, its
/// reactivity bark and its command script.
fn follower_command(e: &mut Engine, this: Ptr<CompanionWheelMenu>, name: u32) {
    let topic = topic_by_editor_id(e, name);
    typed_call!(
        super::FAMILY,
        0x0075_73d0,
        companion_wheel_menu_play_reactivity_bark(e, this, topic)
    );
    typed_call!(
        super::FAMILY,
        0x0075_75b0,
        companion_wheel_menu_run_follower_command_script(e, this, topic)
    );
}

/// The companion's actor-value owner (`companion + 0xa4`, 0 for no companion).
#[inline]
fn values_of(companion: u32) -> u32 {
    if companion == 0 {
        0
    } else {
        companion.wrapping_add(0xa4)
    }
}

/// The player's stimpak entry: the default object 0 (`GetDefaultObject(0)` cast from
/// `TESForm` to `TESBoundObject`) and the player's inventory entry for it
/// (`GetInventoryItem(object, 0)`); 0 when either is missing.
fn stimpak_entry(e: &mut Engine) -> u32 {
    let object = typed_call!(
        crate::forms::FAMILY,
        0x0058_db10,
        crate::forms::bgs_default_object_manager::get_default_object(e, 0u32)
    );
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(object),
            0u32,
            crate::word_as(TYPE_TESFORM),
            crate::word_as(TYPE_TESBOUNDOBJECT),
            0u32
        )
    );
    if object == 0 {
        return 0;
    }
    let player: u32 = e.global(PLAYER);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_6260,
        crate::cell_refs::components::tes_object_refr_get_inventory_item(
            e,
            crate::word_as(player),
            crate::word_as(object),
            0u32
        )
    )
}

/// The flag `Create` reads from a companion variable: 1 when `008c1740(name)` equals the
/// `double` at `constant` (`FCOMP; TEST AH,0x44; JP`: ordered equal).
fn variable_is(e: &mut Engine, name: u32, constant: u32) -> u8 {
    let companion = e.mem.u32(open_wheel(e) + 0x68);
    let value = typed_call!(
        crate::ai::FAMILY,
        0x008c_1740,
        crate::ai::actor_p7::script_variable(e, crate::word_as(companion), crate::word_as(name))
    );
    let constant: f64 = e.global(constant);
    u8::from(value == constant)
}

/// The toggles' shared tail: when the command ran and the tile at `tile_offset` is set, it
/// gets trait `0x100f` = `value`.
fn toggle_tile(e: &mut Engine, base: u32, tile_offset: u32, value: u32) {
    if e.mem.u32(base + tile_offset) != 0 {
        let tile = e.mem.u32(base + tile_offset);
        set_int(e, tile, 0x100f, value);
    }
}

// Typed from 00754bf0
/// `CompanionWheelMenu::GetClass` (`thiscall`): `0x433`.
pub fn companion_wheel_menu_get_class(_e: &mut Engine, _this: Ptr<CompanionWheelMenu>) -> u32 {
    COMPANION_WHEEL_MENU_CLASS
}

// Typed from 00754c60
pub fn fn_00754c60(e: &mut Engine, this: Ptr<CompanionWheelMenu>) {
    e.mem.set_u32(this.addr(), COMPANION_WHEEL_MENU_VTABLE);
    if e.get(this, CompanionWheelMenu::bTalkToOnClose) != 0 {
        let manager = in_place::manager(e);
        typed_call!(
            crate::magic::FAMILY,
            0x0041_fd00,
            crate::magic::fields::non_actor_magic_caster_set_current_spell(
                e,
                crate::word_as(manager),
                1u32
            )
        );
        typed_call!(super::FAMILY, 0x0075_6980, fn_00756980(e, this));
    }
    e.set_global(OPEN_WHEEL, 0u32);
    // The bark handle's destructor (`00483710`) does nothing, done in place.
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c520,
        crate::dispatch::menu_lifetime::destroy(e, crate::word_as(this))
    );
}

// Typed from 00754c30
pub fn companion_wheel_menu_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<CompanionWheelMenu>,
    flags: u32,
) -> Ptr<CompanionWheelMenu> {
    typed_call!(super::FAMILY, 0x0075_4c60, fn_00754c60(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00754cf0
pub fn companion_wheel_menu_create_companion_wheel_menu(e: &mut Engine, argument: u32) -> bool {
    let tile = in_place::menu_by_class(e, COMPANION_WHEEL_MENU_CLASS as i32);
    let menu = if tile != 0 {
        let menu = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_3c90,
            crate::dispatch::tile_graph::get_menu(e, crate::word_as(tile))
        )
        .addr();
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(menu),
                0u32,
                crate::word_as(TYPE_MENU),
                crate::word_as(TYPE_COMPANION_WHEEL_MENU),
                0u32
            )
        )
    } else {
        0
    };
    if menu != 0 {
        e.vcall(menu, 0, &args![1u32]);
    }
    let created: u32 = typed_call!(
        super::FAMILY,
        0x0075_4de0,
        companion_wheel_menu_create(e, argument)
    );
    created != 0
}

// Typed from 00754d90
pub fn companion_wheel_menu_get_should_companion_wheel_open(e: &mut Engine, actor: u32) -> bool {
    if actor == 0 {
        return false;
    }
    if !typed_call!(
        crate::ai::FAMILY,
        0x0088_4480,
        crate::ai::actor_core_packages::can_speak(e, crate::word_as(actor))
    ) {
        return false;
    }
    e.with_stack(4, |e, local| {
        let player: u32 = e.global(PLAYER);
        !typed_call!(
            crate::ai::FAMILY,
            0x008b_06d0,
            crate::ai::actor_reactions::should_attack_actor(
                e,
                crate::word_as(actor),
                crate::word_as(player),
                false,
                crate::word_as(local),
                false
            )
        )
    })
}

// Typed from 00755260
/// Unnamed in the engine map (no arguments): the wheel's menu class, `0x433`.
pub fn fn_00755260(_e: &mut Engine) -> u32 {
    COMPANION_WHEEL_MENU_CLASS
}

// Typed from 00755270
pub fn companion_wheel_menu_close(e: &mut Engine, fade: u8) {
    if open_wheel(e) == 0 {
        return;
    }
    if fade != 0 {
        let handle = open_wheel(e) + 0x7c;
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8da0,
            crate::bs_audio::handle::fade_out_and_release(
                e,
                crate::word_as(handle),
                crate::word_as(100u32)
            )
        );
    }
    let object: u32 = e.global(FLAGGED_OBJECT);
    if !typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(object))
    ) {
        typed_call!(
            crate::ai::FAMILY,
            0x0097_5d10,
            crate::ai::process_lists::processlists_update_3d_after_resting(
                e,
                crate::word_as(PROCESS_LISTS)
            )
        );
    }
    let menu = open_wheel(e);
    let tile = e.mem.u32(menu.wrapping_add(4));
    set_int(e, tile, 0x1772, 1);
    let menu = open_wheel(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_d910,
        crate::dispatch::menu_archive::start_fade_out(e, crate::word_as(menu))
    );
}

// Typed from 007552e0
pub fn companion_wheel_menu_do_click(
    e: &mut Engine,
    this: Ptr<CompanionWheelMenu>,
    id: i32,
    _tile: u32,
) {
    if !e
        .call(IS_TOP_MENU_ID, &args![COMPANION_WHEEL_MENU_CLASS])
        .bool()
    {
        return;
    }
    let highlight = match id {
        0 => {
            typed_call!(
                super::FAMILY,
                0x0075_61b0,
                companion_wheel_menu_do_toggle_aggressive_passive(e, this)
            );
            true
        }
        1 => {
            // By address: the crash and leak fixes' wheel stimpak part replaces it.
            e.call(DO_USE_STIM, &args![this]);
            true
        }
        2 => {
            typed_call!(
                super::FAMILY,
                0x0075_63a0,
                companion_wheel_menu_do_toggle_stay_follow(e, this)
            );
            true
        }
        3 => {
            typed_call!(super::FAMILY, 0x0075_6960, fn_00756960(e, this));
            false
        }
        4 => {
            typed_call!(super::FAMILY, 0x0075_6930, fn_00756930(e, this));
            false
        }
        5 => {
            typed_call!(
                super::FAMILY,
                0x0075_60c0,
                companion_wheel_menu_do_toggle_near_far(e, this)
            );
            true
        }
        6 => {
            typed_call!(super::FAMILY, 0x0075_68d0, fn_007568d0(e, this));
            false
        }
        7 => {
            typed_call!(
                super::FAMILY,
                0x0075_62b0,
                companion_wheel_menu_do_toggle_ranged_melee(e, this)
            );
            true
        }
        11 => {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_7280,
                crate::interface::interface_manager_p2::interface_manager_play_menu_sound(
                    e,
                    crate::word_as(1u32)
                )
            );
            typed_call!(super::FAMILY, 0x0075_5270, companion_wheel_menu_close(e, 1));
            return;
        }
        _ => return,
    };
    if highlight {
        typed_call!(
            super::FAMILY,
            0x0075_57d0,
            companion_wheel_menu_set_button_as_highlighted(e, this, id, 1)
        );
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_7280,
        crate::interface::interface_manager_p2::interface_manager_play_menu_sound(
            e,
            crate::word_as(1u32)
        )
    );
}

// Typed from 00755660
pub fn fn_00755660(e: &mut Engine, value: f32) -> f64 {
    f64::from(typed_call!(
        crate::dispatch::FAMILY,
        0x005d_c330,
        crate::dispatch::forward::tesscriptfunctions_forward_4(
            e,
            crate::word_as(x87_quiet_bits(value.to_bits()))
        )
    ))
}

// Typed from 00755680
pub fn fn_00755680(e: &mut Engine, this: Ptr) -> bool {
    !typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    ) || e.mem.u8(this.addr() + 0x7d) == 1
}

// Typed from 007556b0
pub fn companion_wheel_menu_do_gamepad(
    e: &mut Engine,
    this: Ptr<CompanionWheelMenu>,
    button: i32,
    _unused_2: u32,
) -> bool {
    if !e
        .call(IS_TOP_MENU_ID, &args![COMPANION_WHEEL_MENU_CLASS])
        .bool()
    {
        return false;
    }
    let base = this.addr();
    let click_close = |e: &mut Engine| {
        let tile = e.mem.u32(base + 0x54);
        e.vcall(base, 0xc, &args![0xbu32, tile]);
    };
    match button {
        9 => {
            let selected = e.mem.u32(base + 0x70);
            if selected != 0xffff_ffff {
                let tile = tile_at(e, base, selected);
                e.vcall(base, 0xc, &args![selected, tile]);
            } else {
                click_close(e);
            }
            true
        }
        10 => {
            click_close(e);
            true
        }
        _ => false,
    }
}

// Typed from 00755760
pub fn companion_wheel_menu_do_enter(
    e: &mut Engine,
    this: Ptr<CompanionWheelMenu>,
    id: i32,
    _tile: u32,
) {
    if !e
        .call(IS_TOP_MENU_ID, &args![COMPANION_WHEEL_MENU_CLASS])
        .bool()
    {
        return;
    }
    if (0..=7).contains(&id) || id == 0xb {
        typed_call!(
            super::FAMILY,
            0x0075_57d0,
            companion_wheel_menu_set_button_as_highlighted(e, this, id, 0)
        );
    }
}

// Typed from 00755d90
pub fn fn_00755d90(e: &mut Engine, this: Ptr<CompanionWheelMenu>, text: u32) {
    let tile = e.get(this, CompanionWheelMenu::pContextTile);
    if tile != 0 {
        set_string(e, tile, 0xfc4, text);
    }
}

// Typed from 007560c0
pub fn companion_wheel_menu_do_toggle_near_far(e: &mut Engine, this: Ptr<CompanionWheelMenu>) {
    let base = this.addr();
    let flag = u8::from(e.mem.u8(base + 0x6c) == 0);
    e.mem.set_u8(base + 0x6c, flag);
    let name = if e.mem.u8(base + 0x6c) != 0 {
        DISTANCE_LONG_TEXT
    } else {
        DISTANCE_DEFAULT_TEXT
    };
    follower_command(e, this, name);
    let value = u32::from(e.mem.u8(base + 0x6c));
    toggle_tile(e, base, 0x3c, value);
}

// Typed from 007561b0
pub fn companion_wheel_menu_do_toggle_aggressive_passive(
    e: &mut Engine,
    this: Ptr<CompanionWheelMenu>,
) {
    let base = this.addr();
    let flag = u8::from(e.mem.u8(base + 0x6d) == 0);
    e.mem.set_u8(base + 0x6d, flag);
    let name = if e.mem.u8(base + 0x6d) != 0 {
        COMBAT_AGGRESSIVE_TEXT
    } else {
        COMBAT_PASSIVE_TEXT
    };
    follower_command(e, this, name);
    // FLD1 or FLDZ, FSTP to a float, then FSTP double for the push.
    let value = if e.mem.u8(base + 0x6d) != 0 {
        1.0f64
    } else {
        0.0
    };
    let companion = e.mem.u32(open_wheel(e) + 0x68);
    typed_call!(
        crate::ai::FAMILY,
        0x008c_16c0,
        crate::ai::actor_p7::set_script_variable(
            e,
            crate::word_as(companion),
            crate::word_as(SWITCH_AGGRESSIVE_TEXT),
            value
        )
    );
    let value = u32::from(e.mem.u8(base + 0x6d));
    toggle_tile(e, base, 0x28, value);
}

// Typed from 007562b0
pub fn companion_wheel_menu_do_toggle_ranged_melee(e: &mut Engine, this: Ptr<CompanionWheelMenu>) {
    let base = this.addr();
    if e.mem.u32(base + 0x68) == 0 {
        return;
    }
    let flag = u8::from(e.mem.u8(base + 0x6e) == 0);
    e.mem.set_u8(base + 0x6e, flag);
    let name = if e.mem.u8(base + 0x6e) != 0 {
        COMBAT_RANGED_TEXT
    } else {
        COMBAT_MELEE_TEXT
    };
    follower_command(e, this, name);
    let value = u32::from(e.mem.u8(open_wheel(e) + 0x6e));
    toggle_tile(e, base, 0x44, value);
}

// Typed from 007563a0
pub fn companion_wheel_menu_do_toggle_stay_follow(e: &mut Engine, this: Ptr<CompanionWheelMenu>) {
    let base = this.addr();
    let flag = u8::from(e.mem.u8(base + 0x6f) == 0);
    e.mem.set_u8(base + 0x6f, flag);
    let name = if e.mem.u8(base + 0x6f) == 0 {
        FOLLOWERS_WAIT_TEXT
    } else {
        FOLLOWERS_LETS_GO_TEXT
    };
    follower_command(e, this, name);
    let value = is_zero(e.mem.u8(base + 0x6f));
    toggle_tile(e, base, 0x30, value);
}

// Typed from 007568d0
pub fn fn_007568d0(e: &mut Engine, this: Ptr<CompanionWheelMenu>) {
    typed_call!(super::FAMILY, 0x0075_5270, companion_wheel_menu_close(e, 1));
    let topic = topic_by_editor_id(e, FOLLOWERS_TRADE_TEXT);
    if e.mem.u32(this.addr() + 0x68) != 0 {
        typed_call!(
            super::FAMILY,
            0x0075_73d0,
            companion_wheel_menu_play_reactivity_bark(e, this, topic)
        );
        typed_call!(
            super::FAMILY,
            0x0075_75b0,
            companion_wheel_menu_run_follower_command_script(e, this, topic)
        );
    }
}

// Typed from 00756930
pub fn fn_00756930(e: &mut Engine, this: Ptr<CompanionWheelMenu>) {
    let companion = e.mem.u32(this.addr() + 0x68);
    if companion != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x008a_7760,
            crate::ai::actor_packages::start_back_up_package(e, crate::word_as(companion))
        );
    }
    typed_call!(super::FAMILY, 0x0075_5270, companion_wheel_menu_close(e, 1));
}

// Typed from 00756960
pub fn fn_00756960(e: &mut Engine, this: Ptr<CompanionWheelMenu>) {
    e.set(this, CompanionWheelMenu::bTalkToOnClose, 1);
    typed_call!(super::FAMILY, 0x0075_5270, companion_wheel_menu_close(e, 1));
}

// Typed from 00754de0
pub fn companion_wheel_menu_create(e: &mut Engine, companion: u32) -> u32 {
    let manager = in_place::manager(e);
    let class = typed_call!(super::FAMILY, 0x0075_5260, fn_00755260(e));
    let open = in_place::menu_by_class(e, class as i32);
    if open != 0 {
        e.vcall(open, 0, &args![1u32]);
    }
    let root = in_place::menus_root(e, manager);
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
    e.set_global(OPEN_WHEEL, menu);
    let made = open_wheel(e) != 0 && {
        let class = e.vcall(open_wheel(e), 0x34, &args![]).u32();
        let expected: u32 = typed_call!(super::FAMILY, 0x0075_5260, fn_00755260(e));
        class == expected
    };
    if !made {
        if open_wheel(e) != 0 && e.mem.u32(open_wheel(e).wrapping_add(4)) != 0 {
            let menu = open_wheel(e);
            if menu != 0 {
                e.vcall(menu, 0, &args![1u32]);
            }
        }
        return 0;
    }
    e.mem.set_u32(open_wheel(e) + 0x68, companion);
    if e.mem.u32(open_wheel(e) + 0x68) != 0 {
        let flag = variable_is(e, SWITCH_AGGRESSIVE_TEXT, ONE_DOUBLE);
        e.mem.set_u8(open_wheel(e) + 0x6d, flag);
        let flag = variable_is(e, FOLLOWING_LONG_TEXT, ONE_DOUBLE);
        e.mem.set_u8(open_wheel(e) + 0x6c, flag);
        let flag = variable_is(e, COMBAT_STYLE_RANGED_TEXT, ONE_DOUBLE);
        e.mem.set_u8(open_wheel(e) + 0x6e, flag);
        let flag = variable_is(e, WAITING_TEXT, ZERO_DOUBLE);
        e.mem.set_u8(open_wheel(e) + 0x6f, flag);
    }
    for (index, flag, inverse) in [
        (0u32, 0x6du32, false),
        (2, 0x6f, true),
        (5, 0x6c, false),
        (7, 0x6e, false),
    ] {
        if tile_at(e, open_wheel(e), index) != 0 {
            let byte = e.mem.u8(open_wheel(e) + flag);
            let value = if inverse {
                is_zero(byte)
            } else {
                u32::from(byte)
            };
            let target = tile_at(e, open_wheel(e), index);
            set_int(e, target, 0x100f, value);
        }
    }
    if tile_at(e, open_wheel(e), 12) != 0 {
        let target = tile_at(e, open_wheel(e), 12);
        set_string(e, target, 0xfc4, EMPTY_TEXT);
    }
    for (index, setting) in [
        (8u32, WHEEL_SETTING_8),
        (13, WHEEL_SETTING_13),
        (14, WHEEL_SETTING_14),
        (15, WHEEL_SETTING_15),
    ] {
        if tile_at(e, open_wheel(e), index) != 0 {
            let text = setting_string(e, setting);
            let target = tile_at(e, open_wheel(e), index);
            set_string(e, target, 0xfc4, text);
        }
    }
    let menu = open_wheel(e);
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
    let menu = open_wheel(e);
    if !typed_call!(
        crate::interface::FAMILY,
        0x007b_78a0,
        crate::interface::repair_services_menu::fn_007b78a0(e, crate::word_as(menu))
    ) {
        e.call(DEBUG_MESSAGE, &args![CREATION_FAILED_TEXT]);
        return 0;
    }
    play_sound(e, POP_UP_SOUND_TEXT);
    let first: f64 = e.global(VALUE_6006_DOUBLE);
    let second: f64 = e.global(VALUE_102_DOUBLE);
    let matches = float_trait(e, tile, 0xfa7) == first || float_trait(e, tile, 0xfa7) == second;
    if matches {
        let depth = f64::from(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1530,
            crate::dispatch::tile_graph::get_maximum_depth(e)
        ));
        typed_call!(
            dispatch::FAMILY,
            0x00a0_12d0,
            dispatch::tile::set_float(
                e,
                Ptr::new(tile),
                0xfad,
                f32::from_bits(x87_store32(depth)),
                1
            )
        );
    }
    let menu = open_wheel(e);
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

// Typed from 00755480
pub fn companion_wheel_menu_do_idle(e: &mut Engine, this: Ptr<CompanionWheelMenu>) {
    let base = this.addr();
    if e.mem.u32(base + 0x78) != 0 {
        let now = typed_call!(
            crate::game_update::FAMILY,
            0x0045_7fe0,
            crate::game_update::readers::ticks(e)
        );
        if now > e.mem.u32(base + 0x78) {
            e.mem.set_u32(base + 0x78, 0);
            if e.mem.u32(base + 0x58) != 0 {
                let tile = e.mem.u32(base + 0x58);
                set_string(e, tile, 0xfc4, EMPTY_TEXT);
            }
        }
    }
    if !e
        .call(IS_TOP_MENU_ID, &args![COMPANION_WHEEL_MENU_CLASS])
        .bool()
    {
        return;
    }
    let manager_ready = |e: &mut Engine| {
        if !typed_call!(
            crate::game_update::FAMILY,
            0x004b_71d0,
            crate::game_update::readers::platform_swap(e)
        ) {
            return false;
        }
        let manager = in_place::manager(e);
        !typed_call!(
            super::FAMILY,
            0x0075_5680,
            fn_00755680(e, Ptr::new(manager))
        )
    };
    // The code starts the stick's x and y at 0.0 and goes on only after reading them (FILD
    // of the words, FSTP to floats).
    // The dead zone: the exe's `0x1ea9` (immediates `0x755552`, `0x755569`) unless JIP LN NVSE's
    // `SetDeadZoneLS` rewrote them.
    let moved = manager_ready(e) && manager_ready(e) && {
        let threshold = e.pad_dead_zone_left();
        let first = i32::from(e.mem.u16(STICK_Y) as i16);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00ec_7d40,
            crate::dispatch::methods::object_get_2(e, crate::word_as(first))
        ) > threshold
            || {
                let second = i32::from(e.mem.u16(STICK_OTHER) as i16);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00ec_7d40,
                    crate::dispatch::methods::object_get_2(e, crate::word_as(second))
                ) > threshold
            }
    };
    if !moved {
        return;
    }
    let x = x87_store32(f64::from(e.mem.u16(STICK_X) as i16));
    let mut y = x87_store32(f64::from(e.mem.u16(STICK_Y) as i16));
    // FCHS on the loaded float, stored back.
    y ^= 0x8000_0000;
    let zero: f64 = e.global(ZERO_DOUBLE);
    let mut angle = if x87_load32(y) == zero {
        // FCOMP; TEST AH,0x41; JNZ: the up angle only when x is strictly above 0.
        if x87_load32(x) > zero {
            x87_quiet_bits(e.mem.u32(ANGLE_UP))
        } else {
            x87_quiet_bits(e.mem.u32(ANGLE_DOWN))
        }
    } else {
        // FLD x; FCHS; FDIV y; FSTP to a local, then that float is pushed.
        let quotient = x87_store32(x87_div(-x87_load32(x), x87_m32(y)));
        x87_store32(typed_call!(
            super::FAMILY,
            0x0075_5660,
            fn_00755660(e, f32::from_bits(quotient))
        ))
    };
    if x87_load32(y) > zero {
        let half: f64 = e.global(HALF_TURN_DOUBLE);
        angle = x87_store32(x87_add(x87_load32(angle), half));
    }
    // TEST AH,5; JP: goes on only when strictly below (ordered).
    if x87_load32(x) < zero && x87_load32(y) < zero {
        let full: f64 = e.global(FULL_TURN_DOUBLE);
        angle = x87_store32(x87_add(x87_load32(angle), full));
    }
    typed_call!(
        super::FAMILY,
        0x0075_5c50,
        companion_wheel_menu_set_button_as_highlighted_ov2(e, this, x87_quiet_bits(angle))
    );
}

// Typed from 007557d0
pub fn companion_wheel_menu_set_button_as_highlighted(
    e: &mut Engine,
    this: Ptr<CompanionWheelMenu>,
    id: i32,
    force: u8,
) {
    let base = this.addr();
    if force == 0 && e.mem.u32(base + 0x70) == id as u32 {
        return;
    }
    play_sound(e, SCROLL_SOUND_TEXT);
    let old = e.mem.u32(base + 0x70);
    if old != 0xffff_ffff && tile_at(e, base, old) != 0 {
        let tile = tile_at(e, base, old);
        set_int(e, tile, 0x100e, 0);
    }
    let old = e.mem.u32(base + 0x70);
    let restore = match old {
        0 => Some((0x6du32, false)),
        2 => Some((0x6f, true)),
        5 => Some((0x6c, false)),
        7 => Some((0x6e, false)),
        _ => None,
    };
    if let Some((flag, inverse)) = restore {
        if tile_at(e, base, old) != 0 {
            let byte = e.mem.u8(base + flag);
            let value = if inverse {
                is_zero(byte)
            } else {
                u32::from(byte)
            };
            let tile = tile_at(e, base, old);
            set_int(e, tile, 0x100f, value);
        }
    }
    e.mem.set_u32(base + 0x70, id as u32);
    let selected = e.mem.u32(base + 0x70);
    if selected != 0xffff_ffff && tile_at(e, base, selected) != 0 {
        let tile = tile_at(e, base, selected);
        set_int(e, tile, 0x100e, 1);
    }
    // The toggles: (flag, setting when set, setting when clear, whether the tile gets the
    // flag inverted).
    let plain = match id {
        0 => Some((0x6du32, TOGGLE_0_SET, TOGGLE_0_CLEAR, true)),
        2 => Some((0x6f, TOGGLE_2_SET, TOGGLE_2_CLEAR, false)),
        5 => Some((0x6c, TOGGLE_5_SET, TOGGLE_5_CLEAR, true)),
        7 => Some((0x6e, TOGGLE_7_SET, TOGGLE_7_CLEAR, true)),
        _ => None,
    };
    if let Some((flag, set, clear, inverse)) = plain {
        let setting = if e.mem.u8(base + flag) != 0 {
            set
        } else {
            clear
        };
        let text = setting_string(e, setting);
        typed_call!(super::FAMILY, 0x0075_5d90, fn_00755d90(e, this, text));
        let index = id as u32;
        if tile_at(e, base, index) != 0 {
            let byte = e.mem.u8(base + flag);
            let value = if inverse {
                is_zero(byte)
            } else {
                u32::from(byte)
            };
            let tile = tile_at(e, base, index);
            set_int(e, tile, 0x100f, value);
        }
    } else {
        let setting = match id {
            1 => Some(BUTTON_1_SETTING),
            3 => Some(BUTTON_3_SETTING),
            4 => Some(BUTTON_4_SETTING),
            6 => Some(BUTTON_6_SETTING),
            11 => Some(WHEEL_SETTING_13),
            _ => None,
        };
        let text = match setting {
            Some(setting) => setting_string(e, setting),
            None => EMPTY_TEXT,
        };
        typed_call!(super::FAMILY, 0x0075_5d90, fn_00755d90(e, this, text));
    }
    let selected = e.mem.u32(base + 0x70);
    typed_call!(
        super::FAMILY,
        0x0075_5dc0,
        companion_wheel_menu_set_button_context_text(e, this, selected as i32)
    );
}

// Typed from 00755c50
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the exe.
pub fn companion_wheel_menu_set_button_as_highlighted_ov2(
    e: &mut Engine,
    this: Ptr<CompanionWheelMenu>,
    angle: u32,
) {
    let mut angle = angle;
    let at = |e: &Engine, address: u32| -> f64 { e.global(address) };
    let value = x87_load32(angle);
    // Each band: FCOMP low; TEST AH,1; JNZ (below or unordered fails), then FCOMP high;
    // TEST AH,5; JP (only strictly below goes on).
    if value >= at(e, ZERO_DOUBLE) && value < at(e, BAND_1_HIGH) {
        angle = x87_quiet_bits(e.mem.u32(BAND_1_VALUE));
    } else if value >= at(e, BAND_2_LOW) && value < at(e, HALF_TURN_DOUBLE) {
        angle = x87_quiet_bits(e.mem.u32(BAND_2_VALUE));
    } else if value >= at(e, BAND_3_LOW) && value < at(e, BAND_3_HIGH) {
        angle = x87_quiet_bits(e.mem.u32(BAND_3_VALUE));
    } else if value >= at(e, BAND_4_LOW) {
        angle = x87_quiet_bits(e.mem.u32(BAND_4_VALUE));
    }
    let base = this.addr();
    for index in 0..16u32 {
        let tile = tile_at(e, base, index);
        let radial = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(tile),
                0u32,
                crate::word_as(TYPE_TILE),
                crate::word_as(TYPE_RADIALTILE),
                0u32
            )
        );
        if radial == 0 {
            continue;
        }
        let low = x87_store32(float_trait(e, radial, 0x1006));
        let high = x87_store32(float_trait(e, radial, 0x1007));
        let value = x87_load32(angle);
        // FLD angle; FLD low; FCOMPP; TEST AH,0x41; JP: low below or equal to the angle.
        if !(x87_load32(low) <= value) {
            continue;
        }
        // FLD angle; FLD high; FCOMPP; TEST AH,0x41; JNZ: high strictly above it.
        if !(x87_load32(high) > value) {
            continue;
        }
        typed_call!(
            super::FAMILY,
            0x0075_57d0,
            companion_wheel_menu_set_button_as_highlighted(e, this, index as i32, 0)
        );
        return;
    }
}

// Typed from 00755dc0
pub fn companion_wheel_menu_set_button_context_text(
    e: &mut Engine,
    this: Ptr<CompanionWheelMenu>,
    id: i32,
) {
    let base = this.addr();
    e.with_stack(0x10c, |e, buffer| {
        let buffer = buffer.addr();
        e.mem.set_u8(buffer, 0);
        let companion = e.mem.u32(base + 0x68);
        match id {
            1 if companion != 0 => {
                let companion = e.mem.u32(base + 0x68);
                let value = e
                    .vcall(companion.wrapping_add(0xa4), 0xc, &args![0x10u32])
                    .f64();
                let current = super::bits(ftol2(e, value));
                let companion = e.mem.u32(base + 0x68);
                let maximum = e
                    .vcall(companion.wrapping_add(0xa4), 0, &args![0x10u32])
                    .u32();
                let mut count = 0u32;
                let entry = stimpak_entry(e);
                if entry != 0 {
                    count = e.mem.u32(entry.wrapping_add(4));
                    typed_call!(crate::cell_refs::FAMILY, 0x0044_59e0, crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(e, crate::word_as(entry), 1u32));
                }
                let second = setting_string(e, STIMPAK_COUNT_SETTING);
                let first = setting_string(e, STIMPAK_SETTING);
                e.call(
                    FORMAT_STRING,
                    &args![
                        buffer,
                        0x104u32,
                        STIMPAK_FORMAT,
                        first,
                        current,
                        maximum,
                        second,
                        count
                    ],
                );
            }
            7 if companion != 0 => {
                let companion = e.mem.u32(base + 0x68);
                let item = e.vcall(companion, 0x3bc, &args![6u32]).u32();
                if item != 0 {
                    let name = typed_call!(crate::forms::FAMILY, 0x004b_e2d0, crate::forms::operations::item_change_get_full_name(e, crate::word_as(item)));
                    e.call(FORMAT_STRING, &args![buffer, 0x104u32, NAME_FORMAT, name]);
                }
            }
            6 if companion != 0 => {
                let companion = e.mem.u32(base + 0x68);
                let values = values_of(companion);
                let value = typed_call!(crate::ai::FAMILY, 0x008a_0cd0, crate::ai::actor_p3::fn_008a0cd0(e, crate::word_as(values)); words values; unused 0xdu32);
                let current = super::bits(ftol2(e, value));
                let companion = e.mem.u32(base + 0x68);
                let value = f64::from(typed_call!(crate::ai::FAMILY, 0x008a_0c20, crate::ai::actor_p3::fn_008a0c20(e, crate::word_as(companion))));
                let maximum = super::bits(ftol2(e, value));
                let text = setting_string(e, HEALTH_SETTING);
                e.call(
                    FORMAT_STRING,
                    &args![buffer, 0x104u32, HEALTH_FORMAT, text, current, maximum],
                );
            }
            _ => {}
        }
        let tile = e.mem.u32(base + 0x50);
        if tile != 0 {
            set_string(e, tile, 0xfc4, buffer);
        }
    });
}

// Typed from 007573d0
pub fn companion_wheel_menu_play_reactivity_bark(
    e: &mut Engine,
    this: Ptr<CompanionWheelMenu>,
    topic: u32,
) {
    let base = this.addr();
    let player: u32 = e.global(PLAYER);
    let companion = e.mem.u32(base + 0x68);
    let info = if topic != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_a720,
            crate::forms::operations::matching_info(
                e,
                crate::word_as(topic),
                crate::word_as(companion),
                crate::word_as(player)
            )
        )
    } else {
        0
    };
    if info == 0 {
        return;
    }
    e.with_stack(0x1c, |e, item| {
        let word = typed_call!(
            crate::multibound::FAMILY,
            0x0067_33e0,
            crate::multibound::getters::word_at_48(e, crate::word_as(info))
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0083_c520,
            crate::interface::dialogue_item::dialogue_item_constructor(
                e,
                crate::word_as(item),
                crate::word_as(word),
                crate::word_as(topic),
                crate::word_as(info),
                crate::word_as(companion)
            )
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0083_c7b0,
            crate::interface::dialogue_item::dialogue_item_first_response(e, crate::word_as(item))
        );
        let response = e
            .call(DIALOGUE_ITEM_GET_CURRENT_RESPONSE, &args![item])
            .u32();
        if response != 0 {
            if e.mem.u32(response.wrapping_add(0x20)) != 0 {
                let form = e.mem.u32(response.wrapping_add(0x20));
                let value = e.mem.u32(form.wrapping_add(0xc));
                e.with_stack(0xc, |e, local| {
                    let handle = e
                        .call(
                            ACTOR_SPEECH_HANDLE,
                            &args![companion, local, value, 0u32, 0x102u32, 1u32],
                        )
                        .u32();
                    copy_sound_handle(e, base + 0x7c, handle);
                    // The local handle's destructor (`00483710`) does nothing.
                });
            } else {
                let worldspace = typed_call!(
                    crate::pathing::FAMILY,
                    0x0044_1110,
                    crate::pathing::location::world_space(e, crate::word_as(response))
                );
                let word = e.mem.u32(response.wrapping_add(0x18));
                let text = response;
                let length = typed_call!(
                    crate::magic::FAMILY,
                    0x0040_48e0,
                    crate::magic::methods::effectitem_query_offset(e, crate::word_as(text))
                );
                let value = e.mem.u32(response.wrapping_add(0xc));
                let form = e.mem.u32(response.wrapping_add(8));
                let object = e.mem.u32(response.wrapping_add(0x10));
                e.vcall(
                    companion,
                    0x284,
                    &args![
                        object,
                        base + 0x7c,
                        form,
                        value,
                        length,
                        word,
                        worldspace,
                        player,
                        1u32,
                        1u32,
                        0u32,
                        0u32,
                        1u32
                    ],
                );
            }
            // The by-value arguments: a `BSStringT` (+0) and a `BSSoundHandle` (+8), built in
            // the stack area the callee owns and destroys.
            e.with_stack(0x14, |e, block| {
                copy_sound_handle(e, block.addr() + 8, base + 0x7c);
                let text = response;
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_47f0,
                    crate::magic::methods::effectitem_query_in_order(
                        e,
                        crate::word_as(block),
                        crate::word_as(text)
                    )
                );
                display_subtitle_at(e, this, block.addr());
            });
        }
        typed_call!(
            crate::interface::FAMILY,
            0x0083_c670,
            crate::interface::dialogue_item::dialogue_item_destructor(e, crate::word_as(item))
        );
    });
}

// Typed from 007575b0
pub fn companion_wheel_menu_run_follower_command_script(
    e: &mut Engine,
    this: Ptr<CompanionWheelMenu>,
    topic: u32,
) {
    let base = this.addr();
    let player: u32 = e.global(PLAYER);
    let companion = e.mem.u32(base + 0x68);
    let info = if topic != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_a720,
            crate::forms::operations::matching_info(
                e,
                crate::word_as(topic),
                crate::word_as(companion),
                crate::word_as(player)
            )
        )
    } else {
        0
    };
    if info == 0 {
        return;
    }
    for which in [0u32, 1] {
        let script = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_eb60,
            crate::forms::topic_info::result_script(e, crate::word_as(info), crate::word_as(which))
        );
        if script == 0 {
            continue;
        }
        let data = typed_call!(
            crate::scripts::FAMILY,
            0x0050_0940,
            crate::scripts::run::plus_18(e, crate::word_as(script))
        );
        if e.mem.u32(data + 8) == 0 {
            continue;
        }
        let companion = e.mem.u32(base + 0x68);
        let extra = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(companion)
            )
        );
        let locals = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8830,
            crate::extra_data::access::script_locals(e, crate::word_as(extra))
        );
        let companion = e.mem.u32(base + 0x68);
        e.call(SCRIPT_RUN, &args![script, companion, locals, 0u32, 1u32]);
    }
}

/// `DisplayCompanionWheelSubtitle` on its by-value arguments at `block` (the `BSStringT` at
/// +0, the `BSSoundHandle` at +8); see `companion_wheel_menu_display_companion_wheel_subtitle`.
fn display_subtitle_at(e: &mut Engine, this: Ptr<CompanionWheelMenu>, block: u32) {
    let base = this.addr();
    let text = block;
    let handle = block + 8;
    let mut time = 0.0f32.to_bits();
    let shown = typed_call!(
        crate::magic::FAMILY,
        0x0040_48e0,
        crate::magic::methods::effectitem_query_offset(e, crate::word_as(text))
    ) != 0
        && {
            // A setting's byte (`00408d60` in place): its +4.
            e.mem.u8(SUBTITLES_SETTING.wrapping_add(4)) != 0 || {
                let companion = e.mem.u32(base + 0x68);
                companion != 0
                    && typed_call!(
                        crate::ai::FAMILY,
                        0x008c_1bc0,
                        crate::ai::actor_p7::always_show_subtitles(e, crate::word_as(companion))
                    )
            }
        };
    if shown {
        if e.mem.u32(base + 0x58) != 0 {
            let chars = e.mem.u32(text);
            let tile = e.mem.u32(base + 0x58);
            set_string(e, tile, 0xfc4, chars);
        }
        let duration = engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8b30, crate::bs_audio::handle::get_duration(e,crate::word_as(handle)); registers handle).i32();
        time = x87_store32(f64::from(duration));
        let zero: f64 = e.global(ZERO_DOUBLE);
        if x87_load32(time) == zero {
            let chars = e.mem.u32(text);
            let length = typed_call!(
                crate::crt::FAMILY,
                0x00ec_6130,
                crate::crt::string::strlen(e, crate::word_as(chars))
            );
            // FILD qword of the length (high word 0), FSTP double.
            let length = f64::from(length);
            // A setting object's value address (`00403e20` on a constant setting): its +4.
            let per_character = SUBTITLE_SECONDS_SETTING + 4;
            let scale: f64 = e.global(SUBTITLE_SCALE_DOUBLE);
            let value = x87_mul(x87_load32(e.mem.u32(per_character)), length);
            time = x87_store32(x87_mul(value, scale));
        }
        let now = typed_call!(
            crate::game_update::FAMILY,
            0x0045_7fe0,
            crate::game_update::readers::ticks(e)
        );
        let sum = x87_add(f64::from(now), x87_m32(time));
        let clear = super::bits(super::low_dword_signed(x87_fistp64_chop(X87Ext::from(sum))));
        e.mem.set_u32(base + 0x78, clear);
    }
    let _ = time;
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(text))
    );
    // The handle's destructor (`00483710`) does nothing, done in place.
}

// Typed from 00757690
pub fn companion_wheel_menu_display_companion_wheel_subtitle(
    e: &mut Engine,
    this: Ptr<CompanionWheelMenu>,
    text_0: u32,
    text_1: u32,
    handle_0: u32,
    handle_1: u32,
    handle_2: u32,
) {
    e.with_stack(0x14, |e, block| {
        let block = block.addr();
        for (offset, word) in [
            (0u32, text_0),
            (4, text_1),
            (8, handle_0),
            (0xc, handle_1),
            (0x10, handle_2),
        ] {
            e.mem.set_u32(block + offset, word);
        }
        display_subtitle_at(e, this, block);
    });
}

/// `VATS::QuitVATSPlayback` (`009c8950`, two words, on `011f2250`) and
/// `Interface::QueueMenuCreate` (`00709470`, `cdecl`, six words).
const VATS: u32 = 0x011f_2250;
const VATS_QUIT_PLAYBACK: u32 = 0x009c_8950;
/// The item's `0084e3a0` object and its `00619df0` (a byte), `DialogueItem::NextResponse`
/// (`0083c7e0`), the speaker's `0057b7c0` (three words) and the item's deleting destructor
/// (`005c90d0`, one word).
const REFERENCE_NAME: u32 = 0x0055_d520;
const SPRINTF: u32 = 0x00ec_623a;
const SHOW_MESSAGE: u32 = 0x0070_52f0;
const MESSAGE_SETTING: u32 = 0x011c_f594;
const TWO_STRINGS_FORMAT: u32 = 0x0101_2058;
const MESSAGE_SECONDS: u32 = 0x0101_62c0;
/// `TESPackage` and `DialoguePackage` type descriptors.
const TYPE_TESPACKAGE: u32 = 0x0118_46a0;
const TYPE_DIALOGUEPACKAGE: u32 = 0x0119_9c3c;

/// The dialogue package's word at +0x8c of `actor`'s current package (cast from
/// `TESPackage` to `DialoguePackage`), or `current` when it is not one.
fn dialogue_package_word(e: &mut Engine, actor: u32, current: u32) -> u32 {
    let package = typed_call!(
        crate::ai_queries::FAMILY,
        0x0093_44a0,
        crate::ai_queries::queries::current_package(e, crate::word_as(actor))
    );
    let dialogue = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(package),
            0u32,
            crate::word_as(TYPE_TESPACKAGE),
            crate::word_as(TYPE_DIALOGUEPACKAGE),
            0u32
        )
    );
    if dialogue != 0 {
        e.mem.u32(dialogue + 0x8c)
    } else {
        current
    }
}

/// The byte at +0xe of the actor's process's slot +0x4d4 object (asked twice, as the code
/// does) is above 0x13; false when the process has none.
fn process_object_above_13(e: &mut Engine, actor: u32) -> bool {
    let process = e.mem.u32(actor.wrapping_add(0x68));
    if e.vcall(process, 0x4d4, &args![]).u32() == 0 {
        return false;
    }
    let process = e.mem.u32(actor.wrapping_add(0x68));
    let object = e.vcall(process, 0x4d4, &args![]).u32();
    e.mem.u8(object + 0xe) > 0x13
}

/// The package word's `0041d8a0` is set and its `00726070` is 0.
fn package_word_free(e: &mut Engine, package: u32) -> bool {
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_d8a0,
        crate::extra_data::packages::package_time_stamp(e, crate::word_as(package))
    ) != 0
        && {
            let word = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_d8a0,
                crate::extra_data::packages::package_time_stamp(e, crate::word_as(package))
            );
            e.mem.u32(word.wrapping_add(4)) == 0
        }
}

/// The dialogue menu queued for `target` (`VATS::QuitVATSPlayback(0, 0)`, then
/// `Interface::QueueMenuCreate(4, target, word, 0, 1, 0)`).
fn queue_dialogue(e: &mut Engine, target: u32, word: u32) {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009c_8950,
        crate::ai::vats::vats_quit_vats_playback(
            e,
            crate::word_as(VATS),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    typed_call!(crate::interface::FAMILY, 0x0070_9470, crate::interface::interface_cpp_p2::interface_queue_menu_create(e, 4u32, crate::word_as(target), crate::word_as(word), 0u32, 1u32); words 4u32, target, word, 0u32, 1u32; unused 0u32);
}

/// The ends of the talk-to path.
enum TalkTo {
    /// Straight to the end of the function.
    Done,
    /// The item (when made) is deleted first.
    DeleteItem(u32),
}

// Typed from 00756980
pub fn fn_00756980(e: &mut Engine, this: Ptr<CompanionWheelMenu>) {
    let speaker: u32 = e.global(PLAYER);
    let companion = e.mem.u32(this.addr() + 0x68);
    if companion == 0 || e.vcall(companion, 0x2e8, &args![]).bool() {
        return;
    }
    let process = e.mem.u32(companion.wrapping_add(0x68));
    if process == 0 {
        return;
    }
    if e.vcall(process, 0x52c, &args![]).u32() != 0
        && !e.vcall(companion, 0x22c, &args![0u32]).bool()
    {
        return;
    }
    if e.vcall(process, 0x610, &args![]).u32() != 0 {
        return;
    }
    let speaker_process = e.mem.u32(speaker.wrapping_add(0x68));
    let speaker_package = e.vcall(speaker_process, 0x27c, &args![]).u32();
    let companion_package = e.vcall(process, 0x27c, &args![]).u32();
    if speaker == 0 {
        return;
    }
    let is_player = |e: &Engine, actor: u32| actor == e.global::<u32>(PLAYER);
    if (typed_call!(
        crate::ai_queries::FAMILY,
        0x0049_3bb0,
        crate::ai_queries::queries::byte_at_104(e, crate::word_as(companion))
    ) != 0)
        && is_player(e, speaker)
        && (typed_call!(
            crate::ai::FAMILY,
            0x0056_6950,
            crate::ai::movement::force_next_update(e, crate::word_as(companion))
        ) != 0)
    {
        queue_dialogue(e, companion, 0);
        return;
    }
    let talks = !(typed_call!(
        crate::ai_queries::FAMILY,
        0x0049_3bb0,
        crate::ai_queries::queries::byte_at_104(e, crate::word_as(companion))
    ) != 0)
        || e.vcall(companion, 0x230, &args![]).bool();
    let talks = talks
        && (!is_player(e, speaker)
            || e.vcall(companion, 0x214, &args![]).u32() == 0
            || e.vcall(companion, 0x214, &args![]).u32() == 9
            || e.vcall(companion, 0x214, &args![]).u32() == 4
            || process_object_above_13(e, companion));
    if !talks {
        fallback_message(e, companion, speaker);
        return;
    }
    match talk_to(
        e,
        this,
        companion,
        process,
        speaker,
        speaker_package,
        companion_package,
    ) {
        TalkTo::Done => {}
        TalkTo::DeleteItem(item) => {
            if item != 0 {
                typed_call!(
                    crate::scripts::FAMILY,
                    0x005c_90d0,
                    crate::scripts::dialogue::dialogue_item_scalar_deleting_destructor(
                        e,
                        crate::word_as(item),
                        1u32
                    )
                );
            }
        }
    }
}

/// `00756980`'s fallback (`0075732a`): see there.
fn fallback_message(e: &mut Engine, companion: u32, speaker: u32) {
    if companion == 0 || e.vcall(companion, 0x428, &args![]).u32() == 0 {
        return;
    }
    if speaker != e.global::<u32>(PLAYER) {
        return;
    }
    let object = e.vcall(companion, 0x428, &args![]).u32();
    if !typed_call!(
        crate::draw::FAMILY,
        0x0047_c850,
        crate::draw::shapes::answers_false(e, crate::word_as(object))
    ) {
        return;
    }
    let text = setting_string(e, MESSAGE_SETTING);
    let name = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_d520,
        crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(companion))
    );
    e.with_stack(0xc8, |e, buffer| {
        e.call(SPRINTF, &args![buffer, TWO_STRINGS_FORMAT, name, text]);
        let seconds = x87_quiet_bits(e.mem.u32(MESSAGE_SECONDS));
        e.call(
            SHOW_MESSAGE,
            &args![buffer, 0u32, 0u32, 0u32, seconds, 0u32],
        );
    });
}

/// `00756980`'s talk (`00756bb4` on): see there.
fn talk_to(
    e: &mut Engine,
    this: Ptr<CompanionWheelMenu>,
    companion: u32,
    process: u32,
    speaker: u32,
    speaker_package: u32,
    companion_package: u32,
) -> TalkTo {
    let is_player = |e: &Engine, actor: u32| actor == e.global::<u32>(PLAYER);
    if typed_call!(
        crate::forms::FAMILY,
        0x0060_8d80,
        crate::forms::methods::tesnpc_test_limit(e, crate::word_as(companion))
    ) {
        return TalkTo::Done;
    }
    if e.vcall(companion, 0x22c, &args![0u32]).bool() {
        return TalkTo::Done;
    }
    if is_player(e, speaker)
        && e.vcall(companion, 0x230, &args![]).bool()
        && typed_call!(
            crate::ai::FAMILY,
            0x0087_f3d0,
            crate::ai::actor_core_values::get_essential(e, crate::word_as(companion))
        )
    {
        return TalkTo::Done;
    }
    if !is_player(e, speaker) {
        if !is_player(e, companion) {
            return TalkTo::Done;
        }
        let package = typed_call!(
            crate::ai_queries::FAMILY,
            0x0093_44a0,
            crate::ai_queries::queries::current_package(e, crate::word_as(speaker))
        );
        if !typed_call!(
            crate::forms::FAMILY,
            0x0067_8610,
            crate::forms::package::is_interrupt_package(e, crate::word_as(package))
        ) {
            let package = typed_call!(
                crate::ai_queries::FAMILY,
                0x0093_44a0,
                crate::ai_queries::queries::current_package(e, crate::word_as(speaker))
            );
            if engine_core::abi::RetVal::into_ret(typed_call!(
                crate::ai_queries::FAMILY,
                0x0041_ca90,
                crate::ai_queries::queries::package_type(e, crate::word_as(package))
            ))
            .u32()
                != 0
            {
                let package = typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0093_44a0,
                    crate::ai_queries::queries::current_package(e, crate::word_as(speaker))
                );
                if engine_core::abi::RetVal::into_ret(typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0041_ca90,
                    crate::ai_queries::queries::package_type(e, crate::word_as(package))
                ))
                .u32()
                    != 9
                {
                    return TalkTo::Done;
                }
            }
        }
    }
    if is_player(e, speaker) {
        let needs_check = e.vcall(companion, 0x230, &args![]).bool() || {
            let player: u32 = e.global(PLAYER);
            typed_call!(
                crate::game_update::FAMILY,
                0x0049_97b0,
                crate::game_update::readers::is_walking(e, crate::word_as(player))
            ) && !(typed_call!(
                crate::ai::FAMILY,
                0x0056_6950,
                crate::ai::movement::force_next_update(e, crate::word_as(companion))
            ) != 0)
        };
        if needs_check
            && !(typed_call!(
                crate::ai::FAMILY,
                0x008a_ce90,
                crate::ai::actor_life_state::is_ghost(e, crate::word_as(companion))
            ) != 0)
        {
            return TalkTo::Done;
        }
    }
    let speaker_may_greet = |e: &mut Engine| {
        let process = e.mem.u32(speaker.wrapping_add(0x68));
        e.vcall(process, 0x604, &args![]).bool()
    };
    let topic = if is_player(e, speaker) || speaker_may_greet(e) {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_a2d0,
            crate::forms::record_values::tes_topic_get_topic(
                e,
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        ))
        .u32()
    } else {
        0
    };
    let mut item = 0u32;
    if topic != 0 {
        if is_player(e, speaker) {
            let player: u32 = e.global(PLAYER);
            item = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0061_b320, crate::forms::record_values::tes_topic_create_dialogue_item(e, crate::word_as(topic), crate::word_as(companion), crate::word_as(player), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(0u32)); words topic, companion, player, 0u32, 0u32, 0u32)).u32();
        } else if speaker_may_greet(e) {
            let player: u32 = e.global(PLAYER);
            item = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0061_b320, crate::forms::record_values::tes_topic_create_dialogue_item(e, crate::word_as(topic), crate::word_as(speaker), crate::word_as(player), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(0u32)); words topic, speaker, player, 0u32, 0u32, 0u32)).u32();
        }
    }
    if item != 0 {
        let object = e.mem.u32(item.wrapping_add(0xc));
        let spoken = engine_core::typed_call!(crate::forms::FAMILY, 0x0061_9df0, crate::forms::unplaced_a_006::topic_flag_bit_0(e, crate::word_as(object)); registers object).bool()
            && typed_call!(
                crate::interface::FAMILY,
                0x0083_c7b0,
                crate::interface::dialogue_item::dialogue_item_first_response(
                    e,
                    crate::word_as(item)
                )
            )
            && !typed_call!(
                crate::interface::FAMILY,
                0x0083_c7e0,
                crate::interface::dialogue_item::dialogue_item_next_response(
                    e,
                    crate::word_as(item)
                )
            );
        if spoken {
            if e.vcall(companion, 0x214, &args![]).u32() == 9 {
                let process = e.mem.u32(companion.wrapping_add(0x68));
                e.vcall(process, 0x600, &args![1u32]);
                e.vcall(companion, 0x418, &args![]);
                return TalkTo::Done;
            }
            let target = if is_player(e, companion) {
                speaker
            } else {
                companion
            };
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_b7c0,
                crate::cell_refs::scene_effects::actor_process_check(
                    e,
                    crate::word_as(target),
                    crate::word_as(topic),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
            return TalkTo::DeleteItem(item);
        }
    }
    if process_object_above_13(e, companion) {
        let process = e.mem.u32(companion.wrapping_add(0x68));
        e.vcall(process, 0x614, &args![0x200u32]);
    }
    if e.vcall(companion, 0x214, &args![]).u32() == 0 {
        let position = e.vcall(speaker, 0x1f4, &args![]).u32();
        let x = e.mem.u32(position);
        let y = e.mem.u32(position + 4);
        let z = e.mem.u32(position + 8);
        typed_call!(
            crate::ai::FAMILY,
            0x008b_b520,
            crate::ai::actor_p6::rotate_towards(
                e,
                crate::word_as(companion),
                crate::word_as(x),
                crate::word_as(y),
                crate::word_as(z),
                0u8
            )
        );
    }
    let mut word = 0u32;
    if is_player(e, speaker) {
        if !engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai::FAMILY,
            0x008b_3bb0,
            crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(companion))
        ))
        .bool()
            && !engine_core::abi::RetVal::into_ret(typed_call!(
                crate::ai::FAMILY,
                0x008b_3c30,
                crate::ai::actor_pathing::is_rotating(e, crate::word_as(companion))
            ))
            .bool()
        {
            let process = e.mem.u32(companion.wrapping_add(0x68));
            e.vcall(process, 0x294, &args![companion]);
        }
        typed_call!(
            crate::ai::FAMILY,
            0x008a_8e50,
            crate::ai::actor_ammo::stop_attack(e, crate::word_as(speaker))
        );
        typed_call!(
            crate::ai::FAMILY,
            0x008a_8e50,
            crate::ai::actor_ammo::stop_attack(e, crate::word_as(companion))
        );
        word = dialogue_package_word(e, speaker, word);
        // The code also keeps the wheel's companion in a local it never reads.
        let _ = e.mem.u32(this.addr() + 0x68);
        let target = e.vcall(companion, 0x2c8, &args![]).u32();
        if target == e.global::<u32>(PLAYER)
            && companion_package != 0
            && engine_core::abi::RetVal::into_ret(typed_call!(
                crate::ai_queries::FAMILY,
                0x0041_ca90,
                crate::ai_queries::queries::package_type(e, crate::word_as(companion_package))
            ))
            .u32()
                == 0
        {
            if package_word_free(e, companion_package) {
                e.vcall(process, 0x288, &args![speaker, 2u32]);
            } else {
                e.vcall(process, 0x288, &args![companion, 1u32]);
            }
        }
        let audio = audio_instance(e);
        typed_call!(
            crate::audio::FAMILY,
            0x00ad_8780,
            crate::audio::bsaudio::bs_audio_end_all_sounds_of_type(e, crate::word_as(audio), 4u32)
        );
        typed_call!(
            crate::magic::FAMILY,
            0x0081_5b00,
            crate::magic::magic_caster::magic_caster_interrupt_cast(
                e,
                crate::word_as(companion + 0x88)
            )
        );
        if e.vcall(companion, 0x214, &args![]).u32() != 9 {
            let target = if is_player(e, speaker) {
                companion
            } else {
                speaker
            };
            queue_dialogue(e, target, word);
        } else {
            let process = e.mem.u32(companion.wrapping_add(0x68));
            e.vcall(process, 0x600, &args![1u32]);
            e.vcall(companion, 0x418, &args![]);
        }
        return TalkTo::DeleteItem(item);
    }
    if typed_call!(
        crate::interface::FAMILY,
        0x0070_2640,
        crate::interface::interface_cpp::interface_get_menu_mode_type(e)
    ) == 0x3f1
    {
        return TalkTo::DeleteItem(item);
    }
    let player: u32 = e.global(PLAYER);
    let player_process = e.mem.u32(player.wrapping_add(0x68));
    if !e.vcall(player_process, 0x3fc, &args![speaker]).bool() {
        return TalkTo::Done;
    }
    let audio = audio_instance(e);
    typed_call!(
        crate::audio::FAMILY,
        0x00ad_8780,
        crate::audio::bsaudio::bs_audio_end_all_sounds_of_type(e, crate::word_as(audio), 4u32)
    );
    typed_call!(
        crate::ai::FAMILY,
        0x008a_8e50,
        crate::ai::actor_ammo::stop_attack(e, crate::word_as(speaker))
    );
    typed_call!(
        crate::ai::FAMILY,
        0x008a_8e50,
        crate::ai::actor_ammo::stop_attack(e, crate::word_as(companion))
    );
    if !(typed_call!(
        crate::ai_queries::FAMILY,
        0x0049_3bb0,
        crate::ai_queries::queries::byte_at_104(e, crate::word_as(speaker))
    ) != 0)
    {
        word = dialogue_package_word(e, speaker, word);
    }
    let mode = if package_word_free(e, speaker_package) {
        2u32
    } else {
        1
    };
    let process = e.mem.u32(speaker.wrapping_add(0x68));
    e.vcall(process, 0x288, &args![speaker, mode]);
    typed_call!(
        crate::magic::FAMILY,
        0x0081_5b00,
        crate::magic::magic_caster::magic_caster_interrupt_cast(
            e,
            crate::word_as(companion + 0x88)
        )
    );
    for actor in [companion, speaker] {
        if is_player(e, actor) {
            typed_call!(
                crate::ai::FAMILY,
                0x008a_7a90,
                crate::ai::actor_ammo::reset_animation_groups(e, crate::word_as(actor))
            );
        } else {
            let process = e.mem.u32(actor.wrapping_add(0x68));
            e.vcall(process, 0x614, &args![0x400u32]);
        }
    }
    let target = if is_player(e, speaker) {
        companion
    } else {
        speaker
    };
    queue_dialogue(e, target, word);
    TalkTo::DeleteItem(item)
}

/// This unit's native functions, by exe address. `Do_UseStim` (`00756490`) is not one: it is
/// overridable, and the crash and leak fixes replace it.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0075_4bf0,
            companion_wheel_menu_get_class(Ptr<CompanionWheelMenu>) -> u32
        ),
        entry!(
            0x0075_4c30,
            companion_wheel_menu_scalar_deleting_destructor(
                Ptr<CompanionWheelMenu>,
                u32,
            ) -> Ptr<CompanionWheelMenu>
        ),
        entry!(0x0075_4c60, fn_00754c60(Ptr<CompanionWheelMenu>)),
        entry!(
            0x0075_4cf0,
            companion_wheel_menu_create_companion_wheel_menu(u32) -> bool
        ),
        entry!(
            0x0075_4d90,
            companion_wheel_menu_get_should_companion_wheel_open(u32) -> bool
        ),
        entry!(0x0075_4de0, companion_wheel_menu_create(u32) -> u32),
        entry!(0x0075_5260, fn_00755260() -> u32),
        entry!(0x0075_5270, companion_wheel_menu_close(u8)),
        entry!(
            0x0075_52e0,
            companion_wheel_menu_do_click(Ptr<CompanionWheelMenu>, i32, u32)
        ),
        entry!(
            0x0075_5480,
            companion_wheel_menu_do_idle(Ptr<CompanionWheelMenu>)
        ),
        entry!(0x0075_5660, fn_00755660(f32) -> f64),
        entry!(0x0075_5680, fn_00755680(Ptr) -> bool),
        entry!(
            0x0075_56b0,
            companion_wheel_menu_do_gamepad(Ptr<CompanionWheelMenu>, i32, u32) -> bool
        ),
        entry!(
            0x0075_5760,
            companion_wheel_menu_do_enter(Ptr<CompanionWheelMenu>, i32, u32)
        ),
        entry!(
            0x0075_57d0,
            companion_wheel_menu_set_button_as_highlighted(Ptr<CompanionWheelMenu>, i32, u8)
        ),
        entry!(
            0x0075_5c50,
            companion_wheel_menu_set_button_as_highlighted_ov2(Ptr<CompanionWheelMenu>, u32)
        ),
        entry!(0x0075_5d90, fn_00755d90(Ptr<CompanionWheelMenu>, u32)),
        entry!(
            0x0075_5dc0,
            companion_wheel_menu_set_button_context_text(Ptr<CompanionWheelMenu>, i32)
        ),
        entry!(
            0x0075_60c0,
            companion_wheel_menu_do_toggle_near_far(Ptr<CompanionWheelMenu>)
        ),
        entry!(
            0x0075_61b0,
            companion_wheel_menu_do_toggle_aggressive_passive(Ptr<CompanionWheelMenu>)
        ),
        entry!(
            0x0075_62b0,
            companion_wheel_menu_do_toggle_ranged_melee(Ptr<CompanionWheelMenu>)
        ),
        entry!(
            0x0075_63a0,
            companion_wheel_menu_do_toggle_stay_follow(Ptr<CompanionWheelMenu>)
        ),
        entry!(0x0075_68d0, fn_007568d0(Ptr<CompanionWheelMenu>)),
        entry!(0x0075_6930, fn_00756930(Ptr<CompanionWheelMenu>)),
        entry!(0x0075_6960, fn_00756960(Ptr<CompanionWheelMenu>)),
        entry!(0x0075_6980, fn_00756980(Ptr<CompanionWheelMenu>)),
        entry!(
            0x0075_73d0,
            companion_wheel_menu_play_reactivity_bark(Ptr<CompanionWheelMenu>, u32)
        ),
        entry!(
            0x0075_75b0,
            companion_wheel_menu_run_follower_command_script(Ptr<CompanionWheelMenu>, u32)
        ),
        entry!(
            0x0075_7690,
            companion_wheel_menu_display_companion_wheel_subtitle(
                Ptr<CompanionWheelMenu>,
                u32,
                u32,
                u32,
                u32,
                u32,
            )
        ),
    ]
}
