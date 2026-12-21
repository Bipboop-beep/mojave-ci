use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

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
/// `snprintf(buffer, size, format, ...)` (cdecl).
const SNPRINTF: u32 = 0x0040_6d00;
/// `BSStringT::Format(format, ...)` (cdecl, `this` first).
const STRING_FORMAT: u32 = 0x0040_6f60;
/// Writes a line to the console through the console singleton (cdecl:
/// format, arguments).
const PRINT_TO_CONSOLE: u32 = 0x0070_3c00;

/// `iConsoleFont:Menu`, `iConsoleVisibleLines:Menu`,
/// `iConsoleHistorySize:Menu`, `iConsoleTextXPos:Menu` and
/// `iConsoleTextYPos:Menu` (`Setting` objects in `.data`).
const CONSOLE_FONT: u32 = 0x011d_8d38;
const CONSOLE_VISIBLE_LINES: u32 = 0x011d_8cfc;
/// A flag byte the console sets when a command line has been entered.
const COMMAND_ENTERED: u32 = 0x011d_8ce4;
/// The float the console passes to `DebugText::Print` as its 6th argument.
const PRINT_FLOAT_ARGUMENT: u32 = 0x0101_2054;
/// `""`.
const EMPTY_STRING: u32 = 0x0101_1584;
/// `"|"`: the text cursor.
const CURSOR_TEXT: u32 = 0x0106_fd64;

/// The lists inside the console: `xStrings` (the lines shown) at +4 and
/// `xInputs` (the commands typed) at +0x10; both are 0xC-byte lists.
const STRINGS_LIST: u32 = 0x04;
const INPUTS_LIST: u32 = 0x10;
/// Number of recorded lines the batch recorder holds, and their size.
const RECORDING_LINES: i32 = 20;
const RECORDING_LINE_SIZE: u32 = 100;

/// Value of an integer `Setting`.
fn setting_int(e: &mut Engine, setting: u32) -> i32 {
    let value = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    e.mem.i32(value)
}

/// `DebugText::Instance(1)->Print(text, x, y, 1, -1, <float>, font, 0)`:
/// writes a line of text at the console's position.
fn debug_text_print(e: &mut Engine, text: u32, x: f32, y: f32, font: u32) {
    let instance = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_d9e0,
        crate::dispatch::debug_text::instance(e, crate::word_as(1u32))
    )
    .addr();
    let argument: f32 = e.global(PRINT_FLOAT_ARGUMENT);
    typed_call!(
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
            crate::word_as(0u32)
        )
    );
}

/// The console's position as the two floats `Print` takes.
fn console_position(e: &Engine, this: Ptr<MenuConsole>) -> (f32, f32) {
    (
        e.get(this, MenuConsole::iConsoleXPos) as f32,
        e.get(this, MenuConsole::iConsoleYPos) as f32,
    )
}
/// CRT `sscanf` (cdecl) and `sprintf`.
const SSCANF: u32 = 0x00ec_a4a6;
const SPRINTF: u32 = 0x00ec_623a;

/// Messages `Idle` receives for keys it handles itself; any other value is a
/// character to insert. Named by what the code does with them.
const MESSAGE_DELETE_BEFORE_CURSOR: u32 = 0x8000_0000;
const MESSAGE_CURSOR_LEFT: u32 = 0x8000_0001;
const MESSAGE_CURSOR_RIGHT: u32 = 0x8000_0002;
const MESSAGE_HISTORY_OLDER: u32 = 0x8000_0003;
const MESSAGE_HISTORY_NEWER: u32 = 0x8000_0004;
const MESSAGE_CURSOR_TO_START: u32 = 0x8000_0005;
const MESSAGE_CURSOR_TO_END: u32 = 0x8000_0006;
const MESSAGE_DELETE_AT_CURSOR: u32 = 0x8000_0007;
const MESSAGE_ENTER_LINE: u32 = 0x8000_0008;
const MESSAGE_SCROLL_BACK: u32 = 0x8000_0009;
const MESSAGE_SCROLL_FORWARD: u32 = 0x8000_000a;

/// Text cursor character inside the command line.
const CURSOR: u8 = b'|';

// Command names, formats and messages in the exe's data.
const DOF_COMMAND: u32 = 0x0106_fd60;
const DOF_FORMAT: u32 = 0x0106_fd58;
const USZ_COMMAND: u32 = 0x0106_fd54;
const USZ_FORMAT: u32 = 0x0106_fd48;
const CLR_COMMAND: u32 = 0x0106_fd44;
const CLS_COMMAND: u32 = 0x0106_fd40;
const TAG_COMMAND: u32 = 0x0106_fd3c;
const RELOAD_STRINGS_COMMAND: u32 = 0x0106_fd2c;
const RELOAD_HUD_RETICLE_COMMAND: u32 = 0x0106_fd18;
const RELOAD_HUD_SAFE_ZONE_COMMAND: u32 = 0x0106_fd04;
const RELOAD_MAIN_MENU_COMMAND: u32 = 0x0106_fcf4;
const RELOAD_COMMAND: u32 = 0x0106_fcec;
const RELOAD_FORMAT: u32 = 0x0106_fce0;
const DELETE_COMMAND: u32 = 0x0106_fcd8;
const DELETE_FORMAT: u32 = 0x0106_fccc;
const FRONT_COMMAND: u32 = 0x0106_fcc4;
const FRONTMOST_FORMAT: u32 = 0x0106_fcb4;
const STACK_COMMAND: u32 = 0x0106_fcac;
const STACK_ENTRY_FORMAT: u32 = 0x0106_fca4;
const VISIBLE_COMMAND: u32 = 0x0106_fc9c;
const VISIBLE_SCAN_FORMAT: u32 = 0x0106_fc90;
const VISIBLE_REPORT_FORMAT: u32 = 0x0106_fc80;
const EXIT_MENUS_COMMAND: u32 = 0x0106_fc74;
const EMERGENCY_TEXTURE_RELEASE_COMMAND: u32 = 0x0106_fc58;
const TEXTURE_RELEASE_MESSAGE: u32 = 0x0106_fc24;
const SET_TRAIT_COMMAND: u32 = 0x0106_fc18;
const SET_TRAIT_FORMAT: u32 = 0x0106_fc04;
const TRAIT_SET_MESSAGE: u32 = 0x0106_fbf8;
const UNKNOWN_TRAIT_FORMAT: u32 = 0x0106_fbe4;
const TILE_NOT_FOUND_FORMAT: u32 = 0x0106_fbcc;
const MAX_DEPTH_FORMAT: u32 = 0x0106_fbbc;
const DEPTH_COMMAND: u32 = 0x0103_c034;
const CURSOR_DEPTH_FORMAT: u32 = 0x0106_fba8;
const NEW_FONTS_COMMAND: u32 = 0x0106_fb9c;
const OLD_FONTS_COMMAND: u32 = 0x0106_fb90;
const ISO_COMMAND: u32 = 0x0106_fb8c;
const RESTORE_MENUS_COMMAND: u32 = 0x0106_fb7c;
const USE_WORKBOOK_COMMAND: u32 = 0x0106_fb6c;
const WORKBOOK_NEEDS_BOOK_MESSAGE: u32 = 0x0106_fb30;
const DUMP_TEXTURES_COMMAND: u32 = 0x0106_fb20;
const BAT_COMMAND: u32 = 0x0106_fb1c;
const BAT_FORMAT: u32 = 0x0106_fb14;
const FILENAME_REQUIRED_MESSAGE: u32 = 0x0106_faf8;
const TXT_EXTENSION: u32 = 0x0103_9788;
const FILE_NOT_OPENED_FORMAT: u32 = 0x0106_faa8;
const NEITHER_FILE_OPENED_FORMAT: u32 = 0x0106_facc;
const SCRIPT_ECHO_FORMAT: u32 = 0x0106_faa0;
const RBAT_COMMAND: u32 = 0x0106_fa98;
const RBAT_FORMAT: u32 = 0x0106_fa28;
const RECORDING_STARTED_MESSAGE: u32 = 0x0106_fa7c;
const RECORDING_HELP_MESSAGE: u32 = 0x0106_fa30;
const RECORDING_NO_FILENAME_MESSAGE: u32 = 0x0106_f9fc;
const RECORDING_EMPTY_MESSAGE: u32 = 0x0106_f9d0;
const RECORDED_LINE_FORMAT: u32 = 0x0106_f9c8;
const BATCH_CREATED_FORMAT: u32 = 0x0106_f9ac;
const RECORDED_MESSAGE: u32 = 0x0106_f9a0;
const RECORDING_FULL_MESSAGE: u32 = 0x0106_f950;
const GLOBALS_XML: u32 = 0x0106_eff8;
const STRING_FORMAT_S: u32 = 0x0101_9f08;
const TAG_FORMAT: u32 = 0x0103_a1c8;

