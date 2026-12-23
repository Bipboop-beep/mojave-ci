//! The debug console unit (the Xbox PDB's `fallout/interface/menuconsole` source), its first
//! part: the console's constructor, its compiler set-up, the singleton, two small members, the
//! line redraw, the visibility toggle and the menu-mode entry. The translation is
//! engine-fallout-interface's `menuconsole.rs`, which these functions replace at the same
//! addresses.
//!
//! **Native.** The console singleton and the console's own fields are read and written in
//! place; the interface manager is the interface unit's [`in_place`] helper.
//!
//! **Floats.** The main thread's precision: the font height is a float truncated by `_ftol2`.

use super::interface_cpp::in_place;
use engine_core::prelude::*;

/// `iConsoleVisibleLines:Menu`.
const CONSOLE_VISIBLE_LINES: u32 = 0x011d_8cfc;
/// The float `DebugText::Print` takes as its 6th argument, the `"|"` cursor and the empty string.
const PRINT_FLOAT_ARGUMENT: u32 = 0x0101_2054;
const CURSOR_TEXT: u32 = 0x0106_fd64;
const EMPTY_STRING: u32 = 0x0101_1584;
/// `MenuConsole::pInstance`.
const CONSOLE_INSTANCE: u32 = 0x011d_8ce8;
/// `iConsoleFont:Menu`, `iConsoleTextXPos:Menu` and `iConsoleTextYPos:Menu`.
const CONSOLE_FONT: u32 = 0x011d_8d38;
const CONSOLE_TEXT_X: u32 = 0x011d_8d44;
const CONSOLE_TEXT_Y: u32 = 0x011d_8d08;

layout! {
    /// `MenuConsole` (Xbox PDB), 0x914 bytes (same on PC).
    pub struct MenuConsole: 0x914 {
        /// `pConsoleCompiler` (Xbox PDB): `ScriptCompiler*`.
        0x00 pConsoleCompiler: Ptr,
        /// `iInputsPos` (Xbox PDB): position in the command history.
        0x1C iInputsPos: i32,
        /// `iLastString` (Xbox PDB): the index of the last line shown.
        0x24 iLastString: i32,
        /// `iConsoleLineSpacing` (Xbox PDB).
        0x2C iConsoleLineSpacing: i32,
        /// `iConsoleXPos` (Xbox PDB).
        0x30 iConsoleXPos: i32,
        /// `iConsoleYPos` (Xbox PDB).
        0x34 iConsoleYPos: i32,
        /// `cVisible` (Xbox PDB): 0 hidden, 1 visible, 2 visible while a
        /// menu that takes the keyboard is open.
        0x38 cVisible: i8,
        /// `bIsActive` (Xbox PDB).
        0x39 bIsActive: bool,
        /// `bRecordingBatch` (Xbox PDB).
        0x3A bRecordingBatch: bool,
        /// `iRecordingLineCount` (Xbox PDB).
        0x3C iRecordingLineCount: i32,
        /// `cRecording` (Xbox PDB): 20 lines of 100 bytes.
        0x40 cRecording: u8,
    }
}

/// The lists inside the console: `xStrings` (the lines shown) at +4 and `xInputs` (the commands
/// typed) at +0x10.
const STRINGS_LIST: u32 = 0x04;
const INPUTS_LIST: u32 = 0x10;

/// The `Font` array (`[0x011f33f8]`, `005bd5b0`).
const FONT_ARRAY: u32 = 0x011f_33f8;

/// Value of an integer `Setting` (`0043d4d0` in place: its value at +4, 0 without a setting).
fn setting_int(e: &Engine, setting: u32) -> i32 {
    if setting == 0 {
        0
    } else {
        e.mem.i32(setting.wrapping_add(4))
    }
}

/// The console's position as the two floats `Print` takes.
pub(crate) fn console_position(e: &Engine, this: Ptr<MenuConsole>) -> (f32, f32) {
    (
        e.get(this, MenuConsole::iConsoleXPos) as f32,
        e.get(this, MenuConsole::iConsoleYPos) as f32,
    )
}

