//! Differential tests for `NiLines` (`00a746e0`..`00a74830`, `00a80400`, `00a89770`,
//! `00a9b180`..`00a9b1a0`).

use super::math_world::{
    all_viewer_doubles, make_pointer_map, make_rtti, make_stream, make_viewer_strings,
    object_world, register_stream_doubles, FAKE_STREAM_REG_OBJ,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{lines, NIMAIN};

const NI_NEW: u32 = 0x00aa_13e0;
const NI_ALLOC: u32 = 0x00aa_1070;
const AV_CONSTRUCT: u32 = 0x00a5_aa20;
const STATE_CONSTRUCT: u32 = 0x00a8_9ab0;
const LINES_DATA_CONSTRUCT: u32 = 0x00a8_a680;
const GEOM_RENDER_IMMEDIATE: u32 = 0x00a8_0610;
const CLONE_MAP_SET_AT: u32 = 0x00b5_7ea0;
const POINTER_ASSIGN: u32 = 0x0066_b0d0;
const NOTHING_STUB: u32 = 0x00a8_9af0;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const MATRIX_EQ: u32 = 0x004d_9ae0;
const POINT_DIFFERS: u32 = 0x0043_9090;
const STREAM_GET_OBJECT: u32 = 0x00a6_3430;
const STREAM_GET_COUNT: u32 = 0x00a6_3460;
const FAKE_READ: u32 = 0x00ff_2840;
const FAKE_WRITE: u32 = 0x00ff_2844;
const FAKE_SAVE_LINK: u32 = 0x00ff_2848;
const FAKE_SLOT_SET_DATA: u32 = 0x00ff_284c;
const FAKE_SLOT_DRAW: u32 = 0x00ff_2850;
const FAKE_SLOT_RTTI: u32 = 0x00ff_2854;
const FAKE_SLOT_IS_EQUAL: u32 = 0x00ff_2858;
const FAKE_SLOT_REG: u32 = 0x00ff_285c;

#[test]
fn lines_rtti_constructors_render_clone_and_copy() {
    Diff::new(entry!(0x00a7_4790, lines::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a7_46e0,
        lines::construct(Ptr, u32, u32, u32, u32, u32, u32, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, LINES_DATA_CONSTRUCT, AV_CONSTRUCT, STATE_CONSTRUCT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_world(e);
        let ok = c.word(0) != 0;
        e.register_double(NI_NEW, move |e, a| {
            if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
        });
        e.register(LINES_DATA_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(AV_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(STATE_CONSTRUCT, |_, a| a[0].into_ret());
        vec![e.mem.alloc(0xc4), 1, 2, 3, 4, 5, 6, 7]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a7_4750, lines::create_object() -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[NI_NEW, AV_CONSTRUCT, STATE_CONSTRUCT])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let ok = c.word(0) != 0;
            e.register_double(NI_NEW, move |e, a| {
                if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
            });
            e.register(AV_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(STATE_CONSTRUCT, |_, a| a[0].into_ret());
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_47a0, lines::render_immediate(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[GEOM_RENDER_IMMEDIATE])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, c| {
            e.register(GEOM_RENDER_IMMEDIATE, |_, _| Ret::default());
            e.register(FAKE_SLOT_DRAW, |_, _| Ret::default());
            let vt = e.mem.alloc(0x200);
            e.mem.set_u32(vt + 0x1c4, FAKE_SLOT_DRAW);
            let renderer = e.mem.alloc(0x220);
            e.mem.set_u32(renderer, vt);
            e.mem.set_u32(renderer + 0x200, c.word(0));
            e.mem.set_u8(renderer + 0x208, c.word(1) as u8);
            vec![e.mem.alloc(0xc4), renderer]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a8_0400, lines::copy_members(Ptr, Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[CLONE_MAP_SET_AT])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            e.register(CLONE_MAP_SET_AT, |_, _| Ret::default());
            e.register(FAKE_SLOT_SET_DATA, |_, _| Ret::default());
            let vt = e.mem.alloc(0x100);
            e.mem.set_u32(vt + 0xe4, FAKE_SLOT_SET_DATA);
            let this = e.mem.alloc(0xc4);
            e.mem.set_u32(this + 0xb8, 0x4444);
            let clone = e.mem.alloc(0xc4);
            e.mem.set_u32(clone, vt);
            let cloning = e.mem.alloc(0x10);
            let map = make_pointer_map(e, &[]);
            e.mem.set_u32(cloning, map);
            vec![this, clone, cloning]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_47e0, lines::create_clone(Ptr, Ptr) -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[NI_NEW, AV_CONSTRUCT, STATE_CONSTRUCT, CLONE_MAP_SET_AT])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .expect_stops(|c| c.word(0) == 0)
        .setup(|e, c| {
            object_world(e);
            let ok = c.word(0) != 0;
            e.register_double(NI_NEW, move |e, a| {
                if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
            });
            e.register(AV_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(STATE_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(CLONE_MAP_SET_AT, |_, _| Ret::default());
            e.register(FAKE_SLOT_SET_DATA, |_, _| Ret::default());
            let mut slots = vec![0u32; 0x40];
            slots[0xe4 / 4] = FAKE_SLOT_SET_DATA;
            e.put_vtable(0x0109_d55c, &slots);
            let this = e.mem.alloc(0xc4);
            e.mem.set_u32(this + 0xb8, 0x55);
            let cloning = e.mem.alloc(0x10);
            let map = make_pointer_map(e, &[]);
            e.mem.set_u32(cloning, map);
            vec![this, cloning]
        })
        .run()
        .assert_same();
}

#[test]
fn lines_streaming_equality_and_viewer_strings() {
    Diff::new(entry!(0x00a7_4780, lines::link_object(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NOTHING_STUB, POINTER_ASSIGN])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            e.register(STREAM_GET_COUNT, |_, _| 0u32.into_ret());
            e.register(STREAM_GET_OBJECT, |_, _| 0u32.into_ret());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![e.mem.alloc(0xc4), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a8_9770, lines::is_equal(Ptr, Ptr) -> bool))
        .family(&NIMAIN)
        .goes_by_address(&[0x00aa_10f0, MATRIX_EQ, POINT_DIFFERS])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            object_world(e);
            e.register(MATRIX_EQ, |_, _| 1u32.into_ret());
            e.register(POINT_DIFFERS, |_, _| 0u32.into_ret());
            let rtti = make_rtti(e, b"NiLines", 0);
            e.register_double(FAKE_SLOT_RTTI, move |_, _| rtti.into_ret());
            let same = c.word(0);
            e.register_double(FAKE_SLOT_IS_EQUAL, move |_, _| same.into_ret());
            let vt = e.mem.alloc(0x80);
            e.mem.set_u32(vt + 8, FAKE_SLOT_RTTI);
            e.mem.set_u32(vt + 0x5c, FAKE_SLOT_IS_EQUAL);
            let a = e.mem.alloc(0xc4);
            let b = e.mem.alloc(0xc4);
            e.mem.set_u32(a, vt);
            e.mem.set_u32(b, vt);
            let da = e.mem.alloc(0x20);
            let db = e.mem.alloc(0x20);
            e.mem.set_u32(da, vt);
            e.mem.set_u32(db, vt);
            e.mem.set_u32(a + 0xb8, da);
            e.mem.set_u32(b + 0xb8, db);
            vec![a, b]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_b180, lines::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            register_stream_doubles(e);
            e.register(FAKE_READ, |_, a| a[2].into_ret());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![e.mem.alloc(0xc4), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_b190,
        lines::register_streamables(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_world(e);
        let ok = c.word(0);
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        e.register_double(FAKE_STREAM_REG_OBJ, move |_, _| ok.into_ret());
        e.register(FAKE_SLOT_REG, |_, _| 1u32.into_ret());
        let vt = e.mem.alloc(0x80);
        e.mem.set_u32(vt + 0x54, FAKE_SLOT_REG);
        let this = e.mem.alloc(0xc4);
        let data = e.mem.alloc(0x20);
        e.mem.set_u32(data, vt);
        e.mem.set_u32(this + 0xb8, data);
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a9_b1a0, lines::save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NOTHING_STUB])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            register_stream_doubles(e);
            e.register(FAKE_WRITE, |_, a| a[2].into_ret());
            e.register(FAKE_SAVE_LINK, |_, _| Ret::default());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![e.mem.alloc(0xc4), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_4830, lines::get_viewer_strings(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[STRINGS_SET_AT, NI_ALLOC])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            all_viewer_doubles(e);
            let this = e.mem.alloc(0xc4);
            let strings = make_viewer_strings(e, 16, 4);
            vec![this, strings]
        })
        .run()
        .assert_same();
}
