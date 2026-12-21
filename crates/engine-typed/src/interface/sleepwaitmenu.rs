use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The object in `011dea0c` whose `00877720` (thiscall, no stack words) answers the controls
/// object, and the controls' state query (`00a24660`, thiscall, two words: control and mode;
/// mode 2 "went up", 1 "went down").
const CONTROLS_HOLDER: u32 = 0x011d_ea0c;
const CONTROLS_OF: u32 = 0x0087_7720;
const CONTROL_STATE: u32 = 0x00a2_4660;
/// The control both queries ask about (0xF).
const CONTROL_0F: u32 = 0xf;
/// The player (`PlayerCharacter *`, `011dea3c`), `PlayerCharacter::IsSleepingorResting`
/// (engine map, `0094df60`), `004d1360` (thiscall: a byte), `PlayerCharacter::
/// UpdateHardcoreMode` (engine map, `00969c30`), `0094df80` and `005cde20` (thiscall: a
/// word); none takes stack words.
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_IS_SLEEPING_OR_RESTING: u32 = 0x0094_df60;
const PLAYER_TEST_004D1360: u32 = 0x004d_1360;
const PLAYER_UPDATE_HARDCORE_MODE: u32 = 0x0096_9c30;
const PLAYER_STEP_0094DF80: u32 = 0x0094_df80;
const PLAYER_VALUE_005CDE20: u32 = 0x005c_de20;
/// `Interface::IsConsoleVisible` (engine map, `00703d50`; no arguments).
const IS_CONSOLE_VISIBLE: u32 = 0x0070_3d50;
/// The frame timer (`011f6394`) and its elapsed seconds (`0084d030`, thiscall, `ST0`).
const FRAME_TIMER: u32 = 0x011f_6394;
const ELAPSED_SECONDS: u32 = 0x0084_d030;
/// `1.0` (`double`).
const ONE: u32 = 0x0101_2070;
/// The object in `011dea10` and its `00455490` (thiscall, no stack words).
const OBJECT_011DEA10: u32 = 0x011d_ea10;
const OBJECT_STEP_00455490: u32 = 0x0045_5490;
/// `Tile::TextToTrait` (engine map, `00a01860`; cdecl, one word), the trait setter from an
/// integer (`00700320`, thiscall on a tile: trait, value) and `Tile::Poke` (engine map,
/// `00a01290`, thiscall on a tile: trait, `float`).
const TEXT_TO_TRAIT: u32 = 0x00a0_1860;
const SET_TRAIT_FROM_INT: u32 = 0x0070_0320;
const TILE_POKE: u32 = 0x00a0_1290;
/// `"_current_value"` and `"_SetInCode"`.
const CURRENT_VALUE_TEXT: u32 = 0x0107_02d8;
const SET_IN_CODE_TEXT: u32 = 0x0107_0250;
/// `SleepWaitMenu::SetTimeText` (engine map, `007c0000`; thiscall, no stack words).
const SET_TIME_TEXT: u32 = 0x007c_0000;
/// `pTiles[1]`, `fElapsedSecs`, `bRestingActive` and `bButtonReleased` (Xbox PDB offsets,
/// matching the PC code).
const TILE_1: u32 = 0x2c;
const ELAPSED_SECS: u32 = 0x40;
const RESTING_ACTIVE: u32 = 0x44;
const BUTTON_RELEASED: u32 = 0x46;

/// The state of control 0xF in `mode` (`00877720` on `011dea0c`'s object, then `00a24660`).
fn control_state(e: &mut Engine, mode: u32) -> u32 {
    let holder: u32 = e.global(CONTROLS_HOLDER);
    let controls = typed_call!(
        crate::game_update::FAMILY,
        0x0087_7720,
        crate::game_update::readers::controls(e, crate::word_as(holder))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::game_update::FAMILY,
        0x00a2_4660,
        crate::game_update::controls::control_state(
            e,
            crate::word_as(controls),
            crate::word_as(CONTROL_0F),
            crate::word_as(mode)
        )
    )
    .into_ret()
    .u32()
}