// Run-time type descriptors for the `use workbook` casts.
const TYPE_TILE_MENU_BASE: u32 = 0x0119_f4cc;
const TYPE_TILE_MENU: u32 = 0x0119_f49c;
const TYPE_MENU: u32 = 0x0119_f34c;
const TYPE_BOOK_MENU: u32 = 0x0119_f400;
/// A global pointer (zero in the exe's data) that `tag` passes to `00653270`.
const TAG_LOOKUP_TABLE: u32 = 0x011f_4428;

/// Stack frame of `Idle`: the original keeps these locals at fixed distances
/// below its frame pointer. The values are those distances.
mod frame {
    /// Bytes of the exe's frame (`_chkstk` of 0x28c8 under the exception record, then
    /// `ESI`, `EDI` and the record link) and where `EBP` sits in them: at its top.
    pub const SIZE: u32 = 0x28e0;
    pub const POINTER: u32 = 0x28e0;
    /// The text read back from the debug text (0x808 bytes).
    pub const TYPED_TEXT: i32 = -0x1024;
    /// The command line being edited (0x800 bytes), with its cursor.
    pub const LINE: i32 = -0x81c;
    /// `BSStringT` of the entered line added to the history.
    pub const ENTERED_LINE: i32 = -0x1038;
    /// `dof`: the float read and the 0x1c-byte parameter block.
    pub const DOF_VALUE: i32 = -0x105c;
    pub const DOF_BLOCK: i32 = -0x1058;
    /// `usz`: the two integers read.
    pub const USZ_WIDTH: i32 = -0x1060;
    pub const USZ_HEIGHT: i32 = -0x1064;
    /// `tag`: the `BSStringT` it formats into.
    pub const TAG_TEXT: i32 = -0x1070;
    /// `reload <name>` / `delete <name>` name buffers (0x400 bytes).
    pub const RELOAD_NAME: i32 = -0x147c;
    pub const DELETE_NAME: i32 = -0x1884;
    /// `visible`: the integer read.
    pub const VISIBLE_VALUE: i32 = -0x188c;
    /// `set trait`: tile name (0x80), trait name (0x80) and the float.
    pub const TRAIT_TILE: i32 = -0x199c;
    pub const TRAIT_NAME: i32 = -0x191c;
    pub const TRAIT_VALUE: i32 = -0x1898;
    /// `bat` file name (0x80), the two paths (0x104 each).
    pub const BAT_NAME: i32 = -0x1a2c;
    pub const BAT_PATH: i32 = -0x1b34;
    pub const BAT_PATH_WITH_EXTENSION: i32 = -0x1c44;
    /// `bat`: one line of the file (0xa28 bytes) and the `Script` that runs it.
    pub const BAT_LINE: i32 = -0x266c;
    pub const BAT_SCRIPT: i32 = -0x26cc;
    /// `rbat` file name (0x80) and one output line (0x64).
    pub const RBAT_NAME: i32 = -0x2754;
    pub const RBAT_LINE: i32 = -0x27c4;
    /// The `Script` that runs a plain command line, and the `BSStringT`s used
    /// for the history.
    pub const COMMAND_SCRIPT: i32 = -0x281c;
    pub const HISTORY_TEXT: i32 = -0x2828;
    pub const RECALLED_TEXT: i32 = -0x2848;
    pub const DROPPED_TEXT: i32 = -0x28a4;
}

fn at(ebp: u32, offset: i32) -> u32 {
    ebp.wrapping_add(offset as u32)
}

fn line_byte(e: &Engine, ebp: u32, index: i32) -> u8 {
    e.mem.u8(at(ebp, frame::LINE + index))
}

fn set_line_byte(e: &mut Engine, ebp: u32, index: i32, value: u8) {
    e.mem.set_u8(at(ebp, frame::LINE + index), value);
}

/// `COMMAND_MATCHES_A(line, name, length) == 0`.
fn starts_with_a(e: &mut Engine, ebp: u32, name: u32, length: u32) -> bool {
    typed_call!(
        crate::crt::FAMILY,
        0x0071_cff0,
        crate::crt::misc2::game_mbsnicmp(
            e,
            crate::word_as(at(ebp, frame::LINE)),
            crate::word_as(name),
            crate::word_as(length)
        )
    )
    .into_ret()
    .i32()
        == 0
}

/// `COMMAND_MATCHES_B(line, name, length) == 0`.
fn starts_with_b(e: &mut Engine, ebp: u32, name: u32, length: u32) -> bool {
    typed_call!(
        crate::crt::FAMILY,
        0x0071_cfd0,
        crate::crt::misc2::game_mbsnbcmp(
            e,
            crate::word_as(at(ebp, frame::LINE)),
            crate::word_as(name),
            crate::word_as(length)
        )
    )
    .into_ret()
    .i32()
        == 0
}

/// Replaces every line feed in the NUL-terminated text at `text` by a space.
fn replace_line_feeds(e: &mut Engine, text: u32) {
    let mut i = 0u32;
    loop {
        let length = typed_call!(
            crate::crt::FAMILY,
            0x00ec_6130,
            crate::crt::string::strlen(e, crate::word_as(text))
        )
        .into_ret()
        .u32();
        if i >= length {
            break;
        }
        if e.mem.i8(text + i) == 0x0a {
            e.mem.set_u8(text + i, b' ');
        }
        i += 1;
    }
}

/// Runs the text as a script with the console's compiler (`Script::Script`,
/// `SetTemporary`, `SetText`, `CompileAndRun`, destructor).
fn run_console_script(e: &mut Engine, this: Ptr<MenuConsole>, script: u32, text: u32) {
    typed_call!(
        crate::scripts::FAMILY,
        0x005a_a0f0,
        crate::scripts::tesscript::script_script(e, crate::word_as(script))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4490,
        crate::forms::tesform::set_temporary(e, crate::word_as(script))
    );
    typed_call!(
        crate::scripts::FAMILY,
        0x005a_be50,
        crate::scripts::tesscript::script_set_text(e, crate::word_as(script), crate::word_as(text))
    );
    let compiler = e.get(this, MenuConsole::pConsoleCompiler);
    let interface = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    )
    .into_ret()
    .u32();
    let reference = e.call(0x0070_31c0, &args![interface]).u32();
    typed_call!(
        crate::scripts::FAMILY,
        0x005a_c400,
        crate::scripts::tesscript::script_compile_and_run(
            e,
            crate::word_as(script),
            crate::word_as(compiler),
            crate::word_as(1u32),
            crate::word_as(reference)
        )
    );
    e.call(0x005a_a1a0, &args![script]);
}

