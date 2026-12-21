use engine_core::prelude::*;
use engine_core::types::BSSimpleArray;
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `SystemColorManager::SystemColor` (Xbox PDB), 0x0C bytes: vtable,
    /// then the id string.
    pub struct SystemColor: 0x0C {
        /// `strXMLID` (Xbox PDB): a `BSStringT<char>`.
        0x04 strXMLID: u32,
    }
}

layout! {
    /// `InterfaceManager::TutorialManager` (Xbox PDB), 0xAC bytes: 0x29
    /// message words, then the two fields below. A message word holds bit 0
    /// and bit 1 flags, in bits 2..7 a menu id relative to `0x3e9` (0 =
    /// none) and in bits 8..31 a delay.
    pub struct TutorialManager: 0xAC {
        /// `eDisplayID` (Xbox PDB): index of the message being shown, `0x29`
        /// for none.
        0xA4 eDisplayID: i32,
        /// `uiNextDisplay` (Xbox PDB): time at which the next message is
        /// due, 0 for none.
        0xA8 uiNextDisplay: u32,
    }
}

layout! {
    /// `InterfaceManager` (Xbox PDB): the fields this part uses, at their PC
    /// offsets. The Xbox build is 0x478 bytes.
    pub struct InterfaceManagerFields: 0x478 {
        /// `cMenuMode` (Xbox PDB).
        0x0C cMenuMode: u32,
        /// The float `DoWheelMove` divides (`fMouseWheel` in the Xbox PDB,
        /// which has it at +0x44; the PC code reads +0x40).
        0x40 fMouseWheel: f32,
        /// `bShowMouse` (Xbox PDB name at the same offset): the menu button
        /// helpers do nothing while it is set.
        0x7D bShowMouse: bool,
        /// `bPreLoadMainMenus` (Xbox PDB).
        0xC8 bPreLoadMainMenus: bool,
        /// `bFirstChanceLoad` (Xbox PDB).
        0xC9 bFirstChanceLoad: bool,
        /// `bIsInRenderedMenu` (Xbox PDB).
        0x168 bIsInRenderedMenu: bool,
        /// `pCurrentRenderedMenu` (Xbox PDB): `FORenderedMenu*`.
        0x16C pCurrentRenderedMenu: Ptr,
    }
}

/// `004b7210`: the interface manager object (the word at `011d8a80`).
const GET_MANAGER: u32 = 0x004b_7210;
/// The manager pointer itself.
const MANAGER_GLOBAL: u32 = 0x011d_8a80;
/// `004b71d0`: true when the manager exists and its helper object reports
/// ready (`bool`).
const MANAGER_READY: u32 = 0x004b_71d0;
/// `004a4040`: `bool` (tests a global object with 1).
const IS_IN_SPECIAL_MODE: u32 = 0x004a_4040;
/// `0070ec00`: true when the word at `011d8950` is not zero.
const IS_FLAG_011D8950_SET: u32 = 0x0070_ec00;
/// `005d4a40`: returns true.
const ALWAYS_TRUE: u32 = 0x005d_4a40;
/// Tile trait setter (`00700320`): tile, trait id, value.
const TILE_SET_VALUE: u32 = 0x0070_0320;
/// Tile trait getter (`00a011b0`, value in ST0): tile, trait id.
const TILE_GET_VALUE: u32 = 0x00a0_11b0;
/// Trait id the pre-load and the rendered menu entry set to 0 (`0xfa3`).
const TRAIT_ENABLED: u32 = 0xfa3;
/// `00702680`, `cdecl`: menu id, second flag; returns `bool` (the menu is
/// visible).
const IS_MENU_ID_VISIBLE: u32 = 0x0070_2680;
/// `00702450`, `cdecl`: true when the menu id is the top one.
const IS_TOP_MENU_ID: u32 = 0x0070_2450;
/// `007024e0`: true when the top menu is faded in.
const IS_TOP_MENU_FADED_IN: u32 = 0x0070_24e0;
/// `InterfaceManager::GetEnterStackTop` (Xbox PDB), on the manager.
const GET_ENTER_STACK_TOP: u32 = 0x0071_4f00;
/// `0071b160`, `cdecl`: an object (called with 1) whose signed byte at
/// `+0x38` `004a4020` tests.
const GET_STATE_OBJECT: u32 = 0x0071_b160;
/// `004a4020`: true when the signed byte at `+0x38` of the object is
/// positive.
const STATE_OBJECT_FLAG: u32 = 0x004a_4020;
/// The head node of the global list of input handlers (a static object).
const HANDLER_LIST: u32 = 0x011d_8b54;
/// `004839c0`, `cdecl`: the form with the given form id (0 when unknown).
const LOOKUP_FORM_BY_ID: u32 = 0x0048_39c0;
/// `__RTDynamicCast` (`00ec43fb`, `cdecl`): pointer, 0, source type
/// descriptor, target type descriptor, 0.
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// The type descriptors the tutorial message casts use.
const CAST_SOURCE_TYPE: u32 = 0x0118_3028;
const CAST_TARGET_TYPE: u32 = 0x0118_6130;
/// `00457fe0`: the current time in milliseconds (`u32`).
const GET_TIME: u32 = 0x0045_7fe0;

/// The pointer stored at `011dea3c` (its `+0x66d` byte has a flag bit 4;
/// `0095f530` and `00967ae0` work on it).
const OBJECT_011DEA3C: u32 = 0x011d_ea3c;
/// Gamepad state `CheckMenuButton` reads: signed 16-bit stick axes, 16-bit
/// button masks (the old state at `58`, the new at `70`) and trigger bytes.
const PAD_BUTTONS_OLD: u32 = 0x011d_8a58;
const PAD_BUTTONS_NEW: u32 = 0x011d_8a70;
const PAD_AXIS_OLD_X: u32 = 0x011d_8a5c;
const PAD_AXIS_OLD_Y: u32 = 0x011d_8a5e;
const PAD_AXIS_NEW_X: u32 = 0x011d_8a74;
const PAD_AXIS_NEW_Y: u32 = 0x011d_8a76;
const PAD_TRIGGER_OLD_LEFT: u32 = 0x011d_8a5a;
const PAD_TRIGGER_OLD_RIGHT: u32 = 0x011d_8a5b;
const PAD_TRIGGER_NEW_LEFT: u32 = 0x011d_8a72;
const PAD_TRIGGER_NEW_RIGHT: u32 = 0x011d_8a73;

/// Number of entries of the tutorial message table (`0x29`).
const TUTORIAL_MESSAGE_COUNT: i32 = 0x29;
/// The form id of tutorial message `n` is this plus `n` (`0x168`).
const TUTORIAL_FIRST_FORM_ID: u32 = 0x168;
/// First and last menu id of the menu id range (`0x3e9`..`0x43c`).
const FIRST_MENU_ID: u32 = 0x3e9;

/// The value a callee leaves in `ST0`.
fn st0(r: Ret) -> f64 {
    r.f64()
}

/// The address of the item word of list node `node` (`006815c0`).
fn list_item_word(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node))
}

