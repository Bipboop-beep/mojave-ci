//! Listener construction, linked searches and event queue mutations.
use super::*;
use engine_typed::{cell_refs, env::trap, havok};
fn linked(e: &mut Engine, key: u32) -> Vec<u32> {
    let head = e.mem.alloc(32);
    e.mem.set_u32(head + 4, head + 16);
    e.mem.set_u32(head + 20, 0);
    for offset in [8, 12] {
        e.mem.set_u32(head + offset, 1);
        e.mem.set_u32(head + 16 + offset, 2);
    }
    vec![if key == 0 { 0 } else { head }, key]
}
fn object(e: &mut Engine) -> u32 {
    let base = e.mem.alloc(0x40);
    for index in 0..16 {
        e.mem.set_u32(base + 4 * index, 0xbadc_0000 + index);
    }
    base
}
fn event_fixture(e: &mut Engine, count: u32) -> u32 {
    let list = object(e);
    let queue = list + 12;
    let table = object(e);
    let nodes = object(e);
    e.mem.set_u32(queue, table);
    e.mem.set_u32(table + 4, 0x0f01_0000);
    e.mem.set_u32(table + 8, 0x0f01_0010);
    e.register(0x0f01_0000, |e, _| e.mem.alloc(12).into_ret());
    e.register(0x0f01_0010, |e, a| {
        e.mem.set_u32(a[1] + 8, 0xdead_beef);
        e.mem.set_u32(a[0] + 12, 7);
        Ret::default()
    });
    e.mem.set_u32(queue + 4, if count == 0 { 0 } else { nodes });
    e.mem.set_u32(
        queue + 8,
        match count {
            0 => 0,
            1 => nodes,
            _ => nodes + 12,
        },
    );
    e.mem.set_u32(queue + 12, count);
    e.mem
        .set_u32(nodes, if count == 2 { nodes + 12 } else { 0 });
    e.mem.set_u32(nodes + 8, 0x2345);
    e.mem.set_u32(nodes + 16, nodes);
    list
}
fn membership(e: &mut Engine, mode: u32) -> (u32, u32, u32) {
    let listener = object(e);
    let trigger = object(e);
    let reference = object(e);
    let items = object(e);
    e.mem
        .set_u32(listener + 32, if mode == 0 { 0 } else { trigger });
    e.mem.set_u32(trigger + 4, 0);
    e.mem.set_u32(trigger + 12, 42);
    e.mem.set_u32(trigger + 16, items);
    e.mem.set_u32(
        trigger + 20,
        match mode {
            0 => 0,
            1 => u32::MAX,
            _ => 2,
        },
    );
    e.mem.set_u32(items, 31);
    e.mem.set_u32(items + 8, 77);
    e.mem.set_u32(
        reference + 12,
        match mode {
            2 => 31,
            3 => 77,
            _ => 99,
        },
    );
    (listener, trigger, reference)
}
fn contacts(e: &mut Engine, mode: u32) -> (u32, u32) {
    let list = event_fixture(e, 0);
    let storage = object(e);
    let reference = object(e);
    let count = if mode == 0 { 0 } else { 3 };
    e.mem.set_u32(list, storage);
    e.mem.set_u32(list + 4, count);
    e.mem.set_u32(list + 8, if mode == 4 { 3 } else { 4 });
    for i in 0..3 {
        e.mem.set_u32(storage + 8 * i, 100 + i);
        e.mem.set_u8(storage + 8 * i + 4, ((mode >> i) & 1) as u8);
    }
    e.mem.set_u32(
        reference + 12,
        if mode == 1 || mode == 2 { 101 } else { 700 },
    );
    e.register_double(OPERATOR_NEW, |e, a| {
        assert!(matches!(a[0], 8 | 48));
        let block = e.mem.alloc(a[0]);
        e.mem.write(block, &vec![0xab; a[0] as usize]);
        block.into_ret()
    });
    e.register_double(0x0040_1030, move |_, a| {
        assert_eq!(a, [storage]);
        Ret::default()
    });
    (list, reference)
}
fn populated_trigger(e: &mut Engine, count: u32) -> u32 {
    let trigger = object(e);
    let list = trigger + 16;
    let queue = list + 12;
    let table = object(e);
    let first = object(e);
    let storage = if count == 0 { 0 } else { object(e) };
    e.mem.set_u32(list, storage);
    e.mem.set_u32(list + 4, count);
    e.mem.set_u32(queue, table);
    e.mem.set_u32(queue + 4, if count == 0 { 0 } else { first });
    e.mem.set_u32(
        queue + 8,
        if count == 0 {
            0
        } else {
            first + (count - 1) * 12
        },
    );
    e.mem.set_u32(queue + 12, count);
    e.mem.set_u32(table + 8, 0x0f01_0010);
    for i in 0..count {
        let node = first + i * 12;
        let event = object(e);
        e.mem
            .set_u32(node, if i + 1 == count { 0 } else { node + 12 });
        e.mem.set_u32(node + 8, event);
    }
    e.register(0x0f01_0010, |e, a| {
        e.mem.set_u32(a[1] + 8, 0);
        Ret::default()
    });
    e.register_double(0x0040_1030, |e, a| {
        e.mem.set_u32(a[0], 0xdddd_dddd);
        Ret::default()
    });
    trigger
}
fn listener_fixture(e: &mut Engine, count: u32) -> u32 {
    let base = object(e);
    e.mem.set_u32(base + 4, 0);
    e.mem.set_u32(base + 12, 0);
    e.mem.set_u32(base + 20, 0);
    let mut head = 0;
    for _ in 0..count {
        let entry = populated_trigger(e, 2);
        e.mem.set_u32(entry + 4, head);
        head = entry;
    }
    e.mem.set_u32(base + 32, head);
    e.register_double(0x0040_1030, |e, a| {
        e.mem.set_u32(a[0], 0xdddd_dddd);
        0u32.into_ret()
    });
    e.register_double(0x004e_e920, nothing);
    base
}
fn collector_fixture(e: &mut Engine) -> u32 {
    let router = object(e);
    let allocator = object(e);
    let table = object(e);
    e.map(0x0126_8000, 4096);
    e.mem.set_u32(0x0126_8108, 37);
    e.mem.set_u32(router + 16, allocator);
    e.mem.set_u32(allocator, table);
    e.mem.set_u32(table + 8, 0x0f01_0020);
    e.register_double(0x00fd_f044, move |_, a| {
        assert_eq!(a, [37]);
        router.into_ret()
    });
    e.register(0x0f01_0020, |e, a| {
        assert!(matches!(a[2], 8 | 0x114));
        e.mem.set_u32(a[0] + 4, a[1]);
        Ret::default()
    });
    e.mem.set_u32(table + 16, 0x0f01_0024);
    e.register_double(0x0f01_0024, move |e, a| {
        assert_eq!(a[0], allocator);
        e.mem.set_u32(allocator + 4, a[1]);
        Ret::default()
    });
    object(e)
}
fn targets(e: &mut Engine, count: u32) -> u32 {
    let base = object(e);
    let first = object(e);
    let second = object(e);
    let table = object(e);
    e.mem.set_u32(base + 20, if count == 0 { 0 } else { first });
    e.mem.set_u32(first, table);
    e.mem.set_u32(second, table);
    e.mem.set_u32(table, 0x0f01_0030);
    e.mem
        .set_u32(first + 20, if count == 2 { second + 16 } else { 0 });
    e.mem.set_u32(second + 20, 0);
    e.register(0x0f01_0030, |e, a| {
        e.mem.set_u32(a[0] + 4, a[1]);
        Ret::default()
    });
    base
}
// A kind-one collidable whose world object holds a single scene property.
fn scene_property(e: &mut Engine, collidable: u32, node: u32) {
    let property = e.mem.alloc(16);
    let link = e.mem.alloc(12);
    e.mem.set_u8(collidable + 0x10, 0);
    e.mem.set_u8(collidable + 0x18, 1);
    e.mem.set_u32(collidable + 0x78, property);
    e.mem.set_u32(collidable + 0x7c, 1);
    e.mem.set_u32(property, 0x0126_7b70);
    e.mem.set_u32(property + 8, link);
    e.mem.set_u32(link + 8, node);
}
fn collidable_lookups(e: &mut Engine) {
    e.register_double(0x0056_f930, |_, a| a[0].into_ret());
}
fn pair_fixture(e: &mut Engine, mode: u32) -> Vec<u32> {
    let listener = object(e);
    let pair = e.mem.alloc(0x50);
    let first = e.mem.alloc(0x80);
    let second_body = e.mem.alloc(0x80);
    let second = object(e);
    scene_property(e, first, 33);
    scene_property(e, second_body, second);
    let table = e.mem.alloc(0x104);
    e.mem.set_u32(second, table);
    e.mem.set_u32(table + 0x100, 0x0f01_0040);
    e.mem
        .set_u32(pair + 0x48, if mode == 0 { 0 } else { first });
    e.mem
        .set_u32(pair + 0x20, if mode == 1 { 0 } else { second_body });
    collidable_lookups(e);
    e.register_double(0x0f01_0040, move |e, _| {
        e.mem.set_u32(pair + 0x48, 99);
        (if mode == 2 { 0x100u32 } else { 0x101 }).into_ret()
    });
    e.register_double(0x0062_0340, move |_, a| {
        assert_eq!(a, [listener, pair, 33, second, 0, 1]);
        (if mode == 3 { 0u32 } else { 256 }).into_ret()
    });
    e.register_double(0x0062_0680, move |_, a| {
        assert_eq!(a, [listener, 99, second]);
        Ret::default()
    });
    vec![listener + 8, pair]
}
fn trap_fixture(e: &mut Engine, mode: u32) -> (u32, u32, u32) {
    let listener = object(e);
    let entry = populated_trigger(e, 0);
    let list = entry + 16;
    let owner = e.mem.alloc(0x80);
    let table = e.mem.alloc(0x240);
    let records = object(e);
    let state = e.mem.alloc(0x248);
    e.map(0x011d_d000, 4096);
    e.mem.set_u32(0x011d_df38, state);
    e.mem.set_u32(state + 0x244, if mode == 2 { 2 } else { 0 });
    e.mem.set_u32(listener + 32, entry);
    e.mem.set_u32(listener + 4, 0);
    e.mem.set_u32(entry + 4, 0);
    e.mem.set_u32(entry + 12, owner);
    e.mem.set_u32(list, records);
    e.mem.set_u32(list + 4, if mode == 0 { 0 } else { 3 });
    e.mem.set_u32(list + 8, 4);
    for i in 0..3 {
        e.mem.set_u32(records + i * 8, i + 1);
        e.mem.set_u8(records + i * 8 + 4, 0);
    }
    e.mem.set_u32(owner, table);
    e.mem.set_u32(owner + 8, 0);
    e.mem.set_u32(owner + 12, 2);
    for offset in [0xf0, 0x100, 0x1d0, 0x22c, 0x230] {
        let callback = 0x0f01_1000 + offset;
        e.mem.set_u32(table + offset, callback);
        e.register_double(callback, move |_, _| {
            if mode == 3 {
                0u32.into_ret()
            } else {
                1u32.into_ret()
            }
        });
    }
    e.register_double(OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(0x0048_39c0, move |_, a| {
        if a[0] == 1 {
            0u32.into_ret()
        } else {
            owner.into_ret()
        }
    });
    e.register_double(0x005a_c750, |e, a| {
        e.mem.set_u32(a[1], a[2]);
        1u32.into_ret()
    });
    e.register_double(0x0057_2e10, move |e, _| {
        e.mem.set_u32(records + 16, 55);
        Ret::default()
    });
    e.register_double(0x0056_5870, |_, _| 1u32.into_ret());
    (listener, entry, owner)
}
fn collision_fixture(e: &mut Engine, mode: u32) -> Vec<u32> {
    let listener = object(e);
    let source = e.mem.alloc(0x90);
    scene_property(e, source + 16, source + 16);
    let entry = populated_trigger(e, 0);
    e.mem.set_u32(entry + 4, 0);
    e.mem
        .set_u32(entry + 8, if mode == 7 { 0 } else { source + 16 });
    e.mem
        .set_u32(listener + 12, if mode == 6 { 0 } else { entry });
    e.mem.set_u32(
        source + 44,
        [0, 12, 22, 24, 14, 16, 30, 12, 12][mode as usize],
    );
    collidable_lookups(e);
    e.register_double(OPERATOR_NEW, move |e, a| {
        if mode == 8 {
            0u32.into_ret()
        } else {
            e.mem.alloc(a[0]).into_ret()
        }
    });
    e.register_double(0x0057_6800, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(0x0062_0130, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    vec![listener + 8, source]
}
fn update_fixture(e: &mut Engine, mode: u32) -> (u32, u32) {
    let (listener, entry, owner) = trap_fixture(e, mode);
    let body = e.mem.alloc(0x80);
    scene_property(e, body, owner);
    let phantom = e.mem.alloc(0x180);
    let table = e.mem.alloc(0x48);
    e.mem.set_u32(phantom, table);
    e.mem.set_u32(phantom + 8, 0);
    e.mem.set_u32(phantom + 16, 0);
    e.mem.set_u32(entry + 8, phantom);
    if mode == 0 {
        e.mem.set_u32(entry + 12, 0);
    }
    if mode == 1 {
        e.mem.set_u32(owner + 8, 0x800);
    }
    if mode == 2 {
        e.mem.set_u32(owner + 8, 0x20);
    }
    e.mem.set_u32(table + 0x14, 0x0f01_2000);
    e.register_double(0x0f01_2000, move |_, _| match mode {
        4 | 7 => 1u32.into_ret(),
        5 => 0u32.into_ret(),
        _ => 2u32.into_ret(),
    });
    e.mem.set_u32(phantom + 0x164, u32::from(mode == 7));
    if mode == 7 {
        collector_fixture(e);
        e.mem.set_u32(table + 0x44, 0x0f01_2020);
        e.register_double(0x0f01_2020, move |e, a| {
            assert_eq!(a[0], phantom);
            assert_eq!(a[2], 0);
            let hits = e.mem.u32(a[1] + 8);
            e.mem.set_u32(hits + 8, body);
            e.mem.set_u32(a[1] + 12, 1);
            Ret::default()
        });
    }
    let slots = object(e);
    e.mem.set_u32(phantom + 0xd0, slots);
    e.mem.set_u32(phantom + 0xd4, 2);
    e.mem.set_u32(slots, 0);
    e.mem.set_u32(slots + 4, body);
    collidable_lookups(e);
    e.register_double(0x004b_59f0, |_, _| 0u32.into_ret());
    let queue = entry + 28;
    let vtable = e.mem.u32(queue);
    e.mem.set_u32(vtable + 4, 0x0f01_2010);
    e.register(0x0f01_2010, |e, _| e.mem.alloc(12).into_ret());
    (listener + 8, entry)
}
#[test]
fn find_trigger() {
    Diff::new(entry!(0x0062_db40, trap::find_trigger(Ptr, u32) -> Ptr))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .family_with_doubles(&havok::HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| linked(e, c.word(0)))
        .run()
        .assert_same();
}
#[test]
fn find_reference() {
    Diff::new(entry!(0x0062_df60, trap::find_reference(Ptr, u32) -> Ptr))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .family(&cell_refs::CELL_REFS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| linked(e, c.word(0)))
        .run()
        .assert_same();
}
#[test]
fn construct_phantom_listener() {
    Diff::new(entry!(0x0062_d6f0, trap::construct_phantom_listener(Ptr) -> Ptr))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .setup(|e, _| vec![object(e)])
        .run()
        .assert_same();
}
#[test]
fn construct_bhk_listener() {
    Diff::new(entry!(0x0062_d680, trap::construct_bhk_listener(Ptr) -> Ptr))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            e.register(0x0061_f4d0, |e, a| {
                assert_eq!(a[1], 0);
                e.mem.set_u32(a[0] + 4, 0x1234);
                a[0].into_ret()
            });
            vec![object(e)]
        })
        .goes_by_address(&[0x0061_f4d0])
        .run()
        .assert_same();
}
#[test]
fn construct_trap_listener() {
    Diff::new(entry!(0x0062_d5c0, trap::construct_trap_listener(Ptr) -> Ptr))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .family_with_doubles(&havok::HAVOK)
        .setup(|e, _| {
            e.register(0x0061_f4d0, |e, a| {
                assert_eq!(a[1], 0);
                e.mem.set_u32(a[0] + 4, 0x1234);
                a[0].into_ret()
            });
            vec![object(e)]
        })
        .run()
        .assert_same();
}
#[test]
fn next_trigger() {
    Diff::new(entry!(0x0062_d990, trap::next_trigger(Ptr) -> u32))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .setup(|e, _| vec![object(e)])
        .run()
        .assert_same();
}
#[test]
fn embedded_shape() {
    Diff::new(entry!(0x0062_d2f0, trap::embedded_shape(Ptr) -> Ptr))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0x1000, u32::MAX])])
        .run()
        .assert_same();
}
#[test]
fn element_address() {
    Diff::new(entry!(0x0062_e150, trap::element_address(Ptr, u32) -> u32))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 0x1000_0000, u32::MAX])])
        .setup(|e, c| vec![object(e), c.word(0)])
        .run()
        .assert_same();
}
#[test]
fn store_empty() {
    Diff::new(entry!(0x0062_e120, trap::store_empty(Ptr, Ptr) -> Ptr))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .family_with_doubles(&havok::HAVOK)
        .inputs(&[Input::Of(&[0, 1, u32::MAX])])
        .setup(|e, c| {
            let a = object(e);
            e.mem.set_u32(a + 4, c.word(0));
            vec![a, if c.word(0) == 1 { a + 4 } else { object(e) }]
        })
        .run()
        .assert_same();
}
#[test]
fn construct_queue_base() {
    Diff::new(entry!(0x0062_dfa0, trap::construct_queue_base(Ptr) -> Ptr))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .setup(|e, _| vec![object(e)])
        .run()
        .assert_same();
}
#[test]
fn construct_pointer_queue() {
    Diff::new(entry!(0x0062_c750, trap::construct_pointer_queue(Ptr) -> Ptr))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .setup(|e, _| vec![object(e)])
        .run()
        .assert_same();
}
#[test]
fn construct_event_queue() {
    Diff::new(entry!(0x0062_c6e0, trap::construct_event_queue(Ptr) -> Ptr))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .setup(|e, _| vec![object(e)])
        .run()
        .assert_same();
}
#[test]
fn construct_reference_list() {
    Diff::new(entry!(0x0062_c640, trap::construct_reference_list(Ptr) -> Ptr))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .goes_by_address(&[OPERATOR_NEW])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let fail = c.word(0) != 0;
            e.register_double(OPERATOR_NEW, move |e, a| {
                assert_eq!(a, [160]);
                if fail {
                    0u32.into_ret()
                } else {
                    e.mem.alloc(a[0]).into_ret()
                }
            });
            vec![object(e)]
        })
        .run()
        .assert_same();
}
#[test]
fn construct_trigger() {
    Diff::new(entry!(0x0062_dc50, trap::construct_trigger(Ptr, u32, u32) -> Ptr))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .family_with_doubles(&havok::HAVOK)
        .goes_by_address(&[OPERATOR_NEW])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let fail = c.word(0) != 0;
            e.register_double(OPERATOR_NEW, move |e, a| {
                assert_eq!(a, [160]);
                if fail {
                    0u32.into_ret()
                } else {
                    e.mem.alloc(a[0]).into_ret()
                }
            });
            vec![object(e), 0xdead_beef, 0x8000_0000]
        })
        .run()
        .assert_same();
}
#[test]
fn append_event() {
    Diff::new(entry!(0x0062_e2f0, trap::append_event(Ptr, Ptr)))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, u32::MAX])])
        .setup(|e, c| {
            let q = object(e);
            let n = object(e);
            let last = if c.word(0) == 0 { 0 } else { object(e) };
            e.mem.set_u32(q + 8, last);
            e.mem.set_u32(q + 12, c.word(0));
            vec![q, n]
        })
        .run()
        .assert_same();
}
#[test]
fn enqueue_event() {
    Diff::new(entry!(0x0062_e060, trap::enqueue_event(Ptr, Ptr)))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| vec![event_fixture(e, c.word(0)) + 12, object(e)])
        .run()
        .assert_same();
}
#[test]
fn remove_front() {
    Diff::new(entry!(0x0062_e0a0, trap::remove_front(Ptr) -> u32))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[1, 2])])
        .setup(|e, c| vec![event_fixture(e, c.word(0)) + 12])
        .run()
        .assert_same();
}
#[test]
fn poll_event() {
    Diff::new(entry!(0x0062_cb60, trap::poll_event(Ptr) -> u32))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .family(&engine_typed::pathing::PATHING)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| vec![event_fixture(e, c.word(0))])
        .run()
        .assert_same();
}
#[test]
fn contains_reference() {
    Diff::new(entry!(0x0062_d570, trap::contains_reference(Ptr, Ptr) -> bool))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| {
            let (listener, trigger, reference) = membership(e, c.word(0));
            let _ = listener;
            vec![trigger + 16, reference]
        })
        .run()
        .assert_same();
}
#[test]
fn trigger_contains() {
    Diff::new(entry!(0x0062_d550, trap::trigger_contains(Ptr, Ptr) -> bool))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| {
            let (listener, trigger, reference) = membership(e, c.word(0));
            let _ = listener;
            vec![trigger, reference]
        })
        .run()
        .assert_same();
}
#[test]
fn listener_contains() {
    Diff::new(entry!(0x0062_df20, trap::listener_contains(Ptr, Ptr, u32) -> bool))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .family(&cell_refs::CELL_REFS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| {
            let (listener, trigger, reference) = membership(e, c.word(0));
            let _ = trigger;
            vec![listener, reference, if c.word(0) == 5 { 41 } else { 42 }]
        })
        .run()
        .assert_same();
}
#[test]
fn finish_contacts() {
    Diff::new(entry!(0x0062_cb90, trap::finish_contacts(Ptr)))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .goes_by_address(&[OPERATOR_NEW, 0x0040_1030])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 7, 8])])
        .setup(|e, c| {
            let (list, reference) = contacts(e, c.word(0));
            let _ = reference;
            vec![list]
        })
        .run()
        .assert_same();
}
#[test]
fn mark_contact() {
    Diff::new(entry!(0x0062_c9d0, trap::mark_contact(Ptr, Ptr) -> bool))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .goes_by_address(&[OPERATOR_NEW, 0x0040_1030])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 7, 8])])
        .setup(|e, c| {
            let (list, reference) = contacts(e, c.word(0));
            vec![list, reference]
        })
        .run()
        .assert_same();
}
#[test]
fn reset_contacts() {
    Diff::new(entry!(0x0062_c980, trap::reset_contacts(Ptr)))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .family(&engine_typed::pathing::PATHING)
        .goes_by_address(&[0x0040_1030])
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, c| {
            let trigger = populated_trigger(e, c.word(0));
            vec![trigger + 16]
        })
        .run()
        .assert_same();
}
#[test]
fn destroy_queue_base() {
    Diff::new(entry!(0x0062_e040, trap::destroy_queue_base(Ptr)))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .setup(|e, _| vec![object(e)])
        .run()
        .assert_same();
}
#[test]
fn destroy_pointer_queue() {
    Diff::new(entry!(0x0062_dfe0, trap::destroy_pointer_queue(Ptr)))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .setup(|e, _| vec![event_fixture(e, 0) + 12])
        .run()
        .assert_same();
}
#[test]
fn destroy_event_queue() {
    Diff::new(entry!(0x0062_c700, trap::destroy_event_queue(Ptr)))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .setup(|e, _| vec![event_fixture(e, 0) + 12])
        .run()
        .assert_same();
}
#[test]
fn destroy_reference_list() {
    Diff::new(entry!(0x0062_c7a0, trap::destroy_reference_list(Ptr)))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .family(&engine_typed::pathing::PATHING)
        .goes_by_address(&[0x0040_1030])
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, c| {
            let trigger = populated_trigger(e, c.word(0));
            vec![trigger + 16]
        })
        .run()
        .assert_same();
}
#[test]
fn destroy_trigger() {
    Diff::new(entry!(0x0062_d9e0, trap::destroy_trigger(Ptr)))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .family(&engine_typed::pathing::PATHING)
        .goes_by_address(&[0x0040_1030])
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, c| {
            let trigger = populated_trigger(e, c.word(0));
            vec![trigger]
        })
        .run()
        .assert_same();
}
#[test]
fn delete_trigger() {
    Diff::new(entry!(0x0062_d9b0, trap::delete_trigger(Ptr, u32) -> Ptr))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .family(&engine_typed::pathing::PATHING)
        .goes_by_address(&[0x0040_1030])
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let trigger = populated_trigger(e, c.word(0));
            vec![trigger, c.word(1)]
        })
        .run()
        .assert_same();
}
#[test]
fn clear_triggers() {
    Diff::new(entry!(0x0062_d920, trap::clear_triggers(Ptr)))
        .listener_cases()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| vec![listener_fixture(e, c.word(0))])
        .run()
        .assert_same();
}
#[test]
fn destroy_phantom() {
    Diff::new(entry!(0x0062_d740, trap::destroy_phantom(Ptr)))
        .listener_cases()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| vec![listener_fixture(e, c.word(0))])
        .run()
        .assert_same();
}
#[test]
fn destroy_bhk() {
    Diff::new(entry!(0x0062_d760, trap::destroy_bhk(Ptr)))
        .listener_cases()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| vec![listener_fixture(e, c.word(0))])
        .goes_by_address(&[0x004e_e920])
        .run()
        .assert_same();
}
#[test]
fn destroy_listener() {
    Diff::new(entry!(0x0062_d8a0, trap::destroy_listener(Ptr)))
        .listener_cases()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| vec![listener_fixture(e, c.word(0))])
        .goes_by_address(&[0x004e_e920])
        .run()
        .assert_same();
}
#[test]
fn delete_listener() {
    Diff::new(entry!(0x0062_d870, trap::delete_listener(Ptr, u32) -> Ptr))
        .listener_cases()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| vec![listener_fixture(e, c.word(0)), c.word(1)])
        .goes_by_address(&[0x004e_e920])
        .run()
        .assert_same();
}
#[test]
fn delete_bhk() {
    Diff::new(entry!(0x0062_d6c0, trap::delete_bhk(Ptr, u32) -> Ptr))
        .listener_cases()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| vec![listener_fixture(e, c.word(0)), c.word(1)])
        .goes_by_address(&[0x004e_e920])
        .run()
        .assert_same();
}
#[test]
fn delete_phantom() {
    Diff::new(entry!(0x0062_d710, trap::delete_phantom(Ptr, u32) -> Ptr))
        .listener_cases()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| vec![listener_fixture(e, c.word(0)), c.word(1)])
        .run()
        .assert_same();
}
#[test]
fn reset_pair() {
    Diff::new(entry!(0x0062_d330, trap::reset_pair(Ptr)))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .family_with_doubles(&havok::HAVOK)
        .goes_by_address(&[0x004a_4960])
        .setup(|e, _| vec![object(e)])
        .run()
        .assert_same();
}
#[test]
fn construct_pair() {
    Diff::new(entry!(0x0062_d3c0, trap::construct_pair(Ptr) -> Ptr))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .family_with_doubles(&havok::HAVOK)
        .goes_by_address(&[0x004a_4960])
        .setup(|e, _| vec![object(e)])
        .run()
        .assert_same();
}
#[test]
fn initialize_hits() {
    Diff::new(entry!(0x0062_e1d0, trap::initialize_hits(Ptr, u32) -> Ptr))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 16, u32::MAX])])
        .goes_by_address(&[0x004a_4960])
        .setup(|e, c| vec![object(e), c.word(0)])
        .run()
        .assert_same();
}
#[test]
fn reset_all_pairs() {
    Diff::new(entry!(0x0062_d310, trap::reset_all_pairs(Ptr)))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .family_with_doubles(&havok::HAVOK)
        .goes_by_address(&[0x004a_4960])
        .setup(|e, _| vec![object(e)])
        .run()
        .assert_same();
}
#[test]
fn construct_all_pairs() {
    Diff::new(entry!(0x0062_d350, trap::construct_all_pairs(Ptr) -> Ptr))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .family_with_doubles(&havok::HAVOK)
        .goes_by_address(&[0x004a_4960])
        .setup(|e, _| vec![object(e)])
        .run()
        .assert_same();
}
#[test]
fn release_hit_buffer() {
    Diff::new(entry!(0x0062_e260, trap::release_hit_buffer(Ptr)))
        .collector_cases()
        .setup(|e, _| vec![collector_fixture(e)])
        .run()
        .assert_same();
}
#[test]
fn destroy_hit_storage() {
    Diff::new(entry!(0x0062_e170, trap::destroy_hit_storage(Ptr)))
        .collector_cases()
        .setup(|e, _| vec![collector_fixture(e)])
        .run()
        .assert_same();
}
#[test]
fn destroy_hits() {
    Diff::new(entry!(0x0062_df80, trap::destroy_hits(Ptr)))
        .collector_cases()
        .setup(|e, _| vec![collector_fixture(e)])
        .run()
        .assert_same();
}
#[test]
fn destroy_pair() {
    Diff::new(entry!(0x0062_d420, trap::destroy_pair(Ptr)))
        .collector_cases()
        .setup(|e, _| vec![collector_fixture(e)])
        .run()
        .assert_same();
}
#[test]
fn destroy_all_pairs() {
    Diff::new(entry!(0x0062_d4b0, trap::destroy_all_pairs(Ptr)))
        .collector_cases()
        .setup(|e, _| vec![collector_fixture(e)])
        .run()
        .assert_same();
}
#[test]
fn free_all_pairs() {
    Diff::new(entry!(0x0062_d470, trap::free_all_pairs(u32)))
        .collector_cases()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            vec![if c.word(0) == 0 {
                0
            } else {
                collector_fixture(e)
            }]
        })
        .run()
        .assert_same();
}
#[test]
fn delete_event_queue() {
    Diff::new(entry!(0x0062_c720, trap::delete_event_queue(Ptr, u32) -> Ptr))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0040_1030])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            e.register_double(0x0040_1030, |e, a| {
                e.mem.set_u32(a[0], 0xdddd_dddd);
                Ret::default()
            });
            vec![event_fixture(e, 0) + 12, c.word(0)]
        })
        .run()
        .assert_same();
}
#[test]
fn delete_pointer_queue() {
    Diff::new(entry!(0x0062_c770, trap::delete_pointer_queue(Ptr, u32) -> Ptr))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0040_1030])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            e.register_double(0x0040_1030, |e, a| {
                e.mem.set_u32(a[0], 0xdddd_dddd);
                Ret::default()
            });
            vec![event_fixture(e, 0) + 12, c.word(0)]
        })
        .run()
        .assert_same();
}
#[test]
fn delete_queue_base() {
    Diff::new(entry!(0x0062_e200, trap::delete_queue_base(Ptr, u32) -> Ptr))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0040_1030])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            e.register_double(0x0040_1030, |e, a| {
                e.mem.set_u32(a[0], 0xdddd_dddd);
                Ret::default()
            });
            vec![object(e), c.word(0)]
        })
        .run()
        .assert_same();
}
#[test]
fn delete_pair() {
    Diff::new(entry!(0x0062_d3f0, trap::delete_pair(Ptr, u32) -> Ptr))
        .collector_cases()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| vec![collector_fixture(e), c.word(0)])
        .run()
        .assert_same();
}
#[test]
fn delete_all_pairs() {
    Diff::new(entry!(0x0062_d440, trap::delete_all_pairs(Ptr, u32) -> Ptr))
        .collector_cases()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| vec![collector_fixture(e), c.word(0)])
        .run()
        .assert_same();
}
#[test]
fn run_targets() {
    Diff::new(entry!(0x0062_c5a0, trap::run_targets(Ptr)))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .family(&engine_typed::scene::SCENE)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| vec![targets(e, c.word(0))])
        .run()
        .assert_same();
}
#[test]
fn run_target() {
    Diff::new(entry!(0x0062_c600, trap::run_target(Ptr, u32)))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            let entry = object(e);
            let target = object(e);
            let table = e.mem.alloc(0x190);
            e.mem.set_u32(target, table);
            e.mem.set_u32(table + 0x18c, 0x0f01_0030);
            e.mem.set_u32(entry + 28, target);
            e.register(0x0f01_0030, |e, a| {
                e.mem.set_u32(a[0] + 4, a[2]);
                Ret::default()
            });
            vec![entry, 0xdead_beef]
        })
        .run()
        .assert_same();
}
#[test]
fn phantom_changed() {
    Diff::new(entry!(0x0062_d640, trap::phantom_changed(Ptr, u32)))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let listener = object(e);
            let table = object(e);
            let phantom = object(e);
            e.mem.set_u32(listener, table);
            e.mem.set_u32(phantom + 8, c.word(0));
            for offset in [4, 8] {
                e.mem.set_u32(table + offset, 0x0f01_0030 + offset);
                e.register(0x0f01_0030 + offset, nothing);
            }
            vec![listener, phantom]
        })
        .run()
        .assert_same();
}
#[test]
fn create_zone() {
    Diff::new(entry!(0x0062_d7c0, trap::create_zone(Ptr, u32, u32) -> u32))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .family_with_doubles(&havok::HAVOK)
        .goes_by_address(&[OPERATOR_NEW])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let fail = c.word(0) == 0;
            e.register_double(OPERATOR_NEW, move |e, a| {
                assert_eq!(a, [24]);
                if fail {
                    0u32.into_ret()
                } else {
                    object(e).into_ret()
                }
            });
            vec![object(e), 0x8000_0000, 123]
        })
        .run()
        .assert_same();
}
#[test]
fn construct_zone() {
    Diff::new(entry!(0x0062_d840, trap::construct_zone(Ptr, u32, u32) -> Ptr))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .family_with_doubles(&havok::HAVOK)
        .goes_by_address(&[OPERATOR_NEW])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let fail = c.word(0) == 0;
            e.register_double(OPERATOR_NEW, move |e, a| {
                assert_eq!(a, [24]);
                if fail {
                    0u32.into_ret()
                } else {
                    object(e).into_ret()
                }
            });
            vec![object(e), 0x8000_0000, 123]
        })
        .run()
        .assert_same();
}
#[test]
fn begin_pair() {
    Diff::new(entry!(0x0062_dc80, trap::begin_pair(Ptr, u32) -> bool))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x00c7_fa90, 0x0056_f930])
        .goes_by_address(&[0x0062_0340, 0x0062_0680])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| pair_fixture(e, c.word(0)))
        .run()
        .assert_same();
}
#[test]
fn end_pair() {
    Diff::new(entry!(0x0062_dd20, trap::end_pair(Ptr, u32) -> bool))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x00c7_fa90, 0x0056_f930])
        .goes_by_address(&[0x0062_0340, 0x0062_0680])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| pair_fixture(e, c.word(0)))
        .run()
        .assert_same();
}
#[test]
fn object_listener() {
    Diff::new(entry!(0x0062_ddb0, trap::object_listener(Ptr) -> u32))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .family(&engine_typed::ai_queries::AI_QUERIES)
        .goes_by_address(&[0x0045_43c0])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| {
            let obj = e.mem.alloc(68);
            let world = object(e);
            let mode = c.word(0);
            e.mem.set_u32(obj + 64, if mode == 1 { 0 } else { 123 });
            e.mem.set_u32(
                world + 32,
                match mode {
                    3 => 0,
                    4 => 4,
                    _ => 0x2008,
                },
            );
            e.register_double(0x0045_43c0, move |_, _| {
                if mode == 2 {
                    0u32.into_ret()
                } else {
                    world.into_ret()
                }
            });
            vec![if mode == 0 { 0 } else { obj }]
        })
        .run()
        .assert_same();
}
#[test]
fn has_trigger() {
    Diff::new(entry!(0x0062_dee0, trap::has_trigger(Ptr, u32) -> bool))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let base = object(e);
            let pair = linked(e, c.word(0));
            e.mem.set_u32(base + 32, pair[0]);
            vec![base, c.word(0)]
        })
        .run()
        .assert_same();
}
#[test]
fn force_leave() {
    Diff::new(entry!(0x0062_c860, trap::force_leave(Ptr, Ptr)))
        .trigger_cases()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, c| {
            let (listener, entry, owner) = trap_fixture(e, c.word(0));
            let _ = listener;
            vec![entry + 16, owner]
        })
        .run()
        .assert_same();
}
#[test]
fn clear_entry() {
    Diff::new(entry!(0x0062_d510, trap::clear_entry(Ptr)))
        .trigger_cases()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, c| {
            let (listener, entry, owner) = trap_fixture(e, c.word(0));
            let _ = (listener, owner);
            vec![entry]
        })
        .run()
        .assert_same();
}
#[test]
fn clear_current() {
    Diff::new(entry!(0x0062_de90, trap::clear_current(Ptr, u32)))
        .trigger_cases()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, c| {
            let (listener, entry, owner) = trap_fixture(e, c.word(0));
            let _ = entry;
            vec![listener, if c.word(0) == 5 { 0 } else { owner }]
        })
        .run()
        .assert_same();
}
#[test]
fn add_phantom() {
    Diff::new(entry!(0x0062_db60, trap::add_phantom(Ptr, u32)))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::pathing::PATHING)
        .family(&engine_typed::ai::AI)
        .goes_by_address(&[0x00c7_fa90, 0x0056_f930])
        .goes_by_address(&[
            OPERATOR_NEW,
            0x0040_1030,
            0x0057_6800,
            0x0062_0130,
            0x0043_b4d0,
            0x0062_0720,
            0x0062_0810,
            0x0062_07a0,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
        .setup(|e, c| collision_fixture(e, c.word(0)))
        .expect_stops(|c| c.word(0) == 8)
        .run()
        .assert_same();
}
#[test]
fn remove_phantom() {
    Diff::new(entry!(0x0062_da90, trap::remove_phantom(Ptr, u32)))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::pathing::PATHING)
        .family(&engine_typed::ai::AI)
        .goes_by_address(&[0x00c7_fa90, 0x0056_f930])
        .goes_by_address(&[
            OPERATOR_NEW,
            0x0040_1030,
            0x0057_6800,
            0x0062_0130,
            0x0043_b4d0,
            0x0062_0720,
            0x0062_0810,
            0x0062_07a0,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
        .setup(|e, c| collision_fixture(e, c.word(0)))
        .run()
        .assert_same();
}
#[test]
fn remove_body() {
    Diff::new(entry!(0x0062_da00, trap::remove_body(Ptr, u32)))
        .family(&env::ENV)
        .family(&leaf::LEAVES)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::pathing::PATHING)
        .family(&engine_typed::ai::AI)
        .goes_by_address(&[0x00c7_fa90, 0x0056_f930])
        .goes_by_address(&[
            OPERATOR_NEW,
            0x0040_1030,
            0x0057_6800,
            0x0062_0130,
            0x0043_b4d0,
            0x0062_0720,
            0x0062_0810,
            0x0062_07a0,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
        .setup(|e, c| collision_fixture(e, c.word(0)))
        .run()
        .assert_same();
}
#[test]
fn update_trigger() {
    Diff::new(entry!(0x0062_cc90, trap::update_trigger(Ptr, u32) -> u8))
        .trigger_cases()
        .goes_by_address(&[0x0056_f930])
        .goes_by_address(&[0x004a_4840, 0x004a_4960])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, c| {
            let (listener, entry) = update_fixture(e, c.word(0));
            let _ = listener;
            vec![entry, 0x7f80_0001]
        })
        .run()
        .assert_same();
}
#[test]
fn update_listener() {
    Diff::new(entry!(0x0062_de20, trap::update_listener(Ptr, f32)))
        .trigger_cases()
        .goes_by_address(&[0x0056_f930])
        .goes_by_address(&[0x004a_4840])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .goes_by_address(&[0x004a_4960])
        .setup(|e, c| {
            let (listener, entry) = update_fixture(e, c.word(0));
            let _ = entry;
            vec![listener, 0x7f80_0001]
        })
        .run()
        .assert_same();
}

trait TrapCases {
    fn trigger_cases(self) -> Diff;
    fn listener_cases(self) -> Diff;
    fn collector_cases(self) -> Diff;
}
impl TrapCases for Diff {
    fn trigger_cases(self) -> Diff {
        self.family(&env::ENV)
            .family(&leaf::LEAVES)
            .family_with_doubles(&havok::HAVOK)
            .family(&engine_typed::pathing::PATHING)
            .family(&engine_typed::dispatch::DISPATCH)
            .family(&engine_typed::extra_data::EXTRA_DATA)
            .goes_by_address(&[
                OPERATOR_NEW,
                0x0040_1030,
                0x005d_43c0,
                0x0048_39c0,
                0x005a_c750,
                0x0057_2e10,
                0x0056_5870,
                0x004b_59d0,
                0x004b_59f0,
                0x0056_09f0,
                0x0045_c650,
            ])
    }
    fn listener_cases(self) -> Diff {
        self.family(&env::ENV)
            .family(&leaf::LEAVES)
            .family_with_doubles(&havok::HAVOK)
            .family(&engine_typed::pathing::PATHING)
            .family(&cell_refs::CELL_REFS)
            .family(&engine_typed::dispatch::DISPATCH)
            .goes_by_address(&[0x0040_1030])
    }
    fn collector_cases(self) -> Diff {
        self.family(&env::ENV)
            .family(&leaf::LEAVES)
            .family_with_doubles(&havok::HAVOK)
            .family(&engine_typed::facegen::FACEGEN)
            .family(&engine_typed::forms::FORMS)
            .family(&engine_typed::dispatch::DISPATCH)
    }
}

#[test]
fn release_hit_array() {
    Diff::new(entry!(0x0062_e350, trap::release_hit_array(Ptr, Ptr)))
        .family_with_doubles(&havok::HAVOK)
        .inputs(&[Input::Of(&[0, 4, 0x4000_0004, 0x8000_0004, 0xffff_ffff])])
        .setup(|e, c| {
            let array = object(e);
            let allocator = object(e);
            let table = object(e);
            let data = object(e);
            let flags = c.word(0);
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 4, 3);
            e.mem.set_u32(array + 8, flags);
            e.mem.set_u32(allocator, table);
            e.mem.set_u32(table + 16, 0x0f01_4000);
            e.register_double(0x0f01_4000, move |e, a| {
                assert_eq!(flags >> 31, 0);
                assert_eq!(e.mem.u32(array + 4), 0);
                assert_eq!(a, [allocator, data, (flags & 0x3fff_ffff) << 4]);
                e.mem.set_u32(data, 0xdead_beef);
                Ret::default()
            });
            vec![array, allocator]
        })
        .run()
        .assert_same();
}

#[test]
fn remove_collidable_entity() {
    Diff::new(entry!(
        0x0062_e940,
        trap::remove_collidable_entity(Ptr, Ptr)
    ))
    .goes_by_address(&[0x004b_5a80, 0x00c9_a520])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let listener = object(e);
        let collidable = object(e);
        let entity = if c.word(0) == 0 { 0 } else { object(e) };
        e.register_double(0x004b_5a80, move |_, a| {
            assert_eq!(a, [collidable]);
            entity.into_ret()
        });
        e.register_double(0x00c9_a520, move |e, a| {
            assert_eq!(a, [listener, entity]);
            e.mem.set_u32(listener + 4, entity);
            Ret::default()
        });
        vec![listener, collidable]
    })
    .run()
    .assert_same();
}

