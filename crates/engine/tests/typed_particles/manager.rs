//! Sparse emitter IDs, child ownership, and the tasklet update path.
use super::{block, logged, object, ret, set_answer, set_slot, stand_ins, words};
use engine_core::{
    prelude::*,
    typed::diff::{Case, Diff, Input},
};
use engine_typed::{
    crt::CRT,
    particles::{manager, PARTICLES},
};

#[path = "../typed_lifecycle/allocator.rs"]
mod allocator;

fn allocate_system(e: &mut Engine, ok: bool) {
    if ok {
        allocator::install(e, |e, a| {
            let size = allocator::size(e, a);
            ret(object(e, size))
        });
    } else {
        allocator::install(e, |_, _| ret(0));
    }
}

fn world(e: &mut Engine) {
    stand_ins(e);
    e.register(0x005b_5e40, logged::<0x5e40>);
    e.register(0x00fd_f1c4, |e, a| {
        let next = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], next);
        ret(next)
    });
    e.register(0x00fd_f1c0, |e, a| {
        let next = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], next);
        ret(next)
    });
}

fn children(e: &mut Engine, at: u32, list: &[u32]) {
    let base = block(e, 32, list);
    e.mem.set_u32(at + 0xa0, base);
    e.mem.set_u16(at + 0xa4, 8);
    e.mem.set_u16(at + 0xa6, list.len() as u16);
    e.mem
        .set_u16(at + 0xa8, list.iter().filter(|&&n| n != 0).count() as u16);
}

fn indexed(e: &mut Engine) -> u32 {
    world(e);
    let this = object(e, 0xb8);
    let first = object(e, 0xe0);
    let second = object(e, 0xe0);
    children(e, this, &[first, second]);
    let table = block(e, 12, &[1, u32::MAX, 0]);
    words(e, this + 0xac, &[table, 3]);
    this
}

#[test]
fn emitter_ids() {
    let ids = &[Input::Of(&[0, 1, 2, 3, u32::MAX])];
    let lookup = |e: &mut Engine, c: &Case| vec![indexed(e), c.word(0)];
    Diff::new(entry!(0x00c5_0f30, manager::lookup(Ptr, u32) -> u32))
        .family(&PARTICLES)
        .inputs(ids)
        .setup(lookup)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_09a0, manager::remove(Ptr, u32)))
        .family(&PARTICLES)
        .inputs(ids)
        .setup(lookup)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_05c0, manager::add_emitter(Ptr, u32, Ptr)))
        .family(&PARTICLES)
        .family(&engine_typed::scene::SCENE)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .goes_by_address(&[0x0043_a010])
        .inputs(ids)
        .setup(|e, c| {
            let this = indexed(e);
            e.register(0x0043_a010, |e, _| ret(e.mem.alloc(12)));
            vec![this, c.word(0), block(e, 12, &[0, 1, 0x1234])]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_09f0, manager::attach(Ptr, Ptr, u32)))
        .family(&PARTICLES)
        .family_with_doubles(&CRT)
        .family(&engine_typed::dispatch::DISPATCH)
        .goes_by_address(&[0x00a5_ed10])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 11, 12, 13, u32::MAX]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, c| {
            let this = indexed(e);
            e.register(0x00a5_ed10, |e, a| {
                assert_eq!(a[2], 0x12);
                let base = e.mem.u32(a[0] + 0xa0);
                e.mem.set_u32(base + 8, a[1]);
                e.mem.set_u16(a[0] + 0xa6, 3);
                e.mem.set_u16(a[0] + 0xa8, 3);
                ret(0)
            });
            let child = object(e, 0xe0);
            set_answer(
                e,
                child,
                if c.word(1) == 2 {
                    0x0120_436c
                } else {
                    0x0120_4364
                },
            );
            e.mem.set_u32(child + 0xc4, c.word(0));
            vec![this, if c.word(1) == 0 { 0 } else { child }, 0xff12]
        })
        .run()
        .assert_same();
}