/// `DebugText::Instance(1)->Print(text, x, y, 1, -1, <float>, font, 0)`: writes a line of text
/// at the console's position.
fn debug_text_print(e: &mut Engine, text: u32, x: f32, y: f32, font: u32) {
    let instance = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_d9e0,
        crate::dispatch::debug_text::instance(e, 1u8)
    );
    let argument: f32 = e.global(PRINT_FLOAT_ARGUMENT);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_f8b0,
        crate::dispatch::debug_queue::print(
            e,
            crate::word_as(instance),
            crate::word_as(text),
            crate::word_as(x),
            crate::word_as(y),
            crate::word_as(1u32),
            crate::word_as(-1i32),
            crate::word_as(argument),
            crate::word_as(font),
            Ptr::new(0)
        )
    );
}

// Typed from 0071af10
pub fn fn_0071af10(e: &mut Engine, this: Ptr<MenuConsole>) -> Ptr<MenuConsole> {
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0048_f200,
        crate::animation::anim_object::list_construct(
            e,
            crate::word_as(this.addr() + STRINGS_LIST)
        )
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0048_f200,
        crate::animation::anim_object::list_construct(e, crate::word_as(this.addr() + INPUTS_LIST))
    );
    e.set(this, MenuConsole::bIsActive, false);
    e.set(this, MenuConsole::pConsoleCompiler, Ptr::NULL);
    e.set(this, MenuConsole::iLastString, 0);
    e.set(this, MenuConsole::cVisible, 0);
    e.set(this, MenuConsole::iInputsPos, 0);
    let font = setting_int(e, CONSOLE_FONT);
    // `005bd5b0` and `005bd5c0` (in place): the font array's element.
    let fonts = e.mem.u32(FONT_ARRAY);
    let font_object = e
        .mem
        .u32(fonts.wrapping_add((font - 1).wrapping_mul(4) as u32));
    // `005bd580` (in place): the object's float at +0x38, or 0.0 without one.
    let height_at = e.mem.u32(font_object.wrapping_add(0x38));
    let height = if height_at == 0 {
        0.0
    } else {
        e.mem.f32(height_at)
    };
    let height = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, f64::from(height))
    ))
    .i32();
    e.set(
        this,
        MenuConsole::iConsoleLineSpacing,
        height.wrapping_add(3),
    );
    let x = setting_int(e, CONSOLE_TEXT_X);
    e.set(this, MenuConsole::iConsoleXPos, x);
    let y = setting_int(e, CONSOLE_TEXT_Y);
    e.set(this, MenuConsole::iConsoleYPos, y);
    e.set(this, MenuConsole::bRecordingBatch, false);
    e.set(this, MenuConsole::iRecordingLineCount, 0);
    // The output file name (+0x810, 260 bytes) is cleared (`00403d30`, in place).
    for offset in (0..0x104u32).step_by(4) {
        e.mem.set_u32(this.addr() + 0x810 + offset, 0);
    }
    this
}

// Typed from 0071b0e0
/// `MenuConsole::Init` (Xbox PDB): creates the console's `ScriptCompiler`.
pub fn menu_console_init(e: &mut Engine, this: Ptr<MenuConsole>) {
    let memory = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 1u32)
    )
    .addr();
    let compiler = if memory != 0 {
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005a_ea50,
            crate::scripts::tesscriptcompiler::script_compiler_script_compiler(
                e,
                crate::word_as(memory)
            )
        )
        .addr()
    } else {
        0
    };
    e.set(this, MenuConsole::pConsoleCompiler, Ptr::new(compiler));
}

// Typed from 0071b160
pub fn menu_console_instance(e: &mut Engine, create: u8) -> Ptr<MenuConsole> {
    let existing = e.mem.u32(CONSOLE_INSTANCE);
    if existing != 0 || create == 0 {
        return Ptr::new(e.mem.u32(CONSOLE_INSTANCE));
    }
    let memory = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x914u32)
    )
    .addr();
    let console = if memory != 0 {
        typed_call!(super::FAMILY, 0x0071_af10, fn_0071af10(e, Ptr::new(memory))).addr()
    } else {
        0
    };
    e.mem.set_u32(CONSOLE_INSTANCE, console);
    typed_call!(
        super::FAMILY,
        0x0071_b0e0,
        menu_console_init(e, Ptr::new(console))
    );
    Ptr::new(e.mem.u32(CONSOLE_INSTANCE))
}

