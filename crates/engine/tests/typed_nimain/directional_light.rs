//! Differential tests for `NiDirectionalLight` (`00a75c20`, `00a75c70`, `00a75c80`,
//! `00a75cf0`, `00a75d50`, `00a75d70`).

use super::math_world::{all_viewer_doubles, make_viewer_strings, object_world};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{directional_light, NIMAIN};

const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const LIGHT_CONSTRUCT: u32 = 0x00a7_1f60;
const LIGHT_DESTRUCT: u32 = 0x00a7_2010;
const LIGHT_COPY_MEMBERS: u32 = 0x00a7_1ec0;
const LIGHT_GET_VIEWER_STRINGS: u32 = 0x00a7_21e0;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

#[test]
fn directional_light_all_six_functions() {
    Diff::new(entry!(0x00a7_5c70, directional_light::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a7_5c20,
        directional_light::construct(Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        e.register(LIGHT_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], 0x0101_0101);
            a[0].into_ret()
        });
        let this = e.mem.alloc(0xfc);
        for offset in (0..0xfc).step_by(4) {
            e.mem.set_u32(this + offset, 0xdead_beef);
        }
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_5c80,
        directional_light::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 0xfffe])])
    .setup(|e, c| {
        e.register(LIGHT_DESTRUCT, |_, _| Ret::default());
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        vec![e.mem.alloc(0xfc), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_5d50,
        directional_light::create_object() -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let ok = c.word(0) != 0;
        e.register_double(NI_NEW, move |e, a| {
            if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
        });
        e.register(LIGHT_CONSTRUCT, |_, a| a[0].into_ret());
        vec![]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_5cf0,
        directional_light::create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, LIGHT_COPY_MEMBERS])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(LIGHT_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(LIGHT_COPY_MEMBERS, |_, _| Ret::default());
        let this = e.mem.alloc(0xfc);
        e.mem.set_f32(this + 0xf0, 0.25);
        e.mem.set_f32(this + 0xf4, -0.5);
        e.mem.set_f32(this + 0xf8, 0.75);
        vec![this, 0x77]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_5d70,
        directional_light::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[STRINGS_SET_AT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_world(e);
        all_viewer_doubles(e);
        e.register(LIGHT_GET_VIEWER_STRINGS, |_, _| Ret::default());
        let this = e.mem.alloc(0xfc);
        let strings = make_viewer_strings(e, if c.word(0) == 0 { 0 } else { 4 }, 2);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
