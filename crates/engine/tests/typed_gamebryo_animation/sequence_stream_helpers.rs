//! Differential tests for `NiSequence` stream/helper functions (`00a47380`..`00a48070`).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{sequence_native, ANIMATION};
use engine_typed::crt::CRT;
use engine_typed::dispatch::DISPATCH;
use engine_typed::havok::HAVOK;

const OPERATOR_NEW: u32 = 0x00aa_13e0;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const NAMES_SET_SIZE: u32 = 0x0096_ad30;
const ARRAY_ALLOCATE: u32 = 0x00c1_d790;
const ATEXIT: u32 = 0x00ec_6a99;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const OBJECT_NET_CONSTRUCT: u32 = 0x00a5_c200;
const OBJECT_NET_DESTRUCT: u32 = 0x00a5_c240;
const HELPER_DROP_AT: u32 = 0x00a5_bf50;
const HELPER_DROP_ALL: u32 = 0x00a5_bfa0;
const STREAM_CONSTRUCT: u32 = 0x00a6_6150;
const STREAM_LOAD: u32 = 0x00a6_3be0;
const STREAM_DESTRUCT: u32 = 0x00a6_5300;
const SEQUENCE_STREAM_HELPER_RTTI: u32 = 0x011f_3f38;
const TEXT_KEY_EXTRA_DATA_RTTI: u32 = 0x011f_3f28;
const STRING_EXTRA_DATA_RTTI: u32 = 0x011f_4a38;
const TRANSFORM_CONTROLLER_RTTI: u32 = 0x011f_36ec;
const SEQUENCE_RTTI: u32 = 0x011f_3f48;
const DELETE_DOUBLE: u32 = 0x00ff_7300;

fn setup_counting(e: &mut Engine) {
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    e.register(DELETE_DOUBLE, |_, _| Ret::default());
}

fn rtti_object(e: &mut Engine, get_rtti: u32, rtti: u32, count: u32) -> u32 {
    let vt = e.mem.alloc(0x10);
    e.mem.set_u32(vt + 4, DELETE_DOUBLE);
    e.mem.set_u32(vt + 8, get_rtti);
    e.register_double(get_rtti, move |_, _| rtti.into_ret());
    let obj = e.mem.alloc(0x40);
    e.mem.set_u32(obj, vt);
    e.mem.set_u32(obj + 4, count);
    obj
}

