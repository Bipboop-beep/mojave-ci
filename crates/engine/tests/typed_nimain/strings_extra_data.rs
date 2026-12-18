//! Differential tests for `NiStringsExtraData` (`gamebryo-035`, 10 functions).

use super::math_world::{
    make_stream, make_viewer_strings, object_viewer_doubles, object_world, register_stream_doubles,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{strings_extra_data, NIMAIN};

const STRINGS_EXTRA_DATA_RTTI: u32 = 0x011f_5ebc;
const STRINGS_EXTRA_DATA_SIZE: u32 = 0x14;
const FIELD_SIZE: u32 = 0x0c;
const FIELD_VALUES: u32 = 0x10;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const EMPTY_HANDLE: u32 = 0x5151_0100;

const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const STRCPY_S: u32 = 0x00ec_65a6;
const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;
const CLONE_MAP_SET: u32 = 0x00b5_7ea0;
const STREAM_SAVE_STUB: u32 = 0x00a8_9af0;
const EXTRA_LOAD_HELPER_A: u32 = 0x0053_9f50;
const EXTRA_LOAD_HELPER_B: u32 = 0x00a4_71d0;
const STREAM_SAVE_STRING: u32 = 0x00a6_4160;
const STREAM_LOAD_C_STRING: u32 = 0x00a6_4ce0;
const FAKE_READ_TWO: u32 = 0x00ff_7320;
const FAKE_READ_ZERO: u32 = 0x00ff_7324;
const FAKE_WRITE: u32 = 0x00ff_7328;
const FAKE_SAVE_LINK: u32 = 0x00ff_732c;

fn alloc_cstr(e: &mut Engine, text: Option<&[u8]>) -> u32 {
    let Some(bytes) = text else { return 0 };
    let p = e.mem.alloc(bytes.len() as u32 + 1);
    e.mem.set_cstr(p, bytes);
    p
}

fn make_strings_obj(e: &mut Engine, texts: &[Option<&[u8]>], with_array: bool) -> u32 {
    let obj = e.mem.alloc(STRINGS_EXTRA_DATA_SIZE);
    e.mem.set_u32(obj + 8, EMPTY_HANDLE);
    e.mem.set_u32(obj + FIELD_SIZE, texts.len() as u32);
    if with_array {
        let arr = e.mem.alloc(4 * texts.len() as u32 + 4);
        for (i, t) in texts.iter().enumerate() {
            let p = alloc_cstr(e, *t);
            e.mem.set_u32(arr + 4 * i as u32, p);
        }
        e.mem.set_u32(obj + FIELD_VALUES, arr);
    }
    obj
}

fn setup_world(e: &mut Engine) {
    object_world(e);
    object_viewer_doubles(e);
    register_stream_doubles(e);
    e.mem.set_u32(EMPTY_FIXED_STRING, EMPTY_HANDLE);
    e.mem.set_cstr(EMPTY_HANDLE, b"");
    e.mem.set_cstr(0x5151_0220, b"NiStringsExtraData");
    e.mem.set_u32(STRINGS_EXTRA_DATA_RTTI, 0x5151_0220);
    e.mem.set_cstr(0x0109_df4c, b"m_uiSize");
    e.mem.set_cstr(0x010a_0004, b"m_ppcValue[i]");
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(NI_FREE, |_, _| Ret::default());
    e.register(NI_SIZED_DELETE, |_, _| Ret::default());
    e.register(CLONE_MAP_SET, |_, _| Ret::default());
    e.register(STREAM_SAVE_STUB, |_, _| Ret::default());
    e.register(EXTRA_LOAD_HELPER_A, |_, _| Ret::default());
    e.register(EXTRA_LOAD_HELPER_B, |_, _| Ret::default());
    e.register(STRCPY_S, |e, a| {
        let bytes = e.mem.bytes(a[2], a[1]);
        e.mem.write(a[0], &bytes);
        Ret::default()
    });
    e.register(STREAM_SAVE_STRING, |_, _| Ret::default());
    e.register(STREAM_LOAD_C_STRING, |e, a| {
        e.mem.set_u32(a[1], 0x0abc_0000);
        Ret::default()
    });
    e.register(FAKE_READ_TWO, |e, a| {
        if a[2] == 4 {
            e.mem.set_u32(a[1], 2);
        }
        a[2].into_ret()
    });
    e.register(FAKE_READ_ZERO, |e, a| {
        if a[2] == 4 {
            e.mem.set_u32(a[1], 0);
        }
        a[2].into_ret()
    });
    e.register(FAKE_WRITE, |_, a| a[2].into_ret());
    e.register(FAKE_SAVE_LINK, |_, _| Ret::default());
}

#[test]
fn strings_extra_data_rtti_and_is_equal() {
    Diff::new(entry!(0x00a9_4820, strings_extra_data::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_4760,
        strings_extra_data::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .setup(|e, c| {
        setup_world(e);
        let a = make_strings_obj(e, &[Some(b"ab"), None], true);
        let h = make_strings_obj(e, &[Some(b"ab"), None], false);
        match c.word(0) {
            0 => vec![a, 0],
            1 => vec![a, make_strings_obj(e, &[Some(b"ab"), None], true)],
            2 => vec![a, make_strings_obj(e, &[Some(b"ac"), None], true)],
            3 => vec![a, make_strings_obj(e, &[Some(b"ab"), Some(b"")], true)],
            4 => vec![a, make_strings_obj(e, &[None, None], true)],
            5 => vec![a, make_strings_obj(e, &[Some(b"ab")], true)],
            6 => vec![a, h],
            7 => vec![h, a],
            _ => vec![h, make_strings_obj(e, &[Some(b"x"), None], false)],
        }
    })
    .run()
    .assert_same();
}

#[test]
fn strings_extra_data_destructors() {
    Diff::new(entry!(0x00a9_4830, strings_extra_data::destruct(Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NI_FREE])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_world(e);
            let obj = if c.word(0) == 1 {
                make_strings_obj(e, &[Some(b"a"), None], true)
            } else {
                make_strings_obj(e, &[], false)
            };
            vec![obj]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_4970,
        strings_extra_data::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_FREE, NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let obj = make_strings_obj(e, &[Some(b"a"), None], true);
        vec![obj, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn strings_extra_data_copy_create_and_clone() {
    Diff::new(entry!(
        0x00a9_4880,
        strings_extra_data::copy_members(Ptr, Ptr, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, STRCPY_S, CLONE_MAP_SET])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let src = if c.word(0) == 1 {
            make_strings_obj(e, &[Some(b"hello"), None], true)
        } else {
            make_strings_obj(e, &[], true)
        };
        let dst = e.mem.alloc(STRINGS_EXTRA_DATA_SIZE);
        e.mem.set_u32(dst + 8, EMPTY_HANDLE);
        let cloning = super::math_world::cloning_process(e);
        vec![src, dst, cloning]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_4930,
        strings_extra_data::create_object() -> Ptr
    ))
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
        0x00a9_4990,
        strings_extra_data::create_clone(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, NI_ALLOC, STRCPY_S, CLONE_MAP_SET])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let src = if c.word(0) == 1 {
            make_strings_obj(e, &[Some(b"q"), None], true)
        } else {
            e.map(0, 0x40);
            e.mem.set_u32(8, EMPTY_HANDLE);
            e.register(NI_NEW, |_, _| 0u32.into_ret());
            make_strings_obj(e, &[], false)
        };
        let cloning = super::math_world::cloning_process(e);
        vec![src, cloning]
    })
    .run()
    .assert_same();
}

#[test]
fn strings_extra_data_stream_io_and_viewer_strings() {
    Diff::new(entry!(
        0x00a9_49f0,
        strings_extra_data::save_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[STREAM_SAVE_STUB])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        setup_world(e);
        let obj = make_strings_obj(e, &[Some(b"a"), None], true);
        let stream = make_stream(e, 0x1402_0007, FAKE_READ_TWO, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![obj, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_4a50,
        strings_extra_data::load_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[EXTRA_LOAD_HELPER_A, EXTRA_LOAD_HELPER_B, NI_ALLOC, NI_NEW])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let obj = e.mem.alloc(STRINGS_EXTRA_DATA_SIZE);
        e.mem.set_u32(obj + 8, EMPTY_HANDLE);
        let read_fn = if c.word(0) == 1 {
            FAKE_READ_TWO
        } else {
            FAKE_READ_ZERO
        };
        let stream = make_stream(e, 0x1402_0007, read_fn, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![obj, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_4ae0,
        strings_extra_data::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, STRING_ARRAY_SET_AT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let obj = make_strings_obj(e, &[Some(b"v"), None], true);
        let strings = make_viewer_strings(e, if c.word(0) == 1 { 1 } else { 8 }, 4);
        vec![obj, strings]
    })
    .run()
    .assert_same();
}