// Typed from 007c0580
/// `SleepWaitMenu::UpdateSleeping` (engine map; `ECX` only, the answer in `AL`). Control 0xF
/// going up sets `bButtonReleased`. When that is set and the control then goes down, or
/// when resting is active and the player is no longer sleeping or resting, the menu closes
/// unless the console is open: its vtable +0xC with (5, 0), answer false. Otherwise, while
/// resting is active, the frame's seconds (`0084d030` on `011f6394`) are added to
/// `fElapsedSecs`; once that reaches 1.0 (ordered) it restarts at 0, an hour passes
/// (`00455490` on `011dea10`'s object; `UpdateHardcoreMode` when the player's `004d1360`
/// answers true; the player's `0094df80`), the tile `pTiles[1]` gets `_current_value` =
/// the player's `005cde20` minus 1 and `_SetInCode` = 1.0, the time text is updated and the
/// answer is true. Every other path answers false.
pub fn sleep_wait_menu_update_sleeping(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    if control_state(e, 2) != 0 {
        e.mem.set_u8(base + BUTTON_RELEASED, 1);
    }
    let close = if e.mem.u8(base + BUTTON_RELEASED) != 0 && control_state(e, 1) != 0 {
        true
    } else if e.mem.u8(base + RESTING_ACTIVE) == 0 {
        false
    } else {
        let player: u32 = e.global(PLAYER);
        !typed_call!(
            crate::ai::FAMILY,
            0x0094_df60,
            crate::ai::movement::is_sleeping_or_resting(e, crate::word_as(player))
        )
        .into_ret()
        .bool()
    };
    if close && !e.call(IS_CONSOLE_VISIBLE, &args![]).bool() {
        e.vcall(base, 0xc, &args![5u32, 0u32]);
        return false;
    }
    if e.mem.u8(base + RESTING_ACTIVE) == 0 {
        return false;
    }
    let seconds = typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(FRAME_TIMER))
    )
    .into_ret()
    .st0;
    let sum = x87_add(seconds, x87_m32(e.mem.u32(base + ELAPSED_SECS)));
    e.mem.set_u32(base + ELAPSED_SECS, x87_store32(sum));
    let one: f64 = e.global(ONE);
    // FCOMP; TEST AH,1: goes on only when not below (C0 clear: ordered and >=).
    if !(x87_load32(e.mem.u32(base + ELAPSED_SECS)) >= one) {
        return false;
    }
    e.mem.set_u32(base + ELAPSED_SECS, 0);
    let object: u32 = e.global(OBJECT_011DEA10);
    e.call(OBJECT_STEP_00455490, &args![object]);
    let player: u32 = e.global(PLAYER);
    if typed_call!(
        crate::game_update::FAMILY,
        0x004d_1360,
        crate::game_update::readers::weight_mode_one(e, crate::word_as(player))
    )
    .into_ret()
    .bool()
    {
        let player: u32 = e.global(PLAYER);
        typed_call!(
            crate::ai::FAMILY,
            0x0096_9c30,
            crate::ai::playercharacter_p4::player_character_update_hardcore_mode(
                e,
                crate::word_as(player)
            )
        );
    }
    let player: u32 = e.global(PLAYER);
    typed_call!(
        crate::ai::FAMILY,
        0x0094_df80,
        crate::ai::combat_behavior::playercharacter_update_setting_float_pointer(
            e,
            crate::word_as(player)
        )
    );
    let player: u32 = e.global(PLAYER);
    let value = typed_call!(
        crate::scripts::FAMILY,
        0x005c_de20,
        crate::scripts::fields::tesscriptfunctions_read_i32_at_654(e, crate::word_as(player))
    )
    .into_ret()
    .u32()
    .wrapping_sub(1);
    let trait_id = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1860,
        crate::dispatch::text_traits::lookup(e, crate::word_as(CURRENT_VALUE_TEXT))
    )
    .into_ret()
    .u32();
    let tile = e.mem.u32(base + TILE_1);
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
    let trait_id = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1860,
        crate::dispatch::text_traits::lookup(e, crate::word_as(SET_IN_CODE_TEXT))
    )
    .into_ret()
    .u32();
    let tile = e.mem.u32(base + TILE_1);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1290,
        crate::dispatch::tile::poke(
            e,
            crate::word_as(tile),
            crate::word_as(trait_id),
            crate::word_as(1.0f32)
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x007c_0000,
        crate::interface::menu_navigation::sleep_wait_menu_set_time_text(e, crate::word_as(this))
    );
    true
}

