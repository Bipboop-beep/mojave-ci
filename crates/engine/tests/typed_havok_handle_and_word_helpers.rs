//! Differential fixtures for Havok handle and word helpers.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
mod support_91_a_row_and_a_column_are_replaced_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::handle_and_word_helpers::support_91_a_row_and_a_column_are_replaced_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    type Log = Rc<RefCell<Vec<(&'static str, u32)>>>;

    #[test]
    fn a_row_and_a_column_are_replaced() {
        Diff::new(entry!(
            0x00cf_b240,
            support_91_a_row_and_a_column_are_replaced_dispatch::a_row_and_a_column_are_replaced(
                Ptr, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&log);
            e.register_double(ADD_REFERENCE, move |_, a| {
                sink.borrow_mut().push(("add", a[0]));
                Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(REMOVE_REFERENCE, move |_, a| {
                sink.borrow_mut().push(("remove", a[0]));
                Ret::default()
            });
            let this = e.mem.alloc(0x1e30);
            for slot in 0..64 {
                e.mem.set_u32(this + 0xc + 4 * slot, 0x1000 + slot);
            }

            args![this, 0x99u32 + case.word(0), 2u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod support_91_initialiser_fills_the_pointer_table_and_the_tables_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::handle_and_word_helpers::support_91_initialiser_fills_the_pointer_table_and_the_tables_dispatch;
    use engine_typed::havok::HAVOK;
    #[test]
    fn initialiser_fills_the_pointer_table_and_the_tables() {
        Diff::new(entry!(0x00cf_6f90, support_91_initialiser_fills_the_pointer_table_and_the_tables_dispatch::initialiser_fills_the_pointer_table_and_the_tables(Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let this = e.mem.alloc(0x120);
                e.mem.write(this, &[0xaa+case.word(0) as u8; 0x120]);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_91_releasing_marks_clears_the_owner_at_zero_1_forward {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::handle_and_word_helpers::support_91_releasing_marks_clears_the_owner_at_zero_1_forward;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CRITICAL_SECTION: u32 = 0x0126_8794;

    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

    /// `GetCurrentThreadId`, which `00d87a40` calls.
    const CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;

    const SECTION: u32 = 0x0222_2000;

    fn set(e: &mut Engine, marker: u32, owner: u32, count: u16, marks: u16) {
        e.mem.set_u32(marker, owner);
        e.mem.set_u16(marker + 4, count);
        e.mem.set_u16(marker + 6, marks);
    }

    #[test]
    fn releasing_marks_clears_the_owner_at_zero_1() {
        Diff::new(entry!(0x00cf_6c60, support_91_releasing_marks_clears_the_owner_at_zero_1_forward::releasing_marks_clears_the_owner_at_zero_1(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.set_global(CRITICAL_SECTION, SECTION);
        let log = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&log);
        e.register_double(ENTER_CRITICAL_SECTION, move |_, a| {
            sink.borrow_mut().push(("enter", a[0]));
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(LEAVE_CRITICAL_SECTION, move |_, a| {
            sink.borrow_mut().push(("leave", a[0]));
            Ret::default()
        });
        e.register_double(CURRENT_THREAD_ID, |_, _| Ret {
            eax: 0x77,
            ..Ret::default()
        });
        let marker = e.mem.alloc(0x10);
        let ( _log, marker) = (log, marker);
            set(e, marker, 0x77, 2, 0b101+2*case.word(0) as u16);
args![marker].to_vec()
}).run().assert_same();
    }

    #[test]
    fn releasing_marks_clears_the_owner_at_zero_2() {
        Diff::new(entry!(0x00cf_6cb0, support_91_releasing_marks_clears_the_owner_at_zero_1_forward::releasing_marks_clears_the_owner_at_zero_2(Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        e.set_global(CRITICAL_SECTION, SECTION);
        let log = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&log);
        e.register_double(ENTER_CRITICAL_SECTION, move |_, a| {
            sink.borrow_mut().push(("enter", a[0]));
            Ret::default()
        });
        let sink = Rc::clone(&log);
        e.register_double(LEAVE_CRITICAL_SECTION, move |_, a| {
            sink.borrow_mut().push(("leave", a[0]));
            Ret::default()
        });
        e.register_double(CURRENT_THREAD_ID, |_, _| Ret {
            eax: 0x77,
            ..Ret::default()
        });
        let marker = e.mem.alloc(0x10);
        let ( _log, marker) = (log, marker);
            set(e, marker, 0x77, 2, 0b101+2*case.word(0) as u16);
args![marker].to_vec()
}).run().assert_same();
    }
}
mod support_91_adjusts_the_pointers_and_removes_the_reference_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::handle_and_word_helpers::support_91_adjusts_the_pointers_and_removes_the_reference_group;
    use std::cell::RefCell;
    use std::rc::Rc;
    const OBJECT_CALL_FIRST: u32 = 0x00c9_1a70;

    const OBJECT_CALL_SECOND: u32 = 0x00c9_18e0;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    #[test]
    fn adjusts_the_pointers_and_removes_the_reference() {
        Diff::new(entry!(0x00d0_b530, support_91_adjusts_the_pointers_and_removes_the_reference_group::adjusts_the_pointers_and_removes_the_reference(Ptr, u32))).goes_by_address(&[0x00c9_1a70,0x00c9_18e0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let log = Rc::new(RefCell::new(Vec::new()));
        for (address, name) in [
            (OBJECT_CALL_FIRST, "first"),
            (OBJECT_CALL_SECOND, "second"),
            (REMOVE_REFERENCE, "remove"),
        ] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        let block = e.mem.alloc(0x40);
        e.mem.set_u32(block + 0x14, 0x5555+case.word(0));
        let this = block + 8;
args![this, 0u32].to_vec()
}).run().assert_same();
    }
}
mod support_91_compares_the_second_words_when_the_first_words_match_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::handle_and_word_helpers::support_91_compares_the_second_words_when_the_first_words_match_group;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn object(e: &mut Engine, world: u32, island: u32, motion: u8) -> u32 {
        let object = e.mem.alloc(0x100);
        e.mem.set_u32(object + 8, world);
        e.mem.set_u32(object + 0xcc, island);
        e.mem.set_u8(object + 0xe8, motion);
        object
    }

    fn record(e: &mut Engine, kind: u8, words: [u32; 4]) -> u32 {
        let record = e.mem.alloc(0x14);
        e.mem.set_u8(record, kind);
        for (i, w) in words.iter().enumerate() {
            e.mem.set_u32(record + 4 + 4 * i as u32, *w);
        }
        record
    }

    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const LOCK_ENTER: u32 = 0x00c9_0490;

    const LOCK_LEAVE: u32 = 0x00c9_04e0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const FREE_ARRAY_DOUBLE: u32 = 0x0900_0120;

    type Log = crate::Observations<(&'static str, Vec<u32>)>;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_SWAP: u32 = 0x00d9_ec10;

    const COMPARE_MERGES: u32 = 0x00cf_74e0;

    const COMPARE_PAIRS: u32 = 0x00cf_74b0;

    const MEM_COPY: u32 = 0x00cb_1260;

    const MERGE_ISLANDS: u32 = 0x00cb_5570;

    const RELEASE_BATCH: u32 = 0x00c9_0740;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const REMOVE_REFERENCE_UNCHECKED: u32 = 0x00c9_03b0;

    const UPDATE_ENTITY_BP: u32 = 0x00cb_5750;

    const UPDATE_WARPED_BODY: u32 = 0x00ca_8700;

    const ALLOCATE_DOUBLE: u32 = 0x0900_0100;

    const CALLEES: &[u32] = &[
        LOCK_ENTER,
        LOCK_LEAVE,
        ADD_REFERENCE,
        REMOVE_REFERENCE,
        REMOVE_REFERENCE_UNCHECKED,
        ARRAY_RESERVE_MORE,
        ARRAY_RESERVE,
        RELEASE_BATCH,
        MERGE_ISLANDS,
        UPDATE_ENTITY_BP,
        UPDATE_WARPED_BODY,
        0x00c9_14d0,
        0x00c9_1620,
        0x00ca_8420,
        0x00c9_4bd0,
        0x00c9_51b0,
        0x00c9_7d30,
        0x00c9_7e80,
        0x00c9_7370,
        0x00c9_7f50,
        0x00c9_36a0,
        0x00c9_2c70,
        0x00c9_54e0,
        0x00c9_5800,
        0x00d0_7ec0,
        0x00c9_46e0,
        0x00c9_13b0,
        0x00c9_44a0,
        0x00c9_6ff0,
        0x00ca_8860,
        0x0056_16d0,
        0x0056_1800,
        0x00c9_c1d0,
        0x00c9_c240,
        0x00d8_7c20,
        0x00c9_3c30,
        COMPARE_PAIRS,
        COMPARE_MERGES,
    ];

    type Calls = crate::Observations<(u32, Vec<u32>)>;

    const FREE_DOUBLE: u32 = 0x0900_0110;

    const OBJECT_DOUBLE: u32 = 0x0900_0170;

    fn enqueue(e: &mut Engine, queue: u32, kind: u8, words: [u32; 4]) {
        let op = record(e, kind, words);
        e.call(0x00cf_7690, &args![queue, op]);
    }

    fn queue(e: &mut Engine, capacity: u32) -> (u32, u32) {
        let world = e.mem.alloc(0x100);
        let queue = e.mem.alloc(0x30);
        let data = e.mem.alloc(capacity * 0x14 + 4);
        e.mem.set_u32(queue, data);
        e.mem.set_u32(queue + 8, capacity);
        e.mem.set_u32(queue + 0xc, world);
        (queue, world)
    }

    const LISTENER_DOUBLE: u32 = 0x0900_0130;

    fn keyed(e: &mut Engine, keys: &[u32], size: u32) -> u32 {
        let base = e.mem.alloc(keys.len() as u32 * size);
        for (i, key) in keys.iter().enumerate() {
            let element = base + i as u32 * size;
            e.mem.set_u32(element, *key);
            for word in 1..size / 4 {
                e.mem.set_u32(element + 4 * word, key * 10 + word);
            }
        }
        base
    }

    #[test]
    fn a_pair_is_queued_under_the_lock() {
        Diff::new(entry!(0x00cf_7540, support_91_compares_the_second_words_when_the_first_words_match_group::a_pair_is_queued_under_the_lock(Ptr, u32, u32, u32, u32))).goes_by_address(&[0x00c9_0490,0x00c8_5750,0x00c9_0940,0x00c9_04e0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY_DOUBLE);
        let alloc = e.mem.alloc(0x10);
        e.mem.set_u32(alloc, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, alloc);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        for (address, name) in [
            (LOCK_ENTER, "lock"),
            (LOCK_LEAVE, "unlock"),
            (ADD_REFERENCE, "reference"),
            (ARRAY_RESERVE_MORE, "grow"),
            (FREE_ARRAY_DOUBLE, "free"),
        ] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |e, a| {
                sink.borrow_mut().push((name, a.to_vec()));
                if name == "grow" {

                    let new = e.mem.alloc(0x40);
                    let size = e.mem.u32(a[1] + 4);
                    for i in 0..size * 4 {
                        let word = e.mem.u32(e.mem.u32(a[1]) + 4 * i);
                        e.mem.set_u32(new + 4 * i, word);
                    }
                    e.mem.set_u32(a[1], new);
                    e.mem.set_u32(a[1] + 8, 4);
                }
                Ret::default()
            });
        }
        let ( _log, _) = (log, alloc);
        let world = e.mem.alloc(0x100);
        e.mem.set_u32(world + 0x90, 5);
        let queue = e.mem.alloc(0x40);
        e.call(0x00cf_75c0, &args![queue, world]);
args![queue, 0x11u32, 0x22u32, 0x33u32, 0x44u32+case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn execute_object_calls_collision_updates_and_activation() {
        Diff::new(entry!(0x00cf_7690, support_91_compares_the_second_words_when_the_first_words_match_group::execute_object_calls_collision_updates_and_activation(Ptr, Ptr))).goes_by_address(&[0x00c9_0490,0x00c8_5750,0x00c9_04e0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0101_1000, 0x1000);
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for address in CALLEES.iter().copied() {
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        e.register_double(ARRAY_SWAP, |e, a| {
            for word in 0..3 {
                let first = e.mem.u32(a[0] + 4 * word);
                let second = e.mem.u32(a[1] + 4 * word);
                e.mem.set_u32(a[0] + 4 * word, second);
                e.mem.set_u32(a[1] + 4 * word, first);
            }
            Ret::default()
        });
        e.register_double(MEM_COPY, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 8, FREE_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(ALLOCATE_DOUBLE, move |e, a| {
            log.borrow_mut().push((ALLOCATE_DOUBLE, a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1].max(4)),
                ..Ret::default()
            }
        });
        for address in [FREE_DOUBLE, FREE_ARRAY_DOUBLE] {
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a[1..].to_vec()));
                Ret::default()
            });
        }

        let (queue, world) = queue(e, 12);
        let body = object(e, world, 1, 1);
        let other = object(e, world, 1, 1);
        let outsider = object(e, 0, 1, 1);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, OBJECT_DOUBLE);
        e.mem.set_u32(body, vtable);
        let log = Rc::clone(&calls);
        e.register_double(OBJECT_DOUBLE, move |_, a| {
            log.borrow_mut().push((OBJECT_DOUBLE, a.to_vec()));
            Ret::default()
        });
        let block = e.mem.alloc(0x20);
        enqueue(e, queue, 5, [body, 0x99, 0, 0]);
        enqueue(e, queue, 36, [body, 0x98, 0, 0]);
        enqueue(e, queue, 17, [body, block, 0, 0]);
        enqueue(e, queue, 18, [body, 0x0201, 0, 0]);
        enqueue(e, queue, 19, [body, other, 0, 0]);
        enqueue(e, queue, 19, [body, outsider, 0, 0]);
        enqueue(e, queue, 20, [body, 0x07, 0, 0]);
        let filter_op = record(e, 21, [0, 0, 0, 0]);
        e.mem.set_u8(filter_op + 1, 2);
        e.mem.set_u8(filter_op + 2, 3-case.word(0) as u8);
args![queue, filter_op].to_vec()
}).run().assert_same();
    }

    #[test]
    fn flush_pairs_sorts_calls_the_listeners_and_releases() {
        Diff::new(entry!(0x00cf_7ae0, support_91_compares_the_second_words_when_the_first_words_match_group::flush_pairs_sorts_calls_the_listeners_and_releases(Ptr))).goes_by_address(&[0x00d9_ec10,0x00c8_5750,0x00c9_08c0,0x00cf_83c0,0x00c9_0490,0x00c9_04e0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0101_1000, 0x1000);
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for address in CALLEES.iter().copied() {
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        e.register_double(ARRAY_SWAP, |e, a| {
            for word in 0..3 {
                let first = e.mem.u32(a[0] + 4 * word);
                let second = e.mem.u32(a[1] + 4 * word);
                e.mem.set_u32(a[0] + 4 * word, second);
                e.mem.set_u32(a[1] + 4 * word, first);
            }
            Ret::default()
        });
        e.register_double(MEM_COPY, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 8, FREE_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(ALLOCATE_DOUBLE, move |e, a| {
            log.borrow_mut().push((ALLOCATE_DOUBLE, a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1].max(4)),
                ..Ret::default()
            }
        });
        for address in [FREE_DOUBLE, FREE_ARRAY_DOUBLE] {
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a[1..].to_vec()));
                Ret::default()
            });
        }

        let (queue, world) = queue(e, 1);
        e.mem.set_u32(world + 0x90, 7);

        e.register_double(COMPARE_PAIRS, |e, a| Ret {
            eax: u32::from(e.mem.u32(a[0]) < e.mem.u32(a[1])),
            ..Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, LISTENER_DOUBLE);
        let listener = e.mem.alloc(0x10);
        e.mem.set_u32(listener, vtable);
        let log = Rc::clone(&calls);
        e.register_double(LISTENER_DOUBLE, move |e, a| {
            log.borrow_mut()
                .push((LISTENER_DOUBLE, vec![a[0], a[1], e.mem.u32(a[2])]));
            Ret::default()
        });
        let pairs = e.mem.alloc(3 * 16);
        for (i, first) in [30u32, 10, 20].iter().enumerate() {
            e.mem.set_u32(pairs + 16 * i as u32, *first);
            e.mem.set_u32(pairs + 16 * i as u32 + 4, listener);
        }
        e.mem.set_u32(queue + 0x1c, pairs);
        e.mem.set_u32(queue + 0x20, 3-case.word(0));
        e.mem.set_u32(queue + 0x24, 3);
args![queue].to_vec()
}).run().assert_same();
    }

    #[test]
    fn execute_runs_entity_operations_and_releases_their_objects() {
        Diff::new(entry!(0x00cf_7c10, support_91_compares_the_second_words_when_the_first_words_match_group::execute_runs_entity_operations_and_releases_their_objects(Ptr))).goes_by_address(&[0x00c9_0490,0x00d9_ec10,0x00c9_14d0,0x00c9_1620,0x00cb_5750,0x00c9_04e0,0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0101_1000, 0x1000);
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for address in CALLEES.iter().copied() {
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        e.register_double(ARRAY_SWAP, |e, a| {
            for word in 0..3 {
                let first = e.mem.u32(a[0] + 4 * word);
                let second = e.mem.u32(a[1] + 4 * word);
                e.mem.set_u32(a[0] + 4 * word, second);
                e.mem.set_u32(a[1] + 4 * word, first);
            }
            Ret::default()
        });
        e.register_double(MEM_COPY, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 8, FREE_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(ALLOCATE_DOUBLE, move |e, a| {
            log.borrow_mut().push((ALLOCATE_DOUBLE, a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1].max(4)),
                ..Ret::default()
            }
        });
        for address in [FREE_DOUBLE, FREE_ARRAY_DOUBLE] {
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a[1..].to_vec()));
                Ret::default()
            });
        }

        let (queue, world) = queue(e, 8);
        let outsider = object(e, 0, 1, 1);
        let member = object(e, world, 1, 1);
        enqueue(e, queue, 1, [outsider, 5, 0, 0]);
        enqueue(e, queue, 1, [member, 5, 0, 0]);
        enqueue(e, queue, 2, [member, 0, 0, 0]);
        enqueue(e, queue, 2, [outsider, 0, 0, 0]);
        enqueue(e, queue, 3, [member, 0, 0, 0]);
        enqueue(e, queue, 4, [member, 0x0302_0100+case.word(0), 0, 0]);
        calls.borrow_mut().clear();
args![queue].to_vec()
}).goes_by_address(&[0x00ca_8420])
.run().assert_same();
    }

    #[test]
    fn sort_16_orders_ascending_and_moves_whole_elements() {
        Diff::new(entry!(0x00cf_83c0, support_91_compares_the_second_words_when_the_first_words_match_group::sort_16_orders_ascending_and_moves_whole_elements(u32, i32, i32, u32))).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0101_1000, 0x1000);
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for address in CALLEES.iter().copied() {
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        e.register_double(ARRAY_SWAP, |e, a| {
            for word in 0..3 {
                let first = e.mem.u32(a[0] + 4 * word);
                let second = e.mem.u32(a[1] + 4 * word);
                e.mem.set_u32(a[0] + 4 * word, second);
                e.mem.set_u32(a[1] + 4 * word, first);
            }
            Ret::default()
        });
        e.register_double(MEM_COPY, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 8, FREE_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(ALLOCATE_DOUBLE, move |e, a| {
            log.borrow_mut().push((ALLOCATE_DOUBLE, a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1].max(4)),
                ..Ret::default()
            }
        });
        for address in [FREE_DOUBLE, FREE_ARRAY_DOUBLE] {
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a[1..].to_vec()));
                Ret::default()
            });
        }

        e.register_double(0x0900_0200, |e, a| Ret {
            eax: u32::from(e.mem.u32(a[0]) < e.mem.u32(a[1])),
            ..Ret::default()
        });
        let keys = [7, 3, 9, 1, 8, 2, 6, 4, 5, 0];
        let base = keyed(e, &keys, 16);
