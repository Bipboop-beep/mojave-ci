//! Differential fixtures for Havok sweep record helpers.
use engine as _;
mod support_102_appending_a_point_fills_the_three_arrays_callback {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sweep_record_helpers::support_102_appending_a_point_fills_the_three_arrays_callback;
    use engine_typed::havok::HAVOK;
    const HALF: u32 = 0x0101_6248;

    const ONES: u32 = 0x010e_c7f0;

    const RANDOM_SCALE: u32 = 0x0102_29b8;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const THREE: u32 = 0x0101_7718;

    const TINY: u32 = 0x010c_9300;

    const ZERO: u32 = 0x0101_1d78;

    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    type Vec4 = [f32; 4];

    fn search(e: &mut Engine, count: u32) -> u32 {
        let this = e.mem.alloc(0x80);
        let first = e.mem.alloc(0x100);
        let second = e.mem.alloc(0x100);
        let difference = e.mem.alloc(0x100);
        e.mem.set_u32(this + 0x60, first);
        e.mem.set_u32(this + 0x64, second);
        e.mem.set_u32(this + 0x68, difference);
        e.mem.set_u32(this + 0x6c, count);
        e.mem.set_f32(this + 0x50, 0.1);
        e.mem.set_f32(this + 0x40, 0.5);
        this
    }

    const SUPPORT_OF_DIFFERENCE: u32 = 0x00df_9b50;

    fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    #[test]
    fn appending_a_point_fills_the_three_arrays() {
        Diff::new(entry!(0x00df_9c40, support_102_appending_a_point_fills_the_three_arrays_callback::appending_a_point_fills_the_three_arrays(Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(HALF, 0.5f32);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_f32(ONES + 4 * lane, 1.0);
        }
        e.set_global(RANDOM_SCALE, 1.0f64 / 2147483648.0);
        e.set_global(TINY, 1.0f64 / 8388608.0);

        let this = search(e, 1);
        let vecs = e.mem.alloc(0x30);
        store_vec(e, vecs, [1.0, 2.0, 3.0, 4.0]);
        store_vec(e, vecs + 0x10, [5.0, 6.0, 7.0, 8.0]);
        store_vec(e, vecs + 0x20, [9.0, 10.0, 11.0, 12.0 + case.word(0) as f32 * 0.25]);
args![this, vecs].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_better_of_two_directions_is_kept() {
        Diff::new(entry!(0x00df_9ef0, support_102_appending_a_point_fills_the_three_arrays_callback::the_better_of_two_directions_is_kept(Ptr, Ptr, Ptr, Ptr, Ptr))).goes_by_address(&[0x00df_9b50]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(HALF, 0.5f32);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_f32(ONES + 4 * lane, 1.0);
        }
        e.set_global(RANDOM_SCALE, 1.0f64 / 2147483648.0);
        e.set_global(TINY, 1.0f64 / 8388608.0);

        let this = search(e, 0);

        e.register_double(SUPPORT_OF_DIFFERENCE, |e, a| {
            let direction = load_vec(e, a[1]);
            store_vec(e, a[2], direction);
            Ret::default()
        });
        let reference = e.mem.alloc(16);
        store_vec(e, reference, [0.0; 4]);
        let direction = e.mem.alloc(16);
        store_vec(e, direction, [0.0, 0.0, 2.0 + case.word(0) as f32 * 0.25, 0.0]);
        let record = e.mem.alloc(0x40);
        let best = e.mem.alloc(4);
args![this, direction, reference, record, best].to_vec()
}).run().assert_same();
    }
}
mod support_102_finish_job_by_kind_job_results {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sweep_record_helpers::support_102_finish_job_by_kind_job_results;
    #[test]
    fn finish_job_by_kind() {
        Diff::new(entry!(0x00df_9920, support_102_finish_job_by_kind_job_results::finish_job_by_kind(u32, u32, Ptr, Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let job = e.mem.alloc(0x70);
                let counter = e.mem.alloc(4);
                e.mem.set_u32(counter, 1+case.word(0));
                e.mem.set_u32(job + 0x14, counter);
                let out = e.mem.alloc(0x60);
                e.register_double(0x00df_9840, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00df_7d00, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![0u32, 0u32, job, out].to_vec()
            })
            .goes_by_address(&[0x00df_9840]).run()
            .assert_same();
    }
}
mod support_102_wrap_job_array_job_results {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sweep_record_helpers::support_102_wrap_job_array_job_results;
    #[test]
    fn wrap_job_array() {
        Diff::new(entry!(0x00df_8800, support_102_wrap_job_array_job_results::wrap_job_array(u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                let stream = e.mem.alloc(32);
                e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
                let router = e.mem.alloc(0x20);
                e.register_double(0x00c8_5750, move |_, _| router.into_ret());
                let job = e.mem.alloc(0x80);
                e.mem.set_u32(job + 0x50, 0x9000);
                e.mem.set_u32(job + 0x54, 0xaa);
                e.mem.set_u32(job + 0x58, 0xbb);
                e.mem.set_u32(job + 0x5c, 6);
                e.register_double(0x00d9_df50, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00d9_dab0, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00d0_4e80, |_, _| Ret {
                    eax: 0x1234,
                    ..Ret::default()
                });

                args![0x4000u32+4*case.word(0), job].to_vec()
            })
            .goes_by_address(&[0x00d9_df50,0x00d9_dab0,0x00d0_4e80,0x00c8_5750]).run()
            .assert_same();
    }
}
mod support_102_more_than_four_points_end_the_round_with_status_three_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sweep_record_helpers::support_102_more_than_four_points_end_the_round_with_status_three_link;
    use engine_typed::havok::HAVOK;
    const HALF: u32 = 0x0101_6248;

    const ONES: u32 = 0x010e_c7f0;

    const RANDOM_SCALE: u32 = 0x0102_29b8;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const THREE: u32 = 0x0101_7718;

    const TINY: u32 = 0x010c_9300;

    const ZERO: u32 = 0x0101_1d78;

    fn search(e: &mut Engine, count: u32) -> u32 {
        let this = e.mem.alloc(0x80);
        let first = e.mem.alloc(0x100);
        let second = e.mem.alloc(0x100);
        let difference = e.mem.alloc(0x100);
        e.mem.set_u32(this + 0x60, first);
        e.mem.set_u32(this + 0x64, second);
        e.mem.set_u32(this + 0x68, difference);
        e.mem.set_u32(this + 0x6c, count);
        e.mem.set_f32(this + 0x50, 0.1);
        e.mem.set_f32(this + 0x40, 0.5);
        this
    }

    #[test]
    fn more_than_four_points_end_the_round_with_status_three() {
        Diff::new(entry!(0x00df_9fe0, support_102_more_than_four_points_end_the_round_with_status_three_link::more_than_four_points_end_the_round_with_status_three(Ptr, Ptr, Ptr) -> bool)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(HALF, 0.5f32);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_f32(ONES + 4 * lane, 1.0);
        }
        e.set_global(RANDOM_SCALE, 1.0f64 / 2147483648.0);
        e.set_global(TINY, 1.0f64 / 8388608.0);

        let this = search(e, 5);
        let out = e.mem.alloc(0x30);
        let status = e.mem.alloc(4);
        e.mem.set_u32(status, 9+case.word(0));
args![this, out, status].to_vec()
}).run().assert_same();
    }
}
mod support_102_fill_copies_the_columns_to_their_slots_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sweep_record_helpers::support_102_fill_copies_the_columns_to_their_slots_object;
    const SET_UP_AFTER_FILL: u32 = 0x00e2_d440;

