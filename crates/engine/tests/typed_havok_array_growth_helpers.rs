//! Differential fixtures for Havok array growth helpers.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
mod support_94_copies_the_pointers_and_adds_a_reference_to_each_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::array_growth_helpers::support_94_copies_the_pointers_and_adds_a_reference_to_each_dispatch;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn router(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x10, 0x0900_0131);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(0x0900_0131, |_, _| Ret::default());
        allocator
    }

    #[test]
    fn copies_the_pointers_and_adds_a_reference_to_each() {
        Diff::new(entry!(0x00d5_e6e0, support_94_copies_the_pointers_and_adds_a_reference_to_each_dispatch::copies_the_pointers_and_adds_a_reference_to_each(Ptr, u32, i32)))

            .goes_by_address(&[0x00c8_5750,0x00c9_08c0]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let _allocator = router(e);
                e.register(0x00c9_0510, |_, _| Ret::default());

                e.register(ARRAY_RESERVE, |e, a| {
                    let block = e.mem.alloc(a[2] * 4 + 4);
                    e.mem.set_u32(a[1], block);
                    e.mem.set_u32(a[1] + 8, a[2]);
                    Ret::default()
                });
                let source = e.mem.alloc(0x10);
                let first = e.mem.alloc(0x20);
                e.mem.set_f32(first + 0x10, 2.5 + case.word(0) as f32 * 0.25);
                let second = e.mem.alloc(0x20);
                e.mem.set_u32(source, first);
                e.mem.set_u32(source + 4, second);
                let this = e.mem.alloc(0x60);

                args![this, source, 2u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn releases_the_pointers_and_frees_the_array() {
        Diff::new(entry!(0x00d5_e7c0, support_94_copies_the_pointers_and_adds_a_reference_to_each_dispatch::releases_the_pointers_and_frees_the_array(Ptr)))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let _allocator = router(e);
                e.register(0x00c9_05b0, |_, _| Ret::default());
                let this = e.mem.alloc(0x60);
                let data = e.mem.alloc(8);
                e.mem.set_u32(data, 0x1111);
                e.mem.set_u32(data + 4, 0x2222);
                e.mem.set_u32(this + 0x44, data);
                e.mem.set_u32(this + 0x48, 2-case.word(0));
                e.mem.set_u32(this + 0x4c, 0x4000_0003);

                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_94_destroys_the_elements_and_frees_the_three_arrays_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::array_growth_helpers::support_94_destroys_the_elements_and_frees_the_three_arrays_dispatch;
    use engine_typed::havok::HAVOK;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn install(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x10, 0x0900_0111);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(0x0900_0111, |_, _| Ret::default());
        allocator
    }

    #[test]
    fn destroys_the_elements_and_frees_the_three_arrays() {
        Diff::new(entry!(0x00d5_6e00, support_94_destroys_the_elements_and_frees_the_three_arrays_dispatch::destroys_the_elements_and_frees_the_three_arrays(Ptr)))

            .goes_by_address(&[0x00c8_5750,0x00d5_6800]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let _allocator = install(e);
                e.register(0x00d5_6800, |_, _| Ret::default());
                let this = e.mem.alloc(0x100);

                e.mem.set_u32(this + 0xcc, 0x1000);
                e.mem.set_u32(this + 0xd0, 2);
                e.mem.set_u32(this + 0xd4, 0x4000_0003);
                e.mem.set_u32(this + 0xc0, 0x2000);
                e.mem.set_u32(this + 0xc4, 2);
                e.mem.set_u32(this + 0xc8, 0x4000_0005);
                e.mem.set_u32(this + 0xb4, 0x3000);
                e.mem.set_u32(this + 0xb8, 1-case.word(0));
                e.mem.set_u32(this + 0xbc, 0x4000_0004);

                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn without_build_only_writes_the_vtables() {
        Diff::new(entry!(0x00d5_6f10, support_94_destroys_the_elements_and_frees_the_three_arrays_dispatch::without_build_only_writes_the_vtables(Ptr, u32) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let this = e.mem.alloc(0x100);
                e.mem.set_u32(this + 0xc, 0x55+case.word(0));
                args![this, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_94_finds_a_character_below_the_end_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::array_growth_helpers::support_94_finds_a_character_below_the_end_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const STRING_LENGTH: u32 = 0x00cb_10d0;

    const ALLOCATOR: u32 = 0x0900_0300;

    const ALLOCATOR_ALLOCATE: u32 = 0x0900_0002;

    const ALLOCATOR_FREE: u32 = 0x0900_0001;

    const ALLOCATOR_VTABLE: u32 = 0x0900_0100;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    const ROUTER: u32 = 0x0900_0200;

    fn buffer(e: &mut Engine, text: &[u8], capacity: u32) -> Ptr {
        let this = Ptr::new(e.mem.alloc(0x10));
        let data = e
            .mem
            .alloc((capacity & 0x3fff_ffff).max(text.len() as u32 + 1));
        e.mem.write(data, text);
        e.mem.set_u32(this.addr(), data);
        e.mem.set_u32(this.addr() + 4, text.len() as u32 + 1);
        e.mem.set_u32(this.addr() + 8, capacity);
        this
    }

    #[test]
    fn finds_a_character_below_the_end() {
        Diff::new(entry!(0x00d6_1600, support_94_finds_a_character_below_the_end_dispatch::finds_a_character_below_the_end(Ptr, u8, i32, i32) -> i32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1,2,4])]).setup(|e, c| {
                e.map(0x0900_0000, 0x1000);
                e.mem.set_u32(ROUTER + 0xc, ALLOCATOR);
                e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
                e.mem.set_u32(ALLOCATOR_VTABLE + 0xc, ALLOCATOR_ALLOCATE);
                e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, ALLOCATOR_FREE);
                e.register(MEMORY_ROUTER, |_, _| Ret {
                    eax: ROUTER,
                    ..Ret::default()
                });
                e.register(STRING_LENGTH, |e, a| Ret {
                    eax: e.mem.cstr(a[0]).len() as u32,
                    ..Ret::default()
                });
                let log: Log = Rc::default();
                let seen = Rc::clone(&log);
                e.register_double(ALLOCATOR_FREE, move |_, a| {
                    seen.borrow_mut().push((ALLOCATOR_FREE, a.to_vec()));
                    Ret::default()
                });
                e.register(ALLOCATOR_ALLOCATE, |e, a| {
                    let requested = e.mem.u32(a[1]);
                    let granted = requested + 8;
                    e.mem.set_u32(a[1], granted);
                    Ret {
                        eax: e.mem.alloc(granted),
                        ..Ret::default()
                    }
                });
                let seen = Rc::clone(&log);
                e.register_double(0x00c9_0940, move |e, a| {
                    seen.borrow_mut().push((0x00c9_0940, a.to_vec()));
                    let (array, element) = (a[1], a[2]);
                    let data = e.mem.alloc(8 * element);
                    let size = e.mem.u32(array + 4);
                    if size > 0 {
                        let bytes = e.mem.bytes(e.mem.u32(array), size * element);
                        e.mem.write(data, &bytes);
                    }
                    e.mem.set_u32(array, data);
                    e.mem.set_u32(array + 8, 8);
                    Ret::default()
                });
                let _ = log;
                let this = buffer(e, b"a.b.c", 8);
                args![this,u32::from(b'.'),c.word(0),5u32].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_94_reserves_twice_the_capacity_or_the_new_size_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::array_growth_helpers::support_94_reserves_twice_the_capacity_or_the_new_size_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    type ReserveLog = Rc<RefCell<Vec<Vec<u32>>>>;

    fn buffer_with(e: &mut Engine, text: &[u8], capacity: u32, flags: u32) -> u32 {
        let buffer = e.mem.alloc(0x10);
        let data = e.mem.alloc(capacity.max(1));
        e.mem.write(data, text);
        e.mem.set_u8(data + text.len() as u32, 0);
        e.mem.set_u32(buffer, data);
        e.mem.set_u32(buffer + 4, text.len() as u32 + 1);
        e.mem.set_u32(buffer + 8, flags | capacity);
        buffer
    }

    #[test]
    fn reserves_twice_the_capacity_or_the_new_size() {
        Diff::new(entry!(0x00d6_2080, support_94_reserves_twice_the_capacity_or_the_new_size_dispatch::reserves_twice_the_capacity_or_the_new_size(u32, u32, i32)))

            .goes_by_address(&[0x00cb_10d0,0x00c8_5750,0x00c9_08c0,0x00d2_caa0]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0xc, 0xa110c);
                e.register_double(0x00c8_5750, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let reserves: ReserveLog = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&reserves);
                e.register_double(0x00c9_08c0, move |e, a| {
                    log.borrow_mut().push(a.to_vec());
                    let old = e.mem.u32(a[1]);
                    let size = e.mem.u32(a[1] + 4);
                    let block = e.mem.alloc(a[2]);
                    let bytes = e.mem.bytes(old, size);
                    e.mem.write(block, &bytes);
                    e.mem.set_u32(a[1], block);
                    e.mem.set_u32(a[1] + 8, a[2]);
                    Ret::default()
                });
                e.register_double(0x00cb_10d0, |e, a| Ret {
                    eax: e.mem.cstr(a[0]).len() as u32,
                    ..Ret::default()
                });
                e.register_double(0x00d2_caa0, |e, a| {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                    Ret::default()
                });
                let (_, _reserves) = (router, reserves);
                let buffer = buffer_with(e, b"abc", 4, 0);
                let text = e.mem.alloc(16);
                e.mem.set_cstr(text, if case.word(0)==0 {b"defg"} else {b"Zyxw"});
                args![buffer, text, -1i32].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_94_stores_the_vtables_and_registers_with_each_world_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::array_growth_helpers::support_94_stores_the_vtables_and_registers_with_each_world_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_LISTENER: u32 = 0x00c9_3920;

    const WORLD_VIEWER_CONSTRUCT: u32 = 0x00dd_ccb0;

    fn viewer(e: &mut Engine, world: u32) -> (u32, Log) {
        let this = e.mem.alloc(0x40);
        let log: Log = Rc::default();
        record(e, &log, ADD_LISTENER);
        let seen = Rc::clone(&log);
        e.register_double(WORLD_VIEWER_CONSTRUCT, move |e, a| {
            seen.borrow_mut().push((WORLD_VIEWER_CONSTRUCT, a.to_vec()));
            e.mem.set_u32(a[0] + 0x24, world);
            e.mem.set_u32(a[0] + 0x28, 0xdead);
            Ret::default()
        });
        (this, log)
    }

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn record(e: &mut Engine, log: &Log, address: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret::default()
        });
    }

    #[test]
    fn stores_the_vtables_and_registers_with_each_world() {
        Diff::new(entry!(0x00d6_26b0, support_94_stores_the_vtables_and_registers_with_each_world_dispatch::stores_the_vtables_and_registers_with_each_world(Ptr, Ptr) -> Ptr))

            .goes_by_address(&[0x00dd_ccb0,0x00c9_3920]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let world = e.mem.alloc(0x80);
                let list = e.mem.alloc(12);
                for i in 0..3u32 {
                    e.mem.set_u32(list + 4 * i, 0x1000 + i);
                }
                e.mem.set_u32(world + 0x70, 3-case.word(0));
                e.mem.set_u32(world + 0x6c, list);
                let (this, _log) = viewer(e, world);
                args![this, 0x1234u32].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_94_walk_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::array_growth_helpers::support_94_walk_geometry;
    use engine_typed::havok::HAVOK;
    #[test]
    fn walk() {
        Diff::new(entry!(
            0x00d5_1760,
            support_94_walk_geometry::walk(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let info = e.mem.alloc(16);
            let array = e.mem.alloc(16);
            let data = e.mem.alloc(64);
            for (i, w) in (0..16u32).zip([
                6,
                9,
                7,
                0xc,
                9,
                0xe,
                9,
                3,
                9,
                0x13,
                9,
                9,
                0x30,
                0,
                6,
                9 + case.word(0),
            ]) {
                e.mem.set_u32(data + 4 * i, w);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 4, 16);
            args![array, info].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod support_94_rebuilds_the_table_and_inserts_the_old_entries_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::array_growth_helpers::support_94_rebuilds_the_table_and_inserts_the_old_entries_group;
    use std::cell::RefCell;
    use std::rc::Rc;
    const EMPTY_KEY: u32 = 0xffff_ffff;

    const MAP_INSERT: u32 = 0x00d5_f480;

    fn allocator(e: &mut Engine) -> (u32, Log) {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 4, 0x0900_0141);
        e.mem.set_u32(vtable + 8, 0x0900_0142);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let allocations = Rc::clone(&log);
        e.register_double(0x0900_0141, move |e, a| {
            allocations.borrow_mut().push((0x0900_0141, a.to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let frees = Rc::clone(&log);
        e.register_double(0x0900_0142, move |_, a| {
            frees.borrow_mut().push((0x0900_0142, a.to_vec()));
            Ret::default()
        });
        (allocator, log)
    }

    type Log = crate::Observations<(u32, Vec<u32>)>;

    #[test]
    fn rebuilds_the_table_and_inserts_the_old_entries() {
        Diff::new(entry!(0x00d5_f670, support_94_rebuilds_the_table_and_inserts_the_old_entries_group::rebuilds_the_table_and_inserts_the_old_entries(Ptr, u32, i32))).goes_by_address(&[0x00d5_f480]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

let (owned, wanted) = [(true, 4i32+case.word(0) as i32), (false, 40)] [0];

            let (allocator, _log) = allocator(e);
            let inserts = Rc::new(RefCell::new(Vec::<Vec<u32>>::new()));
            let insert_log = Rc::clone(&inserts);
            e.register_double(MAP_INSERT, move |_, a| {
                insert_log.borrow_mut().push(a.to_vec());
                Ret::default()
            });
            let this = e.mem.alloc(0x10);
            let old = e.mem.alloc(4 * 16);
            let slot = 0u32;
                e.mem.set_u32(old + slot * 16, EMPTY_KEY);

            for (slot, key) in [(0u32, 0x10u32), (2, 0x20)] {
                e.mem.set_u32(old + slot * 16, key);
                for word in 1..4 {
                    e.mem.set_u32(old + slot * 16 + word * 4, key + word);
                }
            }
            e.mem.set_u32(this, old);
            e.mem.set_u32(this + 4, if owned { 2 } else { 0x8000_0002 });
            e.mem.set_u32(this + 8, 3);
args![this, allocator, wanted as u32].to_vec()
}).run().assert_same();
    }
}
mod support_94_append_constraint_command_job_queue {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::array_growth_helpers::support_94_append_constraint_command_job_queue;
    use engine_typed::havok::HAVOK;
    #[test]
    fn append_constraint_command() {
        Diff::new(entry!(0x00d5_21b0, support_94_append_constraint_command_job_queue::append_constraint_command(Ptr, u8, f32, f32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0101_1000, 0x1000);
                e.map(0x0126_8000, 0x1000);
                e.mem.set_u32(0x0126_8108, 1);
                e.register_double(0x00fd_f044, |_, _| 0u32.into_ret());
                e.mem.set_u32(0x0101_1d78, 0x3f80_0000);
                let kit = e.mem.alloc(16);
                let scheme = e.mem.alloc(0x100);
                e.mem.set_u32(kit + 4, scheme);
                let commands = e.mem.alloc(32);
                let vectors = e.mem.alloc(64);
                e.mem.set_u32(scheme + 16, vectors);
                e.mem.set_u32(scheme + 20, 1);
                e.mem.set_u32(scheme + 24, 4);
                e.mem.set_u32(scheme + 28, commands);
                e.mem.set_u32(scheme + 36, 8);
                args![kit, 3u32, 1.5f32, -2.0f32 + case.word(0) as f32 * 0.25].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod letter_case_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::array_growth_helpers::letter_case_link;
    use engine_typed::havok::HAVOK;
    #[test]
    fn lowercase() {
        Diff::new(entry!(0x00d6_1890, letter_case_link::lowercase(Ptr)))
            .family(&HAVOK)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let text = e.mem.alloc(12);
                let bytes = if case.word(0) == 0 {
                    b"Az0!Za\xffX"
                } else {
                    b"bY0?az\xffA"
                };
                let data = e.mem.alloc(bytes.len() as u32);
                e.mem.write(data, bytes);
                e.mem.set_u32(text, data);
                e.mem.set_u32(text + 4, bytes.len() as u32);
                vec![text]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn uppercase() {
        Diff::new(entry!(0x00d6_18d0, letter_case_link::uppercase(Ptr)))
            .family(&HAVOK)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let text = e.mem.alloc(12);
                let bytes = if case.word(0) == 0 {
                    b"Az0!Za\xffX"
                } else {
                    b"bY0?az\xffA"
                };
                let data = e.mem.alloc(bytes.len() as u32);
                e.mem.write(data, bytes);
                e.mem.set_u32(text, data);
                e.mem.set_u32(text + 4, bytes.len() as u32);
                vec![text]
            })
            .run()
            .assert_same();
    }
}
mod support_94_replaces_a_range_within_the_capacity_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::array_growth_helpers::support_94_replaces_a_range_within_the_capacity_object;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const MEM_MOVE: u32 = 0x00d2_cc70;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn put_text(e: &mut Engine, text: &[u8]) -> u32 {
        let at = e.mem.alloc(text.len() as u32 + 1);
        e.mem.write(at, text);
        at
    }

    #[test]
    fn replaces_a_range_within_the_capacity() {
        Diff::new(entry!(0x00d6_25a0, support_94_replaces_a_range_within_the_capacity_object::replaces_a_range_within_the_capacity(Ptr, u32, i32, i32, u32, i32)))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let text: &[u8] = b"hello world";
                let capacity: u32 = 32;

                let log: Log = Rc::default();
                let this = e.mem.alloc(0x10);
                let data = e.mem.alloc(capacity.max(text.len() as u32 + 1));
                e.mem.write(data, text);
                e.mem.set_u32(this, data);
                e.mem.set_u32(this + 4, text.len() as u32 + 1);
                e.mem.set_u32(this + 8, capacity);
                let seen = Rc::clone(&log);
                e.register_double(MEM_MOVE, move |e, a| {
                    seen.borrow_mut().push((MEM_MOVE, a.to_vec()));
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                    Ret::default()
                });
                let seen = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    seen.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                    let array = a[1];
                    let bytes = e.mem.bytes(e.mem.u32(array), e.mem.u32(array + 4));
                    let data = e.mem.alloc(a[2]);
                    e.mem.write(data, &bytes);
                    e.mem.set_u32(array, data);
                    e.mem.set_u32(array + 8, a[2]);
                    Ret::default()
                });

                let new = put_text(e, b"big");
                args![this, 0x77u32, 6i32, 5i32, new, 3i32-case.word(0) as i32].to_vec()
            })
            .goes_by_address(&[0x00d2_cc70])
            .run()
            .assert_same();
    }
}
mod support_94_replaces_the_first_or_every_match_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::array_growth_helpers::support_94_replaces_the_first_or_every_match_object;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const STRING_LENGTH: u32 = 0x00cb_10d0;

    const ALLOCATOR: u32 = 0x0900_0300;

    const ALLOCATOR_ALLOCATE: u32 = 0x0900_0002;

    const ALLOCATOR_FREE: u32 = 0x0900_0001;

    const ALLOCATOR_VTABLE: u32 = 0x0900_0100;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    const ROUTER: u32 = 0x0900_0200;

    fn buffer(e: &mut Engine, text: &[u8], capacity: u32) -> Ptr {
        let this = Ptr::new(e.mem.alloc(0x10));
        let data = e
            .mem
            .alloc((capacity & 0x3fff_ffff).max(text.len() as u32 + 1));
        e.mem.write(data, text);
        e.mem.set_u32(this.addr(), data);
        e.mem.set_u32(this.addr() + 4, text.len() as u32 + 1);
        e.mem.set_u32(this.addr() + 8, capacity);
        this
    }

    #[test]
    fn replaces_the_first_or_every_match() {
        Diff::new(entry!(0x00d6_1840, support_94_replaces_the_first_or_every_match_object::replaces_the_first_or_every_match(Ptr, u8, u8, u32) -> bool))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0900_0000, 0x1000);
                e.mem.set_u32(ROUTER + 0xc, ALLOCATOR);
                e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
                e.mem.set_u32(ALLOCATOR_VTABLE + 0xc, ALLOCATOR_ALLOCATE);
                e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, ALLOCATOR_FREE);
                e.register(MEMORY_ROUTER, |_, _| Ret {
                    eax: ROUTER,
                    ..Ret::default()
                });
                e.register(STRING_LENGTH, |e, a| Ret {
                    eax: e.mem.cstr(a[0]).len() as u32,
                    ..Ret::default()
                });
                let log: Log = Rc::default();
                let seen = Rc::clone(&log);
                e.register_double(ALLOCATOR_FREE, move |_, a| {
                    seen.borrow_mut().push((ALLOCATOR_FREE, a.to_vec()));
                    Ret::default()
                });
                e.register(ALLOCATOR_ALLOCATE, |e, a| {
                    let requested = e.mem.u32(a[1]);
                    let granted = requested + 8;
                    e.mem.set_u32(a[1], granted);
                    Ret {
                        eax: e.mem.alloc(granted),
                        ..Ret::default()
                    }
                });
                let seen = Rc::clone(&log);
                e.register_double(0x00c9_0940, move |e, a| {
                    seen.borrow_mut().push((0x00c9_0940, a.to_vec()));
                    let (array, element) = (a[1], a[2]);
                    let data = e.mem.alloc(8 * element);
                    let size = e.mem.u32(array + 4);
                    if size > 0 {
                        let bytes = e.mem.bytes(e.mem.u32(array), size * element);
                        e.mem.write(data, &bytes);
                    }
                    e.mem.set_u32(array, data);
                    e.mem.set_u32(array + 8, 8);
                    Ret::default()
                });
                let _ = log;
                let this = buffer(e, b"a-b-c", 8);
                args![this, b'-' as u32, b'_' as u32+case.word(0), 0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn copies_into_a_buffer_that_is_large_enough() {
        Diff::new(entry!(0x00d6_19d0, support_94_replaces_the_first_or_every_match_object::copies_into_a_buffer_that_is_large_enough(Ptr, Ptr) -> Ptr))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0900_0000, 0x1000);
                e.mem.set_u32(ROUTER + 0xc, ALLOCATOR);
                e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
                e.mem.set_u32(ALLOCATOR_VTABLE + 0xc, ALLOCATOR_ALLOCATE);
                e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, ALLOCATOR_FREE);
                e.register(MEMORY_ROUTER, |_, _| Ret {
                    eax: ROUTER,
                    ..Ret::default()
                });
                e.register(STRING_LENGTH, |e, a| Ret {
                    eax: e.mem.cstr(a[0]).len() as u32,
                    ..Ret::default()
                });
                let log: Log = Rc::default();
                let seen = Rc::clone(&log);
                e.register_double(ALLOCATOR_FREE, move |_, a| {
                    seen.borrow_mut().push((ALLOCATOR_FREE, a.to_vec()));
                    Ret::default()
                });
                e.register(ALLOCATOR_ALLOCATE, |e, a| {
                    let requested = e.mem.u32(a[1]);
                    let granted = requested + 8;
                    e.mem.set_u32(a[1], granted);
                    Ret {
                        eax: e.mem.alloc(granted),
                        ..Ret::default()
                    }
                });
                let seen = Rc::clone(&log);
                e.register_double(0x00c9_0940, move |e, a| {
                    seen.borrow_mut().push((0x00c9_0940, a.to_vec()));
                    let (array, element) = (a[1], a[2]);
                    let data = e.mem.alloc(8 * element);
                    let size = e.mem.u32(array + 4);
                    if size > 0 {
                        let bytes = e.mem.bytes(e.mem.u32(array), size * element);
                        e.mem.write(data, &bytes);
                    }
                    e.mem.set_u32(array, data);
                    e.mem.set_u32(array + 8, 8);
                    Ret::default()
                });
                let other = buffer(e, if case.word(0)==0 {b"hello"} else {b"world"}, 8);
                let this = buffer(e, b"ab", 16);
                let _data = e.mem.u32(this.addr());
                args![this, other].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_94_slot_10_gives_the_field_address_or_null_record {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::array_growth_helpers::support_94_slot_10_gives_the_field_address_or_null_record;
    use engine_typed::havok::array_growth_helpers::ConvexListShape;
    use engine_typed::havok::HAVOK;
    const SUPPORT_START: u32 = 0x0104_e148;

    const SLOT_COLLISION_SPHERES: u32 = 0x30;

    const SLOT_VERTEX_COUNT: u32 = 0x2c;

    fn counting_child(e: &mut Engine, n: u32, tag: u32) -> u32 {
        let count_fn = 0x00bc_0000 + tag * 2;
        let spheres_fn = count_fn + 1;
        e.register_double(count_fn, move |_, _| Ret {
            eax: n,
            ..Ret::default()
        });
        e.register_double(spheres_fn, move |e, a| {
            e.mem.set_u32(a[1], tag);
            Ret::default()
        });
        child_with(
            e,
            &[
                (SLOT_VERTEX_COUNT, count_fn),
                (SLOT_COLLISION_SPHERES, spheres_fn),
            ],
        )
    }

    fn list_of(e: &mut Engine, children: &[u32]) -> Ptr<ConvexListShape> {
        let this = e.new_object::<ConvexListShape>();
        let array = e.mem.alloc(4 * children.len().max(1) as u32);
        for (i, c) in children.iter().enumerate() {
            e.mem.set_u32(array + 4 * i as u32, *c);
        }
        e.set(this, ConvexListShape::children, array);
        e.set(this, ConvexListShape::child_count, children.len() as i32);
        this
    }

    fn child_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for (slot, target) in slots {
            e.mem.set_u32(vtable + slot, *target);
        }
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, vtable);
        object
    }

    const HALVES: u32 = 0x010c_71d0;

    const LARGEST_FLOAT: u32 = 0x0104_da48;

    const SMALLEST_FLOAT: u32 = 0x0104_e148;

    const SLOT_SUPPORTING_VERTEX: u32 = 0x38;

    type Vec4 = [f32; 4];

    fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    fn vertex_child(e: &mut Engine, vertex: Vec4, tag: u32) -> u32 {
        let handler = 0x00bd_0000 + tag;
        e.register_double(handler, move |e, a| {
            store_vec(e, a[2], vertex);
            Ret::default()
        });
        child_with(e, &[(SLOT_SUPPORTING_VERTEX, handler)])
    }

    const SLOT_GET_AABB: u32 = 0x1c;

    fn box_child(e: &mut Engine, low: Vec4, high: Vec4, tag: u32) -> u32 {
        let handler = 0x00be_0000 + tag;
        e.register_double(handler, move |e, a| {
            assert_eq!(a[2], 0.5f32.to_bits());
            store_vec(e, a[3], low);
            store_vec(e, a[3] + 0x10, high);
            Ret::default()
        });
        child_with(e, &[(SLOT_GET_AABB, handler)])
    }

    #[test]
    fn slot_2c_sums_the_children() {
        Diff::new(entry!(0x00d5_e190, support_94_slot_10_gives_the_field_address_or_null_record::slot_2c_sums_the_children(Ptr<ConvexListShape>) -> i32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(SUPPORT_START, f32::from_bits(0xff7f_ffee));

                let a = counting_child(e, 3-case.word(0), 1);
                let b = counting_child(e, 4, 2);
                let this = list_of(e, &[a, b]);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn collision_spheres_follow_each_other() {
        Diff::new(entry!(0x00d5_e1c0, support_94_slot_10_gives_the_field_address_or_null_record::collision_spheres_follow_each_other(Ptr<ConvexListShape>, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(SUPPORT_START, f32::from_bits(0xff7f_ffee));

                let a = counting_child(e, 2+case.word(0), 1);
                let b = counting_child(e, 1, 2);
                let this = list_of(e, &[a, b]);
                let out = e.mem.alloc(0x40);
                args![this, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn without_children_or_flag() {
        Diff::new(entry!(
            0x00d5_e210,
            support_94_slot_10_gives_the_field_address_or_null_record::without_children_or_flag(
                Ptr, u8
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u32(LARGEST_FLOAT, 0x7f7f_ffee);
            e.mem.set_u32(SMALLEST_FLOAT, 0xff7f_ffee);
            for lane in 0..4 {
                e.mem.set_f32(HALVES + lane * 4, 0.5);
            }

            let this = e.mem.alloc(0x80);
            e.mem.set_f32(this + 0x30, 5.0 + case.word(0) as f32 * 0.25);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn supporting_vertex_takes_the_best_child_and_tags_its_index() {
        Diff::new(entry!(0x00d5_e300, support_94_slot_10_gives_the_field_address_or_null_record::supporting_vertex_takes_the_best_child_and_tags_its_index(Ptr<ConvexListShape>, Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(SUPPORT_START, f32::from_bits(0xff7f_ffee));

                let a = vertex_child(e, [1.0, 0.0, 0.0, 0.0], 1);
                let b = vertex_child(e, [0.0, 3.0, 1.0, 0.0], 2);
                let c = vertex_child(e, [0.0, 3.0, 1.0, 0.0], 3);
                let this = list_of(e, &[a, b, c]);
                let direction = e.mem.alloc(16);
                store_vec(e, direction, [1.0, 1.0, 1.0 + case.word(0) as f32 * 0.25, 0.0]);
                let out = e.mem.alloc(16);
                e.mem.set_u32(out + 0xc, 0xffff_ffff);
                args![this, direction, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn aabb_merges_the_childrens_boxes() {
        Diff::new(entry!(0x00d5_e3c0, support_94_slot_10_gives_the_field_address_or_null_record::aabb_merges_the_childrens_boxes(Ptr<ConvexListShape>, Ptr, f32, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(SUPPORT_START, f32::from_bits(0xff7f_ffee));

                let a = box_child(e, [0.0, -1.0, 2.0, 0.0], [1.0, 1.0, 3.0, 0.0], 1);
                let b = box_child(e, [-2.0-case.word(0) as f32, 0.0, 2.5, 0.0], [0.5, 4.0, 2.5, 0.0], 2);
                let this = list_of(e, &[a, b]);
                let out = e.mem.alloc(0x20);
                args![this, 0x1000u32, 0.5f32, out].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_94_a_full_array_is_grown_through_the_array_routine_first_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::array_growth_helpers::support_94_a_full_array_is_grown_through_the_array_routine_first_scene;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const CAPACITY_MASK: u32 = 0x3fff_ffff;

    const COSINE_SECOND_LANE: u32 = 0x0101_6410;

    const CRT_COSINE: u32 = 0x00ec_9f70;

    const CRT_SINE: u32 = 0x00ec_a0a0;

    const FILL_LANE: u32 = 0x0101_1d78;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const NORMALISE_HALF: u32 = 0x0101_6248;

    const NORMALISE_THREE: u32 = 0x0101_7718;

    const SCHEME_COMMANDS: u32 = 0x1c;

    const SCHEME_OBJECTS: u32 = 0x34;

    const SCHEME_VECTORS: u32 = 0x10;

    const SCHEME_WORDS: u32 = 0x28;

    const ALLOCATOR: u32 = 0x7777;

    type Calls = crate::Observations<(u32, Vec<u32>)>;

    struct Frame<'a> {
        e: &'a mut Engine,
        kit: u32,
        scheme: u32,
        _calls: Calls,
    }

    impl Frame<'_> {
        fn put_vector(&mut self, values: [f32; 4]) -> u32 {
            let at = self.e.mem.alloc(16);
            for (i, v) in values.iter().enumerate() {
                self.e.mem.set_f32(at + 4 * i as u32, *v);
            }
            at
        }
    }
    const SCHEME_OBJECT_COUNT: u32 = 0x38;

    #[test]
    fn a_full_array_is_grown_through_the_array_routine_first() {
        Diff::new(entry!(0x00d5_1890, support_94_a_full_array_is_grown_through_the_array_routine_first_scene::a_full_array_is_grown_through_the_array_routine_first(Ptr, Ptr, u32) -> u32)).goes_by_address(&[0x00c8_5750,0x00c9_0940]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        let capacity: u32 = 0;


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(FILL_LANE, 0);
        e.mem.set_u32(COSINE_SECOND_LANE, 100f32.to_bits());
        e.mem.set_u32(NORMALISE_HALF, 0.5f32.to_bits());
        e.mem.set_u32(NORMALISE_THREE, 3.0f32.to_bits());
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let calls: Calls = Rc::default();
        let log = Rc::clone(&calls);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let (array, element) = (a[1], a[2]);
            let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
            let grown = (capacity * 2).max(4);
            let data = e.mem.alloc(grown * element);
            let size = e.mem.u32(array + 4);
            if size > 0 {
                let old = e.mem.u32(array);
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, grown);
            Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(ADD_REFERENCE, move |_, a| {
            log.borrow_mut().push((ADD_REFERENCE, a.to_vec()));
            Ret::default()
        });
        e.register(CRT_COSINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).cos(),
            ..Ret::default()
        });
        e.register(CRT_SINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sin(),
            ..Ret::default()
        });
        let scheme = e.mem.alloc(0x40);
        for (offset, element) in [
            (SCHEME_VECTORS, 16),
            (SCHEME_COMMANDS, 4),
            (SCHEME_WORDS, 4),
            (SCHEME_OBJECTS, 4),
        ] {
            let data = if capacity > 0 {
                e.mem.alloc(capacity * element)
            } else {
                0
            };
            e.mem.set_u32(scheme + offset, data);
            e.mem.set_u32(scheme + offset + 8, capacity);
        }
        let kit = e.mem.alloc(0x20);
        e.mem.set_u32(kit + 4, scheme);
        let mut f = Frame { e, kit,
            scheme,
            _calls: calls,
        };
        let vector = f.put_vector([5.0, 6.0, 7.0, 8.0 + case.word(0) as f32 * 0.25]);
args![f.kit, vector, 7u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn appends_command_four_and_flags_the_index() {
        Diff::new(entry!(0x00d5_1970, support_94_a_full_array_is_grown_through_the_array_routine_first_scene::appends_command_four_and_flags_the_index(Ptr, Ptr, u32) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        let capacity: u32 = 8;


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(FILL_LANE, 0);
        e.mem.set_u32(COSINE_SECOND_LANE, 100f32.to_bits());
        e.mem.set_u32(NORMALISE_HALF, 0.5f32.to_bits());
        e.mem.set_u32(NORMALISE_THREE, 3.0f32.to_bits());
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let calls: Calls = Rc::default();
        let log = Rc::clone(&calls);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let (array, element) = (a[1], a[2]);
            let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
            let grown = (capacity * 2).max(4);
            let data = e.mem.alloc(grown * element);
            let size = e.mem.u32(array + 4);
            if size > 0 {
                let old = e.mem.u32(array);
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, grown);
            Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(ADD_REFERENCE, move |_, a| {
            log.borrow_mut().push((ADD_REFERENCE, a.to_vec()));
            Ret::default()
        });
        e.register(CRT_COSINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).cos(),
            ..Ret::default()
        });
        e.register(CRT_SINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sin(),
            ..Ret::default()
        });
        let scheme = e.mem.alloc(0x40);
        for (offset, element) in [
            (SCHEME_VECTORS, 16),
            (SCHEME_COMMANDS, 4),
            (SCHEME_WORDS, 4),
            (SCHEME_OBJECTS, 4),
        ] {
            let data = if capacity > 0 {
                e.mem.alloc(capacity * element)
            } else {
                0
            };
            e.mem.set_u32(scheme + offset, data);
            e.mem.set_u32(scheme + offset + 8, capacity);
        }
        let kit = e.mem.alloc(0x20);
        e.mem.set_u32(kit + 4, scheme);
        let mut f = Frame { e, kit,
            scheme,
            _calls: calls,
        };
        let vector = f.put_vector([1.0, 2.0, 3.0, 4.0 + case.word(0) as f32 * 0.25]);
args![f.kit, vector, 2u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn appends_command_five_and_flags_both_indices() {
        Diff::new(entry!(0x00d5_1a50, support_94_a_full_array_is_grown_through_the_array_routine_first_scene::appends_command_five_and_flags_both_indices(Ptr, Ptr, u32) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        let capacity: u32 = 8+case.word(0);


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(FILL_LANE, 0);
        e.mem.set_u32(COSINE_SECOND_LANE, 100f32.to_bits());
        e.mem.set_u32(NORMALISE_HALF, 0.5f32.to_bits());
        e.mem.set_u32(NORMALISE_THREE, 3.0f32.to_bits());
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let calls: Calls = Rc::default();
        let log = Rc::clone(&calls);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let (array, element) = (a[1], a[2]);
            let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
            let grown = (capacity * 2).max(4);
            let data = e.mem.alloc(grown * element);
            let size = e.mem.u32(array + 4);
            if size > 0 {
                let old = e.mem.u32(array);
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, grown);
            Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(ADD_REFERENCE, move |_, a| {
            log.borrow_mut().push((ADD_REFERENCE, a.to_vec()));
            Ret::default()
        });
        e.register(CRT_COSINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).cos(),
            ..Ret::default()
        });
        e.register(CRT_SINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sin(),
            ..Ret::default()
        });
        let scheme = e.mem.alloc(0x40);
        for (offset, element) in [
            (SCHEME_VECTORS, 16),
            (SCHEME_COMMANDS, 4),
            (SCHEME_WORDS, 4),
            (SCHEME_OBJECTS, 4),
        ] {
            let data = if capacity > 0 {
                e.mem.alloc(capacity * element)
            } else {
                0
            };
            e.mem.set_u32(scheme + offset, data);
            e.mem.set_u32(scheme + offset + 8, capacity);
        }
        let kit = e.mem.alloc(0x20);
        e.mem.set_u32(kit + 4, scheme);
        let mut f = Frame { e, kit,
            scheme,
            _calls: calls,
        };
        let vector = f.put_vector([0.0; 4]);
args![f.kit, vector, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn appends_command_eight_and_three_vectors() {
        Diff::new(entry!(0x00d5_1c30, support_94_a_full_array_is_grown_through_the_array_routine_first_scene::appends_command_eight_and_three_vectors(Ptr, Ptr) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        let capacity: u32 = 8;


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(FILL_LANE, 0);
        e.mem.set_u32(COSINE_SECOND_LANE, 100f32.to_bits());
        e.mem.set_u32(NORMALISE_HALF, 0.5f32.to_bits());
        e.mem.set_u32(NORMALISE_THREE, 3.0f32.to_bits());
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let calls: Calls = Rc::default();
        let log = Rc::clone(&calls);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let (array, element) = (a[1], a[2]);
            let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
            let grown = (capacity * 2).max(4);
            let data = e.mem.alloc(grown * element);
            let size = e.mem.u32(array + 4);
            if size > 0 {
                let old = e.mem.u32(array);
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, grown);
            Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(ADD_REFERENCE, move |_, a| {
            log.borrow_mut().push((ADD_REFERENCE, a.to_vec()));
            Ret::default()
        });
        e.register(CRT_COSINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).cos(),
            ..Ret::default()
        });
        e.register(CRT_SINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sin(),
            ..Ret::default()
        });
        let scheme = e.mem.alloc(0x40);
        for (offset, element) in [
            (SCHEME_VECTORS, 16),
            (SCHEME_COMMANDS, 4),
            (SCHEME_WORDS, 4),
            (SCHEME_OBJECTS, 4),
        ] {
            let data = if capacity > 0 {
                e.mem.alloc(capacity * element)
            } else {
                0
            };
            e.mem.set_u32(scheme + offset, data);
            e.mem.set_u32(scheme + offset + 8, capacity);
        }
        let kit = e.mem.alloc(0x20);
        e.mem.set_u32(kit + 4, scheme);
        let f = Frame { e, kit,
            scheme,
            _calls: calls,
        };
        let source = f.e.mem.alloc(0x30);
        let rows = [
            [1.0, 2.0, 3.0, 4.0],
            [5.0, 6.0, 7.0, 8.0],
            [9.0, 10.0, 11.0, 12.0 + case.word(0) as f32 * 0.25],
        ];
        for (i, row) in rows.iter().enumerate() {
            for (j, v) in row.iter().enumerate() {
                f.e.mem.set_f32(source + 16 * i as u32 + 4 * j as u32, *v);
            }
        }
args![f.kit, source].to_vec()
}).run().assert_same();
    }

    #[test]
    fn appends_command_nine_and_three_vectors() {
        Diff::new(entry!(0x00d5_1d40, support_94_a_full_array_is_grown_through_the_array_routine_first_scene::appends_command_nine_and_three_vectors(Ptr, Ptr) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        let capacity: u32 = 8;


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(FILL_LANE, 0);
        e.mem.set_u32(COSINE_SECOND_LANE, 100f32.to_bits());
        e.mem.set_u32(NORMALISE_HALF, 0.5f32.to_bits());
        e.mem.set_u32(NORMALISE_THREE, 3.0f32.to_bits());
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let calls: Calls = Rc::default();
        let log = Rc::clone(&calls);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let (array, element) = (a[1], a[2]);
            let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
            let grown = (capacity * 2).max(4);
            let data = e.mem.alloc(grown * element);
            let size = e.mem.u32(array + 4);
            if size > 0 {
                let old = e.mem.u32(array);
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, grown);
            Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(ADD_REFERENCE, move |_, a| {
            log.borrow_mut().push((ADD_REFERENCE, a.to_vec()));
            Ret::default()
        });
        e.register(CRT_COSINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).cos(),
            ..Ret::default()
        });
        e.register(CRT_SINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sin(),
            ..Ret::default()
        });
        let scheme = e.mem.alloc(0x40);
        for (offset, element) in [
            (SCHEME_VECTORS, 16),
            (SCHEME_COMMANDS, 4),
            (SCHEME_WORDS, 4),
            (SCHEME_OBJECTS, 4),
        ] {
            let data = if capacity > 0 {
                e.mem.alloc(capacity * element)
            } else {
                0
            };
            e.mem.set_u32(scheme + offset, data);
            e.mem.set_u32(scheme + offset + 8, capacity);
        }
        let kit = e.mem.alloc(0x20);
        e.mem.set_u32(kit + 4, scheme);
        let f = Frame { e, kit,
            scheme,
            _calls: calls,
        };
        let source = f.e.mem.alloc(0x30);
        let rows = [
            [1.0, 2.0, 3.0, 4.0],
            [5.0, 6.0, 7.0, 8.0],
            [9.0, 10.0, 11.0, 12.0 + case.word(0) as f32 * 0.25],
        ];
        for (i, row) in rows.iter().enumerate() {
            for (j, v) in row.iter().enumerate() {
                f.e.mem.set_f32(source + 16 * i as u32 + 4 * j as u32, *v);
            }
        }
args![f.kit, source].to_vec()
}).run().assert_same();
    }

    #[test]
    fn appends_command_one_and_a_vector() {
        Diff::new(entry!(0x00d5_2000, support_94_a_full_array_is_grown_through_the_array_routine_first_scene::appends_command_one_and_a_vector(Ptr, Ptr) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        let capacity: u32 = 8;


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(FILL_LANE, 0);
        e.mem.set_u32(COSINE_SECOND_LANE, 100f32.to_bits());
        e.mem.set_u32(NORMALISE_HALF, 0.5f32.to_bits());
        e.mem.set_u32(NORMALISE_THREE, 3.0f32.to_bits());
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let calls: Calls = Rc::default();
        let log = Rc::clone(&calls);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let (array, element) = (a[1], a[2]);
            let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
            let grown = (capacity * 2).max(4);
            let data = e.mem.alloc(grown * element);
            let size = e.mem.u32(array + 4);
            if size > 0 {
                let old = e.mem.u32(array);
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, grown);
            Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(ADD_REFERENCE, move |_, a| {
            log.borrow_mut().push((ADD_REFERENCE, a.to_vec()));
            Ret::default()
        });
        e.register(CRT_COSINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).cos(),
            ..Ret::default()
        });
        e.register(CRT_SINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sin(),
            ..Ret::default()
        });
        let scheme = e.mem.alloc(0x40);
        for (offset, element) in [
            (SCHEME_VECTORS, 16),
            (SCHEME_COMMANDS, 4),
            (SCHEME_WORDS, 4),
            (SCHEME_OBJECTS, 4),
        ] {
            let data = if capacity > 0 {
                e.mem.alloc(capacity * element)
            } else {
                0
            };
            e.mem.set_u32(scheme + offset, data);
            e.mem.set_u32(scheme + offset + 8, capacity);
        }
        let kit = e.mem.alloc(0x20);
        e.mem.set_u32(kit + 4, scheme);
        let mut f = Frame { e, kit,
            scheme,
            _calls: calls,
        };
        let vector = f.put_vector([1.5, 2.5, 3.5, 4.5 + case.word(0) as f32 * 0.25]);
args![f.kit, vector].to_vec()
}).run().assert_same();
    }

    #[test]
    fn appends_command_two_and_a_vector() {
        Diff::new(entry!(0x00d5_20a0, support_94_a_full_array_is_grown_through_the_array_routine_first_scene::appends_command_two_and_a_vector(Ptr, Ptr) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        let capacity: u32 = 8;


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(FILL_LANE, 0);
        e.mem.set_u32(COSINE_SECOND_LANE, 100f32.to_bits());
        e.mem.set_u32(NORMALISE_HALF, 0.5f32.to_bits());
        e.mem.set_u32(NORMALISE_THREE, 3.0f32.to_bits());
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let calls: Calls = Rc::default();
        let log = Rc::clone(&calls);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let (array, element) = (a[1], a[2]);
            let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
            let grown = (capacity * 2).max(4);
            let data = e.mem.alloc(grown * element);
            let size = e.mem.u32(array + 4);
            if size > 0 {
                let old = e.mem.u32(array);
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, grown);
            Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(ADD_REFERENCE, move |_, a| {
            log.borrow_mut().push((ADD_REFERENCE, a.to_vec()));
            Ret::default()
        });
        e.register(CRT_COSINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).cos(),
            ..Ret::default()
        });
        e.register(CRT_SINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sin(),
            ..Ret::default()
        });
        let scheme = e.mem.alloc(0x40);
        for (offset, element) in [
            (SCHEME_VECTORS, 16),
            (SCHEME_COMMANDS, 4),
            (SCHEME_WORDS, 4),
            (SCHEME_OBJECTS, 4),
        ] {
            let data = if capacity > 0 {
                e.mem.alloc(capacity * element)
            } else {
                0
            };
            e.mem.set_u32(scheme + offset, data);
            e.mem.set_u32(scheme + offset + 8, capacity);
        }
        let kit = e.mem.alloc(0x20);
        e.mem.set_u32(kit + 4, scheme);
        let mut f = Frame { e, kit,
            scheme,
            _calls: calls,
        };
        let vector = f.put_vector([1.5, 2.5, 3.5, 4.5 + case.word(0) as f32 * 0.25]);
args![f.kit, vector].to_vec()
}).run().assert_same();
    }

    #[test]
    fn pushes_two_floats_and_the_fill() {
        Diff::new(entry!(0x00d5_22b0, support_94_a_full_array_is_grown_through_the_array_routine_first_scene::pushes_two_floats_and_the_fill(Ptr, u8, f32, f32) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        let capacity: u32 = 8;


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(FILL_LANE, 0);
        e.mem.set_u32(COSINE_SECOND_LANE, 100f32.to_bits());
        e.mem.set_u32(NORMALISE_HALF, 0.5f32.to_bits());
        e.mem.set_u32(NORMALISE_THREE, 3.0f32.to_bits());
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let calls: Calls = Rc::default();
        let log = Rc::clone(&calls);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let (array, element) = (a[1], a[2]);
            let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
            let grown = (capacity * 2).max(4);
            let data = e.mem.alloc(grown * element);
            let size = e.mem.u32(array + 4);
            if size > 0 {
                let old = e.mem.u32(array);
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, grown);
            Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(ADD_REFERENCE, move |_, a| {
            log.borrow_mut().push((ADD_REFERENCE, a.to_vec()));
            Ret::default()
        });
        e.register(CRT_COSINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).cos(),
            ..Ret::default()
        });
        e.register(CRT_SINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sin(),
            ..Ret::default()
        });
        let scheme = e.mem.alloc(0x40);
        for (offset, element) in [
            (SCHEME_VECTORS, 16),
            (SCHEME_COMMANDS, 4),
            (SCHEME_WORDS, 4),
            (SCHEME_OBJECTS, 4),
        ] {
            let data = if capacity > 0 {
                e.mem.alloc(capacity * element)
            } else {
                0
            };
            e.mem.set_u32(scheme + offset, data);
            e.mem.set_u32(scheme + offset + 8, capacity);
        }
        let kit = e.mem.alloc(0x20);
        e.mem.set_u32(kit + 4, scheme);
        let f = Frame { e, kit,
            scheme,
            _calls: calls,
        };
args![f.kit, 0x105u32, 2.5f32, -1.0f32 + case.word(0) as f32 * 0.25].to_vec()
}).run().assert_same();
    }

    #[test]
    fn pushes_the_cosine_and_the_constants() {
        Diff::new(entry!(0x00d5_23b0, support_94_a_full_array_is_grown_through_the_array_routine_first_scene::pushes_the_cosine_and_the_constants(Ptr, u8, f32) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        let capacity: u32 = 8;


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(FILL_LANE, 0);
        e.mem.set_u32(COSINE_SECOND_LANE, 100f32.to_bits());
        e.mem.set_u32(NORMALISE_HALF, 0.5f32.to_bits());
        e.mem.set_u32(NORMALISE_THREE, 3.0f32.to_bits());
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let calls: Calls = Rc::default();
        let log = Rc::clone(&calls);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let (array, element) = (a[1], a[2]);
            let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
            let grown = (capacity * 2).max(4);
            let data = e.mem.alloc(grown * element);
            let size = e.mem.u32(array + 4);
            if size > 0 {
                let old = e.mem.u32(array);
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, grown);
            Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(ADD_REFERENCE, move |_, a| {
            log.borrow_mut().push((ADD_REFERENCE, a.to_vec()));
            Ret::default()
        });
        e.register(CRT_COSINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).cos(),
            ..Ret::default()
        });
        e.register(CRT_SINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sin(),
            ..Ret::default()
        });
        let scheme = e.mem.alloc(0x40);
        for (offset, element) in [
            (SCHEME_VECTORS, 16),
            (SCHEME_COMMANDS, 4),
            (SCHEME_WORDS, 4),
            (SCHEME_OBJECTS, 4),
        ] {
            let data = if capacity > 0 {
                e.mem.alloc(capacity * element)
            } else {
                0
            };
            e.mem.set_u32(scheme + offset, data);
            e.mem.set_u32(scheme + offset + 8, capacity);
        }
        let kit = e.mem.alloc(0x20);
        e.mem.set_u32(kit + 4, scheme);
        let f = Frame { e, kit,
            scheme,
            _calls: calls,
        };
        let angle = 0.5f32+case.word(0) as f32 * 0.125;
args![f.kit, 3u32, angle].to_vec()
}).goes_by_address(&[0x00ec_9f70])
.run().assert_same();
    }

    #[test]
    fn pushes_both_sines_in_the_exe_order() {
        Diff::new(entry!(0x00d5_24d0, support_94_a_full_array_is_grown_through_the_array_routine_first_scene::pushes_both_sines_in_the_exe_order(Ptr, u8, u8, f32, f32) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        let capacity: u32 = 8;


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(FILL_LANE, 0);
        e.mem.set_u32(COSINE_SECOND_LANE, 100f32.to_bits());
        e.mem.set_u32(NORMALISE_HALF, 0.5f32.to_bits());
        e.mem.set_u32(NORMALISE_THREE, 3.0f32.to_bits());
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let calls: Calls = Rc::default();
        let log = Rc::clone(&calls);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let (array, element) = (a[1], a[2]);
            let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
            let grown = (capacity * 2).max(4);
            let data = e.mem.alloc(grown * element);
            let size = e.mem.u32(array + 4);
            if size > 0 {
                let old = e.mem.u32(array);
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, grown);
            Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(ADD_REFERENCE, move |_, a| {
            log.borrow_mut().push((ADD_REFERENCE, a.to_vec()));
            Ret::default()
        });
        e.register(CRT_COSINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).cos(),
            ..Ret::default()
        });
        e.register(CRT_SINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sin(),
            ..Ret::default()
        });
        let scheme = e.mem.alloc(0x40);
        for (offset, element) in [
            (SCHEME_VECTORS, 16),
            (SCHEME_COMMANDS, 4),
            (SCHEME_WORDS, 4),
            (SCHEME_OBJECTS, 4),
        ] {
            let data = if capacity > 0 {
                e.mem.alloc(capacity * element)
            } else {
                0
            };
            e.mem.set_u32(scheme + offset, data);
            e.mem.set_u32(scheme + offset + 8, capacity);
        }
        let kit = e.mem.alloc(0x20);
        e.mem.set_u32(kit + 4, scheme);
        let f = Frame { e, kit,
            scheme,
            _calls: calls,
        };
        let (first, second) = (0.25f32, 1.0f32 + case.word(0) as f32 * 0.25);
args![f.kit, 1u32, 2u32, first, second].to_vec()
}).goes_by_address(&[0x00ec_a0a0])
.run().assert_same();
    }

    #[test]
    fn keeps_the_object_and_takes_a_reference() {
        Diff::new(entry!(0x00d5_2640, support_94_a_full_array_is_grown_through_the_array_routine_first_scene::keeps_the_object_and_takes_a_reference(Ptr, u8, u32) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{
let _size: u32 = 0x40;

        let capacity: u32 = 8;


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(FILL_LANE, 0);
        e.mem.set_u32(COSINE_SECOND_LANE, 100f32.to_bits());
        e.mem.set_u32(NORMALISE_HALF, 0.5f32.to_bits());
        e.mem.set_u32(NORMALISE_THREE, 3.0f32.to_bits());
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let calls: Calls = Rc::default();
        let log = Rc::clone(&calls);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let (array, element) = (a[1], a[2]);
            let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
            let grown = (capacity * 2).max(4);
            let data = e.mem.alloc(grown * element);
            let size = e.mem.u32(array + 4);
            if size > 0 {
                let old = e.mem.u32(array);
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, grown);
            Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(ADD_REFERENCE, move |_, a| {
            log.borrow_mut().push((ADD_REFERENCE, a.to_vec()));
            Ret::default()
        });
        e.register(CRT_COSINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).cos(),
            ..Ret::default()
        });
        e.register(CRT_SINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sin(),
            ..Ret::default()
        });
        let scheme = e.mem.alloc(0x40);
        for (offset, element) in [
            (SCHEME_VECTORS, 16),
            (SCHEME_COMMANDS, 4),
            (SCHEME_WORDS, 4),
            (SCHEME_OBJECTS, 4),
        ] {
            let data = if capacity > 0 {
                e.mem.alloc(capacity * element)
            } else {
                0
            };
            e.mem.set_u32(scheme + offset, data);
            e.mem.set_u32(scheme + offset + 8, capacity);
        }
        let kit = e.mem.alloc(0x20);
        e.mem.set_u32(kit + 4, scheme);
        let f = Frame { e, kit,
            scheme,
            _calls: calls,
        };
        f.e.mem.set_u32(f.scheme + SCHEME_OBJECT_COUNT, 3);
        let object = 0x1234_5678u32+case.word(0);
args![f.kit, 9u32, object].to_vec()
}).run().assert_same();
    }

    #[test]
    fn keeps_the_object_and_takes_a_reference_ov2() {
        Diff::new(entry!(0x00d5_2790, support_94_a_full_array_is_grown_through_the_array_routine_first_scene::keeps_the_object_and_takes_a_reference_ov2(Ptr, u8, u32) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{
let _size: u32 = 0x50;

        let capacity: u32 = 8;


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(FILL_LANE, 0);
        e.mem.set_u32(COSINE_SECOND_LANE, 100f32.to_bits());
        e.mem.set_u32(NORMALISE_HALF, 0.5f32.to_bits());
        e.mem.set_u32(NORMALISE_THREE, 3.0f32.to_bits());
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let calls: Calls = Rc::default();
        let log = Rc::clone(&calls);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let (array, element) = (a[1], a[2]);
            let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
            let grown = (capacity * 2).max(4);
            let data = e.mem.alloc(grown * element);
            let size = e.mem.u32(array + 4);
            if size > 0 {
                let old = e.mem.u32(array);
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, grown);
            Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(ADD_REFERENCE, move |_, a| {
            log.borrow_mut().push((ADD_REFERENCE, a.to_vec()));
            Ret::default()
        });
        e.register(CRT_COSINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).cos(),
            ..Ret::default()
        });
        e.register(CRT_SINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sin(),
            ..Ret::default()
        });
        let scheme = e.mem.alloc(0x40);
        for (offset, element) in [
            (SCHEME_VECTORS, 16),
            (SCHEME_COMMANDS, 4),
            (SCHEME_WORDS, 4),
            (SCHEME_OBJECTS, 4),
        ] {
            let data = if capacity > 0 {
                e.mem.alloc(capacity * element)
            } else {
                0
            };
            e.mem.set_u32(scheme + offset, data);
            e.mem.set_u32(scheme + offset + 8, capacity);
        }
        let kit = e.mem.alloc(0x20);
        e.mem.set_u32(kit + 4, scheme);
        let f = Frame { e, kit,
            scheme,
            _calls: calls,
        };
        f.e.mem.set_u32(f.scheme + SCHEME_OBJECT_COUNT, 3);
        let object = 0x1234_5678u32+case.word(0);
args![f.kit, 9u32, object].to_vec()
}).run().assert_same();
    }

    #[test]
    fn pushes_a_float_and_the_fill() {
        Diff::new(entry!(0x00d5_28e0, support_94_a_full_array_is_grown_through_the_array_routine_first_scene::pushes_a_float_and_the_fill(Ptr, u8, f32) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        let capacity: u32 = 8;


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(FILL_LANE, 0);
        e.mem.set_u32(COSINE_SECOND_LANE, 100f32.to_bits());
        e.mem.set_u32(NORMALISE_HALF, 0.5f32.to_bits());
        e.mem.set_u32(NORMALISE_THREE, 3.0f32.to_bits());
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let calls: Calls = Rc::default();
        let log = Rc::clone(&calls);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let (array, element) = (a[1], a[2]);
            let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
            let grown = (capacity * 2).max(4);
            let data = e.mem.alloc(grown * element);
            let size = e.mem.u32(array + 4);
            if size > 0 {
                let old = e.mem.u32(array);
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, grown);
            Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(ADD_REFERENCE, move |_, a| {
            log.borrow_mut().push((ADD_REFERENCE, a.to_vec()));
            Ret::default()
        });
        e.register(CRT_COSINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).cos(),
            ..Ret::default()
        });
        e.register(CRT_SINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sin(),
            ..Ret::default()
        });
        let scheme = e.mem.alloc(0x40);
        for (offset, element) in [
            (SCHEME_VECTORS, 16),
            (SCHEME_COMMANDS, 4),
            (SCHEME_WORDS, 4),
            (SCHEME_OBJECTS, 4),
        ] {
            let data = if capacity > 0 {
                e.mem.alloc(capacity * element)
            } else {
                0
            };
            e.mem.set_u32(scheme + offset, data);
            e.mem.set_u32(scheme + offset + 8, capacity);
        }
        let kit = e.mem.alloc(0x20);
        e.mem.set_u32(kit + 4, scheme);
        let f = Frame { e, kit,
            scheme,
            _calls: calls,
        };
args![f.kit, 4u32, 7.5f32 + case.word(0) as f32 * 0.25].to_vec()
}).run().assert_same();
    }

    #[test]
    fn pushes_a_float_and_the_fill_ov2() {
        Diff::new(entry!(0x00d5_29e0, support_94_a_full_array_is_grown_through_the_array_routine_first_scene::pushes_a_float_and_the_fill_ov2(Ptr, u8, f32) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        let capacity: u32 = 8;


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(FILL_LANE, 0);
        e.mem.set_u32(COSINE_SECOND_LANE, 100f32.to_bits());
        e.mem.set_u32(NORMALISE_HALF, 0.5f32.to_bits());
        e.mem.set_u32(NORMALISE_THREE, 3.0f32.to_bits());
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let calls: Calls = Rc::default();
        let log = Rc::clone(&calls);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let (array, element) = (a[1], a[2]);
            let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
            let grown = (capacity * 2).max(4);
            let data = e.mem.alloc(grown * element);
            let size = e.mem.u32(array + 4);
            if size > 0 {
                let old = e.mem.u32(array);
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, grown);
            Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(ADD_REFERENCE, move |_, a| {
            log.borrow_mut().push((ADD_REFERENCE, a.to_vec()));
            Ret::default()
        });
        e.register(CRT_COSINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).cos(),
            ..Ret::default()
        });
        e.register(CRT_SINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sin(),
            ..Ret::default()
        });
        let scheme = e.mem.alloc(0x40);
        for (offset, element) in [
            (SCHEME_VECTORS, 16),
            (SCHEME_COMMANDS, 4),
            (SCHEME_WORDS, 4),
            (SCHEME_OBJECTS, 4),
        ] {
            let data = if capacity > 0 {
                e.mem.alloc(capacity * element)
            } else {
                0
            };
            e.mem.set_u32(scheme + offset, data);
            e.mem.set_u32(scheme + offset + 8, capacity);
        }
        let kit = e.mem.alloc(0x20);
        e.mem.set_u32(kit + 4, scheme);
        let f = Frame { e, kit,
            scheme,
            _calls: calls,
        };
args![f.kit, 4u32, -7.5f32 + case.word(0) as f32 * 0.25].to_vec()
}).run().assert_same();
    }

    #[test]
    fn counts_up_and_pushes_a_float() {
        Diff::new(entry!(0x00d5_2ae0, support_94_a_full_array_is_grown_through_the_array_routine_first_scene::counts_up_and_pushes_a_float(Ptr, f32) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        let capacity: u32 = 8;


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(FILL_LANE, 0);
        e.mem.set_u32(COSINE_SECOND_LANE, 100f32.to_bits());
        e.mem.set_u32(NORMALISE_HALF, 0.5f32.to_bits());
        e.mem.set_u32(NORMALISE_THREE, 3.0f32.to_bits());
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let calls: Calls = Rc::default();
        let log = Rc::clone(&calls);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let (array, element) = (a[1], a[2]);
            let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
            let grown = (capacity * 2).max(4);
            let data = e.mem.alloc(grown * element);
            let size = e.mem.u32(array + 4);
            if size > 0 {
                let old = e.mem.u32(array);
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, grown);
            Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(ADD_REFERENCE, move |_, a| {
            log.borrow_mut().push((ADD_REFERENCE, a.to_vec()));
            Ret::default()
        });
        e.register(CRT_COSINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).cos(),
            ..Ret::default()
        });
        e.register(CRT_SINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sin(),
            ..Ret::default()
        });
        let scheme = e.mem.alloc(0x40);
        for (offset, element) in [
            (SCHEME_VECTORS, 16),
            (SCHEME_COMMANDS, 4),
            (SCHEME_WORDS, 4),
            (SCHEME_OBJECTS, 4),
        ] {
            let data = if capacity > 0 {
                e.mem.alloc(capacity * element)
            } else {
                0
            };
            e.mem.set_u32(scheme + offset, data);
            e.mem.set_u32(scheme + offset + 8, capacity);
        }
        let kit = e.mem.alloc(0x20);
        e.mem.set_u32(kit + 4, scheme);
        let f = Frame { e, kit,
            scheme,
            _calls: calls,
        };
        f.e.mem.set_u32(f.kit + 8, 5);