/// The next node of the handler list (`00726070`).
fn list_next(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

/// Word `index` of the tutorial message table.
fn message_word(e: &Engine, this: Ptr<TutorialManager>, index: i32) -> u32 {
    e.mem
        .u32(this.addr().wrapping_add((index as u32).wrapping_mul(4)))
}

fn set_message_word(e: &mut Engine, this: Ptr<TutorialManager>, index: i32, value: u32) {
    e.mem.set_u32(
        this.addr().wrapping_add((index as u32).wrapping_mul(4)),
        value,
    );
}

/// The menu id offset (bits 2..7) of a message word.
fn message_menu_field(word: u32) -> u32 {
    (word >> 2) & 0x3f
}

/// The state of a button from whether it is down now and was before: 0 for
/// both, 2 for newly down, 1 for released, `-1` for up in both.
fn button_state(down_now: bool, down_before: bool) -> i32 {
    match (down_now, down_before) {
        (true, true) => 0,
        (true, false) => 2,
        (false, true) => 1,
        (false, false) => -1,
    }
}

// Typed from 00717280
/// `InterfaceManager::PlayMenuSound` (Xbox PDB), static: plays the menu
/// sound for `sound_id` (ids 1, 2, 3, 4, 8, 10, 19, 20, 21 and 36 have a
/// sound, the others and `-1` play nothing). The sound is looked up by name
/// in the audio system (`BSAudio::GetSoundHandleByName`, flags `0x121`) and
/// played through a `BSSoundHandle`.
pub fn interface_manager_play_menu_sound(e: &mut Engine, sound_id: i32) {
    // Names, read from the exe: "UIMenuOK", "UIMenuCancel",
    // "UIMenuPrevNext", "UIMenuFocus", "UIPopUpQuestNew",
    // "UIPopUpMessageGeneral", "UILevelUp", "UIMenuMode".
    let name = match sound_id {
        1 => Some(0x0106_f380),
        2 | 20 => Some(0x0106_f360),
        3 => Some(0x0106_f38c),
        4 => Some(0x0106_f39c),
        8 => Some(0x0106_f370),
        10 | 19 => Some(0x0102_5cc4),
        21 => Some(0x0106_f354),
        36 => Some(0x0106_f060),
        _ => None,
    };
    e.with_stack(12, |e, handle| {
        // BSSoundHandle constructor (id -1, not playing).
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_a250,
            crate::extra_data::access::sound_handle_init(e, crate::word_as(handle))
        );
        if let Some(name) = name {
            e.with_stack(12, |e, found| {
                let audio = typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_3a70,
                    crate::game_update::readers::audio(e)
                )
                .into_ret()
                .u32();
                let result = e.call(0x00ad_7550, &args![audio, found, name, 0x121u32]);
                // BSSoundHandle copy (id, flag byte, third word).
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8900,
                    crate::extra_data::access::sound_handle_copy(
                        e,
                        crate::word_as(handle),
                        crate::word_as(result.u32())
                    )
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0048_3710,
                    crate::dispatch::refs::nothing_1(e, crate::word_as(found))
                );
            });
            // BSSoundHandle::Play (Xbox PDB).
            typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8830,
                crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
            );
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );
    });
}

// Typed from 00717660
/// `InterfaceManager::PreLoadMainMenus` (Xbox PDB): when `bPreLoadMainMenus`
/// is set, creates each of five menus (`00704be0`, `007048c0`, `00704490`,
/// `007046c0`, `00704140`), sets trait `0xfa3` of each created tile to 0,
/// runs `00705b70(0, 0, 4, 0x3eb)` and `HideMenus` (`00703610`), and clears
/// the flag.
pub fn interface_manager_pre_load_main_menus(e: &mut Engine, this: Ptr<InterfaceManagerFields>) {
    if !e.get(this, InterfaceManagerFields::bPreLoadMainMenus) {
        return;
    }
    for create in [
        0x0070_4be0,
        0x0070_48c0,
        0x0070_4490,
        0x0070_46c0,
        0x0070_4140,
    ] {
        let menu = e.call(create, &args![]).u32();
        if menu != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(menu),
                    crate::word_as(TRAIT_ENABLED),
                    crate::word_as(0u32)
                )
            );
        }
    }
    e.call(0x0070_5b70, &args![0u32, 0u32, 4u32, 0x3ebu32]);
    e.call(0x0070_3610, &args![]);
    e.set(this, InterfaceManagerFields::bPreLoadMainMenus, false);
}

// Typed from 007177c0
/// A screen measure as a `float` in `ST0`: when `004de080` is true,
/// `004de0e0()` times the double at `010290c0` (rounded to `float`);
/// otherwise the integer setting at `011d8bfc` (when `00707b40` is true) or
/// `011d8bd8`, exactly. Returned as an `f64` so the integer stays exact.
pub fn fn_007177c0(e: &mut Engine) -> f64 {
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_e080,
        crate::cell_refs::methods::renderer_read_global_eyefinity_flag(e)
    )
    .into_ret()
    .bool()
    {
        let value = st0(typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_e0e0,
            crate::cell_refs::fields::renderer_read_eyefinity_view_width(e)
        )
        .into_ret());
        let scale: f64 = e.global(0x0102_90c0);
        return (value * scale) as f32 as f64;
    }
    let setting = if e.call(0x0070_7b40, &args![]).bool() {
        0x011d_8bfc
    } else {
        0x011d_8bd8
    };
    let value = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    e.mem.i32(value) as f64
}

// Typed from 00717860
/// `InterfaceManager::GetMenuHeight` (Xbox PDB), static: the integer
/// `00717890()` divided by the `float` `00715da0()` returns, rounded to
/// `float`.
pub fn interface_manager_get_menu_height(e: &mut Engine) -> f32 {
    let height = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_7890,
        crate::interface::fields::interfacemanager_read_integer(e)
    );
    let divisor = st0(typed_call!(
        crate::interface::FAMILY,
        0x0071_5da0,
        crate::interface::interface_manager::fn_00715da0(e)
    )
    .into_ret());
    (height as f64 / divisor) as f32
}

// Typed from 007178a0
/// `InterfaceManager::IsInPipboyMenu` (Xbox PDB), static: whether any of the
/// menus `0x3eb`, `0x3ea`, `0x40b`, `0x425` and `0x3ff` is visible
/// (`00702680(id, 0)`), tried in that order.
pub fn interface_manager_is_in_pipboy_menu(e: &mut Engine) -> bool {
    [0x3eb_i32, 0x3ea, 0x40b, 0x425, 0x3ff]
        .into_iter()
        .any(|id| e.call(IS_MENU_ID_VISIBLE, &args![id, 0u32]).bool())
}

// Typed from 00717920
/// `InterfaceManager::IsPipboyMenuTopmost` (Xbox PDB), static: false when
/// the object `0071b160(1)` has a positive byte at `+0x38`; otherwise
/// whether the top of the enter stack is one of `0x3eb`, `0x3ff`, `0x3ea`,
/// `0x40b`, `0x425` or `1`.
pub fn interface_manager_is_pipboy_menu_topmost(e: &mut Engine) -> bool {
    let state = typed_call!(
        crate::interface::FAMILY,
        0x0071_b160,
        crate::interface::menu_console::menu_console_instance(e, crate::word_as(1u32))
    )
    .addr();
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4020,
        crate::cell_refs::methods::get_offset(e, crate::word_as(state))
    )
    .into_ret()
    .bool()
    {
        return false;
    }
    let manager = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    )
    .into_ret()
    .u32();
    let top = typed_call!(
        crate::interface::FAMILY,
        0x0071_4f00,
        crate::interface::interface_manager::interface_manager_get_enter_stack_top(
            e,
            crate::word_as(manager)
        )
    )
    .into_ret()
    .i32();
    matches!(top, 0x3eb | 0x3ff | 0x3ea | 0x40b | 0x425 | 1)
}

