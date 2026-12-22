//! Differential tests for `NiStringExtraData` (`gamebryo-035`, 9 functions).

use super::math_world::{
    make_stream, make_viewer_strings, object_viewer_doubles, object_world, register_stream_doubles,
    FAKE_STREAM_REG_OBJ,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{string_extra_data, NIMAIN};

const STRING_EXTRA_DATA_RTTI: u32 = 0x011f_4a38;
const STRING_EXTRA_DATA_SIZE: u32 = 0x10;
const FIELD_STRING: u32 = 0x0c;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const EMPTY_HANDLE: u32 = 0x5151_0100;

const NI_ALLOC: u32 = 0x00aa_1070;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;
const CLONE_MAP_SET: u32 = 0x00b5_7ea0;
const STREAM_SAVE_STUB: u32 = 0x00a8_9af0;
const EXTRA_LOAD_HELPER_A: u32 = 0x0053_9f50;
const EXTRA_LOAD_HELPER_B: u32 = 0x00a4_71d0;
const FAKE_READ: u32 = 0x00ff_7300;
const FAKE_WRITE: u32 = 0x00ff_7304;
const FAKE_SAVE_LINK: u32 = 0x00ff_7308;
const FAKE_GET_RTTI: u32 = 0x00ff_730c;

fn make_handle(e: &mut Engine, count: u32, text: &[u8]) -> u32 {
    let block = e.mem.alloc(0x10 + text.len() as u32);
    e.mem.set_u32(block, count);
    e.mem.set_cstr(block + 8, text);
    block + 8
}

fn setup_world(e: &mut Engine) {
    object_world(e);
    object_viewer_doubles(e);
    register_stream_doubles(e);
    e.mem.set_u32(EMPTY_FIXED_STRING, EMPTY_HANDLE);
    e.mem.set_cstr(EMPTY_HANDLE, b"");
    e.mem.set_cstr(0x5151_0210, b"NiStringExtraData");
    e.mem.set_u32(STRING_EXTRA_DATA_RTTI, 0x5151_0210);
    e.mem.set_cstr(0x0109_d430, b"m_kString");
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(NI_SIZED_DELETE, |_, _| Ret::default());
    e.register(CLONE_MAP_SET, |_, _| Ret::default());
    e.register(STREAM_SAVE_STUB, |_, _| Ret::default());
    e.register(EXTRA_LOAD_HELPER_A, |_, _| Ret::default());
    e.register(EXTRA_LOAD_HELPER_B, |_, _| Ret::default());
    e.register(FAKE_READ, |_, a| a[2].into_ret());
    e.register(FAKE_WRITE, |_, a| a[2].into_ret());
    e.register(FAKE_SAVE_LINK, |_, _| Ret::default());
    e.register(FAKE_GET_RTTI, |_, _| STRING_EXTRA_DATA_RTTI.into_ret());
}

fn make_extra(e: &mut Engine, name: u32, value: u32) -> u32 {
    let vt = e.mem.alloc(0x20);
    e.mem.set_u32(vt + 0x08, FAKE_GET_RTTI);
    let obj = e.mem.alloc(STRING_EXTRA_DATA_SIZE);
    e.mem.set_u32(obj, vt);
    e.mem.set_u32(obj + 8, name);
    e.mem.set_u32(obj + FIELD_STRING, value);
    obj
}

#[test]
fn string_extra_data_rtti_and_is_equal() {
    Diff::new(entry!(0x00a7_4220, string_extra_data::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a7_42a0,
        string_extra_data::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_world(e);
        let a = make_extra(e, EMPTY_HANDLE, 0x1234);
        let b = match c.word(0) {
            0 => 0,
            1 => make_extra(e, EMPTY_HANDLE, 0x1234),
            _ => make_extra(e, EMPTY_HANDLE, 0x5678),
        };
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn string_extra_data_create_object_destructor_and_clone() {
    Diff::new(entry!(0x00a7_4230, string_extra_data::create_object() -> Ptr))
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

    Diff::new(entry!(
        0x00a7_42c0,
        string_extra_data::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let h = if c.word(0) == 1 {
            make_handle(e, 2, b"alpha")
        } else {
            EMPTY_HANDLE
        };
        let obj = make_extra(e, h, h);
        vec![obj, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_4300,
        string_extra_data::create_clone(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, CLONE_MAP_SET])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let h = if c.word(0) == 1 {
            make_handle(e, 2, b"beta")
        } else {
            EMPTY_HANDLE
        };
        let obj = make_extra(e, EMPTY_HANDLE, h);
        let cloning = e.mem.alloc(0x40);
        vec![obj, cloning]
    })
    .run()
    .assert_same();
}

#[test]
fn string_extra_data_stream_io_and_viewer_strings() {
    Diff::new(entry!(
        0x00a7_4260,
        string_extra_data::load_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[EXTRA_LOAD_HELPER_A, EXTRA_LOAD_HELPER_B, NI_ALLOC, NI_NEW])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let obj = make_extra(e, EMPTY_HANDLE, EMPTY_HANDLE);
        let ver = if c.word(0) == 0 {
            0x1401_0000
        } else {
            0x1401_0001
        };
        let stream = make_stream(e, ver, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![obj, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_4200,
        string_extra_data::save_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[STREAM_SAVE_STUB])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        setup_world(e);
        let obj = make_extra(e, EMPTY_HANDLE, EMPTY_HANDLE);
        let stream = make_stream(e, 0x1401_0001, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![obj, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_41d0,
        string_extra_data::register_streamables(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let obj = make_extra(e, EMPTY_HANDLE, EMPTY_HANDLE);
        let stream = make_stream(e, 0x1401_0001, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        let ok = c.word(0);
        e.register_double(FAKE_STREAM_REG_OBJ, move |_, _| ok.into_ret());
        vec![obj, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_4380,
        string_extra_data::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, STRING_ARRAY_SET_AT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let h = make_handle(e, 1, b"gamma");
        let obj = make_extra(e, EMPTY_HANDLE, h);
        let strings = make_viewer_strings(e, if c.word(0) == 1 { 1 } else { 8 }, 2);
        vec![obj, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