/// Opens `path` for the batch commands: allocates a `BSFile` and constructs
/// it (0 when the allocation fails).
fn open_file(e: &mut Engine, path: u32, mode: u32, buffer_size: u32, write: u32) -> u32 {
    let memory = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x158u32))
    )
    .into_ret()
    .u32();
    if memory != 0 {
        typed_call!(
            crate::archives::FAMILY,
            0x00b0_0260,
            crate::archives::files::construct(
                e,
                crate::word_as(memory),
                crate::word_as(path),
                crate::word_as(mode),
                crate::word_as(buffer_size),
                crate::word_as(write)
            )
        )
        .addr()
    } else {
        0
    }
}

/// `file != 0 && file->IsOpen(0, 0)` (virtual slot +0x20).
fn file_is_open(e: &mut Engine, file: u32) -> bool {
    file != 0 && e.vcall(file, 0x20, &args![0u32, 0u32]).bool()
}

/// Deletes an object through its virtual destructor (slot 0, flag 1).
fn delete_object(e: &mut Engine, object: u32) {
    if object != 0 {
        e.vcall(object, 0, &args![1u32]);
    }
}

// Typed from 0071b210
/// `MenuConsole::Idle` (Xbox PDB): handles one key message for the console.
/// Returns 0 when the console is not visible (or the interface's
/// `007023a0` test fails), otherwise 1.
///
/// The command line lives in a stack buffer with the text cursor `|` inside
/// it. A message of 0x80000000 and up edits the line (see the `MESSAGE_*`
/// constants), any other message inserts that character. On Enter
/// (0x80000008) the line has its cursor moved to the end and its line feeds
/// replaced, is echoed with `PrintLine`, added to the command history and
/// matched against the built-in commands: `dof`, `usz`, `clr`/`cls`, `tag`,
/// `reload ...`, `delete ...`, `front`, `stack`, `visible`, `exit menus`,
/// `emergency texture release`, `set trait`, `depth`, `new fonts`,
/// `old fonts`, `iso`, `restore menus`, `use workbook`, `dump textures`,
/// `bat`, `rbat`; anything else runs as a script, and is recorded when the
/// batch recorder (`rbat`) is on. After any other message the edited line is
/// stored as the newest history entry and drawn.
///
/// A line longer than the 0x800-byte stack buffer overflows the original's
/// stack; here it writes past the buffer inside the frame block.
pub fn menu_console_idle(e: &mut Engine, this: Ptr<MenuConsole>, message: u32) -> u8 {
    if e.get(this, MenuConsole::cVisible) <= 0 {
        return 0;
    }
    let interface = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    )
    .into_ret()
    .u32();
    if !e.call(0x0070_23a0, &args![interface]).bool() {
        return 0;
    }
    if message == 0 {
        return 1;
    }
    e.with_stack(frame::SIZE, |e, block| {
        let ebp = block.addr() + frame::POINTER;
        idle_message(e, this, message, ebp);
    });
    1
}