    #[test]
    fn fill_copies_the_columns_to_their_slots() {
        Diff::new(entry!(0x00df_af80, support_102_fill_copies_the_columns_to_their_slots_object::fill_copies_the_columns_to_their_slots(Ptr, Ptr, Ptr, Ptr)))

            .goes_by_address(&[0x00e2_d440]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let record = e.mem.alloc(0x120);
                for offset in (0..0x120).step_by(4) {
                    e.mem.set_u32(record + offset, 0xdead_beef-case.word(0));
                }
                let matrices: Vec<u32> = (0..3u32)
                    .map(|m| {
                        let at = e.mem.alloc(0x40);
                        for offset in (0..0x40).step_by(4) {
                            e.mem.set_u32(at + offset, 0x1000 * (m + 1) + offset);
                        }
                        at
                    })
                    .collect();
                e.register_double(SET_UP_AFTER_FILL, move |e, a| {
                    e.mem.set_u32(a[0] + 0xc, 0x77);
                    Ret::default()
                });

                args![record, matrices[0], matrices[1], matrices[2]].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_102_copies_the_job_and_splits_it_query {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sweep_record_helpers::support_102_copies_the_job_and_splits_it_query;
    use engine_typed::havok::HAVOK;
    const SPLIT_CASES_00DF7BE0: [SplitCase; 5] = [
        (0x34, 0x3c, 0x38, 0x30),
        (0x24, 0x2c, 0x28, 0x20),
        (0x30, 0x38, 0x34, 0x10),
        (0x30, 0x38, 0x34, 0x40),
        (0x20, 0x28, 0x24, 0x30),
    ];

    type SplitCase = (u32, u32, u32, u32);

    #[test]
    fn copies_the_job_and_splits_it() {
        Diff::new(entry!(0x00df_7ad0, support_102_copies_the_job_and_splits_it_query::copies_the_job_and_splits_it(u32, u32, Ptr, Ptr) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let job = e.mem.alloc(0x80);
        let split = e.mem.alloc(0x80);
        for (kind, (count, total, items, _size)) in SPLIT_CASES_00DF7BE0.iter().enumerate() {
            for offset in (0..0x80u32).step_by(4) {
                e.mem.set_u32(job + offset, 0x100 + offset);
            }
            e.mem.set_u8(job, kind as u8);
            e.mem.set_u32(job + count, 3);
            e.mem.set_u32(job + total, 10);
            e.mem.set_u32(job + items, 0x1000+4*case.word(0));

            e.mem.set_u32(job + total, 3);

            e.mem.set_u32(job + total, 0xffff_fff0);

        }
        e.mem.set_u8(job, 5);
args![0u32, 0u32, job, split].to_vec()
}).run().assert_same();
    }
}
mod support_102_null_record_returns_the_float_only_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sweep_record_helpers::support_102_null_record_returns_the_float_only_scene;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const FLAG_SLOT_DOUBLE: u32 = 0x0900_0021;

    struct Fixture {
        this: u32,
        node: u32,
        _previous: u32,
        _holder: u32,
        _target: u32,
        _flag: u32,
        _log: Log,
    }

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    const TABLE_DOUBLE: u32 = 0x0900_0031;

    #[test]
    fn null_record_returns_the_float_only() {
        Diff::new(entry!(0x00df_7230, support_102_null_record_returns_the_float_only_scene::null_record_returns_the_float_only(Ptr, Ptr) -> f32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let this = e.mem.alloc(0x40);
        let target = e.mem.alloc(0x10);
        e.mem.set_f32(target + 4, 1.5 + case.word(0) as f32 * 0.25);
        let record = e.mem.alloc(0x20);
        e.mem.set_u32(record + 0xc, 3);
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, record);
        let previous = e.mem.alloc(8);
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable + 4, FLAG_SLOT_DOUBLE);
        let holder_base = e.mem.alloc(0x20);
        e.mem.set_u32(holder_base + 8, vtable);
        let flag = e.mem.alloc(4);
        let flag_log = Rc::clone(&log);
        e.register_double(FLAG_SLOT_DOUBLE, move |e, a| {
            let mut words = vec![0xf1a9];
            words.extend_from_slice(a);
            words.push(e.mem.u32(a[1]));
            flag_log.borrow_mut().push(words);
            Ret {
                eax: flag,
                ..Ret::default()
            }
        });
        let table = e.mem.alloc(0x1000);
        e.mem.set_u32(this + 0x10, holder_base);
        e.mem.set_u32(this + 0x14, target);
        e.mem.set_u32(this + 0x18, previous);
        e.mem.set_u32(this + 0x1c, 1);
        e.mem.set_u32(this + 0x20, table);
        e.mem.set_u8(table + ((1 + 0xd) << 5) + 3, 2);
        let table_log = Rc::clone(&log);
        e.register_double(TABLE_DOUBLE, move |_, a| {
            let mut words = vec![0x7ab1];
            words.extend_from_slice(a);
            table_log.borrow_mut().push(words);
            Ret::default()
        });
        e.mem.set_u32(table + 0x9ac + 2 * 0x14, TABLE_DOUBLE);
        let f = Fixture{this,
            node,
            _previous: previous,
            _holder: holder_base + 8,
            _target: target,
            _flag: flag,
            _log: log,
        };
        e.mem.set_u32(f.node, 0);
args![f.this, f.node].to_vec()
}).run().assert_same();
    }
}
mod support_102_the_handler_gets_the_records_and_both_result_sets_are_copied_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sweep_record_helpers::support_102_the_handler_gets_the_records_and_both_result_sets_are_copied_scene;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    type CallLog = Rc<RefCell<Vec<Vec<u32>>>>;

    const HANDLER: u32 = 0x0a00_0200;

    struct Rig<'a> {
        e: &'a mut Engine,
        a1: u32,
        a2: u32,
        list: u32,
        _dispatcher: u32,
        bodies: [u32; 2],
        _log: CallLog,
    }

    fn record(r: &mut Rig, index: u32, output: u32, second_output: u32) {
        let at = r.list + 0x40 * index;
        for (lane, value) in [0.0f32, 0.0, 0.0, 0.0].iter().enumerate() {
            r.e.mem.set_f32(at + 4 * lane as u32, *value);
        }
        for (lane, value) in [3.0f32, 4.0, 12.0, 0.0].iter().enumerate() {
            r.e.mem.set_f32(at + 0x10 + 4 * lane as u32, *value);
        }
        r.e.mem.set_u32(at + 0x20, r.bodies[0]);
        r.e.mem.set_u32(at + 0x24, r.bodies[1]);
        r.e.mem.set_u32(at + 0x28, output);
        r.e.mem.set_u32(at + 0x2c, 9);
        r.e.mem.set_u32(at + 0x30, 0xdead_beef);
        r.e.mem.set_u32(at + 0x34, second_output);
        r.e.mem.set_u32(at + 0x38, 11);
        r.e.mem.set_u32(at + 0x3c, 0xdead_beef);
    }

    #[test]
    fn the_handler_gets_the_records_and_both_result_sets_are_copied() {
        Diff::new(entry!(0x00df_7760, support_102_the_handler_gets_the_records_and_both_result_sets_are_copied_scene::the_handler_gets_the_records_and_both_result_sets_are_copied(Ptr, Ptr, Ptr, i32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        let first: u16 = 2;
let second: u16 =  1;


        let a1 = e.mem.alloc(0x40);
        let a2 = e.mem.alloc(0x20);
        let dispatcher = e.mem.alloc(0x1000);
        let shape_a = e.mem.alloc(0x20);
        let shape_b = e.mem.alloc(0x20);
        let body_a = e.mem.alloc(0x10);
        let body_b = e.mem.alloc(0x10);
        let list = e.mem.alloc(0x40 * 3);
        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(0x0104_da48, 0x3f80_0000);
        e.mem.set_u32(0x0104_da4c, 0x7f80_0001);
        for (lane, value) in [1.0f32, 2.0, 3.0 + case.word(0) as f32 * 0.25, 0.0].iter().enumerate() {
            e.mem.set_f32(a1 + 0x20 + 4 * lane as u32, *value);
        }
        e.mem.set_u32(a2, dispatcher);
        e.mem.set_u32(a2 + 0xc, 0xcafe);
        e.mem.set_u32(body_a, shape_a);
        e.mem.set_u32(body_b, shape_b);
        e.mem.set_u32(shape_a + 0xc, 1);
        e.mem.set_u32(shape_b + 0xc, 2);
        e.mem.set_u8(dispatcher + ((1 + 0xd) << 5) + 2, 1);
        e.mem.set_u32(dispatcher + 0x9ac + 20, HANDLER);
        let log: CallLog = Rc::default();
        {
            let log = log.clone();
            e.register_double(HANDLER, move |e, a| {
                let mut words = a.to_vec();
                for offset in [0u32, 4, 8, 0xc, 0x10, 0x14, 0x18] {
                    words.push(e.mem.u32(a[3] + offset));
                }
                for offset in [0u32, 8, 0xc, 0x50, 0x54, 0x58, 0x5c, 0x60, 0x64, 0x68] {
                    words.push(e.mem.u32(a[2] + offset));
                }
                log.borrow_mut().push(words);
                let low = e.mem.u32(a[3] + 0xc);
                for r in 0..u32::from(first) {
                    for k in 0..0x1cu32 {
                        e.mem
                            .set_u32(low + r * 0x70 + 4 * k, 0x1000 + k + (r << 16));
                    }
                }
                e.mem.set_u8(a[3] + 0x14, first as u8);
                if a[4] != 0 {
                    let high = e.mem.u32(a[4] + 0xc);
                    for r in 0..u32::from(second) {
                        for k in 0..0x1cu32 {
                            e.mem
                                .set_u32(high + r * 0x70 + 4 * k, 0x2000 + k + (r << 16));
                        }
                    }
                    e.mem.set_u8(a[4] + 0x14, second as u8);
                }
                Ret::default()
            });
        }
        let mut r = Rig { e, a1,
            a2,
            list,
            _dispatcher: dispatcher,
            bodies: [body_a, body_b],
            _log: log,
        };
        let first = r.e.mem.alloc(0x400);
        let second = r.e.mem.alloc(0x400);
        record(&mut r, 0, first, second);
args![r.a1, r.a2, r.list, 1i32].to_vec()
}).run().assert_same();
    }
}
mod support_102_the_handler_gets_the_two_records_and_the_results_are_copied_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sweep_record_helpers::support_102_the_handler_gets_the_two_records_and_the_results_are_copied_scene;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const INTERLOCKED_EXCHANGE_ADD: u32 = 0x00fd_f1ec;

    const HANDLER: u32 = 0x0a00_0100;

    type HandlerLog = Rc<RefCell<Vec<Vec<u32>>>>;

    struct Rig<'a> {
        e: &'a mut Engine,
        a1: u32,
        a2: u32,
        list: u32,
        _dispatcher: u32,
        bodies: [u32; 2],
        _log: HandlerLog,
    }

    fn record(r: &mut Rig, index: u32, output: u32, word: u32, counter: u32) {
        let at = r.list + 0x20 * index;
        r.e.mem.set_u32(at, r.bodies[0]);
        r.e.mem.set_u32(at + 4, r.bodies[1]);
        r.e.mem.set_u32(at + 8, output);
        r.e.mem.set_u32(at + 0xc, word);
        r.e.mem.set_u32(at + 0x10, 0xdead_beef);
        r.e.mem.set_u32(at + 0x14, counter);
    }

    #[test]
    fn the_handler_gets_the_two_records_and_the_results_are_copied() {
        Diff::new(entry!(0x00df_6e00, support_102_the_handler_gets_the_two_records_and_the_results_are_copied_scene::the_handler_gets_the_two_records_and_the_results_are_copied(Ptr, Ptr, Ptr, i32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        let results: u16 = 2;


        let a1 = e.mem.alloc(0x40);
        let a2 = e.mem.alloc(0x20);
        let dispatcher = e.mem.alloc(0x1000);
        let shape_a = e.mem.alloc(0x20);
        let shape_b = e.mem.alloc(0x20);
        let body_a = e.mem.alloc(0x10);
        let body_b = e.mem.alloc(0x10);
        let list = e.mem.alloc(0x20 * 3);
        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(0x0104_da48, 0x7f80_0001);
        e.mem.set_f32(a1 + 0x20, 6.5 + case.word(0) as f32 * 0.25);
        e.mem.set_u32(a2, dispatcher);
        e.mem.set_u32(a2 + 0xc, 0xcafe);
        e.mem.set_u32(body_a, shape_a);
        e.mem.set_u32(body_b, shape_b);
        e.mem.set_u32(shape_a + 0xc, 1);
        e.mem.set_u32(shape_b + 0xc, 2);
        e.mem.set_u8(dispatcher + ((1 + 0xd) << 5) + 2, 1);
        e.mem.set_u32(dispatcher + 0x9a8 + 20, HANDLER);
        e.register_double(INTERLOCKED_EXCHANGE_ADD, |e, a| {
            let old = e.mem.u32(a[0]);
            e.mem.set_u32(a[0], old.wrapping_add(a[1]));
            Ret {
                eax: old,
                ..Ret::default()
            }
        });
        let log: HandlerLog = Rc::default();
        {
            let log = log.clone();
            e.register_double(HANDLER, move |e, a| {
                let mut words = a.to_vec();
                for offset in [0u32, 4, 8, 0xc, 0x10, 0x14] {
                    words.push(e.mem.u32(a[3] + offset));
                }
                for offset in [0u32, 8, 0xc] {
                    words.push(e.mem.u32(a[2] + offset));
                }
                log.borrow_mut().push(words);
                let buffer = e.mem.u32(a[3] + 8);
                for r in 0..u32::from(results) {
                    for k in 0..0x1cu32 {
                        e.mem
                            .set_u32(buffer + r * 0x70 + 4 * k, 0x1000 + k + (r << 16));
                    }
                }
                e.mem.set_u8(a[3] + 0x14, results as u8);
                e.mem.set_u8(a[3] + 0x15, (results >> 8) as u8);
                Ret::default()
            });
        }
        let mut r = Rig { e, a1,
            a2,
            list,
            _dispatcher: dispatcher,
            bodies: [body_a, body_b],
            _log: log,
        };
        let output = r.e.mem.alloc(0x400);
        record(&mut r, 0, output, 7, 0);
args![r.a1, r.a2, r.list, 1i32].to_vec()
}).run().assert_same();
    }
}
mod support_102_the_completion_adds_one_and_releases_the_semaphore_group_257_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sweep_record_helpers::support_102_the_completion_adds_one_and_releases_the_semaphore_group_257_sdk;
    use engine_typed::havok::HAVOK;
    const HALF: u32 = 0x0101_6248;

    const ONES: u32 = 0x010e_c7f0;

    const RANDOM_SCALE: u32 = 0x0102_29b8;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const THREE: u32 = 0x0101_7718;

    const TINY: u32 = 0x010c_9300;

    const ZERO: u32 = 0x0101_1d78;

    const TRIANGLE_WEIGHTS: u32 = 0x00cd_7530;

    type Vec4 = [f32; 4];

    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    fn source_block(e: &mut Engine, kind: u8, step: u32, data: u32, count: u32) -> u32 {
        let source = e.mem.alloc(0x80);
        for word in 0..32u32 {
            e.mem.set_u32(source + 4 * word, 0x1000 + word);
        }
        e.mem.set_u8(source, kind);
        e.mem.set_u32(source + 0x20, step);
        e.mem.set_u32(source + 0x24, data);
        e.mem.set_u32(source + 0x28, count);
        e.mem.set_u32(source + 0x30, 0xabcd);
        source
    }

    fn face_with_vertices(e: &mut Engine, vertices: [Vec4; 3]) -> u32 {
        let face = e.mem.alloc(0x50);
        for (k, v) in vertices.into_iter().enumerate() {
            let record = e.mem.alloc(0x40);
            store_vec(e, record, v);
            store_vec(e, record + 0x10, [k as f32 + 1.0, 0.0, 0.0, 0.0]);
            store_vec(e, record + 0x20, [0.0, k as f32 + 1.0, 0.0, 0.0]);
            e.mem.set_u32(face + 0x10 * (k as u32 + 1), record);
        }
        store_vec(e, face, [0.0, 0.0, 1.0, 0.0]);
        e.mem.set_f32(face + 0x40, 2.0);
        face
    }

    fn search(e: &mut Engine, count: u32) -> u32 {
        let this = e.mem.alloc(0x80);
        let first = e.mem.alloc(0x100);
        let second = e.mem.alloc(0x100);
        let difference = e.mem.alloc(0x100);
        e.mem.set_u32(this + 0x60, first);
        e.mem.set_u32(this + 0x64, second);
        e.mem.set_u32(this + 0x68, difference);
        e.mem.set_u32(this + 0x6c, count);
        e.mem.set_f32(this + 0x50, 0.1);
        e.mem.set_f32(this + 0x40, 0.5);
        this
    }

    #[test]
    fn splits_a_kind_zero_job_by_eighty_byte_entries() {
        Diff::new(entry!(0x00df_9880, support_102_the_completion_adds_one_and_releases_the_semaphore_group_257_sdk::splits_a_kind_zero_job_by_eighty_byte_entries(u32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let source = source_block(e, 0, 3, 0x10000, 10+case.word(0));
        let target = e.mem.alloc(0x80);
args![0u32, 0u32, source, target].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_closest_face_is_found_without_walking() {
        Diff::new(entry!(0x00df_9d90, support_102_the_completion_adds_one_and_releases_the_semaphore_group_257_sdk::the_closest_face_is_found_without_walking(Ptr, Ptr, Ptr, Ptr))).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(HALF, 0.5f32);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            e.mem.set_f32(ONES + 4 * lane, 1.0);
        }
        e.set_global(RANDOM_SCALE, 1.0f64 / 2147483648.0);
        e.set_global(TINY, 1.0f64 / 8388608.0);

        let this = search(e, 0);
        let face = face_with_vertices(
            e,
            [
                [1.0, 0.0, 2.0 + case.word(0) as f32 * 0.25, 0.0],
                [0.0, 1.0, 2.0, 0.0],
                [-1.0, -1.0, 2.0, 0.0],
            ],
        );
        e.register_double(TRIANGLE_WEIGHTS, |e, a| {
            e.mem.set_f32(a[4], 0.5);
            e.mem.set_f32(a[4] + 4, 0.25);
            e.mem.set_f32(a[4] + 8, 0.25);
            Ret::default()
        });
        let out = e.mem.alloc(0x30);
args![this, 0u32, face, out].to_vec()
}).goes_by_address(&[0x00cd_7530])
.run().assert_same();
    }
}
mod support_102_runs_the_sweep_between_two_records_and_asks_for_the_next_job_traversal {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sweep_record_helpers::support_102_runs_the_sweep_between_two_records_and_asks_for_the_next_job_traversal;
    fn job_00df79d0(e: &mut Engine, floats: (u32, u32)) -> u32 {
        let job = e.mem.alloc(0x100);
        for n in 0..16u32 {
            e.mem.set_u32(job + 0x20 + 4 * n, 0x100 + n);
        }
        e.mem.set_u32(job + 0x38, floats.0);
        e.mem.set_u32(job + 0x3c, floats.1);
        job
    }

