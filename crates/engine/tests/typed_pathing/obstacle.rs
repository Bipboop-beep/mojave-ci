use super::*;

fn obstacle_families(d: Diff) -> Diff {
    d.common()
        .family(&EXTRA_DATA)
        .family_with_doubles(&CELL_REFS)
        .family_with_doubles(&engine_typed::scene::SCENE)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::ai::AI)
        .family_with_doubles(&engine_typed::animation::ANIMATION)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::misc_arrays::MISC_ARRAYS)
}

fn obt_stubs(e: &mut Engine) {
    // The fake mesh word the holders hold (0x9000): the reference count reads at +0x1c.
    e.map(0x9000, 0x1000);
    // The operations array's vtable in the exe's data, each slot the stand-in for it.
    e.map(0x0106_c000, 0x1000);
    for slot in (0..0x20).step_by(4) {
        e.mem.set_u32(0x0106_c8d4 + slot, VT_FN + slot);
    }
    // The `NiPointer` pointer member: init, assign, release.
    e.register(0x0063_3c90, |e, a| {
        log(e, 0x633c90, a[0]);
        log(e, 0x633c90 + 1, a[1]);
        e.mem.set_u32(a[0], a[1]);
        ret(0)
    });
    e.register(0x006e_5cc0, |e, a| {
        log(e, 0x6e5cc0, a[0]);
        log(e, 0x6e5cc0 + 1, a[1]);
        e.mem.set_u32(a[0], e.mem.u32(a[1]));
        ret(0)
    });
    e.register(0x0045_cec0, |e, a| {
        log(e, 0x45cec0, a[0]);
        ret(0)
    });
    // Whether two `NiPointer` slots hold the same pointer.
    e.register(0x004b_0460, |e, a| {
        log(e, 0x4b0460, a[0]);
        ret(u32::from(e.mem.u32(a[0]) == e.mem.u32(a[1])))
    });
    // The holder's mesh test.
    // The navmesh sort key of an element: its `eType`.
    // The capacity to shrink to: half the capacity.
    e.register(0x0086_9600, |e, a| {
        log(e, 0x869600, a[0]);
        ret(e.mem.u32(a[0] + 0xc) >> 1)
    });
    // `qsort(base, count, 16, compare)`: an insertion sort calling the comparison.
    e.register(0x00ec_6f20, |e, a| {
        log(e, 0xec6f20, a[0]);
        log(e, 0xec6f20 + 1, a[1]);
        let base = a[0];
        let count = a[1];
        let compare = a[3];
        let mut i = 1u32;
        while i < count {
            let mut j = i;
            while j > 0 {
                let prev = base + (j - 1) * 0x10;
                let cur = base + j * 0x10;
                let order = e.call(compare, &[prev, cur]).i32();
                if order <= 0 {
                    break;
                }
                for k in 0..4u32 {
                    let v = e.mem.u32(prev + 4 * k);
                    e.mem.set_u32(prev + 4 * k, e.mem.u32(cur + 4 * k));
                    e.mem.set_u32(cur + 4 * k, v);
                }
                j -= 1;
            }
            i += 1;
        }
        ret(0)
    });
    // The manager, the timer step and the processed-task queue.
    e.register(0x0048_3710, |e, a| {
        log(e, 0x483710, a[0]);
        ret(0)
    });
    // The debug scope guard.
    e.register(0x0040_4eb0, |e, a| {
        log(e, 0x404eb0, a[0]);
        ret(0)
    });
    e.register(0x0040_4ee0, |e, a| {
        log(e, 0x404ee0, a[0]);
        ret(0)
    });
    // The allocator, the `NavMesh` constructor and the holder from a mesh.
    e.register(0x00aa_13e0, |e, a| ret(e.mem.alloc(a[0])));
    e.register(0x0046_4fc0, |e, a| {
        log(e, 0x464fc0, a[0]);
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    // The finishing step's callees.
    e.register(0x0059_bb30, |e, a| {
        log(e, 0x59bb30, a[0]);
        ret(e.mem.u32(CASE_BLK + 0x88))
    });
    e.register(0x0070_ec90, |e, a| {
        log(e, 0x70ec90, a[0]);
        ret(CASE_BLK + 0x90)
    });
    e.register(0x0046_9500, |e, a| {
        log(e, 0x469500, a[0]);
        log(e, 0x469500 + 1, a[1]);
        ret(0)
    });
    e.register(0x0069_bb00, |e, a| {
        log(e, 0x69bb00, a[0]);
        log(e, 0x69bb00 + 1, a[1]);
        ret(0)
    });
    e.register(0x005a_8040, |e, a| {
        log(e, 0x5a8040, a[0]);
        log(e, 0x5a8040 + 1, a[1]);
        e.mem.set_u32(a[0] + 0x54, a[1]);
        ret(0)
    });
}

/// An operation record: the obstacle pointer in `spObstacle`, the type, the result and the
/// navmesh holder word.
fn obt_operation(e: &mut Engine, obstacle: u32, kind: u32, result: u32, mesh: u32) -> u32 {
    let op = e.mem.alloc(0x10);
    e.mem.set_u32(op, obstacle);
    e.mem.set_u32(op + 4, kind);
    e.mem.set_u32(op + 8, result);
    e.mem.set_u32(op + 0xc, mesh);
    op
}

/// An operations array holding the records.
fn obt_operations(e: &mut Engine, records: &[u32]) -> u32 {
    let data = e.mem.alloc(0x10 * records.len().max(1) as u32);
    for (i, r) in records.iter().enumerate() {
        let bytes = e.mem.bytes(*r, 0x10);
        e.mem.write(data + 0x10 * i as u32, &bytes);
    }
    array(e, data, records.len() as u32, records.len().max(1) as u32)
}

/// An obstacle task: `pInfo` at +0x18, the operations array's header inline at +0x24 (vtable
/// `0106c8d4`) and the two portal-swap array headers inline at +0x34 and +0x44.
fn obt_task(e: &mut Engine, info: u32) -> u32 {
    let t = e.mem.alloc(0x58);
    e.mem.set_u32(t + 0x18, info);
    e.mem.set_u32(t + 0x24, 0x0106_c8d4);
    let vt = vtable(e);
    for off in [0x34, 0x44] {
        e.mem.set_u32(t + off, vt);
    }
    t
}

/// Fills the task's inline operations array at +0x24 with the records.
fn obt_task_operations(e: &mut Engine, task: u32, records: &[u32]) {
    let data = e.mem.alloc(0x10 * records.len().max(1) as u32);
    for (i, r) in records.iter().enumerate() {
        let bytes = e.mem.bytes(*r, 0x10);
        e.mem.write(data + 0x10 * i as u32, &bytes);
    }
    e.mem.set_u32(task + 0x24 + 4, data);
    e.mem.set_u32(task + 0x24 + 8, records.len() as u32);
    e.mem
        .set_u32(task + 0x24 + 0xc, records.len().max(1) as u32);
}

fn obt_obstacle(e: &mut Engine, pointer: u32) -> u32 {
    let slot = e.mem.alloc(4);
    e.mem.set_u32(slot, pointer);
    slot
}

#[test]
fn obt_add_operation() {
    Diff::new(entry!(
        0x006c_7a30,
        obstacle::add_operation(Ptr, u32, u32) -> bool
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .by(obstacle_families)
    .goes_by_address(&[0x00ec_7230, 0x0046_4ff0])
    .plain(0x006c_7a30)
    .by(loc_mesh_branch)
    .inputs(&[
        Input::Of(&[0x10, 0x11, 0x20, 0x21, 0x30, 0x40, 0x50, 0]),
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        obt_stubs(e);
        let w = world(e);
        let info = loc_info(e, w.mesh, false, 0, &[]);
        let obstacle_ptr = e.mem.alloc(0x20);
        e.mem.set_u32(obstacle_ptr + 8, 0);
        let slot = obt_obstacle(e, obstacle_ptr);
        // A queued add of the same obstacle, to be removed by a remove operation.
        let queued_add = obt_operation(e, obstacle_ptr, 0x11, 1, w.mesh);
        // Another operation of the same obstacle.
        let queued_other = obt_operation(e, obstacle_ptr, 0x30, 1, w.mesh);
        let task = obt_task(e, info);
        let records = match case.word(1) {
            0 => Vec::new(),
            1 => vec![queued_add],
            2 => vec![queued_add, queued_other],
            _ => {
                let different = e.mem.alloc(0x20);
                let operation = obt_operation(e, different, 0x40, 9, w.mesh);
                e.mem.set_u32(info + 0x54, 0);
                vec![operation, queued_add, queued_other]
            }
        };
        obt_task_operations(e, task, &records);
        vec![task, slot, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn obt_operation_new() {
    Diff::new(entry!(
        0x006c_7d70,
        obstacle::operation_new(Ptr, u32, u32, u32) -> Ptr
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .by(obstacle_families)
    .plain(0x006c_7d70)
    .by(loc_mesh_branch)
    .inputs(&[Input::Of(&[0x10, 0x21, 0x40])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        obt_stubs(e);
        let obstacle_ptr = e.mem.alloc(0x20);
        let slot = obt_obstacle(e, obstacle_ptr);
        let holder = e.mem.alloc(4);
        e.mem.set_u32(holder, 0x9000);
        vec![e.mem.alloc(0x10), slot, case.word(0), holder]
    })
    .run()
    .assert_same();
}

#[test]
fn obt_operation_dtor() {
    Diff::new(entry!(0x006c_7e00, obstacle::operation_dtor(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .by(obstacle_families)
        .plain(0x006c_7e00)
        .by(loc_mesh_branch)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            stand_ins(e);
            loc_stubs(e);
            obt_stubs(e);
            let obstacle = e.mem.alloc(0x20);
            let op = obt_operation(e, obstacle, 0x11, 0, 0x9000);
            vec![op]
        })
        .run()
        .assert_same();
}

#[test]
fn obt_compare_operations() {
    Diff::new(entry!(
        0x006c_7e60,
        obstacle::compare_operations(u32, u32) -> i32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .by(obstacle_families)
    .plain(0x006c_7e60)
    .by(loc_mesh_branch)
    .inputs(&[
        Input::Of(&[0x10, 0x11, 0x20, 0x21, 0x30, 0x40, 0x50]),
        Input::Of(&[0x10, 0x11, 0x20, 0x21, 0x30, 0x40, 0x50]),
        Input::Flag,
    ])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        obt_stubs(e);
        let obstacle_a = e.mem.alloc(0x20);
        let inner_a = e.mem.alloc(0xc);
        e.mem.set_u32(obstacle_a + 8, inner_a);
        e.mem.set_u32(inner_a + 8, 0x10 + case.word(0));
        let obstacle_b = e.mem.alloc(0x20);
        let inner_b = e.mem.alloc(0xc);
        e.mem.set_u32(obstacle_b + 8, inner_b);
        e.mem.set_u32(inner_b + 8, 0x20);
        e.register(0x0069_95c0, |e, a| ret(e.mem.u32(a[1] + 8)));
        let holder = if case.word(2) == 0 { 0 } else { 0x9000 };
        let first = obt_operation(e, obstacle_a, case.word(0), 0x1e, holder);
        let second = obt_operation(e, obstacle_b, case.word(1), 0x4d, 0x9000);
        vec![first, second]
    })
    .run()
    .assert_same();
}

#[test]
fn obt_sort_operations() {
    Diff::new(entry!(0x006c_8150, obstacle::sort_operations(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .by(obstacle_families)
        .plain(0x006c_8150)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            stand_ins(e);
            loc_stubs(e);
            obt_stubs(e);
            let w = world(e);
            let info = loc_info(e, w.mesh, false, 0, &[]);
            let obstacle = e.mem.alloc(0x20);
            let records = [
                obt_operation(e, obstacle, 0x40, 0, 0),
                obt_operation(e, obstacle, 0x21, 0, w.mesh),
                obt_operation(e, obstacle, 0x30, 0, 0),
                obt_operation(e, obstacle, 0x10, 0, w.mesh),
            ];
            let task = obt_task(e, info);
            obt_task_operations(e, task, &records);
            vec![task]
        })
        .run()
        .assert_same();
}

#[test]
fn obt_process() {
    Diff::new(entry!(0x006c_8170, obstacle::process(Ptr)))
        .goes_by_address(LOCKFREE_HELPERS)
        .by(obstacle_families)
        .family_with_doubles(&engine_typed::forms::FORMS)
        .local_at(0x0040_4eb0, 0, 4)
        .local_at(0x0040_4ee0, 0, 4)
        .local_at(0x0046_4fc0, 0, 4)
        .local_at(0x0042_f4c0, 1, 4)
        .local_at(0x0042_fa40, 0, 4)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, case| {
            stand_ins(e);
            loc_stubs(e);
            obt_stubs(e);
            let mode = case.word(0);
            let succeeds = case.word(1) != 0;
            let source = e.mem.alloc(0x108);
            let new = e.mem.alloc(0x108);
            e.mem.set_u32(new + 0x1c, 3);
            let initial = loc_info(e, source, false, 0, &[]);
            let after = loc_info(e, new, false, 0, &[]);
            let task = obt_task(e, initial);
            let manager = e.mem.alloc(0x1a4);
            e.register_double(0x006c_0720, move |_, _| ret(manager));
            e.register_double(0x0069_ad00, move |e, a| {
                assert_eq!(a[0], initial);
                e.mem.set_u32(a[1], source);
                ret(u32::from(mode != 1))
            });
            e.register_double(0x00aa_13e0, move |_, a| {
                assert_eq!(a[0], 0x108);
                ret(if mode == 3 { 0 } else { new })
            });
            e.register(0x0068_eb80, |_, a| ret(a[0]));
            e.register_double(0x0069_42e0, move |e, a| {
                assert_eq!(a[0], source);
                assert_eq!(e.mem.u32(a[1]), if mode == 3 { 0 } else { new });
                ret(0)
            });
            e.register(0x006c_8980, |_, _| ret(0));
            let object = e.mem.alloc(0x20);
            let handle = e.mem.alloc(0x10);
            let key = 0x1234_abcd;
            e.mem.set_u32(object + 8, handle);
            e.mem.set_u32(handle + 8, key);
            let kinds = [0x11, 0x21, 0x30, 0x40, 0x50];
            let records: Vec<_> = kinds
                .into_iter()
                .map(|kind| obt_operation(e, object, kind, 0x61, 0))
                .collect();
            let count = match mode {
                0 => 1,
                1 | 2 => records.len(),
                _ => 0,
            };
            obt_task_operations(e, task, &records[..count]);
            for (addr, kind) in [
                (0x0069_8f40, 0x11),
                (0x0069_8fc0, 0x21),
                (0x0069_97e0, 0x30),
                (0x0069_9a30, 0x40),
            ] {
                e.register_double(addr, move |e, a| {
                    assert_eq!(a[0], new);
                    if kind < 0x30 {
                        assert_eq!(e.mem.u32(a[1] + 4), kind);
                        assert_eq!(a[2], task + 0x34);
                    } else {
                        assert_eq!(a[1], key);
                        if kind == 0x30 {
                            assert_eq!(a[2], object);
                        }
                    }
                    log(e, addr, kind);
                    ret(0x100 | u32::from(succeeds))
                });
            }
            e.register_double(0x006a_1440, move |e, a| {
                e.mem.set_u32(task + 0x18, after);
                ret(e.mem.u32(a[0] + 4) + 12 * a[1])
            });
            for (offset, swaps) in [(0x44, 1), (0x34, 3)] {
                let storage = e.mem.alloc(12 * swaps);
                e.mem.set_u32(storage, 0x6b6b_6b6b);
                embed_array(
                    e,
                    task + offset,
                    storage,
                    if mode == 2 { swaps } else { 0 },
                    swaps,
                );
            }
            e.register_double(0x006c_4f70, move |e, a| {
                assert_eq!(a, &[manager, task]);
                let data = e.mem.u32(task + 0x28);
                for i in 0..count {
                    let result = if mode == 1 {
                        1
                    } else if i == 4 {
                        0x61
                    } else {
                        u32::from(!succeeds)
                    };
                    assert_eq!(e.mem.u32(data + 0x10 * i as u32 + 8), result);
                }
                if mode == 2 {
                    for (offset, swaps) in [(0x44, 1), (0x34, 3)] {
                        let storage = e.mem.u32(task + offset + 4);
                        for index in 0..swaps {
                            assert_eq!(e.mem.u32(storage + 12 * index), after);
                        }
                    }
                }
                ret(0)
            });
            vec![task]
        })
        .run()
        .assert_same();
}

#[test]
fn obt_finish() {
    Diff::new(entry!(0x006c_85e0, obstacle::finish(Ptr) -> bool))
        .goes_by_address(LOCKFREE_HELPERS)
        .by(obstacle_families)
        .goes_by_address(&[0x0048_5c10])
        .plain(0x006c_85e0)
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family_with_doubles(&engine_typed::multibound::MULTIBOUND)
        .family_with_doubles(&engine_typed::io_tasks::IO_TASKS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            stand_ins(e);
            loc_stubs(e);
            obt_stubs(e);
            e.register(0x0048_5c10, |e, a| {
                e.mem.set_u32(a[0] + 0xc, a[1]);
                ret(0)
            });
            let w = world(e);
            let info = loc_info(e, w.mesh, false, 0, &[]);
            e.mem.set_u32(
                CASE_BLK + 0x88,
                if case.word(0) == 3 {
                    CASE_BLK + 0x80
                } else {
                    0
                },
            ); // the owner
            let record = obt_operation(e, 0, 0x11, u32::from(!matches!(case.word(0), 0 | 3)), 0);
            let task = obt_task(e, info);
            obt_task_operations(e, task, &[record]);
            e.mem.set_u32(task + 0x1c, w.mesh); // `spSrcMesh`
            e.mem.set_u32(task + 0x20, w.other); // `spNewNavMesh`
            if case.word(0) == 2 {
                // No source mesh: false.
                e.mem.set_u32(task + 0x1c, 0);
            }
            if case.word(0) == 4 {
                // `bPortalModified` set: applied at once.
                e.mem.set_u8(task + 0x54, 1);
                e.mem.set_u32(task + 0x1c, w.mesh);
            }
            if case.word(0) == 1 {
                // No new mesh: false.
                e.mem.set_u32(task + 0x20, 0);
            }
            vec![task]
        })
        .run()
        .assert_same();
}

#[test]
fn obt_array_push_operation() {
    Diff::new(entry!(
        0x006c_8810,
        obstacle::array_push_operation(Ptr, Ptr) -> u32
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .by(obstacle_families)
    .plain(0x006c_8810)
    .by(loc_mesh_branch)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        stand_ins(e);
        loc_stubs(e);
        obt_stubs(e);
        let obstacle = e.mem.alloc(0x20);
        let value = obt_operation(e, obstacle, 0x21, 1, 0x9000);
        // Case 0: an empty array; case 1: one element, so the push grows.
        let existing = obt_operation(e, obstacle, 0x10, 0, 0);
        let operations = if case.word(0) == 0 {
            obt_operations(e, &[])
        } else {
            obt_operations(e, &[existing])
        };
        vec![operations, value]
    })
    .run()
    .assert_same();
}

#[test]
fn obt_array_remove() {
    Diff::new(entry!(0x006c_8860, obstacle::array_remove(Ptr, u32, bool)))
        .goes_by_address(LOCKFREE_HELPERS)
        .by(obstacle_families)
        .goes_by_address(&[0x00ec_7230])
        .plain(0x006c_8860)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2, 3]), Input::Flag])
        .setup(|e, case| {
            stand_ins(e);
            loc_stubs(e);
            obt_stubs(e);
            let obstacle = e.mem.alloc(0x20);
            let records = [
                obt_operation(e, obstacle, 0x10, 0, 0),
                obt_operation(e, obstacle, 0x20, 1, 0),
                obt_operation(e, obstacle, 0x30, 0, 0),
                obt_operation(e, obstacle, 0x40, 1, 0),
            ];
            // A large capacity so the shrink test is false for the in-place cases.
            let data = e.mem.alloc(0x10 * 7);
            for (i, r) in records.iter().enumerate() {
                let bytes = e.mem.bytes(*r, 0x10);
                e.mem.write(data + 0x10 * i as u32, &bytes);
            }
            let operations = array(e, data, 4, if case.word(0) == 2 { 0x1000 } else { 4 });
            vec![operations, case.word(1), u32::from(case.word(2) != 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn obt_array_sort() {
    Diff::new(entry!(0x006c_8980, obstacle::array_sort(Ptr, u32)))
        .goes_by_address(LOCKFREE_HELPERS)
        .by(obstacle_families)
        .plain(0x006c_8980)
        .inputs(&[Input::Of(&[0, 1, 4])])
        .setup(|e, case| {
            stand_ins(e);
            loc_stubs(e);
            obt_stubs(e);
            let obstacle = e.mem.alloc(0x20);
            let records = [
                obt_operation(e, obstacle, 0x40, 0, 0),
                obt_operation(e, obstacle, 0x30, 0, 0),
                obt_operation(e, obstacle, 0x21, 0, 0),
                obt_operation(e, obstacle, 0x11, 0, 0),
            ];
            vec![
                obt_operations(e, &records[..case.word(0) as usize]),
                0x006c_7e60,
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn obt_operation_assign() {
    Diff::new(entry!(
        0x006c_89e0,
        obstacle::operation_assign(Ptr, Ptr) -> Ptr
    ))
    .goes_by_address(LOCKFREE_HELPERS)
    .by(obstacle_families)
    .plain(0x006c_89e0)
    .by(loc_mesh_branch)
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        stand_ins(e);
        loc_stubs(e);
        obt_stubs(e);
        let obstacle = e.mem.alloc(0x20);
        let other = obt_operation(e, obstacle, 0x21, 1, 0x9000);
        vec![e.mem.alloc(0x10), other]
    })
    .run()
    .assert_same();
}

#[test]
fn obt_array_clear() {
    Diff::new(entry!(0x006c_8a30, obstacle::array_clear(Ptr, bool)))
        .goes_by_address(LOCKFREE_HELPERS)
        .by(obstacle_families)
        .plain(0x006c_8a30)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            stand_ins(e);
            loc_stubs(e);
            obt_stubs(e);
            let obstacle = e.mem.alloc(0x20);
            let records = [obt_operation(e, obstacle, 0x10, 0, 0)];
            let operations = if case.word(0) == 0 {
                obt_operations(e, &records)
            } else {
                array(e, 0, 0, 0)
            };
            vec![operations, u32::from(case.word(1) != 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn obt_array_init() {
    Diff::new(entry!(0x006c_8c70, obstacle::array_init(Ptr, u32, u32)))
        .goes_by_address(LOCKFREE_HELPERS)
        .by(obstacle_families)
        .plain(0x006c_8c70)
        .by(loc_mesh_branch)
        .inputs(&[Input::Of(&[0, 4, 8]), Input::Of(&[0, 2])])
        .setup(|e, case| {
            stand_ins(e);
            loc_stubs(e);
            obt_stubs(e);
            // The array's vtable slot 1 allocates the buffer when the capacity is not zero.
            vec![array(e, 0, 0, 0), case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}
