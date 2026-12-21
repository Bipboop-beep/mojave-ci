//! Queued tasks share counted links, but only the last departing parent cancels the children.
use super::{ret, COMPARE_EXCHANGE, DECREMENT, INCREMENT, VT_FN};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::lockfree::{queued_files, retirement, task_map, LOCKFREE};

const TABLE: u32 = 0x010c_14fc;
const TASK: u32 = 0x0300_0000;
const MANAGER: u32 = TASK + 0x100;
const FIRST: u32 = TASK + 0x200;
const SECOND: u32 = TASK + 0x300;
const THIRD: u32 = TASK + 0x400;
const PARENTS: u32 = TASK + 0x500;
const CHILDREN: u32 = TASK + 0x600;
const NAME: u32 = TASK + 0x700;

const TASK_CALLS: &[u32] = &[
    0x0044_ac40,
    0x0044_0540,
    0x0044_dd60,
    0x0042_fb60,
    0x00ec_6130,
    0x00ec_65a6,
    0x00af_4250,
    0x00af_d270,
    0x00af_6540,
    0x00af_6340,
    0x00af_df20,
];

fn array(e: &mut Engine, base: u32, entries: &[u32], capacity: u32) {
    let data = if capacity == 0 {
        0
    } else {
        e.mem.alloc(capacity * 4)
    };
    for (i, &item) in entries.iter().enumerate() {
        e.mem.set_u32(data + 4 * i as u32, item);
    }
    e.mem.set_u32(base, TABLE);
    e.mem.set_u32(base + 4, data);
    e.mem.set_u32(base + 8, entries.len() as u32);
    e.mem.set_u32(base + 12, capacity);
}

