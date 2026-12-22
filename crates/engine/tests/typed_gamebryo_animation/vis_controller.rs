//! Differential tests for `engine_typed::animation::vis_controller` (`NiVisController`).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::vis_controller;
use engine_typed::animation::ANIMATION;
use engine_typed::dispatch::DISPATCH;
use engine_typed::process::PROCESS;

const OPERATOR_NEW: u32 = 0x00aa_13e0;
const BASE_LINK_OBJECT: u32 = 0x00a5_7630;
const STREAM_READ_LINK_ID: u32 = 0x00a6_45b0;
const GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const BASE_COPY_TARGET: u32 = 0x00a3_8ef0;
const TIME_CONTROLLER_LOAD_BINARY: u32 = 0x00a6_d5e0;
const STREAM_RESOLVE_LINK_ID: u32 = 0x00a6_4620;
const TIME_CONTROLLER_GET_VIEWER_STRINGS: u32 = 0x00a6_d830;
const TIME_CONTROLLER_CONSTRUCT: u32 = 0x00a6_d220;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_BOOL: u32 = 0x00a7_d370;
const STRINGS_GROW: u32 = 0x0096_ad30;
const INTERLOCKED_INC: u32 = 0x00fd_f1c0;
const INTERLOCKED_DEC: u32 = 0x00fd_f1c4;
const DELETE_CB: u32 = 0x00ff_d300;
const COLLAPSE_CB: u32 = 0x00ff_d304;

