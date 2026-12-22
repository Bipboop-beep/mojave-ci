//! Differential tests for `NiLight` (`00a71f50`..`00a721e0`, `00a90010`).

use super::math_world::{
    absorb_net_reads, all_viewer_doubles, make_rtti, make_stream, make_viewer_strings,
    object_world, pool_world, register_stream_doubles, FAKE_STREAM_REG_OBJ, ROUNDING_BY_THREAD,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{light, NIMAIN};

const AV_CONSTRUCT: u32 = 0x00a5_aa20;
const AV_DESTRUCT: u32 = 0x00a5_a390;
const LIST_REMOVE_ALL: u32 = 0x00b7_1300;
const LOCK_TAKE: u32 = 0x0040_fbf0;
const POINTER_ASSIGN: u32 = 0x0066_b0d0;
const NOTHING_STUB: u32 = 0x00a8_9af0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const NI_ALLOC: u32 = 0x00aa_1070;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const COLORS_DIFFER: u32 = 0x0043_9090;
const MATRIX_EQ: u32 = 0x004d_9ae0;
const LIGHT_LISTENER: u32 = 0x011f_4748;
const NEXT_INDEX_COUNTER: u32 = 0x011a_9b58;
const FAKE_READ: u32 = 0x00ff_2800;
const FAKE_WRITE: u32 = 0x00ff_2804;
const FAKE_SAVE_LINK: u32 = 0x00ff_2808;
const FAKE_NOTIFY: u32 = 0x00ff_280c;

#[test]
fn light_rtti_thunks_construct_and_destructors() {
    Diff::new(entry!(0x00a7_2000, light::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_0010,
        light::register_streamables(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_world(e);
        let ans = c.word(0);
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        e.register_double(FAKE_STREAM_REG_OBJ, move |_, _| ans.into_ret());
        vec![e.mem.alloc(0xf0), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a7_1f60, light::construct(Ptr) -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[AV_CONSTRUCT])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            e.map(0x011a_9000, 0x1000);
            e.mem.set_u32(NEXT_INDEX_COUNTER, 7);
            e.register(AV_CONSTRUCT, |_, a| a[0].into_ret());
            let this = e.mem.alloc(0xf0);
            e.mem.set_u32(this + 0xec, 0xdead_beef);
            vec![this]
        })
        .run()
        .assert_same();
}

fn setup_destruct(
    e: &mut Engine,
    c: &engine_core::typed::diff::Case,
    with_delete: bool,
) -> Vec<u32> {
    object_world(e);
    pool_world(e, 1);
    e.register(LIST_REMOVE_ALL, |_, _| Ret::default());
    e.register(AV_DESTRUCT, |_, _| Ret::default());
    e.register(NI_SIZED_DELETE, |_, _| Ret::default());
    e.register(FAKE_NOTIFY, |_, _| Ret::default());
    if c.word(0) & 2 != 0 {
        let vt = e.mem.alloc(0x100);
        e.mem.set_u32(vt + 0xf8, FAKE_NOTIFY);
        let listener = e.mem.alloc(8);
        e.mem.set_u32(listener, vt);
        e.mem.set_u32(LIGHT_LISTENER, listener);
    } else {
        e.mem.set_u32(LIGHT_LISTENER, 0);
    }
    let this = e.mem.alloc(0xf0);
    if with_delete {
        vec![this, c.word(0) & 1]
    } else {
        vec![this]
    }
}

#[test]
fn light_destructors() {
    Diff::new(entry!(0x00a7_2010, light::destruct(Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[LIST_REMOVE_ALL, AV_DESTRUCT])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, c| setup_destruct(e, c, false))
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a7_2040,
        light::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[LIST_REMOVE_ALL, AV_DESTRUCT, NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| setup_destruct(e, c, true))
    .run()
    .assert_same();
}

#[test]
fn light_streaming_equality_and_viewer_strings() {
    Diff::new(entry!(0x00a7_1f50, light::link_object(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[LOCK_TAKE, POINTER_ASSIGN, NOTHING_STUB])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            pool_world(e, 1);
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![e.mem.alloc(0xf0), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_2080, light::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            register_stream_doubles(e);
            let this = e.mem.alloc(0xf0);
            e.register_double(FAKE_READ, move |e, a| {
                if a[2] == 4 {
                    // Scalar fields get 0.75. Link counts read into temporaries are zero.
                    let word = if (this..this + 0xf0).contains(&a[1]) {
                        0x3f40_0000
                    } else {
                        0
                    };
                    e.mem.set_u32(a[1], word);
                }
                a[2].into_ret()
            });
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            absorb_net_reads(e, stream);
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_20f0, light::save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NOTHING_STUB])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            register_stream_doubles(e);
            e.register(FAKE_WRITE, |_, a| a[2].into_ret());
            e.register(FAKE_SAVE_LINK, |_, _| Ret::default());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            absorb_net_reads(e, stream);
            let this = e.mem.alloc(0xf0);
            e.mem.set_f32(this + 0xc4, 0.75);
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_2160, light::is_equal(Ptr, Ptr) -> bool))
        .family(&NIMAIN)
        .goes_by_address(&[COLORS_DIFFER, MATRIX_EQ, 0x00aa_10f0])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| {
            object_world(e);
            e.register(MATRIX_EQ, |_, _| 1u32.into_ret());
            e.register(COLORS_DIFFER, |e, a| {
                u32::from(e.mem.u32(a[0]) != e.mem.u32(a[1])).into_ret()
            });
            let rtti = make_rtti(e, b"NiLight", 0);
            let vt = e.mem.alloc(0x20);
            let rtti_fn = 0x00ff_2810;
            e.mem.set_u32(vt + 8, rtti_fn);
            e.register_double(rtti_fn, move |_, _| rtti.into_ret());
            let a = e.mem.alloc(0xf0);
            let b = e.mem.alloc(0xf0);
            e.mem.set_u32(a, vt);
            e.mem.set_u32(b, vt);
            e.mem.set_u8(a + 0x9c, 1);
            e.mem.set_u8(b + 0x9c, 1);
            e.mem.set_f32(a + 0xc4, 0.5);
            e.mem.set_f32(b + 0xc4, 0.5);
            match c.word(0) {
                0 => e.mem.set_u8(b + 0x9c, 0),
                1 => e.mem.set_f32(b + 0xc4, 0.25),
                2 => e.mem.set_u32(b + 0xc4, 0x7fc0_0001),
                3 => e.mem.set_f32(b + 0xd4, 1.0),
                4 => {
                    e.mem.set_u32(a + 0xc4, 0x8000_0000);
                    e.mem.set_u32(b + 0xc4, 0x0000_0000);
                }
                _ => (),
            }
            vec![a, b]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_21e0, light::get_viewer_strings(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[STRINGS_SET_AT, NI_ALLOC])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0x3f40_0000, 0x7f80_0001])])
        .setup(|e, c| {
            object_world(e);
            all_viewer_doubles(e);
            let this = e.mem.alloc(0xf0);
            e.mem.set_u32(this + 0xc4, c.word(0));
            let strings = make_viewer_strings(e, 16, 4);
            vec![this, strings]
        })
        .goes_by_address(&[0x0096_ad30])
        .run()
        .assert_same();
}
