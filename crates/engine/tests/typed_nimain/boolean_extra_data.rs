//! Differential tests for `NiBooleanExtraData` (`gamebryo-024`, 8 functions).

use super::math_world::{
    make_stream, make_viewer_strings, object_viewer_doubles, object_world, register_stream_doubles,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::nimain::{boolean_extra_data, NIMAIN};

const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const NI_ALLOC: u32 = 0x00aa_1070;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const INT_MAP_SET_AT: u32 = 0x00b5_7ea0;
const NOTHING_STUB: u32 = 0x00a8_9af0;

const FAKE_READ: u32 = 0x00ff_6500;
const FAKE_WRITE: u32 = 0x00ff_6504;
const FAKE_SAVE_LINK: u32 = 0x00ff_6508;

fn setup_world(e: &mut Engine) {
    object_world(e);
    register_stream_doubles(e);
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register(NI_SIZED_DELETE, |_, _| Ret::default());
    e.register(INT_MAP_SET_AT, |_, _| Ret::default());
    e.register(NOTHING_STUB, |_, _| Ret::default());
}

#[test]
fn boolean_extra_data_lifecycle_and_equality() {
    Diff::new(entry!(0x00a9_af30, boolean_extra_data::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_af10,
        boolean_extra_data::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let a = e.mem.alloc(0x10);
        e.mem.set_u8(a + 0x0c, 1);
        let b = if c.word(0) == 0 {
            0
        } else {
            let p = e.mem.alloc(0x10);
            e.mem.set_u8(p + 0x0c, u8::from(c.word(0) == 1));
            p
        };
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_af90,
        boolean_extra_data::create_object() -> Ptr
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
        0x00a9_af40,
        boolean_extra_data::create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, INT_MAP_SET_AT])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let this = e.mem.alloc(0x10);
        e.mem.set_u8(this + 0x0c, u8::from(c.word(0) != 0));
        let cloning = e.mem.alloc(0x20);
        let block = e.mem.alloc(0x10);
        e.mem.set_u32(cloning, block);
        vec![this, cloning]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_afc0,
        boolean_extra_data::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_SIZED_DELETE])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_world(e);
        vec![e.mem.alloc(0x10), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn boolean_extra_data_streaming_and_viewer_strings() {
    Diff::new(entry!(
        0x00a9_aff0,
        boolean_extra_data::load_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, NI_ALLOC, 0x0053_9f50, 0x00a4_71d0])
    .inputs(&[Input::Of(&[0, 1, 5])])
    .setup(|e, c| {
        setup_world(e);
        let raw = c.word(0).to_le_bytes()[0];
        e.register_double(FAKE_READ, move |e, a| {
            e.mem.set_u8(a[1], raw);
            a[2].into_ret()
        });
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![e.mem.alloc(0x10), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_b040,
        boolean_extra_data::save_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NOTHING_STUB])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        e.register(FAKE_WRITE, |_, a| a[2].into_ret());
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        let this = e.mem.alloc(0x10);
        e.mem.set_u8(this + 0x0c, u8::from(c.word(0) != 0));
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_b090,
        boolean_extra_data::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, ARRAY_SET_AT])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_world(e);
        object_viewer_doubles(e);
        let rtti_name = e.mem.alloc(24);
        e.mem.set_cstr(rtti_name, b"NiBooleanExtraData");
        e.mem.set_u32(0x011f_5f5c, rtti_name);
        let this = e.mem.alloc(0x10);
        e.mem.set_u8(this + 0x0c, u8::from(c.word(0) != 0));
        let strings = make_viewer_strings(e, 1, 2);
        vec![this, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