fn world(e: &mut Engine) {
    e.map(TASK, 4096);
    e.map(0x0120_2000, 4096);
    e.mem.set_u32(0x0120_2d94, 17);
    e.mem.set_u32(0x0120_2d98, MANAGER);
    let context = e.tls() + 0x2b4;
    e.mem.set_u32(context, 0x91);
    let table = TASK + 0x800;
    for at in [TASK, MANAGER, FIRST, SECOND, THIRD] {
        e.mem.set_u32(at, table);
        e.mem.set_u32(at + 8, 5);
    }
    for at in [TABLE, 0x010c_14e8, 0x010c_1510] {
        e.put_vtable(at, &[VT_FN, VT_FN + 4, VT_FN + 8, VT_FN + 12]);
    }
    for slot in [0x1c, 0x24, 0x48] {
        e.mem.set_u32(table + slot, VT_FN + slot);
        e.register(VT_FN + slot, |e, a| {
            e.mem.set_u32(a[0] + 0x34, a[1]);
            ret(0)
        });
    }
    e.register(VT_FN, |e, a| {
        assert_eq!(a[1], 1);
        e.mem.set_u32(a[0], 0);
        ret(0)
    });
    e.register(VT_FN + 4, |e, a| {
        let data = e.mem.alloc(4 * a[1]);
        e.mem.write(data, &vec![0x6b; 4 * a[1] as usize]);
        ret(data)
    });
    e.register(VT_FN + 8, |_, _| ret(0));
    e.register(VT_FN + 12, |e, a| {
        let data = e.mem.alloc(a[2] * 4);
        for i in 0..e.mem.u32(a[0] + 8) {
            e.mem.set_u32(data + i * 4, e.mem.u32(a[1] + i * 4));
        }
        ret(data)
    });
    e.register(0x0042_fb60, |e, a| {
        for i in 0..a[3] {
            e.mem.set_u32(a[1] + 4 * i, e.mem.u32(a[2] + 4 * i));
        }
        ret(0)
    });
    e.register(0x0044_0540, |e, a| {
        e.mem.set_u32(a[0] + 4, a[1]);
        ret(a[0])
    });
    e.register(0x00aa_3e40, |e, a| ret(e.mem.alloc(a[1])));
    e.register(0x00aa_4060, |_, _| ret(0));
    e.register(INCREMENT, |e, a| {
        let n = e.mem.u32(a[0]) + 1;
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(DECREMENT, |e, a| {
        let n = e.mem.u32(a[0]) - 1;
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(0x0044_dd60, |e, a| {
        let count = a[0] + 8;
        e.mem.set_u32(count, e.mem.u32(count).wrapping_sub(1));
        ret(0)
    });
    e.register(COMPARE_EXCHANGE, |e, a| {
        let old = e.mem.u32(a[0]);
        if old == a[2] {
            e.mem.set_u32(a[0], a[1]);
        }
        ret(old)
    });
    e.register(0x0044_ac40, |e, a| {
        e.mem.set_u32(a[1] + 0x38, a[2]);
        ret(0)
    });
    e.register(0x00c3_df40, |e, a| {
        e.mem.set_u32(a[1] + 4, a[2]);
        ret(0)
    });
}

fn links(e: &mut Engine, mask: u32) {
    world(e);
    if mask & 1 != 0 {
        e.mem.set_u32(TASK + 0x1c, FIRST);
    }
    if mask & 2 != 0 {
        let parents = &[SECOND, THIRD][..if mask & 8 != 0 { 1 } else { 2 }];
        array(e, PARENTS, parents, 4);
        e.mem.set_u32(TASK + 0x24, PARENTS);
    }
    if mask & 4 != 0 {
        array(e, CHILDREN, &[FIRST, 0, THIRD], 4);
        e.mem.set_u32(TASK + 0x20, CHILDREN);
    }
}

fn file(e: &mut Engine, mode: u32) {
    world(e);
    e.mem.write(NAME, b"unit.nif\0");
    if mode & 1 != 0 {
        e.mem.set_u32(TASK + 0x28, NAME);
    }
    if mode & 2 != 0 {
        e.mem.set_u32(TASK + 0x2c, FIRST);
    }
    e.register(0x00ec_6130, |_, _| ret(8));
    e.register(0x00ec_65a6, |e, a| {
        assert_eq!(a[2], NAME);
        e.mem.write(a[0], b"unit.nif\0");
        ret(0)
    });
    e.register(0x00af_4250, |e, a| {
        e.mem.write(a[1], b"data/unit.nif\0");
        ret(0)
    });
    e.register(0x00af_d270, |e, a| {
        e.mem.set_u32(a[1], 0x1234);
        e.mem.set_u32(a[2], 0x5678);
        ret(0)
    });
    e.register(0x00af_6540, |e, a| {
        assert_eq!(e.mem.u32(a[2]), 0x5678);
        ret(SECOND)
    });
    e.register(0x00af_6340, |_, a| ret(if a[0] == 0 { 0 } else { THIRD }));
    e.register(0x00af_df20, |e, a| {
        assert_ne!(e.mem.u8(a[0]), 0);
        ret(SECOND)
    });
}

#[test]
fn array_lifetime() {
    Diff::new(entry!(0x00c3_c4e0, queued_files::new_children(u32) -> u32))
        .family(&LOCKFREE)
        .goes_by_address(TASK_CALLS)
        .setup(|e, _| {
            world(e);
            e.mem.write(TASK, &[0x6b; 20]);
            vec![TASK]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_c540, queued_files::new_parents(u32) -> u32))
        .family(&LOCKFREE)
        .goes_by_address(TASK_CALLS)
        .setup(|e, _| {
            world(e);
            e.mem.write(TASK, &[0x6b; 20]);
            vec![TASK]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_c520, queued_files::destroy_children(u32)))
        .family(&LOCKFREE)
        .goes_by_address(TASK_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            world(e);
            if c.word(0) != 0 {
                array(e, TASK, &[FIRST, 0, SECOND], 4);
            }
            vec![TASK]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_c570, queued_files::destroy_parents(u32)))
        .family(&LOCKFREE)
        .goes_by_address(TASK_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            world(e);
            if c.word(0) != 0 {
                array(e, TASK, &[FIRST, 0, SECOND], 4);
            }
            vec![TASK]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_d930, queued_files::destroy_array(u32)))
        .family(&LOCKFREE)
        .goes_by_address(TASK_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            world(e);
            if c.word(0) != 0 {
                array(e, TASK, &[FIRST, 0, SECOND], 4);
            }
            vec![TASK]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_d780, queued_files::init_array(u32, u32, u32)))
        .family(&LOCKFREE)
        .goes_by_address(TASK_CALLS)
        .inputs(&[Input::Of(&[0, 1, 5]), Input::Of(&[0, 3])])
        .setup(|e, c| {
            world(e);
            array(e, TASK, &[FIRST], 1);
            vec![TASK, c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_d980, queued_files::clear(u32, u32)))
        .family(&LOCKFREE)
        .goes_by_address(TASK_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 0x100])])
        .setup(|e, c| {
            world(e);
            match c.word(0) {
                0 => array(e, TASK, &[], 0),
                1 => array(e, TASK, &[], 2),
                _ => array(e, TASK, &[FIRST, 0, THIRD], 4),
            }
            vec![TASK, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn growth_and_unordered_removal() {
    Diff::new(entry!(
        0x00c3_d870,
        queued_files::resize_links(u32, u32, u32)
    ))
    .family(&LOCKFREE)
    .goes_by_address(TASK_CALLS)
    .inputs(&[Input::Of(&[0, 2, 5])])
    .setup(|e, c| {
        world(e);
        let n = c.word(0);
        if n == 0 {
            array(e, TASK, &[], 0);
        } else {
            array(e, TASK, &[FIRST, THIRD], n);
        }
        vec![TASK, 11, 2]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00c3_d6c0, queued_files::add_index(u32) -> u32))
        .family(&LOCKFREE)
        .goes_by_address(TASK_CALLS)
        .inputs(&[Input::Of(&[0, 2, 0x400, 0x401])])
        .setup(|e, c| {
            world(e);
            let n = c.word(0);
            array(e, TASK, &[], n);
            e.mem.set_u32(TASK + 8, n);
            vec![TASK]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_d4f0, queued_files::append(u32, u32) -> u32))
        .family(&LOCKFREE)
        .goes_by_address(TASK_CALLS)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, SECOND])])
        .setup(|e, c| {
            world(e);
            let n = c.word(0);
            array(e, TASK, if n == 0 { &[] } else { &[FIRST] }, n);
            e.mem.set_u32(NAME, c.word(1));
            vec![TASK, NAME]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_d5e0, queued_files::remove_at(u32, u32, u32)))
        .family(&LOCKFREE)
        .goes_by_address(TASK_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            array(e, TASK, &[FIRST, 0, SECOND, THIRD], 5);
            vec![TASK, c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn task_lifetime() {
    Diff::new(entry!(0x00c3_c590, queued_files::construct(u32, u32) -> u32))
        .family(&LOCKFREE)
        .goes_by_address(TASK_CALLS)
        .setup(|e, _| {
            world(e);
            e.mem.write(TASK, &[0x6b; 48]);
            vec![TASK, 7]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_ce60, queued_files::construct_entry(u32, u32) -> u32))
        .family(&LOCKFREE)
        .goes_by_address(TASK_CALLS)
        .setup(|e, _| {
            world(e);
            e.mem.write(TASK, &[0x6b; 48]);
            vec![TASK, 7]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_c620, queued_files::destroy(u32)))
        .family(&LOCKFREE)
        .goes_by_address(TASK_CALLS)
        .inputs(&[Input::Of(&[0, 1, 6, 7])])
        .setup(|e, c| {
            links(e, c.word(0));
            e.mem.set_u32(TASK + 0x28, NAME);
            vec![TASK]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_cea0, queued_files::destroy_entry(u32)))
        .family(&LOCKFREE)
        .goes_by_address(TASK_CALLS)
        .inputs(&[Input::Of(&[0, 1, 6, 7])])
        .setup(|e, c| {
            links(e, c.word(0));
            e.mem.set_u32(TASK + 0x28, NAME);
            vec![TASK]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_c700, queued_files::add_child(u32, u32)))
        .family(&LOCKFREE)
        .goes_by_address(TASK_CALLS)
        .inputs(&[Input::Of(&[0, 4]), Input::Of(&[0, SECOND])])
        .setup(|e, c| {
            links(e, c.word(0));
            vec![TASK, c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_c7e0, queued_files::add_parent(u32, u32)))
        .family(&LOCKFREE)
        .goes_by_address(TASK_CALLS)
        .inputs(&[Input::Of(&[0, 2]), Input::Of(&[FIRST, THIRD])])
        .setup(|e, c| {
            links(e, c.word(0));
            vec![TASK, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn failed_link_allocation_passes_null_to_append() {
    for entry in [
        entry!(0x00c3_c700, queued_files::add_child(u32, u32)),
        entry!(0x00c3_c7e0, queued_files::add_parent(u32, u32)),
    ] {
        Diff::new(entry)
            .family_with_doubles(&LOCKFREE)
            .goes_by_address(TASK_CALLS)
            .setup(|e, _| {
                world(e);
                e.register(0x00aa_3e40, |_, _| ret(0));
                // Stop at append: the real call would dereference the null array.
                e.register(0x00c3_d4f0, |e, a| {
                    assert_eq!(a[0], 0);
                    let file = e.mem.u32(a[1]);
                    e.mem.set_u32(file + 0x34, 1);
                    ret(0)
                });
                vec![TASK, FIRST]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn wait_for_children_before_notifying_parents() {
    Diff::new(entry!(0x00c3_c930, queued_files::check_finished(u32)))
        .family(&LOCKFREE)
        .goes_by_address(TASK_CALLS)
        .inputs(&[
            Input::Of(&[0, 1, 2, 7]),
            Input::Of(&[3, 4, u32::MAX]),
            Input::Of(&[2, 3]),
        ])
        .setup(|e, c| {
            links(e, c.word(0));
            e.mem.set_u32(TASK + 12, c.word(1));
            e.mem.set_u32(CHILDREN + 16, c.word(2));
            vec![TASK]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_cae0, queued_files::requeue(u32, u32)))
        .family(&LOCKFREE)
        .goes_by_address(TASK_CALLS)
        .inputs(&[Input::Of(&[0, 4])])
        .setup(|e, c| {
            links(e, c.word(0));
            vec![TASK, 17]
        })
        .goes_by_address(&[0x00c3_df40])
        .run()
        .assert_same();
}

#[test]
fn cancel_one_parent_or_the_entire_tree() {
    Diff::new(entry!(0x00c3_cb70, queued_files::cancel(u32, u32, u32)))
        .family(&LOCKFREE)
        .goes_by_address(TASK_CALLS)
        .inputs(&[
            Input::Of(&[0, 1, 2, 4, 7, 14]),
            Input::Of(&[1, 5]),
            Input::Of(&[0, FIRST, SECOND, THIRD]),
        ])
        .setup(|e, c| {
            links(e, c.word(0));
            e.mem.set_u32(TASK + 12, 9);
            vec![TASK, c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn file_entry_and_archive_fallback() {
    Diff::new(entry!(0x00c3_cee0, queued_files::set_name(u32, u32)))
        .family(&LOCKFREE)
        .goes_by_address(TASK_CALLS)
        .inputs(&[Input::Of(&[0, NAME])])
        .setup(|e, c| {
            file(e, 0);
            vec![TASK, c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_cf40, queued_files::set_entry(u32, u32)))
        .family(&LOCKFREE)
        .goes_by_address(TASK_CALLS)
        .inputs(&[Input::Of(&[0, THIRD])])
        .setup(|e, c| {
            file(e, 2);
            vec![TASK, c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_d090, queued_files::entry_path(u32, u32, u32)))
        .family(&LOCKFREE)
        .goes_by_address(TASK_CALLS)
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, c| {
            file(e, 1);
            vec![TASK, c.word(0), e.mem.alloc(0x104)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_cf60, queued_files::find_entry(u32, u32)))
        .family(&LOCKFREE)
        .goes_by_address(TASK_CALLS)
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 0x102])])
        .setup(|e, c| {
            file(e, c.word(0));
            vec![TASK, c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_cff0, queued_files::open(u32, u32, u32) -> u32))
        .family(&LOCKFREE)
        .goes_by_address(TASK_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 2])])
        .setup(|e, c| {
            file(e, c.word(0));
            vec![TASK, c.word(1), 0x17]
        })
        .run()
        .assert_same();
}

fn task_map_world(e: &mut Engine, depth: u32, answer: u32) {
    world(e);
    e.mem.set_u32(MANAGER + 0x24, depth);
    e.mem.set_u32(NAME, MANAGER);
    e.register(0x0040_fbf0, |e, a| {
        e.mem.set_u32(a[0], 17);
        e.mem.set_u32(a[0] + 4, e.mem.u32(a[0] + 4) + 1);
        ret(0)
    });
    e.register(0x00c3_f750, |_, _| ret(NAME));
    e.register(VT_FN + 0x24, |_, a| ret((a[1] ^ a[2]) % 23));
    for target in [0x00c3_fe80, 0x00c3_ffb0, 0x00c4_03d0, 0x00c4_0680] {
        e.register_double(target, move |_, _| ret(answer));
    }
}

#[test]
fn task_map_operations() {
    Diff::new(entry!(0x00c3_f160,task_map::find_task(Ptr,u32,u32,u32) -> bool))
        .family(&LOCKFREE)
        .goes_by_address(&[0x0040_fbf0, 0x0044_dd60])
        .inputs(&[Input::Flag, Input::Of(&[0x100, 0x180])])
        .setup(|e, c| {
            task_map_world(e, c.word(0), c.word(1));
            vec![MANAGER, 0x21, 0x32, FIRST]
        })
        .goes_by_address(&[0x00c3_f750, 0x00c3_fe80])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_f1f0,task_map::insert_task(Ptr,u32,u32,u32,u32) -> bool))
        .family(&LOCKFREE)
        .goes_by_address(&[0x0040_fbf0, 0x0044_dd60])
        .inputs(&[Input::Flag, Input::Of(&[0x100, 0x180])])
        .setup(|e, c| {
            task_map_world(e, c.word(0), c.word(1));
            vec![MANAGER, 0x21, 0x32, FIRST, 0x1f2]
        })
        .goes_by_address(&[0x00c3_f750, 0x00c3_ffb0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_f2b0,task_map::remove_task(Ptr,u32,u32) -> bool))
        .family(&LOCKFREE)
        .goes_by_address(&[0x0040_fbf0, 0x0044_dd60])
        .inputs(&[Input::Flag, Input::Of(&[0x100, 0x180])])
        .setup(|e, c| {
            task_map_world(e, c.word(0), c.word(1));
            vec![MANAGER, 0x21, 0x32]
        })
        .goes_by_address(&[0x00c3_f750, 0x00c4_03d0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_f360,task_map::visit_held_task(Ptr,u32,u32) -> bool))
        .family(&LOCKFREE)
        .goes_by_address(&[0x0040_fbf0, 0x0044_dd60])
        .inputs(&[
            Input::Flag,
            Input::Of(&[0x100, 0x180]),
            Input::Of(&[0, SECOND]),
        ])
        .setup(|e, c| {
            task_map_world(e, c.word(0), c.word(1));
            vec![MANAGER, 0x21, c.word(2)]
        })
        .goes_by_address(&[0x00c3_f750, 0x00c4_0680])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_f430,task_map::insert_task_at(Ptr,u32,u32,u32,u32,u32) -> bool))
        .family(&LOCKFREE)
        .goes_by_address(&[0x0040_fbf0, 0x0044_dd60])
        .inputs(&[Input::Flag, Input::Of(&[0x100, 0x180])])
        .setup(|e, c| {
            task_map_world(e, c.word(0), c.word(1));
            vec![MANAGER, 8, 0x21, 0x32, FIRST, 0x1f2]
        })
        .goes_by_address(&[0x00c3_f750, 0x00c3_ffb0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_f4c0,task_map::find_task_unlocked(Ptr,u32,u32,u32) -> bool))
        .family(&LOCKFREE)
        .goes_by_address(&[0x0040_fbf0, 0x0044_dd60])
        .inputs(&[Input::Flag, Input::Of(&[0x100, 0x180])])
        .setup(|e, c| {
            task_map_world(e, c.word(0), c.word(1));
            vec![MANAGER, 0x21, 0x32, FIRST]
        })
        .goes_by_address(&[0x00c3_f750, 0x00c3_fe80])
        .run()
        .assert_same();
}
#[test]
fn task_queue_allocation() {
    Diff::new(entry!(0x00c3_f530,task_map::allocate_task_interface(Ptr,u32) -> u32))
        .family(&LOCKFREE)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(MANAGER + 4, NAME);
            if c.word(0) == 0 {
                e.register(0x00aa_3e40, |_, _| ret(0));
            }
            e.register(0x00c3_fe00, |e, a| {
                let context = e.tls() + 0x2b4;
                assert_eq!(e.mem.u32(context), 6);
                assert_eq!(a[2], NAME + 36);
                ret(a[0])
            });
            vec![MANAGER, 3]
        })
        .goes_by_address(&[0x00c3_fe00])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_da50,queued_files::new_io_manager(Ptr) -> Ptr))
        .family(&LOCKFREE)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            world(e);
            e.mem.write(MANAGER, &[0x6b; 0x84]);
            e.register(0x00c3_e4f0, |e, a| {
                e.mem.set_u32(a[0] + 0x50, NAME);
                e.mem.set_u32(NAME, FIRST);
                ret(a[0])
            });
            if c.word(0) == 0 {
                e.register(0x00aa_3e40, |_, _| ret(0));
            }
            e.register(0x00c3_e8b0, |_, a| ret(a[0]));
            vec![MANAGER]
        })
        .goes_by_address(&[0x00c3_e4f0, 0x00c3_e8b0])
        .run()
        .assert_same();
}

#[test]
fn priority_and_sequence_on_collision() {
    Diff::new(entry!(0x00c3_de80,queued_files::enqueue_io_task(Ptr,Ptr) -> bool))
        .family(&LOCKFREE)
        .goes_by_address(&[0x00ec_77e0, 0x00ec_7810])
        .inputs(&[Input::Of(&[3, 4, 6, u32::MAX]), Input::Of(&[0, 2])])
        .setup(|e, c| {
            world(e);
            let vt = e.mem.u32(TASK);
            e.mem.set_u32(vt + 0x18, VT_FN + 0x18);
            e.register(VT_FN + 0x18, |_, _| ret(0));
            e.mem.set_u32(MANAGER + 0x68, c.word(0));
            e.mem.set_u32(0x0120_2d9c, 0x1_fffe);
            e.mem.set_u64(TASK + 0x10, 0x1234_5678_9a04_beef);
            e.register(0x00ec_77e0, |_, a| {
                ((u64::from(a[0]) | (u64::from(a[1]) << 32)) >> a[2]).into_ret()
            });
            e.register(0x00ec_7810, |_, a| {
                ((u64::from(a[0]) | (u64::from(a[1]) << 32)) << a[2]).into_ret()
            });
            let mut failures = c.word(1);
            e.register_double(0x00c3_fb50, move |_, _| {
                if failures == 0 {
                    ret(1)
                } else {
                    failures -= 1;
                    ret(0x100)
                }
            });
            vec![MANAGER, TASK]
        })
        .goes_by_address(&[0x00c3_fb50])
        .run()
        .assert_same();
}

#[test]
fn task_node_release() {
    Diff::new(entry!(0x00c4_1f40, retirement::retire_map_node(u32, u32)))
        .family(&LOCKFREE)
        .goes_by_address(&[0x0044_dd60, 0x00ec_44d0])
        .inputs(&[Input::Of(&[0, THIRD]), Input::Of(&[1, 2, 3])])
        .setup(|e, c| {
            hazards(e, true, 0, 2);
            e.mem.set_u32(SECOND + 8, 0);
            e.mem.set_u32(MANAGER + 0x10, c.word(1));
            e.mem.set_u32(TASK + 0x1c, SECOND);
            e.mem.set_u32(TASK + 0x20, 1);
            e.mem.set_u32(FIRST + 8, c.word(0));
            vec![TASK, FIRST]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_1fe0, retirement::release_map_node(u32, u32)))
        .family(&LOCKFREE)
        .goes_by_address(&[0x0044_dd60])
        .inputs(&[Input::Of(&[0, THIRD])])
        .setup(|e, c| {
            world(e);
            let table = e.mem.u32(MANAGER);
            e.mem.set_u32(table + 0x28, VT_FN + 0x28);
            e.mem.set_u32(FIRST, 7);
            e.mem.set_u32(FIRST + 4, 11);
            e.mem.set_u32(FIRST + 8, c.word(0));
            e.register(VT_FN + 0x28, |_, a| {
                assert_eq!(a, &[MANAGER, 7, 11]);
                ret(0)
            });
            vec![MANAGER, FIRST]
        })
        .run()
        .assert_same();
}

#[test]
fn per_thread_slots() {
    Diff::new(entry!(0x00c4_2180,retirement::new_slots(u32,u32) -> u32))
        .family(&LOCKFREE)
        .inputs(&[Input::Of(&[0, 3, 0x2000_0000, u32::MAX]), Input::Flag])
        .setup(|e, c| {
            world(e);
            e.mem.write(TASK, &[0x6b; 16]);
            e.mem.write(NAME, &[0x71; 32]);
            let ok = c.word(1) != 0;
            e.register_double(0x00aa_3e40, move |e, a| {
                let context = e.tls() + 0x2b4;
                assert_eq!(e.mem.u32(context), 6);
                ret(if ok && a[1] <= 32 { NAME } else { 0 })
            });
            e.register(0x00fd_f048, |_, _| ret(13));
            vec![TASK, c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_22d0, retirement::drop_slots(u32)))
        .family(&LOCKFREE)
        .inputs(&[Input::Of(&[0, 3])])
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(TASK, c.word(0));
            e.mem.set_u32(TASK + 4, 17);
            e.mem.set_u32(TASK + 8, NAME);
            e.mem.set_u32(NAME + 4, FIRST);
            e.mem.set_u32(NAME + 20, THIRD);
            e.mem.set_u32(FIRST + 12, 0);
            e.mem.set_u32(THIRD + 12, 0);
            e.register(0x00fd_f050, |_, a| {
                assert_eq!(a[0], 17);
                ret(1)
            });
            vec![TASK]
        })
        .run()
        .assert_same();
}