/// `SleepWaitMenu::pMe` (Xbox PDB static; `011da920`) and `iUT_CurrentValue` (Xbox PDB
/// static; `011da918`: the `"_current_value"` trait id).
const OPEN_MENU: u32 = 0x011d_a920;
/// `bSleepingInBed` and `fPrevQuantity` (Xbox PDB offsets, matching the PC code).
const SLEEPING_IN_BED: u32 = 0x45;
/// The interface manager (`004b7210`) and its root tile (`00586150`); `00705770` (no
/// arguments: the menu class the code compares with).
const INTERFACE_MANAGER: u32 = 0x004b_7210;
const MANAGER_ROOT_00586150: u32 = 0x0058_6150;
const MENU_CLASS_00705770: u32 = 0x0070_5770;
/// `Tile::GetMenuByClass` (`00a09030`, `cdecl`), `Tile::ReadFile` (`00a01b00`),
/// `Tile::GetMenu` (`00a03c90`), `Menu::SetMenuTile` (`00a1dc70`),
/// `Menu::PrepForVisibility` (`00a1dc20`), `Menu::StartFadeOut` (`00a1d910`),
/// `Tile::GetMaximumDepth` (`00a01530`, `ST0`), `Tile::GetChildByName` (`00a03da0`) and the
/// menu's tile (`00726070`).
const GET_MENU_BY_CLASS: u32 = 0x00a0_9030;
const TILE_READ_FILE: u32 = 0x00a0_1b00;
const TILE_GET_MENU: u32 = 0x00a0_3c90;
const MENU_SET_MENU_TILE: u32 = 0x00a1_dc70;
const MENU_PREP_FOR_VISIBILITY: u32 = 0x00a1_dc20;
const TILE_GET_MAXIMUM_DEPTH: u32 = 0x00a0_1530;
const TILE_GET_CHILD_BY_NAME: u32 = 0x00a0_3da0;
/// `007abdb0` (`thiscall` on the menu, a byte: whether its tiles are there).
const MENU_CHECK_007ABDB0: u32 = 0x007a_bdb0;
/// The tile trait calls: string (`00a01350`), `float` set (`00a012d0`) and get (`00a011b0`,
/// `ST0`), `Tile::IsTrue` (`00a01230`, a byte).
const TILE_SET_STRING: u32 = 0x00a0_1350;
const TILE_SET_FLOAT: u32 = 0x00a0_12d0;
const TILE_GET_FLOAT: u32 = 0x00a0_11b0;
/// The debug message printer (`005b5e40`, `cdecl`).
const DEBUG_MESSAGE: u32 = 0x005b_5e40;
/// `BSAudio::QInstance` (`00453a70`), `GetSoundHandleByName` (`00ad7550`, three words),
/// `BSSoundHandle::Play` (`00ad8830`, one word) and the handle's destructor (`00483710`).
const AUDIO_INSTANCE: u32 = 0x0045_3a70;
const AUDIO_GET_SOUND_HANDLE_BY_NAME: u32 = 0x00ad_7550;
const SOUND_HANDLE_PLAY: u32 = 0x00ad_8830;
const SOUND_HANDLE_DESTROY: u32 = 0x0048_3710;
/// A game setting's string (`00403df0`) and the address of its value (`00403e20`).
const SETTING_STRING: u32 = 0x0040_3df0;
const SETTING_VALUE: u32 = 0x0040_3e20;
/// The bounded string copy (`00406d30`, `cdecl`: buffer, size, text), the bounded formatter
/// (`00406d00`, `cdecl`), `toupper` (`00eca7f4`, `cdecl`), the `float` to integer helper
/// (`00406d90`, `cdecl`, one `float`) and `_ftol2` (`00ec62c0`, `ST0`).
const COPY_00406D30: u32 = 0x0040_6d30;
const FORMAT_00406D00: u32 = 0x0040_6d00;
const TOUPPER: u32 = 0x00ec_a7f4;