#[test]
fn delete_listener_from_phantom() {
    Diff::new(entry!(0x0062_e3a0,trap::delete_listener_from_phantom(Ptr,u32)->u32))
        .listener_cases()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2, 3, 0xffff_ffff])])
        .setup(|e, c| vec![listener_fixture(e, c.word(0)) + 28, c.word(1)])
        .goes_by_address(&[0x004e_e920])
        .run()
        .assert_same();
}

#[test]
fn delete_listener_from_bhk() {
    Diff::new(entry!(0x0062_e3b0,trap::delete_listener_from_bhk(Ptr,u32)->u32))
        .listener_cases()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2, 3, 0xffff_ffff])])
        .setup(|e, c| vec![listener_fixture(e, c.word(0)) + 8, c.word(1)])
        .goes_by_address(&[0x004e_e920])
        .run()
        .assert_same();
}

#[test]
fn delete_bhk_from_phantom() {
    Diff::new(entry!(0x0062_e3c0,trap::delete_bhk_from_phantom(Ptr,u32)->u32))
        .listener_cases()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2, 3, 0xffff_ffff])])
        .setup(|e, c| vec![listener_fixture(e, c.word(0)) + 20, c.word(1)])
        .goes_by_address(&[0x004e_e920])
        .run()
        .assert_same();
}