// Typed from 0071d010
pub fn fn_0071d010(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr() + 0x20, value);
}

// Typed from 0071d380
pub fn fn_0071d380(e: &mut Engine, this: Ptr<MenuConsole>, delta: i32) {
    // `0044ddc0` (in place): the word at +8 of the strings list, its count.
    let strings = this.addr() + STRINGS_LIST;
    let count = e.mem.u32(strings.wrapping_add(8)) as i32;
    let mut target = e.get(this, MenuConsole::iLastString).wrapping_add(delta);
    if target > count {
        target = count;
    }
    let visible = setting_int(e, CONSOLE_VISIBLE_LINES);
    if target - visible <= 0 {
        target = visible;
    }
    if target > count {
        target = count;
    }
    e.set(this, MenuConsole::iLastString, target);
}

// Typed from 0071d620
pub fn fn_0071d620(e: &mut Engine, this: Ptr<MenuConsole>, state: i8) {
    let old = e.get(this, MenuConsole::cVisible);
    e.set(this, MenuConsole::cVisible, state);
    if (state > 0) == (old > 0) {
        return;
    }
    if state > 0 {
        typed_call!(
            leaf::FAMILY,
            0x0040_fbe0,
            engine_core::typed::leaf::nothing(e)
        );
        let interface = in_place::manager(e);
        let (x, y) = console_position(e, this);
        if engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_23a0,
            crate::interface::interface_cpp::fn_007023a0(e, crate::word_as(interface))
        ) {
            let font = setting_int(e, CONSOLE_FONT);
            debug_text_print(e, CURSOR_TEXT, x, y, font as u32);
            let count = e.mem.u32(this.addr() + STRINGS_LIST + 8) as i32;
            typed_call!(super::FAMILY, 0x0071_d380, fn_0071d380(e, this, count));
        } else {
            debug_text_print(e, EMPTY_STRING, x, y, 0);
        }
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_d410,
            crate::interface::menu_console::menu_console_refresh_lines(e, crate::word_as(this))
        );
    } else {
        typed_call!(
            leaf::FAMILY,
            0x0040_fbe0,
            engine_core::typed::leaf::nothing(e)
        );
        let instance = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_d9e0,
            crate::dispatch::debug_text::instance(e, 1u8)
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_de80,
            crate::dispatch::debug_text::clear_entries(e, instance)
        );
        let interface = in_place::manager(e);
        typed_call!(
            super::FAMILY,
            0x0071_d750,
            fn_0071d750(e, Ptr::new(interface))
        );
    }
}

// Typed from 0071d750
/// Clears the dword at +0xF0 of the `Interface` (set when the console is hidden).
pub fn fn_0071d750(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr() + 0xf0, 0);
}

/// The `TES` singleton pointer variable (`00457070` returns the current cell).
const TES_SINGLETON: u32 = 0x011d_ea10;
/// `"{unknown}"`.
const UNKNOWN_NAME: u32 = 0x0101_20d8;
/// The `Setting` byte (`00408d60` returns its pointer) that makes `dump textures` list menu
/// textures too.
const DUMP_MENU_TEXTURES: u32 = 0x011d_ec98;
const TEXTURES_FILE_NAME: u32 = 0x0106_fe78;
const TEXTURES_FILE_FAILED: u32 = 0x0106_fe4c;
const TEXTURES_HEADER_FORMAT: u32 = 0x0106_fde8;
const TEXTURES_FOOTER_FORMAT: u32 = 0x0106_fda8;
const TEXTURES_DUMPED_MESSAGE: u32 = 0x0106_fd68;
/// Run-time type descriptor of the texture class `00456510`'s items are checked against
/// (`0043b300(descriptor, item)`).
const TEXTURE_TYPE: u32 = 0x011f_444c;
/// `snprintf`, `strlen` and the file's constructor, write and close.
const SNPRINTF: u32 = 0x0040_6d00;
/// Writes a line to the console through the console singleton (cdecl: format, arguments).
const PRINT_TO_CONSOLE: u32 = 0x0070_3c00;