fn idle_message(e: &mut Engine, this: Ptr<MenuConsole>, message: u32, ebp: u32) {
    // Reads the text typed so far and takes it as the command line.
    let (x, y) = console_position(e, this);
    let instance = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_d9e0,
        crate::dispatch::debug_text::instance(e, crate::word_as(1u32))
    )
    .addr();
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_03e0,
        crate::dispatch::debug_queue::copy_at(
            e,
            crate::word_as(instance),
            crate::word_as(at(ebp, frame::TYPED_TEXT)),
            crate::word_as(x),
            crate::word_as(y),
            crate::word_as(1u32)
        )
    );
    typed_call!(
        crate::scripts::FAMILY,
        0x005c_bd90,
        crate::scripts::commands::c::fn_005cbd90(
            e,
            crate::word_as(at(ebp, frame::LINE)),
            crate::word_as(at(ebp, frame::TYPED_TEXT)),
            crate::word_as(0x7feu32)
        )
    );
    let mut length = 0i32;
    while line_byte(e, ebp, length) as i8 != 0 {
        length += 1;
    }
    // A trailing cursor is dropped, then the cursor is looked up and put at
    // the end when the line has none.
    if line_byte(e, ebp, length - 1) == CURSOR {
        length -= 1;
        set_line_byte(e, ebp, length, 0);
    }
    let mut cursor = 0i32;
    while cursor < length && line_byte(e, ebp, cursor) != CURSOR {
        cursor += 1;
    }
    if cursor == length {
        set_line_byte(e, ebp, cursor, CURSOR);
        length += 1;
    }
    if message == MESSAGE_ENTER_LINE {
        idle_enter_line(e, this, ebp, length);
        return;
    }
    // Editing keys.
    match message {
        MESSAGE_DELETE_BEFORE_CURSOR => {
            if length != 0 && cursor != 0 {
                length -= 1;
                let mut i = cursor;
                while i < length {
                    let next = line_byte(e, ebp, i + 1);
                    set_line_byte(e, ebp, i, next);
                    i += 1;
                }
                set_line_byte(e, ebp, length, 0);
                set_line_byte(e, ebp, cursor - 1, CURSOR);
            }
        }
        MESSAGE_DELETE_AT_CURSOR => {
            if cursor < length {
                length -= 1;
                let mut i = cursor;
                while i < length {
                    let next = line_byte(e, ebp, i + 1);
                    set_line_byte(e, ebp, i, next);
                    i += 1;
                }
                set_line_byte(e, ebp, length, 0);
                set_line_byte(e, ebp, cursor, CURSOR);
            }
        }
        MESSAGE_SCROLL_BACK => {
            let lines = setting_int(e, CONSOLE_VISIBLE_LINES);
            typed_call!(
                crate::interface::FAMILY,
                0x0071_d380,
                crate::interface::menu_console::fn_0071d380(
                    e,
                    crate::word_as(this),
                    crate::word_as(-lines + 1)
                )
            );
            typed_call!(
                crate::interface::FAMILY,
                0x0071_d410,
                crate::interface::menu_console::menu_console_refresh_lines(e, crate::word_as(this))
            );
        }
        MESSAGE_SCROLL_FORWARD => {
            let lines = setting_int(e, CONSOLE_VISIBLE_LINES);
            typed_call!(
                crate::interface::FAMILY,
                0x0071_d380,
                crate::interface::menu_console::fn_0071d380(
                    e,
                    crate::word_as(this),
                    crate::word_as(lines - 1)
                )
            );
            typed_call!(
                crate::interface::FAMILY,
                0x0071_d410,
                crate::interface::menu_console::menu_console_refresh_lines(e, crate::word_as(this))
            );
        }
        MESSAGE_HISTORY_OLDER => {
            let inputs = this.addr() + INPUTS_LIST;
            if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, inputs))
                .into_ret()
                .i32()
                != 0
            {
                let position = e.get(this, MenuConsole::iInputsPos) + 1;
                e.set(this, MenuConsole::iInputsPos, position);
                let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, inputs))
                    .into_ret()
                    .i32();
                let position = typed_call!(
                    crate::forms::FAMILY,
                    0x004a_8f20,
                    crate::forms::methods::object_get_2(
                        e,
                        crate::word_as(position),
                        crate::word_as(count - 1)
                    )
                )
                .into_ret()
                .i32();
                e.set(this, MenuConsole::iInputsPos, position);
                let mut node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, inputs));
                let mut k = 0;
                while k < e.get(this, MenuConsole::iInputsPos) {
                    node = typed_call!(
                        crate::multibound::FAMILY,
                        0x007b_52d0,
                        crate::multibound::getters::next_position(
                            e,
                            crate::word_as(inputs),
                            crate::word_as(node)
                        )
                    )
                    .into_ret()
                    .u32();
                    k += 1;
                }
                let data = typed_call!(
                    crate::multibound::FAMILY,
                    0x0063_17a0,
                    crate::multibound::getters::item_address(
                        e,
                        crate::word_as(inputs),
                        crate::word_as(node)
                    )
                )
                .into_ret()
                .u32();
                let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, data));
                e.call(SPRINTF, &args![at(ebp, frame::LINE), STRING_FORMAT_S, text]);
            }
        }
        MESSAGE_HISTORY_NEWER => {
            let inputs = this.addr() + INPUTS_LIST;
            if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, inputs))
                .into_ret()
                .i32()
                != 0
            {
                let position = e.get(this, MenuConsole::iInputsPos) - 1;
                e.set(this, MenuConsole::iInputsPos, position);
                let position = typed_call!(
                    crate::forms::FAMILY,
                    0x0064_7b70,
                    crate::forms::methods::object_get_3(
                        e,
                        crate::word_as(position),
                        crate::word_as(0u32)
                    )
                )
                .into_ret()
                .i32();
                e.set(this, MenuConsole::iInputsPos, position);
                let recalled = at(ebp, frame::RECALLED_TEXT);
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_37b0,
                    crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(recalled))
                );
                let mut node = 0u32;
                if e.get(this, MenuConsole::iInputsPos) != 0 {
                    node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, inputs));
                    let mut k = 0;
                    while k < e.get(this, MenuConsole::iInputsPos) {
                        node = typed_call!(
                            crate::multibound::FAMILY,
                            0x007b_52d0,
                            crate::multibound::getters::next_position(
                                e,
                                crate::word_as(inputs),
                                crate::word_as(node)
                            )
                        )
                        .into_ret()
                        .u32();
                        k += 1;
                    }
                }
                if node != 0 {
                    let data = typed_call!(
                        crate::multibound::FAMILY,
                        0x0063_17a0,
                        crate::multibound::getters::item_address(
                            e,
                            crate::word_as(inputs),
                            crate::word_as(node)
                        )
                    )
                    .into_ret()
                    .u32();
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0050_1c10,
                        crate::forms::lifecycle::query(
                            e,
                            crate::word_as(recalled),
                            crate::word_as(data)
                        )
                    );
                } else {
                    typed_call!(
                        crate::extra_data::FAMILY,
                        0x0043_8390,
                        crate::extra_data::object_templates::fn_00438390(
                            e,
                            crate::word_as(recalled),
                            crate::word_as(EMPTY_STRING)
                        )
                    );
                }
                let text = if typed_call!(
                    crate::magic::FAMILY,
                    0x0040_48e0,
                    crate::magic::methods::effectitem_query_offset(e, crate::word_as(recalled))
                )
                .into_ret()
                .u32()
                    != 0
                {
                    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, recalled))
                } else {
                    EMPTY_STRING
                };
                e.call(SPRINTF, &args![at(ebp, frame::LINE), STRING_FORMAT_S, text]);
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_37d0,
                    crate::magic::lifecycle::destruct(e, crate::word_as(recalled))
                );
            }
        }
        MESSAGE_CURSOR_LEFT => {
            if length != 0 && cursor != 0 {
                let before = line_byte(e, ebp, cursor - 1);
                set_line_byte(e, ebp, cursor, before);
                set_line_byte(e, ebp, cursor - 1, CURSOR);
            }
        }
        MESSAGE_CURSOR_RIGHT => {
            if length != 0 && cursor + 1 < length {
                let after = line_byte(e, ebp, cursor + 1);
                set_line_byte(e, ebp, cursor, after);
                set_line_byte(e, ebp, cursor + 1, CURSOR);
            }
        }
        MESSAGE_CURSOR_TO_START => {
            if length != 0 && cursor != 0 {
                let mut i = cursor;
                while i > 0 {
                    let before = line_byte(e, ebp, i - 1);
                    set_line_byte(e, ebp, i, before);
                    i -= 1;
                }
                set_line_byte(e, ebp, 0, CURSOR);
            }
        }
        MESSAGE_CURSOR_TO_END => {
            if length != 0 && cursor + 1 < length {
                let mut i = cursor;
                while i < length - 1 {
                    let after = line_byte(e, ebp, i + 1);
                    set_line_byte(e, ebp, i, after);
                    i += 1;
                }
                set_line_byte(e, ebp, length - 1, CURSOR);
            }
        }
        _ => {
            // Insert the character at the cursor.
            set_line_byte(e, ebp, cursor, message as u8);
            length += 1;
            let mut i = length;
            while i > cursor {
                let moved = line_byte(e, ebp, i);
                set_line_byte(e, ebp, i + 1, moved);
                i -= 1;
            }
            set_line_byte(e, ebp, length + 1, 0);
            set_line_byte(e, ebp, cursor + 1, CURSOR);
        }
    }
    // The line must contain a cursor; the edited line becomes the newest
    // history entry and is drawn.
    let mut found = false;
    let mut i = 0i32;
    while line_byte(e, ebp, i) as i8 != 0 {
        if line_byte(e, ebp, i) == CURSOR {
            found = true;
            break;
        }
        i += 1;
    }
    if !found {
        set_line_byte(e, ebp, i, CURSOR);
        set_line_byte(e, ebp, i + 1, 0);
    }
    let history = at(ebp, frame::HISTORY_TEXT);
    typed_call!(
        crate::magic::FAMILY,
        0x0040_c0e0,
        crate::magic::lifecycle::construct(
            e,
            crate::word_as(history),
            crate::word_as(at(ebp, frame::LINE))
        )
    );
    let inputs = this.addr() + INPUTS_LIST;
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, inputs))
        .into_ret()
        .i32()
        == 0
    {
        typed_call!(
            crate::interface::FAMILY,
            0x0071_df20,
            crate::interface::unplaced_a_012::string_list_push_front(
                e,
                crate::word_as(inputs),
                crate::word_as(history)
            )
        );
    } else {
        let dropped = at(ebp, frame::DROPPED_TEXT);
        typed_call!(
            crate::interface::FAMILY,
            0x0071_dfa0,
            crate::interface::unplaced_a_012::string_list_pop_head(
                e,
                crate::word_as(inputs),
                crate::word_as(dropped)
            )
        );
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(dropped))
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0071_df20,
            crate::interface::unplaced_a_012::string_list_push_front(
                e,
                crate::word_as(inputs),
                crate::word_as(history)
            )
        );
    }
    let font = setting_int(e, CONSOLE_FONT);
    let (x, y) = console_position(e, this);
    debug_text_print(e, at(ebp, frame::LINE), x, y, font as u32);
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(history))
    );
}