#[test]
fn borrow_hit_storage() {
    Diff::new(entry!(0x0062_e230,trap::borrow_hit_storage(Ptr,u32,u32,u32)->Ptr))
        .family(&engine_typed::forms::FORMS)
        .inputs(&[
            Input::Of(&[0, 1, 16, u32::MAX]),
            Input::Of(&[0, 8, 16, 0x4000_0004]),
        ])
        .setup(|e, c| {
            let array = object(e);
            vec![array, array + 12, c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn hit_storage_borrows_sixteen_inline_slots() {
    let mut e = Engine::new_untyped_for_test();
    e.typed_apply_for_test(&engine_core::typed::all_families(), "env,forms");
    let array = e.mem.alloc(12 + 16 * 16);
    for count in [0, 1, 16, u32::MAX] {
        assert_eq!(
            trap::initialize_hits(&mut e, Ptr::new(array), count).addr(),
            array
        );
        assert_eq!(e.mem.u32(array), array + 12);
        assert_eq!(e.mem.u32(array + 4), count);
        assert_eq!(e.mem.u32(array + 8), 0x8000_0010);
    }
}

#[test]
fn clear_queue() {
    Diff::new(entry!(0x0062_e290, trap::clear_queue(Ptr)))
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, c| {
            let queue = object(e);
            let table = object(e);
            let nodes = object(e);
            let count = c.word(0);
            e.mem.set_u32(queue, table);
            e.mem.set_u32(table + 8, 0x0f01_4110);
            e.mem.set_u32(queue + 4, if count == 0 { 0 } else { nodes });
            e.mem.set_u32(
                queue + 8,
                if count == 0 {
                    0
                } else {
                    nodes + (count - 1) * 12
                },
            );
            e.mem.set_u32(queue + 12, count);
            for i in 0..count {
                let node = nodes + i * 12;
                e.mem
                    .set_u32(node, if i + 1 == count { 0 } else { node + 12 });
            }
            e.register_double(0x0f01_4110, move |e, a| {
                assert_eq!(a[0], queue);
                e.mem.set_u32(a[1], 0xdddd_dddd);
                Ret::default()
            });
            vec![queue]
        })
        .run()
        .assert_same();
}
