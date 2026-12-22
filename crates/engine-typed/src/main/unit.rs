//! The `fallout_misc/main` unit, native: the game's `main` (`WinMain`), the message-box wrapper
//! and the warning menu callback around it, the renderer's callback arrays and off-screen frame
//! guards, the shader timer and shader set-up, the small global setters and getters, the
//! `Main` object's constructor with its task queues, the `TES` and scene graph start-up, and the
//! per-frame idle update with its rendering half.
//!
//! Each function keeps the translation's body; a call of a function of this family goes through
//! `typed_call!` (or `e.call` for an overridable one), the rest by address with `e.call`.
//!
//! **Threads and floats.** The unit runs on the main thread, and the message-box wrapper and the
//! shader timer may be reached from the game's other threads too: [`Threads::Both`]. The only
//! float maths (the shader timer's products and quotient) is done in `f64` and rounded once where
//! the exe stores a float ([`crate::native::to_float`]); every other float is moved.

use crate::draw_f::memory::{release_after_destruction, Storage};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_step;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

use super::FAMILY;

/// The low byte of a word (a `bool`, a `u8` argument or a byte setting the exe keeps as a word).
#[inline]
#[allow(clippy::cast_possible_truncation)]
fn low8(word: u32) -> u8 {
    word as u8
}

// ---------------------------------------------------------------------------------------------
// Callees and globals shared by the functions of this file.
// ---------------------------------------------------------------------------------------------

/// Frees a heap object (cdecl, one argument).
pub(crate) const FREE_OBJECT: u32 = 0x0040_1030;
/// Allocates a heap block (cdecl, size).
pub(crate) const ALLOCATE_OBJECT: u32 = 0x0040_1000;
/// Opens the warning menu: text, two zero words, the result callback, a word, the context, two
/// floats, three pooled button texts and a word (cdecl, 12 words). Non-zero when it was opened.
pub(crate) const SHOW_MESSAGE_MENU: u32 = 0x0070_3e80;

/// The timer object [`shader_timer`], `BSTimer::Disable` and `BSTimer::Enable` work on.
pub(crate) const TIMER: u32 = 0x011f_6394;
/// The global `Calendar` instance.
pub(crate) const CALENDAR: u32 = 0x011d_e7b8;
/// `1000.0` (`double`).
const MILLISECONDS_PER_SECOND: u32 = 0x0101_7b70;
/// `60.0` (`double`).
const SIXTY: u32 = 0x0101_2638;
/// Setting (byte): when set, [`fn_0086a580`] answers without showing a box.
const SETTING_NO_MESSAGE_BOXES: u32 = 0x011d_eb3c;
/// The `Main` object (0xA4 bytes, built by `Main::Main`, `0086c160`); its first byte is the
/// "background loading thread is suspended" flag. Null before `main` creates it.
pub(crate) const MAIN_OBJECT: u32 = 0x011d_ea0c;
/// Byte flag: the warning menu may be used for the next message box.
const WARNING_MENU_AVAILABLE: u32 = 0x011a_3015;
/// Global returned by `0086a820`: the context word handed to the warning menu.
const WARNING_MENU_CONTEXT: u32 = 0x011f_638c;
/// The pooled button texts of the warning menu.
const BUTTON_TEXT_THIRD: u32 = 0x011d_12b4;
const BUTTON_TEXT_SECOND: u32 = 0x011d_0cb4;
const BUTTON_TEXT_FIRST: u32 = 0x011d_06f4;

/// Imports, called by the address of their import slot.
pub(crate) const API_CREATE_MUTEX: u32 = 0x00fd_f0fc;
pub(crate) const API_GET_LAST_ERROR: u32 = 0x00fd_f094;
pub(crate) const API_MESSAGE_BOX: u32 = 0x00fd_f2f4;
pub(crate) const API_GET_SYSTEM_METRICS: u32 = 0x00fd_f2b0;
pub(crate) const API_GET_SYSTEM_INFO: u32 = 0x00fd_f0f8;
pub(crate) const API_FIND_WINDOW: u32 = 0x00fd_f304;
pub(crate) const API_SET_FOREGROUND_WINDOW: u32 = 0x00fd_f300;
pub(crate) const API_GET_COMMAND_LINE: u32 = 0x00fd_f0f4;
pub(crate) const API_COMMAND_LINE_TO_ARGV: u32 = 0x00fd_f270;
pub(crate) const API_LOCAL_FREE: u32 = 0x00fd_f08c;
pub(crate) const API_SHELL_EXECUTE: u32 = 0x00fd_f278;
pub(crate) const API_LOAD_ICON: u32 = 0x00fd_f280;
pub(crate) const API_GET_STOCK_OBJECT: u32 = 0x00fd_f03c;
pub(crate) const API_REGISTER_CLASS: u32 = 0x00fd_f2b4;
pub(crate) const API_ADJUST_WINDOW_RECT: u32 = 0x00fd_f310;
pub(crate) const API_CREATE_WINDOW: u32 = 0x00fd_f2b8;
pub(crate) const API_PEEK_MESSAGE: u32 = 0x00fd_f29c;
pub(crate) const API_TRANSLATE_MESSAGE: u32 = 0x00fd_f298;
pub(crate) const API_DISPATCH_MESSAGE: u32 = 0x00fd_f294;
pub(crate) const API_GET_ACTIVE_WINDOW: u32 = 0x00fd_f2fc;
pub(crate) const API_SLEEP: u32 = 0x00fd_f104;
pub(crate) const API_GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;
pub(crate) const API_GET_WINDOW_LONG: u32 = 0x00fd_f2e8;
pub(crate) const API_ADJUST_WINDOW_RECT_EX: u32 = 0x00fd_f2f8;
pub(crate) const API_SET_WINDOW_POS: u32 = 0x00fd_f2a4;
pub(crate) const API_IS_DEBUGGER_PRESENT: u32 = 0x00fd_f0f0;
pub(crate) const API_EXIT_PROCESS: u32 = 0x00fd_f0ec;

use crate::native::to_float;

// ---------------------------------------------------------------------------------------------
// The renderer's off-screen frame guards (`NiRenderer`).
// ---------------------------------------------------------------------------------------------

/// `NiRenderer::m_eFrameState` (Xbox PDB) at +0x200 of the renderer.
const RENDERER_FRAME_STATE: u32 = 0x200;
/// The renderer's two pairs of parallel `NiTArray`s at +0xAD4 / +0xAE4 and +0xAF4 / +0xB04:
/// the first of a pair holds keys (addresses of registered functions), the second their data.
const KEY_ARRAY_A: u32 = 0xad4;
const DATA_ARRAY_A: u32 = 0xae4;
const KEY_ARRAY_B: u32 = 0xaf4;
const DATA_ARRAY_B: u32 = 0xb04;
/// Array methods: add an element given by the address of its value, returning its index
/// (`00877a50`); address of the element at an index (`00877a30`); element count (`00658930`,
/// the 16 bits at +0x0A); `SetAtGrow(index, address of the value)` (`00470000`); remove the
/// element at an index (`009e98d0`).
const ARRAY_ADD: u32 = 0x0087_7a50;

// Typed from 0086a480
pub fn shader_timer(e: &mut Engine, mode: i32) -> f32 {
    match mode {
        3 => engine_core::abi::RetVal::into_ret(typed_call!(
            crate::scripts::FAMILY,
            0x0084_d030,
            crate::scripts::run::float_at_c(e, crate::word_as(TIMER))
        ))
        .f32(),
        2 => {
            if typed_call!(
                crate::interface::FAMILY,
                0x0070_2360,
                crate::interface::interface_cpp::interface_is_in_menu_mode(e)
            ) {
                return 0.0;
            }
            let milliseconds = typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(TIMER))
            );
            let per_second: f64 = e.global(MILLISECONDS_PER_SECOND);
            (x87_step(milliseconds as f64) / per_second).single()
        }
        1 => {
            if typed_call!(
                crate::interface::FAMILY,
                0x0070_2360,
                crate::interface::interface_cpp::interface_is_in_menu_mode(e)
            ) {
                return 0.0;
            }
            engine_core::abi::RetVal::into_ret(typed_call!(
                crate::scripts::FAMILY,
                0x0084_d030,
                crate::scripts::run::float_at_c(e, crate::word_as(TIMER))
            ))
            .f32()
        }
        0 => {
            let hour = typed_call!(
                crate::save::FAMILY,
                0x0086_7da0,
                crate::save::calendar::calendar_get_hour(e, crate::word_as(CALENDAR))
            );
            let sixty: f64 = e.global(SIXTY);
            (x87_step(hour as f64) * sixty * sixty).single()
        }
        _ => 0.0,
    }
}

// Typed from 0086a530
pub fn fn_0086a530(e: &mut Engine) {
    let result = typed_call!(
        crate::interface::FAMILY,
        0x0070_3fa0,
        crate::interface::interface_cpp::interface_get_message_menu_result(e)
    );
    match result {
        1 | 3 => {
            typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words 0x0108_28c0u32);
            // `IsDebuggerPresent`, then `INT3` when it is non-zero: no equivalent here.
            e.call(API_IS_DEBUGGER_PRESENT, &args![]);
            // `ExitProcess` does not return.
            e.call(API_EXIT_PROCESS, &args![0u32]);
        }
        2 => {
            typed_call!(
                crate::interface::FAMILY,
                0x0070_3fd0,
                crate::interface::interface_cpp::fn_00703fd0(e)
            );
        }
        _ => {}
    }
}

/// Shows a Windows message box. When the main object exists and the calling thread is not its
/// thread, the helper of the main object gets its flag set first (unless it has it).
fn show_windows_message_box(e: &mut Engine, text: u32, caption: u32, flags: u32) -> i32 {
    let main_object = e.global::<u32>(MAIN_OBJECT);
    if main_object != 0 {
        let thread = e.call(API_GET_CURRENT_THREAD_ID, &args![]).u32();
        let main_thread = typed_call!(
            crate::facegen::FAMILY,
            0x0044_edb0,
            crate::facegen::keyframe::word_at_10(e, crate::word_as(main_object))
        );
        if thread != main_thread
            && typed_call!(
                crate::game_update::FAMILY,
                0x0087_7720,
                crate::game_update::readers::controls(e, crate::word_as(main_object))
            ) != 0
        {
            let helper = typed_call!(
                crate::game_update::FAMILY,
                0x0087_7720,
                crate::game_update::readers::controls(e, crate::word_as(main_object))
            );
            if typed_call!(
                crate::interface::FAMILY,
                0x0071_1e00,
                crate::interface::unplaced_a_012::has_flag_bit3_at_4(e, Ptr::new(helper))
            ) == 0
            {
                let helper = typed_call!(
                    crate::game_update::FAMILY,
                    0x0087_7720,
                    crate::game_update::readers::controls(e, crate::word_as(main_object))
                );
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a2_3c00,
                    crate::dispatch::unplaced_b_g2::controls_recreate_mouse(
                        e,
                        crate::word_as(helper),
                        1u8
                    )
                );
            }
        }
    }
    e.call(API_MESSAGE_BOX, &args![0u32, text, caption, flags])
        .i32()
}

/// Whether the window setting is on and the window state global is non-zero: the cases in
/// which [`fn_0086a580`] does not show a Windows message box.
fn message_box_suppressed(e: &mut Engine) -> bool {
    (typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_6e10,
        crate::cell_refs::methods::modelloader_query_setting_value_pointer(e)
    ) != 0)
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c1e0,
            crate::cell_refs::fields::renderer_read_render_window(e)
        ) != 0
}

// Typed from 0086a580
pub fn fn_0086a580(e: &mut Engine, text: u32, caption: u32, flags: u32) -> i32 {
    let style = low8(flags & 0xf);
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(SETTING_NO_MESSAGE_BOXES))
    );
    if e.mem.u8(setting) != 0 {
        return if style == 2 { 5 } else { 6 };
    }
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_50a0,
        crate::bs_core::bstimer::bs_timer_disable(e, crate::word_as(TIMER))
    );
    let mut result: i32 = 6;

    let main_object = e.global::<u32>(MAIN_OBJECT);
    let use_menu = e.global::<u8>(WARNING_MENU_AVAILABLE) != 0
        && main_object != 0
        && typed_call!(
            crate::game_update::FAMILY,
            0x0087_7720,
            crate::game_update::readers::controls(e, crate::word_as(main_object))
        ) != 0;

    if !use_menu {
        if !message_box_suppressed(e) {
            result = show_windows_message_box(e, text, caption, flags);
        }
        engine_core::typed_call!(
            crate::bs_core::FAMILY,
            0x00aa_5040,
            crate::bs_core::bstimer::bs_timer_enable(e, crate::word_as(TIMER))
        );
        return result;
    }

    e.set_global(WARNING_MENU_AVAILABLE, 0u8);
    let mut first_text = 0u32;
    let mut second_text = 0u32;
    let mut third_text = 0u32;
    if style == 3 {
        third_text = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(BUTTON_TEXT_THIRD))
        );
    }
    if style == 3 || style == 4 {
        second_text = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(BUTTON_TEXT_SECOND))
        );
        first_text = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(BUTTON_TEXT_FIRST))
        );
    }
    let opened = if style != 2 && style != 0 {
        let context = typed_call!(FAMILY, 0x0086_a820, fn_0086a820(e));
        e.call(
            SHOW_MESSAGE_MENU,
            &args![
                text,
                0u32,
                0u32,
                0x0086_a530u32,
                0u32,
                context,
                0.0f32,
                0.0f32,
                second_text,
                first_text,
                third_text,
                0u32
            ],
        )
        .bool()
    } else {
        false
    };
    if !opened {
        if !message_box_suppressed(e) {
            result = show_windows_message_box(e, text, caption, flags);
        } else if style == 2 {
            result = 5;
        } else if style > 2 && style <= 4 {
            result = 6;
        }
    }
    e.set_global(WARNING_MENU_AVAILABLE, 1u8);
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_5040,
        crate::bs_core::bstimer::bs_timer_enable(e, crate::word_as(TIMER))
    );
    result
}

// Typed from 0086a820
pub fn fn_0086a820(e: &mut Engine) -> u32 {
    e.global(WARNING_MENU_CONTEXT)
}

// Typed from 0086a830
/// A member method with one stack argument that ignores both and returns 0.
pub fn fn_0086a830(_e: &mut Engine, _unused_0: u32, _unused_1: u32) -> u8 {
    0
}

// ---------------------------------------------------------------------------------------------
// `main`.
// ---------------------------------------------------------------------------------------------

/// Size of `main`'s stack frame.
const MAIN_FRAME_SIZE: u32 = 0x378;

// `main`'s locals, as offsets from its frame pointer.
const LOCAL_MUTEX: i32 = -0x20;
const LOCAL_WINDOW: i32 = -0x24;
const LOCAL_FOUND_WINDOW: i32 = -0x4;
/// Passed by address to `Main_InitStartCell`, then its three words are passed by value to
/// `00877260`.
const LOCAL_START_POSITION: i32 = -0x1c8;
const LOCAL_START_CELL: i32 = -0x8;
const LOCAL_SYSTEM_INFO: i32 = -0x1bc;
const LOCAL_PROCESSOR_COUNT: i32 = -0x1a8;
const LOCAL_PATH_BUFFER: i32 = -0x130;
const LOCAL_LAUNCHER_PATH: i32 = -0x2e8;
const LOCAL_ARG_COUNT: i32 = -0x1d4;
const LOCAL_ARGS: i32 = -0x1d0;
const LOCAL_WINDOW_CLASS: i32 = -0x194;
const LOCAL_WINDOW_RECT: i32 = -0x1c;
const LOCAL_MESSAGE: i32 = -0x16c;
const LOCAL_SCOPE: i32 = -0x150;
const LOCAL_EXIT_DATA: i32 = -0x14c;
const LOCAL_ACTIVE_WINDOW: i32 = -0x134;
const LOCAL_RESIZE_RECT_ACTIVE: i32 = -0x300;
const LOCAL_RESIZE_RECT_IDLE: i32 = -0x314;

/// Argument of `GetSystemMetrics` for "is this a remote session".
const SM_REMOTESESSION: u32 = 0x1000;
const ERROR_ALREADY_EXISTS: u32 = 0xb7;
/// `GWL_STYLE`.
const GWL_STYLE: u32 = (-0x10i32) as u32;

/// The value of a setting object that holds a byte (through [`SETTING_BYTE_PTR`]).
fn setting_byte(e: &mut Engine, setting: u32) -> u32 {
    let address = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(setting))
    );
    e.mem.u8(address) as u32
}

/// Starts the log files (`c3bd30` with three settings, the error-handler address and `flag`,
/// then the names of the four text logs).
fn open_log_files(e: &mut Engine, flag: u32) {
    let first = setting_byte(e, 0x011d_ed74);
    let second = setting_byte(e, 0x011d_ee20);
    let third = setting_byte(e, 0x011d_ec88);
    typed_call!(FAMILY,0x00c3_bd30,super::messages::start_logging(e,crate::word_as(flag),crate::word_as(third),crate::word_as(second),crate::word_as(first),0x0086_a580u32); words flag,third,second,first,0x0086_a580u32);
    typed_call!(
        FAMILY,
        0x00c3_bb90,
        super::messages::set_log_2c50(e, Ptr::new(0x0108_2a38))
    );
    typed_call!(
        FAMILY,
        0x00c3_bbe0,
        super::messages::set_log_2b48(e, Ptr::new(0x0108_2a28))
    );
    typed_call!(
        FAMILY,
        0x00c3_bc30,
        super::messages::set_log_2a40(e, Ptr::new(0x0108_2a10))
    );
    typed_call!(
        FAMILY,
        0x00c3_bc80,
        super::messages::set_log_2938(e, Ptr::new(0x0108_2a00))
    );
}

/// When the processor-count setting (`011c3ea4`) is 1, makes it 2.
fn raise_single_processor_count(e: &mut Engine) {
    let count = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, engine_core::Ptr::new(0x011c_3ea4))
    );
    if e.mem.u32(count) == 1 {
        let count = typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, engine_core::Ptr::new(0x011c_3ea4))
        );
        e.mem.set_u32(count, 2);
    }
}

/// Before the launcher test (`0x86AC60`, the call of `004da570`). JIP LN NVSE's G115 (a fix, the
/// row `NV_JIP_GAME_PATCHES`; `WriteRelCall(0x86AC60, ProcessCustomINI)`) applies
/// `FalloutCustom.ini` to the INI settings there, then makes the same call: the seam is asked with
/// no words (the answer is not read) and the exe's call follows. With the word's `FIXES` bit
/// clear: one load, nothing else.
#[inline]
fn jip_custom_ini(e: &mut Engine) {
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        e.site(0x0086_ac60, &[]);
    }
}

/// The C runtime's call of `main` (`0x00ECC46B`, `CALL 0x0086A850` in `__tmainCRTStartup`, after
/// the static initializers), where xNVSE's loader loads xNVSE and its plugins before `main` runs:
/// JIP LN NVSE's `InitGamePatches` sets `fRepairSkillMax` there (G112, a fix, the row
/// `NV_JIP_GAME_PATCHES`), so the value comes after the exe's static initializer and before
/// `Main::InitTES` loads the data files (a plugin's `GMST` still sets it). The port's CRT start-up
/// calls `main` directly, so `main` asks the seam first thing, with no words (the answer is not
/// read). With the word's `FIXES` bit clear: one load, nothing else.
#[inline]
fn jip_before_main(e: &mut Engine) {
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        e.site(0x00ec_c46b, &[]);
    }
}

/// The process lists' time refresh at start-up (`0x86B1EE`, `CALL 0x00970D50` on the process
/// lists `0x011E0E80`). JIP LN NVSE's D02 (its `PostLoad`: `SAFE_WRITE_BUF(0x86B1EE, 5-byte NOP)`)
/// removes this call and makes it at its deferred start instead (`DeferredInit`'s
/// `ThisCall(0x970D50, ProcessManager::Get())`, the `jip` crate's `cosave::refresh_process_time`).
/// JIP does both whenever it is loaded, so the seam is asked while JIP answers "installed" (the
/// same condition as the deferred call), with no words; true when JIP's handler takes the call
/// away. Without JIP: one load, the exe's call.
#[inline]
fn jip_moves_process_refresh(e: &mut Engine) -> bool {
    e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0
        && e.site(0x0086_b1ee, &[]).is_some()
}

/// Resizes the game window to the renderer's screen size: the client rectangle
/// (`0, 0, 004dc1f0(), 004dc200()`) grown by the window's style, then `SetWindowPos` with the
/// rectangle's left and bottom as the position and (right - left, top - bottom) as the size,
/// exactly as the game passes them. `rect` is a 20-byte local (the rectangle and the style).
fn resize_window_to_screen(e: &mut Engine, window: u32, rect: u32) {
    e.mem.set_u32(rect, 0);
    e.mem.set_u32(rect + 4, 0);
    let width = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c1f0,
        crate::cell_refs::fields::renderer_read_render_width(e)
    ))
    .u32();
    e.mem.set_u32(rect + 8, width);
    let height = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c200,
        crate::cell_refs::fields::renderer_read_render_height(e)
    ))
    .u32();
    e.mem.set_u32(rect + 12, height);
    e.mem.set_u32(rect + 16, 0);
    let style = e.call(API_GET_WINDOW_LONG, &args![window, GWL_STYLE]).u32();
    e.mem.set_u32(rect + 16, style);
    e.call(API_ADJUST_WINDOW_RECT_EX, &args![rect, style, 0u32, 0u32]);
    let left = e.mem.u32(rect);
    let top = e.mem.u32(rect + 4);
    let right = e.mem.u32(rect + 8);
    let bottom = e.mem.u32(rect + 12);
    e.call(
        API_SET_WINDOW_POS,
        &args![
            window,
            0u32,
            left,
            bottom,
            right.wrapping_sub(left),
            top.wrapping_sub(bottom),
            0u32
        ],
    );
}

/// Returns a rendered texture held in the object at `holder` (`00559450` reads it) to the
/// texture manager and clears the holder.
fn release_held_texture(e: &mut Engine, holder: u32) {
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder)) != 0 {
        let texture = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        let manager = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0ea0,
            crate::cell_refs::fields::bgsdecalmanager_read_texture_manager(e)
        );
        // BSTextureManager::ReturnRenderedTexture (Xbox PDB)
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_da10,
            crate::shader::texture_pool::give_back(
                e,
                crate::word_as(manager),
                crate::word_as(texture)
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(holder),
                engine_core::Ptr::new(0)
            )
        );
    }
}

/// Starts or restarts one of the profiling-style scope objects `main` keeps at
/// [`LOCAL_SCOPE`]: `00404f00(category, 1, source file, line)`.
fn scope_begin(e: &mut Engine, scope: u32, category: u32, line: u32) {
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4f00,
        crate::scene::helpers::scope_start(
            e,
            crate::word_as(scope),
            crate::word_as(category),
            1u8,
            0x0108_29c4u32,
            crate::word_as(line)
        )
    );
}

// Typed from 0086a850
pub fn main(e: &mut Engine, instance: u32, _unused_1: u32, _unused_2: u32, _unused_3: u32) -> u32 {
    jip_before_main(e);
    e.with_stack(MAIN_FRAME_SIZE, |e, frame| {
        let ebp = frame.addr() + MAIN_FRAME_SIZE;
        run_main(e, ebp, instance)
    })
}

