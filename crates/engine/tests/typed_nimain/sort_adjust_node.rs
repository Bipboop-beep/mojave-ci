//! Differential tests for `NiSortAdjustNode` (`gamebryo-033`, 10 functions).

use super::math_world::{make_rtti, make_stream, object_world, register_stream_doubles};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{sort_adjust_node, NIMAIN};
use engine_typed::scene::SCENE;

const NODE_ON_VISIBLE: u32 = 0x00a5_dbe0;
const NODE_DESTRUCT: u32 = 0x00a5_e930;
const NODE_CONSTRUCT: u32 = 0x00a5_ecb0;
const NOTHING_STUB: u32 = 0x00a8_9af0;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const MATRIX_EQ: u32 = 0x004d_9ae0;
const POINT_DIFFERS: u32 = 0x0043_9090;
const INT_MAP_SET_AT: u32 = 0x00b5_7ea0;
const CHILD_ARRAY_SET_SIZE: u32 = 0x0060_bef0;

const FAKE_READ: u32 = 0x00ff_6440;
const FAKE_WRITE: u32 = 0x00ff_6444;
const FAKE_SAVE_LINK: u32 = 0x00ff_6448;
const FAKE_GET_RTTI: u32 = 0x00ff_644c;

#[test]
fn sort_adjust_node_lifecycle_clone_and_on_visible() {
    Diff::new(entry!(0x00a9_5310, sort_adjust_node::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_5290,
        sort_adjust_node::process_clone(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .setup(|e, _| {
        object_world(e);
        let this = e.mem.alloc(0xb0);
        let cloning = super::math_world::cloning_process(e);
        e.register(0x00a5_3c30, |_, _| 0u32.into_ret());
        vec![this, cloning]
    })
    .goes_by_address(&[0x00a5_3c30])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_52a0,
        sort_adjust_node::create_object() -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, NODE_CONSTRUCT])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let ok = c.word(0) != 0;
        e.register_double(NI_NEW, move |e, a| {
            if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
        });
        e.register(NODE_CONSTRUCT, |_, a| a[0].into_ret());
        vec![]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_5320,
        sort_adjust_node::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NODE_DESTRUCT, NI_SIZED_DELETE])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        e.register(NODE_DESTRUCT, |_, _| Ret::default());
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        vec![e.mem.alloc(0xb0), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a9_5350, sort_adjust_node::on_visible(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NODE_ON_VISIBLE])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let obj0 = e.mem.alloc(0x40);
            e.mem.set_u32(obj0 + 0x30, 0x05);
            let obj1 = e.mem.alloc(0x40);
            e.mem.set_u32(obj1 + 0x30, 0x45);
            let arr = e.mem.alloc(12);
            e.mem.set_u32(arr + 4, obj0);
            e.mem.set_u32(arr + 8, obj1);
            let vis = e.mem.alloc(8);
            e.mem.set_u32(vis, arr);
            e.mem.set_u32(vis + 4, 1);
            let culler = e.mem.alloc(0x10);
            e.mem.set_u32(culler + 8, vis);
            e.register_double(NODE_ON_VISIBLE, move |e, _| {
                e.mem.set_u32(vis + 4, 3);
                Ret::default()
            });
            let this = e.mem.alloc(0xb0);
            e.mem.set_u32(this + 0xac, c.word(0));
            vec![this, culler]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_53b0,
        sort_adjust_node::create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        NI_NEW,
        NODE_CONSTRUCT,
        INT_MAP_SET_AT,
        0x0043_8170,
        0x0043_9fd0,
        0x00a6_2660,
        0x00ec_44d0,
        0x00ec_65a6,
        0x00ec_6bd2,
    ])
    .setup(|e, _| {
        object_world(e);
        e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(NODE_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(INT_MAP_SET_AT, |_, _| Ret::default());
        let this = e.mem.alloc(0xb0);
        e.mem.set_u32(this + 0xac, 1);
        let cloning = super::math_world::cloning_process(e);
        vec![this, cloning]
    })
    .run()
    .assert_same();
}

#[test]
fn sort_adjust_node_equality_and_streaming() {
    Diff::new(entry!(
        0x00a9_52e0,
        sort_adjust_node::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[MATRIX_EQ, POINT_DIFFERS, 0x00a5_b790])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .family(&engine_typed::dispatch::DISPATCH)
    .setup(|e, c| {
        object_world(e);
        let mode = c.word(0);
        e.register_double(MATRIX_EQ, move |_, _| u32::from(mode != 0).into_ret());
        e.register(POINT_DIFFERS, |_, _| 0u32.into_ret());
        let rtti = make_rtti(e, b"NiSortAdjustNode", 0);
        e.register_double(FAKE_GET_RTTI, move |_, _| rtti.into_ret());
        let vt = e.mem.alloc(0x10);
        e.mem.set_u32(vt + 8, FAKE_GET_RTTI);
        let a = e.mem.alloc(0xb0);
        let b = e.mem.alloc(0xb0);
        e.mem.set_u32(a, vt);
        e.mem.set_u32(b, vt);
        e.mem.set_u32(a + 0xac, 1);
        e.mem.set_u32(b + 0xac, if mode == 1 { 0 } else { 1 });
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a9_5410, sort_adjust_node::link_object(Ptr, Ptr)))
        .family(&NIMAIN)
        .family(&SCENE)
        .goes_by_address(&[
            CHILD_ARRAY_SET_SIZE,
            0x0043_8170,
            0x0043_9fd0,
            0x00a5_a310,
            0x00a6_2660,
            0x00ec_44d0,
            0x00ec_6bd2,
        ])
        .inputs(&[Input::Of(&[0x1400_0003, 0x1400_0004])])
        .setup(|e, c| {
            object_world(e);
            register_stream_doubles(e);
            e.register(CHILD_ARRAY_SET_SIZE, |_, _| Ret::default());
            let stream = make_stream(e, c.word(0), FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            e.register(0x00a6_3460, |_, _| Ret::default());
            e.register(0x00a6_3430, |_, _| Ret::default());
            vec![e.mem.alloc(0xb0), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_5440, sort_adjust_node::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .family(&SCENE)
        .goes_by_address(&[CHILD_ARRAY_SET_SIZE, POINT_DIFFERS])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            object_world(e);
            register_stream_doubles(e);
            e.register(CHILD_ARRAY_SET_SIZE, |_, _| Ret::default());
            let mode_val = if c.word(0) == 2 { 5u32 } else { 1u32 };
            e.register_double(FAKE_READ, move |e, a| {
                if a[2] == 4 {
                    e.mem.set_u32(a[1], mode_val);
                } else if a[2] == 2 {
                    e.mem.set_u16(a[1], 0);
                }
                a[2].into_ret()
            });
            let version = if c.word(0) == 0 {
                0x1400_0003
            } else {
                0x1400_0004
            };
            let stream = make_stream(e, version, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![e.mem.alloc(0xb0), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_54b0, sort_adjust_node::save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NOTHING_STUB])
        .setup(|e, _| {
            object_world(e);
            register_stream_doubles(e);
            e.register(NOTHING_STUB, |_, _| Ret::default());
            e.register(FAKE_WRITE, |_, a| a[2].into_ret());
            e.register(FAKE_SAVE_LINK, |_, _| Ret::default());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            let this = e.mem.alloc(0xb0);
            e.mem.set_u32(this + 0xac, 1);
            vec![this, stream]
        })
        .run()
        .assert_same();
}
