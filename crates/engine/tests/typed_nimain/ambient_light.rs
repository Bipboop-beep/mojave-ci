//! Differential tests for `NiAmbientLight` (`00a75c00`, `00a75c10`, `00a9b360`..`00a9b430`).

use super::math_world::{
    all_viewer_doubles, make_rtti, make_stream, make_viewer_strings, object_world, pool_world,
    register_stream_doubles,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{ambient_light, NIMAIN};

const LIGHT_COPY_MEMBERS: u32 = 0x00a7_1ec0;
const AV_CONSTRUCT: u32 = 0x00a5_aa20;
const AV_DESTRUCT: u32 = 0x00a5_a390;
const LIST_REMOVE_ALL: u32 = 0x00b7_1300;
const LOCK_TAKE: u32 = 0x0040_fbf0;
const POINTER_ASSIGN: u32 = 0x0066_b0d0;
const NOTHING_STUB: u32 = 0x00a8_9af0;
const COLORS_DIFFER: u32 = 0x0043_9090;
const CAMERA_REG_STREAMABLES: u32 = 0x00a6_ff10;
const COLOR_VIEWER: u32 = 0x00a6_96c0;
const STREAM_GET_OBJECT: u32 = 0x00a6_3430;
const STREAM_GET_COUNT: u32 = 0x00a6_3460;
const TRANSFORM_DIFFERS: u32 = 0x00a8_6c30;
const NEXT_INDEX_COUNTER: u32 = 0x011a_9b58;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const FAKE_READ: u32 = 0x00ff_2b00;
const FAKE_WRITE: u32 = 0x00ff_2b04;
const FAKE_SAVE_LINK: u32 = 0x00ff_2b08;
const FAKE_RTTI: u32 = 0x00ff_2b0c;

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
        .setup(|e, _| {
            object_world(e);
            register_stream_doubles(e);
            e.register(FAKE_READ, |_, a| a[2].into_ret());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![e.mem.alloc(0xf0), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a7_5c10,
        ambient_light::register_streamables(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let ans = c.word(0);
        e.register_double(CAMERA_REG_STREAMABLES, move |_, _| ans.into_ret());
        vec![e.mem.alloc(0xf0), e.mem.alloc(0x40)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a9_b360, ambient_light::link_object(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[LOCK_TAKE, POINTER_ASSIGN, NOTHING_STUB])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            pool_world(e, 1);
            e.register(STREAM_GET_COUNT, |_, _| 0u32.into_ret());
            e.register(STREAM_GET_OBJECT, |_, _| 0u32.into_ret());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![e.mem.alloc(0xf0), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_b370, ambient_light::save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NOTHING_STUB])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            register_stream_doubles(e);
            e.register(FAKE_WRITE, |_, a| a[2].into_ret());
            e.register(FAKE_SAVE_LINK, |_, _| Ret::default());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![e.mem.alloc(0xf0), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_b380,
        ambient_light::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[COLORS_DIFFER, 0x00aa_10f0])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        object_world(e);
        e.register(TRANSFORM_DIFFERS, |_, _| 0u32.into_ret());
        e.register(COLORS_DIFFER, |_, _| 0u32.into_ret());
        let rtti = make_rtti(e, b"NiAmbientLight", 0);
        e.register_double(FAKE_RTTI, move |_, _| rtti.into_ret());
        let vt = e.mem.alloc(0x20);
        e.mem.set_u32(vt + 8, FAKE_RTTI);
        let a = e.mem.alloc(0xf0);
        let b = e.mem.alloc(0xf0);
        e.mem.set_u32(a, vt);
        e.mem.set_u32(b, vt);
        e.mem.set_f32(a + 0xc4, 1.0);
        e.mem
            .set_f32(b + 0xc4, if c.word(0) != 0 { 1.0 } else { 0.5 });
        vec![a, b]
    })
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
    .goes_by_address(&[LIST_REMOVE_ALL, AV_DESTRUCT, NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        object_world(e);
        pool_world(e, 1);
        e.register(LIST_REMOVE_ALL, |_, _| Ret::default());
        e.register(AV_DESTRUCT, |_, _| Ret::default());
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
    .goes_by_address(&[NI_NEW, AV_CONSTRUCT, LIGHT_COPY_MEMBERS])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        object_world(e);
        e.map(0x011a_9000, 0x1000);
        e.mem.set_u32(NEXT_INDEX_COUNTER, 3);
        let alloc_ok = c.word(0) != 0;
        e.register_double(NI_NEW, move |e, a| {
            if alloc_ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
        });
        e.register(AV_CONSTRUCT, |_, a| a[0].into_ret());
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
    .goes_by_address(&[STRINGS_SET_AT, NI_ALLOC])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        object_world(e);
        all_viewer_doubles(e);
        e.register(COLOR_VIEWER, |_, a| (0x6c00_0000 ^ a[1]).into_ret());
        let this = e.mem.alloc(0xf0);
        let strings = make_viewer_strings(e, 16, 4);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
