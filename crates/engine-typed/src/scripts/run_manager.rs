//! The script run manager's small members: the profiler timer's add, the thread's console-echo
//! byte, the runner's error report and its error code, the manager's clear, and a script
//! variable's byte swap and load. `ScriptRunManager::Run` itself is in [`super::run`].

use super::run::plus_18;
use super::FAMILY;
use crate::native::{float_precision, Real};
use engine_core::abi::Arg;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// The `SLSD` chunk tag, as the little-endian word the file reader returns.
const CHUNK_SLSD: u32 = 0x4453_4c53;
/// `sizeof(SCRIPT_LOCAL)` (Xbox PDB), the bytes `Load` reads.
const SCRIPT_LOCAL_SIZE: u32 = 0x18;
/// The thread's console-echo byte.
const TLS_CONSOLE_ECHO: u32 = 0x268;
const CONSOLE_PRINT: u32 = 0x0070_3c00;
const SCRIPT_LOG: u32 = 0x005b_5e40;
/// The runner's error byte and the size word of a script header.
const RUNNER_ERROR_BYTE: u32 = 0xa0;
const HEADER_DATA_SIZE: u32 = 8;

/// Every word after the declared arguments (a `cdecl` function's variable arguments): the entry
/// reads them all, as the translation's uniform form does.
pub struct VarArgs(pub Vec<u32>);

impl Arg for VarArgs {
    const WORDS: usize = 0;
    fn take(words: &[u32], i: &mut usize) -> Self {
        let rest = words[*i..].to_vec();
        *i = words.len();
        VarArgs(rest)
    }
    fn put(self, out: &mut Vec<u32>) {
        out.extend_from_slice(&self.0);
    }
}

// Typed from 005e1140
/// `Script::fProfilerTimer` (+0x34) plus `seconds`, one x87 step (`FLD dword`, `FADD`, `FSTP
/// dword`) at the running thread's precision.
pub fn profiler_add_seconds(e: &mut Engine, this: Ptr, seconds: f32) {
    fn at<R: Real>(timer: u32, seconds: u32) -> u32 {
        (R::load(timer) + R::load(seconds)).store()
    }
    let timer = e.mem.u32(this.addr() + 0x34);
    let sum = if float_precision() {
        at::<f32>(timer, seconds.to_bits())
    } else {
        at::<f64>(timer, seconds.to_bits())
    };
    e.mem.set_u32(this.addr() + 0x34, sum);
}

// Typed from 005e23f0
/// The thread's console-echo byte (TLS +0x268): set while a console command runs.
pub fn console_echo(e: &mut Engine) -> u8 {
    let tls = e.tls();
    e.mem.u8(tls + TLS_CONSOLE_ECHO)
}

// Typed from 005e2410
/// The runner's error report (`cdecl`, variable arguments after the format): formats into a
/// 0x108-byte buffer (`vsprintf`), prints it on the console while a console command runs
/// ([`console_echo`]) or logs it otherwise, clears the script's data size and sets the runner's
/// error byte.
#[allow(clippy::cast_possible_truncation)] // The exe's varargs list is 32-bit addressed.
pub fn report_error(e: &mut Engine, this: Ptr, script: Ptr, format: u32, rest: VarArgs) {
    let list = e.mem.alloc(4 * rest.0.len().max(1) as u32);
    for (i, word) in rest.0.iter().enumerate() {
        e.mem.set_u32(list + 4 * i as u32, *word);
    }
    e.with_stack(0x108, |e, buffer| {
        typed_call!(crate::dispatch::FAMILY, 0x0040_7000, crate::dispatch::forward::forward_vsprintf(e, crate::word_as(buffer), crate::word_as(format), crate::word_as(list)));
        if engine_core::typed_call!(crate::scripts::FAMILY, 0x005e_23f0, console_echo(e)) != 0 {
            let text = typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(buffer)); words buffer; unused 0u32);
            e.call(CONSOLE_PRINT, &args![text]);
        } else {
            let text = typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(buffer)); words buffer; unused 0u32);
            e.call(SCRIPT_LOG, &args![text]);
        }
    });
    e.mem.free(list);
    let header = typed_call!(FAMILY, 0x0050_0940, plus_18(e, script));
    e.mem.set_u32(header + HEADER_DATA_SIZE, 0);
    e.mem.set_u8(this.addr() + RUNNER_ERROR_BYTE, 1);
}

// Typed from 005e24b0
/// Stores an error code in the runner (+0x18); the second word (the script the caller passes) is
/// not read.
pub fn set_error_code(e: &mut Engine, this: Ptr, _unused_script: u32, code: u32) {
    e.mem.set_u32(this.addr() + 0x18, code);
}

// Typed from 005e2550
/// Frees the manager's cached runner (plain free: no destructor runs) and clears both runner
/// pointers.
pub fn manager_clear(e: &mut Engine, this: Ptr) {
    let runner = e.mem.u32(this.addr());
    if runner != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(runner))
        );
        e.mem.set_u32(this.addr(), 0);
    }
    e.mem.set_u32(this.addr() + 4, 0);
}

// Typed from 005e2870
pub fn swap_script_variable(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1080,
        crate::crt::game_wrappers::swap_word_in_place(e, crate::word_as(this), 0u32)
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_17f0,
        crate::forms::plugin_loading::swap_master_size(e, crate::word_as(this.addr() + 8), 0u32)
    );
}

// Typed from 005e2a20
/// `ScriptVariable::Load` (Xbox PDB): with a file whose current chunk is `SLSD`, reads the
/// chunk's 0x18 bytes into the variable's data (`this`) and byte-swaps them
/// ([`swap_script_variable`]) when the reader swaps. Nothing without a file or for another
/// chunk.
pub fn script_variable_load(e: &mut Engine, this: Ptr, file: Ptr) {
    if file.is_null() {
        return;
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_26b0,
        crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
    ) != CHUNK_SLSD
    {
        return;
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(this), crate::word_as(SCRIPT_LOCAL_SIZE)); registers file, this, SCRIPT_LOCAL_SIZE);
    if (typed_call!(
        crate::forms::FAMILY,
        0x0040_1680,
        crate::forms::lifecycle::tes_file_get_b_must_endian_convert(e, crate::word_as(file))
    ) != 0)
    {
        typed_call!(FAMILY, 0x005e_2870, swap_script_variable(e, this));
    }
}
