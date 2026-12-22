//! Differential tests for `NiExtraData` (`00a7b290`..`00a7b580`).

use super::math_world::{
    all_viewer_doubles, make_pointer_map, make_rtti, make_stream, make_viewer_strings,
    object_world, register_stream_doubles, stream_objects_all, FAKE_STREAM_REG_OBJ,
    FAKE_STREAM_REG_STR,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{extra_data, NIMAIN};

const NI_ALLOC: u32 = 0x00aa_1070;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const SCENE_NOTHING: u32 = 0x00a8_9af0;
const LOAD_BYTES: u32 = 0x00a4_71d0;
const LEGACY_CONSTRUCT: u32 = 0x0053_9f50;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const EXTRA_DATA_RTTI: u32 = 0x011f_4a80;
const FAKE_READ: u32 = 0x00ff_2300;
const FAKE_WRITE: u32 = 0x00ff_2304;
const FAKE_SAVE_LINK: u32 = 0x00ff_2308;
const FAKE_GET_RTTI: u32 = 0x00ff_230c;
const FAKE_STREAM_REG_28: u32 = 0x00ff_2310;

fn alloc_handle(e: &mut Engine, count: u32) -> u32 {
    let block = e.mem.alloc(0x10);
    e.mem.set_u32(block, count);
    block + 8
}

#[test]
fn extra_data_construct_destruct_create_and_copy() {
    Diff::new(entry!(0x00a7_b2e0, extra_data::construct(Ptr) -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            e.mem.set_u32(0x0109_b220, 0x0109_b228);
            vec![e.mem.alloc(0x0c)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a7_b440,
        extra_data::construct_with_name(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_world(e);
        e.mem.set_u32(0x0109_b220, 0x0109_b228);
        let holder = e.mem.alloc(4);
        let handle = if c.word(0) == 0 {
            0x0109_b228
        } else {
            alloc_handle(e, 2)
        };
        e.mem.set_u32(holder, handle);
        vec![e.mem.alloc(0x0c), holder]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a7_b300, extra_data::destruct(Ptr)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            object_world(e);
            e.mem.set_u32(0x0109_b220, 0x0109_b228);
            let this = e.mem.alloc(0x0c);
            let handle = if c.word(0) == 0 {
                0x0109_b228
            } else {
                alloc_handle(e, 3)
            };
            e.mem.set_u32(this + 8, handle);
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a7_b400,
        extra_data::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        object_world(e);
        e.mem.set_u32(0x0109_b220, 0x0109_b228);
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        let this = e.mem.alloc(0x0c);
        let handle = alloc_handle(e, 2);
        e.mem.set_u32(this + 8, handle);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a7_b380, extra_data::create_object() -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[NI_NEW])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            object_world(e);
            e.mem.set_u32(0x0109_b220, 0x0109_b228);
            let ok = c.word(0) != 0;
            e.register_double(NI_NEW, move |e, a| {
                if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
            });
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_b330, extra_data::copy_members(Ptr, Ptr, u32)))
        .family(&NIMAIN)
        .goes_by_address(&[0x00b5_7ea0])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            object_world(e);
            e.mem.set_u32(0x0109_b220, 0x0109_b228);
            let a = alloc_handle(e, 2);
            let b = alloc_handle(e, 3);
            let this = e.mem.alloc(0x0c);
            let dest = e.mem.alloc(0x0c);
            match c.word(0) {
                0 => {
                    e.mem.set_u32(this + 8, a);
                    e.mem.set_u32(dest + 8, a);
                }
                1 => {
                    e.mem.set_u32(this + 8, a);
                    e.mem.set_u32(dest + 8, b);
                }
                _ => {
                    e.mem.set_u32(this + 8, 0x0109_b228);
                    e.mem.set_u32(dest + 8, b);
                }
            }
            let cloning = e.mem.alloc(0x10);
            let pmap = make_pointer_map(e, &[]);
            e.mem.set_u32(cloning, pmap);
            e.mem.set_u32(cloning + 4, pmap);
            vec![this, dest, cloning]
        })
        .run()
        .assert_same();
}