fn node_slot(e: &mut Engine, c: &Case) -> Vec<u32> {
    let this = indexed(e);
    let detached = object(e, 0xe0);
    e.mem.set_u32(detached + 4, c.word(0));
    let held = if c.word(0) == 0 { 0 } else { detached };
    for slot in [0xe4, 0xec, 0xf4] {
        set_slot(e, this, slot, 0x0341_2000 + slot);
        e.register_double(0x0341_2000 + slot, move |e, a| {
            let out = *a.last().unwrap();
            assert_eq!(e.mem.u32(out), 0);
            e.mem.set_u32(out, held);
            ret(0)
        });
    }
    vec![this, 7]
}

#[test]
fn child_ownership() {
    let refs = &[Input::Of(&[0, 1, 2])];
    Diff::new(entry!(0x00c5_0b80, manager::detach(Ptr, Ptr)))
        .family(&PARTICLES)
        .inputs(refs)
        .setup(node_slot)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_0d20, manager::detach_at(Ptr, u32)))
        .family(&PARTICLES)
        .inputs(refs)
        .setup(node_slot)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_1700, manager::remove_child(Ptr, u32)))
        .family(&PARTICLES)
        .inputs(refs)
        .setup(node_slot)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_0df0, manager::set_at(Ptr, u32, Ptr)))
        .family(&PARTICLES)
        .inputs(refs)
        .setup(|e, c| {
            let mut args = node_slot(e, c);
            args.push(object(e, 0xe0));
            args
        })
        .run()
        .assert_same();
    let output = |e: &mut Engine, c: &Case| {
        let this = indexed(e);
        let old = object(e, 0xe0);
        e.mem.set_u32(old + 4, c.word(0));
        vec![
            this,
            2,
            block(e, 4, &[if c.word(0) == 0 { 0 } else { old }]),
        ]
    };
    Diff::new(entry!(0x00c5_0dd0, manager::detach_at_into(Ptr, u32, Ptr) -> u32))
        .family(&PARTICLES)
        .family(&engine_typed::scene::SCENE)
        .goes_by_address(&[0x0040_1970])
        .inputs(refs)
        .setup(output)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_0ea0, manager::set_at_into(Ptr, u32, Ptr, Ptr) -> u32))
        .family(&PARTICLES)
        .family(&engine_typed::scene::SCENE)
        .inputs(refs)
        .setup(move |e, c| {
            let mut args = output(e, c);
            args.insert(2, object(e, 0xe0));
            args
        })
        .goes_by_address(&[0x0040_1970])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_0c30, manager::detach_into(Ptr, Ptr, Ptr)))
        .family(&PARTICLES)
        .family(&engine_typed::ai::AI)
        .goes_by_address(&[0x00a5_e780])
        .inputs(refs)
        .setup(move |e, c| {
            let mut args = output(e, c);
            let child = e.mem.u32(e.mem.u32(args[0] + 0xa0));
            args[1] = child;
            e.mem.set_u32(child + 0xc4, 2);
            let found = c.word(0) != 0;
            e.register_double(0x00a5_e780, move |e, a| {
                if found {
                    let table = e.mem.u32(a[0] + 0xa0);
                    e.mem.set_u32(table, 0);
                    e.mem.set_u16(a[0] + 0xa8, 1);
                    e.mem.set_u32(a[1] + 4, 1);
                    e.mem.set_u32(a[2], a[1]);
                }
                ret(0)
            });
            args
        })
        .goes_by_address(&[0x0040_1970, 0x0040_f6e0])
        .run()
        .assert_same();
}