// Typed from 00717a40
/// `InterfaceManager::CheckMenuButton` (Xbox PDB), static: the state of
/// gamepad button `button` (1..18) from the gamepad words at
/// `011d8a58`..`011d8a76`: 0 when it is down in both the old and new state,
/// 2 when only newly down, 1 when only released, `-1` when up in both.
/// With `analog` set, the stick directions of buttons 1 to 4 are first
/// tested against the dead zone `0x1ea9` (a direction pushed in only one of
/// the two sticks decides; buttons 13 and 14 read the trigger bytes).
/// Returns 1 when the manager is not ready or `bShowMouse` is set, and `-1`
/// when that happens at the second check.
pub fn interface_manager_check_menu_button(e: &mut Engine, button: i32, analog: u8) -> i32 {
    typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    if !typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
    .into_ret()
    .bool()
    {
        return 1;
    }
    let manager = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    )
    .into_ret()
    .u32();
    if e.mem.u8(manager + 0x7d) != 0 {
        return 1;
    }
    typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    if !typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
    .into_ret()
    .bool()
    {
        return -1;
    }
    let manager = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    )
    .into_ret()
    .u32();
    if e.mem.u8(manager + 0x7d) != 0 {
        return -1;
    }

    let mask: u32 = match button {
        1 => 0x1,
        2 => 0x2,
        3 => 0x8,
        4 => 0x4,
        5 => 0x10,
        6 => 0x20,
        9 => 0x1000,
        10 => 0x2000,
        11 => 0x4000,
        12 => 0x8000,
        15 => 0x100,
        16 => 0x200,
        17 => 0x40,
        18 => 0x80,
        _ => 0,
    };

    if button == 13 || button == 14 {
        let (new_trigger, old_trigger) = if button == 13 {
            (PAD_TRIGGER_NEW_LEFT, PAD_TRIGGER_OLD_LEFT)
        } else {
            (PAD_TRIGGER_NEW_RIGHT, PAD_TRIGGER_OLD_RIGHT)
        };
        return button_state(e.mem.u8(new_trigger) != 0, e.mem.u8(old_trigger) != 0);
    }

    // (the old stick, the new stick) pushed in the direction of the button.
    let mut old_pushed = false;
    let mut new_pushed = false;
    if analog != 0 {
        // The dead zone, the exe's `0x1ea9` in its eight immediates (`0x717B90` ... `0x717C2A`,
        // `-0x1ea9` at the four negative ones) unless JIP LN NVSE's `SetDeadZoneLS` rewrote them.
        let threshold = e.pad_dead_zone_left();
        let axis = |e: &Engine, address: u32| i32::from(e.mem.i16(address));
        match mask {
            1 => {
                old_pushed = axis(e, PAD_AXIS_OLD_Y) > threshold;
                new_pushed = axis(e, PAD_AXIS_NEW_Y) > threshold;
            }
            2 => {
                old_pushed = axis(e, PAD_AXIS_OLD_Y) < threshold.wrapping_neg();
                new_pushed = axis(e, PAD_AXIS_NEW_Y) < threshold.wrapping_neg();
            }
            4 => {
                old_pushed = axis(e, PAD_AXIS_OLD_X) < threshold.wrapping_neg();
                new_pushed = axis(e, PAD_AXIS_NEW_X) < threshold.wrapping_neg();
            }
            8 => {
                old_pushed = axis(e, PAD_AXIS_OLD_X) > threshold;
                new_pushed = axis(e, PAD_AXIS_NEW_X) > threshold;
            }
            _ => {}
        }
    }
    if old_pushed || new_pushed {
        // The code returns 0 for both, 2 for only the second, 1 for only the first.
        return button_state(new_pushed, old_pushed);
    }

    let down_now = u32::from(e.mem.u16(PAD_BUTTONS_NEW)) & mask != 0;
    let down_before = u32::from(e.mem.u16(PAD_BUTTONS_OLD)) & mask != 0;
    button_state(down_now, down_before)
}

// Typed from 00717e70
/// `InterfaceManager::DoEnter` (Xbox PDB): walks the global handler list
/// (head node `011d8b54`) and stops at the first handler whose virtual
/// function at `+0x00` accepts `arg_2`; then forwards to `target`'s virtual
/// function at `+0x10` with `arg_1` and `arg_2`, returning its result.
pub fn interface_manager_do_enter(
    e: &mut Engine,
    _this: Ptr,
    target: u32,
    arg_1: u32,
    arg_2: u32,
) -> u32 {
    let mut node = HANDLER_LIST;
    while node != 0 {
        let item_word = list_item_word(e, node);
        if e.mem.u32(item_word) == 0 {
            break;
        }
        let item_word = list_item_word(e, node);
        let handler = e.mem.u32(item_word);
        if e.vcall(handler, 0x00, &args![arg_2]).bool() {
            break;
        }
        node = list_next(e, node);
    }
    e.vcall(target, 0x10, &args![arg_1, arg_2]).u32()
}

// Typed from 00717ef0
/// `InterfaceManager::DoLeave` (Xbox PDB): walks the global handler list and
/// stops at the first handler whose virtual function at `+0x04` returns
/// `arg_2` and whose function at `+0x00` (called with 0) is true; then
/// forwards to `target`'s virtual function at `+0x14` with `arg_1` and
/// `arg_2`, returning its result.
pub fn interface_manager_do_leave(
    e: &mut Engine,
    _this: Ptr,
    target: u32,
    arg_1: u32,
    arg_2: u32,
) -> u32 {
    let mut node = HANDLER_LIST;
    while node != 0 {
        let item_word = list_item_word(e, node);
        if e.mem.u32(item_word) == 0 {
            break;
        }
        let item_word = list_item_word(e, node);
        let handler = e.mem.u32(item_word);
        if e.vcall(handler, 0x04, &args![]).u32() == arg_2 {
            let item_word = list_item_word(e, node);
            let handler = e.mem.u32(item_word);
            if e.vcall(handler, 0x00, &args![0u32]).bool() {
                break;
            }
        }
        node = list_next(e, node);
    }
    e.vcall(target, 0x14, &args![arg_1, arg_2]).u32()
}