    #[test]
    fn runs_the_sweep_between_two_records_and_asks_for_the_next_job() {
        Diff::new(
            entry!(0x00df_79d0, support_102_runs_the_sweep_between_two_records_and_asks_for_the_next_job_traversal::runs_the_sweep_between_two_records_and_asks_for_the_next_job(Ptr, Ptr) -> u32),
        )

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0126_8000, 0x1000);
                e.set_global(0x0126_835c, 3u32);
                let stream = e.mem.alloc(0x20);
                let records = e.mem.alloc(0x40);
                e.mem.set_u32(stream + 4, records);
                e.mem.set_u32(stream + 0xc, records);
                e.register_double(0x00fd_f044, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });
                e.register(0x00d0_4e80, |_, _| Ret {
                    eax: 7,
                    ..Ret::default()
                });

                let (_stream, _records) = (stream, records);
                e.map(0x0104_d000, 0x1000);
                let job = job_00df79d0(e, (0, 0));

                let first = e.mem.alloc(0x20);
                let second = e.mem.alloc(0x20);
                e.mem.set_u32(job + 0x18, first);
                e.mem.set_u32(job + 0x34, second);
                args![0x1234u32+4*case.word(0), job].to_vec()
            })
            .goes_by_address(&[0x00df_7760,0x00d0_4e80]).run()
            .assert_same();
    }

    #[test]
    fn with_a_selector_calls_with_twelve_words() {
        Diff::new(
            entry!(0x00df_7c00, support_102_runs_the_sweep_between_two_records_and_asks_for_the_next_job_traversal::with_a_selector_calls_with_twelve_words(Ptr, Ptr) -> u32),
        )

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0126_8000, 0x1000);
                e.set_global(0x0126_835c, 3u32);
                let stream = e.mem.alloc(0x20);
                let records = e.mem.alloc(0x40);
                e.mem.set_u32(stream + 4, records);
                e.mem.set_u32(stream + 0xc, records);
                e.register_double(0x00fd_f044, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });
                e.register(0x00d0_4e80, |_, _| Ret {
                    eax: 7,
                    ..Ret::default()
                });

                let (_stream, _records) = (stream, records);
                e.register(0x00e2_9cd0, |_, _| Ret::default());
                e.register(0x00e2_a010, |_, _| Ret::default());
                let job = job_00df79d0(e, (0x3f80_0000, 0x7fa0_0001));
                e.mem.set_u32(job + 0x48, 0x99);
                e.mem.set_u32(job + 0x50, 0x98);
                args![0x1234u32+4*case.word(0), job].to_vec()
            })
            .goes_by_address(&[0x00d0_4e80]).goes_by_address(&[0x00e2_9cd0])
            .run()
            .assert_same();
    }

    #[test]
    fn stores_the_helpers_first_output_where_the_job_says() {
        Diff::new(
            entry!(0x00df_7d60, support_102_runs_the_sweep_between_two_records_and_asks_for_the_next_job_traversal::stores_the_helpers_first_output_where_the_job_says(Ptr, Ptr) -> u32),
        )

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0126_8000, 0x1000);
                e.set_global(0x0126_835c, 3u32);
                let stream = e.mem.alloc(0x20);
                let records = e.mem.alloc(0x40);
                e.mem.set_u32(stream + 4, records);
                e.mem.set_u32(stream + 0xc, records);
                e.register_double(0x00fd_f044, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });
                e.register(0x00d0_4e80, |_, _| Ret {
                    eax: 7,
                    ..Ret::default()
                });

                let (_stream, _records) = (stream, records);
                let job = job_00df79d0(e, (0x38, 0x3c));
                let target = e.mem.alloc(8);
                e.mem.set_u32(job + 0x2c, target);

                e.register_double(0x00d9_d880, |e, a| {
                    e.mem.set_u32(a[6], 0xcafe);
                    Ret::default()
                });

                args![0x1234u32+4*case.word(0), job].to_vec()
            })
            .goes_by_address(&[0x00d0_4e80]).goes_by_address(&[0x00d9_d880])
            .run()
            .assert_same();
    }
}
mod support_102_wraps_the_worker_call_in_timer_records_traversal {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sweep_record_helpers::support_102_wraps_the_worker_call_in_timer_records_traversal;
    use std::cell::RefCell;
    use std::rc::Rc;
    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    #[test]
    fn wraps_the_worker_call_in_timer_records() {
        Diff::new(
            entry!(0x00df_6f80, support_102_wraps_the_worker_call_in_timer_records_traversal::wraps_the_worker_call_in_timer_records(u32, u32) -> u32),
        )

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let records = 0u32;

                e.map(0x0126_8000, 0x1000);
                e.set_global(PROFILE_SLOT, 3u32);
                let stream = e.mem.alloc(0x20);
                let area = e.mem.alloc(12 * records.max(1));
                e.mem.set_u32(stream + 4, area);
                e.mem.set_u32(stream + 0xc, area + 12 * records);
                e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                    eax: stream,
                    ..Ret::default()
                });
                let (_stream, _area) = (stream, area);
                let job = e.mem.alloc(0x40);
                e.mem.set_u32(job + 0x18, 0x11);
                e.mem.set_u32(job + 0x28, 0x22);
                e.mem.set_u32(job + 0x2c, 0x33);
                let seen = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&seen);
                e.register_double(0x00df_6e00, move |_, a| {
                    log.borrow_mut().push(a.to_vec());
                    Ret::default()
                });
                e.register_double(0x00d0_4e80, |_, a| Ret {
                    eax: a[0] + 1,
                    ..Ret::default()
                });
                args![0x4000u32+4*case.word(0), job].to_vec()
            })
            .goes_by_address(&[0x00df_6e00,0x00d0_4e80]).run()
            .assert_same();
    }
}
mod support_102_the_support_point_of_the_difference_uses_both_shapes_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::sweep_record_helpers::support_102_the_support_point_of_the_difference_uses_both_shapes_vector;
    use engine_typed::havok::HAVOK;
    const HALF: u32 = 0x0101_6248;

    const ONES: u32 = 0x010e_c7f0;

    const RANDOM_SCALE: u32 = 0x0102_29b8;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const THREE: u32 = 0x0101_7718;

    const TINY: u32 = 0x010c_9300;

    type Vec4 = [f32; 4];

    const ZERO: u32 = 0x0101_1d78;

    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    fn shapes(e: &mut Engine, this: u32, support_a: Vec4, support_b: Vec4) {
        let table_a = e.mem.alloc(0x40);
        let table_b = e.mem.alloc(0x40);
        let shape_a = e.mem.alloc(8);
        let shape_b = e.mem.alloc(8);
        e.mem.set_u32(shape_a, table_a);
        e.mem.set_u32(shape_b, table_b);
        e.mem.set_u32(this + 0x54, shape_a);
        e.mem.set_u32(this + 0x58, shape_b);
        let slot_a = 0x00d0_0000;
        let slot_b = 0x00d0_0010;
        e.mem.set_u32(table_a + 0x38, slot_a);
        e.mem.set_u32(table_b + 0x38, slot_b);
        e.register_double(slot_a, move |e, a| {
            store_vec(e, a[2], support_a);
            Ret::default()
        });
        e.register_double(slot_b, move |e, a| {
            store_vec(e, a[2], support_b);
            Ret::default()
        });
    }

    #[test]
    fn the_support_point_of_the_difference_uses_both_shapes() {
        Diff::new(entry!(0x00df_9b50, support_102_the_support_point_of_the_difference_uses_both_shapes_vector::the_support_point_of_the_difference_uses_both_shapes(Ptr, Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(ZERO, 0.0f32);
                e.set_global(THREE, 3.0f32);
                e.set_global(HALF, 0.5f32);
                for lane in 0..4 {
                    e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
                    e.mem.set_f32(ONES + 4 * lane, 1.0);
                }
                e.set_global(RANDOM_SCALE, 1.0f64 / 2147483648.0);
                e.set_global(TINY, 1.0f64 / 8388608.0);

                let this = e.mem.alloc(0x80);

                store_vec(e, this, [1.0, 0.0, 0.0, 0.0]);
                store_vec(e, this + 0x10, [0.0, 1.0, 0.0, 0.0]);
                store_vec(e, this + 0x20, [0.0, 0.0, 1.0, 0.0]);
                store_vec(e, this + 0x30, [10.0, 0.0, 0.0, 1.0]);
                shapes(e, this, [1.0, 2.0, 3.0, 0.0], [4.0, 5.0, 6.0, 0.0]);
                let direction = e.mem.alloc(16);
                store_vec(e, direction, [1.0 + case.word(0) as f32 * 0.25, 0.0, 0.0, 0.0]);
                let out = e.mem.alloc(0x30);
                args![this, direction, out].to_vec()
            })
            .run()
            .assert_same();
    }
}