/// `main`'s body on its frame, whose frame pointer is `ebp` (locals at negative offsets).
fn run_main(e: &mut Engine, ebp: u32, instance: u32) -> u32 {
    let at = |offset: i32| ebp.wrapping_add(offset as u32);

    let mutex = e
        .call(API_CREATE_MUTEX, &args![0u32, 0u32, 0x0108_2ab8u32])
        .u32();
    e.mem.set_u32(at(LOCAL_MUTEX), mutex);
    if e.call(API_GET_LAST_ERROR, &args![]).u32() == ERROR_ALREADY_EXISTS {
        e.call(
            API_MESSAGE_BOX,
            &args![0u32, 0x0108_2a7cu32, 0x0104_df38u32, 0u32],
        );
        return 0;
    }
    if e.call(API_GET_SYSTEM_METRICS, &args![SM_REMOTESESSION])
        .u32()
        != 0
    {
        e.call(
            API_MESSAGE_BOX,
            &args![0u32, 0x0108_2a48u32, 0x0104_df38u32, 0u32],
        );
        return 0;
    }

    open_log_files(e, 1);
    e.call(API_GET_SYSTEM_INFO, &args![at(LOCAL_SYSTEM_INFO)]);
    let processors = e.mem.u32(at(LOCAL_PROCESSOR_COUNT));
    let setting = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, engine_core::Ptr::new(0x011c_3ea4))
    );
    e.mem.set_u32(setting, processors);
    typed_call!(
        crate::main_unit::FAMILY,
        0x0087_6ad0,
        crate::main_unit::main_p2::fn_00876ad0(e, crate::word_as(at(LOCAL_PATH_BUFFER)))
    );
    raise_single_processor_count(e);

    let window_class_name = e.global::<u32>(0x011a_2fe8);
    let running = e
        .call(API_FIND_WINDOW, &args![window_class_name, 0u32])
        .u32();
    e.mem.set_u32(at(LOCAL_FOUND_WINDOW), running);
    if running != 0 {
        e.call(API_SET_FOREGROUND_WINDOW, &args![running]);
        return 0;
    }

    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_4a30,
        crate::scene::unplaced_a_004::report_user_computer_name(
            e,
            crate::word_as(window_class_name)
        )
    );
    // `PUSH x; CALL 00af2640; MOV ECX,EAX; CALL method(x)`: 00af2640 takes no argument.
    let system_utility = typed_call!(
        crate::crt::FAMILY,
        0x00af_2640,
        crate::crt::platform::system_utility(e)
    )
    .addr();
    typed_call!(
        crate::forms::FAMILY,
        0x004f_b090,
        crate::forms::bgs_explosion::set_word_84(e, crate::word_as(system_utility), 0x0086_9f30u32)
    );
    let system_utility = typed_call!(
        crate::crt::FAMILY,
        0x00af_2640,
        crate::crt::platform::system_utility(e)
    )
    .addr();
    let dialog_utility = typed_call!(
        crate::crt::FAMILY,
        0x0085_26c0,
        crate::crt::platform::msg_dialog_utility_q_instance(e, crate::word_as(system_utility))
    )
    .addr();
    typed_call!(
        crate::ai::FAMILY,
        0x006e_cd40,
        crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
            e,
            crate::word_as(dialog_utility),
            0x0086_a020u32
        )
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_20b0,
        crate::crt::ni_system::startup(e, 0u32)
    );
    engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00c5_d4e0,
        crate::geometry::noise::startup(e)
    );
    {
        engine_core::typed_call!(crate::forms::FAMILY, 0x004b_7920, crate::forms::impact_records::fixed_strings_init_sdm(e); registers )
    };
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c6f0,
        crate::dispatch::menu_archive::init_tile_name(e)
    );
    typed_call!(
        crate::shader::FAMILY,
        0x00bc_2940,
        crate::shader::initialize(e)
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_b020,
        crate::cell_refs::tes_p2::fn_0045b020(e)
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4f30,
        crate::scene::helpers::set_heap_context(e, 0x3bu32)
    );
    typed_call!(FAMILY, 0x0086_bde0, fn_0086bde0(e, 0x0086_a050));
    typed_call!(FAMILY, 0x0086_bcd0, fn_0086bcd0(e, 0x00b4_dfb0));
    typed_call!(FAMILY, 0x0086_bcc0, fn_0086bcc0(e, 1));
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00c3_a6d0,
        crate::nimain::bs_stream::init_loaders(e)
    );
    typed_call!(FAMILY, 0x0086_bd70, fn_0086bd70(e));

    let scope = at(LOCAL_SCOPE);
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4eb0,
        crate::scene::helpers::scope_enter(
            e,
            crate::word_as(scope),
            0x10u32,
            1u8,
            0x0108_29c4u32,
            0x8e0u32
        )
    );
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_3720,
        crate::game_update::tes_cells::collision_listener(e)
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4f70,
        crate::scene::helpers::scope_restore(e, crate::word_as(scope))
    );
    scope_begin(e, scope, 0xf, 0x8e6);
    typed_call!(
        crate::render::FAMILY,
        0x00a6_1ad0,
        crate::render::texture_palette::create(e)
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4f70,
        crate::scene::helpers::scope_restore(e, crate::word_as(scope))
    );
    typed_call!(
        crate::main_unit::FAMILY,
        0x006f_f610,
        super::unplaced_a_012::steam_is_initialized(e)
    );

    // The command line: `-nocloud` switches two settings off.
    e.mem.set_u32(at(LOCAL_ARG_COUNT), 0);
    let command_line = e.call(API_GET_COMMAND_LINE, &args![]).u32();
    let arguments = e
        .call(
            API_COMMAND_LINE_TO_ARGV,
            &args![command_line, at(LOCAL_ARG_COUNT)],
        )
        .u32();
    e.mem.set_u32(at(LOCAL_ARGS), arguments);
    if arguments != 0 {
        let count = e.mem.i32(at(LOCAL_ARG_COUNT));
        let mut index = 0i32;
        while index < count {
            let argument = e.mem.u32(arguments + 4 * index as u32);
            // A wide string starting with '-'.
            if argument != 0 && e.mem.u16(argument) == 0x2d {
                // `__wcsicmp(argument + 1 character, L"nocloud")`
                let matched = typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_c071,
                    crate::crt::unplaced_b_g5::wcsicmp(
                        e,
                        Ptr::new(argument + 2),
                        Ptr::new(0x0108_29b4)
                    )
                );
                if matched == 0 {
                    // `PUSH 0; CALL 006ff580; MOV ECX,EAX; CALL 006ff880`
                    let object = typed_call!(
                        crate::main_unit::FAMILY,
                        0x006f_f580,
                        super::unplaced_a_012::steam_get_singleton(e)
                    );
                    typed_call!(
                        crate::main_unit::FAMILY,
                        0x006f_f880,
                        super::unplaced_a_012::steam_set_flag_3e(e, object, 0u8);
                        words object, 0u32
                    );
                }
            }
            index += 1;
        }
        e.call(API_LOCAL_FREE, &args![arguments]);
    }

    // The registry key and the INI file paths.
    let path = at(LOCAL_PATH_BUFFER);
    let key_owner = typed_call!(
        crate::main_unit::FAMILY,
        0x0087_7950,
        crate::main_unit::main_p2::fn_00877950(e)
    );
    typed_call!(
        crate::scripts::FAMILY,
        0x005e_0200,
        crate::scripts::command_queries::guarded_step(e, crate::word_as(key_owner), 0x0108_2990)
    );
    let object = typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_f560,
        crate::cell_refs::operations::modelloader_read_global_5(e)
    )
    .addr();
    typed_call!(
        crate::scripts::FAMILY,
        0x005e_0200,
        crate::scripts::command_queries::guarded_step(e, crate::word_as(object), path)
    );
    let source = typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c110,
        crate::cell_refs::fields::renderer_return_constant_1(e)
    );
    typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(path),
            0x104u32,
            crate::word_as(source)
        )
    );
    let ini_name = e.global::<u32>(0x011a_2ff0);
    typed_call!(
        crate::crt::FAMILY,
        0x0040_6d50,
        crate::crt::game_wrappers::strcat_s(
            e,
            crate::word_as(path),
            0x104u32,
            crate::word_as(ini_name)
        )
    );
    let object = typed_call!(
        crate::forms::FAMILY,
        0x004d_e490,
        crate::forms::operations::ini_pref_setting_collection_read_global(e)
    )
    .addr();
    typed_call!(
        crate::scripts::FAMILY,
        0x005e_0200,
        crate::scripts::command_queries::guarded_step(e, crate::word_as(object), path)
    );
    let source = typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c110,
        crate::cell_refs::fields::renderer_return_constant_1(e)
    );
    typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(path),
            0x104u32,
            crate::word_as(source)
        )
    );
    let prefs_name = e.global::<u32>(0x011a_2ff8);
    typed_call!(
        crate::crt::FAMILY,
        0x0040_6d50,
        crate::crt::game_wrappers::strcat_s(
            e,
            crate::word_as(path),
            0x104u32,
            crate::word_as(prefs_name)
        )
    );
    let object = typed_call!(
        crate::game_update::FAMILY,
        0x0045_d180,
        crate::game_update::tes_settings::renderer_collection(e)
    )
    .addr();
    typed_call!(
        crate::scripts::FAMILY,
        0x005e_0200,
        crate::scripts::command_queries::guarded_step(e, crate::word_as(object), path)
    );
    let object = typed_call!(
        crate::forms::FAMILY,
        0x004d_e490,
        crate::forms::operations::ini_pref_setting_collection_read_global(e)
    )
    .addr();
    typed_call!(
        crate::scripts::FAMILY,
        0x005e_0200,
        crate::scripts::command_queries::guarded_step(e, crate::word_as(object), path)
    );
    raise_single_processor_count(e);

    jip_custom_ini(e);
    // Hand over to the launcher when the launcher is wanted and starts.
    if e.call(0x004d_a570, &args![]).bool() {
        typed_call!(crate::cell_refs::FAMILY, 0x004d_a4d0, crate::cell_refs::methods::renderer_kill(e, 1u8); words 1u32);
        let tasklet_manager = typed_call!(
            crate::archives::FAMILY,
            0x00b0_0a00,
            crate::archives::tasklets::q_instance(e)
        );
        e.vcall(tasklet_manager, 8, &args![]);
        let launcher = at(LOCAL_LAUNCHER_PATH);
        typed_call!(
            crate::main_unit::FAMILY,
            0x0087_6a70,
            crate::main_unit::main_p2::fn_00876a70(e, crate::word_as(launcher), 0x104u32)
        );
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(
                e,
                crate::word_as(launcher),
                0x104u32,
                engine_core::Ptr::new(0x0108_2978)
            )
        );
        let started = e
            .call(
                API_SHELL_EXECUTE,
                &args![0u32, 0u32, launcher, 0u32, 0u32, 1u32],
            )
            .u32();
        if started != 0 {
            typed_call!(
                crate::scene::FAMILY,
                0x0040_4ee0,
                crate::scene::helpers::scope_leave(e, crate::word_as(scope))
            );
            return 0;
        }
    }

    let text = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, 0x011d_ed2cu32)
    );
    let other_text = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, 0x011d_ee78u32)
    );
    let system = typed_call!(
        crate::archives::FAMILY,
        0x00af_f100,
        crate::archives::search_paths::file_cache_singleton(e)
    );
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00b0_12f0,
        crate::archives::file_cache::set_paths(
            e,
            crate::word_as(system),
            crate::word_as(other_text),
            crate::word_as(text)
        )
    );
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x10u32)
    )
    .addr();
    if block != 0 {
        let setting = typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, engine_core::Ptr::new(0x011d_ee6c))
        );
        let setting_value = e.mem.u32(setting);
        let pooled = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, 0x011d_ece4u32)
        );
        typed_call!(
            crate::archives::FAMILY,
            0x00af_dc60,
            crate::archives::search_paths::search_list_construct(
                e,
                crate::word_as(block),
                crate::word_as(pooled),
                crate::word_as(setting_value),
                0u8
            )
        );
    }
    typed_call!(FAMILY, 0x0086_bce0, fn_0086bce0(e, 0x0105_bb14));
    open_log_files(e, 1);

    scope_begin(e, scope, 0x18, 0x992);
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e));
    let system = typed_call!(
        crate::archives::FAMILY,
        0x00af_f100,
        crate::archives::search_paths::file_cache_singleton(e)
    );
    typed_call!(FAMILY, 0x0086_bda0, fn_0086bda0(e, Ptr::new(system)));
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4f70,
        crate::scene::helpers::scope_restore(e, crate::word_as(scope))
    );
    scope_begin(e, scope, 0x13, 0x99c);
    typed_call!(
        crate::main_unit::FAMILY,
        0x0087_6d20,
        crate::main_unit::main_p2::main_init_archive(e)
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4f70,
        crate::scene::helpers::scope_restore(e, crate::word_as(scope))
    );

    // The window class and the window.
    let class = at(LOCAL_WINDOW_CLASS);
    let icon = e.call(API_LOAD_ICON, &args![instance, 0x65u32]).u32();
    let background = e.call(API_GET_STOCK_OBJECT, &args![4u32]).u32();
    e.mem.set_u32(class, 3); // style
    e.mem.set_u32(class + 4, 0x0086_a0a0); // window procedure
    e.mem.set_u32(class + 8, 0); // extra class bytes
    e.mem.set_u32(class + 12, 0); // extra window bytes
    e.mem.set_u32(class + 16, instance);
    e.mem.set_u32(class + 20, icon);
    e.mem.set_u32(class + 24, 0); // cursor
    e.mem.set_u32(class + 28, background);
    e.mem.set_u32(class + 32, 0); // menu name
    e.mem.set_u32(class + 36, window_class_name);
    e.call(API_REGISTER_CLASS, &args![class]);
    let rect = at(LOCAL_WINDOW_RECT);
    e.mem.set_u32(rect, 0);
    e.mem.set_u32(rect + 4, 0);
    e.mem.set_u32(rect + 8, 0x140);
    e.mem.set_u32(rect + 12, 0xf0);
    e.call(API_ADJUST_WINDOW_RECT, &args![rect, 0x1000_0000u32, 0u32]);
    let width = e.mem.u32(rect + 8).wrapping_sub(e.mem.u32(rect));
    let height = e.mem.u32(rect + 12).wrapping_sub(e.mem.u32(rect + 4));
    let window = e
        .call(
            API_CREATE_WINDOW,
            &args![
                0u32,
                window_class_name,
                window_class_name,
                0x1000_0000u32,
                0u32,
                0u32,
                width,
                height,
                0u32,
                0u32,
                instance,
                0u32
            ],
        )
        .u32();
    e.mem.set_u32(at(LOCAL_WINDOW), window);

    // `Main` (0xA4 bytes).
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0xa4u32)
    )
    .addr();
    let main_object = if block != 0 {
        typed_call!(
            crate::main_unit::FAMILY,
            0x0086_c160,
            crate::main_unit::unit::main_main(
                e,
                crate::word_as(block),
                crate::word_as(window),
                crate::word_as(instance)
            )
        )
        .addr()
    } else {
        0
    };
    e.set_global(MAIN_OBJECT, main_object);
    scope_begin(e, scope, 0xd, 0x9f8);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 8u32)
    )
    .addr();
    let second_object = if block != 0 {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_05d0,
            crate::interface::interface_ranges::fn_007005d0(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    e.set_global(0x011d_8804, second_object);
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4f70,
        crate::scene::helpers::scope_restore(e, crate::word_as(scope))
    );

    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words 0x0108_295cu32);
    let main_object = e.global::<u32>(MAIN_OBJECT);
    typed_call!(
        crate::main_unit::FAMILY,
        0x0086_d500,
        crate::main_unit::unit::fn_0086d500(e, crate::word_as(main_object))
    );
    e.set_global(0x011f_4509, 1u8);
    let renderer = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    e.call(0x004a_0370, &args![renderer]);
    let renderer = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    typed_call!(
        FAMILY,
        0x0086_bbd0,
        fn_0086bbd0(e, Ptr::new(renderer), 0x005d_4a40, 0)
    );
    let renderer = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    e.call(0x0086_bae0, &args![renderer, 0x0087_2570, 0]);
    typed_call!(FAMILY, 0x0086_bf70, main_shader_init(e));
    let main_object = e.global::<u32>(MAIN_OBJECT);
    typed_call!(
        crate::main_unit::FAMILY,
        0x0086_d590,
        crate::main_unit::unit::main_init_scene_graph(e, crate::word_as(main_object))
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0070_2250,
        crate::interface::interface_cpp::interface_init(e, 1u8)
    );
    typed_call!(
        crate::facegen::FAMILY,
        0x0065_19f0,
        crate::facegen::manager::initialize_system(e)
    );
    let main_object = e.global::<u32>(MAIN_OBJECT);
    typed_call!(
        crate::main_unit::FAMILY,
        0x0087_1c90,
        crate::main_unit::main_p2::main_set_active(e, crate::word_as(main_object), 1u8)
    );
    typed_call!(
        crate::pathing::FAMILY,
        0x006a_2920,
        crate::pathing::navmeshrender::init_sdm(e)
    );
    typed_call!(FAMILY, 0x0086_c010, fn_0086c010(e));
    let renderer = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    e.call(0x004a_03c0, &args![renderer]);
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0086_6ff0,
        crate::main_unit::resource_management::bgs_movie_player_create(e)
    );
    let pooled = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, 0x011d_e72cu32)
    );
    let movie_player = e.global::<u32>(0x0126_fac4);
    // MoviePlayer::StartSequence (Xbox PDB): text, 0, -1, 1, 1, 0.0f
    engine_core::typed_call!(
        crate::draw::FAMILY,
        0x00ec_16d0,
        crate::draw::movie::start_sequence(
            e,
            crate::word_as(movie_player),
            crate::word_as(pooled),
            crate::word_as(0u32),
            u32::MAX,
            crate::word_as(1u32),
            crate::word_as(1u32),
            crate::word_as(0.0f32)
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4f70,
        crate::scene::helpers::scope_restore(e, crate::word_as(scope))
    );
    let object = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    );
    let main_object = e.global::<u32>(MAIN_OBJECT);
    typed_call!(
        crate::main_unit::FAMILY,
        0x0086_cf20,
        crate::main_unit::unit::main_init_tes(
            e,
            crate::word_as(main_object),
            crate::word_as(object)
        )
    );
    let object = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    );
    let animation_data = typed_call!(
        crate::multibound::FAMILY,
        0x0066_29f0,
        crate::multibound::getters::multibound_of(e, crate::word_as(object))
    );
    typed_call!(FAMILY, 0x0086_be90, fn_0086be90(e, animation_data));
    let object = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    );
    let animation_data = typed_call!(
        crate::multibound::FAMILY,
        0x0066_29f0,
        crate::multibound::getters::multibound_of(e, crate::word_as(object))
    );
    typed_call!(FAMILY, 0x0086_be80, fn_0086be80(e, animation_data));
    let processors = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, engine_core::Ptr::new(0x011c_3ea4))
    );
    if e.mem.i32(processors) > 1 {
        let manager = typed_call!(
            crate::ai::FAMILY,
            0x0071_3d80,
            crate::ai::actor_update::thread_table(e)
        );
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008c_7290,
            crate::ai::combat_behavior::ai_linear_task_thread_manager_create_threads(
                e,
                crate::word_as(manager)
            )
        );
    }
    typed_call!(
        crate::pathing::FAMILY,
        0x006d_0870,
        crate::pathing::pathfind_array_entries::pathing_init(e)
    );
    let path_manager = typed_call!(
        crate::forms::FAMILY,
        0x0047_d0b0,
        crate::forms::actor_base_data::path_manager_instance(e)
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_b8c0,
        crate::pathing::path_messages::initialize_manager(e, crate::word_as(path_manager))
    );
    if setting_byte(e, 0x011d_73e4) != 0 {
        let obstacles = typed_call!(
            crate::pathing::FAMILY,
            0x006c_0720,
            crate::pathing::obstacle_manager::instance(e)
        )
        .addr();
        typed_call!(
            crate::pathing::FAMILY,
            0x006c_07d0,
            crate::pathing::obstacle_manager::initialize(e, crate::word_as(obstacles))
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004e_0540,
        crate::forms::run_004e0540::fn_004e0540(e)
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004d_eb30,
        crate::scene::unplaced_a_004::splatter_init(e)
    );

    e.mem.set_u32(at(LOCAL_START_CELL), 0);
    let size_a: f32 = e.global(0x0101_8bfc);
    let size_b: f32 = e.global(0x0101_e704);
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, at(LOCAL_START_POSITION), size_a, size_a, size_b)
    );
    let data_handler = e.global::<u32>(0x011c_3f2c);
    let object = typed_call!(
        crate::dispatch::FAMILY,
        0x0046_0140,
        crate::dispatch::refs::at_10(e, crate::word_as(data_handler))
    )
    .addr();
    let world_space = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, object));
    let world_space = e.mem.u32(world_space);
    let tes = e.global::<u32>(0x011d_ea10);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8200,
        crate::cell_refs::tes_p2::tes_set_world_space(
            e,
            crate::word_as(tes),
            crate::word_as(world_space)
        )
    );
    let player = e.global::<u32>(0x011d_ea3c);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0095_ee80,
        crate::ai::combat_behavior::player_character_preload_1st_person_anims_file_list(
            e,
            crate::word_as(player)
        )
    );
    let object = e.global::<u32>(0x011d_e45c);
    typed_call!(
        crate::dispatch::FAMILY,
        0x008a_8150,
        crate::dispatch::lifecycle::set_field_1c(e, crate::word_as(object), 1u8); words object, 1u8);
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words 0x0108_293cu32);
    if !jip_moves_process_refresh(e) {
        typed_call!(
            crate::ai::FAMILY,
            0x0097_0d50,
            crate::ai::process_lists::publish_calendar(e, engine_core::Ptr::new(0x011e_0e80))
        );
    }
    let data_handler = e.global::<u32>(0x011c_3f2c);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_14e0,
        crate::forms::record_values::initialize_npc_values(e, crate::word_as(data_handler))
    );
    let object = e.global::<u32>(0x011d_df38);
    typed_call!(crate::interface::FAMILY, 0x007d_6bd0, crate::interface::methods::startmenu_test_form_fn_570_f40(e, crate::word_as(object), true); words object, 1u32);
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words 0x0108_2924u32);
    let start_cell = e.mem.u32(at(LOCAL_START_CELL));
    typed_call!(
        crate::main_unit::FAMILY,
        0x0087_6dd0,
        crate::main_unit::main_p2::main_init_start_cell(
            e,
            crate::word_as(start_cell),
            crate::word_as(at(LOCAL_START_POSITION))
        )
    );
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words 0x0108_2910u32);
    // The start position is passed by value: three words.
    let x = e.mem.u32(at(LOCAL_START_POSITION));
    let y = e.mem.u32(at(LOCAL_START_POSITION + 4));
    let z = e.mem.u32(at(LOCAL_START_POSITION + 8));
    typed_call!(
        crate::main_unit::FAMILY,
        0x0087_7260,
        crate::main_unit::main_p2::fn_00877260(
            e,
            crate::word_as(x),
            crate::word_as(y),
            crate::word_as(z)
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0070_22c0,
        crate::interface::interface_cpp::fn_007022c0(e)
    );
    let player = e.global::<u32>(0x011d_ea3c);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(player))
    );
    let main_object = e.global::<u32>(MAIN_OBJECT);
    e.call(0x004f_15a0, &args![main_object, 1u32]);
    typed_call!(
        crate::archives::FAMILY,
        0x00af_4540,
        crate::archives::settings::default_buffer_size(e)
    );
    let player = e.global::<u32>(0x011d_ea3c);
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
    ) == 0
    {
        let data_handler = e.global::<u32>(0x011c_3f2c);
        // TESDataHandler::SetMasterFileLargeBuffer (Xbox PDB)
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_50a0,
            crate::forms::record_values::tes_data_handler_set_master_file_large_buffer(
                e,
                crate::word_as(data_handler),
                crate::word_as(u32::MAX)
            )
        );
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e));
        typed_call!(
            crate::interface::FAMILY,
            0x0070_53f0,
            crate::interface::interface_cpp::fn_007053f0(e)
        );
        // Controls::SetCurrentController (Xbox PDB)
        let controls = e.global::<u32>(0x0126_fac4);
        engine_core::typed_call!(
            crate::bs_core::FAMILY,
            0x00ec_1800,
            crate::bs_core::xcontrols::wait_for_handle(e, crate::word_as(controls))
        );
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e));
    } else {
        let controls = e.global::<u32>(0x0126_fac4);
        engine_core::typed_call!(
            crate::bs_core::FAMILY,
            0x00ec_1800,
            crate::bs_core::xcontrols::wait_for_handle(e, crate::word_as(controls))
        );
    }
    let io_manager = e.global::<u32>(0x0120_2d98);
    // IOManager::LoadQueuedPriority (Xbox PDB)
    engine_core::typed_call!(
        crate::io_tasks::FAMILY,
        0x0045_6520,
        crate::io_tasks::io_manager_load_queued_priority(e, crate::word_as(io_manager))
    );
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words 0x0108_28fcu32);

    // The message loop.
    let message = at(LOCAL_MESSAGE);
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(e, crate::word_as(message), crate::word_as(0u32), 0x1cu32)
    );
    let main_object = e.global::<u32>(MAIN_OBJECT);
    let active_window = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, main_object));
    e.mem.set_u32(at(LOCAL_ACTIVE_WINDOW), active_window);
    // "The game is in the background": audio and the loading thread are suspended.
    let mut background = false;
    loop {
        while e
            .call(API_PEEK_MESSAGE, &args![message, 0u32, 0u32, 0u32, 1u32])
            .u32()
            != 0
        {
            e.call(API_TRANSLATE_MESSAGE, &args![message]);
            e.call(API_DISPATCH_MESSAGE, &args![message]);
        }
        let foreground = e.call(API_GET_ACTIVE_WINDOW, &args![]).u32() == active_window
            || {
                let tes = e.global::<u32>(0x011d_ea10);
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_1530,
                    crate::game_update::frame::tes_running_cell_tests(e, crate::word_as(tes))
                )
            }
            || typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, 0x011d_eb30u32)
            ) != 0
            || setting_byte(e, 0x011d_eed8) != 0;
        if foreground {
            // The extender's main-loop tick (ADR-0016 §9), where xNVSE's call replaces the
            // renderer getter's at 0086b386; nothing happens here without it.
            e.site(0x0086_b386, &[]);
            let renderer = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_c4b0,
                crate::cell_refs::fields::model_loader_renderer(e)
            );
            let device = typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_c020,
                crate::cell_refs::fields::renderer_read_u32_at_288(e, crate::word_as(renderer))
            )
            .addr();
            // `TestCooperativeLevel` (0086b3a6: only the device, as the COM `this`).
            let frame_result = e.vcall(device, 0xc, &args![]).i32();
            if frame_result < 0 {
                let renderer = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_c4b0,
                    crate::cell_refs::fields::model_loader_renderer(e)
                );
                typed_call!(FAMILY, 0x0086_ba10, fn_0086ba10(e, Ptr::new(renderer)));
                let renderer = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_c4b0,
                    crate::cell_refs::fields::model_loader_renderer(e)
                );
                typed_call!(FAMILY, 0x0086_ba90, fn_0086ba90(e, Ptr::new(renderer)));
                e.call(API_SLEEP, &args![0x32u32]);
            } else {
                let main_object = e.global::<u32>(MAIN_OBJECT);
                e.call(0x0086_e650, &args![main_object]);
            }
            if background {
                background = false;
                let audio = typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_3a70,
                    crate::game_update::readers::audio(e)
                );
                typed_call!(
                    crate::audio::FAMILY,
                    0x00ad_8740,
                    crate::audio::bsaudio::fn_00ad8740(e, crate::word_as(audio))
                );
                typed_call!(
                    crate::audio::FAMILY,
                    0x0083_0660,
                    crate::audio::media::fn_00830660(e)
                );
                typed_call!(
                    crate::audio::FAMILY,
                    0x0083_2ad0,
                    crate::audio::radio::fallout_radio_update(e, 0u8)
                );
                let audio = typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_3a70,
                    crate::game_update::readers::audio(e)
                );
                typed_call!(
                    crate::audio::FAMILY,
                    0x00ad_7740,
                    crate::audio::bsaudio::fn_00ad7740(e, crate::word_as(audio), 1u8)
                );
                if (typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_6e10,
                    crate::cell_refs::methods::modelloader_query_setting_value_pointer(e)
                ) != 0)
                {
                    resize_window_to_screen(e, window, at(LOCAL_RESIZE_RECT_ACTIVE));
                }
            }
            let main_object = e.global::<u32>(MAIN_OBJECT);
            if !background && e.mem.u8(main_object) != 0 && frame_result >= 0 {
                // LoadingMenu::ResumeBackgroundThread (Xbox PDB)
                typed_call!(
                    crate::interface::FAMILY,
                    0x0078_d020,
                    crate::interface::operations::loading_menu_resume_background_thread(e)
                );
                let main_object = e.global::<u32>(MAIN_OBJECT);
                e.mem.set_u8(main_object, 0);
            }
        } else {
            if !background {
                background = true;
                if typed_call!(FAMILY, 0x0086_bdf0, fn_0086bdf0(e)) == 0 {
                    let thread = e.call(API_GET_CURRENT_THREAD_ID, &args![]).u32();
                    let main_object = e.global::<u32>(MAIN_OBJECT);
                    let main_thread = typed_call!(
                        crate::facegen::FAMILY,
                        0x0044_edb0,
                        crate::facegen::keyframe::word_at_10(e, crate::word_as(main_object))
                    );
                    if thread == main_thread {
                        // LoadingMenu::SuspendBackgroundThread (Xbox PDB)
                        typed_call!(
                            crate::interface::FAMILY,
                            0x0078_cfc0,
                            crate::interface::operations::loading_menu_suspend_background_thread(e)
                        );
                        let main_object = e.global::<u32>(MAIN_OBJECT);
                        e.mem.set_u8(main_object, 1);
                    }
                }
                let audio = typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_3a70,
                    crate::game_update::readers::audio(e)
                );
                typed_call!(
                    crate::audio::FAMILY,
                    0x00ad_8700,
                    crate::audio::bsaudio::fn_00ad8700(e, crate::word_as(audio))
                );
                typed_call!(
                    crate::audio::FAMILY,
                    0x0083_0640,
                    crate::audio::media::fn_00830640(e)
                );
                typed_call!(
                    crate::audio::FAMILY,
                    0x0083_2ad0,
                    crate::audio::radio::fallout_radio_update(e, 0u8)
                );
                let audio = typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_3a70,
                    crate::game_update::readers::audio(e)
                );
                typed_call!(
                    crate::audio::FAMILY,
                    0x00ad_7740,
                    crate::audio::bsaudio::fn_00ad7740(e, crate::word_as(audio), 1u8)
                );
                let main_object = e.global::<u32>(MAIN_OBJECT);
                let object = typed_call!(
                    crate::forms::FAMILY,
                    0x004e_2190,
                    crate::forms::methods::get_offset_5(e, crate::word_as(main_object))
                )
                .addr();
                engine_core::typed_call!(
                    crate::shader::FAMILY,
                    0x00b6_3620,
                    crate::shader::accumulator_passes::render_groups(e, crate::word_as(object))
                );
                let object = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0049_fef0,
                    crate::cell_refs::operations::initialize_globals(e)
                )
                .addr();
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_4340,
                    crate::cell_refs::decal_picks::fn_004a4340(e, crate::word_as(object))
                );
                let object = typed_call!(
                    crate::interface::FAMILY,
                    0x0070_5910,
                    crate::interface::interface_cpp::fn_00705910(e)
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0080_26b0,
                    crate::dispatch::unplaced_b_g1::vats_camera::vats_flush_queries(
                        e,
                        Ptr::new(object)
                    )
                );
                if (typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_6e10,
                    crate::cell_refs::methods::modelloader_query_setting_value_pointer(e)
                ) != 0)
                {
                    resize_window_to_screen(e, window, at(LOCAL_RESIZE_RECT_IDLE));
                }
            }
            e.call(API_SLEEP, &args![0x32u32]);
        }
        let main_object = e.global::<u32>(MAIN_OBJECT);
        if (typed_call!(
            crate::scripts::FAMILY,
            0x005d_c960,
            crate::scripts::fields::tesscriptfunctions_read_u8_at_1(e, crate::word_as(main_object))
        ) != 0)
        {
            break;
        }
        let main_object = e.global::<u32>(MAIN_OBJECT);
        if (typed_call!(
            crate::forms::FAMILY,
            0x0067_8ce0,
            crate::forms::schedule::date(e, crate::word_as(main_object))
        ) != 0)
        {
            let main_object = e.global::<u32>(MAIN_OBJECT);
            typed_call!(
                crate::main_unit::FAMILY,
                0x0087_74a0,
                crate::main_unit::main_p2::fn_008774a0(e, crate::word_as(main_object), 1u8)
            );
        }
    }

    // Shutdown.
    let main_object = e.global::<u32>(MAIN_OBJECT);
    e.call(0x004f_15a0, &args![main_object, 0u32]);
    typed_call!(
        crate::main_unit::FAMILY,
        0x006f_f620,
        super::unplaced_a_012::steam_destroy_singleton(e)
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0070_3610,
        crate::interface::interface_cpp::interface_hide_menus(e)
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0070_6320,
        crate::interface::interface_cpp_p2::interface_close_all_support_menus(e, 0u32)
    );
    release_held_texture(e, 0x011d_ed3c);
    release_held_texture(e, 0x011d_ec64);
    release_held_texture(e, 0x011d_eb38);
    typed_call!(FAMILY, 0x0086_bea0, fn_0086bea0(e, 0));
    if typed_call!(
        crate::magic::FAMILY,
        0x0068_3a60,
        crate::magic::fields::bstempeffectgeometrydecal_read_global_u32(e)
    ) != 0
    {
        typed_call!(
            crate::geometry::FAMILY,
            0x00a8_19e0,
            crate::geometry::nimain_lifecycle::release_interface_object(e)
        );
    }
    let object = e.global::<u32>(0x011c_3b3c);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_8420,
        crate::cell_refs::reference_queries::modelloader_invoke_task_manager_before_cancel(
            e,
            crate::word_as(object)
        )
    );
    let processors = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, engine_core::Ptr::new(0x011c_3ea4))
    );
    if e.mem.i32(processors) > 1 {
        let manager = typed_call!(
            crate::ai::FAMILY,
            0x0071_3d80,
            crate::ai::actor_update::thread_table(e)
        );
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008c_73a0,
            crate::ai::package_data::release_task_threads(e, crate::word_as(manager))
        );
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0086_7090,
        crate::dispatch::methods::initialize_globals_held_object(e)
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c560,
        crate::cell_refs::methods::renderer_read_global(e)
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c590,
        crate::cell_refs::methods::renderer_read_global_2(e)
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0070_2330,
        crate::interface::interface_cpp::fn_00702330(e)
    );
    let tes = e.global::<u32>(0x011d_ea10);
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, tes)) != 0 {
        let tes = e.global::<u32>(0x011d_ea10);
        let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, tes));
        typed_call!(FAMILY, 0x0086_be30, fn_0086be30(e, object));
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004e_0800,
        crate::forms::file_records::initialize_globals(e)
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004d_ef20,
        crate::scene::unplaced_a_004::splatter_shutdown(e)
    );
    typed_call!(
        crate::interface::FAMILY,
        0x007f_fe00,
        crate::interface::methods::fo_rendered_terminal_release_static_geometry(e)
    );
    typed_call!(
        crate::audio::FAMILY,
        0x0083_2010,
        crate::audio::radio::fallout_radio_shutdown(e)
    );
    typed_call!(
        crate::audio::FAMILY,
        0x0083_04a0,
        crate::audio::media::fallout_audio_media_media_close(e)
    );
    typed_call!(
        crate::audio::FAMILY,
        0x0082_f9c0,
        crate::audio::media::fn_0082f9c0(e)
    );
    let audio = typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    e.vcall(audio, 8, &args![]);
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e));
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0049_ff80,
        crate::cell_refs::operations::initialize_globals_2(e)
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_2bc0,
        crate::havok::decal_caster::clear_cached_casters(e)
    );
    typed_call!(
        crate::havok::FAMILY,
        0x0062_6f10,
        crate::havok::melee_casters::clear(e)
    );
    if setting_byte(e, 0x011d_73e4) != 0 {
        let obstacles = typed_call!(
            crate::pathing::FAMILY,
            0x006c_0720,
            crate::pathing::obstacle_manager::instance(e)
        )
        .addr();
        typed_call!(
            crate::pathing::FAMILY,
            0x006c_0900,
            crate::pathing::obstacle_manager::release(e, crate::word_as(obstacles))
        );
    }
    let tes = e.global::<u32>(0x011d_ea10);
    if tes != 0 {
        typed_call!(FAMILY, 0x0086_bee0, fn_0086bee0(e, Ptr::new(tes), 1));
    }
    typed_call!(FAMILY, 0x0086_beb0, fn_0086beb0(e));
    let path_manager = typed_call!(
        crate::forms::FAMILY,
        0x0047_d0b0,
        crate::forms::actor_base_data::path_manager_instance(e)
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_b980,
        crate::pathing::path_messages::stop_manager(e, crate::word_as(path_manager))
    );
    typed_call!(
        crate::facegen::FAMILY,
        0x0065_1ab0,
        crate::facegen::manager::shutdown_system(e)
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0099_0ff0,
        crate::ai::operations::destruct(e)
    );
    let tasklet_manager = typed_call!(
        crate::archives::FAMILY,
        0x00b0_0a00,
        crate::archives::tasklets::q_instance(e)
    );
    e.vcall(tasklet_manager, 8, &args![]);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_4940,
        crate::scene::tree_manager::destroy(e)
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0052_6eb0,
        crate::dispatch::loaded_refs::collection_delete(e)
    );
    // EffectSettingCollection::Reset (Xbox PDB)
    typed_call!(
        crate::magic::FAMILY,
        0x0040_8de0,
        crate::magic::effect_setting_collection::reset(e)
    );
    typed_call!(FAMILY, 0x0086_bdd0, fn_0086bdd0(e));
    let second_object = e.global::<u32>(0x011d_8804);
    if second_object != 0 {
        typed_call!(
            FAMILY,
            0x0086_bf10,
            fn_0086bf10(e, Ptr::new(second_object), 1)
        );
    }
    let main_object = e.global::<u32>(MAIN_OBJECT);
    if main_object != 0 {
        typed_call!(
            FAMILY,
            0x0086_bf40,
            fn_0086bf40(e, Ptr::new(main_object), 1)
        );
    }
    e.set_global(MAIN_OBJECT, 0u32);
    let system = typed_call!(
        crate::archives::FAMILY,
        0x00af_f100,
        crate::archives::search_paths::file_cache_singleton(e)
    );
    e.vcall(system, 8, &args![]);
    let object = typed_call!(
        crate::forms::FAMILY,
        0x004d_e490,
        crate::forms::operations::ini_pref_setting_collection_read_global(e)
    )
    .addr();
    let package = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, object)
    );
    let object = typed_call!(
        crate::forms::FAMILY,
        0x004d_e490,
        crate::forms::operations::ini_pref_setting_collection_read_global(e)
    )
    .addr();
    typed_call!(
        crate::scripts::FAMILY,
        0x005e_01b0,
        crate::scripts::components::tesscriptfunctions_test_setting_step(
            e,
            crate::word_as(object),
            crate::word_as(package)
        )
    );
    let renderer = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    typed_call!(
        FAMILY,
        0x0086_bb20,
        fn_0086bb20(e, Ptr::new(renderer), 0x0087_2570)
    );
    let renderer = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    typed_call!(
        FAMILY,
        0x0086_bc10,
        fn_0086bc10(e, Ptr::new(renderer), 0x005d_4a40)
    );
    typed_call!(
        crate::pathing::FAMILY,
        0x006a_29a0,
        crate::pathing::navmeshrender::shutdown(e)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a6_2090,
        crate::dispatch::runtime_objects::release_global_objects(e)
    );
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bc_2960,
        crate::shader::culling_node::flush(e)
    );
    // Renderer::Kill (Xbox PDB)
    typed_call!(crate::cell_refs::FAMILY, 0x004d_a4d0, crate::cell_refs::methods::renderer_kill(e, 1u8); words 1u32);
    typed_call!(FAMILY, 0x0086_bd00, fn_0086bd00(e));
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_b050,
        crate::cell_refs::tes_p2::fn_0045b050(e)
    );
    engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00c5_d520,
        crate::geometry::noise::shutdown(e)
    );
    {
        engine_core::typed_call!(crate::forms::FAMILY, 0x004b_8cf0, crate::forms::impact_records::release_fixed_strings(e); registers )
    };
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c790,
        crate::dispatch::menu_archive::release_tile_name(e)
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_2170,
        crate::crt::ni_system::shutdown(e)
    );
    let exit_data = at(LOCAL_EXIT_DATA);
    typed_call!(
        crate::main_unit::FAMILY,
        0x0087_83c0,
        crate::main_unit::misc_018::fn_008783c0(e, crate::word_as(exit_data), 0x0108_28ecu32)
    );
    let object = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1020,
        crate::draw_f::memory::memory_manager(e)
    )
    .addr();
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_47c0,
        crate::bs_core::heap_lookup::fn_00aa47c0(
            e,
            crate::word_as(object),
            crate::word_as(exit_data),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::save::FAMILY,
        0x0087_84d0,
        crate::save::memory::fn_008784d0(e, crate::word_as(exit_data))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4ee0,
        crate::scene::helpers::scope_leave(e, crate::word_as(scope))
    );
    0
}

