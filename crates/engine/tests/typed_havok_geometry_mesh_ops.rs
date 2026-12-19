//! Differential fixtures for Havok geometry mesh ops.
use engine as _;
mod hkgpmesh_callback {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_mesh_ops::hkgpmesh_callback;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_GROW: u32 = 0x00c9_0940;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn install_heap(e: &mut Engine) -> HeapLog {
        let log: HeapLog = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, 0x0900_0004);
        e.mem.set_u32(vtable + 8, 0x0900_0008);
        e.mem.set_u32(vtable + 0x0c, 0x0900_000c);
        e.mem.set_u32(vtable + 0x10, 0x0900_0010);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let allocations = Rc::clone(&log);
        e.register_double(0x0900_0004, move |e, a| {
            allocations.borrow_mut().push((4, a[1], 0));
            Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            }
        });
        let frees = Rc::clone(&log);
        e.register_double(0x0900_0008, move |e, a| {
            frees.borrow_mut().push((8, a[1], a[2]));
            e.mem.free(a[1]);
            Ret::default()
        });
        let array_allocations = Rc::clone(&log);
        e.register_double(0x0900_000c, move |e, a| {
            let bytes = e.mem.u32(a[1]);
            array_allocations.borrow_mut().push((0x0c, bytes, 0));
            Ret {
                eax: e.mem.alloc(bytes),
                ..Ret::default()
            }
        });
        let storage_frees = Rc::clone(&log);
        e.register_double(0x0900_0010, move |e, a| {
            storage_frees.borrow_mut().push((0x10, a[1], a[2]));
            e.mem.free(a[1]);
            Ret::default()
        });
        e.register(ARRAY_RESERVE, array_reserve_double);
        e.register(ARRAY_GROW, array_grow_double);
        log
    }

    fn pool_with_blocks(e: &mut Engine, maker: u32, blocks: u32) -> u32 {
        let pool = e.mem.alloc(0x14);
        for _ in 0..blocks {
            e.call(maker, &args![pool]);
        }
        pool
    }

    type HeapLog = Rc<RefCell<Vec<(u32, u32, u32)>>>;

    fn array_grow_double(e: &mut Engine, a: &[u32]) -> Ret {
        let (array, element) = (a[1], a[2]);
        let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
        let wanted = if capacity < 2 { 4 } else { capacity * 2 };
        array_reserve_double(e, &[a[0], array, wanted, element])
    }

    fn array_reserve_double(e: &mut Engine, a: &[u32]) -> Ret {
        let (array, wanted, element) = (a[1], a[2], a[3]);
        let size = e.mem.u32(array + 4);
        let old = e.mem.u32(array);
        let capacity = e.mem.u32(array + 8);
        let storage = e.mem.alloc(wanted * element);
        for byte in 0..size * element {
            let value = e.mem.u8(old + byte);
            e.mem.set_u8(storage + byte, value);
        }
        if (capacity as i32) >= 0 {
            e.mem.free(old);
        }
        e.mem.set_u32(array, storage);
        e.mem.set_u32(array + 8, wanted);
        Ret::default()
    }

    #[test]
    fn releases_the_blocks_of_a_0xa08_pool() {
        Diff::new(entry!(
            0x00e2_34e0,
            hkgpmesh_callback::releases_the_blocks_of_a_0xa08_pool(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let maker: u32 = 0x00e2_3530;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = install_heap(e);
            let pool = pool_with_blocks(e, maker, 2 + case.word(0));
            let data = e.mem.u32(pool);
            let _blocks = [e.mem.u32(data), e.mem.u32(data + 4)];
            e.mem.set_u32(pool + 0x0c, 0x1234);
            e.mem.set_u32(pool + 0x10, 5);
            log.borrow_mut().clear();
            args![pool].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn destroys_a_0xa08_pool() {
        Diff::new(entry!(
            0x00e2_3860,
            hkgpmesh_callback::destroys_a_0xa08_pool(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let maker: u32 = 0x00e2_3530;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = install_heap(e);
            let pool = pool_with_blocks(e, maker, 2 + case.word(0));
            let data = e.mem.u32(pool);
            let _capacity = e.mem.u32(pool + 8);
            let _blocks = [e.mem.u32(data), e.mem.u32(data + 4)];
            log.borrow_mut().clear();
            args![pool].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn releases_the_blocks_of_a_0x288_pool() {
        Diff::new(entry!(
            0x00e2_39c0,
            hkgpmesh_callback::releases_the_blocks_of_a_0x288_pool(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let maker: u32 = 0x00e2_3670;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = install_heap(e);
            let pool = pool_with_blocks(e, maker, 2 + case.word(0));
            let data = e.mem.u32(pool);
            let _blocks = [e.mem.u32(data), e.mem.u32(data + 4)];
            e.mem.set_u32(pool + 0x0c, 0x1234);
            e.mem.set_u32(pool + 0x10, 5);
            log.borrow_mut().clear();
            args![pool].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn releases_the_blocks_of_a_0x488_pool() {
        Diff::new(entry!(
            0x00e2_3a10,
            hkgpmesh_callback::releases_the_blocks_of_a_0x488_pool(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let maker: u32 = 0x00e2_3710;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = install_heap(e);
            let pool = pool_with_blocks(e, maker, 2 + case.word(0));
            let data = e.mem.u32(pool);
            let _blocks = [e.mem.u32(data), e.mem.u32(data + 4)];
            e.mem.set_u32(pool + 0x0c, 0x1234);
            e.mem.set_u32(pool + 0x10, 5);
            log.borrow_mut().clear();
            args![pool].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn destroys_a_0x388_pool() {
        Diff::new(entry!(
            0x00e2_3c70,
            hkgpmesh_callback::destroys_a_0x388_pool(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let maker: u32 = 0x00e2_35d0;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = install_heap(e);
            let pool = pool_with_blocks(e, maker, 2 + case.word(0));
            let data = e.mem.u32(pool);
            let _capacity = e.mem.u32(pool + 8);
            let _blocks = [e.mem.u32(data), e.mem.u32(data + 4)];
            log.borrow_mut().clear();
            args![pool].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn destroys_a_0x288_pool() {
        Diff::new(entry!(
            0x00e2_3cf0,
            hkgpmesh_callback::destroys_a_0x288_pool(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let maker: u32 = 0x00e2_3670;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = install_heap(e);
            let pool = pool_with_blocks(e, maker, 2 + case.word(0));
            let data = e.mem.u32(pool);
            let _capacity = e.mem.u32(pool + 8);
            let _blocks = [e.mem.u32(data), e.mem.u32(data + 4)];
            log.borrow_mut().clear();
            args![pool].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn destroys_a_0x488_pool() {
        Diff::new(entry!(
            0x00e2_3d70,
            hkgpmesh_callback::destroys_a_0x488_pool(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let maker: u32 = 0x00e2_3710;
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log = install_heap(e);
            let pool = pool_with_blocks(e, maker, 2 + case.word(0));
            let data = e.mem.u32(pool);
            let _capacity = e.mem.u32(pool + 8);
            let _blocks = [e.mem.u32(data), e.mem.u32(data + 4)];
            log.borrow_mut().clear();
            args![pool].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkgpmesh_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_mesh_ops::hkgpmesh_scene;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn install_reporter(e: &mut Engine, answer: u32) -> Rc<RefCell<Vec<Vec<u32>>>> {
        let reports: Rc<RefCell<Vec<Vec<u32>>>> = Rc::new(RefCell::new(Vec::new()));
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, 0x0900_0030);
        let reporter = e.mem.alloc(0x10);
        e.mem.set_u32(reporter, vtable);
        e.mem.set_u32(0x0126_8360, reporter);
        let log = Rc::clone(&reports);
        e.register_double(0x0900_0030, move |_, a| {
            log.borrow_mut().push(a.to_vec());
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        e.register(0x00cb_1600, |_, _| Ret::default());
        e.register(0x00cc_01c0, |_, _| Ret::default());
        e.register(0x00cc_00e0, |_, _| Ret::default());
        reports
    }

    #[test]
    fn hkgp_mesh_iconvex_shape_get_max_index() {
        Diff::new(
            entry!(0x00e2_1ce0, hkgpmesh_scene::hkgp_mesh_iconvex_shape_get_max_index(Ptr) -> u32),
        )
        .goes_by_address(&[0x00cb_1600, 0x00cc_01c0, 0x00cc_00e0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_reporter(e, 0);
            args![0x1000u32 + 4 * case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn convex_overlap_impl_check_overlap() {
        Diff::new(entry!(0x00e2_24d0, hkgpmesh_scene::convex_overlap_impl_check_overlap(Ptr, u32, u32, f32) -> bool)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable + 4, 0x0900_0050);
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, vtable);
        let seen: Rc<RefCell<Vec<Vec<u32>>>> = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(0x0900_0050, move |_, a| {
            log.borrow_mut().push(a.to_vec());
            Ret {
                st0: 2.5,
                ..Ret::default()
            }
        });
args![object, 7u32, 8u32, 1.0f32+case.word(0) as f32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_gsk_shape_convert_vertex_ids_to_vertices() {
        Diff::new(entry!(
            0x00e2_2520,
            hkgpmesh_scene::hk_gsk_shape_convert_vertex_ids_to_vertices(Ptr, u32, u32, u32)
        ))
        .goes_by_address(&[0x00cb_1600, 0x00cc_01c0, 0x00cc_00e0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_reporter(e, 0);
            args![0x1000u32, 1u32, 2u32, 3u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod forwarded_words_streaming {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::geometry_mesh_ops::forwarded_words_streaming::supporting_vertex;
    #[test]
    fn check_supporting_vertex() {
        Diff::new((0x00e2_2470, supporting_vertex as AbiFn))
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let object = e.mem.alloc(64) + 8;
                let receiver = e.mem.alloc(8);
                let table = e.mem.alloc(80);
                e.mem.set_u32(object + 4, receiver);
                e.mem.set_u32(receiver, table);
                e.mem.set_u32(table + 8, 0x0900_0004);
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