fn hazards(e: &mut Engine, map: bool, count: u32, threads: u32) -> Vec<u32> {
    world(e);
    let (head, size, link, hazards, width) = if map {
        (0x1c, 0x20, 8, 4, 3)
    } else {
        (0x10, 12, 4, 0x10, 2)
    };
    e.mem.set_u32(TASK, MANAGER);
    e.mem.set_u32(MANAGER + 0x14, PARENTS);
    e.mem.set_u32(PARENTS, threads);
    e.mem.set_u32(MANAGER + hazards, NAME);
    e.mem.set_u32(NAME, FIRST);
    e.mem.set_u32(NAME + 4 * (2 * width - 1), THIRD);
    e.mem.set_u32(TASK + size, count);
    e.mem
        .set_u32(TASK + head, if count == 0 { 0 } else { FIRST });
    for (node, next) in [(FIRST, SECOND), (SECOND, THIRD), (THIRD, 0)] {
        e.mem.set_u32(node + link, next);
    }
    e.register(0x00ec_44d0, |e, a| {
        for offset in (0..a[2]).step_by(4) {
            e.mem.set_u32(a[0] + offset, e.mem.u32(a[1] + offset));
        }
        // The readers leave after the snapshot, so a second pass can free the survivors.
        for offset in (0..a[2]).step_by(4) {
            e.mem.set_u32(a[1] + offset, 0);
        }
        ret(a[0])
    });
    let table = e.mem.u32(MANAGER);
    e.mem.set_u32(table + 0x28, VT_FN + 0x28);
    e.register(VT_FN + 0x28, |_, _| ret(0));
    vec![TASK]
}

