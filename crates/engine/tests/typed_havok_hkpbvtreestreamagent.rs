//! Differential tests for the BV tree stream agent.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
mod forward {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::hkpbvtreestreamagent;
    use std::cell::RefCell;
    use std::rc::Rc;
    const STREAM_UPDATE_FILTER: u32 = 0x00da_48e0;
    const POINTED: u32 = 0x0910_0000;
    type Words = Rc<RefCell<Vec<Vec<u32>>>>;
    fn agent(e: &mut Engine, log: &Log) -> u32 {
        let this = logging_object(e, log, AGENT);
        e.mem.set_u32(this + 8, 0x88);
        e.mem.set_u32(this + 0xc, 0x99);
        this
    }
    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }
    pub(crate) fn logging_object(e: &mut Engine, log: &Log, base: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for slot in (0..0x40).step_by(4) {
            log_double(e, log, base + slot, 0);
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn words(e: &Engine, at: u32, n: u32) -> Vec<u32> {
        (0..n).map(|word| e.mem.u32(at + 4 * word)).collect()
    }
    const AGENT: u32 = 0x0900_0000;
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;
    #[test]
    fn hkp_bv_tree_stream_agent_update_shape_collection_filter() {
        Diff::new(entry!(
            0x00d2_de20,
            hkpbvtreestreamagent::hkp_bv_tree_stream_agent_update_shape_collection_filter(
                Ptr, Ptr, Ptr, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let log = new_log();
            let this = agent(e, &log);
            for word in 0..8 {
                e.mem.set_u32(this + 0x10 + 4 * word, 0xdead_0000 + word);
            }
            let pointed = logging_object(e, &log, POINTED);
            log_double(e, &log, POINTED + 0x10, 0x4242);
            let holder = e.mem.alloc(4);
            e.mem.set_u32(holder, pointed);
            let seen: Words = Rc::new(RefCell::new(Vec::new()));
            let copy = Rc::clone(&seen);
            e.register_double(STREAM_UPDATE_FILTER, move |e, a| {
                let mut all = a.to_vec();
                all.extend(words(e, a[1], 7));
                copy.borrow_mut().push(all);
                Ret::default()
            });

            args![this, 0x11, holder, 0x33, 0x44].to_vec()
        })
        .goes_by_address(&[0x00da_48e0])
        .run()
        .assert_same();
    }
}
mod monitoring {
    const PROFILE_SLOT: u32 = 0x0126_835c;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::hkpbvtreestreamagent;
    use std::cell::RefCell;
    use std::rc::Rc;
    const AGENT_1N_PROCESS: u32 = 0x00da_4aa0;
    const GROWTH_FACTOR: u32 = 0x0102_31a8;
    const HALF_F64: u32 = 0x0101_1588;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const QUICK_SORT: u32 = 0x00d2_da70;
    const SET_OUT_OF_MEMORY_STATE: u32 = 0x00d8_8040;
    const SWEEP_FACTOR: u32 = 0x0104_a494;
    const TRANSFORM_SET_INVERSE: u32 = 0x00cb_21e0;
    const TRANSFORM_SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;

    const ALLOCATOR: u32 = 0x0930_0000;
    const HIT_SOURCE: u32 = 0x1234_0000;
    const OUTPUT: u32 = 0x0abc_0000;
    const SHAPE_A: u32 = 0x0950_0000;
    const SHAPE_B: u32 = 0x0960_0000;
    const SHAPE_BOX: Bounds = ([1.0, 2.0, 3.0, 0.0], [5.0, 6.0, 7.0, 0.0]);
    type Words = Rc<RefCell<Vec<Vec<u32>>>>;

    pub(crate) fn body(e: &mut Engine, shape: u32, motion: u32) -> u32 {
        let body = e.mem.alloc(0x10);
        e.mem.set_u32(body, shape);
        e.mem.set_u32(body + 8, motion);
        body
    }

    pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }
    pub(crate) fn logging_object(e: &mut Engine, log: &Log, base: u32) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for slot in (0..0x40).step_by(4) {
            log_double(e, log, base + slot, 0);
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }
    pub(crate) fn monitor(e: &mut Engine, room: u32) -> (u32, u32) {
        e.set_global(PROFILE_SLOT, 3u32);
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(room);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records + room);
        e.register_double(TLS_GET_VALUE, move |_, _| Ret {
            eax: stream,
            ..Ret::default()
        });
        (stream, records)
    }
    pub(crate) fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }
    fn words(e: &Engine, at: u32, n: u32) -> Vec<u32> {
        (0..n).map(|word| e.mem.u32(at + 4 * word)).collect()
    }

    type Bounds = (Vec4, Vec4);
    pub(crate) type Log = crate::Observations<(u32, Vec<u32>)>;

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }
    pub(crate) type Vec4 = [f32; 4];
    pub(crate) const SIGN_MASK: u32 = 0x010c_44d0;
    const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
    #[test]
    fn hkp_bv_tree_stream_agent_process_collision() {
        Diff::new(entry!(
            0x00d2_df90,
            hkpbvtreestreamagent::hkp_bv_tree_stream_agent_process_collision(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            let mode = case.word(0);
            let miss = mode != 0;
            let grant = mode != 3;
            let probe = mode >= 2;
            let state_b = e.mem.alloc(0xc0);
            e.map(0x0100_0000, 0x0030_0000);
            let shape_box = SHAPE_BOX;
            let sweeping = mode >= 1;
            let log = new_log();
            let (stream, records) = monitor(e, 0x100);
            e.set_global(HALF_F64, 0.5f64);
            e.set_global(GROWTH_FACTOR, 0.5f32);
            e.set_global(SWEEP_FACTOR, -2.0f32);
            for lane in 0..4 {
                e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
            }
            let allocator = logging_object(e, &log, ALLOCATOR);
            log_double(e, &log, ALLOCATOR + 0x24, u32::from(grant));
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            log_double(e, &log, MEMORY_ROUTER, router);
            for callee in [
                TRANSFORM_SET_MUL_INVERSE_MUL,
                TRANSFORM_SET_INVERSE,
                QUICK_SORT,
                SET_OUT_OF_MEMORY_STATE,
            ] {
                log_double(e, &log, callee, 0);
            }
            let process: Words = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&process);
            e.register_double(AGENT_1N_PROCESS, move |e, a| {
                let mut seen = a.to_vec();
                seen.extend(words(e, a[1], 5));
                sink.borrow_mut().push(seen);
                Ret::default()
            });

            let shape_a = logging_object(e, &log, SHAPE_A);
            let notes = Rc::clone(&log);
            e.register_double(SHAPE_A + 0x1c, move |e, a| {
                if probe {
                    // Independent x87 results for (0.1f * 0.1f * 2.5f) stored, then + 0.0625f / 2.
                    let expected = match engine_core::x87::control_word() {
                        0x007f | 0x087f => 0x3d66_6667,
                        0x027f | 0x047f | 0x0c7f => 0x3d66_6666,
                        word => panic!("unexpected control word {word:04x}"),
                    };
                    assert_eq!(a[2], expected);
                }
                if mode == 4 {
                    e.mem.set_f32(state_b + 0x9c, 0.0);
                }
                if mode == 5 {
                    store_vec(e, state_b, [0.0, 1.0, 0.0, 0.0]);
                }
                notes.borrow_mut().push((SHAPE_A + 0x1c, a.to_vec()));
                store_vec(e, a[3], shape_box.0);
                store_vec(e, a[3] + 0x10, shape_box.1);
                Ret::default()
            });
            let shape_b = logging_object(e, &log, SHAPE_B);
            log_double(e, &log, SHAPE_B + 0x10, HIT_SOURCE);

            let hits = e.mem.alloc(8);
            e.mem.set_u32(hits, 42);
            e.mem.set_u32(hits + 4, 5);
            e.register_double(SHAPE_B + 0x30, move |e, a| {
                assert!(miss);
                e.mem.set_u32(a[2], hits);
                e.mem.set_u32(a[2] + 4, 2);
                e.mem.set_u32(a[2] + 8, 2);
                Ret::default()
            });
            let calls = Rc::clone(&log);
            e.register_double(ALLOCATOR + 0x10, move |_, a| {
                assert_eq!(&a[1..], &[hits, 8]);
                let calls = calls.borrow();
                let expected = if grant {
                    QUICK_SORT
                } else {
                    SET_OUT_OF_MEMORY_STATE
                };
                let args = &calls
                    .iter()
                    .find(|(target, _)| *target == expected)
                    .unwrap()
                    .1;
                if grant {
                    assert_eq!(&args[..3], &[hits, 0, 1]);
                } else {
                    assert_eq!(args[0], 1);
                }
                Ret::default()
            });
            let state_a = e.mem.alloc(0xc0);
            store_vec(e, state_a + 0x40, [2.0, 0.0, 0.0, 0.0]);
            store_vec(e, state_a + 0x50, [1.0, 0.0, 0.0, 0.0]);
            e.mem.set_f32(state_a + 0x5c, 0.5);
            e.mem.set_f32(state_a + 0x9c, 1.0);
            e.mem.set_f32(state_a + 0xa0, 0.25);

            store_vec(e, state_b, [1.0, 0.0, 0.0, 0.0]);
            store_vec(e, state_b + 0x10, [0.0, 1.0, 0.0, 0.0]);
            store_vec(e, state_b + 0x20, [0.0, 0.0, 1.0, 0.0]);
            store_vec(e, state_b + 0x30, [0.5, 0.0, 0.0, 0.0]);
            store_vec(e, state_b + 0x50, [0.0, -0.5, 0.0, 0.0]);
            e.mem.set_f32(state_b + 0x5c, 0.5);
            store_vec(e, state_b + 0x90, [0.0, 1.0, 0.0, 0.0]);
            e.mem.set_f32(state_b + 0x9c, 2.0);
            e.mem.set_f32(state_b + 0xa0, 0.5);
            if mode == 1 {
                e.mem.set_f32(state_b + 0x9c, 0.0);
            }
            if probe {
                e.mem.set_f32(state_b + 0x9c, 0.1);
                e.mem.set_f32(state_b + 0xa0, 2.5);
                e.mem.set_f32(state_a + 0xa0, 0.0);
            }
            let body_a = body(e, shape_a, state_a);
            let body_b = body(e, shape_b, state_b);

            let input = e.mem.alloc(0x70);
            e.mem.set_f32(input + 8, if probe { 0.0625 } else { 0.5 });
            e.mem.set_f32(input + 0x58, 2.0);
            let flags = e.mem.alloc(0x20);
            e.mem.set_u32(flags + 0x10, u32::from(sweeping));
            e.mem.set_u32(input + 0x60, flags);

            let agent = e.mem.alloc(0x40);
            e.mem.set_u32(agent + 8, 0x77);
            e.mem.set_u32(agent + 0x34, if miss { 0 } else { 3 });
            e.mem.set_u32(stream + 12, records);
            store_vec(e, agent + 0x10, [0.0, 0.0, 0.0, 1000.0]);
            store_vec(e, agent + 0x20, [10.0, 10.0, 10.0, -1000.0]);
            if miss {
                store_vec(e, agent + 0x10, [100.0; 4]);
            }
            args![agent, body_a, body_b, input, OUTPUT].to_vec()
        })
        .goes_by_address(&[
            0x00cb_22f0,
            0x00cb_21e0,
            0x00c8_5750,
            QUICK_SORT,
            SET_OUT_OF_MEMORY_STATE,
            AGENT_1N_PROCESS,
        ])
        .run()
        .assert_same();
    }
}
mod utility {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::hkpbvtreestreamagent;
    use std::cell::RefCell;
    use std::rc::Rc;
    const REGISTER_AGENT: u32 = 0x00cf_bbe0;
    type Words = Rc<RefCell<Vec<Vec<u32>>>>;
    fn words(e: &Engine, at: u32, n: u32) -> Vec<u32> {
        (0..n).map(|word| e.mem.u32(at + 4 * word)).collect()
    }
    #[test]
    fn registration_for_the_types_8_and_0x12() {
        Diff::new(entry!(
            0x00d2_e6d0,
            hkpbvtreestreamagent::registration_for_the_types_8_and_0x12(Ptr)
        ))
        .goes_by_address(&[REGISTER_AGENT])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let seen: Words = Rc::new(RefCell::new(Vec::new()));
            let copy = Rc::clone(&seen);
            e.register_double(REGISTER_AGENT, move |e, a| {
                let mut entry = words(e, a[1], 4);
                entry.push(u32::from(e.mem.u8(a[1] + 0x10)));
                entry.push(u32::from(e.mem.u8(a[1] + 0x11)));
                entry.extend([e.mem.u8(a[1] + 0x12), e.mem.u8(a[1] + 0x13)].map(u32::from));
                entry.extend_from_slice(a);
                copy.borrow_mut().push(entry);
                Ret::default()
            });
            args![0x0777_0000].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn registration_for_the_types_8_and_0x18() {
        Diff::new(entry!(
            0x00d2_e760,
            hkpbvtreestreamagent::registration_for_the_types_8_and_0x18(Ptr)
        ))
        .goes_by_address(&[REGISTER_AGENT])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let seen: Words = Rc::new(RefCell::new(Vec::new()));
            let copy = Rc::clone(&seen);
            e.register_double(REGISTER_AGENT, move |e, a| {
                let mut entry = words(e, a[1], 4);
                entry.push(u32::from(e.mem.u8(a[1] + 0x10)));
                entry.push(u32::from(e.mem.u8(a[1] + 0x11)));
                entry.extend([e.mem.u8(a[1] + 0x12), e.mem.u8(a[1] + 0x13)].map(u32::from));
                entry.extend_from_slice(a);
                copy.borrow_mut().push(entry);
                Ret::default()
            });
            args![0x0777_0000].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn registration_for_the_types_8_and_0x16() {
        Diff::new(entry!(
            0x00d2_e8e0,
            hkpbvtreestreamagent::registration_for_the_types_8_and_0x16(Ptr)
        ))
        .goes_by_address(&[REGISTER_AGENT])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let seen: Words = Rc::new(RefCell::new(Vec::new()));
            let copy = Rc::clone(&seen);
            e.register_double(REGISTER_AGENT, move |e, a| {
                let mut entry = words(e, a[1], 4);
                entry.push(u32::from(e.mem.u8(a[1] + 0x10)));
                entry.push(u32::from(e.mem.u8(a[1] + 0x11)));
                entry.extend([e.mem.u8(a[1] + 0x12), e.mem.u8(a[1] + 0x13)].map(u32::from));
                entry.extend_from_slice(a);
                copy.borrow_mut().push(entry);
                Ret::default()
            });
            args![0x0777_0000].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn flip_toi_words_turns_the_block_at_this() {
        Diff::new(entry!(
            0x00d2_eb50,
            hkpbvtreestreamagent::flip_toi_words_turns_the_block_at_this(Ptr)
        ))
        .family(&engine_typed::havok::HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);

            let at = e.mem.alloc(0x20);
            for n in 0..4 {
                e.mem.set_u16(at + 2 * n, 10 + n as u16);
            }
            e.mem.set_u8(at + 8, 1);
            e.mem.set_u8(at + 9, 2);
            e.mem.set_u8(at + 0xa, 0x12);
            args![at].to_vec()
        })
        .run()
        .assert_same();
    }
}