// ---------------------------------------------------------------------------------------------
// The renderer's callback arrays and off-screen frame guards.
// ---------------------------------------------------------------------------------------------

// Typed from 0086ba10
pub fn fn_0086ba10(e: &mut Engine, this: Ptr) -> bool {
    if !e.call(0x0086_ba60, &args![this, 0x0108_2acc, 0]).bool() {
        return false;
    }
    if !e.vcall(this.addr(), 0x17c, &args![]).bool() {
        return false;
    }
    e.mem.set_u32(this.addr() + RENDERER_FRAME_STATE, 2);
    true
}

// Typed from 0086ba60
pub fn fn_0086ba60(e: &mut Engine, this: Ptr, _unused_1: u32, expected: u32) -> bool {
    e.mem.u32(this.addr() + RENDERER_FRAME_STATE) == expected
}

// Typed from 0086ba90
pub fn fn_0086ba90(e: &mut Engine, this: Ptr) -> bool {
    if !e.call(0x0086_ba60, &args![this, 0x0108_2ae0, 2]).bool() {
        return false;
    }
    if !e.vcall(this.addr(), 0x180, &args![]).bool() {
        return false;
    }
    e.mem.set_u32(this.addr() + RENDERER_FRAME_STATE, 0);
    true
}

/// Adds `first` to the array at `this + key_array` and `second` at the same index of the array
/// at `this + data_array` (both methods take the address of the value); returns the index.
fn add_to_parallel_arrays(
    e: &mut Engine,
    this: Ptr,
    key_array: u32,
    data_array: u32,
    first: u32,
    second: u32,
) -> u32 {
    e.with_stack(8, |e, values| {
        e.mem.set_u32(values.addr(), first);
        e.mem.set_u32(values.addr() + 4, second);
        let index = e
            .call(ARRAY_ADD, &args![this.addr() + key_array, values])
            .u32();
        typed_call!(
            crate::dispatch::FAMILY,
            0x0047_0000,
            crate::dispatch::misc_018::ni_t_array_set_at_grow(
                e,
                crate::word_as(this.addr() + data_array),
                crate::word_as(index),
                crate::word_as(values.addr() + 4)
            )
        );
        index
    })
}

/// Index of the first element of the array at `this + key_array` equal to `key`, or
/// `u32::MAX`.
fn find_in_array(e: &mut Engine, this: Ptr, key_array: u32, key: u32) -> u32 {
    let array = this.addr() + key_array;
    let mut index = 0u32;
    while index
        < u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0065_8930,
            crate::dispatch::scene::array_size(e, crate::word_as(array))
        ))
    {
        let element = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, array, index)
        );
        if e.mem.u32(element) == key {
            return index;
        }
        index += 1;
    }
    u32::MAX
}

// Typed from 0086bae0
pub fn fn_0086bae0(e: &mut Engine, this: Ptr, first: u32, second: u32) -> u32 {
    add_to_parallel_arrays(e, this, KEY_ARRAY_A, DATA_ARRAY_A, first, second)
}

// Typed from 0086bb20
pub fn fn_0086bb20(e: &mut Engine, this: Ptr, key: u32) -> bool {
    let index = typed_call!(FAMILY, 0x0086_bb70, fn_0086bb70(e, this, key));
    if index == u32::MAX {
        return false;
    }
    typed_call!(
        crate::ai::FAMILY,
        0x009e_98d0,
        crate::ai::components::detailedactorpathhandler_get_m_us_size(
            e,
            crate::word_as(this.addr() + KEY_ARRAY_A),
            crate::word_as(index)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x009e_98d0,
        crate::ai::components::detailedactorpathhandler_get_m_us_size(
            e,
            crate::word_as(this.addr() + DATA_ARRAY_A),
            crate::word_as(index)
        )
    );
    true
}

// Typed from 0086bb70
/// Index of `key` in the renderer's first key array (+0xAD4), or `0xFFFFFFFF`.
pub fn fn_0086bb70(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    find_in_array(e, this, KEY_ARRAY_A, key)
}

// Typed from 0086bbd0
pub fn fn_0086bbd0(e: &mut Engine, this: Ptr, first: u32, second: u32) -> u32 {
    add_to_parallel_arrays(e, this, KEY_ARRAY_B, DATA_ARRAY_B, first, second)
}

// Typed from 0086bc10
pub fn fn_0086bc10(e: &mut Engine, this: Ptr, key: u32) -> bool {
    let index = typed_call!(FAMILY, 0x0086_bc60, fn_0086bc60(e, this, key));
    if index == u32::MAX {
        return false;
    }
    typed_call!(
        crate::ai::FAMILY,
        0x009e_98d0,
        crate::ai::components::detailedactorpathhandler_get_m_us_size(
            e,
            crate::word_as(this.addr() + KEY_ARRAY_B),
            crate::word_as(index)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x009e_98d0,
        crate::ai::components::detailedactorpathhandler_get_m_us_size(
            e,
            crate::word_as(this.addr() + DATA_ARRAY_B),
            crate::word_as(index)
        )
    );
    true
}

// Typed from 0086bc60
/// Index of `key` in the renderer's second key array (+0xAF4), or `0xFFFFFFFF`.
pub fn fn_0086bc60(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    find_in_array(e, this, KEY_ARRAY_B, key)
}

// ---------------------------------------------------------------------------------------------
// Global setters and small wrappers.
// ---------------------------------------------------------------------------------------------

// Typed from 0086bcc0
/// Sets the byte global at `011f4448`.
pub fn fn_0086bcc0(e: &mut Engine, value: u8) {
    e.set_global(0x011f_4448, value);
}

// Typed from 0086bcd0
/// Sets the 32-bit global at `011f6e08`.
pub fn fn_0086bcd0(e: &mut Engine, value: u32) {
    e.set_global(0x011f_6e08, value);
}

/// The object at `011f81dc`, built in `main` by `00afdc60`.
const SEARCH_PATH_LIST: u32 = 0x011f_81dc;

// Typed from 0086bce0
/// Calls `00afdda0(argument)` on the object at `011f81dc`, when there is one.
pub fn fn_0086bce0(e: &mut Engine, argument: u32) {
    let object = e.global::<u32>(SEARCH_PATH_LIST);
    if object != 0 {
        typed_call!(
            crate::archives::FAMILY,
            0x00af_dda0,
            crate::archives::search_paths::search_list_add(
                e,
                crate::word_as(object),
                crate::word_as(argument)
            )
        );
    }
}

// Typed from 0086bd00
pub fn fn_0086bd00(e: &mut Engine) {
    let object = e.global::<u32>(SEARCH_PATH_LIST);
    if object != 0 {
        typed_call!(FAMILY, 0x0086_bd40, fn_0086bd40(e, Ptr::new(object), 1));
    }
}

// Typed from 0086bd40
pub fn fn_0086bd40(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::archives::FAMILY,
        0x00af_dcf0,
        crate::archives::search_paths::search_list_destruct(e, this)
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0086bd70
/// Stores `00b013f0` into the global at `011f6224` (through [`fn_0086bd90`]).
pub fn fn_0086bd70(e: &mut Engine) {
    typed_call!(FAMILY, 0x0086_bd90, fn_0086bd90(e, 0x00b0_13f0));
}

// Typed from 0086bd90
/// Sets the 32-bit global at `011f6224`.
pub fn fn_0086bd90(e: &mut Engine, value: u32) {
    e.set_global(0x011f_6224, value);
}

// Typed from 0086bda0
pub fn fn_0086bda0(e: &mut Engine, this: Ptr) {
    let state = e.mem.u32(this.addr() + 0x5c);
    if state == 1 || state == 2 {
        e.mem.set_u32(this.addr() + 0x5c, 3);
    }
}

// Typed from 0086bdd0
/// Calls `00438af0` on the object at `011dd948`.
pub fn fn_0086bdd0(e: &mut Engine) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(0x011d_d948u32))
    );
}

// Typed from 0086bde0
/// Sets the 32-bit global at `011f9134`.
pub fn fn_0086bde0(e: &mut Engine, value: u32) {
    e.set_global(0x011f_9134, value);
}

// Typed from 0086bdf0
pub fn fn_0086bdf0(e: &mut Engine) -> u8 {
    let object = e.global::<u32>(0x011d_a0c4);
    if object != 0
        && (typed_call!(
            crate::interface::FAMILY,
            0x007c_fd00,
            crate::interface::fields::startmenu_read_u8_at_49(e, crate::word_as(object))
        ) != 0)
    {
        1
    } else {
        0
    }
}

/// The object at `011ccb78`.
const SKY_SINGLETON: u32 = 0x011c_cb78;

// Typed from 0086be30
pub fn fn_0086be30(e: &mut Engine, _unused_0: u32) {
    let object = e.global::<u32>(SKY_SINGLETON);
    if object != 0 {
        e.vcall(object, 0, &args![1u32]);
    }
    e.set_global(SKY_SINGLETON, 0u32);
}

// Typed from 0086be80
/// Sets the 32-bit global at `011d5c44`.
pub fn fn_0086be80(e: &mut Engine, value: u32) {
    e.set_global(0x011d_5c44, value);
}

// Typed from 0086be90
/// Sets the 32-bit global at `011d59ec`.
pub fn fn_0086be90(e: &mut Engine, value: u32) {
    e.set_global(0x011d_59ec, value);
}

// Typed from 0086bea0
/// Sets the byte global at `011a31f4`.
pub fn fn_0086bea0(e: &mut Engine, value: u8) {
    e.set_global(0x011a_31f4, value);
}

// Typed from 0086beb0
pub fn fn_0086beb0(e: &mut Engine) {
    for object in [0x011d_86bcu32, 0x011d_86a8, 0x011d_8690] {
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(object),
                engine_core::Ptr::new(0)
            )
        );
    }
}

// Typed from 0086bee0
pub fn fn_0086bee0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0770,
        crate::cell_refs::tes_rest::fn_00450770(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0086bf10
pub fn fn_0086bf10(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::interface::FAMILY,
        0x0070_0650,
        crate::interface::interface_ranges::fn_00700650(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0086bf40
pub fn fn_0086bf40(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0086_c880, fn_0086c880(e, this));
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0086bf70
pub fn main_shader_init(e: &mut Engine) {
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words 0x0108_2af4u32);
    typed_call!(
        crate::scripts::FAMILY,
        0x005c_5a60,
        crate::scripts::fields::tesscriptfunctions_write_callback_global(e, 0u32)
    );
    typed_call!(FAMILY, 0x0086_bff0, fn_0086bff0(e, 0x0086_a480));
    let value = low8(setting_byte(e, 0x011d_ed68));
    typed_call!(FAMILY, 0x0086_c000, fn_0086c000(e, value));
    let value = low8(setting_byte(e, 0x011d_eea8));
    e.set_global(0x011f_9443, value);
    let value = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0410,
        crate::cell_refs::methods::tes_query_setting_value_address_float(
            e,
            engine_core::Ptr::new(0x011d_ec18)
        )
    );
    e.set_global(0x011f_9484, value);
    let value = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0410,
        crate::cell_refs::methods::tes_query_setting_value_address_float(
            e,
            engine_core::Ptr::new(0x011d_eb70)
        )
    );
    e.set_global(0x011f_9480, value);
}

// Typed from 0086bff0
/// Sets the 32-bit global at `011f91f0` (the shader timer callback).
pub fn fn_0086bff0(e: &mut Engine, value: u32) {
    e.set_global(0x011f_91f0, value);
}

// Typed from 0086c000
/// Sets the byte global at `011f94a7`.
pub fn fn_0086c000(e: &mut Engine, value: u8) {
    e.set_global(0x011f_94a7, value);
}

// Typed from 0086c010
pub fn fn_0086c010(e: &mut Engine) {
    if e.global::<u8>(0x011f_941e) != 0 {
        let value = typed_call!(
            crate::main_unit::FAMILY,
            0x0086_c120,
            crate::main_unit::unit::fn_0086c120(e)
        );
        e.set_global(0x011a_dbcc, value);
        let value = typed_call!(
            crate::main_unit::FAMILY,
            0x0086_c130,
            crate::main_unit::unit::fn_0086c130(e)
        );
        e.set_global(0x011a_dbd0, value);
        let value = typed_call!(
            crate::main_unit::FAMILY,
            0x0086_c100,
            crate::main_unit::unit::fn_0086c100(e)
        );
        typed_call!(
            crate::main_unit::FAMILY,
            0x0086_c140,
            crate::main_unit::unit::fn_0086c140(e, crate::word_as(value))
        );
        let value = typed_call!(
            crate::main_unit::FAMILY,
            0x0086_c110,
            crate::main_unit::unit::fn_0086c110(e)
        );
        typed_call!(
            crate::main_unit::FAMILY,
            0x0086_c150,
            crate::main_unit::unit::fn_0086c150(e, crate::word_as(value))
        );
    } else {
        let value = typed_call!(FAMILY, 0x0086_c0c0, fn_0086c0c0(e));
        typed_call!(
            crate::main_unit::FAMILY,
            0x0086_c140,
            crate::main_unit::unit::fn_0086c140(e, crate::word_as(value))
        );
        let value = typed_call!(FAMILY, 0x0086_c0d0, fn_0086c0d0(e));
        typed_call!(
            crate::main_unit::FAMILY,
            0x0086_c150,
            crate::main_unit::unit::fn_0086c150(e, crate::word_as(value))
        );
        let value = typed_call!(
            crate::main_unit::FAMILY,
            0x0086_c0e0,
            crate::main_unit::unit::fn_0086c0e0(e)
        );
        e.set_global(0x011a_dbcc, value);
        let value = typed_call!(
            crate::main_unit::FAMILY,
            0x0086_c0f0,
            crate::main_unit::unit::fn_0086c0f0(e)
        );
        e.set_global(0x011a_dbd0, value);
    }
    let float_address = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, 0x011c_f8a4u32)
    );
    let value = e.mem.f32(float_address);
    let object = typed_call!(
        crate::game_update::FAMILY,
        0x004e_3270,
        crate::game_update::image_space::image_space_manager(e)
    );
    let entry = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_bbc0,
        crate::cell_refs::components::teswater_get_offset(e, crate::word_as(object), 0xcu32)
    );
    typed_call!(
        crate::scripts::FAMILY,
        0x005b_9f80,
        crate::scripts::methods::tesscriptfunctions_initialize_offset(
            e,
            crate::word_as(entry),
            crate::word_as(value)
        )
    );
}

// Typed from 0086c0c0
/// Returns the float setting at `011c72a0` (through `00450410`).
pub fn fn_0086c0c0(e: &mut Engine) -> f32 {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0410,
        crate::cell_refs::methods::tes_query_setting_value_address_float(
            e,
            engine_core::Ptr::new(0x011c_72a0)
        )
    )
}

// Typed from 0086c0d0
/// Returns the float setting at `011c774c` (through `00450410`).
pub fn fn_0086c0d0(e: &mut Engine) -> f32 {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0410,
        crate::cell_refs::methods::tes_query_setting_value_address_float(
            e,
            engine_core::Ptr::new(0x011c_774c)
        )
    )
}

// ---------------------------------------------------------------------------------------------
// The `Main` object (`0086c160`), its task queues and the start-up of the game's world
// (`0086c0e0` - `0086e580`).
// ---------------------------------------------------------------------------------------------

/// Allocates a block for a scene-graph object (cdecl, size).
const ALLOCATE_SCENE_OBJECT: u32 = 0x00aa_13e0;
/// `CreateSemaphoreA`, called by the address of its import slot.
const API_CREATE_SEMAPHORE: u32 = 0x00fd_f0b4;

/// Global: the task object (0x1C04 bytes, built by `00a22660`) of [`fn_0086c790`].
const TASK_OBJECT: u32 = 0x011f_35cc;
/// The "processor count" setting (a setting object whose value [`SETTING_INT_PTR`] points at).
const PROCESSOR_COUNT_SETTING: u32 = 0x011c_3ea4;

/// Allocates `size` bytes with `allocator` (cdecl) and, when that worked, constructs the object
/// there with `construct(block)`, which returns the object. Returns 0 when the allocation
/// failed.
fn allocate_and_construct(
    e: &mut Engine,
    allocator: u32,
    size: u32,
    make: impl FnOnce(&mut Engine, u32) -> u32,
) -> u32 {
    let block = e.call(allocator, &args![size]).u32();
    if block == 0 {
        0
    } else {
        make(e, block)
    }
}

/// The pointer held by `holder`.
fn pointer_get(e: &mut Engine, holder: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder))
}

/// Makes `holder` hold `value`.
fn pointer_set(e: &mut Engine, holder: u32, value: u32) {
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(holder), crate::word_as(value))
    );
}

