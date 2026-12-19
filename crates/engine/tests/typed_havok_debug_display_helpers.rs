//! Differential fixtures for Havok debug display helpers.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
mod support_99_entries_are_found_by_text_with_null_matching_the_empty_one_conversion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::debug_display_helpers::support_99_entries_are_found_by_text_with_null_matching_the_empty_one_conversion;
    use std::rc::Rc;
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

    const STRING_COMPARE: u32 = 0x00cb_0fa0;

    fn table(e: &mut Engine) -> (u32, Log) {
        let this = e.mem.alloc(0x40);
        let entries = e.mem.alloc(0x30);
        let alpha = e.mem.alloc(8);
        e.mem.set_cstr(alpha, b"alpha");
        let beta = e.mem.alloc(8);
        e.mem.set_cstr(beta, b"beta");
        e.mem.set_u32(entries, alpha | 1);
        e.mem.set_u32(entries + 0xc, beta);
        e.mem.set_u32(entries + 0x18, 0);
        for (i, f) in [0x0079_0100u32, 0x0079_0200, 0x0079_0300]
            .into_iter()
            .enumerate()
        {
            e.mem.set_u32(entries + 0xc * i as u32 + 4, f);
            let add = 100 * (i as u32 + 1);
            e.register_double(f, move |_, a| Ret {
                eax: a[0] + add,
                ..Ret::default()
            });
        }
        let section = e.mem.alloc(8);
        e.mem.set_u32(this + 0xc, entries);
        e.mem.set_u32(this + 0x10, 3);
        e.mem.set_u32(this + 0x18, section);
        let log: Log = Rc::default();
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, vec![a[0]]));
                Ret::default()
            });
        }
        e.register(STRING_COMPARE, |e, a| {
            let (x, y) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
            Ret {
                eax: u32::from(x != y),
                ..Ret::default()
            }
        });
        (this, log)
    }

    type Log = crate::Observations<(&'static str, Vec<u32>)>;

    #[test]
    fn entries_are_found_by_text_with_null_matching_the_empty_one() {
        Diff::new(
            entry!(0x00dd_9270, support_99_entries_are_found_by_text_with_null_matching_the_empty_one_conversion::entries_are_found_by_text_with_null_matching_the_empty_one(u32, u32) -> i32),
        )

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let (this, _) = table(e);
                args![this, case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_99_forward_process_coordinates_dispatch_memory {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::debug_display_helpers::support_99_forward_process_coordinates_dispatch_memory;
    use engine_typed::havok::HAVOK;
    #[test]
    fn forward_process_coordinates() {
        Diff::new(entry!(0x00dd_c9c0, support_99_forward_process_coordinates_dispatch_memory::forward_process_coordinates(Ptr, u32, u32, u32, f32, f32, f32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let table = e.mem.alloc(0x20);
                let object = e.mem.alloc(8);
                e.mem.set_u32(object, table);
                e.mem.set_u32(table + 0x18, 0x0800_0010);
                e.register_double(0x0800_0010, |_, _| Ret {
                    eax: 0x512,
                    ..Ret::default()
                });
                let base = e.mem.alloc(12);
                e.mem.set_u32(base, object);
                args![
                    base + 8u32,
                    1u32,
                    2u32,
                    3u32,
                    1.25f32,
                    2.0f32,
                    -0.5f32 + case.word(0) as f32 * 0.25,
                    4u32
                ]
                .to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_99_a_block_with_all_its_elements_free_is_taken_whole_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::debug_display_helpers::support_99_a_block_with_all_its_elements_free_is_taken_whole_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const QUICK_SORT: u32 = 0x00dd_7d00;

    fn free_list(e: &mut Engine, count: u32) -> (u32, u32, u32) {
        let this = e.mem.alloc(0x40);
        let block = e.mem.alloc(0x10);
        let start = e.mem.alloc(0x10 * count.max(1) + 0x40);
        e.mem.set_u32(this + 4, 0x10);
        e.mem.set_u32(block + 8, start);
        e.mem.set_u32(block + 0xc, count);
        (this, block, start)
    }

    #[test]
    fn a_block_with_all_its_elements_free_is_taken_whole() {
        Diff::new(entry!(0x00dd_7b40, support_99_a_block_with_all_its_elements_free_is_taken_whole_dispatch::a_block_with_all_its_elements_free_is_taken_whole(u32, u32) -> u32))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let area = e.mem.alloc(0x100);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router, area);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let sorts: Rc<RefCell<Vec<Vec<u32>>>> = Rc::default();
                let seen = Rc::clone(&sorts);
                e.register_double(QUICK_SORT, move |e, a| {
                    seen.borrow_mut().push(a[1..].to_vec());
                    let mut values: Vec<u32> =
                        (0..=a[2]).map(|i| e.mem.u32(a[0] + 4 * i)).collect();
                    values.sort_unstable();
                    for (i, v) in values.into_iter().enumerate() {
                        e.mem.set_u32(a[0] + 4 * i as u32, v);
                    }
                    Ret::default()
                });
                let (_router, _area, _) = (router, area, sorts);
                let (this, block, start) = free_list(e, 2+case.word(0));

                e.mem.set_u32(this, start + 0x10);
                e.mem.set_u32(start + 0x10, start);
                e.mem.set_u32(start, 0);
                args![this, block].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_99_the_archive_destructor_releases_its_reader_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::debug_display_helpers::support_99_the_archive_destructor_releases_its_reader_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Log = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;

    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

    const STRING_COMPARE: u32 = 0x00cb_0fa0;

    fn table(e: &mut Engine) -> (u32, Log) {
        let this = e.mem.alloc(0x40);
        let entries = e.mem.alloc(0x30);
        let alpha = e.mem.alloc(8);
        e.mem.set_cstr(alpha, b"alpha");
        let beta = e.mem.alloc(8);
        e.mem.set_cstr(beta, b"beta");
        e.mem.set_u32(entries, alpha | 1);
        e.mem.set_u32(entries + 0xc, beta);
        e.mem.set_u32(entries + 0x18, 0);
        for (i, f) in [0x0079_0100u32, 0x0079_0200, 0x0079_0300]
            .into_iter()
            .enumerate()
        {
            e.mem.set_u32(entries + 0xc * i as u32 + 4, f);
            let add = 100 * (i as u32 + 1);
            e.register_double(f, move |_, a| Ret {
                eax: a[0] + add,
                ..Ret::default()
            });
        }
        let section = e.mem.alloc(8);
        e.mem.set_u32(this + 0xc, entries);
        e.mem.set_u32(this + 0x10, 3);
        e.mem.set_u32(this + 0x18, section);
        let log: Log = Rc::default();
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, vec![a[0]]));
                Ret::default()
            });
        }
        e.register(STRING_COMPARE, |e, a| {
            let (x, y) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
            Ret {
                eax: u32::from(x != y),
                ..Ret::default()
            }
        });
        (this, log)
    }

    #[test]
    fn the_function_of_an_entry_is_called_with_the_argument() {
        Diff::new(entry!(0x00dd_92f0, support_99_the_archive_destructor_releases_its_reader_dispatch::the_function_of_an_entry_is_called_with_the_argument(u32, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let (this, _log) = table(e);
                args![this, 1u32, 5u32+case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_99_the_constructor_builds_the_section_and_the_destructor_deletes_it_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::debug_display_helpers::support_99_the_constructor_builds_the_section_and_the_destructor_deletes_it_group;
    use std::cell::Cell;
    use std::rc::Rc;
    const ARCHIVE_IS_OK: u32 = 0x00d6_07e0;

    const ARCHIVE_WRITE_16U: u32 = 0x00d6_0920;

    const ARCHIVE_WRITE_32: u32 = 0x00d6_0940;

    const ARCHIVE_WRITE_32U: u32 = 0x00d6_0960;

    const ARCHIVE_WRITE_64U: u32 = 0x00d6_09a0;

    const ARCHIVE_WRITE_COMMAND: u32 = 0x00d6_05d0;

    const ARCHIVE_WRITE_FLOAT32: u32 = 0x00d6_09c0;

    const ARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const CONVERT_TRANSFORM: u32 = 0x00ce_5300;

    const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;

    const ELEMENT_SIZE: u32 = 0x00dd_a850;

    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const STRING_LENGTH: u32 = 0x00cb_10d0;

    const WRITE_ELEMENT: u32 = 0x00dd_a8c0;

    const WRITE_TRANSFORM: u32 = 0x00dd_a740;

    const WRITE_VECTOR: u32 = 0x00dd_a730;

    const ALLOCATE: u32 = 0x007b_0100;

    struct Env {
        // fixture fields // fixture fields // fixture fields
        _log: Log,

        this: u32,
        _archive: u32,
        _section: u32,
        _ok: Rc<Cell<bool>>,
    }

    const FREE_ARRAY: u32 = 0x007b_0300;

    const FREE_BLOCK: u32 = 0x007b_0200;

    type Log = crate::Observations<(&'static str, Vec<u32>)>;

    fn element_array(e: &mut Engine, elements: &[u32]) -> u32 {
        let data = e.mem.alloc(4 * elements.len().max(1) as u32);
        for (i, v) in elements.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *v);
        }
        let at = e.mem.alloc(16);
        e.mem.set_u32(at, data);
        e.mem.set_u32(at + 4, elements.len() as u32);
        e.mem.set_u32(at + 8, elements.len() as u32);
        at
    }

    #[test]
    fn the_geometry_array_size_is_four_plus_the_element_sizes_and_empty_arrays_count_four() {
        Diff::new(entry!(0x00dd_9d70, support_99_the_constructor_builds_the_section_and_the_destructor_deletes_it_group::the_geometry_array_size_is_four_plus_the_element_sizes_and_empty_arrays_count_four(u32) -> i32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let _env = Env{_log: log,
            this: object + 8,
            _archive: archive,
            _section: section,
            _ok: ok,
        };
        let array = element_array(e, &[3, 4, 5+case.word(0)]);
args![array].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_geometry_array_is_written_inside_its_own_section_visit() {
        Diff::new(entry!(0x00dd_9da0, support_99_the_constructor_builds_the_section_and_the_destructor_deletes_it_group::the_geometry_array_is_written_inside_its_own_section_visit(u32, u32))).goes_by_address(&[0x00dd_a8c0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{_log: log,
            this: object + 8,
            _archive: archive,
            _section: section,
            _ok: ok,
        };
        let array = element_array(e, &[10, 20+case.word(0)]);
        let object = env.this - 8;
args![object, array].to_vec()
}).run().assert_same();
    }
}
mod support_99_the_normal_of_a_triangle_has_unit_length_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::debug_display_helpers::support_99_the_normal_of_a_triangle_has_unit_length_group;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const HALF: u32 = 0x0101_6248;

    const THREE: u32 = 0x0101_7718;

    const ZERO: u32 = 0x0101_1d78;

    pub(crate) fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, lane.to_bits());
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    fn corners(e: &mut Engine) -> u32 {
        let block = e.mem.alloc(0x50);
        let at = block + 0x10;
        store_vec4(e, block, [8.0, 8.0, 8.0, 8.0]);
        store_vec4(e, at, [1.0, 0.0, 0.0, 0.0]);
        store_vec4(e, at + 0x10, [0.0, 1.0, 0.0, 0.0]);
        store_vec4(e, at + 0x20, [0.0, 0.0, 1.0, 0.0]);
        store_vec4(e, at + 0x30, [7.0, 7.0, 7.0, 7.0]);
        at
    }

    const ATAN2_APPROXIMATION: u32 = 0x00cb_ff80;

    #[test]
    fn matching_corners_are_noted_and_new_ones_appended() {
        Diff::new(entry!(0x00dd_d6f0, support_99_the_normal_of_a_triangle_has_unit_length_group::matching_corners_are_noted_and_new_ones_appended(u32, u32, i32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        for page in [0x0101_1000, 0x0101_7000, 0x0101_6000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(ZERO, 0.0);
        e.mem.set_f32(THREE, 3.0);
        e.mem.set_f32(HALF, 0.5);

        let base = corners(e);
        let other = e.mem.alloc(0x30);
        store_vec4(e, other, [0.0, 1.0, 0.0, 0.0]);
        store_vec4(e, other + 0x10, [5.0, 5.0, 5.0, 0.0]);
        store_vec4(e, other + 0x20, [1.0 + case.word(0) as f32 * 0.25, 0.0, 0.0, 0.0]);
        let out = e.mem.alloc(0x80);
        let indices = e.mem.alloc(8);
        e.mem.set_u32(indices, 0xaaaa);
        e.mem.set_u32(indices + 4, 0xbbbb);
args![base, other, 0i32, out, indices].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_angle_comes_from_the_atan_approximation_of_the_two_dot_products() {
        Diff::new(entry!(0x00dd_d7e0, support_99_the_normal_of_a_triangle_has_unit_length_group::the_angle_comes_from_the_atan_approximation_of_the_two_dot_products(u32, u32, u32) -> f64)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        for page in [0x0101_1000, 0x0101_7000, 0x0101_6000] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(ZERO, 0.0);
        e.mem.set_f32(THREE, 3.0);
        e.mem.set_f32(HALF, 0.5);

        let points = e.mem.alloc(0x40);
        for (k, v) in [
            [0.0, 0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0 + case.word(0) as f32 * 0.25, 0.0],
        ]
        .into_iter()
        .enumerate()
        {
            store_vec4(e, points + 0x10 * k as u32, v);
        }
        let log: Rc<RefCell<Vec<Vec<u32>>>> = Rc::default();
        let seen = Rc::clone(&log);
        e.register_double(ATAN2_APPROXIMATION, move |_, a| {
            seen.borrow_mut().push(a.to_vec());
            Ret {
                st0: 0.5,
                ..Ret::default()
            }
        });
        let out = e.mem.alloc(8);
args![points, out, out + 4].to_vec()
}).goes_by_address(&[0x00dd_d620]).run().assert_same();
    }
}
mod support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::debug_display_helpers::support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side_group;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const DETERMINANT_TOLERANCE: u32 = 0x0104_da4c;

    const FACING_LIMIT: u32 = 0x0109_afc4;

    const FAR_DISTANCE: u32 = 0x010b_9be8;

    const LARGEST_FLOAT: u32 = 0x0104_da48;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const NEGATIVE_ZERO: u32 = 0x010c_4990;

    const PAIR_DOT_LIMIT: u32 = 0x0106_b9e8;

    const QUICK_SORT: u32 = 0x00dd_7d00;

    const SIDE_TOLERANCE: u32 = 0x010c_8440;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const SMALLEST_FLOAT: u32 = 0x0104_e148;

    const TIE_TOLERANCE: u32 = 0x0103_2980;

    const WINDOW: u32 = 0x0101_6408;

    const ZERO_FLOAT: u32 = 0x0101_1d78;

    const CONTAINER_FREE: u32 = 0x0076_0100;

    const HEAP_ALLOCATE: u32 = 0x0076_1100;

    const HEAP_FREE: u32 = 0x0076_1200;

    type Log = crate::Observations<(&'static str, Vec<u32>)>;

    fn array(e: &mut Engine, data: u32, count: u32, capacity: u32) -> u32 {
        let at = e.mem.alloc(16);
        e.mem.set_u32(at, data);
        e.mem.set_u32(at + 4, count);
        e.mem.set_u32(at + 8, capacity);
        at
    }

    fn plane_array(e: &mut Engine, planes: &[Vec4]) -> u32 {
        let data = e.mem.alloc(16 * planes.len() as u32 + 16);
        for (i, p) in planes.iter().enumerate() {
            store_vec4(e, data + 16 * i as u32, *p);
        }
        array(e, data, planes.len() as u32, planes.len() as u32)
    }

    pub(crate) fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
        for (i, lane) in v.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, lane.to_bits());
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    const CUBE: [Vec4; 6] = [
        [1.0, 0.0, 0.0, -1.0],
        [-1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, -1.0],
        [0.0, -1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, -1.0],
        [0.0, 0.0, -1.0, 0.0],
    ];

    fn record_array(e: &mut Engine) -> u32 {
        let data = e.mem.alloc(8 * 0x20);
        array(e, data, 0, 8)
    }

    fn vectors_array(e: &mut Engine, list: &[Vec4], capacity: u32) -> u32 {
        let data = e
            .mem
            .alloc(16 * list.len().max(capacity as usize).max(1) as u32);
        for (i, v) in list.iter().enumerate() {
            store_vec4(e, data + 16 * i as u32, *v);
        }
        array(e, data, list.len() as u32, capacity)
    }

    fn edge(e: &mut Engine, i1: u32, i2: u32, point: Vec4, direction: Vec4) -> u32 {
        let at = e.mem.alloc(0x20);
        let vertex = e.mem.alloc(0x20);
        store_vec4(e, vertex, point);
        e.mem.set_u32(at, i1);
        e.mem.set_u32(at + 4, i2);
        e.mem.set_u32(at + 8, vertex);
        store_vec4(e, at + 0x10, direction);
        at
    }

    fn keyed_object(e: &mut Engine, keys: &[u32]) -> u32 {
        let this = e.mem.alloc(0x10);
        let key_data = e.mem.alloc(4 * keys.len() as u32 + 4);
        let records = e.mem.alloc(0x48 * keys.len() as u32 + 8);
        for (i, key) in keys.iter().enumerate() {
            e.mem.set_u32(key_data + 4 * i as u32, *key);
            e.mem.set_u32(records + 0x48 * i as u32, 0x1000 + *key);
            e.mem
                .set_u32(records + 0x48 * i as u32 + 0x44, 0x2000 + *key);
        }
        e.mem.set_u32(this, key_data);
        e.mem.set_u32(this + 4, records);
        e.mem.set_u32(this + 8, keys.len() as u32);
        this
    }

    fn free_list(e: &mut Engine, valid: bool) -> (u32, u32) {
        let this = e.mem.alloc(0x40);
        let block = e.mem.alloc(0x10);
        let start = e.mem.alloc(0x100);
        e.mem.set_u32(block + 8, start);
        e.mem.set_u32(block + 0xc, 8);
        e.mem.set_u32(this + 4, 0x10);
        e.mem.set_u32(this + 0xc, block);
        e.mem.set_u32(this + 0x18, 8);
        e.put_vtable(0x0077_0000, &[0, 0, 0, 0x0077_0100]);
        let checker = e.mem.alloc(8);
        e.mem.set_u32(checker, 0x0077_0000);
        e.mem.set_u32(this + 0x30, checker);
        e.register_double(0x0077_0100, move |e, a| {
            e.mem.set_u8(a[1], u8::from(valid));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        (this, start)
    }

    #[test]
    fn the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side() {
        Diff::new(entry!(0x00dd_62e0, support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side_group::the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side(u32, i32, i32, i32, u32))).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        for page in [
            0x010c_4000,
            0x0101_1000,
            0x0104_d000,
            0x0104_e000,
            0x010c_8000,
            0x010b_9000,
            0x010c_7000,
            0x0109_a000,
            0x0103_2000,
            0x0106_b000,
            0x0101_6000,
        ] {
            e.map(page, 0x1000);
        }
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        e.mem.set_u32(NEGATIVE_ZERO, 0x8000_0000);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(DETERMINANT_TOLERANCE, f32::EPSILON);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(SIDE_TOLERANCE, -f32::EPSILON);
        e.mem.set_f32(FAR_DISTANCE, -100000.0);
        e.mem.set_f32(FACING_LIMIT, 1e-8);
        e.mem.set_f64(TIE_TOLERANCE, 0.0001);
        e.mem.set_f64(PAIR_DOT_LIMIT, 0.9);
        e.mem.set_f64(WINDOW, 0.01);
        let log: Log = Rc::default();
        e.put_vtable(0x0076_0000, &[0, 0, 0, 0, CONTAINER_FREE]);
        let container = e.mem.alloc(8);
        e.mem.set_u32(container, 0x0076_0000);
        e.put_vtable(0x0076_2000, &[0, HEAP_ALLOCATE, HEAP_FREE]);
        let heap = e.mem.alloc(8);
        e.mem.set_u32(heap, 0x0076_2000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, container);
        e.mem.set_u32(router + 0x14, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONTAINER_FREE, move |_, a| {
            seen.borrow_mut().push(("free", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", vec![a[1]]));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_FREE, move |_, a| {
            seen.borrow_mut().push(("release", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {

            seen.borrow_mut().push(("more", vec![a[2]]));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |_, a| {
            seen.borrow_mut().push(("reserve", vec![a[2], a[3]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(QUICK_SORT, move |e, a| {
            seen.borrow_mut().push(("sort", vec![a[1], a[2], a[3]]));
            let mut pointers: Vec<(u32, u32)> = (0..=a[2])
                .map(|i| {
                    let p = e.mem.u32(a[0] + 4 * i);
                    (e.mem.u32(p), p)
                })
                .collect();
            pointers.sort_by_key(|p| p.0);
            for (i, (_, p)) in pointers.into_iter().enumerate() {
                e.mem.set_u32(a[0] + 4 * i as u32, p);
            }
            Ret::default()
        });

        let planes = plane_array(
            e,
            &[
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, -1.0 + case.word(0) as f32 * 0.25, 0.0],
            ],
        );
        let out = e.mem.alloc(16);
args![planes, 0i32, 1i32, 2i32, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn three_planes_meet_in_a_point_and_parallel_ones_do_not() {
        Diff::new(entry!(0x00dd_6380, support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side_group::three_planes_meet_in_a_point_and_parallel_ones_do_not(u32, i32, i32, i32, u32) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        for page in [
            0x010c_4000,
            0x0101_1000,
            0x0104_d000,
            0x0104_e000,
            0x010c_8000,
            0x010b_9000,
            0x010c_7000,
            0x0109_a000,
            0x0103_2000,
            0x0106_b000,
            0x0101_6000,
        ] {
            e.map(page, 0x1000);
        }
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        e.mem.set_u32(NEGATIVE_ZERO, 0x8000_0000);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(DETERMINANT_TOLERANCE, f32::EPSILON);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(SIDE_TOLERANCE, -f32::EPSILON);
        e.mem.set_f32(FAR_DISTANCE, -100000.0);
        e.mem.set_f32(FACING_LIMIT, 1e-8);
        e.mem.set_f64(TIE_TOLERANCE, 0.0001);
        e.mem.set_f64(PAIR_DOT_LIMIT, 0.9);
        e.mem.set_f64(WINDOW, 0.01 + case.word(0) as f64 * 0.005);
        let log: Log = Rc::default();
        e.put_vtable(0x0076_0000, &[0, 0, 0, 0, CONTAINER_FREE]);
        let container = e.mem.alloc(8);
        e.mem.set_u32(container, 0x0076_0000);
        e.put_vtable(0x0076_2000, &[0, HEAP_ALLOCATE, HEAP_FREE]);
        let heap = e.mem.alloc(8);
        e.mem.set_u32(heap, 0x0076_2000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, container);
        e.mem.set_u32(router + 0x14, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONTAINER_FREE, move |_, a| {
            seen.borrow_mut().push(("free", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", vec![a[1]]));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_FREE, move |_, a| {
            seen.borrow_mut().push(("release", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {

            seen.borrow_mut().push(("more", vec![a[2]]));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |_, a| {
            seen.borrow_mut().push(("reserve", vec![a[2], a[3]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(QUICK_SORT, move |e, a| {
            seen.borrow_mut().push(("sort", vec![a[1], a[2], a[3]]));
            let mut pointers: Vec<(u32, u32)> = (0..=a[2])
                .map(|i| {
                    let p = e.mem.u32(a[0] + 4 * i);
                    (e.mem.u32(p), p)
                })
                .collect();
            pointers.sort_by_key(|p| p.0);
            for (i, (_, p)) in pointers.into_iter().enumerate() {
                e.mem.set_u32(a[0] + 4 * i as u32, p);
            }
            Ret::default()
        });

        let planes = plane_array(e, &CUBE);
        let out = e.mem.alloc(0x20);
args![planes, 0i32, 2i32, 4i32, out].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_two_ends_of_an_edge_are_found_along_the_direction() {
        Diff::new(entry!(0x00dd_6510, support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side_group::the_two_ends_of_an_edge_are_found_along_the_direction(u32, u32, i32, i32, u32, u32) -> u32)).goes_by_address(&[0x00dd_6380]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        for page in [
            0x010c_4000,
            0x0101_1000,
            0x0104_d000,
            0x0104_e000,
            0x010c_8000,
            0x010b_9000,
            0x010c_7000,
            0x0109_a000,
            0x0103_2000,
            0x0106_b000,
            0x0101_6000,
        ] {
            e.map(page, 0x1000);
        }
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        e.mem.set_u32(NEGATIVE_ZERO, 0x8000_0000);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(DETERMINANT_TOLERANCE, f32::EPSILON);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(SIDE_TOLERANCE, -f32::EPSILON);
        e.mem.set_f32(FAR_DISTANCE, -100000.0);
        e.mem.set_f32(FACING_LIMIT, 1e-8);
        e.mem.set_f64(TIE_TOLERANCE, 0.0001);
        e.mem.set_f64(PAIR_DOT_LIMIT, 0.9);
        e.mem.set_f64(WINDOW, 0.01);
        let log: Log = Rc::default();
        e.put_vtable(0x0076_0000, &[0, 0, 0, 0, CONTAINER_FREE]);
        let container = e.mem.alloc(8);
        e.mem.set_u32(container, 0x0076_0000);
        e.put_vtable(0x0076_2000, &[0, HEAP_ALLOCATE, HEAP_FREE]);
        let heap = e.mem.alloc(8);
        e.mem.set_u32(heap, 0x0076_2000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, container);
        e.mem.set_u32(router + 0x14, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONTAINER_FREE, move |_, a| {
            seen.borrow_mut().push(("free", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", vec![a[1]]));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_FREE, move |_, a| {
            seen.borrow_mut().push(("release", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {

            seen.borrow_mut().push(("more", vec![a[2]]));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |_, a| {
            seen.borrow_mut().push(("reserve", vec![a[2], a[3]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(QUICK_SORT, move |e, a| {
            seen.borrow_mut().push(("sort", vec![a[1], a[2], a[3]]));
            let mut pointers: Vec<(u32, u32)> = (0..=a[2])
                .map(|i| {
                    let p = e.mem.u32(a[0] + 4 * i);
                    (e.mem.u32(p), p)
                })
                .collect();
            pointers.sort_by_key(|p| p.0);
            for (i, (_, p)) in pointers.into_iter().enumerate() {
                e.mem.set_u32(a[0] + 4 * i as u32, p);
            }
            Ret::default()
        });

        let planes = plane_array(e, &CUBE);
        let direction = e.mem.alloc(16);
        store_vec4(e, direction, [0.0, 0.0, 1.0 + case.word(0) as f32 * 0.25, 0.0]);
        let out_a = e.mem.alloc(0x20);
        let out_b = e.mem.alloc(0x20);
args![direction, planes, 0i32, 2i32, out_b, out_a].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_nearest_plane_along_the_direction_gives_the_vertex_record() {
        Diff::new(entry!(0x00dd_66d0, support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side_group::the_nearest_plane_along_the_direction_gives_the_vertex_record(u32, u32, u32, i32, i32, u32, u32) -> u32)).goes_by_address(&[0x00dd_6380,0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        for page in [
            0x010c_4000,
            0x0101_1000,
            0x0104_d000,
            0x0104_e000,
            0x010c_8000,
            0x010b_9000,
            0x010c_7000,
            0x0109_a000,
            0x0103_2000,
            0x0106_b000,
            0x0101_6000,
        ] {
            e.map(page, 0x1000);
        }
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        e.mem.set_u32(NEGATIVE_ZERO, 0x8000_0000);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(DETERMINANT_TOLERANCE, f32::EPSILON);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(SIDE_TOLERANCE, -f32::EPSILON);
        e.mem.set_f32(FAR_DISTANCE, -100000.0);
        e.mem.set_f32(FACING_LIMIT, 1e-8);
        e.mem.set_f64(TIE_TOLERANCE, 0.0001);
        e.mem.set_f64(PAIR_DOT_LIMIT, 0.9);
        e.mem.set_f64(WINDOW, 0.01);
        let log: Log = Rc::default();
        e.put_vtable(0x0076_0000, &[0, 0, 0, 0, CONTAINER_FREE]);
        let container = e.mem.alloc(8);
        e.mem.set_u32(container, 0x0076_0000);
        e.put_vtable(0x0076_2000, &[0, HEAP_ALLOCATE, HEAP_FREE]);
        let heap = e.mem.alloc(8);
        e.mem.set_u32(heap, 0x0076_2000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, container);
        e.mem.set_u32(router + 0x14, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONTAINER_FREE, move |_, a| {
            seen.borrow_mut().push(("free", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", vec![a[1]]));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_FREE, move |_, a| {
            seen.borrow_mut().push(("release", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {

            seen.borrow_mut().push(("more", vec![a[2]]));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |_, a| {
            seen.borrow_mut().push(("reserve", vec![a[2], a[3]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(QUICK_SORT, move |e, a| {
            seen.borrow_mut().push(("sort", vec![a[1], a[2], a[3]]));
            let mut pointers: Vec<(u32, u32)> = (0..=a[2])
                .map(|i| {
                    let p = e.mem.u32(a[0] + 4 * i);
                    (e.mem.u32(p), p)
                })
                .collect();
            pointers.sort_by_key(|p| p.0);
            for (i, (_, p)) in pointers.into_iter().enumerate() {
                e.mem.set_u32(a[0] + 4 * i as u32, p);
            }
            Ret::default()
        });

        let planes = plane_array(e, &CUBE);
        let direction = e.mem.alloc(16);
        store_vec4(e, direction, [0.0, 0.0, 1.0, 0.0]);
        let point = e.mem.alloc(16);
        store_vec4(e, point, [0.5, 0.5, 0.5, 7.0 + case.word(0) as f32 * 0.25]);
        let flag = e.mem.alloc(8);
        let results = record_array(e);
args![flag, direction, planes, 0i32, 2i32, point, results].to_vec()
}).run().assert_same();
    }

    #[test]
    fn vertices_within_the_tolerance_of_a_kept_one_are_dropped() {
        Diff::new(entry!(0x00dd_68d0, support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side_group::vertices_within_the_tolerance_of_a_kept_one_are_dropped(f32, u32, u32))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        for page in [
            0x010c_4000,
            0x0101_1000,
            0x0104_d000,
            0x0104_e000,
            0x010c_8000,
            0x010b_9000,
            0x010c_7000,
            0x0109_a000,
            0x0103_2000,
            0x0106_b000,
            0x0101_6000,
        ] {
            e.map(page, 0x1000);
        }
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        e.mem.set_u32(NEGATIVE_ZERO, 0x8000_0000);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(DETERMINANT_TOLERANCE, f32::EPSILON);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(SIDE_TOLERANCE, -f32::EPSILON);
        e.mem.set_f32(FAR_DISTANCE, -100000.0);
        e.mem.set_f32(FACING_LIMIT, 1e-8);
        e.mem.set_f64(TIE_TOLERANCE, 0.0001);
        e.mem.set_f64(PAIR_DOT_LIMIT, 0.9);
        e.mem.set_f64(WINDOW, 0.01);
        let log: Log = Rc::default();
        e.put_vtable(0x0076_0000, &[0, 0, 0, 0, CONTAINER_FREE]);
        let container = e.mem.alloc(8);
        e.mem.set_u32(container, 0x0076_0000);
        e.put_vtable(0x0076_2000, &[0, HEAP_ALLOCATE, HEAP_FREE]);
        let heap = e.mem.alloc(8);
        e.mem.set_u32(heap, 0x0076_2000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, container);
        e.mem.set_u32(router + 0x14, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONTAINER_FREE, move |_, a| {
            seen.borrow_mut().push(("free", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", vec![a[1]]));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_FREE, move |_, a| {
            seen.borrow_mut().push(("release", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {

            seen.borrow_mut().push(("more", vec![a[2]]));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |_, a| {
            seen.borrow_mut().push(("reserve", vec![a[2], a[3]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(QUICK_SORT, move |e, a| {
            seen.borrow_mut().push(("sort", vec![a[1], a[2], a[3]]));
            let mut pointers: Vec<(u32, u32)> = (0..=a[2])
                .map(|i| {
                    let p = e.mem.u32(a[0] + 4 * i);
                    (e.mem.u32(p), p)
                })
                .collect();
            pointers.sort_by_key(|p| p.0);
            for (i, (_, p)) in pointers.into_iter().enumerate() {
                e.mem.set_u32(a[0] + 4 * i as u32, p);
            }
            Ret::default()
        });

        let list = vectors_array(
            e,
            &[
                [0.0, 0.0, 0.0, 0.0],
                [0.001, 0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0, 0.0],
                [1.002, 0.0, 0.0, 0.0],
                [5.0, 5.0, 5.0 + case.word(0) as f32 * 0.25, 0.0],
            ],
            8,
        );
        let count = e.mem.alloc(4);
args![1e-4f32, list, count].to_vec()
}).run().assert_same();
    }

    #[test]
    fn a_known_edge_ends_the_walk_at_once() {
        Diff::new(entry!(0x00dd_6a10, support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side_group::a_known_edge_ends_the_walk_at_once(u32, u32, u32, u32))).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        for page in [
            0x010c_4000,
            0x0101_1000,
            0x0104_d000,
            0x0104_e000,
            0x010c_8000,
            0x010b_9000,
            0x010c_7000,
            0x0109_a000,
            0x0103_2000,
            0x0106_b000,
            0x0101_6000,
        ] {
            e.map(page, 0x1000);
        }
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        e.mem.set_u32(NEGATIVE_ZERO, 0x8000_0000);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(DETERMINANT_TOLERANCE, f32::EPSILON);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(SIDE_TOLERANCE, -f32::EPSILON);
        e.mem.set_f32(FAR_DISTANCE, -100000.0);
        e.mem.set_f32(FACING_LIMIT, 1e-8);
        e.mem.set_f64(TIE_TOLERANCE, 0.0001);
        e.mem.set_f64(PAIR_DOT_LIMIT, 0.9);
        e.mem.set_f64(WINDOW, 0.01 + case.word(0) as f64 * 0.005);
        let log: Log = Rc::default();
        e.put_vtable(0x0076_0000, &[0, 0, 0, 0, CONTAINER_FREE]);
        let container = e.mem.alloc(8);
        e.mem.set_u32(container, 0x0076_0000);
        e.put_vtable(0x0076_2000, &[0, HEAP_ALLOCATE, HEAP_FREE]);
        let heap = e.mem.alloc(8);
        e.mem.set_u32(heap, 0x0076_2000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, container);
        e.mem.set_u32(router + 0x14, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONTAINER_FREE, move |_, a| {
            seen.borrow_mut().push(("free", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", vec![a[1]]));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_FREE, move |_, a| {
            seen.borrow_mut().push(("release", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {

            seen.borrow_mut().push(("more", vec![a[2]]));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |_, a| {
            seen.borrow_mut().push(("reserve", vec![a[2], a[3]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(QUICK_SORT, move |e, a| {
            seen.borrow_mut().push(("sort", vec![a[1], a[2], a[3]]));
            let mut pointers: Vec<(u32, u32)> = (0..=a[2])
                .map(|i| {
                    let p = e.mem.u32(a[0] + 4 * i);
                    (e.mem.u32(p), p)
                })
                .collect();
            pointers.sort_by_key(|p| p.0);
            for (i, (_, p)) in pointers.into_iter().enumerate() {
                e.mem.set_u32(a[0] + 4 * i as u32, p);
            }
            Ret::default()
        });

        let planes = plane_array(e, &CUBE);
        let known = edge(e, 5, 7, [0.0; 4], [0.0; 4]);
        let data = e.mem.alloc(8 * 0x20);
        let edges = array(e, data, 1, 8);
        for word in 0..8 {
            let value = e.mem.u32(known + 4 * word);
            e.mem.set_u32(data + 4 * word, value);
        }
        let results = vectors_array(e, &[], 8);
        let same_reversed = edge(e, 7, 5, [0.0; 4], [0.0; 4]);
args![same_reversed, planes, edges, results].to_vec()
}).run().assert_same();
    }

    #[test]
    fn the_first_edge_of_the_cube_is_found_from_the_planes() {
        Diff::new(entry!(0x00dd_6c10, support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side_group::the_first_edge_of_the_cube_is_found_from_the_planes(u32, u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00c8_5750,0x00dd_6510]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        for page in [
            0x010c_4000,
            0x0101_1000,
            0x0104_d000,
            0x0104_e000,
            0x010c_8000,
            0x010b_9000,
            0x010c_7000,
            0x0109_a000,
            0x0103_2000,
            0x0106_b000,
            0x0101_6000,
        ] {
            e.map(page, 0x1000);
        }
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        e.mem.set_u32(NEGATIVE_ZERO, 0x8000_0000);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(DETERMINANT_TOLERANCE, f32::EPSILON);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(SIDE_TOLERANCE, -f32::EPSILON);
        e.mem.set_f32(FAR_DISTANCE, -100000.0);
        e.mem.set_f32(FACING_LIMIT, 1e-8);
        e.mem.set_f64(TIE_TOLERANCE, 0.0001);
        e.mem.set_f64(PAIR_DOT_LIMIT, 0.9);
        e.mem.set_f64(WINDOW, 0.01 + case.word(0) as f64 * 0.005);
        let log: Log = Rc::default();
        e.put_vtable(0x0076_0000, &[0, 0, 0, 0, CONTAINER_FREE]);
        let container = e.mem.alloc(8);
        e.mem.set_u32(container, 0x0076_0000);
        e.put_vtable(0x0076_2000, &[0, HEAP_ALLOCATE, HEAP_FREE]);
        let heap = e.mem.alloc(8);
        e.mem.set_u32(heap, 0x0076_2000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, container);
        e.mem.set_u32(router + 0x14, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONTAINER_FREE, move |_, a| {
            seen.borrow_mut().push(("free", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", vec![a[1]]));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_FREE, move |_, a| {
            seen.borrow_mut().push(("release", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {

            seen.borrow_mut().push(("more", vec![a[2]]));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |_, a| {
            seen.borrow_mut().push(("reserve", vec![a[2], a[3]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(QUICK_SORT, move |e, a| {
            seen.borrow_mut().push(("sort", vec![a[1], a[2], a[3]]));
            let mut pointers: Vec<(u32, u32)> = (0..=a[2])
                .map(|i| {
                    let p = e.mem.u32(a[0] + 4 * i);
                    (e.mem.u32(p), p)
                })
                .collect();
            pointers.sort_by_key(|p| p.0);
            for (i, (_, p)) in pointers.into_iter().enumerate() {
                e.mem.set_u32(a[0] + 4 * i as u32, p);
            }
            Ret::default()
        });

        let planes = plane_array(e, &CUBE);
        let out_i = e.mem.alloc(4);
        let out_j = e.mem.alloc(4);
        let out_a = e.mem.alloc(0x20);
        let out_b = e.mem.alloc(0x20);
args![planes, out_i, out_j, out_a, out_b].to_vec()
}).run().assert_same();
    }

    #[test]
    fn keys_and_records_are_sorted_together() {
        Diff::new(entry!(0x00dd_6f20, support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side_group::keys_and_records_are_sorted_together(u32))).goes_by_address(&[0x00c8_5750,0x00dd_7d00]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        for page in [
            0x010c_4000,
            0x0101_1000,
            0x0104_d000,
            0x0104_e000,
            0x010c_8000,
            0x010b_9000,
            0x010c_7000,
            0x0109_a000,
            0x0103_2000,
            0x0106_b000,
            0x0101_6000,
        ] {
            e.map(page, 0x1000);
        }
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        e.mem.set_u32(NEGATIVE_ZERO, 0x8000_0000);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(DETERMINANT_TOLERANCE, f32::EPSILON);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(SIDE_TOLERANCE, -f32::EPSILON);
        e.mem.set_f32(FAR_DISTANCE, -100000.0);
        e.mem.set_f32(FACING_LIMIT, 1e-8);
        e.mem.set_f64(TIE_TOLERANCE, 0.0001);
        e.mem.set_f64(PAIR_DOT_LIMIT, 0.9);
        e.mem.set_f64(WINDOW, 0.01 + case.word(0) as f64 * 0.005);
        let log: Log = Rc::default();
        e.put_vtable(0x0076_0000, &[0, 0, 0, 0, CONTAINER_FREE]);
        let container = e.mem.alloc(8);
        e.mem.set_u32(container, 0x0076_0000);
        e.put_vtable(0x0076_2000, &[0, HEAP_ALLOCATE, HEAP_FREE]);
        let heap = e.mem.alloc(8);
        e.mem.set_u32(heap, 0x0076_2000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, container);
        e.mem.set_u32(router + 0x14, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONTAINER_FREE, move |_, a| {
            seen.borrow_mut().push(("free", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", vec![a[1]]));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_FREE, move |_, a| {
            seen.borrow_mut().push(("release", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {

            seen.borrow_mut().push(("more", vec![a[2]]));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |_, a| {
            seen.borrow_mut().push(("reserve", vec![a[2], a[3]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(QUICK_SORT, move |e, a| {
            seen.borrow_mut().push(("sort", vec![a[1], a[2], a[3]]));
            let mut pointers: Vec<(u32, u32)> = (0..=a[2])
                .map(|i| {
                    let p = e.mem.u32(a[0] + 4 * i);
                    (e.mem.u32(p), p)
                })
                .collect();
            pointers.sort_by_key(|p| p.0);
            for (i, (_, p)) in pointers.into_iter().enumerate() {
                e.mem.set_u32(a[0] + 4 * i as u32, p);
            }
            Ret::default()
        });

        let this = keyed_object(e, &[30, 10, 20]);
        let _old_keys = e.mem.u32(this);
        let _old_records = e.mem.u32(this + 4);
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn keys_found_in_the_other_object_are_cleared_after_sorting_both() {
        Diff::new(entry!(0x00dd_7090, support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side_group::keys_found_in_the_other_object_are_cleared_after_sorting_both(u32, u32))).goes_by_address(&[0x00dd_6f20]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        for page in [
            0x010c_4000,
            0x0101_1000,
            0x0104_d000,
            0x0104_e000,
            0x010c_8000,
            0x010b_9000,
            0x010c_7000,
            0x0109_a000,
            0x0103_2000,
            0x0106_b000,
            0x0101_6000,
        ] {
            e.map(page, 0x1000);
        }
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        e.mem.set_u32(NEGATIVE_ZERO, 0x8000_0000);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(DETERMINANT_TOLERANCE, f32::EPSILON);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(SIDE_TOLERANCE, -f32::EPSILON);
        e.mem.set_f32(FAR_DISTANCE, -100000.0);
        e.mem.set_f32(FACING_LIMIT, 1e-8);
        e.mem.set_f64(TIE_TOLERANCE, 0.0001);
        e.mem.set_f64(PAIR_DOT_LIMIT, 0.9);
        e.mem.set_f64(WINDOW, 0.01 + case.word(0) as f64 * 0.005);
        let log: Log = Rc::default();
        e.put_vtable(0x0076_0000, &[0, 0, 0, 0, CONTAINER_FREE]);
        let container = e.mem.alloc(8);
        e.mem.set_u32(container, 0x0076_0000);
        e.put_vtable(0x0076_2000, &[0, HEAP_ALLOCATE, HEAP_FREE]);
        let heap = e.mem.alloc(8);
        e.mem.set_u32(heap, 0x0076_2000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, container);
        e.mem.set_u32(router + 0x14, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONTAINER_FREE, move |_, a| {
            seen.borrow_mut().push(("free", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", vec![a[1]]));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_FREE, move |_, a| {
            seen.borrow_mut().push(("release", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {

            seen.borrow_mut().push(("more", vec![a[2]]));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |_, a| {
            seen.borrow_mut().push(("reserve", vec![a[2], a[3]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(QUICK_SORT, move |e, a| {
            seen.borrow_mut().push(("sort", vec![a[1], a[2], a[3]]));
            let mut pointers: Vec<(u32, u32)> = (0..=a[2])
                .map(|i| {
                    let p = e.mem.u32(a[0] + 4 * i);
                    (e.mem.u32(p), p)
                })
                .collect();
            pointers.sort_by_key(|p| p.0);
            for (i, (_, p)) in pointers.into_iter().enumerate() {
                e.mem.set_u32(a[0] + 4 * i as u32, p);
            }
            Ret::default()
        });

        let this = keyed_object(e, &[30, 10, 20, 40]);
        let other = keyed_object(e, &[20, 40, 50]);
args![this, other].to_vec()
}).run().assert_same();
    }

    #[test]
    fn a_chain_of_aligned_elements_in_a_block_is_accepted() {
        Diff::new(entry!(0x00dd_7140, support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side_group::a_chain_of_aligned_elements_in_a_block_is_accepted(u32, u32) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        for page in [
            0x010c_4000,
            0x0101_1000,
            0x0104_d000,
            0x0104_e000,
            0x010c_8000,
            0x010b_9000,
            0x010c_7000,
            0x0109_a000,
            0x0103_2000,
            0x0106_b000,
            0x0101_6000,
        ] {
            e.map(page, 0x1000);
        }
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        e.mem.set_u32(NEGATIVE_ZERO, 0x8000_0000);
        e.mem.set_f32(ZERO_FLOAT, 0.0);
        e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
        e.mem.set_f32(DETERMINANT_TOLERANCE, f32::EPSILON);
        e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
        e.mem.set_f32(SIDE_TOLERANCE, -f32::EPSILON);
        e.mem.set_f32(FAR_DISTANCE, -100000.0);
        e.mem.set_f32(FACING_LIMIT, 1e-8);
        e.mem.set_f64(TIE_TOLERANCE, 0.0001);
        e.mem.set_f64(PAIR_DOT_LIMIT, 0.9);
        e.mem.set_f64(WINDOW, 0.01 + case.word(0) as f64 * 0.005);
        let log: Log = Rc::default();
        e.put_vtable(0x0076_0000, &[0, 0, 0, 0, CONTAINER_FREE]);
        let container = e.mem.alloc(8);
        e.mem.set_u32(container, 0x0076_0000);
        e.put_vtable(0x0076_2000, &[0, HEAP_ALLOCATE, HEAP_FREE]);
        let heap = e.mem.alloc(8);
        e.mem.set_u32(heap, 0x0076_2000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, container);
        e.mem.set_u32(router + 0x14, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONTAINER_FREE, move |_, a| {
            seen.borrow_mut().push(("free", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", vec![a[1]]));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(HEAP_FREE, move |_, a| {
            seen.borrow_mut().push(("release", vec![a[1], a[2]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {

            seen.borrow_mut().push(("more", vec![a[2]]));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |_, a| {
            seen.borrow_mut().push(("reserve", vec![a[2], a[3]]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(QUICK_SORT, move |e, a| {
            seen.borrow_mut().push(("sort", vec![a[1], a[2], a[3]]));
            let mut pointers: Vec<(u32, u32)> = (0..=a[2])
                .map(|i| {
                    let p = e.mem.u32(a[0] + 4 * i);
                    (e.mem.u32(p), p)
                })
                .collect();
            pointers.sort_by_key(|p| p.0);
            for (i, (_, p)) in pointers.into_iter().enumerate() {
                e.mem.set_u32(a[0] + 4 * i as u32, p);
            }
            Ret::default()
        });

        let (this, start) = free_list(e, true);

        e.mem.set_u32(this, start + 0x30);
        e.mem.set_u32(start + 0x30, start + 0x10);
        e.mem.set_u32(start + 0x10, start + 0x50);
        e.mem.set_u32(start + 0x50, 0);
        let out = e.mem.alloc(4);
        e.mem.set_u8(out, 7);
args![this, out].to_vec()
}).run().assert_same();
    }
}
mod support_99_the_two_lists_are_written_as_vectors_then_as_three_words_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::debug_display_helpers::support_99_the_two_lists_are_written_as_vectors_then_as_three_words_group;
    use std::rc::Rc;
    const ARCHIVE_WRITE_32: u32 = 0x00d6_0940;

    const ARCHIVE_WRITE_8: u32 = 0x00d6_05b0;

    const ARCHIVE_WRITE_FLOAT32: u32 = 0x00d6_09c0;

    const WRITE_THREE_WORDS: u32 = 0x00dd_a6b0;

    const WRITE_TRANSFORM: u32 = 0x00dd_a740;

    const WRITE_VECTOR: u32 = 0x00dd_a730;

    type Log = crate::Observations<(&'static str, Vec<u32>)>;

    fn shape(e: &mut Engine, kind: u32) -> u32 {
        let shape = e.mem.alloc(0xa0);
        e.mem.set_u32(shape + 0x50, kind);
        e.mem.set_u32(shape + 0x10, 0x111);
        for (i, w) in [1u32, 2, 3, 0x7f80_0001].into_iter().enumerate() {
            e.mem.set_u32(shape + 0x60 + 4 * i as u32, w);
        }
        for (i, w) in [5u32, 6, 7, 8].into_iter().enumerate() {
            e.mem.set_u32(shape + 0x70 + 4 * i as u32, w);
        }
        e.mem.set_u32(shape + 0x74, 0x74);
        e.mem.set_u32(shape + 0x80, 0x7f80_0002);
        e.mem.set_u32(shape + 0x84, 0x84);
        e.mem.set_u32(shape + 0x88, 0x88);
        shape
    }

    #[test]
    fn the_first_types_write_their_transform_and_vectors() {
        Diff::new(entry!(0x00dd_a8c0, support_99_the_two_lists_are_written_as_vectors_then_as_three_words_group::the_first_types_write_their_transform_and_vectors(u32, u32))).goes_by_address(&[0x00d6_05b0,0x00dd_a740,0x00dd_a730]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let log: Log = Rc::default();
        let archive = e.mem.alloc(0x10);
        for (name, function) in [
            ("write8", ARCHIVE_WRITE_8),
            ("write32", ARCHIVE_WRITE_32),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            assert_eq!(a[0], archive);
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            assert_eq!(a[0], archive);
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_THREE_WORDS, move |e, a| {
            assert_eq!(a[0], archive);
            let words = (0..3).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("three", words));
            Ret::default()
        });
        let ( _log, archive) = (log, archive);
        let s = shape(e, 1+case.word(0));
args![archive, s].to_vec()
}).run().assert_same();
    }
}
mod support_99_hk_server_debug_display_handler_add_geometry_instance_movement {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::debug_display_helpers::support_99_hk_server_debug_display_handler_add_geometry_instance_movement;
    use std::cell::Cell;
    use std::rc::Rc;
    const ARCHIVE_IS_OK: u32 = 0x00d6_07e0;

    const ARCHIVE_WRITE_16U: u32 = 0x00d6_0920;

    const ARCHIVE_WRITE_32: u32 = 0x00d6_0940;

    const ARCHIVE_WRITE_32U: u32 = 0x00d6_0960;

    const ARCHIVE_WRITE_64U: u32 = 0x00d6_09a0;

    const ARCHIVE_WRITE_COMMAND: u32 = 0x00d6_05d0;

    const ARCHIVE_WRITE_FLOAT32: u32 = 0x00d6_09c0;

    const ARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const CONVERT_TRANSFORM: u32 = 0x00ce_5300;

    const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;

    const ELEMENT_SIZE: u32 = 0x00dd_a850;

    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const STRING_LENGTH: u32 = 0x00cb_10d0;

    const WRITE_ELEMENT: u32 = 0x00dd_a8c0;

    const WRITE_TRANSFORM: u32 = 0x00dd_a740;

    const WRITE_VECTOR: u32 = 0x00dd_a730;

    const ALLOCATE: u32 = 0x007b_0100;

    struct Env {
        _log: Log,

        this: u32,
        _archive: u32,
        section: u32,
        _ok: Rc<Cell<bool>>,
    }

    const FREE_ARRAY: u32 = 0x007b_0300;

    const FREE_BLOCK: u32 = 0x007b_0200;

    type Log = crate::Observations<(&'static str, Vec<u32>)>;

    fn vector(e: &mut Engine, words: [u32; 4]) -> u32 {
        let at = e.mem.alloc(16);
        for (i, w) in words.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, w);
        }
        at
    }

    fn text(e: &mut Engine, s: &[u8]) -> u32 {
        let at = e.mem.alloc(s.len() as u32 + 8);
        e.mem.set_cstr(at, s);
        at
    }

    fn c(name: &'static str, words: &[u32]) -> (&'static str, Vec<u32>) {
        (name, words.to_vec())
    }

    fn element_array(e: &mut Engine, elements: &[u32]) -> u32 {
        let data = e.mem.alloc(4 * elements.len().max(1) as u32);
        for (i, v) in elements.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *v);
        }
        let at = e.mem.alloc(16);
        e.mem.set_u32(at, data);
        e.mem.set_u32(at + 4, elements.len() as u32);
        e.mem.set_u32(at + 8, elements.len() as u32);
        at
    }

    #[test]
    fn hk_server_debug_display_handler_set_geometry_color() {
        Diff::new(entry!(0x00dd_9830, support_99_hk_server_debug_display_handler_add_geometry_instance_movement::hk_server_debug_display_handler_set_geometry_color(u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00d6_07e0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{_log: log,
            this: object + 8,
            _archive: archive,
            section,
            _ok: ok,
        };
        let _section = env.section;
args![env.this, 5, 6, 7+case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_server_debug_display_handler_update_camera() {
        Diff::new(entry!(0x00dd_99d0, support_99_hk_server_debug_display_handler_add_geometry_instance_movement::hk_server_debug_display_handler_update_camera(u32, u32, u32, u32, f32, f32, f32, u32) -> u32)).goes_by_address(&[0x00cb_10d0,0x00d6_07e0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{_log: log,
            this: object + 8,
            _archive: archive,
            section,
            _ok: ok,
        };
        let _section = env.section;
        let (a, b, cc) = (
            vector(e, [1, 2, 3, 4]),
            vector(e, [5, 6, 7, 8]),
            vector(e, [9, 10, 11, 12]),
        );
        let name = text(e, b"hi");
args![env.this,
            a,
            b,
            cc,
            1.0f32,
            f32::from_bits(0x7f80_0001),
            3.0f32 + case.word(0) as f32 * 0.25,
            name].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_server_debug_display_handler_display_point() {
        Diff::new(entry!(0x00dd_9ab0, support_99_hk_server_debug_display_handler_add_geometry_instance_movement::hk_server_debug_display_handler_display_point(u32, u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00d6_07e0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{_log: log,
            this: object + 8,
            _archive: archive,
            section,
            _ok: ok,
        };
        let _section = env.section;
        let (p, _q) = (
            vector(e, [1, 2, 3, 4]),
            vector(e, [5, 6, 7, 8]),
        );
args![env.this,
            p,
            0x10,
            0xffff_fffbu32+case.word(0),
            3].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_server_debug_display_handler_hold_immediate() {
        Diff::new(entry!(0x00dd_9c60, support_99_hk_server_debug_display_handler_add_geometry_instance_movement::hk_server_debug_display_handler_hold_immediate(u32) -> u32)).goes_by_address(&[0x00d6_07e0]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{_log: log,
            this: object + 8,
            _archive: archive,
            section,
            _ok: ok,
        };
        let this = env.this;
args![this].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_server_debug_display_handler_add_geometry() {
        Diff::new(entry!(0x00dd_9df0, support_99_hk_server_debug_display_handler_add_geometry_instance_movement::hk_server_debug_display_handler_add_geometry(u32, u32, u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00dd_9d70,0x00dd_9da0,0x00d6_07e0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{_log: log,
            this: object + 8,
            _archive: archive,
            section,
            _ok: ok,
        };
        let section = env.section;
        let array = element_array(e, &[10, 20]);
        let transform = e.mem.alloc(8);
        e.mem.set_u32(transform, 0x7777);

        let _nested = [
            c("enter", &[section]),
            c("write32", &[2]),
            c("element", &[10]),
            c("element", &[20]),
            c("leave", &[section]),
        ];
args![env.this, array, transform, 5, 6+case.word(0), 0].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_server_debug_display_handler_display_triangle() {
        Diff::new(entry!(0x00dd_9fe0, support_99_hk_server_debug_display_handler_add_geometry_instance_movement::hk_server_debug_display_handler_display_triangle(u32, u32, u32, u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00d6_07e0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{_log: log,
            this: object + 8,
            _archive: archive,
            section,
            _ok: ok,
        };
        let _section = env.section;
        let a = vector(e, [1, 1, 1, 1]);
        let b = vector(e, [2, 2, 2, 2]);
        let cc = vector(e, [3, 3, 3, 3]);
args![env.this, a, b, cc, 0x30, 6, 7+case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_server_debug_display_handler_display_text() {
        Diff::new(entry!(0x00dd_a0e0, support_99_hk_server_debug_display_handler_add_geometry_instance_movement::hk_server_debug_display_handler_display_text(u32, u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00cb_10d0,0x00d6_07e0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{_log: log,
            this: object + 8,
            _archive: archive,
            section,
            _ok: ok,
        };
        let _section = env.section;
        let abc = text(e, b"abc");
args![env.this, abc, 1, 2, 3+case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_server_debug_display_handler_display3d_text() {
        Diff::new(entry!(0x00dd_a1a0, support_99_hk_server_debug_display_handler_add_geometry_instance_movement::hk_server_debug_display_handler_display3d_text(u32, u32, u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00cb_10d0,0x00d6_07e0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{_log: log,
            this: object + 8,
            _archive: archive,
            section,
            _ok: ok,
        };
        let _section = env.section;
        let abc = text(e, b"ab");
        let position = e.mem.alloc(16);
        for (i, bits) in [1.0f32.to_bits(), 0x7f80_0002, 3.0f32.to_bits()]
            .into_iter()
            .enumerate()
        {
            e.mem.set_u32(position + 4 * i as u32, bits);
        }
args![env.this, abc, position, 7, 8, 9+case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_server_debug_display_handler_update_behavior() {
        Diff::new(entry!(0x00dd_a340, support_99_hk_server_debug_display_handler_add_geometry_instance_movement::hk_server_debug_display_handler_update_behavior(u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00cb_10d0,0x00c8_5750,0x00c9_0940,0x00ce_5300,0x00d6_07e0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{_log: log,
            this: object + 8,
            _archive: archive,
            section,
            _ok: ok,
        };
        let _section = env.section;
        let a = element_array(e, &[1, 2]);
        let b = element_array(e, &[3, 4]);
        let cc = element_array(e, &[5]);

        let d_data = vector(e, [21, 22, 23, 24]);
        let d = e.mem.alloc(16);
        e.mem.set_u32(d, d_data);
        e.mem.set_u32(d + 4, 1);
        let hi = text(e, b"hi");
        let texts = element_array(e, &[hi, 0]);
        let f = element_array(e, &[7]);
        let g = element_array(e, &[]);
        let record = e.mem.alloc(0x30);
        e.mem.set_u32(record, 0x5151+case.word(0));
        let h = e.mem.alloc(16);
        e.mem.set_u32(h, record);
        e.mem.set_u32(h + 4, 1);
args![env.this, a, b, cc, d, texts, f, g, h].to_vec()
}).run().assert_same();
    }
}
mod support_99_run_numeric {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::debug_display_helpers::support_99_run_numeric;
    use engine_typed::havok::HAVOK;
    const FAR_LIMIT: u32 = 0x0101_8a90;

    const LARGEST_FLOAT: u32 = 0x0104_da48;

    const NEAR_LIMIT: u32 = 0x0101_3ea4;

    const SMALLEST_FLOAT: u32 = 0x0104_e148;

    fn triangle(e: &mut Engine, x: [f32; 3], y: [f32; 3]) -> u32 {
        let at = e.mem.alloc(0x60);
        for k in 0..3 {
            crate::store_vec(e, at + 0x20 + 0x10 * k as u32, [x[k], y[k], 0.0, 0.0]);
        }
        at
    }

    fn vector(e: &mut Engine, lanes: Vec4) -> u32 {
        let at = e.mem.alloc(16);
        crate::store_vec(e, at, lanes);
        at
    }

    pub(crate) type Vec4 = [f32; 4];

    #[test]
    fn run() {
        Diff::new(entry!(0x00dd_d2c0, support_99_run_numeric::run(u32, u32, u32, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                for page in [0x0104_e000, 0x0104_d000, 0x0101_3000, 0x0101_8000] {
                    e.map(page, 0x1000);
                }
                e.mem.set_f32(SMALLEST_FLOAT, -f32::MAX);
                e.mem.set_f32(LARGEST_FLOAT, f32::MAX);
                e.mem.set_f32(NEAR_LIMIT, 0.01);
                e.mem.set_f64(FAR_LIMIT, 0.2);

                let origin = vector(e, [0.0; 4]);
                let first = vector(e, [1.0, 0.0, 0.0, 0.0]);
                let second = vector(e, [0.0, 1.0, 0.0, 0.0]);
                let tri = triangle(e, [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
                let d = vector(e, [0.0, 0.0, 1.0 + case.word(0) as f32 * 0.25, 0.0]);
                args![origin, first, second, tri, d].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod scalar_havok {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::debug_display_helpers::scalar_havok;
    use engine_typed::havok::HAVOK;
    #[test]
    fn set_packed_field() {
        Diff::new(entry!(0x00dd_cdd0, scalar_havok::set_packed_field(u32, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 0xffff_ffff])])
            .setup(|_, c| vec![c.word(0), c.word(0), c.word(0)])
            .run()
            .assert_same();
    }

    #[test]
    fn read_packed_field() {
        Diff::new(entry!(0x00dd_cdf0, scalar_havok::read_packed_field(u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 0xffff_ffff])])
            .setup(|_, c| vec![c.word(0), c.word(0)])
            .run()
            .assert_same();
    }
}
mod support_99_every_byte_is_added_in_order_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::debug_display_helpers::support_99_every_byte_is_added_in_order_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_BYTE: u32 = 0x00cb_1fb0;

    const ADD_BYTE_WITH_ALLOCATOR: u32 = 0x00cb_1870;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn setup(e: &mut Engine, bytes: Option<&[u8]>) -> (u32, Rc<RefCell<Vec<Vec<u32>>>>) {
        e.put_vtable(0x007a_0000, &[0, 0, SOURCE_DOUBLE]);
        let source = e.mem.alloc(8);
        e.mem.set_u32(source, 0x007a_0000);
        let data = e.mem.alloc(16);
        if let Some(b) = bytes {
            for (i, v) in b.iter().enumerate() {
                e.mem.set_u8(data + i as u32, *v);
            }
        }
        let count = bytes.map_or(0, |b| b.len() as u32);
        e.register_double(SOURCE_DOUBLE, move |e, a| {
            assert_eq!((e.mem.u32(a[1]), e.mem.u32(a[2])), (0, 0));
            if count > 0 {
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[2], count);
            }
            Ret::default()
        });
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, 0xa110);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let log: Rc<RefCell<Vec<Vec<u32>>>> = Rc::default();
        for address in [ADD_BYTE, ADD_BYTE_WITH_ALLOCATOR] {
            let seen = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                seen.borrow_mut().push(a.to_vec());
                Ret::default()
            });
        }
        (source, log)
    }

    const SOURCE_DOUBLE: u32 = 0x007a_0100;

    #[test]
    fn every_byte_is_added_in_order() {
        Diff::new(entry!(
            0x00dd_95b0,
            support_99_every_byte_is_added_in_order_sdk::every_byte_is_added_in_order(u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let (source, _log) = setup(e, Some(b"abc"));
            args![0x1000u32 + 4 * case.word(0), source].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_allocator_form_passes_the_allocator_and_the_source() {
        Diff::new(entry!(0x00dd_9600, support_99_every_byte_is_added_in_order_sdk::the_allocator_form_passes_the_allocator_and_the_source(u32, u32))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let (source, _log) = setup(e, Some(&[0x80, 7]));
args![0x1000u32+4*case.word(0), source].to_vec()
}).run().assert_same();
    }
}
mod forwarded_words_streaming {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::debug_display_helpers::forwarded_words_streaming;
    #[test]
    fn check_forward_handler_arguments() {
        Diff::new((
            0x00dd_ca00,
            forwarded_words_streaming::forward_handler_arguments as AbiFn,
        ))
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let object = e.mem.alloc(64) + 8;
            let receiver = e.mem.alloc(8);
            let table = e.mem.alloc(80);
            e.mem.set_u32(object - 8, receiver);
            e.mem.set_u32(receiver, table);
            e.mem.set_u32(table + 28, 0x0900_0004);
            e.register_double(0x0900_0004, |_, a| Ret {
                eax: a[1],
                ..Ret::default()
            });
            vec![object, 3, 5, 7, 9 + case.word(0)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn check_forward_with_process_id() {
        Diff::new((
            0x00dd_cab0,
            forwarded_words_streaming::forward_with_process_id as AbiFn,
        ))
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let object = e.mem.alloc(64) + 8;
            let receiver = e.mem.alloc(8);
            let table = e.mem.alloc(80);
            e.mem.set_u32(object - 8, receiver);
            e.mem.set_u32(receiver, table);
            e.mem.set_u32(table + 52, 0x0900_0004);
            e.register_double(0x0900_0004, |_, a| Ret {
                eax: a[1],
                ..Ret::default()
            });
            e.map(0x0126_9000, 0x1000);
            e.set_global(0x0126_9cdc, 1234u32);
            vec![object, 3, 5, 7, 9 + case.word(0)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn check_forward_handler_slot_sixteen() {
        Diff::new((
            0x00dd_cad0,
            forwarded_words_streaming::forward_handler_slot_sixteen as AbiFn,
        ))
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let object = e.mem.alloc(64) + 8;
            let receiver = e.mem.alloc(8);
            let table = e.mem.alloc(80);
            e.mem.set_u32(object - 8, receiver);
            e.mem.set_u32(receiver, table);
            e.mem.set_u32(table + 64, 0x0900_0004);
            e.register_double(0x0900_0004, |_, a| Ret {
                eax: a[1],
                ..Ret::default()
            });
            vec![object, 3, 5, 7, 9 + case.word(0)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn check_forward_handler_slot_seventeen() {
        Diff::new((
            0x00dd_cae0,
            forwarded_words_streaming::forward_handler_slot_seventeen as AbiFn,
        ))
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let object = e.mem.alloc(64) + 8;
            let receiver = e.mem.alloc(8);
            let table = e.mem.alloc(80);
            e.mem.set_u32(object - 8, receiver);
            e.mem.set_u32(receiver, table);
            e.mem.set_u32(table + 68, 0x0900_0004);
            e.register_double(0x0900_0004, |_, a| Ret {
                eax: a[1],
                ..Ret::default()
            });
            vec![object, 3, 5, 7, 9 + case.word(0)]
        })
        .run()
        .assert_same();
    }
}
mod support_99_hk_server_debug_display_handler_update_geometry_utility {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::debug_display_helpers::support_99_hk_server_debug_display_handler_update_geometry_utility;
    use std::cell::Cell;
    use std::rc::Rc;
    const ARCHIVE_IS_OK: u32 = 0x00d6_07e0;

    const ARCHIVE_WRITE_16U: u32 = 0x00d6_0920;

    const ARCHIVE_WRITE_32: u32 = 0x00d6_0940;

    const ARCHIVE_WRITE_32U: u32 = 0x00d6_0960;

    const ARCHIVE_WRITE_64U: u32 = 0x00d6_09a0;

    const ARCHIVE_WRITE_COMMAND: u32 = 0x00d6_05d0;

    const ARCHIVE_WRITE_FLOAT32: u32 = 0x00d6_09c0;

    const ARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const CONVERT_TRANSFORM: u32 = 0x00ce_5300;

    const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;

    const ELEMENT_SIZE: u32 = 0x00dd_a850;

    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const STRING_LENGTH: u32 = 0x00cb_10d0;

    const WRITE_ELEMENT: u32 = 0x00dd_a8c0;

    const WRITE_TRANSFORM: u32 = 0x00dd_a740;

    const WRITE_VECTOR: u32 = 0x00dd_a730;

    const ALLOCATE: u32 = 0x007b_0100;

    struct Env {
        log: Log,

        this: u32,
        _archive: u32,
        section: u32,
        _ok: Rc<Cell<bool>>,
    }

    const FREE_ARRAY: u32 = 0x007b_0300;

    const FREE_BLOCK: u32 = 0x007b_0200;

    type Log = crate::Observations<(&'static str, Vec<u32>)>;

    fn vector(e: &mut Engine, words: [u32; 4]) -> u32 {
        let at = e.mem.alloc(16);
        for (i, w) in words.into_iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, w);
        }
        at
    }

    fn c(name: &'static str, words: &[u32]) -> (&'static str, Vec<u32>) {
        (name, words.to_vec())
    }

    fn element_array(e: &mut Engine, elements: &[u32]) -> u32 {
        let data = e.mem.alloc(4 * elements.len().max(1) as u32);
        for (i, v) in elements.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *v);
        }
        let at = e.mem.alloc(16);
        e.mem.set_u32(at, data);
        e.mem.set_u32(at + 4, elements.len() as u32);
        e.mem.set_u32(at + 8, elements.len() as u32);
        at
    }

    fn text(e: &mut Engine, s: &[u8]) -> u32 {
        let at = e.mem.alloc(s.len() as u32 + 8);
        e.mem.set_cstr(at, s);
        at
    }

    #[test]
    fn hk_server_debug_display_handler_update_geometry() {
        Diff::new(entry!(0x00dd_98c0, support_99_hk_server_debug_display_handler_update_geometry_utility::hk_server_debug_display_handler_update_geometry(u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00d6_07e0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{log,
            this: object + 8,
            _archive: archive,
            section,
            _ok: ok,
        };
        let _section = env.section;
        e.call(0x00dd_9830, &args![env.this, 5, 6, 7]).u32();

        env.log.borrow_mut().clear();
        let transform = e.mem.alloc(8);
        e.mem.set_u32(transform, 0x7777);
args![env.this, transform, 8, 9+case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_server_debug_display_handler_remove_geometry() {
        Diff::new(entry!(0x00dd_9950, support_99_hk_server_debug_display_handler_update_geometry_utility::hk_server_debug_display_handler_remove_geometry(u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00d6_07e0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{log,
            this: object + 8,
            _archive: archive,
            section,
            _ok: ok,
        };
        let _section = env.section;
        e.call(0x00dd_9830, &args![env.this, 5, 6, 7]).u32();

        env.log.borrow_mut().clear();
        let transform = e.mem.alloc(8);
        e.mem.set_u32(transform, 0x7777);
        e.call(0x00dd_98c0, &args![env.this, transform, 8, 9]).u32();

        env.log.borrow_mut().clear();
args![env.this, 10, 11, 12+case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_server_debug_display_handler_display_line() {
        Diff::new(entry!(0x00dd_9b40, support_99_hk_server_debug_display_handler_update_geometry_utility::hk_server_debug_display_handler_display_line(u32, u32, u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00d6_07e0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{log,
            this: object + 8,
            _archive: archive,
            section,
            _ok: ok,
        };
        let _section = env.section;
        let (p, q) = (
            vector(e, [1, 2, 3, 4]),
            vector(e, [5, 6, 7, 8]),
        );
        e.call(0x00dd_9ab0, &args![env.this,
            p,
            0x10,
            0xffff_fffbu32,
            3,]).u32();

        env.log.borrow_mut().clear();
args![env.this, p, q, 0x20, 4, 5+case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_server_debug_display_handler_send_mem_stats_dump() {
        Diff::new(entry!(0x00dd_9be0, support_99_hk_server_debug_display_handler_update_geometry_utility::hk_server_debug_display_handler_send_mem_stats_dump(u32, u32, u32) -> u32)).goes_by_address(&[0x00d6_07e0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{log,
            this: object + 8,
            _archive: archive,
            section,
            _ok: ok,
        };
        let _section = env.section;
        let (p, q) = (
            vector(e, [1, 2, 3, 4]),
            vector(e, [5, 6, 7, 8]),
        );
        e.call(0x00dd_9ab0, &args![env.this,
            p,
            0x10,
            0xffff_fffbu32,
            3,]).u32();

        env.log.borrow_mut().clear();
        e.call(0x00dd_9b40, &args![env.this, p, q, 0x20, 4, 5]).u32();

        env.log.borrow_mut().clear();
args![env.this, 0x9000, 7+case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_server_debug_display_handler_display_geometry_ov2() {
        Diff::new(entry!(0x00dd_9e90, support_99_hk_server_debug_display_handler_update_geometry_utility::hk_server_debug_display_handler_display_geometry_ov2(u32, u32, u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00dd_9d70,0x00dd_9da0,0x00d6_07e0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{log,
            this: object + 8,
            _archive: archive,
            section,
            _ok: ok,
        };
        let section = env.section;
        let array = element_array(e, &[10, 20]);
        let transform = e.mem.alloc(8);
        e.mem.set_u32(transform, 0x7777);

        let nested = vec![
            c("enter", &[section]),
            c("write32", &[2]),
            c("element", &[10]),
            c("element", &[20]),
            c("leave", &[section]),
        ];
        e.call(0x00dd_9df0, &args![env.this, array, transform, 5, 6, 0,]).u32();
        let mut expected = vec![
            c("enter", &[section]),
            c("write32", &[34 + 0x29]),
            c("command", &[1]),
        ];
        expected.extend(nested.clone());
        expected.extend([
            c("transform", &[0x7777]),
            c("write64u", &[5, 0]),
            c("write32", &[6]),
            c("isOk", &[]),
            c("leave", &[section]),
        ]);

        env.log.borrow_mut().clear();
args![env.this,
            array,
            transform,
            0x40,
            0xffff_ffffu32-case.word(0),
            7].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_server_debug_display_handler_display_geometry() {
        Diff::new(entry!(0x00dd_9f40, support_99_hk_server_debug_display_handler_update_geometry_utility::hk_server_debug_display_handler_display_geometry(u32, u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00dd_9d70,0x00dd_9da0,0x00d6_07e0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{log,
            this: object + 8,
            _archive: archive,
            section,
            _ok: ok,
        };
        let section = env.section;
        let array = element_array(e, &[10, 20]);
        let transform = e.mem.alloc(8);
        e.mem.set_u32(transform, 0x7777);

        let nested = vec![
            c("enter", &[section]),
            c("write32", &[2]),
            c("element", &[10]),
            c("element", &[20]),
            c("leave", &[section]),
        ];
        e.call(0x00dd_9df0, &args![env.this, array, transform, 5, 6, 0,]).u32();
        let mut expected = vec![
            c("enter", &[section]),
            c("write32", &[34 + 0x29]),
            c("command", &[1]),
        ];
        expected.extend(nested.clone());
        expected.extend([
            c("transform", &[0x7777]),
            c("write64u", &[5, 0]),
            c("write32", &[6]),
            c("isOk", &[]),
            c("leave", &[section]),
        ]);

        env.log.borrow_mut().clear();
        e.call(0x00dd_9e90, &args![env.this,
            array,
            transform,
            0x40,
            0xffff_ffffu32,
            7,]).u32();
        let mut expected = vec![
            c("enter", &[section]),
            c("write32", &[34 + 0x2d]),
            c("command", &[5]),
        ];
        expected.extend(nested.clone());
        expected.extend([
            c("transform", &[0x7777]),
            c("write32u", &[0x40]),
            c("write64u", &[0xffff_ffff, 0xffff_ffff]),
            c("write32", &[7]),
            c("isOk", &[]),
            c("leave", &[section]),
        ]);

        env.log.borrow_mut().clear();
args![env.this, array, 0x50, 8, 9+case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_server_debug_display_handler_display_annotation() {
        Diff::new(entry!(0x00dd_a290, support_99_hk_server_debug_display_handler_update_geometry_utility::hk_server_debug_display_handler_display_annotation(u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00cb_10d0,0x00d6_07e0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        let log: Log = Rc::default();
        let object = e.mem.alloc(0x20);
        let archive = e.mem.alloc(0x10);
        let section = e.mem.alloc(0x10);
        e.mem.set_u32(object + 0xc, archive);
        e.mem.set_u32(object + 0x10, section);
        let ok = Rc::new(Cell::new(true));
        for (name, slot) in [
            ("enter", ENTER_CRITICAL_SECTION),
            ("leave", LEAVE_CRITICAL_SECTION),
            ("delete", DELETE_CRITICAL_SECTION),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(slot, move |_, a| {
                seen.borrow_mut().push((name, a.to_vec()));
                Ret::default()
            });
        }
        for (name, function) in [
            ("write16u", ARCHIVE_WRITE_16U),
            ("write32", ARCHIVE_WRITE_32),
            ("write32u", ARCHIVE_WRITE_32U),
            ("write64u", ARCHIVE_WRITE_64U),
            ("writeFloat32", ARCHIVE_WRITE_FLOAT32),
            ("writeRaw", ARCHIVE_WRITE_RAW),
            ("command", ARCHIVE_WRITE_COMMAND),
        ] {
            let seen = Rc::clone(&log);
            e.register_double(function, move |_, a| {
                assert_eq!(a[0], archive);
                seen.borrow_mut().push((name, a[1..].to_vec()));
                Ret::default()
            });
        }
        let seen = Rc::clone(&log);
        let answer = Rc::clone(&ok);
        e.register_double(ARCHIVE_IS_OK, move |e, a| {
            assert_eq!(a[0], archive);
            seen.borrow_mut().push(("isOk", vec![]));
            e.mem.set_u8(a[1], u8::from(answer.get()));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });

        let seen = Rc::clone(&log);
        e.register_double(WRITE_VECTOR, move |e, a| {
            let words = (0..4).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            seen.borrow_mut().push(("vector", words));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_TRANSFORM, move |e, a| {
            let first = e.mem.u32(a[1]);
            seen.borrow_mut().push(("transform", vec![first]));
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });

        e.register_double(ELEMENT_SIZE, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(WRITE_ELEMENT, move |_, a| {
            seen.borrow_mut().push(("element", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(CONVERT_TRANSFORM, move |e, a| {

            let first = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], first);
            seen.borrow_mut().push(("convert", vec![first]));
            Ret::default()
        });

        e.put_vtable(0x007b_1000, &[0, ALLOCATE, FREE_BLOCK, 0, FREE_ARRAY]);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x007b_1000);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ALLOCATE, move |e, a| {
            seen.borrow_mut().push(("allocate", a[1..].to_vec()));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_BLOCK, move |_, a| {
            seen.borrow_mut().push(("free", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            seen.borrow_mut().push(("free array", a[1..].to_vec()));
            Ret::default()
        });
        let seen = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            seen.borrow_mut().push(("more", a[2..].to_vec()));
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (size * 2).max(4);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(data + byte, value);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let env = Env{log,
            this: object + 8,
            _archive: archive,
            section,
            _ok: ok,
        };
        let _section = env.section;
        let abc = text(e, b"abc");
        e.call(0x00dd_a0e0, &args![env.this, abc, 1, 2, 3]).u32();

        let (length, _written) = [(70000u32, 0xffffu32), (0xfffe, 0xfffe), (0xffff, 0xffff)][0];
            env.log.borrow_mut().clear();
            e.register_double(STRING_LENGTH, move |_, _| Ret {
                eax: length,
                ..Ret::default()
            });
args![env.this, abc, 4, 5+case.word(0)].to_vec()
}).run().assert_same();
    }
}
mod support_99_a_difference_exactly_at_the_limit_counts_as_different_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::debug_display_helpers::support_99_a_difference_exactly_at_the_limit_counts_as_different_vector;
    use engine_typed::havok::HAVOK;
    const SAME_DISTANCE: u32 = 0x0101_7d00;

    fn record(e: &mut Engine, value: f32) -> u32 {
        let at = e.mem.alloc(0x10);
        e.mem.set_f32(at + 8, value);
        at
    }

    #[test]
    fn a_difference_exactly_at_the_limit_counts_as_different() {
        Diff::new(entry!(0x00dd_ce80, support_99_a_difference_exactly_at_the_limit_counts_as_different_vector::a_difference_exactly_at_the_limit_counts_as_different(u32, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(SAME_DISTANCE, 4);
                e.mem.set_f32(SAME_DISTANCE, 0.5);
                let out = e.mem.alloc(8);
                let a = record(e, 1.0);
                let b = record(e, 1.5 + case.word(0) as f32 * 0.25);
                args![out, a, b].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_99_the_angle_routine_gets_the_points_and_two_adjacent_float_slots_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::debug_display_helpers::support_99_the_angle_routine_gets_the_points_and_two_adjacent_float_slots_vector;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ANGLE: u32 = 0x00dd_d7e0;

    const OFFSET: u32 = 0x0101_ff40;

    const STEP: u32 = 0x010c_d5a8;

    const STEP_VALUE: f64 = 0.209_439_510_239_319_53;

    #[test]
    fn the_angle_routine_gets_the_points_and_two_adjacent_float_slots() {
        Diff::new(entry!(0x00dd_dc40, support_99_the_angle_routine_gets_the_points_and_two_adjacent_float_slots_vector::the_angle_routine_gets_the_points_and_two_adjacent_float_slots(u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(STEP, 8);
                e.map(OFFSET, 8);
                e.mem.set_f64(STEP, STEP_VALUE);
                e.mem.set_f64(OFFSET, std::f64::consts::PI);

                let log: Rc<RefCell<Vec<Vec<u32>>>> = Rc::default();
                let seen = Rc::clone(&log);
                e.register_double(ANGLE, move |_, a| {
                    seen.borrow_mut().push(a.to_vec());
                    Ret::default()
                });

                let _frame = e.next_stack_local(8);
                args![0x1234u32+case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
}
fn store_bits(e: &mut engine_core::prelude::Engine, at: u32, v: [u32; 4]) {
    for (i, value) in v.into_iter().enumerate() {
        e.mem.set_u32(at + 4 * i as u32, value);
    }
}
fn store_vec(e: &mut engine_core::prelude::Engine, at: u32, v: [f32; 4]) {
    store_bits(e, at, v.map(f32::to_bits));
}