#[test]
fn retired_map_nodes() {
    Diff::new(entry!(0x00c4_2960, retirement::collect_map(u32)))
        .family(&LOCKFREE)
        .goes_by_address(&[0x00ec_44d0, 0x0044_dd60])
        .inputs(&[Input::Of(&[0, 3]), Input::Of(&[0, 1, 2])])
        .setup(|e, c| hazards(e, true, c.word(0), c.word(1)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_2b40, retirement::drain_map(u32)))
        .family(&LOCKFREE)
        .goes_by_address(&[0x00ec_44d0, 0x0044_dd60])
        .max_calls(80)
        .inputs(&[Input::Of(&[0, 3]), Input::Of(&[0, 1, 2])])
        .setup(|e, c| hazards(e, true, c.word(0), c.word(1)))
        .run()
        .assert_same();
}

#[test]
fn retired_queue_nodes() {
    Diff::new(entry!(0x00c4_2b80, retirement::collect_queue(u32)))
        .family(&LOCKFREE)
        .goes_by_address(&[0x00ec_44d0, 0x0044_dd60])
        .inputs(&[Input::Of(&[0, 3]), Input::Of(&[0, 1, 2])])
        .setup(|e, c| hazards(e, false, c.word(0), c.word(1)))
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_2b60, retirement::drain_queue(u32)))
        .family(&LOCKFREE)
        .goes_by_address(&[0x00ec_44d0, 0x0044_dd60])
        .max_calls(80)
        .inputs(&[Input::Of(&[0, 3]), Input::Of(&[0, 1, 2])])
        .setup(|e, c| hazards(e, false, c.word(0), c.word(1)))
        .run()
        .assert_same();
}