// Typed from 0086c0e0
/// Returns the float setting at `011c7314` (through `00450410`).
pub fn fn_0086c0e0(e: &mut Engine) -> f32 {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0410,
        crate::cell_refs::methods::tes_query_setting_value_address_float(
            e,
            engine_core::Ptr::new(0x011c_7314)
        )
    )
}

// Typed from 0086c0f0
/// Returns the float setting at `011c768c` (through `00450410`).
pub fn fn_0086c0f0(e: &mut Engine) -> f32 {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0410,
        crate::cell_refs::methods::tes_query_setting_value_address_float(
            e,
            engine_core::Ptr::new(0x011c_768c)
        )
    )
}

// Typed from 0086c100
/// Returns the float setting at `011c7758` (through `00450410`).
pub fn fn_0086c100(e: &mut Engine) -> f32 {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0410,
        crate::cell_refs::methods::tes_query_setting_value_address_float(
            e,
            engine_core::Ptr::new(0x011c_7758)
        )
    )
}

// Typed from 0086c110
/// Returns the float setting at `011c75bc` (through `00450410`).
pub fn fn_0086c110(e: &mut Engine) -> f32 {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0410,
        crate::cell_refs::methods::tes_query_setting_value_address_float(
            e,
            engine_core::Ptr::new(0x011c_75bc)
        )
    )
}

// Typed from 0086c120
/// Returns the float setting at `011c7458` (through `00450410`).
pub fn fn_0086c120(e: &mut Engine) -> f32 {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0410,
        crate::cell_refs::methods::tes_query_setting_value_address_float(
            e,
            engine_core::Ptr::new(0x011c_7458)
        )
    )
}

// Typed from 0086c130
/// Returns the float setting at `011c74a0` (through `00450410`).
pub fn fn_0086c130(e: &mut Engine) -> f32 {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0410,
        crate::cell_refs::methods::tes_query_setting_value_address_float(
            e,
            engine_core::Ptr::new(0x011c_74a0)
        )
    )
}

// Typed from 0086c140
/// Stores a float in the global at `011ff8ac`.
pub fn fn_0086c140(e: &mut Engine, value: f32) {
    e.set_global(0x011f_f8ac, value);
}

// Typed from 0086c150
/// Stores a float in the global at `011ff8b0`.
pub fn fn_0086c150(e: &mut Engine, value: f32) {
    e.set_global(0x011f_f8b0, value);
}

// Typed from 0086c160
pub fn main_main(e: &mut Engine, this: Ptr, window: u32, instance: u32) -> Ptr {
    let base = this.addr();
    e.call(0x00aa_53f0, &args![base + 0x18]);
    typed_call!(
        FAMILY,
        0x0086_c620,
        fn_0086c620(e, Ptr::new(base + 0x28), base + 0x18, 0x0087_b990)
    );
    e.call(0x00aa_53f0, &args![base + 0x50]);
    typed_call!(
        FAMILY,
        0x0086_c620,
        fn_0086c620(e, Ptr::new(base + 0x60), base + 0x50, 0x0087_b990)
    );
    for offset in [0x88u32, 0x8c, 0x90, 0x94, 0x98, 0xa0] {
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(base + offset),
                engine_core::Ptr::new(0)
            )
        );
    }
    for offset in 1..=7u32 {
        e.mem.set_u8(base + offset, 0);
    }
    pointer_set(e, 0x011d_ec64, 0);

    let accumulator = |e: &mut Engine, kind: u32, third: u32| {
        allocate_and_construct(e, ALLOCATE_SCENE_OBJECT, 0x280, |e, block| {
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b6_60d0,
                crate::shader::accumulator_passes::construct(
                    e,
                    crate::word_as(block),
                    crate::word_as(kind),
                    1,
                    crate::word_as(third)
                )
            )
            .addr()
        })
    };
    let object = accumulator(e, 0x63, 0x2f7);
    pointer_set(e, base + 0x88, object);

    let object = accumulator(e, 0x63, 0x2f7);
    pointer_set(e, base + 0x8c, object);
    let held = pointer_get(e, base + 0x8c);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_1040,
        crate::cell_refs::fields::bgsdecalmanager_write_u32_at_19c(e, crate::word_as(held), 0xcu32)
    );
    let held = pointer_get(e, base + 0x8c);
    typed_call!(
        crate::ai::FAMILY,
        0x0093_6aa0,
        crate::ai::mobile_object_dialogue::set_callback_success(e, crate::word_as(held), 1u8)
    );

    let object = accumulator(e, 0x63, 0x2f7);
    pointer_set(e, base + 0x90, object);
    let held = pointer_get(e, base + 0x90);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_1040,
        crate::cell_refs::fields::bgsdecalmanager_write_u32_at_19c(e, crate::word_as(held), 0xcu32)
    );
    let held = pointer_get(e, base + 0x90);
    typed_call!(
        crate::ai::FAMILY,
        0x0093_6aa0,
        crate::ai::mobile_object_dialogue::set_callback_success(e, crate::word_as(held), 1u8)
    );

    let object = accumulator(e, 0x64, 4);
    pointer_set(e, base + 0x94, object);
    let held = pointer_get(e, base + 0x94);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_1040,
        crate::cell_refs::fields::bgsdecalmanager_write_u32_at_19c(e, crate::word_as(held), 0xdu32)
    );

    let object = accumulator(e, 0x63, 0x2f7);
    pointer_set(e, base + 0x98, object);
    e.mem.set_u8(base + 0x9c, 0);

    let object = allocate_and_construct(e, ALLOCATE_SCENE_OBJECT, 0x114, |e, block| {
        typed_call!(
            crate::culling::FAMILY,
            0x00a7_12f0,
            crate::culling::camera::camera_new(e, crate::word_as(block))
        )
        .addr()
    });
    pointer_set(e, base + 0xa0, object);

    let count = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(PROCESSOR_COUNT_SETTING))
    );
    if e.mem.i32(count) > 1 {
        typed_call!(
            crate::task_queue::FAMILY,
            0x0087_b8d0,
            crate::task_queue::interface::fn_0087b8d0(
                e,
                crate::word_as(base + 0x28),
                crate::word_as(base + 0x60)
            )
        );
        e.call(0x0086_c600, &args![base + 0x28]);
        e.call(0x0086_c600, &args![base + 0x60]);
    }
    // The setting is looked up once more and the result is not used.
    typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(PROCESSOR_COUNT_SETTING))
    );
    let thread = typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fc90,
        crate::dispatch::refs::current_thread(e)
    );
    e.mem.set_u32(base + 0x10, thread);
    e.mem.set_u32(base + 8, window);
    e.mem.set_u32(base + 0xc, instance);
    e.mem.set_u32(base + 0x14, 0);
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_2740,
        crate::crt::ni_system::set_thread_name(
            e,
            crate::word_as(thread),
            engine_core::Ptr::new(0x0105_c2b0)
        )
    );

    e.with_stack(4, |e, scope| {
        let scope = scope.addr();
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(scope),
                0xdu32,
                1u8,
                0x0108_29c4u32,
                0xdc6u32
            )
        );
        typed_call!(FAMILY, 0x0086_c790, fn_0086c790(e, instance));
        let object = typed_call!(
            crate::interface::FAMILY,
            0x007f_df30,
            crate::interface::fields::controls_get_instance(e)
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a2_2ef0,
            crate::dispatch::unplaced_b_g2::controls_load_bindings(e, crate::word_as(object))
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4f70,
            crate::scene::helpers::scope_restore(e, crate::word_as(scope))
        );
        scope_begin(e, scope, 0xb, 0xdd5);
        typed_call!(
            crate::main_unit::FAMILY,
            0x0086_ce40,
            crate::main_unit::unit::fn_0086ce40(e, crate::word_as(this))
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4f70,
            crate::scene::helpers::scope_restore(e, crate::word_as(scope))
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(scope))
        );
    });
    this
}

// Typed from 0086c600
pub fn bs_packed_task_queue_thread_begin_input(e: &mut Engine, this: Ptr) {
    e.call(0x0044_2550, &args![this.addr() + 0x14]);
}

// Typed from 0086c620
pub fn fn_0086c620(e: &mut Engine, this: Ptr, base: u32, value: u32) -> Ptr {
    typed_call!(
        crate::main_unit::FAMILY,
        0x0087_7a80,
        crate::main_unit::main_p2::fn_00877a80(e, crate::word_as(this), crate::word_as(base))
    );
    typed_call!(
        FAMILY,
        0x0086_c6a0,
        fn_0086c6a0(e, Ptr::new(this.addr() + 0x14), 0, 100)
    );
    e.mem.set_u32(this.addr() + 0x20, value);
    e.mem.set_u8(this.addr() + 0x24, 0);
    this
}

// Typed from 0086c6a0
pub fn fn_0086c6a0(e: &mut Engine, this: Ptr, initial: u32, maximum: u32) -> Ptr {
    e.mem.set_u32(this.addr(), initial);
    e.mem.set_u32(this.addr() + 8, maximum);
    let handle = e
        .call(API_CREATE_SEMAPHORE, &args![0u32, initial, maximum, 0u32])
        .u32();
    e.mem.set_u32(this.addr() + 4, handle);
    this
}

// Typed from 0086c6e0
pub fn fn_0086c6e0(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x0086_c750, fn_0086c750(e, this));
    typed_call!(
        crate::forms::FAMILY,
        0x0055_a2d0,
        crate::forms::fallout_shared::close_handle_4(e, crate::word_as(this.addr() + 0x14))
    );
    typed_call!(
        crate::main_unit::FAMILY,
        0x0087_7ac0,
        crate::main_unit::main_p2::fn_00877ac0(e, crate::word_as(this))
    );
}

// Typed from 0086c750
pub fn fn_0086c750(e: &mut Engine, this: Ptr) {
    e.with_stack(32, |e, entry| {
        while e.vcall(this.addr(), 0x10, &args![entry]).bool() {}
    });
}

// Typed from 0086c790
pub fn fn_0086c790(e: &mut Engine, argument: u32) {
    let old = e.global::<u32>(TASK_OBJECT);
    if old != 0 {
        typed_call!(
            crate::main_unit::FAMILY,
            0x0086_c850,
            crate::main_unit::unit::fn_0086c850(e, crate::word_as(old), crate::word_as(1))
        );
    }
    let created = allocate_and_construct(e, ALLOCATE_OBJECT, 0x1c04, |e, block| {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a2_2660,
            crate::dispatch::unplaced_b_g2::controls_construct(
                e,
                crate::word_as(block),
                crate::word_as(argument)
            )
        )
    });
    e.set_global(TASK_OBJECT, created);
}

// ---------------------------------------------------------------------------------------------
// The start-up of the game's world and the per-frame idle update (`0086c850` - `0086ff70`).
// ---------------------------------------------------------------------------------------------

/// Bits of `1.0f` and `0.0f`, as the game pushes them on the stack.
const FLOAT_ONE: u32 = 0x3f80_0000;
const FLOAT_ZERO: u32 = 0;

/// Global: an object whose slot 0 (a deleting destructor) [`fn_0086cd80`] calls when its byte
/// at +4 is 0.
const SHUTDOWN_OBJECT: u32 = 0x0120_2d74;
/// Globals set by [`main_init_scene_graph`] and read by [`main_init_tes`].
const TES_OBJECT: u32 = 0x011d_ea10;
const LOD_ROOT_NODE: u32 = 0x011d_ea14;
const OBJECT_LOD_ROOT_NODE: u32 = 0x011d_ea18;
const WATER_LOD_NODE: u32 = 0x011d_ea1c;
const SKY_OBJECT: u32 = 0x011d_ea20;
const SCENE_FLAG_BYTE: u32 = 0x011d_ea28;
const PLAYER_OBJECT: u32 = 0x011d_ea3c;
/// Holders (objects that keep one pointer) of the scene graph.
const SCENE_GRAPH_HOLDER: u32 = 0x011d_eb7c;
const FOG_HOLDER: u32 = 0x011d_eb00;
const SKY_NODE_HOLDER: u32 = 0x011d_eb34;
const WEATHER_NODE_HOLDER: u32 = 0x011d_eda4;
const PARTICLE_SYSTEMS_HOLDER: u32 = 0x011d_ed58;
const SCREEN_ELEMENT_HOLDER: u32 = 0x011d_ec94;
const SCREEN_TEXTURE_HOLDER: u32 = 0x011d_ed3c;
/// A holder [`fn_0086c880`] clears besides the scene-graph ones above.
const CLEARED_HOLDER: u32 = 0x011d_6e5c;
/// Tables of heap objects (pointers; zero when absent) with their element counts, destroyed
/// one by one by [`fn_0086c880`] through slot 0 of their vtables (the deleting destructor).
const OBJECT_TABLES: [(u32, u32); 9] = [
    (0x011d_5730, 4),
    (0x011d_52f0, 0xee),
    (0x011d_5240, 9),
    (0x011d_51b0, 8),
    (0x011d_51d0, 0x1c),
    (0x011d_5128, 0xe),
    (0x011d_5160, 0x14),
    (0x011d_5268, 0x22),
    (0x011d_56a8, 0x22),
];

/// The ten file-name holders [`main_init_tes`] walks.
const FILE_NAME_HOLDERS: [u32; 10] = [
    0x011d_ebf0,
    0x011d_eb88,
    0x011d_ecf8,
    0x011d_ee9c,
    0x011d_ec34,
    0x011d_ee0c,
    0x011d_ed14,
    0x011d_ee48,
    0x011d_ea70,
    0x011d_ed48,
];
/// The data handler (`011c3f2c`) whose method `00462f40(name)` finds a file.
const DATA_HANDLER: u32 = 0x011c_3f2c;
/// The pointer to the plugins list file name used by [`main_init_tes`].
const PLUGINS_LIST_NAME: u32 = 0x011a_2ffc;

/// `Main::bFlyCamera` and `Main::bFreezeTime` (Xbox PDB): byte flags at +6 and +7 of the `Main`
/// object.
const MAIN_FLY_CAMERA: u32 = 6;
const MAIN_FREEZE_TIME: u32 = 7;
/// The four byte flags the idle update refreshes from the interface.
const IN_MENU_FLAG: u32 = 0x011d_ea2b;
const IN_DIALOG_FLAG: u32 = 0x011d_ea2c;
const FADER_ONE_FLAG: u32 = 0x011d_ea2d;
const CONSOLE_VISIBLE_FLAG: u32 = 0x011d_ea2e;
/// A byte flag several steps of the idle update read.
const SCENE_FLAG_29: u32 = 0x011d_ea29;
/// The fader manager object.
const FADER_MANAGER: u32 = 0x011d_8804;
/// The `ProcessLists` instance.
const PROCESS_LISTS: u32 = 0x011e_0e80;
/// The idle update's frame counter.
const FRAME_COUNTER: u32 = 0x011a_2fe0;
/// The object `0044ddc0` is called on.
const MODE_OBJECT: u32 = 0x011f_2250;
/// The actor value the idle update asks the player for.
const KARMA_ACTOR_VALUE: u32 = 0x17;
/// `GetAsyncKeyState` and `CreateDirectoryA` (import slots).
const API_GET_ASYNC_KEY_STATE: u32 = 0x00fd_f308;
const API_CREATE_DIRECTORY: u32 = 0x00fd_f0b8;

/// The eight menus whose being visible stops the frame's world update in [`fn_0086ff70`].
const COVERING_MENUS: [u32; 8] = [0x41e, 0x3f6, 0x424, 0x432, 0x438, 0x439, 0x43a, 0x43b];

/// Reads a byte flag of the `Main` object.
fn main_flag(e: &Engine, this: Ptr, offset: u32) -> bool {
    e.mem.u8(this.addr() + offset) != 0
}

/// Reads a byte global as a flag.
fn byte_flag(e: &Engine, address: u32) -> bool {
    e.global::<u8>(address) != 0
}

/// The processor-count setting as the signed number the code compares.
fn processor_count(e: &mut Engine) -> i32 {
    let address = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(PROCESSOR_COUNT_SETTING))
    );
    e.mem.i32(address)
}

/// The seconds of the timer at [`TIMER`] (`0084d030`, a `float` in `ST0`).
fn timer_seconds(e: &mut Engine) -> f32 {
    engine_core::abi::RetVal::into_ret(typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(TIMER))
    ))
    .f32()
}

/// The frame seconds of the timer at [`TIMER`] (`007013e0`, a `float` in `ST0`).
fn timer_frame_seconds(e: &mut Engine) -> f32 {
    typed_call!(
        crate::interface::FAMILY,
        0x0070_13e0,
        crate::interface::control::fadermanager_get_offset(e, crate::word_as(TIMER))
    )
}

/// Reads the `float` a setting object (`00403e20`) points at.
fn float_setting(e: &mut Engine, setting: u32) -> f32 {
    let address = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    e.mem.f32(address)
}

/// `GetAsyncKeyState(virtual_key)`: whether the key is down (the high bit of the result).
fn key_is_down(e: &mut Engine, virtual_key: u32) -> bool {
    e.call(API_GET_ASYNC_KEY_STATE, &args![virtual_key]).u16() & 0x8000 != 0
}

/// Calls `Interface::IsTopMenuID` (`00702450`, cdecl).
fn is_top_menu(e: &mut Engine, menu_id: u32) -> bool {
    typed_call!(
        crate::interface::FAMILY,
        0x0070_2450,
        crate::interface::interface_cpp::interface_is_top_menu_id(e, crate::word_as(menu_id))
    ) != 0
}

/// Calls `Interface::IsMenuIDVisible` (`00702680`, cdecl: menu id, then a second word).
fn is_menu_visible(e: &mut Engine, menu_id: u32, second: u32) -> bool {
    typed_call!(
        crate::interface::FAMILY,
        0x0070_2680,
        crate::interface::interface_cpp::interface_is_menu_id_visible(
            e,
            crate::word_as(menu_id),
            crate::word_as(second)
        )
    ) != 0
}

/// Refreshes the four interface flags.
fn refresh_interface_flags(e: &mut Engine) {
    let in_menu = u8::from(typed_call!(
        crate::interface::FAMILY,
        0x0070_2360,
        crate::interface::interface_cpp::interface_is_in_menu_mode(e)
    )) != 0
        || u8::from(typed_call!(
            crate::interface::FAMILY,
            0x0070_9bc0,
            crate::interface::interface_cpp_p3::interface_is_pipboy_opening(e)
        )) != 0;
    e.set_global(IN_MENU_FLAG, in_menu as u8);
    let in_dialog = typed_call!(
        crate::interface::FAMILY,
        0x0070_50d0,
        crate::interface::interface_cpp::interface_in_dialog(e)
    );
    e.set_global(IN_DIALOG_FLAG, in_dialog);
    let fader = e.global::<u32>(FADER_MANAGER);
    let fader_one = engine_core::typed_call!(crate::interface::FAMILY,0x0070_1450,crate::interface::faders::opaque(e,engine_core::Ptr::new(fader),1i32); registers fader, 1u32).u8();
    e.set_global(FADER_ONE_FLAG, fader_one);
    let console = u8::from(typed_call!(
        crate::interface::FAMILY,
        0x0070_3d50,
        crate::interface::interface_cpp::interface_is_console_visible(e)
    ));
    e.set_global(CONSOLE_VISIBLE_FLAG, console);
}

/// The test the idle update repeats before the world-facing steps.
fn world_steps_allowed(e: &Engine, this: Ptr) -> bool {
    (!byte_flag(e, IN_MENU_FLAG) || byte_flag(e, FADER_ONE_FLAG))
        && !byte_flag(e, CONSOLE_VISIBLE_FLAG)
        && !main_flag(e, this, MAIN_FREEZE_TIME)
}

/// Names `object` (`00a5b950`) with a temporary 4-byte name object built from the text at
/// `text` (`00438170`, destroyed again by `004381b0`). `object` is evaluated after the name is
/// built, as the game does.
fn name_object(e: &mut Engine, text: u32, object: impl FnOnce(&mut Engine) -> u32) {
    e.with_stack(4, |e, name| {
        let built = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(name),
                crate::word_as(text)
            )
        )
        .addr();
        let target = object(e);
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(target), crate::word_as(built)); registers target, built);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(name))
        );
    });
}

/// Logs a start-up message (`Error`, cdecl, one argument).
fn log_message(e: &mut Engine, text: u32) {
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words text);
}

// Typed from 0086c850
pub fn fn_0086c850(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_2bf0,
        crate::dispatch::runtime_objects::invoke_offset(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0086c880
/// Destructor body of `Main` (its deleting destructor is [`fn_0086bf40`]): `00af5820`, then
/// `00a22e10` on the object `007fdf30` returns; the LOD root globals are cleared; the task
/// object is destroyed; `00483710` acts on the scene graph; eight holders are cleared;
/// [`fn_0086cd80`] runs. Then every non-null object of the nine tables [`OBJECT_TABLES`] is
/// destroyed through slot 0 of its vtable with flag 1. With more than one processor the two
/// queues are waited on and `0087b950` runs. The holders are cleared and destroyed; finally
/// both task queues and their bases.
pub fn fn_0086c880(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    typed_call!(
        crate::archives::FAMILY,
        0x00af_5820,
        crate::archives::registry::shut_down(e)
    );
    let object = typed_call!(
        crate::interface::FAMILY,
        0x007f_df30,
        crate::interface::fields::controls_get_instance(e)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_2e10,
        crate::dispatch::unplaced_b_g2::controls_save_bindings(e, crate::word_as(object))
    );
    e.set_global(LOD_ROOT_NODE, 0u32);
    e.set_global(OBJECT_LOD_ROOT_NODE, 0u32);
    e.set_global(WATER_LOD_NODE, 0u32);
    typed_call!(FAMILY, 0x0086_cdf0, fn_0086cdf0(e));
    let held = pointer_get(e, SCENE_GRAPH_HOLDER);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(held))
    );
    for holder in [
        SCENE_GRAPH_HOLDER,
        CLEARED_HOLDER,
        SKY_NODE_HOLDER,
        WEATHER_NODE_HOLDER,
        PARTICLE_SYSTEMS_HOLDER,
        FOG_HOLDER,
        SCREEN_TEXTURE_HOLDER,
        SCREEN_ELEMENT_HOLDER,
    ] {
        pointer_set(e, holder, 0);
    }
    typed_call!(FAMILY, 0x0086_cd80, fn_0086cd80(e));
    for (table, count) in OBJECT_TABLES {
        for index in 0..count {
            let object = e.mem.u32(table + index * 4);
            if object != 0 {
                e.vcall(object, 0, &args![1u32]);
            }
        }
    }
    let count = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(PROCESSOR_COUNT_SETTING))
    );
    if e.mem.i32(count) > 1 {
        typed_call!(FAMILY, 0x0086_cdd0, fn_0086cdd0(e, Ptr::new(base + 0x28)));
        typed_call!(FAMILY, 0x0086_cdd0, fn_0086cdd0(e, Ptr::new(base + 0x60)));
        typed_call!(
            crate::task_queue::FAMILY,
            0x0087_b950,
            crate::task_queue::interface::fn_0087b950(e)
        );
    }
    for offset in [0x88u32, 0x8c, 0x94, 0x98, 0xa0] {
        pointer_set(e, base + offset, 0);
    }
    for offset in [0xa0u32, 0x98, 0x94, 0x90, 0x8c, 0x88] {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(base + offset))
        );
    }
    typed_call!(FAMILY, 0x0086_c6e0, fn_0086c6e0(e, Ptr::new(base + 0x60)));
    e.call(0x00aa_5460, &args![base + 0x50]);
    typed_call!(FAMILY, 0x0086_c6e0, fn_0086c6e0(e, Ptr::new(base + 0x28)));
    e.call(0x00aa_5460, &args![base + 0x18]);
}

// Typed from 0086cd80
pub fn fn_0086cd80(e: &mut Engine) {
    let object = e.global::<u32>(SHUTDOWN_OBJECT);
    if object != 0 && e.mem.u8(object + 4) == 0 {
        let object = e.global::<u32>(SHUTDOWN_OBJECT);
        if object != 0 {
            e.vcall(object, 0, &args![1u32]);
        }
    }
}

// Typed from 0086cdd0
/// Waits on the semaphore wrapper at +0x14 of the queue (`004424e0`).
pub fn fn_0086cdd0(e: &mut Engine, this: Ptr) {
    e.call(0x0044_24e0, &args![this.addr() + 0x14]);
}

// Typed from 0086cdf0
pub fn fn_0086cdf0(e: &mut Engine) {
    let object = e.global::<u32>(TASK_OBJECT);
    if object != 0 {
        typed_call!(FAMILY, 0x0086_c850, fn_0086c850(e, Ptr::new(object), 1));
    }
    e.set_global(TASK_OBJECT, 0u32);
}

fn audio_instance(e: &mut Engine) -> u32 {
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    )
}

// Typed from 0086ce40
/// Audio set-up of `Main`: `00aea020`, then six callbacks are registered on the object
/// `00453a70` returns, its slots 0xC and 4 are called, and `0082f830` runs.
pub fn fn_0086ce40(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ae_a020,
        crate::bs_audio::win_audio::fn_00aea020(e)
    );
    let audio = audio_instance(e);
    typed_call!(
        crate::forms::FAMILY,
        0x0050_f9c0,
        crate::forms::object::set_word_20(e, audio, 0x0082_d150)
    );
    let audio = audio_instance(e);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_37c0,
        crate::dispatch::refs::set_date(e, Ptr::new(audio), 0x0082_d280)
    );
    let audio = audio_instance(e);
    typed_call!(
        crate::forms::FAMILY,
        0x0061_cc40,
        crate::forms::records::set_tes_response_p_next(e, crate::word_as(audio), 0x005e_3630u32)
    );
    let audio = audio_instance(e);
    typed_call!(
        FAMILY,
        0x0086_cf00,
        fn_0086cf00(e, Ptr::new(audio), 0x0082_d400)
    );
    let audio = audio_instance(e);
    typed_call!(
        crate::animation::FAMILY,
        0x005f_4bb0,
        crate::animation::anim_group::set_parent_name(e, Ptr::new(audio), 0x0083_2c40)
    );
    let audio = audio_instance(e);
    typed_call!(
        crate::ai::FAMILY,
        0x008d_7dc0,
        crate::ai::records::low_process_set_item_being_used(
            e,
            crate::word_as(audio),
            engine_core::Ptr::new(0x0083_2c80)
        )
    );
    let audio = audio_instance(e);
    e.vcall(audio, 0xc, &args![0x0082_d740u32]);
    let audio = audio_instance(e);
    let word = e.mem.u32(this.addr() + 8);
    e.vcall(audio, 4, &args![word]);
    typed_call!(
        crate::audio::FAMILY,
        0x0082_f830,
        crate::audio::media::fallout_audio_media_startup(e)
    );
}

// Typed from 0086cf00
/// Stores `value` at +0x2C of the object.
pub fn fn_0086cf00(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr() + 0x2c, value);
}

