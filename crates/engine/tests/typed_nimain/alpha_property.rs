//! Differential tests for `NiAlphaProperty` (`00a5cb10`..`00a5d080`, `00a950c0`, `00a99e40`).

use super::math_world::{
    all_viewer_doubles, make_pointer_map, make_rtti, make_stream, make_viewer_strings,
    object_world, register_stream_doubles, FAKE_STREAM_REG_OBJ,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::animation::ANIMATION;
use engine_typed::dispatch::DISPATCH;
use engine_typed::nimain::{alpha_property, NIMAIN};
use engine_typed::scene::SCENE;

const ALPHA_SLOT: u32 = 0x011f_4410;
const ALWAYS_COPY_ALPHA: u32 = 0x011f_4404;
const ALPHA_RTTI_NAME: u32 = 0x011f_4408;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SPRINTF: u32 = 0x00a3_05b0;
const STREAM_GET_OBJECT: u32 = 0x00a6_3430;
const STREAM_GET_COUNT: u32 = 0x00a6_3460;
const CLONE_INSERT: u32 = 0x00a5_3cb0;
const FAKE_READ: u32 = 0x00ff_2220;
const FAKE_WRITE: u32 = 0x00ff_2224;
const FAKE_SAVE_LINK: u32 = 0x00ff_2228;
const FAKE_DELETE: u32 = 0x00ff_222c;
const FAKE_RTTI_A: u32 = 0x00ff_2230;
const FAKE_RTTI_B: u32 = 0x00ff_2234;

fn alloc_cstr(e: &mut Engine, bytes: &[u8]) -> u32 {
    let p = e.mem.alloc((bytes.len() + 1) as u32);
    for (i, &b) in bytes.iter().enumerate() {
        e.mem.set_u8(p + i as u32, b);
    }
    e.mem.set_u8(p + bytes.len() as u32, 0);
    p
}

#[test]
fn alpha_property_lifecycle_and_cloning() {
    Diff::new(entry!(0x00a5_ceb0, alpha_property::create_object() -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[NI_NEW])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            object_world(e);
            let ok = c.word(0) != 0;
            e.register_double(NI_NEW, move |e, a| {
                if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
            });
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a5_cef0, alpha_property::create_default()))
        .family(&NIMAIN)
        .goes_by_address(&[NI_NEW])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            object_world(e);
            e.register(FAKE_DELETE, |_, _| Ret::default());
            let vt = e.mem.alloc(0x10);
            e.mem.set_u32(vt + 4, FAKE_DELETE);
            if c.word(1) != 0 {
                let old = e.mem.alloc(0x1c);
                e.mem.set_u32(old, vt);
                e.mem.set_u32(old + 4, 1);
                e.mem.set_u32(ALPHA_SLOT, old);
            } else {
                e.mem.set_u32(ALPHA_SLOT, 0);
            }
            let ok = c.word(0) != 0;
            e.register_double(NI_NEW, move |e, a| {
                if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
            });
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a5_cf60, alpha_property::release_default()))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            object_world(e);
            e.register(FAKE_DELETE, |_, _| Ret::default());
            let vt = e.mem.alloc(0x10);
            e.mem.set_u32(vt + 4, FAKE_DELETE);
            if c.word(0) == 0 {
                e.mem.set_u32(ALPHA_SLOT, 0);
            } else {
                let old = e.mem.alloc(0x1c);
                e.mem.set_u32(old, vt);
                e.mem.set_u32(old + 4, c.word(0));
                e.mem.set_u32(ALPHA_SLOT, old);
            }
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a5_ce30,
        alpha_property::create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .family(&DISPATCH)
    .goes_by_address(&[NI_NEW, CLONE_INSERT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .expect_stops(|c| c.word(0) == 3)
    .setup(|e, c| {
        object_world(e);
        let mode = c.word(0);
        e.mem.set_u8(ALWAYS_COPY_ALPHA, u8::from(mode >= 2));
        e.register_double(NI_NEW, move |e, a| {
            if mode == 3 { 0 } else { e.mem.alloc(a[0]) }.into_ret()
        });
        e.register(CLONE_INSERT, |_, _| Ret::default());
        let this = e.mem.alloc(0x1c);
        e.mem.set_u16(this + 0x18, 0x1234);
        e.mem.set_u8(this + 0x1a, 0x80);
        if mode == 1 {
            let cvt = e.mem.alloc(0x60);
            e.mem.set_u32(cvt + 0x48, 0x00ff_2238);
            let cloned_ctrl = e.mem.alloc(0x10);
            e.register_double(0x00ff_2238, move |_, _| cloned_ctrl.into_ret());
            e.register(0x00a5_3c30, |_, _| 0u32.into_ret());
            let ctrl = e.mem.alloc(0x10);
            e.mem.set_u32(ctrl, cvt);
            e.mem.set_u32(this + 0x0c, ctrl);
        }
        let cloning = e.mem.alloc(0x10);
        let map = make_pointer_map(e, &[]);
        e.mem.set_u32(cloning, map);
        vec![this, cloning]
    })
    .run()
    .assert_same();
}

#[test]
fn alpha_property_streaming_and_equality() {
    Diff::new(entry!(0x00a5_cf90, alpha_property::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0x0402_0003, 0x1402_0007])])
        .setup(|e, c| {
            object_world(e);
            register_stream_doubles(e);
            e.register(FAKE_READ, |e, a| {
                if a[2] == 2 {
                    e.mem.set_u16(a[1], 0x25ab);
                } else {
                    e.mem.set_u8(a[1], 0x7f);
                }
                a[2].into_ret()
            });
            let stream = make_stream(e, c.word(0), FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            e.mem.set_u16(stream + 0x288, 0xffff);
            vec![e.mem.alloc(0x1c), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_50c0, alpha_property::link_object(Ptr, Ptr)))
        .family(&NIMAIN)
        .family(&ANIMATION)
        .family(&SCENE)
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            e.register(STREAM_GET_COUNT, |_, _| 0u32.into_ret());
            e.register(STREAM_GET_OBJECT, |_, _| 0u32.into_ret());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![e.mem.alloc(0x1c), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_9e40,
        alpha_property::register_streamables(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .family(&ANIMATION)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        object_world(e);
        let ok = c.word(0);
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        e.register_double(FAKE_STREAM_REG_OBJ, move |_, _| ok.into_ret());
        vec![e.mem.alloc(0x1c), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a5_d020, alpha_property::save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .family(&ANIMATION)
        .family(&SCENE)
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            register_stream_doubles(e);
            e.register(FAKE_WRITE, |_, a| a[2].into_ret());
            e.register(FAKE_SAVE_LINK, |_, _| Ret::default());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            let this = e.mem.alloc(0x1c);
            e.mem.set_u16(this + 0x18, 0x12ec);
            e.mem.set_u8(this + 0x1a, 0x55);
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a5_cb10,
        alpha_property::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .family(&ANIMATION)
    .goes_by_address(&[0x00aa_10f0])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .setup(|e, c| {
        object_world(e);
        let rtti_a = make_rtti(e, b"NiAlphaProperty", 0);
        let rtti_b = make_rtti(e, b"Other", 0);
        e.register_double(FAKE_RTTI_A, move |_, _| rtti_a.into_ret());
        e.register_double(FAKE_RTTI_B, move |_, _| rtti_b.into_ret());
        let vt_a = e.mem.alloc(0x20);
        let vt_b = e.mem.alloc(0x20);
        e.mem.set_u32(vt_a + 8, FAKE_RTTI_A);
        e.mem.set_u32(vt_b + 8, FAKE_RTTI_B);
        let this = e.mem.alloc(0x1c);
        let other = e.mem.alloc(0x1c);
        e.mem.set_u32(this, vt_a);
        e.mem
            .set_u32(other, if c.word(0) == 0 { vt_b } else { vt_a });
        let base_flags: u16 = 0x26ad;
        e.mem.set_u16(this + 0x18, base_flags);
        e.mem.set_u8(this + 0x1a, 0x40);
        let (oflags, othresh) = match c.word(0) {
            1 => (base_flags ^ 1, 0x40),
            2 => (base_flags ^ 2, 0x40),
            3 => (base_flags ^ 0x20, 0x40),
            4 => (base_flags ^ 0x200, 0x40),
            5 => (base_flags ^ 0x400, 0x40),
            6 => (base_flags, 0x41),
            7 => (base_flags ^ 0x2000, 0x40),
            _ => (base_flags, 0x40),
        };
        e.mem.set_u16(other + 0x18, oflags);
        e.mem.set_u8(other + 0x1a, othresh);
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn alpha_property_viewer_strings() {
    Diff::new(entry!(
        0x00a5_cb90,
        alpha_property::get_viewer_string_blend(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])])
    .setup(|e, c| {
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        e.register(NI_SPRINTF, |e, a| {
            e.mem.set_u32(a[0], a[2]);
            0u32.into_ret()
        });
        let name = alloc_cstr(e, b"m_eSrcBlend");
        vec![name, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_cd00,
        alpha_property::get_viewer_string_test(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .setup(|e, c| {
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        e.register(NI_SPRINTF, |e, a| {
            e.mem.set_u32(a[0], a[2]);
            0u32.into_ret()
        });
        let name = alloc_cstr(e, b"m_eTestMode");
        vec![name, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_d080,
        alpha_property::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, 0x0096_ae90])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0x00ec, 0x3fff])])
    .setup(|e, c| {
        object_world(e);
        all_viewer_doubles(e);
        e.mem.set_u32(ALPHA_RTTI_NAME, 0x5151_0408);
        // Map C-string labels in 0x0109_b000 page (already mapped by object_world).
        for (addr, label) in [
            (0x0109_b4c8u32, b"src\0" as &[u8]),
            (0x0109_b4b8, b"dst\0"),
            (0x0109_b49c, b"tst\0"),
        ] {
            for (i, &b) in label.iter().enumerate() {
                e.mem.set_u8(addr + i as u32, b);
            }
        }
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        e.register(NI_SPRINTF, |e, a| {
            e.mem.set_u32(a[0], a[2]);
            0u32.into_ret()
        });
        let this = e.mem.alloc(0x1c);
        e.mem.set_u16(this + 0x18, c.word(0) as u16);
        e.mem.set_u8(this + 0x1a, 0x99);
        let strings = make_viewer_strings(e, 4, 4);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
