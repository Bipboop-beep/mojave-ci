//! Differential tests for `NiSwitchStringExtraData` (`00a93680`..`00a93a60`).

use super::math_world::{
    all_viewer_doubles, make_stream, make_viewer_strings, object_world, register_stream_doubles,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{switch_string_extra_data, NIMAIN};

const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const STRCPY_S: u32 = 0x00ec_65a6;
const NOTHING_STUB: u32 = 0x00a8_9af0;
const STREAM_SAVE_STRING: u32 = 0x00a6_4160;
const STREAM_LOAD_C_STRING: u32 = 0x00a6_4ce0;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const FAKE_READ: u32 = 0x00ff_31a0;
const FAKE_WRITE: u32 = 0x00ff_31a4;
const FAKE_SAVE_LINK: u32 = 0x00ff_31a8;

fn make_cstr(e: &mut Engine, bytes: &[u8]) -> u32 {
    let p = e.mem.alloc(bytes.len() as u32 + 1);
    e.mem.write(p, bytes);
    p
}

fn make_switch_strings(e: &mut Engine, entries: &[Option<&[u8]>], index: u32) -> u32 {
    let this = e.mem.alloc(0x18);
    e.mem.set_u32(this + 0x0c, entries.len() as u32);
    e.mem.set_u32(this + 0x14, index);
    if !entries.is_empty() {
        let arr = e.mem.alloc(entries.len() as u32 * 4);
        for (i, item) in entries.iter().enumerate() {
            let p = item.map_or(0, |b| make_cstr(e, b));
            e.mem.set_u32(arr + i as u32 * 4, p);
        }
        e.mem.set_u32(this + 0x10, arr);
    }
    this
}

fn register_copy_doubles(e: &mut Engine) {
    e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register(STRCPY_S, |e, a| {
        let bytes = e.mem.bytes(a[2], a[1]);
        e.mem.write(a[0], &bytes);
        0u32.into_ret()
    });
}

#[test]
fn switch_string_extra_data_equality_lifecycle_and_cloning() {
    Diff::new(entry!(
        0x00a9_3740,
        switch_string_extra_data::get_rtti() -> Ptr
    ))
    .family(&NIMAIN)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_3680,
        switch_string_extra_data::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, c| {
        let a = make_switch_strings(e, &[Some(b"ab"), None], 1);
        let b = match c.word(0) {
            0 => 0,
            1 => make_switch_strings(e, &[Some(b"ab"), None], 1),
            2 => make_switch_strings(e, &[Some(b"ab")], 1),
            3 => make_switch_strings(e, &[Some(b"ab"), None], 0),
            4 => make_switch_strings(e, &[Some(b"aB"), None], 1),
            5 => make_switch_strings(e, &[None, None], 1),
            6 => {
                let x = make_switch_strings(e, &[Some(b"ab"), None], 1);
                e.mem.set_u32(x + 0x10, 0);
                x
            }
            _ => {
                e.mem.set_u32(a + 0x10, 0);
                let x = make_switch_strings(e, &[Some(b"ab"), None], 1);
                e.mem.set_u32(x + 0x10, 0);
                x
            }
        };
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a9_3750, switch_string_extra_data::destruct(Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NI_FREE])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            e.register(NI_FREE, |_, _| Ret::default());
            vec![make_switch_strings(e, &[Some(b"one"), None], 0)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_38b0,
        switch_string_extra_data::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_FREE, NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        object_world(e);
        e.register(NI_FREE, |_, _| Ret::default());
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        vec![make_switch_strings(e, &[Some(b"x")], 0), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_37a0,
        switch_string_extra_data::copy_members(Ptr, Ptr, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, STRCPY_S])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        object_world(e);
        register_copy_doubles(e);
        let this = match c.word(0) {
            0 => make_switch_strings(e, &[Some(b"one"), None, Some(b"two")], 1),
            1 => make_switch_strings(e, &[Some(b"one"), Some(b"two")], 5),
            2 => make_switch_strings(e, &[Some(b"one")], u32::MAX),
            _ => make_switch_strings(e, &[], 7),
        };
        let dest = e.mem.alloc(0x18);
        e.mem.set_u32(dest + 0x14, 9);
        vec![this, dest, super::math_world::cloning_process(e)]
    })
    .goes_by_address(&[0x00b5_7ea0])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_3870,
        switch_string_extra_data::create_object() -> Ptr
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
        0x00a9_38d0,
        switch_string_extra_data::create_clone(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, NI_ALLOC, STRCPY_S])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_world(e);
        register_copy_doubles(e);
        let ok = c.word(0) != 0;
        if !ok {
            e.map(0, 0x18);
        }
        e.register_double(NI_NEW, move |e, a| {
            if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
        });
        let this = if ok {
            make_switch_strings(e, &[Some(b"q")], 0)
        } else {
            make_switch_strings(e, &[], 0)
        };
        vec![this, super::math_world::cloning_process(e)]
    })
    .goes_by_address(&[0x00b5_7ea0])
    .run()
    .assert_same();
}

#[test]
fn switch_string_extra_data_streaming_and_viewer_strings() {
    Diff::new(entry!(
        0x00a9_3930,
        switch_string_extra_data::load_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, c| {
        object_world(e);
        register_stream_doubles(e);
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        e.register(STREAM_LOAD_C_STRING, |e, a| {
            e.mem.set_u32(a[1], 0x0abc_0000);
            Ret::default()
        });
        let this = e.mem.alloc(0x18);
        let count = c.word(0);
        e.register_double(FAKE_READ, move |e, a| {
            let val = if a[1] == this + 0x0c { count } else { 1 };
            e.mem.set_u32(a[1], val);
            4u32.into_ret()
        });
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_39d0,
        switch_string_extra_data::save_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NOTHING_STUB])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        object_world(e);
        register_stream_doubles(e);
        e.register(NOTHING_STUB, |_, _| Ret::default());
        e.register(STREAM_SAVE_STRING, |_, _| Ret::default());
        e.register(FAKE_WRITE, |_, a| a[2].into_ret());
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![make_switch_strings(e, &[Some(b"a"), None], 1), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_3a60,
        switch_string_extra_data::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[ARRAY_SET_AT, 0x00aa_1070])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        object_world(e);
        all_viewer_doubles(e);
        let strings = make_viewer_strings(e, 1, 2);
        vec![
            make_switch_strings(e, &[Some(b"v"), None], u32::MAX),
            strings,
        ]
    })
    .run()
    .assert_same();
}