// Typed from 00717f80
/// `InterfaceManager::DoGamepad` (Xbox PDB): offers the gamepad event
/// (`button`, `value`) to `target`'s virtual function at `+0x38`; when it
/// does not take it, looks through the global handler list for a handler
/// that accepts `target` (`+0x0c`), where `target`'s `+0x34` result is the
/// top menu id and the handler's `+0x04` is non-zero. That handler's `+0x08`
/// (with `button`) gives a tile; trait `0xfc3` of the tile is set to 1
/// through `00715860` and the handler's `+0x10` runs. Returns true when
/// either took the event.
///
/// The seam at that focus change (`0x718059`, JohnnyGuitar's `InputSwitchHook<0x718059>`,
/// which replaces the call): words the call's (the manager, the tile, `0xfc3`, 1); an answer means
/// it made the call itself. Asked only while JG's events are in.
pub fn interface_manager_do_gamepad(
    e: &mut Engine,
    this: Ptr,
    target: u32,
    button: u32,
    value: f32,
) -> bool {
    if e.vcall(target, 0x38, &args![button, value]).bool() {
        return true;
    }
    let mut node = HANDLER_LIST;
    while node != 0 {
        let item_word = list_item_word(e, node);
        let handler = e.mem.u32(item_word);
        if handler == 0 {
            break;
        }
        if e.vcall(handler, 0x0c, &args![target]).bool() {
            let top = e.vcall(target, 0x34, &args![]).u32();
            if e.call(IS_TOP_MENU_ID, &args![top]).bool()
                && e.vcall(handler, 0x04, &args![]).u32() != 0
            {
                let tile = e.vcall(handler, 0x08, &args![button]).u32();
                if tile != 0 {
                    let words = args![this, tile, 0xfc3u32, 1u32];
                    if !(e.jg_events() && e.site(0x0071_8059, &words).is_some()) {
                        engine_core::typed_call!(crate::interface::FAMILY, 0x0071_5860, crate::interface::interface_manager::interface_manager_set_current_focus_target(e, crate::word_as(words[0]), crate::word_as(words[1]), crate::word_as(words[2]), crate::word_as(words[3])));
                    }
                    e.vcall(handler, 0x10, &args![]);
                    return true;
                }
            }
        }
        node = list_next(e, node);
    }
    false
}

// Typed from 00718080
/// `InterfaceManager::DoWheelMove` (Xbox PDB): converts the wheel movement
/// (`fMouseWheel` divided by `0070ecb0()`; in a Pipboy menu also divided by
/// the menu height and reduced by the double at `0106f3a8`) to a position.
/// For every handler of the global list whose `+0x04` is non-zero it looks
/// through the children (`+0x14` with an index) for the first whose start
/// `p` (`00a01440`) and width (trait `0xfb0`) satisfy
/// `p <= position <= p + width`, and gives it (or none) to the handler's
/// `+0x00`. Finally forwards to `target`'s `+0x28` with `arg_1` and `arg_2`,
/// returning its result.
pub fn interface_manager_do_wheel_move(
    e: &mut Engine,
    this: Ptr<InterfaceManagerFields>,
    target: u32,
    arg_1: u32,
    arg_2: u32,
) -> u32 {
    let divisor = st0(typed_call!(
        crate::interface::FAMILY,
        0x0070_ecb0,
        crate::interface::unplaced_a_012::cursor_scale_ratio(e)
    )
    .into_ret());
    let mut position = (e.get(this, InterfaceManagerFields::fMouseWheel) as f64 / divisor) as f32;
    if typed_call!(
        crate::interface::FAMILY,
        0x0071_7920,
        crate::interface::interface_manager_p2::interface_manager_is_pipboy_menu_topmost(e)
    )
    .into_ret()
    .bool()
    {
        let height = typed_call!(
            crate::interface::FAMILY,
            0x0071_7860,
            crate::interface::interface_manager_p2::interface_manager_get_menu_height(e)
        )
        .into_ret()
        .f32() as f64;
        let offset: f64 = e.global(0x0106_f3a8);
        position = (x87_step(position as f64) / height - offset).single();
    }

    let mut node = HANDLER_LIST;
    while node != 0 {
        let item_word = list_item_word(e, node);
        let handler = e.mem.u32(item_word);
        if handler == 0 {
            break;
        }
        if e.vcall(handler, 0x04, &args![]).u32() != 0 {
            let mut index = 0u32;
            let child = loop {
                let item_word = list_item_word(e, node);
                let handler = e.mem.u32(item_word);
                let child = e.vcall(handler, 0x14, &args![index, 0u32]).u32();
                index += 1;
                if child == 0 {
                    break child;
                }
                let start = st0(typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1440,
                    crate::dispatch::tile::absolute_y(e, crate::word_as(child))
                )
                .into_ret());
                if (position as f64) < start {
                    continue;
                }
                let start = st0(typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1440,
                    crate::dispatch::tile::absolute_y(e, crate::word_as(child))
                )
                .into_ret());
                let width = st0(typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_11b0,
                    crate::dispatch::tile::get_float(
                        e,
                        crate::word_as(child),
                        crate::word_as(0xfb0u32)
                    )
                )
                .into_ret());
                if (position as f64) > width + start {
                    continue;
                }
                break child;
            };
            let item_word = list_item_word(e, node);
            let handler = e.mem.u32(item_word);
            e.vcall(handler, 0x00, &args![child]);
        }
        node = list_next(e, node);
    }
    e.vcall(target, 0x28, &args![arg_1, arg_2]).u32()
}

