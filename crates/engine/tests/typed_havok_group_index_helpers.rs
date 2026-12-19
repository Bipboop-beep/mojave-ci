//! Differential fixtures for Havok group index helpers.
use engine as _;
type Recorded<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
mod support_93_builds_the_packed_product_contact {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_index_helpers::support_93_builds_the_packed_product_contact;
    use engine_typed::havok::HAVOK;
    #[test]
    fn builds_the_packed_product() {
        Diff::new(entry!(
            0x00d4_0940,
            support_93_builds_the_packed_product_contact::builds_the_packed_product(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let this = e.mem.alloc(0x100);
            let vectors = [
                (0x20u32, [1.0f32, 2.0, 3.0, 4.0]),
                (0x30, [5.0, 6.0, 7.0, 8.0]),
                (0x40, [9.0, 10.0, 11.0, 12.0]),
                (0x50, [1.0, 10.0, 100.0 + case.word(0) as f32 * 0.25, 0.0]),
            ];
            for (offset, lanes) in vectors {
                for (lane, value) in lanes.into_iter().enumerate() {
                    e.mem.set_f32(this + offset + lane as u32 * 4, value);
                }
            }
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod support_93_counts_the_indices_of_the_layouts_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_index_helpers::support_93_counts_the_indices_of_the_layouts_dispatch;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    #[test]
    fn releases_the_pointers_and_the_array_then_the_base() {
        Diff::new(entry!(0x00d4_b400, support_93_counts_the_indices_of_the_layouts_dispatch::releases_the_pointers_and_the_array_then_the_base(Ptr)))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let vtable = e.mem.alloc(0x40);
                e.mem.set_u32(vtable + 0x10, 0x0900_00f3);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                for address in [0x0900_00f3, 0x00c9_05b0, 0x00d4_bd60] {
                    e.register(address, |_, _| Ret::default());
                }
                let this = e.mem.alloc(0x80);
                let data = e.mem.alloc(0x10);
                e.mem.set_u32(data, 0x1111);
                e.mem.set_u32(data + 4, 0x2222);
                e.mem.set_u32(this + 0x60, data);
                e.mem.set_u32(this + 0x64, 2-case.word(0));
                e.mem.set_u32(this + 0x68, 0x4000_0004);

                args![this].to_vec()
            })
            .goes_by_address(&[0x00d4_bd60])
            .run()
            .assert_same();
    }

    #[test]
    fn points_the_records_at_the_objects_data() {
        Diff::new(entry!(0x00d4_ba30, support_93_counts_the_indices_of_the_layouts_dispatch::points_the_records_at_the_objects_data(Ptr, u32) -> Ptr))

            .goes_by_address(&[0x00dc_d380]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.register(0x00dc_d380, |_, _| Ret::default());
                let this = e.mem.alloc(0x100);
                let records = e.mem.alloc(0x38 * 2);
                let items = e.mem.alloc(8);
                e.mem.set_u32(this + 0x34, records);
                e.mem.set_u32(this + 0x38, 2);
                e.mem.set_u32(this + 0x60, items);
                for (index, (first, second)) in [(1u8, 1u8), (0, 2)].into_iter().enumerate() {
                    let item = e.mem.alloc(0x60);
                    for word in 0..0x18 {
                        e.mem
                            .set_u32(item + word * 4, 0x1000 * (index as u32 + 1) + word);
                    }
                    e.mem.set_u32(items + index as u32 * 4, item);
                    let record = records + index as u32 * 0x38;
                    e.mem.set_u8(record + 0x10, first);
                    e.mem.set_u8(record + 0x11, second);
                }

                args![this, 5u32-case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_93_destructs_the_elements_then_frees_the_block_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_index_helpers::support_93_destructs_the_elements_then_frees_the_block_dispatch;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const RELEASE_REFERENCE: u32 = 0x00c9_05b0;

    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;

    fn array_rig(e: &mut Engine, capacity: u32) -> (u32, u32, u32) {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 8, 0x0900_0008);
        e.mem.set_u32(vtable + 0x10, 0x0900_0010);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(RELEASE_REFERENCE, |_, _| Ret::default());
        e.register(STRING_PTR_DESTRUCT, |_, _| Ret::default());
        e.register(0x0900_0008, |_, _| Ret::default());
        e.register(0x0900_0010, |_, _| Ret::default());
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(data + 8, 0x1111);
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, 2);
        e.mem.set_u32(array + 8, capacity);
        (array, data, allocator)
    }

    #[test]
    fn destructs_the_elements_then_frees_the_block() {
        Diff::new(entry!(0x00d4_7fe0, support_93_destructs_the_elements_then_frees_the_block_dispatch::destructs_the_elements_then_frees_the_block(Ptr, u32) -> Ptr))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let (array, _data, _allocator) = array_rig(e, 4-case.word(0));

                args![array, 0u32].to_vec()
            })
            .goes_by_address(&[0x00cb_0c00])
            .run()
            .assert_same();
    }
}
mod support_93_with_no_keys_returns_this_without_checking_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_index_helpers::support_93_with_no_keys_returns_this_without_checking_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn scene(e: &mut Engine, accepted: [u32; 3], selector: u32) -> Scene {
        let container_vtable = e.mem.alloc(0x40);
        for (slot, double) in [
            (4u32, 0x0900_00e1u32),
            (8, 0x0900_00e2),
            (0xc, 0x0900_00e3),
            (0x14, 0x0900_00e4),
        ] {
            e.mem.set_u32(container_vtable + slot, double);
        }
        let container = e.mem.alloc(0x10);
        e.mem.set_u32(container, container_vtable);
        let shapes: Vec<u32> = (1..=3)
            .map(|word| {
                let shape = e.mem.alloc(0x20);
                e.mem.set_u32(shape + 0xc, word);
                shape
            })
            .collect();
        let holder_vtable = e.mem.alloc(0x40);
        e.mem.set_u32(holder_vtable + 0x10, 0x0900_00e5);
        let holder = e.mem.alloc(0x10);
        e.mem.set_u32(holder, holder_vtable);
        let first = e.mem.alloc(0x20);
        e.mem.set_u32(first, holder);
        e.mem.set_u32(first + 8, 0xabcd);
        let calls = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&calls);
        e.register_double(0x0900_00e5, move |_, a| {
            log.borrow_mut().push((0x0900_00e5, a.to_vec()));
            Ret {
                eax: container,
                ..Ret::default()
            }
        });
        e.register(0x0900_00e1, |_, _| Ret {
            eax: 3,
            ..Ret::default()
        });
        e.register(0x0900_00e2, |_, _| Ret {
            eax: 5,
            ..Ret::default()
        });
        e.register(0x0900_00e3, |_, a| Ret {
            eax: if a[1] < 7 { a[1] + 1 } else { 0xffff_ffff },
            ..Ret::default()
        });
        let shape_table = shapes.clone();
        e.register_double(0x0900_00e4, move |_, a| Ret {
            eax: shape_table[(a[1] - 5) as usize],
            ..Ret::default()
        });