/// Enter: moves the cursor to the end of the line, turns line feeds into
/// spaces (a `-` before one is dropped with it), then echoes, remembers and
/// executes the line.
fn idle_enter_line(e: &mut Engine, this: Ptr<MenuConsole>, ebp: u32, length: i32) {
    let mut i = 0i32;
    while i < length + 1 {
        if line_byte(e, ebp, i) == CURSOR {
            let next = line_byte(e, ebp, i + 1);
            set_line_byte(e, ebp, i, next);
            set_line_byte(e, ebp, i + 1, CURSOR);
        }
        i += 1;
    }
    i = 0;
    while i < length + 1 {
        if line_byte(e, ebp, i) == 0x0a {
            if line_byte(e, ebp, i - 1) == b'-' {
                let mut j = i - 1;
                while j < length + 1 {
                    let moved = line_byte(e, ebp, j + 2);
                    set_line_byte(e, ebp, j, moved);
                    j += 1;
                }
            } else {
                set_line_byte(e, ebp, i, b' ');
            }
        }
        if line_byte(e, ebp, i) == 0x0a {
            set_line_byte(e, ebp, i, b' ');
        }
        i += 1;
    }
    if line_byte(e, ebp, 0) == 0 {
        return;
    }
    e.mem.set_u8(COMMAND_ENTERED, 1);
    let interface = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    )
    .into_ret()
    .u32();
    let count = typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, this.addr() + STRINGS_LIST)
    )
    .into_ret()
    .i32();
    typed_call!(
        crate::interface::FAMILY,
        0x0071_d380,
        crate::interface::menu_console::fn_0071d380(e, crate::word_as(this), crate::word_as(count))
    );
    e.call(0x0071_d030, &args![this, at(ebp, frame::LINE)]);
    let entered = at(ebp, frame::ENTERED_LINE);
    typed_call!(
        crate::magic::FAMILY,
        0x0040_c0e0,
        crate::magic::lifecycle::construct(
            e,
            crate::word_as(entered),
            crate::word_as(at(ebp, frame::LINE))
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0071_df20,
        crate::interface::unplaced_a_012::string_list_push_front(
            e,
            crate::word_as(this.addr() + INPUTS_LIST),
            crate::word_as(entered)
        )
    );
    e.set(this, MenuConsole::iInputsPos, 0);
    let font = setting_int(e, CONSOLE_FONT);
    let (x, y) = console_position(e, this);
    debug_text_print(e, CURSOR_TEXT, x, y, font as u32);
    idle_run_command(e, this, ebp, interface);
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(entered))
    );
}