#[test]
fn extra_data_stream_equality_and_viewer_strings() {
    Diff::new(entry!(
        0x00a7_b290,
        extra_data::register_streamables(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        object_world(e);
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        let mode = c.word(0);
        e.register_double(FAKE_STREAM_REG_OBJ, move |_, _| {
            u32::from(mode != 0).into_ret()
        });
        e.register_double(FAKE_STREAM_REG_STR, move |_, _| {
            (if mode == 1 { 0x100u32 } else { 1 }).into_ret()
        });
        vec![e.mem.alloc(0x0c), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a7_b2c0, extra_data::save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[SCENE_NOTHING])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            register_stream_doubles(e);
            e.register(SCENE_NOTHING, |_, _| Ret::default());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            e.register(FAKE_WRITE, |_, a| a[2].into_ret());
            vec![e.mem.alloc(0x0c), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_b3b0, extra_data::link_object(Ptr, Ptr)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0x0500_000a, 0x0500_000b])])
        .setup(|e, c| {
            let stream = make_stream(e, c.word(0), FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            stream_objects_all(e, stream, 0x4444);
            vec![e.mem.alloc(0x0c), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_b3d0, extra_data::is_equal(Ptr, Ptr) -> u32))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            object_world(e);
            let rtti_a = make_rtti(e, b"NiExtraData", 0);
            let rtti_b = make_rtti(e, b"Other", 0);
            let vt_a = e.mem.alloc(0x10);
            let vt_b = e.mem.alloc(0x10);
            e.register_double(0x00ff_2314, move |_, _| rtti_a.into_ret());
            e.register_double(0x00ff_2318, move |_, _| rtti_b.into_ret());
            e.mem.set_u32(vt_a + 8, 0x00ff_2314);
            e.mem.set_u32(vt_b + 8, 0x00ff_2318);
            let this = e.mem.alloc(0x0c);
            let other = e.mem.alloc(0x0c);
            e.mem.set_u32(this, vt_a);
            e.mem.set_u32(this + 8, 0x1111);
            e.mem
                .set_u32(other, if c.word(0) == 0 { vt_b } else { vt_a });
            e.mem
                .set_u32(other + 8, if c.word(0) == 1 { 0x2222 } else { 0x1111 });
            let second = if c.word(0) == 3 { 0 } else { other };
            vec![this, second]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_b4a0, extra_data::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NI_ALLOC, NI_NEW, LOAD_BYTES, LEGACY_CONSTRUCT])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, c| {
            object_world(e);
            register_stream_doubles(e);
            let mode = c.word(0);
            let version = match mode {
                0 => 0x1401_0000,
                1 => 0x1401_0001,
                _ => 0x0400_0002,
            };
            let read_size = if mode == 2 { 0u32 } else { 0x18 };
            e.register_double(FAKE_READ, move |e, a| {
                if a[2] == 4 {
                    e.mem.set_u32(a[1], read_size);
                } else {
                    e.mem.write(a[1], &vec![b'x'; a[2] as usize]);
                }
                a[2].into_ret()
            });
            e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
            e.register(LOAD_BYTES, |_, _| Ret::default());
            e.register_double(NI_NEW, move |e, a| {
                if mode == 5 { 0 } else { e.mem.alloc(a[0]) }.into_ret()
            });
            e.register_double(LEGACY_CONSTRUCT, move |_, a| {
                if mode == 6 { 0 } else { a[0] }.into_ret()
            });
            e.register_double(FAKE_GET_RTTI, move |_, _| {
                if mode == 4 { 0x1234 } else { EXTRA_DATA_RTTI }.into_ret()
            });
            e.register(FAKE_STREAM_REG_28, |_, _| Ret::default());
            let stream = make_stream(e, version, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);

            let svt = e.mem.u32(stream);
            e.mem.set_u32(svt + 0x28, FAKE_STREAM_REG_28);
            let vt = e.mem.alloc(0x10);
            e.mem.set_u32(vt + 8, FAKE_GET_RTTI);
            let this = if mode == 3 {
                0
            } else {
                let p = e.mem.alloc(0x0c);
                e.mem.set_u32(p, vt);
                p
            };
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a7_b580,
        extra_data::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[STRINGS_SET_AT, 0x00aa_1070])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        object_world(e);
        all_viewer_doubles(e);
        let this = e.mem.alloc(0x0c);
        let name = e.mem.alloc(8);
        e.mem.set_cstr(name, b"Extra");
        e.mem.set_u32(this + 8, name);
        let strings = make_viewer_strings(e, 1, 2);
        vec![this, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
