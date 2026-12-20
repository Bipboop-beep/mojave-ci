//! Differential tests for the remaining `gamebryo-017` object factories, map lookups, pool
//! acquisition, string wrappers, and text-key/stream helpers.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::types::NiTPointerMap;
use engine_typed::animation::{
    bspline_data, bspline_float, bspline_point3, color_interp, geom_morpher_task, kfm_tool,
    morph_data, point3_blend, point3_interp_controller, quat_interpolator, rot_data, sequence_map,
    text_key, tread, ANIMATION,
};
use engine_typed::crt::CRT;

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;

fn setup_alloc(e: &mut Engine, ok: bool) {
    e.register_double(OPERATOR_NEW, move |e, a| {
        if ok {
            let block = e.mem.alloc(a[0]);
            e.mem.write(block, &vec![0xdd; a[0] as usize]);
            block.into_ret()
        } else {
            0u32.into_ret()
        }
    });
}

#[test]
fn morph_data_target_name_and_create_object() {
    Diff::new(entry!(0x00a4_1590, morph_data::target_name(Ptr) -> Ptr))
        .goes_by_address(&[0x00a5_d3a0])
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0x1000, 0x2040])])
        .setup(|_, case| vec![case.word(0)])
        .run()
        .assert_same();

    Diff::new(entry!(0x00a4_15a0, morph_data::create_object() -> Ptr))
        .family(&ANIMATION)
        .goes_by_address(&[OPERATOR_NEW, 0x00a5_d3a0])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            setup_alloc(e, case.word(0) == 1);
            e.register(OBJECT_CONSTRUCT, |_, a| a[0].into_ret());
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn tread_construct_rot_data_and_bspline_data_create_objects() {
    Diff::new(entry!(0x00a4_2f60, tread::construct(Ptr) -> Ptr))
        .goes_by_address(&[0x00a5_d3a0])
        .family(&ANIMATION)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            super::interp_ctor_env(e);
            let init = if case.word(0) == 1 { 9.0f32 } else { -1.5 };
            let this = e.mem.alloc(0x34);
            e.mem.set_f32(this + 0x30, init);
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a4_8110, rot_data::create_object() -> Ptr))
        .family(&ANIMATION)
        .goes_by_address(&[OPERATOR_NEW, 0x00a5_d3a0])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            setup_alloc(e, case.word(0) == 1);
            e.register(OBJECT_CONSTRUCT, |_, a| a[0].into_ret());
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a5_1e10,
        bspline_data::create_object() -> Ptr<bspline_data::NiBSplineData>
    ))
    .family(&ANIMATION)
    .goes_by_address(&[OPERATOR_NEW, 0x00a5_d3a0])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_alloc(e, case.word(0) == 1);
        e.register(OBJECT_CONSTRUCT, |_, a| a[0].into_ret());
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn color_interp_load_binary_and_quat_interp_create_object() {
    Diff::new(entry!(0x00a4_8990, color_interp::load_binary(Ptr, Ptr)))
        .goes_by_address(&[0x00a5_d610, 0x00a5_d3a0])
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.register(0x00a5_d610, |_, _| Ret::default());
            e.register(0x00a6_9800, |_, _| Ret::default());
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
            e.register(0x00ff_8900, |_, _| Ret::default());
            let vt = e.mem.alloc(8);
            e.mem.set_u32(vt + 4, 0x00ff_8900);
            let old = e.mem.alloc(8);
            e.mem.set_u32(old, vt);
            e.mem.set_u32(old + 4, 1);
            let new_obj = e.mem.alloc(8);
            e.mem.set_u32(new_obj, vt);
            let resolved = match case.word(0) {
                0 => old,
                1 => new_obj,
                _ => 0,
            };
            e.register_double(0x00a6_4620, move |_, _| resolved.into_ret());
            let this = e.mem.alloc(0x24);
            e.mem.set_u32(this + 0x1c, old);
            vec![this, 0x9000]
        })
        .goes_by_address(&[0x00a6_9800])
        .goes_by_address(&[0x00a6_4620])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a4_8d70,
        quat_interpolator::create_object() -> u32
    ))
    .family(&ANIMATION)
    .goes_by_address(&[OPERATOR_NEW, 0x00a5_d610, 0x00a5_d3a0])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.map(0x0101_5000, 0x1000);
        e.mem.set_f32(0x0101_5f5c, -f32::MAX);
        e.map(0x011f_4000, 0x1000);
        for (i, w) in [0x3f80_0000u32, 0x1111_1111, 0x2222_2222, 0x3333_3333]
            .into_iter()
            .enumerate()
        {
            e.mem.set_u32(0x011f_4208 + i as u32 * 4, w);
        }
        setup_alloc(e, case.word(0) == 1);
        e.register(OBJECT_CONSTRUCT, |_, a| a[0].into_ret());
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn point3_blend_and_interp_controller_constructors() {
    const WEIGHTS: &[u32] = &[0.25f32.to_bits(), 0x7f80_0001];
    Diff::new(entry!(
        0x00a5_5a10,
        point3_blend::construct(Ptr, u32, f32, u32) -> Ptr
    ))
    .goes_by_address(&[0x00a5_d3a0])
    .family(&ANIMATION)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(WEIGHTS)])
    .setup(|e, case| {
        e.map(0x0101_5000, 0x1000);
        e.mem.set_f32(0x0101_5f5c, -f32::MAX);
        e.map(0x0109_6000, 0x1000);
        e.map(0x011a_9000, 0x1000);
        for i in 0..3u32 {
            e.mem.set_u32(0x011a_9424 + 4 * i, 0x7f7f_ffff);
        }
        e.register(OBJECT_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
        let this = e.mem.alloc(0x40);
        e.mem.set_u8(this + 0x3c, 1);
        vec![this, 4, case.word(0), 2]
    })
    .run()
    .assert_same();

    const BLEND_WEIGHTS: &[u32] = &[0.5f32.to_bits(), 0x7f80_0001];
    Diff::new(entry!(
        0x00a4_eaa0,
        point3_interp_controller::create_blend_interpolator(Ptr, u32, u32, u32, f32, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .goes_by_address(&[OPERATOR_NEW, 0x00a5_d3a0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Flag, Input::Of(BLEND_WEIGHTS)])
    .setup(|e, case| {
        e.map(0x0101_5000, 0x1000);
        e.mem.set_f32(0x0101_5f5c, -f32::MAX);
        e.map(0x0109_6000, 0x1000);
        e.map(0x011a_9000, 0x1000);
        for i in 0..3u32 {
            e.mem.set_u32(0x011a_9424 + 4 * i, 0x7f7f_ffff);
        }
        setup_alloc(e, case.word(0) == 1);
        e.register(OBJECT_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
        vec![0x5555, 1, 2, 3, case.word(1), 5]
    })
    .run()
    .assert_same();
}

#[test]
fn bspline_point3_and_float_constructors_copy_and_create() {
    Diff::new(entry!(
        0x00a5_06c0,
        bspline_point3::construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .goes_by_address(&[0x00a5_d3a0, 0x00a5_d450])
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 0xffff])])
    .setup(|e, case| {
        e.map(0x0109_a000, 0x1000);
        e.map(0x0101_5000, 0x1000);
        e.mem.set_f32(0x0109_ae80, f32::MAX);
        e.mem.set_f32(0x0101_5f5c, -f32::MAX);
        e.register(OBJECT_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(INTERLOCKED_INCREMENT, |e, a| {
            let v = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], v);
            v.into_ret()
        });
        let data = e.mem.alloc(0x10);
        let basis = e.mem.alloc(0x10);
        let this = e.mem.alloc(0x2c);
        vec![this, data, case.word(0), basis]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_09f0,
        bspline_float::construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .goes_by_address(&[0x00a5_d3a0, 0x00a5_d450])
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 0xffff])])
    .setup(|e, case| {
        e.map(0x0109_a000, 0x1000);
        e.map(0x0101_5000, 0x1000);
        e.mem.set_f32(0x0109_ae80, f32::MAX);
        e.mem.set_f32(0x0101_5f5c, -f32::MAX);
        e.register(OBJECT_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(INTERLOCKED_INCREMENT, |e, a| {
            let v = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], v);
            v.into_ret()
        });
        let data = e.mem.alloc(0x10);
        let basis = e.mem.alloc(0x10);
        let this = e.mem.alloc(0x24);
        vec![this, data, case.word(0), basis]
    })
    .run()
    .assert_same();

    const VALUES: &[u32] = &[0x7f80_0001, 2.5f32.to_bits()];
    Diff::new(entry!(
        0x00a5_0aa0,
        bspline_float::copy_members(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(&[0x00a5_d3a0, 0x00a5_d450])
    .family(&ANIMATION)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(VALUES)])
    .setup(|e, case| {
        e.register(0x00a5_d3f0, |_, a| a[0].into_ret());
        e.register(0x00a5_d450, |_, _| Ret::default());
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
        let this = e.mem.alloc(0x24);
        let dest = e.mem.alloc(0x24);
        e.mem.set_u32(this + 0x1c, case.word(0));
        e.mem.set_u32(this + 0x20, 0x1234);
        vec![this, dest, 0x7000]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_0ad0,
        bspline_float::create_object() -> Ptr
    ))
    .family(&ANIMATION)
    .goes_by_address(&[OPERATOR_NEW, 0x00a5_d3a0, 0x00a5_d450])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.map(0x0109_a000, 0x1000);
        e.map(0x0101_5000, 0x1000);
        e.mem.set_f32(0x0109_ae80, f32::MAX);
        e.mem.set_f32(0x0101_5f5c, -f32::MAX);
        setup_alloc(e, case.word(0) == 1);
        e.register(OBJECT_CONSTRUCT, |_, a| a[0].into_ret());
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn pointer_map_get_at_and_byte_map_get_next() {
    const HASH: u32 = 0x00ff_5310;
    const EQUAL: u32 = 0x00ff_5320;

    Diff::new(entry!(
        0x00a5_3c30,
        sequence_map::pointer_map_get_at(Ptr<NiTPointerMap>, u32, Ptr) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[5, 7, 9, 4])])
    .setup(|e, case| {
        e.register(HASH, |_, a| (a[1] % 2).into_ret());
        e.register(EQUAL, |_, a| (a[1] == a[2]).into_ret());
        let vt = e.mem.alloc(12);
        e.mem.set_u32(vt + 4, HASH);
        e.mem.set_u32(vt + 8, EQUAL);
        let table = e.mem.alloc(8);
        let second = e.mem.alloc(12);
        e.mem.set_u32(second + 4, 7);
        e.mem.set_u32(second + 8, 70);
        let first = e.mem.alloc(12);
        e.mem.set_u32(first, second);
        e.mem.set_u32(first + 4, 5);
        e.mem.set_u32(first + 8, 50);
        e.mem.set_u32(table + 4, first);
        let map = e.mem.alloc(0x10);
        e.mem.set_u32(map, vt);
        e.mem.set_u32(map + 4, 2);
        e.mem.set_u32(map + 8, table);
        let out = e.mem.alloc(4);
        e.mem.set_u32(out, 0x1234);
        vec![map, case.word(0), out]
    })
    .run()
    .assert_same();

    let iteration = |e: &mut Engine, case: &engine_core::typed::diff::Case| {
        e.register(HASH, |_, a| (a[1] % 4).into_ret());
        let vt = e.mem.alloc(12);
        e.mem.set_u32(vt + 4, HASH);
        let table = e.mem.alloc(16);
        let make_item = |e: &mut Engine, next: u32, key: u32, val: u8| {
            let item = e.mem.alloc(12);
            e.mem.set_u32(item, next);
            e.mem.set_u32(item + 4, key);
            e.mem.set_u32(item + 8, 0x7654_3200 | u32::from(val));
            item
        };
        let nine = make_item(e, 0, 9, 0x19);
        let five = make_item(e, nine, 5, 0x15);
        let seven = make_item(e, 0, 7, 0x17);
        e.mem.set_u32(table + 4, five);
        e.mem.set_u32(table + 12, seven);
        let map = e.mem.alloc(0x10);
        e.mem.set_u32(map, vt);
        e.mem.set_u32(map + 4, 4);
        e.mem.set_u32(map + 8, table);
        let pos = e.mem.alloc(4);
        let key = e.mem.alloc(4);
        let val = e.mem.alloc(4);
        e.mem.set_u32(val, 0xbade_fade);
        let start = match case.word(0) {
            0 => five,
            1 => nine,
            _ => seven,
        };
        e.mem.set_u32(pos, start);
        vec![map, pos, key, val]
    };
    Diff::new(entry!(
        0x00a5_3c90,
        sequence_map::byte_map_get_next(Ptr<NiTPointerMap>, Ptr, Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(iteration)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b5_7f20,
        engine_typed::misc_arrays::arrays::next_word(u32, u32, u32, u32)
    ))
    .family(&engine_typed::misc_arrays::MISC_ARRAYS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(iteration)
    .run()
    .assert_same();
}

#[test]
fn geom_morpher_task_pool_take_refills_and_pops() {
    Diff::new(entry!(0x00a5_6f90, geom_morpher_task::pool_take() -> u32))
        .goes_by_address(&[0x00a5_d3a0])
        .family(&ANIMATION)
        .family(&CRT)
        .translation_calls_plainly(&[0x00a5_6ce0])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.map(0x011a_9000, 0x1000);
            e.map(0x011f_4000, 0x1000);
            super::gamebryo_heap(e);
            e.register(0x00fd_f05c, |_, _| Ret::default());
            e.register(0x00fd_f100, |_, _| Ret::default());
            e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(OBJECT_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(0x0040_1050, |e, a| {
                let (base, size, count, ctor) = (a[0], a[1], a[2], a[3]);
                for i in 0..count {
                    e.call(ctor, &args![base + i * size]);
                }
                Ret::default()
            });
            e.register(0x00a3_11e0, |e, a| {
                let (set, new_cap) = (a[0], a[1]);
                let old = e.mem.u32(set);
                let used = e.mem.u32(set + 8);
                let new_buf = e.mem.alloc(new_cap.max(1) * 4);
                for i in 0..used.min(new_cap) {
                    let v = e.mem.u32(old + i * 4);
                    e.mem.set_u32(new_buf + i * 4, v);
                }
                e.mem.set_u32(set, new_buf);
                e.mem.set_u32(set + 4, new_cap);
                Ret::default()
            });
            e.mem.set_u32(0x011a_941c, 3);
            if case.word(0) == 1 {
                let entries = e.mem.alloc(12);
                e.mem.set_u32(entries, 0x200);
                e.mem.set_u32(entries + 4, 0x201);
                e.mem.set_u32(entries + 8, 0x202);
                e.mem.set_u32(0x011a_940c, entries);
                e.mem.set_u32(0x011a_9414, 3);
            }
            vec![]
        })
        .goes_by_address(&[0x00a3_11e0])
        .run()
        .assert_same();
}

#[test]
fn kfm_string_wrappers_and_text_key_stream_helpers() {
    Diff::new(entry!(
        0x00a5_74b0,
        kfm_tool::strncpy_wrapper(u32, u32, u32, u32) -> u32
    ))
    .family(&ANIMATION)
    .family(&CRT)
    .inputs(&[Input::Of(&[0, 3])])
    .setup(|e, case| {
        let dst = e.mem.alloc(16);
        let src = e.mem.alloc(8);
        e.mem.write(src, b"hello\0");
        vec![dst, 16, src, case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_74e0,
        kfm_tool::strcat_wrapper(u32, u32, u32) -> u32
    ))
    .family(&ANIMATION)
    .family(&CRT)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let dst = e.mem.alloc(16);
        let src = e.mem.alloc(8);
        e.mem.write(dst, b"ab\0");
        e.mem
            .write(src, if case.word(0) == 1 { b"cd\0" } else { b"\0" });
        vec![dst, 16, src]
    })
    .run()
    .assert_same();

    let stream_read_setup = |e: &mut Engine, case: &engine_core::typed::diff::Case| {
        let obj = e.mem.alloc(0x10);
        e.mem.set_u32(obj + 4, 10);
        e.mem.set_u32(obj + 8, 0x00ff_7580);
        let ret_bytes = case.word(0);
        e.register_double(0x00ff_7580, move |e, a| {
            e.mem.set_u32(a[1], 0x1234_5678);
            ret_bytes.into_ret()
        });
        let dst = e.mem.alloc(4);
        vec![obj, dst]
    };
    Diff::new(entry!(0x00a5_7580, text_key::stream_read_byte(Ptr, u32)))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[1, 4])])
        .setup(stream_read_setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x00a5_75b0, text_key::stream_read_word(Ptr, u32)))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[1, 4])])
        .setup(stream_read_setup)
        .run()
        .assert_same();

    Diff::new(entry!(0x00a5_7870, text_key::release_text(Ptr)))
        .family(&ANIMATION)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.map(0x0109_b000, 0x1000);
            e.mem.set_u32(EMPTY_FIXED_STRING, 0x0900);
            e.register(INTERLOCKED_DECREMENT, |_, _| 1u32.into_ret());
            let this = e.mem.alloc(8);
            e.mem
                .set_u32(this + 4, if case.word(0) == 1 { 0x2008 } else { 0x0900 });
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a5_7890, text_key::assign_text(Ptr, Ptr)))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x0109_b000, 0x1000);
            e.mem.set_u32(EMPTY_FIXED_STRING, 0x0900);
            e.register(INTERLOCKED_INCREMENT, |_, _| 2u32.into_ret());
            e.register(INTERLOCKED_DECREMENT, |_, _| 1u32.into_ret());
            let pick = |w: u32| match w {
                0 => 0x0900,
                1 => 0x2008,
                _ => 0x3008,
            };
            let this = e.mem.alloc(8);
            let source = e.mem.alloc(4);
            e.mem.set_u32(this + 4, pick(case.word(0)));
            e.mem.set_u32(source, pick(case.word(1)));
            vec![this, source]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a5_7930, text_key::save_binary(Ptr, Ptr)))
        .family(&ANIMATION)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let stream = e.mem.alloc(0x260);
            let output = e.mem.alloc(0x10);
            e.mem.set_u32(stream + 0x250, output);
            e.mem.set_u32(output + 4, 8);
            e.mem.set_u32(output + 0xc, 0x00ff_7930);
            let written = if case.word(0) == 1 { 4u32 } else { 0 };
            e.register_double(0x00ff_7930, move |_, _| written.into_ret());
            e.register(0x00a6_41f0, |_, _| Ret::default());
            let this = e.mem.alloc(8);
            e.mem.set_f32(this, 1.25);
            e.mem.set_u32(this + 4, 0x2008);
            vec![this, stream]
        })
        .goes_by_address(&[0x00a6_41f0])
        .run()
        .assert_same();
}
