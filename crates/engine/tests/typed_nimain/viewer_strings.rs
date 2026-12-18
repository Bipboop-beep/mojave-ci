//! Differential tests for all 11 `NiGetViewerString` overloads (`00a7d330`..`00a7d5e0`).

use super::math_world::ROUNDING_BY_THREAD;
use crate::configure::Configure;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{viewer_strings, NIMAIN};

const NI_ALLOC: u32 = 0x00aa_1070;
const NI_SPRINTF: u32 = 0x00a3_05b0;

fn viewer_diff(diff: Diff) -> Diff {
    diff.family(&NIMAIN).goes_by_address(&[NI_ALLOC])
}

fn setup_name(e: &mut Engine, label: &[u8]) -> u32 {
    e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register(NI_SPRINTF, |_, _| Ret::default());
    let name = e.mem.alloc((label.len() + 1) as u32);
    e.mem.set_cstr(name, label);
    name
}

#[test]
fn viewer_strings_heading_bool_and_integers() {
    Diff::new(entry!(0x00a7_d330, viewer_strings::class_name(Ptr) -> Ptr))
        .with(viewer_diff)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let name = setup_name(e, if c.word(0) == 0 { b"" } else { b"NiNode" });
            vec![name]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a7_d370,
        viewer_strings::bool_value(Ptr, bool) -> Ptr
    ))
    .with(viewer_diff)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 0x100, 0x101])])
    .setup(|e, c| vec![setup_name(e, b"flag"), c.word(0)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_d3d0,
        viewer_strings::char_value(Ptr, i8) -> Ptr
    ))
    .with(viewer_diff)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0x41, 0x1234_56ff, 0x80])])
    .setup(|e, c| vec![setup_name(e, b"ch"), c.word(0)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_d410,
        viewer_strings::u8_value(Ptr, u8) -> Ptr
    ))
    .with(viewer_diff)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 0x1234_56ff, 0x7f])])
    .setup(|e, c| vec![setup_name(e, b"uc"), c.word(0)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_d450,
        viewer_strings::i16_value(Ptr, i16) -> Ptr
    ))
    .with(viewer_diff)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 0x1234_8000, 0x7fff])])
    .setup(|e, c| vec![setup_name(e, b"sh"), c.word(0)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_d490,
        viewer_strings::u16_value(Ptr, u16) -> Ptr
    ))
    .with(viewer_diff)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 0x1234_8000, 0xffff])])
    .setup(|e, c| vec![setup_name(e, b"us"), c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn viewer_strings_words_float_pointer_and_text() {
    Diff::new(entry!(
        0x00a7_d4d0,
        viewer_strings::i32_value(Ptr, i32) -> Ptr
    ))
    .with(viewer_diff)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 42, 0xffff_fff0])])
    .setup(|e, c| vec![setup_name(e, b"i"), c.word(0)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_d510,
        viewer_strings::u32_value(Ptr, u32) -> Ptr
    ))
    .with(viewer_diff)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 7, 0xffff_ffff])])
    .setup(|e, c| vec![setup_name(e, b"u"), c.word(0)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_d550,
        viewer_strings::f32_value(Ptr, f32) -> Ptr
    ))
    .with(viewer_diff)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        0x0000_0000,
        0x8000_0000,
        0x3fc0_0000,
        0x7f80_0001,
        0x7fc0_0005,
    ])])
    .setup(|e, c| vec![setup_name(e, b"f"), c.word(0)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_d5a0,
        viewer_strings::ptr_value(Ptr, u32) -> Ptr
    ))
    .with(viewer_diff)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 0x0100_0000, 0xdead_beef])])
    .setup(|e, c| vec![setup_name(e, b"p"), c.word(0)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_d5e0,
        viewer_strings::str_value(Ptr, Ptr) -> Ptr
    ))
    .with(viewer_diff)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let name = setup_name(e, b"key");
        let val = match c.word(0) {
            0 => 0,
            1 => {
                let p = e.mem.alloc(4);
                e.mem.set_cstr(p, b"");
                p
            }
            _ => {
                let p = e.mem.alloc(12);
                e.mem.set_cstr(p, b"hello");
                p
            }
        };
        vec![name, val]
    })
    .run()
    .assert_same();
}
