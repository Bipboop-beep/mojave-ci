//! Differential tests for `NiScreenTexture` (`gamebryo-033`, 12 functions).

use super::math_world::{make_rtti, make_stream, object_world, register_stream_doubles};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::nimain::{screen_texture, NIMAIN};

const RENDERER_SINGLETON: u32 = 0x011f_4748;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NOTHING_STUB: u32 = 0x00a8_9af0;
const COLOR_COMPARE: u32 = 0x004a_4c90;
const COLOR_LOAD_BINARY: u32 = 0x00a6_9800;
const COLOR_SAVE_BINARY: u32 = 0x00a6_98a0;
const INT_MAP_SET_AT: u32 = 0x00b5_7ea0;

const FAKE_READ: u32 = 0x00ff_6400;
const FAKE_WRITE: u32 = 0x00ff_6404;
const FAKE_SAVE_LINK: u32 = 0x00ff_6408;
const FAKE_REG_STREAM: u32 = 0x00ff_640c;
const FAKE_PROP_REG: u32 = 0x00ff_6410;
const FAKE_PROP_EQ: u32 = 0x00ff_6414;
const FAKE_PURGE: u32 = 0x00ff_6418;
const FAKE_DELETE_THIS: u32 = 0x00ff_641c;
const FAKE_GET_RTTI: u32 = 0x00ff_6420;

fn setup_screen_world(e: &mut Engine) {
    object_world(e);
    register_stream_doubles(e);
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register(NI_SIZED_DELETE, |_, _| Ret::default());
    e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register(NI_FREE, |_, _| Ret::default());
    e.register(NOTHING_STUB, |_, _| Ret::default());
    e.register(COLOR_LOAD_BINARY, |_, _| Ret::default());
    e.register(COLOR_SAVE_BINARY, |_, _| Ret::default());
    e.register(INT_MAP_SET_AT, |_, _| Ret::default());
    e.register(FAKE_PURGE, |_, _| Ret::default());
    e.register(FAKE_DELETE_THIS, |_, _| Ret::default());
}

