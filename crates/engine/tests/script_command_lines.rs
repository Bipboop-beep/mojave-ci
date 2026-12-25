//! A game command's arguments from the script's text to its handler: compiled by the game's
//! `StandardCompile` (`005b1ba0`) and read back through its argument reader `005accb0` as the
//! command's handler calls it, on a line of its own and inside `set` and `if`
//! (`ReplaceVariablesAndFunctions`, `005b1570`; whole lines by `CompileLine`, `005aff40`, run by
//! `CExpression::Eval`, `00593db0`):
//! - plain arguments come back as their values;
//! - an argument in parentheses is no word to the compiler: refused at a required parameter,
//!   dropped at an optional one;
//! - a string whose length is `0xFFFF` (a mod compiled with xNVSE's GECK holds such lines) is read
//!   as the length -1, a copy of 4 GB, the game's own crash.
//!
//! Here because this crate registers every translation. The stand-ins are the C runtime calls
//! that read its locale tables (character classes, case-blind compares, `atof`, `strtol`), the
//! number tests, the global lookup (no data handler here), the form cast, the error report's
//! message (recorded by its format) and printing, and the copy (`00401460`), which records a
//! copy of more than 64 KB instead of making it.

use engine as _;
use engine_core::prelude::*;
use std::cell::RefCell;

const AREA: u32 = 0x04a0_0000;
/// The compile data, the line, the parameters and their names, the compiled command read back,
/// its offset word, the outputs (a text buffer, an integer, a float), the script and its locals,
/// the expression text and output of `005b1570`, the line number it reads.
const BUF: u32 = AREA;
const LINE: u32 = AREA + 0x100;
const PARAMS: u32 = AREA + 0x800;
const NAMES: u32 = AREA + 0x900;
const DATA: u32 = AREA + 0x1000;
const OFFSET: u32 = AREA + 0x1f00;
const OUT_TEXT: u32 = AREA + 0x2000;
const OUT_INT: u32 = AREA + 0x2400;
const OUT_FLOAT: u32 = AREA + 0x2408;
const SCRIPT: u32 = AREA + 0x3000;
const LOCALS: u32 = AREA + 0x3400;
const EXPR_TEXT: u32 = AREA + 0x3800;
const EXPR_OUT: u32 = AREA + 0x3a00;
const EXPR_LINE: u32 = AREA + 0x3ffc;
/// The exe's data: the compiler's tables (the parameter types at `0118cdd4`, 8 bytes a type: +0
/// a variable may stand there, +1 it names an object; the keywords; the script commands from
/// `01190910`) and the globals the compile reads (the data handler).
const EXE_DATA: u32 = 0x0118_0000;
const PARAMETER_TYPES: u32 = 0x0118_cdd4;
const SCRIPT_COMMANDS: u32 = 0x0119_0910;
/// `ScriptError`'s message format (`00407000`, recorded) and its printing.
const VSPRINTF: u32 = 0x0040_7000;
const STRING_PRINTF: u32 = 0x0040_6f60;
const PREPARE_MESSAGE: u32 = 0x0046_4f30;
const CONSOLE_PRINT: u32 = 0x0070_3c00;
const SCRIPT_LOG: u32 = 0x005b_5e40;
/// "Missing parameter %s." (the exe's format).
const TEXT_MISSING_PARAMETER: u32 = 0x0103_9080;
/// The C runtime's locale readers, the number tests, `atof`, `strtol`, the global lookup, the
/// form cast, the copy.
const ISALNUM: u32 = 0x00ec_89e9;
const ISALPHA: u32 = 0x00ec_86e1;
const TOUPPER: u32 = 0x00ec_a7f4;
const TOLOWER: u32 = 0x00ec_67aa;
const STRICMP: u32 = 0x0040_4dc0;
const STRNICMP: u32 = 0x00ec_7ec0;
const IS_A_FLOAT: u32 = 0x004b_12d0;
const IS_AN_INTEGER: u32 = 0x004b_1230;
const ATOF: u32 = 0x00ec_a573;
const TEXT_TO_INTEGER: u32 = 0x00ec_a6bd;
const GET_GLOBAL: u32 = 0x0046_1700;
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const MEMCPY: u32 = 0x0040_1460;
/// The opcode of the game command the lines call.
const GAME_COMMAND: u32 = 0x1004;
/// The parameter types: a string, an integer, a float.
const STRING: u32 = 0;
const INTEGER: u32 = 1;
const FLOAT: u32 = 2;

