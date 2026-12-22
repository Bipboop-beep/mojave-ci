//! Differential tests for `NiScreenElements` (`gamebryo-031`, 6 functions).

use super::math_world::{all_viewer_doubles, make_viewer_strings, object_world};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{screen_elements, NIMAIN};

const SCREEN_ELEMENTS_RTTI: u32 = 0x011f_5b48;
const SCREEN_ELEMENTS_SIZE: u32 = 0xc4;

const ARRAY_SET_AT: u32 = 0x0096_ae90;
const AV_CONSTRUCT: u32 = 0x00a5_aa20;
const TRI_SHAPE_CONSTRUCT: u32 = 0x00a7_44a0;
const TRI_SHAPE_COPY_MEMBERS: u32 = 0x00a7_44c0;
const TRI_BASED_GEOM_DESTRUCT: u32 = 0x00a8_9760;
const STATE_CONSTRUCT: u32 = 0x00a8_9ab0;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const DRAW_INNER_FN: u32 = 0x0356_1000;

fn setup_world(e: &mut Engine, alloc_ok: bool) {
    object_world(e);
    all_viewer_doubles(e);
    e.mem.set_cstr(0x5151_0350, b"NiScreenElements");
    e.mem.set_u32(SCREEN_ELEMENTS_RTTI, 0x5151_0350);
    e.register(AV_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(STATE_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(TRI_SHAPE_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(TRI_SHAPE_COPY_MEMBERS, |_, _| Ret::default());
    e.register(TRI_BASED_GEOM_DESTRUCT, |_, _| Ret::default());
    e.register(NI_SIZED_DELETE, |_, _| Ret::default());
    e.register(DRAW_INNER_FN, |_, _| 0x55u32.into_ret());
    e.register_double(NI_NEW, move |e, a| {
        if alloc_ok {
            e.mem.alloc(a[0]).into_ret()
        } else {
            0u32.into_ret()
        }
    });
}

#[test]
fn screen_elements_all_functions() {
    Diff::new(entry!(0x00a8_7800, screen_elements::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();

    Diff::new(entry!(0x00a8_7790, screen_elements::draw(Ptr, Ptr) -> u32))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            setup_world(e, true);
            let this = e.mem.alloc(SCREEN_ELEMENTS_SIZE);
            let vt = e.mem.alloc(0x100);
            e.mem.set_u32(vt + 0xdc, DRAW_INNER_FN);
            e.mem.set_u32(this, vt);
            vec![this, 0x4444]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a8_7810,
        screen_elements::construct(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[AV_CONSTRUCT, STATE_CONSTRUCT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e, true);
        let this = e.mem.alloc(SCREEN_ELEMENTS_SIZE);
        let data = if c.word(0) != 0 {
            let d = e.mem.alloc(0x70);
            e.mem.set_u32(d + 4, 1);
            d
        } else {
            0
        };
        vec![this, data]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_7830,
        screen_elements::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[TRI_BASED_GEOM_DESTRUCT, NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_world(e, true);
        let this = e.mem.alloc(SCREEN_ELEMENTS_SIZE);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_7860,
        screen_elements::create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, TRI_SHAPE_CONSTRUCT, TRI_SHAPE_COPY_MEMBERS])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e, c.word(0) != 0);
        let this = e.mem.alloc(SCREEN_ELEMENTS_SIZE);
        vec![this, 0x7777]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_78b0,
        screen_elements::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, ARRAY_SET_AT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e, true);
        let this = e.mem.alloc(SCREEN_ELEMENTS_SIZE);
        let strings = make_viewer_strings(e, if c.word(0) != 0 { 0 } else { 8 }, 8);
        vec![this, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