// Typed from 0086cf20
/// `Main::InitTES` (Xbox PDB): builds the `TES` object and loads the game's data, logging each
/// step. `node` is the object that gets `00a5a040` and a 12-byte value built by `0043d410(0.0,
/// 0, 0)` handed to `00a59c60` (the call order of the original).
///
/// In order: the sky object and `00877730`; the helper object `007a1480` returns (given to the
/// sky object and replaced by slot 0xC of the object `0045bc00(helper, 0)` returns); the `TES`
/// object (0xC4 bytes) kept at `011dea10`; tree manager, tasklet threads; the ten file-name
/// holders are looked up and each file found is activated; the plugins list is read and when
/// neither gave a file `Fallout.esm` is activated; the player object (0xE50 bytes) is built and
/// its slot 0x128 is called with (0x14, 1); files, addon nodes and forms are loaded; the player
/// gets its object reference, a position, its angle and its slot 0x88, `008c26e0(0)` is called,
/// and a zero health is logged with the reference's file name. Finally the scripts are
/// initialised and the timer gets a setting between 1 and 199. The whole body is inside a scope
/// object. The SEH frame is not translated.
pub fn main_init_tes(e: &mut Engine, this: Ptr, node: u32) {
    e.with_stack(4, |e, scope| {
        init_tes_body(e, this.addr(), node, scope.addr())
    });
}

fn init_tes_body(e: &mut Engine, this: u32, node: u32, scope: u32) {
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4eb0,
        crate::scene::helpers::scope_enter(
            e,
            crate::word_as(scope),
            0xau32,
            1u8,
            0x0108_29c4u32,
            0xe4fu32
        )
    );
    scope_begin(e, scope, 0xa, 0xe51);
    let sky = typed_call!(
        crate::game_update::FAMILY,
        0x0046_dd00,
        crate::game_update::cell_frame::sky_instance(e)
    );
    e.set_global(SKY_OBJECT, sky);
    typed_call!(
        crate::main_unit::FAMILY,
        0x0087_7730,
        crate::main_unit::main_p2::main_init_sky(e)
    );
    let tes_argument = typed_call!(FAMILY, 0x0086_d470, fn_0086d470(e));
    let mut helper = typed_call!(
        crate::interface::FAMILY,
        0x007a_1480,
        crate::interface::map_menu_p2::fn_007a1480(e)
    );
    if helper != 0 {
        let sky = e.global::<u32>(SKY_OBJECT);
        let result = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_05a0,
            crate::cell_refs::methods::tes_query_offset_2(e, crate::word_as(sky))
        )
        .addr();
        typed_call!(
            crate::scene::FAMILY,
            0x00a8_9af0,
            crate::scene::helpers::nothing(e, crate::word_as(result), crate::word_as(helper))
        );
        let object = typed_call!(
            crate::multibound::FAMILY,
            0x0045_bc00,
            crate::multibound::getters::node_child(e, crate::word_as(helper), 0u32)
        );
        helper = if object != 0 {
            e.vcall(object, 0xc, &args![]).u32()
        } else {
            0
        };
    }
    log_message(e, 0x0108_2be8);
    let tes = allocate_and_construct(e, ALLOCATE_OBJECT, 0xc4, |e, block| {
        let sky = e.global::<u32>(SKY_OBJECT);
        let water_lod = e.global::<u32>(WATER_LOD_NODE);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_fb20,
            crate::cell_refs::tes_rest::tes_tes(
                e,
                crate::word_as(block),
                crate::word_as(0x0107_24e8u32),
                crate::word_as(tes_argument),
                crate::word_as(helper),
                crate::word_as(sky),
                crate::word_as(water_lod)
            )
        )
        .addr()
    });
    e.set_global(TES_OBJECT, tes);
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4f70,
        crate::scene::helpers::scope_restore(e, crate::word_as(scope))
    );
    let tes = e.global::<u32>(TES_OBJECT);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0c50,
        crate::cell_refs::reference_lifecycle::tes_construct(e, crate::word_as(tes))
    );
    log_message(e, 0x0108_2bcc);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_4870,
        crate::scene::tree_manager::create(e, 0u8)
    );
    log_message(e, 0x0108_2bac);
    let tasklets = typed_call!(
        crate::archives::FAMILY,
        0x00b0_0a00,
        crate::archives::tasklets::q_instance(e)
    );
    typed_call!(
        crate::archives::FAMILY,
        0x00b0_0df0,
        crate::archives::tasklets::signal_group(e, crate::word_as(tasklets))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0052_6e10,
        crate::dispatch::loaded_refs::collection_new(e)
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_0f20,
        crate::ai::run_00990f20::fn_00990f20(e)
    );
    scope_begin(e, scope, 0x19, 0xe85);
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(node))
    );
    e.with_stack(12, |e, value| {
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(value),
                crate::word_as(FLOAT_ZERO),
                0u8,
                0u8
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(node), crate::word_as(value))
        );
    });
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4f70,
        crate::scene::helpers::scope_restore(e, crate::word_as(scope))
    );

    let mut found_file = false;
    for holder in FILE_NAME_HOLDERS {
        if typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(holder))
        ) != 0
        {
            let text = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(holder))
            );
            if typed_call!(
                crate::crt::FAMILY,
                0x00ec_6130,
                crate::crt::string::strlen(e, crate::word_as(text))
            ) != 0
            {
                let text = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3df0,
                    crate::game_update::readers::setting_string(e, crate::word_as(holder))
                );
                let name = typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(text)); words text; unused 0u32);
                let handler = e.global::<u32>(DATA_HANDLER);
                let file = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0046_2f40,
                    crate::forms::record_values::tes_data_handler_get_list_file(
                        e,
                        crate::word_as(handler),
                        crate::word_as(name)
                    )
                ))
                .u32();
                if file != 0 {
                    typed_call!(crate::forms::FAMILY, 0x0047_1d00, crate::forms::components::tesfile_clear_flag_bit_4(e, crate::word_as(file), true); words file, 1u32);
                    found_file = true;
                }
            }
        }
    }
    let list_name = e.global::<u32>(PLUGINS_LIST_NAME);
    let list_file = typed_call!(FAMILY, 0x0086_d480, fn_0086d480(e));
    if (typed_call!(
        crate::main_unit::FAMILY,
        0x0087_2430,
        crate::main_unit::main_p2::fn_00872430(
            e,
            crate::word_as(this),
            crate::word_as(list_file),
            crate::word_as(list_name)
        )
    ) != 0)
    {
        found_file = true;
    }
    if !found_file {
        let handler = e.global::<u32>(DATA_HANDLER);
        let file = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_2f40,
            crate::forms::record_values::tes_data_handler_get_list_file(
                e,
                crate::word_as(handler),
                crate::word_as(0x0108_2ba0u32)
            )
        ))
        .u32();
        if file != 0 {
            typed_call!(crate::forms::FAMILY, 0x0047_1d00, crate::forms::components::tesfile_clear_flag_bit_4(e, crate::word_as(file), true); words file, 1u32);
        }
    }
    scope_begin(e, scope, 0x34, 0xecb);
    let player = allocate_and_construct(e, ALLOCATE_OBJECT, 0xe50, |e, block| {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0093_8180,
            crate::ai::player_character::player_character_construct(e, crate::word_as(block))
        )
        .addr()
    });
    e.set_global(PLAYER_OBJECT, player);
    let player = e.global::<u32>(PLAYER_OBJECT);
    e.vcall(player, 0x128, &args![0x14u32, 1u32]);
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4f70,
        crate::scene::helpers::scope_restore(e, crate::word_as(scope))
    );
    log_message(e, 0x0108_2b8c);
    let handler = e.global::<u32>(DATA_HANDLER);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_3070,
        crate::forms::data_handler::fn_00463070(e, crate::word_as(handler), crate::word_as(0u32))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_5880,
        crate::forms::component_queries::initialize_globals(e)
    );
    let tes = e.global::<u32>(TES_OBJECT);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_9f10,
        crate::cell_refs::tes_p2::tes_preload_addon_nodes(e, crate::word_as(tes))
    );
    let tes = e.global::<u32>(TES_OBJECT);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_a370,
        crate::cell_refs::tes_p2::fn_0045a370(e, crate::word_as(tes))
    );
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, 0x011c_7adcu32)
    );
    if e.mem.u8(setting) != 0 {
        let tes = e.global::<u32>(TES_OBJECT);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_a600,
            crate::cell_refs::tes_p2::fn_0045a600(e, crate::word_as(tes))
        );
    }
    let tes = e.global::<u32>(TES_OBJECT);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_a1e0,
        crate::cell_refs::tes_p2::tes_preload_forms(e, crate::word_as(tes))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_b3e0,
        crate::magic::effect_processing::bstempeffectsimpledecal_construct(e,)
    );
    log_message(e, 0x0108_2b74);
    scope_begin(e, scope, 0x34, 0xf00);
    let form = typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, 7u32)
    );
    // `__RTDynamicCast(object, 0, source type, target type, 0)`.
    let reference = e
        .call(
            0x00ec_43fb,
            &args![form, 0u32, 0x0118_3028u32, 0x0118_3a1cu32, 0u32],
        )
        .u32();
    let player = e.global::<u32>(PLAYER_OBJECT);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5690,
        crate::cell_refs::operations::tes_object_refr_set_object_reference(
            e,
            crate::word_as(player),
            crate::word_as(reference)
        )
    );
    let first_bits = e.global::<u32>(0x0101_8bfc);
    e.with_stack(12, |e, buffer| {
        let second_bits = e.global::<u32>(0x0101_8bfc);
        let position = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, buffer, first_bits, second_bits, FLOAT_ZERO)
        );
        let player = e.global::<u32>(PLAYER_OBJECT);
        e.vcall(player, 0x2a8, &args![position]);
    });
    let player = e.global::<u32>(PLAYER_OBJECT);
    // TESObjectREFR::SetAngleOnReference (Xbox PDB)
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0086_d490,
        crate::cell_refs::lifecycle::tes_object_refr_set_angle_on_reference(
            e,
            crate::word_as(player),
            engine_core::Ptr::new(0x011f_426c)
        )
    );
    let player = e.global::<u32>(PLAYER_OBJECT);
    e.vcall(player, 0x88, &args![]);
    let player = e.global::<u32>(PLAYER_OBJECT);
    typed_call!(
        crate::ai::FAMILY,
        0x008c_26e0,
        crate::ai::actor_magic::cast_permanent_magic(e, crate::word_as(player), false)
    );
    let player = e.global::<u32>(PLAYER_OBJECT);
    let health = e.vcall(player + 0xa4, 8, &args![0x10u32]).u32();
    if health == 0 {
        let reference_file = typed_call!(
            crate::forms::FAMILY,
            0x0048_4e60,
            crate::forms::tesform::get_file(e, crate::word_as(reference), crate::word_as(0u32))
        );
        let file_name = typed_call!(
            crate::scene::FAMILY,
            0x0089_1170,
            crate::scene::frame::member_at_20(e, crate::word_as(reference_file))
        );
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words 0x0108_2b30u32, file_name);
    }
    log_message(e, 0x0108_2b14);
    let handler = e.global::<u32>(DATA_HANDLER);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_5040,
        crate::forms::record_values::tesdatahandler_invoke_list_getter_6377_e0(
            e,
            crate::word_as(handler)
        )
    );
    let setting = 0x011d_ee60u32;
    if engine_core::abi::RetVal::into_ret(typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_03f0,
        crate::cell_refs::methods::tes_query_setting_value_address_int(e, crate::word_as(setting))
    ))
    .i32()
        > 0
        && engine_core::abi::RetVal::into_ret(typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_03f0,
            crate::cell_refs::methods::tes_query_setting_value_address_int(
                e,
                crate::word_as(setting)
            )
        ))
        .i32()
            < 200
    {
        let value = typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, crate::word_as(setting))
        );
        let value = e.mem.u32(value);
        typed_call!(FAMILY, 0x0086_d4c0, fn_0086d4c0(e, Ptr::new(TIMER), value));
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4ee0,
        crate::scene::helpers::scope_leave(e, crate::word_as(scope))
    );
}

// Typed from 0086d470
pub fn fn_0086d470(e: &mut Engine) -> u32 {
    e.global::<u32>(OBJECT_LOD_ROOT_NODE)
}

// Typed from 0086d480
/// Returns the address `01202e98`, a fixed object of the data section.
pub fn fn_0086d480(_e: &mut Engine) -> u32 {
    0x0120_2e98
}

// Typed from 0086d4c0
pub fn fn_0086d4c0(e: &mut Engine, this: Ptr, count: u32) {
    let value: f64 = if count != 0 {
        let per_second: f64 = e.global(MILLISECONDS_PER_SECOND);
        (x87_step(per_second) / f64::from(count)).value()
    } else {
        0.0
    };
    e.mem.set_f32(this.addr() + 4, to_float(value));
}

// Typed from 0086d500
/// Checks the renderer start-up: `004da670(this[8], this[0xC])`; when it answers 0 a Windows
/// message box titled "Fallout" says "Failed to initialize renderer." followed by the text
/// `0086d580` returns, and the process ends. The stack-cookie check is not translated.
pub fn fn_0086d500(e: &mut Engine, this: Ptr) {
    let first = e.mem.u32(this.addr() + 8);
    let second = e.mem.u32(this.addr() + 0xc);
    if e.call(0x004d_a670, &args![first, second]).u32() == 0 {
        let detail = typed_call!(
            crate::dispatch::FAMILY,
            0x0086_d580,
            crate::dispatch::lifecycle::get_object(e)
        );
        e.with_stack(0x204, |e, message| {
            // `sprintf(message, "Failed to initialize renderer.\n%s", detail)`
            e.call(0x00ec_623a, &args![message, 0x0108_2c04u32, detail]);
            e.call(API_MESSAGE_BOX, &args![0u32, message, 0x0108_2bfcu32, 0u32]);
        });
        e.call(API_EXIT_PROCESS, &args![0u32]);
    }
}

// Typed from 0086d590
/// `Main::InitSceneGraph` (Xbox PDB): builds the world's scene graph (see the translation's
/// notes for the full order of the nodes, holders and settings). Everything is inside a scope
/// object; the SEH frame is not translated.
pub fn main_init_scene_graph(e: &mut Engine, this: Ptr) {
    e.with_stack(4, |e, scope| {
        init_scene_graph_body(e, this.addr(), scope.addr())
    });
}

/// A plain node of 0xAC bytes (`00a5ecb0(0)`), or 0.
fn new_plain_node(e: &mut Engine) -> u32 {
    allocate_and_construct(e, ALLOCATE_SCENE_OBJECT, 0xac, |e, block| {
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_ecb0,
            crate::scene::node::node_new(e, crate::word_as(block), 0u32)
        )
        .addr()
    })
}

/// Marks a node (`00546780(1)` and `005467c0(1)`).
fn mark_node(e: &mut Engine, node: u32) {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_6780,
        crate::cell_refs::reference_queries::tesobjectcell_invoke_node_set_flag_bits(
            e,
            crate::word_as(node),
            crate::word_as(1u32)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0054_67c0,
        crate::dispatch::forward::tesobjectcell_forward_node_set_flag_bits(
            e,
            crate::word_as(node),
            true
        )
    );
}

/// Attaches `child` as child number `slot` of the node `parent` (slot 0xF8 of its vtable).
fn set_child(e: &mut Engine, parent: u32, slot: u32, child: u32) {
    e.vcall(parent, 0xf8, &args![slot, child]);
}

/// Attaches `child` to the node `parent` (slot 0xDC of its vtable, with 1).
fn attach_child(e: &mut Engine, parent: u32, child: u32) {
    e.vcall(parent, 0xdc, &args![child, 1u32]);
}

/// Updates the object held by `holder` (`00a5a040`) and hands it a 12-byte value built by
/// `0043d410(0.0, 0, 0)` (`00a59c60`).
fn update_held_object(e: &mut Engine, holder: u32) {
    let held = pointer_get(e, holder);
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(held))
    );
    e.with_stack(12, |e, value| {
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(value),
                crate::word_as(FLOAT_ZERO),
                0u8,
                0u8
            )
        );
        let held = pointer_get(e, holder);
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(held), crate::word_as(value))
        );
    });
}

fn init_scene_graph_body(e: &mut Engine, this: u32, scope: u32) {
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4eb0,
        crate::scene::helpers::scope_enter(
            e,
            crate::word_as(scope),
            0x19u32,
            1u8,
            0x0108_29c4u32,
            0xf4cu32
        )
    );
    let graph = allocate_and_construct(e, ALLOCATE_SCENE_OBJECT, 0xc0, |e, block| {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0087_8610,
            crate::dispatch::misc_018::scene_graph_construct(
                e,
                crate::word_as(block),
                0x0108_2c9cu32,
                0u8,
                0u32
            )
        )
        .addr()
    });
    pointer_set(e, SCENE_GRAPH_HOLDER, graph);
    let root = allocate_and_construct(e, ALLOCATE_SCENE_OBJECT, 0x200, |e, block| {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b5_e0f0,
            crate::shader::shadow_rooms::construct(e, crate::word_as(block))
        )
        .addr()
    });
    let shader_path = typed_call!(
        crate::forms::FAMILY,
        0x004b_c3f0,
        crate::forms::methods::read_global_global_pointer_slot(e)
    );
    typed_call!(FAMILY, 0x0086_e520, fn_0086e520(e, shader_path));
    typed_call!(FAMILY, 0x0086_e4e0, fn_0086e4e0(e, 0x0108_2c8c));
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b5_7420,
        crate::shader::manager::initialize(e)
    );
    let held = pointer_get(e, SCENE_GRAPH_HOLDER);
    let held = typed_call!(
        crate::multibound::FAMILY,
        0x0066_29f0,
        crate::multibound::getters::multibound_of(e, crate::word_as(held))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0071_2e60,
        crate::scene::frame::set_viewport(
            e,
            crate::word_as(held),
            engine_core::Ptr::new(0x011a_d840)
        )
    );
    engine_core::typed_call!(crate::shader::FAMILY, 0x0070_b760, crate::shader::manager::set_shadow_node(e, crate::word_as(root), crate::word_as(0u32)); words root, 0u32);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b4_f2f0,
        crate::shader::manager::store_shadow_node(e, 0, crate::word_as(root))
    );
    for offset in [0x88u32, 0x8c, 0x90, 0x94] {
        let held = pointer_get(e, this + offset);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_1020,
            crate::cell_refs::fields::bgsdecalmanager_write_u32_at_194(
                e,
                crate::word_as(held),
                crate::word_as(root)
            )
        );
    }
    let value = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 1u32)
    );
    let held = pointer_get(e, this + 0x98);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_1020,
        crate::cell_refs::fields::bgsdecalmanager_write_u32_at_194(
            e,
            crate::word_as(held),
            crate::word_as(value)
        )
    );
    typed_call!(FAMILY, 0x0086_e500, fn_0086e500(e, 0));
    typed_call!(FAMILY, 0x0086_e510, fn_0086e510(e, 0));

    // The flag word handed to 004bc3d0: one bit per byte setting that equals 1.
    let mut flags = u32::from(typed_call!(FAMILY, 0x0086_e540, fn_0086e540(e)) == 1);
    flags |= if typed_call!(FAMILY, 0x0086_e560, fn_0086e560(e)) == 1 {
        2
    } else {
        0
    };
    flags |= if typed_call!(
        crate::main_unit::FAMILY,
        0x0086_e5a0,
        crate::main_unit::unit::fn_0086e5a0(e)
    ) == 1
    {
        4
    } else {
        0
    };
    flags |= if typed_call!(FAMILY, 0x0086_e580, fn_0086e580(e)) == 1 {
        8
    } else {
        0
    };
    flags |= 0x10;
    let extra = if (typed_call!(
        crate::forms::FAMILY,
        0x004b_c400,
        crate::forms::methods::query_setting_value_byte(e)
    ) != 0)
        && typed_call!(crate::cell_refs::FAMILY, 0x004d_c060, crate::cell_refs::methods::renderer_get_value_when_set(e, 0u8); words 0u32)
            >= 2
    {
        0x20
    } else {
        0
    };
    flags |= extra;
    typed_call!(
        crate::forms::FAMILY,
        0x004b_c3d0,
        crate::forms::fields::write_global_u32_1(e, crate::word_as(flags))
    );
    let mut state = if typed_call!(
        crate::main_unit::FAMILY,
        0x0086_e5c0,
        crate::main_unit::unit::fn_0086e5c0(e)
    ) != 0
    {
        8
    } else {
        0
    };
    state |= if typed_call!(
        crate::main_unit::FAMILY,
        0x0086_e5e0,
        crate::main_unit::unit::fn_0086e5e0(e)
    ) != 0
    {
        2
    } else {
        0
    };
    e.set_global(0x011a_d82c, state);
    typed_call!(FAMILY, 0x0086_e4d0, fn_0086e4d0(e, 0x0056_4360));
    e.set_global(0x011f_d870, FLOAT_ZERO);

    let held = pointer_get(e, SCENE_GRAPH_HOLDER);
    let held = typed_call!(
        crate::multibound::FAMILY,
        0x0066_29f0,
        crate::multibound::getters::multibound_of(e, crate::word_as(held))
    );
    pointer_set(e, 0x011f_95d8, held);
    let graph = pointer_get(e, SCENE_GRAPH_HOLDER);
    attach_child(e, graph, root);

    // Fog.
    let fog = allocate_and_construct(e, ALLOCATE_SCENE_OBJECT, 0x64, |e, block| {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00bb_8180,
            crate::shader::fog_property::construct(e, crate::word_as(block))
        )
        .addr()
    });
    pointer_set(e, FOG_HOLDER, fog);
    let held = pointer_get(e, FOG_HOLDER);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0049_ed90,
        crate::dispatch::forward::bgsautowater_forward(e, crate::word_as(held), 1u8)
    );
    let held = pointer_get(e, FOG_HOLDER);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bb_8140,
        crate::shader::tile_clone::scale_depth(e, crate::word_as(held), crate::word_as(FLOAT_ONE))
    );
    let held = pointer_get(e, FOG_HOLDER);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b5_5540,
        crate::shader::manager::set_fog_property(e, 0, crate::word_as(held))
    );

    // The "Sky" node.
    let node = allocate_and_construct(e, ALLOCATE_SCENE_OBJECT, 0xb4, |e, block| {
        typed_call!(
            crate::multibound::FAMILY,
            0x00c4_6970,
            crate::multibound::node::construct(e, crate::word_as(block))
        )
        .addr()
    });
    pointer_set(e, SKY_NODE_HOLDER, node);
    let held = pointer_get(e, SKY_NODE_HOLDER);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_68d0,
        crate::cell_refs::fields::tesobjectcell_write_u32_at_b0(e, crate::word_as(held), 1u32)
    );
    let held = pointer_get(e, SKY_NODE_HOLDER);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0054_67c0,
        crate::dispatch::forward::tesobjectcell_forward_node_set_flag_bits(
            e,
            crate::word_as(held),
            true
        )
    );
    name_object(e, 0x0108_2c88, |e| pointer_get(e, SKY_NODE_HOLDER));
    let held = pointer_get(e, SKY_NODE_HOLDER);
    set_child(e, root, 0, held);

    // The "Weather" node.
    let node = new_plain_node(e);
    pointer_set(e, WEATHER_NODE_HOLDER, node);
    let held = pointer_get(e, WEATHER_NODE_HOLDER);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_6780,
        crate::cell_refs::reference_queries::tesobjectcell_invoke_node_set_flag_bits(
            e,
            crate::word_as(held),
            crate::word_as(1u32)
        )
    );
    let held = pointer_get(e, WEATHER_NODE_HOLDER);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0054_67c0,
        crate::dispatch::forward::tesobjectcell_forward_node_set_flag_bits(
            e,
            crate::word_as(held),
            true
        )
    );
    name_object(e, 0x0101_fe78, |e| pointer_get(e, WEATHER_NODE_HOLDER));
    let held = pointer_get(e, WEATHER_NODE_HOLDER);
    set_child(e, root, 1, held);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c5c0,
        crate::cell_refs::components::renderer_invoke_menu_scene_graph(e)
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c650,
        crate::cell_refs::components::renderer_invoke_menu_3d_scene_graph(e)
    );

    // The LOD nodes.
    let lod_root = allocate_and_construct(e, ALLOCATE_SCENE_OBJECT, 0xb8, |e, block| {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00bc_2980,
            crate::shader::culling_node::construct(e, crate::word_as(block))
        )
        .addr()
    });
    e.set_global(LOD_ROOT_NODE, lod_root);
    name_object(e, 0x0108_2c80, |e| e.global::<u32>(LOD_ROOT_NODE));
    let lod_root = e.global::<u32>(LOD_ROOT_NODE);
    set_child(e, root, 2, lod_root);

    let land_lod = new_plain_node(e);
    mark_node(e, land_lod);
    name_object(e, 0x0108_2c78, |_| land_lod);
    let lod_root = e.global::<u32>(LOD_ROOT_NODE);
    attach_child(e, lod_root, land_lod);
    // The float the object `00403e20(011dedc8)` points at.
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, 0x011d_edc8u32)
    );
    let value = e.mem.u32(setting);
    e.set_global(0x011a_d808, value);

    let distant_lod = new_plain_node(e);
    mark_node(e, distant_lod);
    name_object(e, 0x0108_2c68, |_| distant_lod);
    let lod_root = e.global::<u32>(LOD_ROOT_NODE);
    attach_child(e, lod_root, distant_lod);

    let water_lod = new_plain_node(e);
    e.set_global(WATER_LOD_NODE, water_lod);
    let water_lod = e.global::<u32>(WATER_LOD_NODE);
    mark_node(e, water_lod);
    name_object(e, 0x0108_2c5c, |e| e.global::<u32>(WATER_LOD_NODE));
    let water_lod = e.global::<u32>(WATER_LOD_NODE);
    let lod_root = e.global::<u32>(LOD_ROOT_NODE);
    attach_child(e, lod_root, water_lod);

    let trees = new_plain_node(e);
    mark_node(e, trees);
    name_object(e, 0x0108_2c50, |_| trees);
    // The "LOD Trees" node is attached to the "DistantRefLOD" node, the last one held in the
    // local the game reuses for the LOD children.
    attach_child(e, distant_lod, trees);
    typed_call!(
        crate::main_unit::FAMILY,
        0x0086_e620,
        crate::main_unit::unit::fn_0086e620(e, crate::word_as(trees))
    );
    typed_call!(
        crate::main_unit::FAMILY,
        0x0086_e630,
        crate::main_unit::unit::fn_0086e630(e, crate::word_as(trees))
    );

    let object_lod_root = new_plain_node(e);
    e.set_global(OBJECT_LOD_ROOT_NODE, object_lod_root);
    mark_node(e, object_lod_root);
    name_object(e, 0x0108_2c40, |e| e.global::<u32>(OBJECT_LOD_ROOT_NODE));
    let object_lod_root = e.global::<u32>(OBJECT_LOD_ROOT_NODE);
    set_child(e, root, 3, object_lod_root);

    // Master particle systems.
    let particles = allocate_and_construct(e, ALLOCATE_SCENE_OBJECT, 0xb8, |e, block| {
        engine_core::typed_call!(
            crate::particles::FAMILY,
            0x00c5_03d0,
            crate::particles::manager::construct(e, engine_core::Ptr::new(block))
        )
        .addr()
    });
    pointer_set(e, PARTICLE_SYSTEMS_HOLDER, particles);
    name_object(e, 0x0108_2c28, |e| pointer_get(e, PARTICLE_SYSTEMS_HOLDER));
    let held = pointer_get(e, PARTICLE_SYSTEMS_HOLDER);
    set_child(e, root, 5, held);

    // Place and update the root.
    let limit_bits = e.global::<u32>(0x0101_e704);
    let held = pointer_get(e, SCENE_GRAPH_HOLDER);
    let held = typed_call!(
        crate::game_update::FAMILY,
        0x0055_8310,
        crate::game_update::readers::first_child(e, crate::word_as(held))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_c1f0,
        crate::forms::run_004baf10::fn_004bc1f0(
            e,
            crate::word_as(held),
            crate::word_as(FLOAT_ZERO),
            crate::word_as(FLOAT_ZERO),
            crate::word_as(limit_bits)
        )
    );
    update_held_object(e, SCENE_GRAPH_HOLDER);
    let accumulator = typed_call!(
        crate::render::FAMILY,
        0x00b4_f5c0,
        crate::render::passes::shader_accumulator(e)
    );
    let renderer = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    typed_call!(
        crate::scene::FAMILY,
        0x004d_c540,
        crate::scene::frame::assign_at_8(e, crate::word_as(renderer), crate::word_as(accumulator))
    );
    let flag = typed_call!(FAMILY, 0x0086_e600, fn_0086e600(e));
    e.set_global(SCENE_FLAG_BYTE, flag);

    // The screen quad.
    if pointer_get(e, SCREEN_ELEMENT_HOLDER) == 0 {
        let outer = allocate_and_construct(e, ALLOCATE_SCENE_OBJECT, 0xc4, |e, block| {
            let data = allocate_and_construct(e, ALLOCATE_SCENE_OBJECT, 0x70, |e, data_block| {
                typed_call!(
                    crate::nimain::FAMILY,
                    0x00a8_81e0,
                    crate::nimain::screen_elements_data::construct(
                        e,
                        Ptr::new(data_block),
                        0,
                        0,
                        1,
                        1,
                        1,
                        4,
                        1,
                        2,
                        1
                    )
                )
                .addr()
            });
            typed_call!(
                crate::nimain::FAMILY,
                0x00a8_7810,
                crate::nimain::screen_elements::construct(e, Ptr::new(block), Ptr::new(data))
            )
            .addr()
        });
        pointer_set(e, SCREEN_ELEMENT_HOLDER, outer);
        let held = pointer_get(e, SCREEN_ELEMENT_HOLDER);
        typed_call!(FAMILY, 0x0086_e3f0, fn_0086e3f0(e, Ptr::new(held), 4, 0, 0));
        let held = pointer_get(e, SCREEN_ELEMENT_HOLDER);
        typed_call!(
            FAMILY,
            0x0086_e420,
            fn_0086e420(
                e,
                Ptr::new(held),
                0,
                f32::from_bits(FLOAT_ZERO),
                f32::from_bits(FLOAT_ZERO),
                f32::from_bits(FLOAT_ONE),
                f32::from_bits(FLOAT_ONE),
            )
        );
        let held = pointer_get(e, SCREEN_ELEMENT_HOLDER);
        typed_call!(FAMILY, 0x0086_e4b0, fn_0086e4b0(e, Ptr::new(held)));
        let held = pointer_get(e, SCREEN_ELEMENT_HOLDER);
        typed_call!(
            FAMILY,
            0x0086_e460,
            fn_0086e460(
                e,
                Ptr::new(held),
                0,
                0,
                f32::from_bits(FLOAT_ZERO),
                f32::from_bits(FLOAT_ZERO),
                f32::from_bits(FLOAT_ONE),
                f32::from_bits(FLOAT_ONE),
            )
        );
        let material = allocate_and_construct(e, ALLOCATE_SCENE_OBJECT, 0x4c, |e, block| {
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_5650, crate::nimain::material_property::construct(e, crate::word_as(block)); registers block).u32()
        });
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_c450,
            crate::forms::run_004bc3d0::fn_004bc450(
                e,
                crate::word_as(material),
                crate::word_as(0x011a_9b7cu32)
            )
        );
        let held = pointer_get(e, SCREEN_ELEMENT_HOLDER);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9410,
            crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
                e,
                crate::word_as(held),
                crate::word_as(material)
            )
        );
        let texturing = allocate_and_construct(e, ALLOCATE_SCENE_OBJECT, 0x30, |e, block| {
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_aa40, crate::nimain::texturing_property::construct(e, crate::word_as(block)); registers block).u32()
        });
        let held = pointer_get(e, SCREEN_TEXTURE_HOLDER);
        let texture = typed_call!(
            crate::scene::FAMILY,
            0x004b_c320,
            crate::scene::helpers::rendered_texture(e, crate::word_as(held), 0u32)
        );
        typed_call!(
            crate::scripts::FAMILY,
            0x005b_8fc0,
            crate::scripts::streams::set_base_map_texture(
                e,
                crate::word_as(texturing),
                crate::word_as(texture)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_aeb0,
            crate::forms::actor_forms::tesnpc_update_operator_new(
                e,
                crate::word_as(texturing),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::forms::FAMILY,
            0x004f_3200,
            crate::forms::region::set_base_clamp_mode(e, crate::word_as(texturing), 0u32)
        );
        let held = pointer_get(e, SCREEN_ELEMENT_HOLDER);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9410,
            crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
                e,
                crate::word_as(held),
                crate::word_as(texturing)
            )
        );
        update_held_object(e, SCREEN_ELEMENT_HOLDER);
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_cf00,
        crate::cell_refs::reference_queries::tes_terrain_lod_manager_init_grass(e)
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4ee0,
        crate::scene::helpers::scope_leave(e, crate::word_as(scope))
    );
}