/// `0059bb30` (in place): the word at +0x24.
fn word_at_24(e: &Engine, this: u32) -> u32 {
    e.mem.u32(this.wrapping_add(0x24))
}

/// `0055b980` (in place): the word at +0x2c, a list node's next.
fn next_node(e: &Engine, node: u32) -> u32 {
    e.mem.u32(node.wrapping_add(0x2c))
}

/// `00408da0` (in place): the text of the string at `string + 4`, or the exe's empty string
/// (`01011584`) when it has none.
fn string_text(e: &Engine, string: u32) -> u32 {
    let text = e.mem.u32(string.wrapping_add(4));
    if text == 0 {
        EMPTY_STRING
    } else {
        text
    }
}

// Typed from 0071d800
/// `MenuConsole::DumpTextures` (Xbox PDB): collects up to 200 loaded textures from the texture
/// list (the ones `0071dca0` does not reject, unless the `DUMP_MENU_TEXTURES` setting is on) and
/// writes a header with the current cell, grid and worldspace to `textures.txt`, then reports the
/// result on the console.
///
/// Faithful to the code: the position search for the slot reads the occupied slots without
/// comparing anything, so the first empty slot is always the one taken (the list is not sorted);
/// the per-texture loop rewrites the header buffer instead of formatting a line; and the total
/// memory reported is always 0.
pub fn menu_console_dump_textures(e: &mut Engine, this: Ptr<MenuConsole>) {
    // The exe's frame (`SUB ESP,0x770` under the exception record, then the record link): the
    // texture slots at `EBP-0x32c` (+0x454), the text buffer at `EBP-0x754` (+0x2c).
    e.with_stack(0x780, |e, frame| {
        let slots = frame.addr() + 0x454;
        // `00403d30` (in place): zeroes the 200 slots.
        for i in 0..200u32 {
            e.mem.set_u32(slots.wrapping_add(4 * i), 0);
        }
        let mut node = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_6510,
            crate::game_update::tes_helpers::dump_word(e)
        );
        while node != 0 {
            if engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0043_b300,
                crate::draw_f::helpers::is_kind_of(
                    e,
                    crate::word_as(TEXTURE_TYPE),
                    crate::word_as(node)
                )
            ) {
                let texture = node;
                let size = word_at_24(e, texture);
                if size != 0 {
                    // `00408d60` (in place): the setting's byte at +4.
                    let include_menu_textures = e.mem.u8(DUMP_MENU_TEXTURES.wrapping_add(4)) != 0;
                    if include_menu_textures || !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::main_unit::FAMILY, 0x0071_dca0, crate::main_unit::debug_text_texture::debug_text_texture_is_menu_texture(e, crate::word_as(this), crate::word_as(texture)))).bool()
                    {
                        let mut position = -1i32;
                        let mut i = 0i32;
                        while i < 200 && position == -1 {
                            let slot = e.mem.u32(slots.wrapping_add(4 * i as u32));
                            if slot == 0 {
                                position = i;
                            } else {
                                // `0059bb30` (in place): read and dropped.
                                let _ = word_at_24(e, slot);
                            }
                            i += 1;
                        }
                        if position != -1 {
                            let mut j = 199i32;
                            while position < j {
                                let moved = e.mem.u32(slots.wrapping_add(4 * (j - 1) as u32));
                                e.mem.set_u32(slots.wrapping_add(4 * j as u32), moved);
                                j -= 1;
                            }
                            e.mem
                                .set_u32(slots.wrapping_add(4 * position as u32), texture);
                        }
                    }
                }
            }
            node = next_node(e, node);
        }
        let memory = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x158u32)
        )
        .addr();
        let file = if memory != 0 {
            engine_core::typed_call!(
                crate::archives::FAMILY,
                0x00b0_0260,
                crate::archives::files::construct(
                    e,
                    crate::word_as(memory),
                    crate::word_as(TEXTURES_FILE_NAME),
                    1u32,
                    0x1000u32,
                    1u8
                )
            )
            .addr()
        } else {
            0
        };
        if file == 0 || !e.vcall(file, 0x20, &args![0u32, 0u32]).bool() {
            e.call(PRINT_TO_CONSOLE, &args![TEXTURES_FILE_FAILED]);
            return;
        }
        let total_memory = 0u32;
        let tes: u32 = e.global(TES_SINGLETON);
        // The worldspace name of the current cell, or "{unknown}".
        let world_name = if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_7070,
            crate::cell_refs::tes::tes_get_current_cell(e, crate::word_as(tes))
        ) != 0
        {
            let cell = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_7070,
                crate::cell_refs::tes::tes_get_current_cell(e, crate::word_as(tes))
            );
            if engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_ddd0,
                crate::cell_refs::cell_members::world_space(e, crate::word_as(cell))
            ) != 0
            {
                let cell = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_7070,
                    crate::cell_refs::tes::tes_get_current_cell(e, crate::word_as(tes))
                );
                let world = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_ddd0,
                    crate::cell_refs::cell_members::world_space(e, crate::word_as(cell))
                );
                string_text(e, world.wrapping_add(0x18))
            } else {
                UNKNOWN_NAME
            }
        } else {
            UNKNOWN_NAME
        };
        // The name of the current cell, or "{unknown}".
        let cell_name = if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_7070,
            crate::cell_refs::tes::tes_get_current_cell(e, crate::word_as(tes))
        ) != 0
        {
            let cell = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_7070,
                crate::cell_refs::tes::tes_get_current_cell(e, crate::word_as(tes))
            );
            string_text(e, cell.wrapping_add(0x18))
        } else {
            UNKNOWN_NAME
        };
        // `0045cd60` (in place): the word at +0x28.
        let grid_y = e.mem.u32(tes.wrapping_add(0x28));
        let grid_x = word_at_24(e, tes);
        let buffer = frame.addr() + 0x2c;
        e.call(
            SNPRINTF,
            &args![
                buffer,
                0x400u32,
                TEXTURES_HEADER_FORMAT,
                cell_name,
                grid_x,
                grid_y,
                world_name
            ],
        );
        let length = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0044_a670,
            crate::forms::debug_string::text_length(e, crate::word_as(buffer))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_3180,
            crate::forms::file_records::bs_file_update_bsfile_write(
                e,
                crate::word_as(file),
                crate::word_as(buffer),
                crate::word_as(length)
            )
        );
        let mut i = 0u32;
        while i < 200 {
            let texture = e.mem.u32(slots.wrapping_add(4 * i));
            if texture == 0 {
                break;
            }
            // `0059bb30` (in place): read and dropped.
            let _ = word_at_24(e, texture);
            let name = e.vcall(texture, 0x9c, &args![]).u32();
            // The name characters are written into the buffer (`0043b1b0`).
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b1b0,
                crate::dispatch::forward::modelloader_forward(e, crate::word_as(name))
            );
            let length = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0044_a670,
                crate::forms::debug_string::text_length(e, crate::word_as(buffer))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_3180,
                crate::forms::file_records::bs_file_update_bsfile_write(
                    e,
                    crate::word_as(file),
                    crate::word_as(buffer),
                    crate::word_as(length)
                )
            );
            i += 1;
        }
        e.call(
            SNPRINTF,
            &args![buffer, 0x400u32, TEXTURES_FOOTER_FORMAT, total_memory],
        );
        let length = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0044_a670,
            crate::forms::debug_string::text_length(e, crate::word_as(buffer))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_3180,
            crate::forms::file_records::bs_file_update_bsfile_write(
                e,
                crate::word_as(file),
                crate::word_as(buffer),
                crate::word_as(length)
            )
        );
        engine_core::typed_call!(
            crate::archives::FAMILY,
            0x00af_fd10,
            crate::archives::files::close(e, crate::word_as(file))
        );
        e.call(PRINT_TO_CONSOLE, &args![TEXTURES_DUMPED_MESSAGE]);
    });
}

