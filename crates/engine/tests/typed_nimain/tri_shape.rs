//! Differential tests for `NiTriShape` (`00a74410`..`00a74690`, excluding `00a74600`).

use super::math_world::{all_viewer_doubles, make_pointer_map, make_viewer_strings, object_world};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{tri_shape, NIMAIN};

const AV_CONSTRUCT: u32 = 0x00a5_aa20;
const STATE_CONSTRUCT: u32 = 0x00a8_9ab0;
const CLONE_MAP_SET_AT: u32 = 0x00b5_7ea0;
const TRI_BASED_DATA_CONSTRUCT: u32 = 0x00a8_a920;
const TRI_LIST: u32 = 0x00a7_b850;
const GEOM_RENDER_IMMEDIATE: u32 = 0x00a8_0610;
const TRI_BASED_CONSTRUCT: u32 = 0x00a8_9740;
const TRI_BASED_DESTRUCT: u32 = 0x00a8_9760;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const FAKE_RENDER_SHAPE: u32 = 0x00ff_3180;
const FAKE_SET_MODEL: u32 = 0x00ff_3184;

#[test]
fn tri_shape_all_functions() {
    Diff::new(entry!(0x00a7_4520, tri_shape::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a7_4410,
        tri_shape::construct_from_arrays(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        NI_NEW,
        TRI_BASED_DATA_CONSTRUCT,
        AV_CONSTRUCT,
        STATE_CONSTRUCT,
    ])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_world(e);
        let ok = c.word(0) != 0;
        e.register_double(NI_NEW, move |e, a| {
            if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
        });
        e.register(TRI_BASED_DATA_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(AV_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(STATE_CONSTRUCT, |_, a| a[0].into_ret());
        vec![e.mem.alloc(0xc4), 3, 0x100, 0, 0, 0, 0, 1, 1, 0x200]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a7_4480, tri_shape::construct_with_data(Ptr, Ptr) -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[AV_CONSTRUCT, STATE_CONSTRUCT])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            object_world(e);
            e.register(AV_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(STATE_CONSTRUCT, |_, a| a[0].into_ret());
            let data = if c.word(0) != 0 {
                let d = e.mem.alloc(0x58);
                e.mem.set_u32(d + 4, 1);
                d
            } else {
                0
            };
            vec![e.mem.alloc(0xc4), data]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a7_4530,
        tri_shape::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[TRI_BASED_DESTRUCT, NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        e.register(TRI_BASED_DESTRUCT, |_, _| Ret::default());
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        vec![e.mem.alloc(0xc4), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_4560,
        tri_shape::get_model_triangle(Ptr, u32, u32, u32, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[TRI_LIST])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 2, 0x5556])])
    .setup(|e, c| {
        let list = e.mem.alloc(0x40);
        for i in 0..16u32 {
            e.mem.set_u16(list + i * 2, (i + 1) as u16);
        }
        e.register_double(TRI_LIST, move |_, _| list.into_ret());
        let data = e.mem.alloc(0x58);
        e.mem.set_u32(data + 0x20, 0x0200_0000);
        let this = e.mem.alloc(0xc4);
        e.mem.set_u32(this + 0xb8, data);
        let out = e.mem.alloc(12);
        vec![this, c.word(0), out, out + 4, out + 8]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a7_45c0, tri_shape::render_immediate(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[GEOM_RENDER_IMMEDIATE])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            e.register(GEOM_RENDER_IMMEDIATE, |_, _| Ret::default());
            e.register(FAKE_RENDER_SHAPE, |_, _| Ret::default());
            let vt = e.mem.alloc(0x1c0);
            e.mem.set_u32(vt + 0x1ac, FAKE_RENDER_SHAPE);
            let renderer = e.mem.alloc(0x210);
            e.mem.set_u32(renderer, vt);
            e.mem.set_u32(renderer + 0x200, c.word(0));
            e.mem.set_u8(renderer + 0x208, c.word(1) as u8);
            vec![e.mem.alloc(0xc4), renderer]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_4640, tri_shape::create_clone(Ptr, Ptr) -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[NI_NEW, TRI_BASED_CONSTRUCT, CLONE_MAP_SET_AT])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            object_world(e);
            let ok = c.word(0) != 0;
            e.map(0x0109_d000, 0x1000);
            e.mem.set_u32(0x0109_d454 + 0xe4, FAKE_SET_MODEL);
            let vt = e.mem.alloc(0xf0);
            e.mem.set_u32(vt + 0xe4, FAKE_SET_MODEL);
            e.register(FAKE_SET_MODEL, |_, _| Ret::default());
            if !ok {
                e.map(0, 0xc4);
                e.mem.set_u32(0, vt);
            }
            e.register_double(NI_NEW, move |e, a| {
                if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
            });
            e.register(TRI_BASED_CONSTRUCT, |_, a| a[0].into_ret());
            let this = e.mem.alloc(0xc4);
            let cloning = e.mem.alloc(0x10);
            let pmap = make_pointer_map(e, &[]);
            e.mem.set_u32(cloning, pmap);
            e.mem.set_u32(cloning + 4, pmap);
            vec![this, cloning]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_4690, tri_shape::get_viewer_strings(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[ARRAY_SET_AT, NI_ALLOC])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[1, 10])])
        .setup(|e, c| {
            object_world(e);
            all_viewer_doubles(e);
            let this = e.mem.alloc(0xc4);
            let strings = make_viewer_strings(e, c.word(0) as u16, 4);
            vec![this, strings]
        })
        .goes_by_address(&[0x0096_ad30])
        .run()
        .assert_same();
}