// Typed from 0086e3f0
/// Forwards to `00a87ae0` on the object `005495f0` (the pointer held at +0xB8) returns, with
/// the same three arguments. Returns what it returns.
pub fn fn_0086e3f0(e: &mut Engine, this: Ptr, first: u16, second: u16, third: u32) -> u32 {
    let data = typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_95f0,
        crate::cell_refs::methods::tesobjectcell_address_of_offset_2(e, crate::word_as(this))
    )
    .addr();
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_7ae0,
        crate::nimain::screen_elements_data::insert(
            e,
            Ptr::new(data),
            u32::from(first),
            u32::from(second),
            third
        )
    )
}

// Typed from 0086e420
/// Forwards to `00a88020` on the object `005495f0` returns, with the same five arguments (an
/// index and four floats). Returns what it returns.
pub fn fn_0086e420(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    first: f32,
    second: f32,
    third: f32,
    fourth: f32,
) -> u32 {
    let data = typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_95f0,
        crate::cell_refs::methods::tesobjectcell_address_of_offset_2(e, crate::word_as(this))
    )
    .addr();
    u32::from(typed_call!(
        crate::nimain::FAMILY,
        0x00a8_8020,
        crate::nimain::screen_elements_data::set_rectangle(
            e,
            Ptr::new(data),
            i32::from_ne_bytes(index.to_ne_bytes()),
            first,
            second,
            third,
            fourth
        )
    ))
}

// Typed from 0086e460
/// Forwards to `00a88130` on the object `005495f0` returns, with the same six arguments (an
/// index, a 16-bit value and four floats). Returns what it returns.
#[allow(clippy::too_many_arguments)]
pub fn fn_0086e460(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    set: u16,
    first: f32,
    second: f32,
    third: f32,
    fourth: f32,
) -> u32 {
    let data = typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_95f0,
        crate::cell_refs::methods::tesobjectcell_address_of_offset_2(e, crate::word_as(this))
    )
    .addr();
    u32::from(typed_call!(
        crate::nimain::FAMILY,
        0x00a8_8130,
        crate::nimain::screen_elements_data::set_textures(
            e,
            Ptr::new(data),
            i32::from_ne_bytes(index.to_ne_bytes()),
            u32::from(set),
            first,
            second,
            third,
            fourth
        )
    ))
}

// Typed from 0086e4b0
/// Forwards to `00a87900` on the object `005495f0` returns.
pub fn fn_0086e4b0(e: &mut Engine, this: Ptr) {
    let data = typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_95f0,
        crate::cell_refs::methods::tesobjectcell_address_of_offset_2(e, crate::word_as(this))
    )
    .addr();
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_7900,
        crate::nimain::screen_elements_data::update_bound(e, Ptr::new(data))
    );
}

// Typed from 0086e4d0
/// Stores a word in the global at `011f91ec`.
pub fn fn_0086e4d0(e: &mut Engine, value: u32) {
    e.set_global(0x011f_91ec, value);
}

// Typed from 0086e4e0
pub fn fn_0086e4e0(e: &mut Engine, text: u32) {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            engine_core::Ptr::new(0x011f_9308),
            0x104u32,
            crate::word_as(text)
        )
    );
}

// Typed from 0086e500
/// Stores a byte in the global at `011f91de`.
pub fn fn_0086e500(e: &mut Engine, value: u8) {
    e.set_global(0x011f_91de, value);
}

// Typed from 0086e510
/// Stores a byte in the global at `011f91dd`.
pub fn fn_0086e510(e: &mut Engine, value: u8) {
    e.set_global(0x011f_91dd, value);
}

// Typed from 0086e520
/// Makes the holder at `011f9508` hold `value` (`0066b0d0`).
pub fn fn_0086e520(e: &mut Engine, value: u32) {
    pointer_set(e, 0x011f_9508, value);
}

// Typed from 0086e540
/// Returns the byte setting at `011c7154`.
pub fn fn_0086e540(e: &mut Engine) -> u8 {
    low8(setting_byte(e, 0x011c_7154))
}

// Typed from 0086e560
/// Returns the byte setting at `011c7544`.
pub fn fn_0086e560(e: &mut Engine) -> u8 {
    low8(setting_byte(e, 0x011c_7544))
}

// Typed from 0086e580
/// Returns the byte setting at `011c712c`.
pub fn fn_0086e580(e: &mut Engine) -> u8 {
    low8(setting_byte(e, 0x011c_712c))
}

// Typed from 0086e5a0
/// Returns the byte setting at `011c7180`.
pub fn fn_0086e5a0(e: &mut Engine) -> u8 {
    low8(setting_byte(e, 0x011c_7180))
}

// Typed from 0086e5c0
/// Returns the byte setting at `011c7368`.
pub fn fn_0086e5c0(e: &mut Engine) -> u8 {
    low8(setting_byte(e, 0x011c_7368))
}

// Typed from 0086e5e0
/// Returns the byte setting at `011c7380`.
pub fn fn_0086e5e0(e: &mut Engine) -> u8 {
    low8(setting_byte(e, 0x011c_7380))
}

// Typed from 0086e600
/// Returns the byte setting at `011c7550`.
pub fn fn_0086e600(e: &mut Engine) -> u8 {
    low8(setting_byte(e, 0x011c_7550))
}

// Typed from 0086e620
/// Stores a word in the global at `011f9644`.
pub fn fn_0086e620(e: &mut Engine, value: u32) {
    e.set_global(0x011f_9644, value);
}

// Typed from 0086e630
/// Makes the holder at `011d86bc` hold `value` (`0066b0d0`).
pub fn fn_0086e630(e: &mut Engine, value: u32) {
    pointer_set(e, 0x011d_86bc, value);
}

// Typed from 0086e650
pub fn fn_0086e650(e: &mut Engine, this: Ptr) {
    // A frame starts (`NV_STAGE_TIME`; before the join, so a wait there counts in the frame it holds up).
    engine_core::stage_time::point(engine_core::stage_time::Point::Idle);
    engine_core::draw_thread::idle(e);
    let frame_budget = e.global::<u32>(0x011a_3010);
    typed_call!(
        FAMILY,
        0x0086_a830,
        fn_0086a830(e, this.addr(), frame_budget)
    );
    // Alt+Tab: skip the whole update.
    if key_is_down(e, 9) && key_is_down(e, 0x12) {
        return;
    }
    let system = typed_call!(
        crate::crt::FAMILY,
        0x00af_2640,
        crate::crt::platform::system_utility(e)
    )
    .addr();
    e.vcall(system, 0x0c, &args![]);

    refresh_interface_flags(e);
    // A rendered menu other than the Pipboy is up.
    let other_menu = if typed_call!(
        crate::interface::FAMILY,
        0x0070_7ad0,
        crate::interface::interface_cpp_p2::interface_get_current_rendered_menu(e)
    ) != 0
    {
        let menu = typed_call!(
            crate::interface::FAMILY,
            0x0070_7ad0,
            crate::interface::interface_cpp_p2::interface_get_current_rendered_menu(e)
        );
        let pipboy = typed_call!(
            crate::interface::FAMILY,
            0x0070_5990,
            crate::interface::interface_cpp::interface_get_pipboy(e)
        );
        menu != pipboy
    } else {
        false
    };
    let object = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    let kind = typed_call!(
        crate::extra_data::FAMILY,
        0x0042_4940,
        crate::extra_data::classes::byte_at_c(e, crate::word_as(object))
    ) as i8;
    if kind == 3 && !other_menu {
        typed_call!(
            crate::main_unit::FAMILY,
            0x0087_82b0,
            crate::main_unit::misc_018::fn_008782b0(e)
        );
    }
    typed_call!(
        crate::game_update::FAMILY,
        0x0086_f940,
        crate::game_update::frame::update_player(e, crate::word_as(this))
    );
    let helper = typed_call!(
        crate::main_unit::FAMILY,
        0x006f_f580,
        super::unplaced_a_012::steam_get_singleton(e)
    );
    typed_call!(
        crate::main_unit::FAMILY,
        0x006f_f860,
        super::unplaced_a_012::steam_run_callbacks(e, helper)
    );
    let running = !byte_flag(e, IN_MENU_FLAG) && !main_flag(e, this, MAIN_FREEZE_TIME);
    typed_call!(
        crate::game_update::FAMILY,
        0x0086_fd90,
        crate::game_update::image_space::update_image_space(
            e,
            crate::word_as(this),
            crate::word_as(u32::from(running))
        )
    );

    refresh_interface_flags(e);
    if byte_flag(e, 0x011d_eefc) {
        // `Pathing::ProfilePathing(process, value of virtual +0x1f4, 2, 100)` (cdecl).
        let player = e.global::<u32>(PLAYER_OBJECT);
        let value = e.vcall(player, 0x1f4, &args![]).u32();
        let process = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x006d_a7c0,
            crate::pathing::pathfind::profile_pathing(
                e,
                crate::word_as(process),
                crate::word_as(value),
                2u32,
                100u32
            )
        );
    }
    let saves = e.global::<u32>(0x011d_e134);
    typed_call!(
        crate::save::FAMILY,
        0x0085_1d90,
        crate::save::manager_ops::bgssaveloadmanager_update_queued_saves(e, crate::word_as(saves))
    );
    typed_call!(FAMILY, 0x0086_ef30, fn_0086ef30(e));
    typed_call!(FAMILY, 0x0086_ef90, fn_0086ef90(e));
    typed_call!(FAMILY, 0x0086_f190, fn_0086f190(e, this));
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x004e_1610,
        crate::forms::methods::initialize_globals_2(e)
    );
    let frames = e.global::<u32>(FRAME_COUNTER);
    e.set_global(FRAME_COUNTER, frames.wrapping_add(1));
    e.set_global(0x011d_f674, 0u32);
    if !byte_flag(e, IN_MENU_FLAG) {
        typed_call!(FAMILY, 0x0086_ef40, fn_0086ef40(e));
    }
    typed_call!(FAMILY, 0x0086_f260, fn_0086f260(e, this));
    typed_call!(FAMILY, 0x0086_f390, main_on_idle_poll_controls(e, this));
    let input = e.global::<u32>(0x0120_2d98);
    e.call(0x00c3_dbf0, &args![input]);
    if typed_call!(FAMILY, 0x0086_efa0, fn_0086efa0(e)) == 0 {
        if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0070_edf0, crate::dispatch::xui::xui_up(e); registers).u8() != 0 {
            typed_call!(
                crate::interface::FAMILY,
                0x0078_cfc0,
                crate::interface::operations::loading_menu_suspend_background_thread(e)
            );
        } else if u8::from(typed_call!(
            crate::interface::FAMILY,
            0x0070_5ea0,
            crate::interface::interface_cpp_p2::interface_is_in_game_loading_menu_open(e)
        )) != 0
        {
            let tes = e.global::<u32>(TES_OBJECT);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_7d70,
                crate::cell_refs::tes_p2::fn_00457d70(
                    e,
                    crate::word_as(tes),
                    0u8,
                    engine_core::Ptr::new(0),
                    0u8
                )
            );
        }
    }
    typed_call!(FAMILY, 0x0086_efe0, fn_0086efe0(e, this));
    let menu = u32::from(byte_flag(e, IN_MENU_FLAG));
    let scene_data = typed_call!(
        crate::forms::FAMILY,
        0x0052_4c90,
        crate::forms::methods::tesobjectweap_read_global(e)
    );
    let manager = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0ea0,
        crate::cell_refs::fields::bgsdecalmanager_read_texture_manager(e)
    );
    engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_dd00, crate::shader::texture_lists::trim(e, crate::word_as(manager), crate::word_as(scene_data), crate::word_as(menu)); words manager, scene_data, menu);
    typed_call!(
        FAMILY,
        0x0086_f450,
        main_on_idle_handle_menu_background(e, this)
    );
    let fader = e.global::<u32>(FADER_MANAGER);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_11d0,
        crate::interface::faders::update(e, engine_core::Ptr::new(fader), 1)
    );
    if !byte_flag(e, IN_MENU_FLAG) && !main_flag(e, this, MAIN_FREEZE_TIME) {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004e_0110,
            crate::scene::unplaced_a_004::splatter_update_frame(e)
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004d_e600,
            crate::forms::run_004de420::fn_004de600(e)
        );
    }
    if typed_call!(
        crate::magic::FAMILY,
        0x0068_3a60,
        crate::magic::fields::bstempeffectgeometrydecal_read_global_u32(e)
    ) != 0
    {
        typed_call!(
            crate::geometry::FAMILY,
            0x00a8_1a20,
            crate::geometry::nimain_lifecycle::start_interface_object(e)
        );
    }
    if !byte_flag(e, IN_MENU_FLAG) && !main_flag(e, this, MAIN_FREEZE_TIME) {
        let tes = e.global::<u32>(TES_OBJECT);
        if u8::from(typed_call!(
            crate::game_update::FAMILY,
            0x0045_1530,
            crate::game_update::frame::tes_running_cell_tests(e, crate::word_as(tes))
        )) != 0
            && typed_call!(FAMILY, 0x0086_ef70, fn_0086ef70(e, Ptr::new(tes))) == 0
        {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_56d0,
                crate::cell_refs::tes::tes_test_all_cells(
                    e,
                    crate::word_as(tes),
                    crate::word_as(0u32)
                )
            );
        }
        let scene = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, SCENE_GRAPH_HOLDER)
        );
        let seconds = timer_seconds(e);
        e.vcall(scene, 0x104, &args![seconds]);
        let seconds = timer_seconds(e);
        e.call(0x0086_7a40, &args![CALENDAR, seconds]);
        if processor_count(e) == 1 {
            let tes = e.global::<u32>(TES_OBJECT);
            typed_call!(
                crate::game_update::FAMILY,
                0x0045_5640,
                crate::game_update::cells::run_animations(e, crate::word_as(tes))
            );
        }
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fbf0,
        crate::dispatch::refs::lock(e, engine_core::Ptr::new(0x011f_11a0), 0u32)
    );
    typed_call!(
        crate::game_update::FAMILY,
        0x0097_8550,
        crate::game_update::scripts::run_actor_scripts(e, crate::word_as(PROCESS_LISTS))
    );
    if processor_count(e) == 1 {
        if (!byte_flag(e, IN_MENU_FLAG) || byte_flag(e, FADER_ONE_FLAG))
            && !byte_flag(e, CONSOLE_VISIBLE_FLAG)
            && !main_flag(e, this, MAIN_FREEZE_TIME)
        {
            typed_call!(
                crate::ai::FAMILY,
                0x0097_77a0,
                crate::ai::process_lists::fn_009777a0(e, crate::word_as(PROCESS_LISTS))
            );
            typed_call!(
                crate::ai::FAMILY,
                0x008d_0600,
                crate::ai::process_lists::print_lists(
                    e,
                    crate::word_as(PROCESS_LISTS),
                    crate::word_as(0.0f32),
                    0u32
                )
            );
            typed_call!(
                crate::ai::FAMILY,
                0x0096_eb40,
                crate::ai::process_lists::change_process_level_temp_list(
                    e,
                    crate::word_as(PROCESS_LISTS)
                )
            );
            typed_call!(
                crate::ai::FAMILY,
                0x0096_e9b0,
                crate::ai::process_lists::temp_list_followers(e, crate::word_as(PROCESS_LISTS))
            );
        }
    } else if world_steps_allowed(e, this) {
        typed_call!(
            crate::ai::FAMILY,
            0x0097_77a0,
            crate::ai::process_lists::fn_009777a0(e, crate::word_as(PROCESS_LISTS))
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0096_eb40,
            crate::ai::process_lists::change_process_level_temp_list(
                e,
                crate::word_as(PROCESS_LISTS)
            )
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0096_e9b0,
            crate::ai::process_lists::temp_list_followers(e, crate::word_as(PROCESS_LISTS))
        );
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fba0,
        crate::dispatch::refs::unlock(e, engine_core::Ptr::new(0x011f_11a0))
    );
    let object = typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_6ef0,
        crate::cell_refs::fields::modelloader_return_constant_2(e)
    );
    typed_call!(
        crate::main_unit::FAMILY,
        0x0087_8080,
        crate::main_unit::misc_018::fn_00878080(e, crate::word_as(object), 1u32)
    );
    if typed_call!(FAMILY, 0x0086_ef60, fn_0086ef60(e)) != 0 {
        typed_call!(
            crate::render::FAMILY,
            0x00a6_1cd0,
            crate::render::texture_palette::purge_unused_textures(e)
        );
    }
    engine_core::typed_call!(
        crate::garbage::FAMILY,
        0x0086_8850,
        crate::garbage::collect::garbage_collector_update(e)
    );
    typed_call!(
        crate::main_unit::FAMILY,
        0x0086_8d10,
        crate::main_unit::components::garbage_collector_clear_temp_effects(e)
    );
    let paused = byte_flag(e, IN_MENU_FLAG) || main_flag(e, this, MAIN_FREEZE_TIME);
    let scene_data = typed_call!(
        crate::forms::FAMILY,
        0x0052_4c90,
        crate::forms::methods::tesobjectweap_read_global(e)
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_52e0,
        crate::scene::tree_wind::update(
            e,
            crate::word_as(scene_data),
            crate::word_as(u32::from(paused))
        )
    );
    typed_call!(
        crate::game_update::FAMILY,
        0x0086_fbe0,
        crate::game_update::frame::update_current_grid_cell(e, crate::word_as(this))
    );
    if processor_count(e) == 1 {
        typed_call!(
            crate::game_update::FAMILY,
            0x0086_fd70,
            crate::game_update::frame::menu_updates(e, crate::word_as(this))
        );
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
    let object = typed_call!(
        crate::cell_refs::FAMILY,
        0x0049_fef0,
        crate::cell_refs::operations::initialize_globals(e)
    )
    .addr();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0049_fff0,
        crate::cell_refs::operations::bgs_decal_manager_invoke_in_order(e, crate::word_as(object))
    );
    let scene_data = typed_call!(
        crate::forms::FAMILY,
        0x0052_4c90,
        crate::forms::methods::tesobjectweap_read_global(e)
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0071_2e60,
        crate::scene::frame::set_viewport(
            e,
            crate::word_as(scene_data),
            engine_core::Ptr::new(0x011a_d840)
        )
    );
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, MODE_OBJECT)) != 4 {
        let player = e.global::<u32>(PLAYER_OBJECT);
        let field_of_view = typed_call!(
            crate::scene::FAMILY,
            0x0071_0ab0,
            crate::scene::frame::float_at_670(e, crate::word_as(player))
        );
        let scene = typed_call!(
            crate::game_update::FAMILY,
            0x0045_c670,
            crate::game_update::readers::world_root(e)
        );
        typed_call!(
            crate::culling::FAMILY,
            0x00c5_2020,
            crate::culling::scene_graph::set_camera_fov(
                e,
                crate::word_as(scene),
                crate::word_as(field_of_view),
                false,
                engine_core::Ptr::new(0),
                true
            )
        );
    }
    let player = e.global::<u32>(PLAYER_OBJECT);
    let field_of_view = typed_call!(
        crate::scene::FAMILY,
        0x0071_0ab0,
        crate::scene::frame::float_at_670(e, crate::word_as(player))
    );
    typed_call!(
        crate::shader::FAMILY,
        0x00b5_4000,
        crate::shader::tasks::fov_ratio(e, crate::word_as(field_of_view))
    );
    let scene = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, SCENE_GRAPH_HOLDER)
    );
    // The game also keeps a local that is always 0 here and would be preferred when set.
    let animation_data = typed_call!(
        crate::multibound::FAMILY,
        0x0066_29f0,
        crate::multibound::getters::multibound_of(e, crate::word_as(scene))
    );
    let tes = e.global::<u32>(TES_OBJECT);
    typed_call!(
        crate::multibound::FAMILY,
        0x0045_bc80,
        crate::multibound::pass::remove(e, crate::word_as(tes), 1u8, 1u8)
    );
    let object = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 0u32)
    );
    typed_call!(
        crate::scene_node::FAMILY,
        0x00b5_ac90,
        crate::scene_node::node::update_occlusion_plane_visibility(
            e,
            crate::word_as(object),
            crate::word_as(animation_data)
        )
    );
    let tes = e.global::<u32>(TES_OBJECT);
    typed_call!(
        crate::multibound::FAMILY,
        0x0045_b070,
        crate::multibound::pass::add(e, crate::word_as(tes), crate::word_as(animation_data))
    );
    let render_world = (!byte_flag(e, IN_MENU_FLAG) || byte_flag(e, FADER_ONE_FLAG))
        && !byte_flag(e, CONSOLE_VISIBLE_FLAG)
        && !main_flag(e, this, MAIN_FREEZE_TIME);
    if render_world {
        if processor_count(e) > 1 {
            typed_call!(
                crate::ai::FAMILY,
                0x008c_80e0,
                crate::ai::run_008c7790::set_second_flag(e, 1u8)
            );
            let object = typed_call!(
                crate::ai::FAMILY,
                0x0071_3d80,
                crate::ai::actor_update::thread_table(e)
            );
            typed_call!(
                crate::ai::FAMILY,
                0x008c_78c0,
                crate::ai::run_008c7790::reset(e, crate::word_as(object))
            );
        } else {
            engine_core::typed_call!(crate::ai::FAMILY, 0x008c_a070, crate::ai::combat_coordination::ai_task_manager_process_parallel(e, crate::word_as(0x011e_0fe0u32)); registers 0x011e_0fe0u32);
        }
    }
    typed_call!(
        crate::game_update::FAMILY,
        0x0086_fc60,
        crate::game_update::frame::update_process_lists(e, crate::word_as(this))
    );
    if processor_count(e) > 1 && !render_world {
        typed_call!(
            crate::game_update::FAMILY,
            0x0086_fd70,
            crate::game_update::frame::menu_updates(e, crate::word_as(this))
        );
        if u8::from(typed_call!(
            crate::interface::FAMILY,
            0x0070_2360,
            crate::interface::interface_cpp::interface_is_in_menu_mode(e)
        )) != 0
        {
            typed_call!(
                crate::interface::FAMILY,
                0x0070_58e0,
                crate::interface::interface_cpp::interface_last_minute_update(e)
            );
        }
    }
    if !main_flag(e, this, MAIN_FREEZE_TIME) {
        let object = typed_call!(
            crate::forms::FAMILY,
            0x0047_d0b0,
            crate::forms::actor_base_data::path_manager_instance(e)
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_bc50,
            crate::pathing::path_messages::update_manager(e, crate::word_as(object))
        );
    }
    let object = typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_2ba0,
        crate::cell_refs::fields::tesobjectcell_read_render_singleton(e)
    );
    typed_call!(
        crate::pathing::FAMILY,
        0x006a_61b0,
        crate::pathing::navmeshrender::detach_geometry(e, crate::word_as(object))
    );
    if processor_count(e) == 1 {
        let address = typed_call!(
            crate::game_update::FAMILY,
            0x0040_8d60,
            crate::game_update::readers::setting_byte(e, 0x011d_73e4u32)
        );
        if e.mem.u8(address) != 0 {
            let object = typed_call!(
                crate::pathing::FAMILY,
                0x006c_0720,
                crate::pathing::obstacle_manager::instance(e)
            )
            .addr();
            typed_call!(
                crate::pathing::FAMILY,
                0x006c_3640,
                crate::pathing::obstacle_update::update(e, crate::word_as(object))
            );
        }
        let hold = byte_flag(e, IN_MENU_FLAG)
            || byte_flag(e, FADER_ONE_FLAG)
            || main_flag(e, this, MAIN_FREEZE_TIME);
        let object = e.global::<u32>(0x011f_1958);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0099_1500,
            crate::ai::combat_behavior::invoke_scope_guard_construct(
                e,
                crate::word_as(object),
                crate::word_as(u32::from(hold))
            )
        );
    }
    if typed_call!(crate::interface::FAMILY, 0x0071_4a00, crate::interface::methods::interfacemanager_read_global_worker_object(e); registers ).u8() != 0 {
        typed_call!(
            crate::geometry::FAMILY,
            0x00a8_1a80,
            crate::geometry::nimain_lifecycle::flush_interface_object(e)
        );
    }
    if typed_call!(
        crate::interface::FAMILY,
        0x0070_23c0,
        crate::interface::interface_cpp::interface_get_top_menu_id(e)
    ) == 0x3f4
        && typed_call!(
            crate::interface::FAMILY,
            0x0070_56f0,
            crate::interface::interface_cpp::interface_update_sleeping(e)
        ) != 0
    {
        typed_call!(
            crate::main_unit::FAMILY,
            0x0087_1dc0,
            crate::main_unit::main_p2::main_render_menu_background(e, crate::word_as(this))
        );
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ab70,
        crate::cell_refs::scene_effects::clear_reference_sounds(e)
    );
    typed_call!(
        crate::lights::FAMILY,
        0x00b6_0040,
        crate::lights::queue::drain_scene_nodes(e)
    );
    // The karma of the player turned into an alignment (cdecl, one `float`); the exe
    // clamps the result in a local that nothing uses afterwards.
    let player = e.global::<u32>(PLAYER_OBJECT);
    let karma = e.vcall(player + 0xa4, 8, &args![KARMA_ACTOR_VALUE]).i32();
    typed_call!(
        crate::forms::FAMILY,
        0x0047_e040,
        crate::forms::actor_base_data::alignment_for_karma(e, karma as f32)
    );
    engine_core::stage_time::point(engine_core::stage_time::Point::SwapIn);
    e.call(0x0086_ff70, &args![this]);
    engine_core::stage_time::point(engine_core::stage_time::Point::SwapOut);
    e.call(0x0087_05d0, &args![this]);
    if byte_flag(e, 0x011c_6fbb) {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c360,
            crate::cell_refs::cell_renderer::fn_004dc360(e)
        );
        e.set_global(0x011c_6fbb, 0u8);
    }
    if world_steps_allowed(e, this) {
        if processor_count(e) > 1 {
            let object = typed_call!(
                crate::ai::FAMILY,
                0x0071_3d80,
                crate::ai::actor_update::thread_table(e)
            );
            engine_core::stage_time::point(engine_core::stage_time::Point::WaitIn);
            typed_call!(
                crate::ai::FAMILY,
                0x008c_7990,
                crate::ai::run_008c7790::stop(e, crate::word_as(object))
            );
            engine_core::stage_time::point(engine_core::stage_time::Point::WaitOut);
        } else {
            engine_core::typed_call!(crate::ai::FAMILY, 0x008c_a300, crate::ai::combat_coordination::ai_task_manager_clear_parallel_flag(e, crate::word_as(0x011e_0fe0u32)); registers 0x011e_0fe0u32);
        }
    }
    // The hitch log's split of the frame tail (`engine_core::stage_time::TailMark`): a clock read at each mark, none
    // with the log off; nothing in the game changes.
    use engine_core::stage_time::{tail_mark, TailMark};
    typed_call!(
        FAMILY,
        0x0086_f6a0,
        main_update_non_render_safe_ai_tasks(e, this)
    );
    tail_mark(TailMark::AiTasks);
    typed_call!(
        crate::main_unit::FAMILY,
        0x0087_0610,
        crate::main_unit::main_p2::fn_00870610(e, crate::word_as(this))
    );
    tail_mark(TailMark::PostThreads);
    if typed_call!(
        crate::interface::FAMILY,
        0x0070_ed10,
        crate::interface::unplaced_a_012::get_interface_flag_byte(e)
    ) != 0
    {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_ed20,
            crate::interface::unplaced_a_012::set_interface_flag_byte(e, 0u8);
            words 0u32
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0070_3e10,
            crate::interface::interface_cpp::interface_open_console(e)
        );
    }
    typed_call!(
        crate::crt::FAMILY,
        0x00a2_9680,
        crate::crt::ni_alloc::empty(e)
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005a_e270,
        crate::forms::unplaced_a_005::creature_notes_misc::reset_tls_words(e)
    );
    typed_call!(
        crate::scripts::FAMILY,
        0x005a_9d60,
        crate::scripts::tesscript::fn_005a9d60(e)
    );
    // Seconds gathered since the 256-step counter last ticked.
    let seconds = f64::from(timer_seconds(e));
    let accumulated = to_float(seconds + f64::from(e.global::<f32>(0x011d_eef8)));
    e.set_global(0x011d_eef8, accumulated);
    let player = e.global::<u32>(PLAYER_OBJECT);
    let tick = u8::from(typed_call!(
        crate::interface::FAMILY,
        0x0070_2360,
        crate::interface::interface_cpp::interface_is_in_menu_mode(e)
    )) != 0
        || (player != 0
            && typed_call!(
                crate::ai::FAMILY,
                0x0095_0090,
                crate::ai::fields::playercharacter_read_vanity_active(e, crate::word_as(player))
            ) != 0)
        || f64::from(accumulated) >= e.global::<f64>(0x0103_57e8);
    // The other steps end here every frame; the sort, when the tick runs, is its own part.
    tail_mark(TailMark::TickIn);
    if tick {
        e.set_global(0x011d_eef8, 0.0f32);
        let step = e.global::<u8>(0x011d_eef5);
        e.set_global(0x011d_eef5, step.wrapping_add(1));
        if engine_core::stage_time::points_on() {
            // The pool the tick sorts (the memory manager's table, `011f67b8`) and its free list's count
            // (`+0x54`, the count `00aa7260` tests) before the sort: read only, for the hitch log.
            let entry = 0x011f_67b8 + 4 * u32::from(step);
            let pool = if e.mem.is_mapped(entry) {
                e.mem.u32(entry)
            } else {
                0
            };
            let free = (pool != 0 && e.mem.is_mapped(pool + 0x54)).then(|| e.mem.u32(pool + 0x54));
            engine_core::stage_time::tail_tick(u32::from(step), free);
        }
        e.call(0x00aa_7290, &args![step as u32]);
        tail_mark(TailMark::TickOut);
        // The game also resets the counter when it reaches 0x100, which a byte never does.
    }
    tail_mark(TailMark::IdleEnd);
}