#[test]
fn vis_controller_rtti_target_bool_and_factories() {
    Diff::new(entry!(0x00a4_4eb0, vis_controller::get_rtti() -> Ptr))
        .family(&ANIMATION)
        .setup(|_, _| vec![])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a4_4d00,
        vis_controller::get_target_bool_value(Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 0xfe, 0xff])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x38);
        let target = e.mem.alloc(0x40);
        let value = e.mem.alloc(4);
        e.mem.set_u32(this + 0x2c, target);
        e.mem.set_u32(target + 0x30, case.word(0));
        vec![this, value]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a4_4f10, vis_controller::create_object() -> Ptr))
        .family(&ANIMATION)
        .family(&DISPATCH)
        .goes_by_address(&[OPERATOR_NEW])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let ok = case.word(0) == 1;
            e.register_double(OPERATOR_NEW, move |e, a| {
                if ok {
                    e.mem.alloc(a[0]).into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            e.register(TIME_CONTROLLER_CONSTRUCT, |_, a| a[0].into_ret());
            vec![]
        })
        .goes_by_address(&[TIME_CONTROLLER_CONSTRUCT])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a4_4ec0,
        vis_controller::create_clone(Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .family(&DISPATCH)
    .goes_by_address(&[OPERATOR_NEW])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let ok = case.word(0) == 1;
        e.register_double(OPERATOR_NEW, move |e, a| {
            if ok {
                e.mem.alloc(a[0]).into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register(TIME_CONTROLLER_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(BASE_COPY_TARGET, |_, _| Ret::default());
        let this = e.mem.alloc(0x38);
        let cloning = e.mem.alloc(0x40);
        vec![this, cloning]
    })
    .goes_by_address(&[TIME_CONTROLLER_CONSTRUCT, BASE_COPY_TARGET])
    .run()
    .assert_same();
}

#[test]
fn vis_controller_load_link_and_viewer_strings() {
    Diff::new(entry!(0x00a4_4d20, vis_controller::load_binary(Ptr, Ptr)))
        .goes_by_address(&[0x00a5_d3a0])
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0x0a01_0067, 0x0a01_006d])])
        .setup(|e, case| {
            e.register(TIME_CONTROLLER_LOAD_BINARY, |_, _| Ret::default());
            e.register(STREAM_RESOLVE_LINK_ID, |_, _| 0u32.into_ret());
            e.register(STREAM_READ_LINK_ID, |_, _| Ret::default());
            let this = e.mem.alloc(0x38);
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 0xd8, case.word(0));
            vec![this, stream]
        })
        .goes_by_address(&[TIME_CONTROLLER_LOAD_BINARY])
        .goes_by_address(&[0x00a6_45b0, 0x00a6_4620])
        .run()
        .assert_same();

    Diff::new(entry!(0x00a4_4d50, vis_controller::link_object(Ptr, Ptr)))
        .family(&ANIMATION)
        .goes_by_address(&[OPERATOR_NEW, 0x00a5_d3a0])
        .inputs(&[
            Input::Of(&[0x0a01_0067, 0x0a01_0068]),
            Input::Of(&[0, 1, 2]),
        ])
        .expect_stops(|case| case.word(0) == 0x0a01_0067 && case.word(1) == 2)
        .setup(|e, case| {
            e.register(INTERLOCKED_INC, |e, a| {
                let v = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], v);
                v.into_ret()
            });
            e.register(INTERLOCKED_DEC, |e, a| {
                let v = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], v);
                v.into_ret()
            });
            e.register(BASE_LINK_OBJECT, |_, _| Ret::default());
            e.register(DELETE_CB, |_, _| Ret::default());
            e.register(COLLAPSE_CB, |_, _| Ret::default());
            super::interp_ctor_env(e);
            // Map NiBoolInterpolator vtable (0109a0b4) with collapse slot +0xbc.
            e.mem.set_u32(0x0109_a0b4 + 0xbc, COLLAPSE_CB);
            let data = e.mem.alloc(0x20);
            e.mem.set_u32(data + 4, 1);
            e.register_double(GET_OBJECT_FROM_LINK_ID, move |_, _| data.into_ret());
            let old_vt = e.mem.alloc(0xd0);
            e.mem.set_u32(old_vt + 4, DELETE_CB);
            let old = e.mem.alloc(0x18);
            e.mem.set_u32(old, old_vt);
            e.mem.set_u32(old + 4, 1);
            let made = if case.word(1) == 2 {
                0
            } else {
                e.mem.alloc(0x18)
            };
            e.register_double(OPERATOR_NEW, move |_, _| made.into_ret());
            let stream = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 0xd8, case.word(0));
            let this = e.mem.alloc(0x38);
            e.mem
                .set_u32(this + 0x34, if case.word(1) == 1 { old } else { 0 });
            vec![this, stream]
        })
        .goes_by_address(&[BASE_LINK_OBJECT])
        .goes_by_address(&[0x00a6_3430])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a4_4f40,
        vis_controller::get_viewer_strings(Ptr, Ptr)
    ))
    .goes_by_address(&[0x00a5_d3a0])
    .family(&ANIMATION)
    .family(&PROCESS)
    .inputs(&[Input::Of(&[0, 4])])
    .setup(|e, case| {
        e.map(0x011f_3000, 0x2000);
        e.mem.set_u32(0x011f_36b4, 0x0108_4444);
        e.mem.set_u32(0x011f_3714, 0x0108_5555);
        e.mem.set_u32(0x011f_3f08, 0x0108_6666);
        e.mem.set_u32(0x011f_4228, 0x0108_7777);
        e.register(TIME_CONTROLLER_GET_VIEWER_STRINGS, |_, _| Ret::default());
        e.register(NI_GET_VIEWER_STRING, |_, a| a[0].into_ret());
        e.register(NI_GET_VIEWER_STRING_BOOL, |_, a| a[0].into_ret());
        e.register(STRINGS_GROW, |e, a| {
            e.mem.set_u16(a[0] + 8, a[1] as u16);
            Ret::default()
        });
        let this = e.mem.alloc(0x38);
        let strings = e.mem.alloc(0x14);
        let buf = e.mem.alloc(0x40);
        e.mem.set_u32(strings + 4, buf);
        e.mem.set_u16(strings + 8, case.word(0) as u16);
        e.mem.set_u16(strings + 0xa, 0);
        e.mem.set_u16(strings + 0xe, 4);
        vec![this, strings]
    })
    .goes_by_address(&[TIME_CONTROLLER_GET_VIEWER_STRINGS, NI_GET_VIEWER_STRING])
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