// Typed from 007182e0
/// `InterfaceManager::TutorialManager::Update` (Xbox PDB): shows the next
/// due tutorial message and picks the next one.
///
/// Does nothing while `004a4040` or `0070ec00` is true. Without
/// `cMenuMode == 2` it resets the display (`eDisplayID = 0x29`,
/// `uiNextDisplay = 0`). When a message is due (`uiNextDisplay` reached by
/// `00457fe0`) and its menu (if any) is the top menu and faded in, it casts
/// the form `0x168 + id` and shows it with `007e8890`, marking the message
/// with [`fn_007185e0`] (a failure is reported with `005b5e40`), then
/// resets the display. Otherwise it looks for another message with bit 0
/// set and bit 1 clear whose conditions hold, clears bit 0 of the current
/// one, makes the found one current and due `delay` after now; a message
/// with no delay repeats the whole update.
pub fn tutorial_manager_update(e: &mut Engine, this: Ptr<TutorialManager>) {
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4040,
        crate::cell_refs::operations::interface_manager_read_global(e)
    )
    .into_ret()
    .bool()
        || typed_call!(
            crate::interface::FAMILY,
            0x0070_ec00,
            crate::interface::unplaced_a_012::is_interface_state_nonzero(e)
        )
        .into_ret()
        .bool()
    {
        return;
    }
    let mut again = true;
    while again {
        again = false;
        let in_game_menu = typed_call!(
            crate::scripts::FAMILY,
            0x005d_4a40,
            crate::scripts::commands::fn_005d4a40(e)
        )
        .into_ret()
        .bool()
            && {
                let manager = e.global::<u32>(MANAGER_GLOBAL);
                e.mem.u32(manager + 0x0c) == 2
            };
        if !in_game_menu {
            e.set(this, TutorialManager::uiNextDisplay, 0);
            e.set(this, TutorialManager::eDisplayID, TUTORIAL_MESSAGE_COUNT);
            continue;
        }

        let next_display = e.get(this, TutorialManager::uiNextDisplay);
        let displayed = e.get(this, TutorialManager::eDisplayID);
        if next_display != 0
            && typed_call!(
                crate::game_update::FAMILY,
                0x0045_7fe0,
                crate::game_update::readers::ticks(e)
            )
            .into_ret()
            .u32()
                >= next_display
            && displayed < TUTORIAL_MESSAGE_COUNT
        {
            let field = message_menu_field(message_word(e, this, displayed));
            let menu_ok =
                field == 0 || e.call(IS_TOP_MENU_ID, &args![field + FIRST_MENU_ID]).bool();
            if menu_ok && e.call(IS_TOP_MENU_FADED_IN, &args![]).bool() {
                let form_id = (displayed as u32).wrapping_add(TUTORIAL_FIRST_FORM_ID);
                let form = typed_call!(
                    crate::forms::FAMILY,
                    0x0048_39c0,
                    crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
                )
                .into_ret()
                .u32();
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
                let shown = message != 0
                    && typed_call!(
                        crate::interface::FAMILY,
                        0x007e_8890,
                        crate::interface::tutorialmenu::tutorial_menu_create(
                            e,
                            crate::word_as(message),
                            crate::word_as(0u32)
                        )
                    )
                    .into_ret()
                    .bool()
                    && {
                        let current = e.get(this, TutorialManager::eDisplayID);
                        e.inline_helper()
                            .call(0x0071_85e0, &args![this, current])
                            .bool()
                    };
                if !shown {
                    e.call(0x005b_5e40, &args![0x0106_f3b0u32]);
                }
                e.set(this, TutorialManager::uiNextDisplay, 0);
                e.set(this, TutorialManager::eDisplayID, TUTORIAL_MESSAGE_COUNT);
                continue;
            }
        }

        for index in 0..TUTORIAL_MESSAGE_COUNT {
            let word = message_word(e, this, index);
            if word & 1 == 0 || word & 2 != 0 {
                continue;
            }
            if e.get(this, TutorialManager::eDisplayID) == index {
                continue;
            }
            // The code tests the current message's menu field, then the
            // candidate's menu.
            let current = e.get(this, TutorialManager::eDisplayID);
            if message_menu_field(message_word(e, this, current)) != 0 {
                let field = message_menu_field(message_word(e, this, index));
                if !e.call(IS_TOP_MENU_ID, &args![field + FIRST_MENU_ID]).bool() {
                    continue;
                }
            }
            if !e.call(IS_TOP_MENU_FADED_IN, &args![]).bool() {
                continue;
            }
            let current = e.get(this, TutorialManager::eDisplayID);
            if current < TUTORIAL_MESSAGE_COUNT {
                let current_word = message_word(e, this, current);
                let field = message_menu_field(current_word);
                if field == 0 || e.call(IS_TOP_MENU_ID, &args![field + FIRST_MENU_ID]).bool() {
                    set_message_word(e, this, current, current_word & !1);
                }
            }
            e.set(this, TutorialManager::eDisplayID, index);
            let delay = (message_word(e, this, index) >> 8) & 0x00ff_ffff;
            let now = typed_call!(
                crate::game_update::FAMILY,
                0x0045_7fe0,
                crate::game_update::readers::ticks(e)
            )
            .into_ret()
            .u32();
            e.set(
                this,
                TutorialManager::uiNextDisplay,
                now.wrapping_add(delay),
            );
            again = delay == 0;
        }
    }
}

// Typed from 007187a0
/// Packs bit 1 of every message word into the byte array `out`, eight
/// messages per byte (message `byte * 8 + bit` is bit `bit`), for as many
/// bytes as `00706810` says; a byte stops at message `0x29`.
pub fn fn_007187a0(e: &mut Engine, this: Ptr<TutorialManager>, out: u32) {
    let mut byte_index = 0u32;
    while byte_index < e.call(0x0070_6810, &args![this]).u32() {
        let mut packed = 0u8;
        for bit in 0..8u32 {
            let index = (bit + byte_index * 8) as i32;
            if index == TUTORIAL_MESSAGE_COUNT {
                break;
            }
            if e.inline_helper()
                .call(0x0071_8840, &args![this, index])
                .bool()
            {
                packed |= 1 << bit;
            }
        }
        e.mem.set_u8(out + byte_index, packed);
        byte_index += 1;
    }
}

// Typed from 00718890
/// The inverse of [`fn_007187a0`]: sets bit 1 of every message word from the
/// byte array `bytes`.
pub fn fn_00718890(e: &mut Engine, this: Ptr<TutorialManager>, bytes: u32) {
    let mut byte_index = 0u32;
    while byte_index < e.call(0x0070_6810, &args![this]).u32() {
        let packed = e.mem.u8(bytes + byte_index);
        for bit in 0..8u32 {
            let index = (bit + byte_index * 8) as i32;
            if index == TUTORIAL_MESSAGE_COUNT {
                break;
            }
            let set = u32::from(packed) & (1 << bit) != 0;
            let word = (message_word(e, this, index) & !2) | (u32::from(set) << 1);
            set_message_word(e, this, index, word);
        }
        byte_index += 1;
    }
}