/// The command dispatch of an entered line.
fn idle_run_command(e: &mut Engine, this: Ptr<MenuConsole>, ebp: u32, interface: u32) {
    let line = at(ebp, frame::LINE);
    if starts_with_a(e, ebp, DOF_COMMAND, 3) {
        // dof <float>: sets the depth-of-field parameter block's 6th float.
        e.mem.set_f32(at(ebp, frame::DOF_VALUE), 0.0);
        e.call(SSCANF, &args![line, DOF_FORMAT, at(ebp, frame::DOF_VALUE)]);
        let a = typed_call!(
            crate::ai_queries::FAMILY,
            0x007f_a950,
            crate::ai_queries::queries::held_package(e, crate::word_as(interface))
        )
        .into_ret()
        .u32();
        let b = typed_call!(
            crate::multibound::FAMILY,
            0x0066_29f0,
            crate::multibound::getters::multibound_of(e, crate::word_as(a))
        )
        .into_ret()
        .u32();
        let source = typed_call!(
            crate::draw::FAMILY,
            0x0045_bbe0,
            crate::draw::packet::camera_port(e, crate::word_as(b))
        )
        .into_ret()
        .u32();
        for word in 0..7 {
            let value = e.mem.u32(source + 4 * word);
            e.mem.set_u32(at(ebp, frame::DOF_BLOCK) + 4 * word, value);
        }
        let value = e.mem.f32(at(ebp, frame::DOF_VALUE));
        e.mem.set_f32(at(ebp, frame::DOF_BLOCK) + 0x14, value);
        let a = typed_call!(
            crate::ai_queries::FAMILY,
            0x007f_a950,
            crate::ai_queries::queries::held_package(e, crate::word_as(interface))
        )
        .into_ret()
        .u32();
        let b = typed_call!(
            crate::multibound::FAMILY,
            0x0066_29f0,
            crate::multibound::getters::multibound_of(e, crate::word_as(a))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::culling::FAMILY,
            0x00a6_faf0,
            crate::culling::camera::set_view_frustum(
                e,
                crate::word_as(b),
                crate::word_as(at(ebp, frame::DOF_BLOCK))
            )
        );
        return;
    }
    if starts_with_a(e, ebp, USZ_COMMAND, 3) {
        e.mem.set_u32(at(ebp, frame::USZ_WIDTH), 0);
        e.mem.set_u32(at(ebp, frame::USZ_HEIGHT), 0);
        e.call(
            SSCANF,
            &args![
                line,
                USZ_FORMAT,
                at(ebp, frame::USZ_WIDTH),
                at(ebp, frame::USZ_HEIGHT)
            ],
        );
        let width = e.mem.u32(at(ebp, frame::USZ_WIDTH));
        let height = e.mem.u32(at(ebp, frame::USZ_HEIGHT));
        e.call(0x0070_30c0, &args![width, height]);
        return;
    }
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0046_fd30,
        crate::dispatch::forward::tesdatahandler_forward_mbsicmp(
            e,
            crate::word_as(line),
            crate::word_as(CLR_COMMAND)
        )
    )
    .into_ret()
    .i32()
        == 0
        || typed_call!(
            crate::dispatch::FAMILY,
            0x0046_9880,
            crate::dispatch::forward::tesdatahandler_forward_mbscmp(
                e,
                crate::word_as(line),
                crate::word_as(CLS_COMMAND)
            )
        )
        .into_ret()
        .i32()
            == 0
    {
        typed_call!(
            crate::interface::FAMILY,
            0x0071_e070,
            crate::interface::unplaced_a_012::string_list_clear(
                e,
                crate::word_as(this.addr() + STRINGS_LIST)
            )
        );
        e.set(this, MenuConsole::iLastString, 0);
        typed_call!(
            crate::interface::FAMILY,
            0x0071_d410,
            crate::interface::menu_console::menu_console_refresh_lines(e, crate::word_as(this))
        );
        return;
    }
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0046_fd30,
        crate::dispatch::forward::tesdatahandler_forward_mbsicmp(
            e,
            crate::word_as(line),
            crate::word_as(TAG_COMMAND)
        )
    )
    .into_ret()
    .i32()
        == 0
    {
        idle_tag(e, ebp, interface);
        return;
    }
    if starts_with_a(e, ebp, RELOAD_STRINGS_COMMAND, 0xe) {
        let object = typed_call!(
            crate::forms::FAMILY,
            0x004f_d400,
            crate::forms::fields::read_u32_at_a0(e, crate::word_as(interface))
        )
        .into_ret()
        .u32();
        delete_object(e, object);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_ca20,
            crate::dispatch::menu_archive::remove_xml(
                e,
                crate::word_as(GLOBALS_XML),
                crate::word_as(0u32)
            )
        );
        let tile = typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_6150,
            crate::cell_refs::records::get_tes_world_space_p_music_type(
                e,
                crate::word_as(interface)
            )
        )
        .addr();
        let font = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1b00,
            crate::dispatch::tile_graph::read_file(
                e,
                crate::word_as(tile),
                crate::word_as(GLOBALS_XML)
            )
        )
        .addr();
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_87d0,
            crate::dispatch::tile_graph::set_parent(
                e,
                crate::word_as(font),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0050_0a20,
            crate::forms::records::set_bgs_terminal_p_password(
                e,
                crate::word_as(interface),
                crate::word_as(font)
            )
        );
        return;
    }
    if starts_with_a(e, ebp, RELOAD_HUD_RETICLE_COMMAND, 0x11) {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_c800,
            crate::dispatch::menu_archive::clear(e)
        );
        return;
    }
    if starts_with_a(e, ebp, RELOAD_HUD_SAFE_ZONE_COMMAND, 0x12) {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_c800,
            crate::dispatch::menu_archive::clear(e)
        );
        e.call(0x0070_38e0, &args![3u32]);
        return;
    }
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0046_fd30,
        crate::dispatch::forward::tesdatahandler_forward_mbsicmp(
            e,
            crate::word_as(line),
            crate::word_as(RELOAD_MAIN_MENU_COMMAND)
        )
    )
    .into_ret()
    .i32()
        == 0
    {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_c800,
            crate::dispatch::menu_archive::clear(e)
        );
        let menu_id = typed_call!(
            crate::interface::FAMILY,
            0x0070_ede0,
            crate::interface::unplaced_a_012::constant_menu_id_3f5(e)
        )
        .into_ret()
        .u32();
        let menu = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_9030,
            crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(menu_id))
        )
        .into_ret()
        .u32();
        delete_object(e, menu);
        e.call(0x007c_b7d0, &args![0u32, 0u32]);
        return;
    }
    if starts_with_a(e, ebp, RELOAD_COMMAND, 7) {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_c800,
            crate::dispatch::menu_archive::clear(e)
        );
        let name = at(ebp, frame::RELOAD_NAME);
        e.call(SSCANF, &args![line, RELOAD_FORMAT, name]);
        // The name gets "&" in front and ";" behind unless it starts with "&".
        if e.mem.i8(name) != 0x26 {
            let mut length = 0u32;
            while e.mem.i8(name + length) != 0 {
                length += 1;
            }
            e.mem.set_u8(name + length + 2, 0);
            e.mem.set_u8(name + length + 1, b';');
            while length > 0 {
                let before = e.mem.u8(name + length - 1);
                e.mem.set_u8(name + length, before);
                length -= 1;
            }
            e.mem.set_u8(name, b'&');
        }
        let key = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(name))
        )
        .into_ret()
        .u32();
        let manager = typed_call!(
            crate::interface::FAMILY,
            0x0071_e290,
            crate::interface::menu_manager::menu_manager_instance(e, crate::word_as(1u32))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::interface::FAMILY,
            0x0072_0aa0,
            crate::interface::menu_manager::menu_manager_reload_menu(
                e,
                crate::word_as(manager),
                crate::word_as(key)
            )
        );
        return;
    }
    if starts_with_a(e, ebp, DELETE_COMMAND, 7) {
        let name = at(ebp, frame::DELETE_NAME);
        e.call(SSCANF, &args![line, DELETE_FORMAT, name]);
        let key = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(name))
        )
        .into_ret()
        .u32();
        let manager = typed_call!(
            crate::interface::FAMILY,
            0x0071_e290,
            crate::interface::menu_manager::menu_manager_instance(e, crate::word_as(1u32))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::interface::FAMILY,
            0x0072_0e00,
            crate::interface::menu_manager::menu_manager_delete_menu(
                e,
                crate::word_as(manager),
                crate::word_as(key)
            )
        );
        return;
    }
    if starts_with_b(e, ebp, FRONT_COMMAND, 5) {
        let manager = typed_call!(
            crate::interface::FAMILY,
            0x0071_e290,
            crate::interface::menu_manager::menu_manager_instance(e, crate::word_as(1u32))
        )
        .into_ret()
        .u32();
        let a = typed_call!(
            crate::interface::FAMILY,
            0x0072_0e60,
            crate::interface::menu_manager::menu_manager_get_frontmost_menu(
                e,
                crate::word_as(manager)
            )
        )
        .into_ret()
        .u32();
        let b = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, a));
        let name = typed_call!(
            crate::interface::FAMILY,
            0x0070_0300,
            crate::interface::interface_ranges::fn_00700300(e, crate::word_as(b))
        )
        .into_ret()
        .u32();
        e.call(0x0071_d030, &args![this, FRONTMOST_FORMAT, name]);
        return;
    }
    if starts_with_b(e, ebp, STACK_COMMAND, 5) {
        let mut index = 0u32;
        loop {
            let entry = typed_call!(
                crate::interface::FAMILY,
                0x0071_4f70,
                crate::interface::framed::interface_manager_get_enter_stack(
                    e,
                    crate::word_as(interface),
                    crate::word_as(index)
                )
            )
            .into_ret()
            .u32();
            index += 1;
            if entry == 0 {
                break;
            }
            let next = typed_call!(
                crate::interface::FAMILY,
                0x0071_4f70,
                crate::interface::framed::interface_manager_get_enter_stack(
                    e,
                    crate::word_as(interface),
                    crate::word_as(index)
                )
            )
            .into_ret()
            .u32();
            e.call(0x0071_d030, &args![this, STACK_ENTRY_FORMAT, index, next]);
        }
        return;
    }
    if starts_with_b(e, ebp, VISIBLE_COMMAND, 7) {
        e.mem.set_u32(at(ebp, frame::VISIBLE_VALUE), 0);
        e.call(
            SSCANF,
            &args![line, VISIBLE_SCAN_FORMAT, at(ebp, frame::VISIBLE_VALUE)],
        );
        let menu_id = e.mem.u32(at(ebp, frame::VISIBLE_VALUE));
        let manager = typed_call!(
            crate::interface::FAMILY,
            0x0071_e290,
            crate::interface::menu_manager::menu_manager_instance(e, crate::word_as(1u32))
        )
        .into_ret()
        .u32();
        let visible = typed_call!(
            crate::interface::FAMILY,
            0x0072_0f90,
            crate::interface::menu_manager::menu_manager_is_menu_open(
                e,
                crate::word_as(manager),
                crate::word_as(menu_id)
            )
        )
        .into_ret()
        .u8();
        e.call(
            0x0071_d030,
            &args![this, VISIBLE_REPORT_FORMAT, visible as u32],
        );
        return;
    }
    if starts_with_b(e, ebp, EXIT_MENUS_COMMAND, 0xa) {
        let mut top = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_4f00,
            crate::interface::interface_manager::interface_manager_get_enter_stack_top(
                e,
                crate::word_as(interface)
            )
        );
        while top != 0 {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_4fd0,
                crate::interface::interface_manager::interface_manager_pop_from_enter_stack(
                    e,
                    crate::word_as(interface),
                    crate::word_as(top),
                    crate::word_as(0u32)
                )
            );
            top = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_4f00,
                crate::interface::interface_manager::interface_manager_get_enter_stack_top(
                    e,
                    crate::word_as(interface)
                )
            );
        }
        return;
    }
    if starts_with_b(e, ebp, EMERGENCY_TEXTURE_RELEASE_COMMAND, 0x19) {
        e.call(0x0070_3920, &args![]);
        e.call(0x0071_d030, &args![this, TEXTURE_RELEASE_MESSAGE]);
        return;
    }
    if starts_with_b(e, ebp, SET_TRAIT_COMMAND, 9) {
        idle_set_trait(e, this, ebp);
        return;
    }
    if starts_with_b(e, ebp, DEPTH_COMMAND, 5) {
        let depth = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1530,
            crate::dispatch::tile_graph::get_maximum_depth(e)
        )
        .into_ret()
        .f32();
        let depth = typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, depth as f64)
        )
        .into_ret()
        .u32();
        e.call(0x0071_d030, &args![this, MAX_DEPTH_FORMAT, depth]);
        let interface = typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::platform_swap_word(e)
        )
        .into_ret()
        .u32();
        let tile = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, interface));
        let depth = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfadu32))
        )
        .into_ret()
        .f32();
        let depth = typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, depth as f64)
        )
        .into_ret()
        .u32();
        e.call(0x0071_d030, &args![this, CURSOR_DEPTH_FORMAT, depth]);
        return;
    }
    if starts_with_b(e, ebp, NEW_FONTS_COMMAND, 9) {
        let fonts = typed_call!(
            crate::scripts::FAMILY,
            0x005b_d5b0,
            crate::scripts::fields::tesscriptfunctions_read_debug_line_array(e)
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::interface::FAMILY,
            0x0071_d010,
            crate::interface::menu_console::fn_0071d010(
                e,
                crate::word_as(fonts),
                crate::word_as(1u32)
            )
        );
        return;
    }
    if starts_with_b(e, ebp, OLD_FONTS_COMMAND, 9) {
        let fonts = typed_call!(
            crate::scripts::FAMILY,
            0x005b_d5b0,
            crate::scripts::fields::tesscriptfunctions_read_debug_line_array(e)
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::interface::FAMILY,
            0x0071_d010,
            crate::interface::menu_console::fn_0071d010(
                e,
                crate::word_as(fonts),
                crate::word_as(0u32)
            )
        );
        return;
    }
    if starts_with_b(e, ebp, ISO_COMMAND, 3) {
        let mut first = 0u32;
        let mut second = 0u32;
        if line_byte(e, ebp, 3) == b'1' {
            first = 1;
        }
        if line_byte(e, ebp, 4) == b'1' {
            second = 1;
        }
        e.call(0x0070_2c80, &args![first, second]);
        return;
    }
    if starts_with_b(e, ebp, RESTORE_MENUS_COMMAND, 0xd) {
        e.call(0x0070_2dd0, &args![]);
        return;
    }
    if starts_with_b(e, ebp, USE_WORKBOOK_COMMAND, 0xc) {
        idle_use_workbook(e, this);
        return;
    }
    if starts_with_b(e, ebp, DUMP_TEXTURES_COMMAND, 0xd) {
        typed_call!(
            crate::interface::FAMILY,
            0x0071_d800,
            crate::interface::menu_console::menu_console_dump_textures(e, crate::word_as(this))
        );
        return;
    }
    if starts_with_b(e, ebp, BAT_COMMAND, 3) {
        idle_play_batch(e, this, ebp);
        return;
    }
    if starts_with_b(e, ebp, RBAT_COMMAND, 3) {
        idle_record_batch(e, this, ebp);
        return;
    }
    // Any other line runs as a script, and is recorded while recording.
    if e.get(this, MenuConsole::bRecordingBatch) {
        let recorded = e.get(this, MenuConsole::iRecordingLineCount);
        if recorded < RECORDING_LINES {
            let slot = this.addr() + 0x40 + recorded as u32 * RECORDING_LINE_SIZE;
            e.set(this, MenuConsole::iRecordingLineCount, recorded + 1);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_46f0,
                crate::dispatch::forward::effectitem_forward_2(
                    e,
                    crate::word_as(slot),
                    crate::word_as(line)
                )
            );
            e.call(PRINT_TO_CONSOLE, &args![RECORDED_MESSAGE]);
        } else {
            e.call(PRINT_TO_CONSOLE, &args![RECORDING_FULL_MESSAGE]);
        }
    }
    replace_line_feeds(e, line);
    run_console_script(e, this, at(ebp, frame::COMMAND_SCRIPT), line);
}