/// `MenuConsole::PrintLine` (Xbox PDB): `printf`-style line written to the console; `arguments`
/// are the words after the format string. Cdecl, `this` is the first stack word. The temporary
/// `BSStringT` the original constructs and destroys is never used and is kept for its calls.
pub fn menu_console_print_line(
    e: &mut Engine,
    this: Ptr<MenuConsole>,
    format: u32,
    arguments: &[u32],
) {
    e.with_stack(0x1c, |e, frame| {
        let scratch = frame.addr() + 0x8;
        // `004037b0` (in place): the empty string.
        in_place::empty_string(e, scratch);
        // The `va_list` is a copy of the argument words.
        let words = arguments.len().max(1);
        let list = e.mem.alloc(4 * super::word(words));
        for (i, word) in arguments.iter().enumerate() {
            e.mem.set_u32(list + 4 * super::word(i), *word);
        }
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_d0a0,
            crate::interface::menu_console::fn_0071d0a0(
                e,
                crate::word_as(this),
                crate::word_as(format),
                crate::word_as(list)
            )
        );
        e.mem.free(list);
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(scratch))
        );
    });
}

// Typed from 0071d030
/// Registry form of [`menu_console_print_line`]: words are `this`, the format, then the
/// arguments.
pub fn print_line_entry(e: &mut Engine, words: &[u32]) -> Ret {
    menu_console_print_line(e, Ptr::new(words[0]), words[1], &words[2..]);
    Ret::default()
}

