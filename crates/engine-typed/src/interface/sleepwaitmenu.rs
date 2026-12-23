use crate::crt::low_byte;
use crate::interface::loading_menu::setting_string;
use crate::interface::recipemenu::set_category_title as set_text;
use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The object in `011dea0c` whose `00877720` (thiscall, no stack words) answers the controls
/// object, and the controls' state query (`00a24660`, thiscall, two words: control and mode;
/// mode 2 "went up", 1 "went down").
const CONTROLS_HOLDER: u32 = 0x011d_ea0c;
/// The control both queries ask about (0xF).
const CONTROL_0F: u32 = 0xf;
/// The player (`PlayerCharacter *`, `011dea3c`), `PlayerCharacter::IsSleepingorResting`
/// (engine map, `0094df60`), `004d1360` (thiscall: a byte), `PlayerCharacter::
/// UpdateHardcoreMode` (engine map, `00969c30`), `0094df80` and `005cde20` (thiscall: a
/// word); none takes stack words.
const PLAYER: u32 = 0x011d_ea3c;
/// The frame timer (`011f6394`) and its elapsed seconds (`0084d030`, thiscall, `ST0`).
const FRAME_TIMER: u32 = 0x011f_6394;
/// `1.0` (`double`).
const ONE: u32 = 0x0101_2070;
/// The object in `011dea10` and its `00455490` (thiscall, no stack words).
const TES_POINTER: u32 = 0x011d_ea10;
const RUN_SCRIPTS_PASS: u32 = 0x0045_5490;
/// `"_current_value"` and `"_SetInCode"`.
const CURRENT_VALUE_TEXT: u32 = 0x0107_02d8;
const SET_IN_CODE_TEXT: u32 = 0x0107_0250;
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
/// `SleepWaitMenu::UpdateSleeping`.
#[allow(clippy::neg_cmp_op_on_partial_ord)]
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
    if close
        && !engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_3d50,
            crate::interface::interface_cpp::interface_is_console_visible(e)
        )
    {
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
    let object: u32 = e.global(TES_POINTER);
    e.call(RUN_SCRIPTS_PASS, &args![object]);
    let player: u32 = e.global(PLAYER);
    if typed_call!(
        crate::game_update::FAMILY,
        0x004d_1360,
        crate::game_update::readers::is_hardcore(e, crate::word_as(player))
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
/// The debug message printer (`005b5e40`, `cdecl`).
const DEBUG_MESSAGE: u32 = 0x005b_5e40;
const AUDIO_GET_SOUND_HANDLE_BY_NAME: u32 = 0x00ad_7550;
const FORMAT_TEXT: u32 = 0x0040_6d00;

/// `"Data/Menus/sleep_wait_menu.xml"`, the creation failure message,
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
const SETTING_SLEEP: u32 = 0x011d_3948;
const SETTING_WAIT: u32 = 0x011d_23ac;
const SETTING_HOW_MANY_WAIT: u32 = 0x011d_2910;
const SETTING_HOUR: u32 = 0x011d_448c;
const SETTING_CANCEL: u32 = 0x011d_29f4;
const SETTING_MENU_BACKGROUND_OPACITY: u32 = 0x011d_3174;

/// The open menu (`pMe`).
fn open_menu(e: &Engine) -> u32 {
    e.global(OPEN_MENU)
}

// Typed from 007bfc30
/// `SleepWaitMenu::Create`.
pub fn sleep_wait_menu_create(e: &mut Engine, sleeping: u8) -> u32 {
    let manager = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::interface_manager_singleton(e)
    )
    .into_ret()
    .u32();
    let class = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_5770,
        crate::interface::interface_cpp::fn_00705770(e)
    );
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
        class
            == engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_5770,
                crate::interface::interface_cpp::fn_00705770(e)
            )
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
            SETTING_SLEEP
        } else {
            SETTING_WAIT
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
        let text = setting_string(e, SETTING_HOW_MANY_WAIT);
        e.call(
            FORMAT_TEXT,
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
        e.mem.set_u8(verb, low_byte(upper));
        let tile = e.mem.u32(open_menu(e) + 0x38);
        set_text(e, tile, verb);
        let text = setting_string(e, SETTING_HOUR);
        e.call(FORMAT_TEXT, &args![line, 0x104u32, ONE_HOUR_FORMAT, text]);
        let tile = e.mem.u32(open_menu(e) + 0x30);
        set_text(e, tile, line);
    });
    let menu = open_menu(e);
    e.inline_helper()
        .call(0x007c_0000, &args![Ptr::<()>::new(menu)]);
    let text = setting_string(e, SETTING_CANCEL);
    let tile_5 = e.mem.u32(open_menu(e) + 0x3c);
    set_text(e, tile_5, text);
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(
            e,
            crate::word_as(SETTING_MENU_BACKGROUND_OPACITY)
        )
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
