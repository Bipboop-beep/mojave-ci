//! Differential tests for `NiFloatExtraData` (`00a99d30`, `00a9a3f0`..`00a9a520`).

use super::math_world::{
    absorb_net_reads, all_viewer_doubles, make_pointer_map, make_stream, make_viewer_strings,
    object_world, register_stream_doubles, ROUNDING_BY_THREAD,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{float_extra_data, NIMAIN};

const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const SCENE_NOTHING: u32 = 0x00a8_9af0;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const FAKE_READ: u32 = 0x00ff_2340;
const FAKE_WRITE: u32 = 0x00ff_2344;
const FAKE_SAVE_LINK: u32 = 0x00ff_2348;

#[test]
fn float_extra_data_rtti_factory_clone_and_destructor() {
    Diff::new(entry!(0x00a9_a420, float_extra_data::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_a480, float_extra_data::create_object() -> Ptr))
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
        0x00a9_a430,
        float_extra_data::create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, 0x00b5_7ea0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0xbfc0_0000, 0x7f80_0001, 0x0000_0000])])
    .setup(|e, c| {
        object_world(e);
        e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0x0c, c.word(0));
        let cloning = e.mem.alloc(0x10);
        let pmap = make_pointer_map(e, &[]);
        e.mem.set_u32(cloning, pmap);
        e.mem.set_u32(cloning + 4, pmap);
        vec![this, cloning]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_a4b0,
        float_extra_data::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_world(e);
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        vec![e.mem.alloc(0x10), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn float_extra_data_equality_streaming_and_viewer_strings() {
    Diff::new(entry!(
        0x00a9_a3f0,
        float_extra_data::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let this = e.mem.alloc(0x10);
        if c.word(0) == 0 {
            return vec![this, 0];
        }
        let other = e.mem.alloc(0x10);
        let (a, b) = match c.word(0) {
            1 => (1.5f32.to_bits(), 1.5f32.to_bits()),
            2 => (1.5f32.to_bits(), 2.25f32.to_bits()),
            3 => (0.0f32.to_bits(), (-0.0f32).to_bits()),
            _ => (0x7fc0_0000, 0x7fc0_0000),
        };
        e.mem.set_u32(this + 0x0c, a);
        e.mem.set_u32(other + 0x0c, b);
        vec![this, other]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a9_9d30, float_extra_data::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            register_stream_doubles(e);
            e.register(FAKE_READ, |e, a| {
                e.mem.set_f32(a[1], 3.75);
                4u32.into_ret()
            });
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            absorb_net_reads(e, stream);
            vec![e.mem.alloc(0x10), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_a4e0, float_extra_data::save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[SCENE_NOTHING])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            register_stream_doubles(e);
            e.register(SCENE_NOTHING, |_, _| Ret::default());
            e.register(FAKE_WRITE, |_, a| a[2].into_ret());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            absorb_net_reads(e, stream);
            let this = e.mem.alloc(0x10);
            e.mem.set_f32(this + 0x0c, -6.25);
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_a520,
        float_extra_data::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[STRINGS_SET_AT, 0x00aa_1070])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0x3f00_0000, 0x7f80_0001])])
    .setup(|e, c| {
        object_world(e);
        all_viewer_doubles(e);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0x0c, c.word(0));
        let strings = make_viewer_strings(e, 2, 4);
        vec![this, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
