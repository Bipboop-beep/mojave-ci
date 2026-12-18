//! Differential tests for `NiVertWeightsExtraData` (`00a89b00`..`00a89c70`).

use super::math_world::{
    all_viewer_doubles, make_pointer_map, make_rtti, make_stream, make_viewer_strings,
    object_world, register_stream_doubles,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{vert_weights_extra_data, NIMAIN};

const CLONE_MAP_SET_AT: u32 = 0x00b5_7ea0;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const FAKE_RTTI_A: u32 = 0x00ff_3330;
const FAKE_RTTI_B: u32 = 0x00ff_3334;
const FAKE_READ: u32 = 0x00ff_3338;
const FAKE_WRITE: u32 = 0x00ff_333c;
const FAKE_SAVE_LINK: u32 = 0x00ff_3340;
const FAKE_SET_GROUP: u32 = 0x00ff_3344;

#[test]
fn vert_weights_extra_data_rtti_equality_and_lifecycle() {
    Diff::new(entry!(0x00a8_9b20, vert_weights_extra_data::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a8_9b00,
        vert_weights_extra_data::is_equal(Ptr, Ptr) -> u32
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        object_world(e);
        let rtti_a = make_rtti(e, b"NiVertWeightsExtraData", 0);
        let rtti_b = make_rtti(e, b"Other", 0);
        e.register_double(FAKE_RTTI_A, move |_, _| rtti_a.into_ret());
        e.register_double(FAKE_RTTI_B, move |_, _| rtti_b.into_ret());
        let vt_a = e.mem.alloc(0x10);
        let vt_b = e.mem.alloc(0x10);
        e.mem.set_u32(vt_a + 8, FAKE_RTTI_A);
        e.mem.set_u32(vt_b + 8, FAKE_RTTI_B);
        let a = e.mem.alloc(0x0c);
        let b = e.mem.alloc(0x0c);
        e.mem.set_u32(a, vt_a);
        e.mem.set_u32(b, if c.word(0) == 0 { vt_b } else { vt_a });
        e.mem.set_u32(a + 8, 0x200);
        e.mem
            .set_u32(b + 8, if c.word(0) == 1 { 0x300 } else { 0x200 });
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_9b80,
        vert_weights_extra_data::create_object() -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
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

    Diff::new(entry!(
        0x00a8_9b30,
        vert_weights_extra_data::create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, CLONE_MAP_SET_AT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_world(e);
        let ok = c.word(0) != 0;
        if !ok {
            e.map(0, 0x10);
        }
        e.register_double(NI_NEW, move |e, a| {
            if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
        });
        let this = e.mem.alloc(0x0c);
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
fn vert_weights_extra_data_destructor_load_and_viewers() {
    Diff::new(entry!(
        0x00a8_9bb0,
        vert_weights_extra_data::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        object_world(e);
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        vec![e.mem.alloc(0x0c), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_9be0,
        vert_weights_extra_data::load_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0x0500_000f, 0x0500_0010])])
    .setup(|e, c| {
        object_world(e);
        register_stream_doubles(e);
        e.register(0x00a6_34e0, |_, _| 0u32.into_ret());
        e.register(FAKE_SET_GROUP, |_, _| Ret::default());
        let vt = e.mem.alloc(0x90);
        e.mem.set_u32(vt + 0x84, FAKE_SET_GROUP);
        let seq = std::rc::Rc::new(std::cell::Cell::new(0u32));
        let s = seq.clone();
        e.register_double(FAKE_READ, move |e, a| {
            let step = s.get();
            s.set(step + 1);
            // The group ID precedes the legacy weight count.
            e.mem.set_u32(
                a[1],
                match step {
                    0 => 0,
                    1 => 3,
                    _ => 0x3f80_0000 + step,
                },
            );
            a[2].into_ret()
        });
        let stream = make_stream(e, c.word(0), FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        let this = e.mem.alloc(0x0c);
        e.mem.set_u32(this, vt);
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_9c70,
        vert_weights_extra_data::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[ARRAY_SET_AT, NI_ALLOC])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        object_world(e);
        all_viewer_doubles(e);
        let this = e.mem.alloc(0x0c);
        let strings = make_viewer_strings(e, if c.word(0) == 0 { 1 } else { 8 }, 4);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