/// `iConsoleHistorySize:Menu`.
const CONSOLE_HISTORY_SIZE: u32 = 0x011d_8cf0;

// Typed from 0071d0a0
/// `MenuConsole::Print` (Xbox PDB): formats `format` with the `va_list` at `arguments`, wraps the
/// text with the console font to the console width and appends each wrapped line to the list of
/// lines shown (dropping the oldest lines above `iConsoleHistorySize`). Redraws when the view was
/// following the last line.
///
/// It does nothing while the console singleton check `00705ea0` holds and the `0070edf0` check
/// fails.
pub fn fn_0071d0a0(e: &mut Engine, this: Ptr<MenuConsole>, format: u32, arguments: u32) {
    // JIP LN NVSE's G35 at `0x0071D0D2` (group GA's row and handler, a fix row:
    // `SafeWrite16(0x71D0D2, 0x1BEB)`, a jump to 0x71D0EF): an answer skips both tests, so the
    // line is printed while the loading menu is up too. One load while JIP's fixes are not in.
    let print_while_loading = e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0
        && e.site(0x0071_d0d2, &[this.addr()]).is_some();
    if !print_while_loading
        && engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_5ea0,
            crate::interface::interface_cpp_p2::interface_is_in_game_loading_menu_open(e)
        )
        && !engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_edf0,
            crate::dispatch::xui::xui_up(e)
        )
    {
        return;
    }
    // The exe's frame (`SUB ESP,0x840` under the exception record, then `ESI` and the record
    // link): the text at `EBP-0x1c` (+0x838), the width at `EBP-0x828` (+0x2c), the word at
    // `EBP-0x10` (+0x844; the exe stores 0 at 0071d12c and with_stack zeroes it, and 00a160c0
    // reads it at 00a1616a), the line buffer at `EBP-0x824` (+0x30, 0x808 bytes up to the
    // text; the copy is not bounded), the line at `EBP-0x83c` (+0x18), the removed line at
    // `EBP-0x848` (+0xc).
    e.with_stack(0x854, |e, frame| {
        let text = frame.addr() + 0x838;
        // `004037b0` (in place): the empty string.
        in_place::empty_string(e, text);
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_6f90,
            crate::magic::effect_processing::query_string_assign(
                e,
                crate::word_as(text),
                crate::word_as(format),
                crate::word_as(arguments)
            )
        );
        let c_text = e.mem.u32(text);
        typed_call!(
            super::FAMILY,
            0x0071_dd90,
            super::unplaced_a_012::log_append_line(e, this.cast(), Ptr::new(c_text))
        );
        let size = frame.addr() + 0x2c;
        e.mem.set_u32(size, 0x4b0);
        let in_out_word = frame.addr() + 0x844;
        let font = setting_int(e, CONSOLE_FONT);
        // `005bd5b0` and `005bd5c0` (in place): the font array's element.
        let fonts = e.mem.u32(FONT_ARRAY);
        let font_object = e
            .mem
            .u32(fonts.wrapping_add((font - 1).wrapping_mul(4) as u32));
        let lines = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a1_60c0, crate::dispatch::text_layout::line_break_text(e, crate::word_as(font_object), crate::word_as(text), crate::word_as(size), crate::word_as(in_out_word), 0, crate::word_as(0u32)); words font_object, text, size, in_out_word, 0u32, 0u32);
        if lines == 0 {
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_37d0,
                crate::magic::lifecycle::destruct(e, crate::word_as(text))
            );
            return;
        }
        // The wrapped text, with a NUL after each line, is copied into the stack buffer (the
        // exe does not bound the copy).
        let length = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_48e0,
            crate::magic::methods::effectitem_query_offset(e, crate::word_as(text))
        );
        let buffer = frame.addr() + 0x30;
        for i in 0..=length {
            let c_text = e.mem.u32(text);
            let byte = e.mem.u8(c_text.wrapping_add(i));
            e.mem.set_u8(buffer.wrapping_add(i), byte);
        }
        let mut cursor = buffer;
        let strings = this.addr() + STRINGS_LIST;
        for index in 0..lines {
            let mut was_last = false;
            // `0044ddc0` (in place): the list's count at +8.
            let count = e.mem.u32(strings.wrapping_add(8)) as i32;
            if e.get(this, MenuConsole::iLastString) == count {
                was_last = true;
            }
            let line = frame.addr() + 0x18;
            in_place::empty_string(e, line);
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0043_8390,
                crate::extra_data::object_templates::fn_00438390(
                    e,
                    crate::word_as(line),
                    crate::word_as(cursor)
                )
            );
            // Appends the line to the list.
            typed_call!(
                super::FAMILY,
                0x0071_df60,
                super::unplaced_a_012::string_list_push_back(e, Ptr::new(strings), Ptr::new(line))
            );
            if was_last {
                let count = e.mem.u32(strings.wrapping_add(8)) as i32;
                e.set(this, MenuConsole::iLastString, count);
            }
            loop {
                let count = e.mem.u32(strings.wrapping_add(8)) as i32;
                let limit = setting_int(e, CONSOLE_HISTORY_SIZE);
                if count <= limit {
                    break;
                }
                // Removes the first line into a temporary string.
                let removed = frame.addr() + 0xc;
                typed_call!(
                    super::FAMILY,
                    0x0071_dfa0,
                    super::unplaced_a_012::string_list_pop_head(
                        e,
                        Ptr::new(strings),
                        Ptr::new(removed)
                    )
                );
                engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0040_37d0,
                    crate::magic::lifecycle::destruct(e, crate::word_as(removed))
                );
                let last = e.get(this, MenuConsole::iLastString);
                e.set(this, MenuConsole::iLastString, last - 1);
            }
            if index + 1 < lines {
                // On to the next NUL-separated line.
                while e.mem.i8(cursor) != 0 {
                    cursor = cursor.wrapping_add(1);
                }
                cursor = cursor.wrapping_add(1);
            }
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_37d0,
                crate::magic::lifecycle::destruct(e, crate::word_as(line))
            );
        }
        let count = e.mem.u32(strings.wrapping_add(8)) as i32;
        if e.get(this, MenuConsole::iLastString) == count {
            typed_call!(
                super::FAMILY,
                0x0071_d410,
                menu_console_refresh_lines(e, this)
            );
        }
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(text))
        );
    });
}

