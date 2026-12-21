//! Differential fixtures for Havok entity lifecycle.
use engine as _;

mod hkpentity_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::entity_lifecycle::hkpentity_dispatch;
    use engine_typed::havok::HAVOK;
    pub(super) fn make_small_array(e: &mut Engine, array: u32, items: &[u32], capacity: u16) {
        let data = e.mem.alloc(0x40);
        for (index, item) in items.iter().enumerate() {
            e.mem.set_u32(data + index as u32 * 4, *item);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u16(array + 4, items.len() as u16);
        e.mem.set_u16(array + 6, capacity);
    }

    pub(super) fn make_constraint(e: &mut Engine, owner: u32, key: u32, uid: u32) -> (u32, u32) {
        let other = e.mem.alloc(0x220);
        e.mem.set_u32(other + 0xd4, uid);
        let constraint = e.mem.alloc(0x40);
        e.mem.set_u32(constraint + 0x34, key);
        e.mem.set_u32(constraint + 0x14, owner);
        e.mem.set_u32(constraint + 0x18, other);
        (constraint, other)
    }

    #[test]
    fn listener_removal_nulls_the_first_match_or_the_element_before_the_data() {
        Diff::new(entry!(0x00c9_c140, hkpentity_dispatch::listener_removal_nulls_the_first_match_or_the_element_before_the_data(Ptr, u32)))
            .family(&HAVOK)
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[5,6,9])]).setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let entity = e.mem.alloc(0x220);
                for offset in (0..0x220).step_by(4) {
                    e.mem.set_u32(entity + offset, 0x6b6b_6b6b);
                }
                make_small_array(e, entity + 0x200, &[5, 6, 6], 4);
                args![entity, case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_algorithm_quick_sort_recursive_cmp_less_constraint() {
        Diff::new(entry!(
            0x00c9_d250,
            hkpentity_dispatch::hk_algorithm_quick_sort_recursive_cmp_less_constraint(
                u32, i32, i32, u32
            )
        ))
        .family(&HAVOK)
        .max_calls(2000)
        .inputs(&[
            engine_core::typed::diff::Input::Of(&[1, 3, 6]),
            engine_core::typed::diff::Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let owner = 0x1000;
            let specs = if case.word(1) == 0 {
                [(3, 50), (1, 40), (2, 10), (1, 5), (3, 7), (2, 99), (0, 60)]
            } else {
                [
                    (0x8000_0001, 50),
                    (0x7fff_ffff, 40),
                    (0x8000_0000, 0x8000_0002),
                    (0x8000_0000, 0x7fff_ffff),
                    (0x7fff_ffff, 7),
                    (0x8000_0001, 0xffff_fffe),
                    (0, 60),
                ]
            };
            let mut items = Vec::new();
            for (key, uid) in specs {
                items.push((make_constraint(e, owner, key, uid).0, (key, uid)));
            }
            let array = e.mem.alloc(4 * items.len() as u32);
            for (index, (constraint, _)) in items.iter().enumerate() {
                e.mem.set_u32(array + 4 * index as u32, *constraint);
            }
            args![array, 0u32, case.word(0), owner].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpentity_sdk {
    use super::hkpentity_dispatch::make_small_array;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::entity_lifecycle::hkpentity_sdk;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MARK_ISLAND_INACTIVE: u32 = 0x00cb_5420;

    const SPLIT_SIMULATION_ISLAND: u32 = 0x00cb_6e70;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const SMALL_ARRAY_GROW: u32 = 0x00d0_6cb0;

    const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

    fn fill_pattern(e: &mut Engine, base: u32, len: u32) {
        for offset in (0..len).step_by(4) {
            e.mem.set_u32(base + offset, 0x6b6b_6b6b);
        }
    }

    fn deactivate_scene(
        e: &mut Engine,
        island_flags: u8,
        active_bits: u8,
        member_count: i32,
        limit_bits: u32,
    ) -> DeactivateScene {
        e.mem.set_u32(0x0104_da48, limit_bits);
        let entity = e.mem.alloc(0x220);
        let world = e.mem.alloc(0x400);
        let island = e.mem.alloc(0x80);
        let members = [e.mem.alloc(0x220), e.mem.alloc(0x220)];
        fill_pattern(e, entity, 0x220);
        fill_pattern(e, world, 0x400);
        fill_pattern(e, island, 0x80);
        fill_pattern(e, members[0], 0x220);
        fill_pattern(e, members[1], 0x220);
        let list = e.mem.alloc(8);
        e.mem.set_u32(list, members[0]);
        e.mem.set_u32(list + 4, members[1]);
        e.mem.set_u32(island + 0x48, list);
        e.mem.set_i32(island + 0x4c, member_count);
        e.mem.set_u8(island + 0x25, island_flags);
        e.mem.set_u8(island + 0x26, active_bits);
        e.mem.set_u32(entity + 8, world);
        e.mem.set_u32(entity + 0xcc, island);
        e.mem.set_u32(world + 0xb4, 0xabcd);
        DeactivateScene {
            entity,
            _world: world,
            _island: island,
            _members: members,
        }
    }

    fn new_log() -> CallLog {
        Rc::new(RefCell::new(Vec::new()))
    }

    pub(super) fn record(e: &mut Engine, log: &CallLog, address: u32, result: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: result,
                ..Ret::default()
            }
        });
    }

    type CallLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    struct DeactivateScene {
        entity: u32,
        _world: u32,
        _island: u32,
        _members: [u32; 2],
    }

    pub(super) fn router_with_frees(e: &mut Engine) -> FreeLog {
        let frees: FreeLog = Rc::default();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATOR_SLOT_DOUBLE);
        e.mem.set_u32(vtable + 8, SMALL_FREE_DOUBLE);
        e.mem.set_u32(vtable + 0x10, BIG_FREE_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(ALLOCATOR_SLOT_DOUBLE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        for (address, slot) in [(SMALL_FREE_DOUBLE, 8), (BIG_FREE_DOUBLE, 0x10)] {
            let sink = Rc::clone(&frees);
            e.register_double(address, move |_, a| {
                sink.borrow_mut().push((slot, a[1], a[2]));
                Ret::default()
            });
        }
        frees
    }

    const ALLOCATOR_SLOT_DOUBLE: u32 = 0x0900_0030;

    const BIG_FREE_DOUBLE: u32 = 0x0900_0050;

    type FreeLog = Rc<RefCell<Vec<(u32, u32, u32)>>>;

    const SMALL_FREE_DOUBLE: u32 = 0x0900_0040;

    fn listener_scene(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATOR_SLOT_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register_double(ALLOCATOR_SLOT_DOUBLE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register_double(SMALL_ARRAY_GROW, |e, a| {
            let room = e.mem.alloc(16);
            e.mem.set_u32(a[0], room);
            e.mem.set_u16(a[0] + 6, 4);
            Ret::default()
        });
        e.mem.alloc(0x220)
    }

    #[test]
    fn hkp_entity_is_active() {
        Diff::new(entry!(0x00c9_bff0, hkpentity_sdk::hkp_entity_is_active(Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 4, 8, 12])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let entity = e.mem.alloc(0x220);
                fill_pattern(e, entity, 0x220);
                e.mem.set_u32(entity + 0xcc, 0);
                if case.word(0) != 0 {
                    let island = e.mem.alloc(0x80);
                    e.mem.set_u8(island + 0x26, case.word(0) as u8);
                    e.mem.set_u32(entity + 0xcc, island);
                }
                let out = e.mem.alloc(8);
                e.mem.set_u8(out, 0x77);
                args![entity, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_entity_deactivate() {
        Diff::new(entry!(
            0x00c9_c240,
            hkpentity_sdk::hkp_entity_deactivate(Ptr)
        ))
        .control_words(ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[
            engine_core::typed::diff::Input::Of(&[0, 2]),
            engine_core::typed::diff::Input::Of(&[0, 1, 2, 3]),
        ])
        .goes_by_address(&[0x00cb_5420, 0x00cb_6e70])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (active_bits, member_count, limit_bits) = match case.word(1) {
                0 => (0b0000_0100, 2, 0x7f7f_ffee),
                1 => (0b0000_0100, 0, 0x7f7f_ffee),
                2 => (0, 2, 0x7f7f_ffee),
                _ => (0b0000_0100, 2, 0x7f80_0001),
            };
            let scene =
                deactivate_scene(e, case.word(0) as u8, active_bits, member_count, limit_bits);
            let log = new_log();
            let seen = Rc::clone(&log);
            e.register_double(SPLIT_SIMULATION_ISLAND, move |e, a| {
                seen.borrow_mut().push((
                    SPLIT_SIMULATION_ISLAND,
                    vec![
                        a[0],
                        a[1],
                        e.mem.u32(a[0] + 0xb4),
                        u32::from(e.mem.u8(a[1] + 0x25)),
                    ],
                ));
                Ret::default()
            });
            record(e, &log, MARK_ISLAND_INACTIVE, 0);
            args![scene.entity].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn listener_arrays_reuse_null_entries_and_grow_when_full() {
        Diff::new(entry!(
            0x00c9_c540,
            hkpentity_sdk::listener_arrays_reuse_null_entries_and_grow_when_full(Ptr, u32)
        ))
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 8])])
        .goes_by_address(&[0x00d0_6cb0])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _frees = router_with_frees(e);
            e.register_double(SMALL_ARRAY_GROW, |e, a| {
                let room = e.mem.alloc(0x40);
                e.mem.set_u32(a[0], room);
                e.mem.set_u16(a[0] + 6, 8);
                Ret::default()
            });
            let entity = e.mem.alloc(0x220);
            fill_pattern(e, entity, 0x220);
            make_small_array(e, entity + 0x200, &[7, case.word(0), 9], 3);
            args![entity, 0x55u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn listener_add_makes_the_block_and_reuses_null_entries() {
        Diff::new(entry!(
            0x00c9_c5b0,
            hkpentity_sdk::listener_add_makes_the_block_and_reuses_null_entries(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .max_calls(2000)
        .inputs(&[
            engine_core::typed::diff::Input::Of(&[7, 99]),
            engine_core::typed::diff::Input::Of(&[0, 1, 2]),
        ])
        .goes_by_address(&[0x00d0_6cb0])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let entity = listener_scene(e);
            fill_pattern(e, entity, 0x220);
            e.mem.set_u32(entity + 0x214, 0);
            match case.word(1) {
                1 => {
                    let block = e.mem.alloc(0x10);
                    make_small_array(e, block + 8, &[7, 0, 9], 3);
                    e.mem.set_u32(entity + 0x214, block);
                }
                2 => {
                    let block = e.mem.alloc(0x10);
                    make_small_array(e, block + 8, &[7, 8, 9], 3);
                    e.mem.set_u32(entity + 0x214, block);
                }
                _ => {}
            }
            args![entity, case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn listener_remove_writes_before_the_data_when_absent() {
        Diff::new(entry!(
            0x00c9_c670,
            hkpentity_sdk::listener_remove_writes_before_the_data_when_absent(Ptr, u32)
        ))
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[5, 6, 7])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let entity = listener_scene(e);
            let block = e.mem.alloc(0x10);
            let region = e.mem.alloc(0x10);
            e.mem.set_u32(region, 0x6b6b_6b6b);
            e.mem.set_u32(region + 4, 5);
            e.mem.set_u32(region + 8, 7);
            e.mem.set_u32(block + 8, region + 4);
            e.mem.set_u16(block + 0xc, 2);
            e.mem.set_u32(entity + 0x214, block);
            args![entity, case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpentity_service {
    use super::hkpentity_dispatch::make_constraint;
    use super::hkpentity_dispatch::make_small_array;
    use super::hkpentity_sdk::record;
    use super::hkpentity_sdk::router_with_frees;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::entity_lifecycle::hkpentity_service;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn new_log() -> CallLog {
        Rc::new(RefCell::new(Vec::new()))
    }

    type CallLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    const ARRAY_UTIL_RESERVE: u32 = 0x00c9_08c0;

    #[test]
    fn constraints_are_copied_into_the_array_masters_first() {
        Diff::new(entry!(
            0x00c9_c7c0,
            hkpentity_service::constraints_are_copied_into_the_array_masters_first(Ptr, u32)
        ))
        .goes_by_address(&[0x00c9_c380, 0x00c8_5750, 0x00c9_08c0])
        .max_calls(2000)
        .inputs(&[
            engine_core::typed::diff::Input::Of(&[1, 2]),
            engine_core::typed::diff::Input::Of(&[1, 2, 4]),
        ])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _frees = router_with_frees(e);
            let reserve_log = new_log();
            let sink = Rc::clone(&reserve_log);
            e.register_double(ARRAY_UTIL_RESERVE, move |e, a| {
                sink.borrow_mut().push((ARRAY_UTIL_RESERVE, a.to_vec()));
                let room = e.mem.alloc(a[2] * 4);
                e.mem.set_u32(a[1], room);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            let entity = e.mem.alloc(0x220);
            let masters = e.mem.alloc(0x100);
            e.mem.set_u32(masters, 0x1000);
            e.mem.set_u32(masters + 0x30, 0x2000);
            let slaves = e.mem.alloc(0x10);
            e.mem.set_u32(slaves, 0x3000);
            e.mem.set_u32(entity + 0xac, masters);
            e.mem.set_u16(entity + 0xb0, case.word(0) as u16);
            e.mem.set_u32(entity + 0xb4, slaves);
            e.mem.set_u32(entity + 0xb8, 1);
            let array = e.mem.alloc(0x10);
            let room = e.mem.alloc(0x20);
            for offset in (0..0x20).step_by(4) {
                e.mem.set_u32(room + offset, 0x6b6b_6b6b);
            }
            e.mem.set_u32(array, room);
            e.mem.set_u32(array + 8, 0x4000_0000 | case.word(1));
            args![entity, array].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_entity_sort_constraints_slaves_deterministically() {
        Diff::new(entry!(
            0x00c9_c860,
            hkpentity_service::hkp_entity_sort_constraints_slaves_deterministically(Ptr)
        ))
        .family(&HAVOK)
        .max_calls(2000)
        .inputs(&[
            engine_core::typed::diff::Input::Of(&[1, 2, 3]),
            engine_core::typed::diff::Input::Of(&[4, 5]),
        ])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let entity = e.mem.alloc(0x220);
            let specs = [(2, 30), (1, 20), (1, 10)];
            let mut made = Vec::new();
            for (key, uid) in specs {
                let (constraint, other) = make_constraint(e, entity, key, uid);

                let masters = e.mem.alloc(0x60);
                e.mem.set_u32(masters, 0xdead);
                e.mem.set_u32(masters + 0x30, constraint);
                e.mem.set_u16(masters + 0x30 + 0x22, 0x6b6b);
                e.mem.set_u32(other + 0xac, masters);
                e.mem.set_u16(other + 0xb0, 2);
                made.push((constraint, masters, (key, uid)));
            }
            let slaves = e.mem.alloc(12);
            for (index, (constraint, _, _)) in made.iter().enumerate() {
                e.mem.set_u32(slaves + 4 * index as u32, *constraint);
            }
            e.mem.set_u32(entity + 0xb4, slaves);
            e.mem.set_i32(entity + 0xb8, case.word(0) as i32);

            e.mem.set_u8(entity + 0xe8, case.word(1) as u8);
            args![entity].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_entity_deallocate_internal_arrays() {
        Diff::new(entry!(
            0x00c9_c8f0,
            hkpentity_service::hkp_entity_deallocate_internal_arrays(Ptr)
        ))
        .goes_by_address(&[0x00c9_c140, 0x00c8_5750])
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _frees = router_with_frees(e);
            let object = e.mem.alloc(0x20);
            let vtable = e.mem.alloc(0x10);
            e.mem.set_u32(vtable, 0x0900_0070);
            e.mem.set_u32(object, vtable);
            let object_calls = new_log();
            record(e, &object_calls, 0x0900_0070, 0);
            let entity = e.mem.alloc(0x220);
            let mode = case.word(0);
            e.mem
                .set_u32(entity + 0x98, if mode == 1 { object } else { 0 });
            if mode == 2 {
                make_small_array(e, entity + 0x200, &[0x1111, 0], 4);
                e.mem.set_u32(entity + 0x64, 1);
                e.mem.set_u32(entity + 0xb8, 1);
                e.mem.set_u32(entity + 0xc4, 1);
            } else {
                make_small_array(e, entity + 0x200, &[object + 8, 0], 4);
            }
            let big_flag = if mode == 3 { 0x8000_0000 } else { 0 };
            let small_flag = if mode == 3 { 0x8000 } else { 0 };
            e.mem.set_u32(entity + 0x60, 0x6000);
            e.mem.set_u32(entity + 0x68, 2 | big_flag);
            if mode == 2 {
                make_small_array(e, entity + 0xac, &[0x4444], 2);
            } else {
                make_small_array(e, entity + 0xac, &[], 2 | small_flag);
            }
            e.mem.set_u32(entity + 0xb4, 0xb400);
            e.mem.set_u32(entity + 0xbc, 3 | big_flag);
            e.mem.set_u32(entity + 0xc0, 0xc000);
            e.mem.set_u32(entity + 0xc8, 0x4000_0005 | big_flag);
            if mode == 2 {
                make_small_array(e, entity + 0x208, &[0x5555], 5);
            } else {
                make_small_array(e, entity + 0x208, &[], 5 | small_flag);
            }
            let block = e.mem.alloc(0x10);
            match mode {
                2 => {
                    make_small_array(e, block, &[0x2222], 6);
                    make_small_array(e, block + 8, &[0x3333], 7);
                }
                4 => {
                    make_small_array(e, block, &[0], 6);
                    make_small_array(e, block + 8, &[0x3333], 7);
                }
                _ => {
                    make_small_array(e, block, &[0], 6 | small_flag);
                    make_small_array(e, block + 8, &[], 7 | small_flag);
                }
            }
            e.mem.set_u32(entity + 0x214, block);
            args![entity].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpentity_state {
    use super::hkpentity_dispatch::make_small_array;
    use super::hkpentity_sdk::router_with_frees;
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::entity_lifecycle::hkpentity_state;

    use engine_typed::havok::HAVOK;

    const SMALL_ARRAY_GROW: u32 = 0x00d0_6cb0;

    #[test]
    fn listener_removal_nulls_the_first_match_or_the_element_before_the_data() {
        Diff::new(entry!(
            0x00c9_c0f0,
            hkpentity_state::listener_removal_nulls_the_first_match_or_the_element_before_the_data(
                Ptr, u32
            )
        ))
        .family(&HAVOK)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[1, 2, 3])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let entity = e.mem.alloc(0x220);
            make_small_array(e, entity + 0x200, &[5, 6, 6], 4);
            e.call(0x00c9_c140, &args![entity, 6u32]);
            let data = e.mem.u32(entity + 0x200);
            assert_eq!(
                [e.mem.u32(data), e.mem.u32(data + 4), e.mem.u32(data + 8)],
                [5, 0, 6]
            );
            e.mem.set_u32(data - 4, 0x77);
            e.call(0x00c9_c140, &args![entity, 9u32]);
            assert_eq!(e.mem.u32(data - 4), 0);
            let block = e.mem.alloc(0x10);
            make_small_array(e, block, &[1, 2], 4);
            e.mem.set_u32(e.mem.u32(block) - 4, 0x6b6b_6b6b);
            e.mem.set_u32(entity + 0x214, block);
            args![entity, case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn listener_arrays_reuse_null_entries_and_grow_when_full() {
        Diff::new(entry!(
            0x00c9_c700,
            hkpentity_state::listener_arrays_reuse_null_entries_and_grow_when_full(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .max_calls(2000)
        .inputs(&[
            engine_core::typed::diff::Input::Of(&[0x77, 0x88]),
            engine_core::typed::diff::Input::Of(&[0, 1, 2]),
        ])
        .goes_by_address(&[0x00d0_6cb0])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _frees = router_with_frees(e);
            e.register_double(SMALL_ARRAY_GROW, |e, a| {
                let room = e.mem.alloc(0x40);
                e.mem.set_u32(a[0], room);
                e.mem.set_u16(a[0] + 6, 8);
                Ret::default()
            });
            let entity = e.mem.alloc(0x220);
            make_small_array(e, entity + 0x200, &[7, 0, 9], 3);
            e.call(0x00c9_c540, &args![entity, 0x55u32]);
            let data = e.mem.u32(entity + 0x200);
            assert_eq!(e.mem.u32(data + 4), 0x55);
            assert_eq!(e.mem.u16(entity + 0x204), 3);

            e.mem.set_u32(data + 4, 8);
            e.call(0x00c9_c540, &args![entity, 0x66u32]);
            let grown = e.mem.u32(entity + 0x200);
            assert_ne!(grown, data);
            assert_eq!(e.mem.u32(grown), 0);
            assert_eq!(e.mem.u32(grown + 12), 0x66);
            assert_eq!(e.mem.u16(entity + 0x204), 4);
            match case.word(1) {
                1 => {
                    let block = e.mem.alloc(0x10);
                    make_small_array(e, block, &[1, 0, 3], 3);
                    e.mem.set_u32(entity + 0x214, block);
                }
                2 => {
                    let block = e.mem.alloc(0x10);
                    make_small_array(e, block, &[1, 2, 3], 3);
                    e.mem.set_u32(entity + 0x214, block);
                }
                _ => {}
            }
            args![entity, case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
