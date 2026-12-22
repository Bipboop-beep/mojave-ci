//! Differential tests for `NiVectorExtraData` (`00a92020`..`00a92290`).

use super::math_world::{
    all_viewer_doubles, make_pointer_map, make_stream, make_viewer_strings, object_world,
    register_stream_doubles, ROUNDING_BY_THREAD,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{vector_extra_data, NIMAIN};

const NOTHING_STUB: u32 = 0x00a8_9af0;
const CLONE_MAP_SET_AT: u32 = 0x00b5_7ea0;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const FAKE_READ: u32 = 0x00ff_3320;
const FAKE_WRITE: u32 = 0x00ff_3324;
const FAKE_SAVE_LINK: u32 = 0x00ff_3328;

fn make_vec_extra(e: &mut Engine, bits: [u32; 4]) -> u32 {
    let p = e.mem.alloc(0x1c);
    for (i, w) in bits.into_iter().enumerate() {
        e.mem.set_u32(p + 0x0c + 4 * i as u32, w);
    }
    p
}

#[test]
fn vector_extra_data_rtti_equality_destructor_and_clone() {
    Diff::new(entry!(0x00a9_2070, vector_extra_data::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_2020,
        vector_extra_data::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let base = [0x3f80_0000, 0x8000_0000, 0x4040_0000, 0xbf00_0000];
        let a = make_vec_extra(e, base);
        let b = match c.word(0) {
            0 => 0,
            1 => make_vec_extra(e, [0x3f80_0000, 0x0000_0000, 0x4040_0000, 0xbf00_0000]),
            2 => make_vec_extra(e, [0x3f80_0000, 0x8000_0000, 0x4040_0001, 0xbf00_0000]),
            3 => {
                e.mem.set_u32(a + 0x14, 0x7fc0_0001);
                make_vec_extra(e, [0x3f80_0000, 0x8000_0000, 0x7fc0_0001, 0xbf00_0000])
            }
            _ => make_vec_extra(e, [0x3f80_0000, 0x8000_0000, 0x4040_0000, 0x3f00_0000]),
        };
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_2080,
        vector_extra_data::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        object_world(e);
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        vec![make_vec_extra(e, [1, 2, 3, 4]), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_20b0,
        vector_extra_data::create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, CLONE_MAP_SET_AT])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_world(e);
        let ok = c.word(0) != 0;
        if !ok {
            e.map(0, 0x20);
        }
        e.register_double(NI_NEW, move |e, a| {
            if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
        });
        let this = make_vec_extra(e, [0x3f80_0000, 0x7f80_0001, 0xc000_0000, 0x8000_0000]);
        let cloning = e.mem.alloc(0x10);
        let pmap = make_pointer_map(e, &[]);
        e.mem.set_u32(cloning, pmap);
        e.mem.set_u32(cloning + 4, pmap);
        vec![this, cloning]
    })
    .run()
    .assert_same();
}

#[test]
fn vector_extra_data_streaming_and_viewer_strings() {
    Diff::new(entry!(
        0x00a9_2110,
        vector_extra_data::load_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0x0500_000d, 0x0500_000e])])
    .setup(|e, c| {
        object_world(e);
        register_stream_doubles(e);
        e.register(0x00ff_332c, |_, _| Ret::default());
        let vt = e.mem.alloc(0x90);
        e.mem.set_u32(vt + 0x84, 0x00ff_332c);
        let seq = std::rc::Rc::new(std::cell::Cell::new(0u32));
        let s = seq.clone();
        e.register_double(FAKE_READ, move |e, a| {
            let n = s.get();
            s.set(n + 1);
            if n < 2 {
                // Group ID and name length.
                e.mem.set_u32(a[1], 0);
            } else if a[2] == 12 {
                e.mem.set_u32(a[1], 0x3f80_0000);
                e.mem.set_u32(a[1] + 4, 0x7f80_0001);
                e.mem.set_u32(a[1] + 8, 0xc040_0000);
            } else {
                e.mem.set_u32(a[1], 0x3f80_0000 + ((n - 2) << 20));
            }
            a[2].into_ret()
        });
        let stream = make_stream(e, c.word(0), FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        let this = make_vec_extra(e, [9, 9, 9, 9]);
        e.mem.set_u32(this, vt);
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_21f0,
        vector_extra_data::save_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NOTHING_STUB])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        object_world(e);
        register_stream_doubles(e);
        e.register(NOTHING_STUB, |_, _| Ret::default());
        e.register(FAKE_WRITE, |_, a| a[2].into_ret());
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        let this = make_vec_extra(e, [0x3f80_0000, 0x4000_0000, 0x4040_0000, 0x4080_0000]);
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_2290,
        vector_extra_data::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[ARRAY_SET_AT, NI_ALLOC])
    .control_words(ROUNDING_BY_THREAD)
    .setup(|e, _| {
        object_world(e);
        all_viewer_doubles(e);
        let this = make_vec_extra(e, [0x3f80_0000, 0x7f80_0001, 0xbf00_0000, 0x4080_0000]);
        let strings = make_viewer_strings(e, 1, 4);
        vec![this, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