// Typed from 0086ef30
/// Clears the byte at `012677a2`.
pub fn fn_0086ef30(e: &mut Engine) {
    e.set_global(0x0126_77a2, 0u8);
}

// Typed from 0086ef40
/// Adds one to the word at `011f9138`.
pub fn fn_0086ef40(e: &mut Engine) {
    let value = e.global::<u32>(0x011f_9138);
    e.set_global(0x011f_9138, value.wrapping_add(1));
}

// Typed from 0086ef60
/// Returns the byte at `011f4461`.
pub fn fn_0086ef60(e: &mut Engine) -> u8 {
    e.global::<u8>(0x011f_4461)
}

// Typed from 0086ef70
/// Returns the byte at +0x52 of `this`.
pub fn fn_0086ef70(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0x52)
}

// Typed from 0086ef90
/// Stores `0.0` in the `float` at `01267c1c`.
pub fn fn_0086ef90(e: &mut Engine) {
    e.set_global(0x0126_7c1c, 0.0f32);
}

// Typed from 0086efa0
pub fn fn_0086efa0(e: &mut Engine) -> u8 {
    let object = e.global::<u32>(0x011d_aac0);
    if object != 0 && typed_call!(crate::cell_refs::FAMILY, 0x004a_4080, crate::cell_refs::methods::get_offset_2(e, crate::word_as(object), 0x1_0000u32); registers object, 0x1_0000u32).u8() != 0 {
        1
    } else {
        0
    }
}

/// The three `float` setting objects [`fn_0086efe0`] hands to its setters, or `None` for the
/// default `1.0` triple.
fn light_settings(e: &mut Engine) -> Option<[u32; 3]> {
    if typed_call!(
        crate::forms::FAMILY,
        0x0052_5420,
        crate::forms::fields::tesobjectweap_read_global_u8(e)
    ) != 0
    {
        return Some([0x011d_ec24, 0x011d_eb10, 0x011d_ed8c]);
    }
    let tes = e.global::<u32>(TES_OBJECT);
    if typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(tes))
    ) != 0
    {
        let tes = e.global::<u32>(TES_OBJECT);
        let world_space = typed_call!(
            crate::multibound::FAMILY,
            0x004f_d3e0,
            crate::multibound::getters::world_space(e, crate::word_as(tes))
        );
        if typed_call!(
            crate::game_update::FAMILY,
            0x0058_6390,
            crate::game_update::cell_frame::world_parent_for(
                e,
                crate::word_as(world_space),
                crate::word_as(1u32)
            )
        ) != 0
        {
            return Some([0x011d_ec7c, 0x011d_ee54, 0x011d_ed98]);
        }
    }
    let player = e.global::<u32>(PLAYER_OBJECT);
    if player != 0
        && typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        ) != 0
    {
        let process = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        );
        if u8::from(typed_call!(
            crate::game_update::FAMILY,
            0x0042_5fd0,
            crate::game_update::frame::cell_is_interior(e, crate::word_as(process))
        )) != 0
        {
            return Some([0x011d_ea80, 0x011d_eddc, 0x011d_ecc8]);
        }
    }
    None
}

// Typed from 0086efe0
/// Picks one of three triples of `float` settings and hands them to the setters
/// [`fn_0086f160`], [`fn_0086f170`] and [`fn_0086f180`], or `1.0` three times.
pub fn fn_0086efe0(e: &mut Engine, _this: Ptr) {
    match light_settings(e) {
        Some([first, second, third]) => {
            let value = float_setting(e, first);
            typed_call!(FAMILY, 0x0086_f160, fn_0086f160(e, value));
            let value = float_setting(e, second);
            typed_call!(FAMILY, 0x0086_f170, fn_0086f170(e, value));
            let value = float_setting(e, third);
            typed_call!(FAMILY, 0x0086_f180, fn_0086f180(e, value));
        }
        None => {
            typed_call!(FAMILY, 0x0086_f160, fn_0086f160(e, 1.0));
            typed_call!(FAMILY, 0x0086_f170, fn_0086f170(e, 1.0));
            typed_call!(FAMILY, 0x0086_f180, fn_0086f180(e, 1.0));
        }
    }
}

// Typed from 0086f160
/// Stores a `float` in the global at `011ad804`.
pub fn fn_0086f160(e: &mut Engine, value: f32) {
    e.set_global(0x011a_d804, value);
}

// Typed from 0086f170
/// Stores a `float` in the global at `011ad800`.
pub fn fn_0086f170(e: &mut Engine, value: f32) {
    e.set_global(0x011a_d800, value);
}

// Typed from 0086f180
/// Stores a `float` in the global at `011ad7fc`.
pub fn fn_0086f180(e: &mut Engine, value: f32) {
    e.set_global(0x011a_d7fc, value);
}

// Typed from 0086f190
/// While a menu is up, the first call after it came up runs through the list `00717e50`
/// returns for [`PROCESS_LISTS`]: for every entry that exists, whose current process type is 0
/// and whose virtual method at +0x1d0 answers non-zero, calls `00483710` on the object
/// `008d8520` returns; then the same for the player. Without a menu it only re-arms the flag
/// at `011deefd`.
pub fn fn_0086f190(e: &mut Engine, _this: Ptr) {
    if !byte_flag(e, IN_MENU_FLAG) {
        e.set_global(0x011d_eefd, 1u8);
        return;
    }
    if byte_flag(e, 0x011d_eefd) {
        let list = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, PROCESS_LISTS)
        );
        let mut index = 0u32;
        while index
            < typed_call!(
                crate::process::FAMILY,
                0x005b_e5c0,
                crate::process::array::level_tail(e, crate::word_as(list), 0u32)
            )
        {
            let actor = typed_call!(
                crate::dispatch::FAMILY,
                0x0096_8670,
                crate::dispatch::refs::array_item(e, crate::word_as(list), crate::word_as(index))
            );
            if actor != 0
                && engine_core::abi::RetVal::into_ret(typed_call!(
                    crate::ai::FAMILY,
                    0x0093_1850,
                    crate::ai::mobile_object::current_process_type(e, crate::word_as(actor))
                ))
                .u32()
                    == 0
                && e.vcall(actor, 0x1d0, &args![]).u32() != 0
            {
                let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0048_3710,
                    crate::dispatch::refs::nothing_1(e, crate::word_as(object))
                );
            }
            index += 1;
        }
        let player = e.global::<u32>(PLAYER_OBJECT);
        let object = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(object))
        );
    }
    e.set_global(0x011d_eefd, 0u8);
}

// Typed from 0086f260
pub fn fn_0086f260(e: &mut Engine, _this: Ptr) {
    let address = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, 0x011d_edbcu32)
    );
    let mode_byte = u32::from(e.mem.u8(address));
    typed_call!(
        crate::dispatch::FAMILY,
        0x008a_8150,
        crate::dispatch::lifecycle::set_field_1c(
            e,
            crate::word_as(TIMER),
            crate::word_as(mode_byte)
        ); words TIMER, mode_byte);
    if !byte_flag(e, IN_MENU_FLAG) {
        e.call(0x00aa_4e40, &args![]);
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0077_1520,
        crate::interface::lifecycle::hudmainmenu_invoke_in_order(e, crate::word_as(TIMER))
    );
    let value = float_setting(e, 0x011d_1320);
    e.set_global(0x011a_fe60, value);
    let mode = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, MODE_OBJECT));
    let stepping = u32::from(mode == 4);
    let flag = u32::from(typed_call!(
        crate::forms::FAMILY,
        0x0052_5420,
        crate::forms::fields::tesobjectweap_read_global_u8(e)
    ));
    let seconds = timer_seconds(e);
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_6760,
        crate::havok::world_queries::bhk_world_accumulate_step(
            e,
            seconds.to_bits(),
            flag.to_le_bytes()[0],
            stepping.to_le_bytes()[0]
        )
    );
    typed_call!(FAMILY, 0x0086_f330, fn_0086f330(e));
    let scaled = if byte_flag(e, IN_MENU_FLAG) {
        0.0
    } else {
        let seconds = f64::from(timer_seconds(e));
        let scale = f64::from(float_setting(e, 0x011c_5724));
        to_float(scale * seconds)
    };
    e.set_global(0x011d_ea30, scaled);
}

// Typed from 0086f330
pub fn fn_0086f330(e: &mut Engine) {
    for index in 0..4u32 {
        let function = e.global::<u32>(0x011f_91f0);
        let value = if function != 0 {
            e.call(function, &args![index]).f32()
        } else {
            0.0
        };
        e.set_global(0x011f_940c + index * 4, value);
    }
}

// Typed from 0086f390
pub fn main_on_idle_poll_controls(e: &mut Engine, this: Ptr) {
    let controls = typed_call!(
        crate::interface::FAMILY,
        0x007f_df30,
        crate::interface::fields::controls_get_instance(e)
    );
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00a2_3010,
        crate::bs_core::xcontrols::controls_poll(e, crate::word_as(controls))
    );
    let seconds = timer_frame_seconds(e);
    let controls = typed_call!(
        crate::interface::FAMILY,
        0x007f_df30,
        crate::interface::fields::controls_get_instance(e)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_57c0,
        crate::dispatch::runtime_objects::invoke_ftol2(
            e,
            crate::word_as(controls),
            crate::word_as(seconds)
        )
    );
    if main_flag(e, this, MAIN_FLY_CAMERA) {
        return;
    }
    let player = e.global::<u32>(PLAYER_OBJECT);
    if e.vcall(player, 0x22c, &args![0u32]).u8() != 0 {
        return;
    }
    let mode = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, MODE_OBJECT));
    let proceed = if mode == 4 && engine_core::typed_call!(crate::interface::FAMILY, 0x007d_1360, crate::interface::inventory_dialog::object_value_enabled(e, crate::word_as(player)); registers player).u8() == 0 {
        true
    } else {
        u8::from(typed_call!(
            crate::interface::FAMILY,
            0x0070_9bc0,
            crate::interface::interface_cpp_p3::interface_is_pipboy_opening(e)
        )) != 0
    };
    if !proceed {
        return;
    }
    if is_menu_visible(e, 0x3e9, 0) {
        return;
    }
    if typed_call!(crate::cell_refs::FAMILY, 0x004a_4040, crate::cell_refs::operations::interface_manager_read_global(e); registers ).u8() != 0 {
        return;
    }
    let controls = typed_call!(
        crate::interface::FAMILY,
        0x007f_df30,
        crate::interface::fields::controls_get_instance(e)
    );
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00a2_53d0,
        crate::bs_core::xcontrols::controls_clear_user_actions(e, crate::word_as(controls))
    );
}

// Typed from 0086f450
pub fn main_on_idle_handle_menu_background(e: &mut Engine, this: Ptr) {
    if byte_flag(e, IN_MENU_FLAG)
        && !is_top_menu(e, 0x3f1)
        && engine_core::typed_call!(crate::dispatch::FAMILY, 0x0070_edf0, crate::dispatch::xui::xui_up(e); registers).u8() == 0
        && !is_menu_visible(e, 0x420, 0xb)
        && !is_menu_visible(e, 0x3e9, 0xb)
        && typed_call!(
            crate::interface::FAMILY,
            0x0070_5a00,
            crate::interface::interface_cpp::interface_is_in_pipboy_menu(e)
        ) == 0
        && u8::from(typed_call!(
            crate::interface::FAMILY,
            0x0070_3d50,
            crate::interface::interface_cpp::interface_is_console_visible(e)
        )) == 0
        && !byte_flag(e, SCENE_FLAG_29)
        && byte_flag(e, SCENE_FLAG_BYTE)
    {
        typed_call!(
            crate::main_unit::FAMILY,
            0x0087_1dc0,
            crate::main_unit::main_p2::main_render_menu_background(e, crate::word_as(this))
        );
        return;
    }
    if !byte_flag(e, SCENE_FLAG_29) {
        return;
    }
    let background_may_go = !byte_flag(e, IN_MENU_FLAG)
        || engine_core::typed_call!(crate::dispatch::FAMILY, 0x0070_edf0, crate::dispatch::xui::xui_up(e); registers).u8() != 0
        || (u8::from(typed_call!(
            crate::interface::FAMILY,
            0x0070_3d50,
            crate::interface::interface_cpp::interface_is_console_visible(e)
        )) != 0
            && u8::from(typed_call!(
                crate::interface::FAMILY,
                0x0070_79b0,
                crate::interface::interface_cpp_p2::interface_is_in_rendered_menu(e)
            )) == 0)
        || is_top_menu(e, 0x3f1)
        || is_top_menu(e, 0x420);
    if !background_may_go {
        return;
    }
    let fader = e.global::<u32>(FADER_MANAGER);
    if engine_core::typed_call!(crate::interface::FAMILY,0x0070_14a0,crate::interface::faders::is_active(e,engine_core::Ptr::new(fader),1i32); registers fader, 1u32).u8() != 0 {
        return;
    }
    for menu_id in COVERING_MENUS {
        if is_menu_visible(e, menu_id, 0) {
            return;
        }
    }
    typed_call!(
        crate::main_unit::FAMILY,
        0x0087_7430,
        crate::main_unit::main_p2::main_kill_menu_bg_texture(e, crate::word_as(this))
    );
}

// Typed from 0086f640
pub fn fn_0086f640(e: &mut Engine, _this: Ptr) {
    let audio = typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    typed_call!(
        crate::audio::FAMILY,
        0x00ad_7740,
        crate::audio::bsaudio::fn_00ad7740(e, crate::word_as(audio), 1u8)
    );
    typed_call!(
        crate::audio::FAMILY,
        0x0083_2ad0,
        crate::audio::radio::fallout_radio_update(e, 0u8)
    );
    typed_call!(
        crate::audio::FAMILY,
        0x0082_fb70,
        crate::audio::media::fn_0082fb70(e)
    );
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0082_d7c0,
        crate::main_unit::resource_management::fallout_audio_update_region_sounds(e)
    );
}

// Typed from 0086f6a0
pub fn main_update_non_render_safe_ai_tasks(e: &mut Engine, this: Ptr) {
    if typed_call!(
        crate::interface::FAMILY,
        0x0070_50d0,
        crate::interface::interface_cpp::interface_in_dialog(e)
    ) != 0
        && u8::from(typed_call!(
            crate::interface::FAMILY,
            0x0070_3d50,
            crate::interface::interface_cpp::interface_is_console_visible(e)
        )) == 0
        && typed_call!(FAMILY, 0x0086_f860, fn_0086f860(e)) == 0
    {
        let dialog = typed_call!(
            crate::interface::FAMILY,
            0x0076_24d0,
            crate::interface::operations::dialogmenu_read_global(e)
        );
        if dialog != 0 && e.vcall(dialog, 0x100, &args![]).u8() != 0 {
            e.vcall(dialog, 0x404, &args![0.0f32]);
        }
    }
    // The hitch log's split of the frame tail (`engine_core::stage_time::TailMark`): a clock read at each mark,
    // none with the log off; nothing in the game changes.
    use engine_core::stage_time::{tail_mark, TailMark};
    typed_call!(
        crate::process::FAMILY,
        0x0096_c240,
        crate::process::after_draw::projectiles_step(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(0.0f32)
        )
    );
    tail_mark(TailMark::AiProjectiles);
    if processor_count(e) > 1 {
        typed_call!(
            crate::process::FAMILY,
            0x0096_c970,
            crate::process::bones::parallel_update_animation_scenegraph(
                e,
                crate::word_as(PROCESS_LISTS)
            )
        );
    } else {
        typed_call!(
            crate::ai::FAMILY,
            0x0096_c860,
            crate::ai::process_lists::update_animation_scenegraph(e, crate::word_as(PROCESS_LISTS))
        );
    }
    tail_mark(TailMark::AiBones);
    typed_call!(
        crate::process::FAMILY,
        0x0096_c710,
        crate::process::after_draw::merge_detection(e, crate::word_as(PROCESS_LISTS))
    );
    tail_mark(TailMark::AiDetection);
    let seconds = timer_seconds(e);
    typed_call!(
        crate::process::FAMILY,
        0x0097_81d0,
        crate::process::after_draw::ragdoll_step(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(seconds)
        )
    );
    tail_mark(TailMark::AiLists);
    let pipboy = typed_call!(
        crate::interface::FAMILY,
        0x0070_5990,
        crate::interface::interface_cpp::interface_get_pipboy(e)
    );
    if typed_call!(FAMILY, 0x0086_f840, fn_0086f840(e, Ptr::new(pipboy))) != 0 {
        typed_call!(
            crate::interface::FAMILY,
            0x007f_a990,
            crate::interface::methods::invoke_step(e, crate::word_as(pipboy))
        );
    }
    if processor_count(e) > 1 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_ae30,
            crate::cell_refs::scene_effects::tes_object_cell_perform_queued_child_attaches(e)
        );
        tail_mark(TailMark::AiAttaches);
        let object = typed_call!(
            crate::ai::FAMILY,
            0x0045_37b0,
            crate::ai::actor_update::current_object(e)
        );
        typed_call!(
            crate::main_unit::FAMILY,
            0x0087_a6d0,
            crate::main_unit::lifecycle::invoke_queue_end_input(e, crate::word_as(object))
        );
        let object = typed_call!(
            crate::ai::FAMILY,
            0x0045_37b0,
            crate::ai::actor_update::current_object(e)
        );
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0087_a790,
            crate::main_unit::task_pump::fn_0087a790(e, crate::word_as(object))
        );
        tail_mark(TailMark::AiQueue);
        typed_call!(
            crate::scene::FAMILY,
            0x0055_2570,
            crate::scene::queue::run_queued(e)
        );
        tail_mark(TailMark::AiNodes);
        let value = e.global::<f32>(0x011c_3c08);
        typed_call!(FAMILY, 0x0086_f830, fn_0086f830(e, value));
        let object = typed_call!(
            crate::ai::FAMILY,
            0x0045_37b0,
            crate::ai::actor_update::current_object(e)
        );
        typed_call!(
            crate::main_unit::FAMILY,
            0x0087_a6b0,
            crate::main_unit::lifecycle::bs_packed_task_queue_thread_begin_input(
                e,
                crate::word_as(object)
            )
        );
    }
    let address = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, engine_core::Ptr::new(0x011d_10d4))
    );
    let value = e.mem.u32(address);
    typed_call!(
        crate::interface::FAMILY,
        0x0070_34c0,
        crate::interface::interface_cpp::fn_007034c0(e, crate::word_as(value))
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0070_3490,
        crate::interface::interface_cpp::fn_00703490(e)
    );
    let hold = byte_flag(e, IN_MENU_FLAG)
        || byte_flag(e, FADER_ONE_FLAG)
        || main_flag(e, this, MAIN_FREEZE_TIME);
    let object = e.global::<u32>(0x011f_1958);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_1600,
        crate::ai::run_00990f20::fn_00991600(
            e,
            crate::word_as(object),
            crate::word_as(u32::from(hold))
        )
    );
}