// Typed from 007189c0
/// Maps gamepad button `button` (1..18) to the id `00a25560` takes, `-1`
/// for 7, 8 and anything out of range.
pub fn fn_007189c0(_e: &mut Engine, button: i32) -> i32 {
    match button {
        1 => 1,
        2 => 2,
        3 => 4,
        4 => 5,
        5 => 6,
        6 => 7,
        9 => 0xa,
        10 => 0xb,
        11 => 0xc,
        12 => 0xd,
        13 => 0x10,
        14 => 0x11,
        15 => 0xf,
        16 => 0xe,
        17 => 8,
        18 => 9,
        _ => -1,
    }
}
/// `Tile::TextToTrait` (Xbox PDB), `cdecl`: the trait id of a name.
const TEXT_TO_TRAIT: u32 = 0x00a0_1860;
/// `009ff8a0`, `cdecl`: text and an integer (the constructor passes the
/// color's id, the menu refresh a ready flag).
const SET_NAMED_VALUE: u32 = 0x009f_f8a0;
/// `005330e0`, `cdecl`: clamps the `float` at the address to `[min, max]`.
const CLAMP_FLOAT: u32 = 0x0053_30e0;
/// `Tile` value setter with a `float` (`00a012d0`): trait id, value, flag.
const TILE_SET_FLOAT: u32 = 0x00a0_12d0;
/// `Tile::SetNeedsUpdate` (Xbox PDB): update flags.
const TILE_SET_NEEDS_UPDATE: u32 = 0x00a0_74d0;
/// `00700300`: the name string of a tile (the word at `+0x20`).
const TILE_NAME: u32 = 0x0070_0300;
/// `00408b20`, `cdecl`: compares two strings, 0 when equal.
const COMPARE_STRINGS: u32 = 0x0040_8b20;
/// `Tile::GetMenu` (Xbox PDB): the menu a tile belongs to.
const TILE_GET_MENU: u32 = 0x00a0_3c90;
/// `007d6c30`: refreshes the start menu after the manager changed.
const REFRESH_START_MENU: u32 = 0x007d_6c30;
/// `004bd510`: rounds the first `float` up to a multiple of the second
/// (result in `ST0`).
const ROUND_UP_TO_MULTIPLE: u32 = 0x004b_d510;
/// The `float` multiplier `SystemColor::GetColor` scales each byte with
/// (`0102f0e4`) and the `double` `SystemColor::SetColor` scales each channel
/// with before rounding it up (`0101e568`, also used by the fade).
const COLOR_BYTE_SCALE: u32 = 0x0102_f0e4;
const COLOR_CHANNEL_SCALE: u32 = 0x0101_e568;
/// The strings the tile refresh compares tile names with and the names it
/// registers or looks up.
const TILE_NAME_FIRST: u32 = 0x0106_f47c;
const TILE_NAME_SECOND: u32 = 0x0106_f46c;
const READY_TRAIT_NAME: u32 = 0x0106_f45c;
const NAMED_VALUE_FIRST: u32 = 0x0106_f490;
const NAMED_VALUE_SECOND: u32 = 0x0106_f488;
const ROOT_TRAIT_NAME: u32 = 0x0106_efcc;
/// The fade state `00719790` keeps: the last time (`u32`), the level
/// (`float`) and the direction (`u8`).
const FADE_LAST_TIME: u32 = 0x011d_8a64;
const FADE_LEVEL: u32 = 0x011d_8a68;
const FADE_FALLING: u32 = 0x011d_8a50;
/// Its constants: the upper and lower bound of the level (`float`), the rate
/// per millisecond (`float`), the maximum (`float`), and the `double`
/// threshold (`0102e430`) above which the inverse level is shown.
const FADE_UPPER_BOUND: u32 = 0x0106_f49c;
const FADE_LOWER_BOUND: u32 = 0x0106_f498;
const FADE_RATE: u32 = 0x0101_622c;
const FLOAT_MAXIMUM: u32 = 0x0102_3cd8;
const INVERSE_THRESHOLD: u32 = 0x0102_e430;
/// Trait id `00719790` sets on the tiles.
const TRAIT_FADE: u32 = 0xfa9;
/// The clock object `00719790` reads the time from.
const CLOCK_OBJECT: u32 = 0x011f_6394;
/// `00401170`: the type byte at `+0x04` of an object; `0x28` is what
/// `00719790` requires of the object it reads a count from.
const GET_TYPE_BYTE: u32 = 0x0040_1170;
const EXPECTED_TYPE: u32 = 0x28;
/// `ActorValueOwner::GetClampedActorFloatValue` (Xbox PDB) on the owner at
/// `+0xA4` of the object at `011dea3c`.
const GET_CLAMPED_ACTOR_VALUE: u32 = 0x0066_ef50;
/// `BGSEntryPoint::HandleEntryPoint` (Xbox PDB), `cdecl`.
const HANDLE_ENTRY_POINT: u32 = 0x005e_58f0;
/// `00663b60` and `MiddleHighProcess::GetDesiredTarget` (`008d8160`): the
/// integer the fade compares its value with.
const GET_COUNT_FROM_TYPE: u32 = 0x0066_3b60;
const GET_DESIRED_TARGET: u32 = 0x008d_8160;
/// `MiddleHighProcess::GetLastBoundWeapon` (Xbox PDB).
const GET_LAST_BOUND_WEAPON: u32 = 0x008d_85e0;
/// `00825c00`: the current time (the word at `+0x14` of the object).
const GET_CLOCK_TIME: u32 = 0x0082_5c00;

/// Clamps `value` to `[min, max]` through `005330e0`, which works on a
/// `float` in memory.
fn clamp_float(e: &mut Engine, value: f32, min: f32, max: f32) -> f32 {
    e.with_stack(4, |e, slot| {
        e.mem.set_f32(slot.addr(), value);
        typed_call!(
            crate::game_update::FAMILY,
            0x0053_30e0,
            crate::game_update::image_space::clamp(
                e,
                crate::word_as(slot),
                crate::word_as(min),
                crate::word_as(max)
            )
        );
        e.mem.f32(slot.addr())
    })
}

/// `FISTP` with truncation to a 64-bit integer, the low word kept (a value
/// out of range or not a number gives `0x8000000000000000`).
fn truncate_low_word(value: f64) -> u32 {
    let limit = 9_223_372_036_854_775_808.0f64; // 2^63
    if value.is_nan() || !(-limit..limit).contains(&value) {
        0
    } else {
        value as i64 as u32
    }
}

// Typed from 007193b0
/// `SystemColor::GetColor` (Xbox PDB), the overload that fills a color:
/// takes the packed color from the virtual `GetColor` (slot 4), splits it
/// into bytes ([`fn_00719440`]) and writes the three highest as `float`s
/// (each times the scale at `0102f0e4`) into the three floats at `color`.
pub fn system_color_get_color(e: &mut Engine, this: Ptr<SystemColor>, color: Ptr) {
    let packed = e.vcall(this.addr(), 4, &args![]).u32();
    // The exe's frame (`SUB ESP,0x2c` under `EBP`): the bytes at `EBP-0xc`, `EBP-0x10`, `EBP-0x8`
    // and `EBP-0x4` (+0x20, +0x1c, +0x24, +0x28), the first three for red, green and blue.
    e.with_stack(0x2c, |e, frame| {
        let bytes = [0x20, 0x1c, 0x24, 0x28].map(|offset| frame.addr() + offset);
        typed_call!(
            crate::interface::FAMILY,
            0x0071_9440,
            crate::interface::methods::interfacemanager_initialize_shift(
                e,
                crate::word_as(packed),
                crate::word_as(Ptr::<()>::new(bytes[0])),
                crate::word_as(Ptr::<()>::new(bytes[1])),
                crate::word_as(Ptr::<()>::new(bytes[2])),
                crate::word_as(Ptr::<()>::new(bytes[3]))
            )
        );
        let scale: f32 = e.global(COLOR_BYTE_SCALE);
        for channel in 0..3u32 {
            let byte = e.mem.u32(bytes[channel as usize]);
            e.mem.set_f32(
                color.addr() + 4 * channel,
                (byte as f64 * scale as f64) as f32,
            );
        }
    });
}

// Typed from 00719490
/// `SystemColor::SetColor` (Xbox PDB), the overload that takes a color:
/// scales the three `float` channels at `color` by the `double` at
/// `0101e568`, rounds each up with `004bd510(value, 1.0)` and truncates it
/// to an integer (blue, green, then red), packs them with a low byte of
/// `0xff` ([`fn_00718e90`]) and stores the result through the virtual
/// `SetColor` (slot 8).
pub fn system_color_set_color(e: &mut Engine, this: Ptr<SystemColor>, color: Ptr) {
    let scale: f64 = e.global(COLOR_CHANNEL_SCALE);
    let mut channels = [0u32; 3];
    for channel in [2u32, 1, 0] {
        let value = e.mem.f32(color.addr() + 4 * channel);
        let scaled = (value as f64 * scale) as f32;
        let rounded = st0(typed_call!(
            crate::forms::FAMILY,
            0x004b_d510,
            crate::forms::inventory_stacks::round_to_multiple(
                e,
                crate::word_as(scaled),
                crate::word_as(1.0f32)
            )
        )
        .into_ret());
        channels[channel as usize] = truncate_low_word(rounded);
    }
    let packed = typed_call!(
        crate::interface::FAMILY,
        0x0071_8e90,
        crate::interface::methods::interfacemanager_get_shift(
            e,
            crate::word_as(channels[0]),
            crate::word_as(channels[1]),
            crate::word_as(channels[2]),
            crate::word_as(0xffu32)
        )
    )
    .into_ret()
    .u32();
    e.vcall(this.addr(), 8, &args![packed]);
}

