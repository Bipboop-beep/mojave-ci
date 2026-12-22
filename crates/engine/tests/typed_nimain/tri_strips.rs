//! Differential tests for `NiTriStrips` (7 functions in `00a71c40`..`00a71e70`,
//! excluding `00a71d70`).

use super::math_world::{all_viewer_doubles, make_pointer_map, make_viewer_strings, object_world};
use crate::configure::Configure;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{tri_strips, NIMAIN};

const AV_CONSTRUCT: u32 = 0x00a5_aa20;
const STATE_CONSTRUCT: u32 = 0x00a8_9ab0;
const TRI_STRIPS_DATA_CONSTRUCT: u32 = 0x00a7_5dc0;
const GEOM_RENDER_IMMEDIATE: u32 = 0x00a8_0610;
const TRI_BASED_CONSTRUCT: u32 = 0x00a8_9740;
const CLONE_MAP_SET_AT: u32 = 0x00b5_7ea0;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_NEW: u32 = 0x00aa_13e0;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const FAKE_RENDER_STRIPS: u32 = 0x00ff_3370;
const FAKE_GET_INDICES: u32 = 0x00ff_3374;
const FAKE_SET_MODEL: u32 = 0x00ff_3378;

fn strips_diff(diff: Diff) -> Diff {
    diff.family(&NIMAIN).control_words(&[MAIN_THREAD])
}

#[test]
fn tri_strips_constructors_rtti_render_clone_triangle_and_viewers() {
    Diff::new(entry!(0x00a7_1d20, tri_strips::get_rtti() -> Ptr))
        .with(strips_diff)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a7_1c40,
        tri_strips::construct_with_arrays(
            Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32
        ) -> Ptr
    ))
    .with(strips_diff)
    .goes_by_address(&[
        NI_NEW,
        TRI_STRIPS_DATA_CONSTRUCT,
        AV_CONSTRUCT,
        STATE_CONSTRUCT,
    ])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_world(e);
        let ok = c.word(0) != 0;
        e.register_double(NI_NEW, move |e, a| {
            if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
        });
        e.register(TRI_STRIPS_DATA_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(AV_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(STATE_CONSTRUCT, |_, a| a[0].into_ret());
        vec![
            e.mem.alloc(0xc4),
            4,
            0x100,
            0,
            0,
            0,
            1,
            0,
            2,
            1,
            0x200,
            0x300,
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_1cc0,
        tri_strips::construct_with_data(Ptr, Ptr) -> Ptr
    ))
    .with(strips_diff)
    .goes_by_address(&[AV_CONSTRUCT, STATE_CONSTRUCT])
    .setup(|e, _| {
        object_world(e);
        e.register(AV_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(STATE_CONSTRUCT, |_, a| a[0].into_ret());
        let data = e.mem.alloc(0x50);
        vec![e.mem.alloc(0xc4), data]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a7_1d30, tri_strips::render_immediate(Ptr, Ptr)))
        .with(strips_diff)
        .goes_by_address(&[GEOM_RENDER_IMMEDIATE])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            e.register(GEOM_RENDER_IMMEDIATE, |_, _| Ret::default());
            e.register(FAKE_RENDER_STRIPS, |_, _| Ret::default());
            let vt = e.mem.alloc(0x1c0);
            e.mem.set_u32(vt + 0x1b0, FAKE_RENDER_STRIPS);
            let renderer = e.mem.alloc(0x210);
            e.mem.set_u32(renderer, vt);
            let (mode, active) = match c.word(0) {
                0 => (0, 1),
                1 => (1, 1),
                2 => (2, 1),
                3 => (2, 0),
                _ => (3, 1),
            };
            e.mem.set_u32(renderer + 0x200, mode);
            e.mem.set_u8(renderer + 0x208, active);
            vec![e.mem.alloc(0xc4), renderer]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a7_1db0,
        tri_strips::create_clone(Ptr, Ptr) -> Ptr
    ))
    .with(strips_diff)
    .goes_by_address(&[NI_NEW, TRI_BASED_CONSTRUCT, CLONE_MAP_SET_AT])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_world(e);
        let ok = c.word(0) != 0;
        e.map(0x0109_c000, 0x2000);
        e.mem.set_u32(0x0109_cd44 + 0xe4, FAKE_SET_MODEL);
        let vt = e.mem.alloc(0xf0);
        e.mem.set_u32(vt + 0xe4, FAKE_SET_MODEL);
        e.register(FAKE_SET_MODEL, |_, _| Ret::default());
        if !ok {
            e.map(0, 0xd0);
            e.mem.set_u32(0, vt);
        }
        e.register_double(NI_NEW, move |e, a| {
            if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
        });
        e.register(TRI_BASED_CONSTRUCT, |_, a| a[0].into_ret());
        let cloning = e.mem.alloc(0x10);
        let pmap = make_pointer_map(e, &[]);
        e.mem.set_u32(cloning, pmap);
        e.mem.set_u32(cloning + 4, pmap);
        vec![e.mem.alloc(0xc4), cloning]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_1e00,
        tri_strips::get_model_triangle(Ptr, u32, u32, u32, u32)
    ))
    .with(strips_diff)
    .setup(|e, _| {
        e.register(FAKE_GET_INDICES, |e, a| {
            e.mem.set_u16(a[2], 2);
            e.mem.set_u16(a[3], 5);
            e.mem.set_u16(a[4], 9);
            Ret::default()
        });
        let vt = e.mem.alloc(0xb0);
        e.mem.set_u32(vt + 0xac, FAKE_GET_INDICES);
        let data = e.mem.alloc(0x50);
        e.mem.set_u32(data, vt);
        e.mem.set_u32(data + 0x20, 0x0040_0000);
        let this = e.mem.alloc(0xc4);
        e.mem.set_u32(this + 0xb8, data);
        let out = e.mem.alloc(12);
        vec![this, 3, out, out + 4, out + 8]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_1e70,
        tri_strips::get_viewer_strings(Ptr, Ptr)
    ))
    .with(strips_diff)
    .goes_by_address(&[ARRAY_SET_AT, NI_ALLOC])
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