/// `"Data\Menus\sleep_wait_menu.xml"`, the creation failure message,
/// `"UIPopUpMessageGeneral"`, `"%s %s?"`, `"1 %s"`, `"SWM_Background"`,
/// `"%s, %s, %d:%02d %s"` and `"%d %s"`.
const MENU_FILE_TEXT: u32 = 0x0107_6468;
const CREATION_FAILED_TEXT: u32 = 0x0107_6410;
const POP_UP_SOUND_TEXT: u32 = 0x0102_5cc4;
const QUESTION_FORMAT: u32 = 0x0107_4e34;
const ONE_HOUR_FORMAT: u32 = 0x0107_6404;
const BACKGROUND_TEXT: u32 = 0x0107_63f4;
const BYTE_SCALE_DOUBLE: u32 = 0x0101_e568;
const VALUE_6006_DOUBLE: u32 = 0x0107_04f0;
const VALUE_102_DOUBLE: u32 = 0x0107_04e8;
/// The settings the menu's texts come from (`Setting` objects).
const SETTING_011D3948: u32 = 0x011d_3948;
const SETTING_011D23AC: u32 = 0x011d_23ac;
const SETTING_011D2910: u32 = 0x011d_2910;
const SETTING_011D448C: u32 = 0x011d_448c;
const SETTING_011D29F4: u32 = 0x011d_29f4;
const SETTING_011D3174: u32 = 0x011d_3174;

/// A tile's string trait `0xfc4` (`00a01350` with 1).
fn set_text(e: &mut Engine, tile: u32, text: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(tile),
            crate::word_as(0xfc4u32),
            crate::word_as(text),
            crate::word_as(1u32)
        )
    );
}

/// A game setting's string (`00403df0`).
fn setting_string(e: &mut Engine, setting: u32) -> u32 {
    typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(setting))
    )
    .into_ret()
    .u32()
}

/// The open menu (`pMe`).
fn open_menu(e: &Engine) -> u32 {
    e.global(OPEN_MENU)
}