args![f.kit, 0.125f32 + case.word(0) as f32 * 0.25].to_vec()
}).run().assert_same();
    }

    #[test]
    fn normalises_four_vectors_and_crosses_two_pairs() {
        Diff::new(entry!(0x00d5_2ce0, support_94_a_full_array_is_grown_through_the_array_routine_first_scene::normalises_four_vectors_and_crosses_two_pairs(Ptr, Ptr, Ptr, Ptr, Ptr))).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        let capacity: u32 = 0;


        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_u32(FILL_LANE, 0);
        e.mem.set_u32(COSINE_SECOND_LANE, 100f32.to_bits());
        e.mem.set_u32(NORMALISE_HALF, 0.5f32.to_bits());
        e.mem.set_u32(NORMALISE_THREE, 3.0f32.to_bits());
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, ALLOCATOR);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let calls: Calls = Rc::default();
        let log = Rc::clone(&calls);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let (array, element) = (a[1], a[2]);
            let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
            let grown = (capacity * 2).max(4);
            let data = e.mem.alloc(grown * element);
            let size = e.mem.u32(array + 4);
            if size > 0 {
                let old = e.mem.u32(array);
                let bytes = e.mem.bytes(old, size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, grown);
            Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(ADD_REFERENCE, move |_, a| {
            log.borrow_mut().push((ADD_REFERENCE, a.to_vec()));
            Ret::default()
        });
        e.register(CRT_COSINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).cos(),
            ..Ret::default()
        });
        e.register(CRT_SINE, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sin(),
            ..Ret::default()
        });
        let scheme = e.mem.alloc(0x40);
        for (offset, element) in [
            (SCHEME_VECTORS, 16),
            (SCHEME_COMMANDS, 4),
            (SCHEME_WORDS, 4),
            (SCHEME_OBJECTS, 4),
        ] {
            let data = if capacity > 0 {
                e.mem.alloc(capacity * element)
            } else {
                0
            };
            e.mem.set_u32(scheme + offset, data);
            e.mem.set_u32(scheme + offset + 8, capacity);
        }
        let kit = e.mem.alloc(0x20);
        e.mem.set_u32(kit + 4, scheme);
        let mut f = Frame { e, kit,
            scheme,
            _calls: calls,
        };
        let rows = [
            [3.0, 0.0, 4.0, 2.0],
            [1.0, 2.0, 2.0, 1.0],
            [0.0, 2.0, 0.0, 5.0],
            [0.0, 0.0, 5.0 + case.word(0) as f32 * 0.25, 0.0],
        ];
        let first = f.put_vector(rows[0]);
        let second = f.put_vector(rows[1]);
        let third = f.put_vector(rows[2]);
        let fourth = f.put_vector(rows[3]);
        let this = f.e.mem.alloc(0x80);
