//! Differential tests for `NiColorExtraData` (`gamebryo-024`, 9 functions).

use super::math_world::{
    make_stream, make_viewer_strings, object_viewer_doubles, object_world, register_stream_doubles,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::nimain::{color_extra_data, NIMAIN};

const DEFAULT_COLOR: u32 = 0x011a_9bd0;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const NI_ALLOC: u32 = 0x00aa_1070;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const INT_MAP_SET_AT: u32 = 0x00b5_7ea0;
const NOTHING_STUB: u32 = 0x00a8_9af0;
const COLOR_A_COMPARE: u32 = 0x004a_4c90;

const FAKE_READ: u32 = 0x00ff_6520;
const FAKE_WRITE: u32 = 0x00ff_6524;
const FAKE_SAVE_LINK: u32 = 0x00ff_6528;

fn setup_world(e: &mut Engine) {
    object_world(e);
    register_stream_doubles(e);
    e.map(0x011a_9000, 0x1000);
    e.mem.set_f32(DEFAULT_COLOR, 1.0);
    e.mem.set_f32(DEFAULT_COLOR + 4, 0.5);
    e.mem.set_f32(DEFAULT_COLOR + 8, 0.25);
    e.mem.set_f32(DEFAULT_COLOR + 0x0c, 1.0);
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register(NI_SIZED_DELETE, |_, _| Ret::default());
    e.register(INT_MAP_SET_AT, |_, _| Ret::default());
    e.register(NOTHING_STUB, |_, _| Ret::default());
}

#[test]
fn color_extra_data_lifecycle_and_equality() {
    Diff::new(entry!(0x00a8_93f0, color_extra_data::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a8_93b0,
        color_extra_data::set_value(Ptr, u32, u32, u32, u32)
    ))
    .family(&NIMAIN)
    .setup(|e, _| {
        vec![
            e.mem.alloc(0x1c),
            0.25f32.to_bits(),
            0.5f32.to_bits(),
            0.75f32.to_bits(),
            1.0f32.to_bits(),
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_9490,
        color_extra_data::create_object() -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW])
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

    Diff::new(entry!(
        0x00a8_9400,
        color_extra_data::create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, INT_MAP_SET_AT])
    .setup(|e, _| {
        setup_world(e);
        let this = e.mem.alloc(0x1c);
        e.mem.set_f32(this + 0x0c, 0.2);
        e.mem.set_f32(this + 0x10, 0.4);
        e.mem.set_f32(this + 0x14, 0.6);
        e.mem.set_f32(this + 0x18, 0.8);
        let cloning = e.mem.alloc(0x20);
        let block = e.mem.alloc(0x10);
        e.mem.set_u32(cloning, block);
        vec![this, cloning]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_9560,
        color_extra_data::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_SIZED_DELETE])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_world(e);
        vec![e.mem.alloc(0x1c), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_9590,
        color_extra_data::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[COLOR_A_COMPARE])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let diff = u32::from(c.word(0) == 2);
        e.register_double(COLOR_A_COMPARE, move |_, _| diff.into_ret());
        let a = e.mem.alloc(0x1c);
        let b = if c.word(0) == 0 { 0 } else { e.mem.alloc(0x1c) };
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn color_extra_data_streaming_and_viewer_strings() {
    Diff::new(entry!(0x00a8_94f0, color_extra_data::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NI_NEW, NI_ALLOC, 0x0053_9f50, 0x00a4_71d0])
        .inputs(&[Input::Of(&[0x0401_0000, 0x0500_000e])])
        .setup(|e, c| {
            setup_world(e);
            let mut prefix = 2;
            e.register_double(FAKE_READ, move |e, a| {
                // Legacy link and size, or group ID and name length.
                let word = if prefix > 0 {
                    prefix -= 1;
                    0
                } else {
                    0x7f80_0001
                };
                e.mem.set_u32(a[1], word);
                a[2].into_ret()
            });
            let stream = make_stream(e, c.word(0), FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![
                super::math_world::stream_object(e, 0x1c, b"NiColorExtraData"),
                stream,
            ]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a8_93d0, color_extra_data::save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NOTHING_STUB])
        .setup(|e, _| {
            setup_world(e);
            e.register(FAKE_WRITE, |_, a| a[2].into_ret());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            let this = e.mem.alloc(0x1c);
            e.mem.set_f32(this + 0x0c, 0.25);
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a8_95c0,
        color_extra_data::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, ARRAY_SET_AT])
    .setup(|e, _| {
        object_world(e);
        object_viewer_doubles(e);
        let rtti_name = e.mem.alloc(24);
        e.mem.set_cstr(rtti_name, b"NiColorExtraData");
        e.mem.set_u32(0x011f_5b68, rtti_name);
        let this = e.mem.alloc(0x1c);
        e.mem.set_f32(this + 0x0c, 0.5);
        let strings = make_viewer_strings(e, 1, 2);
        vec![this, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
