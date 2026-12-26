//! The commands that open a menu: the three gambling tables, the two queued menus that take a
//! container-like reference, and the two that call the interface with a count.

use engine_core::prelude::*;
use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn};

use super::commands::parse_params;
use super::script_args::ScriptArgs;

/// The logging stub (`005b5e40`), which YUP and xNVSE may replace: by address.
const LOG_STUB: u32 = 0x005b_5e40;
/// The `PlayerCharacter` singleton pointer.
const PLAYER: u32 = 0x011d_ea3c;
/// The form type of a base form whose reference goes along with the queued menus.
const FORM_TYPE_17: u8 = 0x17;
/// `"Invalid EditorFormID used in script ShowSlotMachineMenu ..."`
const MSG_SLOT_MACHINE_FORM: u32 = 0x0103_b880;
/// `"Invalid Parameters used in script ShowSlotMachineMenu "`
const MSG_SLOT_MACHINE_PARAMETERS: u32 = 0x0103_b8d8;
/// `"Invalid EditorFormID used in script ShowBlackJackMenu ..."`
const MSG_BLACK_JACK_FORM: u32 = 0x0103_b910;
/// `"Invalid Parameters used in script ShowBlackJackMenu "`
const MSG_BLACK_JACK_PARAMETERS: u32 = 0x0103_b968;
/// `"Invalid EditorFormID used in script ShowBlackJackMenu ..."` (the roulette command carries the
/// blackjack text).
const MSG_ROULETTE_FORM: u32 = 0x0103_b9a0;
/// `"Invalid Parameters used in script ShowRouletteMenu"`
const MSG_ROULETTE_PARAMETERS: u32 = 0x0103_b9f8;

/// What the three gambling-table commands share: the four parsed words when there is a player, they
/// parse and the first (the casino) is not zero. A failure reports one of the two texts. The game
/// leaves the first local unset before the parse; it is 0 here.
fn table_parameters(
    e: &mut Engine,
    a: ScriptArgs,
    invalid_parameters: u32,
    invalid_form: u32,
) -> Option<[u32; 4]> {
    if e.global::<u32>(PLAYER) == 0 {
        return None;
    }
    let Some(words) = parse_params(e, a, [0; 4]) else {
        e.call(LOG_STUB, &args![invalid_parameters]);
        return None;
    };
    if words[0] == 0 {
        e.call(LOG_STUB, &args![invalid_form]);
        return None;
    }
    Some(words)
}

// Typed from 005cf040
/// `Script::ShowSlotMachineMenu` (Xbox PDB): the menu gets the four parsed words and a 0 it does
/// not read. Always true.
pub fn show_slot_machine_menu(e: &mut Engine, a: ScriptArgs) -> bool {
    if let Some([casino, b, c, d]) =
        table_parameters(e, a, MSG_SLOT_MACHINE_PARAMETERS, MSG_SLOT_MACHINE_FORM)
    {
        typed_call!(
            crate::interface::FAMILY,
            0x007c_0a40,
            crate::interface::character_menus::slot_machine_menu_create(
                e,
                casino,
                crate::word_as(b),
                crate::word_as(c),
                crate::word_as(d)
            ); words casino, b, c, d; unused 0u32
        );
    }
    true
}

// Typed from 005cf0f0
/// `Script::ShowBlackJackMenu` (Xbox PDB): the menu gets three parsed words, a 0 (not the fourth
/// parsed word) and another 0 it does not read. Always true.
pub fn show_black_jack_menu(e: &mut Engine, a: ScriptArgs) -> bool {
    if let Some([casino, b, c, _]) =
        table_parameters(e, a, MSG_BLACK_JACK_PARAMETERS, MSG_BLACK_JACK_FORM)
    {
        typed_call!(
            crate::interface::FAMILY,
            0x0073_3630,
            crate::interface::blackjack_menu::black_jack_menu_create(e, casino, b, c, 0i32);
            words casino, b, c, 0u32; unused 0u32
        );
    }
    true
}

// Typed from 005cf1a0
/// `Script::ShowRouletteMenu` (Xbox PDB): as [`show_slot_machine_menu`].
pub fn show_roulette_menu(e: &mut Engine, a: ScriptArgs) -> bool {
    if let Some([casino, b, c, d]) =
        table_parameters(e, a, MSG_ROULETTE_PARAMETERS, MSG_ROULETTE_FORM)
    {
        typed_call!(
            crate::interface::FAMILY,
            0x007b_be20,
            crate::interface::roulette_menu::roulette_menu_create(
                e,
                casino,
                crate::word_as(b),
                crate::word_as(c),
                crate::word_as(d)
            ); words casino, b, c, d; unused 0u32
        );
    }
    true
}

/// Queues `menu`. The reference the command runs on goes along when its base form has type `0x17`.
fn queue_menu(e: &mut Engine, a: ScriptArgs, menu: u32) -> bool {
    let mut reference = 0;
    if !a.this_obj.is_null() {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, a.this_obj));
        let kind = typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
        );
        if kind == FORM_TYPE_17 {
            reference = a.this_obj.addr();
        }
    }
    engine_core::typed_call!(crate::interface::FAMILY, 0x0070_9470, crate::interface::interface_cpp_p2::interface_queue_menu_create(e, crate::word_as(menu), crate::word_as(reference), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(1u32)); words menu, reference, 0u32, 0u32, 1u32 ; unused 0u32);
    true
}

// Typed from 005cfcd0
/// Queues menu 2 (see [`queue_menu`]). Always true.
pub fn queue_menu_2(e: &mut Engine, a: ScriptArgs) -> bool {
    queue_menu(e, a, 2)
}

// Typed from 005cfd20
/// Queues menu 3 (see [`queue_menu`]). Always true.
pub fn queue_menu_3(e: &mut Engine, a: ScriptArgs) -> bool {
    queue_menu(e, a, 3)
}

/// Parses one count (3 when it is not given; the parse's answer is not checked) and calls
/// `00705830(0, count - 1, flag)`.
fn call_with_count(e: &mut Engine, a: ScriptArgs, flag: u32) -> bool {
    let count = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 3);
        a.parse(e, &[slot.addr()]);
        e.mem.u32(slot.addr())
    });
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_5830,
        crate::interface::interface_cpp::fn_00705830(
            e,
            crate::word_as(0u32),
            crate::word_as(count.wrapping_sub(1)),
            crate::word_as(flag)
        )
    );
    true
}

// Typed from 005d7430
/// [`call_with_count`] with flag 0. Always true.
pub fn interface_count_flag_0(e: &mut Engine, a: ScriptArgs) -> bool {
    call_with_count(e, a, 0)
}

// Typed from 005d7480
/// [`call_with_count`] with flag 1. Always true.
pub fn interface_count_flag_1(e: &mut Engine, a: ScriptArgs) -> bool {
    call_with_count(e, a, 1)
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005c_f040, show_slot_machine_menu(ScriptArgs) -> bool),
        entry!(0x005c_f0f0, show_black_jack_menu(ScriptArgs) -> bool),
        entry!(0x005c_f1a0, show_roulette_menu(ScriptArgs) -> bool),
        entry!(0x005c_fcd0, queue_menu_2(ScriptArgs) -> bool),
        entry!(0x005c_fd20, queue_menu_3(ScriptArgs) -> bool),
        entry!(0x005d_7430, interface_count_flag_0(ScriptArgs) -> bool),
        entry!(0x005d_7480, interface_count_flag_1(ScriptArgs) -> bool),
    ]
}
