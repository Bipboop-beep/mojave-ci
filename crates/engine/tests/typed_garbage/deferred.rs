use super::configure::Configure;
use super::{block, ret};
use engine_core::typed::diff::Diff;
use engine_core::{
    prelude::*,
    typed::diff::{Diff, Input},
    types::NiTArray,
};
use engine_typed::garbage::{deferred, GARBAGE};
const ARRAY: u32 = 0x0120_2e20;
const BUDGET: u32 = 0x011a_f758;
fn collection(diff: Diff) -> Diff {
    diff.family(&GARBAGE).goes_by_address(&[
        0x0040_fbf0,
        0x0078_d200,
        0x00c4_6270,
        0x00ec_658f,
        0x00ec_5fce,
    ])
}
fn object(e: &mut Engine) -> u32 {
    let table = block(e, 8, &[0, 0x0312_1230]);
    block(e, 12, &[table, 1, 0])
}
fn setup(e: &mut Engine, size: u16, capacity: u16) -> u32 {
    e.map(0x0120_2e00, 0x100);
    e.map(BUDGET, 4);
    e.map(0x011f_4380, 32);
    e.mem.set_u32(BUDGET, 5);
    e.register(0x0312_1230, |e, a| {
        e.mem.set_u32(a[0] + 8, 1);
        ret(0)
    });
    for (address, delta) in [(0x00fd_f1c0, 1), (0x00fd_f1c4, u32::MAX)] {
        e.register_double(address, move |e, a| {
            let count = e.mem.u32(a[0]).wrapping_add(delta);
            e.mem.set_u32(a[0], count);
            ret(count)
        });
    }
    e.register(0x0040_fbf0, |e, a| {
        e.mem.set_u32(a[0], 77);
        let n = e.mem.u32(a[0] + 4);
        e.mem.set_u32(a[0] + 4, n + 1);
        ret(0)
    });
    e.register(0x00ec_658f, |_, _| ret(0));
    e.register(0x00aa_3e40, |e, a| {
        if a[1] > 4096 {
            ret(0)
        } else {
            ret(e.mem.alloc(a[1]))
        }
    });
    e.register(0x00aa_4060, |e, a| {
        e.mem.set_u32(a[1], 0xfefe);
        ret(0)
    });
    e.register(0x00ec_782f, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u32(a[0] + i * a[1], 0);
        }
        ret(0)
    });
    e.register(0x00ec_5fce, |e, a| {
        for i in (0..a[2]).rev() {
            let p = e.mem.u32(a[0] + i * a[1]);
            if p != 0 {
                e.call(0x00fd_f1c4, &[p + 4]);
            }
        }
        ret(0)
    });
    e.register(0x00c4_6270, |e, a| {
        let old = e.mem.u32(a[0]);
        let new = e.mem.u32(a[1]);
        if old != new {
            if old != 0 && e.call(0x00fd_f1c4, &[old + 4]).u32() == 0 {
                e.vcall(old, 4, &[]);
            }
            e.mem.set_u32(a[0], new);
            if new != 0 {
                e.call(0x00fd_f1c0, &[new + 4]);
            }
        }
        ret(a[0])
    });
    let base = if capacity == 0 {
        0
    } else {
        block(e, 4 + 4 * u32::from(capacity), &[u32::from(capacity)]) + 4
    };
    e.mem.set_u32(ARRAY + 4, base);
    e.mem.set_u16(ARRAY + 8, capacity);
    e.mem.set_u16(ARRAY + 10, size);
    e.mem.set_u16(ARRAY + 12, size);
    e.mem.set_u16(ARRAY + 14, 2);
    for i in 0..u32::from(size) {
        let p = object(e);
        e.mem.set_u32(base + 4 * i, p);
    }
    base
}
#[test]
fn queue_deadlines() {
    Diff::new(entry!(0x00c4_5830, deferred::enqueue(Ptr)))
        .with(collection)
        .inputs(&[Input::Of(&[1, 3]), Input::Flag])
        .setup(|e, c| {
            setup(e, 1, c.word(0) as u16);
            vec![object(e) * c.word(1)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_58f0, deferred::trim()))
        .with(collection)
        .inputs(&[
            Input::Of(&[0, 1, 3, 200, 201]),
            Input::Of(&[10, u32::MAX - 4]),
        ])
        .setup(|e, c| {
            let n = c.word(0) as u16;
            setup(e, n, n);
            let mut now = c.word(1);
            e.register_double(0x00fd_f060, move |_, _| {
                let time = now;
                now = now.wrapping_add(5);
                ret(time)
            });
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_59d0, deferred::flush(bool)))
        .with(collection)
        .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, c| {
            setup(e, 3, 4);
            let held = c.word(1);
            let entered = c.word(2);
            e.mem.set_u32(0x0120_2e44, c.word(3));
            e.register_double(0x0078_d200, move |e, a| {
                if held != 0 {
                    e.call(0x0040_fbf0, &[a[0], 0]);
                }
                ret(held)
            });
            e.register_double(0x00fd_f1b0, move |_, _| ret(entered));
            e.register(0x00fd_f100, |_, _| ret(0));
            vec![c.word(0)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_5a80, deferred::shrink()))
        .with(collection)
        .inputs(&[Input::Of(&[100, 101])])
        .setup(|e, c| {
            let n = c.word(0) as u16;
            setup(e, n, n);
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_5ab0, deferred::empty() -> bool))
        .with(collection)
        .inputs(&[Input::Of(&[0, 3])])
        .setup(|e, c| {
            setup(e, c.word(0) as u16, 3);
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_5ad0, deferred::count() -> u16))
        .with(collection)
        .inputs(&[Input::Of(&[0, 3])])
        .setup(|e, c| {
            setup(e, c.word(0) as u16, 3);
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_5ae0, deferred::reserve(u32)))
        .with(collection)
        .inputs(&[Input::Of(&[2, 3, 5])])
        .setup(|e, c| {
            setup(e, 2, 3);
            vec![c.word(0)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_5b10, deferred::set_growth(u16)))
        .with(collection)
        .inputs(&[Input::Of(&[0, 0x1_0123])])
        .setup(|e, c| {
            setup(e, 0, 0);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}
#[test]
fn array_slots() {
    Diff::new(entry!(0x00c4_5b20, deferred::resize(Ptr<NiTArray>, u32)))
        .with(collection)
        .inputs(&[Input::Of(&[0, 1, 3, 4, 6]), Input::Flag])
        .setup(|e, c| {
            let p = setup(e, 3, 4);
            if c.word(1) != 0 {
                e.mem.set_u32(p + 4, 0);
                e.mem.set_u16(ARRAY + 12, 2);
            }
            vec![ARRAY, c.word(0)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c4_5e00,
        deferred::append(Ptr<NiTArray>, Ptr) -> u32
    ))
    .with(collection)
    .inputs(&[Input::Of(&[2, 3])])
    .setup(|e, c| {
        setup(e, 2, c.word(0) as u16);
        let p = object(e);
        vec![ARRAY, block(e, 4, &[p])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c4_5e50,
        deferred::remove(Ptr<NiTArray>, Ptr, u32) -> Ptr
    ))
    .with(collection)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let p = setup(e, 3, 4);
        e.mem.set_u32(p + 4, 0);
        e.mem.set_u16(ARRAY + 12, 2);
        vec![ARRAY, block(e, 4, &[123]), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c4_6080, deferred::clear(Ptr<NiTArray>)))
        .with(collection)
        .inputs(&[Input::Of(&[0, 3])])
        .setup(|e, c| {
            setup(e, c.word(0) as u16, 3);
            vec![ARRAY]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_6170, deferred::allocate_slots(u32) -> Ptr))
        .with(collection)
        .inputs(&[Input::Of(&[0, 2, 0x3fff_ffff, 0x4000_0000])])
        .setup(|e, c| {
            setup(e, 0, 0);
            vec![c.word(0)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c4_62f0,
        deferred::set_at(Ptr<NiTArray>, u32, Ptr)
    ))
    .with(collection)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag, Input::Flag])
    .setup(|e, c| {
        let p = setup(e, 2, 4);
        e.mem.set_u32(p, 0);
        e.mem.set_u16(ARRAY + 12, 1);
        e.mem.set_u32(0x0120_2e18, c.word(2));
        let next = object(e) * c.word(1);
        vec![ARRAY, c.word(0), block(e, 4, &[next])]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c4_6420, deferred::destroy_slots(Ptr, u32) -> Ptr))
        .with(collection)
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let p = setup(e, c.word(0) as u16, 2);
            vec![p, c.word(1)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_64c0, deferred::delete_array(Ptr, u32) -> Ptr))
        .with(collection)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            setup(e, 0, c.word(0) as u16);
            vec![ARRAY, c.word(1)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_6530, deferred::construct(Ptr, u16, u16) -> Ptr))
        .with(collection)
        .inputs(&[Input::Of(&[0, 3, 0x1_0000])])
        .setup(|e, c| {
            setup(e, 0, 0);
            vec![ARRAY, c.word(0), 0x10014]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_57e0, deferred::delete_node(Ptr, u32) -> Ptr))
        .with(collection)
        .goes_by_address(&[0x00c5_faa0, 0x00aa_1460])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            e.register(0x00c5_faa0, |e, a| {
                e.mem.set_u32(a[0], 123);
                ret(0)
            });
            e.register(0x00aa_1460, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                ret(0)
            });
            vec![e.mem.alloc(0xb0), c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn temp_node_manager() {
    Diff::new(entry!(0x00c4_4e20, deferred::destroy_temp_nodes(Ptr)))
        .with(collection)
        .goes_by_address(&[0x00a5_e930])
        .setup(|e, _| {
            e.register(0x00a5_e930, |e, a| {
                assert_eq!(e.mem.u32(a[0]), 0x0101_78bc);
                ret(0)
            });
            vec![e.mem.alloc(0xb0)]
        })
        .run()
        .assert_same();
}
