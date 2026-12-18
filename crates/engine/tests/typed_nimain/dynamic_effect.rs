//! Differential tests for `NiDynamicEffect` (`00a68d80`..`00a69390`).

use super::math_world::{
    all_viewer_doubles, build_pointer_list, make_pointer_map, make_rtti, make_stream,
    make_viewer_strings, object_world, pool_world, register_stream_doubles,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{dynamic_effect, NIMAIN};

const LOCK_TAKE: u32 = 0x0040_fbf0;
const AV_CONSTRUCT: u32 = 0x00a5_aa20;
const AV_DESTRUCT: u32 = 0x00a5_a390;
const LIST_REMOVE_ALL: u32 = 0x00b7_1300;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const NI_SPRINTF: u32 = 0x00a3_05b0;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const STREAM_GET_OBJECT: u32 = 0x00a6_3430;
const STREAM_GET_COUNT: u32 = 0x00a6_3460;
const MATRIX_EQ: u32 = 0x004d_9ae0;
const POINT_DIFFERS: u32 = 0x0043_9090;
const NEXT_INDEX_COUNTER: u32 = 0x011a_9b58;
const FAKE_READ: u32 = 0x00ff_2440;
const FAKE_WRITE: u32 = 0x00ff_2444;
const FAKE_SAVE_LINK: u32 = 0x00ff_2448;
const FAKE_RTTI_A: u32 = 0x00ff_244c;
const FAKE_RTTI_B: u32 = 0x00ff_2450;

#[test]
fn dynamic_effect_rtti_construct_destruct_and_clear_list() {
    Diff::new(entry!(0x00a6_9060, dynamic_effect::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(0x00a6_9320, dynamic_effect::construct(Ptr) -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[AV_CONSTRUCT])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            e.map(0x011a_9000, 0x1000);
            e.mem.set_u32(NEXT_INDEX_COUNTER, 41);
            e.register(AV_CONSTRUCT, |_, a| a[0].into_ret());
            let this = e.mem.alloc(0xc4);
            for offset in (0x9cu32..0xc4).step_by(4) {
                e.mem.set_u32(this + offset, 0x5555_5555);
            }
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a6_8e30,
        dynamic_effect::clear_unaffected_nodes(Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[LOCK_TAKE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        pool_world(e, 1);
        let this = e.mem.alloc(0xc4);
        match c.word(0) {
            1 => build_pointer_list(e, this + 0xb8, &[0x111]),
            2 => build_pointer_list(e, this + 0xb8, &[0x111, 0x222, 0x333]),
            _ => (),
        }
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a6_9030, dynamic_effect::destruct(Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[LOCK_TAKE, LIST_REMOVE_ALL, AV_DESTRUCT])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            pool_world(e, 0);
            e.register(LIST_REMOVE_ALL, |_, _| Ret::default());
            e.register(AV_DESTRUCT, |_, _| Ret::default());
            let this = e.mem.alloc(0xc4);
            if c.word(0) != 0 {
                build_pointer_list(e, this + 0xb8, &[0x10, 0x20]);
            }
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a6_9390,
        dynamic_effect::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[LOCK_TAKE, LIST_REMOVE_ALL, AV_DESTRUCT, NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        pool_world(e, 0);
        e.register(LIST_REMOVE_ALL, |_, _| Ret::default());
        e.register(AV_DESTRUCT, |_, _| Ret::default());
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        let this = e.mem.alloc(0xc4);
        build_pointer_list(e, this + 0xb8, &[0x44]);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn dynamic_effect_equality_streaming_and_viewer_strings() {
    Diff::new(entry!(
        0x00a6_8d80,
        dynamic_effect::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[0x00aa_10f0, MATRIX_EQ, POINT_DIFFERS])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        object_world(e);
        let rtti_a = make_rtti(e, b"NiDynamicEffect", 0);
        let rtti_b = make_rtti(e, b"Other", 0);
        let vt_a = e.mem.alloc(0x10);
        let vt_b = e.mem.alloc(0x10);
        e.register_double(FAKE_RTTI_A, move |_, _| rtti_a.into_ret());
        e.register_double(FAKE_RTTI_B, move |_, _| rtti_b.into_ret());
        e.mem.set_u32(vt_a + 8, FAKE_RTTI_A);
        e.mem.set_u32(vt_b + 8, FAKE_RTTI_B);
        e.register(MATRIX_EQ, |_, _| 1u32.into_ret());
        e.register(POINT_DIFFERS, |_, _| 0u32.into_ret());
        let this = e.mem.alloc(0xc4);
        let other = e.mem.alloc(0xc4);
        e.mem.set_u32(this, vt_a);
        e.mem
            .set_u32(other, if c.word(0) == 0 { vt_b } else { vt_a });
        build_pointer_list(e, this + 0xac, &[1, 0, 3]);
        build_pointer_list(e, other + 0xac, &[7, 0, 9]);
        build_pointer_list(e, this + 0xb8, &[5]);
        build_pointer_list(e, other + 0xb8, &[6]);
        match c.word(0) {
            1 => build_pointer_list(e, other + 0xb8, &[0]),
            2 => build_pointer_list(e, other + 0xb8, &[6, 6]),
            3 => build_pointer_list(e, other + 0xac, &[7, 8, 9]),
            4 => e.mem.set_u32(this + 0xac, 0),
            _ => (),
        }
        vec![this, other]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a6_8ea0, dynamic_effect::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[0x0043_9090])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            object_world(e);
            register_stream_doubles(e);
            e.register(0x00a6_34e0, |_, _| 0u32.into_ret());
            e.register(0x00a6_34b0, |_, _| 0u32.into_ret());
            e.register(0x0043_9090, |_, _| 0u32.into_ret());
            e.register(0x00ff_2454, |_, _| Ret::default());
            let vt = e.mem.alloc(0x100);
            e.mem.set_u32(vt + 0x84, 0x00ff_2454);
            let mode = c.word(0);
            let version = match mode {
                0 => 0x0400_0002,
                1 => 0x0a00_0100,
                2 => 0x0a01_0066,
                _ => 0x1402_0007,
            };
            let reads = std::rc::Rc::new(std::cell::Cell::new(0u32));
            let rc = reads.clone();
            e.register_double(FAKE_READ, move |e, a| {
                let n = rc.get();
                rc.set(n + 1);
                if a[2] == 1 {
                    e.mem.set_u8(a[1], if mode == 2 { 0 } else { 2 });
                } else if a[2] == 4 {
                    e.mem.set_u32(a[1], if mode == 0 && n == 3 { 2 } else { 0 });
                }
                a[2].into_ret()
            });
            let stream = make_stream(e, version, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            let this = e.mem.alloc(0xc4);
            e.mem.set_u32(this, vt);
            e.mem.set_u8(this + 0x9c, 7);
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a6_8f80, dynamic_effect::save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[0x00a8_9af0])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            object_world(e);
            register_stream_doubles(e);
            e.register(FAKE_WRITE, |_, a| a[2].into_ret());
            e.register(FAKE_SAVE_LINK, |_, _| Ret::default());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            let this = e.mem.alloc(0xc4);
            e.mem.set_u8(this + 0x9c, 1);
            match c.word(0) {
                1 => build_pointer_list(e, this + 0xb8, &[0x11, 0x22, 0x33]),
                2 => e.mem.set_u32(this + 0xc0, 0x8000_0000),
                _ => (),
            }
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a6_9070, dynamic_effect::link_object(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[LOCK_TAKE, 0x0066_b0d0, 0x00a8_9af0])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0x0a00_010d, 0x0a00_010e])])
        .setup(|e, c| {
            object_world(e);
            pool_world(e, 1);
            let counts = std::rc::Rc::new(std::cell::Cell::new(0u32));
            let cc = counts.clone();
            e.register_double(STREAM_GET_COUNT, move |_, _| {
                let n = cc.get();
                cc.set(n + 1);
                // NiObjectNET / NiAVObject read extra/property counts first (0), then NiDynamicEffect gets 3.
                if n >= 2 { 3u32 } else { 0 }.into_ret()
            });
            let node_a = e.mem.alloc(0x20);
            let node_b = e.mem.alloc(0x20);
            let objs = std::rc::Rc::new(std::cell::RefCell::new(
                vec![0u32, 0, node_a, 0, node_b].into_iter(),
            ));
            let oc = objs.clone();
            e.register_double(STREAM_GET_OBJECT, move |_, _| {
                oc.borrow_mut().next().unwrap_or(0).into_ret()
            });
            let stream = make_stream(e, c.word(0), FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![e.mem.alloc(0xc4), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a6_9140,
        dynamic_effect::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[STRINGS_SET_AT, 0x00aa_1070])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_world(e);
        all_viewer_doubles(e);
        e.register(NI_SPRINTF, |_, _| Ret::default());
        let this = e.mem.alloc(0xc4);
        if c.word(0) != 0 {
            build_pointer_list(e, this + 0xac, &[0x10, 0x20]);
            build_pointer_list(e, this + 0xb8, &[0x30]);
        }
        let strings = make_viewer_strings(e, 12, 4);
        vec![this, strings]
    })
    .run()
    .assert_same();
}

fn h05_answer(_: &mut Engine, _: &[u32]) -> Option<u32> {
    Some(1)
}

fn h05_none(_: &mut Engine, _: &[u32]) -> Option<u32> {
    None
}

#[test]
fn dynamic_effect_copy_members_and_jip_h05_seam() {
    use engine_core::extend::jip_patches;

    Diff::new(entry!(
        0x00a6_8d40,
        dynamic_effect::copy_members(Ptr, u32, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[0x00b5_7ea0])
    .control_words(&[MAIN_THREAD])
    .inputs(&[
        Input::Of(&[
            0,
            jip_patches::FIXES,
            jip_patches::INSTALLED,
            jip_patches::INSTALLED | jip_patches::FIXES,
        ]),
        Input::Flag,
    ])
    .setup(|e, c| {
        object_world(e);
        e.set_jip_patches(c.word(0));
        e.on_site_for_test(
            0x00a6_8d6b,
            if c.word(1) != 0 { h05_answer } else { h05_none },
        );
        let this = e.mem.alloc(0xc4);
        let clone = e.mem.alloc(0xc4);
        e.mem.set_u32(this + 0x9c, 0x8102_0201);
        e.mem.set_u32(clone + 0x9c, 0x5555_0200);
        e.mem.set_u32(this + 0xa4, 7);
        e.mem.set_u32(this + 0xa8, 8);
        let cloning = e.mem.alloc(0x10);
        let pmap = make_pointer_map(e, &[]);
        e.mem.set_u32(cloning, pmap);
        e.mem.set_u32(cloning + 4, pmap);
        vec![this, clone, cloning]
    })
    .run()
    .assert_same();
}