// Typed from 00719580
/// Refreshes a tile and, first, all its children (the list at `+0x04`): a
/// tile whose name equals one of the two strings at `0106f47c` and
/// `0106f46c` gets the trait named by `0106f45c` set to whether the manager
/// is ready (`004b71d0`) and `Tile::SetNeedsUpdate(4)`.
pub fn fn_00719580(e: &mut Engine, tile: Ptr) {
    let children = tile.addr() + 4;
    let mut node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, children));
    // The exe's frame (`SUB ESP,0x8` under `EBP`): the iterator at `EBP-0x8` (+0).
    e.with_stack(0x8, |e, frame| {
        let slot = frame.addr();
        while node != 0 {
            e.mem.set_u32(slot, node);
            let item = typed_call!(
                crate::scene::FAMILY,
                0x0057_cbe0,
                crate::scene::frame::list_step(e, crate::word_as(children), crate::word_as(slot))
            )
            .into_ret()
            .u32();
            node = e.mem.u32(slot);
            let child = e.mem.u32(item);
            typed_call!(
                crate::interface::FAMILY,
                0x0071_9580,
                crate::interface::interface_manager_p2::fn_00719580(
                    e,
                    crate::word_as(Ptr::<()>::new(child))
                )
            );
        }
    });

    let name = typed_call!(
        crate::interface::FAMILY,
        0x0070_0300,
        crate::interface::interface_ranges::fn_00700300(e, crate::word_as(tile))
    )
    .into_ret()
    .u32();
    let mut matches = typed_call!(
        crate::dispatch::FAMILY,
        0x0040_8b20,
        crate::dispatch::forward::forward_strcmp(
            e,
            crate::word_as(name),
            crate::word_as(TILE_NAME_FIRST)
        )
    )
    .into_ret()
    .u32()
        == 0;
    if !matches {
        let name = typed_call!(
            crate::interface::FAMILY,
            0x0070_0300,
            crate::interface::interface_ranges::fn_00700300(e, crate::word_as(tile))
        )
        .into_ret()
        .u32();
        matches = typed_call!(
            crate::dispatch::FAMILY,
            0x0040_8b20,
            crate::dispatch::forward::forward_strcmp(
                e,
                crate::word_as(name),
                crate::word_as(TILE_NAME_SECOND)
            )
        )
        .into_ret()
        .u32()
            == 0;
    }
    if matches {
        typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::platform_swap_word(e)
        );
        let ready = typed_call!(
            crate::game_update::FAMILY,
            0x004b_71d0,
            crate::game_update::readers::platform_swap(e)
        )
        .into_ret()
        .u8() as u32;
        let trait_id = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(READY_TRAIT_NAME))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(trait_id),
                crate::word_as(ready)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_74d0,
            crate::dispatch::tile_graph::set_needs_update(
                e,
                crate::word_as(tile),
                crate::word_as(4u32)
            )
        );
    }
}

// Typed from 00719630
/// Applies the manager's ready state to the interface: registers it under
/// the two names at `0106f490` and `0106f488`, sets the trait named by
/// `0106efcc` on the string root tile (`+0xA0`), refreshes the menus root
/// tile (`+0x9C`) with [`fn_00719580`], then calls virtual slot `0x44` of the
/// menu of each of its children with the ready state, and finally runs
/// `007d6c30`. The word it is passed is not read.
pub fn fn_00719630(e: &mut Engine, this: Ptr<InterfaceManagerFields>, _unused_1: u32) {
    typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    let ready = typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
    .into_ret()
    .u8() as u32;
    typed_call!(
        crate::dispatch::FAMILY,
        0x009f_f8a0,
        crate::dispatch::tile_graph::register_name(
            e,
            crate::word_as(NAMED_VALUE_FIRST),
            crate::word_as(ready)
        )
    );
    typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    let ready = typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
    .into_ret()
    .u8() as u32;
    typed_call!(
        crate::dispatch::FAMILY,
        0x009f_f8a0,
        crate::dispatch::tile_graph::register_name(
            e,
            crate::word_as(NAMED_VALUE_SECOND),
            crate::word_as(ready)
        )
    );
    let ready = typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
    .into_ret()
    .u8() as u32;
    let trait_id = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1860,
        crate::dispatch::text_traits::lookup(e, crate::word_as(ROOT_TRAIT_NAME))
    )
    .into_ret()
    .u32();
    // InterfaceManager::pStringRoot (Xbox PDB) +0xA0
    let string_root = e.mem.u32(this.addr() + 0xA0);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(string_root),
            crate::word_as(trait_id),
            crate::word_as(ready)
        )
    );

    // InterfaceManager::pMenusRoot (Xbox PDB) +0x9C
    let menus_root = e.mem.u32(this.addr() + 0x9C);
    typed_call!(
        crate::interface::FAMILY,
        0x0071_9580,
        crate::interface::interface_manager_p2::fn_00719580(
            e,
            crate::word_as(Ptr::<()>::new(menus_root))
        )
    );
    let menus_root = e.mem.u32(this.addr() + 0x9C);
    let mut node = if menus_root != 0 {
        typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, menus_root + 4)
        )
    } else {
        0
    };
    // The exe's frame (`SUB ESP,0x14` under `EBP`): the iterator at `EBP-0x4` (+0x10).
    e.with_stack(0x14, |e, frame| {
        let slot = frame.addr() + 0x10;
        while node != 0 {
            e.mem.set_u32(slot, node);
            let menus_root = e.mem.u32(this.addr() + 0x9C);
            let item = typed_call!(
                crate::scene::FAMILY,
                0x0057_cbe0,
                crate::scene::frame::list_step(
                    e,
                    crate::word_as(menus_root + 4),
                    crate::word_as(slot)
                )
            )
            .into_ret()
            .u32();
            node = e.mem.u32(slot);
            let child = e.mem.u32(item);
            if child != 0
                && typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_3c90,
                    crate::dispatch::tile_graph::get_menu(e, crate::word_as(child))
                )
                .addr()
                    != 0
            {
                let menu = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_3c90,
                    crate::dispatch::tile_graph::get_menu(e, crate::word_as(child))
                )
                .addr();
                let ready = typed_call!(
                    crate::game_update::FAMILY,
                    0x004b_71d0,
                    crate::game_update::readers::platform_swap(e)
                )
                .into_ret()
                .u8() as u32;
                e.vcall(menu, 0x44, &args![ready]);
            }
        }
    });
    typed_call!(
        crate::interface::FAMILY,
        0x007d_6c30,
        crate::interface::components::startmenu_read_global_7(e)
    );
}

/// `005330e0` on the `float` at `address`.
fn clamp_float_at(e: &mut Engine, address: u32, min: f32, max: f32) {
    typed_call!(
        crate::game_update::FAMILY,
        0x0053_30e0,
        crate::game_update::image_space::clamp(
            e,
            crate::word_as(address),
            crate::word_as(min),
            crate::word_as(max)
        )
    );
}