// Typed from 0071d410
pub fn menu_console_refresh_lines(e: &mut Engine, this: Ptr<MenuConsole>) {
    let strings = this.addr() + STRINGS_LIST;
    // `00559450` (in place): the strings list's first node.
    let mut node = e.mem.u32(strings);
    let visible = setting_int(e, CONSOLE_VISIBLE_LINES);
    let spacing = e.get(this, MenuConsole::iConsoleLineSpacing);
    let mut y = e.get(this, MenuConsole::iConsoleYPos) - visible * spacing;
    let last = e.get(this, MenuConsole::iLastString);
    let mut index = last - setting_int(e, CONSOLE_VISIBLE_LINES);
    while index < 0 {
        let (x, _) = console_position(e, this);
        debug_text_print(e, 0, x, y as f32, 0);
        index += 1;
        y += e.get(this, MenuConsole::iConsoleLineSpacing);
    }
    let mut skipped = 0;
    while skipped < index {
        // `007b52d0` (in place): a node's next, its first word.
        node = e.mem.u32(node);
        skipped += 1;
    }
    while index < last {
        let font = setting_int(e, CONSOLE_FONT);
        // `006317a0` (in place): the address of a node's item, its +8.
        let data = node.wrapping_add(8);
        // `00559450` (in place): the string's characters.
        let line = e.mem.u32(data);
        let (x, _) = console_position(e, this);
        debug_text_print(e, line, x, y as f32, font as u32);
        node = e.mem.u32(node);
        index += 1;
        y += e.get(this, MenuConsole::iConsoleLineSpacing);
    }
}