/// A string argument of a command's compiled line, after its opcode and length, with `0xFFFF` where
/// the string's length stands: the count of arguments, `0xFFFF`, the bytes after it.
const STRING_OF_LENGTH_FFFF: [u8; 12] = [
    0x01, 0x00, 0xff, 0xff, 0x08, 0x00, b'S', 0x03, 0x00, b'a', b'b', b'c',
];

thread_local! {
    static FORMATS: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
    static BIG_COPIES: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
}

fn ret(v: u32) -> Ret {
    Ret {
        eax: v,
        ..Ret::default()
    }
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn text(e: &Engine, at: u32) -> Vec<u8> {
    let mut v = Vec::new();
    let mut a = at;
    while a != 0 && e.mem.u8(a) != 0 {
        v.push(e.mem.u8(a));
        a += 1;
    }
    v
}

fn lower(e: &Engine, at: u32) -> Vec<u8> {
    text(e, at).to_ascii_lowercase()
}

fn number(e: &Engine, at: u32) -> String {
    String::from_utf8_lossy(&text(e, at)).into_owned()
}

fn formats() -> Vec<u32> {
    FORMATS.with(|f| f.borrow().clone())
}

fn engine() -> Engine {
    let mut e = Engine::new_untyped_for_test();
    if !e.mem.is_mapped(AREA) {
        e.map(AREA, 0x4000);
    }
    if !e.mem.is_mapped(EXE_DATA) {
        e.map(EXE_DATA, 0x6_0000);
    }
    // The exe's bytes for the three types: a string is no variable and no object; an integer and
    // a float may be a variable.
    e.mem.write(PARAMETER_TYPES + STRING * 8, &[0, 0]);
    e.mem.write(PARAMETER_TYPES + INTEGER * 8, &[1, 0]);
    e.mem.write(PARAMETER_TYPES + FLOAT * 8, &[1, 0]);
    e.register(VSPRINTF, |e, a| {
        FORMATS.with(|f| f.borrow_mut().push(a[1]));
        e.mem.set_u8(a[0], 0);
        ret(0)
    });
    for quiet in [STRING_PRINTF, CONSOLE_PRINT, SCRIPT_LOG] {
        e.register(quiet, nothing);
    }
    e.register(PREPARE_MESSAGE, |_, a| ret(a[0]));
    e.register(ISALNUM, |_, a| {
        ret(u32::from(
            (a[0] as u8).is_ascii_alphanumeric() && a[0] < 0x80,
        ))
    });
    e.register(ISALPHA, |_, a| {
        ret(u32::from((a[0] as u8).is_ascii_alphabetic() && a[0] < 0x80))
    });
    e.register(TOUPPER, |_, a| {
        ret(u32::from((a[0] as u8).to_ascii_uppercase()))
    });
    e.register(TOLOWER, |_, a| {
        ret(u32::from((a[0] as u8).to_ascii_lowercase()))
    });
    e.register(STRICMP, |e, a| {
        if a[0] == 0 || a[1] == 0 {
            return ret(1);
        }
        ret(u32::from(lower(e, a[0]) != lower(e, a[1])))
    });
    e.register(STRNICMP, |e, a| {
        let n = a[2] as usize;
        let (x, y) = (lower(e, a[0]), lower(e, a[1]));
        let cut = |v: &[u8]| v.iter().take(n).copied().collect::<Vec<u8>>();
        ret(u32::from(cut(&x) != cut(&y)))
    });
    e.register(IS_A_FLOAT, |e, a| {
        ret(u32::from(number(e, a[0]).parse::<f64>().is_ok()))
    });
    e.register(IS_AN_INTEGER, |e, a| {
        ret(u32::from(number(e, a[0]).parse::<i32>().is_ok()))
    });
    e.register(ATOF, |e, a| Ret {
        st0: number(e, a[0]).parse().unwrap_or(0.0),
        ..Ret::default()
    });
    e.register(TEXT_TO_INTEGER, |e, a| {
        ret(number(e, a[0]).parse::<i32>().unwrap_or(0) as u32)
    });
    e.register(GET_GLOBAL, |_, _| ret(0));
    e.register(DYNAMIC_CAST, |_, _| ret(0));
    e.register(MEMCPY, |e, a| {
        if a[2] > 0x1_0000 {
            BIG_COPIES.with(|c| c.borrow_mut().push(a[2]));
            return ret(a[0]);
        }
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        ret(a[0])
    });
    e
}

/// The parameters of the given types at `PARAMS`, optional from index `optional_from` on.
fn parameters(e: &mut Engine, kinds: &[u32], optional_from: usize) {
    e.mem.write(NAMES, b"argument\0");
    for (i, kind) in kinds.iter().enumerate() {
        let p = PARAMS + 12 * i as u32;
        e.mem.set_u32(p, NAMES);
        e.mem.set_u32(p + 4, *kind);
        e.mem.set_u32(p + 8, u32::from(i >= optional_from));
    }
}

/// The arguments `args` of a line of the command compiled for `count` parameters: the answer, the
/// output, the formats of the errors reported.
fn compile(e: &mut Engine, count: u32, args: &str) -> (bool, Vec<u8>, Vec<u32>) {
    FORMATS.with(|f| f.borrow_mut().clear());
    e.mem.write(BUF, &[0; 0x58]);
    e.mem.write(LINE, &[0; 0x41c]);
    e.mem.set_u32(LINE, 1);
    e.mem.write(LINE + 4, args.as_bytes());
    e.mem.set_u32(LINE + 0x204, args.len() as u32);
    e.mem.set_u32(LINE + 0x410, GAME_COMMAND);
    let ok = e.call(0x005b_1ba0, &[count, PARAMS, LINE, BUF]).bool();
    let len = e.mem.u32(LINE + 0x40c).min(0x200);
    (ok, e.mem.bytes(LINE + 0x20c, len), formats())
}

/// The compiled command `output` put where a handler reads it (its opcode and length
/// before it, the offset word at its count) for a compiled script.
fn put_command(e: &mut Engine, output: &[u8]) {
    e.mem.set_u16(DATA, GAME_COMMAND as u16);
    e.mem.set_u16(DATA + 2, output.len() as u16);
    e.mem.write(DATA + 4, output);
    e.mem.set_u32(OFFSET, 4);
    // The script's form flags: compiled (bit 3; the exe's reader stores nothing without it).
    e.mem.set_u32(SCRIPT + 8, 8);
}

/// What a read back of three gave: the answer, the text, the integer, the float, the offset
/// word after.
#[derive(Debug, PartialEq)]
struct Read {
    ok: bool,
    text: Vec<u8>,
    int: i32,
    float: f32,
    offset: u32,
}

/// `output` read back through `005accb0` as a handler calls it (the outputs a text buffer, an
/// integer and a float).
fn read_three(e: &mut Engine, output: &[u8]) -> Read {
    put_command(e, output);
    e.mem.write(OUT_TEXT, &[0x55; 0x10]);
    e.mem.set_u8(OUT_TEXT + 0x10, 0);
    e.mem.set_i32(OUT_INT, -1);
    e.mem.set_f32(OUT_FLOAT, -1.0);
    let words = [
        PARAMS, DATA, OFFSET, 0, 0, SCRIPT, LOCALS, OUT_TEXT, OUT_INT, OUT_FLOAT,
    ];
    let ok = e.call(0x005a_ccb0, &words).bool();
    Read {
        ok,
        text: text(e, OUT_TEXT),
        int: e.mem.i32(OUT_INT),
        float: e.mem.f32(OUT_FLOAT),
        offset: e.mem.u32(OFFSET),
    }
}

/// A string, an integer and a float compile (the string's length and text, `n` and 4 bytes, `z` and
/// 8 bytes) and the game's reader gives them back, the offset past them; a `%` in the string is
/// text.
#[test]
fn plain_arguments_compile_and_read_back() {
    let mut e = engine();
    parameters(&mut e, &[STRING, INTEGER, FLOAT], 3);
    let (ok, output, errors) = compile(&mut e, 3, "\"%e\" 7 8");
    assert!(ok && errors.is_empty(), "{output:x?} {errors:x?}");
    assert_eq!(
        output,
        [
            &b"\x03\x00\x02\x00%en\x07\x00\x00\x00z"[..],
            &8.0f64.to_le_bytes()
        ]
        .concat()
    );
    assert_eq!(
        read_three(&mut e, &output),
        Read {
            ok: true,
            text: b"%e".to_vec(),
            int: 7,
            float: 8.0,
            offset: 4 + output.len() as u32,
        }
    );
}

/// A number and a string in parentheses at a required parameter are each refused ("missing
/// parameter", the line does not compile); at an optional parameter the argument is dropped (the
/// line compiles with one argument fewer).
#[test]
fn an_argument_in_parentheses_is_refused_or_dropped() {
    let mut e = engine();
    for (kind, args) in [(FLOAT, "(1 + 2)"), (STRING, "(\"abc\")")] {
        parameters(&mut e, &[kind], 1);
        let (ok, output, errors) = compile(&mut e, 1, args);
        assert!(!ok, "{args}: {output:x?}");
        assert_eq!(errors, vec![TEXT_MISSING_PARAMETER], "{args}");
    }
    parameters(&mut e, &[STRING, FLOAT], 1);
    let (ok, output, errors) = compile(&mut e, 2, "\"abc\" (1 + 2)");
    assert!(ok && errors.is_empty(), "{output:x?} {errors:x?}");
    assert_eq!(
        output, b"\x01\x00\x03\x00abc",
        "the optional argument dropped"
    );
}

/// A string argument whose length is `0xFFFF`: the reader takes it as -1 and copies 4 GB (the
/// original's crash; the copy is recorded here, not made).
#[test]
fn a_strings_length_of_ffff_is_a_copy_of_4_gb() {
    let mut e = engine();
    parameters(&mut e, &[STRING], 1);
    put_command(&mut e, &STRING_OF_LENGTH_FFFF);
    e.call(
        0x005a_ccb0,
        &[PARAMS, DATA, OFFSET, 0, 0, SCRIPT, LOCALS, OUT_TEXT],
    );
    assert_eq!(BIG_COPIES.with(|c| c.borrow().clone()), vec![0xffff_ffff]);
}

/// The command in the game's script table, at its opcode's record: its name, one float parameter,
/// compiled by `StandardCompile`, run by [`handler`].
fn table_command(e: &mut Engine) {
    let name = NAMES + 0x20;
    e.mem.write(name, b"GameCmd\0");
    let record = SCRIPT_COMMANDS + 0x28 * (GAME_COMMAND - 0x1000);
    e.mem.set_u32(record, name);
    e.mem.set_u32(record + 8, GAME_COMMAND);
    e.mem.set_u16(record + 0x12, 1);
    e.mem.set_u32(record + 0x14, PARAMS);
    e.mem.set_u32(record + 0x18, HANDLER);
    e.mem.set_u32(record + 0x1c, 0x005b_1ba0);
}

/// `expression` as `set` and `if` compile it (`ReplaceVariablesAndFunctions`): the answer
/// (the output's length, 0 on an error) and the output.
fn replace(e: &mut Engine, expression: &str) -> (u32, Vec<u8>) {
    FORMATS.with(|f| f.borrow_mut().clear());
    e.mem.write(BUF, &[0; 0x58]);
    e.mem.write(EXPR_TEXT, expression.as_bytes());
    e.mem.set_u8(EXPR_TEXT + expression.len() as u32, 0);
    e.mem.write(EXPR_OUT, &[0; 0x200]);
    e.mem.set_u32(EXPR_LINE, 1);
    let n = e
        .call(0x005b_1570, &[0, BUF, EXPR_LINE, EXPR_TEXT, EXPR_OUT])
        .u32();
    (n, e.mem.bytes(EXPR_OUT, n.min(0x200)))
}

/// A command inside `set` and `if`: `GameCmd 6` compiles to `X`, its opcode, the length and its
/// arguments, which read back as 6; `GameCmd (2 * 3)` is refused as on a line of its own.
#[test]
fn a_command_inside_set_and_if_compiles_by_the_same_rules() {
    let mut e = engine();
    parameters(&mut e, &[FLOAT], 1);
    table_command(&mut e);
    let (n, output) = replace(&mut e, "GameCmd 6");
    assert_ne!(n, 0, "{:x?}", formats());
    let arguments = [&b"\x01\x00z"[..], &6.0f64.to_le_bytes()].concat();
    let size = arguments.len() as u8;
    assert_eq!(output[..5], [b'X', 0x04, 0x10, size, 0]);
    assert_eq!(output[5..], arguments);
    put_command(&mut e, &arguments);
    e.mem.set_f32(OUT_FLOAT, -1.0);
    let words = [PARAMS, DATA, OFFSET, 0, 0, SCRIPT, LOCALS, OUT_FLOAT];
    assert!(e.call(0x005a_ccb0, &words).bool());
    assert_eq!(e.mem.f32(OUT_FLOAT), 6.0);
    let (n, _) = replace(&mut e, "GameCmd (2 * 3)");
    assert_eq!(n, 0, "refused");
    assert_eq!(formats(), vec![TEXT_MISSING_PARAMETER]);
}

/// Where `set` and `if` lines compile and run: the compile data, a line and the `endif` after
/// it, the script's data (the compile's output), the variable `f` and its name, an expression.
const AREA2: u32 = 0x04a1_0000;
const C_DATA: u32 = AREA2;
const C_LINE: u32 = AREA2 + 0x100;
const C_ENDIF: u32 = AREA2 + 0x600;
const C_OUTPUT: u32 = AREA2 + 0xc00;
const C_VAR: u32 = AREA2 + 0x1000;
const C_VAR_NAME: u32 = AREA2 + 0x1040;
const C_EXPR: u32 = AREA2 + 0x1100;
/// The command's handler (a stand-in's address).
const HANDLER: u32 = 0x0103_f100;
/// The expression operators' table (`0118cad0`, 8 bytes each: the number, the precedence, the
/// text), as the exe holds it.
const OPERATOR_TABLE: u32 = 0x0118_cad0;
const OPERATORS: [(u8, &[u8]); 16] = [
    (0, b"("),
    (0, b")"),
    (1, b"&&"),
    (2, b"||"),
    (3, b"<="),
    (3, b"<"),
    (3, b">="),
    (3, b">"),
    (3, b"=="),
    (3, b"!="),
    (4, b"-"),
    (4, b"+"),
    (5, b"*"),
    (5, b"/"),
    (5, b"%"),
    (6, b"~"),
];

/// The command's handler as `005ac7a0` calls it (words: the parameters, the data, the reference,
/// the container, the script, the locals, the result, the offset's address): its one float read
/// through `005accb0` as a handler reads it, and given as the result.
fn handler(e: &mut Engine, a: &[u32]) -> Ret {
    let (params, data, reference, container) = (a[0], a[1], a[2], a[3]);
    let (script, locals, result, offset) = (a[4], a[5], a[6], a[7]);
    let value = e.with_stack(8, |e, out| {
        let words = [
            params,
            data,
            offset,
            reference,
            container,
            script,
            locals,
            out.addr(),
        ];
        if e.call(0x005a_ccb0, &words).bool() {
            e.mem.f32(out.addr())
        } else {
            f32::NAN
        }
    });
    e.mem.set_f64(result, f64::from(value));
    ret(1)
}

/// The engine for whole lines: the operators, the command (one float parameter), the variable `f`
/// (a float, id 1), a compiled script whose data is the compile's output.
fn line_engine() -> Engine {
    let mut e = engine();
    if !e.mem.is_mapped(AREA2) {
        e.map(AREA2, 0x2000);
    }
    for (number, (precedence, text)) in OPERATORS.iter().enumerate() {
        let entry = OPERATOR_TABLE + number as u32 * 8;
        e.mem.set_u32(entry, number as u32);
        e.mem.set_u8(entry + 4, *precedence);
        e.mem.write(entry + 5, text);
    }
    parameters(&mut e, &[FLOAT], 1);
    table_command(&mut e);
    e.register(HANDLER, handler);
    e.mem.write(C_VAR_NAME, b"f\0");
    e.mem.set_u32(C_VAR, 1);
    e.mem.set_u32(C_VAR + 0x18, C_VAR_NAME);
    e.mem.set_u32(SCRIPT + 8, 8);
    e.mem.set_u32(SCRIPT + 0x30, C_OUTPUT);
    e.mem.set_u32(C_DATA + 0x20, C_OUTPUT);
    e
}

/// One line (`opcode`, `text` after its command word, number 1, an `endif` numbered 2 after
/// it) compiled by `CompileLine` (`005aff40`) onto the script's data: where it starts there.
fn compile_line(e: &mut Engine, opcode: u32, text: &str) -> Option<u32> {
    FORMATS.with(|f| f.borrow_mut().clear());
    e.mem.set_u32(C_DATA + 0x3c, C_VAR);
    e.mem.set_u32(C_DATA + 0x40, 0);
    e.mem.set_u32(C_DATA + 0x50, C_ENDIF);
    e.mem.set_u32(C_DATA + 0x54, 0);
    e.mem.write(C_ENDIF, &[0; 0x41c]);
    e.mem.set_u32(C_ENDIF, 2);
    e.mem.set_u32(C_ENDIF + 0x410, 0x19);
    e.mem.write(C_LINE, &[0; 0x41c]);
    e.mem.set_u32(C_LINE, 1);
    e.mem.write(C_LINE + 4, text.as_bytes());
    e.mem.set_u32(C_LINE + 0x204, text.len() as u32);
    e.mem.set_u32(C_LINE + 0x410, opcode);
    let start = e.mem.u32(C_DATA + 0x24);
    let ok = e.call(0x005a_ff40, &[0, SCRIPT, C_DATA, C_LINE]).bool();
    ok.then_some(C_OUTPUT + start)
}

/// A compiled line's expression (`len` bytes at `at`) evaluated by `CExpression::Eval`
/// (`00593db0`) as the script runner does.
fn evaluate(e: &mut Engine, at: u32) -> f64 {
    let len = u32::from(e.mem.u16(at - 2));
    e.mem.write(C_EXPR, &[0; 0x720]);
    e.call(0x0059_3490, &[C_EXPR]);
    e.call(0x0059_3db0, &[C_EXPR, at, 0, 0, SCRIPT, LOCALS, len, 0])
        .f64()
}

/// Whole `set` and `if` lines, compiled by `CompileLine` one after the other and run by
/// `CExpression::Eval`: two `set f to GameCmd ...` lines and `if GameCmd 6 == 6` give their own
/// line's 3, 100 and true.
#[test]
fn set_and_if_lines_run_their_commands() {
    let mut e = line_engine();
    let first = compile_line(&mut e, 0x15, " f to GameCmd 3");
    let second = compile_line(&mut e, 0x15, " f to GameCmd 100");
    let condition = compile_line(&mut e, 0x16, " GameCmd 6 == 6");
    let (Some(first), Some(second), Some(condition)) = (first, second, condition) else {
        panic!("{:x?}", formats());
    };
    // A set line: the opcode, the size, the variable (`f` and its id), the expression's length and
    // bytes; an if line: the opcode, the size, the line count, the length.
    assert_eq!(evaluate(&mut e, first + 4 + 3 + 2), 3.0);
    assert_eq!(evaluate(&mut e, second + 4 + 3 + 2), 100.0);
    assert_eq!(evaluate(&mut e, condition + 4 + 2 + 2), 1.0);
}