#[test]
fn task_thread_lifetime() {
    Diff::new(entry!(0x00c4_2dd0,retirement::new_thread(u32,u32,u32) -> u32))
        .family(&LOCKFREE)
        .goes_by_address(&[0x00aa_2740])
        .inputs(&[Input::Of(&[0, NAME])])
        .setup(|e, c| {
            world(e);
            e.mem.write(TASK, &[0x6b; 0x30]);
            e.register(0x00fd_f0b4, |_, a| ret(42 + a[1]));
            e.register(0x00fd_f124, |e, a| {
                e.mem.set_u32(a[5], 21);
                ret(0x718)
            });
            e.register(0x00aa_2740, |e, a| {
                assert_eq!(a, &[21, NAME]);
                e.mem.set_u32(TASK + 8, 22);
                ret(0)
            });
            vec![TASK, 9, c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_2da0,retirement::run_thread(u32) -> u32))
        .family(&LOCKFREE)
        .goes_by_address(&[0x00c8_0130])
        .setup(|e, _| {
            world(e);
            let table = e.mem.u32(TASK);
            e.mem.set_u32(table + 4, VT_FN + 0x54);
            e.register(0x00c8_0130, |e, a| {
                e.mem.set_u32(a[0], 37);
                ret(0)
            });
            e.register(VT_FN + 0x54, |e, a| {
                assert_eq!(e.mem.u32(a[0] + 0x24), 37);
                ret(13)
            });
            vec![TASK]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_2f00, retirement::drop_thread(u32)))
        .family(&LOCKFREE)
        .setup(|e, _| {
            world(e);
            e.mem.set_u32(TASK + 4, 27);
            e.mem.set_u32(TASK + 0x10, 31);
            e.mem.set_u32(TASK + 0x1c, 43);
            e.register(0x00fd_f15c, |e, _| {
                e.mem.set_u32(TASK + 4, 28);
                ret(0)
            });
            e.register(0x00fd_f07c, |_, _| ret(1));
            vec![TASK]
        })
        .run()
        .assert_same();
}