// Typed from 00719790
/// Per-frame update of a fade level kept at `011d8a68` (0 to 255) that drives
/// the trait `0xfa9` of up to three tiles, `cdecl`.
///
/// `tile_a` and `tile_b` (when both exist) get the inverse of the level and
/// the level. `tile_c` (when it and `source` exist) gets 255, or the level
/// (the inverse when that is above 128) when a count read from `source`'s
/// object (type byte `0x28`) is above a limit: with `use_last_weapon` zero the
/// limit is the player's actor value 5 plus the entry point `0x35` result and
/// the count `00663b60`, otherwise it is the actor value of the last bound
/// weapon and the count is `MiddleHighProcess::GetDesiredTarget`. Last, the
/// level moves by the time since the last call times the rate (down while
/// `011d8a50` is set) and is clamped to the two bounds; reaching the upper one
/// sets the falling flag, reaching the lower one clears it.
pub fn fn_00719790(
    e: &mut Engine,
    tile_a: Ptr,
    tile_b: Ptr,
    tile_c: Ptr,
    source: Ptr,
    use_last_weapon: u8,
) {
    let upper: f32 = e.global(FADE_UPPER_BOUND);
    let lower: f32 = e.global(FADE_LOWER_BOUND);
    let rate: f32 = e.global(FADE_RATE);
    let maximum: f32 = e.global(FLOAT_MAXIMUM);
    let stored: f32 = e.global(FADE_LEVEL);
    let level = clamp_float(e, stored, 0.0, maximum);
    let inverse = (e.global::<f64>(COLOR_CHANNEL_SCALE) - level as f64) as f32;
    let inverse = clamp_float(e, inverse, 0.0, maximum);

    if !tile_a.is_null() && !tile_b.is_null() {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(tile_a),
                crate::word_as(TRAIT_FADE),
                crate::word_as(inverse),
                crate::word_as(1u32)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(tile_b),
                crate::word_as(TRAIT_FADE),
                crate::word_as(level),
                crate::word_as(1u32)
            )
        );
    }

    let player = e.global::<u32>(OBJECT_011DEA3C);
    if !tile_c.is_null() && !source.is_null() {
        let mut value = maximum;
        if use_last_weapon == 0 {
            let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, source));
            let bonus = e.with_stack(4, |e, slot| {
                e.mem.set_f32(slot.addr(), 0.0);
                let owner = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, source));
                e.call(HANDLE_ENTRY_POINT, &args![0x35u32, player, owner, slot]);
                e.mem.f32(slot.addr())
            });
            let actor_value = st0(typed_call!(
                crate::forms::FAMILY,
                0x0066_ef50,
                crate::forms::actorvalue::actor_value_owner_get_clamped_actor_float_value(
                    e,
                    crate::word_as(player + 0xA4),
                    crate::word_as(5u32)
                )
            )
            .into_ret());
            let limit = (actor_value + bonus as f64) as f32;
            if object != 0
                && typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_1170,
                    crate::dispatch::form_words::byte_at_4(e, crate::word_as(object))
                )
                .into_ret()
                .u32()
                    == EXPECTED_TYPE
            {
                let count = typed_call!(
                    crate::facegen::FAMILY,
                    0x0066_3b60,
                    crate::facegen::ninode::grouping(e, crate::word_as(object))
                )
                .into_ret()
                .i32();
                if (limit as f64) < count as f64 {
                    value = fade_shown_level(e, level, inverse);
                }
            }
        } else {
            let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, source));
            let weapon = typed_call!(
                crate::ai::FAMILY,
                0x008d_85e0,
                crate::ai::actor_steps::word_15c(e, crate::word_as(object))
            )
            .into_ret()
            .u32();
            let actor_value = st0(e.vcall(player + 0xA4, 0xC, &args![weapon])) as f32;
            if object != 0
                && typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_1170,
                    crate::dispatch::form_words::byte_at_4(e, crate::word_as(object))
                )
                .into_ret()
                .u32()
                    == EXPECTED_TYPE
            {
                let count = typed_call!(
                    crate::ai::FAMILY,
                    0x008d_8160,
                    crate::ai::records::middle_high_process_get_desired_target(
                        e,
                        crate::word_as(object)
                    )
                )
                .into_ret()
                .i32();
                if (actor_value as f64) < count as f64 {
                    value = fade_shown_level(e, level, inverse);
                }
            }
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(tile_c),
                crate::word_as(TRAIT_FADE),
                crate::word_as(value),
                crate::word_as(1u32)
            )
        );
    }

    let now = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(CLOCK_OBJECT))
    )
    .into_ret()
    .u32();
    let elapsed = now.wrapping_sub(e.global::<u32>(FADE_LAST_TIME));
    e.set_global(FADE_LAST_TIME, now);
    let current: f32 = e.global(FADE_LEVEL);
    let step = elapsed as f64 * rate as f64;
    let moved = if e.global::<u8>(FADE_FALLING) != 0 {
        current as f64 - step
    } else {
        step + current as f64
    };
    e.set_global(FADE_LEVEL, moved as f32);
    clamp_float_at(e, FADE_LEVEL, lower, upper);
    let current: f32 = e.global(FADE_LEVEL);
    if upper <= current {
        e.set_global(FADE_FALLING, 1u8);
    }
    if current <= lower {
        e.set_global(FADE_FALLING, 0u8);
    }
}

/// The level `00719790` shows on its third tile: the inverse when it is above
/// the `double` at `0102e430` (128), the level otherwise.
fn fade_shown_level(e: &Engine, level: f32, inverse: f32) -> f32 {
    if inverse as f64 > e.global::<f64>(INVERSE_THRESHOLD) {
        inverse
    } else {
        level
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0071_7280, interface_manager_play_menu_sound(i32)),
        entry!(
            0x0071_7660,
            interface_manager_pre_load_main_menus(Ptr<InterfaceManagerFields>)
        ),
        entry!(0x0071_77c0, fn_007177c0() -> f64),
        entry!(0x0071_7860, interface_manager_get_menu_height() -> f32),
        entry!(0x0071_78a0, interface_manager_is_in_pipboy_menu() -> bool),
        entry!(0x0071_7920, interface_manager_is_pipboy_menu_topmost() -> bool),
        entry!(0x0071_7a40, interface_manager_check_menu_button(i32, u8) -> i32),
        entry!(0x0071_7e70, interface_manager_do_enter(Ptr, u32, u32, u32) -> u32),
        entry!(0x0071_7ef0, interface_manager_do_leave(Ptr, u32, u32, u32) -> u32),
        entry!(0x0071_7f80, interface_manager_do_gamepad(Ptr, u32, u32, f32) -> bool),
        entry!(
            0x0071_8080,
            interface_manager_do_wheel_move(Ptr<InterfaceManagerFields>, u32, u32, u32) -> u32
        ),
        entry!(0x0071_82e0, tutorial_manager_update(Ptr<TutorialManager>)),
        entry!(0x0071_87a0, fn_007187a0(Ptr<TutorialManager>, u32)),
        entry!(0x0071_8890, fn_00718890(Ptr<TutorialManager>, u32)),
        entry!(0x0071_89c0, fn_007189c0(i32) -> i32),
        entry!(0x0071_93b0, system_color_get_color(Ptr<SystemColor>, Ptr)),
        entry!(0x0071_9490, system_color_set_color(Ptr<SystemColor>, Ptr)),
        entry!(0x0071_9580, fn_00719580(Ptr)),
        entry!(0x0071_9630, fn_00719630(Ptr<InterfaceManagerFields>, u32)),
        entry!(0x0071_9790, fn_00719790(Ptr, Ptr, Ptr, Ptr, u8)),
    ]
}