// Typed from 0071d580
pub fn menu_console_toggle_visible(e: &mut Engine, this: Ptr<MenuConsole>) -> u8 {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_8b70,
        crate::shader::base_property::toggle_console(e)
    );
    let state = e.get(this, MenuConsole::cVisible);
    if state == 0 {
        typed_call!(super::FAMILY, 0x0071_d620, fn_0071d620(e, this, 1));
        return 1;
    }
    if state == 1 {
        let interface = in_place::manager(e);
        if typed_call!(
            super::FAMILY,
            0x0070_ecf0,
            super::unplaced_a_012::has_flag_bit2_at_14c(e, Ptr::new(interface))
        ) {
            let interface = in_place::manager(e);
            // `00714f70` (in place): the enter stack's entry.
            if in_place::enter_stack(e, interface, 0) == 3 {
                let interface = in_place::manager(e);
                if in_place::enter_stack(e, interface, 1) == 0 {
                    typed_call!(super::FAMILY, 0x0071_d620, fn_0071d620(e, this, 2));
                    return 0;
                }
            }
            typed_call!(super::FAMILY, 0x0071_d620, fn_0071d620(e, this, 0));
            return 0;
        }
    }
    typed_call!(super::FAMILY, 0x0071_d620, fn_0071d620(e, this, 0));
    0
}

// Typed from 0071d770
pub fn menu_console_on_enter_menu_mode(e: &mut Engine, this: Ptr<MenuConsole>) {
    if e.get(this, MenuConsole::cVisible) > 0 {
        let font = setting_int(e, CONSOLE_FONT);
        let (x, y) = console_position(e, this);
        debug_text_print(e, CURSOR_TEXT, x, y, font as u32);
        let count = e.mem.u32(this.addr() + STRINGS_LIST + 8) as i32;
        typed_call!(super::FAMILY, 0x0071_d380, fn_0071d380(e, this, count));
        typed_call!(
            super::FAMILY,
            0x0071_d410,
            menu_console_refresh_lines(e, this)
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_3310,
            crate::interface::interface_cpp::interface_set_pick_refr(e, 0u32)
        );
    }
}

/// This unit's native functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0071_af10,
            fn_0071af10(Ptr<MenuConsole>) -> Ptr<MenuConsole>
        ),
        entry!(0x0071_b0e0, menu_console_init(Ptr<MenuConsole>)),
        entry!(0x0071_b160, menu_console_instance(u8) -> Ptr<MenuConsole>),
        entry!(0x0071_d010, fn_0071d010(Ptr, u8)),
        (0x0071_d030, print_line_entry as AbiFn),
        entry!(0x0071_d0a0, fn_0071d0a0(Ptr<MenuConsole>, u32, u32)),
        entry!(0x0071_d380, fn_0071d380(Ptr<MenuConsole>, i32)),
        entry!(0x0071_d410, menu_console_refresh_lines(Ptr<MenuConsole>)),
        entry!(
            0x0071_d580,
            menu_console_toggle_visible(Ptr<MenuConsole>) -> u8
        ),
        entry!(0x0071_d620, fn_0071d620(Ptr<MenuConsole>, i8)),
        entry!(0x0071_d750, fn_0071d750(Ptr)),
        entry!(0x0071_d800, menu_console_dump_textures(Ptr<MenuConsole>)),
        entry!(
            0x0071_d770,
            menu_console_on_enter_menu_mode(Ptr<MenuConsole>)
        ),
    ]
}