#[test]
fn updates() {
    let scene = |e: &mut Engine, c: &Case| {
        world(e);
        let this = object(e, 0xb8);
        let first = object(e, 0xe0);
        let last = object(e, 0xe0);
        if c.word(0) != 0 {
            children(e, this, &[first, 0, last]);
        }
        set_slot(e, first, 0xa4, 0x0341_2200);
        e.register_double(0x0341_2200, move |e, a| {
            assert_eq!(&a[1..], &[0x1234, 0]);
            let replacement = block(e, 12, &[first, 0, first]);
            e.mem.set_u32(this + 0xa0, replacement);
            e.mem.set_u16(this + 0xa6, 1);
            ret(0)
        });
        this
    };
    Diff::new(entry!(0x00c5_0610, manager::update(Ptr, u32)))
        .family(&PARTICLES)
        .inputs(&[Input::Flag])
        .setup(move |e, c| vec![scene(e, c), 0x1234])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_0930, manager::reset(Ptr)))
        .family(&PARTICLES)
        .goes_by_address(&[0x00c5_dea0])
        .inputs(&[Input::Flag])
        .setup(move |e, c| {
            e.register(0x00c5_dea0, logged::<0xdea0>);
            vec![scene(e, c)]
        })
        .run()
        .assert_same();
}

fn graph(e: &mut Engine, mode: u32) -> u32 {
    world(e);
    let root = object(e, 0xe0);
    set_answer(e, root, 0x0120_436c);
    set_slot(e, root, 0x30, 0x0341_2020);
    set_slot(e, root, 0xc, 0x0341_2024);
    e.register(0x0341_2020, |_, _| ret(0));
    e.register_double(0x0341_2024, move |_, _| {
        ret(if mode == 1 { 0 } else { root })
    });
    let leaf = object(e, 0xd0);
    set_answer(e, leaf, if mode == 3 { 0x0120_24e4 } else { 0x0120_24e0 });
    e.mem.set_u8(leaf + 0xc4, u8::from(mode != 4));
    let other = object(e, 0x60);
    let controller = object(e, 0x60);
    set_answer(e, controller, 0x0120_3340);
    e.mem.set_u32(leaf + 0xc, other);
    if mode != 5 {
        e.mem.set_u32(other + 0x30, controller);
    }
    let emitter = object(e, 0x18);
    let rtti = block(e, 8, &[0, if mode == 8 { 0 } else { 0x0120_27d8 }]);
    set_answer(e, emitter, if mode == 9 { 0x0120_27d8 } else { rtti });
    e.mem
        .set_u32(controller + 0x5c, if mode == 6 { 0x1234 } else { root });
    if mode != 7 {
        e.mem.set_u32(controller + 0x3c, emitter);
    }
    if mode != 2 {
        children(e, root, &[0, leaf, leaf]);
    }
    if mode == 0 {
        0
    } else if mode == 10 {
        leaf
    } else {
        root
    }
}

#[test]
fn emitter_graph() {
    let cases = &[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]), Input::Flag];
    Diff::new(entry!(0x00c5_0f90, manager::check_emitter(Ptr, u32) -> bool))
        .family(&PARTICLES)
        .inputs(cases)
        .setup(|e, c| {
            let node = graph(e, c.word(0));
            vec![node, if c.word(1) != 0 { node } else { 0 }]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_11f0, manager::check_master(Ptr) -> bool))
        .family(&PARTICLES)
        .inputs(&cases[..1])
        .setup(|e, c| vec![graph(e, c.word(0))])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_1250, manager::link_emitter(Ptr, u32) -> bool))
        .family(&PARTICLES)
        .inputs(&cases[..1])
        .setup(|e, c| vec![graph(e, c.word(0)), 0x7180])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_13f0, manager::make_master(Ptr) -> u32))
        .family(&PARTICLES)
        .family_with_doubles(&CRT)
        .goes_by_address(&[0x00c5_da70, 0x00c5_de70])
        .inputs(&[Input::Of(&[4, 9]), Input::Flag])
        .expect_stops(|c| c.word(0) == 9 && c.word(1) == 0)
        .setup(|e, c| {
            let root = graph(e, c.word(0));
            allocate_system(e, c.word(1) != 0);
            e.register(0x00c5_da70, |_, a| ret(a[0]));
            e.register(0x00c5_de70, logged::<0xde70>);
            vec![root]
        })
        .run()
        .assert_same();
}