#[test]
fn stream_helper_create_and_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00a4_7380,
        sequence_native::stream_helper_create() -> Ptr
    ))
    .family(&ANIMATION)
    .goes_by_address(&[OPERATOR_NEW, 0x00a5_c200, 0x00a5_c240])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let ok = case.word(0) == 1;
        e.register_double(OPERATOR_NEW, move |e, a| {
            if ok {
                e.mem.alloc(a[0]).into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register(OBJECT_NET_CONSTRUCT, |_, a| a[0].into_ret());
        vec![]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a4_73b0,
        sequence_native::stream_helper_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .goes_by_address(&[0x00a5_c200, 0x00a5_c240])
    .family(&ANIMATION)
    .family(&CRT)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        super::gamebryo_heap(e);
        e.register(OBJECT_NET_DESTRUCT, |_, _| Ret::default());
        let this = e.mem.alloc(0x18);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn sequence_set_name_and_set_text_keys() {
    Diff::new(entry!(0x00a4_73d0, sequence_native::set_name(Ptr, u32)))
        .family(&ANIMATION)
        .family(&DISPATCH)
        .family(&CRT)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            super::gamebryo_heap(e);
            let this = e.mem.alloc(0x10);
            if case.word(0) == 1 {
                let old = e.mem.alloc(8);
                e.mem.set_u32(this + 8, old);
            }
            let text = if case.word(1) == 1 {
                let s = e.mem.alloc(8);
                e.mem.write(s, b"walk\0");
                s
            } else {
                0
            };
            vec![this, text]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a4_7420,
        sequence_native::set_text_keys(Ptr, u32)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_counting(e);
        let a = rtti_object(e, 0x00ff_7401, 0, 1);
        let b = rtti_object(e, 0x00ff_7402, 0, 2);
        let pick = |w: u32| match w {
            0 => 0,
            1 => a,
            _ => b,
        };
        let this = e.mem.alloc(0x34);
        e.mem.set_u32(this + 0x2c, pick(case.word(0)));
        vec![this, pick(case.word(1))]
    })
    .run()
    .assert_same();
}

#[test]
fn controllers_remove_at_and_delete_storage() {
    Diff::new(entry!(
        0x00a4_7540,
        sequence_native::controllers_remove_at(Ptr, Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_counting(e);
        let a = rtti_object(e, 0x00ff_7501, 0, 1);
        let b = rtti_object(e, 0x00ff_7502, 0, 2);
        let arr = e.mem.alloc(0x10);
        let base = e.mem.alloc(12);
        e.mem.set_u32(base, a);
        e.mem.set_u32(base + 4, 0);
        e.mem.set_u32(base + 8, b);
        e.mem.set_u32(arr + 4, base);
        e.mem.set_u16(arr + 0xa, 3);
        e.mem.set_u16(arr + 0xc, 2);
        let result = e.mem.alloc(4);
        e.mem.set_u32(result, 0x77);
        vec![arr, result, case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a4_7600,
        sequence_native::controllers_delete_storage(Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_counting(e);
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        if case.word(0) == 0 {
            return vec![0];
        }
        let a = rtti_object(e, 0x00ff_7601, 0, 1);
        let b = rtti_object(e, 0x00ff_7602, 0, 2);
        let block = e.mem.alloc(16);
        let count = if case.word(0) == 1 { 0 } else { 3 };
        e.mem.set_u32(block, count);
        e.mem.set_u32(block + 4, a);
        e.mem.set_u32(block + 8, 0);
        e.mem.set_u32(block + 12, b);
        vec![block + 4]
    })
    .run()
    .assert_same();
}

#[test]
fn sequence_create_from_stream_helper_and_create_object() {
    Diff::new(entry!(
        0x00a4_7ce0,
        sequence_native::create_from_stream_helper(Ptr, u32, u32) -> Ptr
    ))
    .goes_by_address(&[0x00a5_bf50, 0x00a5_bfa0, 0x00a5_d3a0])
    .family(&ANIMATION)
    .family(&CRT)
    .family(&DISPATCH)
    .family(&engine_core::typed::leaf::LEAVES)
    .translation_calls_plainly(&[0x00a4_7470])
    // 0: version too new; 1: index out of range; 2: null top; 3: failed helper cast;
    // 4: text-key after nonmatching entry + 2 controller iterations (transform -> non-transform -> null, triggers DeleteThis);
    // 5: no text-key match + self-linked controller ownership;
    // 6: empty entries + null initial controller.
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6]), Input::Flag])
    .setup(|e, case| {
        e.map(0x011f_3000, 0x2000);
        e.mem.set_u32(0x011f_3f44, 1);
        super::gamebryo_heap(e);
        setup_counting(e);
        e.register(OBJECT_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(ATEXIT, |_, _| 0u32.into_ret());
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        e.register(ARRAY_ALLOCATE, |e, a| {
            let block = e.mem.alloc(4 * a[0] + 8);
            e.mem.set_u32(block, a[0]);
            (block + 4).into_ret()
        });
        e.register(NAMES_SET_SIZE, |e, a| {
            let arr = a[0];
            let new_cap = a[1];
            let old = e.mem.u32(arr + 4);
            let old_size = u32::from(e.mem.u16(arr + 0xa));
            let new_base = if new_cap == 0 {
                0
            } else {
                let b = e.mem.alloc(new_cap * 4);
                for i in 0..old_size.min(new_cap) {
                    let v = e.mem.u32(old + i * 4);
                    e.mem.set_u32(b + i * 4, v);
                }
                b
            };
            e.mem.set_u32(arr + 4, new_base);
            e.mem.set_u16(arr + 8, new_cap as u16);
            Ret::default()
        });
        e.register(HELPER_DROP_ALL, |_, _| Ret::default());
        e.register(HELPER_DROP_AT, |e, a| {
            let count = u32::from(e.mem.u16(a[0] + 0x14));
            let entries = e.mem.u32(a[0] + 0x10);
            for k in a[1]..count - 1 {
                let next = e.mem.u32(entries + 4 * (k + 1));
                e.mem.set_u32(entries + 4 * k, next);
            }
            e.mem.set_u16(a[0] + 0x14, (count - 1) as u16);
            Ret::default()
        });
        let helper_name = e.mem.alloc(8);
        e.mem.write(helper_name, b"hlp\0");
        let mode = case.word(0);
        let helper_rtti = if mode == 3 {
            0
        } else {
            SEQUENCE_STREAM_HELPER_RTTI
        };
        let helper = rtti_object(e, 0x00ff_7c01, helper_rtti, 1);
        e.mem.set_u32(helper + 8, helper_name);
        let keys = rtti_object(e, 0x00ff_7c02, TEXT_KEY_EXTRA_DATA_RTTI, 1);
        let text_str_1 = e.mem.alloc(8);
        e.mem.write(text_str_1, b"obj1\0");
        let text_1 = rtti_object(e, 0x00ff_7c03, STRING_EXTRA_DATA_RTTI, 1);
        e.mem.set_u32(text_1 + 0xc, text_str_1);
        let text_str_2 = e.mem.alloc(8);
        e.mem.write(text_str_2, b"obj2\0");
        let text_2 = rtti_object(e, 0x00ff_7c06, STRING_EXTRA_DATA_RTTI, 1);
        e.mem.set_u32(text_2 + 0xc, text_str_2);
        let c1 = rtti_object(e, 0x00ff_7c04, TRANSFORM_CONTROLLER_RTTI, 1);
        let c2 = rtti_object(e, 0x00ff_7c05, 0, 1);
        match mode {
            4 => {
                // Nonmatching entry before text-key, then second string entry; 2 controllers ending at null.
                let entries = e.mem.alloc(12);
                e.mem.set_u32(entries, text_1);
                e.mem.set_u32(entries + 4, keys);
                e.mem.set_u32(entries + 8, text_2);
                e.mem.set_u32(helper + 0x10, entries);
                e.mem.set_u16(helper + 0x14, 3);
                e.mem.set_u32(c1 + 0x30, c2);
                e.mem.set_u32(c2 + 0x30, 0);
                e.mem.set_u32(helper + 0xc, c1);
            }
            5 => {
                // No text-key match; self-linked controller exercises controller == next ownership path.
                let entries = e.mem.alloc(4);
                e.mem.set_u32(entries, text_1);
                e.mem.set_u32(helper + 0x10, entries);
                e.mem.set_u16(helper + 0x14, 1);
                e.mem.set_u32(c1 + 4, 2);
                e.mem.set_u32(c1 + 0x30, c1);
                e.mem.set_u32(helper + 0xc, c1);
            }
            6 => {
                // Empty entries and null initial controller.
                e.mem.set_u32(helper + 0x10, 0);
                e.mem.set_u16(helper + 0x14, 0);
                e.mem.set_u32(helper + 0xc, 0);
            }
            _ => {
                let entries = e.mem.alloc(8);
                e.mem.set_u32(entries, keys);
                e.mem.set_u32(entries + 4, text_1);
                e.mem.set_u32(helper + 0x10, entries);
                e.mem.set_u16(helper + 0x14, 2);
                e.mem.set_u32(c1 + 0x30, c2);
                e.mem.set_u32(helper + 0xc, c1);
            }
        }
        let stream = e.mem.alloc(0x230);
        let tops = e.mem.alloc(4);
        let (version, index, top) = match mode {
            0 => (0x0401_0003, 0, helper),
            1 => (0x0401_0002, 1, helper),
            2 => (0x0401_0002, 0, 0),
            _ => (0x0401_0002, 0, helper),
        };
        e.mem.set_u32(stream + 0xd8, version);
        e.mem.set_u32(tops, top);
        e.mem.set_u32(stream + 0x220, tops);
        e.mem.set_u32(stream + 0x228, 1);
        let name = if case.word(1) == 1 {
            let s = e.mem.alloc(8);
            e.mem.write(s, b"seq\0");
            s
        } else {
            0
        };
        vec![stream, index, name]
    })
    .goes_by_address(&[ARRAY_ALLOCATE])
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a4_7f20,
        sequence_native::create_object() -> Ptr
    ))
    .family(&ANIMATION)
    .family(&DISPATCH)
    .goes_by_address(&[OPERATOR_NEW, 0x00a5_bf50, 0x00a5_bfa0, 0x00a5_d3a0])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.map(0x011f_3000, 0x2000);
        e.mem.set_u32(0x011f_3f44, 1);
        super::gamebryo_heap(e);
        let ok = case.word(0) == 1;
        e.register_double(OPERATOR_NEW, move |e, a| {
            if ok {
                e.mem.alloc(a[0]).into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register(OBJECT_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(NAMES_SET_SIZE, |_, _| Ret::default());
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        e.register(ARRAY_ALLOCATE, |e, a| {
            let block = e.mem.alloc(4 * a[0] + 8);
            e.mem.set_u32(block, a[0]);
            (block + 4).into_ret()
        });
        vec![]
    })
    .goes_by_address(&[ARRAY_ALLOCATE])
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}

#[test]
fn sequence_create_from_stream_and_file() {
    Diff::new(entry!(
        0x00a4_7f40,
        sequence_native::create_from_stream(Ptr, u32, Ptr, u32)
    ))
    .goes_by_address(&[0x00a5_bfa0, 0x00a5_d3a0])
    .family(&ANIMATION)
    .family(&CRT)
    .family(&DISPATCH)
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, case| {
        e.map(0x011f_3000, 0x2000);
        super::gamebryo_heap(e);
        setup_counting(e);
        e.register(OBJECT_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(NAMES_SET_SIZE, |_, _| Ret::default());
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        e.register(ARRAY_ALLOCATE, |e, a| {
            let block = e.mem.alloc(4 * a[0] + 8);
            e.mem.set_u32(block, a[0]);
            (block + 4).into_ret()
        });
        e.register(HELPER_DROP_ALL, |_, _| Ret::default());
        let seq = rtti_object(e, 0x00ff_7f01, SEQUENCE_RTTI, 1);
        let helper = rtti_object(e, 0x00ff_7f03, SEQUENCE_STREAM_HELPER_RTTI, 1);
        let old = rtti_object(e, 0x00ff_7f02, 0, 1);
        let result = e.mem.alloc(4);
        e.mem.set_u32(result, old);
        let stream = e.mem.alloc(0x230);
        let tops = e.mem.alloc(4);
        let (version, index, top) = match case.word(0) {
            0 => (0x0401_0002, 0, helper),
            1 => (0x0401_0003, 1, seq),
            2 => (0x0401_0003, 0, 0),
            _ => (0x0401_0003, 0, seq),
        };
        e.mem.set_u32(stream + 0xd8, version);
        e.mem.set_u32(tops, top);
        e.mem.set_u32(stream + 0x220, tops);
        e.mem.set_u32(stream + 0x228, 1);
        let name = if case.word(1) == 1 {
            let s = e.mem.alloc(8);
            e.mem.write(s, b"alt\0");
            s
        } else {
            0
        };
        vec![stream, index, result, name]
    })
    .goes_by_address(&[ARRAY_ALLOCATE])
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a4_8070,
        sequence_native::create_from_file(u32, u32, Ptr, u32)
    ))
    .goes_by_address(&[0x00a5_bfa0, 0x00a5_d3a0])
    .family(&ANIMATION)
    .family(&CRT)
    .family(&DISPATCH)
    .family(&HAVOK)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        super::gamebryo_heap(e);
        setup_counting(e);
        e.register(STREAM_CONSTRUCT, |e, a| {
            e.mem.write(a[0], &[0u8; 0x260]);
            a[0].into_ret()
        });
        e.register(STREAM_DESTRUCT, |_, _| Ret::default());
        let loaded = case.word(0);
        e.register_double(STREAM_LOAD, move |_, _| loaded.into_ret());
        let old = rtti_object(e, 0x00ff_8001, 0, 1);
        let result = e.mem.alloc(4);
        e.mem.set_u32(result, old);
        vec![0x4000, 0, result, 0]
    })
    .goes_by_address(&[0x00a6_3be0, 0x00a6_5300, 0x00a6_6150])
    .run()
    .assert_same();
}