args![base, 0u32, 9u32-case.word(0), 0x0900_0200u32].to_vec()
}).goes_by_address(&[0x00cf_83c0])
.run().assert_same();
    }

    #[test]
    fn sort_20_orders_ascending_through_the_hidden_result() {
        Diff::new(entry!(0x00cf_8510, support_91_compares_the_second_words_when_the_first_words_match_group::sort_20_orders_ascending_through_the_hidden_result(u32, i32, i32, u32))).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0101_1000, 0x1000);
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for address in CALLEES.iter().copied() {
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        e.register_double(ARRAY_SWAP, |e, a| {
            for word in 0..3 {
                let first = e.mem.u32(a[0] + 4 * word);
                let second = e.mem.u32(a[1] + 4 * word);
                e.mem.set_u32(a[0] + 4 * word, second);
                e.mem.set_u32(a[1] + 4 * word, first);
            }
            Ret::default()
        });
        e.register_double(MEM_COPY, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 8, FREE_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(ALLOCATE_DOUBLE, move |e, a| {
            log.borrow_mut().push((ALLOCATE_DOUBLE, a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1].max(4)),
                ..Ret::default()
            }
        });
        for address in [FREE_DOUBLE, FREE_ARRAY_DOUBLE] {
            let log = Rc::clone(&calls);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a[1..].to_vec()));
                Ret::default()
            });
        }

        e.register_double(0x0900_0210, |e, a| {
            let less = e.mem.u32(a[1]) < e.mem.u32(a[2]);
            e.mem.set_u8(a[0], u8::from(less));
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let keys = [4, 8, 1, 9, 2, 7, 3, 6, 0, 5];
        let base = keyed(e, &keys, 20);
args![base, 0u32, 9u32-case.word(0), 0x0900_0210u32].to_vec()
}).goes_by_address(&[0x00cf_8510])
.run().assert_same();
    }
}
mod handle_pairs_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::handle_and_word_helpers::handle_pairs_link;
    use engine_typed::havok::HAVOK;
    fn handle(e: &mut Engine, kind: u8) -> u32 {
        let owner = e.mem.alloc(96);
        let handle = owner + 32;
        let table = e.mem.alloc(40);
        e.mem.set_u8(handle + 4, kind);
        e.mem.set_u8(handle + 5, 0xe0);
        e.mem.set_u8(owner + 16, 48);
        e.mem.set_u32(owner + 48, table);
        for slot in [0x1c, 0x24] {
            e.mem.set_u32(table + slot, 0x7100_0040 + slot);
            e.register(0x7100_0040 + slot, |_, _| Ret::default());
        }
        handle
    }

    fn pair_args(e: &mut Engine, kinds: [u8; 2]) -> Vec<u32> {
        let pair = e.mem.alloc(8);
        let first = handle(e, kinds[0]);
        let second = handle(e, kinds[1]);
        e.mem.set_u32(pair, first);
        e.mem.set_u32(pair + 4, second);
        vec![0, pair]
    }

    #[test]
    fn add_phantom_pair() {
        for kinds in [[2, 1], [1, 2], [2, 2], [1, 1]] {
            Diff::new(entry!(
                0x00cf_6de0,
                handle_pairs_link::add_phantom_pair(Ptr, Ptr)
            ))
            .family(&HAVOK)
            .setup(move |e, _| pair_args(e, kinds))
            .run()
            .assert_same();
        }
    }

    #[test]
    fn remove_phantom_pair() {
        for kinds in [[2, 1], [1, 2], [2, 2], [1, 1]] {
            Diff::new(entry!(
                0x00cf_6e40,
                handle_pairs_link::remove_phantom_pair(Ptr, Ptr)
            ))
            .family(&HAVOK)
            .setup(move |e, _| pair_args(e, kinds))
            .run()
            .assert_same();
        }
    }

    #[test]
    fn add_border_pair() {
        for kinds in [[3, 1], [1, 3], [3, 3], [1, 1]] {
            Diff::new(entry!(
                0x00cf_6ea0,
                handle_pairs_link::add_border_pair(Ptr, Ptr)
            ))
            .family(&HAVOK)
            .setup(move |e, _| pair_args(e, kinds))
            .run()
            .assert_same();
        }
    }

    #[test]
    fn remove_border_pair() {
        for kinds in [[3, 1], [1, 3], [3, 3], [1, 1]] {
            Diff::new(entry!(
                0x00cf_6f10,
                handle_pairs_link::remove_border_pair(Ptr, Ptr)
            ))
            .family(&HAVOK)
            .setup(move |e, _| pair_args(e, kinds))
            .run()
            .assert_same();
        }
    }
}
mod support_91_query_builds_the_records_and_runs_both_casts_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::handle_and_word_helpers::support_91_query_builds_the_records_and_runs_both_casts_object;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BUILD_HOLDER: u32 = 0x00d9_a040;

    const CAST_AT_COLLIDABLE: u32 = 0x00d9_8ca0;

    const CAST_IN_WORLD: u32 = 0x00d1_bd00;

    type Seen = Rc<RefCell<Vec<(&'static str, Vec<u32>, Vec<u32>)>>>;

    fn object(e: &mut Engine, collidable: u32, flag: u8) -> u32 {
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0xc, 0x5555);
        e.mem.set_u32(this + 0x10, collidable);
        e.mem.set_u8(this + 0x24, flag);
        this
    }

    fn words(e: &Engine, at: u32, offsets: &[u32]) -> Vec<u32> {
        offsets
            .iter()
            .map(|offset| e.mem.u32(at + offset))
            .collect()
    }

    #[test]
    fn query_builds_the_records_and_runs_both_casts() {
        Diff::new(entry!(0x00d0_8420, support_91_query_builds_the_records_and_runs_both_casts_object::query_builds_the_records_and_runs_both_casts(Ptr, u32, u32, u32)))

            .goes_by_address(&[0x00d9_a040]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let seen: Seen = Rc::new(RefCell::new(Vec::new()));
                let sink = Rc::clone(&seen);
                e.register_double(BUILD_HOLDER, move |_, a| {
                    sink.borrow_mut().push(("holder", a.to_vec(), vec![]));
                    Ret::default()
                });
                let sink = Rc::clone(&seen);
                e.register_double(CAST_AT_COLLIDABLE, move |e, a| {
                    let request = a[4];
                    let vectors = e.mem.u32(request + 0x10);
                    let mut record = words(e, request, &[0, 4, 8, 0xc, 0x14]);
                    record.push(vectors - request);
                    record.extend(words(e, vectors, &[0x10, 0x14, 0x20, 0x40, 0x50]));
                    sink.borrow_mut().push(("cast", a.to_vec(), record));
                    Ret::default()
                });
                let sink = Rc::clone(&seen);
                e.register_double(CAST_IN_WORLD, move |e, a| {
                    let table = a[3];

                    let mut record =
                        words(e, table, &[4, 8, 0xc, 0x14, 0x2c, 0x30, 0x3c, 0x5c, 0x6c]);
                    let vectors = e.mem.u32(table + 0x10);
                    record.push(vectors - table);
                    sink.borrow_mut().push(("world", a.to_vec(), record));
                    Ret::default()
                });
                let this = object(e, 0x7777, 1);
                args![this, 0x1000u32, 0x2000u32, 0x3000u32+4*case.word(0)].to_vec()
            })
            .goes_by_address(&[0x00d9_8ca0, 0x00d1_bd00])
            .run()
            .assert_same();
    }
}
mod support_91_record_is_filled_from_the_stack_words_query {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::handle_and_word_helpers::support_91_record_is_filled_from_the_stack_words_query;
    use engine_typed::havok::HAVOK;
    #[test]
    fn record_is_filled_from_the_stack_words() {
        Diff::new(entry!(0x00cf_cba0, support_91_record_is_filled_from_the_stack_words_query::record_is_filled_from_the_stack_words(Ptr, u16, Ptr, u32, u32, u32, u32, u32, u32, u32, f32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        let (flag, _expected) = [(0u32, 0x1234u16), (5, 0)][0];

            let source = e.mem.alloc(0x20);
            e.mem.set_u32(source + 8, flag);
            e.mem.set_u16(source + 0x12, 0x1234);
            let this = e.mem.alloc(0x40);
            e.mem.write(this, &[0xaa; 0x40]);
args![this,
                        0x1_beefu32,
                        source,
                        0x22u32,
                        0x33u32,
                        0x44u32,
                        0x55u32,
                        0x66u32,
                        0x77u32,
                        0x88u32+case.word(0),
                        f32::from_bits(0x7f80_0001)].to_vec()
}).run().assert_same();
    }
}