args![this, first, second, third, fourth].to_vec()
}).run().assert_same();
    }
}
mod support_94_answers_minus_one_when_the_search_finds_nothing_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::array_growth_helpers::support_94_answers_minus_one_when_the_search_finds_nothing_sdk;
    use engine_typed::havok::HAVOK;
    fn string_object_00d61470(e: &mut Engine, text: &[u8]) -> (u32, u32) {
        let buffer = e.mem.alloc(text.len() as u32 + 8);
        e.mem.write(buffer, text);
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, buffer);
        e.mem.set_u32(object + 4, text.len() as u32);
        (object, buffer)
    }

    #[test]
    fn tells_whether_the_other_string_starts_the_text() {
        Diff::new(entry!(0x00d6_1560, support_94_answers_minus_one_when_the_search_finds_nothing_sdk::tells_whether_the_other_string_starts_the_text(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let (object, _) = string_object_00d61470(e, b"hello");
        let (_, prefix) = string_object_00d61470(e, b"hel");
        let (_, _whole) = string_object_00d61470(e, b"hello");
        let (_, _longer) = string_object_00d61470(e, b"hello!");
        let (_, _different) = string_object_00d61470(e, b"help");
        let (_, _empty) = string_object_00d61470(e, if case.word(0)==0 {&b""[..]} else {&b"a"[..]});
args![object, prefix].to_vec()
}).run().assert_same();
    }

    #[test]
    fn removes_bytes_from_the_front() {
        Diff::new(entry!(0x00d6_17d0, support_94_answers_minus_one_when_the_search_finds_nothing_sdk::removes_bytes_from_the_front(Ptr, i32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let (object, _buffer) = string_object_00d61470(e, b"abcdef");
args![object, 2i32+case.word(0) as i32].to_vec()
}).run().assert_same();
    }
}
mod support_94_calls_the_slot_for_each_world_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::array_growth_helpers::support_94_calls_the_slot_for_each_world_sdk;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let seen = Rc::clone(log);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    #[test]
    fn calls_the_slot_for_each_world() {
        Diff::new(entry!(
            0x00d6_2fa0,
            support_94_calls_the_slot_for_each_world_sdk::calls_the_slot_for_each_world(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let log: Log = Rc::default();
            record(e, &log, 0x0900_0011, 0);
            e.map(0x0900_0000, 0x100);
            e.mem.set_u32(0x0900_000c, 0x0900_0011);
            let this = e.mem.alloc(0x40);

            e.mem.set_u32(this + 0x18, 0x0900_0008);
            let container = e.mem.alloc(0x80);
            let list = e.mem.alloc(8);
            e.mem.set_u32(list, 0x1111);
            e.mem.set_u32(list + 4, 0x2222);
            e.mem.set_u32(container + 0x70, 2 - case.word(0));
            e.mem.set_u32(container + 0x6c, list);
            e.mem.set_u32(this + 0x1c, container);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod support_94_inserts_overwrites_and_probes_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::array_growth_helpers::support_94_inserts_overwrites_and_probes_sdk;
    const EMPTY_KEY: u32 = 0xffff_ffff;

    const HASH_MULTIPLIER: u32 = 0x9e37_79b1;

    fn home(key: u32) -> u32 {
        (key >> 4).wrapping_mul(HASH_MULTIPLIER) & 7
    }

    fn map(e: &mut Engine) -> (u32, u32) {
        let this = e.mem.alloc(0x10);
        let table = e.mem.alloc(8 * 16);
        for slot in 0..8 {
            e.mem.set_u32(table + slot * 16, EMPTY_KEY);
        }
        e.mem.set_u32(this, table);
        e.mem.set_u32(this + 8, 7);
        (this, table)
    }

    #[test]
    fn inserts_overwrites_and_probes() {
        Diff::new(entry!(
            0x00d5_f480,
            support_94_inserts_overwrites_and_probes_sdk::inserts_overwrites_and_probes(
                Ptr, u32, u32, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.register(0x00d5_f670, |_, _| Ret::default());
            let (this, _table) = map(e);

            let first_key = 0x40u32;
            let _second_key = (0x41u32..0x1000)
                .map(|k| k << 4)
                .find(|k| home(*k) == home(first_key))
                .unwrap();
            args![this, 0x7777u32 + case.word(0), first_key, 1u32, 2u32, 3u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod support_94_splits_at_the_separator_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::array_growth_helpers::support_94_splits_at_the_separator_service;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const STRING_LENGTH: u32 = 0x00cb_10d0;

    const ALLOCATOR: u32 = 0x0900_0300;

    const ALLOCATOR_ALLOCATE: u32 = 0x0900_0002;

    const ALLOCATOR_FREE: u32 = 0x0900_0001;

    const ALLOCATOR_VTABLE: u32 = 0x0900_0100;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    const ROUTER: u32 = 0x0900_0200;

    fn buffer(e: &mut Engine, text: &[u8], capacity: u32) -> Ptr {
        let this = Ptr::new(e.mem.alloc(0x10));
        let data = e
            .mem
            .alloc((capacity & 0x3fff_ffff).max(text.len() as u32 + 1));
        e.mem.write(data, text);
        e.mem.set_u32(this.addr(), data);
        e.mem.set_u32(this.addr() + 4, text.len() as u32 + 1);
        e.mem.set_u32(this.addr() + 8, capacity);
        this
    }

    #[test]
    fn splits_at_the_separator() {
        Diff::new(entry!(0x00d6_1910, support_94_splits_at_the_separator_service::splits_at_the_separator(Ptr, u8, Ptr) -> i32)).goes_by_address(&[0x00c8_5750,0x00c9_0940,0x00d6_1600]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0900_0000, 0x1000);
        e.mem.set_u32(ROUTER + 0xc, ALLOCATOR);
        e.mem.set_u32(ALLOCATOR, ALLOCATOR_VTABLE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 0xc, ALLOCATOR_ALLOCATE);
        e.mem.set_u32(ALLOCATOR_VTABLE + 0x10, ALLOCATOR_FREE);
        e.register(MEMORY_ROUTER, |_, _| Ret {
            eax: ROUTER,
            ..Ret::default()
        });
        e.register(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });
        let log: Log = Rc::default();
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATOR_FREE, move |_, a| {
            seen.borrow_mut().push((ALLOCATOR_FREE, a.to_vec()));
            Ret::default()
        });
        e.register(ALLOCATOR_ALLOCATE, |e, a| {
            let requested = e.mem.u32(a[1]);
            let granted = requested + 8;
            e.mem.set_u32(a[1], granted);
            Ret {
                eax: e.mem.alloc(granted),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(0x00c9_0940, move |e, a| {
            seen.borrow_mut().push((0x00c9_0940, a.to_vec()));
            let (array, element) = (a[1], a[2]);
            let data = e.mem.alloc(8 * element);
            let size = e.mem.u32(array + 4);
            if size > 0 {
                let bytes = e.mem.bytes(e.mem.u32(array), size * element);
                e.mem.write(data, &bytes);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, 8);
            Ret::default()
        });

        let this = buffer(e, b"ab,cd,,e", 16);
        let _data = e.mem.u32(this.addr());

        let pieces = e.mem.alloc(0xc);
args![this, b',' as u32+case.word(0), pieces].to_vec()
}).run().assert_same();
    }
}
mod support_94_matches_string_suffix_simulation_records {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::array_growth_helpers::support_94_matches_string_suffix_simulation_records;
    #[test]
    fn matches_string_suffix() {
        Diff::new(entry!(0x00d6_1700, support_94_matches_string_suffix_simulation_records::matches_string_suffix(Ptr, u32) -> bool))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let header = e.mem.alloc(16);
                let text = e.mem.alloc(16);
                e.mem.write(text, if case.word(0)==0 {b"render.hkx\0"} else {b"render.bin\0"});
                let suffix = e.mem.alloc(8);
                e.mem.write(suffix, b".hkx\0");
                e.mem.set_u32(header, text);
                e.mem.set_u32(header + 4, 11);
                e.register_double(0x00cb_10d0, |_, _| Ret {
                    eax: 4,
                    ..Ret::default()
                });

                args![header, suffix].to_vec()
            })
            .goes_by_address(&[0x00cb_10d0]).run()
            .assert_same();
    }
}
mod support_94_hands_each_child_a_body_record_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::array_growth_helpers::support_94_hands_each_child_a_body_record_state;
    use engine_typed::havok::HAVOK;
    const PROFILE_SLOT_0126835C: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    #[test]
    fn hands_each_child_a_body_record() {
        Diff::new(entry!(
            0x00d5_e600,
            support_94_hands_each_child_a_body_record_state::hands_each_child_a_body_record(
                Ptr, u32, Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0126_8000, 0x1000);
            let stream = e.mem.alloc(0x40);
            let records = e.mem.alloc(0x30);
            e.mem.set_u32(stream + 4, records);
            e.mem.set_u32(stream + 0xc, records);
            e.set_global(PROFILE_SLOT_0126835C, 5u32);
            e.register_double(TLS_GET_VALUE, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let mut slots = vec![0u32; 8];
            slots[2] = 0x0090_5000;
            slots[3] = 0x0090_5100;
            slots[5] = 0x0090_5200;
            e.put_vtable(0x0090_2000, &slots);
            let mut child_slots = vec![0u32; 10];
            child_slots[9] = 0x0090_5300;
            e.put_vtable(0x0090_3000, &child_slots);
            let child = e.mem.alloc(8);
            e.mem.set_u32(child, 0x0090_3000);

            e.register(0x0090_5000, |_, _| Ret {
                eax: 7,
                ..Ret::default()
            });
            e.register(0x0090_5100, |_, a| Ret {
                eax: if a[1] == 7 { 9 } else { u32::MAX },
                ..Ret::default()
            });

            let frame = e.next_stack_local(0x220);
            e.register_double(0x0090_5200, move |_, a| {
                assert_eq!(a[2], frame + 0x20);
                Ret {
                    eax: child,
                    ..Ret::default()
                }
            });
            let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
            let seen_log = std::rc::Rc::clone(&seen);
            e.register_double(0x0090_5300, move |e, a| {
                let record: Vec<u32> = (0..4).map(|i| e.mem.u32(a[2] + 4 * i)).collect();
                seen_log.borrow_mut().push((a.to_vec(), record));
                Ret::default()
            });
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x14, 0x0090_2000);
            let parent = e.mem.alloc(0x20);
            e.mem.set_u32(parent + 8, 0xcafe);
            args![
                Ptr::<()>::new(this),
                0x11u32,
                Ptr::<()>::new(parent),
                0x33u32 + case.word(0)
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod support_94_replace_text_in_buffer_text_replace {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::array_growth_helpers::support_94_replace_text_in_buffer_text_replace;
    fn buffer_with(e: &mut Engine, text: &[u8], capacity: u32, flags: u32) -> u32 {
        let buffer = e.mem.alloc(0x10);
        let data = e.mem.alloc(capacity.max(1));
        e.mem.write(data, text);
        e.mem.set_u8(data + text.len() as u32, 0);
        e.mem.set_u32(buffer, data);
        e.mem.set_u32(buffer + 4, text.len() as u32 + 1);
        e.mem.set_u32(buffer + 8, flags | capacity);
        buffer
    }

    #[test]
    fn replace_text_in_buffer() {
        Diff::new(entry!(0x00d6_2190, support_94_replace_text_in_buffer_text_replace::replace_text_in_buffer(u32, u32, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0xc, 0xa110c);
                e.register_double(0x00c8_5750, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                e.register_double(0x00c9_08c0, move |e, a| {
                    let old = e.mem.u32(a[1]);
                    let size = e.mem.u32(a[1] + 4);
                    let block = e.mem.alloc(a[2]);
                    let bytes = e.mem.bytes(old, size);
                    e.mem.write(block, &bytes);
                    e.mem.set_u32(a[1], block);
                    e.mem.set_u32(a[1] + 8, a[2]);
                    Ret::default()
                });
                e.register_double(0x00cb_10d0, |e, a| Ret {
                    eax: e.mem.cstr(a[0]).len() as u32,
                    ..Ret::default()
                });
                e.register_double(0x00d2_caa0, |e, a| {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                    Ret::default()
                });
                e.register_double(0x00d6_1480, |e, a| {
                    let text = e.mem.cstr(e.mem.u32(a[0]));
                    let needle = e.mem.cstr(a[1]);
                    let start = a[2] as usize;
                    let hit = text.get(start..).and_then(|tail| {
                        tail.windows(needle.len())
                            .position(|w| w == needle.as_slice())
                    });
                    Ret {
                        eax: hit.map_or(u32::MAX, |p| (p + start) as u32),
                        ..Ret::default()
                    }
                });
                e.register_double(0x00d6_1b80, |e, a| {
                    let size = e.mem.u32(a[1] + 4);
                    let bytes = e.mem.bytes(e.mem.u32(a[1]), size);
                    e.mem.write(a[0] + 0xc, &bytes);
                    e.mem.set_u32(a[0], a[0] + 0xc);
                    e.mem.set_u32(a[0] + 4, size);
                    e.mem.set_u32(a[0] + 8, 0x8000_0080);
                    Ret::default()
                });
                e.register_double(0x00d6_1cc0, |e, a| {
                    let data = e.mem.u32(a[0]);
                    e.mem.set_u8(data, 0);
                    e.mem.set_u32(a[0] + 4, 1);
                    Ret::default()
                });
                let buffer = buffer_with(e, b"a--b--c", 16, 0x8000_0000);
                let words = e.mem.alloc(0x40);
                e.mem.set_cstr(words, b"--");
                e.mem.set_cstr(words + 0x20, b"+");

                args![buffer, words, words + 0x20, 1u32-case.word(0)].to_vec()
            })
            .goes_by_address(&[0x00cb_10d0,0x00d6_1480,0x00c8_5750]).run()
            .assert_same();
    }
}
mod support_94_draw_triangle_normals_triangle_display {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::array_growth_helpers::support_94_draw_triangle_normals_triangle_display;
    const ANGLE_TABLE: u32 = 0x0126_9210;

    const ARC_STEPS: u32 = 0x0102_0758;

    const DEBUG_TAG: u32 = 0x0126_8fbc;

    const DOT_LIMIT: u32 = 0x010d_1640;

    const EDGE_FRACTION: u32 = 0x010d_1648;

    const HALF_FLOAT: u32 = 0x0101_6248;

    const ONES: u32 = 0x010e_c7f0;

    const SIGN_MASK: u32 = 0x010c_4c00;

    const THIRD_FLOAT: u32 = 0x0106_c2e0;

    const THREE_FLOAT: u32 = 0x0101_7718;

    const ZERO_FLOAT: u32 = 0x0101_1d78;

    fn store_lanes(e: &mut Engine, at: u32, value: Lanes) {
        for (lane, word) in value.into_iter().enumerate() {
            e.mem
                .set_u32(at.wrapping_add(lane as u32 * 4), word.to_bits());
        }
    }

    type Lanes = [f32; 4];

    #[test]
    fn draw_triangle_normals() {
        Diff::new(entry!(
            0x00d6_2780,
            support_94_draw_triangle_normals_triangle_display::draw_triangle_normals(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let kind = 0u8;
            let sine = 0.0f32;
            let cosine = 1.0f32;
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(ZERO_FLOAT, 0.0);
            e.mem.set_f32(THREE_FLOAT, 3.0);
            e.mem.set_f32(HALF_FLOAT, 0.5);
            e.mem.set_f32(THIRD_FLOAT, f32::from_bits(0x3eaa_aaab));
            e.mem.set_f32(EDGE_FRACTION, f32::from_bits(0x3ef5_c28f));
            for lane in 0..4 {
                e.mem.set_f32(ONES + lane * 4, 1.0);
            }
            for (lane, bits) in [0x8000_0000u32, 0x8000_0000, 0x8000_0000, 0]
                .into_iter()
                .enumerate()
            {
                e.mem.set_u32(SIGN_MASK + lane as u32 * 4, bits);
            }
            e.mem
                .set_f64(DOT_LIMIT, f64::from_bits(0xbfef_5c29_0000_0000));
            e.mem.set_f64(ARC_STEPS, 10.0);
            e.mem.set_u32(DEBUG_TAG, 0x7e57);
            e.mem.set_f32(ANGLE_TABLE + u32::from(kind) * 4, sine);
            e.mem.set_f32(ANGLE_TABLE + u32::from(kind) * 4 + 4, cosine);
            e.register_double(0x0900_0171, |_, _| Ret::default());
            let display_vtable = e.mem.alloc(0x40);
            e.mem.set_u32(display_vtable + 0x24, 0x0900_0171);
            let display = e.mem.alloc(0x20);
            e.mem.set_u32(display, display_vtable);
            let holder = e.mem.alloc(0x20);
            e.mem.set_u32(holder, display);
            let this = holder + 0x10;

            let container_vtable = e.mem.alloc(0x20);
            for (slot, double) in [
                (8u32, 0x0900_0172u32),
                (0xc, 0x0900_0173),
                (0x14, 0x0900_0174),
            ] {
                e.mem.set_u32(container_vtable + slot, double);
            }
            let owner = e.mem.alloc(0x40);
            e.mem.set_u32(owner + 0x10, container_vtable);
            let body = e.mem.alloc(0x40);
            e.mem.set_u32(body + 0xc, 0xa);
            e.mem.set_u32(body + 0x34, owner);
            let entity = e.mem.alloc(0x140);
            e.mem.set_u32(entity + 0x10, body);
            for (row, lanes) in [
                (0xf0u32, [1.0f32, 0.0, 0.0, 0.0]),
                (0x100, [0.0, 1.0, 0.0, 0.0]),
                (0x110, [0.0, 0.0, 1.0, 0.0]),
                (0x120, [0.0, 0.0, 0.0, 1.0]),
            ] {
                store_lanes(e, entity + row, lanes);
            }
            let shape = e.mem.alloc(0x60);
            e.mem.set_u32(shape + 0xc, 3);
            e.mem.set_u8(shape + 0x16, kind);
            e.mem.set_u16(shape + 0x14, 0x1234);
            for (offset, lanes) in [
                (0x20u32, [0.0f32, 0.0, 0.0, 0.0]),
                (0x30, [1.0, 0.0, 0.0, 0.0]),
                (0x40, [0.0, 1.0, 0.0, 0.0]),
            ] {
                store_lanes(e, shape + offset, lanes);
            }
            e.register_double(0x0900_0172, |_, _| Ret {
                eax: 7,
                ..Ret::default()
            });
            e.register_double(0x0900_0173, |_, _| Ret {
                eax: 0xffff_ffff,
                ..Ret::default()
            });
            e.register_double(0x0900_0174, move |_, _| Ret {
                eax: shape,
                ..Ret::default()
            });

            let list = e.mem.alloc(0x10);
            let items = e.mem.alloc(8);
            e.mem.set_u32(items, entity);
            e.mem.set_u32(list + 8, items);
            e.mem.set_u32(list + 0xc, 1);
            e.register_double(0x00c9_29e0, move |_, _| Ret {
                eax: list,
                ..Ret::default()
            });
            for address in [0x00c9_1180, 0x00c9_05b0, 0x00c9_1190] {
                e.register_double(address, |_, _| Ret::default());
            }
            let variation = case.word(0);
            e.register_double(0x00dd_d620, move |e, a| {
                store_lanes(e, a[3], [0.0, 0.0, 1.0 + variation as f32 * 0.25, 0.0]);
                Ret::default()
            });
            e.register_double(0x00dd_cdf0, |_, _| Ret::default());

            e.set_global(0x0126_835c, 3u32);
            let stream = e.mem.alloc(0x40);
            let records = e.mem.alloc(0x40);
            e.mem.set_u32(stream + 4, records);
            e.mem.set_u32(stream + 0xc, records);
            e.register_double(0x00fd_f044, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });

            args![this, 0x5000u32].to_vec()
        })
        .goes_by_address(&[
            0x00c9_1180,
            0x00c9_29e0,
            0x00dd_d620,
            0x00dd_cdf0,
            0x00c9_1190,
        ])
        .run()
        .assert_same();
    }
}