/// `tag`: describes the object under the cursor (name and form id) with
/// `a10c00` on the tile found for its form type.
fn idle_tag(e: &mut Engine, ebp: u32, interface: u32) {
    let object = e.call(0x0070_31c0, &args![interface]).u32();
    if object == 0 {
        return;
    }
    let text = at(ebp, frame::TAG_TEXT);
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(text))
    );
    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, object));
    // JohnnyGuitar NVSE's seam at the call `0x71B748` (the editor id for a reference with no
    // name, while its row is on).
    let name = match e.site(0x0071_b748, &[object]) {
        Some(name) => name,
        None => engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(object))
        ),
    };
    e.call(STRING_FORMAT, &args![text, TAG_FORMAT, name, form_id]);
    let key = e.vcall(object, 0x1d0, &args![]).u32();
    let mut found = typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3270,
        crate::dispatch::scene::cast_if(e, crate::word_as(TAG_LOOKUP_TABLE), crate::word_as(key))
    )
    .into_ret()
    .u32();
    if found == 0 {
        let key = e.vcall(object, 0x1d0, &args![]).u32();
        let fallback = typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(key))
        )
        .into_ret()
        .u32();
        found = typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3270,
            crate::dispatch::scene::cast_if(
                e,
                crate::word_as(TAG_LOOKUP_TABLE),
                crate::word_as(fallback)
            )
        )
        .into_ret()
        .u32();
    }
    let argument: f32 = e.global(PRINT_FLOAT_ARGUMENT);
    let c_text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text));
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_0c00,
        crate::dispatch::debug_queue::update_floating(
            e,
            crate::word_as(found),
            crate::word_as(c_text),
            crate::word_as(0u32),
            crate::word_as(argument)
        )
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(text))
    );
}

/// `set trait <tile> <trait> <value>`.
fn idle_set_trait(e: &mut Engine, this: Ptr<MenuConsole>, ebp: u32) {
    let line = at(ebp, frame::LINE);
    let tile_name = at(ebp, frame::TRAIT_TILE);
    let trait_name = at(ebp, frame::TRAIT_NAME);
    let value = at(ebp, frame::TRAIT_VALUE);
    e.mem.set_f32(value, 0.0);
    e.call(
        SSCANF,
        &args![line, SET_TRAIT_FORMAT, tile_name, trait_name, value],
    );
    let tile = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_8b20,
        crate::dispatch::tile::find_by_path(e, crate::word_as(0u32), crate::word_as(tile_name))
    )
    .addr();
    let trait_id = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1860,
        crate::dispatch::text_traits::lookup(e, crate::word_as(trait_name))
    )
    .into_ret()
    .i32();
    if tile != 0 && trait_id > 0 {
        e.call(0x0071_d030, &args![this, TRAIT_SET_MESSAGE]);
        let number = e.mem.f32(value);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(tile),
                crate::word_as(trait_id),
                crate::word_as(number),
                crate::word_as(1u32)
            )
        );
    } else if tile != 0 {
        // The original passes the address of the name as the `va_list`.
        typed_call!(
            crate::interface::FAMILY,
            0x0071_d0a0,
            crate::interface::menu_console::fn_0071d0a0(
                e,
                crate::word_as(this),
                crate::word_as(UNKNOWN_TRAIT_FORMAT),
                crate::word_as(trait_name)
            )
        );
    } else {
        typed_call!(
            crate::interface::FAMILY,
            0x0071_d0a0,
            crate::interface::menu_console::fn_0071d0a0(
                e,
                crate::word_as(this),
                crate::word_as(TILE_NOT_FOUND_FORMAT),
                crate::word_as(tile_name)
            )
        );
    }
}

/// `use workbook`: with a book (or scroll) menu open, calls `0073b500` on it.
fn idle_use_workbook(e: &mut Engine, this: Ptr<MenuConsole>) {
    let menu = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(0x402u32))
    )
    .into_ret()
    .u32();
    let menu = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(menu),
            crate::word_as(0u32),
            crate::word_as(TYPE_TILE_MENU_BASE),
            crate::word_as(TYPE_TILE_MENU),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    if menu == 0 {
        e.call(0x0071_d030, &args![this, WORKBOOK_NEEDS_BOOK_MESSAGE]);
        return;
    }
    let parent = typed_call!(
        crate::sky::FAMILY,
        0x0063_9b40,
        crate::sky::precipitation::word_at_3c(e, crate::word_as(menu))
    )
    .into_ret()
    .u32();
    let book = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(parent),
            crate::word_as(0u32),
            crate::word_as(TYPE_MENU),
            crate::word_as(TYPE_BOOK_MENU),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    if book != 0 {
        typed_call!(
            crate::interface::FAMILY,
            0x0073_b500,
            crate::interface::framed::book_menu_use_workbook(e, crate::word_as(book))
        );
    }
}