        let flags = e.mem.alloc(0x10);
        e.mem.set_u8(flags, 0);
        e.mem.set_u8(flags + 1, 1);
        let checker_vtable = e.mem.alloc(0x10);
        e.mem.set_u32(checker_vtable + 4, 0x0900_00e6);
        let owner = e.mem.alloc(0x20);
        e.mem.set_u32(owner + 0xc, checker_vtable);
        let third = e.mem.alloc(0x1000);
        e.mem.set_u32(third + 0xc, owner);
        e.mem.set_u32(third + 0x14, selector);
        let log = Rc::clone(&calls);
        e.register_double(0x0900_00e6, move |_, a| {
            log.borrow_mut().push((0x0900_00e6, a.to_vec()));
            let key = a[6];
            Ret {
                eax: flags + u32::from(accepted.contains(&key)),
                ..Ret::default()
            }
        });

        let second_inner = e.mem.alloc(0x20);
        e.mem.set_u32(second_inner + 0xc, 4);
        let second = e.mem.alloc(0x10);
        e.mem.set_u32(second, second_inner);

        let rules = e.mem.alloc(0x1000);
        e.mem.set_u32(third, rules);
        for base in [0x5a0u32, 0x1a0] {
            for row in 1..=3u32 {
                e.mem.set_u8(rules + base + (row << 5) + 4, 1);
            }
        }
        e.mem.set_u32(rules + 0x9a0 + 20, 0x0900_00e7);
        let log = Rc::clone(&calls);
        e.register_double(0x0900_00e7, move |e, a| {
            log.borrow_mut().push((0x0900_00e7, a.to_vec()));

            let shape = e.mem.u32(a[0]);
            Ret {
                eax: 0x100 + e.mem.u32(shape + 0xc),
                ..Ret::default()
            }
        });
        e.register_double(MEMORY_ROUTER, |e, _| {
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, 0x7777);
            Ret {
                eax: router,
                ..Ret::default()
            }
        });
        e.register_double(ARRAY_RESERVE, |e, a| {
            let storage = e.mem.alloc(a[2] * 8 + 8);
            e.mem.set_u32(a[1], storage);
            e.mem.set_u32(a[1] + 8, a[2] | 0x8000_0000);
            Ret::default()
        });
        let this = e.mem.alloc(0x60);
        Scene {
            this,
            first,
            second,
            third,
        }
    }

    struct Scene {
        this: u32,
        first: u32,
        second: u32,
        third: u32,
    }

    #[test]
    fn with_no_keys_returns_this_without_checking() {
        Diff::new(entry!(0x00d4_40f0, support_93_with_no_keys_returns_this_without_checking_dispatch::with_no_keys_returns_this_without_checking(Ptr, u32, u32, u32, u32) -> Ptr))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let s = scene(e, [5, 6, 7], 0);

                e.register(0x0900_00e2, |_, _| Ret {
                    eax: 0xffff_ffff,
                    ..Ret::default()
                });
                args![s.this, s.first, s.second, s.third, 1u32-case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_93_adds_a_sub_part_with_16_bit_indices_and_byte_materials_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_index_helpers::support_93_adds_a_sub_part_with_16_bit_indices_and_byte_materials_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_GROW: u32 = 0x00c9_0940;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn install(e: &mut Engine) -> crate::Recorded<(u32, Vec<u32>)> {
        let calls = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 4, 0x0900_00f1);
        e.mem.set_u32(vtable + 0xc, 0x0900_00f2);
        e.mem.set_u32(vtable + 0x10, 0x0900_00f3);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(0x0900_00f1, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register(0x0900_00f2, |e, a| {
            let wanted = e.mem.u32(a[1]);
            let block = e.mem.alloc(wanted + 0x10);
            e.mem.set_u32(a[1], wanted + 0x10);
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        let log = Rc::clone(&calls);
        e.register_double(0x0900_00f3, move |_, a| {
            log.borrow_mut().push((0x0900_00f3, a.to_vec()));
            Ret::default()
        });

        let relocate = |e: &mut Engine, array: u32, capacity: u32, element: u32| {
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            let block = e.mem.alloc(capacity * element + 8);
            for byte in 0..size * element {
                let value = e.mem.u8(old + byte);
                e.mem.set_u8(block + byte, value);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, capacity);
        };
        let log = Rc::clone(&calls);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            relocate(e, a[1], a[2], a[3]);
            Ret::default()
        });
        let log = Rc::clone(&calls);
        e.register_double(ARRAY_GROW, move |e, a| {
            log.borrow_mut().push((ARRAY_GROW, a.to_vec()));
            let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff) * 2 + 4;
            relocate(e, a[1], capacity, a[2]);
            Ret::default()
        });
        calls
    }

    fn mesh(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x100);
        e.mem.set_u32(this + 0x3c, 0x8000_0000);
        e.mem.set_u32(this + 0x68, 0x8000_0000);
        this
    }

    fn source(
        e: &mut Engine,
        wide: bool,
        with_materials: bool,
        material_stride: u32,
        word_stride: u32,
    ) -> u32 {
        let at = e.mem.alloc(0x40);
        let vertices = e.mem.alloc(0x40);
        for (index, value) in [1.0f32, 2.0, 3.0, 9.0, 4.0, 5.0, 6.0, 9.0]
            .into_iter()
            .enumerate()
        {
            e.mem.set_f32(vertices + index as u32 * 4, value);
        }
        let indices = e.mem.alloc(0x40);
        for index in 0..6u32 {
            if wide {
                e.mem.set_u32(indices + index * 4, 100 + index);
            } else {
                e.mem.set_u16(indices + index * 2, 100 + index as u16);
            }
        }
        let materials = e.mem.alloc(0x20);
        for index in 0..4u32 {
            e.mem.set_u32(materials + index * 4, 0x30 + index);
        }
        let words = e.mem.alloc(0x20);
        for index in 0..4u32 {
            e.mem.set_u32(words + index * 4, 0x700 + index);
        }
        e.mem.set_u32(at, vertices);
        e.mem.set_u32(at + 4, 16);
        e.mem.set_u32(at + 8, 2);
        e.mem.set_u32(at + 0xc, indices);
        e.mem.set_u8(at + 0x10, if wide { 2 } else { 1 });
        e.mem.set_u8(at + 0x11, 1);
        e.mem.set_u32(at + 0x14, if wide { 12 } else { 6 });
        e.mem.set_u32(at + 0x18, 0x5151);
        e.mem.set_u32(at + 0x1c, 2);
        e.mem
            .set_u32(at + 0x20, if with_materials { materials } else { 0 });
        e.mem.set_u32(at + 0x24, material_stride);
        e.mem.set_u32(at + 0x28, words);
        e.mem.set_u32(at + 0x2c, word_stride);
        e.mem.set_u32(at + 0x30, 2);
        e.mem.set_u32(at + 0x34, 0x6262);
        at
    }

    #[test]
    fn adds_a_sub_part_with_16_bit_indices_and_byte_materials() {
        Diff::new(entry!(0x00d4_b480, support_93_adds_a_sub_part_with_16_bit_indices_and_byte_materials_link::adds_a_sub_part_with_16_bit_indices_and_byte_materials(Ptr, u32))).goes_by_address(&[0x00c8_5750,0x00c9_0940,0x00d4_bbb0,0x00c9_08c0,0x00d4_b390]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        install(e);
        let this = mesh(e);
        let s = source(e, false, true, 4-case.word(0), 4);
args![this, s].to_vec()
}).run().assert_same();
    }
}
mod support_93_asks_both_shapes_with_the_outermost_parents_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_index_helpers::support_93_asks_both_shapes_with_the_outermost_parents_object;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0001;

    fn shaped_body(
        e: &mut Engine,
        parent: u32,
        log: &Rc<RefCell<Vec<Vec<u32>>>>,
        slot_address: u32,
    ) -> (u32, u32) {
        let body = e.mem.alloc(0x20);
        let shape = e.mem.alloc(0x20);
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x2c, slot_address);
        e.mem.set_u32(shape, vtable);
        e.mem.set_u32(body, shape);
        e.mem.set_u32(body + 0xc, parent);
        let sink = Rc::clone(log);
        e.register_double(slot_address, move |_, a| {
            sink.borrow_mut().push(a.to_vec());
            Ret::default()
        });
        (body, shape)
    }

    #[test]
    fn asks_both_shapes_with_the_outermost_parents() {
        Diff::new(entry!(0x00d4_2800, support_93_asks_both_shapes_with_the_outermost_parents_object::asks_both_shapes_with_the_outermost_parents(u32, u32, u32, u32) -> u32))

            .goes_by_address(&[0x00c8_5750,0x00d4_2790]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 4, ALLOCATE_SLOT_DOUBLE);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(0x00c8_5750, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let sizes = Rc::new(RefCell::new(Vec::new()));
                let log = Rc::clone(&sizes);
                e.register_double(ALLOCATE_SLOT_DOUBLE, move |e, a| {
                    log.borrow_mut().push(a[1]);
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                let log = Rc::new(RefCell::new(Vec::new()));
                let top_a = e.mem.alloc(0x20);
                let middle_a = e.mem.alloc(0x20);
                e.mem.set_u32(middle_a + 0xc, top_a);
                let (body_a, _shape_a) = shaped_body(e, middle_a, &log, 0x0900_0007);
                let (body_b, _shape_b) = shaped_body(e, 0, &log, 0x0900_0008);
                e.register_double(0x00d4_2790, |e, a| {
                    e.mem.set_u32(a[0] + 0x1c, 0x1d);
                    e.mem.set_u32(a[0] + 0x20, 0x1d);
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                args![body_a, body_b, 0x55u32, 0x7777u32+case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod support_93_copies_the_object_and_its_records_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_index_helpers::support_93_copies_the_object_and_its_records_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    #[test]
    fn copies_the_object_and_its_records() {
        Diff::new(entry!(0x00d4_bab0, support_93_copies_the_object_and_its_records_sdk::copies_the_object_and_its_records(Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00dc_d310,0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0104_d000, 0x1000);

        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0xc, 0x0900_00f2);
        e.mem.set_u32(vtable + 0x10, 0x0900_00f3);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(0x0900_00f2, |e, a| {
            let bytes = e.mem.u32(a[1]) + 6;
            e.mem.set_u32(a[1], bytes);
            Ret {
                eax: e.mem.alloc(bytes),
                ..Ret::default()
            }
        });
        e.register(0x0900_00f3, |_, _| Ret::default());
        let seen = Rc::new(RefCell::new(Vec::<(u32, Vec<u32>)>::new()));
        let log = Rc::clone(&seen);
        e.register_double(0x00dc_d310, move |_, a| {
            log.borrow_mut().push((0x00dc_d310, a.to_vec()));
            Ret::default()
        });
        let log = Rc::clone(&seen);
        e.register_double(0x00d4_b480, move |_, a| {
            log.borrow_mut().push((0x00d4_b480, a.to_vec()));
            Ret::default()
        });
        let source = e.mem.alloc(0x100);
        e.mem.set_u32(source + 0x30, 0x4141);
        e.mem.set_f32(source + 0x50, 2.5 + case.word(0) as f32 * 0.25);
        e.mem.set_u32(source + 8, 0x8888);
        e.mem.set_u8(source + 0x14, 9);
        e.mem.set_u8(source + 0x4c, 7);
        for lane in 0..4 {
            e.mem.set_f32(source + 0x20 + lane * 4, 1.0 + lane as f32);
        }
        let records = e.mem.alloc(0x38 * 2);
        e.mem.set_u32(source + 0x34, records);
        e.mem.set_u32(source + 0x38, 2);
        let values = e.mem.alloc(0x10);
        for index in 0..3u32 {
            e.mem.set_u16(values + index * 2, 0x40 + index as u16);
        }
        e.mem.set_u32(source + 0x40, values);
        e.mem.set_u32(source + 0x44, 3);
        let this = e.mem.alloc(0x100);
args![this, source].to_vec()
}).goes_by_address(&[0x00d4_b480])
.run().assert_same();
    }
}
mod support_93_finds_the_ends_of_both_chains_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_index_helpers::support_93_finds_the_ends_of_both_chains_sdk;
    use engine_typed::havok::HAVOK;
    fn chain(e: &mut Engine, length: u32) -> Vec<u32> {
        let nodes: Vec<u32> = (0..length).map(|_| e.mem.alloc(0x20)).collect();
        for pair in nodes.windows(2) {
            e.mem.set_u32(pair[0] + 0xc, pair[1]);
        }
        nodes
    }

    #[test]
    fn finds_the_ends_of_both_chains() {
        Diff::new(entry!(0x00d4_2790, support_93_finds_the_ends_of_both_chains_sdk::finds_the_ends_of_both_chains(Ptr, u32, u32, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let first_chain = chain(e, 3);
        let second_chain = chain(e, 1);

        let first_head = e.mem.alloc(0x20);
        e.mem.set_u32(first_head + 0xc, 0x1111);
        let second_head = e.mem.alloc(0x20);
        e.mem.set_u32(second_head + 0xc, 0x2222);
        e.mem.set_u32(first_chain[0], first_head);
        e.mem.set_u32(second_chain[0], second_head);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x14, 0x5555);
args![this, first_chain[0], second_chain[0], 0x9999u32+case.word(0)].to_vec()
}).run().assert_same();
    }
}
mod support_93_registers_the_group_twice_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_index_helpers::support_93_registers_the_group_twice_sdk;
    use engine_typed::havok::HAVOK;
    fn record_with(e: &mut Engine, ids: &[u16]) -> u32 {
        let record = e.mem.alloc(0x40);
        e.mem.set_u8(record + 0xe, ids.len() as u8);
        for (i, id) in ids.iter().enumerate() {
            let entry = record + 0x10 + 8 * i as u32;
            e.mem.set_u8(entry, 0xaa);
            e.mem.set_u8(entry + 1, 0xaa);
            e.mem.set_u16(entry + 2, *id);
        }
        record
    }

    #[test]
    fn stores_into_the_first_free_entry() {
        Diff::new(entry!(0x00d4_17f0, support_93_registers_the_group_twice_sdk::stores_into_the_first_free_entry(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let object = e.mem.alloc(0x60);
        e.mem.set_u8(object + 0xe, 3);
        for index in 0..3 {
            e.mem.set_u16(object + 0x12 + index * 8, 4);
        }
        e.mem.set_u16(object + 0x12 + 8, 0xffff);
args![0u32, object, 0x2_0033u32+case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn clears_the_first_entry_with_the_id() {
        Diff::new(entry!(0x00d4_1830, support_93_registers_the_group_twice_sdk::clears_the_first_entry_with_the_id(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let record = record_with(e, &[5, 7, 7]);
args![0u32, record, 0x1_0007u32+case.word(0)].to_vec()
}).run().assert_same();
    }
}
mod support_93_registers_the_two_records_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_index_helpers::support_93_registers_the_two_records_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    #[test]
    fn registers_the_two_records() {
        Diff::new(entry!(
            0x00d4_4310,
            support_93_registers_the_two_records_sdk::registers_the_two_records(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let seen = Rc::new(RefCell::new(Vec::<Vec<u32>>::new()));
            let log = Rc::clone(&seen);
            e.register_double(0x00cf_bbe0, move |e, a| {
                let mut words = a.to_vec();
                for word in 0..5 {
                    words.push(e.mem.u32(a[1] + word * 4));
                }
                log.borrow_mut().push(words);
                Ret::default()
            });
            let queue = e.mem.alloc(0x10);
            args![queue].to_vec()
        })
        .goes_by_address(&[0x00cf_bbe0])
        .run()
        .assert_same();
    }
}
mod support_93_rotates_the_first_vector_about_the_second_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_index_helpers::support_93_rotates_the_first_vector_about_the_second_sdk;
    use engine_typed::havok::HAVOK;
    const CRT_SECOND_TRIG: u32 = 0x00ec_a0a0;

    const SQUARE_ROOT: u32 = 0x00ec_6040;

    fn store_00d4e480(e: &mut Engine, at: u32, value: Lanes) {
        for (lane, word) in value.into_iter().enumerate() {
            e.mem.set_u32(at + lane as u32 * 4, word.to_bits());
        }
    }

    type Lanes = [f32; 4];

    #[test]
    fn rotates_the_first_vector_about_the_second() {
        Diff::new(entry!(0x00d4_e480, support_93_rotates_the_first_vector_about_the_second_sdk::rotates_the_first_vector_about_the_second(Ptr, f32))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.register(CRT_SECOND_TRIG, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sin(),
            ..Ret::default()
        });
        e.register(SQUARE_ROOT, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt(),
            ..Ret::default()
        });
        let this = e.mem.alloc(0x180);
        store_00d4e480(e, this + 0x140, [1.0, 0.0, 0.0, 0.0]);
        store_00d4e480(e, this + 0x150, [0.0, 1.0, 0.0, 0.0]);
args![this, 0.5f32 + case.word(0) as f32 * 0.25].to_vec()
}).goes_by_address(&[0x00ec_a0a0, 0x00ec_6040])
.run().assert_same();
    }
}
mod support_93_finds_the_entry_and_calls_utility {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_index_helpers::support_93_finds_the_entry_and_calls_utility;
    #[test]
    fn finds_the_entry_and_calls() {
        Diff::new(entry!(0x00d4_17b0, support_93_finds_the_entry_and_calls_utility::finds_the_entry_and_calls(u32, u32, u32) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.register(0x00da_e340, |_, _| Ret {
            eax: 0x4242,
            ..Ret::default()
        });
        let object = e.mem.alloc(0x60);
        e.mem.set_u8(object + 0xe, 3);
        for (index, word) in [5u16, 9, 7].into_iter().enumerate() {
            e.mem.set_u16(object + 0x12 + index as u32 * 8, word);
        }

args![0u32, object, 0x1_0009u32+case.word(0)].to_vec()
}).goes_by_address(&[0x00da_e340])
.run().assert_same();
    }
}
mod support_93_stores_the_frame_through_both_matrices_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::group_index_helpers::support_93_stores_the_frame_through_both_matrices_vector;
    use engine_typed::havok::HAVOK;
    const HALF_00D4F3D0: u32 = 0x0101_6248;

    type Lanes = [f32; 4];

    const THREE_00D4F3D0: u32 = 0x0101_7718;

    const ZERO_00D4F3D0: u32 = 0x0101_1d78;

    fn store_00d4f3d0(e: &mut Engine, at: u32, value: Lanes) {
        for (lane, word) in value.into_iter().enumerate() {
            e.mem
                .set_u32(at.wrapping_add(lane as u32 * 4), word.to_bits());
        }
    }

    fn put(e: &mut Engine, lanes: Lanes) -> u32 {
        let at = e.mem.alloc(0x10);
        store_00d4f3d0(e, at, lanes);
        at
    }

    fn rows(e: &mut Engine, rows: [Lanes; 3]) -> u32 {
        let at = e.mem.alloc(0x30);
        for (index, row) in rows.into_iter().enumerate() {
            store_00d4f3d0(e, at + index as u32 * 0x10, row);
        }
        at
    }

    #[test]
    fn stores_the_frame_through_both_matrices() {
        Diff::new(entry!(0x00d4_f3d0, support_93_stores_the_frame_through_both_matrices_vector::stores_the_frame_through_both_matrices(Ptr, u32, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f32(ZERO_00D4F3D0, 0.0);
                e.mem.set_f32(THREE_00D4F3D0, 3.0);
                e.mem.set_f32(HALF_00D4F3D0, 0.5);

                let this = e.mem.alloc(0x100);
                let identity = rows(
                    e,
                    [
                        [1.0, 0.0, 0.0, 0.0],
                        [0.0, 1.0, 0.0, 0.0],
                        [0.0, 0.0, 1.0, 0.0],
                    ],
                );

                let swap = rows(
                    e,
                    [
                        [0.0, 1.0, 0.0, 0.0],
                        [1.0, 0.0, 0.0, 0.0],
                        [0.0, 0.0, 1.0, 0.0],
                    ],
                );
                let a = put(e, [3.0, 0.0, 0.0, 0.0]);
                let b = put(e, [0.0, 5.0 + case.word(0) as f32 * 0.25, 0.0, 0.0]);
                args![this, identity, swap, a, b].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn stores_two_normalised_pairs_and_their_cross_products() {
        Diff::new(entry!(0x00d4_f5d0, support_93_stores_the_frame_through_both_matrices_vector::stores_two_normalised_pairs_and_their_cross_products(Ptr, u32, u32, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f32(ZERO_00D4F3D0, 0.0);
                e.mem.set_f32(THREE_00D4F3D0, 3.0);
                e.mem.set_f32(HALF_00D4F3D0, 0.5);

                let this = e.mem.alloc(0x100);
                let direct_a = put(e, [0.0, 0.0, 2.0, 0.0]);
                let copy_a = put(e, [3.0, 0.0, 0.0, 0.0]);
                let direct_b = put(e, [0.0, 4.0, 0.0, 0.0]);
                let copy_b = put(e, [0.0, 0.0, 7.0 + case.word(0) as f32 * 0.25, 0.0]);
                args![this, copy_a, copy_b, direct_a, direct_b].to_vec()
            })
            .run()
            .assert_same();
    }
}