#[test]
fn task_data() {
    Diff::new(entry!(0x00c5_1640, manager::construct_task(Ptr) -> Ptr))
        .family(&PARTICLES)
        .setup(|e, _| vec![block(e, 0x20, &[0x6b6b_6b6b; 8])])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_16a0, manager::process_task(Ptr)))
        .family(&PARTICLES)
        .setup(|e, _| {
            world(e);
            let task = e.mem.alloc(0x20);
            let child = object(e, 0xe0);
            words(e, task + 0x18, &[child, 0x8420]);
            vec![task]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_15d0, manager::delete_task(Ptr, u32) -> u32))
        .goes_by_address(&[0x00b0_0ec0])
        .family(&PARTICLES)
        .family_with_doubles(&CRT)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 7]), Input::Of(&[0, 3])])
        .setup(|e, c| {
            world(e);
            e.register(0x00b0_0ec0, logged::<0xec0>);
            let array = block(e, 0x64, &[c.word(1)]);
            vec![array + 4, c.word(0)]
        })
        .run()
        .assert_same();
}

fn groups(e: &mut Engine, fail: bool) {
    world(e);
    e.register(0x00a5_ecb0, |_, a| ret(a[0]));
    e.register(0x00a5_e930, logged::<0xe930>);
    e.register_double(0x00aa_3e40, move |e, a| {
        ret(if fail && a[1] == 4 {
            0
        } else {
            block(e, a[1], &[0xdead_beef])
        })
    });
    e.register(0x00b0_0a00, |_, _| ret(0x7120));
    e.register(0x00b0_0a80, |e, a| {
        if a[1] != 0 {
            assert_eq!(e.mem.u32(a[1]), 0);
            e.mem.set_u32(a[1], 0x8450);
        }
        ret(1)
    });
    e.register(0x00b0_0c20, |e, a| {
        if a[1] != 0 {
            e.mem.set_u32(a[1], 0);
        }
        ret(0)
    });
    e.register(0x00a5_dc80, logged::<0xdc80>);
}

#[test]
fn lifetime() {
    let bases = &[
        0x00a5_ecb0,
        0x00a5_e930,
        0x00b0_0a00,
        0x00b0_0a80,
        0x00b0_0c20,
        0x00a5_dc80,
    ];
    Diff::new(entry!(0x00c5_03d0, manager::construct(Ptr) -> Ptr))
        .family(&PARTICLES)
        .family_with_doubles(&CRT)
        .goes_by_address(bases)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            groups(e, c.word(0) != 0);
            vec![object(e, 0xb8)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_04e0, manager::destruct(Ptr)))
        .family(&PARTICLES)
        .goes_by_address(bases)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            groups(e, false);
            let this = object(e, 0xb8);
            let table = e.mem.alloc(40);
            let group = if c.word(0) == 0 {
                0
            } else {
                block(e, 4, &[0x8450])
            };
            words(e, this + 0xac, &[table, 10, group]);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_14c0, manager::create_clone(Ptr, Ptr) -> Ptr))
        .family(&PARTICLES)
        .family_with_doubles(&CRT)
        .goes_by_address(bases)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            groups(e, false);
            allocate_system(e, c.word(0) != 0);
            vec![object(e, 0xb8), 0x5000]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_1550, manager::copy_members(Ptr, Ptr, Ptr)))
        .family(&PARTICLES)
        .goes_by_address(bases)
        .setup(|e, _| {
            groups(e, false);
            vec![object(e, 0xb8), object(e, 0xb8), 0x1234]
        })
        .run()
        .assert_same();
}