#[test]
fn screen_texture_rtti_factory_realloc_destruct_and_register() {
    Diff::new(entry!(0x00a9_55f0, screen_texture::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_58b0, screen_texture::create_object() -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[NI_NEW])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_screen_world(e);
            if c.word(0) == 0 {
                e.register(NI_NEW, |_, _| 0u32.into_ret());
            }
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_5520,
        screen_texture::rect_set_realloc(Ptr, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, NI_FREE])
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, c| {
        setup_screen_world(e);
        let set = e.mem.alloc(12);
        let arr = e.mem.alloc(0x1c);
        e.mem.set_u32(arr, 0x1122_3344);
        e.mem.set_u32(set, arr);
        e.mem.set_u32(set + 4, 1);
        e.mem.set_u32(set + 8, 1);
        vec![set, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a9_5590, screen_texture::destruct(Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NI_FREE])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            setup_screen_world(e);
            let this = e.mem.alloc(0x20);
            if c.word(0) >= 1 {
                let rvt = e.mem.alloc(0x104);
                e.mem.set_u32(rvt + 0xfc, FAKE_PURGE);
                let renderer = e.mem.alloc(0x10);
                e.mem.set_u32(renderer, rvt);
                e.mem.set_u32(RENDERER_SINGLETON, renderer);
                let pvt = e.mem.alloc(8);
                e.mem.set_u32(pvt + 4, FAKE_DELETE_THIS);
                let prop = e.mem.alloc(0x10);
                e.mem.set_u32(prop, pvt);
                e.mem.set_u32(prop + 4, if c.word(0) == 1 { 1 } else { 2 });
                e.mem.set_u32(this + 0x14, prop);
            }
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_5740,
        screen_texture::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_FREE, NI_SIZED_DELETE])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_screen_world(e);
        vec![e.mem.alloc(0x20), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_54f0,
        screen_texture::register_streamables(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let ok = c.word(0);
        e.register(FAKE_REG_STREAM, move |_, _| ok.into_ret());
        e.register(FAKE_PROP_REG, |_, _| 1u32.into_ret());
        let svt = e.mem.alloc(0x30);
        e.mem.set_u32(svt + 0x20, FAKE_REG_STREAM);
        let stream = e.mem.alloc(0x10);
        e.mem.set_u32(stream, svt);
        let pvt = e.mem.alloc(0x60);
        e.mem.set_u32(pvt + 0x54, FAKE_PROP_REG);
        let prop = e.mem.alloc(0x10);
        e.mem.set_u32(prop, pvt);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0x14, prop);
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn screen_texture_link_equality_clone_and_streaming() {
    Diff::new(entry!(0x00a9_5600, screen_texture::link_object(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NOTHING_STUB])
        .setup(|e, _| {
            setup_screen_world(e);
            let prop = e.mem.alloc(0x10);
            e.register(0x00a6_3430, move |_, _| prop.into_ret());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![e.mem.alloc(0x20), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_5660,
        screen_texture::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[COLOR_COMPARE])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_screen_world(e);
        let rtti = make_rtti(e, b"NiScreenTexture", 0);
        e.register(FAKE_GET_RTTI, move |_, _| rtti.into_ret());
        let color_diff = u32::from(c.word(0) == 2);
        e.register(COLOR_COMPARE, move |_, _| color_diff.into_ret());
        let prop_eq = u32::from(c.word(0) != 3);
        e.register(FAKE_PROP_EQ, move |_, _| prop_eq.into_ret());
        let vt = e.mem.alloc(0x64);
        e.mem.set_u32(vt + 8, FAKE_GET_RTTI);
        e.mem.set_u32(vt + 0x5c, FAKE_PROP_EQ);
        let prop = e.mem.alloc(0x10);
        e.mem.set_u32(prop, vt);
        let a = e.mem.alloc(0x20);
        let b = e.mem.alloc(0x20);
        e.mem.set_u32(a, vt);
        e.mem.set_u32(b, vt);
        e.mem.set_u32(a + 0x14, prop);
        e.mem.set_u32(b + 0x14, prop);
        let ra = e.mem.alloc(0x1c);
        let rb = e.mem.alloc(0x1c);
        for f in 0..6u32 {
            e.mem.set_u16(ra + 2 * f, (f + 1) as u16);
            e.mem.set_u16(rb + 2 * f, (f + 10) as u16);
        }
        e.mem.set_u32(a + 8, ra);
        e.mem.set_u32(b + 8, rb);
        e.mem.set_u32(a + 0x10, 1);
        e.mem.set_u32(b + 0x10, if c.word(0) == 1 { 2 } else { 1 });
        vec![a, if c.word(0) == 0 { 0 } else { b }]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_5760,
        screen_texture::copy_members(Ptr, Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, NI_FREE, INT_MAP_SET_AT])
    .setup(|e, _| {
        setup_screen_world(e);
        let this = e.mem.alloc(0x20);
        let rects = e.mem.alloc(0x38);
        e.mem.set_u32(rects, 0xaaaa_bbbb);
        e.mem.set_u32(rects + 0x1c, 0xcccc_dddd);
        e.mem.set_u32(this + 8, rects);
        e.mem.set_u32(this + 0x0c, 2);
        e.mem.set_u32(this + 0x10, 2);
        let prop = e.mem.alloc(0x10);
        e.mem.set_u32(prop + 4, 1);
        e.mem.set_u32(this + 0x14, prop);
        e.mem.set_u16(this + 0x18, 0x1234);
        let clone = e.mem.alloc(0x20);
        let cloning = e.mem.alloc(0x20);
        e.mem.set_u32(cloning, e.mem.alloc(0x10));
        vec![this, clone, cloning]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_5c10,
        screen_texture::create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, NI_ALLOC, NI_FREE, INT_MAP_SET_AT])
    .setup(|e, _| {
        setup_screen_world(e);
        let this = e.mem.alloc(0x20);
        let rects = e.mem.alloc(0x1c);
        e.mem.set_u32(this + 8, rects);
        e.mem.set_u32(this + 0x0c, 1);
        e.mem.set_u32(this + 0x10, 1);
        let cloning = e.mem.alloc(0x20);
        e.mem.set_u32(cloning, e.mem.alloc(0x10));
        vec![this, cloning]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a9_58f0, screen_texture::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NI_ALLOC, NI_FREE])
        .setup(|e, _| {
            setup_screen_world(e);
            e.register(FAKE_READ, |e, a| {
                if a[2] == 4 {
                    e.mem.set_u32(a[1], 2);
                } else if a[2] == 2 {
                    e.mem.set_u16(a[1], 7);
                }
                a[2].into_ret()
            });
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![e.mem.alloc(0x20), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_5a90, screen_texture::save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NOTHING_STUB])
        .setup(|e, _| {
            setup_screen_world(e);
            e.register(FAKE_WRITE, |_, a| a[2].into_ret());
            e.register(FAKE_SAVE_LINK, |_, _| Ret::default());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            let this = e.mem.alloc(0x20);
            let rects = e.mem.alloc(0x1c);
            e.mem.set_u32(this + 8, rects);
            e.mem.set_u32(this + 0x10, 1);
            vec![this, stream]
        })
        .run()
        .assert_same();
}