// Typed from 0086f830
/// Stores a `float` in the global at `011c40ec`.
pub fn fn_0086f830(e: &mut Engine, value: f32) {
    e.set_global(0x011c_40ec, value);
}

// Typed from 0086f840
/// Returns the byte at +0x16c of `this`.
pub fn fn_0086f840(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0x16c)
}

// Typed from 0086f860
/// Returns the byte at +0x131 of the object at `011d9510`, or 0 without one.
pub fn fn_0086f860(e: &mut Engine) -> u8 {
    let object = e.global::<u32>(0x011d_9510);
    if object != 0 {
        e.mem.u8(object + 0x131)
    } else {
        0
    }
}

// Typed from 0086f890
pub fn main_on_idle_update_process_lists(e: &mut Engine, this: Ptr) {
    if processor_count(e) == 1 {
        typed_call!(
            crate::ai::FAMILY,
            0x0096_eb40,
            crate::ai::process_lists::change_process_level_temp_list(
                e,
                crate::word_as(PROCESS_LISTS)
            )
        );
    }
    if world_steps_allowed(e, this) {
        if processor_count(e) == 1 {
            engine_core::typed_call!(crate::ai::FAMILY, 0x008c_94e0, crate::ai::combat_coordination::ai_task_manager_process(e, crate::word_as(0x011e_0fe0u32)); registers 0x011e_0fe0u32);
            let object = e.global::<u32>(0x011f_1958);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0099_1dc0,
                crate::ai::combat_behavior::invoke_member_at(e, crate::word_as(object))
            );
        }
        typed_call!(
            crate::process::FAMILY,
            0x0096_d810,
            crate::process::update::update_process_lists(e, crate::word_as(PROCESS_LISTS))
        );
    } else if byte_flag(e, IN_MENU_FLAG) || main_flag(e, this, MAIN_FREEZE_TIME) {
        let player = e.global::<u32>(PLAYER_OBJECT);
        typed_call!(
            crate::game_update::FAMILY,
            0x0096_4260,
            crate::game_update::aim::update_auto_aim_actor(e, crate::word_as(player))
        );
    }
}

// Typed from 0086ff70
/// The second half of the idle update (rendering and menus): flushes the renderer, redraws the
/// menu background after a menu change, ages the fade-in counter and then runs the world update
/// (`008706b0`) or the menu update (`00871a50`, `00872940`, `00874b90`); toggles a debug
/// counter on the keys of the actions 0x1e / 0x9d (making a numbered directory); and closes the
/// frame (`00c458f0`, ...).
///
/// Not translated: the stack-cookie check at the end (`00ec408c`).
pub fn fn_0086ff70(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let renderer = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    e.call(0x004a_0370, &args![renderer]);
    if byte_flag(e, 0x011d_890a) {
        e.set_global(0x011d_890a, 0u8);
        let player = e.global::<u32>(PLAYER_OBJECT);
        let target = typed_call!(
            crate::ai::FAMILY,
            0x0095_0bb0,
            crate::ai::actor_update::player_3d(e, crate::word_as(player), 1u8)
        );
        let saved_first = u8::from(typed_call!(
            crate::forms::FAMILY,
            0x0045_6610,
            crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(target))
        ));
        let target = typed_call!(
            crate::ai::FAMILY,
            0x0095_0bb0,
            crate::ai::actor_update::player_3d(e, crate::word_as(player), 0u8)
        );
        let saved_second = u8::from(typed_call!(
            crate::forms::FAMILY,
            0x0045_6610,
            crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(target))
        ));
        let target = typed_call!(
            crate::ai::FAMILY,
            0x0095_0bb0,
            crate::ai::actor_update::player_3d(e, crate::word_as(player), 1u8)
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0045_0f90,
            crate::scene::trees::set_app_culled(e, crate::word_as(target), 1u8)
        );
        let target = typed_call!(
            crate::ai::FAMILY,
            0x0095_0bb0,
            crate::ai::actor_update::player_3d(e, crate::word_as(player), 0u8)
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0045_0f90,
            crate::scene::trees::set_app_culled(e, crate::word_as(target), 1u8)
        );
        typed_call!(
            crate::main_unit::FAMILY,
            0x0087_1dc0,
            crate::main_unit::main_p2::main_render_menu_background(e, crate::word_as(me))
        );
        let target = typed_call!(
            crate::ai::FAMILY,
            0x0095_0bb0,
            crate::ai::actor_update::player_3d(e, crate::word_as(player), 1u8)
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0045_0f90,
            crate::scene::trees::set_app_culled(
                e,
                crate::word_as(target),
                crate::word_as(u32::from(saved_first))
            )
        );
        let target = typed_call!(
            crate::ai::FAMILY,
            0x0095_0bb0,
            crate::ai::actor_update::player_3d(e, crate::word_as(player), 0u8)
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0045_0f90,
            crate::scene::trees::set_app_culled(
                e,
                crate::word_as(target),
                crate::word_as(u32::from(saved_second))
            )
        );
    }
    let renderer_again = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0055_85e0,
        crate::scene::frame::held_at_8(e, crate::word_as(renderer_again))
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00a2_9680,
        crate::crt::ni_alloc::empty(e)
    );
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e));
    let threads = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_a970,
        crate::cell_refs::fields::teswater_return_constant_2(e)
    );
    typed_call!(
        crate::shader::FAMILY,
        0x00ba_2f30,
        crate::shader::tasks::start_threads(e, crate::word_as(threads))
    );
    if byte_flag(e, 0x011c_6fb8) {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_cef0,
            crate::cell_refs::cell_renderer::fn_004dcef0(e)
        );
    }
    let fader = e.global::<u32>(FADER_MANAGER);
    if engine_core::typed_call!(crate::interface::FAMILY,0x0070_1450,crate::interface::faders::opaque(e,engine_core::Ptr::new(fader),1i32); registers fader, 1u32).u8() != 0
        || engine_core::typed_call!(crate::interface::FAMILY,0x0070_1450,crate::interface::faders::opaque(e,engine_core::Ptr::new(fader),2i32); registers fader, 2u32).u8() != 0
    {
        if e.global::<u32>(0x011d_ef04) == 0 {
            let tes = e.global::<u32>(TES_OBJECT);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_7d70,
                crate::cell_refs::tes_p2::fn_00457d70(
                    e,
                    crate::word_as(tes),
                    0u8,
                    engine_core::Ptr::new(0),
                    0u8
                )
            );
            typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e));
            typed_call!(
                crate::ai::FAMILY,
                0x0096_cfa0,
                crate::ai::process_lists::skip_fade_in(e, crate::word_as(PROCESS_LISTS))
            );
        }
        let seconds = f64::from(timer_frame_seconds(e));
        let elapsed = to_float(seconds + f64::from(e.global::<f32>(0x011d_ef00)));
        e.set_global(0x011d_ef00, elapsed);
        let frames = e.global::<u32>(0x011d_ef04).wrapping_add(1);
        e.set_global(0x011d_ef04, frames);
        if f64::from(elapsed) >= e.global::<f64>(0x0101_2070) && frames as i32 >= 10 {
            let fader = e.global::<u32>(FADER_MANAGER);
            engine_core::typed_call!(crate::interface::FAMILY,0x0070_10e0,crate::interface::faders::remove(e,engine_core::Ptr::new(fader),1,false));
            engine_core::typed_call!(crate::interface::FAMILY,0x0070_10e0,crate::interface::faders::remove(e,engine_core::Ptr::new(fader),2,false));
            let object = e.global::<u32>(0x011d_e45c);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_34f0,
                crate::dispatch::refs::nothing_2(e, crate::word_as(object), 0u32)
            );
            let object = e.global::<u32>(0x011d_e45c);
            if u8::from(typed_call!(
                crate::draw::FAMILY,
                0x0047_c850,
                crate::draw::shapes::answers_false(e, crate::word_as(object))
            )) != 0
            {
                let object = e.global::<u32>(0x011d_e45c);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_34f0,
                    crate::dispatch::refs::nothing_2(e, crate::word_as(object), 0u32)
                );
                let object = e.global::<u32>(0x011d_e45c);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0048_3710,
                    crate::dispatch::refs::nothing_1(e, crate::word_as(object))
                );
            }
            typed_call!(
                crate::main_unit::FAMILY,
                0x0087_7430,
                crate::main_unit::main_p2::main_kill_menu_bg_texture(e, crate::word_as(me))
            );
        }
    } else {
        e.set_global(0x011d_ef00, 0.0f32);
        e.set_global(0x011d_ef04, 0u32);
    }
    // A render target the game keeps in a local that nothing ever sets.
    let pending_target = 0u32;
    let player = e.global::<u32>(PLAYER_OBJECT);
    let fader = e.global::<u32>(FADER_MANAGER);
    let tes = e.global::<u32>(TES_OBJECT);
    if !byte_flag(e, SCENE_FLAG_29)
        && engine_core::typed_call!(crate::dispatch::FAMILY, 0x0070_edf0, crate::dispatch::xui::xui_up(e); registers).u8() == 0
        && e.vcall(player, 0x1d0, &args![]).u32() != 0
        && engine_core::typed_call!(crate::interface::FAMILY,0x0070_1400,crate::interface::faders::fading_in(e,engine_core::Ptr::new(fader),1i32); registers fader, 1u32).u8() == 0
    {
        if typed_call!(
            crate::ai::FAMILY,
            0x005f_36f0,
            crate::ai::movement::word_at_34(e, crate::word_as(tes))
        ) == 0
        {
            let world_space = typed_call!(
                crate::multibound::FAMILY,
                0x004f_d3e0,
                crate::multibound::getters::world_space(e, crate::word_as(tes))
            );
            let cell_data = typed_call!(
                crate::dispatch::FAMILY,
                0x0054_8210,
                crate::dispatch::forward::tesobjectcell_forward_to_member_string_get_text(
                    e,
                    crate::word_as(world_space)
                )
            )
            .addr();
            if (e.mem.u8(cell_data) as i8) != 0
                && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, tes)) != 0
            {
                typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, tes));
                if typed_call!(
                    crate::main_unit::FAMILY,
                    0x0087_05c0,
                    crate::main_unit::main_p2::fn_008705c0(e)
                ) != 0
                {
                    let mode = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, tes));
                    engine_core::typed_call!(crate::forms::FAMILY, 0x004b_af10, crate::forms::run_004baf10::fn_004baf10(e, crate::word_as(mode)));
                }
            }
        }
        if e.jg_events() {
            e.site(0x0087_0244, &[me, 0, 0, 0]);
        }
        e.call(0x0087_06b0, &args![me, 0u32, 0u32, 0u32]);
    } else {
        let rendered = u8::from(typed_call!(
            crate::interface::FAMILY,
            0x0070_79b0,
            crate::interface::interface_cpp_p2::interface_is_in_rendered_menu(e)
        )) != 0;
        let menu_up = (!rendered
            && u8::from(typed_call!(
                crate::interface::FAMILY,
                0x0070_2360,
                crate::interface::interface_cpp::interface_is_in_menu_mode(e)
            )) != 0)
            || is_menu_visible(e, 0x3f5, 0);
        if menu_up {
            for stage in 1..0x17u32 {
                let threads = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_a970,
                    crate::cell_refs::fields::teswater_return_constant_2(e)
                );
                typed_call!(
                    crate::shader::FAMILY,
                    0x00ba_30f0,
                    crate::shader::tasks::set_thread_stage(
                        e,
                        crate::word_as(threads),
                        crate::word_as(0u32),
                        crate::word_as(stage)
                    )
                );
                let threads = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_a970,
                    crate::cell_refs::fields::teswater_return_constant_2(e)
                );
                typed_call!(
                    crate::shader::FAMILY,
                    0x00ba_3130,
                    crate::shader::tasks::wait_thread_stage(
                        e,
                        crate::word_as(threads),
                        crate::word_as(1u32),
                        crate::word_as(stage)
                    )
                );
            }
            typed_call!(
                crate::main_unit::FAMILY,
                0x0087_1a50,
                crate::main_unit::main_p2::main_update_offscreen_interface(e, crate::word_as(me))
            );
            let covered = COVERING_MENUS
                .into_iter()
                .any(|menu_id| is_menu_visible(e, menu_id, 0));
            if covered {
                typed_call!(
                    crate::main_unit::FAMILY,
                    0x0087_2940,
                    crate::main_unit::main_p2::fn_00872940(e, crate::word_as(me), 0u32)
                );
            } else if typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, 0x011d_ed3cu32)
            ) != 0
            {
                let flag = u32::from(typed_call!(crate::cell_refs::FAMILY, 0x004d_c310, crate::cell_refs::methods::renderer_read_global_multisample_type(e); registers ).u8());
                let manager = typed_call!(
                    crate::game_update::FAMILY,
                    0x004e_3270,
                    crate::game_update::image_space::image_space_manager(e)
                );
                typed_call!(
                    crate::main_unit::FAMILY,
                    0x0087_4b90,
                    crate::main_unit::main_p2::fn_00874b90(
                        e,
                        crate::word_as(me),
                        crate::word_as(manager),
                        crate::word_as(renderer),
                        crate::word_as(flag),
                        0u32
                    )
                );
            }
        } else if e.vcall(player, 0x1d0, &args![]).u32() != 0 {
            let rendered = u32::from(u8::from(typed_call!(
                crate::interface::FAMILY,
                0x0070_79b0,
                crate::interface::interface_cpp_p2::interface_is_in_rendered_menu(e)
            )));
            if e.jg_events() {
                e.site(0x0087_02a9, &[me, 0, rendered, 0]);
            }
            e.call(0x0087_06b0, &args![me, 0u32, rendered, 0u32]);
        }
    }
    if typed_call!(
        crate::scripts::FAMILY,
        0x005d_4a40,
        crate::scripts::commands::fn_005d4a40(e)
    ) == 1
    {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b5_5a10,
            crate::shader::manager::create_debug_shader(e)
        );
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0070_9b40,
        crate::interface::interface_cpp_p2::fn_00709b40(e)
    );
    let holder_value = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, 0x011d_ec64u32)
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0070_28b0,
        crate::interface::interface_cpp::interface_click(
            e,
            crate::word_as(pending_target),
            crate::word_as(holder_value)
        )
    );
    let threads = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_a970,
        crate::cell_refs::fields::teswater_return_constant_2(e)
    );
    typed_call!(
        crate::shader::FAMILY,
        0x00ba_2fa0,
        crate::shader::tasks::wait_threads(e, crate::word_as(threads))
    );
    if typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, 0x011d_ec64u32)
    ) != 0
    {
        let value = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, 0x011d_ec64u32)
        );
        let manager = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0ea0,
            crate::cell_refs::fields::bgsdecalmanager_read_texture_manager(e)
        );
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_da10,
            crate::shader::texture_pool::give_back(
                e,
                crate::word_as(manager),
                crate::word_as(value)
            )
        );
        pointer_set(e, 0x011d_ec64, 0);
    }
    let controls = typed_call!(
        crate::interface::FAMILY,
        0x007f_df30,
        crate::interface::fields::controls_get_instance(e)
    );
    if engine_core::abi::RetVal::into_ret(typed_call!(
        crate::game_update::FAMILY,
        0x00a2_4660,
        crate::game_update::controls::control_state(
            e,
            crate::word_as(controls),
            crate::word_as(0x1eu32),
            1u32
        )
    ))
    .u32()
        != 0
    {
        let controls = typed_call!(
            crate::interface::FAMILY,
            0x007f_df30,
            crate::interface::fields::controls_get_instance(e)
        );
        let pressed = u32::from(typed_call!(
            crate::game_update::FAMILY,
            0x00a2_4180,
            crate::game_update::controls::keyboard_state(
                e,
                crate::word_as(controls),
                crate::word_as(0x9du32),
                0u32
            )
        )) != 0;
        if pressed || byte_flag(e, 0x011d_ea40) {
            let shown = !byte_flag(e, 0x011d_ea40);
            e.set_global(0x011d_ea40, u8::from(shown));
            if shown {
                e.set_global(0x011d_ea44, 0u32);
                let address = typed_call!(
                    crate::multibound::FAMILY,
                    0x0043_d4d0,
                    crate::multibound::getters::setting_value(
                        e,
                        engine_core::Ptr::new(0x011d_eecc)
                    )
                );
                let count = e.mem.u32(address);
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_ce80,
                    crate::game_update::tes_settings::set_word_4_through(
                        e,
                        engine_core::Ptr::new(0x011d_eecc),
                        crate::word_as(count.wrapping_add(1))
                    )
                );
                let address = typed_call!(
                    crate::multibound::FAMILY,
                    0x0043_d4d0,
                    crate::multibound::getters::setting_value(
                        e,
                        engine_core::Ptr::new(0x011d_eecc)
                    )
                );
                let count = e.mem.u32(address);
                let text = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3df0,
                    crate::game_update::readers::setting_string(e, 0x011d_eb04u32)
                );
                e.with_stack(0x104, |e, buffer| {
                    e.call(
                        0x0040_6d00,
                        &args![buffer, 0x104u32, 0x0108_2ca4u32, text, count],
                    );
                    e.call(API_CREATE_DIRECTORY, &args![buffer, 0u32]);
                });
                let address = typed_call!(
                    crate::multibound::FAMILY,
                    0x0043_d4d0,
                    crate::multibound::getters::setting_value(
                        e,
                        engine_core::Ptr::new(0x011d_ee00)
                    )
                );
                let value = e.mem.u32(address);
                typed_call!(FAMILY, 0x0086_d4c0, fn_0086d4c0(e, Ptr::new(TIMER), value));
            } else {
                typed_call!(FAMILY, 0x0086_d4c0, fn_0086d4c0(e, Ptr::new(TIMER), 0));
            }
        } else {
            typed_call!(
                crate::main_unit::FAMILY,
                0x0087_8860,
                crate::main_unit::misc_018::fn_00878860(e, 0u32)
            );
        }
    }
    // The present notification xNVSE patches in (I-8): the seam is kept here.
    e.site(0x0087_055e, &[]);
    engine_core::typed_call!(
        crate::garbage::FAMILY,
        0x00c4_58f0,
        crate::garbage::deferred::trim(e)
    );
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_9530,
        crate::cell_refs::fields::teswater_read_u32_at_200(e, crate::word_as(renderer))
    ) != 0
    {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_b730,
            crate::shader::render_targets::switch_mode(e)
        );
    }
    if pending_target != 0 {
        let manager = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0ea0,
            crate::cell_refs::fields::bgsdecalmanager_read_texture_manager(e)
        );
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_da10,
            crate::shader::texture_pool::give_back(
                e,
                crate::word_as(manager),
                crate::word_as(pending_target)
            )
        );
    }
    let holder_value = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, SCENE_GRAPH_HOLDER)
    );
    typed_call!(
        crate::culling::FAMILY,
        0x00c5_1f20,
        crate::culling::scene_graph::camera_under_first_child(e, crate::word_as(holder_value))
    );
    e.call(0x004a_03c0, &args![renderer]);
    if processor_count(e) > 1 {
        typed_call!(
            crate::ai::FAMILY,
            0x008c_80e0,
            crate::ai::run_008c7790::set_second_flag(e, 0u8)
        );
    }
}

/// This unit's typed functions, by exe address.
#[rustfmt::skip]
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0086_a480, shader_timer(i32) -> f32),
        entry!(0x0086_a530, fn_0086a530()),
        entry!(0x0086_a580, fn_0086a580(u32, u32, u32) -> i32),
        entry!(0x0086_a820, fn_0086a820() -> u32),
        entry!(0x0086_a830, fn_0086a830(u32, u32) -> u8),
        entry!(0x0086_a850, main(u32, u32, u32, u32) -> u32),
        entry!(0x0086_ba10, fn_0086ba10(Ptr) -> bool),
        entry!(0x0086_ba60, fn_0086ba60(Ptr, u32, u32) -> bool),
        entry!(0x0086_ba90, fn_0086ba90(Ptr) -> bool),
        entry!(0x0086_bae0, fn_0086bae0(Ptr, u32, u32) -> u32),
        entry!(0x0086_bb20, fn_0086bb20(Ptr, u32) -> bool),
        entry!(0x0086_bb70, fn_0086bb70(Ptr, u32) -> u32),
        entry!(0x0086_bbd0, fn_0086bbd0(Ptr, u32, u32) -> u32),
        entry!(0x0086_bc10, fn_0086bc10(Ptr, u32) -> bool),
        entry!(0x0086_bc60, fn_0086bc60(Ptr, u32) -> u32),
        entry!(0x0086_bcc0, fn_0086bcc0(u8)),
        entry!(0x0086_bcd0, fn_0086bcd0(u32)),
        entry!(0x0086_bce0, fn_0086bce0(u32)),
        entry!(0x0086_bd00, fn_0086bd00()),
        entry!(0x0086_bd40, fn_0086bd40(Ptr, u32) -> Ptr),
        entry!(0x0086_bd70, fn_0086bd70()),
        entry!(0x0086_bd90, fn_0086bd90(u32)),
        entry!(0x0086_bda0, fn_0086bda0(Ptr)),
        entry!(0x0086_bdd0, fn_0086bdd0()),
        entry!(0x0086_bde0, fn_0086bde0(u32)),
        entry!(0x0086_bdf0, fn_0086bdf0() -> u8),
        entry!(0x0086_be30, fn_0086be30(u32)),
        entry!(0x0086_be80, fn_0086be80(u32)),
        entry!(0x0086_be90, fn_0086be90(u32)),
        entry!(0x0086_bea0, fn_0086bea0(u8)),
        entry!(0x0086_beb0, fn_0086beb0()),
        entry!(0x0086_bee0, fn_0086bee0(Ptr, u32) -> Ptr),
        entry!(0x0086_bf10, fn_0086bf10(Ptr, u32) -> Ptr),
        entry!(0x0086_bf40, fn_0086bf40(Ptr, u32) -> Ptr),
        entry!(0x0086_bf70, main_shader_init()),
        entry!(0x0086_bff0, fn_0086bff0(u32)),
        entry!(0x0086_c000, fn_0086c000(u8)),
        entry!(0x0086_c010, fn_0086c010()),
        entry!(0x0086_c0c0, fn_0086c0c0() -> f32),
        entry!(0x0086_c0d0, fn_0086c0d0() -> f32),
        entry!(0x0086_c0e0, fn_0086c0e0() -> f32),
        entry!(0x0086_c0f0, fn_0086c0f0() -> f32),
        entry!(0x0086_c100, fn_0086c100() -> f32),
        entry!(0x0086_c110, fn_0086c110() -> f32),
        entry!(0x0086_c120, fn_0086c120() -> f32),
        entry!(0x0086_c130, fn_0086c130() -> f32),
        entry!(0x0086_c140, fn_0086c140(f32)),
        entry!(0x0086_c150, fn_0086c150(f32)),
        entry!(0x0086_c160, main_main(Ptr, u32, u32) -> Ptr),
        entry!(0x0086_c600, bs_packed_task_queue_thread_begin_input(Ptr)),
        entry!(0x0086_c620, fn_0086c620(Ptr, u32, u32) -> Ptr),
        entry!(0x0086_c6a0, fn_0086c6a0(Ptr, u32, u32) -> Ptr),
        entry!(0x0086_c6e0, fn_0086c6e0(Ptr)),
        entry!(0x0086_c750, fn_0086c750(Ptr)),
        entry!(0x0086_c790, fn_0086c790(u32)),
        entry!(0x0086_c850, fn_0086c850(Ptr, u32) -> Ptr),
        entry!(0x0086_c880, fn_0086c880(Ptr)),
        entry!(0x0086_cd80, fn_0086cd80()),
        entry!(0x0086_cdd0, fn_0086cdd0(Ptr)),
        entry!(0x0086_cdf0, fn_0086cdf0()),
        entry!(0x0086_ce40, fn_0086ce40(Ptr)),
        entry!(0x0086_cf00, fn_0086cf00(Ptr, u32)),
        entry!(0x0086_cf20, main_init_tes(Ptr, u32)),
        entry!(0x0086_d470, fn_0086d470() -> u32),
        entry!(0x0086_d480, fn_0086d480() -> u32),
        entry!(0x0086_d4c0, fn_0086d4c0(Ptr, u32)),
        entry!(0x0086_d500, fn_0086d500(Ptr)),
        entry!(0x0086_d590, main_init_scene_graph(Ptr)),
        entry!(0x0086_e3f0, fn_0086e3f0(Ptr, u16, u16, u32) -> u32),
        entry!(0x0086_e420, fn_0086e420(Ptr, u32, f32, f32, f32, f32) -> u32),
        entry!(0x0086_e460, fn_0086e460(Ptr, u32, u16, f32, f32, f32, f32) -> u32),
        entry!(0x0086_e4b0, fn_0086e4b0(Ptr)),
        entry!(0x0086_e4d0, fn_0086e4d0(u32)),
        entry!(0x0086_e4e0, fn_0086e4e0(u32)),
        entry!(0x0086_e500, fn_0086e500(u8)),
        entry!(0x0086_e510, fn_0086e510(u8)),
        entry!(0x0086_e520, fn_0086e520(u32)),
        entry!(0x0086_e540, fn_0086e540() -> u8),
        entry!(0x0086_e560, fn_0086e560() -> u8),
        entry!(0x0086_e580, fn_0086e580() -> u8),
        entry!(0x0086_e5a0, fn_0086e5a0() -> u8),
        entry!(0x0086_e5c0, fn_0086e5c0() -> u8),
        entry!(0x0086_e5e0, fn_0086e5e0() -> u8),
        entry!(0x0086_e600, fn_0086e600() -> u8),
        entry!(0x0086_e620, fn_0086e620(u32)),
        entry!(0x0086_e630, fn_0086e630(u32)),
        entry!(0x0086_e650, fn_0086e650(Ptr)),
        entry!(0x0086_ef30, fn_0086ef30()),
        entry!(0x0086_ef40, fn_0086ef40()),
        entry!(0x0086_ef60, fn_0086ef60() -> u8),
        entry!(0x0086_ef70, fn_0086ef70(Ptr) -> u8),
        entry!(0x0086_ef90, fn_0086ef90()),
        entry!(0x0086_efa0, fn_0086efa0() -> u8),
        entry!(0x0086_efe0, fn_0086efe0(Ptr)),
        entry!(0x0086_f160, fn_0086f160(f32)),
        entry!(0x0086_f170, fn_0086f170(f32)),
        entry!(0x0086_f180, fn_0086f180(f32)),
        entry!(0x0086_f190, fn_0086f190(Ptr)),
        entry!(0x0086_f260, fn_0086f260(Ptr)),
        entry!(0x0086_f330, fn_0086f330()),
        entry!(0x0086_f390, main_on_idle_poll_controls(Ptr)),
        entry!(0x0086_f450, main_on_idle_handle_menu_background(Ptr)),
        entry!(0x0086_f640, fn_0086f640(Ptr)),
        entry!(0x0086_f6a0, main_update_non_render_safe_ai_tasks(Ptr)),
        entry!(0x0086_f830, fn_0086f830(f32)),
        entry!(0x0086_f840, fn_0086f840(Ptr) -> u8),
        entry!(0x0086_f860, fn_0086f860() -> u8),
        entry!(0x0086_f890, main_on_idle_update_process_lists(Ptr)),
        entry!(0x0086_ff70, fn_0086ff70(Ptr)),
    ]
}
