//! Differential tests for `NiStencilProperty` (`gamebryo-035`, 11 functions).

use super::math_world::{
    make_stream, make_viewer_strings, object_viewer_doubles, object_world, register_stream_doubles,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{stencil_property, NIMAIN};
use std::cell::Cell;
use std::rc::Rc;

const STENCIL_PROPERTY_RTTI: u32 = 0x011f_4a0c;
const DEFAULT_PROPERTY_SLOT: u32 = 0x011f_4a14;
const STENCIL_PROPERTY_SIZE: u32 = 0x24;
const FIELD_CONTROLLERS: u32 = 0x0c;
const FIELD_FLAGS: u32 = 0x18;
const FIELD_REF: u32 = 0x1c;
const FIELD_MASK: u32 = 0x20;

const ARRAY_SET_AT: u32 = 0x0096_ae90;
const OBJECT_NET_COPY_MEMBERS: u32 = 0x00a5_d7a0;
const BASE_SAVE_BINARY: u32 = 0x00a5_d7b0;
const BASE_IS_EQUAL: u32 = 0x00a6_2140;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_NEW: u32 = 0x00aa_13e0;
const CLONE_MAP_SET: u32 = 0x00b5_7ea0;
const FAKE_DELETE_THIS: u32 = 0x00ff_7360;
const FAKE_READ: u32 = 0x00ff_7364;
const FAKE_WRITE: u32 = 0x00ff_7368;
const FAKE_SAVE_LINK: u32 = 0x00ff_736c;

fn setup_world(e: &mut Engine) {
    object_world(e);
    object_viewer_doubles(e);
    register_stream_doubles(e);
    e.mem.set_cstr(0x5151_0240, b"NiStencilProperty");
    e.mem.set_u32(STENCIL_PROPERTY_RTTI, 0x5151_0240);
    e.mem.set_cstr(0x0109_c7d8, b"Enabled");
    e.mem.set_cstr(0x0109_cb7c, b"m_uiRef");
    e.mem.set_cstr(0x0109_cb70, b"m_uiMask");
    e.mem.set_cstr(0x0109_cb60, b"Test Funtion");
    e.mem.set_cstr(0x0109_cb4c, b"Test Fail Action");
    e.mem.set_cstr(0x0109_cb38, b"Depth Fail Action");
    e.mem.set_cstr(0x0109_cb24, b"Test Pass Action");
    e.mem.set_cstr(0x0109_cb18, b"Draw Mode");
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(OBJECT_NET_COPY_MEMBERS, |_, _| Ret::default());
    e.register(BASE_SAVE_BINARY, |_, _| Ret::default());
    e.register(BASE_IS_EQUAL, |_, _| 1u32.into_ret());
    e.register(CLONE_MAP_SET, |_, _| Ret::default());
    e.register(FAKE_DELETE_THIS, |_, _| Ret::default());
    e.register(FAKE_WRITE, |_, a| a[2].into_ret());
    e.register(FAKE_SAVE_LINK, |_, _| Ret::default());
}

#[test]
fn stencil_property_is_equal_and_static_viewer_strings() {
    Diff::new(entry!(
        0x00a6_f070,
        stencil_property::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BASE_IS_EQUAL])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_world(e);
        let base_eq = c.word(0);
        e.register_double(BASE_IS_EQUAL, move |_, _| base_eq.into_ret());
        let a = e.mem.alloc(STENCIL_PROPERTY_SIZE);
        let b = e.mem.alloc(STENCIL_PROPERTY_SIZE);
        match c.word(1) {
            0 => {}
            1 => e.mem.set_u16(b + FIELD_FLAGS, 1),
            2 => e.mem.set_u32(b + FIELD_REF, 1),
            _ => e.mem.set_u32(b + FIELD_MASK, 1),
        }
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_f0b0,
        stencil_property::viewer_string_test_func(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .setup(|e, c| {
        setup_world(e);
        let label = e.mem.alloc(16);
        e.mem.set_cstr(label, b"Test");
        vec![label, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_f1e0,
        stencil_property::viewer_string_action(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        setup_world(e);
        let label = e.mem.alloc(16);
        e.mem.set_cstr(label, b"Act");
        vec![label, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_f2d0,
        stencil_property::viewer_string_draw_mode(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        setup_world(e);
        let label = e.mem.alloc(16);
        e.mem.set_cstr(label, b"Mode");
        vec![label, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn stencil_property_lifecycle_and_cloning() {
    Diff::new(entry!(
        0x00a6_f390,
        stencil_property::create_clone(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, OBJECT_NET_COPY_MEMBERS, CLONE_MAP_SET])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_world(e);
        let this = e.mem.alloc(STENCIL_PROPERTY_SIZE);
        e.mem.set_u16(this + FIELD_FLAGS, 0x1234);
        e.mem.set_u32(this + FIELD_REF, 5);
        e.mem.set_u32(this + FIELD_MASK, 0xff);
        let cloning = e.mem.alloc(0x40);
        match c.word(0) {
            0 => {}
            1 => e.mem.set_u32(this + FIELD_CONTROLLERS, 0x7000),
            _ => {
                e.map(0, 0x100);
                e.mem.set_u32(this + FIELD_CONTROLLERS, 0x7000);
                e.register(NI_NEW, |_, _| 0u32.into_ret());
            }
        }
        vec![this, cloning]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_f410,
        stencil_property::create_object() -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        if c.word(0) == 0 {
            e.register(NI_NEW, |_, _| 0u32.into_ret());
        }
        vec![]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a6_f450, stencil_property::sdm_init()))
        .family(&NIMAIN)
        .goes_by_address(&[NI_NEW])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            setup_world(e);
            if c.word(0) == 1 {
                let vt = e.mem.alloc(0x10);
                e.mem.set_u32(vt + 4, FAKE_DELETE_THIS);
                let prev = e.mem.alloc(STENCIL_PROPERTY_SIZE);
                e.mem.set_u32(prev, vt);
                e.mem.set_u32(prev + 4, 1);
                e.mem.set_u32(DEFAULT_PROPERTY_SLOT, prev);
            }
            if c.word(1) == 0 {
                e.register(NI_NEW, |_, _| 0u32.into_ret());
            }
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a6_f4d0, stencil_property::sdm_shutdown()))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            setup_world(e);
            if c.word(0) != 0 {
                let vt = e.mem.alloc(0x10);
                e.mem.set_u32(vt + 4, FAKE_DELETE_THIS);
                let prev = e.mem.alloc(STENCIL_PROPERTY_SIZE);
                e.mem.set_u32(prev, vt);
                e.mem.set_u32(prev + 4, c.word(0));
                e.mem.set_u32(DEFAULT_PROPERTY_SLOT, prev);
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn stencil_property_stream_io_and_viewer_strings() {
    Diff::new(entry!(0x00a6_f500, stencil_property::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            setup_world(e);
            let ver = if c.word(0) == 0 {
                0x1401_0002
            } else {
                0x1401_0001
            };
            let words: &'static [u32] = match c.word(0) {
                0 => &[0xbeef, 3, 0x7f],
                1 => &[1, 5, 2, 0xff, 3, 6, 1, 2],
                _ => &[0, 0, 0, 0, 0, 0, 0, 0x3f],
            };
            let idx = Rc::new(Cell::new(0usize));
            e.register_double(FAKE_READ, move |e, a| {
                let i = idx.get();
                idx.set(i + 1);
                let word = words.get(i).copied().unwrap_or(0);
                e.mem.write(a[1], &word.to_le_bytes()[..a[2] as usize]);
                a[2].into_ret()
            });
            let stream = make_stream(e, ver, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            super::math_world::absorb_net_reads(e, stream);
            let prop = e.mem.alloc(STENCIL_PROPERTY_SIZE);
            e.mem.set_u16(prop + FIELD_FLAGS, 0xffff);
            vec![prop, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a6_f740, stencil_property::save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[BASE_SAVE_BINARY])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            setup_world(e);
            let stream = make_stream(e, 0x1401_0002, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            let prop = e.mem.alloc(STENCIL_PROPERTY_SIZE);
            e.mem.set_u16(prop + FIELD_FLAGS, 0x4180);
            e.mem.set_u32(prop + FIELD_REF, 3);
            e.mem.set_u32(prop + FIELD_MASK, 0xff);
            vec![prop, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a6_f7d0,
        stencil_property::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, ARRAY_SET_AT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let prop = e.mem.alloc(STENCIL_PROPERTY_SIZE);
        let flags: u16 =
            (5 << 12) | (1 << 10) | (4 << 7) | (3 << 4) | (2 << 1) | u16::from(c.word(0) != 0);
        e.mem.set_u16(prop + FIELD_FLAGS, flags);
        e.mem.set_u32(prop + FIELD_REF, 7);
        e.mem.set_u32(prop + FIELD_MASK, 0xf0);
        let strings = make_viewer_strings(e, 2, 4);
        vec![prop, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