// Typed from 007bfc30
/// `SleepWaitMenu::Create` (engine map; `cdecl`, one word: a byte, sleeping in a bed).
/// Returns the menu's tile, or 0.
///
/// An open menu of class `00705770()` is deleted (vtable slot 0 with 1);
/// `sleep_wait_menu.xml` is read (`Tile::ReadFile` on the interface manager's root) and its
/// menu becomes `pMe`. When that is of the class (vtable +0x34): the tile becomes the
/// menu's; when `007abdb0` answers false a message is logged and 0 returned. Otherwise
/// `"UIPopUpMessageGeneral"` plays, a trait `0xfa7` of 6006 or 102 gets the maximum depth
/// as trait `0xfad`, `bSleepingInBed` is stored and the texts are set: the verb (a setting's
/// string, one for sleeping and one for waiting, copied into a stack buffer) in
/// `"%s %s?"` after a setting's string on tile 0; the verb with its first letter upper-cased
/// (`toupper`) on tile 4; `"1 %s"` of a setting's string on tile 2; the time text
/// (`SetTimeText`); a setting's string on tile 5; trait `0xfa9` of the child
/// `"SWM_Background"` of the menu's tile = the `float` setting at `011d3174` times 255.0.
/// The menu is prepared for visibility and the tile returned. When no such menu was made, a
/// menu that has a tile is deleted (vtable slot 0 with 1) and 0 returned.
pub fn sleep_wait_menu_create(e: &mut Engine, sleeping: u8) -> u32 {
    let manager = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    )
    .into_ret()
    .u32();
    let class = e.call(MENU_CLASS_00705770, &args![]).u32();
    let open = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(class))
    )
    .into_ret()
    .u32();
    if open != 0 {
        e.vcall(open, 0, &args![1u32]);
    }
    let root = typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(manager))
    )
    .addr();
    let tile = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1b00,
        crate::dispatch::tile_graph::read_file(
            e,
            crate::word_as(root),
            crate::word_as(MENU_FILE_TEXT)
        )
    )
    .addr();
    let menu = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3c90,
        crate::dispatch::tile_graph::get_menu(e, crate::word_as(tile))
    )
    .addr();
    e.set_global(OPEN_MENU, menu);
    let made = open_menu(e) != 0 && {
        let class = e.vcall(open_menu(e), 0x34, &args![]).u32();
        class == e.call(MENU_CLASS_00705770, &args![]).u32()
    };
    if !made {
        if open_menu(e) != 0
            && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, open_menu(e))) != 0
        {
            let menu = open_menu(e);
            if menu != 0 {
                e.vcall(menu, 0, &args![1u32]);
            }
        }
        return 0;
    }
    let menu = open_menu(e);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_dc70,
        crate::dispatch::menu_archive::set_tile(
            e,
            crate::word_as(menu),
            crate::word_as(tile),
            crate::word_as(0u32)
        )
    );
    let menu = open_menu(e);
    if !typed_call!(
        crate::interface::FAMILY,
        0x007a_bdb0,
        crate::interface::quantity_menu::fn_007abdb0(e, crate::word_as(menu))
    )
    .into_ret()
    .bool()
    {
        e.call(DEBUG_MESSAGE, &args![CREATION_FAILED_TEXT]);
        return 0;
    }
    e.with_stack(0xc, |e, local| {
        let audio = typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        )
        .into_ret()
        .u32();
        let handle = e
            .call(
                AUDIO_GET_SOUND_HANDLE_BY_NAME,
                &args![audio, local, POP_UP_SOUND_TEXT, 0x121u32],
            )
            .u32();
        typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(local))
        );
    });
    let first: f64 = e.global(VALUE_6006_DOUBLE);
    let second: f64 = e.global(VALUE_102_DOUBLE);
    let matches = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfa7u32))
    )
    .into_ret()
    .f64()
        == first
        || typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfa7u32))
        )
        .into_ret()
        .f64()
            == second;
    if matches {
        let depth = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1530,
            crate::dispatch::tile_graph::get_maximum_depth(e)
        )
        .into_ret()
        .f64();
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(tile),
                crate::word_as(0xfadu32),
                crate::word_as(x87_store32(depth)),
                crate::word_as(1u32)
            )
        );
    }
    e.mem.set_u8(open_menu(e) + SLEEPING_IN_BED, sleeping);
    e.with_stack(0x210, |e, buffers| {
        let verb = buffers.addr();
        let line = verb + 0x108;
        let setting = if sleeping != 0 {
            SETTING_011D3948
        } else {
            SETTING_011D23AC
        };
        let text = setting_string(e, setting);
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(verb),
                crate::word_as(0x104u32),
                crate::word_as(text)
            )
        );
        let text = setting_string(e, SETTING_011D2910);
        e.call(
            FORMAT_00406D00,
            &args![line, 0x104u32, QUESTION_FORMAT, text, verb],
        );
        let tile = e.mem.u32(open_menu(e) + 0x28);
        set_text(e, tile, line);
        let first = e.mem.u8(verb) as i8 as i32;
        let upper = typed_call!(
            crate::crt::FAMILY,
            0x00ec_a7f4,
            crate::crt::string::toupper(e, crate::word_as(first))
        )
        .into_ret()
        .u32();
        e.mem.set_u8(verb, upper as u8);
        let tile = e.mem.u32(open_menu(e) + 0x38);
        set_text(e, tile, verb);
        let text = setting_string(e, SETTING_011D448C);
        e.call(
            FORMAT_00406D00,
            &args![line, 0x104u32, ONE_HOUR_FORMAT, text],
        );
        let tile = e.mem.u32(open_menu(e) + 0x30);
        set_text(e, tile, line);
    });
    let menu = open_menu(e);
    e.inline_helper()
        .call(0x007c_0000, &args![Ptr::<()>::new(menu)]);
    let text = setting_string(e, SETTING_011D29F4);
    let tile_5 = e.mem.u32(open_menu(e) + 0x3c);
    set_text(e, tile_5, text);
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(SETTING_011D3174))
    )
    .into_ret()
    .u32();
    let scale: f64 = e.global(BYTE_SCALE_DOUBLE);
    let alpha = x87_store32(x87_mul(x87_load32(e.mem.u32(value)), scale));
    let menu = open_menu(e);
    let root = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, menu));
    let child = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3da0,
        crate::dispatch::tile::child_by_name(
            e,
            crate::word_as(root),
            crate::word_as(BACKGROUND_TEXT)
        )
    )
    .addr();
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(child),
            crate::word_as(0xfa9u32),
            crate::word_as(x87_quiet_bits(alpha)),
            crate::word_as(1u32)
        )
    );
    let menu = open_menu(e);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_dc20,
        crate::dispatch::menu_archive::prepare_visibility(
            e,
            crate::word_as(menu),
            crate::word_as(0u32)
        )
    );
    tile
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x007b_fc30, sleep_wait_menu_create(u8) -> u32),
        entry!(0x007c_0580, sleep_wait_menu_update_sleeping(Ptr) -> bool),
    ]
}
