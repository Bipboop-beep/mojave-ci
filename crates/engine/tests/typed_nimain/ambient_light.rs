//! Differential tests for `NiAmbientLight` (`00a75c00`, `00a75c10`, `00a9b360`..`00a9b430`).

use super::math_world::{all_viewer_doubles, make_viewer_strings, object_world};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{ambient_light, NIMAIN};

const LIGHT_COPY_MEMBERS: u32 = 0x00a7_1ec0;
const LIGHT_LINK_OBJECT: u32 = 0x00a7_1f50;
const LIGHT_CONSTRUCT: u32 = 0x00a7_1f60;
const LIGHT_DESTRUCT: u32 = 0x00a7_2010;
const LIGHT_LOAD_BINARY: u32 = 0x00a7_2080;
const LIGHT_SAVE_BINARY: u32 = 0x00a7_20f0;
const LIGHT_IS_EQUAL: u32 = 0x00a7_2160;
const LIGHT_GET_VIEWER_STRINGS: u32 = 0x00a7_21e0;
const LIGHT_REGISTER_STREAMABLES: u32 = 0x00a9_0010;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;

fn setup_void_thunk(e: &mut Engine, target: u32) -> Vec<u32> {
    e.register(target, |_, _| Ret::default());
    vec![e.mem.alloc(0xf0), e.mem.alloc(0x40)]
}

fn setup_bool_thunk(e: &mut Engine, target: u32, answer: u32) -> Vec<u32> {
    e.register_double(target, move |_, _| answer.into_ret());
    vec![e.mem.alloc(0xf0), e.mem.alloc(0x40)]
}

#[test]
fn ambient_light_rtti_and_thunks() {
    Diff::new(entry!(0x00a9_b390, ambient_light::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .setup(|_, _| vec![])
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_5c00, ambient_light::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| setup_void_thunk(e, LIGHT_LOAD_BINARY))
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a7_5c10,
        ambient_light::register_streamables(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| setup_bool_thunk(e, LIGHT_REGISTER_STREAMABLES, c.word(0)))
    .run()
    .assert_same();

    Diff::new(entry!(0x00a9_b360, ambient_light::link_object(Ptr, Ptr)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| setup_void_thunk(e, LIGHT_LINK_OBJECT))
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_b370, ambient_light::save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| setup_void_thunk(e, LIGHT_SAVE_BINARY))
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_b380, ambient_light::is_equal(Ptr, Ptr) -> bool))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| setup_bool_thunk(e, LIGHT_IS_EQUAL, c.word(0)))
        .run()
        .assert_same();
}

#[test]
fn ambient_light_destructor_clone_and_viewer_strings() {
    Diff::new(entry!(
        0x00a9_b3a0,
        ambient_light::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        e.register(LIGHT_DESTRUCT, |_, _| Ret::default());
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        vec![e.mem.alloc(0xf0), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_b3d0,
        ambient_light::create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, LIGHT_COPY_MEMBERS])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let alloc_ok = c.word(0) != 0;
        e.register_double(NI_NEW, move |e, a| {
            if alloc_ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
        });
        e.register(LIGHT_CONSTRUCT, |e, a| {
            e.mem.set_u8(a[0] + 0x9d, 0xff);
            a[0].into_ret()
        });
        e.register(LIGHT_COPY_MEMBERS, |_, _| Ret::default());
        vec![e.mem.alloc(0xf0), e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_b430,
        ambient_light::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[0x0096_ae90])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        object_world(e);
        all_viewer_doubles(e);
        e.map(0x011f_5000, 0x1000);
        e.mem.set_u32(0x011f_5f6c, 0x5151_00f0);
        e.register(LIGHT_GET_VIEWER_STRINGS, |_, _| Ret::default());
        let this = e.mem.alloc(0xf0);
        let strings = make_viewer_strings(e, 4, 2);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