/// `bat <file>`: runs each line of the file (or of `<file>.txt`) as a script.
fn idle_play_batch(e: &mut Engine, this: Ptr<MenuConsole>, ebp: u32) {
    let line = at(ebp, frame::LINE);
    let name = at(ebp, frame::BAT_NAME);
    let first = e.mem.u8(EMPTY_STRING);
    e.mem.set_u8(name, first);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(
            e,
            crate::word_as(name + 1),
            crate::word_as(0u32),
            crate::word_as(0x7fu32)
        )
    );
    e.call(SSCANF, &args![line, BAT_FORMAT, name]);
    if typed_call!(
        crate::crt::FAMILY,
        0x00ec_6130,
        crate::crt::string::strlen(e, crate::word_as(name))
    )
    .into_ret()
    .u32()
        == 0
    {
        e.call(PRINT_TO_CONSOLE, &args![FILENAME_REQUIRED_MESSAGE]);
        return;
    }
    let path = at(ebp, frame::BAT_PATH);
    let path_text = at(ebp, frame::BAT_PATH_WITH_EXTENSION);
    let first = e.mem.u8(EMPTY_STRING);
    e.mem.set_u8(path, first);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(
            e,
            crate::word_as(path + 1),
            crate::word_as(0u32),
            crate::word_as(0x103u32)
        )
    );
    e.mem.set_u8(path_text, first);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(
            e,
            crate::word_as(path_text + 1),
            crate::word_as(0u32),
            crate::word_as(0x103u32)
        )
    );
    typed_call!(
        crate::crt::FAMILY,
        0x0040_6d50,
        crate::crt::game_wrappers::strcat_s(
            e,
            crate::word_as(path),
            crate::word_as(0x104u32),
            crate::word_as(name)
        )
    );
    let mut file = open_file(e, path, 0, 0x4000, 0);
    let name_length = typed_call!(
        crate::forms::FAMILY,
        0x0044_a670,
        crate::forms::debug_string::text_length(e, crate::word_as(name))
    )
    .into_ret()
    .u32();
    let opened = file_is_open(e, file);
    let try_with_extension = !opened
        && !(name_length > 4
            && typed_call!(
                crate::game_update::FAMILY,
                0x0045_64f0,
                crate::game_update::tes_helpers::strnicmp(
                    e,
                    crate::word_as(name + name_length - 4),
                    crate::word_as(TXT_EXTENSION),
                    crate::word_as(4u32)
                )
            )
            .into_ret()
            .i32()
                == 0);
    if try_with_extension {
        delete_object(e, file);
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(path_text),
                crate::word_as(0x104u32),
                crate::word_as(path)
            )
        );
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(
                e,
                crate::word_as(path_text),
                crate::word_as(0x104u32),
                crate::word_as(TXT_EXTENSION)
            )
        );
        file = open_file(e, path_text, 0, 0x4000, 0);
    }
    if !file_is_open(e, file) {
        if typed_call!(
            crate::forms::FAMILY,
            0x0044_a670,
            crate::forms::debug_string::text_length(e, crate::word_as(path_text))
        )
        .into_ret()
        .u32()
            != 0
        {
            e.call(
                PRINT_TO_CONSOLE,
                &args![NEITHER_FILE_OPENED_FORMAT, path, path_text],
            );
        } else {
            e.call(PRINT_TO_CONSOLE, &args![FILE_NOT_OPENED_FORMAT, path]);
        }
    } else {
        let text = at(ebp, frame::BAT_LINE);
        loop {
            let read = e.vcall(file, 0x34, &args![text, 0xa28u32, 0xdu32]).u32();
            if read == 0 {
                break;
            }
            replace_line_feeds(e, text);
            if typed_call!(
                crate::crt::FAMILY,
                0x00ec_6130,
                crate::crt::string::strlen(e, crate::word_as(text))
            )
            .into_ret()
            .u32()
                > 1
            {
                e.call(PRINT_TO_CONSOLE, &args![SCRIPT_ECHO_FORMAT, text]);
                run_console_script(e, this, at(ebp, frame::BAT_SCRIPT), text);
            }
        }
    }
    delete_object(e, file);
}

/// `rbat [<file>]`: starts recording the commands entered, or (while
/// recording) saves them to the file, or cancels without a file name.
fn idle_record_batch(e: &mut Engine, this: Ptr<MenuConsole>, ebp: u32) {
    let line = at(ebp, frame::LINE);
    if !e.get(this, MenuConsole::bRecordingBatch) {
        e.call(PRINT_TO_CONSOLE, &args![RECORDING_STARTED_MESSAGE]);
        e.call(PRINT_TO_CONSOLE, &args![RECORDING_HELP_MESSAGE]);
        e.set(this, MenuConsole::bRecordingBatch, true);
        e.set(this, MenuConsole::iRecordingLineCount, 0);
        for i in 0..RECORDING_LINES as u32 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_46f0,
                crate::dispatch::forward::effectitem_forward_2(
                    e,
                    crate::word_as(this.addr() + 0x40 + i * RECORDING_LINE_SIZE),
                    crate::word_as(EMPTY_STRING)
                )
            );
        }
        return;
    }
    let name = at(ebp, frame::RBAT_NAME);
    let first = e.mem.u8(EMPTY_STRING);
    e.mem.set_u8(name, first);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(
            e,
            crate::word_as(name + 1),
            crate::word_as(0u32),
            crate::word_as(0x7fu32)
        )
    );
    e.call(SSCANF, &args![line, RBAT_FORMAT, name]);
    if typed_call!(
        crate::crt::FAMILY,
        0x00ec_6130,
        crate::crt::string::strlen(e, crate::word_as(name))
    )
    .into_ret()
    .u32()
        == 0
    {
        e.call(PRINT_TO_CONSOLE, &args![RECORDING_NO_FILENAME_MESSAGE]);
    } else if e.get(this, MenuConsole::iRecordingLineCount) <= 0 {
        e.call(PRINT_TO_CONSOLE, &args![RECORDING_EMPTY_MESSAGE]);
    } else {
        let file = open_file(e, name, 1, 0x1000, 1);
        if !file_is_open(e, file) {
            e.call(PRINT_TO_CONSOLE, &args![FILE_NOT_OPENED_FORMAT, name]);
        } else {
            let output = at(ebp, frame::RBAT_LINE);
            let mut i = 0i32;
            while i < e.get(this, MenuConsole::iRecordingLineCount) {
                let recorded = this.addr() + 0x40 + i as u32 * RECORDING_LINE_SIZE;
                e.call(
                    SNPRINTF,
                    &args![output, 0x64u32, RECORDED_LINE_FORMAT, recorded],
                );
                let length = typed_call!(
                    crate::forms::FAMILY,
                    0x0044_a670,
                    crate::forms::debug_string::text_length(e, crate::word_as(output))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_3180,
                    crate::forms::file_records::bs_file_update_bsfile_write(
                        e,
                        crate::word_as(file),
                        crate::word_as(output),
                        crate::word_as(length)
                    )
                );
                i += 1;
            }
            typed_call!(
                crate::archives::FAMILY,
                0x00af_fd10,
                crate::archives::files::close(e, crate::word_as(file))
            );
            e.call(PRINT_TO_CONSOLE, &args![BATCH_CREATED_FORMAT, name]);
        }
        delete_object(e, file);
    }
    e.set(this, MenuConsole::bRecordingBatch, false);
    e.set(this, MenuConsole::iRecordingLineCount, 0);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x0071_b210,
        menu_console_idle(Ptr<MenuConsole>, u32) -> u8
    )]
}
