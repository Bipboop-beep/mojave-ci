//! Differential fixtures for Havok kdtree and streams.
use engine as _;
mod hklargeblockallocator_allocation_checks {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::kdtree_and_streams::hklargeblockallocator_allocation_checks;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hk_large_block_allocator_alloc() {
        Diff::new(entry!(0x00dd_84c0, hklargeblockallocator_allocation_checks::hk_large_block_allocator_alloc(Ptr, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let allocator = e.mem.alloc(256);
                let block = e.mem.alloc(512);
                e.register_double(0x00dd_8480, move |_, a| {
                    if a[1] == 0x120 { block } else { 0u32 }.into_ret()
                });
                args![allocator, 257u32+case.word(0)].to_vec()
            })
            .goes_by_address(&[0x00dd_8480]).run()
            .assert_same();
    }

    #[test]
    fn hk_large_block_allocator_is_valid_alloc() {
        Diff::new(entry!(0x00dd_8910, hklargeblockallocator_allocation_checks::hk_large_block_allocator_is_valid_alloc(Ptr, Ptr, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let allocator = e.mem.alloc(256);
                let segment = e.mem.alloc(32);
                let data = e.mem.alloc(0x240);
                let start = (data + 15) & !15;
                let block = start + 0x110;
                e.mem.set_u32(allocator + 0xa8, segment);
                e.mem.set_u32(segment + 4, allocator + 0xa4);
                e.mem.set_u32(segment + 16, start);
                e.mem.set_u32(segment + 20, start + 0x210+0x10*case.word(0));
                e.mem.set_u32(start + 4, 0x102);
                e.mem.set_u32(start + 0x104, 0x102);
                let result = e.mem.alloc(4);
                args![allocator, result, block].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkleakdetectallocator_allocation_checks {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::kdtree_and_streams::hkleakdetectallocator_allocation_checks;
    #[test]
    fn hk_leak_detect_allocator_checked_free() {
        Diff::new(entry!(
            0x00d5_f150,
            hkleakdetectallocator_allocation_checks::hk_leak_detect_allocator_checked_free(
                Ptr, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let allocator = e.mem.alloc(128);
            let child = e.mem.alloc(8);
            let table = e.mem.alloc(48);
            let block = e.mem.alloc(32);
            let map = e.mem.alloc(16);
            let slots = e.mem.alloc(32);
            e.mem.set_u32(map, slots);
            e.mem.set_u32(map + 8, 1);
            e.mem.set_u32(map + 4, 1);
            e.mem.write(slots, &[0xff; 32]);
            let slot = slots + 16 * ((block >> 4) & 1);
            e.mem.set_u32(slot, block);
            e.mem.set_u32(slot + 4, 0);
            e.mem.set_u32(slot + 8, 24 + 8 * case.word(0));
            e.mem.set_u32(slot + 12, 0);
            e.mem.set_u32(allocator + 0x40, map);
            e.mem.set_u32(allocator + 0x30, child);
            e.mem.set_u32(child, table);
            e.mem.set_u32(table + 4, 0x0300_0010);
            e.mem.set_u32(table + 8, 0x0300_0014);
            e.mem.set_u32(table + 44, 0x0300_0018);
            e.register_double(0x0300_0010, move |_, _| block.into_ret());
            e.register_double(0x0300_0018, |_, _| Ret {
                eax: 32,
                ..Ret::default()
            });
            e.register_double(0x00fd_f05c, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00fd_f100, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.mem.set_u32(allocator + 0x44, 32);
            e.register_double(0x0300_0014, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![allocator, 1u32, block, 24u32 + 8 * case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00d5_f520, 0x00d5_f570])
        .run()
        .assert_same();
    }
}
mod hkinspectprocess_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::kdtree_and_streams::hkinspectprocess_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const WRITE_BYTE: u32 = 0x00d6_05d0;

    const WRITE_RAW: u32 = 0x00d6_07b0;

    const WRITE_U32: u32 = 0x00d6_0960;

    const WRITE_U64: u32 = 0x00d6_09a0;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn process(e: &mut Engine, registry: u32) -> u32 {
        let process = e.mem.alloc(0x60);
        let context = e.mem.alloc(0x60);
        e.mem.set_u32(context + 0x4c, registry);
        e.mem.set_u32(process + 0x14, ARCHIVE);
        e.mem.set_u32(process + 0x2c, context);
        process
    }

    const ARCHIVE: u32 = 0x4400_6000;

    const CLASS_GET_MEMBER: u32 = 0x00d4_6f20;

    const GET_ARRAY_MEMBER_SIZE: u32 = 0x00d8_6b40;

    const GET_STRUCT_CLASS: u32 = 0x00d8_6910;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const SERIALIZE_WRITE_OBJECT: u32 = 0x00e0_bd40;

    const STREAM_WRITER_CONSTRUCTOR: u32 = 0x00cc_06f0;

    const STREAM_WRITER_DESTRUCTOR: u32 = 0x00cc_0780;

    const STRUCTURE_LAYOUT_CONSTRUCTOR: u32 = 0x00dc_1680;

    fn memory(e: &mut Engine) -> Frees {
        let frees: Frees = Rc::default();
        e.put_vtable(ALLOCATOR_VTABLE, &[0, 0, 0, ALLOC_TARGET, FREE_TARGET]);
        let sink = Rc::clone(&frees);
        e.register_double(FREE_TARGET, move |_, a| {
            sink.borrow_mut().push(a[1..].to_vec());
            Ret::default()
        });
        e.register(ALLOC_TARGET, |e, a| Ret {
            eax: e.mem.alloc(e.mem.u32(a[1])),
            ..Ret::default()
        });
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ARRAY_RESERVE_MORE, |e, a| {
            let data = e.mem.alloc(8 * 8);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, 8);
            Ret::default()
        });
        frees
    }

    fn serializer(e: &mut Engine, size_answer: Option<i32>) {
        e.register(STRUCTURE_LAYOUT_CONSTRUCTOR, |_, _| Ret::default());
        e.register(STREAM_WRITER_CONSTRUCTOR, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        e.register(STREAM_WRITER_DESTRUCTOR, |_, _| Ret::default());
        e.register_double(SERIALIZE_WRITE_OBJECT, move |e, a| {
            let characters = e.mem.u32(a[0]);
            let data = e.mem.alloc(8);
            e.mem.set_u32(characters, data);
            e.mem.set_u32(characters + 4, 5);
            e.mem.set_u32(characters + 8, 8);
            if a[2] == 0x100 {
                let records = e.mem.alloc(0x30);
                e.mem.set_u32(records + 8, 0x200);
                e.mem.set_u32(records + 0x10, 0x300);
                e.mem.set_u32(a[6], records);
                e.mem.set_u32(a[6] + 4, 1);
                e.mem.set_u32(a[6] + 8, 2);
            }
            Ret {
                eax: size_answer.unwrap_or(5) as u32,
                ..Ret::default()
            }
        });
    }

    fn visited_array(e: &mut Engine) -> u32 {
        let array = e.mem.alloc(0xc);
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, 8);
        array
    }

    const ALLOCATOR_VTABLE: u32 = 0x4400_6100;

    const ALLOC_TARGET: u32 = 0x4400_6002;

    const FREE_TARGET: u32 = 0x4400_6001;

    type Frees = Rc<RefCell<Vec<Vec<u32>>>>;

    #[test]
    fn hk_inspect_process_add_top_level_object() {
        Diff::new(entry!(0x00dd_b310, hkinspectprocess_dispatch::hk_inspect_process_add_top_level_object(Ptr, u32, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let log: Log = Rc::default();
                for address in [WRITE_U32, WRITE_BYTE, WRITE_U64, WRITE_RAW] {
                    let sink = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        sink.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let process = process(e, 0);
                args![process, 0x100u32, 0x200u32, 0x300u32+case.word(0)].to_vec()
            })
            .goes_by_address(&[0x00d6_0960, 0x00d6_05d0, 0x00d6_09a0])
            .run()
            .assert_same();
    }

    #[test]
    fn find_member_item() {
        Diff::new(entry!(0x00dd_b450, hkinspectprocess_dispatch::find_member_item(u32, u32, u32, u32, u32) -> u32))

            .goes_by_address(&[0x00d8_6910,0x00d4_6f20]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0,19,20,25,33])]).setup(|e, c| {
                e.register(GET_ARRAY_MEMBER_SIZE, |_, _| Ret {
                    eax: 8,
                    ..Ret::default()
                });
                e.register(GET_STRUCT_CLASS, |e, a| Ret {
                    eax: e.mem.u32(a[0] + 4),
                    ..Ret::default()
                });
                let second_member = e.mem.alloc(0x20);
                e.mem.set_u16(second_member + 0x12, 0x20);
                e.mem.set_u8(second_member + 0xc, 24);
                e.register_double(CLASS_GET_MEMBER, move |_, a| {
                    assert_eq!(a[1], 3);
                    Ret {
                        eax: second_member,
                        ..Ret::default()
                    }
                });
                let steps = e.mem.alloc(8);
                for (i, step) in [9u16, 3, 2].into_iter().enumerate() {
                    e.mem.set_u16(steps + 2 * i as u32, step);
                }
                let path = e.mem.alloc(4);
                e.mem.set_u32(path, steps);
                let member = e.mem.alloc(0x20);
                e.mem.set_u32(member + 4, 0x5555);
                e.mem.set_u8(member + 0xd, 1);
                args![member,0x4000u32,c.word(0),path,0u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_inspect_process_remove_top_level_object() {
        Diff::new(entry!(0x00dd_b550, hkinspectprocess_dispatch::hk_inspect_process_remove_top_level_object(Ptr, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let log: Log = Rc::default();
                for address in [WRITE_U32, WRITE_BYTE, WRITE_U64, WRITE_RAW] {
                    let sink = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        sink.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let process = process(e, 0);
                let data = e.mem.alloc(0x18);
                for (i, value) in [0x10u32, 1, 0x20, 2, 0x30, 3].into_iter().enumerate() {
                    e.mem.set_u32(data + 4 * i as u32, value);
                }
                e.mem.set_u32(process + 0x20, data);
                e.mem.set_u32(process + 0x24, 3);
                args![process, 0x10u32+case.word(0)].to_vec()
            })
            .goes_by_address(&[0x00d6_0960, 0x00d6_05d0, 0x00d6_09a0])
            .run()
            .assert_same();
    }

    #[test]
    fn hk_inspect_process_write_object() {
        Diff::new(entry!(0x00dd_b770, hkinspectprocess_dispatch::hk_inspect_process_write_object(Ptr, u32, u32, u32, u32) -> u32))

            .goes_by_address(&[0x00c8_5750,0x00cc_06f0,0x00d6_07b0,0x00cc_0780]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let log: Log = Rc::default();
                for address in [WRITE_U32, WRITE_BYTE, WRITE_U64, WRITE_RAW] {
                    let sink = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        sink.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let _frees = memory(e);
                serializer(e, None);
                let process = process(e, 0);
                let visited = visited_array(e);
                args![process, 0x100u32, 0x1u32, 0x0abc_de01u32+case.word(0), visited].to_vec()
            })
            .goes_by_address(&[0x00dc_1680, 0x00e0_bd40, 0x00d6_0960, 0x00d6_05d0, 0x00dd_b770])
            .run()
            .assert_same();
    }
}
mod hkkdtree_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::kdtree_and_streams::hkkdtree_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const LARGEST_FLOAT: u32 = 0x0104_da48;

    const LOWEST_FLOAT: u32 = 0x0104_e148;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const NOT_OWNED: u32 = 0x8000_0000;

    fn memory(e: &mut Engine) -> (Calls, Calls) {
        let frees: Calls = Rc::default();
        let reserves: Calls = Rc::default();
        e.put_vtable(ALLOCATOR_VTABLE, &[0, 0, 0, 0, FREE_TARGET]);
        let sink = Rc::clone(&frees);
        e.register_double(FREE_TARGET, move |_, a| {
            sink.borrow_mut().push(a[1..].to_vec());
            Ret::default()
        });
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&reserves);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            sink.borrow_mut().push(a.to_vec());
            let data = e.mem.alloc(a[2] * a[3]);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        (frees, reserves)
    }

    const ALLOCATOR_VTABLE: u32 = 0x4400_5100;

    type Calls = Rc<RefCell<Vec<Vec<u32>>>>;

    const FREE_TARGET: u32 = 0x4400_5001;

    #[test]
    fn hk_kd_tree_init_node_array() {
        Diff::new(entry!(
            0x00d9_7770,
            hkkdtree_dispatch::hk_kd_tree_init_node_array(Ptr, i32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0104_d000, 0x2000);
            e.mem.set_u32(LARGEST_FLOAT, 0x7f7f_ffee);
            e.mem.set_u32(LOWEST_FLOAT, 0xff7f_ffee);

            let (_, _reserves) = memory(e);
            let tree = e.mem.alloc(0x50);
            e.mem.set_u32(tree + 8, NOT_OWNED);
            args![tree, 5u32 - case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkkdtreebuilder_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::kdtree_and_streams::hkkdtreebuilder_dispatch;
    use engine_typed::havok::HAVOK;
    #[test]
    fn eight_vectors_are_zeroed() {
        Diff::new(
            entry!(0x00df_3210, hkkdtreebuilder_dispatch::eight_vectors_are_zeroed(u32) -> u32),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let target = e.mem.alloc(0x90);
            e.mem.write(target, &[0xcd + case.word(0) as u8; 0x90]);
            args![target].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn entries_are_set_and_vectors_copied_ov3() {
        Diff::new(entry!(0x00df_3330, hkkdtreebuilder_dispatch::entries_are_set_and_vectors_copied_ov3(u32, u32, u32, u32, u32, i32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let entries = e.mem.alloc(0x40);
                let source = e.mem.alloc(0x80);
                let destination = e.mem.alloc(0x80);
                for byte in 0..0x80 {
                    e.mem.set_u8(source + byte, byte as u8 + 1);
                }
                e.call(0x00df_32a0, &args![entries, 3u32]);
                assert_eq!(e.mem.u32(entries + 0x18), 0x7fff_ffff);
                assert_eq!(e.mem.u32(entries + 0x1c), 0);
                e.call(
                    0x00df_32d0,
                    &args![entries, source, destination, 1u32, 0x8000_0002u32],
                );
                assert_eq!(e.mem.u32(entries + 8), 2);
                assert_eq!(e.mem.u32(entries + 0xc), 1);
                assert_eq!(
                    e.mem.bytes(destination + 0x20, 0x10),
                    e.mem.bytes(source + 0x20, 0x10)
                );
                assert_eq!(e.mem.u32(destination), 0);
                args![entries, source, destination, 0u32, 1u32, 3u32-case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkkdtreebuildingutils_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::kdtree_and_streams::hkkdtreebuildingutils_dispatch;
    const BOUNDS_CONSTANT: u32 = 0x0126_84d0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const WRITER_CONSTRUCT: u32 = 0x00df_3110;

    const WRITER_FLUSH: u32 = 0x00df_3160;

    const ALLOCATOR_VTABLE: u32 = 0x0128_0000;

    const ROUTER_CELL: u32 = 0x0127_0800;

    fn source(e: &mut Engine, primitives: u32) -> u32 {
        e.put_vtable(
            SOURCE_VTABLE,
            &[0, 0, 0, 0x0900_0010, 0x0900_0011, 0x0900_0012],
        );
        e.mem.set_u32(SOURCE_VTABLE + 0x40, primitives);
        e.register(0x0900_0010, |e, _| {
            e.mem.u32(SOURCE_VTABLE + 0x40).into_ret()
        });
        e.register(0x0900_0011, |_, a| (0x0003_0000 + 2 * a[1]).into_ret());
        e.register(0x0900_0012, |e, a| {
            e.mem.set_u16(a[2], a[1] as u16);
            e.mem.set_u16(a[2] + 2, 0x11);
            Ret::default()
        });
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, SOURCE_VTABLE);
        object
    }

    const SOURCE_VTABLE: u32 = 0x0128_1000;

    #[test]
    fn hk_kd_tree_building_utils_project_primitives() {
        Diff::new(entry!(
            0x00d9_dab0,
            hkkdtreebuildingutils_dispatch::hk_kd_tree_building_utils_project_primitives(
                Ptr, i32, i32, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0126_8000, 0x1000);
            e.map(0x0127_0000, 0x1000);
            for (i, word) in [0x1111_1111u32, 0x2222_2222, 0x3333_3333, 0x4444_4444]
                .into_iter()
                .enumerate()
            {
                e.mem.set_u32(BOUNDS_CONSTANT + 4 * i as u32, word);
            }
            e.put_vtable(
                ALLOCATOR_VTABLE,
                &[0, 0x0900_0001, 0x0900_0002, 0x0900_0003, 0x0900_0004],
            );
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(ROUTER_CELL, router);
            e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
            e.register(0x0900_0001, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(0x0900_0002, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(0x0900_0003, |e, a| {
                let bytes = e.mem.u32(a[1]);
                e.mem.alloc(bytes).into_ret()
            });
            e.register(0x0900_0004, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(WRITER_CONSTRUCT, |_, _| Ret::default());
            e.register(WRITER_FLUSH, |_, _| Ret::default());

            let object = source(e, 0);
            let entries = e.mem.alloc(48);
            args![object, 1u32, 3u32 - case.word(0), entries].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hklargeblockallocator_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::kdtree_and_streams::hklargeblockallocator_dispatch;
    use engine_typed::havok::HAVOK;
    const OPERATOR_DELETE: u32 = 0x0040_1030;

    const VTABLE: u32 = 0x010d_7c34;

    const FALLBACK_GIVE_UP: u32 = 0x0900_3009;

    const FALLBACK_ROOM: u32 = 0x0900_3008;

    const FALLBACK_VTABLE: u32 = 0x0128_2100;

    const SERVER_ALLOC: u32 = 0x0900_3003;

    const SERVER_CRITICAL_ALLOC: u32 = 0x0900_3006;

    const SERVER_CRITICAL_FREE: u32 = 0x0900_3007;

    const SERVER_FLAG: u32 = 0x0900_3001;

    const SERVER_FREE: u32 = 0x0900_3004;

    const SERVER_RESIZE: u32 = 0x0900_3005;

    const SERVER_ROUND: u32 = 0x0900_3002;

    const SERVER_VTABLE: u32 = 0x0128_2000;

    const SWITCHES: u32 = 0x0127_0900;

    fn noop(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }

    fn heap(e: &mut Engine) -> (u32, u32) {
        let allocator = e.mem.alloc(0xd0);
        let server = e.mem.alloc(8);
        e.mem.set_u32(server, SERVER_VTABLE);
        e.call(0x00dd_8d40, &args![allocator, server]);
        (allocator, server)
    }

    fn two_segments(e: &mut Engine, allocator: u32) -> (u32, u32) {
        let (first, second) = (e.mem.alloc(0x40), e.mem.alloc(0x40));
        let sentinel = allocator + 0xa4;
        e.mem.set_u32(first + 0xc, 0x1000);
        e.mem.set_u32(second + 0xc, 0x2000);
        e.mem.set_u32(sentinel + 4, first);
        e.mem.set_u32(first, sentinel);
        e.mem.set_u32(first + 4, second);
        e.mem.set_u32(second, first);
        e.mem.set_u32(second + 4, sentinel);
        e.mem.set_u32(sentinel, second);
        (first, second)
    }

    fn free_chunk(e: &mut Engine, size: u32) -> u32 {
        let block = e.mem.alloc(size + 0x40);
        e.mem.set_u32(block + 4, size | 1);
        e.mem.set_u32(block + size + 4, 2);
        block
    }

    #[test]
    fn hk_large_block_allocator_compute_tree_index() {
        Diff::new(entry!(0x00dd_7e00, hklargeblockallocator_dispatch::hk_large_block_allocator_compute_tree_index(u32) -> i32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0,255,256,384,512,768,1024,0x5000,0xffffff,0x1000000,u32::MAX])]).setup(|e, c| {
                e.map(0x0127_0000, 0x1000);
                e.put_vtable(
                    VTABLE,
                    &[
                        0x00dd_8df0,
                        0x00dd_84c0,
                        0x00dd_89b0,
                        0x00dd_8910,
                        0x00dd_8a80,
                        0x00dd_8a90,
                        0x00dd_8700,
                        0x00dd_8750,
                    ],
                );
                e.put_vtable(
                    SERVER_VTABLE,
                    &[
                        0,
                        SERVER_FLAG,
                        SERVER_ROUND,
                        SERVER_ALLOC,
                        SERVER_FREE,
                        SERVER_RESIZE,
                        0,
                        0,
                        0,
                        SERVER_CRITICAL_ALLOC,
                        SERVER_CRITICAL_FREE,
                    ],
                );
                e.put_vtable(FALLBACK_VTABLE, &[0, FALLBACK_ROOM, FALLBACK_GIVE_UP]);
                e.register(SERVER_FLAG, |e, a| {
                    let flag = e.mem.u32(SWITCHES);
                    e.mem.set_u8(a[1], flag as u8);
                    a[1].into_ret()
                });
                e.register(SERVER_ROUND, |_, a| ((a[1] + 0xfff) & !0xfff).into_ret());
                e.register(SERVER_ALLOC, |e, a| {
                    if e.mem.u32(SWITCHES + 8) != 0 {
                        return 0u32.into_ret();
                    }

                    let block = e.mem.alloc(a[1] + 0x2_0000);
                    e.mem.set_u32(a[2], a[1]);
                    block.into_ret()
                });
                e.register(SERVER_FREE, |e, a| {
                    e.mem.free(a[1]);
                    Ret::default()
                });
                e.register(SERVER_RESIZE, |e, a| {
                    let ok = e.mem.u32(SWITCHES + 4);
                    e.mem.set_u8(a[1], ok as u8);
                    if ok != 0 {
                        e.mem.set_u32(a[5], a[4]);
                    }
                    a[1].into_ret()
                });
                e.register(SERVER_CRITICAL_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
                e.register(SERVER_CRITICAL_FREE, noop);
                e.register(FALLBACK_ROOM, noop);
                e.register(FALLBACK_GIVE_UP, noop);
                e.register(OPERATOR_DELETE, noop);

                args![c.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn is_the_base_two_logarithm_of_a_power_of_two() {
        Diff::new(entry!(0x00dd_7e70, hklargeblockallocator_dispatch::is_the_base_two_logarithm_of_a_power_of_two(u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0,1,10,15,30,31])]).setup(|e, c| {
                e.map(0x0127_0000, 0x1000);
                e.put_vtable(
                    VTABLE,
                    &[
                        0x00dd_8df0,
                        0x00dd_84c0,
                        0x00dd_89b0,
                        0x00dd_8910,
                        0x00dd_8a80,
                        0x00dd_8a90,
                        0x00dd_8700,
                        0x00dd_8750,
                    ],
                );
                e.put_vtable(
                    SERVER_VTABLE,
                    &[
                        0,
                        SERVER_FLAG,
                        SERVER_ROUND,
                        SERVER_ALLOC,
                        SERVER_FREE,
                        SERVER_RESIZE,
                        0,
                        0,
                        0,
                        SERVER_CRITICAL_ALLOC,
                        SERVER_CRITICAL_FREE,
                    ],
                );
                e.put_vtable(FALLBACK_VTABLE, &[0, FALLBACK_ROOM, FALLBACK_GIVE_UP]);
                e.register(SERVER_FLAG, |e, a| {
                    let flag = e.mem.u32(SWITCHES);
                    e.mem.set_u8(a[1], flag as u8);
                    a[1].into_ret()
                });
                e.register(SERVER_ROUND, |_, a| ((a[1] + 0xfff) & !0xfff).into_ret());
                e.register(SERVER_ALLOC, |e, a| {
                    if e.mem.u32(SWITCHES + 8) != 0 {
                        return 0u32.into_ret();
                    }

                    let block = e.mem.alloc(a[1] + 0x2_0000);
                    e.mem.set_u32(a[2], a[1]);
                    block.into_ret()
                });
                e.register(SERVER_FREE, |e, a| {
                    e.mem.free(a[1]);
                    Ret::default()
                });
                e.register(SERVER_RESIZE, |e, a| {
                    let ok = e.mem.u32(SWITCHES + 4);
                    e.mem.set_u8(a[1], ok as u8);
                    if ok != 0 {
                        e.mem.set_u32(a[5], a[4]);
                    }
                    a[1].into_ret()
                });
                e.register(SERVER_CRITICAL_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
                e.register(SERVER_CRITICAL_FREE, noop);
                e.register(FALLBACK_ROOM, noop);
                e.register(FALLBACK_GIVE_UP, noop);
                e.register(OPERATOR_DELETE, noop);

                args![1u32<<c.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_large_block_allocator_destructor() {
        Diff::new(entry!(
            0x00dd_7ec0,
            hklargeblockallocator_dispatch::hk_large_block_allocator_destructor(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0127_0000, 0x1000);
            e.put_vtable(
                VTABLE,
                &[
                    0x00dd_8df0,
                    0x00dd_84c0,
                    0x00dd_89b0,
                    0x00dd_8910,
                    0x00dd_8a80,
                    0x00dd_8a90,
                    0x00dd_8700,
                    0x00dd_8750,
                ],
            );
            e.put_vtable(
                SERVER_VTABLE,
                &[
                    0,
                    SERVER_FLAG,
                    SERVER_ROUND,
                    SERVER_ALLOC,
                    SERVER_FREE,
                    SERVER_RESIZE,
                    0,
                    0,
                    0,
                    SERVER_CRITICAL_ALLOC,
                    SERVER_CRITICAL_FREE,
                ],
            );
            e.put_vtable(FALLBACK_VTABLE, &[0, FALLBACK_ROOM, FALLBACK_GIVE_UP]);
            e.register(SERVER_FLAG, |e, a| {
                let flag = e.mem.u32(SWITCHES);
                e.mem.set_u8(a[1], flag as u8);
                a[1].into_ret()
            });
            e.register(SERVER_ROUND, |_, a| ((a[1] + 0xfff) & !0xfff).into_ret());
            e.register(SERVER_ALLOC, |e, a| {
                if e.mem.u32(SWITCHES + 8) != 0 {
                    return 0u32.into_ret();
                }

                let block = e.mem.alloc(a[1] + 0x2_0000);
                e.mem.set_u32(a[2], a[1]);
                block.into_ret()
            });
            e.register(SERVER_FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(SERVER_RESIZE, |e, a| {
                let ok = e.mem.u32(SWITCHES + 4);
                e.mem.set_u8(a[1], ok as u8);
                if ok != 0 {
                    e.mem.set_u32(a[5], a[4]);
                }
                a[1].into_ret()
            });
            e.register(SERVER_CRITICAL_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(SERVER_CRITICAL_FREE, noop);
            e.register(FALLBACK_ROOM, noop);
            e.register(FALLBACK_GIVE_UP, noop);
            e.register(OPERATOR_DELETE, noop);

            let (allocator, _) = heap(e);
            let (_first, _second) = two_segments(e, allocator);
            args![allocator].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_large_block_allocator_unlink_large_chunk() {
        Diff::new(entry!(
            0x00dd_80d0,
            hklargeblockallocator_dispatch::hk_large_block_allocator_unlink_large_chunk(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0127_0000, 0x1000);
            e.put_vtable(
                VTABLE,
                &[
                    0x00dd_8df0,
                    0x00dd_84c0,
                    0x00dd_89b0,
                    0x00dd_8910,
                    0x00dd_8a80,
                    0x00dd_8a90,
                    0x00dd_8700,
                    0x00dd_8750,
                ],
            );
            e.put_vtable(
                SERVER_VTABLE,
                &[
                    0,
                    SERVER_FLAG,
                    SERVER_ROUND,
                    SERVER_ALLOC,
                    SERVER_FREE,
                    SERVER_RESIZE,
                    0,
                    0,
                    0,
                    SERVER_CRITICAL_ALLOC,
                    SERVER_CRITICAL_FREE,
                ],
            );
            e.put_vtable(FALLBACK_VTABLE, &[0, FALLBACK_ROOM, FALLBACK_GIVE_UP]);
            e.register(SERVER_FLAG, |e, a| {
                let flag = e.mem.u32(SWITCHES);
                e.mem.set_u8(a[1], flag as u8);
                a[1].into_ret()
            });
            e.register(SERVER_ROUND, |_, a| ((a[1] + 0xfff) & !0xfff).into_ret());
            e.register(SERVER_ALLOC, |e, a| {
                if e.mem.u32(SWITCHES + 8) != 0 {
                    return 0u32.into_ret();
                }

                let block = e.mem.alloc(a[1] + 0x2_0000);
                e.mem.set_u32(a[2], a[1]);
                block.into_ret()
            });
            e.register(SERVER_FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(SERVER_RESIZE, |e, a| {
                let ok = e.mem.u32(SWITCHES + 4);
                e.mem.set_u8(a[1], ok as u8);
                if ok != 0 {
                    e.mem.set_u32(a[5], a[4]);
                }
                a[1].into_ret()
            });
            e.register(SERVER_CRITICAL_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(SERVER_CRITICAL_FREE, noop);
            e.register(FALLBACK_ROOM, noop);
            e.register(FALLBACK_GIVE_UP, noop);
            e.register(OPERATOR_DELETE, noop);

            let (allocator, _) = heap(e);
            let bin2 = allocator + 0x18 + 2 * 4;
            let a = free_chunk(e, 0x200);
            let b = free_chunk(e, 0x200);
            let c = free_chunk(e, 0x280);
            let d = free_chunk(e, 0x300);

            e.call(0x00dd_8010, &args![allocator, a, 0x200u32]);
            assert_eq!(e.mem.u32(bin2), a);
            assert_eq!(e.mem.u32(allocator + 8), 1 << 2);
            assert_eq!(e.mem.u32(a + 0x18), bin2);
            assert_eq!((e.mem.u32(a + 8), e.mem.u32(a + 0xc)), (a, a));
            assert_eq!(e.mem.u32(a + 0x1c), 2);

            e.call(0x00dd_8010, &args![allocator, b, 0x200u32]);
            assert_eq!((e.mem.u32(a + 0xc), e.mem.u32(a + 8)), (b, b));
            assert_eq!((e.mem.u32(b + 0xc), e.mem.u32(b + 8)), (a, a));
            assert_eq!(e.mem.u32(b + 0x18), 0);

            e.call(0x00dd_8010, &args![allocator, c, 0x280u32]);
            assert_eq!(e.mem.u32(a + 0x14), c);
            assert_eq!(e.mem.u32(c + 0x18), a);

            e.call(0x00dd_8010, &args![allocator, d, 0x300u32]);
            assert_eq!(e.mem.u32(allocator + 8), (1 << 2) | (1 << 3));
            assert_eq!(e.mem.u32(allocator + 0x18 + 3 * 4), d);
            args![allocator, b].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkleakdetectallocator_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::kdtree_and_streams::hkleakdetectallocator_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const EMPTY: u32 = 0xffff_ffff;

    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

    const GET_CALL_STACK: u32 = 0x00da_2b50;

    const GET_CURRENT_PROCESS: u32 = 0x00fd_f110;

    const GET_STACK_TRACE: u32 = 0x00da_2b20;

    const HK_SNPRINTF: u32 = 0x00cb_0f60;

    const INSERT_CALL_STACK: u32 = 0x00da_2bd0;

    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

    const MAP_INSERT: u32 = 0x00d5_f480;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_COPY: u32 = 0x00d2_caa0;

    const MEM_SET: u32 = 0x00d2_cab0;

    const SNAPSHOT_CLEAR: u32 = 0x00dd_6ec0;

    const STRING_MEM_COPY: u32 = 0x00cb_1260;

    const UNKNOWN_NAME: u32 = 0x010d_4e08;

    const WIN_MAIN: u32 = 0x010d_4e00;

    const CHILD_ALLOC: u32 = 0x0900_7001;

    const CHILD_FREE: u32 = 0x0900_7002;

    const CHILD_SIZE: u32 = 0x0900_7004;

    const CHILD_STATS: u32 = 0x0900_7003;

    const CHILD_VTABLE: u32 = 0x0128_6000;

    const COUNT_CELL: u32 = 0x0127_0804;

    const ERROR_FUNCTION: u32 = 0x0900_7007;

    const FIRST_SIZE: u32 = 0x0900_7005;

    const FIRST_VTABLE: u32 = 0x0128_6100;

    const ROUTER_CELL: u32 = 0x0127_0800;

    const SECOND_ALLOC: u32 = 0x0900_7006;

    const SECOND_VTABLE: u32 = 0x0128_6200;

    type Texts = Rc<RefCell<Vec<(String, u32)>>>;

    fn new_map(e: &mut Engine) -> u32 {
        let map = e.mem.alloc(0xc);
        let slots = e.mem.alloc(8 * 16);
        for slot in 0..8 {
            e.mem.set_u32(slots + 16 * slot, EMPTY);
        }
        e.mem.set_u32(map, slots);
        e.mem.set_u32(map + 8, 7);
        map
    }

    fn noop(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }

    fn put_entry(e: &mut Engine, map: u32, key: u32, entry: u32, size: u32, flag: u32) {
        let slots = e.mem.u32(map);
        let mask = e.mem.u32(map + 8);
        let mut slot = (key >> 4).wrapping_mul(0x9e37_79b1) & mask;
        while e.mem.u32(slots + 16 * slot) != EMPTY {
            slot = (slot + 1) & mask;
        }
        let at = slots + 16 * slot;
        e.mem.set_u32(at, key);
        e.mem.set_u32(at + 4, entry);
        e.mem.set_u32(at + 8, size);
        e.mem.set_u32(at + 0xc, flag);
        let count = e.mem.u32(map + 4);
        e.mem.set_u32(map + 4, count + 1);
    }

    const CRT_SNPRINTF: u32 = 0x00ec_a38d;

    fn tracer(e: &mut Engine) -> u32 {
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(table + 0x18, SYMBOL_FUNCTION);
        e.mem.set_u32(table + 0x28, LINE_FUNCTION);
        let tracer = e.mem.alloc(0x10);
        e.mem.set_u32(tracer + 8, table);
        e.mem.set_u32(TABLE, 0);
        e.register(SYMBOL_FUNCTION, |e, a| {
            let name: &[u8] = match a[1] {
                0x2000 => return Ret::default(),
                0x3000 => b"WinMain",
                _ => b"Update",
            };
            e.mem.set_cstr(a[3] + 0x14, name);
            1u32.into_ret()
        });
        e.register(LINE_FUNCTION, |e, a| {
            let file = e.mem.alloc(16);
            e.mem.set_cstr(file, b"file.cpp");
            e.mem.set_u32(a[4] + 8, 42);
            e.mem.set_u32(a[4] + 0xc, file);
            Ret::default()
        });
        e.register(CRT_SNPRINTF, |e, a| {
            let file = String::from_utf8_lossy(&e.mem.cstr(a[3])).into_owned();
            let name = String::from_utf8_lossy(&e.mem.cstr(a[5])).into_owned();
            let text = format!("{}({}):'{}'\n", file, a[4] as i32, name);
            e.mem.set_cstr(a[0], text.as_bytes());
            Ret::default()
        });
        tracer
    }

    const LINE_FUNCTION: u32 = 0x0900_7009;

    const SYMBOL_FUNCTION: u32 = 0x0900_7008;

    const TABLE: u32 = 0x0127_0a00;

    #[test]
    fn the_map_lookup_and_removal_use_16_byte_slots() {
        Diff::new(entry!(0x00d5_f520, hkleakdetectallocator_dispatch::the_map_lookup_and_removal_use_16_byte_slots(Ptr, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0127_0000, 0x1000);
                e.map(0x0126_9000, 0x1000);
                e.map(0x010d_1000, 0x1000);
                e.map(0x010d_4000, 0x2000);
                e.mem.set_cstr(WIN_MAIN, b"WinMain");
                e.mem.set_cstr(UNKNOWN_NAME, b"(unknown)");
                e.put_vtable(
                    CHILD_VTABLE,
                    &[
                        0,
                        CHILD_ALLOC,
                        CHILD_FREE,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        CHILD_STATS,
                        CHILD_SIZE,
                    ],
                );
                e.put_vtable(FIRST_VTABLE, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, FIRST_SIZE]);
                e.put_vtable(SECOND_VTABLE, &[0, SECOND_ALLOC]);
                let first = e.mem.alloc(8);
                e.mem.set_u32(first, FIRST_VTABLE);
                let second = e.mem.alloc(8);
                e.mem.set_u32(second, SECOND_VTABLE);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, first);
                e.mem.set_u32(router + 0x14, second);
                e.mem.set_u32(ROUTER_CELL, router);
                e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
                e.register(CHILD_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
                e.register(CHILD_FREE, |e, a| {
                    e.mem.free(a[1]);
                    Ret::default()
                });
                e.register(CHILD_STATS, |_, _| 0x5151u32.into_ret());
                e.register(CHILD_SIZE, |_, a| (a[2] + 0x10).into_ret());
                e.register(FIRST_SIZE, noop);
                e.register(SECOND_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
                for address in [
                    ENTER_CRITICAL_SECTION,
                    LEAVE_CRITICAL_SECTION,
                    SNAPSHOT_CLEAR,
                    HK_SNPRINTF,
                ] {
                    e.register(address, noop);
                }
                e.register(GET_CURRENT_PROCESS, |_, _| 0x4242u32.into_ret());
                e.register(MEM_SET, |e, a| {
                    let bytes = vec![a[1] as u8; a[2] as usize];
                    e.mem.write(a[0], &bytes);
                    Ret::default()
                });
                for address in [MEM_COPY, STRING_MEM_COPY] {
                    e.register(address, |e, a| {
                        let bytes = e.mem.bytes(a[1], a[2]);
                        e.mem.write(a[0], &bytes);
                        Ret::default()
                    });
                }
                e.register(GET_STACK_TRACE, |e, a| {
                    for (i, word) in [0x31u32, 0x32, 0x33].into_iter().enumerate() {
                        e.mem.set_u32(a[1] + 4 * i as u32, word);
                    }
                    3u32.into_ret()
                });
                e.register(INSERT_CALL_STACK, |_, _| 0x77u32.into_ret());
                e.register(GET_CALL_STACK, |e, a| {
                    let count = e.mem.u32(COUNT_CELL).min(a[3]);
                    for i in 0..count {
                        e.mem.set_u32(a[2] + 4 * i, 0xa1 + i);
                    }
                    count.into_ret()
                });
                e.register(MAP_INSERT, |e, a| {
                    put_entry(e, a[0], a[2], a[3], a[4], a[5]);
                    Ret::default()
                });
                let texts: Texts = Rc::default();
                let log = Rc::clone(&texts);
                e.register_double(ERROR_FUNCTION, move |e, a| {
                    let text = String::from_utf8_lossy(&e.mem.cstr(a[0])).into_owned();
                    log.borrow_mut().push((text, a[1]));
                    Ret::default()
                });

                let _ = texts;
                let map = new_map(e);

                for (i, key) in [0x100u32, 0x101, 0x102].into_iter().enumerate() {
                    put_entry(e, map, key, 0x10 + i as u32, 0x20 + i as u32, i as u32);
                }
                let _home = (0x100u32 >> 4).wrapping_mul(0x9e37_79b1) & 7;
                args![map, 0x101u32+case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn the_map_lookup_and_removal_use_16_byte_slots_ov2() {
        Diff::new(entry!(
            0x00d5_f570,
            hkleakdetectallocator_dispatch::the_map_lookup_and_removal_use_16_byte_slots_ov2(
                Ptr, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0127_0000, 0x1000);
            e.map(0x0126_9000, 0x1000);
            e.map(0x010d_1000, 0x1000);
            e.map(0x010d_4000, 0x2000);
            e.mem.set_cstr(WIN_MAIN, b"WinMain");
            e.mem.set_cstr(UNKNOWN_NAME, b"(unknown)");
            e.put_vtable(
                CHILD_VTABLE,
                &[
                    0,
                    CHILD_ALLOC,
                    CHILD_FREE,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    CHILD_STATS,
                    CHILD_SIZE,
                ],
            );
            e.put_vtable(FIRST_VTABLE, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, FIRST_SIZE]);
            e.put_vtable(SECOND_VTABLE, &[0, SECOND_ALLOC]);
            let first = e.mem.alloc(8);
            e.mem.set_u32(first, FIRST_VTABLE);
            let second = e.mem.alloc(8);
            e.mem.set_u32(second, SECOND_VTABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, first);
            e.mem.set_u32(router + 0x14, second);
            e.mem.set_u32(ROUTER_CELL, router);
            e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
            e.register(CHILD_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(CHILD_FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(CHILD_STATS, |_, _| 0x5151u32.into_ret());
            e.register(CHILD_SIZE, |_, a| (a[2] + 0x10).into_ret());
            e.register(FIRST_SIZE, noop);
            e.register(SECOND_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            for address in [
                ENTER_CRITICAL_SECTION,
                LEAVE_CRITICAL_SECTION,
                SNAPSHOT_CLEAR,
                HK_SNPRINTF,
            ] {
                e.register(address, noop);
            }
            e.register(GET_CURRENT_PROCESS, |_, _| 0x4242u32.into_ret());
            e.register(MEM_SET, |e, a| {
                let bytes = vec![a[1] as u8; a[2] as usize];
                e.mem.write(a[0], &bytes);
                Ret::default()
            });
            for address in [MEM_COPY, STRING_MEM_COPY] {
                e.register(address, |e, a| {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                    Ret::default()
                });
            }
            e.register(GET_STACK_TRACE, |e, a| {
                for (i, word) in [0x31u32, 0x32, 0x33].into_iter().enumerate() {
                    e.mem.set_u32(a[1] + 4 * i as u32, word);
                }
                3u32.into_ret()
            });
            e.register(INSERT_CALL_STACK, |_, _| 0x77u32.into_ret());
            e.register(GET_CALL_STACK, |e, a| {
                let count = e.mem.u32(COUNT_CELL).min(a[3]);
                for i in 0..count {
                    e.mem.set_u32(a[2] + 4 * i, 0xa1 + i);
                }
                count.into_ret()
            });
            e.register(MAP_INSERT, |e, a| {
                put_entry(e, a[0], a[2], a[3], a[4], a[5]);
                Ret::default()
            });
            let texts: Texts = Rc::default();
            let log = Rc::clone(&texts);
            e.register_double(ERROR_FUNCTION, move |e, a| {
                let text = String::from_utf8_lossy(&e.mem.cstr(a[0])).into_owned();
                log.borrow_mut().push((text, a[1]));
                Ret::default()
            });

            let _ = texts;
            let map = new_map(e);

            for (i, key) in [0x100u32, 0x101, 0x102].into_iter().enumerate() {
                put_entry(e, map, key, 0x10 + i as u32, 0x20 + i as u32, i as u32);
            }
            let home = (0x100u32 >> 4).wrapping_mul(0x9e37_79b1) & 7;
            assert_eq!(
                e.call(0x00d5_f520, &args![map, 0x101u32]).u32(),
                (home + 1) & 7
            );
            assert_eq!(e.call(0x00d5_f520, &args![map, 0x103u32]).u32(), 8);
            args![map, (home + case.word(0)) & 7].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn prints_a_line_per_address_until_win_main() {
        Diff::new(entry!(
            0x00da_2990,
            hkleakdetectallocator_dispatch::prints_a_line_per_address_until_win_main(
                Ptr, Ptr, i32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0127_0000, 0x1000);
            e.map(0x0126_9000, 0x1000);
            e.map(0x010d_1000, 0x1000);
            e.map(0x010d_4000, 0x2000);
            e.mem.set_cstr(WIN_MAIN, b"WinMain");
            e.mem.set_cstr(UNKNOWN_NAME, b"(unknown)");
            e.put_vtable(
                CHILD_VTABLE,
                &[
                    0,
                    CHILD_ALLOC,
                    CHILD_FREE,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    CHILD_STATS,
                    CHILD_SIZE,
                ],
            );
            e.put_vtable(FIRST_VTABLE, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, FIRST_SIZE]);
            e.put_vtable(SECOND_VTABLE, &[0, SECOND_ALLOC]);
            let first = e.mem.alloc(8);
            e.mem.set_u32(first, FIRST_VTABLE);
            let second = e.mem.alloc(8);
            e.mem.set_u32(second, SECOND_VTABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, first);
            e.mem.set_u32(router + 0x14, second);
            e.mem.set_u32(ROUTER_CELL, router);
            e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
            e.register(CHILD_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(CHILD_FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(CHILD_STATS, |_, _| 0x5151u32.into_ret());
            e.register(CHILD_SIZE, |_, a| (a[2] + 0x10).into_ret());
            e.register(FIRST_SIZE, noop);
            e.register(SECOND_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            for address in [
                ENTER_CRITICAL_SECTION,
                LEAVE_CRITICAL_SECTION,
                SNAPSHOT_CLEAR,
                HK_SNPRINTF,
            ] {
                e.register(address, noop);
            }
            e.register(GET_CURRENT_PROCESS, |_, _| 0x4242u32.into_ret());
            e.register(MEM_SET, |e, a| {
                let bytes = vec![a[1] as u8; a[2] as usize];
                e.mem.write(a[0], &bytes);
                Ret::default()
            });
            for address in [MEM_COPY, STRING_MEM_COPY] {
                e.register(address, |e, a| {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                    Ret::default()
                });
            }
            e.register(GET_STACK_TRACE, |e, a| {
                for (i, word) in [0x31u32, 0x32, 0x33].into_iter().enumerate() {
                    e.mem.set_u32(a[1] + 4 * i as u32, word);
                }
                3u32.into_ret()
            });
            e.register(INSERT_CALL_STACK, |_, _| 0x77u32.into_ret());
            e.register(GET_CALL_STACK, |e, a| {
                let count = e.mem.u32(COUNT_CELL).min(a[3]);
                for i in 0..count {
                    e.mem.set_u32(a[2] + 4 * i, 0xa1 + i);
                }
                count.into_ret()
            });
            e.register(MAP_INSERT, |e, a| {
                put_entry(e, a[0], a[2], a[3], a[4], a[5]);
                Ret::default()
            });
            let texts: Texts = Rc::default();
            let log = Rc::clone(&texts);
            e.register_double(ERROR_FUNCTION, move |e, a| {
                let text = String::from_utf8_lossy(&e.mem.cstr(a[0])).into_owned();
                log.borrow_mut().push((text, a[1]));
                Ret::default()
            });

            let tracer = tracer(e);
            let trace = e.mem.alloc(16);
            for (i, address) in [0x1000u32, 0x3000, 0x1100].into_iter().enumerate() {
                e.mem.set_u32(trace + 4 * i as u32, address);
            }
            args![
                tracer,
                trace,
                3u32,
                ERROR_FUNCTION,
                0xc0de_u32 + case.word(0)
            ]
            .to_vec()
        })
        .goes_by_address(&[0x00ec_a38d])
        .run()
        .assert_same();
    }
}
mod hklocalframe_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::kdtree_and_streams::hklocalframe_dispatch;
    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;

    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;

    const TRANSFORM_SET_MUL: u32 = 0x00cb_2240;

    const ALLOCATOR_VTABLE: u32 = 0x0128_4000;

    const COLLECT: u32 = 0x0900_5006;

    const COLLECTOR_VTABLE: u32 = 0x0128_4200;

    const FRAME_VTABLE: u32 = 0x0128_4100;

    const FREE_BUFFER: u32 = 0x0900_5001;

    const GET_LOCAL_POSITION: u32 = 0x0900_5003;

    const GET_LOCAL_TRANSFORM: u32 = 0x0900_5002;

    const GET_NEARBY_FRAMES: u32 = 0x0900_5004;

    const GET_PARENT: u32 = 0x0900_5005;

    const ROUTER_CELL: u32 = 0x0127_0800;

    fn frame(e: &mut Engine, id: u32, parent: u32) -> u32 {
        let frame = e.mem.alloc(0x100);
        e.mem.set_u32(frame, FRAME_VTABLE);
        e.mem.set_u32(frame + 0x80, parent);
        e.mem.set_u32(frame + 0x84, id);
        frame
    }

    fn noop(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }

    #[test]
    fn the_world_transform_multiplies_the_parents_by_the_local_one() {
        Diff::new(entry!(
            0x00df_66a0,
            hklocalframe_dispatch::the_world_transform_multiplies_the_parents_by_the_local_one(
                Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0127_0000, 0x1000);
            e.put_vtable(ALLOCATOR_VTABLE, &[0, 0, 0, 0, FREE_BUFFER]);
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(ROUTER_CELL, router);
            e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
            e.register(FREE_BUFFER, noop);

            e.put_vtable(
                FRAME_VTABLE,
                &[
                    0,
                    0,
                    0,
                    GET_LOCAL_TRANSFORM,
                    0,
                    GET_LOCAL_POSITION,
                    GET_NEARBY_FRAMES,
                    0,
                    GET_PARENT,
                ],
            );
            e.register(GET_LOCAL_TRANSFORM, |e, a| {
                let id = e.mem.u32(a[0] + 0x84);
                e.mem.set_u32(a[1], id);
                for (lane, value) in [id, 1, 2, 3].into_iter().enumerate() {
                    e.mem.set_u32(a[1] + 0x30 + 4 * lane as u32, value);
                }
                Ret::default()
            });
            e.register(GET_LOCAL_POSITION, |e, a| {
                let id = e.mem.u32(a[0] + 0x84);
                e.mem.set_u32(a[1], id);
                Ret::default()
            });
            e.register(GET_NEARBY_FRAMES, noop);
            e.register(GET_PARENT, |e, a| e.mem.u32(a[0] + 0x80).into_ret());
            e.put_vtable(COLLECTOR_VTABLE, &[0, 0, 0, COLLECT]);
            e.register(COLLECT, noop);
            for address in [
                ADD_REFERENCE,
                REMOVE_REFERENCE,
                STRING_PTR_DESTRUCT,
                SET_TRANSFORMED_INVERSE_POS,
            ] {
                e.register(address, noop);
            }

            e.register(TRANSFORM_SET_MUL, |e, a| {
                let value = e.mem.u32(a[1]) * 100 + e.mem.u32(a[2]);
                e.mem.set_u32(a[0], value);
                Ret::default()
            });
            let grandparent = frame(e, 3 + case.word(0), 0);
            let parent = frame(e, 2, grandparent);
            let _child = frame(e, 1, parent);
            let out = e.mem.alloc(0x40);
            args![grandparent, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_destructor_body_releases_the_children_group_and_storage() {
        Diff::new(entry!(
            0x00df_67d0,
            hklocalframe_dispatch::the_destructor_body_releases_the_children_group_and_storage(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0127_0000, 0x1000);
            e.put_vtable(ALLOCATOR_VTABLE, &[0, 0, 0, 0, FREE_BUFFER]);
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(ROUTER_CELL, router);
            e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
            e.register(FREE_BUFFER, noop);

            e.put_vtable(
                FRAME_VTABLE,
                &[
                    0,
                    0,
                    0,
                    GET_LOCAL_TRANSFORM,
                    0,
                    GET_LOCAL_POSITION,
                    GET_NEARBY_FRAMES,
                    0,
                    GET_PARENT,
                ],
            );
            e.register(GET_LOCAL_TRANSFORM, |e, a| {
                let id = e.mem.u32(a[0] + 0x84);
                e.mem.set_u32(a[1], id);
                for (lane, value) in [id, 1, 2, 3].into_iter().enumerate() {
                    e.mem.set_u32(a[1] + 0x30 + 4 * lane as u32, value);
                }
                Ret::default()
            });
            e.register(GET_LOCAL_POSITION, |e, a| {
                let id = e.mem.u32(a[0] + 0x84);
                e.mem.set_u32(a[1], id);
                Ret::default()
            });
            e.register(GET_NEARBY_FRAMES, noop);
            e.register(GET_PARENT, |e, a| e.mem.u32(a[0] + 0x80).into_ret());
            e.put_vtable(COLLECTOR_VTABLE, &[0, 0, 0, COLLECT]);
            e.register(COLLECT, noop);
            for address in [
                ADD_REFERENCE,
                REMOVE_REFERENCE,
                STRING_PTR_DESTRUCT,
                SET_TRANSFORMED_INVERSE_POS,
            ] {
                e.register(address, noop);
            }

            let frame_object = e.mem.alloc(0x100);
            let children = e.mem.alloc(16);
            e.mem.set_u32(children, 0xa1);
            e.mem.set_u32(children + 4, 0xa2);
            e.mem.set_u32(frame_object + 0x50, children);
            e.mem.set_u32(frame_object + 0x54, 2);
            e.mem.set_u32(frame_object + 0x58, 2);
            e.mem.set_u32(frame_object + 0x60, 0xb1 + case.word(0));
            args![frame_object].to_vec()
        })
        .goes_by_address(&[0x00cb_0c00])
        .run()
        .assert_same();
    }
}
mod hklocalframe_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::kdtree_and_streams::hklocalframe_geometry;
    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;

    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;

    const ALLOCATOR_VTABLE: u32 = 0x0128_4000;

    const COLLECT: u32 = 0x0900_5006;

    const COLLECTOR_VTABLE: u32 = 0x0128_4200;

    const FRAME_VTABLE: u32 = 0x0128_4100;

    const FREE_BUFFER: u32 = 0x0900_5001;

    const GET_LOCAL_POSITION: u32 = 0x0900_5003;

    const GET_LOCAL_TRANSFORM: u32 = 0x0900_5002;

    const GET_NEARBY_FRAMES: u32 = 0x0900_5004;

    const GET_PARENT: u32 = 0x0900_5005;

    const ROUTER_CELL: u32 = 0x0127_0800;

    fn frame_object(e: &mut Engine) -> u32 {
        let child = e.mem.alloc(0x100);
        e.mem.set_u32(child, FRAME_VTABLE);
        child
    }

    fn noop(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }

    #[test]
    fn hk_simple_localframe_get_nearby_frames() {
        Diff::new(entry!(
            0x00df_65d0,
            hklocalframe_geometry::hk_simple_localframe_get_nearby_frames(Ptr, Ptr, f32, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0127_0000, 0x1000);
            e.put_vtable(ALLOCATOR_VTABLE, &[0, 0, 0, 0, FREE_BUFFER]);
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(ROUTER_CELL, router);
            e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
            e.register(FREE_BUFFER, noop);

            e.put_vtable(
                FRAME_VTABLE,
                &[
                    0,
                    0,
                    0,
                    GET_LOCAL_TRANSFORM,
                    0,
                    GET_LOCAL_POSITION,
                    GET_NEARBY_FRAMES,
                    0,
                    GET_PARENT,
                ],
            );
            e.register(GET_LOCAL_TRANSFORM, |e, a| {
                let id = e.mem.u32(a[0] + 0x84);
                e.mem.set_u32(a[1], id);
                for (lane, value) in [id, 1, 2, 3].into_iter().enumerate() {
                    e.mem.set_u32(a[1] + 0x30 + 4 * lane as u32, value);
                }
                Ret::default()
            });
            e.register(GET_LOCAL_POSITION, |e, a| {
                let id = e.mem.u32(a[0] + 0x84);
                e.mem.set_u32(a[1], id);
                Ret::default()
            });
            e.register(GET_NEARBY_FRAMES, noop);
            e.register(GET_PARENT, |e, a| e.mem.u32(a[0] + 0x80).into_ret());
            e.put_vtable(COLLECTOR_VTABLE, &[0, 0, 0, COLLECT]);
            e.register(COLLECT, noop);
            for address in [
                ADD_REFERENCE,
                REMOVE_REFERENCE,
                STRING_PTR_DESTRUCT,
                SET_TRANSFORMED_INVERSE_POS,
            ] {
                e.register(address, noop);
            }

            let (radius, with_child) = (5.0, false);

            let frame = e.mem.alloc(0x100);
            for (lane, value) in [1.0f32, 2.0, 3.0, 0.0].into_iter().enumerate() {
                e.mem.set_f32(frame + 0x40 + 4 * lane as u32, value);
            }
            let collector = e.mem.alloc(8);
            e.mem.set_u32(collector, COLLECTOR_VTABLE);
            let position = e.mem.alloc(0x10);
            for (lane, value) in [4.0f32, 6.0, 3.0, 9.0].into_iter().enumerate() {
                e.mem.set_f32(position + 4 * lane as u32, value);
            }
            if with_child {
                let child = frame_object(e);
                let children = e.mem.alloc(8);
                e.mem.set_u32(children, child);
                e.mem.set_u32(frame + 0x50, children);
                e.mem.set_u32(frame + 0x54, 1 - case.word(0));
            }
            args![frame, position, radius, collector].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkinspectprocess_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::kdtree_and_streams::hkinspectprocess_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const READ_ARRAY_GENERIC: u32 = 0x00dd_8fe0;

    const READ_RAW: u32 = 0x00dd_90d0;

    const SERIALIZE_WRITE_OBJECT: u32 = 0x00e0_bd40;

    const STREAM_WRITER_CONSTRUCTOR: u32 = 0x00cc_06f0;

    const STREAM_WRITER_DESTRUCTOR: u32 = 0x00cc_0780;

    const STRUCTURE_LAYOUT_CONSTRUCTOR: u32 = 0x00dc_1680;

    const WRITE_BYTE: u32 = 0x00d6_05d0;

    const WRITE_RAW: u32 = 0x00d6_07b0;

    const WRITE_U32: u32 = 0x00d6_0960;

    const WRITE_U64: u32 = 0x00d6_09a0;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn memory(e: &mut Engine) -> Frees {
        let frees: Frees = Rc::default();
        e.put_vtable(ALLOCATOR_VTABLE, &[0, 0, 0, ALLOC_TARGET, FREE_TARGET]);
        let sink = Rc::clone(&frees);
        e.register_double(FREE_TARGET, move |_, a| {
            sink.borrow_mut().push(a[1..].to_vec());
            Ret::default()
        });
        e.register(ALLOC_TARGET, |e, a| Ret {
            eax: e.mem.alloc(e.mem.u32(a[1])),
            ..Ret::default()
        });
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ARRAY_RESERVE_MORE, |e, a| {
            let data = e.mem.alloc(8 * 8);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, 8);
            Ret::default()
        });
        frees
    }

    fn process(e: &mut Engine, registry: u32) -> u32 {
        let process = e.mem.alloc(0x60);
        let context = e.mem.alloc(0x60);
        e.mem.set_u32(context + 0x4c, registry);
        e.mem.set_u32(process + 0x14, ARCHIVE);
        e.mem.set_u32(process + 0x2c, context);
        process
    }

    fn scripted_reader(e: &mut Engine, script: Vec<Vec<u8>>) {
        let queue = Rc::new(RefCell::new(std::collections::VecDeque::from(script)));
        let source = Rc::clone(&queue);
        e.register_double(READ_ARRAY_GENERIC, move |e, a| {
            let item = source.borrow_mut().pop_front().expect("script exhausted");
            assert_eq!(item.len() as u32, a[2] * a[3]);
            e.mem.write(a[1], &item);
            Ret::default()
        });
        let source = Rc::clone(&queue);
        e.register_double(READ_RAW, move |e, a| {
            let item = source.borrow_mut().pop_front().expect("script exhausted");
            assert_eq!(item.len() as u32, a[2]);
            e.mem.write(a[1], &item);
            Ret::default()
        });
    }

    fn serializer(e: &mut Engine, size_answer: Option<i32>) {
        e.register(STRUCTURE_LAYOUT_CONSTRUCTOR, |_, _| Ret::default());
        e.register(STREAM_WRITER_CONSTRUCTOR, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        e.register(STREAM_WRITER_DESTRUCTOR, |_, _| Ret::default());
        e.register_double(SERIALIZE_WRITE_OBJECT, move |e, a| {
            let characters = e.mem.u32(a[0]);
            let data = e.mem.alloc(8);
            e.mem.set_u32(characters, data);
            e.mem.set_u32(characters + 4, 5);
            e.mem.set_u32(characters + 8, 8);
            if a[2] == 0x100 {
                let records = e.mem.alloc(0x30);
                e.mem.set_u32(records + 8, 0x200);
                e.mem.set_u32(records + 0x10, 0x300);
                e.mem.set_u32(a[6], records);
                e.mem.set_u32(a[6] + 4, 1);
                e.mem.set_u32(a[6] + 8, 2);
            }
            Ret {
                eax: size_answer.unwrap_or(5) as u32,
                ..Ret::default()
            }
        });
    }

    const ALLOCATOR_VTABLE: u32 = 0x4400_6100;

    const ALLOC_TARGET: u32 = 0x4400_6002;

    const ARCHIVE: u32 = 0x4400_6000;

    const FREE_TARGET: u32 = 0x4400_6001;

    type Frees = Rc<RefCell<Vec<Vec<u32>>>>;

    #[test]
    fn hk_inspect_process_consume_command() {
        Diff::new(entry!(
            0x00dd_bae0,
            hkinspectprocess_link::hk_inspect_process_consume_command(Ptr, u8)
        ))
        .goes_by_address(&[0x00dd_8fe0, 0x00dd_b770, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let log: Log = Rc::default();
            for address in [WRITE_U32, WRITE_BYTE, WRITE_U64, WRITE_RAW] {
                let sink = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    sink.borrow_mut().push((address, a.to_vec()));
                    Ret::default()
                });
            }

            memory(e);
            serializer(e, Some(0));
            let process = process(e, 0);
            let sub_object = process + 8;
            let data = e.mem.alloc(0x20);
            e.mem.set_u32(sub_object + 0x18, data);
            e.mem.set_u32(sub_object + 0x1c, 0);
            e.mem.set_u32(sub_object + 0x20, 4);
            let reader = e.mem.alloc(8);
            e.mem.set_u32(sub_object + 8, reader);
            let words = |object: u64, class: u64, flags: u8| {
                vec![
                    object.to_le_bytes().to_vec(),
                    class.to_le_bytes().to_vec(),
                    vec![flags],
                ]
            };

            scripted_reader(e, words(0x100, 0x1, 1));
            args![sub_object, 0x23u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkkdtreebuilder_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::kdtree_and_streams::hkkdtreebuilder_link;
    use engine_typed::havok::HAVOK;
    const AREA_STEP: u32 = 0x0102_40b0;

    const COST_FACTOR: u32 = 0x0105_559c;

    const SCALE_FLOAT: u32 = 0x010c_d644;

    const WORST_COST: u32 = 0x0104_da48;

    fn split_setup(e: &mut Engine, start: u32, entries: &[Box16], bounds: Box16) -> Split {
        let size = 0x10 * (start + entries.len() as u32);
        let first = e.mem.alloc(size);
        let second = e.mem.alloc(size);
        let tree = e.mem.alloc(8);
        e.mem.set_u32(tree, first);
        e.mem.set_u32(tree + 4, second);
        for (i, entry) in entries.iter().enumerate() {
            put_entry(e, first + 0x10 * (start + i as u32), *entry);
        }
        let split = e.mem.alloc(0x10);
        let buffers = e.mem.alloc(8);
        let at = e.mem.alloc(0x10);
        put_entry(e, at, bounds);
        Split {
            tree,
            split,
            buffers,
            bounds: at,
        }
    }

    fn wide(min_x: u16, max_x: u16) -> Box16 {
        ([min_x, 0, 0], [max_x, 4, 4])
    }

    type Box16 = ([u16; 3], [u16; 3]);

    struct Split {
        tree: u32,
        split: u32,
        buffers: u32,
        bounds: u32,
    }

    fn put_entry(e: &mut Engine, at: u32, entry: Box16) {
        for k in 0..3u32 {
            e.mem.set_u16(at + 2 * k, entry.0[k as usize]);
            e.mem.set_u16(at + 8 + 2 * k, entry.1[k as usize]);
        }
    }

    #[test]
    fn the_leading_zero_trick_counts_sixteen_bit_zeros() {
        Diff::new(entry!(0x00df_3250, hkkdtreebuilder_link::the_leading_zero_trick_counts_sixteen_bit_zeros(u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).inputs(&[engine_core::typed::diff::Input::Of(&[0,1,2,15,0x8000,0xffff])]).setup(|_,c|{


let value=c.word(0);args![value].to_vec()
}).run().assert_same();
    }

    #[test]
    fn entries_are_split_at_the_mean_of_their_middles() {
        Diff::new(entry!(0x00df_33b0, hkkdtreebuilder_link::entries_are_split_at_the_mean_of_their_middles(u32, i32, i32, u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        for page in [
            0x0101_1000,
            0x0102_4000,
            0x0104_d000,
            0x0105_5000,
            0x010c_d000,
            0x0126_8000,
        ] {
            e.map(page, 0x1000);
        }
        e.mem.set_f32(SCALE_FLOAT, 1.0);
        e.mem.set_f32(COST_FACTOR, 0.125);
        e.mem.set_f64(AREA_STEP, 8.0);
        e.mem.set_f32(WORST_COST, f32::MAX);



        let entries = [wide(0, 10), wide(2, 12+case.word(0) as u16), wide(20, 30), wide(22, 32)];
        let s = split_setup(e, 0, &entries, wide(0, 32));
args![s.tree, 0i32, 4i32, s.split, s.buffers, s.bounds].to_vec()
}).run().assert_same();
    }
}
mod hklargeblockallocator_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::kdtree_and_streams::hklargeblockallocator_link;
    use engine_typed::havok::HAVOK;
    const OPERATOR_DELETE: u32 = 0x0040_1030;

    const VTABLE: u32 = 0x010d_7c34;

    const FALLBACK_GIVE_UP: u32 = 0x0900_3009;

    const FALLBACK_ROOM: u32 = 0x0900_3008;

    const FALLBACK_VTABLE: u32 = 0x0128_2100;

    const SERVER_ALLOC: u32 = 0x0900_3003;

    const SERVER_CRITICAL_ALLOC: u32 = 0x0900_3006;

    const SERVER_CRITICAL_FREE: u32 = 0x0900_3007;

    const SERVER_FLAG: u32 = 0x0900_3001;

    const SERVER_FREE: u32 = 0x0900_3004;

    const SERVER_RESIZE: u32 = 0x0900_3005;

    const SERVER_ROUND: u32 = 0x0900_3002;

    const SERVER_VTABLE: u32 = 0x0128_2000;

    const SWITCHES: u32 = 0x0127_0900;

    fn alloc(e: &mut Engine, allocator: u32, size: u32) -> u32 {
        e.call(0x00dd_84c0, &args![allocator, size]).u32()
    }

    fn free_chunk(e: &mut Engine, size: u32) -> u32 {
        let block = e.mem.alloc(size + 0x40);
        e.mem.set_u32(block + 4, size | 1);
        e.mem.set_u32(block + size + 4, 2);
        block
    }

    fn heap(e: &mut Engine) -> (u32, u32) {
        let allocator = e.mem.alloc(0xd0);
        let server = e.mem.alloc(8);
        e.mem.set_u32(server, SERVER_VTABLE);
        e.call(0x00dd_8d40, &args![allocator, server]);
        (allocator, server)
    }

    fn noop(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }

    fn set_switches(e: &mut Engine, flag: u32, resize_ok: u32, alloc_fails: u32) {
        e.mem.set_u32(SWITCHES, flag);
        e.mem.set_u32(SWITCHES + 4, resize_ok);
        e.mem.set_u32(SWITCHES + 8, alloc_fails);
    }

    #[test]
    fn hk_large_block_allocator_alloc_large() {
        Diff::new(entry!(0x00dd_8180, hklargeblockallocator_link::hk_large_block_allocator_alloc_large(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0127_0000, 0x1000);
        e.put_vtable(
            VTABLE,
            &[
                0x00dd_8df0,
                0x00dd_84c0,
                0x00dd_89b0,
                0x00dd_8910,
                0x00dd_8a80,
                0x00dd_8a90,
                0x00dd_8700,
                0x00dd_8750,
            ],
        );
        e.put_vtable(
            SERVER_VTABLE,
            &[
                0,
                SERVER_FLAG,
                SERVER_ROUND,
                SERVER_ALLOC,
                SERVER_FREE,
                SERVER_RESIZE,
                0,
                0,
                0,
                SERVER_CRITICAL_ALLOC,
                SERVER_CRITICAL_FREE,
            ],
        );
        e.put_vtable(FALLBACK_VTABLE, &[0, FALLBACK_ROOM, FALLBACK_GIVE_UP]);
        e.register(SERVER_FLAG, |e, a| {
            let flag = e.mem.u32(SWITCHES);
            e.mem.set_u8(a[1], flag as u8);
            a[1].into_ret()
        });
        e.register(SERVER_ROUND, |_, a| ((a[1] + 0xfff) & !0xfff).into_ret());
        e.register(SERVER_ALLOC, |e, a| {
            if e.mem.u32(SWITCHES + 8) != 0 {
                return 0u32.into_ret();
            }

            let block = e.mem.alloc(a[1] + 0x2_0000);
            e.mem.set_u32(a[2], a[1]);
            block.into_ret()
        });
        e.register(SERVER_FREE, |e, a| {
            e.mem.free(a[1]);
            Ret::default()
        });
        e.register(SERVER_RESIZE, |e, a| {

            let ok = e.mem.u32(SWITCHES + 4);
            e.mem.set_u8(a[1], ok as u8);
            if ok != 0 {
                e.mem.set_u32(a[5], a[4]);
            }
            a[1].into_ret()
        });
        e.register(SERVER_CRITICAL_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(SERVER_CRITICAL_FREE, noop);
        e.register(FALLBACK_ROOM, noop);
        e.register(FALLBACK_GIVE_UP, noop);
        e.register(OPERATOR_DELETE, noop);


        let (allocator, _) = heap(e);
        let x = free_chunk(e, 0x400);
        e.call(0x00dd_8010, &args![allocator, x, 0x400u32]);
args![allocator, 0x300u32+0x10*case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_large_block_allocator_garbage_collect() {
        Diff::new(entry!(
            0x00dd_8790,
            hklargeblockallocator_link::hk_large_block_allocator_garbage_collect(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0127_0000, 0x1000);
            e.put_vtable(
                VTABLE,
                &[
                    0x00dd_8df0,
                    0x00dd_84c0,
                    0x00dd_89b0,
                    0x00dd_8910,
                    0x00dd_8a80,
                    0x00dd_8a90,
                    0x00dd_8700,
                    0x00dd_8750,
                ],
            );
            e.put_vtable(
                SERVER_VTABLE,
                &[
                    0,
                    SERVER_FLAG,
                    SERVER_ROUND,
                    SERVER_ALLOC,
                    SERVER_FREE,
                    SERVER_RESIZE,
                    0,
                    0,
                    0,
                    SERVER_CRITICAL_ALLOC,
                    SERVER_CRITICAL_FREE,
                ],
            );
            e.put_vtable(FALLBACK_VTABLE, &[0, FALLBACK_ROOM, FALLBACK_GIVE_UP]);
            e.register(SERVER_FLAG, |e, a| {
                let flag = e.mem.u32(SWITCHES);
                e.mem.set_u8(a[1], flag as u8);
                a[1].into_ret()
            });
            e.register(SERVER_ROUND, |_, a| ((a[1] + 0xfff) & !0xfff).into_ret());
            e.register(SERVER_ALLOC, |e, a| {
                if e.mem.u32(SWITCHES + 8) != 0 {
                    return 0u32.into_ret();
                }

                let block = e.mem.alloc(a[1] + 0x2_0000);
                e.mem.set_u32(a[2], a[1]);
                block.into_ret()
            });
            e.register(SERVER_FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(SERVER_RESIZE, |e, a| {
                let ok = e.mem.u32(SWITCHES + 4);
                e.mem.set_u8(a[1], ok as u8);
                if ok != 0 {
                    e.mem.set_u32(a[5], a[4]);
                }
                a[1].into_ret()
            });
            e.register(SERVER_CRITICAL_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(SERVER_CRITICAL_FREE, noop);
            e.register(FALLBACK_ROOM, noop);
            e.register(FALLBACK_GIVE_UP, noop);
            e.register(OPERATOR_DELETE, noop);

            let (allocator, _) = heap(e);
            set_switches(e, 0, 0, 0);
            let pointer = alloc(e, allocator, 100);
            let segment = e.mem.u32(allocator + 0xa8);
            let first = e.mem.u32(segment + 0x10);
            let top_size = e.mem.u32(allocator + 0x14);
            e.call(0x00dd_89b0, &args![allocator, pointer]);

            assert_eq!(e.mem.u32(allocator + 0x10), first);
            assert_eq!(e.mem.u32(allocator + 0x14), top_size + 0x100);
            assert_eq!(e.mem.u32(first + 4), (top_size + 0x100) | 1);
            assert_eq!(
                (e.mem.u32(allocator + 0xbc), e.mem.u32(allocator + 0xc0)),
                (0, 0)
            );
            args![allocator].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_large_block_allocator_free() {
        Diff::new(entry!(
            0x00dd_89b0,
            hklargeblockallocator_link::hk_large_block_allocator_free(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0127_0000, 0x1000);
            e.put_vtable(
                VTABLE,
                &[
                    0x00dd_8df0,
                    0x00dd_84c0,
                    0x00dd_89b0,
                    0x00dd_8910,
                    0x00dd_8a80,
                    0x00dd_8a90,
                    0x00dd_8700,
                    0x00dd_8750,
                ],
            );
            e.put_vtable(
                SERVER_VTABLE,
                &[
                    0,
                    SERVER_FLAG,
                    SERVER_ROUND,
                    SERVER_ALLOC,
                    SERVER_FREE,
                    SERVER_RESIZE,
                    0,
                    0,
                    0,
                    SERVER_CRITICAL_ALLOC,
                    SERVER_CRITICAL_FREE,
                ],
            );
            e.put_vtable(FALLBACK_VTABLE, &[0, FALLBACK_ROOM, FALLBACK_GIVE_UP]);
            e.register(SERVER_FLAG, |e, a| {
                let flag = e.mem.u32(SWITCHES);
                e.mem.set_u8(a[1], flag as u8);
                a[1].into_ret()
            });
            e.register(SERVER_ROUND, |_, a| ((a[1] + 0xfff) & !0xfff).into_ret());
            e.register(SERVER_ALLOC, |e, a| {
                if e.mem.u32(SWITCHES + 8) != 0 {
                    return 0u32.into_ret();
                }

                let block = e.mem.alloc(a[1] + 0x2_0000);
                e.mem.set_u32(a[2], a[1]);
                block.into_ret()
            });
            e.register(SERVER_FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(SERVER_RESIZE, |e, a| {
                let ok = e.mem.u32(SWITCHES + 4);
                e.mem.set_u8(a[1], ok as u8);
                if ok != 0 {
                    e.mem.set_u32(a[5], a[4]);
                }
                a[1].into_ret()
            });
            e.register(SERVER_CRITICAL_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(SERVER_CRITICAL_FREE, noop);
            e.register(FALLBACK_ROOM, noop);
            e.register(FALLBACK_GIVE_UP, noop);
            e.register(OPERATOR_DELETE, noop);

            let (allocator, _) = heap(e);
            set_switches(e, 0, 0, 0);
            let pointer = alloc(e, allocator, 100 + case.word(0));
            let segment = e.mem.u32(allocator + 0xa8);
            let _first = e.mem.u32(segment + 0x10);
            let _top_size = e.mem.u32(allocator + 0x14);
            args![allocator, pointer].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkleakdetectallocator_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::kdtree_and_streams::hkleakdetectallocator_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    const EMPTY: u32 = 0xffff_ffff;

    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

    const GET_CALL_STACK: u32 = 0x00da_2b50;

    const GET_CURRENT_PROCESS: u32 = 0x00fd_f110;

    const GET_STACK_TRACE: u32 = 0x00da_2b20;

    const HK_SNPRINTF: u32 = 0x00cb_0f60;

    const INSERT_CALL_STACK: u32 = 0x00da_2bd0;

    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

    const MAP_INSERT: u32 = 0x00d5_f480;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_COPY: u32 = 0x00d2_caa0;

    const MEM_SET: u32 = 0x00d2_cab0;

    const SNAPSHOT_CLEAR: u32 = 0x00dd_6ec0;

    const STRING_MEM_COPY: u32 = 0x00cb_1260;

    const UNKNOWN_NAME: u32 = 0x010d_4e08;

    const WIN_MAIN: u32 = 0x010d_4e00;

    const CHILD_ALLOC: u32 = 0x0900_7001;

    const CHILD_FREE: u32 = 0x0900_7002;

    const CHILD_SIZE: u32 = 0x0900_7004;

    const CHILD_STATS: u32 = 0x0900_7003;

    const CHILD_VTABLE: u32 = 0x0128_6000;

    const COUNT_CELL: u32 = 0x0127_0804;

    const ERROR_FUNCTION: u32 = 0x0900_7007;

    const FIRST_SIZE: u32 = 0x0900_7005;

    const FIRST_VTABLE: u32 = 0x0128_6100;

    const ROUTER_CELL: u32 = 0x0127_0800;

    const SECOND_ALLOC: u32 = 0x0900_7006;

    const SECOND_VTABLE: u32 = 0x0128_6200;

    type Texts = Rc<RefCell<Vec<(String, u32)>>>;

    fn allocator(e: &mut Engine, with_tracer: bool) -> (u32, u32) {
        let object = e.mem.alloc(0x50);
        let child = e.mem.alloc(8);
        e.mem.set_u32(child, CHILD_VTABLE);
        let map = new_map(e);
        if with_tracer {
            e.mem.set_u32(object + 4, 0x1234);
        }
        e.mem.set_u32(object + 0x30, child);
        e.mem.set_u32(object + 0x34, 0x5678);
        e.mem.set_u32(object + 0x38, ERROR_FUNCTION);
        e.mem.set_u32(object + 0x3c, 0x9abc);
        e.mem.set_u32(object + 0x40, map);
        (object, map)
    }

    fn noop(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }

    fn put_entry(e: &mut Engine, map: u32, key: u32, entry: u32, size: u32, flag: u32) {
        let slots = e.mem.u32(map);
        let mask = e.mem.u32(map + 8);
        let mut slot = (key >> 4).wrapping_mul(0x9e37_79b1) & mask;
        while e.mem.u32(slots + 16 * slot) != EMPTY {
            slot = (slot + 1) & mask;
        }
        let at = slots + 16 * slot;
        e.mem.set_u32(at, key);
        e.mem.set_u32(at + 4, entry);
        e.mem.set_u32(at + 8, size);
        e.mem.set_u32(at + 0xc, flag);
        let count = e.mem.u32(map + 4);
        e.mem.set_u32(map + 4, count + 1);
    }

    fn new_map(e: &mut Engine) -> u32 {
        let map = e.mem.alloc(0xc);
        let slots = e.mem.alloc(8 * 16);
        for slot in 0..8 {
            e.mem.set_u32(slots + 16 * slot, EMPTY);
        }
        e.mem.set_u32(map, slots);
        e.mem.set_u32(map + 8, 7);
        map
    }

    #[test]
    fn hk_leak_detect_allocator_get_memory_snapshot() {
        Diff::new(entry!(0x00d5_ef20, hkleakdetectallocator_link::hk_leak_detect_allocator_get_memory_snapshot(Ptr, Ptr) -> u32)).goes_by_address(&[0x00c8_5750,0x00d2_cab0,0x00da_2b50]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0127_0000, 0x1000);
        e.map(0x0126_9000, 0x1000);
        e.map(0x010d_1000, 0x1000);
        e.map(0x010d_4000, 0x2000);
        e.mem.set_cstr(WIN_MAIN, b"WinMain");
        e.mem.set_cstr(UNKNOWN_NAME, b"(unknown)");
        e.put_vtable(
            CHILD_VTABLE,
            &[
                0,
                CHILD_ALLOC,
                CHILD_FREE,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                CHILD_STATS,
                CHILD_SIZE,
            ],
        );
        e.put_vtable(FIRST_VTABLE, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, FIRST_SIZE]);
        e.put_vtable(SECOND_VTABLE, &[0, SECOND_ALLOC]);
        let first = e.mem.alloc(8);
        e.mem.set_u32(first, FIRST_VTABLE);
        let second = e.mem.alloc(8);
        e.mem.set_u32(second, SECOND_VTABLE);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, first);
        e.mem.set_u32(router + 0x14, second);
        e.mem.set_u32(ROUTER_CELL, router);
        e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
        e.register(CHILD_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(CHILD_FREE, |e, a| {
            e.mem.free(a[1]);
            Ret::default()
        });
        e.register(CHILD_STATS, |_, _| 0x5151u32.into_ret());
        e.register(CHILD_SIZE, |_, a| (a[2] + 0x10).into_ret());
        e.register(FIRST_SIZE, noop);
        e.register(SECOND_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
        for address in [
            ENTER_CRITICAL_SECTION,
            LEAVE_CRITICAL_SECTION,
            SNAPSHOT_CLEAR,
            HK_SNPRINTF,
        ] {
            e.register(address, noop);
        }
        e.register(GET_CURRENT_PROCESS, |_, _| 0x4242u32.into_ret());
        e.register(MEM_SET, |e, a| {
            let bytes = vec![a[1] as u8; a[2] as usize];
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
        for address in [MEM_COPY, STRING_MEM_COPY] {
            e.register(address, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });
        }
        e.register(GET_STACK_TRACE, |e, a| {

            for (i, word) in [0x31u32, 0x32, 0x33].into_iter().enumerate() {
                e.mem.set_u32(a[1] + 4 * i as u32, word);
            }
            3u32.into_ret()
        });
        e.register(INSERT_CALL_STACK, |_, _| 0x77u32.into_ret());
        e.register(GET_CALL_STACK, |e, a| {

            let count = e.mem.u32(COUNT_CELL).min(a[3]);
            for i in 0..count {
                e.mem.set_u32(a[2] + 4 * i, 0xa1 + i);
            }
            count.into_ret()
        });
        e.register(MAP_INSERT, |e, a| {

            put_entry(e, a[0], a[2], a[3], a[4], a[5]);
            Ret::default()
        });
        let texts: Texts = Rc::default();
        let log = Rc::clone(&texts);
        e.register_double(ERROR_FUNCTION, move |e, a| {
            let text = String::from_utf8_lossy(&e.mem.cstr(a[0])).into_owned();
            log.borrow_mut().push((text, a[1]));
            Ret::default()
        });

        let _ = texts;
        let (object, map) = allocator(e, true);
        e.mem.set_u32(COUNT_CELL, 2);
        for (key, size) in [(0x1000u32, 0x10u32), (0x2000, 0x20), (0x3000, 0x30)] {
            put_entry(e, map, key, 0x70 + (key >> 12), size, 0);
        }
        let out = e.mem.alloc(0x20); e.mem.set_u32(out,case.word(0));
args![object, out].to_vec()
}).goes_by_address(&[0x00dd_6ec0, 0x00cb_1260])
.run().assert_same();
    }
}
mod hkistream_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::kdtree_and_streams::hkistream_object;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEMORY_STREAM_READER_CONSTRUCTOR: u32 = 0x00e0_5b40;

    const STREAM_READER_CONSTRUCTOR: u32 = 0x00d4_66e0;

    fn router_with_allocator(e: &mut Engine, block: u32) {
        e.put_vtable(0x4400_4200, &[0, ALLOCATOR_SLOT_TARGET]);
        e.register_double(ALLOCATOR_SLOT_TARGET, move |_, _| Ret {
            eax: block,
            ..Ret::default()
        });
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x4400_4200);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.mem.set_u32(router + 0xc, 0x7777);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
    }

    const ALLOCATOR_SLOT_TARGET: u32 = 0x4400_4001;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const READ_CHARACTER: u32 = 0x00cb_1550;

    const SKIP_WHITESPACE: u32 = 0x00dc_c1b0;

    const STRING_BUFFER_RESET: u32 = 0x00d6_1cc0;

    const READER_SLOT_MARK: u32 = 0x4400_4002;

    const READER_SLOT_RESET: u32 = 0x4400_4003;

    const READER_VTABLE: u32 = 0x4400_4100;

    #[test]
    fn hk_istream_hk_istream() {
        Diff::new(
            entry!(0x00dc_c6a0, hkistream_object::hk_istream_hk_istream(Ptr, u32, u32) -> Ptr),
        )
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let block = e.mem.alloc(0x40);
            router_with_allocator(e, block);
            e.register(MEMORY_STREAM_READER_CONSTRUCTOR, |_, a| Ret {
                eax: a[0],
                ..Ret::default()
            });
            e.register(STREAM_READER_CONSTRUCTOR, |_, a| Ret {
                eax: a[0],
                ..Ret::default()
            });
            let this = e.mem.alloc(0x20);

            args![this, 0x5000u32, 0x30u32 + 4 * case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn a_word_is_read_up_to_whitespace_and_terminated() {
        Diff::new(entry!(0x00dc_c8e0, hkistream_object::a_word_is_read_up_to_whitespace_and_terminated(Ptr, u32) -> Ptr))

            .goes_by_address(&[0x00d6_1cc0,0x00cb_1550,0x00c8_5750,0x00c9_0940,0x00dc_c1b0])
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                use std::cell::RefCell;


                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let block = e.mem.alloc(0x40);
                router_with_allocator(e, block);
                e.register(STRING_BUFFER_RESET, |e, a| {
                    e.mem.set_u32(a[0] + 4, 1);
                    let data = e.mem.u32(a[0]);
                    e.mem.set_u8(data, 0);
                    Ret::default()
                });
                e.register(SKIP_WHITESPACE, |_, _| Ret::default());
                e.register(ARRAY_RESERVE_MORE, |e, a| {
                    let data = e.mem.alloc(8);
                    let old = e.mem.u32(a[1]);
                    for i in 0..e.mem.u32(a[1] + 4) {
                        let byte = e.mem.u8(old + i);
                        e.mem.set_u8(data + i, byte);
                    }
                    e.mem.set_u32(a[1], data);
                    e.mem.set_u32(a[1] + 8, 8);
                    Ret::default()
                });
                let script = std::rc::Rc::new(RefCell::new(std::collections::VecDeque::from([
                    i32::from(b'a'),
                    i32::from(b'b'),
                    0x20,
                ])));
                let source = std::rc::Rc::clone(&script);
                e.register_double(READ_CHARACTER, move |_, _| Ret {
                    eax: source.borrow_mut().pop_front().unwrap_or(-1) as u32,
                    ..Ret::default()
                });
                e.register(READER_SLOT_MARK, |_, _| Ret::default());
                e.register(READER_SLOT_RESET, |_, _| Ret::default());
                e.put_vtable(
                    READER_VTABLE,
                    &[0, 0, 0, 0, 0, 0, 0, READER_SLOT_MARK, READER_SLOT_RESET],
                );
                let reader = e.mem.alloc(8);
                e.mem.set_u32(reader, READER_VTABLE);
                let this = e.mem.alloc(0x20);
                e.mem.set_u32(this + 8, reader);

                let array = e.mem.alloc(0x10);
                let data = e.mem.alloc(2);
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 8, 2-case.word(0));

                args![this, array].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkistream_patching {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::kdtree_and_streams::hkistream_patching;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEMORY_STREAM_READER_CONSTRUCTOR: u32 = 0x00e0_5b40;

    const STREAM_READER_CONSTRUCTOR: u32 = 0x00d4_66e0;

    const ALLOCATOR_SLOT_TARGET: u32 = 0x4400_4001;

    fn router_with_allocator(e: &mut Engine, block: u32) {
        e.put_vtable(0x4400_4200, &[0, ALLOCATOR_SLOT_TARGET]);
        e.register_double(ALLOCATOR_SLOT_TARGET, move |_, _| Ret {
            eax: block,
            ..Ret::default()
        });
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, 0x4400_4200);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.mem.set_u32(router + 0xc, 0x7777);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
    }

    #[test]
    fn the_constructors_build_their_readers() {
        Diff::new(entry!(0x00dc_c6f0, hkistream_patching::the_constructors_build_their_readers(Ptr, u32) -> Ptr)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let block = e.mem.alloc(0x40);
        router_with_allocator(e, block);
        e.register(MEMORY_STREAM_READER_CONSTRUCTOR, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        e.register(STREAM_READER_CONSTRUCTOR, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let _this = e.mem.alloc(0x20);







        let other = e.mem.alloc(0x20);

args![other, 0x6000u32+4*case.word(0)].to_vec()
}).run().assert_same();
    }
}
mod hklocalframe_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::kdtree_and_streams::hklocalframe_sdk;
    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const SET_TRANSFORMED_INVERSE_POS: u32 = 0x00c7_f690;

    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;

    const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;

    const ALLOCATOR_VTABLE: u32 = 0x0128_4000;

    const COLLECT: u32 = 0x0900_5006;

    const COLLECTOR_VTABLE: u32 = 0x0128_4200;

    const FRAME_VTABLE: u32 = 0x0128_4100;

    const FREE_BUFFER: u32 = 0x0900_5001;

    const GET_LOCAL_POSITION: u32 = 0x0900_5003;

    const GET_LOCAL_TRANSFORM: u32 = 0x0900_5002;

    const GET_NEARBY_FRAMES: u32 = 0x0900_5004;

    const GET_PARENT: u32 = 0x0900_5005;

    const ROUTER_CELL: u32 = 0x0127_0800;

    fn frame(e: &mut Engine, id: u32, parent: u32) -> u32 {
        let frame = e.mem.alloc(0x100);
        e.mem.set_u32(frame, FRAME_VTABLE);
        e.mem.set_u32(frame + 0x80, parent);
        e.mem.set_u32(frame + 0x84, id);
        frame
    }

    fn noop(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }

    #[test]
    fn the_world_position_applies_each_ancestors_transform() {
        Diff::new(entry!(
            0x00df_6710,
            hklocalframe_sdk::the_world_position_applies_each_ancestors_transform(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c7_f640])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0127_0000, 0x1000);
            e.put_vtable(ALLOCATOR_VTABLE, &[0, 0, 0, 0, FREE_BUFFER]);
            let allocator = e.mem.alloc(8);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(ROUTER_CELL, router);
            e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
            e.register(FREE_BUFFER, noop);

            e.put_vtable(
                FRAME_VTABLE,
                &[
                    0,
                    0,
                    0,
                    GET_LOCAL_TRANSFORM,
                    0,
                    GET_LOCAL_POSITION,
                    GET_NEARBY_FRAMES,
                    0,
                    GET_PARENT,
                ],
            );
            e.register(GET_LOCAL_TRANSFORM, |e, a| {
                let id = e.mem.u32(a[0] + 0x84);
                e.mem.set_u32(a[1], id);
                for (lane, value) in [id, 1, 2, 3].into_iter().enumerate() {
                    e.mem.set_u32(a[1] + 0x30 + 4 * lane as u32, value);
                }
                Ret::default()
            });
            e.register(GET_LOCAL_POSITION, |e, a| {
                let id = e.mem.u32(a[0] + 0x84);
                e.mem.set_u32(a[1], id);
                Ret::default()
            });
            e.register(GET_NEARBY_FRAMES, noop);
            e.register(GET_PARENT, |e, a| e.mem.u32(a[0] + 0x80).into_ret());
            e.put_vtable(COLLECTOR_VTABLE, &[0, 0, 0, COLLECT]);
            e.register(COLLECT, noop);
            for address in [
                ADD_REFERENCE,
                REMOVE_REFERENCE,
                STRING_PTR_DESTRUCT,
                SET_TRANSFORMED_INVERSE_POS,
            ] {
                e.register(address, noop);
            }

            e.register(SET_TRANSFORMED_POS, |e, a| {
                let value = e.mem.u32(a[2]) + 10 * e.mem.u32(a[1]);
                e.mem.set_u32(a[0], value);
                Ret::default()
            });
            let grandparent = frame(e, 3, 0);
            let parent = frame(e, 2, grandparent);
            let child = frame(e, 1 + case.word(0), parent);
            let position = e.mem.alloc(0x10);
            args![child, position].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkinspectprocess_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::kdtree_and_streams::hkinspectprocess_service;
    use std::cell::RefCell;
    use std::rc::Rc;
    const INIT_BYTES: u32 = 0x011b_7b88;

    const WRITE_BYTE: u32 = 0x00d6_05d0;

    const WRITE_RAW: u32 = 0x00d6_07b0;

    const WRITE_U32: u32 = 0x00d6_0960;

    const WRITE_U64: u32 = 0x00d6_09a0;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn process(e: &mut Engine, registry: u32) -> u32 {
        let process = e.mem.alloc(0x60);
        let context = e.mem.alloc(0x60);
        e.mem.set_u32(context + 0x4c, registry);
        e.mem.set_u32(process + 0x14, ARCHIVE);
        e.mem.set_u32(process + 0x2c, context);
        process
    }

    const ARCHIVE: u32 = 0x4400_6000;

    const ADD_LISTENER: u32 = 0x00cd_13c0;

    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const LISTENER_CALLBACK: u32 = 0x00dd_b5d0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const NOT_OWNED: u32 = 0x8000_0000;

    const PROCESS_VTABLE: u32 = 0x010d_7e0c;

    const PROCESS_VTABLE_AT_8: u32 = 0x010d_7dec;

    const REMOVE_LISTENER: u32 = 0x00cd_1140;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    fn calls(log: &Log, address: u32) -> Vec<Vec<u32>> {
        log.borrow()
            .iter()
            .filter(|c| c.0 == address)
            .map(|c| c.1.clone())
            .collect()
    }

    fn memory(e: &mut Engine) -> Frees {
        let frees: Frees = Rc::default();
        e.put_vtable(ALLOCATOR_VTABLE, &[0, 0, 0, ALLOC_TARGET, FREE_TARGET]);
        let sink = Rc::clone(&frees);
        e.register_double(FREE_TARGET, move |_, a| {
            sink.borrow_mut().push(a[1..].to_vec());
            Ret::default()
        });
        e.register(ALLOC_TARGET, |e, a| Ret {
            eax: e.mem.alloc(e.mem.u32(a[1])),
            ..Ret::default()
        });
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ARRAY_RESERVE_MORE, |e, a| {
            let data = e.mem.alloc(8 * 8);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, 8);
            Ret::default()
        });
        frees
    }

    const ALLOCATOR_VTABLE: u32 = 0x4400_6100;

    const ALLOC_TARGET: u32 = 0x4400_6002;

    const FREE_TARGET: u32 = 0x4400_6001;

    type Frees = Rc<RefCell<Vec<Vec<u32>>>>;

    const SERIALIZE_WRITE_OBJECT: u32 = 0x00e0_bd40;

    const STREAM_WRITER_CONSTRUCTOR: u32 = 0x00cc_06f0;

    const STREAM_WRITER_DESTRUCTOR: u32 = 0x00cc_0780;

    const STRUCTURE_LAYOUT_CONSTRUCTOR: u32 = 0x00dc_1680;

    #[test]
    fn hk_inspect_process_init() {
        Diff::new(entry!(
            0x00dd_b3a0,
            hkinspectprocess_service::hk_inspect_process_init(Ptr)
        ))
        .goes_by_address(&[0x00dd_b310])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let log: Log = Rc::default();
            for address in [WRITE_U32, WRITE_BYTE, WRITE_U64, WRITE_RAW] {
                let sink = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    sink.borrow_mut().push((address, a.to_vec()));
                    Ret::default()
                });
            }
            e.map(0x011b_7000, 0x1000);
            for (offset, byte) in [1u8, 2, 3, 4].into_iter().enumerate() {
                e.mem.set_u8(INIT_BYTES + offset as u32, byte);
            }
            let process = process(e, 0);
            let sub_object = process + 8;

            let context = e.mem.u32(sub_object + 0x24);
            let entries = e.mem.alloc(0x18);
            for (i, value) in [0x10u32, 0x11, 0x12, 0x20, 0x21, 0x22]
                .into_iter()
                .enumerate()
            {
                e.mem.set_u32(entries + 4 * i as u32, value);
            }
            e.mem.set_u32(context + 0x28, entries);
            e.mem.set_u32(context + 0x2c, 2 - case.word(0));
            args![sub_object].to_vec()
        })
        .goes_by_address(&[0x00d6_0960, 0x00d6_05d0, 0x00d6_09a0])
        .run()
        .assert_same();
    }

    #[test]
    fn the_constructor_registers_with_the_context_and_the_destructor_undoes_it() {
        Diff::new(entry!(0x00dd_b670, hkinspectprocess_service::the_constructor_registers_with_the_context_and_the_destructor_undoes_it(Ptr))).goes_by_address(&[0x00dd_b550,0x00cd_1140,0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        let log: Log = Rc::default();
        for address in [WRITE_U32, WRITE_BYTE, WRITE_U64, WRITE_RAW] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }

        let _frees = memory(e);
        e.register_double(ADD_REFERENCE, {
            let sink = Rc::clone(&log);
            move |_, a| {
                sink.borrow_mut().push((ADD_REFERENCE, a.to_vec()));
                Ret::default()
            }
        });
        for address in [ADD_LISTENER, REMOVE_LISTENER, REMOVE_REFERENCE] {
            let sink = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }

        let context = e.mem.alloc(0x60);
        let holder = e.mem.alloc(8);
        e.mem.set_u32(holder + 4, context);
        let data = e.mem.alloc(4);
        e.mem.set_u32(data, holder);
        let contexts = e.mem.alloc(12);
        e.mem.set_u32(contexts, data);
        e.mem.set_u32(contexts + 4, 1);
        let process = e.mem.alloc(0x60);
        e.mem.write(process, &[0xcd; 0x60]);
        assert_eq!(
            e.call(0x00dd_b600, &args![process, contexts]).u32(),
            process
        );
        assert_eq!(e.mem.u16(process + 6), 1);
        assert_eq!(e.mem.u8(process + 0xc), 1);
        assert_eq!(e.mem.u32(process), PROCESS_VTABLE);
        assert_eq!(e.mem.u32(process + 8), PROCESS_VTABLE_AT_8);
        assert_eq!(e.mem.u32(process + 0x2c), context);
        assert_eq!(
            (
                e.mem.u32(process + 0x20),
                e.mem.u32(process + 0x24),
                e.mem.u32(process + 0x28)
            ),
            (0, 0, NOT_OWNED)
        );
        assert_eq!(calls(&log, ADD_REFERENCE), vec![vec![context]]);
        assert_eq!(
            calls(&log, ADD_LISTENER),
            vec![vec![context, LISTENER_CALLBACK, process]]
        );

        e.mem.set_u32(contexts + 4, 0);
        let other = e.mem.alloc(0x60);
        e.call(0x00dd_b600, &args![other, contexts]);
        assert_eq!(e.mem.u32(other + 0x2c), 0);
        assert_eq!(calls(&log, ADD_REFERENCE).len(), 1);

        e.mem.set_u32(process + 0x14, ARCHIVE);
        let entries = e.mem.alloc(0x18);
        for (i, value) in [0x10u32, 0, 0, 0x20, 0, 0].into_iter().enumerate() {
            e.mem.set_u32(entries + 4 * i as u32, value);
        }
        e.mem.set_u32(context + 0x28, entries);
        e.mem.set_u32(context + 0x2c, 2);
        let top = e.mem.alloc(0x20);
        e.mem.set_u32(process + 0x20, top);
        e.mem.set_u32(process + 0x24, 0);
        e.mem.set_u32(process + 0x28, 4-case.word(0));
        log.borrow_mut().clear();
args![process].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_inspect_process_step() {
        Diff::new(entry!(
            0x00dd_ba20,
            hkinspectprocess_service::hk_inspect_process_step(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00dd_b770])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let log: Log = Rc::default();
            for address in [WRITE_U32, WRITE_BYTE, WRITE_U64, WRITE_RAW] {
                let sink = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    sink.borrow_mut().push((address, a.to_vec()));
                    Ret::default()
                });
            }
            let _ = log;
            memory(e);
            e.register(STRUCTURE_LAYOUT_CONSTRUCTOR, |_, _| Ret::default());
            e.register(STREAM_WRITER_CONSTRUCTOR, |_, _| Ret::default());
            e.register(STREAM_WRITER_DESTRUCTOR, |_, _| Ret::default());
            let seen: Log = Rc::default();
            let sink = Rc::clone(&seen);
            e.register_double(SERIALIZE_WRITE_OBJECT, move |_, a| {
                sink.borrow_mut().push((0, a.to_vec()));
                Ret::default()
            });
            let process = process(e, 0);
            let sub_object = process + 8;
            let entries = e.mem.alloc(0x10);
            for (i, value) in [0x10u32, 0x11, 0x20, 0x21].into_iter().enumerate() {
                e.mem.set_u32(entries + 4 * i as u32, value);
            }
            e.mem.set_u32(sub_object + 0x18, entries);
            e.mem.set_u32(sub_object + 0x1c, 2 - case.word(0));
            args![sub_object, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkkdtree_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::kdtree_and_streams::hkkdtree_service;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const LARGEST_FLOAT: u32 = 0x0104_da48;

    const LOWEST_FLOAT: u32 = 0x0104_e148;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const NOT_OWNED: u32 = 0x8000_0000;

    fn cinfo(e: &mut Engine, count: u32, divisor: u8, extra: u8) -> u32 {
        let cinfo = e.mem.alloc(0x30);
        e.mem.set_u32(cinfo, count);
        e.mem.set_u8(cinfo + 4, divisor);
        e.mem.set_u8(cinfo + 5, extra);
        for lane in 0..4 {
            e.mem.set_u32(cinfo + 0x10 + 4 * lane, 0x100 + lane);
            e.mem.set_u32(cinfo + 0x20 + 4 * lane, 0x200 + lane);
        }
        cinfo
    }

    fn memory(e: &mut Engine) -> (Calls, Calls) {
        let frees: Calls = Rc::default();
        let reserves: Calls = Rc::default();
        e.put_vtable(ALLOCATOR_VTABLE, &[0, 0, 0, 0, FREE_TARGET]);
        let sink = Rc::clone(&frees);
        e.register_double(FREE_TARGET, move |_, a| {
            sink.borrow_mut().push(a[1..].to_vec());
            Ret::default()
        });
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let sink = Rc::clone(&reserves);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            sink.borrow_mut().push(a.to_vec());
            let data = e.mem.alloc(a[2] * a[3]);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        (frees, reserves)
    }

    const ALLOCATOR_VTABLE: u32 = 0x4400_5100;

    type Calls = Rc<RefCell<Vec<Vec<u32>>>>;

    const FREE_TARGET: u32 = 0x4400_5001;

    #[test]
    fn hk_kd_tree_reset() {
        Diff::new(entry!(
            0x00d9_78d0,
            hkkdtree_service::hk_kd_tree_reset(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00d9_7770, 0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0104_d000, 0x2000);
            e.mem.set_u32(LARGEST_FLOAT, 0x7f7f_ffee);
            e.mem.set_u32(LOWEST_FLOAT, 0xff7f_ffee);

            let (_, _reserves) = memory(e);
            let tree = e.mem.alloc(0x50);
            e.mem.set_u32(tree + 8, NOT_OWNED);
            e.mem.set_u32(tree + 0x24, NOT_OWNED);
            let info = cinfo(e, 8, 2 - case.word(0) as u8, 1);
            args![tree, info].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hklargeblockallocator_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::kdtree_and_streams::hklargeblockallocator_service;
    use engine_typed::havok::HAVOK;
    const OPERATOR_DELETE: u32 = 0x0040_1030;

    const VTABLE: u32 = 0x010d_7c34;

    const FALLBACK_GIVE_UP: u32 = 0x0900_3009;

    const FALLBACK_ROOM: u32 = 0x0900_3008;

    const FALLBACK_VTABLE: u32 = 0x0128_2100;

    const SERVER_ALLOC: u32 = 0x0900_3003;

    const SERVER_CRITICAL_ALLOC: u32 = 0x0900_3006;

    const SERVER_CRITICAL_FREE: u32 = 0x0900_3007;

    const SERVER_FLAG: u32 = 0x0900_3001;

    const SERVER_FREE: u32 = 0x0900_3004;

    const SERVER_RESIZE: u32 = 0x0900_3005;

    const SERVER_ROUND: u32 = 0x0900_3002;

    const SERVER_VTABLE: u32 = 0x0128_2000;

    const SWITCHES: u32 = 0x0127_0900;

    fn heap(e: &mut Engine) -> (u32, u32) {
        let allocator = e.mem.alloc(0xd0);
        let server = e.mem.alloc(8);
        e.mem.set_u32(server, SERVER_VTABLE);
        e.call(0x00dd_8d40, &args![allocator, server]);
        (allocator, server)
    }

    fn noop(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }

    fn two_segments(e: &mut Engine, allocator: u32) -> (u32, u32) {
        let (first, second) = (e.mem.alloc(0x40), e.mem.alloc(0x40));
        let sentinel = allocator + 0xa4;
        e.mem.set_u32(first + 0xc, 0x1000);
        e.mem.set_u32(second + 0xc, 0x2000);
        e.mem.set_u32(sentinel + 4, first);
        e.mem.set_u32(first, sentinel);
        e.mem.set_u32(first + 4, second);
        e.mem.set_u32(second, first);
        e.mem.set_u32(second + 4, sentinel);
        e.mem.set_u32(sentinel, second);
        (first, second)
    }

    fn free_chunk(e: &mut Engine, size: u32) -> u32 {
        let block = e.mem.alloc(size + 0x40);
        e.mem.set_u32(block + 4, size | 1);
        e.mem.set_u32(block + size + 4, 2);
        block
    }

    #[test]
    fn gives_the_segments_back_and_resets_the_state() {
        Diff::new(entry!(
            0x00dd_7fc0,
            hklargeblockallocator_service::gives_the_segments_back_and_resets_the_state(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0127_0000, 0x1000);
            e.put_vtable(
                VTABLE,
                &[
                    0x00dd_8df0,
                    0x00dd_84c0,
                    0x00dd_89b0,
                    0x00dd_8910,
                    0x00dd_8a80,
                    0x00dd_8a90,
                    0x00dd_8700,
                    0x00dd_8750,
                ],
            );
            e.put_vtable(
                SERVER_VTABLE,
                &[
                    0,
                    SERVER_FLAG,
                    SERVER_ROUND,
                    SERVER_ALLOC,
                    SERVER_FREE,
                    SERVER_RESIZE,
                    0,
                    0,
                    0,
                    SERVER_CRITICAL_ALLOC,
                    SERVER_CRITICAL_FREE,
                ],
            );
            e.put_vtable(FALLBACK_VTABLE, &[0, FALLBACK_ROOM, FALLBACK_GIVE_UP]);
            e.register(SERVER_FLAG, |e, a| {
                let flag = e.mem.u32(SWITCHES);
                e.mem.set_u8(a[1], flag as u8);
                a[1].into_ret()
            });
            e.register(SERVER_ROUND, |_, a| ((a[1] + 0xfff) & !0xfff).into_ret());
            e.register(SERVER_ALLOC, |e, a| {
                if e.mem.u32(SWITCHES + 8) != 0 {
                    return 0u32.into_ret();
                }

                let block = e.mem.alloc(a[1] + 0x2_0000);
                e.mem.set_u32(a[2], a[1]);
                block.into_ret()
            });
            e.register(SERVER_FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(SERVER_RESIZE, |e, a| {
                let ok = e.mem.u32(SWITCHES + 4);
                e.mem.set_u8(a[1], ok as u8);
                if ok != 0 {
                    e.mem.set_u32(a[5], a[4]);
                }
                a[1].into_ret()
            });
            e.register(SERVER_CRITICAL_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(SERVER_CRITICAL_FREE, noop);
            e.register(FALLBACK_ROOM, noop);
            e.register(FALLBACK_GIVE_UP, noop);
            e.register(OPERATOR_DELETE, noop);

            let (allocator, _) = heap(e);
            let (_, _second) = two_segments(e, allocator);
            e.mem.set_u32(allocator + 0xbc, 77 + case.word(0));
            args![allocator].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_large_block_allocator_insert_large_chunk() {
        Diff::new(entry!(
            0x00dd_8010,
            hklargeblockallocator_service::hk_large_block_allocator_insert_large_chunk(
                Ptr, Ptr, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0127_0000, 0x1000);
            e.put_vtable(
                VTABLE,
                &[
                    0x00dd_8df0,
                    0x00dd_84c0,
                    0x00dd_89b0,
                    0x00dd_8910,
                    0x00dd_8a80,
                    0x00dd_8a90,
                    0x00dd_8700,
                    0x00dd_8750,
                ],
            );
            e.put_vtable(
                SERVER_VTABLE,
                &[
                    0,
                    SERVER_FLAG,
                    SERVER_ROUND,
                    SERVER_ALLOC,
                    SERVER_FREE,
                    SERVER_RESIZE,
                    0,
                    0,
                    0,
                    SERVER_CRITICAL_ALLOC,
                    SERVER_CRITICAL_FREE,
                ],
            );
            e.put_vtable(FALLBACK_VTABLE, &[0, FALLBACK_ROOM, FALLBACK_GIVE_UP]);
            e.register(SERVER_FLAG, |e, a| {
                let flag = e.mem.u32(SWITCHES);
                e.mem.set_u8(a[1], flag as u8);
                a[1].into_ret()
            });
            e.register(SERVER_ROUND, |_, a| ((a[1] + 0xfff) & !0xfff).into_ret());
            e.register(SERVER_ALLOC, |e, a| {
                if e.mem.u32(SWITCHES + 8) != 0 {
                    return 0u32.into_ret();
                }

                let block = e.mem.alloc(a[1] + 0x2_0000);
                e.mem.set_u32(a[2], a[1]);
                block.into_ret()
            });
            e.register(SERVER_FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(SERVER_RESIZE, |e, a| {
                let ok = e.mem.u32(SWITCHES + 4);
                e.mem.set_u8(a[1], ok as u8);
                if ok != 0 {
                    e.mem.set_u32(a[5], a[4]);
                }
                a[1].into_ret()
            });
            e.register(SERVER_CRITICAL_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(SERVER_CRITICAL_FREE, noop);
            e.register(FALLBACK_ROOM, noop);
            e.register(FALLBACK_GIVE_UP, noop);
            e.register(OPERATOR_DELETE, noop);

            let (allocator, _) = heap(e);
            let _bin2 = allocator + 0x18 + 2 * 4;
            let a = free_chunk(e, 0x200);
            let _b = free_chunk(e, 0x200);
            let _c = free_chunk(e, 0x280);
            let _d = free_chunk(e, 0x300);
            args![allocator, a, 0x200u32 + 0x10 * case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkleakdetectallocator_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::kdtree_and_streams::hkleakdetectallocator_service;
    use std::cell::RefCell;
    use std::rc::Rc;
    const EMPTY: u32 = 0xffff_ffff;

    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

    const GET_CALL_STACK: u32 = 0x00da_2b50;

    const GET_CURRENT_PROCESS: u32 = 0x00fd_f110;

    const GET_STACK_TRACE: u32 = 0x00da_2b20;

    const HK_SNPRINTF: u32 = 0x00cb_0f60;

    const INSERT_CALL_STACK: u32 = 0x00da_2bd0;

    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

    const MAP_INSERT: u32 = 0x00d5_f480;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_COPY: u32 = 0x00d2_caa0;

    const MEM_SET: u32 = 0x00d2_cab0;

    const SNAPSHOT_CLEAR: u32 = 0x00dd_6ec0;

    const STRING_MEM_COPY: u32 = 0x00cb_1260;

    const UNKNOWN_NAME: u32 = 0x010d_4e08;

    const WIN_MAIN: u32 = 0x010d_4e00;

    const CHILD_ALLOC: u32 = 0x0900_7001;

    const CHILD_FREE: u32 = 0x0900_7002;

    const CHILD_SIZE: u32 = 0x0900_7004;

    const CHILD_STATS: u32 = 0x0900_7003;

    const CHILD_VTABLE: u32 = 0x0128_6000;

    const COUNT_CELL: u32 = 0x0127_0804;

    const ERROR_FUNCTION: u32 = 0x0900_7007;

    const FIRST_SIZE: u32 = 0x0900_7005;

    const FIRST_VTABLE: u32 = 0x0128_6100;

    const ROUTER_CELL: u32 = 0x0127_0800;

    const SECOND_ALLOC: u32 = 0x0900_7006;

    const SECOND_VTABLE: u32 = 0x0128_6200;

    type Texts = Rc<RefCell<Vec<(String, u32)>>>;

    fn allocator(e: &mut Engine, with_tracer: bool) -> (u32, u32) {
        let object = e.mem.alloc(0x50);
        let child = e.mem.alloc(8);
        e.mem.set_u32(child, CHILD_VTABLE);
        let map = new_map(e);
        if with_tracer {
            e.mem.set_u32(object + 4, 0x1234);
        }
        e.mem.set_u32(object + 0x30, child);
        e.mem.set_u32(object + 0x34, 0x5678);
        e.mem.set_u32(object + 0x38, ERROR_FUNCTION);
        e.mem.set_u32(object + 0x3c, 0x9abc);
        e.mem.set_u32(object + 0x40, map);
        (object, map)
    }

    fn noop(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }

    fn put_entry(e: &mut Engine, map: u32, key: u32, entry: u32, size: u32, flag: u32) {
        let slots = e.mem.u32(map);
        let mask = e.mem.u32(map + 8);
        let mut slot = (key >> 4).wrapping_mul(0x9e37_79b1) & mask;
        while e.mem.u32(slots + 16 * slot) != EMPTY {
            slot = (slot + 1) & mask;
        }
        let at = slots + 16 * slot;
        e.mem.set_u32(at, key);
        e.mem.set_u32(at + 4, entry);
        e.mem.set_u32(at + 8, size);
        e.mem.set_u32(at + 0xc, flag);
        let count = e.mem.u32(map + 4);
        e.mem.set_u32(map + 4, count + 1);
    }

    fn new_map(e: &mut Engine) -> u32 {
        let map = e.mem.alloc(0xc);
        let slots = e.mem.alloc(8 * 16);
        for slot in 0..8 {
            e.mem.set_u32(slots + 16 * slot, EMPTY);
        }
        e.mem.set_u32(map, slots);
        e.mem.set_u32(map + 8, 7);
        map
    }

    #[test]
    fn hk_leak_detect_allocator_danger() {
        Diff::new(entry!(
            0x00d5_edc0,
            hkleakdetectallocator_service::hk_leak_detect_allocator_danger(Ptr, u32, u32, Ptr)
        ))
        .goes_by_address(&[0x00da_2b50, 0x00da_2990])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0127_0000, 0x1000);
            e.map(0x0126_9000, 0x1000);
            e.map(0x010d_1000, 0x1000);
            e.map(0x010d_4000, 0x2000);
            e.mem.set_cstr(WIN_MAIN, b"WinMain");
            e.mem.set_cstr(UNKNOWN_NAME, b"(unknown)");
            e.put_vtable(
                CHILD_VTABLE,
                &[
                    0,
                    CHILD_ALLOC,
                    CHILD_FREE,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    CHILD_STATS,
                    CHILD_SIZE,
                ],
            );
            e.put_vtable(FIRST_VTABLE, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, FIRST_SIZE]);
            e.put_vtable(SECOND_VTABLE, &[0, SECOND_ALLOC]);
            let first = e.mem.alloc(8);
            e.mem.set_u32(first, FIRST_VTABLE);
            let second = e.mem.alloc(8);
            e.mem.set_u32(second, SECOND_VTABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, first);
            e.mem.set_u32(router + 0x14, second);
            e.mem.set_u32(ROUTER_CELL, router);
            e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
            e.register(CHILD_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(CHILD_FREE, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(CHILD_STATS, |_, _| 0x5151u32.into_ret());
            e.register(CHILD_SIZE, |_, a| (a[2] + 0x10).into_ret());
            e.register(FIRST_SIZE, noop);
            e.register(SECOND_ALLOC, |e, a| e.mem.alloc(a[1]).into_ret());
            for address in [
                ENTER_CRITICAL_SECTION,
                LEAVE_CRITICAL_SECTION,
                SNAPSHOT_CLEAR,
                HK_SNPRINTF,
            ] {
                e.register(address, noop);
            }
            e.register(GET_CURRENT_PROCESS, |_, _| 0x4242u32.into_ret());
            e.register(MEM_SET, |e, a| {
                let bytes = vec![a[1] as u8; a[2] as usize];
                e.mem.write(a[0], &bytes);
                Ret::default()
            });
            for address in [MEM_COPY, STRING_MEM_COPY] {
                e.register(address, |e, a| {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                    Ret::default()
                });
            }
            e.register(GET_STACK_TRACE, |e, a| {
                for (i, word) in [0x31u32, 0x32, 0x33].into_iter().enumerate() {
                    e.mem.set_u32(a[1] + 4 * i as u32, word);
                }
                3u32.into_ret()
            });
            e.register(INSERT_CALL_STACK, |_, _| 0x77u32.into_ret());
            e.register(GET_CALL_STACK, |e, a| {
                let count = e.mem.u32(COUNT_CELL).min(a[3]);
                for i in 0..count {
                    e.mem.set_u32(a[2] + 4 * i, 0xa1 + i);
                }
                count.into_ret()
            });
            e.register(MAP_INSERT, |e, a| {
                put_entry(e, a[0], a[2], a[3], a[4], a[5]);
                Ret::default()
            });
            let texts: Texts = Rc::default();
            let log = Rc::clone(&texts);
            e.register_double(ERROR_FUNCTION, move |e, a| {
                let text = String::from_utf8_lossy(&e.mem.cstr(a[0])).into_owned();
                log.borrow_mut().push((text, a[1]));
                Ret::default()
            });

            let _ = texts;
            let (object, _) = allocator(e, true);
            e.mem.set_u32(COUNT_CELL, 0);
            let record = e.mem.alloc(12);
            e.mem.set_u32(record, 0x77);
            e.mem.set_u32(record + 4, 0x40);
            let message = e.mem.alloc(16);
            e.mem.set_cstr(message, b"msg");
            args![object, message, 0x2222u32 + case.word(0), record].to_vec()
        })
        .goes_by_address(&[0x00cb_0f60])
        .run()
        .assert_same();
    }
}
mod hkkdtreebuildingutils_traversal {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::kdtree_and_streams::hkkdtreebuildingutils_traversal;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BOUNDS_CONSTANT: u32 = 0x0126_84d0;

    const BUILD_TREE_RECURSIVE: u32 = 0x00df_56a0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const WRITER_CONSTRUCT: u32 = 0x00df_3110;

    const WRITER_FLUSH: u32 = 0x00df_3160;

    const ALLOCATOR_VTABLE: u32 = 0x0128_0000;

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    const ROUTER_CELL: u32 = 0x0127_0800;

    fn recorder(e: &mut Engine, log: &Log, answer: u32) {
        let log = Rc::clone(log);
        let mut calls = 0;
        e.register_double(BUILD_TREE_RECURSIVE, move |e, a| {
            let mut words: Vec<u32> = a.to_vec();
            words.extend((0..0x14).map(|i| e.mem.u32(a[0] + 4 * i)));
            let node = e.mem.u32(a[0]);
            words.extend([e.mem.u32(node), e.mem.u32(node + 4)]);
            words.extend([e.mem.u32(a[1]), e.mem.u32(a[3]), e.mem.u32(a[4])]);
            log.borrow_mut().push(words);
            calls += 1;
            (answer + calls - 1).into_ret()
        });
    }

    fn source(e: &mut Engine, primitives: u32) -> u32 {
        e.put_vtable(
            SOURCE_VTABLE,
            &[0, 0, 0, 0x0900_0010, 0x0900_0011, 0x0900_0012],
        );
        e.mem.set_u32(SOURCE_VTABLE + 0x40, primitives);
        e.register(0x0900_0010, |e, _| {
            e.mem.u32(SOURCE_VTABLE + 0x40).into_ret()
        });
        e.register(0x0900_0011, |_, a| (0x0003_0000 + 2 * a[1]).into_ret());
        e.register(0x0900_0012, |e, a| {
            e.mem.set_u16(a[2], a[1] as u16);
            e.mem.set_u16(a[2] + 2, 0x11);
            Ret::default()
        });
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, SOURCE_VTABLE);
        object
    }

    const SOURCE_VTABLE: u32 = 0x0128_1000;

    #[test]
    fn hk_kd_tree_building_utils_build_tree() {
        Diff::new(entry!(
            0x00d9_d880,
            hkkdtreebuildingutils_traversal::hk_kd_tree_building_utils_build_tree(
                Ptr, u32, u32, u32, u32, u32, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0126_8000, 0x1000);
            e.map(0x0127_0000, 0x1000);
            for (i, word) in [0x1111_1111u32, 0x2222_2222, 0x3333_3333, 0x4444_4444]
                .into_iter()
                .enumerate()
            {
                e.mem.set_u32(BOUNDS_CONSTANT + 4 * i as u32, word);
            }
            e.put_vtable(
                ALLOCATOR_VTABLE,
                &[0, 0x0900_0001, 0x0900_0002, 0x0900_0003, 0x0900_0004],
            );
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(ROUTER_CELL, router);
            e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
            e.register(0x0900_0001, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(0x0900_0002, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(0x0900_0003, |e, a| {
                let bytes = e.mem.u32(a[1]);
                e.mem.alloc(bytes).into_ret()
            });
            e.register(0x0900_0004, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(WRITER_CONSTRUCT, |_, _| Ret::default());
            e.register(WRITER_FLUSH, |_, _| Ret::default());

            let log: Log = Rc::default();
            recorder(e, &log, 40);
            let buffers = e.mem.alloc(8);
            let result = e.mem.alloc(4);
            let nodes = e.mem.alloc(16);
            args![
                buffers,
                nodes,
                0xaaa0u32,
                0xbbb0u32,
                9u32 + case.word(0),
                0xccc0u32,
                result
            ]
            .to_vec()
        })
        .goes_by_address(&[0x00df_3110, 0x00df_3160])
        .goes_by_address(&[0x00df_56a0])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_kd_tree_building_utils_build_tree_distributed() {
        Diff::new(entry!(
            0x00d9_db60,
            hkkdtreebuildingutils_traversal::hk_kd_tree_building_utils_build_tree_distributed(
                Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0126_8000, 0x1000);
            e.map(0x0127_0000, 0x1000);
            for (i, word) in [0x1111_1111u32, 0x2222_2222, 0x3333_3333, 0x4444_4444]
                .into_iter()
                .enumerate()
            {
                e.mem.set_u32(BOUNDS_CONSTANT + 4 * i as u32, word);
            }
            e.put_vtable(
                ALLOCATOR_VTABLE,
                &[0, 0x0900_0001, 0x0900_0002, 0x0900_0003, 0x0900_0004],
            );
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.mem.set_u32(ROUTER_CELL, router);
            e.register(MEMORY_ROUTER, |e, _| e.mem.u32(ROUTER_CELL).into_ret());
            e.register(0x0900_0001, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(0x0900_0002, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(0x0900_0003, |e, a| {
                let bytes = e.mem.u32(a[1]);
                e.mem.alloc(bytes).into_ret()
            });
            e.register(0x0900_0004, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(WRITER_CONSTRUCT, |_, _| Ret::default());
            e.register(WRITER_FLUSH, |_, _| Ret::default());

            let log: Log = Rc::default();
            recorder(e, &log, 77);
            let object = source(e, 3);
            let tree = e.mem.alloc(0x20);
            let nodes = e.mem.alloc(0x40);
            e.mem.set_u32(tree, nodes);
            e.mem.set_u32(tree + 4, 0x44);
            e.mem.set_u32(tree + 0x18, 0x66);
            e.mem.set_u32(tree + 0x1c, 0x88 + case.word(0));
            args![object, tree].to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00d9_dab0, 0x00d9_d880])
        .run()
        .assert_same();
    }
}
mod hkkdtreebuilder_tree_partitions {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::kdtree_and_streams::hkkdtreebuilder_tree_partitions;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hk_kd_tree_builder_split_tree_building() {
        Diff::new(entry!(
            0x00df_37b0,
            hkkdtreebuilder_tree_partitions::hk_kd_tree_builder_split_tree_building(
                u32, u32, i32, i32, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(0x010c_d644, 1.0);
            e.mem.set_f32(0x0105_559c, 0.125);
            e.mem.set_f64(0x0102_40b0, 8.0);
            e.mem.set_f32(0x0104_da48, f32::MAX);
            let tree = e.mem.alloc(8);
            let first = e.mem.alloc(128);
            let second = e.mem.alloc(128);
            e.mem.set_u32(tree, first);
            e.mem.set_u32(tree + 4, second);
            let bounds = e.mem.alloc(16);
            for i in 0..8u32 {
                let at = first + 16 * i;
                let x = (i % 4 * 16384 + 4196 + i / 4 * 20) as u16;
                e.mem.set_u16(at, x);
                e.mem.set_u16(at + 8, x + 200);
                e.mem.set_u16(at + 10, 10);
                e.mem.set_u16(at + 12, 10);
            }
            e.mem.set_u16(bounds + 8, 60000);
            e.mem.set_u16(bounds + 10, 10);
            e.mem.set_u16(bounds + 12, 10);
            let nodes = e.mem.alloc(32);
            let ranges = e.mem.alloc(0x140);
            let counts = e.mem.alloc(16);
            for i in 0..4 {
                let pair = e.mem.alloc(8);
                e.mem.set_u32(ranges + 80 * i, pair);
            }
            args![
                tree,
                nodes,
                100i32,
                8i32 - case.word(0) as i32,
                ranges,
                counts,
                bounds
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn split_tree_entries() {
        Diff::new(entry!(0x00df_4ec0, hkkdtreebuilder_tree_partitions::split_tree_entries(u32, i32, i32, u32, u32, u32, u32, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f32(0x010c_d644, 1.0);
                e.mem.set_f32(0x0105_559c, 0.125);
                e.mem.set_f64(0x0102_40b0, 8.0);
                e.mem.set_f32(0x0104_da48, f32::MAX);
                let tree = e.mem.alloc(8);
                let first = e.mem.alloc(128);
                let second = e.mem.alloc(128);
                e.mem.set_u32(tree, first);
                e.mem.set_u32(tree + 4, second);
                let bounds = e.mem.alloc(16);
                for i in 0..8u32 {
                    let at = first + 16 * i;
                    let x = (i % 4 * 16384 + 4196 + i / 4 * 20) as u16;
                    e.mem.set_u16(at, x);
                    e.mem.set_u16(at + 8, x + 200);
                    e.mem.set_u16(at + 10, 10);
                    e.mem.set_u16(at + 12, 10);
                }
                e.mem.set_u16(bounds + 8, 60000);
                e.mem.set_u16(bounds + 10, 10);
                e.mem.set_u16(bounds + 12, 10);
                let split = e.mem.alloc(16);
                let counter = e.mem.alloc(16);
                let buffers = e.mem.alloc(8);
                let mask = e.mem.alloc(16);
                args![tree, 0i32, 8i32-case.word(0) as i32, split, counter, buffers, bounds, mask].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_kd_tree_builder_build_tree_recursive() {
        Diff::new(entry!(0x00df_56a0, hkkdtreebuilder_tree_partitions::hk_kd_tree_builder_build_tree_recursive(u32, u32, u32, u32, u32) -> i32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f32(0x010c_d644, 1.0);
                e.mem.set_f32(0x0105_559c, 0.125);
                e.mem.set_f64(0x0102_40b0, 8.0);
                e.mem.set_f32(0x0104_da48, f32::MAX);
                let tree = e.mem.alloc(8);
                let first = e.mem.alloc(128);
                let second = e.mem.alloc(128);
                e.mem.set_u32(tree, first);
                e.mem.set_u32(tree + 4, second);
                let bounds = e.mem.alloc(16);
                for i in 0..8u32 {
                    let at = first + 16 * i;
                    let x = (i % 4 * 16384 + 4196 + i / 4 * 20) as u16;
                    e.mem.set_u16(at, x);
                    e.mem.set_u16(at + 8, x + 200);
                    e.mem.set_u16(at + 10, 10);
                    e.mem.set_u16(at + 12, 10);
                }
                e.mem.set_u16(bounds + 8, 60000);
                e.mem.set_u16(bounds + 10, 10);
                e.mem.set_u16(bounds + 12, 10);
                let range = e.mem.alloc(80);
                e.mem.set_u32(range, tree);
                e.mem.set_u32(range + 16, 4);
                for i in 0..4 {
                    let word = e.mem.u32(bounds + 4 * i);
                    e.mem.set_u32(range + 32 + 4 * i, word);
                }
                let table = e.mem.alloc(512);
                let entries = e.mem.alloc(4);
                e.mem.set_u32(entries, table);
                let dest = e.mem.alloc(144);
                let counter = e.mem.alloc(4);
                let total = e.mem.alloc(4); e.mem.set_u32(total,case.word(0));
                args![range, entries, dest, counter, total].to_vec()
            })
            .run()
            .assert_same();
    }
}
