//! Differential tests for `NiIntegersExtraData` (`00a998e0`, `00a999b0`, `00a99b20`).

use super::math_world::{all_viewer_doubles, make_viewer_strings, object_world};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{integers_extra_data, NIMAIN};

const NI_NEW: u32 = 0x00aa_13e0;
const NI_ALLOC: u32 = 0x00aa_1070;
const CLONE_MAP_SET_AT: u32 = 0x00b5_7ea0;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

fn make_integers(e: &mut Engine, values: Option<&[u32]>, count: u32) -> u32 {
    let this = e.mem.alloc(0x14);
    e.mem.set_u32(this + 0x0c, count);
    if let Some(vals) = values {
        let block = e.mem.alloc((vals.len() as u32 * 4).max(4));
        for (i, &v) in vals.iter().enumerate() {
            e.mem.set_u32(block + 4 * i as u32, v);
        }
        e.mem.set_u32(this + 0x10, block);
    }
    this
}

#[test]
fn integers_extra_data_equality_clone_and_viewer_strings() {
    Diff::new(entry!(
        0x00a9_98e0,
        integers_extra_data::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        let (a, b) = match c.word(0) {
            0 => (make_integers(e, Some(&[7, 9]), 2), 0),
            1 => (
                make_integers(e, Some(&[7, 9]), 2),
                make_integers(e, Some(&[7]), 1),
            ),
            2 => (
                make_integers(e, Some(&[7, 9]), 2),
                make_integers(e, None, 2),
            ),
            3 => (
                make_integers(e, None, 2),
                make_integers(e, Some(&[7, 9]), 2),
            ),
            4 => (make_integers(e, None, 0), make_integers(e, None, 0)),
            5 => (
                make_integers(e, Some(&[7, 9]), 2),
                make_integers(e, Some(&[7, 10]), 2),
            ),
            _ => (
                make_integers(e, Some(&[7, 9]), 2),
                make_integers(e, Some(&[7, 9]), 2),
            ),
        };
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_99b0,
        integers_extra_data::create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, NI_ALLOC, CLONE_MAP_SET_AT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .expect_stops(|c| c.word(0) == 0)
    .setup(|e, c| {
        object_world(e);
        let ok = c.word(0) != 0;
        e.register_double(NI_NEW, move |e, a| {
            if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
        });
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        e.register(CLONE_MAP_SET_AT, |_, _| Ret::default());
        vec![make_integers(e, Some(&[5]), 1), e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_9b20,
        integers_extra_data::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[STRINGS_SET_AT, 0x00aa_1070])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        object_world(e);
        all_viewer_doubles(e);
        let this = match c.word(0) {
            0 => make_integers(e, None, 0),
            1 => make_integers(e, Some(&[7, 9]), 2),
            _ => make_integers(e, Some(&[0x11, 0x22, 0x33]), 3),
        };
        let strings = make_viewer_strings(e, if c.word(0) == 2 { 2 } else { 12 }, 4);
        if c.word(0) == 2 {
            e.register(0x0096_ad30, |e, a| {
                let new_buf = e.mem.alloc(a[1] * 4 + 4);
                e.mem.set_u32(a[0] + 4, new_buf);
                e.mem.set_u16(a[0] + 8, a[1] as u16);
                Ret::default()
            });
        }
        vec![this, strings]
    })
    .run()
    .assert_same();
}
