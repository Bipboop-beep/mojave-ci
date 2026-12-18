//! Differential tests for `NiString` (`gamebryo-035`, 5 functions).

use super::math_world::{sync_doubles, ROUNDING_BY_THREAD};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{string, NIMAIN};

const GROWTH_SIZE: u32 = 0x00a8_8ac0;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const MEMCPY: u32 = 0x00ec_44d0;
const ATOF: u32 = 0x00ec_a573;
const MINUS_OR_ZERO: u32 = 0x0109_ec00;

fn alloc_cstr(e: &mut Engine, bytes: &[u8]) -> u32 {
    let p = e.mem.alloc(bytes.len() as u32 + 1);
    e.mem.set_cstr(p, bytes);
    p
}

fn setup_world(e: &mut Engine) {
    sync_doubles(e);
    e.map(0x0109_e000, 0x2000);
    e.mem.set_cstr(MINUS_OR_ZERO, b"-0");
    e.register(GROWTH_SIZE, |_, a| a[0].max(0x20).into_ret());
    e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register(NI_FREE, |_, _| Ret::default());
    e.register(MEMCPY, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        a[0].into_ret()
    });
    e.register(ATOF, |e, a| {
        let text = e.mem.cstr(a[0]);
        let st0 = match &text[..] {
            b"2.5" => 2.5,
            b"0.3" => 0.30000000000000004,
            b"nan" => f64::NAN,
            _ => 0.0,
        };
        Ret {
            st0,
            ..Ret::default()
        }
    });
}

#[test]
fn string_strpbrk() {
    Diff::new(entry!(0x00ec_bf20, string::strpbrk(Ptr, Ptr) -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let s = alloc_cstr(e, b"textures\\a/b.dds");
            let sep = alloc_cstr(e, b"/\\");
            let none = alloc_cstr(e, b"#");
            let empty = alloc_cstr(e, b"");
            match c.word(0) {
                0 => vec![s, sep],
                1 => vec![s, none],
                2 => vec![s, empty],
                _ => vec![empty, sep],
            }
        })
        .run()
        .assert_same();
}

#[test]
fn string_alloc_buffer_and_construct() {
    Diff::new(entry!(0x00a8_8b10, string::alloc_buffer(Ptr) -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[GROWTH_SIZE, NI_ALLOC, MEMCPY])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            setup_world(e);
            let text = match c.word(0) {
                0 => 0,
                1 => alloc_cstr(e, b"bone"),
                _ => alloc_cstr(e, b""),
            };
            vec![text]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a8_8b80, string::construct(Ptr, Ptr) -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[GROWTH_SIZE, NI_ALLOC, MEMCPY])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            setup_world(e);
            let holder = e.mem.alloc(4);
            let text = match c.word(0) {
                0 => 0,
                1 => alloc_cstr(e, b"bone"),
                _ => alloc_cstr(e, b""),
            };
            vec![holder, text]
        })
        .run()
        .assert_same();
}

#[test]
fn string_destruct() {
    Diff::new(entry!(0x00a8_8bc0, string::destruct(Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NI_FREE])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            setup_world(e);
            let holder = e.mem.alloc(4);
            if c.word(0) != 0 {
                let block = e.mem.alloc(0x20);
                e.mem.set_u32(block + 4, c.word(0));
                e.mem.set_u32(holder, block + 0x0c);
            }
            vec![holder]
        })
        .run()
        .assert_same();
}

#[test]
fn string_to_float() {
    Diff::new(entry!(0x00a8_8c00, string::to_float(Ptr, Ptr) -> bool))
        .family(&NIMAIN)
        .goes_by_address(&[ATOF])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, c| {
            setup_world(e);
            let holder = e.mem.alloc(4);
            let result = e.mem.alloc(4);
            let bytes: Option<&[u8]> = match c.word(0) {
                0 => None,
                1 => Some(b"2.5"),
                2 => Some(b"0.3"),
                3 => Some(b"nan"),
                4 => Some(b"abc"),
                5 => Some(b"0.0"),
                _ => Some(b"x-"),
            };
            if let Some(text) = bytes {
                let p = alloc_cstr(e, text);
                e.mem.set_u32(holder, p);
            }
            vec![holder, result]
        })
        .run()
        .assert_same();
}
