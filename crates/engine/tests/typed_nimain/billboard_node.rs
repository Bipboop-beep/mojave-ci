//! Differential tests for `NiBillboardNode` (`00a7db30`, `00a7db60`, `00a7e710`..`00a7e890`,
//! `00a93c40`, `00a9a730`).

use super::math_world::{
    all_viewer_doubles, make_pointer_map, make_rtti, make_stream, make_viewer_strings,
    object_world, register_stream_doubles, FAKE_STREAM_REG_OBJ,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{billboard_node, NIMAIN};
use engine_typed::scene::SCENE;

const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SPRINTF: u32 = 0x00a3_05b0;
const NODE_CONSTRUCT: u32 = 0x00a5_ecb0;
const STREAM_GET_OBJECT: u32 = 0x00a6_3430;
const STREAM_GET_COUNT: u32 = 0x00a6_3460;
const MATRIX_EQ: u32 = 0x004d_9ae0;
const POINT_DIFFERS: u32 = 0x0043_9090;
const BOUND_VIEWER_STRING: u32 = 0x00a7_fb20;
const CREATE_OBJECT_BY_NAME: u32 = 0x00a6_34b0;
const CHILD_ARRAY_SET_SIZE: u32 = 0x0060_bef0;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const FAKE_READ: u32 = 0x00ff_2240;
const FAKE_WRITE: u32 = 0x00ff_2244;
const FAKE_SAVE_LINK: u32 = 0x00ff_2248;
const FAKE_RTTI_A: u32 = 0x00ff_224c;
const FAKE_RTTI_B: u32 = 0x00ff_2250;

#[test]
fn billboard_node_factory_clone_and_equality() {
    Diff::new(entry!(0x00a7_e770, billboard_node::create_object() -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[NI_NEW, NODE_CONSTRUCT])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let ok = c.word(0) != 0;
            e.register_double(NI_NEW, move |e, a| {
                if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
            });
            e.register(NODE_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0] + 0xb0, 0xdead_beef);
                a[0].into_ret()
            });
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a7_e710,
        billboard_node::create_clone(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, NODE_CONSTRUCT, 0x00b5_7ea0])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .expect_stops(|c| c.word(0) == 0)
    .setup(|e, c| {
        object_world(e);
        let ok = c.word(0) != 0;
        e.register_double(NI_NEW, move |e, a| {
            if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
        });
        e.register(NODE_CONSTRUCT, |_, a| a[0].into_ret());
        let this = e.mem.alloc(0xb4);
        e.mem.set_u16(this + 0xac, 0x0013);
        let cloning = e.mem.alloc(0x10);
        let pmap = make_pointer_map(e, &[]);
        e.mem.set_u32(cloning, pmap);
        e.mem.set_u32(cloning + 4, pmap);
        vec![this, cloning]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_db30,
        billboard_node::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_FREE, MATRIX_EQ, POINT_DIFFERS])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        object_world(e);
        let rtti_a = make_rtti(e, b"NiBillboardNode", 0);
        let rtti_b = make_rtti(e, b"Other", 0);
        e.register_double(FAKE_RTTI_A, move |_, _| rtti_a.into_ret());
        e.register_double(FAKE_RTTI_B, move |_, _| rtti_b.into_ret());
        let vt_a = e.mem.alloc(0x20);
        let vt_b = e.mem.alloc(0x20);
        e.mem.set_u32(vt_a + 8, FAKE_RTTI_A);
        e.mem.set_u32(vt_b + 8, FAKE_RTTI_B);
        e.register(MATRIX_EQ, |_, _| 1u32.into_ret());
        e.register(POINT_DIFFERS, |_, _| 0u32.into_ret());
        let this = e.mem.alloc(0xb4);
        let other = e.mem.alloc(0xb4);
        e.mem.set_u32(this, vt_a);
        e.mem
            .set_u32(other, if c.word(0) == 0 { vt_b } else { vt_a });
        e.mem.set_u16(this + 0xac, 0x0003);
        e.mem
            .set_u16(other + 0xac, if c.word(0) == 1 { 0x0004 } else { 0x000b });
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn billboard_node_streaming_and_viewer_strings() {
    Diff::new(entry!(
        0x00a9_3c40,
        billboard_node::register_streamables(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        object_world(e);
        let ok = c.word(0);
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        e.register_double(FAKE_STREAM_REG_OBJ, move |_, _| ok.into_ret());
        vec![e.mem.alloc(0xb4), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a9_a730, billboard_node::link_object(Ptr, Ptr)))
        .family(&NIMAIN)
        .family(&SCENE)
        .goes_by_address(&[CHILD_ARRAY_SET_SIZE])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            e.register(CHILD_ARRAY_SET_SIZE, |_, _| Ret::default());
            e.register(STREAM_GET_COUNT, |_, _| 0u32.into_ret());
            e.register(STREAM_GET_OBJECT, |_, _| 0u32.into_ret());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![e.mem.alloc(0xb4), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_e7b0, billboard_node::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[0x0043_9090])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0x0401_0000, 0x0500_0000, 0x1402_0007])])
        .setup(|e, c| {
            object_world(e);
            register_stream_doubles(e);
            e.register(CREATE_OBJECT_BY_NAME, |_, _| 0u32.into_ret());
            e.register(0x0043_9090, |_, _| 0u32.into_ret());
            e.register(FAKE_READ, |e, a| {
                if a[2] == 2 {
                    e.mem.set_u16(a[1], 0x0142);
                }
                a[2].into_ret()
            });
            let stream = make_stream(e, c.word(0), FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            e.mem.set_u16(stream + 0x284, 0xabcd);
            vec![e.mem.alloc(0xb4), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_e850, billboard_node::save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .family(&SCENE)
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            register_stream_doubles(e);
            e.register(FAKE_WRITE, |_, a| a[2].into_ret());
            e.register(FAKE_SAVE_LINK, |_, _| Ret::default());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            let this = e.mem.alloc(0xb4);
            e.mem.set_u16(this + 0xac, 0x000b);
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a7_db60,
        billboard_node::get_viewer_string(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        e.register(NI_SPRINTF, |e, a| {
            e.mem.set_u32(a[0], a[2]);
            0u32.into_ret()
        });
        e.register(BOUND_VIEWER_STRING, |_, a| (0x6b00_0000 ^ a[0]).into_ret());
        let name = e.mem.alloc(16);
        for (i, &b) in b"m_eMode\0".iter().enumerate() {
            e.mem.set_u8(name + i as u32, b);
        }
        vec![name, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_e890,
        billboard_node::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, STRINGS_SET_AT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 3, 7])])
    .setup(|e, c| {
        object_world(e);
        all_viewer_doubles(e);
        e.map(0x0109_d000, 0x1000);
        for (i, &b) in b"m_eMode\0".iter().enumerate() {
            e.mem.set_u8(0x0109_debc + i as u32, b);
        }
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        e.register(NI_SPRINTF, |e, a| {
            e.mem.set_u32(a[0], a[2]);
            0u32.into_ret()
        });
        e.register(BOUND_VIEWER_STRING, |_, a| (0x6b00_0000 ^ a[0]).into_ret());
        let this = e.mem.alloc(0xb4);
        e.mem.set_u16(this + 0xac, c.word(0) as u16);
        let strings = make_viewer_strings(e, 4, 4);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
