//! Differential fixtures for Havok convex list.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
mod hkpconvexlistagent_agent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::convex_list::hkpconvexlistagent_agent;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn new_log() -> CallLog {
        Rc::new(RefCell::new(Vec::new()))
    }

    type CallLog = crate::Observations<(u32, Vec<u32>)>;

    fn double(
        e: &mut Engine,
        log: &CallLog,
        addr: u32,
        mut behave: impl FnMut(&mut Engine, &[u32]) -> Ret + 'static,
    ) {
        let sink = Rc::clone(log);
        e.register_double(addr, move |e, a| {
            sink.borrow_mut().push((addr, a.to_vec()));
            behave(e, a)
        });
    }

    fn returns(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    fn agent_with_flag(e: &mut Engine, gsk: bool) -> u32 {
        let this = e.mem.alloc(0x100);
        e.mem.set_u8(this + 0x84, u8::from(gsk));
        this
    }

    fn record_calls(e: &mut Engine, log: &CallLog, addrs: &[u32]) {
        for &addr in addrs {
            double(e, log, addr, |_, _| Ret::default());
        }
    }

    const SIGNALLING: u32 = 0x7f80_0001;

    const MACHINE_CLEANUP: u32 = 0x00da_d640;

    fn new_words() -> Words {
        Rc::new(RefCell::new(Vec::new()))
    }

    fn snapshot(e: &Engine, address: u32, count: u32) -> Vec<u32> {
        (0..count).map(|i| e.mem.u32(address + 4 * i)).collect()
    }

    type Words = Rc<RefCell<Vec<Vec<u32>>>>;

    const CHILDREN_CLOSEST_POINTS: u32 = 0x00d4_3960;

    const FAR_DISTANCE: u32 = 0x0104_da48;

    const GSK_STATIC_GET_CLOSEST_POINTS: u32 = 0x00da_c450;

    const GSK_STATIC_GET_PENETRATIONS: u32 = 0x00da_c2b0;

    const MONITOR_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const COLLECT_SLOT: u32 = 0x00e0_1014;

    fn monitor_rig(e: &mut Engine) -> (u32, u32) {
        e.set_global(MONITOR_SLOT, 3u32);
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(0x200);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.register_double(TLS_GET_VALUE, move |_, _| returns(stream));
        (stream, records)
    }

    const CHILDREN_PENETRATIONS: u32 = 0x00d4_3dc0;

    const MACHINE_RESET: u32 = 0x00da_4430;

    const REGISTER_AGENT_TABLE: u32 = 0x00cf_bbe0;

    const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

    #[test]
    fn hkp_convex_list_agent_static_get_closest_points() {
        Diff::new(entry!(
            0x00d3_39d0,
            hkpconvexlistagent_agent::hkp_convex_list_agent_static_get_closest_points(
                Ptr, Ptr, Ptr, Ptr
            )
        ))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(&[0x00da_c2b0, 0x00da_c450])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .goes_by_address(&[0x00d3_47d0])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            let (_stream, _records) = monitor_rig(e);
            e.set_global(FAR_DISTANCE, SIGNALLING);
            let (flagged, count, limit_bits, distance_bits) = (
                case.word(0) != 0,
                2u32,
                1.375f32.to_bits(),
                2.625f32.to_bits(),
            );
            double(e, &log, GSK_STATIC_GET_PENETRATIONS, move |e, a| {
                e.mem.set_u8(a[3] + 4, u8::from(flagged));
                Ret::default()
            });
            let header = new_words();
            let sink = Rc::clone(&header);
            double(e, &log, GSK_STATIC_GET_CLOSEST_POINTS, move |e, a| {
                let collector = a[3];
                sink.borrow_mut().push(vec![
                    e.mem.u32(collector),
                    e.mem.u32(collector + 4),
                    e.mem.u32(collector + 0x2c),
                    e.mem.u32(collector + 0x30),
                ]);
                e.mem.set_u32(collector + 0x30, count);
                for i in 0..8 {
                    e.mem.set_u32(collector + 0x10 + 4 * i, 0x100 + i);
                }

                e.mem.set_u32(collector + 0x2c, distance_bits);
                Ret::default()
            });
            let collected = new_words();
            let sink = Rc::clone(&collected);
            double(e, &log, COLLECT_SLOT, move |e, a| {
                let mut words = vec![a[0]];
                words.extend(snapshot(e, a[1], 10));
                sink.borrow_mut().push(words);
                Ret::default()
            });
            let children = new_words();
            let sink = Rc::clone(&children);
            double(e, &log, CHILDREN_CLOSEST_POINTS, move |e, a| {
                let mut words = a.to_vec();
                words.extend(snapshot(e, a[3], 3));
                sink.borrow_mut().push(words);
                Ret::default()
            });
            let a = e.mem.alloc(0x10);
            let b = e.mem.alloc(0x10);
            let collidable = e.mem.alloc(0x40);
            e.mem.set_u32(b, collidable);
            e.mem.set_u32(collidable + 0x18, limit_bits);
            let input = e.mem.alloc(0x10);
            let vtable = e.mem.alloc(0x10);
            e.mem.set_u32(vtable + 4, COLLECT_SLOT);
            let collector = e.mem.alloc(0x10);
            e.mem.set_u32(collector, vtable);
            args![a, b, input, collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_convex_list_agent_static_get_penetrations() {
        Diff::new(entry!(
            0x00d3_3b90,
            hkpconvexlistagent_agent::hkp_convex_list_agent_static_get_penetrations(
                Ptr, Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00da_c2b0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .goes_by_address(&[0x00d3_4790])
        .setup(|e, case| {
            let flagged = case.word(0) != 0;

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            let (_stream, _records) = monitor_rig(e);
            let flag_collectors = new_words();
            let sink = Rc::clone(&flag_collectors);
            double(e, &log, GSK_STATIC_GET_PENETRATIONS, move |e, a| {
                sink.borrow_mut()
                    .push(vec![e.mem.u32(a[3]), u32::from(e.mem.u8(a[3] + 4))]);
                e.mem.set_u8(a[3] + 4, u8::from(flagged));
                Ret::default()
            });
            let walks = new_words();
            let sink = Rc::clone(&walks);
            double(e, &log, CHILDREN_PENETRATIONS, move |e, a| {
                let mut words = a.to_vec();
                words.push(e.mem.u32(a[3]));
                words.push(u32::from(e.mem.u8(a[3] + 4)));
                words.push(e.mem.u32(a[3] + 8));
                sink.borrow_mut().push(words);
                Ret::default()
            });
            let (a, b, input, collector) = (0x1001u32, 0x1002u32, 0x1003u32, 0x1004u32);
            args![a, b, input, collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn re_entering_multi_contact_mode_resets_the_machine() {
        Diff::new(entry!(
            0x00d3_3ef0,
            hkpconvexlistagent_agent::re_entering_multi_contact_mode_resets_the_machine(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 6])])
        .goes_by_address(&[0x00da_4430])
        .goes_by_address(&[0x00da_d640])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            record_calls(e, &log, &[MACHINE_CLEANUP, MACHINE_RESET]);
            let this = agent_with_flag(e, true);
            e.mem.set_u32(this + 8, 0x11);
            e.mem.set_u32(this + 0x3c, 0x4000_0000);
            args![this, case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn registration_hands_the_three_tables_to_the_registry() {
        Diff::new(entry!(
            0x00d3_46b0,
            hkpconvexlistagent_agent::registration_hands_the_three_tables_to_the_registry(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0x5000, 0x9000])])
        .goes_by_address(&[0x00cf_bbe0])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            let tables = new_words();
            let sink = Rc::clone(&tables);
            double(e, &log, REGISTER_AGENT_TABLE, move |e, a| {
                let mut words = snapshot(e, a[1], 4);
                words.push(u32::from(e.mem.u8(a[1] + 0x10)));
                words.push(u32::from(e.mem.u8(a[1] + 0x11)));
                sink.borrow_mut().push(words);
                Ret::default()
            });
            args![case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpconvexlistagent_forward {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::convex_list::hkpconvexlistagent_forward;
    use std::cell::RefCell;
    use std::rc::Rc;
    const SIGNALLING: u32 = 0x7f80_0001;

    fn new_log() -> CallLog {
        Rc::new(RefCell::new(Vec::new()))
    }

    type CallLog = crate::Observations<(u32, Vec<u32>)>;

    fn double(
        e: &mut Engine,
        log: &CallLog,
        addr: u32,
        mut behave: impl FnMut(&mut Engine, &[u32]) -> Ret + 'static,
    ) {
        let sink = Rc::clone(log);
        e.register_double(addr, move |e, a| {
            sink.borrow_mut().push((addr, a.to_vec()));
            behave(e, a)
        });
    }

    const CAST_FORWARD: u32 = 0x00d4_3b90;

    const FAR_DISTANCE: u32 = 0x0104_da48;

    const ITERATIVE_LINEAR_CAST: u32 = 0x00da_f8e0;

    const MONITOR_SLOT: u32 = 0x0126_835c;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    fn monitor_rig(e: &mut Engine) -> (u32, u32) {
        e.set_global(MONITOR_SLOT, 3u32);
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(0x200);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.register_double(TLS_GET_VALUE, move |_, _| returns(stream));
        (stream, records)
    }

    fn new_words() -> Words {
        Rc::new(RefCell::new(Vec::new()))
    }

    fn snapshot(e: &Engine, address: u32, count: u32) -> Vec<u32> {
        (0..count).map(|i| e.mem.u32(address + 4 * i)).collect()
    }

    type Words = Rc<RefCell<Vec<Vec<u32>>>>;

    fn returns(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    #[test]
    fn cast_stubs_build_the_negated_copy_and_the_collectors_1() {
        Diff::new(entry!(
            0x00d3_49b0,
            hkpconvexlistagent_forward::cast_stubs_build_the_negated_copy_and_the_collectors_1(
                Ptr, Ptr, Ptr, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let forwarded = case.word(0) & 1 != 0;
            let start = if case.word(0) & 2 == 0 { 0u32 } else { 0x4444 };

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            monitor_rig(e);
            e.set_global(FAR_DISTANCE, SIGNALLING);
            for lane in 0..4 {
                e.set_global(SIGN_MASK + 4 * lane, 0x8000_0000u32);
            }
            let casts = new_words();
            let sink = Rc::clone(&casts);
            double(e, &log, ITERATIVE_LINEAR_CAST, move |e, a| {
                let mut words = a.to_vec();
                words.extend(snapshot(e, a[2], 0x1c));
                sink.borrow_mut().push(words);
                e.mem.set_u8(a[3] + 8, u8::from(forwarded));
                Ret::default()
            });
            let forwards = new_words();
            let sink = Rc::clone(&forwards);
            double(e, &log, CAST_FORWARD, move |e, a| {
                let mut words = a.to_vec();
                words.extend(snapshot(e, a[2], 0x1c));

                words.extend(snapshot(e, e.mem.u32(a[3] + 0x20), 9));
                if a[4] != 0 {
                    words.extend(snapshot(e, e.mem.u32(a[4] + 0x20), 9));
                }
                sink.borrow_mut().push(words);
                Ret::default()
            });
            let input = e.mem.alloc(0x70);
            for i in 0..0x1c {
                e.mem.set_u32(input + 4 * i, 0x100 + i);
            }
            let (a1, a2, cast_collector) = (0x1001u32, 0x1002u32, 0x3333u32);
            args![a1, a2, input, cast_collector, start].to_vec()
        })
        .goes_by_address(&[0x00d3_3ca0])
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_symmetric_agent_convex_list_linear_cast() {
        Diff::new(entry!(
            0x00d3_4b40,
            hkpconvexlistagent_forward::hkp_symmetric_agent_convex_list_linear_cast(
                Ptr, Ptr, Ptr, Ptr, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let forwarded = case.word(0) & 1 != 0;
            let start = if case.word(0) & 2 == 0 { 0u32 } else { 0x4444 };

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = new_log();
            monitor_rig(e);
            e.set_global(FAR_DISTANCE, SIGNALLING);
            for lane in 0..4 {
                e.set_global(SIGN_MASK + 4 * lane, 0x8000_0000u32);
            }
            let casts = new_words();
            let sink = Rc::clone(&casts);
            double(e, &log, ITERATIVE_LINEAR_CAST, move |e, a| {
                let mut words = a.to_vec();
                words.extend(snapshot(e, a[2], 0x1c));
                sink.borrow_mut().push(words);
                e.mem.set_u8(a[3] + 8, u8::from(forwarded));
                Ret::default()
            });
            let forwards = new_words();
            let sink = Rc::clone(&forwards);
            double(e, &log, CAST_FORWARD, move |e, a| {
                let mut words = a.to_vec();
                words.extend(snapshot(e, a[2], 0x1c));

                words.extend(snapshot(e, e.mem.u32(a[3] + 0x20), 9));
                if a[4] != 0 {
                    words.extend(snapshot(e, e.mem.u32(a[4] + 0x20), 9));
                }
                sink.borrow_mut().push(words);
                Ret::default()
            });
            let input = e.mem.alloc(0x70);
            for i in 0..0x1c {
                e.mem.set_u32(input + 4 * i, 0x100 + i);
            }
            let (a1, a2, cast_collector) = (0x1001u32, 0x1002u32, 0x3333u32);
            args![0u32, a1, a2, input, cast_collector, start].to_vec()
        })
        .goes_by_address(&[0x00d3_3da0])
        .run()
        .assert_same();
    }
}
mod hkpconvexlistagent_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::convex_list::hkpconvexlistagent_geometry;
    const NEGATE_XYZ: u32 = 0x010c_4c00;

    #[test]
    fn hkp_symmetric_agent_linear_cast_convex_list_process_collision() {
        Diff::new(entry!(0x00d3_4c10, hkpconvexlistagent_geometry::hkp_symmetric_agent_linear_cast_convex_list_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr))).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,1,2])]).goes_by_address(&[0x00d3_3f40])
            .setup(|e,case|{

        e.map(0x0100_0000, 0x0030_0000); let cases = [
            (1.0f32.to_bits(), 1.0f32.to_bits(), false),
            (1.0f32.to_bits(), 2.0f32.to_bits(), true),
            (f32::NAN.to_bits(), f32::NAN.to_bits(), true),
        ];
        let (before, after, _swapped) = cases[case.word(0) as usize];
            let result=e.mem.alloc(0x3100);
let (this,a,b,info)=(e.mem.alloc(0x100),e.mem.alloc(16),e.mem.alloc(16),e.mem.alloc(16));
for lane in 0..4 {
                let mask = if lane < 3 { 0x8000_0000u32 } else { 0 };
                e.set_global(NEGATE_XYZ + 4 * lane, mask);
            }
            e.mem.set_u32(result, result + 0x100);
            e.mem.set_u32(result + 0x3030, before);
            for (lane, value) in [1.0f32, 2.0, 3.0, 4.0].into_iter().enumerate() {
                e.mem.set_f32(result + 0x3020 + 4 * lane as u32, value);
            }
            e.mem.set_u8(result + 0x3048, 2);
            e.mem.set_u8(result + 0x3049, 2);
            e.mem.set_u8(result + 0x304a, 0x12);
            for (index, word) in [0xa0u16, 0xa1, 0xa2, 0xa3].into_iter().enumerate() {
                e.mem.set_u16(result + 0x3040 + 2 * index as u32, word);
            }

            e.register_double(0x00d3_3f40,move |e,a| {let stream = e.mem.u32(a[4]);
                let records = [
                    [1.0f32, 2.0, 3.0, 4.0, 0.5, 0.25, 2.0, 3.0],
                    [1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 3.0, 2.0],
                ];
                for (n, record) in records.iter().enumerate() {
                    for (lane, value) in record.iter().enumerate() {
                        e.mem
                            .set_f32(stream + 0x30 * n as u32 + 4 * lane as u32, *value);
                    }
                }
                e.mem.set_u32(a[4], stream + 0x60);
                e.mem.set_u32(a[4] + 0x3030, after);
                Ret::default()
            });
            args![this, b, a, info, result].to_vec()
}).run().assert_same();
    }
}
mod hkpconvexlistagent_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::convex_list::hkpconvexlistagent_link;

    const CAST_FORWARD: u32 = 0x00d4_3b90;

    const FAR_DISTANCE: u32 = 0x0104_da48;

    const MONITOR_SLOT: u32 = 0x0126_835c;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    fn check_forward(e: &mut Engine, first: u32, second: u32, cast: u32, start: u32) {
        e.register_double(CAST_FORWARD, move |e, a| {
            assert_eq!(&a[..2], &[second, first]);
            assert_eq!(a[4] == 0, start == 0);
            for lane in 0..4 {
                assert_eq!(e.mem.u32(a[2] + 0x50 + lane * 4), 0x8000_0114 + lane);
            }
            for (collector, target) in [(a[3], cast), (a[4], start)] {
                if target == 0 {
                    continue;
                }
                assert_eq!(e.mem.u32(collector), 0x010c_e80c);
                assert_eq!(e.mem.u32(collector + 4), 0x7f7f_ffee);
                assert_eq!(e.mem.u32(collector + 0x20), target);
                for lane in 0..4 {
                    assert_eq!(e.mem.u32(collector + 0x10 + lane * 4), 0x114 + lane);
                }
            }
            Ret::default()
        });
    }

    fn input(e: &mut Engine) -> u32 {
        let input = e.mem.alloc(0x70);
        for i in 0..0x1c {
            e.mem.set_u32(input + 4 * i, 0x100 + i);
        }
        input
    }

    #[test]
    fn convex_cast_forwards_only_when_the_collector_flag_is_set() {
        Diff::new(entry!(
            0x00d3_3ca0,
            hkpconvexlistagent_link::convex_cast_forwards_only_when_the_collector_flag_is_set(
                Ptr, Ptr, Ptr, u32, u32
            )
        ))
        .goes_by_address(&[CAST_FORWARD, 0x00da_f8e0, 0x00d3_4810])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.set_global(FAR_DISTANCE, 0x7f7f_ffeeu32);
            for lane in 0..4 {
                e.set_global(SIGN_MASK + 4 * lane, 0x8000_0000u32);
            }

            e.set_global(MONITOR_SLOT, 3u32);
            let stream = e.mem.alloc(0x20);
            let records = e.mem.alloc(0x100);
            e.mem.set_u32(stream + 4, records);
            // Keep host timestamps out of both runs by starting with a full stream.
            e.mem.set_u32(stream + 0xc, records);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let hit = case.word(0) != 0;
            let input = input(e);
            let first = e.mem.alloc(32);
            let second = e.mem.alloc(32);
            let shape = e.mem.alloc(32);
            e.mem.set_u32(first, shape);
            e.mem.set_u32(second, shape);
            let dispatcher = e.mem.alloc(0x1000);
            e.mem.set_u32(input, dispatcher);
            e.mem.set_f32(input + 8, 1.0);
            e.mem.set_u32(dispatcher + 0x9a8, 0x0900_0140);
            e.register_double(0x0900_0140, move |e, a| {
                e.mem.set_u8(a[3] + 8, u8::from(hit));
                e.mem.set_f32(a[3] + 0x2c, 0.5);
                Ret::default()
            });
            e.mem.set_u32(0x010c_ebe4, 0x0900_0144);
            e.register_double(0x0900_0144, |e, a| {
                assert_eq!(e.mem.u32(a[0] + 4), 0x7f7f_ffee);
                e.mem.set_u8(a[0] + 8, 1);
                Ret::default()
            });
            check_forward(e, first, second, 3, 4);
            args![first, second, input, 3u32, 4u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn forwarding_cast_builds_one_or_two_collectors_and_negates_the_vector() {
        Diff::new(entry!(0x00d3_4810, hkpconvexlistagent_link::forwarding_cast_builds_one_or_two_collectors_and_negates_the_vector(Ptr, Ptr, Ptr, u32, u32))).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0,0x44])]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        e.set_global(FAR_DISTANCE, 0x7f7f_ffeeu32);
        for lane in 0..4 {
            e.set_global(SIGN_MASK + 4 * lane, 0x8000_0000u32);
        }
        check_forward(e,0x11,0x22,0x33,case.word(0));

        let input = input(e);
args![0x11u32, 0x22u32, input, 0x33u32, case.word(0)].to_vec()
}).goes_by_address(&[0x00d4_3b90])
.run().assert_same();
    }
}
mod hkpconvexlistagent_list_agents {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::convex_list::hkpconvexlistagent_list_agents;
    const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

    #[test]
    fn hkp_convex_list_agent_process_collision() {
        Diff::new(entry!(
            0x00d3_3f40,
            hkpconvexlistagent_list_agents::hkp_convex_list_agent_process_collision(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .control_words(ROUNDING_BY_THREAD)
        .goes_by_address(&[0x00cb_22f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[
            engine_core::typed::diff::Input::Of(&[1, 10]),
            engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4, 5]),
        ])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(16);
            e.register_double(0x00fd_f044, move |_, _| stream.into_ret());
            let mode = case.word(1);
            e.register_double(0x00d4_2020, move |e, args| {
                let frame = e.mem.u32(args[0] + 8);
                e.mem.set_u8(frame + 0x10, u8::from(mode == 4));
                Ret::default()
            });
            let agent = e.mem.alloc(0x90);
            let a = e.mem.alloc(0x60);
            let b = e.mem.alloc(0x60);
            let info = e.mem.alloc(0x100);
            let result = e.mem.alloc(0x400);
            let ta = e.mem.alloc(0xb0);
            let tb = e.mem.alloc(0xb0);
            e.mem.set_u32(a + 8, ta);
            e.mem.set_u32(b + 8, tb);
            e.mem.set_u32(a + 0xc, 0);
            e.mem.set_u32(b + 0xc, 0);
            e.mem.set_f32(a + 0x4c, 0.3);
            e.mem.set_f32(b + 0x4c, 0.7);
            let shape = e.mem.alloc(0x50);
            e.mem.set_u32(b, shape);
            e.mem.set_u32(shape + 0x48, 2);
            e.mem
                .set_u8(agent + 0x84, u8::from(mode == 0 || mode == 4 || mode == 5));
            e.mem.set_u8(agent + 0x32, u8::from(mode == 5));
            e.mem.set_u8(agent + 0x85, 0);
            e.mem
                .set_u16(agent + 0x86, [0, 1, 0, u16::MAX, 0, 0][mode as usize]);
            if case.word(0) == 1 {
                e.mem.set_f32(info + 0x58, 1.0);
                e.mem.set_f32(ta + 0x5c, 1.0);
                e.mem.set_f32(tb + 0x5c, 1.0);
                e.mem.set_f32(ta + 0x9c, 1.0 + 1.0 / 4096.0);
                e.mem.set_f32(ta + 0xa0, 1.0 + 1.0 / 4096.0);
                e.mem.set_f32(tb + 0x9c, 1.0 / 4096.0);
                e.mem.set_f32(tb + 0xa0, 1.0 / 4096.0);
                for lane in 0..3u32 {
                    let off = 4 * lane;
                    e.mem.set_f32(ta + 0x40 + off, 0.0);
                    e.mem.set_f32(ta + 0x50 + off, 0.0);
                    e.mem.set_f32(tb + 0x40 + off, 0.0);
                    e.mem.set_f32(tb + 0x50 + off, 0.0);
                }
                for lane in 0..4u32 {
                    e.mem.set_f32(agent + 0x20 + 4 * lane, 0.0);
                }
            } else {
                e.mem.set_f32(info + 0x58, 0.7);
                e.mem.set_f32(ta + 0x5c, 0.3);
                e.mem.set_f32(tb + 0x5c, 1.3);
                e.mem.set_f32(ta + 0x9c, 0.7);
                e.mem.set_f32(ta + 0xa0, 1.1);
                e.mem.set_f32(tb + 0x9c, 0.6);
                e.mem.set_f32(tb + 0xa0, 0.9);
                for (lane, (a40, a50, b40, b50)) in [
                    (0.125f32, 0.3f32, 0.2f32, 0.7f32),
                    (0.25, 0.6, 0.1, 0.4),
                    (0.375, 0.1, 0.5, 0.2),
                ]
                .into_iter()
                .enumerate()
                {
                    let off = 4 * lane as u32;
                    e.mem.set_f32(ta + 0x40 + off, a40);
                    e.mem.set_f32(ta + 0x50 + off, a50);
                    e.mem.set_f32(tb + 0x40 + off, b40);
                    e.mem.set_f32(tb + 0x50 + off, b50);
                }
                for (lane, value) in [0.25f32, -0.5, 0.75, 0.0].into_iter().enumerate() {
                    e.mem.set_f32(agent + 0x20 + 4 * lane as u32, value);
                }
            }
            e.mem.set_f32(agent + 0x3c, 0.125);
            let router = e.mem.alloc(32);
            let indices = e.mem.alloc(128);
            e.mem.set_u32(router, indices);
            e.register_double(0x00c8_5750, move |_, _| router.into_ret());
            e.register_double(0x00da_bca0, |_, _| 0u32.into_ret());
            e.register_double(0x00d3_3600, |_, _| Ret::default());
            e.register_double(0x00d3_3ef0, |e, a| {
                e.mem.set_u8(a[0] + 0x84, 0);
                Ret::default()
            });
            e.register_double(0x00da_4aa0, move |e, args| {
                assert_eq!(args[0], agent + 0x30);
                assert_eq!(&args[2..], &[shape + 0x14, indices, result]);
                assert_eq!(
                    [0, 4, 8].map(|offset| e.mem.u32(indices + offset)),
                    [0, 1, u32::MAX]
                );
                for lane in 0..4u32 {
                    let word = e.mem.u32(args[1] + 0x70 + 4 * lane);
                    e.mem.set_u32(result + 0x300 + 4 * lane, word);
                }
                Ret::default()
            });
            let distance = if mode == 5 {
                -1.375f32
            } else if case.word(0) == 1 && mode == 0 {
                2.0f32
            } else {
                case.word(0) as f32
            };
            e.mem.set_f32(agent + 0x2c, distance);
            e.mem.set_f32(info + 8, 1.0);
            e.register_double(0x00d3_3670, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![agent, a, b, info, result].to_vec()
        })
        .goes_by_address(&[
            0x00d3_3670,
            0x00c8_5750,
            0x00da_bca0,
            0x00da_4aa0,
            0x00d3_3600,
            0x00d3_3ef0,
        ])
        .goes_by_address(&[0x00d4_2020])
        .run()
        .assert_same();
    }
}
