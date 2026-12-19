//! Queued tasks share counted links, but only the last departing parent cancels the children.
use super::{ret, COMPARE_EXCHANGE, DECREMENT, INCREMENT, VT_FN};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::lockfree::{queued_files, LOCKFREE};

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
        e.mem.set_u32(count, e.mem.u32(count) - 1);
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
